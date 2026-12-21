# P5b159 · `$AE79` 跳表落点例程的动态画像（承 p158 的表布局）

批次＝P5b159（取证，零规则）。工具＝`tools/p159_targets.js`＋`tools/p159_summarize.js`。产物＝`evidence/p5b159_targets.json`（schema `dd2-dispatch-targets/v1`）。
带＝boss(60000 帧,2 boots,tape＝`evidence/p5b113_tape_bossinj_s3.json`)/over(20300,1)/pause(3600,1 零 NMI 控制组)。零改写：`cpu.onEnd` 逐指令末＋`bus.write`。

p158（195 段）判定表布局与派发笔数。本批只问一件事：**每一项被派发出去之后 CPU 实际执行了什么、什么时候离开**。落点例程的领域含义本批一律不命名。

## 1. 区间口径（本批的地基，也是 v1 翻车的地方）

- 落点＝派发（到达 `ph$0ae76`＝`STA $2C` 末）后的第一条指令到达，`tgt=(ram[$2C]<<8)|ram[$2B]`，与 p158 同口径 ⇒ 逐落点笔数可跨批互钉。
- 收口＝深度模型：`JSR(0x20)` 深度＋1，`RTS(0x60)` 深度－1，**深度归零处那条 RTS 的末**＝本例程返回；落点首条即 RTS＝当场收口；区间内再次到达派发点＝`dispatch-inside` 当场收口；指令数≥`cap=400`＝`cap`；复位＝`boot`；带末＝`run-end`。
- `cpu.onEnd` 时 `cpu.pc` 已是下一条指令首址 ⇒ 被执行字节按上一次 onEnd 的 pc 取。`cpu.physOf(pc)<0` ＝零页常驻代码（本机实测只有 `$07f0`/`$07f3`），opcode 只能取 RAM 视图 `bus.mem[prevPc&0xffff]`，否则 `JSR`/`RTS` 深度整体漏计。这类指令不进 phys 执行集合，单列 `ramArrivals`/`ramTop` 发布。
- `cap`/`dispatch-inside` 只说明**收口理由**，不说明该落点有无返回语义。区间可越过落点的静态起始段继续跑（顺序落空＝fall-through）⇒ `setSize`/`writeTotal` 不能读成“该例程写了哪些单元”。

## 2. 勘正：只认第一条 RTS 的旧模型给出三组假象

v1 收口于区间内第一条 RTS，把子程序返回当成本例程返回；落点首条即 RTS 时又不收口，区间漏进调用方。三带旧读数（v1/v2 产物均未交付，此处只登记差异）：

| 落点 | v1 收口理由 b/o/p | v1 maxIns | 本批收口理由 b/o/p | 本批 maxIns |
|---|---|---|---|---|
| `$ae9d` | {dispatch-inside:292,rts:302} / {dispatch-inside:224,rts:223} / {dispatch-inside:13,rts:11} | 88 / 89 / 23 | {rts:594} / {rts:447} / {rts:24} | 1 / 1 / 1 |
| `$aec0` | {dispatch-inside:337,rts:5} / {dispatch-inside:237,rts:6} / {dispatch-inside:13} | 78 / 76 / 26 | {cap:5,dispatch-inside:337} / {cap:6,dispatch-inside:237} / {dispatch-inside:13} | 400 / 400 / 26 |
| `$aeda` | {dispatch-inside:46,rts:2} / {dispatch-inside:26} / {dispatch-inside:6} | 51 / 44 / 44 | {cap:2,dispatch-inside:46} / {dispatch-inside:26} / {dispatch-inside:6} | 400 / 44 / 44 |
| `$af2b` | {dispatch-inside:124,rts:6} / {dispatch-inside:128,rts:6} / {dispatch-inside:4,rts:1} | 112 / 119 / 54 | {cap:6,dispatch-inside:124} / {cap:6,dispatch-inside:128} / {cap:1,dispatch-inside:4} | 400 / 400 / 400 |
| `$afc2` | {dispatch-inside:69,rts:3} / {dispatch-inside:35} / {dispatch-inside:3} | 82 / 27 / 27 | {cap:3,dispatch-inside:69} / {dispatch-inside:35} / {dispatch-inside:3} | 400 / 27 / 27 |
| `$b072` | {dispatch-inside:19,rts:75} / {dispatch-inside:4,rts:38} / {rts:3} | 92 / 92 / 48 | {cap:6,dispatch-inside:88} / {cap:4,dispatch-inside:38} / {dispatch-inside:3} | 400 / 400 / 139 |
| `$b08a` | {rts:342} / {rts:243} / {rts:13} | 70 / 78 / 32 | {cap:44,dispatch-inside:298} / {cap:19,dispatch-inside:224} / {cap:2,dispatch-inside:11} | 400 / 400 / 400 |
| `$b0ab` | {dispatch-inside:226,rts:3} / {dispatch-inside:193,rts:4} / {dispatch-inside:10} | 24 / 89 / 24 | {cap:3,dispatch-inside:226} / {cap:4,dispatch-inside:193} / {dispatch-inside:10} | 400 / 400 / 24 |
| `$b0be` | {dispatch-inside:65} / {dispatch-inside:21} / {dispatch-inside:1} | 25 / 25 / 25 | {dispatch-inside:65} / {dispatch-inside:21} / {dispatch-inside:1} | 25 / 25 / 25 |
| `$b10f` | {dispatch-inside:225,rts:3} / {dispatch-inside:194} / {dispatch-inside:10} | 38 / 26 / 26 | {cap:3,dispatch-inside:225} / {dispatch-inside:194} / {dispatch-inside:10} | 400 / 26 / 26 |

