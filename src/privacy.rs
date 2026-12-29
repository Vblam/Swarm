use url::Url;

const TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "dclid",
    "yclid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "igsh",
    "si",
    "ref_src",
    "ref_url",
    "spm",
    "_ga",
    "_gl",
    "_hsenc",
    "_hsmi",
    "mkt_tok",
    "oly_anon_id",
    "oly_enc_id",
];

/// Strips common tracking query parameters from HTTP/HTTPS URLs.
pub fn strip_tracking_url(raw: &str) -> String {
    if !raw.starts_with("http://") && !raw.starts_with("https://") {
        return raw.to_string();
    }
    if !raw.contains('?') {
        return raw.to_string();
    }
    let Ok(mut parsed) = Url::parse(raw) else {
        return raw.to_string();
    };
    if parsed.query().is_none() {
        return raw.to_string();
    }
    let mut dropped = false;
    let mut kept: Vec<(String, String)> = Vec::new();
    for (k, v) in parsed.query_pairs() {
        let kb = k.as_bytes();
        let is_utm = kb.len() >= 4 && kb[..4].eq_ignore_ascii_case(b"utm_");
        let is_tracked = is_utm || TRACKING_PARAMS.iter().any(|p| p.eq_ignore_ascii_case(&k));
        if is_tracked {
            dropped = true;
        } else {
            kept.push((k.into_owned(), v.into_owned()));
        }
    }
    if !dropped {
        return raw.to_string();
    }
    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut pairs = parsed.query_pairs_mut();
        pairs.clear();
        for (k, v) in kept {
            pairs.append_pair(&k, &v);
        }
    }
    parsed.to_string()
}

pub const SPONSORBLOCK_SCRIPT: &str = r#"(() => {
  if (!location.hostname.includes('youtube.com')) return;
  let lastVid = null;
  let segments = [];
  let lastSkipAt = 0;

  const toast = (msg) => {
    let el = document.getElementById('__swarm_sb_toast');
    if (!el) {
      el = document.createElement('div');
      el.id = '__swarm_sb_toast';
      el.style.cssText = 'position:fixed;bottom:24px;right:24px;z-index:2147483647;background:rgba(15,18,26,0.92);color:#e2e8f0;border:1px solid rgba(129,140,248,0.55);border-radius:10px;padding:7px 12px;font:600 12px "Segoe UI",system-ui,sans-serif;box-shadow:0 8px 24px rgba(0,0,0,0.45);transition:opacity 180ms ease;pointer-events:none;';
      (document.body || document.documentElement).appendChild(el);
    }
    el.textContent = msg;
    el.style.opacity = '1';
    clearTimeout(el.__t);
    el.__t = setTimeout(() => { el.style.opacity = '0'; }, 2200);
  };

  let lastHref = '';
  let cachedVideo = null;

  const getVid = () => {
    try { return new URLSearchParams(location.search).get('v'); } catch (_) { return null; }
  };

  const loadSegments = async (vid) => {
    segments = [];
    if (!vid) return;
    try {
      const url = `https://sponsor.ajay.app/api/skipSegments?videoID=${encodeURIComponent(vid)}&categories=${encodeURIComponent('["sponsor","selfpromo","interaction","intro","outro"]')}`;
      const r = await fetch(url);
      if (!r.ok) return;
      const data = await r.json();
      if (Array.isArray(data)) {
        segments = data.filter(s => Array.isArray(s.segment) && s.segment.length === 2);
      }
    } catch (_) {}
  };

  const tick = () => {
    const href = location.href;
    if (href !== lastHref) {
      lastHref = href;
      const vid = getVid();
      if (vid !== lastVid) {
        lastVid = vid;
        loadSegments(vid);
      }
    }
    if (!lastVid || !segments.length) return;
    if (!cachedVideo || !cachedVideo.isConnected) {
      cachedVideo = document.querySelector('video');
    }
    const video = cachedVideo;
    if (!video || video.paused || !Number.isFinite(video.currentTime)) return;
    const t = video.currentTime;
    const now = Date.now();
    if (now - lastSkipAt < 900) return;
    for (const seg of segments) {
      const [start, end] = seg.segment;
      if (t >= start && t < end - 0.35) {
        video.currentTime = end;
        lastSkipAt = now;
        const cat = seg.category || 'sponsor';
        toast(`Skipped ${cat} (${Math.round(end - start)}s)`);
        break;
      }
    }
  };

  setInterval(() => { if (!document.hidden) tick(); }, 600);
  window.addEventListener('yt-navigate-finish', () => { lastHref = ''; lastVid = null; cachedVideo = null; tick(); });
})();"#;

pub const TWITCH_AUTOCLAIM_SCRIPT: &str = r#"(() => {
  if (!location.hostname.includes('twitch.tv')) return;
  let lastClick = 0;
  const tryClaim = () => {
    const now = Date.now();
    if (now - lastClick < 2500) return;
    const btn = document.querySelector(
      'button[aria-label="Claim Bonus"], .claimable-bonus__icon, button[aria-label*="Claim Bonus" i]'
    );
    if (btn) {
      const clickable = btn.closest('button') || btn;
      if (clickable && typeof clickable.click === 'function') {
        clickable.click();
        lastClick = now;
      }
    }
  };
  setInterval(() => { if (!document.hidden) tryClaim(); }, 3500);
})();"#;

pub const COOKIE_DISMISSER_SCRIPT: &str = r#"(() => {
  if (location.protocol !== 'http:' && location.protocol !== 'https:') return;
  const host = (location.hostname || '').toLowerCase();
  if (host.includes('twitch.tv') || host.includes('youtube.com') || host.includes('kick.com') || host.includes('x.com') || host.includes('twitter.com') || host.includes('accounts.google.com') || host.includes('appleid.apple.com') || host.includes('login.live.com')) return;

  const HIDE_SELECTORS = [
    '#onetrust-banner-sdk',
    '#CybotCookiebotDialog',
    '#CybotCookiebotDialogBodyUnderlay',
    '.qc-cmp2-container',
    '#didomi-host',
    '.cc-window',
    '.cookie-banner',
    '.cookie-consent',
    '.cookie-notice',
    '#cookie-banner',
    '#cookie-notice',
    '.gdpr-banner',
    '#sp_message_container_0',
  ];

  const ACCEPT_SELECTORS = [
    '#onetrust-reject-all-handler',
    '#onetrust-accept-btn-handler',
    '#CybotCookiebotDialogBodyLevelButtonLevelOptinDeclineAll',
    '#CybotCookiebotDialogBodyButtonDecline',
    '#didomi-notice-disagree-button',
    '.qc-cmp2-summary-buttons button[mode="secondary"]',
  ];

  let done = false;
  const run = () => {
    if (done) return;
    for (const sel of ACCEPT_SELECTORS) {
      const btn = document.querySelector(sel);
      if (btn && btn.offsetParent !== null) {
        try { btn.click(); done = true; return; } catch (_) {}
      }
    }
    let hid = false;
    for (const sel of HIDE_SELECTORS) {
      document.querySelectorAll(sel).forEach(el => {
        if (el.style.display !== 'none') {
          el.style.setProperty('display', 'none', 'important');
          hid = true;
        }
      });
    }
    if (hid) {
      document.documentElement.style.removeProperty('overflow');
      if (document.body) document.body.style.removeProperty('overflow');
    }
  };

  setTimeout(run, 800);
  setTimeout(run, 2400);
  document.addEventListener('DOMContentLoaded', run, { once: true });
})();"#;

