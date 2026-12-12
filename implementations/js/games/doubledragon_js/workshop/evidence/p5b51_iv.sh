#!/bin/bash
NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node
cd /home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop
$NODE tools/armcond_life.js --band 0 --iv-orig --iv-slot 0 --iv-i7 18 --iv-max 20 --json /tmp/p5b51_e0.jsonl > /tmp/p5b51_e0.txt 2>&1; echo "E0 rc=$?"
$NODE tools/armcond_life.js --band 0 --iv 1 --iv-slot 0 --iv-i7 18 --iv-max 20 --json /tmp/p5b51_e1.jsonl > /tmp/p5b51_e1.txt 2>&1; echo "E1 rc=$?"
$NODE tools/armcond_life.js --band 0 --iv 0 --iv-slot 0 --iv-i7 18 --iv-max 20 --json /tmp/p5b51_e2.jsonl > /tmp/p5b51_e2.txt 2>&1; echo "E2 rc=$?"
$NODE tools/armcond_life.js --band 0 --iv 1 --iv-slot 2 --iv-i7 56 --iv-max 20 --json /tmp/p5b51_e1b.jsonl > /tmp/p5b51_e1b.txt 2>&1; echo "E1b rc=$?"
