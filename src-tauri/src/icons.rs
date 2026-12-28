//! Извлечение иконок Shell в PNG data URL с кэшем по (путь, время изменения).
#![allow(unsafe_op_in_unsafe_fn)]

use base64::Engine;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{LazyLock, Mutex};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, HGDIOBJ, ReleaseDC,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::PCWSTR;

static CACHE: LazyLock<Mutex<HashMap<(String, u64), Option<String>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn icon_data_url(path: &str, stamp: u64) -> Option<String> {
    let key = (path.to_string(), stamp);
    if let Some(hit) = CACHE.lock().unwrap().get(&key) {
        return hit.clone();
    }
    let value = extract_icon(path);
    CACHE.lock().unwrap().insert(key, value.clone());
    value
}

fn extract_icon(path: &str) -> Option<String> {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut shfi = SHFILEINFOW::default();
    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut shfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if res == 0 || shfi.hIcon.is_invalid() {
        return None;
    }
    let out = unsafe { hicon_to_png_data_url(shfi.hIcon) };
    unsafe {
        let _ = DestroyIcon(shfi.hIcon);
    }
    out
}

fn delete_icon_bitmaps(ii: &ICONINFO) {
    unsafe {
        if !ii.hbmColor.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(ii.hbmColor.0));
        }
        if !ii.hbmMask.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(ii.hbmMask.0));
        }
    }
}

unsafe fn hicon_to_png_data_url(hicon: HICON) -> Option<String> {
    let mut ii = ICONINFO::default();
    GetIconInfo(hicon, &mut ii).ok()?;
    let hbm = ii.hbmColor;
    if hbm.is_invalid() {
        delete_icon_bitmaps(&ii);
        return None;
    }

    let mut bm = BITMAP::default();
    let got = GetObjectW(
        HGDIOBJ(hbm.0),
        std::mem::size_of::<BITMAP>() as i32,
        Some(&mut bm as *mut _ as *mut c_void),
    );
    if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        delete_icon_bitmaps(&ii);
        return None;
    }
    let (w, h) = (bm.bmWidth, bm.bmHeight);

    let mut bmi = BITMAPINFO::default();
    bmi.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };

    let mut pixels = vec![0u8; (w as usize) * (h as usize) * 4];
    let hdc = GetDC(None);
    let lines = GetDIBits(
        hdc,
        hbm,
        0,
        h as u32,
        Some(pixels.as_mut_ptr() as *mut c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );
    ReleaseDC(None, hdc);
    delete_icon_bitmaps(&ii);

    if lines == 0 {
        return None;
    }
    if pixels.chunks_exact(4).all(|p| p[3] == 0) {
        for p in pixels.chunks_exact_mut(4) {
            p[3] = 255;
        }
    }
    bgra_to_rgba(&mut pixels);

    let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut buf, image::ImageFormat::Png)
        .ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
    Some(format!("data:image/png;base64,{b64}"))
}

/// BGRA (как отдаёт GDI) → RGBA.
pub fn bgra_to_rgba(buf: &mut [u8]) {
    for px in buf.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bgra_swaps_red_and_blue() {
        let mut p = [10u8, 20, 30, 255];
        bgra_to_rgba(&mut p);
        assert_eq!(p, [30, 20, 10, 255]);
    }
}
