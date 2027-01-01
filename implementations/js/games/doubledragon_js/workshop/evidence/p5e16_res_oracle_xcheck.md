# P5e16 · RES 路 ⇄ oracle（jsnes）**同帧锁步对拍**：那条「jsnes 无原语」的盲区句不成立，且对拍抓到真分叉

取证时间：2027-01-01（本机 v22.23.2／workshop=`/tmp/p5b168dev`，HEAD `3ce7e696`）。
被审的那一句＝`evidence/p5d3_res_pin.md:45` 末节「只登记不作判据」里照登的
**「oracle（jsnes）对 RES 路未对拍——jsnes 无同粒度『只拉 RES 线』的原语」**（`README.md:57-58` 同文照登）。
所有读数来自落盘 json／日志（`instrument.toolSha` 逐枚现读），非手记。
差分仪 `tools/machine_xcheck.js` sha `eacae86f0c727079…` **一字未改**；`tools/ci_js_battery.sh` sha `f2989a0394fe…` **一字未改**；
oracle＝盘上那份 jsnes，sha `e81220c24e33c454…`（行号一律现读自这份字节）。

**本批三句话**：① 那句盲区句**不成立**——jsnes 有 RES 专用原语（§①）；② 把这条腿做出来以后**当场分叉**——
复刻侧复位把 SP 强制成 0 再减 3，oracle 从**当前 SP** 减 3（§③④⑥）；③ 既有电池不但不报，还在给这个错值**盖章**（§⑧）。
修法只有**一个语句**，已在沙箱验证（§⑦），但它在白名单外 ⇒ **只交读数与修法，不擅动**（§⑨）。

## ① oracle 侧确实有同粒度原语（读的是钉在盘上的那份字节）

| 符号／事实 | 行号（现读） | 语义 |
|---|---|---|
| `IRQ_RESET = 2`（与 `IRQ_NORMAL=0`/`IRQ_NMI=1` 同族） | `:839` | `requestIrq` 的第三种类型 |
| `requestIrq(type)` 的 `IRQ_RESET` 支 | `:1110`／`:1117` | 只置 `cpu.resetPending=true` |
| `emulate()` 开头消费 `resetPending` | `:1422`／`:1424` | ⇒ `_interruptSequence(VECTOR_RESET)` |
| `_interruptSequence(vector, isBrk)` | `:2115` | 两次哑读 opcode ＋ 中断序列 |
| reset 专属支（注释「pushes as reads」） | `:2122` 起 | **三次「读作写」压栈**：R/W 保持高 ⇒ SP 减但**不写**；随后取 `$FFFC` 向量＋置 I；**不清 RAM／不重建 ppu·papu·mapper** |
| `NES.reset()`＝**POWER** 语义（另一码事） | `:10402` | 重建 `cpu`/`ppu`/`papu`/mapper ⇒ 与 RES 线不同轴 |
| jsnes 自己的 mapper 就在用它 | 共 **10** 处（:7030, :7475, :7563, :7817, :8987, :9117, :9272, :9476, :9557, :9979） | 不是死代码 |
| `CPU` 构造器 `this.REG_SP = 0` | `:867` | ⇒ 冷启动那一次复位＝`0−3=$FD`（§⑥ 的巧合来源） |

⇒ **结论**：RES 路**可以**对拍，且复刻侧有同粒度注入点（`cpu.resetPending=true`，与 `tools/p5d3_res_pin.js:115` 用的同一枚字段）。
本批把这条腿做出来＝`tools/p5e16_res_oracle_xcheck.js`（sha `cef249203400…`）。

## ② 仪器口径（为什么另立一件而不改差分仪）

