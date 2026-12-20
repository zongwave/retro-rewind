# P5b147 `$04A5` 写手段归属（静态 9 站＋九带动态）

问句来源＝领域线 P5c79 段④：`INC $04A5` ROM 字节 3 处而观测名册 2 站（多出 ph$1f349）；`STA $04A5` 5 处、六带无一观测。

## 1. 件与口径
- 静态件 `tools/p147_w4a5_static.js` → `evidence/p5b147_w4a5_static.json`：绝对写手段普查（STA/STY/STX/INC/DEC/ASL/ROL/LSR/ROR abs）＝**9 站**；变址别名候选＝**20 站**（MMC3 影子区 `STA $0486/$0487/$0488,Y` 系列需 Y=$1D..$1F＋ph$1b8fc base$04a2 需 Y=$3＋bank15 inRange=0 一处）。三判据 inRange/block/align 分开给，不并布尔。
- 静态定值（traceValue＝受限符号行走：只认 `LDA #imm` 常量、`LDA/LDX/LDY #imm` 的 Z/N 常量、可判定分支走向；其余清空/放弃）：
  | 站 | 定值 | 证 |
  |---|---|---|
  | `$8CA3` | $00 | loader ph$18c9e `lda #$00`，中间仅 `sta $065f` |
  | `$91BE` | $00 | loader ph$191ac |
  | `$91D2` | $00 | loader ph$191d0（同块 1 步） |
  | `$F0D7` | $60 | `lda #$60; ldy #$80; bne $f0d7`——bne 必取（LDY 非零⇒Z=0），`lda #$30` 静态不可达 |
  | `$92C2` | 未定 | inRange=0，beyondLastBlock=$30，各种子线性路均断 |
- 动态件 `tools/p147_w4a5_sites.js`（命令单 `tools/p147_runs.sh`）：钩 9 站到达址＝ph+3（onEnd 后读 m[$04A5]＝post；pre＝上一条 onEnd 快照；preVia 随行暴露 NMI 介入）＋bus.write 全量 census（writer 观测 PC＝写指令执行完后的 PC＝真写址+len）＋`cpu.compiled[ph]` 随行。九带＝play1/l12/advL4/bossinj/fuzz_long/menu/pause/gameover/script。

## 2. 裁决
1. **ph$1f349**＝`$E0 bit4` 等待环自旋计数（环体 ph$1f345 `sta $f1; inc $04a5; jsr $ee23; lda $e0; and #$10; beq $f345`），不是第三种节拍来源；九带零到达（与 p146「$F32C/$F33C 所在等待环带内未进」同族）。九带内未观测≠不可能。
2. **STA 五站**：四个定值 $00/$00/$00/$60；动态上 `$F0D7` 两带正读数（play1 f51786：pre 195→post 96；l12 f21931：pre 201→post 96）＝与静态定值吻合；`$8CA3/$91BE/$91D2` 九带全 0（静态定值无动态证人）。
3. **`$92C2` 不是数据巧合**：l12/boss 同帧 f7720、advL4 f7918 各到达 1 次（bank6 pin 过），写值恒 **$40**，现场 ec=$40/cmd=$02/ff=0，compiled=true（inRange=0 但被编译执行）。站点语义未归属，登记为「在跑、值确定、语义未知」。
4. **第 9 位推手（DEC）闭合**：`DEC $04A5@ph$1F0F7`＝$F0D7 事件的倒计数尾——写 $60 后 3 帧起每 3 帧一步共 96 步（census delta {0:96, ff:96}＝RMW 双笔 192）；play1/l12 两带形态逐字段同。语境：STA 现场 ec=$C0，倒计数段 ec=$80、NMI 已开（块内 `jsr $feac`＋`sta $ec $80`）。
5. **census 闭合**：九带 writer ⊆ {tickinc `ph$1EDEF`(obs $1EDF2)、装载环 `ph$1F434`(obs $1F437)、boot 清零 `ph$1FD7B sta ($04),Y`(obs $1FD7D，间接存储类＝静态普查盲区，指针值非静态可枚)} ∪ {$F0D7,$F0F7,$92C2}；别名 20 站命中 0；名册外 writer 0。恒等式 Σcensus.n＝bootfill＋Σ(mult×到达)（INC/DEC=2、STA=1）逐带成立。
6. **pinfail（同 log 异 bank 假到达）**：`log$8ca6`（ph$18ca3 的到达址）九带被 bank2 本体路过（menu 294/pause 69/over 1283/fuzzL 312/play1 806/boss 981），`log$91d5` 在 advL4 30 次——bankHist 全为 bank2 物理址；bank6 真站到达始终 0。此路径不改写 $04A5（census 无对应 writer）。

## 3. 仪器自查（本批自纠）
- 首版 `bump()` 在 physOf pin 之前 ⇒ stdout 计数把 pinfail 计入站点（STA@18ca3 误报 294/312/1283/69）；tail 的 siteArr/census 在 pin 之后、不受影响。修复后 pinfail 单列 bankHist。
- traceValue 首版取「最远对齐种子」读到垃圾字节（把误译的 rts 当线性路断）⇒ 改「包住站点的基本块起点优先、最近对齐兜底」。
- `dec()` 绝对操作数文案 `toString(4)`→`toString(16)`；分支落点 bank 掩码 `&0xc000`→`&~0x3fff`。
- census 曾把 pinfail 字符串键当 writer 落盘 ⇒ mkexpect/summarize 双侧按 `/^[0-9a-f]+$/` 过滤（run 件保留原样，sha 以入库件为准）。

