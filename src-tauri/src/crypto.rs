use crate::error::Result;
use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng},
    XChaCha20Poly1305, XNonce,
};
use rand::RngCore;
use zeroize::Zeroize;

const VAULT_VERSION: u32 = 2;
pub(crate) const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;
const SALT_LEN: usize = 32;

pub struct DerivedKey {
    pub bytes: [u8; KEY_LEN],
}

impl Zeroize for DerivedKey {
    fn zeroize(&mut self) {
        self.bytes.zeroize();
    }
}

impl Drop for DerivedKey {
    fn drop(&mut self) {
        self.zeroize();
    }
}

pub struct KeyPair {
    pub kek: DerivedKey,
    pub dek: [u8; KEY_LEN],
}

impl Zeroize for KeyPair {
    fn zeroize(&mut self) {
        self.kek.zeroize();
        self.dek.zeroize();
    }
}

impl Drop for KeyPair {
    fn drop(&mut self) {
        self.zeroize();
    }
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    OsRng.fill_bytes(&mut buf);
    buf
}

pub fn derive_kek(password: &[u8], salt: &[u8]) -> Result<DerivedKey> {
    let mut out = [0u8; KEY_LEN];
    Argon2::default()
        .hash_password_into(password, salt, &mut out)
        .map_err(|e| crate::error::RustyPassError::CryptoError(e.to_string()))?;
    Ok(DerivedKey { bytes: out })
}

pub fn verify_kek(password: &[u8], salt: &[u8], expected: &[u8; KEY_LEN]) -> Result<()> {
    let derived = derive_kek(password, salt)?;
    if derived.bytes != *expected {
        return Err(crate::error::RustyPassError::InvalidPassword);
    }
    Ok(())
}

pub fn generate_dek() -> [u8; KEY_LEN] {
    random_bytes::<KEY_LEN>()
}

pub fn encrypt_with_dek(plaintext: &[u8], dek: &[u8; KEY_LEN]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(dek.into());
    let nonce_bytes = random_bytes::<NONCE_LEN>();
    let nonce = XNonce::from_slice(&nonce_bytes);
    let ct = cipher.encrypt(nonce, plaintext).map_err(|e| crate::error::RustyPassError::CryptoError(e.to_string()))?;
    let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ct);
    Ok(out)
}

pub fn decrypt_with_dek(ciphertext: &[u8], dek: &[u8; KEY_LEN]) -> Result<Vec<u8>> {
    if ciphertext.len() < NONCE_LEN {
        return Err(crate::error::RustyPassError::CryptoError("ciphertext too short".into()));
    }
    let (nonce_bytes, ct) = ciphertext.split_at(NONCE_LEN);
    let cipher = XChaCha20Poly1305::new(dek.into());
    let nonce = XNonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, ct)
        .map_err(|e| crate::error::RustyPassError::CryptoError(e.to_string()))
}

pub fn encrypt_dek(dek: &[u8; KEY_LEN], kek: &[u8; KEY_LEN]) -> Result<Vec<u8>> {
    encrypt_with_dek(dek, kek)
}

pub fn decrypt_dek(ciphertext: &[u8], kek: &[u8; KEY_LEN]) -> Result<[u8; KEY_LEN]> {
    let plain = decrypt_with_dek(ciphertext, kek)?;
    if plain.len() != KEY_LEN {
        return Err(crate::error::RustyPassError::CryptoError("invalid DEK length".into()));
    }
    let mut out = [0u8; KEY_LEN];
    out.copy_from_slice(&plain);
    Ok(out)
}

pub fn derive_recovery_key(recovery_phrase: &[u8], salt: &[u8]) -> Result<DerivedKey> {
    derive_kek(recovery_phrase, salt)
}
