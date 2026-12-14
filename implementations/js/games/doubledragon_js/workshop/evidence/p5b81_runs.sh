#!/usr/bin/env bash
# P5b81 验收跑（九步；本批要重跑机器：高槽支路的动态读数只能现产，且必须与 P5b79 基线同口径）：
#   ① 量具自检：node --check ＋ --mv-badlist 必须启动即抛 ＋ --interv 三种坏规格必须启动即抛
#      ＋ 工具 sha 对账（钉档未生成时记 NOTE 跳过＝引导期）＋ 与 P5b79 采集器的 diff 逐字节可重现
#   ② 基线四带各两跑逐字节相同（jsonl＋json＋pin）＋ FAILtags=[]＋OBS=[]
#      ＋ ★四带 jsonl 的 sha 必须等于 evidence/p5b79_checksums.txt 的 input: 四行
#        ＝「派生工具在不干预时与 P5b79 逐字节同口径」的惰性自证（新打印与新字段只在 IV 打开时出现）
#   ③ 惰性档：band0 --interv all --mv-inert 的 jsonl＋json＋pin＋stdout 必须≡基线（装钩不改机器）
#   ④ 强制臂：band0 两跑逐字节＋band1..3 各一跑；每带 FAILtags=[]、C12 PASS、窗口污染 0
#   ⑤ 靶臂：目标帧由 evidence/p81_targets.py 从基线 b0.jsonl 确定性选出；
#      每个 iv 事件的 f 必须落在目标帧集合内；C12 PASS
#   ⑥ 证人：两跑逐字节相同＋FAILtags=[]＋对 evidence/p81_pin_witness.json 零漂移＋与入库读数档逐字节
#   ⑦ 变异电池：与入库 p81_battery_out.txt 逐字节相同＋无 MISSED／BAD＋SRC 原件未漂移
#   ⑧ 静态腿：高段反汇编两跑相同＋必须含 bcc $0b1c4／and #$a0／sta $4（=$0004）／beq $b20e 四个关键站
#      ★期望串一律取反汇编器的打印形态（它把零页 $0004 印成 `$4`），且每步失败必须打印原因
#   ⑨ 钉档自对账：input: 行对本次产物复算＋本批入库件 sha 全 SAME
# 用法: bash evidence/p5b81_runs.sh [输出目录=/tmp/p81_runs]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p81_runs}"; mkdir -p "$RUN"
T=tools/p81_hislot_intervene.js
echo "== ① 量具自检 =="
node --check "$T" || exit 1
if node "$T" --band 0 --frames 20 --mv-badlist > "$RUN/badlist.txt" 2>&1; then
  echo "FAIL --mv-badlist 竟然没抛 ⇒ 链1 字节自检没牙"; exit 1; fi
grep -q "字节自检失败" "$RUN/badlist.txt" && echo "PASS 名册挪一字节＝启动即抛（自检有牙）" || exit 1
bad=0
for spec in "bogus" "frames=" "frames=12x"; do
  if node "$T" --band 0 --frames 20 --interv "$spec" > "$RUN/badiv_$spec.txt" 2>&1; then
    echo "FAIL --interv $spec 竟然没抛"; bad=1; fi
done
[ "$bad" = 0 ] && echo "PASS --interv 坏规格三种全部启动即抛（规格解析有牙）" || exit 1
if [ -f evidence/p5b81_checksums.txt ]; then
  want_sha=$(grep -m1 " $T\$" evidence/p5b81_checksums.txt | cut -d" " -f1)
  got_sha=$(sha256sum "$T" | cut -d" " -f1)
  [ -n "$want_sha" ] && [ "$want_sha" = "$got_sha" ] \
    && echo "SAME 工具 sha 与本批登记相同" || { echo "DIFF 工具 sha got=$got_sha want=${want_sha:-（未登记）}"; exit 1; }
else
  echo "NOTE 引导期：evidence/p5b81_checksums.txt 还没生成 ⇒ 本步跳过 sha 对账（冻结后的全量第二遍严格核对）"
fi
# 派生关系可重现：与已发表的 P5b79 采集器逐字节同 diff（P5b76/77 同口径；无时间戳才能逐字节比）
diff -u --label a/tools/hitgate_carry.js --label b/tools/p81_hislot_intervene.js \
     tools/hitgate_carry.js "$T" > "$RUN/diff.txt"
