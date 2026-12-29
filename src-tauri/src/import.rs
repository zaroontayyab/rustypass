use crate::error::RustyPassError;
use crate::export::{
    decrypt_encrypted_export, ENCRYPTED_EXPORT_FORMAT, EXPORT_FORMAT,
};
use crate::models::{
    CustomField, Entry, EntryType, Folder, SecretString, Tag, VaultData,
};
use chrono::{DateTime, Utc};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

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
            Some("rustypass-export") => return parse_envelope(&value),
            Some("rustypass-encrypted-export") => {
                let pw = password.ok_or(ParseFailure::NeedsPassword)?;
                let decrypted = decrypt_encrypted_export(pw, text).map_err(|e| match e {
                    RustyPassError::InvalidPassword => ParseFailure::NeedsPassword,
                    other => ParseFailure::Invalid(other.to_string()),
                })?;
                let envelope: Value =
                    serde_json::from_str(&decrypted).map_err(|e| ParseFailure::Invalid(e.to_string()))?;
                return parse_envelope(&envelope);
            }
            _ => {} // not a RustyPass export envelope; fall through to CSV
        }
    }

    parse_csv_import(text)
}

fn parse_array<T>(value: &Value, key: &str) -> Result<Vec<T>, ParseFailure>
where
    T: DeserializeOwned,
{
    let array = value
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| ParseFailure::Invalid(format!("export JSON missing '{key}' array")))?;

    let mut parsed = Vec::with_capacity(array.len());
    for (index, item) in array.iter().enumerate() {
        let item: T = serde_json::from_value(item.clone()).map_err(|e| {
            ParseFailure::Invalid(format!("invalid {key} at index {index}: {e}"))
        })?;
        parsed.push(item);
    }
    Ok(parsed)
}

fn parse_envelope(value: &Value) -> Result<ImportData, ParseFailure> {
    let source_vault_name = value
        .get("vault_name")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let entries = parse_array::<Entry>(value, "entries")?;
    let folders = parse_array::<Folder>(value, "folders")?;
    let tags = parse_array::<Tag>(value, "tags")?;

    Ok(ImportData {
        entries,
        folders,
        tags,
        source_vault_name,
    })
}

fn parse_zip(bytes: &[u8], password: Option<&str>) -> Result<ImportData, ParseFailure> {
    let mut reader =
        zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).map_err(|e| {
            ParseFailure::Invalid(format!("Invalid ZIP archive: {}", e))
        })?;

    let mut names: Vec<String> = reader.file_names().map(|s| s.to_string()).collect();
    names.sort();

    let json_names: Vec<String> = names
        .iter()
        .filter(|n| n.to_lowercase().ends_with(".json"))
        .cloned()
        .collect();
    let mut last_json_error: Option<String> = None;

    for name in &json_names {
        let mut file = reader.by_name(name).map_err(|e| ParseFailure::Invalid(e.to_string()))?;
        let mut content = String::new();
        std::io::Read::read_to_string(&mut file, &mut content)
            .map_err(|e| ParseFailure::Invalid(e.to_string()))?;

        let value: Value = match serde_json::from_str(&content) {
            Ok(value) => value,
            Err(e) => {
                last_json_error = Some(format!("ZIP entry '{name}' is not valid JSON: {e}"));
                continue;
            }
        };

        match value.get("format").and_then(|f| f.as_str()) {
            Some(EXPORT_FORMAT) => return parse_envelope(&value),
            Some(ENCRYPTED_EXPORT_FORMAT) => {
                let pw = password.ok_or(ParseFailure::NeedsPassword)?;
                let decrypted = decrypt_encrypted_export(pw, &content).map_err(|e| match e {
                    RustyPassError::InvalidPassword => ParseFailure::NeedsPassword,
                    other => ParseFailure::Invalid(other.to_string()),
                })?;
                let envelope: Value = serde_json::from_str(&decrypted)
                    .map_err(|e| ParseFailure::Invalid(e.to_string()))?;
                return parse_envelope(&envelope);
            }
            _ => {
                if name.eq_ignore_ascii_case("vault.json") {
                    last_json_error =
                        Some(format!("ZIP entry '{name}' is not a RustyPass export"));
                }
                continue;
            }
        }
    }

    for name in names
        .iter()
        .filter(|n| n.to_lowercase().ends_with(".csv"))
    {
        let mut file = reader.by_name(name).map_err(|e| ParseFailure::Invalid(e.to_string()))?;
        let mut content = String::new();
        std::io::Read::read_to_string(&mut file, &mut content)
            .map_err(|e| ParseFailure::Invalid(e.to_string()))?;
        return parse_csv_import(&content);
    }

    Err(ParseFailure::Invalid(
        last_json_error.unwrap_or_else(|| {
            "ZIP does not contain a RustyPass export or CSV file".to_string()
        }),
    ))
}

