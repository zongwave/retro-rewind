# P5b54：`$43,x` 自身的写事件流（给帧末 `rt` 配独立证人）

带＝play1（`tapes/tape_play1.json`，6000 帧，单盘）。窗口＝f>=3227（band0，口径同 P5b52/P5b53）。
交付物＝`tapes/trace_play1_v5.jsonl`、`tools/domain_trace.js`（新增 `--contract v5`）、
`tools/trace5_check.js`（只读 golden 的判据层）、`evidence/p5b54_battery.py`（变异电池）。
本批＝通道批：不给规则命名，不接 `Game::tick()`，Rust 领域 crate 零改动，v1/v2/v3/v4 逐字节不动。

## 0. 问题与结论

P5b53 登记过一处真无牙：`rt`（帧末 `$43..$49`）没有独立证人，把 `rt` 改成上一行的值，全部判据仍绿
（电池 `stale`＝VACUOUS）。原因是 v4 只有 `rt` 的帧末投影，没有 `$43,x` 的写事件。

本批把写事件流补上（v5 键 `rw`）。结果：

- `rt` 有了证人。`stale` 从 P5b53 的 VACUOUS 变成本批的 CAUGHT（C9 抓到 8 处），电池 11 条
  ＝BASE 1／CAUGHT 8／VACUOUS 0／THROW 2／BAD 0。
- 新通道与 P5b52 已发表钉档逐项闭合：窗口总线写 476＝名册内 361＋名册外 115、名册外 14 站全表、
  名册内 21 站的逐站因子恒等、位侧 set/clr/swap/same 与 Y 层读数的三条派生恒等，失配 0。
- 顺带把 band0 的别名写手（`sta $45,X` 族）从 P5b52 的 top-6 扩成完整 14 站名册。
- 帧内次序有一条新观察：同帧既派发又改写的 329 个样本里，派发读数落在本帧该槽写序列的某个界上
  ＝329/329，读数等于本帧末笔写的 post＝0 次。也就是同帧内派发总是读在最后一次改写之前。

## 1. `rw` 通道定义

`--contract v5` ＝ v4 全部键 ＋ `rw`。每条形如 `I<槽>:<ph$写手>:<pre>><post>`，覆盖 `$0043..$0049`
七个字节，槽号＝`addr-0x43`。写手由**有效地址**反解（与 `$0316` 的 `we` 同一套 `resolveAt`/`eaOf`，
含 `md==="J"` 间址间接）。反解不出记 `na` 并计数，判据要求 0。事件按发生时所在帧归桶，落进已序列化行
直接抛。采集自检（交付那次）：`v5 通道：rw(I反解)=500 rw(na反解失败)=0`。

全带 500 笔，窗口 476 笔；f<3227 的 24 笔里有 7 笔是 f4 开机填充（`ph$1d7fb` 的 `sta ($4),Y`）。

## 2. 老契约逐字节不动（以及这条证人怎么救回一次回归）

用同一台机器、同一盘带、`--frames 6000` 跑四个契约，与仓库里已发表的 golden 逐字节 `cmp`：

```
v4 repro SAME (published v4)     v2 repro SAME (published v2)
v1 repro SAME (published v1)     v5 修复前后逐字节 SAME
```

这条证人不是形式：本批第一版把契约标志位写成
`V4=CONTRACT!=="v4"&&CONTRACT!=="v1"&&...`（`v4` 自己被判成 false），
`--contract v4` 的产物当场少了 `rt/rd/we` 三个键，`v4 repro DIFF`。改回
`V4=CONTRACT==="v4"||CONTRACT==="v5"` 后 v4/v3/v2/v1 全部 SAME，且 v5 产物修复前后逐字节相同。
结论：加通道的批里，「老契约重跑逐字节相同」必须是常规判据，不能只在文档里承诺。全文＝`evidence/p5b54_repro_logs.txt`。

## 3. 判据结果（`node tools/trace5_check.js tapes/trace_play1_v5.jsonl --from 3227 --label band0`）

`FAIL=[]`，全文＝`evidence/p5b54_analysis_band0.txt`。

