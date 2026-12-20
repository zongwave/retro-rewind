#!/usr/bin/env bash
# zelda-skin P-Z3：V1/V3 的六相 seq 采集（六相段＝phase_report.js --v1 的 # PICK 行，逐字照抄；不要手改数值）
#   node phase_report.js --in=/tmp/tl5_l4.txt --slot=0 --v1 | grep '^# PICK'
# 用法（本目录内）：bash v1_capture.sh          # 全跑（8 个窗并行）
# 只读：tape＋idiom＋machines；产物只写本目录 dumps/。
set -u
T=../../workshop/tapes/tape_play_l4.json
run(){ name=$1; lo=$2; hi=$3; out=dumps/v1_seq_${name}_${lo}-${hi}.txt;
  node billy_attr.js --mode=seq --slots=0 --tape=$T --lo=$lo --hi=$hi --out=$out --quiet > /tmp/v1cap_${name}.log 2>&1 || echo "FAIL $name"; }
run stand 14717 15109 &
run walk 7629 7691 &
run down 12773 12931 &
run hit 7201 7225 &
run atkA 13757 13891 &
run atkB 8665 8681 &
run jump_extra 15111 15145 &
run clear_extra 15153 15193 &

wait
echo "== 采集完成 =="
for out in dumps/v1_seq_*.txt; do printf "%-52s %8s b  装载帧=%s\n" "$out" "$(stat -c%s "$out")" "$(grep -c '^f[0-9]' "$out" 2>/dev/null || echo "?")"; done
