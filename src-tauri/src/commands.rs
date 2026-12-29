use crate::error::RustyPassError;
use crate::models::{
    CustomField, CustomFieldType, Entry, EntryType, Folder, SecretString, Tag, VaultData,
    VaultMeta, VaultSettings,
};
use crate::vault::{
    change_password, create_vault, delete_vault, list_vault_files, rename_vault,
    save_vault, unlock_vault, vault_path, verify_vault_integrity,
};
use crate::import::{parse_import, merge_into};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Clone, Serialize, Deserialize)]
pub struct AppState {
    pub vault_path: Option<PathBuf>,
    pub meta: Option<VaultMeta>,
    pub data: Option<VaultData>,
    pub is_unlocked: bool,
    pub dek: Option<[u8; 32]>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            vault_path: None,
            meta: None,
            data: None,
            is_unlocked: false,
            dek: None,
        }
    }
}

pub type VaultState = Arc<Mutex<AppState>>;

pub fn err(e: RustyPassError) -> String {
    e.to_string()
}

// ---------- Request/Response types ----------

#[derive(Deserialize)]
pub struct CreateVaultRequest {
    pub name: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct CreateVaultResponse {
    pub path: String,
    pub name: String,
    pub id: String,
}

#[derive(Deserialize)]
pub struct PreviewImportRequest {
    pub file_base64: String,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Serialize)]
pub struct ImportPreview {
    pub format: String,
    pub entry_count: usize,
    pub folder_count: usize,
    pub tag_count: usize,
    pub source_vault_name: Option<String>,
}

#[derive(Deserialize)]
pub struct ImportIntoVaultRequest {
    pub file_base64: String,
    #[serde(default)]
    pub password: Option<String>,
    pub target_vault: String,
    #[serde(default)]
    pub new_vault_password: Option<String>,
}

#[derive(Serialize)]
pub struct ImportResult {
    pub vault_name: String,
    pub entries_imported: usize,
    pub folders_imported: usize,
    pub tags_imported: usize,
}

