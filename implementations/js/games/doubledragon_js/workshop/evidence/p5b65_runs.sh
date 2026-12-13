#!/bin/bash
# P5b65 复现脚本：取值消费形态的静态名册 → 读笔之后真指令流的动态记录（四带）→ 证人 → 电池。
# 首次建档：GEN=1 bash evidence/p5b65_runs.sh（把产物写进 evidence/）
# 交付验收：bash evidence/p5b65_runs.sh（与入库件逐字节比对；全绿才算交付）
# 用法: bash evidence/p5b65_runs.sh          （全量，约 12 分钟）
#       FAST=1 bash evidence/p5b65_runs.sh   （跳过"两跑"的第二跑，仅本地快速自查）
set -euo pipefail
cd "$(dirname "$0")/.."
N=${NODE:-/home/ft/.nvm/versions/node/v22.23.2/bin/node}
W=${W:-/tmp/p65_run}; mkdir -p "$W"
fail(){ echo "★FAIL: $*"; exit 1; }
same(){ if [ -n "${GEN:-}" ]; then cp "$1" "$2"; echo "  GEN→ $2"; else cmp -s "$1" "$2" || fail "$3：$1 与 $2 不是逐字节相同"; fi; }
trline(){ grep -h '^TRACE ' "$1" || fail "$1 里没有 TRACE 读数行（交付日志的读者是人）"; }

echo "== 静态层：取值消费形态名册（tools/c446_static.js；只读引用 P5b64 名册与钉档）=="
$N tools/c446_static.js --json "$W/c446_forms.json" --md "$W/c446_forms.md" > "$W/c446_forms.out" \
  || fail "静态消费形态层跑失败"
sed -n '1,4p' "$W/c446_forms.out"
same "$W/c446_forms.json" evidence/p5b65_c446_forms_core.json "静态消费形态钉档"
same "$W/c446_forms.md"   evidence/p5b65_c446_forms_core.md   "静态消费形态表（人读）"

echo "== 动态层：读笔之后的真指令流（四带发布窗；core 档各两跑逐字节）=="
for b in 0 1 2 3; do
  $N tools/c446_trace.js --band "$b" --aux "$W/aux_b${b}.json" --tracemd "$W/tr_b${b}.md" \
     --evjsonl "$W/ev_b${b}.jsonl" \
     --jsonl "$W/tr_b${b}.jsonl" --pin "$W/tr_b${b}.json" > "$W/tr_b${b}.out" 2>&1 \
     || fail "动态记录带 $b 跑失败：$(tail -3 "$W/tr_b${b}.out" | tr '\n' ' ')"
  trline "$W/tr_b${b}.out"
  if [ -z "${FAST:-}" ]; then
    $N tools/c446_trace.js --band "$b" --aux "$W/aux_b${b}.b.json" --evjsonl "$W/ev_b${b}.b.jsonl" \
       --jsonl "$W/tr_b${b}.b.jsonl" --pin "$W/tr_b${b}.b.json" > "$W/tr_b${b}.b.out" 2>&1 || fail "带 $b 第二跑失败"
    cmp -s "$W/tr_b${b}.jsonl" "$W/tr_b${b}.b.jsonl" || fail "带 $b 两跑执行流不是逐字节相同"
    cmp -s "$W/ev_b${b}.jsonl" "$W/ev_b${b}.b.jsonl" || fail "带 $b 两跑读事件流不是逐字节相同"
    cmp -s "$W/tr_b${b}.json"  "$W/tr_b${b}.b.json"  || fail "带 $b 两跑钉档不是逐字节相同"
  fi
  same "$W/tr_b${b}.json" "evidence/p5b65_trace_core_b${b}_pin.json" "带 $b 执行流钉档"
done

echo "== 证人（静态↔动态↔P5b64 读数↔P5b63 窗口四层交叉；全部现算复算）=="
python3 evidence/p5b65_witness.py "$W" || fail "证人层红（读数已在上面）"
echo "== 变异电池 =="
python3 evidence/p5b65_battery.py "$W" || fail "电池出现 BAD（判据没牙或期望表不合）"
echo "== 全绿 =="
