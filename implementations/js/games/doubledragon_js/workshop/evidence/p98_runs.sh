#!/usr/bin/env bash
# P5b98 验收跑（八步）：第 0 层返回址（rp）取证的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，候选派发模型措辞不动，不接 Game::tick()，
#   implementations/rust/** 零改动，golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 采集器静态自检＋四件语法＋跑名册可解
#   ② 三条带 A/B 两跑逐字节（现产流确定性主证人；现产流不入库）
#   ②c 现产流→通道件（裁剪器 V1/V8..V14 闸门；A/B 两档各出件；对照件＝已入库的 P5b97 通道件）
#   ②d A 档通道件落入库位 evidence/p98_dist7_rp_channel_<带>.jsonl（与 $RUN 逐字节）
#   ③ 判据现跑 A 档 FAIL=0＋rp 归属腿／互证腿／跨批腿读数在位，stdout 落入库档
#   ④ 判据跑 B 档 → 与 A 档 stdout 逐字节
#   ⑤ 变异电池现跑＋BAD=0＋总计行整行钉住
#   ⑥ 独立通道复核（不经判据：从 v2 现产流的**整数** ra／phRa ＋ ROM 现解码复算 ret 站键、
#      JSR 目标、caller 例程名、站表笔数与 Σret、配对结论、unfed 计数）
#   ⑦ checksums 自对账：input: 钉录像带＋A 档三条现产流
# ★每一步失败分支必须自带原因文案
# 用法: bash evidence/p98_runs.sh [输出目录=/tmp/p98_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 A/B 档流与通道件；--nobatt＝跳过电池
#   环境变量 P98_REGEN=1＝判据／电池刚改过时刷新两个 stdout 入库档
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p98_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p98_acc
JOBS="${P98_JOBS:-2}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p98_dist7_rp_stream.js
CHT=tools/p98_dist7_rp_channel.js
JUDGE=evidence/p98_dist7_rp_check.py
BATT=evidence/p98_battery.py
BANDS=evidence/p98_bandset.txt
CS=evidence/p98_checksums.txt
JO="${RUN}/p98_check_out_A.txt"; JB="${RUN}/p98_check_out_B.txt"
BO="${RUN}/p98_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^\s*\(#\|$\)' "$1"; }
stream(){ printf '%s_%s_f%s.jsonl' "$1" "$2" "$3"; }              # <档> <带> <预算>
chan(){   printf '%s_dist7_rp_channel_%s.jsonl' "$1" "$2"; }      # <档> <带>
echo "== ① 采集器自检＋语法＋跑名册可解 =="
SC_OUT="$(node "$TOOL" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
printf '%s\n' "$SC_OUT" | grep -q "签名 15/15 全库唯一" || fail "① 自检报告里没有签名 15/15 唯一这条腿"
printf '%s\n' "$SC_OUT" | grep -q "caller 唯一 ph\$08065" || fail "① 自检报告里没有 JSR \$80AD caller 唯一这条腿"
printf '%s\n' "$SC_OUT" | grep -q "rp 名册" || fail "① 自检报告里没有 rp 名册这条腿（本批新增的通道③④出处）"
for f in "$TOOL" "$CHT" "$JUDGE" "$BATT" evidence/p98_runs.sh; do
  case "$f" in
    *.js) node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py) python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *.sh) bash -n "$f" || fail "$f 语法自检不过";;
    *)    fail "不认识的后缀：$f";;
  esac
done
[ -s "$BANDS" ] || fail "① 跑名册 $BANDS 不存在或为空"
[ "$(nb "$BANDS")" -eq 3 ] || fail "① 跑名册有效行应为 3 条（三条带），实为 $(nb "$BANDS")"
awk '!/^[[:space:]]*#/ && NF{ if(NF!=3) { print "① 名册第 "NR" 行字段数="NF"（应为 3）: "$0; bad=1 }
     if($3!="0") { print "① 名册第 "NR" 行第三列应为 0（本批跨工具证人＝已入库的 P5b97 通道件，不另跑流）: "$0; bad=1 } } END{ exit bad }' "$BANDS" \
  || fail "① 跑名册列数或跨工具标记不合法（带 帧预算 跨工具标记）"
echo "PASS ① 自检 PASS＋四件语法过＋跑名册 $(nb "$BANDS") 条合法"

