use crate::settings::data_dir;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub visited_at: DateTime<Utc>,
    pub visit_count: u32,
}

pub struct HistoryStore {
    pub entries: Vec<HistoryEntry>,
    path: PathBuf,
    dirty: bool,
}

impl HistoryStore {
    pub fn load() -> Self {
        let path = data_dir().join("history.json");
        let entries = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<HistoryEntry>>(&s).ok())
            .unwrap_or_default();
        Self {
            entries,
            path,
            dirty: false,
        }
    }

    pub fn record(&mut self, url: &str, title: &str) {
        if url.starts_with("swarm://")
            || url.is_empty()
            || url == "about:blank"
            || url.starts_with("http://127.0.0.1:")
        {
            return;
        }
        let clean_title = if title.trim().is_empty() { url } else { title.trim() };

        let now = Utc::now();
        if let Some(idx) = self.entries.iter().position(|e| e.url == url) {
            let existing = &mut self.entries[idx];
            if existing.title == clean_title && (now - existing.visited_at).num_seconds() < 60 {
                return;
            }
            existing.title = clean_title.to_string();
            existing.visited_at = now;
            existing.visit_count += 1;
            if idx != 0 {
                let item = self.entries.remove(idx);
                self.entries.insert(0, item);
            }
        } else {
            self.entries.insert(
                0,
                HistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    url: url.to_string(),
                    title: clean_title.to_string(),
                    visited_at: now,
                    visit_count: 1,
                },
            );
        }

        // Keep history snappy and bounded (max 1,500 entries)
        if self.entries.len() > 1500 {
            self.entries.truncate(1500);
        }
        self.dirty = true;
    }

    pub fn delete(&mut self, id: &str) {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        if self.entries.len() != before {
            self.dirty = true;
        }
    }

    pub fn clear(&mut self) {
        if !self.entries.is_empty() {
            self.entries.clear();
            self.dirty = true;
        }
    }

    pub fn take_dirty_json(&mut self) -> Option<(PathBuf, String)> {
        if !self.dirty {
            return None;
        }
        self.dirty = false;
        serde_json::to_string(&self.entries)
            .ok()
            .map(|json| (self.path.clone(), json))
    }

    pub fn save_if_dirty(&mut self) {
        if let Some((path, json)) = self.take_dirty_json() {
            let _ = crate::settings::atomic_write(&path, json.as_bytes());
        }
    }
}
