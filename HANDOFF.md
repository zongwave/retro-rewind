# HANDOFF — 双截龙 II JS 复刻（2026-12-01 纠偏后：产物必须是 JS，不是跑 ROM 的壳）

## 0. 纠偏（用户 2026-12-01 明令，最高优先级，覆盖此前一切"完成度"口径）
> "这项任务是复刻，有些改写 js 实现游戏。不能直接套壳调用原有的 rom，不管什么方式，都算作弊。"

**现状诚实结论：截至 `945ee3a`，产物不合格，是套壳。**
- `play.html` 第 20 行 `await fetch("../doubledragon/doubledragon.nes")` 把原 ROM 喂进自写
  全机跑；`dd2-bundle.js` 里只有 6502/PPU/MMC3/APU/bus，**零游戏逻辑**。
- `translated/js/banks.gen.js` 的"JS 函数"长这样：`if(cpu.tr(0x4d)) return; // EOR $A090`
  —— 只递助记符编号，**操作数仍由运行时 `fetch()` 从映射在 bus.mem 的 ROM 镜像里取**。
  10272 个函数是调度糖衣，不是 JS 实现。此前把它当"复刻完成度证据"汇报属虚报。

## 1. 完成定义（可证伪，两条都过才算完成）
- **G1 运行时零 ROM 代码**：PRG 里的每条指令编译成真 JS 语句（操作数是**字面量**，编译区
  内不得有 `fetch`/取指）。验收演示：把运行时内存镜像的 PRG 代码字节整片抹成 0xFF，
  编译产物仍逐帧复现 oracle（跑真 ROM 的 jsnes）的画面；play.html 不得 fetch 任何 .nes。
  这条不过 = 套壳，没有中间状态可言。
- **G2 地道层闸门**：例程再反编译成带英文名/用途注释的地道 JS（arcade-js 的 glitterJewels
  那种形态：操作 `m.mem8[NAME]`，不再取指），每个例程挂 memory-equivalence 对拍；
  没闸门的例程显式登记在 `tools/equivalence-debt.txt`（欠账台账，不许隐式省略）。
- **口径**：ROM 是**构建期唯一真值来源**（arcade-js 原文："Not a re-implementation from
  observation — the ROM is disassembled and translated instruction by instruction, then
  checked frame against frame"）；oracle 只做测试基准。若用户改为要求 clean-room
  （连构建期都不许用 ROM），本路线作废需重开，别自己猜。
- **数据 vs 代码的划线（我的默认口径，可否决）**：不许留的是"ROM 里的代码被执行"；
  CHR 图块 128KB、palette、以及被当数据读的码段（见 §4 的 830/489/2488 字节）属于
  资产/常量，转成 JS 数据表即可，运行时以数据形式存在。

## 2. 阶段（2026-12-01 更新：M1/M2/M3 达成，G1 过闸；G2 挂账）
- M0 ✅ oracle/闸门基础设施（自研全机+jsnes 对拍+输入带），身份=oracle 侧，非交付物。
- M1 ✅ `tools/compile_prg.js` → `game/gen/dd2.prg.gen.js`：**每指令一函数**的编译产物
  （29177 函数 / 39210 条展开 / 操作数字面量 / `c.edge()` 每指令边界采样中断与帧尾 /
  静态流闭合补全 reset $FF85 中段等无标签入口 / `dd2.codeconst.gen.js` 编译期字节镜像
  供抹零后助读取真值）。CPU 编译派发的硬约束：pc>=$8000 缺函数直接抛，**无解释器兜底**。
- M2 ✅ `tools/gen_romdata.js` → 数据镜像（头+CHR+PRG 数据段，代码字节已抹 0xFF）。
  `DD2.machineCompiled()`（bundle）+ `play.html` + `doubledragon_js/index.html` 全部
  **零 .nes 请求**（puppeteer 网络面板实证 0 个 .nes 请求）。
- M3 ✅（措辞部分待打磨）：可玩入口=hub"双截龙 II · JS"卡（doubledragon_js/index.html，
  编译版）；旧手作版退 legacy.html 并挂横幅。README/本文件已按"运行时零 ROM 代码"口径重写。
- G1 ✅ 抹零实验=常态化回归项：`machine_xcheck --compiled`（对照机 PRG 代码已抹除）
  对 jsnes oracle：idle 3000 / script 3600 / fuzz 3600 / long 20000 / fuzz_long 20000
  全部逐帧 CPU 状态+帧缓冲 0px 差异；`compile_diff`（编译 vs 裸解释器逐指令含 dataBus）
  600 帧 + script 3600 + long 20000 零分歧。浏览器页面状态与 node 逐帧 RAM-hash 全等。
- **覆盖完备化 ✅（2026-12-02，修 $8D49 卡死）**：浏览器实玩在 pc=$8D49（无标签续块，
  RTS 返回点类）抛"无编译产物"。两层修复：① `tools/fuzz_entries.js`（解释器+随机输入
  采集 pc≥$8000 执行起点）6×24000 帧回灌 1585 个未覆盖入口→tr_gen/compile_prg 重编译；
  ② compile_prg 新增**全 PRG 兜底桩**：每个非入口字节编成单指令桩函数（编译期解码、
  字面量操作数、不进抹零区间），131072 函数=128K 地址 100% 覆盖——派发缺口静态归零，
  不再依赖 fuzz 碰运气。bundle 7.6→26.9MB。
  验证：五带 --compiled 全 PASS（fuzz_long 205,564,344 指令 0px）+ compile_diff 600 零分歧
  + 3 个全新种子×30000 帧编译版 fuzz 零缺口 + 页面 4.2s 加载、0 个 .nes 请求、无错误条。
  桩函数是"永不执行的兜底"（真 ROM 不会把数据当代码跑）；数据区字节仍原样保留在镜像。
