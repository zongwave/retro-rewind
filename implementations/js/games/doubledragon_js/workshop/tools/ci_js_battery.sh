#!/usr/bin/env bash
# P5d6 · workshop 侧"CI 就绪"跑批闸门（issue #2 复审 §7 第 4 条的可执行内核）
#
# 为什么是脚本而不是 workflow：复审建议"把 JS 跑批／summarize／mutation battery 纳入专门 CI workflow"，
# 而新增 .github/workflows/** 越出本线白名单（本线只可写 workshop/{tools,evidence,README.md}＋HANDOFF）⇒
# 本批**不加 workflow**，只把那条 workflow 需要的东西全部收敛成"一条命令＋退出码＋期望值表"，
# 使将来那条 YAML 只剩 checkout / setup-node / 跑这一句。每道门都已在**远端 main 的免鉴权下载副本**
# （不含作者本机状态）里跑绿，读数见 HANDOFF 第二百一十九段。
#
# 用法：
#   bash tools/ci_js_battery.sh              # smoke：不跑 long-run（push 触发用）
#   bash tools/ci_js_battery.sh p5d2         # P5d2 全 6 带跑批＋汇总＋突变电池
#   bash tools/ci_js_battery.sh p5d3         # P5d3 同上（X 腿要 p5d2 的 control_* 对照件 ⇒ 缺则补跑那 6 份）
#   bash tools/ci_js_battery.sh full         # smoke＋p5d2＋p5d3
# env：OUT＝产物目录（缺省 mktemp -d；汇总件与电池 json 落这里，**不落仓**）
#      JOBS＝并发（缺省 min(nproc,8)）／NODE＝node 路径
# 退出码：0 全绿；1 任一门红（打印门名＋日志尾）。
#
# 口径五条（都是防自己的）：
#   ① 只跑 workshop 仪器，**不跑复刻本体**，也**不写仓内文件** ⇒ 末了一道"仓仍干净"门；
#   ② 不设摘腿后门：全程不给 P5D2_SKIP／P5D3_SKIP，也不取带子子集（p5d3_summarize 的 PIN 是逐带全表，
#      摘带必红；要摘腿必须显式摘并在 HANDOFF 记账）；
#   ③ 跑批目录**必须**是 /tmp/p5d2 与 /tmp/p5d3：两件 `*_mutate.py` 里 SRC1/SRC2 写死了这两个路径
#      （那是已钉 sha 的仪器，本批不动）⇒ 本脚本开跑前查这两个路径**不存在或为空**，脏就红，
#      绝不静默复用别次的运行流；CI runner 用干净 /tmp 天然满足。要把它们挪位得先给 mutate 加 --src
#      （会动已钉 sha 的仪器，另批办）；
#   ④ 期望值集中在下面 EXP_* 里：仪器改了读数就得改这里，改这里＝改判据＝必须在 HANDOFF 记账；
#   ⑤ 本脚本不产出任何游戏侧读数，也不给复刻本体结论；它只保证"仪器没坏＋归档件没坏"；
#   ⑥（P5d6b 加）"校验和绿"必须等于"每一条都被真校"：凡用 sha256sum -c 做门，一律带 --strict，
#      并让清单条目数本身成为期望值（EXP_MANIFEST_N）——否则"rc=0"可以只是没校到。
set -euo pipefail

TIER="${1:-smoke}"
case "$TIER" in smoke|p5d2|p5d3|full) ;; *) echo "用法：ci_js_battery.sh [smoke|p5d2|p5d3|full]"; exit 2;; esac
W="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NODE="${NODE:-node}"
NCPU="$(nproc 2>/dev/null || echo 4)"
JOBS="${JOBS:-$(( NCPU < 8 ? NCPU : 8 ))}"
OUT="${OUT:-$(mktemp -d /tmp/p5d6_ci.XXXXXX)}"
D2=/tmp/p5d2
D3=/tmp/p5d3

# ---------- 期望值（改＝记账） ----------
EXP_NODE_MAJOR=22
EXP_GI_ASSERTIONS=15
EXP_GI_CELLS=16
EXP_GI_TALLY='{"BASE":1,"CAUGHT":12,"BLIND":3}'
EXP_PACK_ARCHIVED=66
EXP_PACK_LOST=168
EXP_MANIFEST=evidence/p5d5_pack_manifest.sha256   # P5d6b：p5d5 钉值源的**机器可读**规范化清单
EXP_MANIFEST_N=4                                  # 条目数（改＝改判据＝记账）
EXP_RUNS_LINE='r1=24 r2=12 pass=36'   # P5e1：5 带→6 带（加 play_l8）＝改判据，记账见 HANDOFF 第二百二十五段

