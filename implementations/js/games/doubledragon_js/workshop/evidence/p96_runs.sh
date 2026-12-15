#!/usr/bin/env bash
# P5b96 验收跑（八步）：派发决策通道件（扫描门→派发→路由→间接跳→内核→臂→坐标写回）的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，候选派发模型措辞不动，不接 Game::tick()，
#   implementations/rust/** 零改动，golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 采集器静态自检＋四件语法＋跑名册可解（带/预算/跨工具证人标记）
#   ② 三条带 A/B 两跑逐字节（现产流确定性主证人；现产流不入库）
#   ②b 现跑跨工具证人流（已发表的 tools/p95_reg19_slot.js base 档，标记为 1 的带）
#   ②c 现产流→通道件（裁剪器 V1..V7 闸门；A/B 两档各出件）
#   ②d A 档通道件落入库位 evidence/p96_dispatch_channel_tape_*.jsonl（与 $RUN 逐字节）
#   ③ 判据现跑 A 档 FAIL=0＋L6 帧口径与 X95 跨工具读数在位，stdout 落入库档
#   ④ 判据跑 B 档 → 与 A 档 stdout 逐字节
#   ⑤ 变异电池现跑＋BAD=0＋格数与分类计数钉住
#   ⑥ 独立通道复核（不经判据：门通=派发=路由读=间接跳／逐拍 (tk,slot) 多重集／
#      向量表与每带常量由 node 现 ROM 与现产流反算 ⇄ 判据常量逐字对上）
#   ⑦ checksums 自对账：input: 钉录像带＋A 档三条现产流＋p95 证人流（行内不含输出目录路径）
# ★每一步失败分支必须自带原因文案
# 用法: bash evidence/p96_runs.sh [输出目录=/tmp/p96_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 A/B 档流与通道件；--nobatt＝跳过电池
#   环境变量 P96_REGEN=1＝判据／电池刚改过时刷新两个 stdout 入库档
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p96_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p96_acc
JOBS="${P96_JOBS:-2}"
mkdir -p "$RUN/rc" "$RUN/p95" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p96_dispatch_stream.js
CHT=tools/p96_dispatch_channel.js
JUDGE=evidence/p96_dispatch_check.py
BATT=evidence/p96_battery.py
BANDS=evidence/p96_bandset.txt
CS=evidence/p96_checksums.txt
WIT=tools/p95_reg19_slot.js
JO="${RUN}/p96_check_out_A.txt"; JB="${RUN}/p96_check_out_B.txt"
BO="${RUN}/p96_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^\s*\(#\|$\)' "$1"; }
stream(){ printf '%s_%s_f%s.jsonl' "$1" "$2" "$3"; }     # <档> <带> <预算>
chan(){   printf '%s_dispatch_channel_%s.jsonl' "$1" "$2"; }  # <档> <带>
echo "== ① 采集器自检＋语法＋跑名册可解 =="
SC_OUT="$(node "$TOOL" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
printf '%s\n' "$SC_OUT" | grep -q "签名 15/15 全库唯一" || fail "① 自检报告里没有签名 15/15 唯一这条腿"
printf '%s\n' "$SC_OUT" | grep -q "caller 唯一 ph\$08065" || fail "① 自检报告里没有 JSR \$80AD caller 唯一这条腿"
for f in "$TOOL" "$CHT" "$JUDGE" "$BATT" evidence/p96_runs.sh; do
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
     if($3!="0" && $3!="1") { print "① 名册第 "NR" 行第三列不是 0/1: "$0; bad=1 } } END{ exit bad }' "$BANDS" \
  || fail "① 跑名册列数或标记列不合法（带 帧预算 跨工具证人标记）"
[ "$(awk '!/^[[:space:]]*#/ && $3=="1"' "$BANDS" | wc -l)" -ge 2 ] || fail "① 跨工具证人带不足两条，X95 那条腿没有对照"
[ -s "$WIT" ] || fail "① 跨工具证人采集器 $WIT 不在（那是已发表件，缺了 X95 无从现跑）"
echo "PASS ① 自检 PASS＋四件语法过＋跑名册 $(nb "$BANDS") 条合法"