| 判据 | 内容 | 结果 |
|---|---|---|
| C0 | `rt` 行长＋`I` 形态合法（查原始行）＋写手反解失败 na=0（查喂进判据的数据） | 0/0/0 |
| C9 | 帧末 `rt` 改变 ⇒ 本帧必有该槽 `I` 事件，且本帧末笔 `I` 的 post＝帧末 `rt` 值 | 改变 466；缺事件 0；末笔不符 0 |
| C10 | `I` 链式恒等：同槽相邻写事件 前一笔 post＝后一笔 pre；首笔 pre＝f0 帧末 `rt` 初值 | 事件 500；链断 0；首笔不符 0 |
| C11 | 窗口写手归属对 P5b52 已发表钉档 | 476/361/115/未反解 0；名册外站点数 14；站点名与写形态逐项相符；失配 0 |
| C12 | 位侧四形态对同一钉档 Y 层读数＋三条派生恒等 | set 233、clr 231、swap 6、same 6；set 站点明细 {ph$0a02a:153, ph$081d7:75, ph$08d99:5}；失配 0 |
| C14 | 名册内逐站 `B＝Y×因子`，因子∈{1,2} 且只有 RMW 站取 2 | Y 层站点 21＝本仪器名册内站点 21；违规 0（RMW 追加笔 6，全在 `ph$0ae63` 的 `inc $43,X`） |
| C13 | 帧内次序：派发读数须落在本帧该槽写序列的界上；且读数＝末笔 post 的样本数应为 0 | 样本 2478；本帧无写 2149；同帧有写 329；界外 0；末笔 post 命中 0 |

## 4. 跨仪器闭合（钉档在运行时读入，不抄进代码）

`tools/trace5_check.js` 启动时读 `evidence/p5b52_pin_b0_r1.json`，并先比 `band/tape/frames/S0`
与本命令的 `--from`；不符直接抛（电池 `pinOther` 就是验这条守卫）。派生恒等三条：

1. B 层 set ＝ Y 层 set 之和 233（名册外 115 笔不贡献置位）；置位仍然只来自 P5b52 已证的三站。
2. B 层 clr 231 ＝ Y 层 clr 之和 116 ＋ 名册外 115。等式成立说明名册外那 115 笔在位侧全是清除方向。
3. B 层 (swap＋same) 12 ＝ Y 层 same 之和 6 ＋ RMW 追加笔 6（`inc` 一次执行两笔总线写，
   首笔是等值回写：形如 `14>14` 然后 `14>15`）。

别名写手完整名册（band0，14 站 115 笔，写形态全是 `sta $45,X`，宿主名取自已证例程表）：
ph$1322d flip_toggle_b21a 28；ph$13139 behav_typestream_load_b126 18；ph$13217 flip_reset_gate_b203 17；
ph$12a00 behave_main_a994 14；ph$1300e behave5_stage_dispatch_afef 12；ph$13795 engage_state_net_b716 7；
ph$12a4e timer_stage0_aa39 4；ph$13859 timer_pair_gate_b83c 4；ph$130b2 sub_geom_band_b075 3；
ph$1315e behave8_flip_rearm_b13c 3；ph$1378e engage_state_net_b716 2；ph$12f4e behave3_partner_hold_af3a 1；
ph$13780 engage_state_net_b716 1；ph$138a3 timer_pair_gate_b83c 1。
这把 P5b51 §8 的「别名 `sta $45,X` 族宿主归属」在 band0 观测带内补齐了站点级名单；仍不给这些站的玩法语义。

## 5. 帧内次序（C13）

对每个 (帧,槽)：取本帧该槽的写序列 `[pre>post, ...]` 与派发末次读数 `v`。
界＝首笔的 pre 或任一笔的 post。结果 329/329 落在界上，且 `v` 等于末笔 post 的样本＝0。
读法：同帧内 `$43,x` 的改写发生在派发之后；本通道记录的写序列能解释全部 329 个派发读数。
边界：这是「写序列能否解释读数」的判据，不是帧内事件序号的直证（`rw` 不带事件编号）。
另有 18 个帧存在同槽多写，这类帧里读数落在中间界上（例：f20 槽2 写序列 `00>59, 59>d9`，读数 59）。

## 6. 变异电池（`python3 evidence/p5b54_battery.py tapes/trace_play1_v5.jsonl`）

预期写死后执行：BASE 1／CAUGHT 8／VACUOUS 0／THROW 2／BAD 0。全文＝`evidence/p5b54_battery_out.txt`。

