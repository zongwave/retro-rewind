# P5e32＝`idiom-multispan-busy` 的 `BLIND` 从"带子读不到"升级为"静态不可达"（＋**开项②对这枚腿失效**）

缘起＝叠加乙档 12 条 route 里**唯一剩余的 `BLIND`** 是 `idiom-multispan-busy`（突变＝多区间外壳的重入
卫兵失效：`idiom/shell.js:50` `    if(busy[0]) return;` → `    if(0) return;`）。
`evidence/p5e14_idiom_shapes.md:153` 当时的口径是："`REENTER`＝0 是**读数 0**，不是'该支路不可能'"，
而段 268 的待做清单据此写下"要咬住这枚突变必须造一次真重入＝开项②（新增带子或 poke `$EBE6` NMI stub）"。
本件把那两句话换成**不依赖带子的结论**：在当前 919 枚例程的名册下，那枚卫兵**在任何输入下都到不了**
——所以加带子/加 poke 也咬不住它。全部本地读数，非 CI（`.github/**` 一字未动）。

## 1. 三条带子的 neg 腿实测＝全部 `BLIND`（仪器＝`tools/p5e2_game_xcheck_neg.js 82a4c659c2ddcbd4`，差分仪 `machine_xcheck.js eacae86f0c727079`，两枚一字未改）

| 带子 | 帧 | 正腿 | 负腿（突变后） | verdict | 证据件 |
|---|---|---|---|---|---|
| `tapes/tape_script.json`（在册门的缺省带子） | 600 | `rc=0` PASS | `rc=0`／无 FAIL／无 crash | `BLIND` | `evidence/p5e14_idiom_shapes.md`（P5e14 在册腿） |
| `tapes/tape_2p.json` | 11000 | `rc=0` PASS／`buf checks=11000`／idiom 例程 919 | `rc=0`／`failMarker=false`／`firstFailFrame=null`／`crash=false` | `BLIND` | `/tmp/p5e283/busy_2p.{log,json,rc}`（rc=0） |
| `tapes/tape_fuzz_long.json` | 3000 | `rc=0` PASS／`buf checks=3000`／idiom 例程 919 | 同上（`rc=0`／无 FAIL／无 crash） | `BLIND` | `/tmp/p5e283/busy_fuzzlong.{log,json,rc}`（rc=0） |

突变配方两发同一枚：正本 `idiom/shell.js` sha `e69b8dc14e2d8926…`（3326 字节）→ 突变 `f870ea4febcfaec3…`。
★**对照读数（换带子这招为何对 nmi 有效、对 busy 无效）**：同一支仪器把 `idiom-multispan-nmi` 换成
`tapes/tape_2p.json` 后在 frame 3043 变 `CAUGHT`（段 267 实测），而 busy 换同一条带子仍 `BLIND`
⇒ "带子不够长/不够花"这个解释对 busy **不成立**。

## 2. 插计数探针＝同一枚外壳闭包**从未被重入**（`reentry_same` 三档全 0）

| 带子／帧 | 仪器 | `entries` | `reentry_same`（撞卫兵） | `nesting_other`（别的壳套进来） | `maxDepth` |
|---|---|---|---|---|---|
| `tape_script`／600 | E2 探针 | 39242 | **0** | 1724 | 2 |
| `tape_2p`／11000 | E2 探针 | 3080447 | **0** | 162543 | 2 |
| `tape_fuzz_long`／3000 | E3 探针 | 508680 | **0** | 36130 | 2 |
| `tape_script`／600 | E4 边图探针 | 39242 | **0** | 1724 | 2 |
| `tape_2p`／4000 | E4 边图探针 | 525942 | **0** | 23417 | 2 |
| `tape_fuzz_long`／3000 | E4 边图探针 | 508680 | **0** | 36130 | 2 |

