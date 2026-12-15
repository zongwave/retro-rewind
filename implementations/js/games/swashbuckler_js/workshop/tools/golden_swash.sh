#!/usr/bin/env bash
# golden_swash.sh — Swashbuckler 对拍一键：golden(共享层 crack 盘) ↔ ours(js/game.js)
# 用法:
#   SWASHBUCKLER_DSK=/path/to/Swashbuckler_crack.dsk bash golden_swash.sh [frames] [tape.json] [outprefix]
# 依赖共享层已装好 vendor（见 machines/apple2-golden/setup_golden.sh）。
set -eu
DIR="$(cd "$(dirname "$0")/.." && pwd)"
GOLDEN=../../../machines/apple2-golden
FRAMES="${1:-300}"
TAPE="${2:-}"
OUTP="${3:-/tmp/swash_audit}"
: "${SWASHBUCKLER_DSK:?请设 SWASHBUCKLER_DSK=<crack 盘绝对路径>}"
[ -z "$TAPE" ] && TAPE="$DIR/../nul_tape.json" && printf '[]' > "$TAPE"
node "$GOLDEN/build-run.js" "$GOLDEN/src/swash_record.ts" --frames "$FRAMES" --out "$OUTP.golden.json" --tape "$TAPE" --dsk "$SWASHBUCKLER_DSK"
node "$DIR/tools/ours_trace.js" "$FRAMES" "$TAPE" "$OUTP.ours.json"
echo "===== 差分 ====="
node "$GOLDEN/xcheck.js" "$OUTP.golden.json" "$OUTP.ours.json" "[E8,ED,E9,C0,C1,C2,DE,RDE,R08,L9,L08,RCE,R09,R08b,LCF,L09b,L08b,C5,D5]"