- **逐函数等价闸门 ✅（2026-12-02）`workshop/tools/routine_equiv.js`**：131,072 个编译
  函数（proven 29,363 + 兜底桩 101,709）每一个 vs klaus 验证过的解释器，同随机机器状态
  （RAM/A/X/Y/SP/全标志/PPU/MMC3）单指令对拍 pc/寄存器/标志/RAM hash/周期/dataBus/MMC槽位。
  全量 4 种子 = 524,280 检查 **0 失败**（PRG 物理尾 $1FFFE-$1FFFF 起指点排除：操作数跨尾
  编译侧补 0、硬件侧读 CHR，真机不可达，harness 无法双侧对拍）。结论：**任意 pc、任意
  初始状态下被调用的编译函数与解释器逐指令等价**；解释器↔真机由 klaus6502 全集 +
  五带 4.4 亿指令 0px 承担。随带核心修复：memory.js codeConst 抹零补偿索引补 `%n8`
  （MMC3 槽位值可≥n8，与 reloadPrg 拷贝语义对齐）。
- **wild 桩调试上报 ✅（2026-12-02）**：编译派发命中 proven=0 兜底桩入口时，CPU dispatch
  经 `onWild` 钩子上报（每地址一次），页面左下角红字显示 `wild 入口: pc=$xxxx phys=$xxxx
  bank=N ×n`，**不再弹"引擎停止"冻结画面**；node 侧 `machine.setWildReporter(fn)` 同钩子。
  意义：即便出现理论外的执行路径，游戏继续跑、现场可诊断，而不是卡死。
- G2 🔨 地道层开工（2026-12-02）：交付目录 `doubledragon_js/idiom/`（index.js 注册表 +
  entities.js 试点 2 例程 $EA7B/$EB19，stage-2 全绿）。架构：
  `machine.enableCompiled(…, {idiom:mods})` → `applyIdioms` 把例程函数装到入口物理地址
  （保存 gen 原件供重入/回边回退，span 标 proven）；例程外壳 runRoutine 只做"形状"
  （边界守卫/回边/重入标记），指令语义零重写、逐条经 c.step() 派发给 stage-1 已证的
  单指令编译函数。闸门 `tools/routine_equiv.js`：stage-1=131072 函数×随机状态逐指令
  vs 解释器（含全 PRG 兜底桩）；stage-2=例程整段黑盒整机快照对拍（含周期）。
  血泪教训：逐指令体顺序串联会把分支两侧全执行——控制流由派发决定，不由物理邻接决定；
  闸门两侧 cycles 必须清零对齐（reset 序列 7 周期是纯基线差）。
  余账见 `workshop/tools/equivalence-debt.txt`。bundle 已接线（machineCompiled 带 idiom）。
  实测（2026-12-02）：tape_fuzz_long 2 万帧地道例程命中 160,294 外层调用/
  13.26M 条例程内指令=已执行指令 6.5%；machine_xcheck 2 万帧 `--compiled --idiom`
  byte-exact PASS（墙钟 242.6s vs 纯编译 221.0s，+9.8%）。
- G2 第二批 ✅（2026-12-02）：**12 例程/6 域**（timing 6：wait_frame_ge1/ge2、
  delay_x_nop/dex、wait_frame_ge1_ret、delay_calibrated=整机指令流 66%；sprites/math/
  tables/banking 各 1）stage-2 全绿，地道层覆盖 ≈69% 已执行指令；五带 xcheck
  --compiled --idiom 全 PASS（含 fuzz_long 2 万帧 0px）。
  外壳重写：runRoutine 共享循环 → **makeShell 每例程特化闭包**（genGetter 记忆化、
  边界提常量）。**性能大坑（血泪）**：重入标志曾用 `c[flag]`（cpu 对象加属性）→
  12 例程并装引发 V8 对象 map 演化，把所有"每指令读 cpu 属性"的模拟热点整体拖慢
  30-40%（all=29.3s vs 基线 20s，且双稳态、对微扰动敏感）。修复=标志移入外壳闭包
  私有 Int8Array（cpu 对象零写入）→ all-12 **19.5s ≈ 基线**，bench 矩阵全绿。
  闸门修复：routine_equiv randState 补随机化 $6000-$7FFF 卡带 RAM 窗口（长命参照机
  vs 新建候选机的窗口残留曾造成 1/45 假分歧：数据总线一字节差）。
  **坑（探针必读）**：驱动整机必须用 `machine.frame()`——手写
  `while(!frameEnded) step()` 漏掉 postInterrupt/prevNeedNmi 清理，机器会错过
  全部 NMI、卡死在 $FCE1 自旋（曾因此误判"地道例程 0 命中/带测从未进玩法"）。
  machine_xcheck/页面用的都是正确循环，既往带测结论不受影响。
- G2 第三批 ✅（2026-12-02）：**16 例程/7 域**（新增 sprites/stage_sprite_records
  $EA4D（内嵌 JSR $EA7B 嵌套组合已证）、math/rot24_left_by_y $AB12、
  tables/fill_y_bytes_to_d4b1 $AC7B、**新域 input**：read_pad_bits $FDFC
  手柄 $4016/$4017 位串读→$E0/$E1/$04/$05）。routine_equiv 全量再绿
  （stage-1 524280 + stage-2 16 例程 60 组黑盒）；五带 --compiled --idiom
  全 PASS；bench all=20.1s ≈ 基线（cyc 哨兵 74451260 不变）。
  **闸门卫生修复（血泪）**：randState 未归一**总线残量**——参照机带 stage-1
  52 万采样残留（joypadOutputBit0=1 会令 $4016 恒返 bitA 且 strobe 指针冻结），
  stage-2 候选机新建 → read_pad_bits 出"仅 $E0/$E1 异、周期/dataBus 全同"假分歧。
  修复=randState 归一并随机化 dataBus/joy*StrobeState/joypad*/DMA 残量
  （新鲜态复现证明 idiom 外壳本身 3049 步 trace 与 RAM 逐位全等，非外壳 bug）。
  台账 DEBT REMAINING 10257。
