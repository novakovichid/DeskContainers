mod agent;
mod classifier;
mod config;
mod desktop;
mod desktop_items;
mod icons;
mod snapshot;
mod secret;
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
fn get_snapshot(app: tauri::AppHandle) -> snapshot::Snapshot {
    snapshot::build(&app)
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
    path: Option<String>,
}

fn clean_rules(rules: Vec<String>) -> Vec<String> {
    rules
        .into_iter()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect()
}

#[tauri::command]
fn create_category(new: NewCategory, app: tauri::AppHandle) -> snapshot::Snapshot {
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
        ..Default::default()
    });
    config::save(&cfg);
    snapshot::build(&app)
}

#[tauri::command]
fn update_card(id: String, patch: CardPatch, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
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
    if let Some(v) = patch.path {
        if card.kind == config::CardKind::Portal {
            if !std::path::Path::new(&v).is_dir() {
                return Err(format!("папка не найдена: {v}"));
            }
            card.path = Some(v);
        }
    }
    config::save(&cfg);
    Ok(snapshot::build(&app))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewPortal {
    title: String,
    path: String,
    #[serde(default)]
    view_mode: config::ViewMode,
}

fn now_id(prefix: &str) -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{prefix}-{millis}")
}

#[tauri::command]
fn create_portal(new: NewPortal, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
    let path = new.path.trim().to_string();
    let p = std::path::Path::new(&path);
    if !p.is_dir() {
        return Err(format!("папка не найдена: {path}"));
    }
    let title = new.title.trim().to_string();
    let title = if title.is_empty() {
        p.file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Портал".into())
    } else {
        title
    };
    let mut cfg = config::load();
    cfg.cards.push(config::Card {
        id: now_id("portal"),
        kind: config::CardKind::Portal,
        title,
        path: Some(path),
        view_mode: new.view_mode,
        ..Default::default()
    });
    config::save(&cfg);
    Ok(snapshot::build(&app))
}

/// Выучить правило для имени в карточке категории (если ещё не покрыто её правилами).
fn learn_rule(card: &mut config::Card, name: &str, is_dir: bool) {
    let already = card
        .rules
        .iter()
        .any(|r| !r.trim().is_empty() && classifier::glob_match(r, name));
    if already {
        return;
    }
    let rule = classifier::derive_rule(name, is_dir);
    if !card.rules.iter().any(|r| r.eq_ignore_ascii_case(&rule)) {
        card.rules.push(rule);
    }
}

/// Ручное назначение объекта в категорию (или в "inbox") + выученное правило.
#[tauri::command]
fn assign_item(path: String, card_id: String, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
    let mut cfg = config::load();
    let name = std::path::Path::new(&path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let is_dir = std::path::Path::new(&path).is_dir();

    if card_id == "inbox" {
        cfg.overrides.insert(path, "inbox".into());
    } else {
        let Some(idx) = cfg
            .cards
            .iter()
            .position(|c| c.id == card_id && c.kind == config::CardKind::Category)
        else {
            return Err(format!("категория не найдена: {card_id}"));
        };
        cfg.overrides.insert(path, card_id.clone());
        if cfg.settings.learn_rules {
            learn_rule(&mut cfg.cards[idx], &name, is_dir);
        }
    }
    config::save(&cfg);
    Ok(snapshot::build(&app))
}

fn unique_dest(dir: &std::path::Path, name: &std::ffi::OsStr) -> std::path::PathBuf {
    let dest = dir.join(name);
    if !dest.exists() {
        return dest;
    }
    let name_s = name.to_string_lossy().to_string();
    let (stem, ext) = match name_s.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name_s.clone(), String::new()),
    };
    for i in 2..1000 {
        let cand = dir.join(format!("{stem} ({i}){ext}"));
        if !cand.exists() {
            return cand;
        }
    }
    dest
}

fn move_item(src: &std::path::Path, dest_dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let name = src.file_name().ok_or_else(|| "нет имени файла".to_string())?;
    if !src.exists() {
        return Err("источник не найден".into());
    }
    let dest = unique_dest(dest_dir, name);
    match std::fs::rename(src, &dest) {
        Ok(()) => Ok(dest),
        Err(e) => {
            // Между дисками rename не работает: для файлов пробуем копирование.
            if src.is_file() {
                std::fs::copy(src, &dest).map_err(|e2| e2.to_string())?;
                std::fs::remove_file(src).map_err(|e2| e2.to_string())?;
                Ok(dest)
            } else {
                Err(e.to_string())
            }
        }
    }
}

