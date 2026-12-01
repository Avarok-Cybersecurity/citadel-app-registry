//! Where each published thing lives under the deployed `registry/store/`: the same keys the
//! Worker reads (src/store.ts). Both are held to test/layout-cases.json.

pub const LIST_KEY: &str = "list.json";

pub fn release_key(id: &str, version: &str) -> String {
    format!("r/{id}/{version}.json")
}

pub fn artefact_key(sha256_hex: &str) -> String {
    format!("a/{sha256_hex}")
}

/// The registry's URLs under its base (REGISTRY_URL, e.g. `https://work.avarok.net/apps`): the
/// Worker is routed on `<host>/apps/*` and answers the full path, so the base ends in `/apps`.
pub fn list_url(base: &str) -> String {
    format!("{base}/list")
}

pub fn release_url(base: &str, id: &str, version: &str) -> String {
    format!("{base}/r/{id}/{version}")
}

pub fn artefact_url(base: &str, sha256_hex: &str) -> String {
    format!("{base}/a/{sha256_hex}")
}
