#!/bin/bash
# P5b55 复现命令（band0＝play1 f>=3227；FROM 写死在 tools/trace6_order.js 里，与 P5b52/P5b53/P5b54 同口径）
N=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd "$(dirname "$0")/.."
# 1) 采集 v6（约 46 s/跑）＋老契约逐字节回归
$N tools/domain_trace.js --tape tapes/tape_play1.json --frames 6000 --contract v6 --out /tmp/v6.jsonl
for c in v1 v2 v3 v4 v5; do
  $N tools/domain_trace.js --tape tapes/tape_play1.json --frames 6000 --contract $c --out /tmp/repro_$c.jsonl
  cmp /tmp/repro_$c.jsonl tapes/trace_play1_$c.jsonl && echo "$c repro SAME" || echo "$c repro DIFF"
done
# 2) 判据层（期望 FAIL=[]）
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0
# 3) 变异电池（期望 BASE1/CAUGHT7/VACUOUS0/THROW2/BAD0）
python3 evidence/p5b55_battery.py tapes/trace_play1_v6.jsonl
# 4) 逐条样本探针（C23 无对照 22 例／C21 夹中间 9 例／C24a 夹中间 6 例）
node evidence/p5b55_probe.js tapes/trace_play1_v6.jsonl
