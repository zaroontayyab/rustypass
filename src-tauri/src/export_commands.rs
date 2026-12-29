use crate::commands::{VaultState, err};
use crate::error::RustyPassError;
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
    let json = crate::export::export_json(meta, data).map_err(err)?;
    let entries = vec![("vault.json", json.as_bytes())];
    crate::export::create_zip(&entries).map_err(err)
}

#[tauri::command]
pub fn decrypt_export(password: String, payload: String) -> Result<String, String> {
    crate::export::decrypt_encrypted_export(&password, &payload).map_err(err)
}

#[tauri::command]
pub fn save_export_file(path: String, content: Vec<u8>) -> Result<(), String> {
    use std::fs;
    fs::write(&path, content).map_err(|e| e.to_string())
}
