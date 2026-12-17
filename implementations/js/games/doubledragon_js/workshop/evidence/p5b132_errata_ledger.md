# P5b132 勘误账：编译表共享表上的钩叠层

范围：`workshop/tools/p128_mode_writer.js`、`p129_scenestream_writer.js`、`p130_d1_writer.js` 三件量具的编译表钩；
受影响产物＝`evidence/p5b130_w_*.json` 的 `tail_hits` 一个字段。其余字段、其余量具、`p5b131` 六带 golden 不动。

## 0 勘正清单

| 件 | 字段 | 旧 | 勘正 | 依据 |
|---|---|---|---|---|
| `p5b130_w_play_l12.json` | `tail_hits` | 65293 | **38737** | 修后重录件 `p5b132_w_play_l12.json`（恒等全绿、`hook_nested`=0） |
| `p5b130_w_L06.json` | `tail_hits` | 38074 | **23831** | 修后重录件 `p5b132_w_L06.json`（恒等全绿、`hook_nested`=0） |
| `p5b130_w_bossinj.json` | `tail_hits` | 953 | **838** | 修后重录件 `p5b132_w_bossinj.json`（恒等全绿、`hook_nested`=0） |

零复位带（play1／advL4／fuzz_long）`tail_hits` 与旧件逐值相等，不改。p5b130 旧件保留不动（历史留档），
修后件以 `p5b132_w_*` 前缀另入库——只入库含复位的三带（play_l12／L06／bossinj）；零复位三带的对照跑留在盘外不入库，因为它们与 `p5b130` 旧件逐值相等，入库只是多三份重复件。

## 1 机制（现测＝`tools/p132_compiletable_class.js`）

- 前提钉子：`tableSharedAcrossBoots=true`——`cpu.compiled` 是 `require(dd2.prg.gen.js)` 的跨 Machine 共享表。
- 带内每次 reset 都再 `boot()` 一次、再挂一遍钩。第二次 boot 时格上坐着谁，决定旧写法（在格上现值上再包一层）虚不虚增：
  - `orig`＝`enableCompiled` 把共享原件写回该格 ⇒ 旧写法仍包在原件上 ⇒ 不虚增；
  - `own`＝上一轮我自己装的钩还留在格上 ⇒ 旧写法把它当原件再包 ⇒ 此后每次执行计两笔（第 n 次 boot 后计 n 笔）。
- 现测分类：orig 13 站／own 15 站，逐站见 `p5b132_compiletable_class.json`。
  - own 类：`p129:E0`、`p129:E1`、`p129:W1`、`p129:W2`、`p129:T1`、`p129:R0`、`p129:AD`、`p130:TAIL`、`p130:JMPF9`、`p130:EARLY`、`p130:J1`、`p130:J2`、`p130:CLC`、`p130:SEC`、`p131:FAMBCS`
  - orig 类：`p128:gate0422`、`p130:WALK`、`p130:C20F`、`p130:RT`、`p131:GATE0435`、`p131:FAM`、`misc:kern9E38`、`misc:entry0800e`、`misc:scan08058`、`misc:entry08000`、`misc:pf34`、`misc:tb43`、`misc:handoff080AD`
- 判定式（本批射程）：虚增 ⇔ 站点∈own ∧ 窗口内有 reset ∧ 该站在复位后窗口内有执行笔数。


## 1b aperture 与站点类的逐点对照（相关性登记，不是机制证人）

口径来源：p131 量具在装钩时自己登记每站走哪条 aperture——`gen`＝指令级计数挂 `mod.gen[entry]`（该站在 idiom 名册里、入口被外壳替换），
`compiled`＝只写 `cpu.compiled[ph]`。登记见 `evidence/p5b131_g_*.json` 的 `aperture` 字段；站点地址表现读 `tools/p131_a1f9_gate.js` 的 `const H={...}`。

| 站点 | ph | aperture | 第二次 boot 后类 |
|---|---|---|---|
| GATE | ph$a0d7 | gen | orig |
| JMPF9 | ph$a0de | compiled | own |
| TAIL | ph$a0e1 | compiled | own |
| JSRW | ph$a0e8 | gen | orig |
| FAM | ph$a1f9 | gen | orig |
| FAMBCS | ph$a1fe | compiled | own |
| FAMJSR | ph$a200 | compiled | own |
| A20F | ph$a20f | gen | orig |