if [ -z "$NO_PASS" ]; then
  echo "== ② 三条带 A/B 两跑（并发 $JOBS）=="
  while read -r tb fr w _rest; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "tapes/$tb.json" ] || fail "② 名册里的 $tb 在 tapes/ 里读不到"
    for P in A B; do
      o="$(stream "$P" "$tb" "$fr")"
      [ -n "$NO_PASS" ] && [ -s "$RUN/$o" ] && continue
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
  while read -r tb fr _w _rest; do
    case "$tb" in ""|\#*) continue;; esac
    cmpf "$RUN/$(stream A "$tb" "$fr")" "$RUN/$(stream B "$tb" "$fr")" "② $tb 现产流 A/B 逐字节"
  done < "$BANDS"
else
  echo "== ② 跳过两跑（--nopass，复用 $RUN 里的流）=="
  while read -r tb fr _w _rest; do
    case "$tb" in ""|\#*) continue;; esac
    [ -s "$RUN/$(stream A "$tb" "$fr")" ] || fail "--nopass 但缺 $RUN/$(stream A "$tb" "$fr")"
  done < "$BANDS"
fi

echo "== ②b 现跑跨工具证人流（已发表的 $WIT base 档）=="
: > "$RUN/log_p95w.txt"
while read -r tb fr w _rest; do
  case "$tb" in ""|\#*) continue;; esac
  [ "$w" = "1" ] || continue
  wo="A_base_${tb}_f${fr}.jsonl"
  if [ -n "$NO_PASS" ] && [ -s "$RUN/p95/$wo" ]; then
    echo "skip ②b $wo 已存在（复用＝不重跑，退出码记 reused）"; echo reused > "$RUN/rc/p95_${tb}_f${fr}.rc"; continue
  fi
  ( node "$WIT" --tape "$tb" --frames "$fr" --mode base --out "$RUN/p95/$wo" >>"$RUN/log_p95w.txt" 2>&1
    echo "$?" > "$RUN/rc/p95_${tb}_f${fr}.rc" ) &
  while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do sleep 1; done
done < "$BANDS"
wait
bad=0
for f in "$RUN"/rc/p95_*.rc; do
  [ -s "$f" ] || { echo "FAIL ②b 缺退出码文件 $f"; bad=1; continue; }
  r="$(cat "$f")"
  case "$r" in 0) ;; reused) echo "  note ②b $(basename "$f" .rc) ＝复用目录里已有的证人流";;
    *) echo "FAIL ②b $(basename "$f" .rc) 退出码 $r（日志 $RUN/log_p95w.txt）"; bad=1;; esac
done
[ "$bad" = 0 ] || exit 1
echo "PASS ②b 跨工具证人流 $(ls "$RUN"/p95/A_*.jsonl 2>/dev/null | wc -l) 条齐"

echo "== ②c 现产流→通道件（裁剪器 V1..V7）=="
while read -r tb fr _w _rest; do
  case "$tb" in ""|\#*) continue;; esac
  for P in A B; do
    co="$(chan "$P" "$tb")"
    if [ -n "$NO_PASS" ] && [ -s "$RUN/$co" ]; then echo "skip ②c $co（复用）"; continue; fi
    node "$CHT" --from "$RUN/$(stream "$P" "$tb" "$fr")" --out "$RUN/$co" >"$RUN/log_ch_${P}_${tb}.txt" 2>&1 \
      || { cat "$RUN/log_ch_${P}_${tb}.txt" | head -6; fail "②c 裁剪器给 $tb（$P 档）的 V 闸门不过（上面是原因）"; }
    printf '%s\n' "$(cat "$RUN/log_ch_${P}_${tb}.txt")" | grep -q "^wrote " || fail "②c $co 没写出件（日志见 $RUN/log_ch_${P}_${tb}.txt）"
  done
  cmpf "$RUN/$(chan A "$tb")" "$RUN/$(chan B "$tb")" "②c $tb 通道件 A/B 逐字节"
