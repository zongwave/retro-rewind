#!/usr/bin/env bash
# P5d8a · workshop 校验单台账的严格化闸门（issue #2 复审 2026-12-31T16:35:54Z「重要限制」第 2 条）
#
# 与 ci_js_battery.sh 的分工：那条闸门管"仪器没坏＋p5d5 归档件没坏"；本条管"全部 152 份校验单的
# 可校验子集被真校，且不可校验的那部分是被**登记**的而不是被静默跳过的"。两者互不覆盖。
#
# 用法：bash tools/p5d8_verify.sh            （env：OUT＝产物目录，缺省 mktemp -d；NODE＝node 路径）
#
# P5d8b 加了门 7/8/9：给 15 条**跨台账冲突路径**补一份现值钉（`evidence/p5d8b_checksums.txt`），
# 并让它成为**派生件**（名单来自重跑 tally、sha 现读盘）——门 7 防手抄、门 8 真校、门 9 防名单被悄悄换掉。
# 退出码：0 全绿；1 任一门红；2 用法错。
#
# 口径四条（都是防自己的）：
#   ① 本脚本**不写仓**：普查产物只落 $OUT，与仓内已入库的六件产物逐字节比对 ⇒ "入库件＝重跑件"；
#   ② 现钉清单 p5d8_current.sha256 是**派生件**（由 tools/p5d8_ledger_audit.js 从 150 份台账派生），
#      不是第二名册：手改它 ⇒ 门 1 红；伪造条目 ⇒ 门 3 红；把冲突路径塞回来 ⇒ 门 4 红；
#   ③ 期望值集中在下面 EXP_*：改期望＝改判据＝必须在 HANDOFF 记账（沿用 P5d6b 的 EXP_MANIFEST_N 纪律）；
#   ④ 门 6 是**负对照**：六份旧台账在 --strict 下必须仍红；哪天全绿了本门会红，那时删掉本门并记账。
set -euo pipefail
SECONDS=0
W="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NODE="${NODE:-node}"
OUT="${OUT:-$(mktemp -d /tmp/p5d8_ver.XXXXXX)}"
mkdir -p "$OUT"

# ---------- 期望值（2026-12-31 定版；改＝记账） ----------
EXP_NODE_MAJOR=22
EXP_LEDGERS=180
EXP_ENTRIES=1895
EXP_ENTRY_MATCH=1446
EXP_ENTRY_MISMATCH=20
EXP_MISSING_ABS=202
EXP_MISSING_UNCOMMITTED=227
EXP_OUTSIDE_REPO=0
EXP_AMBIGUOUS=176
EXP_DECLARE_ONLY=108
EXP_MANIFEST=1355
EXP_CONFLICTS=11
EXP_REPIN=11                                     # P5d8b：冲突路径现值钉条数（＝EXP_CONFLICTS，改任一条另一条必红）
# 负对照台账：四份"零裸格式行"（p5d5 同类缺陷）＋两份"含现值不符条目"
NEG_LEDGERS="evidence/p100_checksums.txt evidence/p116_checksums.txt evidence/p5b123_checksums.txt evidence/p5b125_checksums.txt evidence/p5b121_checksums.txt evidence/p5b87_checksums.txt"
ARTIFACTS="p5d8_ledger_census.jsonl p5d8_ledger_entries.jsonl p5d8_current.sha256 p5d8_tally.json p5d8_ambiguous.txt p5d8_declare_only.txt"

NG=0
say(){ echo "GATE $(printf '%-26s' "$1") $2"; NG=$((NG+1)); }
red(){ echo "RED  $(printf '%-26s' "$1") $2"; if [ -n "${3:-}" ] && [ -f "$3" ]; then tail -n 20 "$3" | sed 's/^/     | /'; fi; exit 1; }

echo "== p5d8_verify node=$("$NODE" --version) out=$OUT =="

