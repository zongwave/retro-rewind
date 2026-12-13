#!/usr/bin/env bash
# P5b68 全量验收：四带动态取证各跑两遍（逐字节相同）+ 证人现算复算。
# 用法: bash evidence/p5b68_runs.sh [工作目录，默认 /tmp/p68_run2]
set -u
W="$(cd "$(dirname "$0")/.." && pwd)"; RUN="${1:-/tmp/p68_run2}"
mkdir -p "$RUN/r1" "$RUN/r2"; cd "$W" || exit 1
RC=0
for b in 0 1 2 3; do
  for r in 1 2; do
    node tools/tag43_loadcaller.js --band "$b" --json "$RUN/r$r/b$b.json" --jsonl "$RUN/r$r/b$b.jsonl" > "$RUN/r$r/b$b.log" 2>&1 \
      || { echo "★FAIL 带$b 第$r 跑"; RC=1; }
  done
  # 两跑逐字节相同。日志里 "GEN→ <路径>" 行天然随 r1/r2 目录不同，两侧同口径剥掉再比（P5b44 教训）
  for f in b$b.log b$b.json b$b.jsonl; do
    if [ "${f##*.}" = log ]; then
      grep -v '  GEN→' "$RUN/r1/$f" > "$RUN/r1/$f.cmp"; grep -v '  GEN→' "$RUN/r2/$f" > "$RUN/r2/$f.cmp"
      if cmp -s "$RUN/r1/$f.cmp" "$RUN/r2/$f.cmp"; then echo "SAME 带$b $f(剥 GEN→)"; else echo "★DIFF 带$b $f"; RC=1; fi
    elif cmp -s "$RUN/r1/$f" "$RUN/r2/$f"; then echo "SAME 带$b $f"; else echo "★DIFF 带$b $f"; RC=1; fi
  done
  cp "$RUN/r2/b$b.json" "$RUN/b$b.json"; cp "$RUN/r2/b$b.jsonl" "$RUN/b$b.jsonl"
done
python3 evidence/p5b68_witness.py "$RUN" > "$RUN/witness.txt" 2>&1 || { echo "★FAIL 证人"; RC=1; }
grep -q '^FAIL=\[\]$' "$RUN/witness.txt" || { echo "★FAIL 证人判据非空"; RC=1; }
cat "$RUN/witness.txt"
[ "$RC" = 0 ] && echo "== p5b68_runs 全绿 ==" || echo "== p5b68_runs 有 FAIL，看 $RUN =="
exit "$RC"
