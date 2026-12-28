//! Классификатор: glob-правила карточек и распределение объектов по категориям.

use crate::config::{Card, CardKind};
use std::collections::HashMap;

/// Совпадение имени с шаблоном без учёта регистра: `*` — любая последовательность, `?` — один символ.
pub fn glob_match(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.trim().to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let (mut pi, mut ni) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;

    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            pi += 1;
            mark = ni;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[derive(Debug, Clone)]
pub struct ClassifyItem {
    pub path: String,
    pub name: String,
}

/// Распределяет объекты по карточкам: первая подходящая категория по порядку карточек,
/// остальные — в `"inbox"`. Возвращает path → id карточки.
pub fn classify(cards: &[Card], items: &[ClassifyItem]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for item in items {
        let mut assigned = "inbox".to_string();
        for card in cards.iter().filter(|c| c.kind == CardKind::Category) {
            if card
                .rules
                .iter()
                .any(|r| !r.trim().is_empty() && glob_match(r, &item.name))
            {
                assigned = card.id.clone();
                break;
            }
        }
        out.insert(item.path.clone(), assigned);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ViewMode;

    #[test]
    fn glob_basics() {
        assert!(glob_match("*.pdf", "Отчёт.PDF"));
        assert!(!glob_match("*.pdf", "Отчёт.pdf.bak"));
        assert!(glob_match("лекц*", "Лекция_3.pdf"));
        assert!(glob_match("*скан*", "мой_СКАН_001.jpg"));
        assert!(glob_match("отчёт_202?.docx", "Отчёт_2026.docx"));
        assert!(!glob_match("отчёт_202?.docx", "Отчёт_20267.docx"));
        assert!(glob_match("", ""));
        assert!(!glob_match("", "x"));
        assert!(glob_match("*", "что угодно"));
        assert!(glob_match("a*b*c", "aXXbYYc"));
        assert!(!glob_match("a*b*c", "aXXbYY"));
    }

    fn card(id: &str, rules: &[&str]) -> Card {
        Card {
            id: id.into(),
            title: id.into(),
            rules: rules.iter().map(|s| s.to_string()).collect(),
            kind: CardKind::Category,
            view_mode: ViewMode::Hybrid,
            ..Default::default()
        }
    }

    #[test]
    fn classify_order_and_inbox() {
        let cards = vec![card("first", &["*отчёт*"]), card("second", &["*.pdf"])];
        let items = vec![
            ClassifyItem { path: "p1".into(), name: "Отчёт_за_ноябрь.pdf".into() },
            ClassifyItem { path: "p2".into(), name: "Смета.pdf".into() },
            ClassifyItem { path: "p3".into(), name: "notes.txt".into() },
        ];
        let res = classify(&cards, &items);
        assert_eq!(res["p1"], "first");
        assert_eq!(res["p2"], "second");
        assert_eq!(res["p3"], "inbox");
    }
}
