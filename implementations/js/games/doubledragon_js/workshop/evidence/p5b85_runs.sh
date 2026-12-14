#!/usr/bin/env bash
# P5b85 验收跑（九步）：状态字节 `$E2,x`（$00E2..$00E8）写手账＝现产事件流＋纯复算判据＋变异电池＋跨工具独立证人。
#   ① 三件脚本语法自检＋采集器缺磁带名必须启动即抛＋三条录像带 sha 与 checksums 的 input: 行同
#   ② 三带写手事件流现产两跑逐字节相同（流＋名册各一份）＋meta schema/frames 对＋unknown/unres/predBad 三闸=0
#   ③ 跨工具证人档现产（P5b84 的 p84_ylet_writes 三带，另一套挂点，两跑逐字节相同）
#   ④ 三带名册现产两跑逐字节＋与入库 evidence/p85_roster_<band>.json 逐字节
#   ⑤ 判据现跑与入库 p85_judge_out.txt 逐字节＋FAIL=0＋三带各齐 [L]/[R]/X 三条恒等行
#   ⑥ 电池现跑与入库 p85_battery_out.txt 逐字节＋BAD/MISSED=0＋六族计数逐项钉
#   ⑦ 负面证据 grep（读站执行集合逐带钉死／own 只覆盖 $E2,$E3／无写手可读=0／别名腿只有 ph$1f679）
#   ⑧ checksums 自对账：input: 钉本次三带 x_ 流＋三带 ylet_ 跨工具流＋录像带 sha；其余钉入库件（含三带名册）
#   ⑨ 收尾标记 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81..84 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p5b85_runs.sh [输出目录=/tmp/p85_acc1] [--reuse 既有事件流目录]
#   缺省档现产（三带×两跑＋p84 三带×两跑，约 20 分钟）；--reuse 档跳过②③现产（⑧步仍按 input: 钉值验 sha）
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p85_acc1}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
REUSE=""
if [ "${3:-}" = "--reuse" ] || [ "${2:-}" = "--reuse" ]; then
  REUSE="${2:-}"; [ "$REUSE" = "--reuse" ] && REUSE="${3:-}"
  [ -d "$REUSE" ] || { echo "FAIL --reuse 指向的目录不存在：$REUSE"; exit 1; }
fi
echo "== 复用档=${REUSE:-无（缺省＝现产）} =="
TOOL=tools/p85_e2_writes.js
JUDGE=evidence/p85_attribute.py
BATT=evidence/p85_battery.py
XTOOL=tools/p84_ylet_writes.js
CS=evidence/p5b85_checksums.txt
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
SCHEMA="dd2-e2-writes/v2"
fail(){ echo "FAIL $*"; exit 1; }
echo "== ① 脚本自检＋输入未漂移 =="
node --check "$TOOL"   || fail "量具 $TOOL 语法自检不过"
node --check "$XTOOL"  || fail "跨工具量具 $XTOOL 语法自检不过"
for py in "$JUDGE" "$BATT"; do
  python3 -c 'import ast,sys;ast.parse(sys.stdin.read())' < "$py" \
    || fail "$py 语法自检不过"; done
node "$TOOL" --tape no_such_tape_xyz --frames 10 --json /dev/null > /dev/null 2>&1 \
  && fail "采集器磁带文件不存在竟然没抛 ⇒ 输入守卫没牙"
