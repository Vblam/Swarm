#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Tell NVIDIA Optimus & AMD PowerXpress drivers to bind swarm.exe to the hardware GPU
#[cfg(windows)]
#[no_mangle]
pub static NvOptimusEnablement: u32 = 1;

#[cfg(windows)]
#[no_mangle]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

mod adblock_engine;
mod bookmarks;
mod cef_flags;
mod chrome_ui;
#[allow(dead_code)]
mod downloads;
mod extensions;
mod history;
mod local_api;
mod multistream;
mod newtab_tiles;
mod privacy;
mod session;
mod settings;
mod stats;
mod swarm_home;
mod updater;
mod win_host;

use adblock_engine::AdblockEngine;
use cef::args::Args;
use cef::rc::Rc;
use cef::{
    browser_host_create_browser, execute_process, initialize, post_task, run_message_loop,
    shutdown, wrap_app, wrap_browser_process_handler, wrap_client, wrap_display_handler,
    wrap_download_handler, wrap_life_span_handler, wrap_load_handler, wrap_permission_handler, wrap_request_handler,
    wrap_resource_request_handler, wrap_task, App, BeforeDownloadCallback, Browser,
    BrowserProcessHandler, BrowserSettings as CefBrowserSettings, Callback, CefString, Client,
    CommandLine, DictionaryValue, DisplayHandler, DownloadHandler, DownloadItem,
    DownloadItemCallback, Frame, ImplApp, ImplBeforeDownloadCallback, ImplBrowser,
    ImplBrowserHost, ImplBrowserProcessHandler, ImplClient, ImplDisplayHandler,
    ImplDownloadHandler, ImplDownloadItem, ImplDownloadItemCallback, ImplFrame, ImplLifeSpanHandler, ImplLoadHandler, ImplPermissionHandler, ImplPermissionPromptCallback,
    ImplRequest, ImplRequestHandler, ImplResourceRequestHandler, ImplTask, LifeSpanHandler,
    LoadHandler, PermissionHandler, PermissionPromptCallback, PermissionRequestResult, PopupFeatures, Rect, Request, RequestHandler, ResourceRequestHandler,
    ReturnValue, RuntimeStyle, Settings as CefSettings, Task, ThreadId, TransitionType,
    WindowInfo, WindowOpenDisposition, WrapApp, WrapBrowserProcessHandler, WrapClient,
    WrapDisplayHandler, WrapDownloadHandler, WrapLifeSpanHandler, WrapLoadHandler, WrapPermissionHandler,
    WrapRequestHandler, WrapResourceRequestHandler, WrapTask,
};
use local_api::{DownloadEntry, SharedAppState, TabSummary, UiCommand};
use settings::{data_dir, load_settings, save_settings, BrowserSettings};
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const SEVENTV_SCRIPT: &str = include_str!("../assets/seventv_inject.js");

#[inline]
fn cef_hwnd_to_isize(h: cef::sys::cef_window_handle_t) -> isize {
    unsafe { std::mem::transmute(h) }
}

#[inline]
fn isize_to_cef_hwnd(h: isize) -> cef::sys::cef_window_handle_t {
    unsafe { std::mem::transmute(h) }
}

fn log_startup(msg: &str) {
    let path = data_dir().join("cef_startup.log");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{msg}");
    }
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn map_resource_type(rt: cef::ResourceType) -> &'static str {
    match rt {
        cef::ResourceType::MAIN_FRAME => "main_frame",
        cef::ResourceType::SUB_FRAME => "sub_frame",
        cef::ResourceType::STYLESHEET => "stylesheet",
        cef::ResourceType::SCRIPT => "script",
        cef::ResourceType::IMAGE => "image",
        cef::ResourceType::FONT_RESOURCE => "font",
        cef::ResourceType::OBJECT => "object",
        cef::ResourceType::MEDIA => "media",
        cef::ResourceType::XHR => "xmlhttprequest",
        cef::ResourceType::PING => "ping",
        _ => "other",
    }
}

#[inline]
fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || n.len() > h.len() {
        return false;
    }
    h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

fn is_known_ad_url(url: &str) -> bool {
    contains_ascii_ci(url, "youtube.com/api/stats/ads")
        || contains_ascii_ci(url, "youtube.com/pagead/")
        || contains_ascii_ci(url, "youtube.com/ptracking")
        || contains_ascii_ci(url, "doubleclick.net")
        || contains_ascii_ci(url, "googlesyndication.com")
        || contains_ascii_ci(url, "googleadservices.com")
        || contains_ascii_ci(url, "adservice.google.com")
        || contains_ascii_ci(url, "youtube.com/get_midroll_info")
}

fn is_auth_host(url: &str) -> bool {
    contains_ascii_ci(url, "accounts.google.com")
        || contains_ascii_ci(url, "appleid.apple.com")
        || contains_ascii_ci(url, "login.live.com")
        || contains_ascii_ci(url, "x.com/i/flow")
        || contains_ascii_ci(url, "x.com/login")
        || contains_ascii_ci(url, "x.com/i/api")
        || contains_ascii_ci(url, "twitter.com/i/flow")
        || contains_ascii_ci(url, "twitter.com/login")
        || contains_ascii_ci(url, "api.x.com")
        || contains_ascii_ci(url, "api.twitter.com")
        || contains_ascii_ci(url, "twimg.com")
        || contains_ascii_ci(url, "arkoselabs.com")
        || contains_ascii_ci(url, "funcaptcha.com")
        || contains_ascii_ci(url, "challenges.cloudflare.com")
        || contains_ascii_ci(url, "hcaptcha.com")
        || contains_ascii_ci(url, "recaptcha.net")
        || contains_ascii_ci(url, "gstatic.com/recaptcha")
        || contains_ascii_ci(url, "accounts.youtube.com")
        || contains_ascii_ci(url, "firebaseapp.com/__/auth")
        || contains_ascii_ci(url, "web.app/__/auth")
        || contains_ascii_ci(url, "supabase.co/auth")
        || contains_ascii_ci(url, "auth0.com")
        || contains_ascii_ci(url, "clerk.accounts.dev")
        || contains_ascii_ci(url, "discord.com/oauth2")
        || contains_ascii_ci(url, "id.twitch.tv")
        || contains_ascii_ci(url, "github.com/login/oauth")
        || contains_ascii_ci(url, "accounts.google.com/gsi")
}

fn persist_session(state: &SharedAppState) {
    let saved: Vec<session::SavedTab> = {
        let Ok(st) = state.lock() else { return };
        if !st.settings.restore_session {
            return;
        }
        st.tabs
            .iter()
            .filter(|t| {
                (t.url.starts_with("http://") || t.url.starts_with("https://"))
                    && !t.url.starts_with("http://127.0.0.1:")
            })
            .map(|t| session::SavedTab {
                url: t.url.clone(),
                title: t.title.clone(),
                active: t.id == st.active_tab_id,
            })
            .collect()
    };
    std::thread::spawn(move || {
        session::save_session(&saved);
    });
}

fn unique_download_path(dir: &str, suggested: &str) -> PathBuf {
    let base_dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&base_dir);
    let clean_name: String = suggested
        .chars()
        .map(|c| if matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c })
        .collect();
    let filename = if clean_name.trim().is_empty() {
        "download.bin".to_string()
    } else {
        clean_name
    };
    let candidate = base_dir.join(&filename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = candidate
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download")
        .to_string();
    let ext = candidate
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for i in 1..=999 {
        let p = base_dir.join(format!("{stem} ({i}){ext}"));
        if !p.exists() {
            return p;
        }
    }
    candidate
}

struct BrowserRegistry {
    parent_hwnd: isize,
    chrome_browser: Option<Browser>,
    tabs: HashMap<u64, Browser>,
    dl_callbacks: HashMap<u32, DownloadItemCallback>,
}

unsafe impl Send for BrowserRegistry {}
unsafe impl Sync for BrowserRegistry {}

#[derive(Clone)]
struct SharedRuntime {
    adblock: Arc<Mutex<AdblockEngine>>,
    app_state: SharedAppState,
    registry: Arc<Mutex<BrowserRegistry>>,
}

unsafe impl Send for SharedRuntime {}
unsafe impl Sync for SharedRuntime {}

fn now_epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn spawn_sleeping_tab_on_ui(rt: &SharedRuntime, url: String, title: String) {
    let Ok(mut st) = rt.app_state.lock() else { return };
    let tab_id = st.next_tab_id;
    st.next_tab_id += 1;
    let init_title = if title.trim().is_empty() {
        if url.starts_with("http://127.0.0.1:") {
            "New Tab".to_string()
        } else {
            url.clone()
        }
    } else {
        title
    };
    st.tabs.push(TabSummary {
        id: tab_id,
        title: init_title,
        url,
        is_loading: false,
        can_go_back: false,
        can_go_forward: false,
        muted: false,
        has_audio: false,
        volume: 100,
        speed: 1.0,
        pinned: false,
        sleeping: true,
        zoom_pct: 100,
        last_active: now_epoch_secs(),
        hwnd: None,
    });
}

fn wake_tab_on_ui(rt: &SharedRuntime, id: u64) {
    let parent_hwnd = rt.registry.lock().ok().map(|r| r.parent_hwnd).unwrap_or(0);
    notify_chrome_refresh(rt);
    if parent_hwnd == 0 {
        return;
    }
    let target_url = {
        let Ok(mut st) = rt.app_state.lock() else { return };
        let Some(tab) = st.tabs.iter_mut().find(|t| t.id == id) else { return };
        tab.sleeping = false;
        tab.is_loading = true;
        tab.last_active = now_epoch_secs();
        tab.url.clone()
    };
    let (w, h) = win_host::client_size(parent_hwnd);
    let ch = win_host::current_chrome_height();
    let bounds = Rect {
        x: 0,
        y: ch,
        width: w,
        height: (h - ch).max(1),
    };
    let window_info = WindowInfo {
        runtime_style: RuntimeStyle::ALLOY,
        ..Default::default()
    }
    .set_as_child(isize_to_cef_hwnd(parent_hwnd), &bounds);

    let mut client = Some(SwarmClient::new(rt.clone(), id, false));
    let url_cs = CefString::from(target_url.as_str());
    let b_settings = CefBrowserSettings {
        background_color: 0xFF07060D,
        ..Default::default()
    };
    browser_host_create_browser(
        Some(&window_info),
        client.as_mut(),
        Some(&url_cs),
        Some(&b_settings),
        None,
        None,
    );
}