# ---------- 门 0：node 主版本 ----------
"$NODE" -e 'const m=+process.versions.node.split(".")[0]; if(m<'"$EXP_NODE_MAJOR"'){console.error("node 主版本 "+m+" < 期望 '"$EXP_NODE_MAJOR"'");process.exit(1);}' \
  || red node_version "本线读数钉 node v$EXP_NODE_MAJOR 系"

# ---------- 门 1：入库六件＝重跑六件（逐字节）----------
if ! ( cd "$W" && OUT="$OUT" "$NODE" tools/p5d8_ledger_audit.js >"$OUT/audit.stdout" 2>"$OUT/audit.stderr" ); then
  red ledger_audit_rerun "普查工具自身 rc≠0（$OUT/audit.stderr）" "$OUT/audit.stderr"; fi
[ -s "$OUT/audit.stderr" ] && red ledger_audit_rerun "普查工具 stderr 非零行" "$OUT/audit.stderr"
for a in $ARTIFACTS; do
  cmp -s "$OUT/$a" "evidence/$a" || red artifacts_stale "$a 与重跑结果不一致（台账改了没重跑，或入库件被手改）"
done
say artifacts_stale "ok  (6 件逐字节相同 ⇒ 入库件＝重跑件；P5d8b 后本普查含 evidence/p5d8b_checksums.txt)"

# ---------- 门 2：现钉清单被真校 ----------
mf_rc=0; ( cd "$W" && LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8_current.sha256 ) >"$OUT/mf.out" 2>"$OUT/mf.err" || mf_rc=$?
[ "$mf_rc" -eq 0 ] || red current_manifest_strict "sha256sum --strict rc=$mf_rc（$OUT/mf.err）" "$OUT/mf.err"
[ -s "$OUT/mf.out" ] && red current_manifest_strict "--strict --quiet 下 stdout 非空 ⇒ 有额外输出，不算真校" "$OUT/mf.out"
[ -s "$OUT/mf.err" ] && red current_manifest_strict "--strict 下 stderr 非空（告警也算红）" "$OUT/mf.err"
mf_n=$(grep -c . "$W/evidence/p5d8_current.sha256")
[ "$mf_n" -eq "$EXP_MANIFEST" ] || red current_manifest_count "条目数 $mf_n ≠ 期望 $EXP_MANIFEST（清单条数本身就是判据）"
say current_manifest_strict "ok  (rc=0／stdout 0 行／stderr 0 行／条目数 $mf_n)"

# ---------- 门 3：清单里每条都能在重跑条目账里找到出处（防凭空条目）----------
if ! "$NODE" -e '
const fs=require("fs");const W=process.argv[1];
const ok=new Set(fs.readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean).map(l=>JSON.parse(l)).filter(e=>e.verdict==="match"&&e.resolved).map(e=>e.resolved+"\t"+e.sha));
let bad=0;
for(const l of fs.readFileSync(W+"/evidence/p5d8_current.sha256","utf8").split("\n").filter(Boolean)){
  const i=l.indexOf("  ");const k=l.slice(i+2)+"\t"+l.slice(0,i);
  if(!ok.has(k)){console.error("清单条目在条目账里无 match 出处："+k);bad++;}
} process.exit(bad?1:0);' "$W" "$OUT/p5d8_ledger_entries.jsonl" >"$OUT/inv.out" 2>&1; then
  red manifest_no_invention "存在无出处的清单条目（$OUT/inv.out）" "$OUT/inv.out"; fi
# 注：本门的 process.exit 必须在 for 闭合之后。P5d8a 反证 N-B 连抓两次同门假绿：
#   第 1 版漏 process.exit（只 console.error ⇒ 永远绿）；第 2 版我把 exit 插进循环体 ⇒ 只查第一条就退。
say manifest_no_invention "ok  ($mf_n 条全部在条目账里有 match 出处)"

