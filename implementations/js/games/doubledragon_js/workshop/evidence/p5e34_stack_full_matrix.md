# P5e34＝叠加档 `full` 的**四格矩阵补齐到三格实测**＝甲档 git 档 `rc=0 gates=61`（★`gates.tsv` 与乙档逐字节同值）＋乙档非 git 档 `rc=0 gates=60`（★差集恰好只有 `repo_clean` 一行）

全部本地读数，非 CI（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次）。★两发都跑在**一次性目录**（clone／`git archive` 导出）＋零落地＋不 push ⇒ **不构成对开项①的批准或执行**，只是把开项①要用的读数取全。

## 1. 矩阵现状（P5e33 末尾照登的"两处未证明"本批各跑成一发）

| 档 | 导出方式 | 结果 | `gates.tsv`（行数＝61） | 来源 |
|---|---|---|---|---|
| 乙 B | `git clone`（有 `.git`） | `rc=0`／**61 ok＋0 na** | `ba041c93b0d65fb0` | 段 270（P5e33） |
| **甲 A** | **`git clone`（有 `.git`）** | **`rc=0`／61 ok＋0 na**（wall 4251 s） | **`ba041c93b0d65fb0`＝与乙档逐字节同值** | **本批** |
| **乙 B** | **`git archive` 导出（无 `.git`）** | **`rc=0`／60 ok＋1 na**（wall 4317 s） | `f317a4c000fefa89`（na 那行＝`repo_clean`） | **本批** |
| 甲 A | `git archive` 导出（无 `.git`） | 未跑 | 推演＝60 ok＋1 na | — |

★**第四格仍是推演**（不遮）：它由本批两条实测**夹住**（甲⇄乙在 git 档逐字节同 ＋ 乙的 git⇄非 git 只差 `repo_clean` 一行），但本批没跑，所以不写成实测。

## 2. 两发的跑法（自变量各只有一个）

| 项 | Phase1＝甲 A | Phase2＝乙 B 非 git |
|---|---|---|
| 根 | `git clone --local`＋`--detach` 到 `/tmp/p5e294/ws_stack_A`（HEAD＝`83450ac0`＝P5e33，`status` 0 行） | `git archive 83450ac0 \| tar -x` 到 `/tmp/p5e294/exp_stack_B`（`has_git=no` 已现证） |
| 工装 | 仓内字节 `tools/proposals/p5e29_stack/land_stack.sh`（`16236084be22ff3d`） | 同（同一段字节） |
| 起批目录 | clone 根（launcher 内部 `cd "$W"`） | 导出根（同上） |
| 落地链 | 7 步全绿：台阶甲中间指纹 ok ⇒ **叠加后电池 `287e11ce3edb906e`**（＝提案实测值）／`EXP_FIELD_AUDIT_N=12`／审计重导入库件 `28fa56c5ddf9d851`／侧车 4 条 strict rc=0／`CONVERGED_BOTH at iter=1`／九子门 9 绿 | 7 步全绿：台阶乙 ⇒ **叠加后电池 `a24beb4af27723ba`**／审计入库件 `13fca7c3adc064df`／同 `CONVERGED_BOTH at iter=1`／九子门 9 绿 |
| 该树 tally | `171/1893/1444/1353`（＝P5e33 tip 名册口径；比段 270 那发的 `170/1892/1443/1352` 各 `+1`＝P5e33 新入仓正文＋侧车 ⇒ 自洽） | 同值 `171/1893/1444/1353` |
| 电池 | `10:53:41Z`→`12:04:32Z`（wall 4251 s）`rc=0`；`cwd_of_launch=…/ws_stack_A/…/workshop` | `12:04:43Z`→`13:16:40Z`（wall 4317 s）`rc=0`；`cwd_of_launch=…/exp_stack_B/…/workshop` |
| runhome | 起手把 `/tmp/p5d{2,3}` 改名 `*.stale_two_*`（同机 full 只能一发 ⇒ 两相**串行**） | 同（第二发另挪一次） |

两发的两枚 full-only 长跑腿读数**逐字同**（同一台机器同一字节 ⇒ 可复现性顺带得一证）＝`translated instrs executed: 132345079 / 132479788 (99.9%)`／`编译 JS 执行的指令≈132345270 解释器(RAM 存根) 134518 编译块 132345270`，两枚都 `buf checks=100000`。

## 3. ★本段真知识＝**开项①的"甲/乙"差别不在门名册里**

- `cmp` 现证：甲档那发的 `gates.tsv` 与乙档那发（段 270）**逐字节同值**（都 `ba041c93b0d65fb0`，61 行＝61 ok＋0 na）⇒ **两案电池字节不同（`287e11ce3edb906e` ⇄ `a24beb4af27723ba`），但 battery 的门名册与每枚门的判定标签完全一致**。
- 真正的差别只出现在**字段审计**（`evidence/p5e26_field_audit.json`，12 枚／186 checks／red=0）：`verdict_counts` 甲＝`BLIND 2／EQUIVALENT 4／HANG 2／CAUGHT 4`；乙＝`BLIND 1／EQUIVALENT 4／HANG 2／CAUGHT 5`；逐枚 diff 12 枚里**只有一枚不同**＝`p5e14_neg_idiom_multispan_nmi.json`（甲＝600 帧 ⇒ `BLIND`；乙＝换 `tape_2p/11000` ⇒ `CAUGHT@firstFailFrame=3043`）。
- ★两档**都**剩 `p5e14_neg_idiom_multispan_busy.json`＝`BLIND` ⇒ 与段 269 的"静态不可达"结论一致（换带子救不了它），也说明**开项⑧与甲/乙的选择正交**。
- ⇒ 给裁决的口径＝**选甲还是选乙，影响的不是 CI 门数（61 枚同值），而是"要不要让 nmi 那枚盲区在审计账里显式变成有牙"**。两案字节的实际差别（本批在两棵落地树里 `diff -rq` 现证）只有两处＝①仪器 `tools/p5e2_game_xcheck_neg.js:110` 的 `expect` 由 `BLIND` 改 `CAUGHT`（仪器字节 `82a4c659c2ddcbd4` ⇄ `0e6a65e894a1c6e0` ⇒ 乙要重钉对应单册台账）；②该枚负对照的入库读数件换成在 `tapes/tape_2p.json` 上跑 11000 帧的那份（`maxFirstFail=3100`／`firstFailFrame=3043`）⇒ **甲＝冻结仪器一字不动，乙＝动一枚被钉仪器字节＋换一枚读数件**；两案的 battery 门名册与 61 枚判定完全一致。

## 4. 本批仓内改动＝只这一枚读数件＋侧车

工装与电池字节一字未动（两发用的都是 P5e33 已在仓的字节）⇒ 本批新增＝`evidence/p5e34_stack_full_matrix.md`＋`.sha256`；固定点 ⇒ `EXP` 四项各 `+1`（见 HANDOFF 段 271 ④）。
