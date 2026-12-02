//! authority.pub is the Registry Authority's key: the one citadel-workspace pins in its kernel
//! (citadel-workspace-server-kernel/registry-authority.pub at the rev publish/Cargo.toml names),
//! whose generating run (registry-authority-key.yml, run 46893067033) printed this fingerprint.

const PINNED_FINGERPRINT: &str = "1576 2b18 d6bb b0aa";

#[test]
fn authority_pub_is_the_registry_authoritys_key() {
    let pinned = include_str!("../../authority.pub").trim();
    assert_eq!(
        citadel_app_signature::fingerprint(pinned).unwrap(),
        PINNED_FINGERPRINT
    );
}
