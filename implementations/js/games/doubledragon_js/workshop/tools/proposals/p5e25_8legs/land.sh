#!/usr/bin/env bash
# 【提案 (甲)/(乙) 一键落地】把八枚 P5e14 形状腿（其中 idiom-multispan-nmi 一枚两档不同）落进一个 workshop 根。
# 用法：bash land.sh <workshop_root> <A|B> [smoke|full|none]
#   A＝八枚腿全用现带子（不动冻结件）；B＝其中 idiom-multispan-nmi 一枚换 tape_2p（动冻结件 :110 的 expect）
# 前提：该根＝已批准批次的基线字节（tools/ci_js_battery.sh 现 f2989a0394fe…，p5e2_game_xcheck_neg.js 现 82a4c659c2dd…）
# ★批准前不要跑：它会改 workshop/** 字节（含一枚冻结件的 expect 表）＝本线需用户批准的第 (1) 项。
#
# 本版＝段 261 那枚 /tmp 版入仓时的四处随动（对账见 ../README.md §4，逐条都是审核方点过名或本线实踩的）：
#   ①★日志名按模式区分＝land_${MODE}.$TIER.log / land_${MODE}.verify.log（审核方 P5e25 审核第 3 节原文：
#      旧版写死 land_b.* ⇒ 连跑 A、B 互覆日志）；连跑两档不再需要事先 cp 保日志；
#   ②kit 根＝脚本自身所在目录（旧版写死 K=/tmp/p5e264/kit ⇒ 换机器/换检出即失效）；
#   ③★不再 cp 一枚写死的 sidecar 台账：`evidence/p5e14_neg_legs.sha256` 改由**读数件现算派生**
#      （sha 由 json 现读＝永不分家；同时避免未落地时那枚 `evidence/…` 路径的台账在普查里算成 missing_uncommitted）；
#   ④读数件名册 MANIFEST.sha256 只钉 8 枚 json（旧版多钉的那枚 sidecar 已随 ③ 消失）。
#
# 本版＝P5e28 补的四处"批准即用该有的牙"（缘起＝本线自审：一键脚本任何一步红都不许走到 LAND_DONE）：
#   ⑤★落地前提＝基线指纹（电池/仪器 sha ＋ README 行数）——不对就**拒绝落地**，而不是让 patch 靠
#     fuzz 半落；两案要叠加落地必须按新基线重新生成补丁（见 ../README.md §5）；
#   ⑥★补丁一律 --fuzz=0（上下文漂了就红，不接受"差一行也给你打上"）；
#   ⑦★打完补丁比对**落地后指纹**（甲 3bc6a779c603b3ab…／乙 a0c9056ec0182d7d…，实测见 HANDOFF 段 264 ⑥/⑫）＝补丁落出的
#     字节必须与提案实测逐字节同；
#   ⑧★固定点没收敛／九子门红／电池 rc≠0 ⇒ 一律 exit 1（旧版只把 rc 打进日志，最后照样 LAND_DONE）。
#   ⑨★P5e28 补的第二批牙＝full 档开跑前检查 runhome（路径从电池字节现读，不写死）：非空⇒电池里的
#     p5d2_clean_home/p5d3_clean_home 必红＝白跑一整发 full（段 264 ⑧ 实踩过两发，白耗一小时）。
set -uo pipefail
W=$(realpath "${1:?usage: land.sh <workshop_root> <A|B> [tier]}")
MODE="${2:?usage: land.sh <workshop_root> <A|B> [tier]}"
TIER="${3:-none}"
K="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOGDIR="${LOGDIR:-$(mktemp -d "${TMPDIR:-/tmp}/dd2_land_${MODE}_XXXXXX")}"
LOG="$LOGDIR/land_${MODE}.log"
mkdir -p "$LOGDIR"
S(){ echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
[ -f "$W/tools/ci_js_battery.sh" ] || { S "NOT_A_WORKSHOP_ROOT $W"; exit 1; }
case "$MODE" in A|B) :;; *) S "BAD_MODE $MODE（须 A 或 B）"; exit 1;; esac
# ---- 指纹常量（改＝改判据＝记账；实测出处＝HANDOFF 段 264 表＋本文件末行两证）----
EXP_PRE_BATTERY=f2989a0394feb82f     # 冻结电池基线（六枚冻结件之一）
EXP_PRE_INSTR=82a4c659c2ddcbd4       # 差分负对照仪器基线（六枚冻结件之一）
EXP_PRE_README=398                   # workshop README 基线行数
EXP_POST_BATTERY_A=3bc6a779c603b3ab  # 甲档落地后的电池字节
EXP_POST_BATTERY_B=a0c9056ec0182d7d  # 乙档落地后的电池字节
EXP_POST_INSTR_A=82a4c659c2ddcbd4    # 甲档不动冻结件 ⇒ 与基线同
EXP_POST_INSTR_B=0e6a65e894a1c6e0    # 乙档动 p5e2_game_xcheck_neg.js 的 expect 表
sha16(){ sha256sum "$1" | cut -c1-16; }
want_bat="$EXP_POST_BATTERY_A"; want_instr="$EXP_POST_INSTR_A"
[ "$MODE" = B ] && { want_bat="$EXP_POST_BATTERY_B"; want_instr="$EXP_POST_INSTR_B"; }
S "LAND_START W=$W mode=$MODE tier=$TIER kit=$K logdir=$LOGDIR"
S "STEP0 基线指纹前提（不对⇒拒绝落地，绝不让 patch 靠 fuzz 半落）"
for spec in "tools/ci_js_battery.sh:$EXP_PRE_BATTERY" "tools/p5e2_game_xcheck_neg.js:$EXP_PRE_INSTR"; do
  f="${spec%:*}"; want="${spec##*:}"; got="$(sha16 "$W/$f")"
  [ "$got" = "$want" ] || { S "  BASELINE_MISMATCH $f got=$got want=$want ⇒ 本补丁是按 $want 生成的；该根不是本提案基线（已落过提案／另一批次 ⇒ 需按新基线重生成补丁，见 ../README.md §5）"; exit 1; }
  S "  基线 ok $f=$got"