cmp "$RUN/diff.txt" evidence/p81_tool_diff.txt \
  && echo "SAME 工具差异与入库件逐字节相同（派生关系可重现）" \
  || { echo "FAIL 工具改过但 evidence/p81_tool_diff.txt 没重生成"; exit 1; }
echo "== ② 基线四带各两跑（确定性＋与 P5b79 同口径）=="
bandrun(){ local b="$1" r="$2"
  node "$T" --band "$b" --json "$RUN/b${b}_$r.json" --jsonl "$RUN/b${b}_$r.jsonl" \
    --dump-pin "$RUN/pin_b${b}_$r.json" > "$RUN/b${b}_$r.txt" 2> "$RUN/b${b}_$r.err"
  echo "band$b$r rc=$?" >> "$RUN/rc_$r.txt"; }
for r in a b; do : > "$RUN/rc_$r.txt"; for b in 0 1 2 3; do bandrun "$b" "$r" & done; wait
  for b in 0 1 2 3; do grep -q "^band${b}$r rc=0$" "$RUN/rc_$r.txt" || { echo "FAIL 基线带$b$r 非零退出"; tail -5 "$RUN/b${b}_$r.err"; exit 1; }
    for f in jsonl json; do [ -s "$RUN/b${b}_$r.$f" ] || { echo "缺产物 b${b}_$r.$f"; exit 1; }; done; done; done
for b in 0 1 2 3; do
  for f in jsonl json; do cmp "$RUN/b${b}_a.$f" "$RUN/b${b}_b.$f" && echo "SAME 基线带$b $f 两跑逐字节" || exit 1
    cp "$RUN/b${b}_a.$f" "$RUN/b${b}.$f"; done
  cmp "$RUN/pin_b${b}_a.json" "$RUN/pin_b${b}_b.json" && echo "SAME 基线带$b pin 两跑逐字节" || exit 1
  cp "$RUN/pin_b${b}_a.json" "$RUN/pin_b${b}.json"
  grep -q '^FAILtags= \[\]$' "$RUN/b${b}_a.txt" && grep -q '^OBS= \[\]$' "$RUN/b${b}_a.txt" \
    && echo "PASS 基线带$b FAILtags=[] 且 OBS=[]" || { echo "FAIL 基线带$b"; exit 1; }
  grep -q '\[S13\]' "$RUN/b${b}_a.txt" && { echo "FAIL 基线带$b 竟然打印了 S13＝IV 关着也有新输出"; exit 1; }
  grep -q '"iv"' "$RUN/b${b}.json" && { echo "FAIL 基线带$b json 含 iv 字段＝新字段漏到了关闭档"; exit 1; }
done
python3 - "$RUN" <<'PYEOF' || exit 1
import hashlib,os,sys
RUN=sys.argv[1]
want={}
for ln in open("evidence/p5b79_checksums.txt",encoding="utf-8"):
    p=ln.split()
    if p and p[0]=="input:": want[os.path.basename(p[2])]=p[1]
bad=[];nn=0
for bn,h in sorted(want.items()):
    loc=os.path.join(RUN,bn)
    if not os.path.exists(loc): bad.append("缺 "+loc); continue
    nn+=1
    got=hashlib.sha256(open(loc,"rb").read()).hexdigest()
    if got!=h: bad.append("%s sha %s ≠P5b79 钉档 %s"%(bn,got[:12],h[:12]))
print("  PASS 基线四带 jsonl 与 P5b79 入库 input: 钉档逐字节同口径（%d 带）"%nn if not bad else "  FAIL "+"／".join(bad))
sys.exit(1 if bad else 0)
PYEOF
[ $? = 0 ] || exit 1
echo "== ③ 惰性档（装钩不干预⇒必须≡基线）=="
node "$T" --band 0 --interv all --mv-inert --json "$RUN/inert_b0.json" --jsonl "$RUN/inert_b0.jsonl" \
  --dump-pin "$RUN/pin_inert_b0.json" > "$RUN/inert_b0.txt" 2>&1 || { echo "FAIL 惰性档非零退出"; exit 1; }
