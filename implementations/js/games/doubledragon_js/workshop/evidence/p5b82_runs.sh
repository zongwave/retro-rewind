#!/usr/bin/env bash
# P5b82 验收跑（九步；本批要重跑机器：配对扫描环的动态读数只能现产，且必须与 P5b79 入库值同口径）：
#   ① 静态腿：dis_span 现算两段反汇编＋与入库 p5b82_disasm.txt 逐字节＋12 个关键站 grep
#      ＋名册挪一字节必须启动即抛（链1 字节自检有牙）＋rom_image --restore 现产 dd2_dump.nes（证人③／电池④附件）
#   ② 四带各两跑逐字节相同（jsonl＋json＋pin）＋FAILtags=[]＋OBS=[]＋窗口＝published 族
#   ③ 证人（独立通道）四带一遍＋与入库 p82_witness_out.txt 逐字节相同＋FAILtags=[]
#   ④ 变异电池四通道齐跑＋与入库 p82_battery_out.txt 逐字节相同＋TOTAL 含「未漂移」＋无 MISSED／BAD
#   ⑤ 钉档对照：逐带 kern ≡ P5b79 入库 532/604/1304/2527；单带 combos ⊆ 并集；四带并集 ≡ 0,2|0,3|1,2|1,3
#   ⑥ 负面证据 grep：j>=4 抵达 0（四带）／bit6 置位 0 对（四带）／D40 单走向（四带）
#      ／带 0 无 g1_*（i=1 外圈不进内圈）而带 1 有（正反对照，缺任何一边都算失败）
#   ⑦ 工具／证人／电池 sha 与本批登记相同（未登记时记 NOTE 跳过＝引导期）
#   ⑧ 钉档自对账：input: 行钉本次四带 jsonl 的 sha256＋本批入库件 sha 全 SAME
#   ⑨ 收尾标记 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b40 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p5b82_runs.sh [输出目录=/tmp/p82_out]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p82_out}"; mkdir -p "$RUN"
T=tools/p82_pairscan.js
WIT=evidence/p82_witness.py
BATT=evidence/p82_battery.py
CS=evidence/p5b82_checksums.txt
KEXP=(532 604 1304 2527)                     # P5b79 入库：抵达 jsr $b14b 次数（四带）
UEXP="0,2|0,3|1,2|1,3"                       # P5b79 §8 入库：四带并集（单带只判子集）
echo "== ① 静态腿（反汇编现算，不跑机器）=="
node --check "$T" || { echo "FAIL 量具语法自检不过"; exit 1; }
node tools/dis_span.js 0x0ad00-0x0ad20 0x0ad20-0x0ad93 > "$RUN/p5b82_disasm.txt" 2>&1 \
  || { echo "FAIL dis_span 非零退出（ROM 或解码器变了？）"; tail -3 "$RUN/p5b82_disasm.txt"; exit 1; }
if [ -f evidence/p5b82_disasm.txt ]; then
  cmp "$RUN/p5b82_disasm.txt" evidence/p5b82_disasm.txt \
    && echo "SAME 反汇编与入库件逐字节相同（现算，不是手抄）" \
    || { echo "FAIL 反汇编与入库 p5b82_disasm.txt 不同＝ROM／解码器／区间三处之一变了"; exit 1; }
else
  echo "NOTE 引导期：evidence/p5b82_disasm.txt 还没生成 ⇒ 本步跳过逐字节对照"
fi
miss=0
for pat in 'lda $ad93,Y' 'cmp $ad93,X' 'jsr $b14b' 'bit $0034' 'bvs ph$ad48' 'cmp #$1' \
           'beq ph$ad82' 'bpl ph$ad8a' 'inc $1a' 'inc $19' 'bcc ph$ad3d' 'bcc ph$ad24'; do
  grep -qF -- "$pat" "$RUN/p5b82_disasm.txt" || { echo "FAIL 反汇编里找不到关键站：$pat"; miss=1; }
