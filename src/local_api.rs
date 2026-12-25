use crate::adblock_engine::AdblockEngine;
use crate::bookmarks::{load_bookmarks, remove_bookmark, save_bookmarks, BookmarkItem};
use crate::chrome_ui;
use crate::multistream;
use crate::history::HistoryStore;
use crate::newtab_tiles::{add_tile, load_tiles, remove_tile, QuickTile};
use crate::settings::{resolve_input_to_url, save_settings, BrowserSettings};
use crate::swarm_home;
use crate::updater::{
    apply_fast_binary_update, check_github_release, download_with_progress, get_progress,
    launch_installer_and_replace, set_progress, UpdateInfo, CURRENT_VERSION,
};
use crate::win_host;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct TabSummary {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub muted: bool,
    pub has_audio: bool,
    pub volume: u32,
    pub speed: f64,
    pub pinned: bool,
    pub sleeping: bool,
    pub zoom_pct: u32,
    #[serde(skip)]
    pub last_active: u64,
    #[serde(skip)]
    pub hwnd: Option<isize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DownloadEntry {
    pub id: u32,
    pub filename: String,
    pub full_path: String,
    pub url: String,
    pub received_bytes: i64,
    pub total_bytes: i64,
    pub percent: i32,
    pub complete: bool,
    pub canceled: bool,
    pub in_progress: bool,
    pub paused: bool,
    pub stalled: bool,
    pub speed_bps: i64,
    #[serde(skip)]
    pub last_progress_ms: u64,
    #[serde(skip)]
    pub auto_close_tab_id: Option<u64>,
}

impl Default for DownloadEntry {
    fn default() -> Self {
        Self {
            id: 0,
            filename: String::new(),
            full_path: String::new(),
            url: String::new(),
            received_bytes: 0,
            total_bytes: 0,
            percent: 0,
            complete: false,
            canceled: false,
            in_progress: false,
            paused: false,
            stalled: false,
            speed_bps: 0,
            last_progress_ms: 0,
            auto_close_tab_id: None,
        }
    }
}

pub fn load_downloads_history() -> Vec<DownloadEntry> {
    let p = crate::settings::data_dir().join("downloads_history.json");
    let Ok(raw) = std::fs::read_to_string(&p) else {
        return Vec::new();
    };
    let mut items: Vec<DownloadEntry> = serde_json::from_str(&raw).unwrap_or_default();
    for d in &mut items {
        if d.in_progress && !d.complete && !d.canceled {
            d.in_progress = false;
            d.canceled = true;
            d.paused = false;
            d.stalled = false;
            d.speed_bps = 0;
        }
    }
    items.truncate(50);
    items
}

pub fn save_downloads_history(items: &[DownloadEntry]) {
    let p = crate::settings::data_dir().join("downloads_history.json");
    if let Ok(json) = serde_json::to_string(items) {
        let _ = std::fs::write(p, json);
    }
}

#[derive(Debug, Clone)]
pub enum UiCommand {
    NewTab { url: Option<String>, activate: bool },
    SwitchTab { id: u64 },
    CloseTab { id: u64 },
    CloseActiveTab,
    ReopenClosedTab,
    CycleTab { reverse: bool },
    SwitchTabIndex { index: usize },
    FocusAddressBar,
    ToggleMuteTab { id: u64 },
    ToggleBookmarksBar,
    ZoomDelta { delta: f64 },
    ZoomReset,
    FindInPage,
    TogglePiP,
    ToggleCalc,
    ToggleScratchpad,
    CopyCleanUrl,
    ToggleMuteMedia,
    CycleSpeed,
    ToggleFullscreen,
    ExitFullscreen,
    OpenHistory,
    OpenDownloads,
    BookmarkActive,
    ToggleMuteActive,
    ToggleForceDark,
    OpenCommandPalette,
    SetActiveVolume { percent: u32 },
    SetActiveSpeed { rate: f64 },
    TogglePinTab { id: u64 },
    SleepTab { id: u64 },
    ToggleGameMode,
    SweepIdleTabs,
    DownloadControl { id: u32, action: String },
    ReloadTab { id: u64 },
    MuteOtherTabs { keep_id: u64 },
    SyncActiveZoom,
    DestroyChildHwnd { hwnd: isize },
    DuplicateTab { id: u64 },
    CloseOtherTabs { id: u64 },
    ReorderTab { from_id: u64, to_id: u64 },
    NavigateActive { url: String },
    GoBack,
    GoForward,
    Reload,
}

pub type UiDispatcher = Arc<dyn Fn(UiCommand) + Send + Sync>;

pub struct AppState {
    pub settings: BrowserSettings,
    pub adblock: Arc<Mutex<AdblockEngine>>,
    pub bookmarks: Vec<BookmarkItem>,
    pub tiles: Vec<QuickTile>,
    pub history: HistoryStore,
    pub downloads: Vec<DownloadEntry>,
    pub closed_tabs: Vec<String>,
    pub update_info: Option<UpdateInfo>,
    pub update_status: String,
    pub token: String,
    pub port: u16,
    pub tabs: Vec<TabSummary>,
    pub active_tab_id: u64,
    pub game_mode: bool,
    pub next_tab_id: u64,
    pub ui_dispatch: Option<UiDispatcher>,
}

// Safety: AdblockEngine is always accessed under its Mutex lock.
unsafe impl Send for AppState {}
unsafe impl Sync for AppState {}

pub type SharedAppState = Arc<Mutex<AppState>>;

#[derive(Serialize)]
struct StateResponse<'a> {
    version: &'static str,
    settings: &'a BrowserSettings,
    bookmarks: &'a [BookmarkItem],
    tiles: &'a [QuickTile],
    history: Vec<crate::history::HistoryEntry>,
    downloads: &'a [DownloadEntry],
    ads_blocked: u64,
    ram_mb: u64,
    update_info: &'a Option<UpdateInfo>,
    update_status: &'a str,
}

