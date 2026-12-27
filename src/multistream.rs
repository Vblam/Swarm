/// Renders Swarm's built-in Twitch Multistream view (`http://127.0.0.1:<port>/multi?token=...&c=xqc,hasanabi`).
/// Uses a single right-hand chat column with instant-switch tabs (all chat iframes stay mounted so switching
/// never reloads or loses 7TV state). 7TV & Twitch adblock are injected into Twitch embed subframes by `src/main.rs`.
pub fn parse_channels_from_target(target: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some((_, query)) = target.split_once('?') else {
        return out;
    };
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == "c" {
                let decoded = v.replace("%2C", ",").replace("%2c", ",");
                for raw in decoded.split(',') {
                    let ch = sanitize_channel(raw);
                    if !ch.is_empty() && !out.contains(&ch) && out.len() < 4 {
                        out.push(ch);
                    }
                }
            }
        }
    }
    out
}

pub fn sanitize_channel(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    let stripped = lower
        .replace("%2f", "/")
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_start_matches("twitch.tv/")
        .split(['/', '?', '#', '&'])
        .next()
        .unwrap_or("")
        .to_string();
    stripped
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(32)
        .collect()
}

fn theme_palette(theme: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    match theme {
        "indigo" => ("#070b18", "#0b1124", "#6366f1", "#38bdf8", "#f1f5f9"),
        "crimson" => ("#12060a", "#18090f", "#ef4444", "#fb7185", "#fff1f2"),
        "emerald" => ("#06120e", "#091913", "#10b981", "#34d399", "#ecfdf5"),
        "amber" => ("#120c05", "#191107", "#f59e0b", "#fbbf24", "#fffbeb"),
        "oled" => ("#000000", "#070709", "#a855f7", "#e879f9", "#fafafa"),
        _ => ("#07060d", "#100d1d", "#9146ff", "#53fc18", "#f5f3ff"), // juicer
    }
}

