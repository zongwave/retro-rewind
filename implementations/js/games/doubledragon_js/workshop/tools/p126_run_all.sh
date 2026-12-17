#!/bin/bash
# P5b126 跑批：$8318/$8332 两侧归属（六带）。零规则。用法: bash tools/p126_run_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p126run}"; PAR="${2:-8}"; mkdir -p "$O"
T=tools/p126_head_side_attrib.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; BI=evidence/p5b113_tape_bossinj_s3.json
P2=tapes/tape_2p.json; FZ=tapes/tape_fuzz_long.json; L12=tapes/tape_play_l12.json
# 窗口对齐 P5b123/P5b125；★作业行内禁止 #。
cat > "$O/.jobs" <<JOBS
b_play1|--tape=$P1 --from=0 --frames=60000 --out=$O/p5b126_b_play1.json
b_advL4|--tape=$L4 --from=0 --frames=60000 --out=$O/p5b126_b_advL4.json
b_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --out=$O/p5b126_b_bossinj.json
b_2p|--tape=$P2 --from=0 --frames=11000 --out=$O/p5b126_b_2p.json
b_fuzz_long|--tape=$FZ --from=0 --frames=20000 --out=$O/p5b126_b_fuzz_long.json
b_play_l12|--tape=$L12 --from=0 --frames=100000 --out=$O/p5b126_b_play_l12.json
JOBS
grep -v -- "--tape=" "$O/.jobs" | grep -v '^$' && { echo "作业行缺 --tape="; exit 1; }
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b126_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
sed "s/#.*//" "$O/.jobs" | grep -v '^$' | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
