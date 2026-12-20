#!/usr/bin/env bash
# P5b144 电池：对分析器输入副本做突变，验证每条判据有牙（红如单）＋绿控不误伤。
# 口径：NotNeeded≠放行——期望红的格必须出现全部对应 FAIL 行；出现名单外 FAIL 记 BAD。
set -u
cd "$(dirname "$0")/.."
RUN=/tmp/p144/run; TMP=$(mktemp -d /tmp/p144bat.XXXX); E=evidence/p5b144_expect.json
cell(){ local name="$1" kind="$2" band="$3" src="$4"; shift 4
  local out="$TMP/$name.jsonl"; cp "$src" "$out"
  node tools/p144_bat_mut.js "$kind" "$out"
  local extra=""
  case "$band" in bl12) extra="--cross $RUN/t144_l12.jsonl";; badvL4) extra="--cross $RUN/t144_advL4.jsonl";; esac
  local res; res=$(node tools/p144_summarize.js "$out" --expect "$E" --band "$band" $extra 2>&1); local rc=$?
  local unexp; unexp=$(grep -c "^FAIL" <<<"$res")
  if [ "$#" -eq 0 ]; then
    [ $rc -eq 0 ] && echo "GREEN-OK  $name" || { echo "BAD  $name 绿控被红"; echo "$res"|grep FAIL; }
    return; fi
  local ok=1 miss=""
  for want in "$@"; do grep -q "$want" <<<"$res" || { ok=0; miss="$miss[$want]"; }; done
  if [ $ok -eq 1 ] && [ "$unexp" -eq "$#" ]; then echo "CAUGHT  $name（$# 红如单）"
  else echo "BAD  $name 缺=$miss 红数=$unexp/$#"; echo "$res"|grep FAIL; fi
}
cell BASE-l12    none   l12    $RUN/t144_l12.jsonl
cell BASE-advL4  none   advL4  $RUN/t144_advL4.jsonl
cell BASE-play1  none   play1  $RUN/t144_play1.jsonl
cell BASE-boss   none   boss   $RUN/t144_boss.jsonl
cell BASE-bl12   none   bl12   $RUN/t144b3_l12.jsonl
cell BASE-badvL4 none   badvL4 $RUN/t144b3_advL4.jsonl
cell M1-head-starve   head-in-starve   l12 $RUN/t144_l12.jsonl "FAIL C1 饥饿窗" "FAIL C6 计数 head"
cell M2-drop-d6d0     drop-d6d0-starve l12 $RUN/t144_l12.jsonl "FAIL C1 泵层 d6d0" "FAIL C6 计数 d6d0"
cell M3-bogus-w063f   bogus-w063f      l12 $RUN/t144_l12.jsonl "FAIL C1 泵层 W063f" "FAIL C3 名册外" "FAIL C6 计数 W063f"
cell M4-w0422-ph      w0422-ph         l12 $RUN/t144_l12.jsonl "FAIL C4 W0422 名册外"
cell M5-wf1-ph        wf1-ph           l12 $RUN/t144_l12.jsonl "FAIL C5 Wf1"
cell M6-f1-zero       f1-zero          l12 $RUN/t144_l12.jsonl "FAIL C1 f1≠0"
cell M7-drop-land     drop-land        bl12 $RUN/t144b3_l12.jsonl "FAIL C6 计数 land" "FAIL C7 land"
cell M8-d0exit-a      d0exit-a         bl12 $RUN/t144b3_l12.jsonl "FAIL C7 d0exit" "FAIL C7 fev 链断" "FAIL C7 闩锁边违例"
cell M9-inject-ramrun inject-ramrun    bl12 $RUN/t144b3_l12.jsonl "FAIL C7 ramrun" "FAIL C6 类型多出 ramrun"
cell M10-cross-wait1  cross-wait1      bl12 $RUN/t144b3_l12.jsonl "FAIL C8 交叉 wait1"
cell G1-green-unconsumed green-unconsumed l12 $RUN/t144_l12.jsonl
rm -rf "$TMP"