★两台**独立**探针在 `tape_script/600` 与 `tape_fuzz_long/3000` 上 `entries`／`nesting_other` **逐项相同**
（39242/1724、508680/36130）⇒ 插计数行没有改行为（与 `p5e14_shell_shape_probe.js` 头部那两道自检同口径的
旁证）。E2/E3 与 E4 的字段口径差一处：E2/E3 的 `multiEntries`＝**多区间壳的到站数**，E4 的
`multiEntries`＝**嵌套到站数**（故 E4 里 `multiEntries ≡ nesting_other`）；两台的 `entries` 定义相同。
原始件＝`/tmp/p5e283/e2_*.reentry.json`／`e3_fuzzlong.reentry.json`／`e4_*.reentry.json`。
两台探针都是 `/tmp` 副本里对 `idiom/shell.js` 的改动（**正本一字未改**；仓内 `idiom/**` 不在本线写权限内）。
E4 的改动只有三处＝①文件头加计数器与 `process.on("exit")` 落盘；②两处卫兵行由 `if(busy[0]) return;`
改写成 `if(busy[0]){ 计数++; return; } __RE_in(entry);`（**分支条件与 `return` 语义一字未动**，
只在 `return` 前加一次自增、不 `return` 时加一次入栈）；③两处 `finally` 里加 `__RE_out()`。
E2/E3 那台是同族写法（字段口径差见上）。

### 2b. 仓内自带自检的探针＝`tools/p5e14_shell_shape_probe.js` 复核（两道自检都过 ⇒ 读数可引）

| 带子／帧 | `insertOnly`／`logsIdentical` | `REENTER`（撞重入卫兵） | `H` 总＝到站数 | `H|multi` 和 | `N|multi`（边界上确有挂起 NMI/IRQ） |
|---|---|---|---|---|---|
| `tape_2p`／11000 | `True`／`True`（两遍都 PASS，日志逐字节同） | **`{}`＝0** | 3080447 | 215376（10 枚壳） | 251（5 枚壳） |
| `tape_fuzz_long`／3000 | `True`／`True` | **`{}`＝0** | 508680 | 42258（10 枚壳） | 0 |

（`/tmp/p5e289/probe_{2p11000,fuzzlong3000}.{log,json}`，两支都 `rc=0`。）
★**三台仪器互为对账**：仓内 `p5e14` 探针的 `H` 总／`H|multi` 和与 §2 里 E2/E3 的 `entries`／`multiEntries`
**逐项相同**（3080447／215376、508680／42258），E2 与 E4 又在 `tape_script/600`、`tape_fuzz_long/3000`
上 `entries`／`nesting_other` 逐项相同 ⇒ "卫兵零正例"不是某台自造字段孤证。
★**同一批外壳、同一趟跑**里 `N|multi` 有 251 次正例而 `REENTER` 是 0 ⇒ "为 NMI/IRQ 让位"那行在 2p 上
**有**读数（这就是它换带子后能变 `CAUGHT` 的原因），"重入让位"那行**零**读数——差别不在带子长短短。

## 3. E4 边图＝实际发生的嵌套 ⊆ 静态候选边，且**靶子全是单区间外壳**

| 带子 | 观测到的嵌套边（外层 entry → 内层 entry） | 次数 |
|---|---|---|
| `tape_script`/600 | `$1ea7b → $1eb19` | 1724 |
| `tape_2p`/4000 | `$1ea7b → $1eb19`；`$1fe6d → $1fe71`；`$1429b → $142a6` | 21721／1418／278 |
| `tape_fuzz_long`/3000 | `$1ea7b → $1eb19`；`$1fe6d → $1fe71`；`$1429b → $142a6` | 33797／1418／915 |

三条边逐条都在下面 §4 的**静态候选边**名册里（观测 ⊆ 静态，无一条名册外的边）；三枚靶子
（`negate_a_if_flag_set`／`delay_x_nop`／`ret_iny_clc_82a6`）**都是单区间外壳** ⇒ 多区间外壳从未被
任何别的外壳调进来过。