done
[ "$miss" = 0 ] && echo "PASS 反汇编含两条读表指令／jsr \$b14b／bit \$0034＋bvs／cmp #\$1／bpl \$ad8a／inc \$1a／inc \$19 等 12 站" || exit 1
if node "$T" --band 0 --frames 20 --mv-badlist > "$RUN/badlist.txt" 2>&1; then
  echo "FAIL --mv-badlist 竟然没抛 ⇒ 名册逐字节自检没牙"; exit 1; fi
grep -q "字节自检失败" "$RUN/badlist.txt" && echo "PASS 名册挪一字节＝启动即抛（链1 字节自检有牙）" || exit 1
node tools/rom_image.js --restore "$RUN/dd2_dump.nes" > "$RUN/rom_restore.txt" 2>&1 \
  || { echo "FAIL rom_image --restore 非零退出＝证人 W0 与电池的 ROM 附件产不出来"; tail -3 "$RUN/rom_restore.txt"; exit 1; }
[ -s "$RUN/dd2_dump.nes" ] && echo "PASS ROM dump 现产（证人 W0 读表与电池共用这一份，sha 见 rom_restore.txt md5 行）" \
  || { echo "FAIL ROM dump 为空文件"; exit 1; }
echo "== ② 基线四带各两跑（确定性）=="
bandrun(){ local b="$1" r="$2"
  node "$T" --band "$b" --json "$RUN/b${b}_$r.json" --jsonl "$RUN/b${b}_$r.jsonl" \
    --dump-pin "$RUN/pin_b${b}_$r.json" > "$RUN/b${b}_$r.txt" 2> "$RUN/b${b}_$r.err"
  echo "band$b$r rc=$?" >> "$RUN/rc_$r.txt"; }
for r in a b; do : > "$RUN/rc_$r.txt"; for b in 0 1 2 3; do bandrun "$b" "$r" & done; wait
  for b in 0 1 2 3; do grep -q "^band${b}$r rc=0$" "$RUN/rc_$r.txt" \
      || { echo "FAIL 基线带$b$r 非零退出"; tail -5 "$RUN/b${b}_$r.err"; exit 1; }
    for f in jsonl json; do [ -s "$RUN/b${b}_$r.$f" ] || { echo "FAIL 缺产物 b${b}_$r.$f"; exit 1; }; done; done; done
for b in 0 1 2 3; do
  for f in jsonl json; do cmp "$RUN/b${b}_a.$f" "$RUN/b${b}_b.$f" && echo "SAME 基线带$b $f 两跑逐字节" || exit 1
    cp "$RUN/b${b}_a.$f" "$RUN/b${b}.$f"; done
  cmp "$RUN/pin_b${b}_a.json" "$RUN/pin_b${b}_b.json" && echo "SAME 基线带$b pin 两跑逐字节" || exit 1
  cp "$RUN/pin_b${b}_a.json" "$RUN/pin_b${b}.json"
  grep -q '^FAILtags= \[\]$' "$RUN/b${b}_a.txt" && grep -q '^OBS= \[\]$' "$RUN/b${b}_a.txt" \
    && echo "PASS 基线带$b FAILtags=[] 且 OBS=[]" || { echo "FAIL 基线带$b 有红或有 OBS"; exit 1; }
  grep -qE '"window":[[:space:]]*"published' "$RUN/pin_b${b}.json" \
    && echo "PASS 基线带$b 窗口＝published 族（全带 from=0 记 published，from>0 记 published-from；C10 跨批对拍只在该族开庭）" \
    || { echo "FAIL 基线带$b 窗口不是 published 族（wide＝首验窗，C10 两条根本没开庭）"; exit 1; }
done
echo "== ③ 独立证人（不吃工具模型）=="
python3 -u "$WIT" "$RUN" > "$RUN/p82_witness_out.txt" 2>&1 || { echo "FAIL 证人非零退出"; tail -8 "$RUN/p82_witness_out.txt"; exit 1; }
grep -q '^FAILtags= \[\]$' "$RUN/p82_witness_out.txt" \
  && echo "PASS 证人 FAILtags=[]" || { echo "FAIL 证人有红"; grep '^FAILtags' "$RUN/p82_witness_out.txt"; exit 1; }