/// Parse a RustyPass CSV export back into entries. Columns are matched by header
/// name so the import tolerates column reordering.
pub fn parse_csv_import(text: &str) -> Result<ImportData, ParseFailure> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rows = parse_csv_rows(text).map_err(|e| ParseFailure::Invalid(e))?;
    if rows.is_empty() {
        return Ok(ImportData {
            entries: vec![],
            folders: vec![],
            tags: vec![],
            source_vault_name: None,
        });
    }

    let header: Vec<String> = rows[0].iter().map(|cell| cell.trim().to_string()).collect();
    let index: HashMap<String, usize> = header
        .iter()
        .enumerate()
        .map(|(column, name)| (name.clone(), column))
        .collect();
    let has_record_type = index.contains_key("record_type");
    let has_entry_columns = ["id", "entry_type", "title", "created_at", "updated_at"]
        .iter()
        .all(|column| index.contains_key(*column));

    if !has_record_type && !has_entry_columns {
        return Err(ParseFailure::Invalid(
            "CSV is missing required entry columns".to_string(),
        ));
    }

    let mut entries: Vec<Entry> = Vec::new();
    let mut folders: Vec<Folder> = Vec::new();
    let mut tags: Vec<Tag> = Vec::new();
    let mut source_vault_name: Option<String> = None;

    for (offset, row) in rows.iter().enumerate().skip(1) {
        let record_type = if has_record_type {
            match csv_get(row, &index, "record_type") {
                Some(value) if !value.trim().is_empty() => value.trim().to_ascii_lowercase(),
                _ => "entry".to_string(),
            }
        } else {
            "entry".to_string()
        };

        if let Some(vault_name) = csv_get(row, &index, "vault_name") {
            let vault_name = vault_name.trim();
            if !vault_name.is_empty() && source_vault_name.is_none() {
                source_vault_name = Some(vault_name.to_string());
            }
        }

        match record_type.as_str() {
            "entry" => entries.push(parse_csv_entry(row, &index, offset + 1)?),
            "folder" => folders.push(parse_csv_folder(row, &index, offset + 1)?),
            "tag" => tags.push(parse_csv_tag(row, &index, offset + 1)?),
            other => {
                return Err(ParseFailure::Invalid(format!(
                    "CSV row {} has unsupported record_type '{}'",
                    offset + 1,
                    other
                )))
            }
        }
    }

    Ok(ImportData {
        entries,
        folders,
        tags,
        source_vault_name,
    })
}

fn csv_get<'a>(
    row: &'a [String],
    index: &HashMap<String, usize>,
    name: &str,
) -> Option<&'a str> {
    index
        .get(name)
        .and_then(|&column| row.get(column))
        .map(String::as_str)
}

fn csv_required<'a>(
    row: &'a [String],
    index: &HashMap<String, usize>,
    name: &str,
    row_number: usize,
) -> Result<&'a str, ParseFailure> {
    csv_get(row, index, name).ok_or_else(|| {
        ParseFailure::Invalid(format!(
            "CSV row {row_number} is missing the '{name}' column"
        ))
    })
}

