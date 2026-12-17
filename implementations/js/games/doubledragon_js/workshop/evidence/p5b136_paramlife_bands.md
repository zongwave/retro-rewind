# P5b136 — 参数生命周期量具换带重跑（p5b13 §8.6 外部效度）＋ 163③ 勘正

## 0 批次定位
- p5b13 §8 登记的头号风险：「装载值集合只是这条带的；换带（换关卡、boss、bonus、2P）必须重跑本工具，
  不能沿用装载表」。本批＝兑现这句话：同一把静态归属表（p5b13 首错已修的 feeder 表）**一字未改**，
  换三条单 boot 带重跑——`tape_2p`（双打）／`tape_fuzz_long`（随机输入 20000 帧）／`tape_advL3`（过关带，含 4 笔配方 poke 入窗）。
- 多 boot 带（play_l12/L06/advL2 有窗内复位）**本批不跑**：fork 件对窗内 resets 直接 throw
  （须先移植 p135 的 CLEANF 幂等挂法，防跨 boot 叠层/丢计两向失真）。
- 量具：`tools/p136_paramlife_band.js`＝`motion_paramlife.js`（p5b13 旧件一字不动）＋`--tape=` 参数化
  ＋poke 双形态归一（P5b135 教训前置）＋复位带守卫＋band 头行。离带分析器 `motion_paramlife2.js` 原样复用。
- 零规则：不命名 R-MOVE-2、`Game::tick()` 不接；rust/specs/tapes/idiom/machines 零触碰；旧 evidence 零改动。

## 1 命令与件
```bash
node tools/p136_paramlife_band.js --tape=tapes/tape_2p.json        --frames 11000 --win 300-11000   --json /tmp/p136/pl_2p.jsonl
node tools/p136_paramlife_band.js --tape=tapes/tape_fuzz_long.json --frames 20000 --win 369-20000   --json /tmp/p136/pl_fuzz.jsonl
node tools/p136_paramlife_band.js --tape=tapes/tape_advL3.json     --frames 25000 --win 2500-25000  --json /tmp/p136/pl_advL3.jsonl
node tools/motion_paramlife2.js /tmp/p136/pl_<band>.jsonl
```
事件流 jsonl（4.9/9.8/12.3 MB）不入库（同 p5b13 惯例，可由上列命令＋入库 tape 复算）；
三带 `*.neg.json` 均为 `[]`（NEG=0）。

## 2 主结果：静态归属表在三条新带上零反例
| 带 | 窗 | W 写入 | W_ok | NEG | 写站 | handler 入口 | K | K0(早返) | 跨槽写 |
|---|---|---|---|---|---|---|---|---|---|
| 2p | [300,11000) | 3242 | 3242 | 0 | 18 | 19 | 4867 | 2828 | 0 |
| fuzz_long | [369,20000) | 6900 | 6900 | 0 | 18 | 21 | 9641 | 6101 | 0 |
| advL3 | [2500,25000) | 8922 | 8922 | 0 | 18 | 21 | 12426 | 7918 | 0 |

- [A] 三带合计 **19,064 笔写入逐例命中、反例 0**；来源类分组无新类
  （`SELF_OP lsr`／`TABLE_Y $8240,Y`／`FROM_Y tya`／`CONST #0/#2/#3/#4`）。
- [G] 恒等式三带全成立：`scan=7×ring`、`route=Σhandler入口`、`K=有K的(圈,槽)段`、`K0=K中d=0`。
- [F] `$43,x` 写站拓扑同构（置位主力 ph$a02a/ph$81d7，清零主力 ph$1322d/ph$13139/ph$9fb3/ph$868d＋fuzz/advL3 新增可见 ph$12a00）。

## 3 写站集合四带全等；39 站连三带都请不动
- 归一化后四带（play1＋三新带）执行到的 `$0316,x` 写站是**同一 18 站**：
  `81ce 8204 826e 83b9 83db 8674 86bb 86e0 8703 8726 8749 8774 87ce 8812 8c94 8d9d 8e5a 9250`（ph 低 16 位，含页 8/9）。
- 静态 57 站里那 39 站（含 22 个"静态会调内核"的）**在双打、随机输入、过关三条带内仍一次未执行**
  ⇒ p5b13 §8.1 的幸存者偏差风险从「换带必现」降级为「四条带（双打/随机/过关/主带）都没出现」；
  值域口径照旧只按带读数写（装载值域四带一致＝{0,2,3,4,5}∪表值，`tya` 的 8 支四带零样本——
  与领域线 P5c50「8 支值域外」读数是两条独立腿，类名不同：本件＝执行观测集合，彼件＝通道值域）。
- 带内 handler 入口：2p 仍 19；fuzz/advL3 出现 **21**——新增 h37(`$8a51`,1×)／h38(`$8a5d`,41×)，
  两族零写参数、零内核调用（非运动 handler，领域含义未归属）；M（会调内核）四带同集合 7 族。
- 观察登记（不当因果）：fuzz 与 advL3 在 h37=1/h38=41/h51=40/h8=20/h75=12 逐数相等——两条带前段共享剧本窗口的可能性未查。

## 4 ★勘正 163 段③（答领域线 P5c75①，件为准、prose 作废）
- 入库件 `evidence/p5b134_compiletable_class3.json`（sha `6e660d4c…`，现查未变，无 class4 顶替）里
  `domain:rd080c7` 的 `class` 与 `classResolved` 均 **own**、`boot1_types`＝function（钩装过）。
- 163 段③「ph$080c7＝orig」与件相反，**作废**。正确口径：领域线十格＝九格 orig ＋ `ph$080c7` own；
  tallyExtra 恰 +1（own 26→27）由领域线复核。我 rd 那条"自家一条腿"的暴露面判定方向不变（own＝有叠层暴露面）。
- 教训同 P5c62 同族：**入库件与散文对撞时以件为准**；散文书写提交前应回读件字段。

## 5 还没验证什么
- 多 boot 带（play_l12/L06/advL2）未跑（fork 守卫 throw）；boss/bonus 带未跑；`$003c,x` bit5 仍无样本。
- h37/h38 的领域含义未归属；fuzz/advL3 逐数相等的来路未查。
- 装载值域仍是观测集合口径；39 站的「换带会出现」在更多带型（关卡编辑器产物？菜单长驻？）上未证伪。
