//! Узкий ИИ-агент: классификация имени файла через OpenAI-совместимый API.
//! Кэш решений, фоновая очередь, защита от повторов при ошибках.

use crate::config::AgentSettings;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Verdict {
    /// Название категории (как у карточки) или None.
    pub category: Option<String>,
    pub confidence: f32,
}

#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AgentView {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub threshold: f32,
    pub has_key: bool,
}

static CACHE: LazyLock<Mutex<HashMap<String, Verdict>>> = LazyLock::new(|| Mutex::new(load_cache()));
static PENDING: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static FAILED: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn cache_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let mut p = PathBuf::from(base);
    p.push("DeskContainers");
    p.push("agent_cache.json");
    Some(p)
}

fn load_cache() -> HashMap<String, Verdict> {
    cache_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_cache() {
    let Some(p) = cache_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let guard = CACHE.lock().unwrap();
    if let Ok(json) = serde_json::to_string(&*guard) {
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() && std::fs::rename(&tmp, &p).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// Ключ кэша: имя + модель + названия и описания категорий (снимок).
pub fn cache_key(name: &str, cats: &[(String, String)], model: &str) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    name.to_lowercase().hash(&mut h);
    model.hash(&mut h);
    for (t, d) in cats {
        t.to_lowercase().hash(&mut h);
        d.hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

pub fn view(s: &AgentSettings) -> AgentView {
    AgentView {
        enabled: s.enabled,
        base_url: s.base_url.clone(),
        model: s.model.clone(),
        threshold: s.threshold,
        has_key: crate::secret::get_key().is_some(),
    }
}

pub fn cached(key: &str) -> Option<Verdict> {
    CACHE.lock().unwrap().get(key).cloned()
}

pub fn is_pending(key: &str) -> bool {
    PENDING.lock().unwrap().contains(key)
}

fn recently_failed(key: &str) -> bool {
    FAILED
        .lock()
        .unwrap()
        .get(key)
        .map(|t| t.elapsed() < Duration::from_secs(60))
        .unwrap_or(false)
}

#[derive(Serialize)]
struct ChatReq<'a> {
    model: &'a str,
    messages: Vec<ChatMsg>,
    temperature: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct ChatMsg {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResp {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ChatMsg,
}

const SYSTEM_PROMPT: &str = "Ты — узкий классификатор файлов на рабочем столе. Тебе дают имя файла и список категорий (название и описание). Верни СТРОГО JSON без пояснений и без markdown: {\"category\": \"<точное название категории>\" или null, \"confidence\": <число от 0 до 1>}. Если ни одна категория явно не подходит — category = null, confidence = 0.";

/// Разбор ответа модели: первый {...} в тексте.
pub fn parse_verdict(text: &str) -> Result<Verdict, String> {
    let start = text.find('{').ok_or_else(|| "в ответе нет JSON".to_string())?;
    let end = text.rfind('}').ok_or_else(|| "в ответе нет JSON".to_string())?;
    if end < start {
        return Err("в ответе нет JSON".into());
    }
    let v: serde_json::Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON: {e}"))?;
    let category = v
        .get("category")
        .and_then(|c| c.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let confidence = v
        .get("confidence")
        .and_then(|c| c.as_f64())
        .unwrap_or(0.0)
        .clamp(0.0, 1.0) as f32;
    Ok(Verdict { category, confidence })
}

fn ask(name: &str, cats: &[(String, String)], s: &AgentSettings, key: &str) -> Result<Verdict, String> {
    let url = format!("{}/chat/completions", s.base_url.trim_end_matches('/'));
    let cats_json: Vec<serde_json::Value> = cats
        .iter()
        .map(|(t, d)| serde_json::json!({ "category": t, "description": d }))
        .collect();
    let user = format!(
        "Имя файла: {name}\nКатегории: {}",
        serde_json::to_string(&cats_json).unwrap_or_default()
    );
    let body = ChatReq {
        model: &s.model,
        messages: vec![
            ChatMsg { role: "system".into(), content: SYSTEM_PROMPT.into() },
            ChatMsg { role: "user".into(), content: user },
        ],
        temperature: 0.0,
    };
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let mut last_err = String::new();
    for attempt in 0..2 {
        let res = client
            .post(&url)
            .bearer_auth(key)
            .json(&body)
            .send()
            .and_then(|r| r.error_for_status());
        match res {
            Ok(r) => {
                let parsed: ChatResp = r.json().map_err(|e| e.to_string())?;
                let text = parsed
                    .choices
                    .first()
                    .map(|c| c.message.content.clone())
                    .unwrap_or_default();
                return parse_verdict(&text);
            }
            Err(e) => {
                last_err = format!("{e}");
                if attempt == 0 {
                    std::thread::sleep(Duration::from_millis(300));
                }
            }
        }
    }
    Err(last_err)
}

/// Поставить имя в фоновую очередь классификации (если ещё не в очереди и не падало только что).
pub fn ensure_queued(app: AppHandle, name: String, cats: Vec<(String, String)>, s: AgentSettings, key: String) -> bool {
    let key_id = cache_key(&name, &cats, &s.model);
    if recently_failed(&key_id) {
        return false;
    }
    {
        let mut p = PENDING.lock().unwrap();
        if !p.insert(key_id.clone()) {
            return true;
        }
    }
    std::thread::spawn(move || {
        let res = ask(&name, &cats, &s, &key);
        PENDING.lock().unwrap().remove(&key_id);
        match res {
            Ok(v) => {
                CACHE.lock().unwrap().insert(key_id, v);
                save_cache();
            }
            Err(e) => {
                FAILED.lock().unwrap().insert(key_id, Instant::now());
                eprintln!("[deskcontainers] agent error: {e}");
                let _ = app.emit("agent-error", e);
            }
        }
        let _ = app.emit("desktop-changed", ());
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_plain_and_fenced() {
        let v = parse_verdict(r#"{"category":"Документы","confidence":0.82}"#).unwrap();
        assert_eq!(v.category.as_deref(), Some("Документы"));
        assert!((v.confidence - 0.82).abs() < 0.001);

        let v = parse_verdict("```json\n{\"category\": null, \"confidence\": 0}\n```").unwrap();
        assert_eq!(v.category, None);
        assert_eq!(v.confidence, 0.0);

        let v = parse_verdict("Вот ответ: {\"category\":\"Учёба\",\"confidence\":1.7}").unwrap();
        assert_eq!(v.category.as_deref(), Some("Учёба"));
        assert_eq!(v.confidence, 1.0);
    }

    #[test]
    fn parse_broken() {
        assert!(parse_verdict("no json here").is_err());
        assert!(parse_verdict("{broken").is_err());
    }

    #[test]
    fn cache_key_depends_on_snapshot() {
        let cats1 = vec![("Документы".to_string(), "бумаги".to_string())];
        let cats2 = vec![("Документы".to_string(), "бумаги и сканы".to_string())];
        let a = cache_key("scan.pdf", &cats1, "m1");
        let b = cache_key("scan.pdf", &cats1, "m1");
        let c = cache_key("scan.pdf", &cats2, "m1");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
