#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock_engine;
mod bookmarks;
mod downloads;
mod extensions;
mod gpu_config;
mod history;
mod newtab_tiles;
mod privacy;
mod session;
mod settings;
mod updater;

use adblock_engine::AdblockEngine;
use downloads::DownloadManager;
use history::HistoryStore;
use serde::{Deserialize, Serialize};
use serde_json::json;
use settings::{load_settings, resolve_input_to_url, save_settings, BrowserSettings};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize, PhysicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Fullscreen, Window, WindowBuilder};
use uuid::Uuid;
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{NewWindowResponse, Rect, WebContext, WebView, WebViewBuilder};

#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;

const CHROME_BASE_HEIGHT: f64 = 82.0;
const BOOKMARKS_BAR_HEIGHT: f64 = 30.0;

const COMPACT_BASE_HEIGHT: f64 = 44.0;

fn chrome_height(show_bookmarks: bool, compact_ui: bool) -> f64 {
    let base = if compact_ui { COMPACT_BASE_HEIGHT } else { CHROME_BASE_HEIGHT };
    if show_bookmarks { base + BOOKMARKS_BAR_HEIGHT } else { base }
}

fn host_from_url(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_lowercase()))
        .unwrap_or_default()
}

fn is_keep_alive_url(url: &str, sites: &[String]) -> bool {
    let lower = url.to_lowercase();
    sites.iter().any(|site| {
        let k = site.trim().to_lowercase();
        !k.is_empty() && lower.contains(&k)
    })
}
const SWARM_ICON_RGBA: &[u8] = include_bytes!("../assets/swarm_icon.rgba");

const STYLES_CSS: &str = include_str!("../ui/styles.css");
const SHELL_HTML: &str = include_str!("../ui/shell.html");
const NEWTAB_HTML: &str = include_str!("../ui/newtab.html");
const DOWNLOADS_HTML: &str = include_str!("../ui/downloads.html");
const HISTORY_HTML: &str = include_str!("../ui/history.html");
const SETTINGS_HTML: &str = include_str!("../ui/settings.html");

#[derive(Debug)]
enum UserEvent {
    NewTab(Option<String>),
    CloseTab(String),
    SwitchTab(String),
    Navigate(String),
    Back,
    Forward,
    Reload,
    UrlChanged(String, String),
    TitleChanged(String, String),
    OpenInternal(String),
    // Downloads IPC
    StartDirectDownload(String),
    CancelDownload(String),
    RemoveDownload(String),
    OpenDownloadFile(String),
    RevealDownloadFile(String),
    ClearCompletedDownloads,
    RefreshDownloadsPage,
    // History IPC
    DeleteHistoryItem(String),
    ClearHistory,
    RefreshHistoryPage,
    // Settings IPC
    SaveSettings(BrowserSettings),
    UpdateFilterList,
    FilterListFetched(String, String),
    FilterListError(String),
    AdBlocked(u64),
    SetFullscreen(bool),
    TabAudio(String, bool),
    ToggleMute(String),
    FindInPage(String, bool),
    ToggleBookmark,
    RemoveBookmark(String),
    ToggleBookmarksBar,
    ReopenClosedTab,
    ReorderTabs(String, String),
    SetTabVolume(String, u16),
    ZoomActive(String),
    QuerySuggestions(String),
    OmniboxDropdown(bool),
    ShieldDropdown(bool),
    ToggleSiteShield(String),
    ClearBrowsingData { history: bool, downloads: bool, site_data: bool },
    GetTiles,
    AddTile { title: String, url: String },
    RemoveTile(String),
    OpenExtensionsFolder,
    CheckForUpdates(bool),
    UpdateAvailable(updater::UpdateInfo),
    UpdateUpToDate(bool),
    UpdateError(String, bool),
    InstallUpdate,
    UpdateReadyToRun(std::path::PathBuf),
    // Background housekeeping
    #[allow(dead_code)]
    WarmStandby,
    CheckTabSleep,
}

#[derive(Serialize, Clone)]
struct TabSummary {
    id: String,
    title: String,
    url: String,
    active: bool,
    sleeping: bool,
    muted: bool,
    audio_playing: bool,
    volume: u16,
}

struct Tab {
    id: String,
    title: String,
    url: String,
    webview: Option<WebView>,
    last_active: Instant,
    muted: bool,
    audio_playing: bool,
    volume: u16,
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum IpcMsg {
    NewTab { url: Option<String> },
    CloseTab { id: String },
    SwitchTab { id: String },
    Navigate { input: String },
    Back,
    Forward,
    Reload,
    OpenPage { page: String },
    StartDownload { url: String },
    CancelDownload { id: String },
    RemoveDownload { id: String },
    OpenDownload { id: String },
    RevealDownload { id: String },
    ClearDownloads,
    GetDownloads,
    GetHistory,
    DeleteHistory { id: String },
    ClearHistory,
    GetSettings,
    SaveSettings { settings: BrowserSettings },
    UpdateFilters,
    AdBlocked { count: u64 },
    SetFullscreen { enabled: bool },
    TabAudio { id: String, playing: bool },
    ToggleMute { id: String },
    FindInPage { query: String, backwards: bool },
    UrlChanged { id: String, url: String },
    ToggleBookmark,
    RemoveBookmark { id: String },
    ToggleBookmarksBar,
    ReopenClosedTab,
    ReorderTabs { from_id: String, to_id: String },
    SetTabVolume { id: String, volume: u16 },
    ZoomActive { action: String },
    QuerySuggestions { query: String },
    OmniboxDropdown { open: bool },
    ShieldDropdown { open: bool },
    ToggleSiteShield { host: String },
    ClearBrowsingData { history: bool, downloads: bool, site_data: bool },
    GetTiles,
    AddTile { title: String, url: String },
    RemoveTile { id: String },
    OpenExtensions,
    CheckUpdates,
    InstallUpdate,
}

static CACHED_SHELL: OnceLock<String> = OnceLock::new();
static CACHED_NEWTAB: OnceLock<String> = OnceLock::new();
static CACHED_DOWNLOADS: OnceLock<String> = OnceLock::new();
static CACHED_HISTORY: OnceLock<String> = OnceLock::new();

fn internal_page_html(target: &str) -> Option<String> {
    if target.starts_with("swarm://newtab") {
        let tiles_json = serde_json::to_string(&newtab_tiles::load_tiles()).unwrap_or_else(|_| "[]".into());
        let theme_json = serde_json::to_string(&load_settings().theme).unwrap_or_else(|_| "\"indigo\"".to_string());
        let html = NEWTAB_HTML
            .replace("/*__VOLT_CSS__*/", STYLES_CSS)
            .replace("/*__SWARM_INITIAL_TILES__*/[]", &tiles_json)
            .replace("/*__SWARM_THEME__*/\"indigo\"", &theme_json);
        Some(html)
    } else if target.starts_with("swarm://downloads") {
        Some(CACHED_DOWNLOADS.get_or_init(|| DOWNLOADS_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).clone())
    } else if target.starts_with("swarm://history") {
        Some(CACHED_HISTORY.get_or_init(|| HISTORY_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).clone())
    } else if target.starts_with("swarm://settings") {
        let init_payload = json!({
            "settings": load_settings(),
            "extensions": extensions::list_extension_names(),
            "configPath": settings::settings_path().to_string_lossy().to_string(),
            "currentVersion": updater::CURRENT_VERSION,
        });
        Some(
            SETTINGS_HTML
                .replace("/*__VOLT_CSS__*/", STYLES_CSS)
                .replace("/*__VOLT_INITIAL_SETTINGS__*/null", &init_payload.to_string()),
        )
    } else {
        None
    }
}

fn serve_swarm_protocol(uri: &str) -> Response<std::borrow::Cow<'static, [u8]>> {
    let path = uri
        .strip_prefix("swarm://")
        .or_else(|| uri.strip_prefix("http://swarm.localhost/"))
        .or_else(|| uri.strip_prefix("https://swarm.localhost/"))
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .trim_start_matches('/')
        .trim_end_matches('/');

