#!/usr/bin/env bash
# P5d3 取证跑批（RES 引脚硬复位；issue #2 P1-b）
#   6 带 × {control, teardown, inert, quiet-control} = 24 份 → $OUT/r1；control/teardown 复跑 12 份 → $OUT/r2。
#   quiet-control＝同带同字节但 --res 空 ⇒ inert（死 API 注入）的行为对照（P 腿：逐段指纹逐字段等）。
#   用法：OUT=/tmp/p5d3 JOBS=30 bash tools/p5d3_run_all.sh   （BANDS 可子集）
set -euo pipefail
W="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${OUT:-/tmp/p5d3}"; NODE="${NODE:-node}"; JOBS="${JOBS:-30}"
cd "$W"
echo "env: node=$("$NODE" --version) cwd=$W OUT=$OUT JOBS=$JOBS"
mkdir -p "$OUT/r1" "$OUT/r2" "$OUT/logs"
declare -A TAPE=([pause]=tapes/tape_pause.json [over]=tapes/tape_gameover.json
  [bossinj]=evidence/p5b113_tape_bossinj_s3.json [play_l4]=tapes/tape_play_l4.json
  [play_l6]=tapes/tape_play_l6.json [play_l8]=tapes/tape_play_l8.json)
declare -A FR=([pause]=3600 [over]=20300 [bossinj]=60000 [play_l4]=66000 [play_l6]=92000 [play_l8]=96000)
# RES 一律取带子自带的 resets（不手挑帧号）：play_l8＝[38149,60843,86393]，与 p5d2 侧同一来源
declare -A RES=([pause]=2000 [over]=12000 [bossinj]=34214 [play_l4]=36434,60458 [play_l6]=29986,55715,87693 [play_l8]=38149,60843,86393)
BANDS="${BANDS:-pause over bossinj play_l4 play_l6 play_l8}"
run_one(){ # $1=side $2=label $3=mode $4=band $5=res
  "$NODE" tools/p5d3_res_pin.js --tape "${TAPE[$4]}" --band "$4" \
    --frames "${FR[$4]}" --res "$5" --mode "$3" --json "$OUT/$1/${2}_${4}.jsonl" \
    > "$OUT/logs/${1}_${2}_${4}.log" 2>&1
}
throttle(){ while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do wait -n; done; }
for band in $BANDS; do
  ( run_one r1 control control "$band" "${RES[$band]}" ) & throttle
  ( run_one r1 teardown teardown "$band" "${RES[$band]}" ) & throttle
  ( run_one r1 inert inert "$band" "${RES[$band]}" ) & throttle
  ( run_one r1 quiet control "$band" "" ) & throttle
  ( run_one r2 control control "$band" "${RES[$band]}" ) & throttle
  ( run_one r2 teardown teardown "$band" "${RES[$band]}" ) & throttle
done
wait
echo "runs: r1=$(ls "$OUT"/r1/*.jsonl | wc -l) r2=$(ls "$OUT"/r2/*.jsonl | wc -l) pass=$(grep -l PASS "$OUT"/logs/*.log | wc -l)"