fn sleep_tab_on_ui(rt: &SharedRuntime, id: u64) {
    let can_sleep = {
        let Ok(st) = rt.app_state.lock() else { return };
        if st.active_tab_id == id {
            false
        } else if let Some(t) = st.tabs.iter().find(|t| t.id == id) {
            !t.sleeping && !t.url.starts_with("http://127.0.0.1:") && !t.url.starts_with("swarm://")
        } else {
            false
        }
    };
    if !can_sleep {
        return;
    }
    if let Some(browser) = rt.registry.lock().ok().and_then(|mut r| r.tabs.remove(&id)) {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }
    if let Ok(mut st) = rt.app_state.lock() {
        if let Some(t) = st.tabs.iter_mut().find(|t| t.id == id) {
            t.sleeping = true;
            t.is_loading = false;
            t.has_audio = false;
            t.hwnd = None;
        }
    }
}

fn sweep_idle_tabs_on_ui(rt: &SharedRuntime, force_game_mode: bool) {
    let now = now_epoch_secs();
    let to_sleep: Vec<u64> = {
        let Ok(st) = rt.app_state.lock() else { return };
        let mins = if st.game_mode {
            2u64
        } else {
            st.settings.tab_sleep_minutes as u64
        };
        if !force_game_mode && mins == 0 {
            return;
        }
        let max_idle_secs = mins.saturating_mul(60);
        let active_id = st.active_tab_id;
        st.tabs
            .iter()
            .filter(|t| {
                if t.id == active_id || t.sleeping || t.pinned || t.has_audio {
                    return false;
                }
                if t.url.starts_with("http://127.0.0.1:") || t.url.starts_with("swarm://") {
                    return false;
                }
                let lower = t.url.to_lowercase();
                if !force_game_mode
                    && st
                        .settings
                        .keep_alive_sites
                        .iter()
                        .any(|k| !k.is_empty() && lower.contains(&k.to_lowercase()))
                {
                    return false;
                }
                force_game_mode || now.saturating_sub(t.last_active) >= max_idle_secs
            })
            .map(|t| t.id)
            .collect()
    };
    for tid in to_sleep {
        sleep_tab_on_ui(rt, tid);
    }
}

fn notify_chrome_refresh(rt: &SharedRuntime) {
    let chrome = rt
        .registry
        .lock()
        .ok()
        .and_then(|r| r.chrome_browser.clone());
    if let Some(cb) = chrome {
        if let Some(frame) = cb.main_frame() {
            let js = CefString::from("if(typeof refresh==='function')refresh();");
            let u = CefString::from("swarm://refresh.js");
            frame.execute_java_script(Some(&js), Some(&u), 0);
        }
    }
}

fn spawn_tab_on_ui(rt: &SharedRuntime, url_opt: Option<String>, activate: bool) {
    let (parent_hwnd, tab_id, target_url) = {
        let parent_hwnd = rt.registry.lock().map(|r| r.parent_hwnd).unwrap_or(0);
        let Ok(mut st) = rt.app_state.lock() else { return };
        let tab_id = st.next_tab_id;
        st.next_tab_id += 1;
        let default_home = swarm_home::home_http_url(st.port, &st.token);
        let target_url = url_opt
            .filter(|u| !u.trim().is_empty())
            .unwrap_or(default_home);
        let init_title = if target_url.starts_with("http://127.0.0.1:") {
            "New Tab".to_string()
        } else {
            target_url.clone()
        };
        st.tabs.push(TabSummary {
            id: tab_id,
            title: init_title,
            url: target_url.clone(),
            is_loading: true,
            can_go_back: false,
            can_go_forward: false,
            muted: false,
            has_audio: false,
            volume: 100,
            speed: 1.0,
            pinned: false,
            sleeping: false,
            zoom_pct: 100,
            last_active: now_epoch_secs(),
            hwnd: None,
        });
        if activate || st.active_tab_id == 0 {
            st.active_tab_id = tab_id;
        }
        (parent_hwnd, tab_id, target_url)
    };

    if parent_hwnd == 0 {
        return;
    }
    let (w, h) = win_host::client_size(parent_hwnd);
    let ch = win_host::current_chrome_height();
    let bounds = Rect {
        x: 0,
        y: ch,
        width: w,
        height: (h - ch).max(1),
    };
    let window_info = WindowInfo {
        runtime_style: RuntimeStyle::ALLOY,
        ..Default::default()
    }
    .set_as_child(isize_to_cef_hwnd(parent_hwnd), &bounds);

    let mut client = Some(SwarmClient::new(rt.clone(), tab_id, false));
    let url_cs = CefString::from(target_url.as_str());
    let b_settings = CefBrowserSettings {
        background_color: 0xFF07060D,
        ..Default::default()
    };
    browser_host_create_browser(
        Some(&window_info),
        client.as_mut(),
        Some(&url_cs),
        Some(&b_settings),
        None,
        None,
    );
    let state_for_save = rt.app_state.clone();
    std::thread::spawn(move || {
        persist_session(&state_for_save);
    });
}

fn focus_active_browser(rt: &SharedRuntime) {
    win_host::focus_active_tab();
    if let Some(b) = active_browser(rt) {
        if let Some(host) = b.host() {
            host.set_focus(1);
        }
    }
}

fn sync_hidden_tabs(rt: &SharedRuntime, active_id: u64) {
    let list: Vec<(u64, Browser)> = rt
        .registry
        .lock()
        .ok()
        .map(|r| r.tabs.iter().map(|(&k, v)| (k, v.clone())).collect())
        .unwrap_or_default();
    for (tid, b) in list {
        if let Some(host) = b.host() {
            host.was_hidden(if tid == active_id { 0 } else { 1 });
        }
    }
}

fn switch_tab_on_ui(rt: &SharedRuntime, id: u64) {
    let now = now_epoch_secs();
    let (target_hwnd, needs_wake) = {
        let Ok(mut st) = rt.app_state.lock() else { return };
        let prev_id = st.active_tab_id;
        if let Some(prev) = st.tabs.iter_mut().find(|t| t.id == prev_id) {
            prev.last_active = now;
        }
        if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == id) {
            tab.last_active = now;
            let wake = tab.sleeping || tab.hwnd.is_none();
            let hwnd = tab.hwnd;
            st.active_tab_id = id;
            (hwnd, wake)
        } else {
            return;
        }
    };
    if needs_wake {
        wake_tab_on_ui(rt, id);
    } else if let Some(hwnd) = target_hwnd {
        win_host::show_active_tab(hwnd);
    }
    sync_hidden_tabs(rt, id);
    focus_active_browser(rt);
    persist_session(&rt.app_state);
}

fn close_tab_on_ui(rt: &SharedRuntime, id: u64) {
    let browser_opt = rt
        .registry
        .lock()
        .ok()
        .and_then(|mut r| r.tabs.remove(&id));

    let (dying_hwnd, next_active_hwnd, need_new_tab) = {
        let Ok(mut st) = rt.app_state.lock() else { return };
        let Some(old_idx) = st.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let dying = st.tabs[old_idx].hwnd;
        if (st.tabs[old_idx].url.starts_with("http://") || st.tabs[old_idx].url.starts_with("https://"))
            && !st.tabs[old_idx].url.starts_with("http://127.0.0.1:")
        {
            let u = st.tabs[old_idx].url.clone();
            st.closed_tabs.push(u);
            if st.closed_tabs.len() > 25 {
                st.closed_tabs.remove(0);
            }
        }
        st.tabs.remove(old_idx);
        if st.tabs.is_empty() {
            st.active_tab_id = 0;
            (dying, None, true)
        } else {
            if st.active_tab_id == id {
                let idx = old_idx.min(st.tabs.len() - 1);
                st.active_tab_id = st.tabs[idx].id;
            }
            let active_id = st.active_tab_id;
            let hwnd = st.tabs.iter().find(|t| t.id == active_id).and_then(|t| t.hwnd);
            (dying, hwnd, false)
        }
    };

    // Hide the closing tab and move focus to the next tab BEFORE tearing down the browser
    // so Win32 never leaves focus/capture on a dying child HWND.
    if let Some(h) = dying_hwnd {
        win_host::hide_hwnd(h);
    }

    if need_new_tab {
        spawn_tab_on_ui(rt, None, true);
    } else if let Some(hwnd) = next_active_hwnd {
        win_host::show_active_tab(hwnd);
        persist_session(&rt.app_state);
    } else {
        let active_id = rt.app_state.lock().ok().map(|s| s.active_tab_id).unwrap_or(0);
        if active_id != 0 {
            wake_tab_on_ui(rt, active_id);
        }
        persist_session(&rt.app_state);
    }

    if let Some(browser) = browser_opt {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }
}

fn active_browser(rt: &SharedRuntime) -> Option<Browser> {
    let active_id = rt.app_state.lock().ok()?.active_tab_id;
    rt.registry.lock().ok()?.tabs.get(&active_id).cloned()
}

