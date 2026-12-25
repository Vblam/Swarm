use crate::settings::data_dir;
use std::fs;
use std::path::PathBuf;

pub const SEVENTV_SCRIPT: &str = include_str!("../assets/seventv_inject.js");

/// Directory where users can drop unpacked Chromium extensions
/// (for example `ublock-origin-lite/` and `seventv/`).
pub fn extensions_dir() -> PathBuf {
    let dir = data_dir().join("extensions");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Discovers valid unpacked Chromium extension directories containing `manifest.json`.
pub fn discover_unpacked_extensions() -> Vec<PathBuf> {
    let dir = extensions_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join("manifest.json").exists())
        .collect()
}

