# HANDOFF — 双截龙 II JS 复刻（2026-12-02 压缩版；≤8K token 预算）
> 术语：本文件所称"地道层"= **语义模式层（Idiom Layer）**（README 已统一用此名）：
> 对拍验证过的机器码模式 → 稳定语义惯用结构 → 可读命名 JS routine。新小节直接用"语义模式层"。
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

## 1. 现状（2026-12-03 第六十批后）
- **540 例程/17 域**，DEBT **6232**（③通道累计划账 398 后；execun/cold 细分待下次 static_reach 刷新）。
  覆盖 h41（51 批后复测）并集 **99.19%**，单带 fz 97.65/scr 98.01/boot 99.36/lg 99.37/fzl 99.47——
  ①覆盖线 ≥99% 已过线并保持；未覆盖 426.3 万(h41)，其中 $FCE1 自旋 246.7 万永久否决 ⇒ 可达天花板 99.66%。剩余未证热变匀（无单点巨头，h37 top 单点为
  $a072 20.1K/$a370 15.5K/$18739 系 4×13.9K(乱析区勿入)/$144a3 13.6K/$81cd 13.2K）。
  未覆盖质量 segmap 热区 top（h40 实测，$FCE1 自旋与 $18739 乱析区勿入，其余可收编）：
  bank4 $B2DD-$BFB4 区(50 批起榜 **11.1 万**/500 instr，$B1F2-$B2DD 已由 39/52 批收编，$B2DD-$B537 已由 53 批收编，$B54A-$B941 已由 54 批收编，$B942-$BFB4 已由 55 批收编（该区表多码少：prop 挂点装载 1 例程+表/数据 6 段）；$A7A7-$A92F 缝区已由 56 批收编)/
  bank2 $8542-$9DB9 6.8 万(610)/bank7 $D6D0-$D83D 5.9 万(137)/bank6 $8B12-$92AD 5.6 万(182)/
  bank7 $C191-$C322 5.4 万(118)/bank2 $AE9D-$B273 4.3 万(255)/bank6 $92F7-$98E3 4.3 万(247)/
  bank7 $C596-$C5E4 4.0 万(37)/bank7 $CE75-$CEDF 3.2 万(47)/bank2 $A329-$A718 3.0 万(34)/
  bank4 $8560-$85AA 1.8 万(4，碎区速收——53 批已收编)（bank5 $83BB-$84CA 10.9 万已于 49 批收编；
  更早的 bank4 $83BB-$84CA 榜项系旧图误标，实为本区）
  ——$FCE1 自旋 127.7 万永久否决，剩余约 80 万散在 259 个 ≥1000 热的 run 里。
- 分组：entities 309/attrstream 26/hudstream 25/cmdstream 18/ppu 29/banking 24/camera 20/scenemode 24/attract 9/timing 15/interrupts 9/recordbuf 10/conditions 5/input 6/math 4/sprites 4/tables 3。
- 交付 `doubledragon_js/`：index.html+dd2-bundle.js(27.0MB)+idiom/(16 模块+index.js)+gen/；
  车间 `doubledragon_js/workshop/`（对拍闸门/tapes/LEDGER/rom_image.js 零 .nes 再生 ROM，
  md5 b83eaf48d6047101ad604c830ba44e3a 强校验）。GitHub zongwave/rom-rewind@main（SSH push 后 ls-remote 校验）。
- cyc 哨兵（47 批起）：旧 bench 工具已随瘦身移除，载体固化为 workshop/tools/cyc_sentinel.js
  （编译+地道层空跑 2500 帧=**74451263**；与旧值 74451260 差 3 cyc 系帧边界口径，非语义漂移）。
- 时间口径（42 批微调，41 批原估）：**①覆盖线已过（h38 单带 99.25/99.18%）**，剩余热质量
  剔掉 $FCE1 只有 228 万，散在 34 个 ≥5000 热的段里（tilescan 平铺估 3-6 例程/段）
  ⇒ 热区全清约 **15-25 批**。真正的大头是 **DEBT 7455**：
  h41+465 根刷新实测(12-03 static_reach)：cold(五带从未执行)=**2624 块/9873 条**，replay
  口径永不可证；③静态规则已榨干(可划 350=台账存量，HOLD 仅 1)⇒ cold 清零须扩带(录制覆盖
  更多关卡/分支的 tape 把 cold 转 execun)或新增内容规则；execun(执行过未证)=**3302 块/3746
  条**(旧估 5200± 下修)——
  cold 簇分析(h41，static_audit.json)：2624 块散成 778 簇、最大簇仅 370B($1d140-$1d2a7/bank14)，
  无单点巨头；top bank=13(2174B)/02(1742)/00(1719)/14(1615)/04(1600)/03(1486)——cold=未触及
  关卡/分支的散布码，单靠加长带无效。现有 tape 全是纯输入脚本(make_tapes.js)，machine_xcheck
  无双侧内存注入(poke)能力 ⇒ cold 转 execun 的工具前置=开发期 poke-tape(同一注入脚本打到
  jsnes golden 与 dd2 双侧：选关/加命/跳 bonus，输入仍走控制器)；属新工具线，未开工。
  按 41 批式 15 例程/批≈360 批、按 39 批式整区 26 例程/批≈210 批
  （工具杠杆 = idiom_bulk.js + tilescan.js；纯碎块收割不解决问题，优先整区）。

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

### 60 批（540/17，DEBT 6392→**6232**，划 160 块/176 指令）
- 整带 [phys$1ee28,0x1f027) log$EE28-$F026 演示/标题宿主带收口：5 例程——attract+2
  (attract_screen_init_ee28、attract_park_loop_ef1f 双 span 挖空 $EFD2-$EFD7 归已证 wait_frame_ge1)、
  timing+2(nmi_handshake_eeca、delay_58_ef19 死)、ppu+1(e8_spr_bit_pair_ef08 死)。
- 入口：$ED70→$EF1F 五带各 1×(boot 带热 $F00A→$EFEB 19857×、$F001/$F003 2857/2826×)；
  $ED85→$EE28 四带 1×；$EEB8→$EECA 1×+静态站点 phys$19539；死变体=无调用点+五带 0 转移。
