use crate::error::RustyPassError;
use crate::models::{Entry, EntryType, Folder, Tag, VaultData, VaultMeta};
use crate::vault::vault_path;
use serde::{Deserialize, Serialize};
use std::io::Write;
use zeroize::Zeroize;

#[derive(Serialize, Deserialize)]
pub struct ExportEnvelope {
    pub format: String,
    pub version: u32,
    pub exported_at: String,
    pub vault_name: String,
    pub entries: Vec<Entry>,
    pub folders: Vec<Folder>,
    pub tags: Vec<Tag>,
}

pub const EXPORT_VERSION: u32 = 1;

pub fn build_export_envelope(meta: &VaultMeta, data: &VaultData) -> ExportEnvelope {
    ExportEnvelope {
        format: "rustypass-export".to_string(),
        version: EXPORT_VERSION,
        exported_at: chrono::Utc::now().to_rfc3339(),
        vault_name: meta.name.clone(),
        entries: data.entries.clone(),
        folders: data.folders.clone(),
        tags: data.tags.clone(),
    }
}

pub fn export_json(meta: &VaultMeta, data: &VaultData) -> Result<String, RustyPassError> {
    let envelope = build_export_envelope(meta, data);
    serde_json::to_string_pretty(&envelope)
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))
}

pub fn export_csv(meta: &VaultMeta, data: &VaultData) -> Result<String, RustyPassError> {
    let mut wtr = Vec::new();
    // Header
    let headers = [
        "id", "entry_type", "title", "username", "password", "url", "email", "notes",
        "folder_id", "tags", "favorite", "created_at", "updated_at",
        "cardholder", "card_number", "expiry_date", "cvv",
        "full_name", "phone", "address", "date_of_birth",
        "network_name", "security_type",
        "host", "port", "private_key", "public_key", "passphrase",
        "product_name", "license_key", "vendor", "purchase_date", "license_expiry_date",
        "custom_fields",
    ];
    write_csv_row(&mut wtr, &headers);
    for entry in &data.entries {
        let tags = entry.tags.join(";");
        let custom_fields = serde_json::to_string(&entry.custom_fields).unwrap_or_default();
        let row = [
            entry.id.clone(),
            format!("{:?}", entry.entry_type),
            entry.title.clone(),
            entry.username.clone().unwrap_or_default(),
            entry.password.as_ref().map(|s| s.0.clone()).unwrap_or_default(),
            entry.url.clone().unwrap_or_default(),
            entry.email.clone().unwrap_or_default(),
            entry.notes.clone().unwrap_or_default(),
            entry.folder_id.clone().unwrap_or_default(),
            tags,
            entry.favorite.to_string(),
            entry.created_at.to_rfc3339(),
            entry.updated_at.to_rfc3339(),
            entry.cardholder.clone().unwrap_or_default(),
            entry.card_number.as_ref().map(|s| s.0.clone()).unwrap_or_default(),
            entry.expiry_date.clone().unwrap_or_default(),
            entry.cvv.as_ref().map(|s| s.0.clone()).unwrap_or_default(),
            entry.full_name.clone().unwrap_or_default(),
            entry.phone.clone().unwrap_or_default(),
            entry.address.clone().unwrap_or_default(),
            entry.date_of_birth.clone().unwrap_or_default(),
            entry.network_name.clone().unwrap_or_default(),
            entry.security_type.clone().unwrap_or_default(),
            entry.host.clone().unwrap_or_default(),
            entry.port.map(|p| p.to_string()).unwrap_or_default(),
            entry.private_key.as_ref().map(|s| s.0.clone()).unwrap_or_default(),
            entry.public_key.clone().unwrap_or_default(),
            entry.passphrase.as_ref().map(|s| s.0.clone()).unwrap_or_default(),
            entry.product_name.clone().unwrap_or_default(),
            entry.license_key.as_ref().map(|s| s.0.clone()).unwrap_or_default(),
            entry.vendor.clone().unwrap_or_default(),
            entry.purchase_date.clone().unwrap_or_default(),
            entry.license_expiry_date.clone().unwrap_or_default(),
            custom_fields,
        ];
        let row_refs: Vec<&str> = row.iter().map(|s| s.as_str()).collect();
        write_csv_row(&mut wtr, &row_refs);
    }
    String::from_utf8(wtr).map_err(|e| RustyPassError::SerializationError(e.to_string()))
}

