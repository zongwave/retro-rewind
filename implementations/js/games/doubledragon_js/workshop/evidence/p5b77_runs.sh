#!/usr/bin/env bash
# P5b77 验收跑（七步；本批**要重跑机器**——带 1/2/3 的干预腿没有现成事件流可复用）：
#   ① 工具一字未改：新量具与已发表采集器的 diff 逐字节等于入库 evidence/p5b76_tool_diff.txt，
#      且工具 sha256 等于 P5b76 校验和里的登记 ⇒ "本批只是把同一段 poke 挪到别的带"这句口号有据
#   ② 拷贝保真（三带各自）：基线腿两跑逐字节相同，且 jsonl/json 的 sha256 与 P5b70/P5b75 钉档逐件相同
#      （这一步不过 ⇒ 该带所有干预读数一律作废）
#   ③ 九条干预腿各起一个进程（P5b10 纪律：一进程一 Machine），逐腿断言 poke 命中＋inert 旗标
#      ＋restorePh=ph$18086（还原点在 poke["restore"] 里，不在 poke 顶层——首版按顶层取，九腿全报 None）
#      ＋clobber=0＋poke 窗口内零中断；腿名/帧/槽/方向从 evidence/p5b77_legs.json 读，不在脚本里重抄一遍
#   ④ 证人：两跑逐字节相同＋FAILtags=[]＋对 evidence/p5b77_pin_legs.json 零漂移＋与入库读数档逐字节
#   ⑤ 变异电池：与入库 p5b77_battery_out.txt 逐字节相同＋无 MISSED/BAD
#   ⑥ 静态腿：两段反汇编两跑相同（bit7 纯置位站 ph$0a026-$0a02a ／ 带 2 窗口体装载站 ph$181b0-$181f5）
#   ⑦ 钉档自对账（input:/leg: 钉的是历史 /tmp 路径 ⇒ 必须能对**本次产物**执行，否则哈希钉不可用）
# 用法: bash evidence/p5b77_runs.sh [输出目录=/tmp/p77_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p77_run}"; mkdir -p "$RUN"
echo "== ① 工具一字未改 =="
diff -u --label a/tools/window_valuesrc.js --label b/tools/p5b76_bit7_intervene.js \
     tools/window_valuesrc.js tools/p5b76_bit7_intervene.js > "$RUN/diff.txt"
cmp "$RUN/diff.txt" evidence/p5b76_tool_diff.txt && echo "SAME 工具差异与 P5b76 入库件逐字节相同" || exit 1
node --check tools/p5b76_bit7_intervene.js || exit 1
want_sha=$(grep -m1 ' tools/p5b76_bit7_intervene.js$' evidence/p5b76_checksums.txt | cut -d' ' -f1)
got_sha=$(sha256sum tools/p5b76_bit7_intervene.js | cut -d' ' -f1)
[ -n "$want_sha" ] && [ "$want_sha" = "$got_sha" ] \
  && echo "SAME 工具 sha 与 P5b76 登记相同（本批零改动）" || { echo "DIFF 工具 sha got=$got_sha want=$want_sha"; exit 1; }
echo "== ② 三条带的基线腿（各两跑＋与 P5b70/P5b75 钉档 sha 对账）=="
base(){ local b="$1" r="$2"
  node tools/p5b76_bit7_intervene.js --band "$b" \
    --json "$RUN/b${b}_base_$r.json" --jsonl "$RUN/b${b}_base_$r.jsonl" \
    > "$RUN/b${b}_base_$r.txt" 2> "$RUN/b${b}_base_$r.err" || { echo "FAIL 基线腿 带$b$r"; exit 1; } }
for r in a b; do for b in 1 2 3; do base "$b" "$r" & done; wait; done
for b in 1 2 3; do
  cmp "$RUN/b${b}_base_a.jsonl" "$RUN/b${b}_base_b.jsonl" && echo "SAME 带$b 基线 jsonl 两跑" || exit 1
  cmp "$RUN/b${b}_base_a.json"  "$RUN/b${b}_base_b.json"  && echo "SAME 带$b 基线 json 两跑"  || exit 1
  # 后台进程的 exit 1 只退子 shell ⇒ 父脚本必须按产物存在性兜底
  for f in jsonl json; do
    [ -s "$RUN/b${b}_base_a.$f" ] || { echo "缺产物 b${b}_base_a.$f"; exit 1; }
    cp "$RUN/b${b}_base_a.$f" "$RUN/b${b}_base.$f"
  done
