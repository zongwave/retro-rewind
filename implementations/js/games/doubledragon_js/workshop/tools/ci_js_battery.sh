#!/usr/bin/env bash
# P5d6 · workshop 侧"CI 就绪"跑批闸门（issue #2 复审 §7 第 4 条的可执行内核）
#
# 为什么是脚本而不是 workflow：复审建议"把 JS 跑批／summarize／mutation battery 纳入专门 CI workflow"，
# 而新增 .github/workflows/** 越出本线白名单（本线只可写 workshop/{tools,evidence,README.md}＋HANDOFF）⇒
# 本批**不加 workflow**，只把那条 workflow 需要的东西全部收敛成"一条命令＋退出码＋期望值表"，
# 使将来那条 YAML 只剩 checkout / setup-node / 跑这一句。每道门都已在**远端 main 的免鉴权下载副本**
# （不含作者本机状态）里跑绿，读数见 HANDOFF 第二百一十九段。
#
# 门数账（P5e4b 起）：smoke 26 道（git 检出）／25 道（免鉴权副本，repo_clean 报 NA）；
#                 full  41 道／40 道。其中 P5e2 新增 10 道＝8 道 smoke（两条路线各 1 正 1 负，
#                 rc 与 buf checks/verdict 各算一道）＋2 道 full（100000 帧长跑差分，后台起跑）；
#                 P5e3 再增 4 道 smoke＝地道层（G2 idiom）两条腿各 2 道（一条语义突变必须被咬、
#                 一条等价突变必须不被咬，各配一枚 verdict 门）。
#                 P5e4b 再增 1 道＝game_xcheck_neg_json_pins：四枚负对照 json 的**跑批产物 ⇄
#                 入库 evidence/同名件**逐字节对拍（段 230 那处"入库件与产物分家"是人工对拍抓到的，
#                 闸门当时全绿 ⇒ 把这句人工结论转成常驻判据；记账见第二百三十二段）。
#                 oracle（jsnes）不在盘上时 P5e2/P5e3/P5e4b 这批一律 NA 且**不计入门数**
#                 （smoke 侧 8＋4＋1＝13 条 NA，full 侧另加 2 条长跑 NA）——NA 是"前提缺失"，
#                 不是绿。（P5e1 的账：smoke 13／full 26（git），见第二百二十五段。）
#                 P5e8 起新增第 **17** 道门 `na_roster`（NA 名册 ⇄ 门数的语义闭合）⇒ 门数账
#                 **各加一枚**：smoke 27／26，full 42／41（git／非 git）；oracle 不在盘上时
#                 smoke 14（NA 13）／13（NA 14），full 27（NA 15）／26（NA 16）。
#                 门数与 NA 枚数从"只写在注释里"变成由 `na_roster` 按 tier×git×oracle 三元组
#                 逐枚核对盘上名册（记账见第二百三十四段）。
#
# 用法：
#   bash tools/ci_js_battery.sh              # smoke：不跑 long-run（push 触发用）
#   bash tools/ci_js_battery.sh p5d2         # P5d2 全 6 带跑批＋汇总＋突变电池
#   bash tools/ci_js_battery.sh p5d3         # P5d3 同上（X 腿要 p5d2 的 control_* 对照件 ⇒ 缺则补跑那 6 份）
#   bash tools/ci_js_battery.sh full         # smoke＋p5d2＋p5d3＋两枚 100000 帧长跑差分腿
# env：OUT＝产物目录（缺省 mktemp -d；汇总件与电池 json 落这里，**不落仓**）
#      JOBS＝并发（缺省 min(nproc,8)）／NODE＝node 路径
#      ORACLE＝jsnes 绝对路径（缺见 ORACLE 默认值；不在盘上⇒P5e2 的门报 NA）
# 退出码：0 全绿；1 任一门红（打印门名＋日志尾）。
#
# 口径五条（都是防自己的）：
#   ① **不写仓内文件** ⇒ 末了一道"仓仍干净"门。P5e2 起本脚本**会跑复刻本体**（门 11～16 与
#      oracle lock-step 逐帧对拍），但被测件一字不改：差分在仓内字节上跑，负对照在 $OUT 的
#      沙箱里跑。旧口径"只跑仪器、不跑复刻本体"到 P5e1 为止成立，第二百二十七段起作废；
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
# ---- P5e2：复刻本体 ⇄ oracle 逐帧差分（issue #2 复审「重要限制」第 4 条）＝改判据，记账见第二百二十七段 ----
ORACLE="${ORACLE:-/home/ft/wzong/workspace/src/_tools/headless/node_modules/jsnes/dist/jsnes.js}"
EXP_XCHECK_TAPE=tapes/tape_script.json
EXP_XCHECK_FRAMES=600
EXP_XCHECK_BUF=600                 # --buf-every 1 ⇒ buf checks 必须＝帧数（PASS 不等于像素腿比过）
EXP_XCHECK_NEG_MAXFF=300           # 负对照首叉帧上界（超界＝CAUGHT_LATE＝红：牙太钝不算咬住）
EXP_XCHECK_NEG_FF=133              # 实测首叉帧（两条路线同帧＝同一枚指令的两种翻译，互校）
EXP_XCHECK_LONG_TAPE=tapes/tape_play_l8.json
EXP_XCHECK_LONG_FRAMES=100000      # 带子全长 100000 帧，自带 resets=[38149,60843,86393]
EXP_XCHECK_LONG_BUF=100000
# ---- P5e3：地道层（G2 idiom）两条腿＝改判据，记账见第二百二十九段 ----
EXP_XCHECK_NEG_IDIOM_MAXFF=0       # 地道层语义突变（外壳派发键 pc→pc+1）首叉帧上界＝钉 0（上带即崩）
EXP_XCHECK_IDIOM_ROUTINES=919      # 差分仪自报的地道层例程数：不打印／数不对＝idiom 没挂上，不许充数
EXP_XCHECK_NEG_SPAN_MAXFF=300      # 等价突变腿（span 右界）沿用上界；它的首叉帧判据是"永远不该出现"
# ---- P5e4b：跑批产物 ⇄ 入库读数件 逐字节对拍＝改判据，记账见 HANDOFF 第二百三十二段 ----
EXP_NEG_JSON_N=4                   # 四条负对照 json 的枚数（"条数即判据"口径⑥：少比一枚＝这道门空转）
# ---- P5e8：NA 名册 ⇄ 门数的语义闭合＝改判据，记账见 HANDOFF 第二百三十四段 ----
# 三族名册（门名逐枚列出；枚数另钉成 EXP_*，改名册不改进数＝红＝口径④＋⑥）：
#   CORE   ＝与 oracle／tier／git 都无关、每档必跑的 12 道
#   ORACLE ＝oracle(jsnes) 不在盘上时**逐枚**报 NA 的 13 道（full 档另加 2 道长跑腿）
#   D2／D3 ＝只在 p5d2／p5d3／full 档跑的跑批腿
# repo_clean 单独处理：git 检出里是 ok，非 git 副本里是 NA（唯一允许的族外 NA）。
NA_CORE_GATES="node_version tools_syntax installer_selftest installer_selftest_tally pack_verify pack_verify_counts pack_selfcheck pack_selfcheck_ok archive_manifest_stale archive_manifest_sha archive_src_strict_red ledger_battery"
NA_ORACLE_SMOKE_GATES="game_xcheck_tr game_xcheck_tr_buf game_xcheck_cmp game_xcheck_cmp_buf game_xcheck_neg_tr game_xcheck_neg_tr_verdict game_xcheck_neg_cmp game_xcheck_neg_cmp_verdict game_xcheck_neg_idiom game_xcheck_neg_idiom_verdict game_xcheck_neg_idiomspan game_xcheck_neg_idiomspan_verdict game_xcheck_neg_json_pins"
NA_ORACLE_FULL_GATES="game_xcheck_long_translated game_xcheck_long_compiled"
NA_D2_GATES="p5d2_run_all p5d2_run_counts p5d2_summarize p5d2_summarize_ok p5d2_mutate p5d2_mutate_tally"
NA_D3_GATES="p5d3_xleg_control p5d3_run_all p5d3_run_counts p5d3_summarize p5d3_summarize_ok p5d3_mutate p5d3_mutate_tally"
EXP_NA_CORE_N=12
EXP_NA_ORACLE_N_SMOKE=13
EXP_NA_ORACLE_N_FULL=2
EXP_NA_D2_N=6
EXP_NA_D3_N=7

