# P5b162 零页蹦床的调用方：谁进安装例程、谁进尾跳、RTS 落到哪儿

带＝pause(3600f,b1)／bossinj=p5b113_tape_bossinj_s3(60000f,b2,reset@34214)／over=tape_gameover(20300f,b1)。
仪器＝tools/p162_callers.js（逐指令钩＋弹栈两级＋bus.write 第二仪器），汇总＝tools/p162_summarize.js（dd2-p5b162/v1）。

坐标系勘正：bank5 的逻辑窗是 **$8000 起 16KB**（idiom/banking.js 契约＋窗基址 ph$14000 实证 `jmp $8026`/`jmp $8196` 两个跳表槽），
⇒ 尾跳 ph$1484e＝log **$884e**、安装体 ph$14186＝log **$8186**。上一批记的“$A186/$A84E 无静态入边”是坐标系错，作废。

## ① 执行与唯一前驱（L1/L3）
- pause：执行 11067 笔；上一条已执行指令只有 ph$1484e(`jmp $07f0`) 一站，笔数相等；bus 侧 ram$07f3 写笔数相等；补丁联挂 {"sty":10109,"sta":958}（每笔执行前恰一站改 $7f1）。
- bossinj：执行 225721 笔；上一条已执行指令只有 ph$1484e(`jmp $07f0`) 一站，笔数相等；bus 侧 ram$07f3 写笔数相等；补丁联挂 {"sty":206537,"sta":19184}（每笔执行前恰一站改 $7f1）。
- over：执行 103263 笔；上一条已执行指令只有 ph$1484e(`jmp $07f0`) 一站，笔数相等；bus 侧 ram$07f3 写笔数相等；补丁联挂 {"sty":91367,"sta":11896}（每笔执行前恰一站改 $7f1）。

## ② RTS 落点（L2）：全部回到某个 JSR 的 +3
- pause：17 个落点、Σ=11067、落点违例 0、上一帧非 jsr 0 笔、落进 RAM 0 笔。Top3：$81e2(5327)←jsr $85e8、$8824(2637)←jsr $8834、$85c4(698)←jsr $8789。
- bossinj：17 个落点、Σ=225721、落点违例 0、上一帧非 jsr 0 笔、落进 RAM 0 笔。Top3：$81e2(109642)←jsr $85e8、$8824(55109)←jsr $8834、$8742(13552)←jsr $8834。
- over：17 个落点、Σ=103263、落点违例 0、上一帧非 jsr 0 笔、落进 RAM 0 笔。Top3：$81e2(44271)←jsr $85e8、$8824(29209)←jsr $8834、$85c4(6504)←jsr $8789。
- 语义：蹦床体只有 `sta $4000+port`＋`rts`，返回的是**调用 player_cmd_dispatch 的那一侧**；没有观测到任何“落到 handler 续跑”的入口 ⇒ idiom 注里“出 span 派发续跑”这句在这条路上没有对应读数。

## ③ 两级调用链（L7）
- pause：上级帧 Σ=11067，其中来自 $FCxx 远调用包装（far_wrap_bank5_8003 的 `jsr $8003`）5327 笔＝48.1%；其余是 bank5 内部 jsr（attrstream 发射族 $8712/$8736/$8789/$85e8…）。非 jsr 的上级帧 0 笔。
- bossinj：上级帧 Σ=225721，其中来自 $FCxx 远调用包装（far_wrap_bank5_8003 的 `jsr $8003`）109642 笔＝48.6%；其余是 bank5 内部 jsr（attrstream 发射族 $8712/$8736/$8789/$85e8…）。非 jsr 的上级帧 0 笔。
- over：上级帧 Σ=103263，其中来自 $FCxx 远调用包装（far_wrap_bank5_8003 的 `jsr $8003`）44271 笔＝42.9%；其余是 bank5 内部 jsr（attrstream 发射族 $8712/$8736/$8789/$85e8…）。非 jsr 的上级帧 0 笔。

## ④ 端口＝APU 寄存器窗口（L4）
- pause：端口 16 个（$00..$0f），总线写地址全部落在 $4000..$400f，端口笔数⇄总线笔数逐端口相等；Σ=11067。$4000-$4017 在本机＝APU/I/O 寄存器区（boards/dd2/memory.js:167 → apu.writeReg）。
- bossinj：端口 16 个（$00..$0f），总线写地址全部落在 $4000..$400f，端口笔数⇄总线笔数逐端口相等；Σ=225721。$4000-$4017 在本机＝APU/I/O 寄存器区（boards/dd2/memory.js:167 → apu.writeReg）。
- over：端口 16 个（$00..$0f），总线写地址全部落在 $4000..$400f，端口笔数⇄总线笔数逐端口相等；Σ=103263。$4000-$4017 在本机＝APU/I/O 寄存器区（boards/dd2/memory.js:167 → apu.writeReg）。
- 只登记不判：写进去的字节＝$07CE,Y 表回读值（trampV 全量发布）；这些寄存器各自的声音语义归属不在本批。

## ⑤ 安装例程（L5）：静态搜与动态记录两个通道同一集合
- pause：入口 ph$14063(6)、ph$14059(1)＝ROM 现搜 `jsr $8179` 命中集合 {ph$14059,ph$14063}；rts 落点＝caller+3；安装组 7 次。
- bossinj：入口 ph$14063(21)、ph$14059(2)＝ROM 现搜 `jsr $8179` 命中集合 {ph$14059,ph$14063}；rts 落点＝caller+3；安装组 23 次。
- over：入口 ph$14063(6)、ph$14059(1)＝ROM 现搜 `jsr $8179` 命中集合 {ph$14059,ph$14063}；rts 落点＝caller+3；安装组 7 次。
- 只登记不判：安装例程的上一帧（instUp）解码是 `nop`/非法⇒栈上更深处的字节不是返回址，说明调用安装例程的那条路没有压返回址（跳转进入），要闭合得先看它的入口块 ph$14055(log $8055) 从哪儿被跳进。

