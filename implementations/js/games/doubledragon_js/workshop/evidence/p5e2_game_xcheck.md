# P5e2 · 复刻本体 ⇄ oracle 逐帧差分接进 CI 电池（issue #2 复审「重要限制」第 4 条）

机器读数件（本批两件，逐字节可复现）：`evidence/p5e2_neg_translated.json`／`evidence/p5e2_neg_compiled.json`
台账：`evidence/p5e2_game_xcheck.sha256`（4 条裸格式）　仪器：`tools/p5e2_game_xcheck_neg.js`（新）
闸门：`tools/ci_js_battery.sh` 的门 11～16（P5e2 起）　　差分仪本体：`tools/machine_xcheck.js`（**一字未改**）

## ① 这批到底在补什么

issue #2 最新那条审核意见（`updated_at=2026-12-31T16:35:54Z`）的「重要限制」第 4 条原话是：
**本工具不运行游戏复刻本体 ⇒ 不能替代游戏行为/画面差分测试**。这句话在本批之前完全成立：
`ci_js_battery.sh` 的 13 道门（P5e1 口径）全部是"仪器没坏＋归档件没坏"，**没有一道跑过 `LEDGER.md`
声称的那件产品**。差分仪 `tools/machine_xcheck.js` 早就在（lock-step 逐帧比 cycles/regs/irq/ramhash/
PPU/APU，可选帧缓冲逐像素），但它从没进过闸门，也从没有过**负对照**——一条只会打印 PASS 的门
和一台咬不动的差分仪，在闸门账上长得一模一样。本批做两件事：把它接进门（4＋2 道门），并给它配
两条**必须咬住**的负对照。

## ② 差分仪一字未改（为什么走沙箱而不是加 `--blocks`）

- 差分仪 sha256 `eacae86f0c7270795d613b6cb471110b0ac970b1aea34d4635d597444a3330ff`，与
  `evidence/p5d1_gate_selfcheck_checksums.txt` 的 `tool:` 行和 `evidence/p5d8_current.sha256` 的现值钉同尺；
- 它读 `translated/blocks.json` 与 `game/gen/*` 的路径是 `__dirname` 硬编码 ⇒ 想喂突变副本要么改它的
  字节（连带动两本**已发布**台账），要么换它的 `__dirname`。本批选后者：`p5e2_game_xcheck_neg.js`
  在 `$OUT` 下搭一座沙箱（差分仪与 `rom_image.js` 是真副本，`boards/` 是符号链接，被突变的那件是真副本）；
- 为什么不能直接 `--rom` 做突变：差分仪 `boot()` 里 oracle 与复刻**共用同一份 `romFresh`**，`--rom` 改的是
  双侧＝改的是"两边同时换一个游戏"，不是"复刻有 bug"。oracle 侧只认 ROM；`blocks.json` 与 `prg.gen.js`
  只作用于复刻侧 ⇒ 这两件才是合法的突变面。（ROM 本身由 `dd2.romdata.gen.js`＋`dd2.codeconst.gen.js`
  重建并强制校验抽取期登记的 md5 ⇒ 沙箱里 ROM 与仓内逐位相同，突变不可能从后门碰到 oracle。）
- 沙箱先跑**正本**（未突变）：必须 rc=0 且打印 `MACHINE XCHECK PASS`。这是 P5b167⑤ 的纪律——
  BASE 必须先绿，否则"红"可能只是沙箱搭坏了。正本不绿本工具退 2 并明说"本结果不作数"。

## ③ 突变配方（两条路线，同一枚指令）

锚点＝phys `$1FB95`，即 `LDA $F1`。选它的依据是现场探针（`mos6502.js` 的 `cpu.blockHits`，
600 帧 `tape_script` 上实跑）：`ph$1FB95` 命中 **1526417** 次／同窗另一热点 `ph$1EFD2` 261907 次／
600 帧里被命中的块共 1773 枚 ⇒ 它是全带最热的一枚，突变不可能"没跑到"。

| 路线 | 突变面 | 原文 → 突变 | 原文 sha256 | 突变件 sha256 |
| --- | --- | --- | --- | --- |
| `--translated` | `translated/blocks.json` | `blocks["129941"] = [0xA5]` → `[0xA4]`（`LDA $F1`→`LDY $F1`） | `ee2a00a5c544ec21b236a331e52c03988353bfa35f37802bfcdae141857d5ad1` | `822e3b73f1ed7d9f…`（跑批现算） |
| `--compiled` | `game/gen/dd2.prg.gen.js` | `M[129941]` 的函数体 `c.a=v;` → `c.y=v;` | `541c864b56c9d542b2bbbd4c633a47a4aaa700727b68190a4aef5735c02d22d0` | `81c37d1cdba405f63827bb46c3d45a29324e0e5d6a6a38aebcad3d2589e92ff1` |

