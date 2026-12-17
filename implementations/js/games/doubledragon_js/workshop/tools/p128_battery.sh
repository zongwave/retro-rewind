#!/bin/bash
# P5b128 突变电池：每条突变＝往量具里灌一个人为错，必须把某条恒等式跑红；跑绿＝该判据没牙（登记为 REGISTER）。
# 预期按机理写（P5b127 教训）：
#  no_rmw_first：丢掉 RMW 的"原值写回"笔 ⇒ 同一站剩余笔顶替写回位，配对第一条 pre!=post ⇒ I8；值链不坏（I4 不该靠它）。
#  skip_absx：丢掉 f4 间址写（ff→00）而总线写照发生 ⇒ LASTVAL 停在 ff ⇒ 同帧直写值链断(I4)＋门入口现读 00!=ff(I3)。
#  value_from_post_only：pre 取成 post ⇒ 任何值变化的写都 pre!=LASTVAL ⇒ I4。
#  entry_cross_off：门入口只记 ent 不记 ok/bad ⇒ I3 的计数恒等 ent==ok+nolv 必破。
#  episodes_ignore_boot：reset 不收段也不种段 ⇒ ep(f2600→f26103) 跨过 boot@26099 ⇒ I9（窗口必须真含 26099）。
# 用法: bash tools/p128_battery.sh <目录> <输出 md>
set -u
D="${1:-/tmp/p128mut}"; OUT="${2:-/tmp/p128_battery.md}"
cd "$(dirname "$0")/.." || exit 1
MUTS="no_rmw_first skip_absx value_from_post_only entry_cross_off episodes_ignore_boot"
declare -A WANT=( [no_rmw_first]="I8_rmw_pair" [skip_absx]="I4_pre_chain I3_gate_cross"
  [value_from_post_only]="I4_pre_chain" [entry_cross_off]="I3_gate_cross" [episodes_ignore_boot]="I9_episode_not_spanning_reset" )
declare -A WHY=( [no_rmw_first]="丢掉 RMW 的第一条总线写（原值写回）"
  [skip_absx]="把变址/间址索引族的写当作没看见（写本身照发生）"
  [value_from_post_only]="写前值取成写后值"
  [entry_cross_off]="门入口读侧对照关掉（只数入口）"
  [episodes_ignore_boot]="reset 不收段、boot 不种段" )
BASES="L4win P1win L6win L6long"
{ echo "## 正对照（无突变，必须全绿）"; echo
  echo "| 窗口件 | identities_fail | 裁决 |"; echo "|---|---|---|"
  for B in $BASES; do F="$D/p5b128_b_$B.json"
    if [ ! -f "$F" ]; then echo "| $B | (缺件) | **缺** |"; continue; fi
    FAIL=$(node -e "const d=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));console.log((d.identities_fail||[]).map(f=>f.id).join(' ')||'—')" "$F")
    V="✅ 全绿"; [ "$FAIL" != "—" ] && V="**❌ 基线红：$FAIL**"
    echo "| \`$B\` | \`$FAIL\` | $V |"; done
  echo; echo "## 突变（必须红，命中任一即算捕获）"; echo
  echo "| 突变 | 灌进去的错 | 必须变红 | 实际 identities_fail | 裁决 |"; echo "|---|---|---|---|---|"
  for M in $MUTS; do F="$D/p5b128_m_$M.json"
    if [ ! -f "$F" ]; then echo "| \`$M\` | ${WHY[$M]} | \`${WANT[$M]}\` | — | **缺件** |"; continue; fi
    FAIL=$(node -e "const d=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));console.log((d.identities_fail||[]).map(f=>f.id).join(' ')||'—')" "$F")
    V="**❌ 存活（预期全没红）**"
    for W in ${WANT[$M]}; do case " $FAIL " in *" $W "*) V="✅ 捕获（$W 红）"; break;; esac; done
    echo "| \`$M\` | ${WHY[$M]} | \`${WANT[$M]}\` | \`$FAIL\` | $V |"; done; } > "$OUT"
cat "$OUT"
