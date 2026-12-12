#!/bin/bash
NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node
WS=/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop
cd $WS
run(){ local b=$1 r=$2; $NODE tools/armcond_life.js --band $b --json /tmp/p5b51_b${b}_${r}.jsonl --pin /tmp/p5b51_pin_b${b}_${r}.json > /tmp/p5b51_b${b}_${r}.txt 2>&1; echo "band$b $r rc=$?"; }
case "$1" in
  A) run 0 r1; run 0 r2
     $NODE tools/armcond_life.js --band 0 --iv-orig --iv-slot 0 --iv-max 20 --json /tmp/p5b51_e0.jsonl > /tmp/p5b51_e0.txt 2>&1; echo "E0 rc=$?"
     $NODE tools/armcond_life.js --band 0 --iv 1 --iv-slot 0 --iv-max 20 --json /tmp/p5b51_e1.jsonl > /tmp/p5b51_e1.txt 2>&1; echo "E1 rc=$?"
     $NODE tools/armcond_life.js --band 0 --iv 0 --iv-slot 0 --iv-max 20 --json /tmp/p5b51_e2.jsonl > /tmp/p5b51_e2.txt 2>&1; echo "E2 rc=$?" ;;
  B) run 1 r1; run 1 r2 ;;
  C) run 2 r1; run 2 r2 ;;
  D) run 3 r1; run 3 r2 ;;
esac