/// Переместить объект с рабочего стола в папку портала.
#[tauri::command]
fn move_to_portal(path: String, card_id: String, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
    let mut cfg = config::load();
    let dir = cfg
        .cards
        .iter()
        .find(|c| c.id == card_id && c.kind == config::CardKind::Portal)
        .and_then(|c| c.path.clone())
        .ok_or_else(|| "портал не найден".to_string())?;
    move_item(std::path::Path::new(&path), std::path::Path::new(&dir))?;
    cfg.overrides.remove(&path);
    config::save(&cfg);
    Ok(snapshot::build(&app))
}

/// Файлы, брошенные из проводника: на категорию — перенос на рабочий стол + назначение;
/// на портал — перенос в папку портала; на «Неразобранное» — просто на рабочий стол.
#[tauri::command]
fn import_dropped(paths: Vec<String>, card_id: String, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
    let mut cfg = config::load();
    let portal_dir = cfg
        .cards
        .iter()
        .find(|c| c.id == card_id && c.kind == config::CardKind::Portal)
        .and_then(|c| c.path.clone());
    let desktop = desktop_items::desktop_dir().ok_or_else(|| "рабочий стол не найден".to_string())?;

    for src in paths {
        let dest_dir = match &portal_dir {
            Some(d) => std::path::PathBuf::from(d),
            None => desktop.clone(),
        };
        let dest = match move_item(std::path::Path::new(&src), &dest_dir) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("[deskcontainers] import failed {src}: {e}");
                continue;
            }
        };
        if portal_dir.is_some() {
            continue;
        }
        let dest_s = dest.to_string_lossy().to_string();
        if card_id == "inbox" {
            cfg.overrides.insert(dest_s, "inbox".into());
        } else if let Some(idx) = cfg
            .cards
            .iter()
            .position(|c| c.id == card_id && c.kind == config::CardKind::Category)
        {
            cfg.overrides.insert(dest_s, card_id.clone());
            if cfg.settings.learn_rules {
                let name = dest
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let is_dir = dest.is_dir();
                learn_rule(&mut cfg.cards[idx], &name, is_dir);
            }
        }
    }
    config::save(&cfg);
    Ok(snapshot::build(&app))
}

#[tauri::command]
fn set_collapsed(id: String, collapsed: bool, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
    let mut cfg = config::load();
    let Some(card) = cfg.cards.iter_mut().find(|c| c.id == id) else {
        return Err(format!("карточка не найдена: {id}"));
    };
    card.collapsed = collapsed;
    config::save(&cfg);
    Ok(snapshot::build(&app))
}

#[tauri::command]
fn collapse_all(collapsed: bool, app: tauri::AppHandle) -> snapshot::Snapshot {
    let mut cfg = config::load();
    for c in cfg.cards.iter_mut() {
        if c.kind != config::CardKind::Inbox {
            c.collapsed = collapsed;
        }
    }
    config::save(&cfg);
    snapshot::build(&app)
}

#[tauri::command]
fn delete_card(id: String, app: tauri::AppHandle) -> snapshot::Snapshot {
    let mut cfg = config::load();
    cfg.cards.retain(|c| c.id != id);
    config::save(&cfg);
    snapshot::build(&app)
}

#[tauri::command]
fn update_settings(settings: config::Settings, app: tauri::AppHandle) -> snapshot::Snapshot {
    let mut cfg = config::load();
    cfg.settings = settings;
    config::save(&cfg);
    snapshot::build(&app)
}

#[tauri::command]
fn get_agent_settings() -> agent::AgentView {
    let cfg = config::load();
    agent::view(&cfg.settings.agent)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentInput {
    enabled: bool,
    base_url: String,
    model: String,
    threshold: f32,
    api_key: Option<String>,
}

#[tauri::command]
fn set_agent_settings(input: AgentInput, app: tauri::AppHandle) -> Result<snapshot::Snapshot, String> {
    let mut cfg = config::load();
    cfg.settings.agent = config::AgentSettings {
        enabled: input.enabled,
        base_url: input.base_url.trim().to_string(),
        model: input.model.trim().to_string(),
        threshold: input.threshold.clamp(0.0, 1.0),
    };
    if let Some(k) = input.api_key {
        let k = k.trim().to_string();
        if k.is_empty() {
            secret::clear_key();
        } else {
            secret::set_key(&k)?;
        }
    }
    config::save(&cfg);
    Ok(snapshot::build(&app))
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
            update_settings,
            create_portal,
            assign_item,
            move_to_portal,
            import_dropped,
            set_collapsed,
            collapse_all,
            get_agent_settings,
            set_agent_settings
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