pub fn start_local_api(state: SharedAppState) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local Swarm API");
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    let expected_token: Arc<str> = if let Ok(mut st) = state.lock() {
        st.port = port;
        Arc::from(st.token.as_str())
    } else {
        Arc::from("")
    };

    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let st = state.clone();
            let tok = expected_token.clone();
            thread::spawn(move || handle_client(stream, st, tok));
        }
    });

    port
}

fn dispatch_ui(state: &SharedAppState, cmd: UiCommand) {
    let cb = state.lock().ok().and_then(|s| s.ui_dispatch.clone());
    if let Some(f) = cb {
        f(cmd);
    }
}

fn parse_query_token(path_and_query: &str) -> (&str, Option<String>) {
    let mut parts = path_and_query.splitn(2, '?');
    let path = parts.next().unwrap_or("/");
    let query = parts.next().unwrap_or("");
    let mut token = None;
    for pair in query.split('&') {
        if let Some(val) = pair.strip_prefix("token=") {
            token = Some(val.to_string());
        }
    }
    (path, token)
}

fn send_html(stream: &mut TcpStream, body: &str) {
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn send_response(stream: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-store, no-cache, must-revalidate\r\nPragma: no-cache\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nAccess-Control-Allow-Private-Network: true\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, String)> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    let mut header_end = None;
    let mut content_len = 0usize;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let headers_str = String::from_utf8_lossy(&buf[..pos]);
                        for line in headers_str.lines() {
                            if line.len() >= 15
                                && line.as_bytes()[..15].eq_ignore_ascii_case(b"content-length:")
                            {
                                content_len = line[15..].trim().parse::<usize>().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(end) = header_end {
                    if buf.len() >= end + content_len {
                        break;
                    }
                }
                if buf.len() > 16_777_216 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }

    let end = header_end?;
    let head = String::from_utf8_lossy(&buf[..end]).to_string();
    let body = String::from_utf8_lossy(&buf[end..]).to_string();
    let first_line = head.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    Some((method, target, body))
}

const SWARM_LOGO_PNG: &[u8] = include_bytes!("../assets/swarm_logo.png");

fn send_png(stream: &mut TcpStream, bytes: &[u8]) {
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(bytes);
    let _ = stream.flush();
}

fn send_media(stream: &mut TcpStream, content_type: &str, bytes: &[u8]) {
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: public, max-age=31536000, immutable\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(bytes);
    let _ = stream.flush();
}

fn find_local_theme_bg() -> Option<(std::path::PathBuf, &'static str)> {
    let dir = crate::settings::data_dir();
    for (ext, mime) in [
        ("gif", "image/gif"),
        ("webp", "image/webp"),
        ("png", "image/png"),
        ("jpg", "image/jpeg"),
        ("jpeg", "image/jpeg"),
    ] {
        let p = dir.join(format!("theme_bg.{ext}"));
        if p.exists() {
            return Some((p, mime));
        }
    }
    None
}

fn clear_local_theme_bg_files() {
    let dir = crate::settings::data_dir();
    for ext in ["gif", "webp", "png", "jpg", "jpeg"] {
        let _ = std::fs::remove_file(dir.join(format!("theme_bg.{ext}")));
    }
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity((clean.len() * 3) / 4);
    let mut i = 0;
    while i < clean.len() {
        let a = val(clean[i])?;
        let b = if i + 1 < clean.len() { val(clean[i + 1])? } else { break };
        out.push((a << 2) | (b >> 4));
        if i + 2 < clean.len() && clean[i + 2] != b'=' {
            let c = val(clean[i + 2])?;
            out.push((b << 4) | (c >> 2));
            if i + 3 < clean.len() && clean[i + 3] != b'=' {
                let d = val(clean[i + 3])?;
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Some(out)
}

fn handle_client(mut stream: TcpStream, state: SharedAppState, expected_token: Arc<str>) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let Some((method, target, body)) = read_http_request(&mut stream) else {
        return;
    };

    if method == "OPTIONS" {
        send_response(&mut stream, "204 No Content", "");
        return;
    }

    let (path, req_token) = parse_query_token(&target);
    if req_token.as_deref() != Some(&*expected_token) {
        send_response(&mut stream, "403 Forbidden", r#"{"error":"invalid token"}"#);
        return;
    }

    let json_body: Value = serde_json::from_str(&body).unwrap_or(Value::Null);

    match (method.as_str(), path) {
        ("GET", "/assets/logo.png") => {
            send_png(&mut stream, SWARM_LOGO_PNG);
            return;
        }

        ("GET", "/assets/theme_bg") => {
            if let Some((path, mime)) = find_local_theme_bg() {
                if let Ok(bytes) = std::fs::read(&path) {
                    send_media(&mut stream, mime, &bytes);
                    return;
                }
            }
            send_response(&mut stream, "404 Not Found", r#"{"error":"no theme bg"}"#);
            return;
        }

        ("POST", "/api/theme/upload") => {
            let filename = json_body
                .get("filename")
                .and_then(|v| v.as_str())
                .unwrap_or("bg.png")
                .to_lowercase();
            let data_url = json_body
                .get("data_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let ext = if filename.ends_with(".gif") || data_url.starts_with("data:image/gif") {
                "gif"
            } else if filename.ends_with(".webp") || data_url.starts_with("data:image/webp") {
                "webp"
            } else if filename.ends_with(".jpg") || filename.ends_with(".jpeg") || data_url.starts_with("data:image/jpeg") {
                "jpg"
            } else {
                "png"
            };
            let b64 = data_url
                .split_once(',')
                .map(|(_, rest)| rest)
                .unwrap_or(data_url);
            if let Some(bytes) = decode_base64(b64) {
                if bytes.len() <= 12 * 1024 * 1024 {
                    clear_local_theme_bg_files();
                    let out_path = crate::settings::data_dir().join(format!("theme_bg.{ext}"));
                    if std::fs::write(&out_path, &bytes).is_ok() {
                        if let Ok(mut st) = state.lock() {
                            st.settings.theme = "custom".to_string();
                            st.settings.custom_theme.bg_url = "local".to_string();
                            st.settings.custom_theme.bg_version = st.settings.custom_theme.bg_version.wrapping_add(1);
                            let _ = save_settings(&st.settings);
                            let ver = st.settings.custom_theme.bg_version;
                            send_response(&mut stream, "200 OK", &format!(r#"{{"ok":true,"bg_version":{ver}}}"#));
                            return;
                        }
                    }
                } else {
                    send_response(&mut stream, "413 Payload Too Large", r#"{"error":"file exceeds 12MB"}"#);
                    return;
                }
            }
            send_response(&mut stream, "400 Bad Request", r#"{"error":"invalid image data"}"#);
            return;
        }

        ("POST", "/api/theme/clear_bg") => {
            clear_local_theme_bg_files();
            if let Ok(mut st) = state.lock() {
                st.settings.custom_theme.bg_url.clear();
                st.settings.custom_theme.bg_version = st.settings.custom_theme.bg_version.wrapping_add(1);
                let _ = save_settings(&st.settings);
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
            return;
        }

        ("GET", "/chrome") => {
            if let Ok(st) = state.lock() {
                let html = chrome_ui::render_chrome_html(st.port, &st.token);
                send_html(&mut stream, &html);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"state lock failed"}"#);
        }

        ("GET", "/home") => {
            if let Ok(st) = state.lock() {
                let html = swarm_home::render_home_html(&st.settings, st.port, &st.token);
                send_html(&mut stream, &html);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"state lock failed"}"#);
        }

        ("GET", "/multi") => {
            if let Ok(st) = state.lock() {
                let channels = multistream::parse_channels_from_target(&target);
                let html = multistream::render_multistream_html(&channels, &st.settings.theme, &st.token);
                send_html(&mut stream, &html);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"state lock failed"}"#);
        }

        ("GET", "/api/tabs") => {
            {
                use std::sync::atomic::{AtomicU64, Ordering};
                use std::time::{SystemTime, UNIX_EPOCH};
                static LAST_ZOOM_SYNC_MS: AtomicU64 = AtomicU64::new(0);
                let now_ms = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                let prev = LAST_ZOOM_SYNC_MS.load(Ordering::Relaxed);
                if now_ms.saturating_sub(prev) >= 5000 {
                    LAST_ZOOM_SYNC_MS.store(now_ms, Ordering::Relaxed);
                    dispatch_ui(&state, UiCommand::SyncActiveZoom);
                }
            }
            if let Ok(st) = state.lock() {
                let active_dl_list: Vec<&DownloadEntry> = st
                    .downloads
                    .iter()
                    .filter(|d| d.in_progress && !d.complete && !d.canceled)
                    .collect();
                let active_downloads = active_dl_list.len();
                let download_progress: i32 = if active_downloads == 0 {
                    0
                } else {
                    let total_sum: i64 = active_dl_list.iter().filter(|d| d.total_bytes > 0).map(|d| d.total_bytes).sum();
                    let recv_sum: i64 = active_dl_list.iter().filter(|d| d.total_bytes > 0).map(|d| d.received_bytes).sum();
                    if total_sum > 0 {
                        ((recv_sum.saturating_mul(100)) / total_sum).clamp(0, 100) as i32
                    } else {
                        let known: Vec<i32> = active_dl_list.iter().map(|d| d.percent).filter(|&p| p >= 0).collect();
                        if !known.is_empty() {
                            (known.iter().sum::<i32>() / known.len() as i32).clamp(0, 100)
                        } else {
                            -1
                        }
                    }
                };
                let download_done_count = st.downloads.iter().filter(|d| d.complete).count();
                let active_url = st
                    .tabs
                    .iter()
                    .find(|t| t.id == st.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_default();
                let active_host = url::Url::parse(&active_url)
                    .ok()
                    .and_then(|u| u.host_str().map(|h| h.to_lowercase()))
                    .unwrap_or_default();
                let active_dark = !active_host.is_empty()
                    && st.settings.force_dark_sites.iter().any(|d| d == &active_host);
                let active_volume = st
                    .tabs
                    .iter()
                    .find(|t| t.id == st.active_tab_id)
                    .map(|t| t.volume)
                    .unwrap_or(100);
                let active_speed = st
                    .tabs
                    .iter()
                    .find(|t| t.id == st.active_tab_id)
                    .map(|t| t.speed)
                    .unwrap_or(1.0);
                let active_zoom = st
                    .tabs
                    .iter()
                    .find(|t| t.id == st.active_tab_id)
                    .map(|t| t.zoom_pct)
                    .unwrap_or(100);
                let payload = serde_json::json!({
                    "active_id": st.active_tab_id,
                    "tabs": st.tabs,
                    "shields_enabled": st.settings.enable_adblock,
                    "show_bookmarks_bar": st.settings.show_bookmarks_bar,
                    "bookmarks": st.bookmarks,
                    "theme": st.settings.theme,
                    "custom_theme": st.settings.custom_theme,
                    "active_downloads": active_downloads,
                    "download_progress": download_progress,
                    "download_done_count": download_done_count,
                    "recent_downloads": st.downloads.iter().take(4).collect::<Vec<_>>(),
                    "active_dark": active_dark,
                    "active_volume": active_volume,
                    "active_speed": active_speed,
                    "active_zoom": active_zoom,
                    "ads_blocked": crate::stats::ads_blocked(),
                    "ram_mb": crate::stats::ram_mb(),
                    "game_mode": st.game_mode,
                    "sleeping_count": st.tabs.iter().filter(|t| t.sleeping).count(),
                    "has_update": st.update_info.is_some(),
                    "update_version": st.update_info.as_ref().map(|u| u.version.clone()),
                    "ui_sounds": {
                        "enabled": st.settings.ui_sounds_enabled,
                        "volume": st.settings.ui_sounds_volume,
                        "pack": st.settings.ui_sounds_pack,
                        "tab_open": st.settings.ui_sound_tab_open,
                        "tab_close": st.settings.ui_sound_tab_close,
                        "tab_switch": st.settings.ui_sound_tab_switch,
                        "click": st.settings.ui_sound_click,
                        "typing": st.settings.ui_sound_typing,
                    },
                });
                send_response(&mut stream, "200 OK", &payload.to_string());
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"state lock failed"}"#);
        }

        ("POST", "/api/tabs/new") => {
            let url = json_body
                .get("url")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let activate = json_body
                .get("activate")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            dispatch_ui(&state, UiCommand::NewTab { url, activate });
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/switch") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::SwitchTab { id });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
            } else {
                send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id"}"#);
            }
        }

        ("POST", "/api/tabs/close") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::CloseTab { id });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
            } else {
                send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id"}"#);
            }
        }

        ("POST", "/api/tabs/mute") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::ToggleMuteTab { id });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
            } else {
                send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id"}"#);
            }
        }

        ("POST", "/api/tabs/navigate") => {
            let raw = json_body
                .get("input")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !raw.is_empty() {
                let resolved = {
                    let st = state.lock().ok();
                    let engine = st
                        .as_ref()
                        .map(|s| s.settings.search_engine.clone())
                        .unwrap_or_else(|| "google".to_string());
                    let home = st
                        .as_ref()
                        .map(|s| swarm_home::home_http_url(s.port, &s.token))
                        .unwrap_or_default();
                    let u = resolve_input_to_url(raw, &engine);
                    if u.starts_with("swarm://multi") {
                        let c_part = u.split_once("?c=").map(|(_, rest)| format!("&c={rest}")).unwrap_or_default();
                        let (port, tok) = st.as_ref().map(|s| (s.port, s.token.clone())).unwrap_or((0, String::new()));
                        format!("http://127.0.0.1:{port}/multi?token={tok}{c_part}")
                    } else if u.starts_with("swarm://") {
                        home
                    } else {
                        u
                    }
                };
                dispatch_ui(&state, UiCommand::NavigateActive { url: resolved });
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/nav") => {
            let action = json_body
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let home_url = state
                .lock()
                .ok()
                .map(|s| swarm_home::home_http_url(s.port, &s.token))
                .unwrap_or_default();
            match action {
                "back" => dispatch_ui(&state, UiCommand::GoBack),
                "forward" => dispatch_ui(&state, UiCommand::GoForward),
                "reload" => dispatch_ui(&state, UiCommand::Reload),
                "home" => dispatch_ui(&state, UiCommand::NavigateActive { url: format!("{home_url}#home") }),
                "settings" => dispatch_ui(&state, UiCommand::NewTab { url: Some(format!("{home_url}#settings")), activate: true }),
                "updates" => dispatch_ui(&state, UiCommand::NewTab { url: Some(format!("{home_url}#updates")), activate: true }),
                "shields" => dispatch_ui(&state, UiCommand::NewTab { url: Some(format!("{home_url}#shields")), activate: true }),
                "downloads" => dispatch_ui(&state, UiCommand::NewTab { url: Some(format!("{home_url}#downloads")), activate: true }),
                "pip" => dispatch_ui(&state, UiCommand::TogglePiP),
                "zoom_reset" => dispatch_ui(&state, UiCommand::ZoomReset),
                "reopen_closed" => dispatch_ui(&state, UiCommand::ReopenClosedTab),
                _ => {}
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }


        ("POST", "/api/ram/trim") => {
            crate::stats::trim_swarm_working_sets();
            let mb = crate::stats::ram_mb();
            send_response(&mut stream, "200 OK", &format!(r#"{{"ok":true,"ram_mb":{mb}}}"#));
        }

        ("POST", "/api/tabs/sleep") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::SleepTab { id });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id"}"#);
        }

        ("POST", "/api/game_mode") => {
            dispatch_ui(&state, UiCommand::ToggleGameMode);
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/chrome/overlay") => {
            let extra = json_body
                .get("extra_height")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let rect = json_body.get("rect").and_then(|r| {
                let x = r.get("x")?.as_i64()? as i32;
                let y = r.get("y")?.as_i64()? as i32;
                let w = r.get("w")?.as_i64()? as i32;
                let h = r.get("h")?.as_i64()? as i32;
                Some((x, y, w, h))
            });
            win_host::set_chrome_overlay_rect(extra, rect);
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/suggest") => {
            let q = json_body
                .get("q")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let mut results: Vec<serde_json::Value> = Vec::new();
            let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

            if !q.is_empty() {
                if let Ok(st) = state.lock() {
                    for b in &st.bookmarks {
                        if results.len() >= 6 { break; }
                        if b.title.to_lowercase().contains(&q) || b.url.to_lowercase().contains(&q) {
                            if seen.insert(b.url.clone()) {
                                results.push(serde_json::json!({
                                    "kind": "bookmark",
                                    "title": b.title,
                                    "url": b.url,
                                }));
                            }
                        }
                    }
                    for h in st.history.entries.iter().rev().take(80) {
                        if results.len() >= 6 { break; }
                        if h.title.to_lowercase().contains(&q) || h.url.to_lowercase().contains(&q) {
                            if seen.insert(h.url.clone()) {
                                results.push(serde_json::json!({
                                    "kind": "history",
                                    "title": h.title,
                                    "url": h.url,
                                }));
                            }
                        }
                    }
                }
                const TOP_SITES: &[(&str, &str)] = &[
                    ("YouTube", "https://www.youtube.com/"),
                    ("Twitch", "https://www.twitch.tv/"),
                    ("Kick", "https://kick.com/"),
                    ("GitHub", "https://github.com/"),
                    ("Reddit", "https://www.reddit.com/"),
                    ("X (Twitter)", "https://x.com/"),
                    ("Google", "https://www.google.com/"),
                    ("Discord", "https://discord.com/app"),
                    ("Spotify", "https://open.spotify.com/"),
                    ("Netflix", "https://www.netflix.com/"),
                ];
                for (title, u) in TOP_SITES {
                    if results.len() >= 6 { break; }
                    if title.to_lowercase().contains(&q) || u.to_lowercase().contains(&q) {
                        if seen.insert((*u).to_string()) {
                            results.push(serde_json::json!({
                                "kind": "site",
                                "title": title,
                                "url": u,
                            }));
                        }
                    }
                }
            }
            let payload = serde_json::json!({ "suggestions": results });
            send_response(&mut stream, "200 OK", &payload.to_string());
        }

        ("POST", "/api/tabs/speed") => {
            if let Some(r) = json_body.get("rate").and_then(|v| v.as_f64()) {
                let clamped = r.clamp(0.25, 4.0);
                dispatch_ui(&state, UiCommand::SetActiveSpeed { rate: clamped });
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/pin") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::TogglePinTab { id });
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/duplicate") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::DuplicateTab { id });
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/close_others") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::CloseOtherTabs { id });
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/reorder") => {
            if let (Some(from_id), Some(to_id)) = (
                json_body.get("from_id").and_then(|v| v.as_u64()),
                json_body.get("to_id").and_then(|v| v.as_u64()),
            ) {
                dispatch_ui(&state, UiCommand::ReorderTab { from_id, to_id });
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/volume") => {
            let percent = json_body
                .get("percent")
                .and_then(|v| v.as_u64())
                .unwrap_or(100)
                .clamp(0, 300) as u32;
            dispatch_ui(&state, UiCommand::SetActiveVolume { percent });
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/dark_mode") => {
            dispatch_ui(&state, UiCommand::ToggleForceDark);
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/window/focus") => {
            win_host::bring_to_front();
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/system/default_browser") => {
            #[cfg(target_os = "windows")]
            {
                let _ = std::process::Command::new("cmd")
                    .args(["/C", "start", "", "ms-settings:defaultapps"])
                    .spawn();
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/reload") => {
            if let Some(id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::ReloadTab { id });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id"}"#);
        }

        ("POST", "/api/tabs/mute_others") => {
            if let Some(keep_id) = json_body.get("id").and_then(|v| v.as_u64()) {
                dispatch_ui(&state, UiCommand::MuteOtherTabs { keep_id });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id"}"#);
        }

        ("POST", "/api/downloads/clear") => {
            if let Ok(mut st) = state.lock() {
                st.downloads.retain(|d| d.in_progress && !d.complete && !d.canceled);
                save_downloads_history(&st.downloads);
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/downloads/open_file") => {
            let req_path = json_body
                .get("path")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            #[cfg(target_os = "windows")]
            {
                if let Some(fp) = req_path {
                    let norm = fp.replace('/', "\\");
                    let _ = std::process::Command::new("explorer")
                        .arg(norm)
                        .spawn();
                }
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/downloads/control") => {
            if let (Some(id), Some(action)) = (
                json_body.get("id").and_then(|v| v.as_u64()).map(|v| v as u32),
                json_body.get("action").and_then(|v| v.as_str()).map(|s| s.to_string()),
            ) {
                dispatch_ui(&state, UiCommand::DownloadControl { id, action });
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "400 Bad Request", r#"{"error":"missing id or action"}"#);
        }

        ("POST", "/api/downloads/open_folder") => {
            let req_path = json_body
                .get("path")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let dl_dir = state
                .lock()
                .ok()
                .map(|s| s.settings.download_dir.clone())
                .unwrap_or_else(|| ".".to_string());
            let _ = std::fs::create_dir_all(&dl_dir);
            #[cfg(target_os = "windows")]
            {
                if let Some(file_path) = req_path {
                    let norm = file_path.replace('/', "\\");
                    if std::path::Path::new(&norm).exists() {
                        let _ = std::process::Command::new("explorer.exe")
                            .arg(format!("/select,{norm}"))
                            .spawn();
                    } else {
                        let norm_dir = dl_dir.replace('/', "\\");
                        let _ = std::process::Command::new("explorer.exe").arg(&norm_dir).spawn();
                    }
                } else {
                    let norm_dir = dl_dir.replace('/', "\\");
                    let _ = std::process::Command::new("explorer.exe").arg(&norm_dir).spawn();
                }
            }
            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
        }

        ("POST", "/api/tabs/bookmark_active") => {
            if let Ok(mut st) = state.lock() {
                let active_id = st.active_tab_id;
                let active = st.tabs.iter().find(|t| t.id == active_id).cloned();
                if let Some(tab) = active {
                    if tab.url.starts_with("http://") || tab.url.starts_with("https://") {
                        if !tab.url.starts_with("http://127.0.0.1:") {
                            let clean_title: String = if tab.title.trim().is_empty() {
                                tab.url.clone()
                            } else {
                                tab.title.trim().chars().take(48).collect()
                            };
                            if !st.bookmarks.iter().any(|b| b.url == tab.url) {
                                st.bookmarks.push(BookmarkItem {
                                    id: Uuid::new_v4().to_string(),
                                    title: clean_title,
                                    url: tab.url,
                                });
                                save_bookmarks(&st.bookmarks);
                            }
                            send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                            return;
                        }
                    }
                }
            }
            send_response(&mut stream, "200 OK", r#"{"ok":false}"#);
        }

        ("GET", "/api/state") => {
            if let Ok(st) = state.lock() {
                let hist = st.history.entries.iter().take(60).cloned().collect::<Vec<_>>();
                let payload = StateResponse {
                    version: CURRENT_VERSION,
                    settings: &st.settings,
                    bookmarks: &st.bookmarks,
                    tiles: &st.tiles,
                    history: hist,
                    downloads: &st.downloads,
                    ads_blocked: crate::stats::ads_blocked(),
                    ram_mb: crate::stats::ram_mb(),
                    update_info: &st.update_info,
                    update_status: &st.update_status,
                };
                if let Ok(out) = serde_json::to_string(&payload) {
                    send_response(&mut stream, "200 OK", &out);
                    return;
                }
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"state lock failed"}"#);
        }

        ("POST", "/api/adblock/toggle") => {
            if let Ok(mut st) = state.lock() {
                let enabled = json_body
                    .get("enabled")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(!st.settings.enable_adblock);
                st.settings.enable_adblock = enabled;
                if let Ok(ab) = st.adblock.lock() {
                    ab.set_enabled(enabled);
                }
                let _ = save_settings(&st.settings);
                send_response(&mut stream, "200 OK", &format!(r#"{{"enabled":{enabled}}}"#));
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/adblock/whitelist") => {
            let domain = json_body
                .get("domain")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let action = json_body
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("add");
            if let Ok(mut st) = state.lock() {
                if !domain.is_empty() {
                    if action == "remove" {
                        st.settings.adblock_whitelist.retain(|d| d != &domain);
                    } else if !st.settings.adblock_whitelist.contains(&domain) {
                        st.settings.adblock_whitelist.push(domain);
                    }
                    if let Ok(ab) = st.adblock.lock() {
                        ab.set_whitelist(st.settings.adblock_whitelist.clone());
                    }
                    let _ = save_settings(&st.settings);
                }
                let out = serde_json::to_string(&st.settings.adblock_whitelist)
                    .unwrap_or_else(|_| "[]".to_string());
                send_response(&mut stream, "200 OK", &out);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/settings") => {
            if let Ok(mut st) = state.lock() {
                if let Some(v) = json_body.get("theme").and_then(|x| x.as_str()) {
                    st.settings.theme = v.to_string();
                }
                if let Some(v) = json_body.get("search_engine").and_then(|x| x.as_str()) {
                    st.settings.search_engine = v.to_string();
                }
                if let Some(v) = json_body.get("home_url").and_then(|x| x.as_str()) {
                    st.settings.home_url = v.trim().to_string();
                }
                if let Some(v) = json_body.get("show_xqc_hub").and_then(|x| x.as_bool()) {
                    st.settings.show_xqc_hub = v;
                }
                if let Some(v) = json_body.get("show_bookmarks_bar").and_then(|x| x.as_bool()) {
                    st.settings.show_bookmarks_bar = v;
                    win_host::set_chrome_height(if v {
                        win_host::CHROME_HEIGHT_WITH_BM
                    } else {
                        win_host::CHROME_HEIGHT_BASE
                    });
                }
                if let Some(v) = json_body.get("restore_session").and_then(|x| x.as_bool()) {
                    st.settings.restore_session = v;
                }
                if let Some(v) = json_body.get("gpu_backend").and_then(|x| x.as_str()) {
                    st.settings.gpu_backend = v.to_string();
                }
                if let Some(v) = json_body.get("renderer_process_limit").and_then(|x| x.as_u64()) {
                    st.settings.renderer_process_limit = (v as u8).clamp(2, 8);
                }
                if let Some(v) = json_body.get("js_heap_limit_mb").and_then(|x| x.as_u64()) {
                    st.settings.js_heap_limit_mb = (v as u32).clamp(256, 2048);
                }
                if let Some(v) = json_body.get("hardware_video_decode").and_then(|x| x.as_bool()) {
                    st.settings.hardware_video_decode = v;
                }
                if let Some(v) = json_body.get("enable_unpacked_extensions").and_then(|x| x.as_bool()) {
                    st.settings.enable_unpacked_extensions = v;
                }
                if let Some(v) = json_body.get("enable_seventv").and_then(|x| x.as_bool()) {
                    st.settings.enable_seventv = v;
                }
                if let Some(v) = json_body.get("enable_sponsorblock").and_then(|x| x.as_bool()) {
                    st.settings.enable_sponsorblock = v;
                }
                if let Some(v) = json_body.get("youtube_auto_max_quality").and_then(|x| x.as_bool()) {
                    st.settings.youtube_auto_max_quality = v;
                }
                if let Some(v) = json_body.get("enable_twitch_autoclaim").and_then(|x| x.as_bool()) {
                    st.settings.enable_twitch_autoclaim = v;
                }
                if let Some(v) = json_body.get("enable_cookie_dismisser").and_then(|x| x.as_bool()) {
                    st.settings.enable_cookie_dismisser = v;
                }
                if let Some(v) = json_body.get("strip_tracking_params").and_then(|x| x.as_bool()) {
                    st.settings.strip_tracking_params = v;
                }
                if let Some(v) = json_body.get("auto_check_updates").and_then(|x| x.as_bool()) {
                    st.settings.auto_check_updates = v;
                }
                if let Some(v) = json_body.get("update_repo").and_then(|x| x.as_str()) {
                    st.settings.update_repo = v.trim().to_string();
                }
                if let Some(v) = json_body.get("ui_sounds_enabled").and_then(|x| x.as_bool()) {
                    st.settings.ui_sounds_enabled = v;
                }
                if let Some(v) = json_body.get("ui_sounds_volume").and_then(|x| x.as_u64()) {
                    st.settings.ui_sounds_volume = (v as u8).min(100);
                }
                if let Some(v) = json_body.get("ui_sounds_pack").and_then(|x| x.as_str()) {
                    st.settings.ui_sounds_pack = v.trim().to_string();
                }
                if let Some(v) = json_body.get("ui_sound_tab_open").and_then(|x| x.as_bool()) {
                    st.settings.ui_sound_tab_open = v;
                }
                if let Some(v) = json_body.get("ui_sound_tab_close").and_then(|x| x.as_bool()) {
                    st.settings.ui_sound_tab_close = v;
                }
                if let Some(v) = json_body.get("ui_sound_tab_switch").and_then(|x| x.as_bool()) {
                    st.settings.ui_sound_tab_switch = v;
                }
                if let Some(v) = json_body.get("ui_sound_click").and_then(|x| x.as_bool()) {
                    st.settings.ui_sound_click = v;
                }
                if let Some(v) = json_body.get("ui_sound_typing").and_then(|x| x.as_bool()) {
                    st.settings.ui_sound_typing = v;
                }
                if let Some(ct) = json_body.get("custom_theme") {
                    if let Some(v) = ct.get("accent").and_then(|x| x.as_str()) {
                        st.settings.custom_theme.accent = v.trim().to_string();
                    }
                    if let Some(v) = ct.get("accent2").and_then(|x| x.as_str()) {
                        st.settings.custom_theme.accent2 = v.trim().to_string();
                    }
                    if let Some(v) = ct.get("bar").and_then(|x| x.as_str()) {
                        st.settings.custom_theme.bar = v.trim().to_string();
                    }
                    if let Some(v) = ct.get("bg").and_then(|x| x.as_str()) {
                        st.settings.custom_theme.bg = v.trim().to_string();
                    }
                    if let Some(v) = ct.get("text").and_then(|x| x.as_str()) {
                        st.settings.custom_theme.text = v.trim().to_string();
                    }
                    if let Some(v) = ct.get("bg_url").and_then(|x| x.as_str()) {
                        st.settings.custom_theme.bg_url = v.trim().to_string();
                    }
                    if let Some(v) = ct.get("bg_opacity").and_then(|x| x.as_u64()) {
                        st.settings.custom_theme.bg_opacity = (v as u8).min(100);
                    }
                    if let Some(v) = ct.get("bg_blur").and_then(|x| x.as_u64()) {
                        st.settings.custom_theme.bg_blur = (v as u8).min(20);
                    }
                }
                if let Some(v) = json_body.get("enable_adblock").and_then(|x| x.as_bool()) {
                    st.settings.enable_adblock = v;
                    if let Ok(ab) = st.adblock.lock() {
                        ab.set_enabled(v);
                    }
                }
                let _ = save_settings(&st.settings);
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/bookmarks/add") => {
            let title = json_body.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
            let url = json_body.get("url").and_then(|v| v.as_str()).unwrap_or("").trim();
            if let Ok(mut st) = state.lock() {
                if !url.is_empty() {
                    let full = if url.starts_with("http://") || url.starts_with("https://") {
                        url.to_string()
                    } else {
                        format!("https://{url}")
                    };
                    let clean_title = if title.is_empty() {
                        full.clone()
                    } else {
                        title.chars().take(48).collect()
                    };
                    st.bookmarks.push(BookmarkItem {
                        id: Uuid::new_v4().to_string(),
                        title: clean_title,
                        url: full,
                    });
                    save_bookmarks(&st.bookmarks);
                }
                let out = serde_json::to_string(&st.bookmarks).unwrap_or_else(|_| "[]".to_string());
                send_response(&mut stream, "200 OK", &out);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/bookmarks/remove") => {
            let id = json_body.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if let Ok(mut st) = state.lock() {
                remove_bookmark(&mut st.bookmarks, id);
                let out = serde_json::to_string(&st.bookmarks).unwrap_or_else(|_| "[]".to_string());
                send_response(&mut stream, "200 OK", &out);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/tiles/add") => {
            let title = json_body.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let url = json_body.get("url").and_then(|v| v.as_str()).unwrap_or("");
            if let Ok(mut st) = state.lock() {
                add_tile(&mut st.tiles, title, url);
                let out = serde_json::to_string(&st.tiles).unwrap_or_else(|_| "[]".to_string());
                send_response(&mut stream, "200 OK", &out);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/tiles/remove") => {
            let id = json_body.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if let Ok(mut st) = state.lock() {
                remove_tile(&mut st.tiles, id);
                let out = serde_json::to_string(&st.tiles).unwrap_or_else(|_| "[]".to_string());
                send_response(&mut stream, "200 OK", &out);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/history/clear") => {
            if let Ok(mut st) = state.lock() {
                st.history.clear();
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/history/delete") => {
            let id = json_body.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if let Ok(mut st) = state.lock() {
                st.history.delete(id);
                send_response(&mut stream, "200 OK", r#"{"ok":true}"#);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("POST", "/api/update/check") => {
            let repo = state
                .lock()
                .map(|s| s.settings.update_repo.clone())
                .unwrap_or_default();
            let result = check_github_release(&repo);
            if let Ok(mut st) = state.lock() {
                match &result {
                    Ok(Some(info)) => {
                        st.update_status = format!("Update available: v{}", info.version);
                        st.update_info = Some(info.clone());
                    }
                    Ok(None) => {
                        st.update_status = format!("Up to date (v{CURRENT_VERSION})");
                        st.update_info = None;
                    }
                    Err(e) => {
                        st.update_status = e.clone();
                    }
                }
                let resp = serde_json::json!({
                    "version": CURRENT_VERSION,
                    "update_info": st.update_info,
                    "status": st.update_status
                });
                send_response(&mut stream, "200 OK", &resp.to_string());
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"failed"}"#);
        }

        ("GET", "/api/update/progress") => {
            let prog = get_progress();
            let json = serde_json::to_string(&prog).unwrap_or_else(|_| "{}".to_string());
            send_response(&mut stream, "200 OK", &json);
        }

        ("POST", "/api/update/install") => {
            let info_opt = state.lock().ok().and_then(|s| s.update_info.clone());
            let Some(info) = info_opt else {
                send_response(&mut stream, "400 Bad Request", r#"{"error":"No update available. Click Check now first."}"#);
                return;
            };
            let cur_stage = get_progress().stage;
            if cur_stage == "downloading" || cur_stage == "applying" || cur_stage == "restarting" {
                send_response(&mut stream, "200 OK", r#"{"ok":true,"already_running":true}"#);
                return;
            }
            let use_fast = info.fast_download_url.is_some();
            let mode = if use_fast { "fast" } else { "installer" };
            let url = info.fast_download_url.clone().unwrap_or_else(|| info.download_url.clone());
            let ver = info.version.clone();
            if let Ok(mut st) = state.lock() {
                st.update_status = format!("Downloading v{ver}...");
            }
            set_progress("downloading", 0, 0, 0, mode, &format!("Starting download for v{ver}..."));
            send_response(
                &mut stream,
                "200 OK",
                &serde_json::json!({ "ok": true, "mode": mode, "version": ver }).to_string(),
            );
            let st_clone = state.clone();
            thread::spawn(move || {
                let fname = if use_fast { "Swarm-FastUpdate.exe" } else { "Swarm-Update.exe" };
                match download_with_progress(&url, fname, mode, &ver) {
                    Ok(path) => {
                        let apply_res = if use_fast {
                            apply_fast_binary_update(&path)
                        } else {
                            launch_installer_and_replace(&path)
                        };
                        match apply_res {
                            Ok(()) => {
                                set_progress("restarting", 100, 100, 0, mode, &format!("Restarting into Swarm v{ver}..."));
                                if let Ok(mut st) = st_clone.lock() {
                                    st.update_status = format!("Restarting into v{ver}...");
                                }
                                thread::sleep(std::time::Duration::from_millis(650));
                                std::process::exit(0);
                            }
                            Err(e) => {
                                set_progress("error", 0, 0, 0, mode, &e);
                                if let Ok(mut st) = st_clone.lock() {
                                    st.update_status = e;
                                }
                            }
                        }
                    }
                    Err(e) => {
                        set_progress("error", 0, 0, 0, mode, &e);
                        if let Ok(mut st) = st_clone.lock() {
                            st.update_status = e;
                        }
                    }
                }
            });
        }

        _ => {
            send_response(&mut stream, "404 Not Found", r#"{"error":"not found"}"#);
        }
    }
}

pub fn create_shared_state(
    settings: BrowserSettings,
    adblock: Arc<Mutex<AdblockEngine>>,
) -> SharedAppState {
    Arc::new(Mutex::new(AppState {
        settings,
        adblock,
        bookmarks: load_bookmarks(),
        tiles: load_tiles(),
        history: HistoryStore::load(),
        downloads: load_downloads_history(),
        closed_tabs: Vec::new(),
        update_info: None,
        update_status: format!("Current version: v{CURRENT_VERSION}"),
        token: Uuid::new_v4().to_string(),
        port: 0,
        tabs: Vec::new(),
        active_tab_id: 0,
        game_mode: false,
        next_tab_id: 1,
        ui_dispatch: None,
    }))
}
