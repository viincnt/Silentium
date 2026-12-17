use ed25519_dalek::{Signer, SigningKey};

use super::*;

fn hex_of(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn pair(seed: u8) -> (SigningKey, String) {
    let signing = SigningKey::from_bytes(&[seed; 32]);
    let public = hex_of(signing.verifying_key().as_bytes());
    (signing, public)
}

#[test]
fn a_signature_by_the_key_is_accepted() {
    let (signing, public) = pair(7);
    let sums = b"abc  Silentium-1.0.2-macos-aarch64.zip\n";
    let signature = hex_of(&signing.sign(sums).to_bytes());
    assert!(verify(sums, &signature, &public));
    // A trailing newline from a text file does not matter in the signature.
    assert!(verify(sums, &format!("{signature}\n"), &public));
}

#[test]
fn changed_text_is_refused() {
    let (signing, public) = pair(7);
    let signature = hex_of(&signing.sign(b"abc").to_bytes());
    assert!(!verify(b"abd", &signature, &public));
}

#[test]
fn another_key_is_refused() {
    let (signing, _) = pair(7);
    let (_, other) = pair(8);
    let signature = hex_of(&signing.sign(b"abc").to_bytes());
    assert!(!verify(b"abc", &signature, &other));
}

#[test]
fn what_is_not_a_signature_is_refused() {
    let (_, public) = pair(7);
    assert!(!verify(b"abc", "", &public));
    assert!(!verify(b"abc", "zz", &public));
    assert!(!verify(b"abc", &"0".repeat(128), &public));
    assert!(!verify(b"abc", &"0".repeat(128), "not a key"));
}

#[test]
fn the_key_in_the_app_is_a_real_key() {
    let mut bytes = [0u8; 32];
    assert!(hex(PUBLIC_KEY, &mut bytes));
    assert!(VerifyingKey::from_bytes(&bytes).is_ok());
}
