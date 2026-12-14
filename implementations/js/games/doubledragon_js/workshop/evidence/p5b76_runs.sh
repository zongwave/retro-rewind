#!/usr/bin/env bash
# P5b76 验收跑（六步；本批**要重跑机器**——干预腿没有现成事件流可复用）：
#   ① 工具差异可重现：新量具与已发表采集器的 diff 逐字节等于入库 evidence/p5b76_tool_diff.txt
#      （⇒ 干预腿的每一行改动都在明面上，不存在"看不见的改动"）
#   ② 拷贝保真：基线腿两跑逐字节相同，且 jsonl/json 的 sha256 与 P5b70 入库钉档逐件相同
#      （⇒ 拷贝没改坏机器；这一步不过，后面所有干预读数一律作废）
#   ③ 五条腿各起一个进程（P5b10 纪律：一进程一 Machine），逐腿断言 poke 命中＋还原＋clobber=0＋ poke 窗口内零中断
#   ④ 证人：两跑逐字节相同＋FAIL=0＋对 evidence/p5b76_pin_legs.json 零漂移
#   ⑤ 变异电池：与入库 p5b76_battery_out.txt 逐字节相同＋无 MISSED/BAD
#   ⑥ 静态腿：两条扫描链反汇编两跑相同＋与 P5b75 入库反汇编相同
# 用法: bash evidence/p5b76_runs.sh [输出目录=/tmp/p76_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p76_run}"; mkdir -p "$RUN"
echo "== ① 工具差异可重现 =="
diff -u --label a/tools/window_valuesrc.js --label b/tools/p5b76_bit7_intervene.js \
     tools/window_valuesrc.js tools/p5b76_bit7_intervene.js > "$RUN/diff.txt"
cmp "$RUN/diff.txt" evidence/p5b76_tool_diff.txt && echo "SAME 工具差异与入库件逐字节相同" || exit 1
node --check tools/p5b76_bit7_intervene.js || exit 1
echo "== ② 基线腿两跑＋与 P5b70 钉档 sha 对账 =="
for r in a b; do
  node tools/p5b76_bit7_intervene.js --band 0 --frames 6000 \
    --json "$RUN/baseline_$r.json" --jsonl "$RUN/baseline_$r.jsonl" > "$RUN/baseline_$r.txt" 2>&1 || exit 1
