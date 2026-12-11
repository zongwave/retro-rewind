# P5c11 · `dd2-rowinterp-grid/v1`：记录行解释器三站（派发头 `$AE21`／属性向量 jmpi `$AE66`／派发后补丁 `$AE38`）的机器级分层差分

**批次性质**：机器级差分批次（九通道之第九），**不是**取证批次，也**不是**领域规则。
落地的是 producer（`tools/rowinterp_grid.js` 参照机＋网格＋实战带对拍、`tools/rowinterp.js` 实战带采集器）、
两份 golden（`tapes/dd2_rowinterp_grid_v1.jsonl`、`tapes/dd2_rowinterp_live_v1.jsonl`）、
Rust 侧 `rowinterp`／`rowinterp_grid` 与 `tests/rowinterp_grid.rs`（11 测）。
**不命名任何 `R-*`，`Game::tick()` 不接线。**

批次问题＝P5c10 把装载臂两条 `jsr $AE21` 的去向登记成不判定，而那一站（记录行解释器）到此为止只有
静态阅读。三个问题必须由机器回答，不能由注释回答：

1. 装载臂写进 `$0E` 的行号怎么变成行指针、行首字节怎么变成属性向量、最后 `jmpi` 跳到哪儿；
2. `$AE38` 那段派发后补丁**由谁、从哪儿进去**——全 PRG 的字面 `jsr/jmp` 普查里它一站都没有；
3. 补丁尾按什么规则改 `$43,x`／`$4A,x`／`$03C8,x`／`$03E7,x` 四个变址单元，什么条件下才 `INC $43,x`。

参照机与 P5c1–P5c10 同一台（`boards/dd2/machine.js` 的 `Machine` ＋完整 ROM 图，**不** `enableCompiled`）。
三站都在 8KB block 5 ⇒ `prg[5]`，逻辑址＝phys（不换位）。

---

## 1 三站形状与静态归属（`node tools/disph.js 0ae21 0ae79`）

```
派发头 sprite_attr_dispatch_patch（$AE21..$AE37，11 条指令／0 分支）
$ae21  ldx $12 / lda $0e / and #$7f / asl / tay          行号 → 表内偏移（ASL 折进 8 位 Y）
$ae29  lda $ba32,Y / sta $29 / lda $ba33,Y / sta $2a     $29:$2A ← 行指针表[$BA32+2·($0E&$7F)]
$ae33  ldx $11
$ae35  jsr $ae66                                          压回 #$AE37

属性向量 jmpi attr_vector_jmpi（$AE66..$AE76，9 条指令／0 分支；也可从外部四站直接跳入）
$ae66  ldy #$00 / lda ($29),Y / asl / tay                行首字节 → 表内偏移（bit7 被 ASL 丢掉）
$ae6c  lda $ae79,Y / sta $2b / lda $ae7a,Y / sta $2c     $2B:$2C ← 属性向量表[$AE79+2·(行首字节&$7F)]
$ae76  jmpi ($002b)                                       通道边界＝首次执行完这条 jmpi

派发后补丁 post_dispatch_patch（$AE38..$AE65，22 条指令／4 分支）
$ae38  ldx $11 / lda $43,X / bmi $ae65                    bit7 置位 ⇒ 整个补丁跳过（四格零改动）
$ae3e  ldx $11 / inc $03e7,X / lda $4a,X / and #$fe / ora #$40 / sta $4a,X / lda #$60 / sta $03c8,X
$ae50  lda $43,X / cmp #$14 / bcc $ae65                   < #$14 ⇒ rts
$ae56  cmp #$17 / bcs $ae65                               ≥ #$17 ⇒ rts（合起来＝只在 #$14..#$16 续行）
$ae5a  ldy $12 / lda $03c1,Y / and #$02 / beq $ae65       **读回**的 bit1 清 ⇒ rts
$ae63  inc $43,x
$ae65  rts                                                弹「入口栈顶＋1」
```

节点表口径：`rowinterp` 的表含 `$AE35 jsr` 之后的头B＋`jmpi` 两节点（与 `attrjmpi` 表共享同址节点对象），
所以机器覆盖是 `rowinterp 20`／`attrjmpi 9`／`postdispatch 22` 条指令（11＋9＝20）。

**G0b 静态归属（全 PRG 字面 `jsr/jmp` 目标普查，站点按**自身 16KB 窗**换算落点）**

| 入口 | 站数 | 站点 |
|---|---|---|
| `$AE21` | **2** | `ph$0ae00`（臂1）、`ph$0ae1d`（臂2）——都在 P5c10 那条装载臂体内 |
| `$AE66` | **5** | span 内 `ph$0ae35`（`jsr`）＋外部四站 `ph$0afe7`／`ph$0b040`／`ph$0b129`（`jsr`）、`ph$0b144`（`jmp`，P5c9 的续派发尾） |
| `$AE38` | **0** | **无字面站** ⇒ 只能由 `$AE35` 的 `jsr` 压回 `#$AE37`、被派发到的 handler 用 `rts` 弹出而进入 |

