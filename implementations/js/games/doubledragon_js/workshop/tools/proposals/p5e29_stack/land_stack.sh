#!/usr/bin/env bash
# P5e29 提案实物：两案**叠加**落地的一键工装（"批准甲＋三道门"＝一条命令）
# 用法：bash land_stack.sh <WORKSHOP_ROOT> <A|B> [none|smoke|full]
#   ＝ 先落 p5e25_8legs 的甲(A)或乙(B)，再把 p5e26 的三道字段语义级对账门接**到落出来的电池字节上**。
#   none＝只落地＋固定点＋九子门（缺省）；smoke/full＝再跑整档电池。
#
# ★为什么必须另有一枚"叠加专用"补丁（不是口径问题，是两处实测冲突）：
# 〔冲突一＝补丁上下文〕官方 06_battery_p5e26_field_audit_gate.patch 与甲/乙补丁都按**冻结字节**
#   f2989a0394feb82f 生成 ⇒ 先落甲案，06 的 STEP0 会 BASELINE_MISMATCH 拒绝；不带前提硬打实测
#   2/4 hunks FAILED＋留 ci_js_battery.sh.rej＋半落成 f2260774e0908f64（而 bash -n 仍 ok ⇒ 静默半落，见 §5 S2）。
# 〔冲突二＝判据常量〕06 里 `EXP_FIELD_AUDIT_N=4`（＝单档 gate 的名册枚数），可八枚腿一落，
#   evidence/ 的 p5e*_neg_*.json 是 **12** 枚 ⇒ 沿用 4 被 X2_expect_n 咬红（实测 §5 S3 首跑：
#   `RED (跨枚) X2_expect_n 名册 12 枚 ⇔ 钉值 --expect-n=4`；`p5e26_field_audit_evidence` 也随之红，
#   因为入库件 evidence/p5e26_field_audit.json 是按 4 枚导的）。
#   ⇒ 本 kit 的补丁把钉值改成 **12** 并同批重导那枚入库件（STEP4）＝"叠加不是拼补丁"的实物证据。
# 本 kit 的两枚补丁＝按"先落甲/先落乙之后的字节"重生成（生成命令见本目录 README.md）：
#   07_gate_on_A.patch（基线甲 3bc6a779c603b3ab ⇒ 287e11ce3edb906e）
#   08_gate_on_B.patch（基线乙 a0c9056ec0182d7d ⇒ a24beb4af27723ba）
#   与单档 gate 的增量逐行比＝23 行里 22 行逐字节同，唯一差异就是那枚钉值 4→12（§5 立证）。
#
# 牙＝沿用 ../README.md §4.1 那一族，任何一步红都 exit 1（绝不打印 DONE 后 rc=0）：
#   ① STEP0 基线指纹前提（冻结三件＋审计入库件旧钉值）＋**kit 补丁字节**先核（拿错补丁＝改任何字节之前就红）
#   ② STEP1 第一案＝直接调仓内 p5e25_8legs/land.sh <root> <A|B> none（不复制其逻辑）
#   ③ STEP2 中间指纹（甲 3bc6a779…／乙 a0c9056e…＋仪器行按档）④ STEP3 叠加补丁 -p0 --fuzz=0
#   ⑤ STEP3 落地后指纹＋ bash -n ＋ 命令位置字面 \n 静态自检 ⑥ STEP4 重导字段审计入库件（N=12）＋重钉其 sidecar＋strict 真校
#   ⑦ STEP5 repin_gate.py 重钉两本现值钉里的电池行 ⑧ STEP6 固定点必须看到 CONVERGED_BOTH
#      （fp_exp.sh 里 `for`+`break` 未收敛会静默落空＝§4.1 ⑧ 那枚坑 ⇒ 本脚本查日志判定，不看它的 rc）
#   ⑨ STEP7 九子门 rc ⑩ STEP8 full 档 runhome 前提（路径从被落地的电池字节现读，不写死 runhome 也不替你搬走）
#   ⑪ STEP8 电池 rc＋从 gates.tsv 现读数出的门数；全绿才 STACK_DONE ok。
set -uo pipefail
W=$(realpath "${1:?usage: land_stack.sh <WORKSHOP_ROOT> <A|B> [none|smoke|full]}")
MODE="${2:?usage: land_stack.sh <WORKSHOP_ROOT> <A|B> [none|smoke|full]}"
TIER="${3:-none}"
K="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
P="$(cd "$K/.." && pwd)"                       # tools/proposals
LOGDIR="${LOGDIR:-$(mktemp -d "${TMPDIR:-/tmp}/dd2_land_stack_${MODE}_${TIER}_XXXXXX")}"
LOG="$LOGDIR/land_stack.log"
mkdir -p "$LOGDIR"
LOGDIR="$(cd "$LOGDIR" && pwd)"   # ★P5e32：STEP8 要在 $W 里起电池 ⇒ 日志目录必须先绝对化，否则相对 LOGDIR 会在 cd 之后指错地方
S(){ echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
sha16(){ sha256sum "$1" | cut -c1-16; }
[ -f "$W/tools/ci_js_battery.sh" ] || { S "NOT_A_WORKSHOP_ROOT $W"; exit 1; }
case "$MODE" in A|B) :;; *) S "BAD_MODE $MODE（须 A 或 B）"; exit 1;; esac
case "$TIER" in none|smoke|full) :;; *) S "BAD_TIER $TIER（须 none|smoke|full）"; exit 1;; esac
for need in "$P/p5e25_8legs/land.sh" "$P/p5e26_gate_proposal/repin_gate.py" "$P/p5e26_gate_proposal/fp_exp.sh" \
            "$W/tools/p5e26_neg_field_audit.js" "$K/patches/07_gate_on_A.patch" "$K/patches/08_gate_on_B.patch"; do
  [ -f "$need" ] || { S "MISSING_KIT_PART $need"; exit 1; }
