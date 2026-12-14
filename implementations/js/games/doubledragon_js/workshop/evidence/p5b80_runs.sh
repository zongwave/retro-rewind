#!/usr/bin/env bash
# P5b80 验收跑（纯静态，不跑机器；四步）：
#   ① 量具自检：node --check ＋ BASE 两跑逐字节相同（stdout＋pin）＋pin 与入库钉档逐字节
#   ② BASE 判据：FAILtags=[] 且 OBS=[]（样本 0 的判据一条都不许靠"没走到"躲过去）
#   ③ 变异电池：分类打印＋与入库 p5b80_battery_out.txt 逐字节＋无 MISSED/UNKNOWN
#   ④ 登记对账：p5b80_checksums.txt 普通行逐文件 sha 相同（含 P5b79 侧被同步的
#      tools/hitgate_carry.js 与 p5b79_hitgate_carry.md 两件，防勘正半途而废）
# 用法: bash evidence/p5b80_runs.sh [输出目录=/tmp/p80_runs]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p80_runs}"; mkdir -p "$RUN"
T=tools/jsrb14b_static.js
echo "== ① 量具自检 =="
node --check "$T" || exit 1
for r in a b; do
  node "$T" > "$RUN/base_$r.txt" 2>&1 || { echo "FAIL BASE $r 非零退出"; tail -5 "$RUN/base_$r.txt"; exit 1; }
  node "$T" --dump-pin "$RUN/pin_$r.json" > /dev/null 2>&1 || exit 1
done
cmp "$RUN/base_a.txt" "$RUN/base_b.txt" && echo "SAME BASE stdout 两跑逐字节" || exit 1
cmp "$RUN/pin_a.json" "$RUN/pin_b.json" && echo "SAME BASE pin 两跑逐字节" || exit 1
cmp "$RUN/pin_a.json" evidence/p5b80_pin.json && echo "SAME 钉档与入库件逐字节" || exit 1
echo "== ② BASE 判据 =="
grep -q '^FAILtags= \[\]$' "$RUN/base_a.txt" && echo "PASS FAILtags=[]" || { grep '^FAIL ' "$RUN/base_a.txt"; exit 1; }
grep -q '^OBS= \[\]$' "$RUN/base_a.txt" && echo "PASS OBS=[]" || { grep '^OBS=' "$RUN/base_a.txt"; exit 1; }
echo "== ③ 变异电池 =="
B="$RUN/battery_out.txt"; : > "$B"
TOTAL(){ python3 -c "import collections,sys;print('TOTAL',dict(collections.Counter(l.split()[2] for l in open(sys.argv[1]) if l.startswith('CASE '))))" "$B"; }
case_caught(){ local name="$1" sw="$2" want="$3"
  node "$T" $sw > "$RUN/mv_$name.txt" 2>&1
  local rc=$?
  if [ $rc -eq 0 ]; then echo "CASE $name MISSED 变异后仍全绿 ⇒ 判据没牙" >> "$B"; return; fi
  if grep -q "^FAIL $want" "$RUN/mv_$name.txt"; then echo "CASE $name CAUGHT 红了 $want" >> "$B"
  else echo "CASE $name UNKNOWN 红了别的：$(grep -c '^FAIL ' "$RUN/mv_$name.txt") 条" >> "$B"; fi; }
case_throw(){ local name="$1" sw="$2" pat="$3"
  if node "$T" $sw > "$RUN/mv_$name.txt" 2>&1; then echo "CASE $name MISSED 竟然没抛" >> "$B"
  elif grep -q "$pat" "$RUN/mv_$name.txt"; then echo "CASE $name THROW 启动即抛（守卫有牙）" >> "$B"
  else echo "CASE $name BAD 抛了但不是守卫：$(tail -1 "$RUN/mv_$name.txt")" >> "$B"; fi; }
case_green(){ local name="$1" sw="$2" note="$3"
  node "$T" $sw > "$RUN/mv_$name.txt" 2>&1
  if [ $? -eq 0 ] && grep -q '^FAILtags= \[\]$' "$RUN/mv_$name.txt"; then
    echo "CASE $name REGISTER $note" >> "$B"
  else echo "CASE $name UNKNOWN 摘判据后没有全绿（其余判据也在抓）" >> "$B"; fi; }
# CAUGHT：让旧口径分支混进调用点名册（P5b79 缺陷复发）⇒ C3 两套推导必红
case_caught oldbranch "--mv-oldbranch" "C3"
# THROW：钉档塞全数字键 ⇒ 形状守卫必须拦
case_throw pinnumkey "--mv-pinnumkey" "钉档键是全数字"
# VACUOUS（设计阶段即预见，登记不伪装成 CAUGHT）：全文比对退化成 16 字节后仍只剩 1 份
# ⇒ 这本身是「P5b79 的错误不是比对长度」（C8）的行为证人
node "$T" --mv-partial16 > "$RUN/mv_partial16.txt" 2>&1
if [ $? -eq 0 ] && grep -q '^FAILtags= \[\]$' "$RUN/mv_partial16.txt"; then
  echo "CASE partial16 VACUOUS 16 字节口径同样只剩 1 份＝构造性空变异（它证明根因不是比对长度）" >> "$B"
else echo "CASE partial16 UNKNOWN" >> "$B"; fi
# REGISTER：逐条摘判据，验证每条判据都是其命题的唯一证人（摘完仍全绿＝该命题没有第二证人）
case_green drop_c3 "--drop-c3" "摘 C3 后全绿⇒两套推导互证只此一处（C1/C2 只钉字节型腿）"
case_green drop_c4 "--drop-c4" "摘 C4 后全绿⇒相对分支不指向本体只此一处证人"
case_green drop_c5 "--drop-c5" "摘 C5 后全绿⇒臆造 5 条的性状（beq/bne＋宿主＋目标＋0B）只此一处证人"
case_green drop_c6 "--drop-c6" "摘 C6 后全绿⇒五址逐址相同只此一处证人"
case_green drop_c8 "--drop-c8" "摘 C8 后全绿⇒「16 字节口径也只剩 1 份」只此一处证人"
case_green drop_c9 "--drop-c9" "摘 C9 后全绿⇒截断恒等（0/1960）只此一处证人"
cat "$B"; TOTAL
[ -f evidence/p5b80_battery_out.txt ] && { cmp "$B" evidence/p5b80_battery_out.txt && echo "SAME 电池与入库读数档"; }
grep -qE 'MISSED|UNKNOWN|BAD' "$B" && { echo "违例：电池里有 MISSED/UNKNOWN/BAD"; exit 1; }
echo "== ④ 登记对账 =="
python3 - <<'PYEOF' || exit 1
import hashlib,io,os,sys
def sha(f): return hashlib.sha256(io.open(f,'rb').read()).hexdigest()
bad=[];n=0
for ln in io.open("evidence/p5b80_checksums.txt",encoding="utf-8"):
    ln=ln.strip()
    if not ln or ln.startswith("#"): continue
    h,f=ln.split(); n+=1
    if not os.path.exists(f): bad.append("缺 "+f)
    elif sha(f)!=h: bad.append("漂移 "+f)
print("  登记 %d 件全部 sha SAME"%n if not bad else "  违例 "+" ".join(bad)); sys.exit(1 if bad else 0)
PYEOF
echo "ALL STEPS PASS"
