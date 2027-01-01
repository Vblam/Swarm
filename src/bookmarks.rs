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
        let _ = crate::settings::atomic_write(&bookmarks_path(), json.as_bytes());
    }
}

pub fn remove_bookmark(items: &mut Vec<BookmarkItem>, id: &str) {
    items.retain(|b| b.id != id);
    save_bookmarks(items);
}

fn browser_bookmarks_paths(source: &str) -> Vec<(&'static str, PathBuf)> {
    let Some(local) = dirs::data_local_dir() else {
        return Vec::new();
    };
    let all = vec![
        ("Chrome", local.join("Google").join("Chrome").join("User Data").join("Default").join("Bookmarks")),
        ("Brave", local.join("BraveSoftware").join("Brave-Browser").join("User Data").join("Default").join("Bookmarks")),
        ("Edge", local.join("Microsoft").join("Edge").join("User Data").join("Default").join("Bookmarks")),
    ];
    match source.to_ascii_lowercase().as_str() {
        "chrome" => all.into_iter().filter(|(n, _)| *n == "Chrome").collect(),
        "brave" => all.into_iter().filter(|(n, _)| *n == "Brave").collect(),
        "edge" => all.into_iter().filter(|(n, _)| *n == "Edge").collect(),
        _ => all,
    }
}

fn collect_chromium_nodes(node: &serde_json::Value, out: &mut Vec<(String, String)>) {
    let node_type = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if node_type == "url" {
        if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
            let trimmed = url.trim();
            if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
                let title = node
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(trimmed);
                out.push((title.chars().take(64).collect(), trimmed.to_string()));
            }
        }
    }
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for child in children {
            collect_chromium_nodes(child, out);
        }
    }
}

/// Imports bookmarks from Chrome, Brave, Edge (or "all") into `existing`,
/// deduplicating by URL (case-insensitive) and saving atomically.
/// Returns `(added_count, total_found_in_files)`.
pub fn import_browser_bookmarks(
    source: &str,
    existing: &mut Vec<BookmarkItem>,
) -> Result<(usize, usize), String> {
    let candidates = browser_bookmarks_paths(source);
    let mut found_any_file = false;
    let mut extracted: Vec<(String, String)> = Vec::new();

    for (_name, path) in candidates {
        if !path.exists() {
            continue;
        }
        found_any_file = true;
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(root) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(roots) = root.get("roots").and_then(|r| r.as_object()) {
                    for key in ["bookmark_bar", "other", "synced"] {
                        if let Some(branch) = roots.get(key) {
                            collect_chromium_nodes(branch, &mut extracted);
                        }
                    }
                }
            }
        }
    }

    if !found_any_file {
        return Err("No Chrome, Brave, or Edge bookmarks file found on this PC.".to_string());
    }

    let total_found = extracted.len();
    let mut seen: std::collections::HashSet<String> = existing
        .iter()
        .map(|b| b.url.trim().trim_end_matches('/').to_ascii_lowercase())
        .collect();

    let mut added = 0usize;
    for (title, url) in extracted {
        let key = url.trim().trim_end_matches('/').to_ascii_lowercase();
        if seen.insert(key) {
            existing.push(BookmarkItem {
                id: Uuid::new_v4().to_string(),
                title,
                url,
            });
            added += 1;
        }
    }

    if added > 0 {
        save_bookmarks(existing);
    }
    Ok((added, total_found))
}
