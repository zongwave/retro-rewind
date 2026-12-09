# b114 静态批产料（2026-12-05，b114 子任务；不改仓库/不 commit）
**结论预览：55 窗 · 55 块 · 1212 账本字节 · 562 条(ins)（全部单块窗 K=1）；与已划账（含 b113 全部 60 窗）三重零重叠；三重证据逐窗机器复验（生成器 /tmp/v60/b114/gen_material.js 任一证据不过即 throw）。**

## 0. 输入与口径
- 欠账快照：`workshop/translated/static_audit.json`（cold 1258 + data 324 = 1582 块，快照未对账本去重；本产料自行去重+对账本去重后候选 572 块，cold/data 同 phys 重复 = 0）。
- 热图 **30hist 全基线**（无 b113 的"附加/未定稿"分档——sweep L00/L04/L06/L08 与武器带、hm_advance 全部转正为基线）：`/tmp/v60/hm_*.bin` 19 个（含 hm_advance.bin）+ `/tmp/v60/sweep/hm_*.bin` 11 个，共 30 个，全部 1MB/131072 bin；候选窗须 30/30 bin 窗内逐字节全 0。
- 去重基准：`/tmp/v60/b114/claims.js`（b113 版原样：直接解析 `workshop/tools/equivalence-debt.txt` 全部 STATIC-DATA 行——**b113 新增 60 行自动吸收**，claimBmp 由 b113 批时的 24925B 增至 **26105B**，gen 内逐字节复点断言；proven span 42825B/901 例程不变）+ 勿入区（$FCE1 自旋窗、bank6 $8739/$8759 后乱析区、TBL-7E7A 复议区 [7e40,7ec0)）+ b110/b113 剔除维持（b2 $56xx-$59xx 操作码族、b93f 永久否决、1d8fb、10f53、微岛 ecff/e9e/1d9d/31d4、b107 高熵存疑 d930/1ed/d0b6/17cb2 双解全避）。gen 对每窗另做勿入区显式二次断言。
- 入口扫描三重通道（同 b113/b110 口径，全部按 8K-bank 语义把 JSR/JMP 目标解析成 phys）：
  ①JSR($20)/JMP($4C) abs 同 bank 解析 3151 站点 + far 桥 `A9 v 48 A9 v 48` 3 处双落点 + 复位/NMI/IRQ 向量 + JMPI 跳表（同 8K bank、偶对齐、连续≥3 对、字对≥$8000 且同窗类）583 runs/3698 落点全展开；
  ②JSR/JMP 字节扫全平面逻辑址（等价 tools/xrefs.js）→ 同 8K-bank 解析后窗内 **0**；**跨 bank 同逻辑址命中判镜像巧合不计入口，但汇总：21 窗共 135 次**（明细见 §3）；
  ③每窗字节 claim/proven/b113 已划位图断言（gen 内 throw-on-hit）。
- **窗型口径**：b113 批后 mine.js（GAP=24 同 8K-bank 聚类）clean ≥2 块窗仅 48 个，其中 20 个的块已在 b113 已划窗块清单内（重复计账，拒）、12 个为 b113 §4 点名拒（2cf/138/352/601/6363/63cc/cd3d/1b049/14ae6/1dc90 死码/f32e 贴边/1b074），其余为 <4B 微岛——**本批 55 窗全部为单块窗（K=1）**，块清单即块本体、窗跨度=块字节，hist/入口/claim 断言天然覆盖全跨度。TAG 一律取 phys 全址（win 逻辑址跨 bank 有碰撞，见 §3）。
- phys→log（硬约束，gen 内同式）：ph≥$1C000→log=ph−$10000；否则偶 8K bank→$8000+(ph&$1FFF)、奇→$A000+(ph&$1FFF)（等价 0x8000+(ph%0x4000)）。

## 1. 逐窗（体例抄 equivalence-debt.txt STATIC-DATA；phys 均为快照块 phys，win$=该 phys 逻辑址）

<!-- 本文件由 /tmp/v60/b114/gen_material.js 生成；每窗三重证据均在生成时独立复算，任一失败即 throw -->
### W1 STATIC-DATA TBL-05C5 R5-LOWENT phys$5c5 win$85c5 32B 1块
- 块清单: phys$5c5 32B/13条
- ledger 锚点: `grep -En '"phys": ?"\$(5c5)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 11 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `0e 5d 3c 4d 6d 39 85 85 85 00 ff ff ff 39 5d 85 85 85 85 85 85 85 85 85 85 92 5d 5d 4b 4c 5d 4e`
  survey: phys$5c5 @$85C5 [L85C5] 0E 5D 3C ASL $3C5D ⎪ phys$5c8 @$85C8 [E85C8] 4D 6D 39 EOR $396D ⎪ phys$5cb @$85CB [E85CB] 85 85 STA $85
- 归类: R5-LOWENT —— `85`×13 游程 + `39 5d / 4b 4c 5d 4e` 字母（bank0；与同 bank 1d1a、bank1 2cff 同字母互证，b113 TBL-66BA 低熵字母表族）

### W2 STATIC-DATA FILL-07C4 R1-FILL phys$7c4 win$87c4 8B 1块
- 块清单: phys$7c4 8B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(7c4)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `6d 8b 00 c8 6d 6d 6c 00`
  survey: phys$7c4 @$87C4 [L87C4] 6D 8B 00 ADC $008B ⎪ phys$7c7 @$87C7 [E87C7] C8 INY ⎪ phys$7c8 @$87C8 [E87C8] 6D 6D 6C ADC $6C6D
- 归类: R1-FILL —— `6d … 6d 6d 6c 00` 母题（6d 游程+6c 00 界，bank0；bank1 37d9/3809 同母题跨 bank 互证）

### W3 STATIC-DATA TBL-1783 R5-LOWENT phys$1783 win$9783 12B 1块
- 块清单: phys$1783 12B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(1783)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `05 05 0f 07 0f 0f 07 aa aa 55 33 00`
  survey: phys$1783 @$9783 [L9783] 05 05 ORA $05 ⎪ phys$1785 @$9785 [E9785] 0F 07 0F SLO $0F07 ⎪ phys$1788 @$9788 [E9788] 0F 07 AA SLO $AA07
- 归类: R5-LOWENT —— `05 05 0f 07 0f 0f 07` 位掩码 + `aa aa 55 33` 像素字母（b113 TBL-27EA aa/55/ff 同字母表，bank0）

### W4 STATIC-DATA FILL-1D1A R1-FILL phys$1d1a win$9d1a 12B 1块
- 块清单: phys$1d1a 12B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(1d1a)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `8e 1c 7b 7b 7b 7b 1c 39 85 85 85 00`
  survey: phys$1d1a @$9D1A [L9D1A] 8E 1C 7B STX $7B1C ⎪ phys$1d1d @$9D1D [E9D1D] 7B 7B 7B RRA $7B7B,y ⎪ phys$1d20 @$9D20 [E9D20] 1C 39 85 NOP $8539,x
- 归类: R1-FILL —— `7b`×4 游程 + `1c` 界 + `85`×3（bank0 $9d1a；与 5c5 同 bank 同字母、与 bank1 2cff 的 7b/85 字母跨 bank 互证）

### W5 STATIC-DATA TBL-21A8 R2-PERIODIC phys$21a8 win$a1a8 11B 1块
- 块清单: phys$21a8 11B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(21a8)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `06 07 06 07 06 07 06 16 29 2a 22`
  survey: phys$21a8 @$A1A8 [LA1A8] 06 07 ASL $07 ⎪ phys$21aa @$A1AA [EA1AA] 06 07 ASL $07 ⎪ phys$21ac @$A1AC [EA1AC] 06 07 ASL $07
- 归类: R2-PERIODIC —— `06 07`×3 交替游程 + `16 29 2a 22` 尾（bank1；b113 TBL-601E `72 73` 交替同构）

### W6 STATIC-DATA FILL-2CE6 R1-FILL phys$2ce6 win$ace6 19B 1块
- 块清单: phys$2ce6 19B/9条
- ledger 锚点: `grep -En '"phys": ?"\$(2ce6)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `05 05 05 05 05 05 05 05 05 05 05 05 05 05 05 05 20 00 17`
  survey: phys$2ce6 @$ACE6 [LACE6] 05 05 ORA $05 ⎪ phys$2ce8 @$ACE8 [EACE8] 05 05 ORA $05 ⎪ phys$2cea @$ACEA [EACEA] 05 05 ORA $05