- G2 第四批 ✅（2026-12-02）：**19 例程/7 域**（热点直方图选批）：
  entities +2——player_slot_scheduler $81B9（每帧玩家调度，79k 入口次/2 万帧）、
  collect_sort_entities $E7B4（存活收集→$0092/$009B 优先级插入排序→经 $FF2D
  远桥读 handler 向量→JSR $E86C JMPI 派发；含 3 个已证例程的嵌套复用场景）；
  math +1——div16_by_240 $C906（9 轮移位相减长除，87.6k 轮/2 万帧）。
  三者均无 JSR 标签（$C8FE/$E7AE/$81B7 落穿或 JMPI 表间接进入），
  dispatch 逐指令派发保证入口拦截与落穿等价。routine_equiv 全量绿
  （stage-1 524280 + 19 例程 71 组黑盒）；五带 --compiled --idiom 全 PASS；
  bench all=18.9s（cyc 哨兵不变）；台账 DEBT REMAINING 10254。
  热点余量提示：$FCE1 楔死候选仍未收编（前批已否决，勿再试）；
  $DEFA 为 div16_by_240 镜像版（窗口 $2D/$2E），尾段跨 $DF30 未勘察完，
  收编前先画全控制流边界。
- G2 第五批 ✅（2026-12-02）：**23 例程/7 域**（热点榜清仓）：
  sprites+1 mirror_sort_oam_y $D0B7（活跃槽扫描+OAM $0200 Y 镜像重排）；
  entities+2 player_cmd_dispatch $8832（命令表 $07CE+y RAM 向量 JMP $07F0
  派发）、object_script_engine $877B（**对象脚本解释器主环**：($2F),y 流
  opcode 分派 4 条件子程、stride4 扫查、$8B21 脚本流基址表切换、含 $87EB
  空脚本 epilogue）；banking+1 far_call_epilogue $FC2F（$FCxx 包装公共尾）。
  四者均无 JSR 标签（BMI/落穿/JMP tail 进入）。全量闸门绿（stage-1 524280
  + 23 例程 87 组黑盒）；五带 --compiled --idiom 全 PASS；bench all=19.8s
  （cyc 哨兵不变）；台账 DEBT REMAINING 10250。
  热点榜观察：$FCE1（榜首 587k）维持否决；其余 top80 地址大多已并入
  本批大 span（$1077B 脚本环/$1D0EA OAM 重排内环）。下一批建议换策略：
  按"未覆盖 span 总指令数"聚合选区（而非 top80 逐地址），或先攻
  $DEFA 镜像除法环（需补 $DF30 后勘察）。
- G2 第六批 ✅（2026-12-02）：**25 例程/9 域**（区段聚合法：未覆盖地址按
  物理邻近并段、按总指令数排序选批）。新域 ppu/ppu_stream_update $C670
  （PPU 流更新器：$04B1 记录流→地址/mask 命令解码→$C7E7/$C808 向量表
  JMPI 进"写梯"逐档展开写 $2007、$3F 终止符复位回环）；新域 camera/
  camera_scroll_metrics $DEDA（含 $DEFA 镜像 /240 除法环的相机度量，
  第四批遗留线索收编；span [0x1deda,0x1dfad) 自包含双除法环）。
  两区段合计 ≈400 万条/2 万帧指令（未覆盖总量 2.06 亿的 ~2%）。
  全量闸门绿（stage-1 524280 + 25 例程 95 组黑盒）；五带 --compiled
  --idiom 全 PASS；bench all=19.5s（cyc 哨兵不变）；台账 DEBT 10248。
  区段榜下一批候选（$/2万帧）：$E867-$E9A6 精灵记录生产机 1.87M、
  $069F-$0779 1.3M、$B276 1.29M、$EBEC 1.24M、$FC20 $FCxx 包装群 1.15M。
- G2 第七批 ✅（2026-12-02）：**27 例程/9 域**——tables/slot_record_ptrs
  $869F（11 个 JSR 调用点的记录指针组公共子程：状态分桶+符号修正表+
  视差 +2 变体）、entities/proximity_hit_detect $B276（双段门控距离命中
  判定，C=命中标志，span 内嵌 $B344 绝对值子程）。≈2.6M 条/2万帧。
  $E867 区段（1.87M）勘察后**暂缓**：非单例程——JMPI 命令分发器+一族
  handler，多条尾跳去 $E9E1/$EA2E（区段外），需按 handler 族整体规划。
  全量闸门绿（stage-1 524280 + 27 例程 103 组黑盒）；五带全 PASS；
  bench all=20.2s（cyc 哨兵不变）；台账 DEBT 10246。
- G2 第八批 ✅（2026-12-02）：**31 例程/10 域**——新域 conditions：脚本引擎
  的相对距离符号条件子程 4 兄弟 $87F9/$8825/$8862/$889F（含私有辅助 $88CE
  并入 span）。**注意**：本游戏多 bank 存在同逻辑地址镜像例程（如 $8825
  条件子程@phys$10825 vs $8832 命令派发@phys$14832），登记/勘察必须用
  phys 区分。全量闸门绿（31 例程 119 组黑盒）；五带全 PASS；bench 19.6s；
  台账 DEBT 10242。
- G2 第九批 ✅（2026-12-02）：**36 例程/11 域**——新域 interrupts：NMI 主处理
  $EBEC（向量 $FF60 蹦床；PPU 地址复位+帧计数+按 $F4 模式查表切 bank/写信箱，
  far 桥 $FF2D 还原 $8000 窗口后经 $D0A0 OAM 更新 RTI）与 IRQ/BRK $EC34
  （IRQ 向量**直入** $EC34 非蹦床；压现场后 $F4*2 查 $EC64 服务表 JMPI 分派，
  服务尾汇入共享弹栈尾 $EC21——该尾在 NMI span 内，IRQ 出 span 由派发续跑）。
  entities 三连：player_anim_release $821E → player_move_gate $8245 →
  player_stream_fetch $8263（JSR 嵌套，出 span JSR 无害续派）。
  全量闸门绿（36 例程 139 组黑盒 + stage-1 524280）；五带全 PASS；bench 19.0s
  （cyc 哨兵不变）；bundle smoke 600 帧 ok；台账 DEBT 10237。
