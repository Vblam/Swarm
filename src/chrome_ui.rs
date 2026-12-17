/// Renders Swarm's dedicated top Browser Chrome (Tab Strip + Nav/Address Bar + optional Bookmarks Bar).
/// Served directly from `http://127.0.0.1:<port>/chrome?token=<token>` so it is
/// 100% isolated from websites and immune to site CSP rules.
pub fn render_chrome_html(port: u16, token: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Swarm Chrome</title>
<style>
  :root {{
    --bg: #07060d;
    --bar: #100d1d;
    --tab: rgba(145,70,255,0.07);
    --border: rgba(145,70,255,0.22);
    --text: #f5f3ff;
    --muted: #a8a2c2;
    --accent: #9146ff;
    --kick: #53fc18;
    --ok: #53fc18;
    --bad: #ef4444;
  }}
  body.theme-juicer .tab.active {{
    background: linear-gradient(180deg, rgba(145,70,255,0.22), var(--bar) 85%);
    border-color: rgba(145,70,255,0.45);
    box-shadow: inset 0 2px 0 var(--kick);
  }}
  body.theme-juicer .tab.active .tab-dot {{
    background: var(--kick);
    box-shadow: 0 0 9px var(--kick);
  }}
  body.theme-juicer .load-bar {{
    background: linear-gradient(90deg, transparent, #9146ff, #c084fc, #53fc18, transparent);
  }}
  body.theme-juicer .btn.shield-on {{
    border-color: rgba(83,252,24,0.55);
    color: #b7ff9a;
    background: rgba(83,252,24,0.09);
  }}
  body.theme-juicer .dl-bar-fill {{
    background: linear-gradient(90deg, #9146ff, #53fc18);
  }}
  body.theme-juicer .addr-input:focus {{
    border-color: #9146ff;
    box-shadow: 0 0 0 2px rgba(145,70,255,0.25);
  }}
  .home-avatar {{
    width: 18px; height: 18px; border-radius: 50%; object-fit: cover;
    border: 1px solid rgba(145,70,255,0.65);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  html, body {{
    width: 100%; height: 100%; overflow: hidden;
    background: var(--bg); color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 12.5px;
  }}
  .tabs-row {{
    height: 38px; display: flex; align-items: flex-end; gap: 4px;
    padding: 4px 8px 0; background: var(--bg);
    overflow-x: auto; overflow-y: hidden; scrollbar-width: none;
  }}
  .tabs-row::-webkit-scrollbar {{ display: none; }}
  .tab {{
    height: 32px; min-width: 120px; max-width: 230px; flex: 0 1 190px;
    display: flex; align-items: center; gap: 7px; padding: 0 6px 0 10px;
    border-radius: 10px 10px 0 0; background: var(--tab);
    border: 1px solid transparent; border-bottom: none;
    color: var(--muted); cursor: pointer; transition: background .12s;
  }}
  .tab:hover {{ background: rgba(255,255,255,0.08); color: var(--text); }}
  .tab.active {{
    background: var(--bar); color: var(--text);
    border-color: var(--border);
  }}
  .tab-fav {{
    width: 14px; height: 14px; border-radius: 3px; flex-shrink: 0;
    object-fit: contain;
  }}
  .tab-dot {{
    width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0;
    background: rgba(255,255,255,0.22);
  }}
  .tab.active .tab-dot {{ background: var(--accent); box-shadow: 0 0 8px var(--accent); }}
  .tab-title {{
    flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-weight: 500; font-size: 12px;
  }}
  .tab-mini {{
    width: 18px; height: 18px; border-radius: 5px; border: none;
    background: transparent; color: var(--muted); cursor: pointer;
    display: flex; align-items: center; justify-content: center; font-size: 11px;
    flex-shrink: 0;
  }}
  .tab-mini:hover {{ background: rgba(255,255,255,0.14); color: var(--text); }}
  .tab-mini.muted {{ color: #f87171; }}
  .tab-mini.close:hover {{ background: rgba(239,68,68,0.24); color: #fca5a5; }}
  .new-tab-btn {{
    width: 28px; height: 28px; margin-bottom: 3px; border-radius: 8px;
    border: 1px solid var(--border); background: var(--tab); color: var(--text);
    cursor: pointer; font-size: 16px; line-height: 1; flex-shrink: 0;
    display: flex; align-items: center; justify-content: center;
  }}
  .new-tab-btn:hover {{ background: rgba(255,255,255,0.12); }}

  .nav-row {{
    position: relative;
    height: 44px; display: flex; align-items: center; gap: 6px;
    padding: 0 10px; background: var(--bar);
    border-top: 1px solid var(--border); border-bottom: 1px solid var(--border);
  }}
  .load-bar {{
    position: absolute; left: 0; bottom: -1px; height: 2px; width: 100%;
    background: linear-gradient(90deg, transparent, var(--accent), #a5b4fc, transparent);
    background-size: 200% 100%;
    opacity: 0; pointer-events: none; transition: opacity .15s;
  }}
  .load-bar.active {{
    opacity: 1;
    animation: swarmLoad 1.1s linear infinite;
  }}
  @keyframes swarmLoad {{
    0% {{ background-position: 200% 0; }}
    100% {{ background-position: -200% 0; }}
  }}
  .btn {{
    height: 29px; min-width: 29px; padding: 0 8px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.05);
    color: var(--text); cursor: pointer; font-size: 13px;
    display: inline-flex; align-items: center; justify-content: center; gap: 5px;
    flex-shrink: 0;
  }}
  .btn:hover {{ background: rgba(255,255,255,0.12); }}
  .btn.dim {{ opacity: 0.38; }}
  .btn.shield-on {{ border-color: rgba(34,197,94,0.55); color: #bbf7d0; }}
  .btn.shield-off {{ border-color: rgba(239,68,68,0.55); color: #fecaca; }}
  .btn.dl-btn {{ position: relative; overflow: hidden; }}
  .btn.dl-active {{ border-color: var(--accent); color: #e0e7ff; background: rgba(99,102,241,0.16); padding: 0 10px; }}
  .btn.dl-done {{ border-color: rgba(34,197,94,0.7); color: #bbf7d0; background: rgba(34,197,94,0.16); }}
  .dl-bar-track {{
    position: absolute; left: 0; right: 0; bottom: 0; height: 3px;
    background: rgba(255,255,255,0.12); display: none; pointer-events: none;
  }}
  .btn.dl-active .dl-bar-track {{ display: block; }}
  .dl-bar-fill {{
    height: 100%; width: 0%; background: linear-gradient(90deg, var(--accent), #a5b4fc);
    transition: width .25s ease;
  }}
  .dl-bar-fill.indet {{
    width: 45%;
    animation: dlSlide 1s ease-in-out infinite alternate;
  }}
  @keyframes dlSlide {{
    0% {{ transform: translateX(0%); }}
    100% {{ transform: translateX(130%); }}
  }}
  .btn.upd {{ background: var(--accent); border-color: #818cf8; color: #fff; display: none; }}
  .addr-form {{ flex: 1; display: flex; }}
  .addr-input {{
    width: 100%; height: 30px; padding: 0 13px; border-radius: 999px;
    border: 1px solid rgba(255,255,255,0.12); background: rgba(0,0,0,0.28);
    color: #f9fafb; font-size: 12.5px; outline: none; user-select: text;
  }}
  .addr-input:focus {{ border-color: var(--accent); background: rgba(0,0,0,0.45); }}

  .bm-row {{
    height: 30px; display: none; align-items: center; gap: 6px;
    padding: 0 10px; background: var(--bg);
    border-bottom: 1px solid var(--border);
    overflow-x: auto; scrollbar-width: none;
  }}
  .bm-row.show {{ display: flex; }}
  .bm-row::-webkit-scrollbar {{ display: none; }}
  .bm-chip {{
    display: inline-flex; align-items: center; gap: 6px;
    padding: 3px 9px; border-radius: 7px; font-size: 11.5px;
    color: var(--muted); background: rgba(255,255,255,0.03);
    border: 1px solid transparent; cursor: pointer; white-space: nowrap; flex-shrink: 0;
  }}
  .bm-chip:hover {{ color: var(--text); background: rgba(255,255,255,0.08); border-color: var(--border); }}
  .bm-chip img {{ width: 12px; height: 12px; border-radius: 2px; }}
  .btn.active-accent {{
    color: #fff; background: rgba(99,102,241,0.22); border-color: rgba(99,102,241,0.55);
  }}
  .overlay-wrap {{
    position: fixed; left: 0; right: 0; z-index: 999; pointer-events: none;
  }}
  .suggest-box {{
    pointer-events: auto; display: none; margin: 4px 170px 0 154px;
    background: #121723; border: 1px solid #2b354b; border-radius: 10px;
    box-shadow: 0 14px 36px rgba(0,0,0,0.65); padding: 4px; overflow: hidden;
  }}
  .suggest-box.show {{ display: block; }}
  .sug-row {{
    display: flex; align-items: center; gap: 9px; padding: 6px 10px;
    border-radius: 7px; cursor: pointer; font-size: 12.5px; color: var(--text);
  }}
  .sug-row:hover, .sug-row.sel {{ background: #222b40; }}
  .sug-row img {{ width: 14px; height: 14px; border-radius: 3px; flex-shrink: 0; }}
  .sug-title {{ font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 45%; }}
  .sug-url {{ color: var(--muted); font-size: 11.5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; }}
  .sug-badge {{ font-size: 10px; color: #a5b4fc; background: rgba(99,102,241,0.16); padding: 1px 6px; border-radius: 999px; flex-shrink: 0; }}
  .vol-pop {{
    pointer-events: auto; display: none; position: fixed; right: 138px;
    width: 245px; background: #121723; border: 1px solid #2b354b; border-radius: 11px;
    box-shadow: 0 14px 36px rgba(0,0,0,0.65); padding: 10px 12px; color: var(--text);
  }}
  .vol-pop.show {{ display: block; }}
  .vol-head {{ display: flex; justify-content: space-between; align-items: center; font-size: 12px; margin-bottom: 8px; }}
  .vol-slider {{ width: 100%; accent-color: var(--accent); cursor: pointer; }}
  .vol-presets {{ display: flex; gap: 5px; margin-top: 8px; }}
  .vol-chip {{
    flex: 1; padding: 4px 0; border-radius: 7px; border: 1px solid var(--border);
    background: var(--surface); color: var(--muted); font-size: 11px; cursor: pointer;
  }}
  .vol-chip:hover {{ color: var(--text); border-color: var(--accent); }}
  .dl-pop {{
    pointer-events: auto; display: none; position: fixed; right: 12px;
    width: 316px; background: #100d1d; border: 1px solid rgba(145,70,255,0.45); border-radius: 12px;
    box-shadow: 0 16px 40px rgba(0,0,0,0.72), 0 0 20px rgba(145,70,255,0.18);
    padding: 10px 12px; color: var(--text);
  }}
  .dl-pop.show {{ display: block; }}
  .dl-pop-head {{
    display: flex; align-items: center; justify-content: space-between;
    font-size: 12px; font-weight: 700; margin-bottom: 8px; padding-bottom: 6px;
    border-bottom: 1px solid rgba(255,255,255,0.08);
  }}
  .dl-pop-list {{ display: flex; flex-direction: column; gap: 8px; max-height: 210px; overflow-y: auto; }}
  .dl-item {{
    background: rgba(255,255,255,0.04); border: 1px solid rgba(255,255,255,0.08);
    border-radius: 9px; padding: 7px 9px;
  }}
  .dl-item-top {{ display: flex; align-items: center; justify-content: space-between; gap: 8px; }}
  .dl-item-name {{
    font-size: 12px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1;
  }}
  .dl-item-meta {{ font-size: 11px; color: var(--muted); margin-top: 2px; }}
  .dl-item-meta.done {{ color: #86efac; }}
  .dl-item-bar {{
    height: 6px; border-radius: 999px; background: rgba(255,255,255,0.1);
    margin-top: 6px; overflow: hidden;
  }}
  .dl-item-fill {{
    height: 100%; border-radius: 999px;
    background: linear-gradient(90deg, #9146ff, #53fc18);
    transition: width .25s ease;
  }}
  .dl-item-fill.indet {{
    width: 45%;
    animation: dlSlide 1s ease-in-out infinite alternate;
  }}
  .dl-mini-btn {{
    border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.06);
    color: var(--text); border-radius: 6px; padding: 2px 7px; font-size: 11px; cursor: pointer; flex-shrink: 0;
  }}
  .dl-mini-btn:hover {{ border-color: var(--accent); background: rgba(145,70,255,0.2); }}
  .dl-pop-foot {{
    margin-top: 8px; padding-top: 6px; border-top: 1px solid rgba(255,255,255,0.08);
    display: flex; justify-content: space-between; align-items: center;
  }}
</style>
</head>
<body>
  <div class="tabs-row" id="tabsRow">
    <button class="new-tab-btn" id="newTabBtn" title="New Tab (Ctrl+T)">+</button>
  </div>
  <div class="nav-row">
    <button class="btn" id="backBtn" title="Back (Alt+Left)">←</button>
    <button class="btn" id="fwdBtn" title="Forward (Alt+Right)">→</button>
    <button class="btn" id="reloadBtn" title="Reload (Ctrl+R)">↻</button>
    <button class="btn" id="homeBtn" title="Swarm Juicer Home (xqcL)"><img class="home-avatar" src="http://127.0.0.1:{port}/assets/logo.png?token={token}" alt="xQc"></button>
    <form class="addr-form" id="addrForm">
      <input class="addr-input" id="addrInput" type="text" placeholder="Search the web, chat... or enter a URL" autocomplete="off" spellcheck="false">
    </form>
    <button class="btn" id="pipBtn" title="Picture-in-Picture (Alt+P)">⧉</button>
    <button class="btn" id="volBtn" title="Volume Booster (0-300%)">🔊</button>
    <button class="btn" id="darkBtn" title="Force Dark Mode for this site (Ctrl+Shift+D)">🌙</button>
    <button class="btn" id="bmBtn" title="Bookmark current tab (Ctrl+D)">★</button>
    <button class="btn dl-btn" id="dlBtn" title="Downloads"><span id="dlLabel">↓</span><span class="dl-bar-track"><span class="dl-bar-fill" id="dlBarFill"></span></span></button>
    <button class="btn shield-on" id="shieldBtn" title="Toggle Swarm Shields">🛡 ON</button>
    <button class="btn upd" id="updBtn" title="Update available">Update</button>
    <button class="btn" id="setBtn" title="Swarm Settings">⚙</button>
    <div class="load-bar" id="loadBar"></div>
  </div>
  <div class="bm-row" id="bmRow"></div>
  <div class="overlay-wrap" id="overlayWrap">
    <div class="suggest-box" id="suggestBox"></div>
    <div class="vol-pop" id="volPop">
      <div class="vol-head"><strong>Tab Volume Booster</strong><span id="volVal">100%</span></div>
      <input class="vol-slider" id="volSlider" type="range" min="0" max="300" step="5" value="100" />
      <div class="vol-presets">
        <button class="vol-chip" data-v="100">100%</button>
        <button class="vol-chip" data-v="150">150%</button>
        <button class="vol-chip" data-v="200">200%</button>
        <button class="vol-chip" data-v="300">300%</button>
      </div>
    </div>
    <div class="dl-pop" id="dlPop">
      <div class="dl-pop-head">
        <span>Downloads</span>
        <button class="dl-mini-btn" id="dlPopClose" title="Close">×</button>
      </div>
      <div class="dl-pop-list" id="dlPopList"></div>
      <div class="dl-pop-foot">
        <button class="dl-mini-btn" id="dlPopFolder">Open folder</button>
        <button class="dl-mini-btn" id="dlPopAll">All downloads →</button>
      </div>
    </div>
  </div>

<script>
const API = "http://127.0.0.1:{port}";
const TOKEN = "{token}";

let activeTabId = 0;
let lastActiveUrl = "";
let lastTabsSig = "";
let lastBmSig = "";
let lastDlDoneCount = -1;
let lastDlTopId = -1;
let dlDoneTimer = null;
let dlPopAutoHide = null;
let dlPopHovered = false;
let dlPopManual = false;
let latestRecentDls = [];

const THEME_ACCENTS = {{
  juicer: '#9146ff',
  indigo: '#6366f1',
  crimson: '#f43f5e',
  emerald: '#10b981',
  amber: '#f59e0b',
  oled: '#818cf8'
}};

async function api(method, path, body) {{
  const opts = {{ method, cache: 'no-store', headers: {{ 'Content-Type': 'application/json' }} }};
  if (body) opts.body = JSON.stringify(body);
  const res = await fetch(`${{API}}${{path}}?token=${{encodeURIComponent(TOKEN)}}&_t=${{Date.now()}}`, opts);
  return res.json();
}}

function displayUrl(u) {{
  if (!u || u.startsWith(`http://127.0.0.1:{port}/home`)) return "swarm://newtab";
  return u;
}}

function faviconFor(u) {{
  try {{
    const parsed = new URL(u);
    if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return null;
    if (parsed.hostname === '127.0.0.1') return null;
    return `https://www.google.com/s2/favicons?sz=32&domain=${{encodeURIComponent(parsed.hostname)}}`;
  }} catch (_) {{
    return null;
  }}
}}

function renderBookmarksBar(show, bookmarks) {{
  const row = document.getElementById('bmRow');
  row.classList.toggle('show', !!show);
  if (!show) return;
  const sig = JSON.stringify(bookmarks || []);
  if (sig === lastBmSig) return;
  lastBmSig = sig;
  row.innerHTML = '';
  (bookmarks || []).forEach(b => {{
    const chip = document.createElement('div');
    chip.className = 'bm-chip';
    chip.title = b.url;
    const fav = faviconFor(b.url);
    if (fav) {{
      const img = document.createElement('img');
      img.src = fav;
      img.onerror = () => img.remove();
      chip.appendChild(img);
    }}
    const label = document.createElement('span');
    label.textContent = b.title;
    chip.appendChild(label);
    chip.onclick = () => api('POST', '/api/tabs/navigate', {{ input: b.url }});
    chip.onauxclick = (e) => {{
      if (e.button === 1) {{
        e.preventDefault();
        api('POST', '/api/tabs/new', {{ url: b.url, activate: false }});
      }}
    }};
    row.appendChild(chip);
  }});
}}

function renderTabs(data) {{
  activeTabId = data.active_id || 0;
  const tabs = data.tabs || [];

  const th = data.theme || 'juicer';
  document.body.classList.toggle('theme-juicer', th === 'juicer');
  if (THEME_ACCENTS[th]) {{
    document.documentElement.style.setProperty('--accent', THEME_ACCENTS[th]);
  }}
  if (th === 'juicer') {{
    document.documentElement.style.setProperty('--bg', '#07060d');
    document.documentElement.style.setProperty('--bar', '#100d1d');
  }} else if (th === 'oled') {{
    document.documentElement.style.setProperty('--bg', '#000000');
    document.documentElement.style.setProperty('--bar', '#09090b');
  }} else {{
    document.documentElement.style.setProperty('--bg', '#0b0e14');
    document.documentElement.style.setProperty('--bar', '#111622');
  }}

  const sig = JSON.stringify([activeTabId, tabs.map(t => [t.id, t.title, t.url, t.muted, !!t.has_audio])]);
  if (sig !== lastTabsSig) {{
    lastTabsSig = sig;
    const row = document.getElementById('tabsRow');
    const newBtn = document.getElementById('newTabBtn');
    row.querySelectorAll('.tab').forEach(el => el.remove());

    tabs.forEach(t => {{
      const el = document.createElement('div');
      el.className = 'tab' + (t.id === activeTabId ? ' active' : '');
      el.onclick = () => api('POST', '/api/tabs/switch', {{ id: t.id }}).then(refresh);
      el.onauxclick = (e) => {{
        if (e.button === 1) {{
          e.preventDefault();
          api('POST', '/api/tabs/close', {{ id: t.id }}).then(refresh);
        }}
      }};

      const fav = faviconFor(t.url);
      if (fav) {{
        const img = document.createElement('img');
        img.className = 'tab-fav';
        img.src = fav;
        img.onerror = () => {{
          const dot = document.createElement('span');
          dot.className = 'tab-dot';
          img.replaceWith(dot);
        }};
        el.appendChild(img);
      }} else {{
        const dot = document.createElement('span');
        dot.className = 'tab-dot';
        el.appendChild(dot);
      }}

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = t.title || 'New Tab';

      el.append(title);

      if (t.has_audio || t.muted) {{
        const mute = document.createElement('button');
        mute.className = 'tab-mini' + (t.muted ? ' muted' : '');
        mute.textContent = t.muted ? '🔇' : '🔊';
        mute.title = t.muted ? 'Unmute tab' : 'Mute tab';
        mute.onclick = (e) => {{
          e.stopPropagation();
          api('POST', '/api/tabs/mute', {{ id: t.id }}).then(refresh);
        }};
        el.append(mute);
      }}

      const close = document.createElement('button');
      close.className = 'tab-mini close';
      close.textContent = '×';
      close.title = 'Close tab (Ctrl+W)';
      close.onclick = (e) => {{
        e.stopPropagation();
        api('POST', '/api/tabs/close', {{ id: t.id }}).then(refresh);
      }};

      el.append(close);
      row.insertBefore(el, newBtn);
    }});
  }}

  const active = tabs.find(t => t.id === activeTabId);
  const input = document.getElementById('addrInput');
  if (active) {{
    const shown = displayUrl(active.url);
    if (document.activeElement !== input && shown !== lastActiveUrl) {{
      lastActiveUrl = shown;
      input.value = shown === 'swarm://newtab' ? '' : shown;
    }}
    document.getElementById('loadBar').classList.toggle('active', !!active.is_loading);
    document.getElementById('backBtn').classList.toggle('dim', !active.can_go_back);
    document.getElementById('fwdBtn').classList.toggle('dim', !active.can_go_forward);
  }}

  const shieldBtn = document.getElementById('shieldBtn');
  const on = !!data.shields_enabled;
  shieldBtn.textContent = on ? '🛡 ON' : '🛡 OFF';
  shieldBtn.className = 'btn ' + (on ? 'shield-on' : 'shield-off');

  const dlBtn = document.getElementById('dlBtn');
  const dlLabel = document.getElementById('dlLabel');
  const dlBarFill = document.getElementById('dlBarFill');
  const activeDls = data.active_downloads || 0;
  const dlProg = typeof data.download_progress === 'number' ? data.download_progress : -1;
  const dlDone = data.download_done_count || 0;

  if (lastDlDoneCount >= 0 && dlDone > lastDlDoneCount && activeDls === 0) {{
    dlBtn.classList.add('dl-done');
    dlLabel.textContent = '✓';
    if (dlDoneTimer) clearTimeout(dlDoneTimer);
    dlDoneTimer = setTimeout(() => {{
      dlBtn.classList.remove('dl-done');
      if ((data.active_downloads || 0) === 0) dlLabel.textContent = '↓';
    }}, 3500);
  }}
  lastDlDoneCount = dlDone;

  if (activeDls > 0) {{
    dlBtn.className = 'btn dl-btn dl-active';
    if (dlProg >= 0) {{
      dlLabel.textContent = activeDls > 1 ? `↓ ${{activeDls}} · ${{dlProg}}%` : `↓ ${{dlProg}}%`;
      dlBarFill.classList.remove('indet');
      dlBarFill.style.width = `${{Math.max(6, dlProg)}}%`;
    }} else {{
      dlLabel.textContent = `↓ ${{activeDls}}`;
      dlBarFill.classList.add('indet');
      dlBarFill.style.width = '';
    }}
  }} else {{
    dlBtn.classList.remove('dl-active');
    dlBarFill.classList.remove('indet');
    dlBarFill.style.width = '0%';
    if (!dlBtn.classList.contains('dl-done')) {{
      dlLabel.textContent = '↓';
    }}
  }}

  latestRecentDls = data.recent_downloads || [];
  const topId = latestRecentDls.length ? latestRecentDls[0].id : -1;
  const isNewDl = lastDlTopId >= 0 && topId >= 0 && topId !== lastDlTopId;
  if (lastDlTopId < 0) lastDlTopId = topId;
  else if (topId >= 0) lastDlTopId = topId;

  const dlPopEl = document.getElementById('dlPop');
  if (isNewDl) {{
    dlPopManual = false;
    openDlPop(latestRecentDls);
  }} else if (dlPopEl.classList.contains('show')) {{
    renderDlPop(latestRecentDls);
    if (activeDls === 0 && !dlPopManual && !dlPopHovered && !dlPopAutoHide) {{
      dlPopAutoHide = setTimeout(() => {{
        dlPopAutoHide = null;
        if (!dlPopHovered && !dlPopManual) closeDlPop();
      }}, 4200);
    }}
  }}

  const updBtn = document.getElementById('updBtn');
  if (data.has_update) {{
    updBtn.style.display = 'inline-flex';
    updBtn.textContent = data.update_version ? `v${{data.update_version}}` : 'Update';
  }} else {{
    updBtn.style.display = 'none';
  }}

  const darkBtn = document.getElementById('darkBtn');
  darkBtn.classList.toggle('active-accent', !!data.active_dark);

  const vol = typeof data.active_volume === 'number' ? data.active_volume : 100;
  const volBtn = document.getElementById('volBtn');
  volBtn.textContent = vol > 100 ? `🔊 ${{vol}}%` : (vol === 0 ? '🔇' : '🔊');
  volBtn.classList.toggle('active-accent', vol > 100);
  if (!document.getElementById('volPop').classList.contains('show')) {{
    document.getElementById('volSlider').value = vol;
    document.getElementById('volVal').textContent = `${{vol}}%`;
  }}

  renderBookmarksBar(data.show_bookmarks_bar, data.bookmarks);
}}

async function refresh() {{
  try {{
    const data = await api('GET', '/api/tabs');
    renderTabs(data);
  }} catch (_) {{}}
}}

window.__swarmFocusAddr = () => {{
  const input = document.getElementById('addrInput');
  if (input) {{
    input.focus();
    input.select();
  }}
}};

document.getElementById('newTabBtn').onclick = () => api('POST', '/api/tabs/new', {{}}).then(refresh);
document.getElementById('tabsRow').ondblclick = (e) => {{ if (e.target.id === 'tabsRow') api('POST', '/api/tabs/new', {{}}).then(refresh); }};
document.getElementById('pipBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'pip' }});
document.getElementById('backBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'back' }});
document.getElementById('fwdBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'forward' }});
document.getElementById('reloadBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'reload' }});
document.getElementById('homeBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'home' }});
function fmtDlBytes(b) {{
  const n = Number(b) || 0;
  if (n < 1024) return `${{n}} B`;
  if (n < 1024 * 1024) return `${{(n / 1024).toFixed(1)}} KB`;
  if (n < 1024 * 1024 * 1024) return `${{(n / (1024 * 1024)).toFixed(2)}} MB`;
  return `${{(n / (1024 * 1024 * 1024)).toFixed(2)}} GB`;
}}

function renderDlPop(items) {{
  const list = document.getElementById('dlPopList');
  list.innerHTML = '';
  if (!items || !items.length) {{
    list.innerHTML = '<div style="font-size:12px;color:var(--muted);padding:6px 2px">No recent downloads</div>';
    return;
  }}
  items.forEach(d => {{
    const card = document.createElement('div');
    card.className = 'dl-item';
    const isActive = d.in_progress && !d.complete && !d.canceled;
    const top = document.createElement('div');
    top.className = 'dl-item-top';
    const name = document.createElement('div');
    name.className = 'dl-item-name';
    name.textContent = d.filename || d.url;
    name.title = d.filename || d.url;
    const openBtn = document.createElement('button');
    openBtn.className = 'dl-mini-btn';
    openBtn.textContent = '📁';
    openBtn.title = 'Show in folder';
    openBtn.onclick = () => api('POST', '/api/downloads/open_folder', {{ path: d.full_path }});
    top.append(name, openBtn);

    const meta = document.createElement('div');
    meta.className = 'dl-item-meta' + (d.complete ? ' done' : '');
    const sz = d.total_bytes > 0 && isActive
      ? `${{fmtDlBytes(d.received_bytes)}} / ${{fmtDlBytes(d.total_bytes)}}`
      : fmtDlBytes(d.received_bytes > 0 ? d.received_bytes : d.total_bytes);
    const st = d.complete ? 'Done ✓' : (d.canceled ? 'Canceled' : (d.percent >= 0 ? `${{d.percent}}%` : 'Downloading...'));
    meta.textContent = `${{sz}} · ${{st}}`;
    card.append(top, meta);

    if (isActive) {{
      const track = document.createElement('div');
      track.className = 'dl-item-bar';
      const fill = document.createElement('div');
      fill.className = 'dl-item-fill' + (d.percent < 0 ? ' indet' : '');
      if (d.percent >= 0) fill.style.width = `${{Math.max(6, d.percent)}}%`;
      track.appendChild(fill);
      card.appendChild(track);
    }}
    list.appendChild(card);
  }});
}}

function openDlPop(items) {{
  if (dlPopAutoHide) {{ clearTimeout(dlPopAutoHide); dlPopAutoHide = null; }}
  document.getElementById('suggestBox').classList.remove('show');
  document.getElementById('volPop').classList.remove('show');
  renderDlPop(items);
  const pop = document.getElementById('dlPop');
  pop.classList.add('show');
  const h = Math.min(310, Math.max(130, (items ? items.length : 1) * 68 + 86));
  setOverlay(h);
}}

function closeDlPop() {{
  if (dlPopAutoHide) {{ clearTimeout(dlPopAutoHide); dlPopAutoHide = null; }}
  dlPopManual = false;
  document.getElementById('dlPop').classList.remove('show');
  if (!document.getElementById('volPop').classList.contains('show') && !document.getElementById('suggestBox').classList.contains('show')) {{
    setOverlay(0);
  }}
}}

document.getElementById('dlPop').onmouseenter = () => {{ dlPopHovered = true; }};
document.getElementById('dlPop').onmouseleave = () => {{ dlPopHovered = false; }};
document.getElementById('dlPopClose').onclick = () => closeDlPop();
document.getElementById('dlPopFolder').onclick = () => api('POST', '/api/downloads/open_folder', {{}});
document.getElementById('dlPopAll').onclick = () => {{ closeDlPop(); api('POST', '/api/tabs/nav', {{ action: 'downloads' }}); }};

document.getElementById('dlBtn').onclick = () => {{
  const pop = document.getElementById('dlPop');
  if (pop.classList.contains('show')) {{
    closeDlPop();
  }} else if (latestRecentDls.length) {{
    dlPopManual = true;
    openDlPop(latestRecentDls);
  }} else {{
    api('POST', '/api/tabs/nav', {{ action: 'downloads' }});
  }}
}};
document.getElementById('setBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'settings' }});
document.getElementById('updBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'updates' }});

document.getElementById('bmBtn').onclick = async () => {{
  const r = await api('POST', '/api/tabs/bookmark_active', {{}});
  const btn = document.getElementById('bmBtn');
  btn.style.color = r.ok ? '#fbbf24' : '#f3f4f6';
  setTimeout(() => {{ btn.style.color = '#f3f4f6'; }}, 1100);
  refresh();
}};

document.getElementById('shieldBtn').onclick = async () => {{
  await api('POST', '/api/adblock/toggle', {{}});
  refresh();
}};

document.getElementById('addrForm').onsubmit = async (e) => {{
  e.preventDefault();
  const input = document.getElementById('addrInput');
  const raw = input.value.trim();
  if (!raw) return;
  closeOverlays();
  input.blur();
  await api('POST', '/api/tabs/navigate', {{ input: raw }});
  setTimeout(refresh, 200);
}};

let suggestions = [];
let sugIdx = -1;
let overlayOpen = 0;

function setOverlay(extraPx) {{
  const px = Math.max(0, Math.min(340, Math.round(extraPx || 0)));
  if (px === overlayOpen) return;
  overlayOpen = px;
  api('POST', '/api/chrome/overlay', {{ extra_height: px }}).catch(() => {{}});
}}

function closeOverlays() {{
  document.getElementById('suggestBox').classList.remove('show');
  document.getElementById('volPop').classList.remove('show');
  document.getElementById('dlPop').classList.remove('show');
  dlPopManual = false;
  suggestions = [];
  sugIdx = -1;
  setOverlay(0);
}}

function renderSuggestions() {{
  const box = document.getElementById('suggestBox');
  if (!suggestions.length) {{
    box.classList.remove('show');
    if (!document.getElementById('volPop').classList.contains('show')) setOverlay(0);
    return;
  }}
  box.innerHTML = '';
  suggestions.forEach((s, i) => {{
    const row = document.createElement('div');
    row.className = 'sug-row' + (i === sugIdx ? ' sel' : '');
    const fav = faviconFor(s.url);
    if (fav) {{
      const img = document.createElement('img');
      img.src = fav;
      img.onerror = () => img.remove();
      row.appendChild(img);
    }}
    const title = document.createElement('span');
    title.className = 'sug-title';
    title.textContent = s.title || s.url;
    const urlEl = document.createElement('span');
    urlEl.className = 'sug-url';
    urlEl.textContent = s.url;
    const badge = document.createElement('span');
    badge.className = 'sug-badge';
    badge.textContent = s.kind === 'bookmark' ? '★' : (s.kind === 'history' ? 'History' : 'Site');
    row.append(title, urlEl, badge);
    row.onmousedown = (e) => {{
      e.preventDefault();
      closeOverlays();
      document.getElementById('addrInput').blur();
      api('POST', '/api/tabs/navigate', {{ input: s.url }}).then(() => setTimeout(refresh, 150));
    }};
    box.appendChild(row);
  }});
  box.classList.add('show');
  setOverlay(suggestions.length * 32 + 18);
}}

let sugTimer = null;
const addrEl = document.getElementById('addrInput');
addrEl.addEventListener('input', () => {{
  const q = addrEl.value.trim();
  clearTimeout(sugTimer);
  if (!q) {{
    suggestions = [];
    sugIdx = -1;
    renderSuggestions();
    return;
  }}
  sugTimer = setTimeout(async () => {{
    try {{
      const r = await api('POST', '/api/suggest', {{ q }});
      suggestions = r.suggestions || [];
      sugIdx = -1;
      renderSuggestions();
    }} catch (_) {{}}
  }}, 70);
}});

addrEl.addEventListener('keydown', (e) => {{
  if (!suggestions.length) {{
    if (e.key === 'Escape') {{ closeOverlays(); addrEl.blur(); }}
    return;
  }}
  if (e.key === 'ArrowDown') {{
    e.preventDefault();
    sugIdx = (sugIdx + 1) % suggestions.length;
    addrEl.value = suggestions[sugIdx].url;
    renderSuggestions();
  }} else if (e.key === 'ArrowUp') {{
    e.preventDefault();
    sugIdx = (sugIdx - 1 + suggestions.length) % suggestions.length;
    addrEl.value = suggestions[sugIdx].url;
    renderSuggestions();
  }} else if (e.key === 'Escape') {{
    e.preventDefault();
    closeOverlays();
    addrEl.blur();
  }}
}});

addrEl.addEventListener('blur', () => {{
  setTimeout(() => {{
    if (!document.getElementById('volPop').classList.contains('show')) closeOverlays();
  }}, 120);
}});

document.getElementById('darkBtn').onclick = () => api('POST', '/api/tabs/dark_mode', {{}}).then(refresh);

document.getElementById('volBtn').onclick = (e) => {{
  e.stopPropagation();
  const pop = document.getElementById('volPop');
  const open = !pop.classList.contains('show');
  document.getElementById('suggestBox').classList.remove('show');
  pop.classList.toggle('show', open);
  setOverlay(open ? 120 : 0);
}};

const volSlider = document.getElementById('volSlider');
const applyVol = (v) => {{
  const pct = Math.max(0, Math.min(300, Number(v) || 100));
  volSlider.value = pct;
  document.getElementById('volVal').textContent = `${{pct}}%`;
  api('POST', '/api/tabs/volume', {{ percent: pct }}).then(refresh);
}};
volSlider.oninput = () => applyVol(volSlider.value);
document.querySelectorAll('.vol-chip').forEach(btn => {{
  btn.onclick = () => applyVol(btn.dataset.v);
}});

document.addEventListener('click', (e) => {{
  const pop = document.getElementById('volPop');
  if (pop.classList.contains('show') && !pop.contains(e.target) && e.target.id !== 'volBtn') {{
    closeOverlays();
  }}
}});


document.getElementById('addrInput').onfocus = function() {{
  this.select();
}};

refresh();
setInterval(refresh, 750);
</script>
</body>
</html>
"#
    )
}