- 归类: R1-FILL —— `05`×16 游程 + `20 00 17` 尾（bank1；b113 TBL-665D `05` 字母+FILL-0E8D `55`×10 同构）

### W7 STATIC-DATA TBL-2CFF R2-PERIODIC phys$2cff win$acff 46B 1块
- 块清单: phys$2cff 46B/20条
- ledger 锚点: `grep -En '"phys": ?"\$(2cff)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 2 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `ce ce 87 a8 85 5d 85 be be be be be bf ff ff ff ff ff ff ff ff 4a ff 4a ff 4a ff 4a ff 4a ff 4a ff 4a ff 4a ff  4a ff ff ff ff ff 40 30 00`
  survey: phys$2cff @$ACFF [LACFF] CE CE 87 DEC $87CE ⎪ phys$2d00 @$AD00 [EAD00] CE 87 A8 DEC $A887 ⎪ phys$2d02 @$AD02 [EAD02] A8 TAY
- 归类: R2-PERIODIC —— `ff`×9 + `4a ff`×9 周期交替 + `be be be be be bf` 头 + `85 5d 85`（bank1 $acff；5c5/1d1a 同字母；b110 勘正的 2cf 指针区在 bank0，与本窗无关）

### W8 STATIC-DATA FILL-2FBE R1-FILL phys$2fbe win$afbe 23B 1块
- 块清单: phys$2fbe 23B/12条
- ledger 锚点: `grep -En '"phys": ?"\$(2fbe)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 41 37 42 42`
  survey: phys$2fbe @$AFBE [LAFBE] 41 41 EOR ($41,x) ⎪ phys$2fc0 @$AFC0 [EAFC0] 41 41 EOR ($41,x) ⎪ phys$2fc2 @$AFC2 [EAFC2] 41 41 EOR ($41,x)
- 归类: R1-FILL —— `41`×20 游程 + `37 42 42` 界（bank1；b113 TBL-16003/17225 `41×3 42` 同字母表）

### W9 STATIC-DATA FILL-37D9 R1-FILL phys$37d9 win$b7d9 20B 1块
- 块清单: phys$37d9 20B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(37d9)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `6d 6d 6d 6d 6d 6d 6d 6d 6d 6d 6c 00 0e 0f 6d 9e 66 9e 6b 5b`
  survey: phys$37d9 @$B7D9 [LB7D9] 6D 6D 6D ADC $6D6D ⎪ phys$37dc @$B7DC [EB7DC] 6D 6D 6D ADC $6D6D ⎪ phys$37df @$B7DF [EB7DF] 6D 6D 6D ADC $6D6D
- 归类: R1-FILL —— `6d`×10 游程 + `6c 00 0e 0f` 界 + `6d 9e 66 9e` 掩码尾（bank1；3809/7c4 同母题互证）

### W10 STATIC-DATA FILL-3809 R1-FILL phys$3809 win$b809 9B 1块
- 块清单: phys$3809 9B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(3809)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `6d 6d 6d 6d 6d 6d 6c 00 cf`
  survey: phys$3809 @$B809 [LB809] 6D 6D 6D ADC $6D6D ⎪ phys$380c @$B80C [EB80C] 6D 6D 6D ADC $6D6D ⎪ phys$380f @$B80F [EB80F] 6C 00 CF JMPI $CF00
- 归类: R1-FILL —— `6d`×6 + `6c 00` 界 + `cf`（bank1 $b809；37d9 同带同母题、7c4 跨 bank 互证）

### W11 STATIC-DATA FILL-3F28 R1-FILL phys$3f28 win$bf28 35B 1块
- 块清单: phys$3f28 35B/13条
- ledger 锚点: `grep -En '"phys": ?"\$(3f28)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `ce 49 ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff 48 ce ce c4 00`
  survey: phys$3f28 @$BF28 [LBF28] CE 49 FF DEC $FF49 ⎪ phys$3f2b @$BF2B [EBF2B] FF FF FF ISB $FFFF,y ⎪ phys$3f2e @$BF2E [EBF2E] FF FF FF ISB $FFFF,y
- 归类: R1-FILL —— `ce 49` 头 + `ff`×28 填充游程 + `48` 界 + `ce ce c4 00` 尾（bank1；b113 FILL-762C 00×15 同族填充）

### W12 STATIC-DATA TBL-41EF TBL phys$41ef win$81ef 15B 1块
- 块清单: phys$41ef 15B/8条
- ledger 锚点: `grep -En '"phys": ?"\$(41ef)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `0a 82 00 b2 b3 82 c2 c3 92 a0 a1 e0 e1 f0 f1`
  survey: phys$41ef @$81EF [L81EF] 0A ASL a ⎪ phys$41f0 @$81F0 [E81F0] 82 00 NOP #$00 ⎪ phys$41f2 @$81F2 [E81F2] B2 B3 NOP #$B3
- 归类: TBL —— tile 邻 id 对流 `b2 b3|c2 c3|a0 a1|e0 e1|f0 f1` + `0a 82 00` 头（bank2；445f/532e/5365/ec70 同族互证）

### W13 STATIC-DATA TBL-445F TBL phys$445f win$845f 15B 1块
- 块清单: phys$445f 15B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(445f)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `6e 84 00 95 96 82 a2 91 92 a0 a1 a5 a6 f0 f1`
  survey: phys$445f @$845F [L845F] 6E 84 00 ROR $0084 ⎪ phys$4462 @$8462 [E8462] 95 96 STA $96,x ⎪ phys$4464 @$8464 [E8464] 82 A2 NOP #$A2
- 归类: TBL —— tile 邻 id 对流 `95 96|91 92|a0 a1|a5 a6|f0 f1` + `6e 84 00` 头（bank2；41ef 同头结构互证）

### W14 STATIC-DATA TBL-4C13 R2-PERIODIC phys$4c13 win$8c13 11B 1块
- 块清单: phys$4c13 11B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(4c13)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `05 ff 05 07 05 0f 05 17 05 02 02`
  survey: phys$4c13 @$8C13 [L8C13] 05 FF ORA $FF ⎪ phys$4c15 @$8C15 [E8C15] 05 07 ORA $07 ⎪ phys$4c17 @$8C17 [E8C17] 05 0F ORA $0F
- 归类: R2-PERIODIC —— `05 {ff 07 0f 17}` 定值对 +8(mod256) 递增 ramp + `05 02 02` 尾（bank2；b113 TBL-665D `55/05` 位掩码字母）

