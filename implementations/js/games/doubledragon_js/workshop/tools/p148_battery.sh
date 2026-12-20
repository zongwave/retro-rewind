#!/usr/bin/env bash
# P5b148 解析失败盲电池（在册分析器 p145/p146/p147）。
# 与 p14x_battery 的分工：那批问"值改错了会不会红"；本批问"取值的形状坏掉后会不会红"。
# 读数三态：CAUGHT＝判据红（牙在形状坏掉时仍成立）；MISSED＝判据仍全绿（该牙只在解析成功时成立＝缺陷）；
#           SKIP＝该带/该件没有这个形状（不是放行，逐条登记）。
# 输入一律从在库件解出（gz→/tmp），不依赖 /tmp 长跑残留；BASE 绿是本批自己的前置，不绿＝量具失效。
set -u
cd "$(dirname "$0")/.."
OUT=${OUT:-/tmp/p148}; mkdir -p "$OUT/run" "$OUT/mut" "$OUT/exp"
gunzip -c evidence/p5b145_runs/p145_l12.jsonl.gz  > "$OUT/run/p145_l12.jsonl"
gunzip -c evidence/p5b145_runs/p145_advL4.jsonl.gz > "$OUT/run/p145_advL4.jsonl"
gunzip -c evidence/p5b146_runs/p146_l12.jsonl.gz  > "$OUT/run/p146_l12.jsonl"
gunzip -c evidence/p5b146_runs/p146_advL4.jsonl.gz > "$OUT/run/p146_advL4.jsonl"
cp evidence/p5b147_run_play1.jsonl "$OUT/run/p147_play1.jsonl"
gunzip -c evidence/p5b144_runs/t144_l12.jsonl.gz > "$OUT/run/p144_l12.jsonl"
gunzip -c evidence/p5b144_runs/t144b3_l12.jsonl.gz > "$OUT/run/p144b_bl12.jsonl"   # P5b149：class b 带才带 d0exit 钉

f147(){ node tools/p147_summarize.js "$1" --expect evidence/p5b147_expect.json --band play1 2>&1; }
f146(){ node tools/p146_summarize.js "$1" --expect evidence/p5b146_expect.json --band l12 --cross "$OUT/run/p146_advL4.jsonl" 2>&1; }
f144(){ node tools/p144_summarize.js "$1" --expect evidence/p5b144_expect.json --band l12 2>&1; }
f145(){ node tools/p145_summarize.js "$1" --expect evidence/p5b145_expect.json --band l12 --cross "$OUT/run/p145_advL4.jsonl" 2>&1; }
# expect 侧：跑原件、换钉件
g147(){ node tools/p147_summarize.js "$OUT/run/p147_play1.jsonl" --expect "$1" --band play1 2>&1; }
g146(){ node tools/p146_summarize.js "$OUT/run/p146_l12.jsonl" --expect "$1" --band l12 --cross "$OUT/run/p146_advL4.jsonl" 2>&1; }
g144(){ node tools/p144_summarize.js "$OUT/run/p144_l12.jsonl" --expect "$1" --band l12 2>&1; }
g145(){ node tools/p145_summarize.js "$OUT/run/p145_l12.jsonl" --expect "$1" --band l12 --cross "$OUT/run/p145_advL4.jsonl" 2>&1; }
# P5b149：bl12 的 cross 必须取 E.cross 指向的主件（l12），用错带＝7 条 C8 交叉假红（照登见证据文档）
f144b(){ node tools/p144_summarize.js "$1" --expect evidence/p5b144_expect.json --band bl12 --cross "$OUT/run/p144_l12.jsonl" 2>&1; }
g144b(){ node tools/p144_summarize.js "$OUT/run/p144b_bl12.jsonl" --expect "$1" --band bl12 --cross "$OUT/run/p144_l12.jsonl" 2>&1; }

RES="$OUT/result.tsv"; : > "$RES"
runq(){ BODY=$("$1" "$2" 2>&1); RC=$?; }   # 取正文也取退出码：崩≠没红
row(){ printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >> "$RES"; echo "$1	$2	$3	$4"; }