1. 旧模型下 `$ae9d` 的 maxIns 是 88/89/23，其实它是单指令空操作（本批三带全 `rts`、`n=1`、执行集合单格、零写）。
2. 旧模型报 `$b072` 以 rts 返回 75/38/3 笔、`$b08a` 以 rts 返回 342/243/13 笔；深度模型下这两个落点一笔 `rts` 都没有（子程序返回被当成例程返回）。
3. v1 的 `after.spanReset=1`（boss）是漏出去的区间跨过 f=34214 那次复位造成的；深度模型下三带 `closedAtBoot=0`，该字段随之删除。
4. v2（已有深度模型，但把 `physOf<0` 的哨兵 `-1` 推进了 phys 集合）同样未交付：`setMin` 被污染成 `$-1`、`setSize` 多 1（boss `$b072` 612→611、over 五格各 −1），笔数/收口理由/指令数与 v3 逐格相等。

## 3. 读数：静态对照 ⇄ 区间画像（三带合计，逐带明细在 json）

| 落点 | 首字节 | 助记符 | 线性扫到首条 RTS | 扫内指令 | 其中分支 | 笔数 b/o/p | rts | dispatch-inside | cap | 最大深度 | 最大执行集合 | 区间内写 | 零页常驻 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `$ae9d` | $60 | `rts` | 0 | 0 | 0 | 594/447/24 | 1065 | 0 | 0 | 0 | 1 | 0 | 0 |
| `$b08a` | $a0 | `ldy` | 93 | 93 | 4 | 342/243/13 | 0 | 533 | 65 | 8 | 730 | 1087 | 18 |
| `$aec0` | $a6 | `ldx` | 扫内未见 | 256 | 24 | 342/243/13 | 0 | 587 | 11 | 8 | 610 | 1041 | 34 |
| `$b0ab` | $a0 | `ldy` | 78 | 78 | 4 | 229/197/10 | 0 | 429 | 7 | 8 | 513 | 857 | 24 |
| `$b10f` | $a5 | `lda` | 33 | 33 | 0 | 228/194/10 | 0 | 429 | 3 | 2 | 280 | 859 | 0 |
| `$af2b` | $a6 | `ldx` | 扫内未见 | 256 | 17 | 130/134/5 | 0 | 256 | 13 | 8 | 542 | 753 | 31 |
| `$b072` | $a5 | `lda` | 106 | 106 | 5 | 94/42/3 | 0 | 129 | 10 | 9 | 611 | 547 | 20 |
| `$afb5` | $a0 | `ldy` | 202 | 202 | 7 | 74/46/0 | 0 | 119 | 1 | 1 | 274 | 357 | 0 |
| `$afc2` | $a6 | `ldx` | 196 | 196 | 7 | 72/35/3 | 0 | 107 | 3 | 8 | 514 | 223 | 16 |
| `$b0be` | $a0 | `ldy` | 69 | 69 | 3 | 65/21/1 | 0 | 87 | 0 | 0 | 25 | 174 | 0 |
| `$aeda` | $a6 | `ldx` | 扫内未见 | 256 | 24 | 48/26/6 | 0 | 78 | 2 | 1 | 236 | 217 | 0 |
| `$af97` | $a0 | `ldy` | 216 | 216 | 8 | 42/12/0 | 0 | 53 | 1 | 1 | 241 | 162 | 0 |

