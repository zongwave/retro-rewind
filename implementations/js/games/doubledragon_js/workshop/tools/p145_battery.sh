#!/usr/bin/env bash
# P5b145 电池：对分析器输入副本做突变，验证每条判据有牙（红如单）＋绿控不误伤。
set -u
cd "$(dirname "$0")/.."
RUN=${RUN:-/tmp/p145/run}; TMP=$(mktemp -d /tmp/p145bat.XXXX); E=evidence/p5b145_expect.json
cell(){ local name="$1" kind="$2" band="$3" src="$4"; shift 4
  local out="$TMP/$name.jsonl"; cp "$src" "$out"
  local extra=""
  if [ "$band" = "advL4" ]; then extra2="--cross $RUN/p145_l12.jsonl"; export P145_WIN=9784-10037; else extra2="--cross $RUN/p145_advL4.jsonl"; unset P145_WIN; fi
  node tools/p145_bat_mut.js "$kind" "$out"
  local res; res=$(node tools/p145_summarize.js "$out" --expect "$E" --band "$band" $extra2 2>&1); local rc=$?
  local unexp; unexp=$(grep -c "^FAIL" <<<"$res")
  if [ "$#" -eq 0 ]; then
    [ $rc -eq 0 ] && echo "GREEN-OK  $name" || { echo "BAD  $name 绿控被红"; echo "$res"|grep FAIL; }
    return; fi
  local ok=1 miss=""
  for want in "$@"; do grep -q "$want" <<<"$res" || { ok=0; miss="$miss[$want]"; }; done
  if [ $ok -eq 1 ] && [ "$unexp" -eq "$#" ]; then echo "CAUGHT  $name（$# 红如单）"
  else echo "BAD  $name 缺=$miss 红数=$unexp/$#"; echo "$res"|grep FAIL; fi
}
cell BASE-l12    none   l12    $RUN/p145_l12.jsonl
cell BASE-advL4  none   advL4  $RUN/p145_advL4.jsonl
cell M1-pulled    pulled-off     l12 $RUN/p145_l12.jsonl "FAIL C1 spin#3" "FAIL C8 跨带 quickRts"
cell M2-drop-fcdin drop-fcdin    l12 $RUN/p145_l12.jsonl "FAIL C1 配对数" "FAIL C7 类型直方" "FAIL C8 跨带 fcdIn"
cell M3-wec       wec-val        l12 $RUN/p145_l12.jsonl "FAIL C3 wEc 直方" "FAIL C8 跨带 wEc"
cell M4-pqec      pq-ec          l12 $RUN/p145_l12.jsonl "FAIL C2 pQuick 违例" "FAIL C8 跨带 pQuick"
cell M5-nmion     drop-nmion     l12 $RUN/p145_l12.jsonl "FAIL C4 nmiOn 漂移" "FAIL C7 类型直方" "FAIL C8 跨带 nmiOn"
cell M6-fcdout-bogus fcdout-bogus l12 $RUN/p145_l12.jsonl "FAIL C5 fcdOut prev 漂移" "FAIL C5 fcdOut 名册外" "FAIL C8 跨带 fcdOut"
cell M7-fcdout-fce1  fcdout-fce1  l12 $RUN/p145_l12.jsonl "FAIL C0 fcdOut fce1" "FAIL C5 fcdOut prev 漂移" "FAIL C5 fcdOut 名册外" "FAIL C8 跨带 fcdOut"
cell M8-inject-nmiin inject-nmiin l12 $RUN/p145_l12.jsonl "FAIL C0 nmiIn" "FAIL C7 类型直方"
cell M9-pb7c      pb7c-prev      l12 $RUN/p145_l12.jsonl "FAIL C2 pB7c 有"
cell M10-wec-cross wec-val       advL4 $RUN/p145_advL4.jsonl "FAIL C3 wEc 直方" "FAIL C8 跨带 wEc"
cell G1-green-unconsumed green-unconsumed l12 $RUN/p145_l12.jsonl
rm -rf "$TMP"
