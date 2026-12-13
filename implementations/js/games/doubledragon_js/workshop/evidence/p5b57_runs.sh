#!/bin/bash
# P5b57 路由索引账复现命令。带定义与 P5b56 完全相同：
#   带 0＝tapes/trace_play1_v6.jsonl（--from 3227，缺省）；带 1/2/3＝P5b56 采的 v6 golden（--from 0）
# 带 1/2/3 的事件级 golden 由 P5b56 的采集命令产出（见 evidence/p5b56_runs.sh），本批复用同一批文件。
N=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd "$(dirname "$0")/.."
for t in 0 1 2 3; do
  if [ $t = 0 ]; then f=tapes/trace_play1_v6.jsonl; fr=3227; else f=/tmp/p56_b${t}_r1.jsonl; fr=0; fi
  # 首观测档（含逐索引表）＝归档 evidence/p5b57_ledger_band${t}.txt
  $N tools/trace7_index_ledger.js $f --label band$t --from $fr --observe --verbose > /tmp/p57_obs_band$t.txt
  # 钉档复算＝归档 evidence/p5b57_ledger_pinmode_band${t}.txt
  $N tools/trace7_index_ledger.js $f --label band${t}pin --from $fr --pin evidence/p5b57_pin_band${t}.json > /tmp/p57_pm_band$t.txt
  cmp /tmp/p57_obs_band$t.txt evidence/p5b57_ledger_band${t}.txt
  cmp /tmp/p57_pm_band$t.txt    evidence/p5b57_ledger_pinmode_band${t}.txt
done
# 静态表探针（向量表跨度／idx0／idx127）＝归档 evidence/p5b57_static_table.txt
$N evidence/p5b57_probe_table.js > /tmp/p57_static.txt && cmp /tmp/p57_static.txt evidence/p5b57_static_table.txt
# 四带合并表（由四个钉档 json 生成）
python3 evidence/p5b57_cross_band_table.py > /tmp/p57_x.txt && cmp /tmp/p57_x.txt evidence/p5b57_cross_band_table.txt
# 反例上下游链探针（P5b56 的 12 个样本；golden 用 P5b56 采的 /tmp/p56_b{2,3}_r1.jsonl）
for c in "2:7466-7470:0" "2:8856-8860:0" "2:9026-9030:0" "3:4095-4099:2" "3:7937-7941:2" "3:8253-8257:3"; do
  b=${c%%:*}; rest=${c#*:}; fr=${rest%%:*}; sl=${rest##*:}
  $N evidence/p5b57_probe_chain.js /tmp/p56_b${b}_r1.jsonl --frames $fr --slot $sl
done
$N evidence/p5b57_probe_chain.js /tmp/p56_b2_r1.jsonl --frames 7496-7500 --slot 4
$N evidence/p5b57_probe_chain.js /tmp/p56_b2_r1.jsonl --frames 7496-7500 --slot 5
$N evidence/p5b57_probe_chain.js /tmp/p56_b2_r1.jsonl --frames 8900-8904 --slot 4
# 电池（期望 BASE2/CAUGHT3/VACUOUS0/THROW3/BAD0）
python3 evidence/p5b57_battery.py tapes/trace_play1_v6.jsonl
# 老契约不受影响的证人：本批没改任何采集器与已发表判据工具，重跑 P5b55/P5b56 归档必须逐字节相同
$N tools/trace6_order.js tapes/trace_play1_v6.jsonl --label band0 | cmp - evidence/p5b55_analysis_band0.txt
