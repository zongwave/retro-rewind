#!/usr/bin/env bash
# P5b59 臂归属账复现。带定义与 P5b56/P5b57/P5b58 相同：
#   带 0＝tapes/trace_play1_v6.jsonl（--from 3227）；带 1/2/3＝/tmp/p56_b{1,2,3}_r1.jsonl（--from 0，
#   丢了按 evidence/p5b56_runs.sh 重采）。本批全部是只读 golden 的离线账，不跑机器、不改采集器。
# ★首行必须 set -euo pipefail：P5b58 复现脚本缺它，一次合并表失败被后续步骤的成功盖掉。
set -euo pipefail
N=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd "$(dirname "$0")/.."
for t in 0 1 2 3; do
  if [ $t = 0 ]; then f=tapes/trace_play1_v6.jsonl; fr=3227; else f=/tmp/p56_b${t}_r1.jsonl; fr=0; fi
  # 首观测档（stdout 归档）
  $N tools/armselect_ledger.js $f --label band$t --from $fr > /tmp/p59_obs_band$t.txt
  # 钉档复算档
  $N tools/armselect_ledger.js $f --label band$t --from $fr --pin evidence/p5b59_pin_band${t}.json > /tmp/p59_pm_band$t.txt
  cmp /tmp/p59_obs_band$t.txt evidence/p5b59_ledger_band${t}.txt
  cmp /tmp/p59_pm_band$t.txt   evidence/p5b59_ledger_pinmode_band${t}.txt
  # 钉档本身可重复生成
  $N tools/armselect_ledger.js $f --label band$t --from $fr --observe --pinout /tmp/p59_pin_rerun${t}.json > /dev/null
  cmp /tmp/p59_pin_rerun${t}.json evidence/p5b59_pin_band${t}.json
done
# 探针（人眼复核用；只读，不进判据）
$N evidence/p5b59_probe_arm.js tapes/trace_play1_v6.jsonl /tmp/p56_b1_r1.jsonl /tmp/p56_b2_r1.jsonl /tmp/p56_b3_r1.jsonl | cmp - evidence/p5b59_probe_out.txt
# 四带合并表（只读四份钉档；两次生成必须逐字节相同＝排序 tie-break 的证人）
python3 evidence/p5b59_cross_band_table.py > /tmp/p59_x1.txt
python3 evidence/p5b59_cross_band_table.py > /tmp/p59_x2.txt
cmp /tmp/p59_x1.txt /tmp/p59_x2.txt
cmp /tmp/p59_x1.txt evidence/p5b59_cross_band_table.txt
# 电池（期望 BASE2/CAUGHT4/VACUOUS0/THROW5/BAD0）
python3 evidence/p5b59_battery.py tapes/trace_play1_v6.jsonl > /tmp/p59_bat.txt && cmp /tmp/p59_bat.txt evidence/p5b59_battery_out.txt
# 本批关键读数（cmp 成功时不打印，这里把归档里的关键行显式读出来，复现日志才自证）
echo "--- 四带 FAIL 行（必须全是 []）---"
for t in 0 1 2 3; do echo "  band$t: $(tail -1 evidence/p5b59_ledger_band${t}.txt)"; done
echo "--- C42 逐带 ---"
for t in 0 1 2 3; do echo "  band$t: $(grep -m1 C42 evidence/p5b59_ledger_band${t}.txt)"; done
echo "--- 四带 C41/C44 ---"
for t in 0 1 2 3; do echo "  band$t: $(grep -m1 "C41 臂覆盖" evidence/p5b59_ledger_band${t}.txt)"; done
for t in 0 1 2 3; do echo "  band$t: $(grep -m1 "C44 寄存器勘正" evidence/p5b59_ledger_band${t}.txt)"; done
echo "--- 电池合计（归档）---"; grep -m1 "电池合计" evidence/p5b59_battery_out.txt
# 老契约不受影响的证人：本批没改任何采集器与已发表判据工具
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0 | cmp - evidence/p5b55_analysis_band0.txt
bash evidence/p5b58_runs.sh
echo "P5b59 复现全过"