#[derive(Deserialize)]
pub struct UnlockVaultRequest {
    pub name: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct UnlockVaultResponse {
    pub name: String,
    pub id: String,
    pub entry_count: usize,
    pub settings: VaultSettings,
}

#[derive(Deserialize)]
pub struct CreateEntryRequest {
    pub entry_type: String,
    pub title: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub url: Option<String>,
    pub email: Option<String>,
    pub notes: Option<String>,
    pub folder_id: Option<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub cardholder: Option<String>,
    pub card_number: Option<String>,
    pub expiry_date: Option<String>,
    pub cvv: Option<String>,
    pub full_name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub date_of_birth: Option<String>,
    pub network_name: Option<String>,
    pub security_type: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub private_key: Option<String>,
    pub public_key: Option<String>,
    pub passphrase: Option<String>,
    pub product_name: Option<String>,
    pub license_key: Option<String>,
    pub vendor: Option<String>,
    pub purchase_date: Option<String>,
    pub license_expiry_date: Option<String>,
    pub custom_fields: Option<Vec<CustomFieldRequest>>,
}

#[derive(Deserialize, Clone)]
pub struct CustomFieldRequest {
    pub name: String,
    pub value: String,
    pub field_type: String,
}

#[derive(Deserialize)]
pub struct UpdateEntryRequest {
    pub id: String,
    pub title: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub url: Option<String>,
    pub email: Option<String>,
    pub notes: Option<String>,
    pub folder_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub favorite: Option<bool>,
    pub cardholder: Option<String>,
    pub card_number: Option<String>,
    pub expiry_date: Option<String>,
    pub cvv: Option<String>,
    pub full_name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub date_of_birth: Option<String>,
    pub network_name: Option<String>,
    pub security_type: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub private_key: Option<String>,
    pub public_key: Option<String>,
    pub passphrase: Option<String>,
    pub product_name: Option<String>,
    pub license_key: Option<String>,
    pub vendor: Option<String>,
    pub purchase_date: Option<String>,
    pub license_expiry_date: Option<String>,
    pub custom_fields: Option<Vec<CustomFieldRequest>>,
}

#[derive(Deserialize)]
pub struct DeleteEntryRequest {
    pub id: String,
}

#[derive(Deserialize)]
pub struct SearchRequest {
    pub query: String,
}

#[derive(Deserialize)]
pub struct CreateFolderRequest {
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateFolderRequest {
    pub id: String,
    pub name: Option<String>,
    pub parent_id: Option<Option<String>>,
}

#[derive(Deserialize)]
pub struct DeleteFolderRequest {
    pub id: String,
}

#[derive(Deserialize)]
pub struct CreateTagRequest {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateSettingsRequest {
    pub auto_lock_minutes: Option<Option<u32>>,
    pub lock_on_windows_lock: Option<bool>,
    pub lock_on_minimize: Option<bool>,
    pub lock_on_close: Option<bool>,
    pub clipboard_timeout_seconds: Option<u32>,
    pub theme: Option<String>,
    pub accent_color: Option<String>,
}

#[derive(Serialize)]
pub struct EntryListItem {
    pub id: String,
    pub entry_type: String,
    pub title: String,
    pub username: Option<String>,
    pub url: Option<String>,
    pub email: Option<String>,
    pub folder_id: Option<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize)]
pub struct VaultListItem {
    pub name: String,
}

#[derive(Serialize)]
pub struct PasswordStrength {
    pub score: u8,
    pub feedback: Vec<String>,
    pub suggestions: Vec<String>,
    pub entropy_bits: f64,
}

#[derive(Deserialize)]
pub struct GeneratePasswordRequest {
    pub length: usize,
    pub uppercase: bool,
    pub lowercase: bool,
    pub numbers: bool,
    pub symbols: bool,
    pub exclude_ambiguous: bool,
    pub exclude_similar: bool,
    pub custom_chars: Option<String>,
    pub passphrase: bool,
    pub word_count: Option<usize>,
    pub separator: Option<String>,
}

#[derive(Serialize)]
pub struct GeneratePasswordResponse {
    pub password: String,
    pub strength: PasswordStrength,
}

// ---------- Commands ----------

#[tauri::command]
pub fn list_vaults() -> Result<Vec<VaultListItem>, String> {
    let names = list_vault_files();
    Ok(names.into_iter().map(|n| VaultListItem { name: n }).collect())
}

#[tauri::command]
pub fn create_vault_cmd(
    req: CreateVaultRequest,
    state: State<'_, VaultState>,
) -> Result<CreateVaultResponse, String> {
    if req.name.is_empty() {
        return Err("Vault name is required".into());
    }
    if req.password.is_empty() {
        return Err("Master password is required".into());
    }

    let (path, dek) = create_vault(&req.name, &req.password).map_err(err)?;
    let meta = VaultMeta::new(req.name.clone());
    let mut s = state.lock().map_err(|e| e.to_string())?;
    if s.is_unlocked {
        s.vault_path = None;
        s.meta = None;
        s.data = None;
        s.is_unlocked = false;
        s.dek = None;
    }
    s.vault_path = Some(path.clone());
    s.meta = Some(meta.clone());
    s.data = Some(VaultData::default());
    s.is_unlocked = true;
    s.dek = Some(dek);

    Ok(CreateVaultResponse {
        path: path.to_string_lossy().to_string(),
        name: req.name,
        id: meta.id,
    })
}

#[tauri::command]
pub fn unlock_vault_cmd(
    req: UnlockVaultRequest,
    state: State<'_, VaultState>,
) -> Result<UnlockVaultResponse, String> {
    let path = vault_path(&req.name);
    if !path.exists() {
        return Err(format!("Vault not found: {}", req.name));
    }

    let (meta, data, dek) = unlock_vault(&path, &req.password).map_err(err)?;

    let mut s = state.lock().map_err(|e| e.to_string())?;
    if s.is_unlocked {
        s.vault_path = None;
        s.meta = None;
        s.data = None;
        s.is_unlocked = false;
        s.dek = None;
    }
    s.vault_path = Some(path);
    s.meta = Some(meta.clone());
    s.data = Some(data.clone());
    s.is_unlocked = true;
    s.dek = Some(dek);

    Ok(UnlockVaultResponse {
        name: req.name,
        id: meta.id,
        entry_count: data.entries.len(),
        settings: meta.settings.clone(),
    })
}

#[tauri::command]
pub fn lock_vault(state: State<'_, VaultState>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    s.vault_path = None;
    s.meta = None;
    s.data = None;
    s.is_unlocked = false;
    s.dek = None;
    Ok(())
}

#[tauri::command]
pub fn is_vault_unlocked(state: State<'_, VaultState>) -> Result<bool, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    Ok(s.is_unlocked)
}

#[tauri::command]
pub fn get_vault_info(state: State<'_, VaultState>) -> Result<Option<VaultMeta>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    Ok(s.meta.clone())
}

#[tauri::command]
pub fn get_settings(state: State<'_, VaultState>) -> Result<Option<VaultSettings>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    Ok(s.meta.as_ref().map(|m| m.settings.clone()))
}

#[tauri::command]
pub fn update_settings(
    req: UpdateSettingsRequest,
    state: State<'_, VaultState>,
) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let meta = s.meta.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    if let Some(v) = req.auto_lock_minutes {
        meta.settings.auto_lock_minutes = v;
    }
    if let Some(v) = req.lock_on_windows_lock {
        meta.settings.lock_on_windows_lock = v;
    }
    if let Some(v) = req.lock_on_minimize {
        meta.settings.lock_on_minimize = v;
    }
    if let Some(v) = req.lock_on_close {
        meta.settings.lock_on_close = v;
    }
    if let Some(v) = req.clipboard_timeout_seconds {
        meta.settings.clipboard_timeout_seconds = v;
    }
    if let Some(v) = req.theme {
        meta.settings.theme = v;
    }
    if let Some(v) = req.accent_color {
        meta.settings.accent_color = v;
    }
    let settings_clone = meta.settings.clone();
    meta.updated_at = chrono::Utc::now();
    let path_clone = s.vault_path.clone();
    let data_clone = s.data.clone();
    let dek_clone = s.dek;
    drop(s);
    if let (Some(path), Some(data), Some(dek)) = (path_clone, data_clone, dek_clone) {
        let _ = crate::vault::save_vault(&path, &data, &dek, &settings_clone);
    }
    Ok(())
}

#[tauri::command]
pub fn export_vault(state: State<'_, VaultState>) -> Result<String, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let path = s.vault_path.clone().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    use base64::{Engine as _, engine::general_purpose};
    Ok(general_purpose::STANDARD.encode(&bytes))
}

#[tauri::command]
pub fn import_vault(name: String, data: String) -> Result<(), String> {
    if name.is_empty() { return Err("name required".into()); }
    let path = crate::vault::vault_path(&name);
    if path.exists() { return Err("vault already exists".into()); }
    use base64::{Engine as _, engine::general_purpose};
    let bytes = general_purpose::STANDARD.decode(&data).map_err(|e| e.to_string())?;
    std::fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn preview_import(req: PreviewImportRequest) -> Result<ImportPreview, String> {
    use base64::{Engine as _, engine::general_purpose};
    let bytes = general_purpose::STANDARD.decode(&req.file_base64).map_err(|e| e.to_string())?;
    let parsed = match parse_import(&bytes, req.password.as_deref()) {
        Ok(d) => d,
        Err(crate::import::ParseFailure::NeedsPassword) => return Err("NEEDS_PASSWORD".into()),
        Err(crate::import::ParseFailure::Invalid(m)) => return Err(m),
    };
    Ok(ImportPreview {
        format: "rustypass-export".to_string(),
        entry_count: parsed.entries.len(),
        folder_count: parsed.folders.len(),
        tag_count: parsed.tags.len(),
        source_vault_name: parsed.source_vault_name,
    })
}

#[tauri::command]
pub fn import_into_vault(
    req: ImportIntoVaultRequest,
    state: State<'_, VaultState>,
) -> Result<ImportResult, String> {
    use base64::{Engine as _, engine::general_purpose};
    let bytes = general_purpose::STANDARD.decode(&req.file_base64).map_err(|e| e.to_string())?;
    let parsed = match parse_import(&bytes, req.password.as_deref()) {
        Ok(d) => d,
        Err(crate::import::ParseFailure::NeedsPassword) => return Err("NEEDS_PASSWORD".into()),
        Err(crate::import::ParseFailure::Invalid(m)) => return Err(m),
    };

    let target_vault = req.target_vault.clone();
    let path = crate::vault::vault_path(&target_vault);

    let is_new = !path.exists();

    if is_new {
    let new_pw = req
        .new_vault_password
        .as_deref()
        .ok_or_else(|| "Master password is required to create a new vault".to_string())?;
        if new_pw.is_empty() {
            return Err("Master password cannot be empty".into());
        }
        create_vault(&target_vault, new_pw).map_err(err)?;
        let (meta, mut data, dek) = unlock_vault(&path, new_pw).map_err(err)?;
        let (e, f, t) = merge_into(&mut data, parsed);
        save_vault(&path, &data, &dek, &meta.settings).map_err(err)?;
        activate_vault(state, path, meta, data, dek)?;
        Ok(ImportResult {
            vault_name: target_vault,
            entries_imported: e,
            folders_imported: f,
            tags_imported: t,
        })
    } else {
        let pw = req
            .new_vault_password
            .as_deref()
            .ok_or_else(|| format!("Master password required to unlock vault '{target_vault}'"))?;
        if pw.is_empty() {
            return Err("Master password cannot be empty".into());
        }
        let (meta, mut data, dek) = unlock_vault(&path, pw).map_err(err)?;
        let (e, f, t) = merge_into(&mut data, parsed);
        save_vault(&path, &data, &dek, &meta.settings).map_err(err)?;
        activate_vault(state, path, meta, data, dek)?;
        Ok(ImportResult {
            vault_name: target_vault,
            entries_imported: e,
            folders_imported: f,
            tags_imported: t,
        })
    }
}

fn activate_vault(
    state: State<'_, VaultState>,
    path: std::path::PathBuf,
    meta: crate::models::VaultMeta,
    data: crate::models::VaultData,
    dek: [u8; 32],
) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    if s.is_unlocked {
        s.vault_path = None;
        s.meta = None;
        s.data = None;
        s.dek = None;
        s.is_unlocked = false;
    }
    s.vault_path = Some(path);
    s.meta = Some(meta);
    s.data = Some(data);
    s.dek = Some(dek);
    s.is_unlocked = true;
    Ok(())
}


#[tauri::command]
pub fn list_entries(state: State<'_, VaultState>) -> Result<Vec<EntryListItem>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    Ok(data.entries.iter().map(|e| EntryListItem {
        id: e.id.clone(),
        entry_type: format!("{:?}", e.entry_type),
        title: e.title.clone(),
        username: e.username.clone(),
        url: e.url.clone(),
        email: e.email.clone(),
        folder_id: e.folder_id.clone(),
        tags: e.tags.clone(),
        favorite: e.favorite,
        created_at: e.created_at.to_rfc3339(),
        updated_at: e.updated_at.to_rfc3339(),
    }).collect())
}

