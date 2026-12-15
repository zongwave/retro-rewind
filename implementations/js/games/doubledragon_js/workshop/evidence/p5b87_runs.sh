#!/usr/bin/env bash
# P5b87 验收跑（七步）：θ 数组（$030F..$0315）写事件流入库件＝「谁在第几帧把哪个字节从什么改成什么、
#   那笔写属哪个已证例程」的可入库差分件。零规则落地。
#   ① 三件脚本语法自检＋ROM 现取表 $81EC 与判据常量一致＋ROM 现算站表与判据自带站表逐字段一致
#      ＋三带源流 sha 与名册 sha 都命中 p5b83_checksums 的登记（＋本批 checksums 的 input:）
#   ② 三带通道件现产（两跑逐字节）＋与入库 evidence/p87_theta_channel_<band>.jsonl 逐字节
#   ③ 判据现跑与入库 p87_judge_out.txt 逐字节＋FAIL=0＋七条腿三带条数相等且>0
#   ④ 电池现跑与入库 p87_battery_out.txt 逐字节＋BAD/MISSED=0＋四族计数逐项钉
#   ⑤ 负面证据 grep（跨 leg 同址格只有 0x311/0x312／obj 腿出表值／ang 腿零出表／fill 每格一笔／
#      装载站笔数==P5b86 件行数／帧号差分布钉值）
#   ⑥ checksums 自对账：input: 钉三带源流 aw_*.jsonl＋名册＋三条录像带；其余钉入库件（含三件通道件）
#   ⑦ 收尾 ALL STEPS PASS
# ★每一步失败分支必须自带原因文案（P5b81..86 教训：判据没读到东西时的 0 与读到且干净的 0 长得一样）
# ★⑤段一律用 grep -F：钉值里全是 [0]／{0: 1933, -1: 2} 这类方括号与大括号，当正则用会假红/假绿
# 用法: bash evidence/p5b87_runs.sh [输出目录=/tmp/p87_acc] [--reuse 源流目录]
#   缺省档现产源流（三带各跑一遍机器，约 6 分钟）；--reuse 档跳过现产，①步仍按 input: 钉值验 sha
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p87_acc}"; mkdir -p "$RUN" || { echo "FAIL 建不出输出目录 $RUN"; exit 1; }
REUSE=""
if [ "${2:-}" = "--reuse" ] || [ "${3:-}" = "--reuse" ]; then
  REUSE="${2:-}"; [ "$REUSE" = "--reuse" ] && REUSE="${3:-}"
  [ -d "$REUSE" ] || { echo "FAIL --reuse 指向的目录不存在：$REUSE"; exit 1; }
fi
echo "== 复用档=${REUSE:-无（缺省＝现产源流）} =="
TOOL=tools/p87_theta_channel.js
XTOOL=tools/p83_anglewrites.js
JUDGE=evidence/p87_theta_check.py
BATT=evidence/p87_battery.py
CS=evidence/p5b87_checksums.txt
CS83=evidence/p5b83_checksums.txt
ROSTER=evidence/p83_roster.json
BANDS=("tape_advL4:11200" "tape_play_l12:13200" "tape_2p:11000")
fail(){ echo "FAIL $*"; exit 1; }
echo "== ① 脚本自检＋ROM 两表一致＋源流/名册未漂移 =="
node --check "$TOOL"   || fail "量具 $TOOL 语法自检不过"
node --check "$XTOOL"  || fail "源流量具 $XTOOL 语法自检不过"
for py in "$JUDGE" "$BATT"; do
  python3 -c 'import ast,sys;ast.parse(sys.stdin.read())' < "$py" || fail "$py 语法自检不过"; done
[ -f "$ROSTER" ] || fail "缺在盘名册 $ROSTER＝归属没有出处"
# ROM 现取表 $81EC ↔ 判据常量
node -e 'const SS=require("./tools/selector_static.js");const P=SS.P;
  const t=Array.from({length:16},(_,i)=>P[0x181ec+i]&0xff);
  const d=SS.dec(0x181bd); if(!(d&&d.mn==="sta")) throw new Error("ph$181bd 不是 sta，镜像变了");
  console.log(JSON.stringify(t));' > "$RUN/rom_tbl81ec.json" || fail "ROM 现取表 $81EC 失败（镜像或映射变了）"
J_TBL=$(python3 -c 'import re;s=open("evidence/p87_theta_check.py",encoding="utf-8").read();m=re.search(r"^T81EC=\[([0-9,]+)\]",s,re.M);print("["+m.group(1)+"]")')
cmp -s "$RUN/rom_tbl81ec.json" <(echo "$J_TBL") \
  || fail "ROM 现取表 $81EC 与判据常量不符：ROM=$(cat "$RUN/rom_tbl81ec.json") 判据=$J_TBL"