    let (mime, body): (&str, Vec<u8>) = match path {
        "styles.css" => ("text/css; charset=utf-8", STYLES_CSS.as_bytes().to_vec()),
        "shell" | "shell.html" => ("text/html; charset=utf-8", CACHED_SHELL.get_or_init(|| SHELL_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).as_bytes().to_vec()),
        "downloads" | "downloads.html" => ("text/html; charset=utf-8", CACHED_DOWNLOADS.get_or_init(|| DOWNLOADS_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).as_bytes().to_vec()),
        "history" | "history.html" => ("text/html; charset=utf-8", CACHED_HISTORY.get_or_init(|| HISTORY_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).as_bytes().to_vec()),
        "settings" | "settings.html" => {
            let init_payload = json!({
                "settings": load_settings(),
                "extensions": extensions::list_extension_names(),
                "configPath": settings::settings_path().to_string_lossy().to_string(),
            });
            let html = SETTINGS_HTML
                .replace("/*__VOLT_CSS__*/", STYLES_CSS)
                .replace("/*__VOLT_INITIAL_SETTINGS__*/null", &init_payload.to_string());
            ("text/html; charset=utf-8", html.into_bytes())
        },
        _ => ("text/html; charset=utf-8", CACHED_NEWTAB.get_or_init(|| NEWTAB_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).as_bytes().to_vec()),
    };

    Response::builder()
        .header(CONTENT_TYPE, mime)
        .body(std::borrow::Cow::Owned(body))
        .unwrap()
}

fn compute_rects(window: &Window, is_fullscreen: bool, show_bookmarks: bool, compact_ui: bool) -> (Rect, Rect) {
    let scale = window.scale_factor();
    let size: PhysicalSize<u32> = window.inner_size();
    let w = (size.width as f64 / scale).max(320.0);
    let h = (size.height as f64 / scale).max(200.0);
    let ch = chrome_height(show_bookmarks, compact_ui);
    let top = if is_fullscreen { 0.0 } else { ch };

    let chrome_rect = Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(w, ch).into(),
    };
    let content_rect = Rect {
        position: LogicalPosition::new(0.0, top).into(),
        size: LogicalSize::new(w, (h - top).max(100.0)).into(),
    };
    (chrome_rect, content_rect)
}

