use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub version: String,
    pub download_url: String,
    pub notes_url: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

/// Checks GitHub Releases API (`owner/repo`) for a newer version than CURRENT_VERSION.
/// Returns `Ok(Some(UpdateInfo))` when a newer installer asset is available.
pub fn check_github_release(repo: &str) -> Result<Option<UpdateInfo>, String> {
    let repo = repo.trim().trim_matches('/');
    if repo.is_empty() || !repo.contains('/') {
        return Err("Set Update repo in Settings (e.g. yourname/swarm).".to_string());
    }

    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = ureq::get(&api_url)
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

    // Prefer our Inno Setup installer asset (`Swarm-Setup-*.exe`), fall back to any `.exe`
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.to_lowercase().ends_with(".exe") && a.name.to_lowercase().contains("setup"))
        .or_else(|| release.assets.iter().find(|a| a.name.to_lowercase().ends_with(".exe")));

    let Some(exe_asset) = asset else {
        return Err(format!("Release v{latest} has no .exe installer asset."));
    };

    Ok(Some(UpdateInfo {
        version: latest,
        download_url: exe_asset.browser_download_url.clone(),
        notes_url: release.html_url,
    }))
}

/// Downloads the installer to %TEMP%\Swarm-Update.exe and returns its path.
pub fn download_installer(url: &str) -> Result<PathBuf, String> {
    let resp = ureq::get(url)
        .set("User-Agent", &format!("SwarmBrowser/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let mut reader = resp.into_reader();
    let dest = std::env::temp_dir().join("Swarm-Update.exe");
    let mut file = File::create(&dest).map_err(|e| format!("Cannot create temp file: {e}"))?;
    std::io::copy(&mut reader, &mut file).map_err(|e| format!("Write error: {e}"))?;
    file.flush().map_err(|e| format!("Flush error: {e}"))?;
    Ok(dest)
}

/// Launches the downloaded Inno Setup installer silently to replace the current binary in place.
pub fn launch_installer_and_replace(installer_path: &PathBuf) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let path_str = installer_path.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!(
            "Start-Sleep -Milliseconds 600; Start-Process -FilePath '{path_str}' -ArgumentList '/SILENT','/NORESTART','/CLOSEAPPLICATIONS','/SP-' -Verb RunAs"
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
