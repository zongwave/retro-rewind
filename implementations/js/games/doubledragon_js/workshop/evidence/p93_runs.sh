#!/usr/bin/env bash
# P5b93 验收跑（七步）：扫描门 `$003C,x` bit5 定点干预的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
#   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 区零改动零 stage。
#   ① 五件脚本语法自检＋采集器 --selfcheck（七门点字节形态＋四条变换件体逐指令核对
#      ＋15 挂点签名全 PRG 唯一＋JSR$80AD 唯一 caller）＋名册可解
#   ② 跑名册 N 条两跑（A/B 档并发），逐 case A 与 B 逐字节（确定性主证人；现产流不入库）
#   ③ 判据现跑 A 档 FAIL=0，stdout 与入库档逐字节
#   ④ 判据跑 B 档 → 与 A 档 stdout 逐字节
#   ⑤ 变异电池现跑与入库档逐字节＋BAD=0＋总计行钉住
#   ⑥ 负面闸门（无 err／报告无 [FAIL]／无 undefined|null|NaN）＋跑名册逐条对账＋
#      案例选取复核（p93_case_scan.py：int 落点必须等于 R0/R1/R2/R3 推导，不是手挑）＋
#      独立通道复核（不经判据直接从 raw 核：Δ拍数=0、干预点读数只差 bit5、base 句柄→内核表无混合、
#      setb5 案例 base 侧当拍确有 Δ≠0 的坐标写回且 int 侧写回与内核一起消失）
#   ⑦ checksums 自对账：input: 钉录像带与 A 档每条流（固定文件名，不含输出目录路径）
# ★每一步失败分支必须自带原因文案（P5b81..91 教训：没读到东西的 0 与读到且干净的 0 长得一样）
# 用法: bash evidence/p93_runs.sh [输出目录=/tmp/p93_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 A/B 档流（改判据后快速复跑）；--nobatt＝跳过电池
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p93_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p93_acc
JOBS="${P93_JOBS:-6}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p93_bit5_motion.js
JUDGE=evidence/p93_motion_check.py
BATT=evidence/p93_battery.py
CASES=evidence/p93_caseset.txt
CS=evidence/p93_checksums.txt
JO="${RUN}/p93_check_out_A.txt"; JB="${RUN}/p93_check_out_B.txt"
BO="${RUN}/p93_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
ncase(){ grep -vc '^\s*\(#\|$\)' "$1"; }
outname(){ local P="$1" tb="$2" fr="$3" md="$4" op="$5" sl="$6" at="$7"
  case "$md" in
    base) echo "${P}_base_${tb}_f${fr}.jsonl";;
    ctrl) echo "${P}_ctrl_${tb}_f${fr}_s${sl}a${at}.jsonl";;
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
    [ "$md" = int ] && args+=(--op "$op")
    [ "$md" = base ] || args+=(--slot "$sl" --at "$at")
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

echo "== ① 脚本自检＋挂点字节形态＋签名唯一＋唯一 caller＋名册可解 =="
SCAN=evidence/p93_case_scan.py
for f in "$TOOL" "$JUDGE" "$BATT" "$SCAN" evidence/p93_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
node tools/p93_bit5_motion.js --selfcheck \
  || fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"
[ -s "$CASES" ] || fail "① 跑名册 $CASES 不存在或为空"
[ "$(ncase "$CASES")" -ge 4 ] || fail "① 跑名册有效行只有 $(ncase "$CASES") 条（至少要有 base+ctrl+int 三种模式）"
awk '!/^[[:space:]]*#/ && NF{ if(NF!=6) { print "① 名册第 "NR" 行字段数="NF"（应为 6）: "$0; bad=1 } } END{ exit bad }' "$CASES" \
  || fail "① 跑名册有行的列数不是 6（带 帧预算 模式 op 槽 门读序号；base 行用 - 占位）"
grep -q "^tape_fuzz_long 2600 base " "$CASES" || fail "① 名册里缺 tape_fuzz_long 的 base 行（C6 的预言表要靠它）"
echo "PASS ① 五件脚本语法自检＋名册 $(ncase "$CASES") 条、列数齐"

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
fi

echo "== ③ 判据现跑（A 档）=="
python3 "$JUDGE" --dir="$RUN" --pass=A > "$JO" 2>"$RUN/judge_err_A.txt"
rc=$?
[ "$rc" -eq 0 ] || { [ -s "$JO" ] && grep -n "\[FAIL\]" "$JO" | head -5; fail "③ 判据退出码 $rc（FAIL 明细见上，stderr 见 $RUN/judge_err_A.txt）"; }
[ -s "$RUN/judge_err_A.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err_A.txt")"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")）"
[ -f evidence/p93_check_out.txt ] && cmpf "$JO" evidence/p93_check_out.txt "③ 判据 stdout 与入库档"
cp "$JO" evidence/p93_check_out.txt || fail "③ 落不出判据入库档"

