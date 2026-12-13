#!/bin/bash
# P5b63 复现脚本：三档静态名册 → 写侧台账＋读侧对照（core 四带发布窗＋带 0 放宽窗，各两跑逐字节；
# adj/edge 两档单跑，只作区间口径证人——事件流的逐字节重复性由 core 档两跑代表，加宽档不产新统计）
# → 四类证人 → 变异电池。每步产出都跟入库钉档比：不同＝当场失败，不打印警告继续。
# 首次建档：GEN=1 bash evidence/p5b63_runs.sh（把产物写进 evidence/）
# 交付验收：bash evidence/p5b63_runs.sh（与入库件逐字节比对；全绿才算交付，交付日志取这一跑）
# 用法: bash evidence/p5b63_runs.sh          （全量，约 16 分钟）
#       FAST=1 bash evidence/p5b63_runs.sh   （跳过"两跑"的第二跑，仅本地快速自查）
set -euo pipefail
cd "$(dirname "$0")/.."
N=${NODE:-/home/ft/.nvm/versions/node/v22.23.2/bin/node}
W=${W:-/tmp/p63_run}; mkdir -p "$W"
fail(){ echo "★FAIL: $*"; exit 1; }
same(){ if [ -n "${GEN:-}" ]; then cp "$1" "$2"; echo "  GEN→ $2"; else cmp -s "$1" "$2" || fail "$3：$1 与 $2 不是逐字节相同"; fi; }
ledline(){ grep -h '^LEDGER ' "$1" || fail "$1 里没有 LEDGER 读数行（交付日志的读者是人）"; }
run_led(){ # $1=tag $2=band $3=rosterfile 其余=附加参数
  local t=$1 b=$2 r=$3; shift 3
  $N tools/w446_ledger.js --band "$b" --roster "$r" "$@" --jsonl "$W/$t.jsonl" --pin "$W/$t.json" > "$W/$t.out" 2>&1 \
    || fail "台账 $t 跑失败：$(tail -3 "$W/$t.out" | tr '\n' ' ')"
  ledline "$W/$t.out"; }

echo "== 静态名册（对齐行走＋bank 归属；tools/w446_static.js）=="
for spec in "core 0x446 0x44c" "adj 0x446 0x44f" "edge 0x446 0x458"; do
  set -- $spec
  $N tools/w446_static.js --lo $2 --hi $3 --json "$W/w446_static_$1.json" --md "$W/w446_static_$1.md" > "$W/w446_static_$1.out" \
    || fail "静态名册 $1 档跑失败"
  sed -n '1,2p' "$W/w446_static_$1.out"
  same "$W/w446_static_$1.json" "evidence/p5b63_w446_static_$1.json" "静态名册 $1 档钉档"
  same "$W/w446_static_$1.md"   "evidence/p5b63_w446_static_$1.md"   "静态名册 $1 档表（人读）"
done

echo "== 写侧台账＋读侧对照：core 档（四带发布窗）=="
for b in 0 1 2 3; do
  run_led "led_core$b" $b "$W/w446_static_core.json"
  if [ -z "${FAST:-}" ]; then
    run_led "led_core$b.b" $b "$W/w446_static_core.json"
    cmp -s "$W/led_core$b.jsonl" "$W/led_core$b.b.jsonl" || fail "core 带 $b 两跑事件流不是逐字节相同"
  fi
  same "$W/led_core$b.json" "evidence/p5b63_ledger_core_b${b}_pin.json" "core 带 $b 台账钉档"
done
echo "== core 档 带 0 放宽窗（机器仍从 f=0 冷启动，观测窗从 f=0 起）=="
run_led led_core0wide 0 "$W/w446_static_core.json" --from 0
if [ -z "${FAST:-}" ]; then
  run_led led_core0wide.b 0 "$W/w446_static_core.json" --from 0
  cmp -s "$W/led_core0wide.jsonl" "$W/led_core0wide.b.jsonl" || fail "core 带 0 放宽窗两跑事件流不是逐字节相同"
fi
same "$W/led_core0wide.json" evidence/p5b63_ledger_core_b0wide_pin.json "core 带 0 放宽窗钉档"

echo "== adj 档（0x446..0x44f 邻域加宽）与 edge 档（0x446..0x458）=="
run_led led_adj0wide 0 "$W/w446_static_adj.json" --from 0 --lo 0x446 --hi 0x44f
run_led led_adj2 2 "$W/w446_static_adj.json" --lo 0x446 --hi 0x44f
run_led led_adj3 3 "$W/w446_static_adj.json" --lo 0x446 --hi 0x44f
run_led led_edge0wide 0 "$W/w446_static_edge.json" --from 0 --lo 0x446 --hi 0x458
same "$W/led_adj0wide.json" evidence/p5b63_ledger_adj_b0wide_pin.json "adj 带 0 放宽窗钉档"
same "$W/led_adj2.json" evidence/p5b63_ledger_adj_b2_pin.json "adj 带 2 台账钉档"
same "$W/led_adj3.json" evidence/p5b63_ledger_adj_b3_pin.json "adj 带 3 台账钉档"
same "$W/led_edge0wide.json" evidence/p5b63_ledger_edge_b0wide_pin.json "edge 带 0 放宽窗钉档"

echo "== 证人（A 档名↔区间／B 读侧等值已发表件／C 归属现算／D 清账恒等＋窗口清单／E 窗口-读侧重叠＋lo/mid／F 区间单调／G 置位的区间归属／H 复位口径／I 两窗对照／J 边界外非空／K 读侧槽轴覆盖）=="
python3 evidence/p5b63_witness.py "$W" || fail "证人层红（读数已在上面）"
echo "== 变异电池 =="
python3 evidence/p5b63_battery.py "$W" || fail "电池出现 BAD（判据没牙或期望表不合）"
echo "== 全绿 =="
