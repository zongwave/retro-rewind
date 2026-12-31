# P5d6c · `tier=full` 在当前脚本字节下的重跑账（＋门数口径自纠＋远端字节复核路径改道）

本批不新增任何游戏侧读数，只把 P5d6b 留下的三笔口头账落成实测：**full 档重跑**、**重跑件与 p5d5 归档件的字节对拍**、
**"远端字节"到底怎么取到的**。另有一条**自己写错的口径要自纠**（门数 24 vs 25）。

## 1. 门数口径自纠：`full` 在 git 检出里是 **25** 门，不是 24

`evidence/p5d6b_manifest.md` 与 `_checksums.txt` 里写着"下一批若重跑 `full`，期望 `gates=24`"——**那句漏了 `repo_clean`**，
是按"非 git 副本"口径写的。读代码数清楚（`tools/ci_js_battery.sh` 里 `say()` 才计门，`clean_or_absent` 只在脏时 `red`，不计门）：

| 档 | git 检出 | 非 git 检出 | 组成 |
|---|---|---|---|
| `smoke` | 12 | 11 | node 版本＋语法＋installer 两道＋pack 四道＋P5d6b 三道＋`repo_clean` |
| ＋`p5d2` | ＋6 | ＋6 | run_all／run_counts／summarize／summarize_ok／mutate／mutate_tally |
| ＋`p5d3` | ＋7 | ＋7 | xleg_control／run_all／run_counts／summarize／summarize_ok／mutate／mutate_tally |
| `full` | **25** | **24** | 上三行之和；非 git 少一枚＝`repo_clean` 走 `NA` 分支不计门 |

⇒ p5d6 当年报的 `full=23` 是**非 git 副本**口径（旧脚本 10＋6＋7），P5d6b 加净一枚后同口径是 24；
⇒ **同一份脚本在 git 检出里跑，`full` 应是 25**。两口径都记在这里，已入库的 p5d6b 两件不改写（沿用"旧 pin 不改写"的先例）。

## 2. 第一发（作者 worktree）：24 门 ok，第 25 道 `repo_clean` 红了——**红得对，是作者自己的锅**

```
== ci_js_battery tier=full node=v22.23.2 jobs=8 out=/tmp/p5d6b_full runhome=/tmp/p5d2,/tmp/p5d3
GATE node_version             ok  (v22.23.2)
GATE tools_syntax             ok  (364 件全过)
GATE installer_selftest       ok
GATE installer_selftest_tally ok
GATE pack_verify              ok
GATE pack_verify_counts       ok
GATE pack_selfcheck           ok
GATE pack_selfcheck_ok        ok
GATE archive_manifest_stale   ok  (清单与钉值源派生结果逐字节同)
GATE archive_manifest_sha     ok  (4/4 条真校：rc=0／失败行 0／stderr 0 行)
GATE archive_src_strict_red   ok  (负对照：源文件 --strict 仍 rc≠0 ⇒ 清单不是空转)
GATE p5d2_run_all             ok
GATE p5d2_run_counts          ok
GATE p5d2_summarize           ok
GATE p5d2_summarize_ok        ok
GATE p5d2_mutate              ok
GATE p5d2_mutate_tally        ok
GATE p5d3_xleg_control        复用已有 /tmp/p5d2/r1
GATE p5d3_run_all             ok
GATE p5d3_run_counts          ok
GATE p5d3_summarize           ok
GATE p5d3_summarize_ok        ok
GATE p5d3_mutate              ok
GATE p5d3_mutate_tally        ok
RED  repo_clean               跑批新增了未提交/被改动的文件：> ?? …/evidence/p5d7_proposed_ci_workflow.yml
full_rc=1        wall≈3118 s（14:48:14Z 起跑 → 15:40:13Z 收尾，JOBS=8）
```

- **前 24 门全绿**，两件电池 tally 与已发表读数逐格相同：
  `p5d2 {BASE 1,CAUGHT 72,REGISTER 7,BLIND 5,GREEN 5}`／`p5d3 {BASE 1,CAUGHT 29,REGISTER 1,BLIND 5,GREEN 4}`；
  两件 `runs: r1=20 r2=10 pass=30`＋`SUMMARIZE ok bands=pause,over,bossinj,play_l4,play_l6`。
- **红的那一枚是门 10 `repo_clean`**，它比的是**与起跑快照的差**（`DIRTY0` 于 14:48:14Z 拍）：
  而 `evidence/p5d7_proposed_ci_workflow.yml` 的落盘时间是 **15:10:23Z**——**跑批中途我自己往仓里放了新文件**。
  ⇒ 这不是仪器假阳，是"探针不许污染被测对象与仓"这道门**抓到作者本人**；口径①本来就写着"不写仓内文件"，
  我一边跑批一边交付提案件，正是它要拦的动作。**处置**：不在已跑绿的批次里回头洗这个 rc，
  而是**换一枚干净的 git 检出重跑**（见 §4），第一发照实登记 `rc=1`。

