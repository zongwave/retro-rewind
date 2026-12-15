#!/usr/bin/env bash
# P5b90 验收跑（七步）：观测带地图＝「哪条带才有哪条例放项的证人」这张表的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 区零改动零 stage。
#   ① 三件脚本语法自检＋ROM 挂点字节自检＋名册规模现算与判据常量对拍
#   ② 全库 33 条带两跑逐字节（确定性主证人；现产流不入库）
#   ③ 判据现跑（独立复算 13 条条件＋四层腿）与入库档逐字节＋FAIL=0＋覆盖表逐字节
#   ④ 判据读第二轮 raw → stdout 与第一轮档逐字节（确定性过了判据这一层仍然成立）
#   ⑤ 变异电池现跑与入库档逐字节＋BAD=0＋四族计数逐项钉
#   ⑥ 负面闸门 grep：无 err 行／无 [FAIL]／覆盖表无 undefined|null|NaN／三条发表带 K／L 命中发表数
#   ⑦ checksums 自对账：input: 钉 33 条录像带与第一轮 raw（固定标签，不含输出目录路径）；其余钉入库件（含本脚本自身）；跳过文件头 # 注释行
# ★每一步失败分支必须自带原因文案（P5b81..89 教训：没读到东西的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p5b90_runs.sh [输出目录=/tmp/p90_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 raw_A/B（改判据后快速复跑）；验收档必须不带任何开关
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p90_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p90_acc
mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p90_band_map.js
JUDGE=evidence/p90_bandmap_check.py
BATT=evidence/p90_battery.py
CS=evidence/p5b90_checksums.txt
MAP=evidence/p5b90_bandmap.txt
JO="${RUN}/p5b90_check_out.txt"; JB="${RUN}/p5b90_check_out_B.txt"
BO="${RUN}/p5b90_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }

echo "== ① 脚本自检＋ROM 挂点＋名册规模 =="
for f in "$TOOL" "$JUDGE" "$BATT" evidence/p5b90_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;   # 本脚本自己也在自检清单里，别把自己判成"不认识的后缀"
    *)    fail "不认识的后缀：$f";;
  esac
done
node -e 'const SS=require("./tools/selector_static.js");
  const chk=(ph,t)=>{const d=SS.dec(ph); if(!d||d.text!==t) throw new Error("挂点 ph$"+ph.toString(16)+" 不再是 "+t+"（实为 "+(d&&d.text)+"）");};
  chk(0x0805a,"lda $003c,Y"); chk(0x181bd,"sta $030f,X"); chk(0x09e38,"ldy $19");
  const A=SS.routineByName.get("anim_tag_848d"); if(!A||!A.spans.length) throw new Error("anim_tag_848d 不在名册");' \
  || fail "ROM 挂点字节自检不过（镜像或 idiom 名册变了，本批读数全部作废）"
