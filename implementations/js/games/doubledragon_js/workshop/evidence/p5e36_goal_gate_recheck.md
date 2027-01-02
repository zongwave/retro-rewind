# P5e36＝目标完成定义的**闸门现跑复现**（G1／G2 九道，全部只用仓内字节＋仓内带子，零 `/tmp` 依赖）＋★抓到一枚**真哑门**＝`tools/routine_equiv.js` 不带参数时两阶段一条都不比对却打印 `PASS` 且 `rc=0`（已修＋修前修后逐值对拍）

> 口径声明：以下**全部是本地读数，不是 CI**（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次）。
> 本批仓内改动只有三处＝①`tools/routine_equiv.js`（一枚仪器自纠，见 §3）②本读数件＋`.sha256` 侧车③根 `HANDOFF.md` 第二百七十三段。
> 触发缘起＝goal 系统把目标指回本义（`dd2 复刻 双截龙`）后，按 §0 完成定义**逐闸门重跑**，而不是引用历史读数。

## 1. 现场

- 跑在 tip＝`bee51b3398681e36e5a7ceabc7200b90334df799`（＝P5e35 推送后的远端 tip），起跑前 `git status --porcelain`＝**0 行**。
- ★与前发电池读数的**字节关系**（不引散文，`git diff --stat 0098da3a..HEAD` 现读）＝DD2 侧只动 `HANDOFF.md`／`evidence/p5d8_*`／`evidence/p5e35_*`／`tools/p5d8_verify.sh` ⇒ **`boards/`／`game/`／`gen/`／`idiom/`／`machines/` 一枚未动**；所以段 272 那发 `full`（61 行全绿）与今天这些读数说的是同一份运行时字节。
- 取证面依赖＝`workshop/tapes/sweep/hm_*.bin`（**29 枚，仓内**）。★上一段依赖的 `/tmp/v60**`（95-bin 时代的其余 bin）**已不在盘上**（`ls /tmp/v60` → No such file）⇒ 本批一切复算改在"仓内 29 枚"这一口径上做，并在每行标明方向性（哪条因此更强、哪条因此更弱）。

## 2. 复现矩阵（九道闸门，全部当场重跑）

| # | 闸门 | 命令（workshop 根） | 读数 | 判定 |
|---|---|---|---|---|
| 1 | DEBT 终局判据 | `node tools/final_debt.js --hist-dir tapes/sweep` | `HOLD-WAIVER rows=16 waived=16 REHEAT-REVIVE=0`／`hist bins=29 blocks=12387 uncovered=212 COLD-UNCOVERED(终局判据)=0` | **绿**；★且比历史 95-bin **更强**：hist 是当年的**子集**，取指足迹越少⇒冷块只增不减 ⇒ 子集读到 0 ⇒ 超集也必为 0 |
| 2 | 台账复热扫描 | `python3 tools/ledger_hist_scan.py tapes/sweep` | `bins=29`／`rows=1098 hot_rows=0` | **绿但口径更弱**（方向相反：bin 少⇒"已账窗被复热"可能漏报）⇒ 本行**不替代** 95-bin 那次读数，只证"仓内带子集内无复热" |
| 3 | idiom span 互撞 | `node tools/span_audit.js` | `例程=932 跨域互撞=0 同域重叠(门/体先例)=6 入口共点(共享尾)=1 dup-entry(先例)=1` | **绿**（硬闸＝跨域互撞 0）；6/1/1 与历史基线同形。★口径勘正见 §6-① |
| 4 | 周期哨兵 | `node tools/cyc_sentinel.js` | `cyc @2500f = 74451263 SENTINEL OK` | **绿**（逐位等） |
| 5 | 零 .nes 再生 ROM | `require("./tools/rom_image.js").readRom([])` | `bytes 262160 md5 b83eaf48d6047101ad604c830ba44e3a` | **绿**（与 §0 钉值逐字符同） |
| 6 | G2① 覆盖线 | `node tools/hotreg.js tapes/sweep/hm_*.bin` | `union_instr 22781242633 idiom_coverage 100.00% uncovered_instr 0 runs 0 runs>=1000 0` | **绿**（≥99% 是下界，现值＝**0 条未证热指令**／未证热段 0 段） |
| 7 | G1 逐帧像素锁步（五带全长） | `node tools/machine_xcheck.js <全长> --compiled --buf-every 1 --tape …` | `script` 3600／`fuzz` 3600／`long` 20000／`fuzz_long` 20000／`play1` 60000 全 `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=<帧数>)`，`buf checks` **恰等于帧数** | **绿 5/5**（像素腿真比过，不是 `PASS` 空壳——见 §4） |
| 8 | 长跑 state 锁步 | 同上不带 `--buf` | `advL2` 50000（含 `resets=[23504]`）／`advL3` 60000／`advL4` 60000 全 `MACHINE XCHECK PASS (level: state, buf checks=0)` | **绿 3/3**；★`advL2` 那枚 reset 就是 b112"二次 boot 污染 shell"的 bug 类载体（§5） |
| 9 | 逐函数等价 | `node tools/routine_equiv.js 4` | 修复前 `stage1 524280`／`IDIOM GATE PASS: 3643`；修复后同值 | **绿**（修复只加护栏，见 §3-④） |