cmp "$RUN/inert_b0.jsonl" "$RUN/b0.jsonl" && echo "SAME 惰性档 jsonl≡基线" || exit 1
cmp "$RUN/inert_b0.json" "$RUN/b0.json" && echo "SAME 惰性档 json≡基线" || exit 1
cmp "$RUN/pin_inert_b0.json" "$RUN/pin_b0.json" && echo "SAME 惰性档 pin≡基线" || exit 1
cmp "$RUN/inert_b0.txt" "$RUN/b0_a.txt" && echo "SAME 惰性档 stdout≡基线" || exit 1
echo "== ④ 强制臂（--interv all：band0 两跑＋band1..3 各一跑）=="
ivrun(){ local b="$1" r="$2"
  node "$T" --band "$b" --interv all --json "$RUN/ivb${b}_$r.json" --jsonl "$RUN/ivb${b}_$r.jsonl" \
    --dump-pin "$RUN/pin_ivb${b}_$r.json" > "$RUN/ivb${b}_$r.txt" 2> "$RUN/ivb${b}_$r.err"
  echo "iv$b$r rc=$?" >> "$RUN/rc_iv.txt"; }
: > "$RUN/rc_iv.txt"
for b in 0 1 2 3; do ivrun "$b" a & done; wait
ivrun 0 b
for b in 0 1 2 3; do for r in a b; do [ "$b$r" = "0b" ] || [ "$b" = 0 ] || continue
  grep -q "^iv$b$r rc=0$" "$RUN/rc_iv.txt" || { echo "FAIL 强制臂带$b$r 非零退出"; tail -5 "$RUN/ivb${b}_$r.err"; exit 1; }
  grep -q '^FAILtags= \[\]$' "$RUN/ivb${b}_$r.txt" || { echo "FAIL 强制臂带$b$r FAILtags 非空"; grep '^FAILtags' "$RUN/ivb${b}_$r.txt"; exit 1; }
  grep -q '^PASS C12' "$RUN/ivb${b}_$r.txt" || { echo "FAIL 强制臂带$b$r 没有 PASS C12"; exit 1; }
  grep -q '窗口污染 0' "$RUN/ivb${b}_$r.txt" || { echo "FAIL 强制臂带$b$r 出现窗口污染"; exit 1; }
  n=$(grep -c '"t":"iv"' "$RUN/ivb${b}_$r.jsonl"); [ "$n" -gt 0 ] || { echo "FAIL 强制臂带$b$r 没有 iv 事件"; exit 1; }
  echo "PASS 强制臂带$b$r（iv 事件 $n 笔）"; done; done
cmp "$RUN/ivb0_a.jsonl" "$RUN/ivb0_b.jsonl" && echo "SAME 强制臂带0 jsonl 两跑逐字节" || exit 1
cmp "$RUN/ivb0_a.json" "$RUN/ivb0_b.json" && echo "SAME 强制臂带0 json 两跑逐字节" || exit 1
cmp "$RUN/pin_ivb0_a.json" "$RUN/pin_ivb0_b.json" && echo "SAME 强制臂带0 pin 两跑逐字节" || exit 1
for b in 0 1 2 3; do cp "$RUN/ivb${b}_a.jsonl" "$RUN/ivb${b}.jsonl"; cp "$RUN/ivb${b}_a.json" "$RUN/ivb${b}.json"
  cp "$RUN/pin_ivb${b}_a.json" "$RUN/pin_ivb${b}.json"; done
echo "== ⑤ 靶臂（目标帧从基线确定性选取）=="
FR="$(python3 evidence/p81_targets.py "$RUN/b0.jsonl" 2> "$RUN/target_note.txt")"
echo "     目标帧 $FR（$(cat "$RUN/target_note.txt")）"
node "$T" --band 0 --interv "frames=$FR" --json "$RUN/tvb0.json" --jsonl "$RUN/tvb0.jsonl" \
  --dump-pin "$RUN/pin_tvb0.json" > "$RUN/tvb0.txt" 2>&1 || { echo "FAIL 靶臂非零退出"; tail -5 "$RUN/tvb0.txt"; exit 1; }
grep -q '^FAILtags= \[\]$' "$RUN/tvb0.txt" && grep -q '^PASS C12' "$RUN/tvb0.txt" \
  && echo "PASS 靶臂 FAILtags=[]＋C12 PASS" || { echo "FAIL 靶臂"; exit 1; }