- **dock E [$E/$F] 窗口 [0x1e000,0x20000) 未认领块自 58 批起累计 356 块全收口清零**；
  销掉 58/59 批宿主注记 $EFDE/$F003/$EF1F/$EF45/$EF5B；残余注记=胶带状 [0x1edd9,0x1ee23)
  ($ED70/$ED73/$ED76/$ED79/$ED85，转移均有实测)与 $EB5B/$EB80/$EB83/$EB86/$ED25/$EFB5/$F073/$FB20。
- 闸门：stage1 524280 fails 0、IDIOM GATE 2144(=2124+5×4)、cyc 74451263、compile_diff 600 无分歧、
  bundle 27357312B、smoke 540 双跑；span 重叠基线 4 不变。

### 59 批（535/17，DEBT 6455→**6392**，划 63 块/69 指令）
dock E 窗口 phys$1f027-0x1f367 演示/标题带：新域 **attract** 7 例程 + ppu 17→28，共 8 例程 4 数据段。
入口三档口径(①predprobe TOP=500 五带全表实测 ②xrefs 全域静态站点 ③死变体=无调用点+0 转移)：
screen_init_a_f04e(JSR $ED73 实测 1×)、attract_stream_init_f2e9(JSR $ED76 实测 1×)、
e8_mask_helpers_f027($F02E/$F041/$F048 三中段入口，$EFDE/$F003→$F048 实测各 1×；$F027/$F034/$F03B
死变体)、screen_init_b_f093(JSR $EE11 静态)、attract_anim_driver_f1a8(JSR $EE17 静态+带内
JMP $F1CC×3)、demo_record_match_f110/demo_row_ptr_f14c(带内 JSR 链)。本批多数例程五带零执行
(演示态未被现有 tape 触发)，等价性一律靠 stage-2 整例程黑盒 4 状态——②档冷带标准口径。
死变体 screen_init_c_dead_f29d 在 blocks.json 内无块起点，登记只为结构完整不减账。
数据段 VF162 16B/VF172 52B/VF26C 48B/VF2E5 4B。**本批后 dock E 窗口 [0x1f000,0x1f800) 仅剩 15 块**
(全属 [phys$1efd8,0x1f027) 单条例程，其入口落在 execun 带 [1ee28,1efd8))。60 批主目标：整带
[1ee28,1f027)(未认领 160 块，与 19 块已证穿插)，一批收口整个 $E/$F 页窗口，并销掉 58/59 两批
留下的全部"未证宿主"注记($EB5B/$EB80/$EB83/$EB86/$ED25/$ED73/$ED76/$ED79/$EF1F/$EF45/$EF5B/
$EFB5/$F073/$FB20)——该带含演示驱动主循环与 $F006 park 环($F001/$F003/$F006 实测 2857/2826×)。

### 58 批（527/16，DEBT 6719→**6455**，划 264 块/276 指令）
dock E 窗口 phys$1f367-0x1f710 场景/卷轴/记录服务带 19 例程 + 5 数据段
(ppu 17→27/camera 17→20/recordbuf 7→10/scenemode 21→24)。入口：已证热边 JSR
$F367/$F49F/$F51F@phys$1eb80/83/86(scr 各 2165×、lg 106×)与 JSR $F638@$EB5B(185/1286/1463×)/
@$EB89；一次性路径(boot 全 0 输入 tape 3000f) $ED25→$F675、$EF1F→$F680、$EF45→$F5A9、$EF5B→$F662
各 1×，宿主属 execun 未证带注记；$F3DF 入口 $ED79(lg/fzl 各 1×)；带内链式(lg/fzl 各 1×) $F392→$F39B、$F3A7/$F3AF→$F3B3、$F411→$F480、$F3F6→$F680、
$F41D→$F5BC、$F402→$F69B、$F6CB→$F6D5(244×)、$F51F→$F54E(2165×)、$F54A/$F53F→$F56E(1087/1078×)。
scroll_commit_alt_f611 唯一静态站点=未证宿主 JSR@$ECC9(五带全表 0 转移)——沿用 53 批静态调用点+界内跳
先例；scroll_reset_zero_alt_f64d 无调用点+0 转移=字节同形死复制(mirror 惯例)。$F39B/$F3B3 无运行时
转移计数系调用者在同批已注册 span 内(shell 整步执行塌缩)，等价性由 stage-2 4 状态整例程黑盒证明。
死支：$F3C5/$F577/$F682 三处同型常量条件(beq 不取)。被调已证 $FC20/$FC34/$FD8B/$FEB8/$FEAC/$FCD0/
$FE62/$EE23/$FEC4/$E247/$E2E5/$C670/$D83E/$FF2D；pump_park3_f5bc 内 JSR $D6D0 未证带外部透明。
数据段 VF3D7 8B/VF47D 3B/VF568 6B/VF59D 12B/PF710 240B(指针表+VRAM 画笔字符串区，明文串碎片
"DOUBLE DRAGON"@$F729-$F737)。**取证纪律更新**：predprobe 默认 TOP=60 截断致多批"入口未观测"误判，
本批起小窗口一律 `TOP=500` 取全表(v58 五带全表已重取)。本批后 dock E 窗口 [0x1f000,0x1f800) 356 块
仅剩 **78 块**未认领，其中 76 块集中在 dispatcher 带 [0x1f000,0x1f345)，另加 $F345/$F366 两块尾巴——
整区收口只差这一带。59 批候选：dispatcher 带+[1f345,1f367) 尾巴(整区闭合)/$1cd20-$1ced6
13.8 万(151)/$1d6d0-$1d881 11.9 万(136，$D83E 已证、$1eda2→$D6D0 4816×)。

### 57 批（508/16，DEBT 6936→**6719**，划 217 块/286 指令）
dock C 窗口 phys$1c000-0x1c325=log$C000-$C325 页记录族 4 例程(recordbuf+1/camera+2/banking+1)。
入口：boot_scroll_init_c020=已证宿主 JSR $C020@phys$1ee8a(宿主 log$EE73-EE93 属 execun 未证区
$1ee28-$1f092，boot 一次性路径注记，boot 带 1× 转移实测)；cam_advance_record_c191=已证
cam_x_base_gate_c160 span 尾 $C18C BCC(64×/2 万帧)，span 由旧界 0x1c1bf 延至 0x1c213 吸收 29 批
遗留 18 块(0x1c1ca-0x1c1f9 含 $C1F9 入口块)；scroll_record_tail_c213=带内链式 $C1F9 beq +
$C210 JSR $FEC4 落穿双入口，二段 $C2A5 入口=span 内 $C2A0 bne(disph 确认)；far_jump_bank5_c006=
bank4 脚本站点 JSR $C006(log$80b1→phys$100b1 热 5646×；其余 JSR $C006 命中为跨窗口假位)。
被调全已证 $C8AD/$FEC4/$FF2D/$C14E/$C670/$C394/$C326/$C325；JSR $CD20 出 span 外部调用透明注记
(58 批候选带)。热 $C27E($C326 返点) 6111×。闸门全绿：stage1 131072/0、IDIOM GATE 2016(=2000+4×4)、
五带 5×PASS+5×PASS(compiled+idiom) 帧缓冲 0px、cyc 74451263、compile_diff 600 无分歧、bundle
27159037B、smoke 508 双跑；span 零新增重叠(基线 4 不变)。

