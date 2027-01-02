# `tools/proposals/`＝待批准的提案实物（本目录**一字未落地**到 workshop 主字节）

## 0. 一句话
这里放的是**"批准即用"的提案 kit**：补丁、一键落地脚本、读数件、现值钉重钉脚本、固定点工装。
本目录里的东西**没有一件对 workshop 主字节生效**——`tools/ci_js_battery.sh` 仍是冻结字节
`f2989a0394feb82f…`、`tools/p5e2_game_xcheck_neg.js` 仍是 `82a4c659c2dd…`、`README.md` 仍是 398 行。
落地动作＝维护者批准后由 `land*.sh` 在**导出的副本**上执行，不在本检出上跑。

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

## 2. 目录与各自的批准门槛
| 提案 | 内容 | 是否动冻结件 | 一键 | 实测 |
|---|---|---|---|---|
| `p5e25_8legs/` (甲) | 八枚 P5e14 形状腿全用现带子＋电池名册随动＋README 提案段 | **不动** | `bash p5e25_8legs/land.sh <WORKSHOP_ROOT> A smoke` | 段 262 整树导出 `rc=0 gates=26 wall=63s`（旧 /tmp 版字节） |
| `p5e25_8legs/` (乙) | 同上，但 `idiom-multispan-nmi` 一枚换 `tape_2p` | **动** `p5e2_game_xcheck_neg.js:110` 的 expect | `bash p5e25_8legs/land.sh <WORKSHOP_ROOT> B smoke` | 段 262 整树导出 `rc=0 gates=26 wall=63s`（旧 /tmp 版字节） |
| `p5e26_gate_proposal/` | 把段 263 那件只读审计器（负对照读数件的**字段语义级**对账）接成电池里常驻的三道门 | **动** `tools/ci_js_battery.sh` | `bash p5e26_gate_proposal/land_gate.sh <WORKSHOP_ROOT> smoke` | 两棵独立整树 `rc=0 gates=29`（非 git 档；旧 /tmp 版字节） |

两档 `land.sh` 的 `gates.tsv` 名册 sha 逐字节同值 ⇒ 批准动作只剩选档。
★入仓版相对段 261／263 那两枚 `/tmp` 版**改过脚本正文**（见 §4）⇒ 表里的读数是旧字节跑的，
新字节的复跑账以本批 `HANDOFF` 段 264 为准，不要混引。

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

## 4. 入仓版相对段 261／263 `/tmp` 版的差异（逐条，全是有缘的）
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

## 5. 纪律
本目录只是"提案＋实物"。**任何一档落地都需要维护者先批准**（甲＝只需选档；乙与 p5e26 三道门＝要动冻结件）。
批准前不要在任何 workshop 根上跑 `land*.sh`——它们会改 workshop/** 字节，包括 `evidence/` 的六件普查产物。