- 六带 × 8 站每站 aperture 取值唯一，逐点类别一致：gen 侧 4 站全 `orig`、compiled 侧 4 站全 `own`，8/8 无反例（`true`）。
- 附带读数（逐带核过，true）：一件之内 8 站的 aperture 计数取值唯一，且等于该带 boot 数＝窗内复位数＋1：L06＝2／advL4＝1／bossinj＝2／fuzz_long＝1／play1＝1／play_l12＝3 ⇒ 这张登记表的装钩次数本身不含叠层（叠层会让计数超过 boot 数）。
- 射程：8 个点上的共现，未证明 aperture 决定类别。任一站出现 `gen`＋`own` 或 `compiled`＋`orig` 即作废本段。

## 2 逐带读数（p130 `tail_hits` 与桶分解）

| 带 | 窗口 | 窗内 reset | `tail_hits` 旧→新 | Δ | `$0422==00` 桶 旧→新 | `$0422≠00` 桶 旧→新 | `tail_pass_mode6` 旧→新 | 旧件恒等 | 修后件恒等 | 修后件 |
|---|---|---|---|---|---|---|---|---|---|---|
| play1 | [0,60000) | 0 | 14651→14651 | +0 | 14651→14651 | 0→0 | 0→0 | 全绿 | 全绿 | 盘外对照跑 |
| advL4 | [0,60000) | 0 | 23950→23950 | +0 | 22376→22376 | 1574→1574 | 3→3 | 全绿 | 全绿 | 盘外对照跑 |
| play_l12 | [0,100000) | 2（f48584/f82110） | 65293→38737 | -26556 | 57701→31145 | 7592→7592 | 3→3 | 全绿 | 全绿 | 入库件 |
| L06 | [2600,60000) | 1（f26099） | 38074→23831 | -14243 | 37348→23105 | 726→726 | 726→726 | 全绿 | 全绿 | 入库件 |
| bossinj | [23849,60000) | 1（f34214） | 953→838 | -115 | 230→115 | 723→723 | 0→0 | 全绿 | 全绿 | 入库件 |
| fuzz_long | [0,20000) | 0 | 4931→4931 | +0 | 4931→4931 | 0→0 | 0→0 | 全绿 | 全绿 | 盘外对照跑 |

- 虚增笔数 100% 落在 `$0422==00` 的尾桶：非零桶与 `tail_pass_mode6` 六带逐值不动 ⇒ 引用 mode6 尾的结论不受影响。
- 盲区登记：p130 的 I1…I16 没有一条引用 `tail_hits` 总数（I8 引用的是 `tail_pass_mode6==walk_entries`），所以旧件在虚增下仍全绿。
- 反向观察：混合类恒等（orig 站 ↔ own 站，如 I7a `walk_entries==early_seen`、I7d）对这个缺陷天然敏感。
  p5b131 当场抓到它，正因为 `GATE0435`∈orig、`TAIL`∈own 而恒等式把两者串在一起（`gate==shell==tail`）。
  同套同侧（全 own）站点一起涨，恒等全绿不构成证人——p5b129 就是这种站点组合。

## 3 p5b129（站点全在 own 类）逐带暴露面

| 件 | 窗口 | 窗内 reset | `calls` 旧 | `calls` 修后 | 复位后窗 `calls` | 结论 |
|---|---|---|---|---|---|---|
| `p5b129_s_L06.json` | 2600,60000 | 1（f26099） | 726 | 726 | 0 | 修后与旧件逐值相等；纯复位后窗 [26100,60000) `calls`＝0 ⇒ 这 726 笔全在复位前，旧值不动 |
| `p5b129_s_play_l12.json` | 0,100000 | 2（f48584/f82110） | 3 | 3 | — | 修后与旧件逐值相等（calls/reached_byte/w1）⇒ 旧值不动。该带窗内复位 2 次，这 3 笔全在第一个 boot 内——推断依据＝计数没被叠层放大（若在复位①之后，旧缺陷件会把它计成 2 笔以上），不是逐笔帧号直读 |
| `p5b129_s_advL4.json` | 0,60000 | 0 | 3 | — | — | 窗内 0 复位 ⇒ 不暴露 |
| `p5b129_s_bossinj.json` | 23849,60000 | 1（f34214） | 0 | — | — | 该站无笔数 ⇒ 无虚增面 |
| `p5b129_s_play1.json` | 0,60000 | 0 | 0 | — | — | 该站无笔数 |
| `p5b129_s_fuzz_long.json` | 0,20000 | 0 | 0 | — | — | 该站无笔数 |

- 这张表里「修后＝旧值」本身就是证人：own 类站点上任何一次复位后执行，在旧缺陷件里都会计成 2 笔以上 ⇒ 计数不动 ⇔ 该站复位后没有笔数。
  直读只有一处（L06 复位后窗 `calls`＝0，`p5b132_m129_post_L06`）；其余带靠上面那条推断，表里逐行标了是哪一种。
