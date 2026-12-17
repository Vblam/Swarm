use crate::settings::data_dir;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Downloading,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: String,
    pub filename: String,
    pub url: String,
    pub path: String,
    pub received_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: u64,
    pub status: DownloadStatus,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Clone)]
pub struct DownloadManager {
    pub items: Arc<Mutex<Vec<DownloadItem>>>,
    cancel_flags: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    store_path: PathBuf,
}

impl DownloadManager {
    pub fn load() -> Self {
        let store_path = data_dir().join("downloads.json");
        let mut items: Vec<DownloadItem> = fs::read_to_string(&store_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        // Any download interrupted by browser exit becomes failed/resumable-by-retry
        for item in &mut items {
            if item.status == DownloadStatus::Downloading {
                item.status = DownloadStatus::Failed;
                item.speed_bps = 0;
                item.error = Some("Interrupted when browser closed".to_string());
            }
        }

        Self {
            items: Arc::new(Mutex::new(items)),
            cancel_flags: Arc::new(Mutex::new(HashMap::new())),
            store_path,
        }
    }

    pub fn snapshot(&self) -> Vec<DownloadItem> {
        self.items.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn active_stats(&self) -> (usize, Option<u8>) {
        let Ok(guard) = self.items.lock() else {
            return (0, None);
        };
        let active: Vec<&DownloadItem> = guard
            .iter()
            .filter(|d| d.status == DownloadStatus::Downloading)
            .collect();
        if active.is_empty() {
            return (0, None);
        }
        let mut total_bytes: u64 = 0;
        let mut received_bytes: u64 = 0;
        let mut all_known = true;
        for d in &active {
            if let Some(t) = d.total_bytes {
                if t > 0 {
                    total_bytes += t;
                    received_bytes += d.received_bytes.min(t);
                } else {
                    all_known = false;
                }
            } else {
                all_known = false;
            }
        }
        let pct = if all_known && total_bytes > 0 {
            Some(((received_bytes as f64 / total_bytes as f64) * 100.0).round().clamp(0.0, 100.0) as u8)
        } else {
            None
        };
        (active.len(), pct)
    }

    pub fn persist(&self) {
        if let Ok(guard) = self.items.lock() {
            if let Ok(json) = serde_json::to_string_pretty(&*guard) {
                let _ = fs::write(&self.store_path, json);
            }
        }
    }

    /// Registers a download started by WebView2's native handler.
    pub fn register_webview_download(&self, url: &str, dest_path: &Path) -> String {
        let id = Uuid::new_v4().to_string();
        let filename = dest_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "download".to_string());

        let item = DownloadItem {
            id: id.clone(),
            filename,
            url: url.to_string(),
            path: dest_path.to_string_lossy().to_string(),
            received_bytes: 0,
            total_bytes: None,
            speed_bps: 0,
            status: DownloadStatus::Downloading,
            error: None,
            started_at: Utc::now(),
            completed_at: None,
        };

        if let Ok(mut guard) = self.items.lock() {
            guard.insert(0, item);
        }
        self.persist();
        id
    }

    pub fn finish_webview_download(&self, url: &str, path: Option<PathBuf>, success: bool) {
        if let Ok(mut guard) = self.items.lock() {
            if let Some(item) = guard.iter_mut().find(|d| d.url == url && d.status == DownloadStatus::Downloading) {
                if let Some(p) = path {
                    if let Ok(meta) = fs::metadata(&p) {
                        item.received_bytes = meta.len();
                        item.total_bytes = Some(meta.len());
                    }
                    item.path = p.to_string_lossy().to_string();
                }
                item.speed_bps = 0;
                item.completed_at = Some(Utc::now());
                item.status = if success {
                    DownloadStatus::Completed
                } else {
                    DownloadStatus::Failed
                };
                if !success {
                    item.error = Some("Download failed in WebView2".to_string());
                }
            }
        }
        self.persist();
    }

    /// Starts a direct streaming HTTP/HTTPS download in Rust with live byte progress & cancel support.
    pub fn start_direct_download(&self, url: String, download_dir: String) -> String {
        let id = Uuid::new_v4().to_string();
        let filename = derive_filename(&url);
        let dest_dir = PathBuf::from(&download_dir);
        let _ = fs::create_dir_all(&dest_dir);
        let dest_path = unique_path(dest_dir.join(&filename));
        let final_name = dest_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or(filename);

        let item = DownloadItem {
            id: id.clone(),
            filename: final_name,
            url: url.clone(),
            path: dest_path.to_string_lossy().to_string(),
            received_bytes: 0,
            total_bytes: None,
            speed_bps: 0,
            status: DownloadStatus::Downloading,
            error: None,
            started_at: Utc::now(),
            completed_at: None,
        };

        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut guard) = self.items.lock() {
            guard.insert(0, item);
        }
        if let Ok(mut flags) = self.cancel_flags.lock() {
            flags.insert(id.clone(), cancel_flag.clone());
        }
        self.persist();

        let mgr = self.clone();
        let task_id = id.clone();
        thread::spawn(move || {
            let result = (|| -> Result<u64, String> {
                let resp = ureq::get(&url)
                    .set("User-Agent", "SwarmBrowser/0.1 (Windows NT 10.0; Win64; x64)")
                    .call()
                    .map_err(|e| e.to_string())?;

                let total = resp
                    .header("Content-Length")
                    .and_then(|v| v.parse::<u64>().ok());

                if let Ok(mut guard) = mgr.items.lock() {
                    if let Some(it) = guard.iter_mut().find(|d| d.id == task_id) {
                        it.total_bytes = total;
                    }
                }

                let mut reader = resp.into_reader();
                let mut file = File::create(&dest_path).map_err(|e| e.to_string())?;
                let mut buf = vec![0u8; 64 * 1024];
                let mut received: u64 = 0;
                let mut last_tick = Instant::now();
                let mut bytes_since_tick: u64 = 0;

                loop {
                    if cancel_flag.load(Ordering::Relaxed) {
                        let _ = fs::remove_file(&dest_path);
                        return Err("__CANCELLED__".to_string());
                    }
                    let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                    if n == 0 {
                        break;
                    }
                    file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                    received += n as u64;
                    bytes_since_tick += n as u64;

                    let elapsed = last_tick.elapsed().as_secs_f64();
                    if elapsed >= 0.25 {
                        let speed = (bytes_since_tick as f64 / elapsed) as u64;
                        if let Ok(mut guard) = mgr.items.lock() {
                            if let Some(it) = guard.iter_mut().find(|d| d.id == task_id) {
                                it.received_bytes = received;
                                it.speed_bps = speed;
                            }
                        }
                        last_tick = Instant::now();
                        bytes_since_tick = 0;
                    }
                }
                Ok(received)
            })();

            if let Ok(mut flags) = mgr.cancel_flags.lock() {
                flags.remove(&task_id);
            }

            if let Ok(mut guard) = mgr.items.lock() {
                if let Some(it) = guard.iter_mut().find(|d| d.id == task_id) {
                    it.speed_bps = 0;
                    it.completed_at = Some(Utc::now());
                    match result {
                        Ok(total) => {
                            it.received_bytes = total;
                            if it.total_bytes.is_none() {
                                it.total_bytes = Some(total);
                            }
                            it.status = DownloadStatus::Completed;
                            it.error = None;
                        }
                        Err(e) if e == "__CANCELLED__" => {
                            it.status = DownloadStatus::Cancelled;
                            it.error = None;
                        }
                        Err(e) => {
                            it.status = DownloadStatus::Failed;
                            it.error = Some(e);
                        }
                    }
                }
            }
            mgr.persist();
        });

        id
    }

