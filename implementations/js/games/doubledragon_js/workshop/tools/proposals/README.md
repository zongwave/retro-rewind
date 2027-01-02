# `tools/proposals/`＝待批准的提案实物（本目录**一字未落地**到 workshop 主字节）

## 0. 一句话
这里放的是**"批准即用"的提案 kit**：补丁、一键落地脚本、读数件、现值钉重钉脚本、固定点工装。
本目录里的东西**没有一件对 workshop 主字节生效**——`tools/ci_js_battery.sh` 仍是冻结字节
`f2989a0394feb82f…`、`tools/p5e2_game_xcheck_neg.js` 仍是 `82a4c659c2dd…`、`README.md` 仍是 398 行。
落地动作＝维护者批准后由 `land*.sh` 在**导出的副本**上执行，不在本检出上跑。
★两枚 `land*.sh` 自 P5e28 起**自带前提**（基线指纹／`--fuzz=0`／落地后指纹／固定点收敛／九子门／电池 rc／full 档 runhome），
不满足前提的根会被**拒绝落地**（`exit 1`）而不是靠 fuzz 半落——判据与负对照见 §4／§4.1。
★P5e29 起**两案叠加**也有一条命令（`p5e29_stack/land_stack.sh <root> <A|B> <tier>`：先落八枚腿再接三道门），但**叠加不是拼补丁**，两处实测冲突见 §5.1。

## 1. 为什么从 `/tmp` 搬进仓（不是自我表现，是被点名的缺陷）
issue #2 的 P5e25 审核（2027-01-02T01:32:48Z）第 4 节原文要求：
> 修正 kit 日志覆盖问题，并将 kit/补丁/读数件放入可审查、可复现的仓库路径；不要只依赖共享 `/tmp`。

同批第 1 节还指出"kit 位于提交者的本地 `/tmp`，本次两个 Git commit 没有提交 kit 本身"。
本目录连同本批 commit 就是这一条的交账：kit、五＋一枚补丁、八枚（×两档）读数件、
以及此前**只活在作者机上**的自检单生成器 `tools/p5d8c_build_selfsum.py`（`evidence/p5d8_ledger_audit_checksums.txt`
那 12 件自校验单的派生工具——以前第三方拿到清单却拿不到派生器）全部进仓，
脚本正文里**没有一处写死作者批次目录**：`grep -rn /tmp tools/proposals --include=*.sh --include=*.py | grep -v '^[^:]*:[0-9]*:[[:space:]]*#'`
只剩 4 行 `${TMPDIR:-/tmp}` 的 `mktemp` 缺省（可移植写法）；`grep -rn "/tmp/p5e" tools/proposals/` 命中的全是注释，
以及 `kit_README.md`（段 261 那枚 `/tmp` kit 自带 README 的**原文照登底本**，顶部已加 4 行说明指路本文件）里那句旧用法行。
★P5e28 补完牙之后**仍是这 4 行**：新增的 full 档 runhome 前提**不写死** runhome，路径从被落地的电池字节里现读（`sed -n 's/^D2=//p'`）。

