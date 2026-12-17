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
    let Ok(mut parsed) = Url::parse(raw) else {
        return raw.to_string();
    };
    if parsed.query().is_none() {
        return raw.to_string();
    }
    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| {
            let kl = k.to_lowercase();
            !kl.starts_with("utm_") && !TRACKING_PARAMS.contains(&kl.as_str())
        })
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();

    let orig_count = parsed.query_pairs().count();
    if kept.len() == orig_count {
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
    const vid = getVid();
    if (vid !== lastVid) {
      lastVid = vid;
      loadSegments(vid);
    }
    if (!vid || !segments.length) return;
    const video = document.querySelector('video');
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

  setInterval(tick, 450);
  window.addEventListener('yt-navigate-finish', () => { lastVid = null; tick(); });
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
  setInterval(tryClaim, 3000);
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
  if (!location.hostname.includes('youtube.com')) return;
  if (window.__swarmYtAdblockActive) return;
  window.__swarmYtAdblockActive = true;

  const AD_KEYS = ['adPlacements', 'playerAds', 'adSlots', 'adBreakHeartbeatParams', 'adBreakParams'];

  const pruneAds = (obj) => {
    if (!obj || typeof obj !== 'object') return obj;
    for (const k of AD_KEYS) {
      if (k in obj) {
        obj[k] = Array.isArray(obj[k]) ? [] : undefined;
        try { delete obj[k]; } catch (_) {}
      }
    }
    if (obj.playerResponse && typeof obj.playerResponse === 'object') {
      pruneAds(obj.playerResponse);
    }
    if (obj.auxiliaryUi && obj.auxiliaryUi.messageRenderers) {
      delete obj.auxiliaryUi.messageRenderers.enforcementMessageViewModel;
    }
    return obj;
  };

  // 1. Trap window.ytInitialPlayerResponse BEFORE YouTube's player reads it
  try {
    let _ytPlayerResp = window.ytInitialPlayerResponse ? pruneAds(window.ytInitialPlayerResponse) : undefined;
    Object.defineProperty(window, 'ytInitialPlayerResponse', {
      configurable: true,
      get() { return _ytPlayerResp; },
      set(v) { _ytPlayerResp = pruneAds(v); }
    });
  } catch (_) {}

  // 2. Wrap JSON.parse so inline player configs and SPA responses have ads stripped before parsing finishes
  try {
    const origParse = JSON.parse;
    JSON.parse = function(text, reviver) {
      const res = origParse.call(this, text, reviver);
      if (res && typeof res === 'object' && (res.adPlacements || res.playerAds || res.adSlots || res.playerResponse)) {
        pruneAds(res);
      }
      return res;
    };
  } catch (_) {}

  // 3. Intercept fetch() for /youtubei/v1/player and /youtubei/v1/next
  try {
    const origFetch = window.fetch;
    window.fetch = async function(input, init) {
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      const resp = await origFetch.apply(this, arguments);
      if (url.includes('/youtubei/v1/player') || url.includes('/youtubei/v1/next')) {
        try {
          const clone = resp.clone();
          const data = await clone.json();
          pruneAds(data);
          const body = JSON.stringify(data);
          return new Response(body, {
            status: resp.status,
            statusText: resp.statusText,
            headers: resp.headers
          });
        } catch (_) {}
      }
      return resp;
    };
  } catch (_) {}

  // 4. Hide all YouTube sponsored / sidebar / feed / overlay slots & prevent any ad frame flash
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
      ytd-ad-slot-renderer,
      ytd-in-feed-ad-layout-renderer,
      ytd-promoted-sparkles-web-renderer,
      ytd-promoted-sparkles-text-search-renderer,
      ytd-display-ad-renderer,
      ytd-banner-promo-renderer,
      ytd-companion-slot-renderer,
      ytd-action-companion-ad-renderer,
      ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"],
      #masthead-ad,
      #player-ads,
      .ytp-ad-overlay-container,
      .ytp-ad-image-overlay,
      .ytp-ad-text-overlay,
      .ytp-ad-module,
      .ytd-merch-shelf-renderer,
      tp-yt-paper-dialog:has(yt-mealbar-promo-renderer),
      .html5-video-player.ad-showing video {
        display: none !important;
      }
    `;
    (document.head || document.documentElement).appendChild(style);
  };
  injectCss();
  document.addEventListener('DOMContentLoaded', injectCss, { once: true });

  // 5. Silent fallback & auto-resume if YouTube ever forces a fallback ad
  let wasAd = false;
  let savedMuted = null;
  const tick = () => {
    injectCss();
    // Collapse any empty homepage grid cells left by ad slots so real videos slide into place
    document.querySelectorAll('ytd-rich-item-renderer').forEach(item => {
      if (item.querySelector('ytd-ad-slot-renderer, ytd-in-feed-ad-layout-renderer, ad-slot-renderer, ytd-display-ad-renderer')) {
        item.remove();
      }
    });
    const skipBtn = document.querySelector(
      '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-slot button'
    );
    if (skipBtn && typeof skipBtn.click === 'function') {
      try { skipBtn.click(); } catch (_) {}
    }

    const player = document.querySelector('.html5-video-player');
    const video = document.querySelector('video.html5-main-video');
    if (!player || !video) return;

    const adPlaying = player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting');
    if (adPlaying) {
      wasAd = true;
      if (savedMuted === null) savedMuted = video.muted;
      video.muted = true;
      if (Number.isFinite(video.duration) && video.duration > 0) {
        try { video.currentTime = video.duration; } catch (_) {}
      }
      try { video.playbackRate = 16; } catch (_) {}
    } else if (wasAd) {
      wasAd = false;
      if (savedMuted !== null) { video.muted = savedMuted; savedMuted = null; }
      try { video.playbackRate = 1; } catch (_) {}
      if (video.paused) {
        try { video.play().catch(() => {}); } catch (_) {}
      }
    }
  };

  setInterval(tick, 150);
  window.addEventListener('yt-navigate-finish', tick);
})();"#;


pub const YOUTUBE_AUTO_QUALITY_SCRIPT: &str = r#"(() => {
  if (!location.hostname.includes('youtube.com')) return;
  if (window.__swarmYtQualityActive) return;
  window.__swarmYtQualityActive = true;

  const ORDER = ['highres', 'hd2160', 'hd1440', 'hd1080', 'hd720', 'large', 'medium'];
  let appliedVid = null;

  const applyBest = () => {
    const vid = (() => { try { return new URLSearchParams(location.search).get('v'); } catch (_) { return null; } })();
    if (!vid || vid === appliedVid) return;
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
      appliedVid = vid;
    } catch (_) {}
  };

  setInterval(applyBest, 800);
  window.addEventListener('yt-navigate-finish', () => { appliedVid = null; setTimeout(applyBest, 400); });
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
