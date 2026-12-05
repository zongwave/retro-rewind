# b113 静态批产料（2026-12-05，b113 子任务；不改仓库/不 commit）
**结论预览：60 窗 · 174 块 · 1180 账本字节 · 607 条(ins)；与已划账零重叠；三重证据逐窗机器复验（生成器 gen_material.js 任一证据不过即 throw）。**

## 0. 输入与口径
- 欠账快照：`workshop/translated/static_audit.json`（cold 1258 + data 324 = 1582 块，快照未对账本去重：cold∩ledger=95、data∩ledger=320，本产料自行去重）。
- 热图 21hist（武器报告 §7 基线口径）：`/tmp/v60/hm_{b101_fz,b101_fzl20,b101_l20,b101_long,b101_scr,b95scr,bot10,bot6,bot9,bot_l5,bot_l5c,bot_l5g,pause,play1,play2,poke_init3,poke_init5,poke_lvl2}.bin` + `/tmp/v60/sweep/{hm_L01,hm_L03,hm_L07}.bin`。
  注：扫描中途 `/tmp/v60/sweep/hm_L00/L04/L06/L08.bin` 落盘（任务令"未定稿不要用"）——本产料仅在**拒方**（多一票否决）把它们与武器带 4 bin 作为附加 8 bin 参与热过滤，21hist 判定口径不变；**全部 60 窗在附加 bin 上亦全 0**，故是否采纳该 4 带不影响本批结论。
- 去重基准：`workshop/tools/equivalence-debt.txt` 全部 STATIC-DATA 行（phys$[1-6位hex]+win+NB 主行、win-only 行按全 bank 圈地、`块 0xNNNNN/斜杠串` 括注块引用、R* 短写、STR-F800/F720 带、b110 勘正手工项）+ idiom proven spans（901 例程）+ 勿入区（$FCE1 自旋窗、bank6 $8739/$8759 后乱析区、TBL-7E7A 复议区）+ b110 剔除维持（b2 $56xx-$59xx 操作码族、b93f 永久否决、1d8fb、10f53、微岛 ecff/e9e/1d9d/31d4、b107 高熵存疑 d930/1ed/d0b6/17cb2 取双解全避）。构建：`/tmp/v60/b113/claims.js`（claimBmp 24925B、proven 42825B）。
- 入口扫描三重通道（全部按 8K-bank 语义把 JSR/JMP 目标解析成 phys，b110 勘正口径）：
  ①`/tmp/v60/b113/mine.js`+`gen_material.js`：JSR($20)/JMP($4C) abs 同 bank 解析 + far 桥 `A9 v 48 A9 v 48` 双落点 + 复位/NMI/IRQ 向量 + **JMPI 跳表展开**（同 8K bank、偶对齐、连续≥3 对、字对≥$8000 且同窗类）——583 runs/3698 落点全展开；
  ②`workshop/tools/xrefs.js`（独立字节扫，全 bank 逻辑址）→ 命中经同 8K-bank 解析后窗内 **0**（他 bank 逻辑同址命中全部为镜像/数据巧合，按 b110 口径不记硬入口）；
  ③每窗块字节 claim/proven 位图断言（gen 内 throw-on-hit）。
- 定窗前全部经 `tools/survey.js` 目检反汇编形态（da65 误析流=SLO/ASL/BRK 垃圾即数据巧合佐证），非 tilescan heat=0 盲选。

## 1. 逐窗（体例抄 equivalence-debt.txt STATIC-DATA；phys 均为快照块 phys，win$=该 phys 逻辑址）

<!-- 本文件由 /tmp/v60/b113/gen_material.js 生成；每窗三重证据均在生成时独立复算，任一失败即 throw -->
### W1 STATIC-DATA TBL-00C2 R3-POINTER phys$c2 win$80c2 22B 2块
- 块清单: phys$c2 2B/1条；phys$d5 20B/8条
- ledger 锚点: `grep -En '"phys": ?"\$(c2|d5)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `50 9d 13 93 88 93 88 93 88 93 88 93 7f 94 cb 8a a4 8c a3 8c 16 8c a1 8c a0 8c 9f 8c 9e 8c 9d 8c e7 ab 4d 90 4d  90 4d`
  survey: phys$c2 @$80C2 [L80C2] 50 9D BVC ⎪ phys$c3 @$80C3 [E80C3] 9D 13 93 STA $9313,x ⎪ phys$c4 @$80C4 [E80C4] 13 93 SLO ($93),y
- 归类: R3-POINTER —— b0 16 位降序指针流 $8ca4→$8c9d(步-1，一处 $8c16 例外)+尾 `4d 90`×3（b110 TBL-008A/00FC 指针区同族续段）

### W2 STATIC-DATA FILL-0E8D R1-FILL phys$e8d win$8e8d 14B 3块
- 块清单: phys$e8d 11B/6条；phys$e9e 2B/1条；phys$ea0 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(e8d|e9e|ea0)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `55 55 55 55 55 55 55 55 55 55 00 41 50 50 50 40 51 10 00 00`
  survey: phys$e8d @$8E8D [L8E8D] 55 55 EOR $55,x ⎪ phys$e8f @$8E8F [E8E8F] 55 55 EOR $55,x ⎪ phys$e91 @$8E91 [E8E91] 55 55 EOR $55,x
- 归类: R1-FILL —— `55`×10 游程 + `41 50 50 50 40 51 10` tile 尾（bank0）

### W3 STATIC-DATA TBL-27EA R5-LOWENT phys$27ea win$a7ea 31B 2块
- 块清单: phys$27ea 26B/20条；phys$281a 5B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(27ea|281a)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `aa aa ff aa 88 aa aa aa aa aa ff aa 88 aa aa aa aa 2a 0c aa 88 aa aa aa aa 22 00 aa 88 aa aa aa aa 22 00 a0 a0  44 00 00 aa aa 11 00 00 04 00 00 0a 0a 01 00 00`
  survey: phys$27ea @$A7EA [LA7EA] AA TAX ⎪ phys$27eb @$A7EB [EA7EB] AA TAX ⎪ phys$27ec @$A7EC [EA7EC] FF AA 88 ISB $88AA,y
- 归类: R5-LOWENT —— aa/88/ff 像素掩码族（b110 TBL-66BA `55 dd ff bf` 同字母表）+ `2a|22 00` 分隔组（bank1）

### W4 STATIC-DATA TBL-3783 TBL phys$3783 win$b783 15B 2块
- 块清单: phys$3783 14B/5条；phys$37a2 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(3783|37a2)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `ce 48 ce ce ce ce ce 35 ce ce ce ce 10 11 11 13 10 11 11 11 13 00 90 ff ff 00 00 00 00 00 00 00`
  survey: phys$3783 @$B783 [LB783] CE 48 CE DEC $CE48 ⎪ phys$3786 @$B786 [EB786] CE CE CE DEC $CECE ⎪ phys$3789 @$B789 [EB789] CE 35 CE DEC $CE35
- 归类: TBL —— `ce`×6 空tile游程 + `10 11 11 13` tile 组 + `ff` 界（b105 TBL-27A6/6384 空tile族）

### W5 STATIC-DATA TBL-5EC2 TBL phys$5ec2 win$9ec2 13B 3块
- 块清单: phys$5ec2 2B/1条；phys$5ec4 2B/1条；phys$5eca 9B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(5ec2|5ec4|5eca)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `15 c0 f0 cc cf cf 0a 0a 0a 0e 33 fc ff ff f0 f0 f0`
  survey: phys$5ec2 @$9EC2 [L9EC2] 15 C0 ORA $C0,x ⎪ phys$5ec3 @$9EC3 [E9EC3] C0 F0 CPY #$F0 ⎪ phys$5ec4 @$9EC4 [L9EC4] F0 CC BEQ
- 归类: TBL —— `cc cf cf` 游程 + `0a 0a 0e 33 fc` 掩码斜坡 + ff/f0 闭包（b110 TBL-F3EE `ee 33 fc` 字母族）

### W6 STATIC-DATA TBL-601E TBL phys$601e win$a01e 10B 2块
- 块清单: phys$601e 3B/3条；phys$602a 7B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(601e|602a)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `88 88 00 91 72 73 72 73 72 73 72 0f a4 40 41 42 11 22 00`
  survey: phys$601e @$A01E [LA01E] 88 DEY ⎪ phys$601f @$A01F [EA01F] 88 DEY ⎪ phys$6020 @$A020 [EA020] 00 BRK
- 归类: TBL —— `72 73`×4 交替游程 + `a4 40 41 42` + `11 22` 对界（b110 FILL-5FF8 `11 22` 同对）

### W7 STATIC-DATA TBL-6060 TBL phys$6060 win$a060 64B 4块
- 块清单: phys$6060 51B/21条；phys$6068 1B/1条；phys$6090 2B/1条；phys$6093 10B/5条
- ledger 锚点: `grep -En '"phys": ?"\$(6060|6068|6090|6093)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `31 32 b1 82 cf cf cf 83 00 ab ac 7b 7c 7b 7c 7b 7c 7b 7c 7b 7c 7b 7c 99 9a 00 92 cf cf cf cf cf cf cf cf cf 93  31 32 31 32 31 32 b4 50 51 52 b4 50 51 52 b4 50 24 25 26 50 51 52 b0 b1`
  survey: phys$6060 @$A060 [LA060] 31 32 AND ($32),y ⎪ phys$6062 @$A062 [EA062] B1 82 LDA ($82),y ⎪ phys$6064 @$A064 [EA064] CF CF CF DCP $CFCF