fn write_csv_row(wtr: &mut Vec<u8>, fields: &[&str]) {
    let mut line = String::new();
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        // CSV escaping: quote if contains comma, quote, or newline
        if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
            let escaped = field.replace('"', "\"\"");
            line.push('"');
            line.push_str(&escaped);
            line.push('"');
        } else {
            line.push_str(field);
        }
    }
    line.push('\n');
    wtr.extend_from_slice(line.as_bytes());
}

pub fn export_encrypted_json(
    meta: &VaultMeta,
    data: &VaultData,
    password: &str,
) -> Result<String, RustyPassError> {
    use crate::crypto::{derive_kek, encrypt_with_dek, generate_dek, encrypt_dek};
    use base64::{Engine as _, engine::general_purpose};

    let json = export_json(meta, data)?;
    let salt = crate::crypto::random_bytes::<32>();
    let mut kek = derive_kek(password.as_bytes(), &salt)?;
    let dek = generate_dek();
    let encrypted_kek = encrypt_dek(&dek, &kek.bytes)?;
    let encrypted_data = encrypt_with_dek(json.as_bytes(), &dek)?;

    let payload = serde_json::json!({
        "format": "rustypass-encrypted-export",
        "version": EXPORT_VERSION,
        "salt": general_purpose::STANDARD.encode(&salt),
        "encrypted_kek": general_purpose::STANDARD.encode(&encrypted_kek),
        "encrypted_data": general_purpose::STANDARD.encode(&encrypted_data),
    });

    kek.zeroize();
    Ok(payload.to_string())
}

pub fn decrypt_encrypted_export(password: &str, payload_json: &str) -> Result<String, RustyPassError> {
    use crate::crypto::{decrypt_dek, decrypt_with_dek, derive_kek};
    use base64::{Engine as _, engine::general_purpose};

    let payload: serde_json::Value = serde_json::from_str(payload_json)
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))?;

    let salt = general_purpose::STANDARD.decode(payload["salt"].as_str().unwrap_or(""))
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))?;
    let encrypted_kek = general_purpose::STANDARD.decode(payload["encrypted_kek"].as_str().unwrap_or(""))
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))?;
    let encrypted_data = general_purpose::STANDARD.decode(payload["encrypted_data"].as_str().unwrap_or(""))
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))?;

    let mut kek = derive_kek(password.as_bytes(), &salt)?;
    let dek = decrypt_dek(&encrypted_kek, &kek.bytes)
        .map_err(|_| RustyPassError::InvalidPassword)?;
    let plain = decrypt_with_dek(&encrypted_data, &dek)?;
    kek.zeroize();

    String::from_utf8(plain).map_err(|e| RustyPassError::SerializationError(e.to_string()))
}