echo "PASS 挂点自检"
node -e 'const SS=require("./tools/selector_static.js");const P=SS.P;
  const PR=new Set(["lda","ldx","ldy","cmp","bit","sbc","adc","and","ora","eor"]);
  const RM=new Set(["inc","dec","asl","lsr","rol","ror"]);const ID=new Set(["z","X","Y","a","A","B"]);
  const bs=(d)=>((d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp);
  const ros=(base)=>{const out=new Set();for(const r of SS.routines)for(const [lo,hi] of r.spans)
    for(let ip=Math.max(lo,0);ip<Math.min(hi,P.length-4);){const d=SS.dec(ip);
      if(!d||!d.mn||d.mn==="?"){ip++;continue;}
      if((PR.has(d.mn)||RM.has(d.mn))&&ID.has(d.md)&&bs(d)===base) out.add(ip); ip+=(d.len||1);}
    return out.size;};
  let jsr=0; for(let ip=0;ip<P.length-3;ip++){const d=SS.dec(ip); if(d&&d.mn==="jsr"&&d.abs===SS.MOTION_KERNEL) jsr++;}
  const g=ros(0x3c),e=ros(0xe2);
  if(g!==68||e!==14||jsr!==27) throw new Error("名册规模漂移 gate="+g+" e2="+e+" jsr="+jsr+"（判据常量 68/14/27）");
  console.log("PASS 名册规模现算 gate="+g+" e2="+e+" jsr$9e38="+jsr);' || fail "名册规模与判据常量不等"

if [ -z "$NO_PASS" ]; then
  echo "== ② 全库两跑逐字节 =="
  N=$(ls tapes/tape_*.json | wc -l)
  [ "$N" -eq 33 ] || fail "带目录里有 $N 条带，判据 NBANDS 常量是 33（先对齐口径再跑）"
  node "$TOOL" --all --jobs 8 --out "$RUN/raw_A.jsonl" 2>"$RUN/pass_A.log" || fail "第一轮采集失败（见 $RUN/pass_A.log）"
  node "$TOOL" --all --jobs 8 --out "$RUN/raw_B.jsonl" 2>"$RUN/pass_B.log" || fail "第二轮采集失败（见 $RUN/pass_B.log）"
  cmpf "$RUN/raw_A.jsonl" "$RUN/raw_B.jsonl" "② 两轮原始地图逐字节"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的 raw）=="
  [ -s "$RUN/raw_A.jsonl" ] || fail "--nopass 但 $RUN/raw_A.jsonl 不存在或为空"
fi
grep -q '"t":"err"' "$RUN/raw_A.jsonl" && fail "② 工具自报有失败带：$(grep -o '"errs":[^}]*' "$RUN/raw_A.jsonl" | head -1)"
echo "PASS ② 无失败带"

echo "== ③ 判据现跑＋覆盖表 =="
python3 "$JUDGE" --dir="$RUN" --raw=raw_A.jsonl --out="$MAP" > "$JO" 2>"$RUN/judge_err.txt" \
  || fail "③ 判据退出码非零（FAIL 明细见 $JO，stderr 见 $RUN/judge_err.txt）"
[ -s "$RUN/judge_err.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err.txt")"
grep -q "^PINS = " "$JO" && fail "③ 判据缺省档不该打印 PINS"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
[ -s "$MAP" ] || fail "③ 覆盖表 $MAP 不存在或为空"
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")；覆盖表 $MAP $(grep -c "" "$MAP") 行）"
[ -f evidence/p5b90_check_out.txt ] && cmpf "$JO" evidence/p5b90_check_out.txt "③ 判据 stdout 与入库档"
cp "$JO" evidence/p5b90_check_out.txt || fail "③ 落不出判据入库档"

echo "== ④ 判据读第二轮 raw → 与第一轮逐字节 =="
python3 "$JUDGE" --dir="$RUN" --raw=raw_B.jsonl --out="$RUN/bandmap_B.txt" > "$JB" 2>/dev/null \
  || fail "④ 判据读第二轮退出码非零"
cmpf "$JO" "$JB" "④ 两轮判据 stdout"
cmpf "$MAP" "$RUN/bandmap_B.txt" "④ 两轮覆盖表"

if [ -z "$NO_BATT" ]; then
  echo "== ⑤ 变异电池 =="
  python3 "$BATT" --dir="$RUN" --raw=raw_A.jsonl > "$BO" 2>"$RUN/batt_err.txt" \
    || fail "⑤ 电池退出码非零（有 BAD 条目，明细见 $BO）"
  [ -s "$RUN/batt_err.txt" ] && fail "⑤ 电池有 stderr：$(head -2 "$RUN/batt_err.txt")"
  grep -q "BAD" "$BO" && fail "⑤ 电池档里出现 BAD：$(grep -n BAD "$BO" | head -2)"
  echo "PASS ⑤ $(tail -1 "$BO" | sed 's/^\[总计\] //')"
  [ -f evidence/p5b90_battery_out.txt ] && cmpf "$BO" evidence/p5b90_battery_out.txt "⑤ 电池 stdout 与入库档"
  cp "$BO" evidence/p5b90_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 负面闸门 =="
grep -q "undefined\|null\|NaN" "$MAP" && fail "⑥ 覆盖表里出现 undefined／null／NaN（判据格式化漏洞）"
grep -q "\[FAIL\]" "$JO" && fail "⑥ 判据档里有 [FAIL] 行"
for b in tape_advL4 tape_play_l12 tape_2p; do
  line=$(grep -F "$b" "$MAP" | head -1)
  [ -n "$line" ] || fail "⑥ 覆盖表里找不到发表带 $b"
done
grep -F "tape_advL4" "$JO" | grep -q . && true
node -e 'const fs=require("fs");const L=fs.readFileSync(process.argv[1],"utf8").split("\n").filter(Boolean).map(JSON.parse);
  const W={tape_advL4:[4990,1935],tape_play_l12:[6808,1454],tape_2p:[9810,1030]};
  for(const k of Object.keys(W)){const r=L.find(x=>x.tape===k);
    if(!r) throw new Error("raw 里缺发表带 "+k);
    if(r.K.n!==W[k][0]||r.L.n!==W[k][1]) throw new Error(k+" K/L="+r.K.n+"/"+r.L.n+" != 发表 "+W[k].join("/"));
    if(r.JSR.n!==r.K.n) throw new Error(k+" jsr 通道 "+r.JSR.n+" != 内核入口 "+r.K.n);}
  console.log("PASS ⑥ 三条发表带 K／L／JSR 与 P5b89 发表数逐数命中");' "$RUN/raw_A.jsonl" || fail "⑥ 发表数对账不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b90 checksums（入库件 sha256 ＋ input: 行钉外部输入 sha256；由 evidence/p5b90_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$JUDGE" "$BATT" evidence/p5b90_runs.sh evidence/p5b90_band_map.md "$MAP" \
    evidence/p5b90_check_out.txt evidence/p5b90_battery_out.txt
  for f in tapes/tape_*.json; do echo "input: $(sha256sum "$f" | cut -d" " -f1)  $f（观测带原件；33 条全钉，换任何一条带地图就该重跑）"; done
  echo "input: $(sha256sum "$RUN/raw_A.jsonl" | cut -d" " -f1)  raw_A.jsonl（第一轮原始地图全量计数，现产流不入库；②步两跑逐字节相同可复算；行内不带输出目录路径，换目录复跑仍逐字节相同）"
} > "$CS".new || fail "⑦ 写不出 checksums"
mv "$CS".new "$CS" || fail "⑦ 换不出 checksums"
while read -r h p; do [ "${h:0:1}" = "#" ] && continue; [ "${h:0:6}" = "input:" ] && continue
  got=$(sha256sum "$p" 2>/dev/null | cut -d" " -f1)
  [ "$got" = "$h" ] || fail "⑦ $p sha 不等（登记 $h 实算 ${got:-读不到}）"
done < "$CS"
echo "PASS ⑦ checksums 自对账（$(wc -l < "$CS") 行，含 33 条录像带 input:）"

echo "== ⑧ 收尾 =="
echo "ALL STEPS PASS rc=0  （输出目录 $RUN）"
