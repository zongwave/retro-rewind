#!/usr/bin/env bash
# P5b97 验收跑（八步）：距离单元 $0316..$031C 全七槽写手账的可复算交付。
#   零规则落地：不命名 R-MOVE-2／R-MOVE-3，候选派发模型措辞不动，不接 Game::tick()，
#   implementations/rust/** 零改动，golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 零改动零 stage。
#   ① 采集器静态自检＋四件语法＋跑名册可解
#   ② 三条带 A/B 两跑逐字节（现产流确定性主证人；现产流不入库）
#   ②c 现产流→通道件（裁剪器 V1..V7 闸门；A/B 两档各出件）
#   ②d A 档通道件落入库位 evidence/p97_dist7_channel_<带>.jsonl（与 $RUN 逐字节）
#   ③ 判据现跑 A 档 FAIL=0＋配对腿／跨工具腿读数在位，stdout 落入库档
#   ④ 判据跑 B 档 → 与 A 档 stdout 逐字节
#   ⑤ 变异电池现跑＋BAD=0＋总计行整行钉住
#   ⑥ 独立通道复核（不经判据：从现产流＋ROM 现解码复算写手站形态／落点 ea／逐槽账／配对结论）
#   ⑦ checksums 自对账：input: 钉录像带＋A 档三条现产流
# ★每一步失败分支必须自带原因文案
# 用法: bash evidence/p97_runs.sh [输出目录=/tmp/p97_acc] [--nopass] [--nobatt]
#   --nopass＝复用目录里已有的 A/B 档流与通道件；--nobatt＝跳过电池
#   环境变量 P97_REGEN=1＝判据／电池刚改过时刷新两个 stdout 入库档
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p97_acc}"; NO_PASS=""; NO_BATT=""
for a in "$@"; do case "$a" in --nopass) NO_PASS=1;; --nobatt) NO_BATT=1;; esac; done
{ [ "${1:-}" = "--nopass" ] || [ "${1:-}" = "--nobatt" ]; } && RUN=/tmp/p97_acc
JOBS="${P97_JOBS:-2}"
mkdir -p "$RUN/rc" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
TOOL=tools/p97_dist7_writes.js
CHT=tools/p97_dist7_channel.js
JUDGE=evidence/p97_dist7_check.py
BATT=evidence/p97_battery.py
BANDS=evidence/p97_bandset.txt
CS=evidence/p97_checksums.txt
JO="${RUN}/p97_check_out_A.txt"; JB="${RUN}/p97_check_out_B.txt"
BO="${RUN}/p97_battery_out.txt"
fail(){ echo "FAIL $*"; exit 1; }
cmpf(){ cmp -s "$1" "$2" || fail "$3：$1 与 $2 逐字节不等（前 3 行差异）
$(diff "$1" "$2" | head -3)"; echo "PASS $3"; }
nb(){ grep -vc '^\s*\(#\|$\)' "$1"; }
stream(){ printf '%s_%s_f%s.jsonl' "$1" "$2" "$3"; }        # <档> <带> <预算>
chan(){   printf '%s_dist7_channel_%s.jsonl' "$1" "$2"; }   # <档> <带>
echo "== ① 采集器自检＋语法＋跑名册可解 =="
SC_OUT="$(node "$TOOL" --selfcheck 2>&1)" \
  || { echo "$SC_OUT" | head -5; fail "① 采集器静态自检不过（ROM 镜像或反汇编表变了，本批读数全部作废）"; }
case "$SC_OUT" in PASS*) ;; *) fail "① 自检首行不是 PASS：$(printf '%s\n' "$SC_OUT" | head -1)";; esac
printf '%s\n' "$SC_OUT" | grep -q "签名 15/15 全库唯一" || fail "① 自检报告里没有签名 15/15 唯一这条腿"
printf '%s\n' "$SC_OUT" | grep -q "caller 唯一 ph\$08065" || fail "① 自检报告里没有 JSR \$80AD caller 唯一这条腿"
for f in "$TOOL" "$CHT" "$JUDGE" "$BATT" evidence/p97_runs.sh; do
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
     if($3!="0") { print "① 名册第 "NR" 行第三列应为 0（本批跨工具证人＝已入库的 P5b96 通道件，不另跑流）: "$0; bad=1 } } END{ exit bad }' "$BANDS" \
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