mkdir -p "$OUT"
# 起跑先给工作区拍照：末了那道"仓仍干净"门比的是**与起跑的差**，不是"绝对干净"
# （开发中仓里本来就有未提交件，那是作者的状态，不该算跑批弄脏）
DIRTY0="$(git -C "$W" status --porcelain 2>/dev/null || true)"
NG=0; T0=$(date +%s)
say(){ echo "GATE $(printf '%-24s' "$1") $2"; NG=$((NG+1)); }
red(){ echo "RED  $(printf '%-24s' "$1") $2"; if [ -n "${3:-}" ] && [ -f "$3" ]; then tail -n 20 "$3" | sed 's/^/     | /'; fi; exit 1; }
run(){ local d="$1" lg="$OUT/$1.log"; shift; if "$@" >"$lg" 2>&1; then say "$d" "ok"; else red "$d" "rc≠0（$lg）" "$lg"; fi; }
allgrep(){ local d="$1" f="$2"; shift 2; local p; for p in "$@"; do grep -qE "$p" "$f" || red "$d" "日志缺期望串：$p （$f）" "$f"; done; say "$d" "ok"; }
clean_or_absent(){ local d="$1"; if [ -d "$2" ] && [ -n "$(ls -A "$2" 2>/dev/null)" ]; then
    red "$1" "$2 已存在且非空——口径③要求干净起跑目录（rm -rf $2 后重跑，或换一台机器）"; fi; }

echo "== ci_js_battery tier=$TIER node=$("$NODE" --version) jobs=$JOBS out=$OUT runhome=$D2,$D3"

# ---------- 门 0：node 版本（本线全部读数钉 v22 系） ----------
"$NODE" -e 'const m=+process.versions.node.split(".")[0]; if(m<'"$EXP_NODE_MAJOR"'){console.error("node 主版本 "+m+" < 期望 '"$EXP_NODE_MAJOR"'");process.exit(1);}' \
  && say "node_version" "ok  ($("$NODE" --version))" || red "node_version" "版本口径不符（读数钉 v22 系）"

