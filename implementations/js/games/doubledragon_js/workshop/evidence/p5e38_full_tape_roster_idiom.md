# P5e38＝G1 的锁步覆盖面从"九带"扩到**全仓名册 61 枚带子**（`tapes/` 36＋`tapes/sweep/` 25＝**3,448,300 帧／10,801,312 B**；含 resets 16 枚 26 次、含 pokes 36 枚 102 注）⇒ **61/61 `MACHINE XCHECK PASS` 且 `rc=0`**（19 条逐像素腿 `buf checks` 恰等帧数，61 条日志全部自报 `131073 JS 函数 … idiom: 919 例程`）；★★另把 P5e37 只证明"会停住"的 b112 活锁**归位到 PC 级**＝仓外克隆的 `idiom/shell.js` 空转计数器（不装 jsnes）在 **8 次咬合／7 枚不同例程**上抓到 `entry phys`＝同一机理不同受害者，与 P5e37 的四个 xcheck 停窗**逐一同窗复现**；★两条勘正＝①"九带"只是名册子集（上一批把名册说成 36 枚，漏了 `tapes/sweep/` 25 枚）②三枚**不带 `tape_` 前缀**的带子（`boottape_empty`/`poke_modes`/`poke_modes2`）在 drive2 里的三条 `rc=1` 是**驱动拼路径 bug，不是机器咬人**

> 口径声明：以下**全部是本地读数，不是 CI**（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次，也仍没有 `--idiom` 锁步腿＝开项⑩）。
> 本批仓内改动只有三处＝①本读数件②它的 `.sha256` 侧车③根 `HANDOFF.md` 第二百七十五段（纯追加）＋固定点带出的台账派生件。**生产件字节一字未动**，`tapes/**` 一字未动（★名册字节被多本台账钉住＝本批只"跑"不改），CI 脚本一字未动。
> 缘起＝goal 继续时不引用历史散文读数，拿上一批（段 274）交出去的账当靶子重跑；本批的靶子＝"九带全绿"这句话里的**覆盖面**（九带是从哪本名册里数出来的？）。

## 1. 缘起与现场

- 跑在 tip＝`5714788f`（＝P5e37 推送后的远端 tip），起跑前 `git status --porcelain`＝**0 行**；本批全程只读仓内字节，收尾时除上述三处改动外仍 0 行。
- **名册实物由扫盘得出**（`/tmp/p5e38/collect.js` 现读 `tapes/*.json` 与 `tapes/sweep/*.json`），不引用任何历史散文：

| 名册项 | 现读 |
|---|---|
| 带子枚数 | `tapes/` **36** ＋ `tapes/sweep/` **25** ＝ **61** |
| 帧数合计（各带 `frames` 数组长度之和） | **3,448,300** |
| 字节合计 | **10,801,312 B** |
| 带 `resets` 的带子 | **16 枚**，reset 次数合计 **26** |
| 带 `pokes` 的带子 | **36 枚**，poke 注数合计 **102** |

- 腿的构成＝**逐像素腿 19 条**（`--buf-every 1`，state＋framebuffer 逐像素）＋**state 级腿 42 条**＝61 腿，每条腿一枚带子，一条腿都不复用。
- 驱动器（全部仓外，`setsid nohup` 后台＋`timeout` 收刀）＝`/tmp/p5e37/drive2.sh`（23 腿）／`drive4.sh`（sweep 25 腿）／`drive5.sh`（补腿 3）／`/tmp/p5e38/drive8.sh`（100000f 长跑腿 1）＋P5e37 已入库的 9 腿（`A_*`）。
- 原始日志全在 `/tmp/p5e37/A_*`、`R_*`、`R5_*`、`S_*` 与 `/tmp/p5e38/R8_*`；读数表由脚本产出＝`node /tmp/p5e38/collect.js` → `/tmp/p5e38/roster_readings.tsv` → `node /tmp/p5e38/mk_table.js` → 下面这张表（**表格由脚本产，不手抄**）。

## 2. 全名册 61 枚在**真交付配置**（`--compiled --idiom`）下的现跑读数

