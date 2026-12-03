# HANDOFF — 双截龙 II JS 复刻（2026-12-02 压缩版；≤8K token 预算）
> 用户铁令：不得套壳跑 ROM（任何方式都算作弊）；资产/数据允许构建期从 ROM 抽取转 JS 表。
> 历史逐批详情 = `git log --oneline -- HANDOFF.md` / `git show <sha>:HANDOFF.md`（压缩前全文在 6f3219b）。

## 0. 完成定义（goal 原文口径）
G1 运行时零 ROM 代码 ✅（抹零实验常态化：`machine_xcheck --compiled` 对照机 PRG 已抹 0xFF，
五带逐帧 CPU+帧缓冲 0px 差异）。
**G2 地道层完成 = 三条全过**：① 覆盖 ≥99%（h 带并集口径，hotmap/hotreg 度量）；
② DEBT 台账清零（起点 10026 → 0，`workshop/tools/equivalence-debt.txt` 每 PROVEN 行=1 例程）；
③ 冷块静态证据通道 ✅工具建成（12-02 三十批）：`tools/static_reach.js` 可达闭包（向量+已证 idiom 根，
   jmpi 按跳表跑字节对过近似）×五带非执行 ⇒ **356 块/1642 条** STATIC-DATA 候选（130 块全 00/FF 填充），
   报告落 `doubledragon_js/workshop/translated/static_audit.json`；余 2878 冷块=静态可达但从未执行，仍须例程化。
$FCE1 永久否决（1.28M 自旋，勿试）；$8739 $8759 后乱析区勿入。

## 1. 现状（2026-12-02 第三十八批后）
- **323 例程/16 域**，DEBT **9008**（③通道累计划账 355 后）。覆盖 h36 并集 **99.01%
  （fz 99.04/lg 98.99）——39 批正式达成①覆盖线 ≥99%**；未覆盖 415.6 万，其中 $FCE1 自旋 127.7 万
  永久否决 ⇒ 可达天花板 99.70%。剩余未证热变匀（无单点巨头，top 为 5 个 1-3 字节高频汇点
  $198e4/$121d3/$bf00/$144cd/$1c00c 各 ~1.6-1.9 万，40 批可廉价收割）。未覆盖质量 segmap 热区 top：
  $FCE1 自旋 127.7 万(永久否决勿试)/bank4 $A278-$B2BC **82.5 万**(912 instr，最大单块)/
  bank6 $ABB0-$BA66 **47.3 万**(41 instr 门链派发器带)/bank2 $9EE6-$A2A9 26.7 万/
  bank2 $81CA-$9DB9 24.0 万/bank4 $83BB-$8528 17.9 万/bank6 $842B-$86DE 17.0 万/
  bank4 $8026-$8192 16.1 万——**$A278 区+$ABB0 区两块(130 万)收编即过 99% 线**（$FCE1 天花板 99.70% 不变）。
- 分组：entities 141/attrstream 26/hudstream 25/cmdstream 18/ppu 17/banking 17/camera 15/scenemode 15/timing 12/interrupts 9/recordbuf 6/conditions 5/input 6/math 4/sprites 4/tables 3。
- 交付 `doubledragon_js/`：index.html+dd2-bundle.js(27.0MB)+idiom/(16 模块+index.js)+gen/；
  车间 `doubledragon_js/workshop/`（对拍闸门/tapes/LEDGER/rom_image.js 零 .nes 再生 ROM，
  md5 b83eaf48d6047101ad604c830ba44e3a 强校验）。GitHub zongwave/rom-rewind@main（SSH push 后 ls-remote 校验）。
- 时间口径（38 批后用 segmap 质量分布重算，替代 10-25 批旧估）：**覆盖 ≥99% 只差约 189 万条指令
  = 未覆盖总质量 610 万的 31%**，且集中在 2 个大区（bank6 $ABB0-$FFD9 可收 171 万、
  bank4 $A1D3-$C50F 159 万）→ 整区收编 **2-5 批**即到线；DEBT 9626 是长期大头：
  其中 cold(五带从未执行)2878 块 replay 口径永不可证，须扩③静态规则划账（31/32 批实测
  半小时划 355 块，估 5-10 批可清）；execun(执行过未证)5434 块须真例程化——
  按 38 批式 12 例程/批≈800 批，按 10/11/26 批整区 20 例程/批≈270 批（工具杠杆=idiom_bulk.js）。

