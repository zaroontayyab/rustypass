use crate::error::{Result, RustyPassError};
use crate::models::{Entry, Folder, Tag, VaultData, VaultMeta};
use base64::{Engine as _, engine::general_purpose};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashSet;
use std::io::Write;
use zeroize::Zeroize;

pub const EXPORT_FORMAT: &str = "rustypass-export";
pub const ENCRYPTED_EXPORT_FORMAT: &str = "rustypass-encrypted-export";
pub const ZIP_EXPORT_FORMAT: &str = "rustypass-zip-export";
pub const EXPORT_VERSION: u32 = 2;

#[derive(Serialize, Deserialize, Clone)]
pub struct ExportEnvelope {
    pub format: String,
    pub version: u32,
    pub exported_at: String,
    pub vault_id: String,
    pub vault_name: String,
    pub entries: Vec<Entry>,
    pub folders: Vec<Folder>,
    pub tags: Vec<Tag>,
}

/// Build the versioned, structured JSON envelope for a single vault.
///
/// The envelope is the canonical payload for plain JSON and encrypted JSON
/// exports. It contains every entry, folder, and tag in the selected vault and
/// deliberately contains no data from any other vault.
pub fn build_export_envelope(meta: &VaultMeta, data: &VaultData) -> ExportEnvelope {
    ExportEnvelope {
        format: EXPORT_FORMAT.to_string(),
        version: EXPORT_VERSION,
        exported_at: chrono::Utc::now().to_rfc3339(),
        vault_id: meta.id.clone(),
        vault_name: meta.name.clone(),
        entries: data.entries.clone(),
        folders: data.folders.clone(),
        tags: data.tags.clone(),
    }
}

pub fn export_json(meta: &VaultMeta, data: &VaultData) -> Result<String> {
    let envelope = build_export_envelope(meta, data);
    serde_json::to_string_pretty(&envelope)
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))
}

type CsvCell<'a> = Cow<'a, str>;

const CSV_COLUMNS: &[&str] = &[
    "record_type",
    "vault_name",
    "id",
    "entry_type",
    "title",
    "username",
    "password",
    "url",
    "email",
    "notes",
    "folder_id",
    "tags",
    "favorite",
    "created_at",
    "updated_at",
    "cardholder",
    "card_number",
    "expiry_date",
    "cvv",
    "full_name",
    "phone",
    "address",
    "date_of_birth",
    "network_name",
    "security_type",
    "host",
    "port",
    "private_key",
    "public_key",
    "passphrase",
    "product_name",
    "license_key",
    "vendor",
    "purchase_date",
    "license_expiry_date",
    "custom_fields",
    "folder_name",
    "folder_parent_id",
    "tag_name",
    "tag_color",
];

fn csv_header_row() -> Vec<CsvCell<'static>> {
    CSV_COLUMNS.iter().map(|column| Cow::Borrowed(*column)).collect()
}

fn csv_entry_row<'a>(entry: &'a Entry, vault_name: &'a str) -> Result<Vec<CsvCell<'a>>> {
    let tags = serde_json::to_string(&entry.tags)?;
    let custom_fields = serde_json::to_string(&entry.custom_fields)?;
    let port = entry.port.map(|p| p.to_string());

    Ok(vec![
        Cow::Borrowed("entry"),
        Cow::Borrowed(vault_name),
        Cow::Borrowed(&entry.id),
        Cow::Owned(format!("{:?}", entry.entry_type)),
        Cow::Borrowed(&entry.title),
        Cow::Borrowed(entry.username.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.password.as_ref().map(|s| s.0.as_str()).unwrap_or("")),
        Cow::Borrowed(entry.url.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.email.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.notes.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.folder_id.as_deref().unwrap_or("")),
        Cow::Owned(tags),
        Cow::Borrowed(if entry.favorite { "true" } else { "false" }),
        Cow::Owned(entry.created_at.to_rfc3339()),
        Cow::Owned(entry.updated_at.to_rfc3339()),
        Cow::Borrowed(entry.cardholder.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.card_number.as_ref().map(|s| s.0.as_str()).unwrap_or("")),
        Cow::Borrowed(entry.expiry_date.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.cvv.as_ref().map(|s| s.0.as_str()).unwrap_or("")),
        Cow::Borrowed(entry.full_name.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.phone.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.address.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.date_of_birth.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.network_name.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.security_type.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.host.as_deref().unwrap_or("")),
        Cow::Owned(port.unwrap_or_default()),
        Cow::Borrowed(entry.private_key.as_ref().map(|s| s.0.as_str()).unwrap_or("")),
        Cow::Borrowed(entry.public_key.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.passphrase.as_ref().map(|s| s.0.as_str()).unwrap_or("")),
        Cow::Borrowed(entry.product_name.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.license_key.as_ref().map(|s| s.0.as_str()).unwrap_or("")),
        Cow::Borrowed(entry.vendor.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.purchase_date.as_deref().unwrap_or("")),
        Cow::Borrowed(entry.license_expiry_date.as_deref().unwrap_or("")),
        Cow::Owned(custom_fields),
        Cow::Borrowed(""),
        Cow::Borrowed(""),
        Cow::Borrowed(""),
        Cow::Borrowed(""),
    ])
}