echo "PASS 三件脚本语法齐＋采集器缺带子启动即抛"
for spec in "${BANDS[@]}"; do t="${spec%%:*}"
  [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"; done
if [ -f "$CS" ]; then
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    h=$(sha256sum "tapes/$t.json" | cut -c1-64)
    grep "^input:" "$CS" | grep -q "$h" || { echo "FAIL 录像带 tapes/$t.json 的 sha 不在 checksums input: 行＝带子被改过，本批所有读数需重录"; bad=1; }
  done
  [ "$bad" = 0 ] && echo "PASS 三条录像带 sha 与 checksums input: 钉值同" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过 sha 对照"
fi
echo "== ② 三带写手事件流现产（两跑逐字节）=="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ]; then
    for need in "x_$t.jsonl" "roster_$t.json" "sum_$t.txt"; do
      [ -f "$REUSE/$need" ] || fail "--reuse 目录里缺 $REUSE/$need（⑤⑦⑧步都要读它）"
      cp -a "$REUSE/$need" "$RUN/$need"
    done
    echo "NOTE $t 复用 $REUSE（⑧步仍按 input: 钉值验 sha）"
  else
    node "$TOOL" --tape "$t" --frames "$f" --roster "$RUN/roster_$t.json" --json "$RUN/x_$t.jsonl" > "$RUN/sum_$t.txt" 2>&1 \
      || fail "$t 事件流现产非零退出（机器或带子变了？）：$(tail -3 "$RUN/sum_$t.txt")"
    node "$TOOL" --tape "$t" --frames "$f" --roster "$RUN/rosterb_$t.json" --json "$RUN/xb_$t.jsonl" > "$RUN/sumb_$t.txt" 2>&1 \
      || fail "$t 第二跑非零退出"
    cmp "$RUN/x_$t.jsonl" "$RUN/xb_$t.jsonl" || fail "$t 两跑事件流不同＝采集不确定（同输入必须同输出）"
    cmp "$RUN/roster_$t.json" "$RUN/rosterb_$t.json" || fail "$t 两跑名册不同＝名册里混进了不确定量"
  fi
  head -1 "$RUN/x_$t.jsonl" | grep -q "\"schema\":\"$SCHEMA\"" || fail "$t meta schema 不是 $SCHEMA"
  head -1 "$RUN/x_$t.jsonl" | grep -q "\"frames\":$f," || fail "$t meta frames ≠ $f"
  read unk unres pbad capstale nofresh <<<"$(head -1 "$RUN/sum_$t.txt" | python3 -c 'import json,sys;d=json.loads(sys.stdin.read());print(d["unknownN"],d["unres"],d["predBad"],d["capStale"],d["noFreshPath"])')"
  [ "$unk" = 0 ]    || fail "$t 有 $unk 笔写落在名册外＝值来源无从谈起（unknownN）"
  [ "$unres" = 0 ]  || fail "$t 有 $unres 笔写反解不出指令起始址（unres）"
  [ "$pbad" = 0 ]   || fail "$t 值来源模型 $pbad 笔预测不符（predBad）"
  [ "$capstale" = 0 ] || fail "$t 消抖装填有 $capstale 笔陈旧捕获（capStale）＝两跳链不新鲜"
  [ "$nofresh" = 0 ]  || fail "$t 共享尾有 $nofresh 笔尾前没有新装填（noFreshPath）"
  echo "PASS ${REUSE:+复用}${REUSE:-两跑逐字节相同}（$(wc -l < "$RUN/x_$t.jsonl") 行）$t ＋schema/frames 对＋unknown/unres/predBad/capStale/noFreshPath 五闸=0"
done
echo "== ③ 跨工具证人档现产（P5b84 采集器，另一套挂点）=="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ] && [ -f "$REUSE/ylet_$t.jsonl" ]; then
    cp -a "$REUSE/ylet_$t.jsonl" "$RUN/ylet_$t.jsonl"; echo "NOTE $t 跨工具档复用 $REUSE"
  else
    node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/ylet_$t.jsonl" > /dev/null 2>&1 \
      || fail "$t 跨工具档现产非零退出：$t"
    if [ -z "$REUSE" ]; then
      node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/ylet_${t}_b.jsonl" > /dev/null 2>&1 \
        || fail "$t 跨工具档第二跑非零退出"
      cmp "$RUN/ylet_$t.jsonl" "$RUN/ylet_${t}_b.jsonl" || fail "$t 跨工具档两跑不同＝两套挂点里也有一条不确定腿"
    fi
  fi