fn build_tab_webview(
    window: &Window,
    context: &mut WebContext,
    tab_id: &str,
    url: &str,
    content_rect: Rect,
    settings: &BrowserSettings,
    adblock: &AdblockEngine,
    downloads: &DownloadManager,
    proxy: EventLoopProxy<UserEvent>,
) -> WebView {
    let id_title = tab_id.to_string();
    let proxy_title = proxy.clone();
    let id_nav = tab_id.to_string();
    let proxy_nav = proxy.clone();
    let proxy_ipc = proxy.clone();
    let adblock_nav = adblock.clone();
    let seventv_enabled = settings.enable_seventv;
    let dl_mgr_start = downloads.clone();
    let dl_mgr_done = downloads.clone();
    let dl_dir = settings.download_dir.clone();
    let proxy_dl = proxy.clone();
    let proxy_dl_done = proxy.clone();
    let proxy_new_win = proxy.clone();
    let adblock_popup = adblock.clone();
    let proxy_popup_blk = proxy.clone();

    let mut builder = WebViewBuilder::new_with_web_context(context)
        .with_bounds(content_rect)
        .with_background_color((15, 18, 26, 255));
    if let Some(html) = internal_page_html(url) {
        builder = builder.with_html(html);
    } else {
        builder = builder.with_url(url);
    }
    builder = builder
        .with_custom_protocol("swarm".into(), |_id, req| serve_swarm_protocol(&req.uri().to_string()))
        .with_document_title_changed_handler(move |title| {
            let _ = proxy_title.send_event(UserEvent::TitleChanged(id_title.clone(), title));
        })
        .with_navigation_handler(move |nav_url| {
            if adblock_nav.is_enabled() && !adblock_nav.is_whitelisted(&nav_url) && adblock_nav.should_block(&nav_url, &nav_url, "document") {
                return false;
            }
            let _ = proxy_nav.send_event(UserEvent::UrlChanged(id_nav.clone(), nav_url));
            true
        })
        .with_new_window_req_handler(move |new_url, _features| {
            if !new_url.is_empty() {
                if adblock_popup.is_enabled() && !adblock_popup.is_whitelisted(&new_url) && adblock_popup.should_block(&new_url, &new_url, "document") {
                    let _ = proxy_popup_blk.send_event(UserEvent::AdBlocked(1));
                    return NewWindowResponse::Deny;
                }
                let _ = proxy_new_win.send_event(UserEvent::NewTab(Some(new_url)));
            }
            NewWindowResponse::Deny
        })
        .with_download_started_handler(move |dl_url, dest| {
            let filename = dest
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "download".into());
            let target = std::path::PathBuf::from(&dl_dir).join(filename);
            *dest = target.clone();
            dl_mgr_start.register_webview_download(&dl_url, &target);
            let _ = proxy_dl.send_event(UserEvent::RefreshDownloadsPage);
            true
        })
        .with_download_completed_handler(move |dl_url, path, success| {
            dl_mgr_done.finish_webview_download(&dl_url, path, success);
            let _ = proxy_dl_done.send_event(UserEvent::RefreshDownloadsPage);
        })
        .with_ipc_handler(move |req| {
            handle_ipc(req.body(), &proxy_ipc);
        });

    let tab_id_for_js = tab_id.to_string();
    let keep_alive_json = serde_json::to_string(&settings.keep_alive_sites).unwrap_or_else(|_| "[]".to_string());
    let anti_throttle = settings.disable_background_throttling;
    builder = builder.with_initialization_script(&format!(
        r#"(() => {{
  if (location.protocol !== 'http:' && location.protocol !== 'https:') return;
  const TAB_ID = {tab_id_json};
  const KEEP_ALIVE_SITES = {keep_alive_json};
  const ANTI_THROTTLE = {anti_throttle};
  const host = (location.hostname || '').toLowerCase();
  const isProtected = ANTI_THROTTLE && KEEP_ALIVE_SITES.some(s => {{
    const k = String(s || '').trim().toLowerCase();
    return k && (host === k || host.endsWith('.' + k) || host.includes(k));
  }});
  if (isProtected) {{
    try {{
      Object.defineProperty(document, 'hidden', {{ get: () => false, configurable: true }});
      Object.defineProperty(document, 'visibilityState', {{ get: () => 'visible', configurable: true }});
      const blockVis = (e) => e.stopImmediatePropagation();
      document.addEventListener('visibilitychange', blockVis, true);
      window.addEventListener('visibilitychange', blockVis, true);
    }} catch (_) {{}}
  }}
  let lastUrl = location.href;
  const notifyUrl = () => {{
    const cur = location.href;
    if (cur && cur !== lastUrl && (cur.startsWith('http://') || cur.startsWith('https://'))) {{
      lastUrl = cur;
      try {{
        window.ipc && window.ipc.postMessage(JSON.stringify({{ cmd: 'url_changed', id: TAB_ID, url: cur }}));
      }} catch (_) {{}}
    }}
  }};
  const isAuthSite = host.includes('x.com') || host.includes('twitter.com')
    || host.includes('accounts.google.com') || host.includes('appleid.apple.com')
    || host.includes('login.live.com');
  if (!isAuthSite) {{
    const origPush = history.pushState;
    history.pushState = function() {{
      const res = origPush.apply(this, arguments);
      setTimeout(notifyUrl, 0);
      return res;
    }};
    const origReplace = history.replaceState;
    history.replaceState = function() {{
      const res = origReplace.apply(this, arguments);
      setTimeout(notifyUrl, 0);
      return res;
    }};
  }}
  window.addEventListener('popstate', notifyUrl);
  window.addEventListener('hashchange', notifyUrl);
  document.addEventListener('fullscreenchange', () => {{
    try {{
      window.ipc && window.ipc.postMessage(JSON.stringify({{ cmd: 'set_fullscreen', enabled: !!document.fullscreenElement }}));
    }} catch (_) {{}}
  }});
  let swarmMuted = false;
  let lastPlaying = false;
  const applyMute = () => {{
    document.querySelectorAll('audio, video').forEach(m => {{
      if (m.muted !== swarmMuted) m.muted = swarmMuted;
    }});
  }};
  window.__swarmSetMuted = (muted) => {{
    swarmMuted = !!muted;
    applyMute();
  }};
  let audioCtx = null;
  const gainNodes = new WeakMap();
  window.__swarmSetVolume = (pct) => {{
    const gainVal = Math.max(0, Math.min(2.5, Number(pct || 100) / 100));
    document.querySelectorAll('audio, video').forEach(m => {{
      try {{
        if (!audioCtx) audioCtx = new (window.AudioContext || window.webkitAudioContext)();
        if (audioCtx.state === 'suspended') audioCtx.resume();
        let g = gainNodes.get(m);
        if (!g) {{
          const src = audioCtx.createMediaElementSource(m);
          g = audioCtx.createGain();
          src.connect(g);
          g.connect(audioCtx.destination);
          gainNodes.set(m, g);
        }}
        g.gain.value = gainVal;
      }} catch (_) {{}}
    }});
  }};
  const checkAudio = () => {{
    notifyUrl();
    const playing = Array.from(document.querySelectorAll('audio, video')).some(m => !m.paused && !m.ended && m.readyState > 2);
    if (playing !== lastPlaying) {{
      lastPlaying = playing;
      try {{
        window.ipc && window.ipc.postMessage(JSON.stringify({{ cmd: 'tab_audio', id: TAB_ID, playing }}));
      }} catch (_) {{}}
    }}
    if (swarmMuted) applyMute();
  }};
  setInterval(checkAudio, 2000);
  document.addEventListener('play', checkAudio, true);
  document.addEventListener('pause', checkAudio, true);
}})();"#,
        tab_id_json = serde_json::to_string(&tab_id_for_js).unwrap_or_else(|_| "\"\"".to_string()),
        keep_alive_json = keep_alive_json,
        anti_throttle = if anti_throttle { "true" } else { "false" }
    ));

    if adblock.is_enabled() {
        let script = adblock.cached_page_script();
        builder = builder.with_initialization_script(&script);
    }
    if seventv_enabled {
        builder = builder.with_initialization_script(extensions::SEVENTV_SCRIPT);
    }
    if settings.enable_sponsorblock {
        builder = builder.with_initialization_script(privacy::SPONSORBLOCK_SCRIPT);
    }
    if settings.enable_twitch_autoclaim {
        builder = builder.with_initialization_script(privacy::TWITCH_AUTOCLAIM_SCRIPT);
    }
    if settings.enable_cookie_dismisser {
        builder = builder.with_initialization_script(privacy::COOKIE_DISMISSER_SCRIPT);
    }

    #[cfg(target_os = "windows")]
    {
        let args = gpu_config::build_webview2_args(settings);
        builder = builder
            .with_additional_browser_args(&args)
            .with_browser_extensions_enabled(settings.enable_unpacked_extensions);
    }

    builder.build_as_child(window).expect("Failed to create tab webview")
}

fn handle_ipc(raw: &str, proxy: &EventLoopProxy<UserEvent>) {
    let Ok(msg) = serde_json::from_str::<IpcMsg>(raw) else {
        return;
    };
    let _ = match msg {
        IpcMsg::NewTab { url } => proxy.send_event(UserEvent::NewTab(url)),
        IpcMsg::CloseTab { id } => proxy.send_event(UserEvent::CloseTab(id)),
        IpcMsg::SwitchTab { id } => proxy.send_event(UserEvent::SwitchTab(id)),
        IpcMsg::Navigate { input } => proxy.send_event(UserEvent::Navigate(input)),
        IpcMsg::Back => proxy.send_event(UserEvent::Back),
        IpcMsg::Forward => proxy.send_event(UserEvent::Forward),
        IpcMsg::Reload => proxy.send_event(UserEvent::Reload),
        IpcMsg::OpenPage { page } => proxy.send_event(UserEvent::OpenInternal(page)),
        IpcMsg::StartDownload { url } => proxy.send_event(UserEvent::StartDirectDownload(url)),
        IpcMsg::CancelDownload { id } => proxy.send_event(UserEvent::CancelDownload(id)),
        IpcMsg::RemoveDownload { id } => proxy.send_event(UserEvent::RemoveDownload(id)),
        IpcMsg::OpenDownload { id } => proxy.send_event(UserEvent::OpenDownloadFile(id)),
        IpcMsg::RevealDownload { id } => proxy.send_event(UserEvent::RevealDownloadFile(id)),
        IpcMsg::ClearDownloads => proxy.send_event(UserEvent::ClearCompletedDownloads),
        IpcMsg::GetDownloads => proxy.send_event(UserEvent::RefreshDownloadsPage),
        IpcMsg::GetHistory => proxy.send_event(UserEvent::RefreshHistoryPage),
        IpcMsg::DeleteHistory { id } => proxy.send_event(UserEvent::DeleteHistoryItem(id)),
        IpcMsg::ClearHistory => proxy.send_event(UserEvent::ClearHistory),
        IpcMsg::GetSettings => proxy.send_event(UserEvent::OpenInternal("__sync_settings__".into())),
        IpcMsg::SaveSettings { settings } => proxy.send_event(UserEvent::SaveSettings(settings)),
        IpcMsg::UpdateFilters => proxy.send_event(UserEvent::UpdateFilterList),
        IpcMsg::AdBlocked { count } => proxy.send_event(UserEvent::AdBlocked(count)),
        IpcMsg::SetFullscreen { enabled } => proxy.send_event(UserEvent::SetFullscreen(enabled)),
        IpcMsg::TabAudio { id, playing } => proxy.send_event(UserEvent::TabAudio(id, playing)),
        IpcMsg::ToggleMute { id } => proxy.send_event(UserEvent::ToggleMute(id)),
        IpcMsg::FindInPage { query, backwards } => proxy.send_event(UserEvent::FindInPage(query, backwards)),
        IpcMsg::UrlChanged { id, url } => proxy.send_event(UserEvent::UrlChanged(id, url)),
        IpcMsg::ToggleBookmark => proxy.send_event(UserEvent::ToggleBookmark),
        IpcMsg::RemoveBookmark { id } => proxy.send_event(UserEvent::RemoveBookmark(id)),
        IpcMsg::ToggleBookmarksBar => proxy.send_event(UserEvent::ToggleBookmarksBar),
        IpcMsg::ReopenClosedTab => proxy.send_event(UserEvent::ReopenClosedTab),
        IpcMsg::ReorderTabs { from_id, to_id } => proxy.send_event(UserEvent::ReorderTabs(from_id, to_id)),
        IpcMsg::SetTabVolume { id, volume } => proxy.send_event(UserEvent::SetTabVolume(id, volume)),
        IpcMsg::ZoomActive { action } => proxy.send_event(UserEvent::ZoomActive(action)),
        IpcMsg::QuerySuggestions { query } => proxy.send_event(UserEvent::QuerySuggestions(query)),
        IpcMsg::OmniboxDropdown { open } => proxy.send_event(UserEvent::OmniboxDropdown(open)),
        IpcMsg::ShieldDropdown { open } => proxy.send_event(UserEvent::ShieldDropdown(open)),
        IpcMsg::ToggleSiteShield { host } => proxy.send_event(UserEvent::ToggleSiteShield(host)),
        IpcMsg::ClearBrowsingData { history, downloads, site_data } => proxy.send_event(UserEvent::ClearBrowsingData { history, downloads, site_data }),
        IpcMsg::GetTiles => proxy.send_event(UserEvent::GetTiles),
        IpcMsg::AddTile { title, url } => proxy.send_event(UserEvent::AddTile { title, url }),
        IpcMsg::RemoveTile { id } => proxy.send_event(UserEvent::RemoveTile(id)),
        IpcMsg::OpenExtensions => proxy.send_event(UserEvent::OpenExtensionsFolder),
        IpcMsg::CheckUpdates => proxy.send_event(UserEvent::CheckForUpdates(true)),
        IpcMsg::InstallUpdate => proxy.send_event(UserEvent::InstallUpdate),
    };
}

