/// Renders Swarm's dedicated top 82px Browser Chrome (Tab Strip + Navigation/Address Bar).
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
    --tab-active: #1a2133;
    --border: rgba(255,255,255,0.09);
    --text: #f3f4f6;
    --muted: #9ca3af;
    --accent: #6366f1;
    --ok: #22c55e;
    --bad: #ef4444;
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  html, body {{
    width: 100%; height: 82px; overflow: hidden;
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
    height: 32px; min-width: 120px; max-width: 220px; flex: 0 1 180px;
    display: flex; align-items: center; gap: 8px; padding: 0 8px 0 12px;
    border-radius: 10px 10px 0 0; background: var(--tab);
    border: 1px solid transparent; border-bottom: none;
    color: var(--muted); cursor: pointer; transition: background .12s;
  }}
  .tab:hover {{ background: rgba(255,255,255,0.08); color: var(--text); }}
  .tab.active {{
    background: var(--bar); color: var(--text);
    border-color: var(--border);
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
  .tab-close {{
    width: 18px; height: 18px; border-radius: 5px; border: none;
    background: transparent; color: var(--muted); cursor: pointer;
    display: flex; align-items: center; justify-content: center; font-size: 13px;
  }}
  .tab-close:hover {{ background: rgba(239,68,68,0.24); color: #fca5a5; }}
  .new-tab-btn {{
    width: 28px; height: 28px; margin-bottom: 3px; border-radius: 8px;
    border: 1px solid var(--border); background: var(--tab); color: var(--text);
    cursor: pointer; font-size: 16px; line-height: 1; flex-shrink: 0;
    display: flex; align-items: center; justify-content: center;
  }}
  .new-tab-btn:hover {{ background: rgba(255,255,255,0.12); }}

  .nav-row {{
    height: 44px; display: flex; align-items: center; gap: 6px;
    padding: 0 10px; background: var(--bar);
    border-top: 1px solid var(--border); border-bottom: 1px solid var(--border);
  }}
  .btn {{
    height: 29px; min-width: 29px; padding: 0 8px; border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.05);
    color: var(--text); cursor: pointer; font-size: 13px;
    display: inline-flex; align-items: center; justify-content: center; gap: 5px;
    flex-shrink: 0;
  }}
  .btn:hover {{ background: rgba(255,255,255,0.12); }}
  .btn.shield-on {{ border-color: rgba(34,197,94,0.55); color: #bbf7d0; }}
  .btn.shield-off {{ border-color: rgba(239,68,68,0.55); color: #fecaca; }}
  .btn.upd {{ background: var(--accent); border-color: #818cf8; color: #fff; display: none; }}
  .addr-form {{ flex: 1; display: flex; }}
  .addr-input {{
    width: 100%; height: 30px; padding: 0 13px; border-radius: 999px;
    border: 1px solid rgba(255,255,255,0.12); background: rgba(0,0,0,0.28);
    color: #f9fafb; font-size: 12.5px; outline: none; user-select: text;
  }}
  .addr-input:focus {{ border-color: var(--accent); background: rgba(0,0,0,0.45); }}
</style>
</head>
<body>
  <div class="tabs-row" id="tabsRow">
    <button class="new-tab-btn" id="newTabBtn" title="New Tab">+</button>
  </div>
  <div class="nav-row">
    <button class="btn" id="backBtn" title="Back">←</button>
    <button class="btn" id="fwdBtn" title="Forward">→</button>
    <button class="btn" id="reloadBtn" title="Reload">↻</button>
    <button class="btn" id="homeBtn" title="Swarm Home">⌂</button>
    <form class="addr-form" id="addrForm">
      <input class="addr-input" id="addrInput" type="text" placeholder="Search or type a URL..." autocomplete="off" spellcheck="false">
    </form>
    <button class="btn" id="bmBtn" title="Bookmark current tab">★</button>
    <button class="btn shield-on" id="shieldBtn" title="Toggle Swarm Shields">🛡 ON</button>
    <button class="btn upd" id="updBtn" title="Update available">Update</button>
    <button class="btn" id="setBtn" title="Swarm Settings">⚙</button>
  </div>

<script>
const API = "http://127.0.0.1:{port}";
const TOKEN = "{token}";

let activeTabId = 0;
let lastActiveUrl = "";
let lastTabsSig = "";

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

function renderTabs(data) {{
  activeTabId = data.active_id || 0;
  const tabs = data.tabs || [];
  const sig = JSON.stringify([activeTabId, tabs.map(t => [t.id, t.title])]);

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

      const dot = document.createElement('span');
      dot.className = 'tab-dot';
      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = t.title || 'New Tab';

      const close = document.createElement('button');
      close.className = 'tab-close';
      close.textContent = '×';
      close.title = 'Close tab';
      close.onclick = (e) => {{
        e.stopPropagation();
        api('POST', '/api/tabs/close', {{ id: t.id }}).then(refresh);
      }};

      el.append(dot, title, close);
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
  }}

  const shieldBtn = document.getElementById('shieldBtn');
  const on = !!data.shields_enabled;
  shieldBtn.textContent = on ? '🛡 ON' : '🛡 OFF';
  shieldBtn.className = 'btn ' + (on ? 'shield-on' : 'shield-off');

  const updBtn = document.getElementById('updBtn');
  if (data.has_update) {{
    updBtn.style.display = 'inline-flex';
    updBtn.textContent = data.update_version ? `v${{data.update_version}}` : 'Update';
  }} else {{
    updBtn.style.display = 'none';
  }}
}}

async function refresh() {{
  try {{
    const data = await api('GET', '/api/tabs');
    renderTabs(data);
  }} catch (_) {{}}
}}

document.getElementById('newTabBtn').onclick = () => api('POST', '/api/tabs/new', {{}}).then(refresh);
document.getElementById('backBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'back' }});
document.getElementById('fwdBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'forward' }});
document.getElementById('reloadBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'reload' }});
document.getElementById('homeBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'home' }});
document.getElementById('setBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'settings' }});
document.getElementById('updBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'updates' }});

document.getElementById('bmBtn').onclick = async () => {{
  const r = await api('POST', '/api/tabs/bookmark_active', {{}});
  const btn = document.getElementById('bmBtn');
  btn.style.color = r.ok ? '#fbbf24' : '#f3f4f6';
  setTimeout(() => {{ btn.style.color = '#f3f4f6'; }}, 1100);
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

window.addEventListener('keydown', (e) => {{
  if (e.ctrlKey && e.key.toLowerCase() === 't') {{
    e.preventDefault();
    api('POST', '/api/tabs/new', {{}}).then(refresh);
  }} else if (e.ctrlKey && e.key.toLowerCase() === 'w') {{
    e.preventDefault();
    if (activeTabId) api('POST', '/api/tabs/close', {{ id: activeTabId }}).then(refresh);
  }} else if (e.ctrlKey && e.key.toLowerCase() === 'l') {{
    e.preventDefault();
    document.getElementById('addrInput').focus();
  }}
}});

refresh();
setInterval(refresh, 450);
</script>
</body>
</html>
"#
    )
}