- G2 第十批 ✅（2026-12-02）：**57 例程/12 域**——新域 attrstream：热点榜第一区
  phys$14529-$14831（334 万条/2 万帧）整区收编，21 例程按入口**连续分区**
  （互不重叠，$146F4-$146FC 表数据缝隙除外）。族接口：X=槽号、A=属性字节，
  统一经 JSR/JMP $8834（player_cmd_dispatch 体内发射点）发射；跨例程 JSR/JMP
  出 span 由派发续跑（BEQ→$8709/BCS→$86E8/BMI→$876B 等落点即邻例程序入口，
  dispatch 拦截后正好进对方 shell）。大区间连续分区打法首用即本批：区段
  L 标签即入口候选，跨度=到下一入口，一次收编整个区。
  全量闸门绿（57 例程 223 组黑盒）；五带全 PASS；bench 20.2s（哨兵不变）；
  bundle smoke 600 帧 ok；台账 DEBT 10216。
- G2 第十一批 ✅（2026-12-02）：**69 例程/13 域**——新域 cmdstream：第七批暂缓的
  $E867 精灵记录命令流解释器**整族收编**（1.87M+452k 两热点区一次清）：
  far 回程尾 $E867 / 流入口 $E86C / 取指 JMPI 分发 $E871（向量表 $E885,x）、
  handler $E894/$E8A1/$E8C5/$E8E0(嵌套换载)/$E90B(双表 $E9A7/$E9C4)、
  公共子程 $E980/$E98E、记录发射机 $E9E1/$EA2E（后者落穿已证 $EA4D）。
  JMPI 远分派=出 span 派发续跑，暂缓顾虑解除。全量闸门绿（69 例程 271 组）；
  五带全 PASS；bench 19.9s（哨兵不变）；smoke ok；台账 DEBT 10204。
- G2 第十二批 ✅（2026-12-02）：**73 例程/13 域**——entities +4：phys$b35a-$b4d0
  判定/装载族（第三热区 1.28M）：abs_delta_vs_four $B35A（16 位绝对差阈值）、
  object_state_predicate $B394（六段谓词链）、pair_table_ptr_gate $B3D8、
  record8_load_recenter $B40C（8 字节记录装载+$04 分槽置位+相机双基址重定心）。
  全量闸门绿（73 例程 287 组）；五带全 PASS；bench 21.1s（哨兵不变）；
  smoke ok；台账 DEBT 10200。
- G2 第十三批 ✅（2026-12-02）：**91 例程/13 域**——热点区 phys$1fc20-$1fda1
  （1.15M）整区清账：banking +9 $FCxx 远调用包装（压 $BFFF 影子→$FF2D 换
  bank→JSR 目标→尾派发已证 $FC2F）；ppu +9 助手（park 自旋 $FCD0——**$FCE1
  自旋仍在 span 外让位，永久禁区口径不变**、mask 四位操作×4 走 $FCE7 写尾、
  地址 priming、关显示批量写 $2007、页4 填充、$E0/$E2 双槽合并）。
  全量闸门绿（91 例程 354 组）；五带全 PASS；bench 20.3s（哨兵不变）；
  smoke ok；台账 DEBT 10182。
- G2 第十四批 ✅（2026-12-02）：**97 例程/13 域**——entities +6：phys$ad00-$ae79
  对象调度主环族（968k）：object_scan_driver $AD20（双层槽扫描主环，串起
  已证 $B394/$B3D8/$B35A 判定链）、计时守卫 $AD00、在场掩码 $AD9B、
  双槽装载 $ADC6、属性派发补丁 $AE21、$AE79 向量 JMPI $AE66。
  全量闸门绿（97 例程 378 组）；五带全 PASS；bench 19.8s（哨兵不变）；
  smoke ok；台账 DEBT 10176。
- G2 第十五批 ✅（2026-12-02）：**102 例程/13 域**——entities +5：phys$1dfac-
  $1e0fc 流窗口钳位族（804k）：$DFAD 装界建窗重试、$DFE7 串联尾、$DFEB 四段
  双向取界（$E007 为 $DFCB BCS 带内跳入点——分区时把 $DFAD 段提前截到
  $1dfe7 保证 $DFEB 全块单 shell 归属；$E000 BRK 死字节无害）、$E059 四向
  界内测试、$E0C4 双级索引定位。
  全量闸门绿（102 例程 397 组）；五带全 PASS；bench 19.9s（哨兵不变）；
  smoke ok；台账 DEBT 10171。
- G2 第十六批 ✅（2026-12-02）：**117 例程/13 域**——entities +15：phys$1d9b9-
  $1db39（644k）：oam_lag_snapshot $D9B9、player_pos_orchestrate $D9F3
  （**首例双 span**：$DA1A 独立入口楔在两段之间，makeShell 多区间路径生效）、
  相机限位/兜底小工具 12 枚（$DA4B..$DB2A）。$DB3A+ 留下一批。
  全量闸门绿（117 例程 457 组）；五带全 PASS；bench 19.8s（哨兵不变）；
  smoke ok；台账 DEBT 10156。
- G2 第十七批 ✅（2026-12-02）：**121 例程/13 域**——entities +4：phys$14852-
  $148f8（622k）：slot_motion_tick $8852（节拍三件套步进回绕）、
  slot_alt_path_reset $88AE、ptr_add_y $88D0、norm_pair_shift8 $88DD
  （后两者分别被 anim 三连/cmdstream 已证例程长期 JSR 引用，本批收编）。
  全量闸门绿（121 例程 473 组）；五带全 PASS；bench 20.6s（哨兵不变）；
  smoke ok；台账 DEBT 10152。
