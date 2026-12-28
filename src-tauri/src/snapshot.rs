//! Сборка снимка стола для фронтенда: карточки, порталы, элементы, иконки, вердикты агента.

use crate::agent::{self, AgentView};
use crate::classifier::{self, ClassifyItem, glob_match};
use crate::config::{self, CardKind, Settings, ViewMode};
use crate::desktop_items::{self, ItemKind, ItemMeta};
use crate::icons;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ItemView {
    pub name: String,
    pub path: String,
    pub kind: ItemKind,
    pub ext: String,
    pub icon: Option<String>,
    pub modified_ms: u64,
    pub rule: Option<String>,
    pub agent_confidence: Option<f32>,
    pub agent_pending: bool,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub id: String,
    pub kind: CardKind,
    pub title: String,
    pub description: String,
    pub rules: Vec<String>,
    pub view_mode: ViewMode,
    pub icon_size: String,
    pub max_visible: u32,
    pub sort: String,
    pub agent: bool,
    pub path: Option<String>,
    pub collapsed: bool,
    pub items: Vec<ItemView>,
    pub total: usize,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub cards: Vec<CardView>,
    pub settings: Settings,
    pub agent: AgentView,
}

fn sort_items(v: &mut [&ItemMeta], sort: &str) {
    match sort {
        "name" => v.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| b.modified_ms.cmp(&a.modified_ms))
        }),
        "type" => v.sort_by(|a, b| {
            a.ext
                .cmp(&b.ext)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        }),
        _ => v.sort_by(|a, b| {
            b.modified_ms
                .cmp(&a.modified_ms)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        }),
    }
}

fn to_view(m: &ItemMeta, rule: Option<String>, agent_confidence: Option<f32>, pending: bool) -> ItemView {
    ItemView {
        name: m.name.clone(),
        path: m.path.clone(),
        kind: m.kind.clone(),
        ext: m.ext.clone(),
        icon: icons::icon_data_url(&m.path, m.modified_ms),
        modified_ms: m.modified_ms,
        rule,
        agent_confidence,
        agent_pending: pending,
    }
}

fn matched_rule(rules: &[String], name: &str) -> Option<String> {
    rules
        .iter()
        .find(|r| !r.trim().is_empty() && glob_match(r, name))
        .cloned()
}