| 带子 | 帧 | reset | poke | 腿 | 判定 | rc | buf checks | buf=帧 | idiom 自报 | 日志 |
|---|---|---|---|---|---|---|---|---|---|---|
| `tapes/tape_script.json` | 3600 | 0 | 0 | 像素+state | PASS | 0 | 3600 | =frames | yes | `A_px_script` |
| `tapes/tape_fuzz.json` | 3600 | 0 | 0 | 像素+state | PASS | 0 | 3600 | =frames | yes | `A_px_fuzz` |
| `tapes/tape_long.json` | 20000 | 0 | 0 | 像素+state | PASS | 0 | 20000 | =frames | yes | `A_px_long` |
| `tapes/tape_fuzz_long.json` | 20000 | 0 | 0 | 像素+state | PASS | 0 | 20000 | =frames | yes | `A_px_fuzz_long` |
| `tapes/tape_play1.json` | 60000 | 0 | 0 | 像素+state | PASS | 0 | 60000 | =frames | yes | `A_px_play1` |
| `tapes/tape_advL2.json` | 50000 | 1 | 3 | state | PASS | 0 | 0 | n/a | yes | `A_st_advL2` |
| `tapes/tape_advL3.json` | 60000 | 0 | 12 | state | PASS | 0 | 0 | n/a | yes | `A_st_advL3` |
| `tapes/tape_advL4.json` | 60000 | 0 | 12 | state | PASS | 0 | 0 | n/a | yes | `A_st_advL4` |
| `tapes/tape_L00.json` | 60000 | 1 | 0 | state | PASS | 0 | 0 | n/a | yes | `A_st_L00` |
| `tapes/tape_pause.json` | 3600 | 0 | 0 | 像素+state | PASS | 0 | 3600 | =frames | yes | `R_px_pause` |
| `tapes/tape_2p.json` | 11000 | 0 | 0 | 像素+state | PASS | 0 | 11000 | =frames | yes | `R_px_2p` |
| `tapes/tape_play1_12k.json` | 12000 | 0 | 0 | 像素+state | PASS | 0 | 12000 | =frames | yes | `R_px_play1_12k` |
| `tapes/tape_bot8_smoke.json` | 15000 | 0 | 0 | 像素+state | PASS | 0 | 15000 | =frames | yes | `R_px_bot8_smoke` |
| `tapes/tape_menu.json` | 17000 | 0 | 0 | 像素+state | PASS | 0 | 17000 | =frames | yes | `R_px_menu` |
| `tapes/tape_poke_lvl2.json` | 20000 | 0 | 2 | 像素+state | PASS | 0 | 20000 | =frames | yes | `R_px_poke_lvl2` |
| `tapes/tape_gameover.json` | 20300 | 0 | 0 | 像素+state | PASS | 0 | 20300 | =frames | yes | `R_px_gameover` |
| `tapes/tape_L04.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_L04` |
| `tapes/tape_L06.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_L06` |
| `tapes/tape_L08.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_L08` |
| `tapes/tape_play_l4.json` | 100000 | 2 | 3 | state | PASS | 0 | 0 | n/a | yes | `R_st_play_l4` |
| `tapes/tape_play_l6.json` | 100000 | 3 | 5 | state | PASS | 0 | 0 | n/a | yes | `R_st_play_l6` |
| `tapes/tape_play_l12.json` | 100000 | 2 | 11 | state | PASS | 0 | 0 | n/a | yes | `R_st_play_l12` |
| `tapes/tape_bot_l5c_short.json` | 33000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot_l5c_short` |
| `tapes/tape_advance_p1.json` | 60000 | 0 | 2 | state | PASS | 0 | 0 | n/a | yes | `R_st_advance_p1` |
| `tapes/tape_bot10.json` | 60000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot10` |
| `tapes/tape_bot9.json` | 60000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot9` |
| `tapes/tape_bot_l5.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot_l5` |
| `tapes/tape_bot_l5c.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot_l5c` |
| `tapes/tape_bot_l5g.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot_l5g` |
| `tapes/tape_play2.json` | 90000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `R_st_play2` |
| `tapes/tape_bot6.json` | 90000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `R_st_bot6` |
| `tapes/tape_play_l10.json` | 100000 | 0 | 9 | state | PASS | 0 | 0 | n/a | yes | `R_st_play_l10` |
| `tapes/boottape_empty.json` | 3000 | 0 | 0 | 像素+state | PASS | 0 | 3000 | =frames | yes | `R5_px_boottape_empty` |
| `tapes/poke_modes.json` | 3600 | 0 | 6 | 像素+state | PASS | 0 | 3600 | =frames | yes | `R5_px_poke_modes` |
| `tapes/poke_modes2.json` | 3600 | 0 | 6 | 像素+state | PASS | 0 | 3600 | =frames | yes | `R5_px_poke_modes2` |
| `tapes/sweep/tape_b147_menu2p.json` | 13000 | 0 | 0 | 像素+state | PASS | 0 | 13000 | =frames | yes | `S_px_b147_menu2p` |
| `tapes/sweep/tape_b147_selmap.json` | 16000 | 0 | 0 | 像素+state | PASS | 0 | 16000 | =frames | yes | `S_px_b147_selmap` |
| `tapes/sweep/tape_b147_attract.json` | 22000 | 0 | 0 | 像素+state | PASS | 0 | 22000 | =frames | yes | `S_px_b147_attract` |
| `tapes/sweep/tape_b147_pause.json` | 26000 | 0 | 0 | 像素+state | PASS | 0 | 26000 | =frames | yes | `S_px_b147_pause` |
| `tapes/sweep/tape_b147_gameover2.json` | 52000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_gameover2` |
| `tapes/sweep/tape_L01.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_L01` |
| `tapes/sweep/tape_L03.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_L03` |
| `tapes/sweep/tape_L07.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_L07` |
| `tapes/sweep/tape_b147_bot_L02.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_L02` |
| `tapes/sweep/tape_b147_bot_L05.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_L05` |
| `tapes/sweep/tape_b169_bot_s108.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s108` |
| `tapes/sweep/tape_b169_bot_s119.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s119` |
| `tapes/sweep/tape_b169_bot_s120.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s120` |
| `tapes/sweep/tape_b169_bot_s31.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s31` |
| `tapes/sweep/tape_b169_bot_s42.json` | 60000 | 1 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s42` |
| `tapes/sweep/tape_b169_bot_s53.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s53` |
| `tapes/sweep/tape_b169_bot_s64.json` | 60000 | 2 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s64` |
| `tapes/sweep/tape_b169_bot_s75.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s75` |
| `tapes/sweep/tape_b169_bot_s86.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s86` |
| `tapes/sweep/tape_b169_bot_s97.json` | 60000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b169_bot_s97` |
| `tapes/sweep/tape_b147_bot_s101.json` | 120000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_s101` |
| `tapes/sweep/tape_b147_bot_s202.json` | 120000 | 2 | 0 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_s202` |
| `tapes/sweep/tape_b147_bot_s303.json` | 120000 | 0 | 0 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_s303` |
| `tapes/sweep/tape_b147_bot_L02b.json` | 180000 | 3 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_L02b` |
| `tapes/sweep/tape_b147_bot_L02c.json` | 180000 | 0 | 1 | state | PASS | 0 | 0 | n/a | yes | `S_st_b147_bot_L02c` |
| `tapes/tape_play_l8.json` | 100000 | 3 | 7 | state | PASS | 0 | 0 | n/a | yes | `R8_st_play_l8` |

| 出处 | 腿数 | 其中逐像素 | 帧数合计 | PASS&rc=0 |
|---|---|---|---|---|
| P5e37 | 9 | 5 | 337,200 | 9 |
| P5e38 drive2 | 23 | 7 | 1,251,900 | 23 |
| P5e38 drive5 补腿 | 3 | 3 | 10,200 | 3 |
| P5e38 drive4 | 25 | 4 | 1,749,000 | 25 |
| P5e38 drive8 | 1 | 0 | 100,000 | 1 |
| **合计** | **61** | **19** | **3,448,300** | **61** |

- **收账三行**（`collect.js` 现读）＝`legs=61 PASS&rc0=61 其它=0`／`61 枚里未覆盖=0`／`帧数合计=3448300`。
- **19 条逐像素腿的 `buf checks` 恰等于该带帧数**（表内 `buf=帧` 列 19 个 `=frames`，42 条 state 级腿为 `n/a`）⇒ 每帧都真比过像素，不存在"跳帧比"。
- **61 条日志每条都自报地道层挂上了**＝首行 `compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59892 idiom: 919 例程`（表内 `idiom 自报` 列 61 个 `yes`）⇒ 这一段锁步的对照侧跑的确实是**开了 919 例程地道层**的复刻，不是纯编译 JS。
- ⇒ 与段 274 合起来＝**开关两侧都过**，且"过"的覆盖面是**全仓名册**而不是九带子集；其中含 26 次 reset（二次 boot 面）与 102 注 poke（外部写内存面）两类最容易咬人的形态。
- 长跑一腿单列照登＝`tape_play_l8`（`frames 100000`／`resets [38149,60843,86393]`／`pokes 7`）在 `--compiled --idiom` state 级下 `MACHINE XCHECK PASS (level: state, buf checks=0) rc=0`，末帧 `frame 99999: ok (29789 cyc)`，编译 JS 执行指令 ≈132,345,270。

## 3. 两条勘正＋"11 带"收口行的映射

### 3-a 勘正①＝名册**不是 36 枚，是 61 枚**；"九带"只是子集

- 段 274 §2 把带子名册写成 36 枚＝**只数了 `tapes/`，漏了 `tapes/sweep/` 的 25 枚**（`b147_*`／`b169_*`／`L01/L03/L07` 等）。
- ⇒ 段 274 标题那句"九带在真交付配置下全绿"**在事实层面成立但覆盖面表述过窄**：九带（`script`/`fuzz`/`long`/`fuzz_long`/`play1` 逐像素＋`advL2`/`advL3`/`advL4`/`L00` state）＝名册 61 枚中的 9 枚。本批把余下 52 枚补齐。

### 3-b 勘正②＝drive2 三条 `rc=1`＝**驱动拼路径 bug**，不是机器咬人

- 机理（一行）＝`/tmp/p5e37/drive2.sh` 的 `px()`/`st()` 统一拼 `--tape tapes/tape_$1.json`，而名册里有**三枚不带 `tape_` 前缀**＝`tapes/boottape_empty.json`／`tapes/poke_modes.json`／`tapes/poke_modes2.json`。
- 现场＝三条腿日志（`R_px_boottape_empty.log`／`R_px_poke_modes.log`／`R_px_poke_modes2.log`）都是 `node:fs:440 … readFileUtf8` 抛栈＋`rc=1`＝**ENOENT**，不是 xcheck 判红。
- 补腿＝`drive5.sh` 用真实路径重跑三枚，全绿：`R5_px_boottape_empty` `buf checks=3000`／`R5_px_poke_modes` `buf checks=3600`／`R5_px_poke_modes2` `buf checks=3600`，各 `rc=0`（恰等三枚各自的帧数）。
- ★教训照登＝**驱动脚本报错先归因到驱动**，不要把 `rc!=0` 直接记成"机器咬人"；本批差点把三枚过门带子记成三枚失败。

### 3-c "11 带"收口行的映射（该说法的出处＝`tools/equivalence-debt.txt:2721`，整行 332 字符）

该行原文写的是"五带+advL2/3/4+wall4+b147 pause+attract 共 11 带 MACHINE XCHECK PASS（state 级，后两条正跑延长段）"。★11 枚**全部落在现役名册里**，本批逐枚现跑：

| 收口行的说法 | 现役名册实物 | 本批腿 | 现跑 |
|---|---|---|---|
| 五带 | `tapes/tape_script`／`_fuzz`／`_long`／`_fuzz_long`／`_play1` | `A_px_*`（逐像素） | 5/5 PASS rc=0 |
| advL2/3/4 | `tapes/tape_advL2`（`resets [23504]`）／`_advL3`／`_advL4` | `A_st_*` | 3/3 PASS rc=0 |
| `wall4` | **`tapes/tape_L00.json`**（`resets [26278]`＝段 274 已证的同名场景载体） | `A_st_L00` | PASS rc=0 |
| `b147 pause` | `tapes/sweep/tape_b147_pause.json`（`frames 26000`） | `S_px_b147_pause`（逐像素，`buf checks=26000`） | PASS rc=0 |
| `b147 attract` | `tapes/sweep/tape_b147_attract.json`（`frames 22000`） | `S_px_b147_attract`（逐像素，`buf checks=22000`） | PASS rc=0 |

- ⇒ 那句历史收口行**不再需要靠散文背书**：11 枚各有现役带子文件＋本批可复查日志，且后两条当时"正跑延长段"如今是**跑完的定长**（26000／22000 帧，逐像素）。

## 4. ★★真知识＝b112 活锁的 **PC 级归位**（P5e37 只证到"复刻侧 `frame()` 里忙等"，本批证到"哪枚例程的 shell 在烧"）

P5e37 交到的是**进程级**归位（日志冻结而 CPU 墙钟同步涨 ⇒ 忙等在复刻侧）。本批把它推到底＝**停在哪一帧、哪个 `entry phys`、哪枚地道例程**。

### 4-a 先解释"为什么上一批的单帧指令预算探针测不到活锁"

- 预算只在 `cpu.step()` **之间**计数，而污染形态下**一次 `step()` 内部的地道 shell 就要烧满 65536 次迭代护栏**（每次 `gen(c)` 撞 `busy[0]` 立即返回）⇒ `1,000,000` 步预算 ＝ 650 亿次迭代 ⇒ **护栏永不触发**。
- 现场证人＝`/tmp/p5e37/T_mut_*.log` 那批 `timeout` 收刀的 trace（进程 `R`、log `mtime` 冻结、行数钉死）。

### 4-b 探针 v1 **无效**（照登血泪，避免后人重踩）

- v1＝给 `M[entryPhys]` 装 wrapper ⇒ 但 `applyIdioms` 在**第二次 boot** 用 `cur.__idioShell` 判断"这是不是原件"，**wrapper 被当成原件收进 `mod.gen`** ⇒ **探针自己造出污染**；同时 pristine 对照也报 `SPIN phys=1fce1 frame=2`（`ppu/park_spin_tail_fce1` 本来就是真机自旋例程，pc 天然零前进）。
- ⇒ 两条结论：①"给 `gen[]` 挂 wrapper"这条路**不能用于观测**；②**"pc 零前进"本身不是活锁判据**（游戏里有正当自旋例程）。
- 原始件照登＝`/tmp/p5e37/P_mut_candA.log`／`P_pri_candA.log`（读数作废，只作方法论证据）。

### 4-c 探针 v2＝**计数器只装在仓外克隆的 `idiom/shell.js` 里**（判据换成"护栏烧穿次数"）

- 两套克隆＝`/tmp/p5e37/probe_mut`（撤掉 b112 那一行幂等卫兵＋装计数器）／`/tmp/p5e37/probe_pri`（**只装计数器**＝对照）。
- 判据＝**"连续 201 次烧穿 65536 迭代护栏而帧尾永不到来"**（阈值 200）。正常例程靠 `blockStop` 或离开 span 正常退出 ⇒ 计数会归零 ⇒ 不误报。
- 打点器＝`/tmp/p5e37/patch_shell2.js`（4 处 `rep()`，每处带命中数断言⇒补丁没打上会直接炸）。
- 驱动器＝`/tmp/p5e37/probe_run.js`＝**单侧**（不装 jsnes oracle），★并且**注入 pokes**（口径与差分仪一致＝`tools/machine_xcheck.js:33/105`：pokes 在**该帧 step 之后**写 `ours.bus.mem[a]=v`）。

### 4-d 归位表（8 次咬合／**7 枚不同例程**⇒同一机理，不同受害者；卫兵的保护面＝全部 919 枚例程）

| 腿（带子＋reset 帧） | reset@ | 停帧 | `entry phys` | 地道例程（`/tmp/p5e38/map_entry.js` 现映） |
|---|---|---|---|---|
| `Q_mut_candA`（`script` r300） | 300 | **648** | `$144f6` | `entities/slot_ptr_restore_84f6` |
| `Q_mut_candB`（`script` r1200） | 1200 | **1337** | `$1d741` | `sprites/sprite_seq_reload_d741` |
| `Q_mut_candC`（`play1[:12000]` r600） | 600 | **1301** | `$1d741` | `sprites/sprite_seq_reload_d741` |
| `Q_mut_candD`（`b147_pause` r1000） | 1000 | **1266** | `$1f2e9` | `attract/attract_stream_init_f2e9` |
| `Q_mut_candE`（`script` r1800） | 1800 | 12000 帧内**未触发** | — | ⇒ **早 reset 不必然咬**（取决于是否再进被污染例程） |
| `Q_mut_L00`（`wall4` 场景） | 26278 | **29158** | `$9518` | `statesvc/state52_release_9518`＝★与 12-05 历史 `f29158` **逐帧同值** |
| `Q2_mut_advL2`（带 3 注 pokes） | 23504 | **26222** | `$194a7` | `entities/stage_advance_94a7`（★**多区间** span） |
| `Q2_mut_play_l8`（带 7 注 pokes） | 38149 | **52893** | `$8ed5` | `statesvc/jmp_state12_8ed5` |

- **每次咬合日志都自报**：`SPIN <腿> phys=$… 连续 201 次烧穿 65536 护栏而帧尾永不到来（阈值 200）⇒ 判为活锁；本代 boot 污染例程=919`，退出码 `rc=43`。
- ⇒ **P5e37 那四个 xcheck 停窗全部逐一同窗复现**＝`(639,671]`／`(1311,1343]`／`(1279,1311]`／`(29151,29183]`／`(26207,26239]`／`(52863,52895]`（探针的停帧落在窗口内，且 `L00` 那枚**逐帧同值**）。
- ★**关键方法论教训＝不带 pokes 就不同窗**：v2 首跑（16:39）漏注 pokes ⇒ `advL2` 停在 `26411`→`entities/flip_toggle_b21a`（`$1321a`）、`play_l8` 停在 `42174`→`entities/state_write_table_81ca`（`$181ca`），**两枚都与 xcheck 窗不同窗**（读数已作废不引，照登为证）⇒ **停点取决于轨迹，单侧探针的注入面必须与差分仪严格同口径**；补上 pokes 后重跑＝`Q2_*` 两枚才同窗。反之 `L00`/`candA-D` 本来无 pokes，两跑逐帧吻合。

### 4-e 仪器惰性证明（对照，证明"装上计数器"这件事本身不改变行为）

- `Q_pri_L00`（打了计数器的 pristine，含 `reset@26278`）＝`PROBE DONE frames=60000 rc=0`，跑完全长不触发。
- `Q_pri_play_l8`（含 3 次 reset＋7 注 pokes）＝`PROBE DONE frames=100000 rc=0`。
- `Q_pri_candA`＝`PROBE DONE frames=12000`（同样未触发）⇒ **计数器不是变量**；差异只在卫兵那一行。
- 污染计数交叉验证＝mut 侧 `boot#1 污染=1`（dup-entry 那一枚）／`boot#2 污染=919`，pri 侧 `0/0`（与 P5e37 `probe_poison.js` 的正对照同口径）。

