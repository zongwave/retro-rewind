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
S "LAND_START W=$W mode=$MODE tier=$TIER kit=$K logdir=$LOGDIR"
S "STEP1 补丁（口径一律 -p0，从被改文件所在目录起；段 260 实测绝对路径头 -p9 不可移植）"
PS="01_battery_8legs.patch"
[ "$MODE" = B ] && PS="$PS 03_battery_ms_nmi_tape2p.patch 04_instrument_expect_caught.patch"
( cd "$W/tools" && for p in $PS; do patch -p0 < "$K/patches/$p" || exit 1; done ) >>"$LOG" 2>&1 || { S "PATCH_FAIL"; exit 1; }
( cd "$W" && patch -p0 < "$K/patches/02_readme_proposal_8legs.patch" ) >>"$LOG" 2>&1 || { S "PATCH_README_FAIL"; exit 1; }
grep -n '\\n[[:space:]]*\(run\|allgrep\|say\|na\|red\)\b' "$W/tools/ci_js_battery.sh" > "$LOGDIR/land_${MODE}.literal_bs_n.txt" 2>&1
S "  静态自检：字面 backslash-n 落在命令位置＝$(grep -c . "$LOGDIR/land_${MODE}.literal_bs_n.txt") 处（本段实踩过的缺陷族，见 HANDOFF 段 261）"
bash -n "$W/tools/ci_js_battery.sh" || { S "BASH_SYNTAX_FAIL"; exit 1; }
S "  battery=$(sha256sum "$W/tools/ci_js_battery.sh"|cut -c1-16) instr=$(sha256sum "$W/tools/p5e2_game_xcheck_neg.js"|cut -c1-16) readme_lines=$(wc -l < "$W/README.md")"
S "STEP2 落 8 枚读数件（先核来源名册，再落仓，再核落仓字节），sidecar 台账现算派生"
FD="$K/files_A"; [ "$MODE" = B ] && FD="$K/files"
( cd "$FD" && LC_ALL=C sha256sum --strict --quiet -c "$FD/MANIFEST.sha256" ) && S "  源读数件 strict-verify rc=0 (mode=$MODE dir=$FD)" || { S "SOURCE_READOUT_MISMATCH"; exit 1; }
cp "$FD"/p5e14_neg_idiom_*.json "$W/evidence/" || { S "COPY_FAIL"; exit 1; }
( cd "$W/evidence" && LC_ALL=C sha256sum --strict --quiet -c "$FD/MANIFEST.sha256" ) && S "  落仓读数件 strict-verify rc=0" || { S "READOUT_MISMATCH"; exit 1; }
( cd "$W" && sha256sum $(ls evidence/p5e14_neg_idiom_*.json | sort) > evidence/p5e14_neg_legs.sha256 ) || { S "SIDECAR_FAIL"; exit 1; }
S "  sidecar 派生＝$(grep -c . "$W/evidence/p5e14_neg_legs.sha256") 条（现算，非入库件）"
S "STEP3-4 手工重钉＋固定点**迭代到 verify.sh 字节不再变**（一次到位不行＝自指：EXP_* 回灌改了 tools/p5d8_verify.sh，而它自己正被 selfsum 制品钉着；段 261 实踩）"
VSHA0=""
for i in 1 2 3 4; do
  python3 "$K/repin.py" "$W" >>"$LOG" 2>&1 || { S "REPIN_FAIL iter=$i"; exit 1; }
  bash "$K/fp.sh" "$W" >>"$LOG" 2>&1 || { S "FP_FAIL iter=$i"; exit 1; }
  VSHA=$(sha256sum "$W/tools/p5d8_verify.sh" | cut -c1-16)
  S "  iter=$i verify_sha=$VSHA tally=[$(python3 -c "import json;t=json.load(open('$W/evidence/p5d8_tally.json'))['tally'];print(t['ledger_files'],t['entries_machine'],t['entry_verdicts']['match'],t['manifest_paths'])")]"
  [ "$VSHA" = "$VSHA0" ] && { S "  CONVERGED_BOTH at iter=$i"; break; }
  VSHA0="$VSHA"
done
S "STEP5 九子门 p5d8_verify.sh"
( cd "$W" && bash tools/p5d8_verify.sh ) > "$LOGDIR/land_${MODE}.verify.log" 2>&1; S "  verify rc=$? tail=[$(tail -1 "$LOGDIR/land_${MODE}.verify.log")]"
if [ "$TIER" != none ]; then
  S "STEP6 电池 $TIER"
  ( cd "$W" && OUT=${OUT:-$LOGDIR/battery_${MODE}_${TIER}} bash tools/ci_js_battery.sh "$TIER" ) > "$LOGDIR/land_${MODE}.$TIER.log" 2>&1
  S "  $TIER rc=$? tail=[$(tail -1 "$LOGDIR/land_${MODE}.$TIER.log")]"
fi
S "LAND_DONE mode=$MODE tier=$TIER logdir=$LOGDIR"
