#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock_engine;
#[allow(dead_code)]
mod bookmarks;
mod cef_flags;
#[allow(dead_code)]
mod downloads;
mod extensions;
#[allow(dead_code)]
mod history;
mod newtab_tiles;
#[allow(dead_code)]
mod privacy;
#[allow(dead_code)]
mod session;
mod settings;
mod swarm_home;
#[allow(dead_code)]
mod updater;

use adblock_engine::AdblockEngine;
use cef::args::Args;
use cef::rc::Rc;
use cef::{
    browser_host_create_browser, execute_process, initialize, quit_message_loop, run_message_loop,
    shutdown, wrap_app, wrap_browser_process_handler, wrap_client, wrap_life_span_handler,
    wrap_request_handler, wrap_resource_request_handler, App, Browser, BrowserProcessHandler,
    BrowserSettings as CefBrowserSettings, Callback, CefString, Client, CommandLine,
    DictionaryValue, Frame, ImplApp, ImplBrowserProcessHandler, ImplClient, ImplFrame,
    ImplLifeSpanHandler, ImplRequest, ImplRequestHandler, ImplResourceRequestHandler,
    LifeSpanHandler, PopupFeatures, Request, RequestHandler, ResourceRequestHandler, ReturnValue,
    RuntimeStyle, Settings as CefSettings, WindowInfo, WindowOpenDisposition,
    WrapApp, WrapBrowserProcessHandler, WrapClient, WrapLifeSpanHandler, WrapRequestHandler,
    WrapResourceRequestHandler,
};
use settings::{data_dir, load_settings, BrowserSettings};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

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

/// Maps CEF's native resource type enum to EasyList / adblock-rust request type strings.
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

fn is_auth_host(url: &str) -> bool {
    let lower = url.to_lowercase();
    lower.contains("accounts.google.com")
        || lower.contains("appleid.apple.com")
        || lower.contains("login.live.com")
}

// Thread-safe wrapper around AdblockEngine state for CEF IO thread network interception
#[derive(Clone)]
struct SharedBlocker {
    adblock: Arc<Mutex<AdblockEngine>>,
}

// Safety: AdblockEngine is only ever accessed while holding the Mutex lock.
unsafe impl Send for SharedBlocker {}
unsafe impl Sync for SharedBlocker {}

wrap_resource_request_handler! {
    struct SwarmResourceRequestHandler {
        blocker: SharedBlocker,
    }

    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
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
                || is_auth_host(&url)
            {
                return ReturnValue::CONTINUE;
            }
            let source_url = frame
                .map(|f| CefString::from(&f.url()).to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| url.clone());

            let req_type = map_resource_type(req.resource_type());
            if let Ok(engine) = self.blocker.adblock.lock() {
                if engine.is_enabled()
                    && !engine.is_whitelisted(&source_url)
                    && engine.should_block(&url, &source_url, req_type)
                {
                    return ReturnValue::CANCEL;
                }
            }
            ReturnValue::CONTINUE
        }
    }
}

wrap_request_handler! {
    struct SwarmRequestHandler {
        blocker: SharedBlocker,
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
            Some(SwarmResourceRequestHandler::new(self.blocker.clone()))
        }
    }
}

wrap_life_span_handler! {
    struct SwarmLifeSpanHandler {
        blocker: SharedBlocker,
    }

    impl LifeSpanHandler {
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
            if let Ok(engine) = self.blocker.adblock.lock() {
                if engine.is_enabled()
                    && !engine.is_whitelisted(&source)
                    && engine.should_block(&target, &source, "document")
                {
                    return 1; // Block popup ad silently
                }
            }
            0
        }

        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            quit_message_loop();
        }
    }
}

wrap_client! {
    struct SwarmClient {
        blocker: SharedBlocker,
    }

    impl Client {
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(SwarmRequestHandler::new(self.blocker.clone()))
        }

        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(SwarmLifeSpanHandler::new(self.blocker.clone()))
        }
    }
}

wrap_browser_process_handler! {
    struct SwarmBrowserProcessHandler {
        start_url: String,
        blocker: SharedBlocker,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            log_startup("CEF context initialized — creating custom Alloy Swarm window");
            let window_info = WindowInfo {
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            }
            .set_as_popup(Default::default(), "Swarm");

            let mut client = Some(SwarmClient::new(self.blocker.clone()));
            let url = CefString::from(self.start_url.as_str());
            let b_settings = CefBrowserSettings::default();
            browser_host_create_browser(
                Some(&window_info),
                client.as_mut(),
                Some(&url),
                Some(&b_settings),
                None,
                None,
            );
        }
    }
}

wrap_app! {
    struct SwarmApp {
        settings: BrowserSettings,
        start_url: String,
        blocker: SharedBlocker,
    }

    impl App {
        fn on_before_command_line_processing(
            &self,
            process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            // Apply global optimization flags on the main browser process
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
                self.start_url.clone(),
                self.blocker.clone(),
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
    let blocker = SharedBlocker {
        adblock: Arc::new(Mutex::new(ab)),
    };

    let start_url = if user_settings.home_url.starts_with("http://")
        || user_settings.home_url.starts_with("https://")
    {
        user_settings.home_url.clone()
    } else {
        swarm_home::write_home_page(&user_settings)
    };

    let mut app = SwarmApp::new(user_settings, start_url, blocker);

    if std::env::args().len() <= 1 {
        log_startup("v0.2.4 main() entered — api_hash called, running execute_process");
    }
    // Handle Chromium helper subprocesses (renderer / GPU / utility) — all run as swarm.exe
    let ret = execute_process(Some(main_args), Some(&mut app), std::ptr::null_mut());
    if ret >= 0 {
        std::process::exit(ret);
    }

    let base_dir = exe_dir();
    let locales_dir = base_dir.join("locales");
    let root_profile = data_dir().join("cef_profile");
    let default_cache = root_profile.join("Default");
    let _ = std::fs::create_dir_all(&default_cache);
    let cef_log = data_dir().join("cef_debug.log");

    log_startup(&format!(
        "=== Swarm v0.2.4 starting | exe_dir={} | has_libcef={} | has_locales={} ===",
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

    // Non-blocking background update check (logs available releases to cef_startup.log)
    if auto_check_updates && !update_repo.trim().is_empty() {
        std::thread::spawn(move || match updater::check_github_release(&update_repo) {
            Ok(Some(info)) => log_startup(&format!(
                "Update available: v{} ({})",
                info.version, info.notes_url
            )),
            Ok(None) => log_startup("Swarm is up to date"),
            Err(e) => log_startup(&format!("Update check skipped: {e}")),
        });
    }

    log_startup("CEF initialize() succeeded — entering message loop");
    run_message_loop();
    shutdown();
    log_startup("Swarm shut down cleanly");
}
