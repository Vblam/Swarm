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
  .theme-bg-layer {{
    position: fixed; inset: 0; z-index: 0; pointer-events: none;
    background-size: cover; background-position: center; background-repeat: no-repeat;
    will-change: transform; transform: translateZ(0); contain: strict;
    display: none;
  }}
  .theme-bg-scrim {{
    position: fixed; inset: 0; z-index: 1; pointer-events: none;
    display: none;
  }}
  body.theme-custom .tabs-row,
  body.theme-custom .nav-row,
  body.theme-custom .bm-row {{
    position: relative; z-index: 2;
    background: transparent !important;
  }}
  body.theme-custom .overlay-wrap {{
    position: relative; z-index: 20;
  }}
  body.theme-custom .tab.active {{
    background: linear-gradient(180deg, rgba(255,255,255,0.12), var(--bar) 90%);
    box-shadow: inset 0 2px 0 var(--kick);
  }}
  body.theme-custom .addr-input:focus {{
    border-color: var(--accent);
    box-shadow: 0 0 0 2px rgba(145,70,255,0.28);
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
    contain: layout style;
  }}
  .tabs-row::-webkit-scrollbar {{ display: none; }}
  .tab {{
    height: 32px; min-width: 120px; max-width: 230px; flex: 0 1 190px;
    display: flex; align-items: center; gap: 7px; padding: 0 6px 0 10px;
    border-radius: 10px 10px 0 0; background: var(--tab);
    border: 1px solid transparent; border-bottom: none;
    color: var(--muted); cursor: pointer; transition: background .12s;
    contain: layout style;
  }}
  .tab:hover {{ background: rgba(255,255,255,0.08); color: var(--text); }}
  .tab.active {{
    background: var(--bar); color: var(--text);
    border-color: var(--border);
  }}
  .tab.sleeping {{
  opacity: 0.56;
}}
.tab.sleeping:hover {{
  opacity: 0.88;
}}
.addr-mini-btn {{
  border: none; background: transparent; color: var(--muted); cursor: pointer;
  font-size: 11.5px; padding: 2px 6px; border-radius: 6px; flex-shrink: 0;
}}
.addr-mini-btn:hover {{ background: rgba(145,70,255,0.22); color: #fff; }}
.zoom-pill {{
  display: none; border: 1px solid rgba(145,70,255,0.45); background: rgba(145,70,255,0.16);
  color: #d8b4fe; cursor: pointer; font-size: 10.5px; font-weight: 700;
  padding: 1px 6px; border-radius: 999px; flex-shrink: 0; margin-right: 4px;
}}
.zoom-pill.show {{ display: inline-flex; align-items: center; }}
.dl-item-name.clickable {{ cursor: pointer; }}
.dl-item-name.clickable:hover {{ text-decoration: underline; color: #c4b5fd; }}
.btn.gm-on {{
  border-color: rgba(34,197,94,0.85);
  color: #86efac;
  background: rgba(34,197,94,0.16);
}}
.tab.pinned {{
    min-width: 40px; max-width: 44px; flex: 0 0 42px;
    padding: 0; justify-content: center; gap: 0;
  }}
  .tab.pinned .tab-title, .tab.pinned .tab-mini.close {{ display: none; }}
  .tab.drag-over {{ box-shadow: inset 2px 0 0 #53fc18; }}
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
    will-change: transform, opacity;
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
    will-change: transform, opacity;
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
    contain: layout style;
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
  .dl-pop-list {{ display: flex; flex-direction: column; gap: 8px; max-height: 210px; overflow-y: auto; contain: layout style; }}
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
    will-change: transform, opacity;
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
  .btn.hud-pill {{
    font-size: 11px; font-weight: 700; padding: 0 8px; gap: 4px;
    border-color: rgba(145,70,255,0.35); background: rgba(145,70,255,0.1); color: #ddd6fe;
  }}
  .btn.hud-pill.ram-warn {{ border-color: rgba(245,158,11,0.55); color: #fde68a; }}
  .btn.hud-pill.ram-hot {{ border-color: rgba(239,68,68,0.6); color: #fecaca; }}
  .speed-section {{ margin-top: 10px; padding-top: 8px; border-top: 1px solid rgba(255,255,255,0.08); }}
  .speed-presets {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; margin-top: 6px; }}
  .speed-chip {{
    padding: 4px 0; border-radius: 7px; border: 1px solid var(--border);
    background: rgba(255,255,255,0.04); color: var(--muted); font-size: 11px; cursor: pointer;
  }}
  .speed-chip:hover, .speed-chip.active {{ color: #fff; border-color: #53fc18; background: rgba(83,252,24,0.14); }}
  .cmd-pop {{
    pointer-events: auto; display: none; width: min(560px, 92%); margin: 8px auto 0;
    background: #100d1d; border: 1px solid rgba(145,70,255,0.55); border-radius: 13px;
    box-shadow: 0 18px 46px rgba(0,0,0,0.78), 0 0 24px rgba(145,70,255,0.22);
    padding: 8px; color: var(--text);
  }}
  .cmd-pop.show {{ display: block; }}
  .cmd-input {{
    width: 100%; padding: 8px 11px; border-radius: 9px;
    border: 1px solid rgba(255,255,255,0.12); background: rgba(0,0,0,0.38);
    color: var(--text); font-size: 13px; outline: none; user-select: text;
  }}
  .cmd-input:focus {{ border-color: #53fc18; }}
  .cmd-list {{ margin-top: 6px; max-height: 225px; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; }}
  .cmd-row {{
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 6px 10px; border-radius: 8px; cursor: pointer; font-size: 12.5px;
  }}
  .cmd-row:hover, .cmd-row.sel {{ background: rgba(145,70,255,0.22); }}
  .cmd-kind {{ font-size: 10px; color: #b7ff9a; background: rgba(83,252,24,0.14); padding: 1px 6px; border-radius: 999px; }}
  .tab-menu {{
    pointer-events: auto; display: none; position: fixed; z-index: 1200;
    min-width: 168px; background: #100d1d; border: 1px solid rgba(145,70,255,0.5);
    border-radius: 10px; box-shadow: 0 12px 32px rgba(0,0,0,0.75); padding: 4px;
  }}
  .tab-menu.show {{ display: block; }}
  .tab-menu button {{
    width: 100%; text-align: left; padding: 6px 10px; border-radius: 7px; border: none;
    background: transparent; color: var(--text); font-size: 12px; cursor: pointer;
  }}
  .tab-menu button:hover {{ background: rgba(145,70,255,0.25); }}
</style>
</head>
<body>
  <div class="theme-bg-layer" id="themeBgLayer"></div>
  <div class="theme-bg-scrim" id="themeBgScrim"></div>
  <div class="tabs-row" id="tabsRow">
    <button class="new-tab-btn" id="newTabBtn" title="New Tab (Ctrl+T)">+</button>
  </div>
  <div class="nav-row">
    <button class="btn" id="backBtn" title="Back (Alt+Left)">←</button>
    <button class="btn" id="fwdBtn" title="Forward (Alt+Right)">→</button>
    <button class="btn" id="reloadBtn" title="Reload (Ctrl+R)">↻</button>
    <button class="btn" id="homeBtn" title="Swarm Juicer Home (xqcL)"><img class="home-avatar" src="http://127.0.0.1:{port}/assets/logo.png?token={token}" alt="xQc"></button>
    <form class="addr-form" id="addrForm" style="display:flex;align-items:center;">
      <input class="addr-input" id="addrInput" type="text" placeholder="Search the web, chat... or enter a URL" autocomplete="off" spellcheck="false" style="flex:1;min-width:0;">
      <button class="zoom-pill" id="zoomPill" type="button" title="Reset zoom to 100% (Ctrl+0)">100%</button>
      <button class="addr-mini-btn" id="copyUrlBtn" type="button" title="Copy clean URL (strips tracking params)">📋</button>
    </form>
    <button class="btn" id="pipBtn" title="Picture-in-Picture (Alt+P)">⧉</button>
    <button class="btn" id="multiBtn" title="Add Twitch stream (Multistream with 7TV)" style="display:none;color:#c4b5fd;border-color:rgba(145,70,255,0.55);font-weight:700;">+</button>
    <button class="btn" id="volBtn" title="Volume Booster (0-300%)">🔊</button>
    <button class="btn" id="darkBtn" title="Force Dark Mode for this site (Ctrl+Shift+D)">🌙</button>
    <button class="btn" id="bmBtn" title="Bookmark current tab (Ctrl+D)">★</button>
    <button class="btn dl-btn" id="dlBtn" title="Downloads"><span id="dlLabel">↓</span><span class="dl-bar-track"><span class="dl-bar-fill" id="dlBarFill"></span></span></button>
    <button class="btn" id="gameModeBtn" title="Game Mode: hibernate background tabs for 16GB gaming">🎮</button>
    <button class="btn hud-pill" id="ramPill" title="Live Swarm RAM (click to trim memory)">⚡ -- MB</button>
    <button class="btn shield-on" id="shieldBtn" title="Toggle Swarm Shields (ads blocked this session)">🛡 ON</button>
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
      <div class="speed-section">
        <div class="vol-head"><strong>Video Speed</strong><span id="speedVal">1.0x</span></div>
        <div class="speed-presets">
          <button class="speed-chip" data-s="0.5">0.5x</button>
          <button class="speed-chip" data-s="1">1x</button>
          <button class="speed-chip" data-s="1.25">1.25x</button>
          <button class="speed-chip" data-s="1.5">1.5x</button>
          <button class="speed-chip" data-s="2">2x</button>
          <button class="speed-chip" data-s="2.5">2.5x</button>
          <button class="speed-chip" data-s="3">3x</button>
          <button class="speed-chip" data-s="4">4x</button>
        </div>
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
        <div style="display:flex;gap:4px;">
          <button class="dl-mini-btn" id="dlPopClear" title="Clear finished downloads">Clear</button>
          <button class="dl-mini-btn" id="dlPopAll">All downloads →</button>
        </div>
      </div>
    </div>
    <div class="cmd-pop" id="cmdPop">
      <input class="cmd-input" id="cmdInput" type="text" placeholder="Jump to tab, bookmark, xQc stream, or action... (Ctrl+K)" autocomplete="off" spellcheck="false" />
      <div class="cmd-list" id="cmdList"></div>
    </div>
    <div class="tab-menu" id="tabMenu">
      <button id="tmReload">↻ Reload Tab</button>
      <button id="tmCopyUrl">📋 Copy Clean URL</button>
      <button id="tmPin">📌 Pin / Unpin Tab</button>
      <button id="tmDup">⧉ Duplicate Tab</button>
      <button id="tmMute">🔇 Mute / Unmute</button>
      <button id="tmMuteOthers">🔕 Mute Other Tabs</button>
      <button id="tmSleep">💤 Sleep Tab (0 MB)</button>
      <button id="tmReopen">↩ Reopen Closed Tab</button>
      <button id="tmCloseOthers">✕ Close Other Tabs</button>
      <button id="tmClose">× Close Tab</button>
    </div>
  </div>

<script>
const API = "http://127.0.0.1:{port}";
const TOKEN = "{token}";

let activeTabId = 0;
let lastActiveUrl = "";
let lastTabsSig = "";
let lastBmSig = "";

let uiSoundsCfg = {{ enabled: false, volume: 35, pack: 'soft', tab_open: true, tab_close: true, tab_switch: true, click: true, typing: true }};
let sfxCtx = null;
let sfxNoise = null;
function getSfxCtx() {{
  const Ctx = window.AudioContext || window.webkitAudioContext;
  if (!Ctx) return null;
  if (!sfxCtx) sfxCtx = new Ctx();
  if (sfxCtx.state === 'suspended') sfxCtx.resume();
  if (!sfxNoise) {{
    const len = Math.floor(sfxCtx.sampleRate * 0.05);
    sfxNoise = sfxCtx.createBuffer(1, len, sfxCtx.sampleRate);
    const ch = sfxNoise.getChannelData(0);
    for (let i = 0; i < len; i++) ch[i] = (Math.random() * 2 - 1) * Math.exp(-i / (len * 0.28));
  }}
  return sfxCtx;
}}
function playSfx(kind, extraKey) {{
  if (!uiSoundsCfg || !uiSoundsCfg.enabled) return;
  if (kind === 'open' && !uiSoundsCfg.tab_open) return;
  if (kind === 'close' && !uiSoundsCfg.tab_close) return;
  if (kind === 'switch' && !uiSoundsCfg.tab_switch) return;
  if (kind === 'click' && !uiSoundsCfg.click) return;
  if (kind === 'type' && !uiSoundsCfg.typing) return;
  try {{
    const c = getSfxCtx();
    if (!c) return;
    const vol = Math.max(0.005, Math.min(1, (uiSoundsCfg.volume ?? 35) / 100)) * 0.24;
    const pack = uiSoundsCfg.pack || 'soft';
    const now = c.currentTime;
    const jitter = 0.93 + Math.random() * 0.14;

    if (kind === 'type') {{
      const isBig = extraKey === 'Enter' || extraKey === ' ';
      if (pack === 'juicer' || pack === 'mechanical') {{
        const src = c.createBufferSource();
        src.buffer = sfxNoise;
        const flt = c.createBiquadFilter();
        flt.type = 'bandpass';
        flt.frequency.setValueAtTime((pack === 'juicer' ? (isBig ? 1400 : 2400) : (isBig ? 1800 : 3200)) * jitter, now);
        flt.Q.setValueAtTime(1.8, now);
        const ng = c.createGain();
        ng.gain.setValueAtTime(vol * (isBig ? 1.15 : 0.85), now);
        ng.gain.exponentialRampToValueAtTime(0.0001, now + (isBig ? 0.038 : 0.024));
        src.connect(flt); flt.connect(ng); ng.connect(c.destination);
        src.start(now);
      }}
      const osc = c.createOscillator();
      const g = c.createGain();
      osc.type = pack === 'cyber' ? 'sawtooth' : pack === 'juicer' && isBig ? 'triangle' : 'sine';
      const f0 = pack === 'glass' ? 1040 : pack === 'cyber' ? 520 : pack === 'juicer' ? (isBig ? 155 : 235) : 280;
      const f1 = pack === 'glass' ? 840 : pack === 'cyber' ? 380 : pack === 'juicer' ? (isBig ? 58 : 88) : 110;
      osc.frequency.setValueAtTime(f0 * jitter, now);
      osc.frequency.exponentialRampToValueAtTime(f1 * jitter, now + (isBig ? 0.065 : 0.032));
      g.gain.setValueAtTime(vol * (pack === 'juicer' && isBig ? 1.15 : 0.55), now);
      g.gain.exponentialRampToValueAtTime(0.0001, now + (isBig ? 0.072 : 0.036));
      osc.connect(g); g.connect(c.destination);
      osc.start(now); osc.stop(now + 0.076);
      return;
    }}

    // xQc / Juicer YouTube-edit inspired pack (Vine boom thump, pop blip, slide drop, snappy ding)
    if (pack === 'juicer') {{
      if (kind === 'open') {{
        // Mini punchy Vine-boom sub-bass thump + crisp edit pop
        const sub = c.createOscillator();
        const sg = c.createGain();
        sub.type = 'sine';
        sub.frequency.setValueAtTime(135, now);
        sub.frequency.exponentialRampToValueAtTime(38, now + 0.16);
        sg.gain.setValueAtTime(vol * 1.45, now);
        sg.gain.exponentialRampToValueAtTime(0.0001, now + 0.19);
        sub.connect(sg); sg.connect(c.destination);
        sub.start(now); sub.stop(now + 0.20);
        const pop = c.createOscillator();
        const pg = c.createGain();
        pop.type = 'triangle';
        pop.frequency.setValueAtTime(520, now);
        pop.frequency.exponentialRampToValueAtTime(860, now + 0.055);
        pg.gain.setValueAtTime(vol * 0.55, now);
        pg.gain.exponentialRampToValueAtTime(0.0001, now + 0.065);
        pop.connect(pg); pg.connect(c.destination);
        pop.start(now); pop.stop(now + 0.07);
        return;
      }} else if (kind === 'close') {{
        // Comedic downward slide-drop ("bruh" / desk-slam drop)
        const o = c.createOscillator();
        const g = c.createGain();
        o.type = 'triangle';
        o.frequency.setValueAtTime(340, now);
        o.frequency.exponentialRampToValueAtTime(68, now + 0.13);
        g.gain.setValueAtTime(vol * 1.1, now);
        g.gain.exponentialRampToValueAtTime(0.0001, now + 0.15);
        o.connect(g); g.connect(c.destination);
        o.start(now); o.stop(now + 0.16);
        return;
      }} else if (kind === 'switch') {{
        // Snappy YouTube-edit bubble pop
        const o = c.createOscillator();
        const g = c.createGain();
        o.type = 'sine';
        o.frequency.setValueAtTime(420 * jitter, now);
        o.frequency.exponentialRampToValueAtTime(980 * jitter, now + 0.048);
        g.gain.setValueAtTime(vol * 0.85, now);
        g.gain.exponentialRampToValueAtTime(0.0001, now + 0.058);
        o.connect(g); g.connect(c.destination);
        o.start(now); o.stop(now + 0.062);
        return;
      }} else {{
        // Bright 2-note highlight ding-click
        const o = c.createOscillator();
        const g = c.createGain();
        o.type = 'triangle';
        o.frequency.setValueAtTime(760, now);
        o.frequency.setValueAtTime(1120, now + 0.028);
        g.gain.setValueAtTime(vol * 0.72, now);
        g.gain.exponentialRampToValueAtTime(0.0001, now + 0.075);
        o.connect(g); g.connect(c.destination);
        o.start(now); o.stop(now + 0.08);
        return;
      }}
    }}

    const osc = c.createOscillator();
    const gain = c.createGain();
    osc.type = pack === 'mechanical' ? 'square' : pack === 'cyber' ? 'sawtooth' : pack === 'glass' ? 'sine' : 'triangle';
    const map = {{
      soft:       {{ open: [420, 620, 0.075], close: [480, 290, 0.07], switch: [520, 590, 0.045], click: [460, 500, 0.035] }},
      mechanical: {{ open: [340, 210, 0.035], close: [260, 140, 0.04], switch: [390, 250, 0.025], click: [320, 190, 0.022] }},
      glass:      {{ open: [880, 1280, 0.09], close: [920, 620, 0.08], switch: [1040, 1180, 0.055], click: [960, 1080, 0.04] }},
      cyber:      {{ open: [440, 880, 0.08],  close: [640, 240, 0.08], switch: [540, 720, 0.05],  click: [500, 640, 0.04] }},
    }};
    const [f0, f1, dur] = (map[pack] || map.soft)[kind] || [460, 540, 0.04];
    osc.frequency.setValueAtTime(f0, now);
    osc.frequency.exponentialRampToValueAtTime(f1, now + dur * 0.8);
    gain.gain.setValueAtTime(vol, now);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + dur);
    osc.connect(gain); gain.connect(c.destination);
    osc.start(now); osc.stop(now + dur + 0.01);
  }} catch (_) {{}}
}}

let draggedTabId = 0;
let tabMenuTarget = null;
let latestTabsCache = [];
let latestBookmarksCache = [];
let cmdItems = [];
let cmdIdx = 0;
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
  if (u.startsWith(`http://127.0.0.1:{port}/multi`)) {{
    try {{
      const parsed = new URL(u);
      const c = (parsed.searchParams.get('c') || '').replace(/%2[cC]/g, ',');
      return c ? `swarm://multi?c=${{c}}` : "swarm://multi";
    }} catch (_) {{ return "swarm://multi"; }}
  }}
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
      img.decoding = 'async';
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

let lastThemeSig = "";
let lastShieldSig = "";
let lastRamSig = "";
let lastGmSig = "";
let lastZoomVal = -1;
let lastVolUiSig = "";
let lastActiveDls = 0;
let lastUpdSig = "";
const tabNodeMap = new Map();

function renderTabs(data) {{
  activeTabId = data.active_id || 0;
  const tabs = data.tabs || [];

  const th = data.theme || 'juicer';
  const ct = data.custom_theme || {{}};
  const themeSig = JSON.stringify([th, ct]);
  if (themeSig !== lastThemeSig) {{
    lastThemeSig = themeSig;
    const bgLayer = document.getElementById('themeBgLayer');
    const bgScrim = document.getElementById('themeBgScrim');
    document.body.classList.toggle('theme-juicer', th === 'juicer');
    document.body.classList.toggle('theme-custom', th === 'custom');
    if (th === 'custom') {{
      document.documentElement.style.setProperty('--accent', ct.accent || '#9146ff');
      document.documentElement.style.setProperty('--kick', ct.accent2 || '#53fc18');
      document.documentElement.style.setProperty('--bar', ct.bar || '#100d1d');
      document.documentElement.style.setProperty('--bg', ct.bg || '#07060d');
      document.documentElement.style.setProperty('--text', ct.text || '#f3f4f6');
      const rawBg = ct.bg_url === 'local'
        ? `${{API}}/assets/theme_bg?token=${{encodeURIComponent(TOKEN)}}&v=${{ct.bg_version || 0}}`
        : (ct.bg_url || '');
      const bgSrc = rawBg.replace(/["'()\\]/g, '');
      if (bgLayer && bgScrim && bgSrc) {{
        const nextBg = `url("${{bgSrc}}")`;
        if (bgLayer.dataset.src !== nextBg) {{
          bgLayer.style.backgroundImage = nextBg;
          bgLayer.dataset.src = nextBg;
        }}
        bgLayer.style.filter = ct.bg_blur > 0 ? `blur(${{ct.bg_blur}}px)` : 'none';
        bgLayer.style.display = 'block';
        const op = Math.min(100, Math.max(0, ct.bg_opacity ?? 40)) / 100;
        bgScrim.style.background = `rgba(7,6,13,${{op.toFixed(2)}})`;
        bgScrim.style.display = 'block';
      }} else if (bgLayer && bgScrim) {{
        bgLayer.style.display = 'none';
        bgLayer.dataset.src = '';
        bgScrim.style.display = 'none';
      }}
    }} else {{
      if (bgLayer && bgScrim) {{
        bgLayer.style.display = 'none';
        bgLayer.dataset.src = '';
        bgScrim.style.display = 'none';
      }}
      document.documentElement.style.setProperty('--kick', '#53fc18');
      document.documentElement.style.setProperty('--text', '#f3f4f6');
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
    }}
  }}

  latestTabsCache = tabs;
  latestBookmarksCache = data.bookmarks || [];
  const sig = JSON.stringify([activeTabId, tabs.map(t => [t.id, t.title, t.url, t.muted, !!t.has_audio, !!t.pinned, !!t.sleeping])]);
  if (sig !== lastTabsSig) {{
    lastTabsSig = sig;
    const row = document.getElementById('tabsRow');
    const newBtn = document.getElementById('newTabBtn');
    const aliveIds = new Set();

    tabs.forEach(t => {{
      aliveIds.add(t.id);
      let entry = tabNodeMap.get(t.id);
      if (!entry) {{
        const el = document.createElement('div');
        el.draggable = true;
        el.ondragstart = (e) => {{ draggedTabId = entry.tab.id; e.dataTransfer.effectAllowed = 'move'; }};
        el.ondragover = (e) => {{ e.preventDefault(); el.classList.add('drag-over'); }};
        el.ondragleave = () => el.classList.remove('drag-over');
        el.ondrop = (e) => {{
          e.preventDefault();
          el.classList.remove('drag-over');
          if (draggedTabId && draggedTabId !== entry.tab.id) {{
            api('POST', '/api/tabs/reorder', {{ from_id: draggedTabId, to_id: entry.tab.id }}).then(refresh);
          }}
          draggedTabId = 0;
        }};
        el.oncontextmenu = (e) => {{
          e.preventDefault();
          openTabMenu(entry.tab, e.clientX, e.clientY);
        }};
        el.onclick = () => {{ playSfx('switch'); api('POST', '/api/tabs/switch', {{ id: entry.tab.id }}).then(refresh); }};
        el.onmousedown = (e) => {{
          if (e.button === 1) {{
            e.preventDefault();
            e.stopPropagation();
          }}
        }};
        el.onauxclick = (e) => {{
          if (e.button === 1) {{
            e.preventDefault();
            e.stopPropagation();
            const tid = entry.tab.id;
            if (window.__swarmClosingTabs && window.__swarmClosingTabs.has(tid)) return;
            if (!window.__swarmClosingTabs) window.__swarmClosingTabs = new Set();
            window.__swarmClosingTabs.add(tid);
            setTimeout(() => window.__swarmClosingTabs && window.__swarmClosingTabs.delete(tid), 1200);
            playSfx('close'); api('POST', '/api/tabs/close', {{ id: tid }}).then(refresh);
          }}
        }};

        const dot = document.createElement('span');
        dot.className = 'tab-dot';

        const title = document.createElement('span');
        title.className = 'tab-title';

        const mute = document.createElement('button');
        mute.className = 'tab-mini';
        mute.style.display = 'none';
        mute.onclick = (e) => {{
          e.stopPropagation();
          api('POST', '/api/tabs/mute', {{ id: entry.tab.id }}).then(refresh);
        }};

        const close = document.createElement('button');
        close.className = 'tab-mini close';
        close.textContent = '×';
        close.title = 'Close tab (Ctrl+W)';
        close.onclick = (e) => {{
          e.stopPropagation();
          playSfx('close'); api('POST', '/api/tabs/close', {{ id: entry.tab.id }}).then(refresh);
        }};

        el.append(dot, title, mute, close);
        entry = {{ el, iconEl: dot, favUrl: '', titleEl: title, muteEl: mute, tab: t }};
        tabNodeMap.set(t.id, entry);
      }}

      entry.tab = t;
      entry.el.className = 'tab' + (t.id === activeTabId ? ' active' : '') + (t.pinned ? ' pinned' : '') + (t.sleeping ? ' sleeping' : '');
      entry.el.title = (t.sleeping ? '💤 Sleeping (0 MB) — ' : '') + (t.pinned ? '📌 ' : '') + (t.title || t.url);

      const fav = faviconFor(t.url) || '';
      if (fav !== entry.favUrl) {{
        entry.favUrl = fav;
        if (fav) {{
          const img = document.createElement('img');
          img.className = 'tab-fav';
          img.decoding = 'async';
          img.src = fav;
          img.onerror = () => {{
            if (entry.favUrl === fav) {{
              const dot = document.createElement('span');
              dot.className = 'tab-dot';
              if (entry.iconEl.parentNode) entry.iconEl.replaceWith(dot);
              entry.iconEl = dot;
            }}
          }};
          entry.iconEl.replaceWith(img);
          entry.iconEl = img;
        }} else if (entry.iconEl.tagName !== 'SPAN') {{
          const dot = document.createElement('span');
          dot.className = 'tab-dot';
          entry.iconEl.replaceWith(dot);
          entry.iconEl = dot;
        }}
      }}

      const nextTitle = (t.sleeping ? '💤 ' : '') + (t.title || 'New Tab');
      if (entry.titleEl.textContent !== nextTitle) {{
        entry.titleEl.textContent = nextTitle;
      }}

      if (t.has_audio || t.muted) {{
        entry.muteEl.style.display = 'flex';
        entry.muteEl.className = 'tab-mini' + (t.muted ? ' muted' : '');
        entry.muteEl.textContent = t.muted ? '🔇' : '🔊';
        entry.muteEl.title = t.muted ? 'Unmute tab' : 'Mute tab';
      }} else {{
        entry.muteEl.style.display = 'none';
      }}

      row.insertBefore(entry.el, newBtn);
    }});

    for (const [id, entry] of tabNodeMap.entries()) {{
      if (!aliveIds.has(id)) {{
        entry.el.remove();
        tabNodeMap.delete(id);
      }}
    }}
  }}

  const active = tabs.find(t => t.id === activeTabId);
  const input = document.getElementById('addrInput');
  if (active) {{
    if (typeof updateMultiBtn === 'function') updateMultiBtn(active.url || '');
    const shown = displayUrl(active.url);
    if (document.activeElement !== input && shown !== lastActiveUrl) {{
      lastActiveUrl = shown;
      input.value = shown === 'swarm://newtab' ? '' : shown;
    }}
    document.getElementById('loadBar').classList.toggle('active', !!active.is_loading);
    document.getElementById('backBtn').classList.toggle('dim', !active.can_go_back);
    document.getElementById('fwdBtn').classList.toggle('dim', !active.can_go_forward);
  }}

  const on = !!data.shields_enabled;
  const blocked = data.ads_blocked || 0;
  const shieldSig = `${{on ? 1 : 0}}:${{blocked}}`;
  if (shieldSig !== lastShieldSig) {{
    lastShieldSig = shieldSig;
    const shieldBtn = document.getElementById('shieldBtn');
    shieldBtn.textContent = on ? (blocked > 0 ? `🛡 ${{blocked}}` : '🛡 ON') : '🛡 OFF';
    shieldBtn.className = 'btn ' + (on ? 'shield-on' : 'shield-off');
  }}

  const z = data.active_zoom || 100;
  if (z !== lastZoomVal) {{
    lastZoomVal = z;
    const zoomPill = document.getElementById('zoomPill');
    if (zoomPill) {{
      zoomPill.textContent = `${{z}}%`;
      zoomPill.classList.toggle('show', z !== 100);
    }}
  }}

  const gmOn = !!data.game_mode;
  const sc = data.sleeping_count || 0;
  const gmSig = `${{gmOn ? 1 : 0}}:${{sc}}`;
  if (gmSig !== lastGmSig) {{
    lastGmSig = gmSig;
    const gmBtn = document.getElementById('gameModeBtn');
    if (gmBtn) {{
      gmBtn.className = 'btn' + (gmOn ? ' gm-on' : '');
      gmBtn.title = gmOn
        ? `Game Mode ON (${{sc}} sleeping tab${{sc === 1 ? '' : 's'}} · 2m auto-sleep)`
        : `Game Mode: hibernate background tabs (${{sc}} sleeping)`;
    }}
  }}

  if (data.ui_sounds) uiSoundsCfg = data.ui_sounds;
  const ramMb = data.ram_mb || 0;
  const ramSig = String(ramMb);
  if (ramSig !== lastRamSig) {{
    lastRamSig = ramSig;
    const ramPill = document.getElementById('ramPill');
    ramPill.textContent = ramMb > 0 ? `⚡ ${{ramMb}} MB` : '⚡ GPU';
    ramPill.className = 'btn hud-pill' + (ramMb > 1800 ? ' ram-hot' : (ramMb > 1100 ? ' ram-warn' : ''));
  }}

  const dlBtn = document.getElementById('dlBtn');
  const dlLabel = document.getElementById('dlLabel');
  const dlBarFill = document.getElementById('dlBarFill');
  const activeDls = data.active_downloads || 0;
  lastActiveDls = activeDls;
  const dlProg = typeof data.download_progress === 'number' ? data.download_progress : -1;
  const dlDone = data.download_done_count || 0;

  if (lastDlDoneCount >= 0 && dlDone > lastDlDoneCount && activeDls === 0) {{
    dlBtn.classList.add('dl-done');
    dlLabel.textContent = '✓';
    if (dlDoneTimer) clearTimeout(dlDoneTimer);
    dlDoneTimer = setTimeout(() => {{
      dlBtn.classList.remove('dl-done');
      if (lastActiveDls === 0) dlLabel.textContent = '↓';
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

  const updSig = `${{data.has_update ? 1 : 0}}:${{data.update_version || ''}}`;
  if (updSig !== lastUpdSig) {{
    lastUpdSig = updSig;
    const updBtn = document.getElementById('updBtn');
    if (data.has_update) {{
      updBtn.style.display = 'inline-flex';
      updBtn.textContent = data.update_version ? `v${{data.update_version}}` : 'Update';
    }} else {{
      updBtn.style.display = 'none';
    }}
  }}

  const darkBtn = document.getElementById('darkBtn');
  darkBtn.classList.toggle('active-accent', !!data.active_dark);

  const vol = typeof data.active_volume === 'number' ? data.active_volume : 100;
  const spd = typeof data.active_speed === 'number' ? data.active_speed : 1.0;
  const volUiSig = `${{vol}}:${{spd}}`;
  if (volUiSig !== lastVolUiSig) {{
    lastVolUiSig = volUiSig;
    const volBtn = document.getElementById('volBtn');
    if (spd !== 1.0) {{
      volBtn.textContent = `⚡ ${{spd}}x`;
    }} else {{
      volBtn.textContent = vol > 100 ? `🔊 ${{vol}}%` : (vol === 0 ? '🔇' : '🔊');
    }}
    volBtn.classList.toggle('active-accent', vol > 100 || spd !== 1.0);
    document.getElementById('speedVal').textContent = `${{spd}}x`;
    document.querySelectorAll('.speed-chip').forEach(ch => {{
      ch.classList.toggle('active', Math.abs(Number(ch.dataset.s) - spd) < 0.01);
    }});
  }}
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

document.getElementById('newTabBtn').onclick = () => {{ playSfx('open'); api('POST', '/api/tabs/new', {{}}).then(refresh); }};
document.getElementById('tabsRow').ondblclick = (e) => {{ if (e.target.id === 'tabsRow') api('POST', '/api/tabs/new', {{}}).then(refresh); }};
document.getElementById('pipBtn').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'pip' }});
function twitchChannelFromUrl(u) {{
  try {{
    const parsed = new URL(u);
    if (!parsed.hostname.includes('twitch.tv')) return '';
    const seg = (parsed.pathname || '').split('/').filter(Boolean)[0] || '';
    const bad = ['directory', 'videos', 'following', 'browse', 'settings', 'subscriptions', 'inventory', 'wallet', 'downloads', 'jobs', 'p', 'embed', 'popout'];
    if (!seg || bad.includes(seg.toLowerCase())) return '';
    return seg.toLowerCase().replace(/[^a-z0-9_]/g, '').slice(0, 32);
  }} catch (_) {{ return ''; }}
}}
let lastActiveUrlForMulti = '';
function updateMultiBtn(url) {{
  lastActiveUrlForMulti = url || '';
  const mb = document.getElementById('multiBtn');
  if (!mb) return;
  const ch = twitchChannelFromUrl(url || '');
  mb.style.display = ch ? 'inline-flex' : 'none';
  if (ch) mb.title = 'Multistream: add another stream next to ' + ch;
}}
document.getElementById('multiBtn').onclick = () => {{
  const cur = twitchChannelFromUrl(lastActiveUrlForMulti);
  const target = 'http://127.0.0.1:{port}/multi?token={token}' + (cur ? ('&c=' + encodeURIComponent(cur)) : '');
  api('POST', '/api/tabs/new', {{ url: target, activate: true }});
}};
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
    name.className = 'dl-item-name' + (d.complete ? ' clickable' : '');
    name.textContent = d.filename || d.url;
    name.title = d.complete ? 'Click to open file: ' + (d.filename || d.url) : (d.filename || d.url);
    if (d.complete && d.full_path) {{
      name.onclick = () => api('POST', '/api/downloads/open_file', {{ path: d.full_path }});
    }}
    const actions = document.createElement('div');
    actions.style.cssText = 'display:flex;gap:4px;flex-shrink:0;';
    if (isActive) {{
      const ppBtn = document.createElement('button');
      ppBtn.className = 'dl-mini-btn';
      ppBtn.textContent = d.paused ? '▶' : '⏸';
      ppBtn.title = d.paused ? 'Resume download' : 'Pause download';
      ppBtn.onclick = () => api('POST', '/api/downloads/control', {{ id: d.id, action: d.paused ? 'resume' : 'pause' }}).then(refresh);
      actions.appendChild(ppBtn);

      if (d.stalled) {{
        const retryBtn = document.createElement('button');
        retryBtn.className = 'dl-mini-btn';
        retryBtn.textContent = '↻';
        retryBtn.title = 'Restart stalled download';
        retryBtn.onclick = () => api('POST', '/api/downloads/control', {{ id: d.id, action: 'retry' }}).then(refresh);
        actions.appendChild(retryBtn);
      }}

      const cancelBtn = document.createElement('button');
      cancelBtn.className = 'dl-mini-btn';
      cancelBtn.textContent = '✕';
      cancelBtn.title = 'Cancel download';
      cancelBtn.onclick = () => api('POST', '/api/downloads/control', {{ id: d.id, action: 'cancel' }}).then(refresh);
      actions.appendChild(cancelBtn);
    }} else if (d.canceled && d.url) {{
      const retryBtn = document.createElement('button');
      retryBtn.className = 'dl-mini-btn';
      retryBtn.textContent = '↻';
      retryBtn.title = 'Retry download';
      retryBtn.onclick = () => api('POST', '/api/downloads/control', {{ id: d.id, action: 'retry' }}).then(refresh);
      actions.appendChild(retryBtn);
    }}

    const openBtn = document.createElement('button');
    openBtn.className = 'dl-mini-btn';
    openBtn.textContent = '📁';
    openBtn.title = 'Show in folder';
    openBtn.onclick = () => api('POST', '/api/downloads/open_folder', {{ path: d.full_path }});
    actions.appendChild(openBtn);
    top.append(name, actions);

    const meta = document.createElement('div');
    meta.className = 'dl-item-meta' + (d.complete ? ' done' : '');
    const sz = d.total_bytes > 0 && isActive
      ? `${{fmtDlBytes(d.received_bytes)}} / ${{fmtDlBytes(d.total_bytes)}}`
      : fmtDlBytes(d.received_bytes > 0 ? d.received_bytes : d.total_bytes);
    let st;
    if (d.complete) st = 'Done ✓';
    else if (d.canceled) st = 'Canceled';
    else if (d.paused) st = `Paused · ${{d.percent >= 0 ? d.percent + '%' : ''}}`;
    else if (d.stalled) st = `Stalled · ${{d.percent >= 0 ? d.percent + '%' : ''}}`;
    else {{
      const spd = d.speed_bps > 0 ? ` · ${{fmtDlBytes(d.speed_bps)}}/s` : '';
      st = (d.percent >= 0 ? `${{d.percent}}%` : 'Downloading...') + spd;
    }}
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
  document.getElementById('cmdPop').classList.remove('show');
  document.getElementById('tabMenu').classList.remove('show');
  renderDlPop(items);
  const pop = document.getElementById('dlPop');
  const btn = document.getElementById('dlBtn');
  if (btn) {{
    const br = btn.getBoundingClientRect();
    const popW = 330;
    const left = Math.max(8, Math.min(window.innerWidth - popW - 8, Math.round(br.right - popW)));
    pop.style.right = 'auto';
    pop.style.left = left + 'px';
  }}
  pop.classList.add('show');
  const h = Math.min(310, Math.max(130, (items ? items.length : 1) * 68 + 86));
  setOverlay(h, pop);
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
document.getElementById('dlPopClear').onclick = () => api('POST', '/api/downloads/clear', {{}}).then(refresh);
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

let overlayRafId = 0;

function setOverlay(extraPx, targetEl) {{
  const px = Math.max(0, Math.min(340, Math.round(extraPx || 0)));
  overlayOpen = px;
  if (overlayRafId) {{
    cancelAnimationFrame(overlayRafId);
    overlayRafId = 0;
  }}
  if (px <= 0) {{
    api('POST', '/api/chrome/overlay', {{ extra_height: 0 }}).catch(() => {{}});
    return;
  }}
  overlayRafId = requestAnimationFrame(() => {{
    overlayRafId = 0;
    const el = targetEl || ['dlPop', 'volPop', 'tabMenu', 'cmdPop', 'suggestBox']
      .map(id => document.getElementById(id))
      .find(node => node && node.classList.contains('show'));
    let rect = null;
    if (el) {{
      const r = el.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      if (r.width > 10 && r.height > 10) {{
        rect = {{
          x: Math.round(r.left * dpr),
          y: Math.round(r.top * dpr),
          w: Math.round(r.width * dpr),
          h: Math.round(r.height * dpr)
        }};
      }}
    }}
    api('POST', '/api/chrome/overlay', {{ extra_height: px, rect }}).catch(() => {{}});
  }});
}}

function closeOverlays() {{
  document.getElementById('suggestBox').classList.remove('show');
  document.getElementById('volPop').classList.remove('show');
  document.getElementById('dlPop').classList.remove('show');
  document.getElementById('cmdPop').classList.remove('show');
  document.getElementById('tabMenu').classList.remove('show');
  dlPopManual = false;
  suggestions = [];
  sugIdx = -1;
  setOverlay(0);
}}

function renderSuggestions() {{
  const box = document.getElementById('suggestBox');
  if (!suggestions.length) {{
    box.classList.remove('show');
    if (!document.getElementById('volPop').classList.contains('show') && !document.getElementById('dlPop').classList.contains('show') && !document.getElementById('cmdPop').classList.contains('show')) setOverlay(0);
    return;
  }}
  box.innerHTML = '';
  suggestions.forEach((s, i) => {{
    const row = document.createElement('div');
    row.className = 'sug-row' + (i === sugIdx ? ' sel' : '');
    const fav = faviconFor(s.url);
    if (fav) {{
      const img = document.createElement('img');
      img.decoding = 'async';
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
  setOverlay(suggestions.length * 32 + 18, box);
}}

let sugTimer = null;
let sugSeq = 0;
const addrEl = document.getElementById('addrInput');
addrEl.addEventListener('input', () => {{
  const q = addrEl.value.trim();
  clearTimeout(sugTimer);
  const mySeq = ++sugSeq;
  if (!q) {{
    suggestions = [];
    sugIdx = -1;
    renderSuggestions();
    return;
  }}
  sugTimer = setTimeout(async () => {{
    try {{
      const r = await api('POST', '/api/suggest', {{ q }});
      if (mySeq !== sugSeq) return;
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
    const sugBox = document.getElementById('suggestBox');
    if (sugBox.classList.contains('show')) {{
      sugBox.classList.remove('show');
      suggestions = [];
      sugIdx = -1;
      const anyOther = ['volPop', 'dlPop', 'cmdPop', 'tabMenu'].some(id => document.getElementById(id).classList.contains('show'));
      if (!anyOther) setOverlay(0);
    }}
  }}, 120);
}});

document.getElementById('darkBtn').onclick = () => api('POST', '/api/tabs/dark_mode', {{}}).then(refresh);

document.getElementById('volBtn').onclick = (e) => {{
  e.stopPropagation();
  const pop = document.getElementById('volPop');
  const open = !pop.classList.contains('show');
  document.getElementById('suggestBox').classList.remove('show');
  document.getElementById('dlPop').classList.remove('show');
  document.getElementById('cmdPop').classList.remove('show');
  document.getElementById('tabMenu').classList.remove('show');
  if (open) {{
    const btn = document.getElementById('volBtn');
    if (btn) {{
      const br = btn.getBoundingClientRect();
      const popW = 260;
      const left = Math.max(8, Math.min(window.innerWidth - popW - 8, Math.round(br.right - popW)));
      pop.style.right = 'auto';
      pop.style.left = left + 'px';
    }}
  }}
  pop.classList.toggle('show', open);
  setOverlay(open ? 215 : 0, open ? pop : null);
}};

const volSlider = document.getElementById('volSlider');
let volTimer = null;
let pendingVol = null;
const flushVol = () => {{
  volTimer = null;
  if (pendingVol === null) return;
  const pct = pendingVol;
  pendingVol = null;
  api('POST', '/api/tabs/volume', {{ percent: pct }}).catch(() => {{}});
}};
const applyVol = (v, immediate) => {{
  const pct = Math.max(0, Math.min(300, Number(v) || 100));
  volSlider.value = pct;
  document.getElementById('volVal').textContent = `${{pct}}%`;
  pendingVol = pct;
  if (immediate) {{
    if (volTimer) {{ clearTimeout(volTimer); volTimer = null; }}
    flushVol();
    setTimeout(refresh, 100);
  }} else if (!volTimer) {{
    volTimer = setTimeout(flushVol, 45);
  }}
}};
volSlider.oninput = () => applyVol(volSlider.value, false);
volSlider.onchange = () => applyVol(volSlider.value, true);
document.querySelectorAll('.vol-chip').forEach(btn => {{
  btn.onclick = () => applyVol(btn.dataset.v, true);
}});

document.addEventListener('click', (e) => {{
  const pop = document.getElementById('volPop');
  const dlPop = document.getElementById('dlPop');
  const cmdPop = document.getElementById('cmdPop');
  const tabMenu = document.getElementById('tabMenu');
  const sugBox = document.getElementById('suggestBox');
  const insideAny =
    (pop.classList.contains('show') && (pop.contains(e.target) || e.target.id === 'volBtn')) ||
    (dlPop.classList.contains('show') && (dlPop.contains(e.target) || e.target.id === 'dlBtn' || e.target.closest('#dlBtn'))) ||
    (cmdPop.classList.contains('show') && cmdPop.contains(e.target)) ||
    (tabMenu.classList.contains('show') && tabMenu.contains(e.target)) ||
    (sugBox.classList.contains('show') && (sugBox.contains(e.target) || e.target.id === 'addrInput'));
  if (overlayOpen > 0 && !insideAny) {{
    closeOverlays();
  }}
}});

window.addEventListener('blur', () => {{
  if (overlayOpen > 0) closeOverlays();
}});


document.getElementById('addrInput').onfocus = function() {{
  this.select();
}};

document.getElementById('gameModeBtn').onclick = () => api('POST', '/api/game_mode').then(refresh);

document.getElementById('ramPill').onclick = async () => {{
  const pill = document.getElementById('ramPill');
  pill.style.borderColor = 'rgba(34,197,94,0.85)';
  pill.style.color = '#86efac';
  await api('POST', '/api/ram/trim');
  setTimeout(() => {{
    pill.style.borderColor = '';
    pill.style.color = '';
  }}, 700);
}};

document.querySelectorAll('.speed-chip').forEach(btn => {{
  btn.onclick = () => {{
    const rate = Number(btn.dataset.s);
    document.getElementById('speedVal').textContent = `${{rate}}x`;
    api('POST', '/api/tabs/speed', {{ rate }}).then(refresh);
  }};
}});

function openTabMenu(tab, x, y) {{
  closeOverlays();
  tabMenuTarget = tab;
  const menu = document.getElementById('tabMenu');
  document.getElementById('tmPin').textContent = tab.pinned ? '📌 Unpin Tab' : '📌 Pin Tab';
  document.getElementById('tmMute').textContent = tab.muted ? '🔊 Unmute Tab' : '🔇 Mute Tab';
  const sleepBtn = document.getElementById('tmSleep');
  sleepBtn.style.display = (tab.id === activeTabId || tab.sleeping) ? 'none' : 'block';
  menu.style.left = `${{Math.min(window.innerWidth - 196, Math.max(8, x))}}px`;
  menu.style.top = '34px';
  menu.classList.add('show');
  setOverlay(240, menu);
}}

function cleanTrackingUrl(raw) {{
  try {{
    const u = new URL(raw);
    const drop = ['fbclid', 'gclid', 'dclid', 'msclkid', 'mc_eid', 'ref_src', 'ref_url', 'igshid', 'si'];
    for (const k of [...u.searchParams.keys()]) {{
      if (k.toLowerCase().startsWith('utm_') || drop.includes(k.toLowerCase())) {{
        u.searchParams.delete(k);
      }}
    }}
    return u.toString();
  }} catch (_) {{
    return raw;
  }}
}}

async function copyCleanUrl(raw, flashBtn) {{
  if (!raw || raw.startsWith('swarm://')) return;
  const cleaned = cleanTrackingUrl(raw);
  try {{
    await navigator.clipboard.writeText(cleaned);
    if (flashBtn) {{
      const prev = flashBtn.textContent;
      flashBtn.textContent = '✓';
      flashBtn.style.color = '#86efac';
      setTimeout(() => {{
        flashBtn.textContent = prev;
        flashBtn.style.color = '';
      }}, 900);
    }}
  }} catch (_) {{}}
}}

document.getElementById('zoomPill').onclick = () => api('POST', '/api/tabs/nav', {{ action: 'zoom_reset' }}).then(refresh);
document.getElementById('copyUrlBtn').onclick = () => {{
  const active = latestTabsCache.find(t => t.id === activeTabId);
  if (active) copyCleanUrl(displayUrl(active.url), document.getElementById('copyUrlBtn'));
}};

document.getElementById('tmReload').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/reload', {{ id: tabMenuTarget.id }}); closeOverlays(); }};
document.getElementById('tmCopyUrl').onclick = () => {{ if (tabMenuTarget) copyCleanUrl(displayUrl(tabMenuTarget.url)); closeOverlays(); }};
document.getElementById('tmMuteOthers').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/mute_others', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};
document.getElementById('tmReopen').onclick = () => {{ api('POST', '/api/tabs/nav', {{ action: 'reopen_closed' }}).then(refresh); closeOverlays(); }};
document.getElementById('tmPin').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/pin', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};
document.getElementById('tmDup').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/duplicate', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};
document.getElementById('tmMute').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/mute', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};
document.getElementById('tmSleep').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/sleep', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};
document.getElementById('tmCloseOthers').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/close_others', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};
document.getElementById('tmClose').onclick = () => {{ if (tabMenuTarget) api('POST', '/api/tabs/close', {{ id: tabMenuTarget.id }}).then(refresh); closeOverlays(); }};

function buildCmdPool() {{
  const pool = [];
  latestTabsCache.forEach(t => pool.push({{ label: t.title || t.url, kind: 'Tab', run: () => api('POST', '/api/tabs/switch', {{ id: t.id }}) }}));
  latestBookmarksCache.forEach(b => pool.push({{ label: b.title || b.url, kind: 'Bookmark', run: () => api('POST', '/api/tabs/new', {{ url: b.url, activate: true }}) }}));
  pool.push(
    {{ label: 'Watch xQc on Twitch', kind: 'Juicer', run: () => api('POST', '/api/tabs/new', {{ url: 'https://www.twitch.tv/xqc', activate: true }}) }},
    {{ label: 'Watch xQc on Kick', kind: 'Juicer', run: () => api('POST', '/api/tabs/new', {{ url: 'https://kick.com/xqc', activate: true }}) }},
    {{ label: 'Toggle Force Dark Mode', kind: 'Action', run: () => api('POST', '/api/tabs/dark_mode', {{}}) }},
    {{ label: 'Toggle Swarm Shields', kind: 'Action', run: () => api('POST', '/api/adblock/toggle', {{}}) }},
    {{ label: 'Picture-in-Picture Video', kind: 'Action', run: () => api('POST', '/api/tabs/nav', {{ action: 'pip' }}) }},
    {{ label: 'Open Downloads', kind: 'Action', run: () => api('POST', '/api/tabs/nav', {{ action: 'downloads' }}) }},
    {{ label: 'Open History', kind: 'Action', run: () => api('POST', '/api/tabs/nav', {{ action: 'history' }}) }},
    {{ label: 'Open Settings', kind: 'Action', run: () => api('POST', '/api/tabs/nav', {{ action: 'settings' }}) }},
    {{ label: 'GPU Diagnostics (chrome://gpu)', kind: 'System', run: () => api('POST', '/api/tabs/new', {{ url: 'chrome://gpu', activate: true }}) }}
  );
  return pool;
}}

function renderCmdList() {{
  const q = document.getElementById('cmdInput').value.trim().toLowerCase();
  const pool = buildCmdPool();
  cmdItems = (q ? pool.filter(x => x.label.toLowerCase().includes(q) || x.kind.toLowerCase().includes(q)) : pool).slice(0, 8);
  if (cmdIdx >= cmdItems.length) cmdIdx = 0;
  const list = document.getElementById('cmdList');
  list.innerHTML = '';
  cmdItems.forEach((item, i) => {{
    const row = document.createElement('div');
    row.className = 'cmd-row' + (i === cmdIdx ? ' sel' : '');
    const lbl = document.createElement('span');
    lbl.textContent = item.label;
    lbl.style.overflow = 'hidden'; lbl.style.textOverflow = 'ellipsis'; lbl.style.whiteSpace = 'nowrap';
    const kd = document.createElement('span');
    kd.className = 'cmd-kind';
    kd.textContent = item.kind;
    row.append(lbl, kd);
    row.onclick = () => {{ closeOverlays(); item.run(); setTimeout(refresh, 120); }};
    list.appendChild(row);
  }});
  setOverlay(Math.min(315, cmdItems.length * 32 + 72), document.getElementById('cmdPop'));
}}

window.__swarmOpenCmd = () => {{
  closeOverlays();
  const pop = document.getElementById('cmdPop');
  const inp = document.getElementById('cmdInput');
  inp.value = '';
  cmdIdx = 0;
  pop.classList.add('show');
  renderCmdList();
  inp.focus();
}};

document.getElementById('cmdInput').addEventListener('input', () => {{ cmdIdx = 0; renderCmdList(); }});
document.getElementById('cmdInput').addEventListener('keydown', (e) => {{
  if (e.key === 'Escape') {{ e.preventDefault(); closeOverlays(); }}
  else if (e.key === 'ArrowDown') {{ e.preventDefault(); cmdIdx = (cmdIdx + 1) % Math.max(1, cmdItems.length); renderCmdList(); }}
  else if (e.key === 'ArrowUp') {{ e.preventDefault(); cmdIdx = (cmdIdx - 1 + Math.max(1, cmdItems.length)) % Math.max(1, cmdItems.length); renderCmdList(); }}
  else if (e.key === 'Enter' && cmdItems[cmdIdx]) {{ e.preventDefault(); const fn = cmdItems[cmdIdx].run; closeOverlays(); fn(); setTimeout(refresh, 120); }}
}});

document.addEventListener('click', (e) => {{ if (e.target && e.target.closest && e.target.closest('.btn, .hud-pill, .bm-chip')) playSfx('click'); }}, true);
document.addEventListener('keydown', (e) => {{
  if (!e.repeat && !e.ctrlKey && !e.altKey && !e.metaKey && (e.key.length === 1 || e.key === 'Backspace' || e.key === 'Enter')) {{
    const t = e.target;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA')) playSfx('type', e.key);
  }}
  if (e.key === 'Escape') closeOverlays();
}});

let __swarmPingTimer = null;
window.__swarmPing = () => {{
  if (document.hidden || __swarmPingTimer) return;
  __swarmPingTimer = setTimeout(() => {{
    __swarmPingTimer = null;
    if (!document.hidden) refresh();
  }}, 16);
}};
refresh();
setInterval(() => {{
  if (!document.hidden) refresh();
}}, 8000);
document.addEventListener('visibilitychange', () => {{
  if (!document.hidden) refresh();
}});
</script>
</body>
</html>
"#
    )
}
