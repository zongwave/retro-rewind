#!/usr/bin/env bash
# P5d6c · 重跑件 ⇄ p5d5 归档件 的字节对拍（把 219④ 与 p5d6 的口头结论变成一条可复跑的命令）
#
# 为什么单独成一个工具：那条"重跑与归档只差 installerSha"的结论此前只存在于 HANDOFF 的叙述里，
# 复现它要手解 tar.gz＋手挑目录＋手归一字段 ⇒ 别人不会去跑，跑错方向还会得出"全不同"的假结论。
# 本工具把口径钉死在这里：
#   · p5d3 期望**未归一即逐字节相同**（gate_installer.js 现字节 15641079… 与归档时那批一致）；
#   · p5d2 期望**归一 installerSha 后逐字节相同**，且未归一时**每份差异恰 2 行、两行都命中该字段**
#     （归档＝修复前 8fae40e7…，重跑＝修复后 15641079…）；出现第三行差异或非该字段差异＝红；
#   · 只读仓内归档件与外部重跑目录，**不写仓内任何文件**，临时件全落 mktemp -d。
# 用法：
#   bash tools/p5d6c_duipai.sh                      # 默认比对 /tmp/p5d2 与 /tmp/p5d3（跑批目录原址）
#   R2=/tmp/p5d7_run_d2 R3=/tmp/p5d7_run_d3 bash tools/p5d6c_duipai.sh
# 退出码：0 两条期望都成立；1 任一条不成立（打印逐份清单）。
set -u
W="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ARCH="$W/evidence/p5d5_run_streams.tar.gz"
R2="${R2:-/tmp/p5d2}"
R3="${R3:-/tmp/p5d3}"
[ -f "$ARCH" ] || { echo "缺归档件 $ARCH"; exit 2; }
for d in "$R2/r1" "$R3/r1"; do
  [ -d "$d" ] || { echo "缺重跑目录 $d（先跑 ci_js_battery.sh full，或用 R2=/R3=/ 指到重跑件目录）"; exit 2; }
done
EX="$(mktemp -d /tmp/p5d6c_duipai.XXXXXX)"; trap 'rm -rf "$EX"' EXIT
tar xzf "$ARCH" -C "$EX"
A="$EX/p5d5_run_streams"
NRM='s/"installerSha":"[0-9a-f]{64}"/"installerSha":"NORMALIZED"/g'
rc=0

n3=0; same3=0; bad3=""
for f in "$A"/p5d3_res_pin/*.jsonl; do
  b="$(basename "$f")"; n3=$((n3+1))
  if cmp -s "$f" "$R3/r1/$b"; then same3=$((same3+1)); else bad3="$bad3 $b"; fi
done
echo "p5d3 未归一逐字节相同: $same3/$n3 ; 差异:${bad3:-无}"
[ "$same3" = "$n3" ] || { echo "RED p5d3_res_pin：口径要求未归一即相同"; rc=1; }

n2=0; same2=0; bad2=""; odd=""
for f in "$A"/p5d2_boot_lifecycle/*.jsonl; do
  b="$(basename "$f")"; n2=$((n2+1))
  sed -E "$NRM" "$f" > "$EX/a_$b"
  sed -E "$NRM" "$R2/r1/$b" > "$EX/r_$b" 2>/dev/null || { bad2="$bad2 missing:$b"; continue; }
  if cmp -s "$EX/a_$b" "$EX/r_$b"; then same2=$((same2+1)); else bad2="$bad2 $b"; fi
  # 未归一的差异必须恰 2 行且两行都是 installerSha，否则说明除了 pin 还有别的东西漂了
  dl="$(diff "$f" "$R2/r1/$b" 2>/dev/null | grep -c '^[<>]')"
  dn="$(diff "$f" "$R2/r1/$b" 2>/dev/null | grep '^[<>]' | grep -vc 'installerSha')"
  [ "$dl" = 2 ] && [ "$dn" = 0 ] || odd="$odd $b(diff行=$dl 非该字段行=$dn)"
done
echo "p5d2 归一 installerSha 后相同: $same2/$n2 ; 差异:${bad2:-无}"
echo "p5d2 未归一差异形状（期望每份恰 2 行且全命中 installerSha）: 异常:${odd:-无}"
[ "$same2" = "$n2" ] || { echo "RED p5d2_boot_lifecycle：归一后仍不同＝有 installerSha 之外的字节漂了"; rc=1; }
[ -z "$odd" ] || { echo "RED p5d2_boot_lifecycle：差异形状异常（见上）"; rc=1; }
echo "archived_streams=$(ls "$A"/p5d2_boot_lifecycle | grep -c jsonl)+$(ls "$A"/p5d3_res_pin | grep -c jsonl) rerun=$(ls "$R2"/r1 | grep -c jsonl)+$(ls "$R3"/r1 | grep -c jsonl)"
echo "DUIPAI rc=$rc archive=$(sha256sum "$ARCH" | cut -c1-16)…"
exit $rc
