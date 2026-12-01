//! Where Chromium-family browsers keep their data on macOS, and how to ask
//! them for their open tabs.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Browser {
    pub id: &'static str,
    pub name: &'static str,
    /// The app's name for AppleScript.
    pub app: &'static str,
    /// Default profile folder, relative to ~/Library/Application Support.
    pub profile_dir: &'static str,
    /// Keychain (service, account) holding the Safe Storage password.
    pub safe_storage: (&'static str, &'static str),
}

pub const BROWSERS: &[Browser] = &[
    Browser {
        id: "dia",
        name: "Dia",
        app: "Dia",
        profile_dir: "Dia/User Data/Default",
        safe_storage: ("Dia Safe Storage", "Dia"),
    },
    Browser {
        id: "chrome",
        name: "Chrome",
        app: "Google Chrome",
        profile_dir: "Google/Chrome/Default",
        safe_storage: ("Chrome Safe Storage", "Chrome"),
    },
    Browser {
        id: "arc",
        name: "Arc",
        app: "Arc",
        profile_dir: "Arc/User Data/Default",
        safe_storage: ("Arc Safe Storage", "Arc"),
    },
    Browser {
        id: "brave",
        name: "Brave",
        app: "Brave Browser",
        profile_dir: "BraveSoftware/Brave-Browser/Default",
        safe_storage: ("Brave Safe Storage", "Brave"),
    },
    Browser {
        id: "edge",
        name: "Edge",
        app: "Microsoft Edge",
        profile_dir: "Microsoft Edge/Default",
        safe_storage: ("Microsoft Edge Safe Storage", "Microsoft Edge"),
    },
];

pub fn browser(id: &str) -> Option<&'static Browser> {
    BROWSERS.iter().find(|b| b.id == id)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenTab {
    pub url: String,
    pub title: String,
    pub pinned: bool,
}

/// AppleScript that lists every tab as "url<TAB>title<TAB>pinned" lines.
/// `with_pinned` adds Dia's isPinned property; other browsers lack it.
/// The separators are built outside the `tell` block: inside it, the word
/// `tab` means the browser's tab class, not a tab character.
pub fn tabs_script(app: &str, with_pinned: bool) -> String {
    let pinned = if with_pinned {
        "(isPinned of t as text)"
    } else {
        "\"false\""
    };
    format!(
        "set TB to character id 9\nset LF to character id 10\ntell application \"{app}\"\n set out to \"\"\n repeat with w in windows\n  repeat with t in tabs of w\n   set out to out & (URL of t) & TB & (title of t) & TB & {pinned} & LF\n  end repeat\n end repeat\n return out\nend tell"
    )
}

/// Undoes the old import bug that glued "tab<title>tab<pinned>" onto URLs.
/// Returns the real URL, or `None` if `url` doesn't look affected.
pub fn repair_glued_url(url: &str) -> Option<String> {
    let mut s = url.to_string();
    for _ in 0..2 {
        s = percent_encoding::percent_decode_str(&s)
            .decode_utf8_lossy()
            .into_owned();
    }
    let end = ["tabtrue", "tabfalse"]
        .iter()
        .find_map(|suffix| s.strip_suffix(suffix).map(|r| r.len()))?;
    let body = &s[..end];
    let mut from = 0;
    while let Some(i) = body[from..].find("tab").map(|i| i + from) {
        let (prefix, title) = (&body[..i], &body[i + 3..]);
        let titled = !title.is_empty()
            && (title.contains(' ')
                || title.contains('|')
                || title.chars().next().is_some_and(char::is_uppercase));
        if titled {
            if let Ok(u) = url::Url::parse(prefix) {
                if matches!(u.scheme(), "http" | "https") {
                    return Some(u.to_string());
                }
            }
        }
        from = i + 3;
    }
    None
}

/// Parses [`tabs_script`] output. Lines that aren't web pages are skipped.
pub fn parse_tab_lines(out: &str) -> Vec<OpenTab> {
    out.lines()
        .filter_map(|l| {
            let mut parts = l.split('\t');
            let url = parts.next()?.trim();
            if !url.starts_with("http") {
                return None;
            }
            let title = parts.next().unwrap_or("").trim().to_string();
            let pinned = parts.next().is_some_and(|p| p.trim() == "true");
            Some(OpenTab {
                url: url.into(),
                title,
                pinned,
            })
        })
        .collect()
}
