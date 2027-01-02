# P5e33＝**修好起批目录之后**叠加乙档 `full` 的第一发＝**绿的**（`rc=0`／`gates=61`＝61 ok＋0 na）＝段 269 推演的"缺的 7 名"逐名兑现

全部本地读数，非 CI（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次）。★本件口径＝**叠加乙档 `full` 的 git 档**（clone 根 ⇒ `repo_clean` 兑现成 ok；oracle jsnes 在盘 ⇒ 名册无 NA）；★**非 git 档那一发（推演 60 名）仍未跑**。

## 1. 这发怎么跑的（工装＝仓内字节，零 cp／零 plant／零仓内改动／不 push ⇒ 不构成对开项①的批准）

| 项 | 值 |
|---|---|
| 根 | `git clone --local` 出的一次性检出 `/tmp/p5e293/ws_stack_B`（HEAD＝`fd79b695`＝P5e32，`status` 0 行） |
| 工装 | 仓内 `tools/proposals/p5e29_stack/land_stack.sh <root> B full`（**修法后**字节 `16236084be22ff3d`＝段 269 ②那三处） |
| 驱动器／日志 | `/tmp/p5e293/driver_stack.sh B`／`/tmp/p5e293/{driver_stack.log,land_stack_B/**}`；起批目录＝clone 根（与红的那发**同一跑法**，差别只有工装字节） |
| runhome | 起跑前把上批遗留的 `/tmp/p5d{2,3}` 改名 `*.stale_stack_20270102T093631Z`（full 档要求两者不存在或为空） |
| 落地链 7 步 | 基线三件先核（电池 `f2989a0394feb82f`／仪器 `82a4c659c2ddcbd4`／README 398 行）＋补丁字节 `07=d72014b8d348e084`／`08=94a55477ded69211` ⇒ 台阶乙 `a0c9056ec0182d7d` ⇒ **叠加后电池 `a24beb4af27723ba`**／仪器 `0e6a65e894a1c6e0`／`EXP_FIELD_AUDIT_N=12`；字段审计重导 rc=0（入库件 `13fca7c3adc064df`）＋侧车重钉 4 条 strict rc=0＋`CONVERGED_BOTH at iter=1`＋九子门 `gates=9 rc=0` |
| 落地期 tally | `170/1892/1443/1352`＝叠加名册 12 枚的口径；与红的那发的 `168/1890/1441/1350` **差 `+2/+2/+2/+2`**＝本批 P5e32 新入仓的两枚证据正文各带一枚侧车 ⇒ 两发互相自洽 |
| 电池 | `09:36:42Z`→`10:47:58Z`（wall **4276 s**）⇒ **`rc=0`**；`tail=[CI BATTERY ok tier=full gates=61 wall=4276s]`；`cwd_of_launch=…/implementations/js/games/doubledragon_js/workshop`（★段 269 加的那枚可读性加固在此生效）；`gates.tsv` **61 行＝61 ok＋0 na**，`sha16=ba041c93b0d65fb0` |

## 2. 三把尺子的逐行对账（`diff <(sort 旧) <(sort 新)`）

| 参照 | 旧行数 | 仅旧有 | 仅新有 | 结论 |
|---|---|---|---|---|
| 八枚腿甲 git 档 full（`3fd34e85e84aa74e`） | 58 | **0** | **3**＝`p5e26_field_audit`／`_selftest`／`_evidence` | `58+3=61` ⇒ 叠加名册⊇八枚腿名册，多出的正是三道门独有的那三枚 |
| 三道门 git 档 full（`b32528dcba3f302a`） | 45 | **0** | **16**＝八枚腿 8×2（`game_xcheck_neg_*` 与其 `_verdict`） | `45+16=61` ⇒ "叠加名册＝两案名册之并"再得一证（与段 269 ②的 (b) 同向） |
| 红的那发（`2f9fa20a7c511387`） | 54 | **0** | **7**＝`game_xcheck_long_translated`／`_compiled`＋`p5e26_field_audit`×3＋`na_roster`＋`repo_clean` | `54+7=61` ⇒ 段 269 列的"缺的 7 名"**逐名兑现**，没有第 8 名，也没有新缺名 |

⇒ 段 269 ②写下的期望（"修好之后那一发＝61 枚 ok／61 行，且每名都已在两案单档 full 里绿过；若还缺名就是新缺陷"）**成立**：三把尺子都指回 61，且红的那发的 54 枚是新名册的真子集。

## 3. 两枚 full-only 长跑差分腿（＝上一发的直接受害者）本发读数

- `game_xcheck_long_translated`＝`MACHINE XCHECK PASS (… buf checks=100000)`；`translated instrs executed: 132345079 / 132479788 (99.9%)`
- `game_xcheck_long_compiled`＝`MACHINE XCHECK PASS (… buf checks=100000)`；`编译 JS 执行的指令≈132345270 解释器(RAM 存根) 134518 编译块 132345270`
- 起跑行照登＝`long xcheck legs launched in background: translated:1750438 compiled:1750439`（两枚都在**末尾**收账 ⇒ 上一发的红正是这样攒到最后才浮出来）

## 4. 本批只动 HANDOFF（零仓内代码改动）

修法字节＝P5e32 已入仓的 `16236084be22ff3d`（`tools/proposals/pins.sha256` 已同批重钉）⇒ 本发是对**那枚已入仓字节**的验收，不需要再动工装；本件正文＋侧车＝本批唯一的仓内新增（`evidence/p5e33_stack_full_green.md{,.sha256}`）。

## 5. 尚未证明的（照登，不遮）

- 叠加**甲档**（`A`）的 full 未跑（甲比乙多一枚 `BLIND` ⇒ 名册同 61 枚，判据不同）；叠加**非 git 档** full 未跑（推演 60＝少 `repo_clean` 一枚）。
- 全部读数＝本地一次性 clone；`.github/**` 未动 ⇒ **不是** GitHub Actions 证据。
