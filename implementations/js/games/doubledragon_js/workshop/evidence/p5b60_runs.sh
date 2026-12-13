#!/usr/bin/env bash
# P5b60 臂条件取证（sty $43,X 四站：这一次为什么写这个值）复现脚本。
# 带定义与 P5b56..P5b59 相同（带 0＝tapes/tape_play1.json 窗口 f>=3227；带 1/2/3 全带），
# 但本批**自己跑机器采现场**，不依赖 P5b56 留在 /tmp 的一次性 jsonl。
# 管线：静态层（不跑机器）→ 动态层（四带各两跑，逐字节必须相同）→ 分析层（四带各两跑）→ 变异电池。
# ★首行 set -euo pipefail（P5b58 复现脚本缺它，一次失败被后续成功盖掉）。
set -euo pipefail
N=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd "$(dirname "$0")/.."

echo "--- [0] 已发表静态件证人（三条）---"
$N tools/armcond_static.js --json /tmp/p60_armstatic.json > /dev/null
python3 evidence/p5b60_witness_static.py

echo "--- [1] 静态层可重复生成 ---"
$N tools/armcond_sty_static.js --json /tmp/p60_static.json --md /tmp/p60_static.md > /dev/null
cmp /tmp/p60_static.json evidence/p5b60_static.json
cmp /tmp/p60_static.md   evidence/p5b60_static.md
echo "  静态层 json/md 与入库件逐字节相同"

echo "--- [2] 四带动态层两跑＋分析层两跑 ---"
for b in 0 1 2 3; do
  $N tools/armcond_sty_life.js --band $b --json /tmp/p5b60_life${b}.jsonl   > /tmp/p60_life${b}_r1.log
  $N tools/armcond_sty_life.js --band $b --json /tmp/p60_life${b}_r2.jsonl  > /tmp/p60_life${b}_r2.log
  cmp /tmp/p5b60_life${b}.jsonl  /tmp/p60_life${b}_r2.jsonl
  cmp /tmp/p60_life${b}_r1.log   /tmp/p60_life${b}_r2.log
  cmp /tmp/p60_life${b}_r1.log   evidence/p5b60_life_band${b}.txt
  $N tools/armcond_sty_pred.js --life /tmp/p5b60_life${b}.jsonl  --label band$b --pinout /tmp/p60_pin${b}_r1.json > /tmp/p60_pred${b}_r1.txt
  $N tools/armcond_sty_pred.js --life /tmp/p60_life${b}_r2.jsonl --label band$b --pinout /tmp/p60_pin${b}_r2.json > /tmp/p60_pred${b}_r2.txt
  cmp /tmp/p60_pred${b}_r1.txt  /tmp/p60_pred${b}_r2.txt
  cmp /tmp/p60_pin${b}_r1.json  /tmp/p60_pin${b}_r2.json
  cmp /tmp/p60_pred${b}_r1.txt  evidence/p5b60_pred_band${b}.txt
  cmp /tmp/p60_pin${b}_r1.json  evidence/p5b60_pin_band${b}.json
  echo "  band$b：动态层两跑逐字节相同＋分析层两跑逐字节相同＋与入库档相同"
done

echo "--- [3] 变异电池 ---"
python3 evidence/p5b60_battery.py > /tmp/p60_bat.txt
cmp /tmp/p60_bat.txt evidence/p5b60_battery_out.txt
grep -m1 "^电池结果" /tmp/p60_bat.txt

echo "--- [4] 关键读数显式读出来（cmp 成功时不打印，日志要自证）---"
for b in 0 1 2 3; do echo "  band$b $(tail -1 evidence/p5b60_pred_band${b}.txt)"; done
for b in 0 1 2 3; do echo "  band$b $(grep -m1 '四站 sty 执行' evidence/p5b60_life_band${b}.txt)"; done
for b in 0 1 2 3; do echo "  band$b $(grep -m1 '^C3 配方复算' evidence/p5b60_pred_band${b}.txt)"; done
for b in 0 1 2 3; do echo "  band$b $(grep -m1 '^C4 jsr臂' evidence/p5b60_pred_band${b}.txt)"; done
for b in 0 1 2 3; do echo "  band$b $(grep -m1 '^C5' evidence/p5b60_pred_band${b}.txt)"; done

echo "--- [5] 老契约不受影响的证人 ---"
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0 | cmp - evidence/p5b55_analysis_band0.txt
echo "  trace6_order band0 与 P5b55 归档逐字节相同"
bash evidence/p5b59_runs.sh > /tmp/p60_p59.log 2>&1
tail -1 /tmp/p60_p59.log
echo "P5b60 复现全过"