pub const YOUTUBE_ADBLOCK_SCRIPT: &str = r#"(() => {
  const host = location.hostname || '';
  if (!host.includes('youtube.com') && !host.includes('youtube-nocookie.com')) return;
  if (window.__swarmYtAdblockActive) return;
  window.__swarmYtAdblockActive = true;

  const AD_KEYS = [
    'adPlacements',
    'playerAds',
    'adSlots',
    'adBreakHeartbeatParams',
    'adBreakParams',
    'playerLegacyDesktopWatchAdsRenderer'
  ];

  const markNative = (fn, name) => {
    try {
      const label = `function ${name}() { [native code] }`;
      Object.defineProperty(fn, 'toString', {
        configurable: true,
        value: () => label
      });
    } catch (_) {}
    return fn;
  };

  // 0. Keep YouTube's ad-status probe happy so the player doesn't trip anti-adblock
  try {
    Object.defineProperty(window, 'google_ad_status', {
      configurable: true,
      get() { return 1; },
      set() {}
    });
  } catch (_) {}

  const pruneEnforcementEndpoints = (arr) => {
    if (!Array.isArray(arr)) return arr;
    for (let i = arr.length - 1; i >= 0; i--) {
      const item = arr[i];
      if (!item || typeof item !== 'object') continue;
      const popup = item.openPopupAction && item.openPopupAction.popup;
      if (popup && (popup.enforcementMessageViewModel || popup.modalWithTitleAndButtonRenderer && JSON.stringify(popup).includes('enforcementMessage'))) {
        arr.splice(i, 1);
      }
    }
    return arr;
  };

  const pruneAds = (obj, depth = 0) => {
    if (!obj || typeof obj !== 'object' || depth > 4) return obj;
    for (const k of AD_KEYS) {
      if (k in obj) {
        obj[k] = Array.isArray(obj[k]) ? [] : undefined;
        try { delete obj[k]; } catch (_) {}
      }
    }
    if (obj.auxiliaryUi && obj.auxiliaryUi.messageRenderers) {
      const mr = obj.auxiliaryUi.messageRenderers;
      if ('enforcementMessageViewModel' in mr) {
        try { delete mr.enforcementMessageViewModel; } catch (_) { mr.enforcementMessageViewModel = undefined; }
      }
      if ('playerEnforcementMessageViewModel' in mr) {
        try { delete mr.playerEnforcementMessageViewModel; } catch (_) { mr.playerEnforcementMessageViewModel = undefined; }
      }
    }
    if (obj.onResponseReceivedEndpoints) {
      pruneEnforcementEndpoints(obj.onResponseReceivedEndpoints);
    }
    if (obj.onResponseReceivedActions) {
      pruneEnforcementEndpoints(obj.onResponseReceivedActions);
    }
    if (obj.playerResponse && typeof obj.playerResponse === 'object') {
      pruneAds(obj.playerResponse, depth + 1);
    }
    if (Array.isArray(obj)) {
      for (let i = 0; i < obj.length && i < 6; i++) {
        const el = obj[i];
        if (el && typeof el === 'object' && (el.playerResponse || el.adPlacements || el.playerAds || el.adSlots || el.auxiliaryUi)) {
          pruneAds(el, depth + 1);
        }
      }
    }
    return obj;
  };

  const maybePruneObj = (res) => {
    if (!res || typeof res !== 'object') return res;
    if (
      res.adPlacements ||
      res.playerAds ||
      res.adSlots ||
      res.adBreakHeartbeatParams ||
      res.adBreakParams ||
      res.playerResponse ||
      res.auxiliaryUi ||
      res.onResponseReceivedEndpoints ||
      res.onResponseReceivedActions ||
      Array.isArray(res)
    ) {
      pruneAds(res, 0);
    }
    return res;
  };

  // 1. Trap window.ytInitialPlayerResponse & window.ytInitialData BEFORE YouTube's player reads them
  for (const prop of ['ytInitialPlayerResponse', 'ytInitialData']) {
    try {
      let val = window[prop] ? pruneAds(window[prop], 0) : undefined;
      Object.defineProperty(window, prop, {
        configurable: true,
        get() { return val; },
        set(v) { val = pruneAds(v, 0); }
      });
    } catch (_) {}
  }

  // 2. Wrap JSON.parse with a fast substring pre-check (catches enforcementMessage even without adPlacements)
  try {
    const origParse = JSON.parse;
    const wrappedParse = function(text, reviver) {
      const res = origParse.call(this, text, reviver);
      if (
        typeof text === 'string' &&
        text.length >= 160 &&
        (text.includes('adPlacements') ||
          text.includes('playerAds') ||
          text.includes('adSlots') ||
          text.includes('adBreak') ||
          text.includes('enforcementMessage') ||
          text.includes('playerLegacyDesktopWatchAds') ||
          text.includes('playerResponse'))
      ) {
        maybePruneObj(res);
      }
      return res;
    };
    JSON.parse = markNative(wrappedParse, 'parse');
  } catch (_) {}

  const isYtApiUrl = (url) =>
    typeof url === 'string' &&
    (url.includes('/youtubei/v1/player') ||
      url.includes('/youtubei/v1/next') ||
      url.includes('/youtubei/v1/browse') ||
      url.includes('/youtubei/v1/search') ||
      url.includes('/youtubei/v1/reel/'));

  // 3. Intercept fetch() & Response.prototype.json() for YouTube InnerTube responses
  try {
    const origFetch = window.fetch;
    if (typeof origFetch === 'function') {
      const wrappedFetch = async function(input, init) {
        const url = typeof input === 'string' ? input : (input && input.url) || '';
        const resp = await origFetch.apply(this, arguments);
        if (resp && resp.ok && isYtApiUrl(url)) {
          try {
            const data = await resp.clone().json();
            pruneAds(data, 0);
            const headers = new Headers(resp.headers);
            headers.delete('content-length');
            headers.delete('content-encoding');
            return new Response(JSON.stringify(data), {
              status: resp.status,
              statusText: resp.statusText,
              headers
            });
          } catch (_) {}
        }
        return resp;
      };
      window.fetch = markNative(wrappedFetch, 'fetch');
    }
  } catch (_) {}

  try {
    const origRespJson = Response.prototype.json;
    if (typeof origRespJson === 'function') {
      const wrappedRespJson = async function() {
        const data = await origRespJson.call(this);
        if (!this.url || isYtApiUrl(this.url)) {
          maybePruneObj(data);
        }
        return data;
      };
      Response.prototype.json = markNative(wrappedRespJson, 'json');
    }
  } catch (_) {}

  // 3b. Intercept XMLHttpRequest for legacy player/next fetches
  try {
    const xhrProto = XMLHttpRequest.prototype;
    const origOpen = xhrProto.open;
    const textDesc = Object.getOwnPropertyDescriptor(xhrProto, 'responseText');
    const respDesc = Object.getOwnPropertyDescriptor(xhrProto, 'response');
    if (origOpen && textDesc && textDesc.get) {
      xhrProto.open = markNative(function(method, url) {
        this.__swarmYtUrl = typeof url === 'string' ? url : '';
        return origOpen.apply(this, arguments);
      }, 'open');
      Object.defineProperty(xhrProto, 'responseText', {
        configurable: true,
        get() {
          const raw = textDesc.get.call(this);
          if (raw && isYtApiUrl(this.__swarmYtUrl)) {
            try {
              const parsed = JSON.parse(raw);
              return JSON.stringify(pruneAds(parsed, 0));
            } catch (_) {}
          }
          return raw;
        }
      });
      if (respDesc && respDesc.get) {
        Object.defineProperty(xhrProto, 'response', {
          configurable: true,
          get() {
            const raw = respDesc.get.call(this);
            if (isYtApiUrl(this.__swarmYtUrl)) {
              if (raw && typeof raw === 'object') {
                return pruneAds(raw, 0);
              }
              if (typeof raw === 'string') {
                try {
                  return JSON.stringify(pruneAds(JSON.parse(raw), 0));
                } catch (_) {}
              }
            }
            return raw;
          }
        });
      }
    }
  } catch (_) {}

  // 4. Hide YouTube sponsored / sidebar / feed / overlay / enforcement slots (never display:none on <video>)
  const injectCss = () => {
    if (document.getElementById('__swarm_yt_adblock_css')) return;
    const style = document.createElement('style');
    style.id = '__swarm_yt_adblock_css';
    style.textContent = `
      ytd-rich-item-renderer:has(ytd-ad-slot-renderer),
      ytd-rich-item-renderer:has(ytd-in-feed-ad-layout-renderer),
      ytd-rich-item-renderer:has(ad-slot-renderer),
      ytd-rich-item-renderer:has(ytd-display-ad-renderer),
      ytd-rich-section-renderer:has(ytd-statement-banner-renderer),
      ytd-rich-section-renderer:has(ytd-brand-video-singleton-renderer),
      ytd-rich-section-renderer:has(ytd-ad-slot-renderer),
      ytd-reel-video-renderer:has(ytd-ad-slot-renderer),
      ytd-ad-slot-renderer,
      ad-slot-renderer,
      ytd-in-feed-ad-layout-renderer,
      ytd-promoted-sparkles-web-renderer,
      ytd-promoted-sparkles-text-search-renderer,
      ytd-promoted-video-renderer,
      ytd-search-pyv-renderer,
      ytd-display-ad-renderer,
      ytd-banner-promo-renderer,
      ytd-companion-slot-renderer,
      ytd-action-companion-ad-renderer,
      ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"],
      ytd-enforcement-message-view-model,
      tp-yt-paper-dialog:has(ytd-enforcement-message-view-model),
      tp-yt-paper-dialog:has(yt-mealbar-promo-renderer),
      #masthead-ad,
      #player-ads,
      .ytp-ad-overlay-container,
      .ytp-ad-image-overlay,
      .ytp-ad-text-overlay,
      .ytp-ad-module,
      .ytd-merch-shelf-renderer {
        display: none !important;
      }
      .html5-video-player.ad-showing video,
      .html5-video-player.ad-interrupting video {
        opacity: 0 !important;
      }
    `;
    (document.head || document.documentElement).appendChild(style);
  };
  injectCss();
  document.addEventListener('DOMContentLoaded', injectCss, { once: true });

  // 5. Anti-adblock enforcement wall recovery (modal dismissal + reload + youtube-nocookie embed fallback)
  const parseYtTime = (raw) => {
    if (!raw) return 0;
    const s = String(raw).trim();
    if (/^\d+$/.test(s)) return parseInt(s, 10) || 0;
    let total = 0;
    const h = s.match(/(\d+)h/i);
    const m = s.match(/(\d+)m/i);
    const sec = s.match(/(\d+)s/i);
    if (h) total += parseInt(h[1], 10) * 3600;
    if (m) total += parseInt(m[1], 10) * 60;
    if (sec) total += parseInt(sec[1], 10);
    return total;
  };

  const getCurrentVideoInfo = () => {
    try {
      const p = new URLSearchParams(location.search);
      let vid = p.get('v');
      if (!vid && location.pathname.startsWith('/shorts/')) {
        vid = location.pathname.split('/')[2] || null;
      }
      if (vid && !/^[a-zA-Z0-9_-]{6,20}$/.test(vid)) vid = null;
      const start = parseYtTime(p.get('t') || p.get('start') || '');
      return { vid, start };
    } catch (_) {
      return { vid: null, start: 0 };
    }
  };

  const recoveryState = new Map();
  const removeFallbackEmbed = () => {
    const existing = document.getElementById('__swarm_yt_fallback_wrap');
    if (existing) existing.remove();
  };

  const mountFallbackEmbed = (vid, start) => {
    if (!vid || host.includes('youtube-nocookie.com')) return;
    if (document.getElementById('__swarm_yt_fallback_wrap')) return;
    const container =
      document.querySelector('#player-container-inner') ||
      document.querySelector('#player-container') ||
      document.querySelector('#player');
    if (!container) return;

    // Pause any underlying watch-page video so audio never doubles
    try {
      const v = document.querySelector('video.html5-main-video');
      if (v) { v.pause(); v.muted = true; }
    } catch (_) {}

    const wrap = document.createElement('div');
    wrap.id = '__swarm_yt_fallback_wrap';
    wrap.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;z-index:2000;background:#000;';

    const iframe = document.createElement('iframe');
    const qs = start > 0 ? `&start=${start}` : '';
    iframe.src = `https://www.youtube-nocookie.com/embed/${encodeURIComponent(vid)}?autoplay=1&rel=0&modestbranding=1${qs}`;
    iframe.allow = 'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share; fullscreen';
    iframe.allowFullscreen = true;
    iframe.style.cssText = 'width:100%;height:100%;border:0;display:block;';

    const retryBtn = document.createElement('button');
    retryBtn.type = 'button';
    retryBtn.textContent = 'Retry native';
    retryBtn.style.cssText = 'position:absolute;top:10px;right:10px;z-index:2001;background:rgba(15,18,26,0.82);color:#e2e8f0;border:1px solid rgba(255,255,255,0.22);border-radius:8px;padding:4px 10px;font:600 11.5px "Segoe UI",system-ui,sans-serif;cursor:pointer;';
    retryBtn.onclick = () => {
      recoveryState.delete(vid);
      removeFallbackEmbed();
      const mp = document.getElementById('movie_player');
      if (mp && typeof mp.loadVideoById === 'function') {
        try { mp.loadVideoById(vid, start); } catch (_) { location.reload(); }
      } else {
        location.reload();
      }
    };

    wrap.append(iframe, retryBtn);
    if (getComputedStyle(container).position === 'static') {
      container.style.position = 'relative';
    }
    container.appendChild(wrap);
  };

  const handleEnforcementWall = () => {
    // 5a. Dismiss modal enforcement dialogs
    const dialogs = document.querySelectorAll('tp-yt-paper-dialog');
    for (let i = 0; i < dialogs.length; i++) {
      const d = dialogs[i];
      if (!d.querySelector('ytd-enforcement-message-view-model')) continue;
      const dismiss = d.querySelector('#dismiss-button button, #dismiss-button');
      if (dismiss && typeof dismiss.click === 'function') {
        try { dismiss.click(); } catch (_) {}
      }
      d.remove();
      document.querySelectorAll('tp-yt-iron-overlay-backdrop').forEach(b => b.remove());
      try {
        document.body.style.overflow = '';
        document.documentElement.style.overflow = '';
      } catch (_) {}
      const v = document.querySelector('video.html5-main-video');
      if (v && v.paused) {
        try { v.play().catch(() => {}); } catch (_) {}
      }
    }

    // 5b. Recover inline player enforcement wall (on /watch or /shorts)
    if (host.includes('youtube-nocookie.com') || location.pathname.startsWith('/embed/')) return;
    const inlineWall = document.querySelector(
      '#error-screen ytd-enforcement-message-view-model, yt-playability-error-supported-renderers ytd-enforcement-message-view-model, #player ytd-enforcement-message-view-model'
    );
    if (!inlineWall) return;
    const { vid, start } = getCurrentVideoInfo();
    if (!vid) return;

    const now = Date.now();
    const st = recoveryState.get(vid) || { triedReload: false, triedAt: 0 };
    if (!st.triedReload) {
      st.triedReload = true;
      st.triedAt = now;
      recoveryState.set(vid, st);
      const mp = document.getElementById('movie_player');
      if (mp && typeof mp.loadVideoById === 'function') {
        try { mp.loadVideoById(vid, start); return; } catch (_) {}
      }
      mountFallbackEmbed(vid, start);
    } else if (now - st.triedAt > 2000) {
      mountFallbackEmbed(vid, start);
    }
  };

  // 6. Instant SSAI / fallback ad skipper (MutationObserver on #movie_player + fast ad-only timer)
  let wasAd = false;
  let savedMuted = null;
  let savedRate = null;
  let adTimer = null;
  let observedPlayer = null;
  let playerObs = null;

  const SKIP_BTN_SEL =
    '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-slot button, .ytp-ad-skip-button-container button, button[id^="skip-button"]';
  const AD_SLOT_SEL =
    'ytd-ad-slot-renderer, ytd-in-feed-ad-layout-renderer, ad-slot-renderer, ytd-display-ad-renderer';

  const handleAdState = () => {
    const adPlayer = document.querySelector('.html5-video-player.ad-showing, .html5-video-player.ad-interrupting');
    const skipBtn = document.querySelector(SKIP_BTN_SEL);
    if (skipBtn && typeof skipBtn.click === 'function') {
      try { skipBtn.click(); } catch (_) {}
    }
    if (adPlayer) {
      const video = adPlayer.querySelector('video.html5-main-video') || document.querySelector('video.html5-main-video');
      if (video) {
        if (!wasAd) {
          wasAd = true;
          savedMuted = video.muted;
          savedRate = video.playbackRate && video.playbackRate !== 16 ? video.playbackRate : 1;
        }
        video.muted = true;
        if (video.readyState >= 1 && Number.isFinite(video.duration) && video.duration > 0) {
          try { video.currentTime = Math.max(0, video.duration - 0.1); } catch (_) {}
        }
        try { video.playbackRate = 16; } catch (_) {}
      }
      if (!adTimer) {
        adTimer = setInterval(handleAdState, 100);
      }
    } else if (wasAd) {
      if (adTimer) { clearInterval(adTimer); adTimer = null; }
      const video = document.querySelector('video.html5-main-video');
      wasAd = false;
      if (video) {
        if (savedMuted !== null) { video.muted = savedMuted; savedMuted = null; }
        const restoreRate = savedRate !== null ? savedRate : 1;
        savedRate = null;
        try { video.playbackRate = restoreRate; } catch (_) {}
        if (video.paused) {
          try { video.play().catch(() => {}); } catch (_) {}
        }
      } else {
        savedMuted = null;
        savedRate = null;
      }
    } else if (adTimer) {
      clearInterval(adTimer);
      adTimer = null;
    }
  };

  const ensurePlayerObserver = () => {
    const mp = document.getElementById('movie_player');
    if (!mp || mp === observedPlayer) return;
    if (playerObs) playerObs.disconnect();
    observedPlayer = mp;
    playerObs = new MutationObserver(() => handleAdState());
    playerObs.observe(mp, { attributes: true, attributeFilter: ['class'] });
  };

  const tick = () => {
    if (!document.getElementById('__swarm_yt_adblock_css')) injectCss();
    ensurePlayerObserver();
    handleEnforcementWall();
    handleAdState();
    if (location.pathname === '/' || location.pathname.startsWith('/feed')) {
      const adNodes = document.querySelectorAll(AD_SLOT_SEL);
      for (let i = 0; i < adNodes.length; i++) {
        const card = adNodes[i].closest('ytd-rich-item-renderer');
        if (card) card.remove();
      }
    }
  };

  setInterval(() => { if (!document.hidden) tick(); }, 1000);
  window.addEventListener('yt-navigate-start', () => {
    removeFallbackEmbed();
  });
  window.addEventListener('yt-navigate-finish', () => {
    removeFallbackEmbed();
    observedPlayer = null;
    tick();
  });
  if (document.readyState !== 'loading') tick();
  else document.addEventListener('DOMContentLoaded', tick, { once: true });
})();"#;