mkdir -p "$OUT"
# P5e8：门 17 的名册从 gates.tsv 派生 ⇒ 每发跑批都必须从空名册起（$OUT 复用是常见用法：
# 同一目录重跑不该让上一发的门行累积成"同一枚门被数了两次"。实测复用 $OUT 会让门 17 假红，
# 因此在此清空；名册的重复计数检测仍然保留，它管的是**一发之内**同一枚门被数两次。）
: >"$OUT/gates.tsv"
# 起跑先给工作区拍照：末了那道"仓仍干净"门比的是**与起跑的差**，不是"绝对干净"
# （开发中仓里本来就有未提交件，那是作者的状态，不该算跑批弄脏）
DIRTY0="$(git -C "$W" status --porcelain 2>/dev/null || true)"
NG=0; T0=$(date +%s)
say(){ echo "GATE $(printf '%-24s' "$1") $2"; NG=$((NG+1)); printf 'ok\t%s\n' "$1" >>"$OUT/gates.tsv"; }
red(){ echo "RED  $(printf '%-24s' "$1") $2"; if [ -n "${3:-}" ] && [ -f "$3" ]; then tail -n 20 "$3" | sed 's/^/     | /'; fi; exit 1; }
na(){ echo "GATE $(printf '%-24s' "$1") NA   $2"; printf 'na\t%s\n' "$1" >>"$OUT/gates.tsv"; }   # NA＝前提不在盘上：不算绿，也不算红（不计入门数；P5e8 起逐枚落 gates.tsv 供门 17 派生名册）
run(){ local d="$1" lg="$OUT/$1.log"; shift; if "$@" >"$lg" 2>&1; then say "$d" "ok"; else red "$d" "rc≠0（$lg）" "$lg"; fi; }
allgrep(){ local d="$1" f="$2"; shift 2; local p; for p in "$@"; do grep -qE "$p" "$f" || red "$d" "日志缺期望串：$p （$f）" "$f"; done; say "$d" "ok"; }
clean_or_absent(){ local d="$1"; if [ -d "$2" ] && [ -n "$(ls -A "$2" 2>/dev/null)" ]; then
    red "$1" "$2 已存在且非空——口径③要求干净起跑目录（rm -rf $2 后重跑，或换一台机器）"; fi; }