| 变异 | 结果 | 抓它的判据 |
|---|---|---|
| base | BASE | 全绿 |
| dropI 6 | CAUGHT | C9（miss=6，C10/C11/C12/C14 随命中位置同红） |
| flipI 4 | CAUGHT | C9（val=4）＋C10 |
| rtchg 6 | CAUGHT | C9（改帧末 rt 必被抓＝rt 有证人） |
| **stale 40** | **CAUGHT** | C9（**P5b53 里是 VACUOUS，本批闭合**） |
| prechgI 4 | CAUGHT | 只有 C10（init=4）＝链式恒等独立于归属与位侧判据 |
| naI 3 | CAUGHT | C0 |
| siteSwap 5 | CAUGHT | C11（名册内外归属与站点全表） |
| dropall | CAUGHT | C11（对钉档总笔数 0≠476，空集不算通过）＋C9/C12/C14 |
| pinOther（拿带 1 的钉档） | THROW | 口径守卫必须抛，不许静默比较 |
| badfile | THROW | 启动即抛 |

## 7. 量具勘正（四条）

1. 契约标志位写反（§2）：`V4=CONTRACT!=="v4"&&...` 使 `--contract v4` 退化成 v3 输出。
   证人＝「老契约重跑逐字节相同」；本批第一次跑就报 DIFF，因此没有把回归带进交付。
2. `--mv-siteSwap` 首版无牙（FAIL=[]）：配额在窗口外的行里就被消耗完，与 P5b53 的 `dropR` 同一类错。
   凡是「按配额注入」的变异开关，都必须把作用域限制在判据真正读取的样本范围内。
3. P5b52 钉档的 `bOutBy` 键形如 `ph$12a00 sta $45,X behave_main_a994`，写形态串本身含空格；
   按空格三段切会得到 4 段，把 `sta` 当写形态、`$45,X` 当宿主名，产生 28 项假不符。改用锚定正则解析。
4. 「派发末次读数 vs 本帧末笔写的 post」这个朴素比较器会把 329 个样本全报成不等，
   看着像大发现，实际是比较器错：同槽多写的帧里读数落在中间界上。改成写序列边界比较后，
   界外＝0，真信号是「读数＝末笔 post 为 0 次」。教训：不等率高不等于有信息，先检查比较器配的是什么。

## 8. 本批不证明

- 不证 `$43,x` 写入值的玩法语义。本批只钉「谁写、写前写后是什么、帧末值能否被写序列解释」。
- 不证帧内事件的真实先后（`rw` 无事件编号），§5 是写序列对读数的解释力，不是序号直证。
- 不证带外行为：钉档只在 band0（f>=3227），全带 500 笔里 f<3227 的 24 笔只做了值域观察。
- 不给 R-MOVE-2 命名，不接 `Game::tick()`，不改 Rust 领域 crate。
- `na=0` 只覆盖本批的反解能力（含 `($4),Y` 间址）；数据相关变址的别名写形态仍靠有效地址命中，
  不保证对一切形态有效。

## 9. 开放项

1. 帧末 dist 值域里 `255` 的来源（`we` 的 post 值域只有 [0..5]）。
2. `$03c1,x` 语义（P5b52 遗留）。
3. P5b51 §8 的 TAIL-AMBIG 35 站。
4. 带 1/2/3 是否也用同一份 v5 golden 复检（现只钉了 band0）。
5. 若要直证帧内次序：给 `rw`/`rd` 加同帧事件序号，或在写侧与派发侧共用一个单调计数器。

## 10. 交领域线口径

- `$43,x`（路由索引字节）的**改写时机**现在可正向对拍：用 `rw`，一条写事件＝一次改写，
  pre/post 给出索引从哪个 handler 换成哪个 handler（低 7 位＝索引，bit7＝已初始化位）。
- 同帧内改写永远在派发之后（C13 的 0 次末笔 post 命中）。如果领域模型打算把「换 handler」
  与「本帧派发」放进同一个 tick，请按这个次序摆。
- `rt` 仍不建议当决策现场用：决策现场是 `rd`；`rt` 的正当用法是帧末值与写序列的闭合检查（C9）。
- 装载生命周期一侧照旧用 `we`（P5b53）。两条通道合起来才覆盖「索引换人＋距离装载」。
- 边界不变：不接 `Game::tick()`，不占 R-MOVE 编号。先证明规则，再让 Rust 拥有规则。
