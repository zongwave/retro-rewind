#!/usr/bin/env bash
# P5b72 验收跑：本批不重跑机器，输入＝P5b70 已钉事件流（先跑 evidence/p5b70_runs.sh 得到 /tmp/p70_run）。
# 五步：① 输入 sha256 对账 ② 分析器全带两跑逐字节 SAME＋与 p5b70 发表数交叉核对全 True
#       ③ 证人缺省档 FAIL=[] 两跑逐字节 SAME ④ 钉档可重现（P72_PINOUT 重导出 cmp 入库件）＋两通道逐字段 CHANviol=0
#       ⑤ 变异电池
# 用法: bash evidence/p5b72_runs.sh [输出目录=/tmp/p72_run] [输入目录=/tmp/p70_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p72_run}"; SRC="${2:-/tmp/p70_run}"
mkdir -p "$RUN"; rc=0
echo "== ① 输入事件流 sha256 对账（钉在 p5b72_checksums.txt 的 input: 行）=="
grep '^input:' evidence/p5b72_checksums.txt | while read -r tag h f; do
  a=$(sha256sum "$SRC/$(basename "$f")" | cut -d' ' -f1)
  [ "$a" = "$h" ] && echo "SAME $f" || { echo "DIFF $f got=$a want=$h"; rc=1; }
done
[ $rc -ne 0 ] && { echo "输入流与钉档不一致 ⇒ 先跑 bash evidence/p5b70_runs.sh 重建"; exit 1; }
echo "== ② 分析器：全带两跑逐字节 SAME＋交叉核对全 True =="
for r in a b; do python3 evidence/p5b72_d_traj.py "$SRC" --json "$RUN/p72_agg_$r.json" 2>&1 \
    | grep -v '^\[json\]' > "$RUN/p72_$r.md" || exit 1; done
cmp "$RUN/p72_a.md" "$RUN/p72_b.md" && echo "SAME 分析器全带两跑" || exit 1
cmp "$RUN/p72_agg_a.json" "$RUN/p72_agg_b.json" && echo "SAME 分析器汇总两跑" || exit 1
n=$(grep -c '交叉核对 全 True' "$RUN/p72_a.md")
[ "$n" = "4" ] && echo "PASS 四带交叉核对全 True（$n/4）" || { echo "违例：交叉核对全 True 只出现 $n/4 带"; exit 1; }
grep -q '★违例' "$RUN/p72_a.md" && { echo "违例：出现 ★违例 行"; exit 1; }
echo "== ③ 证人缺省档：两跑逐字节 SAME＋FAIL=[] =="
for r in a b; do python3 evidence/p5b72_witness.py "$SRC" > "$RUN/wit_$r.txt" 2>&1 || { echo "证人 FAIL≠[]（rc=$?）"; exit 1; }; done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑" || exit 1
grep -q '^FAIL= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAIL=[]" || exit 1
echo "== ④ 钉档可重现＋两通道逐字段比对 =="
mkdir -p "$RUN/pin"
P72_PINOUT=1 P72_PINDIR="$RUN/pin" python3 evidence/p5b72_witness.py "$SRC" > "$RUN/pinout.txt" 2>&1 || exit 1
for b in 0 1 2 3; do cmp "$RUN/pin/p5b72_pin_band$b.json" "evidence/p5b72_pin_band$b.json" && echo "SAME pin band$b"; done
python3 evidence/p5b72_channel.py "$RUN/p72_agg_a.json" "$RUN/pin" | tail -3
grep -q '^CHANviol= 0$' <(python3 evidence/p5b72_channel.py "$RUN/p72_agg_a.json" "$RUN/pin") || exit 1
echo "== ⑤ 变异电池 =="
python3 evidence/p5b72_battery.py "$SRC" | tee "$RUN/battery_out.txt" | tail -3