echo "== ci_js_battery tier=$TIER node=$("$NODE" --version) jobs=$JOBS out=$OUT runhome=$D2,$D3"

# ---------- 门 0b 的前提：oracle（jsnes）在不在盘上 ----------
# machine_xcheck.js 里 jsnes 路径是写死的作者本机绝对路径（P5e2 不改它——它已被两本台账钉住）。
# 缺 oracle ⇒ 差分仪装不起来 ⇒ P5e2 的六道门一律 NA，与 repo_clean 在非 git 副本上同一口径：
# **缺前提不许伪绿，也不许伪红**（把"我这台机器跑不了"报成"复刻分叉"是另一种假账）。
if [ -f "$ORACLE" ]; then HAS_ORACLE=1; else HAS_ORACLE=0; fi
echo "oracle jsnes: $([ "$HAS_ORACLE" = 1 ] && echo 在盘 || echo 不在盘) ($ORACLE)"

# ---------- P5e2：长跑差分腿（只 full 档）先后台起跑，藏在 p5d2/p5d3 的墙钟里 ----------
# 每条腿＝100000 帧 lock-step＋逐帧帧缓冲（buf-every 1）×两条执行路线。单跑实测见
# evidence/p5e2_game_xcheck.md；本机 nproc 160 上 JOBS=8 的跑批里多这两条不改变墙钟量级。
XLONG_PIDS=""
if [ "$TIER" = full ] && [ "$HAS_ORACLE" = 1 ]; then
  for leg in translated compiled; do
    "$NODE" tools/machine_xcheck.js "$EXP_XCHECK_LONG_FRAMES" "--$leg" --buf-every 1 \
        --tape "$EXP_XCHECK_LONG_TAPE" >"$OUT/game_xcheck_long_$leg.log" 2>&1 &
    XLONG_PIDS="$XLONG_PIDS $leg:$!"
  done
  # 中途有门红掉时（red 直接 exit）别让两枚 15 分钟的 node 变孤儿：收尾一律收掉
  trap 'for spec in $XLONG_PIDS; do kill "${spec##*:}" 2>/dev/null || true; done' EXIT
  echo "long xcheck legs launched in background:$XLONG_PIDS"
fi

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