- 快照字段**逐枚照搬** `tools/machine_xcheck.js` 的 `snapO/snapM`（`cycles,pc,sp,a,x,y,st,irq,ramhash,v,line,odd`＋帧缓冲）⇒ 读数与既有 40 道门直接可对照；差分仪字节**一字未改**（钉值 `eacae86f0c72…`）。
- 冷重启（tape 的 `resets`）＝POWER 语义 ⇒ 见到就**拒绝跑**（`throw`），防两种语义混一本账。
- `--res F[,F…]` 在**跑该帧之前**注入（与 p5d3 同时机）；`--res-side both|ours|oracle`＝牙齿对照；`--no-res`＝基线对照；`--sp-probe K`＝逐事件连记 K 帧双侧 `sp/pc/cyc`（定位用，不作判据）。
- 退出码＝分叉帧数 0?0:1；json schema `dd2-p5e16/v1`（`instrument.toolSha`／`oracle.sha`／`oracle.primitive`／逐事件 `events[]`／逐帧 `divergences[]`／`fieldsEverDiverged`）。
- `--max-fails K`（缺省 8＝与差分仪同口径）＝本批新增，来由见 §⑤；截断现在**显式记账**（日志 `STOPPED_EARLY`／json `stoppedEarly`／`framesRun`）。

## ③ 主证：双侧同帧拉 RES 线 ⇒ 当场分叉，字段只有 `sp`

| 腿 | 作用 | rc | verdict | framesRun | 事件 | 分叉帧 | 分叉字段 | 每事件愈合 | buf |
|---|---|---|---|---|---|---|---|---|---|
| `L1_base` | 基线对照（不注入 RES）⇒ 本工具自身不造分叉 | 0 | `RES_XCHECK_PASS` | 600/600 | 0 | 0 | — | — | 0 |
| `L2_both` | 主证腿（双侧同帧注 RES） | 1 | `RES_XCHECK_FAIL` | 600/600 | 1 | 1 | sp | 1 帧×1 枚 | 5 |
| `L3_teethours` | 牙齿对照：只注复刻侧必红 | 1 | `RES_XCHECK_FAIL` | 308/600 | 1 | 8 | a,cycles,pc,ramhash,sp,st,v,x,y | 8 帧×1 枚（带 ramhash 的事件帧：300） | 0 |
| `L4_teethoracle` | 牙齿对照：只注 oracle 侧必红 | 1 | `RES_XCHECK_FAIL` | 308/600 | 1 | 8 | a,cycles,pc,ramhash,sp,st,v,x,y | 8 帧×1 枚（带 ramhash 的事件帧：300） | 0 |
| `L5_long_interp` | 长腿·解释器路（100k 帧 3 枚事件） | 1 | `RES_XCHECK_FAIL` | 100000/100000 | 3 | 157 | ramhash,sp | 1 帧×1 枚／22 帧×1 枚／134 帧×1 枚（带 ramhash 的事件帧：20000,80000） | 99843 |
| `L6_long_compiled` | 长腿·compiled+idiom 路（同带同事件） | 1 | `RES_XCHECK_FAIL` | 100000/100000 | 3 | 157 | ramhash,sp | 1 帧×1 枚／22 帧×1 枚／134 帧×1 枚（带 ramhash 的事件帧：20000,80000） | 99843 |
| `L8_manyevents` | 多事件腿（20k 帧 19 枚事件） | 1 | `RES_XCHECK_FAIL` | 20000/20000 | 19 | 124 | ramhash,sp | 1 帧×14 枚／22 帧×5 枚（带 ramhash 的事件帧：5000,9000,13000,14000,19000） | 81 |

- **L1 基线**（同帧数同带子不注入）＝PASS／`fields={}` ⇒ 红**不是**本工具自己的快照造的。
- **L2 主证**＝帧 300 分叉，注入前双侧 SP 都＝`$f8`，帧末 oracle＝`$f5`（当前 SP−3）／我方＝`$fd`（0−3）；下一条帧（301）起逐枚相等（游戏自己的 init 重装 SP）⇒ 这条带子上愈合 1 帧。
- **L3/L4 牙齿**＝只注单侧必红（a,cycles,pc,ramhash,sp,st,v,x,y）⇒ 这条腿有牙，不是摆设。
- **分叉前的帧**逐枚相等（`divergenceBeforeFirstEvent` 全空）⇒ 分叉只由注入的 RES 事件引起。