fn csv_folder_row<'a>(folder: &'a Folder, vault_name: &'a str) -> Vec<CsvCell<'a>> {
    let mut row: Vec<CsvCell<'a>> = vec![Cow::Borrowed(""); CSV_COLUMNS.len()];
    row[0] = Cow::Borrowed("folder");
    row[1] = Cow::Borrowed(vault_name);
    row[2] = Cow::Borrowed(&folder.id);
    row[13] = Cow::Owned(folder.created_at.to_rfc3339());
    row[36] = Cow::Borrowed(&folder.name);
    row[37] = Cow::Borrowed(folder.parent_id.as_deref().unwrap_or(""));
    row
}

fn csv_tag_row<'a>(tag: &'a Tag, vault_name: &'a str) -> Vec<CsvCell<'a>> {
    let mut row: Vec<CsvCell<'a>> = vec![Cow::Borrowed(""); CSV_COLUMNS.len()];
    row[0] = Cow::Borrowed("tag");
    row[1] = Cow::Borrowed(vault_name);
    row[2] = Cow::Borrowed(&tag.id);
    row[13] = Cow::Owned(tag.created_at.to_rfc3339());
    row[38] = Cow::Borrowed(&tag.name);
    row[39] = Cow::Borrowed(tag.color.as_deref().unwrap_or(""));
    row
}

fn write_csv_row(wtr: &mut Vec<u8>, fields: &[CsvCell<'_>]) {
    let mut line = String::new();
    for (i, field) in fields.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        let value: &str = field;
        if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
            let escaped = value.replace('"', "\"\"");
            line.push('"');
            line.push_str(&escaped);
            line.push('"');
        } else {
            line.push_str(value);
        }
    }
    line.push('\n');
    wtr.extend_from_slice(line.as_bytes());
}

pub fn export_csv(meta: &VaultMeta, data: &VaultData) -> Result<String> {
    let mut wtr = Vec::new();
    let header = csv_header_row();
    write_csv_row(&mut wtr, &header);

    for entry in &data.entries {
        let row = csv_entry_row(entry, &meta.name)?;
        write_csv_row(&mut wtr, &row);
    }
    for folder in &data.folders {
        let row = csv_folder_row(folder, &meta.name);
        write_csv_row(&mut wtr, &row);
    }
    for tag in &data.tags {
        let row = csv_tag_row(tag, &meta.name);
        write_csv_row(&mut wtr, &row);
    }

    String::from_utf8(wtr).map_err(|e| RustyPassError::SerializationError(e.to_string()))
}

pub fn export_encrypted_json(
    meta: &VaultMeta,
    data: &VaultData,
    password: &str,
) -> Result<String> {
    if password.is_empty() {
        return Err(RustyPassError::InvalidInput(
            "Export password cannot be empty".into(),
        ));
    }

let mut json = export_json(meta, data)?;
    let salt = crate::crypto::random_bytes::<32>();
    let mut kek = crate::crypto::derive_kek(password.as_bytes(), &salt)?;
    let mut dek = crate::crypto::generate_dek();
    let encrypted_kek = crate::crypto::encrypt_dek(&dek, &kek.bytes)?;
    let encrypted_data = crate::crypto::encrypt_with_dek(json.as_bytes(), &dek)?;

    let payload = serde_json::json!({
        "format": ENCRYPTED_EXPORT_FORMAT,
        "version": EXPORT_VERSION,
        "kdf": "argon2id",
        "cipher": "XChaCha20Poly1305",
        "salt": general_purpose::STANDARD.encode(&salt),
        "encrypted_kek": general_purpose::STANDARD.encode(&encrypted_kek),
        "encrypted_data": general_purpose::STANDARD.encode(&encrypted_data),
    });

    dek.zeroize();
    json.zeroize();
    kek.zeroize();

    Ok(payload.to_string())
}

