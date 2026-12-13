#!/bin/bash
# P5b62 复现脚本（定点干预）：已发表动态层复跑 → 新量具无干预基线（两跑逐字节＋与已发表件等值证人）
# → 七个干预 case（采集两跑逐字节 → 解释器层 FAIL 必须空 → 比对层必须 rc=0）→ 变异电池。
# 每步产出都跟入库钉档比：不同＝当场失败，不打印警告继续。
# 用法: bash evidence/p5b62_runs.sh        （全量，约 30 分钟）
#       FAST=1 bash evidence/p5b62_runs.sh （跳过"两跑"的第二跑，仅本地快速自查）
set -euo pipefail
cd "$(dirname "$0")/.."
N=${NODE:-/home/ft/.nvm/versions/node/v22.23.2/bin/node}
W=${W:-/tmp/p62_run}; mkdir -p "$W"
CASES="ctrl_same_b1 ctrl_clear_b1 cancel_mid_b1 cancel_mid_b1_copy guard_lo_b1 guard_lo_b0 no_target_hi"
BANDOF(){ case "$1" in guard_lo_b0) echo 0;; *) echo 1;; esac; }
TAPE1=tape_long; TAPE0=tape_play1
fail(){ echo "★FAIL: $*"; exit 1; }
same(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 不是逐字节相同"; }

echo "== 已发表动态层复跑（P5b61 的 probe，作为等值证人的另一侧）=="
for b in 0 1 2 3; do
  $N tools/armcond_sub_probe.js --band $b --json "$W/probe$b.jsonl" --pin "$W/pin$b.json" > "$W/probe$b.out"
  same "$W/pin$b.json" "evidence/p5b61_sub_band$b.json" "带 $b 已发表动态层钉档仍复现得出来"
done

echo "== 新量具无干预基线（同一套钩子，不给 --iv-mode）=="
for b in 0 1 2 3; do
  $N tools/armcond_sub_iv.js --band $b --json "$W/p62_base$b.jsonl" --pin "$W/p62_base$b.json" > "$W/p62_base$b.out"
  if [ -z "${FAST:-}" ]; then
    $N tools/armcond_sub_iv.js --band $b --json "$W/p62_base$b.b.jsonl" --pin "$W/p62_base$b.b.json" > "$W/p62_base$b.b.out"
    same "$W/p62_base$b.jsonl" "$W/p62_base$b.b.jsonl" "带 $b 基线两跑事件流逐字节"
  fi
  same "$W/p62_base$b.json" "evidence/p5b62_base_band$b.json" "带 $b 基线钉档与入库件一致"
done
python3 evidence/p5b62_witness_baseline.py "$W" "$W" > "$W/witness.out" 2>&1 \
  || { cat "$W/witness.out"; fail "基线等值证人失败（上面已贴出逐带读数）"; }
cat "$W/witness.out"   # 逐带等值读数进交付日志：闸门日志的读者是人

echo "== 七个干预 case =="
ivargs(){ case "$1" in
  ctrl_same_b1)      echo "--iv-mode same --iv-root log\$853c --iv-frame 4270 --iv-slot 0";;
  ctrl_clear_b1)     echo "--iv-mode clear --iv-root log\$853c --iv-frame 4270 --iv-slot 0";;
  cancel_mid_b1)     echo "--iv-mode set --iv-root log\$853c --iv-frame 4270 --iv-slot 0";;
  cancel_mid_b1_copy)echo "--iv-mode set --iv-root log\$853c --iv-frame 4798 --iv-slot 0";;
  guard_lo_b1)       echo "--iv-mode set --iv-root log\$84c6 --iv-frame 1790 --iv-slot 0";;
  guard_lo_b0)       echo "--iv-mode set --iv-root log\$84c6 --iv-frame 3242 --iv-slot 0";;
  no_target_hi)      echo "--iv-mode set --iv-root log\$8587";;
  *) fail "没有 case $1 的干预参数（runs.sh 与期望表两处不合）";; esac; }