// Minimal ZIP writer (no external crate needed)
pub fn create_zip(entries: &[(&str, &[u8])]) -> Result<Vec<u8>, RustyPassError> {
    // Simple ZIP with stored (uncompressed) entries
    let mut buf = Vec::new();
    let mut central_dir = Vec::new();
    let mut offset = 0u32;

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32(data);
        let size = data.len() as u32;

        // Local file header
        buf.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]); // signature
        buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
        buf.extend_from_slice(&0u16.to_le_bytes()); // general purpose bit flag
        buf.extend_from_slice(&0u16.to_le_bytes()); // compression method (stored)
        buf.extend_from_slice(&0u16.to_le_bytes()); // last mod time
        buf.extend_from_slice(&0u16.to_le_bytes()); // last mod date
        buf.extend_from_slice(&crc.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes()); // compressed size
        buf.extend_from_slice(&size.to_le_bytes()); // uncompressed size
        buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(&0u16.to_le_bytes()); // extra field length
        buf.extend_from_slice(name_bytes);
        buf.extend_from_slice(data);

        // Central directory entry
        let mut cd_entry = Vec::new();
        cd_entry.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]); // signature
        cd_entry.extend_from_slice(&20u16.to_le_bytes()); // version made by
        cd_entry.extend_from_slice(&20u16.to_le_bytes()); // version needed
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // general purpose bit flag
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // compression method
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // last mod time
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // last mod date
        cd_entry.extend_from_slice(&crc.to_le_bytes());
        cd_entry.extend_from_slice(&size.to_le_bytes()); // compressed size
        cd_entry.extend_from_slice(&size.to_le_bytes()); // uncompressed size
        cd_entry.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // extra field length
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // file comment length
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // disk number start
        cd_entry.extend_from_slice(&0u16.to_le_bytes()); // internal file attributes
        cd_entry.extend_from_slice(&0u32.to_le_bytes()); // external file attributes
        cd_entry.extend_from_slice(&offset.to_le_bytes());
        cd_entry.extend_from_slice(name_bytes);
        central_dir.extend_from_slice(&cd_entry);

        offset += 30 + name_bytes.len() as u32 + size;
    }

    let cd_offset = buf.len() as u32;
    buf.extend_from_slice(&central_dir);
    let cd_size = central_dir.len() as u32;

    // End of central directory record
    buf.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]); // signature
    buf.extend_from_slice(&0u16.to_le_bytes()); // number of this disk
    buf.extend_from_slice(&0u16.to_le_bytes()); // number of disk with central dir
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes()); // total entries on this disk
    buf.extend_from_slice(&(entries.len() as u16).to_le_bytes()); // total entries
    buf.extend_from_slice(&cd_size.to_le_bytes());
    buf.extend_from_slice(&cd_offset.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes()); // comment length

    Ok(buf)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for &byte in data {
        let mut c = crc ^ (byte as u32);
        for _ in 0..8 {
            if c & 1 == 1 {
                c = 0xEDB88320 ^ (c >> 1);
            } else {
                c >>= 1;
            }
        }
        crc = c;
    }
    crc ^ 0xFFFFFFFF
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CustomField, CustomFieldType, SecretString};
    use chrono::Utc;

    fn test_meta() -> VaultMeta {
        VaultMeta {
            id: "vault1".to_string(),
            name: "Test Vault".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 2,
            recovery_key_salt: None,
            settings: Default::default(),
        }
    }

    fn test_data() -> VaultData {
        let entry = Entry {
            id: "entry1".to_string(),
            entry_type: EntryType::Login,
            title: "Test Entry".to_string(),
            username: Some("user1".to_string()),
            password: Some(SecretString("pass1".to_string())),
            url: Some("https://example.com".to_string()),
            email: Some("user@example.com".to_string()),
            notes: Some("test notes".to_string()),
            folder_id: None,
            tags: vec!["tag1".to_string()],
            favorite: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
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
            custom_fields: vec![CustomField {
                id: "cf1".to_string(),
                name: "custom".to_string(),
                value: SecretString("custom_val".to_string()),
                field_type: CustomFieldType::Text,
            }],
        };
        let entry2 = Entry {
            id: "entry2".to_string(),
            entry_type: EntryType::SecureNote,
            title: "Note Entry".to_string(),
            username: None,
            password: None,
            url: None,
            email: None,
            notes: Some("secure note".to_string()),
            folder_id: None,
            tags: vec![],
            favorite: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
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
        VaultData {
            entries: vec![entry, entry2],
            folders: vec![Folder {
                id: "f1".to_string(),
                name: "Test Folder".to_string(),
                parent_id: None,
                created_at: Utc::now(),
            }],
            tags: vec![Tag {
                id: "t1".to_string(),
                name: "tag1".to_string(),
                color: Some("#ff0000".to_string()),
                created_at: Utc::now(),
            }],
        }
    }

    #[test]
    fn test_export_json() {
        let meta = test_meta();
        let data = test_data();
        let json = export_json(&meta, &data).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["format"], "rustypass-export");
        assert_eq!(parsed["version"], 1);
        assert_eq!(parsed["vault_name"], "Test Vault");
        assert_eq!(parsed["entries"].as_array().unwrap().len(), 2);
        assert_eq!(parsed["entries"][0]["id"], "entry1");
        assert_eq!(parsed["entries"][0]["title"], "Test Entry");
        assert_eq!(parsed["entries"][1]["id"], "entry2");
        assert_eq!(parsed["entries"][1]["entry_type"], "SecureNote");
    }

    #[test]
    fn test_export_csv() {
        let meta = test_meta();
        let data = test_data();
        let csv = export_csv(&meta, &data).unwrap();
        let lines: Vec<&str> = csv.lines().collect();
        assert!(lines.len() > 1, "CSV should have header + data rows");
        // Header check
        assert!(lines[0].contains("id"));
        assert!(lines[0].contains("entry_type"));
        assert!(lines[0].contains("title"));
        assert!(lines[0].contains("password"));
        assert!(lines[0].contains("custom_fields"));
        // Data rows contain entries
        assert!(csv.contains("entry1"));
        assert!(csv.contains("Test Entry"));
        assert!(csv.contains("entry2"));
        assert!(csv.contains("Note Entry"));
        // Check escaping: entry1 has a tag "tag1" with no special chars
        assert!(csv.contains("tag1"));
        // Verify password is plaintext in CSV
        assert!(csv.contains("pass1"));
    }

    #[test]
    fn test_export_csv_special_chars() {
        let meta = test_meta();
        let mut data = test_data();
        // Add entry with comma and quote in title
        let entry = Entry {
            id: "entry3".to_string(),
            entry_type: EntryType::Login,
            title: "Entry, with \"quotes\"".to_string(),
            username: None,
            password: None,
            url: None,
            email: None,
            notes: None,
            folder_id: None,
            tags: vec![],
            favorite: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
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
        let csv = export_csv(&meta, &data).unwrap();
        // Should contain the escaped entry
        assert!(csv.contains("Entry, with \"\"quotes\"\""));
    }

    #[test]
    fn test_export_encrypted_json_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let password = "testpassword123";
        let encrypted = export_encrypted_json(&meta, &data, password).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&encrypted).unwrap();
        assert_eq!(parsed["format"], "rustypass-encrypted-export");
        assert_eq!(parsed["version"], 1);

        // Correct password should decrypt
        let decrypted = decrypt_encrypted_export(password, &encrypted).unwrap();
        let re_parsed: serde_json::Value = serde_json::from_str(&decrypted).unwrap();
        assert_eq!(re_parsed["format"], "rustypass-export");
        assert_eq!(re_parsed["vault_name"], "Test Vault");
        assert_eq!(re_parsed["entries"].as_array().unwrap().len(), 2);
        // Password is preserved
        assert_eq!(re_parsed["entries"][0]["password"], "pass1");
    }

    #[test]
    fn test_export_encrypted_json_wrong_password() {
        let meta = test_meta();
        let data = test_data();
        let encrypted = export_encrypted_json(&meta, &data, "correct_password").unwrap();
        // Wrong password should fail
        let result = decrypt_encrypted_export("wrong_password", &encrypted);
        assert!(result.is_err());
    }

    #[test]
    fn test_export_empty_vault() {
        let meta = test_meta();
        let data = VaultData {
            entries: vec![],
            folders: vec![],
            tags: vec![],
        };
        let json = export_json(&meta, &data).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["entries"].as_array().unwrap().len(), 0);

        let csv = export_csv(&meta, &data).unwrap();
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 1, "Empty vault should have only header row");
    }

    #[test]
    fn test_export_zip() {
        let entries = vec![("test.txt", b"hello world".as_slice())];
        let zip = create_zip(&entries).unwrap();
        // ZIP signature
        assert_eq!(&zip[0..4], &[0x50, 0x4b, 0x03, 0x04]);
        // End of central directory signature
        assert_eq!(&zip[zip.len() - 22..zip.len() - 18], &[0x50, 0x4b, 0x05, 0x06]);
        // ZIP should contain test.txt
        assert!(zip.windows(8).any(|w| w == b"test.txt"));
    }

    #[test]
    fn test_export_unicode() {
        let meta = test_meta();
        let mut data = test_data();
        let entry = Entry {
            id: "entry_unicode".to_string(),
            entry_type: EntryType::Login,
            title: "测试入口".to_string(),
            username: Some("用户名".to_string()),
            password: Some(SecretString("密码".to_string())),
            url: None,
            email: None,
            notes: Some("备注".to_string()),
            folder_id: None,
            tags: vec!["标签".to_string()],
            favorite: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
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
        let json = export_json(&meta, &data).unwrap();
        assert!(json.contains("测试入口"));
        assert!(json.contains("用户名"));
        assert!(json.contains("密码"));

        let csv = export_csv(&meta, &data).unwrap();
        assert!(csv.contains("测试入口"));
        assert!(csv.contains("密码"));
    }
}
