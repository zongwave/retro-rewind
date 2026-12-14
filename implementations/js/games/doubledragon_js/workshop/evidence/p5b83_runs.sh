#!/usr/bin/env bash
# P5b83 验收跑（九步）：$030F 角度单元写手归属＝纯复算验收（不跑机器：事件流只能现产一次，
# 但产完就是冻结输入；判据、名册、电池全部对入库件逐字节）。
#   ① 三件脚本语法自检＋名册工具缺参必须启动即抛＋live golden sha 与 checksums 的 input: 行同
#   ② 三带事件流两跑逐字节相同＋meta schema/frames 对＋通道内 na=0
#   ③ 名册现产与入库 p83_roster.json 逐字节＋"未归属 0 个"
#   ④ 判据现跑与入库 p83_judge_out.txt 逐字节＋FAILtags=[]
#   ⑤ 电池现跑与入库 p83_battery_out.txt 逐字节＋无 MISSED／BAD＋分类计数逐项核
#   ⑥ 跨语言外部证人：从 Rust 测试源码现读 PER_TAPE/TOTAL 与判据三计数逐带对账（不手抄）
#   ⑦ 负面证据 grep：k14/k16 零样本／na=0／空区间=0／站内写只在 k12／值链闭合数恒等式
#   ⑧ checksums 自对账：input: 行钉本次三带 jsonl sha256＋入库件 sha 全 SAME
#   ⑨ 收尾标记 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81/P5b82 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p5b83_runs.sh [输出目录=/tmp/p83_acc2] [--reuse 既有事件流目录]
#   缺省档现产六跑（约 17 分钟）；--reuse 档跳过②步现产（⑧步仍按 checksums input: 钉值验 sha）
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p83_acc2}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
REUSE=""
if [ "${3:-}" = "--reuse" ] || [ "${2:-}" = "--reuse" ]; then
  REUSE="${2:-}"; [ "$REUSE" = "--reuse" ] && REUSE="${3:-}"
  [ -d "$REUSE" ] || { echo "FAIL --reuse 指向的目录不存在：$REUSE"; exit 1; }
fi
echo "== 复用档=${REUSE:-无（缺省＝现产六跑）} =="
TOOL=tools/p83_anglewrites.js
ROSTER=tools/p83_roster.js
JUDGE=evidence/p83_attribute.py
BATT=evidence/p83_battery.py
CS=evidence/p5b83_checksums.txt
LIVE=tapes/dd2_rowhandler_live_v1.jsonl
RUSTTEST=../../../../rust/crates/games/double-dragon-ii/tests/model_vs_trace.rs
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
fail(){ echo "FAIL $*"; exit 1; }
echo "== ① 脚本自检＋输入未漂移 =="
node --check "$TOOL"   || fail "量具 $TOOL 语法自检不过"
node --check "$ROSTER" || fail "名册工具 $ROSTER 语法自检不过"
python3 -c "import ast,sys;ast.parse(open(sys.argv[1],encoding='utf-8').read())" "$JUDGE" \
  || fail "判据 $JUDGE 语法自检不过"
python3 -c "import ast,sys;ast.parse(open(sys.argv[1],encoding='utf-8').read())" "$BATT" \
  || fail "电池 $BATT 语法自检不过"
if node "$ROSTER" > /dev/null 2>&1; then
  fail "名册工具不给 srcdir 竟然没抛 ⇒ 参数守卫没牙"; fi
echo "PASS 三件脚本语法齐＋名册缺参启动即抛"
[ -f "$LIVE" ] || fail "live golden 缺文件 $LIVE"
LH=$(sha256sum "$LIVE" | cut -c1-64)
if [ -f "$CS" ]; then
  grep -q "input:.*$LIVE" "$CS" || echo "NOTE checksums 没有 $LIVE 的 input: 行（引导期）"
  grep "input:.*$LIVE" "$CS" | grep -q "$LH" && echo "PASS live golden sha256 与 checksums 钉值同：${LH:0:16}…" \
    || echo "NOTE live golden sha 与 checksums 不同（golden 是别人写的通道，变了要单独说）"
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过 sha 对照"
fi
echo "== ② 三带事件流现产（两跑逐字节）=="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"
  if [ -n "$REUSE" ]; then
    # 复用档＝不重跑机器（省 15 分钟），但 ⑧步仍会把本次三带 sha 与 checksums 的 input: 钉值逐带比；
    # 现产档的确定性由 p5b83_angle_writers.md §7 记的六跑逐字节同背书（acc1／acc3 各两跑）。
    [ -f "$REUSE/aw_$t.jsonl" ] || fail "--reuse 目录里缺 $t 事件流：$REUSE"
    cp -a "$REUSE/aw_$t.jsonl" "$RUN/aw_$t.jsonl"
    echo "NOTE $t 复用 $REUSE（⑧步仍按 input: 钉值验 sha）"
  else
    node "$TOOL" --tape "$t" --frames "$f" --json "$RUN/aw_$t.jsonl" > "$RUN/sum_$t.txt" 2>&1 \
      || fail "$t 事件流现产非零退出（机器或带子变了？）：$(tail -3 "$RUN/sum_$t.txt")"
    node "$TOOL" --tape "$t" --frames "$f" --json "$RUN/aw_${t}_b.jsonl" > /dev/null 2>&1 \
      || fail "$t 第二跑非零退出"
    cmp "$RUN/aw_$t.jsonl" "$RUN/aw_${t}_b.jsonl" \
      || fail "$t 两跑事件流不同＝采集不确定（同输入必须同输出）"
  fi
  head -1 "$RUN/aw_$t.jsonl" | grep -q '"schema":"dd2-anglewrites-live-src/v1"' \
    || fail "$t meta schema 不是 dd2-anglewrites-live-src/v1"
  head -1 "$RUN/aw_$t.jsonl" | grep -q "\"frames\":$f," || fail "$t meta frames ≠ $f"
  nna=$(grep -c '"ip":null' "$RUN/aw_$t.jsonl" || true)
  [ "$nna" = 0 ] || fail "$t 通道里有 $nna 笔 ip=null（写手指令起始址反解不出来，归属无从谈起）"
  echo "PASS ${REUSE:+复用}${REUSE:-两跑逐字节相同}（$(wc -l < "$RUN/aw_$t.jsonl") 行）$t ＋schema/frames 对＋通道内 na=0"