done < "$BANDS"
echo "PASS ②c 通道件 $(ls "$RUN"/*_dispatch_channel_*.jsonl | wc -l) 条齐"

echo "== ②d A 档通道件落入库位（evidence/p96_dispatch_channel_tape_*.jsonl）=="
while read -r tb fr _w _rest; do
  case "$tb" in ""|\#*) continue;; esac
  src="$RUN/$(chan A "$tb")"; dst="evidence/p96_dispatch_channel_${tb}.jsonl"
  [ -s "$src" ] || fail "②d 缺 $src（②c 没出件）"
  if [ -z "${P96_REGEN:-}" ] && [ -f "$dst" ]; then
    cmpf "$src" "$dst" "②d $tb 通道件与入库档（裁剪器没改过时才可复算；改过用 P96_REGEN=1）"
  fi
  cp "$src" "$dst" || fail "②d 落不出入库通道件 $dst"
  cmpf "$src" "$dst" "②d $tb 入库通道件 ⇄ $RUN A 档（行内不含输出目录路径，落库后仍逐字节相同）"
done < "$BANDS"
echo "PASS ②d 入库通道件 $(ls evidence/p96_dispatch_channel_tape_*.jsonl 2>/dev/null | wc -l) 条齐"

echo "== ③ 判据现跑（A 档）=="
python3 "$JUDGE" --dir="$RUN" --pass=A --p95dir="$RUN/p95" --p95pass=A > "$JO" 2>"$RUN/judge_err_A.txt"
rc=$?
[ "$rc" -eq 0 ] || { [ -s "$JO" ] && grep -n "\[FAIL\]" "$JO" | head -6; fail "③ 判据退出码 $rc（FAIL 明细见上，stderr 见 $RUN/judge_err_A.txt）"; }
[ -s "$RUN/judge_err_A.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err_A.txt")"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
grep -q "L6.kfs" "$JO" || fail "③ 判据报告里没有 L6 帧口径读数（那条腿没跑）"
grep -q "X95.missInMine" "$JO" || fail "③ 判据报告里没有 X95 跨工具读数（那条腿没跑）"
grep -q "W.perIdx" "$JO" || fail "③ 判据报告里没有已发表窗的七站逐项读数（P5b9 对账那条腿没跑）"
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")）"
if [ -n "${P96_REGEN:-}" ]; then
  echo "note ③ P96_REGEN=1＝判据／电池刚改过，跳过与入库档比对，直接刷新入库档"
elif [ -f evidence/p96_check_out.txt ]; then
  cmpf "$JO" evidence/p96_check_out.txt "③ 判据 stdout 与入库档（判据没改过时才可复算；改过判据用 P96_REGEN=1）"
fi
cp "$JO" evidence/p96_check_out.txt || fail "③ 落不出判据入库档"

echo "== ④ 判据跑 B 档 → 与 A 档逐字节 =="
python3 "$JUDGE" --dir="$RUN" --pass=B --p95dir="$RUN/p95" --p95pass=A > "$JB" 2>"$RUN/judge_err_B.txt" \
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
  [ "$(tail -1 "$BO")" = "总计 格=41 BASE 1 CAUGHT 36 REGISTER 3 VACUOUS 1 THROW 0 BAD 0" ] \
    || fail "⑤ 电池总计行与钉不符：$(tail -1 "$BO")"
  echo "PASS ⑤ $(tail -1 "$BO")"
  if [ -z "${P96_REGEN:-}" ] && [ -f evidence/p96_battery_out.txt ]; then
    cmpf "$BO" evidence/p96_battery_out.txt "⑤ 电池 stdout 与入库档（改过电池用 P96_REGEN=1）"
  fi
  cp "$BO" evidence/p96_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 独立通道复核（不经判据）=="