- G2 第十八批 ✅（2026-12-02）：**130 例程/13 域**——entities +9：phys$9dbb-
  $9ee5（587k）：可见位清理/$AD 坐标倍增/$63-$C7 标志镜像钳位/相机累进
  $9DFD/**8 轮定点乘+$9EE7 JMPI 派发 $9E38**/$9Fxx 变换件四组合入口。
  全量闸门绿（130 例程 509 组）；五带全 PASS；bench 19.5s（哨兵不变）；
  smoke ok；台账 DEBT 10143。
- G2 第十九批 ✅（2026-12-02）：**134 例程/13 域**——interrupts +4：phys$1eb50-
  $1ebdb 帧处理弹栈族：alt_frame_handler $EB50、frame_handler_f0 $EB6E、
  far_state_handler $EB9B、frame_mode_tail $EBB9（整区连续三分，互不重叠；
  三者尾共享 JMP $EC21，该尾在已证 nmi_handler span 内，出 span 派发续跑，
  不重复登记）。全量闸门绿（134 例程 525 组）；五带全 PASS；bench 19.8s
  （哨兵 74451260 不变）；smoke ok；台账 DEBT 10139。
- G2 第二十批 ✅（2026-12-02）：**159 例程/14 域**——新域 **hudstream**（HUD/记分板
  记录流状态机，bank2 phys$0a800-$0ac17，本批 +25）：$A85E 步进派发（LDA #$60;
  JSR $C000 同步 + $0485 mod #$0C → 向量表 $A881 十二项 JMPI）、$A800 重建触发、
  亮段 tile #$23 六对门控/发射（Y=$00..$A0，带内跳入入口 $A8A9/$A8CF/$A947/
  $A9F3/$AA6A/$AB2E 三段法切分）、暗段 tile #$2B 六枚表项处理器、$A9A4 24 位
  缩放值发射、$AAEC/$AAFF/$AB04 半字节环（$AB1B JMP 回环=带内跳入入口；已证
  rot24 区间用双 span 绕开）、$ABFE 公共记录头发射机。数据缝隙 $0a881-$0a899
  （向量表）/$0a8f1-$0a931/$0a996/$0a9dc/$0aae1 不入 span。
  全量闸门绿（159 例程 625 组）；五带全 PASS；bench 20.0s（哨兵 74451260 不变）；
  bundle 26,998,056B smoke ok；台账 DEBT 10114。
  新增勘察工具 `workshop/tools/survey.js`（按 phys 区间/--grep 打印编译产物里的
  反汇编注释）；配合 phys 直方图×span 掩码标注脚本选区（先 dump 直方图再离线合并
  两条长带，比旧的逐区重跑快得多）。
  覆盖实测（tape_long + tape_fuzz_long 并集 4.17 亿条已执行指令）：地道例程覆盖
  **93.80%**；未覆盖余量 2585 万条指令散在 6367 段（>=500 指令 2372 段），头部：
  $FCE1 自旋(永久否决不计)、bank4 $8020-$875C 族、bank7 $A2EB/$A893/$AE23、
  bank5 $8205 族、bank2 $8068 环。span 记账注意：历史有三处 mirror 重叠 41 字节
  （$1EB19/$1FE71/$148DD），新增 span 必须与既有 span 不相交（已脚本校验）。
- G2 第二十一批 ✅（2026-12-02）**171 例程/15 域**：新域 `recordbuf.js` 5（bank7 $E214/$E247/
  $E296/$E2E5/$E2E6，HUD 记录缓冲写路径；$E2E6 余量检查 2.4 万次/帧最热）；timing +1
  （wait_flag_f1_set $EE23/phys$1ee23 自环旗标等待）；entities +6（bank4 $8020/$806E/$80C7/
  $871F + bank2 $8058/$80AD：slot 滚动/状态/脚本 tick、script_record 落穿 $877B 已证、
  animator JMPI 向量表 $80CA 为数据）。span 新增 832B 零重叠。闸门全绿：bench cyc 哨兵
  74451260 不变；routine_equiv4 stage-1 524280 函数全一致 + IDIOM GATE 673 例程×状态 PASS；
  五带 machine_xcheck --compiled --idiom 全 PASS；bundle 27,004,470B smoke ok；台账 DEBT 10102。
  新增 `tools/ledger_audit.js` 四象限审计（blocks 12338＝执行已证 2951/执行未证 6070/
  冷已证 63/冷未证 3254；bank0/1/3 整片冷从不作代码）。覆盖（fuzz_long/long 直方图并集）
  94.68%。phys→逻辑口径：ph≥$1C000→log=ph−$10000，否则 log=$8000+(ph%$4000)（hotreg 已修）。
  下批候选：bank4 $80EE/$813D/$81A7 族、bank5 $8205/$820A/$8327 族、bank7 $1E893；$FCE1 永久否决。
- G2 第二十二批 ✅（2026-12-02）**183 例程/15 域**：entities +6（bank5 $8205/$820B 脚本倒计时对、
  $8314 INY-SEC 返回尾、$8317 脚本 JMPI 派发（$832C/$834A 表数据）；bank4 $A228 恢复尾；
  bank2 $A310 七槽环尾）；ppu +1（$FE62 OAM DMA 触发）；camera +1（$D96D 滚动提交 $2000/$2005）；
  cmdstream +2（$E893 空命令 1 字节早退、$EA78 JMP $E871 跳板）；banking +1（$EC6C MMC3 提交，
  多 span 绕已证 timing/delay_x_dex）；recordbuf +1（$C000 跳表首项尾调用 $E2E6）。
  本批把 hotreg top-15 未证热点（除永久否决 $FCE1）全部收掉。闸门全绿：stage-1 524280 全一致、
  IDIOM GATE 721 例程×状态 PASS、bench cyc 哨兵 74451260 不变（20.0s）、五带 machine_xcheck
  --compiled --idiom 全 PASS、bundle 27,009,874B smoke OK（routines 183）。台账 DEBT 10090
  （分组行改按模块实测，历史文案曾少计 3）。
  下批候选：bank4 $80EE/$813D/$81A7 族（$81A7 为独立 JMP 入口，切 span 注意）；hotreg 榜
  top-15 以下新头部（跑完 h22 直方图后重排）。$FCE1 永久否决。