# ---------- 门 11～14：复刻本体 ⇄ oracle 逐帧差分（P5e2＝issue #2「重要限制」第 4 条） ----------
# 为什么加这四道：复审原话是"本工具不运行游戏复刻本体 ⇒ 不能替代游戏行为/画面差分测试"。
# 此前的 13 道门全是"仪器没坏＋归档件没坏"，**没有一道跑过 LEDGER.md 声称的那件产品**。
# 差分仪 tools/machine_xcheck.js 早就在（lock-step 逐帧比 cycles/regs/irq/ramhash/PPU/APU＋帧缓冲），
# 但从没进闸门、也从没有过负对照——一条只会打印 PASS 的门和一台咬不动的差分仪在闸门账上长得一样。
# 口径四条：
#   ① 门 11/12 跑的是**仓内字节**（cwd＝workshop 根，差分仪与 gen/translated 一字未改），
#      两条执行路线各一道：--translated（blocks.json 逐指令直译）／--compiled（prg.gen.js 编译档）；
#   ② 判据不止 rc：`MACHINE XCHECK PASS` 之外还要 `buf checks=$EXP_XCHECK_BUF`——
#      PASS 只说明"没抓到"，buf checks 才证明像素腿真的比了那么多次（P5d6b"条数即判据"同族）；
#   ③ 门 13/14 是**负对照**：tools/p5e2_game_xcheck_neg.js 在 $OUT 下搭沙箱，先跑沙箱正本（必须绿），
#      再把复刻侧一枚指令的翻译改掉（ph$1FB95 的 LDA $F1→LDY $F1；oracle 侧 ROM 逐位不变）⇒ 差分仪必须退 1
#      且首叉帧钉在 $EXP_XCHECK_NEG_FF。为什么走沙箱而不给差分仪加 --blocks：machine_xcheck.js 的
#      路径是 __dirname 硬编码，而它已被 evidence/p5d1_gate_selfcheck_checksums.txt 与
#      evidence/p5d8_current.sha256 钉住 ⇒ 改它要连带动两本已发布台账；沙箱让差分仪一字未改。
#      （`--rom` 不能当负对照：boot() 里 oracle 与复刻共用同一份 romFresh，改的是双侧。）
#   ④ 有牙的路线（P5e3 现值）：translated／compiled 两条翻译路线（P5e2）＋地道层 idiom（P5e3，
#      语义突变首叉帧钉 0）。**仍无牙的一层**＝--rendered：它要的 translated/js/banks.gen.js
#      已随瘦身移出仓库（README:191），实测 `machine_xcheck.js 30 --translated --rendered`
#      直接 Cannot find module ⇒ 那条路线在本检出里根本起不来，不是"无牙"而是"NA／前提缺失"；
#      要从 tag dd2-workshop-final-20261202 恢复产物才谈得上给它配牙。
#   ⑤ 地道层还有一枚**反向门**（game_xcheck_neg_idiomspan）：把 span 右界 ph>=hi 改成 ph>hi
#      按设计**不该**被咬（外壳只负责形状，指令语义仍走编译派发），所以它的判据是"正本绿＋
#      负腿也绿 ⇒ VERDICT EQUIVALENT"。它钉住的是"地道层的 span/边界按设计语义透明"这句结论；
#      哪天真被咬住就红（NOT_EQUIVALENT）＝这句结论过期。别把它读成"这条牙钝了"。
if [ "$HAS_ORACLE" = 0 ]; then
  for g in game_xcheck_tr game_xcheck_tr_buf game_xcheck_cmp game_xcheck_cmp_buf \
           game_xcheck_neg_tr game_xcheck_neg_tr_verdict game_xcheck_neg_cmp game_xcheck_neg_cmp_verdict \
           game_xcheck_neg_idiom game_xcheck_neg_idiom_verdict \
           game_xcheck_neg_idiomspan game_xcheck_neg_idiomspan_verdict \
           game_xcheck_neg_json_pins; do
    na "$g" "(oracle jsnes 不在盘上：$ORACLE ⇒ 差分仪装不起来)"
  done
