# P5b155 别名五站宿主例程族（ph$BDF8..$BEC1）：Y 值域闭合、入边全图、九带动态执行观测

问题：p5b147 的别名五站 ph$be1e/be21/be26/bea2/beaf 都是 `STA $0486,Y` 形（基址 $0486，
STA $0486/87/88,Y 实为 99 86 04 / 99 87 04 / 99 88 04）。若某次执行 Y=$1F 则写 $04A5
（索引别名）。本批回答：五站的 Y 从哪来、取值域多大、九带内是否写过 $04A5。

## 口径
- log = ph & $ffff；bank（16K 名）= ph >> 14；`mmc3.prg[i]` 装 **8K 槽号**（$8000/$a000/$c000/$e000 四窗）。
- 族体 phys $BDF8..$BEC1 全在 8K 槽 #5（phys $A000-$BFFF）＝16K 名 bank2 的下半。
- 写手 ph = bus.write 时刻 `cpu.physOf(cpu.pc)` = 写指令**执行后** PC（post），与 p147 census 同尺。
  五站的 post 键 = {be21,be24,be29,bea5,beb2}（3 字节 STA abs,Y）。
- ROM md5 b83eaf48；flat PRG 0x20000（16×8K 槽）。
- 本件（p155_family_y.js v4）通道：C1 mmcReg（$8000/$8001 写站＋值）；C2 shadow 窗 $0486..$04A5 全 witness＋$04A5 独立 a45 通道；C3 入边到达钩（famEntry：$BDFB 头/$BE5E 子程头/jsr-post $b085/$a341＋栈原值名册 jsrRosterLog）；C4 famVis＝帧末快照口径（8K 槽#5 在窗帧数/变化数/窗名册）；C4b famMid＝帧内口径（装载/卸载 8K#5 笔数、涉及帧、prg 位图签名直方）；C5 famRet＝族站执行钩＋栈返回址直方（retHist/jsrHist）。尾跳到站钩 ph$1bd52/ph$1be34。带内 pokes 若直写观测面即 throw（九带先验通过）。。

## 版本史与勘正总览
v1→v2＝勘正一（bank 坐标、pre/post 键）；v2→v3＝勘正二（助记符表翻案）后 static 散文重写＋九带重跑；v3→v4＝勘正三（famVis 死通道修复＋新增 C4b famMid/C5 famRet/C3 栈名册通道）；v4→v5＝famStaSites 字节表修正/xBoundNote 补丁定稿（01:57）后的**最终字节九带重跑**。**交付档＝v5 跑；v1–v4 只作勘正证人**——v4 启动（01:43:46）早于补丁定稿（01:57:33），其产物被 summarize 的 J4「最终字节门」拦红（现算读数：v4 tail 无 static.decoderTextQuirk 字段 ⇒ throw），这正是「交付跑必须用最终工具字节」的具名证人。

## 勘正一（本批自纠两条，v1→v2）
1. **bank 坐标**：v1 bank2vis 检查 `prg[i]===2`，把 16K 名 bank2 当成了 8K 槽号——`mmc3.prg`
   装 8K 槽号，族体在槽 #5，故"九带 bank2 零可见"是永零假象。九带 mmcReg 直方独立证伪：
   $8001 数据值集含 0x05（$A000←8K#5，play1 现算 70301 次选择，与 $8000←04 成对）。v2 按
   `b===5` 重跑九带。
2. **pre/post 键混用**：v1 J1 拿站点执行前地址（be1e…）查 shadow 写手（post 键 be21…），
   其"族站 shadow=0"不能读成"五站零执行"。v2 按 post 键判，并加 $04A5 通道（J1）。
3. 连带勘正：v1 的"主程式段零执行"应表述为"三站 shadow 零写＋$BDFB 路径（Y≤$0F）零执行"；
   be12 直呼/入口 A/未取证间接路径的 Y 静态无界，只能声明 $0486-$04A5 零写。
   三件套锁 be4e/be54/be5a（be51/be57/be5d post）在带内确有执行（如 play1 各 3 笔），
   入边＝be33/be3f BCS 经 be1a 跳过路（be1a：$0488,Y 高半字节为零则跳过三站）——主程式段主体
   执行、三站被跳过，v1 一句"零执行"过粗。

