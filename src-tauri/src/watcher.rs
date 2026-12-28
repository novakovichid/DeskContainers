//! Наблюдение за папкой рабочего стола: дебаунс и событие `desktop-changed`.

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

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
        if let Err(e) = watcher.watch(&dir, RecursiveMode::NonRecursive) {
            eprintln!("[deskcontainers] watcher watch failed: {e}");
            return;
        }
        eprintln!("[deskcontainers] watching {}", dir.display());

        loop {
            if rx.recv().is_err() {
                break;
            }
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
    });
}