### W15 STATIC-DATA TBL-500A TBL phys$500a win$900a 25B 1块
- 块清单: phys$500a 25B/13条
- ledger 锚点: `grep -En '"phys": ?"\$(500a)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `81 82 83 91 84 93 a4 94 85 b6 86 b4 b2 95 c6 96 c1 c2 a5 d4 d1 d2 d5 02 02`
  survey: phys$500a @$900A [L900A] 81 82 STA ($82,x) ⎪ phys$500c @$900C [E900C] 83 91 SAX ($91,x) ⎪ phys$500e @$900E [E900E] 84 93 STY $93
- 归类: TBL —— tile id 流高位 nibble 8→9→a→b→c→d 渐进 `81 82 83 91 84 93 a4 94 … d4 d1 d2 d5`+`02 02`（bank2；b105 TBL-27A6/b113 TBL-65D8 tile id 族）

### W16 STATIC-DATA TBL-5040 R2-PERIODIC phys$5040 win$9040 12B 1块
- 块清单: phys$5040 12B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(5040)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `09 24 f8 1c 00 1c 08 1c 10 1c f0 14`
  survey: phys$5040 @$9040 [L9040] 09 24 ORA #$24 ⎪ phys$5042 @$9042 [E9042] F8 SED ⎪ phys$5043 @$9043 [E9043] 1C 00 1C NOP $1C00,x
- 归类: R2-PERIODIC —— `1c {00 08 10}` 定值+8 递增组 + `09 24 f8` 头 `f0 14` 尾（bank2；4c13 同 ramp 结构互证）

### W17 STATIC-DATA TBL-532E TBL phys$532e win$932e 12B 1块
- 块清单: phys$532e 12B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(532e)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `cc 9f dc cf 9e ce df de de ef ee ee`
  survey: phys$532e @$932E [L932E] CC 9F DC CPY $DC9F ⎪ phys$5330 @$9330 [E9330] DC CF 9E NOP $9ECF,x ⎪ phys$5331 @$9331 [E9331] CF 9E CE DCP $CE9E
- 归类: TBL —— tile 对流 `cc 9f|dc cf|9e ce|df de|ef ee`（bank2；5365/53d3 同带互证）

### W18 STATIC-DATA TBL-5365 TBL phys$5365 win$9365 21B 1块
- 块清单: phys$5365 21B/9条
- ledger 锚点: `grep -En '"phys": ?"\$(5365)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `6a 93 84 93 00 cc 8f ae dc 9f ce 9e cc de df dc ee ef 42 02 02`
  survey: phys$5365 @$9365 [L9365] 6A ROR a ⎪ phys$5366 @$9366 [E9366] 93 84 SAX ($84),y ⎪ phys$5368 @$9368 [E9368] 93 00 SAX ($00),y
- 归类: TBL —— `6a 93 84 93 00` 头 + tile 对流 `cc 8f|ae dc|9f ce|9e cc|de df|dc ee|ef`（bank2；532e/53d3 同族）

### W19 STATIC-DATA TBL-53D3 TBL phys$53d3 win$93d3 14B 1块
- 块清单: phys$53d3 14B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(53d3)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `d8 93 e8 93 00 9d cc dc cc 9e be dc ab 02`
  survey: phys$53d3 @$93D3 [L93D3] D8 CLD ⎪ phys$53d4 @$93D4 [E93D4] 93 E8 SAX ($E8),y ⎪ phys$53d6 @$93D6 [E93D6] 93 00 SAX ($00),y
- 归类: TBL —— `d8 93 e8 93 00` 头 + tile 对流 `9d cc|dc cc|9e be|dc ab`（bank2；532e/5365 互证）

### W20 STATIC-DATA TBL-6129 TBL phys$6129 win$a129 26B 1块
- 块清单: phys$6129 26B/11条
- ledger 锚点: `grep -En '"phys": ?"\$(6129)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `49 48 49 58 58 6f ce 38 39 e8 3a cf cf cf cf cf cf cf cf cf cf 93 00 97 98 00`
  survey: phys$6129 @$A129 [LA129] 49 48 EOR #$48 ⎪ phys$612b @$A12B [EA12B] 49 58 EOR #$58 ⎪ phys$612d @$A12D [EA12D] 58 CLI
- 归类: TBL —— `49 48 49 58 58 6f ce` 头 + `38 39 e8 3a`（38/39/3a 夹 e8 递增） + `cf`×10 空tile闭包 + `93 00 97 98 00`（bank3；b105 TBL-6384/b113 TBL-69A5 同结构，`49 58 58` 与 7ece 互证）

### W21 STATIC-DATA TBL-621C TBL phys$621c win$a21c 22B 1块
- 块清单: phys$621c 22B/8条
- ledger 锚点: `grep -En '"phys": ?"\$(621c)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 14 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `ce ce ce ce ce ce ce ce ce ce 8e 8f 9c ce 23 ff ff ff ff 1e 09 00`
  survey: phys$621c @$A21C [LA21C] CE CE CE DEC $CECE ⎪ phys$621f @$A21F [EA21F] CE CE CE DEC $CECE ⎪ phys$6222 @$A222 [EA222] CE CE CE DEC $CECE
- 归类: TBL —— `ce`×10 空tile游程 + `8e 8f 9c ce 23` + `ff`×4 + `1e 09 00`（bank3；b113 TBL-3783/60D6 空tile族）

### W22 STATIC-DATA FILL-641D R1-FILL phys$641d win$a41d 10B 1块
- 块清单: phys$641d 10B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(641d)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `cd cd cd cd cd cd cd 11 12 00`
  survey: phys$641d @$A41D [LA41D] CD CD CD CMP $CDCD ⎪ phys$6420 @$A420 [EA420] CD CD CD CMP $CDCD ⎪ phys$6423 @$A423 [EA423] CD 11 12 CMP $1211
- 归类: R1-FILL —— `cd`×7 空tile变体游程 + `11 12` tile 对（bank3；ce/cf/cd 空tile游程族新字母）

### W23 STATIC-DATA TBL-6BBA TBL phys$6bba win$abba 13B 1块
- 块清单: phys$6bba 13B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(6bba)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `91 b1 b2 ce cf 90 91 92 00 ce cf 00 00`
  survey: phys$6bba @$ABBA [LABBA] 91 B1 STA ($B1),y ⎪ phys$6bbc @$ABBC [EABBC] B2 CE NOP #$CE ⎪ phys$6bbe @$ABBE [EABBE] CF 90 91 DCP $9190
- 归类: TBL —— `91|b1 b2|ce cf|90 91 92|00|ce cf|00 00` 递增组+空tile对（bank3；b113 TBL-6629 `11 12 13` 递增组/TBL-67F6 tile 组同族）

### W24 STATIC-DATA TBL-6C61 TBL phys$6c61 win$ac61 22B 1块
- 块清单: phys$6c61 22B/12条
- ledger 锚点: `grep -En '"phys": ?"\$(6c61)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `c8 c8 a4 40 41 42 11 12 24 25 26 12 11 12 a1 a0 82 cf cf cf 83 00`
  survey: phys$6c61 @$AC61 [LAC61] C8 INY ⎪ phys$6c62 @$AC62 [EAC62] C8 INY ⎪ phys$6c63 @$AC63 [EAC63] A4 40 LDY $40
- 归类: TBL —— `c8 c8` 头 + `a4 40 41 42` + `24 25 26 12 11 12` + `a1 a0` + `82|cf×3|83 00` 闭包（bank3；b113 TBL-601E/65D8/6060 三族字节级互证）

### W25 STATIC-DATA TBL-765C R5-LOWENT phys$765c win$b65c 16B 1块
- 块清单: phys$765c 16B/9条
- ledger 锚点: `grep -En '"phys": ?"\$(765c)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `65 55 aa aa 99 aa 00 55 06 55 5a 5a 59 5a 00 00`
  survey: phys$765c @$B65C [LB65C] 65 55 ADC $55 ⎪ phys$765e @$B65E [EB65E] AA TAX ⎪ phys$765f @$B65F [EB65F] AA TAX
