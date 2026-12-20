/// Converts a `spotify:` URI or `open.spotify.com` link into a clean YouTube Music search URL
/// using Spotify's public oEmbed endpoint (no API key or Premium account required).
pub fn is_spotify_link(raw: &str) -> bool {
    let s = raw.trim().to_lowercase();
    s.starts_with("spotify:track:")
        || s.starts_with("spotify:album:")
        || s.starts_with("spotify:playlist:")
        || s.contains("open.spotify.com/track/")
        || s.contains("open.spotify.com/album/")
        || s.contains("open.spotify.com/playlist/")
        || s.contains("open.spotify.com/intl-")
}

pub fn normalize_spotify_url(raw: &str) -> Option<String> {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix("spotify:track:") {
        let id = rest.split(['?', '&', '/']).next()?.trim();
        if !id.is_empty() {
            return Some(format!("https://open.spotify.com/track/{id}"));
        }
    }
    if let Some(rest) = s.strip_prefix("spotify:album:") {
        let id = rest.split(['?', '&', '/']).next()?.trim();
        if !id.is_empty() {
            return Some(format!("https://open.spotify.com/album/{id}"));
        }
    }
    if let Some(rest) = s.strip_prefix("spotify:playlist:") {
        let id = rest.split(['?', '&', '/']).next()?.trim();
        if !id.is_empty() {
            return Some(format!("https://open.spotify.com/playlist/{id}"));
        }
    }
    if s.contains("open.spotify.com/") {
        let clean = s.split('?').next().unwrap_or(s).to_string();
        return Some(clean);
    }
    None
}

pub fn resolve_spotify_to_query(raw: &str) -> Result<String, String> {
    let url = normalize_spotify_url(raw).ok_or_else(|| "Unsupported Spotify link".to_string())?;
    let oembed_url = format!("https://open.spotify.com/oembed?url={}", urlencoding(&url));
    let resp = ureq::get(&oembed_url)
        .set("User-Agent", concat!("SwarmBrowser/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(6))
        .call()
        .map_err(|e| format!("Spotify lookup failed: {e}"))?;
    let body = resp
        .into_string()
        .map_err(|e| format!("Spotify response error: {e}"))?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("Spotify JSON error: {e}"))?;
    let title = json
        .get("title")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim();
    if title.is_empty() {
        return Err("Could not read song title from Spotify link".to_string());
    }
    let author = json
        .get("author_name")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim();
    if !author.is_empty() && !title.to_lowercase().contains(&author.to_lowercase()) {
        Ok(format!("{title} {author} audio"))
    } else {
        Ok(format!("{title} audio"))
    }
}

pub fn resolve_spotify_to_music_url(raw: &str) -> String {
    match resolve_spotify_to_query(raw) {
        Ok(query) => format!(
            "https://www.youtube.com/results?search_query={}#swarm-music",
            urlencoding(&query)
        ),
        Err(_) => format!(
            "https://www.youtube.com/results?search_query={}#swarm-music",
            urlencoding(raw.trim())
        ),
    }
}

pub fn urlencoding(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
