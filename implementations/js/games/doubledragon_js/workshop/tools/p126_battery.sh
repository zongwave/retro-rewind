#!/bin/bash
# P5b126 突变电池：每条突变＝往量具里灌一个人为错，必须把某条判据跑红；跑绿＝该判据没牙。
# 用法: bash tools/p126_battery.sh <含 mut_<名>.json 的目录> <输出 md>
set -u
D="${1:-/tmp/p126run}"; OUT="${2:-/tmp/p126_battery.md}"
cd "$(dirname "$0")/.." || exit 1
declare -A WANT=( [nointwrap]="R2_true_bypass_fuzz_long" [hookalways]="N_no_head_fuzz_long" \
  [pairall]="B_base_fuzz_long" [routrename]="H_rout_fuzz_long" [intlogical]="B_base_play1" )
# 每条突变跑在哪条带上（intlogical 只能跑 play1：只有那里有"逻辑 $8332／异 bank"的中断样本）
declare -A BAND=( [nointwrap]=fuzz_long [hookalways]=fuzz_long [pairall]=fuzz_long \
  [routrename]=fuzz_long [intlogical]=play1 )
{ echo "| 突变 | 灌进去的错 | 带 | 必须变红 | 实际 checks_fail | 裁决 |"
  echo "|---|---|---|---|---|---|"
  declare -A WHY=( [nointwrap]="不包 interruptSequence（抢占笔没人名分）"
    [hookalways]="细判挂钩假装总是命中"
    [pairall]="配对口径改成『全部中断次数』"
    [routrename]="head_other 例程名换成假名"
    [intlogical]="中断计数退回只看逻辑址 \$8332（v3 之前的口径）" )
  for M in nointwrap hookalways pairall routrename intlogical; do
    T=$(mktemp -d); [ -f "$D/mut_$M.json" ] || { echo "| \`$M\` | ${WHY[$M]} | ${BAND[$M]} | \`${WANT[$M]}\` | (缺件) | **缺** |"; continue; }
    cp "$D/mut_$M.json" "$T/p5b126_b_${BAND[$M]}.json"
    node tools/p126_summarize.js --dir="$T" --out="$T/runs.json" > "$T/sum.out" 2>&1
    FAIL=$(node -e 'const d=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));console.log(d.checks_fail.join(" ")||"—")' "$T/runs.json")
    case " $FAIL " in *" ${WANT[$M]} "*) V="✅ 捕获";; *) V="**❌ 存活（该判据没牙）**";; esac
    echo "| \`$M\` | ${WHY[$M]} | \`${BAND[$M]}\` | \`${WANT[$M]}\` | \`$FAIL\` | $V |"
    rm -rf "$T"
  done; } > "$OUT"
cat "$OUT"
