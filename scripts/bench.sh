#!/bin/sh
# Runs Ara's built-in benchmark against the release build and writes
# perf/bench.md. Usage: scripts/bench.sh
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
bin="$root/target/release/bundle/macos/Ara.app/Contents/MacOS/ara"
[ -x "$bin" ] || bin="$root/target/release/ara"
data="$(mktemp -d)"
mkdir -p perf
ARA_BENCH=1 ARA_DATA_DIR="$data" ARA_BENCH_OUT="$root/perf/bench.md" "$bin" >/dev/null 2>&1
rm -rf "$data"
cat perf/bench.md
