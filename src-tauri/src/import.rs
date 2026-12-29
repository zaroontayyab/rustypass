use crate::error::RustyPassError;
use crate::export::decrypt_encrypted_export;
use crate::models::{
    CustomField, Entry, EntryType, Folder, SecretString, Tag, VaultData,
};
use chrono::DateTime;
use serde_json::Value;
use std::collections::HashSet;

/// Fully parsed contents of an exported file, ready to be written into a vault.
#[derive(Debug)]
pub struct ImportData {
    pub entries: Vec<Entry>,
    pub folders: Vec<Folder>,
    pub tags: Vec<Tag>,
    pub source_vault_name: Option<String>,
}

#[derive(Debug)]
pub enum ParseFailure {
    /// File is encrypted but a password was missing or incorrect.
    NeedsPassword,
    Invalid(String),
}

impl From<ParseFailure> for RustyPassError {
    fn from(p: ParseFailure) -> Self {
        match p {
            ParseFailure::NeedsPassword => RustyPassError::CryptoError("NEEDS_PASSWORD".into()),
            ParseFailure::Invalid(m) => RustyPassError::SerializationError(m),
        }
    }
}

pub fn parse_import(bytes: &[u8], password: Option<&str>) -> Result<ImportData, ParseFailure> {
    // ZIP container: locate vault.json inside.
    if bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04" {
        return parse_zip(bytes, password);
    }

    let text = std::str::from_utf8(bytes).map_err(|_| {
        ParseFailure::Invalid("File is not a valid UTF-8 JSON, CSV, or ZIP archive".into())
    })?;

    // Try JSON first (plain export envelope or encrypted export envelope).
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        match value.get("format").and_then(|f| f.as_str()) {
            Some("rustypass-export") => return Ok(parse_envelope(&value)),
            Some("rustypass-encrypted-export") => {
                let pw = password.ok_or(ParseFailure::NeedsPassword)?;
                let decrypted =
                    decrypt_encrypted_export(pw, text).map_err(|_| ParseFailure::NeedsPassword)?;
                let envelope: Value =
                    serde_json::from_str(&decrypted).map_err(|e| ParseFailure::Invalid(e.to_string()))?;
                return Ok(parse_envelope(&envelope));
            }
            _ => {} // not a RustyPass export envelope; fall through to CSV
        }
    }

    parse_csv_import(text)
}

fn parse_envelope(value: &Value) -> ImportData {
    let source_vault_name = value
        .get("vault_name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let entries = value
        .get("entries")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|e| serde_json::from_value::<Entry>(e.clone()).ok())
                .collect()
        })
        .unwrap_or_default();

    let folders = value
        .get("folders")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|f| serde_json::from_value::<Folder>(f.clone()).ok())
                .collect()
        })
        .unwrap_or_default();

    let tags = value
        .get("tags")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|t| serde_json::from_value::<Tag>(t.clone()).ok())
                .collect()
        })
        .unwrap_or_default();

    ImportData {
        entries,
        folders,
        tags,
        source_vault_name,
    }
}

fn parse_zip(bytes: &[u8], password: Option<&str>) -> Result<ImportData, ParseFailure> {
    let mut reader =
        zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).map_err(|e| {
            ParseFailure::Invalid(format!("Invalid ZIP archive: {}", e))
        })?;

    // Find the export payload. Prefer vault.json; fall back to any *.json.
    let mut names: Vec<String> = reader
        .file_names()
        .map(|s| s.to_string())
        .collect();
    names.sort();
    let target = names
        .iter()
        .find(|n| n.eq_ignore_ascii_case("vault.json"))
        .cloned()
        .or_else(|| names.iter().find(|n| n.to_lowercase().ends_with(".json")).cloned())
        .ok_or_else(|| ParseFailure::Invalid("ZIP does not contain a vault JSON file".into()))?;

    let mut file = reader.by_name(&target).map_err(|e| ParseFailure::Invalid(e.to_string()))?;
    let mut content = String::new();
    std::io::Read::read_to_string(&mut file, &mut content)
        .map_err(|e| ParseFailure::Invalid(e.to_string()))?;

    let value: Value = serde_json::from_str(&content)
        .map_err(|_| ParseFailure::Invalid("ZIP payload is not valid JSON".into()))?;

    match value.get("format").and_then(|f| f.as_str()) {
        Some("rustypass-export") => Ok(parse_envelope(&value)),
        Some("rustypass-encrypted-export") => {
            let pw = password.ok_or(ParseFailure::NeedsPassword)?;
            let decrypted = decrypt_encrypted_export(pw, &content).map_err(|_| ParseFailure::NeedsPassword)?;
            let envelope: Value =
                serde_json::from_str(&decrypted).map_err(|e| ParseFailure::Invalid(e.to_string()))?;
            Ok(parse_envelope(&envelope))
        }
        _ => parse_csv_import(&content),
    }
}