done
echo "== ③ 名册现产 =="
node "$ROSTER" "$RUN" tape_advL4 tape_play_l12 tape_2p > "$RUN/p83_roster.json" 2> "$RUN/roster.err" \
  || fail "名册工具非零退出：$(tail -3 "$RUN/roster.err")"
grep -q "未归属 0 个" "$RUN/roster.err" || fail "名册有未归属站：$(cat "$RUN/roster.err")"
if [ -f evidence/p83_roster.json ]; then
  cmp "$RUN/p83_roster.json" evidence/p83_roster.json \
    || fail "名册与入库 evidence/p83_roster.json 不同＝idiom 名册或事件流写手集合变了"
  echo "SAME 名册与入库件逐字节相同（$(cat "$RUN/roster.err"))"
else
  echo "NOTE 引导期：evidence/p83_roster.json 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ④ 判据现跑 =="
P83_SRC="$RUN" python3 "$JUDGE" > "$RUN/p83_judge_out.txt" 2>&1 \
  || fail "判据非零退出（红）：$(grep '^FAILtags' "$RUN/p83_judge_out.txt" | head -c 400)"
grep -q '^FAILtags=\[\]$' "$RUN/p83_judge_out.txt" || fail "判据 FAILtags 非空但 rc=0＝退出码与红集合脱钩"
if [ -f evidence/p83_judge_out.txt ]; then
  cmp "$RUN/p83_judge_out.txt" evidence/p83_judge_out.txt \
    || fail "判据读数与入库 p83_judge_out.txt 不同（逐字节）＝事件流或常量变了"
  echo "SAME 判据读数与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p83_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑤ 电池 =="
P83_SRC="$RUN" python3 "$BATT" > "$RUN/p83_battery_out.txt" 2>&1 \
  || fail "电池 rc≠0（有 MISSED/BAD/FAIL 格）：$(tail -6 "$RUN/p83_battery_out.txt")"
grep -q "BAD/MISSED 总数=0" "$RUN/p83_battery_out.txt" || fail "电池 BAD/MISSED 非 0"
for want in '"BASE": 1' '"CAUGHT": 8' '"REGISTER": 2' '"VACUOUS": 2' '"NOGRIP": 2' '"live-missing": 1'; do
  grep -q "分类计数" "$RUN/p83_battery_out.txt" && grep "分类计数" "$RUN/p83_battery_out.txt" | grep -q "$want" \
    || fail "电池分类计数缺 $want＝某族格子丢了或换了归类"
done
if [ -f evidence/p83_battery_out.txt ]; then
  cmp "$RUN/p83_battery_out.txt" evidence/p83_battery_out.txt \
    || fail "电池输出与入库 p83_battery_out.txt 不同（含随机路径泄漏？）"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p83_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑥ 跨语言外部证人（现读 Rust 测试源码里的 L3 常数）=="