## 2. 批次速览（1-27 一行一批，详情见 git）
1(2/1 试点 entities)→2(12/6 timing 66% 指令流；makeShell 特化闭包)→3(16/7 +input)→4(19/7 +玩家调度/排序派发/长除)→5(23/7 +脚本主环 $877B)→6(25/9 新域 ppu+camera，区段聚合法)→7(27/9 +$869F/$B276)→8(31/10 新域 conditions；**phys 镜像警告**：同逻辑址多 bank 各一体)→9(36/11 新域 interrupts)→10(57/12 新域 attrstream 整区连续分区)→11(69/13 新域 cmdstream $E867 族整收)→12(73/13 +$B35A 族)→13(91/13 $FCxx 包装+ppu 助手)→14(97/13 +$AD00 调度主环)→15(102/13 +$DFAD 钳位族，带内跳入切界)→16(117/13 首例双 span $D9F3)→17(121/13 +$8852 节拍)→18(130/13 +$9DBB 定点乘 JMPI)→19(134/13 帧弹栈族)→20(159/14 新域 hudstream 25；survey.js/hotreg；93.80%)→21(171/15 新域 recordbuf；ledger_audit 四象限；94.68%)→22(183/15 热榜 top15 清)→23(199/16 新域 scenemode)→24(207/16 **span 冲突口径定型**：同入口重复→撤新延尾、吞已证→缩界让位；基线=3 历史 mirror)→25(216/16 E 标签中段入口先例 $8958)→26(239/16 bank6 槽定位家族 21 连收)→27(247/16 **主帧循环 $ED88**；**JMPI 语义**=手工 PHA 压返回对 PCL 先、far RTS 弹栈+1 落边界→$8081/$8825 收编)。

### 28 批（257/16，DEBT 10016）
entities+3($8020 槽帧步进主环/$8061/$8292)、attrstream+2($CE63 行填充/$C595)、
cmdstream+3($B2BE/$B2BF 制式门/$A274 CC 对)、input+2($FDA1/$FE12)；修 $8040 doc(BCC→$8024)。
勘正：交接口算 258/10015 误，实落 10 例程。
### 29 批（264/16，DEBT 10009）
热榜出口/JSR 正主闭合链：entities+2($8295 门落点/$92D5 记录对取数直线)、
attrstream+1($CEE0 列发射，早退落已证 $CF14)、cmdstream+1($B2D0 续段=28 批三向出口闭合)、
camera+2($C160/$C3D0 视口基准差对，$C14E 帧服务 JSR 正主，CS/零落已证 $C595)、
timing+1($EEE4 Up 翻 $35)。闸门全绿：IDIOM GATE 1045、五带 PASS、cyc 哨兵不变、smoke 264。

### 40 批（323/16，DEBT 9069→**9008**，划 61 块）
h35 top5 高频单点汇收割：entities+3（**main_slot_scan_a1d3** 主槽服务扫描环——已证 a1c8 门落穿、
JSR $A22D/$A278/$8020/$A463 已证网、$A5CB/$A92F 出 span、双出口落穿已证恢复尾 $A228，bank4
$A1C8-$A278 至此全区拼合完整；**stream_ptr_reload_84cd** bank5 JMPI 间接热入口 A=低字节流重装
$00:$01，冷孪生 $84CB 同 span；**mode3_sched_bf00** bank2 模式 3 视口窗调度 JSR $AD00 已证调用，
表 $BF57 数据出 span）、input+1（**pad_select_service_98e4** Select 梯级 $34/$0423/$3E/$3F，
JSR $8825 已证调用）、banking+1（**far_thunk_c00c** JMP $FCB0 跳板，JSR bank4 $80b1）。
勘正：$A22D 早前已证（slot_sign_pack_a22d）——重复申入在注册表校验被抓出后撤回；教训：
新申 span 前必须先查 proven 注册表（已固化为 tools/tilescan.js 的 [PROVEN@start] 标注）。
闸门全绿：stage1 524280、IDIOM GATE **1277**（=1257+5×4）、五带 5×PASS、cyc 74451260、
smoke 323（双跑复验；一次"卡死"假象实为宿主 load 9+ 资源争用）。span 零新增重叠，mirror 基线=4。
41 批主目标：bank2 $9F30-$A2A9 脚本流加载+槽位工具群（~30 小入口：$9F30/$9F4A 系坐标平移四件套
$2F:$30/$2B:$2C、$9FD9 记录拷贝、$A03E/$A04C 翻转初始化、$A073/$A0D7 模式 9 脚本流加载器
$065D/$065E 游标…）+ bank2 $81CA-$9DB9 碎块群（240K/749 instr）+ bank6 $842B-$86DE（170K/258）
+ bank5 $83BB-$8528（179K/152）。新工具 **tools/tilescan.js**（入口推导+热值+PROVEN 标注一体；
注意其线性解码在数据/分支错位区仍以 E 标记为准）。