- **没有一枚红来自像素**＝逐腿 `failCount` 与 `divergentFrames` 逐枚相等（L2_both failCount=1／divergentFrames=1／buf checks=5；L3_teethours failCount=8／divergentFrames=8／buf checks=0；L4_teethoracle failCount=8／divergentFrames=8／buf checks=0；L5_long_interp failCount=157／divergentFrames=157／buf checks=99843；L6_long_compiled failCount=157／divergentFrames=157／buf checks=99843；L8_manyevents failCount=124／divergentFrames=124／buf checks=81）⇒ 分叉全部落在状态字段上；愈合之后的逐像素抽检（`--buf-every`）全部相等＝帧缓冲层没留下可见差异。

## ④ 分叉**不总是一帧**：长带上 SP 差异会写坏 RAM

- L8＝20000 帧 **19 枚**事件 ⇒ 分叉帧共 124 枚；逐枚愈合＝1 帧×14 枚／22 帧×5 枚（带 ramhash 的事件帧：5000,9000,13000,14000,19000）。
- 愈合 22 帧的那 5 枚事件字段多了 `ramhash`＝**真的写坏了内存**，不是寄存器层的瞬时噪声。
- 两条 100k 帧长腿（L5 解释器路／L6 `--compiled --idiom` 路）字段与愈合距离同形（见上表）⇒ 快路径与地道层外壳都不是豁免路。
- **地址级归因**（`/tmp` 诊断件，只作归因不作判据）：
  - 事件帧 5000（tape_long.json）：首个分叉帧 5000，差异地址 **14 枚**，其中栈页 `$0100-$01FF` **14 枚**、非栈页 **0 枚**；复位后 SP：oracle `$fc`／我方 `$fd`；RAM 重新相等＝帧 5022。
    栈页样本（地址:oracle/我方）＝0x1ef:0/af 0x1f0:40/0 0x1f1:0/40 0x1f2:1/0 0x1f3:0/1 0x1f5:20/0 0x1f6:ec/20 0x1f7:1/ec ⇒ 同一份内容**整体错开一格**。
  - 事件帧 14000（tape_long.json）：首个分叉帧 14000，差异地址 **27 枚**，其中栈页 `$0100-$01FF` **27 枚**、非栈页 **0 枚**；复位后 SP：oracle `$f0`／我方 `$fd`；RAM 重新相等＝帧 None。
    栈页样本（地址:oracle/我方）＝0x1e2:90/ff 0x1e3:ff/7f 0x1e4:7f/ff 0x1e5:ff/1 0x1e6:1/ff 0x1e7:ff/f9 0x1e8:ff/23 0x1e9:20/0 ⇒ 同一份内容**整体错开一格**。
  ⇒ 机理闭合：cycles 逐帧相等（同一指令流）∧ 只有 SP 不同 ⇒ `JSR`/`PHA`/`RTS` 的落点整体错一格 ⇒ 栈页内容分叉 ⇒ `ramhash` 分叉，直到 SP 绕回或游戏重刷 SP 才愈合（愈合帧与 L8 的 22 帧逐枚吻合）。

- **采样哈希 ⇄ 全内存**（另一件 /tmp 诊断件＝同带／同事件表／同注入时机，只把 ramhash 换成 0x000-0x7FF 逐字节）：
  同一条 tape_long.json／20000 帧／19 枚事件 ⇒ 全内存视角下**有差异的帧合计 110 枚**（采样哈希视角＝124 枚）。
  逐事件（采样愈合帧数 ⇄ 全内存首叉帧／差异帧数／最大同时差异地址枚数／全内存重新相等帧）：
    事件帧 1000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 2000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 3000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 4000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 5000：采样愈合 22 帧 ⇄ 全内存首叉 5000／差异 22 帧／最大同时差异地址 15 枚／全内存重新相等 5022
    事件帧 6000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 7000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 8000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 9000：采样愈合 22 帧 ⇄ 全内存首叉 9000／差异 22 帧／最大同时差异地址 14 枚／全内存重新相等 9022
    事件帧 10000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 11000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 12000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 13000：采样愈合 22 帧 ⇄ 全内存首叉 13000／差异 22 帧／最大同时差异地址 14 枚／全内存重新相等 13022
    事件帧 14000：采样愈合 22 帧 ⇄ 全内存首叉 14000／差异 22 帧／最大同时差异地址 14 枚／全内存重新相等 14022
    事件帧 15000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 16000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 17000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 18000：采样愈合 1 帧 ⇄ 全内存首叉 None／差异 0 帧／最大同时差异地址 0 枚／全内存重新相等 None
    事件帧 19000：采样愈合 22 帧 ⇄ 全内存首叉 19000／差异 22 帧／最大同时差异地址 15 枚／全内存重新相等 19022
  ⇒ **口径提醒**＝入库工具的 ramhash 是每 7 字节采样的滚动哈希（照搬差分仪），2048 枚地址只看得到 293 枚⇒ 它愈合了**不等于**内存逐字节相等；栈页里没被重新用过的陈旧字节可以长期不同。这不是新的行为分叉（愈合后的逐像素抽检仍全等），但**不许**把它读成内存层无差异。