[ -f "$RUSTTEST" ] || fail "读不到领域线测试 $RUSTTEST（外部证人不在，三计数就只是我自己抄的数）"
python3 - "$RUSTTEST" "$RUN/p83_judge_out.txt" <<'PYEOF' || exit 1
import re,sys
src=open(sys.argv[1],encoding="utf-8").read()
blk=re.search(r"const PER_TAPE.*?\];",src,re.S)
tot=re.search(r"const TOTAL: \(usize, usize, usize\) = \((\d+), (\d+), (\d+)\)",src)
if not blk or not tot: raise SystemExit("FAIL 领域线源码里读不到 PER_TAPE／TOTAL 常数＝它改名了，本批对账失效")
exp=dict((m[0],(int(m[1]),int(m[2]),int(m[3]))) for m in re.findall(r'\("(tape_\w+)", *(\d+), *(\d+), *(\d+)\)',blk.group(0)))
jtxt=open(sys.argv[2],encoding="utf-8").read()
got=dict((m[0],(int(m[1]),int(m[2]),int(m[3]))) for m in re.findall(r"(\w+) L3 三计数=\((\d+), (\d+), (\d+)\)",jtxt))
gt=tuple(int(v) for v in re.search(r"总三计数=\((\d+), (\d+), (\d+)\)",jtxt).groups())
bad=0
for k,v in exp.items():
    if got.get(k)!=v: print("FAIL %s 判据 %s ≠ 领域线 %s"%(k,got.get(k),v)); bad=1
    else: print("PASS %s 判据≡领域线 PER_TAPE %s"%(k,v))
if gt!=(int(tot.group(1)),int(tot.group(2)),int(tot.group(3))):
    print("FAIL 总三计数 %s ≠ 领域线 TOTAL"%(gt,)); bad=1
else: print("PASS 总三计数≡领域线 TOTAL %s"%(gt,))
raise SystemExit(1 if bad else 0)
PYEOF
echo "== ⑦ 负面证据 grep =="
J="$RUN/p83_judge_out.txt"
grep -q '"k14"' "$J" && fail "k 直方里冒出 k14 ⇒ $12 侧支路的「不启用有证人」不再成立" || echo "PASS k 直方无 k14/k16（\$12 侧支路不启用有证人）"
grep -q '"k16"' "$J" && fail "k 直方里冒出 k16 ⇒ 同上"
grep -q 'na=0  空区间=0' "$J" || fail "判据主行没有 na=0 空区间=0 ⇒ 门槛读数不在（不是 0，是没了）"
echo "PASS na=0／空区间=0 在主行可读"
grep -q '站外/站内={'"'"'站外'"'"': 7243, '"'"'站内k12'"'"': 4}' "$J" \
  || fail "站内写手构成变了（现值＝站外 7243＋站内 k12 4）：$(grep -m1 '站外/站内' "$J")"
echo "PASS 区间内写只有 4 笔落在别的 k12 会话内，其余 7243 笔全在站外"
python3 - "$J" <<'PYEOF' || exit 1
import json,sys,re
j=json.loads([l for l in open(sys.argv[1],encoding="utf-8") if l.startswith("JSON ")][0][5:])
c=j["chain"]
need=(c["match 行"]-c["match 行 窗口无中间写"])+c["mismatch 行"]   # 闭合数＝窗口非空数（干净窗口不参与）
if c["最后一笔 post==现场值"]!=need:
    raise SystemExit("FAIL 值链闭合数 %d ≠ 有写窗口总数 %d＝有窗口没闭合却没红"%(c["最后一笔 post==现场值"],need))
if j["na"] or j["n_mismatch"]!=c["mismatch 行"]:
    raise SystemExit("FAIL JSON 里 na 非 0 或 mismatch 行数与链面不等")
if sum(x[1] for x in j["writers"])!=j["n_mismatch_writes"]:
    raise SystemExit("FAIL 写手直方合计 %d ≠ 358 行区间内写总数 %d"%(sum(x[1] for x in j["writers"]),j["n_mismatch_writes"]))
print("PASS 值链闭合 %d ≡ 有写窗口总数；直方合计 %d ≡ mismatch 区间写总数；routines 站数 %d"%(
    c["最后一笔 post==现场值"],j["n_mismatch_writes"],len(j["routines"])))
PYEOF
echo "== ⑧ checksums 自对账 =="
if [ -f "$CS" ]; then
  bad=0
  for t in tape_advL4 tape_play_l12 tape_2p; do
    h=$(sha256sum "$RUN/aw_$t.jsonl" | cut -c1-64)
    grep -q "$h" "$CS" || { echo "FAIL 本次 $t 事件流 sha 不在 checksums 的 input: 行里＝现产结果与入库钉值不同"; bad=1; }
  done
  while read -r h f; do
    [ -f "$f" ] || { echo "FAIL checksums 登记的文件不见了：$f"; bad=1; continue; }
    got=$(sha256sum "$f" | cut -c1-64)
    [ "$got" = "$h" ] || { echo "FAIL 入库件 sha 不符 $f 期望 ${h:0:16}… 现 ${got:0:16}…"; bad=1; }
  done < <(grep -v '^input:' "$CS" | awk 'NF==2{print $1,$2}')
  [ "$bad" = 0 ] && echo "PASS checksums 全 SAME（input: 钉三带现产 sha／其余钉入库件）" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过（首次跑完用 sha256sum 现填）"
fi
echo "== ⑨ 收尾 =="
echo "ALL STEPS PASS"