## 4. 新探针＝`tools/p5e32_multispan_reach.js`（`730ae5f3da86c2b7`）：把"不可达"做成可复算闸门

`node tools/p5e32_multispan_reach.js`（tip `fd0b4c4f` 实测 `rc=0`）逐条核验四道前提，全过才允许下
"多区间外壳的 `busy` 卫兵不可达"这个结论：

| 前提 | 内容 | 实测 |
|---|---|---|
| C1 | 两枚外壳里 `if(ph===entry){…gen(c); continue;}` 都在 `const fn=c.compiled[ph];` **之前**（单区间 :39/:40、多区间 :58/:59）⇒ 外壳循环永远把"自己那枚 entry"截给 `gen`，不会把它当普通格子再派发给自己 | ok（锚点各 2 枚，顺序逐段核验） |
| C2 | `boards/dd2/machine.js` 的 `applyIdioms` 只做一次 `M[rt.entryPhys]=fn;` ⇒ 编译表上的外壳只站在入口 ⇒ 想从别的外壳里调进外壳 A，必须 `entry_A ∈ spans_B` | ok |
| C3 | `gen/dd2.prg.gen.js` 里 `compiled[` 与 `.step(` 各 **0** 次（逐指令函数既不查编译表也不回调解释器）；`boards/`＋`core/` 里 `cpu.step()` 调用口**唯一**＝`boards/dd2/machine.js:157` 帧环；`mos6502.js` 外层派发口 `fn(this); return;` **唯一**（:165），且 `pc>=0x8000` 而编译表缺项是 **throw** 不回退解释器（故外壳里的 `else c.step();` 也不可能变成第二处派发口） | ok |
| C4 | 名册事实：`domains=19`／`routines=919`／多区间 **12**／单区间 **907**／同入口 dup-entry **1**（`$148dd`＝`entities/norm_pair_shift8` ⇄ `math/mul8_shift_add`）；全部"entry_A ∈ spans_B（A≠B）"候选边 **8** 条＝真候选边 **6** ＋同入口退化边 **2**；**靶子是多区间外壳的边＝0 条** | ok |

⇒ `verdict=STATICALLY_UNREACHABLE`／`rc=0`。六条真候选边逐枚（全部 `to_is_multi=false`）：

```
entities/object_delta_from_record($1ea7b) -> entities/negate_a_if_flag_set($1eb19)
entities/slot_flag_settail_829b($1429b)   -> entities/ret_iny_clc_82a6($142a6)
entities/slot_x_gate_pair_8276($14276)    -> entities/inc_y_clc_rts_8292($14292)
entities/anim_init_83eb($83eb)            -> entities/slot_service_tail_c_840e($840e)
timing/delay_calibrated($1fe6d)           -> timing/delay_x_nop($1fe71)
scenemode/pause_door_bcda($1bcda)         -> scenemode/pause_latch_bd1b($1bd1b)
```

JSON 全件＝`/tmp/p5e290/reach_tip.json`。**C4 是活的**：以后往 `idiom/` 新增/改写例程，只要让某枚
**多区间**入口落进别人的 span，这道闸立刻 `rc=1 REACHABLE` ⇒ "不可达"作废，那时才轮得到带子/poke 说话。

## 5. 负对照＝`tools/p5e32_multispan_reach_selftest.js`（`af77a3ed6620b506`）五腿全对（`rc=0`）