补充读数（同一批发动机理用）：五带/长跑日志首行均 `compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59892`（`--compiled` 缺省 `erase:true` ⇒ 对照机 PRG 已被抹 0xFF 仍逐帧同值＝**G1 运行时零 ROM 代码**的现跑证人）。

## 3. ★哑门 A（真缺陷，已修）＝`tools/routine_equiv.js` 缺省参数＝"0 比对冒充 PASS"

① **机理**（一行代码两支不同源）：

```js
const SAMPLES=+((process.argv[2]||"1").match(/^\d+$/)?process.argv[2]:1);
```

校验的是 `process.argv[2]||"1"`，**取值取的却是 `process.argv[2]` 本身** ⇒ 不带参数时条件为真、取到 `undefined`、`+undefined=NaN` ⇒ `for(let s=0;s<SAMPLES;s++)` 一次都不进。两个 stage 的比对循环同源失效。

② **修前实测**（跑的是修前字节，sha256 `fb540f2c6d65691a…`；为让相对 `require` 解析，把修前件临时放同层目录跑，跑完移出，`git status` 复归）：

```
ROUTINE EQUIV PASS(stage1): 0 函数×状态 全一致
IDIOM GATE PASS: 0 例程×状态 黑盒全一致
PREFIX_noarg_rc=0        ← 且中间照样打印 919 行 `idiom ✓ <例程名> (NaN 状态 × 整例程黑盒)`
```

⇒ **零比对、`rc=0`、两行 `PASS`、919 行看起来像逐例程过账**＝本线最便宜的一枚假绿。（同一枚工具的 `(NaN 状态 …)` 字样就是它的现场指纹。）

③ **修法**（已入库，sha256 `948e876081f3bc94…`，+17/−1）：缺省＝1；显式值必须是 `≥1` 的整数，否则 `rc=2` 退出；另补两枚末闸＝`checked===0` ⇒ stage1 判红、`c2===0` ⇒ stage2 判红（"全部例程被 LIMIT 跳过＝仪器失灵，不是等价"）。修后现场：

| 调用 | 修前 | 修后 |
|---|---|---|
| 无参数 | `PASS(stage1): 0`／`IDIOM GATE PASS: 0`／`rc=0` | `PASS(stage1): 131070`／`IDIOM GATE PASS: 910`／`rc=0`（**真跑**，与 §0/§1 引用的历史值 `131070` 逐字同） |
| `0` | `PASS: 0`／`rc=0` | `ROUTINE EQUIV ABORT: …（收到 "0"）`／`rc=2` |
| `abc` | 旧版静默当 1 | `ABORT …（收到 "abc"）`／`rc=2` |
| `-1` | 旧版当 1（`match` 不过→取 1） | `ABORT …（收到 "-1"）`／`rc=2` |
| `4` | `524280`／`3643`／`rc=0` | `524280`／`3643`／`rc=0`（**逐值不变** ⇒ 补丁没动判据，只挡空转） |

