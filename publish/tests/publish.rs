//! A publication is what an installer accepts: the list verifies under the authority's key, and
//! the release passes verify_release with the author the list records. Each refusal beside the
//! control it changes one thing of.

mod fixture;

use citadel_app_registry_publish::publish::{publish, yank, Publication, PublishRefusal as R};
use citadel_app_signature::authority::AuthoredRelease;
use citadel_app_signature::release::{verify_release, Artefact, FetchedRelease};
use citadel_app_signature::{sha256, sha256_from_hex};
use citadel_workspace_types::apps_manifest::AppManifest;
use citadel_workspace_types::apps_registry::{
    accept_list, RegistryList, SignedList, SignedRelease,
};
use fixture::*;

fn file<'a>(publication: &'a Publication, key: &str) -> &'a [u8] {
    &publication
        .files
        .iter()
        .find(|(k, _)| k == key)
        .unwrap_or_else(|| panic!("{key}"))
        .1
}

/// The list as a reader accepts it from the publication.
fn accepted(publication: &Publication, seen: Option<u64>) -> RegistryList {
    let signed: SignedList = serde_json::from_slice(file(publication, "list.json")).unwrap();
    accept_list(&key(AUTHORITY).public_key_hex(), &signed, seen).unwrap()
}

/// What an installer checks of `version`: D3's three steps, against the published list.
fn installs(publication: &Publication, version: &str) -> bool {
    let list = accepted(publication, None);
    let release: SignedRelease =
        serde_json::from_slice(file(publication, &format!("r/{ID}/{version}.json"))).unwrap();
    let manifest = AppManifest::from_bytes(release.manifest.as_bytes()).unwrap();
    let names: Vec<String> = match &manifest.resources {
        Some(r) => r.iter().map(|r| r.sha256.clone()).collect(),
        None => vec![manifest.artifact.sha256.clone()],
    };
    let artefacts: Vec<Artefact> = names
        .iter()
        .map(|sha| Artefact {
            name: sha,
            sha256: sha256_from_hex(sha).unwrap(),
            bytes: file(publication, &format!("a/{sha}")),
        })
        .collect();
    let fetched = FetchedRelease {
        authored: AuthoredRelease {
            id: ID,
            version,
            manifest: release.manifest.as_bytes(),
            author_key: &manifest.publisher.mldsa65_public_key,
            author_signature: &release.author_signature,
        },
        countersignature: Some(&release.countersignature),
        entry_sha256: sha256_from_hex(&manifest.artifact.sha256).unwrap(),
        artefacts: &artefacts,
    };
    verify_release(
        &key(AUTHORITY).public_key_hex(),
        list.author_key_for(ID),
        &fetched,
    )
    .is_ok()
}

#[test]
fn the_first_release_records_its_author_and_installs() {
    let first = publish(&key(AUTHORITY), None, &release("1.0.0", AUTHOR, AUTHOR)).unwrap();
    let list = accepted(&first, None);
    assert_eq!(list.list_version, 1);
    assert_eq!(
        list.author_key_for(ID),
        Some(key(AUTHOR).public_key_hex().as_str())
    );
    let digest = hex::encode(sha256(&release("1.0.0", AUTHOR, AUTHOR).manifest));
    assert_eq!(
        list.app(ID)
            .unwrap()
            .listed("1.0.0")
            .unwrap()
            .manifest_sha256,
        digest
    );
    assert!(installs(&first, "1.0.0"));
}

#[test]
fn a_later_release_is_added_and_the_list_moves_on() {
    let first = publish(&key(AUTHORITY), None, &release("1.0.0", AUTHOR, AUTHOR)).unwrap();
    let second = publish(
        &key(AUTHORITY),
        Some(&first.list),
        &release_with_files("1.1.0"),
    )
    .unwrap();
    let list = accepted(&second, Some(1));
    assert_eq!(list.list_version, 2);
    assert_eq!(list.app(ID).unwrap().latest().unwrap().version, "1.1.0");
    assert!(installs(&second, "1.1.0"));
}

#[test]
fn a_release_by_another_author_than_the_recorded_one_is_refused() {
    let first = publish(&key(AUTHORITY), None, &release("1.0.0", AUTHOR, AUTHOR)).unwrap();
    let other = release("1.1.0", OTHER, OTHER);
    assert_eq!(
        publish(&key(AUTHORITY), Some(&first.list), &other).err(),
        Some(R::AuthorChanged)
    );
    assert!(publish(
        &key(AUTHORITY),
        Some(&first.list),
        &release("1.1.0", AUTHOR, AUTHOR)
    )
    .is_ok());
}

#[test]
fn a_release_not_signed_by_the_key_it_names_is_refused() {
    let forged = release("1.0.0", AUTHOR, OTHER);
    assert!(matches!(
        publish(&key(AUTHORITY), None, &forged),
        Err(R::AuthorSignature(_))
    ));
}

#[test]
fn files_that_are_not_the_manifests_are_refused() {
    let mut extra = release("1.0.0", AUTHOR, AUTHOR);
    extra.files.insert("extra".into(), b"x".to_vec());
    assert!(matches!(
        publish(&key(AUTHORITY), None, &extra),
        Err(R::Files(_))
    ));
    let mut changed = release_with_files("1.0.0");
    changed
        .files
        .insert("fonts/a.woff2".into(), b"other font".to_vec());
    assert!(matches!(
        publish(&key(AUTHORITY), None, &changed),
        Err(R::Files(_))
    ));
    let mut missing = release_with_files("1.0.0");
    missing.files.remove("fonts/a.woff2");
    assert!(matches!(
        publish(&key(AUTHORITY), None, &missing),
        Err(R::Files(_))
    ));
}

#[test]
fn a_version_not_newer_than_the_highest_listed_is_refused() {
    let first = publish(&key(AUTHORITY), None, &release("1.2.0", AUTHOR, AUTHOR)).unwrap();
    for version in ["1.2.0", "1.1.9"] {
        let again = release(version, AUTHOR, AUTHOR);
        assert_eq!(
            publish(&key(AUTHORITY), Some(&first.list), &again).err(),
            Some(R::NotNewer {
                listed: "1.2.0".into()
            })
        );
    }
}

#[test]
fn a_yank_marks_a_listed_version_once() {
    let first = publish(&key(AUTHORITY), None, &release("1.0.0", AUTHOR, AUTHOR)).unwrap();
    let second = publish(
        &key(AUTHORITY),
        Some(&first.list),
        &release("1.1.0", AUTHOR, AUTHOR),
    )
    .unwrap();
    let yanked = yank(
        &key(AUTHORITY),
        &second.list,
        ID,
        "1.1.0",
        "breaks offline edits",
    )
    .unwrap();
    let list = accepted(&yanked, Some(2));
    assert!(list.app(ID).unwrap().is_yanked("1.1.0"));
    assert_eq!(list.app(ID).unwrap().latest().unwrap().version, "1.0.0");
    assert_eq!(
        yank(&key(AUTHORITY), &yanked.list, ID, "1.1.0", "again").err(),
        Some(R::NoSuchVersion)
    );
    assert_eq!(
        yank(&key(AUTHORITY), &second.list, ID, "9.9.9", "r").err(),
        Some(R::NoSuchVersion)
    );
}
