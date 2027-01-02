# P5e35＝叠加四格矩阵的**第四格补齐**＝甲档 A × 非 git `full`＝`rc=0`／61 行＝60 ok＋1 na／`gates.tsv` **逐字节等于乙档非 git 那一发**（★三条预测跑前预登记，三条全兑现）⇒ **`gates.tsv` 只随"导出方式"变，与甲/乙无关**

全部本地读数，**不是 CI**（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次）。跑在一次性目录（`git archive` 导出）＋零落地＋不 push ⇒ **不构成对开项①的批准或执行**。本批仓内**代码零改动**（唯一新增＝本读数件＋侧车）。

## 1. 四格矩阵（本批之后＝四格全实测，无推演格）

| 档 | `git clone`（有 `.git`） | `git archive` 导出（无 `.git`） |
|---|---|---|
| 甲 A | `rc=0`／61 行＝**61 ok＋0 na**，`ba041c93b0d65fb0`（段 271） | **`rc=0`／61 行＝60 ok＋1 na，`f317a4c000fefa89`（本批）** |
| 乙 B | `rc=0`／61 行＝61 ok＋0 na，`ba041c93b0d65fb0`（段 270） | `rc=0`／61 行＝60 ok＋1 na，`f317a4c000fefa89`（段 271） |

⇒ 竖着看＝**同一导出方式下甲⇄乙逐字节同值**（`cmp` 现证，两案电池字节不同 `287e11ce3edb906e` ⇄ `a24beb4af27723ba`）；横着看＝**同一档下 git⇄非 git 只差 `repo_clean` 一行**。四格合起来＝`gates.tsv` 的唯一自变量是"导出方式"。

## 2. ★预登记账（写于跑前，跑后不改）＝三条全兑现

预登记件＝`/tmp/p5e295/PREDICTION_p3.md`（mtime 13:33Z；那发 full 在跑，14:35:41Z 才收账）。

| 预测 | 内容 | 实测 |
|---|---|---|
| P1 | `rc=0` | **兑现**（`p3_A_nongit.rc=0`；`CI BATTERY ok tier=full gates=60 wall=4200s`） |
| P2 | 61 行＝60 ok＋1 na，唯一非 ok 行＝`na repo_clean` | **兑现**（`lines=61 ok=60 na=1`；`NONOK: na repo_clean`） |
| **P3** | `gates.tsv` sha16 ＝ `f317a4c000fefa89`＝乙×非 git 那一发 | **兑现**（`cmp` 无输出＝逐字节同） |

⇒ 段 271 写下的那条"若 P3 兑现才可写的结论"现在可以写了：**门名册读不到甲/乙之差**（甲/乙的差只在两处＝被钉仪器 `p5e2_game_xcheck_neg.js:110` 的 `expect` ＋ 字段审计读数件，见段 271 ④）。

## 3. 跑法（自变量＝导出方式，其余与前两发同）

| 项 | 值 |
|---|---|
| 基线 commit | tip `0098da3a396301cb6ddc6d7b7f413fcac7cbdd28`（＝P5e34，`git status` 0 行） |
| 根 | `git archive $SHA \| tar -x` ⇒ `/tmp/p5e295/exp_stack_A`（`has_git=no` 现证） |
| 工装 | **仓内字节** `tools/proposals/p5e29_stack/land_stack.sh`（`16236084be22ff3d`，未动）＋`A full` |
| 驱动 | `/tmp/p5e294/driver_p3.sh`（13:25:31Z 起手）；日志 `/tmp/p5e295/{driver_p3.log,land_stack_A_nongit/**}` |
| runhome | 起手把 `/tmp/p5d{2,3}` 改名 `*.stale_p3_20270102T132531Z`（full 档前提） |
| 起批目录 | `cwd_of_launch=/tmp/p5e295/exp_stack_A/…/workshop`（＝段 269 那枚加固读数，一眼可见） |

## 4. 读数账

