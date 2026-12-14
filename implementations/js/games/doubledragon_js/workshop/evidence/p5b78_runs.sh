#!/usr/bin/env bash
# P5b78 验收跑（七步；本批**要重跑机器**：读侧取证没有可复用的现成事件流）：
#   ① 量具自检：node --check ＋ 链1 名册逐字节自检的**反向兜底**（--mv-badlist 必须启动即抛，
#      不抛＝自检没牙）＋工具 sha 与 evidence/p5b78_checksums.txt 登记对账
#   ② 四带各两跑逐字节相同（jsonl＋json）——确定性不过 ⇒ 全部读数作废
#   ③ 工具侧四带 FAILtags=[]（钩外读写笔＝0 也在其中）
#   ④ 证人：两跑逐字节相同＋FAILtags=[]＋对 evidence/p5b78_pin_witness.json 零漂移＋与入库读数档逐字节
#   ⑤ 变异电池：与入库 p5b78_battery_out.txt 逐字节相同＋无 MISSED/BAD＋SRC 原件未漂移
#   ⑥ 静态腿：两段反汇编两跑相同（比较站与闸门区 0x0b18c-0x0b210／记录站区 0x0b260-0x0b2e0）
#   ⑦ 钉档自对账：input: 行钉的是历史 /tmp 产物 ⇒ 必须能对**本次产物**算出同一个哈希
# 用法: bash evidence/p5b78_runs.sh [输出目录=/tmp/p78_runs]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p78_runs}"; mkdir -p "$RUN"
echo "== ① 量具自检 =="
node --check tools/c03c1_reads.js || exit 1
if node tools/c03c1_reads.js --band 0 --frames 20 --mv-badlist > "$RUN/badlist.txt" 2>&1; then
  echo "FAIL --mv-badlist 竟然没抛 ⇒ 链1 字节自检没牙"; exit 1
fi
grep -q "字节自检失败" "$RUN/badlist.txt" && echo "PASS 名册挪一字节＝启动即抛（自检有牙）" || exit 1
want_sha=$(grep -m1 ' tools/c03c1_reads.js$' evidence/p5b78_checksums.txt | cut -d' ' -f1)
got_sha=$(sha256sum tools/c03c1_reads.js | cut -d' ' -f1)
[ -n "$want_sha" ] && [ "$want_sha" = "$got_sha" ] \
  && echo "SAME 工具 sha 与本批登记相同" || { echo "DIFF 工具 sha got=$got_sha want=$want_sha"; exit 1; }
echo "== ② 四带各两跑（确定性）=="
bandrun(){ local b="$1" r="$2"
  node tools/c03c1_reads.js --band "$b" --json "$RUN/b${b}_$r.json" --jsonl "$RUN/b${b}_$r.jsonl" \
    --dump-pin "$RUN/pin_b${b}_$r.json" > "$RUN/b${b}_$r.txt" 2> "$RUN/b${b}_$r.err"
  echo "band$b$r rc=$?" >> "$RUN/rc_$r.txt"; }
for r in a b; do : > "$RUN/rc_$r.txt"; for b in 0 1 2 3; do bandrun "$b" "$r" & done; wait
  for b in 0 1 2 3; do grep -q "^band${b}$r rc=0$" "$RUN/rc_$r.txt" || { echo "FAIL 带$b$r 非零退出"; exit 1; }
    for f in jsonl json; do [ -s "$RUN/b${b}_$r.$f" ] || { echo "缺产物 b${b}_$r.$f"; exit 1; }; done; done; done
for b in 0 1 2 3; do
  for f in jsonl json; do
    cmp "$RUN/b${b}_a.$f" "$RUN/b${b}_b.$f" && echo "SAME 带$b $f 两跑逐字节" || exit 1
    cp "$RUN/b${b}_a.$f" "$RUN/b${b}.$f"
  done
done
echo "== ③ 工具侧四带 FAILtags=[] =="
for b in 0 1 2 3; do grep -q '^FAILtags= \[\]$' "$RUN/b${b}_a.txt" \
  && echo "PASS 带$b 工具 FAILtags=[]" || { echo "FAIL 带$b"; exit 1; }; done
echo "== ④ 证人（两跑＋钉档零漂移＋与入库读数档逐字节）=="
for r in a b; do
  python3 evidence/p5b78_witness.py "$RUN" --pin evidence/p5b78_pin_witness.json \
    --pindump "$RUN/wit_pin_$r.json" > "$RUN/wit_$r.txt" 2>&1 \
    || { echo "证人 FAIL≠0（rc=$?）"; cat "$RUN/wit_$r.txt" | tail -20; exit 1; }
done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑逐字节" || exit 1
grep -q '^FAILtags= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAILtags=[]" || exit 1
for r in a b; do cmp "$RUN/wit_pin_$r.json" evidence/p5b78_pin_witness.json && echo "SAME 读数钉档 $r" || exit 1; done
cmp "$RUN/wit_a.txt" evidence/p5b78_witness_out.txt && echo "SAME 证人与入库读数档" || exit 1
echo "== ⑤ 变异电池 =="
python3 evidence/p5b78_battery.py --src "$RUN" > "$RUN/battery_out.txt" 2>&1 || true
tail -3 "$RUN/battery_out.txt"
grep -q "未漂移" "$RUN/battery_out.txt" || { echo "违例：电池写穿了 SRC 原件"; exit 1; }
grep -qE "^TOTAL \{[^}]*'MISSED'" "$RUN/battery_out.txt" && { echo "违例：出现 MISSED"; exit 1; }
grep -qE "^TOTAL \{[^}]*'BAD'" "$RUN/battery_out.txt" && { echo "违例：出现 BAD"; exit 1; }
cmp "$RUN/battery_out.txt" evidence/p5b78_battery_out.txt && echo "SAME 电池与入库读数档" || exit 1
echo "== ⑥ 静态腿（dis_span 参数＝phys 区间）=="
for r in a b; do node tools/dis_span.js 0x0b18c-0x0b210 0x0b260-0x0b2e0 > "$RUN/dis_$r.txt" 2>&1 || exit 1; done
cmp "$RUN/dis_a.txt" "$RUN/dis_b.txt" && echo "SAME 静态腿两跑" || exit 1
grep -q 'ph\$0b19a  cmp \$03c1,X' "$RUN/dis_a.txt" && grep -q 'ph\$0b2d1  sta \$03ee,X' "$RUN/dis_a.txt" \
  && grep -q 'ph\$0b2d5  sta \$03e0,X' "$RUN/dis_a.txt" \
  && echo "PASS 静态腿含比较站 ph\$0b19a 与记录站 ph\$0b2d1/ph\$0b2d5" || exit 1
echo "== ⑦ 钉档自对账 =="
python3 - "$RUN" <<'PYEOF' || exit 1
import hashlib,os,sys
RUN=sys.argv[1]
def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()
bad=[]; nn=0; nn2=0
for ln in open("evidence/p5b78_checksums.txt",encoding="utf-8"):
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