fn parse_csv_entry(
    row: &[String],
    index: &HashMap<String, usize>,
    row_number: usize,
) -> Result<Entry, ParseFailure> {
    let entry_type = parse_entry_type(
        csv_required(row, index, "entry_type", row_number)?,
        row_number,
    )?;
    let created_at = parse_rfc3339_required(
        csv_required(row, index, "created_at", row_number)?,
        "created_at",
        row_number,
    )?;
    let updated_at = parse_rfc3339_required(
        csv_required(row, index, "updated_at", row_number)?,
        "updated_at",
        row_number,
    )?;

    let id = match csv_get(row, index, "id") {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => uuid::Uuid::new_v4().to_string(),
    };

    let mut entry = Entry {
        id,
        entry_type,
        title: csv_required(row, index, "title", row_number)?.to_string(),
        username: optional_string(csv_get(row, index, "username")),
        password: csv_get(row, index, "password")
            .filter(|value| !value.is_empty())
            .map(|value| SecretString(value.to_string())),
        url: optional_string(csv_get(row, index, "url")),
        email: optional_string(csv_get(row, index, "email")),
        notes: optional_string(csv_get(row, index, "notes")),
        folder_id: optional_string(csv_get(row, index, "folder_id")),
        tags: parse_tags(csv_get(row, index, "tags").unwrap_or(""), row_number)?,
        favorite: parse_bool(
            csv_get(row, index, "favorite").unwrap_or(""),
            "favorite",
            row_number,
        )?,
        created_at,
        updated_at,
        cardholder: optional_string(csv_get(row, index, "cardholder")),
        card_number: csv_get(row, index, "card_number")
            .filter(|value| !value.is_empty())
            .map(|value| SecretString(value.to_string())),
        expiry_date: optional_string(csv_get(row, index, "expiry_date")),
        cvv: csv_get(row, index, "cvv")
            .filter(|value| !value.is_empty())
            .map(|value| SecretString(value.to_string())),
        full_name: optional_string(csv_get(row, index, "full_name")),
        phone: optional_string(csv_get(row, index, "phone")),
        address: optional_string(csv_get(row, index, "address")),
        date_of_birth: optional_string(csv_get(row, index, "date_of_birth")),
        network_name: optional_string(csv_get(row, index, "network_name")),
        security_type: optional_string(csv_get(row, index, "security_type")),
        host: optional_string(csv_get(row, index, "host")),
        port: parse_optional_u16(csv_get(row, index, "port"), "port", row_number)?,
        private_key: csv_get(row, index, "private_key")
            .filter(|value| !value.is_empty())
            .map(|value| SecretString(value.to_string())),
        public_key: optional_string(csv_get(row, index, "public_key")),
        passphrase: csv_get(row, index, "passphrase")
            .filter(|value| !value.is_empty())
            .map(|value| SecretString(value.to_string())),
        product_name: optional_string(csv_get(row, index, "product_name")),
        license_key: csv_get(row, index, "license_key")
            .filter(|value| !value.is_empty())
            .map(|value| SecretString(value.to_string())),
        vendor: optional_string(csv_get(row, index, "vendor")),
        purchase_date: optional_string(csv_get(row, index, "purchase_date")),
        license_expiry_date: optional_string(csv_get(row, index, "license_expiry_date")),
        custom_fields: parse_custom_fields(
            csv_get(row, index, "custom_fields").unwrap_or(""),
            row_number,
        )?,
    };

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

    Ok(entry)
}

fn parse_csv_folder(
    row: &[String],
    index: &HashMap<String, usize>,
    row_number: usize,
) -> Result<Folder, ParseFailure> {
    let id = csv_required(row, index, "id", row_number)?.to_string();
    let name = csv_required(row, index, "folder_name", row_number)?.to_string();
    if name.trim().is_empty() {
        return Err(ParseFailure::Invalid(format!(
            "CSV row {row_number} has an empty folder name"
        )));
    }
    let created_at = parse_rfc3339_required(
        csv_required(row, index, "created_at", row_number)?,
        "created_at",
        row_number,
    )?;
    Ok(Folder {
        id,
        name,
        parent_id: optional_string(csv_get(row, index, "folder_parent_id")),
        created_at,
    })
}