else
  run game_xcheck_tr  "$NODE" tools/machine_xcheck.js "$EXP_XCHECK_FRAMES" --translated --buf-every 1 --tape "$EXP_XCHECK_TAPE"
  allgrep game_xcheck_tr_buf "$OUT/game_xcheck_tr.log" "MACHINE XCHECK PASS" "buf checks=$EXP_XCHECK_BUF"
  run game_xcheck_cmp "$NODE" tools/machine_xcheck.js "$EXP_XCHECK_FRAMES" --compiled  --buf-every 1 --tape "$EXP_XCHECK_TAPE"
  allgrep game_xcheck_cmp_buf "$OUT/game_xcheck_cmp.log" "MACHINE XCHECK PASS" "buf checks=$EXP_XCHECK_BUF"
  run game_xcheck_neg_tr  "$NODE" tools/p5e2_game_xcheck_neg.js --route translated \
      --sb "$OUT/sb_neg_tr"  --frames "$EXP_XCHECK_FRAMES" --tape "$EXP_XCHECK_TAPE" \
      --max-first-fail "$EXP_XCHECK_NEG_MAXFF" --json "$OUT/p5e2_neg_translated.json"
  allgrep game_xcheck_neg_tr_verdict "$OUT/game_xcheck_neg_tr.log" \
      "positive\\(sandbox pristine\\): rc=0" "VERDICT CAUGHT" "firstFailFrame=$EXP_XCHECK_NEG_FF "
  run game_xcheck_neg_cmp "$NODE" tools/p5e2_game_xcheck_neg.js --route compiled \
      --sb "$OUT/sb_neg_cmp" --frames "$EXP_XCHECK_FRAMES" --tape "$EXP_XCHECK_TAPE" \
      --max-first-fail "$EXP_XCHECK_NEG_MAXFF" --json "$OUT/p5e2_neg_compiled.json"
  allgrep game_xcheck_neg_cmp_verdict "$OUT/game_xcheck_neg_cmp.log" \
      "positive\\(sandbox pristine\\): rc=0" "VERDICT CAUGHT" "firstFailFrame=$EXP_XCHECK_NEG_FF "
  # ---- P5e3：地道层（G2 idiom）——一条必须咬住（语义突变），一条必须咬不住（等价突变） ----
  # 沙箱下沉一层（$OUT/sb_neg_idiom/x + $OUT/sb_neg_idiom/idiom）：machine_xcheck.js 里地道层是
  # require("../../idiom/index.js")，从 tools/ 往上两级 ⇒ 只有下沉后它才读到沙箱那份 idiom 副本，
  # 仓内 idiom/** 一字不碰（那是只读交付件，也不在本线白名单里）。
  run game_xcheck_neg_idiom "$NODE" tools/p5e2_game_xcheck_neg.js --route idiom \
      --sb "$OUT/sb_neg_idiom" --frames "$EXP_XCHECK_FRAMES" --tape "$EXP_XCHECK_TAPE" \
      --max-first-fail "$EXP_XCHECK_NEG_IDIOM_MAXFF" --json "$OUT/p5e3_neg_idiom.json"
  allgrep game_xcheck_neg_idiom_verdict "$OUT/game_xcheck_neg_idiom.log" \
      "positive\\(sandbox pristine\\): rc=0" "idiom 例程=$EXP_XCHECK_IDIOM_ROUTINES" \
      "VERDICT CAUGHT" "firstFailFrame=$EXP_XCHECK_NEG_IDIOM_MAXFF "
  run game_xcheck_neg_idiomspan "$NODE" tools/p5e2_game_xcheck_neg.js --route idiom-span \
      --sb "$OUT/sb_neg_idiomspan" --frames "$EXP_XCHECK_FRAMES" --tape "$EXP_XCHECK_TAPE" \
      --max-first-fail "$EXP_XCHECK_NEG_SPAN_MAXFF" --json "$OUT/p5e3_neg_idiomspan.json"
  allgrep game_xcheck_neg_idiomspan_verdict "$OUT/game_xcheck_neg_idiomspan.log" \
      "positive\\(sandbox pristine\\): rc=0" "idiom 例程=$EXP_XCHECK_IDIOM_ROUTINES" \
      "negative: rc=0 failMarker=false firstFailFrame=null" "VERDICT EQUIVALENT"
  # ---- P5e4b：闸门产物 ⇄ 入库 evidence/*.json 逐字节对拍（段 230⑦／231⑥ 的长效解）----
  # 缘起：段 230 那处"入库 json 记 maxFirstFail=300／闸门产物记 0"是**人工对拍**抓到的，闸门当时全绿。
  # 机理：判据常量（EXP_*）会渗进 json 产物 ⇒ 改了判据／改了仪器而不重导读数件，入库件就与产物分家；
  #       这道门把"入库件＝闸门跑出来的字节"钉成常驻判据（cmp 逐字节，不比字段 ⇒ 没有"看着像就算过"）。
  # P5e7 名册闭合（段 232⑧ 登记"名单与常量两处同改这一族无牙"的长效解）：
  #   名单是硬编码的 ⇒ 将来加第五枚负对照读数件时，"名单漏登记"和"常量跟着漏"都能让这道门
  #   照报 ok（它只比硬编码那几枚，多出来的那枚没人看）。这里把**两侧名册**都按同一条 glob
  #   （`p5e*_neg_*.json`）从**盘上派生**，要求 glob 枚数 ⇄ EXP_NEG_JSON_N 一致、且 glob 派生出的
  #   每一枚都必须出现在名单里 ⇒ "新增读数件忘了登记"当场红，不必等人肉对拍。
  NEG_JSONS=(p5e2_neg_translated p5e2_neg_compiled p5e3_neg_idiom p5e3_neg_idiomspan)
  for side in "$OUT" evidence; do
    gn=0
    for f in "$side"/p5e*_neg_*.json; do
      [ -e "$f" ] || continue
      gn=$((gn+1)); b="$(basename "$f" .json)"; hit=0
      for j in "${NEG_JSONS[@]}"; do [ "$b" = "$j" ] && hit=1; done
      [ "$hit" = 1 ] || red game_xcheck_neg_json_pins \
          "$side 侧多出一枚 $b.json 不在名单 ⇒ 新增读数件必须同时进名单与 EXP_NEG_JSON_N 并在 HANDOFF 记账"
    done
    [ "$gn" = "$EXP_NEG_JSON_N" ] || red game_xcheck_neg_json_pins \
        "$side 侧 glob 派生名册 $gn 枚 ≠ 钉值 EXP_NEG_JSON_N=$EXP_NEG_JSON_N ⇒ 名单/常量与盘上名册分家（三处要一起改）"
  done
  jmiss=0; jn=0
  for j in "${NEG_JSONS[@]}"; do
    if [ ! -f "$OUT/$j.json" ]; then
      red game_xcheck_neg_json_pins "缺产物 $OUT/$j.json（前面那道 run 门没产出 json？$OUT/$j.log）"
    fi
    [ -f "evidence/$j.json" ] || red game_xcheck_neg_json_pins "缺入库件 evidence/$j.json（名单里有、仓内没有 ⇒ 名单与仓分家）"
    if ! cmp -s "$OUT/$j.json" "evidence/$j.json"; then
      jmiss=$((jmiss+1))
      echo "     | $j.json ⇄ evidence/$j.json 不同：$(cmp "$OUT/$j.json" "evidence/$j.json" 2>&1 | head -1)"
    fi
    jn=$((jn+1))
  done
  # 口径⑥“条数即判据”落到这里：枚数本身必须是判据。否则改名单不改常量（或反过来）时，这道门会少比/多比一枚而照报 ok。
  if [ "$jn" != "$EXP_NEG_JSON_N" ]; then
    red game_xcheck_neg_json_pins "实比 $jn 枚 ≠ 钉值 EXP_NEG_JSON_N=$EXP_NEG_JSON_N ⇒ 名单与常量分家（两处要一起改，且须在 HANDOFF 记账）"
  fi
  if [ "$jmiss" != 0 ]; then
    red game_xcheck_neg_json_pins "$jmiss/$EXP_NEG_JSON_N 枚与入库件不同 ⇒ 改仪器/改判据后须重导 evidence/*.json 并在 HANDOFF 记账"
  fi
  say game_xcheck_neg_json_pins "ok  ($EXP_NEG_JSON_N/$EXP_NEG_JSON_N 枚与入库 evidence/*.json 逐字节同)"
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

