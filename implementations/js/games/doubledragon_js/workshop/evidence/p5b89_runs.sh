#!/usr/bin/env bash
# P5b89 验收跑（七步）：θ 归属绑定件＝「运动内核 $9E38 入口读到的 θ 是哪一笔写进去的」这条线的可入库差分件。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动。
#   ① 三件脚本语法自检＋ROM 现算两张表（$8705／$81EC）与判据自带常量逐字段一致＋四臂 RTS 与装载站指令自检
#   ② 三带绑定件现产＋与入库 evidence/p89_theta_bind_<带>.jsonl 逐字节；另跑短窗两验逐字节确定性
#   ③ 判据现跑与入库 p89_judge_out.txt 逐字节＋PASS=39 FAIL=0＋八层腿三带条数各 3
#   ④ 电池现跑与入库 p89_battery_out.txt 逐字节＋BAD/MISSED=0＋四族计数逐项钉
#   ⑤ 逐带读数钉（行数／三档归属／回绕／方向码 d==0 早返表）＋闸门全零 grep
#   ⑥ checksums 自对账：input: 钉三条录像带与三件 P5b87 跨件基线；其余钉入库件（含三件绑定件）
#   ⑦ 收尾 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81..88 教训：没读到东西的 0 与读到且干净的 0 长得一样）
# ★⑤段一律 grep -F；跨批 grep 别批 checksums 时空白宽度不参与匹配（P5b87 自纠第 8 条）
# 用法: bash evidence/p5b89_runs.sh [输出目录=/tmp/p89_acc] [--nobatt]
#   --nobatt＝只跳过④电池（其余六步照跑，用于改脚本后快速复跑）；验收档必须不带该开关
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p89_acc}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
NOBATT=""
{ [ "${2:-}" = "--nobatt" ] || [ "${1:-}" = "--nobatt" ]; } && { NOBATT=1; [ "$RUN" = "--nobatt" ] && RUN=/tmp/p89_acc; }
mkdir -p "$RUN" || exit 1
TOOL=tools/p89_theta_bind.js
JUDGE=evidence/p89_theta_bind_check.py
BATT=evidence/p89_battery.py
CS=evidence/p5b89_checksums.txt
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
SHORT=3400
fail(){ echo "FAIL $*"; exit 1; }
J0="$RUN/p89_judge_out.txt"
echo "== ① 脚本自检＋ROM 现算表一致 =="
for f in "$TOOL" "$JUDGE" "$BATT"; do
  case "$f" in
    *.js)  node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py)  python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *)     fail "不认识的后缀：$f";;
  esac
done
echo "PASS 三件脚本语法自检"
node -e 'const SS=require("./tools/selector_static.js");const P=SS.P;
  const tbl=(ph,n)=>Array.from({length:n},(_,i)=>P[ph+i]&0xff);
  const dec=(ph)=>{const d=SS.dec(ph);return d?[d.mn,((d.abs!==undefined&&d.abs!==null)?d.abs:d.zp)]:null;};
  const arms=[[0x09f30,0x09f49],[0x09f64,0x09f7d],[0x09f4a,0x09f63],[0x09f7e,0x09f97]];
  const site=dec(0x181bd), ker=dec(0x09e38);
  if(!site||site[0]!=="sta"||site[1]!==0x030f) throw new Error("装载站 ph$181bd 不再是 sta $030f："+JSON.stringify(site));
  if(!ker||ker[0]!=="ldy"||ker[1]!==0x19) throw new Error("内核 ph$09e38 不再是 ldy $19："+JSON.stringify(ker));
  for(const [a,b] of arms){const r=dec(b); if(!r||r[0]!=="rts") throw new Error("变换件末条不是 rts："+b.toString(16));}
  console.log(JSON.stringify({t8705:tbl(0x18705,16),t81ec:tbl(0x181ec,16)}));' > "$RUN/rom_tables.json" \
  || fail "ROM 现算表／站点自检失败（镜像或 idiom 漂移？）：$(tail -2 "$RUN/rom_tables.json" 2>/dev/null)"