### 热榜勘正（57 批，重要——此前多批榜项受 dock 别名污染）
disph p2log 对 phys$1xxxx+ 用 bank&1?$A000:$8000 公式错标 log：phys$1c000-0x1dfff 是 $C/$D 窗口
dock、phys$1e000-0x1ffff 是 $E/$F 窗口 dock。旧热榜"bank2 $8542-$9DB9 6.8 万/bank2 $AE9D-$B273/
bank2 $A329-$A718"与"bank6/bank7 $C/$D 项"均为 dock 别名误标——**bank2 物理区(0x4000-0x5fff)
五带热=0，彻底勿碰**；phys$14xxx 热实为 bank5 的 $C000 窗口镜像。热图格式纪律：static_reach/hotreg
要吃 Float64(2MB)，/tmp 旧 h41 Uint32(1MB) 喂入会静默半读，必须 hotmap.js 重生成。
勘正后真·actionable execun 热区榜(Float64 h41)：**$1f366-$1f70f 18.9 万(233 块，58 批已收编)**/$1cd20-$1ced6
13.8 万(151，$1CF14 回跳多)/$1d6d0-$1d881 11.9 万(136，$D83E 已证、$1eda2→$D6D0 4816×)/
$1c006-$1c2a2 8.9 万(57 批已收编)/$186fd-$18781 8.3 万(乱析区勿入)/$a22b-$a38f 7.1 万(62)/
$1c596-$1c5f7 6.8 万(30)/$192f7-$19499 6.5 万(80)/$8c86-$8d1a 6.3 万(43)。

### 56 批（504/16，DEBT 6972→**6936**，划 36 块/194 指令）
bank4 缝区 log$A7A7-$A92F(phys$127a7-$1292f)+$A97E 跳表：行为派发族 8 例程(全 entities，
301→309；例程 34 块/175 条)+跳表 2 段(2 块/19 条)。入口全为已证调用者边——pair_flag_sink_
a797 尾 $A7A4 bpl→$A7A7；gate11_ladder_dispatch_a92f $A935 尾 JMP $A83E + $A93B/$A941 JSR/
JMP $A85F（五十批"$A83E 未证透明"与"表让位 $A97E-$A993(5 块不划)"注记由此落地；五十四批三条
未证缝区调用者 JSR $A85F/$A897/$A8A3 全部闭合）。整链带内冷=predprobe fz-long 20000f 窗口
s1/s2/s3/s5/f1 全 0 转移——沿用五十三批 pair_relay_b432"两带全冷=静态调用点+界内跳证据式"
先例；已注册 idiom 例程在 predprobe 中 shell 合并整步执行，span 内部转移塌缩为 0，勿据此
误判未执行。被调全已证 flip_toggle_b21a/flip_setter_net_b23c/pair_measure_setup_b54a/
behav_typestream_load_b126/engage_state_net_b716。跳表 TB851 7W(读 $A844/$A849→jmpi $A84E，
落点全落本批 span 自洽)+VA97E 12W(gate11 索引读，热 2106×；vec5→$AFEF 落 $B000 窗未证区注记)。
假位注记：JSR/JMP $A904 命中 phys$1256a/$13354 与 bank5/6/7 命中均跨操作数假位/dock 别名。
LA852 旧 heuristic 条目加 superseded 注记不减账。57 批候选(当时口径)中 bank7 $C191-$C322 已由
57 批收编；bank2 $8542-$9DB9 经查系 dock 别名误标(见"热榜勘正")勿碰。58 批候选(勘正热榜)：
$1f366-$1f70f 18.9 万(233，前驱含已证 JSR $EC74→$F5E0 19630×)/$1cd20-$1ced6 13.8 万(151)/
$1d6d0-$1d881 11.9 万(136)。

### 55 批（496/16，DEBT 7063→**6972**，划 91 块/195 指令）
bank4 log$B942-$BFB4(phys$13942-$13fb4)收尾区：码少表多——prop_anchor_setup_bec7 1 例程
(entities 300→301，238B/125 条) + 表/数据 6 段划 25 块。例程入口=bank4 首向量
log$8006=phys$10006 JMP $BEC7(bank4 头 $8000/$8003/$8006 三向量之一)；静态调用点=已证
far_wrap_bank4_8006_x($FC61) 唯一 JSR(bank6 log$9384，宿主未证=bank6 $92F7-$98E3 热榜冷区)；
predprobe fz-long 入口 4×、$85D3 返点 4×。语义：扫 $003C 对状态表(跳 $0361,Y∈{1,6,7} 类)
→装载 $94/$9D/$035B,X→TBFB5[$0422*2] 记录与相机 $D0/$D1 16 位比较定正/反向 →$79/$82,X=
$D0/$D1±$2B($10/$28)→txa+2 JSR $85D3 取脚本指针→$AF/$B8,X+$6A,X=1。表 6 段：TB942 18W→
POOL 型流池(读 behav_typestream_load_b126+$82C5)/TB998 18W→VG 解引用区 [$B9BC,$BD5C)(读
$B55E/$B583 pair_measure_setup)/PR5C 向量字表14W+记录池 [$BD5C,$BEC6)(读 $B496/$B49B
pair_relay_tail_b478，索引同 $0422*2——53 批中继链"查 $BD5C 向量"由此实体落地)/TBFB5 14W+
记录区 $BFD1-$BFF9(读本批例程 $BF48/$BF4D)。predprobe 判明 $BD5D+ 区带内全冷(0 转移)与
中继链同款，非判死。xref 假位注记：bank4 内 "$8672 JSR $BD86"/"$a656 JMP $BDA7" 均系跨界
跳操作数字节巧合，非调用。56 批候选：缝区 phys$127a7-$1292f($A85F/$A897/$A8A3 调用者正主，56 批已收编)/
bank4 $C000+ 区/bank2 $8542-$9DB9 6.8 万(610 instr)/bank7 $D6D0-$D83D 5.9 万(137)。

