#!/bin/bash
# P5b126 突变跑批：每条突变一个 json（含控制基线 base）。判据在 tools/p126_battery.sh（读表裁决）。零规则。
# 用法: bash tools/p126_mut_all.sh <输出目录> [并行度]
set -u
O="${1:-/tmp/p126mut}"; PAR="${2:-6}"; mkdir -p "$O"
cd "$(dirname "$0")/.." || exit 1
T=tools/p126_head_side_attrib.js
FZ=tapes/tape_fuzz_long.json; P1=tapes/tape_play1.json
cat > "$O/.jobs" <<JOBS
mut_nointwrap|--tape=$FZ --from=0 --frames=6000 --mutate=nointwrap --out=$O/mut_nointwrap.json
mut_hookalways|--tape=$FZ --from=0 --frames=6000 --mutate=hookalways --out=$O/mut_hookalways.json
mut_pairall|--tape=$FZ --from=0 --frames=6000 --mutate=pairall --out=$O/mut_pairall.json
mut_routrename|--tape=$FZ --from=0 --frames=6000 --mutate=routrename --out=$O/mut_routrename.json
mut_intlogical|--tape=$P1 --from=0 --frames=60000 --mutate=intlogical --out=$O/mut_intlogical.json
base_fuzz6000|--tape=$FZ --from=0 --frames=6000 --out=$O/base_fuzz6000.json
JOBS
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.jobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