- 归类: TBL —— `31 32` tile 头 + `cf`×3 空tile闭包 + `ce`×7 空tile游程（b110 TBL-68FC/TBL-6384 空tile族；外块 6060:51B 含 6068/6090/6093 三个 da65 子块起点，一并入账）

### W8 STATIC-DATA TBL-60D6 TBL phys$60d6 win$a0d6 12B 2块
- 块清单: phys$60d6 10B/4条；phys$60e3 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(60d6|60e3)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `91 ce ce ce ce ce ce ce 90 1e b0 b1 54 30 31`
  survey: phys$60d6 @$A0D6 [LA0D6] 91 CE STA ($CE),y ⎪ phys$60d8 @$A0D8 [EA0D8] CE CE CE DEC $CECE ⎪ phys$60db @$A0DB [EA0DB] CE CE CE DEC $CECE
- 归类: TBL —— `91` + `ce`×7 空tile游程 + `90 1e` + `b0 b1` + `54 30 31`（空tile族）

### W9 STATIC-DATA TBL-658F TBL phys$658f win$a58f 8B 2块
- 块清单: phys$658f 1B/1条；phys$6597 7B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(658f|6597)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 c7 c8 c7 c8 c8 a4 40 31 32 31 32 91 60 60`
  survey: phys$658f @$A58F [LA58F] 00 BRK ⎪ phys$6597 @$A597 [LA597] 31 32 AND ($32),y ⎪ phys$6599 @$A599 [EA599] 31 32 AND ($32),y
- 归类: TBL —— `c7 c8 c7 c8 c8` 交替 + `31 32 31 32` 递增组 + `91 60 60`（69a5 邻区同族）

### W10 STATIC-DATA TBL-65D8 TBL phys$65d8 win$a5d8 18B 2块
- 块清单: phys$65d8 14B/7条；phys$65dd 4B/2条
- ledger 锚点: `grep -En '"phys": ?"\$(65d8|65dd)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `21 22 44 10 24 25 26 10 11 12 a0 a1 b0 b1`
  survey: phys$65d8 @$A5D8 [LA5D8] 21 22 AND ($22,x) ⎪ phys$65da @$A5DA [EA5DA] 44 10 NOP $10 ⎪ phys$65dc @$A5DC [EA5DC] 24 25 BIT $25
- 归类: TBL —— tile id 流 `21 22 44 10 24 25 26 10 11`（b105 TBL-27A6 10/11/13/14 同族）

### W11 STATIC-DATA TBL-6629 TBL phys$6629 win$a629 6B 2块
- 块清单: phys$6629 2B/1条；phys$662d 4B/2条
- ledger 锚点: `grep -En '"phys": ?"\$(6629|662d)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `11 12 13 3d 3e 10 11 22`
  survey: phys$6629 @$A629 [LA629] 11 12 ORA ($12),y ⎪ phys$662b @$A62B [EA62B] 13 3D SLO ($3D),y ⎪ phys$662d @$A62D [LA62D] 3E 10 11 ROL $1110,x
- 归类: TBL —— `11 12 13` 递增 + `3d 3e` 对 + `10 11 22`（tile 递增组）

### W12 STATIC-DATA TBL-665D TBL phys$665d win$a65d 8B 3块
- 块清单: phys$665d 2B/1条；phys$665f 1B/1条；phys$6666 5B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(665d|665f|6666)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `50 00 00 10 04 40 50 55 55 05 05 01 00 00`
  survey: phys$665d @$A65D [LA65D] 50 00 BVC ⎪ phys$665f @$A65F [LA65F] 00 BRK ⎪ phys$6666 @$A666 [LA666] 05 05 ORA $05
- 归类: TBL —— 位掩码流 `55 55 05 05 01`（b110 TBL-35B6 `55/05` 同字母表）+ `50` 填充

### W13 STATIC-DATA TBL-67F6 TBL phys$67f6 win$a7f6 6B 2块
- 块清单: phys$67f6 4B/2条；phys$67fa 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(67f6|67fa)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `26 32 31 32 b0 b1`
  survey: phys$67f6 @$A7F6 [LA7F6] 26 32 ROL $32 ⎪ phys$67f8 @$A7F8 [EA7F8] 31 32 AND ($32),y ⎪ phys$67fa @$A7FA [LA7FA] B0 B1 BCS
- 归类: TBL —— tile 组 `26|32 31 32|b0 b1` 递增（3783/6090 同族）

### W14 STATIC-DATA TBL-69A5 TBL phys$69a5 win$a9a5 19B 3块
- 块清单: phys$69a5 1B/1条；phys$69a8 3B/2条；phys$69bf 15B/6条
- ledger 锚点: `grep -En '"phys": ?"\$(69a5|69a8|69bf)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 86 a0 a1 a4 40 41 42 a4 40 41 42 a4 40 41 42 11 22 00 c7 c8 c7 c8 c8 a4 40 99 9a 00 92 cf cf cf cf cf cf cf  cf cf 93 00`
  survey: phys$69a5 @$A9A5 [LA9A5] 00 BRK ⎪ phys$69a8 @$A9A8 [LA9A8] A1 A4 LDA ($A4,x) ⎪ phys$69aa @$A9AA [EA9AA] 40 RTI
- 归类: TBL —— `a4 40 41 42`×3 重复记录 + `c7 c8` 对 + `92`+`cf`×9+`93` 空tile闭包（b105 TBL-6384 同结构）

### W15 STATIC-DATA FILL-7287 R1-FILL phys$7287 win$b287 4B 2块
- 块清单: phys$7287 2B/1条；phys$728c 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(7287|728c)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `10 03 04 10 10 10 10`
  survey: phys$7287 @$B287 [LB287] 10 03 BPL ⎪ phys$7289 @$B289 [EB289] 04 10 NOP $10 ⎪ phys$728b @$B28B [EB28B] 10 10 BPL
- 归类: R1-FILL —— `10`×4 游程 + `03 04` 界（b110 FILL-7294 邻区同族）