- 归类: R5-LOWENT —— `65 55 aa aa 99 aa` 像素掩码 + `55 06 55` + `5a 5a 59 5a` 交替（bank3；b113 TBL-27EA aa/88/ff+FILL-0E8D 55 字母表）

### W26 STATIC-DATA TBL-7ECE R2-PERIODIC phys$7ece win$bece 10B 1块
- 块清单: phys$7ece 10B/8条
- ledger 锚点: `grep -En '"phys": ?"\$(7ece)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `48 58 58 49 58 58 58 49 58 00`
  survey: phys$7ece @$BECE [LBECE] 48 PHA ⎪ phys$7ecf @$BECF [EBECF] 58 CLI ⎪ phys$7ed0 @$BED0 [EBED0] 58 CLI
- 归类: R2-PERIODIC —— `48|58×3|49|58×3|49|58|00` 58 游程+48/49 分隔周期（bank3 $bece，TBL-7E7A 复议区[7e40,7ec0)界外；6129 头 `49 58 58 58 59` 互证）

### W27 STATIC-DATA FILL-A69D R1-FILL phys$a69d win$a69d 14B 1块
- 块清单: phys$a69d 14B/8条
- ledger 锚点: `grep -En '"phys": ?"\$(a69d)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `0a 0a 0a f3 f3 f3 f3 f3 f3 f3 f3 0f 0f 0f`
  survey: phys$a69d @$A69D [LA69D] 0A ASL a ⎪ phys$a69e @$A69E [EA69E] 0A ASL a ⎪ phys$a69f @$A69F [EA69F] 0A ASL a
- 归类: R1-FILL —— `0a`×3 + `f3`×8 + `0f`×3 三段游程（bank5；b113 TBL-5EC2 `0a 0a 0e` 掩码字母+FILL 游程族）

### W28 STATIC-DATA TBL-EC70 TBL phys$ec70 win$ac70 13B 1块
- 块清单: phys$ec70 13B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(ec70)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 9 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `81 80 91 90 82 a1 a0 92 e1 e0 f1 f0 40`
  survey: phys$ec70 @$AC70 [LAC70] 81 80 STA ($80,x) ⎪ phys$ec72 @$AC72 [EAC72] 91 90 STA ($90),y ⎪ phys$ec74 @$AC74 [EAC74] 82 A1 NOP #$A1
- 归类: TBL —— tile 邻 id 对降流 `81 80|91 90|82|a1 a0|92|e1 e0|f1 f0|40`（bank7；bank2 tile 对族 41ef/445f 跨 bank 互证）

### W29 STATIC-DATA REC-14E4D REC phys$14e4d win$8e4d 8B 1块
- 块清单: phys$14e4d 8B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(14e4d)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `69 c9 ac 80 09 6c 03 6c`
  survey: phys$14e4d @$8E4D [L8E4D] 69 C9 ADC #$C9 ⎪ phys$14e4f @$8E4F [E8E4F] AC 80 09 LDY $0980 ⎪ phys$14e52 @$8E52 [E8E52] 6C 03 6C JMPI $6C03
- 归类: REC —— `69 c9` token + `ac 80` $80xx 指针 + `09 6c 03 6c`（banka；b113 REC-14CE8 `ac 80 06` 同指针同族互证）

### W30 STATIC-DATA REC-14F60 REC phys$14f60 win$8f60 13B 1块
- 块清单: phys$14f60 13B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(14f60)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `56 4a 56 4a 92 80 06 52 03 46 46 06 52`
  survey: phys$14f60 @$8F60 [L8F60] 56 4A LSR $4A,x ⎪ phys$14f62 @$8F62 [E8F62] 56 4A LSR $4A,x ⎪ phys$14f64 @$8F64 [E8F64] 92 80 NOP #$80
- 归类: REC —— `56 4a`×2 周期对 + `92 80` 指针 + `06 52 03 46 46 06 52` token（banka；$80XX 指针+token 三元组族）

### W31 STATIC-DATA REC-15341 REC phys$15341 win$9341 15B 1块
- 块清单: phys$15341 15B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(15341)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `06 6c a9 80 18 69 06 c9 c9 0c 6b 06 6c 6c 6c`
  survey: phys$15341 @$9341 [L9341] 06 6C ASL $6C ⎪ phys$15343 @$9343 [E9343] A9 80 LDA #$80 ⎪ phys$15345 @$9345 [E9345] 18 CLC
- 归类: REC —— `06 6c a9 80|18 69 06 c9 c9|0c 6b 06 6c 6c 6c` $80a9 指针+token 流（banka；b113 §5-4 token 字母族）

### W32 STATIC-DATA REC-15365 REC phys$15365 win$9365 11B 1块
- 块清单: phys$15365 11B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(15365)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `c9 a8 80 68 64 68 69 6b 6c 6e 70`
  survey: phys$15365 @$9365 [L9365] C9 A8 CMP #$A8 ⎪ phys$15367 @$9367 [E9367] 80 68 NOP #$68 ⎪ phys$15369 @$9369 [E9369] 64 68 NOP $68
- 归类: REC —— `c9 a8 80` 指针 + `68 64 68 69 6b 6c 6e 70` +2 ramp（banka；b113 TBL-16195 递增 ramp 同族）

### W33 STATIC-DATA TBL-155D6 R2-PERIODIC phys$155d6 win$95d6 12B 1块
- 块清单: phys$155d6 12B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(155d6)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `ce 03 ce 95 41 41 42 41 41 4c 4c 83`
  survey: phys$155d6 @$95D6 [L95D6] CE 03 CE DEC $CE03 ⎪ phys$155d9 @$95D9 [E95D9] 95 41 STA $41,x ⎪ phys$155db @$95DB [E95DB] 41 42 EOR ($42,x)
- 归类: R2-PERIODIC —— `ce 03 ce` 头 + `41 41 42 41 41` 重复组 + `4c 4c 83` 闭包（banka；b113 TBL-16003/17225 `41×3 42` 母题跨窗互证）

### W34 STATIC-DATA TBL-15786 R2-PERIODIC phys$15786 win$9786 41B 1块
- 块清单: phys$15786 41B/20条
- ledger 锚点: `grep -En '"phys": ?"\$(15786)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `d1 02 98 d1 02 98 d1 02 98 48 48 4d 8f 80 4f 48 4d 4f 46 46 4b 8d 80 4d 46 4b 4d 48 48 4d 8f 80 4f 48 4d 4f 30  c9 06 d1 02`
  survey: phys$15786 @$9786 [L9786] D1 02 CMP ($02),y ⎪ phys$15788 @$9788 [E9788] 98 TYA ⎪ phys$15789 @$9789 [E9789] D1 02 CMP ($02),y
- 归类: R2-PERIODIC —— `d1 02 98`×3 重复母题 + `8f 80/8d 80` 指针 + `48 4d 4f 46 4b` token 流 + `30 c9 06 d1 02` 尾（母题复现起头）（banka；周期硬证据×3）

### W35 STATIC-DATA REC-157D6 REC phys$157d6 win$97d6 13B 1块
- 块清单: phys$157d6 13B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(157d6)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `06 4d 4d 52 94 80 54 4d 52 54 4c 4c 52`
  survey: phys$157d6 @$97D6 [L97D6] 06 4D ASL $4D ⎪ phys$157d8 @$97D8 [E97D8] 4D 52 94 EOR $9452 ⎪ phys$157db @$97DB [E97DB] 80 54 NOP #$54
- 归类: REC —— `06 4d 4d 52` + `94 80` 指针 + `54 4d 52 54 4c 4c 52` 字母流（banka；token 字母族）

### W36 STATIC-DATA TBL-15903 TBL phys$15903 win$9903 75B 1块
- 块清单: phys$15903 75B/38条
- ledger 锚点: `grep -En '"phys": ?"\$(15903)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 3 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `58 53 c9 c9 58 c9 58 c9 58 53 c9 06 c9 03 53 53 c9 58 53 c9 64 67 06 c9 09 69 03 6b 0c c9 06 6b c9 69 03 c9 67  06 c9 a6 80 66 62 03 56 c9 c9 56 56 56 c9 56 56 c9 c9 56 c9 58 58 c9 06 6b c9 69 03 c9 6e 06 c9 ac 80 12 6c 0`
  survey: phys$15903 @$9903 [L9903] 58 CLI ⎪ phys$15904 @$9904 [E9904] 53 C9 SRE ($C9),y ⎪ phys$15906 @$9906 [E9906] C9 58 CMP #$58