wrap_task! {
    struct UiCommandTask {
        cmd: UiCommand,
        rt: SharedRuntime,
    }

    impl Task {
        fn execute(&self) {
            match &self.cmd {
                UiCommand::NewTab { url, activate } => spawn_tab_on_ui(&self.rt, url.clone(), *activate),
                UiCommand::SwitchTab { id } => switch_tab_on_ui(&self.rt, *id),
                UiCommand::CloseTab { id } => close_tab_on_ui(&self.rt, *id),
                UiCommand::CloseActiveTab => {
                    if let Some(id) = self.rt.app_state.lock().ok().map(|s| s.active_tab_id) {
                        if id != 0 {
                            close_tab_on_ui(&self.rt, id);
                        }
                    }
                }
                UiCommand::ReopenClosedTab => {
                    let url_opt = self
                        .rt
                        .app_state
                        .lock()
                        .ok()
                        .and_then(|mut s| s.closed_tabs.pop());
                    if let Some(u) = url_opt {
                        spawn_tab_on_ui(&self.rt, Some(u), true);
                    }
                }
                UiCommand::CycleTab { reverse } => {
                    let next_id = self.rt.app_state.lock().ok().and_then(|st| {
                        if st.tabs.len() < 2 {
                            return None;
                        }
                        let pos = st.tabs.iter().position(|t| t.id == st.active_tab_id).unwrap_or(0);
                        let next = if *reverse {
                            if pos == 0 { st.tabs.len() - 1 } else { pos - 1 }
                        } else {
                            (pos + 1) % st.tabs.len()
                        };
                        Some(st.tabs[next].id)
                    });
                    if let Some(id) = next_id {
                        switch_tab_on_ui(&self.rt, id);
                    }
                }
                UiCommand::SwitchTabIndex { index } => {
                    let target_id = self.rt.app_state.lock().ok().and_then(|st| {
                        if st.tabs.is_empty() {
                            return None;
                        }
                        let idx = if *index == 8 { st.tabs.len() - 1 } else { (*index).min(st.tabs.len() - 1) };
                        Some(st.tabs[idx].id)
                    });
                    if let Some(id) = target_id {
                        switch_tab_on_ui(&self.rt, id);
                    }
                }
                UiCommand::FocusAddressBar => {
                    win_host::focus_chrome();
                    let chrome = self.rt.registry.lock().ok().and_then(|r| r.chrome_browser.clone());
                    if let Some(cb) = chrome {
                        if let Some(frame) = cb.main_frame() {
                            let js = CefString::from("window.__swarmFocusAddr && window.__swarmFocusAddr();");
                            let u = CefString::from("swarm://focus_addr.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::ToggleMuteTab { id } => {
                    let browser_opt = self.rt.registry.lock().ok().and_then(|r| r.tabs.get(id).cloned());
                    if let Some(b) = browser_opt {
                        if let Some(host) = b.host() {
                            let next_muted = host.is_audio_muted() == 0;
                            host.set_audio_muted(if next_muted { 1 } else { 0 });
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == *id) {
                                    tab.muted = next_muted;
                                }
                            }
                        }
                    }
                }
                UiCommand::ToggleBookmarksBar => {
                    if let Ok(mut st) = self.rt.app_state.lock() {
                        st.settings.show_bookmarks_bar = !st.settings.show_bookmarks_bar;
                        let show = st.settings.show_bookmarks_bar;
                        let _ = save_settings(&st.settings);
                        win_host::set_chrome_height(if show {
                            win_host::CHROME_HEIGHT_WITH_BM
                        } else {
                            win_host::CHROME_HEIGHT_BASE
                        });
                    }
                }
                UiCommand::ZoomDelta { delta } => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(host) = b.host() {
                            let cur = host.zoom_level();
                            let next = (cur + *delta).clamp(-3.0, 5.0);
                            host.set_zoom_level(next);
                            let pct = (1.2_f64.powf(next) * 100.0).round().clamp(25.0, 300.0) as u32;
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                let aid = st.active_tab_id;
                                if let Some(t) = st.tabs.iter_mut().find(|t| t.id == aid) {
                                    t.zoom_pct = pct;
                                }
                            }
                        }
                    }
                }
                UiCommand::ZoomReset => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(host) = b.host() {
                            host.set_zoom_level(0.0);
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                let aid = st.active_tab_id;
                                if let Some(t) = st.tabs.iter_mut().find(|t| t.id == aid) {
                                    t.zoom_pct = 100;
                                }
                            }
                        }
                    }
                }
                UiCommand::FindInPage => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from(privacy::FIND_IN_PAGE_SCRIPT);
                            let u = CefString::from("swarm://find_in_page.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::TogglePiP => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from(privacy::PIP_TOGGLE_SCRIPT);
                            let u = CefString::from("swarm://pip_toggle.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::ToggleCalc => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from(privacy::MINI_CALCULATOR_SCRIPT);
                            let u = CefString::from("swarm://mini_calc.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::ToggleScratchpad => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from(privacy::SCRATCHPAD_SCRIPT);
                            let u = CefString::from("swarm://scratchpad.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::CopyCleanUrl => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let raw = CefString::from(&frame.url()).to_string();
                            let clean = privacy::strip_tracking_url(&raw);
                            let clean_json = serde_json::to_string(&clean).unwrap_or_else(|_| "\"\"".to_string());
                            let code = format!(
                                r#"(() => {{ const u = {clean_json}; try {{ navigator.clipboard.writeText(u); }} catch (_) {{}} let el = document.getElementById('__swarm_clean_toast'); if (!el) {{ el = document.createElement('div'); el.id = '__swarm_clean_toast'; el.style.cssText = 'position:fixed;bottom:24px;left:50%;transform:translateX(-50%);z-index:2147483647;background:rgba(15,18,26,0.94);color:#53fc18;border:1px solid rgba(145,70,255,0.5);border-radius:10px;padding:7px 14px;font:600 12px "Segoe UI",system-ui,sans-serif;box-shadow:0 8px 24px rgba(0,0,0,0.45);pointer-events:none;'; (document.body || document.documentElement).appendChild(el); }} el.textContent = 'Copied clean URL'; el.style.opacity = '1'; clearTimeout(el.__t); el.__t = setTimeout(() => {{ el.style.opacity = '0'; }}, 1700); }})();"#
                            );
                            let js = CefString::from(code.as_str());
                            let u = CefString::from("swarm://copy_clean_url.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::ToggleMuteMedia => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from(privacy::TOGGLE_MUTE_MEDIA_SCRIPT);
                            let u = CefString::from("swarm://toggle_mute.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::CycleSpeed => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from(privacy::CYCLE_SPEED_SCRIPT);
                            let u = CefString::from("swarm://cycle_speed.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::ToggleFullscreen => {
                    win_host::toggle_fullscreen();
                }
                UiCommand::ExitFullscreen => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let js = CefString::from("if (document.fullscreenElement && document.exitFullscreen) { document.exitFullscreen().catch(()=>{}); }");
                            let u = CefString::from("swarm://exit_fs.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                    win_host::set_fullscreen(false, false);
                }
                UiCommand::OpenHistory => {
                    let url = self.rt.app_state.lock().ok().map(|st| {
                        format!("{}#history", swarm_home::home_http_url(st.port, &st.token))
                    });
                    spawn_tab_on_ui(&self.rt, url, true);
                }
                UiCommand::OpenDownloads => {
                    let url = self.rt.app_state.lock().ok().map(|st| {
                        format!("{}#downloads", swarm_home::home_http_url(st.port, &st.token))
                    });
                    spawn_tab_on_ui(&self.rt, url, true);
                }
                UiCommand::BookmarkActive => {
                    if let Ok(mut st) = self.rt.app_state.lock() {
                        let active_id = st.active_tab_id;
                        if let Some(tab) = st.tabs.iter().find(|t| t.id == active_id).cloned() {
                            if (tab.url.starts_with("http://") || tab.url.starts_with("https://"))
                                && !tab.url.starts_with("http://127.0.0.1:")
                                && !st.bookmarks.iter().any(|b| b.url == tab.url)
                            {
                                let clean_title: String = if tab.title.trim().is_empty() {
                                    tab.url.clone()
                                } else {
                                    tab.title.trim().chars().take(48).collect()
                                };
                                st.bookmarks.push(bookmarks::BookmarkItem {
                                    id: uuid::Uuid::new_v4().to_string(),
                                    title: clean_title,
                                    url: tab.url,
                                });
                                bookmarks::save_bookmarks(&st.bookmarks);
                            }
                        }
                    }
                }
                UiCommand::ToggleMuteActive => {
                    let active_id = self.rt.app_state.lock().ok().map(|s| s.active_tab_id).unwrap_or(0);
                    if active_id != 0 {
                        let mut task = UiCommandTask::new(UiCommand::ToggleMuteTab { id: active_id }, self.rt.clone());
                        let _ = post_task(ThreadId::UI, Some(&mut task));
                    }
                }
                UiCommand::ToggleForceDark => {
                    let (apply_now, b_opt) = {
                        let mut enable = false;
                        if let Ok(mut st) = self.rt.app_state.lock() {
                            let active_id = st.active_tab_id;
                            let active_url = st
                                .tabs
                                .iter()
                                .find(|t| t.id == active_id)
                                .map(|t| t.url.clone())
                                .unwrap_or_default();
                            if let Ok(parsed) = url::Url::parse(&active_url) {
                                if let Some(host) = parsed.host_str().map(|h| h.to_lowercase()) {
                                    if host != "127.0.0.1" {
                                        if let Some(pos) = st.settings.force_dark_sites.iter().position(|d| d == &host) {
                                            st.settings.force_dark_sites.remove(pos);
                                            enable = false;
                                        } else {
                                            st.settings.force_dark_sites.push(host);
                                            enable = true;
                                        }
                                        let _ = save_settings(&st.settings);
                                    }
                                }
                            }
                        }
                        (enable, active_browser(&self.rt))
                    };
                    if let Some(b) = b_opt {
                        if let Some(frame) = b.main_frame() {
                            let js = if apply_now {
                                privacy::FORCE_DARK_APPLY_SCRIPT
                            } else {
                                privacy::FORCE_DARK_REMOVE_SCRIPT
                            };
                            let cs = CefString::from(js);
                            let u = CefString::from("swarm://force_dark.js");
                            frame.execute_java_script(Some(&cs), Some(&u), 0);
                        }
                    }
                }
                UiCommand::SetActiveVolume { percent } => {
                    let pct = *percent;
                    if let Ok(mut st) = self.rt.app_state.lock() {
                        let aid = st.active_tab_id;
                        if let Some(t) = st.tabs.iter_mut().find(|t| t.id == aid) {
                            t.volume = pct;
                        }
                    }
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let script = privacy::volume_boost_script(pct);
                            let cs = CefString::from(script.as_str());
                            let u = CefString::from("swarm://volume_boost.js");
                            frame.execute_java_script(Some(&cs), Some(&u), 0);
                        }
                    }
                }
                UiCommand::OpenCommandPalette => {
                    win_host::focus_chrome();
                    let chrome = self.rt.registry.lock().ok().and_then(|r| r.chrome_browser.clone());
                    if let Some(cb) = chrome {
                        if let Some(frame) = cb.main_frame() {
                            let js = CefString::from("window.__swarmOpenCmd && window.__swarmOpenCmd();");
                            let u = CefString::from("swarm://open_cmd.js");
                            frame.execute_java_script(Some(&js), Some(&u), 0);
                        }
                    }
                }
                UiCommand::SetActiveSpeed { rate } => {
                    let r = *rate;
                    if let Ok(mut st) = self.rt.app_state.lock() {
                        let aid = st.active_tab_id;
                        if let Some(t) = st.tabs.iter_mut().find(|t| t.id == aid) {
                            t.speed = r;
                        }
                    }
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let script = format!(
                                "(() => {{ const r = {r:.2}; document.querySelectorAll('video,audio').forEach(m => {{ try {{ m.playbackRate = r; }} catch(_){{}} }}); window.__swarmSpeed = r; }})();"
                            );
                            let cs = CefString::from(script.as_str());
                            let u = CefString::from("swarm://video_speed.js");
                            frame.execute_java_script(Some(&cs), Some(&u), 0);
                        }
                    }
                }
                UiCommand::TogglePinTab { id } => {
                    let target = *id;
                    if let Ok(mut st) = self.rt.app_state.lock() {
                        if let Some(pos) = st.tabs.iter().position(|t| t.id == target) {
                            let next_pin = !st.tabs[pos].pinned;
                            st.tabs[pos].pinned = next_pin;
                            let tab = st.tabs.remove(pos);
                            let insert_at = st.tabs.iter().take_while(|t| t.pinned).count();
                            st.tabs.insert(insert_at, tab);
                        }
                    }
                }
                UiCommand::SleepTab { id } => {
                    sleep_tab_on_ui(&self.rt, *id);
                }
                UiCommand::ToggleGameMode => {
                    let turned_on = if let Ok(mut st) = self.rt.app_state.lock() {
                        st.game_mode = !st.game_mode;
                        st.game_mode
                    } else {
                        false
                    };
                    if turned_on {
                        sweep_idle_tabs_on_ui(&self.rt, true);
                    }
                }
                UiCommand::SweepIdleTabs => {
                    sweep_idle_tabs_on_ui(&self.rt, false);
                }
                UiCommand::DestroyChildHwnd { hwnd } => win_host::destroy_child_hwnd(*hwnd),
                UiCommand::SyncActiveZoom => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(host) = b.host() {
                            let z = host.zoom_level();
                            let pct = if z.abs() < 0.01 {
                                100u32
                            } else {
                                (1.2_f64.powf(z) * 100.0).round().clamp(25.0, 300.0) as u32
                            };
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                let aid = st.active_tab_id;
                                if let Some(t) = st.tabs.iter_mut().find(|t| t.id == aid) {
                                    if t.zoom_pct != pct {
                                        t.zoom_pct = pct;
                                    }
                                }
                            }
                        }
                    }
                }
                UiCommand::ReloadTab { id } => {
                    let b_opt = self.rt.registry.lock().ok().and_then(|r| r.tabs.get(id).cloned());
                    if let Some(b) = b_opt {
                        b.reload();
                    } else {
                        wake_tab_on_ui(&self.rt, *id);
                    }
                }
                UiCommand::MuteOtherTabs { keep_id } => {
                    let list: Vec<(u64, Browser)> = self
                        .rt
                        .registry
                        .lock()
                        .ok()
                        .map(|r| r.tabs.iter().filter(|(&tid, _)| tid != *keep_id).map(|(&k, v)| (k, v.clone())).collect())
                        .unwrap_or_default();
                    let mut muted_ids = Vec::new();
                    for (tid, b) in list {
                        if let Some(host) = b.host() {
                            host.set_audio_muted(1);
                            muted_ids.push(tid);
                        }
                    }
                    if let Ok(mut st) = self.rt.app_state.lock() {
                        for t in &mut st.tabs {
                            if muted_ids.contains(&t.id) {
                                t.muted = true;
                            }
                        }
                    }
                }
                UiCommand::DownloadControl { id, action } => {
                    let dl_id = *id;
                    let act = action.as_str();
                    match act {
                        "pause" => {
                            if let Some(cb) = self.rt.registry.lock().ok().and_then(|r| r.dl_callbacks.get(&dl_id).cloned()) {
                                cb.pause();
                            }
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                if let Some(d) = st.downloads.iter_mut().find(|d| d.id == dl_id) {
                                    d.paused = true;
                                    d.stalled = false;
                                    d.speed_bps = 0;
                                }
                            }
                        }
                        "resume" => {
                            if let Some(cb) = self.rt.registry.lock().ok().and_then(|r| r.dl_callbacks.get(&dl_id).cloned()) {
                                cb.resume();
                            }
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                if let Some(d) = st.downloads.iter_mut().find(|d| d.id == dl_id) {
                                    d.paused = false;
                                    d.stalled = false;
                                    d.last_progress_ms = now_epoch_ms();
                                }
                            }
                        }
                        "cancel" => {
                            if let Some(cb) = self.rt.registry.lock().ok().and_then(|mut r| r.dl_callbacks.remove(&dl_id)) {
                                cb.cancel();
                            }
                            if let Ok(mut st) = self.rt.app_state.lock() {
                                if let Some(d) = st.downloads.iter_mut().find(|d| d.id == dl_id) {
                                    d.canceled = true;
                                    d.in_progress = false;
                                    d.paused = false;
                                    d.stalled = false;
                                    d.speed_bps = 0;
                                }
                                local_api::save_downloads_history(&st.downloads);
                            }
                        }
                        "retry" => {
                            let retry_url = if let Ok(mut st) = self.rt.app_state.lock() {
                                if let Some(d) = st.downloads.iter_mut().find(|d| d.id == dl_id) {
                                    let u = d.url.clone();
                                    d.canceled = true;
                                    d.in_progress = false;
                                    d.paused = false;
                                    d.stalled = false;
                                    d.speed_bps = 0;
                                    Some(u)
                                } else {
                                    None
                                }
                            } else {
                                None
                            };
                            if let Some(cb) = self.rt.registry.lock().ok().and_then(|mut r| r.dl_callbacks.remove(&dl_id)) {
                                cb.cancel();
                            }
                            if let Some(u) = retry_url {
                                if !u.trim().is_empty() {
                                    spawn_tab_on_ui(&self.rt, Some(u), false);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                UiCommand::DuplicateTab { id } => {
                    let dup_url = self
                        .rt
                        .app_state
                        .lock()
                        .ok()
                        .and_then(|st| st.tabs.iter().find(|t| t.id == *id).map(|t| t.url.clone()));
                    if let Some(u) = dup_url {
                        spawn_tab_on_ui(&self.rt, Some(u), true);
                    }
                }
                UiCommand::CloseOtherTabs { id } => {
                    let keep = *id;
                    let to_close: Vec<u64> = self
                        .rt
                        .app_state
                        .lock()
                        .ok()
                        .map(|st| {
                            st.tabs
                                .iter()
                                .filter(|t| t.id != keep && !t.pinned)
                                .map(|t| t.id)
                                .collect()
                        })
                        .unwrap_or_default();
                    for tid in to_close {
                        close_tab_on_ui(&self.rt, tid);
                    }
                    switch_tab_on_ui(&self.rt, keep);
                }
                UiCommand::ReorderTab { from_id, to_id } => {
                    let (f, t) = (*from_id, *to_id);
                    if f != t {
                        if let Ok(mut st) = self.rt.app_state.lock() {
                            if let (Some(from_idx), Some(to_idx)) = (
                                st.tabs.iter().position(|x| x.id == f),
                                st.tabs.iter().position(|x| x.id == t),
                            ) {
                                let item = st.tabs.remove(from_idx);
                                st.tabs.insert(to_idx, item);
                            }
                        }
                    }
                }
                UiCommand::NavigateActive { url } => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let cs = CefString::from(url.as_str());
                            frame.load_url(Some(&cs));
                        }
                    }
                    focus_active_browser(&self.rt);
                }
                UiCommand::GoBack => {
                    if let Some(b) = active_browser(&self.rt) {
                        b.go_back();
                    }
                }
                UiCommand::GoForward => {
                    if let Some(b) = active_browser(&self.rt) {
                        b.go_forward();
                    }
                }
                UiCommand::Reload => {
                    if let Some(b) = active_browser(&self.rt) {
                        b.reload();
                    }
                }
            }
        }
    }
}

