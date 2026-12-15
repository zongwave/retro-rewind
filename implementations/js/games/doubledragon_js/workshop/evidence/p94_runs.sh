#!/usr/bin/env bash
# P5b94 验收跑（七步）：扫描门字节 `$003C..$0042` 全写手账的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 区零改动零 stage。
#   ① 五件脚本语法自检＋采集器 --selfcheck（名册现算＋声明别名族逐字节＋ea 复算覆盖七字节）
#      ＋跑名册可解＋名册列数与流内 meta.rosterN 对账
#   ② 跑名册 N 条两跑（A/B 档）逐字节（确定性主证人；现产流不入库）＋
#      ②b 用已发表的 P5b93 采集器现跑跨批证人流（两条 base＋三条同点 int）
#   ③ 判据现跑 A 档 FAIL=0，stdout 落入库档
#   ④ 判据跑 B 档 → 与 A 档 stdout 逐字节（两档报告必须逐字节可比；跨批证人流只现跑 A 档前缀，
#      故 B 档跑判据时显式 --p93pass=A＝两侧配对仍用 p93 的 A_ 流，见 §8 第 10 条）
#   ⑤ 变异电池现跑＋BAD=0＋格数与分类钉住
#   ⑥ 负面闸门（无 err／报告无 [FAIL]／无 undefined|null|NaN）＋名册逐条对账＋
#      独立通道复核（不经判据直接从 raw 核：boot 清块 7 笔、bit5 两站、Σ 闭合、
#      每笔写入的"事件 PC＝指令起始 PC＋长度"由静态反汇编独立反查、iv 之后该字节写数）
#   ⑦ checksums 自对账：input: 钉录像带与 A 档每条流（固定文件名，行内不含输出目录路径）
# ★每一步失败分支必须自带原因文案（P5b81..93 教训：没读到东西的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p94_runs.sh [输出目录=/tmp/p94_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 A/B 档流（改判据后快速复跑）；--nobatt＝跳过电池
#   环境变量 P94_REGEN=1＝判据／电池刚改过时刷新两个 stdout 入库档（否则与旧入库档逐字节比对会拦住）
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p94_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p94_acc
JOBS="${P94_JOBS:-4}"
mkdir -p "$RUN/rc" "$RUN/p93" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p94_gate3c_ledger.js
JUDGE=evidence/p94_ledger_check.py
BATT=evidence/p94_battery.py
CASES=evidence/p94_caseset.txt
CS=evidence/p94_checksums.txt
P93TOOL=tools/p93_bit5_motion.js
JO="${RUN}/p94_check_out_A.txt"; JB="${RUN}/p94_check_out_B.txt"
BO="${RUN}/p94_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
ncase(){ grep -vc '^\s*\(#\|$\)' "$1"; }
outname(){ local P="$1" tb="$2" fr="$3" md="$4" op="$5" sl="$6" at="$7"
  case "$md" in
    base) echo "${P}_base_${tb}_f${fr}.jsonl";;
    ctrl) echo "${P}_ctrl_${op}_${tb}_f${fr}_s${sl}a${at}.jsonl";;
    int)  echo "${P}_int_${op}_${tb}_f${fr}_s${sl}a${at}.jsonl";;
    *)    return 1;;
  esac; }