pub fn build(app: &tauri::AppHandle) -> Snapshot {
    let cfg = config::load();
    let metas = desktop_items::scan_desktop();

    let cits: Vec<ClassifyItem> = metas
        .iter()
        .map(|m| ClassifyItem {
            path: m.path.clone(),
            name: m.name.clone(),
        })
        .collect();
    let mut assign = classifier::classify(&cfg.cards, &cits, &cfg.overrides);

    // Агент подключается только к тому, что не покрыто ручными назначениями и правилами.
    let agent_cfg = &cfg.settings.agent;
    let agent_key = crate::secret::get_key();
    let agent_ready = agent_cfg.enabled && agent_key.is_some() && !agent_cfg.model.trim().is_empty();
    let cats: Vec<(String, String)> = cfg
        .cards
        .iter()
        .filter(|c| c.kind == CardKind::Category && c.agent)
        .map(|c| (c.title.clone(), c.description.clone()))
        .collect();
    let mut agent_conf: HashMap<String, f32> = HashMap::new();
    let mut pending_paths: HashSet<String> = HashSet::new();

    if !cats.is_empty() {
        for m in &metas {
            if assign.get(&m.path).map(|s| s.as_str()) != Some("inbox") {
                continue;
            }
            let ck = agent::cache_key(&m.name, &cats, &agent_cfg.model);
            if let Some(v) = agent::cached(&ck) {
                if let Some(title) = v.category.as_deref() {
                    if v.confidence >= agent_cfg.threshold {
                        if let Some(card) = cfg.cards.iter().find(|c| {
                            c.kind == CardKind::Category && c.agent && c.title.eq_ignore_ascii_case(title)
                        }) {
                            assign.insert(m.path.clone(), card.id.clone());
                            agent_conf.insert(m.path.clone(), v.confidence);
                        }
                    }
                }
                continue;
            }
            if agent_ready
                && agent::ensure_queued(
                    app.clone(),
                    m.name.clone(),
                    cats.clone(),
                    agent_cfg.clone(),
                    agent_key.clone().unwrap_or_default(),
                )
            {
                pending_paths.insert(m.path.clone());
            }
        }
    }

    let mut by_card: HashMap<String, Vec<&ItemMeta>> = HashMap::new();
    for m in &metas {
        let id = assign
            .get(&m.path)
            .cloned()
            .unwrap_or_else(|| "inbox".to_string());
        by_card.entry(id).or_default().push(m);
    }

    let default_max = cfg.settings.max_visible.max(1);
    let mut cards: Vec<CardView> = Vec::new();

    for c in cfg.cards.iter().filter(|c| c.kind == CardKind::Category) {
        let mut list = by_card.remove(&c.id).unwrap_or_default();
        sort_items(&mut list, &c.sort);
        let items: Vec<ItemView> = list
            .iter()
            .map(|m| {
                to_view(
                    m,
                    matched_rule(&c.rules, &m.name),
                    agent_conf.get(&m.path).copied(),
                    false,
                )
            })
            .collect();
        let total = items.len();
        cards.push(CardView {
            id: c.id.clone(),
            kind: CardKind::Category,
            title: c.title.clone(),
            description: c.description.clone(),
            rules: c.rules.clone(),
            view_mode: c.view_mode.clone(),
            icon_size: c.icon_size.clone(),
            max_visible: c.max_visible.unwrap_or(default_max),
            sort: c.sort.clone(),
            agent: c.agent,
            path: None,
            collapsed: c.collapsed,
            items,
            total,
        });
    }

    let mut inbox = by_card.remove("inbox").unwrap_or_default();
    if !inbox.is_empty() {
        sort_items(&mut inbox, "new");
        let items: Vec<ItemView> = inbox
            .iter()
            .map(|m| to_view(m, None, None, pending_paths.contains(&m.path)))
            .collect();
        let total = items.len();
        cards.push(CardView {
            id: "inbox".into(),
            kind: CardKind::Inbox,
            title: "Неразобранное".into(),
            description: String::new(),
            rules: Vec::new(),
            view_mode: ViewMode::Hybrid,
            icon_size: "m".into(),
            max_visible: default_max,
            sort: "new".into(),
            agent: false,
            path: None,
            collapsed: false,
            items,
            total,
        });
    }

    // Порталы: живое зеркало папки; правила карточки работают как фильтр (пусто = все).
    for c in cfg.cards.iter().filter(|c| c.kind == CardKind::Portal) {
        let Some(dir) = c.path.as_deref() else { continue };
        let metas = desktop_items::scan_dir(Path::new(dir));
        let mut list: Vec<&ItemMeta> = metas
            .iter()
            .filter(|m| {
                c.rules.is_empty()
                    || c.rules
                        .iter()
                        .any(|r| !r.trim().is_empty() && glob_match(r, &m.name))
            })
            .collect();
        sort_items(&mut list, &c.sort);
        let items: Vec<ItemView> = list.iter().map(|m| to_view(m, None, None, false)).collect();
        let total = items.len();
        cards.push(CardView {
            id: c.id.clone(),
            kind: CardKind::Portal,
            title: c.title.clone(),
            description: c.description.clone(),
            rules: c.rules.clone(),
            view_mode: c.view_mode.clone(),
            icon_size: c.icon_size.clone(),
            max_visible: c.max_visible.unwrap_or(default_max),
            sort: c.sort.clone(),
            agent: false,
            path: c.path.clone(),
            collapsed: c.collapsed,
            items,
            total,
        });
    }

    Snapshot {
        cards,
        settings: cfg.settings.clone(),
        agent: agent::view(&cfg.settings.agent),
    }
}
