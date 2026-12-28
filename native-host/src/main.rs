use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::os::windows::io::AsRawHandle;

#[derive(Deserialize)]
struct NativeReq { version: u32, id: String, #[serde(rename="type")] msg_type: String, payload: serde_json::Value }

#[derive(Serialize)]
struct NativeResp { id: String, success: bool, #[serde(skip_serializing_if="Option::is_none")] data: Option<serde_json::Value>, #[serde(skip_serializing_if="Option::is_none")] error: Option<String> }

fn read_message() -> Option<Vec<u8>> {
    let mut len_buf = [0u8;4];
    if std::io::stdin().read_exact(&mut len_buf).is_err() { return None; }
    let len = u32::from_le_bytes(len_buf) as usize;
    if len == 0 || len > 1<<20 { return None; }
    let mut buf = vec![0u8; len];
    if std::io::stdin().read_exact(&mut buf).is_err() { return None; }
    Some(buf)
}

fn write_message(msg: &[u8]) {
    let len = (msg.len() as u32).to_le_bytes();
    let _ = std::io::stdout().write_all(&len);
    let _ = std::io::stdout().write_all(msg);
    let _ = std::io::stdout().flush();
}

fn main() {
    // Forward to desktop named pipe
    loop {
        let Some(raw) = read_message() else { break; };
        let req: Result<NativeReq, _> = serde_json::from_slice(&raw);
        let id = match &req { Ok(r) => r.id.clone(), Err(_) => String::new() };
        // Open named pipe
        use windows_sys::Win32::Storage::FileSystem::*;
        use windows_sys::Win32::Foundation::*;
        let pipe_name = "\\\\.\\pipe\\rustypass_ipc";
        let mut name: Vec<u16> = pipe_name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut h = INVALID_HANDLE_VALUE;
        for _ in 0..20 {
            h = unsafe { CreateFileW(name.as_mut_ptr(), GENERIC_READ|GENERIC_WRITE, 0, std::ptr::null(), OPEN_EXISTING, 0, 0) };
            if h != INVALID_HANDLE_VALUE { break; }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if h == INVALID_HANDLE_VALUE {
            let resp = NativeResp { id, success: false, data: None, error: Some("desktop unavailable".into()) };
            write_message(&serde_json::to_vec(&resp).unwrap());
            continue;
        }
        // write request
        let l=(raw.len() as u32).to_le_bytes();
        unsafe { WriteFile(h, l.as_ptr(), 4, std::ptr::null_mut(), std::ptr::null_mut()) };
        let _ = unsafe { WriteFile(h, raw.as_ptr(), raw.len() as u32, std::ptr::null_mut(), std::ptr::null_mut()) };
        // read response (length-prefixed)
        let mut len_buf = [0u8;4];
        let mut read = 0u32;
        unsafe { ReadFile(h, len_buf.as_mut_ptr(), 4, &mut read, std::ptr::null_mut()) };
        let rlen = u32::from_le_bytes(len_buf) as usize;
        let mut rbuf = vec![0u8; rlen];
        unsafe { ReadFile(h, rbuf.as_mut_ptr(), rlen as u32, &mut read, std::ptr::null_mut()) };
        unsafe { CloseHandle(h) };
        write_message(&rbuf);
    }
}

