#!/usr/bin/env bash
# P5b143 五带跑（可复现命令单；输出 /tmp/p143/run/）。setsid 独立会话防 exec 会话回收。
set -u
cd "$(dirname "$0")/.."
mkdir -p /tmp/p143/run
run(){ local tag="$1"; shift
  setsid nohup node tools/p143_tick_upstream.js "$@" --json "/tmp/p143/run/t143_${tag}.jsonl" \
    > "/tmp/p143/run/t143_${tag}.stdout.txt" 2>&1 < /dev/null & }
run l12   --tape tapes/tape_play_l12.json --frames 9500  --win 9000-9500  --hists 9048-9056,9116-9140
run play1 --tape tapes/tape_play1.json    --frames 3827  --win 3227-3827  --hists 3300-3308
run advL4 --tape tapes/tape_advL4.json    --frames 10100 --win 9700-10100 --hists 9766-9778,9800-9824
run fuzzL --tape tapes/tape_fuzz_long.json --frames 4000 --win 0-4000     --hists 100-104
run boss  --tape evidence/p5b113_tape_bossinj_s3.json --frames 35200 --win 34214-35200 --resetok 1 --hists 34234-34242
echo launched; jobs -p