if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑（并发 $JOBS）=="
  while read -r tb fr m _rest; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "tapes/$tb.json" ] || fail "② 名册里的 $tb 在 tapes/ 里读不到"
    for P in A B; do
      o="$(stream "$P" "$tb" "$fr")"
      ( node "$TOOL" --tape "$tb" --frames "$fr" --out "$RUN/$o" >>"$RUN/log_$P.txt" 2>&1
        echo "$?" > "$RUN/rc/${o}.rc" ) &
      while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
    done
  done < "$BANDS"
  wait
  bad=0
  for f in "$RUN"/rc/[AB]_*.rc; do
    [ -s "$f" ] || { echo "FAIL ② 缺退出码文件 $f"; bad=1; continue; }
    [ "$(cat "$f")" = "0" ] || { echo "FAIL ② $(basename "$f" .rc) 退出码 $(cat "$f")（日志 $RUN/log_A.txt／log_B.txt）"; bad=1; }
  done
  [ "$bad" = 0 ] || exit 1
  while read -r tb fr _m _rest; do
    case "$tb" in ""|\#*) continue;; esac
    cmpf "$RUN/$(stream A "$tb" "$fr")" "$RUN/$(stream B "$tb" "$fr")" "② $tb 现产流 A/B 逐字节"
  done < "$BANDS"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的流）=="
  while read -r tb fr _m _rest; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "$RUN/$(stream A "$tb" "$fr")" ] || fail "--nopass 但缺 $RUN/$(stream A "$tb" "$fr")"
  done < "$BANDS"
fi

echo "== ②c 现产流→通道件（裁剪器 V1/V8..V14；对照件＝已入库 P5b97）=="
while read -r tb fr _m _rest; do
  case "$tb" in ""|\#*) continue;; esac
  [ -s "evidence/p97_dist7_channel_${tb}.jsonl" ] || fail "②c 缺已入库的 P5b97 对照件（V8 没有证人）：evidence/p97_dist7_channel_${tb}.jsonl"
  for P in A B; do
    co="$(chan "$P" "$tb")"
    node "$CHT" --from "$RUN/$(stream "$P" "$tb" "$fr")" \
      --p97 "evidence/p97_dist7_channel_${tb}.jsonl" --out "$RUN/$co" >"$RUN/log_ch_${P}_${tb}.txt" 2>&1 \
      || { head -6 "$RUN/log_ch_${P}_${tb}.txt"; fail "②c 裁剪器给 $tb（$P 档）的 V 闸门不过（上面是原因）"; }
    grep -q "^wrote " "$RUN/log_ch_${P}_${tb}.txt" || fail "②c $co 没写出件（日志见 $RUN/log_ch_${P}_${tb}.txt）"
    grep -q "bad=0/none=0/结论与 v1 不符=0" "$RUN/log_ch_${P}_${tb}.txt" \
      || fail "②c $co 的内核配对或与 v1 的结论对拍不干净：$(head -1 "$RUN/log_ch_${P}_${tb}.txt")"
  done
  cmpf "$RUN/$(chan A "$tb")" "$RUN/$(chan B "$tb")" "②c $tb 通道件 A/B 逐字节"
done < "$BANDS"
echo "PASS ②c 通道件 $(ls "$RUN"/*_dist7_rp_channel_*.jsonl | wc -l) 条齐"

echo "== ②d A 档通道件落入库位（evidence/p98_dist7_rp_channel_<带>.jsonl）=="
while read -r tb fr _m _rest; do
  case "$tb" in ""|\#*) continue;; esac
  src="$RUN/$(chan A "$tb")"; dst="evidence/p98_dist7_rp_channel_${tb}.jsonl"
  [ -s "$src" ] || fail "②d 缺 $src（②c 没出件）"
  if [ -z "${P98_REGEN:-}" ] && [ -f "$dst" ]; then
    cmpf "$src" "$dst" "②d $tb 通道件与入库档（裁剪器没改过时才可复算；改过用 P98_REGEN=1）"
  fi
  cp "$src" "$dst" || fail "②d 落不出入库通道件 $dst"
  cmpf "$src" "$dst" "②d $tb 入库通道件 ⇄ $RUN A 档（行内不含输出目录路径，落库后仍逐字节相同）"
