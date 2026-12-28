//! Работа со слоем рабочего стола Windows: встраивание окна, иконки проводника, размеры экрана.
#![allow(unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, FindWindowExW, FindWindowW, GetClassNameW, GetParent,
    CallWindowProcW, GetSystemMetrics, GetWindowLongPtrW, IsWindowVisible, SetWindowLongPtrW, GWLP_HWNDPARENT, GWLP_WNDPROC, HWND_BOTTOM, WINDOWPOS, WM_WINDOWPOSCHANGING, WNDPROC,
    SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE, HWND_TOP, SM_CXSCREEN, SM_CYSCREEN,
    SPI_GETWORKAREA, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW, SW_HIDE, SW_SHOW, WS_CAPTION, WS_CHILD,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_THICKFRAME, WS_VISIBLE,
};
use windows::core::{BOOL, PCWSTR, w};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AttachResult {
    pub attached: bool,
    pub host: String,
    pub detail: String,
}

pub fn primary_size() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn find_in_subtree(root: HWND, class: &str) -> Option<HWND> {
    let mut ctx: (String, Option<HWND>) = (class.to_string(), None);
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = unsafe { &mut *(lparam.0 as *mut (String, Option<HWND>)) };
        if ctx.1.is_none() && class_name(hwnd) == ctx.0 {
            ctx.1 = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }
    let _ = unsafe {
        EnumChildWindows(
            Some(root),
            Some(cb),
            LPARAM(&mut ctx as *mut _ as isize),
        )
    };
    ctx.1
}

/// Ищем SHELLDLL_DefView: сначала внутри Progman, затем у top-level WorkerW.
fn find_defview() -> Option<HWND> {
    unsafe {
        if let Ok(progman) = FindWindowW(w!("Progman"), PCWSTR::null()) {
            if !progman.0.is_null() {
                if let Some(dv) = find_in_subtree(progman, "SHELLDLL_DefView") {
                    return Some(dv);
                }
            }
        }
        let mut ctx: Option<HWND> = None;
        unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let slot = unsafe { &mut *(lparam.0 as *mut Option<HWND>) };
            if slot.is_none() && class_name(hwnd) == "WorkerW" {
                if let Some(dv) = find_in_subtree(hwnd, "SHELLDLL_DefView") {
                    *slot = Some(dv);
                    return BOOL(0);
                }
            }
            BOOL(1)
        }
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut _ as isize));
        ctx
    }
}

/// Список иконок рабочего стола (SysListView32 внутри SHELLDLL_DefView).
fn desktop_icons_listview() -> Option<HWND> {
    let defview = find_defview()?;
    unsafe {
        if let Ok(lv) = FindWindowExW(Some(defview), None, w!("SysListView32"), PCWSTR::null()) {
            if !lv.0.is_null() {
                return Some(lv);
            }
        }
        find_in_subtree(defview, "SysListView32")
    }
}

/// Показать/скрыть родные иконки рабочего стола. true, если состояние применилось.
pub fn set_icons_visible(visible: bool) -> bool {
    match desktop_icons_listview() {
        Some(lv) => unsafe {
            let _ = ShowWindow(lv, if visible { SW_SHOW } else { SW_HIDE });
            IsWindowVisible(lv).as_bool() == visible
        },
        None => false,
    }
}

/// Встроить окно в слой рабочего стола основного монитора.
pub fn attach_to_desktop(hwnd: HWND) -> AttachResult {
    let (w, h) = primary_size();
    unsafe {
        // Убираем из панели задач и Alt+Tab.
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let new_ex = (ex | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex as isize);

        if let Some(defview) = find_defview() {
            let host = GetParent(defview)
                .ok()
                .filter(|p| !p.0.is_null())
                .unwrap_or(defview);
            // Окно верхнеуровневое, но принадлежит хозяину рабочего стола (owner = Progman):
            // держится над обоями и под обычными окнами, при этом нормально активируется —
            // клики и ввод работают с первого раза. В отличие от WS_CHILD не «съедает» первый клик.
            HOST_HWND.store(host.0 as isize, Ordering::Relaxed);
            let prev = SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, host.0 as isize);
            let old_proc = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, dc_wndproc as usize as isize);
            OLD_WNDPROC.store(old_proc, Ordering::Relaxed);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = ShowWindow(hwnd, SW_SHOW);
            AttachResult {
                attached: true,
                host: format!("{} ({:?})", class_name(host), host.0),
                detail: format!("owned by desktop host, {}x{}, prev_owner=0x{:x}", w, h, prev as usize),
            }        } else {
            // Fallback: нестандартная оболочка — обычное нижнее окно поверх рабочего стола.
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOP),
                0,
                0,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = ShowWindow(hwnd, SW_SHOW);
            AttachResult {
                attached: false,
                host: "none".into(),
                detail: format!("SHELLDLL_DefView not found; fallback top-level window {}x{}", w, h),
            }
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WorkArea {
    /// Высота панели задач в пикселях экрана (нижний отступ рабочей области).
    pub bottom: i32,
}

/// Рабочая область основного монитора без панели задач.
pub fn work_area() -> WorkArea {
    unsafe {
        let mut r = RECT::default();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut r as *mut _ as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let (_, sh) = primary_size();
        if ok.is_ok() {
            WorkArea { bottom: (sh - r.bottom).max(0) }
        } else {
            WorkArea { bottom: 0 }
        }
    }
}
static HOST_HWND: AtomicIsize = AtomicIsize::new(0);
static OLD_WNDPROC: AtomicIsize = AtomicIsize::new(0);

/// Сабкласс окна: не даём активации поднять стол выше обычных окон.
/// При любой попытке изменить z-порядок окно остаётся сразу над хозяином рабочего стола.
unsafe extern "system" fn dc_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_WINDOWPOSCHANGING {
        let pos = lparam.0 as *mut WINDOWPOS;
        if !pos.is_null() {
            (*pos).hwndInsertAfter = HWND_BOTTOM;
        }
    }
    let old = OLD_WNDPROC.load(Ordering::Relaxed);
    let f: WNDPROC = core::mem::transmute(old);
    CallWindowProcW(f, hwnd, msg, wparam, lparam)
}