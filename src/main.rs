#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock_engine;
mod bookmarks;
mod cef_flags;
mod chrome_ui;
#[allow(dead_code)]
mod downloads;
mod extensions;
mod history;
mod local_api;
mod newtab_tiles;
mod privacy;
#[allow(dead_code)]
mod session;
mod settings;
mod swarm_home;
mod updater;
mod win_host;

use adblock_engine::AdblockEngine;
use cef::args::Args;
use cef::rc::Rc;
use cef::{
    browser_host_create_browser, execute_process, initialize, post_task, run_message_loop,
    shutdown, wrap_app, wrap_browser_process_handler, wrap_client, wrap_display_handler,
    wrap_life_span_handler, wrap_load_handler, wrap_request_handler,
    wrap_resource_request_handler, wrap_task, App, Browser, BrowserProcessHandler,
    BrowserSettings as CefBrowserSettings, Callback, CefString, Client, CommandLine,
    DictionaryValue, DisplayHandler, Frame, ImplApp, ImplBrowser, ImplBrowserHost,
    ImplBrowserProcessHandler, ImplClient, ImplDisplayHandler, ImplFrame, ImplLifeSpanHandler,
    ImplLoadHandler, ImplRequest, ImplRequestHandler, ImplResourceRequestHandler, ImplTask,
    LifeSpanHandler, LoadHandler, PopupFeatures, Rect, Request, RequestHandler,
    ResourceRequestHandler, ReturnValue, RuntimeStyle, Settings as CefSettings, Task, ThreadId,
    TransitionType,
    WindowInfo, WindowOpenDisposition, WrapApp, WrapBrowserProcessHandler, WrapClient,
    WrapDisplayHandler, WrapLifeSpanHandler, WrapLoadHandler, WrapRequestHandler,
    WrapResourceRequestHandler, WrapTask,
};
use local_api::{SharedAppState, TabSummary, UiCommand};
use settings::{data_dir, load_settings, BrowserSettings};
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};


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

fn is_known_ad_url(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("youtube.com/api/stats/ads")
        || lower.contains("youtube.com/pagead/")
        || lower.contains("youtube.com/ptracking")
        || lower.contains("doubleclick.net")
        || lower.contains("googlesyndication.com")
        || lower.contains("googleadservices.com")
        || lower.contains("adservice.google.com")
        || lower.contains("youtube.com/get_midroll_info")
}

fn is_auth_host(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("accounts.google.com")
        || lower.contains("appleid.apple.com")
        || lower.contains("login.live.com")
}

struct BrowserRegistry {
    parent_hwnd: isize,
    tabs: HashMap<u64, Browser>,
}

// Safety: Browser handles are only created/accessed on CEF's UI thread under Mutex lock.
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
    let bounds = Rect {
        x: 0,
        y: win_host::CHROME_HEIGHT,
        width: w,
        height: (h - win_host::CHROME_HEIGHT).max(1),
    };
    let window_info = WindowInfo {
        runtime_style: RuntimeStyle::ALLOY,
        ..Default::default()
    }
    .set_as_child(isize_to_cef_hwnd(parent_hwnd), &bounds);

    let mut client = Some(SwarmClient::new(rt.clone(), tab_id, false));
    let url_cs = CefString::from(target_url.as_str());
    let b_settings = CefBrowserSettings::default();
    browser_host_create_browser(
        Some(&window_info),
        client.as_mut(),
        Some(&url_cs),
        Some(&b_settings),
        None,
        None,
    );
}

fn switch_tab_on_ui(rt: &SharedRuntime, id: u64) {
    let target_hwnd = {
        let Ok(mut st) = rt.app_state.lock() else { return };
        if let Some(tab) = st.tabs.iter().find(|t| t.id == id) {
            let hwnd = tab.hwnd;
            st.active_tab_id = id;
            hwnd
        } else {
            return;
        }
    };
    if let Some(hwnd) = target_hwnd {
        win_host::show_active_tab(hwnd);
    }
}

