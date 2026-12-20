#!/usr/bin/env bash
# P5b143 电池：对分析器输入副本做突变，验证每条判据有牙（红如单）＋绿控不误伤。
# 口径：NotNeeded≠放行——期望红的格必须出现全部对应 FAIL 行；出现名单外 FAIL 记 BAD。
set -u
cd "$(dirname "$0")/.."
RUN=/tmp/p143/run; TMP=$(mktemp -d /tmp/p143bat.XXXX); E=evidence/p5b143_expect.json
cell(){ local name="$1" kind="$2" band="$3" src="$4"; shift 4
  local out="$TMP/$name.jsonl"; cp "$src" "$out"
  node tools/p143_bat_mut.js "$kind" "$out"
  local res; res=$(node tools/p143_summarize.js "$out" --expect "$E" --band "$band" 2>&1); local rc=$?
  local unexp; unexp=$(grep -c "^FAIL" <<<"$res"); local wantn=$#
  if [ "$wantn" -eq 0 ]; then
    [ $rc -eq 0 ] && echo "GREEN-OK  $name" || { echo "BAD  $name 绿控被红"; echo "$res"|grep FAIL; }
    return; fi
  local ok=1 miss=""
  for want in "$@"; do grep -q "$want" <<<"$res" || { ok=0; miss="$miss[$want]"; }; done
  if [ $ok -eq 1 ] && [ "$unexp" -eq "$wantn" ]; then echo "CAUGHT  $name（$wantn 红如单）"
  else echo "BAD  $name 缺=$miss 红数=$unexp/$wantn"; echo "$res"|grep FAIL; fi
}
cell BASE-l12   none   l12   $RUN/t143_l12.jsonl
cell BASE-play1 none   play1 $RUN/t143_play1.jsonl
cell BASE-advL4 none   advL4 $RUN/t143_advL4.jsonl
cell BASE-fuzzL none   fuzzL $RUN/t143_fuzzL.jsonl
cell BASE-boss  none   boss  $RUN/t143_boss.jsonl
cell M1-dropchain      dropchain     l12   $RUN/t143_l12.jsonl  "FAIL C1 chain~fwC43" "FAIL 钉计数 chain"
cell M2-injectfw43     injectfw43    l12   $RUN/t143_l12.jsonl  "FAIL C1 chain~fwC43" "FAIL 钉计数 fwC43"
cell M3-drophead       drophead      l12   $RUN/t143_l12.jsonl  "FAIL C2 多出 lap" "FAIL C2 head" "FAIL 钉计数 head"
cell M4-head-starve    head-in-starve l12  $RUN/t143_l12.jsonl  "FAIL C3 饥饿窗" "FAIL 钉计数 head"
cell M5-bogus-w4a5     bogus-w4a5    l12   $RUN/t143_l12.jsonl  "名册外写站" "FAIL 钉计数 W4a5"
cell M6-head-title     head-in-title boss  $RUN/t143_boss.jsonl "FAIL C2 head" "FAIL C4 title" "FAIL 钉计数 head"
cell M7-dropping       dropring      fuzzL $RUN/t143_fuzzL.jsonl "FAIL 钉计数 ring"
cell M8-break-reentry  break-reentry fuzzL $RUN/t143_fuzzL.jsonl "FAIL C1 NMI-RTI 重入" "FAIL C1 chain~fwC43"
cell G1-green-unconsumed green-unconsumed play1 $RUN/t143_play1.jsonl
rm -rf "$TMP"
