#!/usr/bin/env bash
# P5e26 提案的一键落地：把"负对照字段语义级对账"三道门接进冻结电池 tools/ci_js_battery.sh
# 用法：land_gate.sh <WORKSHOP_ROOT> [none|smoke|full]     （缺省 none＝只落地＋固定点＋九子门）
# ★这一档**必然**动冻结件 tools/ci_js_battery.sh（f2989a0394fe… -> 3943525d329d…）⇒ 需用户批准
# 入仓版随动（对账见 ../README.md §4）：kit 根＝脚本自身目录；固定点/日志落 ${TMPDIR} 下带模式名的目录，
#   不再写死 /tmp/p5e269*（审核方 P5e25 审核第 3、4 节：日志按模式区分＋不要只依赖共享 /tmp）。
# P5e28 补的牙（与 p5e25_8legs/land.sh 同一族）：①STEP0 基线指纹前提（不对⇒拒绝落地）；
#   ②补丁 --fuzz=0；③STEP2 比对落地后指纹（与提案实测逐字节同）；④BAD_TIER 早失败；
#   ⑤full 档开跑前检查 runhome（路径从电池字节现读）：非空⇒clean_home 门必红＝白跑一整发（段 264 ⑧ 实踩）。
set -uo pipefail
W="${1:?usage: land_gate.sh <WORKSHOP_ROOT> [none|smoke|full]}"
TIER="${2:-none}"
KIT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOGDIR="${LOGDIR:-$(mktemp -d "${TMPDIR:-/tmp}/dd2_land_gate_${TIER}_XXXXXX")}"
mkdir -p "$LOGDIR"
say(){ echo "== [$(date -u +%FT%TZ)] $*"; }
cd "$W" || exit 1
sha16(){ sha256sum "$1" | cut -c1-16; }
EXP_PRE_BATTERY=f2989a0394feb82f    # 本补丁的生成基线＝冻结电池（改＝改判据＝记账）
EXP_POST_BATTERY=3943525d329daaa5   # 提案实测落出的电池字节（HANDOFF 段 264 ⑥(3)）
case "$TIER" in none|smoke|full) :;; *) say "BAD_TIER $TIER（须 none|smoke|full）"; exit 1;; esac
say "STEP0 基线指纹前提（不对⇒拒绝落地，绝不让补丁靠 fuzz 半落）"
GOT="$(sha16 "$W/tools/ci_js_battery.sh")"
[ "$GOT" = "$EXP_PRE_BATTERY" ] || { say "  BASELINE_MISMATCH battery got=$GOT want=$EXP_PRE_BATTERY ⇒ 该根不是本补丁的基线（已落过别的提案 ⇒ 需按新基线重生成补丁，见 ../README.md §5）"; exit 1; }
say "  基线 ok tools/ci_js_battery.sh=$GOT"
say "STEP1 打补丁（-p0 --fuzz=0，label 是裸文件名 ⇒ 必须在 tools/ 下打）"
( cd "$W/tools" && patch -p0 --fuzz=0 < "$KIT/patches/06_battery_p5e26_field_audit_gate.patch" ) || { say "FAIL patch"; exit 1; }
say "STEP2 bash -n ＋ 命令位置字面 backslash-n 静态自检（段 260 那处坑）"
bash -n "$W/tools/ci_js_battery.sh" || { say "FAIL bash -n"; exit 1; }
LIT=$(grep -nE '\\n[[:space:]]*(run|allgrep|say|na|red)' "$W/tools/ci_js_battery.sh" | wc -l)
BS="$(sha16 "$W/tools/ci_js_battery.sh")"
say "字面 \\n 在命令位置 $LIT 处（须为 0）；电池新字节 $BS（提案实测 $EXP_POST_BATTERY）"
[ "$LIT" = 0 ] || { say "FAIL literal-n"; exit 1; }
[ "$BS" = "$EXP_POST_BATTERY" ] || { say "POST_MISMATCH battery got=$BS want=$EXP_POST_BATTERY ⇒ 补丁落出的字节与提案实测不同（重生成补丁须同步更新指纹常量并记账）"; exit 1; }
say "  落地后指纹 ok"
say "STEP3 重钉两本现值钉台账里的电池行"
python3 "$KIT/repin_gate.py" "$W" || { say "FAIL repin_gate"; exit 1; }
say "STEP4 固定点四步（audit -> 六件回灌 -> EXP_* 回灌 -> selfsum -> 复算比对＋九子门）"
FP="$LOGDIR/fp" bash "$KIT/fp_exp.sh" "$W" > "$LOGDIR/land_gate.fp.log" 2>&1 || { say "FAIL fp（日志 $LOGDIR/land_gate.fp.log）"; tail -12 "$LOGDIR/land_gate.fp.log"; exit 1; }
tail -12 "$LOGDIR/land_gate.fp.log"
say "STEP5 九子门"
( cd "$W" && bash tools/p5d8_verify.sh > "$LOGDIR/land_gate.verify.log" 2>&1 ); vr=$?
tail -1 "$LOGDIR/land_gate.verify.log"; [ "$vr" = 0 ] || { say "FAIL verify rc=$vr"; exit 1; }
if [ "$TIER" != none ]; then
  if [ "$TIER" = full ]; then
    say "STEP6a runhome 前提（full 档专属；路径从电池字节现读，不写死 runhome）"
    for spec in D2 D3; do
      d="$(sed -n "s/^${spec}=//p" "$W/tools/ci_js_battery.sh" | head -1)"
      [ -n "$d" ] || { say "  RUNHOME_UNPARSED $spec（电池字节里没有 '${spec}=' 行）"; exit 1; }
      if [ -d "$d" ] && [ -n "$(ls -A "$d" 2>/dev/null)" ]; then
        say "  RUNHOME_NOT_CLEAN $spec=$d（$(ls -A "$d" | wc -l) 项）⇒ clean_home 门必红＝白跑一整发 full；先 mv 走 runhome 再跑"; exit 1
      fi
      say "  runhome ok $spec=$d（不存在或空）"
    done
  fi
  say "STEP6 tier=$TIER 整档电池"
  OUT="$LOGDIR/battery_$TIER" bash "$W/tools/ci_js_battery.sh" "$TIER" > "$LOGDIR/land_gate.$TIER.log" 2>&1
  rc=$?; echo "$rc" > "$LOGDIR/land_gate.$TIER.rc"; tail -1 "$LOGDIR/land_gate.$TIER.log"
  [ "$rc" = 0 ] || { say "FAIL battery rc=$rc"; exit 1; }
fi
say "LAND_GATE_DONE ok tier=$TIER logdir=$LOGDIR"