grep -q 'W0 类别表独立定位：PRG 偏移 0xad93 ⇒ T=\[0, 1, 2, 2, 3, 3, 3, 3\]' "$RUN/p82_witness_out.txt" \
  && echo "PASS 证人从 ROM 字节独立定位到类别表 T＝0 1 2 2 3 3 3 3（四带同一份）" \
  || { echo "FAIL 证人没能独立定位类别表"; exit 1; }
if [ -f evidence/p82_witness_out.txt ]; then
  cmp "$RUN/p82_witness_out.txt" evidence/p82_witness_out.txt \
    && echo "SAME 证人读数与入库档逐字节相同" || { echo "FAIL 证人读数变了（工具或证人改过没重归档）"; exit 1; }
else
  echo "NOTE 引导期：evidence/p82_witness_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ④ 变异电池 =="
python3 -u "$BATT" --src "$RUN" > "$RUN/p82_battery_out.txt" 2>&1 \
  || { echo "FAIL 电池非零退出（有 MISSED／BAD 或 SRC 漂移）"; tail -12 "$RUN/p82_battery_out.txt"; exit 1; }
grep '^TOTAL' "$RUN/p82_battery_out.txt" | grep -q "未漂移" \
  && echo "PASS 电池收口：SRC 原件未漂移" || { echo "FAIL 电池 TOTAL 行没有「未漂移」"; grep '^TOTAL' "$RUN/p82_battery_out.txt"; exit 1; }
if grep -E "MISSED|BAD" "$RUN/p82_battery_out.txt" >/dev/null; then
  echo "FAIL 电池里出现 MISSED／BAD 分类"; grep -E "MISSED|BAD" "$RUN/p82_battery_out.txt"; exit 1; fi
echo "PASS 电池分类无 MISSED／BAD"
if [ -f evidence/p82_battery_out.txt ]; then
  cmp "$RUN/p82_battery_out.txt" evidence/p82_battery_out.txt \
    && echo "SAME 电池读数与入库档逐字节相同" || { echo "FAIL 电池读数变了（判据或证人改过没重归档）"; exit 1; }
else
  echo "NOTE 引导期：evidence/p82_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑤ 钉档对照（与 P5b79 入库读数）=="
python3 - "$RUN" "${KEXP[0]}" "${KEXP[1]}" "${KEXP[2]}" "${KEXP[3]}" "$UEXP" <<'PYEOF' || exit 1
import json,os,sys
RUN=sys.argv[1]; KEXP=[int(x) for x in sys.argv[2:6]]; UEXP=set(sys.argv[6].split("|"))
bad=[];uni=set()
for b in range(4):
    p=os.path.join(RUN,"pin_b%d.json"%b)
    if not os.path.exists(p): bad.append("缺钉档 "+p); continue
    d=json.load(open(p,encoding="utf-8"))
    k=d["counts"]["kern"]; s=set((d["kernCallCombos"] or "").split("|"))-{""}
    uni|=s
    if k!=KEXP[b]: bad.append("带%d kern=%d ≠ P5b79 入库 %d"%(b,k,KEXP[b]))
    if not s<=UEXP: bad.append("带%d combos %s ⊄ 并集"%(b,"|".join(sorted(s)) or "（空）"))
    if d["glo"]["diff"]!=0: bad.append("带%d 入口快照≠jsr 时刻 %d 笔"%(b,d["glo"]["diff"]))
    if d["kernDiverge"]!=0: bad.append("带%d 对头≠入口时刻 %d 笔"%(b,d["kernDiverge"]))
    if d["j4"]["kern"]!=0: bad.append("带%d j>=4 竟然抵达内核 %d 对"%(b,d["j4"]["kern"]))
    print("  带%d kern=%d（入库 %d）combos=%s j>=4 %d 对抵达 %d"%(b,k,KEXP[b],
          "|".join(sorted(s)) or "（空）",d["j4"]["pairs"],d["j4"]["kern"]))
