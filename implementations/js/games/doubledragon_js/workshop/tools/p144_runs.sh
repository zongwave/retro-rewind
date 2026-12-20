#!/usr/bin/env bash
# P5b144 四带跑（可复现命令单；输出 /tmp/p144/run/）。fuzz_long 不跑（p143 已证 NMI-RTI 重入只在 fuzz，泵问题不依赖它；省量注明于 evidence md）。
set -u
cd "$(dirname "$0")/.."
mkdir -p /tmp/p144/run
run(){ local tag="$1"; shift
  setsid nohup node tools/p144_script_pump.js "$@" --json "/tmp/p144/run/t144_${tag}.jsonl" \
    > "/tmp/p144/run/t144_${tag}.stdout.txt" 2>&1 < /dev/null & }
run l12   --tape tapes/tape_play_l12.json --frames 9500  --win 9000-9500  --hists 9120-9128,9132-9136
run play1 --tape tapes/tape_play1.json    --frames 3827  --win 3227-3827  --hists 3300-3304
run advL4 --tape tapes/tape_advL4.json    --frames 10100 --win 9700-10100 --hists 9810-9818
run boss  --tape evidence/p5b113_tape_bossinj_s3.json --frames 35200 --win 34214-35200 --resetok 1
# p144b 微探针（v3）两带——同一命令单，逐条括起防 cwd 泄漏
runb(){ local tag="$1"; shift
  ( setsid nohup node tools/p144b_trampoline.js "$@" --json "/tmp/p144/run/t144b3_${tag}.jsonl" \
    > "/tmp/p144/run/t144b3_${tag}.stdout.txt" 2>&1 < /dev/null & ) ; }
runb l12   --tape tapes/tape_play_l12.json --frames 9500  --win 9000-9500
runb advL4 --tape tapes/tape_advL4.json    --frames 10100 --win 9700-10100
echo launched; jobs -p
