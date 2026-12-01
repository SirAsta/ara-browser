#!/bin/sh
# Refreshes the filter lists bundled into ara-shield.
set -eu
dir="$(cd "$(dirname "$0")/.." && pwd)/crates/ara-shield/lists"
curl -fsSL https://easylist.to/easylist/easylist.txt -o "$dir/easylist.txt"
curl -fsSL https://easylist.to/easylist/easyprivacy.txt -o "$dir/easyprivacy.txt"
wc -l "$dir"/*.txt