fn is_swarm_page(url: &str, page: &str) -> bool {
    url.starts_with(&format!("swarm://{page}"))
        || url.starts_with(&format!("http://swarm.localhost/{page}"))
        || url.starts_with(&format!("https://swarm.localhost/{page}"))
        || url.starts_with(&format!("http://swarm.{page}"))
        || url.starts_with(&format!("https://swarm.{page}"))
}

fn push_shell_state(
    chrome: &WebView,
    tabs: &[Tab],
    active_id: &str,
    adblock: &AdblockEngine,
    adblock_enabled: bool,
    update_ver: Option<&str>,
    downloads: &DownloadManager,
    bookmarks: &[bookmarks::BookmarkItem],
    show_bookmarks_bar: bool,
    compact_ui: bool,
    theme: &str,
) {
    let summaries: Vec<TabSummary> = tabs
        .iter()
        .map(|t| TabSummary {
            id: t.id.clone(),
            title: t.title.clone(),
            url: t.url.clone(),
            active: t.id == active_id,
            sleeping: t.webview.is_none(),
            muted: t.muted,
            audio_playing: t.audio_playing,
            volume: t.volume,
        })
        .collect();
    let (active_dl, dl_progress) = downloads.active_stats();
    let payload = json!({
        "tabs": summaries,
        "blockedCount": adblock.blocked_total(),
        "adblockEnabled": adblock_enabled,
        "adblockWhitelist": adblock.whitelist(),
        "adblockRuleCount": adblock.rule_count(),
        "updateVersion": update_ver,
        "activeDownloads": active_dl,
        "downloadProgress": dl_progress,
        "bookmarks": bookmarks,
        "showBookmarksBar": show_bookmarks_bar,
        "compactUi": compact_ui,
        "theme": theme,
    });
    let js = format!("window.__voltUpdateState && window.__voltUpdateState({payload});");
    let _ = chrome.evaluate_script(&js);
}

fn push_downloads_state(tabs: &[Tab], downloads: &DownloadManager) {
    let items = downloads.snapshot();
    let payload = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
    let js = format!("window.__voltRenderDownloads && window.__voltRenderDownloads({payload});");
    for tab in tabs {
        if is_swarm_page(&tab.url, "downloads") {
            if let Some(wv) = &tab.webview {
                let _ = wv.evaluate_script(&js);
            }
        }
    }
}

fn push_tiles_state(tabs: &[Tab], tiles: &[newtab_tiles::QuickTile], theme: &str) {
    let tiles_json = serde_json::to_string(tiles).unwrap_or_else(|_| "[]".into());
    let theme_json = serde_json::to_string(theme).unwrap_or_else(|_| "\"indigo\"".to_string());
    let js = format!("window.__swarmRenderTiles && window.__swarmRenderTiles({tiles_json}, {theme_json});");
    for tab in tabs {
        if is_swarm_page(&tab.url, "newtab") {
            if let Some(wv) = &tab.webview {
                let _ = wv.evaluate_script(&js);
            }
        }
    }
}

fn push_history_state(tabs: &[Tab], history: &HistoryStore) {
    let payload = serde_json::to_string(&history.entries).unwrap_or_else(|_| "[]".into());
    let js = format!("window.__voltRenderHistory && window.__voltRenderHistory({payload});");
    for tab in tabs {
        if is_swarm_page(&tab.url, "history") {
            if let Some(wv) = &tab.webview {
                let _ = wv.evaluate_script(&js);
            }
        }
    }
}

fn push_settings_state(tabs: &[Tab], settings: &BrowserSettings, adblock: &AdblockEngine, available_update: Option<&updater::UpdateInfo>) {
    let payload = json!({
        "settings": settings,
        "extensions": extensions::list_extension_names(),
        "configPath": settings::settings_path().to_string_lossy().to_string(),
        "ruleCount": adblock.rule_count(),
        "blockedCount": adblock.blocked_total(),
        "currentVersion": updater::CURRENT_VERSION,
        "availableUpdate": available_update,
    });
    let js = format!("window.__voltRenderSettings && window.__voltRenderSettings({payload});");
    for tab in tabs {
        if is_swarm_page(&tab.url, "settings") {
            if let Some(wv) = &tab.webview {
                let _ = wv.evaluate_script(&js);
            }
        }
    }
}

fn push_settings_feedback(tabs: &[Tab], ok: bool, msg: &str) {
    let msg_json = serde_json::to_string(msg).unwrap_or_else(|_| "\"\"".into());
    let js = format!("window.__voltSettingsFeedback && window.__voltSettingsFeedback({ok}, {msg_json});");
    for tab in tabs {
        if is_swarm_page(&tab.url, "settings") {
            if let Some(wv) = &tab.webview {
                let _ = wv.evaluate_script(&js);
            }
        }
    }
}