python3 - "$RUN" "$FR" <<'PYEOF' || exit 1
import json,os,sys
RUN,fr=sys.argv[1],set(int(x) for x in sys.argv[2].split(","))
iv=[json.loads(l) for l in open(os.path.join(RUN,"tvb0.jsonl"),encoding="utf-8") if l.strip()]
iv=[e for e in iv if e.get("t")=="iv"]
out=[e["f"] for e in iv if e["f"] not in fr]
hit=len(set(e["f"] for e in iv)&fr)
print("  %s 靶臂 iv 事件 %d 笔，命中目标帧 %d/%d，越界 %d"%("PASS" if iv and not out else "FAIL",len(iv),hit,len(fr),len(out)))
sys.exit(0 if (iv and not out) else 1)
PYEOF
[ $? = 0 ] || exit 1
echo "== ⑥ 证人（两跑＋钉档零漂移＋与入库读数档逐字节）=="
for r in a b; do
  python3 evidence/p81_witness.py "$RUN" --pin evidence/p81_pin_witness.json \
    --pindump "$RUN/wit_pin_$r.json" > "$RUN/wit_$r.txt" 2>&1 \
    || { echo "证人 FAIL≠0"; tail -25 "$RUN/wit_$r.txt"; exit 1; }
done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑逐字节" || exit 1
grep -q '^FAILtags= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAILtags=[]" || exit 1
for r in a b; do cmp "$RUN/wit_pin_$r.json" evidence/p81_pin_witness.json && echo "SAME 读数钉档 $r" || exit 1; done
cmp "$RUN/wit_a.txt" evidence/p81_witness_out.txt && echo "SAME 证人与入库读数档" || exit 1
echo "== ⑦ 变异电池 =="
python3 evidence/p81_battery.py --src "$RUN" > "$RUN/battery_out.txt" 2>&1 || true
tail -4 "$RUN/battery_out.txt"
grep -q "未漂移" "$RUN/battery_out.txt" || { echo "违例：电池写穿了 SRC 原件"; exit 1; }
grep -qE "^TOTAL \{[^}]*'MISSED'" "$RUN/battery_out.txt" && { echo "违例：出现 MISSED"; exit 1; }
grep -qE "^TOTAL \{[^}]*'BAD'" "$RUN/battery_out.txt" && { echo "违例：出现 BAD"; exit 1; }
cmp "$RUN/battery_out.txt" evidence/p81_battery_out.txt && echo "SAME 电池与入库读数档" || exit 1
echo "== ⑧ 静态腿（高段反汇编两跑相同）=="
for r in a b; do node tools/dis_span.js 0x0b14b-0x0b210 > "$RUN/dis_$r.txt" 2>&1 || exit 1; done
cmp "$RUN/dis_a.txt" "$RUN/dis_b.txt" && echo "SAME 静态腿两跑" || exit 1
for pat in 'ph\$0b155  bcc ph\$b1c4' 'ph\$0b1a1  and #\$a0' 'ph\$0b1ab  sta \$4' 'ph\$0b19d  beq ph\$b20e'; do
  grep -q "$pat" "$RUN/dis_a.txt" || { echo "FAIL 静态腿缺关键站「$pat」（期望串必须取反汇编器打印形态）"; exit 1; }
done
echo "PASS 静态腿含 bcc \$0b1c4、置位段入口 and #\$a0、bit0 站 sta \$4（＝\$0004）、匹配腿 beq \$b20e"
echo "== ⑨ 钉档自对账 =="
python3 - "$RUN" <<'PYEOF' || exit 1
import hashlib,os,sys
RUN=sys.argv[1]
def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
bad=[];nn=0;nn2=0
for ln in open("evidence/p5b81_checksums.txt",encoding="utf-8"):
    ln=ln.rstrip("\n")
    if not ln or ln.startswith("#"): continue
    parts=ln.split()
    if parts[0]=="input:":
        h=parts[1]; bn=os.path.basename(parts[2]); loc=os.path.join(RUN,bn); nn+=1
        if not os.path.exists(loc): bad.append("缺产物 "+loc)
        elif sha(loc)!=h: bad.append("漂移 "+bn)
    else:
        h,f=parts; nn2+=1
        if not os.path.exists(f): bad.append("缺入库件 "+f)
        elif sha(f)!=h: bad.append("入库件漂移 "+f)
print("  input 钉档 %d 件对本次产物全 SAME；本批入库件 %d 件 sha 全 SAME"%(nn,nn2) if not bad
      else "  违例 "+" ".join(bad))
sys.exit(1 if bad else 0)
PYEOF
echo "ALL STEPS PASS"
