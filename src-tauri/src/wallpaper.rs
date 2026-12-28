//! Фон рабочего стола: путь к обоям → data URL, цвет фона из реестра.

use base64::Engine;
use serde::Serialize;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW,
    RegQueryValueExW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::w;

const DEFAULT_COLOR: &str = "#0b1220";

#[derive(Serialize, Debug, Clone)]
pub struct WallpaperInfo {
    #[serde(rename = "dataUrl")]
    pub data_url: Option<String>,
    pub color: String,
}

fn parse_rgb(value: &str) -> Option<String> {
    let parts: Vec<u8> = value
        .split_whitespace()
        .filter_map(|p| p.parse::<u8>().ok())
        .collect();
    if parts.len() == 3 {
        Some(format!("#{:02x}{:02x}{:02x}", parts[0], parts[1], parts[2]))
    } else {
        None
    }
}

fn registry_background() -> Option<String> {
    unsafe {
        let mut hkey = HKEY::default();
        let rc = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Control Panel\\Colors"),
            Some(0),
            KEY_READ,
            &mut hkey,
        );
        if rc.0 != 0 {
            return None;
        }
        let mut ty = REG_VALUE_TYPE::default();
        let mut buf = [0u16; 64];
        let mut size = (buf.len() * 2) as u32;
        let rc2 = RegQueryValueExW(
            hkey,
            w!("Background"),
            None,
            Some(&mut ty),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if rc2.0 != 0 || ty != REG_SZ {
            return None;
        }
        let len = (size as usize / 2).min(buf.len());
        let s = String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').to_string();
        parse_rgb(&s)
    }
}

fn wallpaper_path() -> Option<String> {
    unsafe {
        let mut buf = [0u16; 512];
        let res = SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        if res.is_err() {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

fn mime_for(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "bmp" => Some("image/bmp"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

#[tauri::command]
pub fn wallpaper_info() -> WallpaperInfo {
    let color = registry_background().unwrap_or_else(|| DEFAULT_COLOR.to_string());
    let data_url = wallpaper_path().and_then(|p| {
        let mime = mime_for(&p)?;
        let bytes = std::fs::read(&p).ok()?;
        if bytes.is_empty() {
            return None;
        }
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Some(format!("data:{mime};base64,{b64}"))
    });
    WallpaperInfo { data_url, color }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_parses() {
        assert_eq!(parse_rgb("11 18 32").as_deref(), Some("#0b1220"));
        assert_eq!(parse_rgb("11 18"), None);
        assert_eq!(parse_rgb("bad"), None);
    }

    #[test]
    fn mime_by_ext() {
        assert_eq!(mime_for("C:\\Pic.JPG"), Some("image/jpeg"));
        assert_eq!(mime_for("C:\\pic.webp"), Some("image/webp"));
        assert_eq!(mime_for("C:\\noext"), None);
    }
}