echo "== ②c 现产流→通道件（裁剪器 V1..V7）=="
while read -r tb fr _m _rest; do
  case "$tb" in ""|\#*) continue;; esac
  for P in A B; do
    co="$(chan "$P" "$tb")"
    node "$CHT" --from "$RUN/$(stream "$P" "$tb" "$fr")" --out "$RUN/$co" >"$RUN/log_ch_${P}_${tb}.txt" 2>&1 \
      || { head -6 "$RUN/log_ch_${P}_${tb}.txt"; fail "②c 裁剪器给 $tb（$P 档）的 V 闸门不过（上面是原因）"; }
    grep -q "^wrote " "$RUN/log_ch_${P}_${tb}.txt" || fail "②c $co 没写出件（日志见 $RUN/log_ch_${P}_${tb}.txt）"
    grep -q "bad=0/none=0" "$RUN/log_ch_${P}_${tb}.txt" || fail "②c $co 的内核配对不是全 ok：$(head -1 "$RUN/log_ch_${P}_${tb}.txt")"
  done
  cmpf "$RUN/$(chan A "$tb")" "$RUN/$(chan B "$tb")" "②c $tb 通道件 A/B 逐字节"
done < "$BANDS"
echo "PASS ②c 通道件 $(ls "$RUN"/*_dist7_channel_*.jsonl | wc -l) 条齐"

echo "== ②d A 档通道件落入库位（evidence/p97_dist7_channel_<带>.jsonl）=="
while read -r tb fr _m _rest; do
  case "$tb" in ""|\#*) continue;; esac
  src="$RUN/$(chan A "$tb")"; dst="evidence/p97_dist7_channel_${tb}.jsonl"
  [ -s "$src" ] || fail "②d 缺 $src（②c 没出件）"
  if [ -z "${P97_REGEN:-}" ] && [ -f "$dst" ]; then
    cmpf "$src" "$dst" "②d $tb 通道件与入库档（裁剪器没改过时才可复算；改过用 P97_REGEN=1）"
  fi
  cp "$src" "$dst" || fail "②d 落不出入库通道件 $dst"
  cmpf "$src" "$dst" "②d $tb 入库通道件 ⇄ $RUN A 档（行内不含输出目录路径，落库后仍逐字节相同）"
done < "$BANDS"
echo "PASS ②d 入库通道件 $(ls evidence/p97_dist7_channel_tape_*.jsonl 2>/dev/null | wc -l) 条齐"

echo "== ③ 判据现跑（A 档）=="
python3 "$JUDGE" --dir="$RUN" --pass=A > "$JO" 2>"$RUN/judge_err_A.txt"
rc=$?
[ "$rc" -eq 0 ] || { [ -s "$JO" ] && grep -n "\[FAIL\]" "$JO" | head -6; fail "③ 判据退出码 $rc（FAIL 明细见上，stderr 见 $RUN/judge_err_A.txt）"; }
[ -s "$RUN/judge_err_A.txt" ] && fail "③ 判据有 stderr 输出：$(head -2 "$RUN/judge_err_A.txt")"
grep -q "FAIL=0" "$JO" || fail "③ 判据总计里没有 FAIL=0：$(tail -1 "$JO")"
grep -q "L3.pairVerdict" "$JO" || fail "③ 判据报告里没有 L3 配对读数（那条腿没跑）"
grep -q "X96.seqEqual" "$JO" || fail "③ 判据报告里没有 X96 跨工具读数（那条腿没跑）"
grep -q "W.kernels" "$JO" || fail "③ 判据报告里没有已发表窗的内核数（P5b12 对账那条腿没跑）"
grep -q "L4.tyaDomain" "$JO" || fail "③ 判据报告里没有 tya 档观察值域（勘正过的那条腿没跑）"
echo "PASS ③ 判据 FAIL=0（$(head -1 "$JO")）"
if [ -n "${P97_REGEN:-}" ]; then
  echo "note ③ P97_REGEN=1＝判据／电池刚改过，跳过与入库档比对，直接刷新入库档"
elif [ -f evidence/p97_check_out.txt ]; then
  cmpf "$JO" evidence/p97_check_out.txt "③ 判据 stdout 与入库档（判据没改过时才可复算；改过判据用 P97_REGEN=1）"