pub fn render_multistream_html(channels: &[String], theme: &str, token: &str) -> String {
    let (bg, bar, accent, accent2, text) = theme_palette(theme);
    let init_json = serde_json::to_string(channels).unwrap_or_else(|_| "[]".to_string());
    let safe_token = token
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect::<String>();

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Swarm Multistream</title>
<style>
  :root {{
    --bg: {bg};
    --bar: {bar};
    --accent: {accent};
    --accent2: {accent2};
    --text: {text};
    --muted: #9ca3af;
    --border: rgba(255,255,255,0.10);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 100%; height: 100%; overflow: hidden;
    background: var(--bg); color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
  }}
  .app {{
    display: flex; flex-direction: column; width: 100%; height: 100%;
  }}
  .topbar {{
    height: 44px; flex-shrink: 0;
    display: flex; align-items: center; gap: 8px; padding: 0 12px;
    background: var(--bar); border-bottom: 1px solid var(--border);
  }}
  .brand {{
    display: flex; align-items: center; gap: 7px;
    font-weight: 800; font-size: 13.5px; letter-spacing: 0.2px;
    margin-right: 4px;
  }}
  .dot {{
    width: 9px; height: 9px; border-radius: 50%;
    background: var(--accent2); box-shadow: 0 0 9px var(--accent2);
  }}
  .add-form {{
    display: flex; align-items: center; gap: 6px;
  }}
  .add-input {{
    height: 29px; width: 190px; padding: 0 10px;
    border-radius: 8px; border: 1px solid var(--border);
    background: rgba(0,0,0,0.35); color: var(--text);
    font-size: 12.5px; outline: none;
  }}
  .add-input:focus {{ border-color: var(--accent); }}
  .btn {{
    height: 29px; padding: 0 10px; border-radius: 8px;
    border: 1px solid var(--border); background: rgba(255,255,255,0.06);
    color: var(--text); font-size: 12px; font-weight: 600;
    cursor: pointer; display: inline-flex; align-items: center; gap: 5px;
    white-space: nowrap;
  }}
  .btn:hover {{ background: rgba(255,255,255,0.13); }}
  .btn.primary {{
    background: var(--accent); border-color: var(--accent); color: #fff;
  }}
  .btn.primary:hover {{ filter: brightness(1.1); }}
  .btn.active {{
    border-color: var(--accent2); color: var(--accent2);
    background: rgba(255,255,255,0.08);
  }}
  .spacer {{ flex: 1; }}
  .main {{
    flex: 1; min-height: 0; display: flex; overflow: hidden;
  }}
  .video-area {{
    flex: 1; min-width: 0; min-height: 0;
    display: grid; gap: 4px; padding: 4px;
    background: #000;
  }}
  .video-area.n1 {{ grid-template-columns: 1fr; grid-template-rows: 1fr; }}
  .video-area.n2 {{ grid-template-columns: 1fr 1fr; grid-template-rows: 1fr; }}
  .video-area.n3, .video-area.n4 {{ grid-template-columns: 1fr 1fr; grid-template-rows: 1fr 1fr; }}
  .video-area.focus {{
    display: flex; flex-direction: column;
  }}
  .video-area.focus .tile.is-focus {{
    flex: 3; min-height: 0;
  }}
  .video-area.focus .mini-row {{
    flex: 1; min-height: 140px; display: flex; gap: 4px;
  }}
  .video-area.focus .mini-row .tile {{
    flex: 1; min-width: 0;
  }}
  .tile {{
    position: relative; background: #09090b;
    border: 1px solid rgba(255,255,255,0.08); border-radius: 6px;
    overflow: hidden; min-width: 0; min-height: 0;
  }}
  .tile iframe {{
    width: 100%; height: 100%; border: 0; display: block;
  }}
  .tile-hud {{
    position: absolute; top: 8px; left: 8px; right: 8px;
    display: flex; align-items: center; gap: 6px;
    pointer-events: none; opacity: 0.28; transition: opacity .15s ease;
  }}
  .tile:hover .tile-hud {{ opacity: 1; }}
  .tile-name {{
    pointer-events: auto;
    padding: 3px 8px; border-radius: 999px;
    background: rgba(10,10,16,0.82); color: #fff;
    border: 1px solid rgba(255,255,255,0.16);
    font-size: 11.5px; font-weight: 700;
  }}
  .tile-btn {{
    pointer-events: auto;
    padding: 3px 7px; border-radius: 7px;
    background: rgba(10,10,16,0.82); color: #e5e7eb;
    border: 1px solid rgba(255,255,255,0.16);
    font-size: 11px; font-weight: 600; cursor: pointer;
  }}
  .tile-btn:hover {{ background: var(--accent); color: #fff; border-color: var(--accent); }}
  .tile-btn.del:hover {{ background: #ef4444; border-color: #ef4444; }}
  .chat-col {{
    width: 340px; flex-shrink: 0;
    display: flex; flex-direction: column;
    background: var(--bar); border-left: 1px solid var(--border);
  }}
  .chat-col.hidden {{ display: none; }}
  .resizer {{
    width: 5px; flex-shrink: 0; cursor: col-resize;
    background: transparent; transition: background .12s ease;
  }}
  .resizer:hover, .resizer.dragging {{ background: var(--accent); }}
  .resizer.hidden {{ display: none; }}
  body.resizing iframe {{ pointer-events: none !important; }}
  .recent-chips {{
    display: flex; align-items: center; gap: 4px;
    overflow-x: auto; scrollbar-width: none; max-width: 34vw;
  }}
  .recent-chips::-webkit-scrollbar {{ display: none; }}
  .rchip {{
    height: 24px; padding: 0 8px; border-radius: 999px;
    border: 1px solid var(--border); background: rgba(255,255,255,0.04);
    color: var(--muted); font-size: 11px; font-weight: 600;
    cursor: pointer; white-space: nowrap; flex-shrink: 0;
  }}
  .rchip:hover {{ color: var(--text); border-color: var(--accent2); background: rgba(255,255,255,0.10); }}
  .chat-tabs {{
    height: 36px; flex-shrink: 0;
    display: flex; align-items: center; gap: 4px;
    padding: 4px 6px; overflow-x: auto; scrollbar-width: none;
    border-bottom: 1px solid var(--border);
  }}
  .chat-tabs::-webkit-scrollbar {{ display: none; }}
  .chat-tab {{
    height: 26px; padding: 0 10px; border-radius: 7px;
    border: 1px solid transparent; background: transparent;
    color: var(--muted); font-size: 12px; font-weight: 600;
    cursor: pointer; white-space: nowrap; flex-shrink: 0;
  }}
  .chat-tab:hover {{ background: rgba(255,255,255,0.08); color: var(--text); }}
  .chat-tab.active {{
    background: rgba(255,255,255,0.10);
    color: var(--text);
    border-color: var(--accent);
    box-shadow: inset 0 -2px 0 var(--accent2);
  }}
  .chat-frames {{
    position: relative; flex: 1; min-height: 0;
  }}
  .chat-frame {{
    position: absolute; inset: 0; width: 100%; height: 100%; border: 0;
    display: none;
  }}
  .chat-frame.active {{ display: block; }}
  .empty {{
    grid-column: 1 / -1; grid-row: 1 / -1;
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    gap: 10px; color: var(--muted); font-size: 14px;
  }}
</style>
</head>
<body>
<div class="app">
  <header class="topbar">
    <div class="brand"><span class="dot"></span>Swarm Multi</div>
    <form class="add-form" id="addForm">
      <input class="add-input" id="addInput" type="text" placeholder="Add Twitch channel (e.g. tarik)" autocomplete="off" spellcheck="false">
      <button class="btn primary" type="submit">+ Add</button>
    </form>
    <div class="recent-chips" id="recentChips"></div>
    <div class="spacer"></div>
    <button class="btn active" id="layoutGridBtn" title="Equal Grid Layout">Grid</button>
    <button class="btn" id="layoutFocusBtn" title="1 Big + Mini Row">Focus</button>
    <button class="btn active" id="chatToggleBtn" title="Show/Hide Chat Column">Chat</button>
  </header>
  <main class="main">
    <section class="video-area n1" id="videoArea"></section>
    <div class="resizer" id="chatResizer" title="Drag to resize chat"></div>
    <aside class="chat-col" id="chatCol">
      <div class="chat-tabs" id="chatTabs"></div>
      <div class="chat-frames" id="chatFrames"></div>
    </aside>
  </main>
</div>
<script>
const TOKEN = {safe_token:?};
let channels = {init_json};
let activeChat = channels[0] || '';
let focusChannel = channels[0] || '';
let layout = 'grid';
let chatOpen = true;

const videoEls = new Map();
const chatEls = new Map();

function sanitize(raw) {{
  const s = (raw || '').trim().toLowerCase()
    .replace(/^https?:\/\//, '')
    .replace(/^www\./, '')
    .replace(/^twitch\.tv\//, '')
    .split(/[/?#&]/)[0];
  return s.replace(/[^a-z0-9_]/g, '').slice(0, 32);
}}

function syncUrl() {{
  const c = channels.join(',');
  history.replaceState(null, '', '/multi?token=' + encodeURIComponent(TOKEN) + (c ? '&c=' + encodeURIComponent(c) : ''));
}}

function ensureVideoTile(ch, index) {{
  if (videoEls.has(ch)) return videoEls.get(ch);
  const tile = document.createElement('div');
  tile.className = 'tile';
  const muted = index === 0 ? 'false' : 'true';
  const ifr = document.createElement('iframe');
  ifr.src = 'https://player.twitch.tv/?channel=' + encodeURIComponent(ch) + '&parent=127.0.0.1&autoplay=true&muted=' + muted;
  ifr.allow = 'autoplay; fullscreen; picture-in-picture';
  ifr.allowFullscreen = true;

  const hud = document.createElement('div');
  hud.className = 'tile-hud';

  const label = document.createElement('span');
  label.className = 'tile-name';
  label.textContent = ch;

  const chatBtn = document.createElement('button');
  chatBtn.className = 'tile-btn';
  chatBtn.textContent = 'Chat';
  chatBtn.onclick = () => {{ activeChat = ch; if (!chatOpen) toggleChat(); renderChatTabs(); }};

  const focusBtn = document.createElement('button');
  focusBtn.className = 'tile-btn';
  focusBtn.textContent = 'Focus';
  focusBtn.onclick = () => {{ focusChannel = ch; activeChat = ch; layout = 'focus'; render(); }};

  const delBtn = document.createElement('button');
  delBtn.className = 'tile-btn del';
  delBtn.textContent = '×';
  delBtn.title = 'Remove ' + ch;
  delBtn.onclick = () => removeChannel(ch);

  hud.append(label, chatBtn, focusBtn, delBtn);
  tile.append(ifr, hud);
  videoEls.set(ch, tile);
  return tile;
}}

function ensureChatFrame(ch) {{
  if (chatEls.has(ch)) return chatEls.get(ch);
  const ifr = document.createElement('iframe');
  ifr.className = 'chat-frame';
  ifr.src = 'https://www.twitch.tv/embed/' + encodeURIComponent(ch) + '/chat?parent=127.0.0.1&darkpopout';
  chatEls.set(ch, ifr);
  document.getElementById('chatFrames').appendChild(ifr);
  return ifr;
}}

function renderChatTabs() {{
  if (!channels.includes(activeChat)) activeChat = channels[0] || '';
  const tabs = document.getElementById('chatTabs');
  tabs.textContent = '';
  for (const ch of channels) {{
    ensureChatFrame(ch);
    const b = document.createElement('button');
    b.className = 'chat-tab' + (ch === activeChat ? ' active' : '');
    b.textContent = ch;
    b.onclick = () => {{ activeChat = ch; renderChatTabs(); }};
    tabs.appendChild(b);
  }}
  for (const [ch, ifr] of chatEls.entries()) {{
    ifr.className = 'chat-frame' + (ch === activeChat ? ' active' : '');
  }}
}}

function render() {{
  const area = document.getElementById('videoArea');
  document.getElementById('layoutGridBtn').className = 'btn' + (layout === 'grid' ? ' active' : '');
  document.getElementById('layoutFocusBtn').className = 'btn' + (layout === 'focus' ? ' active' : '');

  // Clean up removed frames
  for (const [ch, el] of Array.from(videoEls.entries())) {{
    if (!channels.includes(ch)) {{ el.remove(); videoEls.delete(ch); }}
  }}
  for (const [ch, el] of Array.from(chatEls.entries())) {{
    if (!channels.includes(ch)) {{ el.remove(); chatEls.delete(ch); }}
  }}

  area.textContent = '';
  if (channels.length === 0) {{
    area.className = 'video-area n1';
    const empty = document.createElement('div');
    empty.className = 'empty';
    empty.textContent = 'Add a Twitch channel above (up to 4 streams with tabbed 7TV chat).';
    area.appendChild(empty);
    renderChatTabs();
    syncUrl();
    return;
  }}

  if (!channels.includes(focusChannel)) focusChannel = channels[0];

  if (layout === 'focus' && channels.length > 1) {{
    area.className = 'video-area focus';
    const mainTile = ensureVideoTile(focusChannel, 0);
    mainTile.className = 'tile is-focus';
    area.appendChild(mainTile);
    const row = document.createElement('div');
    row.className = 'mini-row';
    channels.filter(c => c !== focusChannel).forEach((ch, idx) => {{
      const t = ensureVideoTile(ch, idx + 1);
      t.className = 'tile';
      row.appendChild(t);
    }});
    area.appendChild(row);
  }} else {{
    area.className = 'video-area n' + Math.min(4, channels.length);
    channels.forEach((ch, idx) => {{
      const t = ensureVideoTile(ch, idx);
      t.className = 'tile';
      area.appendChild(t);
    }});
  }}

  renderChatTabs();
  syncUrl();
}}

function addChannel(raw) {{
  const ch = sanitize(raw);
  if (!ch) return;
  if (channels.includes(ch)) {{
    activeChat = ch;
    renderChatTabs();
    return;
  }}
  if (channels.length >= 4) {{
    alert('Swarm Multistream supports up to 4 streams at once to keep RAM & GPU smooth.');
    return;
  }}
  channels.push(ch);
  activeChat = ch;
  rememberChannels([ch]);
  render();
  renderRecentChips();
}}

function removeChannel(ch) {{
  channels = channels.filter(c => c !== ch);
  render();
  renderRecentChips();
}}

function toggleChat() {{
  chatOpen = !chatOpen;
  document.getElementById('chatCol').className = 'chat-col' + (chatOpen ? '' : ' hidden');
  const rz = document.getElementById('chatResizer');
  if (rz) rz.className = 'resizer' + (chatOpen ? '' : ' hidden');
  document.getElementById('chatToggleBtn').className = 'btn' + (chatOpen ? ' active' : '');
}}

document.getElementById('addForm').onsubmit = (e) => {{
  e.preventDefault();
  const inp = document.getElementById('addInput');
  addChannel(inp.value);
  inp.value = '';
}};
document.getElementById('layoutGridBtn').onclick = () => {{ layout = 'grid'; render(); }};
document.getElementById('layoutFocusBtn').onclick = () => {{ layout = 'focus'; render(); }};
document.getElementById('chatToggleBtn').onclick = toggleChat;

const RECENT_KEY = 'swarm_multi_recent_v1';
function loadRecent() {{
  try {{ return JSON.parse(localStorage.getItem(RECENT_KEY) || '[]'); }} catch (_) {{ return []; }}
}}
function saveRecent(list) {{
  try {{ localStorage.setItem(RECENT_KEY, JSON.stringify(list.slice(0, 12))); }} catch (_) {{}}
}}
function rememberChannels(list) {{
  let rec = loadRecent();
  for (const ch of list) {{
    rec = [ch, ...rec.filter(x => x !== ch)];
  }}
  saveRecent(rec);
}}
function renderRecentChips() {{
  const box = document.getElementById('recentChips');
  if (!box) return;
  box.textContent = '';
  const rec = loadRecent().filter(ch => !channels.includes(ch)).slice(0, 8);
  for (const ch of rec) {{
    const b = document.createElement('button');
    b.className = 'rchip';
    b.textContent = '+ ' + ch;
    b.title = 'Add ' + ch + ' to Multistream';
    b.onclick = () => addChannel(ch);
    box.appendChild(b);
  }}
}}

// Draggable chat width (persisted in localStorage)
const chatCol = document.getElementById('chatCol');
const chatResizer = document.getElementById('chatResizer');
try {{
  const savedW = parseInt(localStorage.getItem('swarm_multi_chat_w') || '340', 10);
  if (savedW >= 260 && savedW <= 620) chatCol.style.width = savedW + 'px';
}} catch (_) {{}}
if (chatResizer) {{
  chatResizer.addEventListener('pointerdown', (e) => {{
    e.preventDefault();
    chatResizer.classList.add('dragging');
    document.body.classList.add('resizing');
    chatResizer.setPointerCapture(e.pointerId);
    const onMove = (ev) => {{
      const w = Math.max(260, Math.min(620, window.innerWidth - ev.clientX));
      chatCol.style.width = w + 'px';
    }};
    const onUp = () => {{
      chatResizer.classList.remove('dragging');
      document.body.classList.remove('resizing');
      chatResizer.removeEventListener('pointermove', onMove);
      chatResizer.removeEventListener('pointerup', onUp);
      chatResizer.removeEventListener('pointercancel', onUp);
      try {{ localStorage.setItem('swarm_multi_chat_w', String(parseInt(chatCol.style.width, 10) || 340)); }} catch (_) {{}}
    }};
    chatResizer.addEventListener('pointermove', onMove);
    chatResizer.addEventListener('pointerup', onUp);
    chatResizer.addEventListener('pointercancel', onUp);
  }});
}}

rememberChannels(channels);
render();
renderRecentChips();
if (channels.length <= 1) {{ setTimeout(() => {{ const inp = document.getElementById('addInput'); if (inp) inp.focus(); }}, 80); }}
</script>
</body>
</html>
"#,
    )
}
