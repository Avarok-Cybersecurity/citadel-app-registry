//! A publication: the release countersigned and the list with it added, signed. Pure: the caller
//! fetched and verified the current list, and writes what this returns (bin/registry_publish.rs).
//!
//! The authority countersigns only after checking what an installer will check (decision D3):
//! the author key is the one the list records for the app id (a new app's first release records
//! its manifest's key), the author's signature verifies under it, the files are the manifest's,
//! and the version is newer than every listed one.

use crate::layout::{artefact_key, release_key, LIST_KEY};
use crate::submission::{release_files, StoredFile, Submission};
use citadel_app_id::AppVersion;
use citadel_app_signature::authority::AuthoredRelease;
use citadel_app_signature::{sha256, verify, AppSigningKey, ArtifactDigests};
use citadel_workspace_types::apps_manifest::AppManifest;
use citadel_workspace_types::apps_registry::{
    ListedVersion, RegistryApp, RegistryList, SignedList, SignedRelease, Yank, REGISTRY_LIST_FORMAT,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishRefusal {
    Manifest(String),
    Files(String),
    /// The manifest names a different author key from the one recorded for this app id.
    AuthorChanged,
    AuthorSignature(String),
    /// The version is not newer than the highest one listed.
    NotNewer {
        listed: String,
    },
    /// A yank names an app or version the list does not hold, or one already yanked.
    NoSuchVersion,
    List(String),
}

/// The files to write under `registry/store/`, keyed as layout.rs says.
pub struct Publication {
    pub list: RegistryList,
    pub files: Vec<(String, Vec<u8>)>,
}

pub fn publish(
    authority: &AppSigningKey,
    current: Option<&RegistryList>,
    submission: &Submission,
) -> Result<Publication, PublishRefusal> {
    let manifest = AppManifest::from_bytes(&submission.manifest)
        .map_err(|why| PublishRefusal::Manifest(why.to_string()))?;
    let stored = release_files(&manifest, &submission.files).map_err(PublishRefusal::Files)?;
    let named = &manifest.publisher.mldsa65_public_key;
    let recorded = current.and_then(|list| list.author_key_for(&manifest.id));
    if recorded.is_some_and(|key| key != named) {
        return Err(PublishRefusal::AuthorChanged);
    }
    let entry = citadel_app_signature::sha256_from_hex(&manifest.artifact.sha256)
        .map_err(|why| PublishRefusal::Manifest(why.to_string()))?;
    let digests = ArtifactDigests {
        manifest: sha256(&submission.manifest),
        wasm: entry,
    };
    verify(
        named,
        &manifest.id,
        &manifest.version,
        &digests,
        &submission.author_signature,
    )
    .map_err(|why| PublishRefusal::AuthorSignature(why.to_string()))?;

    let mut list = current.cloned().unwrap_or(RegistryList {
        format: REGISTRY_LIST_FORMAT,
        list_version: 0,
        apps: Vec::new(),
    });
    let listed = ListedVersion {
        version: manifest.version.clone(),
        manifest_sha256: hex::encode(sha256(&submission.manifest)),
    };
    add_version(&mut list, &manifest.id, named, listed)?;

    let countersignature = authority
        .countersign(&AuthoredRelease {
            id: &manifest.id,
            version: &manifest.version,
            manifest: &submission.manifest,
            author_key: named,
            author_signature: &submission.author_signature,
        })
        .map_err(|why| PublishRefusal::AuthorSignature(why.to_string()))?;
    let release = SignedRelease {
        manifest: String::from_utf8(submission.manifest.clone())
            .map_err(|_| PublishRefusal::Manifest("not UTF-8".to_string()))?,
        author_signature: submission.author_signature.clone(),
        countersignature,
    };
    let mut files = signed_list_file(authority, &mut list)?;
    files.push((release_key(&manifest.id, &manifest.version), json(&release)));
    files.extend(
        stored
            .into_iter()
            .map(|StoredFile { sha256, bytes }| (artefact_key(&sha256), bytes)),
    );
    Ok(Publication { list, files })
}

/// The list with `version` of `id` yanked for `reason`, signed.
pub fn yank(
    authority: &AppSigningKey,
    current: &RegistryList,
    id: &str,
    version: &str,
    reason: &str,
) -> Result<Publication, PublishRefusal> {
    let mut list = current.clone();
    let app = list
        .apps
        .iter_mut()
        .find(|app| app.id == id)
        .ok_or(PublishRefusal::NoSuchVersion)?;
    if app.listed(version).is_none() || app.is_yanked(version) {
        return Err(PublishRefusal::NoSuchVersion);
    }
    app.yanked.push(Yank {
        version: version.to_string(),
        reason: reason.to_string(),
    });
    let files = signed_list_file(authority, &mut list)?;
    Ok(Publication { list, files })
}

fn add_version(
    list: &mut RegistryList,
    id: &str,
    author_key: &str,
    listed: ListedVersion,
) -> Result<(), PublishRefusal> {
    let parse =
        |v: &str| AppVersion::parse(v).map_err(|why| PublishRefusal::Manifest(format!("{why:?}")));
    let version = parse(&listed.version)?;
    match list.apps.iter_mut().find(|app| app.id == id) {
        Some(app) => {
            let highest = app
                .versions
                .last()
                .map(|v| v.version.clone())
                .unwrap_or_default();
            if parse(&highest)? >= version {
                return Err(PublishRefusal::NotNewer { listed: highest });
            }
            app.versions.push(listed);
        }
        None => {
            list.apps.push(RegistryApp {
                id: id.to_string(),
                author_key: author_key.to_string(),
                versions: vec![listed],
                yanked: Vec::new(),
            });
            list.apps.sort_by(|a, b| a.id.cmp(&b.id));
        }
    }
    Ok(())
}

/// Bumps `list_version`, checks the list as a reader would, and signs its exact text.
fn signed_list_file(
    authority: &AppSigningKey,
    list: &mut RegistryList,
) -> Result<Vec<(String, Vec<u8>)>, PublishRefusal> {
    list.list_version += 1;
    list.validate()
        .map_err(|why| PublishRefusal::List(why.to_string()))?;
    let text =
        serde_json::to_string(&*list).map_err(|why| PublishRefusal::List(why.to_string()))?;
    let signed = SignedList {
        signature: authority.sign_list(text.as_bytes()),
        list: text,
    };
    Ok(vec![(LIST_KEY.to_string(), json(&signed))])
}

fn json<T: serde::Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("the registry's types serialize")
}