echo "== ④ 判据跑 B 档 → 与 A 档逐字节 =="
python3 "$JUDGE" --dir="$RUN" --pass=B > "$JB" 2>"$RUN/judge_err_B.txt" \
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
  [ -f evidence/p93_battery_out.txt ] && cmpf "$BO" evidence/p93_battery_out.txt "⑤ 电池 stdout 与入库档"
  cp "$BO" evidence/p93_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 负面闸门＋跑名册对账＋独立通道复核 =="
grep -q "undefined\|null\|NaN" "$JO" && fail "⑥ 判据报告里出现 undefined／null／NaN（格式化漏洞）"
grep -q "\[FAIL\]" "$JO" && fail "⑥ 判据报告里有 [FAIL] 行"
python3 "$SCAN" --dir="$RUN" --pass=A > "$RUN/p93_case_scan_out.txt" 2>"$RUN/scan_err.txt" \
  || { grep -n "^\[FAIL\]" "$RUN/p93_case_scan_out.txt" | head -3; fail "⑥ 案例选取复核不过（int 落点不等于 R0/R1/R2/R3 推导）"; }
[ -s "$RUN/scan_err.txt" ] && fail "⑥ 选取器有 stderr 输出：$(head -2 "$RUN/scan_err.txt")"
grep -q "候选集复核 FAIL=0" "$RUN/p93_case_scan_out.txt" || fail "⑥ 选取器总计行里没有 FAIL=0：$(tail -1 "$RUN/p93_case_scan_out.txt")"
echo "PASS ⑥ 案例落点等于 R0/R1/R2/R3 推导（$(grep -c "名册对上 R3" "$RUN/p93_case_scan_out.txt") 组）"
node -e 'const fs=require("fs"),path=require("path");
  const dir=process.argv[1],cases=process.argv[2];
  const rows=fs.readFileSync(cases,"utf8").split("\n").filter(l=>l&&!/^#/.test(l)).map(l=>l.trim().split(/\s+/));
  const out=(P,r)=>{const[P_,tb,fr,md,op,sl,at]=[P,...r];
    return md==="base"?P_+"_base_"+tb+"_f"+fr+".jsonl"
      :md==="ctrl"?P_+"_ctrl_"+tb+"_f"+fr+"_s"+sl+"a"+at+".jsonl"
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
    const k=mt.tape+"|"+mt.budget; (G[k]=G[k]||{base:[],int:[],ctrl:[]})[mt.mode==="int"?"int":mt.mode].push({f,L,su,mt}); }
  let nInt=0, nT=0;
  for(const k of Object.keys(G)){ const g=G[k];
    if(g.base.length!==1) throw new Error(k+" 组内 base 条数="+g.base.length+"（必须恰有一条）");
    const B=g.base[0], bk=new Set(B.L.filter(x=>x.t==="k").map(x=>x.tk+":"+x.s));
    const tab={};
    for(const o of B.L.filter(x=>x.t==="r")){ const c=tab[o.h]=tab[o.h]||[0,0]; c[0]++; if(bk.has(o.tk+":"+o.s)) c[1]++; }
    const mixed=Object.keys(tab).filter(h=>tab[h][1]!==0&&tab[h][1]!==tab[h][0]);
    if(mixed.length) throw new Error(k+" base 的句柄→同拍内核表有混合句柄 "+mixed.join(",")+"（C6 的预言表失去资格）");
    for(const it of g.int){ nInt++;
      if(it.su.ticks!==B.su.ticks) throw new Error(it.f+" Δ拍数="+((it.su.ticks)-(B.su.ticks))+"（干预改动了扫描环的拍数，时间轴不再是同一条）");
      const iv=it.su.iv; if(!iv) throw new Error(it.f+" 干预没落地");
      const gi=B.L.findIndex(x=>x.t==="g"&&x.tk===iv.tk&&x.s===iv.s&&x.i===iv.i);
      const gj=it.L.findIndex(x=>x.t==="g"&&x.tk===iv.tk&&x.s===iv.s&&x.i===iv.i);
      if(gi<0||gj<0) throw new Error(it.f+" base 或 int 侧找不到干预那次门读");
      const a=B.L[gi].v,b=it.L[gj].v;
      if((a^b)!==0x20) throw new Error(it.f+" 干预点读数 base $"+a.toString(16)+" int $"+b.toString(16)+" 差的不是 bit5");
      const exp=it.mt.op==="clrb5"?[1,0]:[0,1];
      if((((a>>5)&1)!==exp[0])||(((b>>5)&1)!==exp[1])) throw new Error(it.f+" 干预方向与 op 不符");
      const rb=B.L.filter(x=>x.t==="r"&&x.tk===iv.tk&&x.s===iv.s).length;
      const ri=it.L.filter(x=>x.t==="r"&&x.tk===iv.tk&&x.s===iv.s).length;
      const want=it.mt.op==="clrb5"?[rb+1,ri]:[rb-1,ri];
      if(want[0]!==want[1]) throw new Error(it.f+" 当拍该槽路由 base "+rb+"→int "+ri+"，预测 "+want[0]);
      // ★位移输出腿（不经判据，直接从 raw 数）
      const bK=B.L.filter(x=>x.t==="k"&&x.tk===iv.tk&&x.s===iv.s);
      const iK=it.L.filter(x=>x.t==="k"&&x.tk===iv.tk&&x.s===iv.s);
      const bT=B.L.filter(x=>x.t==="T"&&x.arm===1&&x.tk===iv.tk&&x.s===iv.s);
      const iT=it.L.filter(x=>x.t==="T"&&x.arm===1&&x.tk===iv.tk&&x.s===iv.s);
      if(it.mt.op==="setb5"){
        if(bK.length!==1||bK[0].d<=0) throw new Error(it.f+" base 当拍内核入口 "+JSON.stringify(bK)+" 不是恰一条 d>0");
        if(!bT.some(x=>x.delta!==0)) throw new Error(it.f+" base 当拍该槽没有 Δ≠0 的写回＝挡掉的东西没有位移内容");
        if(iK.length) throw new Error(it.f+" setb5 后当拍仍有内核入口 "+iK.length+" 条");
        if(iT.length) throw new Error(it.f+" setb5 后当拍仍有写回 "+iT.length+" 条");
        nT++; }
      else {
        if(bT.length) throw new Error(it.f+" clrb5 案例 base 侧当拍本就有写回 "+bT.length+" 条");
        if(iK.length&&iK[0].d>0&&!iT.length) throw new Error(it.f+" clrb5 放行后内核 d>0 却无写回");
        if(iK.length&&iK[0].d===0&&iT.length) throw new Error(it.f+" clrb5 放行后内核 d=0 却有写回（与 d=0 早退矛盾）"); } }
  }
  console.log("PASS ⑥ 名册 "+rows.length+" 条逐条对上＋"+Object.keys(G).length+" 组句柄表无混合＋"+nInt+" 个干预点独立复核（Δ拍数=0／读数只差 bit5／当拍路由按预测增减）,其中 "+nT+"/"+nInt+" 个干预点的当拍位移输出（坐标写回）与预测一致");' "$RUN" "$CASES" \
  || fail "⑥ 独立通道复核不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b93 checksums（入库件 sha256 ＋ input: 钉外部输入 sha256；由 evidence/p93_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$JUDGE" "$BATT" "$SCAN" evidence/p93_runs.sh "$CASES" \
    evidence/p5b93_bit5_motion.md evidence/p93_check_out.txt evidence/p93_battery_out.txt
  for tb in $(awk '!/^[[:space:]]*#/ && NF{print $1}' "$CASES" | sort -u); do
    echo "input: $(sha256sum "tapes/$tb.json" | cut -d" " -f1)  tapes/$tb.json（观测带原件；换带＝换读数，判据 C9 逐条现算）"
  done
  while read -r tb fr md op sl at _rest; do
    case "$tb" in ""|\#*) continue;; esac
    a="$(outname A "$tb" "$fr" "$md" "$op" "$sl" "$at")"
    echo "input: $(sha256sum "$RUN/$a" | cut -d" " -f1)  $a（A 档原始事件流，现产流不入库；②步 A/B 两跑逐字节相同可复算；行内不带输出目录路径）"
  done < "$CASES"
} > "$CS".new || fail "⑦ 写不出 checksums"
mv "$CS".new "$CS" || fail "⑦ 换不出 checksums"
while read -r h p; do [ "${h:0:1}" = "#" ] && continue; [ "${h:0:6}" = "input:" ] && continue
  got=$(sha256sum "$p" 2>/dev/null | cut -d" " -f1)
  [ "$got" = "$h" ] || fail "⑦ $p sha 不等（登记 $h 实算 ${got:-读不到}）"
done < "$CS"
echo "PASS ⑦ checksums 自对账（$(wc -l < "$CS") 行，含 $(grep -c "^input:" "$CS") 条 input:）"

echo "== ⑧ 收尾 =="
echo "ALL STEPS PASS rc=0  （输出目录 $RUN）"