- **同一枚事件帧，两种事件历史**（本批的闭合项：上一段那条“未闭合疑点”就此了结）：
  全内存视角（同一份诊断件／同一条 tape_long.json／同一枚事件帧 14000）：
    19 枚事件历史＝差异 22 帧／最大同时差异地址 14 枚／重新相等帧 14022；单事件历史＝差异 747 帧／27 枚／重新相等帧 14747
  采样视角（入库工具，与上一行同一时间线）＝`L10b_single_e14000[maxFails=900]` 分叉帧 747／framesRun 20000/20000／愈合 747 帧
  ⇒ 两条结论：① **逐事件愈合距离不是常量，是“此前发生过多少次复位”的函数** ⇒ 本件不宣称任何上界；② 上一段照登的那条“14000 有 27 枚地址在 100 帧窗口内一直没等”**是本诊断件自己的窗口只开到 14100 帧造成的截断读数**，把窗口拉到 20000 帧后同一时间线在帧 14747 重新相等 ⇒ 疑点闭合，不是行为分叉。
  另有一笔**真的不闭合**照登＝diffOf 不比对 dmc／apuFc／apuFs／dot／banks（jsnes 侧 banks:[m.prgAddress?0:0] 是常量桩），⇒ 本工具的「愈合」只覆盖上面那 12 枚字段＋每 7 字节采样的 ramhash。
  复现性＝同一条诊断件（事件帧 14000／窗口 14100 帧／工具字节未变）跑两遍 ⇒ 落盘 json 逐字节相同（`cmp` 逐字节相同）⇒ 上面两行不是抖动。

## ⑤ 仪器自揪：缺省上限把三枚事件吞成一枚（先咬了自己一口）

- 第一轮 L5 沿用差分仪的「8 枚分叉帧即 `break`」⇒ 日志只到 `None/100000 帧`、`resEvents=1`（明明给了 3 枚事件）、`divergentFrames=8`、结论行照样打印 `frames=100000` ⇒ **读起来像跑满了全程**。
- 落盘件仍留作证人：`L5_long_interp[round1 maxFails=8]`（`toolSha 72ae5a3b6a2f…`＝加参数**之前**的字节）。
- 修＝新增 `--max-fails`（长腿给 400）＋结论行改成 `framesRun=实际/请求`＋截断时打印 `STOPPED_EARLY`、json 记 `stoppedEarly`；修后同一腿第二轮＝`resEvents=3`。
- 牙齿腿（L3/L4）**故意**仍用缺省 8＝牙齿只需见红；这一点写进 json `blindSpots`，不装作跑满了。

## ⑥ 根因＝复刻侧一行（现读行号）

- 位置：`implementations/js/machines/cpu/mos6502/mos6502.js（经 workshop/core/cpu/mos6502.js 符号链接进入本线）`**:142**
  `if(this.resetPending){ this.resetPending=false; `**`this.sp=0;`**` …三次 read 递减… }`