- 归类: TBL —— c9/06/03/0c token 流主体 + `58 53` 字母 + `64 67|69|6b|67` ramp + `a6 80` 指针（banka 75B，本批次大窗；b113 §5-4 $a0XX-$9FXX token 字母族主证据）

### W37 STATIC-DATA TBL-15DF5 TBL phys$15df5 win$9df5 12B 1块
- 块清单: phys$15df5 12B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(15df5)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 20 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `c9 41 41 0c 43 d1 0b 9e 0c 42 42 42`
  survey: phys$15df5 @$9DF5 [L9DF5] C9 41 CMP #$41 ⎪ phys$15df7 @$9DF7 [E9DF7] 41 0C EOR ($0C,x) ⎪ phys$15df9 @$9DF9 [E9DF9] 43 D1 SRE ($D1,x)
- 归类: TBL —— `c9 41 41|0c 43|d1 0b 9e|0c 42 42 42` 41/42 字母组+token（banka；TBL-155D6/16003 同字母互证）

### W38 STATIC-DATA REC-15F1A REC phys$15f1a win$9f1a 20B 1块
- 块清单: phys$15f1a 20B/9条
- ledger 锚点: `grep -En '"phys": ?"\$(15f1a)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `a2 80 06 62 61 18 c9 06 5f 03 c9 9f 80 06 5f 61 18 c9 06 62`
  survey: phys$15f1a @$9F1A [L9F1A] A2 80 LDX #$80 ⎪ phys$15f1c @$9F1C [E9F1C] 06 62 ASL $62 ⎪ phys$15f1e @$9F1E [E9F1E] 61 18 ADC ($18,x)
- 归类: REC —— `a2 80`/`9f 80` 双指针 + `06 62 61 18 c9 06 5f 03 c9` 与 `06 5f 61 18 c9 06 62` 平行记录（banka；`61 18 c9 06` 母题×2 周期证据）

### W39 STATIC-DATA TBL-15FAD TBL phys$15fad win$9fad 36B 1块
- 块清单: phys$15fad 36B/18条
- ledger 锚点: `grep -En '"phys": ?"\$(15fad)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 17 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `06 4f 4e c9 c9 c9 8c 80 4c 03 4e 51 52 55 58 5a 5b 5d 5b 5a 58 56 55 53 d0 74 9f 06 47 03 4c 4e 06 56 93 80`
  survey: phys$15fad @$9FAD [L9FAD] 06 4F ASL $4F ⎪ phys$15faf @$9FAF [E9FAF] 4E C9 C9 LSR $C9C9 ⎪ phys$15fb2 @$9FB2 [E9FB2] C9 8C CMP #$8C
- 归类: TBL —— `06 4f 4e c9 c9 c9` + `8c 80` 指针 + `4c 03 4e` + `51 52 55 58 5a 5b 5d 5b 5a 58 56 55 53` 升降波（banka；b113 TBL-16195 ramp 族+token 字母族）

### W40 STATIC-DATA REC-160E5 REC phys$160e5 win$a0e5 17B 1块
- 块清单: phys$160e5 17B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(160e5)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `c9 06 c9 54 c9 54 ce 03 e3 a0 0c 4f 4e 4d 4c 4b 4a`
  survey: phys$160e5 @$A0E5 [LA0E5] C9 06 CMP #$06 ⎪ phys$160e7 @$A0E7 [EA0E7] C9 54 CMP #$54 ⎪ phys$160e9 @$A0E9 [EA0E9] C9 54 CMP #$54
- 归类: REC —— `c9 06 c9 54 c9 54 ce 03` token + `e3 a0` 指针 + `0c 4f 4e 4d 4c 4b 4a` 降序游程（bankb；token 字母+降序 id 流）

### W41 STATIC-DATA REC-16144 REC phys$16144 win$a144 25B 1块
- 块清单: phys$16144 25B/13条
- ledger 锚点: `grep -En '"phys": ?"\$(16144)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 2 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `c9 12 48 06 8b 80 0c 4b 06 53 94 80 12 54 06 97 80 57 95 80 55 97 80 30 57`
  survey: phys$16144 @$A144 [LA144] C9 12 CMP #$12 ⎪ phys$16146 @$A146 [EA146] 48 PHA ⎪ phys$16147 @$A147 [EA147] 06 8B ASL $8B
- 归类: REC —— $80xx 指针组 `8b 80|94 80|97 80|95 80|97 80` + c9/06/0c/12 token 分隔（bankb；$80XX 指针三元组族）

### W42 STATIC-DATA REC-163BC REC phys$163bc win$a3bc 8B 1块
- 块清单: phys$163bc 8B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(163bc)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `18 c9 06 c9 62 03 61 62`
  survey: phys$163bc @$A3BC [LA3BC] 18 CLC ⎪ phys$163bd @$A3BD [EA3BD] C9 06 CMP #$06 ⎪ phys$163bf @$A3BF [EA3BF] C9 62 CMP #$62
- 归类: REC —— `18 c9 06 c9` + `62 03 61 62`（bankb；c9/18/06/03 字母表 8B 记录碎片）

### W43 STATIC-DATA REC-164F0 REC phys$164f0 win$a4f0 13B 1块
- 块清单: phys$164f0 13B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(164f0)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `58 03 5d 5f 62 64 5d 5f 06 59 03 5e 60`
  survey: phys$164f0 @$A4F0 [LA4F0] 58 CLI ⎪ phys$164f1 @$A4F1 [EA4F1] 03 5D SLO ($5D,x) ⎪ phys$164f3 @$A4F3 [EA4F3] 5F 62 64 SRE $6462,y
- 归类: REC —— `58 03|5d 5f 62 64|5d 5f|06|59 03|5e 60` +4 ramp+token（bankb；15365 同 ramp 族）

### W44 STATIC-DATA REC-165EF REC phys$165ef win$a5ef 26B 1块
- 块清单: phys$165ef 26B/13条
- ledger 锚点: `grep -En '"phys": ?"\$(165ef)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `06 67 69 ae 80 6e a9 80 69 0c 6b 6c 06 6b 03 64 66 67 69 12 6b 06 69 6b b0 80`
  survey: phys$165ef @$A5EF [LA5EF] 06 67 ASL $67 ⎪ phys$165f1 @$A5F1 [EA5F1] 69 AE ADC #$AE ⎪ phys$165f3 @$A5F3 [EA5F3] 80 6E NOP #$6E
