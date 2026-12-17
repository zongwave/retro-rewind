#!/bin/bash
# P5b127 跑批：mode_gate_8507 进位语义（多带）。零规则。用法: bash tools/p127_run_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p127run}"; PAR="${2:-6}"; mkdir -p "$O"
T=tools/p127_mode_gate_carry.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; L6=tapes/tape_L06.json
L12=tapes/tape_play_l12.json; BI=evidence/p5b113_tape_bossinj_s3.json; FZ=tapes/tape_fuzz_long.json
cat > "$O/.jobs" <<JOBS
b_play1|--tape=$P1 --from=0 --frames=60000 --out=$O/p5b127_b_play1.json
b_advL4|--tape=$L4 --from=0 --frames=60000 --out=$O/p5b127_b_advL4.json
b_play_l12|--tape=$L12 --from=0 --frames=100000 --out=$O/p5b127_b_play_l12.json
b_L06|--tape=$L6 --from=2600 --frames=57400 --out=$O/p5b127_b_L06.json
b_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --out=$O/p5b127_b_bossinj.json
b_fuzz_long|--tape=$FZ --from=0 --frames=20000 --out=$O/p5b127_b_fuzz_long.json
JOBS
grep -v -- "--tape=" "$O/.jobs" | grep -v '^$' && { echo "作业行缺 --tape="; exit 1; }
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b127_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
sed "s/#.*//" "$O/.jobs" | grep -v '^$' | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
