#!/usr/bin/env bash
# P5b142 stage_gate 输入侧探针·带运行单（输出先落 /tmp，入库件由 runs txt + 摘要切片承载）
set -u
cd "$(dirname "$0")/.."
R=/tmp/p142/run; mkdir -p "$R"
run(){ local tag="$1"; shift
  node tools/p142_gate_inputs.js "$@" --json "$R/g142_$tag.jsonl" > "$R/g142_$tag.stdout.txt" 2>&1
  echo "== $tag rc=$?"
  tail -3 "$R/g142_$tag.stdout.txt"
}
run play1   --tape tapes/tape_play1.json --frames 3827 --win 3227-3827 &
run fuzzL   --tape tapes/tape_fuzz_long.json --frames 20000 --win 0-20000 &
run advL4   --tape tapes/tape_advL4.json --frames 13700 --win 2500-13700 &
run advL2   --tape tapes/tape_advL2.json --frames 50000 --win 0-50000 --resetok 1 &
run boss    --tape evidence/p5b113_tape_bossinj_s3.json --frames 60000 --win 0-60000 --resetok 1 &
run l12     --tape tapes/tape_play_l12.json --frames 100000 --win 0-100000 --resetok 1 &
wait
echo ALL_DONE
