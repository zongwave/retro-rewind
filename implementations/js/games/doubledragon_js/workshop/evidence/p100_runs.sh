#!/usr/bin/env bash
# P5b100 验收跑（六步）：tx 站（ph$0826e）写入值的 Y 上游取证交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 采集器静态自检＋四件语法＋跑名册可解
#   ② 三条带 A/B 两跑逐字节（v3 现产流＝本批输入；不入库）
#   ②c 现产流→本批通道件（T1..T7；A/B 两档各出件；对照件＝已入库 p99 通道件）
#   ②d A 档通道件落入库位 evidence/p100_tx_y_channel_<带>.jsonl
#   ③ 独立复算（python 自读 ROM 字节＋自己裁段，不经通道件代码）
#   ④ 变异电池（BASE=1 CAUGHT=5 BAD=0，总计行整行钉住）＋stdout 落入库档
#   ⑤ checksums 自对账
# ★每一步失败分支必须自带原因文案
# 用法: bash evidence/p100_runs.sh [输出目录=/tmp/p100_acc] [--nopass] [--nobatt]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p100_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p100_acc
JOBS="${P100_JOBS:-2}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
STREAMER=tools/p99_dist7_val_stream.js
CHT=tools/p100_tx_y_channel.js
REC=evidence/p100_recount.py
BATT=evidence/p100_battery.py
BANDS=evidence/p100_bandset.txt
CS=evidence/p100_checksums.txt
BO="${RUN}/p100_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^\s*\(#\|$\)' "$1"; }
stream(){ printf '%s_%s_f%s.jsonl' "$1" "$2" "$3"; }   # <档> <带> <预算>
chan(){   printf '%s_tx_y_%s.jsonl' "$1" "$2"; }        # <档> <带>
sp(){     printf 'p100_tx_y_channel_%s.jsonl' "$1"; }   # <带>　入库件名（只有 A 档入库）
echo "== ① 采集器自检＋语法＋名册 =="
SC_OUT="$(node "$STREAMER" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
for f in "$CHT" "$REC" "$BATT" evidence/p100_runs.sh; do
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
  [ -s "evidence/p99_dist7_val_channel_$tb.jsonl" ] || fail "① 缺 $tb 的 p99 对照件"
done < "$BANDS"
echo "PASS ① 自检 PASS＋四件语法过＋名册 3 条合法"

if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑（并发 $JOBS）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    for P in A B; do
      o="$(stream "$P" "$tb" "$fr")"
      ( node "$STREAMER" --tape "$tb" --frames "$fr" --out "$RUN/$o" >>"$RUN/log_$P.txt" 2>&1
        echo "$?" > "$RUN/rc/${o}.rc" ) &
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
    cmpf "$RUN/$(stream A "$tb" "$fr")" "$RUN/$(stream B "$tb" "$fr")" "② $tb 现产流 A/B 逐字节"
  done < "$BANDS"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的流）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "$RUN/$(stream A "$tb" "$fr")" ] || fail "--nopass 但缺 $RUN/$(stream A "$tb" "$fr")"
  done < "$BANDS"
fi

echo "== ②c 现产流→通道件（A/B 各三条，T1..T7）=="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  for P in A B; do
    node "$CHT" --from "$RUN/$(stream "$P" "$tb" "$fr")" \
      --p99 "evidence/p99_dist7_val_channel_$tb.jsonl" --out "$RUN/$(chan "$P" "$tb")" >"$RUN/log_chan_$P.txt" 2>&1 \
      || { tail -3 "$RUN/log_chan_$P.txt"; fail "②c $P 档 $tb 通道件闸门不过（看 log_chan_$P.txt）"; }
    grep -q "^wrote " "$RUN/log_chan_$P.txt" || fail "②c $P 档 $tb 通道件没写出"
  done
done < "$BANDS"
cmpb=0
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  cmp -s "$RUN/$(chan A "$tb")" "$RUN/$(chan B "$tb")" || { echo "FAIL ②c $tb 通道件 A/B 逐字节不等"; cmpb=1; }
done < "$BANDS"
[ "$cmpb" = 0 ] || exit 1
echo "PASS ②c 六条通道件出件＋A/B 逐字节"
echo "== ②d A 档通道件落入库位 =="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  cp "$RUN/$(chan A "$tb")" "evidence/$(sp "$tb")" || fail "②d 落不出 evidence/$(sp "$tb")"
  cmpf "evidence/$(sp "$tb")" "$RUN/$(chan A "$tb")" "②d $tb 入库件⇄$RUN"
done < "$BANDS"

echo "== ③ 独立复算 =="
python3 "$REC" --dir="$RUN" > "$RUN/p100_recount_out.txt" 2>&1 \
  || { tail -6 "$RUN/p100_recount_out.txt"; fail "③ 独立复算不过（详见 p100_recount_out.txt）"; }
grep -q "^PASS 复算 tx 32 笔（ldy5 32／ldy8 0）" "$RUN/p100_recount_out.txt" \
  || fail "③ 复算首行与本批钉不符：$(head -1 "$RUN/p100_recount_out.txt")"
cat "$RUN/p100_recount_out.txt"
echo "PASS ③"

if [ -z "$NO_BATT" ]; then
  echo "== ④ 变异电池 =="
  python3 "$BATT" --dir="$RUN" > "$BO" 2>&1 \
    || { tail -12 "$BO"; fail "④ 电池非零退出（有 BAD／VACUOUS／BASE 不绿）"; }
  [ "$(grep "^格=" "$BO")" = "格=6 BASE=1 CAUGHT=5 VACUOUS=0 BAD=0" ] \
    || fail "④ 电池总计行与钉不符：$(grep "^格=" "$BO")"
  echo "PASS ④ $(grep "^格=" "$BO")"
  cp "$BO" evidence/p100_battery_out.txt || fail "④ 落不出电池入库档"
fi

echo "== ⑤ checksums 自对账 =="
{
  echo "# P5b100 校验单（本批只读这些输入；sha256）"
  echo "# 现产流不入库，其 sha 是「本次跑」的指纹；入库件＝三条 A 档通道件＋p99 对照件＋本批读的录像带"
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    echo "input:  tapes/$tb.json"
    echo "input:  evidence/p99_dist7_val_channel_$tb.jsonl"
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