### 39 批（318/16，DEBT 9626→**9069**，划 **557 块/669 指令**，h36 实测 **99.01%** 达成①覆盖线）
bank6 场景模式服务门族 8（scenemode）：**pace_gate_abb0**（far 门链派发，204K 热——$BF,x/$0361,x/
$0422/$039C 梯级→模式 7/4 支按 $0359,x/$0435/$04A5 定 $19 步长 1..2、$92,x 对 #$40 定向，±$19 修正
$77,x；出口 $AC21 RTS 或 JMP $AC4E 出 span）+ **$B1B0/$B25C/$B375/$B5AF/$B7F5/$B8F3 六模式门**
（$0422==8|0A/9/3/6/7/0E 链式 JMP 网，正文冷体出 span 落穿）+ **$B914 RTS 热汇**。
bank4 配对记录几何+翻转差值族 18（entities，$A278-$A7A7 与 $B1F2-$B2BD 两段连续拼合）：
双槽中心四件套 $A278/$A2E5/$A36C/$A3B2（JSR $A3FB/$A3FF/$B272 交织网，$A3B2 为 E 中段入口 JSR $A3BD）
+ $A416/$A41C/$A463 小门三件 + $A470 槽交互大服务（含 $A540 冷尾与 JSR $85D3/$8AC 出 span）
+ $A580 sprite 并入 + $A597 相机距门（$A596 前置 RTS 汇含于 span）+ **$A5EE 分类器**（455B 大门网：
JSR $B36A/$B38F/$B54A/$B697/$B6CC/$B506 出 span，$A740+ 类别折算网写 $047E,x=#$00..#$0A，JSR $A720
中段入口）+ $A797 尾 + bank4 尾部 259K 热块 6 例程（**pair_diff_triplet_b272**：三对 16 位差
$94/$AF/$79 系−$92/$AD/$77 系 JSR 已证 $B2BF×3 取绝对值，符号并集 $1A bit7，出口落穿已证 $B2BE RTS；
neg16_29_b260 被已证 ntsc_gate_b2bf 反向 JSR——已证↔新证双向缝合先例；flip setter 网四组合合一 span）。
方法论增量：tile 边界由"分支目标+调用点"自动推导（disanno 注释法）；大块门网按单例程多中段入口收编。
闸门全绿：stage1 524280、IDIOM GATE **1257**（=1153+26×4）、五带 5×PASS、cyc 74451260、
smoke 318 + bundle 300 帧。span 零新增重叠，mirror 基线=4 不变。
40 批候选（剩余热变匀，页均 ~14 万；288.8 万散布无新巨头）：bank5 $83BB-$8528(179K)、
bank2 $9EE6-$A2A9(267K)、bank2 $81CA-$9DB9(240K，749  instr 碎块群需人工读流)、bank6 $842B-$86DE(170K)、
bank4 $8026-$8192(161K)。

