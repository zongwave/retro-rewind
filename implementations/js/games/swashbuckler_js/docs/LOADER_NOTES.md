# 盘结构与启动链取证(P7,2026-12-09 深夜)

镜像:`workshop/Swashbuckler.dsk`(=正主镜像,2026-12-14 提升;其余变体已移 workshop/archive/,见 IMAGES.md)。
所有结论只描述结构与派生表示,不复制原始盘字节序列。

## 1. 全盘布局(线性 .do,560 扇区)
- 本盘**不是标准 DOS 3.3 布局**(VTOC 无签名,P4 已录),但 **T17(文件偏移 0x11000)是目录残片**:
  35B 条目格式在 s287@0x0D 处可辨两条:
  - `HELLO`  type=$02(Applesoft) 首块 T2/S0 len=$12
  - `SWASHBUCKLER` type=$04(R=可重定位 ML) 首块 T2/S0
  两条目同写 T2/S0 ⇒ 破解改盘时目录字段已损坏,首块值不可信。
- DOS 3.3 系统带明文(`LANGUAGE NOT AVAILABLE`、DOS 命令表)在 0x1782/0x1874 ⇒ 盘基座=DOS 母盘改造。
- 0x2000(T2/S0)起为 ML 代码(引用 $B4xx/$B5xx 工作页),即 `SWASHBUCKLER` R 文件的落盘位置。

## 2. 启动链(s0 反汇编,文件 0x0-0xFF @ $200)
- s0 是**二阶段引导**(它引用的 $8FD 跳转表/$84D 表/$8FE-$8FF 计数器由前一阶段装载):
  - $200-$24C:校验和累加(LDA $8FE/ADC $8FF)+ 表驱动跳转 `JMP ($3E)`;$3E=$5C。
  - $23F: `JSR $FE89` HOME、`JSR $FE93` TEXT、`JSR $FB2F`(监视器例程)⇒ 目标机=Apple //+//e 监视器 ROM。
  - $24A: `JMP ($08FD)` ⇒ 控制权交给 $800 页表。
- $24D 后是数据:交织表 `00 0D 0B 09 07 05 03 01 0E 0C 0A 08 06 04 02 0F 00`(RWTS 读扇区顺序)。
- $261-$2CB 散布对 Applesoft 区的钩子:`JMP $A6D2/$A546/$A27D/$A6BC/$A6A8/$A2EA`
  ⇒ **游戏驱动在 $A000-$BFFF Applesoft 区**(48K 机标准 SoftBASIC 域)。

## 3. HELLO 驱动程序(仅 Sledge Hammer 版含明文)
- 全盘扫描:`HELLO, THIS IS...`/`TO MOVE RIGHT...` 仅存在于
  `nested_3/[m instructions Sledge Hammer].do`(与 §A「Sledge Hammer 破解+说明版」一致)。
- 程序内存基址 $0801 ↔ 文件偏移 0x12502(delta=0x11D01),行链 10→20→30→40→…→1090 连续,
  行指针为内存地址(LE),链尾 $0000。
- **存储格式非原生 Applesoft**:字符串定界符=明文 0x22(原生是 $A0 高低位翻转),空格为明文 0x20,
  行首 token 与标准表部分吻合(0xA2 LOAD/0xA9 NEW/0x93 GOSUB 在位)但 0x9B PRINT 被写成 0xBA——
  判定为 Sledge Hammer 工具"反 tokenize 再粗 tokenize"的产物。取证时只采信明文部分。
- 明文要点(逐字已进 P5a BOOT_TEXT/INSTR_TEXT,含 `INSTRUCTIONSON`/`SNAKES,SPIDERS` 粘连):
  键位盘面口径 = **D 右 / A 左 / S 转向 / L 平刺(身高)/ M 下刺**;行 60/70 证实 I=看说明、N=跳过。
- 行 1080 字符串 `"BLOAD FIRSTFILE"`:BASIC 驱动加载 ML 游戏文件后交权;
  全盘无名为 FIRSTFILE 的目录条目/密文名 ⇒ 该文件在破解时被并入自举链或改名,
  ML 本体即 §1 的 `SWASHBUCKLER` R 文件(0x2000 一带)。
- 行 1030 残 token(`I ... RND`)与行 180/1010 `BE READY FOR THE UNEXPECTED!` 为交权前最后的 BASIC 输出。

## 4. 对玩法规格的直接影响
- boot/instr 文本与键位映射已升级为**盘面证据**(见 P5a 提交)。
- 高刺 I/背刺 J、Parry/Block、OGRE 仍为推断(P6 标注不变):盘明文 instructions 不含这些。
- 下一步取证路线(玩法规格从 ML 本体来):以 0x2000 段为起点做静态反汇编
  (可复用 `sabotage_js/workshop/tools/disasm6502.js` 的 decode/operandText),
  先定位 $B5xx 工作页变量表(玩家坐标/敌人槽),再上溯规则——属多批次工作。

## 6. 勘误（P8 动态取证，2026-12-10）：nibblization 与"非标准编码"

上一会话在 apple2js 里跑盘时报"本盘 nibblization 非标准"，**结论作废**，实测如下：

- `DiskII.setBinary(n, name, "do", buf)` 产生的 nibble 流**就是标准 DOS 3.3**。
  独立解码器（`apple2js/test/nibcheck.spec.ts`）对 tracks 0/1/2/8/17/34：
  各 16 个地址域、vol=$FE、逐域校验和 OK、epilogue `DE AA EB`、len=6602 ⇒
  `TOTAL fields=96 badTracks=0` **PASS**。
- 误判两处成因：
  1. `createDisk("do", { ... })` **没传 volume** ⇒ undefined→NaN ⇒ 地址域写成 `AA AA …` 垃圾；
  2. 解码器把**地址域**按 6-and-2 解。Apple DOS 3.3 地址域是 **4-and-4**：
     `D5 AA 96` + 4 对 `(xx,yy)`，`val = ((xx<<1)|1) & yy`，**域之间没有 `D5` 分隔**；
     只有**数据域**（`D5 AA AD` … `DE AA EB`）才是 6-and-2。
- 由此 §1 "本盘不是标准 DOS 3.3 布局"要收窄口径：成立的是 **VTOC(T17/s0x 区)目录字段被破解
  改盘损坏**（两条目同写 T2/S0），**不是** nibble 层非标准。游戏自带的快速装载器
  （`$B8C0-$BFFF`，见 `P8_DYNAMIC.md §2`）在 apple2js 里逐扇区校验通过，
  已实测读到 `trk=2 sec=1..15` 并落地 `$B500/$B400/…`。