## 2. 目录与各自的批准门槛
| 提案 | 内容 | 是否动冻结件 | 一键 | 实测（逐档，全部本地） |
|---|---|---|---|---|
| `p5e25_8legs/` (甲) | 八枚 P5e14 形状腿全用现带子＋电池名册随动＋README 提案段 | **不动** | `bash p5e25_8legs/land.sh <WORKSHOP_ROOT> A <none\|smoke\|full>` | 段 264 仓内字节 git 档 `smoke rc=0 gates=27`；P5e28 补牙版非 git 档 `smoke rc=0 gates=26`（§4.1 T1b）；full（非 git 档）`rc=0`／`gates=57`／`wall=4215s`（`03:08:33Z`→`04:18:55Z`，`JOBS=8`；`gates.tsv` 58 行＝**57 ok＋1 na**，na 只有 `repo_clean`；八枚腿的 16 道门全 ok；`na_roster` 自证三元组 `tier=full／git=0／oracle=1`；`/tmp/p5e271/land_A_full`） |
| `p5e25_8legs/` (乙) | 同上，但 `idiom-multispan-nmi` 一枚换 `tape_2p` | **动** `p5e2_game_xcheck_neg.js:110` 的 expect | `bash p5e25_8legs/land.sh <WORKSHOP_ROOT> B <none\|smoke\|full>` | 段 264 仓内字节 git 档 `smoke rc=0 gates=27`（与甲同门数，两档 `gates.tsv` 逐字节同值）；full（非 git 档）`rc=0`／`gates=57`／`wall=4313s`（`04:18:56Z`→`05:30:55Z`，`JOBS=8`；`gates.tsv` 与甲档**逐字节同值** `0cb440d5f6dc336a`，58 行＝57 ok＋1 na；`/tmp/p5e271/land_B_full`） |
| `p5e29_stack/` （甲＋三道门／乙＋三道门） | **叠加**＝先落八枚腿（甲或乙）再接三道字段审计门；带两枚**按落后台阶字节重生成**的补丁（钉值 `EXP_FIELD_AUDIT_N` 随叠加改为 12） | 甲＋三道门＝**动**电池；乙＋三道门＝**动**电池＋仪器 | `bash p5e29_stack/land_stack.sh <WORKSHOP_ROOT> <A\|B> <none\|smoke\|full>` | ★实物自证＝**甲/乙两档 smoke 都实测**（新鲜非 git 导出树，各 `rc=0`／`gates=29`／`STACK_DONE ok … field_audit_n=12 battery_rc=0`；甲 `wall=63s` 见 `/tmp/p5e275/logS3G`，乙 `wall=66s` 见 `../../evidence/p5e30_stack_ab.md` §1）＋两档 `gates.tsv` **逐字节同值** `df41fad483a0c53a`；负对照见 §5.2（含乙档那侧的 S1c）。**叠加 full 未跑**（同机 full 只能一发）⇒ 叠加 full 的 `60/61` 是**推演**不是实测 |
| `p5e26_gate_proposal/` | 把段 263 那件只读审计器（负对照读数件的**字段语义级**对账）接成电池里常驻的三道门 | **动** `tools/ci_js_battery.sh` | `bash p5e26_gate_proposal/land_gate.sh <WORKSHOP_ROOT> <none\|smoke\|full>` | 仓内字节 git 档 `smoke rc=0 gates=30`（段 264 ⑥(3)＝该档首次 git 档实测）；P5e28 补牙版非 git 档 `smoke rc=0 gates=29`（§4.1 T5c）；full（非 git 档）`rc=0 gates=44 wall=4014s`（段 264 ⑫） |

口径边界（照登，不许混引）：
- **门数账分 git 档**：导出树没有 `.git` ⇒ `repo_clean` 记 `NA`（不计 PASS，符合审核方第 6 条）⇒ 同一字节 git 档比非 git 档多 1 枚（`26/27`、`29/30`、`44/45`）。
- **甲／乙两档的 `gates.tsv` 逐字节同值**（`0049ab5b7951740a`，且与**未落地 tip** 同值）⇒ 八枚腿**不新增门名册枚数**，批准动作只剩选档。
- ★**八枚腿全部是 full-only**（补丁 01 的整段腿在 `if [ "$TIER" = full ]` 里；补丁头注释"smoke 一字不动"）：smoke 档 `game_xcheck_neg_json_pins` 的产物侧只有原有 4 枚，八枚腿的 8×2＝16 道门（腿＋verdict）根本不入 smoke 名册 ⇒ **smoke 不逐字节复比那 8 枚新读数件**，钉住它们字节的是 `evidence/p5d8_current.sha256`（九子门 strict 真校）＋本目录 `pins.sha256`。⇒ **full 档读数（见上表）才是八枚腿的完整证据**，这也是本批在导出副本上补跑甲/乙两发 full 的原因（甲档实测 `gates.tsv` 58 行＝57 ok＋1 na ⇒ 未落地 full 41 → 落地后 57＝**＋16**）。八枚里两枚是 HANG 慢腿（`ms_left`／`sg_left`，负腿撞满 60 s 时限＝判据本身），六枚快腿 8–13 s。
- ★**叠加档的门数账口径**：电池末行的 `gates=` 只数**本场真跑且 ok 的门**，`NA` 不计（⇒ 同一字节 git 档比非 git 档多 1 枚）；
  `gates.tsv` 行数＝门名册行数（含 NA）≠ `gates=` 读数（叠加 smoke 实测 `gates=29` 对应 `gates.tsv` 30 行）。
  叠加推演＝冻结 `41/42` ＋八枚腿 `16`（只进 full）＋三道门 `3`（不分档）⇒ smoke `29/30`、full `60/61`（非 git／git）；
  其中**只有叠加 smoke 是实测**，full 待批准后那一发。