- 电池件 `p5b129_b_L6win`／五个 `m_*` 窗口 [2600,5600) 内无 reset ⇒ 不暴露；`p5b129_b_L6full`／`m_frame_from_boot0` 窗内含复位，
  但其窗口内这些站没有笔数（L06＝直读；L6full 那条另按上表的计数不动推断）⇒ 数值不动。

## 4 p5b128：站点类＝orig ⇒ 六带不动；上批那条推断作废

| 件 | 窗口 | 按键口径 | `gate_ent` |
|---|---|---|---|
| `p5b128_w_L06`（旧件全窗） | [2600,60000) | passthrough | 21999 |
| `p5b132_m128_post_L06`（纯复位后） | [26100,60000) | passthrough | **13330** |
| `p5b128_w_play_l12`（旧件全窗） | [0,100000) | passthrough | 33983 |
| `p5b132_m128_post_L12`（复位① 后） | [48585,82110) | passthrough | **12202** |
| `p5b132_m128_post_L12b`（复位② 后） | [82111,100000) | passthrough | **5692** |
| `p5b128_w_bossinj`（旧件全窗） | [23849,60000) | idle | 551 |
| `p5b132_m128_post_boss`（纯复位后） | [34215,60000) | idle | **0** |

- **作废**：上批（P5b131 交接里那条待验证论断）猜“ph$10507 复位后零执行 ⇒ 所以 p128 旧件不是虚增”。
  现测纯复位后窗口非零（L06 13330／play_l12 复位①后 12202／play_l12 复位②后 5692），该论断不成立。
  p128 不虚增的真原因在站点类别（orig），不在“复位后静默”。旧件＝修后件是 orig 类的必然结果，不是巧合豁免。
- 段级静默是真的但只在一小段：[26100,26600) 这 500 帧 `gate_ent`＝0，而同窗对照组（调度链/跳板/扫描环）＝115/115/115/352 笔、`TAIL`＝115 笔
  （`p5b132_probe_L06_span500.json`）⇒ 通道在岗、别的站在跑，`ph$10507` 这一段确实不执行。

## 5 按键口径必须对齐

同一条带（bossinj）、同一个纯复位后窗口 [34215,60000)，被查站点都是 `ph$10507`（门入口那条 `LDA $0422`）。
第 1 行＝`p132_postwindow_probe` 配 passthrough；第 2 行＝`p128` 量具配 idle（＝p5b128 存档口径）；两行是两把尺读同一站点同一窗口，不是同一把尺换口径。第 3 行＝同一把探针在 idle 下另跑的 4000 帧短窗，直读对照组以证 0 不是通道失效：

| 口径 | 件 | `ph$10507` 笔数（探针字段 `q:gate0422`／p128 字段 `gate_ent`） | 对照组在岗 |
|---|---|---|---|
| passthrough | `p5b132_probe_boss_postfull.json` | 9829 | 是（ctl:tb43=10843 笔） |
| idle（＝p5b128 存档口径） | `p5b132_m128_post_boss.json`（p128 量具） | 0 | — |
| idle（探针对照组直读） | `p5b132_probe_boss_idle4000.json`（窗 [34215,38215)） | 0 | 是（ctl:tb43=115 笔） |

- 同窗同站、passthrough 与 idle 相差一整个量级（9829 对 0）⇒ 引 `gate_ent` 必须连带 `--mode`；p5b128 的 bossinj 存档口径＝idle。
- 不覆盖：idle 口径下这条门为何零执行，本批没有读数（按键怎么变成机器状态＝mode 生命周期，与 §7 第一条同批再追）。

## 6 新腿与牙齿

- `I0_hook_nested`（p128/p129/p130）：格上坐着第三方钩时报。射程只到“别人叠的”，抓不到“我自己重包自己的旧钩”。
- `I0b_hook_depth`（p129/p130）：钩深度恒 1。深度按 `base` 算——正确钩法 base 恒为共享原件 ⇒ 恒 1；旧写法第 n 次 boot 深度 n。
- 牙＝`--mutate=rehook_nested`（故意退回旧写法：在格上现值上再包一层）。同窗 [25900,26300)（含复位 f26099）现测：对照 `tail_hits`=214、恒等 全绿；突变 `tail_hits`=329、恒等 **['I0b_hook_depth']**。
- p129 同突变跑（`p5b132_m129_mut_nested_L6full`，窗 [2600,60000)）：七站深度全 2 ⇒ `I0b` 报，但 `calls` 等计数一字不动（该窗复位后这些站没有笔数）
  ⇒ 深度腿的价值正在这里：它在“数字恰好没被改动”的运行里也把错误钩法钉出来，不依赖某个读数刚好走偏。