wrap_resource_request_handler! {
    struct SwarmResourceRequestHandler {
        rt: SharedRuntime,
        is_chrome: bool,
    }

    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
            if self.is_chrome {
                return ReturnValue::CONTINUE;
            }
            let Some(req) = request else {
                return ReturnValue::CONTINUE;
            };
            let url = CefString::from(&req.url()).to_string();
            if url.is_empty()
                || url.starts_with("data:")
                || url.starts_with("blob:")
                || url.starts_with("about:")
                || url.starts_with("file:")
                || url.starts_with("chrome://")
                || url.starts_with("devtools://")
                || url.starts_with("http://127.0.0.1:")
                || url.starts_with("https://static-cdn.jtvnw.net/")
                || url.starts_with("https://cdn.7tv.app/")
                || url.starts_with("https://i.ytimg.com/")
                || url.starts_with("https://yt3.ggpht.com/")
                || url.starts_with("https://fonts.gstatic.com/")
                || url.starts_with("https://fonts.googleapis.com/")
                || url.starts_with("https://assets.twitch.tv/")
                || url.starts_with("https://yt3.googleusercontent.com/")
                || url.starts_with("https://lh3.googleusercontent.com/")
                || url.starts_with("https://avatars.githubusercontent.com/")
                || url.starts_with("https://pbs.twimg.com/")
                || url.starts_with("https://abs.twimg.com/")
                || url.starts_with("wss://irc-ws.chat.twitch.tv/")
                || url.starts_with("wss://pubsub-edge.twitch.tv/")
                || is_auth_host(&url)
            {
                return ReturnValue::CONTINUE;
            }
            let req_type = req.resource_type();

            if matches!(req_type, cef::ResourceType::MAIN_FRAME)
                && (url.starts_with("http://") || url.starts_with("https://"))
            {
                if let Ok(mut st) = self.rt.app_state.lock() {
                    st.history.record(&url, &url);
                }
            }

            let source_url = frame
                .map(|f| CefString::from(&f.url()).to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| url.clone());

            if is_auth_host(&source_url) {
                return ReturnValue::CONTINUE;
            }

            let rt_str = map_resource_type(req_type);
            if let Ok(engine) = self.rt.adblock.lock() {
                if engine.is_enabled()
                    && !engine.is_whitelisted(&source_url)
                    && (is_known_ad_url(&url) || engine.should_block(&url, &source_url, rt_str))
                {
                    stats::inc_ads_blocked();
                    return ReturnValue::CANCEL;
                }
            }
            ReturnValue::CONTINUE
        }
    }
}

