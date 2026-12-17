#!/bin/bash
# P129 突变跑批。窗口依据正对照件：L06 [2600,5600) 覆盖 12 笔写(f2600..3968)＋2 次 7f 复位＋44 次重复耗尽，
# 流B(hdr=$A17A)⇒ hdr/byte/outcome/tbl 四条都在短窗内有牙齿；frame_from_boot0 需要 join⇒L06 全窗 [2600,60000)。
# 用法: bash tools/p129_mutate_all.sh <evidence目录> <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
E="${1:-/tmp/p128run2}"; O="${2:-/tmp/p129mut}"; PAR="${3:-7}"; mkdir -p "$O"
T=tools/p129_scenestream_writer.js
L6=tapes/tape_L06.json
{
echo "base_L6win|--tape=$L6 --from=2600 --frames=3000 --out=$O/p5b129_b_L6win.json"
echo "m_tbl_off1|--tape=$L6 --from=2600 --frames=3000 --mutate=tbl_off1 --out=$O/p5b129_m_tbl_off1.json"
echo "m_byte_stale|--tape=$L6 --from=2600 --frames=3000 --mutate=byte_stale --out=$O/p5b129_m_byte_stale.json"
echo "m_hdr_ign_d1|--tape=$L6 --from=2600 --frames=3000 --mutate=hdr_ign_d1 --out=$O/p5b129_m_hdr_ign_d1.json"
echo "m_outcome_swap|--tape=$L6 --from=2600 --frames=3000 --mutate=outcome_swap --out=$O/p5b129_m_outcome_swap.json"
echo "base_L6full|--tape=$L6 --from=2600 --frames=57400 --p128=$E/p5b128_w_L06.json --out=$O/p5b129_b_L6full.json"
echo "m_frame_from_boot0|--tape=$L6 --from=2600 --frames=57400 --p128=$E/p5b128_w_L06.json --mutate=frame_from_boot0 --out=$O/p5b129_m_frame_from_boot0.json"
} > "$O/.mjobs"
runjob(){ local tag="${1%%|*}"; local a="${1#*|}"; node "$T" $a > "$O/log_$tag.txt" 2>&1; echo "   rc=$? $tag"; }
export -f runjob; export T O E
grep -v '^$' "$O/.mjobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo MUT ALL DONE
