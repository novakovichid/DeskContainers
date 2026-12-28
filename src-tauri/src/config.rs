//! Конфигурация стола: настройки, карточки-категории и порталы, ручные назначения.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AgentSettings {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub threshold: f32,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "https://api.openai.com/v1".into(),
            model: String::new(),
            threshold: 0.6,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub columns: u32,
    pub max_visible: u32,
    pub caption: String,
    pub learn_rules: bool,
    /// Скорость анимаций: "normal" | "fast" | "off".
    pub animations: String,
    pub agent: AgentSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            columns: 3,
            max_visible: 5,
            caption: "under".into(),
            learn_rules: true,
            animations: "normal".into(),
            agent: AgentSettings::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum CardKind {
    #[default]
    Category,
    Portal,
    Inbox,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ViewMode {
    Tile,
    List,
    #[default]
    Hybrid,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Card {
    pub id: String,
    pub kind: CardKind,
    pub title: String,
    pub description: String,
    pub rules: Vec<String>,
    pub view_mode: ViewMode,
    pub icon_size: String,
    pub max_visible: Option<u32>,
    pub sort: String,
    pub agent: bool,
    /// Для портала — путь к папке-зеркалу.
    pub path: Option<String>,
    pub collapsed: bool,
}

impl Default for Card {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: CardKind::Category,
            title: String::new(),
            description: String::new(),
            rules: Vec::new(),
            view_mode: ViewMode::Hybrid,
            icon_size: "m".into(),
            max_visible: None,
            sort: "new".into(),
            agent: true,
            path: None,
            collapsed: false,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub version: u32,
    pub settings: Settings,
    pub cards: Vec<Card>,
    /// Ручные назначения: путь объекта → id карточки (или "inbox").
    pub overrides: HashMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            settings: Settings::default(),
            cards: vec![Card {
                id: "docs".into(),
                kind: CardKind::Category,
                title: "Документы".into(),
                description: "Договоры, сметы, отчёты, сканы и другие документы.".into(),
                rules: vec![
                    "*.pdf".into(),
                    "*.docx".into(),
                    "*.xlsx".into(),
                    "*.pptx".into(),
                    "*.txt".into(),
                    "*.csv".into(),
                ],
                view_mode: ViewMode::Hybrid,
                ..Default::default()
            }],
            overrides: HashMap::new(),
        }
    }
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    let mut p = PathBuf::from(base);
    p.push("DeskContainers");
    p.push("config.json");
    Some(p)
}

pub fn load() -> Config {
    let Some(p) = config_path() else {
        return Config::default();
    };
    match fs::read_to_string(&p) {
        Ok(s) => serde_json::from_str::<Config>(&s).unwrap_or_else(|e| {
            eprintln!("[deskcontainers] config parse error: {e}");
            Config::default()
        }),
        Err(_) => Config::default(),
    }
}

pub fn save(cfg: &Config) {
    let Some(p) = config_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let tmp = p.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() && fs::rename(&tmp, &p).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_roundtrip() {
        let cfg = Config::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(back.cards.len(), 1);
        assert_eq!(back.cards[0].title, "Документы");
        assert_eq!(back.settings.columns, 3);
        assert_eq!(back.cards[0].view_mode, ViewMode::Hybrid);
        assert!(!back.cards[0].collapsed);
        assert!(back.overrides.is_empty());
    }

    #[test]
    fn partial_json_uses_defaults() {
        let cfg: Config = serde_json::from_str(r#"{"settings":{"columns":4}}"#).unwrap();
        assert_eq!(cfg.settings.columns, 4);
        assert_eq!(cfg.settings.max_visible, 5);
        assert!(cfg.settings.learn_rules);
        assert_eq!(cfg.cards.len(), 1);
    }
}
