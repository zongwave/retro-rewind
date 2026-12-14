#!/usr/bin/env bash
# P5b84 验收跑（九步）：装载腿 `$042C,x` 取证＝现产事件流＋纯复算判据＋变异电池＋跨工具独立证人。
#   ① 四件脚本语法自检＋名册工具缺 --in 必须启动即抛＋三条录像带 sha 与 checksums 的 input: 行同
#   ② 三带装载腿事件流现产两跑逐字节相同＋meta schema/frames 对＋通道内 ip=null 为 0＋未登记站写为 0
#   ③ 跨工具证人档现产（P5b83 的 p83_anglewrites 三带，两跑逐字节相同）
#   ④ 名册现产与入库 p84_roster.json 逐字节＋"未归属 0"
#   ⑤ 判据现跑与入库 p84_judge_out.txt 逐字节＋FAIL=0＋三带跨工具恒等行齐
#   ⑥ 电池现跑与入库 p84_battery_out.txt 逐字节＋BAD/MISSED=0＋分类计数逐项核
#   ⑦ 负面证据 grep（[B] 只在带 1、无门站 y=0 只在带 3、θ 槽集合、名册未归属 0）
#   ⑧ checksums 自对账：input: 行钉本次三带 jsonl sha256＋入库件 sha 全 SAME
#   ⑨ 收尾标记 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81/82/83 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p5b84_runs.sh [输出目录=/tmp/p84_acc1] [--reuse 既有事件流目录]
#   缺省档现产（三带×两跑＋p83 三带×两跑，约 12 分钟）；--reuse 档跳过②③现产（⑧步仍按 input: 钉值验 sha）
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p84_acc1}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
REUSE=""
if [ "${3:-}" = "--reuse" ] || [ "${2:-}" = "--reuse" ]; then
  REUSE="${2:-}"; [ "$REUSE" = "--reuse" ] && REUSE="${3:-}"
  [ -d "$REUSE" ] || { echo "FAIL --reuse 指向的目录不存在：$REUSE"; exit 1; }
fi
echo "== 复用档=${REUSE:-无（缺省＝现产）} =="
TOOL=tools/p84_ylet_writes.js
ROSTER=tools/p84_roster.js
JUDGE=evidence/p84_attribute.py
BATT=evidence/p84_battery.py
XTOOL=tools/p83_anglewrites.js
CS=evidence/p5b84_checksums.txt
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
fail(){ echo "FAIL $*"; exit 1; }
echo "== ① 脚本自检＋输入未漂移 =="
node --check "$TOOL"   || fail "量具 $TOOL 语法自检不过"
node --check "$ROSTER" || fail "名册工具 $ROSTER 语法自检不过"
node --check "$XTOOL"  || fail "跨工具量具 $XTOOL 语法自检不过"
for py in "$JUDGE" "$BATT"; do
  python3 -c "import ast,sys;ast.parse(open(sys.argv[1],encoding='utf-8').read())" "$py" \
    || fail "$py 语法自检不过"; done
if node "$ROSTER" --out /dev/null > /dev/null 2>&1; then
  fail "名册工具不给 --in 竟然没抛 ⇒ 参数守卫没牙"; fi
echo "PASS 四件脚本语法齐＋名册缺 --in 启动即抛"
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"
done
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
echo "== ② 三带装载腿事件流现产（两跑逐字节）=="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ]; then
    [ -f "$REUSE/ylet_$t.jsonl" ] || fail "--reuse 目录里缺 $t 事件流：$REUSE"
    cp -a "$REUSE/ylet_$t.jsonl" "$RUN/ylet_$t.jsonl"
    [ -f "$REUSE/sum_$t.txt" ] || fail "--reuse 目录里缺 $t 的汇总档 $REUSE/sum_$t.txt（⑦步要读它的 [B] 帧边界读数；旧口径找 $t.log 是错的，现产档名是 sum_*.txt）"
    cp -a "$REUSE/sum_$t.txt" "$RUN/sum_$t.txt"
    echo "NOTE $t 复用 $REUSE（⑧步仍按 input: 钉值验 sha）"
  else
    node "$TOOL" --tape "$t" --frames "$f" --json "$RUN/ylet_$t.jsonl" > "$RUN/sum_$t.txt" 2>&1 \
      || fail "$t 事件流现产非零退出（机器或带子变了？）：$(tail -3 "$RUN/sum_$t.txt")"
    node "$TOOL" --tape "$t" --frames "$f" --json "$RUN/ylet_${t}_b.jsonl" > /dev/null 2>&1 \
      || fail "$t 第二跑非零退出"
    cmp "$RUN/ylet_$t.jsonl" "$RUN/ylet_${t}_b.jsonl" \
      || fail "$t 两跑事件流不同＝采集不确定（同输入必须同输出）"
  fi
  head -1 "$RUN/ylet_$t.jsonl" | grep -q '"schema":"dd2-ylet-writes/v3"' \
    || fail "$t meta schema 不是 dd2-ylet-writes/v3"
  head -1 "$RUN/ylet_$t.jsonl" | grep -q "\"frames\":$f," || fail "$t meta frames ≠ $f"
  nna=$(grep -c '"ip":null' "$RUN/ylet_$t.jsonl" || true)
  [ "$nna" = 0 ] || fail "$t 通道里有 $nna 笔 ip=null（写手指令起始址反解不出来，归属无从谈起）"
  nunk=$(head -1 "$RUN/ylet_$t.jsonl" | python3 -c "import json,sys;print(json.loads(sys.stdin.read())['counts']['unknown'])")
  [ "$nunk" = 0 ] || fail "$t 有 $nunk 笔未登记写手站写 ⇒ 名册覆盖不全，L1 的『名册未覆盖=0』不成立"
  echo "PASS ${REUSE:+复用}${REUSE:-两跑逐字节相同}（$(wc -l < "$RUN/ylet_$t.jsonl") 行）$t ＋schema/frames 对＋na=0＋未登记站写=0"