run_pass(){ local P="$1" n=0
  : > "$RUN/log_$P.txt"
  while read -r tb fr md op sl at _rest; do
    case "$tb" in ""|\#*) continue;; esac
    out="$(outname "$P" "$tb" "$fr" "$md" "$op" "$sl" "$at")" \
      || fail "② 名册第 $((n+1)) 行 mode=$md 不认识（只允许 base|ctrl|int）"
    [ -s "tapes/$tb.json" ] || fail "② 名册里的 $tb 在 tapes/ 里读不到"
    args=(--tape "$tb" --frames "$fr" --mode "$md" --out "$RUN/$out")
    [ "$md" = base ] || args+=(--op "$op" --slot "$sl" --at "$at")
    ( node "$TOOL" "${args[@]}" >>"$RUN/log_$P.txt" 2>&1; echo "$?" > "$RUN/rc/${out}.rc" ) &
    while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
    n=$((n+1))
  done < "$CASES"
  wait
  local bad=0 f
  for f in "$RUN"/rc/"${P}"_*.rc; do
    [ -s "$f" ] || { echo "FAIL ② $P 档缺退出码文件 $f"; bad=1; continue; }
    [ "$(cat "$f")" = "0" ] || { echo "FAIL ② $P 档 $(basename "$f" .rc) 退出码 $(cat "$f")（日志 $RUN/log_$P.txt）"; bad=1; }
  done
  [ "$bad" = 0 ] || exit 1
  echo "$n"; }

echo "== ① 脚本自检＋名册现算＋声明别名族逐字节＋ea 覆盖＋名册可解 =="
SC_OUT="$(node "$TOOL" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
ROSTER="$(printf '%s\n' "$SC_OUT" | sed -n 's/.*rosterN=\([0-9]\{1,\}\).*/\1/p' | head -1)"
[ -n "$ROSTER" ] || fail "① 自检出参里读不出 rosterN：$(printf '%s\n' "$SC_OUT" | tail -2)"
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
for f in "$TOOL" "$JUDGE" "$BATT" evidence/p94_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
[ -s "$CASES" ] || fail "① 跑名册 $CASES 不存在或为空"
[ "$(ncase "$CASES")" -ge 4 ] || fail "① 跑名册有效行只有 $(ncase "$CASES") 条（至少 base+int+ctrl）"
awk '!/^[[:space:]]*#/ && NF{ if(NF!=6) { print "① 名册第 "NR" 行字段数="NF"（应为 6）: "$0; bad=1 } } END{ exit bad }' "$CASES" \
  || fail "① 跑名册有行的列数不是 6（带 帧预算 模式 op 槽 门读序号；base 行用 - 占位）"
[ "$(awk '!/^[[:space:]]*#/ && $3=="base"{print $1}' "$CASES" | sort -u | wc -l)" -ge 2 ] \
  || fail "① 名册里 base 带不足两条，跨带一致性（C9）没对照"
grep -q "^tape_fuzz_long 2600 base " "$CASES" || fail "① 名册缺 tape_fuzz_long 2600 base（跨批证人要对的带）"
echo "PASS ① 自检 PASS＋名册现算 rosterN=$ROSTER＋跑名册 $(ncase "$CASES") 条列数齐"

if [ -z "$NO_PASS" ]; then
  echo "== ② 跑名册 $(ncase "$CASES") 条两跑逐字节（并发 $JOBS）=="
  NA="$(run_pass A)"; NB="$(run_pass B)"
  [ "$NA" = "$NB" ] || fail "② 两跑条数不符 A=$NA B=$NB"
  while read -r tb fr md op sl at _rest; do
    case "$tb" in ""|\#*) continue;; esac
    a="$(outname A "$tb" "$fr" "$md" "$op" "$sl" "$at")"; b="$(outname B "$tb" "$fr" "$md" "$op" "$sl" "$at")"
    [ -s "$RUN/$a" ] || fail "② A 档流 $a 不存在或为空"
    [ -s "$RUN/$b" ] || fail "② B 档流 $b 不存在或为空"
    cmpf "$RUN/$a" "$RUN/$b" "② $a 与 $b 逐字节"
  done < "$CASES"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的流）=="
  [ -n "$(ls "$RUN"/A_*.jsonl 2>/dev/null)" ] || fail "--nopass 但 $RUN 里没有 A_*.jsonl"
  [ -n "$(ls "$RUN"/p93/A_*.jsonl 2>/dev/null)" ] || fail "--nopass 但 $RUN/p93 里没有跨批证人流"
fi

