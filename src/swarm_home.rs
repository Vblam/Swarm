use crate::newtab_tiles::load_tiles;
use crate::settings::{data_dir, BrowserSettings};
use std::fs;
use std::path::PathBuf;

fn theme_accent(theme: &str) -> (&'static str, &'static str) {
    match theme {
        "crimson" => ("#f43f5e", "#fb7185"),
        "emerald" => ("#10b981", "#34d399"),
        "amber" => ("#f59e0b", "#fbbf24"),
        "oled" => ("#818cf8", "#a5b4fc"),
        _ => ("#6366f1", "#818cf8"),
    }
}

fn bg_color(theme: &str) -> &'static str {
    if theme == "oled" {
        "#000000"
    } else {
        "#0b0e14"
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn search_base(engine: &str) -> &'static str {
    match engine {
        "google" => "https://www.google.com/search?q=",
        "brave" => "https://search.brave.com/search?q=",
        "startpage" => "https://www.startpage.com/do/search?q=",
        _ => "https://duckduckgo.com/?q=",
    }
}

fn search_label(engine: &str) -> &'static str {
    match engine {
        "google" => "Google",
        "brave" => "Brave Search",
        "startpage" => "Startpage",
        _ => "DuckDuckGo",
    }
}

/// Writes Swarm's custom dark start page to `%APPDATA%\SwarmBrowser\swarm_home.html`
/// and returns its `file://` URL.
pub fn write_home_page(settings: &BrowserSettings) -> String {
    let tiles = load_tiles();
    let (accent, accent_soft) = theme_accent(&settings.theme);
    let bg = bg_color(&settings.theme);
    let s_base = search_base(&settings.search_engine);
    let s_label = search_label(&settings.search_engine);
    let shields_text = if settings.enable_adblock {
        "Shields ON"
    } else {
        "Shields OFF"
    };
    let shields_color = if settings.enable_adblock {
        "#22c55e"
    } else {
        "#ef4444"
    };

    let mut tiles_html = String::new();
    for tile in &tiles {
        let initial = tile
            .title
            .chars()
            .next()
            .unwrap_or('S')
            .to_uppercase()
            .to_string();
        let title = escape_html(&tile.title);
        let url = escape_html(&tile.url);
        tiles_html.push_str(&format!(
            r#"<a class="tile" href="{url}">
  <div class="tile-icon">{initial}</div>
  <div class="tile-title">{title}</div>
</a>
"#
        ));
    }

    let html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Swarm</title>
<style>
  :root {{
    --bg: {bg};
    --panel: rgba(255,255,255,0.04);
    --panel-hover: rgba(255,255,255,0.08);
    --border: rgba(255,255,255,0.09);
    --text: #f3f4f6;
    --muted: #9ca3af;
    --accent: {accent};
    --accent-soft: {accent_soft};
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    height: 100%;
    background: radial-gradient(circle at 50% 0%, rgba(99,102,241,0.16), transparent 45%), var(--bg);
    color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    overflow: hidden;
  }}
  .topbar {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 28px;
  }}
  .brand {{
    display: flex;
    align-items: center;
    gap: 10px;
    font-weight: 700;
    font-size: 16px;
    letter-spacing: 0.4px;
  }}
  .brand-dot {{
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 14px var(--accent);
  }}
  .shields {{
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    border-radius: 999px;
    background: var(--panel);
    border: 1px solid var(--border);
    font-size: 12px;
    color: var(--text);
  }}
  .shields-dot {{
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: {shields_color};
  }}
  main {{
    height: calc(100% - 110px);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 28px;
    padding: 0 24px;
  }}
  .clock {{
    font-size: 64px;
    font-weight: 600;
    letter-spacing: -1.5px;
    line-height: 1;
  }}
  .subtitle {{
    color: var(--muted);
    font-size: 14px;
    margin-top: -16px;
  }}
  form.search {{
    width: min(620px, 100%);
    display: flex;
    align-items: center;
    gap: 10px;
    background: rgba(255,255,255,0.06);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 10px 14px;
    transition: border-color .15s, box-shadow .15s;
  }}
  form.search:focus-within {{
    border-color: var(--accent);
    box-shadow: 0 0 0 3px rgba(99,102,241,0.18);
  }}
  form.search input {{
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 15px;
  }}
  form.search input::placeholder {{ color: var(--muted); }}
  form.search button {{
    background: var(--accent);
    color: #fff;
    border: none;
    border-radius: 10px;
    padding: 8px 16px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }}
  form.search button:hover {{ background: var(--accent-soft); }}
  .tiles {{
    width: min(680px, 100%);
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(96px, 1fr));
    gap: 12px;
  }}
  .tile {{
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 16px 10px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--border);
    color: var(--text);
    text-decoration: none;
    transition: background .15s, transform .15s, border-color .15s;
  }}
  .tile:hover {{
    background: var(--panel-hover);
    border-color: var(--accent);
    transform: translateY(-2px);
  }}
  .tile-icon {{
    width: 40px;
    height: 40px;
    border-radius: 12px;
    background: linear-gradient(135deg, var(--accent), rgba(255,255,255,0.14));
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    font-size: 18px;
  }}
  .tile-title {{
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }}
  footer {{
    text-align: center;
    color: var(--muted);
    font-size: 12px;
    padding: 10px 16px;
  }}
  kbd {{
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 2px 6px;
    font-family: inherit;
    font-size: 11px;
    color: var(--text);
  }}