### W16 STATIC-DATA TBL-7387 R2-PERIODIC phys$7387 win$b387 5B 2块
- 块清单: phys$7387 4B/2条；phys$7393 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(7387|7393)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `bc bd 00 00 00 4c 4d 00 00 00 bc bd 00`
  survey: phys$7387 @$B387 [LB387] BC BD 00 LDY $00BD,x ⎪ phys$738a @$B38A [EB38A] 00 BRK ⎪ phys$7393 @$B393 [LB393] 00 BRK
- 归类: R2-PERIODIC —— `bc bd|00×3|4c 4d|00×3|bc bd` 交替记录（uniq=5/13）

### W17 STATIC-DATA FILL-762C R1-FILL phys$762c win$b62c 9B 8块
- 块清单: phys$762c 1B/1条；phys$762e 1B/1条；phys$7630 1B/1条；phys$7632 1B/1条；phys$7636 1B/1条；phys$7638 1B/1条；phys$763a 1B/1条；phys$763c 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(762c|762e|7630|7632|7636|7638|763a|763c)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 50 50 50`
  survey: phys$762c @$B62C [LB62C] 00 BRK ⎪ phys$762e @$B62E [LB62E] 00 BRK ⎪ phys$7630 @$B630 [LB630] 00 BRK
- 归类: R1-FILL —— `00`×15 填充 + `50`×3（da65 误析成 8 段 BRK 碎块即此游程）

### W18 STATIC-DATA TBL-7725 TBL phys$7725 win$b725 12B 3块
- 块清单: phys$7725 2B/1条；phys$7728 9B/5条；phys$772f 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(7725|7728|772f)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `30 90 7c 58 59 58 00 45 4a 4b 00 00`
  survey: phys$7725 @$B725 [LB725] 30 90 BMI ⎪ phys$7727 @$B727 [EB727] 7C 58 59 NOP $5958,x ⎪ phys$7728 @$B728 [LB728] 58 CLI
- 归类: TBL —— tile 递增组 `58 59 58|45 4a 4b` + `7c`/`30 90` 头

### W19 STATIC-DATA TBL-C030 R3-POINTER phys$c030 win$8030 7B 3块
- 块清单: phys$c030 1B/1条；phys$c03e 5B/3条；phys$c045 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(c030|c03e|c045)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 00 00 00 00 00 38 80 19 bf 29 bf 3a bf 48 bf 59 bf 00 00 00 00`
  survey: phys$c030 @$8030 [L8030] 00 BRK ⎪ phys$c03e @$803E [L803E] 48 PHA ⎪ phys$c03f @$803F [E803F] BF 59 BF LAX $BF59,x
- 归类: R3-POINTER —— BE 指针单调递增流 $bf19→$bf29→$bf3a→$bf48→$bf59 + 00×4 界（bank6）

### W20 STATIC-DATA TBL-C0B5 TBL phys$c0b5 win$80b5 73B 2块
- 块清单: phys$c0b5 46B/23条；phys$c0c8 27B/15条
- ledger 锚点: `grep -En '"phys": ?"\$(c0b5|c0c8)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `ac b8 aa 56 ac 3f ac 13 a9 34 a9 51 a9 75 a9 90 ab cd ab b8 aa e9 aa 26 ab a1 a9 de a9 cd ab 74 aa 8b aa e9 ac  67 ac a1 ac aa ac 00 00 00`
  survey: phys$c0b5 @$80B5 [L80B5] AC B8 AA LDY $AAB8 ⎪ phys$c0b8 @$80B8 [E80B8] 56 AC LSR $AC,x ⎪ phys$c0ba @$80BA [E80BA] 3F AC 13 RLA $13AC,y
- 归类: TBL —— a9/ab/ac/aa 双字节 token 流（`a9 34 a9 51 a9 75 a9 90` 递增尾）+ 00×3 闭包（b110 TBL-15452 token 族）

### W21 STATIC-DATA TBL-C28F R3-POINTER phys$c28f win$828f 14B 2块
- 块清单: phys$c28f 12B/5条；phys$c29a 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(c28f|c29a)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `8c 22 8d 97 8e eb 8e fb 8e c6 90 10 91`
  survey: phys$c28f @$828F [L828F] 8C 22 8D STY $8D22 ⎪ phys$c292 @$8292 [E8292] 97 8E SAX $8E,y ⎪ phys$c294 @$8294 [E8294] EB 8E ISB #$8E
- 归类: R3-POINTER —— BE 指针流 $8c22/$8d97/$8eeb/$8efb/$8ec6/$9010/$91xx（b110 TBL-CE85 尾部 `8e c7/8e af/8e d3` 同 bank 同族互证）

### W22 STATIC-DATA TBL-F06A TBL phys$f06a win$b06a 11B 3块
- 块清单: phys$f06a 2B/1条；phys$f06c 2B/1条；phys$f070 7B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(f06a|f06c|f070)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `b0 71 b0 88 b0 00 cc 80 81 c0 c1 d0 d1`
  survey: phys$f06a @$B06A [LB06A] B0 71 BCS ⎪ phys$f06c @$B06C [LB06C] B0 88 BCS ⎪ phys$f06e @$B06E [EB06E] B0 00 BCS
- 归类: TBL —— `b0`×3 头 + `cc 80` + `80 81|c0 c1|d0 d1` tile 递增对（bank7）

### W23 STATIC-DATA REC-10D92 R5-LOWENT phys$10d92 win$8d92 15B 2块
- 块清单: phys$10d92 11B/6条；phys$10dab 4B/2条
- ledger 锚点: `grep -En '"phys": ?"\$(10d92|10dab)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `0d 7f 03 58 01 02 0a 7f ff 00 00 00 00 06 09 00 00 00 00 06 88 03 d0 01 02 0d 7f 03 52`
  survey: phys$10d92 @$8D92 [L8D92] 0D 7F 03 ORA $037F ⎪ phys$10d95 @$8D95 [E8D95] 58 CLI ⎪ phys$10d96 @$8D96 [E8D96] 01 02 ORA ($02,x)
- 归类: R5-LOWENT —— bank8 $7f 记录带：`0d 7f 03 58 01 02|0a 7f ff|…|88 03 d0 01 02|0d 7f 03 52` 记录碎片

### W24 STATIC-DATA REC-10F1A R5-LOWENT phys$10f1a win$8f1a 7B 3块
- 块清单: phys$10f1a 2B/1条；phys$10f1c 1B/1条；phys$10f26 4B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(10f1a|10f1c|10f26)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `50 00 00 02 7f 03 f8 03 00 02 7f 03 08 01 00 02`
  survey: phys$10f1a @$8F1A [L8F1A] 50 00 BVC ⎪ phys$10f1c @$8F1C [L8F1C] 00 BRK ⎪ phys$10f26 @$8F26 [L8F26] 08 PHP
- 归类: R5-LOWENT —— `02 7f 03 f8 03|02 7f 03 08 01` 平行记录（bank8 $7f 记录带）

### W25 STATIC-DATA REC-11265 R5-LOWENT phys$11265 win$9265 3B 3块
- 块清单: phys$11265 1B/1条；phys$11271 1B/1条；phys$1127e 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11265|11271|1127e)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 00 7f 00 46 00 00 00 7f 00 70 00 00 00 7f 03 08 00 00 00 7f ff 00 70 00 00`
  survey: phys$11265 @$9265 [L9265] 00 BRK ⎪ phys$11271 @$9271 [L9271] 00 BRK ⎪ phys$1127e @$927E [L927E] 00 BRK
- 归类: R5-LOWENT —— 记录带碎片：`…7f 00 46 / …7f 00 70 / …7f 03 08 / …7f ff 00 70` 四段平行（全窗可见）

### W26 STATIC-DATA REC-11496 R5-LOWENT phys$11496 win$9496 3B 3块
- 块清单: phys$11496 1B/1条；phys$114a3 1B/1条；phys$114a9 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11496|114a3|114a9)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 09 8b 03 f8 02 02 0a 7f ff 00 70 00 00 0a 7f 00 70 00 00`
  survey: phys$11496 @$9496 [L9496] 00 BRK ⎪ phys$114a3 @$94A3 [L94A3] 00 BRK ⎪ phys$114a9 @$94A9 [L94A9] 00 BRK