#[tauri::command]
pub fn get_entry(id: String, state: State<'_, VaultState>) -> Result<Option<Entry>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    Ok(data.get_entry(&id).cloned())
}

#[tauri::command]
pub fn create_entry(req: CreateEntryRequest, state: State<'_, VaultState>) -> Result<String, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;

    let entry_type: EntryType = match req.entry_type.as_str() {
        "login" => EntryType::Login,
        "secure_note" => EntryType::SecureNote,
        "credit_card" => EntryType::CreditCard,
        "debit_card" => EntryType::DebitCard,
        "identity" => EntryType::Identity,
        "wifi" => EntryType::Wifi,
        "ssh_key" => EntryType::SshKey,
        "software_license" => EntryType::SoftwareLicense,
        "custom" => EntryType::Custom,
        _ => return Err("Invalid entry type".into()),
    };

    let mut entry = match entry_type {
        EntryType::Login => Entry::new_login(&req.title),
        EntryType::SecureNote => Entry::new_secure_note(&req.title),
        EntryType::CreditCard => Entry::new_credit_card(&req.title),
        EntryType::DebitCard => Entry::new_credit_card(&req.title),
        EntryType::Identity => Entry::new_identity(&req.title),
        EntryType::Wifi => Entry::new_wifi(&req.title),
        EntryType::SshKey => Entry::new_ssh_key(&req.title),
        EntryType::SoftwareLicense => Entry::new_software_license(&req.title),
        EntryType::Custom => Entry::new_custom(&req.title),
    };

    entry.username = req.username;
    entry.password = req.password.map(|p| SecretString(p));
    entry.url = req.url;
    entry.email = req.email;
    entry.notes = req.notes;
    entry.folder_id = req.folder_id;
    entry.tags = req.tags;
    entry.favorite = req.favorite;
    entry.cardholder = req.cardholder;
    entry.card_number = req.card_number.map(|s| SecretString(s));
    entry.expiry_date = req.expiry_date;
    entry.cvv = req.cvv.map(|s| SecretString(s));
    entry.full_name = req.full_name;
    entry.phone = req.phone;
    entry.address = req.address;
    entry.date_of_birth = req.date_of_birth;
    entry.network_name = req.network_name;
    entry.security_type = req.security_type;
    entry.host = req.host;
    entry.port = req.port;
    entry.private_key = req.private_key.map(|s| SecretString(s));
    entry.public_key = req.public_key;
    entry.passphrase = req.passphrase.map(|s| SecretString(s));
    entry.product_name = req.product_name;
    entry.license_key = req.license_key.map(|s| SecretString(s));
    entry.vendor = req.vendor;
    entry.purchase_date = req.purchase_date;
    entry.license_expiry_date = req.license_expiry_date;

    if let Some(cf) = req.custom_fields {
        entry.custom_fields = cf.into_iter().map(|c| {
            let ft = match c.field_type.as_str() {
                "password" => CustomFieldType::Password,
                "url" => CustomFieldType::Url,
                "email" => CustomFieldType::Email,
                "number" => CustomFieldType::Number,
                _ => CustomFieldType::Text,
            };
            CustomField {
                id: uuid::Uuid::new_v4().to_string(),
                name: c.name,
                value: SecretString(c.value),
                field_type: ft,
            }
        }).collect();
    }

    data.entries.push(entry.clone());
    let id = entry.id.clone();
    s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());

    let path_clone = s.vault_path.clone();
    drop(s);

    if let Some(path) = path_clone {
        let s2 = state.lock().map_err(|e| e.to_string())?;
        let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
        save_vault(&path, data2, &dek, &settings).map_err(err)?;
    }

    Ok(id)
}

