mod autolock;
mod commands;
mod crypto;
mod error;
mod export;
mod export_commands;
mod import;
mod models;
mod native_host;
mod vault;

use std::sync::{Arc, Mutex};

use commands::{AppState, VaultState};
use crate::vault::{delete_vault, unlock_vault, vault_path};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--register-native-host") {
        native_host::ensure_registered(None);
        return;
    }
    if args.iter().any(|a| a == "--unregister-native-host") {
        native_host::unregister_native_host();
        return;
    }

    let state: VaultState = Arc::new(Mutex::new(AppState::default()));

    tauri::Builder::default()
        .manage(state)
        .setup(|app| {
            // Share the same vault state as the Tauri commands so native
            // messaging sees the currently unlocked vault.
            let shared: VaultState = (*app.state::<VaultState>()).clone();
            let st = shared.clone();
            std::thread::spawn(move || ipc_server(st));

            let resource_path = app
                .path()
                .resolve("rustypass-native-host.exe", tauri::path::BaseDirectory::Resource)
                .ok();
            native_host::ensure_registered(resource_path.as_deref());
            Ok(())
        })
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::list_vaults,
            commands::create_vault_cmd,
            commands::unlock_vault_cmd,
            commands::lock_vault,
            commands::is_vault_unlocked,
            commands::get_vault_info,
            commands::get_settings,
            commands::update_settings,
            commands::export_vault,
            commands::import_vault,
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
            export_commands::export_vault_json,
            export_commands::export_vault_csv,
            export_commands::export_vault_encrypted,
            export_commands::export_vault_zip,
            export_commands::export_vault_encrypted_zip,
            export_commands::decrypt_export,
            export_commands::save_export_file,
            commands::preview_import,
            commands::import_into_vault,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn read_exact(h: isize, buf: &mut [u8]) -> bool {
    use windows_sys::Win32::Storage::FileSystem::*;
    let mut total = 0u32;
    while total < buf.len() as u32 {
        let mut read = 0u32;
        let ok = unsafe { ReadFile(h, buf.as_mut_ptr().add(total as usize), (buf.len() - total as usize) as u32, &mut read, std::ptr::null_mut()) };
        if ok == 0 { return false; }
        if read == 0 { return false; }
        total += read;
    }
    true
}

fn write_all(h: isize, buf: &[u8]) -> bool {
    use windows_sys::Win32::Storage::FileSystem::*;
    let mut total = 0u32;
    while total < buf.len() as u32 {
        let mut written = 0u32;
        let ok = unsafe { WriteFile(h, buf.as_ptr().add(total as usize), (buf.len() - total as usize) as u32, &mut written, std::ptr::null_mut()) };
        if ok == 0 { return false; }
        if written == 0 { return false; }
        total += written;
    }
    true
}

fn ipc_server(state: Arc<Mutex<AppState>>) {
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Storage::FileSystem::*;
    use windows_sys::Win32::System::Pipes::*;
    loop {
        let mut name: Vec<u16> = "\\\\.\\pipe\\rustypass_ipc".encode_utf16().chain(std::iter::once(0)).collect();
        let h = unsafe {
            CreateNamedPipeW(
                name.as_mut_ptr(),
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                2,
                65536,
                65536,
                0,
                std::ptr::null(),
            )
        };
        if h == INVALID_HANDLE_VALUE { std::thread::sleep(std::time::Duration::from_secs(1)); continue; }
        let connected = unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) };
        if connected == 0 {
            let err = unsafe { GetLastError() };
            if err != ERROR_PIPE_CONNECTED { unsafe { CloseHandle(h) }; continue; }
        }
        // handle one client
        let mut len_buf = [0u8;4];
        if !read_exact(h, &mut len_buf) { unsafe { DisconnectNamedPipe(h); CloseHandle(h) }; continue; }
        let len = u32::from_le_bytes(len_buf) as usize;
        if len == 0 || len > (1<<20) { unsafe { DisconnectNamedPipe(h); CloseHandle(h) }; continue; }
        let mut buf = vec![0u8; len];
        if !read_exact(h, &mut buf) { unsafe { DisconnectNamedPipe(h); CloseHandle(h) }; continue; }
        let resp = handle_request(&state, &buf);
        let out = serde_json::to_vec(&resp).unwrap_or_default();
        let l = (out.len() as u32).to_le_bytes();
        if !write_all(h, &l) || !write_all(h, &out) { unsafe { DisconnectNamedPipe(h); CloseHandle(h) }; continue; }
        unsafe { FlushFileBuffers(h) };
        std::thread::sleep(std::time::Duration::from_millis(5));
        unsafe { DisconnectNamedPipe(h); CloseHandle(h) };
    }
}

