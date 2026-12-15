#!/usr/bin/env bash
# P5b106 验收跑（六步）：$C1 双身份宽窗名册三带交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／p101／p104 件一字未动，sabotage 零改动零 stage。
#   ① 两件自检＋语法＋钉已填＋p101/p104 入库件可读
#   ② 三带流 A/B 两跑逐字节；A 流产件⇄入库件逐字节
#   ③ python 独立复算（自带表＋旧窗对账⇄p104/p101＋值线重放＋家族/见证/答案钉）
#   ④ 变异电池（钉 格=11 BASE=1 CAUGHT=10 VACUOUS=0 BAD=0）＋stdout 落入库档
#   ⑤ 台账现算⇄入库台账逐字节
#   ⑥ checksums 自对账
# 用法: bash evidence/p106_runs.sh [输出目录=/tmp/p106_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p106_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p106_acc
mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
ST=tools/p106_c1_wide_stream.js
TL=tools/p106_c1_identity.js
REC=evidence/p106_recount.py
BATT=evidence/p106_battery.py
GEN=evidence/p106_ledger_gen.py
CS=evidence/p106_checksums.txt
LED=evidence/p5b106_c1_identity_ledger.md
BO="$RUN/p106_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
declare -A FR=( [tape_fuzz_long]=2600 [tape_advL4]=4200 [tape_play1]=6000 )
BANDS="tape_fuzz_long tape_advL4 tape_play1"
echo "== ① 自检＋语法＋钉 =="
node "$ST" --selfcheck | grep -q '^PASS' || fail "① 流件自检不过"
node "$TL" --selfcheck | grep -q '^PASS' || fail "① 名册件自检不过"
for f in "$ST" "$TL" "$GEN" evidence/p106_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
  esac
done
for f in "$REC" "$BATT" "$GEN"; do python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法不过"; done
for tb in $BANDS; do
  grep -q "\"$tb\":{\"extR\"" "$TL" || fail "① 答案钉缺 $tb"
  [ -s "evidence/p104_bf_read_channel_$tb.jsonl" ] || fail "① p104 名册读不到：$tb"
  [ -s "evidence/p101_bf_channel_$tb.jsonl" ] || fail "① p101 写件读不到：$tb"
done
echo "PASS ① 两自检过＋六件语法过＋钉 3 带齐＋入库件 6 件在"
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
  node "$TL" --from "$RUN/A.$tb.jsonl" --out "$RUN/id.$tb.jsonl" >"$RUN/logid_$tb.txt" 2>&1 \
    || { tail -2 "$RUN/logid_$tb.txt"; fail "②d $tb 件产不出"; }
  cmpf "$RUN/id.$tb.jsonl" "evidence/p106_c1_identity_$tb.jsonl" "②d $tb 件⇄入库件"
done
echo "== ③ 独立复算 =="
python3 "$REC" --dir="$RUN" || fail "③ 独立复算不过（详见上行）"
if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  python3 "$BATT" --dir="${RUN}_batt" --stream "$RUN/A.tape_play1.jsonl" 2>&1 | tee "$BO" || fail "④ 电池不过"
  echo "== ④d 电池 stdout⇄入库档 =="
  cmpf "$BO" "evidence/p106_battery_out.txt" "④ 电池 stdout"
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
echo "PASS P5b106 六步全过"