## 3. 对拍：本发新产物 ⇄ `p5d5` 归档件（与 219④ 同口径，只换一批新字节）

```
arch_p5d2=20 arch_p5d3=20  rerun_p5d2_r1=20 rerun_p5d3_r1=20
p5d3 逐字节相同: 20/20 ; 差异:无
p5d2 归一 installerSha 后相同: 20/20 ; 差异:无
p5d2 未归一直接 cmp 不同的文件名清单: 20 份全列（control／teardown／no-teardown／doublewrap × 5 带）
```

- **p5d3 的 20 份未归一即逐字节相同** ⇒ 当前 `gate_installer.js`（`15641079…`）跑出的运行流与归档件字节一致；
- **p5d2 的 20 份未归一 20/20 全不同**，逐份 `diff` **恰 2 行**（旧值 `8fae40e7…` ⇄ 新值 `15641079…`），
  且**这 2 行全部命中 `installerSha` 字段**（20 份全测：`files=20 odd=0`＝没有一份出现第三行差异或非该字段差异）
  ⇒ 218⑧ 与 p5d6 说的那句"唯一差异字段＝`installerSha`"从**声明**升级为**逐份可复核的事实**。
- 对拍脚本：`tools/p5d6c_duipai.sh`（仓内件，只读 `evidence/p5d5_run_streams.tar.gz`＋外部重跑目录，产物全落 `mktemp -d`）。

## 4. 第二发（干净 git 检出）：`git worktree` @`7e94e3b1`，跑前 `git status --porcelain` 行数 0

第一发红在门 10，而红的原因是**作者往被测仓里放了文件**——这既不是仪器假阳，也不该靠回头删文件去洗 rc。
处置＝**另起一枚与工作区无关的干净 git 检出**重跑：

```bash
git worktree add --detach /tmp/p5d7_wt 7e94e3b1        # 起跑时 git status --porcelain 行数＝0
cd /tmp/p5d7_wt/implementations/js/games/doubledragon_js/workshop
OUT=/tmp/p5d7_full JOBS=8 bash tools/ci_js_battery.sh full
```

```
== ci_js_battery tier=full node=v22.23.2 jobs=8 out=/tmp/p5d7_full runhome=/tmp/p5d2,/tmp/p5d3
GATE node_version             ok  (v22.23.2)
GATE tools_syntax             ok  (364 件全过)
GATE installer_selftest       ok
GATE installer_selftest_tally ok
GATE pack_verify              ok
GATE pack_verify_counts       ok
GATE pack_selfcheck           ok
GATE pack_selfcheck_ok        ok
GATE archive_manifest_stale   ok  (清单与钉值源派生结果逐字节同)
GATE archive_manifest_sha     ok  (4/4 条真校：rc=0／失败行 0／stderr 0 行)
GATE archive_src_strict_red   ok  (负对照：源文件 --strict 仍 rc≠0 ⇒ 清单不是空转)
GATE p5d2_run_all             ok
GATE p5d2_run_counts          ok
GATE p5d2_summarize           ok
GATE p5d2_summarize_ok        ok
GATE p5d2_mutate              ok
GATE p5d2_mutate_tally        ok
GATE p5d3_xleg_control        复用已有 /tmp/p5d2/r1
GATE p5d3_run_all             ok
GATE p5d3_run_counts          ok
GATE p5d3_summarize           ok
GATE p5d3_summarize_ok        ok
GATE p5d3_mutate              ok
GATE p5d3_mutate_tally        ok
GATE repo_clean               ok  (与起跑同：0 行既有状态，跑批零新增)
CI BATTERY ok tier=full gates=25 wall=3102s node=v22.23.2 out=/tmp/p5d7_full   # rc=0
```

- **`gates=25 rc=0`（15:42:52Z→16:34:34Z，`JOBS=8`）⇒ §1 那条纠偏由实测确认**：`full` 在 git 检出里就是 25 门，
  `p5d6b_manifest.md` 里那句"期望 24"是非 git 口径。
- `repo_clean` 这次是 **ok**，且括号里写着"**0 行既有状态**"——因为起跑快照本来就是空的。同一段脚本、同一份字节，
  第一发红第二发绿，差别**全在被测仓起跑后有没有被动过** ⇒ 这道门的语义是"跑批期间工作区不得有变更"，
  不是"跑批自己没写文件"；口径①的文字将来值得照此改写。
- 两件跑批与两件电池的读数与第一发、与 p5d6 已发表值**逐格相同**：
  `runs: r1=20 r2=10 pass=30`；`SUMMARIZE ok bands=pause,over,bossinj,play_l4,play_l6`；
  `p5d2 {BASE 1,CAUGHT 72,REGISTER 7,BLIND 5,GREEN 5}`／`p5d3 {BASE 1,CAUGHT 29,REGISTER 1,BLIND 5,GREEN 4}`。
