#!/usr/bin/env bash
# Verify that the committed generated.rs / data.rs are byte-identical to a
# fresh run of emit_semantic_rust.js.  Runs entirely from committed inputs
# (JS compiler output + disassembler tables); no ROM, no network.
set -euo pipefail

cd "$(dirname "$0")/.."
SRC="crates/games/sabotage-semantic/src"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

SABOTAGE_RUST_OUT_DIR="$TMP" node tools/emit_semantic_rust.js

status=0
for f in generated.rs data.rs; do
  if ! cmp -s "$SRC/$f" "$TMP/$f"; then
    echo "MISMATCH: $SRC/$f is stale; re-run tools/emit_semantic_rust.js" >&2
    diff -u "$SRC/$f" "$TMP/$f" | head -40 >&2 || true
    status=1
  else
    echo "OK: $f matches generator output"
  fi
done
exit "$status"