### 54 批（495/16，DEBT 7385→**7063**，划 322 块/404 指令）
bank4 log$B54A-$B941(phys$1354a-$13941)配对测距装载/门类网/定时器门 7 例程+表 3 段
(entities 293→300)：pair_measure_setup_b54a(入口 classifier JSR $A67C 44/34；向量组 $B8B5+
伙伴面向/型号查表 16 位装载 $2D/$2E、写 $046A,x/$047C,x 阈值，中段 $B5A3=未证 log $9459 JMP、
$B586 表续径；未证缝区调用者 $A897 注记)/class_adjust_sub_b653(尾子程 JSR $B633 44，按 $C1,x
类条件清 $046A,x；far 落点 $B65B)/pair_advance_gate_b697(279/1095：$4C,x 非负∧$045A,x<4∧
$0458,x<$047C,x→SEC)/pair_dist_gate_b6ae(33/1：到位=距离<4)/pair_conflict_gate_b6cc(91/58：
y=x⊕1 伙伴 $004C/$0045 冲突测，Y=#0/#$FF 出参)/engage_state_net_b716(behave_main 首跳 372/1041
最大门网；52 批'未证门网 $B716'闭合，CLC 尾 $B82E 恒取主径；含 JSR 已证 $B230/$B235/$B23C/$B241
中段返 $B79A/$B7A7/$B7B9；表 $B830/$B838)/timer_pair_gate_b83c(timer_stage2 首跳 0/148：装载/
递增/收尾三段 $0460/$0468,x 定时器门)。表让位 3 段(TB64D 6B/TB830 8B/TB8B5 140B 含 $B8EB/$B8F1
子表；$B942 起=51 批指针表既有提及出 span；$B998 表实体在后续区)。predprobe 双带复跑+fz/lg
入口/xref 全表见本段引。55 批候选：$B942-$BFB4 收尾区(先核 $B942 表边界)。
闸门全绿 stage1 524280、IDIOM GATE 1964(=1936+7×4)、黑盒全一致、五带 5×PASS(plain 0px)+
5×PASS(--compiled 0px)、compile_diff 600 无分歧、cyc 哨兵 74451263 零漂移、bundle 重打包
smoke 495 双跑；span 零新增重叠(存量基线不变)。


### 53 批（488/16，DEBT 7455→**7385**，划 70 块/240 指令）
bank4 log$B36A-$B537(phys$1336a-$13537)配对就绪门/槽扫描/行为中继/冷却再装填 + bank2 log$8560
类型4偏移门共 7 例程(entities 286→293)：入口全部=已证调用者内 JSR——slot_classifier_a5ee 内
$A650/$A674/$A6A7、behave8 内 $B169、pair_behav_init_ab16 内 $B432、slot_script_tick_80c7 内
$80DD；另有 JSR $BD1E(bank7 未证区)与 bank7 $EC26 far 落点注记($B36A/$B36D/$8563)。
pair_ready_gate_b36a(门 fz 342/lg 1182：SEC⟺$045A,x<8∧$0458,x<$2C∧伙伴 $004A,y&$C0==$80∧
$04A5&3==0；四分支带内双侧有记)/pair_slot_scan_b38f(fz 44/lg 34：$19 扫槽 4..7 查伙伴，行表
$B40B[3×13 行距$0D FF=空]，($6A,x&$70)==((V+1)<<4&$70)→$0454,x=$19 SEC；SEC 命中径带内冷)/
pair_relay_b432+alt_b44c+tail_b478(两带全冷=静态调用点+界内跳证据式：伙伴型态匹配→$03A9/AA=
向量或 5 字节记录字段→尾段 16 位减法定方向→查 $BD5C 向量+($035B,x)*2 取 4 字节偏移记录写
$0470/74/76/78,x，$0422==5∧$D1≥3 高度修正、==1∧$035B,x==1∧$0423==0 特判 $0470,x=7)/
cooldown_reload_b506(fz 82/lg 50：表 $B538[$C1,x] 冷却初值，$0435 难度减 0/1/3，SEC=冷却生效)/
type4_offset_gate_8560(lg 3195 全走 $85A5 RTS——带内 $0361,x 恒≠4，主体 $8567-$85A4 双带全冷：
$0359,x∈{1,3,4,7} 查表 $85A6→|表−$77,x|>>1→8−x 钳≥0→JSR 已证 $85D3→$AD,x=$29+$19)。
52 批"未证门 $B36A"与 51 批"JSR $B432 未证"由此闭合(两 doc 已回改)。表让位 4 段：$B40B(43B，
块 0x1340b 三十一批 LB40B 已划账勿重复)、$B538(18B)、$85A6(5B)、岛 $8558(8B，已证 mode_gate_8507
在 $852C 读；块 0x1055b 三十二批 L855B 已划账)。54 批候选：$B54A/$B697/$B6CC(分类器 callee 群，
分类器文档已列"$B36A/$B38F/$B54A/$B697/$B6CC/$B506 出 span")+$B551 区+$B716(behave10 门网)。
闸门全绿 stage1 524280、IDIOM GATE 1936(=1908+7×4)、黑盒全一致、五带 5×PASS(plain 0px)+
5×PASS(--compiled 0px)、compile_diff 600 无分歧、cyc 哨兵 74451263 零漂移、bundle 重打包
smoke 488 双跑；span 零新增重叠(存量基线不变)。
### 52 批（481/16，DEBT 7680→**7455**，划 225 块/312 指令）
bank4 log$AF3A-$B1F1（phys$12f3a-$131f2，**上界从规划 $B1F5 勘正为 $B1F2**——$B1F2 起属 39 批
flip_svc_b1f2）主表 vec3-vec10 配对行为 handler 族 16 例程（entities 270→286）：入口=已证
gate11_ladder_dispatch_a92f 主行为表 $A97E（11 向量 raw 全核：vec3 $AF3A…vec10 $B18D）。
族制式=入口 $6C,x bit7 首次锁存、低 7 位行为号。behave3_partner_hold_af3a(fz 92/lg 冷，伙伴
$004A,y bit7 未置→落穿已证 pair_timer_aefd 尾解锁存)/behave4_pair_measure_af5c(全冷：JSR 已证
pair_diff_triplet_b272 三对差测+无终止符线性扫表 $B364[不匹配越界读=ROM 行为勿加保护]→
$0448,x+#$11)/rts_lander_afe2(vec4 阶段≠0 落点；51 批 pair_timer_aefd doc"含 $AFE2 中段"系
措辞失准，正主=本例程，doc 已回改)/behave5_stage_dispatch_afef(最热 fz 583/lg 443：$047E,x
查 $B033 子表 5 向量 JMPI；**$047E,x=39 批分类器类别 0..$0A，≥5 读 $B03D 起指令字节——JS 复刻
须逐字节照读禁加界检查**)/sub_clear_b03d(共享解锁存，实入=三分支恒等式 63/46✔)/
sub_countdown_b042($B04F BNE $B03D 经 raw 核=**恒取**疑点排除；$B045 有 1 次 far-RTI 落入注记)/
sub_pflag_c0_b051/sub_ptype19_b05e(伙伴标志/型号门，热 240/193，含共享尾 $B071 JSR $B223)/
sub_geom_band_b075(全冷，子表槽4 向量证据)/behave6_typegate_stream_b0b5(743 热，$45,x∈{$53,$54}
伙伴判定 17 条两带零执行)/behave7_loader_flip_b0fe(64)/behav_latch_release_b116(vec6/7 共用
解锁存尾 733)/behav_typestream_load_b126($B942 指针表载入 $45,x；静态调用 $A89A/$B0BD/$B106)/
behave8_flip_rearm_b13c(JSR $B36A 未证门带内恒 CLC→再武装 6 条冷；$6C,x=#$83 切行为号交回
vec3)/rts_lander_b18c(vec9 空 handler 单 RTS)/behave10_pos_compare_b18d($B1B8 BCC $B1F8 带内
33/46 恒取⇒其后 23 条冷，predprobe 出窗不落计数口径判定)。表让位 $B033-$B03C(10B)其块已由
32 批 LB034 划账勿重复；误标块 $AF95/$AFE7/$B089/$B0B1(指令中段)随例程吸收；未证透明
$B36A/$B716 与表 $B364/$B942。取证=sub-agent 只读全区间报告(raw 双解码+xrefs+predprobe 复跑
diff=0)，勘误 10 条已核 3 条入台账。
闸门全绿 stage1 524280、IDIOM GATE 1908(=1844+16×4)、黑盒全一致、五带 5×PASS(plain 0px)+
5×PASS(--compiled 0px)、compile_diff 600 无分歧、cyc 哨兵 74451263 零漂移、bundle 重打包
smoke 481 双跑；span 零新增重叠(存量 2 条基线不变)。