- oracle＝从**当前 SP** 减 3；我方＝每次复位**强制** `SP=0` 再减 3 ⇒ 恒为 `$FD`。
- 为什么以前看不见：构造器（`:54`）写 `this.sp=0` ⇒ **只有冷启动那一次**两者巧合相等；而既有 oracle 覆盖里的复位事件**全是 POWER 语义**（tape 的 `resets` ⇒ 双侧各自冷启动），从来没有「同一时间线上拉一次 RES 线」。
- POWER 路的证人（**未改的**差分仪）＝`node tools/machine_xcheck.js 600 --tape <tape_script+resets:[300]> --buf-every 1（差分仪字节 eacae86f0c72… 一字未改）` ⇒ `frame 599: ok (29788 cyc)`（同帧同带的 POWER 语义一直绿＝这正是「为什么没人看见」的形状）。

## ⑦ 修法验证（沙箱，**未上仓**）

沙箱＝`/tmp/p5e16/fixsb/doubledragon_js`（整树复制，`core/cpu/mos6502.js` 由符号链接换成实物副本；`boards/**` 必须真复制，Node 走 realpath）。
补丁＝**只删一个语句**：`machines/cpu/mos6502/mos6502.js:142` 里的 ` this.sp=0;`（`diff` 只有一行）。

| 沙箱腿 | 作用 | F0＝未打补丁（＝复刻正本语义） | F1＝打补丁 |
|---|---|---|---|
| `ctl_no_res` | 基线：不注入 RES | `RES_XCHECK_PASS` 分叉帧 0／字段 —／framesRun 600/600 | `RES_XCHECK_PASS` 分叉帧 0／字段 —／framesRun 600/600 |
| `ctl_res300` | 600 帧单事件 | `RES_XCHECK_FAIL` 分叉帧 1／字段 sp／framesRun 600/600 | `RES_XCHECK_PASS` 分叉帧 0／字段 —／framesRun 600/600 |
| `ctl_res_mid` | 3000 帧 2 枚事件 | `RES_XCHECK_FAIL` 分叉帧 135／字段 ramhash,sp／framesRun 3000/3000（**跑满**；round1 截断＝60 枚停在 2059/3000） | `RES_XCHECK_PASS` 分叉帧 0／字段 —／framesRun 3000/3000 |
| `ctl_res_21k` | 21000 帧 4 枚事件（长带上） | `RES_XCHECK_FAIL` 分叉帧 179／字段 ramhash,sp／framesRun 21000/21000（**跑满**；round1 截断＝60 枚停在 10038/21000） | `RES_XCHECK_PASS` 分叉帧 0／字段 —／framesRun 21000/21000 |
| `ctl_res_compiled` | compiled+idiom 路 | `RES_XCHECK_FAIL` 分叉帧 1／字段 sp／framesRun 600/600 | `RES_XCHECK_PASS` 分叉帧 0／字段 —／framesRun 600/600 |
| `ctl_teeth_ours` | 牙齿：只注复刻侧 | `RES_XCHECK_FAIL` 分叉帧 300／字段 a,cycles,pc,ramhash,sp,st,v,x,y／framesRun 600/600（**跑满**；round1 截断＝8 枚停在 308/600） | `RES_XCHECK_FAIL` 分叉帧 300／字段 a,cycles,pc,ramhash,sp,st,v,x,y／framesRun 600/600（**跑满**；round1 截断＝60 枚停在 360/600） |

