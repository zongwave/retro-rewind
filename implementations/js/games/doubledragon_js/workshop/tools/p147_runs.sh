#!/usr/bin/env bash
# P5b147 九带跑（$04A5 写手段动态归属；命令单可复现；输出 /tmp/p147/run/）。
set -u
cd "$(dirname "$0")/.."
mkdir -p /tmp/p147/run
run(){ local tag="$1"; shift
  setsid nohup node tools/p147_w4a5_sites.js "$@" --json "/tmp/p147/run/w4a5_${tag}.jsonl" \
    > "/tmp/p147/run/w4a5_${tag}.stdout.txt" 2>&1 < /dev/null & }
run play1   --tape tapes/tape_play1.json       --frames 60000
run l12     --tape tapes/tape_play_l12.json    --frames 100000 --resetok 1
run advL4   --tape tapes/tape_advL4.json       --frames 60000
run fuzzL   --tape tapes/tape_fuzz_long.json   --frames 20000
run boss    --tape evidence/p5b113_tape_bossinj_s3.json --frames 60000 --resetok 1
run menu    --tape tapes/tape_menu.json        --frames 17000
run pause   --tape tapes/tape_pause.json       --frames 3600
run over    --tape tapes/tape_gameover.json    --frames 20300
run script  --tape tapes/tape_script.json      --frames 3600
echo launched; jobs -p