done < "$BANDS"
echo "PASS ②d 入库通道件 $(ls evidence/p98_dist7_rp_channel_tape_*.jsonl 2>/dev/null | wc -l) 条齐"

echo "== ③ 判据现跑（A 档）=="
python3 "$JUDGE" --dir="$RUN" --pass=A > "$JO" 2>"$RUN/judge_err_A.txt"
rc=$?
[ "$rc" -eq 0 ] || { [ -s "$JO" ] && grep -n "\[FAIL\]" "$JO" | head -6; fail "③ 判据退出码 $rc（FAIL 明细见上，stderr 见 $RUN/judge_err_A.txt）"; }
[ -s "$RUN/judge_err_A.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err_A.txt")"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
for leg in L0.keyFormula L1.retsOne L1.retStation L2.kcallTab L2.kcallSum L2.win.pub L3.chan L3.pairsSum L4.unfed X97.kSeq C.retUnion; do
  grep -q "$leg" "$JO" || fail "③ 判据报告里没有 $leg 这条腿（没跑＝不算交付）"
done
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")；rp 腿 $(grep -c '\[OK\]' "$JO") 条）"
if [ -n "${P98_REGEN:-}" ]; then
  echo "note ③ P98_REGEN=1＝判据／电池刚改过，跳过与入库档比对，直接刷新入库档"
elif [ -f evidence/p98_check_out.txt ]; then
  cmpf "$JO" evidence/p98_check_out.txt "③ 判据 stdout 与入库档（判据没改过时才可复算；改过判据用 P98_REGEN=1）"
fi
cp "$JO" evidence/p98_check_out.txt || fail "③ 落不出判据入库档"

echo "== ④ 判据跑 B 档 → 与 A 档逐字节 =="
python3 "$JUDGE" --dir="$RUN" --pass=B > "$JB" 2>"$RUN/judge_err_B.txt" \
  || { grep -n "\[FAIL\]" "$JB" | head -6; fail "④ 判据跑 B 档退出码非零"; }
cmpf "$JO" "$JB" "④ 两档判据 stdout"

if [ -z "$NO_BATT" ]; then
  echo "== ⑤ 变异电池 =="
  python3 "$BATT" --dir="$RUN" > "$BO" 2>"$RUN/batt_err.txt" \
    || fail "⑤ 电池退出码非零（有 BAD／THROW 条目，明细见 $BO 与 $RUN/batt_err.txt）"
  [ -s "$RUN/batt_err.txt" ] && fail "⑤ 电池有 stderr：$(head -2 "$RUN/batt_err.txt")"
  grep -q "^\[BAD\] \|^\[THROW\] " "$BO" && fail "⑤ 电池档里出现 BAD／THROW 格：$(grep -n "^\[BAD\] \|^\[THROW\] " "$BO" | head -2)"
  grep -q "BAD 0" "$BO" || fail "⑤ 电池总计的 BAD 不是 0：$(tail -1 "$BO")"
  grep -q "THROW 0" "$BO" || fail "⑤ 电池总计的 THROW 不是 0：$(tail -1 "$BO")"
  # 总计行整行钉住（格型增减要连着改本钉；分类计数全零也照打，不靠"缺项＝零"）
  [ "$(tail -1 "$BO")" = "总计 格=45 BASE 1 CAUGHT 41 REGISTER 1 VACUOUS 2 THROW 0 BAD 0" ] \
    || fail "⑤ 电池总计行与钉不符：$(tail -1 "$BO")"
  echo "PASS ⑤ $(tail -1 "$BO")"
  if [ -z "${P98_REGEN:-}" ] && [ -f evidence/p98_battery_out.txt ]; then
    cmpf "$BO" evidence/p98_battery_out.txt "⑤ 电池 stdout 与入库档（改过电池用 P98_REGEN=1）"
  fi
  cp "$BO" evidence/p98_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 独立通道复核（不经判据）=="
