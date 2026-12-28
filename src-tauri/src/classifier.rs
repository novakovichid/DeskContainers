//! Классификатор: glob-правила карточек, ручные назначения и вывод выученного правила.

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

/// Распределяет объекты по карточкам: ручное назначение → первая подходящая категория
/// по порядку карточек → `"inbox"`. Возвращает path → id карточки.
pub fn classify(cards: &[Card], items: &[ClassifyItem], overrides: &HashMap<String, String>) -> HashMap<String, String> {
    let known: Vec<&str> = cards
        .iter()
        .filter(|c| c.kind == CardKind::Category)
        .map(|c| c.id.as_str())
        .collect();

    let mut out = HashMap::new();
    for item in items {
        if let Some(target) = overrides.get(&item.path) {
            if target == "inbox" || known.contains(&target.as_str()) {
                out.insert(item.path.clone(), target.clone());
                continue;
            }
        }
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

/// Выводит короткий шаблон из имени объекта для «выученного» правила:
/// первый токен (до `_ - . пробел`) длиной ≥ 4 символов → `токен*`, иначе `*.<расширение>`.
pub fn derive_rule(name: &str, is_dir: bool) -> String {
    let stem = if is_dir {
        name
    } else {
        name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name)
    };
    let first = stem.split(['_', '-', '.', ' ']).find(|t| !t.is_empty()).unwrap_or(stem);
    let chars: Vec<char> = first.chars().collect();
    if chars.len() >= 4 {
        return format!("{first}*");
    }
    if !is_dir {
        if let Some((_, ext)) = name.rsplit_once('.') {
            if !ext.is_empty() {
                return format!("*.{}", ext.to_lowercase());
            }
        }
    }
    format!("{stem}*")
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
        let res = classify(&cards, &items, &HashMap::new());
        assert_eq!(res["p1"], "first");
        assert_eq!(res["p2"], "second");
        assert_eq!(res["p3"], "inbox");
    }

    #[test]
    fn overrides_win_and_can_force_inbox() {
        let cards = vec![card("docs", &["*.pdf"])];
        let items = vec![
            ClassifyItem { path: "p1".into(), name: "Смета.pdf".into() },
            ClassifyItem { path: "p2".into(), name: "photo.jpg".into() },
        ];
        let mut ov = HashMap::new();
        ov.insert("p1".to_string(), "inbox".to_string());
        ov.insert("p2".to_string(), "docs".to_string());
        let res = classify(&cards, &items, &ov);
        assert_eq!(res["p1"], "inbox");
        assert_eq!(res["p2"], "docs");
    }

    #[test]
    fn learned_rule_derivation() {
        assert_eq!(derive_rule("scan_2026_12_28.pdf", false), "scan*");
        assert_eq!(derive_rule("Договор_аренды.docx", false), "Договор*");
        assert_eq!(derive_rule("ава.jpg", false), "*.jpg");
        assert_eq!(derive_rule("report.docx", false), "report*");
        assert_eq!(derive_rule("_learn_flask", true), "learn*");
        assert_eq!(derive_rule("Курс", true), "Курс*");
    }
}