- 归类: R5-LOWENT —— `0a 7f ff 00 70|0a 7f 00 70` 记录对（bank8 $7f 记录带）

### W27 STATIC-DATA REC-114BC R5-LOWENT phys$114bc win$94bc 3B 3块
- 块清单: phys$114bc 1B/1条；phys$114c2 1B/1条；phys$114c9 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(114bc|114c2|114c9)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 0a 7f 00 70 00 00 0a 7f ff 00 70 00 00`
  survey: phys$114bc @$94BC [L94BC] 00 BRK ⎪ phys$114c2 @$94C2 [L94C2] 00 BRK ⎪ phys$114c9 @$94C9 [L94C9] 00 BRK
- 归类: R5-LOWENT —— `0a 7f 00 70 00 00|0a 7f ff 00 70` 记录对（同上）

### W28 STATIC-DATA REC-11566 R5-LOWENT phys$11566 win$9566 12B 4块
- 块清单: phys$11566 1B/1条；phys$11570 9B/4条；phys$11579 1B/1条；phys$11585 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11566|11570|11579|11585)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 10 7f 00 68 00 00 10 7f 03 c0 01 01 0b 7f ff 00 70 00 00 11 7f 00 68 00 00 11 7f 00 70 00 00`
  survey: phys$11566 @$9566 [L9566] 00 BRK ⎪ phys$11570 @$9570 [L9570] C0 01 CPY #$01 ⎪ phys$11572 @$9572 [E9572] 01 0B ORA ($0B,x)
- 归类: R5-LOWENT —— 四段记录 `10 7f 00 68|10 7f 03 c0 01 01|11 7f 00 68|11 7f 00 70`（+`0b 7f ff` 中插）

### W29 STATIC-DATA REC-115E8 R5-LOWENT phys$115e8 win$95e8 6B 3块
- 块清单: phys$115e8 2B/1条；phys$115eb 3B/1条；phys$115ee 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(115e8|115eb|115ee)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `d0 01 01 0d 7f ff 00`
  survey: phys$115e8 @$95E8 [L95E8] D0 01 BNE ⎪ phys$115ea @$95EA [E95EA] 01 0D ORA ($0D,x) ⎪ phys$115eb @$95EB [L95EB] 0D 7F FF ORA $FF7F
- 归类: R5-LOWENT —— `01 0d 7f ff 00` 记录尾 + `d0 01 01` 前导值

### W30 STATIC-DATA REC-11656 R5-LOWENT phys$11656 win$9656 3B 3块
- 块清单: phys$11656 1B/1条；phys$1165c 1B/1条；phys$1166c 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11656|1165c|1166c)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 19 7f 00 70 00 00 19 7f 03 5c 04 02 1f 7f 03 30 04 02 1e 7f ff 00`
  survey: phys$11656 @$9656 [L9656] 00 BRK ⎪ phys$1165c @$965C [L965C] 00 BRK ⎪ phys$1166c @$966C [L966C] 00 BRK
- 归类: R5-LOWENT —— `19 7f 00 70|19 7f 03 5c 04 02|1f 7f 03 30 04 02|1e 7f ff 00` 记录组

### W31 STATIC-DATA REC-11675 R5-LOWENT phys$11675 win$9675 3B 3块
- 块清单: phys$11675 1B/1条；phys$11685 1B/1条；phys$11688 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11675|11685|11688)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 1a 7f 03 d8 04 02 0a 7f 03 70 04 02 1f 7f ff 00 70 00 00`
  survey: phys$11675 @$9675 [L9675] 00 BRK ⎪ phys$11685 @$9685 [L9685] 00 BRK ⎪ phys$11688 @$9688 [L9688] 00 BRK
- 归类: R5-LOWENT —— `1a 7f 03 d8 04 02|0a 7f 03 70 04 02|1f 7f ff 00 70` 记录组

### W32 STATIC-DATA REC-116A1 R5-LOWENT phys$116a1 win$96a1 3B 3块
- 块清单: phys$116a1 1B/1条；phys$116a7 1B/1条；phys$116ba 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(116a1|116a7|116ba)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 1c 7f 00 70 00 00 1c 7f 03 80 04 02 1b 7f 03 60 04 02 19 7f ff 00 70 00 00`
  survey: phys$116a1 @$96A1 [L96A1] 00 BRK ⎪ phys$116a7 @$96A7 [L96A7] 00 BRK ⎪ phys$116ba @$96BA [L96BA] 00 BRK
- 归类: R5-LOWENT —— `1c 7f 00 70|1c 7f 03 80 04 02|1b 7f 03 60 04 02|19 7f ff 00 70` 记录组

### W33 STATIC-DATA REC-116CA R5-LOWENT phys$116ca win$96ca 5B 4块
- 块清单: phys$116ca 2B/1条；phys$116d0 1B/1条；phys$116d3 1B/1条；phys$116d9 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(116ca|116d0|116d3|116d9)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `50 04 02 19 7f ff 00 70 00 00 1e 7f 00 70 00 00`
  survey: phys$116ca @$96CA [L96CA] 50 04 BVC ⎪ phys$116cc @$96CC [E96CC] 02 KIL ⎪ phys$116d0 @$96D0 [L96D0] 00 BRK
- 归类: R5-LOWENT —— `19 7f ff 00 70|1e 7f 00 70` 记录对 + `50 04 02` 头

### W34 STATIC-DATA REC-11EAE R5-LOWENT phys$11eae win$9eae 13B 4块
- 块清单: phys$11eae 6B/3条；phys$11ec7 5B/2条；phys$11ecc 1B/1条；phys$11ed2 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11eae|11ec7|11ecc|11ed2)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `01 04 7f 03 60 00 01 01 7f ff 00 00 00 00 0d 7f 00 00 00 00 0d 7f 03 70 00 01 02 7f 03 60 00 03 01 7f ff 00 00`
  survey: phys$11eae @$9EAE [L9EAE] 01 04 ORA ($04,x) ⎪ phys$11eb0 @$9EB0 [E9EB0] 7F 03 60 RRA $6003,x ⎪ phys$11eb3 @$9EB3 [E9EB3] 00 BRK
- 归类: R5-LOWENT —— `01 04 7f 03 60|01 01 7f ff|0d 7f 00×2|01 02 7f 03 60|03 01 7f ff` 记录组

### W35 STATIC-DATA REC-11F64 R5-LOWENT phys$11f64 win$9f64 3B 3块
- 块清单: phys$11f64 1B/1条；phys$11f71 1B/1条；phys$11f88 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(11f64|11f71|11f88)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 00 0d 00 00 00 02 03 7f ff 00 30 00 00 00 0e 00 00 00 02 03 7f ff 02 00 01 00 00 7f 00 00 00 02 03 7f ff 00`
  survey: phys$11f64 @$9F64 [L9F64] 00 BRK ⎪ phys$11f71 @$9F71 [L9F71] 00 BRK ⎪ phys$11f88 @$9F88 [L9F88] 00 BRK
- 归类: R5-LOWENT —— `02 03 7f ff 00 30`×2 重复记录 + `7f 00 00 00 02 03 7f ff` 尾