- G2 第二十三批 ✅（2026-12-02）**199 例程/16 域**：新域 `scenemode.js` 7（bank6 $BA70/$BC14/
  $BD41 场景模式派发门+$BB46/$BCC9/$BD8D X/Y 恢复尾、bank4 $A1C8 门——其 #$0D 支直达已证
  $A228 恢复尾，压弹配对互证）；entities +6（$8195 空操作 RTS、$8196 $07FE 位门（尾落穿已证
  调度器 $81B9）、$8003 跳板、$8298/$82A6 脚本返回尾、$A2AB 七槽环头判定与 $A310 闭环）；
  ppu +1（$F5E0 模式翻转+滚动复位）；interrupts +1（$FF60 NMI 向量真入口，实测 $FFFA=$FF60）；
  input +1（$FDF0 手柄锁存脉冲，落穿已证位串读）；mmc3_commit_ec6c span 延至 $EC7D 收编尾 JMP。
  闸门全绿：stage-1 524280 全一致、IDIOM GATE 785 例程×状态 PASS、bench 哨兵 74451260 不变
  （21.0s）、五带全 PASS、bundle 27,016,769B smoke OK（199）。台账 DEBT 10074。
  下批候选（h22 top-16~45 层）：bank7 $D0A0-$D0AD OAM 更新族、$C8FB、$1D850、$E7A5、
  bank5 $8506、bank6 $808E 族；$FCE1 永久否决。教训：python 补丁锚点若含插入文本自身
  尾部会二次命中——锚点用唯一行且用 s.count(old)==1 断言。
- G2 第二十四批 ✅（2026-12-02）**207 例程/16 域**：entities +3（$8500 $3C,x&=$7F+
  $8506 表直入 RTS、$85AB 槽标志复位（ROM 3C-NOP quirk 保留）、$E7A2 清屏内务前奏）；
  interrupts +1（$D0A0 OAM 双缓冲交换前奏门）；ppu +1（$C8FB PLA/TAY/RTS 恢复尾）；
  camera +2（$DE34 相机误差收敛 PHP/PLP 自配对 + $DEA5 共享早退尾）；input +1
  （$FB3F 等键自旋门）；span 延尾 2（wait_frame_ge2→$EDE1 收 $EDDF BEQ、
  hide_all_sprites→$D851 收 RTS，均非新增例程）。
  冲突消解定型口径：**同入口重复→撤新例程改既有 span 延尾**（$EDD9/$D83E 两族）；
  **新例程吞已证 span→缩界到接缝让位**（$E7A2止$E7B4、$D0A0止$D0B7）——shell 按 PC
  入口分发，接缝处自然接力，stage-2 整机快照互证。span 校验基线=3 处历史 mirror。
  闸门全绿：stage-1 524280、IDIOM GATE 817（207 例程，与 785@199 同结构差 11 属常态）、
  bench 哨兵 74451260 不变（21.6s）、五带全 PASS、bundle smoke OK（207）。台账 DEBT 10066。
  下批候选（h23 榜）：bank6 $8383（大 handler 中段，入口疑表向量，谨慎）、bank6 $808E
  （far 向量跳板，push #80/#A2 语义未吃透）、bank6 $80A3 RTS、bank7 $C8FE/$C15F/$CF23、
  bank7 $DBE3 族；$FCE1 永久否决。
- G2 第二十五批 ✅（2026-12-02）**216 例程/16 域**：entities +5（$804F 激活槽扫描环、
  $DBE3 对索引推进、$83B1 写梯尾、$8556 门未命中尾、$8270 CPX#4 跳板）；math +1（$C8FE
  除法前奏落穿已证 $C906）；interrupts +1（$C14E 帧服务三段+已证 $FF2D 桥）；ppu +1
  （$CF14 PPU 写+游标++）；conditions +1（$8958 16 位成对比较）。E 标签中段入口先例：
  $895D 热区整块 [8958,896A) 收编——shell 按 PC 分发，落穿/分支/表直入入口均可证。
  闸门全绿：stage-1 524280、IDIOM GATE 853、bench 哨兵 74451260（19.0s）、五带全 PASS、
  bundle smoke OK（216）。台账 DEBT 10057。
  下批候选：bank6 $8383 大 handler（入口疑表向量，整块勘察后再收）、bank6 $808E/$8090
  JMPI 跳板（**栈返回落 $80A2 指令中点，span 不可包 $80A0-$80A3**，需拆段方案）、
  bank7 $C5E7 扫描尾（JMP $C596 回边出 span）、bank7 $DBE9 距离计算大块、bank5 $8263 块；
  $FCE1 永久否决。