done
# ---- 指纹常量（改＝改判据＝记账；实测出处＝HANDOFF 段 266 ＋ ../README.md §2/§5）----
EXP_PRE_BATTERY=f2989a0394feb82f      # 冻结电池（六枚冻结件之一）＝两枚叠加补丁共同的**原始**基线
EXP_PRE_INSTR=82a4c659c2ddcbd4        # 差分负对照仪器（冻结件）
EXP_PRE_README=398                    # workshop README 基线行数
EXP_PRE_AUDIT_JSON=5fa3be3b40ff51e0   # 字段审计入库件＝按**四枚**导的那版（叠加档 STEP4 重导成 12 枚版）
EXP_PATCH_A=d72014b8d348e084          # 07_gate_on_A.patch 的字节（★动手前先核 ⇒ 拿错补丁（例如误用官方 06）
EXP_PATCH_B=94a55477ded69211          # 08_gate_on_B.patch 的字节    时在**改任何字节之前**就红，见 §5 S6）
EXP_MID_BATTERY_A=3bc6a779c603b3ab    # 先落甲案后的电池字节（＝甲案单档的 EXP_POST）
EXP_MID_BATTERY_B=a0c9056ec0182d7d    # 先落乙案后的电池字节
EXP_MID_INSTR_A=82a4c659c2ddcbd4      # 甲案不动冻结仪器
EXP_MID_INSTR_B=0e6a65e894a1c6e0      # 乙案动了 expect 表
EXP_POST_BATTERY_A=287e11ce3edb906e   # 甲案＋三道门（N=12）＝07 落出的电池字节（--fuzz=0 实测）
EXP_POST_BATTERY_B=a24beb4af27723ba   # 乙案＋三道门（N=12）＝08 落出的电池字节（--fuzz=0 实测）
EXP_N_STACK=12                        # 叠加档的名册枚数（4 原有＋8 腿）＝落进补丁里的那枚钉值
want_mid="$EXP_MID_BATTERY_A"; want_instr="$EXP_MID_INSTR_A"; want_post="$EXP_POST_BATTERY_A"; PS="07_gate_on_A.patch"
[ "$MODE" = B ] && { want_mid="$EXP_MID_BATTERY_B"; want_instr="$EXP_MID_INSTR_B"; want_post="$EXP_POST_BATTERY_B"; PS="08_gate_on_B.patch"; }
S "LAND_STACK_START W=$W mode=$MODE tier=$TIER kit=$K logdir=$LOGDIR"
S "STEP0 基线指纹前提（未落过任何提案的根；不对⇒拒绝，绝不硬打）"
for spec in "tools/ci_js_battery.sh:$EXP_PRE_BATTERY" "tools/p5e2_game_xcheck_neg.js:$EXP_PRE_INSTR" "evidence/p5e26_field_audit.json:$EXP_PRE_AUDIT_JSON"; do
  f="${spec%:*}"; want="${spec##*:}"; got="$(sha16 "$W/$f")"
  [ "$got" = "$want" ] || { S "  BASELINE_MISMATCH $f got=$got want=$want ⇒ 该根不是本 kit 的基线（已落过提案／另一批次）"; exit 1; }
  S "  基线 ok $f=$got"