## 4. expect 与电池
- `tools/p147_mkexpect.js` → `evidence/p5b147_expect.json`（九带 siteArrivals/census/pinfail/带口径全钉，含 0）。
- `tools/p147_summarize.js` C0-C5：C0 writer 归属名册（名册外＝FAIL）／C1 RMW 笔数与 delta 直方／C2 正对照按钉／C3 到达与 pinfail 直方钉＋样例语义（INC post=pre+1、DEC post=pre−1、STA post∈钉值集）／C5 带口径＋总量恒等。九带全绿。
- `tools/p147_battery.sh`＋`p147_bat_mut.py`：play1 CAUGHT 9/9、l12 9/9、menu 7/7、script 4/4（无效目标 SKIP），BAD=0，benign 零误伤。
- 九带 run 件入库＝`evidence/p5b147_run_<band>.jsonl`（expect 由它们现算再生可复验）。

## 5. 未闭合（照登）
- `$F0D7` 事件的游戏语义（cmd 两带不同＝0/11；与 play1 f51786、l12 f21931 的时间线因果）未归属。
- `$92C2` 归属例程与 $40 语义；inRange=0 而 compiled=true 的编译器发射来源。
- `$8CA3/$91BE/$91D2` 三站只有静态定值，无动态证人；其入口候选（$8CA0 等）在九带亦未观测。
- boot 清零站只登记观测 ph，指针装载器全路径未拆。
- 值域命题仍按带，不并集。

## 6. 回 Bacon（`sta $ec` 名册三差集＋口径）
- 口径＝列表：p5b145 `evidence/p5b145_nmi_chain.md` §65 小标题「`sta $ec` 7 站」系计数笔误，下列 **8** 条为准；本节即该句的勘正登记。
  **`p5b145_nmi_chain.md` 本体一字未改**（现算 sha256 前缀仍 `63a7e24d`＝他线 cites 所钉字节）：他线按文件字节引用它，改一个字节会让他的钉按设计变红，而这条勘正不需要那份代价。原句以本节作废；就地改文等他线重钉之后随下批做。
- 差集三条分类：`ph$45e6`＝数据巧合（inRange=0 且线性解码无边界，邻界在 $45e5/$45e7）；`ph$1f427`＝双边界候选（相邻线性解码边界落 $4f26/$428，但 blocks.json 有 1f427 块起点＝翻译器见过入边；语义未归属）；`ph$1FFCE`＝真代码（reset 初始化 `txs; lda #$80; sta $ec; lda #$c0; sta $ed`），名册新增候选，未并入 8 条列表。
- window_label 建议（解析对象而非比较字符串）：同意，登记为他线教训；我侧比较型断言的同类自查随下批做。

零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 未接、写域＝workshop/tools＋workshop/evidence。

## 勘正（P5b151，2026-12-20）——本文 §1 的"变址别名候选＝20 站"与 §5 的"别名 20 站命中 0"按新件面重读

来源＝领域线 P5c81③ 带 opcode 读数；我侧独立复算证实：生成器 `tools/p147_w4a5_static.js` 的变址表把
`0xb9`（LDA abs,Y，读）误记成 `STA abs,Y`，且 `0x99`（真 STA abs,Y）缺席。
件面直方：19 行 op=`b9`（装载）＋1 行 op=`9e`（`ph$3f9dd` STX abs,Y，真存储）。
故 §1 那句"MMC3 影子区 `STA $0486/$0487/$0488,Y` 系列"里被引用为 STA 的 `$0aaec/$0aaf1/$0aaf6` 等是 LDA——装载，不是写手。

修正后（表补 `0x99`＋RMW abs,X 六码 `1e/3e/5e/7e/de/fe`，删 `0xb9`）：
- 窄窗 [$0485,$04A5] 存储/改类别名＝**8 站**：`ph$0be1e/$0be21/$0be26/$0bea2/$0beaf`（STA abs,Y base$0486/$0487/$0488）、
  `ph$1c4b0`（ASL abs,X RMW base$0485）、`ph$2538d`（**STA $04a5,Y reach=$00**，Y 取零即写目标本体，旧表因缺 `0x99` 整类漏检；inRange=0）、
  `ph$3f9dd`（STX abs,Y base$049f；inRange=0）。
- `aliasWideCount`＝同 10 码全窗 base∈[$03A6,$04A5] 扫描计数＝**261**（P5c81③ 同数；是扫描计数，不是候选上限）。
  base>$0480 与 base≥$0480 两窗同 8 站（$0480–$0484 无条目）。
- 九带观测闭合不受影响：九带 census writer 各 1 站，逐带核对无一行经别名面归属（假 LDA 行从未被消费）；
  承重腿仍是总线级枚举（寻址无关），静态漏斗形状修正不改名册外 writer 0 的结论。
- 新牙：`p147_summarize.js` C0b 用独立 opcode 字面表逐行验 ROM 字节＋窄窗站集从 ROM 重推全等＋正对照 `ph$3f9dd`；
  电池 `p147_static_mut.py` 三红格（relabel/bogus_line/drop_control）＋benign 绿控。
- 教训：静态件的 mn/kind 来自生成器唯一字面表时，表错＝件面错且读不出；跨产器字面表互拍（生成器 IP ⇄ summarize ALIAS_OP 两处独立）才成腿。