# ---------- 门 15～16：收长跑差分腿（P5e2 full 档；起跑就在后台，这里只收账） ----------
if [ -n "$XLONG_PIDS" ]; then
  for spec in $XLONG_PIDS; do
    leg="${spec%%:*}"; pid="${spec##*:}"; g="game_xcheck_long_$leg"
    lrc=0; wait "$pid" || lrc=$?          # 直接后台起的是 node 本体 ⇒ wait 的返回码就是它的 rc
    if [ "$lrc" != 0 ]; then red "$g" "rc=$lrc（$OUT/$g.log）" "$OUT/$g.log"; fi
    for pat in "MACHINE XCHECK PASS" "buf checks=$EXP_XCHECK_LONG_BUF" "frame $(( EXP_XCHECK_LONG_FRAMES - 1 )): ok"; do
      grep -qE "$pat" "$OUT/$g.log" || red "$g" "日志缺期望串：$pat （$OUT/$g.log）" "$OUT/$g.log"
    done
    say "$g" "ok  ($EXP_XCHECK_LONG_FRAMES 帧 lock-step／像素比 $EXP_XCHECK_LONG_BUF 次／带＝$EXP_XCHECK_LONG_TAPE)"
  done
elif [ "$TIER" = full ]; then
  for leg in translated compiled; do
    na "game_xcheck_long_$leg" "(oracle jsnes 不在盘上：$ORACLE)"
  done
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
  na repo_clean "(非 git 检出＝免鉴权下载副本，无 .git 可查)"
