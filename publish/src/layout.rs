//! Where each published thing lives under the deployed `registry/store/`: the same keys the
//! Worker reads (src/store.ts). Both are held to test/layout-cases.json.

pub const LIST_KEY: &str = "list.json";

pub fn release_key(id: &str, version: &str) -> String {
    format!("r/{id}/{version}.json")
}

pub fn artefact_key(sha256_hex: &str) -> String {
    format!("a/{sha256_hex}")
}
