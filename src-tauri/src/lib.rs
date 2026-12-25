mod autolock;
mod commands;
mod crypto;
mod error;
mod models;
mod vault;

use std::sync::{Arc, Mutex};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Arc::new(Mutex::new(commands::AppState::default())))
        .invoke_handler(tauri::generate_handler![
            commands::list_vaults,
            commands::create_vault_cmd,
            commands::unlock_vault_cmd,
            commands::lock_vault,
            commands::is_vault_unlocked,
            commands::get_vault_info,
            commands::get_settings,
            commands::update_settings,
            commands::list_entries,
            commands::get_entry,
            commands::create_entry,
            commands::update_entry,
            commands::delete_entry,
            commands::search_entries,
            commands::list_folders,
            commands::create_folder,
            commands::update_folder,
            commands::delete_folder,
            commands::list_tags,
            commands::create_tag,
            commands::duplicate_entry,
            commands::delete_vault_cmd,
            commands::rename_vault_cmd,
            commands::change_password_cmd,
            commands::verify_vault,
            commands::get_password_strength,
            commands::generate_password,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