/// Parse a RustyPass CSV export back into entries. Columns are matched by header
/// name so the import tolerates column reordering.
pub fn parse_csv_import(text: &str) -> Result<ImportData, ParseFailure> {
    let rows = parse_csv_rows(text).map_err(|e| ParseFailure::Invalid(e))?;
    if rows.is_empty() {
        return Ok(ImportData {
            entries: vec![],
            folders: vec![],
            tags: vec![],
            source_vault_name: None,
        });
    }

    let header = &rows[0];
    let mut index: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (i, h) in header.iter().enumerate() {
        index.insert(h.trim(), i);
    }

    let mut entries: Vec<Entry> = Vec::new();
    for row in rows.iter().skip(1) {
        let get = |name: &str| -> String {
            index
                .get(name)
                .and_then(|&i| row.get(i))
                .map(|s| s.clone())
                .unwrap_or_default()
        };
        let get_opt = |name: &str| -> Option<String> {
            let v = get(name);
            if v.is_empty() { None } else { Some(v) }
        };

        let entry_type = match get("entry_type").as_str() {
            "SecureNote" => EntryType::SecureNote,
            "CreditCard" => EntryType::CreditCard,
            "DebitCard" => EntryType::DebitCard,
            "Identity" => EntryType::Identity,
            "Wifi" => EntryType::Wifi,
            "SshKey" => EntryType::SshKey,
            "SoftwareLicense" => EntryType::SoftwareLicense,
            "Custom" => EntryType::Custom,
            _ => EntryType::Login,
        };

        let id = {
            let raw = get("id");
            if raw.is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                raw
            }
        };

        let created_at = parse_rfc3339(&get("created_at"));
        let updated_at = parse_rfc3339(&get("updated_at"));

        let tags: Vec<String> = {
            let raw = get("tags");
            if raw.is_empty() {
                Vec::new()
            } else {
                raw.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
            }
        };

        let custom_fields: Vec<CustomField> = {
            let raw = get("custom_fields");
            if raw.is_empty() {
                Vec::new()
            } else {
                serde_json::from_str::<Vec<CustomField>>(&raw).unwrap_or_default()
            }
        };

        let favorite = get("favorite").eq_ignore_ascii_case("true");

        let port = get("port").parse::<u16>().ok();

        let mut entry = Entry {
            id,
            entry_type,
            title: get("title"),
            username: get_opt("username"),
            password: get_opt("password").map(SecretString),
            url: get_opt("url"),
            email: get_opt("email"),
            notes: get_opt("notes"),
            folder_id: None, // CSV carries folder ids but not folder definitions
            tags,
            favorite,
            created_at,
            updated_at,
            cardholder: get_opt("cardholder"),
            card_number: get_opt("card_number").map(SecretString),
            expiry_date: get_opt("expiry_date"),
            cvv: get_opt("cvv").map(SecretString),
            full_name: get_opt("full_name"),
            phone: get_opt("phone"),
            address: get_opt("address"),
            date_of_birth: get_opt("date_of_birth"),
            network_name: get_opt("network_name"),
            security_type: get_opt("security_type"),
            host: get_opt("host"),
            port,
            private_key: get_opt("private_key").map(SecretString),
            public_key: get_opt("public_key"),
            passphrase: get_opt("passphrase").map(SecretString),
            product_name: get_opt("product_name"),
            license_key: get_opt("license_key").map(SecretString),
            vendor: get_opt("vendor"),
            purchase_date: get_opt("purchase_date"),
            license_expiry_date: get_opt("license_expiry_date"),
            custom_fields,
        };

        // Fill type-specific fields that share storage on the frontend.
        match entry.entry_type {
            EntryType::CreditCard | EntryType::DebitCard => {
                if entry.cardholder.is_none() {
                    entry.cardholder = entry.full_name.clone();
                }
            }
            EntryType::Identity => {
                if entry.full_name.is_none() {
                    entry.full_name = Some(entry.title.clone());
                }
            }
            EntryType::Wifi => {
                if entry.network_name.is_none() {
                    entry.network_name = Some(entry.title.clone());
                }
            }
            _ => {}
        }

        entries.push(entry);
    }

    Ok(ImportData {
        entries,
        folders: vec![],
        tags: vec![],
        source_vault_name: None,
    })
}

fn parse_rfc3339(s: &str) -> DateTime<chrono::Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now())
}

/// Minimal CSV parser handling quoted fields, escaped quotes (""), and newlines.
fn parse_csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            match c {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                _ => field.push(c),
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' => {
                    // Skip; handle \r\n or bare \r
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                _ => field.push(c),
            }
        }
    }
    // Flush trailing field/row if any content remains.
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }

    // Drop fully-empty trailing rows.
    while let Some(last) = rows.last() {
        if last.len() == 1 && last[0].is_empty() {
            rows.pop();
        } else {
            break;
        }
    }

    Ok(rows)
}

