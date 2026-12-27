use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    pub title: String,
    pub active: bool,
}

fn session_path() -> PathBuf {
    data_dir().join("session.json")
}

pub fn load_session() -> Vec<SavedTab> {
    fs::read_to_string(session_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<SavedTab>>(&s).ok())
        .map(|list| {
            list.into_iter()
                .filter(|t| !t.url.trim().is_empty() && !t.url.starts_with("data:"))
                .collect()
        })
        .unwrap_or_default()
}

pub fn save_session(tabs: &[SavedTab]) {
    if let Ok(json) = serde_json::to_string_pretty(tabs) {
        let _ = crate::settings::atomic_write(&session_path(), json.as_bytes());
    }
}