</style>
</head>
<body>
  <div class="topbar">
    <div class="brand"><span class="brand-dot"></span>Swarm Browser</div>
    <div class="shields"><span class="shields-dot"></span>{shields_text} &middot; Rust Network Adblock</div>
  </div>
  <main>
    <div class="clock" id="clock">--:--</div>
    <div class="subtitle">Custom CEF Alloy Shell &middot; Search with {s_label}</div>
    <form class="search" id="searchForm">
      <input id="q" type="text" placeholder="Search {s_label} or enter a URL..." autofocus autocomplete="off">
      <button type="submit">Go</button>
    </form>
    <div class="tiles">
      {tiles_html}
    </div>
  </main>
  <footer>
    <kbd>Alt</kbd>+<kbd>&larr;</kbd> Back &nbsp;&middot;&nbsp;
    <kbd>Alt</kbd>+<kbd>&rarr;</kbd> Forward &nbsp;&middot;&nbsp;
    <kbd>Ctrl</kbd>+<kbd>R</kbd> Reload &nbsp;&middot;&nbsp;
    <kbd>Ctrl</kbd>+<kbd>+</kbd>/<kbd>-</kbd> Zoom
  </footer>
<script>
  const searchBase = "{s_base}";
  function tick() {{
    const now = new Date();
    const h = String(now.getHours()).padStart(2, '0');
    const m = String(now.getMinutes()).padStart(2, '0');
    document.getElementById('clock').textContent = h + ':' + m;
  }}
  tick();
  setInterval(tick, 15000);

  document.getElementById('searchForm').addEventListener('submit', function(e) {{
    e.preventDefault();
    const raw = document.getElementById('q').value.trim();
    if (!raw) return;
    if (/^https?:\/\//i.test(raw)) {{
      window.location.href = raw;
    }} else if (!raw.includes(' ') && raw.includes('.')) {{
      window.location.href = 'https://' + raw;
    }} else {{
      window.location.href = searchBase + encodeURIComponent(raw);
    }}
  }});
</script>
</body>
</html>
"#
    );

    let out_path: PathBuf = data_dir().join("swarm_home.html");
    let _ = fs::write(&out_path, html);
    let normalized = out_path.to_string_lossy().replace('\\', "/");
    if normalized.starts_with('/') {
        format!("file://{normalized}")
    } else {
        format!("file:///{normalized}")
    }
}
