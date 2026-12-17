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

  // Hide all YouTube sponsored / sidebar / feed / overlay ad slots immediately
  const style = document.createElement('style');
  style.id = '__swarm_yt_adblock_css';
  style.textContent = `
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
    .ytd-merch-shelf-renderer,
    tp-yt-paper-dialog:has(yt-mealbar-promo-renderer) {
      display: none !important;
    }
  `;
  (document.head || document.documentElement).appendChild(style);

  let savedMuted = null;
  let savedRate = null;

  const tick = () => {
    // Auto-click Skip button
    const skipBtn = document.querySelector(
      '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-slot button'
    );
    if (skipBtn && typeof skipBtn.click === 'function') {
      try { skipBtn.click(); } catch (_) {}
    }

    // Fast-forward / mute active video ad
    const player = document.querySelector('.html5-video-player');
    const video = document.querySelector('video.html5-main-video');
    if (!player || !video) return;

    const adPlaying = player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting');
    if (adPlaying) {
      if (savedMuted === null) savedMuted = video.muted;
      if (savedRate === null) savedRate = video.playbackRate || 1;
      video.muted = true;
      if (Number.isFinite(video.duration) && video.duration > 0) {
        try {
          if (video.currentTime < video.duration - 0.1) {
            video.currentTime = video.duration;
          }
        } catch (_) {}
      }
      try { video.playbackRate = 16; } catch (_) {}
    } else if (savedMuted !== null || savedRate !== null) {
      if (savedMuted !== null) { video.muted = savedMuted; savedMuted = null; }
      if (savedRate !== null) { video.playbackRate = savedRate; savedRate = null; }
    }
  };

  setInterval(tick, 180);
  window.addEventListener('yt-navigate-finish', tick);
})();"#;