0 站这件事的直接后果，也是最容易被读反的地方：`$AE65` 的 `rts` 弹的**不是** `$AE38`，而是装载臂那条
`jsr $AE21` 压的原始返回址（`#$AE02`/`#$AE1F`）——`#$AE37` 早被 handler 自己的 `rts` 弹掉了。
实战三带 311 次出口的 `postPc` 全部落在 `$AE03`/`$AE20`（装载臂的返回站），预置值 `$B401` 只在网格里出现
⇒ **一次 `rts` 弹址对拍同时是 caller 栈纪律的证人**（G13 与 G9 各钉一边）。

## 2 定义域：22 层分层穷举（非抽样）

单点输入＝`$0E/$11/$12/$04/$05` 五个标量＋行指针／属性表／行窗／零页窗的现场＋`sp`＋填充策略，
全积不可穷举 ⇒ 分 22 层，每层把一个判据扫满、其余字段钉成 `fix`。

| 层 | 站 | 扫描量 | 点数 | 判据要点 |
|---|---|---|---|---|
| A-ROWIDX | rowinterp | `$0E` 全 256 | 256 | `$29:$2A＝$BA32+2·($0E&$7F)`，ASL 只吃 bit0..6 |
| A-ROWLO | rowinterp | 行首字节 0..127 | 128 | 属性表索引 0..127 全覆盖（含表尾之后的野派发带） |
| A-ROWHI | rowinterp | 行首字节 bit7 组 128 | 128 | 与 A-ROWLO 成对 ⇒ bit7 不改变任何输出（G6） |
| A-ATTRLO | rowinterp | 属性表字节 lo 全 256 | 256 | 派发目的址低字节＝表字节原样，不经任何运算 |
| A-ATTRHI | rowinterp | 属性表字节 hi 全 256 | 256 | 同上（hi=`$00` ⇒ 目的址 `$00xx`，照样算离开） |
| A-REAL | rowinterp | 真表项 idx | 18 | ROM 真表 18 项逐条在机器上派发 |
| A-INTERNAL | rowinterp | span 内／外目的址 | 8 | 落回 span 内也按口径算离开（否则 handler 体会被算进本通道） |
| A-STACK | rowinterp | `jsr` 返回址栈证人 | 2 | 栈顶两字节＋1＝`$AE38`＝补丁尾入口 |
| A-PATOFF | rowinterp | 样式关／开八组合 | 24 | 样式只改「哪一字节被种」，不改控制流 |
| B-ROWLO | attrjmpi | `($29),0` 0..127 | 128 | 独立入口只证派发律本身 |
| B-ATTRLO | attrjmpi | 属性表字节 lo 全 256 | 256 | 同 A-ATTRLO 的独立入口形状 |
| B-REAL | attrjmpi | 真表项 idx | 18 | 独立入口的 18 项真表逐条派发 |
| B-PTR | attrjmpi | 行指针在行窗内平移 0..`$FB` | 63 | 读的就是那一格，无对齐／掩码副作用 |
| C-43 | postdispatch | `$43,x` 全 256 | 256 | 负 ⇒ 只 RTS；`#$14..#$16` 才可能 INC |
| C-4A | postdispatch | `$4A,x` 全 256 | 256 | `($4A,x&$FE)|$40` 的全量证人（bit0 清、bit6 置） |
| C-C1 | postdispatch | `$03C1[$12]` 全 256 | 256 | 只有 bit1 决定 INC，其余 7 位一律无关（8 对成对全等） |
| C-INC | postdispatch | `$43,x × bit1` | 20 | INC 判据的二维交叉（`$13/$14/$16/$17` 边界全在带内） |
| C-X11 | postdispatch | `$11` 全 256 | 256 | 四个写点随 `$11` 平移；`$43/$4A` 零页变址折回，`$03C8/$03E7` 绝对变址最远到 `$04C7`/`$04E6` |
| C-RAW1 | postdispatch | `$03C8,x ↔ $03C1[$12]` | 36 | 读回的 bit1 是刚写进去的 `#$60` 的 bit1＝0 ⇒ 不 INC（其中 6 点别名断裂，见 §4.4） |
| C-RAW2 | postdispatch | `$03E7,x ↔ $03C1[$12]` | 21 | bit1 读的是 INC **之后**的值 ⇒ 判据＝`(入口值+1)&2` |
| I-A | rowinterp | status 16 × 垃圾 8 | 128 | 无关性＋写面闭合 |
| I-B | attrjmpi | status 16 × 垃圾 8 | 128 | 同上（独立入口） |