- **F0 逐枚复现仓库读数**（同一台机器／同一份工具字节，只是沙箱未打补丁）⇒ 沙箱本身不改变结论。
- **交账后自查＝这张表当时有四格是截断读数（那里的「分叉帧 60/60/8/60」只是下限，不是总数）⇒ 已抬高 `--max-fails` 补跑到终点**（工具字节一字未变；round1 落盘件与日志全部保留作证人，逐字段钉在 json `truncationFollowUp.rounds`）：
  F0 `ctl_res_mid` FAIL＝分叉帧 **135**／framesRun 3000/3000（跑满；round1 截断＝60 枚停在 2059/3000 ⇒ 那是下限）；F0 `ctl_res_21k` FAIL＝分叉帧 **179**／framesRun 21000/21000（跑满；round1 截断＝60 枚停在 10038/21000 ⇒ 那是下限） ⇒ 原来那句「F0 的 60 枚是下限」现在换成真数；两枚 F1 腿用**同一个** `--max-fails 60` 本来就跑满（`divergentFrames=0` ⇒ 永远撞不到上限）⇒ 对照仍然公平。
  F0 `ctl_teeth_ours` FAIL＝分叉帧 **300**／framesRun 600/600（跑满；round1 截断＝8 枚停在 308/600 ⇒ 那是下限）／F1 `ctl_teeth_ours` FAIL＝分叉帧 **300**／framesRun 600/600（跑满；round1 截断＝60 枚停在 360/600 ⇒ 那是下限） ⇒ 牙齿只证明「这条腿仍会红」；补丁后它照样红＝600 帧带里 RES@300 之后每帧都分叉、不再愈合 ⇒ 300 枚＝600−300 的形状自洽。
  **补跑口径（诚实交代）**＝工具字节全程未变（`cef249203400…`）；沙箱 `core/cpu/mos6502.js` 在补跑 F0 腿时**临时**换成复刻正本字节 `fcd001206fcc…`，跑完还原成打补丁态（`c9ee7c7ff33c…`）＝仓库字节全程未动；换核／还原的时刻与 sha 逐行照登：
  `fix/F0full.log`：2027-01-01T13:31:40Z F0_core_now=fcd001206fcc repo=fcd001206fcc
  `fix/F0full.log`：2027-01-01T13:34:46Z restored_core=c9ee7c7ff33c expect=c9ee7c7ff33c
  `fix/F0full.log`：2027-01-01T13:34:46Z F0FULL_DONE
  `fix/teethfull.log`：2027-01-01T13:40:52Z start core=c9ee7c7ff33c (expect c9ee7c7ff33c＝F1)
  `fix/teethfull.log`：2027-01-01T13:40:58Z F0 core=fcd001206fcc
  `fix/teethfull.log`：2027-01-01T13:41:03Z restored core=c9ee7c7ff33c expect=c9ee7c7ff33c
  `fix/teethfull.log`：2027-01-01T13:41:03Z TEETH_DONE
  round1 证人件＝`fix/F0_ctl_res_mid.json`／`fix/F0_ctl_res_21k.json`／`fix/F0_ctl_teeth_ours.json`／`fix/F1_ctl_teeth_ours.json`
  轮次间的仓库漂移＝`git diff --name-only 8e8f5099 babbcb1e` 现读只有 `HANDOFF.md`（round1 腿读于本件引入提交 `8e8f5099`，round2 读于 `babbcb1e`）⇒ 两轮读的是**同一份**工具／复刻核心／oracle／tapes 字节。
  **★自纠（本轮抓到的是生成器自己的缺陷，不是新读数）**＝第一版把 provenance 现读自仓库状态＝`introducedByCommit` 用 `git log -1 -- <本件>`、`round2ReadAtHead` 用 `git rev-parse HEAD`⇒ 两枚都随 HEAD 动；本件 push 之后再跑一遍生成器，round1 的出处就被改钉成本枚新提交
  抓到方式＝入库后又跑一遍生成器 ⇒ `cmp` 当场报不同（首枚差异见 firstDiff）⇒ 不是证据件被手改，是生成器把**环境**读成了**判据**。首枚差异＝第 2363 行／第 54498 字节（钉死版 57026 B ⇄ 漂移版 57005 B）⇒ 首枚差异正落在 `truncationFollowUp.repoDriftBetweenRounds.filesChangedInBetween` 之内。
  症状逐字段对照＝钉死版 `workshopHead=babbcb1e`／`introducedByCommit=8e8f5099`／`filesChangedInBetween=['HANDOFF.md']` ⇄ 漂移版 `workshopHead=3ce7e696`／`introducedByCommit=3ce7e696`／`filesChangedInBetween=[]`
  ★证人耐久性（照登，不当已闭合）＝两枚证人件在宿主有两处等价副本 /tmp/p5e16/ 与 /tmp/p5e17_preserved/（sha 相同，非入库件）⇒ 生成器取先存在的一枚；两处都被清时本块会整块消失（不是被手改）⇒ 两枚 sha 钉在这里，日后凭 sha 仍可辨认或重建证人
  修法＝provenance 改钉两枚常量（SC_ROUND1_COMMIT／SC_ROUND2_HEAD）⇒ 本块与 HEAD 无关；顶层 `workshopHead` 仍现读 HEAD，但它只是派生环境照登、不进任何判据（也不进任何台账）
  随动口径写死在这里以免下次再被骗＝两枚提交号是钉死的常量 ⇒ 本块与当前 HEAD 无关，换任何 HEAD 重派生都逐字节相同；顶层 `workshopHead` 是**派生环境照登**（随 HEAD 动）⇒ 严格说「重跑生成器逐字节相同」只在同一 HEAD 下成立，跨 HEAD 只这一枚随动，其余字段（含上面整段 provenance）与 HEAD 无关。
  md 生成器不读仓库状态（只读 json）⇒ 同期在漂移后的 json 上重跑 md ⇒ 两件一起漂；修 json 生成器即两件同时回到稳定。证人件 sha＝钉死版 `9962c1c1c3d502536cc0bf638cd927345676aa08344eaf961bf46c6740b41c60`／漂移版 `8494a689b45f54d10863f1223c064b66408197a4b619b1a0267b3194e78adde2`（两枚都在宿主 `/tmp`，非入库件）。
