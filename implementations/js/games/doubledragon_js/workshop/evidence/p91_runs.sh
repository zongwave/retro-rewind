#!/usr/bin/env bash
# P5b91 验收跑（七步）：扫描门 bit5 正反对照的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 区零改动零 stage。
#   ① 三件脚本语法自检＋六个挂点的字节形态／全 PRG 签名唯一／JSR$80AD 唯一 caller（现算）
#   ② 带名册 12 条两跑逐字节（确定性主证人；现产流不入库）
#   ③ 判据现跑 FAIL=0，stdout 与入库档逐字节
#   ④ 判据读第二轮 raw → stdout 与第一轮逐字节
#   ⑤ 变异电池现跑与入库档逐字节＋BAD=0＋四族计数逐项钉
#   ⑥ 负面闸门：无 err 行／报告无 [FAIL]／报告无 undefined|null|NaN／
#      带名册逐条对账（p91_battery.py 的 REGISTER 格把这条明确交给本步）／
#      三条发表带 K 直读 raw 与 P5b89 发表数逐数命中（独立于判据的第二条通道）
#   ⑦ checksums 自对账：input: 钉 12 条录像带与第一轮 raw（固定标签，不含输出目录路径）；
#      其余钉入库件（含本脚本自身）；跳过文件头 # 注释行
# ★每一步失败分支必须自带原因文案（P5b81..90 教训：没读到东西的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p91_runs.sh [输出目录=/tmp/p91_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 raw_A/B（改判据后快速复跑）
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p91_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p91_acc
mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p91_bit5_gate.js
JUDGE=evidence/p91_bit5_check.py
BATT=evidence/p91_battery.py
ROSTER=evidence/p91_bandset.txt
CS=evidence/p91_checksums.txt
JO="${RUN}/p91_check_out.txt"; JB="${RUN}/p91_check_out_B.txt"
BO="${RUN}/p91_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }

echo "== ① 脚本自检＋挂点字节形态＋签名唯一＋唯一 caller =="
for f in "$TOOL" "$JUDGE" "$BATT" evidence/p91_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
node -e 'const SS=require("./tools/selector_static.js");const P=SS.P;
  const h=(n)=>"ph$"+n.toString(16).padStart(5,"0");
  const WANT={0x0805a:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x003c,
              0x0805f:(d)=>d.mn==="and"&&d.md==="i"&&d.imm===0x20,
              0x08063:(d)=>d.mn==="tya",
              0x08065:(d)=>d.mn==="jsr"&&d.abs===0x80ad,
              0x080ad:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===0x19,
              0x080b0:(d)=>d.mn==="lda"&&d.md==="X"&&d.zp===0x43,
              0x09e38:(d)=>d.mn==="ldy"};
  for(const k of Object.keys(WANT)){const ip=Number(k);const d=SS.dec(ip);
    if(!d||!d.mn||!WANT[ip](d)) throw new Error("挂点 "+h(ip)+" 字节形态变了（实为 "+(d&&d.text)+"）");}
  const sig=(ip)=>{const a=[];for(let i=0;i<8;i++)a.push(P[ip+i]);return a.join(",");};
  for(const k of Object.keys(WANT)){const ip=Number(k),s=sig(ip);const hits=[];
    for(let q=0;q<P.length-8;q++) if(sig(q)===s) hits.push(h(q));
    if(hits.length!==1) throw new Error("挂点 "+h(ip)+" 签名在全 PRG 有 "+hits.length+" 份："+hits.join(","));}
  const c=[];for(let ip=0;ip<P.length-3;ip++){const d=SS.dec(ip);if(d&&d.mn==="jsr"&&d.abs===0x80ad)c.push(h(ip));}
  if(c.length!==1||c[0]!=="ph$08065") throw new Error("JSR $80AD 的 caller 不是唯一 ph$08065："+c.join(","));
  console.log("PASS 挂点字节形态 7/7 逐点核对＋签名 7/7 全库唯一＋JSR $80AD caller 唯一");' \
  || fail "① 挂点自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"
[ -s "$ROSTER" ] || fail "① 带名册 $ROSTER 不存在或为空（②⑥ 两步都要靠它）"

if [ -z "$NO_PASS" ]; then
  echo "== ② 带名册 $(grep -c "" "$ROSTER") 条两跑逐字节 =="
  while read -r tb; do [ -s "tapes/$tb.json" ] || fail "② 名册里的 $tb 在 tapes/ 里读不到"; done < "$ROSTER"
  node "$TOOL" --bands "@$ROSTER" --jobs 8 --out "$RUN/raw_A.jsonl" 2>"$RUN/pass_A.log" || fail "第一轮采集失败（见 $RUN/pass_A.log）"
  node "$TOOL" --bands "@$ROSTER" --jobs 8 --out "$RUN/raw_B.jsonl" 2>"$RUN/pass_B.log" || fail "第二轮采集失败（见 $RUN/pass_B.log）"
  cmpf "$RUN/raw_A.jsonl" "$RUN/raw_B.jsonl" "② 两轮原始计数逐字节"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的 raw）=="
  [ -s "$RUN/raw_A.jsonl" ] || fail "--nopass 但 $RUN/raw_A.jsonl 不存在或为空"
fi
grep -q '"t":"err"' "$RUN/raw_A.jsonl" && fail "② 工具自报有失败带：$(grep -o '"errs":\[[^]]*\]' "$RUN/raw_A.jsonl" | head -1)"
echo "PASS ② 无失败带"

