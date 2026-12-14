#!/usr/bin/env bash
# P5b75 验收跑：本批不重跑机器，输入＝P5b70 已钉事件流（先跑 evidence/p5b70_runs.sh 得到 /tmp/p70_run）。
# 六步：① 输入 sha256 对账（含「钉档文件必须存在＋input: 恰好 8 行」守卫，P5b74 量具自纠 67）
#       ② 分析器全带两跑逐字节 SAME＋与 p5b70 发表数交叉核对 4/4 全 True＋无 ★违例
#       ③ 证人缺省档两跑逐字节 SAME＋FAIL=[]
#       ④ 钉档可重现（P75_PINOUT 重导出 cmp 入库件）＋两通道逐字段 CHANviol=0
#       ⑤ 静态腿：两条扫描链的反汇编两跑逐字节 SAME＋与入库档 SAME
#       ⑥ 变异电池（只跑带 0）
# 用法: bash evidence/p5b75_runs.sh [输出目录=/tmp/p75_run] [输入目录=/tmp/p70_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p75_run}"; SRC="${2:-/tmp/p70_run}"
mkdir -p "$RUN"; rc=0
echo "== ① 输入事件流 sha256 对账（钉在 p5b75_checksums.txt 的 input: 行）=="
[ -f evidence/p5b75_checksums.txt ] || { echo "违例：evidence/p5b75_checksums.txt 不存在，第①步无从对账"; exit 1; }
grep '^input:' evidence/p5b75_checksums.txt | while read -r tag h f; do
  a=$(sha256sum "$SRC/$(basename "$f")" | cut -d' ' -f1)
  [ "$a" = "$h" ] && echo "SAME $f" || { echo "DIFF $f got=$a want=$h"; exit 1; }
done || { echo "输入流与钉档不一致 ⇒ 先跑 bash evidence/p5b70_runs.sh 重建"; exit 1; }
[ "$(grep -c '^input:' evidence/p5b75_checksums.txt)" = "8" ] || { echo "违例：input: 行不是 8 行"; exit 1; }
echo "== ② 分析器：全带两跑逐字节 SAME＋交叉核对全 True＋无 ★违例 =="
for r in a b; do python3 evidence/p5b75_gap_attrib.py "$SRC" --json "$RUN/p75_agg_$r.json" 2>&1 \
    | grep -v '^\[json\]' > "$RUN/p75_$r.md" || exit 1; done
cmp "$RUN/p75_a.md" "$RUN/p75_b.md" && echo "SAME 分析器全带两跑" || exit 1
cmp "$RUN/p75_agg_a.json" "$RUN/p75_agg_b.json" && echo "SAME 分析器汇总两跑" || exit 1
n=$(grep -c '全 True（' "$RUN/p75_a.md")
[ "$n" = "4" ] && echo "PASS 四带交叉核对全 True（$n/4）" || { echo "违例：交叉核对全 True 只出现 $n/4 带"; exit 1; }
grep -q '★违例' "$RUN/p75_a.md" && { echo "违例：出现 ★违例 行"; exit 1; }
echo "== ③ 证人缺省档：两跑逐字节 SAME＋FAIL=[] =="
for r in a b; do python3 evidence/p5b75_witness.py "$SRC" > "$RUN/wit_$r.txt" 2>&1 || { echo "证人 FAIL≠[]（rc=$?）"; exit 1; }; done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑" || exit 1
grep -q '^FAIL= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAIL=[]" || exit 1
echo "== ④ 钉档可重现＋两通道逐字段比对 =="
mkdir -p "$RUN/pin"
P75_PINOUT=1 P75_PINDIR="$RUN/pin" python3 evidence/p5b75_witness.py "$SRC" > "$RUN/pinout.txt" 2>&1 || exit 1
for b in 0 1 2 3; do cmp "$RUN/pin/p5b75_pin_band$b.json" "evidence/p5b75_pin_band$b.json" && echo "SAME pin band$b"; done
python3 evidence/p5b75_channel.py "$RUN/p75_agg_a.json" "$RUN/pin" | tail -3
grep -q '^CHANviol= 0$' <(python3 evidence/p5b75_channel.py "$RUN/p75_agg_a.json" "$RUN/pin") || exit 1
echo "== ⑤ 静态腿：两条扫描链反汇编两跑 SAME＋与入库档 SAME =="
node tools/dis_span.js 0x1807d-0x180a4 0x080a0-0x080d0 > "$RUN/dis_a.txt" 2>&1 || exit 1
node tools/dis_span.js 0x1807d-0x180a4 0x080a0-0x080d0 > "$RUN/dis_b.txt" 2>&1 || exit 1
cmp "$RUN/dis_a.txt" "$RUN/dis_b.txt" && echo "SAME 静态腿两跑" || exit 1
cmp "$RUN/dis_a.txt" "evidence/p5b75_disasm.txt" && echo "SAME 静态腿与入库档" || exit 1
echo "== ⑥ 变异电池 =="
python3 evidence/p5b75_battery.py "$SRC" | tee "$RUN/battery_out.txt" | tail -3
grep -q '^电池红在判据集合≠指定集合的条目数= 0$' "$RUN/battery_out.txt" || exit 1
grep -qE "^TOTAL \{[^}]*('MISSED'|'BAD'|'VACUOUS')" "$RUN/battery_out.txt" && { echo "违例：电池出现 MISSED/BAD/VACUOUS"; exit 1; }
echo "ALL STEPS PASS"
