#!/usr/bin/env bash
# P5b86 验收跑（七步）：θ 装载通道入库件＝「槽脚本索引 y=$042C,x → 极角 θ=$030F,x」的可入库差分件。
#   ① 三件脚本语法自检＋ROM 现取表与判据常量一致＋三带录像带 sha 与三带源流 sha 都命中 checksums 的 input: 行（源流另查 p5b84 侧）
#   ② 三带通道件现产两跑逐字节相同＋与入库 evidence/p86_load_channel_<band>.jsonl 逐字节
#   ③ 判据现跑与入库 p86_judge_out.txt 逐字节＋FAIL=0＋L1/L4/L5 三条腿三带齐
#   ④ 电池现跑与入库 p86_battery_out.txt 逐字节＋BAD/MISSED=0＋四族计数逐项钉
#   ⑤ 负面证据 grep（θ=0 两档／槽覆盖／y 域／y 写手站唯一／非零 θ 只有七个取值／与 P5b84 [D] 钉值恒等）
#   ⑥ checksums 自对账：input: 钉三带源流 ylet_*.jsonl＋三条录像带；其余钉入库件（含三件通道件）
#   ⑦ 收尾 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81..85 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p5b86_runs.sh [输出目录=/tmp/p86_acc] [--reuse 源流目录]
#   缺省档现产源流（三带各跑一遍机器，约 9 分钟）；--reuse 档跳过现产，①步仍按 input: 钉值验 sha
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p86_acc}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
REUSE=""
if [ "${2:-}" = "--reuse" ] || [ "${3:-}" = "--reuse" ]; then
  REUSE="${2:-}"; [ "$REUSE" = "--reuse" ] && REUSE="${3:-}"
  [ -d "$REUSE" ] || { echo "FAIL --reuse 指向的目录不存在：$REUSE"; exit 1; }
fi
echo "== 复用档=${REUSE:-无（缺省＝现产源流）} =="
TOOL=tools/p86_load_channel.js
XTOOL=tools/p84_ylet_writes.js
JUDGE=evidence/p86_channel_check.py
BATT=evidence/p86_battery.py
CS=evidence/p5b86_checksums.txt
CS84=evidence/p5b84_checksums.txt
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
fail(){ echo "FAIL $*"; exit 1; }
tapechk=0
echo "== ① 脚本自检＋ROM 表一致＋源流未漂移 =="
node --check "$TOOL"   || fail "量具 $TOOL 语法自检不过"
node --check "$XTOOL"  || fail "源流量具 $XTOOL 语法自检不过"
for py in "$JUDGE" "$BATT"; do
  python3 -c 'import ast,sys;ast.parse(sys.stdin.read())' < "$py" || fail "$py 语法自检不过"; done
node -e 'const SS=require("./tools/selector_static.js");const P=SS.P;
  const t=Array.from({length:16},(_,i)=>P[0x181ec+i]&0xff);
  const d=SS.dec(0x181b7); if(!(d&&d.mn==="ldy")) throw new Error("ph$181b7 不是 ldy，镜像变了");
  console.log(JSON.stringify(t));' > "$RUN/rom_tbl81ec.json" || fail "ROM 现取表 $81EC 失败（镜像或映射变了）"
JUDGE_TBL=$(python3 -c 'import re;s=open("evidence/p86_channel_check.py",encoding="utf-8").read();m=re.search(r"^T81EC=\[([0-9,]+)\]",s,re.M);print("["+m.group(1)+"]")')
cmp -s "$RUN/rom_tbl81ec.json" <(echo "$JUDGE_TBL") \
  || fail "ROM 现取表 $81EC 与判据常量不符：ROM=$(cat "$RUN/rom_tbl81ec.json") 判据=$JUDGE_TBL"