    pub fn cancel(&self, id: &str) {
        if let Ok(flags) = self.cancel_flags.lock() {
            if let Some(flag) = flags.get(id) {
                flag.store(true, Ordering::Relaxed);
            }
        }
    }

    pub fn remove(&self, id: &str) {
        self.cancel(id);
        if let Ok(mut guard) = self.items.lock() {
            guard.retain(|d| d.id != id);
        }
        self.persist();
    }

    pub fn clear_completed(&self) {
        if let Ok(mut guard) = self.items.lock() {
            guard.retain(|d| d.status == DownloadStatus::Downloading);
        }
        self.persist();
    }

    pub fn open_file(&self, id: &str) {
        let path = self
            .items
            .lock()
            .ok()
            .and_then(|g| g.iter().find(|d| d.id == id).map(|d| d.path.clone()));
        if let Some(p) = path {
            #[cfg(target_os = "windows")]
            {
                let _ = std::process::Command::new("cmd").args(["/C", "start", "", &p]).spawn();
            }
        }
    }

    pub fn reveal_in_folder(&self, id: &str) {
        let path = self
            .items
            .lock()
            .ok()
            .and_then(|g| g.iter().find(|d| d.id == id).map(|d| d.path.clone()));
        if let Some(p) = path {
            #[cfg(target_os = "windows")]
            {
                let _ = std::process::Command::new("explorer")
                    .args(["/select,", &p])
                    .spawn();
            }
        }
    }
}

fn derive_filename(url: &str) -> String {
    if let Ok(parsed) = url::Url::parse(url) {
        if let Some(seg) = parsed.path_segments().and_then(|mut s| s.next_back()) {
            if !seg.is_empty() {
                return seg.to_string();
            }
        }
    }
    format!("swarm_download_{}", Utc::now().timestamp())
}

fn unique_path(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    for i in 1..1000 {
        let name = if ext.is_empty() {
            format!("{stem} ({i})")
        } else {
            format!("{stem} ({i}).{ext}")
        };
        let candidate = parent.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    path
}
