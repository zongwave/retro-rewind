#!/usr/bin/env bash
# P5b101 验收跑（六步）：$bf（$00BF..$00C5）写手账取证交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 两台采集器静态自检＋四件语法＋跑名册可解
#   ② 三条带 A/B 两跑逐字节：本批 v1 流（$bf 观察）＋ p99 v3 流（供跨批 tx 腿）各一套
#   ②c v1 流→本批通道件（G1..G5，A/B 各三条）；v3 流→p100 通道件（A 档，只为复算腿）
#   ②d A 档通道件落入库位 evidence/p101_bf_channel_<带>.jsonl
#   ③ 独立复算（python 自读 ROM＋自己字节枚举＋值算式＋末态回放＋p100⇄p101 跨批互证）
#   ④ 变异电池（钉 格=6 BASE=1 CAUGHT=5 VACUOUS=0 BAD=0）＋stdout 落入库档
#   ⑤ checksums 自对账
# 用法: bash evidence/p101_runs.sh [输出目录=/tmp/p101_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p101_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p101_acc
JOBS="${P101_JOBS:-2}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
BFM=tools/p101_bf_stream.js
V3M=tools/p99_dist7_val_stream.js
CHT=tools/p101_bf_channel.js
TXC=tools/p100_tx_y_channel.js
REC=evidence/p101_recount.py
BATT=evidence/p101_battery.py
BANDS=evidence/p101_bandset.txt
CS=evidence/p101_checksums.txt
BO="${RUN}/p101_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^\s*\(#\|$\)' "$1"; }
bfstream(){ printf '%s_bfstream_%s_f%s.jsonl' "$1" "$2" "$3"; }   # <档> <带> <预算>
stream(){   printf '%s_%s_f%s.jsonl' "$1" "$2" "$3"; }            # <档> <带> <预算>（v3 流）
chan(){     printf '%s_bf_%s.jsonl' "$1" "$2"; }                  # <档> <带>
txchan(){   printf '%s_tx_y_%s.jsonl' "$1" "$2"; }                # <档> <带>
sp(){       printf 'p101_bf_channel_%s.jsonl' "$1"; }             # <带>　入库件名
echo "== ① 两台采集器自检＋语法＋名册 =="
for T in "$BFM" "$V3M"; do
  SC_OUT="$(node "$T" --selfcheck 2>&1)" \
    || { echo "$SC_OUT" | head -5; fail "① $T 静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
  case "$SC_OUT" in PASS*) ;; *) fail "① $T 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
done
for f in "$CHT" "$REC" "$BATT" evidence/p101_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
[ "$(nb "$BANDS")" -eq 3 ] || fail "① 跑名册有效行应为 3 条，实为 $(nb "$BANDS")"
while read -r tb fr xw _rest; do
  case "$tb" in ""|\#*) continue;; esac
  [ -s "tapes/$tb.json" ] || fail "① 名册里的 $tb 在 tapes/ 里读不到"
done < "$BANDS"
echo "PASS ① 两台自检 PASS＋四件语法过＋名册 3 条合法"

if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑（两台采集器，并发 $JOBS）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    for P in A B; do
      o="$(bfstream "$P" "$tb" "$fr")"
      ( node "$BFM" --tape "$tb" --frames "$fr" --out "$RUN/$o" >>"$RUN/log_$P.txt" 2>&1
        echo "$?" > "$RUN/rc/${o}.rc" ) &
      while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
      o2="$(stream "$P" "$tb" "$fr")"
      ( node "$V3M" --tape "$tb" --frames "$fr" --out "$RUN/$o2" >>"$RUN/log_$P.txt" 2>&1
        echo "$?" > "$RUN/rc/${o2}.rc" ) &
      while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
    done
  done < "$BANDS"
  wait
  bad=0
  for f in "$RUN"/rc/[AB]_*.rc; do
    [ -s "$f" ] || { echo "FAIL ② 缺退出码文件 $f"; bad=1; continue; }
    [ "$(cat "$f")" = "0" ] || { echo "FAIL ② $(basename "$f" .rc) 退出码 $(cat "$f")（日志 log_A/log_B）"; bad=1; }
  done
  [ "$bad" = 0 ] || exit 1
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    cmpf "$RUN/$(bfstream A "$tb" "$fr")" "$RUN/$(bfstream B "$tb" "$fr")" "② $tb v1 流 A/B 逐字节"
    cmpf "$RUN/$(stream A "$tb" "$fr")" "$RUN/$(stream B "$tb" "$fr")" "② $tb v3 流 A/B 逐字节"
  done < "$BANDS"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的流）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "$RUN/$(bfstream A "$tb" "$fr")" ] || fail "--nopass 但缺 $RUN/$(bfstream A "$tb" "$fr")"
    [ -s "$RUN/$(stream A "$tb" "$fr")" ] || fail "--nopass 但缺 $RUN/$(stream A "$tb" "$fr")"
  done < "$BANDS"