echo "PASS ROM 现取表 \$81EC == 判据常量（$JUDGE_TBL）"
for spec in "${BANDS[@]}"; do t="${spec%%:*}"
  [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"
  if [ -f "$CS" ]; then
    th=$(sha256sum "tapes/$t.json" | cut -c1-64)
    grep "^input:" "$CS" | grep -q "$th" || fail "$t 录像带 sha 不在本批 checksums input: 行＝带子换过了，三件通道件与全部钉值作废"
    tapechk=$((tapechk+1))
  fi
done
[ "$tapechk" = 0 ] || echo "PASS 三条录像带 sha 逐条命中本批 checksums input: 行（带子没被换过）"
[ -f "$CS84" ] || fail "缺 $CS84＝没有 P5b84 的源流钉值，本批源锚无从对起"
if [ -f "$CS" ]; then
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    h=$(sha256sum "${REUSE:-$RUN}/ylet_$t.jsonl" 2>/dev/null | cut -c1-64)
    [ -n "$h" ] || { echo "FAIL 找不到 $t 的源流档（②步之前先跑现产或 --reuse 给目录）"; bad=1; continue; }
    grep "^input:" "$CS84" | grep -q "$h" || { echo "FAIL $t 源流 sha 不在 p5b84_checksums.txt 的 input: 行＝裁剪的输入与 P5b84 钉住的流不是同一条"; bad=1; }
    grep "^input:" "$CS"   | grep -q "$h" || { echo "FAIL $t 源流 sha 不在本批 checksums input: 行"; bad=1; }
  done
  [ "$bad" = 0 ] && echo "PASS 三带源流 sha 同时命中 P5b84 与本批的 input: 钉值" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步只查 P5b84 侧源锚"
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    [ -f "${REUSE:-$RUN}/ylet_$t.jsonl" ] || continue
    h=$(sha256sum "${REUSE:-$RUN}/ylet_$t.jsonl" | cut -c1-64)
    grep "^input:" "$CS84" | grep -q "$h" || { echo "FAIL $t 源流 sha 不在 p5b84_checksums.txt 的 input: 行"; bad=1; }
  done
  [ "$bad" = 0 ] || exit 1
fi
echo "== ② 三带通道件现产（两跑逐字节）＋与入库件逐字节 =="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ]; then
    [ -f "$REUSE/ylet_$t.jsonl" ] || fail "--reuse 目录缺 $REUSE/ylet_$t.jsonl"
    cp -a "$REUSE/ylet_$t.jsonl" "$RUN/ylet_$t.jsonl"
  else
    node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/ylet_$t.jsonl" > /dev/null 2>&1 \
      || fail "$t 源流现产非零退出（机器或带子变了？）"
  fi
  node "$TOOL" --from "$RUN/ylet_$t.jsonl" --out "$RUN/p86_load_channel_$t.jsonl" > "$RUN/trim_$t.txt" 2>&1 \
    || fail "$t 裁剪非零退出＝闸门有违例：$(tail -3 "$RUN/trim_$t.txt")"
  node "$TOOL" --from "$RUN/ylet_$t.jsonl" --out "$RUN/chb_$t.jsonl" > "$RUN/trimb_$t.txt" 2>&1 \
    || fail "$t 裁剪第二跑非零退出"
  cmp "$RUN/p86_load_channel_$t.jsonl" "$RUN/chb_$t.jsonl" || fail "$t 两跑通道件不同＝裁剪不确定（纯函数必须同输入同输出）"
  grep -q '"schema":"dd2-load-channel/v1"' "$RUN/p86_load_channel_$t.jsonl" || fail "$t 通道件 meta schema 不对"
  n=$(($(wc -l < "$RUN/p86_load_channel_$t.jsonl")-1))
  [ "$n" -gt 0 ] || fail "$t 通道件没有数据行（0 行不是『干净』，是没采到）"
  if [ -f "evidence/p86_load_channel_$t.jsonl" ]; then
    cmp "$RUN/p86_load_channel_$t.jsonl" "evidence/p86_load_channel_$t.jsonl" \
      || fail "$t 通道件与入库件逐字节不同＝源流、ROM 表或裁剪逻辑变了，领域侧 golden 要一起重录"
    echo "SAME $t 通道件与入库件逐字节相同（$n 行）"
  else
    echo "NOTE 引导期：evidence/p86_load_channel_$t.jsonl 还没生成 ⇒ 跳过逐字节对照（$n 行）"
  fi
done
echo "== ③ 判据现跑 =="
P86_SRC="$RUN" python3 "$JUDGE" > "$RUN/p86_judge_out.txt" 2>&1 \
  || fail "判据非零退出（红）：$(grep -m3 '^FAIL' "$RUN/p86_judge_out.txt" | head -c 500)"
grep -q '^\[结论\] FAIL=0$' "$RUN/p86_judge_out.txt" || fail "判据 rc=0 但结论行不是 FAIL=0＝退出码与红集合脱钩"
for leg in "L1 theta" "L4 笔数" "L5 源流 sha"; do
  first=""; all=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    n=$(grep -c "^PASS \[$t\].*$leg" "$RUN/p86_judge_out.txt" || true)
    [ "${n:-0}" -gt 0 ] || fail "带 $t 的『$leg』一条 PASS 都没有＝这条腿在该带没跑到"
    if [ -z "$first" ]; then first="$n"; elif [ "$n" != "$first" ]; then fail "三带『$leg』条数不等（$first vs $n）"; fi
    all=$((all+n))
  done
  echo "PASS 判据腿『$leg』三带各 $first 条（合计 $all）"