## 5. 边界（本批**没做**的，别读成做了）

- **变异体在 61 枚上的全量咬合没跑**：§4 只跑了 8 条腿（派生带 5＋现役带 3），够"归位"，不够"名册级牙口账"。
- **`--translated` 维度未扩**：本批 61 腿全是 `--compiled --idiom`；`--translated` 只有 CI 原有那条 600 帧腿（P5e37 §2 已登）。
- **CI 里仍没有 `--idiom` 锁步腿**（`grep -c -- "--idiom" tools/ci_js_battery.sh` 仍是 `0`）＝**开项⑩**，接进去要动冻结电池 ⇒ 未批不动，本批只交读数。
- 未动 `tapes/**`／idiom／golden／契约件／`.github/**`／`implementations/rust/**`；`tools/equivalence-debt.txt` 只读（该文件单行 2 万字符量级，禁止整行 `sed`）。
- 三条 ENOENT 腿的**驱动脚本本身在仓外**（`/tmp/p5e37/drive2.sh`）⇒ 勘正②是"我们的驱动器有 bug"，**不产生仓内改动**。

## 6. 收尾账

- 仓内改动＝本件＋`.sha256` 侧车＋根 `HANDOFF.md` 段 275（纯追加）＋固定点带出的六枚台账派生件（`p5d8_ledger_census.jsonl`／`p5d8_ledger_entries.jsonl`／`p5d8_current.sha256`／`p5d8_tally.json`／`p5d8_ledger_audit_checksums.txt`／`tools/p5d8_verify.sh` 的 4 项 `EXP_*`）。
- 固定点两遍收敛＋九子门＋pins 42 行＋四枚冻结件同值＋白名单外 0 行：**见段 275 ⑥**（本件只声明"跑过"，具体数字以段 275 现读为准，避免同一批两处写数）。