fi

echo "== ②c 通道件（本批 G1..G5 三条＋tx 腿三条）=="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  for P in A B; do
    node "$CHT" --from "$RUN/$(bfstream "$P" "$tb" "$fr")" --out "$RUN/$(chan "$P" "$tb")" >"$RUN/log_chan_$P.txt" 2>&1 \
      || { tail -3 "$RUN/log_chan_$P.txt"; fail "②c $P 档 $tb 通道件闸门不过（看 log_chan_$P.txt）"; }
    grep -q "^wrote " "$RUN/log_chan_$P.txt" || fail "②c $P 档 $tb 通道件没写出"
  done
  node "$TXC" --from "$RUN/$(stream A "$tb" "$fr")" \
    --p99 "evidence/p99_dist7_val_channel_$tb.jsonl" --out "$RUN/$(txchan A "$tb")" >"$RUN/log_tx.txt" 2>&1 \
    || { tail -3 "$RUN/log_tx.txt"; fail "②c $tb p100 通道件（tx 腿）闸门不过"; }
done < "$BANDS"
cmpb=0
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  cmp -s "$RUN/$(chan A "$tb")" "$RUN/$(chan B "$tb")" || { echo "FAIL ②c $tb 通道件 A/B 逐字节不等"; cmpb=1; }
done < "$BANDS"
[ "$cmpb" = 0 ] || exit 1
echo "PASS ②c 六条通道件出件＋A/B 逐字节＋tx 腿三条"
echo "== ②d A 档通道件落入库位 =="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  cp "$RUN/$(chan A "$tb")" "evidence/$(sp "$tb")" || fail "②d 落不出 evidence/$(sp "$tb")"
  cmpf "evidence/$(sp "$tb")" "$RUN/$(chan A "$tb")" "②d $tb 入库件⇄$RUN"
done < "$BANDS"

echo "== ③ 独立复算 =="
python3 "$REC" --dir="$RUN" > "$RUN/p101_recount_out.txt" 2>&1 \
  || { tail -6 "$RUN/p101_recount_out.txt"; fail "③ 独立复算不过（详见 p101_recount_out.txt）"; }
grep -q "^PASS 复算 \$bf 写 42 笔＋末态回放＋tx 跨批互证" "$RUN/p101_recount_out.txt" \
  || fail "③ 复算首行与本批钉不符：$(head -1 "$RUN/p101_recount_out.txt")"
cat "$RUN/p101_recount_out.txt"
echo "PASS ③"

if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  python3 "$BATT" --dir="$RUN" > "$BO" 2>&1 \
    || { tail -12 "$BO"; fail "④ 电池非零退出（有 BAD／VACUOUS／BASE 不绿）"; }
  [ "$(grep "^格=" "$BO")" = "格=6 BASE=1 CAUGHT=5 VACUOUS=0 BAD=0" ] \
    || fail "④ 电池总计行与钉不符：$(grep "^格=" "$BO")"
  echo "PASS ④ $(grep "^格=" "$BO")"
  cp "$BO" evidence/p101_battery_out.txt || fail "④ 落不出电池入库档"
fi

echo "== ⑤ checksums 自对账 =="
{
  echo "# P5b101 校验单（本批只读这些输入；sha256）"
  echo "# 现产流不入库，其 sha 是「本次跑」的指纹；入库件＝三条 A 档通道件＋读的录像带＋p99/p100 对照件"
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    echo "input:  tapes/$tb.json"
    echo "input:  evidence/p99_dist7_val_channel_$tb.jsonl"
    echo "input:  evidence/p100_tx_y_channel_$tb.jsonl"
    echo "input:  $RUN/$(bfstream A "$tb" "$fr")"
    echo "input:  $RUN/$(stream A "$tb" "$fr")"
    echo "input:  evidence/$(sp "$tb")"
  done < "$BANDS"
} > "$CS" || fail "⑤ 写不出 $CS"
bad=0
while read -r tag path _; do
  [ "${tag:-}" = "input:" ] || continue
  [ -s "$path" ] || { echo "FAIL ⑤ 校验单里的 $path 读不到（自对账不过＝本批交付不可复算）"; bad=1; }
done < "$CS"
[ "$bad" = 0 ] || exit 1
sha256sum $(awk '/^input:/{print $2}' "$CS") | sed 's/^/sha256 /' >> "$CS" || fail "⑤ 算不出 sha256"
echo "PASS ⑤ 校验单 $(grep -c '^input:' "$CS") 条输入全部就位"
echo "ALL STEPS PASS"
