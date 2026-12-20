#!/usr/bin/env bash
# P5b147 电池：BASE 必绿；每个突变必被逮（summarize 退出码≠0）；benign 必绿。
set -u
cd "$(dirname "$0")/.."
BAT=/tmp/p147/bat; mkdir -p $BAT
BAND=${BAND:-play1}; SRC=${SRC:-/tmp/p147/run_v2/w4a5_$BAND.jsonl}
run(){ node tools/p147_summarize.js "$1" --expect evidence/p5b147_expect.json --band "$BAND" >/dev/null 2>&1; echo $?; }
caught=0;bad=0
b=$(run "$SRC"); [ "$b" = 0 ] && echo "BASE GREEN" || { echo "BASE RED（电池本身失效）"; exit 1; }
for m in inc_post sta_post writer_ph writer_n drop_bootfill zero_tickinc tape_name dec_delta pinfail_add; do
  python3 tools/p147_bat_mut.py "$SRC" "$BAT/base_norm.jsonl" base
  python3 tools/p147_bat_mut.py "$SRC" "$BAT/m_$m.jsonl" "$m"
  if cmp -s "$BAT/base_norm.jsonl" "$BAT/m_$m.jsonl"; then echo "SKIP $m（该带无此目标，突变未生效）"; continue; fi
  r=$(run "$BAT/m_$m.jsonl")
  if [ "$r" != 0 ]; then echo "CAUGHT $m"; caught=$((caught+1)); else echo "MISSED $m"; bad=$((bad+1)); fi
done
python3 tools/p147_bat_mut.py "$SRC" "$BAT/m_benign.jsonl" benign
r=$(run "$BAT/m_benign.jsonl"); [ "$r" = 0 ] && echo "GREEN-OK benign" || { echo "BAD benign 误伤"; bad=$((bad+1)); }
echo "结果 CAUGHT=$caught BAD=$bad"; [ "$bad" = 0 ]
