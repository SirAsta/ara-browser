//! Air Traffic Control: route URLs to a Space, Profile and surface.
//!
//! Ids are plain `u64` so this crate stays independent of the kernel.

use regex::Regex;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Matcher {
    /// `example.com` (exact) or `*.example.com` (apex and any subdomain).
    Host(String),
    /// A literal URL prefix.
    Prefix(String),
    /// A regular expression tested against the full URL.
    Regex(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpenAs {
    Tab,
    Peek,
    LittleWindow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub matcher: Matcher,
    pub space: u64,
    pub profile: Option<u64>,
    pub open_as: OpenAs,
    pub background: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("rule {index}: invalid regex: {message}")]
    BadRegex { index: usize, message: String },
}

enum Compiled {
    Host { domain: String, subdomains: bool },
    Prefix(String),
    Regex(Regex),
}

impl Compiled {
    fn matches(&self, u: &Url) -> bool {
        match self {
            Compiled::Host { domain, subdomains } => {
                let host = u.host_str().unwrap_or("").to_ascii_lowercase();
                host == *domain || (*subdomains && host.ends_with(&format!(".{domain}")))
            }
            Compiled::Prefix(p) => u.as_str().starts_with(p.as_str()),
            Compiled::Regex(r) => r.is_match(u.as_str()),
        }
    }
}

/// An ordered rule list. The first matching rule wins.
#[derive(Default)]
pub struct Router {
    rules: Vec<(Rule, Compiled)>,
}

impl Router {
    pub fn new(rules: Vec<Rule>) -> Result<Router, RuleError> {
        let compiled = rules
            .into_iter()
            .enumerate()
            .map(|(index, rule)| {
                let c = match &rule.matcher {
                    Matcher::Host(h) => {
                        let h = h.trim().to_ascii_lowercase();
                        match h.strip_prefix("*.") {
                            Some(d) => Compiled::Host {
                                domain: d.into(),
                                subdomains: true,
                            },
                            None => Compiled::Host {
                                domain: h,
                                subdomains: false,
                            },
                        }
                    }
                    Matcher::Prefix(p) => Compiled::Prefix(p.clone()),
                    Matcher::Regex(r) => {
                        Compiled::Regex(Regex::new(r).map_err(|e| RuleError::BadRegex {
                            index,
                            message: e.to_string(),
                        })?)
                    }
                };
                Ok((rule, c))
            })
            .collect::<Result<_, _>>()?;
        Ok(Router { rules: compiled })
    }

    pub fn route(&self, u: &Url) -> Option<&Rule> {
        self.rules
            .iter()
            .find(|(_, c)| c.matches(u))
            .map(|(r, _)| r)
    }

    pub fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.rules.iter().map(|(r, _)| r)
    }
}