## 勘正二（S3 助记符表：v2 的"勘正"本身是错的——图表陷阱，v1 标签才是对的；v2→v3 翻案）
★本批最大的坑，两层：
1. 真值（Klaus/Jeff 标准表）：`98`=TYA（A←Y）、`a8`=TAY（A→Y）。记法＝Txy＝把 x 送进 y：TAY＝Transfer A to Y＝`a8`。v2 曾按「98=TAY、a8=TYA」的错误图表把 v1 的正确标签"勘正"反了，本段即撤销那次勘正并反勘回来。现场证人（两向）：`node -e` 现跑 `core/cpu/mos6502.js`，置 A=$34/Y=$12 执行 `98`→A=$12（TYA 语义），SPEC 行 `98 tya,m / a8 tay,m`；解码表解析自同一 SPEC（`paramlife_static.js` 25-27 行），工具内建 S3 与真表一致，S3 全带 PASS 是正证人。
2. 正确图下的静态重写（结论比 v1/v2 都更严）：
   - `be06..be08`=`8a a8 c8`=TXA/TAY/INY ⇒ Y=X+1；`be12..be14`=`8a 4a a8`=TXA/LSR/TAY ⇒ **站点 be1e/be21/be26 上 Y=X>>1**（X＝调用方 X，静态上界 $7F）。v1 那句「and #$f ⇒ Y∈[0,$0F]」的推导链不成立（AND 限的是 A，be06 TXA 已覆盖）；$04A5 别名资格（Y=$1F）⇔ 调用方 X∈{$3E,$3F}，不再是 arg 值域论证。
   - 子程头 `be5e..be64`=`85 04/84 05/98 4a a8`=STA $04/STY $05/TYA/LSR A/TAY ⇒ 存 A、存 Y、**Y=Y>>1**（A 中间量），随后分支段以 $04 与 $048x,Y 运算；尾 beba..bebd=LDY $05/INY/JSR 递归 ⇒ 子程对 Y 的变换集＝{Y>>1（头）, Y0+1（递归前）, LDY $05 复位}。
   - 入口 A $BDF8=JMP $BEA8 直落子程高半支、入口 $BDFB 的 bdfe=a8=TAY 先以原始 arg 置 Y（0..$FF），随后 be03 JSR 内头 TYA/LSR/TAY 把 Y 折半 ⇒ arg 高位经 >>1 仍可达 $7F。
   - 两条 Y 无界入口（bea2/beaf＝调用方 Y；ph$1bd50 JMP $BE12＝调用方 Y）不变；差异在**主程式段的 Y 现在也只受调用方 X 约束**，静态无界面比 v2 草稿描述的大，$04A5 是否被写过完全压在动态 a45/shadow 通道上（读数见下表，逐带）。
教训登记：助记符↔opcode 的"心记图表"是危险源，凡结论依赖助记符语义，判据必须回读 SPEC 表或跑内核实证，勘正批自己也要过同一张牙。