- **第二发产物再过 §3 的对拍**：`R2=/tmp/p5d7_run_d2 R3=/tmp/p5d7_run_d3 bash tools/p5d6c_duipai.sh` ⇒
  `p5d3 未归一逐字节相同 20/20`／`p5d2 归一后 20/20`／`差异形状 异常:无`／`DUIPAI rc=0`。
- 顺带一条**并发账**：第二发跑在独立 worktree，与作者工作区（`/tmp/p5b168dev`）互不相干——
  本批证据件正是在那 52 分钟里在**另一个**工作区写的，两发之间没有互相污染。

⇒ **当前脚本字节 `a195434f…` 的 `full` 档，从此有一条 rc=0／gates=25／wall=3102 s 的实测**（此前该读数只出自旧字节 `b032415e…`）。

## 5. "远端字节"这轮是怎么取到的（**改道账**，别照抄 p5d6 那句话）

p5d6 的证据件写的是"`curl -L …/archive/refs/heads/main.tar.gz`（经 gh-proxy，`35,252,062 B`）"。
**这轮同一条路走不通**：`curl` 拿到的 tarball **停在 4,516,546 B**，`tar tzf` 报 `unexpected end of file`；
`-C -` 续传**重试 6 次每次都是同一处断**（`attempt=1..6 size=4516546`）⇒ 中间件截断，不是本地问题。

⇒ 改走 **SSH：`git fetch origin main` ＋ `git archive FETCH_HEAD | tar -x`** 到 `mktemp -d`（260 M，**无 `.git`**）。
在这份"远端字节副本"（`FETCH_HEAD=7e94e3b1`）里现场复核：

- `sha256sum` 四件与仓内逐字节同：闸门脚本 `a195434f…`／派生清单 `288ef9d0…`／钉值源 `6551edae…`／p5d6b 交底件 `86ec8f1a…`；
- `LC_ALL=C sha256sum --strict --quiet -c evidence/p5d5_pack_manifest.sha256` ⇒ **零输出 rc=0**（第三方一条命令真校）；
- `OUT=/tmp/p5d6c_fresh_smoke bash tools/ci_js_battery.sh smoke` ⇒ **11 门 rc=0 wall=12 s**，末行
  `CI BATTERY ok tier=smoke gates=11 wall=12s`，且 `repo_clean` 走 `NA`（无 `.git`＝与非 git 口径一致）；
- `diff -rq --exclude=.git <该副本> /tmp/p5b168dev` ⇒ **0 行差异**。

⇒ 与 p5d6 同口径（跑的是远端字节、不含作者本机状态），但**取证通路换了**：今后复述这条账要写
"`git fetch`＋`git archive`"，**不得**再写成"免鉴权下载副本"。
顺带一条 nit（照登不修）：`repo_clean` 的 `NA` 文案还写着"非 git 检出＝免鉴权下载副本"，措辞已过时——
改它＝换 `ci_js_battery.sh` 的 sha＝要新钉值，本批为了让 `full` 的 rc=0 落在当前字节 `a195434f…` 上**故意没动脚本**，
留给下一次合法改脚本时一并修。

## 6. P5d7 提案 YAML 的现状（**未生效**，等维护者点头）

`evidence/p5d7_proposed_ci_workflow.yml`（`fb13a290…`）＝ issue #2 复审 §7 第 4 条要的那条 workflow 全文：
`name: DD2 JS battery`；push／pull_request 路径过滤 `implementations/js/games/doubledragon_js/workshop/**`＋自身；
`workflow_dispatch` 可选 `tier ∈ {smoke,p5d2,p5d3,full}`；`ubuntu-latest`＋`timeout-minutes: 330`；
`actions/checkout@v4`＋`setup-node@v4 node-version: '22.23.2'`；run 步一句
`OUT=/tmp/dd2_js_battery bash tools/ci_js_battery.sh "$TIER"`；`if: always()` 上传 `/tmp/dd2_js_battery/`。

已验三件（都不需要 `.github` 权限）：`yaml.safe_load` 解析过；把 run 步原文抽出来在**远端字节副本**里 `bash -e` 跑
⇒ `rc=0 gates=11 wall=15 s`，产物真的落在 `/tmp/dd2_js_battery`（与 artifact 路径自洽）；期望值全在脚本头部 `EXP_*`，YAML 里没有第二条判据。

**落地只差两行**（越本线写权限，未动）：

```bash
mkdir -p .github/workflows
git mv implementations/js/games/doubledragon_js/workshop/evidence/p5d7_proposed_ci_workflow.yml \
       .github/workflows/dd2-js-battery.yml
```

## 7. 不证明什么

不跑复刻本体，不出任何游戏侧结论；不证明 CI 已绿（`.github/workflows/` 仍无 JS 侧条目，P5d7 提案 YAML 躺在 `evidence/` 等点头）；
对拍只证明**仪器产出的字节可复现**，不证明被测对象正确；`_tests/` 三件仍未覆盖。
