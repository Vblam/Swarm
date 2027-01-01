use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomTheme {
    pub accent: String,
    pub accent2: String,
    pub bar: String,
    pub bg: String,
    pub text: String,
    pub bg_url: String,
    pub bg_opacity: u8,
    pub bg_blur: u8,
    pub bg_version: u64,
}

impl Default for CustomTheme {
    fn default() -> Self {
        Self {
            accent: "#9146ff".to_string(),
            accent2: "#53fc18".to_string(),
            bar: "#100d1d".to_string(),
            bg: "#07060d".to_string(),
            text: "#f3f4f6".to_string(),
            bg_url: String::new(),
            bg_opacity: 40,
            bg_blur: 0,
            bg_version: 0,
        }
    }
}

fn default_ui_sounds_volume() -> u8 { 35 }
fn default_ui_sounds_pack() -> String { "soft".to_string() }
fn default_true() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserSettings {
    pub gpu_backend: String,          // "d3d11", "d3d11on12", "vulkan"
    pub renderer_process_limit: u8,   // 2..=8 (lower = less RAM)
    pub js_heap_limit_mb: u32,        // 256..=2048
    pub hardware_video_decode: bool,
    pub tab_sleep_minutes: u32,       // 0 = disabled, 5 / 15 / 30
    pub enable_adblock: bool,
    pub adblock_whitelist: Vec<String>,
    pub enable_seventv: bool,
    pub enable_unpacked_extensions: bool,
    pub enable_sponsorblock: bool,
    pub youtube_auto_max_quality: bool,
    pub enable_twitch_adblock: bool,
    pub force_dark_sites: Vec<String>,
    pub enable_twitch_autoclaim: bool,
    pub enable_cookie_dismisser: bool,
    pub strip_tracking_params: bool,
    pub compact_ui: bool,
    pub theme: String,                // "juicer", "indigo", "crimson", "emerald", "amber", "oled", "custom"
    pub custom_theme: CustomTheme,
    pub theme_migrated_juicer: bool,
    pub perf_v7_migrated: bool,
    pub yt_auto_q_migrated_off: bool,
    #[serde(default)]
    pub search_migrated_google: bool,
    #[serde(default)]
    pub ram_v26_migrated: bool,
    #[serde(default)]
    pub smooth_v35_migrated: bool,
    #[serde(default)]
    pub smooth_v40_migrated: bool,
    #[serde(default)]
    pub ram_v44_migrated: bool,
    #[serde(default)]
    pub ultra_low_ram_mode: bool,
    #[serde(default)]
    pub ui_sounds_enabled: bool,
    #[serde(default = "default_ui_sounds_volume")]
    pub ui_sounds_volume: u8,
    #[serde(default = "default_ui_sounds_pack")]
    pub ui_sounds_pack: String,
    #[serde(default = "default_true")]
    pub ui_sound_tab_open: bool,
    #[serde(default = "default_true")]
    pub ui_sound_tab_close: bool,
    #[serde(default = "default_true")]
    pub ui_sound_tab_switch: bool,
    #[serde(default = "default_true")]
    pub ui_sound_click: bool,
    #[serde(default = "default_true")]
    pub ui_sound_typing: bool,
    pub search_engine: String,        // "duckduckgo", "google", "brave", "startpage"
    pub home_url: String,
    pub download_dir: String,
    pub custom_filter_url: String,
    pub auto_check_updates: bool,
    pub update_repo: String,
    pub restore_session: bool,
    pub show_bookmarks_bar: bool,
    pub show_xqc_hub: bool,
    pub disable_background_throttling: bool,
    pub keep_alive_sites: Vec<String>,
    pub zoom_levels: HashMap<String, f64>,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        let dl_dir = dirs::download_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .to_string_lossy()
            .to_string();

        Self {
            gpu_backend: "d3d11".to_string(),
            renderer_process_limit: 3,
            js_heap_limit_mb: 512,
            hardware_video_decode: true,
            tab_sleep_minutes: 5,
            enable_adblock: true,
            adblock_whitelist: Vec::new(),
            enable_seventv: true,
            enable_unpacked_extensions: true,
            enable_sponsorblock: true,
            youtube_auto_max_quality: false,
            enable_twitch_adblock: true,
            force_dark_sites: Vec::new(),
            enable_twitch_autoclaim: true,
            enable_cookie_dismisser: true,
            strip_tracking_params: true,
            compact_ui: false,
            theme: "juicer".to_string(),
            custom_theme: CustomTheme::default(),
            theme_migrated_juicer: true,
            perf_v7_migrated: true,
            yt_auto_q_migrated_off: true,
            search_migrated_google: true,
            search_engine: "google".to_string(),
            home_url: "swarm://newtab".to_string(),
            download_dir: dl_dir,
            custom_filter_url: "https://easylist.to/easylist/easylist.txt".to_string(),
            auto_check_updates: true,
            update_repo: "Vblam/Swarm".to_string(),
            restore_session: true,
            show_bookmarks_bar: true,
            show_xqc_hub: false,
            disable_background_throttling: false,
            keep_alive_sites: vec![
                "twitch.tv".to_string(),
                "kick.com".to_string(),
                "youtube.com".to_string(),
            ],
            ram_v26_migrated: true,
            smooth_v35_migrated: true,
            smooth_v40_migrated: true,
            ram_v44_migrated: true,
            ultra_low_ram_mode: false,
            ui_sounds_enabled: false,
            ui_sounds_volume: 35,
            ui_sounds_pack: "soft".to_string(),
            ui_sound_tab_open: true,
            ui_sound_tab_close: true,
            ui_sound_tab_switch: true,
            ui_sound_click: true,
            ui_sound_typing: true,
            zoom_levels: HashMap::new(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    use std::sync::OnceLock;
    static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
    DATA_DIR
        .get_or_init(|| {
            let base = dirs::config_dir()
                .or_else(dirs::data_local_dir)
                .unwrap_or_else(|| PathBuf::from("."));
            let dir = base.join("SwarmBrowser");
            let _ = fs::create_dir_all(&dir);
            dir
        })
        .clone()
}

pub fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("dat")
    ));
    if fs::write(&tmp, bytes).is_ok() {
        if fs::rename(&tmp, path).is_ok() {
            return Ok(());
        }
        let _ = fs::remove_file(&tmp);
    }
    fs::write(path, bytes)
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load_settings() -> BrowserSettings {
    let path = settings_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<BrowserSettings>(&raw) {
            let mut changed = false;
            if !parsed.theme_migrated_juicer {
                parsed.theme = "juicer".to_string();
                parsed.theme_migrated_juicer = true;
                changed = true;
            }
            if !parsed.perf_v7_migrated {
                if parsed.js_heap_limit_mb < 512 {
                    parsed.js_heap_limit_mb = 768;
                }
                if parsed.renderer_process_limit < 4 {
                    parsed.renderer_process_limit = 4;
                }
                parsed.perf_v7_migrated = true;
                changed = true;
            }
            if !parsed.yt_auto_q_migrated_off {
                parsed.youtube_auto_max_quality = false;
                parsed.yt_auto_q_migrated_off = true;
                changed = true;
            }
            if !parsed.search_migrated_google {
                parsed.search_engine = "google".to_string();
                parsed.youtube_auto_max_quality = false;
                parsed.search_migrated_google = true;
                changed = true;
            }
            if !parsed.ram_v26_migrated {
                parsed.renderer_process_limit = 3;
                parsed.js_heap_limit_mb = 384;
                parsed.ram_v26_migrated = true;
                parsed.smooth_v35_migrated = true;
                changed = true;
            }
            if !parsed.smooth_v35_migrated {
                if parsed.renderer_process_limit < 3 {
                    parsed.renderer_process_limit = 3;
                }
                parsed.smooth_v35_migrated = true;
                changed = true;
            }
            if !parsed.smooth_v40_migrated {
                if parsed.js_heap_limit_mb < 768 {
                    parsed.js_heap_limit_mb = 768;
                }
                if parsed.renderer_process_limit < 4 {
                    parsed.renderer_process_limit = 4;
                }
                parsed.smooth_v40_migrated = true;
                changed = true;
            }
            if !parsed.ram_v44_migrated {
                if parsed.js_heap_limit_mb >= 768 {
                    parsed.js_heap_limit_mb = 512;
                }
                if parsed.renderer_process_limit >= 4 {
                    parsed.renderer_process_limit = 3;
                }
                parsed.ram_v44_migrated = true;
                changed = true;
            }
            if changed {
                let _ = save_settings(&parsed);
            }
            return parsed;
        }
    }
    let defaults = BrowserSettings::default();
    let _ = save_settings(&defaults);
    defaults
}

pub fn save_settings(settings: &BrowserSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    atomic_write(&settings_path(), json.as_bytes()).map_err(|e| e.to_string())
}

pub fn resolve_input_to_url(raw: &str, search_engine: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "swarm://newtab".to_string();
    }
    if trimmed.starts_with("swarm://")
        || trimmed.starts_with("chrome://")
        || trimmed.starts_with("about:")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
    {
        return trimmed.to_string();
    }
    if !trimmed.contains(' ') && trimmed.contains('.') {
        return format!("https://{trimmed}");
    }
    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    match search_engine {
        "google" => format!("https://www.google.com/search?q={encoded}"),
        "brave" => format!("https://search.brave.com/search?q={encoded}"),
        "startpage" => format!("https://www.startpage.com/do/search?q={encoded}"),
        "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
        _ => format!("https://www.google.com/search?q={encoded}"),
    }
}