for c in $CASES; do
  b=$(BANDOF "$c"); tape=$([ "$b" = 0 ] && echo $TAPE0 || echo $TAPE1)
  # shellcheck disable=SC2046
  $N tools/armcond_sub_iv.js --band $b $(ivargs "$c") --json "$W/p62_iv_$c.jsonl" --pin "$W/p62_iv_$c.json" > "$W/p62_iv_$c.out" 2>&1
  if [ -z "${FAST:-}" ]; then
    # shellcheck disable=SC2046
    $N tools/armcond_sub_iv.js --band $b $(ivargs "$c") --json "$W/p62_iv_$c.b.jsonl" --pin "$W/p62_iv_$c.b.json" > "$W/p62_iv_$c.b.out" 2>&1
    same "$W/p62_iv_$c.jsonl" "$W/p62_iv_$c.b.jsonl" "case $c 干预事件流两跑逐字节"
  fi
  same "$W/p62_iv_$c.json" "evidence/p62_iv_$c.json" "case $c 干预钉档与入库件一致"
  $N tools/armcond_sub_pred.js --band $b --jsonl "$W/p62_iv_$c.jsonl" --tape "$tape" \
      --pinout "$W/p5b62_prediv_$c.json" > "$W/p62_prediv_$c.out" 2>&1
  grep -q 'FAIL=\[\]' "$W/p62_prediv_$c.out" || fail "case $c 解释器层 FAIL 非空＝反事实世界复算不跟手（见 $W/p62_prediv_$c.out）"
  echo "  [$c] 解释器层 $(grep -o 'FAIL=\[[^]]*\]' "$W/p62_prediv_$c.out" | tail -1) ／ $(grep -o '调用记录=[0-9]*' "$W/p62_prediv_$c.out" | tail -1)"
  same "$W/p5b62_prediv_$c.json" "evidence/p5b62_prediv_$c.json" "case $c 解释器层钉档与入库件一致"
  $N tools/armcond_sub_ivdiff.js --case "$c" --root "$W" --pinout "$W/p62_diff_$c.json" > "$W/p62_diff_$c.out" 2>&1 \
      || fail "case $c 比对层没通过（见 $W/p62_diff_$c.out）"
  same "$W/p62_diff_$c.json" "evidence/p62_diff_$c.json" "case $c 比对结果与入库件一致"
  python3 - "$W/p62_diff_$c.json" "$W/p62_base$b.json" <<'PYEOF'
import json, sys
d = json.load(open(sys.argv[1], encoding="utf-8")); base = json.load(open(sys.argv[2], encoding="utf-8"))
m = d["measure"]; dv = m["divergence"]; iv = m["ivStat"]; bs = base["stat"]
sty = ",".join("%s×%s" % (k, v) for k, v in sorted(iv.get("sty", {}).items()))
bsty = ",".join("%s×%s" % (k, v) for k, v in sorted(bs.get("sty", {}).items()))
fork = "无分叉" if dv["diffRecords"] == 0 else "f%s→f%s" % (dv["frontierF"], dv["lastDiffF"])
print("  [%s] 比对层 fail=%d 硬判据=%d 干预命中=%s｜流 %s→%s 条／差异 %s 条（%s）｜调用 %s→%s 采纳 %s→%s｜尾巴 基线 %s ⇄ 干预 %s"
      % (d["case"], len(d["fail"]), d["expect"]["hard"], iv.get("ivHit"),
         m["streamLens"]["base"], m["streamLens"]["iv"], dv["diffRecords"], fork,
         bs["calls"], iv.get("calls"), bs["c1"], iv.get("c1"), bsty, sty))
PYEOF
done

echo "== 变异电池 =="
P62_LIFE_DIR="$W" python3 evidence/p5b62_battery.py > "$W/battery.out" 2>&1 || fail "电池退出码非 0（有 BAD 档或基线输入缺失）"
same "$W/battery.out" evidence/p5b62_battery_out.txt "电池输出与入库件逐字节"
grep -q 'BAD=0' "$W/battery.out" || fail "电池里有 BAD 档"
grep -E '^合计' "$W/battery.out"
echo "== 全部通过：已发表件复跑／四带基线等值／七个干预 case／电池 =="