### 51 批（465/16，DEBT 7760→**7680**，划 80 块/240 指令）
bank4 log$AAFA-$AF3A（phys$12afa-$12f3a）双人配对（slot X 与 X^1）行为状态机族 13 例程
（entities 257→270）：主表 $A97E vec2=$AB16 头 + 二级子表 $AB4C（12 向量出 span，运行时有效
索引 0/6/7→$AB5E/$AE78/$AEE9，余槽字节对=数据噪声）；计时表 vec4=$AAFA 计时阶段4 一并收编。
全族 fz20k 零入（冷）：入口证据=表向量+静态 xrefs（JMP $AEE9←$AB6D/$AC19、JSR $AD93←$ACFE、
JMP $AD90←$ACFB）。timer_stage4_aafa（$0373,x 负→$0466,x=1 后 JMP 已证 timer_stage1_aa53；
否则 $045A,x≥4→RTS；$AB0E/$AB15=50 批出 span 分支落点界内）/ pair_behav_init_ab16（初始化：
$6C,x|=$80、$0470/$0472,x=0、$45,x=1、JSR 已证 $B241/$B235、JSR $B432(未证)落穿装载）/
pair_stage_loader_ab3a（($0470,x)*2 查 $AB4C JMPI）/ pair_state0_ab5e、pair_state1_ac0a、
pair_state2_acf2（vec2/3 共用）、pair_state3_adcd、pair_state5_ae78（vec5/6 前后夹位）
（配对状态机族：16 位距离差测 $0474/$0476-x vs 目标坐标、伙伴槽 X^1 三关判定、换位尾
$45,x=4+坐标交接、写 $0311,x=#$C0/$40/$80/$00 攻击朝向位）/ pair_tramp_ad90（三字节跳板）/
pair_dist_gate_ad93（攻击距离门：$0422==5∧$035B,x==6∧$94,x<$41 制式，d=|$79,x-$70|）/
pair_deactivate_ae6f（停用尾）/ pair_clear_aee9（清除：JSR 已证 $B223+伙伴同位解除攻击位）/
pair_timer_aefd（子表 vec8 计时态机；含 $AFE2 中段=52 批主表 vec4 $AF72 跳入点）。
已证共享子程 $B21A/$B223/$B230/$B235/$B241；未证透明 $B23C/$B260/$B432/$B716 与 $A138/$AB4C 表；
JSR $B126←$A89A/$B0BD/$B106=52 批界内。
闸门全绿 stage1 524280、IDIOM GATE 1844、黑盒全一致、五带 5×PASS(plain 0px)+5×PASS(--compiled 0px)、
compile_diff 600 无分歧、cyc 哨兵 74451263 零漂移、bundle 重打包 smoke 465 双跑；
span 零新增重叠 mirror 基线 4 不变。