- 归类: REC —— `06 67|69 ae 80|6e a9 80|69 0c 6b 6c|06 6b 03|64 66 67 69 12` 尾 `b0 80`——$80ae/$80a9/$80b0 指针+ramp（bankb；15FAD 升降波同族）

### W45 STATIC-DATA REC-167FF R2-PERIODIC phys$167ff win$a7ff 21B 1块
- 块清单: phys$167ff 21B/10条
- ledger 锚点: `grep -En '"phys": ?"\$(167ff)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `06 5f 09 60 5f 06 5d 09 5a 5d 06 5f 09 60 5f 06 5d 18 64 62 12`
  survey: phys$167ff @$A7FF [LA7FF] 06 5F ASL $5F ⎪ phys$16801 @$A801 [EA801] 09 60 ORA #$60 ⎪ phys$16803 @$A803 [EA803] 5F 06 5D SRE $5D06,y
- 归类: R2-PERIODIC —— `06 5f 09 60 5f|06 5d 09 5a 5d` 平行记录×2 + `06 5f 09 60 5f` 第三次复现 + `18 64 62 12` 尾（bankb；字面重复周期证据）

### W46 STATIC-DATA TBL-1689D TBL phys$1689d win$a89d 42B 1块
- 块清单: phys$1689d 42B/21条
- ledger 锚点: `grep -En '"phys": ?"\$(1689d)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 1 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `51 4b 51 4c 53 4c 53 4c 53 4c 53 4c 53 4c 53 4c 53 4a 51 48 4f 48 4f 48 4f 48 4f 47 4e 47 4e 47 4e 47 4e d2 30  da 13 c9 30 c9`
  survey: phys$1689d @$A89D [LA89D] 51 4B EOR ($4B),y ⎪ phys$1689f @$A89F [EA89F] 51 4C EOR ($4C),y ⎪ phys$168a1 @$A8A1 [EA8A1] 53 4C SRE ($4C),y
- 归类: TBL —— tile 渐变流 `51 4b→51 4c→53 4c×6→53 4a→51→(48 4f)×4→(47 4e)×4` + 尾 `d2 30 da 13 c9 30 c9`（bankb；161DE 升序 ramp 同族互证）

### W47 STATIC-DATA TBL-16935 TBL phys$16935 win$a935 27B 1块
- 块清单: phys$16935 27B/15条
- ledger 锚点: `grep -En '"phys": ?"\$(16935)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 2 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `56 54 55 56 4a 54 55 56 4a c9 c9 4a 4a 54 55 56 0c c9 c9 06 c9 03 56 54 d0 30 a9`
  survey: phys$16935 @$A935 [LA935] 56 54 LSR $54,x ⎪ phys$16936 @$A936 [EA936] 54 55 NOP $55,x ⎪ phys$16937 @$A937 [EA937] 55 56 EOR $56,x
- 归类: TBL —— `56 54 55 56 4a` 头 + `54 55 56 4a` 重复段（错位再现）+ c9 token + `0c/06/03` + `56 54 d0 30 a9` 尾（bankb；母题重复周期证据）

### W48 STATIC-DATA TBL-17135 TBL phys$17135 win$b135 82B 1块
- 块清单: phys$17135 82B/36条
- ledger 锚点: `grep -En '"phys": ?"\$(17135)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 23 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `4d c9 4f 18 c9 06 c9 4d c9 8d 80 4d 4b 24 4b 06 c9 4b 4b 4b c9 4b 4d 4d 4f 4f 4f 4f 4f 4d 4d 4f 4f 4f 4f 4f 4f  4d 4d 8b 80 4b 4b 4b 4b 4b 4b 4b 4b 4b 4b 4b 4b 4b 4d 52 51 d1 f8 b1 06 4f 4a 4d 4e 4f 4d 0c 52 d1 f8 b1 06 4`
  survey: phys$17135 @$B135 [LB135] 4D C9 4F EOR $4FC9 ⎪ phys$17138 @$B138 [EB138] 18 CLC ⎪ phys$17139 @$B139 [EB139] C9 06 CMP #$06
- 归类: TBL —— `4d c9 4f 18 c9 06 c9` 头 + `8d 80/8b 80` 指针 + `4b`×19/`4f`×19/`4d`×12 高频游程 + 尾 `12 51 06 52`（bankb 82B 本批最大窗；token 字母族 + b113 TBL-17225 uniq=2/29 高频游程同法论证）

### W49 STATIC-DATA REC-172A9 REC phys$172a9 win$b2a9 56B 1块
- 块清单: phys$172a9 56B/25条
- ledger 锚点: `grep -En '"phys": ?"\$(172a9)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 5 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `24 5b d3 d3 ff 00 bb b2 01 bb b2 02 bb b2 03 bb b2 ff d3 40 07 c4 b2 05 d8 b2 ff c4 6e 4e ca c1 ff 01 ce 04 c8  b2 c5 f6 02 ce 02 cf b2 cb d3 cd a6 8a c4 64 ca 4c 01 cb`
  survey: phys$172a9 @$B2A9 [LB2A9] 24 5B BIT $5B ⎪ phys$172ab @$B2AB [EB2AB] D3 D3 DCP ($D3),y ⎪ phys$172ad @$B2AD [EB2AD] FF 00 BB ISB $BB00,y
- 归类: REC —— `bb b2 01|bb b2 02|bb b2 03|bb b2 ff` 指针+偏移递增记录 + `c4 b2 05 d8 b2 ff`/`c8 b2` 指针组 + `ce 04 c8 b2`（bankb；指针低字节 b2 固定+偏移 +1 周期证据）

### W50 STATIC-DATA TBL-1992E R3-POINTER phys$1992e win$992e 22B 1块
- 块清单: phys$1992e 22B/9条
- ledger 锚点: `grep -En '"phys": ?"\$(1992e)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `99 7b 99 ad 99 bf 99 e9 99 f3 99 25 9a 37 9a 3d 9a 49 9a 4f 9a 57`
  survey: phys$1992e @$992E [L992E] 99 7B 99 STA $997B,y ⎪ phys$19931 @$9931 [E9931] AD 99 BF LDA $BF99 ⎪ phys$19934 @$9934 [E9934] 99 E9 99 STA $99E9,y
- 归类: R3-POINTER —— BE 指针两段升序流：段一 $997b→$99ad→$99bf→$99e9→$99f3，段二 $9925→$9a37→$9a3d→$9a49→$9a4f→$9a57（11 指针段内严格递增，值域 $99xx/$9aXX 窗类；bankc；同 bank 199AD 互证 + b113 TBL-C030/C28F 升序指针族同构）

