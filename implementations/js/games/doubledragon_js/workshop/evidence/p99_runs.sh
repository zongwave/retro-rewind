#!/usr/bin/env bash
# P5b99 验收跑（八步）：$0316 每笔写入的"值算式"（哪条指令写的＋值从哪个源算出来）取证交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 采集器静态自检＋五件语法＋跑名册可解
#   ② 三条带 A/B 两跑逐字节（现产流确定性主证人；现产流不入库）
#   ②c 现产流→通道件（V1..V98 闸门；A/B 两档各出件；跨工具对照件＝已入库的 P5b98 通道件）
#   ②d A 档通道件落入库位 evidence/p99_dist7_val_channel_<带>.jsonl（与 $RUN 逐字节）
#   ③ 判据现跑 A 档 FAIL=0＋值算式腿／站表腿／跨带腿在位，stdout 落入库档
#   ④ 判据跑 B 档 → 与 A 档 stdout 逐字节
#   ⑤ 变异电池现跑＋BAD=0＋总计行整行钉住
#   ⑥ 独立通道复核（不经判据也不经通道件：python 自己读 ROM 字节、自己按操作码复算
#      imm 立即数字节／ROM 表读字节⇄pe／折半 A>>1 与 A＝pre／carryIn 入口寄存器，
#      外加站表三直方、配对三计数、unfed 全部现算）
#   ⑦ checksums 自对账：录像带＋p98 对照件＋A 档三条现产流＋三条入库通道件
# ★每一步失败分支必须自带原因文案
# 用法: bash evidence/p99_runs.sh [输出目录=/tmp/p99_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 A/B 档流；--nobatt＝跳过电池
#   环境变量 P99_REGEN=1＝判据／电池刚改过时刷新两个 stdout 入库档
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p99_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p99_acc
JOBS="${P99_JOBS:-2}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p99_dist7_val_stream.js
CHT=tools/p99_dist7_val_channel.js
JUDGE=evidence/p99_dist7_val_check.py
BATT=evidence/p99_battery.py
REC=evidence/p99_recount.py
BANDS=evidence/p99_bandset.txt
CS=evidence/p99_checksums.txt
JO="${RUN}/p99_check_out_A.txt"; JB="${RUN}/p99_check_out_B.txt"
BO="${RUN}/p99_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^\s*\(#\|$\)' "$1"; }
stream(){ printf '%s_%s_f%s.jsonl' "$1" "$2" "$3"; }              # <档> <带> <预算>
chan(){   printf '%s_dist7_val_channel_%s.jsonl' "$1" "$2"; }     # <档> <带>
sp(){     printf 'p99_dist7_val_channel_%s.jsonl' "$1"; }          # <带>　入库件名（只有 A 档入库）
echo "== ① 采集器自检＋语法＋跑名册可解 =="
SC_OUT="$(node "$TOOL" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
printf '%s\n' "$SC_OUT" | grep -q "签名 15/15 全库唯一" || fail "① 自检缺「签名 15/15 唯一」这条腿"
printf '%s\n' "$SC_OUT" | grep -q "向量表 128 项目标全在" || fail "① 自检缺「向量表 128 项」这条腿（$43,x×2 路由的静态面）"
printf '%s\n' "$SC_OUT" | grep -q "写手例程 24 条" || fail "① 自检缺「写手例程 24 条」这条腿（本批挂钩名册）"
printf '%s\n' "$SC_OUT" | grep -q "521 个" || fail "① 自检的指令环装钩面不是 521（写手体内指令边界合计，改了就说明 idiom 段表变了）"
for f in "$TOOL" "$CHT" "$JUDGE" "$BATT" "$REC" evidence/p99_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
[ -s "$BANDS" ] || fail "① 跑名册 $BANDS 不存在或为空"
[ "$(nb "$BANDS")" -eq 3 ] || fail "① 跑名册有效行应为 3 条（三条带），实为 $(nb "$BANDS")"
awk '!/^[[:space:]]*#/ && NF{ if(NF!=3) { print "① 名册第 "NR" 行字段数="NF"（应为 3）: "$0; bad=1 }
     if($3!="p98") { print "① 名册第 "NR" 行第三列应为 p98: "$0; bad=1 } } END{ exit bad }' "$BANDS" \
  || fail "① 跑名册不合法（带 帧预算 跨工具对照件）"