两处突变同长、同操作数、只换被写的寄存器——不是随手翻一个 bit：写错寄存器正是翻译器最容易犯的错类。
配方漂移一律**响亮报错**（rc=2）：锚点在 `prg.gen.js` 里出现次数≠1、函数体与钉住的原文不同、
突变串出现次数≠1、突变后文本与原文相同、突变改变了文件长度——五种都退 2，绝不"改不动就算过"。

## ④ 读数（2026-12-31，本机 linux arm64／node v22.23.2／nproc 160）

| 腿 | rc | 判据读数 |
| --- | --- | --- |
| 正本（沙箱未突变，两路线各一次） | 0 | `MACHINE XCHECK PASS`／`buf checks=600`（逐帧像素锁步 600 次＝帧数） |
| 突变 `--translated` | **1** | `MACHINE XCHECK FAIL`；首叉帧 **133**；形状＝复刻侧崩 `frame 133: crash O=null M=Error: game crashed (KIL) at pc=$fb96`（oracle 没崩） |
| 突变 `--compiled` | **1** | `MACHINE XCHECK FAIL`；首叉帧 **133**；形状＝`frame 133 (cyc 3990591): y $1/$0`（只错 y 一枚寄存器，其余同帧仍等） |

两条路线**同帧 133** 分叉＝同一条被翻译的指令在两条路线上同帧暴露，互为旁证（不是两台独立仪器，
两侧共用同一台 oracle 与同一套快照）。首叉帧被钉成判据（`EXP_XCHECK_NEG_FF=133`），另设
`EXP_XCHECK_NEG_MAXFF=300` 的上界：抓到了但抓得晚＝`CAUGHT_LATE`＝照样红，牙太钝不算咬住。

两件 json 是**确定性**的：同一台机器两次跑（不同沙箱目录）逐字节相同
（`ec975b9c7c174f0bdf802113dccf1ba16e4d0caa26a96e0132926623f11c0919`／`ea4d5fa152e18175ffb6bf732de2f996deefe2f751752ac2594b3dac5889b437`）。
为此 json 里不写沙箱路径——第一版写了，两次跑就差在第 5 行；改成只留可复现量后才谈得上入台账。

## ⑤ 墙钟账（新门值不值）

| 命令 | 墙钟 |
| --- | --- |
| `machine_xcheck.js 600 --translated --buf-every 1 --tape tape_script` | 5.91 s |
| `machine_xcheck.js 600 --compiled  --buf-every 1 --tape tape_script` | 5.83 s |
| 负对照腿 `--route translated`（含正本＋突变两次 600 帧） | 7.66 s |
| 负对照腿 `--route compiled`（同上） | 8.71 s |
| `machine_xcheck.js 100000 --translated --compiled --buf-every 60 --tape tape_play_l8` | 939.8 s（rc=0，`buf checks=1667`） |
| 单路线 100000 帧 `--buf-every 1`（长跑腿形状，两条并行） | **translated 1021.9 s／compiled 975.2 s**（两条并行 ⇒ 墙钟取较大者 1021.9 s ≈ 17 分；两腿 rc=0、`buf checks=100000`、末帧 `frame 99999: ok`、各含 3 次 RESET） |

像素腿几乎免费：3000 帧上 `--buf-every 1` 比不比帧缓冲只差 294 ms（23135−22841）≈ 0.1 ms/帧 ⇒
**逐帧全像素**（`--buf-every 1`）不是奢侈品，本批 smoke 与 full 一律用 `buf-every 1`。
长跑腿只在 full 档，且在 p5d2/p5d3 起跑**之前**就挂后台：两条并行 ⇒ 占用的墙钟取较大者 1021.9 s，
小于本机 JOBS=8 的 full 墙钟 3999 s（P5e1 实测）⇒ 它藏在 p5d2/p5d3 的墙钟里，不改变 full 的量级。
这两条腿还顺带覆盖了硬复位：日志里各有 3 次 `RESET both sides (cold boot)`，帧号＝带子自带的
`resets=[38149, 60843, 86393]`（复位之后仍逐帧像素比到 99999 帧）。

## ⑥ 门数账（改判据）

- smoke：13 → **21** 道（git 检出）／20 道（免鉴权副本，`repo_clean` 报 NA）；新增 8 道＝
  `game_xcheck_tr`／`game_xcheck_tr_buf`／`game_xcheck_cmp`／`game_xcheck_cmp_buf`／
  `game_xcheck_neg_tr`／`game_xcheck_neg_tr_verdict`／`game_xcheck_neg_cmp`／`game_xcheck_neg_cmp_verdict`。
