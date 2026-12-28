//! Наблюдение за папкой рабочего стола и папками порталов: дебаунс и событие `desktop-changed`.

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

fn portal_dirs() -> Vec<PathBuf> {
    crate::config::load()
        .cards
        .into_iter()
        .filter(|c| c.kind == crate::config::CardKind::Portal)
        .filter_map(|c| c.path)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .collect()
}

pub fn start(app: AppHandle) {
    let Some(dir) = crate::desktop_items::desktop_dir() else {
        eprintln!("[deskcontainers] desktop dir not found; watcher disabled");
        return;
    };
    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let mut watcher: RecommendedWatcher = match notify::recommended_watcher(
            move |res: notify::Result<notify::Event>| {
                if res.is_ok() {
                    let _ = tx.send(());
                }
            },
        ) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("[deskcontainers] watcher init failed: {e}");
                return;
            }
        };
        let mut watched: HashSet<PathBuf> = HashSet::new();
        if let Err(e) = watcher.watch(&dir, RecursiveMode::NonRecursive) {
            eprintln!("[deskcontainers] watcher watch failed: {e}");
            return;
        }
        watched.insert(dir.clone());
        eprintln!("[deskcontainers] watching {}", dir.display());

        let sync_portals = |watcher: &mut RecommendedWatcher, watched: &mut HashSet<PathBuf>| {
            for p in portal_dirs() {
                if watched.insert(p.clone()) {
                    if let Err(e) = watcher.watch(&p, RecursiveMode::NonRecursive) {
                        eprintln!("[deskcontainers] portal watch failed {}: {e}", p.display());
                        watched.remove(&p);
                    }
                }
            }
        };
        sync_portals(&mut watcher, &mut watched);

        loop {
            match rx.recv_timeout(Duration::from_millis(1500)) {
                Ok(()) => {
                    let deadline = Instant::now() + Duration::from_millis(400);
                    loop {
                        let now = Instant::now();
                        if now >= deadline {
                            break;
                        }
                        match rx.recv_timeout(deadline - now) {
                            Ok(()) => continue,
                            Err(_) => break,
                        }
                    }
                    let _ = app.emit("desktop-changed", ());
                }
                Err(RecvTimeoutError::Timeout) => {
                    sync_portals(&mut watcher, &mut watched);
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
}