pub const YOUTUBE_AUTO_QUALITY_SCRIPT: &str = r#"(() => {
  if (!location.hostname.includes('youtube.com')) return;
  if (window.__swarmYtQualityActive) return;
  window.__swarmYtQualityActive = true;

  const ORDER = ['highres', 'hd2160', 'hd1440', 'hd1080', 'hd720', 'large', 'medium'];
  let appliedVid = null;
  let lastHref = '';
  let cachedVid = null;

  const applyBest = () => {
    const href = location.href;
    if (href !== lastHref) {
      lastHref = href;
      try { cachedVid = new URLSearchParams(location.search).get('v'); } catch (_) { cachedVid = null; }
    }
    if (!cachedVid || cachedVid === appliedVid) return;
    const player = document.getElementById('movie_player');
    if (!player || typeof player.getAvailableQualityLevels !== 'function') return;
    const levels = player.getAvailableQualityLevels();
    if (!Array.isArray(levels) || !levels.length) return;
    const best = ORDER.find(q => levels.includes(q)) || levels[0];
    if (!best || best === 'auto') return;
    try {
      if (typeof player.setPlaybackQualityRange === 'function') {
        player.setPlaybackQualityRange(best, best);
      }
      if (typeof player.setPlaybackQuality === 'function') {
        player.setPlaybackQuality(best);
      }
      appliedVid = cachedVid;
    } catch (_) {}
  };

  setInterval(() => { if (!document.hidden) applyBest(); }, 1500);
  window.addEventListener('yt-navigate-finish', () => { lastHref = ''; appliedVid = null; setTimeout(applyBest, 400); });
})();"#;

pub const FIND_IN_PAGE_SCRIPT: &str = r#"(() => {
  let bar = document.getElementById('__swarm_find_bar');
  if (bar) {
    const inp = bar.querySelector('input');
    if (inp) { inp.focus(); inp.select(); }
    return;
  }
  bar = document.createElement('div');
  bar.id = '__swarm_find_bar';
  bar.style.cssText = 'position:fixed;top:12px;right:18px;z-index:2147483647;display:flex;align-items:center;gap:6px;background:#121723;color:#f3f4f6;border:1px solid #2b354b;border-radius:10px;padding:6px 10px;box-shadow:0 12px 32px rgba(0,0,0,0.55);font:500 13px "Segoe UI",system-ui,sans-serif;';
  bar.innerHTML = '<input type="text" placeholder="Find in page..." style="width:200px;background:#0b0e14;color:#f3f4f6;border:1px solid #253047;border-radius:7px;padding:5px 9px;outline:none;font-size:13px;" /><button data-act="prev" title="Previous (Shift+Enter)" style="background:transparent;color:#cbd5e1;border:none;cursor:pointer;padding:4px 6px;border-radius:6px;">▲</button><button data-act="next" title="Next (Enter)" style="background:transparent;color:#cbd5e1;border:none;cursor:pointer;padding:4px 6px;border-radius:6px;">▼</button><button data-act="close" title="Close (Esc)" style="background:transparent;color:#cbd5e1;border:none;cursor:pointer;padding:4px 6px;border-radius:6px;">✕</button>';
  (document.body || document.documentElement).appendChild(bar);
  const inp = bar.querySelector('input');
  const doFind = (backwards) => {
    const q = inp.value;
    if (!q) return;
    try { window.find(q, false, !!backwards, true, false, false, false); } catch (_) {}
  };
  inp.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { e.preventDefault(); doFind(e.shiftKey); }
    else if (e.key === 'Escape') { e.preventDefault(); bar.remove(); }
  });
  inp.addEventListener('input', () => doFind(false));
  bar.querySelector('[data-act="prev"]').onclick = () => doFind(true);
  bar.querySelector('[data-act="next"]').onclick = () => doFind(false);
  bar.querySelector('[data-act="close"]').onclick = () => bar.remove();
  inp.focus();
})();"#;

pub const PIP_TOGGLE_SCRIPT: &str = r#"(() => {
  if (document.pictureInPictureElement) {
    document.exitPictureInPicture().catch(() => {});
    return;
  }
  const vids = Array.from(document.querySelectorAll('video')).filter(v => v.readyState >= 1 && v.videoWidth > 0);
  if (!vids.length) return;
  vids.sort((a, b) => (b.videoWidth * b.videoHeight) - (a.videoWidth * a.videoHeight));
  const target = vids.find(v => !v.paused) || vids[0];
  if (target && typeof target.requestPictureInPicture === 'function') {
    target.requestPictureInPicture().catch(() => {});
  }
})();"#;


