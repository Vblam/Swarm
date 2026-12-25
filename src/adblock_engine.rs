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
    }

    pub fn is_whitelisted(&self, url: &str) -> bool {
        let host = extract_host(url);
        if host.is_empty() {
            return false;
        }
        self.whitelist.borrow().iter().any(|d| {
            host == *d
                || (host.len() > d.len()
                    && host.ends_with(d.as_str())
                    && host.as_bytes()[host.len() - d.len() - 1] == b'.')
        })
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
