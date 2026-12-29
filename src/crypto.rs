use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use rand::RngCore;
use sha2::{Digest, Sha256};

const NONCE_LEN: usize = 12;

/// Application-layer AES-256-GCM field vault.
/// Every encrypted column stores `nonce (12B) || ciphertext || gcm_tag (16B)`
/// authenticated against the caller's `owner_hash` as AAD so rows cannot be
/// swapped across sessions or tampered with at rest.
#[derive(Clone)]
pub struct Vault {
    cipher: Aes256Gcm,
}

impl Vault {
    /// Derives a 256-bit key from a base64-encoded 32-byte key (or SHA-256 of any passphrase).
    pub fn from_secret(secret: &str) -> Self {
        let trimmed = secret.trim();
        let raw_key: [u8; 32] = STANDARD
            .decode(trimmed)
            .ok()
            .and_then(|bytes| bytes.try_into().ok())
            .unwrap_or_else(|| {
                let mut h = Sha256::new();
                h.update(b"alumnx-fde-aes256gcm-v1:");
                h.update(trimmed.as_bytes());
                h.finalize().into()
            });
        let key = Key::<Aes256Gcm>::from_slice(&raw_key);
        Self {
            cipher: Aes256Gcm::new(key),
        }
    }

    pub fn encrypt(&self, plaintext: &[u8], aad: &[u8]) -> Result<Vec<u8>, &'static str> {
        let mut nonce_bytes = [0u8; NONCE_LEN];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ct = self
            .cipher
            .encrypt(nonce, Payload { msg: plaintext, aad })
            .map_err(|_| "Encryption failed")?;
        let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ct);
        Ok(out)
    }

    pub fn decrypt(&self, blob: &[u8], aad: &[u8]) -> Result<Vec<u8>, &'static str> {
        if blob.len() < NONCE_LEN + 16 {
            return Err("Corrupt ciphertext");
        }
        let (nonce_bytes, ct) = blob.split_at(NONCE_LEN);
        let nonce = Nonce::from_slice(nonce_bytes);
        self.cipher
            .decrypt(nonce, Payload { msg: ct, aad })
            .map_err(|_| "Decryption or authentication failed")
    }

    pub fn encrypt_str(&self, text: &str, aad: &[u8]) -> Result<Vec<u8>, &'static str> {
        self.encrypt(text.as_bytes(), aad)
    }

    pub fn decrypt_string(&self, blob: &[u8], aad: &[u8]) -> Result<String, &'static str> {
        let bytes = self.decrypt(blob, aad)?;
        String::from_utf8(bytes).map_err(|_| "Invalid UTF-8 plaintext")
    }
}

/// Deterministic SHA-256 hash of a session UUID (or verified Neon Auth subject).
pub fn owner_hash_bytes(identity: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(identity.as_bytes());
    h.finalize().into()
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_aad_isolation() {
        let vault = Vault::from_secret("unit-test-master-key-alumnx-fde");
        let owner_a = owner_hash_bytes("session-a");
        let owner_b = owner_hash_bytes("session-b");

        let enc = vault.encrypt_str("What is the Accelerator fee?", &owner_a).unwrap();
        assert_ne!(enc, b"What is the Accelerator fee?");
        assert_eq!(
            vault.decrypt_string(&enc, &owner_a).unwrap(),
            "What is the Accelerator fee?"
        );
        // Cross-session AAD mismatch must fail authentication
        assert!(vault.decrypt_string(&enc, &owner_b).is_err());

        // Single-bit tamper must fail GCM tag verification
        let mut tampered = enc.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(vault.decrypt_string(&tampered, &owner_a).is_err());
    }

    #[test]
    fn unique_nonces_prevent_ciphertext_equality() {
        let vault = Vault::from_secret("unit-test-master-key-alumnx-fde");
        let aad = owner_hash_bytes("same-owner");
        let a = vault.encrypt_str("identical message", &aad).unwrap();
        let b = vault.encrypt_str("identical message", &aad).unwrap();
        assert_ne!(a, b);
    }
}
