#!/bin/bash
# P5b121 跑批口径：六带（窗口照抄 P5b120，同带同窗才可比）＋读侧块入口体检＋两条正对照＋三条突变反证
# 用法: bash tools/p121_run_all.sh <输出目录>
O="${1:-/tmp/p121/run}"; mkdir -p "$O"
T=tools/p121_st61_writes.js
run(){ local tag="$1"; shift; echo "### $tag $*"; node "$T" "$@" --out="$O/p121_$tag.json" > "$O/p121_$tag.log" 2>&1; echo "   rc=$? -> $O/p121_$tag.json"; }
# ── 六带（带 sha 见 evidence/p5b121_checksums.txt）
run play1      --tape=tapes/tape_play1.json      --from=0     --frames=6000
run advL4      --tape=tapes/tape_advL4.json      --from=2500  --frames=11200
run bossinj    --tape=evidence/p5b113_tape_bossinj_s3.json --from=23849 --frames=2000 --mode=idle
run 2p         --tape=tapes/tape_2p.json         --from=0     --frames=6000
run fuzz_long  --tape=tapes/tape_fuzz_long.json  --from=0     --frames=6000
run play_l12   --tape=tapes/tape_play_l12.json   --from=0     --frames=6000
# ── 口径体检：24 个读侧站点里哪些真是块入口（其余静默零计数＝假绿陷阱；installed=false＝编译段里没有＝带内不执行）
run hookcensus --tape=tapes/tape_play1.json      --from=0     --frames=6000 --allreads
# ── 正对照
run plant13    --tape=tapes/tape_play1.json      --from=0     --frames=6000 --plant=13
run force05    --tape=tapes/tape_play1.json      --from=0     --frames=6000 --force1c=05 --ldasite=105c0
run force05L4  --tape=tapes/tape_advL4.json      --from=2500  --frames=11200 --force1c=05 --ldasite=105c0
# ── 突变反证（证人必须有牙；这三条跑红＝正常口径的证人有效）
run mutblind   --tape=tapes/tape_play1.json      --from=0     --frames=6000 --mutate=blindchannel
run mutlast    --tape=tapes/tape_play1.json      --from=0     --frames=6000 --mutate=stalelast
run mutnoind   --tape=tapes/tape_play1.json      --from=0     --frames=6000 --mutate=noindirect
echo ALL DONE