done
RL=$(wc -l < "$W/README.md")
[ "$RL" = "$EXP_PRE_README" ] || { S "  BASELINE_MISMATCH README.md lines=$RL want=$EXP_PRE_README"; exit 1; }
S "  基线 ok README.md=$RL 行"
for spec in "$K/patches/07_gate_on_A.patch:$EXP_PATCH_A" "$K/patches/08_gate_on_B.patch:$EXP_PATCH_B"; do
  f="${spec%:*}"; want="${spec##*:}"; got="$(sha16 "$f")"
  [ "$got" = "$want" ] || { S "  KIT_PATCH_MISMATCH $(basename "$f") got=$got want=$want ⇒ kit 里的补丁不是本文件按它生成/实测的那枚（例：误用官方 06＝按冻结字节生成、钉值还是 4 的那枚 ⇒ 打到已落案的根上会半落）"; exit 1; }
  S "  补丁字节 ok $(basename "$f")=$got"
done
S "STEP1 第一案＝调仓内工装 $P/p5e25_8legs/land.sh（tier=none，不在此跑电池）"
FIRST_LOG="$LOGDIR/step1_first_landing.log"
LOGDIR="$LOGDIR/step1" bash "$P/p5e25_8legs/land.sh" "$W" "$MODE" none > "$FIRST_LOG" 2>&1; frc=$?
S "  land.sh rc=$frc tail=[$(tail -1 "$FIRST_LOG")]"
[ "$frc" = 0 ] || { S "FAIL first_landing rc=$frc（日志 $FIRST_LOG）"; exit 1; }
S "STEP2 中间指纹（第一案落出的字节须与提案实测同，否则第二枚补丁的前提不成立）"
MID=$(sha16 "$W/tools/ci_js_battery.sh"); INS=$(sha16 "$W/tools/p5e2_game_xcheck_neg.js")
S "  battery=$MID instr=$INS readme_lines=$(wc -l < "$W/README.md")"
[ "$MID" = "$want_mid" ] || { S "  MID_MISMATCH battery got=$MID want=$want_mid"; exit 1; }
[ "$INS" = "$want_instr" ] || { S "  MID_MISMATCH instrument got=$INS want=$want_instr"; exit 1; }
S "  中间指纹 ok（mode=$MODE）"
S "STEP3 叠加补丁 $PS（-p0 --fuzz=0；label 是裸文件名 ⇒ 必须在 tools/ 下打）"
( cd "$W/tools" && patch -p0 --fuzz=0 < "$K/patches/$PS" ) >>"$LOG" 2>&1; prc=$?
if [ "$prc" != 0 ]; then
  S "FAIL patch rc=$prc；.rej 清单=[$(ls "$W"/*.rej "$W"/*/*.rej 2>/dev/null | tr '\n' ' ')]"
  exit 1