- full：26 → **36** 道（git）／35 道；再加 `game_xcheck_long_translated`／`game_xcheck_long_compiled`。
- `tools_syntax` 门随之 367 → **368** 件（新增 `tools/p5e2_game_xcheck_neg.js`）。
- 本批当前字节下实测（作者本机，**非 CI**）：`smoke` **21 门 rc=0／wall 44 s**（8 道新门全绿，两条负对照腿各在 133 帧咬住）；
  `full` 的读数（36 门／长跑腿两条）另记 HANDOFF 与本件⑤，不在这里预支。
- oracle（jsnes）不在盘上时这 10 道一律 **NA** 且**不计入门数**——NA 是"前提缺失"，不是绿。
  jsnes 路径是 `machine_xcheck.js` 里写死的作者本机绝对路径，本批不改它（见②）⇒ **将来那条
  GitHub Actions workflow 里这 10 道门会全 NA**，除非 jsnes 被供进 runner。这一条与复审第 3 条
  （需要维护者批准 workflow）绑在一起，本批不假装已经解决。

## ⑦ 复现

```
cd implementations/js/games/doubledragon_js/workshop
node tools/machine_xcheck.js 600 --translated --buf-every 1 --tape tapes/tape_script.json   # PASS
node tools/machine_xcheck.js 600 --compiled  --buf-every 1 --tape tapes/tape_script.json   # PASS
node tools/p5e2_game_xcheck_neg.js --route translated --sb /tmp/sb_tr  --frames 600 \
     --tape tapes/tape_script.json --json /tmp/p5e2_neg_translated.json                     # VERDICT CAUGHT rc=0
node tools/p5e2_game_xcheck_neg.js --route compiled  --sb /tmp/sb_cm --frames 600 \
     --tape tapes/tape_script.json --json /tmp/p5e2_neg_compiled.json                       # VERDICT CAUGHT rc=0
bash tools/ci_js_battery.sh smoke                                                            # 21 门
```
入库两件＝上面两个 `--json` 的产物（第二次跑逐字节同，见④）。

## ⑧ 台账连带账（本批动了谁的字节）

- 本批**新**台账 `evidence/p5e2_game_xcheck.sha256`（4 条裸格式：新工具＋两件 json＋本 md）
  ⇒ 普查 `LEDGERS 152→153`／`ENTRIES 1802→1806`／`MATCH 1351→1355`／`MANIFEST 1274→1278`；
  `MISMATCH 22`／`MISSING_ABS 202`／`MISSING_UNCOMMITTED 227`／`OUTSIDE 0`／`AMBIGUOUS 176`／
  `DECLARE_ONLY 108`／`CONFLICTS 15`／`REPIN 15` **不变**（`p5d8_verify.sh` 的 EXP_* 随之重钉，只动 4 项）。
- `tools/ci_js_battery.sh` 与 `tools/p5d8_verify.sh` 字节变了 ⇒ 钉着它们的 `evidence/p5e1_play_l8.sha256`
  与派生件 `evidence/p5d8b_checksums.txt` 由"重跑生成器＋固定点（audit→repin→selfsum→收敛）"重派生，
  `evidence/p5e1_play_l8.md` 同步重出。**注意口径**：p5e1 两件是**生成器的派生件**（每个数字现读盘），
  重出后其「证人 E／F」两段反映的是 **P5e2 之后**的门名增量与 EXP_* 重钉对，不再是 P5e1 提交时点；
  P5e1 时点的读数由 git 历史（`ed07f1ce` 里那两件字节）作证，`git show ed07f1ce:...` 可取回。
- 顺带修掉生成器 `tools/p5e1_gen_evidence.js` 的**四处**硬编码。四处的病根同一个：**上一批为真的句子被当成语恒式**——
  数字跟着盘走、句子不跟着走，重放出件就变成假话。本批第一次真跑出这种形状，照登：
  ① 它原来无条件打印"未改：…门名册…"，门名册一有增删就与同件的证人 E 段自相矛盾 ⇒ 改为随 `gateDiff` 派生
     （重出后该行现打"**门名册已改**"）。
  ② 证人 E 的"门名集合"原来只认 `say gate_x`／`red gate_x` 两型，**看不见包在 `run`／`allgrep` 里的门名**，
     也看不见变量拼出来的门名。本批 8 道新门用的是 `run game_xcheck_tr …`／`allgrep game_xcheck_tr_buf …` ⇒
     老证人会打出"**无增删**"这种假读数。现把发射器名单扩到 `say|red|na|run|allgrep`（后两者第一参数就是门名，各发一道门），
     重出后 E 段真打出那 8 个名字；另有 5 处门名是拼出来的（`say "$g"`／`na "game_xcheck_long_$leg"`）
     ⇒ 证人取不到名字，只能报动态发射器枚数（4→9；基线 4 是 `run`/`allgrep` 自身的定义，别读成"从前就有 4 道动态门"）
     并**明说这部分在射程外**。这不是证人变强了，是把盲区写进读数；名册实账在本件⑥。
  ③ 证人 F 段的"净 N＝新增 N+6 枚单值钉 − 移出 6 枚冲突路径"是把 P5e1 那批的差额当成恒等式硬编的 ⇒
     本批冲突没动（15→15）却照样打出"移出 6 枚冲突路径"；"新增的全是历史钉"与"① 本批新增台账 p5e1_play_l8.sha256"
     同理（本批新增的台账是 p5e2 那本）。三句都改成随差额条件成立才说，分项一律指向 `evidence/p5d8_ledger_entries.jsonl`
     的 verdict 字段（可复算）而不手抄。
  ④ 第 7 节标题"本批改动件（sha256，现读盘）"在**重放出件**时列的是最新字节（＝P5e2 的），会被读成 P5e1 当时字节
     ⇒ 加了一条口径说明，把 P5e1 时点读数指回 `git show ed07f1ce:…`。