/// Merge an ImportData into a VaultData, skipping entries whose id already exists.
pub fn merge_into(target: &mut VaultData, incoming: ImportData) -> (usize, usize, usize) {
    let mut existing_ids: HashSet<String> = target.entries.iter().map(|e| e.id.clone()).collect();
    let mut entries_added = 0;
    for entry in incoming.entries {
        if existing_ids.contains(&entry.id) {
            continue;
        }
        existing_ids.insert(entry.id.clone());
        target.entries.push(entry);
        entries_added += 1;
    }

    let mut existing_folders: HashSet<String> = target.folders.iter().map(|f| f.id.clone()).collect();
    let mut folders_added = 0;
    for folder in incoming.folders {
        if existing_folders.contains(&folder.id) {
            continue;
        }
        existing_folders.insert(folder.id.clone());
        target.folders.push(folder);
        folders_added += 1;
    }

    let mut existing_tags: HashSet<String> = target.tags.iter().map(|t| t.id.clone()).collect();
    let mut tags_added = 0;
    for tag in incoming.tags {
        if existing_tags.contains(&tag.id) {
            continue;
        }
        existing_tags.insert(tag.id.clone());
        target.tags.push(tag);
        tags_added += 1;
    }

    (entries_added, folders_added, tags_added)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{create_zip, export_csv, export_encrypted_json, export_json};
    use crate::models::{CustomField, CustomFieldType, SecretString, VaultMeta};
    use chrono::Utc;

    fn test_data() -> VaultData {
        VaultData {
            entries: vec![Entry {
                id: "e1".to_string(),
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
                custom_fields: vec![],
            }],
            folders: vec![Folder {
                id: "f1".to_string(),
                name: "F".to_string(),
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

    fn test_meta() -> VaultMeta {
        VaultMeta::new("Test Vault".to_string())
    }

    #[test]
    fn test_import_json_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let json = export_json(&meta, &data).unwrap();
        let parsed = parse_import(json.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.folders.len(), 1);
        assert_eq!(parsed.tags.len(), 1);
        assert_eq!(parsed.source_vault_name.as_deref(), Some("Test Vault"));
    }

    #[test]
    fn test_import_csv_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let csv = export_csv(&meta, &data).unwrap();
        let parsed = parse_import(csv.as_bytes(), None).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].title, "Test Entry");
        assert_eq!(parsed.entries[0].tags, vec!["tag1".to_string()]);
        assert_eq!(parsed.source_vault_name, None);
    }

    #[test]
    fn test_import_csv_preserves_password() {
        let meta = test_meta();
        let data = test_data();
        let csv = export_csv(&meta, &data).unwrap();
        let parsed = parse_import(csv.as_bytes(), None).unwrap();
        assert_eq!(
            parsed.entries[0].password.as_ref().map(|s| s.0.clone()),
            Some("pass1".to_string())
        );
    }

    #[test]
    fn test_import_encrypted_json_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let enc = export_encrypted_json(&meta, &data, "correct").unwrap();
        let parsed = parse_import(enc.as_bytes(), Some("correct")).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.entries[0].password.as_ref().map(|s| s.0.clone()), Some("pass1".to_string()));
    }

    #[test]
    fn test_import_encrypted_json_needs_password() {
        let meta = test_meta();
        let data = test_data();
        let enc = export_encrypted_json(&meta, &data, "correct").unwrap();
        match parse_import(enc.as_bytes(), None) {
            Err(ParseFailure::NeedsPassword) => {}
            other => panic!("expected NeedsPassword, got {:?}", other),
        }
    }

    #[test]
    fn test_import_encrypted_json_wrong_password() {
        let meta = test_meta();
        let data = test_data();
        let enc = export_encrypted_json(&meta, &data, "correct").unwrap();
        match parse_import(enc.as_bytes(), Some("wrong")) {
            Err(ParseFailure::NeedsPassword) => {}
            other => panic!("expected NeedsPassword, got {:?}", other),
        }
    }

    #[test]
    fn test_import_zip_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let json = export_json(&meta, &data).unwrap();
        let zip = create_zip(&[("vault.json", json.as_bytes())]).unwrap();
        let parsed = parse_import(&zip, None).unwrap();
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.folders.len(), 1);
        assert_eq!(parsed.tags.len(), 1);
    }

    #[test]
    fn test_import_zip_encrypted_roundtrip() {
        let meta = test_meta();
        let data = test_data();
        let enc = export_encrypted_json(&meta, &data, "correct").unwrap();
        let zip = create_zip(&[("vault.json", enc.as_bytes())]).unwrap();
        let parsed = parse_import(&zip, Some("correct")).unwrap();
        assert_eq!(parsed.entries.len(), 1);
    }

    #[test]
    fn test_merge_into_dedupe() {
        let mut target = test_data();
        let incoming = ImportData {
            entries: test_data().entries,
            folders: test_data().folders,
            tags: test_data().tags,
            source_vault_name: None,
        };
        let (e1, f1, t1) = merge_into(&mut target, incoming);
        assert_eq!(e1, 0);
        assert_eq!(f1, 0);
        assert_eq!(t1, 0);

        let fresh = VaultData::new();
        let mut fresh_copy = fresh;
        let data2 = ImportData {
            entries: test_data().entries,
            folders: test_data().folders,
            tags: test_data().tags,
            source_vault_name: None,
        };
        let (e2, f2, t2) = merge_into(&mut fresh_copy, data2);
        assert_eq!(e2, 1);
        assert_eq!(f2, 1);
        assert_eq!(t2, 1);
    }
}
