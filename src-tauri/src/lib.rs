mod autolock;
mod commands;
mod crypto;
mod error;
mod models;
mod native_host;
mod vault;

use std::sync::{Arc, Mutex};

use commands::{AppState, VaultState};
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
                1,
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
        let mut read = 0u32;
        unsafe { ReadFile(h, len_buf.as_mut_ptr(), 4, &mut read, std::ptr::null_mut()) };
        if read == 4 {
            let len = u32::from_le_bytes(len_buf) as usize;
            if len > 0 && len < (1<<20) {
                let mut buf = vec![0u8; len];
                unsafe { ReadFile(h, buf.as_mut_ptr(), len as u32, &mut read, std::ptr::null_mut()) };
                let resp = handle_request(&state, &buf);
                let out = serde_json::to_vec(&resp).unwrap_or_default();
                let l = (out.len() as u32).to_le_bytes();
                unsafe { WriteFile(h, l.as_ptr(), 4, std::ptr::null_mut(), std::ptr::null_mut()) };
                unsafe { WriteFile(h, out.as_ptr(), out.len() as u32, std::ptr::null_mut(), std::ptr::null_mut()) };
            }
        }
        unsafe { DisconnectNamedPipe(h); CloseHandle(h) };
    }
}

fn handle_request(state: &Arc<Mutex<AppState>>, raw: &[u8]) -> serde_json::Value {
    let req: serde_json::Value = serde_json::from_slice(raw).unwrap_or(serde_json::json!({}));
    let id = req.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mtype = req.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let st = state.lock().unwrap();
    let resp = match mtype {
        "PING" => serde_json::json!({"id": id, "success": true, "data": {"pong": true}}),
        "GET_STATUS" => serde_json::json!({"id": id, "success": true, "data": {"unlocked": st.is_unlocked, "entry_count": st.data.as_ref().map(|d| d.entries.len()).unwrap_or(0)}}),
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
                        items.push(serde_json::json!({"id": e.id, "title": e.title, "username": e.username, "password": e.password, "url": e.url, "notes": e.notes}));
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
                    Some(e) => serde_json::json!({"id": id, "success": true, "data": {"id": e.id, "title": e.title, "username": e.username, "password": e.password, "url": e.url}}),
                    None => serde_json::json!({"id": id, "success": false, "error": "not found"}),
                }
            }
        }
        _ => serde_json::json!({"id": id, "success": false, "error": "unknown type"}),
    };
    resp
}