# ---- run 侧：只坏形状 ----
cell(){ local chk="$1" fn="$2" src="$3" kind="$4"
  if ! python3 tools/p148_parsebreak.py "$kind" "$src" "$OUT/mut/$chk.$kind.jsonl" 2>"$OUT/mut/$chk.$kind.err"; then
    row "$chk" "$kind" SKIP "注入器：$(tr -d '\n' < "$OUT/mut/$chk.$kind.err")"; return; fi
  runq "$fn" "$OUT/mut/$chk.$kind.jsonl"
  if [ "$kind" = base ]; then
    [ "$RC" = 0 ] && row "$chk" base BASE-GREEN "语义不变的键序归一后仍可跑" \
      || row "$chk" base FRAGILE "语义不变的归一让它红＝断言把发射顺序算进去了：$(grep '^FAIL' <<<"$BODY" | head -1 | cut -c1-70)"
    return; fi
  local mrc=$RC mbody="$BODY"
  runq "$fn" "$OUT/mut/$chk.base.jsonl"; local bc=$RC bout="$BODY"
  [ "$bc" = 0 ] || { row "$chk" "$kind" SKIP "BASE 不绿，该格无基准"; return; }
  if [ "$mrc" != 0 ]; then row "$chk" "$kind" CAUGHT "$(grep -cE '^(FAIL|.*Error)' <<<"$mbody") 行红"; return; fi
  # 仍全绿：再分一问——判据看没看见这次改动（PASS 行文本变没变）
  local d; d=$(diff <(grep '^PASS' <<<"$bout") <(grep '^PASS' <<<"$mbody") | head -2 | tr '\n' ' ')
  [ -z "$d" ] && row "$chk" "$kind" NO-CONSUMER "判据一行没变＝改到的字段不进任何判据（登记，非缺陷）" \
    || row "$chk" "$kind" MISSED "读数变了仍答全绿＝真盲：$d"
}
for k in base upper_hex hex_suffix num_to_str tail_drop; do
  cell p144 f144 "$OUT/run/p144_l12.jsonl" $k
  cell p147 f147 "$OUT/run/p147_play1.jsonl" $k
  cell p146 f146 "$OUT/run/p146_l12.jsonl" $k
  cell p145 f145 "$OUT/run/p145_l12.jsonl" $k
done
# P5b149：p144 的 d0exit 裁决格（p148 主档带没有这个钉＝那格 SKIP；bl12 钉 4 笔）
cell p144b f144b "$OUT/run/p144b_bl12.jsonl" base
# P5b150：缺参格——class-b 带声明了 E.cross 却不传 --cross：必须报红，不许静默放行
node tools/p144_summarize.js "$OUT/run/p144b_bl12.jsonl" --expect evidence/p5b144_expect.json --band bl12 >"$OUT/exp/p144b.nocross.out" 2>&1; NCR=$?
if [ "$NCR" != 0 ] && grep -q '^FAIL C8 交叉牙未执行' "$OUT/exp/p144b.nocross.out"; then row p144b nocross CAUGHT "缺 --cross 报红＝静默跳过已修"
elif [ "$NCR" = 0 ]; then row p144b nocross MISSED "缺 --cross 仍全绿＝C8 静默跳过（P5b150 靶缺陷）"
else row p144b nocross BAD "红了但不是 nocross 那行"; fi

# ---- expect 侧：把某项钉换成 {}（空钉让 if(pin.length) 型判据整段跳过）----
ecell(){ local chk="$1" fn="$2" expf="$3" band="$4" pin="$5"
  if ! python3 tools/p148_parsebreak.py pin_empty "$expf" "$OUT/exp/$chk.$pin.json" "$band" "$pin" 2>"$OUT/exp/$chk.$pin.err"; then
    row "$chk" "pin_empty:$pin" SKIP "expect 侧：$(tr -d '\n' < "$OUT/exp/$chk.$pin.err")"; return; fi
  runq "$fn" "$OUT/exp/$chk.$pin.json"
  [ "$RC" != 0 ] && row "$chk" "pin_empty:$pin" CAUGHT "$(grep -cE '^(FAIL|.*Error)' <<<"$BODY") 行红" \
    || row "$chk" "pin_empty:$pin" MISSED "钉换成空集后仍全绿＝空钉让判据整段跳过"
}
ecell p147 g147 evidence/p5b147_expect.json play1 staPost
ecell p144 g144 evidence/p5b144_expect.json l12 d0exit
ecell p146 g146 evidence/p5b146_expect.json l12 wCmd
ecell p145 g145 evidence/p5b145_expect.json l12 wEc
ecell p144b g144b evidence/p5b144_expect.json bl12 d0exit

