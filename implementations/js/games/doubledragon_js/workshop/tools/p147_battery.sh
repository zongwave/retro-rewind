#!/usr/bin/env bash
# P5b147 电池：BASE 必绿；每个突变必被逮（summarize 退出码≠0）；benign 必绿。
set -u
cd "$(dirname "$0")/.."
BAT=/tmp/p147/bat; mkdir -p $BAT
BAND=${BAND:-play1}; SRC=${SRC:-/tmp/p147/run_v2/w4a5_$BAND.jsonl}
[ -f "$SRC" ] || SRC="evidence/p5b147_run_$BAND.jsonl"   # P5b151：无长跑残留时退回在库件（两份逐字节同）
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
# ---- P5b151：静态面突变（C0b 别名字节对拍腿的牙；benign 绿控）----
SC=evidence/p5b147_w4a5_static.json
srun(){ node tools/p147_summarize.js "$SRC" --expect evidence/p5b147_expect.json --band "$BAND" --static "$1" >/dev/null 2>&1; echo $?; }
for m in relabel bogus_line drop_control; do
  python3 tools/p147_static_mut.py "$m" "$SC" "$BAT/st_$m.json" || { echo "BAD st_$m 注入器失效"; bad=$((bad+1)); continue; }
  r=$(srun "$BAT/st_$m.json")
  if [ "$r" != 0 ]; then echo "CAUGHT st_$m"; caught=$((caught+1)); else echo "MISSED st_$m"; bad=$((bad+1)); fi
done
python3 tools/p147_static_mut.py benign "$SC" "$BAT/st_benign.json"
r=$(srun "$BAT/st_benign.json"); [ "$r" = 0 ] && echo "GREEN-OK st_benign" || { echo "BAD st_benign 误伤"; bad=$((bad+1)); }
echo "结果 CAUGHT=$caught BAD=$bad"; [ "$bad" = 0 ]