fi
bash -n "$W/tools/ci_js_battery.sh" || { S "BASH_SYNTAX_FAIL"; exit 1; }
LIT=$(grep -nE '\\n[[:space:]]*(run|allgrep|say|na|red)' "$W/tools/ci_js_battery.sh" | wc -l)
POST=$(sha16 "$W/tools/ci_js_battery.sh")
S "  字面 \\n 在命令位置=$LIT（须 0）；叠加后电池 $POST（提案实测 $want_post）"
[ "$LIT" = 0 ] || { S "FAIL literal-n"; exit 1; }
[ "$POST" = "$want_post" ] || { S "  POST_MISMATCH battery got=$POST want=$want_post ⇒ 叠加补丁落出的字节与提案实测不同（重生成补丁须同步更新这里的常量并记账）"; exit 1; }
NVAL=$(sed -n 's/^EXP_FIELD_AUDIT_N=\([0-9][0-9]*\).*/\1/p' "$W/tools/ci_js_battery.sh" | head -1)  # ★行尾还有注释 ⇒ 必须截到数字为止（否则拿注释比数字必红）
[ "$NVAL" = "$EXP_N_STACK" ] || { S "  N_MISMATCH EXP_FIELD_AUDIT_N=$NVAL want=$EXP_N_STACK"; exit 1; }
S "  落地后指纹 ok（钉值已随补丁改为 $NVAL）"
S "STEP4 同批重导字段审计入库件（★叠加档名册 $EXP_N_STACK 枚 ⇒ 旧入库件是按 4 枚导的 ⇒ 不重导则 p5e26_field_audit_evidence 必红）"
( cd "$W" && node tools/p5e26_neg_field_audit.js --expect-n="$EXP_N_STACK" --json="evidence/p5e26_field_audit.json" ) > "$LOGDIR/land_stack.reaudit.log" 2>&1; arc=$?
S "  审计 rc=$arc 末行=[$(tail -1 "$LOGDIR/land_stack.reaudit.log")]"
[ "$arc" = 0 ] || { S "FAIL field_audit 重导 rc=$arc（日志 $LOGDIR/land_stack.reaudit.log）"; exit 1; }
( cd "$W" && awk '{print $2}' evidence/p5e26_field_audit.sha256 | xargs sha256sum > evidence/p5e26_field_audit.sha256.new ) || { S "SIDECAR_REPIN_FAIL"; exit 1; }
LN=$(grep -c . "$W/evidence/p5e26_field_audit.sha256.new")
[ "$LN" = 4 ] || { S "  SIDECAR_LINES $LN ≠ 4 ⇒ sidecar 名册形状变了，不落地"; exit 1; }
mv "$W/evidence/p5e26_field_audit.sha256.new" "$W/evidence/p5e26_field_audit.sha256" || { S "SIDECAR_MOVE_FAIL"; exit 1; }
( cd "$W" && LC_ALL=C sha256sum --strict --quiet -c evidence/p5e26_field_audit.sha256 ) \
  && S "  sidecar 重钉 4 条且 strict 真校 rc=0；审计入库件新字节=$(sha16 "$W/evidence/p5e26_field_audit.json")（mode=$MODE ⇒ verdict 随档不同，甲档 BLIND 多一枚）" \
  || { S "SIDECAR_SELFVERIFY_FAIL"; exit 1; }
S "STEP5 重钉两本现值钉里的电池行（repin_gate.py）"
python3 "$P/p5e26_gate_proposal/repin_gate.py" "$W" >>"$LOG" 2>&1 || { S "FAIL repin_gate"; exit 1; }
S "STEP6 固定点（★未收敛时 fp_exp.sh 会静默落空 ⇒ 本步骤以日志里 CONVERGED_BOTH 为准，不看它的 rc）"
FP="$LOGDIR/fp" bash "$P/p5e26_gate_proposal/fp_exp.sh" "$W" > "$LOGDIR/land_stack.fp.log" 2>&1; grc=$?
if ! grep -q "CONVERGED_BOTH" "$LOGDIR/land_stack.fp.log"; then
  S "FAIL fixed_point rc=$grc 且日志里没有 CONVERGED_BOTH（＝verify.sh 字节四轮内仍在变）"; tail -8 "$LOGDIR/land_stack.fp.log"; exit 1
