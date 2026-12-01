#!/bin/sh
# Measures Ara's memory with a 20-tab workload and appends a row to
# perf/results.csv. Usage: scripts/perf.sh [seconds-to-settle]
#
# Memory is the Ara process plus the growth in WebKit WebContent/Networking
# processes while Ara runs (WebKit helpers are XPC services, not children).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
settle="${1:-90}"
cd "$root"
(cd apps/desktop && pnpm build >/dev/null)
cargo build --release -p ara-desktop --features custom-protocol >/dev/null 2>&1
bin="$root/target/release/ara"

webkit_kb() {
  ps -axo rss=,comm= | awk '/com\.apple\.WebKit\.(WebContent|Networking|GPU)/ { s += $1 } END { print s + 0 }'
}

urls="https://en.wikipedia.org/wiki/Web_browser,https://news.ycombinator.com/,https://github.com/rust-lang/rust,https://doc.rust-lang.org/book/,https://developer.mozilla.org/en-US/docs/Web/CSS,https://www.bbc.com/news,https://www.theverge.com/,https://tauri.app/,https://www.reddit.com/r/rust/,https://stackoverflow.com/questions,https://www.youtube.com/,https://docs.github.com/en,https://www.nytimes.com/,https://arstechnica.com/,https://crates.io/,https://www.figma.com/,https://www.notion.so/,https://lobste.rs/,https://web.dev/,https://example.com/"

before=$(webkit_kb)
data="$(mktemp -d)"
start=$(date +%s)
ARA_DATA_DIR="$data" ARA_PERF_URLS="$urls" ARA_SLEEP_AFTER_MS=30000 "$bin" >/tmp/ara-perf.log 2>&1 &
pid=$!
sleep "$settle"
ara_kb=$(ps -o rss= -p "$pid" | tr -d ' ')
after=$(webkit_kb)
cpu=$(ps -o %cpu= -p "$pid" | tr -d ' ')
kill "$pid" 2>/dev/null || true
wait "$pid" 2>/dev/null || true
rm -rf "$data"

total_mb=$(( (ara_kb + after - before) / 1024 ))
mkdir -p perf
[ -f perf/results.csv ] || echo "date,commit,tabs,settle_s,ara_mb,webkit_delta_mb,total_mb,idle_cpu" > perf/results.csv
echo "$(date -u +%FT%TZ),$(git rev-parse --short HEAD),20,$settle,$((ara_kb/1024)),$(((after-before)/1024)),$total_mb,$cpu" >> perf/results.csv
tail -1 perf/results.csv
