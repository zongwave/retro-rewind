#!/usr/bin/env bash
# P5b70 验收跑：四带×两跑逐字节 SAME（stdout 剥生成目录行）＋证人 FAIL=[]
# 用法: bash evidence/p5b70_runs.sh [runDir=/tmp/p70_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"
RUN="${1:-/tmp/p70_run}"
mkdir -p "$RUN"
cd "$WS" || exit 1
for b in 0 1 2 3; do
  for r in a b; do
    node tools/window_valuesrc.js --band "$b" \
      --json "$RUN/b${b}_${r}.json" --jsonl "$RUN/b${b}_${r}.jsonl" > "$RUN/b${b}_${r}.txt" 2>&1 || { echo "FAIL run band=$b r=$r"; exit 1; }
  done
  # json 里不含目录路径（seq 计数与路径无关），逐字节比 stdout；json 逐字节比
  sed 's/  GEN→//' "$RUN/b${b}_a.txt" > "$RUN/b${b}_a.clean"
  sed 's/  GEN→//' "$RUN/b${b}_b.txt" > "$RUN/b${b}_b.clean"
  cmp "$RUN/b${b}_a.clean" "$RUN/b${b}_b.clean" && echo "band $b stdout SAME" || echo "band $b stdout DIFF"
  cmp "$RUN/b${b}_a.json" "$RUN/b${b}_b.json" && echo "band $b json SAME" || echo "band $b json DIFF"
done
cp "$RUN/b0_a.json" "$RUN/b0.json"; cp "$RUN/b0_a.jsonl" "$RUN/b0.jsonl"
cp "$RUN/b1_a.json" "$RUN/b1.json"; cp "$RUN/b1_a.jsonl" "$RUN/b1.jsonl"
cp "$RUN/b2_a.json" "$RUN/b2.json"; cp "$RUN/b2_a.jsonl" "$RUN/b2.jsonl"
cp "$RUN/b3_a.json" "$RUN/b3.json"; cp "$RUN/b3_a.jsonl" "$RUN/b3.jsonl"
python3 evidence/p5b70_witness.py "$RUN"
