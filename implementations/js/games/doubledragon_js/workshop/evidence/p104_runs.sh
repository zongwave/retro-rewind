#!/usr/bin/env bash
# P5b104 验收跑（六步）：$BF..$C5 读者名册三带交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 采集器静态自检＋四件语法＋跑名册可解
#   ② 三条带 A/B 两跑逐字节（v2 读事件流）
#   ②c 流→名册件（G1..G6，A/B 各三条）；②d A 档件⇄入库件逐字节
#   ③ 独立复算（python 自读 ROM＋自带操作码表＋自行切实例＋逐格值集＋跨批值线＋三带答案钉）
#   ④ 变异电池（钉 格=12 BASE=1 CAUGHT=11 VACUOUS=0 BAD=0）＋stdout 落入库档
#   ⑤ 台账现算⇄入库台账逐字节（件改了台账必须跟着改）
#   ⑥ checksums 自对账
# 用法: bash evidence/p104_runs.sh [输出目录=/tmp/p104_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p104_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p104_acc
JOBS="${P104_JOBS:-2}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
STR=tools/p104_bf_read_stream.js
CHT=tools/p104_bf_read_channel.js
REC=evidence/p104_recount.py
BATT=evidence/p104_battery.py
GEN=evidence/p104_ledger_gen.py
BANDS=evidence/p104_bandset.txt
CS=evidence/p104_checksums.txt
LED=evidence/p5b104_bf_read_ledger.md
BO="$RUN/p104_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^[[:space:]]*\(#\|$\)' "$1"; }
stream(){ printf '%s_bfread_%s.jsonl' "$1" "$2"; }        # <档> <带>
chan(){   printf 'p104_bfread_%s.jsonl' "$2"; }           # <档> <带>（A 档＝入库件同名）
sp(){     printf 'p104_bf_read_channel_%s.jsonl' "$1"; }  # <带> 入库件名
echo "== ① 采集器自检＋语法＋名册 =="
SC_OUT="$(node "$STR" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① $STR 静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
for f in "$STR" "$CHT" "$REC" "$BATT" "$GEN" evidence/p104_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
[ "$(nb "$BANDS")" -eq 3 ] || fail "① 跑名册有效行应为 3 条，实为 $(nb "$BANDS")"
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  [ -s "tapes/$tb.json" ] || fail "① 名册里的 $tb 在 tapes/ 里读不到"
done < "$BANDS"
echo "PASS ① 自检 PASS＋五件语法过＋名册 3 条合法"

if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑（并发 $JOBS）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    for P in A B; do
      o="$(stream "$P" "$tb")"
      ( node "$STR" --tape "$tb" --frames "$fr" --out "$RUN/$o" >>"$RUN/log_$P.txt" 2>&1
        echo "$?" > "$RUN/rc/${o}.rc" ) &
      while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
    done
  done < "$BANDS"
  wait
  bad=0
  for f in "$RUN"/rc/[AB]_*.rc; do
    [ -s "$f" ] || { echo "FAIL ② 缺退出码文件 $f"; bad=1; continue; }
    [ "$(cat "$f")" = "0" ] || { echo "FAIL ② $(basename "$f" .rc) 退出码 $(cat "$f")"; bad=1; }
  done
  [ "$bad" = 0 ] || exit 1
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    cmpf "$RUN/$(stream A "$tb")" "$RUN/$(stream B "$tb")" "② $tb v2 流 A/B 逐字节"
  done < "$BANDS"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的流）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "$RUN/$(stream A "$tb")" ] || fail "--nopass 但缺 $RUN/$(stream A "$tb")"
    [ -s "$RUN/$(stream B "$tb")" ] || fail "--nopass 但缺 $RUN/$(stream B "$tb")"
  done < "$BANDS"
fi

echo "== ②c 名册件（G1..G6，A/B 各三条）=="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  for P in A B; do
    node "$CHT" --from "$RUN/$(stream "$P" "$tb")" --out "$RUN/$(chan "$P" "$tb")" >"$RUN/log_chan_$P.txt" 2>&1 \
      || { tail -3 "$RUN/log_chan_$P.txt"; fail "②c $P 档 $tb 名册件闸门不过"; }
    grep -q "^wrote " "$RUN/log_chan_$P.txt" || fail "②c $P 档 $tb 名册件没写出"
  done
done < "$BANDS"
echo "== ②d A 档名册件⇄入库件逐字节 =="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  cmpf "$RUN/$(chan A "$tb")" "evidence/$(sp "$tb")" "②d $tb 名册件⇄入库件"
done < "$BANDS"

echo "== ③ 独立复算 =="
[ -s "$RUN/A_bfread_tape_play1.jsonl" ] || cp /tmp/p104/A_bfread_tape_play1.jsonl "$RUN/" 2>/dev/null
python3 "$REC" --dir="$RUN" || fail "③ 独立复算不过（详见上行）"
echo "PASS ③ 独立复算"

if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  python3 "$BATT" --dir="${RUN}_batt" --stream="$RUN/$(stream A tape_play1)" 2>&1 | tee "$BO" || fail "④ 电池不过"
else
  echo "== ④ 跳过电池（--nobatt）=="
fi
echo "== ④d 电池 stdout⇄入库档 =="
if [ -z "$NO_BATT" ]; then cmpf "$BO" "evidence/p104_battery_out.txt" "④ 电池 stdout"; fi

echo "== ⑤ 台账现算⇄入库台账 =="
python3 "$GEN" > "$RUN/ledger.md" || fail "⑤ 台账生成器不过"
cmpf "$RUN/ledger.md" "$LED" "⑤ 台账⇄入库台账"

echo "== ⑥ checksums 自对账 =="
python3 - "$CS" "$RUN" <<'PY'
import hashlib, os, sys
cs, run = sys.argv[1], sys.argv[2]
ws = os.path.abspath(os.path.join(os.path.dirname(cs), ".."))
rows = []
for line in open(cs, encoding="utf-8"):
    line = line.rstrip("\n")
    if not line or line.startswith("#"): continue
    h, p = line.split("  ", 1)
    f = os.path.join(ws, p)
    if not os.path.exists(f): print("FAIL ⑥ 清单里的路径读不到：" + p); sys.exit(1)
    got = hashlib.sha256(open(f, "rb").read()).hexdigest()
    if got != h: print("FAIL ⑥ sha 不符：" + p); sys.exit(1)
    rows.append((h, p))
print("PASS ⑥ checksums 自对账 %d 条全中" % len(rows))
PY
[ $? -eq 0 ] || fail "⑥ checksums 对账不过"
echo "PASS P5b104 六步全过"