echo "== ②b 现跑跨批证人流（已发表的 $P93TOOL：两条 base＋名册里每条 int 同点各一条）=="
: > "$RUN/log_p93w.txt"
while read -r tb fr md op sl at _rest; do
  case "$tb" in ""|\#*) continue;; esac
  [ "$md" = base ] || continue
  if [ -n "$NO_PASS" ] && [ -s "$RUN/p93/A_base_${tb}_f${fr}.jsonl" ]; then echo "skip ②b A_base_${tb}_f${fr}.jsonl 已存在"; continue; fi
  ( node "$P93TOOL" --tape "$tb" --frames "$fr" --mode base --out "$RUN/p93/A_base_${tb}_f${fr}.jsonl" \
      >>"$RUN/log_p93w.txt" 2>&1; echo "$?" > "$RUN/rc/p93base_${tb}_f${fr}.rc" ) &
  while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
done < "$CASES"
while read -r tb fr md op sl at _rest; do
  case "$tb" in ""|\#*) continue;; esac
  [ "$md" = int ] || continue
  if [ -n "$NO_PASS" ] && [ -s "$RUN/p93/A_int_${op}_${tb}_f${fr}_s${sl}a${at}.jsonl" ]; then echo "skip ②b A_int_${op}_${tb}_f${fr}_s${sl}a${at}.jsonl 已存在"; continue; fi
  ( node "$P93TOOL" --tape "$tb" --frames "$fr" --mode int --op "$op" --slot "$sl" --at "$at" \
      --out "$RUN/p93/A_int_${op}_${tb}_f${fr}_s${sl}a${at}.jsonl" \
      >>"$RUN/log_p93w.txt" 2>&1; echo "$?" > "$RUN/rc/p93int_${op}_${tb}_f${fr}_s${sl}a${at}.rc" ) &
  while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
done < "$CASES"
wait
bad=0
for f in "$RUN"/rc/p93base_*.rc "$RUN"/rc/p93int_*.rc; do
  [ -s "$f" ] || { echo "FAIL ②b 缺跨批证人退出码文件 $f"; bad=1; continue; }
  [ "$(cat "$f")" = "0" ] || { echo "FAIL ②b $(basename "$f" .rc) 退出码 $(cat "$f")（日志 $RUN/log_p93w.txt）"; bad=1; }
done
[ "$bad" = 0 ] || exit 1
echo "PASS ②b 跨批证人流 $(ls "$RUN"/p93/A_*.jsonl | wc -l) 条齐"

echo "== ③ 判据现跑（A 档）=="
python3 "$JUDGE" --dir="$RUN" --pass=A --p93dir="$RUN/p93" --p93pass=A > "$JO" 2>"$RUN/judge_err_A.txt"
rc=$?
[ "$rc" -eq 0 ] || { [ -s "$JO" ] && grep -n "\[FAIL\]" "$JO" | head -5; fail "③ 判据退出码 $rc（FAIL 明细见上，stderr 见 $RUN/judge_err_A.txt）"; }
[ -s "$RUN/judge_err_A.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err_A.txt")"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
grep -q "^  ★C11 " "$JO" || fail "③ 判据报告里没有 C11 跨批证人读数（那条腿没跑）：$(tail -1 "$JO")"
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")）"
if [ -n "${P94_REGEN:-}" ]; then
  echo "note ③ P94_REGEN=1＝判据／电池刚改过，跳过与入库档比对，直接刷新入库档"
elif [ -f evidence/p94_check_out.txt ]; then
  cmpf "$JO" evidence/p94_check_out.txt "③ 判据 stdout 与入库档（判据没改过时才可复算；改过判据用 P94_REGEN=1）"
fi
cp "$JO" evidence/p94_check_out.txt || fail "③ 落不出判据入库档"

echo "== ④ 判据跑 B 档 → 与 A 档逐字节 =="
python3 "$JUDGE" --dir="$RUN" --pass=B --p93dir="$RUN/p93" --p93pass=A > "$JB" 2>"$RUN/judge_err_B.txt" \
  || { grep -n "\[FAIL\]" "$JB" | head -5; fail "④ 判据跑 B 档退出码非零"; }
