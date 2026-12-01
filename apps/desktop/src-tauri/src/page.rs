//! The script injected into every page, and the tiny `ara://` message
//! channel it uses to talk to the shell. Pages get no Tauri IPC at all; the
//! only things they can ask for are harmless (peek a link, open a link).

use serde::Deserialize;
use url::Url;

/// Injected at document start in every frame of every page webview.
pub const INIT_SCRIPT: &str = r#"
(() => {
  if (window.__araInit) return;
  window.__araInit = true;
  const top = window.top === window;
  const send = (cmd, params) => {
    const q = new URLSearchParams(params).toString();
    try { window.top.location.href = 'ara://' + cmd + '?' + q; } catch (_) {}
  };
  const linkOf = (e) => {
    const a = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!a) return null;
    const href = a.href;
    if (!/^https?:/i.test(href)) return null;
    return href;
  };
  document.addEventListener('click', (e) => {
    if (e.button !== 0) return;
    const href = linkOf(e);
    if (!href) return;
    if (e.shiftKey && !e.metaKey && !e.ctrlKey) {
      e.preventDefault(); e.stopImmediatePropagation();
      send('peek', { u: href });
      return;
    }
    if (e.metaKey || e.ctrlKey) {
      e.preventDefault(); e.stopImmediatePropagation();
      send('open', { u: href, bg: '1' });
      return;
    }
    if (top && window.__araPinnedHost) {
      try {
        const h = new URL(href).hostname.replace(/^www\./, '');
        const home = window.__araPinnedHost;
        const same = h === home || h.endsWith('.' + home) || home.endsWith('.' + h);
        if (!same) {
          e.preventDefault(); e.stopImmediatePropagation();
          send('open', { u: href });
        }
      } catch (_) {}
    }
  }, true);
  document.addEventListener('auxclick', (e) => {
    if (e.button !== 1) return;
    const href = linkOf(e);
    if (!href) return;
    e.preventDefault(); e.stopImmediatePropagation();
    send('open', { u: href, bg: '1' });
  }, true);
  if (top) {
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && window.__araPeek) { send('close-peek', {}); }
    }, true);
  }
})();
"#;

/// Evaluated periodically on visible tabs; returns page facts as JSON.
pub const POLL_SCRIPT: &str = r#"(() => {
  const icon = document.querySelector('link[rel~="icon"][href], link[rel="apple-touch-icon"][href]');
  const media = Array.from(document.querySelectorAll('video, audio'));
  return JSON.stringify({
    u: location.href,
    t: document.title,
    f: icon ? icon.href : (location.protocol.startsWith('http') ? location.origin + '/favicon.ico' : ''),
    a: media.some(m => !m.paused && !m.muted && m.volume > 0 && m.readyState > 2)
  });
})()"#;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct PageFacts {
    pub u: String,
    pub t: String,
    pub f: String,
    pub a: bool,
}

/// Parses the result of [`POLL_SCRIPT`]. Engines return the value JSON-encoded,
/// so the string may be wrapped once more.
pub fn parse_facts(raw: &str) -> Option<PageFacts> {
    if let Ok(f) = serde_json::from_str::<PageFacts>(raw) {
        return Some(f);
    }
    let inner: String = serde_json::from_str(raw).ok()?;
    serde_json::from_str(&inner).ok()
}

#[derive(Debug, Clone, PartialEq)]
pub enum PageMessage {
    Peek(String),
    Open {
        url: String,
        background: bool,
    },
    ClosePeek,
    /// The element zapper picked a CSS selector to hide on this site.
    Zap(String),
}

/// Decodes an `ara://` navigation sent by [`INIT_SCRIPT`]. Only http(s)
/// targets are accepted.
pub fn parse_message(u: &Url) -> Option<PageMessage> {
    if u.scheme() != "ara" {
        return None;
    }
    let param = |k: &str| {
        u.query_pairs()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.into_owned())
    };
    let target = || param("u").filter(|t| t.starts_with("http://") || t.starts_with("https://"));
    match u.host_str()? {
        "peek" => target().map(PageMessage::Peek),
        "open" => target().map(|url| PageMessage::Open {
            url,
            background: param("bg").as_deref() == Some("1"),
        }),
        "close-peek" => Some(PageMessage::ClosePeek),
        "zap" => param("s")
            .filter(|s| !s.is_empty() && s.len() < 512)
            .map(PageMessage::Zap),
        _ => None,
    }
}

