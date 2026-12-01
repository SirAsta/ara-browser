//! Ara URL utilities: omnibox input classification, clean-URL stripping and site search.

use serde::{Deserialize, Serialize};
use url::{form_urlencoded, Url};

/// What the user typed into the Command Bar resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Url(Url),
    Search(String),
}

const DIRECT_SCHEMES: &[&str] = &[
    "http",
    "https",
    "file",
    "about",
    "data",
    "view-source",
    "ara",
    "mailto",
    "ftp",
    "blob",
];

/// Decides whether raw omnibox text is a URL to visit or a search query.
/// Returns `None` for blank input.
pub fn classify_input(raw: &str) -> Option<Input> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if s.chars().any(char::is_whitespace) {
        return Some(Input::Search(s.to_string()));
    }
    if let Ok(u) = Url::parse(s) {
        if DIRECT_SCHEMES.contains(&u.scheme()) {
            return Some(Input::Url(u));
        }
    }
    let host = host_part(s);
    let scheme = if is_local_host(host) {
        Some("http")
    } else if looks_like_domain(host) {
        Some("https")
    } else {
        None
    };
    if let Some(scheme) = scheme {
        if let Ok(u) = Url::parse(&format!("{scheme}://{s}")) {
            return Some(Input::Url(u));
        }
    }
    Some(Input::Search(s.to_string()))
}

fn host_part(s: &str) -> &str {
    let end = s.find(['/', '?', '#']).unwrap_or(s.len());
    let hostport = &s[..end];
    match hostport.rfind(':') {
        Some(i) if hostport[i + 1..].chars().all(|c| c.is_ascii_digit()) => &hostport[..i],
        _ => hostport,
    }
}

fn is_local_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host.ends_with(".localhost")
        || host.parse::<std::net::Ipv4Addr>().is_ok()
}

fn looks_like_domain(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|l| l.is_empty()) {
        return false;
    }
    let tld = labels[labels.len() - 1];
    tld.len() >= 2
        && tld.chars().all(|c| c.is_ascii_alphabetic())
        && labels
            .iter()
            .all(|l| l.chars().all(|c| c.is_alphanumeric() || c == '-'))
}

const TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "mc_eid",
    "mc_cid",
    "igshid",
    "yclid",
    "_hsenc",
    "_hsmi",
    "ref_src",
    "twclid",
    "ttclid",
    "li_fat_id",
    "mkt_tok",
    "oly_anon_id",
    "oly_enc_id",
    "vero_id",
    "wickedid",
    "_openstat",
    "srsltid",
];

/// Hosts where `si` is a share-tracking id rather than meaningful state.
const SI_HOSTS: &[&str] = &["youtube.com", "youtu.be", "open.spotify.com"];

fn host_matches(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

fn is_tracking_key(key: &str, host: &str) -> bool {
    let k = key.to_ascii_lowercase();
    k.starts_with("utm_")
        || TRACKING_PARAMS.contains(&k.as_str())
        || (k == "si" && SI_HOSTS.iter().any(|d| host_matches(host, d)))
}

fn unwrap_redirect(u: &Url) -> Option<Url> {
    let host = u.host_str()?;
    let key = if host.split('.').any(|l| l == "google") && u.path() == "/url" {
        ["q", "url"].as_slice()
    } else if (host == "l.facebook.com" || host == "lm.facebook.com") && u.path() == "/l.php" {
        ["u"].as_slice()
    } else {
        return None;
    };
    u.query_pairs()
        .find(|(k, _)| key.contains(&k.as_ref()))
        .and_then(|(_, v)| Url::parse(&v).ok())
        .filter(|t| matches!(t.scheme(), "http" | "https"))
}

/// Returns `u` with known tracking parameters removed and known redirect
/// wrappers unwrapped. Other parameters keep their order and encoding.
pub fn clean_url(u: &Url) -> Url {
    if let Some(target) = unwrap_redirect(u) {
        return clean_url(&target);
    }
    let Some(query) = u.query() else {
        return u.clone();
    };
    let host = u.host_str().unwrap_or("");
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            if pair.is_empty() {
                return false;
            }
            let raw_key = pair.split('=').next().unwrap_or("");
            let key: String = form_urlencoded::parse(raw_key.as_bytes())
                .next()
                .map(|(k, _)| k.into_owned())
                .unwrap_or_default();
            !is_tracking_key(&key, host)
        })
        .collect();
    let mut out = u.clone();
    if kept.is_empty() {
        out.set_query(None);
    } else {
        out.set_query(Some(&kept.join("&")));
    }
    out
}

/// A keyword-triggered site search, e.g. `g` → Google.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteSearch {
    pub keyword: String,
    pub name: String,
    /// URL template; `{q}` is replaced by the encoded query.
    pub template: String,
}

/// Builds a search URL from a template containing `{q}`.
pub fn search_url(engine_template: &str, q: &str) -> Url {
    let encoded: String = form_urlencoded::byte_serialize(q.as_bytes()).collect();
    let filled = engine_template.replace("{q}", &encoded);
    Url::parse(&filled).unwrap_or_else(|_| {
        Url::parse(&format!("https://www.google.com/search?q={encoded}")).expect("static url")
    })
}

/// The site searches Ara ships with. Users can add their own.
pub fn default_site_searches() -> Vec<SiteSearch> {
    [
        ("g", "Google", "https://www.google.com/search?q={q}"),
        ("ddg", "DuckDuckGo", "https://duckduckgo.com/?q={q}"),
        ("b", "Brave Search", "https://search.brave.com/search?q={q}"),
        ("k", "Kagi", "https://kagi.com/search?q={q}"),
        (
            "yt",
            "YouTube",
            "https://www.youtube.com/results?search_query={q}",
        ),
        ("gh", "GitHub", "https://github.com/search?q={q}"),
        (
            "w",
            "Wikipedia",
            "https://en.wikipedia.org/w/index.php?search={q}",
        ),
        (
            "maps",
            "Google Maps",
            "https://www.google.com/maps/search/{q}",
        ),
        (
            "mdn",
            "MDN",
            "https://developer.mozilla.org/en-US/search?q={q}",
        ),
        ("npm", "npm", "https://www.npmjs.com/search?q={q}"),
        ("crates", "crates.io", "https://crates.io/search?q={q}"),
        ("r", "Reddit", "https://www.reddit.com/search/?q={q}"),
        ("x", "X", "https://x.com/search?q={q}"),
        ("a", "Amazon", "https://www.amazon.com/s?k={q}"),
    ]
    .into_iter()
    .map(|(k, n, t)| SiteSearch {
        keyword: k.into(),
        name: n.into(),
        template: t.into(),
    })
    .collect()
}