- **非空落点三带 `rts` 合计 0**：11 个落点共 2923 笔区间收口，理由只有 `dispatch-inside`(2807) 与 `cap`(116)。在观测带内，`$AE79` 表除 A=0 外没有任何一项以深度归零的 RTS 交回外层。
- 静态对照（不跟随分支）在 `$aec0`、`$af2b`、`$aeda` 上扫满 256 条仍不见 RTS 且含 24 条分支 ⇒ 它只能证“起始段不以 RTS 收尾”，不能证可达集；“其中分支”就是这条对照的弱点标注。
- 最大深度 9（`$b072`）＝区间内最深嵌到第 9 层子程序；`cap` 区间（三带 116 笔）说明至少跑满 400 条指令仍未返回。
- 零页常驻代码 `$07f0`/`$07f3` 落在区间内的笔数见末列（pause 全 0，boss/over 有）⇒ 那圈代码大多跑在派发区间之外；只发布笔数与地址，不判它是谁装的。

## 4. A=0 空操作项

- 表项 A=0＝`$ae9d`，ROM 首字节 `$60`＝`rts`；三带 594/447/24 笔全部收口 `rts`、指令数恒 1、执行集合单格、区间内零写 ⇒ 机器行为＝跳过去立刻返回（空操作）。
- 结构注记：`$ae9d`/`$ae9e` 坐在表区里（`$ae9d` 是 A=18 表项的低字节）。表项指向表自己所在的字节是 ROM 里的事实，不是解析错误；A=1/8/11/14/15/16/18/19 三带零观测（p158 §3）。

## 5. 跨批互钉

- L1：逐落点笔数＝p158 `layout` 笔数（三带全格），`Σdisp.perTarget`＝p158 `dispN`＝2262/1640/88。
- `$b072` 的 94/42/3 笔同时等于 p157 那条闸门入边笔数 ⇒ 闸门入边／表项派发／区间打开三条通道在这一个落点上同数。
- L2：派发＝ok＋NMI＋其它（三带 `other` 皆空集；boss 有 2 笔 NMI 落在派发与首条到达之间）；`opened`＝`ok`；`Σevents`＝`opened`＝`closed`；`unbalanced` 三带全 0。
- J4 最终字节门：带件首行 `meta.producerSha` ⇄ 盘上 `tools/p159_targets.js` 的 sha256，不等即 throw。v3 与 v4（加 meta 行）两次独立跑，除 `provenance` 外读数全等＝加证人不动读数。

## 6. 无牙面（在册）

- `sigTop` 与 `ramTop`/`ramArrivals` 只发布：电池 X1/X2 改它们不红＝已证无牙。
- `unbalanced` 在现行收口逻辑下恒 0（`rts`/`rti` 只在深度归零时收口）⇒ T11 只证明腿在，不证明数据能取非 0。
- `boot` 收口三带零样本 ⇒ L4 两条判据今天空转（T10a/T10b 只证明腿在）。boss 带 f=34214 有第二次复位，仍无区间在复位时敞开。
- `setSize` 的 `setcap=6000` 与 `setOverflow` 未触发（三带全 false）。
- `bus.write` 在编译档下＝下界；`writes`/`cells` 各只列前 6/前 8 项，合计在 `writeTotal`。

## 7. 突变电池（BASE1 CAUGHT15 NONGRIP2 GREEN1 BAD0）