- `tools/machine_xcheck.js`／`boards/dd2/*`／`core/cpu/mos6502.js`／`translated/blocks.json`／
  `gen/dd2.prg.gen.js`／`tapes/*`／`idiom/*` **一字未动**（突变只发生在 `$OUT` 的沙箱副本上）。

## ⑨ 射程与不证明（照登，不得读成已覆盖）

1. **两层无牙**（本条为 P5e2 时点原文；**现值已由 P5e3 改判，见 `evidence/p5e3_idiom_xcheck.md` ①⑤**）：
   `--idiom`（地道层）在 P5e3 已配上牙，并另配一枚判据相反的等价门；`--rendered` 经实测**不是无牙而是
   路线起不来**（`translated/js/banks.gen.js` 已随瘦身不在盘上，`--rendered` 直接 `Cannot find module`）
   ⇒ 那层的正确口径是**前提缺失（NA）**，不是"有仪器但咬不住"。P5e2 当时有牙的只有 `blocks.json`
   直译层与 `prg.gen.js` 编译层，这句在当时成立。
2. **一枚突变≠覆盖度**：本批是"这台差分仪能咬"的存在性证明，不是突变电池；电池账仍是
   p5d2 的 93 格／p5d3 的 43 格（且那两本的靶子是 boot 生命周期仪器，不是复刻本体）。
3. **smoke 只 600 帧**＝标题／开场段（`tape_script` 全长 3600 帧）；玩法段的覆盖在 full 档的
   `tape_play_l8`（100000 帧，自带 resets=[38149,60843,86393]）上，且只在 full 档跑。
4. **oracle 依赖作者本机**：见⑥最后一条。CI 里跑绿之前，本批只是"本地电池有了牙"，
   仍不是"CI 里有游戏差分"。
5. 长跑腿跑的是 `--translated` 与 `--compiled` **各自一次**（不是叠加档：`enableCompiled` 会把
   `cpu.blocks` 置 null ⇒ 叠加档里 `blocks.json` 根本不参与，之前"两档同开"的读法只测到编译层）。
6. 首叉帧 133 是**钉住的读数**：带子、机器、翻译表任何一处改动都可能让它红＝设计意图，
   但红的时候先怀疑配方，别直接读成"复刻退化了"（配方漂移的工具会自己退 2，两者可分）。
7. 本批**零新带、零新仪器档位、零玩法结论**；`LEDGER.md` 的逐帧 byte-exact 结论不因本批升格，
   本批只是把那条结论放进了一条会咬人的闸门里。

## ⑩ 自纠账（写工具过程中踩的，照登）

- `firstFailFrame` 第一版用 `^frame (\d+)` 抓"第一条 frame 行"，抓到的是每 32 帧一条的
  `frame 31: ok (…)` ⇒ 两腿都"首叉 31 帧"，是个假读数（而且看起来挺可信）。改成排除
  `: ok (` 与 `: RESET ` 两型后真值 133。教训：读数长得"正好"时更要怀疑。
- `--sb` 会写文件并在结尾 `rm -rf` ⇒ 加了卫兵：`--sb` 落在仓库内／根目录一律 rc=2。
  没有这条卫兵，一次手滑（`--sb "$PWD"`）就会毁掉工作区。
- 第一版在 `try…}else catch` 上写错语法、以及 `process.exit(2)` 跳过 `finally` ⇒ 改成显式 `cleanup()`。
- json 含沙箱路径 ⇒ 不可复现（④）。
- 派生件里的**因果句**比数字更容易烂：本批重放 p5e1 生成器，四句话在三处变成假话（见⑧）。登记为口径：
  **要么随数据派生，要么明说射程外**，不许在派生件里留无条件陈述。
- 改 JS 文本的 python 补丁把模板收尾 `);` 写丢过一次、又误吞过一枚转义反引号 ⇒ `node --check` 连红两次才过。
  凡是动过 JS／sh 文本的补丁，一律当场接 `node --check`／`bash -n`，别信"看起来对"。