# ---------- 门 4：跨台账冲突路径不得进现钉清单 ----------
if ! "$NODE" -e '
const j=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));
const mf=new Set(require("fs").readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean).map(l=>l.slice(l.indexOf("  ")+2)));
let bad=0;
for(const c of j.cross_ledger_conflicts){ if(mf.has(c.path)){console.error("冲突路径出现在清单里："+c.path);bad++;} }
if(j.cross_ledger_conflicts.length!==+process.argv[3]){console.error("冲突数 "+j.cross_ledger_conflicts.length+" ≠ 期望 "+process.argv[3]);bad++;}
process.exit(bad?1:0);' "$OUT/p5d8_tally.json" "$W/evidence/p5d8_current.sha256" "$EXP_CONFLICTS" >"$OUT/conf.out" 2>&1; then
  red conflicts_excluded "冲突账与清单互斥被破坏（$OUT/conf.out）" "$OUT/conf.out"; fi
say conflicts_excluded "ok  ($EXP_CONFLICTS 条冲突路径全不在清单内)"

# ---------- 门 5：普查期望值（改＝改判据＝记账）----------
if ! "$NODE" -e '
const t=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).tally;
const want={"ledger_files":+process.argv[2],"entries_machine":+process.argv[3],
 "entry_verdicts.match":+process.argv[4],"entry_verdicts.mismatch":+process.argv[5],
 "entry_verdicts.missing_abs_local_tmp":+process.argv[6],"entry_verdicts.missing_uncommitted":+process.argv[7],
 "line_kinds.ambiguous":+process.argv[8],"line_kinds.declare_only":+process.argv[9],
 "manifest_paths":+process.argv[10],"cross_ledger_conflicts":+process.argv[11],
 "entry_verdicts.outside_repo":+process.argv[12]};
const get=(o,k)=>k.split(".").reduce((a,x)=>a[x],o);
let bad=0;for(const k in want){const g=get(t,k);if(g!==want[k]){console.error("期望值不符 "+k+"：实测 "+g+" ≠ 期望 "+want[k]);bad++;}}
process.exit(bad?1:0);' "$OUT/p5d8_tally.json" "$EXP_LEDGERS" "$EXP_ENTRIES" "$EXP_ENTRY_MATCH" "$EXP_ENTRY_MISMATCH" \
    "$EXP_MISSING_ABS" "$EXP_MISSING_UNCOMMITTED" "$EXP_AMBIGUOUS" "$EXP_DECLARE_ONLY" "$EXP_MANIFEST" "$EXP_CONFLICTS" "$EXP_OUTSIDE_REPO" \
    >"$OUT/exp.out" 2>&1; then
  red tally_expectations "普查读数与钉住的期望值不符(11 项) ⇒ 要么台账变了要重钉并记账，要么工具口径漂了（$OUT/exp.out）" "$OUT/exp.out"; fi
say tally_expectations "ok  (11 项读数与钉值相同)"

# ---------- 门 6：负对照——六份旧台账在 --strict 下必须仍红 ----------
for f in $NEG_LEDGERS; do
  if ( cd "$W" && LC_ALL=C sha256sum --strict --quiet -c "$f" >/dev/null 2>&1 ); then
    red legacy_ledgers_not_strict "$f 现在能过 --strict ⇒ 复审指出的格式缺陷已不存在；删掉本门的这件并在 HANDOFF 记账"
  fi
done
say legacy_ledgers_not_strict "ok  (6 份旧台账 --strict 仍 rc≠0 ⇒ 门 2 的绿不是空转)"

# ---------- 门 7：冲突路径现值钉是**派生件**（重跑派生 ＝＝ 入库件，逐字节）----------
if ! ( cd "$W" && OUT="$OUT" TALLY="$OUT/p5d8_tally.json" "$NODE" tools/p5d8b_repin.js >"$OUT/repin.stdout" 2>"$OUT/repin.stderr" ); then
  red repin_derived "派生工具 rc≠0（$OUT/repin.stderr）" "$OUT/repin.stderr"; fi
