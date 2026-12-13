#!/bin/bash
# P5b64 复现脚本：读形态名册（core/adj 两档）→ 读站级捕获（core 四带发布窗各两跑逐字节；
# adj 两档单跑，只作区间口径＋第 8 槽窗口证人）→ 证人层 → 变异电池。
# 每步产出都跟入库钉档比：不同＝当场失败，不打印警告继续。
# 首次建档：GEN=1 bash evidence/p5b64_runs.sh（把产物写进 evidence/）
# 交付验收：bash evidence/p5b64_runs.sh（与入库件逐字节比对；全绿才算交付，交付日志取这一跑）
# 用法: bash evidence/p5b64_runs.sh          （全量，约 17 分钟）
#       FAST=1 bash evidence/p5b64_runs.sh   （跳过"两跑"的第二跑，仅本地快速自查）
set -euo pipefail
cd "$(dirname "$0")/.."
N=${NODE:-/home/ft/.nvm/versions/node/v22.23.2/bin/node}
W=${W:-/tmp/p64_run}; mkdir -p "$W"
fail(){ echo "★FAIL: $*"; exit 1; }
same(){ if [ -n "${GEN:-}" ]; then cp "$1" "$2"; echo "  GEN→ $2"; else cmp -s "$1" "$2" || fail "$3：$1 与 $2 不是逐字节相同"; fi; }
rdline(){ grep -h '^READS ' "$1" || fail "$1 里没有 READS 读数行（交付日志的读者是人）"; }
run_rd(){ # $1=tag $2=band $3=rosterfile $4=写侧窗口钉档 其余=附加参数
  local t=$1 b=$2 r=$3 w=$4; shift 4
  $N tools/r446_reads.js --band "$b" --roster "$r" --wpin "$w" "$@" --jsonl "$W/$t.jsonl" --pin "$W/$t.json" > "$W/$t.out" 2>&1 \
    || fail "读站捕获 $t 跑失败：$(tail -3 "$W/$t.out" | tr '\n' ' ')"
  rdline "$W/$t.out"; }

echo "== 静态层：读形态名册（对齐行走＋bank 归属；tools/r446_static.js）=="
for spec in "core 0x446 0x44c" "adj 0x446 0x44f"; do
  set -- $spec
  $N tools/r446_static.js --lo $2 --hi $3 --json "$W/r446_static_$1.json" --md "$W/r446_static_$1.md" > "$W/r446_static_$1.out" \
    || fail "静态名册 $1 档跑失败"
  sed -n '1,2p' "$W/r446_static_$1.out"
  same "$W/r446_static_$1.json" "evidence/p5b64_r446_static_$1.json" "静态名册 $1 档钉档"
  same "$W/r446_static_$1.md"   "evidence/p5b64_r446_static_$1.md"   "静态名册 $1 档表（人读）"
done

echo "== 读站级捕获：core 档（四带发布窗；区间由名册 range 决定）=="
for b in 0 1 2 3; do
  run_rd "rd_core$b" $b "$W/r446_static_core.json" "evidence/p5b63_ledger_core_b${b}_pin.json"
  if [ -z "${FAST:-}" ]; then
    run_rd "rd_core$b.b" $b "$W/r446_static_core.json" "evidence/p5b63_ledger_core_b${b}_pin.json"
    cmp -s "$W/rd_core$b.jsonl" "$W/rd_core$b.b.jsonl" || fail "core 带 $b 两跑读事件流不是逐字节相同"
  fi
  same "$W/rd_core$b.json" "evidence/p5b64_reads_core_b${b}_pin.json" "core 带 $b 读站钉档"
done

echo "== adj 档（0x446..0x44f 邻域加宽）：带 2/带 3（含 P5b63 记在 $044d 第 8 槽的置位窗口）=="
run_rd rd_adj2 2 "$W/r446_static_adj.json" "evidence/p5b63_ledger_adj_b2_pin.json"
run_rd rd_adj3 3 "$W/r446_static_adj.json" "evidence/p5b63_ledger_adj_b3_pin.json"
same "$W/rd_adj2.json" evidence/p5b64_reads_adj_b2_pin.json "adj 带 2 读站钉档"
same "$W/rd_adj3.json" evidence/p5b64_reads_adj_b3_pin.json "adj 带 3 读站钉档"

echo "== 证人（A 档名↔区间↔名册／B 跨仪器等值 P5b63 readsByRoot／C 事件流现算／D 守卫站账／E 窗口重叠现算＋窗口字段等值／F 位侧总账＋槽轴覆盖反证／G 越界读手／H 复位口径）=="
python3 evidence/p5b64_witness.py "$W" || fail "证人层红（读数已在上面）"
echo "== 变异电池 =="
python3 evidence/p5b64_battery.py "$W" || fail "电池出现 BAD（判据没牙或期望表不合）"
echo "== 全绿 =="