- 对照件的虚增额度可独立核对：[25900,26300) 内虚增 329−214＝115，与探针对同段复位后 `TAIL` 的独立计数 115 相等（`p5b132_probe_L06_span500.json`）。
- 无牙登记：p128 唯一的编译表钩在 orig 类格上 ⇒ 深度恒 1、给不出反例 ⇒ 不给它配该突变，`I0b` 在 p128 上不装。
- 观测口径纪律（写给后面所有用编译表钩的批次）：
  1. 挂钩前先跑一次 `tools/p132_compiletable_class.js` 分类；own 类站点上的 boot 内 wrap ＝虚增。
  2. 原件只记一份（模块作用域），重装＝在原件上重包；再加深度断言与第三方叠层断言。
  3. 复位后读数为 0 必须同窗带对照组：对照组也 0 ⇒ 是通道失效不是机器静默。
  4. 混合类恒等能自己抓出这个缺陷；全同侧站点一起涨时恒等全绿不算证人。

## 7 未闭合

- 复位后 `$0422` 为什么恒 0（虚增只落在这个桶是它的下游后果）＝mode 生命周期问题，本批不追。
- workshop 里 100 件量具碰 `cpu.compiled`，只审了本批这三件＋p131；own 类 15 站（见 §1）是复查清单的起点。
- `p5b130` 的 `join` 字段：修后三带件未传 `--p128=`，故 `join=null`；旧件里那段是量具间接线，不是机器读数。

## 8 复现清单（workshop 目录下；带＝`tapes/`＋`evidence/p5b113_tape_bossinj_s3.json`）

```bash
# 站点分类（秒级）
node tools/p132_compiletable_class.js --out=/tmp/class.json
# 三带修后重录（p130）
node tools/p130_d1_writer.js --tape=tapes/tape_play_l12.json --from=0 --frames=100000 --out=...
node tools/p130_d1_writer.js --tape=tapes/tape_L06.json --from=2600 --frames=57400 --out=...
node tools/p130_d1_writer.js --tape=evidence/p5b113_tape_bossinj_s3.json --from=23849 --frames=36151 --mode=idle --out=...
# p128 纯复位后窗（口径照旧件：bossinj=idle，其余 passthrough）
node tools/p128_mode_writer.js --tape=tapes/tape_L06.json --from=26100 --frames=33900 --out=...
node tools/p128_mode_writer.js --tape=tapes/tape_play_l12.json --from=48585 --frames=33525 --out=...
node tools/p128_mode_writer.js --tape=tapes/tape_play_l12.json --from=82111 --frames=17889 --out=...
node tools/p128_mode_writer.js --tape=evidence/p5b113_tape_bossinj_s3.json --from=34215 --frames=25785 --mode=idle --out=...
# 复位后窗探针（对照组＋被查组同窗）
node tools/p132_postwindow_probe.js --tape=tapes/tape_L06.json --from=26100 --frames=500 --split=26099
node tools/p132_postwindow_probe.js --tape=tapes/tape_L06.json --from=26100 --frames=33900 --split=26099 --out=...
node tools/p132_postwindow_probe.js --tape=evidence/p5b113_tape_bossinj_s3.json --from=34215 --frames=25785 --split=34214 --out=...
node tools/p132_postwindow_probe.js --tape=evidence/p5b113_tape_bossinj_s3.json --from=34215 --frames=4000 --split=34214 --mode=idle --out=...
# 深度腿的牙（对照＋突变同窗）
node tools/p130_d1_writer.js --tape=tapes/tape_L06.json --from=25900 --frames=400 --out=...
node tools/p130_d1_writer.js --tape=tapes/tape_L06.json --from=25900 --frames=400 --mutate=rehook_nested --out=...
node tools/p129_scenestream_writer.js --tape=tapes/tape_L06.json --from=2600 --frames=57400 --mutate=rehook_nested --out=...
node tools/p129_scenestream_writer.js --tape=tapes/tape_L06.json --from=26100 --frames=33900 --out=...
node tools/p129_scenestream_writer.js --tape=tapes/tape_L06.json --from=2600 --frames=57400 --out=...
node tools/p129_scenestream_writer.js --tape=tapes/tape_play_l12.json --from=0 --frames=100000 --out=...
```

复位帧口径（`resets` 来自 tape 件本身）：L06 f26099；play_l12 f48584/f82110；bossinj f34214；play1／advL4／fuzz_long 带内无复位。