### W36 STATIC-DATA REC-12073 R5-LOWENT phys$12073 win$a073 3B 3块
- 块清单: phys$12073 1B/1条；phys$12086 1B/1条；phys$12091 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(12073|12086|12091)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 00 7f 00 30 00 02 01 8f 03 f8 02 00 00 7f ff 00 30 00 00 01 0f 00 10 00 02 03 7f 00 30 00`
  survey: phys$12073 @$A073 [LA073] 00 BRK ⎪ phys$12086 @$A086 [LA086] 00 BRK ⎪ phys$12091 @$A091 [LA091] 00 BRK
- 归类: R5-LOWENT —— 记录带续段(bank9)：`7f 00 30 / 8f 03 f8 02 / 7f ff 00 30 / 02 03 7f 00 30` 碎片

### W37 STATIC-DATA REC-14AA6 R3-POINTER phys$14aa6 win$8aa6 3B 3块
- 块清单: phys$14aa6 1B/1条；phys$14aaa 1B/1条；phys$14ab2 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(14aa6|14aaa|14ab2)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 00 f0 08 00 00 b0 08 00 00 70 08 00`
  survey: phys$14aa6 @$8AA6 [L8AA6] 00 BRK ⎪ phys$14aaa @$8AAA [L8AAA] 00 BRK ⎪ phys$14ab2 @$8AB2 [L8AB2] 00 BRK
- 归类: R3-POINTER —— 16 位对流 $08f0/$08b0/$0870 等步 -0x40（b110 TBL-14AB6/14AD6 `08f0→08b0→0870→0830` 同族互证）

### W38 STATIC-DATA REC-14CE8 REC phys$14ce8 win$8ce8 18B 2块
- 块清单: phys$14ce8 16B/7条；phys$14d04 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(14ce8|14d04)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `6e 71 c9 b3 80 18 73 09 6b 03 ac 80 06 6c 6e 65 69 6c a7 80 67 6b 6e ac 80 0c 6c 6c 09 6e`
  survey: phys$14ce8 @$8CE8 [L8CE8] 6E 71 C9 ROR $C971 ⎪ phys$14ceb @$8CEB [E8CEB] B3 80 LAX ($80),y ⎪ phys$14ced @$8CED [E8CED] 18 CLC
- 归类: REC —— token 流 `b3 80 18|ac 80 06|a7 80|ac 80 0c` 三元组 + $80XX 指针（159a2/15c98 同族互证）

### W39 STATIC-DATA REC-159A2 REC phys$159a2 win$99a2 19B 2块
- 块清单: phys$159a2 11B/4条；phys$159ad 8B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(159a2|159ad)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `66 5b 5f 62 66 0c 6b 09 6e 03 6e 06 c9 ac 80 12 6c 06 ae`
  survey: phys$159a2 @$99A2 [L99A2] 66 5B ROR $5B ⎪ phys$159a4 @$99A4 [E99A4] 5F 62 66 SRE $6662,y ⎪ phys$159a7 @$99A7 [E99A7] 0C 6B 09 NOP $096B
- 归类: REC —— `66 5b 5f 62` 字母表 + `c9 ac 80 12 6c 06 ae` $80XX 指针 token 族

### W40 STATIC-DATA REC-15C98 REC phys$15c98 win$9c98 14B 5块
- 块清单: phys$15c98 2B/1条；phys$15c9a 6B/2条；phys$15ca4 3B/1条；phys$15cb6 2B/1条；phys$15cc1 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(15c98|15c9a|15ca4|15cb6|15cc1)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `69 06 ac 80 12 6c 06 a9 80 0c 69 06 6c af 80 18 6f cd 7a 8b dc 12 70 06 ae 80 0c 6e 06 73 b0 80 24 70 0c c9 d0  2f 9c d3 d8 00`
  survey: phys$15c98 @$9C98 [L9C98] 69 06 ADC #$06 ⎪ phys$15c9a @$9C9A [L9C9A] AC 80 12 LDY $1280 ⎪ phys$15c9d @$9C9D [E9C9D] 6C 06 A9 JMPI $A906
- 归类: REC —— `69 06|6c 06|af 80 18|6f cd 7a…|ae 80 0c|b0 80 24` 三元组记录 + $80XX BE 指针组

### W41 STATIC-DATA TBL-16003 TBL phys$16003 win$a003 12B 2块
- 块清单: phys$16003 9B/4条；phys$16017 3B/2条
- ledger 锚点: `grep -En '"phys": ?"\$(16003|16017)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `c9 06 41 c9 41 c9 4c 4c d0 f0 9f 0c 43 06 42 41 41 41 4c 41 41 41 42`
  survey: phys$16003 @$A003 [LA003] C9 06 CMP #$06 ⎪ phys$16005 @$A005 [EA005] 41 C9 EOR ($C9,x) ⎪ phys$16007 @$A007 [EA007] 41 C9 EOR ($C9,x)
- 归类: TBL —— bb token 流 `c9 06|c9 41|4c 4c|d0 f0` + `41×3 42` 组（b110 TBL-16338 同字母表 c9/06/41）

### W42 STATIC-DATA TBL-16195 TBL phys$16195 win$a195 71B 6块
- 块清单: phys$16195 12B/5条；phys$161b4 2B/1条；phys$161b6 3B/2条；phys$161c4 24B/9条；phys$161d0 4B/2条；phys$161de 26B/12条
- ledger 锚点: `grep -En '"phys": ?"\$(16195|161b4|161b6|161c4|161d0|161de)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `5d 57 5a 5d 60 5d 63 60 5d 5a 5d 60 5a 5d 57 5a 54 5d 5a 5d 60 63 66 63 66 69 66 69 ce 08 90 a1 03 56 5b 60 56  5d 5b 5f 5b 56 5b 5d 60 5d 5b 56 5d 5e 60 65 5e 60 59 5d 59 54 59 5d 59 5d 60 5d 59 5d 56 5b 5d 56 60 5f 5b 5`
  survey: phys$16195 @$A195 [LA195] 5D 57 5A EOR $5A57,x ⎪ phys$16198 @$A198 [EA198] 5D 60 5D EOR $5D60,x ⎪ phys$1619b @$A19B [EA19B] 63 60 RRA ($60,x)
- 归类: TBL —— tile 递增游程流 `5b 5d 56|5d 5b 60|59 5d 56` 组 + `93`×21 高频游程（bankb $a1xx）

### W43 STATIC-DATA TBL-17016 R2-PERIODIC phys$17016 win$b016 81B 3块
- 块清单: phys$17016 70B/32条；phys$17074 5B/3条；phys$1708b 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(17016|17074|1708b)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `5d c9 5e 18 c9 06 c9 5d c9 9d 80 5d 5b 24 5b 06 c9 5b 5b 5b c9 5b 5b 5d 5e c9 0c c9 06 c9 5d c9 5e 18 c9 06 c9  5d c9 9d 80 5d 5e 24 5e 06 c9 5e 5e 5e 5e 60 67 65 d1 e9 b0 06 c9 56 59 5a 5b 59 0c 5e d1 e9 b0 18 c9 06 67 1`
- 归类: R2-PERIODIC —— 母题重复 `5d c9 5e 18 c9 06`×2 + `65 5e 63 5e 62` 字母游程（b110 TBL-16338 母题族）

