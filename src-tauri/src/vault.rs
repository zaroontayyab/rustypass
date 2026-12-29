use crate::crypto::{
    decrypt_dek, decrypt_with_dek, derive_kek, encrypt_dek, encrypt_with_dek, generate_dek,
    random_bytes,
};
use crate::error::Result;
use crate::models::{EncryptedVault, VaultData, VaultMeta, VaultSettings, VAULT_FORMAT_VERSION};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use zeroize::Zeroize;

pub fn vault_dir() -> PathBuf {
    let local = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RustyPass")
        .join("vaults");
    let legacy = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RustyPass")
        .join("vaults");

    // Migrate vaults from the previous roaming location on first run.
    if !local.exists() && legacy.exists() {
        let _ = fs::create_dir_all(&local);
        if let Ok(entries) = fs::read_dir(&legacy) {
            for entry in entries.flatten() {
                let to = local.join(entry.file_name());
                if !to.exists() {
                    let _ = fs::copy(entry.path(), &to);
                }
            }
        }
    }

    local
}

pub fn vault_path(name: &str) -> PathBuf {
    vault_dir().join(format!("{}.rustypass", name))
}

pub fn list_vault_files() -> Vec<String> {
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
    out.sort();
    out
}

fn compute_checksum(data: &[u8]) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

pub fn atomic_write(path: &Path, content: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        f.write_all(content).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        f.sync_all().map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    }
    fs::rename(&tmp, path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    Ok(())
}

pub fn create_vault(name: &str, password: &str) -> Result<(PathBuf, [u8; 32])> {
    if name.is_empty() {
        return Err(crate::error::RustyPassError::InvalidInput("Vault name cannot be empty".into()));
    }
    let path = vault_path(name);
    if path.exists() {
        return Err(crate::error::RustyPassError::VaultAlreadyExists(name.to_string()));
    }

    let salt = random_bytes::<32>();
    let mut kek = derive_kek(password.as_bytes(), &salt)?;
    let dek = generate_dek();
    let encrypted_kek = encrypt_dek(&dek, &kek.bytes)?;

    let data = VaultData::new();
    let plain = serde_json::to_vec(&data).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
    let encrypted_data = encrypt_with_dek(&plain, &dek)?;
    let checksum = compute_checksum(&encrypted_data);

    let vault = EncryptedVault {
        version: VAULT_FORMAT_VERSION,
        salt: salt.to_vec(),
        encrypted_kek,
        encrypted_data,
        checksum,
        settings: VaultSettings::default(),
    };

    let bytes = serde_json::to_vec(&vault).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
    fs::create_dir_all(&vault_dir()).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    atomic_write(&path, &bytes)?;

    // Zeroize sensitive key material
    kek.zeroize();

    Ok((path, dek))
}