while read -r tb fr xw _rest; do
  case "$tb" in ""|\#*) continue;; esac
  [ -s "tapes/$tb.json" ] || fail "① 名册里的 $tb 在 tapes/ 里读不到"
  [ -s "evidence/p98_dist7_rp_channel_$tb.jsonl" ] || fail "① 缺 $tb 的 p98 对照件"
done < "$BANDS"
echo "PASS ① 自检 PASS＋六件语法过＋跑名册 $(nb "$BANDS") 条合法"

if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑（并发 $JOBS）=="
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    for P in A B; do
      o="$(stream "$P" "$tb" "$fr")"
      ( node "$TOOL" --tape "$tb" --frames "$fr" --out "$RUN/$o" >>"$RUN/log_$P.txt" 2>&1
        echo "$?" > "$RUN/rc/${o}.rc" ) &
      while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
    done
  done < "$BANDS"
  wait
  bad=0
  for f in "$RUN"/rc/[AB]_*.rc; do
    [ -s "$f" ] || { echo "FAIL ② 缺退出码文件 $f"; bad=1; continue; }
    [ "$(cat "$f")" = "0" ] || { echo "FAIL ② $(basename "$f" .rc) 退出码 $(cat "$f")（日志 $RUN/log_A.txt／log_B.txt）"; bad=1; }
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

echo "== ②c 现产流→通道件（A/B 各三条）=="
while read -r tb fr _x; do
  case "$tb" in ""|\#*) continue;; esac
  for P in A B; do
    node "$CHT" --from "$RUN/$(stream "$P" "$tb" "$fr")" \
      --p98 "evidence/p98_dist7_rp_channel_$tb.jsonl" --out "$RUN/$(chan "$P" "$tb")" >"$RUN/log_chan_$P.txt" 2>&1 \
      || { tail -3 "$RUN/log_chan_$P.txt"; fail "②c $P 档 $tb 通道件闸门不过（看 log_chan_$P.txt）"; }
    grep -q "^wrote " "$RUN/log_chan_$P.txt" || fail "②c $P 档 $tb 通道件没写出（log_chan_$P.txt 末行：$(tail -1 "$RUN/log_chan_$P.txt")）"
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

echo "== ③ 判据跑 A 档 =="
python3 "$JUDGE" --dir="$RUN" --pass=A > "$JO" 2>"$RUN/judge_err_A.txt" || { tail -12 "$RUN/judge_err_A.txt"; tail -12 "$JO"; fail "③ 判据 A 档非零退出（FAIL 腿见上）"; }
grep -q "总计 FAIL=0" "$JO" || { tail -12 "$JO"; fail "③ 判据 A 档不是 FAIL=0"; }
grep -q "OK 腿 114 条" "$JO" || fail "③ 判据 A 档腿数不是 114（改判据要连着改本钉）"
for pat in "值算式桶直方" "每站笔数" "每站 def 指令址" "跨带腿" "写入≠生效" "入口边界返回分类" "折半两问" "ROM 源读数腿笔数"; do
  grep -q "$pat" "$JO" || fail "③ 判据报告缺「$pat」这条腿"
done
grep -q "undefined\|NaN" "$JO" && fail "③ 判据报告里出现 undefined／NaN（格式化漏洞）"
echo "PASS ③ $(grep "总计" "$JO")"
if [ -z "${P99_REGEN:-}" ] && [ -f evidence/p99_check_out.txt ]; then
  cmpf "$JO" evidence/p99_check_out.txt "③ 判据 stdout 与入库档（改过判据用 P99_REGEN=1）"