### W44 STATIC-DATA TBL-17225 R2-PERIODIC phys$17225 win$b225 29B 2块
- 块清单: phys$17225 14B/7条；phys$17233 15B/8条
- ledger 锚点: `grep -En '"phys": ?"\$(17225|17233)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `41 41 41 42 41 41 41 42 41 41 41 42 41 41 41 42 41 41 41 42 41 41 41 42 41 41 41 42 42`
  survey: phys$17225 @$B225 [LB225] 41 41 EOR ($41,x) ⎪ phys$17227 @$B227 [EB227] 41 42 EOR ($42,x) ⎪ phys$17229 @$B229 [EB229] 41 41 EOR ($41,x)
- 归类: R2-PERIODIC —— uniq=2/29：`41×3 42` 周期组×7（像素行图案）

### W45 STATIC-DATA REC-176C1 REC phys$176c1 win$b6c1 69B 2块
- 块清单: phys$176c1 12B/6条；phys$176cd 57B/28条
- ledger 锚点: `grep -En '"phys": ?"\$(176c1|176cd)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `ca 01 d4 9c 07 cb d3 40 07 cd b6 ff c4 3c 4a ca 01 c1 01 c5 0f 01 c1 01 c5 0f 01 c1 ff c5 fa 01 cf 06 dc b6 cb  01 4a c4 3c ce 08 d0 b6 cb d3 40 04 f5 b6 ff cd a6 8a c4 7f c0 43 d4 8c ca 04 d4 84 07 cb d3 40`
  survey: phys$176c1 @$B6C1 [LB6C1] CA DEX ⎪ phys$176c2 @$B6C2 [EB6C2] 01 D4 ORA ($D4,x) ⎪ phys$176c4 @$B6C4 [EB6C4] 9C 07 CB STY $CB07,x
- 归类: REC —— 指令/记录流：`07 cb d3 40`、`c1 01 c5 0f` 母题重复 + `ff` 界（周期硬证据）

### W46 STATIC-DATA REC-19EB4 REC phys$19eb4 win$9eb4 4B 3块
- 块清单: phys$19eb4 2B/1条；phys$19eb6 1B/1条；phys$19ecc 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(19eb4|19eb6|19ecc)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `b0 00 00 0f e0 14 07 02 96 03 50 00 80 00 00 0f 60 07 02 90 03 50 00 b0 00`
  survey: phys$19eb4 @$9EB4 [L9EB4] B0 00 BCS ⎪ phys$19eb6 @$9EB6 [L9EB6] 00 BRK ⎪ phys$19ecc @$9ECC [L9ECC] 00 BRK
- 归类: REC —— 双平行记录 `b0 00 00 0f e0 14 07 02 96 03 50 00` / `80 00 00 0f 60 07 02 90 03 50 00`（bankc）

### W47 STATIC-DATA REC-19CEC REC phys$19cec win$9cec 14B 2块
- 块清单: phys$19cec 2B/1条；phys$19cee 12B/7条
- ledger 锚点: `grep -En '"phys": ?"\$(19cec|19cee)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `f0 00 08 4e 02 02 e0 17 07 07 78 01 00 00`
  survey: phys$19cec @$9CEC [L9CEC] F0 00 BEQ ⎪ phys$19cee @$9CEE [L9CEE] 08 PHP ⎪ phys$19cef @$9CEF [E9CEF] 4E 02 02 LSR $0202
- 归类: REC —— `f0 00` 头 + `08 4e 02 02|e0 17 07 07|78 01` 三元组记录

### W48 STATIC-DATA REC-19F5E REC phys$19f5e win$9f5e 9B 2块
- 块清单: phys$19f5e 2B/1条；phys$19f60 7B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(19f5e|19f60)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `f0 00 05 42 03 01 20 01 70`
  survey: phys$19f5e @$9F5E [L9F5E] F0 00 BEQ ⎪ phys$19f60 @$9F60 [L9F60] 05 42 ORA $42 ⎪ phys$19f62 @$9F62 [E9F62] 03 01 SLO ($01,x)
- 归类: REC —— `f0 00` 头 + `05 42 03 01 20 01 70` 三元组记录（19cec 同族互证）

### W49 STATIC-DATA REC-1A018 REC phys$1a018 win$a018 12B 2块
- 块清单: phys$1a018 10B/6条；phys$1a024 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(1a018|1a024)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `09 64 03 04 08 a0 16 09 49 02 70 00 10 01`
  survey: phys$1a018 @$A018 [LA018] 09 64 ORA #$64 ⎪ phys$1a01a @$A01A [EA01A] 03 04 SLO ($04,x) ⎪ phys$1a01c @$A01C [EA01C] 08 PHP
- 归类: REC —— bankd $a0xx 记录带：`09 64 03 04|08 a0 16|09 49 02 70 00 10 01`

### W50 STATIC-DATA REC-1A068 REC phys$1a068 win$a068 13B 3块
- 块清单: phys$1a068 8B/4条；phys$1a073 2B/1条；phys$1a080 3B/2条
- ledger 锚点: `grep -En '"phys": ?"\$(1a068|1a073|1a080)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `09 46 06 01 08 20 09 3c 02 70 00 10 01 00 27 01 00 01 00 03 00 00 f0 00 09 03 00`
  survey: phys$1a068 @$A068 [LA068] 09 46 ORA #$46 ⎪ phys$1a06a @$A06A [EA06A] 06 01 ASL $01 ⎪ phys$1a06c @$A06C [EA06C] 08 PHP
- 归类: REC —— `09 46 06 01|08 20 09 3c|02 70 00 10|27 01 00|03 00 00 f0 00` 记录碎片

### W51 STATIC-DATA REC-1A095 REC phys$1a095 win$a095 33B 7块
- 块清单: phys$1a095 7B/3条；phys$1a09f 7B/4条；phys$1a0b3 11B/5条；phys$1a0be 2B/1条；phys$1a0c9 2B/1条；phys$1a0d4 2B/1条；phys$1a0df 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(1a095|1a09f|1a0b3|1a0be|1a0c9|1a0d4|1a0df)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `c0 00 03 37 20 0a f0 03 70 00 c0 00 03 37 07 80 00 03 16 09 14 00 00 01 00 03 00 00 f0 00 01 64 03 04 a0 16 1d  c4 03 70 00 30 01 03 13 a0 16 1d c0 03 70 00 30 01 03 13 a0 16 1d c4 03 70 00 30 01 03 13 a0 16 1d c4 03 70 0`
  survey: phys$1a095 @$A095 [LA095] C0 00 CPY #$00 ⎪ phys$1a097 @$A097 [EA097] 03 37 SLO ($37,x) ⎪ phys$1a099 @$A099 [EA099] 20 0A F0 JSR $F00A
- 归类: REC —— 记录带主体：`c0 00 03 37 20 0a f0 03 70 00`×2 + `a0 16 1d c4 03 70 00 30 01 03 13 a0 16 1d`×3 重复记录

### W52 STATIC-DATA REC-1A23E REC phys$1a23e win$a23e 3B 3块
- 块清单: phys$1a23e 1B/1条；phys$1a241 1B/1条；phys$1a24c 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(1a23e|1a241|1a24c)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `00 70 00 00 38 a0 16 00 ff 00 00 00 70 00 00`
  survey: phys$1a23e @$A23E [LA23E] 00 BRK ⎪ phys$1a241 @$A241 [LA241] 00 BRK ⎪ phys$1a24c @$A24C [LA24C] 00 BRK
- 归类: REC —— `70 00 00|38 a0 16 00|ff` 记录尾（1a095 同带）