pub fn decrypt_encrypted_export(password: &str, payload_json: &str) -> Result<String> {
    let payload: serde_json::Value =
        serde_json::from_str(payload_json).map_err(|e| RustyPassError::SerializationError(e.to_string()))?;

    if payload.get("format").and_then(|v| v.as_str()) != Some(ENCRYPTED_EXPORT_FORMAT) {
        return Err(RustyPassError::InvalidInput(
            "Not a RustyPass encrypted export".into(),
        ));
    }

    let salt_b64 = payload
        .get("salt")
        .and_then(|v| v.as_str())
        .ok_or_else(|| RustyPassError::VaultCorrupted("Encrypted export is missing salt".into()))?;
    let encrypted_kek_b64 = payload
        .get("encrypted_kek")
        .and_then(|v| v.as_str())
        .ok_or_else(|| RustyPassError::VaultCorrupted("Encrypted export is missing encrypted_kek".into()))?;
    let encrypted_data_b64 = payload
        .get("encrypted_data")
        .and_then(|v| v.as_str())
        .ok_or_else(|| RustyPassError::VaultCorrupted("Encrypted export is missing encrypted_data".into()))?;

    let salt = general_purpose::STANDARD
        .decode(salt_b64)
        .map_err(|e| RustyPassError::VaultCorrupted(format!("Invalid salt encoding: {e}")))?;
    let encrypted_kek = general_purpose::STANDARD
        .decode(encrypted_kek_b64)
        .map_err(|e| RustyPassError::VaultCorrupted(format!("Invalid encrypted_kek encoding: {e}")))?;
    let encrypted_data = general_purpose::STANDARD
        .decode(encrypted_data_b64)
        .map_err(|e| RustyPassError::VaultCorrupted(format!("Invalid encrypted_data encoding: {e}")))?;

    if salt.is_empty()
        || encrypted_kek.len() <= crate::crypto::NONCE_LEN
        || encrypted_data.len() <= crate::crypto::NONCE_LEN
    {
        return Err(RustyPassError::VaultCorrupted(
            "Encrypted export payload is truncated".into(),
        ));
    }

    let mut kek = crate::crypto::derive_kek(password.as_bytes(), &salt)?;
    let mut dek = match crate::crypto::decrypt_dek(&encrypted_kek, &kek.bytes) {
        Ok(dek) => dek,
        Err(_) => {
            kek.zeroize();
            return Err(RustyPassError::InvalidPassword);
        }
    };

    let plain = crate::crypto::decrypt_with_dek(&encrypted_data, &dek);
    dek.zeroize();
    kek.zeroize();

    let plain = plain.map_err(|_| {
        RustyPassError::VaultCorrupted(
            "Encrypted export failed authentication or is corrupted".into(),
        )
    })?;
    let text = String::from_utf8(plain)
        .map_err(|_| RustyPassError::VaultCorrupted("Decrypted export is not valid UTF-8".into()))?;

    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| RustyPassError::VaultCorrupted(e.to_string()))?;
    if value.get("format").and_then(|v| v.as_str()) != Some(EXPORT_FORMAT) {
        return Err(RustyPassError::VaultCorrupted(
            "Decrypted export has an unsupported format".into(),
        ));
    }

    Ok(text)
}

/// Write a ZIP archive with deflate compression. Duplicate entry names are
/// disambiguated so archive members can never collide.
pub fn create_zip(entries: &[(&str, &[u8])]) -> Result<Vec<u8>> {
    let mut used: HashSet<String> = HashSet::new();
    let mut owned: Vec<(String, Vec<u8>)> = Vec::with_capacity(entries.len());
    for (name, data) in entries {
        let unique = unique_zip_name(name, &mut used);
        owned.push((unique, data.to_vec()));
    }
    write_zip(&owned)
}

fn write_zip(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut buffer);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            writer
                .start_file(name.as_str(), options)
                .map_err(|e| RustyPassError::IoError(format!("failed to add ZIP entry '{name}': {e}")))?;
            writer
                .write_all(data)
                .map_err(|e| RustyPassError::IoError(format!("failed to write ZIP entry '{name}': {e}")))?;
        }
        writer
            .finish()
            .map_err(|e| RustyPassError::IoError(format!("failed to finalize ZIP archive: {e}")))?;
    }
    Ok(buffer.into_inner())
}