done
echo "PASS 跨工具档三带齐（⑤步判据 X 腿逐带比 p84 的 e2 ≡ 本批重放现值）"
echo "== ④ 名册与入库件逐字节 =="
for spec in "${BANDS[@]}"; do t="${spec%%:*}"
  if [ -f "evidence/p85_roster_$t.json" ]; then
    cmp "$RUN/roster_$t.json" "evidence/p85_roster_$t.json" \
      || fail "$t 名册与入库 evidence/p85_roster_$t.json 不同＝写手集合、值源模型或尾入边推导变了"
    echo "SAME $t 名册与入库件逐字节相同"
  else
    echo "NOTE 引导期：evidence/p85_roster_$t.json 还没生成 ⇒ 跳过逐字节对照"
  fi
done
echo "== ⑤ 判据现跑 =="
P85_SRC="$RUN" P85_P84SRC="$RUN" python3 "$JUDGE" > "$RUN/p85_judge_out.txt" 2>&1 \
  || fail "判据非零退出（红）：$(grep -m3 '^FAIL' "$RUN/p85_judge_out.txt" | head -c 500)"
grep -q '^\[结论\] FAIL=0$' "$RUN/p85_judge_out.txt" || fail "判据 rc=0 但结论行不是 FAIL=0＝退出码与红集合脱钩"
for leg in "恒等 \[L\]" "恒等 \[R\]" "X 跨工具证人"; do
  first=""; all=0
  for t in tape_advL4 tape_play_l12 tape_2p; do
    n=$(grep -c "^PASS \[$t\].*$leg" "$RUN/p85_judge_out.txt" || true)
    [ "${n:-0}" -gt 0 ] || fail "带 $t 的『$leg』一条 PASS 都没有＝这条恒等腿在该带没跑到"
    if [ -z "$first" ]; then first="$n"
    elif [ "$n" != "$first" ]; then
      fail "三带『$leg』条数不等（$first vs $n）＝有一条带少跑了腿；X 腿有多条子命题，只数总数挡不住"
    fi
    all=$((all+n))
  done
  echo "PASS 恒等腿『$leg』三带各 $first 条（合计 $all）"
done
if [ -f evidence/p85_judge_out.txt ]; then
  cmp "$RUN/p85_judge_out.txt" evidence/p85_judge_out.txt \
    || fail "判据读数与入库 p85_judge_out.txt 不同（逐字节）＝事件流、名册或常量变了"
  echo "SAME 判据读数与入库件逐字节相同（[L]/[R]/X 三条恒等腿三带齐）"
else
  echo "NOTE 引导期：evidence/p85_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑥ 电池 =="
P85_SRC="$RUN" P85_P84SRC="$RUN" python3 "$BATT" --jobs 8 > "$RUN/p85_battery_out.txt" 2>&1 \
  || fail "电池 rc≠0（有 MISSED/BAD 格）：$(tail -8 "$RUN/p85_battery_out.txt")"
grep -q '^\[结论\] BAD/MISSED=0$' "$RUN/p85_battery_out.txt" || fail "电池 BAD/MISSED 非 0"
for want in "BASE=1" "CAUGHT=16" "REGISTER=5" "VACUOUS=2"; do
  grep "^\[电池\]" "$RUN/p85_battery_out.txt" | grep -q "$want" \
    || fail "电池计数缺 $want＝某族格子丢了或换了归类（现值：$(grep '^\[电池\]' "$RUN/p85_battery_out.txt")）"
done
if [ -f evidence/p85_battery_out.txt ]; then
  cmp "$RUN/p85_battery_out.txt" evidence/p85_battery_out.txt \
    || fail "电池输出与入库 p85_battery_out.txt 不同（含随机临时目录路径泄漏？）"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p85_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑦ 负面证据 grep =="
J="$RUN/p85_judge_out.txt"
python3 - "$RUN" <<'PYEOF' || exit 1
import json,os,sys
run=sys.argv[1]
# 读站执行集合逐带钉死：没执行的站＝本带没有那种状态，属负面证据，写进证据文 §6
want={"tape_advL4":{"ph$1fd96","ph$186e1","ph$182cb","ph$1823c","ph$18216","ph$182e9"},
      "tape_play_l12":{"ph$1fd96","ph$186e1","ph$182cb","ph$18216","ph$1823c"},
      "tape_2p":{"ph$1fd96","ph$186e1"}}
