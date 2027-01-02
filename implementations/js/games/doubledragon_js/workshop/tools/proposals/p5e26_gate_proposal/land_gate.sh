#!/usr/bin/env bash
# P5e26 提案的一键落地：把"负对照字段语义级对账"三道门接进冻结电池 tools/ci_js_battery.sh
# 用法：land_gate.sh <WORKSHOP_ROOT> [none|smoke|full]     （缺省 none＝只落地＋固定点＋九子门）
# ★这一档**必然**动冻结件 tools/ci_js_battery.sh（f2989a0394fe… -> 3943525d329d…）⇒ 需用户批准
# 入仓版随动（对账见 ../README.md §4）：kit 根＝脚本自身目录；固定点/日志落 ${TMPDIR} 下带模式名的目录，
#   不再写死 /tmp/p5e269*（审核方 P5e25 审核第 3、4 节：日志按模式区分＋不要只依赖共享 /tmp）。
set -uo pipefail
W="${1:?usage: land_gate.sh <WORKSHOP_ROOT> [none|smoke|full]}"
TIER="${2:-none}"
KIT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOGDIR="${LOGDIR:-$(mktemp -d "${TMPDIR:-/tmp}/dd2_land_gate_${TIER}_XXXXXX")}"
mkdir -p "$LOGDIR"
say(){ echo "== [$(date -u +%FT%TZ)] $*"; }
cd "$W" || exit 1
say "STEP1 打补丁（-p0，label 是裸文件名 ⇒ 必须在 tools/ 下打）"
( cd "$W/tools" && patch -p0 < "$KIT/patches/06_battery_p5e26_field_audit_gate.patch" ) || { say "FAIL patch"; exit 1; }
say "STEP2 bash -n ＋ 命令位置字面 backslash-n 静态自检（段 260 那处坑）"
bash -n "$W/tools/ci_js_battery.sh" || { say "FAIL bash -n"; exit 1; }
LIT=$(grep -nE '\\n[[:space:]]*(run|allgrep|say|na|red)' "$W/tools/ci_js_battery.sh" | wc -l)
say "字面 \\n 在命令位置 $LIT 处（须为 0）；电池新字节 $(sha256sum "$W/tools/ci_js_battery.sh" | cut -c1-16)"
[ "$LIT" = 0 ] || { say "FAIL literal-n"; exit 1; }
say "STEP3 重钉两本现值钉台账里的电池行"
python3 "$KIT/repin_gate.py" "$W" || { say "FAIL repin_gate"; exit 1; }
say "STEP4 固定点四步（audit -> 六件回灌 -> EXP_* 回灌 -> selfsum -> 复算比对＋九子门）"
FP="$LOGDIR/fp" bash "$KIT/fp_exp.sh" "$W" > "$LOGDIR/land_gate.fp.log" 2>&1 || { say "FAIL fp（日志 $LOGDIR/land_gate.fp.log）"; tail -12 "$LOGDIR/land_gate.fp.log"; exit 1; }
tail -12 "$LOGDIR/land_gate.fp.log"
say "STEP5 九子门"
( cd "$W" && bash tools/p5d8_verify.sh > "$LOGDIR/land_gate.verify.log" 2>&1 ); vr=$?
tail -1 "$LOGDIR/land_gate.verify.log"; [ "$vr" = 0 ] || { say "FAIL verify rc=$vr"; exit 1; }
if [ "$TIER" != none ]; then
  say "STEP6 tier=$TIER 整档电池"
  OUT="$LOGDIR/battery_$TIER" bash "$W/tools/ci_js_battery.sh" "$TIER" > "$LOGDIR/land_gate.$TIER.log" 2>&1
  rc=$?; echo "$rc" > "$LOGDIR/land_gate.$TIER.rc"; tail -1 "$LOGDIR/land_gate.$TIER.log"
  [ "$rc" = 0 ] || { say "FAIL battery rc=$rc"; exit 1; }
fi
say "LAND_GATE_DONE ok tier=$TIER logdir=$LOGDIR"
