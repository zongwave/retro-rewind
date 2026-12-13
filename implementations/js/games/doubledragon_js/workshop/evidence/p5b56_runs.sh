#!/bin/bash
# P5b56 跨带复检复现命令（带 0＝tape_play1 f>=3227；带 1/2/3＝全带）
N=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd "$(dirname "$0")/.."
# 1) 四带 v6 采集（带 2/3 是 12000 帧，各约 90 s）；每带跑两遍验逐字节相同
$N tools/domain_trace.js --tape tapes/tape_play1.json      --frames 6000  --contract v6 --out /tmp/p56_band0.jsonl
$N tools/domain_trace.js --tape tapes/tape_long.json       --frames 6000  --contract v6 --out /tmp/p56_band1.jsonl
$N tools/domain_trace.js --tape tapes/tape_advance_p1.json --frames 12000 --contract v6 --out /tmp/p56_band2.jsonl
$N tools/domain_trace.js --tape tapes/tape_bot9.json       --frames 12000 --contract v6 --out /tmp/p56_band3.jsonl
# 2) 判据层：带 0 用缺省钉档（输出须与 P5b55 归档逐字节相同）；带 1/2/3 用首观测档＋钉档各一次
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0pin --pin evidence/p5b56_pin_band0.json
for t in 1 2 3; do
  $N tools/trace6_order.js /tmp/p56_band${t}.jsonl --label band${t} --from 0 --observe --pinout /tmp/p56_pin_band${t}.json \
    | tee /tmp/p56_obs_band${t}.txt >/dev/null
  $N tools/trace6_order.js /tmp/p56_band${t}.jsonl --label band${t} --from 0 --pin evidence/p5b56_pin_band${t}.json \
    | tee /tmp/p56_pinmode_band${t}.txt >/dev/null
  # 归档对照：首观测档＝evidence/p5b56_band${t}_analysis.txt，钉档＝evidence/p5b56_band${t}_pinmode.txt，
  # 且 /tmp/p56_pin_band${t}.json 去掉 label 后须与 evidence/p5b56_pin_band${t}.json 逐字段相同
  cmp /tmp/p56_obs_band${t}.txt  evidence/p5b56_band${t}_analysis.txt
  cmp /tmp/p56_pinmode_band${t}.txt evidence/p5b56_band${t}_pinmode.txt
done
# 3) 逐条探针（A 派发晚于全部／B 下一笔非置位／C 越出三站集合／D 邻帧对照）
$N evidence/p5b56_probe.js tapes/trace_play1_v6.jsonl --from 3227 --max 6
for t in 1 2 3; do $N evidence/p5b56_probe.js /tmp/p56_band${t}.jsonl --from 0 --max 6; done
# 4) 电池（期望 BASE2/CAUGHT7/VACUOUS0/THROW3/BAD0）
python3 evidence/p5b55_battery.py tapes/trace_play1_v6.jsonl
