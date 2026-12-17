use crate::settings::BrowserSettings;

fn search_base(engine: &str) -> &'static str {
    match engine {
        "google" => "https://www.google.com/search?q=",
        "brave" => "https://search.brave.com/search?q=",
        "startpage" => "https://www.startpage.com/do/search?q=",
        _ => "https://duckduckgo.com/?q=",
    }
}

/// Builds the JS injected via CEF's `on_load_end` to render a persistent
/// 42px Swarm navigation & address bar above every website.
pub fn build_topbar_script(
    port: u16,
    token: &str,
    home_url: &str,
    settings: &BrowserSettings,
    has_update: bool,
) -> String {
    let s_base = search_base(&settings.search_engine);
    let shields_on = if settings.enable_adblock { "true" } else { "false" };
    let upd_badge = if has_update { "inline-flex" } else { "none" };
    let home_js = serde_json::to_string(home_url).unwrap_or_else(|_| "\"about:blank\"".to_string());
    let token_js = serde_json::to_string(token).unwrap_or_else(|_| "\"\"".to_string());
    let search_js = serde_json::to_string(s_base).unwrap_or_else(|_| "\"https://duckduckgo.com/?q=\"".to_string());

    format!(
        r#"(() => {{
  if (window.top !== window.self) return;
  if (location.protocol === 'file:' || location.hostname === '127.0.0.1') return;
  if (document.getElementById('__swarm_topbar__')) return;

  const API = "http://127.0.0.1:{port}";
  const TOKEN = {token_js};
  const HOME = {home_js};
  const SEARCH = {search_js};
  let shieldsOn = {shields_on};

  const openHome = (tab) => {{
    window.location.href = tab ? `${{HOME}}#${{tab}}` : HOME;
  }};

  const applyOffset = () => {{
    if (document.documentElement) {{
      document.documentElement.style.setProperty('scroll-padding-top', '44px', 'important');
    }}
    if (document.body && !document.body.dataset.__swarmPadded) {{
      document.body.dataset.__swarmPadded = '1';
      const cur = parseFloat(getComputedStyle(document.body).marginTop || '0');
      document.body.style.setProperty('margin-top', (cur + 42) + 'px', 'important');
    }}
  }};

  const bar = document.createElement('div');
  bar.id = '__swarm_topbar__';
  bar.style.cssText = [
    'position:fixed',
    'top:0',
    'left:0',
    'right:0',
    'height:42px',
    'z-index:2147483647',
    'display:flex',
    'align-items:center',
    'gap:6px',
    'padding:0 10px',
    'background:#0d1017',
    'border-bottom:1px solid rgba(255,255,255,0.12)',
    'font-family:"Segoe UI",system-ui,-apple-system,sans-serif',
    'font-size:13px',
    'color:#f3f4f6',
    'box-sizing:border-box',
    'box-shadow:0 2px 10px rgba(0,0,0,0.35)'
  ].join(';');

  const btnStyle = 'background:rgba(255,255,255,0.06);border:1px solid rgba(255,255,255,0.10);color:#e5e7eb;height:28px;min-width:28px;padding:0 8px;border-radius:8px;cursor:pointer;display:inline-flex;align-items:center;justify-content:center;font-size:13px;line-height:1;user-select:none;';

  const mkBtn = (label, title, onClick) => {{
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = label;
    b.title = title;
    b.style.cssText = btnStyle;
    b.onmouseenter = () => {{ b.style.background = 'rgba(255,255,255,0.16)'; }};
    b.onmouseleave = () => {{ b.style.background = 'rgba(255,255,255,0.06)'; }};
    b.addEventListener('click', (e) => {{
      e.preventDefault();
      e.stopPropagation();
      onClick();
    }}, true);
    return b;
  }};

  const backBtn = mkBtn('←', 'Back', () => history.back());
  const fwdBtn = mkBtn('→', 'Forward', () => history.forward());
  const relBtn = mkBtn('↻', 'Reload', () => location.reload());
  const homeBtn = mkBtn('⌂', 'Swarm Home', () => openHome('home'));

  const form = document.createElement('form');
  form.style.cssText = 'flex:1;display:flex;align-items:center;margin:0 4px;';
  const input = document.createElement('input');
  input.type = 'text';
  input.value = location.href;
  input.placeholder = 'Search or type a URL...';
  input.style.cssText = 'width:100%;height:28px;padding:0 12px;border-radius:999px;border:1px solid rgba(255,255,255,0.14);background:rgba(255,255,255,0.07);color:#f9fafb;font-size:12.5px;outline:none;box-sizing:border-box;';

  const navigateInput = () => {{
    const raw = input.value.trim();
    if (!raw) return;
    if (/^https?:\/\//i.test(raw)) window.location.href = raw;
    else if (!raw.includes(' ') && raw.includes('.')) window.location.href = 'https://' + raw;
    else window.location.href = SEARCH + encodeURIComponent(raw);
  }};

  // Prevent site hotkeys (Twitch/YouTube Space, F, M, K, /) from hijacking typing
  ['keydown', 'keyup', 'keypress'].forEach(evt => {{
    input.addEventListener(evt, (e) => {{
      e.stopPropagation();
      if (evt === 'keydown' && e.key === 'Enter') {{
        e.preventDefault();
        navigateInput();
      }}
      if (evt === 'keydown' && e.key === 'Escape') {{
        input.value = location.href;
        input.blur();
      }}
    }}, true);
  }});
  input.onfocus = () => {{ input.style.borderColor = '#6366f1'; input.select(); }};
  input.onblur = () => {{ input.style.borderColor = 'rgba(255,255,255,0.14)'; }};
  form.onsubmit = (e) => {{
    e.preventDefault();
    e.stopPropagation();
    navigateInput();
  }};
  form.appendChild(input);

  const bmBtn = mkBtn('★', 'Bookmark this page', async () => {{
    try {{
      const r = await fetch(`${{API}}/api/bookmarks/add?token=${{encodeURIComponent(TOKEN)}}`, {{
        method: 'POST',
        headers: {{ 'Content-Type': 'application/json' }},
        body: JSON.stringify({{ title: document.title || location.hostname, url: location.href }})
      }});
      if (!r.ok) throw new Error('status');
      bmBtn.style.color = '#fbbf24';
      setTimeout(() => {{ bmBtn.style.color = '#e5e7eb'; }}, 1200);
    }} catch (_) {{
      // Site CSP blocked localhost fetch — open Swarm Bookmarks directly
      openHome('bookmarks');
    }}
  }});

  const shieldBtn = mkBtn(shieldsOn ? '🛡 ON' : '🛡 OFF', 'Toggle Swarm Shields', async () => {{
    try {{
      const r = await fetch(`${{API}}/api/adblock/toggle?token=${{encodeURIComponent(TOKEN)}}`, {{
        method: 'POST',
        headers: {{ 'Content-Type': 'application/json' }},
        body: '{{}}'
      }});
      if (!r.ok) throw new Error('status');
      const d = await r.json();
      shieldsOn = !!d.enabled;
      shieldBtn.textContent = shieldsOn ? '🛡 ON' : '🛡 OFF';
      shieldBtn.style.borderColor = shieldsOn ? 'rgba(34,197,94,0.55)' : 'rgba(239,68,68,0.55)';
    }} catch (_) {{
      // Site CSP blocked localhost fetch — open Swarm Shields directly
      openHome('shields');
    }}
  }});
  shieldBtn.style.borderColor = shieldsOn ? 'rgba(34,197,94,0.55)' : 'rgba(239,68,68,0.55)';

  const updBtn = mkBtn('Update', 'Update available — open Swarm Updates', () => openHome('updates'));
  updBtn.style.display = '{upd_badge}';
  updBtn.style.background = '#6366f1';
  updBtn.style.borderColor = '#818cf8';
  updBtn.style.color = '#fff';

  const setBtn = mkBtn('⚙', 'Swarm Settings', () => openHome('settings'));

  bar.append(backBtn, fwdBtn, relBtn, homeBtn, form, bmBtn, shieldBtn, updBtn, setBtn);
  document.documentElement.appendChild(bar);
  applyOffset();

  // Keep bar attached & URL synced for SPAs (Twitch / YouTube / X)
  let lastUrl = location.href;
  setInterval(() => {{
    if (!document.getElementById('__swarm_topbar__') && document.documentElement) {{
      document.documentElement.appendChild(bar);
    }}
    if (document.activeElement !== input && location.href !== lastUrl) {{
      lastUrl = location.href;
      input.value = lastUrl;
    }}
  }}, 700);
}})();"#
    )
}
