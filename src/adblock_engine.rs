#![allow(dead_code)]
use crate::settings::data_dir;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

const DEFAULT_FILTERS: &str = include_str!("../assets/default_filters.txt");

#[derive(Clone)]
pub struct AdblockEngine {
    engine: Rc<RefCell<Engine>>,
    blocked_count: Rc<Cell<u64>>,
    filter_path: PathBuf,
    rule_count: Rc<Cell<usize>>,
    blocked_domains: Rc<RefCell<Vec<String>>>,
    enabled: Rc<Cell<bool>>,
    whitelist: Rc<RefCell<Vec<String>>>,
    cached_script: Rc<RefCell<Option<String>>>,
}

impl AdblockEngine {
    pub fn load() -> Self {
        let filter_path = data_dir().join("filters.txt");
        let rules_text = fs::read_to_string(&filter_path)
            .ok()
            .filter(|s| !s.contains("sentry.io") && !s.contains("usher.ttvnw.net"))
            .unwrap_or_else(|| {
                let _ = fs::write(&filter_path, DEFAULT_FILTERS);
                DEFAULT_FILTERS.to_string()
            });

        let rules = count_rules(&rules_text);
        let domains = extract_blocked_domains(&rules_text);
        let engine = build_engine(&rules_text);
        Self {
            engine: Rc::new(RefCell::new(engine)),
            blocked_count: Rc::new(Cell::new(0)),
            filter_path,
            rule_count: Rc::new(Cell::new(rules)),
            blocked_domains: Rc::new(RefCell::new(domains)),
            enabled: Rc::new(Cell::new(true)),
            whitelist: Rc::new(RefCell::new(Vec::new())),
            cached_script: Rc::new(RefCell::new(None)),
        }
    }

    pub fn load_fast() -> Self {
        let filter_path = data_dir().join("filters.txt");
        if !filter_path.exists() {
            let _ = fs::write(&filter_path, DEFAULT_FILTERS);
        }
        let rules = count_rules(DEFAULT_FILTERS);
        let domains = extract_blocked_domains(DEFAULT_FILTERS);
        let engine = build_engine(DEFAULT_FILTERS);
        Self {
            engine: Rc::new(RefCell::new(engine)),
            blocked_count: Rc::new(Cell::new(0)),
            filter_path,
            rule_count: Rc::new(Cell::new(rules)),
            blocked_domains: Rc::new(RefCell::new(domains)),
            enabled: Rc::new(Cell::new(true)),
            whitelist: Rc::new(RefCell::new(Vec::new())),
            cached_script: Rc::new(RefCell::new(None)),
        }
    }

    pub fn load_custom_rules_from_disk(&self) {
        if let Ok(rules_text) = fs::read_to_string(&self.filter_path) {
            if rules_text.len() > DEFAULT_FILTERS.len() + 64
                && !rules_text.contains("sentry.io")
                && !rules_text.contains("usher.ttvnw.net")
            {
                let rules = count_rules(&rules_text);
                let domains = extract_blocked_domains(&rules_text);
                let engine = build_engine(&rules_text);
                *self.engine.borrow_mut() = engine;
                self.rule_count.set(rules);
                *self.blocked_domains.borrow_mut() = domains;
                *self.cached_script.borrow_mut() = None;
            }
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }

    pub fn set_whitelist(&self, list: Vec<String>) {
        let mut clean = Vec::new();
        for item in list {
            let norm = normalize_host(&item);
            if !norm.is_empty() && !clean.contains(&norm) {
                clean.push(norm);
            }
        }
        *self.whitelist.borrow_mut() = clean;
        *self.cached_script.borrow_mut() = None;
    }

    pub fn whitelist(&self) -> Vec<String> {
        self.whitelist.borrow().clone()
    }

    pub fn is_whitelisted(&self, url: &str) -> bool {
        let host = extract_host(url);
        if host.is_empty() {
            return false;
        }
        self.whitelist
            .borrow()
            .iter()
            .any(|d| {
                host == *d
                    || (host.len() > d.len()
                        && host.ends_with(d.as_str())
                        && host.as_bytes()[host.len() - d.len() - 1] == b'.')
            })
    }

    /// Toggles Shields for a host. Returns true if Shields are now UP for this host,
    /// or false if the host was added to the whitelist (Shields DOWN).
    pub fn toggle_site(&self, raw_host: &str) -> bool {
        let host = normalize_host(raw_host);
        if host.is_empty() {
            return true;
        }
        let mut wl = self.whitelist.borrow_mut();
        let now_up = if let Some(pos) = wl.iter().position(|d| d == &host) {
            wl.remove(pos);
            true
        } else {
            wl.push(host);
            false
        };
        drop(wl);
        *self.cached_script.borrow_mut() = None;
        now_up
    }

    pub fn cached_page_script(&self) -> String {
        if let Some(s) = self.cached_script.borrow().as_ref() {
            return s.clone();
        }
        let built = self.build_page_script();
        *self.cached_script.borrow_mut() = Some(built.clone());
        built
    }

    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str) -> bool {
        if url.starts_with("swarm://")
            || url.starts_with("http://swarm.localhost")
            || url.starts_with("https://swarm.localhost")
            || url.starts_with("data:")
            || url.starts_with("about:")
        {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, request_type, "GET") else {
            return false;
        };
        let res = self.engine.borrow().check_network_request(&req);
        let matched = res.filter.is_some() && res.exception.is_none();
        if matched {
            self.blocked_count.set(self.blocked_count.get() + 1);
            true
        } else {
            false
        }
    }

