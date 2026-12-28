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
fn work_area() -> desktop::WorkArea {
    desktop::work_area()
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

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewCategory {
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    rules: Vec<String>,
    #[serde(default)]
    view_mode: config::ViewMode,
    #[serde(default = "default_true")]
    agent: bool,
}

fn default_true() -> bool {
    true
}

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct CardPatch {
    title: Option<String>,
    description: Option<String>,
    rules: Option<Vec<String>>,
    view_mode: Option<config::ViewMode>,
    icon_size: Option<String>,
    max_visible: Option<u32>,
    sort: Option<String>,
    agent: Option<bool>,
}

fn clean_rules(rules: Vec<String>) -> Vec<String> {
    rules
        .into_iter()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect()
}

#[tauri::command]
fn create_category(new: NewCategory) -> snapshot::Snapshot {
    let mut cfg = config::load();
    let title = new.title.trim().to_string();
    let title = if title.is_empty() {
        "Новая категория".to_string()
    } else {
        title
    };
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    cfg.cards.push(config::Card {
        id: format!("cat-{millis}"),
        kind: config::CardKind::Category,
        title,
        description: new.description.trim().to_string(),
        rules: clean_rules(new.rules),
        view_mode: new.view_mode,
        icon_size: "m".into(),
        max_visible: None,
        sort: "new".into(),
        agent: new.agent,
    });
    config::save(&cfg);
    snapshot::build()
}

#[tauri::command]
fn update_card(id: String, patch: CardPatch) -> Result<snapshot::Snapshot, String> {
    let mut cfg = config::load();
    let Some(card) = cfg
        .cards
        .iter_mut()
        .find(|c| c.id == id && c.kind == config::CardKind::Category)
    else {
        return Err(format!("card not found: {id}"));
    };
    if let Some(v) = patch.title {
        let t = v.trim().to_string();
        if !t.is_empty() {
            card.title = t;
        }
    }
    if let Some(v) = patch.description {
        card.description = v.trim().to_string();
    }
    if let Some(v) = patch.rules {
        card.rules = clean_rules(v);
    }
    if let Some(v) = patch.view_mode {
        card.view_mode = v;
    }
    if let Some(v) = patch.icon_size {
        card.icon_size = v;
    }
    if let Some(v) = patch.max_visible {
        card.max_visible = if v == 0 { None } else { Some(v) };
    }
    if let Some(v) = patch.sort {
        card.sort = v;
    }
    if let Some(v) = patch.agent {
        card.agent = v;
    }
    config::save(&cfg);
    Ok(snapshot::build())
}

#[tauri::command]
fn delete_card(id: String) -> snapshot::Snapshot {
    let mut cfg = config::load();
    cfg.cards.retain(|c| c.id != id);
    config::save(&cfg);
    snapshot::build()
}

#[tauri::command]
fn update_settings(settings: config::Settings) -> snapshot::Snapshot {
    let mut cfg = config::load();
    cfg.settings = settings;
    config::save(&cfg);
    snapshot::build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            wallpaper::wallpaper_info,
            icons_visible,
            exit_app,
            work_area,
            get_snapshot,
            open_item,
            reveal_item,
            create_category,
            update_card,
            delete_card,
            update_settings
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