pub const TWITCH_ADBLOCK_SCRIPT: &str = r#"(() => {
  if (!location.hostname.includes('twitch.tv')) return;
  if (window.__swarmTwitchAdblockActive) return;
  window.__swarmTwitchAdblockActive = true;

  const toast = (msg) => {
    let el = document.getElementById('__swarm_tw_toast');
    if (!el) {
      el = document.createElement('div');
      el.id = '__swarm_tw_toast';
      el.style.cssText = 'position:fixed;bottom:24px;right:24px;z-index:2147483647;background:rgba(15,18,26,0.92);color:#e2e8f0;border:1px solid rgba(129,140,248,0.55);border-radius:10px;padding:7px 12px;font:600 12px "Segoe UI",system-ui,sans-serif;box-shadow:0 8px 24px rgba(0,0,0,0.45);transition:opacity 180ms ease;pointer-events:none;';
      (document.body || document.documentElement).appendChild(el);
    }
    el.textContent = msg;
    el.style.opacity = '1';
    clearTimeout(el.__t);
    el.__t = setTimeout(() => { el.style.opacity = '0'; }, 2200);
  };

  // Hide Twitch display / banner / mid-roll ad overlays
  const injectCss = () => {
    if (document.getElementById('__swarm_tw_adblock_css')) return;
    const style = document.createElement('style');
    style.id = '__swarm_tw_adblock_css';
    style.textContent = `
      [data-a-target="video-ad-label"],
      [data-a-target="video-ad-countdown"],
      [data-a-target="video-ad-countdown-text"],
      .stream-display-ad__wrapper,
      .video-player__overlay .ad-banner,
      .tw-ad-banner,
      div[data-test-selector="ad-banner-default-text"],
      .channel-leaderboard-header-rotating__users {
        display: none !important;
      }
    `;
    (document.head || document.documentElement).appendChild(style);
  };
  injectCss();
  document.addEventListener('DOMContentLoaded', injectCss, { once: true });

  // Updated VAFT-style HLS interceptor (parallel backup race, codec-matched selection, 120s cache, zero-stall swap)
  const WORKER_PATCH = `
    (function() {
      if (self.__swarmTwWorkerPatched) return;
      self.__swarmTwWorkerPatched = true;
      const CLIENT_ID = 'kimne78kx3ncx6brgo4mv6wki5h1ko';
      const FAST_PROFILES = [
        { playerType: 'popout', platform: 'web' },
        { playerType: 'embed', platform: 'web' },
        { playerType: 'autoplay', platform: 'android' },
        { playerType: 'mobile_web', platform: 'web' }
      ];
      const FALLBACK_PROFILES = [
        { playerType: 'thunderdome', platform: 'web' },
        { playerType: 'site', platform: 'web' }
      ];
      const origFetch = self.fetch;
      let currentChannel = null;
      const backupCache = {};
      const inFlight = {};
      let lastAdToastAt = 0;

      function notify(msg, isAd) {
        try {
          if (isAd) {
            const now = Date.now();
            if (now - lastAdToastAt < 8000) return;
            lastAdToastAt = now;
          }
          if (typeof self.postMessage === 'function' && !self.document) {
            self.postMessage({ type: '__swarm_tw_ad', msg: msg, isAd: !!isAd });
          } else if (self.__swarmTwNotify) {
            self.__swarmTwNotify(msg, !!isAd);
          }
        } catch (_) {}
      }

      function hasAds(text) {
        if (!text) return false;
        return (
          text.includes('stitched-ad') ||
          text.includes('twitch-stitched-ad') ||
          text.includes('twitch-ad-quartile') ||
          text.includes('AMAZON-AD') ||
          text.includes('X-TV-TWITCH-AD-URL') ||
          text.includes('stitched_ad') ||
          text.includes('EXT-X-CUE-OUT')
        );
      }

      function extractChannel(url) {
        if (url) {
          const mu = url.match(/\\/hls\\/([^./?]+)/);
          if (mu) return mu[1].toLowerCase();
        }
        try {
          if (self.location && self.location.search) {
            const ms = self.location.search.match(/[?&]channel=([^&]+)/i);
            if (ms) return decodeURIComponent(ms[1]).toLowerCase();
          }
          if (self.location && self.location.pathname) {
            const mp = self.location.pathname.match(/^\\/([^/]+)/);
            if (mp && mp[1] !== 'videos' && mp[1] !== 'directory' && mp[1] !== 'embed') {
              return mp[1].toLowerCase();
            }
          }
        } catch (_) {}
        return null;
      }

      // Prefer highest-bandwidth H.264 (avc1) variant so swapping playlists never triggers a codec decoder reset/pause
      function pickBackupMediaUrl(masterText) {
        if (!masterText) return null;
        const lines = masterText.split(/\\r?\\n/);
        let bestAvcUrl = null;
        let bestAvcBw = -1;
        let bestAnyUrl = null;
        let bestAnyBw = -1;
        let pendingBw = 0;
        let pendingAvc = false;
        for (let i = 0; i < lines.length; i++) {
          const line = lines[i].trim();
          if (line.startsWith('#EXT-X-STREAM-INF')) {
            const bm = line.match(/BANDWIDTH=(\\d+)/);
            pendingBw = bm ? parseInt(bm[1], 10) : 0;
            pendingAvc = /CODECS="[^"]*avc1/i.test(line);
          } else if (line.startsWith('http://') || line.startsWith('https://')) {
            if (pendingAvc && pendingBw > bestAvcBw) {
              bestAvcBw = pendingBw;
              bestAvcUrl = line;
            }
            if (pendingBw > bestAnyBw) {
              bestAnyBw = pendingBw;
              bestAnyUrl = line;
            }
            pendingBw = 0;
            pendingAvc = false;
          }
        }
        return bestAvcUrl || bestAnyUrl;
      }

      async function fetchWithTimeout(url, opts, ms) {
        const ctrl = typeof AbortController === 'function' ? new AbortController() : null;
        const timer = ctrl ? setTimeout(() => { try { ctrl.abort(); } catch (_) {} }, ms) : null;
        try {
          const merged = ctrl ? Object.assign({}, opts || {}, { signal: ctrl.signal }) : (opts || {});
          return await origFetch(url, merged);
        } finally {
          if (timer) clearTimeout(timer);
        }
      }

      async function probeProfile(channel, prof) {
        const r = await fetchWithTimeout('https://gql.twitch.tv/gql', {
          method: 'POST',
          credentials: 'omit',
          headers: { 'Client-ID': CLIENT_ID, 'Content-Type': 'application/json' },
          body: JSON.stringify({
            operationName: 'PlaybackAccessToken',
            extensions: {
              persistedQuery: {
                version: 1,
                sha256Hash: '0828119ded1c13477966434e15800ff57ddacf13ba1911c129dc2200705b0712'
              }
            },
            variables: {
              isLive: true,
              login: channel,
              isVod: false,
              vodID: '',
              playerType: prof.playerType,
              platform: prof.platform || 'web'
            }
          })
        }, 2800);
        if (!r.ok) throw new Error('gql');
        const data = await r.json();
        const tok = data && data.data && data.data.streamPlaybackAccessToken;
        if (!tok || !tok.value || !tok.signature) throw new Error('tok');
        const masterUrl = 'https://usher.ttvnw.net/api/channel/hls/' + encodeURIComponent(channel) +
          '.m3u8?allow_source=true&fast_bread=true&player_backend=mediaplayer&sig=' +
          encodeURIComponent(tok.signature) + '&token=' + encodeURIComponent(tok.value) +
          '&p=' + Math.floor(Math.random() * 999999);
        const mr = await fetchWithTimeout(masterUrl, { credentials: 'omit' }, 2800);
        if (!mr.ok) throw new Error('master');
        const mt = await mr.text();
        const mediaUrl = pickBackupMediaUrl(mt);
        if (!mediaUrl) throw new Error('variant');
        const vr = await fetchWithTimeout(mediaUrl, { credentials: 'omit' }, 2800);
        if (!vr.ok) throw new Error('media');
        const vt = await vr.text();
        if (!vt.includes('#EXTINF') || hasAds(vt)) throw new Error('ads');
        return { mediaUrl: mediaUrl, text: vt };
      }

      function raceProfiles(channel, profiles) {
        return new Promise((resolve) => {
          let pending = profiles.length;
          let settled = false;
          if (!pending) { resolve(null); return; }
          for (const prof of profiles) {
            probeProfile(channel, prof).then((res) => {
              if (!settled && res) {
                settled = true;
                resolve(res);
              }
            }).catch(() => {
              pending--;
              if (!settled && pending <= 0) resolve(null);
            });
          }
        });
      }

      async function getCleanBackupMediaPlaylist(channel) {
        const now = Date.now();
        const cached = backupCache[channel];
        if (cached && cached.url && (now - cached.at) < 120000) {
          try {
            const cr = await fetchWithTimeout(cached.url, { credentials: 'omit' }, 2500);
            if (cr.ok) {
              const ct = await cr.text();
              if (ct.includes('#EXTINF') && !hasAds(ct)) {
                cached.at = now;
                return ct;
              }
            }
          } catch (_) {}
          delete backupCache[channel];
        }

        if (inFlight[channel]) {
          return await inFlight[channel];
        }

        const p = (async () => {
          let hit = await raceProfiles(channel, FAST_PROFILES);
          if (!hit) hit = await raceProfiles(channel, FALLBACK_PROFILES);
          if (hit) {
            backupCache[channel] = { url: hit.mediaUrl, at: Date.now() };
            return hit.text;
          }
          return null;
        })();

        inFlight[channel] = p;
        try {
          return await p;
        } finally {
          if (inFlight[channel] === p) delete inFlight[channel];
        }
      }

      self.fetch = async function(input, init) {
        const url = typeof input === 'string' ? input : (input && input.url) || '';
        const resp = await origFetch.apply(this, arguments);

        if (url.includes('usher.ttvnw.net/api/channel/hls/')) {
          const ch = extractChannel(url);
          if (ch) currentChannel = ch;
          return resp;
        }

        if (url.includes('.hls.ttvnw.net/v1/playlist/') || (url.includes('ttvnw.net') && url.includes('.m3u8') && !url.includes('usher.ttvnw.net'))) {
          try {
            const text = await resp.clone().text();
            if (text.includes('#EXTINF') && hasAds(text)) {
              const channel = currentChannel || extractChannel('');
              if (channel) {
                const cleanMedia = await getCleanBackupMediaPlaylist(channel);
                if (cleanMedia) {
                  notify('Swarm Shield: Blocking Twitch ad...', true);
                  return new Response(cleanMedia, {
                    status: 200,
                    statusText: 'OK',
                    headers: { 'Content-Type': 'application/vnd.apple.mpegurl' }
                  });
                }
              }
              return resp;
            }
          } catch (_) {}
        }
        return resp;
      };
    })();
  `;

  let lastAdSwapAt = 0;
  window.__swarmTwNotify = (msg, isAd) => {
    if (isAd) lastAdSwapAt = Date.now();
    toast(msg);
  };

  // Apply directly on main window
  try { (0, eval)(WORKER_PATCH); } catch (_) {}

  // Hook window.Worker so Twitch's blob HLS worker (amazon-ivs-wasmworker) also gets patched!
  const OrigWorker = window.Worker;
  if (OrigWorker) {
    const patchWorker = function(scriptURL, options) {
      let wrapped = scriptURL;
      try {
        const s = typeof scriptURL === 'string' ? scriptURL : String(scriptURL || '');
        if (s.startsWith('blob:') || s.includes('twitch') || s.includes('ttvnw') || s.includes('amazon-ivs')) {
          const code = WORKER_PATCH + '\nimportScripts(' + JSON.stringify(s) + ');\n';
          const blob = new Blob([code], { type: 'application/javascript' });
          wrapped = URL.createObjectURL(blob);
        }
      } catch (_) {}
      const w = new OrigWorker(wrapped, options);
      if (wrapped !== scriptURL && typeof wrapped === 'string' && wrapped.startsWith('blob:')) {
        setTimeout(() => { try { URL.revokeObjectURL(wrapped); } catch (_) {} }, 5000);
      }
      try {
        w.addEventListener('message', (ev) => {
          if (ev && ev.data && ev.data.type === '__swarm_tw_ad') {
            if (ev.data.isAd) lastAdSwapAt = Date.now();
            toast(ev.data.msg || 'Swarm Shield: Blocking Twitch ad...');
          }
        });
      } catch (_) {}
      return w;
    };
    patchWorker.prototype = OrigWorker.prototype;
    window.Worker = patchWorker;
  }

  // Silence standalone client-side Twitch ad <video> nodes (media-amazon.com) without touching the real stream player
  const silenceStandaloneAds = () => {
    const vids = document.querySelectorAll('video');
    for (const v of vids) {
      const src = (v.currentSrc || v.src || '').toLowerCase();
      if (src.includes('media-amazon.com') || src.includes('amazon-adsystem')) {
        try {
          v.muted = true;
          v.pause();
          v.style.visibility = 'hidden';
        } catch (_) {}
      }
    }
  };

  // Clear HLS PerformanceResourceTiming buffer periodically so long Twitch streams don't leak timing entries
  setInterval(() => {
    try {
      if (performance && typeof performance.clearResourceTimings === 'function') {
        performance.clearResourceTimings();
      }
    } catch (_) {}
  }, 15000);

  // Gentle stall & Error #3000 recovery (only when tab is visible; never interrupts healthy playback)
  let lastErrReload = 0;
  let lastStallNudge = 0;
  let lastVidTime = -1;
  let stallTicks = 0;
  setInterval(() => {
    if (document.hidden) {
      stallTicks = 0;
      return;
    }
    silenceStandaloneAds();
    const now = Date.now();

    // Recover if Twitch hits Error #3000 (10s cooldown)
    const overlay = document.querySelector('.video-player__overlay, [data-a-target="player-overlay-content-gate"]');
    if (overlay && (overlay.textContent || '').includes('Error #3000') && (now - lastErrReload) > 10000) {
      const btn = Array.from(overlay.querySelectorAll('button')).find(
        (b) => (b.textContent || '').includes('Reload Player')
      );
      if (btn) {
        lastErrReload = now;
        toast('Swarm: Recovering player (Error #3000)...');
        btn.click();
        return;
      }
    }

    // Recover from brief MediaSource stall after an ad-swap transition (only if unpaused & frozen >= 3s)
    if ((now - lastAdSwapAt) < 15000 && (now - lastStallNudge) > 8000) {
      const v = Array.from(document.querySelectorAll('video')).find((el) => {
        const s = (el.currentSrc || el.src || '').toLowerCase();
        return el.videoWidth > 0 && !s.includes('media-amazon.com');
      });
      if (v && !v.paused && !v.ended) {
        if (Math.abs(v.currentTime - lastVidTime) < 0.02) {
          stallTicks++;
          if (stallTicks >= 2 && v.buffered && v.buffered.length > 0) {
            const end = v.buffered.end(v.buffered.length - 1);
            if (end - v.currentTime > 0.4) {
              try {
                v.currentTime = Math.max(v.currentTime + 0.25, end - 0.6);
                v.play().catch(() => {});
                lastStallNudge = now;
                stallTicks = 0;
              } catch (_) {}
            }
          }
        } else {
          lastVidTime = v.currentTime;
          stallTicks = 0;
        }
      } else {
        stallTicks = 0;
      }
    } else {
      stallTicks = 0;
    }
  }, 1500);
})();"#;

