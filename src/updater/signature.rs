//! Fairy's release key. She has no Apple or Microsoft certificate, so every
//! Windows and Linux executable carries an ed25519 signature over its SHA-256
//! (`<target>-sig`, made by `scripts/release.sh`). Whoever could change the
//! release page alone still can't make an installed Fairy run something else.

use color_eyre::eyre::{Result, WrapErr};
use ed25519_dalek::{Signature, VerifyingKey};

/// The public half, as in `packaging/fairy-release.pub`; `install-linux.sh`
/// holds it too. The private half is in the keychain of whoever releases.
const KEY: [u8; 32] = [
    0x52, 0xf2, 0x99, 0xcf, 0xa2, 0xdf, 0x8a, 0x22, 0xbc, 0x25, 0xf9, 0x90, 0x7c, 0xc9, 0x2e, 0xb5,
    0xa1, 0x6c, 0xf7, 0x82, 0xfa, 0xca, 0x47, 0x12, 0x98, 0x25, 0x16, 0x37, 0x95, 0x1f, 0x46, 0xfd,
];

fn message(sha256: &str) -> String {
    format!("app.fairy.artifact.v1\n{sha256}\n")
}

/// Whether Fairy's release key signed the executable whose SHA-256 this is.
/// The download is checked against that SHA-256, which ties it to the key.
pub fn verify(sha256: &str, signature: &[u8]) -> Result<()> {
    verify_with(&KEY, sha256, signature)
}

fn verify_with(key: &[u8; 32], sha256: &str, signature: &[u8]) -> Result<()> {
    let signature =
        Signature::from_slice(signature).wrap_err("the update's signature is malformed")?;
    VerifyingKey::from_bytes(key)
        .wrap_err("invalid release key")?
        .verify_strict(message(sha256).as_bytes(), &signature)
        .wrap_err("the update is not signed by Fairy's release key")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_bind_the_release_key_to_the_sha256() {
        use ed25519_dalek::{Signer, SigningKey};
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = key.verifying_key().to_bytes();
        let sha = "a".repeat(64);
        let signature = key.sign(message(&sha).as_bytes()).to_bytes();
        assert!(verify_with(&public, &sha, &signature).is_ok());
        assert!(verify_with(&public, &"b".repeat(64), &signature).is_err());
        assert!(verify_with(&KEY, &sha, &signature).is_err());
        assert!(verify_with(&public, &sha, &signature[..63]).is_err());
    }

    /// Signed with the real key by the same command `scripts/release.sh` runs.
    #[test]
    fn the_release_script_makes_signatures_this_accepts() {
        let signature = include_bytes!("signature-example.sig");
        assert!(verify(&"a".repeat(64), signature).is_ok());
        assert!(verify(&"b".repeat(64), signature).is_err());
    }
}
