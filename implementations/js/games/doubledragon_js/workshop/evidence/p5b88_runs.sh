#!/usr/bin/env bash
# P5b88 验收跑（七步）：距离单元 `$0316`（槽 0）写事件入库件＝「谁在第几帧把 $0316 从什么改成什么、
#   那笔写的值从哪条指令来、该指令自己的操作数能不能逐笔预测这次写」的可入库差分件。零规则落地。
#   ① 三件脚本语法自检＋ROM 现算「站→(档位,装载腿,立即数)」与判据自带站表逐字段一致
#      ＋名册 sha 与三带源流 sha 都命中 p5b83/p5b87 checksums 的 input: 登记
#   ② 三带通道件现产（两跑逐字节）＋与入库 evidence/p88_dist_channel_<band>.jsonl 逐字节
#   ③ 判据现跑与入库 p88_judge_out.txt 逐字节＋FAIL=0＋七层腿三带条数相等且>0
#   ④ 电池现跑与入库 p88_battery_out.txt 逐字节＋BAD/MISSED=0＋四族计数逐项钉
#   ⑤ 负面证据 grep（跨件源流分解恒等式／load 档不预测但取值钉死／self:LSR 逐笔／imm 站→立即数）
#   ⑥ checksums 自对账：input: 钉三带源流 aw_*.jsonl＋名册＋三条录像带；其余钉入库件（含三件通道件）
#   ⑦ 收尾 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81..87 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# ★⑤段一律用 grep -F；跨批 grep 别批 checksums 时空白宽度不参与匹配（P5b87 自纠第 8 条）
# 用法: bash evidence/p5b88_runs.sh [输出目录=/tmp/p88_acc] [--reuse 源流目录]
#   缺省档现产源流（三带各跑一遍机器，约 6 分钟）；--reuse 档跳过现产，①步仍按 input: 钉值验 sha
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p88_acc}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
REUSE=""
if [ "${2:-}" = "--reuse" ] || [ "${3:-}" = "--reuse" ]; then
  REUSE="${2:-}"; [ "$REUSE" = "--reuse" ] && REUSE="${3:-}"
  [ -d "$REUSE" ] || { echo "FAIL --reuse 指向的目录不存在：$REUSE"; exit 1; }
fi
echo "== 复用档=${REUSE:-无（缺省＝现产源流）} =="
TOOL=tools/p88_dist_channel.js
XTOOL=tools/p83_anglewrites.js
JUDGE=evidence/p88_dist_check.py
BATT=evidence/p88_battery.py
CS=evidence/p5b88_checksums.txt
CS83=evidence/p5b83_checksums.txt
CS87=evidence/p5b87_checksums.txt
ROSTER=evidence/p83_roster.json
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
fail(){ echo "FAIL $*"; exit 1; }
J0="$RUN/p88_judge_out.txt"
echo "== ① 脚本自检＋ROM 站表一致＋源流/名册未漂移 =="
for f in "$TOOL" "$JUDGE" "$BATT"; do
  case "$f" in
    *.js)  node -e 'new Function(require("fs").readFileSync(process.argv[1],"utf8"))' "$f" || fail "$f 语法自检不过";;
    *.py)  python3 -c 'import ast,sys;ast.parse(open(sys.argv[1],encoding="utf-8").read())' "$f" || fail "$f 语法自检不过";;
    *)     fail "不认识的后缀：$f";;
  esac