fi

# ---------- 门 17（P5e8）：NA 名册 ⇄ 门数的语义闭合 ----------
# 缘起＝issue #2 第 4 条审核 §4 第 3 条"保持 oracle 缺失时 NA 显式可见，避免将 NA 计入 PASS"。
# 旧口径里"NA 不计入门数"只写在注释里：`na()` 既不登记名册，`gates=$NG` 也没有任何期望值
# ⇒ 三支静默漂移都无牙：①`na()` 被改成计数（NA 混进 PASS）②某枚 ok 门退化成 NA（前提悄悄丢了）
# ③某枚门整条不执行（摘腿）。本门把三族名册按 **tier × git × oracle** 三元组合成期望集，
# 与**盘上派生**的 `$OUT/gates.tsv`（由 say/na 自己落的机器可读行）比集合：
#   ⓪名册自身枚数＝EXP_*（改名册不改进数＝红）
#   ①派生 NA 名册逐枚必须在允许族内（族外 NA＝把已有的绿门改判成 NA 来绕过，红）
#   ②允许族每一枚必须真在 NA 名册上（前提门不许静默缺席，也不许在前提缺失时偷偷跑成 ok）
#   ③派生 ok 名册与期望 ok 名册**集合相等**（多一枚／少一枚／同一枚出现两次都红）
#   ④`NG` 必须＝gates.tsv 的 ok 行枚数＝期望 ok 名册枚数（⇒ NA 一旦被计入门数当场红）
# 口径：只读 gates.tsv，**不 grep 人类可读日志**——实测那种数法自己就有漏：
# `say p5d3_xleg_control "复用已有 …"` 那行不含 "ok" 字样，`grep ' ok'` 会把 full 的 40 枚 ok 数成 39
# （段 233 那条 full 读数就是这么数出 39 的；名册落盘后这类口径错当场红）。
setdiff(){ local x out=""
  for x in $1; do case " $2 " in *" $x "*) ;; *) out="$out $x";; esac; done
  printf '%s' "${out# }"
}
count_words(){ local n=0 _w; for _w in $1; do n=$((n+1)); done; printf '%s' "$n"; }

ROSTER_ERR=""
for pair in "$NA_CORE_GATES:$EXP_NA_CORE_N:CORE" "$NA_ORACLE_SMOKE_GATES:$EXP_NA_ORACLE_N_SMOKE:ORACLE-smoke" "$NA_ORACLE_FULL_GATES:$EXP_NA_ORACLE_N_FULL:ORACLE-full" "$NA_D2_GATES:$EXP_NA_D2_N:D2" "$NA_D3_GATES:$EXP_NA_D3_N:D3"; do
  n="$(count_words "${pair%%:*}")"; rest="${pair#*:}"; exp="${rest%%:*}"; fam="${rest#*:}"
  if [ "$n" != "$exp" ]; then ROSTER_ERR="$ROSTER_ERR $fam 名册枚数 $n ≠ 钉值 $exp；"; fi
done

if git -C "$W" rev-parse --is-inside-work-tree >/dev/null 2>&1; then IS_GIT=1; else IS_GIT=0; fi
EXP_NA_LIST=""
EXP_OK_LIST="$NA_CORE_GATES"
if [ "$HAS_ORACLE" = 1 ]; then
  EXP_OK_LIST="$EXP_OK_LIST $NA_ORACLE_SMOKE_GATES"
else
  EXP_NA_LIST="$NA_ORACLE_SMOKE_GATES"