**★ 两张表在 ROM 里，不在 RAM 里（自我纠错①，见 §6b）**：行指针表 `$BA32` 与属性向量表 `$AE79`
都被**绝对址**读取，往 RAM 窗种值 CPU 永远读不到。每个点先把两段各 `0x100 B` 从 PRG 还原成原文
（`head.romPatch`），再按点写覆盖字节：机器侧写 `bus.mem`（MMC3 已把 PRG 拷进 mem），模型侧走 overlay
⇒ 两边读同一份字节。实战点另可置 `ptReal` 读真表不覆盖。

样式律（`head.patterns`）：`rowPtr(i)=$0400+8·(i&$1F)`、`rowPat(j)=2·(j&$3F)`、
`attrPat(j)=$AE79+2·(j&$7F)`、零页窗恒等样式 `mem[a]=a&$FF`；`$0F=$0E^$A5`、`$10=$12^$3C`
**只在没有记录窗时**作为派生值使用（自我纠错⑤，见 §6b）。
关键常量：`PTAB=$BA32`、`TBL=$AE79`、`RET=$B400`、`DISP_PC=$AE76`、`RTS_PC=$AE65`、`ROW_PTR_MAX=$04FB`；
码宽 `rowinterp 21`／`attrjmpi 15`／`postdispatch 15`。
真表 18 项：`$AE9D $AE9E $AEC0 $AEDA $AF2B $AF97 $AFB5 $AFC2 $B019 $B072 $B08A $B096 $B0AB $B0BE $B0C9 $B0EE $B0FF $B10F`
（宽度自检 36 B＝18 项；表项 0＝`$AE9D`，该址首字节 `$60`＝RTS）。

**结果：2,898 点、22 层、GATE PASS 17/17**（不带 `--live` 时 14/14，全文 `evidence/p5c11_gate.txt`）。
golden 215,556 B，sha256 `e4727563398ece7538c0993d8f713d332c42949fabec4883eb6ea47411bcbccc`；
live golden 6,249,402 B，sha256 `a9ae68a25a27759a5a7aeb44727c6b4beb4852672eb3e7335f47eb8c9ee29846`。

逐点比较**六项**：出口类别／步数／目的单元末值／派发目的址／`rts` 弹址／写面。
机器覆盖 `rowinterp 20/20`、`attrjmpi 9/9`、`postdispatch 22/22` ⇒ 三站声明的每条指令都被机器真执行过；
`postdispatch` 4 条分支 × 2 出边各有证人（G1b 缺 0）。
出口覆盖 `rowinterp{dispatch:1204}`／`attrjmpi{dispatch:593}`／`postdispatch{rtsPost:1101}`（合计 2,898）。
19 层另比**机器节点路径**（`path_checked = 2,898 − 258`；不带路径的三层＝A-STACK 2 ＋ I-A 128 ＋ I-B 128）。

派发律（G3，判定 1,535 点、跳过不可预测 262 点，反例 0）：目的址＝`$AE79` 表 `[2·(($29),0 & $7F)]` 两字节；
行指针＝`$BA32 + 2·($0E & $7F)`（独立入口＝`$29:$2A` 原值）；两次 `ASL` 都折进 8 位 ⇒ 表内偏移 ≤`$FE`
永不跨页、行首字节 bit7 无效。两条登记（不作判据）：目的址落回 span 内的点 395（按通道口径仍算离开）；
行首字节可达索引 0..127 ⇒ 索引 18..127 读的是表尾之后的 handler 代码字节（野派发带，本批判定 573 点，
只钉地址律）。
补丁尾字节律（G5，判定 1,101 点，反例 0）：bit7 早退 134／INC 402／不 INC 565；别名证人 RAW1 30、RAW2 21。

## 3 实战带（`dd2-rowinterp-live/v1`）

采集器 `tools/rowinterp.js` 只**记现场、不复算**：`[E1]/[E2]/[E3]` 入口现场（三窗原样＋栈顶两字节）、
`[T]/[DJ]` 派发出口、`[X3]` 补丁尾出口（四格末值＋弹回址）、`[INT]` 中断（入口→出口窗口内落中断的调用不计）。
`attrjmpi` 只判 external `[E2]`——internal 的现场已被 `[E1]` 通道覆盖，不重复计。

| 带 | `[E1]`→判定（不计） | 外部 `[E2]`→判定（不计） | `[E3]`→判定（不计） | 去重 r1/r2/r3 |
|---|---|---|---|---|
| advl4 | 31 → 31（0） | 251 → 250（INT 1） | 31 → 31（0） | 31／250／31 |
| p12 | 86 → 86（0） | 619 → 615（INT 4） | 86 → 86（0） | 86／615／86 |
| 2p | 194 → 193（INT 1） | 1,166 → 1,165（INT 1） | 194 → 194（0） | 193／1,165／194 |