#[tauri::command]
pub fn update_entry(req: UpdateEntryRequest, state: State<'_, VaultState>) -> Result<(), String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let entry = data.get_entry_mut(&req.id).ok_or_else(|| RustyPassError::EntryNotFound(req.id.clone()).to_string())?;

    if let Some(v) = req.title { entry.title = v; }
    if let Some(v) = req.username { entry.username = Some(v); }
    if let Some(v) = req.password { entry.password = Some(SecretString(v)); }
    if let Some(v) = req.url { entry.url = Some(v); }
    if let Some(v) = req.email { entry.email = Some(v); }
    if let Some(v) = req.notes { entry.notes = Some(v); }
    if let Some(v) = req.folder_id { entry.folder_id = Some(v); }
    if let Some(v) = req.tags { entry.tags = v; }
    if let Some(v) = req.favorite { entry.favorite = v; }
    if let Some(v) = req.cardholder { entry.cardholder = Some(v); }
    if let Some(v) = req.card_number { entry.card_number = Some(SecretString(v)); }
    if let Some(v) = req.expiry_date { entry.expiry_date = Some(v); }
    if let Some(v) = req.cvv { entry.cvv = Some(SecretString(v)); }
    if let Some(v) = req.full_name { entry.full_name = Some(v); }
    if let Some(v) = req.phone { entry.phone = Some(v); }
    if let Some(v) = req.address { entry.address = Some(v); }
    if let Some(v) = req.date_of_birth { entry.date_of_birth = Some(v); }
    if let Some(v) = req.network_name { entry.network_name = Some(v); }
    if let Some(v) = req.security_type { entry.security_type = Some(v); }
    if let Some(v) = req.host { entry.host = Some(v); }
    if let Some(v) = req.port { entry.port = Some(v); }
    if let Some(v) = req.private_key { entry.private_key = Some(SecretString(v)); }
    if let Some(v) = req.public_key { entry.public_key = Some(v); }
    if let Some(v) = req.passphrase { entry.passphrase = Some(SecretString(v)); }
    if let Some(v) = req.product_name { entry.product_name = Some(v); }
    if let Some(v) = req.license_key { entry.license_key = Some(SecretString(v)); }
    if let Some(v) = req.vendor { entry.vendor = Some(v); }
    if let Some(v) = req.purchase_date { entry.purchase_date = Some(v); }
    if let Some(v) = req.license_expiry_date { entry.license_expiry_date = Some(v); }
    if let Some(cf) = req.custom_fields {
        entry.custom_fields = cf.into_iter().map(|c| {
            let ft = match c.field_type.as_str() {
                "password" => CustomFieldType::Password,
                "url" => CustomFieldType::Url,
                "email" => CustomFieldType::Email,
                "number" => CustomFieldType::Number,
                _ => CustomFieldType::Text,
            };
            CustomField {
                id: uuid::Uuid::new_v4().to_string(),
                name: c.name,
                value: SecretString(c.value),
                field_type: ft,
            }
        }).collect();
    }
    entry.updated_at = chrono::Utc::now();
    s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());

    let path_clone = s.vault_path.clone();
    drop(s);

    if let Some(path) = path_clone {
        let s2 = state.lock().map_err(|e| e.to_string())?;
        let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
        save_vault(&path, data2, &dek, &settings).map_err(err)?;
    }

    Ok(())
}