cmpf "$JO" "$JB" "④ 两档判据 stdout"

if [ -z "$NO_BATT" ]; then
  echo "== ⑤ 变异电池 =="
  python3 "$BATT" --dir="$RUN" > "$BO" 2>"$RUN/batt_err.txt" \
    || fail "⑤ 电池退出码非零（有 BAD 条目，明细见 $BO 与 $RUN/batt_err.txt）"
  [ -s "$RUN/batt_err.txt" ] && fail "⑤ 电池有 stderr：$(head -2 "$RUN/batt_err.txt")"
  grep -q "^\[BAD\] " "$BO" && fail "⑤ 电池档里出现 BAD 格：$(grep -n "^\[BAD\] " "$BO" | head -2)"
  grep -q "BAD 0" "$BO" || fail "⑤ 电池总计的 BAD 不是 0：$(tail -1 "$BO")"
  echo "PASS ⑤ $(tail -1 "$BO")"
if [ -z "${P94_REGEN:-}" ] && [ -f evidence/p94_battery_out.txt ]; then
    cmpf "$BO" evidence/p94_battery_out.txt "⑤ 电池 stdout 与入库档（改过电池用 P94_REGEN=1）"
  fi
  cp "$BO" evidence/p94_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 负面闸门＋跑名册对账＋独立通道复核 =="