- **落地链 7 步全绿**＝基线三件先核（电池 `f2989a0394feb82f`／仪器 `82a4c659c2ddcbd4`／README 398 行）⇒ 台阶甲 ⇒ **叠加后电池 `287e11ce3edb906e`**（＝提案实测值，逐字节同）／命令位置字面 `\n`＝0 处／`EXP_FIELD_AUDIT_N=12`／审计同批重导入库件 `28fa56c5ddf9d851`＋侧车 4 条 strict rc=0／`CONVERGED_BOTH at iter=1`／九子门 `gates=9 rc=0`。
- 该树固定点 tally＝`LEDGERS 172 ENTRIES 1894 MATCH 1445 MISMATCH 20 MISS_ABS 202 MISS_UNC 227 OUTSIDE 0 AMBIG 176 DECL 108 MANIFEST 1354 CONFLICTS 11` ＝**仓内 tip 的 `171/1886/1437/1346` 各 `+1/+8/+8/+8`**，与段 271 那发（`171/1893/1444/1353` vs 当时仓内 `170/1885/1436/1345`）**同一偏移** ⇒ 叠加名册的随动量与前批自洽（不是本批新现象）。
- **电池**＝`13:25:41Z`→`14:35:41Z`（wall **4200 s**）⇒ `rc=0`／`CI BATTERY ok tier=full gates=60 wall=4200s node=v22.23.2`（★这里 `gates=60` ＝电池只数 ok 名册；`gates.tsv` 仍 61 行＝60 ok＋1 na，两个口径今后一并照登）。
- **两枚 full-only 长跑腿读数与前两发逐字同**＝`translated instrs executed: 132345079 / 132479788 (99.9%)`；`compiled 编译 JS≈132345270／解释器(RAM 存根) 134518／编译块 132345270`；两者 `buf checks=100000` ⇒ 同字节可复现性再得一证（三发之间只有墙钟不同：4251/4317/4200 s）。
- **甲/乙之差在名册之外的正面证人**＝本发（甲）落出的审计入库件 `28fa56c5ddf9d851` 与段 271 Phase1（甲×git）**逐字节同**，其 `verdict_counts`＝`BLIND 2／EQUIVALENT 4／HANG 2／CAUGHT 4`（乙是 `BLIND 1／…／CAUGHT 5`）⇒ 审计账随甲/乙变、`gates.tsv` 不变，两件事同时成立。

## 5. 由此得到的口径与仍未证明清单

- **可以写**＝叠加四格的门名册/门数读数已全部实测；开项①（甲⇄乙）**不改变 CI 门数与逐门判定**，只改变"仪器一枚 expect ＋ 一枚读数件 ＋ 字段审计账里那一枚 verdict"。
- **仍不可以写**＝①这些仍是**本地一次性目录**读数，不是 Actions（本线无权动 `.github/**`）；②叠加字节**尚未入仓落地**（开项①/⑥未批 ⇒ 落地铁律未执行）；③甲/乙**仍未被选择**，本批的四格矩阵不构成选择，也不该被读成选择。
- 顺带（只读复核，审核方 P5e25 审核第 3 节两条）＝`land.sh` 日志名已是 `land_${MODE}.$TIER.log`／`land_${MODE}.verify.log`（`grep` 现证，A/B 不再互覆）；kit／补丁／读数工装已在仓内受版本控制路径 `tools/proposals/**`，`pins.sha256` **42 行** `--strict --quiet -c` rc=0（★必须在 workshop 根跑）。

## 6. 收尾账

- 仓内改动＝本件＋侧车 `p5e35_stack_full_cell4.md.sha256`（先 `git add` 再跑固定点）；固定点 `CONVERGED_BOTH at iter=1`，`EXP` 四项 `171/1886/1437/1346`→`172/1887/1438/1347`（正文＋侧车各 `+1`），第二遍 `REPIN_EXP done changed=0 of 4`；`tools/p5d8_verify.sh` 的 diff **只有那 4 项**；九子门 `gates=9 rc=0`。
- 本批**没碰** `tools/proposals/**` ⇒ `pins.sha256` 仍 42 行 rc=0；冻结件逐枚同值＝电池 `f2989a0394feb82f`／差分仪 `eacae86f0c727079`／仪器 `82a4c659c2ddcbd4`／`workshop/README.md` **398 行**；暂存区白名单外＝0。
- issue #2 现读两次＝`13:31:00Z`（core 档）与 `14:44:xxZ`（★search 档＝本机 core 配额 `60/60` 用尽、`reset≈15:18Z` ⇒ 改用 `search/issues` 读，同口径）都是 `open／comments=5／updated_at=2027-01-02T01:32:48Z` ⇒ **零新增审核意见**；`#1 comments=7` 同值；本线**仍未发言**（开项⑤未批）。
- Actions 现读（`13:35Z`，core 配额尚可用时）＝工作流**仅** `pages.yml`／`rust.yml` 两枚；tip `0098da3a`＝Pages #1548 `success`、`Rust core` #687 `in_progress`（13:22:12Z 起跑）⇒ 名册里没有 JS battery ⇒ **Actions 里 JS battery 仍 0 次**（★`14:44Z` 之后本机 core 配额用尽 ⇒ `#687` 的终态本批不引，留下批现读）。
