//! Секреты: ключ API агента, зашифрованный DPAPI (расшифровать может только этот пользователь Windows).

use base64::Engine;
use std::fs;
use std::path::PathBuf;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CryptProtectData, CryptUnprotectData,
};
use windows::core::w;

const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

fn key_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let mut p = PathBuf::from(base);
    p.push("DeskContainers");
    p.push("agent.key");
    Some(p)
}

fn protect(plain: &str) -> Option<Vec<u8>> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: plain.len() as u32,
            pbData: plain.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptProtectData(
            &input,
            w!("DeskContainers agent key"),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .ok()?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        if !out.pbData.is_null() {
            let _ = LocalFree(Some(HLOCAL(out.pbData as *mut core::ffi::c_void)));
        }
        Some(bytes)
    }
}

fn unprotect(data: &[u8]) -> Option<String> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        if !out.pbData.is_null() {
            let _ = LocalFree(Some(HLOCAL(out.pbData as *mut core::ffi::c_void)));
        }
        String::from_utf8(bytes).ok()
    }
}

pub fn set_key(key: &str) -> Result<(), String> {
    let Some(p) = key_path() else {
        return Err("LOCALAPPDATA не найден".into());
    };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let enc = protect(key).ok_or_else(|| "DPAPI: не удалось зашифровать ключ".to_string())?;
    let text = base64::engine::general_purpose::STANDARD.encode(enc);
    fs::write(&p, text).map_err(|e| e.to_string())
}

pub fn get_key() -> Option<String> {
    let p = key_path()?;
    let text = fs::read_to_string(&p).ok()?;
    let data = base64::engine::general_purpose::STANDARD.decode(text.trim()).ok()?;
    unprotect(&data)
}

pub fn clear_key() {
    if let Some(p) = key_path() {
        let _ = fs::remove_file(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrip() {
        let enc = protect("sk-test-123").expect("protect");
        assert_ne!(enc, b"sk-test-123");
        assert_eq!(unprotect(&enc).as_deref(), Some("sk-test-123"));
    }
}