- ★**表内读数分旧字节／新字节两本账**：段 262 的 `gates=26`、段 263 的 `gates=29` 是旧 `/tmp` 版字节跑的；段 264 是"仓内字节"；本批 P5e28 又改了 `land*.sh` 正文（只动工装，不动补丁与读数件）⇒ 新字节的复跑＝§4.1 与上表，**不许与旧读数混引**。

## 3. 为什么放这里不会被闸门误伤（四条隔离口径，逐条实测）
1. 电池门 `game_xcheck_neg_json_pins` 的 glob `p5e*_neg_*.json` 只作用在**两层平铺目录** `$OUT` 与 `evidence/`
   ⇒ 本目录里那 16 枚 `p5e14_neg_idiom_*.json` 不进名册，`EXP_NEG_JSON_N` 仍 4。
2. `tools/p5d5_pack.js` 的覆盖账只吃 `evidence/*_checksums.txt` 里指向 `/tmp` 的 `run:`/`probe:`/`input:`/`leg:` 行
   ⇒ 本目录新增件不动 `EXP_PACK_ARCHIVED=66`／`EXP_PACK_LOST=168`。
3. 门 1 `tools_syntax` 只 `node --check tools/*.js`（不递归）⇒ 本目录无 `.js`，件数不变。
4. 台账普查 `tools/p5d8_ledger_audit.js` 是**全 workshop 递归**、按 basename `/checksum|sha256/i` 收
   ⇒ 本目录的 `pins.sha256` 与两枚 `files*/MANIFEST.sha256` 会进普查（这是故意的：提案件字节进受审计的现钉清单，
   第三方可 `sha256sum --strict --quiet -c` 整体真校）。为此：
   - 所有条目一律用**能被解析的路径**（`pins.sha256` 用 workshop 根相对路径；`MANIFEST.sha256` 用与台账同目录的裸名）
     ⇒ 全部判 `match`，不落 `missing_uncommitted`；
   - 段 261 版里那枚 `p5e14_neg_legs.sha256` **不入仓**：它钉的是 `evidence/…` 路径，未落地时解析不到＝会被记成
     `missing_uncommitted` ⇒ 动到七项**不许改**的 `EXP_*` 之一。改为落地时由 `land.sh` 从 json **现算派生**（更不容易分家）。

## 4. 入仓版相对段 261／263 `/tmp` 版的差异，以及 P5e28 补的牙
### 4.0 段 264 入仓时的四处随动（审核方点名或本线实踩）
- `p5e25_8legs/land.sh`：①日志名按模式区分 `land_${MODE}.$TIER.log`／`land_${MODE}.verify.log`／
  `land_${MODE}.literal_bs_n.txt`（**审核方点名的覆盖缺陷**）；②`K` ＝脚本自身目录；
  ③sidecar 台账现算派生（§3 第 4 条）；④`MANIFEST.sha256` 随之只钉 8 枚 json。
- `p5e25_8legs/fp.sh`：自检单生成器改指 `tools/p5d8c_build_selfsum.py`；固定点目录 `mktemp`；
  删掉旧版里一段永远为假的死 `eval`。
- `p5e25_8legs/land_b.sh`：**不入仓**（被 `land.sh <root> B` 完全取代，留着只会重复同一个日志覆盖缺陷）。
- `p5e26_gate_proposal/{land_gate.sh,fp_exp.sh}`：kit 根自定位、固定点与日志落 `${TMPDIR}` 下带档名的目录、
  生成器改指仓内工装。