fi
if [ "$TIER" = p5d2 ] || [ "$TIER" = full ]; then EXP_OK_LIST="$EXP_OK_LIST $NA_D2_GATES"; fi
if [ "$TIER" = p5d3 ] || [ "$TIER" = full ]; then EXP_OK_LIST="$EXP_OK_LIST $NA_D3_GATES"; fi
if [ "$TIER" = full ]; then
  if [ "$HAS_ORACLE" = 1 ]; then EXP_OK_LIST="$EXP_OK_LIST $NA_ORACLE_FULL_GATES"; else EXP_NA_LIST="$EXP_NA_LIST $NA_ORACLE_FULL_GATES"; fi
fi
if [ "$IS_GIT" = 1 ]; then EXP_OK_LIST="$EXP_OK_LIST repo_clean"; else EXP_NA_LIST="$EXP_NA_LIST repo_clean"; fi

if [ ! -s "$OUT/gates.tsv" ]; then red na_roster "缺 $OUT/gates.tsv ⇒ 名册无从派生（say/na 必须落机器可读行）"; fi
DERIVED_OK="$(awk -F'\t' '$1=="ok"{printf "%s ", $2}' "$OUT/gates.tsv")"
DERIVED_NA="$(awk -F'\t' '$1=="na"{printf "%s ", $2}' "$OUT/gates.tsv")"
ROWS_OK="$(awk -F'\t' '$1=="ok"' "$OUT/gates.tsv" | wc -l)"
UNIQ_OK="$(printf '%s\n' $DERIVED_OK | sed '/^$/d' | sort -u | wc -l)"
MIS_NA="$(setdiff "$EXP_NA_LIST" "$DERIVED_NA")"
EXT_NA="$(setdiff "$DERIVED_NA" "$EXP_NA_LIST")"
MIS_OK="$(setdiff "$EXP_OK_LIST" "$DERIVED_OK")"
EXT_OK="$(setdiff "$DERIVED_OK" "$EXP_OK_LIST")"
if [ -n "$MIS_NA" ]; then ROSTER_ERR="$ROSTER_ERR 允许族的 NA 静默缺席（$MIS_NA）⇒ 前提门不许不打印 NA（也不许在前提缺失时偷偷跑成 ok）；"; fi
if [ -n "$EXT_NA" ]; then ROSTER_ERR="$ROSTER_ERR NA 名册外多出一枚（$EXT_NA）⇒ 新的【前提缺失】必须显式进名册并在 HANDOFF 记账（不许把已有的绿门改判成 NA 绕过）；"; fi
if [ -n "$MIS_OK" ]; then ROSTER_ERR="$ROSTER_ERR ok 名册少一枚（$MIS_OK）⇒ 该门整条没执行（摘腿），或它退化成了 NA；"; fi
if [ -n "$EXT_OK" ]; then ROSTER_ERR="$ROSTER_ERR ok 名册多出一枚（$EXT_OK）⇒ 期望集外冒出枚门，或有 NA 被写成了 ok；"; fi
if [ "$ROWS_OK" != "$UNIQ_OK" ]; then ROSTER_ERR="$ROSTER_ERR gates.tsv 的 ok 行 $ROWS_OK 行 ⇄ 去重后 $UNIQ_OK 枚不等 ⇒ 同一枚门被数了两次；"; fi
if [ "$NG" != "$ROWS_OK" ]; then ROSTER_ERR="$ROSTER_ERR 门数 NG=$NG ≠ gates.tsv 的 ok 行枚数 $ROWS_OK ⇒ 有 NA 被计入门数＝把【前提缺失】读成 PASS；"; fi
if [ "$NG" != "$(count_words "$EXP_OK_LIST")" ]; then ROSTER_ERR="$ROSTER_ERR 门数 NG=$NG ≠ 期望 ok 名册枚数 $(count_words "$EXP_OK_LIST")（tier=$TIER／git=$IS_GIT／oracle=$HAS_ORACLE）；"; fi
if [ -n "$ROSTER_ERR" ]; then red na_roster "$ROSTER_ERR（名册派生自 $OUT/gates.tsv）"; fi
say na_roster "ok  (tier=$TIER／git=$IS_GIT／oracle=$HAS_ORACLE ⇒ ok 名册 $ROWS_OK 枚逐枚＝期望集，NG=$NG；NA 名册 $(count_words "$DERIVED_NA") 枚全在允许族内：${DERIVED_NA:-（无）})"

echo "CI BATTERY ok tier=$TIER gates=$NG wall=$(( $(date +%s) - T0 ))s node=$("$NODE" --version) out=$OUT"