/// Element picker for the zapper: highlights the hovered element and sends
/// a selector for the clicked one. Escape cancels.
pub const ZAP_SCRIPT: &str = r#"
(() => {
  if (window.__araZapping) return; window.__araZapping = true;
  const box = document.createElement('div');
  box.style.cssText = 'position:fixed;pointer-events:none;z-index:2147483647;background:rgba(232,176,75,.25);outline:2px solid #E8B04B;border-radius:4px;transition:all 60ms ease-out';
  document.documentElement.appendChild(box);
  const esc = (s) => (window.CSS && CSS.escape) ? CSS.escape(s) : s;
  const sel = (el) => {
    if (el.id && !/\d{3,}/.test(el.id)) return '#' + esc(el.id);
    const parts = [];
    while (el && el.nodeType === 1 && el !== document.body && parts.length < 4) {
      let p = el.tagName.toLowerCase();
      const cls = Array.from(el.classList).filter(c => !/\d{3,}|^(is|has)-/.test(c)).slice(0, 2);
      if (cls.length) p += '.' + cls.map(esc).join('.');
      else if (el.parentElement) {
        const sib = Array.from(el.parentElement.children).filter(c => c.tagName === el.tagName);
        if (sib.length > 1) p += ':nth-of-type(' + (sib.indexOf(el) + 1) + ')';
      }
      parts.unshift(p);
      if (el.id) { parts[0] = '#' + esc(el.id); break; }
      el = el.parentElement;
    }
    return parts.join(' > ');
  };
  let cur = null;
  const move = (e) => { cur = e.target; const r = cur.getBoundingClientRect(); Object.assign(box.style, { left: r.left + 'px', top: r.top + 'px', width: r.width + 'px', height: r.height + 'px' }); };
  const done = () => { window.__araZapping = false; box.remove(); document.removeEventListener('mousemove', move, true); document.removeEventListener('click', click, true); document.removeEventListener('keydown', key, true); };
  const click = (e) => { e.preventDefault(); e.stopImmediatePropagation(); const s = cur ? sel(cur) : ''; if (cur) cur.style.setProperty('display', 'none', 'important'); done(); if (s) window.top.location.href = 'ara://zap?' + new URLSearchParams({ s }); };
  const key = (e) => { if (e.key === 'Escape') { e.preventDefault(); done(); } };
  document.addEventListener('mousemove', move, true);
  document.addEventListener('click', click, true);
  document.addEventListener('keydown', key, true);
})();
"#;

/// JS that tells a page which host its pinned tab is anchored to, so
/// cross-site links open in Today instead of replacing the pinned page.
pub fn pinned_host_script(home: Option<&str>) -> String {
    let host = home.and_then(|h| Url::parse(h).ok()).and_then(|u| {
        u.host_str()
            .map(|h| h.trim_start_matches("www.").to_string())
    });
    match host {
        Some(h) => format!("window.__araPinnedHost = {};", serde_json::Value::String(h)),
        None => "window.__araPinnedHost = null;".into(),
    }
}

/// JS that installs (or replaces) Ara's cosmetic stylesheet.
pub fn cosmetic_script(css: &str) -> String {
    format!(
        "(() => {{ let s = document.getElementById('__ara_shield'); if (!s) {{ s = document.createElement('style'); s.id = '__ara_shield'; (document.head || document.documentElement).appendChild(s); }} s.textContent = {}; }})();",
        serde_json::Value::String(css.to_string())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_peek_and_open() {
        let u = Url::parse("ara://peek?u=https%3A%2F%2Fa.com%2Fx").unwrap();
        assert_eq!(
            parse_message(&u),
            Some(PageMessage::Peek("https://a.com/x".into()))
        );
        let u = Url::parse("ara://open?u=https%3A%2F%2Fb.com%2F&bg=1").unwrap();
        assert_eq!(
            parse_message(&u),
            Some(PageMessage::Open {
                url: "https://b.com/".into(),
                background: true
            })
        );
    }

    #[test]
    fn parses_zap_selector_and_rejects_empty() {
        let u = Url::parse("ara://zap?s=%23cookie-wall").unwrap();
        assert_eq!(
            parse_message(&u),
            Some(PageMessage::Zap("#cookie-wall".into()))
        );
        assert_eq!(parse_message(&Url::parse("ara://zap?s=").unwrap()), None);
    }

    #[test]
    fn rejects_non_http_targets_and_unknown_commands() {
        let u = Url::parse("ara://open?u=javascript%3Aalert(1)").unwrap();
        assert_eq!(parse_message(&u), None);
        let u = Url::parse("ara://format-disk?u=https%3A%2F%2Fa.com").unwrap();
        assert_eq!(parse_message(&u), None);
        assert_eq!(parse_message(&Url::parse("https://a.com/").unwrap()), None);
    }

    #[test]
    fn facts_parse_plain_and_double_encoded() {
        let plain = r#"{"u":"https://a.com/","t":"A","f":"","a":false}"#;
        assert_eq!(parse_facts(plain).unwrap().t, "A");
        let double = serde_json::to_string(plain).unwrap();
        assert_eq!(parse_facts(&double).unwrap().u, "https://a.com/");
        assert!(parse_facts("null").is_none());
    }

    #[test]
    fn pinned_host_strips_www() {
        assert_eq!(
            pinned_host_script(Some("https://www.notion.so/x")),
            "window.__araPinnedHost = \"notion.so\";"
        );
        assert_eq!(pinned_host_script(None), "window.__araPinnedHost = null;");
    }
}