J_TAB=$(python3 -c '
import json,re
s=open("evidence/p89_theta_bind_check.py",encoding="utf-8").read()
g=lambda n:json.loads("["+re.search(n+r"\s*=\s*\[(.*?)\]",s,re.S).group(1)+"]")
print(json.dumps({"t8705":g("T8705"),"t81ec":g("T81EC")},separators=(",",":")))')
cmp -s "$RUN/rom_tables.json" <(echo "$J_TAB") \
  || fail "判据自带表常量与 ROM 现算不符＝有一侧抄错或镜像换了：ROM=$(cat "$RUN/rom_tables.json") 判据=$J_TAB"
echo "PASS ROM 现算 \$8705／\$81EC == 判据常量（装载站／内核／四臂 RTS 指令自检同步通过）"
for spec in "${BANDS[@]}"; do t="${spec%%:*}"
  [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"
  [ -f "evidence/p87_theta_channel_$t.jsonl" ] || fail "缺跨件套 evidence/p87_theta_channel_$t.jsonl＝L2 没有外部证人"
done
echo "== ② 三带绑定件现产＋与入库逐字节 =="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  node "$TOOL" --tape "$t" --frames "$f" --out "$RUN/p89_theta_bind_$t.jsonl" > "$RUN/run_$t.txt" 2>&1 \
    || fail "$t 现产非零退出＝闸门有违例：$(tail -3 "$RUN/run_$t.txt")"
  grep -F -q '"schema":"dd2-theta-bind/v1"' "$RUN/p89_theta_bind_$t.jsonl" || fail "$t 绑定件 meta schema 不对"
  grep -F -q '"pair":0,"pairLostD0":0,"tDrop":0' "$RUN/p89_theta_bind_$t.jsonl" \
    || fail "$t 绑定件 meta.gates 里配对/丢弃闸门不是零：$(head -1 "$RUN/p89_theta_bind_$t.jsonl" | grep -o '"gates":{[^}]*}')"
  n=$(($(wc -l < "$RUN/p89_theta_bind_$t.jsonl")-1))
  [ "$n" -gt 0 ] || fail "$t 绑定件没有事件行（0 行不是干净，是没采到）"
  if [ -f "evidence/p89_theta_bind_$t.jsonl" ]; then
    cmp "$RUN/p89_theta_bind_$t.jsonl" "evidence/p89_theta_bind_$t.jsonl" \
      || fail "$t 绑定件与入库件逐字节不同＝机器、带子、ROM 或采集口径变了，领域侧 golden 要一起重录"
    echo "SAME $t 绑定件与入库件逐字节相同（$n 行）"
  else
    echo "NOTE 引导期：evidence/p89_theta_bind_$t.jsonl 还没生成 ⇒ 跳过逐字节对照（$n 行）"
  fi
done
node "$TOOL" --tape tape_advL4 --frames "$SHORT" --out "$RUN/short_a.jsonl" > /dev/null 2>&1 || fail "短窗第一跑非零退出"
node "$TOOL" --tape tape_advL4 --frames "$SHORT" --out "$RUN/short_b.jsonl" > /dev/null 2>&1 || fail "短窗第二跑非零退出"
cmp "$RUN/short_a.jsonl" "$RUN/short_b.jsonl" || fail "短窗两跑不同＝采集不确定（同输入必须同输出）"
echo "PASS 短窗 ${SHORT} 帧两跑逐字节相同（全带两跑逐字节相同的实测记录见证据文 §5）"
echo "== ③ 判据现跑 =="
python3 "$JUDGE" > "$J0" 2>&1 || fail "判据非零退出：$(grep '^FAIL' "$J0" | head -3)"
grep -F -q "判据计数：PASS=39 FAIL=0" "$J0" || fail "判据计数不是 PASS=39 FAIL=0：$(tail -3 "$J0")"
if [ -f evidence/p89_judge_out.txt ]; then
  cmp "$J0" evidence/p89_judge_out.txt || fail "判据读数与入库件逐字节不同"
  echo "SAME 判据读数与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p89_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
# PASS 行形状「PASS [<带>] L<层> <文案>」：层号＋紧跟其后的文案开头两条一起匹配（只 grep 关键词会串腿）
for leg in "L0|表 \$8705" "L0|四臂地址表" "L1|结构闭合" "L2|W 序列与 P5b87" "L3|装载站" \
           "L4|K " "L5|K 归属三档" "L6|T " "L7|可归因到装载站" "L7|方向码→内核笔数分布"; do
  tag="${leg%%|*}"; kw="${leg##*|}"
  c=$(awk -v t="$tag" -v k="$kw" 'index($0,"PASS [")==1 && index($0,"] "t" "k)>0' "$J0" | wc -l | tr -d " ")
  [ "${c:-0}" = "3" ] || fail "判据腿「${tag} ${kw}」不是三带各 1 条（实 ${c:-0}）"
  echo "PASS 判据腿「${tag} ${kw}」三带各 1 条（合计 3）"
done
if [ -n "$NOBATT" ]; then
  echo "== ④ 跳过（--nobatt）=="; echo "NOTE --nobatt 档不代替验收跑：电池未跑，四族计数与电池输出逐字节对照缺档"
else
echo "== ④ 电池 =="
python3 "$BATT" --jobs 8 > "$RUN/p89_battery_out.txt" 2>&1 \
  || fail "电池非零退出＝有 BAD/MISSED：$(tail -5 "$RUN/p89_battery_out.txt")"
grep -F -q "[结论] BAD/MISSED=0" "$RUN/p89_battery_out.txt" || fail "电池 BAD/MISSED 不为 0"
for kv in "BASE=2" "CAUGHT=27" "REGISTER=8" "VACUOUS=7"; do
  grep -F -q "$kv" "$RUN/p89_battery_out.txt" || fail "电池四族计数缺 $kv：$(grep '^\[电池\]' "$RUN/p89_battery_out.txt")"
done
echo "PASS 电池四族计数逐项钉（BASE 2／CAUGHT 27／REGISTER 8／VACUOUS 7＝44 格，BAD/MISSED=0）"
if [ -f evidence/p89_battery_out.txt ]; then
  cmp "$RUN/p89_battery_out.txt" evidence/p89_battery_out.txt || fail "电池输出与入库件不同"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p89_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
fi
echo "== ⑤ 逐带读数钉 =="
# 分隔符用 |：钉值里本身就带冒号与花括号
for spec in "tape_advL4|3550|1935|4990|8738|1954|2487|549|93|{\"1\": 32, \"2\": 23, \"5\": 14, \"6\": 6, \"9\": 5, \"a\": 4}" \
            "tape_play_l12|3710|1454|6808|9478|1560|3991|1257|79|{\"1\": 68, \"2\": 75, \"4\": 14, \"5\": 3, \"6\": 1, \"9\": 3, \"a\": 3}" \
            "tape_2p|2742|1030|9810|10600|1402|5877|2531|0|{\"0\": 984, \"1\": 101, \"2\": 2}"; do
  b="$(cut -d'|' -f1 <<<"$spec")"; W="$(cut -d'|' -f2 <<<"$spec")"; L="$(cut -d'|' -f3 <<<"$spec")"
  K="$(cut -d'|' -f4 <<<"$spec")"; T="$(cut -d'|' -f5 <<<"$spec")"; LO="$(cut -d'|' -f6 <<<"$spec")"
  OB="$(cut -d'|' -f7 <<<"$spec")"; OT="$(cut -d'|' -f8 <<<"$spec")"; WR="$(cut -d'|' -f9 <<<"$spec")"
  NK="$(cut -d'|' -f10- <<<"$spec")"
  grep -F -q "PASS [$b] L1 结构闭合（W=$W L=$L K=$K T=$T" "$J0" \
    || fail "$b 行数钉值变了（应 W=$W L=$L K=$K T=$T）：$(grep -F "PASS [$b] L1 " "$J0")"
  grep -F -q "PASS [$b] L2 W 序列与 P5b87 入库件 $W 笔逐笔相等" "$J0" || fail "$b 的 L2 不再是「$W 笔逐笔相等」"
  grep -F -q "PASS [$b] L3 装载站 $L 笔逐笔满足" "$J0" || fail "$b 的 L3 装载站笔数不再是 $L"
  grep -F -q "PASS [$b] L4 K $K 笔全部追到同格最近一笔 W" "$J0" || fail "$b 的 L4 归属闭合笔数不再是 $K"
  grep -F -q "θ 装载站 $LO／obj 族 $OB／装载站外 ang 写手 $OT（合计 $K" "$J0" \
    || fail "$b 的 L5 三档归属不再是 $LO/$OB/$OT"
  l6=$(grep -F "PASS [$b] L6 T " "$J0"); grep -qF "回绕 $WR 笔" <<<"$l6" \
    || fail "$b 的 L6 回绕笔数不再是 $WR：$l6"
  l7=$(grep -F "PASS [$b] L7 方向码→内核笔数分布" "$J0"); grep -qF "其中 d==0 早返 $NK" <<<"$l7" \
    || fail "$b 的 L7 d==0 早返表不再是 $NK：$l7"
  echo "PASS $b 读数钉齐（W/L/K/T $W/$L/$K/$T｜归属 $LO/$OB/$OT｜回绕 $WR｜d==0 早返表逐字段同）"
done
grep -F -q '不装载方向(y=0⇒θ恒$00)' "$J0" || fail "罗盘段缺「不装载方向」档＝16 码静态预测表没打全"
[ "$(grep -c '^  码 ' "$J0")" = "16" ] || fail "罗盘不是 16 个方向码（实 $(grep -c '^  码 ' "$J0")）"
echo "PASS 罗盘 16 码静态预测全档在册"
echo "== ⑥ checksums 自对账 =="
if [ -f "$CS" ]; then
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    h=$(sha256sum "tapes/$t.json" | cut -c1-64)
    grep "^input:" "$CS" | grep -q "$h" || { echo "FAIL 本次 tapes/$t.json 的 sha 不在 checksums input: 行＝带的内容与入库钉值不同"; bad=1; }
    h2=$(sha256sum "evidence/p87_theta_channel_$t.jsonl" | cut -c1-64)
    grep "^input:" "$CS" | grep -q "$h2" || { echo "FAIL 跨件套 p87_theta_channel_$t.jsonl 的 sha 不在 input: 行＝L2 的外部证人换了版本"; bad=1; }
  done
  while read -r h f; do
    [ -f "$f" ] || { echo "FAIL checksums 登记的文件不见了：$f"; bad=1; continue; }
    got=$(sha256sum "$f" | cut -c1-64)
    [ "$got" = "$h" ] || { echo "FAIL 入库件 sha 不符 $f 期望 ${h:0:16}… 现 ${got:0:16}…"; bad=1; }
  done < <(grep -v '^input:' "$CS" | awk 'NF==2{print $1,$2}')
  [ "$bad" = 0 ] && echo "PASS checksums 全 SAME（input: 钉三条录像带与三件 P5b87 跨件基线／其余钉入库件含三件绑定件）" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过（首次跑完用 sha256sum 现填）"
fi
echo "== ⑦ 收尾 =="
echo "ALL STEPS PASS"