[ -s "$OUT/repin.stderr" ] && red repin_derived "派生工具 stderr 非零行" "$OUT/repin.stderr"
cmp -s "$OUT/p5d8b_checksums.txt" "evidence/p5d8b_checksums.txt" \
  || red repin_derived "现值钉与重跑派生结果不一致（被钉文件改了没重派生，或入库钉被手改）" "$OUT/p5d8b_checksums.txt"
say repin_derived "ok  ($(grep -c . "$W/evidence/p5d8b_checksums.txt") 条现值钉＝重跑派生件（名单来自重跑 tally，非手抄）)"

# ---------- 门 8：现值钉被真校（strict＋零输出＋条数即判据）----------
rp_rc=0; ( cd "$W" && LC_ALL=C sha256sum --strict --quiet -c evidence/p5d8b_checksums.txt ) >"$OUT/repin.mf.out" 2>"$OUT/repin.mf.err" || rp_rc=$?
[ "$rp_rc" -eq 0 ] || red repin_strict "sha256sum --strict rc=$rp_rc ⇒ 有被钉文件漂移（$OUT/repin.mf.err）" "$OUT/repin.mf.err"
[ -s "$OUT/repin.mf.out" ] && red repin_strict "--strict --quiet 下 stdout 非空 ⇒ 不算真校" "$OUT/repin.mf.out"
[ -s "$OUT/repin.mf.err" ] && red repin_strict "--strict 下 stderr 非空（告警也算红）" "$OUT/repin.mf.err"
rp_n=$(grep -c . "$W/evidence/p5d8b_checksums.txt")
[ "$rp_n" -eq "$EXP_REPIN" ] || red repin_strict "条数 $rp_n ≠ 期望 $EXP_REPIN（条数本身就是判据）"
say repin_strict "ok  (rc=0／stdout 0 行／stderr 0 行／条数 $rp_n)"

# ---------- 门 9：现值钉名单 ⇄ 冲突账**集合相等**，且与现钉清单互斥 ----------
if ! "$NODE" -e '
const fs=require("fs");
const j=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));
const conf=new Set(j.cross_ledger_conflicts.map(c=>c.path));
const pin=fs.readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean).map(l=>l.slice(l.indexOf("  ")+2));
const mf=new Set(fs.readFileSync(process.argv[3],"utf8").split("\n").filter(Boolean).map(l=>l.slice(l.indexOf("  ")+2)));
let bad=0;
if(new Set(pin).size!==pin.length){console.error("现值钉里路径重复");bad++;}
for(const p of pin) if(!conf.has(p)) console.error("现值钉了一条不在冲突账里的路径："+p), bad++;
for(const p of conf) if(!pin.includes(p)) console.error("冲突账里的路径没被现值钉覆盖："+p), bad++;
for(const p of pin) if(mf.has(p)) console.error("同一路径同时出现在现值钉与现钉清单（双册重复声称）："+p), bad++;
if(pin.length!==+process.argv[4]){console.error("现值钉条数 "+pin.length+" ≠ 期望 "+process.argv[4]);bad++;}
process.exit(bad?1:0);' "$OUT/p5d8_tally.json" "$W/evidence/p5d8b_checksums.txt" "$W/evidence/p5d8_current.sha256" "$EXP_REPIN"     >"$OUT/repin.set.out" 2>&1; then
  red repin_set_eq "现值钉名单与冲突账不再集合相等，或双册重复声称（$OUT/repin.set.out）" "$OUT/repin.set.out"; fi
say repin_set_eq "ok  (现值钉 ⇄ 冲突账集合相等，且与 p5d8_current.sha256 互斥 ⇒ 无双册声称)"

echo "== p5d8_verify ok gates=$NG elapsed=${SECONDS}s out=$OUT =="
