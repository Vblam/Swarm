use crate::settings::BrowserSettings;

fn theme_accent(theme: &str) -> (&'static str, &'static str) {
    match theme {
        "juicer" => ("#9146ff", "#a855f7"),
        "crimson" => ("#f43f5e", "#fb7185"),
        "emerald" => ("#10b981", "#34d399"),
        "amber" => ("#f59e0b", "#fbbf24"),
        "oled" => ("#818cf8", "#a5b4fc"),
        _ => ("#6366f1", "#818cf8"),
    }
}

fn bg_color(theme: &str) -> &'static str {
    match theme {
        "oled" => "#000000",
        "juicer" => "#07060d",
        _ => "#0b0e14",
    }
}

fn search_base(engine: &str) -> &'static str {
    match engine {
        "google" => "https://www.google.com/search?q=",
        "brave" => "https://search.brave.com/search?q=",
        "startpage" => "https://www.startpage.com/do/search?q=",
        "duckduckgo" => "https://duckduckgo.com/?q=",
        _ => "https://www.google.com/search?q=",
    }
}

/// Writes Swarm's interactive Control Center & Start Page to
/// `%APPDATA%\SwarmBrowser\swarm_home.html` and returns its `file://` URL.
pub fn render_home_html(settings: &BrowserSettings, port: u16, token: &str) -> String {
    let (accent, accent_soft) = theme_accent(&settings.theme);
    let bg = bg_color(&settings.theme);
    let s_base = search_base(&settings.search_engine);
    let version = env!("CARGO_PKG_VERSION");

    let html = format!(
        r##"<!DOCTYPE html>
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
    --accent2: #53fc18;
    --accent-soft: {accent_soft};
    --ok: #22c55e;
    --bad: #ef4444;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  .ct-bg-layer {{
    position: fixed; inset: 0; z-index: 0; pointer-events: none;
    background-size: cover; background-position: center; background-repeat: no-repeat;
    will-change: transform; transform: translateZ(0); contain: strict;
    display: none;
  }}
  .ct-bg-scrim {{
    position: fixed; inset: 0; z-index: 1; pointer-events: none;
    display: none;
  }}
  body > *:not(.ct-bg-layer):not(.ct-bg-scrim) {{
    position: relative;
    z-index: 2;
  }}
  .ct-grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 10px; margin: 10px 0 12px; }}
  .ct-swatch {{ display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 8px 10px; border-radius: 10px; background: rgba(255,255,255,0.04); border: 1px solid rgba(255,255,255,0.08); font-size: 12px; }}
  .ct-swatch input[type="color"] {{ width: 32px; height: 24px; border: none; background: transparent; cursor: pointer; padding: 0; }}
  .ct-studio-split {{
    display: grid; grid-template-columns: minmax(280px, 1.15fr) minmax(260px, 0.95fr);
    gap: 16px; align-items: start;
  }}
  @media (max-width: 820px) {{
    .ct-studio-split {{ grid-template-columns: 1fr; }}
  }}
  .ct-preview-wrap {{
    position: sticky; top: 14px;
    border-radius: 14px; overflow: hidden;
    border: 1px solid rgba(255,255,255,0.12);
    box-shadow: 0 14px 36px rgba(0,0,0,0.55);
    background: #07060d;
  }}
  .ct-prev-label {{
    display: flex; align-items: center; justify-content: space-between;
    padding: 6px 10px; font-size: 10.5px; font-weight: 700; letter-spacing: 0.04em;
    text-transform: uppercase; color: #9ca3af;
    background: rgba(0,0,0,0.45); border-bottom: 1px solid rgba(255,255,255,0.06);
  }}
  .ct-prev-chrome {{
    position: relative; overflow: hidden; padding: 7px 8px 6px;
  }}
  .ct-prev-bg {{
    position: absolute; inset: 0; background-size: cover; background-position: center;
    background-repeat: no-repeat; pointer-events: none; z-index: 0;
  }}
  .ct-prev-scrim {{
    position: absolute; inset: 0; pointer-events: none; z-index: 1;
  }}
  .ct-prev-tabs {{
    position: relative; z-index: 2; display: flex; gap: 5px; margin-bottom: 6px;
  }}
  .ct-prev-tab {{
    padding: 4px 9px; border-radius: 7px 7px 0 0; font-size: 10.5px;
    border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.04);
    color: #9ca3af; display: flex; align-items: center; gap: 5px;
  }}
  .ct-prev-tab.active {{
    background: rgba(255,255,255,0.12); color: #f3f4f6; font-weight: 600;
  }}
  .ct-prev-dot {{ width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }}
  .ct-prev-nav {{
    position: relative; z-index: 2; display: flex; align-items: center; gap: 5px;
  }}
  .ct-prev-addr {{
    flex: 1; min-width: 0; font-size: 10.5px; padding: 4px 9px; border-radius: 999px;
    background: rgba(0,0,0,0.42); border: 1px solid #9146ff; color: #f3f4f6;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }}
  .ct-prev-pill {{
    font-size: 9.5px; font-weight: 700; padding: 3px 7px; border-radius: 999px;
    border: 1px solid rgba(83,252,24,0.55); color: #b7ff9a; background: rgba(83,252,24,0.10);
  }}
  .ct-prev-body {{
    position: relative; height: 158px; overflow: hidden;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 14px; gap: 10px;
  }}
  .ct-prev-search {{
    position: relative; z-index: 2; width: 78%; padding: 6px 11px;
    border-radius: 999px; font-size: 10.5px;
    background: rgba(0,0,0,0.46); border: 1px solid rgba(255,255,255,0.16);
  }}
  .ct-prev-tiles {{
    position: relative; z-index: 2; display: flex; gap: 9px;
  }}
  .ct-prev-tile {{
    width: 58px; padding: 8px 6px; border-radius: 10px; text-align: center;
    background: rgba(255,255,255,0.08); border: 1px solid rgba(255,255,255,0.12);
    font-size: 9.5px; font-weight: 600;
  }}
  html, body {{
    min-height: 100%;
    background:
      radial-gradient(circle at 22% 0%, rgba(145,70,255,0.26), transparent 44%),
      radial-gradient(circle at 78% 6%, rgba(83,252,24,0.11), transparent 38%),
      var(--bg);
    color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
  }}
  .topbar {{
    display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 12px;
    padding: 14px 24px; border-bottom: 1px solid var(--border);
    background: rgba(11,14,20,0.86);
    position: sticky; top: 0; z-index: 20;
  }}
  .brand {{ display: flex; align-items: center; gap: 10px; font-weight: 700; font-size: 15px; }}
  .brand-dot {{ width: 10px; height: 10px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 12px var(--accent); }}
  .nav {{ display: flex; gap: 6px; flex-wrap: wrap; }}
  .nav button {{
    background: transparent; border: 1px solid transparent; color: var(--muted);
    padding: 6px 12px; border-radius: 10px; font-size: 13px; font-weight: 600; cursor: pointer;
  }}
  .nav button:hover {{ color: var(--text); background: var(--panel); }}
  .nav button.active {{ color: var(--text); background: var(--panel-hover); border-color: var(--border); }}
  .shields-pill {{
    justify-self: end;
    display: inline-flex; align-items: center; gap: 8px; padding: 6px 12px;
    border-radius: 999px; background: var(--panel); border: 1px solid var(--border);
    font-size: 12px; font-weight: 600; color: var(--text); cursor: pointer;
  }}
  .dot {{ width: 8px; height: 8px; border-radius: 50%; background: var(--ok); }}
  .dot.off {{ background: var(--bad); }}
  #updateBanner {{
    display: none; margin: 14px auto 0; width: min(920px, 92%);
    padding: 10px 16px; border-radius: 12px;
    background: rgba(99,102,241,0.18); border: 1px solid var(--accent);
    align-items: center; justify-content: space-between; gap: 12px; font-size: 13px;
  }}
  .wrap {{ width: min(920px, 92%); margin: 0 auto; padding: 28px 0 40px; }}
  .panel {{ display: none; }}
  .panel.active {{ display: block; }}
  .hero {{ display: flex; flex-direction: column; align-items: center; gap: 22px; padding: 36px 0 24px; }}
  .clock {{ font-size: 62px; font-weight: 600; letter-spacing: -1.5px; line-height: 1; }}
  form.search {{
    width: min(640px, 100%); display: flex; align-items: center; gap: 10px;
    background: rgba(255,255,255,0.06); border: 1px solid var(--border);
    border-radius: 16px; padding: 10px 14px;
  }}
  form.search:focus-within {{ border-color: var(--accent); box-shadow: 0 0 0 3px rgba(99,102,241,0.18); }}
  form.search input {{ flex: 1; background: transparent; border: none; outline: none; color: var(--text); font-size: 15px; }}
  .btn {{
    background: var(--accent); color: #fff; border: none; border-radius: 10px;
    padding: 8px 14px; font-size: 13px; font-weight: 600; cursor: pointer;
  }}
  .btn:hover {{ background: var(--accent-soft); }}
  .btn.ghost {{ background: var(--panel); color: var(--text); border: 1px solid var(--border); }}
  .btn.danger {{ background: rgba(239,68,68,0.18); color: #fca5a5; border: 1px solid rgba(239,68,68,0.4); }}
  .tiles {{ display: flex; flex-wrap: wrap; justify-content: center; gap: 12px; width: 100%; max-width: 780px; margin-top: 10px; }}
  .tile {{
    position: relative; width: 112px; display: flex; flex-direction: column; align-items: center; gap: 8px;
    padding: 16px 10px; border-radius: 14px; background: var(--panel); border: 1px solid var(--border);
    color: var(--text); text-decoration: none;
  }}
  .tile:hover {{ background: var(--panel-hover); border-color: var(--accent); }}
  .tile-del {{
    position: absolute; top: 6px; right: 6px; width: 20px; height: 20px; border-radius: 50%;
    border: none; background: rgba(0,0,0,0.45); color: var(--muted); cursor: pointer; font-size: 12px; display: none;
  }}
  .tile:hover .tile-del {{ display: flex; align-items: center; justify-content: center; }}
  .tile-icon {{
    width: 40px; height: 40px; border-radius: 12px;
    background: linear-gradient(135deg, var(--accent), rgba(255,255,255,0.14));
    display: flex; align-items: center; justify-content: center; font-weight: 700; font-size: 18px;
  }}
  .tile-title {{ font-size: 12px; color: var(--muted); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .card {{
    background: var(--panel); border: 1px solid var(--border); border-radius: 16px;
    padding: 18px 20px; margin-bottom: 14px;
  }}
  .card h3 {{ font-size: 15px; margin-bottom: 12px; }}
  .row {{ display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }}
  .row:last-child {{ border-bottom: none; }}
  .row small {{ color: var(--muted); display: block; margin-top: 2px; font-size: 12px; }}
  .inline {{ display: flex; gap: 8px; flex-wrap: wrap; align-items: center; margin-top: 10px; }}
  input.field, select.field {{
    background: rgba(255,255,255,0.06); border: 1px solid var(--border); color: var(--text);
    border-radius: 10px; padding: 8px 12px; font-size: 13px; outline: none;
  }}
  select.field option {{ background: #111827; color: #f3f4f6; }}
  .list-item {{
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 0; border-bottom: 1px solid rgba(255,255,255,0.05); font-size: 13px;
  }}
  .list-item a {{ color: var(--text); text-decoration: none; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; }}
  .list-item a:hover {{ color: var(--accent-soft); }}
  .muted {{ color: var(--muted); font-size: 12px; }}
  .toast {{
    position: fixed; bottom: 20px; right: 20px; padding: 10px 16px; border-radius: 10px;
    background: #111827; border: 1px solid var(--accent); color: var(--text); font-size: 13px;
    opacity: 0; transition: opacity .2s; pointer-events: none; z-index: 99;
  }}
  .toast.show {{ opacity: 1; }}
  .brand-avatar {{
    width: 24px; height: 24px; border-radius: 50%; object-fit: cover;
    border: 1.5px solid #9146ff; box-shadow: 0 0 10px rgba(145,70,255,0.55);
  }}
  .juicer-tag {{
    font-size: 10px; font-weight: 800; letter-spacing: 0.9px; text-transform: uppercase;
    padding: 2px 7px; border-radius: 999px;
    background: linear-gradient(90deg, rgba(145,70,255,0.32), rgba(83,252,24,0.2));
    border: 1px solid rgba(83,252,24,0.45); color: #d9f99d;
  }}
  .hero-badge {{
    display: flex; align-items: center; gap: 14px;
  }}
  .hero-avatar {{
    width: 62px; height: 62px; border-radius: 50%; object-fit: cover;
    border: 2px solid #9146ff;
    box-shadow: 0 0 24px rgba(145,70,255,0.55), 0 0 8px rgba(83,252,24,0.35);
  }}
  .xqc-quote {{
    font-size: 12.5px; font-weight: 700; letter-spacing: 1.2px; text-transform: uppercase;
    color: #c4b5fd; background: rgba(145,70,255,0.12);
    border: 1px solid rgba(145,70,255,0.28); padding: 5px 14px; border-radius: 999px;
    cursor: pointer; transition: transform .12s, border-color .15s;
  }}
  .xqc-quote:hover {{ border-color: #53fc18; color: #ecfccb; transform: translateY(-1px); }}
  .xqc-hub {{
    display: flex; flex-wrap: wrap; justify-content: center; gap: 8px;
    width: 100%; max-width: 720px;
  }}
  .xqc-pill {{
    display: inline-flex; align-items: center; gap: 7px;
    padding: 7px 13px; border-radius: 999px; text-decoration: none;
    font-size: 12px; font-weight: 700; color: #f5f3ff;
    background: rgba(255,255,255,0.045); border: 1px solid rgba(255,255,255,0.1);
    transition: transform .12s, border-color .15s, background .15s;
  }}
  .xqc-pill:hover {{ transform: translateY(-1px); background: rgba(145,70,255,0.18); border-color: #9146ff; }}
  .xqc-pill.twitch:hover {{ border-color: #9146ff; box-shadow: 0 0 14px rgba(145,70,255,0.3); }}
  .xqc-pill.kick:hover {{ border-color: #53fc18; background: rgba(83,252,24,0.12); box-shadow: 0 0 14px rgba(83,252,24,0.25); }}
  .xqc-pill.yt:hover {{ border-color: #ef4444; background: rgba(239,68,68,0.14); }}
  .pill-dot {{ width: 7px; height: 7px; border-radius: 50%; }}
  .hud-strip {{
    display: grid; grid-template-columns: repeat(3, minmax(140px, 1fr)); gap: 10px;
    width: min(640px, 100%); margin-top: 2px;
  }}
  .hud-card {{
    background: rgba(145,70,255,0.08); border: 1px solid rgba(145,70,255,0.22);
    border-radius: 12px; padding: 10px 14px; text-align: center;
  }}
  .hud-val {{ font-size: 18px; font-weight: 800; color: #f5f3ff; }}
  .hud-val.green {{ color: #86efac; }}
  .hud-lbl {{ font-size: 11px; color: var(--muted); margin-top: 2px; text-transform: uppercase; letter-spacing: 0.7px; }}
</style>
</head>
<body>
<div class="ct-bg-layer" id="ctBgLayer"></div>
<div class="ct-bg-scrim" id="ctBgScrim"></div>
  <header class="topbar">
    <div class="brand"><img class="brand-avatar" src="http://127.0.0.1:{port}/assets/logo.png?token={token}" alt="xQc">Swarm <span class="juicer-tag" id="juicerTag" style="display:none">JUICER</span> <span class="muted" id="verLabel">v{version}</span></div>
    <nav class="nav" id="nav">
      <button data-tab="home" class="active">Home</button>
      <button data-tab="shields">Shields</button>
      <button data-tab="bookmarks">Bookmarks</button>
      <button data-tab="history">History</button>
      <button data-tab="downloads">Downloads</button>
      <button data-tab="settings">Settings</button>
      <button data-tab="updates">Updates</button>
    </nav>
    <button class="shields-pill" id="topShieldBtn"><span class="dot" id="topShieldDot"></span><span id="topShieldText">Shields ON</span></button>
  </header>

  <div id="updateBanner">
    <span id="updateBannerText">Update available!</span>
    <button class="btn" id="bannerInstallBtn">Install update</button>
  </div>

  <div class="wrap">
    <section class="panel active" id="tab-home">
      <div class="hero">
        <div class="hero-badge">
          <img class="hero-avatar" src="http://127.0.0.1:{port}/assets/logo.png?token={token}" alt="xQc">
          <div class="clock" id="clock">--:--</div>
        </div>
        <div class="xqc-quote" id="xqcQuote" style="display:none" title="Click for another Juicer line">I ENJOYED MY STAY · xqcL</div>
        <form class="search" id="searchForm">
          <input id="q" type="text" placeholder="Search the web, chat... or enter a URL" autofocus autocomplete="off">
          <button class="btn" type="submit" id="searchSubmitBtn">Search</button>
        </form>
        <div class="xqc-hub" id="xqcHub" style="display:none">
          <a class="xqc-pill twitch" href="https://www.twitch.tv/xqc"><span class="pill-dot" style="background:#9146ff"></span>xQc Twitch</a>
          <a class="xqc-pill kick" href="https://kick.com/xqc"><span class="pill-dot" style="background:#53fc18"></span>xQc Kick</a>
          <a class="xqc-pill yt" href="https://www.youtube.com/@xQcOW"><span class="pill-dot" style="background:#ef4444"></span>xQc YouTube</a>
          <a class="xqc-pill yt" href="https://www.youtube.com/@xQcClips"><span class="pill-dot" style="background:#f97316"></span>xQc Clips</a>
          <a class="xqc-pill" href="https://www.reddit.com/r/xqcow/"><span class="pill-dot" style="background:#ff4500"></span>r/xqcow</a>
          <a class="xqc-pill" href="https://x.com/xQc"><span class="pill-dot" style="background:#e5e7eb"></span>@xQc</a>
        </div>
        <div class="hud-strip">
          <div class="hud-card"><div class="hud-val green" id="hudAds">0</div><div class="hud-lbl">Ads Sniped</div></div>
          <div class="hud-card"><div class="hud-val" id="hudRam">-- MB</div><div class="hud-lbl">Swarm RAM</div></div>
          <div class="hud-card"><div class="hud-val" style="color:#c4b5fd">Ctrl+K</div><div class="hud-lbl">Command Palette</div></div>
        </div>
        <div class="tiles" id="tilesGrid"></div>
        <div class="inline">
          <input class="field" id="tileTitle" placeholder="Tile name">
          <input class="field" id="tileUrl" placeholder="https://example.com">
          <button class="btn ghost" id="addTileBtn">+ Add tile</button>
        </div>
      </div>
    </section>

    <section class="panel" id="tab-shields">
      <div class="card">
        <h3>Swarm Shields (Rust Network Adblock)</h3>
        <div class="row">
          <div><strong>Block ads, trackers &amp; popups</strong><small>Intercepts requests natively in CEF before they download</small></div>
          <button class="btn" id="shieldToggleBtn">Enabled</button>
        </div>
      </div>
      <div class="card">
        <h3>Whitelisted sites</h3>
        <div class="inline">
          <input class="field" id="wlInput" placeholder="example.com" style="flex:1">
          <button class="btn" id="wlAddBtn">Add site</button>
        </div>
        <div id="wlList" style="margin-top:12px"></div>
      </div>
    </section>

    <section class="panel" id="tab-bookmarks">
      <div class="card">
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px">
          <h3 style="margin:0">Bookmarks</h3>
          <div style="display:flex;gap:6px;flex-wrap:wrap">
            <button class="btn secondary" data-bm-import="chrome">Import Chrome</button>
            <button class="btn secondary" data-bm-import="brave">Import Brave</button>
            <button class="btn secondary" data-bm-import="edge">Import Edge</button>
            <button class="btn" data-bm-import="all">Import All</button>
          </div>
        </div>
        <div class="inline">
          <input class="field" id="bmTitle" placeholder="Title">
          <input class="field" id="bmUrl" placeholder="https://..." style="flex:1">
          <button class="btn" id="bmAddBtn">Save</button>
        </div>
        <div id="bmList" style="margin-top:12px"></div>
      </div>
    </section>

    <section class="panel" id="tab-history">
      <div class="card">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px">
          <h3 style="margin:0">Browsing History</h3>
          <button class="btn danger" id="clearHistBtn">Clear history</button>
        </div>
        <div id="histList"></div>
      </div>
    </section>

    <section class="panel" id="tab-downloads">
      <div class="card">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px">
          <h3 style="margin:0">Downloads</h3>
          <button class="btn ghost" id="openDlFolderBtn">Open folder</button>
        </div>
        <div id="dlList"></div>
      </div>
    </section>

    <section class="panel" id="tab-settings">
      <div class="card">
        <h3>Appearance &amp; Search</h3>
        <div class="row">
          <div><strong>Theme</strong><small>Applies to Swarm Control Center</small></div>
          <select class="field" id="sTheme">
            <option value="juicer">Juicer (xQc)</option>
            <option value="indigo">Indigo</option>
            <option value="crimson">Crimson</option>
            <option value="emerald">Emerald</option>
            <option value="amber">Amber</option>
            <option value="oled">OLED Black</option>
            <option value="custom">Custom Theme Studio</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Search engine</strong></div>
          <select class="field" id="sSearch">
            <option value="duckduckgo">DuckDuckGo</option>
            <option value="google">Google</option>
            <option value="brave">Brave Search</option>
            <option value="startpage">Startpage</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Home URL</strong><small>Use swarm://newtab for this dashboard</small></div>
          <input class="field" id="sHome" style="width:260px">
        </div>
        <div class="row"><div><strong>Show Bookmarks Bar</strong><small>Toggle anytime with Ctrl+Shift+B</small></div><input type="checkbox" id="sBmBar"></div>
        <div class="row"><div><strong>Show xQc / Juicer mode on Home</strong><small>Shows xQc quick links (Twitch, Kick, YouTube, Clips, Reddit, X) &amp; Juicer tag/quotes</small></div><input type="checkbox" id="sXqcHub"></div>
        <div class="row"><div><strong>Restore tabs on startup</strong><small>Reopen your previous tabs when Swarm launches</small></div><input type="checkbox" id="sRestore"></div>
        <div class="row"><div><strong>Default Browser</strong><div class="muted">Set Swarm as your official Windows web browser</div></div><button class="btn" id="setDefBtn" type="button">Set as Default</button></div>
      </div>
      <div class="card">
        <h3>GPU &amp; Memory Optimization (applies on restart)</h3>
        <div class="row">
          <div><strong>GPU Backend</strong></div>
          <select class="field" id="sGpu">
            <option value="d3d11">Direct3D 11</option>
            <option value="d3d11on12">D3D11 on D3D12</option>
            <option value="vulkan">Vulkan</option>
          </select>
        </div>
        <div class="row">
          <div><strong>Renderer process limit</strong><small>2 = lowest RAM, 8 = max isolation</small></div>
          <input class="field" id="sProc" type="number" min="2" max="8" style="width:90px">
        </div>
        <div class="row">
          <div><strong>JS Heap limit (MB)</strong></div>
          <input class="field" id="sHeap" type="number" min="256" max="2048" step="128" style="width:110px">
        </div>
        <div class="row"><div><strong>Hardware video decode</strong></div><input type="checkbox" id="sHwVid"></div>
        <div class="row"><div><strong>Unpacked extensions</strong></div><input type="checkbox" id="sExt"></div>
        <div class="row">
          <div><strong>Ultra-Low RAM Mode (Opt-In)</strong><small>Disables Site Isolation — saves 10–13%+ RAM on multi-tab/iframe sessions, but reduces cross-origin security. Restart required.</small></div>
          <input type="checkbox" id="sUltraRam">
        </div>
        <div class="row">
          <div><strong>Default Windows Browser</strong><small>Opens Windows Default Apps so you can set Swarm as your default browser</small></div>
          <button class="btn secondary" id="setDefaultBrowserBtn" type="button">Set as Default</button>
        </div>
      </div>
      <div class="card" id="themeStudioCard">
        <h3>Custom Theme Studio</h3>
        <small style="display:block;color:var(--muted);margin-bottom:12px;">Pick colors for every part of Swarm and use any image or animated GIF — watch the live preview on the right update as you tweak.</small>
        <div class="ct-studio-split">
          <div>
            <div class="ct-grid">
              <label class="ct-swatch"><span>Accent</span><input type="color" id="ctAccent" value="#9146ff"></label>
              <label class="ct-swatch"><span>Highlight</span><input type="color" id="ctAccent2" value="#53fc18"></label>
              <label class="ct-swatch"><span>Top Bar</span><input type="color" id="ctBar" value="#100d1d"></label>
              <label class="ct-swatch"><span>Background</span><input type="color" id="ctBg" value="#07060d"></label>
              <label class="ct-swatch"><span>Text Color</span><input type="color" id="ctText" value="#f3f4f6"></label>
            </div>
            <div class="row">
              <div><strong>Wallpaper / GIF URL</strong><small>Direct .gif, .png, .jpg, or .webp URL</small></div>
              <input class="field" id="ctBgUrl" type="text" placeholder="https://example.com/theme.gif" style="width:210px;">
            </div>
            <div class="row">
              <div><strong>Upload local image / GIF</strong><small>Max 12 MB · stored locally</small></div>
              <div style="display:flex;gap:6px;align-items:center;">
                <input type="file" id="ctFileInput" accept="image/*" style="display:none;">
                <button class="btn ghost" type="button" id="ctUploadBtn">Choose File</button>
                <button class="btn ghost" type="button" id="ctClearBgBtn">Clear</button>
              </div>
            </div>
            <div class="row">
              <div><strong>Dim overlay</strong><small id="ctOpacityVal">40%</small></div>
              <input type="range" id="ctOpacity" min="0" max="95" value="40" style="width:150px;">
            </div>
            <div class="row">
              <div><strong>Blur</strong><small id="ctBlurVal">0px</small></div>
              <input type="range" id="ctBlur" min="0" max="20" value="0" style="width:150px;">
            </div>
            <div style="display:flex;gap:8px;margin-top:12px;">
              <button class="btn" type="button" id="ctSaveBtn">Apply &amp; Save</button>
              <button class="btn ghost" type="button" id="ctResetBtn">Reset to Juicer</button>
            </div>
          </div>

          <div class="ct-preview-wrap" id="ctPreviewWrap">
            <div class="ct-prev-label"><span>Live Preview</span><span id="ctPrevTag">Custom</span></div>
            <div class="ct-prev-chrome" id="ctPrevChrome">
              <div class="ct-prev-bg" id="ctPrevChromeBg"></div>
              <div class="ct-prev-scrim" id="ctPrevChromeScrim"></div>
              <div class="ct-prev-tabs">
                <div class="ct-prev-tab active" id="ctPrevTabActive"><span class="ct-prev-dot" id="ctPrevDot"></span><span>xQc - Twitch</span></div>
                <div class="ct-prev-tab" id="ctPrevTabIdle"><span>New Tab</span></div>
              </div>
              <div class="ct-prev-nav">
                <div class="ct-prev-addr" id="ctPrevAddr">https://www.twitch.tv/xqc</div>
                <div class="ct-prev-pill" id="ctPrevPill">🛡 ON</div>
              </div>
            </div>
            <div class="ct-prev-body" id="ctPrevBody">
              <div class="ct-prev-bg" id="ctPrevBodyBg"></div>
              <div class="ct-prev-scrim" id="ctPrevBodyScrim"></div>
              <div class="ct-prev-search" id="ctPrevSearch">Search the web...</div>
              <div class="ct-prev-tiles" id="ctPrevTiles">
                <div class="ct-prev-tile">Twitch</div>
                <div class="ct-prev-tile">Kick</div>
                <div class="ct-prev-tile">YouTube</div>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div class="card">
        <h3>Privacy &amp; Extras</h3>
        <div class="row"><div><strong>7TV emote support (Twitch)</strong></div><input type="checkbox" id="s7tv"></div>
        <div class="row"><div><strong>SponsorBlock (YouTube)</strong></div><input type="checkbox" id="sSb"></div>
        <div class="row"><div><strong>YouTube Auto-Max Quality (4K / 1440p / 1080p)</strong></div><input type="checkbox" id="sYtQ"></div>
        <div class="row"><div><strong>Twitch Stream Ad-Block (VAFT)</strong></div><input type="checkbox" id="sTwAd"></div>
        <div class="row"><div><strong>Twitch Channel Points Auto-Claim</strong></div><input type="checkbox" id="sClaim"></div>
        <div class="row"><div><strong>Cookie banner dismisser</strong></div><input type="checkbox" id="sCookie"></div>
        <div class="row"><div><strong>Strip tracking parameters</strong></div><input type="checkbox" id="sTrack"></div>
      </div>
      <div class="card">
        <h3>UI Sound Effects <span style="font-size:11px;font-weight:500;color:var(--muted);">(Off by default)</span></h3>
        <div class="row"><div><strong>Enable UI sound effects</strong><small>Zero overhead when off — Web Audio synth</small></div><input type="checkbox" id="sSfxEn"></div>
        <div class="row">
          <div><strong>Volume</strong><small id="sSfxVolVal">35%</small></div>
          <input type="range" id="sSfxVol" min="0" max="100" value="35" style="width:160px;">
        </div>
        <div class="row">
          <div><strong>Sound pack</strong></div>
          <select class="field" id="sSfxPack">
            <option value="juicer">Juicer (xQc YouTube Edit)</option>
            <option value="soft">Soft (Opera-style)</option>
            <option value="mechanical">Mechanical Click</option>
            <option value="glass">Glass Tap</option>
            <option value="cyber">Cyber Synth</option>
          </select>
        </div>
        <div class="row"><div><strong>New tab sound</strong></div><input type="checkbox" id="sSfxOpen"></div>
        <div class="row"><div><strong>Close tab sound</strong></div><input type="checkbox" id="sSfxClose"></div>
        <div class="row"><div><strong>Switch tab sound</strong></div><input type="checkbox" id="sSfxSwitch"></div>
        <div class="row"><div><strong>Toolbar button clicks</strong></div><input type="checkbox" id="sSfxClick"></div>
        <div class="row"><div><strong>Keyboard typing sound</strong><small>Address bar &amp; webpage typing (thock / pop)</small></div><input type="checkbox" id="sSfxType"></div>
        <div style="display:flex;gap:8px;margin-top:14px;">
          <button class="btn ghost" type="button" id="testSfxBtn">Test UI Sound</button>
          <button class="btn ghost" type="button" id="testTypeSfxBtn">Test Typing</button>
          <button class="btn" id="saveSettingsBtn">Save settings</button>
        </div>
      </div>
    </section>

    <section class="panel" id="tab-updates">
      <div class="card">
        <div style="display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;margin-bottom:14px;">
          <div>
            <h3 style="margin-bottom:4px;">Swarm Auto-Updater</h3>
            <div style="font-size:12px;color:var(--muted);" id="updStatusText">Checking...</div>
          </div>
          <div style="display:flex;align-items:center;gap:8px;">
            <span style="padding:4px 10px;border-radius:999px;background:rgba(255,255,255,0.06);border:1px solid var(--border);font-size:12px;font-weight:700;" id="updCurVer">v{version}</span>
            <span style="font-size:12px;color:var(--muted);display:none;" id="updArrow">→</span>
            <span style="padding:4px 10px;border-radius:999px;background:rgba(145,70,255,0.18);border:1px solid rgba(145,70,255,0.5);color:#d8b4fe;font-size:12px;font-weight:700;display:none;" id="updNewVer"></span>
            <span style="padding:4px 10px;border-radius:999px;background:rgba(83,252,24,0.12);border:1px solid rgba(83,252,24,0.35);color:#86efac;font-size:11px;font-weight:700;display:none;" id="updFastBadge">⚡ Fast in-place update</span>
          </div>
        </div>

        <div id="updProgWrap" style="display:none;margin:12px 0 16px;padding:12px 14px;border-radius:12px;background:rgba(0,0,0,0.32);border:1px solid var(--border);">
          <div style="display:flex;align-items:center;justify-content:space-between;font-size:12.5px;margin-bottom:8px;">
            <strong id="updProgStage">Downloading...</strong>
            <span style="font-family:Consolas,monospace;color:#c4b5fd;font-weight:700;" id="updProgPct">0%</span>
          </div>
          <div style="width:100%;height:9px;border-radius:999px;background:rgba(255,255,255,0.08);overflow:hidden;">
            <div id="updProgBar" style="width:0%;height:100%;border-radius:999px;background:linear-gradient(90deg,var(--accent),var(--accent2));transition:width 140ms ease;"></div>
          </div>
          <div style="display:flex;align-items:center;justify-content:space-between;font-size:11.5px;color:var(--muted);margin-top:7px;">
            <span id="updProgBytes">0.0 MB</span>
            <span id="updProgSpeed"></span>
          </div>
        </div>

        <div id="updNotesWrap" style="display:none;margin:0 0 14px;padding:11px 13px;border-radius:10px;background:rgba(255,255,255,0.03);border:1px solid var(--border);font-size:12px;line-height:1.5;color:#cbd5e1;white-space:pre-wrap;max-height:160px;overflow-y:auto;"></div>

        <div class="inline" style="margin-bottom:14px;">
          <button class="btn" id="installUpdBtn" style="display:none">Update &amp; Restart</button>
          <button class="btn ghost" id="checkUpdBtn">Check now</button>
        </div>

        <div class="row">
          <div><strong>Auto-check for updates</strong><small>Checks GitHub Releases silently on startup</small></div>
          <input type="checkbox" id="sAutoUpd">
        </div>
        <div class="row">
          <div><strong>GitHub Releases repo</strong><small>owner/repo hosting Swarm releases</small></div>
          <div style="display:flex;gap:8px;align-items:center;">
            <input class="field" id="sRepo" style="width:200px">
            <button class="btn ghost" id="saveUpdRepoBtn">Save</button>
          </div>
        </div>
      </div>
    </section>
  </div>

  <div class="toast" id="toast"></div>

<script>
const API = "http://127.0.0.1:{port}";
const TOKEN = "{token}";
let state = null;
let searchBase = "{s_base}";

function toast(msg) {{
  const el = document.getElementById('toast');
  el.textContent = msg;
  el.classList.add('show');
  setTimeout(() => el.classList.remove('show'), 2600);
}}

async function api(method, path, body) {{
  const opts = {{ method, cache: 'no-store', headers: {{ 'Content-Type': 'application/json' }} }};
  if (body) opts.body = JSON.stringify(body);
  const res = await fetch(`${{API}}${{path}}?token=${{encodeURIComponent(TOKEN)}}&_t=${{Date.now()}}`, opts);
  return res.json();
}}

function tick() {{
  const now = new Date();
  document.getElementById('clock').textContent =
    String(now.getHours()).padStart(2,'0') + ':' + String(now.getMinutes()).padStart(2,'0');
}}
tick(); setInterval(tick, 15000);

document.querySelectorAll('#nav button').forEach(btn => {{
  btn.addEventListener('click', () => {{
    document.querySelectorAll('#nav button').forEach(b => b.classList.remove('active'));
    document.querySelectorAll('.panel').forEach(p => p.classList.remove('active'));
    btn.classList.add('active');
    document.getElementById('tab-' + btn.dataset.tab).classList.add('active');
  }});
}});

document.getElementById('searchForm').addEventListener('submit', e => {{
  e.preventDefault();
  const raw = document.getElementById('q').value.trim();
  if (!raw) return;
  if (/^https?:\/\//i.test(raw)) location.href = raw;
  else if (!raw.includes(' ') && raw.includes('.')) location.href = 'https://' + raw;
  else location.href = searchBase + encodeURIComponent(raw);
}});

function renderTiles(tiles) {{
  const grid = document.getElementById('tilesGrid');
  grid.innerHTML = '';
  (tiles || []).forEach(t => {{
    const a = document.createElement('a');
    a.className = 'tile';
    a.href = t.url;
    a.onauxclick = (ev) => {{ if (ev.button === 1) {{ ev.preventDefault(); api('POST', '/api/tabs/new', {{ url: t.url, activate: false }}); }} }};
    const ch = (t.title || 'S').charAt(0).toUpperCase();
    const icon = document.createElement('div');
    icon.className = 'tile-icon';
    icon.textContent = ch;
    const ttl = document.createElement('div');
    ttl.className = 'tile-title';
    ttl.textContent = t.title;
    a.append(icon, ttl);
    const del = document.createElement('button');
    del.className = 'tile-del'; del.textContent = '×';
    del.onclick = async (ev) => {{
      ev.preventDefault(); ev.stopPropagation();
      const next = await api('POST', '/api/tiles/remove', {{ id: t.id }});
      renderTiles(next);
    }};
    a.appendChild(del);
    grid.appendChild(a);
  }});
}}

function renderBookmarks(items) {{
  const el = document.getElementById('bmList');
  el.innerHTML = '';
  (items || []).forEach(b => {{
    const row = document.createElement('div'); row.className = 'list-item';
    const a = document.createElement('a'); a.href = b.url; a.textContent = `${{b.title}} — ${{b.url}}`; a.onauxclick = (ev) => {{ if (ev.button === 1) {{ ev.preventDefault(); api('POST', '/api/tabs/new', {{ url: b.url, activate: false }}); }} }};
    const del = document.createElement('button'); del.className = 'btn danger'; del.textContent = 'Remove';
    del.onclick = async () => {{
      const next = await api('POST', '/api/bookmarks/remove', {{ id: b.id }});
      renderBookmarks(next);
    }};
    row.append(a, del); el.appendChild(row);
  }});
}}


function formatBytes(b) {{
  const n = Number(b) || 0;
  if (n < 1024) return `${{n}} B`;
  if (n < 1024 * 1024) return `${{(n / 1024).toFixed(1)}} KB`;
  if (n < 1024 * 1024 * 1024) return `${{(n / (1024 * 1024)).toFixed(2)}} MB`;
  return `${{(n / (1024 * 1024 * 1024)).toFixed(2)}} GB`;
}}

function renderDownloads(items) {{
  const el = document.getElementById('dlList');
  if (!el) return;
  el.innerHTML = '';
  if (!items || !items.length) {{
    el.innerHTML = '<div class="muted">No downloads yet.</div>'; return;
  }}
  items.forEach(d => {{
    const row = document.createElement('div'); row.className = 'list-item';
    const isActive = d.in_progress && !d.complete && !d.canceled;
    const pct = d.complete ? 'Done' : (d.canceled ? 'Canceled' : (d.percent >= 0 ? `${{d.percent}}%` : 'Downloading...'));
    const sizeText = d.total_bytes > 0 && isActive
      ? `${{formatBytes(d.received_bytes)}} / ${{formatBytes(d.total_bytes)}}`
      : formatBytes(d.received_bytes > 0 ? d.received_bytes : d.total_bytes);
    const info = document.createElement('div');
    info.style.flex = '1';
    const barHtml = isActive
      ? `<div style="height:5px;border-radius:999px;background:rgba(255,255,255,0.08);margin-top:6px;overflow:hidden"><div style="height:100%;width:${{Math.max(4, d.percent || 0)}}%;background:var(--accent);transition:width .25s"></div></div>`
      : '';
    info.innerHTML = `<div style="font-weight:600"></div><div class="muted">${{sizeText}} &middot; ${{pct}}</div>${{barHtml}}`;
    info.firstChild.textContent = d.filename || d.url;
    const showBtn = document.createElement('button');
    showBtn.className = 'btn ghost';
    showBtn.textContent = 'Show in folder';
    showBtn.onclick = () => api('POST', '/api/downloads/open_folder', {{ path: d.full_path }}).then(() => toast('Opened in Explorer'));
    row.append(info, showBtn);
    el.appendChild(row);
  }});
}}

function renderHistory(items) {{
  const el = document.getElementById('histList');
  el.innerHTML = '';
  if (!items || !items.length) {{
    el.innerHTML = '<div class="muted">No history recorded yet.</div>'; return;
  }}
  items.forEach(h => {{
    const row = document.createElement('div'); row.className = 'list-item';
    const a = document.createElement('a'); a.href = h.url; a.textContent = h.title || h.url; a.onauxclick = (ev) => {{ if (ev.button === 1) {{ ev.preventDefault(); api('POST', '/api/tabs/new', {{ url: h.url, activate: false }}); }} }};
    const del = document.createElement('button'); del.className = 'btn ghost'; del.textContent = '×';
    del.onclick = async () => {{
      await api('POST', '/api/history/delete', {{ id: h.id }});
      loadState();
    }};
    row.append(a, del); el.appendChild(row);
  }});
}}

function renderWhitelist(list) {{
  const el = document.getElementById('wlList');
  el.innerHTML = '';
  if (!list || !list.length) {{
    el.innerHTML = '<div class="muted">No whitelisted sites.</div>'; return;
  }}
  list.forEach(d => {{
    const row = document.createElement('div'); row.className = 'list-item';
    const span = document.createElement('span'); span.textContent = d;
    const del = document.createElement('button'); del.className = 'btn danger'; del.textContent = 'Remove';
    del.onclick = async () => {{
      const next = await api('POST', '/api/adblock/whitelist', {{ domain: d, action: 'remove' }});
      renderWhitelist(next);
    }};
    row.append(span, del); el.appendChild(row);
  }});
}}

function renderShields(enabled) {{
  document.getElementById('topShieldDot').classList.toggle('off', !enabled);
  document.getElementById('topShieldText').textContent = enabled ? 'Shields ON' : 'Shields OFF';
  document.getElementById('shieldToggleBtn').textContent = enabled ? 'Enabled' : 'Disabled';
}}

function renderUpdate(info, status) {{
  const curEl = document.getElementById('updCurVer');
  if (curEl && state && state.version) curEl.textContent = 'v' + state.version;
  document.getElementById('updStatusText').textContent = status || 'Idle';
  const banner = document.getElementById('updateBanner');
  const instBtn = document.getElementById('installUpdBtn');
  const newVer = document.getElementById('updNewVer');
  const arrow = document.getElementById('updArrow');
  const fastBadge = document.getElementById('updFastBadge');
  const notesWrap = document.getElementById('updNotesWrap');
  if (info && info.version) {{
    banner.style.display = 'flex';
    document.getElementById('updateBannerText').textContent = `Swarm v${{info.version}} is available!`;
    instBtn.style.display = 'inline-block';
    if (newVer) {{ newVer.textContent = 'v' + info.version; newVer.style.display = 'inline-block'; }}
    if (arrow) arrow.style.display = 'inline-block';
    if (fastBadge) fastBadge.style.display = info.fast_download_url ? 'inline-block' : 'none';
    if (notesWrap) {{
      if (info.release_notes && info.release_notes.trim()) {{
        notesWrap.textContent = info.release_notes.trim();
        notesWrap.style.display = 'block';
      }} else {{
        notesWrap.style.display = 'none';
      }}
    }}
  }} else {{
    banner.style.display = 'none';
    instBtn.style.display = 'none';
    if (newVer) newVer.style.display = 'none';
    if (arrow) arrow.style.display = 'none';
    if (fastBadge) fastBadge.style.display = 'none';
    if (notesWrap) notesWrap.style.display = 'none';
  }}
}}

async function loadState() {{
  try {{
    state = await api('GET', '/api/state');
    document.getElementById('verLabel').textContent = 'v' + state.version;
    const hAds = document.getElementById('hudAds');
    const hRam = document.getElementById('hudRam');
    if (hAds) hAds.textContent = (state.ads_blocked || 0).toLocaleString();
    if (hRam) hRam.textContent = state.ram_mb ? `${{state.ram_mb}} MB` : 'RTX GPU';
    const s = state.settings;
    searchBase = s.search_engine === 'duckduckgo' ? 'https://duckduckgo.com/?q='
      : s.search_engine === 'brave' ? 'https://search.brave.com/search?q='
      : s.search_engine === 'startpage' ? 'https://www.startpage.com/do/search?q='
      : 'https://www.google.com/search?q=';
    renderShields(s.enable_adblock);
    renderTiles(state.tiles);
    renderBookmarks(state.bookmarks);
    renderHistory(state.history);
    renderDownloads(state.downloads);
    renderWhitelist(s.adblock_whitelist);
    renderUpdate(state.update_info, state.update_status);

    document.getElementById('sTheme').value = s.theme;
    document.getElementById('sSearch').value = s.search_engine;
    document.getElementById('sHome').value = s.home_url;
    document.getElementById('sBmBar').checked = !!s.show_bookmarks_bar;
    const xqcOn = !!s.show_xqc_hub;
    document.getElementById('sXqcHub').checked = xqcOn;
    document.getElementById('xqcHub').style.display = xqcOn ? 'flex' : 'none';
    document.getElementById('xqcQuote').style.display = xqcOn ? '' : 'none';
    document.getElementById('juicerTag').style.display = xqcOn ? '' : 'none';
    document.getElementById('searchSubmitBtn').textContent = xqcOn ? 'Go Agane' : 'Search';
    document.getElementById('sRestore').checked = !!s.restore_session;
    document.getElementById('sGpu').value = s.gpu_backend;
    document.getElementById('sProc').value = s.renderer_process_limit;
    document.getElementById('sHeap').value = s.js_heap_limit_mb;
    document.getElementById('sHwVid').checked = !!s.hardware_video_decode;
    document.getElementById('sExt').checked = !!s.enable_unpacked_extensions;
    document.getElementById('sUltraRam').checked = !!s.ultra_low_ram_mode;
    document.getElementById('s7tv').checked = !!s.enable_seventv;
    document.getElementById('sSb').checked = !!s.enable_sponsorblock;
    document.getElementById('sYtQ').checked = !!s.youtube_auto_max_quality;
    document.getElementById('sTwAd').checked = !!s.enable_twitch_adblock;
    document.getElementById('sClaim').checked = !!s.enable_twitch_autoclaim;
    document.getElementById('sCookie').checked = !!s.enable_cookie_dismisser;
    document.getElementById('sTrack').checked = !!s.strip_tracking_params;
    document.getElementById('sAutoUpd').checked = !!s.auto_check_updates;
    document.getElementById('sRepo').value = s.update_repo;
    document.getElementById('sSfxEn').checked = !!s.ui_sounds_enabled;
    const sVol = (s.ui_sounds_volume ?? 35);
    document.getElementById('sSfxVol').value = sVol;
    document.getElementById('sSfxVolVal').textContent = sVol + '%';
    document.getElementById('sSfxPack').value = s.ui_sounds_pack || 'soft';
    document.getElementById('sSfxOpen').checked = s.ui_sound_tab_open !== false;
    document.getElementById('sSfxClose').checked = s.ui_sound_tab_close !== false;
    document.getElementById('sSfxSwitch').checked = s.ui_sound_tab_switch !== false;
    document.getElementById('sSfxClick').checked = s.ui_sound_click !== false;
    document.getElementById('sSfxType').checked = s.ui_sound_typing !== false;
    const ct = s.custom_theme || {{}};
    window.__swarmCt = Object.assign({{
      accent: '#9146ff', accent2: '#53fc18', bar: '#100d1d', bg: '#07060d', text: '#f3f4f6',
      bg_url: '', bg_opacity: 40, bg_blur: 0, bg_version: 0
    }}, ct);
    document.getElementById('ctAccent').value = window.__swarmCt.accent;
    document.getElementById('ctAccent2').value = window.__swarmCt.accent2;
    document.getElementById('ctBar').value = window.__swarmCt.bar;
    document.getElementById('ctBg').value = window.__swarmCt.bg;
    document.getElementById('ctText').value = window.__swarmCt.text;
    document.getElementById('ctBgUrl').value = window.__swarmCt.bg_url === 'local' ? '' : (window.__swarmCt.bg_url || '');
    document.getElementById('ctOpacity').value = window.__swarmCt.bg_opacity ?? 40;
    document.getElementById('ctOpacityVal').textContent = (window.__swarmCt.bg_opacity ?? 40) + '%';
    document.getElementById('ctBlur').value = window.__swarmCt.bg_blur ?? 0;
    document.getElementById('ctBlurVal').textContent = (window.__swarmCt.bg_blur ?? 0) + 'px';
    applyHomeCustomTheme(s.theme, window.__swarmCt);
  }} catch (err) {{
    console.error(err);
  }}
}}

async function toggleShields() {{
  const next = await api('POST', '/api/adblock/toggle', {{}});
  renderShields(next.enabled);
  toast(next.enabled ? 'Shields ON' : 'Shields OFF');
}}
document.getElementById('topShieldBtn').onclick = toggleShields;
document.getElementById('shieldToggleBtn').onclick = toggleShields;

document.getElementById('wlAddBtn').onclick = async () => {{
  const v = document.getElementById('wlInput').value.trim();
  if (!v) return;
  const next = await api('POST', '/api/adblock/whitelist', {{ domain: v, action: 'add' }});
  document.getElementById('wlInput').value = '';
  renderWhitelist(next); toast('Whitelisted ' + v);
}};

document.getElementById('addTileBtn').onclick = async () => {{
  const title = document.getElementById('tileTitle').value.trim();
  const url = document.getElementById('tileUrl').value.trim();
  if (!title || !url) return;
  const next = await api('POST', '/api/tiles/add', {{ title, url }});
  document.getElementById('tileTitle').value = '';
  document.getElementById('tileUrl').value = '';
  renderTiles(next); toast('Tile added');
}};

document.getElementById('bmAddBtn').onclick = async () => {{
  const title = document.getElementById('bmTitle').value.trim();
  const url = document.getElementById('bmUrl').value.trim();
  if (!url) return;
  const next = await api('POST', '/api/bookmarks/add', {{ title, url }});
  document.getElementById('bmTitle').value = '';
  document.getElementById('bmUrl').value = '';
  renderBookmarks(next); toast('Bookmark saved');
}};

document.querySelectorAll('[data-bm-import]').forEach(btn => {{
  btn.onclick = async () => {{
    const src = btn.getAttribute('data-bm-import') || 'all';
    const res = await api('POST', '/api/bookmarks/import', {{ source: src }});
    if (res && res.ok) {{
      renderBookmarks(res.bookmarks || []);
      toast(res.added > 0 ? `Imported ${{res.added}} new bookmarks` : `No new bookmarks (${{res.found}} already saved)`);
    }} else {{
      toast((res && res.error) || 'Could not import bookmarks');
    }}
  }};
}});

const defBtn = document.getElementById('setDefaultBrowserBtn');
if (defBtn) {{
  defBtn.onclick = async () => {{
    await api('POST', '/api/system/default_browser', {{}});
    toast('Opened Windows Default Apps');
  }};
}}

document.getElementById('clearHistBtn').onclick = async () => {{
  await api('POST', '/api/history/clear', {{}});
  renderHistory([]); toast('History cleared');
}};

document.getElementById('setDefBtn').onclick = () => api('POST', '/api/system/default_browser', {{}});
function updateThemePreviewBox(themeName, ct) {{
  const p = ct || {{ accent: '#9146ff', accent2: '#53fc18', bar: '#100d1d', bg: '#07060d', text: '#f3f4f6', bg_url: '', bg_opacity: 40, bg_blur: 0, bg_version: 0 }};
  const chrome = document.getElementById('ctPrevChrome');
  const body = document.getElementById('ctPrevBody');
  const tabAct = document.getElementById('ctPrevTabActive');
  const tabIdle = document.getElementById('ctPrevTabIdle');
  const dot = document.getElementById('ctPrevDot');
  const addr = document.getElementById('ctPrevAddr');
  const pill = document.getElementById('ctPrevPill');
  const search = document.getElementById('ctPrevSearch');
  const tag = document.getElementById('ctPrevTag');
  if (!chrome || !body) return;

  const accent = p.accent || '#9146ff';
  const accent2 = p.accent2 || '#53fc18';
  const bar = p.bar || '#100d1d';
  const bg = p.bg || '#07060d';
  const text = p.text || '#f3f4f6';
  const rawSrc = p.bg_url === 'local'
    ? `${{API}}/assets/theme_bg?token=${{encodeURIComponent(TOKEN)}}&v=${{p.bg_version || 0}}`
    : (p.bg_url || '');
  const src = rawSrc.replace(/["'()\\]/g, '');
  const op = Math.min(95, Math.max(0, p.bg_opacity ?? 40)) / 100;
  const blur = (p.bg_blur || 0) > 0 ? `blur(${{p.bg_blur}}px)` : 'none';

  chrome.style.background = bar;
  body.style.background = bg;
  if (tabAct) {{
    tabAct.style.color = text;
    tabAct.style.boxShadow = `inset 0 2px 0 ${{accent2}}`;
    tabAct.style.borderColor = accent;
  }}
  if (tabIdle) tabIdle.style.color = text;
  if (dot) {{
    dot.style.background = accent2;
    dot.style.boxShadow = `0 0 8px ${{accent2}}`;
  }}
  if (addr) {{
    addr.style.borderColor = accent;
    addr.style.color = text;
  }}
  if (pill) {{
    pill.style.borderColor = accent2;
    pill.style.color = accent2;
  }}
  if (search) {{
    search.style.color = text;
    search.style.borderColor = accent;
  }}
  document.querySelectorAll('#ctPrevTiles .ct-prev-tile').forEach(t => {{
    t.style.color = text;
  }});
  if (tag) tag.textContent = themeName === 'custom' ? 'Custom' : (themeName || 'Juicer');

  [['ctPrevChromeBg', 'ctPrevChromeScrim'], ['ctPrevBodyBg', 'ctPrevBodyScrim']].forEach(([bgId, scId]) => {{
    const bl = document.getElementById(bgId);
    const sc = document.getElementById(scId);
    if (!bl || !sc) return;
    if (src) {{
      bl.style.backgroundImage = `url("${{src}}")`;
      bl.style.filter = blur;
      bl.style.display = 'block';
      sc.style.background = `rgba(7,6,13,${{op.toFixed(2)}})`;
      sc.style.display = 'block';
    }} else {{
      bl.style.display = 'none';
      sc.style.display = 'none';
    }}
  }});
}}

function applyHomeCustomTheme(themeName, ct) {{
  updateThemePreviewBox(themeName, ct);
  const layer = document.getElementById('ctBgLayer');
  const scrim = document.getElementById('ctBgScrim');
  if (themeName !== 'custom' || !ct) {{
    if (layer) layer.style.display = 'none';
    if (scrim) scrim.style.display = 'none';
    return;
  }}
  document.documentElement.style.setProperty('--accent', ct.accent || '#9146ff');
  document.documentElement.style.setProperty('--accent2', ct.accent2 || '#53fc18');
  document.documentElement.style.setProperty('--bg', ct.bg || '#07060d');
  document.documentElement.style.setProperty('--text', ct.text || '#f3f4f6');
  const rawSrc = ct.bg_url === 'local'
    ? `${{API}}/assets/theme_bg?token=${{encodeURIComponent(TOKEN)}}&v=${{ct.bg_version || 0}}`
    : (ct.bg_url || '');
  const src = rawSrc.replace(/["'()\\]/g, '');
  if (layer && scrim && src) {{
    layer.style.backgroundImage = `url("${{src}}")`;
    layer.style.filter = (ct.bg_blur || 0) > 0 ? `blur(${{ct.bg_blur}}px)` : 'none';
    layer.style.display = 'block';
    const op = Math.min(95, Math.max(0, ct.bg_opacity ?? 40)) / 100;
    scrim.style.background = `rgba(7,6,13,${{op.toFixed(2)}})`;
    scrim.style.display = 'block';
  }} else if (layer && scrim) {{
    layer.style.display = 'none';
    scrim.style.display = 'none';
  }}
}}

function readThemeStudio() {{
  const typedUrl = document.getElementById('ctBgUrl').value.trim();
  const prevUrl = (window.__swarmCt && window.__swarmCt.bg_url) || '';
  return {{
    accent: document.getElementById('ctAccent').value,
    accent2: document.getElementById('ctAccent2').value,
    bar: document.getElementById('ctBar').value,
    bg: document.getElementById('ctBg').value,
    text: document.getElementById('ctText').value,
    bg_url: typedUrl ? typedUrl : (prevUrl === 'local' ? 'local' : ''),
    bg_opacity: Number(document.getElementById('ctOpacity').value),
    bg_blur: Number(document.getElementById('ctBlur').value),
    bg_version: (window.__swarmCt && window.__swarmCt.bg_version) || 0,
  }};
}}

['ctAccent','ctAccent2','ctBar','ctBg','ctText','ctOpacity','ctBlur','ctBgUrl'].forEach(id => {{
  const el = document.getElementById(id);
  if (el) el.addEventListener('input', () => {{
    document.getElementById('ctOpacityVal').textContent = document.getElementById('ctOpacity').value + '%';
    document.getElementById('ctBlurVal').textContent = document.getElementById('ctBlur').value + 'px';
    document.getElementById('sTheme').value = 'custom';
    applyHomeCustomTheme('custom', readThemeStudio());
  }});
}});

document.getElementById('ctUploadBtn').onclick = () => document.getElementById('ctFileInput').click();
document.getElementById('ctFileInput').onchange = async (e) => {{
  const file = e.target.files && e.target.files[0];
  if (!file) return;
  if (file.size > 12 * 1024 * 1024) {{
    toast('File must be 12 MB or smaller');
    return;
  }}
  const reader = new FileReader();
  reader.onload = async () => {{
    toast('Uploading theme background...');
    const res = await api('POST', '/api/theme/upload', {{ filename: file.name, data_url: String(reader.result || '') }});
    if (res && res.ok) {{
      window.__swarmCt = readThemeStudio();
      window.__swarmCt.bg_url = 'local';
      window.__swarmCt.bg_version = res.bg_version || 1;
      document.getElementById('ctBgUrl').value = '';
      document.getElementById('sTheme').value = 'custom';
      applyHomeCustomTheme('custom', window.__swarmCt);
      toast('Custom background applied!');
    }} else {{
      toast('Upload failed');
    }}
  }};
  reader.readAsDataURL(file);
}};

document.getElementById('ctClearBgBtn').onclick = async () => {{
  await api('POST', '/api/theme/clear_bg', {{}});
  document.getElementById('ctBgUrl').value = '';
  if (window.__swarmCt) window.__swarmCt.bg_url = '';
  applyHomeCustomTheme(document.getElementById('sTheme').value, readThemeStudio());
  toast('Background cleared');
}};

document.getElementById('ctSaveBtn').onclick = async () => {{
  const ct = readThemeStudio();
  window.__swarmCt = ct;
  document.getElementById('sTheme').value = 'custom';
  await api('POST', '/api/settings', {{ theme: 'custom', custom_theme: ct }});
  applyHomeCustomTheme('custom', ct);
  toast('Custom Theme saved across Swarm!');
}};

document.getElementById('ctResetBtn').onclick = async () => {{
  await api('POST', '/api/theme/clear_bg', {{}});
  const defCt = {{ accent: '#9146ff', accent2: '#53fc18', bar: '#100d1d', bg: '#07060d', text: '#f3f4f6', bg_url: '', bg_opacity: 40, bg_blur: 0, bg_version: 0 }};
  await api('POST', '/api/settings', {{ theme: 'juicer', custom_theme: defCt }});
  toast('Reset to Juicer theme');
  setTimeout(() => location.reload(), 250);
}};


document.getElementById('sSfxVol').addEventListener('input', (e) => {{
  document.getElementById('sSfxVolVal').textContent = e.target.value + '%';
}});
function previewTone(isTyping) {{
  try {{
    const Ctx = window.AudioContext || window.webkitAudioContext;
    if (!Ctx) return;
    const ctx = window.__swarmPreviewCtx || (window.__swarmPreviewCtx = new Ctx());
    if (ctx.state === 'suspended') ctx.resume();
    const vol = Math.max(0.01, (Number(document.getElementById('sSfxVol').value) || 35) / 100) * 0.25;
    const pack = document.getElementById('sSfxPack').value || 'soft';
    const now = ctx.currentTime;
    if (isTyping) {{
      // Play a quick 3-keystroke rhythm preview
      [0, 0.085, 0.175].forEach((offset, idx) => {{
        const t = now + offset;
        const isBig = idx === 2;
        const osc = ctx.createOscillator();
        const g = ctx.createGain();
        osc.type = pack === 'cyber' ? 'sawtooth' : pack === 'juicer' && isBig ? 'triangle' : 'sine';
        const f0 = pack === 'glass' ? 1040 : pack === 'cyber' ? 520 : pack === 'juicer' ? (isBig ? 155 : 235) : 280;
        const f1 = pack === 'glass' ? 840 : pack === 'cyber' ? 380 : pack === 'juicer' ? (isBig ? 58 : 88) : 110;
        osc.frequency.setValueAtTime(f0 * (0.95 + idx * 0.04), t);
        osc.frequency.exponentialRampToValueAtTime(f1, t + (isBig ? 0.065 : 0.032));
        g.gain.setValueAtTime(vol * (pack === 'juicer' && isBig ? 1.15 : 0.65), t);
        g.gain.exponentialRampToValueAtTime(0.0001, t + (isBig ? 0.072 : 0.036));
        osc.connect(g); g.connect(ctx.destination);
        osc.start(t); osc.stop(t + 0.076);
      }});
      return;
    }}
    if (pack === 'juicer') {{
      const sub = ctx.createOscillator();
      const sg = ctx.createGain();
      sub.type = 'sine';
      sub.frequency.setValueAtTime(135, now);
      sub.frequency.exponentialRampToValueAtTime(38, now + 0.16);
      sg.gain.setValueAtTime(vol * 1.45, now);
      sg.gain.exponentialRampToValueAtTime(0.0001, now + 0.19);
      sub.connect(sg); sg.connect(ctx.destination);
      sub.start(now); sub.stop(now + 0.20);
      const pop = ctx.createOscillator();
      const pg = ctx.createGain();
      pop.type = 'triangle';
      pop.frequency.setValueAtTime(520, now);
      pop.frequency.exponentialRampToValueAtTime(860, now + 0.055);
      pg.gain.setValueAtTime(vol * 0.55, now);
      pg.gain.exponentialRampToValueAtTime(0.0001, now + 0.065);
      pop.connect(pg); pg.connect(ctx.destination);
      pop.start(now); pop.stop(now + 0.07);
      return;
    }}
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = pack === 'mechanical' ? 'square' : pack === 'cyber' ? 'sawtooth' : pack === 'glass' ? 'sine' : 'triangle';
    const f0 = pack === 'glass' ? 980 : pack === 'cyber' ? 520 : pack === 'mechanical' ? 320 : 440;
    const f1 = pack === 'glass' ? 1320 : pack === 'cyber' ? 880 : pack === 'mechanical' ? 190 : 620;
    osc.frequency.setValueAtTime(f0, now);
    osc.frequency.exponentialRampToValueAtTime(f1, now + 0.065);
    gain.gain.setValueAtTime(vol, now);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.085);
    osc.connect(gain); gain.connect(ctx.destination);
    osc.start(now); osc.stop(now + 0.09);
  }} catch (_) {{}}
}}
document.getElementById('testSfxBtn').onclick = () => previewTone(false);
document.getElementById('testTypeSfxBtn').onclick = () => previewTone(true);

document.getElementById('saveSettingsBtn').onclick = async () => {{
  await api('POST', '/api/settings', {{
    theme: document.getElementById('sTheme').value,
    search_engine: document.getElementById('sSearch').value,
    home_url: document.getElementById('sHome').value.trim(),
    show_bookmarks_bar: document.getElementById('sBmBar').checked,
    show_xqc_hub: document.getElementById('sXqcHub').checked,
    restore_session: document.getElementById('sRestore').checked,
    gpu_backend: document.getElementById('sGpu').value,
    renderer_process_limit: Number(document.getElementById('sProc').value),
    js_heap_limit_mb: Number(document.getElementById('sHeap').value),
    hardware_video_decode: document.getElementById('sHwVid').checked,
    enable_unpacked_extensions: document.getElementById('sExt').checked,
    ultra_low_ram_mode: document.getElementById('sUltraRam').checked,
    enable_seventv: document.getElementById('s7tv').checked,
    enable_sponsorblock: document.getElementById('sSb').checked,
    youtube_auto_max_quality: document.getElementById('sYtQ').checked,
    enable_twitch_adblock: document.getElementById('sTwAd').checked,
    enable_twitch_autoclaim: document.getElementById('sClaim').checked,
    enable_cookie_dismisser: document.getElementById('sCookie').checked,
    strip_tracking_params: document.getElementById('sTrack').checked,
    auto_check_updates: document.getElementById('sAutoUpd').checked,
    update_repo: document.getElementById('sRepo').value.trim(),
    ui_sounds_enabled: document.getElementById('sSfxEn').checked,
    ui_sounds_volume: Number(document.getElementById('sSfxVol').value),
    ui_sounds_pack: document.getElementById('sSfxPack').value,
    ui_sound_tab_open: document.getElementById('sSfxOpen').checked,
    ui_sound_tab_close: document.getElementById('sSfxClose').checked,
    ui_sound_tab_switch: document.getElementById('sSfxSwitch').checked,
    ui_sound_click: document.getElementById('sSfxClick').checked,
    ui_sound_typing: document.getElementById('sSfxType').checked,
  }});
  toast('Settings saved');
  setTimeout(() => location.reload(), 300);
}};

document.getElementById('saveUpdRepoBtn').onclick = async () => {{
  await api('POST', '/api/settings', {{
    auto_check_updates: document.getElementById('sAutoUpd').checked,
    update_repo: document.getElementById('sRepo').value.trim(),
  }});
  toast('Updater settings saved');
}};

document.getElementById('checkUpdBtn').onclick = async () => {{
  document.getElementById('updStatusText').textContent = 'Checking GitHub Releases...';
  const r = await api('POST', '/api/update/check', {{}});
  renderUpdate(r.update_info, r.status);
  toast(r.status || 'Checked');
}};

let updPollTimer = null;
function fmtMb(b) {{ return (Math.max(0, b || 0) / (1024 * 1024)).toFixed(1) + ' MB'; }}
function startUpdatePoll() {{
  const wrap = document.getElementById('updProgWrap');
  if (wrap) wrap.style.display = 'block';
  if (updPollTimer) clearInterval(updPollTimer);
  updPollTimer = setInterval(async () => {{
    try {{
      const p = await api('GET', '/api/update/progress');
      const bar = document.getElementById('updProgBar');
      const pctEl = document.getElementById('updProgPct');
      const stEl = document.getElementById('updProgStage');
      const byEl = document.getElementById('updProgBytes');
      const spEl = document.getElementById('updProgSpeed');
      const pct = Math.max(0, Math.min(100, p.percent || 0));
      if (bar) bar.style.width = pct + '%';
      if (pctEl) pctEl.textContent = pct + '%';
      if (stEl) stEl.textContent = p.message || p.stage || 'Updating...';
      document.getElementById('updStatusText').textContent = p.message || p.stage || 'Updating...';
      if (byEl) {{
        byEl.textContent = p.total_bytes > 0
          ? `${{fmtMb(p.downloaded_bytes)}} / ${{fmtMb(p.total_bytes)}}`
          : fmtMb(p.downloaded_bytes);
      }}
      if (spEl) {{
        spEl.textContent = p.speed_bps > 0 ? `${{(p.speed_bps / (1024 * 1024)).toFixed(1)}} MB/s` : '';
      }}
      if (p.stage === 'restarting') {{
        clearInterval(updPollTimer);
        updPollTimer = null;
        toast(p.message || 'Restarting Swarm...');
      }} else if (p.stage === 'error') {{
        clearInterval(updPollTimer);
        updPollTimer = null;
        toast(p.message || 'Update failed');
      }}
    }} catch (_) {{}}
  }}, 150);
}}

async function runInstall() {{
  const updNav = document.querySelector('#nav button[data-tab="updates"]');
  if (updNav) updNav.click();
  const wrap = document.getElementById('updProgWrap');
  if (wrap) wrap.style.display = 'block';
  document.getElementById('updProgStage').textContent = 'Starting update...';
  const r = await api('POST', '/api/update/install', {{}});
  if (r.ok) {{
    startUpdatePoll();
  }} else {{
    toast(r.error || 'Update failed');
  }}
}}
document.getElementById('installUpdBtn').onclick = runInstall;
document.getElementById('bannerInstallBtn').onclick = runInstall;

const openDlBtn = document.getElementById('openDlFolderBtn');
if (openDlBtn) {{
  openDlBtn.onclick = () => api('POST', '/api/downloads/open_folder', {{}}).then(() => toast('Opened Downloads folder'));
}}

(function() {{
  const h = (location.hash || '').replace('#', '').toLowerCase();
  if (h) {{
    const btn = document.querySelector('#nav button[data-tab="' + h + '"]');
    if (btn) btn.click();
  }}
}})();

const XQC_QUOTES = [
  'I ENJOYED MY STAY · xqcL',
  'GO AGANE · RTX GPU MODE',
  'CHAT IS THIS REAL?',
  'DÜD ACTUALLY FAST',
  'NO ADS, PURE JUICE',
  'SKIPPING ADS LIKE A WARLORD',
  'SIX CONSOLES · ZERO LAG'
];
let xqcQIdx = Math.floor(Math.random() * XQC_QUOTES.length);
const xqcQEl = document.getElementById('xqcQuote');
if (xqcQEl) {{
  xqcQEl.textContent = XQC_QUOTES[xqcQIdx];
  xqcQEl.onclick = () => {{
    xqcQIdx = (xqcQIdx + 1) % XQC_QUOTES.length;
    xqcQEl.textContent = XQC_QUOTES[xqcQIdx];
  }};
}}

let lastDlSig = '';
async function refreshDownloadsLive() {{
  try {{
    const dls = await api('GET', '/api/downloads');
    const sig = JSON.stringify(dls);
    if (sig !== lastDlSig) {{
      lastDlSig = sig;
      renderDownloads(Array.isArray(dls) ? dls : []);
    }}
  }} catch (_) {{}}
}}

loadState();
setInterval(() => {{
  if (document.hidden) return;
  const dlPanel = document.getElementById('tab-downloads');
  if (dlPanel && dlPanel.classList.contains('active')) {{
    refreshDownloadsLive();
  }}
}}, 750);
</script>
</body>
</html>
"##
    );

    html
}

pub fn home_http_url(port: u16, token: &str) -> String {
    format!("http://127.0.0.1:{port}/home?token={token}")
}

/// Writes Swarm's interactive Control Center to disk and returns its HTTP localhost URL.
pub fn write_home_page(_settings: &BrowserSettings, port: u16, token: &str) -> String {
    // /home is served straight from memory by local_api.rs — skip redundant 50 KB startup disk write.
    home_http_url(port, token)
}