grep -q "undefined\|NaN" "$JO" && fail "⑥ 判据报告里出现 undefined／NaN（格式化漏洞）"
python3 - "$JUDGE" "$RUN/p96_const.json" <<'PYEOF' || fail "⑥ 取不出判据侧常量（判据格式变了→⑥ 跟着改）"
import ast,json,sys
# ⑥ 只从判据源码里取常量，不 import 判据、不跑判据逻辑：独立通道
def cv(node):                                           # 只认字面量与两种构造，认不出就报错退出
    if isinstance(node,ast.Call):                       # 常量块用了 dict(...)／"...".split(...)
        f=node.func
        if isinstance(f,ast.Attribute) and f.attr=="split" and len(node.args)==1:
            return cv(f.value).split(cv(node.args[0]))
        if isinstance(f,ast.Name) and f.id=="dict" and not node.args:
            return {k.arg:cv(k.value) for k in node.keywords}
        raise SystemExit("⑥ 常量里出现不支持的调用：请同步改本提取器（不放过＝不假装取到）")
    if isinstance(node,ast.Dict):  return {cv(k):cv(v) for k,v in zip(node.keys,node.values)}
    if isinstance(node,ast.List):  return [cv(e) for e in node.elts]
    if isinstance(node,ast.Tuple): return [cv(e) for e in node.elts]
    if isinstance(node,ast.UnaryOp) and isinstance(node.op,ast.USub): return -cv(node.operand)
    if isinstance(node,ast.Constant): return node.value
    raise SystemExit("⑥ 常量里出现不支持的结点：%s"%type(node).__name__)
src=open(sys.argv[1],encoding="utf-8").read()
tree=ast.parse(src); out={}
for node in tree.body:
    if isinstance(node,ast.Assign) and getattr(node.targets[0],"id",None) in ("BAND","VEC","WIN"):
        out[node.targets[0].id]=cv(node.value)
for k in ("BAND","VEC","WIN"):
    if k not in out: raise SystemExit("⑥ 判据里找不到常量 "+k)
json.dump(out,open(sys.argv[2],"w"),ensure_ascii=False)
print("  note ⑥ 判据常量已导出：带 %d 条／向量表 %d 项"%(len(out["BAND"]),len(out["VEC"])))
PYEOF
node -e '
const fs=require("fs"),path=require("path");
const SS=require(path.join(process.cwd(),"tools","selector_static.js"));
const RUN=process.argv[1],BANDS=process.argv[2],CONST=JSON.parse(fs.readFileSync(process.argv[3],"utf8"));
const rd=(f)=>fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map(JSON.parse);
// (a) 向量表：ROM 现算 ⇄ 判据常量（口径＝表基址 $80CA＋索引 2×(raw&$7F)）
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const ROM=[]; for(let i=0;i<128;i++) ROM.push(hex4(SS.P[0x80ca+2*i]|(SS.P[0x80ca+2*i+1]<<8)));
if(ROM.length!==CONST.VEC.length||ROM.some((v,i)=>v!==CONST.VEC[i]))
  throw new Error("判据的 128 项向量表常量与 ROM 现算不等＝表基址或 ×2 索引口径破了");