done
echo "== ③ 跨工具证人档现产（P5b83 采集器，独立一套挂点）=="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ] && [ -f "$REUSE/aw_$t.jsonl" ]; then
    cp -a "$REUSE/aw_$t.jsonl" "$RUN/aw_$t.jsonl"
    echo "NOTE $t 跨工具档复用 $REUSE"
  else
    node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/aw_$t.jsonl" > /dev/null 2>&1 \
      || fail "$t 跨工具档现产非零退出：$t"
    if [ -z "$REUSE" ]; then
      node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/aw_${t}_b.jsonl" > /dev/null 2>&1 \
        || fail "$t 跨工具档第二跑非零退出"
      cmp "$RUN/aw_$t.jsonl" "$RUN/aw_${t}_b.jsonl" || fail "$t 跨工具档两跑不同＝两套挂点里也有一条不确定腿"
    fi
  fi
done
echo "PASS 跨工具档三带齐（⑤步判据 X 腿逐带比 ph\$181bd 笔数 ≡ 本批 [D] 笔数）"
echo "== ④ 名册现产 =="
node "$ROSTER" --in "$RUN/ylet_tape_advL4.jsonl" "$RUN/ylet_tape_play_l12.jsonl" "$RUN/ylet_tape_2p.jsonl" \
  > "$RUN/roster.stdout" 2> "$RUN/roster.err" || fail "名册工具非零退出：$(tail -3 "$RUN/roster.stdout" "$RUN/roster.err")"
node "$ROSTER" --in "$RUN/ylet_tape_advL4.jsonl" "$RUN/ylet_tape_play_l12.jsonl" "$RUN/ylet_tape_2p.jsonl" \
  --out "$RUN/roster.json" > /dev/null 2>&1 || fail "名册写出失败"
grep -q "未归属 0" "$RUN/roster.stdout" || fail "名册有未归属站：$(cat "$RUN/roster.stdout")"
if [ -f evidence/p84_roster.json ]; then
  cmp "$RUN/roster.json" evidence/p84_roster.json \
    || fail "名册与入库 evidence/p84_roster.json 不同＝idiom 名册或事件流写手集合变了"
  echo "SAME 名册与入库件逐字节相同（$(cat "$RUN/roster.stdout"))"
else
  echo "NOTE 引导期：evidence/p84_roster.json 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑤ 判据现跑 =="
P84_SRC="$RUN" P84_ROSTER="$RUN/roster.json" P84_P83SRC="$RUN" python3 "$JUDGE" > "$RUN/p84_judge_out.txt" 2>&1 \
  || fail "判据非零退出（红）：$(grep -m3 '^FAIL' "$RUN/p84_judge_out.txt" | head -c 400)"
grep -q '^\[结论\] FAIL=0$' "$RUN/p84_judge_out.txt" || fail "判据 rc=0 但结论行不是 FAIL=0＝退出码与红集合脱钩"
nx=$(grep -c '^PASS \[.*\] X 跨工具证人' "$RUN/p84_judge_out.txt" || true)
[ "$nx" = 3 ] || fail "PASS 级跨工具恒等行只有 $nx 条（应为 3）＝X 腿有一条带没跑到，跨工具证人不是三带齐"
for t in tape_advL4 tape_play_l12 tape_2p; do
  grep -q "^PASS \[$t\] X 跨工具证人" "$RUN/p84_judge_out.txt" \
    || fail "带 $t 没有 PASS 级跨工具恒等行＝该带的 ph$181bd≡[D] 没有被断言过（只数条数挡不住同一带重复计三条）"
done
if [ -f evidence/p84_judge_out.txt ]; then
  cmp "$RUN/p84_judge_out.txt" evidence/p84_judge_out.txt \
    || fail "判据读数与入库 p84_judge_out.txt 不同（逐字节）＝事件流、名册或常量变了"
  echo "SAME 判据读数与入库件逐字节相同（跨工具恒等行 $nx/3）"
else
  echo "NOTE 引导期：evidence/p84_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑥ 电池 =="