    pub fn record_blocked(&self, count: u64) {
        self.blocked_count.set(self.blocked_count.get().saturating_add(count));
    }

    pub fn rule_count(&self) -> usize {
        self.rule_count.get()
    }

    /// Active cosmetic ad remover + third-party ad script/iframe blocker + YouTube ad skipper.
    /// Leaves Twitch/Kick internal API fetch calls untouched while still blocking external ad tags
    /// and counting every blocked ad element live in the toolbar shield badge.
    pub fn build_page_script(&self) -> String {
        let mut blocked_domains = self.blocked_domains.borrow().clone();
        for extra in [
            "doubleclick.net",
            "googlesyndication.com",
            "googleadservices.com",
            "googletagservices.com",
            "google-analytics.com",
            "googletagmanager.com",
            "amazon-adsystem.com",
            "scorecardresearch.com",
            "hotjar.com",
            "clarity.ms",
            "bat.bing.com",
            "analytics.tiktok.com",
            "criteo.com",
            "outbrain.com",
            "taboola.com",
            "pubmatic.com",
            "rubiconproject.com",
            "adnxs.com",
            "adsrvr.org",
            "moatads.com",
            "media.net",
            "popads.net",
            "popcash.net",
            "propellerads.com",
        ] {
            if !blocked_domains.iter().any(|d| d == extra) {
                blocked_domains.push(extra.to_string());
            }
        }
        let domains_json = serde_json::to_string(&blocked_domains).unwrap_or_else(|_| "[]".into());
        let whitelist_json = serde_json::to_string(&*self.whitelist.borrow()).unwrap_or_else(|_| "[]".into());
        format!(
            r#"(() => {{
  if (location.protocol !== 'http:' && location.protocol !== 'https:') return;
  if (window.__voltAdblockInit) return;
  window.__voltAdblockInit = true;

  const host = (location.hostname || '').toLowerCase();
  const VOLT_WHITELIST = {whitelist_json};
  if (VOLT_WHITELIST.some(d => d && (host === d || host.endsWith('.' + d)))) return;
  const isTwitch = host.includes('twitch.tv');
  const isKick = host.includes('kick.com');
  const isYouTube = host.includes('youtube.com');
  const isStrictAuth = host.includes('x.com') || host.includes('twitter.com')
    || host.includes('accounts.google.com') || host.includes('appleid.apple.com')
    || host.includes('login.live.com');
  if (isStrictAuth) return;
  const VOLT_BLOCK = {domains_json};
  const CSS_TEXT = `.adsbygoogle,.ad-banner,.ad-container,.ad-slot,.ad-wrapper,[id^="google_ads_"],[data-ad-slot],[aria-label="Advertisement"],ytd-display-ad-renderer,ytd-promoted-sparkles-web-renderer,ytd-ad-slot-renderer,ytd-banner-promo-renderer,ytd-in-feed-ad-layout-renderer,ytd-action-companion-ad-renderer,ytd-rich-item-renderer:has(ytd-ad-slot-renderer),#masthead-ad,.companion-ad-container,.ytp-ad-overlay-container,.ytp-ad-image-overlay,.ytp-ad-player-overlay-layout{{display:none!important;}}`;

  let adblockEnabled = true;
  let pendingHits = 0;
  let flushTimer = null;

  const reportHit = (n = 1) => {{
    if (!adblockEnabled || n <= 0) return;
    pendingHits += n;
    if (flushTimer) return;
    flushTimer = setTimeout(() => {{
      const count = pendingHits;
      pendingHits = 0;
      flushTimer = null;
      try {{
        if (window.ipc && count > 0) {{
          window.ipc.postMessage(JSON.stringify({{ cmd: 'ad_blocked', count }}));
        }}
      }} catch (_) {{}}
    }}, 300);
  }};

  const baseDomain = (hostname) => {{
    const parts = (hostname || '').toLowerCase().split('.').filter(Boolean);
    return parts.length >= 2 ? parts.slice(-2).join('.') : hostname.toLowerCase();
  }};
  const pageBase = baseDomain(host);

  const isBlocked = (u) => {{
    if (!u || typeof u !== 'string') return false;
    try {{
      const h = new URL(u, location.href).hostname.toLowerCase();
      if (!h || h === host || baseDomain(h) === pageBase) return false;
      return VOLT_BLOCK.some(d => h === d || h.endsWith('.' + d));
    }} catch (_) {{ return false; }}
  }};

  const injectCss = () => {{
    const parent = document.head || document.documentElement;
    if (!parent || document.getElementById('volt-adblock-css')) return;
    const s = document.createElement('style');
    s.id = 'volt-adblock-css';
    s.textContent = CSS_TEXT;
    parent.appendChild(s);
  }};

  const removeCss = () => {{
    const el = document.getElementById('volt-adblock-css');
    if (el) el.remove();
  }};

  window.__voltSetAdblock = (enabled) => {{
    adblockEnabled = !!enabled;
    if (adblockEnabled) {{ injectCss(); sweepNode(document); }}
    else removeCss();
  }};

  const AD_NODE_SEL = '.adsbygoogle,[id^="google_ads_"],[data-ad-slot],ytd-display-ad-renderer,ytd-ad-slot-renderer,ytd-in-feed-ad-layout-renderer,ytd-promoted-sparkles-web-renderer';

  const sweepNode = (root) => {{
    if (!adblockEnabled || !root || !root.querySelectorAll) return;
    let hits = 0;
    root.querySelectorAll('iframe[src], script[src], img[src]').forEach(el => {{
      if (el.dataset && el.dataset.voltBlk) return;
      const src = el.getAttribute('src');
      if (isBlocked(src)) {{
        if (el.dataset) el.dataset.voltBlk = '1';
        el.remove();
        hits++;
      }}
    }});
    root.querySelectorAll(AD_NODE_SEL).forEach(el => {{
      if (el.dataset && el.dataset.voltBlk) return;
      if (el.dataset) el.dataset.voltBlk = '1';
      el.style.setProperty('display', 'none', 'important');
      hits++;
    }});
    if (hits > 0) reportHit(hits);
  }};

  // YouTube smart ad skipper (mute + 16x + instant jump + restore)
  const startYouTubeSkipper = () => {{
    if (!isYouTube) return;
    let wasAdMuted = false;
    let prevMuted = false;
    setInterval(() => {{
      if (!adblockEnabled) return;
      const skipBtn = document.querySelector('.ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-skip-ad-button, button[id^="skip-button"], .ytp-ad-overlay-close-button');
      if (skipBtn) {{ try {{ skipBtn.click(); }} catch (_) {{}} reportHit(1); }}
      const player = document.querySelector('.html5-video-player.ad-showing, .html5-video-player.ad-interrupting');
      const video = document.querySelector('video');
      if (player && video) {{
        if (!wasAdMuted) {{ prevMuted = video.muted; wasAdMuted = true; }}
        video.muted = true;
        try {{ video.playbackRate = 16; }} catch (_) {{}}
        if (isFinite(video.duration) && video.duration > 0) {{
          video.currentTime = Math.max(video.currentTime, video.duration - 0.1);
        }}
        reportHit(1);
      }} else if (wasAdMuted && video) {{
        wasAdMuted = false;
        video.muted = prevMuted;
        try {{ video.playbackRate = 1; }} catch (_) {{}}
      }}
    }}, 200);
  }};

  // Count third-party ad/tracker resource requests observed by PerformanceObserver
  try {{
    const seen = new Set();
    const po = new PerformanceObserver(list => {{
      if (!adblockEnabled) return;
      let hits = 0;
      for (const entry of list.getEntries()) {{
        if (entry.name && !seen.has(entry.name) && isBlocked(entry.name)) {{
          seen.add(entry.name);
          hits++;
        }}
      }}
      if (hits > 0) reportHit(hits);
    }});
    po.observe({{ type: 'resource', buffered: true }});
  }} catch (_) {{}}

  const start = () => {{
    injectCss();
    sweepNode(document);
    startYouTubeSkipper();
    let pendingNodes = [];
    let sweepScheduled = false;
    const flushSweep = () => {{
      sweepScheduled = false;
      const batch = pendingNodes;
      pendingNodes = [];
      for (const n of batch) {{
        if (!n.isConnected) continue;
        sweepNode(n);
      }}
    }};
    const obs = new MutationObserver(mutations => {{
      if (!adblockEnabled) return;
      for (const m of mutations) {{
        for (const n of m.addedNodes) {{
          if (n.nodeType !== 1) continue;
          const tag = n.tagName;
          if ((tag === 'SCRIPT' || tag === 'IFRAME' || tag === 'IMG') && isBlocked(n.getAttribute && n.getAttribute('src'))) {{
            n.remove();
            reportHit(1);
          }} else if (n.firstElementChild) {{
            pendingNodes.push(n);
          }}
        }}
      }}
      if (pendingNodes.length > 0 && !sweepScheduled) {{
        sweepScheduled = true;
        requestAnimationFrame(flushSweep);
      }}
    }});
    obs.observe(document.documentElement, {{ childList: true, subtree: true }});
  }};

  if (document.readyState === 'loading') {{
    injectCss();
    document.addEventListener('DOMContentLoaded', start, {{ once: true }});
  }} else {{
    start();
  }}

  // Do NOT override window.fetch on streaming or OAuth/login domains so logins & streams never break
  const skipFetchOverride = isTwitch || isKick || isYouTube
    || host.includes('x.com') || host.includes('twitter.com')
    || host.includes('google.com') || host.includes('appleid.apple.com')
    || host.includes('login.live.com') || host.includes('discord.com');
  if (skipFetchOverride) return;

  const _fetch = window.fetch;
  if (typeof _fetch === 'function') {{
    window.fetch = function(input, init) {{
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      if (adblockEnabled && url && isBlocked(url)) {{
        reportHit(1);
        return Promise.resolve(new Response('{{}}', {{
          status: 200,
          headers: {{ 'Content-Type': 'application/json' }}
        }}));
      }}
      return _fetch.apply(this, arguments);
    }};
  }}

  const _xhrOpen = XMLHttpRequest.prototype.open;
  if (typeof _xhrOpen === 'function') {{
    XMLHttpRequest.prototype.open = function(method, url) {{
      if (adblockEnabled && typeof url === 'string' && isBlocked(url)) {{
        reportHit(1);
        return _xhrOpen.call(this, method, 'data:text/plain,', true);
      }}
      return _xhrOpen.apply(this, arguments);
    }};
  }}
}})();"#
        )
    }

    pub fn apply_remote_rules(&self, remote_rules: &str, source_url: &str) -> usize {
        let combined = format!("{DEFAULT_FILTERS}\n\n! Remote list ({source_url})\n{remote_rules}");
        let _ = fs::write(&self.filter_path, &combined);
        let rules = count_rules(&combined);
        *self.engine.borrow_mut() = build_engine(&combined);
        *self.blocked_domains.borrow_mut() = extract_blocked_domains(&combined);
        *self.cached_script.borrow_mut() = None;
        self.rule_count.set(rules);
        rules
    }

    pub fn blocked_total(&self) -> u64 {
        self.blocked_count.get()
    }
}