### 38 批（292/16，DEBT 9638→**9626**）
bank7 大区收编 12 例程：camera+5（$DB3A 实体↔视口差主入口/$DB62 双对象坐标和累计/
$DBA3 16 位取补/$DBB5 四候选槽下探（span 止 $DBE3 让位已证 x2_pair_advance_dbe3）/
$DBE9 阈值 #$60/#$50 槽折算网，出口落穿已证 $DC3E）；attrstream+2（$C326 属性源按掩码表
$C390 合并进影子行 $05BD + 列界 $05B1，$C394 行几何 $23/$24/$27/$28）；timing+1（$FE7B 两阶段
校准延时，复用已证 $FE6D）；ppu+2（$FEAC/$FEB8 显示开关对，PHA/PLA 保 A）；
banking+2（$FEC4 四影子值 $049C-$049F→MMC3 R6，$FEFD 三条件门两影子提交——含 $FF0F/$FF11
NMOS 2 字节 NOP 与 $FF13 ISB 伪指令垫，五带零执行）。
新增工具：**tools/segmap.js**（按编译产物真实指令址切"连续未证热段"——hotreg 按字节连续性
会把线性指令流切成 1-3 字节碎段，看不出结构）与 **tools/xrefs.js**（ROM 字节扫 JSR/JMP 调用点，
权威调用者名单，先例 $A22D 假阳性勘正的自动化）。
闸门全绿：stage1 524280 全一致、IDIOM GATE **1153**、五带 5×PASS、cyc 74451260、smoke 292。
mirror 基线复点=4（3 处历史 + 37 批 $829B/$82A6 共享尾同构，与 delay_x_nop/delay_calibrated 同类）。
38 批收尾：**h35 双带热图入库**（fz 98.75/lg 98.71/**union 98.73%**，uncovered 534.5 万→99% 线只差
113 万；segmap 定 39 批优先区=bank4 $A278-$B2BC 82.5万 与 bank6 $ABB0-$BA66 47.3万，两块即过线）。

### 37 批（280/16，DEBT 9641→**9638**）
entities+3：bank4 $84CA 场景门正文（$0422==2&$039C 门→槽判定→$0359/$0361/$43 装载+JSR $C006
RAM 存根；调用 $100B7；35 批 $84C9 落点即其历史汇聚位）；bank5 $829B 记录+置位尾（$8295 姊妹）；
bank6 $88F0 脚本旗标派发（JMPI 跳表进入无静态 JSR 点；($2B),1&$C0 门→链式 JSR 已证比较器
$8945/$8958/$8974→INC $0423 尾调 $8F18；$8943 PLA RTS 尾；16 内支界内核验）。
闸门全绿：IDIOM GATE 1105、五带 5×PASS、cyc 74451260、smoke 280。

### 36 批（277/16 不变，DEBT 9641 不变——scenemode span 扩界批）
scene_gate_ba70/bc14/bd41 三主帧服务门从门禁前导扩至全正文（[1ba70,1bb46)/[1bc14,1bcc9)/
[1bd41,1bd8d)，各自止于邻接已证 xy_restore 尾前）；覆盖 $BA89/$BC26/$BD53 热落点及内部全部
正文块（相位计数/四槽差值/$039C 清零/$0653 五槽轮询）。字节级核验无 JSR、出口全为已证尾/冷派发。
闸门全绿：IDIOM GATE 1093（复测）、五带 5×PASS、cyc 74451260、smoke 277。
h32 补记（35 批后）：union 98.50%（fz 98.60/lg 98.36）。热榜余量：$88F7 3B(20k)、$98E4、$BF00、
$84CD、$829B、bank4 $84CA 门体三块(15.7k，紧邻 35 批 $84C9 落点，可并成 $84CA 门例程)、$ABB0/$ABB2。

### 35 批（277/16，DEBT 9646→**9641**）
落点小尾批：camera+2（$C325 单 RTS=29 批 $C160 门两路 JMP 落点；$DC3E TXA LSR TAY RTS 归一小尾）、
ppu+1（$FF9C 三次 VBlank 等待环，$FF9A LDX#2 落穿入，X 耗尽落穿 $FFA4）、entities+2
（bank4 $84C9 RTS 落点；bank5 $82A9 记录镜像写入，$82CA PLA 后 BPL/落穿双出界）。
本批 5 例程全无静态 JSR 点（分支/落穿/far 进入），shell 拦截到达 PC 语义不变。
闸门全绿：IDIOM GATE 1093、五带 5×PASS、cyc 74451260、smoke 277。

### 34 批（272/16，DEBT 9651→**9646**）
entities+4：bank6 槽匹配推进族——$8990 坐标对匹配(CC 对 $899D/$899F)、$89A1 门控步进
(($2B),1 验位→$D0:x/$D1:x+1)、$896A 匹配推进合流(无静态 JSR 点，入口=已证 $8958 的 $8965 BCC)、
bank2 $A318 单 RTS 落点(七槽扫描早退汇聚)；timing+1：bank6 $A530 帧服务 $0480-$0484 定时锁存
(调用主帧环 $EDB7；$A532 界内入口=兄弟服务 $A6BD JMP；BMI 出界 $A55C 五带零执行)。
闸门全绿：IDIOM GATE 1077、五带 5×PASS、cyc 哨兵 74451260、smoke 272。

### 33 批（267/16，DEBT 9654→**9651**）
camera+2：$DD8D 视口四界钳位（$D0:$D1/$D2:$D3 对 $04A8-$04AF，内层守卫 $D4/$D6 对；块4 超上界
无条件覆写）+ $DD0B $04B0 按位门控 min/max 交叉钳位（调用对 $DA41/$DD01，$DEDA 已证度量之前）。
entities+1：bank4 $A22D 四槽符号打包 $0452/$0453（唯一调用者 $A1D3=scene_gate_a1c8 尾 JSR；
span 止 $12274 让位已证 $A274 CC 对）。勘正：$DEA7 无调用者（grep JSR $DEA7 为 gen 注释假阳性，
ROM 字节扫 `20 2D A2` 唯一命中 $A1D3）。新工具 regdump.js 入库。闸门全绿：IDIOM GATE 1057、
五带 PASS、cyc 哨兵 74451260、smoke 267。**闸门速记修正**：tape 实路径 `tapes/tape_*.json`。

### 32 批（工具/台账批，例程数不变，DEBT 9827→**9654**）
HOLD 二审收官：加 R4-JAM（反汇编含非法 opcode kil——执行必死机，零执行 ⇒ 数据）与
R5-LOWENT（值域≤32 种字节，代码块经验 40+），再划 173 块（R4×16+R5×157）。STATIC-DATA 累计
**355/356**，HOLD 仅剩 $1a6c2(210B 值域68，留人工/转 idiom 勘察)。抽查 top4 均图案数据。
③通道划账线基本收口；剩余大盘=execun 5434 + cold 2878 块的例程化。零交付层改动。

### 31 批（工具/台账批，例程数不变 264/16，DEBT 10009→**9827**）
STATIC-DATA 首轮划账 182 块/1439B（130 R1-FILL 全 00/FF 垫 + 52 R3-POINTER 指针/图案表；
R2-PERIODIC 0——阈值 0.95 保守未放宽）。划账判据=table 口径不可达+五带零执行+未 proven+内容规则；
pair 全域口径降为参照列 pairReach（过粗不作硬闸）。台账加 STATIC-DATA 段 182 行，清单
translated/static_data_clearance.json（HOLD 174 块含大图案块 phys$2bad/$180a5/$5dce/$15b03/$1a6c2，
留待复核或转 idiom）。抽查 R3 top4 均为图案/指针数据无疑虑。零交付层代码改动，未跑全量闸门。

### 30 批（工具批，例程数不变 264/16，DEBT 不变 10009）
G2③静态证据通道建成：bankmap_probe 五带实测→bank 级"从未装入"判据否决（16 bank 全进过码窗）；
static_reach 可达闭包（向量+idiom 根、jmpi 跳表跑过近似、far 压栈对双落点）×h28 双带 ⇒ 四分类
proven 3670 / execun 5434 / cold-可达 2878 / **STATIC-DATA 356（1642 条，130 块 FILL 垫）**；
报告 translated/static_audit.json 入库。零交付层代码改动（tools+报告+HANDOFF），未跑全量闸门（不适用）。

## 3. 关键机理（新会话必读）
- **idiom/shell.js makeShell**：每例程装配期特化闭包；busy 重入位(闭包 Int8Array，绝不写 cpu 对象)；
  循环内逐指令查 pendingNmi/Irq/blockStop→指令边界透明 return；PC 出 span return；
  ph===entry 走 gen(编译原件)，其余走 c.compiled[ph] 单指令桩。等价性=replay+闸门，
  故入口可为任何落 PC（JSR/落穿/分支/E 标签中段/表直入），嵌套 JSR/RTS 自然接力，
  出 span 的 JSR 目标由机器派发续跑（proven 则进对方 shell，未 proven 走桩）。
- **登记三处**：const 元数据(name/entryPhys/spans/doc) + routines 数组 + functions 表 makeShell 行；
  `applyIdioms` 是唯一注册点，gen 原件自动保存。函数命名勿与 const 同名（作用域遮蔽坑）。
- **span 纪律**：与既有 span 不相交（基线=3 处历史 mirror：negate/object_delta、
  mul8/norm_pair、delay_x_nop/delay_calibrated）；指令起点算边界（2 字节指令占 1 计数）；
  python 补丁 `assert s.count(old)==1`；改完 `node --check`；total/overlap 用 index.js 遍历校验。
- **JMPI(0x6C)**：纯间接跳；far 例程手工 PHA 压返回对（PCL 先），far RTS 弹栈 +1 落指令边界——可收编。
- **static_reach 口径与假设（G2③通道）**：根=复位/NMI/IRQ 向量+已证 idiom entryPhys；具体边=分支/
  jmp/jsr(+回落)；jmpi 过近似=ROM"跳表跑"（同 8K bank、偶对齐、连续≥3 个 ≥$8000 同窗口类字节对，
  pairVals=3739）首次命中全域展开；far 桥压栈对 `A9 v 48 A9 v 48` 双落点(+1)标注。逻辑→物理按实测窗口集
  （$8000←偶bank、$A000←奇bank、$C000/$E000=bank14/15）。假设 A1：间接目标必源于 ROM 字节对（运行期
  算术目标不健全）——靠"五带全非执行"+人工复核兜底；RUN≥3 收紧前必须先量化误杀面。
- **hotmap 计量假象（本会话勘明）**：shell 在循环顶 physOf(pc) 探边界，机器 step 派发又探一次——
  入口址及"出 span 后第一条"址计数×2（如 h28 $EEE7=2×$EEE4）；语义无损，读榜时脑内剔除。
- **bank 口径**：phys 0x1C000+=bank7（$CE63/$C595 是 bank7 勿再写 bank6）；ph≥0x1C000→log=ph−0x10000，
  否则 0x8000+(ph%0x4000)。bank0/1/3 整片冷。
- **闸门序列（每批全跑）**：`node tools/routine_equiv.js 4`（~6min，131072×4 + IDIOM GATE）→
  `node /tmp/bench.js idiom`（**cyc 必须 74451260**）→ 五带 machine_xcheck {3000|3600 script|
  3600 fuzz|20000 long|20000 fuzz_long} `--compiled --idiom` → `node tools/build_bundle.js`+smoke。
  全绿才许：台账 N 行+尾行 DEBT 减 N、HANDOFF 段、commit+push+ls-remote；
  完跑 h 热图双带（hotmap 20000 fuzz_long/long → hotreg --top 15）写下批候选。
- **进程纪律**：长任务一律 `setsid bash -c 'cd <workshop> && node ... > log; echo DONE > done' & disown`
  轮询 done 文件（每条 setsid 自带 cd）；`pkill -f` 模式用 `[.]` 防自伤；禁 rm -f。
- 勘察：`node tools/survey.js <phex低> <phex高>` 带反汇编注释；gen JSR 注释不全，勿依赖 grep 判无调用者；
  可疑入口动线用 physOf 插桩探针抓前驱 ring。ROM 字节扫调用点：rom_image.js 去 16 字节头后
  按 20/2C/4C+lo/hi 搜（JSR $FD8B 五处这样找到）。

## 4. 下批（35+）候选（h31 榜：union **98.44%**，uncovered 6.56M instr）
- 35 批已收（上段）。优先：**$BA70/$BC14/$BD41 主帧服务三连**（scene-mode 门 TYA/PHA TXA/PHA→
  $0422 分派→JMP $BB41/$BCDA/$BE12 出界，各自正文大、内部含热落点 $BA89/$BC26/$BD53，需勘尾定 span）；
  bank7 $C326 大块（$C325 落点后正文，$C328 起 ($29),y 取数族，尾过 $C3A0 再勘）；
  bank6 $88F7-$88F9（E 中段入口 20k，25 批先例）；bank5 $84CD、bank2 $BF00、bank6 $98E4、bank5 $82BD 邻区。
- **计量假象勿再计**：phys$121d3（$1222d span 外 JSR 指令址，18.7k=transition 双计数同类）。
- **$1a6c2 单块勘察**：static_data_clearance.json.hold 唯一残留；210B/值域68，先按 idiom 候选勘察。
- 热区余量（h28 榜，剔计量假象）：bank7 $C596 扫描头大块、bank6 $92F7 落点族($930x 复位块)、
  bank4 $A278 族、bank5 $8263/$8601、bank7 $DBE9 距离大块(钳位链出口勘察)、$8739 邻居(勿入乱析区)。
- $FCE1 永久否决。
