mod classifier;
mod config;
mod desktop;
mod desktop_items;
mod icons;
mod snapshot;
mod state;
mod wallpaper;
mod watcher;

use tauri::{Manager, RunEvent};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

fn restore_icons() {
    if state::icons_hidden() {
        desktop::set_icons_visible(true);
        state::set_icons_hidden(false);
    }
}

#[tauri::command]
fn icons_visible(visible: bool) -> bool {
    let ok = desktop::set_icons_visible(visible);
    state::set_icons_hidden(!visible);
    ok
}

#[tauri::command]
fn exit_app(app: tauri::AppHandle) {
    restore_icons();
    app.exit(0);
}

#[tauri::command]
fn get_snapshot() -> snapshot::Snapshot {
    snapshot::build()
}

#[tauri::command]
fn open_item(path: String) -> Result<(), String> {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let res = unsafe {
        windows::Win32::UI::Shell::ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW возвращает значение > 32 при успехе.
    if res.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW failed: {}", res.0 as isize))
    }
}

#[tauri::command]
fn reveal_item(path: String) -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg(format!("/select,{path}"))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            wallpaper::wallpaper_info,
            icons_visible,
            exit_app,
            get_snapshot,
            open_item,
            reveal_item
        ])
        .setup(|app| {
            // После аварийного завершения в прошлый раз иконки могли остаться скрытыми.
            if state::icons_hidden() {
                desktop::set_icons_visible(true);
                state::set_icons_hidden(false);
            }

            let window = app.get_webview_window("main").expect("main window");
            let hwnd = window.hwnd().expect("hwnd");
            let res = desktop::attach_to_desktop(hwnd);
            eprintln!("[deskcontainers] attach: {res:?}");

            let hidden = desktop::set_icons_visible(false);
            state::set_icons_hidden(hidden);
            eprintln!("[deskcontainers] icons hidden: {hidden}");

            watcher::start(app.handle().clone());

            // Отладочный автовыход: DC_AUTOCLOSE_MS=8000 — закрыться и вернуть иконки.
            if let Ok(ms) = std::env::var("DC_AUTOCLOSE_MS") {
                if let Ok(ms) = ms.parse::<u64>() {
                    let handle = app.handle().clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(ms));
                        restore_icons();
                        handle.exit(0);
                    });
                }
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit) {
                restore_icons();
            }
        });
}