#[tauri::command]
pub fn delete_entry(req: DeleteEntryRequest, state: State<'_, VaultState>) -> Result<bool, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let removed = data.remove_entry(&req.id);
    if removed {
        s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());
        let path_clone = s.vault_path.clone();
        drop(s);

        if let Some(path) = path_clone {
            let s2 = state.lock().map_err(|e| e.to_string())?;
            let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
            let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
            let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
            save_vault(&path, data2, &dek, &settings).map_err(err)?;
        }
    }
    Ok(removed)
}

#[tauri::command]
pub fn search_entries(req: SearchRequest, state: State<'_, VaultState>) -> Result<Vec<EntryListItem>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let results = data.search(&req.query);
    Ok(results.iter().map(|e| EntryListItem {
        id: e.id.clone(),
        entry_type: format!("{:?}", e.entry_type),
        title: e.title.clone(),
        username: e.username.clone(),
        url: e.url.clone(),
        email: e.email.clone(),
        folder_id: e.folder_id.clone(),
        tags: e.tags.clone(),
        favorite: e.favorite,
        created_at: e.created_at.to_rfc3339(),
        updated_at: e.updated_at.to_rfc3339(),
    }).collect())
}

#[tauri::command]
pub fn list_folders(state: State<'_, VaultState>) -> Result<Vec<Folder>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    Ok(data.folders.clone())
}

