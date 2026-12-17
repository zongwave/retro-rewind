#!/bin/bash
# P129 突变电池。预期按机理写（P5b127/P5b128 教训）：
#  tbl_off1：查表基准挪一格⇒A 与 ROM 表值逐笔必错（12 笔全错）⇒ I1。
#  byte_stale：拿上一笔字节比对现场⇒L06 流相邻命令互异⇒I2(byte_mismatch)。
#  hdr_ign_d1：无视 \$d1 恒认 \$A15F，L06 实跑流 B(\$A17A)⇒I3。
#  outcome_swap：adv/hold 预测互换⇒L06 两类转移都在⇒I4。
#  frame_from_boot0：写行帧号改记 0⇒与 p5b128 件 (f,post) join 必差⇒I5（须全窗）。
set -u
D="${1:-/tmp/p129mut}"; OUT="${2:-/tmp/p129_battery.md}"
cd "$(dirname "$0")/.." || exit 1
MUTS="tbl_off1 byte_stale hdr_ign_d1 outcome_swap frame_from_boot0"
declare -A WANT=( [tbl_off1]="I1_value_law" [byte_stale]="I2_live_byte" [hdr_ign_d1]="I3_hdr_choice"
  [outcome_swap]="I4_cursor_trans" [frame_from_boot0]="I5_join_p128" )
declare -A WHY=( [tbl_off1]="坡道表基准挪一格（\$A1EF→\$A1EE）"
  [byte_stale]="现场字节拿上一笔的缓存比对"
  [hdr_ign_d1]="流头选择无视 \$d1 恒认 \$A15F（L06 实跑 \$A17A）"
  [outcome_swap]="游标转移预测 adv/hold 互换"
  [frame_from_boot0]="写行帧号记成 0（跨件 join 必差）" )
BASES="L6win L6full"
{ echo "## 正对照（无突变，必须全绿；L6full 含 I5 join）"; echo
  echo "| 窗口件 | identities_fail | join | 裁决 |"; echo "|---|---|---|---|"
  for B in $BASES; do F="$D/p5b129_b_$B.json"
    if [ ! -f "$F" ]; then echo "| $B | (缺件) | | **缺** |"; continue; fi
    read -r FAIL JOIN <<<"$(node -e "const d=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));console.log((d.identities_fail||[]).map(f=>f.id).join(' ')||'—', d.join?(d.join.ours+'/'+d.join.theirs+'/bad'+d.join.bad.length):'—')" "$F")"
    V="✅ 全绿"; [ "$FAIL" != "—" ] && V="**❌ 基线红：$FAIL**"
    echo "| \`$B\` | \`$FAIL\` | $JOIN | $V |"; done
  echo; echo "## 突变（必须红，命中任一即算捕获）"; echo
  echo "| 突变 | 灌进去的错 | 必须变红 | 实际 identities_fail | 裁决 |"; echo "|---|---|---|---|---|"
  for M in $MUTS; do F="$D/p5b129_m_$M.json"
    if [ ! -f "$F" ]; then echo "| \`$M\` | ${WHY[$M]} | \`${WANT[$M]}\` | — | **缺件** |"; continue; fi
    FAIL=$(node -e "const d=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));console.log((d.identities_fail||[]).map(f=>f.id).join(' ')||'—')" "$F")
    V="**❌ 存活（预期全没红）**"
    for W in ${WANT[$M]}; do case " $FAIL " in *" $W "*) V="✅ 捕获（$W 红）"; break;; esac; done
    echo "| \`$M\` | ${WHY[$M]} | \`${WANT[$M]}\` | \`$FAIL\` | $V |"; done; } > "$OUT"
cat "$OUT"