pub const FORCE_DARK_APPLY_SCRIPT: &str = r#"(() => {
  if (document.getElementById('__swarm_force_dark')) return;
  const style = document.createElement('style');
  style.id = '__swarm_force_dark';
  style.textContent = `
    html {
      filter: invert(0.92) hue-rotate(180deg) !important;
      background: #11141b !important;
    }
    img, video, picture, canvas, svg, iframe, [style*="background-image"] {
      filter: invert(1) hue-rotate(180deg) !important;
    }
  `;
  (document.head || document.documentElement).appendChild(style);
})();"#;

pub const FORCE_DARK_REMOVE_SCRIPT: &str = r#"(() => {
  const el = document.getElementById('__swarm_force_dark');
  if (el) el.remove();
})();"#;

pub fn volume_boost_script(percent: u32) -> String {
    let gain = (percent.clamp(0, 300) as f64) / 100.0;
    format!(
        r#"(() => {{
  const targetGain = {gain:.2};
  window.__swarmVolumeGain = targetGain;
  const applyTo = (el) => {{
    try {{
      if (!el.__swarmGain) {{
        const Ctx = window.AudioContext || window.webkitAudioContext;
        if (!Ctx) return;
        const ctx = window.__swarmAudioCtx || (window.__swarmAudioCtx = new Ctx());
        const src = ctx.createMediaElementSource(el);
        const g = ctx.createGain();
        src.connect(g);
        g.connect(ctx.destination);
        el.__swarmGain = g;
      }}
      if (window.__swarmAudioCtx && window.__swarmAudioCtx.state === 'suspended') {{
        window.__swarmAudioCtx.resume().catch(() => {{}});
      }}
      el.__swarmGain.gain.value = targetGain;
    }} catch (_) {{
      try {{ el.volume = Math.min(1, targetGain); }} catch (__) {{}}
    }}
  }};
  document.querySelectorAll('video, audio').forEach(applyTo);
}})();"#
    )
}

pub fn custom_context_menu_script(search_engine: &str) -> String {
    let search_prefix = match search_engine {
        "google" => "https://www.google.com/search?q=",
        "brave" => "https://search.brave.com/search?q=",
        "startpage" => "https://www.startpage.com/do/search?q=",
        _ => "https://duckduckgo.com/?q=",
    };
    format!(
        r#"(() => {{
  if (location.protocol !== 'http:' && location.protocol !== 'https:') return;
  if (location.hostname === '127.0.0.1') return;
  if (window.__swarmCtxMenuActive) return;
  window.__swarmCtxMenuActive = true;

  const SEARCH_PREFIX = "{search_prefix}";
  let menu = null;

  const closeMenu = () => {{
    if (menu) {{ menu.remove(); menu = null; }}
  }};

  document.addEventListener('click', closeMenu, true);
  document.addEventListener('scroll', closeMenu, true);
  document.addEventListener('keydown', (e) => {{ if (e.key === 'Escape') closeMenu(); }}, true);

  document.addEventListener('contextmenu', (e) => {{
    // Respect site-specific custom context menus (YouTube/Twitch video players, etc.) and Shift+Right-Click
    if (e.shiftKey || e.defaultPrevented) return;
    e.preventDefault();
    closeMenu();

    const link = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    const img = e.target && e.target.closest ? e.target.closest('img[src]') : null;
    const sel = (window.getSelection ? window.getSelection().toString() : '').trim();
    const hasVideo = !!document.querySelector('video');

    const items = [];
    if (link && link.href && (link.href.startsWith('http://') || link.href.startsWith('https://'))) {{
      items.push({{ label: 'Open link in new tab', fn: () => window.open(link.href, '_blank') }});
      items.push({{ label: 'Copy link address', fn: () => navigator.clipboard && navigator.clipboard.writeText(link.href) }});
      items.push({{ sep: true }});
    }}
    if (img && img.src) {{
      items.push({{ label: 'Open image in new tab', fn: () => window.open(img.src, '_blank') }});
      items.push({{ label: 'Copy image URL', fn: () => navigator.clipboard && navigator.clipboard.writeText(img.src) }});
      items.push({{ label: 'Download image', fn: () => {{
        const a = document.createElement('a');
        a.href = img.src;
        a.download = '';
        document.body.appendChild(a);
        a.click();
        a.remove();
      }} }});
      items.push({{ sep: true }});
    }}
    if (sel) {{
      const shortSel = sel.length > 26 ? sel.slice(0, 26) + '…' : sel;
      items.push({{ label: 'Copy', fn: () => navigator.clipboard && navigator.clipboard.writeText(sel) }});
      items.push({{ label: `Search "${{shortSel}}"`, fn: () => window.open(SEARCH_PREFIX + encodeURIComponent(sel), '_blank') }});
      items.push({{ sep: true }});
    }}
    items.push({{ label: 'Back', fn: () => history.back() }});
    items.push({{ label: 'Forward', fn: () => history.forward() }});
    items.push({{ label: 'Reload', fn: () => location.reload() }});
    items.push({{ sep: true }});
    if (hasVideo) {{
      items.push({{ label: 'Picture-in-Picture', fn: () => {{
        const v = document.querySelector('video');
        if (document.pictureInPictureElement) document.exitPictureInPicture().catch(() => {{}});
        else if (v && v.requestPictureInPicture) v.requestPictureInPicture().catch(() => {{}});
      }} }});
    }}
    items.push({{ label: 'Copy page URL', fn: () => navigator.clipboard && navigator.clipboard.writeText(location.href) }});

    menu = document.createElement('div');
    menu.id = '__swarm_ctx_menu';
    menu.style.cssText = 'position:fixed;z-index:2147483647;min-width:195px;background:#121723;color:#f3f4f6;border:1px solid #2b354b;border-radius:10px;padding:5px;box-shadow:0 14px 36px rgba(0,0,0,0.6);font:500 12.5px "Segoe UI",system-ui,sans-serif;user-select:none;';

    items.forEach(it => {{
      if (it.sep) {{
        const hr = document.createElement('div');
        hr.style.cssText = 'height:1px;background:#242d40;margin:4px 6px;';
        menu.appendChild(hr);
        return;
      }}
      const row = document.createElement('div');
      row.textContent = it.label;
      row.style.cssText = 'padding:6px 10px;border-radius:7px;cursor:pointer;white-space:nowrap;';
      row.onmouseenter = () => {{ row.style.background = '#232c42'; }};
      row.onmouseleave = () => {{ row.style.background = 'transparent'; }};
      row.onmousedown = (ev) => {{
        ev.preventDefault();
        ev.stopPropagation();
        closeMenu();
        try {{ it.fn(); }} catch (_) {{}}
      }};
      menu.appendChild(row);
    }});

    (document.body || document.documentElement).appendChild(menu);
    const mw = menu.offsetWidth || 200;
    const mh = menu.offsetHeight || 220;
    const x = Math.min(e.clientX, Math.max(4, window.innerWidth - mw - 6));
    const y = Math.min(e.clientY, Math.max(4, window.innerHeight - mh - 6));
    menu.style.left = x + 'px';
    menu.style.top = y + 'px';
  }}, false);
}})();"#
    )
}


