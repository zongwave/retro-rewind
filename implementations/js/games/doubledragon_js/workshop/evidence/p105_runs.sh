#!/usr/bin/env bash
# P5b105 验收跑（六步）：$BF..$C5 data 站下游名册三带交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／p104 件一字未动，sabotage 零改动零 stage。
#   ① 工具自检＋五件语法＋钉已填＋三带名册可读
#   ② 三条带 A/B 两跑逐字节；A 档⇄入库件逐字节
#   ③ python 独立复算（自带表＋与 SPEC 对账＋自带走查器＋多重集⇄p104＋跨带＋答案钉）
#   ④ 变异电池（钉 格=10 BASE=1 CAUGHT=9 VACUOUS=0 BAD=0）＋stdout 落入库档
#   ⑤ 台账现算⇄入库台账逐字节
#   ⑥ checksums 自对账
# 用法: bash evidence/p105_runs.sh [输出目录=/tmp/p105_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p105_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p105_acc
mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TL=tools/p105_bf_downstream.js
REC=evidence/p105_recount.py
BATT=evidence/p105_battery.py
GEN=evidence/p105_ledger_gen.py
CS=evidence/p105_checksums.txt
LED=evidence/p5b105_bf_downstream_ledger.md
BO="$RUN/p105_battery_out.txt"
BANDS="tape_fuzz_long tape_advL4 tape_play1"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
art(){ printf 'p105_bfdown_%s.jsonl' "$2"; }        # <档> <带>
ev(){  printf 'evidence/p105_bf_downstream_%s.jsonl' "$1"; }
echo "== ① 自检＋语法＋钉 =="
node "$TL" --selfcheck | grep -q '^PASS' || fail "① 工具自检不过"
for f in "$TL" "$GEN" evidence/p105_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
  esac
done
python3 -c 'import ast;ast.parse(open("'"$REC"'",encoding="utf-8").read())' || fail "$REC 语法不过"
python3 -c 'import ast;ast.parse(open("'"$BATT"'",encoding="utf-8").read())' || fail "$BATT 语法不过"
for tb in $BANDS; do
  grep -q "\"$tb\":{\"clsN\"" "$TL" || fail "① 答案钉缺 $tb"
  [ -s "evidence/p104_bf_read_channel_$tb.jsonl" ] || fail "① p104 名册读不到：$tb"
done
echo "PASS ① 自检 PASS＋六件语法过＋钉 3 带齐＋名册 3 件在"
if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑 =="
  for tb in $BANDS; do for P in A B; do
    node "$TL" --from "evidence/p104_bf_read_channel_$tb.jsonl" --out "$RUN/$(art "$P" "$tb")" >"$RUN/log_${P}_$tb.txt" 2>&1 \
      || { tail -2 "$RUN/log_${P}_$tb.txt"; fail "② $P 档 $tb 跑不过"; }
  done; done
  for tb in $BANDS; do cmpf "$RUN/$(art A "$tb")" "$RUN/$(art B "$tb")" "② $tb A/B 逐字节"; done
else
  echo "== ② 跳过两跑（--nopass）=="
  for tb in $BANDS; do [ -s "$RUN/$(art A "$tb")" ] || fail "--nopass 但缺 $RUN/$(art A "$tb")"; done
fi
echo "== ②d A 档⇄入库件逐字节 =="
for tb in $BANDS; do cmpf "$RUN/$(art A "$tb")" "$(ev "$tb")" "②d $tb 件⇄入库件"; done
echo "== ③ 独立复算 =="
python3 "$REC" --dir="$RUN" || fail "③ 独立复算不过（详见上行）"
if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  python3 "$BATT" --dir="${RUN}_batt" 2>&1 | tee "$BO" || fail "④ 电池不过"
  echo "== ④d 电池 stdout⇄入库档 =="
  cmpf "$BO" "evidence/p105_battery_out.txt" "④ 电池 stdout"
else
  echo "== ④ 跳过电池（--nobatt）=="
fi
echo "== ⑤ 台账现算⇄入库台账 =="
python3 "$GEN" > "$RUN/ledger.md" || fail "⑤ 台账生成器不过"
cmpf "$RUN/ledger.md" "$LED" "⑤ 台账⇄入库台账"
echo "== ⑥ checksums 自对账 =="
python3 - "$CS" <<'PY'
import hashlib, os, sys
cs=sys.argv[1]; ws=os.path.abspath(os.path.join(os.path.dirname(cs),".."))
n=0
for line in open(cs,encoding="utf-8"):
    line=line.rstrip("\n")
    if not line or line.startswith("#"): continue
    h,p=line.split("  ",1); f=os.path.join(ws,p)
    if not os.path.exists(f): print("FAIL ⑥ 清单里的路径读不到："+p); sys.exit(1)
    if hashlib.sha256(open(f,"rb").read()).hexdigest()!=h: print("FAIL ⑥ sha 不符："+p); sys.exit(1)
    n+=1
print("PASS ⑥ checksums 自对账 %d 条全中"%n)
PY
[ $? -eq 0 ] || fail "⑥ checksums 对账不过"
echo "PASS P5b105 六步全过"