fi
cp "$JO" evidence/p99_check_out.txt || fail "③ 落不出判据入库档"
echo "== ④ 判据跑 B 档 → 与 A 档 stdout 逐字节 =="
python3 "$JUDGE" --dir="$RUN" --pass=B > "$JB" 2>"$RUN/judge_err_B.txt" || { tail -12 "$RUN/judge_err_B.txt"; tail -12 "$JB"; fail "④ 判据 B 档非零退出"; }
cmpf "$JB" "$JO" "④ 判据 B 档 stdout⇄A 档"

if [ -z "$NO_BATT" ]; then
  echo "== ⑤ 变异电池 =="
  export P99_SEED="$RUN/$(stream A tape_play1 6000)"
  P99_SEED_BAND=play1 python3 "$BATT" --dir "$RUN" > "$BO" 2>&1 \
    || { tail -12 "$BO"; fail "⑤ 电池非零退出（有 BAD／THROW 格）"; }
  grep -q "BAD=0" "$BO" || fail "⑤ 电池总计 BAD≠0：$(grep "^格=" "$BO")"
  grep -q "THROW=0" "$BO" || fail "⑤ 电池总计 THROW≠0：$(grep "^格=" "$BO")"
  grep -q "VACUOUS=0" "$BO" || fail "⑤ 电池有 VACUOUS 格（注入没打到指定腿）：$(grep "^格=" "$BO")"
  # 总计行整行钉住（格型增减要连着改本钉）
  [ "$(grep "^格=" "$BO")" = "格=62 BASE=1 CAUGHT=57 REGISTER=4 VACUOUS=0 THROW=0 BAD=0" ] \
    || fail "⑤ 电池总计行与钉不符：$(grep "^格=" "$BO")"
  echo "PASS ⑤ $(grep "^格=" "$BO")"
  if [ -z "${P99_REGEN:-}" ] && [ -f evidence/p99_battery_out.txt ]; then
    cmpf "$BO" evidence/p99_battery_out.txt "⑤ 电池 stdout 与入库档（改过电池用 P99_REGEN=1）"
  fi
  cp "$BO" evidence/p99_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 独立复算（不经判据也不经通道件代码）=="
python3 "$REC" --dir="$RUN" > "$RUN/p99_recount_out.txt" 2>&1 \
  || { tail -6 "$RUN/p99_recount_out.txt"; fail "⑥ 独立复算不过（详见 p99_recount_out.txt）"; }
grep -q "^PASS ⑥" "$RUN/p99_recount_out.txt" || fail "⑥ 独立复算首行不是 PASS：$(head -1 "$RUN/p99_recount_out.txt")"
grep -q "写 1512 内核 3799 折半 1120" "$RUN/p99_recount_out.txt" \
  || fail "⑥ 三带合计与本批钉不符：$(tail -1 "$RUN/p99_recount_out.txt")"
cat "$RUN/p99_recount_out.txt"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b99 校验单（本批只读这些输入；sha256）"
  echo "# 现产流不入库，其 sha 是「本次跑」的指纹；入库件＝三条 A 档通道件＋本报告读的录像带"
  while read -r tb fr _x; do
    case "$tb" in ""|\#*) continue;; esac
    echo "input:  tapes/$tb.json"
    echo "input:  evidence/p98_dist7_rp_channel_$tb.jsonl"
    echo "input:  $RUN/$(stream A "$tb" "$fr")"
    echo "input:  evidence/$(sp "$tb")"
  done < "$BANDS"
} > "$CS" || fail "⑦ 写不出 $CS"
bad=0
while read -r tag path _; do
  [ "${tag:-}" = "input:" ] || continue
  [ -s "$path" ] || { echo "FAIL ⑦ 校验单里的 $path 读不到（自对账不过＝本批交付不可复算）"; bad=1; }
done < "$CS"
[ "$bad" = 0 ] || exit 1
sha256sum $(awk '/^input:/{print $2}' "$CS") | sed 's/^/sha256 /' >> "$CS" || fail "⑦ 算不出 sha256"
echo "PASS ⑦ 校验单 $(grep -c '^input:' "$CS") 条输入全部就位"
echo "ALL STEPS PASS"
