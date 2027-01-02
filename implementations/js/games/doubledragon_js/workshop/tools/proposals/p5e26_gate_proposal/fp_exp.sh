#!/usr/bin/env bash
# P5e26 固定点四步：audit -> （六件+现值钉回灌）-> EXP_* 回灌 -> selfsum -> 复算比对 + verify
# 入仓版三处随动（对账见 ../README.md §4）：自检单生成器改指 workshop 根里的 tools/p5d8c_build_selfsum.py
#   （同批入仓）；EXP_* 回灌脚本与本脚本同目录；固定点目录走 ${TMPDIR} 下的 mktemp，不再写死 /tmp/p5e269/fp。
set -uo pipefail
W="${1:?usage: fp_exp.sh <WORKSHOP_ROOT>}"
K="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FP="${FP:-$(mktemp -d "${TMPDIR:-/tmp}/dd2_fp_exp.XXXXXX")}"
SELF="$W/tools/p5d8c_build_selfsum.py"
{ [ -f "$SELF" ] && [ -f "$K/repin_exp_only.py" ]; } || { echo "MISSING_TOOLS self=$SELF repin=$K/repin_exp_only.py"; exit 1; }
mkdir -p "$FP"
cd "$W" || exit 1
ARTS="p5d8_ledger_census.jsonl p5d8_ledger_entries.jsonl p5d8_current.sha256 p5d8_tally.json p5d8_ambiguous.txt p5d8_declare_only.txt"
for i in 1 2 3 4; do
  mkdir -p "$FP/$i" "$FP/rerun$i"
  OUT="$FP/$i" node tools/p5d8_ledger_audit.js >"$FP/audit.$i.log" 2>&1 || { echo "audit rc!=0 iter=$i"; tail -5 "$FP/audit.$i.log"; exit 1; }
  for a in $ARTS; do cp "$FP/$i/$a" "evidence/$a"; done
  OUT="$FP/$i" TALLY="$FP/$i/p5d8_tally.json" node tools/p5d8b_repin.js >"$FP/repin.$i.log" 2>&1 || { echo "repin rc!=0 iter=$i"; tail -5 "$FP/repin.$i.log"; exit 1; }
  cp "$FP/$i/p5d8b_checksums.txt" evidence/p5d8b_checksums.txt
  python3 "$K/repin_exp_only.py" "$W" >"$FP/repin_exp.$i.log" 2>&1 || { echo "repin_exp rc!=0 iter=$i"; tail -5 "$FP/repin_exp.$i.log"; exit 1; }
  cat "$FP/repin_exp.$i.log"
  WS="$W" SELFOUT="$FP/selfsum.$i.txt" python3 "$SELF" >"$FP/selfsum.$i.log" 2>&1 || { echo "selfsum rc!=0 iter=$i"; tail -3 "$FP/selfsum.$i.log"; exit 1; }
  cp "$FP/selfsum.$i.txt" evidence/p5d8_ledger_audit_checksums.txt
  OUT="$FP/rerun$i" node tools/p5d8_ledger_audit.js >"$FP/rerun.$i.log" 2>&1 || { echo "rerun rc!=0 iter=$i"; exit 1; }
  SAME=1
  for a in $ARTS; do cmp -s "$FP/rerun$i/$a" "evidence/$a" || { echo "iter=$i differs: $a"; SAME=0; }; done
  OUT="$FP/rerun$i" TALLY="$FP/rerun$i/p5d8_tally.json" node tools/p5d8b_repin.js >/dev/null 2>&1
  cmp -s "$FP/rerun$i/p5d8b_checksums.txt" evidence/p5d8b_checksums.txt || { echo "iter=$i differs: p5d8b_checksums.txt"; SAME=0; }
  WS="$W" SELFOUT="$FP/selfsum.r$i.txt" python3 "$SELF" >/dev/null 2>&1
  cmp -s "$FP/selfsum.r$i.txt" evidence/p5d8_ledger_audit_checksums.txt || { echo "iter=$i differs: selfsum"; SAME=0; }
  if bash tools/p5d8_verify.sh >"$FP/verify.$i.log" 2>&1; then VS=ok; else VS=RED; fi
  echo "iter=$i same=$SAME verify=$VS"
  if [ "$SAME" = 1 ] && [ "$VS" = ok ]; then echo "CONVERGED_BOTH at iter=$i"; break; fi
done
echo "--- final tally ---"
python3 -c "
import json;t=json.load(open('evidence/p5d8_tally.json'))['tally']
print('LEDGERS',t['ledger_files'],'ENTRIES',t['entries_machine'],'MATCH',t['entry_verdicts']['match'],'MISMATCH',t['entry_verdicts']['mismatch'],
'MISS_ABS',t['entry_verdicts']['missing_abs_local_tmp'],'MISS_UNC',t['entry_verdicts']['missing_uncommitted'],'OUTSIDE',t['entry_verdicts']['outside_repo'],
'AMBIG',t['line_kinds']['ambiguous'],'DECL',t['line_kinds']['declare_only'],'MANIFEST',t['manifest_paths'],'CONFLICTS',t['cross_ledger_conflicts'])
"
tail -2 "$FP/verify.$i.log" 2>/dev/null || true
