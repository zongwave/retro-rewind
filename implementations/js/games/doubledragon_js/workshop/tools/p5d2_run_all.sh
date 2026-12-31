#!/usr/bin/env bash
# P5d2 取证跑批（issue #2 的 P2-a：一条可执行 rerun command）
#   6 带 × 4 档 = 24 份运行流 → $OUT/r1；control／teardown 两档复跑 = 12 份 → $OUT/r2（E 复算腿用）。
#   仪器只有一件：tools/p5d2_boot_lifecycle.js（四档共用同一份字节，只差 --mode）。
# 用法：OUT=/tmp/p5d2 bash tools/p5d2_run_all.sh      （缺省 OUT=/tmp/p5d2；NODE 可覆盖 node 路径）
#   汇总：node tools/p5d2_summarize.js --in $OUT/r1 --r2 $OUT/r2 --out evidence/p5d2_boot_lifecycle
#   电池：python3 tools/p5d2_mutate.py --out evidence/p5d2_mutate.json
# 确定性：读数以 node 版本＋ROM＋带子＋仪器字节为条件；本批读数在 node v22.23.2 上钉（见 *_checksums.txt）。
set -euo pipefail
W="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${OUT:-/tmp/p5d2}"
NODE="${NODE:-node}"
JOBS="${JOBS:-30}"           # 本批读数的跑批形态＝30 份同时并发（JOBS=30）；串行读数与并发一致（E 复算腿已实测）
cd "$W"
echo "env: node=$("$NODE" --version) cwd=$W OUT=$OUT JOBS=$JOBS"
mkdir -p "$OUT/r1" "$OUT/r2" "$OUT/logs"
declare -A TAPE=([pause]=tapes/tape_pause.json [over]=tapes/tape_gameover.json
  [bossinj]=evidence/p5b113_tape_bossinj_s3.json [play_l4]=tapes/tape_play_l4.json
  [play_l6]=tapes/tape_play_l6.json [play_l8]=tapes/tape_play_l8.json)
# P5e1：play_l8 取 96000 帧＝盖住带子自带的三枚硬复位（38149/60843/86393）并留与 play_l6 同量级的尾段余量
declare -A FR=([pause]=3600 [over]=20300 [bossinj]=60000 [play_l4]=66000 [play_l6]=92000 [play_l8]=96000)
BANDS="${BANDS:-pause over bossinj play_l4 play_l6 play_l8}"
run_one(){ # $1=side $2=mode $3=band
  local side="$1" mode="$2" band="$3"
  "$NODE" tools/p5d2_boot_lifecycle.js --tape "${TAPE[$band]}" --band "$band" \
    --frames "${FR[$band]}" --mode "$mode" --json "$OUT/$side/${mode}_${band}.jsonl" \
    > "$OUT/logs/${side}_${mode}_${band}.log" 2>&1
}
pids=()
throttle(){ while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do wait -n; done; }
for band in $BANDS; do
  for mode in control teardown no-teardown doublewrap; do
    ( cd "$W"; run_one r1 "$mode" "$band" ) & throttle
  done
  for mode in control teardown; do
    ( cd "$W"; run_one r2 "$mode" "$band" ) & throttle
  done
done
wait
echo "runs: r1=$(ls "$OUT"/r1/*.jsonl | wc -l) r2=$(ls "$OUT"/r2/*.jsonl | wc -l) pass=$(grep -l PASS "$OUT"/logs/*.log | wc -l)"
