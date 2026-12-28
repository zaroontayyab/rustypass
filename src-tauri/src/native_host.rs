use std::fs;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

pub const HOST_NAME: &str = "com.rustypass.native";
pub const EXTENSION_ID: &str = "rustypass@rustypass.local";
pub const NATIVE_HOST_EXE: &str = "rustypass-native-host.exe";

const REGISTRY_KEY: &str = r"Software\Mozilla\NativeMessagingHosts\com.rustypass.native";

pub fn native_host_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("RustyPass")
        .join("NativeHost")
}

pub fn manifest_path() -> PathBuf {
    native_host_dir().join(format!("{HOST_NAME}.json"))
}

pub fn host_exe_path() -> PathBuf {
    native_host_dir().join(NATIVE_HOST_EXE)
}

fn registry_value() -> Option<String> {
    let subkey: Vec<u16> = REGISTRY_KEY.encode_utf16().chain(std::iter::once(0)).collect();
    let mut h_key: HKEY = 0;
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut h_key) };
    if status != ERROR_SUCCESS {
        return None;
    }

    let mut value_type: u32 = 0;
    let mut value_size: u32 = 0;
    let status = unsafe {
        RegQueryValueExW(
            h_key,
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut value_type,
            std::ptr::null_mut(),
            &mut value_size,
        )
    };

    let mut value = None;
    if status == ERROR_SUCCESS && value_type == REG_SZ && value_size > 0 {
        let mut buf = vec![0u16; (value_size / 2) as usize];
        let mut actual: u32 = 0;
        let status = unsafe {
            RegQueryValueExW(
                h_key,
                std::ptr::null(),
                std::ptr::null_mut(),
                &mut value_type,
                buf.as_mut_ptr() as *mut u8,
                &mut actual,
            )
        };
        if status == ERROR_SUCCESS && value_type == REG_SZ {
            buf.truncate((actual / 2) as usize);
            while buf.last() == Some(&0) {
                buf.pop();
            }
            value = String::from_utf16(&buf).ok();
        }
    }

    unsafe { RegCloseKey(h_key) };
    value
}

fn set_registry_value(value: String) -> Result<(), String> {
    let subkey: Vec<u16> = REGISTRY_KEY.encode_utf16().chain(std::iter::once(0)).collect();
    let mut h_key: HKEY = 0;
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null_mut(),
            &mut h_key,
            std::ptr::null_mut(),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("Failed to create registry key: status {status}"));
    }

    let value_name: Vec<u16> = vec![0];
    let value: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let status = unsafe {
        RegSetValueExW(
            h_key,
            value_name.as_ptr(),
            0,
            REG_SZ,
            value.as_ptr() as *const u8,
            (value.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(h_key) };
    if status != ERROR_SUCCESS {
        return Err(format!("Failed to set registry value: status {status}"));
    }
    Ok(())
}

fn delete_registry_key() {
    let subkey: Vec<u16> = REGISTRY_KEY.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        RegDeleteKeyW(HKEY_CURRENT_USER, subkey.as_ptr());
    }
}

/// Returns true only when the manifest is valid JSON, points at an existing
/// executable, and the registry points at that manifest.
pub fn is_registered() -> bool {
    let Ok(content) = fs::read_to_string(manifest_path()) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else {
        return false;
    };
    let Some(path) = value.get("path").and_then(|p| p.as_str()) else {
        return false;
    };
    if !Path::new(path).is_file() {
        return false;
    }
    let expected = manifest_path().display().to_string();
    registry_value().as_deref() == Some(expected.as_str())
}

pub fn register_native_host(host_exe: Option<&Path>) -> Result<(), String> {
    let dir = native_host_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create native host dir: {e}"))?;

    if let Some(src) = host_exe.filter(|p| p.is_file()) {
        let dst = host_exe_path();
        if src != dst {
            fs::copy(src, &dst).map_err(|e| format!("Failed to copy native host: {e}"))?;
        }
    }

    if !host_exe_path().is_file() {
        return Err(format!(
            "Native host executable not found: {}",
            host_exe_path().display()
        ));
    }

    // Serialize through serde_json so the manifest is always valid JSON
    // (paths contain backslashes that must be escaped).
    let manifest = serde_json::json!({
        "name": HOST_NAME,
        "description": "RustyPass native host",
        "path": host_exe_path().display().to_string(),
        "type": "stdio",
        "allowed_extensions": [EXTENSION_ID],
    });
    let body = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed to serialize manifest: {e}"))?;
    fs::write(manifest_path(), body).map_err(|e| format!("Failed to write manifest: {e}"))?;
    set_registry_value(manifest_path().display().to_string())?;

    Ok(())
}

pub fn unregister_native_host() {
    let _ = fs::remove_file(manifest_path());
    delete_registry_key();
    let _ = fs::remove_dir_all(native_host_dir());
}

pub fn ensure_registered(host_exe: Option<&Path>) {
    if is_registered() {
        return;
    }

    let source: Option<PathBuf> = match host_exe {
        Some(p) if p.is_file() => Some(p.to_path_buf()),
        _ => {
            let local = host_exe_path();
            if local.is_file() {
                Some(local)
            } else {
                return;
            }
        }
    };

    if register_native_host(source.as_deref()).is_err() {
        let _ = fs::remove_file(manifest_path());
    }
}