判定调用 `310＋2,030＋311 = 2,651`，外部站原始触发 2,036 次，九个 mismatch 计数
（`r1Disp/r1Cells/r2Disp/r2Cells/r3Cells/r3Pc/scalWin/model/conflict`）**全 0**；
不计只有 `r1Int 1`／`r2Int 6`，窗外与未闭合都是 0。逐带原始汇总见 `evidence/p5c11_sum_{advl4,p12,2p}.txt`。

★ **本批三带里没有一个现场出现过第二次**：`Σn／uniq = 310/310 = 2,030/2,030 = 311/311`（工具在 G13 后
把这条比值的判别力登记出来）。于是 `r*Conflict = 0` **没有证人**——它只保证「同一现场若给出两种判定一定
会被记下来」，不证明这条判据抓到过东西。跨带复用同一现场的对拍要等别的观测带。

★ `[X3].postPc` 三带合计 311 次全部是 `$AE03`/`$AE20`（装载臂返回站），`$AE38` 一次都没出现：
`$AE38` 是**入口**，`$AE65` 弹的是装载臂 jsr 的原始返回址。`[E1]` 的返回址分布（`$AE02`/`$AE1F`）
与 `[E3]` 的栈顶分布逐带相同 ⇒ 完整链的栈纪律有直证。

★ `attrjmpi` 独立入口远多于头内 `jsr`：外部四站 2,036 次 ⟶ 判定 2,030，头内 `jsr` 只有 311 次
⇒ 属性向量 jmpi 主要是被别处直接跳入的，不只是派发头的尾部（谁跳进来属取证问题，不在本通道）。

## 4 本批新事实（都是「读代码看不出来」那一类）

1. **`$AE38` 零字面站 ⇒ 补丁尾的存在完全靠栈**。全 PRG 没有一条 `jsr/jmp` 写它；它是 `$AE35 jsr` 的返回址，
   靠被派发到的 handler 的 `rts` 才走到。连带纠正一个容易写反的口径：`$AE65` 的 `rts` 弹的是**装载臂**
   `jsr $AE21` 的原始返回址（实战 311/311 落 `$AE03`/`$AE20`），不是 `$AE38`。
2. **X 寄存器锁存，标量改写不算数**。`$AE38` 与 `$AE3E` 两条 `ldx $11` 各自将当时的 `$11` 锁进 X；
   `$4A,x` 在 `x=#$C6`/`#$C7` 时折回 `$12`/`$11` 标量本身——补丁把标量改了，**X 寄存器不变**；
   而 `$AE5A` 的 `ldy $12` 会重载那个已被改写的 `$12`。`C-X11` 的 `x=$C7` 是网格里唯一「按标量读回 X
   就会算错」的点，也是模型初稿唯一的分叉点（G5/G7 各 1 点标量回绕证人）。
3. **写后读别名有两条，方向相反**：
   * `$12 = x+7` ⇒ `$03C1[$12]` 就是两条指令前 `sta $03c8,X` 写进去的 `#$60` ⇒ bit1＝0 ⇒ **无论入口种什么都
     不 INC**（RAW1 层 30 点证人）；
   * `$12 = x+$26` ⇒ 读的是刚被 `inc $03e7,X` 加过一的格 ⇒ 判据是 `(入口值+1)&2`，
     RAW2 的 21 点里存在「入口值的 bit1 与结果相反」的正例。
4. **别名有边界，不能一句「`$12==x+7` 就不 INC」带走**：`$03C8,x` 是 16 位绝对变址、`$12` 是 8 位索引，
   `x ≥ $F9` 时两种拼写分道扬镳（本层 36 点里 `x=$FF` 的 **6** 点）。那 6 点读回的是入口的 `$03C1[$12]`，
   bit1 置位就 **INC**。生产者 G5 自己记的 RAW1 别名数是 **30**，与 36−6 互为证人——
   上一轮摘要里「36 点一律不 INC」的说法不成立（勘误见 §7.1）。
5. **两次 `ASL` 都把偏移折进 8 位 Y** ⇒ 表内偏移 ≤`$FE` 永不跨页；行首字节 bit7 对六个观测项**完全无效**
   （A-ROWLO／A-ROWHI 128 对现场逐对全等）。
6. **补丁尾多半不 INC**：1,101 个判定点里 bit7 早退 134、条件不满足 565、真正 INC 402。
   「每帧都给 `$43,x` 加一」这种直觉在带内不成立。
