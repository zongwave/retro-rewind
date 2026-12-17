#!/bin/bash
# P5b130 跑批：($d1:$d0)+$0653.. 总线名册 + range test 预测律，六带（窗与 p5b128/129 严格一致以便 join）。零规则。
# 用法: bash tools/p130_run_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p130run}"; PAR="${2:-6}"; mkdir -p "$O"
T=tools/p130_d1_writer.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; L6=tapes/tape_L06.json
L12=tapes/tape_play_l12.json; BI=evidence/p5b113_tape_bossinj_s3.json; FZ=tapes/tape_fuzz_long.json
cat > "$O/.jobs" <<JOBS
w_play1|--tape=$P1 --from=0 --frames=60000 --p129=evidence/p5b129_s_play1.json --out=$O/p5b130_w_play1.json
w_advL4|--tape=$L4 --from=0 --frames=60000 --p129=evidence/p5b129_s_advL4.json --out=$O/p5b130_w_advL4.json
w_play_l12|--tape=$L12 --from=0 --frames=100000 --p129=evidence/p5b129_s_play_l12.json --out=$O/p5b130_w_play_l12.json
w_L06|--tape=$L6 --from=2600 --frames=57400 --p129=evidence/p5b129_s_L06.json --out=$O/p5b130_w_L06.json
w_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --p129=evidence/p5b129_s_bossinj.json --out=$O/p5b130_w_bossinj.json
w_fuzz_long|--tape=$FZ --from=0 --frames=20000 --p129=evidence/p5b129_s_fuzz_long.json --out=$O/p5b130_w_fuzz_long.json
JOBS
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b130_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.jobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
