#!/usr/bin/env bash
# P5b142 电池：分析器证人的红/绿名单。输入＝入库切片 evidence/p5b142_slice_l12_11win.jsonl
# （l12 f∈[9000,9500)：$c1 装载站写 4→17 → 链饥饿窗 → 3 例 d2 → 写回解冻），expect＝p5b142_expect_slice.json。
# 红格＝突变后 --expect 必须失败（证人真咬）；绿格＝只动不被消费的字段，必须照旧通过。
set -u
cd "$(dirname "$0")/.."
IN="l12win=evidence/p5b142_slice_l12_11win.jsonl"
EXP=evidence/p5b142_expect_slice.json
cell(){ local name="$1" want="$2" mut="$3" got=0
  if [ -n "$mut" ]; then
    node tools/p142_summarize.js --in "$IN" --expect "$EXP" --mutate "$mut" --json /tmp/p142_batt.json >/dev/null 2>&1; got=$?
  else
    node tools/p142_summarize.js --in "$IN" --expect "$EXP" --json /tmp/p142_batt.json >/dev/null 2>&1; got=$?
  fi
  local verdict="PASS"
  [ "$want" = red ] && [ "$got" -eq 0 ] && verdict="FAIL(该红未红)"
  [ "$want" = green ] && [ "$got" -ne 0 ] && verdict="FAIL(该绿未红即误伤)"
  echo "| $name | $want | $got | $verdict |"
}
echo "| 格子 | 期望 | rc | 判定 |"
echo "|---|---|---|---|"
cell "BASE（无突变）" green ""
cell "drop_gate2（删全部 gate2 行）" red "drop_gate2"
cell "c1_plain（首条 gate2 gc1→\$02）" red "c1_plain"
cell "ring_skew（同(f,lap) ring gc1+1）" red "ring_skew"
cell "w_ph_unlisted（首个 W3e ph 挪出候选）" red "w_ph_unlisted"
cell "绿控 g_a04a5（gate2 g04a5+1，不消费）" green "g_a04a5"
cell "绿控 g_scan_d0（ring g0643+1，不消费）" green "g_scan_d0"