fi
cp "$JO" evidence/p97_check_out.txt || fail "③ 落不出判据入库档"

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
  [ "$(tail -1 "$BO")" = "总计 格=49 BASE 1 CAUGHT 42 REGISTER 5 VACUOUS 1 THROW 0 BAD 0" ] \
    || fail "⑤ 电池总计行与钉不符：$(tail -1 "$BO")"
  echo "PASS ⑤ $(tail -1 "$BO")"
  if [ -z "${P97_REGEN:-}" ] && [ -f evidence/p97_battery_out.txt ]; then
    cmpf "$BO" evidence/p97_battery_out.txt "⑤ 电池 stdout 与入库档（改过电池用 P97_REGEN=1）"
  fi
  cp "$BO" evidence/p97_battery_out.txt || fail "⑤ 落不出电池入库档"
fi

echo "== ⑥ 独立通道复核（不经判据）=="
grep -q "undefined\|NaN" "$JO" && fail "⑥ 判据报告里出现 undefined／NaN（格式化漏洞）"
node -e '
const fs=require("fs"),path=require("path");
const SS=require(path.join(process.cwd(),"tools","selector_static.js"));
const RUN=process.argv[1],BANDS=process.argv[2];
const rd=(f)=>fs.readFileSync(f,"utf8").split("\n").filter(Boolean).map(JSON.parse);
const rows=fs.readFileSync(BANDS,"utf8").split("\n").filter(l=>l&&!/^#/.test(l.trim())).map(l=>l.trim().split(/\s+/));
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
let tw=0,tk=0,tok=0;
for(const [tb,fr] of rows){
  const S=rd(path.join(RUN,"A_"+tb+"_f"+fr+".jsonl")).filter(e=>e.t==="w"||e.t==="k");
  const C=rd(path.join("evidence","p97_dist7_channel_"+tb+".jsonl"));
  const meta=C[0],CH=C.slice(1);
  const cw=CH.filter(r=>r.t==="w"),ck=CH.filter(r=>r.t==="k");
  // (a) 件＝源流的投影：条数与事件序号必须一致（裁剪器只做归属与档位，不许丢事件）
  if(cw.length!==S.filter(e=>e.t==="w").length) throw new Error(tb+" 通道件写行 "+cw.length+" ≠ 源流 "+S.filter(e=>e.t==="w").length);
  if(ck.length!==S.filter(e=>e.t==="k").length) throw new Error(tb+" 通道件内核行 "+ck.length+" ≠ 源流");
  const si=S.filter(e=>e.t==="w").map(e=>e.i), ci=cw.map(r=>r.i);
  if(si.join()!==ci.join()) throw new Error(tb+" 写行事件序号序列与源流不等（丢事件或重排）");
  // (b) 每笔写独立复算：站址 ROM 现解码必须是 sta 绝对,X 且基址 $0316，ea=(0x316+X)&0xffff 必须等于落点
  let nFill=0; const fillSlots=new Set();
  for(const r of cw){
    const w=S.find(e=>e.t==="w"&&e.i===r.i);
    const ph=parseInt(r.ip.slice(3),16), d=SS.dec(ph);
    if(!d||d.mn!=="sta") throw new Error(tb+" 站 "+r.ip+" 现解码不是 sta（实为 "+(d?d.text:"解不动")+"）");
    if(r.cls==="fill"){
      // 整页填充是 sta ($4),Y：落点由运行期间址决定，这里独立核形态＋"一次写满七槽且写 0"
      if(d.md!=="J"||d.zp!==0x0004) throw new Error(tb+" 填充站 "+r.ip+" 现解码不是 sta ($4),Y（实为 "+d.text+"）");
      if(r.post!==0) throw new Error(tb+" 填充站 i="+r.i+" 写非 0："+r.post);
      nFill++; fillSlots.add(r.slot);
    }else{
      if(d.md!=="A"||d.abs!==0x0316) throw new Error(tb+" 站 "+r.ip+" 现解码不是 sta $0316,X（实为 "+d.text+"）");
      const ea=(0x0316+w.x)&0xffff;
      if(ea!==parseInt(r.cell.slice(1),16)) throw new Error(tb+" i="+r.i+" 用 X="+hex2(w.x)+" 复算 ea=$"+ea.toString(16)+" ≠ 件内落点 "+r.cell);
    }
    if(r.pre!==w.pre||r.post!==w.post) throw new Error(tb+" i="+r.i+" pre/post 与源流分家");
  }
  if(nFill!==7||fillSlots.size!==7) throw new Error(tb+" 填充站现算 "+nFill+" 笔／覆盖 "+fillSlots.size+" 槽，应为 7 笔覆盖七槽");
  // (c) 配对独立复算：同一条事件序号上，该槽最后一笔写的 post 必须等于内核读到的 d
  const lastW=[[],[],[],[],[],[],[]]; let okc=0;
  for(const e of S){ if(e.t==="w") lastW[e.slot].push(e);
    else { const lo=lastW[e.s]; if(!lo.length) throw new Error(tb+" 内核 i="+e.i+" 槽 "+e.s+" 此前没有任何写");
      if(lo[lo.length-1].post!==e.d) throw new Error(tb+" 内核 i="+e.i+" 读 d="+e.d+" ≠ 最后写 "+lo[lo.length-1].post); okc++; } }
  if(okc!==ck.length) throw new Error(tb+" 独立配对 "+okc+" ≠ 件内内核 "+ck.length);
  // (d) meta 的逐槽账与档位账 ⇄ 件内行现算
  const bySlot=new Array(7).fill(0); for(const r of cw) bySlot[r.slot]++;
  if(bySlot.join()!==meta.bySlotWrites.join()) throw new Error(tb+" meta.bySlotWrites "+meta.bySlotWrites+" ≠ 行现算 "+bySlot);
  const cls={}; for(const r of cw) cls[r.cls]=(cls[r.cls]||0)+1;
  if(JSON.stringify(Object.keys(cls).sort().map(k=>[k,cls[k]]))!==
     JSON.stringify(Object.keys(meta.classes).sort().map(k=>[k,meta.classes[k]]))) throw new Error(tb+" meta.classes ≠ 行现算");
  const nSite={}; for(const r of cw) nSite[r.ip]=(nSite[r.ip]||0)+1;
  const allSite=Object.assign({},meta.sites,meta.fills);
  for(const ip in nSite){ if(!allSite[ip]) throw new Error(tb+" 行里出现站表没有的站 "+ip);
    if(allSite[ip].n!==nSite[ip]) throw new Error(tb+" 站 "+ip+" meta 笔数 "+allSite[ip].n+" ≠ 行现算 "+nSite[ip]); }
  if(Object.keys(allSite).length!==Object.keys(nSite).length) throw new Error(tb+" 站表有条目没落进事件（幽灵站）");
  tw+=cw.length; tk+=ck.length; tok+=okc;
  console.log("  ok "+tb+" 写 "+cw.length+" 内核 "+ck.length+" 站 "+Object.keys(nSite).length+" 独立配对全 ok");
}
console.log("PASS ⑥ 三带独立复核（写 "+tw+" 笔逐笔现解码＋ea 复算（填充站单列：形态＋七槽七笔）／内核 "+tk+" 笔独立配对 "+tok+" 笔全 ok／逐槽与档位账 ⇄ meta）");
' "$RUN" "$BANDS" || fail "⑥ 独立通道复核不过"

echo "== ⑦ checksums 自对账 =="
{
  echo "# P5b97 checksums（入库件 sha256 ＋ input: 钉外部输入 sha256；由 evidence/p97_runs.sh ⑦ 步生成）"
  sha256sum "$TOOL" "$CHT" "$JUDGE" "$BATT" evidence/p97_runs.sh "$BANDS" \
    evidence/p5b97_dist7_ledger.md evidence/p97_check_out.txt evidence/p97_battery_out.txt \
    evidence/p97_dist7_channel_tape_fuzz_long.jsonl evidence/p97_dist7_channel_tape_advL4.jsonl \
    evidence/p97_dist7_channel_tape_play1.jsonl
  while read -r tb fr _m _rest; do
    case "$tb" in ""|\#*) continue;; esac
    echo "input: $(sha256sum "tapes/$tb.json" | cut -d" " -f1)  tapes/$tb.json（观测带原件；换带或换预算＝换读数，判据每带常量全部要重算）"
    a="$(stream A "$tb" "$fr")"
    echo "input: $(sha256sum "$RUN/$a" | cut -d" " -f1)  $a（A 档现产流，不入库；②步 A/B 两跑逐字节相同可复算；行内不带输出目录路径）"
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