④ **影响面（据实，不扩大也不缩小）**：
- 该工具**不在** `tools/ci_js_battery.sh` 的门名册里（`grep -c routine_equiv` → 0）⇒ 电池从未代它背书，CI 读数不受影响；受影响的只有**手工引用**（`HANDOFF.md`／`equivalence-debt.txt` 里那些 `routine_equiv stage1 131070＋stage2 3639` 字样＝当年是**带参数**跑的，数值本身与今天同形可复现，见 §2 第 9 行＋§3-③）。
- 它**未被任何校验单钉住**＝`grep -rl routine_equiv evidence/**` 只命中两份域名册（`p5b148_parse_audit.json`／`p83_roster.json`，名字面非哈希），`tools/proposals/pins.sha256`（42 行 `--strict --quiet -c` rc=0）不含它 ⇒ 改它**不需要**重钉；本批跑完固定点与九子门自证无连锁。
- 它是 workshop 仪器，**不在**冻结名册（电池／负对照仪器／`workshop/README.md`／差分仪）也不在 `implementations/rust/**`／`.github/**`／idiom／golden／契约件 ⇒ **修法在白名单内**，与段 236 那两笔"改生产件⇒只交读数等裁决"不同类。

## 4. 哑门 B（同类，**只交读数不修**，等裁决）＝差分仪 `frames=0` 也是空壳 PASS

现跑：`node tools/machine_xcheck.js 0 --compiled --buf-every 1 --tape tapes/tape_script.json`
⇒ `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=0)`，`rc=0`。

- **为什么 CI 没被它骗**：电池不信 `PASS` 字样，它用 `EXP_XCHECK_FRAMES=600`／`EXP_XCHECK_BUF=600` 去 `allgrep` 日志里的帧数与 `buf checks=`（注释原话＝"`PASS` 不等于像素腿比过"）⇒ 电池那两道 `game_xcheck_tr/cmp` 与两枚长跑腿都在 grep 后头。**手工侧无这层 grep**，所以 §2 第 7 行我把每带 `buf checks` 与帧数逐带并记（＝`3600/3600/20000/20000/60000` 恰等）。
- **为什么本批不修**：差分仪＝被两本台账钉住的承重件（`eacae86f0c727079`），沿袭段 236/246 口径＝只交读数＋验证过的修法。修法同样是一行末闸（`N<1` 或 `--buf-every 1` 而 `bufChecks!==N` ⇒ `exit 1`），等裁决后随重钉一起做。

## 5. 一条**不可复现**的历史读数＝`wall4` 带缺件（照登，不伪绿也不伪红）

- 台账里"五带＋advL2/3/4＋wall4 **9/9 PASS**"的第 9 带＝`tape_wall4_prefix`（段 b112：`reset@26278` 后 `f29158` `frame()` 永不返回的那枚活锁带）——★**不在仓内**（`find . -name "*wall4*"` → **0 命中**）。⇒ 那条历史读数今天**不可复现**，本批口径＝**8 带全绿＋1 带 NA（前提不在盘上）**。
- ★但该 bug 类**并非无人守**：b112 的根因是"同进程第二次 boot 时 `applyIdioms` 把 shell 当原件存回"，载体属性＝带 `resets` 的带子。仓内现有 `tape_advL2.json(resets=[23504])` 与 `tape_play_l8.json(resets=[38149,60843,86393])` 都走差分仪的 reset-tape 通道；§2 第 8 行 `advL2` 全长 state 锁步 **PASS** 就是第二次 boot 之后的逐帧对拍，CI 长跑腿（`full` 档）用的正是 `play_l8`。⇒ 缺的是**那一枚具体带子的可复现性**，不是"二次 boot 无证人"。
- 建议（等裁决，与开项②"新增带子"同批）：`tapes/**` 属本线写权，可补录一枚同型带（同 bot 脚本＋同 seed＋`reset@26278`）入仓，把这条历史账换成现账。

## 6. 三条**口径勘正**（都是"抬头/标签与实物不符"，零判据变动）