const rows=fs.readFileSync(BANDS,"utf8").split("\n").filter(l=>l&&!/^#/.test(l.trim())).map(l=>l.trim().split(/\s+/));
const hist=(m)=>{const o={};for(const k in m)o[k]=m[k];return JSON.stringify(Object.keys(o).sort().map(k=>[k,o[k]]));};
const norm=(o)=>JSON.stringify(Object.keys(o).sort().map(k=>[k,o[k]]));
let sumG=0,sumK=0,sumT=0;
for(const [tb,fr] of rows){
  const C=CONST.BAND[tb]; if(!C) throw new Error("判据里没有带 "+tb+" 的常量块");
  const L=rd(path.join(RUN,"A_"+tb+"_f"+fr+".jsonl"));
  const ev=(t)=>L.filter(e=>e.t===t);
  const G=ev("g"),D=ev("d"),R=ev("r"),J=ev("j"),K=ev("k"),A=ev("a"),T=ev("T");
  // (b) 四层条数恒等＋逐拍逐槽多重集（不经判据）
  const pass=G.filter(e=>e.pass).length;
  if(!(pass===D.length&&D.length===R.length&&R.length===J.length))
    throw new Error(tb+" 门通/派发/路由读/间接跳 不等："+pass+"/"+D.length+"/"+R.length+"/"+J.length);
  const ticks=new Set(G.map(e=>e.tk)).size;
  if(G.length!==7*ticks) throw new Error(tb+" 门读 "+G.length+" 不是 7×拍 "+ticks);
  if(ticks!==C.ticks) throw new Error(tb+" 拍数现算 "+ticks+" ≠ 判据常量 "+C.ticks);
  const key=(e)=>e.tk+":"+e.slot;
  const bag=(arr)=>{const m=new Map();for(const e of arr)m.set(key(e),(m.get(key(e))||0)+1);return m;};
  const b1=bag(G.filter(e=>e.pass)),b2=bag(D);
  if(b1.size!==b2.size||[...b1].some(([k,v])=>b2.get(k)!==v))
    throw new Error(tb+" 逐拍逐槽 (tk,slot) 多重集：门通⇄派发不等（漏或多一腿）");
  // (c) 门字节解码＋M 集＋rb7×内核列联表＋帧格直方 ⇄ 判据常量
  const gm=new Map(); for(const e of G) gm.set(key(e),e);
  for(const e of G) if(!!e.pass!==((e.gate&0x80)!==0&&(e.gate&0x20)===0))   // 流里 pass 是 0/1，比较前先归一（!== 不做隐式转换）
    throw new Error(tb+" 门字节 "+e.gate+" 与 pass="+e.pass+" 不符（bit7 置位且 bit5 清零才算门通）");
  const jm=new Map(); for(const e of J) jm.set(key(e),e);
  for(const e of J){ if(e.idx!==(e.raw&0x7f)) throw new Error(tb+" idx≠raw&$7F i="+e.i);
    if(ROM[e.idx]!==hex4(e.tgt)) throw new Error(tb+" 间接跳落点 "+hex4(e.tgt)+" ≠ ROM "+ROM[e.idx]+"（idx="+e.idx+"）"); }
  const kset=new Set(K.map(e=>e.tk+":"+e.s));
  const gm2=new Map(); for(const e of G) gm2.set(key(e),e);
  const rm=new Map(); for(const e of R) rm.set(key(e),e);
  const km=new Map(); for(const e of K) km.set(e.tk+":"+e.s,e);
  const M=new Set(); const cont={}; const H={dfs:{},rfs:{},jfs:{},kfs:{}}; let str=0;
  for(const d of D){ const kk=key(d), j=jm.get(kk), r=rm.get(kk), g=gm2.get(kk), ke=km.get(kk);
    if(!j) throw new Error(tb+" 派发 i="+d.i+" 没有对应间接跳");
    if(!r) throw new Error(tb+" 派发 i="+d.i+" 没有对应路由标签读");
    const has=kset.has(kk);
    if(has) M.add(j.idx);
    const t=""+((j.raw>>7)&1)+(has?"1":"0"); cont[t]=(cont[t]||0)+1;
    const fs=[g.f,d.f,r.f,j.f,ke?ke.f:j.f];               // 帧格：门读→派发→路由读→间接跳→内核
    for(let q=1;q<fs.length;q++){ if(fs[q]<fs[q-1]) throw new Error(tb+" 帧格倒退 tk="+d.tk+" slot="+d.slot);
      if(fs[q]-fs[q-1]>1) throw new Error(tb+" 帧格某段差>1 tk="+d.tk+" slot="+d.slot); }
    if(new Set(fs).size>1) str++;
    const bump=(nm,v)=>{H[nm][v]=(H[nm][v]||0)+1;};
    bump("dfs",d.f-g.f); bump("rfs",r.f-g.f); bump("jfs",j.f-g.f);
    if(ke) bump("kfs",ke.f-g.f); }
  for(const e of K){ const g=gm2.get(e.tk+":"+e.s);
    if(!g) throw new Error(tb+" 内核 i="+e.i+" 找不到同拍同槽的门读行（tk="+e.tk+" s="+e.s+"）＝帧格没法框");
    if(e.f<g.f||e.f-g.f>1) throw new Error(tb+" 内核帧越界 i="+e.i); }
  if(norm([...M].sort((a,b)=>a-b).reduce((o,v,i)=>(o[i]=v,o),{}))!==
     norm(C.m.reduce((o,v,i)=>(o[i]=v,o),{})))
    throw new Error(tb+" M 集现算 ["+[...M].sort((a,b)=>a-b)+"] ≠ 判据常量 ["+C.m+"]");
  const want={}; for(const k of ["00","01","10","11"]) want[k]=C.rbk[k]||0;
  for(const k in cont) if(!(k in want)) throw new Error(tb+" rb7×内核 出现常量里没有的格 "+k);
  if(norm(cont)!==norm(want)) throw new Error(tb+" rb7×内核 列联表现算 "+norm(cont)+" ≠ 判据常量 "+norm(want));
  for(const nm of ["dfs","rfs","jfs","kfs"])
    if(hist(H[nm])!==norm(C[nm]))
      throw new Error(tb+" 帧格直方 "+nm+" 现算 "+hist(H[nm])+" ≠ 判据常量 "+norm(C[nm]));
  if(str!==C.str) throw new Error(tb+" 跨帧决策行数现算 "+str+" ≠ 判据常量 "+C.str);
  if(K.length!==C.kernels||T.length!==C.T) throw new Error(tb+" 内核/写回条数 "+K.length+"/"+T.length+" ≠ "+C.kernels+"/"+C.T);
  if(A.length!==Object.values(C.arms).reduce((a,b)=>a+b,0)) throw new Error(tb+" 臂条数 ≠ 判据臂直方之和");
  sumG+=G.length; sumK+=K.length; sumT+=T.length;
  console.log("  ok "+tb+" 门读 "+G.length+" 拍 "+ticks+" 门通=派发=路由读=间接跳 "+pass+" 内核 "+K.length
    +" 臂 "+A.length+" 写回 "+T.length+" 跨帧决策 "+str);
}
// (d) 已发表窗（P5b9/P5b12）独立框一遍
{ const tb=CONST.WIN.tape, fr=(rows.find(r=>r[0]===tb)||[])[1];
  const L=rd(path.join(RUN,"A_"+tb+"_f"+fr+".jsonl"));
  const D=L.filter(e=>e.t==="d"),K=L.filter(e=>e.t==="k"),T=L.filter(e=>e.t==="T");
  const inW=(e)=>e.f>=CONST.WIN.f0;
  const routes=D.filter(inW);
  const idx=new Map(); for(const e of L.filter(x=>x.t==="j")) idx.set(e.tk+":"+e.slot,e.idx);
  const inM=routes.filter(e=>CONST.WIN.per_idx[idx.get(e.tk+":"+e.slot)]!==undefined);
  if(routes.length!==CONST.WIN.routes) throw new Error("窗内路由 "+routes.length+" ≠ 已发表 "+CONST.WIN.routes);
  if(inM.length!==CONST.WIN.inm) throw new Error("窗内 M 内路由 "+inM.length+" ≠ P5b9 的 "+CONST.WIN.inm);
  if(routes.length-inM.length!==CONST.WIN.nonm) throw new Error("窗内 M 外路由 ≠ P5b9 的 "+CONST.WIN.nonm);
  if(K.filter(inW).length!==CONST.WIN.kernels) throw new Error("窗内内核 ≠ P5b12 的 "+CONST.WIN.kernels);
  if(T.filter(inW).length!==CONST.WIN.T) throw new Error("窗内写回 ≠ P5b12 的 "+CONST.WIN.T);
  const per={}; for(const e of inM){const k=idx.get(e.tk+":"+e.slot); per[k]=(per[k]||0)+1;}
  if(norm(per)!==norm(CONST.WIN.per_idx)) throw new Error("七站逐项路由数现算 "+norm(per)+" ≠ P5b9 常量 "+norm(CONST.WIN.per_idx));
  console.log("  ok 已发表窗 "+tb+" f>="+CONST.WIN.f0+"：路由 "+routes.length+"／M 内 "+inM.length
    +"／M 外 "+(routes.length-inM.length)+"／内核 "+K.filter(inW).length+"／写回 "+T.filter(inW).length);
}
console.log("PASS ⑥ 三带独立复核＋已发表窗对账（向量表 128 项 ROM 现算⇄判据常量／逐拍逐槽多重集／帧格四段直方⇄dfs,rfs,jfs,kfs／M 集⇄m／rb7×内核⇄rbk；合计门读 "+sumG+" 内核 "+sumK+" 写回 "+sumT+"）");
' "$RUN" "$BANDS" "$RUN/p96_const.json" || fail "⑥ 独立通道复核不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b96 checksums（入库件 sha256 ＋ input: 钉外部输入 sha256；由 evidence/p96_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$CHT" "$JUDGE" "$BATT" evidence/p96_runs.sh "$BANDS" \
    evidence/p5b96_dispatch_channel.md evidence/p96_check_out.txt evidence/p96_battery_out.txt \
    evidence/p96_dispatch_channel_tape_fuzz_long.jsonl evidence/p96_dispatch_channel_tape_advL4.jsonl \
    evidence/p96_dispatch_channel_tape_play1.jsonl
  while read -r tb fr w _rest; do
    case "$tb" in ""|\#*) continue;; esac
    echo "input: $(sha256sum "tapes/$tb.json" | cut -d" " -f1)  tapes/$tb.json（观测带原件；换带或换预算＝换读数，判据每带常量全部要重算）"
    a="$(stream A "$tb" "$fr")"
    echo "input: $(sha256sum "$RUN/$a" | cut -d" " -f1)  $a（A 档现产流，不入库；②步 A/B 两跑逐字节相同可复算；行内不带输出目录路径）"
  done < "$BANDS"
  while read -r tb fr w _rest; do
    case "$tb" in ""|\#*) continue;; esac
    [ "$w" = "1" ] || continue
    echo "input: $(sha256sum "$RUN/p95/A_base_${tb}_f${fr}.jsonl" | cut -d" " -f1)  A_base_${tb}_f${fr}.jsonl（②b 现跑的 P5b95 base 流＝判据 X95 跨工具证人；行内不带输出目录路径）"
  done < "$BANDS"
} > "$CS".new || fail "⑦ 写不出 checksums"
mv "$CS".new "$CS" || fail "⑦ 换不出 checksums"
while read -r h p; do [ "${h:0:1}" = "#" ] && continue; [ "${h:0:6}" = "input:" ] && continue
  got=$(sha256sum "$p" 2>/dev/null | cut -d " " -f1)
  [ "$got" = "$h" ] || fail "⑦ $p sha 不等（登记 $h 实算 ${got:-读不到}）"
done < "$CS"
NIN=$(grep -c "^input:" "$CS")
NTB=$(awk '!/^[[:space:]]*#/ && NF{print $1}' "$BANDS" | sort -u | wc -l)
NWIN=$(awk '!/^[[:space:]]*#/ && $3=="1"' "$BANDS" | wc -l)
WANT=$(( NTB*2 + NWIN ))
[ "$NIN" = "$WANT" ] || fail "⑦ input: 只有 $NIN 条，应为 $WANT 条＝带原件 $NTB＋A 档流 $NTB＋跨工具证人 $NWIN"
echo "PASS ⑦ checksums 自对账（$(wc -l < "$CS") 行，含 $NIN 条 input:＝带原件 $NTB＋A 档流 $NTB＋跨工具证人 $NWIN）"

echo "== ⑧ 收尾 =="
echo "ALL STEPS PASS rc=0  （输出目录 $RUN）"