fn close_tab_on_ui(rt: &SharedRuntime, id: u64) {
    let browser_opt = rt
        .registry
        .lock()
        .ok()
        .and_then(|mut r| r.tabs.remove(&id));

    if let Some(browser) = browser_opt {
        if let Some(host) = browser.host() {
            host.close_browser(1);
        }
    }

    let (next_active_hwnd, need_new_tab) = {
        let Ok(mut st) = rt.app_state.lock() else { return };
        let old_idx = st.tabs.iter().position(|t| t.id == id);
        st.tabs.retain(|t| t.id != id);
        if st.tabs.is_empty() {
            st.active_tab_id = 0;
            (None, true)
        } else {
            if st.active_tab_id == id {
                let idx = old_idx.unwrap_or(0).min(st.tabs.len() - 1);
                st.active_tab_id = st.tabs[idx].id;
            }
            let active_id = st.active_tab_id;
            let hwnd = st.tabs.iter().find(|t| t.id == active_id).and_then(|t| t.hwnd);
            (hwnd, false)
        }
    };

    if need_new_tab {
        spawn_tab_on_ui(rt, None, true);
    } else if let Some(hwnd) = next_active_hwnd {
        win_host::show_active_tab(hwnd);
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
                UiCommand::NavigateActive { url } => {
                    if let Some(b) = active_browser(&self.rt) {
                        if let Some(frame) = b.main_frame() {
                            let cs = CefString::from(url.as_str());
                            frame.load_url(Some(&cs));
                        }
                    }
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

            let rt_str = map_resource_type(req_type);
            if let Ok(engine) = self.rt.adblock.lock() {
                if engine.is_enabled()
                    && !engine.is_whitelisted(&source_url)
                    && (is_known_ad_url(&url) || engine.should_block(&url, &source_url, rt_str))
                {
                    return ReturnValue::CANCEL;
                }
            }
            ReturnValue::CONTINUE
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
            let text = t.to_string();
            if text.is_empty() {
                return;
            }
            if let Ok(mut st) = self.rt.app_state.lock() {
                if let Some(tab) = st.tabs.iter_mut().find(|tab| tab.id == self.tab_id) {
                    tab.title = if text == "Swarm" && tab.url.starts_with("http://127.0.0.1:") {
                        "New Tab".to_string()
                    } else {
                        text
                    };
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
                    tab.url = url_str;
                }
            }
        }
    }
}