grep -q "undefined\|null\|NaN" "$JO" && fail "⑥ 判据报告里出现 undefined／null／NaN（格式化漏洞）"
grep -q "\[FAIL\]" "$JO" && fail "⑥ 判据报告里有 [FAIL] 行"
node -e 'const fs=require("fs"),path=require("path");
  const SS=require(path.join(process.cwd(),"tools","selector_static.js"));
  const dir=process.argv[1],cases=process.argv[2],roster=Number(process.argv[3]);
  const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
  const rows=fs.readFileSync(cases,"utf8").split("\n").filter(l=>l&&!/^#/.test(l)).map(l=>l.trim().split(/\s+/));
  const out=(P,r)=>{const[P_,tb,fr,md,op,sl,at]=[P,...r];
    return md==="base"?P_+"_base_"+tb+"_f"+fr+".jsonl"
      :md==="ctrl"?P_+"_ctrl_"+op+"_"+tb+"_f"+fr+"_s"+sl+"a"+at+".jsonl"
      :md==="int"?P_+"_int_"+op+"_"+tb+"_f"+fr+"_s"+sl+"a"+at+".jsonl":null;};
  const rd=(f)=>fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map(JSON.parse);
  const G={};
  for(const r of rows){ const f=out("A",r); if(!f) throw new Error("名册 mode="+r[2]+" 认不出");
    const L=rd(path.join(dir,f)); const mt=L.find(x=>x.t==="meta"), su=L.find(x=>x.t==="sum");
    if(!mt||!su) throw new Error(f+" 缺 meta/sum");
    if(mt.tape!==r[0]||mt.budget!==Number(r[1])||mt.mode!==r[2]||String(mt.op)!==r[3])
      throw new Error(f+" 文件名的带/预算/模式/op 与流内 meta 不符（名册与读数分家）");
    if(mt.mode!=="base"&&(mt.slot!==Number(r[4])||mt.at!==Number(r[5])))
      throw new Error(f+" 文件名槽/序号与 meta 不符");
    if(mt.rosterN!==roster) throw new Error(f+" 流内 rosterN="+mt.rosterN+" ≠ 自检现算 "+roster+"（名册与采集脱节）");
    const k=mt.tape+"|"+mt.budget; (G[k]=G[k]||{base:[],other:[]})[mt.mode==="base"?"base":"other"].push({f,L,su,mt}); }
  let nBoot=0,nIv=0,nEa=0,nBit5=0;
  for(const k of Object.keys(G)){ const g=G[k];
    if(g.base.length!==1) throw new Error(k+" 组内 base 条数="+g.base.length+"（必须恰有一条）");
    const B=g.base[0], ev=B.L.filter(x=>x.t==="w"), su=B.su;
    // (a) 每笔写入：事件 PC 必须＝静态反汇编的指令起始 PC＋长度，且该站是写形态
    for(const e of ev){ const d=SS.dec(e.ph);
      if(!d||!WR.has((d.mn||"").toLowerCase())) throw new Error(B.f+" "+e.ph.toString(16)+" 静态不是写形态（"+(d?d.text:"解不出")+"）");
      const wpc=parseInt(String(e.wpc).replace(/^ph\$/,""),16); // wpc 是带 ph$ 前缀的字符串，直接 parseInt 得 NaN
      if(wpc!==((e.ph+d.len)&0xfffff)) throw new Error(B.f+" ph$"+e.ph.toString(16)+" 事件 PC="+e.wpc+" ≠ 起始+len="+((e.ph+d.len)&0xfffff).toString(16)+"（反解栏不自洽）");
      nEa++; }
    // (b) Σ 闭合与未反解
    const sn=su.perSite.reduce((a,p)=>a+p.n,0);
    if(sn!==ev.length||sn!==su.busTotal) throw new Error(k+" Σ站.n="+sn+" 事件="+ev.length+" busTotal="+su.busTotal+" 不闭合");
    if(su.unresolved) throw new Error(k+" 未反解="+su.unresolved);
    // (c) boot 清块：恰 7 笔 0xff->0x00 覆盖七槽
    const bc=su.perSite.find(p=>p.ph==="ph$1d7fb");
    if(!bc||bc.n!==7) throw new Error(k+" boot 清块站读数="+JSON.stringify(bc&&bc.n)+"（应 7 笔）");
    if(JSON.stringify(bc.trans)!=="{\"0xff->0x00\":7}") throw new Error(k+" boot 清块转移="+JSON.stringify(bc.trans));
    if(Object.keys(bc.slots).length!==7) throw new Error(k+" boot 清块槽数="+Object.keys(bc.slots).length);
    nBoot+=bc.n;
    // (d) bit5 写手分两条读数（与判据 C9 同口径）：运行期剔掉 boot 别名族后
    //     置位只有 ph$188aa、清位只有 ph$188b8，且两者都只落 $42；boot 别名族自己覆盖七字节
    const rt=ev.filter(e=>e.ph!==0x1d7fb);
    const set5=new Set(rt.filter(e=>!((e.pre>>5)&1)&&((e.post>>5)&1)).map(e=>"ph$"+e.ph.toString(16).padStart(5,"0")));
    const clr5=new Set(rt.filter(e=>((e.pre>>5)&1)&&!((e.post>>5)&1)).map(e=>"ph$"+e.ph.toString(16).padStart(5,"0")));
    if([...set5].sort().join()!=="ph$188aa") throw new Error(k+" 运行期 bit5 置位站="+[...set5]+" 不是只有 ph$188aa");
    if([...clr5].sort().join()!=="ph$188b8") throw new Error(k+" 运行期 bit5 清位站="+[...clr5]+" 不是只有 ph$188b8");
    const rt5=rt.filter(e=>((e.pre^e.post)>>5)&1);
    if(new Set(rt5.map(e=>e.ea)).size!==1||!rt5.every(e=>e.ea===0x42)||!rt5.length)
      throw new Error(k+" 运行期 bit5 动过的字节集合="+JSON.stringify([...new Set(rt5.map(e=>e.ea))])+"（应只有 $42）");
    nBit5+=rt5.length;
    // (e) 干预档：iv 之后该字节的写数（不经判据，直接从 raw 数）
    for(const it of g.other){ if(it.mt.mode!=="int") continue; nIv++;
      const iv=it.su.iv; if(!iv) throw new Error(it.f+" 干预没落地");
      const pw=it.L.filter(x=>x.t==="w"&&x.f>iv.f&&x.ea===iv.addr);
      const sumPw=Object.values(it.su.postWindowWritesToIVByte||{}).reduce((a,b)=>a+b,0);
      if(pw.length!==sumPw) throw new Error(it.f+" iv 之后该字节写：raw "+pw.length+" ≠ 登记 "+sumPw);
      if(it.mt.op==="setb5"&&pw.length) throw new Error(it.f+" setb5 之后该字节又被写了 "+pw.length+" 笔（与登记读数冲突，须复核）");
      }
  }
  console.log("PASS ⑥ 名册 "+rows.length+" 条逐条对上（rosterN 现算对账）＋"+Object.keys(G).length+" 组 Σ 闭合＋"
    +nBoot+" 笔 boot 清块＋"+nEa+" 笔写入的起始PC/事件PC 由静态反汇编独立反查＋bit5 动过 "+nBit5
    +" 笔（置/清站唯一）＋"+nIv+" 个干预点 iv 之后写数独立复核");' "$RUN" "$CASES" "$ROSTER" \
  || fail "⑥ 独立通道复核不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b94 checksums（入库件 sha256 ＋ input: 钉外部输入 sha256；由 evidence/p94_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$JUDGE" "$BATT" evidence/p94_runs.sh "$CASES" \
    evidence/p5b94_gate3c_writers.md evidence/p94_check_out.txt evidence/p94_battery_out.txt
  for tb in $(awk '!/^[[:space:]]*#/ && NF{print $1}' "$CASES" | sort -u); do
    echo "input: $(sha256sum "tapes/$tb.json" | cut -d" " -f1)  tapes/$tb.json（观测带原件；换带＝换读数，判据 C10 逐条现算）"
  done
  while read -r tb fr md op sl at _rest; do
    case "$tb" in ""|\#*) continue;; esac
    a="$(outname A "$tb" "$fr" "$md" "$op" "$sl" "$at")"
    echo "input: $(sha256sum "$RUN/$a" | cut -d" " -f1)  $a（A 档写手账原始流，现产流不入库；②步 A/B 两跑逐字节相同可复算；行内不带输出目录路径）"
  done < "$CASES"
  while read -r tb fr md op sl at _rest; do
    case "$tb" in ""|\#*) continue;; esac
    [ "$md" = base ] || continue
    echo "input: $(sha256sum "$RUN/p93/A_base_${tb}_f${fr}.jsonl" | cut -d" " -f1)  A_base_${tb}_f${fr}.jsonl（②b 现跑的 P5b93 base 流＝判据 C11 跨批证人；行内不带输出目录路径）"
  done < "$CASES"
} > "$CS".new || fail "⑦ 写不出 checksums"
mv "$CS".new "$CS" || fail "⑦ 换不出 checksums"
while read -r h p; do [ "${h:0:1}" = "#" ] && continue; [ "${h:0:6}" = "input:" ] && continue
  got=$(sha256sum "$p" 2>/dev/null | cut -d " " -f1)
  [ "$got" = "$h" ] || fail "⑦ $p sha 不等（登记 $h 实算 ${got:-读不到}）"
done < "$CS"
NIN=$(grep -c "^input:" "$CS")
NTB=$(awk '! /^[[:space:]]*#/ && NF{print $1}' "$CASES" | sort -u | wc -l)
NBASE=$(awk '!/^[[:space:]]*#/ && $3=="base"' "$CASES" | wc -l)
WANT=$(( $(ncase "$CASES") + NTB + NBASE ))
[ "$NIN" = "$WANT" ] || fail "⑦ input: 只有 $NIN 条，应为 $WANT 条＝跑名册 $(ncase "$CASES")＋独立带 $NTB＋base 行跨批证人 $NBASE；少哪类说明那条登记腿整段没跑"
echo "PASS ⑦ checksums 自对账（$(wc -l < "$CS") 行，含 $NIN 条 input:＝流 $(ncase "$CASES")＋独立带 $NTB＋跨批证人 $NBASE）"

echo "== ⑧ 收尾 =="
echo "ALL STEPS PASS rc=0  （输出目录 $RUN）"