- F1 全部转绿：不注入仍绿（不是把判据调松）；单事件／中带／**21000 帧 4 枚事件**／compiled+idiom 全 `divergentFrames=0`。
- **腿没被弄哑**＝F1 的牙齿腿仍 `RES_XCHECK_FAIL`（跑满分叉帧 300／framesRun 600/600）⇒ 修的是语义不是判据。
- POWER 路在补丁后仍绿（未改的差分仪，同一条冷启动带）＝`MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=600)`（rc=0）⇒ 构造器 `sp=0` 的巧合仍成立，修法不动冷启动。
- **既有仪器的随动账**（同一条 `pause` 带，3600 帧，RES@2000，`--mode control`）：
  未打补丁 sig＝f0 sp=$fd pc=ph$ff85 ／ f2000 sp=$fd pc=ph$ff85；打补丁 sig＝f0 sp=$fd pc=ph$ff85 ／ f2000 sp=$eb pc=ph$ff85
  开机那枚仍 `$fd`（双侧同值），RES 那枚 `$fd`→`$eb`。
  仪器自身 `PASS mode=control band=pause segs=2 sigs=2 gates=20` rc=0 ⇒ **分叉不在仪器，在判据**（§⑧）。

## ⑧ 既有电池不但不报，还在给错值盖章

- `tools/p5d3_summarize.js:109  if(s.sp!=="fd") bad("B", …)`＝六条带子所有跨 RES 的 sig 都按 `sp==fd` 判绿；
- `tools/p5d3_res_pin.js:12 注释「sp==0xFD（清栈后三次压栈）」`——注释把 `$FD` 说成「清栈后三次压栈」＝把 bug 当成了语义；
- 二者都是**instrumentation 层**的字，本批在白名单外 ⇒ 不动。
- ⇒ 落地顺序必须＝**同一批**改：删 `this.sp=0;` ＋把 B 判据改成 `sp ⇄ (复位前那一步的 sp − 3) & 0xFF`（并补 oracle 同帧证人），否则自家假红；本批已备好可复现的靶子（§⑦ 的 `pause` 带 `$eb`）。

## ⑨ 越界项＝需要裁决（不得擅动）

