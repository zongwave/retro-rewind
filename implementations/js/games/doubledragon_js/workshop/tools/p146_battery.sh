#!/usr/bin/env bash
# P5b146 电池：对分析器输入副本做突变，验证每条判据有牙（红如单）＋绿控不误伤。
set -u
cd "$(dirname "$0")/.."
RUN=${RUN:-/tmp/p146/run}; TMP=$(mktemp -d /tmp/p146bat.XXXX); E=evidence/p5b146_expect.json
cell(){ local name="$1" kind="$2" band="$3" src="$4"; shift 4
  local out="$TMP/$name.jsonl"; cp "$src" "$out"
  if [ "$band" = "advL4" ]; then extra2="--cross $RUN/p146_l12.jsonl"; export P146_WIN=9784-10037;
  else extra2="--cross $RUN/p146_advL4.jsonl"; unset P146_WIN; fi
  node tools/p146_bat_mut.js "$kind" "$out"
  local res; res=$(node tools/p146_summarize.js "$out" --expect "$E" --band "$band" $extra2 2>&1); local rc=$?
  local unexp; unexp=$(grep -c "^FAIL" <<<"$res")
  if [ "$#" -eq 0 ]; then
    [ $rc -eq 0 ] && echo "GREEN-OK  $name" || { echo "BAD  $name 绿控被红"; echo "$res"|grep FAIL; }
    return; fi
  local ok=1 miss=""
  for want in "$@"; do grep -q "$want" <<<"$res" || { ok=0; miss="$miss[$want]"; }; done
  if [ $ok -eq 1 ] && [ "$unexp" -eq "$#" ]; then echo "CAUGHT  $name（$# 红如单）"
  else echo "BAD  $name 缺=$miss 红数=$unexp/$#"; echo "$res"|grep FAIL; fi
}
cell BASE-l12    none   l12    $RUN/p146_l12.jsonl
cell BASE-advL4  none   advL4  $RUN/p146_advL4.jsonl
cell M1-drop-site   drop-spin-site    l12 $RUN/p146_l12.jsonl "FAIL C1 spin 入口" "FAIL C1 LD 双 spin" "FAIL C4 上下文 cmd" "FAIL C5 窗内类型直方" "FAIL C6 跨带 spin 归属"
cell M2-spin-f16    spin-f16          l12 $RUN/p146_l12.jsonl "FAIL C1 spin 站" "FAIL C1 spin 入口" "FAIL C6 跨带 fcdIn"
cell M3-site-cmd    site-cmd          l12 $RUN/p146_l12.jsonl "FAIL C1 归属#" "FAIL C4 上下文 cmd" "FAIL C6 跨带 spin 归属"
cell M4-ld-ret      ld-ret-bogus      l12 $RUN/p146_l12.jsonl "FAIL C2 ld20 ret" "FAIL C2 ld20#" "FAIL C6 跨带 LD"
cell M5-ld-prev     ld-prev-bogus     l12 $RUN/p146_l12.jsonl "FAIL C2 ld20 prev" "FAIL C2 ld20#" "FAIL C6 跨带 LD"
cell M6-tail-prev   fcdout-prev-bogus l12 $RUN/p146_l12.jsonl "FAIL C3 fcdOut prev" "FAIL C3 fcdOut#" "FAIL C6 跨带 等待尾入口"
cell M7-tail-fall   fcdout-fall       l12 $RUN/p146_l12.jsonl "FAIL C0 fcdOut fall" "FAIL C3 直呼恒等" "FAIL C3 fcdOut#" "FAIL C6 跨带 等待尾入口"
cell M8-inject-nmi  inject-nmiin      l12 $RUN/p146_l12.jsonl "FAIL C0 nmiIn" "FAIL C5 窗内类型直方"
cell M9-wcur        wcur-val          l12 $RUN/p146_l12.jsonl "FAIL C4 wCur (a,v)"
cell M10-wcmd       wcmd-val          l12 $RUN/p146_l12.jsonl "FAIL C4 wCmd"
cell M11-tail-count tail-count        l12 $RUN/p146_l12.jsonl "FAIL C3 直呼恒等" "FAIL C3 等待尾直呼行数" "FAIL C4 上下文 cmd" "FAIL C5 窗内类型直方" "FAIL C6 跨带 等待尾直呼"
cell M12-site-cmd-cross site-cmd      advL4 $RUN/p146_advL4.jsonl "FAIL C1 归属#" "FAIL C4 上下文 cmd" "FAIL C6 跨带 spin 归属"
cell G1-green-unconsumed green-unconsumed l12 $RUN/p146_l12.jsonl
rm -f "$TMP"/*; rmdir "$TMP"