## 勘正三（本批自纠三条＋一条交付纪律，v3→v4/v5）
1. **famVis 死通道**：v3 的 famVis 读 `machine.mmc`，Machine 实际字段是 `mmc3` ⇒ 恒 undefined ⇒ **v3 九带「族槽#5 帧末可见 0/0、changes 0」整列是仪器伪证，作废**；连带旧 claim J4f「九带帧末恒 [$0c,$0d,$14,$15]」一并撤销（v4 修好即有读数：pause 帧末 259/3600、changes 933、windowsSeen 只有 $a000）。解毒剂＝summarize v2 的 J2 反空转闸门（famWriteN>0 而 famMid.loads=0 或 famVis.frames=0 ⇒ throw）。旧文不删，就地作废。
2. **解码器文案双陷阱**：①`paramlife_static.dec` 把 abs 模式操作数打成 `A`（ph$be4e 字节 `8d 8c 04` 打 "sta A"；ph$1f0d7 字节 `8d a5 04`＝STA $04A5 也打 "sta A"）⇒ 任何按 text 过滤绝对存储的判据都会**静默漏掉** $04A5 写手；②我第一版 famStaSites 字节表又把 STA abs,Y 记成 0x19（真值 **0x99**）——与 p5b147 的 b9/99 同一族错。最终版＝助记符取 text 第一 token，操作数一律按 len 从 ROM 字节重建（len2=零页/len3=绝对；`,X/,Y` 后缀不重建，以 S1 字节钉为准），陷阱登记进 `static.decoderTextQuirk`。修正后的 famStaSites＝24 站全表、零 len4，五别名站 be1e/be21/be26→$0486/87/88、bea2/beaf→$0486 逐站由字节重建（0x99 证人）。
3. **xBoundNote（收窄自己）**：不再主张「主程式段站点 Y≤$7F」——X＝调用方寄存器，上界未在族内取得；只主张 $04A5 资格 ⇔ Y=$1F ⇔ X∈{$3E,$3F}，动态裁决看 a45/shadow 的 Y 直方。
4. **交付纪律具名化**：famStaSites 补丁打在 v4 启动之后 ⇒ v4 全套产物不得交付（见版本史）。summarize v2 的 J4 门把这个纪律做成牙：schema≠v2、缺 decoderTextQuirk、五别名站字节表读数错位、出现 len4——四种旧字节形状逐条 throw。

## 静态 S1–S6（v2 复跑 PASS，工具内建 throw）
- 例程族边界 $BDF8..$BEC1：$BDF8=`4c a8 be` JMP $BEA8（入口即进子程高半支）；$BDFB=`85 1b` STA $1b
  参数入口；子程 $BE5E 头 `85 04 / 84 05 / 98 TAY / 4a LSR A / a8 TYA`；RTS 于 $BE5D/$BEC0；
  族内 jsr 仅 $BE5E（be03/be0f/bebd 递归），jmp 仅 $BEB2（bea5）与入口 $BEA8。
- **Y 值域（$BDFB 入口路径，主程式段 be12..be26）**：be00 `a5 1b`/be02 `29 0f` → A=arg&$0F；
  be03 JSR $BE5E 内 be62 TAY ⇒ Y=arg&$0F；be06-08 TXA/TYA/INY（Y≤$10）；be0f 再 JSR（A=$1b>>4）
  内 TAY 覆写 ⇒ Y=arg>>4&$0F ≤ $0F。此后 be12 `8a/4a/a8`（TXA/LSR/TYA）不动 Y ⇒
  **站点 be1e/be21/be26 经此路径 Y≤$0F，可达单元 ⊆ $0486..$0495，$04A5（需 Y=$1F）不可达**。
- **两条 Y 无界入口**：①入口 A $BDF8=`JMP $BEA8` 直落 bea8，beaf 的 Y＝调用方 Y，静态无约束；
  ②ph$1bd50 `4c 12 be` JMP $BE12（bank6 phys 直呼尾跳）入边后 Y 同＝调用方 Y。两处 $04A5 资格
  ＝静态可能；②九带零到达（尾跳钩）；①的执行观测以 a45 通道判（本批读数见下表）。
- 子程段 bea2/beaf：Y∈{Y0, Y0+1}（Y0 调用方 Y；递归 LDY $05;INY）；$04A5 资格 ⇔ Y0∈{$1e,$1f}。
- 边界登记：famStaSites 含 ph$bec1 `slo $0f` len2——位于 $BEC0 RTS 之后、族界 $BEC1 上，登记不裁归属（下一例程头候选，本批不判）。
- Y 上界口径以 static.xBoundNote 为准（勘正三③）：be1e/be21/be26 的 Y=X>>1，X 上界未在族内取得，不作 X≤$7F 主张。
- 入边（全 PRG jsr/jmp/bxx 扫 $be42..$be5d 新增补）：族外仅 ph$1bd50/ph$1be32（bank6 直呼尾跳，
  零到达）＋ph$a341/ph$b082 jsr $bdfb（bank2 自家字节，窗归属未证）；be33/be3f 各一条 `b0 xx` BCS
  → $BE4B（v1 边扫描只查 jsr/jmp，漏 bxx）。
- S6 地标 4 段各全 PRG 唯一（head/subhead/sta486y/tailcmp）。