① `span_audit.js` 打印的"**例程=N**"数的其实是 **span 段数**：现读 `idiom/index.js`＝`modules 19 / routines 919 / spans 932`，与它打印的 `例程=932` 对得上；而 §1 抬头写的是"905 例程/19 域"、b164 那条闸门注记写的是"931 例程"。⇒ 三者说的不是同一个量：`932`＝span，`919`＝例程（＝差分仪 `EXP_XCHECK_IDIOM_ROUTINES` 钉值），`905` 是 12-08 前的旧例程数。本批只登记口径，不改它的输出（改输出＝改判据＝要记账）。
② 根 `HANDOFF.md` **§0/§1 抬头陈旧**（自述 2026-12-08 b263）：`DEBT 2181`／`覆盖 h41 并集 99.19%`／`905 例程`三行与本批现值（§2 第 1/6 行＋§6-①）不符；台账本体第 2722/2785 行早已是 `DEBT REMAINING 0 — TERMINAL CLOSED`。⇒ 段 273 已加指针，历史段一字未改。
③ **覆盖线的两个数不是同一把尺**：`99.19%`（h41 并集，12-08 口径，含 $FCE1 自旋 246.7 万永久否决 ⇒ 天花板 99.66%）vs 本批 `hotreg` 现值 `100.00%/uncovered_instr 0`（仓内 29 枚 bin 并集＝22.78G 指令）。后者说的是"**已取证执行面**里未落 idiom 的指令数＝0"，前者是另一套并集口径的旧值。⇒ 别把 `99.19%` 读成"还差 0.81% 的活"，也**别**把 `100.00%` 读成"整张 ROM 都落 idiom"（未取证的面由 DEBT 线§2 第 1 行管，不是这条）。

## 7. 完成度判定（只交读数＋两条限定，不代裁）

| 条目 | 现跑结论 | 限定 |
|---|---|---|
| **G1** 运行时零 ROM 代码 | **过**（§2 第 7/8 行＝8 带逐帧 CPU 状态锁步，其中 5 带含逐像素；`erase` 抹 59892 字节 PRG 仍逐帧同值） | 取证面＝仓内带子的帧集合；带子之外的分支不在这一条的覆盖面内 |
| **G2①** 覆盖 ≥99% | **过**（`100.00%`／`uncovered_instr 0`／`runs 0`） | 口径＝"已取证执行面 100% 落 idiom"，不是"全部 ROM 落 idiom"（§6-③） |
| **G2②** DEBT 台账清零 | **过**（`COLD-UNCOVERED=0`；`HOLD-WAIVER rows=16 waived=16`；`REHEAT-REVIVE=0`） | ★这个 0 **依赖用户 12-08 拍板的 ADR-004-A 方案 A**：16 枚块至今"当前证据覆盖内不可证"，是**留账可复活的豁免**（取指足迹复热即自动回冲），不是"已证为数据"。要不要把这条判成"清零"，是政策裁决而非技术裁决 |
| **G2③** 冷块静态证据通道 | **在册且被使用**（`tools/static_reach.js` 可达闭包 ⇒ `translated/static_audit.json`；台账每行注 hist/入口/镜像三类证人，`tools/ledger_hist_scan.py` 常驻复扫） | 通道产的是"否证到站"式证据，随带集扩张要重跑（本批已示范：带集缩到 29 枚时第 2 行口径变弱） |

⇒ 交付面另查：`doubledragon_js/index.html`(24,050 B)＋`dd2-bundle.js`(27,604,332 B)＋`idiom/`(19 模块)＋`gen/` 在位；bundle 与 `gen/` 的最后一次提交同为 `dc9ab267`，`idiom/` 最后一次改动更早（`16cb5544`，纯 doc 串）⇒ **bundle 不落后于 `idiom/`+`gen/`**。

## 8. 本批**没有**做的事（开项账不变）

`.github/**` 一字未动 ⇒ 仍未证明"仓内 commit 在 Actions 上跑 JS battery"（＝issue #2 第 3/4 条 checkbox 的本义，要开项 A 授权）；八条开项（甲⇄乙／新增带子／`banks.gen.js`／`mos6502.js:142`／可否代发 issue／动冻结电池／88 份不受钉正文／`multispan-busy` 的 `expect`）逐条仍在等裁决，本批**新增一条同型开项**＝§4 那枚差分仪末闸。本线在 issue #2 上**仍未发言**（开项⑤未批）。