pub fn fetch_remote_filters(url: &str) -> Result<String, String> {
    let resp = ureq::get(url)
        .set("User-Agent", "SwarmBrowser/0.1")
        .call()
        .map_err(|e| format!("Failed to fetch filter list: {e}"))?;
    resp.into_string()
        .map_err(|e| format!("Failed to read filter list: {e}"))
}

fn count_rules(raw: &str) -> usize {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('!'))
        .count()
}

fn build_engine(raw: &str) -> Engine {
    let mut filter_set = FilterSet::new(false);
    filter_set.add_filter_list(raw.to_string(), ParseOptions::default());
    Engine::new_with_filter_set(filter_set)
}

fn extract_blocked_domains(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in raw.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('!') || line.starts_with("@@") {
            continue;
        }
        // Only extract pure domain-wide rules like `||ads.example.com^`
        // Ignore path rules (`||site.com/ads.js`) and modifier rules (`$third-party`, `$domain=`, `$popup`, etc.)
        // so the JS blocker never over-blocks whole sites or video CDNs.
        let Some(rest) = line.strip_prefix("||") else {
            continue;
        };
        let Some(domain) = rest.strip_suffix('^') else {
            continue;
        };
        if domain.is_empty()
            || domain.contains('/')
            || domain.contains('$')
            || domain.contains('*')
            || domain.contains('?')
            || !domain.contains('.')
        {
            continue;
        }
        let lower = domain.to_lowercase();
        if !out.contains(&lower) {
            out.push(lower);
            if out.len() >= 1500 {
                break;
            }
        }
    }
    out
}

pub fn normalize_host(raw: &str) -> String {
    let trimmed = raw.trim().to_lowercase();
    let trimmed = trimmed.strip_prefix("www.").unwrap_or(&trimmed);
    if trimmed.contains("://") {
        extract_host(trimmed)
    } else {
        trimmed.split('/').next().unwrap_or("").trim().to_string()
    }
}

pub fn extract_host(raw_url: &str) -> String {
    let Ok(parsed) = url::Url::parse(raw_url) else {
        return String::new();
    };
    let h = parsed.host_str().unwrap_or("").to_lowercase();
    h.strip_prefix("www.").unwrap_or(&h).to_string()
}