#[tauri::command]
pub fn create_folder(req: CreateFolderRequest, state: State<'_, VaultState>) -> Result<Folder, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let folder = Folder {
        id: uuid::Uuid::new_v4().to_string(),
        name: req.name,
        parent_id: req.parent_id,
        created_at: chrono::Utc::now(),
    };
    data.folders.push(folder.clone());
    s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());

    let path_clone = s.vault_path.clone();
    drop(s);

    if let Some(path) = path_clone {
        let s2 = state.lock().map_err(|e| e.to_string())?;
        let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
        save_vault(&path, data2, &dek, &settings).map_err(err)?;
    }

    Ok(folder)
}

#[tauri::command]
pub fn update_folder(req: UpdateFolderRequest, state: State<'_, VaultState>) -> Result<Folder, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let folder_idx = data.folders.iter().position(|f| f.id == req.id).ok_or_else(|| RustyPassError::FolderNotFound(req.id.clone()).to_string())?;
    if let Some(v) = req.name { data.folders[folder_idx].name = v; }
    if let Some(v) = req.parent_id { data.folders[folder_idx].parent_id = v; }
    let folder_clone = data.folders[folder_idx].clone();
    s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());

    let path_clone = s.vault_path.clone();
    drop(s);

    if let Some(path) = path_clone {
        let s2 = state.lock().map_err(|e| e.to_string())?;
        let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
        save_vault(&path, data2, &dek, &settings).map_err(err)?;
    }

    Ok(folder_clone)
}