pub const AUDIO_DETECT_SCRIPT: &str = r#"(() => {
  if (location.protocol !== 'http:' && location.protocol !== 'https:') return;
  if (location.hostname === '127.0.0.1') return;
  if (window.__swarmAudioDetectActive) return;
  window.__swarmAudioDetectActive = true;

  const MARK = '\u200B\u200C';
  let lastPlaying = false;
  let scheduled = false;

  const check = () => {
    scheduled = false;
    const media = document.querySelectorAll('video, audio');
    let playing = false;
    for (const el of media) {
      if (!el.paused && !el.ended && el.readyState >= 2 && !el.muted && el.volume > 0) {
        playing = true;
        break;
      }
    }
    if (playing !== lastPlaying) {
      lastPlaying = playing;
      const clean = (document.title || '').replace(/^\u200B\u200C/, '');
      document.title = playing ? (MARK + clean) : clean;
    }
  };

  const scheduleCheck = () => {
    if (scheduled) return;
    scheduled = true;
    setTimeout(check, 120);
  };

  // Event-driven detection (~0 CPU on idle pages instead of 650ms polling everywhere)
  for (const ev of ['play', 'playing', 'pause', 'ended', 'volumechange', 'emptied']) {
    document.addEventListener(ev, scheduleCheck, true);
  }
  setInterval(() => { if (lastPlaying) check(); }, 2500);
})();"#;

pub const VIDEO_KEYS_SCRIPT: &str = r#"(() => {
  if (window.__swarmVideoKeysHooked) return;
  window.__swarmVideoKeysHooked = true;

  const isTyping = (el) => {
    if (!el) return false;
    const tag = (el.tagName || '').toUpperCase();
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true;
    if (el.isContentEditable) return true;
    if (el.getAttribute && (el.getAttribute('role') === 'textbox' || el.getAttribute('data-a-target') === 'chat-input')) return true;
    return !!(el.closest && el.closest('[contenteditable="true"], [role="textbox"], [data-a-target="chat-input"]'));
  };

  const findActiveVideo = () => {
    const fs = document.fullscreenElement;
    if (fs) {
      const fv = fs.tagName === 'VIDEO' ? fs : fs.querySelector('video');
      if (fv) return fv;
    }
    const vids = Array.from(document.querySelectorAll('video')).filter(v => {
      const r = v.getBoundingClientRect();
      return r.width > 80 && r.height > 60;
    });
    if (!vids.length) return null;
    vids.sort((a, b) => {
      const ap = !a.paused ? 1 : 0;
      const bp = !b.paused ? 1 : 0;
      if (ap !== bp) return bp - ap;
      const ra = a.getBoundingClientRect();
      const rb = b.getBoundingClientRect();
      return (rb.width * rb.height) - (ra.width * ra.height);
    });
    return vids[0];
  };

  const HOST = (location.hostname || '').toLowerCase();
  const IS_TWITCH = HOST.includes('twitch.tv');
  const IS_YOUTUBE = HOST.includes('youtube.com');

  // Prevent Alt+Tab focus return from accidentally triggering Twitch Theatre Mode (Alt+T) or collapsing chat
  let lastTwitchFocusAt = 0;
  const markTwitchFocus = () => {
    lastTwitchFocusAt = Date.now();
    if (!IS_TWITCH) return;
    const ae = document.activeElement;
    if (ae && ae.matches && ae.matches('[data-a-target="player-theatre-mode-button"], [data-a-target="right-column__toggle-collapse-btn"]')) {
      try { ae.blur(); } catch (_) {}
    }
  };
  if (IS_TWITCH) {
    let savedTheatre = null;
    let savedChatCollapsed = null;
    const isTheatreActive = () => !!document.querySelector('.channel-root--watch-chat-theatre, .video-player__container--theatre, .theatre-mode, [data-test-selector="theatre-mode"]');
    const isChatCollapsed = () => !!document.querySelector('.right-column--collapsed, [data-a-target="right-column__toggle-collapse-btn"][aria-label*="Expand" i]');
    const snapshotTwitchLayout = () => {
      if (document.hidden || document.fullscreenElement) return;
      if (window.innerWidth < 700) return;
      if (!document.querySelector('[data-a-target="player-theatre-mode-button"]')) return;
      savedTheatre = isTheatreActive();
      savedChatCollapsed = isChatCollapsed();
    };
    const restoreTwitchLayout = () => {
      if (document.hidden || document.fullscreenElement) return;
      if (window.innerWidth < 700) return;
      if (savedTheatre === false && isTheatreActive()) {
        const tb = document.querySelector('[data-a-target="player-theatre-mode-button"]');
        if (tb) { try { tb.click(); } catch (_) {} }
      }
      if (savedChatCollapsed === false && isChatCollapsed()) {
        const cb = document.querySelector('[data-a-target="right-column__toggle-collapse-btn"]');
        if (cb) { try { cb.click(); } catch (_) {} }
      }
    };
    window.addEventListener('focus', markTwitchFocus, true);
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) {
        snapshotTwitchLayout();
      } else {
        markTwitchFocus();
        setTimeout(restoreTwitchLayout, 180);
        setTimeout(restoreTwitchLayout, 650);
      }
    }, true);
    window.addEventListener('blur', snapshotTwitchLayout, true);
  }

  document.addEventListener('keydown', (e) => {
    if (IS_TWITCH) {
      const k = (e.key || '').toLowerCase();
      if (e.altKey && k === 'tab') {
        e.stopPropagation();
        return;
      }
      if ((Date.now() - lastTwitchFocusAt) < 450 && (e.altKey && (k === 't' || k === 'r') || k === 'alt')) {
        e.preventDefault();
        e.stopImmediatePropagation();
        return;
      }
    }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const code = e.code;
    if (code !== 'Space' && code !== 'KeyK' && code !== 'KeyM') return;
    if (isTyping(e.target) || isTyping(document.activeElement)) return;

    // Twitch: trigger Twitch's own player buttons in capture phase (works in fullscreen & normal without double-toggling)
    if (IS_TWITCH) {
      const root = document.fullscreenElement || document;
      if (code === 'Space' || code === 'KeyK') {
        const btn = root.querySelector('[data-a-target="player-play-pause-button"]') ||
          document.querySelector('[data-a-target="player-play-pause-button"]');
        e.preventDefault();
        e.stopImmediatePropagation();
        if (btn) {
          btn.click();
        } else {
          const v = findActiveVideo();
          if (v) { if (v.paused) v.play().catch(() => {}); else v.pause(); }
        }
        return;
      }
      if (code === 'KeyM') {
        const btn = root.querySelector('[data-a-target="player-mute-unmute-button"]') ||
          document.querySelector('[data-a-target="player-mute-unmute-button"]');
        e.preventDefault();
        e.stopImmediatePropagation();
        if (btn) {
          btn.click();
        } else {
          const v = findActiveVideo();
          if (v) v.muted = !v.muted;
        }
        return;
      }
    }

    // YouTube: handle natively via #movie_player, only rescue Space when focus drifted to body
    if (IS_YOUTUBE) {
      if (code === 'Space') {
        const player = document.getElementById('movie_player');
        const active = document.activeElement;
        if (player && (!active || active === document.body || active === document.documentElement)) {
          const v = player.querySelector('video');
          if (v) {
            e.preventDefault();
            e.stopImmediatePropagation();
            if (v.paused) v.play().catch(() => {}); else v.pause();
          }
        }
      }
      return;
    }

    // Kick & all other HTML5 video sites (both normal & fullscreen)
    const v = findActiveVideo();
    if (!v) return;
    if (code === 'Space' || code === 'KeyK') {
      e.preventDefault();
      e.stopImmediatePropagation();
      if (v.paused) v.play().catch(() => {}); else v.pause();
    } else if (code === 'KeyM') {
      e.preventDefault();
      e.stopImmediatePropagation();
      v.muted = !v.muted;
    }
  }, true);
})();"#;



pub const YOUTUBE_SHORTCUTS_FIX_SCRIPT: &str = r#"(() => {
  if (!location.hostname.includes('youtube.com')) return;
  if (window.__swarmYtShortcutsActive) return;
  window.__swarmYtShortcutsActive = true;

  function isTypingTarget(el) {
    let cur = el;
    while (cur && cur.nodeType === 1) {
      const tag = cur.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true;
      if (cur.isContentEditable) return true;
      const ce = cur.getAttribute && cur.getAttribute('contenteditable');
      if (ce === '' || ce === 'true' || ce === 'plaintext-only') return true;
      const role = cur.getAttribute && cur.getAttribute('role');
      if (role === 'textbox' || role === 'searchbox' || role === 'combobox') return true;
      if (cur.id === 'contenteditable-root' || cur.id === 'search-input') return true;
      cur = cur.parentElement;
    }
    return false;
  }

  function isInteractiveTarget(el) {
    let cur = el;
    while (cur && cur.nodeType === 1) {
      const tag = cur.tagName;
      if (tag === 'BUTTON' || tag === 'A' || tag === 'SUMMARY' || tag === 'OPTION') return true;
      const role = cur.getAttribute && cur.getAttribute('role');
      if (role === 'button' || role === 'link' || role === 'menuitem') return true;
      cur = cur.parentElement;
    }
    return false;
  }

  function isWatchLikePage() {
    const p = location.pathname;
    return p.startsWith('/watch') || p.startsWith('/live') || p.startsWith('/shorts');
  }

  window.addEventListener('keydown', (e) => {
    if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    if (!isWatchLikePage()) return;
    if (isTypingTarget(e.target) || isTypingTarget(document.activeElement)) return;

    const player = document.querySelector('#movie_player');
    const video = (player && player.querySelector('video')) || document.querySelector('video.html5-main-video');
    if (!video) return;

    // If focus is already inside #movie_player, let YouTube handle its own native shortcuts (prevents double-skip/pause).
    if (player && (player.contains(e.target) || player.contains(document.activeElement))) return;

    const k = e.key;
    const lower = (k || '').toLowerCase();

    if (k === 'ArrowLeft') {
      e.preventDefault();
      e.stopPropagation();
      video.currentTime = Math.max(0, video.currentTime - 5);
    } else if (k === 'ArrowRight') {
      e.preventDefault();
      e.stopPropagation();
      const maxT = Number.isFinite(video.duration) ? video.duration : video.currentTime + 5;
      video.currentTime = Math.min(maxT, video.currentTime + 5);
    } else if (lower === 'j') {
      e.preventDefault();
      e.stopPropagation();
      video.currentTime = Math.max(0, video.currentTime - 10);
    } else if (lower === 'l') {
      e.preventDefault();
      e.stopPropagation();
      const maxT = Number.isFinite(video.duration) ? video.duration : video.currentTime + 10;
      video.currentTime = Math.min(maxT, video.currentTime + 10);
    } else if (lower === 'k') {
      e.preventDefault();
      e.stopPropagation();
      if (video.paused) video.play().catch(() => {});
      else video.pause();
    } else if (e.code === 'Space' || k === ' ') {
      if (isInteractiveTarget(e.target) || isInteractiveTarget(document.activeElement)) return;
      e.preventDefault();
      e.stopPropagation();
      if (video.paused) video.play().catch(() => {});
      else video.pause();
    } else if (lower === 'm') {
      e.preventDefault();
      e.stopPropagation();
      video.muted = !video.muted;
    } else if (lower === 'f') {
      e.preventDefault();
      e.stopPropagation();
      const fsBtn = player && player.querySelector('.ytp-fullscreen-button');
      if (fsBtn) {
        fsBtn.click();
      } else if (document.fullscreenElement) {
        document.exitFullscreen().catch(() => {});
      } else {
        (player || video).requestFullscreen().catch(() => {});
      }
    }
  }, true);
})();"#;

