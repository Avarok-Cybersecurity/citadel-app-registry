//! Releases the tests publish: a valid manifest for `version`, named by one key and signed by
//! another (the same, unless a test says otherwise). Fixed seeds; none is, or derives, a real key.
#![allow(dead_code)]

use base64::Engine;
use citadel_app_registry_publish::submission::Submission;
use citadel_app_signature::{sha256, AppSigningKey, ArtifactDigests};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const AUTHOR: u8 = 7;
pub const OTHER: u8 = 9;
pub const AUTHORITY: u8 = 11;
pub const ID: &str = "net.avarok.compute-pool";

pub fn key(seed: u8) -> AppSigningKey {
    AppSigningKey::from_seed(&[seed; 32])
}

pub fn module(n: u8) -> Vec<u8> {
    let mut bytes = b"\0asm\x01\0\0\0".to_vec();
    bytes.resize(64, n);
    bytes
}

fn manifest(version: &str, named: u8, module: &[u8], resources: Option<Value>) -> Vec<u8> {
    let mut icon = b"\x89PNG\r\n\x1a\n".to_vec();
    icon.resize(64, 0);
    let mut value = json!({
        "format": if resources.is_some() { 2 } else { 1 },
        "id": ID, "version": version,
        "sdk": { "abi": "citadel-app-abi-1", "min": "1.0.0", "max": "1.x" },
        "publisher": { "name": "Avarok", "mldsa65_public_key": key(named).public_key_hex(), "contact": "https://avarok.net" },
        "name": "Compute Pool", "summary": "Shared compute", "description": "Shares compute.",
        "icon": { "png_base64": base64::engine::general_purpose::STANDARD.encode(icon), "max_bytes": 65536 },
        "categories": ["planning"], "audience": { "kind": "workspace" }, "surfaces": ["canvas_pane"],
        "scopes": ["workspace"],
        "capabilities": [{ "cap": "canvas", "why": "Draws", "optional": false }],
        "limits": { "memory_pages": 16, "max_call_rate_per_s": 20, "frame_budget_ms": 16, "storage_user_bytes": 1024, "storage_scope_bytes": 1024, "close_grace_ms": 500 },
        "artifact": { "sha256": hex::encode(sha256(module)), "bytes": module.len(), "locations": [{ "kind": "https", "url": "https://example.com/app.wasm" }] }
    });
    if let Some(resources) = resources {
        value["resources"] = resources;
    }
    serde_json::to_vec(&value).unwrap()
}

/// A format 1 release: its module alone.
pub fn release(version: &str, named: u8, signer: u8) -> Submission {
    let module = module(1);
    let manifest = manifest(version, named, &module, None);
    signed(
        version,
        signer,
        manifest,
        &module,
        BTreeMap::from([("module.wasm".to_string(), module.clone())]),
    )
}

/// A format 2 release: its module and a font.
pub fn release_with_files(version: &str) -> Submission {
    let module = module(2);
    let font = b"font bytes".to_vec();
    let file = |path: &str, bytes: &[u8], kind: &str| json!({ "path": path, "sha256": hex::encode(sha256(bytes)), "bytes": bytes.len(), "kind": kind });
    let resources = json!([
        file("app.wasm", &module, "module"),
        file("fonts/a.woff2", &font, "asset")
    ]);
    let manifest = manifest(version, AUTHOR, &module, Some(resources));
    let files = BTreeMap::from([
        ("app.wasm".to_string(), module.clone()),
        ("fonts/a.woff2".to_string(), font),
    ]);
    signed(version, AUTHOR, manifest, &module, files)
}

fn signed(
    version: &str,
    signer: u8,
    manifest: Vec<u8>,
    module: &[u8],
    files: BTreeMap<String, Vec<u8>>,
) -> Submission {
    let author_signature = key(signer)
        .sign(ID, version, &ArtifactDigests::of(&manifest, module))
        .unwrap();
    Submission {
        manifest,
        author_signature,
        files,
    }
}
