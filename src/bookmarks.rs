#![allow(dead_code)]
use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkItem {
    pub id: String,
    pub title: String,
    pub url: String,
}

fn bookmarks_path() -> PathBuf {
    data_dir().join("bookmarks.json")
}

pub fn load_bookmarks() -> Vec<BookmarkItem> {
    if let Ok(raw) = fs::read_to_string(bookmarks_path()) {
        if let Ok(parsed) = serde_json::from_str::<Vec<BookmarkItem>>(&raw) {
            return parsed;
        }
    }
    let defaults = vec![
        BookmarkItem {
            id: Uuid::new_v4().to_string(),
            title: "Twitch".to_string(),
            url: "https://www.twitch.tv".to_string(),
        },
        BookmarkItem {
            id: Uuid::new_v4().to_string(),
            title: "Kick".to_string(),
            url: "https://kick.com".to_string(),
        },
        BookmarkItem {
            id: Uuid::new_v4().to_string(),
            title: "YouTube".to_string(),
            url: "https://www.youtube.com".to_string(),
        },
    ];
    save_bookmarks(&defaults);
    defaults
}

pub fn save_bookmarks(items: &[BookmarkItem]) {
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = fs::write(bookmarks_path(), json);
    }
}

pub fn toggle_bookmark(items: &mut Vec<BookmarkItem>, title: &str, url: &str) -> bool {
    let trimmed_url = url.trim();
    if trimmed_url.is_empty() || trimmed_url.starts_with("swarm://") || trimmed_url.starts_with("data:") {
        return false;
    }
    if let Some(idx) = items.iter().position(|b| b.url == trimmed_url) {
        items.remove(idx);
        save_bookmarks(items);
        false
    } else {
        let clean_title = if title.trim().is_empty() {
            trimmed_url.to_string()
        } else {
            title.trim().chars().take(48).collect()
        };
        items.push(BookmarkItem {
            id: Uuid::new_v4().to_string(),
            title: clean_title,
            url: trimmed_url.to_string(),
        });
        save_bookmarks(items);
        true
    }
}

pub fn remove_bookmark(items: &mut Vec<BookmarkItem>, id: &str) {
    items.retain(|b| b.id != id);
    save_bookmarks(items);
}
