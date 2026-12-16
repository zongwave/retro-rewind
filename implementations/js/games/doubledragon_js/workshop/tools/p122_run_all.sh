#!/bin/bash
# P5b122 跑批口径：细判值 05 的装载窗口 vs 决策窗口 ＋ 细判取数的入边口径（v4：边侧真值＋跨 handler 入边复原＋七条突变）
#   （宽窗自然取证＋窄窗与 P5b120 已发表读数对撞＋正对照＋七条突变反证）
# 用法: bash tools/p122_run_all.sh <输出目录> [并行度]
#   带与窗口：窄窗照抄 P5b120（同带同窗才可比）；宽窗一律跑到带尾（带长取自各 tape 的 frames 长度）
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p122/run}"; PAR="${2:-8}"; mkdir -p "$O"
T=tools/p122_eq5_window.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; BI=evidence/p5b113_tape_bossinj_s3.json
P2=tapes/tape_2p.json; FZ=tapes/tape_fuzz_long.json; L12=tapes/tape_play_l12.json
cat > "$O/.jobs" <<JOBS
n_play1|--tape=$P1 --from=0 --frames=6000
n_advL4|--tape=$L4 --from=2500 --frames=11200
n_bossinj|--tape=$BI --from=23849 --frames=2000 --mode=idle
n_2p|--tape=$P2 --from=0 --frames=6000
n_fuzz_long|--tape=$FZ --from=0 --frames=6000
n_play_l12|--tape=$L12 --from=0 --frames=6000
w_play1|--tape=$P1 --from=0 --frames=60000
w_advL4|--tape=$L4 --from=2500 --frames=57500
w_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle
w_2p|--tape=$P2 --from=0 --frames=11000
w_fuzz_long|--tape=$FZ --from=0 --frames=20000
w_play_l12|--tape=$L12 --from=0 --frames=100000
pc_play1_force05|--tape=$P1 --from=0 --frames=6000 --force361=05 --scope=window
pc_bossinj_force05|--tape=$BI --from=23849 --frames=2000 --mode=idle --force361=05 --scope=window
mut_blindchannel|--tape=$P1 --from=0 --frames=6000 --mutate=blindchannel
mut_stalelast|--tape=$P1 --from=0 --frames=6000 --mutate=stalelast
mut_lagocc|--tape=$P1 --from=0 --frames=6000 --mutate=lagocc
mut_blindhead|--tape=$P1 --from=0 --frames=6000 --mutate=blindhead
mut_fakepred|--tape=$P1 --from=0 --frames=6000 --mutate=fakepred
mut_blindheadedge|--tape=$P1 --from=0 --frames=6000 --mutate=blindheadedge
mut_blindrti|--tape=$FZ --from=0 --frames=20000 --mutate=blindrti
JOBS
grep -v -- "--tape=" "$O/.jobs" | grep -v '^$' && { echo "作业行缺 --tape=（缺省会静默退回 play1）"; exit 1; }
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" --tag="$tag" $a --out="$O/p5b122_$tag.json" > "$O/p5b122_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
grep -v '^$' "$O/.jobs" | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