fn parse_csv_tag(
    row: &[String],
    index: &HashMap<String, usize>,
    row_number: usize,
) -> Result<Tag, ParseFailure> {
    let id = csv_required(row, index, "id", row_number)?.to_string();
    let name = csv_required(row, index, "tag_name", row_number)?.to_string();
    if name.trim().is_empty() {
        return Err(ParseFailure::Invalid(format!(
            "CSV row {row_number} has an empty tag name"
        )));
    }
    let created_at = parse_rfc3339_required(
        csv_required(row, index, "created_at", row_number)?,
        "created_at",
        row_number,
    )?;
    Ok(Tag {
        id,
        name,
        color: optional_string(csv_get(row, index, "tag_color")),
        created_at,
    })
}

fn parse_entry_type(value: &str, row_number: usize) -> Result<EntryType, ParseFailure> {
    match value.trim() {
        "Login" => Ok(EntryType::Login),
        "SecureNote" => Ok(EntryType::SecureNote),
        "CreditCard" => Ok(EntryType::CreditCard),
        "DebitCard" => Ok(EntryType::DebitCard),
        "Identity" => Ok(EntryType::Identity),
        "Wifi" => Ok(EntryType::Wifi),
        "SshKey" => Ok(EntryType::SshKey),
        "SoftwareLicense" => Ok(EntryType::SoftwareLicense),
        "Custom" => Ok(EntryType::Custom),
        other => Err(ParseFailure::Invalid(format!(
            "CSV row {row_number} has unsupported entry_type '{other}'"
        ))),
    }
}

fn optional_string(value: Option<&str>) -> Option<String> {
    value.filter(|value| !value.is_empty()).map(str::to_string)
}

fn parse_tags(raw: &str, row_number: usize) -> Result<Vec<String>, ParseFailure> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(Vec::new());
    }
    if trimmed.starts_with('[') {
        let tags: Vec<String> = serde_json::from_str(raw).map_err(|e| {
            ParseFailure::Invalid(format!(
                "CSV row {row_number} has invalid tags JSON: {e}"
            ))
        })?;
        return Ok(tags);
    }
    Ok(raw
        .split(';')
        .map(|tag| tag.trim().to_string())
        .filter(|tag| !tag.is_empty())
        .collect())
}

fn parse_custom_fields(
    raw: &str,
    row_number: usize,
) -> Result<Vec<CustomField>, ParseFailure> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Ok(Vec::new());
    }
    serde_json::from_str(raw).map_err(|e| {
        ParseFailure::Invalid(format!(
            "CSV row {row_number} has invalid custom_fields JSON: {e}"
        ))
    })
}

fn parse_bool(value: &str, field: &str, row_number: usize) -> Result<bool, ParseFailure> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "false" => Ok(false),
        "true" => Ok(true),
        other => Err(ParseFailure::Invalid(format!(
            "CSV row {row_number} has invalid {field} value '{other}'"
        ))),
    }
}

fn parse_optional_u16(
    value: Option<&str>,
    field: &str,
    row_number: usize,
) -> Result<Option<u16>, ParseFailure> {
    match value {
        None | Some("") => Ok(None),
        Some(value) => value.parse::<u16>().map(Some).map_err(|e| {
            ParseFailure::Invalid(format!(
                "CSV row {row_number} has invalid {field} value '{value}': {e}"
            ))
        }),
    }
}

fn parse_rfc3339_required(
    value: &str,
    field: &str,
    row_number: usize,
) -> Result<DateTime<Utc>, ParseFailure> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .map_err(|e| {
            ParseFailure::Invalid(format!(
                "CSV row {row_number} has invalid RFC3339 {field} value '{value}': {e}"
            ))
        })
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
        assert_eq!(parsed.source_vault_name.as_deref(), Some("Test Vault"));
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