fi
S "  $(grep 'CONVERGED_BOTH' "$LOGDIR/land_stack.fp.log" | tail -1)（rc=$grc）"
S "  tally=[$(grep -E '^LEDGERS' "$LOGDIR/land_stack.fp.log" | tail -1)]"
S "STEP7 九子门 p5d8_verify.sh"
( cd "$W" && bash tools/p5d8_verify.sh ) > "$LOGDIR/land_stack.verify.log" 2>&1; vr=$?
S "  verify rc=$vr tail=[$(tail -1 "$LOGDIR/land_stack.verify.log")]"
[ "$vr" = 0 ] || { S "FAIL verify rc=$vr"; exit 1; }
if [ "$TIER" != none ]; then
  if [ "$TIER" = full ]; then
    S "STEP8a runhome 前提（full 档专属；路径从被落地的电池字节现读）"
    for spec in D2 D3; do
      d="$(sed -n "s/^${spec}=//p" "$W/tools/ci_js_battery.sh" | head -1)"
      [ -n "$d" ] || { S "  RUNHOME_UNPARSED $spec（电池字节里没有 '${spec}=' 行 ⇒ 不是已知形状，拒绝起跑）"; exit 1; }
      if [ -d "$d" ] && [ -n "$(ls -A "$d" 2>/dev/null)" ]; then
        S "  RUNHOME_NOT_CLEAN $spec=$d（$(ls -A "$d" | wc -l) 项）⇒ clean_home 门必红＝白跑一整发 full；先 mv 走 runhome"; exit 1
      fi
      S "  runhome ok $spec=$d（不存在或空）"
    done
  fi
  S "STEP8 电池 $TIER（叠加档门数账＝单档再加 3：smoke 30/29、full 61/60（git/非 git）；八枚腿的 +16 只进 full）"
  # ★P5e32 修（实测缺陷）＝电池在 full 档**开头**就后台起两枚长跑差分腿，用的是**相对路径**
  #   `tools/machine_xcheck.js`（`tools/ci_js_battery.sh:156`），而电池自己的 `cd "$W"` 在第 193 行才发生
  #   ⇒ **调用方必须在 $W 里起它**。旧写法直接继承调用方 cwd（git 档＝仓根）⇒ 两枚长跑腿 `MODULE_NOT_FOUND`
  #   ⇒ full 必红（实测 54 门，见 HANDOFF 段 269）。smoke／none 档不起长跑腿 ⇒ 此前 smoke 全绿掩盖了它。
  ( cd "$W" && OUT="${OUT:-$LOGDIR/battery_stack_${TIER}}" bash tools/ci_js_battery.sh "$TIER" ) \
      > "$LOGDIR/land_stack.$TIER.log" 2>&1
  br=$?; echo "$br" > "$LOGDIR/land_stack.$TIER.rc"
  BOT="${OUT:-$LOGDIR/battery_stack_$TIER}"
  GTSV=$(ls -1 "$BOT"/*/gates.tsv "$BOT"/gates.tsv 2>/dev/null | head -1)
  OKC=NA; NAC=NA; TSVSHA=NA
  if [ -n "$GTSV" ]; then
    OKC=$(awk '$1=="ok"' "$GTSV" | wc -l); NAC=$(awk '$1=="na"' "$GTSV" | wc -l); TSVSHA=$(sha256sum "$GTSV" | cut -c1-16)
  fi
  S "  $TIER rc=$br tail=[$(tail -1 "$LOGDIR/land_stack.$TIER.log")] cwd_of_launch=$W"
  S "  现读数出的门数 ok=$OKC na=$NAC gates.tsv=$TSVSHA（$GTSV）"
  [ "$br" = 0 ] || { S "FAIL battery rc=$br（日志 $LOGDIR/land_stack.$TIER.log）"; exit 1; }
fi
S "STACK_DONE ok mode=$MODE tier=$TIER battery=stacked_$(sha16 "$W/tools/ci_js_battery.sh") field_audit_n=$EXP_N_STACK battery_rc=${br:-NA} logdir=$LOGDIR"
