use crate::settings::data_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickTile {
    pub id: String,
    pub title: String,
    pub url: String,
}

fn tiles_path() -> PathBuf {
    data_dir().join("newtab_tiles.json")
}

pub fn load_tiles() -> Vec<QuickTile> {
    if let Ok(raw) = fs::read_to_string(tiles_path()) {
        if let Ok(parsed) = serde_json::from_str::<Vec<QuickTile>>(&raw) {
            return parsed;
        }
    }
    let defaults = vec![
        QuickTile { id: Uuid::new_v4().to_string(), title: "Twitch".into(), url: "https://www.twitch.tv".into() },
        QuickTile { id: Uuid::new_v4().to_string(), title: "Kick".into(), url: "https://kick.com".into() },
        QuickTile { id: Uuid::new_v4().to_string(), title: "YouTube".into(), url: "https://www.youtube.com".into() },
        QuickTile { id: Uuid::new_v4().to_string(), title: "GitHub".into(), url: "https://github.com".into() },
        QuickTile { id: Uuid::new_v4().to_string(), title: "Reddit".into(), url: "https://www.reddit.com".into() },
        QuickTile { id: Uuid::new_v4().to_string(), title: "X".into(), url: "https://x.com".into() },
    ];
    save_tiles(&defaults);
    defaults
}

pub fn save_tiles(tiles: &[QuickTile]) {
    if let Ok(json) = serde_json::to_string_pretty(tiles) {
        let _ = crate::settings::atomic_write(&tiles_path(), json.as_bytes());
    }
}

pub fn add_tile(tiles: &mut Vec<QuickTile>, title: &str, url: &str) {
    let t = title.trim();
    let u = url.trim();
    if t.is_empty() || u.is_empty() {
        return;
    }
    let full_url = if u.starts_with("http://") || u.starts_with("https://") {
        u.to_string()
    } else {
        format!("https://{u}")
    };
    tiles.push(QuickTile {
        id: Uuid::new_v4().to_string(),
        title: t.chars().take(24).collect(),
        url: full_url,
    });
    save_tiles(tiles);
}

pub fn remove_tile(tiles: &mut Vec<QuickTile>, id: &str) {
    tiles.retain(|t| t.id != id);
    save_tiles(tiles);
}
