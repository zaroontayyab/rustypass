use crate::vault;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
pub struct VaultInfo {
    pub name: String,
}

#[tauri::command]
pub fn create_vault(name: String, password: String) -> Result<String, String> {
    let p = vault::create_vault(&name, &password)?;
    Ok(p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn unlock_vault(name: String, password: String) -> Result<(), String> {
    let path = vault::vault_dir().join(format!("{}.rustypass", name));
    let _ = vault::unlock_vault(&path, &password)?;
    Ok(())
}

#[tauri::command]
pub fn lock_vault() -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn list_vaults() -> Vec<String> {
    vault::list_vaults()
}