done
cmp "$RUN/baseline_a.jsonl" "$RUN/baseline_b.jsonl" && echo "SAME 基线 jsonl 两跑" || exit 1
cmp "$RUN/baseline_a.json"  "$RUN/baseline_b.json"  && echo "SAME 基线 json 两跑"  || exit 1
sed 's/  GEN→//' "$RUN/baseline_a.txt" > "$RUN/baseline_a.clean"
sed 's/  GEN→//' "$RUN/baseline_b.txt" > "$RUN/baseline_b.clean"
cmp "$RUN/baseline_a.clean" "$RUN/baseline_b.clean" && echo "SAME 基线 stdout 两跑" || exit 1
cp "$RUN/baseline_a.jsonl" "$RUN/baseline.jsonl"; cp "$RUN/baseline_a.json" "$RUN/baseline.json"
# 注：sha 对账读的是 baseline_a.*（首跑产物），且管道改成进程替换——
#     `... | while read` 的子 shell 里 exit 1 只会退出子 shell，父脚本会带着红字继续往下跑。
while read -r tag h f; do
  ext=${f##*.}; a=$(sha256sum "$RUN/baseline_a.$ext" | cut -d' ' -f1)
  [ "$a" = "$h" ] && echo "SAME $f（拷贝保真）" || { echo "DIFF $f got=$a want=$h ⇒ 本批干预读数作废"; exit 1; }
done < <(grep '^input:' evidence/p5b75_checksums.txt | grep -E 'b0\.(jsonl|json)$')
echo "== ③ 五条干预腿（一腿一进程）=="
leg(){ local n="$1"; shift
  node tools/p5b76_bit7_intervene.js --band 0 --frames 6000 --json "$RUN/$n.json" \
    --jsonl "$RUN/$n.jsonl" --mutlog "$RUN/$n.mut.json" "$@" > "$RUN/$n.txt" 2>&1 \
    || { echo "FAIL 腿 $n"; exit 1; }
  echo "  $n $(grep -m1 '^MUT ' "$RUN/$n.txt")"; }
leg U_land  --mut 3760:0:to0 & leg V_land --mut 3758:0:to1 & leg U_ang --mut 3360:0:to0 &
leg V_ang   --mut 3797:0:to1 & leg N_inert --mut 3758:0:to0 &
wait
python3 - "$RUN" <<'PYEOF' || exit 1
import json,sys,os
RUN=sys.argv[1]; bad=[]
for n,inert in (("U_land",0),("V_land",0),("U_ang",0),("V_ang",0),("N_inert",1)):
    # 腿是后台进程：函数里的 exit 1 只退子 shell，父脚本收不到 ⇒ 先按产物存在性兜底
    miss=[f for f in ("%s.json"%n,"%s.jsonl"%n,"%s.mut.json"%n) if not os.path.exists(os.path.join(RUN,f))]
    if miss:
        print("  缺腿 %s：%s"%(n," ".join(miss))); sys.exit(1)
    d=json.load(open("%s/%s.mut.json"%(RUN,n))); p=d.get("poke"); r=(p or {}).get("restore") or {}
    if not p: bad.append(n+":没命中")
    elif p.get("inert")!=inert: bad.append(n+":inert 旗标 %s≠%d"%(p.get("inert"),inert))
    elif r.get("clobber")!=0: bad.append(n+":clobber=%s"%r.get("clobber"))
    elif r.get("intrInside")!=0: bad.append(n+":poke 窗口内中断 %s"%r.get("intrInside"))
print("  poke 现场五条全干净（命中／还原／clobber=0／poke 窗口内零中断）" if not bad else "  违例 "+" ".join(bad))
sys.exit(1 if bad else 0)
PYEOF
echo "== ④ 证人 =="
for r in a b; do python3 evidence/p5b76_witness.py "$RUN" --pin evidence/p5b76_pin_legs.json \
    --pindump "$RUN/pin_$r.json" > "$RUN/wit_$r.txt" 2>&1 || { echo "证人 FAIL≠0（rc=$?）"; exit 1; }; done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑" || exit 1
grep -q '^FAILtags= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAILtags=[]" || exit 1
for b in a b; do cmp "$RUN/pin_$b.json" evidence/p5b76_pin_legs.json && echo "SAME 腿级钉档 $b"; done
cmp "$RUN/wit_a.txt" evidence/p5b76_witness_out.txt && echo "SAME 证人与入库读数档" || exit 1
echo "== ⑤ 变异电池 =="
python3 evidence/p5b76_battery.py "$RUN" > "$RUN/battery_out.txt" 2>&1 || true
tail -2 "$RUN/battery_out.txt"
grep -q "^TOTAL {[^}]*'MISSED'" "$RUN/battery_out.txt" && { echo "违例：出现 MISSED"; exit 1; }
grep -q "^TOTAL {[^}]*'BAD'" "$RUN/battery_out.txt" && { echo "违例：出现 BAD"; exit 1; }
cmp "$RUN/battery_out.txt" evidence/p5b76_battery_out.txt && echo "SAME 电池与入库读数档" || exit 1
echo "== ⑥ 静态腿 =="
node tools/dis_span.js 0x1807d-0x180a4 0x080a0-0x080d0 > "$RUN/dis_a.txt" 2>&1 || exit 1
node tools/dis_span.js 0x1807d-0x180a4 0x080a0-0x080d0 > "$RUN/dis_b.txt" 2>&1 || exit 1
cmp "$RUN/dis_a.txt" "$RUN/dis_b.txt" && echo "SAME 静态腿两跑" || exit 1
cmp "$RUN/dis_a.txt" evidence/p5b75_disasm.txt && echo "SAME 静态腿与 P5b75 入库反汇编" || exit 1
echo "== ⑦ 钉档自对账（校验和里钉的是 /tmp 路径 ⇒ 必须能对本次产物执行，否则哈希钉不可用）=="
python3 - "$RUN" <<'PYEOF' || exit 1
import hashlib,os,sys
RUN=sys.argv[1]
def sha(path):
    h=hashlib.sha256()
    with open(path,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
bad=[]; nn=0; nn2=0
for ln in open("evidence/p5b76_checksums.txt",encoding="utf-8"):
    ln=ln.rstrip("\n")
    if not ln or ln.startswith("#"): continue
    parts=ln.split()
    if parts[0] in ("input:","leg:"):
        h=parts[1]
        # 钉档里写的是历史 /tmp 路径；本步比的是**本次产物**：b0.* ↔ baseline.*，腿名直接同名
        bn=os.path.basename(parts[2])
        bn="baseline."+bn.split(".",1)[1] if bn.startswith("b0.") else bn
        loc=os.path.join(RUN,bn)
        nn+=1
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
