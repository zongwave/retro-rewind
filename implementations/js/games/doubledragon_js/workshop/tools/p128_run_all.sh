#!/bin/bash
# P5b128 跑批：$0422/$0379 总线级写观测（六带）。零规则。用法: bash tools/p128_run_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p128run}"; PAR="${2:-6}"; mkdir -p "$O"
T=tools/p128_mode_writer.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; L6=tapes/tape_L06.json
L12=tapes/tape_play_l12.json; BI=evidence/p5b113_tape_bossinj_s3.json; FZ=tapes/tape_fuzz_long.json
cat > "$O/.jobs" <<JOBS
w_play1|--tape=$P1 --from=0 --frames=60000 --out=$O/p5b128_w_play1.json
w_advL4|--tape=$L4 --from=0 --frames=60000 --out=$O/p5b128_w_advL4.json
w_play_l12|--tape=$L12 --from=0 --frames=100000 --out=$O/p5b128_w_play_l12.json
w_L06|--tape=$L6 --from=2600 --frames=57400 --out=$O/p5b128_w_L06.json
w_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --out=$O/p5b128_w_bossinj.json
w_fuzz_long|--tape=$FZ --from=0 --frames=20000 --out=$O/p5b128_w_fuzz_long.json
JOBS
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b128_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.jobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