## 族体语义（逐字节复原，仅描述字节行为，不命名领域规则）
- $BEA8/$BEA2/$BEAF：读 $0486+$048x,Y 与 $06 拼低/高半字节写回（`29 f0/29 0f / 05 06 / 99 86 04`），
  $04 值 <$0A 时 `a4 05/c8/20 5e be` 以 Y0+1 递归 ⇒ 半字节进位传播尾。
- $BE42..$BE5D 三槽比较锁：逐槽 `b9 8x 04 / cd 8x 04` 比较 $0486+Y 组与锁存 $048C/8D/8E，
  任一 BCC 即 RTS，全过则成组写回锁存（be4e/be54/be5a=STA $048C/$048D/$048E，绝对寻址，Y 无关）。
- be12..：主程式段按 $0488,Y 高半字节决定写常数 $99/$99/$09（站点 be1e/be21/be26）或 be1a BEQ 跳过。

## 动态九带（v5 最终字节重跑；frames/boots 与 expect 全符：J0）
| 带 | frames/boots | shadow 窗笔数 | 族站 post 写手 n | famWrite | famMid 装载/涉及帧 | famVis 帧末可见/变化 | famEntry 头/子程/b085-post/a341-post | a45 $04A5 写 |
|---|---|---|---|---|---|---|---|---|
| play1 | 60000/1 | 59466 | bea5×5 beb2×5 | 19 | 55188/16454 | 4370/25278 | 5 / 10 / 5 / 0 | 59124 |
| l12 | 100000/3 | 100442 | bea5×202 beb2×182 | 852 | 127190/46824 | 11111/40475 | 181 / 384 / 132 / 49 | 97953 |
| advL4 | 60000/1 | 56994 | bea5×31 beb2×28 | 143 | 20965/7622 | 2964/9439 | 28 / 59 / 20 / 8 | 55584 |
| boss | 60000/2 | 56744 | bea5×124 beb2×110 | 561 | 68253/22979 | 7489/25929 | 110 / 234 / 94 / 34 | 55195 |
| fuzzL | 20000/1 | 19991 | bea5×21 beb2×20 | 98 | 15800/5091 | 560/2392 | 19 / 41 / 17 / 2 | 19633 |
| menu | 17000/1 | 17928 | bea5×16 beb2×15 | 76 | 19422/5985 | 1446/8229 | 15 / 31 / 15 / 0 | 17607 |
| pause | 3600/1 | 2724 | bea5×6 beb2×5 | 26 | 2066/707 | 259/933 | 5 / 11 / 3 / 2 | 2507 |
| over | 20300/1 | 20335 | bea5×48 beb2×44 | 221 | 29963/9366 | 1647/10313 | 43 / 93 / 42 / 5 | 19807 |
| script | 3600/1 | 4430 | bea5×0 beb2×0 | 0 | 115/114 | 0/1 | 0 / 0 / 0 / 0 | 4333 |


### 入边归属与映射口径（v4 新通道，v5 复核）
- 入边（C3/C5 两通道）：jsrRosterLog 九带并集＝{$a343,$b084,$be05,$be11,$bebf}＝静态名册（族外 JSR@$a341/$b082 的栈原值＋族内 jsr 返回 $be05/$be11/$bebf），无册外读数。比较锁三站 be51/be57/be5d 的 retHist 跨带合计＝{$b084:284,$a343:94}×3 ⇒ 带内确有从 JSR@$b082/$a341 一路进到比较锁再返回的趟。
- 族内返回址：bea5←{$be11:404,$bebf:49}（JSR@be0f 与递归 JSR@bebc）、beb2←{$be05:404,$bebf:5}（JSR@be03 与递归）；jsrHist 与 retHist 同站互洽（J5 外加 shadow⇄famRet 逐带等值）。
- famhead≤jsr-post 和：九带无一例 famhead 超出两路 jsr-post 之和；7 带相等、2 带 jsr-post 和大（boss 128>110、over 47>43）。未出现「绕开被钩 JSR 到达族头」的富余样本；但 jsr-post 到达数可被非 JSR 路径抬高，本行只登记不构成归属（见「不买到」）。
- 映射口径（C4 vs C4b）：famMid 帧内装载跨带合计 mapSigs {12,5,14,15: 289841; 10,5,14,15: 49121}——8K#5 恒坐 $a000 窗（第 2 位），伴生槽第 1 位取 12 或 10；famVis.windowsSeen 九带并集只有 $a000。帧内装载≫帧末可见（如 play1 55188 装载/4370 帧末可见）＝装载多在一帧中途完成并换出，帧末快照只捕捉停留到帧末的窗（旧 claim「帧末恒 [$0c,$0d,$14,$15]」即被 famVis 修好后第一批读数否证）。
- script 带全零（famWrite=0、famEntry 空、famVis 0/changes 1）但 famMid 装载 115/涉及 114 帧＝有映射无执行的带形。