P84_SRC="$RUN" P84_ROSTER="$RUN/roster.json" P84_P83SRC="$RUN" python3 "$BATT" --jobs 8 > "$RUN/p84_battery_out.txt" 2>&1 \
  || fail "电池 rc≠0（有 MISSED/BAD/FAIL 格）：$(tail -8 "$RUN/p84_battery_out.txt")"
grep -q "BAD/MISSED 总数=0" "$RUN/p84_battery_out.txt" || fail "电池 BAD/MISSED 非 0"
for want in '"BASE": 1' '"CAUGHT": 19' '"REGISTER": 8' '"VACUOUS": 4' '"NOGRIP": 2' '"THROW": 3'; do
  grep "分类计数" "$RUN/p84_battery_out.txt" | grep -q "$want" \
    || fail "电池分类计数缺 $want＝某族格子丢了或换了归类（现值：$(grep 分类计数 "$RUN/p84_battery_out.txt")）"
done
if [ -f evidence/p84_battery_out.txt ]; then
  cmp "$RUN/p84_battery_out.txt" evidence/p84_battery_out.txt \
    || fail "电池输出与入库 p84_battery_out.txt 不同（含随机路径泄漏？）"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p84_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑦ 负面证据 grep =="
J="$RUN/p84_judge_out.txt"
b1=$(grep -m1 "^\[B\]" "$RUN/sum_tape_advL4.txt"  | grep -o '[0-9]*' | head -1)
b2=$(grep -m1 "^\[B\]" "$RUN/sum_tape_play_l12.txt" | grep -o '[0-9]*' | head -1)
b3=$(grep -m1 "^\[B\]" "$RUN/sum_tape_2p.txt" | grep -o '[0-9]*' | head -1)
[ "$b1" = 2 ] && [ "$b2" = 0 ] && [ "$b3" = 0 ] \
  || fail "帧边界切段证人分布不再是 带1=2／带2=0／带3=0（现值 $b1/$b2/$b3）＝跨帧配对现象变了，§8 的带内边界要重写"
echo "PASS [B] 只在带 1 出现 2 条（带 2／带 3 为 0）＝『跨帧配对』是带内偶发，不是普遍现象"
grep -q "无门站 ph\$18283 的 y==0 直写 {} 笔" "$J" || fail "带 1／带 2 的无门站 y==0 读数不再是空集"
grep -q "无门站 ph\$18283 的 y==0 直写 {'ph\$18283': 656} 笔" "$J" \
  || fail "带 3 的无门站 y==0 笔数不是 656（现值：$(grep -m1 '无门站' "$J")）"
echo "PASS 门只管两站：带 1／带 2 无门站零笔 y==0，带 3 有 656 笔（y==0 只经第三站 ph\$18283 进来）"
python3 - "$RUN" <<'PYEOF' || exit 1
import json,os,sys,collections
run=sys.argv[1]; want={"tape_advL4":{0},"tape_play_l12":{0},"tape_2p":{0,1}}
for band,exp in want.items():
    sl=set()
    for l in open(os.path.join(run,"ylet_%s.jsonl"%band),encoding="utf-8"):
        if l.startswith('{"t":"meta"'): continue
        e=json.loads(l)
        if e.get("t")=="R": sl.add(e["slot"])
    if not sl<=exp:
        raise SystemExit("FAIL %s 装载腿读到的槽集合 %s 越出 §8 记的 %s＝带内覆盖面变了，结论与文档要一起改写"
                         %(band,sorted(sl),sorted(exp)))
    print("PASS %s θ 装载腿只覆盖槽 %s（在 §8 记的 %s 之内）"%(band,sorted(sl),sorted(exp)))
PYEOF
[ -s "$J" ] || fail "判据档是空的"
echo "== ⑧ checksums 自对账 =="
if [ -f "$CS" ]; then
  bad=0
  for t in tape_advL4 tape_play_l12 tape_2p; do
    h=$(sha256sum "$RUN/ylet_$t.jsonl" | cut -c1-64)
    grep -q "$h" "$CS" || { echo "FAIL 本次 $t 事件流 sha 不在 checksums 的 input: 行里＝现产结果与入库钉值不同"; bad=1; }
  done
  while read -r h f; do
    [ -f "$f" ] || { echo "FAIL checksums 登记的文件不见了：$f"; bad=1; continue; }
    got=$(sha256sum "$f" | cut -c1-64)
    [ "$got" = "$h" ] || { echo "FAIL 入库件 sha 不符 $f 期望 ${h:0:16}… 现 ${got:0:16}…"; bad=1; }
  done < <(grep -v '^input:' "$CS" | awk 'NF==2{print $1,$2}')
  [ "$bad" = 0 ] && echo "PASS checksums 全 SAME（input: 钉三带现产 sha＋录像带 sha／其余钉入库件）" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过（首次跑完用 sha256sum 现填）"
fi
echo "== ⑨ 收尾 =="
echo "ALL STEPS PASS"