wrap_download_handler! {
    struct SwarmDownloadHandler {
        rt: SharedRuntime,
        tab_id: u64,
    }

    impl DownloadHandler {
        fn can_download(
            &self,
            _browser: Option<&mut Browser>,
            _url: Option<&CefString>,
            _request_method: Option<&CefString>,
        ) -> i32 {
            1
        }

        fn on_before_download(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            suggested_name: Option<&CefString>,
            callback: Option<&mut BeforeDownloadCallback>,
        ) -> i32 {
            let Some(cb) = callback else { return 0 };
            let dl_dir = self
                .rt
                .app_state
                .lock()
                .map(|s| s.settings.download_dir.clone())
                .unwrap_or_else(|_| ".".to_string());
            let name = suggested_name
                .map(|s| s.to_string())
                .unwrap_or_else(|| "download.bin".to_string());
            let dest = unique_download_path(&dl_dir, &name);
            let dest_str = dest.to_string_lossy().to_string();

            let mut switch_back_to: Option<(local_api::UiDispatcher, u64)> = None;

            if let Some(item) = download_item {
                let id = item.id();
                let url = CefString::from(&item.url()).to_string();
                let filename = dest
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&name)
                    .to_string();
                if let Ok(mut st) = self.rt.app_state.lock() {
                    let is_blank_dl_tab = st.tabs.len() > 1
                        && st
                            .tabs
                            .iter()
                            .find(|t| t.id == self.tab_id)
                            .map(|t| !t.can_go_back && !t.url.starts_with("http://127.0.0.1:"))
                            .unwrap_or(false);
                    let auto_close_tab_id = if is_blank_dl_tab {
                        if let Some(other_id) = st.tabs.iter().find(|t| t.id != self.tab_id).map(|t| t.id) {
                            if let Some(disp) = st.ui_dispatch.clone() {
                                switch_back_to = Some((disp, other_id));
                            }
                        }
                        Some(self.tab_id)
                    } else {
                        None
                    };
                    st.downloads.insert(
                        0,
                        DownloadEntry {
                            id,
                            filename,
                            full_path: dest_str.clone(),
                            url,
                            received_bytes: 0,
                            total_bytes: item.total_bytes(),
                            percent: 0,
                            complete: false,
                            canceled: false,
                            in_progress: true,
                            paused: false,
                            stalled: false,
                            speed_bps: 0,
                            last_progress_ms: now_epoch_ms(),
                            auto_close_tab_id,
                        },
                    );
                    if st.downloads.len() > 50 {
                        st.downloads.truncate(50);
                    }
                    local_api::save_downloads_history(&st.downloads);
                }
            }

            let cs = CefString::from(dest_str.as_str());
            cb.cont(Some(&cs), 0);

            if let Some((disp, other_id)) = switch_back_to {
                disp(UiCommand::SwitchTab { id: other_id });
            }
            1
        }

        fn on_download_updated(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            callback: Option<&mut DownloadItemCallback>,
        ) {
            let Some(item) = download_item else { return };
            let id = item.id();
            let received = item.received_bytes();
            let total = item.total_bytes();
            let pct = item.percent_complete();
            let raw_complete = item.is_complete() != 0;
            let canceled = item.is_canceled() != 0;
            let raw_in_progress = item.is_in_progress() != 0;
            let is_done = raw_complete
                || (!canceled && !raw_in_progress && (pct >= 100 || (total > 0 && received >= total)));

            if let Ok(mut reg) = self.rt.registry.lock() {
                if is_done || canceled {
                    reg.dl_callbacks.remove(&id);
                } else if let Some(cb) = callback {
                    reg.dl_callbacks.insert(id, cb.clone());
                }
            }

            let now = now_epoch_ms();
            let mut close_tab_cmd: Option<(local_api::UiDispatcher, u64)> = None;

            if let Ok(mut st) = self.rt.app_state.lock() {
                let mut close_tid: Option<u64> = None;
                if let Some(entry) = st.downloads.iter_mut().find(|d| d.id == id) {
                    let prev_bytes = entry.received_bytes;
                    let prev_ms = entry.last_progress_ms;
                    let mut final_received = received;
                    let mut final_total = total;
                    if is_done {
                        if let Ok(meta) = std::fs::metadata(&entry.full_path) {
                            let disk_len = meta.len() as i64;
                            if disk_len > final_received {
                                final_received = disk_len;
                            }
                            if final_total <= 0 || disk_len > final_total {
                                final_total = disk_len;
                            }
                        } else if final_total <= 0 && final_received > 0 {
                            final_total = final_received;
                        }
                    }

                    if final_received > prev_bytes {
                        let dt_ms = now.saturating_sub(prev_ms).max(1);
                        let delta = final_received.saturating_sub(prev_bytes);
                        entry.speed_bps = ((delta as i128 * 1000) / dt_ms as i128) as i64;
                        entry.last_progress_ms = now;
                        entry.stalled = false;
                    } else if raw_in_progress && !is_done && !canceled && !entry.paused {
                        if now.saturating_sub(prev_ms) > 6000 {
                            entry.stalled = true;
                            entry.speed_bps = 0;
                        }
                    }

                    entry.received_bytes = final_received;
                    entry.total_bytes = final_total;
                    entry.percent = if is_done { 100 } else { pct };
                    entry.complete = is_done;
                    entry.canceled = canceled;
                    entry.in_progress = raw_in_progress && !is_done && !canceled;
                    if is_done || canceled {
                        entry.paused = false;
                        entry.stalled = false;
                        entry.speed_bps = 0;
                        close_tid = entry.auto_close_tab_id.take();
                    }
                }
                if is_done || canceled {
                    local_api::save_downloads_history(&st.downloads);
                }
                if let Some(tid) = close_tid {
                    if st.tabs.len() > 1 {
                        if let Some(disp) = st.ui_dispatch.clone() {
                            close_tab_cmd = Some((disp, tid));
                        }
                    }
                }
            }

            if let Some((disp, tid)) = close_tab_cmd {
                disp(UiCommand::CloseTab { id: tid });
            }
        }
    }
}

wrap_display_handler! {
    struct SwarmDisplayHandler {
        rt: SharedRuntime,
        tab_id: u64,
        is_chrome: bool,
    }

    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            if self.is_chrome {
                return;
            }
            let Some(t) = title else { return };
            let raw_text = t.to_string();
            if raw_text.is_empty() {
                return;
            }
            let audio_mark = "\u{200B}\u{200C}";
            let is_playing = raw_text.starts_with(audio_mark);
            let text = raw_text.trim_start_matches(audio_mark).to_string();
            if let Ok(mut st) = self.rt.app_state.lock() {
                if let Some(tab) = st.tabs.iter_mut().find(|tab| tab.id == self.tab_id) {
                    tab.has_audio = is_playing;
                    if !text.is_empty() {
                        tab.title = if text == "Swarm" && tab.url.starts_with("http://127.0.0.1:") {
                            "New Tab".to_string()
                        } else {
                            text
                        };
                    }
                }
            }
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if self.is_chrome {
                return;
            }
            if let Some(f) = frame {
                if f.is_main() == 0 {
                    return;
                }
            }
            let Some(u) = url else { return };
            let url_str = u.to_string();
            if let Ok(mut st) = self.rt.app_state.lock() {
                if let Some(tab) = st.tabs.iter_mut().find(|tab| tab.id == self.tab_id) {
                    if tab.url != url_str {
                        tab.has_audio = false;
                    }
                    tab.url = url_str;
                }
            }
            persist_session(&self.rt.app_state);
        }

        fn on_fullscreen_mode_change(
            &self,
            browser: Option<&mut Browser>,
            fullscreen: i32,
        ) {
            if self.is_chrome {
                return;
            }
            let entering = fullscreen != 0;
            win_host::set_fullscreen(entering, entering);
            win_host::focus_active_tab();
            if let Some(b) = browser {
                if let Some(frame) = b.main_frame() {
                    let js = CefString::from(if entering {
                        privacy::FULLSCREEN_TOAST_SCRIPT
                    } else {
                        privacy::FULLSCREEN_EXIT_FADE_SCRIPT
                    });
                    let u = CefString::from("swarm://fs_fade.js");
                    frame.execute_java_script(Some(&js), Some(&u), 0);
                }
                if let Some(host) = b.host() {
                    host.set_focus(1);
                }
            }
        }
    }
}

