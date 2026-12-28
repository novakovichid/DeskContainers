//! Объекты рабочего стола: Known Folder + метаданные файлов.

use serde::Serialize;
use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_Desktop, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    Shortcut,
    File,
    Folder,
}

#[derive(Debug, Clone)]
pub struct ItemMeta {
    pub name: String,
    pub path: String,
    pub kind: ItemKind,
    pub ext: String,
    pub modified_ms: u64,
}

pub fn ext_for(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn kind_for(name: &str, is_dir: bool) -> ItemKind {
    if is_dir {
        return ItemKind::Folder;
    }
    let ext = ext_for(name);
    if ext == "lnk" || ext == "url" {
        ItemKind::Shortcut
    } else {
        ItemKind::File
    }
}

/// Пользовательский «Рабочий стол» (может быть перенаправлен в OneDrive).
pub fn desktop_dir() -> Option<PathBuf> {
    unsafe {
        if let Ok(p) = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None) {
            if !p.is_null() {
                let s = p.to_string().ok();
                CoTaskMemFree(Some(p.0 as *const c_void));
                if let Some(s) = s {
                    if !s.is_empty() {
                        return Some(PathBuf::from(s));
                    }
                }
            }
        }
    }
    std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Desktop"))
}

pub fn scan_desktop() -> Vec<ItemMeta> {
    match desktop_dir() {
        Some(dir) => scan_dir(&dir),
        None => Vec::new(),
    }
}

/// Чтение папки (не рекурсивно) в список объектов с метаданными.
pub fn scan_dir(dir: &std::path::Path) -> Vec<ItemMeta> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let lower = name.to_ascii_lowercase();
        if lower == "desktop.ini" || name.starts_with('.') {
            continue;
        }
        let Ok(md) = entry.metadata() else { continue };
        let is_dir = md.is_dir();
        let modified_ms = md
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let ext = if is_dir { String::new() } else { ext_for(&name) };
        items.push(ItemMeta {
            kind: kind_for(&name, is_dir),
            name,
            path: entry.path().to_string_lossy().to_string(),
            ext,
            modified_ms,
        });
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_for("Chrome.lnk", false), ItemKind::Shortcut);
        assert_eq!(kind_for("сайт.URL", false), ItemKind::Shortcut);
        assert_eq!(kind_for("отчёт 2026.12.pdf", false), ItemKind::File);
        assert_eq!(kind_for("Документы", true), ItemKind::Folder);
        assert_eq!(ext_for("отчёт 2026.12.PDF"), "pdf");
        assert_eq!(ext_for("без расширения"), "");
    }
}