fn save_current_session(tabs: &[Tab], active_id: &str) {
    let saved: Vec<session::SavedTab> = tabs
        .iter()
        .map(|t| session::SavedTab {
            url: t.url.clone(),
            title: t.title.clone(),
            active: t.id == active_id,
        })
        .collect();
    session::save_session(&saved);
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let log_path = settings::data_dir().join("crash.log");
        let _ = std::fs::write(&log_path, format!("{info}\n"));
        eprintln!("Swarm panic: {info}");
    }));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Swarm")
        .with_window_icon(tao::window::Icon::from_rgba(SWARM_ICON_RGBA.to_vec(), 32, 32).ok())
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 420.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let mut settings = load_settings();
    let adblock = AdblockEngine::load();
    adblock.set_enabled(settings.enable_adblock);
    adblock.set_whitelist(settings.adblock_whitelist.clone());
    let downloads = DownloadManager::load();
    let mut history = HistoryStore::load();
    let mut bookmarks = bookmarks::load_bookmarks();
    let mut last_active_dl_count: usize = 0;
    let mut tiles = newtab_tiles::load_tiles();
    let mut closed_tabs: Vec<(String, String)> = Vec::new();

    let data_path = settings::data_dir().join("webview_profile");
    let mut context = WebContext::new(Some(data_path));

    let mut is_fullscreen = false;
    let (chrome_rect, content_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
    let proxy_chrome = proxy.clone();

    let mut chrome_builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(CACHED_SHELL.get_or_init(|| SHELL_HTML.replace("/*__VOLT_CSS__*/", STYLES_CSS)).clone())
        .with_bounds(chrome_rect)
        .with_background_color((15, 18, 26, 255))
        .with_custom_protocol("swarm".into(), |_id, req| serve_swarm_protocol(&req.uri().to_string()))
        .with_ipc_handler(move |req| {
            handle_ipc(req.body(), &proxy_chrome);
        });

    #[cfg(target_os = "windows")]
    {
        let args = gpu_config::build_webview2_args(&settings);
        chrome_builder = chrome_builder
            .with_additional_browser_args(&args)
            .with_browser_extensions_enabled(settings.enable_unpacked_extensions);
    }

    let chrome = chrome_builder
        .build_as_child(&window)
        .expect("Failed to create toolbar webview");

    // Restore previous session if enabled (background tabs stay asleep until clicked for low RAM)
    let saved_session = if settings.restore_session {
        session::load_session()
    } else {
        Vec::new()
    };
    let mut tabs: Vec<Tab> = Vec::new();
    let mut active_id = String::new();

    if !saved_session.is_empty() {
        let active_idx = saved_session.iter().position(|t| t.active).unwrap_or(0);
        for (idx, st) in saved_session.into_iter().enumerate() {
            let tid = Uuid::new_v4().to_string();
            let wv = if idx == active_idx {
                active_id = tid.clone();
                Some(build_tab_webview(
                    &window,
                    &mut context,
                    &tid,
                    &st.url,
                    content_rect,
                    &settings,
                    &adblock,
                    &downloads,
                    proxy.clone(),
                ))
            } else {
                None
            };
            tabs.push(Tab {
                id: tid,
                title: st.title,
                url: st.url,
                webview: wv,
                last_active: Instant::now(),
                muted: false,
                audio_playing: false,
            volume: 100,
            });
        }
    } else {
        let first_id = Uuid::new_v4().to_string();
        let home_url = settings.home_url.clone();
        let first_wv = build_tab_webview(
            &window,
            &mut context,
            &first_id,
            &home_url,
            content_rect,
            &settings,
            &adblock,
            &downloads,
            proxy.clone(),
        );
        tabs.push(Tab {
            id: first_id.clone(),
            title: "New Tab".into(),
            url: home_url,
            webview: Some(first_wv),
            last_active: Instant::now(),
            muted: false,
            audio_playing: false,
            volume: 100,
        });
        active_id = first_id;
    }
    let mut available_update: Option<updater::UpdateInfo> = None;

    if settings.auto_check_updates && !settings.update_repo.trim().is_empty() {
        let proxy_upd = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            let _ = proxy_upd.send_event(UserEvent::CheckForUpdates(false));
        });
    }

    // Pre-warmed hidden New Tab WebView so clicking `+` is 0ms instant!
    let mut standby_tab: Option<(String, WebView)> = None;
    // Standby tab pre-warming disabled by default to save ~80-120 MB RAM.
    // Lightweight background ticker for download progress UI updates & tab sleep
    let proxy_tick = proxy.clone();
    let dl_poll = downloads.clone();
    std::thread::spawn(move || {
        let mut was_active = false;
        loop {
            let (active, _) = dl_poll.active_stats();
            if active > 0 || was_active {
                was_active = active > 0;
                let _ = proxy_tick.send_event(UserEvent::RefreshDownloadsPage);
                std::thread::sleep(Duration::from_millis(650));
            } else {
                std::thread::sleep(Duration::from_millis(2000));
            }
        }
    });
    let proxy_sleep = proxy.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        let _ = proxy_sleep.send_event(UserEvent::CheckTabSleep);
    });

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if settings.restore_session {
                    save_current_session(&tabs, &active_id);
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let (c_rect, b_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                let _ = chrome.set_bounds(c_rect);
                for tab in &tabs {
                    if let Some(wv) = &tab.webview {
                        let _ = wv.set_bounds(b_rect);
                    }
                }
                if let Some((_, wv)) = &standby_tab {
                    let _ = wv.set_bounds(b_rect);
                }
            }
            Event::UserEvent(evt) => {
                let (_, b_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                match evt {
                    UserEvent::WarmStandby => {
                        if standby_tab.is_none() {
                            let warm_id = Uuid::new_v4().to_string();
                            let wv = build_tab_webview(
                                &window,
                                &mut context,
                                &warm_id,
                                "swarm://newtab",
                                b_rect,
                                &settings,
                                &adblock,
                                &downloads,
                                proxy.clone(),
                            );
                            let _ = wv.set_visible(false);
                            standby_tab = Some((warm_id, wv));
                        }
                    }
                    UserEvent::NewTab(maybe_url) => {
                        let target = maybe_url.unwrap_or_else(|| "swarm://newtab".into());
                        let is_newtab = target == "swarm://newtab";
                        let is_volt_internal = target.starts_with("swarm://") && !is_newtab;
                        for tab in &tabs {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.set_visible(false);
                            }
                        }
                        // Only swap in the pre-warmed New Tab WebView for New Tab (or external URLs).
                        // Internal swarm:// pages (downloads/history/settings) always construct directly
                        // so WebView2 never leaves them stuck on the New Tab homepage!
                        let (new_id, wv) = if !is_volt_internal {
                            if let Some((warm_id, warm_wv)) = standby_tab.take() {
                                let _ = warm_wv.set_bounds(b_rect);
                                if !is_newtab {
                                    let _ = warm_wv.load_url(&target);
                                }
                                let _ = warm_wv.set_visible(true);

                                (warm_id, warm_wv)
                            } else {
                                let id = Uuid::new_v4().to_string();
                                let wv = build_tab_webview(
                                    &window,
                                    &mut context,
                                    &id,
                                    &target,
                                    b_rect,
                                    &settings,
                                    &adblock,
                                    &downloads,
                                    proxy.clone(),
                                );
                                (id, wv)
                            }
                        } else {
                            let id = Uuid::new_v4().to_string();
                            let wv = build_tab_webview(
                                &window,
                                &mut context,
                                &id,
                                &target,
                                b_rect,
                                &settings,
                                &adblock,
                                &downloads,
                                proxy.clone(),
                            );
                            (id, wv)
                        };
                        let initial_title = match target.as_str() {
                            "swarm://newtab" => "New Tab",
                            "swarm://downloads" => "Downloads",
                            "swarm://history" => "History",
                            "swarm://settings" => "Settings",
                            _ => "Loading...",
                        };
                        tabs.push(Tab {
                            id: new_id.clone(),
                            title: initial_title.into(),
                            url: target,
                            webview: Some(wv),
                            last_active: Instant::now(),
                            muted: false,
                            audio_playing: false,
            volume: 100,
                        });
                        if settings.restore_session {
                            save_current_session(&tabs, &new_id);
                        }
                        active_id = new_id;
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::CloseTab(id) => {
                        if tabs.len() == 1 {
                            if let Some(tab) = tabs.first_mut() {
                                tab.url = "swarm://newtab".into();
                                tab.title = "New Tab".into();
                                if let Some(wv) = &tab.webview {
                                    let _ = wv.load_url("swarm://newtab");
                                }
                            }
                        } else {
                            let idx = tabs.iter().position(|t| t.id == id);
                            if let Some(i) = idx {
                                let removed = tabs.remove(i);
                                if !removed.url.starts_with("swarm://newtab") && !removed.url.starts_with("data:") {
                                    closed_tabs.push((removed.url, removed.title));
                                    if closed_tabs.len() > 20 {
                                        closed_tabs.remove(0);
                                    }
                                }
                                if active_id == id {
                                    let next_idx = i.saturating_sub(1).min(tabs.len() - 1);
                                    active_id = tabs[next_idx].id.clone();
                                    let _ = proxy.send_event(UserEvent::SwitchTab(active_id.clone()));
                                }
                            }
                        }
                        if settings.restore_session {
                            save_current_session(&tabs, &active_id);
                        }
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::SwitchTab(id) => {
                        active_id = id.clone();
                        for tab in &mut tabs {
                            if tab.id == id {
                                tab.last_active = Instant::now();
                                if tab.webview.is_none() {
                                    let wv = build_tab_webview(
                                        &window,
                                        &mut context,
                                        &tab.id,
                                        &tab.url,
                                        b_rect,
                                        &settings,
                                        &adblock,
                                        &downloads,
                                        proxy.clone(),
                                    );
                                    tab.webview = Some(wv);
                                }
                                if let Some(wv) = &tab.webview {
                                    let _ = wv.set_bounds(b_rect);
                                    let _ = wv.set_visible(true);
                                }
                            } else if let Some(wv) = &tab.webview {
                                let _ = wv.set_visible(false);
                            }
                        }
                        if settings.restore_session {
                            save_current_session(&tabs, &active_id);
                        }
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::Navigate(input) => {
                        let mut resolved = resolve_input_to_url(&input, &settings.search_engine);
                        if settings.strip_tracking_params {
                            resolved = privacy::strip_tracking_url(&resolved);
                        }
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_id) {
                            tab.url = resolved.clone();
                            tab.last_active = Instant::now();
                            if let Some(wv) = &tab.webview {
                                let _ = wv.load_url(&resolved);
                            }
                        }
                        let _ = chrome.evaluate_script("window.__swarmSetLoading && window.__swarmSetLoading(true);");
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::OpenInternal(page) => {
                        if page == "__sync_settings__" {
                            push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                        } else {
                            let target = format!("swarm://{page}");
                            if let Some(existing) = tabs.iter().find(|t| is_swarm_page(&t.url, &page)).map(|t| t.id.clone()) {
                                let _ = proxy.send_event(UserEvent::SwitchTab(existing));
                            } else {
                                let _ = proxy.send_event(UserEvent::NewTab(Some(target)));
                            }
                        }
                    }
                    UserEvent::Back => {
                        if let Some(wv) = tabs.iter().find(|t| t.id == active_id).and_then(|t| t.webview.as_ref()) {
                            let _ = wv.evaluate_script("history.back()");
                        }
                    }
                    UserEvent::Forward => {
                        if let Some(wv) = tabs.iter().find(|t| t.id == active_id).and_then(|t| t.webview.as_ref()) {
                            let _ = wv.evaluate_script("history.forward()");
                        }
                    }
                    UserEvent::Reload => {
                        if let Some(wv) = tabs.iter().find(|t| t.id == active_id).and_then(|t| t.webview.as_ref()) {
                            let _ = wv.evaluate_script("location.reload()");
                        }
                    }
                    UserEvent::UrlChanged(id, url) => {
                        if url.starts_with("data:text/html") {
                            return;
                        }
                        let mut changed = false;
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                            if tab.url != url {
                                tab.url = url.clone();
                                history.record(&url, &tab.title);
                                changed = true;
                            }
                        }
                        if changed && settings.restore_session {
                            save_current_session(&tabs, &active_id);
                        }
                        if is_swarm_page(&url, "downloads") {
                            push_downloads_state(&tabs, &downloads);
                        } else if is_swarm_page(&url, "history") {
                            push_history_state(&tabs, &history);
                        } else if is_swarm_page(&url, "settings") {
                            push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                        }
                        if changed {
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::TitleChanged(id, title) => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                            tab.title = if title.is_empty() { tab.url.clone() } else { title.clone() };
                            history.record(&tab.url, &tab.title);
                            if tab.id == active_id {
                                let _ = chrome.evaluate_script("window.__swarmSetLoading && window.__swarmSetLoading(false);");
                            }
                            let host = host_from_url(&tab.url);
                            if !host.is_empty() {
                                if let Some(&z) = settings.zoom_levels.get(&host) {
                                    if let Some(wv) = &tab.webview {
                                        let _ = wv.zoom(z);
                                    }
                                }
                            }
                        }
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::StartDirectDownload(url) => {
                        downloads.start_direct_download(url, settings.download_dir.clone());
                        push_downloads_state(&tabs, &downloads);
                    }
                    UserEvent::CancelDownload(id) => {
                        downloads.cancel(&id);
                        push_downloads_state(&tabs, &downloads);
                    }
                    UserEvent::RemoveDownload(id) => {
                        downloads.remove(&id);
                        push_downloads_state(&tabs, &downloads);
                    }
                    UserEvent::OpenDownloadFile(id) => downloads.open_file(&id),
                    UserEvent::RevealDownloadFile(id) => downloads.reveal_in_folder(&id),
                    UserEvent::ClearCompletedDownloads => {
                        downloads.clear_completed();
                        push_downloads_state(&tabs, &downloads);
                    }
                    UserEvent::RefreshDownloadsPage => {
                        push_downloads_state(&tabs, &downloads);
                        let (active_dl, _) = downloads.active_stats();
                        if active_dl > 0 || last_active_dl_count > 0 {
                            last_active_dl_count = active_dl;
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::DeleteHistoryItem(id) => {
                        history.delete(&id);
                        push_history_state(&tabs, &history);
                    }
                    UserEvent::ClearHistory => {
                        history.clear();
                        push_history_state(&tabs, &history);
                    }
                    UserEvent::RefreshHistoryPage => push_history_state(&tabs, &history),
                    UserEvent::SaveSettings(new_settings) => {
                        let adblock_changed = new_settings.enable_adblock != settings.enable_adblock;
                        let bm_bar_changed = new_settings.show_bookmarks_bar != settings.show_bookmarks_bar
                            || new_settings.compact_ui != settings.compact_ui;
                        let theme_changed = new_settings.theme != settings.theme;
                        match save_settings(&new_settings) {
                            Ok(()) => {
                                settings = new_settings;
                                adblock.set_enabled(settings.enable_adblock);
                                adblock.set_whitelist(settings.adblock_whitelist.clone());
                                if adblock_changed {
                                    let js = format!("window.__voltSetAdblock && window.__voltSetAdblock({});", settings.enable_adblock);
                                    for tab in &tabs {
                                        if let Some(wv) = &tab.webview {
                                            let _ = wv.evaluate_script(&js);
                                        }
                                    }
                                }
                                if bm_bar_changed {
                                    let (c_rect, new_b_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                                    let _ = chrome.set_bounds(c_rect);
                                    for tab in &tabs {
                                        if let Some(wv) = &tab.webview {
                                            let _ = wv.set_bounds(new_b_rect);
                                        }
                                    }
                                    if let Some((_, wv)) = &standby_tab {
                                        let _ = wv.set_bounds(new_b_rect);
                                    }
                                }
                                if theme_changed {
                                    push_tiles_state(&tabs, &tiles, &settings.theme);
                                }
                                if adblock_changed || bm_bar_changed || theme_changed {
                                    push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                                }
                                push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                                push_settings_feedback(&tabs, true, "Saved");
                            }
                            Err(e) => {
                                push_settings_feedback(&tabs, false, &format!("Save failed: {e}"));
                            }
                        }
                    }
                    UserEvent::UpdateFilterList => {
                        let url = settings.custom_filter_url.clone();
                        let proxy_filters = proxy.clone();
                        std::thread::spawn(move || {
                            match adblock_engine::fetch_remote_filters(&url) {
                                Ok(rules) => {
                                    let _ = proxy_filters.send_event(UserEvent::FilterListFetched(url, rules));
                                }
                                Err(e) => {
                                    let _ = proxy_filters.send_event(UserEvent::FilterListError(e));
                                }
                            }
                        });
                    }
                    UserEvent::FilterListFetched(url, rules) => {
                        let count = adblock.apply_remote_rules(&rules, &url);
                        push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                        push_settings_feedback(&tabs, true, &format!("Updated · {count} rules"));
                    }
                    UserEvent::FilterListError(err) => {
                        push_settings_feedback(&tabs, false, &err);
                    }
                    UserEvent::AdBlocked(count) => {
                        if settings.enable_adblock {
                            adblock.record_blocked(count);
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                            push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                        }
                    }
                    UserEvent::SetFullscreen(enabled) => {
                        is_fullscreen = enabled;
                        if enabled {
                            let _ = chrome.set_visible(false);
                            let _ = window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                        } else {
                            let _ = window.set_fullscreen(None);
                            let _ = chrome.set_visible(true);
                        }
                        let (c_rect, full_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                        let _ = chrome.set_bounds(c_rect);
                        for tab in &tabs {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.set_bounds(full_rect);
                            }
                        }
                    }
                    UserEvent::TabAudio(id, playing) => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                            tab.audio_playing = playing;
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::ToggleMute(id) => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                            tab.muted = !tab.muted;
                            if let Some(wv) = &tab.webview {
                                let js = format!("window.__swarmSetMuted && window.__swarmSetMuted({});", tab.muted);
                                let _ = wv.evaluate_script(&js);
                            }
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::FindInPage(query, backwards) => {
                        if let Some(wv) = tabs.iter().find(|t| t.id == active_id).and_then(|t| t.webview.as_ref()) {
                            let q = serde_json::to_string(&query).unwrap_or_else(|_| "\"\"".to_string());
                            let js = format!("window.find({q}, false, {backwards}, true, false, false, false);");
                            let _ = wv.evaluate_script(&js);
                        }
                    }
                    UserEvent::ToggleBookmark => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                            bookmarks::toggle_bookmark(&mut bookmarks, &tab.title, &tab.url);
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::RemoveBookmark(id) => {
                        bookmarks::remove_bookmark(&mut bookmarks, &id);
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::ToggleBookmarksBar => {
                        settings.show_bookmarks_bar = !settings.show_bookmarks_bar;
                        let _ = save_settings(&settings);
                        let (c_rect, new_b_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                        let _ = chrome.set_bounds(c_rect);
                        for tab in &tabs {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.set_bounds(new_b_rect);
                            }
                        }
                        if let Some((_, wv)) = &standby_tab {
                            let _ = wv.set_bounds(new_b_rect);
                        }
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                    }
                    UserEvent::ReopenClosedTab => {
                        if let Some((url, _title)) = closed_tabs.pop() {
                            let _ = proxy.send_event(UserEvent::NewTab(Some(url)));
                        }
                    }
                    UserEvent::ReorderTabs(from_id, to_id) => {
                        if let (Some(fi), Some(ti)) = (
                            tabs.iter().position(|t| t.id == from_id),
                            tabs.iter().position(|t| t.id == to_id),
                        ) {
                            let moved = tabs.remove(fi);
                            tabs.insert(ti, moved);
                            if settings.restore_session {
                                save_current_session(&tabs, &active_id);
                            }
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::SetTabVolume(id, volume) => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == id) {
                            let v = volume.clamp(0, 250);
                            tab.volume = v;
                            if let Some(wv) = &tab.webview {
                                let js = format!("window.__swarmSetVolume && window.__swarmSetVolume({v});");
                                let _ = wv.evaluate_script(&js);
                            }
                            push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        }
                    }
                    UserEvent::ZoomActive(action) => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_id) {
                            let host = host_from_url(&tab.url);
                            if !host.is_empty() {
                                let cur = *settings.zoom_levels.get(&host).unwrap_or(&1.0);
                                let next = match action.as_str() {
                                    "in" => (cur + 0.1).min(2.5),
                                    "out" => (cur - 0.1).max(0.5),
                                    _ => 1.0,
                                };
                                let rounded = (next * 10.0).round() / 10.0;
                                if (rounded - 1.0).abs() < 0.01 {
                                    settings.zoom_levels.remove(&host);
                                } else {
                                    settings.zoom_levels.insert(host, rounded);
                                }
                                let _ = save_settings(&settings);
                                if let Some(wv) = &tab.webview {
                                    let _ = wv.zoom(rounded);
                                }
                            }
                        }
                    }
                    UserEvent::QuerySuggestions(query) => {
                        let q = query.trim().to_lowercase();
                        let mut out = Vec::new();
                        let mut seen = std::collections::HashSet::new();
                        for b in &bookmarks {
                            if b.title.to_lowercase().contains(&q) || b.url.to_lowercase().contains(&q) {
                                if seen.insert(b.url.clone()) {
                                    out.push(json!({ "title": b.title, "url": b.url, "source": "Bookmark" }));
                                }
                            }
                            if out.len() >= 4 { break; }
                        }
                        for h in &history.entries {
                            if h.title.to_lowercase().contains(&q) || h.url.to_lowercase().contains(&q) {
                                if !h.url.starts_with("swarm://") && seen.insert(h.url.clone()) {
                                    out.push(json!({ "title": h.title, "url": h.url, "source": "History" }));
                                }
                            }
                            if out.len() >= 8 { break; }
                        }
                        let payload = serde_json::to_string(&out).unwrap_or_else(|_| "[]".into());
                        let js = format!("window.__swarmRenderSuggestions && window.__swarmRenderSuggestions({payload});");
                        let _ = chrome.evaluate_script(&js);
                    }
                    UserEvent::OmniboxDropdown(open) => {
                        let (mut c_rect, _) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                        if open {
                            let scale = window.scale_factor();
                            let w = (window.inner_size().width as f64 / scale).max(320.0);
                            let ch = chrome_height(settings.show_bookmarks_bar, settings.compact_ui);
                            c_rect = Rect {
                                position: LogicalPosition::new(0.0, 0.0).into(),
                                size: LogicalSize::new(w, ch + 240.0).into(),
                            };
                        }
                        let _ = chrome.set_bounds(c_rect);
                    }
                    UserEvent::ShieldDropdown(open) => {
                        let (mut c_rect, _) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                        if open {
                            let scale = window.scale_factor();
                            let w = (window.inner_size().width as f64 / scale).max(320.0);
                            let ch = chrome_height(settings.show_bookmarks_bar, settings.compact_ui);
                            c_rect = Rect {
                                position: LogicalPosition::new(0.0, 0.0).into(),
                                size: LogicalSize::new(w, ch + 260.0).into(),
                            };
                        }
                        let _ = chrome.set_bounds(c_rect);
                    }
                    UserEvent::ToggleSiteShield(host) => {
                        let _now_up = adblock.toggle_site(&host);
                        settings.adblock_whitelist = adblock.whitelist();
                        let _ = save_settings(&settings);
                        let (_, b_rect) = compute_rects(&window, is_fullscreen, settings.show_bookmarks_bar, settings.compact_ui);
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_id) {
                            let cur_url = tab.url.clone();
                            let tid = tab.id.clone();
                            let new_wv = create_tab_webview(
                                &window,
                                &mut web_context,
                                &tid,
                                &cur_url,
                                b_rect,
                                &settings,
                                &adblock,
                                &downloads,
                                proxy.clone(),
                            );
                            tab.webview = Some(new_wv);
                        }
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                    }
                    UserEvent::ClearBrowsingData { history: clr_h, downloads: clr_d, site_data } => {
                        if clr_h {
                            history.clear();
                            push_history_state(&tabs, &history);
                        }
                        if clr_d {
                            downloads.clear_completed();
                            push_downloads_state(&tabs, &downloads);
                        }
                        if site_data {
                            if let Some(wv) = tabs.iter().find(|t| t.id == active_id).and_then(|t| t.webview.as_ref()) {
                                let _ = wv.evaluate_script(r#"(() => {
                                    try { localStorage.clear(); sessionStorage.clear(); } catch (_) {}
                                    try { caches && caches.keys().then(ks => ks.forEach(k => caches.delete(k))); } catch (_) {}
                                    try {
                                        document.cookie.split(';').forEach(c => {
                                            const eq = c.indexOf('=');
                                            const name = eq > -1 ? c.slice(0, eq).trim() : c.trim();
                                            if (name) document.cookie = name + '=;expires=Thu, 01 Jan 1970 00:00:00 GMT;path=/';
                                        });
                                    } catch (_) {}
                                })();"#);
                            }
                        }
                    }
                    UserEvent::GetTiles => push_tiles_state(&tabs, &tiles, &settings.theme),
                    UserEvent::AddTile { title, url } => {
                        newtab_tiles::add_tile(&mut tiles, &title, &url);
                        push_tiles_state(&tabs, &tiles, &settings.theme);
                    }
                    UserEvent::RemoveTile(id) => {
                        newtab_tiles::remove_tile(&mut tiles, &id);
                        push_tiles_state(&tabs, &tiles, &settings.theme);
                    }
                    UserEvent::OpenExtensionsFolder => extensions::open_extensions_folder(),
                    UserEvent::CheckForUpdates(manual) => {
                        let repo = settings.update_repo.clone();
                        if repo.trim().is_empty() {
                            if manual {
                                push_settings_feedback(&tabs, false, "Enter your GitHub repo (owner/repo) first");
                            }
                        } else {
                            let proxy_u = proxy.clone();
                            std::thread::spawn(move || {
                                match updater::check_github_release(&repo) {
                                    Ok(Some(info)) => {
                                        let _ = proxy_u.send_event(UserEvent::UpdateAvailable(info));
                                    }
                                    Ok(None) => {
                                        let _ = proxy_u.send_event(UserEvent::UpdateUpToDate(manual));
                                    }
                                    Err(e) => {
                                        let _ = proxy_u.send_event(UserEvent::UpdateError(e, manual));
                                    }
                                }
                            });
                        }
                    }
                    UserEvent::UpdateAvailable(info) => {
                        let ver = info.version.clone();
                        available_update = Some(info);
                        push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                        push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                        push_settings_feedback(&tabs, true, &format!("Update v{ver} ready"));
                    }
                    UserEvent::UpdateUpToDate(manual) => {
                        available_update = None;
                        push_settings_state(&tabs, &settings, &adblock, available_update.as_ref());
                        if manual {
                            push_settings_feedback(&tabs, true, &format!("Up to date (v{})", updater::CURRENT_VERSION));
                        }
                    }
                    UserEvent::UpdateError(err, manual) => {
                        if manual {
                            push_settings_feedback(&tabs, false, &err);
                        }
                    }
                    UserEvent::InstallUpdate => {
                        if let Some(info) = &available_update {
                            let url = info.download_url.clone();
                            let proxy_u = proxy.clone();
                            push_settings_feedback(&tabs, true, "Downloading update...");
                            std::thread::spawn(move || {
                                match updater::download_installer(&url) {
                                    Ok(path) => {
                                        let _ = proxy_u.send_event(UserEvent::UpdateReadyToRun(path));
                                    }
                                    Err(e) => {
                                        let _ = proxy_u.send_event(UserEvent::UpdateError(e, true));
                                    }
                                }
                            });
                        }
                    }
                    UserEvent::UpdateReadyToRun(path) => {
                        match updater::launch_installer_and_replace(&path) {
                            Ok(()) => {
                                *control_flow = ControlFlow::Exit;
                            }
                            Err(e) => {
                                push_settings_feedback(&tabs, false, &e);
                            }
                        }
                    }
                    UserEvent::CheckTabSleep => {
                        let mins = settings.tab_sleep_minutes;
                        if mins > 0 {
                            let cutoff = Duration::from_secs((mins as u64) * 60);
                            let mut slept = false;
                            for tab in &mut tabs {
                                if tab.id != active_id
                                    && !tab.url.starts_with("swarm://")
                                    && !tab.audio_playing
                                    && !is_keep_alive_url(&tab.url, &settings.keep_alive_sites)
                                    && tab.webview.is_some()
                                    && tab.last_active.elapsed() >= cutoff
                                {
                                    tab.webview = None; // Release WebView2 process memory immediately
                                    slept = true;
                                }
                            }
                            if slept {
                                push_shell_state(&chrome, &tabs, &active_id, &adblock, settings.enable_adblock, available_update.as_ref().map(|u| u.version.as_str()), &downloads, &bookmarks, settings.show_bookmarks_bar, settings.compact_ui, &settings.theme);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    });
}
