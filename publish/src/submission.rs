//! A release as its author hands it over: the manifest's exact bytes, the author's signature, and
//! its files by path. The files must be exactly the ones the manifest names, with the digests and
//! sizes it names, before anything is countersigned.

use citadel_app_signature::sha256;
use citadel_workspace_types::apps_manifest::AppManifest;
use std::collections::BTreeMap;

pub struct Submission {
    pub manifest: Vec<u8>,
    pub author_signature: String,
    /// Each file of the release by its path in the bundle.
    pub files: BTreeMap<String, Vec<u8>>,
}

/// A file to publish, named by the hex SHA-256 of its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    pub sha256: String,
    pub bytes: Vec<u8>,
}

/// The release's files, checked against `manifest`. Format 2 lists every file by path; format 1
/// names only its module, which must then be the one file handed over.
pub fn release_files(
    manifest: &AppManifest,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<StoredFile>, String> {
    let stored = |bytes: &Vec<u8>| StoredFile {
        sha256: hex::encode(sha256(bytes)),
        bytes: bytes.clone(),
    };
    let Some(resources) = &manifest.resources else {
        let [(path, bytes)] = files.iter().collect::<Vec<_>>()[..] else {
            return Err(format!(
                "a format 1 release is its module alone, not {} files",
                files.len()
            ));
        };
        let file = stored(bytes);
        let size_matches = u32::try_from(bytes.len()).ok() == Some(manifest.artifact.bytes);
        if file.sha256 != manifest.artifact.sha256 || !size_matches {
            return Err(format!("{path} is not the module the manifest names"));
        }
        return Ok(vec![file]);
    };
    if resources.len() != files.len() || resources.iter().any(|r| !files.contains_key(&r.path)) {
        return Err("the files are not exactly the ones the manifest lists".to_string());
    }
    let mut out = Vec::with_capacity(resources.len());
    for resource in resources {
        let bytes = &files[&resource.path];
        let file = stored(bytes);
        if file.sha256 != resource.sha256 || u32::try_from(bytes.len()).ok() != Some(resource.bytes)
        {
            return Err(format!(
                "{} does not match its digest or size",
                resource.path
            ));
        }
        out.push(file);
    }
    Ok(out)
}

/// The digests of every file `manifest`'s release publishes: what a mirror of it must fetch.
pub fn named_files(manifest: &AppManifest) -> Vec<String> {
    match &manifest.resources {
        Some(resources) => resources.iter().map(|r| r.sha256.clone()).collect(),
        None => vec![manifest.artifact.sha256.clone()],
    }
}