- `tools/p5d8c_build_selfsum.py`：新增入仓；缺省 `WS` 由写死的作者机路径改成脚本自身位置的上一级；
  `ITEMS` 仍 12 件（不加钉本件——`evidence/p5d8_ledger_audit.md:193` 写死了"12 件"口径，动它＝改判据）。

### 4.1 ★P5e28 给两枚一键脚本补的牙（缘起＝本线自审，不是被点名）
**缺陷**＝段 264 入仓的那版 `land.sh`：STEP3-4 固定点没收敛、STEP5 九子门红、STEP6 电池 `rc≠0`——**都只打进日志**，
最后照样打印 `LAND_DONE` 并以 rc=0 退出；而且没有"落地前提"，补丁可以在偏离基线的根上靠 fuzz 半落。
**实证**＝§4.2 的 **T6**（旧版 in-repo kit ＋故意放坏的电池 ⇒ `smoke rc=1` 之后仍 `LAND_DONE`、总 rc=0）。
"批准即用"该有的牙＝任何一步红都必须让脚本红。本批补：

`p5e25_8legs/land.sh`（⑤–⑨ 为本批新增）
- ⑤ **STEP0 落地前提＝基线指纹**：`EXP_PRE_BATTERY=f2989a0394feb82f`／`EXP_PRE_INSTR=82a4c659c2ddcbd4`／`EXP_PRE_README=398`；
  不符 ⇒ `BASELINE_MISMATCH`＋`exit 1`（**拒绝落地**，而不是让补丁靠 fuzz 半落）。
- ⑥ **补丁一律 `-p0 --fuzz=0`**：上下文漂了就红，不接受"差一行也给你打上"。
- ⑦ **落地后指纹**：甲 `battery=3bc6a779c603b3ab`／`instr=82a4c659c2ddcbd4`，乙 `battery=a0c9056ec0182d7d`／`instr=0e6a65e894a1c6e0`
  ⇒ 补丁落出的字节必须与提案实测逐字节同（不同 ⇒ `POST_MISMATCH`＋`exit 1`；改补丁必须同步改这里的常量并记账）。
- ⑧ **固定点必须收敛**：迭代到 `tools/p5d8_verify.sh` 字节不再变才认（`CONV=1` 标志；4 轮内不收敛 ⇒ `exit 1`）。
  ★顺带记一枚工具坑＝**bash 的 `for` 里 `break` 会落到 `done` 之后的语句**，"未收敛"分支不能用"循环末尾判定"，必须用标志位。
- ⑨ **九子门 rc≠0 ⇒ `exit 1`**；**电池 rc≠0 ⇒ 写 `land_${MODE}.$TIER.rc` 并 `exit 1`**；只有全绿才打印
  `LAND_DONE ok … battery_rc=0`（旧的无脑 `LAND_DONE` 消失）。
- ⑩ **读数件与 sidecar**：来源与落仓两侧都 `sha256sum --strict --quiet -c`；落仓枚数须 **8**（引号 glob）才允许派生
  `evidence/p5e14_neg_legs.sha256`，派生后立即自校验；`BAD_MODE` 在动手前失败。
- ⑪ **full 档 runhome 前提**：`D2`／`D3` 从**被落地的电池字节里现读**（本脚本不写死 runhome），非空 ⇒
  `RUNHOME_NOT_CLEAN`＋`exit 1`（否则整发 full 跑到 `p5d2_clean_home` 才红＝白耗一小时，段 264 ⑧ 实踩过两发）；
  解析不到 `D2=` 行 ⇒ `RUNHOME_UNPARSED` 同样拒绝（失败即关闭）。**本脚本不替你搬走别人的 runhome。**

`p5e26_gate_proposal/land_gate.sh`（同一族）
- STEP0 基线前提（`f2989a0394feb82f`）／补丁 `-p0 --fuzz=0`／落地后指纹 `EXP_POST_BATTERY=3943525d329daaa5`／
  `BAD_TIER` 早失败／full 档 runhome 前提（同上，现读）／去掉重复日志行。

