#!/bin/bash
# P5b127 突变电池：每条突变＝往量具里灌一个人为错，必须把某条恒等式跑红；跑绿＝该判据没牙（登记为 REGISTER）。
# 用法: bash tools/p127_battery.sh <放 m_<mut>.json 的目录> <输出 md>
set -u
D="${1:-/tmp/p127run}"; OUT="${2:-/tmp/p127_battery.md}"
cd "$(dirname "$0")/.." || exit 1
MUTS="pred_no379 tbl_off1 exit_swap caller_fixed no_preempt_split pred_ge17_as_c1 span_logical"
# 期望可写多个（空格分隔＝任一命中即算捕获）
declare -A WANT=( [pred_no379]="I3_pred_seq" [tbl_off1]="I8_write_values" [exit_swap]="I4_exit_vs_obs"
  [caller_fixed]="I5_caller_attr" [no_preempt_split]="I15_fake_pairing" [pred_ge17_as_c1]="I3_pred_seq"
  [span_logical]="I18_jsr_reentry I19_enter_other_accounted I6_branch_legs" )
# ★首跑预期写错一处（不是突变逃逸）：span_logical 实际红的是 I6/I18/I19。
#   I16 只比"入口地址的退休笔数 == 入口挂钩笔数"，chimera 的异 bank 退休落进 span 时落在别的地址上，
#   I16 本来就不该为它红——预期按机理改成 I18/I19/I6（任一命中即算捕获），账本"突变电池"一节照登。
declare -A WHY=( [pred_no379]="预测器漏掉「v==\$0379 早退」这一判"
  [tbl_off1]="查表下标错一格（\$8558/\$855B 偏移）"
  [exit_swap]="两出口计数互换（SEC/CLC 串用）"
  [caller_fixed]="caller 归属写死成第一站（忽略栈/退休前驱）"
  [no_preempt_split]="抢占假退休混进真退休（p5b126 同型洞）→ 假笔流消失而中断计数照走"
  [pred_ge17_as_c1]="把 v>=\$17 预测成 C=1"
  [span_logical]="span 判定退回逻辑址（对 chimera 失明）" )
{ echo "| 突变 | 灌进去的错 | 件 | 必须变红 | 实际 identities_fail | 裁决 |"
  echo "|---|---|---|---|---|---|"
  for M in $MUTS; do
    F="$D/p5b127_m_$M.json"
    if [ ! -f "$F" ]; then echo "| \`$M\` | ${WHY[$M]} | (缺件) | \`${WANT[$M]}\` | — | **缺** |"; continue; fi
    FAIL=$(node -e "const d=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));console.log((d.identities_fail||[]).map(f=>f.id).join(' ')||'—')" "$F")
    V="**❌ 存活（预期全没红）**"
    for W in ${WANT[$M]}; do case " $FAIL " in *" $W "*) V="✅ 捕获（$W 红）"; break;; esac; done
    echo "| \`$M\` | ${WHY[$M]} | \`$(basename "$F")\` | \`${WANT[$M]}\` | \`$FAIL\` | $V |"
  done; } > "$OUT"
cat "$OUT"