| 腿 | 突变 | 期望 | 实测 |
|---|---|---|---|
| L0 | 正本 | `rc=0`／`STATICALLY_UNREACHABLE` | ok |
| L1 | 把候选边 `$1ea7b→$1eb19` 的**靶子**从单区间改成两区间（`[[0x1eb19,0x1eb23]]`→`[[0x1eb19,0x1eb1e],[0x1eb1e,0x1eb23]]`，逐字节覆盖同一段＝语义不变，只改"几区间"） | `rc=1`／`REACHABLE` | ok |
| L2 | 把多区间外壳的派发口挪到 entry 截获**之前**（破坏 C1） | `rc=2`／`CONFIG_RC2` | ok |
| L3 | 往 `gen` 里塞一处 `compiled[` 派发（破坏 C3） | `rc=2`／`PRECONDITION_RC2` | ok |
| L4 | 让机器里多出第二处 `cpu.step()` 调用口（破坏 C3b） | `rc=2`／`PRECONDITION_RC2` | ok |

`node tools/p5e32_multispan_reach_selftest.js --sb /tmp/p5e290/sb` →
`== p5e32_multispan_reach_selftest ok legs=5 ==`。

## 6. 结论与对开项菜单的影响（**这条会改开项②的性质**）

1. `idiom-multispan-busy` 的 `BLIND` **不是带子覆盖缺口**，而是当前名册下的**静态死代码**；
   `evidence/p5e14_idiom_shapes.md:153` 那句"读数 0 不是不可能"对本腿可以收敛成"不可能"（附四道前提），并有仓内自检探针与两台 `/tmp` 探针的三方对账兜底。
2. ⇒ **开项②（新增带子或 poke `$EBE6` NMI stub）对这枚腿无法产生任何读数**。段 268 把它写成
   "唯一能咬住 busy 的路"，本件把它降级为"对 busy 无效"（对 `multispan-nmi` 那条早已被换带子变
   `CAUGHT` 顶掉 ⇒ 开项②目前**没有已知的待咬对象**，可以先不裁）。
3. 要给这枚腿"牙"只剩两条路，都需要用户点头，本件**都没做**：
   (a) 把 `ROUTES["idiom-multispan-busy"].expect` 由 `BLIND` 改 `EQUIVALENT`（依据＝不可达证明，
       不是"没跑到"）⇒ 要动被钉仪器 `p5e2_game_xcheck_neg.js` 的字节＋重钉 `pins.sha256`＋现算固定点
       ⇒ 记为**新开项⑧**；
   (b) 保持 `BLIND`，用本件的静态闸守着"不可达"这件事（名册一变即红）。本件交的是 (b) 的**仓内探针**，
       **未**接进冻结电池 `f2989a0394feb82f`（接电池属开项⑥口径，未准不做）。

## 7. 复算（逐条可贴）

```bash
cd implementations/js/games/doubledragon_js/workshop
node tools/p5e32_multispan_reach.js                 # 期望 rc=0 / STATICALLY_UNREACHABLE
node tools/p5e32_multispan_reach_selftest.js --sb /tmp/p5e32_sb   # 期望 legs=5 全 ok／rc=0
node tools/p5e2_game_xcheck_neg.js --route idiom-multispan-busy --sb /tmp/p5e32_sb2 \
     --frames 11000 --tape tapes/tape_2p.json --max-first-fail 11000 --timeout 400   # 期望 VERDICT BLIND
```

## 8. 血泪／坑（照登）

- **`cp -a` 一个 `workshop/` 到别处会把 CPU 跑不起来**：`workshop/core/cpu/mos6502.js` 是符号链接，
  真身在 `implementations/js/machines/cpu/mos6502/mos6502.js`；仓库根那个 `machines/` 只有 README，
  照它建骨架会"文件在、模块找不到"（`Cannot find module '../../core/cpu/mos6502.js'`）。
- **两台探针字段同名不同义**（`multiEntries`）⇒ 对账前先核定义，否则会把 1724 vs 1802 读成"探针改了行为"。
- 在 `tools/` 里新建工装时**路径前缀别漏 `tools/proposals/`**（段 268 那发 `rc=127` 同款坑），
  以及 `--sb` 卫兵不许落在仓库内（`p5e2_game_xcheck_neg.js` 会在结尾删掉它）。