### 4.2 补牙的负对照账（全部本地实测，`WORKSHOP_ROOT` ＝ `git archive` 导出副本）
| 号 | 场景 | 期望 | 实测 |
|---|---|---|---|
| T6 | **旧** in-repo 版 `land.sh A smoke` ＋故意放坏的电池（`tools/zz_broken_syntax.js`） | 缺陷坐实 | `rc=0` 且照样打印 `LAND_DONE`（电池日志里 `smoke rc=1`）⇒ **旧版无牙** |
| T1b | 补牙版 `land.sh A smoke`／新鲜导出 | 绿 | `rc=0`／`gates=26`（非 git 档）／`LAND_DONE ok … battery_rc=0` |
| T2 | 补牙版在**已落过提案**的根上再落一次 | 拒绝 | `rc=1` `BASELINE_MISMATCH got=3bc6a779c603b3ab`（＝⑤的牙） |
| T3 | 坏补丁（`/tmp/p5e272/kitbad`：patch01 改一字） | 拒绝 | `rc=1` `POST_MISMATCH battery got=9778f4cdd22db6c4 want=3bc6a779c603b3ab`（＝⑥⑦的牙） |
| T4b | 落地树里删掉被台账钉着的 `evidence/p5e2_neg_compiled.json` | 红在九子门 | `rc=1` `FAIL verify rc=1`（`missing_uncommitted 228≠227`）＝⑨第一半的牙 |
| T4c | 落地树里加一枚坏 `.js`（不进普查 ⇒ 九子门仍绿，只有电池会红） | 红在电池 | `rc=1` `FAIL battery rc=1`（`tools_syntax js_files=373 fail=1`）且**无 `LAND_DONE`**＝⑨第二半的牙 |
| T4 | 删 `tapes/tape_play_l8.json` 后跑 `smoke` | 想红在电池 | **`rc=0`＝无效负对照**：smoke 档不读这枚带子（只有 full 的长跑腿用它）⇒ 不是工装没牙，是**选错了素材**；记成 §2 第 3 条那条覆盖面边界的第二个证据 |
| T5b | gate kit 补牙版在已落过的根上再落 | 拒绝 | `rc=1` `BASELINE_MISMATCH got=3943525d329daaa5` |
| T5c | gate kit 绿跑 `smoke`（**中间字节**＝⑨ runhome 前提加入之前） | 绿 | `rc=0`／`gates=29`（非 git 档）／`LAND_GATE_DONE ok` |
| T7 | 八枚腿**最终字节**绿跑 `A smoke`／新鲜导出（`/tmp/p5e273/wsT7`） | 绿 | `rc=0`／`gates=26 wall=64s`（非 git 档）／`LAND_DONE ok mode=A tier=smoke battery_rc=0`；九子门先行 `gates=9 rc=0`、固定点 `CONVERGED_BOTH at iter=3`、落地后指纹 `battery=3bc6a779c603b3ab`（`/tmp/p5e273/{T7.land.log,T7.rc}`） |
| T8 | 补牙版 `land.sh A full`／runhome 非空（上一发 full 留在 `/tmp/p5d2` 的残留） | 拒绝，且**不起跑** | `rc=1`／`RUNHOME_NOT_CLEAN D2=/tmp/p5d2（3 项）`／日志**没有 STEP6 行**＝电池未起跑；素材＝乙档 full 留下的 runhome 残留（`/tmp/p5e273/{T8.land.log,T8.rc}`）；⑨ 的三态＋`RUNHOME_UNPARSED` 另用独立探针 `/tmp/p5e273/rh_probe.sh` 逐一验过 |
| T11 | gate kit **最终字节**绿跑 `smoke`／新鲜导出（`/tmp/p5e273/wsT11`） | 绿 | `rc=0`／`gates=29 wall=66s`（非 git 档）／九子门 `gates=9 rc=0`／`LAND_GATE_DONE ok`（`/tmp/p5e273/{T11.land.log,T11.rc}`） |
| T9 | `land.sh <root> **C** smoke`（模式写错） | 动手前就失败 | `rc=1` `BAD_MODE C（须 A 或 B）`，日志**只有 1 行**＝没有副作用 |
| T10 | `land_gate.sh <root> **zzz**`（档名写错） | 动手前就失败 | `rc=1` `BAD_TIER zzz（须 none\|smoke\|full）` |