### W51 STATIC-DATA TBL-199AD R3-POINTER phys$199ad win$99ad 77B 1块
- 块清单: phys$199ad 77B/30条
- ledger 锚点: `grep -En '"phys": ?"\$(199ad)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `94 9d 95 9d 97 9d b9 9d f3 9d f4 9d 0c 9e 24 9e 25 9e 26 9e 3f 9e 54 9e 58 9e 5a 9e 5c 9e 5e 9e 5f 9e 74 9e 83  9e 84 9e 8f 9e 94 9e cf 9e 0b 9f 0b 9f 0c 9f 1b 9f 1d 9f 1f 9f 21 9f 22 9f 2f 9f 30 9f 32 9f 33 9f 34 9f 4b 9`
  survey: phys$199ad @$99AD [L99AD] 94 9D STY $9D,x ⎪ phys$199af @$99AF [E99AF] 95 9D STA $9D,x ⎪ phys$199b1 @$99B1 [E99B1] 97 9D SAX $9D,y
- 归类: R3-POINTER —— LE 16 位指针非降流 38 指针（$9d94 起至 $9f57，逐对递增仅 1 处等值重复），值域全落 $9d00-$9fff 窗类，77B 含 1 尾字节（bankc；同 bank 1992E 双字节指针流 + b113 TBL-14AA6 16 位指针流同族互证）

### W52 STATIC-DATA REC-1A050 REC phys$1a050 win$a050 8B 1块
- 块清单: phys$1a050 8B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(1a050)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 17 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `09 46 06 01 08 20 09 3c`
  survey: phys$1a050 @$A050 [LA050] 09 46 ORA #$46 ⎪ phys$1a052 @$A052 [EA052] 06 01 ASL $01 ⎪ phys$1a054 @$A054 [EA054] 08 PHP
- 归类: REC —— `09 46 06 01|08 20 09 3c` —— 与 b113 REC-1A068 记录组逐字节平行（bankd $a0xx 脚本记录带；同族互证最强例）

### W53 STATIC-DATA REC-1A10D REC phys$1a10d win$a10d 10B 1块
- 块清单: phys$1a10d 10B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(1a10d)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `01 52 08 01 20 1d c4 03 70 00`
  survey: phys$1a10d @$A10D [LA10D] 01 52 ORA ($52,x) ⎪ phys$1a10f @$A10F [EA10F] 08 PHP ⎪ phys$1a110 @$A110 [EA110] 01 20 ORA ($20,x)
- 归类: REC —— `01 52 08 01 20 1d` + `c4 03 70 00` 母题尾（bankd；b113 REC-1A095 母题 `c4 03 70 00 30 01 03 13` 前 4B 逐字节同串）

### W54 STATIC-DATA FILL-1AD20 R1-FILL phys$1ad20 win$ad20 10B 1块
- 块清单: phys$1ad20 10B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(1ad20)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 0 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `c0 c0 c0 c0 c6 c6 fe 7c 00 00`
  survey: phys$1ad20 @$AD20 [LAD20] C0 C0 CPY #$C0 ⎪ phys$1ad22 @$AD22 [EAD22] C0 C0 CPY #$C0 ⎪ phys$1ad24 @$AD24 [EAD24] C6 C6 DEC $C6
- 归类: R1-FILL —— `c0`×4 游程 + `c6 c6 fe 7c` 移位掩码对 + `00 00` 界（bankd；b110 TBL-DD50/b113 FILL-1ADB2 掩码游程同族）

### W55 STATIC-DATA REC-1AEE4 REC phys$1aee4 win$aee4 14B 1块
- 块清单: phys$1aee4 14B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(1aee4)"' translated/static_audit.json`
- hist: 30/30 bin 窗内逐字节全 0（30 基线=/tmp/v60 19 个含 hm_advance + sweep 11 个，无一票否决例外）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核：跨 bank 同逻辑址镜像巧合命中 2 次（同 8K-bank 解析后窗内 0，不计入口））
- 字节: `ad 20 e3 af cd 20 ee af 0d 21 ff af 4d 21`
  survey: phys$1aee4 @$AEE4 [LAEE4] AD 20 E3 LDA $E320 ⎪ phys$1aee7 @$AEE7 [EAEE7] AF CD 20 LAX $20CD ⎪ phys$1aeea @$AEEA [EAEEA] EE AF 0D INC $0DAF
- 归类: REC —— 操作码位固定三元组 `ad 20 e3 af|cd 20 ee af|0d 21 ff af|4d 21`（三元组地址低字节 e3→ee→ff 递增、组组以 `af` 收尾；bankd；b113 REC-1AF22/1AF55 同族直接互证）

## 2. 合计
- **55 窗 / 55 块（全单块窗）/ ledger 字节合计 1212B / ins 合计 562 条**。
- 域分布：b0×4 b1×7 b2×8 b3×7 b5×1 b7×1 ba×11 bb×10 bc×2 bd×4。
- 归类分布：TBL×17、REC×15、R1-FILL×10、R2-PERIODIC×8、R5-LOWENT×3、R3-POINTER×2。（由表头/归类行实测统计）

## 3. 与已划账零重叠声明（生成器输出即证据）
- `node /tmp/v60/b114/claims.js` → claimBmp 26105B（已含 b113 全部 60 行）、proven 42825B（901 例程）。候选过滤与逐窗断言双重使用该位图。
- **与 b113 零重叠自证**（gen 逐窗 assert，55/55 通过，任一命中即 throw）：①块级——本批块与 b113 md 解析出的 174 块 phys 区间逐块零交；②**跨度级**——本批窗跨度与 b113 60 窗（按块清单推出的 min/max 外框）零交；③账本字节级——与 b113 174 块字节集（逐字节展开 1687B）零交。
- claimBmp/proven：每窗全跨度逐字节 claimBmp==0 且 prov==0（含勿入区/维持剔除区显式二次断言）。
- 热：每窗 30/30 bin 全 0（30 基线含 sweep L00/L04/L06/L08、武器带、hm_advance）。
- 镜像巧合汇总：21 窗有跨 bank 同逻辑址 JSR/JMP 字节型命中、合计 135 次；全部经站点自身 8K-bank 解析后不落本批窗（数据巧合字节对，非入口）。
- win 逻辑址碰撞：本批内部 9365:TBL-5365,REC-15365；与台账既有 win$ token REC-16144 win$a144；FILL-1AD20 win$ad20。跨 bank 同逻辑址=假阳只认 phys（b110 勘正口径）——本批 TAG 均已用 phys 全址。
- 每窗块与 static_audit.json 逐字对上（phys/bytes/ins 三元组 assert，55/55）；锚点 grep 见各窗行。

## 4. 未能入窗余量（供后续批）
- 原始 1582 块（cold 1258+data 324，cold∩data 同 phys=0）→ claim/proven 去重后候选 572 块；30 bin 全基线下 alive=572（heat>0 者为 0，无一票否决翻案——再证 b109/b113 "cold 主体=死码/数据岛/稀有事件"判断）。
- 成簇窗（同 bank GAP≤24、≥2块）106 个；clean（窗内 0-entry）48 窗/109块/262B/167条——**全部弃**（故本批全为单块窗，§0 窗型口径）：
  ①20 窗的块已在 b113 已划窗块清单内（§5-7 区间口径陷阱，claims 位图漏划散布尾块）：7636 1a0be 1a372 116d0 11ec7 e9e c03e 11271 114a3 114c2 11579 1165c 11685 116a7 11f71 12086 14aaa 15cb6 17074 1a241；
  ②12 窗 b113 §4 点名拒：1dc90(45B/23条，死码→§5-5)、f32e(JMPI 落点=窗尾+1 贴边)、2cf/1b074/14ae6/1b049(高熵/混熵存疑)、138/352/601/6363/63cc/cd3d(≤7B 微块或窗沿邻旧账)；
  ③16 窗 <4B 微岛（b110 微岛口径）：5e92 b671 cc63 d1bf e39a 10ba4 10ed0 112a5 11469 116ec 1210e 18665 19eef 19f07 1a158 1a228。