wrap_load_handler! {
    struct SwarmLoadHandler {
        rt: SharedRuntime,
        tab_id: u64,
        is_chrome: bool,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: i32,
            can_go_back: i32,
            can_go_forward: i32,
        ) {
            if self.is_chrome {
                return;
            }
            if let Ok(mut st) = self.rt.app_state.lock() {
                if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == self.tab_id) {
                    tab.is_loading = is_loading != 0;
                    tab.can_go_back = can_go_back != 0;
                    tab.can_go_forward = can_go_forward != 0;
                }
            }
        }

        fn on_load_start(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _transition_type: TransitionType,
        ) {
            if self.is_chrome {
                return;
            }
            let Some(frame) = frame else { return };
            let url = CefString::from(&frame.url()).to_string();
            if frame.is_main() == 0 {
                // Allow 7TV emotes in Twitch embed chat iframes & adblock in embedded Twitch players (Multistream)
                let is_tw_chat = url.contains("twitch.tv/embed/") && url.contains("/chat");
                let is_tw_player = url.contains("player.twitch.tv/");
                if is_tw_chat || is_tw_player {
                    if let Ok(settings) = self.rt.app_state.lock().map(|st| st.settings.clone()) {
                        if is_tw_chat && settings.enable_seventv {
                            let sv_cs = CefString::from(SEVENTV_SCRIPT);
                            let sv_url = CefString::from("swarm://seventv.js");
                            frame.execute_java_script(Some(&sv_cs), Some(&sv_url), 0);
                        }
                        if is_tw_player && settings.enable_adblock && settings.enable_twitch_adblock {
                            let tw_cs = CefString::from(privacy::TWITCH_ADBLOCK_SCRIPT);
                            let tw_url = CefString::from("swarm://tw_adblock.js");
                            frame.execute_java_script(Some(&tw_cs), Some(&tw_url), 0);
                        }
                    }
                }
                return;
            }
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return;
            }
            let settings = self
                .rt
                .app_state
                .lock()
                .map(|st| st.settings.clone())
                .unwrap_or_default();
            if settings.enable_adblock {
                let is_wl = self
                    .rt
                    .adblock
                    .lock()
                    .map(|ab| ab.is_whitelisted(&url))
                    .unwrap_or(false);
                if !is_wl && url.contains("youtube.com") {
                    let yt_cs = CefString::from(privacy::YOUTUBE_ADBLOCK_SCRIPT);
                    let yt_url = CefString::from("swarm://yt_adblock_early.js");
                    frame.execute_java_script(Some(&yt_cs), Some(&yt_url), 0);
                }
                if !is_wl && settings.enable_twitch_adblock && url.contains("twitch.tv") {
                    let tw_cs = CefString::from(privacy::TWITCH_ADBLOCK_SCRIPT);
                    let tw_url = CefString::from("swarm://tw_adblock_early.js");
                    frame.execute_java_script(Some(&tw_cs), Some(&tw_url), 0);
                }
            }
            if let Ok(parsed) = url::Url::parse(&url) {
                if let Some(host) = parsed.host_str().map(|h| h.to_lowercase()) {
                    if settings.force_dark_sites.iter().any(|d| d == &host) {
                        let dk_cs = CefString::from(privacy::FORCE_DARK_APPLY_SCRIPT);
                        let dk_url = CefString::from("swarm://force_dark_early.js");
                        frame.execute_java_script(Some(&dk_cs), Some(&dk_url), 0);
                    }
                }
            }
        }

        fn on_load_end(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _http_status_code: i32,
        ) {
            if self.is_chrome {
                return;
            }
            let Some(frame) = frame else { return };
            if frame.is_main() == 0 {
                let sf_url = CefString::from(&frame.url()).to_string();
                let is_tw_chat = sf_url.contains("twitch.tv/embed/") && sf_url.contains("/chat");
                let is_tw_player = sf_url.contains("player.twitch.tv/");
                if is_tw_chat || is_tw_player {
                    if let Ok(settings) = self.rt.app_state.lock().map(|st| st.settings.clone()) {
                        if is_tw_chat && settings.enable_seventv {
                            let sv_cs = CefString::from(SEVENTV_SCRIPT);
                            let sv_url = CefString::from("swarm://seventv.js");
                            frame.execute_java_script(Some(&sv_cs), Some(&sv_url), 0);
                        }
                        if is_tw_player && settings.enable_adblock && settings.enable_twitch_adblock {
                            let tw_cs = CefString::from(privacy::TWITCH_ADBLOCK_SCRIPT);
                            let tw_url = CefString::from("swarm://tw_adblock.js");
                            frame.execute_java_script(Some(&tw_cs), Some(&tw_url), 0);
                        }
                    }
                }
                return;
            }
            let url = CefString::from(&frame.url()).to_string();
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return;
            }
            if url.starts_with("http://127.0.0.1:") {
                return;
            }

            let vk_cs = CefString::from(privacy::VIDEO_KEYS_SCRIPT);
            let vk_url = CefString::from("swarm://video_keys.js");
            frame.execute_java_script(Some(&vk_cs), Some(&vk_url), 0);

            let settings = match self.rt.app_state.lock() {
                Ok(st) => st.settings.clone(),
                Err(_) => return,
            };

            if settings.enable_adblock && url.contains("youtube.com") {
                let is_wl = self
                    .rt
                    .adblock
                    .lock()
                    .map(|ab| ab.is_whitelisted(&url))
                    .unwrap_or(false);
                if !is_wl {
                    let yt_cs = CefString::from(privacy::YOUTUBE_ADBLOCK_SCRIPT);
                    let yt_url = CefString::from("swarm://yt_adblock.js");
                    frame.execute_java_script(Some(&yt_cs), Some(&yt_url), 0);
                }
            }
            if settings.enable_sponsorblock && url.contains("youtube.com") {
                let sb_cs = CefString::from(privacy::SPONSORBLOCK_SCRIPT);
                let sb_url = CefString::from("swarm://sponsorblock.js");
                frame.execute_java_script(Some(&sb_cs), Some(&sb_url), 0);
            }
            if url.contains("youtube.com") {
                let ysk_cs = CefString::from(privacy::YOUTUBE_SHORTCUTS_FIX_SCRIPT);
                let ysk_url = CefString::from("swarm://yt_shortcuts.js");
                frame.execute_java_script(Some(&ysk_cs), Some(&ysk_url), 0);
            }
            if settings.youtube_auto_max_quality && url.contains("youtube.com") {
                let q_cs = CefString::from(privacy::YOUTUBE_AUTO_QUALITY_SCRIPT);
                let q_url = CefString::from("swarm://yt_auto_quality.js");
                frame.execute_java_script(Some(&q_cs), Some(&q_url), 0);
            }
            if settings.enable_adblock && settings.enable_twitch_adblock && url.contains("twitch.tv") {
                let is_wl = self
                    .rt
                    .adblock
                    .lock()
                    .map(|ab| ab.is_whitelisted(&url))
                    .unwrap_or(false);
                if !is_wl {
                    let tw_cs = CefString::from(privacy::TWITCH_ADBLOCK_SCRIPT);
                    let tw_url = CefString::from("swarm://tw_adblock.js");
                    frame.execute_java_script(Some(&tw_cs), Some(&tw_url), 0);
                }
            }
            if let Ok(parsed) = url::Url::parse(&url) {
                if let Some(host) = parsed.host_str().map(|h| h.to_lowercase()) {
                    if settings.force_dark_sites.iter().any(|d| d == &host) {
                        let dk_cs = CefString::from(privacy::FORCE_DARK_APPLY_SCRIPT);
                        let dk_url = CefString::from("swarm://force_dark.js");
                        frame.execute_java_script(Some(&dk_cs), Some(&dk_url), 0);
                    }
                }
            }
            if (url.starts_with("http://") || url.starts_with("https://")) && !url.starts_with("http://127.0.0.1:") {
                let aud_cs = CefString::from(privacy::AUDIO_DETECT_SCRIPT);
                let aud_url = CefString::from("swarm://audio_detect.js");
                frame.execute_java_script(Some(&aud_cs), Some(&aud_url), 0);
                let sv_cs = CefString::from(privacy::SHIFT_SCROLL_VOLUME_SCRIPT);
                let sv_url = CefString::from("swarm://shift_scroll_vol.js");
                frame.execute_java_script(Some(&sv_cs), Some(&sv_url), 0);
                if settings.ui_sounds_enabled && settings.ui_sound_typing {
                    let ts_code = privacy::typing_sfx_script(&settings.ui_sounds_pack, settings.ui_sounds_volume);
                    let ts_cs = CefString::from(ts_code.as_str());
                    let ts_url = CefString::from("swarm://typing_sfx.js");
                    frame.execute_java_script(Some(&ts_cs), Some(&ts_url), 0);
                }
                if !is_auth_host(&url) {
                    let ctx_script = privacy::custom_context_menu_script(&settings.search_engine);
                    let ctx_cs = CefString::from(ctx_script.as_str());
                    let ctx_url = CefString::from("swarm://ctx_menu.js");
                    frame.execute_java_script(Some(&ctx_cs), Some(&ctx_url), 0);
                }
            }
            if settings.enable_seventv && url.contains("twitch.tv") {
                let sv_cs = CefString::from(SEVENTV_SCRIPT);
                let sv_url = CefString::from("swarm://seventv.js");
                frame.execute_java_script(Some(&sv_cs), Some(&sv_url), 0);
            }
            if settings.enable_twitch_autoclaim && url.contains("twitch.tv") {
                let tc_cs = CefString::from(privacy::TWITCH_AUTOCLAIM_SCRIPT);
                let tc_url = CefString::from("swarm://twitch_autoclaim.js");
                frame.execute_java_script(Some(&tc_cs), Some(&tc_url), 0);
            }
            if settings.enable_cookie_dismisser {
                let cd_cs = CefString::from(privacy::COOKIE_DISMISSER_SCRIPT);
                let cd_url = CefString::from("swarm://cookie_dismisser.js");
                frame.execute_java_script(Some(&cd_cs), Some(&cd_url), 0);
            }
        }
    }
}

