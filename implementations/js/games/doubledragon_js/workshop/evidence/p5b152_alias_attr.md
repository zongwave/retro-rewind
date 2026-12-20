# P5b152：窄窗别名 8 站逐站归属登记（零规则批次，不命名 R-MOVE-2/3，`Game::tick()` 未动）

工具 `tools/p152_alias_attr.js` 产出 `evidence/p5b152_alias_attr.json`；输入件 `p5b147_w4a5_static.json`（sha 见 JSON `source.sha256`，现算=abd5e711…＝定稿件）。
口径：log=ph&0xffff；bank=ph>>14；census `back.c`＝产器解码给的指令起始（其 `guessLen` 自标为解码估计），第二口径 onEnd＝本站 p147 长度表指令长；pinfail＝站点 PC 未定住的写桶，`bankHist` 键＝oph log。**（本行 pinfail 那句口径错，P5b154 勘正见文末；其余各句仍有效）**

## 三条独立证据链（各记各的，不互相背书）
- A 声明面：站点在 `game/gen/dd2.code.ranges.json` 翻译器代码区间内与否。
- B 对齐面：能否从 `translated/blocks.json` 块起点线性对齐到站点（p147 alignProof 同尺）。
- C 动态面：九带 `tail.census`（含 back.c/onEnd 两口径）与 pinfail log。零命中＝未观测，≠不可能。
- 防死 join 正对照：每个非空 census 带里至少一条 `back.c` 命中 9 个已知直写站（18ca3/191be/191d2/192c2/1edef/1f0d7/1f0f7/1f349/1f434），现跑九带全过。

## 归属表
| 站 | bank | 指令 | base/reach | A | B | C | 登记 |
|---|---|---|---|---|---|---|---|
| ph$0be1e | 2 | STA $0486,Y | $0486/$1F | 内 | 对齐 $bdf8(23) | 九带 0＋pinfail 无 | 代码块内静态候选。块形＝对 $0486/$0487/$0488 三数组按 Y 索引写常数（lda #$99/#$9），块内 y 由 jsr $be5e 回来后 tay 得出、无静态常量；命中 $04A5 需 Y=$1F，装载来源跨站未裁 |
| ph$0be21 | 2 | STA $0487,Y | $0487/$1E | 内 | 同上(24) | 0 | 同上，需 Y=$1E |
| ph$0be26 | 2 | STA $0488,Y | $0488/$1D | 内 | 同上(26) | 0 | 同上，需 Y=$1D |
| ph$0bea2 | 2 | STA $0486,Y | $0486/$1F | 内 | 对齐 $be44(45) | 0 | 同族 BCD 形例程（cmp #$a/sbc #$a 域运算）；块内可见 tya→lsr→tay（Y 被例程改写），静态射程未裁 |
| ph$0beaf | 2 | STA $0486,Y | $0486/$1F | 内 | 对齐 $be51(45) | 0 | 同上一族的另一条 ora #$f0 支 |
| ph$1c4b0 | 7 | ASL $0485,X | $0485/$20 | 内 | 无块对齐（翻译器未见此边界） | 0 | B半。站点前自由线性形＝同款 BCD 域运算尾（beq 跳过本站的形状）；需 X=$20，RMW 两笔写口径适用 |
| ph$2538d | 9 | STA $04a5,Y | $04A5/$00 | 外 | 无 | 0 | 声明区间外＋全 ROM 无 JSR/JMP $538d＋后继字节解出 anc/and 数据形 ⇒ 字节巧合候选（P5b151 commit 里"第一归属候选"至此降级：静态三面无一支持它是代码） |
| ph$3f9dd | 15 | STX $049f,Y | $049F/$06 | 外 | 无 | 0 | 同上：区间外＋无调用者＋前后字节 lax/sax/nop 数据形 ⇒ 字节巧合候选 |

九带 pinfail 桶全部 log 只有 {8ca6, 91d5}，无一为八站 log。

## 一条通过不买到什么
- 不说八站永不会写 $04A5：零观测带＝bank2/7/9/15 的映射与执行面只覆盖九带跑到的部分。
- 不说 bank2 五站是同一个例程：只登记了数组写形与域运算形的相似，入口/返回归属未裁。
- 不说 ph$2538d/3f9dd 必为数据：三条静态信号（区间外、无调用者、后继形状）没有一条是总线级否证。
- 不说 Y/X 值域已裁：八站的索引寄存器装载来源只登记了块内可见行。
- 不说 ph$1c4b0 未执行：无块对齐＝翻译器未发现入口，动态面它只欠逐站钩。
- census `back.c` 是产器按解码估计长度回填的站点，非总线自带属性；本批用 onEnd 第二口径同判，两口径同零才记零。

## 勘正（P5b154，工具与件同批改名）
1. **pinfail 不是写桶**：它挂在 `cpu.onEnd` 上，数的是「名册站到达 log 上出现同 log 异 bank 的假到达」＝到达通道计数；键＝到达 log（16 位 pc），`bankHist` 键＝`cpu.physOf(pc)` 的 24 位物理址（`toString(16)` 丢前导零，打印形像 log）。计数分支先 `return`，不进 `siteArrivals`／`w4a5Total`。举证与算术见 `p5b154_pinfail_semantics.md` §1。
2. **「census 与 pinfail 双通道」作废**：九个名册站到达 log `{8ca6,91c1,91d5,92c5,edf2,f0da,f0fa,f34c,f437}` 与八个别名站 onEnd log `{be21,be24,be29,bea5,beb2,c4b3,5390,f9e0}` 交集＝空 ⇒ 这条钩通道结构上接不到别名写。上表 C 列的零命中只由 census（`bus.write` 全量）单通道承重，结论不变，举证强度按单通道记。
3. **字段改名并换尺度**：件里 `perBand.*.pinfailHit`（拿别名站起始 log 比 `bankHist` 物理址键）→ `hookFalseArrivalLogHit`（别名站 `ph+指令长` 的 log ∈ pinfail 键 log 集）；`pinfailLogsAcrossBands` → `pinfailArrivalLogsAcrossBands`。两个计数今天都是 0 ⇒ 八站归属表逐格不变，`p5b152_alias_attr.json` 重生后只有这两处键名与值格式变化。
4. **新增一条间接腿**：log `$8ca6`／`$91d5` 上被观测到的退休全部来自 bank2（`beq`@ph$08ca4 八带 6817 次；`sta $0325,X`@ph$091d2 advL4 30 次），对应名册站 ph$18ca3／ph$191d2 九带真到达为 0 ⇒ bank2 的 `$8000` 窗确在被映射执行，但执行的不是本表五站的候选写指令。