if uni!=UEXP: bad.append("四带并集 %s ≠ P5b79 §8 并集 %s"%("|".join(sorted(uni)),UEXP))
print(("  SAME 四带 kern 逐项命中 P5b79 入库值，单带 combos ⊆ 并集，四带并集 ≡ 并集"
       if not bad else "  违例 "+"；".join(bad)))
sys.exit(1 if bad else 0)
PYEOF
[ "$?" = 0 ] || exit 1
echo "== ⑥ 负面证据 grep =="
for b in 0 1 2 3; do
  grep -qF '抵达 $b14b 0 对' "$RUN/b${b}_a.txt" && echo "PASS 带$b j>=4 槽对抵达内核 0" \
    || { echo "FAIL 带$b 没能印出「j>=4 抵达 0」这条负面证人"; exit 1; }
  grep -qF 'bit6 置位 0 对' "$RUN/b${b}_a.txt" && echo "PASS 带$b D40 现场 \$0034 bit6 置位 0 对" \
    || { echo "FAIL 带$b 缺 bit6 直方行"; exit 1; }
  grep -qF '分支 D40 单走向' "$RUN/b${b}_a.txt" && echo "PASS 带$b D40 单走向已如实登记（本带无对照）" \
    || { echo "FAIL 带$b 没登记 D40 单走向"; exit 1; }
done
if grep -q '"g1_' "$RUN/b0_a.txt"; then echo "FAIL 带 0 竟然出现 g1_*＝i=1 外圈进了内圈，与已登记的负面证据矛盾"; exit 1; fi
echo "PASS 带 0 的 22 格直方里没有 g1_*（i=1 外圈从不进内圈）"
grep -q '"g1_' "$RUN/b1_a.txt" && echo "PASS 带 1 的直方里有 g1_*（正反对照：i=1 在带 1 确实进内圈）" \
  || { echo "FAIL 带 1 没有 g1_*＝正反对照的另一边丢了，P5b79 的 1,x 对头来源无从解释"; exit 1; }
echo "== ⑦ 工具／证人／电池 sha 对账 =="
if [ -f "$CS" ]; then
  badsha=0
  for f in "$T" "$WIT" "$BATT"; do
    want=$(grep -m1 " $f\$" "$CS" | cut -d" " -f1); got=$(sha256sum "$f" | cut -d" " -f1)
    if [ -n "$want" ] && [ "$want" = "$got" ]; then echo "SAME $f"; else echo "DIFF $f got=$got want=${want:-（未登记）}"; badsha=1; fi
  done
  [ "$badsha" = 0 ] || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过 sha 对账（冻结后的全量第二遍严格核对）"
fi
echo "== ⑧ 钉档自对账 =="
python3 - "$RUN" <<'PYEOF' || exit 1
import hashlib,os,sys
RUN=sys.argv[1]
def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
bad=[];nn=0;nn2=0
for ln in open("evidence/p5b82_checksums.txt",encoding="utf-8"):
    ln=ln.rstrip("\n")
    if not ln or ln.startswith("#"): continue
    parts=ln.split()
    if parts[0]=="input:":
        h=parts[1]; bn=os.path.basename(parts[2]); loc=os.path.join(RUN,bn); nn+=1
        if not os.path.exists(loc): bad.append("缺产物 "+loc)
        elif sha(loc)!=h: bad.append("漂移 "+bn)
    else:
        h,f=parts; nn2+=1
        if not os.path.exists(f): bad.append("缺入库件 "+f)
        elif sha(f)!=h: bad.append("入库件漂移 "+f)
print("  input 钉档 %d 件对本次产物全 SAME；本批入库件 %d 件 sha 全 SAME"%(nn,nn2) if not bad
      else "  违例 "+" ".join(bad))
if nn<4: print("  ★input: 行不足 4 条＝四带 jsonl 没有全部钉住"); sys.exit(1)
sys.exit(1 if bad or nn<4 else 0)
PYEOF
[ "$?" = 0 ] || exit 1
echo "ALL STEPS PASS"