pub const MINI_CALCULATOR_SCRIPT: &str = r#"(() => {
  const existing = document.getElementById('__swarm_mini_calc');
  if (existing) {
    if (existing.style.display === 'none') {
      existing.style.display = 'flex';
      const inp = existing.querySelector('input');
      if (inp) { inp.focus(); inp.select(); }
    } else {
      existing.remove();
    }
    return;
  }

  const safeEval = (expr) => {
    const cleaned = String(expr || '')
      .replace(/\s+/g, '')
      .replace(/,/g, '')
      .replace(/\^/g, '**')
      .replace(/×/g, '*')
      .replace(/÷/g, '/');
    if (!cleaned) return '';
    if (!/^[0-9+\-*/().%]+$/.test(cleaned)) return '';
    try {
      const val = Function('"use strict";return (' + cleaned + ')')();
      if (typeof val !== 'number' || !Number.isFinite(val)) return '';
      return String(Math.round(val * 1e10) / 1e10);
    } catch (_) {
      return '';
    }
  };

  const wrap = document.createElement('div');
  wrap.id = '__swarm_mini_calc';
  wrap.style.cssText = 'position:fixed;top:64px;right:24px;z-index:2147483647;width:270px;display:flex;flex-direction:column;gap:8px;padding:12px;border-radius:14px;background:rgba(12,15,24,0.88);backdrop-filter:blur(14px);color:#f3f4f6;border:1px solid rgba(145,70,255,0.45);box-shadow:0 18px 42px rgba(0,0,0,0.62);font:500 13px "Segoe UI",system-ui,sans-serif;user-select:none;';

  const hdr = document.createElement('div');
  hdr.style.cssText = 'display:flex;align-items:center;justify-content:space-between;cursor:grab;padding-bottom:4px;border-bottom:1px solid rgba(255,255,255,0.09);';
  hdr.innerHTML = '<span style="font-size:12px;font-weight:700;letter-spacing:.2px;color:#c4b5fd;">Swarm Calc <span style="font-weight:500;color:#64748b;">(Alt+C)</span></span><button data-act="close" title="Close (Esc)" style="background:transparent;border:0;color:#94a3b8;cursor:pointer;font-size:14px;padding:0 4px;">✕</button>';

  const inp = document.createElement('input');
  inp.type = 'text';
  inp.placeholder = 'e.g. (120 * 1.14) / 3';
  inp.autocomplete = 'off';
  inp.spellcheck = false;
  inp.style.cssText = 'width:100%;box-sizing:border-box;background:rgba(0,0,0,0.45);color:#f8fafc;border:1px solid rgba(255,255,255,0.14);border-radius:9px;padding:8px 10px;outline:none;font:600 14px "Cascadia Code","Consolas",monospace;';

  const res = document.createElement('div');
  res.style.cssText = 'min-height:24px;display:flex;align-items:center;justify-content:space-between;padding:4px 8px;border-radius:8px;background:rgba(145,70,255,0.12);border:1px solid rgba(145,70,255,0.22);font:700 15px "Cascadia Code","Consolas",monospace;color:#53fc18;cursor:pointer;';
  res.title = 'Click to copy result';
  res.textContent = '0';

  const histBox = document.createElement('div');
  histBox.style.cssText = 'display:flex;flex-direction:column;gap:3px;max-height:92px;overflow:hidden;';

  const history = [];
  const renderHist = () => {
    histBox.textContent = '';
    for (const item of history.slice(0, 4)) {
      const row = document.createElement('div');
      row.style.cssText = 'display:flex;justify-content:space-between;gap:8px;font-size:11px;color:#94a3b8;cursor:pointer;padding:2px 4px;border-radius:5px;';
      row.innerHTML = '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">' + item.e.replace(/</g,'&lt;') + '</span><span style="color:#e2e8f0;font-weight:700;">' + item.v + '</span>';
      row.onclick = () => { inp.value = item.v; res.textContent = item.v; inp.focus(); };
      histBox.appendChild(row);
    }
  };

  inp.addEventListener('input', () => {
    const out = safeEval(inp.value);
    res.textContent = out || (inp.value.trim() ? '…' : '0');
  });

  inp.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      wrap.remove();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const out = safeEval(inp.value);
      if (out) {
        history.unshift({ e: inp.value.trim(), v: out });
        renderHist();
        inp.value = out;
        res.textContent = out;
        try { navigator.clipboard.writeText(out); } catch (_) {}
      }
    }
  });

  res.onclick = () => {
    const val = res.textContent;
    if (val && val !== '…') {
      try { navigator.clipboard.writeText(val); } catch (_) {}
      const prev = res.style.color;
      res.style.color = '#ffffff';
      setTimeout(() => { res.style.color = prev; }, 180);
    }
  };

  hdr.querySelector('[data-act="close"]').onclick = () => wrap.remove();

  // Dragging
  hdr.addEventListener('pointerdown', (e) => {
    if (e.target && e.target.getAttribute && e.target.getAttribute('data-act') === 'close') return;
    e.preventDefault();
    const r = wrap.getBoundingClientRect();
    const ox = e.clientX - r.left;
    const oy = e.clientY - r.top;
    hdr.setPointerCapture(e.pointerId);
    const onMove = (ev) => {
      wrap.style.left = Math.max(8, Math.min(window.innerWidth - wrap.offsetWidth - 8, ev.clientX - ox)) + 'px';
      wrap.style.top = Math.max(8, Math.min(window.innerHeight - wrap.offsetHeight - 8, ev.clientY - oy)) + 'px';
      wrap.style.right = 'auto';
    };
    const onUp = () => {
      hdr.removeEventListener('pointermove', onMove);
      hdr.removeEventListener('pointerup', onUp);
    };
    hdr.addEventListener('pointermove', onMove);
    hdr.addEventListener('pointerup', onUp);
  });

  wrap.append(hdr, inp, res, histBox);
  (document.body || document.documentElement).appendChild(wrap);
  inp.focus();
})();"#;

pub const SCRATCHPAD_SCRIPT: &str = r#"(() => {
  const existing = document.getElementById('__swarm_scratchpad');
  if (existing) { existing.remove(); return; }

  const KEY = 'swarm_scratchpad_' + (location.hostname || 'global');
  const wrap = document.createElement('div');
  wrap.id = '__swarm_scratchpad';
  wrap.style.cssText = 'position:fixed;bottom:24px;right:24px;z-index:2147483647;width:300px;height:210px;display:flex;flex-direction:column;gap:6px;padding:10px;border-radius:14px;background:rgba(12,15,24,0.90);backdrop-filter:blur(14px);color:#f3f4f6;border:1px solid rgba(83,252,24,0.35);box-shadow:0 18px 42px rgba(0,0,0,0.62);font:500 13px "Segoe UI",system-ui,sans-serif;';

  const hdr = document.createElement('div');
  hdr.style.cssText = 'display:flex;align-items:center;justify-content:space-between;cursor:grab;padding-bottom:4px;border-bottom:1px solid rgba(255,255,255,0.09);';
  hdr.innerHTML = '<span style="font-size:12px;font-weight:700;color:#86efac;">Swarm Notes <span style="font-weight:500;color:#64748b;">(Alt+N)</span></span><button data-act="close" title="Close (Esc)" style="background:transparent;border:0;color:#94a3b8;cursor:pointer;font-size:14px;padding:0 4px;">✕</button>';

  const area = document.createElement('textarea');
  area.placeholder = 'Quick note for this site (auto-saved locally)...';
  area.spellcheck = false;
  area.style.cssText = 'flex:1;width:100%;box-sizing:border-box;resize:none;background:rgba(0,0,0,0.40);color:#e2e8f0;border:1px solid rgba(255,255,255,0.12);border-radius:9px;padding:8px;outline:none;font:500 12.5px "Segoe UI",system-ui,sans-serif;line-height:1.45;';
  try { area.value = localStorage.getItem(KEY) || ''; } catch (_) {}

  area.addEventListener('input', () => {
    try { localStorage.setItem(KEY, area.value); } catch (_) {}
  });
  area.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { e.preventDefault(); wrap.remove(); }
  });
  hdr.querySelector('[data-act="close"]').onclick = () => wrap.remove();

  hdr.addEventListener('pointerdown', (e) => {
    if (e.target && e.target.getAttribute && e.target.getAttribute('data-act') === 'close') return;
    e.preventDefault();
    const r = wrap.getBoundingClientRect();
    const ox = e.clientX - r.left;
    const oy = e.clientY - r.top;
    hdr.setPointerCapture(e.pointerId);
    const onMove = (ev) => {
      wrap.style.left = Math.max(8, Math.min(window.innerWidth - wrap.offsetWidth - 8, ev.clientX - ox)) + 'px';
      wrap.style.top = Math.max(8, Math.min(window.innerHeight - wrap.offsetHeight - 8, ev.clientY - oy)) + 'px';
      wrap.style.right = 'auto';
      wrap.style.bottom = 'auto';
    };
    const onUp = () => {
      hdr.removeEventListener('pointermove', onMove);
      hdr.removeEventListener('pointerup', onUp);
    };
    hdr.addEventListener('pointermove', onMove);
    hdr.addEventListener('pointerup', onUp);
  });

  wrap.append(hdr, area);
  (document.body || document.documentElement).appendChild(wrap);
  area.focus();
})();"#;

