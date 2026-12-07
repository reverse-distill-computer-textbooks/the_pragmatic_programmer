#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/pragmatic-runs.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
python3 runs.py >"$tmp/python.txt"
rustc --edition=2021 -D warnings runs.rs -o "$tmp/runs"
"$tmp/runs" >"$tmp/rust.txt"
diff -u "$tmp/python.txt" "$tmp/rust.txt"
cat "$tmp/python.txt"
