(() => {
  if (!location.hostname.includes("youtube.com")) return;

  // Opt-in strictly per tab: normal YouTube tabs stay 100% untouched.
  const hasHash = location.hash.includes("swarm-music");
  if (hasHash) {
    try { sessionStorage.setItem("swarm_music_mode", "1"); } catch {}
  }
  let inMusicMode = hasHash;
  if (!inMusicMode) {
    try { inMusicMode = sessionStorage.getItem("swarm_music_mode") === "1"; } catch {}
  }
  if (!inMusicMode) return;

  if (window.__SWARM_MUSIC_TAB_INIT__) return;
  window.__SWARM_MUSIC_TAB_INIT__ = true;

  const MUSIC_HOME_URL = "https://www.youtube.com/channel/UC-9-kyTW8ZkZNDHQJ6FgpwQ#swarm-music";

  const THEMES = {
    juicer:  { name: "Juicer",  bg: "#090612", surface: "#0e091c", card: "#160f2b", accent: "#a855f7", accent2: "#84ff00", text: "#f4f2ff", muted: "#9c91b8" },
    indigo:  { name: "Indigo",  bg: "#070b18", surface: "#0b1124", card: "#131d38", accent: "#6366f1", accent2: "#38bdf8", text: "#f1f5f9", muted: "#94a3b8" },
    crimson: { name: "Crimson", bg: "#12060a", surface: "#18090f", card: "#240e16", accent: "#ef4444", accent2: "#fb7185", text: "#fff1f2", muted: "#c49aa2" },
    emerald: { name: "Emerald", bg: "#06120e", surface: "#091913", card: "#10281f", accent: "#10b981", accent2: "#34d399", text: "#ecfdf5", muted: "#8bb8a8" },
    amber:   { name: "Amber",   bg: "#120c05", surface: "#191107", card: "#271b0c", accent: "#f59e0b", accent2: "#fbbf24", text: "#fffbeb", muted: "#c4ad8a" },
    oled:    { name: "OLED",    bg: "#000000", surface: "#070709", card: "#111115", accent: "#a855f7", accent2: "#e879f9", text: "#fafafa", muted: "#8e8e98" },
  };

  const VIBES = [
    { key: "foryou", label: "✦ For You", queries: ["trending music official audio", "best new rap electronic hits", "viral music mix 2026", "late night hip hop vibes", "indie electronic mix"] },
    { key: "hype", label: "⚡ Hype", queries: ["phonk drift gym banger", "high energy trap rap workout", "hard drill rap mix", "electronic rave bass drop", "hype gaming montage music"] },
    { key: "chill", label: "🌙 Chill", queries: ["late night chill rnb audio", "smooth lo-fi hip hop beats", "dreamy indie chill vibes", "neo soul relaxing playlist", "midnight drive chill music"] },
    { key: "focus", label: "🎧 Focus", queries: ["synthwave coding focus mix", "deep house melodic instrumental", "ambient electronic flow state", "chill instrumental hip hop", "cyberpunk darksynth background"] },
    { key: "throwback", label: "📼 Throwback", queries: ["2010s hip hop classics", "2000s rap bangers mix", "classic pop throwback hits", "90s hip hop golden era", "2000s alt rock anthems"] },
    { key: "random", label: "🎲 Random", queries: ["underrated indie banger audio", "afrobeats summer vibes", "japanese city pop classic", "uk garage dance track", "latin reggaeton hits", "funk soul groove classic"] },
  ];
  const DJ_SUFFIXES = ["official audio", "mix", "radio", "type vibe", "best songs", "similar artists", "playlist"];

  const getStore = (k, def) => {
    try { const v = localStorage.getItem(k); return v ? JSON.parse(v) : def; } catch { return def; }
  };
  const setStore = (k, v) => {
    try { localStorage.setItem(k, JSON.stringify(v)); } catch {}
  };

  // Pure DOM helper — ZERO innerHTML so YouTube's Trusted Types CSP never blocks Swarm Music UI.
  function el(tag, attrs, children) {
    const node = document.createElement(tag);
    if (attrs) {
      for (const [k, v] of Object.entries(attrs)) {
        if (k === "text") node.textContent = v;
        else if (k === "class") node.className = v;
        else if (k === "style") node.setAttribute("style", v);
        else if (k === "onclick") node.onclick = v;
        else if (k === "oninput") node.oninput = v;
        else if (k === "onkeydown") node.onkeydown = v;
        else node.setAttribute(k, v);
      }
    }
    if (children) {
      for (const ch of children) {
        if (ch) node.appendChild(typeof ch === "string" ? document.createTextNode(ch) : ch);
      }
    }
    return node;
  }

  let currentTheme = getStore("swarm_music_theme", "juicer");
  let showVideo = getStore("swarm_music_show_video", false);
  let savedVolume = getStore("swarm_music_volume", 1);
  let currentVibe = getStore("swarm_music_vibe", "foryou");
  let lastDjArtist = getStore("swarm_music_last_dj_artist", "");
  let djAutoplayStarted = 0;
  let lastStyleKey = "";
  let lastTrackId = "";
  let lastTrackTitle = "";
  let lastTrackArtist = "";
  let lastTrackStart = 0;
  let lastVideoTime = 0;
  let userSeeking = false;
  let uiBuilt = false;

  const refs = {};

  function formatTime(sec) {
    if (!Number.isFinite(sec) || sec < 0) return "0:00";
    const s = Math.floor(sec);
    const m = Math.floor(s / 60);
    const r = s % 60;
    return m + ":" + (r < 10 ? "0" : "") + r;
  }

  function applyTheme(key, force) {
    if (!THEMES[key]) key = "juicer";
    currentTheme = key;
    setStore("swarm_music_theme", key);

    const isWatch = location.pathname === "/watch";
    const styleKey = `${key}|${isWatch ? 1 : 0}|${showVideo ? 1 : 0}`;
    if (!force && styleKey === lastStyleKey) return;
    lastStyleKey = styleKey;

    const t = THEMES[key];
    let style = document.getElementById("swarm-music-style");
    if (!style) {
      style = document.createElement("style");
      style.id = "swarm-music-style";
      (document.head || document.documentElement).appendChild(style);
    }

    style.textContent = `
      html, body, ytd-app, #page-manager, ytd-browse, ytd-search, ytd-watch-flexy, #columns.ytd-watch-flexy {
        background-color: ${t.bg} !important;
        color: ${t.text} !important;
      }
      ytd-app {
        margin-left: 214px !important;
        padding-bottom: 84px !important;
        width: calc(100vw - 214px) !important;
        box-sizing: border-box !important;
      }
      ytd-masthead, #masthead-container.ytd-app {
        left: 214px !important;
        width: calc(100vw - 214px) !important;
        background: ${t.surface} !important;
        border-bottom: 1px solid rgba(255,255,255,0.07) !important;
      }
      ytd-masthead #start,
      ytd-masthead #voice-search-button,
      ytd-masthead ytd-notification-topbar-button-renderer,
      ytd-mini-guide-renderer,
      tp-yt-app-drawer,
      ytd-guide-renderer,
      #guide-button,
      #comments,
      #comment-teaser,
      #bottom-row.ytd-watch-metadata,
      #description.ytd-watch-metadata,
      ytd-merch-shelf-renderer,
      ytd-reel-shelf-renderer,
      ytd-rich-section-renderer {
        display: none !important;
      }
      #page-manager.ytd-app {
        margin-left: 0 !important;
        margin-top: 56px !important;
      }
      ${isWatch && !showVideo ? `
        #primary.ytd-watch-flexy #player {
          opacity: 0 !important;
          height: 1px !important;
          min-height: 1px !important;
          overflow: hidden !important;
          pointer-events: none !important;
        }
        #primary.ytd-watch-flexy #below { display: none !important; }
        #secondary.ytd-watch-flexy { width: 350px !important; min-width: 300px !important; }
      ` : ""}
      #swarm-m-sidebar {
        position: fixed; top: 0; left: 0; bottom: 76px; width: 214px;
        background: ${t.surface};
        border-right: 1px solid rgba(255,255,255,0.08);
        z-index: 2147483640;
        display: flex; flex-direction: column;
        padding: 16px 12px; box-sizing: border-box;
        font-family: "Segoe UI", system-ui, sans-serif;
        color: ${t.text}; user-select: none;
        overflow-y: auto;
      }
      #swarm-m-brand {
        display: flex; align-items: center; gap: 8px;
        padding: 2px 6px 14px 6px; font-weight: 800; font-size: 15.5px; letter-spacing: 0.3px;
      }
      .swm-dot {
        width: 10px; height: 10px; border-radius: 50%;
        background: ${t.accent2}; box-shadow: 0 0 10px ${t.accent2};
      }
      .swm-badge {
        margin-left: auto; font-size: 10px; font-weight: 700; color: ${t.accent};
        background: ${t.accent}22; border: 1px solid ${t.accent}55;
        padding: 1px 6px; border-radius: 999px;
      }
      .swm-nav {
        display: flex; align-items: center; gap: 9px; width: 100%;
        border: 1px solid transparent; border-radius: 10px;
        background: transparent; color: ${t.text};
        padding: 8px 11px; margin-bottom: 3px;
        font-size: 13px; font-weight: 600; text-align: left; cursor: pointer;
        transition: background .12s ease;
      }
      .swm-nav:hover { background: ${t.card}; }
      .swm-nav.dj {
        background: ${t.accent}24; border-color: ${t.accent}88; color: ${t.accent2};
      }
      .swm-nav.dj:hover { background: ${t.accent}; color: #fff; }
      .swm-section {
        margin-top: 12px; padding: 10px 6px 0 6px;
        border-top: 1px solid rgba(255,255,255,0.07);
      }
      .swm-label {
        font-size: 10.5px; font-weight: 700; letter-spacing: 0.6px;
        text-transform: uppercase; color: ${t.muted}; margin-bottom: 6px;
      }
      .swm-sp-input {
        width: 100%; box-sizing: border-box;
        padding: 7px 9px; border-radius: 8px;
        border: 1px solid rgba(255,255,255,0.12);
        background: rgba(0,0,0,0.32); color: ${t.text};
        font-size: 11.5px; outline: none;
      }
      .swm-sp-input:focus { border-color: ${t.accent}; }
      .swm-themes { display: flex; flex-wrap: wrap; gap: 5px; }
      .swm-tbtn {
        border: 1px solid rgba(255,255,255,0.12); background: ${t.card};
        color: ${t.muted}; border-radius: 999px;
        padding: 3px 8px; font-size: 10.5px; font-weight: 600; cursor: pointer;
      }
      .swm-tbtn.active { border-color: ${t.accent2}; color: ${t.accent2}; }
      .swm-foot { margin-top: auto; padding-top: 12px; }
      #swarm-m-exit {
        width: 100%; border: 1px solid rgba(255,255,255,0.14);
        border-radius: 9px; background: rgba(255,255,255,0.04);
        color: ${t.muted}; padding: 7px 10px; font-size: 11.5px; font-weight: 600;
        cursor: pointer;
      }
      #swarm-m-exit:hover { background: rgba(239,68,68,0.18); color: #fecaca; border-color: rgba(239,68,68,0.45); }
      #swarm-m-stage {
        display: ${isWatch && !showVideo ? "flex" : "none"};
        flex-direction: column; align-items: center; justify-content: center;
        padding: 40px 24px 24px 24px; text-align: center;
        font-family: "Segoe UI", system-ui, sans-serif;
      }
      #swarm-m-stage img {
        width: 300px; height: 300px; object-fit: cover; border-radius: 18px;
        box-shadow: 0 22px 60px rgba(0,0,0,0.65), 0 0 0 1px ${t.accent}55;
        margin-bottom: 18px; background: ${t.card};
      }
      #swarm-m-stage h2 {
        margin: 0 0 6px 0; font-size: 21px; max-width: 560px; color: ${t.text};
      }
      #swarm-m-stage p { margin: 0; font-size: 13.5px; color: ${t.muted}; }
      #swarm-m-player {
        position: fixed; left: 0; right: 0; bottom: 0; height: 76px;
        background: ${t.surface};
        border-top: 1px solid rgba(255,255,255,0.09);
        z-index: 2147483645;
        display: flex; align-items: center; justify-content: space-between;
        padding: 0 18px; box-sizing: border-box;
        font-family: "Segoe UI", system-ui, sans-serif;
        color: ${t.text}; user-select: none;
      }
      .swm-now { display: flex; align-items: center; gap: 11px; width: 28%; min-width: 190px; }
      #swm-art { width: 48px; height: 48px; border-radius: 8px; object-fit: cover; background: ${t.card}; flex-shrink: 0; }
      .swm-meta { overflow: hidden; }
      #swm-title { font-size: 13px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
      #swm-artist { font-size: 11.5px; color: ${t.muted}; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
      .swm-center { display: flex; flex-direction: column; align-items: center; gap: 5px; width: 42%; max-width: 520px; }
      .swm-btns { display: flex; align-items: center; gap: 12px; }
      .swm-ctrl {
        background: transparent; border: none; color: ${t.text};
        font-size: 15px; cursor: pointer; padding: 4px 8px; border-radius: 8px;
      }
      .swm-ctrl:hover { background: rgba(255,255,255,0.12); }
      #swm-play {
        width: 34px; height: 34px; border-radius: 50%; border: none;
        background: ${t.accent2}; color: #090612; font-size: 14px; font-weight: 800; cursor: pointer;
      }
      .swm-seek-row { display: flex; align-items: center; gap: 8px; width: 100%; font-size: 11px; color: ${t.muted}; }
      #swm-seek, #swm-vol { accent-color: ${t.accent2}; cursor: pointer; }
      #swm-seek { flex: 1; }
      .swm-right { display: flex; align-items: center; justify-content: flex-end; gap: 9px; width: 28%; min-width: 190px; }
      .swm-pill {
        border: 1px solid rgba(255,255,255,0.16); border-radius: 999px;
        padding: 4px 10px; font-size: 11px; font-weight: 600;
        background: ${t.card}; color: ${t.text}; cursor: pointer;
      }
      .swm-pill.active { border-color: ${t.accent2}; color: ${t.accent2}; }
      #swm-vol { width: 88px; }
    `;

    if (refs.themeBtns) {
      for (const [k, btn] of Object.entries(refs.themeBtns)) {
        btn.className = "swm-tbtn" + (k === key ? " active" : "");
      }
    }
    if (refs.vidBtn) {
      refs.vidBtn.textContent = showVideo ? "Video ON" : "Audio Only";
      refs.vidBtn.className = "swm-pill" + (showVideo ? " active" : "");
    }
  }

  function recordPlay(id, title, artist) {
    if (!id) return;
    const plays = getStore("swarm_music_plays", {});
    plays[id] = (plays[id] || 0) + 1;
    setStore("swarm_music_plays", plays);

    if (artist) {
      const artists = getStore("swarm_music_artists", {});
      artists[artist] = (artists[artist] || 0) + 1;
      setStore("swarm_music_artists", artists);
    }
    const recent = getStore("swarm_music_recent", []);
    const clean = recent.filter((x) => x.id !== id);
    clean.unshift({ id, title: title || "Track", artist: artist || "" });
    setStore("swarm_music_recent", clean.slice(0, 40));
  }

  function recordSkipIfEarly(id, artist, elapsedSec) {
    if (!id || elapsedSec > 20) return;
    const skips = getStore("swarm_music_skips", {});
    skips[id] = (skips[id] || 0) + 1;
    setStore("swarm_music_skips", skips);
    if (artist) {
      const artists = getStore("swarm_music_artists", {});
      artists[artist] = Math.max(0, (artists[artist] || 0) - 0.5);
      setStore("swarm_music_artists", artists);
    }
  }

  function getVibeObj(key) {
    return VIBES.find((v) => v.key === key) || VIBES[0];
  }

  function triggerDjX(forcedVibeKey) {
    const vibeKey = forcedVibeKey || currentVibe || "foryou";
    currentVibe = vibeKey;
    setStore("swarm_music_vibe", vibeKey);
    if (refs.vibeBtn) refs.vibeBtn.textContent = getVibeObj(vibeKey).label;

    const vibe = getVibeObj(vibeKey);
    let query = "";

    const useHistory = vibeKey === "foryou" && Math.random() < 0.6;
    if (useHistory) {
      const artists = getStore("swarm_music_artists", {});
      let ranked = Object.entries(artists)
        .filter(([, score]) => score > 0)
        .sort((a, b) => b[1] - a[1])
        .slice(0, 12);
      if (ranked.length > 1) {
        const filtered = ranked.filter(([name]) => name !== lastDjArtist);
        if (filtered.length > 0) ranked = filtered;
      }
      if (ranked.length > 0) {
        const pick = ranked[Math.floor(Math.random() * ranked.length)][0];
        lastDjArtist = pick;
        setStore("swarm_music_last_dj_artist", pick);
        const suffix = DJ_SUFFIXES[Math.floor(Math.random() * DJ_SUFFIXES.length)];
        query = `${pick} ${suffix}`;
      }
    }

    if (!query) {
      query = vibe.queries[Math.floor(Math.random() * vibe.queries.length)];
    }

    try {
      sessionStorage.setItem("swarm_dj_autoplay", "1");
      sessionStorage.setItem("swarm_dj_autoplay_ts", String(Date.now()));
    } catch {}
    djAutoplayStarted = Date.now();
    location.href = `https://www.youtube.com/results?search_query=${encodeURIComponent(query)}#swarm-music`;
  }

  function cycleVibe() {
    const idx = VIBES.findIndex((v) => v.key === currentVibe);
    const next = VIBES[(idx + 1) % VIBES.length];
    triggerDjX(next.key);
  }

  function tryDjAutoplay() {
    let flag = false;
    let ts = 0;
    try {
      flag = sessionStorage.getItem("swarm_dj_autoplay") === "1";
      ts = Number(sessionStorage.getItem("swarm_dj_autoplay_ts") || "0");
    } catch {}
    if (!flag) return;
    if (ts > 0 && Date.now() - ts > 15000) {
      try { sessionStorage.removeItem("swarm_dj_autoplay"); } catch {}
      return;
    }
    if (location.pathname === "/watch") {
      try { sessionStorage.removeItem("swarm_dj_autoplay"); } catch {}
      const v = document.querySelector("video");
      if (v && v.paused) v.play().catch(() => {});
      return;
    }
    if (location.pathname !== "/results") return;

    const links = Array.from(document.querySelectorAll("ytd-video-renderer a#video-title"))
      .filter((a) => {
        const href = a.getAttribute("href") || "";
        return href.includes("/watch?v=") && !href.includes("/shorts/");
      });
    if (links.length === 0) return;

    const recentIds = new Set(getStore("swarm_music_recent", []).slice(0, 12).map((x) => x.id));
    let candidates = links.slice(0, Math.min(12, links.length)).filter((a) => {
      const m = (a.getAttribute("href") || "").match(/[?&]v=([^&]+)/);
      return m && !recentIds.has(m[1]);
    });
    if (candidates.length === 0) candidates = links.slice(0, Math.min(10, links.length));

    const chosen = candidates[Math.floor(Math.random() * candidates.length)];
    const rawHref = chosen.getAttribute("href") || "";
    const match = rawHref.match(/[?&]v=([^&]+)/);
    try { sessionStorage.removeItem("swarm_dj_autoplay"); } catch {}
    if (match && match[1]) {
      location.href = `https://www.youtube.com/watch?v=${match[1]}#swarm-music`;
    } else {
      chosen.click();
    }
  }

  async function handleSpotifyPaste(raw) {
    const v = (raw || "").trim();
    if (!v) return;
    let url = v;
    if (v.startsWith("spotify:track:")) {
      url = "https://open.spotify.com/track/" + v.slice("spotify:track:".length).split(/[?&/]/)[0];
    } else if (v.startsWith("spotify:album:")) {
      url = "https://open.spotify.com/album/" + v.slice("spotify:album:".length).split(/[?&/]/)[0];
    } else if (v.startsWith("spotify:playlist:")) {
      url = "https://open.spotify.com/playlist/" + v.slice("spotify:playlist:".length).split(/[?&/]/)[0];
    }
    if (url.includes("open.spotify.com/")) {
      try {
        const res = await fetch(`https://open.spotify.com/oembed?url=${encodeURIComponent(url.split("?")[0])}`);
        if (res.ok) {
          const data = await res.json();
          const title = (data.title || "").trim();
          const author = (data.author_name || "").trim();
          const q = author && !title.toLowerCase().includes(author.toLowerCase())
            ? `${title} ${author} audio`
            : `${title} audio`;
          if (title) {
            location.href = `https://www.youtube.com/results?search_query=${encodeURIComponent(q)}#swarm-music`;
            return;
          }
        }
      } catch {}
    }
    location.href = `https://www.youtube.com/results?search_query=${encodeURIComponent(v)}#swarm-music`;
  }

  function exitMusicMode() {
    try { sessionStorage.removeItem("swarm_music_mode"); } catch {}
    const cleanUrl = location.href.replace(/#swarm-music/g, "");
    location.replace(cleanUrl);
  }

  function getVideoId() {
    if (location.pathname !== "/watch") return "";
    return new URLSearchParams(location.search).get("v") || "";
  }

  function getTrackMeta() {
    const vid = getVideoId();
    let title = "";
    let artist = "";
    const titleEl = document.querySelector("h1.ytd-watch-metadata yt-formatted-string, #title h1 yt-formatted-string");
    if (titleEl && titleEl.textContent) title = titleEl.textContent.trim();
    if (!title) title = document.title.replace(/\s*-\s*YouTube$/i, "").trim();
    const artistEl = document.querySelector("ytd-channel-name #text a, ytd-watch-metadata #channel-name a");
    if (artistEl && artistEl.textContent) artist = artistEl.textContent.trim();
    const art = vid ? `https://i.ytimg.com/vi/${vid}/hqdefault.jpg` : "";
    return { vid, title: title || "Swarm Music", artist: artist || (vid ? "YouTube Audio" : "Pick a track"), art };
  }

  function buildUi() {
    if (uiBuilt || !document.body) return;
    uiBuilt = true;

    const themeBtns = {};
    for (const [k, t] of Object.entries(THEMES)) {
      themeBtns[k] = el("button", {
        class: "swm-tbtn" + (k === currentTheme ? " active" : ""),
        text: t.name,
        onclick: () => applyTheme(k, true),
      });
    }
    refs.themeBtns = themeBtns;

    const spInput = el("input", {
      class: "swm-sp-input",
      type: "text",
      placeholder: "Paste Spotify link or search...",
      onkeydown: (e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          handleSpotifyPaste(spInput.value);
          spInput.value = "";
        }
      },
    });

    const sidebar = el("aside", { id: "swarm-m-sidebar" }, [
      el("div", { id: "swarm-m-brand" }, [
        el("span", { class: "swm-dot" }),
        el("span", { text: "Swarm Music" }),
        el("span", { class: "swm-badge", text: "MODE" }),
      ]),
      el("button", { class: "swm-nav", text: "⌂  Home", onclick: () => { location.href = MUSIC_HOME_URL; } }),
      el("button", { class: "swm-nav", text: "♪  Charts", onclick: () => { location.href = "https://www.youtube.com/results?search_query=top+music+hits+playlist#swarm-music"; } }),
      el("button", { class: "swm-nav", text: "♥  Liked Music", onclick: () => { location.href = "https://www.youtube.com/playlist?list=LL#swarm-music"; } }),
      el("button", { class: "swm-nav dj", text: "✦  DJ X (For You)", onclick: () => triggerDjX() }),
      el("div", { class: "swm-section" }, [
        el("div", { class: "swm-label", text: "Spotify Redirect" }),
        spInput,
      ]),
      el("div", { class: "swm-section" }, [
        el("div", { class: "swm-label", text: "Theme" }),
        el("div", { class: "swm-themes" }, Object.values(themeBtns)),
      ]),
      el("div", { class: "swm-foot" }, [
        el("button", { id: "swarm-m-exit", text: "Exit Music Mode", onclick: exitMusicMode }),
      ]),
    ]);

    refs.stageImg = el("img", { alt: "Cover Art" });
    refs.stageTitle = el("h2", { text: "Ready to play" });
    refs.stageArtist = el("p", { text: "Swarm Music Mode" });
    refs.stage = el("div", { id: "swarm-m-stage" }, [refs.stageImg, refs.stageTitle, refs.stageArtist]);

    refs.art = el("img", { id: "swm-art", alt: "" });
    refs.title = el("div", { id: "swm-title", text: "Swarm Music" });
    refs.artist = el("div", { id: "swm-artist", text: "Pick a track" });
    refs.cur = el("span", { text: "0:00" });
    refs.dur = el("span", { text: "0:00" });

    refs.playBtn = el("button", {
      id: "swm-play",
      text: "▶",
      onclick: () => {
        const v = document.querySelector("video");
        if (!v) return;
        if (v.paused) v.play().catch(() => {});
        else v.pause();
      },
    });

    refs.seek = el("input", {
      id: "swm-seek",
      type: "range",
      min: "0",
      max: "1000",
      value: "0",
      oninput: () => {
        userSeeking = true;
        const v = document.querySelector("video");
        if (v && Number.isFinite(v.duration) && v.duration > 0) {
          v.currentTime = (Number(refs.seek.value) / 1000) * v.duration;
        }
      },
    });
    refs.seek.onchange = () => { userSeeking = false; };

    refs.vol = el("input", {
      id: "swm-vol",
      type: "range",
      min: "0",
      max: "1",
      step: "0.02",
      value: String(savedVolume),
      oninput: () => {
        savedVolume = Number(refs.vol.value);
        setStore("swarm_music_volume", savedVolume);
        const v = document.querySelector("video");
        if (v) {
          v.volume = savedVolume;
          v.muted = savedVolume === 0;
        }
      },
    });

    refs.vidBtn = el("button", {
      class: "swm-pill" + (showVideo ? " active" : ""),
      text: showVideo ? "Video ON" : "Audio Only",
      onclick: () => {
        showVideo = !showVideo;
        setStore("swarm_music_show_video", showVideo);
        applyTheme(currentTheme, true);
      },
    });

    refs.vibeBtn = el("button", {
      class: "swm-pill active",
      title: "Switch music vibe & instantly play a fresh track",
      text: getVibeObj(currentVibe).label,
      onclick: cycleVibe,
    });

    const player = el("footer", { id: "swarm-m-player" }, [
      el("div", { class: "swm-now" }, [
        refs.art,
        el("div", { class: "swm-meta" }, [refs.title, refs.artist]),
      ]),
      el("div", { class: "swm-center" }, [
        el("div", { class: "swm-btns" }, [
          el("button", {
            class: "swm-ctrl",
            title: "Previous",
            text: "⏮",
            onclick: () => {
              const btn = document.querySelector(".ytp-prev-button");
              if (btn) btn.click();
              else history.back();
            },
          }),
          refs.playBtn,
          el("button", {
            class: "swm-ctrl",
            title: "Next",
            text: "⏭",
            onclick: () => {
              const vid = getVideoId();
              if (vid && lastTrackStart > 0) {
                recordSkipIfEarly(vid, lastTrackArtist, (Date.now() - lastTrackStart) / 1000);
              }
              const btn = document.querySelector(".ytp-next-button");
              if (btn) btn.click();
            },
          }),
        ]),
        el("div", { class: "swm-seek-row" }, [refs.cur, refs.seek, refs.dur]),
      ]),
      el("div", { class: "swm-right" }, [
        refs.vibeBtn,
        refs.vidBtn,
        el("button", {
          class: "swm-ctrl",
          title: "Mute / Unmute",
          text: "🔊",
          onclick: () => {
            const v = document.querySelector("video");
            if (!v) return;
            v.muted = !v.muted;
          },
        }),
        refs.vol,
      ]),
    ]);

    document.body.appendChild(sidebar);
    document.body.appendChild(player);
  }

  function mountStageIfNeeded() {
    if (!refs.stage) return;
    if (location.pathname === "/watch" && !showVideo) {
      const primary = document.querySelector("#primary.ytd-watch-flexy #primary-inner, #primary.ytd-watch-flexy");
      if (primary && refs.stage.parentNode !== primary) {
        primary.insertBefore(refs.stage, primary.firstChild);
      }
    }
  }

  function syncPlayer() {
    if (document.hidden) return;
    if (!uiBuilt) buildUi();
    applyTheme(currentTheme, false);
    mountStageIfNeeded();
    tryDjAutoplay();

    const meta = getTrackMeta();
    if (meta.vid && meta.vid !== lastTrackId) {
      if (lastTrackId && lastTrackStart > 0 && lastVideoTime < 20) {
        recordSkipIfEarly(lastTrackId, lastTrackArtist, lastVideoTime);
      }
      lastTrackId = meta.vid;
      lastTrackTitle = meta.title;
      lastTrackArtist = meta.artist;
      lastTrackStart = Date.now();
      lastVideoTime = 0;
      recordPlay(meta.vid, meta.title, meta.artist);
    }

    if (refs.title) refs.title.textContent = meta.title;
    if (refs.artist) refs.artist.textContent = meta.artist;
    if (meta.art) {
      if (refs.art && refs.art.getAttribute("src") !== meta.art) refs.art.setAttribute("src", meta.art);
      if (refs.stageImg && refs.stageImg.getAttribute("src") !== meta.art) refs.stageImg.setAttribute("src", meta.art);
    }
    if (refs.stageTitle) refs.stageTitle.textContent = meta.title;
    if (refs.stageArtist) refs.stageArtist.textContent = meta.artist;

    const v = document.querySelector("video");
    if (!v) return;

    if (Math.abs(v.volume - savedVolume) > 0.02 && !v.muted) {
      v.volume = savedVolume;
    }
    lastVideoTime = v.currentTime || 0;
    if (refs.playBtn) refs.playBtn.textContent = v.paused ? "▶" : "❚❚";
    if (refs.cur) refs.cur.textContent = formatTime(v.currentTime);
    if (refs.dur) refs.dur.textContent = formatTime(v.duration);
    if (refs.seek && !userSeeking && Number.isFinite(v.duration) && v.duration > 0) {
      refs.seek.value = String(Math.floor((v.currentTime / v.duration) * 1000));
    }
  }

  buildUi();
  applyTheme(currentTheme, true);
  syncPlayer();
  window.addEventListener("yt-navigate-finish", () => {
    lastStyleKey = "";
    syncPlayer();
  });
  setInterval(syncPlayer, 500);
})();