#[tauri::command]
pub fn delete_folder(req: DeleteFolderRequest, state: State<'_, VaultState>) -> Result<bool, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let removed = data.remove_folder(&req.id);
    if removed {
        s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());
        let path_clone = s.vault_path.clone();
        drop(s);

        if let Some(path) = path_clone {
            let s2 = state.lock().map_err(|e| e.to_string())?;
            let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
            let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
            let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
            save_vault(&path, data2, &dek, &settings).map_err(err)?;
        }
    }
    Ok(removed)
}

#[tauri::command]
pub fn list_tags(state: State<'_, VaultState>) -> Result<Vec<Tag>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    Ok(data.tags.clone())
}

#[tauri::command]
pub fn create_tag(req: CreateTagRequest, state: State<'_, VaultState>) -> Result<Tag, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let tag = Tag {
        id: uuid::Uuid::new_v4().to_string(),
        name: req.name,
        color: req.color,
        created_at: chrono::Utc::now(),
    };
    data.tags.push(tag.clone());
    s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());

    let path_clone = s.vault_path.clone();
    drop(s);

    if let Some(path) = path_clone {
        let s2 = state.lock().map_err(|e| e.to_string())?;
        let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
        save_vault(&path, data2, &dek, &settings).map_err(err)?;
    }

    Ok(tag)
}

#[tauri::command]
pub fn delete_vault_cmd(name: String, state: State<'_, VaultState>) -> Result<(), String> {
    let path = vault_path(&name);
    delete_vault(&name).map_err(err)?;
    let mut s = state.lock().map_err(|e| e.to_string())?;
    if s.vault_path.as_ref().map_or(false, |p| p == &path) {
        s.vault_path = None;
        s.meta = None;
        s.data = None;
        s.is_unlocked = false;
        s.dek = None;
    }
    Ok(())
}