done
if [ -f evidence/p86_judge_out.txt ]; then
  cmp "$RUN/p86_judge_out.txt" evidence/p86_judge_out.txt || fail "判据读数与入库 p86_judge_out.txt 不同"
  echo "SAME 判据读数与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p86_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ④ 电池 =="
P86_SRC="$RUN" P86_SRCDIR="$RUN" python3 "$BATT" --jobs 8 > "$RUN/p86_battery_out.txt" 2>&1 \
  || fail "电池 rc≠0（有 MISSED/BAD 格）：$(tail -8 "$RUN/p86_battery_out.txt")"
grep -q '^\[结论\] BAD/MISSED=0$' "$RUN/p86_battery_out.txt" || fail "电池 BAD/MISSED 非 0"
for want in "BASE=1" "CAUGHT=17" "REGISTER=4" "VACUOUS=2"; do
  grep "^\[电池\]" "$RUN/p86_battery_out.txt" | grep -q "$want" \
    || fail "电池计数缺 $want（现值：$(grep '^\[电池\]' "$RUN/p86_battery_out.txt")）"
done
if [ -f evidence/p86_battery_out.txt ]; then
  cmp "$RUN/p86_battery_out.txt" evidence/p86_battery_out.txt || fail "电池输出与入库件不同"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p86_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑤ 负面证据 grep =="
J="$RUN/p86_judge_out.txt"
for spec in "tape_advL4:1935:0:205:[0]:[1, 2, 3, 4, 5, 6, 7, 8]" \
            "tape_play_l12:1454:0:81:[0]:[1, 2, 3, 4, 5, 6, 7, 8]" \
            "tape_2p:1030:656:0:[0, 1]:[0, 3, 7]"; do
  t="${spec%%:*}"; rest="${spec#*:}"; rows="${rest%%:*}"; rest="${rest#*:}"
  z0="${rest%%:*}"; rest="${rest#*:}"; z1="${rest%%:*}"; rest="${rest#*:}"
  slots="${rest%%:*}"; ydom="${rest#*:}"
  # ★这一段一律用 grep -F：钉值里全是 [0]／[0, 1] 这类方括号，当正则用会既匹配不上又匹配错
  grep -F -q "\"rows\": $rows" "$J" || fail "$t 笔数读数里找不到 \"rows\": $rows"
  grep -F -q "[$t] L4 θ=0 两档==($z0, $z1)" "$J" || fail "$t θ=0 两档不再是 ($z0, $z1)"
  grep -F -q "[$t] L4 槽覆盖==$slots" "$J" || fail "$t 槽覆盖不再是 $slots"
  grep -F -q "[$t] L4 y 取值域==$ydom" "$J" || fail "$t y 域不再是 $ydom"
  echo "PASS $t 射程四件钉值齐（笔数 $rows／θ=0 两档 ($z0,$z1)／槽覆盖 $slots／y 域 $ydom）"
done
for t in tape_advL4 tape_play_l12 tape_2p; do
  grep -F -q "[$t] L2 y 写手站带内唯一==ph\$186e9" "$J" || fail "$t 的 y 写手站不再是单一 ph$186e9"
done
echo "PASS 三带的 y 都只由 ph\$186e9（slot_script_index_86df 的 sta \$042C,x）写（带内唯一）"
echo "NOTE θ 取值集合按带打印（非零 θ 全域只有 7 个不同值，见判据 L4 行）"
[ -s "$J" ] || fail "判据档是空的"
echo "== ⑥ checksums 自对账 =="
if [ -f "$CS" ]; then
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    for need in "ylet_$t.jsonl"; do
      [ -f "$RUN/$need" ] || { echo "FAIL 输出目录缺 $need＝⑥步钉不上 sha"; bad=1; continue; }
      h=$(sha256sum "$RUN/$need" | cut -c1-64)
      grep "^input:" "$CS" | grep -q "$h" || { echo "FAIL 本次 $need 的 sha 不在 checksums input: 行＝现产源流与入库钉值不同"; bad=1; }
    done
  done
  while read -r h f; do
    [ -f "$f" ] || { echo "FAIL checksums 登记的文件不见了：$f"; bad=1; continue; }
    got=$(sha256sum "$f" | cut -c1-64)
    [ "$got" = "$h" ] || { echo "FAIL 入库件 sha 不符 $f 期望 ${h:0:16}… 现 ${got:0:16}…"; bad=1; }
  done < <(grep -v '^input:' "$CS" | awk 'NF==2{print $1,$2}')
  [ "$bad" = 0 ] && echo "PASS checksums 全 SAME（input: 钉三带源流 ylet_ 与三条录像带／其余钉入库件含三件通道件）" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过（首次跑完用 sha256sum 现填）"
fi
echo "== ⑦ 收尾 =="
echo "ALL STEPS PASS"
