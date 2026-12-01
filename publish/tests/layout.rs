//! The keys the publisher writes are the keys the Worker reads (test/layout-cases.json).

use citadel_app_registry_publish::layout::{artefact_key, release_key, LIST_KEY};
use serde_json::Value;

#[test]
fn every_shared_case_is_written_where_the_worker_reads_it() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../test/layout-cases.json"
    ))
    .unwrap();
    let cases: Value = serde_json::from_str(&text).unwrap();
    let cases = cases["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let field = |name: &str| case[name].as_str().unwrap().to_string();
        let key = match field("kind").as_str() {
            "list" => LIST_KEY.to_string(),
            "release" => release_key(&field("id"), &field("version")),
            "artefact" => artefact_key(&field("sha256")),
            other => panic!("unknown kind {other}"),
        };
        assert_eq!(key, field("key"), "{}", field("route"));
    }
}
