//! Ara Shield: network and cosmetic blocking on top of adblock-rust
//! (Brave's engine, MV2-grade), plus one-click site relax and a
//! per-site element zapper.

use std::collections::{BTreeMap, BTreeSet};

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;

/// Bundled filter lists, refreshed by `scripts/update-lists.sh`.
pub mod lists {
    pub const EASYLIST: &str = include_str!("../lists/easylist.txt");
    pub const EASYPRIVACY: &str = include_str!("../lists/easyprivacy.txt");
}

pub struct Shield {
    engine: Engine,
    sources: Vec<String>,
    relaxed: BTreeSet<String>,
    zaps: BTreeMap<String, Vec<String>>,
}

fn host_of(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()?
        .host_str()
        .map(|h| h.to_ascii_lowercase())
}

fn normalize_host(host: &str) -> String {
    host.trim().trim_start_matches("www.").to_ascii_lowercase()
}

impl Shield {
    /// Builds a shield from filter-list texts. Lines that fail to parse are skipped.
    pub fn from_lists(lists: &[&str]) -> Shield {
        let mut set = FilterSet::new(false);
        for l in lists {
            set.add_filter_list(l.to_string(), ParseOptions::default());
        }
        Shield {
            engine: Engine::new_with_filter_set(set),
            sources: lists.iter().map(|s| s.to_string()).collect(),
            relaxed: BTreeSet::new(),
            zaps: BTreeMap::new(),
        }
    }

    /// The default shield: EasyList + EasyPrivacy.
    pub fn bundled() -> Shield {
        Shield::from_lists(&[lists::EASYLIST, lists::EASYPRIVACY])
    }

    /// Copies the user's relaxed sites and zaps from `other`, so a shield
    /// built in the background can replace a placeholder without losing them.
    pub fn adopt_settings(&mut self, other: &Shield) {
        self.relaxed.extend(other.relaxed.iter().cloned());
        for (host, sels) in &other.zaps {
            for sel in sels {
                self.zap(host, sel);
            }
        }
    }

    /// True if `host` or any parent domain has been relaxed.
    pub fn is_relaxed(&self, host: &str) -> bool {
        let h = normalize_host(host);
        let mut cur = h.as_str();
        loop {
            if self.relaxed.contains(cur) {
                return true;
            }
            match cur.split_once('.') {
                Some((_, rest)) => cur = rest,
                _ => return false,
            }
        }
    }

    pub fn relax(&mut self, host: &str) {
        self.relaxed.insert(normalize_host(host));
    }

    pub fn unrelax(&mut self, host: &str) {
        self.relaxed.remove(&normalize_host(host));
    }

    pub fn relaxed_hosts(&self) -> impl Iterator<Item = &String> {
        self.relaxed.iter()
    }

    /// Whether a subresource request should be blocked.
    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str) -> bool {
        if host_of(source_url).is_some_and(|h| self.is_relaxed(&h)) {
            return false;
        }
        match Request::new(url, source_url, request_type, "GET") {
            Ok(req) => self.engine.check_network_request(&req).should_block(),
            Err(_) => false,
        }
    }

    /// Hides `selector` on `host` from now on.
    pub fn zap(&mut self, host: &str, selector: &str) {
        let list = self.zaps.entry(normalize_host(host)).or_default();
        if !list.iter().any(|s| s == selector) {
            list.push(selector.to_string());
        }
    }

    pub fn unzap_all(&mut self, host: &str) {
        self.zaps.remove(&normalize_host(host));
    }

    pub fn zaps_for(&self, host: &str) -> Vec<String> {
        self.zaps
            .get(&normalize_host(host))
            .cloned()
            .unwrap_or_default()
    }

    pub fn all_zaps(&self) -> &BTreeMap<String, Vec<String>> {
        &self.zaps
    }

    /// CSS to inject at document start for `page_url`. One rule per
    /// selector, so a single invalid selector can't void the rest.
    pub fn cosmetic_css(&self, page_url: &str) -> String {
        let host = host_of(page_url).unwrap_or_default();
        let mut selectors: Vec<String> = Vec::new();
        if !self.is_relaxed(&host) {
            let res = self.engine.url_cosmetic_resources(page_url);
            let mut list: Vec<String> = res.hide_selectors.into_iter().collect();
            list.sort();
            selectors.extend(list);
        }
        selectors.extend(self.zaps_for(&host));
        selectors
            .iter()
            .map(|s| format!("{s}{{display:none!important}}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Generic class/id hiding selectors for elements seen on the page.
    pub fn generic_selectors(
        &self,
        page_url: &str,
        classes: &[String],
        ids: &[String],
    ) -> Vec<String> {
        let host = host_of(page_url).unwrap_or_default();
        if self.is_relaxed(&host) {
            return vec![];
        }
        let res = self.engine.url_cosmetic_resources(page_url);
        if res.generichide {
            return vec![];
        }
        self.engine
            .hidden_class_id_selectors(classes, ids, &res.exceptions)
    }

    /// The lists compiled to Apple's WKContentRuleList JSON, with relaxed
    /// sites appended as `ignore-previous-rules`.
    pub fn content_rules_json(&self) -> String {
        self.rules_json(true)
    }

    /// Like [`Shield::content_rules_json`] but without cosmetic rules, which
    /// Ara injects itself. Much smaller and faster for WebKit to compile.
    pub fn network_rules_json(&self) -> String {
        self.rules_json(false)
    }

    /// A cheap snapshot of what the WebKit rules are built from, so callers
    /// can compile them without holding a lock on the Shield.
    pub fn rule_source(&self) -> RuleSource {
        RuleSource {
            sources: self.sources.clone(),
            relaxed: self.relaxed.iter().cloned().collect(),
        }
    }

    fn rules_json(&self, cosmetic: bool) -> String {
        self.rule_source().rules_json(cosmetic)
    }
}

/// Inputs for compiling WebKit content rules; see [`Shield::rule_source`].
#[derive(Debug, Clone)]
pub struct RuleSource {
    sources: Vec<String>,
    relaxed: Vec<String>,
}

impl RuleSource {
    /// Network-only rules (see [`Shield::network_rules_json`]).
    pub fn network_rules_json(&self) -> String {
        self.rules_json(false)
    }

    fn rules_json(&self, cosmetic: bool) -> String {
        let mut set = FilterSet::new(true);
        for l in &self.sources {
            set.add_filter_list(l.to_string(), ParseOptions::default());
        }
        let mut rules: Vec<serde_json::Value> = match set.into_content_blocking() {
            Ok((rules, _)) => rules
                .into_iter()
                .filter_map(|r| serde_json::to_value(r).ok())
                .filter(|r| cosmetic || r["action"]["type"] != "css-display-none")
                .collect(),
            Err(()) => vec![],
        };
        if !self.relaxed.is_empty() {
            let domains: Vec<String> = self.relaxed.iter().map(|h| format!("*{h}")).collect();
            rules.push(serde_json::json!({
                "trigger": { "url-filter": ".*", "if-domain": domains },
                "action": { "type": "ignore-previous-rules" }
            }));
        }
        serde_json::to_string(&rules).unwrap_or_else(|_| "[]".into())
    }
}
