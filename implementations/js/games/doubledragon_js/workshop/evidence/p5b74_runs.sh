#!/usr/bin/env bash
# P5b74 验收跑：本批不重跑机器，输入＝P5b70 已钉事件流（先跑 evidence/p5b70_runs.sh 得到 /tmp/p70_run）。
# 五步：① 输入 sha256 对账 ② 分析器全带两跑逐字节 SAME＋与 p5b70 发表数交叉核对 4/4 全 True
#       ③ 证人缺省档两跑逐字节 SAME＋FAIL=[] ④ 钉档可重现（P74_PINOUT 重导出 cmp 入库件）＋两通道逐字段 CHANviol=0
#       ⑤ 变异电池
# 用法: bash evidence/p5b74_runs.sh [输出目录=/tmp/p74_run] [输入目录=/tmp/p70_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p74_run}"; SRC="${2:-/tmp/p70_run}"
mkdir -p "$RUN"; rc=0
echo "== ① 输入事件流 sha256 对账（钉在 p5b74_checksums.txt 的 input: 行）=="
# 量具自纠 67：首版没有这道守卫——checksums.txt 缺失时 grep 只打一行「没有那个文件或目录」，
# 管道里 while 拿到空输入仍然返回 0 ⇒ 第①步静默通过。缺钉档文件必须当场停。
[ -f evidence/p5b74_checksums.txt ] || { echo "违例：evidence/p5b74_checksums.txt 不存在，第①步无从对账"; exit 1; }
grep '^input:' evidence/p5b74_checksums.txt | while read -r tag h f; do
  a=$(sha256sum "$SRC/$(basename "$f")" | cut -d' ' -f1)
  [ "$a" = "$h" ] && echo "SAME $f" || { echo "DIFF $f got=$a want=$h"; exit 1; }
done || { echo "输入流与钉档不一致 ⇒ 先跑 bash evidence/p5b70_runs.sh 重建"; exit 1; }
[ "$(grep -c '^input:' evidence/p5b74_checksums.txt)" = "8" ] || { echo "违例：input: 行不是 8 行"; exit 1; }
echo "== ② 分析器：全带两跑逐字节 SAME＋交叉核对全 True =="
for r in a b; do python3 evidence/p5b74_route_traj.py "$SRC" --json "$RUN/p74_agg_$r.json" 2>&1 \
    | grep -v '^\[json\]' > "$RUN/p74_$r.md" || exit 1; done
cmp "$RUN/p74_a.md" "$RUN/p74_b.md" && echo "SAME 分析器全带两跑" || exit 1
cmp "$RUN/p74_agg_a.json" "$RUN/p74_agg_b.json" && echo "SAME 分析器汇总两跑" || exit 1
n=$(grep -c '发表数：全 True（' "$RUN/p74_a.md")
[ "$n" = "4" ] && echo "PASS 四带交叉核对全 True（$n/4）" || { echo "违例：交叉核对全 True 只出现 $n/4 带"; exit 1; }
grep -q '★违例' "$RUN/p74_a.md" && { echo "违例：出现 ★违例 行"; exit 1; }
echo "== ③ 证人缺省档：两跑逐字节 SAME＋FAIL=[] =="
for r in a b; do python3 evidence/p5b74_witness.py "$SRC" > "$RUN/wit_$r.txt" 2>&1 || { echo "证人 FAIL≠[]（rc=$?）"; exit 1; }; done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑" || exit 1
grep -q '^FAIL= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAIL=[]" || exit 1
echo "== ④ 钉档可重现＋两通道逐字段比对 =="
mkdir -p "$RUN/pin"
P74_PINOUT=1 P74_PINDIR="$RUN/pin" python3 evidence/p5b74_witness.py "$SRC" > "$RUN/pinout.txt" 2>&1 || exit 1
for b in 0 1 2 3; do cmp "$RUN/pin/p5b74_pin_band$b.json" "evidence/p5b74_pin_band$b.json" && echo "SAME pin band$b"; done
python3 evidence/p5b74_channel.py "$RUN/p74_agg_a.json" "$RUN/pin" | tail -3
grep -q '^CHANviol= 0$' <(python3 evidence/p5b74_channel.py "$RUN/p74_agg_a.json" "$RUN/pin") || exit 1
echo "== ⑤ 变异电池 =="
python3 evidence/p5b74_battery.py "$SRC" | tee "$RUN/battery_out.txt" | tail -3
grep -q '^电池红在判据集合≠指定集合的条目数= 0$' "$RUN/battery_out.txt" || exit 1
