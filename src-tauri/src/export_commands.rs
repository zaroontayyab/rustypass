use crate::commands::{VaultState, err};
use crate::error::RustyPassError;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use tauri::State;
use zeroize::Zeroize;

#[tauri::command]
pub fn export_vault_json(state: State<'_, VaultState>) -> Result<String, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let meta = s.meta.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    crate::export::export_json(meta, data).map_err(err)
}

#[tauri::command]
pub fn export_vault_csv(state: State<'_, VaultState>) -> Result<String, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let meta = s.meta.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    crate::export::export_csv(meta, data).map_err(err)
}

#[tauri::command]
pub fn export_vault_encrypted(state: State<'_, VaultState>, password: String) -> Result<String, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let meta = s.meta.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    crate::export::export_encrypted_json(meta, data, &password).map_err(err)
}

#[tauri::command]
pub fn export_vault_zip(state: State<'_, VaultState>) -> Result<Vec<u8>, String> {
    let s = state.lock().map_err(|e| e.to_string())?;
    let meta = s.meta.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    crate::export::export_zip(meta, data).map_err(err)
}

#[tauri::command]
pub fn export_vault_encrypted_zip(
    state: State<'_, VaultState>,
    password: String,
) -> Result<Vec<u8>, String> {
    if password.is_empty() {
        return Err("Export password cannot be empty".to_string());
    }
    let s = state.lock().map_err(|e| e.to_string())?;
    let meta = s.meta.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let data = s.data.as_ref().ok_or_else(|| RustyPassError::NoVaultUnlocked.to_string())?;
    let json = crate::export::export_encrypted_json(meta, data, &password).map_err(err)?;
    let entries = vec![("vault.json", json.as_bytes())];
    crate::export::create_zip(&entries).map_err(err)
}

#[tauri::command]
pub fn decrypt_export(password: String, payload: String) -> Result<String, String> {
    crate::export::decrypt_encrypted_export(&password, &payload).map_err(err)
}

/// Atomically write `content` to `path`.
///
/// A uniquely-named temp file is created in the same directory as `path`, the
/// contents are written and fsynced, and the temp file is renamed over `path`
/// so the export is never visible as a partial file. The plaintext buffer is
/// zeroized once it has been persisted.
#[tauri::command]
pub fn save_export_file(path: String, mut content: Vec<u8>) -> Result<(), String> {
    let path = PathBuf::from(&path);
    let parent = path.parent().ok_or_else(|| "Export path has no parent directory".to_string())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;

    let temp_path = parent.join(format!(".rustypass-export-{}.tmp", std::process::id()));
    let mut file = File::create(&temp_path).map_err(|e| e.to_string())?;
    file.write_all(&content).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);

    fs::rename(&temp_path, &path).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        e.to_string()
    })?;

    content.zeroize();

    Ok(())
}