1. `implementations/js/machines/cpu/mos6502/mos6502.js:142` 的 `this.sp=0;` **删不删**＝改复刻本体语义，且该件在 `machines/` 共享层，越本线写权限白名单（`workshop/{tools,evidence,README.md}`）。
2. 若删 ⇒ `tools/p5d3_summarize.js`（B 判据）与 `tools/p5d3_res_pin.js`（抬头注释）必须同批改；两件都在钉值／越界面上。
3. 本批新工具**未进闸门**（`tools/ci_js_battery.sh` 一字未改）⇒ 全部读数只在本地；接进门要改闸门件＋门数账（现账 `smoke 27/26`、`full 42/41` 本批**一字未动**）。
4. 该 CPU 件同时被 `games/sabotage_js/workshop/boards/sabotage/machine.js` 使用 ⇒ 改它**同时改另一条游戏线**的语义，本批未测 sabotage 侧。
5. 前批遗留：`translated/js/banks.gen.js` 须从 tag `dd2-workshop-final-20261202` 恢复（`--rendered` 前提仍缺）；8 枚 P5e14 新腿接进电池；A（workflow 移进 `.github/workflows/`）／B（jsnes oracle 如何供进 runner）／C（`tools/machine_xcheck.js:13` oracle 路径可否参数化）三问**连续 8 批未答**。

## ⑩ 盲区照登（不得读成已覆盖）

- 修法未上仓（core/machines 层越本线写权限白名单）⇒ 本件只交读数与修法验证，不改本体
- 若删 `this.sp=0;`，tools/p5d3_summarize.js 的 B 判据必须同批改（现值钉 sp==fd 全绿＝错值）
- 该 CPU 件由 doubledragon_js 与 sabotage_js 共用 ⇒ 改它同时改另一条游戏线的语义，本批未测 sabotage 侧
- 本工具未进闸门（tools/ci_js_battery.sh 一字未改）⇒ 全部读数只在本地
- oracle≠真机：README:327-329 已声明 jsnes 若干语义与 NMOS 真机不同；本件只裁「复刻⇄oracle 同帧同语义」
- 分叉帧的判据是逐帧快照等（cycles/pc/sp/a/x/y/st/irq/ramhash/v/line/odd）；ramhash 是 0..0x7FF 每 7 字节采样的滚动哈希，不是全内存逐字节比对 ⇒ 归因另出 /tmp 诊断件
- L3/L4 单侧注入腿仍受缺省 --max-fails 8 截断（有意保留：牙齿只需见红）
- §⑦ 沙箱四枚截断读数已补跑闭合（round1 落盘件全部保留作证人）＝F0/ctl_res_mid＝round1 60 枚（framesRun 2059/3000＝截断）→ round2 135 枚（3000/3000＝跑满）；F0/ctl_res_21k＝round1 60 枚（framesRun 10038/21000＝截断）→ round2 179 枚（21000/21000＝跑满）；F0/ctl_teeth_ours＝round1 8 枚（framesRun 308/600＝截断）→ round2 300 枚（600/600＝跑满）；F1/ctl_teeth_ours＝round1 60 枚（framesRun 360/600＝截断）→ round2 300 枚（600/600＝跑满）。仍未跑满的只剩主 legs 的 L3/L4 单侧注入腿（受缺省 --max-fails 8 截断，有意保留：牙齿只需见红）
- diffOf 不比对 dmc／apuFc／apuFs／dot／banks（jsnes 侧 banks 是常量桩）⇒ 本件的「愈合」只覆盖 12 枚快照字段＋每 7 字节采样的 ramhash，不覆盖 APU／dot／mapper banks
- 分叉帧的**愈合距离是带子相关的**：`tape_script`（600 帧）1 帧、`tape_long` 1 或 22 帧 ⇒ 换带子要重测，本件不宣称上界。
- 诊断件（`/tmp/diag_memdiff.js`）＝仪器侧读数，只作地址归因，不与 jsnes 之外任何一方对拍，也不作判据。

## ⑪ 校验单与命名

- 三件＝`evidence/p5e16_res_oracle_xcheck.json`／`.md`／`.sha256`（裸格式三条＝工具＋json＋md）。
- 命名**故意不含 `_neg_`**＝闸门第 17 道门的 glob 是 `p5e*_neg_*.json` 且 `EXP_NEG_JSON_N=4`，一字不许动。
- json 由 `/tmp` 落盘读数**派生**（`mk_json.py`），md 由 json 派生（本件）；md 里没有一个数字是手抄的。