- 真·单块（不在任何 ≥2 块簇内）292：<4B×144（微岛）、4-7B×49、≥8B×99（取 43、弃 56）。弃件归类：**bank7 $a0xx-$b2xx 掩码ramp带**（e8ff 54B/ee74/f0ae/ee18/f1b0/f008/e7d3，log $a7d3-$b1b0，多带 1 个 JMPITBL@e000+xxx 落点——ramp 字节被跳表展开误触的高度嫌疑，连同 bank6 $9f9f 同形块 df9f(ent=2) 一起挂起，待证"落点=数据巧合"后整带专项，勿逐块开窗）；**高熵/码形弃件**（148f9 uniq16/16、d115 uniq13/13、cd7d/e572/17502 uniq=全长、17f4c/2a37/16562/17265/19fcc/e1ec/ff87/1bb8/5d1e 等 uniq≥半或含明显操作码序列，宁缺勿滥）；**其余 8-11B 散块**（4633/4794/c3c1/cad8/d5fa/dd02/14dc9/15c0b 等）字节量不足以论证图案，留待。
- **死码族移交**：1d88e/1d8c4/1d8e0/1dcaf/1dcc4（bank14 $d8xx-$dcxx，指令形态确凿；在 dirty 簇内本可像 §2 尾注那样拆单块，但显式不作数据窗）→ 并入 b113 §5-5 死岛通道（b100 $D9E2 先例），不入数据岛账。
- **线索登记**：6e0(37B，`21`x16/`22`x15 交替 run，uniq=6/37，ent=5) 与 20a4(30B，`c9`x30 单一字节，ent=8)——数据态极典型但窗内有 JMPI 展开落点，与 bank7 ramp 带同性质；待主会话对落点做巧合论证后一并处理。
- **161de(26B)** 曾入选表，被 gen 的 b113 块级断言拦下——实为 b113 W42 TBL-16195 的第 6 块（§5-7 根因实例，claims 区间 [16195,161dc) 未覆盖 161de-161f7）。
- 本批 55 窗构成：43 窗为真·单块；12 窗从 dirty 簇窗中拆出（15341/15365/15fad/1a10d/1aee4/2ce6/2cff/4c13/500a/532e/5c5/7c4）——簇的入口/落点全部落在兄弟块、不落本窗块跨度（gen 按窗真实跨度实测 0-entry）。

## 5. 结构性结论
1. **banka/bankb "$80XX 指针 + c9/06/03/0c/18 token" 字母族扩至 21 窗**（banka×11+bankb×10，其中 18 窗归类描述含 token 字母或 $80XX 指针特征；逻辑址覆盖 $8e4d-$b2a9；主证 15903 75B（c9×23）与 17135 82B（`4b`×19/`4f`×19/`4d`×12 三态高频））——与 b113 §5-4（TBL-16003/16195/17016/17225/176c1）及 b110 TBL-15452/16338/1658F 同字母表衔接成链。
2. **tile 族 12 窗**：bank2 邻 id 对流 41ef/445f/532e/5365/53d3（`b2 b3|c2 c3`、`cc 9f|dc cf` 型）+ 高位 nibble 8→d 渐进流 500a；bank3 空tile游程/递增组 6129/621c/641d/6bba/6c61（ce/cf/cd 空tile闭包）；bank7 降 id 对流 ec70（`81 80|91 90|…|f1 f0`，与 bank2 对流跨 bank 同族）；bankb 渐变流 1689d。与 b113 TBL-601E（21a8 交替同构）/TBL-65D8（500a 同族）/TBL-6060、60D6、3783、6629（621c/6bba 空tile与递增组）可字节级互证。
3. **bankc 双端指针流**：1992E（BE 11 指针两段升序，段内严格递增）+ 199AD（LE 16 位 38 指针非降，值域全落 $9d00-$9fff 窗类，仅 1 处等值重复，77B 含 1 尾字节）——方向/端序互补、互相指涉（1992E 段一第 2 指针值即 $99ad=199AD 窗首），建议主会话对 $9925-$9f57 带**级合并入账**。
4. **bankd 记录带与 b113 逐字节平行**：1a050 ↔ REC-1A068 记录组逐字节平行（本批最强互证例）、1a10d 尾母题 `c4 03 70 00` ↔ REC-1A095、1aee4 `ad 20 xx af|cd 20 xx af|0d 21 ff af` 三元组 ↔ REC-1AF22 同族（地址低字节 e3→ee→ff 递增）；1ad20 掩码游程 ↔ FILL-1ADB2——b113 §5-2 "舞台脚本池"论获独立增量证据。
5. **死码通道扩容**：1d88e/1d8c4/1d8e0/1dcaf/1dcc4 并入 b113 1dc90 的死岛通道（§4），维持"死码不入数据岛账"口径。
6. **bank7 掩码ramp带挂起**：$a7d3-$b1b0 带内块与 6e0/20a4 的 ent 均为 JMPI 展开落点嫌疑（ramp 字节恰成 $80xx 字对）；若主会话证实巧合，整带一次性处理，勿逐块开窗（开窗只会重复触发同一巧合判据）。
7. **勘正观察（重要，影响入账口径）**：窗头 `phys$X win$Y NB K块` 的 **NB 是块字节之和、不是块清单跨度**——b113 60/60 窗为多块窗，如 W42 `phys$16195 71B 6块`：71=12+2+3+24+4+26，真实跨度 99B，尾块 161de-161f7 落在 claims.js 的 [X,X+NB) 区间之外→逃过去重位图。这正是本批 "20 个 clean 簇窗 + 单块 161de" 共 21 处重复计账陷阱的根因（gen 块级断言全部拦下，见 §4）。建议主会话入账时窗区间一律按 `[min(phys), max(phys+bytes))` 或直接逐块登记，并复核 b113 已入账行的 claimBmp 是否需按真实跨度补齐。

## 6. 复核指引（主会话六路独立复核可用）
- 三重证据一键复跑：`cd /home/ft/wzong/workspace/src/games/doubledragon_js && node /tmp/v60/b114/claims.js && node /tmp/v60/b114/mine.js && node /tmp/v60/b114/dump.js && node /tmp/v60/b114/gen_material.js`——claims 打印 claimBmp/proven；gen 任一窗任一证据不过直接 throw 且不写 md，末行打印 窗/块/字节/条/镜像/碰撞 计数与 §4 复算（s8rej/cand 位图复点）。
- 第三方独立实现（只读交付 md/仓库/hm bin，零写入）：`python3 /tmp/v60/b114/verify_indep_b114.py`——从交付 md 反解析 55 窗，独立复验 ledger 三元组恒等、equivalence-debt STATIC-DATA 重叠（phys 区间+点引用+win-only 圈地）、idiom proven spans、b113 块清单、勿入区、窗间自交、win$=logOf(phys) 口径、30 bin 全跨度热。
- 逐窗 30-bin 手工抽验示例：`python3 -c "import numpy as np,glob; fs=sorted(glob.glob('/tmp/v60/hm_*.bin'))+sorted(glob.glob('/tmp/v60/sweep/hm_*.bin')); hs=[np.frombuffer(open(f,'rb').read(),dtype='<f8') for f in fs]; w=[0x199ad,0x199ad+77]; print(max(h[w[0]:w[1]].max() for h in hs), len(hs))"` → `0.0 30`（30 基线=19 个 /tmp/v60/hm_*.bin 含 hm_advance + 11 个 sweep，全部一票基线）。
- 入口复验：`node workshop/tools/xrefs.js <win$>` 给出**全平面逻辑址**命中，须按站点自身 8K-bank 解析成 phys 再判（b110 勘正口径）——本批 21 窗/135 次跨 bank 镜像巧合命中全部不落窗（各窗入口行已带本窗计数）；JMPI 跳表展开判据同 b113（同 8K bank、偶对齐、连续≥3 对、字对≥$8000 且同窗类）。
- TAG 口径：本批 5365(TBL) 与 15365(REC) 共享逻辑址 $9365，REC-16144/FILL-1AD20 与台账既有行 win$ token 重名（§3）——**TAG 一律 phys 全址、块清单为唯一入账依据**，win$ 仅作逻辑址参考不作唯一键。