### W53 STATIC-DATA REC-1A329 REC phys$1a329 win$a329 8B 2块
- 块清单: phys$1a329 5B/3条；phys$1a341 3B/2条
- ledger 锚点: `grep -En '"phys": ?"\$(1a329|1a341)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `01 4c 09 05 00 17 00 17 00 17 00 17 00 17 80 01 00 00 ff 01 00 00 f0 00 01 03 02`
  survey: phys$1a329 @$A329 [LA329] 01 4C ORA ($4C,x) ⎪ phys$1a32b @$A32B [EA32B] 09 05 ORA #$05 ⎪ phys$1a32d @$A32D [EA32D] 00 BRK
- 归类: REC —— `00 17`×5 游程 + `ff 01 00 00|f0 00 01` 记录界（bankd $a3xx 记录带）

### W54 STATIC-DATA REC-1A35C REC phys$1a35c win$a35c 22B 6块
- 块清单: phys$1a35c 3B/1条；phys$1a367 3B/1条；phys$1a372 3B/1条；phys$1a37d 3B/1条；phys$1a388 3B/1条；phys$1a395 7B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(1a35c|1a367|1a372|1a37d|1a388|1a395)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `20 01 00 1f 60 07 00 e5 02 50 00 20 01 00 1f 60 07 00 27 02 50 00 20 01 00 1f 60 07 00 e5 02 50 00 20 01 00 1f  60 07 00 27 02 50 00 20 01 00 1f 01 00 00 ff 01 00 00 f0 00 05 01 80 07 04 20 00`
  survey: phys$1a35c @$A35C [LA35C] 20 01 00 JSR $0001 ⎪ phys$1a35f @$A35F [EA35F] 1F 60 07 SLO $0760,x ⎪ phys$1a362 @$A362 [EA362] 00 BRK
- 归类: REC —— 11B 记录 `20 01 00 1f 60 07 00 (e5|27) 02 50 00` ×2 重复 + `ff/f0` 记录界

### W55 STATIC-DATA TBL-1A4B9 TBL phys$1a4b9 win$a4b9 8B 2块
- 块清单: phys$1a4b9 3B/2条；phys$1a4d2 5B/4条
- ledger 锚点: `grep -En '"phys": ?"\$(1a4b9|1a4d2)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `01 28 00 00 c8 00 58 00 00 b0 60 80 28 00 50 f0 01 38 68 00 c8 00 48 50 00 d8 48 80 28 00`
  survey: phys$1a4b9 @$A4B9 [LA4B9] 01 28 ORA ($28,x) ⎪ phys$1a4bb @$A4BB [EA4BB] 00 BRK ⎪ phys$1a4d2 @$A4D2 [LA4D2] D8 CLD
- 归类: TBL —— 掩码/形状行流 `28/c8/58/b0/60/80/f0/68/d8` 高位置位字母（b110 TBL-DD50/C4B3 同族）

### W56 STATIC-DATA TBL-1A6C0 TBL phys$1a6c0 win$a6c0 211B 2块
- 块清单: phys$1a6c0 1B/1条；phys$1a6c2 210B/104条(LA6C2)
- ledger 锚点: `grep -En '"phys": ?"\$(1a6c0|1a6c2)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `60 c3 a6 17 a7 4f a7 06 03 03 17 a7 57 a7 06 03 03 1f a7 5f a7 07 01 03 27 a7 63 a7 07 03 03 2f a7 6b a7 07 03  03 2f a7 73 a7 07 03 03 2f a7 7b a7 07 03 03 2f a7 83 a7 07 03 03 37 a7 8b a7 06 03 03 3f a7 93 a7 07 03 03 3`
  survey: phys$1a6c0 @$A6C0 [LA6C0] 60 RTS ⎪ phys$1a6c2 @$A6C2 [LA6C2] A6 17 LDX $17 ⎪ phys$1a6c4 @$A6C4 [EA6C4] A7 4F LAX $4F
- 归类: TBL —— +8 等步坐标/步进表 `17 a7 4f a7 06|1f a7 57|27 a7 63|2f a7 6b|37 a7 83…`（211B/105 条，本批最大窗）

### W57 STATIC-DATA FILL-1ADB2 R1-FILL phys$1adb2 win$adb2 5B 3块
- 块清单: phys$1adb2 2B/1条；phys$1adb4 2B/1条；phys$1adb8 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(1adb2|1adb4|1adb8)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `c0 c0 c0 c0 fe fe 00`
  survey: phys$1adb2 @$ADB2 [LADB2] C0 C0 CPY #$C0 ⎪ phys$1adb4 @$ADB4 [LADB4] C0 C0 CPY #$C0 ⎪ phys$1adb8 @$ADB8 [LADB8] 00 BRK
- 归类: R1-FILL —— `c0`×4 游程 + `fe fe` 对 + 00 界（bankd）

### W58 STATIC-DATA REC-1AF22 REC phys$1af22 win$af22 11B 2块
- 块清单: phys$1af22 5B/2条；phys$1af3c 6B/3条
- ledger 锚点: `grep -En '"phys": ?"\$(1af22|1af3c)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `0d 21 40 b0 4d 21 4d b0 6d 21 54 b0 ad 21 64 b0 22 22 4d b0 42 22 71 b0 82 22 81 b0 c2 22 90 b0`
  survey: phys$1af22 @$AF22 [LAF22] 0D 21 40 ORA $4021 ⎪ phys$1af25 @$AF25 [EAF25] B0 4D BCS ⎪ phys$1af27 @$AF27 [EAF27] 21 4D AND ($4D,x)
- 归类: REC —— 三元组递增流 `0d 21 40 b0|4d 21 4d b0|6d 21 54 b0|ad 21 64 b0…`（b104 TBL-FA0E 同族）

### W59 STATIC-DATA REC-1AF55 REC phys$1af55 win$af55 6B 2块
- 块清单: phys$1af55 4B/2条；phys$1af6b 2B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(1af55|1af6b)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `21 d4 b0 ad 21 de b0 cd 20 1e b1 0d 21 1e b1 4d 21 1e b1 22 22 ad b0 62`
  survey: phys$1af55 @$AF55 [LAF55] 21 D4 AND ($D4,x) ⎪ phys$1af57 @$AF57 [EAF57] B0 AD BCS ⎪ phys$1af59 @$AF59 [EAF59] 21 DE AND ($DE,x)
- 归类: REC —— `21 d4 b0|21 de b0|20 1e b1×3|22 22 ad b0` 三元组流续段

### W60 STATIC-DATA TBL-1BEE0 R1-FILL phys$1bee0 win$bee0 42B 3块
- 块清单: phys$1bee0 32B/11条；phys$1bf00 9B/4条；phys$1bf19 1B/1条
- ledger 锚点: `grep -En '"phys": ?"\$(1bee0|1bf00|1bf19)"' translated/static_audit.json`
- hist: 21/21 bin 窗内逐字节全 0（附加 8 bin——含 sweep hm_L00/04/06/08 未定稿带及武器带——亦全 0）
- 入口: 0 命中（JSR/JMP abs 同 8K-bank 解析 3151 站点 + far 桥 3 + 复位/NMI/IRQ 向量 + JMPI 跳表 583 runs/3698 落点 全展开；tools/xrefs.js 全 bank 逻辑址独立字节扫复核经 bank 解析后窗内命中亦 0）
- 字节: `ad bd 7d 3d bd a9 21 fa de de 9e de de de de 1c ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff ff 3d 3f 2c 21 5b  8e bd bb 02 08 17 1e 2c 71 7b 7f e0 a0 f0 cc 02 4d ed ed 40 40`
  survey: phys$1bee0 @$BEE0 [LBEE0] AD BD 7D LDA $7DBD ⎪ phys$1bee3 @$BEE3 [EBEE3] 3D BD A9 AND $A9BD,x ⎪ phys$1bee6 @$BEE6 [EBEE6] 21 FA AND ($FA,x)
- 归类: R1-FILL —— `ff`×16 填充游程 + `3d 3f 2c 21 5b 8e bd` 掩码行 + `ed ed 40 40` 尾（b110 TBL-DD50 同族）

## 2. 合计
- **60 窗 / 174 块 / ledger 字节合计 1180B（窗物理跨度合计 1913B）/ ins 合计 607 条**。
- 域分布：b0×2 b1×2 b2×1 b3×13 b6×3 b7×1 b8×13 b9×1 ba×4 bb×5 bc×3 bd×12。
- 归类分布：R1-FILL×5、R2-PERIODIC×3、R3-POINTER×4、R5-LOWENT×15、REC×15（R5-LOWENT/REC 合计 30）、TBL×18。（由 60 窗表头/归类行实测统计）