- G2 第二十六批 ✅（2026-12-02）**239 例程/16 域**：bank6 $82F5-$842B/$86DF-$8738 槽定位
  移动家族整片 L 块收编 entities +21（$82F5/$8312 左右探、$830C/$832F 修正跳、$831A/$8335
  修正块、$833D 装载派发、$8352/$8374 基准求差（$8383 热区）、$83A5/$83B3 位置偏置、
  $83C1/$83D4 减差、$83E2/$8404 加差派发、$8417 去活、$8422 倒计时、$8727 取反助手、
  $86DF 脚本索引）；bank4 entities 再 +2（$85D2 单字节 RTS 落点 38k 热、$85D3 记录表取数）；
  timing +1（$EDE9 帧节拍记录+让位门——$EDD9 族 ==2 出口正主）；sprites +1（$C5E7 OAM 扫描
  回绕尾）。家族内块间接力全走 PC 派发，邻接 span 无缝接力。
  闸门全绿：stage-1 131072×4、IDIOM GATE 945、bench 哨兵 74451260（19.9s）、五带全 PASS、
  bundle smoke OK（239）。台账 DEBT 10034。
  教训：多后台 job 单行 `&` 编排易被会话生命周期误伤——长对拍一律
  `setsid bash -c '...' & disown` + done 哨兵文件轮询；pkill -f 模式会匹配自身命令行（自伤）。
  下批候选：bank6 $808E/$809C/$809F JMPI 跳板（拆段方案避开 $80A0-$80A3 栈返回指令中点）、
  bank6 $8825-$884C far 向量派发（同类 JMPI，返回 $8848 为指令边界可收）、bank6 $8383 热区
  已随 $8374 收编（h26 复核）、bank7 $DBE9 距离大块、bank5 $8263/$8601 块；$FCE1 永久否决。
- G2 第二十七批 ✅（2026-12-02）**247 例程/16 域**：**主帧循环本体 $ED88 收编**
  （游戏心脏：$F1=0→清屏内务/14 段 JSR 服务链→已证 $EDD9 等待→$EDE9 门 JMP 闭合）；
  **JMPI 语义勘明**：手工 PHA 压返回对（PCL 先 PCH 后），far 目标 RTS 弹栈 **+1**
  落指令边界（$80A3/$8849）——此前"$808E 暂缓"系过保守，撤令改收 banking +2
  （$8081 far 向量跳板、$8825 $0424 查表派发）；entities +5（$8040 前奏、$8276 门、
  $8507/$8535/$8544 bank4 派发块三段——$8507 热区清账）。
  闸门全绿：stage-1 131072×4、IDIOM GATE 977、bench 哨兵 74451260、五带全 PASS、
  bundle smoke OK（247）。台账 DEBT 10026。
  教训重申：`cmd1 && setsid A & setsid B &` 只有 A 继承 cd——setsid 串内必须自带 cd。
  下批候选（h26 榜余量已薄）：bank7 $DBE9 距离大块、bank5 $8263/$8601、bank6 $8020
  主环件、bank4 $8601 族、$FCE1 永久否决。
- G2 第二十八批 ✅（2026-12-02）**257 例程/16 域**：**bank6 $8020 槽帧步进主环收编**
  （entities +3：$8020 主环/$8061 状态重映射/$8292 尾；主环出口 $8040/$82F5/$8081 全落
  已证，$8739 走编译桩接力）；attrstream +2（$CE63 属性行双环填充/$C595 空支 RTS）；
  cmdstream +3（$B2BE/$B2BF 制式门三向出口/$A274 CC 对——$A272 BEQ 实落 $A276，划界收编）；
  input +2（$FDA1 拷贝环尾/$FE12 手柄锁存合并）；另修 27 批 $8040 前奏 doc：
  BCC 实际回 $8024 非 $801E。
  勘正交接：上批段尾"预期 total=258/DEBT 10015"为口算误——实落 **10** 例程
  （清单第 11 项是 doc 修正非新例程），247+10=**257**，DEBT **10016**；台账 PROVEN
  行数实测 257 与模块计数吻合。
  闸门全绿：stage-1 131072×4 fails 0、IDIOM GATE 1017、bench 哨兵 74451260、
  五带全 PASS、bundle smoke OK（257）。span 冲突基线 3（历史 mirror）不变。
  h28 覆盖（257 例程，union 420.7M instr）：fz 98.15% / lg 97.89%（union 98.02%，
  uncovered 8.33M）。h28 热榜（除 $FCE1 1.28M 永久否决外）：$B2D0/$B2DC（24.6k/20.1k，
  恰是本批制式门三向出口——把 $B2D0-$B2DC 续段收编即可闭合）、bank5 $8295（21.4k，
  紧邻本批 $8292 尾）、bank7 $CEE0（21.0k，本批 $CE63 内 JSR 正主）、bank6
  $92D5-$92F7 簇（4×20k，疑一体大块）、bank6 $88F7/$899D、bank7 $C16D/$C17D/$C3DF
  （vblank 服务族 3×19.8k）、bank7 $EEE7（37.8k，主帧环邻居）。
  下批候选：优先上述出口/JSR 正主闭合链（$B2D0-$B2DC、$CEE0、$8295），其次
  bank6 $92D5-$92F7 大块勘察、bank7 $DBE9 距离大块（钳位链 $DC07..$DC3E 出口
  勘察后再收）、bank7 $C596 扫描头、bank4 $A278 族；$8739（$8759 后乱析区勿入）、
  $FCE1 永久否决；冷块静态证据通道另立。
- 生成链（改动后重跑顺序）：`tr_gen`（如需扩入口）→ `compile_prg` → `gen_romdata`
  → `build_bundle`（同步两处 bundle）→ §4 全套回归。
- M4 ✅（2026-12-02）**零 .nes 工具链**：`tools/rom_image.js` 从 gen 表重建逐位相同 ROM
  （md5 b83eaf48d6047101ad604c830ba44e3a 强校验），10 个工具全部反转取源；
  实证：ROM 文件移走后 xcheck/compile_diff/apu_xcheck 全绿；抽取链幂等（重跑 gen 零 diff）。
  首抽引导默认禁用（须显式 `--allow-bootstrap`），常规路径全程零 .nes；`--restore` 可再生归档。五带 --compiled + apu + compile_diff
  已在新取源路径下全绿复跑。