## ⑥ 尾跳块入口归属（L6）
- pause：外部入口站 16 站（全部∈ROM 现搜 17 站＝7×`jsr $8834`+10×`jmp $8834`）＋内部入口 2 条（ph$1482f `bne`/ph$14828 `bmi`，ROM 里跳转目标都是 $8832）；带内未见的静态站：ph$146fa。
- bossinj：外部入口站 16 站（全部∈ROM 现搜 17 站＝7×`jsr $8834`+10×`jmp $8834`）＋内部入口 2 条（ph$1482f `bne`/ph$14828 `bmi`，ROM 里跳转目标都是 $8832）；带内未见的静态站：ph$146fa。
- over：外部入口站 16 站（全部∈ROM 现搜 17 站＝7×`jsr $8834`+10×`jmp $8834`）＋内部入口 2 条（ph$1482f `bne`/ph$14828 `bmi`，ROM 里跳转目标都是 $8832）；带内未见的静态站：ph$146fa。
- idiom 已登记的入口 entryPhys=0x14832($8832) 只被那两条内部分支命中，17 个外部站全部跳 $8834（跳过首条 `lda $01`）⇒ 双入口在动态上成立。

## ⑦ 仪器自纠（三条，全在 v2 抓到，都会改变读数）
- F1 输入通道：这三带的 frames 是手柄位掩码（要 `bus.setButtons(1,mask)`）；v1 抄了别的产器的 `tf.w` 写内存循环⇒一个按键没喂，pause 的蹦床执行数 11067→16519（机器跑成另一段行为）。喂错带比算错数更隐蔽。
- F2 弹栈口径：rts 弹的是 JSR 压入的 caller+2 ⇒ 落点＝值+1、JSR 操作码在 值-2；且 rts 之后本机栈顶指针已前进，直接返回址在 m[sp-1]/m[sp]，m[sp+1]/m[sp+2] 是**上一帧**。v1 按“值＝返回址、JSR 在 值-3”⇒ 11067 笔全判成落点违例。修正后两级链同时到手（直接帧 L2＋上级帧 L7）。
- F3 收尾没刷缓冲：out() 只在 >64KB 时落盘，产物 0 字节却打印 PASS。任何“PASS”之前先看产物字节数。

## ⑧ 射程（这些不成立）
- 不裁决 $4000+port 各寄存器的声音语义，也不说这条链＝音效系统（只说写地址落在 APU 区）。
- 不说 player_cmd_dispatch 的命名错了（命名归属＝idiom 线）；只发读数：17 个外部站跳 $8834、双入口动态成立、RTS 回到调用侧。
- 不说远调用包装是唯一入口（其余 bank5 内部 jsr 有笔数）；带内未见的静态站（如 ph$146fa）只说“该带未命中”，不说 ROM 不可达。
- instUp 的解码垃圾不解释成“无调用方”。

## ⑨ 判据电池（正/反对照：判据到底有没有牙）
- 电池件＝evidence/p5b162_mutate.json（sha 9a836e8469d6…），带＝pause：BASE 绿 + CAUGHT 15 + GREEN 对照 4 + MISS 0 + WRONGGATE 0 + BAD 0。
- 口径：突变＝就地改值，**不是追加行**（追加只撞形状门⇒整组腿一起红，量不到判据本身）；红还必须红在声明的那条判据上，红在别的腿＝WRONGGATE＝两腿耦合。
  - R1 RED→CAUGHT（want L1／got L1）：rxe +1（换带/换机器/喂错输入的替身）
  - R2 RED→CAUGHT（want J4／got J4）：meta.tapeSha 换成假 sha
  - R3 RED→CAUGHT（want L2／got L2）：落点少记一笔（Σland<rxe）
  - R4 RED→CAUGHT（want L2／got L2）：落点上一帧不是 jsr
  - R5 RED→CAUGHT（want L2／got L2）：F2 口径错：返回址落进 RAM
  - R6 RED→CAUGHT（want L3／got L3）：唯一前驱多出一站
  - R7 RED→CAUGHT（want L3／got L3）：bus 侧笔数少一笔
  - R8 RED→CAUGHT（want L4／got L4）：端口⇄总线单格错位（和不变）
  - R9 RED→CAUGHT（want L4／got L4）：端口直方截断（形状对、和不对）
  - R10 RED→CAUGHT（want L4／got L4）：写地址挪出 $4000..$400f
  - R11 RED→CAUGHT（want L5／got L5）：伪造安装入口 ph$140ff
  - R12 RED→CAUGHT（want L5／got L5）：安装落点 != caller+3
  - R13 RED→CAUGHT（want L6／got L6）：外部站 target 抹掉⇒冒充内部入口
  - R14 RED→CAUGHT（want L6／got L6）：外部入口键不在 ROM 命中集
  - R15 RED→CAUGHT（want L7／got L7）：上级帧少一笔（Σup<rxe）
  - G1 GREEN→GREEN（want -／got -）：正对照：只改 ctx 帧号
  - G2 GREEN→GREEN（want -／got -）：正对照：只改 trampV 写值直方
  - G3 GREEN→GREEN（want -／got -）：正对照：清空 instUp（只登记项）
  - B1 GREEN→GREEN（want -／got -）：已声明盲区：追加行不该被判据逮住