## 3. 与已划账零重叠声明（复核脚本输出摘录）
- `node /tmp/v60/b113/claims.js` → claimBmp 24925B（含正则行、块引用、手工带、勿入区、b107/b110 存疑双解）、proven span 42825B（901 例程）。
- `node /tmp/v60/b113/gen_material.js` → windows: 60 blocks: 174 ledger bytes: 1180 ins: 607（**生成时对每窗全跨度逐字节断言 claimBmp==0 且 prov==0，60/60 通过，否则 throw**）。
- **独立复核脚本** `/tmp/v60/b113/verify_indep.py`（不共用 claims.js，从 md 反解析 174 块再核）：① 174 块 phys/bytes/ins 与 static_audit.json 逐字对上（mismatch 0）；② 538 条 STATIC-DATA 行的 phys 区间 + 点引用 + `块 0x…` 括注 + 46 条 win-only 行的全 bank 逻辑址圈地，与本批 174 块 **phys 级重叠 = 0**；③ idiom proven spans（独立解析 doubledragon_js/idiom/*.js，896 段/42133B）重叠 = 0；④ 60 窗全跨度在 21hist（+附加 8 bin）max 计数 = **0.0**。
- win 逻辑址碰撞 2 例（**跨 bank 同逻辑址=假阳，只认 phys**，b110 勘正口径；两处 phys 分属不同 bank，不构成重叠）：W9 win$a58f ↔ 已划 `TBL-1658F phys$1658f`(bank b)；W56 win$a6c0 ↔ 已划 `TBL-A6C0 phys$0a6c0`(bank5)。建议主会话入账时 TAG 直接用 phys 全址（本产料已用 TBL-658F/TBL-1A6C0）。
- 每窗块清单逐字对上 static_audit.json（gen 内 phys/bytes/ins 三元组 assert，174/174）；锚点 grep 见各窗"ledger 锚点"行。
- idiom proven/已划窗 phys/win 零重叠：同 claimBmp/prov 断言口径（idiom spans 已并入 prov 位图）。

## 4. 未能入窗余量（供后续批）
- 原始 1582 块 → 账本/proven 去重后候选 674 块（其中 heat>0 者 0：凡未划账的 cold/data 块在 21hist+附加 8 bin 全部为 0，再次佐证 b109"cold 主体=死码/数据岛/稀有事件"判断）。
- 候选成窗（同 bank GAP≤24，≥2 块）406 块/146 窗；本批取 60 窗/174 块。
- **静态入口拒**：58 窗/171 块（含 b2 $4038 n=86 大跳表落点族、bankd $afee JSR 站族、b6 $c240 n=32 跳表族——JMPI 展开为本批新增收紧项，b110 未做，b110 已入 60 窗与此不冲突：本批拒的是新证实在其窗内有落点者，无一与 b110 已划窗相犯）。
- clean 未选 28 窗/61 块：微岛 <4B×16（b110 微岛口径）；`1dc90`(45B/23条)=**死码**（`38 e9 80 85 29 a5 2a e9 00…` 16 位减法链，指令形态明确→建议按 b100 $D9E2 死岛先例处理，勿作数据划）；`2cf`(24B)高熵混指+b0 指针区禁扩（b105 勘正）；`f32e`(26B) JMPI 表落点 $F34E=窗尾+1 贴边（拒）；`1b074`(12B) $D0-$FE 字码带高熵存疑；`14ae6/601/138/352/6363/63cc/cd3d/1b049` ≤7B 或混熵（63cc 邻窗沿有旧账，宁缺勿滥）。
- 单块未成窗 268 块：多为已划带内 1B 碎片（记录带尾巴）与 cold 码区孤点，留待带级专项（见 §5-1）。

## 5. 结构性结论
1. **bank8/9 $8d92-$9f89 冷记录带**：`NN 7f [03 xx 04 02|ff 00 70 00 00]` 记录族，本批 14 窗/44 块；该带其余欠账多为带内 1B 碎片（单块不成窗 268 块的主要来源），建议后续按"记录带整带 survey+入口扫描"一次性带级划账，勿再逐碎片开窗。
2. **bankd $a018-$a4d7 脚本记录带**（`xx 70 00 10 / 03 70 00 30 01 03 13 / 20 01 00 1f 60 07 00` 平行记录）+ **$a6c0 +8 等步坐标表**（211B/105 条，本批最大两块）：与 bankc $9e/9f 记录族（19eb4/19cec/19f5e）同构，疑为舞台脚本池冷分支；JMPITBL@1add0/1ae14 已把该带东侧拒于窗外，边界干净。
3. **banka $8aa6-$9cc2 "$80XX 指针+token"三元组流族**（14aa6/14ce8/159a2/15c98 四窗互证；14aa6 与 b110 TBL-14AB6/14AD6 的 -0x40 等步完全同族）——同区互证组，建议主会话入账时互相引用。
4. **bankb bb token 字母表族**（16003/16195/17016/17225/176c1 五窗 + b110 TBL-15452/16338/1658F）：`06/18/c9/5d/41` 字母表贯穿 $a1xx-$b7xx，周期性/uniq 证据均硬。
5. **banke phys$1dc90 死码登记**：5 块/23 条无入口无热，16 位减法/移位链指令形态确凿——移交死码/死岛通道（b100 $D9E2 先例），**不入数据岛账**。
6. **JMPI 跳表展开通道值得保留**：583 runs 展开后拒 58 窗（含 b2/b6 大跳表落点群），显著严于 b110；若主会话四路复核沿用，请保持"同 8K bank、偶对齐、连续≥3 对、同窗类"判据（与 static_reach G2③口径一致）。
7. 勘正类观察：static_audit.json 冷块 `bytes` 为 da65 块全长、可嵌套子块起点（如 6060:51B 内含 6068/6090/6093）——窗跨度与 hist/入口检查须按 `max(p+bytes)` 全跨算，本产料已按此口径（W7 注记）。

## 6. 复核指引（主会话四路独立复核可用）
- 三重证据一键复跑：`cd /tmp/v60/b113 && node claims.js && node mine.js && node dump.js && node gen_material.js`（gen 末行输出合计数字；任何窗证据不过直接 throw，不产出 md）。
- 逐窗热图复验示例：`python3 -c "import numpy as np,glob; hs=[np.frombuffer(open(f,'rb').read(),dtype='<f8') for f in sorted(glob.glob('/tmp/v60/hm_*.bin'))+['/tmp/v60/sweep/hm_L01.bin','/tmp/v60/sweep/hm_L03.bin','/tmp/v60/sweep/hm_L07.bin']]; w=[0x1a095,0x1a0e1]; print(max(h[w[0]:w[1]].max() for h in hs), len(hs))"` → `0.0 21`。
- 入口复验：`node /home/ft/wzong/workspace/src/games/doubledragon_js/workshop/tools/xrefs.js $(逐窗逻辑址)` + JMPI 展开见 mine.js 顶部口径。注意 xrefs 输出是**全平面逻辑址**命中，须按站点自身 8K bank 解析成 phys 再判（例：`xrefs.js a060` 的 5 个命中站点 phys$8369/83a3/83e1/86a8 在 bank4→解析为 phys$a060(bank5)、phys$1d582 在 bank14→解析为 phys$1e060，均不落 W7 phys$6060）；`adb2/bee0/a6c0/a58f` 等窗逻辑址 xrefs 直接"无 JSR/JMP 静态调用点"。
- 四路独立复核可用第三方实现：`python3 /tmp/v60/b113/verify_indep.py`（口径见 §3，只读仓库/md/hm bin，不写任何文件）。
