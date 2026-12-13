#!/bin/bash
# P5b58 索引选择账复现命令。带定义与 P5b56/P5b57 完全相同：
#   带 0＝tapes/trace_play1_v6.jsonl（--from 3227）；带 1/2/3＝P5b56 采的 v6 golden（--from 0，
#   文件名＝/tmp/p56_b{1,2,3}_r1.jsonl；丢了按 evidence/p5b56_runs.sh 重采，带 2/3 各约 92 s）
# 本批全部是只读 golden 的离线账，不跑机器、不改采集器。
# ★任何一步不过立刻退出：本脚本首版没有 set -e，一次合并表复现失败被后续步骤的成功盖掉，
#   整脚本仍返回 0（复现脚本自己也要有牙）。
set -euo pipefail
N=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd "$(dirname "$0")/.."
for t in 0 1 2 3; do
  if [ $t = 0 ]; then f=tapes/trace_play1_v6.jsonl; fr=3227; else f=/tmp/p56_b${t}_r1.jsonl; fr=0; fi
  # 首观测档（--observe --pinout 只用于生成钉档，归档读的是 stdout）
  $N tools/idxselect_ledger.js $f --label band$t --from $fr > /tmp/p58_obs_band$t.txt
  # 钉档复算档
  $N tools/idxselect_ledger.js $f --label band$t --from $fr --pin evidence/p5b58_pin_band${t}.json > /tmp/p58_pm_band$t.txt
  cmp /tmp/p58_obs_band$t.txt evidence/p5b58_ledger_band${t}.txt
  cmp /tmp/p58_pm_band$t.txt   evidence/p5b58_ledger_pinmode_band${t}.txt
  # 钉档本身可重复生成
  $N tools/idxselect_ledger.js $f --label band$t --from $fr --observe --pinout /tmp/p58_pin_rerun${t}.json > /dev/null
  cmp /tmp/p58_pin_rerun${t}.json evidence/p5b58_pin_band${t}.json
done
# 四带合并表（只读两份钉档）
python3 evidence/p5b58_cross_band_table.py > /tmp/p58_x.txt && cmp /tmp/p58_x.txt evidence/p5b58_cross_band_table.txt
# 电池（期望 BASE2/CAUGHT6/VACUOUS0/THROW4/BAD0）
python3 evidence/p5b58_battery.py tapes/trace_play1_v6.jsonl > /tmp/p58_bat.txt && cmp /tmp/p58_bat.txt evidence/p5b58_battery_out.txt
# 老契约不受影响的证人：本批没改任何采集器与已发表判据工具
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0 | cmp - evidence/p5b55_analysis_band0.txt
bash evidence/p5b57_runs.sh
