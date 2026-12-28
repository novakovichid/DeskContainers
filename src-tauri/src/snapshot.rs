//! Сборка снимка стола для фронтенда: карточки, элементы, иконки.

use crate::classifier::{self, ClassifyItem};
use crate::config::{self, CardKind, Settings, ViewMode};
use crate::desktop_items::{self, ItemKind, ItemMeta};
use crate::icons;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ItemView {
    pub name: String,
    pub path: String,
    pub kind: ItemKind,
    pub ext: String,
    pub icon: Option<String>,
    pub modified_ms: u64,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CardView {
    pub id: String,
    pub kind: CardKind,
    pub title: String,
    pub view_mode: ViewMode,
    pub items: Vec<ItemView>,
    pub total: usize,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub cards: Vec<CardView>,
    pub settings: Settings,
}

fn sort_items(v: &mut [&ItemMeta]) {
    v.sort_by(|a, b| {
        b.modified_ms
            .cmp(&a.modified_ms)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

fn to_view(m: &ItemMeta) -> ItemView {
    ItemView {
        name: m.name.clone(),
        path: m.path.clone(),
        kind: m.kind.clone(),
        ext: m.ext.clone(),
        icon: icons::icon_data_url(&m.path, m.modified_ms),
        modified_ms: m.modified_ms,
    }
}

pub fn build() -> Snapshot {
    let cfg = config::load();
    let metas = desktop_items::scan_desktop();

    let cits: Vec<ClassifyItem> = metas
        .iter()
        .map(|m| ClassifyItem {
            path: m.path.clone(),
            name: m.name.clone(),
        })
        .collect();
    let assign = classifier::classify(&cfg.cards, &cits);

    let mut by_card: HashMap<String, Vec<&ItemMeta>> = HashMap::new();
    for m in &metas {
        let id = assign
            .get(&m.path)
            .cloned()
            .unwrap_or_else(|| "inbox".to_string());
        by_card.entry(id).or_default().push(m);
    }

    let mut cards: Vec<CardView> = Vec::new();
    for c in cfg.cards.iter().filter(|c| c.kind == CardKind::Category) {
        let mut list = by_card.remove(&c.id).unwrap_or_default();
        sort_items(&mut list);
        let items: Vec<ItemView> = list.iter().map(|m| to_view(m)).collect();
        let total = items.len();
        cards.push(CardView {
            id: c.id.clone(),
            kind: CardKind::Category,
            title: c.title.clone(),
            view_mode: c.view_mode.clone(),
            items,
            total,
        });
    }

    let mut inbox = by_card.remove("inbox").unwrap_or_default();
    if !inbox.is_empty() {
        sort_items(&mut inbox);
        let items: Vec<ItemView> = inbox.iter().map(|m| to_view(m)).collect();
        let total = items.len();
        cards.push(CardView {
            id: "inbox".into(),
            kind: CardKind::Inbox,
            title: "Неразобранное".into(),
            view_mode: ViewMode::Hybrid,
            items,
            total,
        });
    }

    Snapshot {
        cards,
        settings: cfg.settings,
    }
}
