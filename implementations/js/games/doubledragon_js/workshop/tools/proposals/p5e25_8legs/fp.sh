#!/usr/bin/env bash
# 段 258 沙箱铁律四步＝audit -> repin -> selfsum -> 复算比对，直到制品不再变（只改被落地的树，不改本仓）
# 与段 261 那份 /tmp 版的差别（P5e26 提案批入仓时改的三处，逐条对账见 ../README.md §4）：
#   ① 自检单生成器不再写死 /tmp 路径＝用 workshop 根里的 tools/p5d8c_build_selfsum.py（同批入仓）；
#   ② 删掉了 /tmp 版里一段"永远为假"的死 eval（读了个不存在的 json，纯历史残留）；
#   ③ 固定点目录用 ${TMPDIR:-/tmp} 下的 mktemp，不再写死 /tmp/p5e264_fp.*。
set -uo pipefail
W="${1:?usage: fp.sh <WORKSHOP_ROOT>}"
WS="$(cd "$W" && pwd)"
SELF="$WS/tools/p5d8c_build_selfsum.py"
[ -f "$SELF" ] || { echo "NO_SELFSUM_BUILDER $SELF"; exit 1; }
FP="$(mktemp -d "${TMPDIR:-/tmp}/dd2_fp.XXXXXX")"
cd "$WS" || exit 1
ARTS="p5d8_ledger_census.jsonl p5d8_ledger_entries.jsonl p5d8_current.sha256 p5d8_tally.json p5d8_ambiguous.txt p5d8_declare_only.txt"
for i in 1 2 3 4 5 6; do
  mkdir -p "$FP/$i"
  OUT="$FP/$i" node tools/p5d8_ledger_audit.js >"$FP/audit.$i.log" 2>&1 || { echo "audit rc!=0 iter=$i"; tail -5 "$FP/audit.$i.log"; exit 1; }
  for a in $ARTS; do cp "$FP/$i/$a" "evidence/$a"; done
  OUT="$FP/$i" TALLY="$FP/$i/p5d8_tally.json" node tools/p5d8b_repin.js >"$FP/repin.$i.log" 2>&1 || { echo "repin rc!=0 iter=$i"; tail -5 "$FP/repin.$i.log"; exit 1; }
  cp "$FP/$i/p5d8b_checksums.txt" evidence/p5d8b_checksums.txt
  WS="$WS" SELFOUT="$FP/selfsum.txt" python3 "$SELF" >"$FP/selfsum.$i.log" 2>&1 || { echo "selfsum rc!=0 iter=$i"; tail -3 "$FP/selfsum.$i.log"; exit 1; }
  cp "$FP/selfsum.txt" evidence/p5d8_ledger_audit_checksums.txt
  mkdir -p "$FP/rerun$i"
  OUT="$FP/rerun$i" node tools/p5d8_ledger_audit.js >"$FP/rerun.$i.log" 2>&1 || { echo "rerun rc!=0 iter=$i"; exit 1; }
  SAME=1
  for a in $ARTS; do cmp -s "$FP/rerun$i/$a" "evidence/$a" || { echo "iter=$i differs: $a"; SAME=0; }; done
  OUT="$FP/rerun$i" TALLY="$FP/rerun$i/p5d8_tally.json" node tools/p5d8b_repin.js >/dev/null 2>&1
  cmp -s "$FP/rerun$i/p5d8b_checksums.txt" evidence/p5d8b_checksums.txt || { echo "iter=$i differs: p5d8b_checksums.txt"; SAME=0; }
  WS="$WS" SELFOUT="$FP/selfsum.r$i.txt" python3 "$SELF" >/dev/null 2>&1
  cmp -s "$FP/selfsum.r$i.txt" evidence/p5d8_ledger_audit_checksums.txt || { echo "iter=$i differs: selfsum"; SAME=0; }
  [ "$SAME" = 1 ] && { echo "CONVERGED at iter=$i"; break; }
done
echo "--- final tally ---"
python3 -c "
import json;t=json.load(open('evidence/p5d8_tally.json'))['tally']
print('LEDGERS',t['ledger_files'],'ENTRIES',t['entries_machine'],'MATCH',t['entry_verdicts']['match'],'MISMATCH',t['entry_verdicts']['mismatch'],
'MISS_ABS',t['entry_verdicts']['missing_abs_local_tmp'],'MISS_UNC',t['entry_verdicts']['missing_uncommitted'],'OUTSIDE',t['entry_verdicts']['outside_repo'],
'AMBIG',t['line_kinds']['ambiguous'],'DECL',t['line_kinds']['declare_only'],'MANIFEST',t['manifest_paths'],'CONFLICTS',t['cross_ledger_conflicts'])
"