done
RL=$(wc -l < "$W/README.md")
[ "$RL" = "$EXP_PRE_README" ] || { S "  BASELINE_MISMATCH README.md lines=$RL want=$EXP_PRE_README"; exit 1; }
S "  基线 ok README.md=$RL 行"
S "STEP1 补丁（口径一律 -p0，从被改文件所在目录起；段 260 实测绝对路径头 -p9 不可移植）"
PS="01_battery_8legs.patch"
[ "$MODE" = B ] && PS="$PS 03_battery_ms_nmi_tape2p.patch 04_instrument_expect_caught.patch"
( cd "$W/tools" && for p in $PS; do patch -p0 --fuzz=0 < "$K/patches/$p" || exit 1; done ) >>"$LOG" 2>&1 || { S "PATCH_FAIL"; exit 1; }
( cd "$W" && patch -p0 --fuzz=0 < "$K/patches/02_readme_proposal_8legs.patch" ) >>"$LOG" 2>&1 || { S "PATCH_README_FAIL"; exit 1; }
grep -n '\\n[[:space:]]*\(run\|allgrep\|say\|na\|red\)\b' "$W/tools/ci_js_battery.sh" > "$LOGDIR/land_${MODE}.literal_bs_n.txt" 2>&1
S "  静态自检：字面 backslash-n 落在命令位置＝$(grep -c . "$LOGDIR/land_${MODE}.literal_bs_n.txt") 处（本段实踩过的缺陷族，见 HANDOFF 段 261）"
bash -n "$W/tools/ci_js_battery.sh" || { S "BASH_SYNTAX_FAIL"; exit 1; }
BS=$(sha16 "$W/tools/ci_js_battery.sh"); IS=$(sha16 "$W/tools/p5e2_game_xcheck_neg.js"); RLN=$(wc -l < "$W/README.md")
S "  battery=$BS instr=$IS readme_lines=$RLN"
[ "$BS" = "$want_bat" ] || { S "  POST_MISMATCH battery got=$BS want=$want_bat ⇒ 补丁落出的字节与提案实测不同（重生成补丁须同步更新本文件指纹常量并记账）"; exit 1; }
[ "$IS" = "$want_instr" ] || { S "  POST_MISMATCH instrument got=$IS want=$want_instr"; exit 1; }
S "  落地后指纹 ok（mode=$MODE 与提案实测逐字节同）"
S "STEP2 落 8 枚读数件（先核来源名册，再落仓，再核落仓字节），sidecar 台账现算派生"
FD="$K/files_A"; [ "$MODE" = B ] && FD="$K/files"
( cd "$FD" && LC_ALL=C sha256sum --strict --quiet -c "$FD/MANIFEST.sha256" ) && S "  源读数件 strict-verify rc=0 (mode=$MODE dir=$FD)" || { S "SOURCE_READOUT_MISMATCH"; exit 1; }
cp "$FD"/p5e14_neg_idiom_*.json "$W/evidence/" || { S "COPY_FAIL"; exit 1; }
( cd "$W/evidence" && LC_ALL=C sha256sum --strict --quiet -c "$FD/MANIFEST.sha256" ) && S "  落仓读数件 strict-verify rc=0" || { S "READOUT_MISMATCH"; exit 1; }
NL=$(ls "$W"/evidence/p5e14_neg_idiom_*.json | wc -l)
[ "$NL" = 8 ] || { S "  LEG_COUNT $NL ≠ 8 ⇒ 落仓读数件枚数不对，sidecar 不许派生"; exit 1; }
( cd "$W" && sha256sum evidence/p5e14_neg_idiom_*.json > evidence/p5e14_neg_legs.sha256 ) || { S "SIDECAR_FAIL"; exit 1; }
( cd "$W" && LC_ALL=C sha256sum --strict --quiet -c evidence/p5e14_neg_legs.sha256 ) \
  && S "  sidecar 派生＝$(grep -c . "$W/evidence/p5e14_neg_legs.sha256") 条（现算，非入库件）且自校验 rc=0" \
  || { S "SIDECAR_SELFVERIFY_FAIL"; exit 1; }
