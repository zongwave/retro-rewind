#!/bin/bash
NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node
WS=/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop
cd $WS
run(){ local b=$1 r=$2; $NODE tools/bit43_life.js --band $b --json /tmp/p5b52_b${b}_${r}.jsonl --pin /tmp/p5b52_pin_b${b}_${r}.json > /tmp/p5b52_b${b}_${r}.txt 2>&1; echo "band$b $r rc=$?" >> /tmp/p5b52_status.txt; }
iv(){ local tag=$1; shift; $NODE tools/bit43_life.js --band 0 "$@" --json /tmp/p5b52_$tag.jsonl > /tmp/p5b52_$tag.txt 2>&1; echo "$tag rc=$?" >> /tmp/p5b52_status.txt; }
case "$1" in
 b0) run 0 r1;; b1) run 1 r1;; b2) run 2 r1;; b3) run 3 r1;; b0r2) run 0 r2;;
 b1r2) run 1 r2;; b2r2) run 2 r2;; b3r2) run 3 r2;;
 e5) iv e5 --iv 1 --iv-site 0x181ca --iv-slot 0 --iv-max 1;;
 e6) iv e6 --iv-orig --iv-site 0x181ca --iv-slot 0 --iv-max 1;;
 e0) iv e0 --iv-orig --iv-site 0x0a02a --iv-slot 0 --iv-max 20;;
 e1) iv e1 --iv 0 --iv-site 0x0a02a --iv-slot 0 --iv-max 20;;
 e2) iv e2 --iv 1 --iv-site 0x0a02a --iv-slot 0 --iv-max 20;;
 e3) iv e3 --iv 1 --iv-site 0x1322d --iv-slot 2 --iv-max 20;;
 e4) iv e4 --iv-orig --iv-site 0x1322d --iv-slot 2 --iv-max 20;;
esac
