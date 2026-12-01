//! Command Bar ranking. Turns a query into an ordered list of things to do.
//! There are no AI items here, by design: the Command Bar goes places and
//! runs commands.

use ara_url::{classify_input, search_url, Input, SiteSearch};
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::Serialize;

#[derive(Debug, Clone)]
pub struct TabEntry {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub space: String,
}

#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub index: usize,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct CommandEntry {
    pub id: String,
    pub title: String,
    pub shortcut: Option<String>,
}

/// What the Command Bar can see. Tabs should be passed most-recent first.
#[derive(Debug, Clone, Default)]
pub struct Context {
    pub tabs: Vec<TabEntry>,
    pub archive: Vec<ArchiveEntry>,
    /// Most visited pages, most visited first.
    pub history: Vec<HistoryEntry>,
    pub site_searches: Vec<SiteSearch>,
    pub search_template: String,
    pub commands: Vec<CommandEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Item {
    Navigate {
        url: String,
    },
    Search {
        q: String,
        url: String,
    },
    SiteSearch {
        keyword: String,
        name: String,
        q: String,
        url: String,
    },
    SwitchTab {
        id: u64,
        title: String,
        url: String,
        space: String,
    },
    OpenArchived {
        index: usize,
        title: String,
        url: String,
    },
    History {
        title: String,
        url: String,
    },
    Command {
        id: String,
        title: String,
        shortcut: Option<String>,
    },
}

const MAX_ITEMS: usize = 12;
const MAX_TABS: usize = 6;

fn site_search_item(s: &SiteSearch, q: &str) -> Item {
    Item::SiteSearch {
        keyword: s.keyword.clone(),
        name: s.name.clone(),
        q: q.into(),
        url: search_url(&s.template, q).to_string(),
    }
}

struct Fuzzy {
    matcher: Matcher,
    pattern: Pattern,
    buf: Vec<char>,
}

impl Fuzzy {
    fn new(q: &str) -> Fuzzy {
        Fuzzy {
            matcher: Matcher::new(Config::DEFAULT.match_paths()),
            pattern: Pattern::new(
                q,
                CaseMatching::Ignore,
                Normalization::Smart,
                AtomKind::Fuzzy,
            ),
            buf: Vec::new(),
        }
    }

    fn score(&mut self, hay: &str) -> Option<u32> {
        self.pattern
            .score(Utf32Str::new(hay, &mut self.buf), &mut self.matcher)
    }
}

/// Ranks Command Bar results for `query`. A tab character after a keyword
/// (`"g\trust"`) means the user pressed Tab to enter site-search mode.
pub fn rank(query: &str, ctx: &Context) -> Vec<Item> {
    if let Some((kw, q)) = query.split_once('\t') {
        let q = q.trim();
        return match ctx.site_searches.iter().find(|s| s.keyword == kw.trim()) {
            Some(s) if !q.is_empty() => vec![site_search_item(s, q)],
            Some(_) => vec![],
            None => rank(&format!("{kw} {q}"), ctx),
        };
    }

    let q = query.trim();
    if q.is_empty() {
        return ctx
            .tabs
            .iter()
            .take(MAX_ITEMS)
            .map(|t| Item::SwitchTab {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                space: t.space.clone(),
            })
            .collect();
    }

    let mut out = Vec::new();
    match classify_input(q) {
        Some(Input::Url(u)) => out.push(Item::Navigate { url: u.to_string() }),
        _ => {
            out.push(Item::Search {
                q: q.into(),
                url: search_url(&ctx.search_template, q).to_string(),
            });
            if let Some((kw, rest)) = q.split_once(' ') {
                if let Some(s) = ctx.site_searches.iter().find(|s| s.keyword == kw) {
                    if !rest.trim().is_empty() {
                        out.push(site_search_item(s, rest.trim()));
                    }
                }
            }
        }
    }

    let mut fz = Fuzzy::new(q);

    let mut tabs: Vec<(u32, &TabEntry)> = ctx
        .tabs
        .iter()
        .filter_map(|t| fz.score(&format!("{} {}", t.title, t.url)).map(|s| (s, t)))
        .collect();
    tabs.sort_by_key(|e| std::cmp::Reverse(e.0));
    out.extend(
        tabs.into_iter()
            .take(MAX_TABS)
            .map(|(_, t)| Item::SwitchTab {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                space: t.space.clone(),
            }),
    );

    let mut cmds: Vec<(u32, &CommandEntry)> = ctx
        .commands
        .iter()
        .filter_map(|c| fz.score(&c.title).map(|s| (s, c)))
        .collect();
    cmds.sort_by_key(|e| std::cmp::Reverse(e.0));
    out.extend(cmds.into_iter().take(4).map(|(_, c)| Item::Command {
        id: c.id.clone(),
        title: c.title.clone(),
        shortcut: c.shortcut.clone(),
    }));

    let mut arch: Vec<(u32, &ArchiveEntry)> = ctx
        .archive
        .iter()
        .filter_map(|a| fz.score(&format!("{} {}", a.title, a.url)).map(|s| (s, a)))
        .collect();
    arch.sort_by_key(|e| std::cmp::Reverse(e.0));
    out.extend(arch.into_iter().take(3).map(|(_, a)| Item::OpenArchived {
        index: a.index,
        title: a.title.clone(),
        url: a.url.clone(),
    }));

    let open: std::collections::HashSet<&str> = ctx.tabs.iter().map(|t| t.url.as_str()).collect();
    let mut hist: Vec<(u32, usize, &HistoryEntry)> = ctx
        .history
        .iter()
        .enumerate()
        .filter(|(_, h)| !open.contains(h.url.as_str()))
        .filter_map(|(i, h)| {
            fz.score(&format!("{} {}", h.title, h.url))
                .map(|s| (s, i, h))
        })
        .collect();
    // Better match first; among equals, the more visited (earlier) one.
    hist.sort_by_key(|(s, i, _)| (std::cmp::Reverse(*s), *i));
    out.extend(hist.into_iter().take(4).map(|(_, _, h)| Item::History {
        title: h.title.clone(),
        url: h.url.clone(),
    }));

    out.truncate(MAX_ITEMS);
    out
}