grep -q "undefined\|NaN" "$JO" && fail "⑥ 判据报告里出现 undefined／NaN（格式化漏洞）"
node -e '
const fs=require("fs"),path=require("path");
const SS=require(path.join(process.cwd(),"tools","selector_static.js"));
const RUN=process.argv[1],BANDS=process.argv[2];
const rd=(f)=>fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map(JSON.parse);
const rows=fs.readFileSync(BANDS,"utf8").split("\n").filter(l=>l&&!/^#/.test(l.trim())).map(l=>l.trim().split(/\s+/));
const P=SS.P,PRGM=P.length-1,KER=0x9e38;
const raS=(n)=>"ret$"+(n&0xffff).toString(16).padStart(4,"0");
const phS=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
let TW=0,TK=0,TKS=0,TKEY=0,TUNFED=0;
for(const [tb,fr] of rows){
  const S=rd(path.join(RUN,"A_"+tb+"_f"+fr+".jsonl")).filter(e=>e.t==="w"||e.t==="k");
  const C=rd(path.join("evidence","p98_dist7_rp_channel_"+tb+".jsonl"));
  const meta=C[0],CH=C.slice(1);
  const cw=CH.filter(r=>r.t==="w"),ck=CH.filter(r=>r.t==="k");
  const sw=S.filter(e=>e.t==="w"),sk=S.filter(e=>e.t==="k");
  // (a) 件＝源流的投影：条数与事件序号必须一致（裁剪器只做归属与 rp 字段，不许丢事件）
  if(cw.length!==sw.length||ck.length!==sk.length)
    throw new Error(tb+" 通道件行数 写"+cw.length+"/内核"+ck.length+" ≠ 源流 写"+sw.length+"/内核"+sk.length);
  if(sw.map(e=>e.i).join()!==cw.map(r=>r.i).join()) throw new Error(tb+" 写行事件序号序列与源流不等（丢事件或重排）");
  if(sk.map(e=>e.i).join()!==ck.map(r=>r.i).join()) throw new Error(tb+" 内核行事件序号序列与源流不等");
  // (b) 每笔写独立复算：站址 ROM 现解码＝sta 绝对,X 且基址 $0316；ea=(0x316+X)&0xffff＝落点
  let nFill=0; const fillSlots=new Set();
  const bySrc=new Map(); for(const e of sw) bySrc.set(e.i,e);
  for(const r of cw){
    const w=bySrc.get(r.i); if(!w) throw new Error(tb+" 写行 i="+r.i+" 在源流里没有对应事件");
    const ph=parseInt(r.ip.slice(3),16), d=SS.dec(ph);
    if(!d||d.mn!=="sta") throw new Error(tb+" 站 "+r.ip+" 现解码不是 sta（实为 "+(d?d.text:"解不动")+"）");
    if(r.ip==="ph$1fd7b"){
      if(d.md!=="J"||d.zp!==0x0004) throw new Error(tb+" 填充站现解码不是 sta ($4),Y（实为 "+d.text+"）");
      if(r.post!==0) throw new Error(tb+" 填充站 i="+r.i+" 写非 0："+r.post);
      nFill++; fillSlots.add(r.slot);
    }else{
      if(d.md!=="A"||d.abs!==0x0316) throw new Error(tb+" 站 "+r.ip+" 现解码不是 sta $0316,X（实为 "+d.text+"）");
      const ea=(0x0316+w.x)&0xffff;
      if(ea!==parseInt(r.cell.slice(1),16)) throw new Error(tb+" i="+r.i+" 用 X="+(w.x&0xff)+" 复算 ea=$"+ea.toString(16)+" ≠ 件内落点 "+r.cell);
    }
  }
  if(nFill!==7||fillSlots.size!==7) throw new Error(tb+" 填充站现算 "+nFill+" 笔／覆盖 "+fillSlots.size+" 槽，应为 7 笔覆盖七槽");
  // (c) ★rp 键独立复算（不经裁剪器格式化）：源流整数 ra／phRa ⇒ 键；phRa 处操作码＝$20；
  //     JSR 逻辑址＝ra−2；ROM 里的 JSR 目标＝tgtPh 反解出的逻辑址；内核行目标必须＝$9E38
  const srcK=new Map(); for(const e of sk) srcK.set(e.i,e);
  const kcallHist={};
  for(const r of CH){
    const e=r.t==="w"?bySrc.get(r.i):srcK.get(r.i);
    if(!e) throw new Error(tb+" "+r.t+" 行 i="+r.i+" 源流里没有");
    const key=raS(e.ra)+"@"+phS(e.phRa);
    if(key!==r.key) throw new Error(tb+" i="+r.i+" 用源流整数复算的 ret 站键 "+key+" ≠ 件内 "+r.key);
    TKEY++;
    const op=P[e.phRa&PRGM]&0xff;
    if(op!==0x20) throw new Error(tb+" i="+r.i+" phRa="+phS(e.phRa)+" 处操作码＝$"+op.toString(16)+"，不是 JSR 的 $20");
    const tgt=P[(e.phRa+1)&PRGM]|(P[(e.phRa+2)&PRGM]<<8);   // ROM 里那条 JSR 的操作数＝逻辑目标址
    if(r.t==="k"){
      if(tgt!==KER) throw new Error(tb+" 内核 i="+r.i+" ROM 里的 JSR 目标＝$"+tgt.toString(16)+" ≠ $9e38");
      kcallHist[r.key]=(kcallHist[r.key]||0)+1;
    }else if(e.tgtPh>=0){
      const rt2=SS.routineAt(e.tgtPh);
      const got=rt2?rt2.name:null;
      if(got!==r.tgtLab) throw new Error(tb+" i="+r.i+" JSR 目标现查例程 "+String(got)+" ≠ 件内 tgtLab "+String(r.tgtLab));
    }
    const rt=SS.routineAt(e.phRa);
    if(!rt||rt.name!==r.jsrLab) throw new Error(tb+" i="+r.i+" 现查 JSR 址所在例程 "+(rt?rt.name:"查无")+" ≠ 件内 jsrLab "+r.jsrLab);
    if(r.t==="k"){
      const kc=meta.kcallers[r.key];
      if(!kc) throw new Error(tb+" 内核 i="+r.i+" 的 caller 站 "+r.key+" 不在 meta.kcallers");
      if(kc.callerRout!==rt.name) throw new Error(tb+" caller "+r.key+" 的 callerRout "+kc.callerRout+" ≠ 现查例程 "+rt.name);
    }
  }
  // (d) 站表笔数与 Σret ⇄ 行现算；键集唯一性
  const nSite={}; for(const r of cw) nSite[r.ip]=(nSite[r.ip]||0)+1;
  for(const ip in nSite){
    const st=meta.sites[ip]; if(!st) throw new Error(tb+" 行里出现站表没有的站 "+ip);
    if(st.n!==nSite[ip]) throw new Error(tb+" 站 "+ip+" meta 笔数 "+st.n+" ≠ 行现算 "+nSite[ip]);
    const ks=Object.keys(st.rets);
    if(ks.length!==1) throw new Error(tb+" 站 "+ip+" 的 ret 站有 "+ks.length+" 条（本批读数＝恰一条）");
    if(st.rets[ks[0]]!==st.n) throw new Error(tb+" 站 "+ip+" Σret "+st.rets[ks[0]]+" ≠ 笔数 "+st.n);
  }
  if(Object.keys(meta.sites).length!==Object.keys(nSite).length) throw new Error(tb+" 站表有条目没落进事件（幽灵站）");
  const nK={}; for(const r of ck) nK[r.key]=(nK[r.key]||0)+1;
  for(const k in nK){ if(!meta.kcallers[k]) throw new Error(tb+" 内核行出现 caller 表没有的站 "+k);
    if(meta.kcallers[k].n!==nK[k]) throw new Error(tb+" caller "+k+" meta "+meta.kcallers[k].n+" ≠ 行现算 "+nK[k]); }
  for(const k in kcallHist) if(kcallHist[k]!==nK[k]) throw new Error(tb+" caller "+k+" 用源流整数复算 "+kcallHist[k]+" ≠ 件内 "+nK[k]);
  // (e) 配对独立复算：同一条事件序号上，该槽最后一笔写的 post 必须等于内核读到的 d
  const lastW=[[],[],[],[],[],[],[]]; let okc=0;
  for(const e of S){ if(e.t==="w") lastW[e.slot].push(e);
    else { const lo=lastW[e.s]; if(!lo.length) throw new Error(tb+" 内核 i="+e.i+" 槽 "+e.s+" 此前没有任何写");
      if(lo[lo.length-1].post!==e.d) throw new Error(tb+" 内核 i="+e.i+" 读 d="+e.d+" ≠ 最后写 "+lo[lo.length-1].post); okc++; } }
  if(okc!==ck.length) throw new Error(tb+" 独立配对 "+okc+" ≠ 件内内核 "+ck.length);
  // (f) 写入≠生效：unfed＝写笔数−被内核回指过的写笔数（独立于裁剪器再算一遍）
  const unfed=cw.length-new Set(ck.map(r=>r.wI)).size;
  if(unfed!==meta.counts.unfedWrites) throw new Error(tb+" unfed 独立复算 "+unfed+" ≠ 件内 "+meta.counts.unfedWrites);
  // (g) 第 1 层：带内没有桥帧（l1 全 null）⇒ 每条内核行的第 1 层返回址必须是扫描环 JSR $80AD 的返回址
  for(const r of ck) if(r.l1!==null) throw new Error(tb+" 内核 i="+r.i+" 有第 1 层读数（本批读数＝全 null，出现即换带）");
  TW+=cw.length; TK+=ck.length; TKS+=okc; TUNFED+=unfed;
  console.log("  ok "+tb+" 写 "+cw.length+" 内核 "+ck.length+" 站 "+Object.keys(nSite).length
    +" caller "+Object.keys(nK).length+" 键复算 "+(cw.length+ck.length)+" JSR 目标全中／配对 "+okc+" 全 ok／unfed "+unfed);
}
console.log("PASS ⑥ 三带独立复核（写 "+TW+" 笔逐笔现解码＋ea 复算／ret 站键 "+TKEY+" 笔用源流整数＋ROM 现解码复算＋操作码 \$20＋内核目标 \$9E38＋caller 例程现查"
  +"／站表笔数与 Σret ⇄ 行现算／内核 "+TK+" 笔独立配对 "+TKS+" 笔全 ok／unfed 合计 "+TUNFED+"）");
' "$RUN" "$BANDS" || fail "⑥ 独立通道复核不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b98 checksums（入库件 sha256 ＋ input: 钉外部输入 sha256；由 evidence/p98_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$CHT" "$JUDGE" "$BATT" evidence/p98_runs.sh "$BANDS" \
    evidence/p5b98_dist7_rp_ledger.md evidence/p98_check_out.txt evidence/p98_battery_out.txt \
    evidence/p98_dist7_rp_channel_tape_fuzz_long.jsonl evidence/p98_dist7_rp_channel_tape_advL4.jsonl \
    evidence/p98_dist7_rp_channel_tape_play1.jsonl
  while read -r tb fr _m _rest; do
    case "$tb" in ""|\#*) continue;; esac
    echo "input: $(sha256sum "tapes/$tb.json" | cut -d" " -f1)  tapes/$tb.json（观测带原件；换带或换预算＝换读数，判据每带常量全部要重算）"
    a="$(stream A "$tb" "$fr")"
    echo "input: $(sha256sum "$RUN/$a" | cut -d" " -f1)  $a（A 档 v2 现产流，不入库；②步 A/B 两跑逐字节相同可复算；行内不带输出目录路径）"
  done < "$BANDS"
} > "$CS".new || fail "⑦ 写不出 checksums"
mv "$CS".new "$CS" || fail "⑦ 换不出 checksums"
while read -r h p; do [ "${h:0:1}" = "#" ] && continue; [ "${h:0:6}" = "input:" ] && continue
  got=$(sha256sum "$p" 2>/dev/null | cut -d " " -f1)
  [ "$got" = "$h" ] || fail "⑦ $p sha 不等（登记 $h 实算 ${got:-读不到}）"
done < "$CS"
NIN=$(grep -c "^input:" "$CS")
NTB=$(awk '!/^[[:space:]]*#/ && NF{print $1}' "$BANDS" | sort -u | wc -l)
[ "$NIN" = "$(( NTB*2 ))" ] || fail "⑦ input: 只有 $NIN 条，应为 $(( NTB*2 )) 条＝带原件 $NTB＋A 档流 $NTB"
echo "PASS ⑦ checksums 自对账（$(wc -l < "$CS") 行，含 $NIN 条 input:＝带原件 $NTB＋A 档流 $NTB）"

echo "== ⑧ 收尾 =="
echo "ALL STEPS PASS rc=0  （输出目录 $RUN）"
