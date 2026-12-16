#!/usr/bin/env bash
# P5b108 验收跑（六步）：$BF..$C5 装载站第 0 层上游（JSR 站点+2 偏移勘正；三带分类/目标四类/跳板互校）。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／p105／p107 件一字未动，sabotage 零改动零 stage。
#   ① 两件自检＋语法＋钉已填（通道 G7 三带／复算三带）＋p105／p107 入库件可读
#   ② 三带流 A/B 两跑逐字节；A 流→名册件⇄入库件逐字节
#   ③ python 独立复算（自带 SPEC/LEN＋段表包含算法＋第 0 层解码 r1p-2＋答案钉）
#   ④ 变异电池（14 格突变＋3 格正对照；BASE=1 CAUGHT=17 VACUOUS=0 BAD=0）＋stdout 落入库档
#   ⑤ 台账现算⇄入库台账逐字节
#   ⑥ checksums 自对账
# 用法: bash evidence/p108_runs.sh [输出目录=/tmp/p108_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p108_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p108_acc
mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
ST=tools/p108_cmp_upstream_stream.js
TL=tools/p108_cmpup_channel.js
REC=evidence/p108_recount.py
BATT=evidence/p108_battery.py
GEN=evidence/p108_ledger_gen.py
CS=evidence/p108_checksums.txt
LED=evidence/p5b108_cmp_upstream_ledger.md
BO="$RUN/p108_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
declare -A FR=( [tape_fuzz_long]=2600 [tape_advL4]=4200 [tape_play1]=6000 )
BANDS="tape_fuzz_long tape_advL4 tape_play1"
echo "== ① 自检＋语法＋钉 =="
node "$ST" --selfcheck | grep -q '^PASS' || fail "① 流件自检不过"
node "$TL" --selfcheck | grep -q '^PASS' || fail "① 名册件自检不过"
for f in "$ST" "$TL" evidence/p108_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
  esac
done
for f in "$REC" "$BATT" "$GEN"; do python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法不过"; done
for tb in $BANDS; do
  grep -q "\"$tb\":'" "$TL" || fail "① 通道答案钉缺 $tb"
  grep -Eq "\"$tb\": *\{" "$REC" || fail "① 复算答案钉缺 $tb"
  [ -s "evidence/p105_bf_downstream_$tb.jsonl" ] || fail "① p105 入库件读不到：$tb"
  [ -s "evidence/p107_cmpbr_channel_$tb.jsonl" ] || fail "① p107 入库件读不到：$tb"
  [ -s "evidence/p108_cmpup_channel_$tb.jsonl" ] || fail "① p108 入库件读不到：$tb"
done
echo "PASS ① 两自检过＋六件语法过＋钉 3 带齐（两把）＋入库件 9 件在"
if [ -z "$NO_PASS" ]; then
  echo "== ② 三带流 A/B 两跑＋件复现 =="
  for tb in $BANDS; do for P in A B; do
    node "$ST" --tape "$tb" --frames "${FR[$tb]}" --out "$RUN/${P}.${tb}.jsonl" >"$RUN/log_${P}_${tb}.txt" 2>&1 \
      || { tail -2 "$RUN/log_${P}_${tb}.txt"; fail "② $P 档 $tb 流跑不过"; }
  done; done
  for tb in $BANDS; do cmpf "$RUN/A.$tb.jsonl" "$RUN/B.$tb.jsonl" "② $tb 流 A/B 逐字节"; done
else
  echo "== ② 跳过两跑（--nopass）=="
  for tb in $BANDS; do [ -s "$RUN/A.$tb.jsonl" ] || fail "--nopass 但缺 $RUN/A.$tb.jsonl"; done
fi
echo "== ②d 名册件复现⇄入库件逐字节 =="
for tb in $BANDS; do
  node "$TL" --from "$RUN/A.$tb.jsonl" --out "$RUN/chan.$tb.jsonl" >"$RUN/logchan_$tb.txt" 2>&1 \
    || { tail -2 "$RUN/logchan_$tb.txt"; fail "②d $tb 件产不出"; }
  cmpf "$RUN/chan.$tb.jsonl" "evidence/p108_cmpup_channel_$tb.jsonl" "②d $tb 件⇄入库件"
done
echo "== ③ 独立复算 =="
python3 "$REC" --dir="$RUN" || fail "③ 独立复算不过（详见上行）"
if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  python3 "$BATT" --dir="${RUN}_batt" --stream "$RUN/A.tape_play1.jsonl" 2>&1 | tee "$BO" || fail "④ 电池不过"
  echo "== ④d 电池 stdout⇄入库档 =="
  cmpf "$BO" "evidence/p108_battery_out.txt" "④ 电池 stdout"
else
  echo "== ④ 跳过电池（--nobatt）=="
fi
echo "== ⑤ 台账现算⇄入库台账 =="
python3 "$GEN" --out - > "$RUN/ledger.md" || fail "⑤ 台账生成器不过"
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
echo "PASS P5b108 六步全过"
