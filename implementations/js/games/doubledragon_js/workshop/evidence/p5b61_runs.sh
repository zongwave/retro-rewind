#!/bin/bash
# P5b61 复现脚本：静态规格 → 四带动态层（两跑逐字节）→ 四带分析层（两跑逐字节）→ 变异电池。
# 每步都跟入库钉档比一次：任何一步产出与仓库里的件不同＝当场失败（不是打印一行警告继续）。
# 用法: bash evidence/p5b61_runs.sh          （全量，约 10 分钟）
#       FAST=1 bash evidence/p5b61_runs.sh  （跳过动态层两跑的第二跑，只用于本地快速自查）
set -euo pipefail
cd "$(dirname "$0")/.."
N=${NODE:-/home/ft/.nvm/versions/node/v22.23.2/bin/node}
W=${W:-/tmp/p61_run}; mkdir -p "$W"
TAPES=(tape_play1 tape_long tape_advance_p1 tape_bot9)
fail(){ echo "★FAIL: $*"; exit 1; }
same(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 不是逐字节相同"; }

echo "== 静态规格 =="
$N tools/armcond_sub_spec.js --json "$W/subspec.json" --md "$W/subspec.md" > "$W/spec.out"
same "$W/subspec.json" evidence/p5b61_subspec.json "静态规格可重复生成且与入库件一致"
same "$W/subspec.md"   evidence/p5b61_subspec.md   "静态规格 md 与入库件一致"

for b in 0 1 2 3; do
  echo "== 带 $b 动态层 =="
  $N tools/armcond_sub_probe.js --band $b --json "$W/probe$b.jsonl" --pin "$W/pin$b.json" > "$W/probe$b.out"
  if [ -z "${FAST:-}" ]; then
    $N tools/armcond_sub_probe.js --band $b --json "$W/probe$b.b.jsonl" --pin "$W/pin$b.b.json" > "$W/probe$b.b.out"
    same "$W/probe$b.jsonl" "$W/probe$b.b.jsonl" "带 $b 动态层两跑逐字节"
    same "$W/probe$b.out" "$W/probe$b.b.out" "带 $b 动态层 stdout 两跑逐字节"
  fi
  same "$W/pin$b.json" "evidence/p5b61_sub_band$b.json" "带 $b 动态层钉档与入库件一致"
  echo "== 带 $b 分析层 =="
  $N tools/armcond_sub_pred.js --band $b --jsonl "$W/probe$b.jsonl" --tape "${TAPES[$b]}" \
      --pinout "$W/pred$b.json" > "$W/pred$b.out"
  if [ -z "${FAST:-}" ]; then
    $N tools/armcond_sub_pred.js --band $b --jsonl "$W/probe$b.jsonl" --tape "${TAPES[$b]}" \
        --pinout "$W/pred$b.b.json" > "$W/pred$b.b.out"
    same "$W/pred$b.out" "$W/pred$b.b.out" "带 $b 分析层 stdout 两跑逐字节"
    same "$W/pred$b.json" "$W/pred$b.b.json" "带 $b 分析层 pinout 两跑逐字节"
  fi
  same "$W/pred$b.json" "evidence/p5b61_pred_band$b.json" "带 $b 分析层钉档与入库件一致"
  grep -q 'FAIL=\[\]' "$W/pred$b.out" || fail "带 $b 分析层 FAIL 非空（见 $W/pred$b.out）"
done

echo "== 变异电池 =="
P61_LIFE_DIR="$W" python3 evidence/p5b61_battery.py > "$W/battery.out" 2>&1 || fail "电池退出码非 0（有 BAD 档或基线输入缺失）"
same "$W/battery.out" evidence/p5b61_battery_out.txt "电池输出与入库件逐字节"
grep -q 'BAD=0' "$W/battery.out" || fail "电池里有 BAD 档"
echo "== 全部通过：静态规格／四带动态层／四带分析层／电池 =="