## 一条通过不买到什么
- 不说"五站永不写 $04A5"：九带零观测≠不可能；be12 直呼路径 Y 静态无界，未被否证。
- 不说"族体永不映射"：v1 的零（错槽号）与 v3 的零（famVis 死通道）都是工具口径错；v4/v5 读数是相反方向（勘正三①）。
- 不说 $BDFB/$BDF8 入口已完全归属：C3 钩到 jsr_bdfb_post 的到达只证**被钩的** JSR@$a341/$b082 路径在带内发生（栈原值 $a343/$b084 在册）；未取证间接入边若存在且不经被钩站，famEntry 没有读数（famhead 头计数−jsr-post 计数之差本批不解读）。
- 不说 a45 并集＝p5b147 名册同集是「第二台仪器验证」：两条通道（census⇄a45）在同一台机器同一 ROM 上，同集＝口径复算。
- famMid 是**装载**（映射）计数，不证明装载窗内族体写过东西；反之 famWriteN 不标注落在哪个装载窗内。
- famVis.windowsSeen 只 $a000＝「8K#5 恒在 $a000 窗」的观测带读数，不是 ROM 结构断言（静态上任何 $8001 写都能把它挪窗）。
- 不说 ph$a341/ph$b082 归属已定（窗歧义照登）；shadow 名册写手（ph$1fd7d＝`sta ($4),Y` 伪站、
  ph$1bd97＝bank6 拷贝 `a9 12/8d 90 04` LDA #$12/STA $0490 立即数写、Y 无关，advL4 72 笔等）只登记。
- pokes 通道不经本件观测面（advL4 12 枚先验守卫：无一枚写 $0486-$04A5/$8000/$8001）。

## 仪器牙读数（summarize v2 突变演示，副本上跑，不动交付件）
- J4（最终字节门，天然样本）：对 v4 目录跑 summarize ⇒ `J4 缺 decoderTextQuirk＝交付用了 01:57 补丁前的字节 pause` throw（未做人工突变，v4 本身就是突变样本）。
- J1：pause tail 注入 a45 写手 ph$be21 ⇒ `J1 $04A5 写手含族址 pause ph$be21` throw。
- J2：pause famMid.loads→0 ⇒ `J2 族体写>0 而 famMid.loads=0（死通道形状复发）pause` throw。
- J5：pause famRet.perPh.ph$bea5.n→999 ⇒ `J5 shadow⇄famRet 计数不等 pause ph$bea5 6/999` throw。
- J6：pause jsrRosterLog 掺 $1234 ⇒ `J6 jsrRosterLog 越册 pause $1234` throw。
五格各红自己那一腿；突变件＝/tmp/p155_mut_J{1,2,5,6}（临时，不入库）。

## 复现
- 静态：`node tools/p155_family_y.js`（无参＝S1–S6 断言）。
- 单带：`node tools/p155_family_y.js --tape <t> --band <b> --frames N --json <out>`。
- 汇总（J0–J5 任一违例 throw）：`node tools/p155_summarize.js <dir9> evidence/p5b155_family_y.json`。

## 【P5b156 追加指针】两处未解读差值已归因
boss famhead 110 < jsr-post 和 128、over 43 < 47 的归因见 `p5b156_jsr_attr.md`：差值＝`ph$0b076 BCS $b085` 旁路直达返回址（19/4 笔）＋boss 的 1 笔 NMI RTI 族头重入；族调用数＝ΣjsrSite＝match（109/43）。本文件观测数不改，引用请连带口径。