for band,exp in want.items():
    got=set()
    for l in open(os.path.join(run,"x_%s.jsonl"%band),encoding="utf-8"):
        if l.startswith('{"t":"meta"'): continue
        e=json.loads(l)
        if e.get("t")=="R": got.add(e["site"])
    if got!=exp:
        raise SystemExit("FAIL %s 读站执行集合变成 %s（§6 钉的是 %s）＝带内出现的状态组合变了，"
                         "『哪些门在本带执行』这条负面证据要一起改写"%(band,sorted(got),sorted(exp)))
    print("PASS %s 读站执行集合=%s（13 站里 %d 站执行，其余 %d 站在本带一次没跑）"
          %(band,sorted(got),len(got),13-len(got)))
PYEOF
for t in tape_advL4 tape_play_l12 tape_2p; do
  grep -q "\[$t\] L4 无写手可读 0 笔" "$J" \
    || fail "带 $t 的『无写手可读』不再是 0（现值：$(grep -m1 "$t.*无写手可读" "$J")）"
done
echo "PASS 三带都没有『自开机没写过就被读』的格子＝窗口内每个字节都认得写手"
for t in tape_advL4 tape_play_l12 tape_2p; do
  grep -q "^PASS \[$t\] L3 own 笔 slot∈{0,1}" "$J" || fail "带 $t 缺 own 槽位断言行"
done
echo "PASS 三带 own 写都只落 \$E2/\$E3 两格（\`sty \$e2,X\` 的 X 只取 1/0 ⇒ 本带只覆盖两格）"
grep -q "L3 别名腿站＋笔数==名册（流 {'ph\$1f679': 2}" "$J" \
  || fail "别名腿不再是『只有 ph\$1f679 sta \$00dc,X 两笔』（现值：$(grep -m1 '别名腿站' "$J")）"
echo "PASS 别名写只有 zp_dc_clear 的 sta \$00dc,X（X>=6 越进窗口），消抖别名腿 ph\$1fde8 三带都没落进窗口"
[ -s "$J" ] || fail "判据档是空的"
echo "== ⑧ checksums 自对账 =="
if [ -f "$CS" ]; then
  bad=0
  # ★名册已入库（④步逐字节对 evidence/p85_roster_*.json）⇒ input: 只钉「现产但不入库」的两类流：
  #   本批 x_*.jsonl 与跨工具档 ylet_*.jsonl；录像带 sha 在①步钉。
  for t in tape_advL4 tape_play_l12 tape_2p; do
    for need in "x_$t.jsonl" "ylet_$t.jsonl"; do
      [ -f "$RUN/$need" ] || { echo "FAIL 输出目录缺 $need＝⑧步钉不上 sha（ylet 缺＝③步没跑到）"; bad=1; continue; }
      h=$(sha256sum "$RUN/$need" | cut -c1-64)
      grep "^input:" "$CS" | grep -q "$h" || { echo "FAIL 本次 $need 的 sha 不在 checksums input: 行里＝现产结果与入库钉值不同"; bad=1; }
    done
  done
  while read -r h f; do
    [ -f "$f" ] || { echo "FAIL checksums 登记的文件不见了：$f"; bad=1; continue; }
    got=$(sha256sum "$f" | cut -c1-64)
    [ "$got" = "$h" ] || { echo "FAIL 入库件 sha 不符 $f 期望 ${h:0:16}… 现 ${got:0:16}…"; bad=1; }
  done < <(grep -v '^input:' "$CS" | awk 'NF==2{print $1,$2}')
  [ "$bad" = 0 ] && echo "PASS checksums 全 SAME（input: 钉三带 x_ 流＋三带 ylet_ 跨工具流＋录像带 sha／其余钉入库件含名册）" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过（首次跑完用 sha256sum 现填）"
fi
echo "== ⑨ 收尾 =="
echo "ALL STEPS PASS"
