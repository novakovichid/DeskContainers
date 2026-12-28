//! Маленькое состояние приложения между запусками (флаг скрытых иконок).

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
struct StateFile {
    #[serde(default)]
    icons_hidden: bool,
}

fn state_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let mut p = PathBuf::from(base);
    p.push("DeskContainers");
    p.push("state.json");
    Some(p)
}

pub fn icons_hidden() -> bool {
    state_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<StateFile>(&s).ok())
        .map(|s| s.icons_hidden)
        .unwrap_or(false)
}

pub fn set_icons_hidden(hidden: bool) {
    let Some(p) = state_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(&StateFile {
        icons_hidden: hidden,
    }) {
        let tmp = p.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() && fs::rename(&tmp, &p).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
}
