#!/usr/bin/env bash
# P5b110 验收跑（五步）：非调用现场站 ph$121e5／ph$1e923 第 0 层闭合（chimera 错位窗勘正；真栈逐字节图案⇄ROM 现算；谱系归 bank7 main_frame_loop_ed88）。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约一字未动，sabotage 零改动零 stage。
#   ① 两工具语法＋复算钉已填＋p108／p109 入库件可读
#   ② 三带流 A/B 两跑逐字节；A 流→通道件⇄入库件逐字节
#   ③ python 独立复算（ROM 现场推导层图案＋chimera 正对照⇄p108＋全 10 计数 Σ+tail＝gateTot＋答案钉）
#   ④ 变异电池（12 格突变＋2 格卸闸归因；BASE=1 CAUGHT=12 REGISTER=2 VACUOUS=0 BAD=0）＋stdout 落入库档
#   ⑤ checksums 自对账
# 用法: bash evidence/p109_runs.sh [输出目录=/tmp/p109_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p109_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p109_acc
mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
ST=tools/p109_noncall_stream.js
TL=tools/p109_noncall_channel.js
REC=evidence/p109_recount.py
BATT=evidence/p109_battery.py
CS=evidence/p109_checksums.txt
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
declare -A FR=( [tape_fuzz_long]=2600 [tape_advL4]=4200 [tape_play1]=6000 )
BANDS="tape_fuzz_long tape_advL4 tape_play1"
echo "== ① 语法＋钉＋入库件 =="
for f in "$ST" "$TL"; do node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过"; done
bash -n evidence/p109_runs.sh || fail "runs.sh 语法自检不过"
for f in "$REC" "$BATT"; do python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法不过"; done
for tb in $BANDS; do
  grep -Eq "\"$tb\": *\{" "$REC" || fail "① 复算答案钉缺 $tb"
  [ -s "evidence/p108_cmpup_channel_$tb.jsonl" ] || fail "① p108 入库件读不到：$tb"
  [ -s "evidence/p109_noncall_channel_$tb.jsonl" ] || fail "① p109 入库件读不到：$tb"
done
echo "PASS ① 两工具语法过＋两 py 语法过＋钉 3 带齐＋入库件 6 件在"
if [ -z "$NO_PASS" ]; then
  echo "== ② 三带流 A/B 两跑＋通道件复现 =="
  for tb in $BANDS; do for P in A B; do
    node "$ST" --tape "$tb" --frames "${FR[$tb]}" --out "$RUN/${P}.${tb}.jsonl" >"$RUN/log_${P}_${tb}.txt" 2>&1 \
      || { tail -2 "$RUN/log_${P}_${tb}.txt"; fail "② $P 档 $tb 流跑不过"; }
  done; done
  for tb in $BANDS; do cmpf "$RUN/A.$tb.jsonl" "$RUN/B.$tb.jsonl" "② $tb 流 A/B 逐字节"; done
else
  echo "== ② 跳过两跑（--nopass）=="
  for tb in $BANDS; do [ -s "$RUN/A.$tb.jsonl" ] || fail "--nopass 但缺 $RUN/A.$tb.jsonl"; done
fi
echo "== ②d 通道件复现⇄入库件逐字节 =="
for tb in $BANDS; do
  node "$TL" --from "$RUN/A.$tb.jsonl" --tape "$tb" --out "$RUN/chan.$tb.jsonl" >"$RUN/logchan_$tb.txt" 2>&1 \
    || { tail -2 "$RUN/logchan_$tb.txt"; fail "②d $tb 通道件产不出"; }
  cmpf "$RUN/chan.$tb.jsonl" "evidence/p109_noncall_channel_$tb.jsonl" "②d $tb 通道件⇄入库件"
done
echo "== ③ 独立复算 =="
python3 "$REC" --dir="$RUN" || fail "③ 独立复算不过（详见上行）"
if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  mkdir -p "${RUN}_batt" && cp "$RUN/A.tape_play1.jsonl" "${RUN}_batt/A.tape_play1.jsonl" || fail "④ 电池备流失败"
  python3 "$BATT" --dir="${RUN}_batt" 2>&1 | tee "$RUN/p109_battery_out.txt" || fail "④ 电池不过"
  echo "== ④d 电池 stdout⇄入库档 =="
  cmpf "$RUN/p109_battery_out.txt" "evidence/p109_battery_out.txt" "④ 电池 stdout"
else
  echo "== ④ 跳过电池（--nobatt）=="
fi
echo "== ⑤ checksums 自对账 =="
python3 - "$CS" <<'PY'
import hashlib, os, sys
cs=sys.argv[1]; ws=os.path.abspath(os.path.join(os.path.dirname(cs),".."))
n=0
for line in open(cs,encoding="utf-8"):
    line=line.rstrip("\n")
    if not line or line.startswith("#"): continue
    h,p=line.split("  ",1); f=os.path.join(ws,p)
    if not os.path.exists(f): print("FAIL ⑤ 清单里的路径读不到："+p); sys.exit(1)
    if hashlib.sha256(open(f,"rb").read()).hexdigest()!=h: print("FAIL ⑤ sha 不符："+p); sys.exit(1)
    n+=1
print("PASS ⑤ checksums 自对账 %d 条全中"%n)
PY
[ $? -eq 0 ] || fail "⑤ checksums 对账不过"
echo "PASS P5b110 五步全过"