7. **真表 18 项互不相同，但表项 0＝`$AE9D` 起首字节 `$60`**（RTS）⇒ 索引 0 的派发语义就是
   「跳到一个立刻返回的 handler」，与补丁尾的进入方式（§4.1）串成完整一圈：头 → 表 → handler → `rts` → 补丁尾。

## 5 现场种植写序（`head.writeOrder`，读者可照此重放，不需要生成脚本）

```
⓪ 两段 ROM 还原原文（$BA32 起 0x100 B、$AE79 起 0x100 B）
① 三个 RAM 窗：lo $0000–$01FF ／ hi $0300–$03FF ／ row $0400–$04FF（互不重叠，自我纠错②）
   优先级 记录窗 ＞ 样式 ＞ fill ＞ junk（mulberry32，每点从种子重新起流）；记录窗短于窗宽 ⇒ 余下填 0
② 标量 $04 $05 $0E $11 $12（只有 CTX 里真有标量字段的五格）；$0F/$10 无标量字段 ⇒ 走 ① 的优先级
③ ROM 覆盖：行指针表第 $0E&$7F 项（ptReal＝实战点读真值，不覆盖）
④ ROM 覆盖：属性表第 (行首字节&$7F) 项
⑤ 种植单元 c43 c4a crow0 row1 row4 row5 cE7 cC1 zp29 zp2a（址全部由 resolveHead 解析，预测不了就抛）
⑤b 栈内预置返回址 $B400（必须早于 eff 快照 ⇒ 模型的 rts 弹的就是这份；栈窗本身从写面里排除）
⑥ 实战带 rs（采集器登记的「本条路径实际读过的址⇒入口值」）最后覆盖
```

允许写面：`rowinterp = $29:$2A:$2B:$2C`、`attrjmpi = $2B:$2C`、
`postdispatch =` 以**有效入口 `$11`** 算址的四个变址单元（种植覆写标量时允许集随有效 X 平移，见 §6a③）。
G7 对全部 2,898 点断言写面 ⊆ 允许集 ∪ 栈窗 `$0100–$01FF`，反例 0／写面不可预测 0。

## 6 Rust 侧

模块：`src/rowinterp.rs`（944 行：三站节点表、`plant`、`run`、两条律、写面与 `planted_x11`）与
`src/rowinterp_grid.rs`（1,501 行：golden reader、逐点 `replay`、`model_path`、实战 `live_replay`）。
`lib.rs` 的再导出走带前缀别名（`RowinterpExit`／`RowinterpHead`／`RowinterpOutcome`／`plant_rowinterp` …），
因为短名与第八通道的 `Exit/Head/Outcome`、第七通道的 `face_allowed` 撞名。

`tests/rowinterp_grid.rs` 11 测各钉什么（头注写明 *No `R-*` name appears in this file, and none should be added*）：

| 测试 | 钉住的东西 |
|---|---|
| `golden_describes_itself` | 契约名／层元数据自洽／`bad` 全 0／码宽与 `rout.codeWidth` 相符——golden 一旦不再携带契约声明的定义域，其余十测会静默少比，这条先炸 |
| `every_grid_point_replays` | 2,898 点六项全等（类别／步数／目的单元／派发目的址／`rts` 弹址／写面） |
| `machine_node_paths_replay` | 2,640 点的**机器节点路径**＋「路径长度＝步数」这条编码契约＋**不带路径的三层名单本身**（A-STACK 2／I-A 128／I-B 128） |
| `write_faces_close` | 全部写面闭合；并显式断言「用 `ctx.x11` 而不是 `planted_x11` 会**凭空造出**反例」 |
| `x_register_latches_the_entry_11` | `x=$C7`：补丁确实写了 `$11`（别名），但仍在给 `$C7` 打补丁而非 `$C6` |
| `real_attribute_table_is_the_rom_bytes` | 真表 18 项＝golden 自带 ROM 字节；宽度自检；表项 0 起首 `$60`；A-REAL 18 点的派发址可由表字节复算 |
| `dispatch_law_recomputes_from_the_patterns` | A-ROWIDX 256 点的派发址可由三条样式律复算，**不经模型** |
| `row_byte_bit7_is_inert` | 128 对现场逐对全等（bit7 无效） |
| `write_after_read_aliases` | RAW1 的别名／断裂两侧分别断言（`off_alias == 6`），RAW2 的 `(入口+1)&2` 反号正例数 > 0 |
| `junk_stream_is_pinned_across_languages` | `mulberry32(6221067)` 前 12 字节 `3ee5cfe44e6448530f03f1bc`＋垃圾流按 lo→hi→row 顺序消耗整条流 |
| `live_band_replays_against_observations` | 2,651 个实战现场对拍 **tape 观测**（派发址／四格末值／弹回址），不是 producer 计数；九个 bad 计数与逐带 `bad_total` 全 0 |

