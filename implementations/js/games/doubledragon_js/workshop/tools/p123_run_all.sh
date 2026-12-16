#!/bin/bash
# P5b123 跑批：$0359,x 装载链＋$03AD/$03AE 成组写读数（六带＋三突变）。零规则。
# 用法: bash tools/p123_run_all.sh <输出目录> [并行度]
cd "$(dirname "$0")/.." || exit 1
O="${1:-/tmp/p123/run}"; PAR="${2:-8}"; mkdir -p "$O"
T=tools/p123_st59_writes.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; BI=evidence/p5b113_tape_bossinj_s3.json
P2=tapes/tape_2p.json; FZ=tapes/tape_fuzz_long.json; L12=tapes/tape_play_l12.json
# bossinj 窗口对齐 P5b122：from=23849 起，注入前 poke（f5800+）不得在 from=0 时提前施加。
# ★作业行内禁止出现 # ——第 25 行 sed "s/#.*//" 会从井号处截断整行（P5b123 曾因此吞掉 --out）。
cat > "$O/.jobs" <<JOBS
b_play1|--tape=$P1 --from=0 --frames=60000 --cap=2000 --events=30000 --out=$O/p5b123_b_play1.json
b_advL4|--tape=$L4 --from=0 --frames=60000 --cap=2000 --events=30000 --out=$O/p5b123_b_advL4.json
b_bossinj|--tape=$BI --from=23849 --frames=36151 --mode=idle --cap=2000 --events=30000 --out=$O/p5b123_b_bossinj.json
b_2p|--tape=$P2 --from=0 --frames=11000 --cap=2000 --events=30000 --out=$O/p5b123_b_2p.json
b_fuzz_long|--tape=$FZ --from=0 --frames=20000 --cap=2000 --events=30000 --out=$O/p5b123_b_fuzz_long.json
b_play_l12|--tape=$L12 --from=0 --frames=100000 --cap=2000 --events=30000 --out=$O/p5b123_b_play_l12.json
m_blindchannel|--tape=$P1 --from=0 --frames=6000 --mutate=blindchannel --out=$O/p5b123_m_blindchannel.json
m_stalelast|--tape=$P1 --from=0 --frames=6000 --mutate=stalelast --out=$O/p5b123_m_stalelast.json
m_noindirect|--tape=$P1 --from=0 --frames=6000 --mutate=noindirect --out=$O/p5b123_m_noindirect.json
JOBS
grep -v -- "--tape=" "$O/.jobs" | grep -v '^$' && { echo "作业行缺 --tape="; exit 1; }
runjob(){ local tag="${1%%|*}"; local a="${1#*|}";
  node "$T" $a > "$O/p5b123_$tag.log" 2>&1
  echo "   rc=$? $tag"; }
export -f runjob; export T O
sed "s/#.*//" "$O/.jobs" | grep -v '^$' | xargs -d '\n' -P "$PAR" -I{} bash -c 'runjob "$@"' _ {}
echo ALL DONE