pub fn unlock_vault(path: &Path, password: &str) -> Result<(VaultMeta, VaultData, [u8; 32])> {
    let bytes = fs::read(path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    let vault: EncryptedVault = serde_json::from_slice(&bytes).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

    if vault.version != VAULT_FORMAT_VERSION {
        return Err(crate::error::RustyPassError::UnsupportedVersion(vault.version));
    }

    let mut kek = derive_kek(password.as_bytes(), &vault.salt)?;
    let dek = decrypt_dek(&vault.encrypted_kek, &kek.bytes)
        .map_err(|e| match e {
            crate::error::RustyPassError::CryptoError(_) => {
                crate::error::RustyPassError::InvalidPassword
            }
            other => other,
        })?;

    let plain = decrypt_with_dek(&vault.encrypted_data, &dek)?;

    let data: VaultData = serde_json::from_slice(&plain).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

    // Zeroize keys after use
    kek.zeroize();
    let mut plain_zero = plain;
    plain_zero.zeroize();

    // Load meta from the vault file - settings are persisted in EncryptedVault
    let meta = VaultMeta {
        id: path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
        name: path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        version: vault.version,
        recovery_key_salt: None,
        settings: vault.settings,
    };

    Ok((meta, data, dek))
}

pub fn save_vault(path: &Path, data: &VaultData, dek: &[u8; 32], settings: &crate::models::VaultSettings) -> Result<()> {
    let bytes = fs::read(path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    let vault: EncryptedVault = serde_json::from_slice(&bytes).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

    let plain = serde_json::to_vec(data).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
    let encrypted_data = encrypt_with_dek(&plain, dek)?;
    let checksum = compute_checksum(&encrypted_data);

    let updated_vault = EncryptedVault {
        version: VAULT_FORMAT_VERSION,
        salt: vault.salt,
        encrypted_kek: vault.encrypted_kek,
        encrypted_data,
        checksum,
        settings: settings.clone(),
    };

    let bytes = serde_json::to_vec(&updated_vault).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
    atomic_write(path, &bytes)?;

    let mut plain_zero = plain;
    plain_zero.zeroize();

    Ok(())
}

pub fn change_password(path: &Path, old_password: &str, new_password: &str) -> Result<()> {
    let bytes = fs::read(path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    let vault: EncryptedVault = serde_json::from_slice(&bytes).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

    let mut old_kek = derive_kek(old_password.as_bytes(), &vault.salt)?;
    let dek = decrypt_dek(&vault.encrypted_kek, &old_kek.bytes)
        .map_err(|e| match e {
            crate::error::RustyPassError::CryptoError(_) => {
                crate::error::RustyPassError::InvalidPassword
            }
            other => other,
        })?;

    let plain = decrypt_with_dek(&vault.encrypted_data, &dek)?;
    let _data: VaultData = serde_json::from_slice(&plain).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

    // Derive new KEK with new salt
    let new_salt = random_bytes::<32>();
    let mut new_kek = derive_kek(new_password.as_bytes(), &new_salt)?;
    let new_encrypted_kek = encrypt_dek(&dek, &new_kek.bytes)?;

    let updated_vault = EncryptedVault {
        version: VAULT_FORMAT_VERSION,
        salt: new_salt.to_vec(),
        encrypted_kek: new_encrypted_kek,
        encrypted_data: vault.encrypted_data.clone(),
        checksum: compute_checksum(&vault.encrypted_data),
        settings: vault.settings.clone(),
    };

    let bytes = serde_json::to_vec(&updated_vault).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
    atomic_write(path, &bytes)?;

    old_kek.zeroize();
    new_kek.zeroize();
    let mut dek_zero = dek;
    dek_zero.zeroize();
    let mut plain_zero = plain;
    plain_zero.zeroize();

    Ok(())
}

pub fn delete_vault(name: &str) -> Result<()> {
    let path = vault_path(name);
    if !path.exists() {
        return Err(crate::error::RustyPassError::VaultNotFound(name.to_string()));
    }
    fs::remove_file(&path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    Ok(())
}

pub fn rename_vault(old_name: &str, new_name: &str) -> Result<PathBuf> {
    let old_path = vault_path(old_name);
    let new_path = vault_path(new_name);
    if !old_path.exists() {
        return Err(crate::error::RustyPassError::VaultNotFound(old_name.to_string()));
    }
    if new_path.exists() {
        return Err(crate::error::RustyPassError::VaultAlreadyExists(new_name.to_string()));
    }
    fs::rename(&old_path, &new_path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    Ok(new_path)
}

pub fn verify_vault_integrity(path: &Path, password: &str) -> Result<bool> {
    match unlock_vault(path, password) {
        Ok(_) => Ok(true),
        Err(crate::error::RustyPassError::InvalidPassword) => Ok(false),
        Err(crate::error::RustyPassError::VaultCorrupted(_)) | Err(crate::error::RustyPassError::SerializationError(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn get_vault_metadata(path: &Path) -> Result<VaultMeta> {
    let bytes = fs::read(path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
    let vault: EncryptedVault = serde_json::from_slice(&bytes).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

    Ok(VaultMeta {
        id: path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
        name: path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        version: vault.version,
        recovery_key_salt: None,
        settings: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Entry, EntryType, SecretString};
    use tempfile::TempDir;

    fn test_vault_path(dir: &TempDir, name: &str) -> PathBuf {
        dir.path().join(format!("{}.rustypass", name))
    }

    #[test]
    fn test_create_and_unlock_vault() {
        let dir = TempDir::new().unwrap();
        let path = test_vault_path(&dir, "testvault");
        let result = create_vault_inner(&dir, "testvault", "password123");
        assert!(result.is_ok());

        let (meta, data, _) = unlock_vault_inner(&dir, &path, "password123").unwrap();
        assert_eq!(meta.name, "testvault");
        assert!(data.entries.is_empty());
    }

    #[test]
    fn test_wrong_password_fails() {
        let dir = TempDir::new().unwrap();
        let path = test_vault_path(&dir, "testvault2");
        create_vault_inner(&dir, "testvault2", "password123").unwrap();

        let result = unlock_vault_inner(&dir, &path, "wrongpassword");
        assert!(result.is_err());
    }

    #[test]
    fn test_list_vaults() {
        let dir = TempDir::new().unwrap();
        create_vault_inner(&dir, "vault_a", "pass").unwrap();
        create_vault_inner(&dir, "vault_b", "pass").unwrap();
        create_vault_inner(&dir, "vault_c", "pass").unwrap();

        let vaults = list_vault_files_inner(&dir);
        assert_eq!(vaults.len(), 3);
        assert_eq!(vaults, vec!["vault_a", "vault_b", "vault_c"]);
    }

    #[test]
    fn test_delete_vault() {
        let dir = TempDir::new().unwrap();
        let path = test_vault_path(&dir, "todelete");
        create_vault_inner(&dir, "todelete", "pass").unwrap();
        assert!(path.exists());

        delete_vault_inner(&dir, "todelete").unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn test_rename_vault() {
        let dir = TempDir::new().unwrap();
        let old_path = test_vault_path(&dir, "oldname");
        create_vault_inner(&dir, "oldname", "pass").unwrap();

        let new_path = rename_vault_inner(&dir, "oldname", "newname").unwrap();
        assert!(!old_path.exists());
        assert!(new_path.exists());
    }

    #[test]
    fn test_change_password() {
        let dir = TempDir::new().unwrap();
        let path = test_vault_path(&dir, "changepass");
        create_vault_inner(&dir, "changepass", "oldpass").unwrap();

        change_password_inner(&dir, &path, "oldpass", "newpass").unwrap();

        // Old password should fail
        let result = unlock_vault_inner(&dir, &path, "oldpass");
        assert!(result.is_err());

        // New password should work
        let result = unlock_vault_inner(&dir, &path, "newpass");
        assert!(result.is_ok());
    }

    // Helper functions using a custom vault dir
    fn create_vault_inner(dir: &TempDir, name: &str, password: &str) -> Result<(PathBuf, [u8; 32])> {
        if name.is_empty() {
            return Err(crate::error::RustyPassError::InvalidInput("Vault name cannot be empty".into()));
        }
        let path = dir.path().join(format!("{}.rustypass", name));
        if path.exists() {
            return Err(crate::error::RustyPassError::VaultAlreadyExists(name.to_string()));
        }

        let salt = random_bytes::<32>();
        let mut kek = derive_kek(password.as_bytes(), &salt)?;
        let dek = generate_dek();
        let encrypted_kek = encrypt_dek(&dek, &kek.bytes)?;

        let meta = VaultMeta::new(name.to_string());
        let data = VaultData::new();
        let plain = serde_json::to_vec(&data).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
        let encrypted_data = encrypt_with_dek(&plain, &dek)?;
        let checksum = compute_checksum(&encrypted_data);

        let vault = EncryptedVault {
            version: VAULT_FORMAT_VERSION,
            salt: salt.to_vec(),
            encrypted_kek,
            encrypted_data,
            checksum,
            settings: VaultSettings::default(),
        };

        let bytes = serde_json::to_vec(&vault).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
        atomic_write_custom(&path, &bytes)?;

        kek.zeroize();
        let mut dek_copy = dek;

        Ok((path, dek_copy))
    }

    fn unlock_vault_inner(dir: &TempDir, path: &Path, password: &str) -> Result<(VaultMeta, VaultData, [u8; 32])> {
        let bytes = fs::read(path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        let vault: EncryptedVault = serde_json::from_slice(&bytes).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

        if vault.version != VAULT_FORMAT_VERSION {
            return Err(crate::error::RustyPassError::UnsupportedVersion(vault.version));
        }

        let mut kek = derive_kek(password.as_bytes(), &vault.salt)?;
        let dek = decrypt_dek(&vault.encrypted_kek, &kek.bytes)?;

        let plain = decrypt_with_dek(&vault.encrypted_data, &dek)?;
        let data: VaultData = serde_json::from_slice(&plain).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

        kek.zeroize();
        let mut plain_zero = plain;
        plain_zero.zeroize();

        let meta = VaultMeta {
            id: path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
            name: path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            version: vault.version,
            recovery_key_salt: None,
            settings: Default::default(),
        };

        Ok((meta, data, dek))
    }

    fn list_vault_files_inner(dir: &TempDir) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(rd) = fs::read_dir(dir.path()) {
            for e in rd.flatten() {
                if let Some(n) = e.file_name().to_str() {
                    if n.ends_with(".rustypass") {
                        out.push(n.trim_end_matches(".rustypass").to_string());
                    }
                }
            }
        }
        out.sort();
        out
    }

    fn delete_vault_inner(dir: &TempDir, name: &str) -> Result<()> {
        let path = dir.path().join(format!("{}.rustypass", name));
        if !path.exists() {
            return Err(crate::error::RustyPassError::VaultNotFound(name.to_string()));
        }
        fs::remove_file(&path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        Ok(())
    }

    fn rename_vault_inner(dir: &TempDir, old_name: &str, new_name: &str) -> Result<PathBuf> {
        let old_path = dir.path().join(format!("{}.rustypass", old_name));
        let new_path = dir.path().join(format!("{}.rustypass", new_name));
        if !old_path.exists() {
            return Err(crate::error::RustyPassError::VaultNotFound(old_name.to_string()));
        }
        if new_path.exists() {
            return Err(crate::error::RustyPassError::VaultAlreadyExists(new_name.to_string()));
        }
        fs::rename(&old_path, &new_path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        Ok(new_path)
    }

    fn change_password_inner(dir: &TempDir, path: &Path, old_password: &str, new_password: &str) -> Result<()> {
        let bytes = fs::read(path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        let vault: EncryptedVault = serde_json::from_slice(&bytes).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;

        let mut old_kek = derive_kek(old_password.as_bytes(), &vault.salt)?;
        let dek = decrypt_dek(&vault.encrypted_kek, &old_kek.bytes)?;

        let new_salt = random_bytes::<32>();
        let mut new_kek = derive_kek(new_password.as_bytes(), &new_salt)?;
        let new_encrypted_kek = encrypt_dek(&dek, &new_kek.bytes)?;

        let updated_vault = EncryptedVault {
            version: VAULT_FORMAT_VERSION,
            salt: new_salt.to_vec(),
            encrypted_kek: new_encrypted_kek,
            encrypted_data: vault.encrypted_data.clone(),
            checksum: compute_checksum(&vault.encrypted_data),
            settings: vault.settings.clone(),
        };

        let bytes = serde_json::to_vec(&updated_vault).map_err(|e| crate::error::RustyPassError::SerializationError(e.to_string()))?;
        atomic_write_custom(path, &bytes)?;

        old_kek.zeroize();
        new_kek.zeroize();
        let mut dek_zero = dek;
        dek_zero.zeroize();

        Ok(())
    }

    fn atomic_write_custom(path: &Path, content: &[u8]) -> Result<()> {
        let tmp = path.with_extension("tmp");
        {
            let mut f = fs::File::create(&tmp).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
            f.write_all(content).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
            f.sync_all().map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        }
        fs::rename(&tmp, path).map_err(|e| crate::error::RustyPassError::IoError(e.to_string()))?;
        Ok(())
    }

    #[test]
    fn test_vault_save_load_and_export_roundtrip() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = test_vault_path(&dir, "roundtrip");

        create_vault_inner(&dir, "roundtrip", "pass123").unwrap();
        let (meta, mut data, dek) = unlock_vault_inner(&dir, &path, "pass123").unwrap();

        let mut entry = Entry {
            id: "e-1".to_string(),
            entry_type: EntryType::Login,
            title: "Roundtrip Login".to_string(),
            username: Some("user".to_string()),
            password: Some(SecretString("pass".to_string())),
            url: None,
            email: None,
            notes: None,
            folder_id: None,
            tags: vec!["tag1".to_string()],
            favorite: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            cardholder: None,
            card_number: None,
            expiry_date: None,
            cvv: None,
            full_name: None,
            phone: None,
            address: None,
            date_of_birth: None,
            network_name: None,
            security_type: None,
            host: None,
            port: None,
            private_key: None,
            public_key: None,
            passphrase: None,
            product_name: None,
            license_key: None,
            vendor: None,
            purchase_date: None,
            license_expiry_date: None,
            custom_fields: vec![],
        };
        data.entries.push(entry);

        let settings = meta.settings.clone();
        save_vault(&path, &data, &dek, &settings).unwrap();

        let (meta2, data2, _) = unlock_vault_inner(&dir, &path, "pass123").unwrap();
        assert_eq!(data2.entries.len(), 1);
        assert_eq!(data2.entries[0].title, "Roundtrip Login");
        assert_eq!(
            data2.entries[0].password.as_ref().map(|s| s.0.clone()),
            Some("pass".to_string())
        );
        assert_eq!(data2.entries[0].tags, vec!["tag1".to_string()]);

        // Export from the live vault data and import it back.
        let json = crate::export::export_json(&meta2, &data2).unwrap();
        let parsed = crate::import::parse_import(json.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].title, "Roundtrip Login");
        assert_eq!(
            parsed.entries[0].password.as_ref().map(|s| s.0.clone()),
            Some("pass".to_string())
        );
        assert_eq!(parsed.source_vault_name.as_deref(), Some("roundtrip"));
    }
}