echo "PASS ROM 现取表 \$81EC == 判据常量（$J_TBL）"
# ROM 现算站表 ↔ 判据自带站表（站集合取三带入库件）
node -e 'const fs=require("fs");const SS=require("./tools/selector_static.js");
  const ANG=0x030f,OBJ=0x0311;const out={};
  for(const b of ["tape_advL4","tape_play_l12","tape_2p"]){
    for(const L of fs.readFileSync("evidence/p87_theta_channel_"+b+".jsonl","utf8").split("\n").slice(1)){
      if(!L.trim())continue; const ip=JSON.parse(L).ip; if(out[ip])continue;
      const d=SS.dec(parseInt(ip.slice(3),16)); if(!d) throw new Error("站 "+ip+" ROM 解码不出");
      let base=(d.abs!==undefined&&d.abs!==null)?d.abs:d.zp;
      const leg=(base===null||base===4)?"fill":(base===ANG?"ang":base===OBJ?"obj":"other");
      out[ip]=[base===null?0:base,leg];}}
  console.log(JSON.stringify(Object.keys(out).sort().map(k=>[k,out[k]])));' > "$RUN/rom_sites.json" \
  || fail "ROM 现算站表失败（有站的指令解不出＝镜像换了或件里有野站）"
J_SITES=$(python3 -c '
import json,re
s=open("evidence/p87_theta_check.py",encoding="utf-8").read()
m=re.search(r"^SITES=\{(.*?)^\}",s,re.M|re.S)
d=eval("{"+m.group(1)+"}")
print(json.dumps(sorted([(k,[v[0],v[1]]) for k,v in d.items()]),separators=(",",":")))')
cmp -s "$RUN/rom_sites.json" <(echo "$J_SITES") \
  || fail "判据自带站表与 ROM 现算不符（先查是不是新增了带内站）：ROM=$(head -c 300 "$RUN/rom_sites.json") 判据=$(head -c 300 <<<"$J_SITES")"
NSITES=$(python3 -c 'import json;print(len(json.load(open("'"$RUN"'/rom_sites.json"))))')
[ "$NSITES" -ge 30 ] || fail "站表只有 $NSITES 站＜30＝三带入库件不正常"
echo "PASS ROM 现算站表 == 判据自带站表（$NSITES 站，ang/obj/fill 三族逐字段同）"
for spec in "${BANDS[@]}"; do t="${spec%%:*}"
  [ -f "tapes/$t.json" ] || fail "录像带缺文件 tapes/$t.json"
done
[ -f "$CS83" ] || fail "缺 $CS83＝没有 P5b83 的源流/名册钉值，本批源锚无从对起"
RS83=$(grep -oE '[0-9a-f]{64}[[:space:]]+evidence/p83_roster\.json' "$CS83" | cut -c1-64 | head -1)   # p5b83 那行是单空格分隔（本批自己那行是双空格）⇒ 空白宽度不钉，只钉 sha 与档名
[ -n "$RS83" ] || fail "p5b83_checksums.txt 里没有 evidence/p83_roster.json 的登记行＝名册 sha 无从对起"
RSH=$(sha256sum "$ROSTER" | cut -c1-64)
[ "$RSH" = "$RS83" ] || fail "在盘名册 sha ${RSH:0:16}… 与 P5b83 登记 ${RS83:0:16}… 不符＝归属基线换了，本批全部 leg/站结论要重推"
echo "PASS 在盘名册 sha == P5b83 登记值（$RSH）"
if [ -f "$CS" ]; then
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    [ -f "${REUSE:-$RUN}/aw_$t.jsonl" ] || { echo "FAIL 找不到 $t 的源流档（②步之前先跑现产或 --reuse 给目录）"; bad=1; continue; }
    h=$(sha256sum "${REUSE:-$RUN}/aw_$t.jsonl" | cut -c1-64)
    grep "^input:" "$CS83" | grep -q "$h" || { echo "FAIL $t 源流 sha 不在 p5b83_checksums.txt 的 input: 行＝裁剪的输入与 P5b83 钉住的流不是同一条"; bad=1; }
    grep "^input:" "$CS"   | grep -q "$h" || { echo "FAIL $t 源流 sha 不在本批 checksums input: 行"; bad=1; }
  done
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    th=$(sha256sum "tapes/$t.json" | cut -c1-64)
    grep "^input:" "$CS" | grep -q "$th" || { echo "FAIL $t 录像带 sha 不在本批 checksums input: 行＝带子换过了，三件通道件与全部钉值作废"; bad=1; }
  done
  [ "$bad" = 0 ] && echo "PASS 三带源流 sha 命中 P5b83 与本批的 input: 钉值＋三条录像带 sha 命中本批 input:" || exit 1
else
  echo "NOTE 引导期：$CS 还没生成 ⇒ 本步只查 P5b83 侧源锚"
  bad=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    [ -f "${REUSE:-$RUN}/aw_$t.jsonl" ] || continue
    h=$(sha256sum "${REUSE:-$RUN}/aw_$t.jsonl" | cut -c1-64)
    grep "^input:" "$CS83" | grep -q "$h" || { echo "FAIL $t 源流 sha 不在 p5b83_checksums.txt 的 input: 行"; bad=1; }
  done
  [ "$bad" = 0 ] || exit 1
fi
echo "== ② 三带通道件现产（两跑逐字节）＋与入库件逐字节 =="
for spec in "${BANDS[@]}"; do
  t="${spec%%:*}"; f="${spec##*:}"
  if [ -n "$REUSE" ]; then
    [ -f "$REUSE/aw_$t.jsonl" ] || fail "--reuse 目录缺 $REUSE/aw_$t.jsonl"
    cp -a "$REUSE/aw_$t.jsonl" "$RUN/aw_$t.jsonl"
  else
    node "$XTOOL" --tape "$t" --frames "$f" --json "$RUN/aw_$t.jsonl" > /dev/null 2>&1 \
      || fail "$t 源流现产非零退出（机器或带子变了？）"
  fi
  node "$TOOL" --from "$RUN/aw_$t.jsonl" --out "$RUN/p87_theta_channel_$t.jsonl" > "$RUN/trim_$t.txt" 2>&1 \
    || fail "$t 裁剪非零退出＝闸门有违例：$(tail -3 "$RUN/trim_$t.txt")"
  node "$TOOL" --from "$RUN/aw_$t.jsonl" --out "$RUN/chb_$t.jsonl" > "$RUN/trimb_$t.txt" 2>&1 \
    || fail "$t 裁剪第二跑非零退出"
  cmp "$RUN/p87_theta_channel_$t.jsonl" "$RUN/chb_$t.jsonl" || fail "$t 两跑通道件不同＝裁剪不确定（纯函数必须同输入同输出）"
  grep -F -q '"schema":"dd2-theta-write-channel/v1"' "$RUN/p87_theta_channel_$t.jsonl" || fail "$t 通道件 meta schema 不对"
  n=$(($(wc -l < "$RUN/p87_theta_channel_$t.jsonl")-1))
  [ "$n" -gt 0 ] || fail "$t 通道件没有数据行（0 行不是『干净』，是没采到）"
  if [ -f "evidence/p87_theta_channel_$t.jsonl" ]; then
    cmp "$RUN/p87_theta_channel_$t.jsonl" "evidence/p87_theta_channel_$t.jsonl" \
      || fail "$t 通道件与入库件逐字节不同＝源流、名册、ROM 或裁剪逻辑变了，领域侧 golden 要一起重录"
    echo "SAME $t 通道件与入库件逐字节相同（$n 行）"
  else
    echo "NOTE 引导期：evidence/p87_theta_channel_$t.jsonl 还没生成 ⇒ 跳过逐字节对照（$n 行）"
  fi
done
echo "== ③ 判据现跑 =="
P87_SRC="$RUN" python3 "$JUDGE" > "$RUN/p87_judge_out.txt" 2>&1 \
  || fail "判据非零退出（红）：$(grep -m3 '^FAIL' "$RUN/p87_judge_out.txt" | head -c 500)"
grep -q '^\[结论\] FAIL=0$' "$RUN/p87_judge_out.txt" || fail "判据 rc=0 但结论行不是 FAIL=0＝退出码与红集合脱钩"
J0="$RUN/p87_judge_out.txt"
for leg in "L0 数据行数" "L1 rout==名册名" "L2 ix==cell-base" "L3 ang 腿 post" "L4 笔数" "L5 逐笔 (cell,post)" "L6 源流 sha"; do
  first=""; all=0
  for spec in "${BANDS[@]}"; do t="${spec%%:*}"
    n=$(grep -c "^PASS \[$t\].*$leg" "$J0" || true)
    [ "${n:-0}" -gt 0 ] || fail "带 $t 的『$leg』一条 PASS 都没有＝这条腿在该带没跑到"
    if [ -z "$first" ]; then first="$n"; elif [ "$n" != "$first" ]; then fail "三带『$leg』条数不等（$first vs $n）"; fi
    all=$((all+n))
  done
  echo "PASS 判据腿『$leg』三带各 $first 条（合计 $all）"
done
if [ -f evidence/p87_judge_out.txt ]; then
  cmp "$RUN/p87_judge_out.txt" evidence/p87_judge_out.txt || fail "判据读数与入库 p87_judge_out.txt 不同"
  echo "SAME 判据读数与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p87_judge_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ④ 电池 =="
P87_SRC="$RUN" P87_SRCDIR="$RUN" python3 "$BATT" --jobs 8 > "$RUN/p87_battery_out.txt" 2>&1 \
  || fail "电池 rc≠0（有 MISSED/BAD 格）：$(tail -8 "$RUN/p87_battery_out.txt")"
grep -q '^\[结论\] BAD/MISSED=0$' "$RUN/p87_battery_out.txt" || fail "电池 BAD/MISSED 非 0"
for want in "BASE=1" "CAUGHT=21" "REGISTER=5" "VACUOUS=2"; do
  grep "^\[电池\]" "$RUN/p87_battery_out.txt" | grep -q "$want" \
    || fail "电池计数缺 $want（现值：$(grep '^\[电池\]' "$RUN/p87_battery_out.txt")）"
done
if [ -f evidence/p87_battery_out.txt ]; then
  cmp "$RUN/p87_battery_out.txt" evidence/p87_battery_out.txt || fail "电池输出与入库件不同"
  echo "SAME 电池输出与入库件逐字节相同"
else
  echo "NOTE 引导期：evidence/p87_battery_out.txt 还没生成 ⇒ 跳过逐字节对照"
fi
echo "== ⑤ 负面证据 grep =="
J="$J0"
for spec in "tape_advL4:3550:302:1935:[80, 176, 208]:{0: 1933, -1: 2}" \
            "tape_play_l12:3710:649:1454:[176, 208]:{0: 1454}" \
            "tape_2p:2742:1235:1030:[80, 176, 208]:{0: 1030}"; do
  t="${spec%%:*}"
  n_rows=$(cut -d: -f2 <<<"$spec"); n_dist=$(cut -d: -f3 <<<"$spec"); n_load=$(cut -d: -f4 <<<"$spec")
  offv=$(cut -d: -f5 <<<"$spec"); fdiff=$(cut -d: -f6- <<<"$spec")
  grep -F -q "[$t] L4 笔数==$n_rows" "$J" || fail "$t 笔数不再是 $n_rows"
  grep -F -q "[$t] L4 排除的 \$0316 笔数==$n_dist" "$J" || fail "$t 排除的 \$0316 笔数不再是 $n_dist"
  grep -F -q "[$t] L4 装载站 ph\$181bd 笔数==$n_load" "$J" || fail "$t 装载站笔数不再是 $n_load"
  grep -F -q "[$t] L5 装载站笔数==P5b86 件行数==$n_load" "$J" || fail "$t 与 P5b86 的装载笔数不再相等"
  grep -F -q "[$t] L3 ang 腿 post 全在 ROM 表 \$81EC 值域内（出表 0）" "$J" || fail "$t ang 腿出现表外值"
  grep -F -q "[$t] L3 obj 腿在 \$81EC 值域**外**的取值==$offv" "$J" || fail "$t obj 腿出表值不再是 $offv"
  grep -F -q "[$t] L5 帧号差分布==$fdiff" "$J" || fail "$t 与 P5b86 的帧号差分布不再是 $fdiff"
  echo "PASS $t 射程五件钉值齐（笔数 $n_rows／排除 $n_dist／装载站 $n_load／obj 出表值 $offv／帧号差 $fdiff）"
done
for t in tape_advL4 tape_play_l12 tape_2p; do
  grep -F -q "[$t] L2 同址跨 leg 的格子==['0x311', '0x312']" "$J" || fail "$t 同址跨 leg 的格子不再是 0x311/0x312"
  grep -F -q "[$t] L3 fill 腿只写 0" "$J" || fail "$t 的 fill 腿不再只写 0"
done
echo "PASS 三带的同址跨 leg 格都只有 \$0311/\$0312（ang 腿 X=2/3 与 obj 腿 X=0/1 撞在同一对字节上）"
echo "NOTE ang 腿取值 ⊆ ROM 表 \$81EC 值域、obj 腿含表外值（80/176/208 一族）⇒ 两条腿不是一套编码"
[ -s "$J" ] || fail "判据档是空的"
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