# ---------- 门 1：workshop 全部 .js 语法门（本线反复栽在改完仪器不 node --check） ----------
( cd "$W"; nf=0; n=0; for f in tools/*.js; do n=$((n+1)); "$NODE" --check "$f" || nf=$((nf+1)); done
  echo "js_files=$n fail=$nf"; [ "$nf" = 0 ] ) >"$OUT/syntax.log" 2>&1 \
  && say "tools_syntax" "ok  ($(sed -n 's/.*js_files=\([0-9]*\) fail=.*/\1/p' "$OUT/syntax.log") 件全过)" \
  || red "tools_syntax" "有 .js 语法不过" "$OUT/syntax.log"

# ---------- 门 2：gate_installer 真对象断言＋突变电池（复审抓到的 opaque 分支由它守） ----------
run installer_selftest "$NODE" "$W/tools/gate_installer_selftest.js" --battery --json "$OUT/gate_installer_selftest.json"
GI_CODE='import hashlib,json,sys
fp,src,na,nc,tally=sys.argv[1:6]
d=json.load(open(fp)); t=d.get("tally",{}); got={k:v for k,v in t.items() if v}
h=hashlib.sha256(open(src,"rb").read()).hexdigest()
A=d.get("assertions",[]); C=d.get("cells",[])
assert isinstance(A,list) and len(A)==int(na), ("assertions 条数", len(A), na)
assert all(a.get("ok") for a in A), ("有红的真对象断言", [a["name"] for a in A if not a.get("ok")])
assert isinstance(C,list) and len(C)==int(nc), ("cells 格数", len(C), nc)
assert got==json.loads(tally), ("tally", got, tally)
assert not t.get("BAD") and not t.get("WRONGGATE"), ("BAD/WRONGGATE", t)
assert d.get("installerSha")==h, ("selftest 跑的 installer 字节 != 仓内件", d.get("installerSha"), h)
print("   assertions=%s cells=%s tally=%s installerSha=%s" % (na, nc, json.dumps(got,ensure_ascii=False), h[:16]))'
if python3 -c "$GI_CODE" "$OUT/gate_installer_selftest.json" "$W/tools/gate_installer.js" \
     "$EXP_GI_ASSERTIONS" "$EXP_GI_CELLS" "$EXP_GI_TALLY"; then say "installer_selftest_tally" "ok"; else red "installer_selftest_tally" "断言/格子/期望 tally 与仓内字节不符"; fi

# ---------- 门 3～4：p5d5 归档件的可获取性（issue #2 §7 第 3 条的回归护栏） ----------
cd "$W"
SRC_FOR_MANIFEST=evidence/p5d5_pack_checksums.txt   # 钉值源（人读件，本批一字未动）
run pack_verify "$NODE" tools/p5d5_pack.js --verify
allgrep pack_verify_counts "$OUT/pack_verify.log" "archived_ok=$EXP_PACK_ARCHIVED/$EXP_PACK_ARCHIVED" "extra=0" "lost_registered=$EXP_PACK_LOST"
run pack_selfcheck "$NODE" tools/p5d5_pack.js --selfcheck
allgrep pack_selfcheck_ok "$OUT/pack_selfcheck.log" "SELFCHK ok"
# 门 5～7（P5d6b）：把"第三方一条命令真校全部条目"从话变成事实。
# 背景（第二百一十八段照登的缺陷）：evidence/p5d5_pack_checksums.txt 是**人读**的交底件，
# 36 行里只有 2 行是裸格式钉值、2 行带 tool:/doc: 前缀，其余 22 行不是 sha 行；
# `sha256sum -c 整文件` 会对那 22 行只发一条"WARN"且 **rc 仍为 0** ⇒ "绿"里其实有 32 条没被校。
# 本批改的不是那个源文件（它保持逐字节不动，218 段的照登对它就永远成立），
# 而是给它配一份**派生的**机器可读清单 $EXP_MANIFEST（4 条裸格式），三条门各守一头：
#   门 5 防"源改了没重导出／清单被手改"（cmp 与派生结果逐字节比）；
#   门 6 是真校：带 --strict ⇒ 有条目格式不对就红，且 stderr 必须零行（告警也算红），不再出现"rc=0 但没校到"；
#   门 7 是**负对照**：源文件在 --strict 下必须仍 rc≠0；哪天它变绿了本门会红，那时删掉本门并记账。
derive_manifest(){ grep -E '^[0-9a-f]{64}  |^(tool|doc): ' "$SRC_FOR_MANIFEST" \
    | sed -E 's/^(tool|doc): //; s/[[:space:]]+#.*$//'; }
( cd "$W"; derive_manifest >"$OUT/p5d5_manifest.derived"
  cmp -s "$OUT/p5d5_manifest.derived" "$EXP_MANIFEST" ) \
  && say archive_manifest_stale "ok  (清单与钉值源派生结果逐字节同)" \
  || red archive_manifest_stale "$EXP_MANIFEST 与源派生结果不一致（源改了没重导出，或清单被手改）" "$OUT/p5d5_manifest.derived"
mf_rc=0; ( cd "$W"; LC_ALL=C sha256sum --strict --quiet -c "$EXP_MANIFEST" \
    >"$OUT/manifest_verify.out" 2>"$OUT/manifest_verify.err" ) || mf_rc=$?
mf_entries=$(grep -cE '^[0-9a-f]{64}  ' "$W/$EXP_MANIFEST")
mf_fail=$(grep -c . "$OUT/manifest_verify.out" || true); mf_warn=$(grep -c . "$OUT/manifest_verify.err" || true)
if [ "$mf_rc" = 0 ] && [ "$mf_fail" = 0 ] && [ "$mf_warn" = 0 ] && [ "$mf_entries" = "$EXP_MANIFEST_N" ]; then
  say archive_manifest_sha "ok  ($mf_entries/$EXP_MANIFEST_N 条真校：rc=0／失败行 0／stderr 0 行)"
else
  red archive_manifest_sha "rc=$mf_rc 条目=$mf_entries/$EXP_MANIFEST_N 失败行=$mf_fail stderr行=$mf_warn" "$OUT/manifest_verify.err"
fi
if ( cd "$W"; LC_ALL=C sha256sum --strict --quiet -c evidence/p5d5_pack_checksums.txt >/dev/null 2>&1 ); then
  red archive_src_strict_red "源文件现在能过 --strict ⇒ P5d6b 照登的缺陷已不存在，删掉本门并在 HANDOFF 记账"
else
  say archive_src_strict_red "ok  (负对照：源文件 --strict 仍 rc≠0 ⇒ 清单不是空转)"
fi

# ---------- 门 7b：台账严格化闸门（P5d8a＋P5d8b＝issue #2 复审"重要限制"第 2 条） ----------
# 与门 6/7 的分工：那两道只管 p5d5 pack 那一份归档的 4 条裸格式；本道把**其余全部台账**纳进来：
# 151 份台账普查＋1277 条现钉清单 strict 真校＋9 条跨台账冲突路径的现值钉＋取不到部分的登记账。
# 它自己带九道子门（含负对照），跑批产物只落 $OUT/p5d8，不写仓 ⇒ 门 10 的仓干净判据不受影响。
mkdir -p "$OUT/p5d8"
if OUT="$OUT/p5d8" bash "$W/tools/p5d8_verify.sh" >"$OUT/p5d8_verify.log" 2>&1; then
  say ledger_battery "ok  ($(grep -c '^GATE ' "$OUT/p5d8_verify.log") 道子门全绿；现钉清单 $(grep -o '条目数 [0-9]*' "$OUT/p5d8_verify.log" | head -1 | cut -d" " -f2) 条 strict 真校)"
else
  red ledger_battery "p5d8_verify rc≠0（$OUT/p5d8_verify.log）" "$OUT/p5d8_verify.log"
fi

# ---------- 门 8：P5d2 跑批＋汇总＋突变电池 ----------
if [ "$TIER" = p5d2 ] || [ "$TIER" = full ]; then
  clean_or_absent p5d2_clean_home "$D2"
  run p5d2_run_all env OUT="$D2" JOBS="$JOBS" NODE="$NODE" bash tools/p5d2_run_all.sh
  allgrep p5d2_run_counts "$OUT/p5d2_run_all.log" "runs: $EXP_RUNS_LINE"
  run p5d2_summarize "$NODE" tools/p5d2_summarize.js --in "$D2/r1" --r2 "$D2/r2" --out "$OUT/p5d2_boot_lifecycle"
  allgrep p5d2_summarize_ok "$OUT/p5d2_summarize.log" "SUMMARIZE ok"
  run p5d2_mutate python3 tools/p5d2_mutate.py --out "$OUT/p5d2_mutate.json"
  allgrep p5d2_mutate_tally "$OUT/p5d2_mutate.log" "^TALLY "
fi

# ---------- 门 9：P5d3 跑批＋汇总（含 X 腿）＋突变电池 ----------
if [ "$TIER" = p5d3 ] || [ "$TIER" = full ]; then
  clean_or_absent p5d3_clean_home "$D3"
  if [ ! -d "$D2/r1" ]; then    # X 腿只读 p5d2 的 control_* ⇒ 缺就补那 6 份，不整批重跑
    mkdir -p "$D2/r1"
    declare -A T=([pause]=tapes/tape_pause.json [over]=tapes/tape_gameover.json [bossinj]=evidence/p5b113_tape_bossinj_s3.json [play_l4]=tapes/tape_play_l4.json [play_l6]=tapes/tape_play_l6.json [play_l8]=tapes/tape_play_l8.json)
    declare -A F=([pause]=3600 [over]=20300 [bossinj]=60000 [play_l4]=66000 [play_l6]=92000 [play_l8]=96000)
    for b in pause over bossinj play_l4 play_l6 play_l8; do
      ( "$NODE" tools/p5d2_boot_lifecycle.js --tape "${T[$b]}" --band "$b" --frames "${F[$b]}" \
          --mode control --json "$D2/r1/control_$b.jsonl" >"$OUT/p5d2_control_$b.log" 2>&1 ) &
      while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do wait -n; done
    done; wait
    for b in pause over bossinj play_l4 play_l6 play_l8; do
      [ -s "$D2/r1/control_$b.jsonl" ] || red p5d3_xleg "缺 X 腿对照件 control_$b" "$OUT/p5d2_control_$b.log"
    done
    say p5d3_xleg_control "ok  (补跑 6 份 p5d2 control 对照件)"
  else
    say p5d3_xleg_control "复用已有 $D2/r1"
  fi
  run p5d3_run_all env OUT="$D3" JOBS="$JOBS" NODE="$NODE" bash tools/p5d3_run_all.sh
  allgrep p5d3_run_counts "$OUT/p5d3_run_all.log" "runs: $EXP_RUNS_LINE"
  run p5d3_summarize "$NODE" tools/p5d3_summarize.js --in "$D3/r1" --r2 "$D3/r2" --p5d2 "$D2/r1" --out "$OUT/p5d3_res_pin"
  allgrep p5d3_summarize_ok "$OUT/p5d3_summarize.log" "SUMMARIZE ok"
  run p5d3_mutate python3 tools/p5d3_mutate.py --out "$OUT/p5d3_mutate.json"
  allgrep p5d3_mutate_tally "$OUT/p5d3_mutate.log" "^TALLY "
fi

# ---------- 门 10：跑完仓必须仍干净（探针不许污染被测对象与仓） ----------
if git -C "$W" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  DIRTY="$(git -C "$W" status --porcelain)"
  if [ "$DIRTY" = "$DIRTY0" ]; then
    say repo_clean "ok  (与起跑同：$(printf '%s' "$DIRTY0" | grep -c . || true) 行既有状态，跑批零新增)"
  else
    red repo_clean "跑批新增了未提交/被改动的文件：$(diff <(printf '%s\n' "$DIRTY0") <(printf '%s\n' "$DIRTY") | grep '^>' | tr '\n' ' ')"
  fi
else
  echo "GATE repo_clean               NA   (非 git 检出＝免鉴权下载副本，无 .git 可查)"
fi

echo "CI BATTERY ok tier=$TIER gates=$NG wall=$(( $(date +%s) - T0 ))s node=$("$NODE" --version) out=$OUT"