| 格 | 突变 | 结果 | 撞在哪条判据 |
|---|---|---|---|
| `T1_sum` | $b072 落点笔数 −1（Σ 与 p158 都不符） | CAUGHT | Error: L1 ΣperTarget≠派发数 boss 2261/2262/2262 |
| `T1b_swap` | $b072 −1 且 $ae9d +1（Σ 守恒，只剩逐格对不上 p158） | CAUGHT | Error: L1 落点笔数≠p158 boss $b072 93 vs 94 |
| `T2_ok` | 落点 ok −1（派发不守恒） | CAUGHT | Error: L2 派发不守恒 boss |
| `T3_open` | opened +1（区间没开够） | CAUGHT | Error: L2 opened≠ok boss |
| `T4_ev` | 某落点 events −1（Σevents≠opened） | CAUGHT | Error: L2 Σevents≠opened boss 2259/2260 |
| `T5_close` | closed −1（区间没收口） | CAUGHT | Error: L2 closed≠opened boss |
| `T6_nulln` | 空操作项 maxIns 1→2（其实不止一条指令） | CAUGHT | Error: L3 空操作项区间指令数非 1 boss |
| `T7_nullr` | 空操作项的一条 rts 被记成 dispatch-inside（笔数不动，只挪理由） | CAUGHT | Error: L3 空操作项收口理由不纯 boss {"rts":593,"dispatch-inside":1} |
| `T8_nullset` | 空操作项执行集合 1→2 | CAUGHT | Error: L3 空操作项执行集合非单格 boss 2 |
| `T9_nullb` | 空操作项首字节 $60→$a6（静态通道） | CAUGHT | Error: L3 落点首字节非 RTS boss |
| `T10a_bootmany` | boot 收口 9 笔 > boots−1（区间被复位吞掉） | CAUGHT | Error: L4 boot 收口多于复位数 boss 9>1 |
| `T10b_bootsum` | after.closedAtBoot=1 但无落点记 boot（两本账不守恒） | CAUGHT | Error: L4 boot 收口笔数不守恒 boss 0/1 |
| `T11_unb` | $b08a 有一条 RTS 时深度未归零 | CAUGHT | Error: L2 深度未归零就收口 boss $b08a 1 |
| `T12_reason` | $b08a 的一条 dispatch-inside 被记成未登记理由 mystery | CAUGHT | Error: L5 未登记的收口理由 boss $b08a mystery |
| `T13_newtgt` | 冒出一个 p158 没有的落点＋从 $b08a 借 3 笔（Σ 守恒 ⇒ 必撞逐格对账；不借则撞 Σ 与 p158 总数：两扇门都堵） | CAUGHT | Error: L1 落点笔数≠p158 boss $b08a 340 vs 343 |
| `X1_nongrip` | 在册无牙面：改发布的签名直方 sigTop（不参与判据） | REGISTERED-NONGRIP（无牙面） | SUMMARIZE PASS -> /tmp/p159mut_X1_nongrip/o.json |
| `X2_nongrip` | 在册无牙面：改零页常驻代码的发布列 ramTop/ramArrivals（不参与判据） | REGISTERED-NONGRIP（无牙面） | SUMMARIZE PASS -> /tmp/p159mut_X2_nongrip/o.json |
| `G1_green` | 绿控：不改字节应 PASS | GREEN-OK（绿控） | SUMMARIZE PASS -> /tmp/p159mut_G1_green/o.json |

除绿控外无 MISS、无 BAD：每条判据都被一次突变跑红过，两处发布列被证明无牙。

## 8. 射程（这批不买到什么）

- 不命名任何落点例程（除 A=0 外 11 个落点含义未知）；R-MOVE-2／R-MOVE-3 不命名；`Game::tick()` 不接。
- “非空落点 `rts`=0”是观测带内的收口理由统计，不是 ROM 事实：`cap` 截断的 116 笔在 400 条指令内未返回，返回点未被观测；分支未跟随，可达集未做。
- 三带不并集；`$07f0`/`$07f3` 的装载者与用途不判。
- 落点例程对 `$12/$43/$19/$1A/$1B/$29/$2A` 的读写只发布（`writes`/`cells`），不升成参数规则。
