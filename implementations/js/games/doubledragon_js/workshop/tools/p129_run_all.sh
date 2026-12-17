#!/bin/bash
# P5b129 跑批：scenestream→表→$0379 六带（带 join＝窗与 p5b128 件严格一致）。零规则。用法: bash tools/p129_run_all.sh <evidence目录(p5b128_w_*)> <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
E="${1:-/tmp/p128run2}"; O="${2:-/tmp/p129run}"; PAR="${3:-6}"; mkdir -p "$O"
T=tools/p129_scenestream_writer.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; L6=tapes/tape_L06.json
L12=tapes/tape_play_l12.json; BI=evidence/p5b113_tape_bossinj_s3.json; FZ=tapes/tape_fuzz_long.json
cat > "$O/.jobs" <<JOBS
s_play1|--tape=$P1 --from=0 --frames=60000 --p128=$E/p5b128_w_play1.json --out=$O/p5b129_s_play1.json
s_advL4|--tape=$L4 --from=0 --frames=60000 --p128=$E/p5b128_w_advL4.json --out=$O/p5b129_s_advL4.json
s_play_l12|--tape=$L12 --from=0 --frames=100000 --p128=$E/p5b128_w_play_l12.json --out=$O/p5b129_s_play_l12.json
s_L06|--tape=$L6 --from=2600 --frames=57400 --p128=$E/p5b128_w_L06.json --out=$O/p5b129_s_L06.json
s_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --p128=$E/p5b128_w_bossinj.json --out=$O/p5b129_s_bossinj.json
s_fuzz_long|--tape=$FZ --from=0 --frames=20000 --p128=$E/p5b128_w_fuzz_long.json --out=$O/p5b129_s_fuzz_long.json
JOBS
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b129_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.jobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