#[tauri::command]
pub fn rename_vault_cmd(old_name: String, new_name: String, state: State<'_, VaultState>) -> Result<String, String> {
    let new_path = rename_vault(&old_name, &new_name).map_err(err)?;
    let mut s = state.lock().map_err(|e| e.to_string())?;
    if s.vault_path.as_ref().map_or(false, |p| p == &vault_path(&old_name)) {
        s.vault_path = Some(new_path.clone());
        if let Some(meta) = s.meta.as_mut() {
            meta.name = new_name.clone();
            meta.id = new_name.clone();
        }
    }
    Ok(new_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn change_password_cmd(old_password: String, new_password: String, state: State<'_, VaultState>) -> Result<(), String> {
    let path = {
        let s = state.lock().map_err(|e| e.to_string())?;
        s.vault_path.as_ref().cloned().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?
    };
    change_password(&path, &old_password, &new_password).map_err(err)?;
    Ok(())
}

#[tauri::command]
pub fn verify_vault(name: String, password: String) -> Result<bool, String> {
    let path = vault_path(&name);
    verify_vault_integrity(&path, &password).map_err(err)
}

#[tauri::command]
pub fn duplicate_entry(id: String, state: State<'_, VaultState>) -> Result<String, String> {
    let mut s = state.lock().map_err(|e| e.to_string())?;
    let data = s.data.as_mut().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let original = data.get_entry(&id).ok_or_else(|| RustyPassError::EntryNotFound(id.clone()).to_string())?;
    let mut copy = original.clone();
    copy.id = uuid::Uuid::new_v4().to_string();
    copy.title = format!("{} (Copy)", original.title);
    copy.updated_at = chrono::Utc::now();
    copy.created_at = chrono::Utc::now();
    data.entries.push(copy.clone());
    let id = copy.id.clone();
    s.meta.as_mut().map(|m| m.updated_at = chrono::Utc::now());

    let path_clone = s.vault_path.clone();
    drop(s);

    if let Some(path) = path_clone {
        let s2 = state.lock().map_err(|e| e.to_string())?;
        let data2 = s2.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let dek = s2.dek.ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
        let settings = s2.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
        save_vault(&path, data2, &dek, &settings).map_err(err)?;
    }

    Ok(id)
}

#[tauri::command]
pub fn get_password_strength(password: String) -> PasswordStrength {
    let mut score: u8 = 0;
    let mut feedback: Vec<String> = Vec::new();
    let mut suggestions: Vec<String> = Vec::new();

    let len = password.len();
    if len >= 12 { score += 2; } else if len >= 8 { score += 1; } else { feedback.push("Password is too short. Use at least 12 characters.".into()); }
    if password.chars().any(|c| c.is_lowercase()) { score += 1; } else { suggestions.push("Add lowercase letters.".into()); }
    if password.chars().any(|c| c.is_uppercase()) { score += 1; } else { suggestions.push("Add uppercase letters.".into()); }
    if password.chars().any(|c| c.is_ascii_digit()) { score += 1; } else { suggestions.push("Add numbers.".into()); }
    if password.chars().any(|c| !c.is_ascii_alphanumeric()) { score += 1; } else { suggestions.push("Add symbols.".into()); }
    if score == 5 { feedback.push("Strong password.".into()); } else if score >= 3 { feedback.push("Moderate password.".into()); } else { feedback.push("Weak password.".into()); }

    let charset_size: u64 = if password.chars().any(|c| c.is_lowercase()) { 26 } else { 0 }
        + if password.chars().any(|c| c.is_uppercase()) { 26 } else { 0 }
        + if password.chars().any(|c| c.is_ascii_digit()) { 10 } else { 0 }
        + if password.chars().any(|c| !c.is_ascii_alphanumeric()) { 32 } else { 0 };
    let entropy_bits = if charset_size > 0 && len > 0 {
        (len as f64) * (charset_size as f64).log2()
    } else {
        0.0
    };

    PasswordStrength {
        score: score.min(5),
        feedback,
        suggestions,
        entropy_bits,
    }
}

#[tauri::command]
pub fn generate_password(req: GeneratePasswordRequest) -> Result<GeneratePasswordResponse, String> {
    use rand::Rng;
    let mut rng = rand::rngs::OsRng;

    let mut chars: Vec<char> = Vec::new();
    if req.uppercase { chars.extend('A'..='Z'); }
    if req.lowercase { chars.extend('a'..='z'); }
    if req.numbers { chars.extend('0'..='9'); }
    if req.symbols { chars.extend("!@#$%^&*()-_=+[]{}|;:,.<>?".chars()); }

    let ambiguous: &[char] = &['i', 'l', 'L', '1', 'o', 'O', '0'];
    let similar: &[char] = &['{', '}', '[', ']', '(', ')', '/', '\\', '|', '<', '>', '"', '\'', '`', ';', ':'];

    if req.exclude_ambiguous { chars.retain(|c| !ambiguous.contains(c)); }
    if req.exclude_similar { chars.retain(|c| !similar.contains(c)); }

    if let Some(custom) = &req.custom_chars {
        if !custom.is_empty() {
            chars = custom.chars().collect();
        }
    }

    if chars.is_empty() {
        return Err("No character set selected".into());
    }

    let password = if req.passphrase {
        let word_count = req.word_count.unwrap_or(4);
        let separator = req.separator.as_deref().unwrap_or("-");
        let words = ["correct", "horse", "battery", "staple", "apple", "bridge", "cloud", "door", "eagle", "forest", "garden", "house", "island", "jungle", "keyboard", "lantern"];
        let mut pass = Vec::new();
        for _ in 0..word_count {
            let idx = rng.gen_range(0..words.len());
            pass.push(words[idx].to_string());
        }
        pass.join(separator)
    } else {
        let len = req.length.max(8).min(128);
        (0..len).map(|_| {
            let idx = rng.gen_range(0..chars.len());
            chars[idx]
        }).collect()
    };

    let strength = get_password_strength(password.clone());

    Ok(GeneratePasswordResponse {
        password,
        strength,
    })
}