wrap_request_handler! {
    struct SwarmRequestHandler {
        rt: SharedRuntime,
        is_chrome: bool,
    }

    impl RequestHandler {
        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: i32,
            _is_download: i32,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut i32>,
        ) -> Option<ResourceRequestHandler> {
            Some(SwarmResourceRequestHandler::new(
                self.rt.clone(),
                self.is_chrome,
            ))
        }

        fn on_open_urlfrom_tab(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            target_url: Option<&CefString>,
            target_disposition: WindowOpenDisposition,
            _user_gesture: i32,
        ) -> i32 {
            if self.is_chrome {
                return 0;
            }
            let Some(url_cs) = target_url else {
                return 0;
            };
            let target = url_cs.to_string();
            if target.starts_with("http://") || target.starts_with("https://") {
                let activate = !matches!(target_disposition, WindowOpenDisposition::NEW_BACKGROUND_TAB);
                let mut task = UiCommandTask::new(
                    UiCommand::NewTab {
                        url: Some(target),
                        activate,
                    },
                    self.rt.clone(),
                );
                let _ = post_task(ThreadId::UI, Some(&mut task));
                return 1;
            }
            0
        }
    }
}

wrap_life_span_handler! {
    struct SwarmLifeSpanHandler {
        rt: SharedRuntime,
        tab_id: u64,
        is_chrome: bool,
    }

    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let Some(b) = browser else { return };
            let hwnd = b
                .host()
                .map(|h| cef_hwnd_to_isize(h.window_handle()))
                .unwrap_or(0);

            if self.is_chrome {
                if let Ok(mut reg) = self.rt.registry.lock() {
                    reg.chrome_browser = Some(b.clone());
                }
                win_host::set_chrome_hwnd(hwnd);
                return;
            }

            if let Ok(mut reg) = self.rt.registry.lock() {
                reg.tabs.insert(self.tab_id, b.clone());
            }

            let is_active = if let Ok(mut st) = self.rt.app_state.lock() {
                if let Some(tab) = st.tabs.iter_mut().find(|t| t.id == self.tab_id) {
                    tab.hwnd = Some(hwnd);
                }
                st.active_tab_id == self.tab_id
            } else {
                false
            };

            if is_active {
                win_host::show_active_tab(hwnd);
            } else {
                win_host::hide_hwnd(hwnd);
            }
            notify_chrome_refresh(&self.rt);
        }

        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _popup_id: i32,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            _user_gesture: i32,
            _popup_features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut CefBrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut i32>,
        ) -> i32 {
            let Some(url_cs) = target_url else {
                return 0;
            };
            let target = url_cs.to_string();
            let source = frame
                .map(|f| CefString::from(&f.url()).to_string())
                .unwrap_or_else(|| target.clone());

            // Always allow real popups (with intact window.opener) for OAuth / Sign-In flows
            // such as "Continue with Google" (Firebase, Supabase, Auth0, GSI, Twitch, Discord, etc.)
            // and explicit NEW_POPUP windows (so postMessage / window.close work properly).
            let is_oauth = target.is_empty()
                || target == "about:blank"
                || is_auth_host(&target)
                || contains_ascii_ci(&target, "/oauth")
                || contains_ascii_ci(&target, "client_id=")
                || _target_disposition == WindowOpenDisposition::NEW_POPUP;

            if is_oauth {
                return 0;
            }

            if let Ok(engine) = self.rt.adblock.lock() {
                if engine.is_enabled()
                    && !engine.is_whitelisted(&source)
                    && engine.should_block(&target, &source, "document")
                {
                    return 1;
                }
            }
            if !self.is_chrome && (target.starts_with("http://") || target.starts_with("https://")) {
                let activate = !matches!(_target_disposition, WindowOpenDisposition::NEW_BACKGROUND_TAB);
                let mut task = UiCommandTask::new(
                    UiCommand::NewTab {
                        url: Some(target),
                        activate,
                    },
                    self.rt.clone(),
                );
                let _ = post_task(ThreadId::UI, Some(&mut task));
                return 1;
            }
            0
        }

        fn do_close(&self, browser: Option<&mut Browser>) -> i32 {
            if !self.is_chrome {
                if let Some(b) = browser {
                    if let Some(host) = b.host() {
                        let hwnd = cef_hwnd_to_isize(host.window_handle());
                        if hwnd != 0 {
                            win_host::hide_hwnd(hwnd);
                            let mut task = UiCommandTask::new(
                                UiCommand::DestroyChildHwnd { hwnd },
                                self.rt.clone(),
                            );
                            let _ = post_task(ThreadId::UI, Some(&mut task));
                        }
                    }
                }
                // Always return 1 for child tabs so CEF never sends WM_CLOSE to the parent window.
                return 1;
            }
            0
        }
    }
}


wrap_permission_handler! {
    struct SwarmPermissionHandler {}

    impl PermissionHandler {
        fn on_show_permission_prompt(
            &self,
            _browser: Option<&mut Browser>,
            _prompt_id: u64,
            _requesting_origin: Option<&CefString>,
            requested_permissions: u32,
            callback: Option<&mut PermissionPromptCallback>,
        ) -> i32 {
            // CEF_PERMISSION_TYPE_POINTER_LOCK = 1 << 17 (required for FPS browser games in Alloy style)
            const CEF_PERMISSION_TYPE_POINTER_LOCK: u32 = 1 << 17;
            if (requested_permissions & CEF_PERMISSION_TYPE_POINTER_LOCK) != 0 {
                if let Some(cb) = callback {
                    cb.cont(PermissionRequestResult::ACCEPT);
                }
                return 1;
            }
            0
        }
    }
}

wrap_client! {
    struct SwarmClient {
        rt: SharedRuntime,
        tab_id: u64,
        is_chrome: bool,
    }

    impl Client {
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(SwarmRequestHandler::new(self.rt.clone(), self.is_chrome))
        }

        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(SwarmLifeSpanHandler::new(
                self.rt.clone(),
                self.tab_id,
                self.is_chrome,
            ))
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(SwarmDisplayHandler::new(
                self.rt.clone(),
                self.tab_id,
                self.is_chrome,
            ))
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(SwarmLoadHandler::new(
                self.rt.clone(),
                self.tab_id,
                self.is_chrome,
            ))
        }

        fn download_handler(&self) -> Option<DownloadHandler> {
            if self.is_chrome {
                None
            } else {
                Some(SwarmDownloadHandler::new(self.rt.clone(), self.tab_id))
            }
        }

        fn permission_handler(&self) -> Option<PermissionHandler> {
            if self.is_chrome {
                None
            } else {
                Some(SwarmPermissionHandler::new())
            }
        }
    }
}

wrap_browser_process_handler! {
    struct SwarmBrowserProcessHandler {
        initial_url: Arc<Mutex<String>>,
        rt: SharedRuntime,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            log_startup("CEF context initialized — creating Swarm v0.5.1 multi-tab host");
            let (show_bm, restore_sess, port, token) = self
                .rt
                .app_state
                .lock()
                .map(|s| {
                    (
                        s.settings.show_bookmarks_bar,
                        s.settings.restore_session,
                        s.port,
                        s.token.clone(),
                    )
                })
                .unwrap_or((false, false, 0, String::new()));

            let parent_hwnd = win_host::create_main_window(show_bm);
            if let Ok(mut reg) = self.rt.registry.lock() {
                reg.parent_hwnd = parent_hwnd;
            }

            let (w, _h) = win_host::client_size(parent_hwnd);
            let ch = win_host::current_chrome_height();

            // 1. Mount dedicated top Swarm Chrome (Tab Strip + Address Bar + optional Bookmarks Bar)
            let chrome_url = format!("http://127.0.0.1:{port}/chrome?token={token}");
            let chrome_bounds = Rect {
                x: 0,
                y: 0,
                width: w,
                height: ch,
            };
            let chrome_win = WindowInfo {
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            }
            .set_as_child(isize_to_cef_hwnd(parent_hwnd), &chrome_bounds);
            let mut chrome_client = Some(SwarmClient::new(self.rt.clone(), 0, true));
            let chrome_cs = CefString::from(chrome_url.as_str());
            let b_settings = CefBrowserSettings {
        background_color: 0xFF07060D,
        ..Default::default()
    };
            browser_host_create_browser(
                Some(&chrome_win),
                chrome_client.as_mut(),
                Some(&chrome_cs),
                Some(&b_settings),
                None,
                None,
            );

            // 2. Restore previous session tabs if enabled, otherwise open start page
            let restored = if restore_sess {
                session::load_session()
            } else {
                Vec::new()
            };

            let external_start = self
                .initial_url
                .lock()
                .map(|s| s.clone())
                .ok()
                .filter(|s| {
                    (s.starts_with("http://") || s.starts_with("https://") || s.starts_with("file://"))
                        && !s.starts_with("http://127.0.0.1:")
                });

            if !restored.is_empty() {
                let any_active = restored.iter().any(|t| t.active);
                for (idx, saved) in restored.into_iter().enumerate() {
                    let act = if external_start.is_some() {
                        false
                    } else if any_active {
                        saved.active
                    } else {
                        idx == 0
                    };
                    if act {
                        spawn_tab_on_ui(&self.rt, Some(saved.url), true);
                    } else {
                        spawn_sleeping_tab_on_ui(&self.rt, saved.url, saved.title);
                    }
                }
                if let Some(ext) = external_start {
                    spawn_tab_on_ui(&self.rt, Some(ext), true);
                }
            } else {
                let start = self
                    .initial_url
                    .lock()
                    .map(|s| s.clone())
                    .ok()
                    .filter(|s| !s.is_empty() && s != "about:blank");
                spawn_tab_on_ui(&self.rt, start, true);
            }
        }
    }
}