wrap_load_handler! {
    struct SwarmLoadHandler {
        rt: SharedRuntime,
        is_chrome: bool,
    }

    impl LoadHandler {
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
            if frame.is_main() == 0 {
                return;
            }
            let url = CefString::from(&frame.url()).to_string();
            if !url.contains("youtube.com") {
                return;
            }
            let enabled = self
                .rt
                .app_state
                .lock()
                .map(|st| st.settings.enable_adblock)
                .unwrap_or(true);
            if !enabled {
                return;
            }
            let is_wl = self
                .rt
                .adblock
                .lock()
                .map(|ab| ab.is_whitelisted(&url))
                .unwrap_or(false);
            if !is_wl {
                let yt_cs = CefString::from(privacy::YOUTUBE_ADBLOCK_SCRIPT);
                let yt_url = CefString::from("swarm://yt_adblock_early.js");
                frame.execute_java_script(Some(&yt_cs), Some(&yt_url), 0);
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
                return;
            }
            let url = CefString::from(&frame.url()).to_string();
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return;
            }
            if url.starts_with("http://127.0.0.1:") {
                return;
            }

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
            if let Ok(engine) = self.rt.adblock.lock() {
                if engine.is_enabled()
                    && !engine.is_whitelisted(&source)
                    && engine.should_block(&target, &source, "document")
                {
                    return 1; // Block popup ad silently
                }
            }
            // Open normal new-tab / target="_blank" links inside Swarm's tab bar
            if !self.is_chrome && (target.starts_with("http://") || target.starts_with("https://")) {
                let mut task = UiCommandTask::new(
                    UiCommand::NewTab { url: Some(target), activate: true },
                    self.rt.clone(),
                );
                let _ = post_task(ThreadId::UI, Some(&mut task));
                return 1;
            }
            0
        }
        fn do_close(&self, browser: Option<&mut Browser>) -> i32 {
            if !self.is_chrome {
                // Destroy ONLY this tab's child HWND so CEF does not send WM_CLOSE to the main window
                if let Some(b) = browser {
                    if let Some(host) = b.host() {
                        let hwnd = cef_hwnd_to_isize(host.window_handle());
                        win_host::destroy_child_hwnd(hwnd);
                    }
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
            Some(SwarmLoadHandler::new(self.rt.clone(), self.is_chrome))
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
            log_startup("CEF context initialized — creating Swarm v0.2.11 multi-tab Win32 host");
            let parent_hwnd = win_host::create_main_window();
            if let Ok(mut reg) = self.rt.registry.lock() {
                reg.parent_hwnd = parent_hwnd;
            }

            let (w, _h) = win_host::client_size(parent_hwnd);
            let (port, token) = self
                .rt
                .app_state
                .lock()
                .map(|s| (s.port, s.token.clone()))
                .unwrap_or((0, String::new()));

            // 1. Mount dedicated top 82px Swarm Chrome (Tab Strip + Address Bar)
            let chrome_url = format!("http://127.0.0.1:{port}/chrome?token={token}");
            let chrome_bounds = Rect {
                x: 0,
                y: 0,
                width: w,
                height: win_host::CHROME_HEIGHT,
            };
            let chrome_win = WindowInfo {
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            }
            .set_as_child(isize_to_cef_hwnd(parent_hwnd), &chrome_bounds);
            let mut chrome_client = Some(SwarmClient::new(self.rt.clone(), 0, true));
            let chrome_cs = CefString::from(chrome_url.as_str());
            let b_settings = CefBrowserSettings::default();
            browser_host_create_browser(
                Some(&chrome_win),
                chrome_client.as_mut(),
                Some(&chrome_cs),
                Some(&b_settings),
                None,
                None,
            );

            // 2. Open the first browser tab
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

    let user_settings = load_settings();
    let auto_check_updates = user_settings.auto_check_updates;
    let update_repo = user_settings.update_repo.clone();

    let ab = AdblockEngine::load();
    ab.set_enabled(user_settings.enable_adblock);
    ab.set_whitelist(user_settings.adblock_whitelist.clone());
    let adblock_arc = Arc::new(Mutex::new(ab));

    let app_state = local_api::create_shared_state(user_settings.clone(), adblock_arc.clone());
    let registry = Arc::new(Mutex::new(BrowserRegistry {
        parent_hwnd: 0,
        tabs: HashMap::new(),
    }));
    let rt = SharedRuntime {
        adblock: adblock_arc,
        app_state: app_state.clone(),
        registry,
    };

    let initial_url = Arc::new(Mutex::new(String::from("about:blank")));
    let mut app = SwarmApp::new(user_settings.clone(), initial_url.clone(), rt.clone());

    if std::env::args().len() <= 1 {
        log_startup("v0.2.11 main() entered — api_hash called, running execute_process");
    }
    let ret = execute_process(Some(main_args), Some(&mut app), std::ptr::null_mut());
    if ret >= 0 {
        std::process::exit(ret);
    }

    // Main browser process only: register CEF UI dispatcher + start localhost API
    {
        let rt_for_cb = rt.clone();
        if let Ok(mut st) = app_state.lock() {
            st.ui_dispatch = Some(Arc::new(move |cmd: UiCommand| {
                let mut task = UiCommandTask::new(cmd, rt_for_cb.clone());
                let _ = post_task(ThreadId::UI, Some(&mut task));
            }));
        }
    }

    let api_port = local_api::start_local_api(app_state.clone());
    let home_url = {
        let token = app_state
            .lock()
            .map(|s| s.token.clone())
            .unwrap_or_default();
        swarm_home::write_home_page(&user_settings, api_port, &token)
    };
    let resolved_start = if user_settings.home_url.starts_with("http://")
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
        "=== Swarm v0.2.11 starting | api_port={} | exe_dir={} | has_libcef={} | has_locales={} ===",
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
    log_startup("Swarm shut down cleanly");
}
