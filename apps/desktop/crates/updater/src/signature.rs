//! Who published a release.
//!
//! A checksum only shows that a file arrived whole: it is published next to
//! the file, so whoever could replace one could replace the other. So the
//! file of checksums is signed, with a key only the release workflow holds
//! (an Ed25519 key, kept as a secret on GitHub), and the app checks that
//! signature against the public key written below before it believes any
//! checksum in it.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};

/// The public half of the key that signs the releases, in hex.
pub const PUBLIC_KEY: &str = "52110daba561848c5397b50006413a5585859bc1ead0c3f4858df4279b30866e";

/// The name the signature of the checksums has on a release.
pub const SIGNATURE: &str = "SHA256SUMS.txt.sig";

fn hex(text: &str, out: &mut [u8]) -> bool {
    let text = text.trim();
    if text.len() != out.len() * 2 || !text.is_ascii() {
        return false;
    }
    for (byte, pair) in out.iter_mut().zip(text.as_bytes().chunks(2)) {
        let Ok(pair) = std::str::from_utf8(pair) else {
            return false;
        };
        let Ok(value) = u8::from_str_radix(pair, 16) else {
            return false;
        };
        *byte = value;
    }
    true
}

/// Whether `signature` (128 hex digits) is the signature of `message` by the
/// holder of `key` (64 hex digits).
pub fn verify(message: &[u8], signature: &str, key: &str) -> bool {
    let mut key_bytes = [0u8; 32];
    let mut signature_bytes = [0u8; 64];
    if !hex(key, &mut key_bytes) || !hex(signature, &mut signature_bytes) {
        return false;
    }
    let Ok(key) = VerifyingKey::from_bytes(&key_bytes) else {
        return false;
    };
    key.verify(message, &Signature::from_bytes(&signature_bytes))
        .is_ok()
}

#[cfg(test)]
mod tests;