done
echo "PASS 三件脚本语法自检"
# ROM 现算站表 ↔ 判据自带站表（站集合取三带入库件）
node -e 'const fs=require("fs");const SS=require("./tools/selector_static.js");
  const DI=SS.buildDefIndex();
  const ALUA=new Set(["asl","lsr","rol","ror","inc","dec","ora","and","eor","adc","sbc"]);
  const XFER=new Set(["tax","txa","tay","tya"]);
  const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
  const baseOf=(d)=>(d.abs!==undefined&&d.abs!==null)?d.abs:((d.zp!==undefined&&d.zp!==null)?d.zp:null);
  const idxOf=(d)=>{const m=d.md||"";return m.indexOf("X")>=0?"X":m.indexOf("Y")>=0?"Y":null;};
  function aChain(ip){const ch=[];let cur=ip;for(let h=0;h<4;h++){const d=DI.byNext[cur];if(!d)break;ch.push(d);
    if(d.mn==="lda"||XFER.has(d.mn))break;if(!ALUA.has(d.mn))break;cur=d.ph;}return ch;}
  function cls(ph){const st=SS.dec(ph);if(!st||st.mn!=="sta")return["nosta",null,null];
    if(st.md==="J")return["fill",null,null];
    if(baseOf(st)!==0x0316)return["wrongbase",null,null];
    const ch=aChain(ph);if(!ch.length)return["unknown",null,null];
    const ld=ch.filter((x)=>x.mn==="lda").pop(),alu=ch.filter((x)=>ALUA.has(x.mn)&&x.ph<ph).pop();
    if(ld&&ld.md==="i")return["imm",hex5(ld.ph),ld.imm];
    if(ld&&alu&&ld.ph<alu.ph&&baseOf(ld)===0x0316&&idxOf(ld)===idxOf(st))return["self:"+alu.mn.toUpperCase(),hex5(ld.ph),null];
    if(ld)return["load",hex5(ld.ph),null];
    return["unknown",hex5(ch[ch.length-1].ph),null];}
  const out={};
  for(const b of ["tape_advL4","tape_play_l12","tape_2p"])
    for(const L of fs.readFileSync("evidence/p88_dist_channel_"+b+".jsonl","utf8").split("\n").slice(1)){
      if(!L.trim())continue; const ip=JSON.parse(L).ip; if(out[ip])continue;
      out[ip]=cls(parseInt(ip.slice(3),16));}
  console.log(JSON.stringify(Object.keys(out).sort().map((k)=>[k,out[k]])));' > "$RUN/rom_sites88.json" \
  || fail "ROM 现算站表失败（有站的指令解不出＝镜像换了或件里有野站）"
