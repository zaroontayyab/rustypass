use crate::crypto;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct VaultHeader {
    pub version: u32,
    pub salt: Vec<u8>,
    pub nonce_prefix: Vec<u8>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct VaultData {
    pub entries: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct VaultFile {
    pub header: VaultHeader,
    pub ciphertext: Vec<u8>,
}

pub fn vault_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RustyPass")
        .join("vaults")
}

pub fn create_vault(name: &str, password: &str) -> Result<PathBuf, String> {
    let salt = crypto::random_bytes::<32>();
    let key = crypto::derive_key(password.as_bytes(), &salt)?;
    let data = VaultData::default();
    let plain = serde_json::to_vec(&data).map_err(|e| e.to_string())?;
    let ct = crypto::encrypt(&plain, &key.bytes)?;
    let vault = VaultFile {
        header: VaultHeader {
            version: 1,
            salt: salt.to_vec(),
            nonce_prefix: vec![],
        },
        ciphertext: ct,
    };
    let bytes = serde_json::to_vec(&vault).map_err(|e| e.to_string())?;
    let dir = vault_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.rustypass", name));
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn unlock_vault(path: &PathBuf, password: &str) -> Result<VaultData, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let vault: VaultFile = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let key = crypto::derive_key(password.as_bytes(), &vault.header.salt)?;
    let plain = crypto::decrypt(&vault.ciphertext, &key.bytes)?;
    let data: VaultData = serde_json::from_slice(&plain).map_err(|e| e.to_string())?;
    Ok(data)
}

pub fn list_vaults() -> Vec<String> {
    let dir = vault_dir();
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                if n.ends_with(".rustypass") {
                    out.push(n.trim_end_matches(".rustypass").to_string());
                }
            }
        }
    }
    out
}