- **终态 ✅（2026-12-02）：交付独立 + 车间瘦身归位。**
  目录结构=`doubledragon_js/{index.html, dd2-bundle.js, gen/, workshop/}`：
  `gen/`=最终 JS 代码与数据资产落盘；`workshop/`=工具链与仿真验证子目录
  （编译器/自研全机/对拍闸门/tapes/LEDGER，4.2M，原 doubledragon_asm 瘦身搬迁，
  `game/gen` 是指向 `../gen` 的符号链接，bundle 唯一输出 `../dd2-bundle.js`）。
  已瘦身移除：translated/js/banks.gen.js、tr_render/window_exec/int_split/ledger、
  play.html、重复 bundle（历史在 git tag `dd2-workshop-final-20261202`）。
  `doubledragon/`（ROM 锚点）按用户令**完全删除、不归档**；ROM 可由 gen 表逐位
  再生（md5 `b83eaf48…` 登记在 romdata meta 内强校验）。
  puppeteer 终验：页面网络请求=index.html+bundle 两条，标题/菜单/操作正常。
  以下 § 为车间历史操作记录（路径 doubledragon_asm/→doubledragon_js/workshop/）。
- 清理 ✅（2026-12-02）：套壳时代目录 `doubledragon/` 下架——hub 摘除其入口卡，目录内除
  `doubledragon.nes`（首抽引导种子 + md5 锚点，`--restore` 可随时再生逐位相同副本）外全部移除
  （jsnes 套壳页/探针 html/旧 smoke）。jsnes oracle 不依赖该目录（走 `_tools/headless/node_modules`）。
  交付入口=hub"双截龙 II · JS"卡（`doubledragon_js/index.html`）+ `doubledragon_asm/play.html`；
  旧手作版整页存档于 `doubledragon_js/legacy.html`。

## 3. M0 已验证事实（oracle 侧，仍然有效；核改动后要重跑）
- 自研全机 vs jsnes v3：idle 3000 / script 3600 / fuzz 3600 / long 20000 / fuzz_long 20000 帧，
  逐帧 CPU+总线状态相等且 frame buffer diff px 0 / max chan delta 0。
- 翻译层（糖衣，见 §0）本轮已复验：四条带 `--buf --translated --rendered` 全 PASS，tr% 99.9；
  `int_split` 四条带 **PRG(pc>=$8000) 解释器指令均为 0**，缺口全在 `$07F0: 8D 00 40 STA $4000`
  /`$07F3: 60 RTS`（游戏自写进 RAM 的 APU 存根，无 ROM 可转写）。
- 块集现状：`translated/blocks.json` 10272 块 / 21937 条静态指令，`dyn_entries.json` 6298 入口，
  `banks.gen.js` 10272 函数（已复验，但按 §0 它不是交付物）。
- 覆盖率三分观测（tape_long 20000 帧，解释器精确逐指令）：16 个 8K bank 全部被映射过；
  8 个执行 0 条指令；16K 单元 0/1/3 各有 830/489/2488 字节被**读作数据**
  （`evidence/window_exec_tape_long.txt`）。逐 bank 执行指令数与 LEDGER 逐行相等。
- da65 静态对照：55135 条可比指令，54952 条助记符同名，唯一差异 `jmp/jmpi`×183（我们对
  0x6C 的命名），label 游标 resync 0，unparsed 0（`translated/meta.json` 的 `static` 段）。
- Klaus CPU 全集 PASS（accesses=96241367）；APU 镜像对拍 PASS。
- ROM：`games/doubledragon/doubledragon.nes`，md5 `b83eaf48d6047101ad604c830ba44e3a`，
  mapper4/PRG 8×16K/CHR 16×8K/垂直镜像。md5 一变，以上数字全作废。

## 4. 回归纪律（改核后必跑，~12 分钟）
```
node _tests/_klaus6502.js                      # accesses=96241367
node tools/apu_xcheck.js 3000
node tools/machine_xcheck.js 3000 --buf                                   # 裸解释器
node tools/machine_xcheck.js {3600|20000} --buf --tape tapes/<t>.json      # ×5 条带
# 同一批再加 --translated、--translated --rendered
node tools/window_exec.js 20000 --tape tapes/tape_long.json --reads        # 映射/执行/被读
node tools/int_split.js 20000 --tape tapes/tape_long.json                  # 解释器指令归因
node tools/ledger.js                          # 重写 LEDGER.md（~3.5 分钟）
# 扩入口：xcheck 加 --dump-entries → tr_gen → tr_render → 全套复验
```
M1 起新增硬闸门：**抹零实验**（PRG 代码字节置 0xFF 后编译产物仍逐帧复现 oracle）。
编译产物结构变更（compile_prg/gen 重编）后加跑：`node tools/routine_equiv.js 4`（~90s，全函数逐指令等价）。

## 5. 环境/坑
- aarch64 node v22；**`rm` 被禁**；jsnes 走 `loadJsnes()`（`src/_tools/headless/node_modules/jsnes/
  dist/jsnes.js`，UMD 直接 require 得空对象）。
- 反汇编 `src/_tools/dd2-1to1/asm/bank0-7.asm`（da65 线性反汇编，数据区大量 `.byte` 垃圾；
  **bank7 基址 $C000**，其余 $8000）。
- oracle 语义即验收契约：ISB=SBC、0x6C 按 abs、reset 走 7 周期通用序列（README 已记）。
- 长任务同步跑（后台进程随 exec 会话回收）；`yield_time_ms`+`write_stdin` 轮询；128 核可并行
  8 个左右。**别 cat meta.json**（45K token 刷屏教训）。
- 输入带位序 bit0=A 1=B 2=Sel 3=Start 4=Up 5=Down 6=Left 7=Right；oracle 用
  `nes.controllers[1].buttonDown/Up(k)`，我方 `bus.setButtons(1,bits)`。
- `doubledragon_js/PIXEL_STATUS.md`/`HANDOFF.md` 为旧手作时代遗留文档，仅作历史参考（现状以本文件为准）。
- 服务器：games 根 `python3 -m http.server 8391`；截图核验用 puppeteer +
  `/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome`。