门链（本批收工口径）：`cargo fmt --check` 通过；`clippy --all-targets` **0 警告**；
`cargo test -p double-dragon-ii` **93 通过 1 ignored**（原基线 82/1，本批 +11）；
`cargo doc` 只剩 `coef_at` 一条历史告警。两条 replay 的实测：
grid `points=2898 mismatch=0 path_checked=2640 path_mismatch=0 path_steps_bad=0 face_bad=0`；
live `points=2651`，派发／四格／弹址／写面／步数差异全 0。

### 6a Rust 侧自我纠错（本批七条）

1. `head.ret` 是 `$hex` 串（`"b400"`），reader 用 `num()` 读 ⇒ 直接 panic；改 `addr()`。
2. **`paths` 的编码＝每条已执行指令一个字符**（节点首指令＝该节点序号的 hex 数字，同节点其余指令＝`?`，
   长度＝该点步数）。模型一开始只发节点序列 ⇒ 2,640/2,640 全错。新增 `rowinterp_grid::model_path()`
   按节点的 `n` 展开，并把「路径长度＝步数」本身钉成断言（编码规则变了也会被抓）。
3. **写面允许集必须用「种植之后、`run` 之前」的入口 `$11`**（新增 `rowinterp::planted_x11`）：
   `x=$CE` 时种的 `c43` 落址 `($43+$CE)&$FF=$11` ⇒ 有效 X 变成 `$15`，用 `ctx.x11` 会造出机器从未产生的反例；
   反过来在 `run` **之后**再读 `$11` 也不对（`x=$C7` 时 run 自己的 `$4A,x` 补丁把 `$11` 改成 `$C6`）。
   `write_faces_close` 因此同时断言「字段口径会误报」，否则这条判据没有判别力。
4. live reader 的每带计数：去重现场数要对 `r1Uniq/r2Uniq/r3Uniq` 且**必须按 tape 过滤**；
   对 `head.calls`（那是判定调用数）会把三个带混成一个数。
5. 上一轮摘要里的「C-X11 窗外写点」是**算术错误的假警报**：`$03C8,x` 峰值 `$04C7`、`$03E7,x` 峰值 `$04E6`，
   都在行窗 `$0400–$04FF` 内，JS 与 Rust 的三窗口径本来一致。教训：**先跑真 golden，别把推测当阻塞**。
6. `mulberry32` 这条线本批真跑了（§6 表倒数第二行）——直接来自 P5c10 的教训：跨语言转写的 PRNG
   必须钉常量，不能靠「读代码核对」。
7. 本轮收尾新增：`machine_node_paths_replay` 的注释原来写「ten layers sweep without paths」，
   而 golden 里不带路径的是**三层**（258 点）。已把注释改成数出来的三条，并把 `(层名,点数)` 列表本身
   钉成断言：以后哪一层悄悄停止记路径，会在这里炸，而不是悄悄少比 258 点。

### 6b 生产者侧自我纠错（工具注释里的编号①②③⑤⑥⑦原样引用；写序 ⓪–⑥ 是**另一个编号空间**，编号 ④ 在工具里没有对应条目）

* **① 两张表是 ROM 不是 RAM**：初稿往 RAM 窗 `$05C0`/`$0600` 种值，CPU 以绝对址 `$BA32`/`$AE79` 读取
  永远读不到 ⇒ 机器与模型必然分叉。现在每点先还原 ROM 原文再写覆盖，模型走同一份 overlay。
* **② 三窗重叠**：初稿 `hi` 与 `row` 窗重叠 ⇒ 模型的 `find()` 只命中先注册者，行窗样式永远读不到。
* **③ 属性表项数**：初稿按 20 项写，宽度自检（`$AE79–$AE9D`＝36 B）翻出是 18 项。
* **⑤ 本批最贵一条**：初稿无条件写 `$0F=$0E^$A5`、`$10=$12^$3C`，于是实战带把真实快照里的 `$0F/$10`
  覆写成派生值，再拿它去对拍真实观测的 `o0f`/`o10` —— 七格里有两格被**自己的种植**覆写，
  判据按构造恒假（G11 310/310 全红），而参照机与模型在覆写后的字节上仍然一致 ⇒ G2 全绿。
  **失配的是判据失效，不是反例**；先修判据（记录窗优先，派生值只在无记录窗时用），不动模型语义。
* **⑥ `codeRule` 的码宽**：初稿写 13，与 `rout.codeWidth` 和落盘 `codes` 的实测 15 不符。
* **⑦ `raw` 段只记两小段不够**：初稿只记 `$AE21–$AE9D` 与 `$BA32–$BA42`，但模型与参照机都读到过
  记录之外的字节（属性表索引 18..127 读到 `$AE79+$FE` 之后；实战 `ptReal` 的行指针落在 `$BB2B`/`$BC49`
  这类地方）⇒ 脱离 ROM 镜像的读者（Rust／Python）复算不了这些点。改成一段完整的 `$8000–$FFFF`
  逻辑视口（block 5 逻辑址＝phys），8 KB 的 raw 让 golden 自足。
