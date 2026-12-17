#!/bin/bash
# P5b131 跑批：$0435 闸门＋$A1F9 家族＋$A20F 共享尾来路，六带（窗与 p5b128/129/130 严格一致）。零规则。
# 用法: bash tools/p131_run_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p131run}"; PAR="${2:-6}"; mkdir -p "$O"
T=tools/p131_a1f9_gate.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; L6=tapes/tape_L06.json
L12=tapes/tape_play_l12.json; BI=evidence/p5b113_tape_bossinj_s3.json; FZ=tapes/tape_fuzz_long.json
cat > "$O/.jobs" <<JOBS
g_play1|--tape=$P1 --from=0 --frames=60000 --out=$O/p5b131_g_play1.json
g_advL4|--tape=$L4 --from=0 --frames=60000 --out=$O/p5b131_g_advL4.json
g_play_l12|--tape=$L12 --from=0 --frames=100000 --out=$O/p5b131_g_play_l12.json
g_L06|--tape=$L6 --from=2600 --frames=57400 --out=$O/p5b131_g_L06.json
g_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --out=$O/p5b131_g_bossinj.json
g_fuzz_long|--tape=$FZ --from=0 --frames=20000 --out=$O/p5b131_g_fuzz_long.json
JOBS
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b131_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.jobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
