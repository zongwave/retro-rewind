#!/bin/bash
# P5b127 突变＋干预带跑批。零规则：只读数，不改机器语义。
# 用法: bash tools/p127_mutate_all.sh <输出目录> [并行度]
# 输出件名与 evidence/ 入库件一一对应（p5b127_b_* 正对照／p5b127_m_* 突变），跑完可直接对表。
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p127mut}"; PAR="${2:-6}"; mkdir -p "$O"
T=tools/p127_mode_gate_carry.js
P1=tapes/tape_play1.json; L6=tapes/tape_L06.json
{
echo "base_m6|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --out=$O/p5b127_b_m6.json"
echo "base_armA|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=4 --force379=ff --out=$O/p5b127_b_armA.json"
echo "base_armB|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=13 --force379=ff --out=$O/p5b127_b_armB.json"
echo "base_eq379|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=4 --force379=4 --out=$O/p5b127_b_eq379.json"
echo "base_L06win|--tape=$L6 --from=2600 --frames=3000 --out=$O/p5b127_b_L06win.json"
echo "base_eq379B|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=13 --force379=13 --out=$O/p5b127_b_eq379B.json"
echo "m_pred_no379|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=4 --force379=4 --mutate=pred_no379 --out=$O/p5b127_m_pred_no379.json"
echo "m_tbl_off1|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=4 --force379=ff --mutate=tbl_off1 --out=$O/p5b127_m_tbl_off1.json"
echo "m_exit_swap|--tape=$P1 --from=2000 --frames=3000 --forcemode=6 --forcestate=4 --force379=ff --mutate=exit_swap --out=$O/p5b127_m_exit_swap.json"
echo "m_caller_fixed|--tape=$L6 --from=2600 --frames=3000 --mutate=caller_fixed --out=$O/p5b127_m_caller_fixed.json"
echo "m_no_preempt_split|--tape=$L6 --from=2600 --frames=3000 --mutate=no_preempt_split --out=$O/p5b127_m_no_preempt_split.json"
echo "m_pred_ge17_as_c1|--tape=$L6 --from=2600 --frames=3000 --mutate=pred_ge17_as_c1 --out=$O/p5b127_m_pred_ge17_as_c1.json"
echo "m_span_logical|--tape=$L6 --from=2600 --frames=3000 --mutate=span_logical --out=$O/p5b127_m_span_logical.json"
} > "$O/.mjobs"
runjob(){ local tag="${1%%|*}"; local a="${1#*|}"; node "$T" $a > "$O/log_$tag.txt" 2>&1; echo "   rc=$? $tag"; }
export -f runjob; export T O
sed -e '/^#/d' -e '/^$/d' "$O/.mjobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo MUT ALL DONE