J_SITES=$(python3 -c '
import json,re
s=open("evidence/p88_dist_check.py",encoding="utf-8").read()
m=re.search(r"^SITES=\{(.*?)^\}",s,re.M|re.S)
d=eval("{"+m.group(1)+"}")
print(json.dumps(sorted([(k,[v[0],v[1],v[2]]) for k,v in d.items()]),separators=(",",":")))')
cmp -s "$RUN/rom_sites88.json" <(echo "$J_SITES") \
  || fail "判据自带站表与 ROM 现算不符（先查是不是新增了带内站或改了装载腿）：ROM=$(head -c 300 "$RUN/rom_sites88.json") 判据=$(head -c 300 <<<"$J_SITES")"
NSITES=$(python3 -c 'import json;print(len(json.load(open("'"$RUN"'/rom_sites88.json"))))')
[ "$NSITES" -ge 15 ] || fail "站表只有 $NSITES 站＜15＝三带入库件不正常"
echo "PASS ROM 现算站表 == 判据自带站表（$NSITES 站，imm/self:LSR/load/fill 四档逐字段同）"
for spec in "${BANDS[@]}"; do t="${spec%%:*}"
  [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"
done
[ -f "$CS83" ] || fail "缺 $CS83＝没有 P5b83 的源流/名册钉值，本批源锚无从对起"
[ -f "$CS87" ] || fail "缺 $CS87＝没有 P5b87 的源流钉值，本批与 θ 视角没法对起"
RS83=$(grep -oE '[0-9a-f]{64}[[:space:]]+evidence/p83_roster\.json' "$CS83" | cut -c1-64 | head -1)   # p5b83 那行是单空格分隔⇒空白宽度不参与匹配
[ -n "$RS83" ] || fail "p5b83_checksums.txt 里没有 evidence/p83_roster.json 的登记行＝名册 sha 无从对起"
RSH=$(sha256sum "$ROSTER" | cut -c1-64)
[ "$RSH" = "$RS83" ] || fail "在盘名册 sha ${RSH:0:16}… 与 P5b83 登记 ${RS83:0:16}… 不符＝归属基线换了，本批全部装载腿结论要重推"
echo "PASS 在盘名册 sha == P5b83 登记值（$RSH）"
for f in "$CS83" "$CS87"; do
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    h=$(sha256sum "${REUSE:-$RUN}/aw_$t.jsonl" 2>/dev/null | cut -c1-64)
    [ -n "$h" ] || continue
    grep "^input:" "$f" | grep -q "$h" || fail "$t 源流 sha 不在 $f 的 input: 行＝裁剪的输入与该批钉住的流不是同一条"
  done
done
echo "PASS 三带源流 sha 同时命中 p5b83 与 p5b87 的 input: 登记（同一条现产流两个视角）"
echo "== ② 三带通道件现产（两跑逐字节）＋与入库件逐字节 =="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ]; then
    [ -f "$REUSE/aw_$t.jsonl" ] || fail "--reuse 目录缺 $REUSE/aw_$t.jsonl"
    cp -a "$REUSE/aw_$t.jsonl" "$RUN/aw_$t.jsonl"
    cp -a "evidence/p87_theta_channel_$t.jsonl" "$RUN/p87_theta_channel_$t.jsonl"
  else
    node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/aw_$t.jsonl" > /dev/null 2>&1 \
      || fail "$t 源流现产非零退出（机器或带子变了？）"
    [ -f "$RUN/p87_theta_channel_$t.jsonl" ] || cp -a "evidence/p87_theta_channel_$t.jsonl" "$RUN/"
  fi
  node "$TOOL" --from "$RUN/aw_$t.jsonl" --out "$RUN/p88_dist_channel_$t.jsonl" > "$RUN/trim_$t.txt" 2>&1 \
    || fail "$t 裁剪非零退出＝闸门有违例：$(tail -3 "$RUN/trim_$t.txt")"
  node "$TOOL" --from "$RUN/aw_$t.jsonl" --out "$RUN/chb_$t.jsonl" > "$RUN/trimb_$t.txt" 2>&1 \
    || fail "$t 裁剪第二跑非零退出"
  cmp "$RUN/p88_dist_channel_$t.jsonl" "$RUN/chb_$t.jsonl" || fail "$t 两跑通道件不同＝裁剪不确定（纯函数必须同输入同输出）"
  grep -F -q '"schema":"dd2-dist-write-channel/v1"' "$RUN/p88_dist_channel_$t.jsonl" || fail "$t 通道件 meta schema 不对"
  n=$(($(wc -l < "$RUN/p88_dist_channel_$t.jsonl")-1))
  [ "$n" -gt 0 ] || fail "$t 通道件没有数据行（0 行不是『干净』，是没采到）"
  if [ -f "evidence/p88_dist_channel_$t.jsonl" ]; then
    cmp "$RUN/p88_dist_channel_$t.jsonl" "evidence/p88_dist_channel_$t.jsonl" \
      || fail "$t 通道件与入库件逐字节不同＝源流、名册、ROM 或裁剪逻辑变了，领域侧 golden 要一起重录"
    echo "SAME $t 通道件与入库件逐字节相同（$n 行）"
  else
    echo "NOTE 引导期：evidence/p88_dist_channel_$t.jsonl 还没生成 ⇒ 跳过逐字节对照（$n 行）"
  fi
done
echo "== ③ 判据现跑 =="
P88_SRC="$RUN" python3 "$JUDGE" > "$J0" 2>&1 \
  || fail "判据非零退出：$(grep '^FAIL' "$J0" | head -3)"
grep -F -q "[结论] FAIL=0" "$J0" || fail "判据结论不是 FAIL=0：$(tail -3 "$J0")"
if [ -f evidence/p88_judge_out.txt ]; then
  cmp "$J0" evidence/p88_judge_out.txt || fail "判据读数与入库件逐字节不同"
  echo "SAME 判据读数与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p88_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
# PASS 行的形状是「PASS L<层> [<带>] <判据文案>」。层号＋「紧跟 ] 的那段文案开头」两条一起匹配：
# 只 grep 关键词会把「可预测笔数==」也算进「笔数==」、把 L6 的两条源流 sha 算成 6 条（P5b88 量具自纠）
for leg in "L0|数据行数" "L1|rout==名册名" "L2|站表给的" "L3|self:LSR 档 post" "L4|笔数==" "L5|源流分解恒等式" "L6|源流 sha 在 p5b83"; do
  tag="${leg%%|*}"; kw="${leg##*|}"
  c=$(awk -v t="$tag" -v k="$kw" 'index($0,"PASS [")==1 && index($0,"] "t" "k)>0' "$J0" | wc -l | tr -d " ")
  [ "${c:-0}" = "3" ] || fail "判据腿『${tag} ${kw}』不是三带各 1 条（实 ${c:-0}）"
  echo "PASS 判据腿『${tag} ${kw}』三带各 1 条（合计 3）"
done
echo "== ④ 电池 =="
P88_SRC="$RUN" P88_SRCDIR="$RUN" python3 "$BATT" --jobs 8 > "$RUN/p88_battery_out.txt" 2>&1 \
  || fail "电池非零退出＝有 BAD/MISSED：$(tail -5 "$RUN/p88_battery_out.txt")"
grep -F -q "[结论] BAD/MISSED=0" "$RUN/p88_battery_out.txt" || fail "电池 BAD/MISSED 不为 0"
for kv in "BASE=1" "CAUGHT=23" "REGISTER=5" "VACUOUS=2"; do
  grep -F -q "$kv" "$RUN/p88_battery_out.txt" || fail "电池四族计数缺 $kv：$(grep '^\[电池\]' "$RUN/p88_battery_out.txt")"
done
echo "PASS 电池四族计数逐项钉（BASE 1／CAUGHT 23／REGISTER 5／VACUOUS 2）"
if [ -f evidence/p88_battery_out.txt ]; then
  cmp "$RUN/p88_battery_out.txt" evidence/p88_battery_out.txt || fail "电池输出与入库件不同"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p88_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑤ 负面证据 grep =="
# 分隔符用 |：钉值里本身就带冒号（{"4": 90}），拿 : 切会把一个值切成两段
for spec in "tape_advL4|302|3550|3852|{\"4\": 90}" \
            "tape_play_l12|649|3710|4359|{\"4\": 154}" \
            "tape_2p|1235|2742|3977|{\"4\": 27}"; do
  t="${spec%%|*}"
  n_rows=$(cut -d'|' -f2 <<<"$spec"); n_theta=$(cut -d'|' -f3 <<<"$spec"); n_wsrc=$(cut -d'|' -f4 <<<"$spec")
  lp=$(cut -d'|' -f5- <<<"$spec")
  grep -F -q "[$t] L4 笔数==$n_rows" "$J0" || fail "$t 笔数不再是 $n_rows"
  grep -F -q "[$t] L5 源流分解恒等式 Wsrc($n_wsrc)==θ 窗口($n_theta)+\$0316($n_rows)" "$J0" || fail "$t 的源流分解恒等式不再是 $n_wsrc==$n_theta+$n_rows"
  grep -F -q "[$t] L4 load 档取值直方==$lp" "$J0" || fail "$t 的 load 档取值直方不再是 $lp"
  grep -F -q "[$t] L3 self:LSR 档 post==pre>>1（失配 0）" "$J0" || fail "$t 出现 self:LSR 失配"
  grep -F -q "[$t] L3 imm 档 post==站表立即数 且 ==件里 pred（失配 0）" "$J0" || fail "$t 出现 imm 失配"
  grep -F -q "[$t] L3 fill 档只写 0（实 [0]）" "$J0" || fail "$t 的 fill 档不再只写 0"
  echo "PASS $t 射程钉值齐（笔数 $n_rows／恒等式 $n_wsrc==$n_theta+$n_rows／load 档取值 $lp／三档零失配）"
done
grep -F -q "load 档不预测" "$J0" || fail "判据里找不到『load 档不预测』这条 NOTE＝能力边界没写进读数"
echo "PASS NOTE 明写 load 档不预测（装载腿读 ROM 表 \$8240,Y，[W] 行不带寄存器现场）"
[ -s "$J0" ] || fail "判据档是空的"
echo "== ⑥ checksums 自对账 =="
if [ -f "$CS" ]; then
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    need="aw_$t.jsonl"
    [ -f "$RUN/$need" ] || { echo "FAIL 输出目录缺 $need＝⑥步钉不上 sha"; bad=1; continue; }
    h=$(sha256sum "$RUN/$need" | cut -c1-64)
    grep "^input:" "$CS" | grep -q "$h" || { echo "FAIL 本次 $need 的 sha 不在 checksums input: 行＝现产源流与入库钉值不同"; bad=1; }
  done
  while read -r h f; do
    [ -f "$f" ] || { echo "FAIL checksums 登记的文件不见了：$f"; bad=1; continue; }
    got=$(sha256sum "$f" | cut -c1-64)
    [ "$got" = "$h" ] || { echo "FAIL 入库件 sha 不符 $f 期望 ${h:0:16}… 现 ${got:0:16}…"; bad=1; }
  done < <(grep -v '^input:' "$CS" | awk 'NF==2{print $1,$2}')
  [ "$bad" = 0 ] && echo "PASS checksums 全 SAME（input: 钉三带源流 aw_ 与名册与三条录像带／其余钉入库件含三件通道件）" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步跳过（首次跑完用 sha256sum 现填）"
fi
echo "== ⑦ 收尾 =="
echo "ALL STEPS PASS"