S "STEP3-4 手工重钉＋固定点**迭代到 verify.sh 字节不再变**（一次到位不行＝自指：EXP_* 回灌改了 tools/p5d8_verify.sh，而它自己正被 selfsum 制品钉着；段 261 实踩）"
VSHA0=""
for i in 1 2 3 4; do
  python3 "$K/repin.py" "$W" >>"$LOG" 2>&1 || { S "REPIN_FAIL iter=$i"; exit 1; }
  bash "$K/fp.sh" "$W" >>"$LOG" 2>&1 || { S "FP_FAIL iter=$i"; exit 1; }
  VSHA=$(sha256sum "$W/tools/p5d8_verify.sh" | cut -c1-16)
  S "  iter=$i verify_sha=$VSHA tally=[$(python3 -c "import json;t=json.load(open('$W/evidence/p5d8_tally.json'))['tally'];print(t['ledger_files'],t['entries_machine'],t['entry_verdicts']['match'],t['manifest_paths'])")]"
  [ "$VSHA" = "$VSHA0" ] && { S "  CONVERGED_BOTH at iter=$i"; CONV=1; break; }
  VSHA0="$VSHA"
done
[ "${CONV:-0}" = 1 ] || { S "  固定点未收敛（4 轮内 verify.sh 字节仍在变）＝自指坑复发 ⇒ 拒绝当成落地成功"; exit 1; }
S "STEP5 九子门 p5d8_verify.sh"
( cd "$W" && bash tools/p5d8_verify.sh ) > "$LOGDIR/land_${MODE}.verify.log" 2>&1; vr=$?
S "  verify rc=$vr tail=[$(tail -1 "$LOGDIR/land_${MODE}.verify.log")]"
[ "$vr" = 0 ] || { S "FAIL verify rc=$vr"; exit 1; }
if [ "$TIER" != none ]; then
  if [ "$TIER" = full ]; then
    S "STEP6a runhome 前提（full 档专属；路径从电池字节现读，本脚本不写死 runhome 也不替你搬走别人的 runhome）"
    for spec in D2 D3; do
      d="$(sed -n "s/^${spec}=//p" "$W/tools/ci_js_battery.sh" | head -1)"
      [ -n "$d" ] || { S "  RUNHOME_UNPARSED $spec（电池字节里没有 '${spec}=' 行 ⇒ 电池不是已知形状，拒绝起跑）"; exit 1; }
      if [ -d "$d" ] && [ -n "$(ls -A "$d" 2>/dev/null)" ]; then
        S "  RUNHOME_NOT_CLEAN $spec=$d（$(ls -A "$d" | wc -l) 项）⇒ 该档的 clean_home 门必红＝白跑一整发 full；先把 runhome mv 到带批次名的 .bak 再跑"; exit 1
      fi
      S "  runhome ok $spec=$d（不存在或空）"
    done
  fi
  S "STEP6 电池 $TIER"
  ( cd "$W" && OUT="${OUT:-$LOGDIR/battery_${MODE}_${TIER}}" bash tools/ci_js_battery.sh "$TIER" ) > "$LOGDIR/land_${MODE}.$TIER.log" 2>&1
  br=$?; echo "$br" > "$LOGDIR/land_${MODE}.$TIER.rc"
  S "  $TIER rc=$br tail=[$(tail -1 "$LOGDIR/land_${MODE}.$TIER.log")]"
  [ "$br" = 0 ] || { S "FAIL battery rc=$br（日志 $LOGDIR/land_${MODE}.$TIER.log）"; exit 1; }
fi
S "LAND_DONE ok mode=$MODE tier=$TIER battery_rc=0 logdir=$LOGDIR"