echo "== ③ 判据现跑 =="
python3 "$JUDGE" --dir="$RUN" --raw=raw_A.jsonl > "$JO" 2>"$RUN/judge_err.txt"
rc=$?
[ "$rc" -eq 0 ] || { [ -s "$JO" ] && grep -n "\[FAIL\]" "$JO" | head -5; fail "③ 判据退出码 $rc（FAIL 明细见上，stderr 见 $RUN/judge_err.txt）"; }
[ -s "$RUN/judge_err.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err.txt")"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")）"
[ -f evidence/p91_check_out.txt ] && cmpf "$JO" evidence/p91_check_out.txt "③ 判据 stdout 与入库档"
cp "$JO" evidence/p91_check_out.txt || fail "③ 落不出判据入库档"

echo "== ④ 判据读第二轮 raw → 与第一轮逐字节 =="
python3 "$JUDGE" --dir="$RUN" --raw=raw_B.jsonl > "$JB" 2>/dev/null \
  || fail "④ 判据读第二轮退出码非零"
cmpf "$JO" "$JB" "④ 两轮判据 stdout"

if [ -z "$NO_BATT" ]; then
  echo "== ⑤ 变异电池 =="
  python3 "$BATT" --dir="$RUN" --raw=raw_A.jsonl > "$BO" 2>"$RUN/batt_err.txt" \
    || fail "⑤ 电池退出码非零（有 BAD 条目，明细见 $BO）"
  [ -s "$RUN/batt_err.txt" ] && fail "⑤ 电池有 stderr：$(head -2 "$RUN/batt_err.txt")"
  grep -q "^\[BAD\] " "$BO" && fail "⑤ 电池档里出现 BAD 格：$(grep -n "^\[BAD\] " "$BO" | head -2)"
  grep -q "/ BAD 0" "$BO" || fail "⑤ 电池总计的 BAD 不是 0：$(tail -1 "$BO")"
  echo "PASS ⑤ $(tail -1 "$BO" | sed 's/^\[总计\] //')"
  [ -f evidence/p91_battery_out.txt ] && cmpf "$BO" evidence/p91_battery_out.txt "⑤ 电池 stdout 与入库档"
  cp "$BO" evidence/p91_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 负面闸门＋带名册对账＋发表锚独立通道 =="
grep -q "undefined\|null\|NaN" "$JO" && fail "⑥ 判据报告里出现 undefined／null／NaN（格式化漏洞）"
grep -q "\[FAIL\]" "$JO" && fail "⑥ 判据报告里有 [FAIL] 行"
node -e 'const fs=require("fs");
  const roster=fs.readFileSync(process.argv[1],"utf8").split("\n").map(s=>s.trim()).filter(Boolean);
  const L=fs.readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean).map(JSON.parse);
  const got=L.filter(x=>x.t==="band").map(x=>x.tape).sort();
  const want=roster.slice().sort();
  if(got.length!==want.length) throw new Error("带数不符：名册 "+want.length+" 实得 "+got.length);
  for(let i=0;i<want.length;i++) if(got[i]!==want[i]) throw new Error("第 "+(i+1)+" 条带不符：名册 "+want[i]+" 实得 "+got[i]);
  const W={tape_advL4:4990,tape_play_l12:6808,tape_2p:9810};
  for(const k of Object.keys(W)){const r=L.find(x=>x.tape===k);
    if(!r) throw new Error("raw 里缺发表带 "+k);
    if(r.kernel.n!==W[k]) throw new Error(k+" 内核入口 "+r.kernel.n+" != P5b89 发表 "+W[k]);}
  console.log("PASS ⑥ 带名册 "+got.length+" 条逐条命中＋三条发表带内核入口独立复核命中");' "$ROSTER" "$RUN/raw_A.jsonl" \
  || fail "⑥ 名册对账或发表锚独立复核不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b91 checksums（入库件 sha256 ＋ input: 行钉外部输入 sha256；由 evidence/p91_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$JUDGE" "$BATT" evidence/p91_runs.sh "$ROSTER" \
    evidence/p5b91_bit5_gate.md evidence/p91_check_out.txt evidence/p91_battery_out.txt
  while read -r tb; do echo "input: $(sha256sum "tapes/$tb.json" | cut -d" " -f1)  tapes/$tb.json（观测带原件；名册 $(grep -c "" "$ROSTER") 条全钉，换任何一条带本批读数就该重跑）"; done < "$ROSTER"
  echo "input: $(sha256sum "$RUN/raw_A.jsonl" | cut -d" " -f1)  raw_A.jsonl（第一轮原始计数全量，现产流不入库；②步两跑逐字节相同可复算；行内不带输出目录路径，换目录复跑仍逐字节相同）"
} > "$CS".new || fail "⑦ 写不出 checksums"
mv "$CS".new "$CS" || fail "⑦ 换不出 checksums"
while read -r h p; do [ "${h:0:1}" = "#" ] && continue; [ "${h:0:6}" = "input:" ] && continue
  got=$(sha256sum "$p" 2>/dev/null | cut -d" " -f1)
  [ "$got" = "$h" ] || fail "⑦ $p sha 不等（登记 $h 实算 ${got:-读不到}）"
done < "$CS"
echo "PASS ⑦ checksums 自对账（$(wc -l < "$CS") 行，含 $(grep -c "" "$ROSTER") 条录像带 input:）"

echo "== ⑧ 收尾 =="
echo "ALL STEPS PASS rc=0  （输出目录 $RUN）"
