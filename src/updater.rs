use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: String,
    #[serde(default)]
    pub fast_download_url: Option<String>,
    pub notes_url: String,
    #[serde(default)]
    pub release_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateProgress {
    pub stage: String, // "idle", "downloading", "applying", "restarting", "error"
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub percent: u8,
    pub mode: String, // "fast" or "installer"
    pub message: String,
}

static PROGRESS: OnceLock<Mutex<UpdateProgress>> = OnceLock::new();

fn progress_lock() -> &'static Mutex<UpdateProgress> {
    PROGRESS.get_or_init(|| {
        Mutex::new(UpdateProgress {
            stage: "idle".to_string(),
            ..Default::default()
        })
    })
}

pub fn get_progress() -> UpdateProgress {
    progress_lock()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn set_progress(stage: &str, downloaded: u64, total: u64, speed_bps: u64, mode: &str, message: &str) {
    let pct = if total > 0 {
        ((downloaded.saturating_mul(100)) / total).min(100) as u8
    } else if stage == "applying" || stage == "restarting" {
        100
    } else {
        0
    };
    if let Ok(mut g) = progress_lock().lock() {
        g.stage = stage.to_string();
        g.downloaded_bytes = downloaded;
        g.total_bytes = total;
        g.speed_bps = speed_bps;
        g.percent = pct;
        g.mode = mode.to_string();
        g.message = message.to_string();
    }
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

/// Checks GitHub Releases API (`owner/repo`) for a newer version than CURRENT_VERSION.
pub fn check_github_release(repo: &str) -> Result<Option<UpdateInfo>, String> {
    let repo = repo.trim().trim_matches('/');
    if repo.is_empty() || !repo.contains('/') {
        return Err("Set Update repo in Settings (e.g. Vblam/Swarm).".to_string());
    }

    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(15))
        .build();
    let resp = agent
        .get(&api_url)
        .set("User-Agent", &format!("SwarmBrowser/{CURRENT_VERSION}"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Update check failed: {e}"))?;

    let body = resp
        .into_string()
        .map_err(|e| format!("Failed reading update response: {e}"))?;

    let release: GithubRelease = serde_json::from_str(&body)
        .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;

    let latest = release.tag_name.trim_start_matches('v').trim().to_string();
    if !is_newer_version(&latest, CURRENT_VERSION) {
        return Ok(None);
    }

    let fast_asset = release
        .assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.starts_with("swarm-bin-") && n.ends_with(".exe")
        })
        .map(|a| a.browser_download_url.clone());

    let installer_asset = release
        .assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with(".exe") && a.name.to_lowercase().contains("setup"))
        .or_else(|| release.assets.iter().find(|a| a.name.to_lowercase().ends_with(".exe")));

    let download_url = installer_asset
        .map(|a| a.browser_download_url.clone())
        .or_else(|| fast_asset.clone())
        .ok_or_else(|| format!("Release v{latest} has no .exe asset."))?;

    let notes = release
        .body
        .unwrap_or_default()
        .trim()
        .chars()
        .take(1200)
        .collect::<String>();

    Ok(Some(UpdateInfo {
        version: latest,
        download_url,
        fast_download_url: fast_asset,
        notes_url: release.html_url,
        release_notes: notes,
    }))
}

/// Streams the update file in 64 KB chunks while updating live progress/speed.
pub fn download_with_progress(url: &str, filename: &str, mode: &str, version: &str) -> Result<PathBuf, String> {
    set_progress("downloading", 0, 0, 0, mode, &format!("Connecting to download v{version}..."));
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout_read(std::time::Duration::from_secs(30))
        .build();
    let resp = agent
        .get(url)
        .set("User-Agent", &format!("SwarmBrowser/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let total: u64 = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);

    let mut reader = resp.into_reader();
    let dest = std::env::temp_dir().join(filename);
    let mut file = File::create(&dest).map_err(|e| format!("Cannot create temp file: {e}"))?;

    let mut buf = [0u8; 65536];
    let mut downloaded: u64 = 0;
    let started = Instant::now();
    let mut last_tick = Instant::now();

    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Read error: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Write error: {e}"))?;
        downloaded += n as u64;
        if last_tick.elapsed().as_millis() >= 100 || (total > 0 && downloaded >= total) {
            let secs = started.elapsed().as_secs_f64().max(0.05);
            let speed = (downloaded as f64 / secs) as u64;
            set_progress(
                "downloading",
                downloaded,
                total,
                speed,
                mode,
                &format!("Downloading v{version}..."),
            );
            last_tick = Instant::now();
        }
    }
    file.flush().map_err(|e| format!("Flush error: {e}"))?;
    if downloaded == 0 || (total > 0 && downloaded != total) {
        let _ = std::fs::remove_file(&dest);
        return Err(format!("Incomplete download ({downloaded}/{total} bytes). Please retry."));
    }
    let secs = started.elapsed().as_secs_f64().max(0.05);
    set_progress(
        "applying",
        downloaded,
        total.max(downloaded),
        (downloaded as f64 / secs) as u64,
        mode,
        &format!("Applying v{version}..."),
    );
    Ok(dest)
}

/// Fast in-place binary swap: replaces swarm.exe silently and relaunches Swarm with zero installer wizard.
pub fn apply_fast_binary_update(new_bin_path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let current_exe = std::env::current_exe().map_err(|e| format!("Cannot locate swarm.exe: {e}"))?;
        let src = new_bin_path.to_string_lossy().replace('\'', "''");
        let dst = current_exe.to_string_lossy().replace('\'', "''");
        let pid = std::process::id();
        // Wait for current process to exit, swap binary (elevate silently only if Program Files ACL requires it), then relaunch
        let ps_cmd = format!(
            "try {{ Wait-Process -Id {pid} -Timeout 8 -ErrorAction SilentlyContinue }} catch {{}}; \
             Start-Sleep -Milliseconds 350; \
             try {{ Copy-Item -LiteralPath '{src}' -Destination '{dst}' -Force -ErrorAction Stop }} \
             catch {{ \
               $inner = \"Copy-Item -LiteralPath '{src}' -Destination '{dst}' -Force\"; \
               Start-Process powershell -ArgumentList '-NoProfile','-WindowStyle','Hidden','-Command',$inner -Verb RunAs -Wait; \
             }}; \
             Remove-Item -LiteralPath '{src}' -Force -ErrorAction SilentlyContinue; \
             Start-Process -FilePath '{dst}'"
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .spawn()
            .map_err(|e| format!("Failed to start updater helper: {e}"))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = new_bin_path;
        Err("Auto-install is only supported on Windows.".to_string())
    }
}

/// Fallback for releases without swarm-bin-*.exe: runs Inno Setup completely silently (/VERYSILENT).
pub fn launch_installer_and_replace(installer_path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let path_str = installer_path.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!(
            "Start-Sleep -Milliseconds 500; Start-Process -FilePath '{path_str}' -ArgumentList '/VERYSILENT','/NORESTART','/CLOSEAPPLICATIONS','/SP-' -Verb RunAs"
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .spawn()
            .map_err(|e| format!("Failed to start installer: {e}"))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = installer_path;
        Err("Auto-install is only supported on Windows.".to_string())
    }
}

/// Simple semantic version comparison (`major.minor.patch`).
pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    let parse = |v: &str| -> Vec<u32> {
        v.split('.')
            .filter_map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok())
            .collect()
    };
    let a = parse(candidate);
    let b = parse(current);
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if av != bv {
            return av > bv;
        }
    }
    false
}