* **采集器汇总的说明文字**：`[E3] 栈顶分布` 那行初稿写「应全为 37 AE＝jsr $AE35 压的 `#$AE37`」，
  与实测的 `$AE02/$AE1F` 矛盾——那是把 handler `rts` 弹掉 `#$AE37` **之前**的栈顶当成了 E3 现场。
  本批用当前工具重采三条带，`evidence/p5c11_sum_*.txt` 与工具当前版本逐字一致。
  **纪律：evidence 里的采集汇总必须是当前工具跑出来的**，否则读者按工具复现不出那份文字。
* **闸门行的数字口径**：G11–G13 行首的「判定 N」初稿是**该行所有列出计数之和**，把 `r1` 与 `r1Uniq`
  一起加进去 ⇒ 31 次调用印成「判定 62」。已改成判定调用数（其余计数照原样列在括号里），
  并新增一条「去重判据判别力」的登记（§3 的 ★ 那条）。两处都只改控制台输出：改完重跑，
  两份 golden 与改前 `cmp` 逐字节相同（见 `evidence/p5c11_gate.txt` 头注）。

## 7 勘误（对上一轮交接摘要与本仓库既有说法）

1. **「C-RAW1 36 点全部 `y12==(x11+7)&0xff` ⇒ 一律不 INC」不成立**。`$12` 是 8 位索引、`$03C8,x` 是
   16 位绝对变址，`x ≥ $F9` 时两者分道（本层里 `x=$FF` 的 6 点，点 #32–#35 就能看到 bit1 置位照样 INC）。
   生产者 G5 自己记的 RAW1 别名是 30 点（30＋6＝36），与 Rust 的 `off_alias == 6` 互为证人。
2. **「本批不 push 是用户常令」不成立**。`HANDOFF.md` 与 `AGENTS.md` 里都没有这条指令；那句话最早出现在
   P5b27 前后的交接正文里，被后续会话逐级抄成「常令」。`HANDOFF.md` 写的收工口径本来就是
   `commit + push + ls-remote` 校验，本批按它执行（`git push origin main` 后 `git ls-remote origin main`
   已核对到本批 tip）。
3. **被反复当作「绝不能 stage 的未提交改动」的那批 sabotage 文件早已入库**：`implementations/rust/Cargo.{toml,lock}`、
   `rust/README.md`、`crates/games/sabotage-domain/`、`sabotage-semantic/src/domain_export.rs`、
   `domain_snapshot_tests.rs`、`docs/sabotage-domain-evaluation.md` 都在另一 agent 的 `1412f99`（P16）里
   提交并推送，与磁盘内容逐 blob 相同。本批对 sabotage 零改动、零 stage（暂存区 `grep -c sabotage` ＝0）。
4. `lib.rs` 第九通道段初稿写「2,651 distinct entry contexts behind the **4,671** calls」：4,671 在两份
   golden 里都不存在、reader 也复算不出来。已换成 reader 能直接断言的四个数
   （310／2,030／311 与外部站 2,036，见 `Live::calls`）。

## 8 确定性

* 最终跑法（cwd＝`workshop`、不带 `--out`/`--live-out`）写出的两份产物与入库版本 `cmp` 逐字节相同
  ⇒ `evidence/p5c11_gate.txt` 描述的就是入库的那两份 golden。
* 换 cwd（`workshop`／`/tmp`／`/home/ft`）、`--out`/`--live-out` 换目录、带与不带 `--live` 共四种跑法：
  网格文件逐字节相同，带实战带的三种跑法 live 文件也逐字节相同；不带 `--live` 输出 `GATE PASS 14/14`。
* 三条 `--live` 输入是本批**重新采集**的：`ri_{advl4,p12,2p}.jsonl` 与上一轮生成这两份 golden 用的三份
  `cmp` 逐字节相同 ⇒ 采集器与参照机在当前工作树上仍给同一份现场。
* golden 无时间戳、无绝对路径：`head` 只有 ROM md5 `b83eaf48d6047101ad604c830ba44e3a`、`prgBlock 5`、
  `status0 #$24`、`junkSeed 6221067`、`ret $B400` 与规则文本／计数。
* 闸门名单与 pass/fail 一律动态生成（`GRID_GATES` 在挂 `--live` **之前**冻结），所以带不带 `--live`
  都不会改变网格 golden 的字节。

## 9 复现

