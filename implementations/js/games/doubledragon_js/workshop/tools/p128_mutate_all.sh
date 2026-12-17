#!/bin/bash
# P5b128 突变跑批。零规则：只读数，不改机器语义。窗口选取依据（正对照件现算，见 p5b128_mode_writer_ledger.md）：
#  advL4 [6300,450]：f6353/f6670 两次 inc $0422（每次两条总线写：原值写回＋终值）；
#  play1 [0,6000]  ：f4 间址写 ph$1fd7b（ff→00）＋同帧 main_init 直写；
#  L06  [2600,3000]：门入口带（首跑教训：reset@26099=两万六千九十九，不在 [2600,5600)——窗口算错过一次，
#    reset 用例改用 L06 [2600,23600]：$0379 段 f2600 开→reset@26099 收→boot 种→f26103 收）。
# 用法: bash tools/p128_mutate_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p128mut}"; PAR="${2:-7}"; mkdir -p "$O"
T=tools/p128_mode_writer.js
L4=tapes/tape_advL4.json; P1=tapes/tape_play1.json; L6=tapes/tape_L06.json
{
echo "base_L4win|--tape=$L4 --from=6300 --frames=450 --out=$O/p5b128_b_L4win.json"
echo "base_P1win|--tape=$P1 --from=0 --frames=6000 --out=$O/p5b128_b_P1win.json"
echo "base_L6win|--tape=$L6 --from=2600 --frames=3000 --out=$O/p5b128_b_L6win.json"
echo "base_L6long|--tape=$L6 --from=2600 --frames=23600 --out=$O/p5b128_b_L6long.json"
echo "m_no_rmw_first|--tape=$L4 --from=6300 --frames=450 --mutate=no_rmw_first --out=$O/p5b128_m_no_rmw_first.json"
echo "m_skip_absx|--tape=$P1 --from=0 --frames=6000 --mutate=skip_absx --out=$O/p5b128_m_skip_absx.json"
echo "m_value_from_post_only|--tape=$L4 --from=6300 --frames=450 --mutate=value_from_post_only --out=$O/p5b128_m_value_from_post_only.json"
echo "m_entry_cross_off|--tape=$L6 --from=2600 --frames=3000 --mutate=entry_cross_off --out=$O/p5b128_m_entry_cross_off.json"
echo "m_episodes_ignore_boot|--tape=$L6 --from=2600 --frames=23600 --mutate=episodes_ignore_boot --out=$O/p5b128_m_episodes_ignore_boot.json"
} > "$O/.mjobs"
runjob(){ local tag="${1%%|*}"; local a="${1#*|}"; node "$T" $a > "$O/log_$tag.txt" 2>&1; echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.mjobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo MUT ALL DONE