> ★**版本口径**＝T2／T3／T4b／T4c／T5b／T5c／T1b 跑在 ⑨（full 档 runhome 前提）加入**之前**的字节上——⑨ 只在 `tier=full` 分支生效，不改这些路径的判定 ⇒ 它们的结论不变；最终字节另以 **T7**（八枚腿）／**T11**（三道门）／**T8**（full 档 runhome）／**T9·T10**（早失败）四发补账。

## 5. 纪律
- 本目录只是"提案＋实物"。**任何一档落地都需要维护者先批准**（甲＝只需选档；乙与 p5e26 三道门＝要动冻结件）。
  批准前不要在任何 workshop 根上跑 `land*.sh`——它们会改 workshop/** 字节，包括 `evidence/` 的六件普查产物。
- ★**两案叠加＝`p5e29_stack/land_stack.sh`（P5e29 起有实物，不再只是口径）**。旧口径"按新基线重新生成补丁"只说对了前一半：叠加实际有**两处**冲突（§5.1），第二处是**判据常量**——补丁重生成完也不代表能跑绿。
  方向也只剩一个：`8legs → gate`（反向要先动冻结件再落腿，第二案的腿名册与钉台账会绕回去 ⇒ 本 kit 不做；两案各自的单档 `land*.sh` 仍会在对方的根上 `BASELINE_MISMATCH` **拒绝**，不是硬打）。

### 5.1 两案叠加的两处实测冲突（这就是"叠加不是拼补丁"）
| # | 冲突 | 实测 |
|---|---|---|
| 1 | **补丁上下文**＝01/03/04 与 06 都按冻结字节 `f2989a0394feb82f` 生成 | 先落甲案，再把官方 `06_…gate.patch` 用 `-p0 --fuzz=0` 打上去 ⇒ `Hunk #1 FAILED at 20` ／ `#2 FAILED at 102`（`#3/#4` 靠 offset 80 落上）／留 `tools/ci_js_battery.sh.rej`／半落成 `f2260774e0908f64`；★而 `bash -n` **仍通过** ⇒ 不查 `patch` 的 rc 就是**静默半落** |
| 2 | **判据常量**＝06 里 `EXP_FIELD_AUDIT_N=4` 是**单档 gate** 的名册枚数；八枚腿一落，`evidence/` 的 `p5e*_neg_*.json` 变 **12** 枚 | 把 06 用 `--fuzz=9` 整落到已落甲案的树上（`bash -n` 通过、也确实接上了三道门）再跑 smoke ⇒ `RED (跨枚) X2_expect_n 名册 12 枚 ⇔ 钉值 --expect-n=4`，连带 `p5e26_field_audit_evidence` 红（入库件 `evidence/p5e26_field_audit.json` 是按 4 枚导的）⇒ **光重生成补丁不够，钉值与入库件都得跟着改** |

⇒ 本 kit 的处理＝补丁按"先落甲/先落乙之后的字节"重生成**且把钉值改为 12**（`07_gate_on_A.patch`：`3bc6a779c603b3ab`→`287e11ce3edb906e`；`08_gate_on_B.patch`：`a0c9056ec0182d7d`→`a24beb4af27723ba`）；`land_stack.sh` STEP4 **同批重导** `evidence/p5e26_field_audit.json` 并重钉它的 sidecar（条数须 4，`--strict` 真校）。与单档 gate 的增量逐行比＝新增 23 行里 **22 行逐字节同**，唯一差异就是那枚钉值 4→12 ⇒ 三道门的语义在叠加档里一字未改。
★两档的审计入库件**字节不同且两份都已实测**（甲：`28fa56c5ddf9d851` — `CAUGHT=4,BLIND=2,EQUIVALENT=4,HANG=2`；乙：`13fca7c3adc064df` — `CAUGHT=5,BLIND=1,EQUIVALENT=4,HANG=2`，`checks_total` 两档均 186／`red=0`）⇐ 唯一 route 级差异＝`idiom-multispan-nmi` 甲 `BLIND`（600 帧，无分歧）／乙 `CAUGHT`（11000 帧，`firstFailFrame=3043`） ⇐ 乙独有的 `03_battery_ms_nmi_tape2p.patch`＋`04_instrument_expect_caught.patch` 给这条腿换了带子并改了角色（八枚读数件 8 枚里 **7 枚两档逐字节同**，唯一 DIFF 就是这一枚） ⇒ **叠加档也是两本账**，且**乙比甲少一枚盲区**（逐条对账见 `../../evidence/p5e30_stack_ab.md` §3）。

### 5.2 叠加工装的负对照（七条＋一条自咬照登；根＝`git archive` 导出副本，日志 `/tmp/p5e275/controls3.log` 与树 `wsS*_*`）
| 号 | 场景 | 期望 | 实测 |
|---|---|---|---|
| S1 | 根上**已落甲案**再跑 `land_stack.sh A none` | 动手前拒绝 | `rc=1` `BASELINE_MISMATCH tools/ci_js_battery.sh got=3bc6a779c603b3ab want=f2989a0394feb82f`，且电池字节**前后同**（无副作用） |
| S1b | 根上**已落三道门**再跑 | 动手前拒绝 | `rc=1` `BASELINE_MISMATCH got=3943525d329daaa5`，字节前后同 |
| S1c | 根上**已落乙案**再跑 `land_stack.sh B none`（P5e30 补，与 S1 对称） | 动手前拒绝 | `rc=1` `BASELINE_MISMATCH got=a0c9056ec0182d7d want=f2989a0394feb82f`，电池字节**前同**、`*.rej`＝0 枚（`/tmp/p5e278/run_b.log`） |
| S2 | 官方 06 硬打到已落甲案的树 | 半落坐实（§5.1 冲突 1 的素材） | `patch rc=1` ／ `FAILED hunks=2` ／ `rej=[ci_js_battery.sh.rej]` ／ 半落字节 `f2260774e0908f64` ／ `bash -n=ok` |
| S3 | 绿跑 `land_stack.sh <A\|B> smoke`；本行是甲档那发。**乙档绿跑实测**（P5e30，同一句口径）见 `../../evidence/p5e30_stack_ab.md` §1，日志 `/tmp/p5e278/logF_V1` | 绿 | `rc=0` ／ `CI BATTERY ok tier=smoke gates=29 wall=63s` ／ 九子门 `gates=9 rc=0` ／ 固定点 `CONVERGED_BOTH at iter=1` ／ `STACK_DONE ok` |
| S4 | `land_stack.sh <root> **C** none` | 动手前红 | `rc=1` `BAD_MODE C（须 A 或 B）`，日志**只 1 行**，电池仍 `f2989a0394feb82f` |
| S5 | `land_stack.sh <root> A **zzz**` | 动手前红 | `rc=1` `BAD_TIER zzz（须 none|smoke|full）` |
| S6 | 把 kit 里的 07 换成官方 06（拿错补丁） | **改任何字节之前**就红 | `rc=1` `KIT_PATCH_MISMATCH 07_gate_on_A.patch got=1ca1bebac2901a6d want=d72014b8d348e084`；日志里 `STEP1` 出现次数＝**0** ⇒ 连第一案都没起跑 |
| S0 | （自咬照登）S3 首跑**假红** | — | 工装自己写错判据：`sed -n 's/^EXP_FIELD_AUDIT_N=//p'` 把**行尾注释**一起吃进变量 ⇒ 拿"12 # 注释"比"12"必红；改成只截数字后 S3 才绿。★同一族坑：从 `KEY=value # 注释` 取 value 必须截断（`D2`/`D3` 那两行没注释 ⇒ runhome 前提没踩到） |

- ★**full 档之前先搬走 runhome**（`D2`／`D3` 由电池硬编码，同机同档只能有一发）；`smoke` 档不碰它们 ⇒ 可与 full 并发。
- ★本目录的读数**一律是本地读数**：`.github/workflows/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次，
  审核方第 4 节第 3 条（在批准入仓的那枚 commit 上重跑 full）需要批准先发生。