done
# 注：sha 对账读的是 *_a.*（首跑产物），且管道用进程替换——
#     `... | while read` 的子 shell 里 exit 1 只退子 shell，父脚本会带着红字继续往下跑。
while read -r tag h f; do
  bn=$(basename "$f"); ext=${bn##*.}; b=$(echo "$bn" | sed -E 's/^b([0-9]+)\..*/\1/')
  [ "$b" = "0" ] && continue
  a=$(sha256sum "$RUN/b${b}_base_a.$ext" | cut -d' ' -f1)
  [ "$a" = "$h" ] && echo "SAME $bn（带$b 拷贝保真）" || { echo "DIFF $bn got=$a want=$h ⇒ 带$b 干预读数作废"; exit 1; }
done < <(grep '^input:' evidence/p5b75_checksums.txt)
echo "== ③ 九条干预腿（一腿一进程；腿表读自 evidence/p5b77_legs.json）=="
python3 - "$RUN" > "$RUN/legs.tsv" <<'PYEOF'
import json,os,sys
RUN=sys.argv[1]
SPEC=json.load(open("evidence/p5b77_legs.json",encoding="utf-8"))
for band in ("1","2","3"):
    for L in SPEC[band]:
        # 文件名前缀必须与证人一致：证人读 b{带}_{腿}.*（本批首版漏了 b，证人会找不到腿文件）
        print("b%s_%s\t%s\t%d\t%d\t%s\t%d"%(band,L["name"],band,L["f"],L["slot"],L["mode"],
              1 if L["name"]=="N_inert" else 0))
PYEOF
[ "$(wc -l < "$RUN/legs.tsv")" = "9" ] || { echo "腿表行数 != 9"; exit 1; }
leg(){ local tag="$1" band="$2" f="$3" slot="$4" mode="$5"
  node tools/p5b76_bit7_intervene.js --band "$band" \
    --json "$RUN/$tag.json" --jsonl "$RUN/$tag.jsonl" --mutlog "$RUN/$tag.mut.json" \
    --mut "$f:$slot:$mode" > "$RUN/$tag.out" 2> "$RUN/$tag.err" || { echo "FAIL 腿 $tag"; exit 1; }
  echo "  $tag $f:$slot:$mode"; }
while IFS=$'\t' read -r tag band f slot mode inert; do
  leg "$tag" "$band" "$f" "$slot" "$mode" &
done < "$RUN/legs.tsv"
wait
python3 - "$RUN" <<'PYEOF' || exit 1
import json,sys,os
RUN=sys.argv[1]; bad=[]; n=0
for ln in open(os.path.join(RUN,"legs.tsv"),encoding="utf-8"):
    tag,band,f,slot,mode,inert=ln.rstrip("\n").split("\t")
    miss=[x for x in ("%s.jsonl"%tag,"%s.json"%tag,"%s.mut.json"%tag) if not os.path.exists(os.path.join(RUN,x))]
    n+=1
    if miss:
        print("  缺腿 %s：%s"%(tag," ".join(miss))); sys.exit(1)
    d=json.load(open(os.path.join(RUN,"%s.mut.json"%tag),encoding="utf-8")); p=d.get("poke") or {}
    r=p.get("restore") or {}
    if not p: bad.append(tag+":没命中")
    elif p.get("inert")!=int(inert): bad.append(tag+":inert 旗标 %s≠%s"%(p.get("inert"),inert))
    elif r.get("restorePh")!="ph$18086": bad.append(tag+":还原点 %s"%r.get("restorePh"))
    elif r.get("clobber")!=0: bad.append(tag+":clobber=%s"%r.get("clobber"))
    elif r.get("intrInside")!=0: bad.append(tag+":poke 窗口内中断 %s"%r.get("intrInside"))
print("  poke 现场 %d 条全干净（命中／restorePh=ph$18086／clobber=0／poke 窗口内零中断）"%n
      if not bad else "  违例 "+" ".join(bad))
sys.exit(1 if bad else 0)
PYEOF
echo "== ④ 证人（两跑＋钉档零漂移＋与入库读数档逐字节）=="
for r in a b; do
  python3 evidence/p5b77_witness.py "$RUN" --pin evidence/p5b77_pin_legs.json \
    --pindump "$RUN/pin_$r.json" > "$RUN/wit_$r.txt" 2>&1 \
    || { echo "证人 FAIL≠0（rc=$?）"; exit 1; }
done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑" || exit 1
grep -q '^FAILtags= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAILtags=[]" || exit 1
for r in a b; do cmp "$RUN/pin_$r.json" evidence/p5b77_pin_legs.json && echo "SAME 腿级钉档 $r" || exit 1; done
cmp "$RUN/wit_a.txt" evidence/p5b77_witness_out.txt && echo "SAME 证人与入库读数档" || exit 1
echo "== ⑤ 变异电池 =="
python3 evidence/p5b77_battery.py "$RUN" > "$RUN/battery_out.txt" 2>&1 || true
tail -2 "$RUN/battery_out.txt"
grep -q "^TOTAL {[^}]*'MISSED'" "$RUN/battery_out.txt" && { echo "违例：出现 MISSED"; exit 1; }
grep -q "^TOTAL {[^}]*'BAD'" "$RUN/battery_out.txt" && { echo "违例：出现 BAD"; exit 1; }
cmp "$RUN/battery_out.txt" evidence/p5b77_battery_out.txt && echo "SAME 电池与入库读数档" || exit 1
echo "== ⑥ 静态腿（dis_span 的参数是 phys 区间）=="
for r in a b; do node tools/dis_span.js 0x0a00a-0x0a04a 0x181b0-0x181f5 > "$RUN/dis_$r.txt" 2>&1 || exit 1; done
cmp "$RUN/dis_a.txt" "$RUN/dis_b.txt" && echo "SAME 静态腿两跑" || exit 1
grep -q 'ph\$0a028  ora #\$80' "$RUN/dis_a.txt" && grep -q 'ph\$181bd  sta \$030f,X' "$RUN/dis_a.txt" \
  && echo "PASS 静态腿含 bit7 纯置位站 ph\$0a028 与带 2 窗口体装载站 ph\$181bd" || exit 1
echo "== ⑦ 钉档自对账 =="
python3 - "$RUN" <<'PYEOF' || exit 1
import hashlib,os,sys
RUN=sys.argv[1]
def sha(path):
    h=hashlib.sha256()
    with open(path,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
bad=[]; nn=0; nn2=0
for ln in open("evidence/p5b77_checksums.txt",encoding="utf-8"):
    ln=ln.rstrip("\n")
    if not ln or ln.startswith("#"): continue
    parts=ln.split()
    if parts[0] in ("input:","leg:"):
        h=parts[1]; bn=os.path.basename(parts[2])
        # 钉档写的是历史路径，两种行按**标签**分别映射（不按文件名猜，否则会误改腿名）：
        #   input: b{N}.{ext}      ↔ 本次 b{N}_base.{ext}
        #   leg:   b{N}_{腿}.{ext} ↔ 本次同名
        if parts[0]=="input:":
            stem,ext=bn.split(".",1); bn=stem+"_base."+ext
        loc=os.path.join(RUN,bn); nn+=1
        if not os.path.exists(loc): bad.append("缺产物 "+loc)
        elif sha(loc)!=h: bad.append("漂移 "+os.path.basename(loc))
    else:
        h,f=parts; nn2+=1
        if not os.path.exists(f): bad.append("缺入库件 "+f)
        elif sha(f)!=h: bad.append("入库件漂移 "+f)
print("  input/leg 钉档 %d 件全 SAME；本批入库件 %d 件 sha 全 SAME"%(nn,nn2) if not bad
      else "  违例 "+" ".join(bad))
sys.exit(1 if bad else 0)
PYEOF
echo "ALL STEPS PASS"
