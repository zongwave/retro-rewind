#!/usr/bin/env bash
# Three-way frame-boundary differential for Sabotage:
#   Original  = JS interpreter running the user-supplied ROM
#   JS        = compiled JS + hand-written idiom layer bricks
#   Rust      = zero-ROM semantic core (generated stream + hand-written Rust)
#
# Usage: tools/three_way.sh [frames]
# Requires SABOTAGE_BIN to point at the user-supplied 14,080-byte image.
set -euo pipefail
cd "$(dirname "$0")/.."

FRAMES="${1:-2000}"
BIN="${SABOTAGE_BIN:-/tmp/sabotage_zip/Sabotage}"
TAPE="${SABOTAGE_TAPE:-../js/games/sabotage_js/evidence/tape.fuzz20000.json}"
OUT="${TMPDIR:-/tmp}/retro-rewind-three-way"
mkdir -p "$OUT"

if [[ ! -f "$BIN" ]]; then
  echo "missing ROM image: $BIN (set SABOTAGE_BIN)" >&2
  exit 2
fi
if [[ ! -f "$TAPE" ]]; then
  echo "missing tape: $TAPE (set SABOTAGE_TAPE)" >&2
  exit 2
fi
BIN="$(realpath "$BIN")"
TAPE="$(realpath "$TAPE")"
export PATH="$HOME/.cargo/bin:$PATH"

echo "== Original (ROM interpreter) =="
SABOTAGE_BIN="$BIN" node tools/emit_golden.js \
  --frames "$FRAMES" --mask-code --tape "$TAPE" --out "$OUT/original.json"

echo "== JS (compiled + idiom layer) =="
SABOTAGE_BIN="$BIN" node tools/emit_golden.js \
  --frames "$FRAMES" --compiled --idiom --tape "$TAPE" --out "$OUT/js-idiom.json"

echo "== Original vs JS =="
node tools/compare_goldens.js "$OUT/original.json" "$OUT/js-idiom.json"

echo "== Rust vs JS =="
SABOTAGE_GOLDEN="$OUT/js-idiom.json" SABOTAGE_TAPE="$TAPE" \
  cargo test -p sabotage-semantic --test golden -- --nocapture

echo "three-way differential: PASS ($FRAMES frames)"
