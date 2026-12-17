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
}

impl HistoryStore {
    pub fn load() -> Self {
        let path = data_dir().join("history.json");
        let entries = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<HistoryEntry>>(&s).ok())
            .unwrap_or_default();
        Self { entries, path }
    }

    pub fn record(&mut self, url: &str, title: &str) {
        if url.starts_with("swarm://") || url.is_empty() || url == "about:blank" {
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
        self.save();
    }

    pub fn delete(&mut self, id: &str) {
        self.entries.retain(|e| e.id != id);
        self.save();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.save();
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string(&self.entries) {
            let _ = fs::write(&self.path, json);
        }
    }
}