wrap_app! {
    struct SwarmApp {
        settings: BrowserSettings,
        initial_url: Arc<Mutex<String>>,
        rt: SharedRuntime,
    }

    impl App {
        fn on_before_command_line_processing(
            &self,
            process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let is_main = process_type
                .map(|p| p.to_string().is_empty())
                .unwrap_or(true);
            if is_main {
                if let Some(cmd) = command_line {
                    cef_flags::apply_optimized_flags(cmd, &self.settings);
                }
            }
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(SwarmBrowserProcessHandler::new(
                self.initial_url.clone(),
                self.rt.clone(),
            ))
        }
    }
}

fn main() {
    // REQUIRED by CEF 140+/158 before calling execute_process() or initialize()
    let _ = cef::api_hash(cef::sys::CEF_API_VERSION_LAST, 0);

    let args = Args::new();
    let main_args = args.as_main_args();

    // Exit immediately into CEF subprocess mode (GPU / Renderer / Utility / Network)
    // BEFORE loading 70k adblock rules, bookmarks, or local API state!
    let ret = execute_process(Some(main_args), None, std::ptr::null_mut());
    if ret >= 0 {
        std::process::exit(ret);
    }

    log_startup("v0.5.1 main() browser process entered — initializing Swarm");

    let user_settings = load_settings();
    let auto_check_updates = user_settings.auto_check_updates;
    let update_repo = user_settings.update_repo.clone();

    let ab = AdblockEngine::load_fast();
    ab.set_enabled(user_settings.enable_adblock);
    ab.set_whitelist(user_settings.adblock_whitelist.clone());
    let adblock_arc = Arc::new(Mutex::new(ab));

    let app_state = local_api::create_shared_state(user_settings.clone(), adblock_arc.clone());
    let registry = Arc::new(Mutex::new(BrowserRegistry {
        parent_hwnd: 0,
        chrome_browser: None,
        tabs: HashMap::new(),
        dl_callbacks: HashMap::new(),
    }));
    let rt = SharedRuntime {
        adblock: adblock_arc,
        app_state: app_state.clone(),
        registry,
    };

    let initial_url = Arc::new(Mutex::new(String::from("about:blank")));
    let mut app = SwarmApp::new(user_settings.clone(), initial_url.clone(), rt.clone());

    // Main browser process only: register CEF UI dispatcher + global keyboard shortcuts
    {
        let rt_for_cb = rt.clone();
        let dispatcher: local_api::UiDispatcher = Arc::new(move |cmd: UiCommand| {
            let mut task = UiCommandTask::new(cmd, rt_for_cb.clone());
            let _ = post_task(ThreadId::UI, Some(&mut task));
        });
        win_host::register_shortcut_handler(dispatcher.clone());
        if let Ok(mut st) = app_state.lock() {
            st.ui_dispatch = Some(dispatcher);
        }
    }

    let cli_url = std::env::args().skip(1).find_map(|arg| {
        let raw = arg.trim();
        let a = raw
            .strip_prefix("--swarm-url=")
            .unwrap_or(raw)
            .trim()
            .trim_matches('"');
        if a.is_empty() || (raw.starts_with('-') && !raw.starts_with("--swarm-url=")) {
            return None;
        }
        if a.starts_with("http://") || a.starts_with("https://") || a.starts_with("file://") {
            return Some(a.to_string());
        }
        let p = std::path::PathBuf::from(a);
        if p.exists() {
            let abs = p.canonicalize().unwrap_or(p);
            let s = abs.to_string_lossy().replace('\\', "/");
            let s = s.strip_prefix("//?/").unwrap_or(&s);
            return Some(format!("file:///{s}"));
        }
        None
    });

    // Fast single-instance probe (80ms raw TCP connect avoids 800ms+ stall on stale running_instance.json)
    let inst_file = data_dir().join("running_instance.json");
    if let Ok(raw_inst) = std::fs::read_to_string(&inst_file) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw_inst) {
            if let (Some(p), Some(tok)) = (v.get("port").and_then(|x| x.as_u64()), v.get("token").and_then(|x| x.as_str())) {
                let port_u16 = p as u16;
                let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port_u16));
                if std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(80)).is_ok() {
                    let agent = ureq::AgentBuilder::new()
                        .timeout(std::time::Duration::from_millis(500))
                        .build();
                    let focus_url = format!("http://127.0.0.1:{p}/api/window/focus?token={tok}");
                    if agent.post(&focus_url).send_string("{}").is_ok() {
                        if let Some(ref open_u) = cli_url {
                            let new_tab_url = format!("http://127.0.0.1:{p}/api/tabs/new?token={tok}");
                            let body = serde_json::json!({ "url": open_u, "activate": true }).to_string();
                            let _ = agent
                                .post(&new_tab_url)
                                .set("Content-Type", "application/json")
                                .send_string(&body);
                        }
                        std::process::exit(0);
                    }
                } else {
                    let _ = std::fs::remove_file(&inst_file);
                }
            }
        }
    }

    let api_port = local_api::start_local_api(app_state.clone());
    stats::start_ram_monitor();
    {
        let sweeper_state = app_state.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(30));
                let cb = sweeper_state.lock().ok().and_then(|s| s.ui_dispatch.clone());
                if let Some(f) = cb {
                    f(UiCommand::SweepIdleTabs);
                }
            }
        });
    }
    let home_url = {
        let token = app_state
            .lock()
            .map(|s| s.token.clone())
            .unwrap_or_default();
        let inst_json = serde_json::json!({ "port": api_port, "token": token }).to_string();
        let _ = std::fs::write(data_dir().join("running_instance.json"), inst_json);
        swarm_home::write_home_page(&user_settings, api_port, &token)
    };

    let resolved_start = if let Some(u) = cli_url {
        u
    } else if user_settings.home_url.starts_with("http://")
        || user_settings.home_url.starts_with("https://")
    {
        user_settings.home_url.clone()
    } else {
        home_url
    };
    if let Ok(mut u) = initial_url.lock() {
        *u = resolved_start;
    }

    let base_dir = exe_dir();
    let locales_dir = base_dir.join("locales");
    let root_profile = data_dir().join("cef_profile");
    let default_cache = root_profile.join("Default");
    let _ = std::fs::create_dir_all(&default_cache);
    let cef_log = data_dir().join("cef_debug.log");

    log_startup(&format!(
        "=== Swarm v{} starting | api_port={} | exe_dir={} | has_libcef={} | has_locales={} ===", env!("CARGO_PKG_VERSION"),
        api_port,
        base_dir.display(),
        base_dir.join("libcef.dll").exists(),
        locales_dir.exists()
    ));

    let root_str = root_profile.to_string_lossy().to_string();
    let cache_str = default_cache.to_string_lossy().to_string();
    let res_str = base_dir.to_string_lossy().to_string();
    let loc_str = locales_dir.to_string_lossy().to_string();
    let log_str = cef_log.to_string_lossy().to_string();

    let cef_settings = CefSettings {
        no_sandbox: 1,
        root_cache_path: CefString::from(root_str.as_str()),
        cache_path: CefString::from(cache_str.as_str()),
        resources_dir_path: CefString::from(res_str.as_str()),
        locales_dir_path: CefString::from(loc_str.as_str()),
        log_file: CefString::from(log_str.as_str()),
        persist_session_cookies: 1,
        background_color: 0xFF07060D,
        user_agent_product: CefString::from("Chrome/158.0.0.0"),
        ..Default::default()
    };

    let ok = initialize(
        Some(main_args),
        Some(&cef_settings),
        Some(&mut app),
        std::ptr::null_mut(),
    );
    if ok != 1 {
        log_startup(&format!("ERROR: CEF initialize() failed with code {ok}"));
        std::process::exit(1);
    }

    {
        let st_bg = app_state.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            if let Ok(st) = st_bg.lock() {
                if let Ok(engine) = st.adblock.lock() {
                    engine.load_custom_rules_from_disk();
                }
            }
        });
    }

    if auto_check_updates && !update_repo.trim().is_empty() {
        let st_clone = app_state.clone();
        std::thread::spawn(move || match updater::check_github_release(&update_repo) {
            Ok(Some(info)) => {
                log_startup(&format!(
                    "Update available: v{} ({})",
                    info.version, info.notes_url
                ));
                if let Ok(mut st) = st_clone.lock() {
                    st.update_status = format!("Update available: v{}", info.version);
                    st.update_info = Some(info);
                }
            }
            Ok(None) => {
                log_startup("Swarm is up to date");
                if let Ok(mut st) = st_clone.lock() {
                    st.update_status = format!("Up to date (v{})", updater::CURRENT_VERSION);
                }
            }
            Err(e) => {
                log_startup(&format!("Update check skipped: {e}"));
                if let Ok(mut st) = st_clone.lock() {
                    st.update_status = e;
                }
            }
        });
    }

    log_startup("CEF initialize() succeeded — entering message loop");
    run_message_loop();
    shutdown();
    let _ = std::fs::remove_file(data_dir().join("running_instance.json"));
    log_startup("Swarm shut down cleanly");
}