### 50 批（452/16，DEBT 7891→**7760**，划 131 块/156 指令）
bank4 log$A92F-$AAFA（phys$1292f-$12afa）脚本行为派发族 10 例程（entities 247→257）：
入口=已证 main_slot_scan_a1d3 尾 $A21C JMPI→$A92F（fz20k 窗实证 2106 入，全走常态尾派发，
#$0F/#$11 阶梯径冷）。gate11_ladder_dispatch_a92f（行为门：#$0F→JMP $A83E 未证透明；#$11 计时
阶梯 $038E(0x60→#$5A 落 $45,x/$60-$BF→尾/≥$C0 清零)；尾 ($6C,x&$7F)*2 查 $A97E 主行为向量表
11 向量出 span JMPI）/ behave_main_a994（主表 vec0 热 1016：$4C,x 符号门+JSR $B716(未证)+
$045A/$0458/$0373/$046C 四变量行为径，写 $0311,x=#$C0/$40/$80/$00 或查 $AA14 字节表出 span，
尾 JSR 已证 $B223/$B235/$B241；界内跳入 $AA04/$AA07/$AA0A/$AA10）/ behave_timer_dispatch_aa18
（vec1 热 343：($0466,x)*2 查 $AA2F 阶段表 5 向量出 span）/ timer_stage0_aa39 / timer_stage1_aa53
（翻转复位链 JSR 已证 $B230+$B23C 未证；额外入口=下批 span $AB04 回跳）/ timer_stage2_aa83
（fz 142 最热档：JSR $B83C 未证 BCS→RTS）/ timer_flipcheck_aa9a（$046E/x $046C,x 符号异或判定，
入口=$AA91 BPL 中段跳入 25 批先例，fz 零入=冷）/ timer_flip_toggle_aab5（$65,x ^=#$80，$AA9A 段
相异径跳入）/ timer_stage3_aabf / stage3_alt_aadc（$AAC2 BPL 跳入）。表让位 $A97E-$A993/
$AA14-$AA18/$AA2F-$AA38（5 块不划）；出 span 分支 $AB0E/$AB15=下批 span 落点。
闸门全绿 stage1 524280、IDIOM GATE 1792、黑盒全一致、五带 5×PASS(plain 0px)+5×PASS(--compiled 抹零 0px)、
compile_diff 600 无分歧、cyc 哨兵 74451263 零漂移、bundle 重打包 smoke 452 双跑；
span 零新增重叠 mirror 基线 4 不变。

### 49 批（442/16，DEBT 7979→**7891**，划 88 块/114 指令）
bank5 log$83BB-$84CA（phys$143b4-$144cb）$8317 JMPI 派发器的脚本 handler 族 16 例程（entities 231→247）：
stream_fetch_7a8_83b4 / stream_fetch_7a4_relay_83bb（尾 JMP $827F 出 span 冷隙透明）/ stream_fetch_7a0_83c6 /
copy794_74c_flagbit7_83cd（SEC+BCS 恒走 $83DF 尾）/ slot_flag_set10_83d6(热2445) / slot_flag_set80_83df
（共享尾：派发 507+三向界内恒走跳入）/ slot_flag3_set08_83e8 / slot_flag3_clr08_83f2（ORA/AND 不改 C
⇒ 派发器 CLC 前提下属恒走，文档已注明）/ stream_fetch_pair739_83fc（单值双写 $0739/$073A）/
objptr_stream_load_8406（三向 objptr 装载：X==3 写 $07EE/$07EF|$07DA；(X&3)==2 跳字节；余读流字
→($02)，X<4 拷 $07B3/$07B6,x，($02),2|#$30/($02),3 按 X*8 入 $07CE/$07CF，$0728,x|=#$40）/
objptr7ff_spawnjsr_846e（JSR 已证 $8026）/ stream_fetch_7ac_8479 / apuirqack_setbit6_8480（STA $4015）/
objptr_wide8_set04_848e（X*8+1 宽流读）/ timer76c_gate_84a5(热3009，2598 未尽→已证 $84CB 续行/411 归零
跳操作数) / timer774_gate_84b8(热258 同制式)。入口证据：xrefs JSR/JMP 与 --pairs 字节对均零命中
⇒ 全部经 $832C/$834A 双表向量（出 span 数据）间接；热槽=predprobe h40/lg 窗实证，冷槽同 47 批证据式。
全区 0x143b4-0x144cb 无缝衔接两侧已证段（inc_y_carry_ok_83b1 / stream_ptr_reload_84cd）。
闸门全绿 stage1 524280、IDIOM GATE 1752、黑盒全一致、五带 5×PASS(plain 0px)+5×PASS(--compiled 抹零 0px)、
compile_diff 600 无分歧、cyc 哨兵 74451263 零漂移、bundle 重打包 smoke 442 双跑；
span 零新增重叠 mirror 基线 4 不变；h40 复测并集覆盖 99.16%（fz 97.53/lg 99.41）。

### 48 批（426/16，DEBT 8122→**7979**，划 143 块/155 指令）
bank6 $8164-$82F4 槽目标状态前置门/dock 族 17 例程（entities 214→231）：
slot_pre_state1_8164 / target_gate_stub_8172 / slot_pre_state0_8176 / target_gate_stub_8183 /
state4_bit5_gate_8187 / state4_bit2_gate_8192 / state35_classifier_8199 / typepos_table_81b7 /
state_write_table_81ca / typepos_mask_81df / timer80_state_gate_8207 / timer40_state_gate_822d /
window_state35_8253 / typepos_jsr_stub_8283 / window_state3b_8286 / state4f5x_classifier_82cb /
rts_lander_82f4。
**勘定 46 批遗留**：bank6 侧 JSR $81CA 站点落本 dock（phys $181ca），非 bank2 $081ca 同逻辑址例程，
46 批误记账已在台账修正。新增工具 workshop/tools/disph.js（按 phys 区间反汇编，取证用）。
闸门全绿 stage1 524280、IDIOM GATE 1688、五带 5×PASS(plain 0px)+5×PASS(--compiled 0px)、
compile_diff 600 无分歧、cyc 哨兵 74451263、bundle 重打包(27115758B) smoke 426 双跑；
span 零新增重叠 mirror 基线 4 不变。

### 47 批（409/16，DEBT 8310→**8122**，划 188 块/260 指令）
bank4 $81A7-$84C9 场景脚本命令处理族 16 例程（entities）：$80B7/$80BD/$80C0/$80C3/$80C7 跳表
派发（predprobe phys 窗 $101a0-$104d0 实证热入口 $80C7→$81A7(2450)/$80BD→$8236(1616)/
$80C3→$82ED(1616)/$80C0→$846F(1616)，其余入口=静态 JSR/跳表槽/分支·冷）：
script_cmd_81a7(A 命令：$869F/$871F 范围测 Y=2、$0371,x←$19|$80、型 3→$81CA 写 $0359/$0361)→
script_cmd_81d7(B 命令 Y=1，BCC 落 A 体中段 $81CA 透明落点)/script_cmd_8203($0422==2 门+
$85D3/$869F/$871F 双测→$43,x=#$6C)/script_state_gate_8279(状态门链 #$6C/#$1A 写 $43,x)/
script_swap_delta_82c2(位置换算 $2B-$29→$2F)/script_neg_delta_82ed(负位差 $29-$2B→$2F/$30)/
script_flagset_jsr_830a/script_state_switch_8318(状态切换机：$0361,x 低 3 位分发+835C 轮换写
$43,x∈{12,65,6A,6B,27,19})/script_tail_jsr89b3_8395/script_clear_ctr_8399/
script_clear_ctr_gated_839f/script_relocate_83b0(重生移位：表 $A138,y→脚本指针 $2F/$30、
($2F),4 对差、$04B0&4 门)/cam_delta_build_8425(相机相对差构建→$03AD-$03B2)/
pos_bump2_sec_8460/cam_pair_dist_846f(配对距测：$A597 已证+#$26 姿态写)。
共享子程 $871F/$85D3/$8507/$A597 已证；$869F/$8601/$8A2D/$8AE5/$8AAC/$89B3 未证出 span 透明；
表 $A138/$A597 出 span；尾 $84C9 精确接已证 rts_lander_84c9。
闸门全绿 stage1 524280、IDIOM GATE 1620、五带 5×PASS(plain)+5×PASS(--compiled 0px)、
compile_diff 600 无分歧、cyc 哨兵 74451263(新工具 cyc_sentinel.js 固化)、bundle smoke 409 双跑；
span 零新增重叠 mirror 基线 4 不变。

### 46 批（393/16，DEBT 8542→**8310**，划 232 块）
bank6 $842B-$86DE 槽目标派发/分类族 15 例程（语义模式层）：$842B 目标头($042E,x&$C0 分流)→
$8435 类型检查(停用写 #$06/#$08)/$845C 选择链(四分类器 CS 采纳 Y=#$11..$45，表 $84C0,x)/
$84B7 活跃门(JSR $85AA)/分类器四兄弟 $84C6(宽松 $65 型)/$853C(16-18)/$8564($12)/$8587(16-18 参2)/
$85AA 交战判定(过五关写 $43,x=#$4E)/共享子程 $85F9 候选门(1569 次热)/$860A 型掩码/$862A/$863B ID 测/
$8648 四元参数装载/$867B 成对距离方位测(43 块)。数据表让位 $84C0/$851C/$8618/$8663 四组。
勘误覆盖：$18588/$1867E 旧 STATIC-DATA 误判被 transition 实证为指令字节。**遗留**：本区 JSR $81CA
落 bank6 dock $181ca——43 批把 bank6 侧 JSR 站点记到 bank2 $081ca 名下，待双窗复审归属。
闸门全绿：IDIOM GATE 1556、五带 5×PASS、cyc 74451260、smoke 393 双跑。

### 45 批（378/16，DEBT 8680→**8542**，划 138 块）
bank5 $8000/$8026-$8195 生成(spawn)派发族 10 例程：$8000 跳表首项(JMP $8026，与已证 $8003 同表)、
$8026 派发头（存 X/Y、按 $07FF 六路分发：正→出生记录加载/0→清空复位/负值族）、$80AC 记录加载
（表 $8A00,x 出 span）、$80C9 优先级比较环、$80F6 提交、$810E 跳步、**$8116 出生记录初始化环
（最热 60.4K）**、$8167 APU 静默、$816C 复原尾（PLA×2 弹头存 X/Y + $07FE|=#$80）、
$8179 记录区清零（$0720-$07FF+RAM 向量 $07F0/$07F2/$07F3，落穿已证 noop_rts_8195）。
**predprobe 重大修复**：旧版直接拿 cpu.pc(16 位逻辑址)比 phys 窗 ⇒ 传 phys 窗恒 0 结果；
改为 cpu.physOf 逐步解析后匹配——同时根治 dual-dock 混读（44 批 $837F 存疑可复审）。
实证：唯一外部入口=$8000 JMP(1090 次/2 万帧)；$809D=$8503 子程 RTS 返址；$EC26 RTI 返址落窗（透明）。
$140ae 的 STATIC-DATA(pairReach) 判定被证伪为指令字节（LDA $8A00,x 中段），本批例程化覆盖不重记。
44 批存疑已勘：修复版 predprobe 双窗对跑——bank2 窗 $0c370-$0c3a0 两万帧 **0 转移**（全冷），
bank5 窗 $14360-$143a0 仅 4 条且全为已证 $8317 派发入已证入口 ⇒ "$837F 热链"系 bank5 已证区热度，
bank2 $8370-$8396 归③冷区通道（与 $A0FC-$A2A8 同案）。
闸门全绿：IDIOM GATE 1496、五带 5×PASS、cyc 74451260、smoke 378 双跑。

### 43+44 批（368/16，DEBT 8781→**8680**，划 55+46=101 块）
43 批：bank2 槽服务双尾块 $81CA(衰减尾：$0316,x LSR/$43,x|=#$80/$4A,x&=#$3C/$C7 钳 2，
入口=JSR×4(bank6)+已证调度段落穿+$8852/$85A6/$85E7 中段入)/$81F2(停用重启：表 $8240/$8254/
$8258 出 span——**前驱实证 $8241/$8244 表址被执行，表勿划数据**，入口=已证 $81F1 RTS 落穿+
$88D0 JSR)。44 批：bank2 $8343-$8417 槽初始化/服务尾块族 6 例程（A/B 初始化变体+服务尾
A/C+timer 清零块+B 冷尾；入口=已证 $80AD 派发+已证 $839D(bank5)出 span 落穿+$8317(bank2)
跳表；族内 JSR 全已证）。存疑让位：$8370-$8396($837F 热链)前驱来源疑 bank5 已证区（physOf
窗口混读），tail_a span 止 $836F，后批 predprobe 定 bank 窗再勘。
static_reach 重跑 h38：proven 5012/execun 4188/cold 2783/data 355(HOLD 1)——DEBT 结构刷新。
闸门两批全绿：IDIOM GATE 1433/1457、五带 5×PASS、cyc 74451260、smoke 362/368。

### 42 批（360/16，DEBT 8943→**8781**，划 162 块）
bank2 $9F30-$A0E8 收编 22 例程/2 域：**entities+17**——坐标平移四件套 $9F30/$9F4A/$9F64/$9F7E
（16 位对 ±$2F:$30|$2B:$2C，入口=已证 xf_pair 族 JSR）、$9F98 流倒计时+$9FB1/$9FB6 中段、
$9FBF 三连 JSR 桩、$9FC9 下限夹取、$9FD9→$9FF5 槽记录拷贝、**$A026 槽停用重置（JSR 扇入约 40
站点）**、$A03E/$A04C 方向镜像、$A056/$A060 玩家槽门（xrefs 显示 $834A 调用者系跳表字节假阳性）、
**$A073 模式 9 脚本流加载器**（$065D/$065E 双游标+终止符表 $A0B7 出 span，入口=已证 $800E）。
**scenemode+5**——$A0B6/$A0C5/$A0CB/$A0CE/$A0D7 场景脚本尾块族（$A0D7/$A0E1 体与 bank4 已证
main_slot_scan_a1d3 逐字节同构）。**重大勘正**：tilescan 把 _S 存根热区 $A0B7-$A0C4 记为
heat=0"数据"是假象——新工具 **tools/predprobe.js**（包装 cpu.step 记 pc 转移，2 万帧）实证
$800E→$A073→RTS 落穿尾块族是每帧热链（4931 次/带）。$A073 span 止 $A0B6 前、RTS 字节让位
scenestream_tail_a0b6 入口（RTS 与 PC 无关，透明语义一致）。闸门全绿 stage1 131072×4
（1346 桩+1425 黑盒）IDIOM GATE 1425 五带 5×PASS cyc 哨兵 74451260 bundle smoke 360 双跑；
h38 单带 fz 99.25/lg 99.18（并集 99.15 口径同前两批）；span 零新增重叠 mirror 基线 4 不变。

### 41 批（338/16，DEBT 9008→**8943**，划 65 块）
碎块收割批（15 例程/4 域，h36 top 单点+跳表落点+跳板区）：
entities+7——bank5 **slot_flag_clamp_82cc**（已证 $82CA BPL 未取落穿：流旗标 $02 bit6→
$079C,x=min($0794,x,$07A0,x)/bit7→#$FF 覆写/bit5→$0730,x|=#$04）+ **slot_hit_flags_82fe**
（第二入口=已证 $82CA BPL 取分支：槽<3 且 $0730,x bit7==0 → JSR 已证 $88AE；$0728,x|=#$30
落穿已证 $8314）+ 已证 JMPI 派发器 **$8317 跳表落点桩族 5**（表 $832C/$834A、idx00..$1D 已按
ROM 字节解出：$8368/$836D 直落已证 $829B、**$8379** 符号 8 位位移入 16 位对 $0754,x:$075C,x、
**$839D** 按调用者 C 短路进 $83A1 写段、**$83A1** $0764,x+=($00),y+$0728,x bit3）；
scenemode+1 **stage_gate_e8bit_800e**（bank2 $800E 四条件门 $C1=#$11/$3E 负/$4C&$C0=#$C0/
$0420=0 → $E8 bit0 置位+$0643 计数（为 0 时经 $C006 far 发 #$00/#$52）；$0643>=$0F → 清 bit0；
出口落穿已证 $8058）；banking+6 **bank2/bank4 的 $8000 三跳板各 3**（bank2 →$800E/$AD00/$A800；
bank4 →已证 $8020/已证 $A1C8/$BEC7——phys$10000 为全 PRG 第 3 热单点 14.1K）；
timing+1 **frame_phase_service_d039**（主帧环 $EDC6 每帧 JSR：$0660 相位门（热路径 9.4K 直接 RTS）
+ $065F/$00D2 双闸门 → $065E 钳位 0..2、$048F←表 $D092,y）。
首例**双 span 让位数据字节**例程：$D039 的表 $D092/$D093 与 $D094 RTS 同址混排 ⇒
spans=[[0x1d039,0x1d092],[0x1d094,0x1d095)]（shell 的 spanHas 多区间分支首次实战）。
工具修正：**segmap.js 参数解析**（--cold/--min/--top/--range 的值不再被误当 hist 文件，
修掉"最后一个参数被吞、其余值当文件"的老坑）。
闸门全绿：stage1 524280、IDIOM GATE **1337**（=1277+15×4）、五带 5×PASS、cyc 74451260、
smoke 338（双跑）。span 零新增重叠，mirror 基线=4 不变。
**冒烟口径修正**：旧 `_tests/_smoke.js` 测的是 `__DDJS` 接口——那是 legacy.html 的旧手作原型，
index.html 换成编译层后它一直在测错的页面（URL 已改指 legacy.html）。新增
**`_tests/_bundle_smoke.js <例程数> <秒>`**：真浏览器加载交付页 → 断言 bundle 就绪、
`__m.idiomInfo.routines` 等于期望值、rAF 真推进帧、无 JS 异常/无"引擎停止"/无 wild 桩命中；
以后每批的 smoke 数以此为准。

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

## 4. 下批候选（当前口径见上"### 58 批"节末与"热榜勘正"节；本节为 42-46 批历史口径，仅存"勿入"清单仍有效）
- **46 批主目标候选**：bank6 $842B-$86DE（17.0 万/258，勿入 $8739/$8759 后乱析区）、
  bank4 $81A7-$84C7（15.3 万/134）、bank5 $B2DD-$8000（11.5 万/501）、
  bank5 $83BB-$84CA（10.9 万/114）、bank4 $A92F-$B1EF（10.6 万/359）、
  bank7 $D6D0-$D83D（9.9 万/137）；h39 双带热图完跑（hotmap 20000 fz/lg）刷 segmap。
  bank2 $8370-$8396 已勘为冷区（45 批双窗对跑）→ 走③通道，勿再当热区收编。
- 42 批尾账：bank2 $A0FC-$A2A8 冷区 + $A073 冷路径（$A0FC-$A155 系）→ 走③静态通道或按需收编；
  $1a6c2 单块勘察仍在 HOLD。
- 勿入：$FCE1 自旋（永久否决）、bank6 $8739/$8759 后乱析区。
- 方法论（42 批新增硬经验）：**tilescan 的 heat=0 tile 不能证明"数据区"**——_S 存根热区
  会被切出 heat=0 碎 tile（$A0B7-$A0C4 冤案）。定 span/入口前用 **tools/predprobe.js
  <frames> <lo> <hi> [tape]**（包装 cpu.step 记 pc 转移）拿运行时前驱链，才是权威证据。
  同逻辑址多 bank 各一体（dual-dock 孪生），phys 才算数；新申 span 前照旧查 proven 注册表。