pub const SHIFT_SCROLL_VOLUME_SCRIPT: &str = r#"(() => {
  if (window.__swarmShiftScrollVol) return;
  window.__swarmShiftScrollVol = true;

  const showHud = (pct) => {
    let el = document.getElementById('__swarm_vol_hud');
    if (!el) {
      el = document.createElement('div');
      el.id = '__swarm_vol_hud';
      el.style.cssText = 'position:fixed;top:24px;left:50%;transform:translateX(-50%);z-index:2147483647;background:rgba(12,15,24,0.88);backdrop-filter:blur(8px);color:#f8fafc;border:1px solid rgba(145,70,255,0.55);border-radius:999px;padding:6px 14px;font:700 12.5px "Segoe UI",system-ui,sans-serif;pointer-events:none;transition:opacity 160ms ease;';
      (document.body || document.documentElement).appendChild(el);
    }
    el.textContent = 'Volume ' + pct + '%';
    el.style.opacity = '1';
    clearTimeout(el.__t);
    el.__t = setTimeout(() => { el.style.opacity = '0'; }, 900);
  };

  window.addEventListener('wheel', (e) => {
    if (!e.shiftKey) return;
    const t = e.target && e.target.closest ? e.target : null;
    if (!t) return;
    const vid = t.closest('video, audio') ||
      (t.closest('.video-player, .html5-video-player') ? document.querySelector('video') : null);
    if (!vid) return;
    e.preventDefault();
    e.stopPropagation();
    const delta = e.deltaY < 0 ? 0.05 : -0.05;
    const next = Math.max(0, Math.min(1, (vid.volume || 0) + delta));
    vid.muted = next === 0;
    vid.volume = next;
    showHud(Math.round(next * 100));
  }, { passive: false, capture: true });
})();"#;

pub const TOGGLE_MUTE_MEDIA_SCRIPT: &str = r#"(() => {
  const els = Array.from(document.querySelectorAll('video, audio'));
  if (!els.length) return;
  const anyUnmuted = els.some(m => !m.muted);
  els.forEach(m => { m.muted = anyUnmuted; });
  let el = document.getElementById('__swarm_vol_hud');
  if (!el) {
    el = document.createElement('div');
    el.id = '__swarm_vol_hud';
    el.style.cssText = 'position:fixed;top:24px;left:50%;transform:translateX(-50%);z-index:2147483647;background:rgba(12,15,24,0.88);backdrop-filter:blur(8px);color:#f8fafc;border:1px solid rgba(145,70,255,0.55);border-radius:999px;padding:6px 14px;font:700 12.5px "Segoe UI",system-ui,sans-serif;pointer-events:none;transition:opacity 160ms ease;';
    (document.body || document.documentElement).appendChild(el);
  }
  el.textContent = anyUnmuted ? 'Muted (Alt+M)' : 'Unmuted (Alt+M)';
  el.style.opacity = '1';
  clearTimeout(el.__t);
  el.__t = setTimeout(() => { el.style.opacity = '0'; }, 1000);
})();"#;

pub const CYCLE_SPEED_SCRIPT: &str = r#"(() => {
  const els = Array.from(document.querySelectorAll('video, audio'));
  if (!els.length) return;
  const SPEEDS = [1, 1.25, 1.5, 2];
  const cur = els[0].playbackRate || 1;
  const idx = SPEEDS.findIndex(s => Math.abs(s - cur) < 0.05);
  const next = SPEEDS[(idx + 1) % SPEEDS.length];
  els.forEach(m => { try { m.playbackRate = next; } catch (_) {} });
  let el = document.getElementById('__swarm_vol_hud');
  if (!el) {
    el = document.createElement('div');
    el.id = '__swarm_vol_hud';
    el.style.cssText = 'position:fixed;top:24px;left:50%;transform:translateX(-50%);z-index:2147483647;background:rgba(12,15,24,0.88);backdrop-filter:blur(8px);color:#f8fafc;border:1px solid rgba(83,252,24,0.45);border-radius:999px;padding:6px 14px;font:700 12.5px "Segoe UI",system-ui,sans-serif;pointer-events:none;transition:opacity 160ms ease;';
    (document.body || document.documentElement).appendChild(el);
  }
  el.textContent = 'Speed ' + next + 'x (Alt+S)';
  el.style.opacity = '1';
  clearTimeout(el.__t);
  el.__t = setTimeout(() => { el.style.opacity = '0'; }, 1000);
})();"#;

pub fn typing_sfx_script(pack: &str, volume: u8) -> String {
    let pack_safe = match pack {
        "juicer" | "mechanical" | "glass" | "cyber" | "soft" => pack,
        _ => "soft",
    };
    let vol = volume.min(100);
    format!(
        r#"(() => {{
  window.__swarmTypeCfg = {{ pack: "{pack_safe}", vol: {vol} }};
  if (window.__swarmTypeSfxBound) return;
  window.__swarmTypeSfxBound = true;
  let ctx = null;
  let noiseBuf = null;
  const getCtx = () => {{
    const Ctx = window.AudioContext || window.webkitAudioContext;
    if (!Ctx) return null;
    if (!ctx) ctx = new Ctx();
    if (ctx.state === 'suspended') ctx.resume().catch(() => {{}});
    if (!noiseBuf) {{
      const len = Math.floor(ctx.sampleRate * 0.045);
      noiseBuf = ctx.createBuffer(1, len, ctx.sampleRate);
      const ch = noiseBuf.getChannelData(0);
      for (let i = 0; i < len; i++) ch[i] = (Math.random() * 2 - 1) * Math.exp(-i / (len * 0.28));
    }}
    return ctx;
  }};
  const playKey = (key) => {{
    const cfg = window.__swarmTypeCfg;
    if (!cfg || !cfg.vol) return;
    const c = getCtx();
    if (!c) return;
    const now = c.currentTime;
    const v = Math.max(0.005, Math.min(1, cfg.vol / 100)) * 0.24;
    const pack = cfg.pack || 'soft';
    const isBig = key === 'Enter' || key === ' ';
    const isBack = key === 'Backspace';
    const jitter = 0.92 + Math.random() * 0.16;

    // Short tactile noise burst for mechanical/juicer keycap click
    if (pack === 'juicer' || pack === 'mechanical') {{
      const src = c.createBufferSource();
      src.buffer = noiseBuf;
      const flt = c.createBiquadFilter();
      flt.type = 'bandpass';
      flt.frequency.setValueAtTime((pack === 'juicer' ? (isBig ? 1400 : 2400) : (isBig ? 1800 : 3200)) * jitter, now);
      flt.Q.setValueAtTime(1.8, now);
      const ng = c.createGain();
      ng.gain.setValueAtTime(v * (isBig ? 1.15 : 0.85), now);
      ng.gain.exponentialRampToValueAtTime(0.0001, now + (isBig ? 0.038 : 0.024));
      src.connect(flt); flt.connect(ng); ng.connect(c.destination);
      src.start(now);
    }}

    // Body thock / tone
    const osc = c.createOscillator();
    const g = c.createGain();
    if (pack === 'juicer') {{
      osc.type = isBig ? 'triangle' : 'sine';
      const f0 = (isBig ? 155 : isBack ? 195 : 235) * jitter;
      const f1 = (isBig ? 58 : 88) * jitter;
      osc.frequency.setValueAtTime(f0, now);
      osc.frequency.exponentialRampToValueAtTime(f1, now + (isBig ? 0.065 : 0.036));
      g.gain.setValueAtTime(v * (isBig ? 1.2 : 0.72), now);
      g.gain.exponentialRampToValueAtTime(0.0001, now + (isBig ? 0.072 : 0.04));
      osc.connect(g); g.connect(c.destination);
      osc.start(now); osc.stop(now + 0.076);
    }} else if (pack === 'mechanical') {{
      osc.type = 'triangle';
      osc.frequency.setValueAtTime((isBig ? 190 : 310) * jitter, now);
      osc.frequency.exponentialRampToValueAtTime(95, now + 0.026);
      g.gain.setValueAtTime(v * 0.65, now);
      g.gain.exponentialRampToValueAtTime(0.0001, now + 0.03);
      osc.connect(g); g.connect(c.destination);
      osc.start(now); osc.stop(now + 0.035);
    }} else if (pack === 'glass') {{
      osc.type = 'sine';
      osc.frequency.setValueAtTime((isBig ? 740 : isBack ? 620 : 1080) * jitter, now);
      osc.frequency.exponentialRampToValueAtTime((isBig ? 520 : 880) * jitter, now + 0.032);
      g.gain.setValueAtTime(v * 0.45, now);
      g.gain.exponentialRampToValueAtTime(0.0001, now + 0.036);
      osc.connect(g); g.connect(c.destination);
      osc.start(now); osc.stop(now + 0.04);
    }} else if (pack === 'cyber') {{
      osc.type = 'sawtooth';
      osc.frequency.setValueAtTime((isBig ? 320 : isBack ? 260 : 540) * jitter, now);
      osc.frequency.exponentialRampToValueAtTime((isBig ? 160 : 410) * jitter, now + 0.03);
      g.gain.setValueAtTime(v * 0.32, now);
      g.gain.exponentialRampToValueAtTime(0.0001, now + 0.034);
      osc.connect(g); g.connect(c.destination);
      osc.start(now); osc.stop(now + 0.038);
    }} else {{
      osc.type = 'sine';
      osc.frequency.setValueAtTime((isBig ? 185 : isBack ? 210 : 280) * jitter, now);
      osc.frequency.exponentialRampToValueAtTime(110, now + 0.026);
      g.gain.setValueAtTime(v * 0.42, now);
      g.gain.exponentialRampToValueAtTime(0.0001, now + 0.03);
      osc.connect(g); g.connect(c.destination);
      osc.start(now); osc.stop(now + 0.034);
    }}
  }};

  window.addEventListener('keydown', (e) => {{
    if (e.repeat || e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key.length > 1 && e.key !== 'Backspace' && e.key !== 'Enter') return;
    const t = e.target;
    const editable = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable);
    if (!editable) return;
    playKey(e.key);
  }}, true);
}})();"#
    )
}
