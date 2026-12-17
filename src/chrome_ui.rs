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
    --bg: #0b0e14;
    --bar: #111622;
    --tab: rgba(255,255,255,0.04);
    --border: rgba(255,255,255,0.09);
    --text: #f3f4f6;
    --muted: #9ca3af;
    --accent: #6366f1;
    --ok: #22c55e;
    --bad: #ef4444;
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
  .btn.dl-active {{ border-color: var(--accent); color: #c7d2fe; }}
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
    <button class="btn" id="homeBtn" title="Swarm Home">⌂</button>
    <form class="addr-form" id="addrForm">
      <input class="addr-input" id="addrInput" type="text" placeholder="Search or type a URL..." autocomplete="off" spellcheck="false">
    </form>
    <button class="btn" id="pipBtn" title="Picture-in-Picture (Alt+P)">⧉</button>
    <button class="btn" id="bmBtn" title="Bookmark current tab">★</button>
    <button class="btn" id="dlBtn" title="Downloads">↓</button>
    <button class="btn shield-on" id="shieldBtn" title="Toggle Swarm Shields">🛡 ON</button>
    <button class="btn upd" id="updBtn" title="Update available">Update</button>
    <button class="btn" id="setBtn" title="Swarm Settings">⚙</button>
    <div class="load-bar" id="loadBar"></div>
  </div>
  <div class="bm-row" id="bmRow"></div>

<script>
const API = "http://127.0.0.1:{port}";
const TOKEN = "{token}";

let activeTabId = 0;
let lastActiveUrl = "";
let lastTabsSig = "";
let lastBmSig = "";

const THEME_ACCENTS = {{
  indigo: '#6366f1',
  crimson: '#f43f5e',
  emerald: '#10b981',
  amber: '#f59e0b',
  oled: '#818cf8'
}};

async function api(method, path, body) {{
  const opts = {{ method, headers: {{ 'Content-Type': 'application/json' }} }};
  if (body) opts.body = JSON.stringify(body);
  const res = await fetch(`${{API}}${{path}}?token=${{encodeURIComponent(TOKEN)}}`, opts);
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

  if (data.theme && THEME_ACCENTS[data.theme]) {{
    document.documentElement.style.setProperty('--accent', THEME_ACCENTS[data.theme]);
  }}

  const sig = JSON.stringify([activeTabId, tabs.map(t => [t.id, t.title, t.url, t.muted])]);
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

      const mute = document.createElement('button');
      mute.className = 'tab-mini' + (t.muted ? ' muted' : '');
      mute.textContent = t.muted ? '🔇' : '🔊';
      mute.title = t.muted ? 'Unmute tab' : 'Mute tab';
      mute.onclick = (e) => {{
        e.stopPropagation();
        api('POST', '/api/tabs/mute', {{ id: t.id }}).then(refresh);
      }};

      const close = document.createElement('button');
      close.className = 'tab-mini close';
      close.textContent = '×';
      close.title = 'Close tab (Ctrl+W)';
      close.onclick = (e) => {{
        e.stopPropagation();
        api('POST', '/api/tabs/close', {{ id: t.id }}).then(refresh);
      }};

      el.append(title, mute, close);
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
  const activeDls = data.active_downloads || 0;
  dlBtn.textContent = activeDls > 0 ? `↓ ${{activeDls}}` : '↓';
  dlBtn.className = 'btn' + (activeDls > 0 ? ' dl-active' : '');

  const updBtn = document.getElementById('updBtn');
  if (data.has_update) {{
    updBtn.style.display = 'inline-flex';
    updBtn.textContent = data.update_version ? `v${{data.update_version}}` : 'Update';
  }} else {{
    updBtn.style.display = 'none';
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
document.getElementById('dlBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'downloads' }});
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
  input.blur();
  await api('POST', '/api/tabs/navigate', {{ input: raw }});
  setTimeout(refresh, 200);
}};

document.getElementById('addrInput').onfocus = function() {{
  this.select();
}};

refresh();
setInterval(refresh, 400);
</script>
</body>
</html>
"#
    )
}