fn handle_request(state: &Arc<Mutex<AppState>>, raw: &[u8]) -> serde_json::Value {
    let req: serde_json::Value = serde_json::from_slice(raw).unwrap_or(serde_json::json!({}));
    let id = req.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mtype = req.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let mut st = state.lock().unwrap();
    let resp = match mtype {
        "PING" => serde_json::json!({"id": id, "success": true, "data": {"pong": true}}),
        "GET_STATUS" => serde_json::json!({"id": id, "success": true, "data": {"unlocked": st.is_unlocked, "entry_count": st.data.as_ref().map(|d| d.entries.len()).unwrap_or(0)}}),
        "UNLOCK_VAULT" => {
            let payload = req.get("payload").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let pass = payload.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let path = vault_path(&name);
            match unlock_vault(&path, &pass) {
                Ok((meta, data, dek)) => {
                    st.vault_path = Some(path);
                    st.meta = Some(meta);
                    st.data = Some(data);
                    st.is_unlocked = true;
                    st.dek = Some(dek);
                    serde_json::json!({"id": id, "success": true})
                }
                Err(e) => serde_json::json!({"id": id, "success": false, "error": e.to_string()}),
            }
        }
        "LOCK_VAULT" => { st.is_unlocked = false; st.data = None; st.dek = None; st.meta = None; st.vault_path = None; serde_json::json!({"id": id, "success": true}) }
        "GET_SETTINGS" => serde_json::json!({"id": id, "success": true, "data": {"settings": st.meta.as_ref().map(|m| m.settings.clone())}}),
        "UPDATE_SETTINGS" => {
            if let Some(meta) = st.meta.as_mut() {
                let payload = req.get("payload").and_then(|v| v.as_object()).cloned().unwrap_or_default();
                if let Some(s) = payload.get("settings") {
                    if let Ok(settings) = serde_json::from_value::<crate::models::VaultSettings>(s.clone()) {
                        meta.settings = settings;
                    }
                }
            }
            serde_json::json!({"id": id, "success": true})
        }
        "LIST_FOLDERS" => serde_json::json!({"id": id, "success": true, "data": {"folders": st.data.as_ref().map(|d| d.folders.clone()).unwrap_or_default()}}),
        "LIST_TAGS" => serde_json::json!({"id": id, "success": true, "data": {"tags": st.data.as_ref().map(|d| d.tags.clone()).unwrap_or_default()}}),
        "DELETE_VAULT" => {
            let payload = req.get("payload").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let current = st.vault_path.as_ref().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or("").to_string();
            match delete_vault(&name) {
                Ok(()) => {
                    if current == name { st.is_unlocked = false; st.data = None; st.dek = None; st.meta = None; st.vault_path = None; }
                    serde_json::json!({"id": id, "success": true})
                }
                Err(e) => serde_json::json!({"id": id, "success": false, "error": e.to_string()}),
            }
        }
        "LIST_ENTRIES" => {
            let mut items = vec![];
            if st.is_unlocked {
                if let Some(data) = &st.data {
                    for e in &data.entries {
                        items.push(serde_json::json!({"id": e.id, "title": e.title, "username": e.username, "url": e.url}));
                    }
                }
            }
            serde_json::json!({"id": id, "success": true, "data": {"items": items}})
        },
        "SEARCH_CREDENTIALS" => {
            let q = req.get("payload").and_then(|p| p.get("query")).and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
            let origin = req.get("payload").and_then(|p| p.get("origin")).and_then(|v| v.as_str()).unwrap_or("");
            let mut items = vec![];
            if st.is_unlocked {
                if let Some(data) = &st.data {
                    for e in &data.entries {
                        if e.entry_type == crate::models::EntryType::Login {
                            let title = e.title.to_lowercase();
                            let url = e.url.clone().unwrap_or_default().to_lowercase();
                            if q.is_empty() || title.contains(&q) || url.contains(&q) || url.contains(&origin.to_lowercase()) {
                        items.push(serde_json::json!({"id": e.id, "title": e.title, "username": e.username, "password": e.password.as_ref().map(|s| s.0.clone()), "url": e.url, "notes": e.notes}));
                            }
                        }
                    }
                }
            }
            serde_json::json!({"id": id, "success": true, "data": {"items": items}})
        }
        "GET_CREDENTIAL" => {
            let eid = req.get("payload").and_then(|p| p.get("id")).and_then(|v| v.as_str()).unwrap_or("");
            if !st.is_unlocked { serde_json::json!({"id": id, "success": false, "error": "vault locked"}) }
            else {
                let found = st.data.as_ref().and_then(|d| d.entries.iter().find(|e| e.id == eid));
                match found {
                    Some(e) => serde_json::json!({"id": id, "success": true, "data": {"id": e.id, "title": e.title, "username": e.username, "password": e.password.as_ref().map(|s| s.0.clone()), "url": e.url}}),
                    None => serde_json::json!({"id": id, "success": false, "error": "not found"}),
                }
            }
        }
        "UPDATE_PASSWORD" => {
            let payload = req.get("payload").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let eid = payload.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let new_pw = payload.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if !st.is_unlocked { serde_json::json!({"id": id, "success": false, "error": "vault locked"}) }
            else {
                if let Some(data) = st.data.as_mut() {
                    if let Some(entry) = data.get_entry_mut(&eid) {
                        entry.password = Some(crate::models::SecretString(new_pw));
                        entry.updated_at = chrono::Utc::now();
                        if let Some(m) = st.meta.as_mut() { m.updated_at = chrono::Utc::now(); }
                        let path_clone = st.vault_path.clone();
                        // save
                        if let Some(path) = path_clone {
                            if let Some(data) = st.data.as_ref() {
                                if let Some(dek) = st.dek.as_ref() {
                                    let settings = st.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
                                    let _ = crate::vault::save_vault(&path, data, dek, &settings);
                                }
                            }
                        }
                        serde_json::json!({"id": id, "success": true})
                    } else {
                        serde_json::json!({"id": id, "success": false, "error": "not found"})
                    }
                } else {
                    serde_json::json!({"id": id, "success": false, "error": "no data"})
                }
            }
        }
        "UPDATE_ENTRY" => {
            let payload = req.get("payload").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let eid = payload.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if !st.is_unlocked { serde_json::json!({"id": id, "success": false, "error": "vault locked"}) }
            else {
                if let Some(data) = st.data.as_mut() {
                    if let Some(entry) = data.get_entry_mut(&eid) {
                        if let Some(v) = payload.get("title").and_then(|x| x.as_str()) { entry.title = v.to_string(); }
                        if let Some(v) = payload.get("username").and_then(|x| x.as_str()) { entry.username = Some(v.to_string()); }
                        if let Some(v) = payload.get("password").and_then(|x| x.as_str()) { entry.password = Some(crate::models::SecretString(v.to_string())); }
                        if let Some(v) = payload.get("url").and_then(|x| x.as_str()) { entry.url = Some(v.to_string()); }
                        if let Some(v) = payload.get("email").and_then(|x| x.as_str()) { entry.email = Some(v.to_string()); }
                        if let Some(v) = payload.get("notes").and_then(|x| x.as_str()) { entry.notes = Some(v.to_string()); }
                        entry.updated_at = chrono::Utc::now();
                        if let Some(m) = st.meta.as_mut() { m.updated_at = chrono::Utc::now(); }
                        let path_clone = st.vault_path.clone();
                        if let Some(path) = path_clone {
                            if let Some(data) = st.data.as_ref() {
                                if let Some(dek) = st.dek.as_ref() {
                                    let settings = st.meta.as_ref().map(|m| m.settings.clone()).unwrap_or_default();
                                    let _ = crate::vault::save_vault(&path, data, dek, &settings);
                                }
                            }
                        }
                        serde_json::json!({"id": id, "success": true})
                    } else {
                        serde_json::json!({"id": id, "success": false, "error": "not found"})
                    }
                } else {
                    serde_json::json!({"id": id, "success": false, "error": "no data"})
                }
            }
        }
        "EXPORT_VAULT" => {
            if !st.is_unlocked { serde_json::json!({"id": id, "success": false, "error": "vault locked"}) }
            else {
                let path = st.vault_path.clone();
                match path {
                    Some(p) => match std::fs::read(&p) {
                        Ok(bytes) => {
                            use base64::{Engine as _, engine::general_purpose};
                            let b64 = general_purpose::STANDARD.encode(&bytes);
                            serde_json::json!({"id": id, "success": true, "data": {"data": b64, "name": st.meta.as_ref().map(|m| m.name.clone()).unwrap_or_default()}})
                        }
                        Err(e) => serde_json::json!({"id": id, "success": false, "error": e.to_string()}),
                    },
                    None => serde_json::json!({"id": id, "success": false, "error": "no vault"}),
                }
            }
        }
        "IMPORT_VAULT" => {
            let payload = req.get("payload").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let data = payload.get("data").and_then(|v| v.as_str()).unwrap_or("").to_string();
            if name.is_empty() { serde_json::json!({"id": id, "success": false, "error": "name required"}) }
            else {
                use base64::{Engine as _, engine::general_purpose};
                match general_purpose::STANDARD.decode(&data) {
                    Ok(bytes) => {
                        let path = crate::vault::vault_path(&name);
                        if path.exists() { serde_json::json!({"id": id, "success": false, "error": "vault already exists"}) }
                        else {
                            match std::fs::write(&path, &bytes) {
                                Ok(()) => serde_json::json!({"id": id, "success": true, "data": {"name": name}}),
                                Err(e) => serde_json::json!({"id": id, "success": false, "error": e.to_string()}),
                            }
                        }
                    }
                    Err(e) => serde_json::json!({"id": id, "success": false, "error": e.to_string()}),
                }
            }
        }
        _ => serde_json::json!({"id": id, "success": false, "error": "unknown type"}),
    };
    resp
}