fn unique_zip_name(name: &str, used: &mut HashSet<String>) -> String {
    if used.insert(name.to_string()) {
        return name.to_string();
    }

    let (stem, extension) = match name.rfind('.') {
        Some(index) if index > 0 => name.split_at(index),
        _ => (name, ""),
    };
    let mut counter = 1;
    loop {
        let candidate = format!("{stem}-{counter}{extension}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        counter += 1;
    }
}

pub fn build_zip_manifest(
    meta: &VaultMeta,
    data: &VaultData,
    vault_json_len: usize,
) -> Result<String> {
    let manifest = serde_json::json!({
        "format": ZIP_EXPORT_FORMAT,
        "version": 1,
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "vault_id": &meta.id,
        "vault_name": &meta.name,
        "entry_count": data.entries.len(),
        "folder_count": data.folders.len(),
        "tag_count": data.tags.len(),
        "files": [
            {
                "path": "vault.json",
                "format": EXPORT_FORMAT,
                "version": EXPORT_VERSION,
                "size": vault_json_len
            },
            {
                "path": "manifest.json",
                "format": ZIP_EXPORT_FORMAT,
                "version": 1,
                "note": "This manifest"
            }
        ],
        "attachments": {
            "supported": false,
            "included": [],
            "note": "The current RustyPass data model does not store attachments. This archive contains the complete vault data and no attachment entries."
        }
    });

    serde_json::to_string_pretty(&manifest)
        .map_err(|e| RustyPassError::SerializationError(e.to_string()))
}

pub fn export_zip(meta: &VaultMeta, data: &VaultData) -> Result<Vec<u8>> {
    let json = export_json(meta, data)?;
    let manifest = build_zip_manifest(meta, data, json.len())?;
    let entries = vec![
        ("vault.json".to_string(), json.into_bytes()),
        ("manifest.json".to_string(), manifest.into_bytes()),
    ];
    write_zip(&entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::parse_import;
    use crate::models::{CustomField, CustomFieldType, EntryType, SecretString};
    use chrono::Utc;
    use std::io::Read;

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

    fn test_entry(id: &str, entry_type: EntryType, title: &str) -> Entry {
        Entry {
            id: id.to_string(),
            entry_type,
            title: title.to_string(),
            username: None,
            password: None,
            url: None,
            email: None,
            notes: None,
            folder_id: None,
            tags: Vec::new(),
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
            custom_fields: Vec::new(),
        }
    }

    fn full_test_data() -> VaultData {
        let now = Utc::now();

        let mut login = test_entry("e-login", EntryType::Login, "Login, \"quoted\"\nline");
        login.username = Some("user".to_string());
        login.password = Some(SecretString("p@ss, \"word\"\n".to_string()));
        login.url = Some("https://example.com/path?a=1&b=2".to_string());
        login.email = Some("mail@example.com".to_string());
        login.notes = Some("line1\nline2, with \"quotes\"".to_string());
        login.folder_id = Some("folder-1".to_string());
        login.tags = vec!["tag;one".to_string(), "unicode-标签".to_string()];
        login.favorite = true;
        login.custom_fields = vec![CustomField {
            id: "cf-1".to_string(),
            name: "API".to_string(),
            value: SecretString("secret-value".to_string()),
            field_type: CustomFieldType::Password,
        }];

        let mut card = test_entry("e-card", EntryType::CreditCard, "Card");
        card.cardholder = Some("John Doe".to_string());
        card.card_number = Some(SecretString("4111111111111111".to_string()));
        card.expiry_date = Some("12/30".to_string());
        card.cvv = Some(SecretString("123".to_string()));

        let mut debit = test_entry("e-debit", EntryType::DebitCard, "Debit");
        debit.cardholder = Some("Jane Doe".to_string());
        debit.card_number = Some(SecretString("5500000000000004".to_string()));
        debit.cvv = Some(SecretString("456".to_string()));

        let mut identity = test_entry("e-identity", EntryType::Identity, "Identity");
        identity.full_name = Some("John Doe".to_string());
        identity.phone = Some("+1 555 0100".to_string());
        identity.address = Some("1 Street".to_string());
        identity.date_of_birth = Some("1990-01-01".to_string());

        let mut wifi = test_entry("e-wifi", EntryType::Wifi, "Home WiFi");
        wifi.network_name = Some("HomeWiFi".to_string());
        wifi.security_type = Some("WPA2".to_string());
        wifi.password = Some(SecretString("wifi-password".to_string()));

        let mut ssh = test_entry("e-ssh", EntryType::SshKey, "Deploy Key");
        ssh.host = Some("example.com".to_string());
        ssh.port = Some(2222);
        ssh.private_key = Some(SecretString("ssh-private".to_string()));
        ssh.public_key = Some("ssh-public".to_string());
        ssh.passphrase = Some(SecretString("ssh-passphrase".to_string()));

        let mut license = test_entry(
            "e-license",
            EntryType::SoftwareLicense,
            "Software License",
        );
        license.product_name = Some("Product".to_string());
        license.license_key = Some(SecretString("license-key".to_string()));
        license.vendor = Some("Vendor".to_string());
        license.purchase_date = Some("2026-01-01".to_string());
        license.license_expiry_date = Some("2027-01-01".to_string());

        let mut custom = test_entry("e-custom", EntryType::Custom, "Custom Entry");
        custom.notes = Some("custom notes".to_string());
        custom.custom_fields = vec![CustomField {
            id: "cf-2".to_string(),
            name: "Secret".to_string(),
            value: SecretString("custom-secret".to_string()),
            field_type: CustomFieldType::Text,
        }];

        let mut secure_note = test_entry("e-note", EntryType::SecureNote, "Secure Note");
        secure_note.notes = Some("note body".to_string());

        VaultData {
            entries: vec![
                login,
                secure_note,
                card,
                debit,
                identity,
                wifi,
                ssh,
                license,
                custom,
            ],
            folders: vec![
                Folder {
                    id: "folder-1".to_string(),
                    name: "Email".to_string(),
                    parent_id: None,
                    created_at: now,
                },
                Folder {
                    id: "folder-2".to_string(),
                    name: "Sub".to_string(),
                    parent_id: Some("folder-1".to_string()),
                    created_at: now,
                },
            ],
            tags: vec![
                Tag {
                    id: "tag-1".to_string(),
                    name: "tag;one".to_string(),
                    color: Some("#ff0000".to_string()),
                    created_at: now,
                },
                Tag {
                    id: "tag-2".to_string(),
                    name: "unicode-标签".to_string(),
                    color: None,
                    created_at: now,
                },
            ],
        }
    }

    fn assert_entry_matches(original: &Entry, imported: &Entry) {
        assert_eq!(original.id, imported.id);
        assert_eq!(original.entry_type, imported.entry_type);
        assert_eq!(original.title, imported.title);
        assert_eq!(original.username, imported.username);
        assert_eq!(
            original.password.as_ref().map(|s| s.0.clone()),
            imported.password.as_ref().map(|s| s.0.clone())
        );
        assert_eq!(original.url, imported.url);
        assert_eq!(original.email, imported.email);
        assert_eq!(original.notes, imported.notes);
        assert_eq!(original.folder_id, imported.folder_id);
        assert_eq!(original.tags, imported.tags);
        assert_eq!(original.favorite, imported.favorite);
        assert_eq!(original.created_at, imported.created_at);
        assert_eq!(original.updated_at, imported.updated_at);
        assert_eq!(original.cardholder, imported.cardholder);
        assert_eq!(
            original.card_number.as_ref().map(|s| s.0.clone()),
            imported.card_number.as_ref().map(|s| s.0.clone())
        );
        assert_eq!(original.expiry_date, imported.expiry_date);
        assert_eq!(
            original.cvv.as_ref().map(|s| s.0.clone()),
            imported.cvv.as_ref().map(|s| s.0.clone())
        );
        assert_eq!(original.full_name, imported.full_name);
        assert_eq!(original.phone, imported.phone);
        assert_eq!(original.address, imported.address);
        assert_eq!(original.date_of_birth, imported.date_of_birth);
        assert_eq!(original.network_name, imported.network_name);
        assert_eq!(original.security_type, imported.security_type);
        assert_eq!(original.host, imported.host);
        assert_eq!(original.port, imported.port);
        assert_eq!(
            original.private_key.as_ref().map(|s| s.0.clone()),
            imported.private_key.as_ref().map(|s| s.0.clone())
        );
        assert_eq!(original.public_key, imported.public_key);
        assert_eq!(
            original.passphrase.as_ref().map(|s| s.0.clone()),
            imported.passphrase.as_ref().map(|s| s.0.clone())
        );
        assert_eq!(original.product_name, imported.product_name);
        assert_eq!(
            original.license_key.as_ref().map(|s| s.0.clone()),
            imported.license_key.as_ref().map(|s| s.0.clone())
        );
        assert_eq!(original.vendor, imported.vendor);
        assert_eq!(original.purchase_date, imported.purchase_date);
        assert_eq!(original.license_expiry_date, imported.license_expiry_date);
        assert_eq!(original.custom_fields.len(), imported.custom_fields.len());
        for (expected, actual) in original.custom_fields.iter().zip(imported.custom_fields.iter()) {
            assert_eq!(expected.id, actual.id);
            assert_eq!(expected.name, actual.name);
            assert_eq!(expected.value.0, actual.value.0);
            assert_eq!(format!("{:?}", expected.field_type), format!("{:?}", actual.field_type));
        }
    }

    fn test_data() -> VaultData {
        let mut entry = test_entry("entry1", EntryType::Login, "Test Entry");
        entry.username = Some("user1".to_string());
        entry.password = Some(SecretString("pass1".to_string()));
        entry.url = Some("https://example.com".to_string());
        entry.email = Some("user@example.com".to_string());
        entry.notes = Some("test notes".to_string());
        entry.tags = vec!["tag1".to_string()];
        entry.favorite = true;
        entry.custom_fields = vec![CustomField {
            id: "cf1".to_string(),
            name: "custom".to_string(),
            value: SecretString("custom_val".to_string()),
            field_type: CustomFieldType::Text,
        }];

        let mut entry2 = test_entry("entry2", EntryType::SecureNote, "Note Entry");
        entry2.notes = Some("secure note".to_string());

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
        assert_eq!(parsed["version"], 2);
        assert_eq!(parsed["vault_id"], "vault1");
        assert_eq!(parsed["vault_name"], "Test Vault");
        assert_eq!(parsed["entries"].as_array().unwrap().len(), 2);
        assert_eq!(parsed["entries"][0]["id"], "entry1");
        assert_eq!(parsed["entries"][0]["title"], "Test Entry");
        assert_eq!(parsed["entries"][1]["id"], "entry2");
        assert_eq!(parsed["entries"][1]["entry_type"], "SecureNote");
    }

    #[test]
    fn test_export_json_full_data_roundtrip() {
        let meta = test_meta();
        let data = full_test_data();
        let json = export_json(&meta, &data).unwrap();
        let parsed = parse_import(json.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), data.entries.len());
        assert_eq!(parsed.folders, data.folders);
        assert_eq!(parsed.tags, data.tags);
        for (original, imported) in data.entries.iter().zip(parsed.entries.iter()) {
            assert_entry_matches(original, imported);
        }
    }

    #[test]
    fn test_export_csv() {
        let meta = test_meta();
        let data = test_data();
        let csv = export_csv(&meta, &data).unwrap();
        let lines: Vec<&str> = csv.lines().collect();
        assert!(lines.len() > 1, "CSV should have header + data rows");
        assert!(lines[0].contains("record_type"));
        assert!(lines[0].contains("id"));
        assert!(lines[0].contains("entry_type"));
        assert!(lines[0].contains("title"));
        assert!(lines[0].contains("password"));
        assert!(lines[0].contains("custom_fields"));
        assert!(csv.contains("entry1"));
        assert!(csv.contains("Test Entry"));
        assert!(csv.contains("entry2"));
        assert!(csv.contains("Note Entry"));
        assert!(csv.contains("tag1"));
        assert!(csv.contains("pass1"));
    }

    #[test]
    fn test_export_csv_full_data_roundtrip() {
        let meta = test_meta();
        let data = full_test_data();
        let csv = export_csv(&meta, &data).unwrap();
        let parsed = parse_import(csv.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), data.entries.len());
        assert_eq!(parsed.folders.len(), data.folders.len());
        assert_eq!(parsed.tags.len(), data.tags.len());
        for (original, imported) in data.entries.iter().zip(parsed.entries.iter()) {
            assert_entry_matches(original, imported);
        }
        assert_eq!(parsed.folders, data.folders);
        assert_eq!(parsed.tags, data.tags);
    }

    #[test]
    fn test_export_csv_legacy_header_still_imports() {
        let csv = "id,entry_type,title,username,password,url,email,notes,folder_id,tags,favorite,created_at,updated_at,custom_fields\n\
                   legacy1,Login,Legacy,u,p,https://example.com,,,,tag1,true,2026-01-01T00:00:00Z,2026-01-01T00:00:00Z,[]\n";
        let parsed = parse_import(csv.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].title, "Legacy");
        assert_eq!(parsed.entries[0].password.as_ref().map(|s| s.0.clone()), Some("p".to_string()));
        assert_eq!(parsed.folders, Vec::new());
        assert_eq!(parsed.tags, Vec::new());
    }

    #[test]
    fn test_export_csv_special_chars() {
        let meta = test_meta();
        let mut data = test_data();
        let mut entry = test_entry("entry3", EntryType::Login, "Entry, with \"quotes\"");
        entry.notes = Some("multi\nline\r\ncarriage".to_string());
        data.entries.push(entry);
        let csv = export_csv(&meta, &data).unwrap();
        assert!(csv.contains("Entry, with \"\"quotes\"\""));
        let parsed = parse_import(csv.as_bytes(), None).unwrap();
        let imported = parsed.entries.iter().find(|e| e.id == "entry3").unwrap();
        assert_eq!(imported.title, "Entry, with \"quotes\"");
        assert_eq!(imported.notes.as_deref(), Some("multi\nline\r\ncarriage"));
    }

    #[test]
    fn test_export_encrypted_json_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let password = "testpassword123";
        let encrypted = export_encrypted_json(&meta, &data, password).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&encrypted).unwrap();
        assert_eq!(parsed["format"], "rustypass-encrypted-export");
        assert_eq!(parsed["version"], 2);
        assert_eq!(parsed["kdf"], "argon2id");
        assert_eq!(parsed["cipher"], "XChaCha20Poly1305");

        let decrypted = decrypt_encrypted_export(password, &encrypted).unwrap();
        let re_parsed: serde_json::Value = serde_json::from_str(&decrypted).unwrap();
        assert_eq!(re_parsed["format"], "rustypass-export");
        assert_eq!(re_parsed["vault_id"], "vault1");
        assert_eq!(re_parsed["vault_name"], "Test Vault");
        assert_eq!(re_parsed["entries"].as_array().unwrap().len(), 2);
        assert_eq!(re_parsed["entries"][0]["password"], "pass1");
    }

    #[test]
    fn test_export_encrypted_json_full_data_roundtrip() {
        let meta = test_meta();
        let data = full_test_data();
        let encrypted = export_encrypted_json(&meta, &data, "correct horse battery staple").unwrap();
        let decrypted = decrypt_encrypted_export("correct horse battery staple", &encrypted).unwrap();
        let parsed = parse_import(decrypted.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), data.entries.len());
        assert_eq!(parsed.folders, data.folders);
        assert_eq!(parsed.tags, data.tags);
        for (original, imported) in data.entries.iter().zip(parsed.entries.iter()) {
            assert_entry_matches(original, imported);
        }
    }

    #[test]
    fn test_export_encrypted_json_wrong_password_and_corruption() {
        let meta = test_meta();
        let data = full_test_data();
        let encrypted = export_encrypted_json(&meta, &data, "correct horse battery staple").unwrap();

        assert!(matches!(
            decrypt_encrypted_export("wrong password", &encrypted),
            Err(RustyPassError::InvalidPassword)
        ));

        assert!(!encrypted.contains("p@ss, \"word\""));
        assert!(!encrypted.contains("secret-value"));

        let mut payload: serde_json::Value = serde_json::from_str(&encrypted).unwrap();
        let encoded = payload["encrypted_data"].as_str().unwrap().to_string();
        let mut bytes = general_purpose::STANDARD.decode(&encoded).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0xFF;
        payload["encrypted_data"] = serde_json::Value::String(general_purpose::STANDARD.encode(&bytes));
        let corrupted = serde_json::to_string(&payload).unwrap();

        assert!(matches!(
            decrypt_encrypted_export("correct horse battery staple", &corrupted),
            Err(RustyPassError::VaultCorrupted(_))
        ));
    }

    #[test]
    fn test_export_encrypted_json_requires_password() {
        let meta = test_meta();
        let data = test_data();
        assert!(matches!(
            export_encrypted_json(&meta, &data, ""),
            Err(RustyPassError::InvalidInput(_))
        ));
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
        assert_eq!(csv.lines().count(), 1, "Empty vault CSV should have only header row");

        let zip = export_zip(&meta, &data).unwrap();
        let parsed_zip = parse_import(&zip, None).unwrap();
        assert!(parsed_zip.entries.is_empty());
        assert!(parsed_zip.folders.is_empty());
        assert!(parsed_zip.tags.is_empty());
    }

    #[test]
    fn test_export_zip_roundtrip_and_manifest() {
        let meta = test_meta();
        let data = full_test_data();
        let zip = export_zip(&meta, &data).unwrap();

        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&zip)).unwrap();
        let names: Vec<String> = archive.file_names().map(|s| s.to_string()).collect();
        assert!(names.iter().any(|n| n == "vault.json"));
        assert!(names.iter().any(|n| n == "manifest.json"));

        let manifest: serde_json::Value = {
            let mut file = archive.by_name("manifest.json").unwrap();
            let mut content = String::new();
            file.read_to_string(&mut content).unwrap();
            serde_json::from_str(&content).unwrap()
        };
        assert_eq!(manifest["format"], "rustypass-zip-export");
        assert_eq!(manifest["entry_count"].as_u64().unwrap(), data.entries.len() as u64);
        assert_eq!(manifest["folder_count"].as_u64().unwrap(), data.folders.len() as u64);
        assert_eq!(manifest["tag_count"].as_u64().unwrap(), data.tags.len() as u64);
        assert_eq!(manifest["attachments"]["supported"].as_bool().unwrap(), false);
        assert_eq!(manifest["attachments"]["included"].as_array().unwrap().len(), 0);

        let parsed = parse_import(&zip, None).unwrap();
        assert_eq!(parsed.entries.len(), data.entries.len());
        assert_eq!(parsed.folders.len(), data.folders.len());
        assert_eq!(parsed.tags.len(), data.tags.len());
        for (original, imported) in data.entries.iter().zip(parsed.entries.iter()) {
            assert_entry_matches(original, imported);
        }
    }

    #[test]
    fn test_export_zip_empty() {
        let meta = test_meta();
        let data = VaultData::new();
        let zip = export_zip(&meta, &data).unwrap();
        let parsed = parse_import(&zip, None).unwrap();
        assert!(parsed.entries.is_empty());
        assert!(parsed.folders.is_empty());
        assert!(parsed.tags.is_empty());
    }

    #[test]
    fn test_export_vault_isolation() {
        let alpha_meta = VaultMeta {
            id: "alpha".to_string(),
            name: "Alpha".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 2,
            recovery_key_salt: None,
            settings: Default::default(),
        };
        let beta_meta = VaultMeta {
            id: "beta".to_string(),
            name: "Beta".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 2,
            recovery_key_salt: None,
            settings: Default::default(),
        };

        let mut alpha_data = VaultData::new();
        let mut alpha_entry = test_entry("alpha-entry", EntryType::Login, "Alpha Entry");
        alpha_entry.password = Some(SecretString("ALPHA-SECRET-MARKER".to_string()));
        alpha_data.entries.push(alpha_entry);

        let mut beta_data = VaultData::new();
        let mut beta_entry = test_entry("beta-entry", EntryType::Login, "Beta Entry");
        beta_entry.password = Some(SecretString("BETA-SECRET-MARKER".to_string()));
        beta_data.entries.push(beta_entry);

        let alpha_json = export_json(&alpha_meta, &alpha_data).unwrap();
        let beta_json = export_json(&beta_meta, &beta_data).unwrap();
        assert!(alpha_json.contains("ALPHA-SECRET-MARKER"));
        assert!(!alpha_json.contains("BETA-SECRET-MARKER"));
        assert!(beta_json.contains("BETA-SECRET-MARKER"));
        assert!(!beta_json.contains("ALPHA-SECRET-MARKER"));

        let alpha_zip = export_zip(&alpha_meta, &alpha_data).unwrap();
        let beta_zip = export_zip(&beta_meta, &beta_data).unwrap();
        let alpha_parsed = parse_import(&alpha_zip, None).unwrap();
        let beta_parsed = parse_import(&beta_zip, None).unwrap();
        assert_eq!(alpha_parsed.entries.len(), 1);
        assert_eq!(beta_parsed.entries.len(), 1);
        assert_eq!(alpha_parsed.entries[0].password.as_ref().map(|s| s.0.clone()).as_deref(), Some("ALPHA-SECRET-MARKER"));
        assert_eq!(beta_parsed.entries[0].password.as_ref().map(|s| s.0.clone()).as_deref(), Some("BETA-SECRET-MARKER"));
        assert!(alpha_parsed.entries[0].id == "alpha-entry");
        assert!(beta_parsed.entries[0].id == "beta-entry");
    }

    #[test]
    fn test_export_unicode() {
        let meta = test_meta();
        let mut data = test_data();
        let mut entry = test_entry("entry_unicode", EntryType::Login, "测试入口");
        entry.username = Some("用户名".to_string());
        entry.password = Some(SecretString("密码".to_string()));
        entry.notes = Some("备注".to_string());
        entry.tags = vec!["标签".to_string()];
        data.entries.push(entry);
        let json = export_json(&meta, &data).unwrap();
        assert!(json.contains("测试入口"));
        assert!(json.contains("用户名"));
        assert!(json.contains("密码"));

        let csv = export_csv(&meta, &data).unwrap();
        assert!(csv.contains("测试入口"));
        assert!(csv.contains("密码"));
        let parsed = parse_import(csv.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), 3);
        assert_eq!(parsed.entries[2].title, "测试入口");
    }

    #[test]
    fn test_create_zip_avoids_name_collisions() {
        let zip = create_zip(&[
            ("same.txt", b"first".as_slice()),
            ("same.txt", b"second".as_slice()),
        ])
        .unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&zip)).unwrap();
        let names: Vec<String> = archive.file_names().map(|s| s.to_string()).collect();
        assert_eq!(names.len(), 2);
        assert!(names.iter().any(|n| n == "same.txt"));
        assert!(names.iter().any(|n| n.starts_with("same-1.")));
    }
}