```
# ① 实战带采集（一次性，产物落 /tmp，不入库；三份 jsonl 与上一轮的 cmp 逐字节相同）
node tools/rowinterp.js --tape tape_advL4    --frames 11200 --win 0-11200 --json /tmp/p5c11d/ri_advl4.jsonl
node tools/rowinterp.js --tape tape_play_l12 --frames 13200 --win 0-13200 --json /tmp/p5c11d/ri_p12.jsonl
node tools/rowinterp.js --tape tape_2p       --frames 11000 --win 0-11000 --json /tmp/p5c11d/ri_2p.jsonl
# ② 网格＋实战带对拍（不带 --out 即写 workshop/tapes/；全程约 2 s）
node tools/rowinterp_grid.js --live /tmp/p5c11d/ri_advl4.jsonl,/tmp/p5c11d/ri_p12.jsonl,/tmp/p5c11d/ri_2p.jsonl
# ③ 逐带原始汇总（evidence/p5c11_sum_*.txt 就是 ① 的标准输出）
# ④ Rust 侧复算（11 测，约 0.8 s）
cargo test -p double-dragon-ii --test rowinterp_grid
# 反汇编核对
node tools/disph.js 0ae21 0ae79
```

## 10 验证了什么／还没验证什么

**验证了什么**（每一句都对应 golden 里的一层或一条闸门）：

* 三站的**控制流图**而非只有输出：每条声明指令都被机器执行过（20/20、9/9、22/22）、
  4 条分支的两条出边各有证人、19 层逐点机器节点路径与模型一致（2,640 点）；
* **派发律**：行号→行指针→行首字节→属性向量→`jmpi` 目的址的整条地址算术，含两次 `ASL` 折进 8 位、
  bit7 无效、真表 18 项逐条、样式层可由样式律独立复算；
* **补丁尾字节律**：bit7 早退、三处写、`#$14..#$16` 窗口、读回 bit1 才 INC，含 X 寄存器锁存与两条
  方向相反的写后读别名及其**边界**（`x≥$F9` 断裂）；
* **通道边界的栈语义**：`$AE35 jsr` 压 `#$AE37`、`$AE65 rts` 弹装载臂原始返回址（网格 2 点栈证人＋
  实战 311/311 弹址对拍）；
* **实战带**：2,651 个去重现场的入口现场 ⇒ 参照机重跑＋模型复算 ⟺ tape 观测，九个 mismatch 计数全 0；
* Rust 与 JS 在**同一份 golden** 上给出同一结论（跨语言常量、逐点六项、逐点路径、逐现场三观测）。

**还没验证什么**（不判定登记，既不记通过也不记反例；前五条照抄 golden `head.notJudged`）：

1. 目的 handler 体**不执行**（口径＝首次离开 `jmpi`）⇒ 18 项表各自的语义不判；
2. 索引 18..127 的野派发带只钉地址律：它要求行首字节 bit6/7 的组合，**可达性未证**；
3. `$0F`/`$10` 的 xor 派生值是**本工具的现场构造**，不宣称与实战值域一致（只在无记录窗时启用）；
4. `attrjmpi` 外部四站（`ph$0afe7`/`0b040`/`0b129`/`0b144`）的调用方归属与可达性不在本通道；
5. 补丁尾写回的 `$43,x`/`$4A,x`/`$03C8,x`/`$03E7,x` 四个发射格的**领域含义未证**
   ⇒ **整条通道不命名 `R-*`，不进 `Game::tick()`**；
6. 可达性一律属取证带：本通道证「给定现场机器怎么派发、怎么写」，不证「哪些现场真能出现」；
7. `r*Conflict` 在本批三带**没有证人**（现场从未出现第二次，§3 ★），跨带同现场对拍待其它观测带；
8. `$AE21` 那两个 caller 的语义属 P5c10 通道；本批不判「装载臂为什么这时敲它」，P5c10 也不判
   「敲进去之后发生了什么」——两批各说各的证据，互不背书；
9. 调度层／扫描门／参数生命周期／数值内核四层照旧分开，本批不动它们，也不为它们增加抽象。

**下一批候选（推荐序）**：

1. **`$E0 bit4` 的手柄来源**：P5b12 只证到它是快慢道翻转的充要输入（干预证据），
   它如何从 NMI 手柄状态产生**尚未取证**，两条结论不得合并；
2. **装载段／扫描环调用者归属与 bank7 逻辑 tick 上游**（调度层）：逻辑 tick 与视频帧并非一一对应，
   「每帧更新」这类说法在证据上必须先分成六个不同频率的事件；
3. **属性表 18 项各自 handler 的语义**：本批把「`jmpi` 出去到哪」定为不判定正好接续，
   但需要跨带正反样本才可命名，容易过度概括 ⇒ 排在有把握的取证之后。
