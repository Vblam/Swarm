use crate::adblock_engine::AdblockEngine;
use crate::bookmarks::{load_bookmarks, remove_bookmark, save_bookmarks, BookmarkItem};
use crate::history::HistoryStore;
use crate::newtab_tiles::{add_tile, load_tiles, remove_tile, QuickTile};
use crate::settings::{save_settings, BrowserSettings};
use crate::swarm_home;
use crate::updater::{
    check_github_release, download_installer, launch_installer_and_replace, UpdateInfo,
    CURRENT_VERSION,
};
use serde::Serialize;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use uuid::Uuid;

pub struct AppState {
    pub settings: BrowserSettings,
    pub adblock: Arc<Mutex<AdblockEngine>>,
    pub bookmarks: Vec<BookmarkItem>,
    pub tiles: Vec<QuickTile>,
    pub history: HistoryStore,
    pub update_info: Option<UpdateInfo>,
    pub update_status: String,
    pub token: String,
    pub port: u16,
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
    update_info: &'a Option<UpdateInfo>,
    update_status: &'a str,
}

pub fn start_local_api(state: SharedAppState) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local Swarm API");
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    if let Ok(mut st) = state.lock() {
        st.port = port;
    }

    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let st = state.clone();
            thread::spawn(move || handle_client(stream, st));
        }
    });

    port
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
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nAccess-Control-Allow-Private-Network: true\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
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
                            if line.to_ascii_lowercase().starts_with("content-length:") {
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
                if buf.len() > 262_144 {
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

fn handle_client(mut stream: TcpStream, state: SharedAppState) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let Some((method, target, body)) = read_http_request(&mut stream) else {
        return;
    };

    if method == "OPTIONS" {
        send_response(&mut stream, "204 No Content", "");
        return;
    }

    let (path, req_token) = parse_query_token(&target);
    let expected_token = state
        .lock()
        .map(|s| s.token.clone())
        .unwrap_or_default();

    if req_token.as_deref() != Some(expected_token.as_str()) {
        send_response(&mut stream, "403 Forbidden", r#"{"error":"invalid token"}"#);
        return;
    }

    let json_body: Value = serde_json::from_str(&body).unwrap_or(Value::Null);

    match (method.as_str(), path) {
        ("GET", "/home") => {
            if let Ok(st) = state.lock() {
                let html = swarm_home::render_home_html(&st.settings, st.port, &st.token);
                send_html(&mut stream, &html);
                return;
            }
            send_response(&mut stream, "500 Internal Server Error", r#"{"error":"state lock failed"}"#);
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
                let _ = swarm_home::write_home_page(&st.settings, st.port, &st.token);
                send_response(
                    &mut stream,
                    "200 OK",
                    &format!(r#"{{"enabled":{enabled}}}"#),
                );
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
                if let Some(v) = json_body.get("enable_adblock").and_then(|x| x.as_bool()) {
                    st.settings.enable_adblock = v;
                    if let Ok(ab) = st.adblock.lock() {
                        ab.set_enabled(v);
                    }
                }
                let _ = save_settings(&st.settings);
                let _ = swarm_home::write_home_page(&st.settings, st.port, &st.token);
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
                let _ = swarm_home::write_home_page(&st.settings, st.port, &st.token);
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
                let _ = swarm_home::write_home_page(&st.settings, st.port, &st.token);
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

        ("POST", "/api/update/install") => {
            let info_opt = state.lock().ok().and_then(|s| s.update_info.clone());
            let Some(info) = info_opt else {
                send_response(&mut stream, "400 Bad Request", r#"{"error":"No update available. Click Check now first."}"#);
                return;
            };
            if let Ok(mut st) = state.lock() {
                st.update_status = format!("Downloading v{}...", info.version);
            }
            match download_installer(&info.download_url) {
                Ok(path) => match launch_installer_and_replace(&path) {
                    Ok(()) => {
                        send_response(
                            &mut stream,
                            "200 OK",
                            &format!(r#"{{"ok":true,"status":"Installing v{} — Swarm will restart shortly."}}"#, info.version),
                        );
                        thread::spawn(|| {
                            thread::sleep(std::time::Duration::from_millis(600));
                            std::process::exit(0);
                        });
                    }
                    Err(e) => {
                        send_response(
                            &mut stream,
                            "500 Internal Server Error",
                            &serde_json::json!({ "error": e }).to_string(),
                        );
                    }
                },
                Err(e) => {
                    send_response(
                        &mut stream,
                        "500 Internal Server Error",
                        &serde_json::json!({ "error": e }).to_string(),
                    );
                }
            }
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
        update_info: None,
        update_status: format!("Current version: v{CURRENT_VERSION}"),
        token: Uuid::new_v4().to_string(),
        port: 0,
    }))
}
