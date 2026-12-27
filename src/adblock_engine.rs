use crate::settings::data_dir;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use std::sync::atomic::{AtomicBool, Ordering};

const DEFAULT_FILTERS: &str = include_str!("../assets/default_filters.txt");
static ADBLOCK_ENABLED_FAST: AtomicBool = AtomicBool::new(true);
static ADBLOCK_HAS_WHITELIST_FAST: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn is_enabled_fast() -> bool {
    ADBLOCK_ENABLED_FAST.load(Ordering::Relaxed)
}

#[inline]
pub fn has_whitelist_fast() -> bool {
    ADBLOCK_HAS_WHITELIST_FAST.load(Ordering::Relaxed)
}

#[derive(Clone)]
pub struct AdblockEngine {
    engine: Rc<RefCell<Engine>>,
    filter_path: PathBuf,
    enabled: Rc<Cell<bool>>,
    whitelist: Rc<RefCell<Vec<String>>>,
}

impl AdblockEngine {
    pub fn load_fast() -> Self {
        let filter_path = data_dir().join("filters.txt");
        if !filter_path.exists() {
            let _ = fs::write(&filter_path, DEFAULT_FILTERS);
        }
        let engine = build_engine(DEFAULT_FILTERS);
        ADBLOCK_ENABLED_FAST.store(true, Ordering::Relaxed);
        ADBLOCK_HAS_WHITELIST_FAST.store(false, Ordering::Relaxed);
        Self {
            engine: Rc::new(RefCell::new(engine)),
            filter_path,
            enabled: Rc::new(Cell::new(true)),
            whitelist: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn load_custom_rules_from_disk(&self) {
        if let Ok(rules_text) = fs::read_to_string(&self.filter_path) {
            if rules_text.len() > DEFAULT_FILTERS.len() + 64
                && !rules_text.contains("sentry.io")
                && !rules_text.contains("usher.ttvnw.net")
            {
                let engine = build_engine(&rules_text);
                *self.engine.borrow_mut() = engine;
            }
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
        ADBLOCK_ENABLED_FAST.store(enabled, Ordering::Relaxed);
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
        ADBLOCK_HAS_WHITELIST_FAST.store(!clean.is_empty(), Ordering::Relaxed);
        *self.whitelist.borrow_mut() = clean;
    }

    #[allow(dead_code)]
    pub fn has_whitelist(&self) -> bool {
        !self.whitelist.borrow().is_empty()
    }

    pub fn is_whitelisted_host(&self, host: &str) -> bool {
        if host.is_empty() {
            return false;
        }
        let wl = self.whitelist.borrow();
        if wl.is_empty() {
            return false;
        }
        let hb = host.as_bytes();
        wl.iter().any(|d| {
            let db = d.as_bytes();
            if hb.len() == db.len() {
                hb.eq_ignore_ascii_case(db)
            } else if hb.len() > db.len() {
                let start = hb.len() - db.len();
                hb[start - 1] == b'.' && hb[start..].eq_ignore_ascii_case(db)
            } else {
                false
            }
        })
    }

    pub fn is_whitelisted(&self, url: &str) -> bool {
        self.is_whitelisted_host(extract_host_slice(url))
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
        res.filter.is_some() && res.exception.is_none()
    }
}

fn build_engine(raw: &str) -> Engine {
    let mut filter_set = FilterSet::new(false);
    filter_set.add_filter_list(raw.to_string(), ParseOptions::default());
    Engine::new_with_filter_set(filter_set)
}

/// Zero-allocation host extractor for HTTP(S)/WS(S) URLs. Strips optional leading `www.`.
#[inline]
pub fn extract_host_slice(raw_url: &str) -> &str {
    let rest = if let Some((_, after_scheme)) = raw_url.split_once("://") {
        after_scheme
    } else {
        raw_url
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, h)| h)
        .unwrap_or(authority);
    let host = if let Some(after_open) = host_port.strip_prefix('[') {
        after_open.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host.len() > 4 && host.as_bytes()[..4].eq_ignore_ascii_case(b"www.") {
        &host[4..]
    } else {
        host
    }
}

pub fn normalize_host(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    extract_host_slice(trimmed).to_ascii_lowercase()
}

#[allow(dead_code)]
pub fn extract_host(raw_url: &str) -> String {
    extract_host_slice(raw_url).to_ascii_lowercase()
}