# ---- 扫描器自己的正对照：五类＋成对判定必须在夹具上各命中 ≥1 ----
fx=$(node tools/p148_parse_audit.js evidence/p5b148_fixture 2>/dev/null | node -e \
  'let j="";process.stdin.on("data",d=>j+=d).on("end",()=>{const o=JSON.parse(j);
   const need=["A_stringifyCompare","A2_stringifyViaVar","B_defaultOnParse","C_lookupDeref","E_filterThenCount","A_pairCompare"];
   const miss=need.filter(k=>!((o.byClass||{})[k]>0));console.log(miss.length?"缺 "+miss.join(","):"六类全中");});')
[ "$fx" = "六类全中" ] && row scanner fixture_selftest CAUGHT "夹具六类各≥1 命中" \
  || row scanner fixture_selftest MISSED "扫描器对该类失明＝它给的零命中不再是证据（$fx）"

# ---- expect 侧键序归一（语义不变）：红了＝钉件的键插入顺序进了断言 ----
xcell(){ local chk="$1" fn="$2" expf="$3"
  python3 tools/p148_parsebreak.py exp_canon "$expf" "$OUT/exp/$chk.canon.json" || { row "$chk" exp_canon SKIP "expect 归一失败"; return; }
  runq "$fn" "$OUT/exp/$chk.canon.json"
  [ "$RC" = 0 ] && row "$chk" exp_canon GREEN-OK "expect 键序不参与断言" \
    || row "$chk" exp_canon FRAGILE "expect 键序进了断言＝重生成钉件时顺序一变即假红：$(grep '^FAIL' <<<"$BODY" | head -1 | cut -c1-70)"
}
xcell p144 g144 evidence/p5b144_expect.json
xcell p145 g145 evidence/p5b145_expect.json
xcell p146 g146 evidence/p5b146_expect.json
xcell p147 g147 evidence/p5b147_expect.json
xcell p144b g144b evidence/p5b144_expect.json

# ---- 装回去（reinstatement）：修完就绿不证明修前有问题；在副本上退回修前形状，必须复现修前读数 ----
mkdir -p "$OUT/reg/work" && ln -sfn "$PWD/evidence" "$OUT/reg/evidence" && ln -sfn "$PWD/tools" "$OUT/reg/tools"
rcell(){ local name="$1" kind="$2" srcjs="$3"; shift 3      # 其余参数＝node 的判据参数
  python3 tools/p148_revert.py "$kind" "$srcjs" "$OUT/reg/work/$(basename "$srcjs")" 2>"$OUT/reg/err" \
    || { row regress "$name" BAD "装回去没落地：$(tr -d '\n' < "$OUT/reg/err")"; return; }
  BODY=$(node "$OUT/reg/work/$(basename "$srcjs")" "$@" 2>&1); local rc=$?
  echo "$name" | grep -q NEED_RED \
    && { [ "$rc" != 0 ] && row regress "$name" REINSTATED "退回修前形状即红（与 §4/§4b 修前读数一致）" \
         || row regress "$name" BAD "退回修前形状仍绿＝那格本来就没牙"; } \
    || { [ "$rc" = 0 ] && row regress "$name" REINSTATED "退回修前形状即全绿（与 §5 修前 MISSED 一致）" \
         || row regress "$name" BAD "退回修前形状仍红＝修的其实不是这条"; }
}
rcell "p147/base_NEED_RED"      p147_c3_stringify tools/p147_summarize.js "$OUT/mut/p147.base.jsonl" --expect evidence/p5b147_expect.json --band play1
rcell "p147/pin_empty:staPost"  p147_c4_skipempty tools/p147_summarize.js "$OUT/run/p147_play1.jsonl" --expect "$OUT/exp/p147.staPost.json" --band play1
rcell "p146/exp_canon_NEED_RED" p146_shallow_sk   tools/p146_summarize.js "$OUT/run/p146_l12.jsonl" --expect "$OUT/exp/p146.canon.json" --band l12 --cross "$OUT/run/p146_advL4.jsonl"
rcell "p144/c7_NEED_RED"          p144_c7_stringify tools/p144_summarize.js "$OUT/run/p144b_bl12.jsonl" --expect "$OUT/exp/p144b.canon.json" --band bl12 --cross "$OUT/run/p144_l12.jsonl"
rcell "p144/nocross"              p144_c8_silentskip tools/p144_summarize.js "$OUT/run/p144b_bl12.jsonl" --expect evidence/p5b144_expect.json --band bl12

echo "--- 汇总 ---"
for s in BASE-GREEN GREEN-OK CAUGHT MISSED NO-CONSUMER FRAGILE REINSTATED SKIP BAD; do echo "$s=$(awk -F'\t' -v s=$s '$3==s' "$RES" | wc -l)"; done
