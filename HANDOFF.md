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

## 1. 现状（2026-12-08 b263 后：未拍榜 919/919 清零，DEBT 台账闭合）
- **905 例程/19 域**，DEBT **2181**(b121 勘正批回冲+1 后；b119 曾至 2180)（③通道累计划账 419 后；execun/cold 细分待下次 static_reach 刷新）。
  覆盖 h41（51 批后复测）并集 **99.19%**，单带 fz 97.65/scr 98.01/boot 99.36/lg 99.37/fzl 99.47——
  ①覆盖线 ≥99% 已过线并保持；未覆盖 426.3 万(h41)，其中 $FCE1 自旋 246.7 万永久否决 ⇒ 可达天花板 99.66%。剩余未证热变匀（无单点巨头，h37 top 单点为
  $a072 20.1K/$a370 15.5K/$18739 系 4×13.9K(乱析区勿入)/$144a3 13.6K/$81cd 13.2K）。
  热区质量散布无单点巨头($FCE1 自旋 127.7 万永久否决)；未覆盖段与候选以「热榜勘正」节为准。
- 分组：entities 414/conditions 7/ppu 38/camera 24/scriptcmd 68/statesvc 117/attrstream 26/hudstream 29/cmdstream 23/ppu 36/banking 25/camera 20/scenemode 43/attract 18/timing 17/interrupts 16/recordbuf 10/conditions 5/input 10/math 4/sprites 8/tables 3。
- 交付 `doubledragon_js/`：index.html+dd2-bundle.js(27.0MB)+idiom/(19 模块+index.js)+gen/；
  车间 `doubledragon_js/workshop/`（对拍闸门/tapes/LEDGER/rom_image.js 零 .nes 再生 ROM，
  md5 b83eaf48d6047101ad604c830ba44e3a 强校验）。GitHub zongwave/retro-rewind@main（2026-12-04 由 rom-rewind 改名，GitHub 重定向期内旧 URL 亦可达；SSH push 后 ls-remote 校验）。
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
  关卡/分支的散布码，单靠加长带无效。【12-07 勘正】poke-tape 工具线**早已建成**(b96 通道/b112a
  注入点 $34bit0/burst 链 0→12)，machine_xcheck 支持 tape.pokes/resets 双侧同帧注入；
  跳关实战带已录 l4/l6/l8/l10/l12+sweep L00-L08(40-bin 并集在册)。cold 残余(现 429)经抽样
  反汇编多为数据形态(指针阵/游程/交织 00)而非未触达关卡码——扩带收益有限，主通道仍是
  静态窗收割+ADR 裁定。
  按 41 批式 15 例程/批≈360 批、按 39 批式整区 26 例程/批≈210 批
  （工具杠杆 = idiom_bulk.js + tilescan.js；纯碎块收割不解决问题，优先整区）。

## 1.5 玩法突破（2026-12-05，本节优先级最高）
- **历史五带从未开局实锤**（全程标题画面）；已打通真玩法链路：
  菜单模板 = 5×Start@[1300,1330,1360,1390,1420]d4 → **Start@2700 选中 1P PLAY**（确认键=Start）
  → 剧情页每 400f Start 翻页 → **f≈3210 进 Stage1 街头**（$420=0x0b）。
- **$420=0x07 也是玩法态**（战斗中）；bot2 曾在 0x07 期误发 Start＝暂停干扰。
  游戏态判定 = $420∈{0x07,0x0b}。poke_modes 的 $422=1058 口径未验证，勿信。
- **手柄位口径**：控制器输入 bits=标准 NES(A=bit0…Start=bit3)；游戏内移位寄存器
  $E0/$E1 为反序位（A=bit7…Right=bit0）——wait_pad_fb3f 的 & $D0 门＝等 A/B/Start。
- **槽语义实测坐实**：占用=$3C,x bit7；**玩家=槽 0**；X=$80,x:$77,x、Y=$92,x:$89,x
  （lo 在 $77/$89，hi 在 $80/$92，stride 8，x=0..7；槽 7 常 0x80 非实体）。
- **tape_play1**（workshop/tapes/，60000f，纯控制器带，无 poke）：
  **machine_xcheck 60000f 全带 state+帧缓冲 0px PASS**（首个真玩法全长验证）。
  hotmap /tmp/v60/hm_play1.bin：对旧五带并集新增 680 phys 地址（bank14 514）。
  bot2 无脑游走只磨 Stage1——需反应式 bot（bot3：px=$77[0]/py=$89[0] 接敌+对齐+远近拳脚）。
- 截图输入 API 再次确认：m.setButtons(1,bits); m.frame()（frame 无参）。
- **bot 线收编+软锁取证（12-05 第一百零八批，工具已入库 tools/bot_play.js）**：
  - 收编 bot6-9 迭代为 `tools/bot_play.js`（推关策略+重开状态机+看门狗+hotmap 内建+
    tape 可直接进 machine_xcheck）。口径修正：hotmap ID 图 spans=raw phys 直接 fill（旧
    bot_play 的 bank 换算坑已删）。
  - **bot7/8 "卡死"实锤=原版行为非复刻 bug**：同带 machine_xcheck 全过（bot8 冒烟
    15000f state 级 PASS 含死亡序列）。真相=死亡流程中 $3C 占用标志不清零，旧 bot
    误判在局；out-of-game 检测+重开模板已能自愈（bot8 f14341 实测回局成功）。
  - **bot9（seed 11）首进深层区**：x16=712（相机大幅滚动，历史带首次）、B11 门口/梯子区
    （b103 待深带队列 $D882 相机族所在 bank14 窗大概率被拉入执行——hm_bot9 量化中）。
    终点=梯子中段**真软锁**（全实体冻结、无敌人、Start 无效、golden 同锁在 xc_bot9 验证中）。
  - **新工具线：reset-tape**（同日建成）：控制器无法复位 NES ⇒ harness 冷重启注入。
    tape JSON "resets":[F,...]：machine_xcheck 与 bot_play 双侧/本机在帧 F 步帧前 boot()
    冷重启，lock-step 语义不变（同 poke-tape 纪律）。bot_play 软锁证据链=看门狗全梯两轮
    (~28800f)无效 ⇒ 判软锁 ⇒ reset（≤3 次后截带）。wd 输入梯教训：短按 6f/24f 不够，
    爬梯脱离需 ≥100f 持续按住 ⇒ 改 100f/120f 周期，tier 时长 3600f。
  - **B11 梯子软锁=原版行为，证据链闭合（非复刻 bug）**：
    ① 解释器层 xc_bot9 60000f PASS + 帧缓冲 0px（冻结段含在内）；
    ② **bot 世界层 xc_bot9 --compiled --idiom 60000f PASS**（编译 613M 指令+901 例程
      执行环境 vs golden 零分歧，覆盖 f22102 后全部冻结段）⇒ bot 所见即原版所见；
    ③ 冻结帧 PNG md5 逐字节同（f23000≡f30000，连 HUD 都不闪）⇒ 硬锁非等待输入。
    tape_bot9.json 即"原版在此输入序列下软锁"的位级证据档。bot10(seed7) 60000f
    无软锁无 WD 完走（死 1 次 60f 自愈，x16=1006 深过 bot9 的 712），idiom_coverage
    均 100.00%。
  - **bot 线冷块产出实测已饱和**：bot9 新增执行仅 112 phys（全碎块无 ≥32B 段）、
    bot10 相对八历史带+bot9 仅 +29——两带把**已可达区**执行殆尽，cold 大头在从未
    到达的后期关卡/分支。⇒ 下一步不是继续调 bot 战斗策略，而是**跳关直达**：
    ①找关卡号 RAM 址（B11 楼层显示=nametable tile，反查写 tile 的脚本码→level 变量）；
    ②poke-tape 通道（b96 建成）双侧注关卡号→直落后期关卡录制。ROM 无 "053881"
    明文源码串（已扫），选关码若是数值比较需动态法找。
- bot_play.js 旧坑仍在：m.frame(inp) 错、IDp 换算错（spans 是 raw phys，直接 fill）。
  /tmp/v60/bot3.js = 反应式版（含菜单模板+CONTINUE 脉冲+槽位战斗），验证后可收编 tools/。

### b111（2026-12-05）墙 bug 结案 = 工具污染，非复刻 bug
- **f29027 pc$9518 死循环结案**：机制=enableCompiled(erase) 经 parseNes 的 subarray 视图
  **原地**抹共享 romBuf 代码字节；软锁/reset 的第二次 boot() 复用旧 buffer ⇒ golden 加载
  抹零 ROM、复刻侧代码段内跳表（bank6 phys$19516 JSR 链/$959E,x 族）读回 0xFF，
  reset+6 帧双侧 boot 即分叉（ramhash 全不同）。最小复现=400f 全零带+resets:[200] 必现；
  修复=machine_xcheck/bot_play 的 boot() 每次重取净 ROM（commit 3508266）。
  复验：墙原带（seed7 L0 含 reset@26278）修复后全长 **29100f XCHECK PASS**（wall 消失）。
  附带：f24775-26277 frozen-coords 段双侧逐帧一致 ⇒ 该输入流下冻结=原版行为，非 bug。
  推论修正：前一日 L00/L04/L06/L08 sweep 中途死亡、weap_probe 掉速同为此工件；已重扫。
- **三带入库验证（sub-agent Poincaré 产）**：tape_gameover(20300f: 5死×CONTINUE×检查点续关)
  与 tape_menu(17000f: 菜单/等待屏长停留) 全长 state 级 XCHECK **PASS**；tape_2p(11000f: 2P
  分支，槽1=不响应端口2 的 AI 实体=原版行为，P2 轨在 frames2 附加字段) 全长验证中。
  文档 /tmp/v60/sweep/tape_*.md。勘正入库：**本作无 Start 暂停菜单**；死亡屏按 Start=冻结
  毒键，只有 A 走 0x3→0x1→0x0 阶梯。
- Copernicus 武器取证线（已结案，报告 /tmp/v60/weapon_findings.md）：L0 武器带从未拾取
  到武器（stage1 前半无持久道具实体）⇒ 武器带 vs 21 基线新热 0（负结论）。产 5 个
  CANDIDATE（item_anchor_loader/obj_anim_retire_8ab5/atk_cmd_ring_8824/
  act_gate_e2c0_822d/item_spawn_81_82），均**未过闸门不入台账**。拾取判据两半已证
  （在场=$3C,x bit7∧类0xA0∧$C1,x∈{0x81,0x82}；离场=AND#$7F），"持握"字节未实证
  （候选 $044a,x/$45,x）。缺口=一段"走到物品旁按 A"的定向 tape（反应式 bot 进不了道具区）。
  教训入库：取证 tape 与复放必须同工作树快照闭环（跨日复放会因主线推进漂移失效）。

### b112（2026-12-05）真·墙 bug 修复 = applyIdioms 二次 boot 污染 shell gen
- **定性**：idiom 配置专属活锁（bot_wall4 确定性复现：tape_wall4_prefix，reset@26278 后
  f29158 frame() 永不返回；no-idiom 同带 PASS）。根因=`enableCompiled` 的编译表 M 来自
  **module-cache 共享**，同进程第二次 boot（reset-tape/bot 软锁重启）时 applyIdioms 把
  首轮装好的 shell 当"原件"存回 mod.gen（901/901 全污染，静态实证）；首轮从未被调用的
  shell 在次轮 memo 落 tainted gen→`gen(c)`=shell 自身 busy 秒回→护栏 65536 空转→pc 冻结。
  卡死 pc=$9518 恰为例程 **state52_release_9518**(entryPhys 0x19518) 的入口——reset 后
  stage-init 首次进入即卡。与 b111a 是两个独立 bug（b111a=ROM buffer 抹零；本批=shell 污染），
  巧合同址纯属同一 code 区（$9516 JSR 链附近）。
- **修复**：shell 打 `__idioShell` 标记；原件挂 `fn.__idioOrig` 随迁，二次 boot/重入 dup-entry
  （同入口两 mod：0x148dd、0x1d9b9）都从旧 shell 取回真原件。页面路径不受影响
  （index.html 每次加载只 machineCompiled() 一次；游戏内重开=6502 软复位不经 applyIdioms），
  但重建 bundle 随交付（防御未来同上下文重建机）。
- **验证全绿**：快闸 2882f（含原卡死帧）PASS；**全闸 tape_wall4_prefix 29160f state 级 PASS**；
  routine_equiv 131072×4+IDIOM GATE 3571 全对；bench cyc **74451260**（旧 bench 口径，
  与 HANDOFF 一致；cyc_sentinel 口径 74451263）；五带 {play1|script|fuzz|long|fuzz_long}
  --compiled --idiom 全 PASS；bundle 重建+双跑 3000f 确定性 PASS。
- **教训入库**：凡"编译表/idiom 表"经 require 缓存跨机器实例共享，任何"保存原件"动作必须
  幂等防重入；多 boot 进程=一类必测场景（reset-tape 已覆盖输入通道，本次补 shell gen 通道）。

### b113（2026-12-05）静态批入账：DEBT 2475→2301（净新划 60 窗/174 块/607 条）
- Descartes 产料（/tmp/v60/b113_material.md）+主会话**六路独立复核**全绿：
  ①audit 对账(块 phys/大小/条数逐窗) mismatch 0；②台账精确 phys 撞车 0；③idiom proven
  span(873 段)重叠 0；④27 hist bins(21hist+武器 4+sweep L00/04/06/08)窗内逐字节全 0；
  ⑤gen 反汇编注释真指令站点 1707 个 JSR/JMP/BIT，按同 8K-bank 语义解析**硬入口 0**
  （跨 bank 同逻辑址宽命中 20 窗/77 次=镜像巧合，b110 口径不记；例 TBL-6060：bank4
  phys$08369 处 JSR $A060 在 bank4 语境解析落 phys$0B060 非本窗 $06060；TBL-27EA 同型）；
  ⑥归类描述 60/60 齐。
- 台账 60 行插 FILL-7294 后、DEBT 尾行前；尾行 2475→2301 加 b113 说明。纯静态划账，
  不动代码不动闸门（b110 先例）。
- 坑入库：gen_disasm 注释 phys 为大写 hex（`phys $005E2`），站点正则须 [0-9a-fA-F]，
  否则漏站点（首版正则 [0-9a-f] 少计站点）。

### b113a（2026-12-05）过关跳关链取证结案（sub-agent Aquinas）+ 配方带入库
- **配方（jsnes golden 实证）**：战斗模式帧边界写 `$34=$01`（游戏自身过关生产者 `$18DCD/$192D2`
  写的同一位）→ guard arm(`$948f` 低频调度) 置 `$34|=$10`+`$063F=#1` → bank7 到期服务
  `phys$1D73D` `ORA #$80` 使 `$063F` 变负 → `stage_advance_94a7` 自走（`$94CE` 比对
  `$0422 ≠ TBL-94E4[$0435]`→`INC $0422`）→ `$94FE stage_init_chain` 初始化下一关。
  golden 实测 `$0422: 0→1→2`；golden vs DUT 两次跳关事件序列逐帧 diff 空。
- **b112a 卡点闭环**：直 poke `$063F` 必被吞=14 个 STA 写者+guard arm 支同指令流重写 `#$01`；
  唯一稳定注入点=$34 bit0。直写 `$0422` 被模式门吞（b112a 负结论）同因。
- **入库**：`tapes/tape_advance_p1.json`（poke-tape，f4000/f5500 两次 poke）+
  `evidence/advance_findings.md`（生产者/消费链全表+配方时序）。独立复验
  machine_xcheck 7500f --compiled --idiom **PASS(state)**。
- **热勘**：本带 hotmap idiom_coverage **100.00%**，对 29-bin 基线 hma 差分 cold 新热 **0**
  ⇒ 过关链全程已被 901 例程覆盖，0 新欠账线索。价值=配方打通 Stage2+ 合法注入通道，
  后续 bot 长带（过关后再打）是 level2+ 引擎活代码取证的正路。

### b113b（2026-12-05）TBL-7E7A 复议裁决：采纳入账，DEBT 2301→2295（6 块）
- 裁决依据（主会话独立复验，非采信原提案自证）：①b104 旧否决的三处静态 JMP 站实字节
  亲验——phys$0BDF8 `4c a8 be`=JMP $BEA8、phys$0BEA5 `4c b2 be`=JMP $BEB2（两处同 bank5
  自身落点）、phys$10006 `4c c7 be`=far-桥 JMP $BEC7，均不落本窗 phys$07e7a-$07e86；
  ②六路复裁全零：audit 对账 0 mismatch/台账撞车 0/idiom span 重叠 0/**30hist**（较 b110
  的 21hist 多 9 bin，含 L 带与 advance 带）窗内逐字节全 0/gen 真站点硬入口 0 且该窗
  宽命中 0/归类齐；③窗字节 `41 54 55|05×8|17 00` tile 行形态低熵自洽。
- 坑入库：b114_review/entry_check.py 曾 exec 旧版 b113 review_main（参数化失效）——
  第一轮 7E7A 结果作废重跑。复核脚本改动后必须用已知物料回归一遍。

### b114（2026-12-05）静态批入账：DEBT 2295→2240（55 窗/55 块/562 条，全单块窗）
- Russell 产料 + 主会话六路独立复核全绿（不采信其预跑）：audit 对账 0/台账 phys 与
  idiom span 零撞/**30hist** 窗内全 0/gen 真站点硬入口 0（宽命中 8 窗 17 次=镜像巧合）/
  归类 55/55。三批（b110/b113/b114）**块级字节集互证零重叠**（1936/1140/1212B 两两交 0）。
- **采纳其勘正**：台账行只记主 phys ⇒ 多块窗尾块对未来批"按台账精确去重"不可见。
  已勘正（commit a9996f6）：b113/b110 非连续多块窗补 `块 0x…` 注记 54 行；b110 摘要
  [a:n] 数字不可靠，按块起点+窗口端点重推块大小后 61 窗全部对账通过（且 b110 窗均连续
  块，无实际盲区）。**终审遗留**：旧批(b107 前)29 个 K>1 行源料已失、块界不可复原，
  终审时按 blocks.json+hist 证据闭合（登记于 §终审项）。
- 产料侧 bug 留档：phys→log 奇偶式曾写反（55/55 survey 对账后修正）；窗头 NB=块字节和
  ≠跨度，claims 区间近似会在尾块造双计陷阱（本批自拦 21 处）。

### b115（2026-12-05）Stage 2+ 实战长带 3 条入库（过关配方 × 反应式 bot；Ohm 产带+主会话独立复验）
- 3 条带全部 machine_xcheck **PASS(state)**（主会话平行复跑同判）：advL2 50000f（3 poke，
  $0422 0→1×3）、advL3 60000f（12 poke，六段推进）、advL4 60000f（burst 链 **0→1→…→12**
  直上弧终点，历史 bot 全卡 x496 墙，L4 maxX=1006）。Stage 2+ 实战帧合计 ~69k。
  热勘：coverage 100.00/99.98/100.00%（901 例程）。
- **事件门教训入库**：bot 实战段 mode=$00 guard 从不调度——定时 poke 死路，须事件门
  mode==$07 入口窗（24-52f）内 burst；死亡 CONTINUE 把 $0422 写回 0。合法链直上 12 不
  复现 b109 KIL（KIL 只属直写越界值）。
- **差分新热**：30-bin 基线上新热冷块 4——$1a6c0(1B RTS,**勘正：是 far-RTS 弹跳落点非
  数据**，advL3 实测执行 567 次，b90 RTS 落点先例，已剔出 TBL-1A6C0 窗归活码落点队列，
  DEBT 2240→2241)/$1bcda(7B)/$1bd1b(7B)/$1bd92(8B)；hotreg 首现未证热段 119,915 instr/
  46 runs，集中 bank13 `log$ACDA-$AD34` 族（top $1BCDA 15.8k instr）⇒ **b116 起活代码角
  的正面目标**（Stage 2+ 引擎服务体）。
- 入库：tapes/tape_advL{2,3,4}.json + evidence/advL2plus_findings.md（bot 补丁工具留
  /tmp/v60/b115/）。热基线自本批起 **33 bins**（+hm_advL{2,3,4}.bin）。
- 长跑纪律补条：`A && setsid … &` 整链会被会话回收杀，setsid 必须独立成句。

### b116a（2026-12-05）例程批：Stage2+ 新热段 3 例程转正（pause_door_bcda/pause_latch_bd1b/spawn_timer_arm_bd92），DEBT 2241→2237
- b115 差分出的 4 个执行未证块全部转正（exec_unproven 4→0，ledger_audit 复核）：
  $BCDA 门链（mode2 出界支，advL3 $1bcda 15.8k instr）、$BD1B 落穿体（双入口=
  $BCDA 门链 beq/bcs 站，先例 $D538）、$BD92（b99 预告的 mode9 定时重备支转正）。
- 语义：$BCDA/$BD1B 成对备/解臂（$039D #$81↔#$82，音 #\$51/#$50，$0480=#$83、
  $0481 |=#&$80、$039C #$FF/#$00）；$BD92=$0490+#$12 后走已证 $BD8D 尾。
- 904 例程/19 域。全闸门链（routine_equiv 4 + bench cyc 哨兵 + advL2/3/4 长带 +
  五带 xcheck + bundle+smoke）见 /tmp/v60/b116/gates.log。

### b117（2026-12-05）静态批入账：DEBT 2237→2190（47 窗/47 块/408 条，全单块窗）
- Newton 产料+主会话六路独立复核全绿：33-bin hist 全 0/audit 0 mismatch/台账与 idiom span
  零撞/b107 四簇与终审 28 行零触碰。**口径升级**：入口 oracle 改 code.ranges 线性解码真边界
  （1673 站，取代 gen 注释子集 260 站——后者漏已证 span 续体站点）；硬入口(同 bank)=0，
  宽口径(同窗类异 bank) 8 窗 22 次判镜像接受（hist=0 佐证，b114 先例）。
- **TBL-E278 剔出转挂起**（宽口径队列）：已证 scene_gate_a1c8 续体 phys$121d8 JSR $a278 与
  窗同 8K 窗类，映射期打靶风险高于同批他窗；随 b118 板测热化再裁。
- 冷池枯竭信号（Newton §5）：单块 ≥4B 冷池取 48 后剩余以高熵/码形/家族挂起/微碎片为主，
  **b118+ 静态批转"家族专项裁决"**（banke 死码族/bank7 掩码 ramp 带），散窗搜刮收益递减。
- 产料证据：workshop/translated/claim_proposals_b117.md（放弃 98 项点名+两条机器化巧合规则
  dup-word-run/rep-byte-artifact）。

### b116b（2026-12-05）例程批续：$A6C0 单 RTS 落点转正，DEBT 2190→2189；exec_unproven 清零
- b115 勘正队列的 far-RTS 落点 $1a6c0 转正（rts_lander_a6c0，timing.js，905 例程）：
  双入口=attract 服务 beq 直返支 $A6BB + far-RTS 弹栈落点（advL3 567 次）。
  ledger_audit 执行未证 1→0——**全部被带测执行代码已 100% 例程化**。

### b118（2026-12-05）家族专项批：DEBT 2189→2183（6 窗/6 块/66 条）+ banke"死码族"纠误
- **家族 A 纠误（0 划账）**：b117 §4-C"banke 死码族挂起"定性证伪——窗区是 $D420
  motion_dispatch 的 jmpi/TBL-D446 动态派发面（Linnaeus 抓到 phys$1c003 真边界
  `JMP $d652` 硬入口+1dcdb JSR 落块身=块界误析）；13 候选个体 hist=0 但"冷≠死码"。
  挂起理由改判"动态跳表区勿动"。**终审项 5**：按跳表目标全量反查历史 STATIC-DATA 划账。
- **家族 B 解除挂起**：bank7 ramp 字母族 5 窗（E7D3/EE18/EE74/F0AE/F19E，−$08/−$01 等步
  + 窗类内 BE 自指互证）+ bank0 R2 周期带 TBL-6E0。挂起 5 项点名（e8ff/f008/f1b0/df9f
  E278 型偶数落点打靶风险+20a4 三态不可判别）。E278 维持挂起（sites_real 无新站点）。
- 证据：workshop/translated/claim_proposals_b118.md（含 blocks.json 0x1f110 索引字节漂移
  登记→终审项 6：blocks.json vs ROM 全量 hex 对账）。
- 双 sub-agent（Newton 后续 Linnaeus）独立同结论；主会话六路+加强 oracle 全绿后入账。

### b124（2026-12-06）事故结案批：wild 入口刷屏（用户实机 Stage1 末屏战斗）
- **根因链**：da65 把两段活码标成 DATA → 不在 blocks.json → 不进 __proven →
  compiled 派发落 wild 兜底桩（单指令 JS 桩仍逐位正确，故画面正常但面板刷屏）。
  岛1 $1914B-$19279（胜利/场景初始化族，JSR $9222@0xf5ad 真指入）；
  岛2 $1CF31-$1CF62（far-call 存/复寄存器辅助，入口 $CF31/$CF3C，$cf33/$cf36/…是错位进入的连锁上报）。
- **修复**：两岛按 TERM 切 33 块/156 条并入 blocks.json（12338→12371），compile_prg 重建
  （islands 现 proven+真函数，131072 函数，ranges 1293→1291）；index.html wild 面板改左上角
  单行徽标（⚠ N 处+点击展开+console）。**注**：b121 的 712 终局判据基线不含这 33 块
  （新块=活码已译，非 STATIC-DATA 候选，勿并入 712 口径）。
- **立规**：新增常驻不变量审计 `tools/proven_closure.js`（static-reachable(过近似)∖__proven 必须为空；
  根=向量+全部 blocks 指令起点+idiom 入口+dyn_entries；jmpi 触发表口径展开；SUSPECT 启发=
  码形干净+连读撞 TERM+邻密≥0.5）。当前 SUSPECT 队列：$ac17-$ac6f(bank5, 无静态入口/零动态命中,
  疑死码变体)→b125 按宁滥勿漏并入。用法：`node tools/proven_closure.js --min 24`，exit2=有疑似岛。
- 闸门：routine_equiv 3587 黑盒全一致 / cyc_sentinel 74451263 / 五带+advL2/3/4+wall4_prefix 全 PASS
  / bundle 27.4MB smoke 双跑 PASS 零 wild。commit e2261f2 已 push。

### b125（2026-12-06）宁滥勿漏并入批：$ac17 岛
- $ac17 岛研究结案：bank5 phys 0xac17-0xac6f（无分支、rts@ac6f、$AC71 起为数据不译）；
  全 PRG 无 JSR/branch/vector 入口、dyn_entries/日志零命中→疑死码变体，按 b124 立规并入。
- blocks 12371→12372（1 块/46 条），blockcheck 零漂移，compile_prg 重建（proven 29565、
  ranges 1291、131072 函数）。全闸链绿（routine_equiv 3587/cyc 74451263/五带+advL2/3/4+
  wall4 全 PASS）+bundle 27.37MB smoke 双跑零 wild。proven_closure 复跑 SUSPECT=0。

### b123（2026-12-06）静态批入账：冷区收编 98 窗/120 块/1036 条（d4ba3ce 已 push）
- 产料 cand_clusters 712 块→106 候选窗；第三方复核脚本 b123r/verify_indep_b123.py 六路终审，
  主会话逐项裁决后 98 窗全绿入账（DROP 8/SHRINK 8/F 复议采纳 15 窗 $96-99 族/
  别名规则修正 hint 正则 0x?→(?:0x)? + MAN += TBL-959B/TBL-986B:b12）。
- 证据=workshop/translated/claim_proposals_b123.md；台账 +98 行，DEBT 2181→2061。
- **口径发现**：claims∩__proven 重叠属预期（__proven 含 STATIC-DATA 误析块），真不变量=
  claims∩idiom span（lane C）。712 复现口径=冷区(hist 全0)∩未覆盖(idiom span∪台账 phys$ 行，
  win-only 行不做覆盖)；固化为 **tools/final_debt.js**（b121 脚本未落盘，存档 712 vs 复算
  714/717 差=b124 岛+勘正边界粒度，注记在工具头）。b123 后=597。

### b122（2026-12-06）挂起解除批：TBL-E278 转正（bb48a2e 已 push）
- probe_e278_all：31 带站点 phys$121d8 执行 290471 次，$A000 槽映射观测 9 种**从未含 b7**
  ⇒ b117 宽口径打靶风险排除；1 窗/1 块/4 条入账，DEBT 2061→2060，判据 597→596。
  终审项 4 闭合。20a4 hits=0 不构成证据+形态三态不可判别→维持挂起。

### b126 预研分诊（2026-12-06，未入账）：冷池确认枯竭 + final_debt 粒度注记
- 596 冷块→422 簇；≥24B 簇仅 21（59 块），余为微碎片（Newton §5"枯竭"判确认）。
- 21 簇再排除后真候选 ≈30-40 块：岛排除（b5 $ac17 / b14 $1CF31=b124-125 已译活码，非
  DATA 候选）；已账但 win-only 行不做覆盖的假性残余（b15 $E361/$E497/$E4BF∈TBL-E2FA/
  REC-E388 固定窗 phys 唯一可导；b9 $BD5D∈PR5C；b12 $8F84=TBL-8F6D 划块点——沿 b123
  DROP 裁决，不入 b126）。优质簇=$bbaa(b1 uniq6 ent2.55)/$bc9a(b11)/$9f5e(b10)/$9e8f(b6)。
- 结论：STATIC-DATA 散矿基本采尽；596 主体=微碎片+高熵存疑+b124/125 已译待 G2 晋升的
  活码冷块（final_debt 粒度注记已含 +3 岛块）。下一步重心转 G2（idiom 晋升+jmpi 面）与
  武器线定向带，静态批降级为搭车小批。
- 待办工具化：final_debt.js 可对固定窗($C000+)win-only 行机械导 phys 消歧（消 b15 假性
  残余 ~4 块），低优先。

### b126b（2026-12-06）wild 家族收口批：bank14 scroll-park 六例程转正（语义模式层）
- **proven_closure 口径勘正（非漏洞）**：$1cf83+ 家族"未报告"根因=reached[] 只涂指令起点字节，
  操作数字节不涂 → 入口 stub 碎成 1-2B 区被 --min 吞；jsr 可达链路实测无洞（$19195→$1cf83 均
  reached=1）。修复=解码循环全涂指令跨度 rs[]，区域检测改用 rs → 家族如实显形为
  $1cf83-$1d038 整区 182B（SUSPECT 启发仍不标=区首连读 4 撞 TERM，可接受，可见性已恢复）。
- **并入**：blocks $1cf66(共享尾 12)/$1cf83(4)/$1cf8c(2)/$1cf91(17)/$1cfbb(4)/$1cfc4(30)/$1d00c(21)
  =7 块/90 条（blocks 12372→12379），blockcheck 0 mismatch，compile_prg 重建（proven 29643、
  ranges 1290、131072 函数）。
- **语义模式层**：scenemode.js +6 例程（46→52）：scroll_park_mode4_cf31 / run_cf3c /
  clear_cf83 / test_cf8c / mode2_cfbb / wide_cfc4。语义=$0644:$0645 park 坐标对 ↔
  $d0/$d1/$d8/$d9(+$d2/d3/da/db) 借道现场 + jsr 已证 $c14e；调用者=岛1 cmd_* 派发与
  $18bcf-$18c5b 热例程系（执行期 $C000 窗=b15，b14 侧全冷——五带/wall4 不覆盖，靠静态+
  真机 wild 取证双向坐实）。
- **口径**：新块=活码已译，非 STATIC-DATA——DEBT 2060/判据 596 均不变（沿 b124 注记）。
- 闸门（b126b2_gates.log 全绿）：routine_equiv **3607** 黑盒全一致(3587→+6 idiom 多状态−消重)/
  span_audit 0 跨域互撞/cyc 74451263/五带+advL2/3/4+wall4_prefix **9/9 PASS**/
  bundle 27.38MB 冒烟双跑 PASS 零 wild。proven_closure 复跑 SUSPECT=0 且 $1cf83-$1d038 区闭合。
- **附带存量勘正（span_audit 首跑抓出）**：新工具 `tools/span_audit.js`（六路终审 lane C 常驻化，
  跨域 span 互撞=硬闸 exit1；同域门/体对、共享尾入口共点、$148dd dup-entry=软报先例）。
  ① camera.scroll_commit_alt2_d99b 单 span 吞了独立例程 $D9B9 → 拆 [[1d99b,1d9b9],[1d9e2,1d9f3]]
  （死岛吸收语义不变，doc 更新）；② $1d9b9 双域双账（camera.scroll_latch_shadow_d9b9 ≡
  entities.oam_lag_snapshot）→ 删 entities 侧（无入口证据引用），entities 例程 414→413。
  审计现势：例程 910/spans 923，跨域互撞 0。
- **final_debt 勘正+车道 3（搭车，不入台账不算 DEBT 抵扣）**：①prov 正则惰性截断 bug——多段
  span 只解析首段，低估覆盖 430B（判据虚高 3）：`spans:[...],\n  doc:` 锚定修复；②新增固定窗
  车道：STATIC-DATA **win-only 且 win≥$E000** 行机械导 phys=0x1E000+off——MMC3 双模式 $E000
  恒=末 bank(b15) 无歧义（$C/$D mode1 可换 bank，维持不抵扣），消 TBL-E2FA/REC-E388 等 15 块
  假性残余。判据链：596(档,旧正则)→593(现正则复算)→590(b126b 勘正)→**575**(车道 3)。
  b9 $BD5D∈PR5C 沿"随…=b9"别名注可再导 1 块（跨行注解析脆弱，暂缓）；$8F84 沿 b123 DROP。

### b126d 例程批（2026-12-06 已提交 fba032f）
- $1BBAC code island 转正 boss_meter_arm_bbac（scenemode，span [1bbac,1bbf2)，6 冷块，判据 568→562）；routine_equiv 3611 PASS/span_audit 0 新撞/冒烟 911 例程 PASS。
- $c009 修复已提交 b45b7e1（bank7 far 桥转正，9/9 带绿）。音频 ffeb475。b126c 2648ab0。
- 全链已绿(b126d_gates.log 9/9+idiom 3611+sentinel 74451263)，已提交 fba032f。
### 音频层 v2（2026-12-06 已提交 c2daff2）
- 用户报真浏览器整链无声（v1 live oscillator 方案，headless 桩验不到播放侧）。
- 重写为 sabotage 同构：寄存器写+accesses 周期入队→每帧 48kHz PCM 块渲染(软件 2A03)→BufferSource lead 排期。周期名坑=m.cpu.accesses。
- 验证: node 桩 rms>0 帧 2267/3000；puppeteer 真实手势 ctx=running+9s 605 块 rms .097 PASS。
### 音频无声真凶=部署缺文件（2026-12-06 收盘，a4eefac+25135db+842d61a）
- v2 上线后用户 Windows/安卓 Chrome 仍全程无声、静音钮触屏无反应，同站 sabotage 有声。
- 真凶与 WebAudio 无关：Pages workflow 用显式 cp 白名单装配 _site，doubledragon_js/js/ 从未入选
  → 线上 js/apu_audio.js=404 → new DD2Audio 抛 ReferenceError 被 catch 吞 → AUDIO=null。
  v1 '无声'同理亦是此因（教训：**验证必须打在部署后的线上 URL，本地 :8080 会掩盖装配缺口**）。
- 修复链：workflow 补拷 js/ + 装配后守卫(页面引用的每个本地 .js 必须存在于 _site，剥离 ?query)；
  index.html 引用加 ?v=2 破 404 负缓存。静音钮'点不动'=AUDIO=null 下游表现，随修复恢复。
- 线上端到端实证(GitHub Pages 真 URL+puppeteer)：手机 iPhone13 模拟真实 tap 解锁→ctx running
  →6s regWrites 2030/417 块 rms .106→tap btnMute→muted=true 图标🔇 PASS；
  桌面模拟真实鼠标+键盘 Enter/M 同 PASS(gain .6↔0)。
### 音频线终章：联通伪 404 与 CDN 回落（2026-12-06，00a6f71+d8a2023）
- 用户仍报无声，给出决定性线索=**联通网络**。GitHub 服务端全 200(缓存绕过 8 资产复核+
  线上 puppeteer 双形态 PASS)，判定大陆中间设备对 github.io 伪造 404/污染；
  HTML 有浏览器缓存兜底 → 症状=能玩但音频脚本随机 404，且随刷新随机复发。
- 对策：index.html 关键脚本加载改 __dd2load 回落链 同源→fastly/gcore/testingcf/cdn.jsdelivr
  (jsdelivr 有国内备案节点)。实测坑：jsdelivr 对 27MB bundle **403(尺寸上限)**→bundle 不入链，
  仅给换网提示；unpkg 不解析 @main(302 到 gh@2.8.9 假包)已剔除。
- 端到端实证：本地起'只掐 apu_audio'伪 404 服务器+iPhone13 真实 tap → CDN 200→
  ctx running regWrites 1665 chunks 368 徽标🔊 PASS。
- 静音钮同轮修复：#tb(仅 FS 显示)→body 固定右上角(FS 自动让位 ✕)；click→pointerup+
  touch-action:manipulation(旧 click 版第二下被双击配对吞掉，本地实测复现)；
  钮加自诊断徽标 🔊/🔇/🔇?(待手势)/🔈⚠(ctx 暂停)/🔇✗(不可用)。
### b127 热区线全清判定（2026-12-06 主会话，零运行时改动）
- 交叉榜(38-bin hotmap 并集×idiom span×台账 STATIC-DATA)修复大小写正则后：
  热∩未证∩未账 = 仅剩 $1bd3e 1B 假象（span [0x1bcda,0x1bd3e) 出 span 首指令
  计量假象，§3 已录）。$1fec4-$1fefc 系假阳——mmc3_r6_latch4_fec4 已证，span 尾
  写 `0x1fefD` 大写 D 被小写正则漏掩（b113 同款坑三度应验：凡 hex 正则 [0-9a-fA-F]）。
  $14xxx 头条目维持 dock 别名幻影判定。**热区全清线正式关闭：后续批次只剩冷区两通道**。
- 冷区主通道=A 跳关实战带（advL4 已扫 Stage2-12 stage_init 但战斗码未取透；
  Russell 录 tape_play_l4/l6/l8「burst 落地+反应式实战 ≥15k f」）；
  副通道=B 静态划账（Mill 产料 552 冷块四路证据提案→主会话六路复核入账）。
- sabotage 线并行推进：print_dec16/print_string 手写化 5e1ca7d（24/49，
  fuzz20000 --compiled --idiom 0 mismatch；闸门口径必须 --compiled+fuzz20000 文件对，
  漏 --compiled 或用 fuzz20k 旧对=全帧假失配）。

### 音频线终章2：内联部署（2026-12-06，a1413f3+fc309d0 已部署）
- 中间设备升级实况：用户 Windows curl 同 URL 直接 Connection reset——子资源回落链
  仍可能被掐；根治=部署流把 js/apu_audio.js **整段内联进页面**（pages.yml python 步骤，
  11.5KB 无 </script> 冲突），index.html 先探测 window.DD2Audio 在场即零请求 boot，
  同源+jsdelivr 链仅本地开发兜底。
- 坑入库：pages.yml run:| 块里 heredoc 正文**顶格书写→YAML 解析期即 failure**
  （run 列表以文件名为工作流名=parse error 特征，jobs 接口空）。正文须缩进到步骤内容级。
  教训：改 workflow 后先 yaml.safe_load + 提取 run 脚本沙盒实跑再 push。
- 验证闭环：拦截 apu_audio.js 的沙盒形态 headless E2E PASS（iPhone13 模拟：零子请求、
  ctx running、6s 445 chunks rms≈0.09、触屏静音钮两向切换 OK）；未内联同源链回归 PASS；
  线上 HTML marker=1（本域到 github.io 链路当时也被限速 12KB/s，bundle 27MB 下载不完
  ⇒线上全量浏览器测不可行，以内容级 marker+等价沙盒 E2E 闭环）。

### b126e 勘正批（2026-12-06 已提交 9fd194c+581848b）
- PR5C win-only 行补 phys$13d5c(winany 别名读点实证 b9)：判据 562→552（10 冷块，预估仅 1——前次只点表首块）。
- 纯台账零运行时，未重跑全链（final_debt 复算 552 ✓）。
### 队列现状（2026-12-06 收盘）
- 今日已推: ffeb475(音频)→2648ab0(b126c)→b45b7e1(c009)→fba032f(b126d)→9fd194c+581848b(b126e)。判据 575→552。
- 下一步：①武器线定向带（objscan3 三带物品窗口已定位：advL2 X=72@f9854-9977、advL3 X=72@f6176-6299、advL4 多位——物件 10f 在场/30f 周期，需"到位按A"脚本带，判据字节 $45/$4a/$044a,x 差分）；②G2 域模型线；③再后 JS→Rust。
### b126c 静态批（2026-12-06 已入账，本批 commit）
- 4 冷簇入账 7 块：b6 $de8f 67B TBL / b10 $15f5e 66B TBL / b1 $3baa-$3bbd 43B R2-PERIODIC / b11 $17cb2 31B REC（b107 存疑旗经终审项2 解禁）；b13 $1bbac DROP=code island → 移交 b126d 例程批扩 span $1BBAC-$1BBF2。
- 判据 575→567（final_debt 复算+链内复核）；探针 10 带槽映射快照 BAD=0（de8f 9523023 fetches/15f5e 1397704/17cb2 562691/3baa 冷 0）；结果已回填 claim_proposals_b126c.md §7。
- 闸链 b126c_gates.sh 全绿：idiom 3607 PASS / span_audit 0 撞 / cyc 74451263 / 9 带 XCHECK PASS / final_debt / bundle 重建字节一致。
- 音频层已单独提交 ffeb475（apu_audio.js 寄存器跟随合成，index.html 接线）。
### 在跑（b121 后）
- ~~probe_e278_all.log / probe_20a4_all.log~~ 已结案（见 b122 批注，e278 转正/20a4 维持挂起）。
- b121 勘正批已 push（DEBT 2180→2181）。b116b+b118 已 push（f730fd0，全闸门链绿）；b119 挂起解除批已入账（DEBT 2183→2180）。
- **b119 结案要点**：e8ff/f008/f1b0/df9f/20a4 五挂起项 → f008/f1b0/df9f 三窗转正 STATIC-DATA。
  证据三通道=①33-bin hist 全 0 ②probe_sites.js 31 带落点执行时刻槽映射快照（f1b0 304540 次恒 b13/f008 845 次恒 b9/df9f 560 次恒 b4，零命中挂起窗）③同槽类站点推论（站点 phys 被执行⟹槽映射=站点 bank⟹落点只进站点副本）+sites_real 1672 站全枚举。
  负结果记录：probe_bankmap 全带普查证明 $8000 槽装载池含 b6、$A000 槽含 b7——"bank 从未入槽"判据不可用，勿再尝试。
  维持挂起：e8ff（形态不纯+站点 0 执行）/20a4（c9×30 三态不可判别）——双缺，需正向形态证据。
  证据与脚本：workshop/translated/claim_proposals_b119.md + probe_sites/probe_bankmap/review_b119。

## §DEBT 终局口径（b121 后登记，防"清零"语义悬空）
- 尾行 DEBT(2181) 是历史手工计数器：b58/59 时代即注明"DEBT 系 da65 label-block 粒度
  (10272) 与 blocks.json(12338) 不同，无法块级复算"（b68 同判）。其残值含 ~2066 块
  粒度断层幻影，不可也无需机械减到 0。
- **终局判据（终审时生效）**：DEBT_final := blocks.json(12338) 粒度下
  "不在已证 idiom span 且不在台账 STATIC-DATA 窗（剔窗行除外）"的块数——
  即 b121 后 = **712**（档）。b123 起固化为 `tools/final_debt.js`（冷区∩未覆盖口径可复算；
  b121 会话脚本未落盘，本工具在 b121 快照复算 714，±2 勘正边界粒度注记于工具头）。
  当前=**596**（b123 收编 120+b122 转正 1，b124 岛+3 冷块粒度注记见工具头）。
  清零 = 712 全部被新窗收编或按 AMBIGUOUS 挂 Preserve-Uncertainty 清单，
  届时尾行改写为"DEBT FINAL 0 (blocks.json 粒度) + 历史粒度注记"。
- 每批例行：`tools/ledger_hist_scan.py`（热化复扫）+ 重算 uncovered 块数记入批注。

## §终审项（终局审计待办，随批登记）
1. **旧批 STATIC-DATA 28 行块界不可复原**（b107 前：TBL-5D9C/8057/A228、FILL-9900/8C08、
   TBL-BB10/9A25/9778/98EA/DD2D/EF7F/FA0E/27A6/3BD5/3D09/3D66/65F2/6722/69D3/6384/7F73/
   0EDD/8EEB/14B6E/0F7E、STR-F720、FILL-6A08）：源料用已废弃的 da65 label-block 粒度
   (10272)，与现行 blocks.json(12338) 断层（b68 注同判）；现行 audit 块集内 K/NB 双约束
   组合无解=证实断层。TBL-5B8D 已在现行粒度唯一复原并补注（0x5b9a/0x5b9b）。
   **闭合策略**：终审时按行窗口区域整体复跑 hist（30+ bin 全 0 ⇒ "声明为数据且从未执行"
   与块界无关，成立）+ static_reach 区域重推断，替代逐块对账。
   **已按该策略闭合（b119 后）**:28 行全部解析出 phys+win；33-bin 全区域 hist **全 0**;
   sites_real 1672 真边界站目标反查 **same_bank 硬入口 0**（5 行有宽命中＝5D9C×100/8057×8/
   A228×9/BB10×3/9A25×3，全为同窗类异 bank 站点，落点打各自映射副本；sites_real oracle
   严格强于旧 static_reach 入口扫描，替代其区域重推断）。块界粒度断层维持不可复原=接受
   （声明"区域整体为数据且从未执行"与块界无关，即策略预设判据成立）。
2. ~~b107 高熵存疑四簇~~ **已闭合（b123 前置分析,final_review_item2_entropy4.md）**：熵 4.6-5.5+
   ramp/自指指针/记录三人流家族字母坐实 ⇒ 结构化数据流，非压缩非密码。结构段划账入 b123。
3. ~~TBL-7E7A 勿入区~~ **已闭合（b117 起产料侧已删除该禁令**，claims117.js 头注 A/§勿入区/统计行三处坐实；b118 沿用确认，后续产料脚本勿再携带）。
4. ~~TBL-E278（phys$0e278 9B 指针组）宽口径挂起~~ **已闭合（b122）**：31 带 probe 站点
   290471 次 $A000 槽映射从未含 b7→打靶风险排除，窗转正入账（claim_proposals_b122.md）。
5. **jmpi 动态跳表反查历史划账**（b118 纠误引出）：static_reach 不建模运行时 jmpi 表→
   历史 STATIC-DATA 划账窗若有臂向量指向即为活码；ledger_audit 执行未证≈0 说明已执行面无
   漏，未执行面需按 TBL-D446 类跳表目标全量反查（影响 G2 语义覆盖定性，不影响 DEBT 数）。
   同批带出的"死码族"话术全部重审（b114 §4 弃单同源）。
  **已闭合（b121）**：Helmholtz 反查 7 表 146 臂→47 命中臂/33 行全清白（主会话复核）；
  12 行需复裁项裁决=维持原判+行内终审注记（驱动状态字段全带零观测→落点不可达）；
  顺带证伪 16 条旧窗（33-bin hist 复扫）→ 缩界 6/剔窗 10/R-FILLBE45 回冲+1。
  常驻工具 **tools/ledger_hist_scan.py**：带集每次扩张必跑，STATIC-DATA 全行复扫。
6. ~~blocks.json 索引字节漂移~~ **已闭合（b119 后，tools/blockcheck.js 全量对账 0 mismatch）**：
   b118 REC-1F110 "漂移 [a9,f0] vs [a9,80]" 系**位置错位比较伪报**——把块的指令边界 opcode 序列
   与连续 ROM 字节逐位比（ops[1]=f0 是第二指令 opcode，ROM +1=80 是 ops[0] LDA# 的操作数）。
   blockcheck.js 按 LEN 走步重放：12338 块/22550 指令槽全匹配，blocks.json 与 ROM 现读零漂移。
   以后凡"块索引 vs ROM"对账一律用 blockcheck.js，禁逐字节位比。

## 2. 批次速览（1-59 一行一批，详情见 git log 逐批 commit；60 批起留正文）
1(2/1 试点 entities)→2(12/6 timing 66% 指令流；makeShell 特化闭包)→3(16/7 +input)→4(19/7 +玩家调度/排序派发/长除)→5(23/7 +脚本主环 $877B)→6(25/9 新域 ppu+camera，区段聚合法)→7(27/9 +$869F/$B276)→8(31/10 新域 conditions；**phys 镜像警告**：同逻辑址多 bank 各一体)→9(36/11 新域 interrupts)→10(57/12 新域 attrstream 整区连续分区)→11(69/13 新域 cmdstream $E867 族整收)→12(73/13 +$B35A 族)→13(91/13 $FCxx 包装+ppu 助手)→14(97/13 +$AD00 调度主环)→15(102/13 +$DFAD 钳位族，带内跳入切界)→16(117/13 首例双 span $D9F3)→17(121/13 +$8852 节拍)→18(130/13 +$9DBB 定点乘 JMPI)→19(134/13 帧弹栈族)→20(159/14 新域 hudstream 25；survey.js/hotreg；93.80%)→21(171/15 新域 recordbuf；ledger_audit 四象限；94.68%)→22(183/15 热榜 top15 清)→23(199/16 新域 scenemode)→24(207/16 **span 冲突口径定型**：同入口重复→撤新延尾、吞已证→缩界让位；基线=3 历史 mirror)→25(216/16 E 标签中段入口先例 $8958)→26(239/16 bank6 槽定位家族 21 连收)→27(247/16 **主帧循环 $ED88**；**JMPI 语义**=手工 PHA 压返回对 PCL 先、far RTS 弹栈+1 落边界→$8081/$8825 收编)。

### 110 批（901/19，DEBT 2629→**2475**，数据岛批：60 窗净新划 154 块/1007 条；sub-agent 产料+主会话独立复核首例）
- 产料=Hypatia(sub-agent) 全量扫描：61 窗提案，本批入账 60 窗（TBL-7E7A 复议项挂起——b104 旧否决依据被其 bank 口径勘正动摇，证据待裁）。
- **口径修正(采纳)**：JSR/JMP 静态站目标必须按站点所在 bank 解析 phys（跨 bank 同逻辑址=系统性假阳，b103-b107 旧扫描族）。
- 主会话独立复核：①21 hist 并集 60 窗逐字节全 0(自写 loader 复验 10 窗抽点)；②去重零撞(账本 1352 phys×新 60 窗)；
  ③入口全 ROM 扫描仅 1 命中 phys$db30 `4c 62 80`→判数据巧合(站点邻域反汇编=SLO/ASL 数据垃圾流，且 $8062 恰为该指针表自家值域)；④survey 抽样窗体例=指针流/tile 游程/掩码斜坡，无指令语义读法。
- 同区互证组(数据属性自洽)：TBL-13943↔13977 指针→记录闭环；TBL-B82A/BAF0 向量表目标=本 bank 已证例程头；TBL-5FC2↔68FC 同记录尾；F037↔EDA0/F3EE 同掩码字母表；7D8A↔bank1 跨 bank 复印图案。
- 剔除维持：b5 $b93f 系(永久否决复现)、1d8fb(真码 JSR $D90E)、10f53(RAM 拷贝读法)、56xx-59xx 操作码族、1ed/d930/d0b6/17cb2(b107 存疑)。
- 净新划全静态 ⇒ 不动代码不动闸门(沿 b103-b107 先例)。

### b109 跳关/扫关线收口（2026-12-05，未新增例程，DEBT 维持 2629）
- $0422=关卡计数器(证据 idiom/entities.js stage_advance_94a7 + 参数表 $A453+4*$0422)；
  仅初始化窗口(冷启动 f≈2600-3210)poke 有效；值 2=KIL 崩勿用；3/5 正常。
- poke 带对拍闸门全绿：xc_poke_lvl2、xc_bot_l5(60000f state+帧缓冲 0px)、
  扫关 L01/L03/L07 三带 60000f **PASS+帧缓冲 0px**(L00/04/06/08 清带跑中)。
- bot_play 三轮进化(全部入 tape 可回放)：①px-stuck 探测(hi 垃圾帧不重置计数)；
  ②no-advance 升级梯(1400f 无右向新高→全目标拉黑→纯右推600f→WD 梯；推进即解除拉黑重开战)；
  ③拳/脚/前冲踢轮换(旧 bot 对倒地敌补拳不杀=55k 帧仅 29 分的死循环根因)；
  inert 拉黑(贴身 600f 双方坐标不变=非活动实体，解"对掉落物空打 8k 帧")。
  效果：L5 死墙 x82→x241(BOSS 场)，L04 清带 maxX 1006+过关转场。
- **冷块认知修正(重要)**：bot 深带 l5g 相对 13 基线仅新热 9 址(102a4-102b1/132ce)——
  关卡引擎代码 stage1 已全覆盖，cold 1258 块主体=死码/数据岛/稀有事件(武器/2P/结局)，
  走关无法热透 ⇒ 转正主通道转「静态三重证据批」(sub-agent 挖料中)+ 定向带(武器/2P/GO)。
- 新工具：/tmp/v60/hma_probe.js(新热图×cold 清单差集)、sweep_one.sh(单关 bot+xc 流水)。
- 交付面复验：bundle 冒烟(3000f×2 确定性 PASS)+ :8080 页面 200。

### 28 批（257/16，DEBT 10016）
### 29 批（264/16，DEBT 10009）
### 69 批后热榜刷新（h69，12-04，hist69 五带直方图）
- static_reach(h69)：proven 8523 块/10767 条、execun **1199/1333**、cold **2272/8835**、data 344(可划 343+HOLD 1，全属台账存量无新增)。idiom 覆盖率五带 98.1-99.6%。
- execun 热榜 top（剔 $1fce1 永久否决点）：bank4 log$8c86-$8d1a(43块43条 heat44.5K)、bank12 $186fd-$1873d(12/17 heat39.9K，**$18739 乱析区勿入段内**)、bank5 $a289-$a38f(60/78 heat36.9K)、bank14 $c596-$c5f7(30/38 heat31.9K)、bank9 $132dd-$132f2(11/11 heat23.2K)、bank4 $8d91-$8f2a(101/102 heat21.7K)、bank4 $866b-$8835(201/206 heat17.5K)。
- **b70 拟定**：bank4 log$8c86-$8d1a+$8d91-$8f2a+$9f49-$9fbe 三簇合一（149 块/150 条，热 66K）——预查为成排小 handler（尾部 `lda #$NN; jsr $a370` 状态机换态族，NN=11/12/13/15/16/17/18 递增），handler 间夹数据岛(误析块)；注意 b8 phys 镜像警告——bank4 与 bank6 逻辑同址镜像需按 phys 划账防撞。

### 宿主帧节律修正（2026-12-04，只动 doubledragon_js/index.html）
- 引擎侧本来就是定长的：每逻辑帧 = 29780/29830 CPU 周期（均值 29780.65 ÷
  1.7897727MHz = 16.6394ms = 60.0988 帧/s）。实测 bus.cycles/帧 = 29780.50。
- 页面侧三处修正：①步长由标称 16.667ms(60.000Hz) 改 1000/60.0988，
  消除每 10 分钟约 3.5 帧的固定慢偏；②单 rAF 补帧上限 MAX_CATCHUP=4，
  超过丢积压（原实现 250ms 内可一次补 12 帧，且每帧各画一次 → 长任务雪崩）；
  ③渲染移出步进循环，每个 rAF 只画一次，blit 用 Uint32 直写（须补 0xFF000000
  alpha，否则 putImageData 整帧透明=黑屏，已踩并已修，渲染路径与旧逐字节实现
  245760 字节逐字节等）。
- 实测(headless chromium 60Hz rAF 源)：60.079 帧/s（-0.033%），HUD 显示
  "60.0 (-0.06%)"；合成时钟扫 30/50/60/75/120/144/165Hz 逻辑帧率恒 59.97-60.03；
  每 2s 一次 200ms 长任务：单回调补帧由 12 降到 ≤4，代价是速率降到 55.9(-7%)
  ——**只会变慢，绝不会变快**（丢积压方向正确，模拟器惯例）。
- 已知代价/未做：144Hz 高刷屏上逻辑帧 60 恒定但显示呈现有 2:3 拍点抖动（像素
  复刻不做插帧）；主机算力不足时（本机 p50 6.3ms/帧、p99 7.1ms、预算 16.64ms）
  只会掉速不跳逻辑帧——跳帧会破坏与输入带的确定性，禁止；本复刻无音频输出
  （bundle 内 0 个 AudioContext），故无音频主时钟问题，若将来加声音必须改由
  AudioContext.currentTime 驱动步进，否则音画必然漂。
- 复测脚本 /tmp/v60/pace_page3.js（puppeteer，读 window.__pace）、
  /tmp/v60/pace_sim.js（合成时钟），依赖 repo 外 ../_tools/headless，未入库。

### poke-tape 线开题（b96 预研，2026-12-04）
- 通道已建成：machine_xcheck.js 支持 tape JSON `pokes:[{frame,writes:[[addr,byte],…]}]`，
  同帧边界双侧同值注入(jsnes cpu.mem / 本机 bus.mem)，随后 lock-step 照常逐帧对拍。
  已验证：注入值 jsnes 侧游戏码可读(3f 后被游戏改写)、poke_probe 200f/600f 双 PASS、
  predprobe 用法=相对 WS 路径(tape 需拷入 workshop/)。
- 首发靶负结果：scene_svc 模式链 $B1B0-$B914(门 $0422=6/7/8/9/a/e)不可 poke——唯一
  链入口 JSR@$EDA8 在已证 main_frame_loop 内，前导 `lda $20df/bne` 是 PPU 数据口回读
  ($2007 镜像，走 mmap.load，mem  poke 无效)，门由渲染态决定。$0422 poke 不改变转移
  (指令数与原带全等)。⇒ 换靶：$DC97($DEA7 簇宿主)入口条件分析中；优先选
  **纯 RAM 态可达**的冷簇(PRD/palette/计数器门)，PPU 回读门一律绕开。
- 通道代码已随 b96 提交（tools/machine_xcheck.js + tapes/poke_modes.json 留作负结果复现）。

### b102 预研收口（2026-12-05，负结果×4，DEBT 维持 3128）
- **ev2 通道挖尽**：已证 span 内 JSR/JMP abs 全扫描，冷落点 0 新目标。
- **ev3 榜 10 候选全部证伪**：span 内指令边界复核无一分支站成立（含 $A935/$956B/$8BED/$A329 等）。
- **statesvc 落穿对全部证伪**：$8DBB/$8DE3/$8E68/$8C75/$9AE1 对应 span 尾实为 rts/jmp/$23 数据图案。
- **③通道批量清账假设证伪**：static_reach 复跑报"可划账 323 块"与 ledger 已入账 R* 全量撞标——
  **坑：static_reach 输出口径不含"已入账去重"，划账前必须按 label 对 ledger 去重**（b93 时代 323 块
  早已入账，HOLD $1A6C2/LA6C2 210B 仍留核）。数据类已全清账，data=324 块全部有账/HOLD。
- 结论：DEBT 3128 ≈ cold 1626 块/6885 条(bank14:399/3:207/2:163/0:141/13:132 为大头) + 粒度差。
  **唯一主线=真玩法长带覆盖**（现带止于前期；后期关卡/Boss/结局区 cold 未触）。b102 起转向
  tape 工程：脚本化推进关卡（参照 tape_script 做法）扩带→cold 转正。

### 107 批（901/19，DEBT 2642→**2629**，纯数据岛批：4 窗净新划 13 块/45 条）
- TBL-8EEB(16 位对组递减流)/TBL-14B6E(7e 8b 指针记录流)/TBL-5B8D(低值字节流)/TBL-0F7E(b4 游程)。
- 高熵簇 d930/1ed/d0b6/17cb2 **存疑不划**（无结构佐证，宁缺毋滥）。
- xc_bot6 补记：**frame buffer diff px: 0**（帧缓冲级也 PASS，不止 state 级）。
- bot7（右推关带）在跑：f2925 已进局。

### 106 批（901/19，DEBT 2678→**2642** 累计=b105 33+b106 3）
- **slot_target_arrive_88f3**（conditions 域，spans 0x108f3-0x1098d）：槽到位判定+吸附——
  查 $A118 目标表→dx/dy→dy 绝对值≠0 或 dx≥8 走已证 $898D 退出；到位按 $1B bit7 分叉
  ($43=5/timer−10/拷 $A138 记录 vs $43=3/timer+4)→$77/$80 吸附目标、$0369=$1B|$80、SEC。
  入口=已证 $88E4 门落穿(ev2=tape_bot6 2999 次/条，全带 XCHECK PASS state 级)。
- **八 hist execun 归 0**（bot6 带把最后 3 块 20 条执行坐实）。误析隙 $108F3-$10929(55B)
  注记不记账。
- 闸门：GATE 3571(=3567+1×4)、cyc 哨兵 **74451263** 零漂移、cdiff600 无分歧、bundle
  27.36MB、smoke×2 PASS。十带 ALL_BANDS 在跑。

### 105 批（900/19，DEBT 2678→**2645**，纯数据岛批：10 窗净新划 33 块/124 条）
- 八 hist（+hm_bot6：90000f/936.5M 指令/**idiom_coverage 99.99%**）三重证据划 10 tile 小簇窗：
  TBL-27A6/3BD5/3D09/3D66/65F2/6722/69D3/6384(92 cf×9 93 空tile游程)/7F73/0EDD。
- 勘正三连：**b104 行 phys$ 误写 6 位补零**(phys$011778)致去重正则漏配→已改回 5 位；
  老式 R* 行 **phys$95d 短写 119 条**同样漏配(扫描端改正则 `phys$[0-9a-f]{1,6}`)；
  **窗扩张实验否决**——tile 连片区两侧布满 JSR 跳表(phys$a800/$8006 族=关卡脚本分发站，
  3 字节等距 `jsr $a8xx` 表)，bank0/1 $27xx-$3exx/62xx-67xx/69xx/7exx 大连片区疑似
  **可执行脚本流**而非纯数据，留待带执行甄别，勿再扩张划窗。
- bot6 带新执行未证码：**phys$108F3-$1098C 槽逼近目标运动族**(bank8 $88F3，执行 ~3000
  次/条)：$a118,Y 目标表→槽坐标差 $03a9/$03aa→取绝对值→|dy|==0&&|dx|<8 判到位→$43,X=
  5/3 态迁移+$ad/$b6 16 位计时器递减+$a138,Y 记录 6B 拷 $0359/$0361。入口=已证 span
  $88E4 门 lda $1b≠$7f+bit6 of $4a,X 的** fallthrough**(ev2 先例)。b106 例程化首选。
- TBLB93F **永久否决数据案**：其 9 个静态入口全部落在已证 idiom span 内(冷分支)——
  是真共享码非岛。$D882 相机族 bot6 带仍未执行(相机未滚动=bot 未推关)——下带需向右推关。
- xc_bot6 全长 XCHECK 在跑；tape_bot6.json 已归档 tapes/。

### 104 批（900/19，DEBT 2716→**2678**，纯数据岛批：7 窗净新划 38 块/128 条）
- 三重证据划 7 窗：STR-F720(224B **剧情/HUD 文本岛前段**：指针表 15 项+
  "DOUBLE DRAGON/1 PLAYER/EASY NORMAL DIFFICULT/THE REVENGE"/TECHNOSAN 版权串；
  后半属 b65 STR-F800)/FILL-6A08($AA×54)/TBL-9778(5B 记录表 tile+16 位 +4 序列)/
  TBL-98EA(音高样表)/TBL-DD2D(记录对)/TBL-EF7F(镜像对称掩码，d8d0d6d0d8 回文)/
  TBL-FA0E(运动增量三元组，$7f 分隔)。
- 勘正：**STR-F800(b65) 行缺 phys$ 字段**→b103 系去重正则漏配；本批手工避让其块
  (1f822/1f825/1f8f9/1f917/1f8ed)与 LF75E/LF768/LF774/LF796 旧行(撞 4 块不重计)。
- 否决案例：TBL0352(bank0 高熵簇，phys$1034d 活码真 JMP 入内)；TBL7E7A(bank3 图案簇，
  三处静态 JMP 站)；TBLB93F(疑似跨 bank 跳板表，静态入口×9，待甄别)。
- bot6 在跑：bot5+重开状态机(episode t 调度：t+200 CONTINUE→t+1200..6400 菜单 Start→
  t+7500 确认→t+7800..9400 翻页；t>10000 复位重循环)+420 迁移日志。f14371 死亡后
  f16401 mode0xb 成功回局（bot5 死循环缺陷已由状态机修复），90k 帧带。

### 103 批（900/19，DEBT 2763→**2716**，纯数据岛批：8 窗净新划 47 块/754 条）
- 三重证据（7 hist 0 执行 × 无静态 JSR/JMP 入口 × 字节模式）划 8 数据窗：TBL-5D9C
  (201B 图案岛)/TBL-8057(114B 单调指针流)/TBL-A228/FILL-9900/TBL-8420/FILL-8C08/
  TBL-BB10/TBL-9A25。
- 勘正：**static_reach cold 表不对已划窗去重**（bank5 $A39B 簇整簇在 TBL-A390、bankb
  $BEBE 半簇在 LBEBC——同 b102 撞标教训，簇分析前必须按账去重）；真 cold=1228 块/559 簇。
- tape_play2 hotmap：**play2 全带 93.36M 指令 idiom_coverage 100.00%**（全部落在已证
  span）。七 hist 后 execun 仅剩 1 块(0x1090a 2 条 bmi/nop 数据误析伪块，无入口，勿译)。
- bank14 尾待深带队列（cold，动态入口未执行）：$D826 fill 变体(2 块)、$D865 孤儿(4 块)、
  $D882 相机跟随族(17 块/72 条，含 $D90E/$D921/$D92D/$D93E 家族+6B 图案窗 $D927)、
  $D640 abs 取负(1 块/10 条，JSR 站 $D8AF 在该族内)、$D652 8 位除法器($C003 跳板唯一)。
- bot5 在跑：挣脱连打(近敌 X 冻结 50f→A/B 3f 交替+方向晃)+梯子试探(RT|UP)+120k 帧。

### 102 批（900/19，DEBT 3128→**2763**，净新划 365 块/530 条；STATIC-DATA 行 458→456）
- bank14 $D000 固定窗 敌生成/运动模式引擎（首个真玩法带收获的 execun 大批）：
  enemy_spawn_sweep_d140(槽倒扫+计数阈+成功装配)、spawn_pair_gate_d1d9、
  spawn_origin_prep_d1ff($FF2D 换 bank 读 $8B21 记录组+项筛 0/3/8)、
  spawn_record_clip_d2a7(12B 记录→盒→视口交叠中点→阈 $60/$40→dist² 半径门)、
  motion_dispatch_d420(pattern×4+flag→TBL-D446 16 词→jmpi)、motion_arm×10(坐标对
  公式族，臂9 尾 RTS 断流)、motion_next_d59d($2D+=C 环)、dist_sq_pair_d679(=$25²+
  $27²)、square8_to16_d699(A²→$2D/$2E，勘正预研名 bit_scaled_add)。表 TBL-D446 32B +
  TBL-D5AD 147B(合并旧 4 行，净 +136B)。全部 execun(play1)。
- 勘正：b102 预研规划名义 16 例程，实数 18（臂 10 个逐条列）；PROVEN 计数以 makeShell
  分组和实测为准。

### 101 批（882/19，DEBT 3153→**3128**，净新划 25 块/94 条=例程 20/76+填充 5/18）
- bank11 HUD attract 记录流播放器 $ADC0 簇：hud_attract_stream_player_adc0(初始化+
  $B11F/$B120 指针环+两轮 $E247 发字+$AEC4/$AEC7 调色选择，入口=三处已证 span 内 JSR 站
  ev2×3)、frame_ring_wait_ae4c($00F1 环×$19 节流)、record_stream_parse_ae5d(4 字节头记录
  流回放+$E2E6 空间等待)、record_entries_build_ae87($04B1 条目写入 ≤16B)。表 TBL-AD20
  176B(delta 图案岛，闭合 b98 TBL-AC95 $AD20 界注记)；R-FILLBE45 填充窗延展至 $C000。
  全部 cold。
- 勘正：b99/b100 账头例程数 875/880 为 off-by-one/off-by-two，实测 PROVEN=makeShell=
  874/878(396+43+24+23+17+其余域)，已回填；watcher 自动提交 b98 时曾混入 b99/b100 账与
  scenemode 码(f88d819)，已 reset 重建为纯净 eeb2d67 强推——**教训：bands 期间禁止任何
  树内抢跑写码，watcher 脚本 add 清单必须与批内容对齐**。

### 100 批（878/19，DEBT 3169→**3153**，净新划 16 块/258 条）
- 转正续：cmd_stream_read_direct_ced7(取由 CPU 直读支，$CEB3 bcs 站)、
  scroll_commit_alt2_d99b+scroll_latch_shadow_d9b9(PPU 提交影子族，入口=JSR 站
  $EBE6/$EDD0；窗内死岛 $D9E2 全 ROM 零调用随 span 吸收)、hud_attract_service_a55c
  (HUD attract 动画：音效 #$60 门+$0483 倒数+记录基址×5+二级指针→$04B1,X 精灵流，
  $A6BD 回环≤2；入口=frame_flag_latch_a530 预告 bmi 站)。TBL-A6C0 320B。全部 cold。
- b101 候选：ev3 榜 $956B:6/$8BED:3(降信待复核)/$A329:3/$D8FB:2；$1BF00+ bank11 高
  段；$AD20 簇；statesvc 落穿对($8DBB/$8DE3/$8E68/$8C75/$9AE1)逐核 ft 尾判。

### 99 批（874/19，DEBT 3188→**3169**，净新划 19 块/125 条=例程 18/114+填充 1/11）
- 门 doc 预告冷支转正线：scene_mode9_service_bd9a(mode9 挂位调度：$039E/$039F 计数、
  $3C,x|=#$82、$BF/$43/#$1B/$69、$77,x=表 $BE0D，尾 jmp $BD92 共享尾)、
  scene_mode6_door_be12(mode6 门闩：$D1=0 且 $D0=$FF→$0480=#$8B+$0481 bit7 置/清)、
  cam_scroll_emit_c3f4(camera 域，Y 步进±8 更新 $00DA:DB+双环 JSR 已证 $C326 逐列
  取字→$04B1,X 精灵流，$05BC 游标；JSR 已证 $C8AD/$FEC4/$FF2D)。R-FILLBE45 $FF 填充
  187B。全部 cold。
- 工具勘正：span 正则大小写盲区(banking.js 0x1fefD 漏配)已修 claim/ev3/spansnear。
- b100 候选：ev3 榜剩 $956B:6/$CED7:5/$8BED:3/$A329:3/$A55C:2/$D8FB:2/1ins 杂项
  (b98 勘正后前驱需"块起点到站点全程 claimed"复核)；$AD20 簇(需入口证据)；
  $1BF00+ bank11 高段冷区；ft 落穿候选表(/tmp/v60/ft_b95.js 重跑刷新)。

### 98 批（871/19，DEBT 3205→**3188**，净新划 17 块/97 条=例程 15/90+表 2/7）
- 混合簇：cmd_state_assign_81ca(entities；脚本命令 A 的 $19&7F==3 专支，入口=已证
  script_cmd_81a7 内 beq 站，81d7 doc 预告"透明落点"转正)、pace_phase_gate_ac22
  ($0361,x==4 相门，$0653,Y 状态选加减支)、pace_sched_ac4e(进度带调度，表 $AC95 步
  5 命中记录 4 字节增量→两 16 位坐标对累加)、scene_mode5_service_bbf2(mode5 挂位
  服务，共享尾 $BC0D)、pace_sched_tail_bb4f(pace 尾调度，入口=已证 bank12 scriptcmd
  span 内 JSR 站 $8BD3→$BB4F)。表 TBL-AC95 128B(含零垫至 $AD20 界，步扫过界属 Y 环
  语义注记)+TBL-BBA4 9B。全部 cold。
- 勘正：ev3 的 bound 集只要求块起点 claimed 即整块走指令边界，块尾可越出 span ⇒
  $A935/$956B/$8BED 类候选前驱可疑，b99 起前驱需过"块起点到站点全程 claimed"复核。
- b99 候选：$AD20 簇($AC95 表后代码，需找入口证据)、$C3F4:2(pred $C3EF bne，待核
  pred 在 span 内)、$D8FB:2/$D90D:1(bank15 映射需先对 bank 表)、$BD9A:1(pred $BD4A
  beq，scene_gate_bd41 span 内——$BD41 doc 预告的 ==9 出界支，可直接立项)。

### 97 批（866/19，DEBT 3281→**3205**，净新划 76 块/348 条，ev3+链式）
- bank11 场景模式服务体续：scene_mode3_service_b37f(四槽相位机：$B3A1 相位/$B3E7
  到期分派/$B44D 双条出图，模式字节表 $B4CB-$B511+倒计时表 $B512/$B518+$B54E 随
  span)、scene_mode6_service_b5b9(双槽服务：$B5D3 装挂/$B5EC 相服务，结构表
  $B6BF-$B7EB 随 span，尾 jmp $B5D0 链式)、scene_mode7_service_b7ff(三槽服务：
  $B815/$B82C/$B86B，表 $B899-$B8F0 随 span)、scene_svc_countdown_b99d(五槽视口
  倒计时：$B9C7 带判定/$B9EB 双发精灵，帧表 $BA55 随 span)。TBL-BA34 60B 入
  STATIC-DATA(453)。共享子程 $B586 精灵发射器(m3 窗口内，随窗闭合)。全部 cold。
- b98 候选(ev3 榜)：$A935:15ins(pred $A928 bne,bank12 phys 0x16935)、$BBF2:8
  (pred $BB3D)、$AC22:7(pred $ABBB，pace_gate_abb0 体)、$956B:6、$81CA:5
  (script_cmd_81a7 体)、$CED7:5、$8BED:3、$A329:3、$C3F4:2、$D8FB:2 及 1ins 杂项。

### 96 批（862/19，DEBT 3320→**3281**，净新划 39 块/159 条，ev3 分支站入口线开题）
- bank11 场景模式服务体(整族被主循环 `lda $20df` PPU 回读门挡带外，poke 无门)：
  scene_mode8a_service_b1be(dec $064e→$B203 出条、$037A=$064A<<3)、scene_mode9_service_b266
  (五槽警报：$B27C 装挂/$B28A 相移+$B2C0/$B2F7 出条，表 $B323/$B32D 随 span)、
  scene_modee_service_b8fd(五槽服务)、scene_alarm_arms_bars_b915(挂条子程，表 $B982/
  $B992/$B998 随 span；入口=同批 $B906/$B90E 链)。入口=已证门 span 内 beq 站(ev3 扫描
  经指令边界校验；此线补 ev2 只查 JSR/JMP abs 的盲区)。
- b97 已勘场：m3 体[1b37f,1b5af) 31块/162、m6 体[1b5b9,1b7f5) 23块/77、m7 体[1b7ff,
  1b8f3) 14块/67、$B99D 倒计时子链+$BA34 表 7块/75；出边审计已做(仅 $C000/$B586 窗外，
  $B586 在 m3 窗内同批闭合、$C000=已证桥)。次级候选(ev3 榜)：$A935:15ins(pred $A928
  bne,bank12)、$BBF2:8、$AC22:7、$956B:6、$81CA:5、$CED7:5。
- poke-tape 线：通道可用但两轮无靶(scene_svc 被 PPU 门挡、attract 带摸不到玩家剧本
  引擎)。暂缓，待 b97/b98 静态分支站线榨干后再评估"真玩法长带"路线。

### 95 批（858/19，DEBT 3340→**3320**，净新划 20 块/54 条=例程 15/45+表 5/9）
- scenemode 冷区簇 $A0E8-$A22A(mode6 步进剧本流)：scenestream_walk_a0e8(流游标，
  命令字节→$0653,槽/坡道→$0379，$7F 结束/负值重复计数)、stream_quad_range_test_a1a3
  (($d1,$d0) 四元阈值)、stepseq_advance_a1f9(入口=已证 modegate 内 JMP 站 $A0DE)、
  stepseq_clamp_a20f(窗 [$00A0,$0170] 外重置 $065d)。表 TBL-A15F 68B+TBL-A1C7 50B。
  入口证据经指令边界校验(ev2 脚本：proven 块指令流对齐后才算静态站——本轮剔除 4 个
  数据岛假阳性 $848F/$AD93/$B82E/$c000)。bank4 无孪生(镜像内容不同，已比对)。
- b96 建议：静态站入口通道已近枯竭(边界校验后 tier② 仅 5 命中 4 假阳)，转 poke-tape
  合成带线开题(候选靶=证据最厚 $DEA7 簇/1b1xx-1b9xx 带)，或做 R3-POINTER 变体(表内
  指针项+已证读表码)扫描。b4d3:21/1c423:18/1b8d4:18/a882:14 均无静态入口证据，HOLD。

### 94 批（854/19，DEBT 3358→**3340**，净新划 6 块/28 条=例程 5/25+表 2/3）
- viewport_window_test_bf5b：两相视口窗距测试（b41 doc 预告目标闭合），入口=已证
  mode3_sched_bf00 内 JSR@$BF4B；尾 JSR 已证 far_jump_bank5_c006/counter_sub_floor_9fc9；
  中段 $BF83/$BFB6 为 bcs 落点。表 M3-8BF57 4B 入 STATIC-DATA(450)。
- b95 候选：近-edge 冷块清单里的 b4d3:21(bank11 大块)、1c423:18、1dea7:16、1b8d4:18
  簇；及 a882:14/ac92:11(bank10) 。poke-tape 线仍未开题。

### 93 批（853/19，DEBT 3373→**3358**，净新划 15 块/40 条，cold 面开题）
- cold 静态取证线首批：velmag_lt16_flag_8994(|位移|<$10 判定，入口=已证
  slot_script_tick_80c7 内 JSR 站 $8129(bcs)/$8180(bcc))、mode_state_remap_89b3
  ($0422 六分支重映射 $0359,x，尾汇合 JSR 已证 script_fetch_85d3；入口=已证
  script_tail_jsr89b3_8395 唯一 JSR 站 $8395)。两例程 cold，沿 b59 先例。
- b94 备弹：bank11 $BF57 4B 视口表(STATIC-DATA)+$BF5B 双相窗比较例程
  ([0xbf5b,0xbf03→0x0bfd3)，入口=已证 mode3_sched_bf00 内 JSR@$BF4B，尾
  JSR 已证 $C006/$9FC9)；再后=近-edge 191 冷块清单按簇消化+poke-tape 线。

### 92 批（851/19，DEBT 3425→**3373**，净新划 52 块/86 条，**warm 清零**）
- 四带 hist warm 尾一批收：bank4 slot_flag_clear_85cd(BNE 落点)、
  mov_accum_dispatch_8601($1E 四向派发，冷支 $8630/$8674 并入，span 尾=已证
  slot_record_ptrs)、rts_land_8aab(139 次)；conditions 成对 hitcond_gate_88e4/
  flag_clear_clc_898d；ppu rts_land_d881($FE62 返址)、park_spin_tail_fce1
  (自旋 68.9 万跳/3000f，NMI 栈切换退出口，销 ppu_park_spin 让位注记)；
  camera cam_copy_then_accum_db5f(heat 1654，b58 塌缩先例入口)。
- 本批后 warm=0；**剩全部为 cold 2347 块**(u0 243/u1 370/u2 106/u3 191/u4 162/
  u5 119/u6 326/u7 430)。
- b93+ 主战场=cold 面：poke-tape 工具线开题(给 cold 块合成触发输入带)，或按
  静态取证三档(predprobe/xrefs 静态站点/死变体登记)逐簇消化。

### 91 批（843/19，DEBT 3448→**3425**，净新划 23 块/23 条）
- 勘正 b90 口径：unit5 warm 实际只有 23 块(249 系含 cold 的总账)。本批以已证派发器
  script_dispatch_jmpi_8317(跳表 lo$832C/hi$834A 各 30 项)落点收口：slot_ptr_store_84d9
  (idx17 heat214，推进指针+存 $077C/$0784,x)、slot_ptr_restore_84f6(idx18 heat184，
  成对恢复)、stream_fetch_bcc_8375(idx02 冷，跳表静态项入口)。至此该跳表 30 落点
  全部落在已证 span；跳表体本身无 blocks 起点，注记不划账。
- 四带 hist 全景(b91 后)：**warm 仅剩 unit4 25/33 + unit7 3/3=28 块**；cold 2347
  块(unit0 243/u1 370/u2 106/u3 191/u4 162/u5 119/u6 326/u7 430)。
- b92 候选：unit4+unit7 warm 28 块尾巴一批清；随后转 cold 面(poke-tape 工具线开题)。

### 90 批（840/19，DEBT 3469→**3448**，净新划 21 块/44 条）
- 新工具线：hotmap 四带执行直方图把 pending 切 warm/cold：**warm 307/cold 1952**
  (idiom 覆盖 99.29%)。bank2 warm 实际只剩 3 个 RTS 落点、bank6 warm=13 块集中
  $186FD-$18781——"bank5 warm 23"旧口径作废；warm 大头在 phys unit5($14xxx-$17xxx)
  **249 块/329 条**，后续批次主矿。
- 本批划 6 例程：bank6 slot_flag_c0_86fd(尾吞 16B 零表)、flow_neg16_29_8715、
  script_nudge_gate_8739(每帧 9116 次热门，尾吞 TBL-8782)；bank2 rts_land_9ee6/
  a05f/ae20。孪生 $8727(cold)留待。
- b91 候选：unit5 249 块 warm 大矿(按 predprobe 分簇)；cold 面 poke-tape 工具线。

### 89 批（834/19，DEBT 3479→**3469**，净新划 10 块/15 条）
- **里程碑：bank2 $80CA 动画派发向量表 40 项全闭合**——最后 6 例程：anim_rts_836f、
  anim_init3_8370(尾落穿已证 $8397)、anim_relay2_85a0/anim_relay5_85f9(态迁 4/5，
  尾各吞 7B 表)、anim_opp_gate_85c2(对侧门)、anim_opp_mark_861f(对侧标记 #$20/#$7F)。
  入口证据全为表体静态向量。
- b90 候选：bank5 warm 23 块/bank6 13 块(b85 后未复查，动手前先跑 spans 覆盖核查)；
  $8254/$8258 三块"执行表址"勿划数据注记维持；cold ~2250 块 poke-tape 工具线待开。

### 88 批（828/19，DEBT 3492→**3479**，净新划 13 块/67 条）
- bank2 $80CA 动画向量表补齐 8 落点：行走孪生 ±#$0180(24 位累加 $ad:$a4，
  anim_walk_fwd_8287/back_82f3)、钳制微段 anim_clamp34_82db、rts stub anim_rts_83ea
  ($9DFD 返址 259 次)、初始化族 anim_init_83eb/init2_8418(#$1D 远跳)、anim_hop_8445
  (尾 JMP triple_jsr_9fbf 不返)、anim_tag_848d($c7==0x21 抓击标记+距离>>4 写对侧
  $0316)。入口证据=表体静态向量(b85 attr_vector 先例)。
- 勘正：$85A0-$87AD 族早在 statesvc anim5-9 已证——HANDOFF 候选清单过期，动手前先
  查 spans 覆盖。claim 工具"preclaimed=all"即此信号。
- b89 目标定稿($80CA 表收口批)：rts_836f($9DFD 返址 411)、anim_init3_8370(表 +$e)、
  $85A0 族 4 例程(表 +$1c/+$1e/+$20/+$22：85a0[85a0,85c2 含尾表 7B]、85c2[..,85f9)、
  85f9[..,8618 含尾表 7B]、861f[861f,866b) 对手 $004a 置 #$20+$0043=#$7f)——完成后
  $80CA 全表 40 项闭合。bank5 warm 23/bank6 13 块；cold poke-tape 工具线待开。

### 87 批（820/19，DEBT 3543→**3492**，净新划 51 块/64 条）
- bank2 槽动画派发落点：slot_restart_rts_823f(热 2604 RTS)、slot_timer_preset_825c
  ($0316,x←5/8+态清零，入口 $80AD 跳表热 194)、slot_offset_level_8542($29=±TBL-
  8599[$5C,x]→$9FD9 偏移相加→态迁 3，入口热 166；span 尾吞 TBL-858C/TBL-8599)。
  predprobe(fuzz_long 2 万帧)全链前驱实证，$c006 远跳返址 $854E 亦实证。
- 勘正：$825B/$85C1 处"乱析"是 off-by-one 错位——$825C 起 lda $43,x 对齐后整链通；
  线性 disph 表界处务必按 predprobe 执行流重对齐。
- b88 候选：$85A0 族($85A0/$85C2/$85F9/$861F 同构 handler+交错表，predprobe 窗
  $085a0-$086a0 已跑)、窗内残点 $82A5/$82C5/$830F/$832F/$846A/$84B2/$8531、
  散点 $836F/$83EA/$9EE6/$A05F；bank5 warm 23/bank6 13 块。

### 86 批（817/19，DEBT 3598→**3543**，净新划 55 块/84 条）
- bank7 记录寻址辅助对：record_index_guard_c8ad(压栈保护+div16_by_240 取记录号+
  $c933 表读 $13+JSR 定址，入口=5 个 JSR 静态站，调用方 camera/recordbuf 全已证)、
  record_ptr_c997($29:$2A=$C9D8+A×10，10B 记录定址，入口 JSR $c8f2/$cd3c 在已证
  例程内)；div16_by_240 span 延长 [c934,c997) 吞 $c933 记录基指针表(LC934/LC986
  重叠沿 b75 注记先例)。
- 勘正：bank7 phys 必带 0x1 前缀($1c8ad=lo$C8AD)——本批勘察初期用裸 $c8ad 读成
  bank2 镜像数据区，差点误判"乱析区"；warm/predprobe 的 phys 口径复验一致。
- b87 候选：bank2 残点 $8542-$858C 簇(热 319-637，lda $43,X 状态族，入口待 predprobe)、
  $823F rts(热 2604)/$825C-$827A/$836F/$83EA/$9EE6/$A05F 散点；bank7 $D881(入口
  RTS 落点仅 2 次/带，冷)/$DB5F(静态无站)；bank5 warm 23/bank6 13 块。

### 85 批（815/19，DEBT 3919→**3598**，净新划 321 块/452 条）
- bank2 属性流向量 handler 族 25 例程（entities）：$AE66 派发器(attr_vector_jmpi
  span 延长 [ae79,ae9d) 吞 18 项向量表体，沿 TBL-9383 先例)全部落点——HP 扣减对
  $ae9e/$aec0、状态窗口族 $aeeb/$af2b/$af63、面向异或择态 $af97、子流嵌套派发
  $afc2/$b019/$b10f(18B×2 偏移表随 span 尾)、BCD 记分 $b072、JSR $C006 对
  $b08a/$b096、面向存储族 $b0ab/$b0be/$b0c9/$b0ff、idx0 空操作 $ae9d、公共尾
  $b139(adv 推进+回跳续派发+CLC/SEC 双桩)、大例程 $b14b(JSR 静态站 $ad6b 热 604)、
  BCD odometer 族 $bdfb/$be29/$be5e(入口 $a341 静态站+span 内 JSR)。入口=表直入
  (计算派发，predprobe 20000 帧实证 ae66@ae66 转移)。
- 槽↔流模型注记：$11=己方槽/$12=对方槽/$29:$2A=流指针/($29),y=流字节；handler
  以 LDA #adv+JMP $B139 推进续派发；$041e=HP、$43=状态、$4a=极性、$030f=面向、
  $0486-88=六字节 BCD 记录、$048c-8e=最大闩锁。
- b86 候选已勘：bank7 $C8AD 族(静态 JSR 站 $c081/$c1e8/$c2b7/$c453/$c53c)+$C8FE/
  $C997 执行链(predprobe 实证真码，BRK 滑行段需先核 core BRK 语义与 $E0C4 向量
  处理关系)、bank2 残点 $8542/$823F/$836F/$83EA/$9EE6/$A05F、bank5 warm 23/bank6 13。

### 84 批（790/19，DEBT 3967→**3919**，净新划 48 块/81 条）
- 热微段批（热榜复算=v57 直方图扣 b80-83 span）：计算派发落点 7 例程——
  entities $b20c/$b210/$b4d0/$10a2d/$10aac + statesvc $14503；
  slot_x_gate_pair_8276 span 延长 [14276,14293)（+9 块 0 例程）。
- 入口证据分级写死：静态 JMP/JSR 站（$b1c1/$b409/$ad73）vs 计算派发（热 2451-7170
  无静态站）——后者在 doc 注记。
- 热榜剩余热点只剩两类：$fce1(永久否决)/$18739-$18781(bank6 乱析勿入) ⇒ 热区收口。
  b85 起转入 cold 池(五带从未执行 2624 块)+poke-tape 工具线。
- 闸门全绿(五带 10×PASS/0px×5 已核后提交 ab83eed)：IDIOM GATE 3135；cyc 74451263；
  compile_diff 600 无分歧；bundle 27506506B，smoke 791 双跑 PASS。
- b85 起点实测(blocks.json 口径)：未认领 2722 块/10338 条——bank7:543 bank2:526
  bank6:436(乱析勿入段在内) bank1:370 bank4:252 bank0:243 bank3:191 bank5:161；
  与 DEBT 3919(da65 粒度)并行记账。冷池收割需 poke-tape 工具线(b85 开题)。

### 83 批（784/19，DEBT 3969→**3967**，净新划 2 块/4 条）
- **TBL-$80CA 全表 k0-k135 闭环**：本批收 k133($9d9c 一次性 init：$0316=#9/$4a|=$80/
  尾 $9E38+$9DFD)/k134($9db5 $3c/$4a 清零)；k135=entities clear_visible_bits(已证)。
  派发口径复核：k=state−8 ⇒ k133/134=state $85/$86(&$7f 别名态)。
- log$9385-$9dbc 十六批起点窗至此全部收口(b80 186+b81 27+b82 35+b83 2=250 块)。
- 闸门：IDIOM GATE 3111 全过；cyc 74451263；compile_diff 600 无分歧；
  bundle 27502976B，smoke 784 双跑 PASS；五带跑中。
- 下一批 b84 起回 execun 热榜：bank4 log$8c86-$8d1a(heat 44.5K，注意与 b78/b79
  已证窗防撞)、bank5 $a289-$a38f、bank14 $c596-$c5f7、bank9 $132dd-$132f2、
  bank4 $866b-$8835 余量；cold 池 poke-tape 工具线待开。

### 82 批（782/19，DEBT 4004→**3969**，净新划 35 块/99 条）
- 收 k114-129(idx106-121)十六例程(statesvc 98→114)：装载/snd 族(JMP $9A57 共享尾)、
  装态 $33/$37/$39/$3a、TBL-9AE1/9AD5 转状态、$9b2f $6c 重定向、伙伴距离追踪 ±4
  ($9d46→尾跳 $3f)、$9d9b 空操作(k129-132 四槽共享，TBL 实读权威)。
- span 尾并表/岛沿先例：state70 并 [9a5c,9a7d)(REC-9A5C+TBL-9A61/9A65/9A71)、
  state72 并 TBL-9AD5/9AE1、state79 并 [9c59,9c7f)(TBL-9C59/9C63+REC-9C6A)。
- 勘正销账：k135=$9dbb=entities clear_visible_bits 已证；TBL 全表 k128-135 实读
  $9d46/$9d9b×4/$9d9c/$9db5/$9dbb(b79"k128+ 死项"误判已在 81 批注)。
- b83 收尾仅剩 k133($9d9c 一次性 init)/k134($9db5 $3c/$4a 清零 fallthrough) 两例程，
  窗 [9d9c,9dbb)——之后 TBL-$80CA 全族 128 槽闭环。
- 闸门：IDIOM GATE 3103 全过；cyc 74451263；compile_diff 600 无分歧；
  bundle 27501578B，smoke 782 双跑 PASS；五带跑中。

### 81 批（766/19，DEBT 4031→**4004**，净新划 27 块/44 条）
- 勘正：**state=k+8**（派发 $A370 以 s−8 入 TBL-80CA 槽；k−8 系误读）——b80 九个
  例程名已改名(state4f_timer_9385/state50_handoff_9423/state51_handoff_94a7/
  state52_release_9518/state53_flag_setter_95a1/state54_reset_9617/state55_release_9659/
  state58_arm_97cb/state59_relay_97fb)，验证：state$28→k88($9423)、$2d→k93($9659)、
  $2e→k94($96df) 与 TBL 实读吻合；台账 b80 块加勘正注(岛=真实状态码记录，不受影响)。
- 收 k98-113(idx90-105=state $5a-$6f)十一例程(statesvc 87→98)：$2e/$2f/$30/$31/$32/
  $3c/$3d 中继、通用倒计时 $9933(k104-109 六槽共享，TBL 实读权威，TBL-9963[13B]
  并 span 尾沿 TBL-9383 先例)、一次性装载族($3b 尾跳 $9fbf/$68 init/$5b 倒计时)。
- 8 岛 REC-980C(b80 遗留销账)/9848/98B7/98DC/992E/9996/99E2/9A25 块均 R* 已账 0 新划。
- TBL-80CA 全表权威实读落档：k114-127 handlers $9a31/$9a7d/$9a9e/$9aed/$9b12/$9b2f/
  $9b6b/$9b9b/$9bf2/$9c20/$9c7f/$9cec/$9d0d/$9d2b；k128=$9d46/k129-132=$9d9b/
  k133=$9d9c/k134=$9db5/k135=$9dbb(state $78-$7f 可达，b79"k128+ 死项"系误判)——
  b82/b83 收。
- 闸门：IDIOM GATE 3039 全过；cyc 74451263；compile_diff 600 无分歧；
  bundle 27492197B，smoke 766 双跑 PASS；五带跑中。

### 80 批（755/19，DEBT 4217→**4031**，净新划 186 块/234 条）
- 表基址勘定（纠旧口径）：TBL-$80CA pairs 真基=buffer 索引 0x80CA(=phys 0x80BA)，
  读点 LDA $80CA,Y/Y=2k；四锚点(k29→$886D/k45→$8C86/k75→$90AA/k86→$9321)暴力搜
  + predprobe($978a 20×/$97fb 115×)互证。注意 rom_image 返回含 16B iNES 头，
  phys p → rom[16+p]。
- 收 k87-97=idx79-89 十一 handler(bank4 log$9385-$980C)入 statesvc(76→87)：
  连体交接/释放族($1E/$1F/$1B/$1C 伙伴写)、伙伴 $7F 冻结、16 位倒计时+纵坐标
  分档(screen_edge_clamp_96df)、TBL-97B9 伙伴门、装态 $55、换态 $2D 中继。
- 岛边界改走权威通道（不再靠猜）：handler 尾 LDA #NN/JSR $A370(已证)→TBL-A390
  (4B/态 prog/rec 对)反查。本批 6 岛 REC-94A0/9513/959C/9610/96CE + TBL-96D9/
  97B9；6 岛 b70/b71 窗已记账 0 新划。k97 之岛 REC-980C($2d prog$980c/rec$9818)
  留 b81 与 k98($9823) 同窗。
- k98-127 未证(窗 [9823,9dbc) 约 30 块级残量)；~~k128-135 死项~~(八十一批勘正：
  TBL 实读 k128-135=$9d46/$9d9b×4/$9d9c/$9db5/$9dbb 可达)——b81/b82 续收；
  $9933 被 k104-109 六态共享；k129-131=$9d9b 系 entities 例程防撞。
- 勘正注记：TBL-9383(2B)落 b79 span 尾系既定『自读表藏 span 尾(VEC-8F2B 先例)』
  口径，非漏账；b79 文档中"未证 $A370"系 $A370 获证(b71)前旧口径，b80 起统一"已证"。
- 闸门：IDIOM GATE 2995 全过；cyc 74451263；compile_diff 600 无分歧；
  bundle 27485547B，smoke 755 双跑 PASS；五带待核。

### 79 批（744/19，DEBT 4293→**4217**，净新划 76 块/129 条）
- 重大勘定：TBL-$80CA 派发对表实延伸至 k127(state&$7F，$80AD asl 丢 bit7)——b70
  窗只到 k66($8151)。本批收 k75-86=idx67-78 十二 handler(bank4 log$90AA-$9385)
  入 statesvc(64→76)：换态中继族/16 位行走(TBL-92B0)/爬行(TBL-9122)/双流装载
  (TBL-914F/9159)/连体伙伴复位与锁定族。
- k87-127 未证(约 30 handler，$9385-$9DB5)+k128-135 死项(state$80+ 不可达)——
  b80/b81 续收；$978a/$97fb 已有实测入口(20×/115× long带 predprobe)。
- 穿插岛 9 处全部已随 R* 划账(0 新)；REC-90B7(b75 遗留)销账；TBL-80CA 延长段
  $8152-$81C9 已随 R* 划账。
- 入口：$80AD 实测 $9247 84×/$9321 4×(fuzz_long 20000f)；余冷=TBL 表对 raw。
- 闸门：IDIOM GATE 2951 全过；cyc 74451263；compile_diff 600 无分歧；
  bundle smoke 744 双跑 PASS；五带 10×PASS/0px×5。

### 78 批（732/19，DEBT 4409→**4293**，窗内 115 块(净新 84/尾借 32)+1 岛）
- idiom/statesvc.js +8：bank4 log$8A51-$8C74 TBL-$80CA idx37-44(k=idx+8 口径，
  raw 表项 $8124-$8134)——服务态机族 7 handler(主态机 $8A5D 含 $8AF4/$8B0F/$8B26
  子体与共享尾 $8AF0)+idx41/$8BDF 装态 $49 族。
- 两处勘正（表实读 $8124-$8134）：①$8BDF 体原被误并入 $8B89 span——span 缩至
  $8BC2 rts，$8BDF 独立例程；②初稿重复例程 slot_stream_select_8c91 删除——
  $8C86(idx45) 已证 b70 slot_stream_arm_8c86(实测 1932×)，$8C91 无站点 0 前驱；
  "$8C8E 残迹"说法作废(系表位误读)；初稿批注 idx45-52 系 raw k，正字 idx37-44。
- 岛 [8c75,8c85)=REC-8C75 16B=TBL-$A390 a338 对 $8c7e/$8c75 双读勘定。
- 入口：$80AD→$8A5D 164×(tape_long)；余 7 点带冷=TBL 表对 raw；$8BDF predprobe
  3600f 0 前驱。注：本批源码随 77 批提交(626ef98)混入(彼时 bundle/台账 724 口径)，
  本批补齐验证与账目。
- 闸门：IDIOM GATE 2903 全过；cyc 74451263；compile_diff 600 无分歧；
  bundle SMOKE 732 双跑 PASS；五带 10×PASS/0px×5。

### 77 批（724/19，DEBT 4544→**4409**，净新划 135 块/151 条）
- idiom/statesvc.js +9：bank4 log$886D-$8A2B TBL-$80CA idx29-36 八 handler（pose7 装载族
  D/计时三段/双快照/$bf 换态门/清零式 + state$08 旁观 $39）+ bank5 $A22B=partner_load_a22b
  （b71/b74/b76 三处未证注记销账；JSR 站点五处双带实测 28+10×）。
- 岛 [88f6,88ff)=REC-88F6 9B=TBL-$A390 指针对 $A3B8/$A3BC 四读勘定（da65 粒度 0 新划块）。
- 入口：已证派发器 $80AD 实测直入 $88FF 50+27×/$896C 24×/$89A6 66×；余五点 TBL idx 表对 raw。
- 闸门：IDIOM GATE PASS 2871 fails 0；cyc 74451263；compile_diff 600 无分歧；
  bundle 27465759B smoke 724 双跑 PASS；五带 10×PASS/0px×5。

### 76 批（715/19，DEBT 4665→**4544**，净新划 121 块/122 条）
- bank4 双窗 [866b,86b2)+[876b,886d) TBL-$80CA idx18/19/25-28 六 handler 入 statesvc(41→47)：anim6 计时卸任($43,x≥8→0)/anim5 自锁($43,x|=$80)/state26 $041E,x 门控($28/$26/$12)/pose7scale 三变体 A/B/C($0316=$02/03/04、$0325=$03/05/06、$9DC6 自加倍参 #$04/06/08，B/C 尾 jmp $87F1 借 A 尾)。
- 入口=已证 $80AD 实测直入 $866B 140×/$876B 284+105×/$87BF 106+1+12×/$8803 80+77+3×(long+fuzz_long)；$8693/$8838 带冷态=TBL idx19/28 表对 raw。
- $A22B 三站点($87C6/$880A/$883F)未证注记=b77 收编(TBL-$A28A 宿主)；勘正 b75『$9FD9 未证』误标(实已证 entities 族，已单独提交更正)。
- 闸门全绿：stage1 524280/0、IDIOM **2835**、cyc 74451263、compile_diff 600、bundle 27459801B、smoke 715 双跑、五带 10×PASS(5×0px)、span 基线 4 不变。

### 75 批（709/19，DEBT 4680→**4665**，净新划 15 块/36 条）
- TBL-$80CA idx62-66 五 handler 入 statesvc(36→41)：槽位联携族——$1C/$1D 选态($03C1 bit1)、$1E 互指结偶($044A 互写+伙伴 #$70+挂流)、$41/$10 成对观察($0043,Y 离 $24 换态)、$9004 倒计时+TBL-$908F 表驱动伙伴换装($00BF 值域 $12-$1C)。
- TBL-908F 29B 表基藏于 $9004 尾代码 [908f,90a1)(实读 [90a1,90ac)，沿 VEC-8F2B 先例)；岛 REC-8F68/8FC9=TBL-$A390 state $1C/$1D/$1E 流程序。
- 勘正：$9FD9 实已证(entities slot_to_zp_offset_9fd9/slot_record_copy_9ff5)——b75 注记误标未证，已改；$90B1/state $1F 岛 REC-90B7(prog$90b7/rec$90be)在窗外=b76。
- 入口=TBL 表对 raw(三盘 predprobe 0 转移=带冷态，沿 b73 惯例)。闸门全绿：stage1 524280/0、IDIOM **2811**、cyc 74451263、compile_diff 600、bundle 27455782B、smoke 709 双跑、五带 10×PASS(5×0px)、span 基线 4 不变。

### 74 批（704/19，DEBT 4761→**4680**，净新划 81 块/85 条）
- TBL-$80CA idx20-24 五 handler 入 statesvc(31→36)：anim7/8 计时卸任($43,x→0)、anim7/8 到点换态 #$18(续接 b70 state $18 族)、anim9 倒计时(#$12，X<2 改 #$0A)；共用件 JSR $A026/$A329/$9DE5。
- b71 obj_gate_cond_a329 五静态宿主站点($86C4/$86E7/$870A/$872D/$8750)自此全闭环。
- 入口=已证派发器 $80AD 实测直入(60/48/17+1/24/77+1×/long)+TBL 表对双证——热态 handler 首次拿到运行时直入证据组。
- 闸门全绿：stage1 524280/0、IDIOM **2791**(=2771+5×4)、cyc 74451263、compile_diff 600、bundle 27451624B、smoke 704 双跑、五带 10×PASS(plain 5×0px)、span 基线 4 不变。

### 73 批（699/19，DEBT 4783→**4761**，净新划 22 块/26 条）
- TBL-$80CA idx48/49/50 三 handler 入 statesvc(28→31)：$8D24(init18 装定+$FC20 音效+计时卸任，含 4 条非法前导，SRE 回写副作用保留)、**$8D49(state13_flip=当年引擎停止崩点 pc$8D49 正主)**、$8D80(state14_gate)。
- 入口=TBL 表对 raw(状态码门控沿 b70；四盘 0 命中=带冷态，同族 $8D91 实测 1758×/long 佐证派发)。
- 三岛划账=TBL-$A390 勘定逐态闭环：REC-8D1B($12 prog$8d1f/rec$8d1b) 9B、REC-8D77($13/$14 共享 rec) 9B、REC-8D8D($14 prog) 4B。
- 闸门全绿：stage1 524280/0、IDIOM **2771**(=2759+3×4)、cyc 74451263、compile_diff 600、bundle 27449099B、smoke 699 双跑、五带 10×PASS(plain 5×0px)、span 基线 4 不变。

### 72 批（696/19，DEBT 4833→**4783**，净新划 50 块/80 条）
- 两热榜收口跨两域：sprites+1(record_emit_c596)、entities+1(slot_classify_b2dd)；claim 复算两窗零残余、span 基线 4 不变。
- record_emit_c596(bank14)：$05B1 游标→$04B1 记录区 5 字节项发射器+jmp 自回环；与 b62 oam_scan_wrap_c5e7 拼合闭环(其"出 span"环首实为 $C5E1，已勘正其 doc)；入口 JSR@phys$1c158(1115×/fz)+phys$1f493(3×/fz)；jsr 未证 $E2E6 透明注记。
- slot_classify_b2dd(bank9)：t=($6A,x&$70)>>4∈{3,5} 弃权、扫 $003C 空槽、$00BF,Y←TBL-$B364[t]/#$1C/#$19、$004A,Y|=#$20；入口=已证 cam_dist_gate_a597 JSR@phys$125cb 实测 1575×/fz；TBL-B364 6B 入 STATIC-DATA(435→436)。
- 闸门全绿：stage1 524280/0、IDIOM **2759**(=2751+2×4)、cyc 74451263、compile_diff 600、bundle 27447322B、smoke 696 双跑、五带 10×PASS(plain 5×0px)。

### 71 批（694/19，DEBT 4902→**4833**，净新划 69 块/188 条）
- bank5 log$A000-$BFFF 槽状态机 helper 群 9 例程并入 statesvc(19→28)；R 窗 [a289,a28a)+[a2a9,a390) 零残余。
- 核心 $A370 换态器：A 索引读 TBL-$A390(64 项 4 字节)→$29:$2A 流程序+$2B:$2C 记录基+jsr 已证 $9F98/$9DE5——b70 换态族尾 jsr $A370 引用坐实；实测 8d91→a370 1588/501×；state $11-$1B 项=b70 九枚 REC 岛的装定者闭环。
- $A2A9/$A2AF 距离清扫 init/body（已证 $80A9 span JSR@$80C4 实测 4673/4931×，链 init→已证 $A2AB→body→已证 $A310/18）；$A319 六十计数清零；$A289=未证 $A22B 尾 rts 残账；$A329/$A338/$A34C/$A359 入口=静态 JSR 站点+predprobe 实测。
- STATIC-DATA 新登 2 表：TBL-A28A 31B(读点=未证 $A22B 注记)、TBL-A390 256B(读点=本批 $A370；含 da65 误析块 5 枚 98 条划账)。
- 闸门全绿：stage1 524280/0、IDIOM **2751**(=2715+9×4)、cyc 74451263、compile_diff 600、bundle 27445394B(文件字节)、smoke 694 双跑、五带 10×PASS(plain 5×0px)、span 零新增重叠(基线 4 不变)。

### 70 批（685/19，DEBT 5073→**4902**，净新划 171 块/236 条）
- 新域 statesvc：bank4 log$8000-$9FFF 槽状态机 TBL-$80CA(67 对向量，已证派发器 $80AD jmpi($29)@$80c7) idx45-61 落本地 14 handler + W3 已证例程 rts 残尾 5 枚=19 例程；W1 [8c86,8d1b)/W2 [8d91,8f51) claim 零残余。
- 入口分档：9 例程=80ad 直入实测($8D91 1758/565×、$8C86 1932×、$8E6D 289×、$8DEE 144×、$8F05 127×、$8E4C 165×、$8ED5 104×、$8E90 8×、$8D0E 26×)；5 例程=TBL 表对 raw($8CFA/$8DC2/$8E14/$8E32/$8ED8 状态码门控证据式)。
- 勘正三处 da65 错位解码锚：$8DEE/$8E32/$8E90 才是真入口(原锚 $8DF9/$8E39/$8E97)。$8F05 stride-2 表基 $8F27/$8F35 与本体尾代码字节重叠(原作者 trick)，实测仅槽 $bf,X=2→$8F47/$8F4A；VEC-8F2B+TBL-80CA+9 记录岛 11 表窗入 STATIC-DATA。
- 换态族尾 `lda #$NN; jsr $A370`：$A370 与 TBL-$A390 未证入 b71 候选；$C006=bank14 跳转表项 phys$1c006→已证 $FC20。
- 闸门全绿：stage1 524280/0、IDIOM **2715**、cyc 74451263、compile_diff 600、bundle 27440507B(文件字节口径同 b69)、smoke 685 双跑、五带 10×PASS(plain 5×0px)、span 基线 4。

### 69 批（666/18，DEBT 5136→**5073**，净新划 63 块/151 条）
- bank6 B 窗 log$8B56-$8ED2：TBL-884D 远端落本地页 17 例程入 scriptcmd(51→68)；17 段零缝隙，b68+b69 拼合 log$8800-$8ED2 整段闭环。
- 入口=far 表对 raw(idx5/6/10/12-15/18/20/21/23-26)+双入口 wave_count($8CE4 phys$295a3 注记)+mode4_gate(phys$1c51f/591 注记)+boss_advance(已证 $98D4)；双带 0 观测=far op 门控证据式。
- 语义簇：双玩家提示门/boss 三态计量机/抓取四态序列($9759 判定+FEFD 装载)/滚动步进/共享尾 $8C34 三汇入/$8E86=stage_gate 姊妹形。
- b68 注记的 B 窗站点 $8e01/$8e06/$8e0a 闭环为 slot_rec_gate_8dfc 内部。
- 闸门全绿：stage1 524280/0、IDIOM 2639、cyc 74451263、compile_diff 600、bundle 27430277B、smoke 666 双跑、五带 10×PASS(plain 5×0px)、span 基线 4。

### 68 批（649/18，DEBT 5244→**5136**，净新划 108 块/209 条）
- bank6 A 窗 log$8800-$8B55：TBL-884D 28 对 far 表本地端 15 例程入 scriptcmd(36→51)+表窗 56B；A 窗与已证 span 拼合全域零缝隙（claim 复算零残余）。
- 双带实测坐实 neg_scan/stage_slot_svc/slot_rec_load 三入口（715/974×、257/551×、2×/2×）+skip_tramp 1×；box_gate/p1_service 走 far 表 idx0/1（972/1525×、75/104×）。
- 勘正：E 缝块 18a3d/18a53/18a67/18a6d=mode34_89f7 分支体、188ef=rec_eq4 尾 rts，span 扩界销账；取证头记 16 例程系含表差一（实 15+1 表）。
- 表远端 idx12-15/18/20/21/23-27 handler 群归 b69（$8B56-$8ED3 主体）。
- 闸门全绿：stage1 524280/0、IDIOM 2571、cyc 74451263、compile_diff 600、bundle 27422543B、smoke 649 双跑、五带 10×PASS(plain 5×0px)、span 基线 4。

### 67 批（634/18，DEBT 5450→**5244**，净新划 132 块/206 条）
- bank6 log$8ED3-$92D4 关卡脚本命令派发簇 36 例程全入新模块 **scriptcmd**(0→36，index.js 第 18 域)：$8F18 派发器（记录流命令字节 ASL 分表：低 op TBL-8F6D 29 对 raw 逐对实测/高 op TBL-8FA5 2 对，压 $8F/$6B 伪返回 jmpi 入 handler，$8F6C 续跑点，$92C6 续取环）+ $8ED3 门前服务（far_dispatch_8825 帧链 4558/4816× 实测）+ 34 个命令 handler（spawn/装载/候键/计分/boss/演示等）。窗口 39 段零缝隙。
- STATIC-DATA 418→421：TBL-8F6D 58B（新划误析块 18f84 13条）/TBL-8FA5 4B/TBL-902F 10B（R* L902F 登记不重复）。勘正：$91D0 span 尾界 $91DF RTS 后（raw 复核 $91DF=60）。
- 入口三档：$8ED3/$8F18/$8FA9/$8FCC/$8FDF/$9039/$904E/$9086/$90BC/$927A 实测；其余 25 handler=表对 raw+派发器已证+四带 0 观测=op 码门控（b62/b66 证据式）；$D140/$CF31/$CF83/$CFBB 未证透明注记。
- 工具勘正：claim_check 系列 span 正则漏配 `[[..]]` 双括号（b66 恰逢全新区块未出错）——本批起用修正版；blocks.json 在 [190C9,192D5) 仅 2 块键，handler 字节 0 划账但照常例程化。
- 闸门：stage1 524280/0；IDIOM GATE PASS 2511(=2367+36×4，零新增 LIMIT 跳过)；cyc 74451263；compile_diff 600 无分歧；bundle 27415144B；smoke 634 双跑；五带 10×PASS+5×0px；span 基线 4 不变。

### 66 批（598/17，DEBT 5729→**5450**，净新划 279 块/425 条）
- bank6 log$92F7-$98E3 实体窗 21 例程全入 entities(309→330)：stage 旗标守卫/推进/初始化链、玩家出生、抓取对服务($9683=far 表 $884D idx4 raw 实测坐实)、命中标志双变体、配对模式选择、矩形包含判定等；取证闭环 31 段零缝隙。
- 勘正 3 例：$948F 首守卫 and #$10/bne $94A7($9493=真码)；TBL-94E4=3B($94E7=inc $0422 为 beq/bne 目标代码)；$95AD=ldy #$02 代码(TBL-959E 止 $95AC)。disph 按 da65 边界打印、运行时打破静态边界——以 raw 字节重解为准。
- b60/b62/b64『未证宿主 $19539/$19507/$1950a/$1950d』注记自此销掉（stage_init_chain_94fe 双级门控）。$9683/$9770/$98B6 三簇 long+fuzz 双带 0 观测=模式门控（b62 证据式，非死变体）。
- STATIC-DATA 408→418（10 表，新划误析块 3；R* L9488/L9560/L9845/L985A/L987E/L98A4 登记不重复）。
- 闸门：stage1 524280/0；IDIOM GATE PASS 2367(=2285+21×4−2，stage_advance_94a7 s0/s3 参照侧 LIMIT 病态守卫跳过，余 2 状态一致；存量 23 状态基线跳过不变——skip 定位脚本复测确认，非常规 LIMIT 面扩大)；cyc 74451263；compile_diff 600 无分歧；bundle 27399485B；smoke 598 双跑；五带 10×PASS+5×0px；span 基线 4 不变。

### 65 批（577/17，DEBT 5740→**5729**，划 15 块/63 条）
北带数据区+attract 串区+$FE1F 死变体带：timing 15→16（delay_dec_scan_dead_fe1f，
xrefs 0 站+五带 0 转移+静态不可达三证）/input 9→10（pad_ror_pair_dead_fe3d，
块 1fe55 R3 已划 0 新块，尾界 $1FE62=已证 oam_dma_trigger_fe62 起点 exclusive）。
STATIC-DATA 403→408：TBL-E0FD 35B（串指针对，读点 table_window_bounds 已证 span；
$E1xx 指针表 LDY $E105,x@phys$17ca6 宿主未证注记）、TBL-E120 244B（$1e/3a/54/66/
30/70 图案表，$E0F2-$E0F8 计算指针间接读）、TBL-E2FA 142B（精灵序列正文指针表
71×2B，读点 d741/e247/e296 三已证 span，新划误析块 1e361）、REC-E388 1040B
（序列正文流，($29),Y 间接读，$E6E8=collect_sort jmpi 已证，新划 6 块）、STR-F800
682B（attract 串区，读点 attract_text_driver lda ($29,x)@$fb18，f6fb 指针落码区
语义待考注记，新划误析块 4）。**勘正**：b63 TBL-E885 块 1e886 双划 LE886、b64 TBL-FBA7 块 1fba7/1fbc6 双划
LFBA7/LFBC6、b61 TC28 块 $CE29 双划 LCE29（同实体 7B 3条）⇒ 先 +4 回冲
（5740→5744）再划批 65 的 15。**新疑点存查**：b58 VF3D7/VF47D/VF568/PF710、
b59 VF162/VF172/VF2E5 窗口与 R* L 条目重叠（b59 数据段 5 块窗口内 4 块全属
R* 已划），因 b58/59 未逐块列账+DEBT 系 label-block 粒度(10272)≠blocks.json
(12338)无法块级复算，未动账待审。

### 64 批（575/17，DEBT 5868→**5740**，划 128 块/181 指令）
南带 log$FAAA-$FFDA(phys$1faaa-0x1ffda) 收编 12 例程+1 表：attract 13→18
（attract_text_driver_faaa=串/标题驱动，入口=已证 main_init span JSR@$ED7C+tape_long
实测 1×；pad_idle_wait_fb91 热 1167×；pad_idle_wait3_fb9c/string_char_sel_fc04 静态站点；
soft_reset_ff85=**RESET 向量 $FFFC→$FF85 正主**，boot 实测 (0@8000)→(1ff85)，b63 提前
引用"已证 $FF85"自此坐实）、ppu 35→36（e8_bit20_clear_fce3 实测 4-5×+1×+1×，
$19507 未证宿主注记）、banking 24→25（far_guard_tail_ff5a=桥守卫失败支冷路径，
**勘正**：前次"30×/10×"系 grep 误配，实测五带 0 转移）、interrupts 14→16
（nmi_glue_ff69/6c=已证 dispatch span 冷/热支，实测 106-6565×/1546×）、input 6→9
（pad 稳定采样/快照死变体三族 $FDA2/$FDB8/$FDD4，xrefs 0 站+五带 0 转移）。表=TBL-FBA7
57B(attract 串号/难度/页指针区，读点全在驱动 span，含误析块 2)。未收：$F800-$FA99
字符串区+碎块 11 个(→批 65)。闸门：stage1 524280/0、IDIOM GATE PASS **2277**、
cyc 74451263、compile_diff 600、bundle 27384686B、smoke 575×2、五带 10×PASS(5×0px)。
### 63 批（563/17，DEBT 5939→**5868**，划 71 块/117 指令）
北带 log$EBE0-$EE22(phys$1ebe0-0x1ee22) 收编 11 例程+3 表：interrupts 9→14
（nmi_stub_ebe0/6 已证 span 内分支冷支、irq_service_ec7d/ecb7=jmpi 表 $EC64
模式 1/3 与 2 服务(表项静态站点，attract 期 0 观测=模式门控)、irq_mode_gate_ecdd
$F4∈{1,3} 写 $2000/$2005 他模式空 RTS）、scenemode 24→25（main_init_ed0d=RESET
桩 $FFD9 JMP 唯一入口+boot 带实测 1×，**$ED70/$ED73/$ED76/$ED79/$ED85 未证宿主
注记自此销掉**）、ppu 34→35（screen_bit2_clear_e798 双已证宿主站点 $E21A/$F6A7）、
attract 9→13（ee07/11/17 表字节对胶合+ee1d 死支）。表=EC28 NMI 口序列表 12B、
EC64 IRQ 向量表 8B、E885 jmpi 指针表 8B(已证 cmd_fetch_dispatch 索引读)。
未证透明注记：$D99B/$FAAA/$EEE4/$D7F9 中段。闸门：stage1 524280/0、
IDIOM GATE PASS **2233**(+44 无 LIMIT 跳过)、cyc 74451263、compile_diff 600、
bundle 27376040B、smoke 563×2、五带 10×PASS(5×0px，BANDS_EXIT=0)。
### 62 批（552/17，DEBT 6078→**5939**，划 139 块/165 指令）
bank7 log$D6D0-$D881(phys$1d6d0-0x1d881) 精灵流服务/清屏装载带 8 例程：sprites 4→7
（sprite_stream_service_d6d0 热@$EDA2 859-4558×主宿主、sprite_seq_reload_d741 双组 16 项
序列→$04B1、oam_hide_partial_d828 静态站点@phys$1950d 证据式）、ppu 29→34
（zp_clear_dd_dead_d7f7/ram_clear_0300_dead_d803/e8_2bit_set_dead_d865 三死变体、
ppu_bulk3_d851 三段 PPU 批写、screen_clear_seq_d875 八已证站点各 1×）。
$D826 两字节=清屏环终止常数与代码复用随 span 头部登记；hide_all_sprites span 让位；
$E2E6 族未证透明注记。闸门：stage1 524280/0、IDIOM GATE PASS **2189**(2192-3，
3 状态参照侧 LIMIT 病态守卫跳过=既有惯例)、cyc 74451263、compile_diff 600 无分歧、
bundle 27368460B、smoke 552×2、五带 10×PASS(帧缓冲 5×0px，BANDS_EXIT=0)。
### 61 批（544/17，DEBT 6232→**6078**，划 154 块/182 指令）
- bank7 [phys$1cd20,0x1ced7) CHR 流脚本引擎族 cmdstream+4：cmd_script_exec_cd20(入口/头解析/
  精灵槽交换支/尾 park+$E8|=#$18)、cmd_script_dispatch_cdc6(三 span：环+$20 地址支+jmpi
  四 handler+$CDEA 递归子流；让位 TC28 表与已证 $CE63 行环)、cmd_ptr_advance_ce9d($29+=$19)、
  cmd_ppu_fetch_ceaf($2006 写址/$2007 双读 PPU 口取由，$2A≥$80 走 $CED7 CPU 直读出 span)。
- 入口：宿主 JSR@$C0AB(已证 span 静态站点)/@$EF42(五带各 1×)/@$F1EB(已证)/@$FB1D(未证,实测)；
  取由/派发五带热(数百×/带)。STATIC-DATA TC28 8B(da65 把表字节误析成块 $CE29，随表销账)。
- 闸门：stage1 524280 fails 0、IDIOM GATE 2160(=2144+4×4)、五带 5×PASS+5×PASS、cyc 74451263、
  compile_diff 600 无分歧、bundle 27362174B、smoke 544 双跑；span 重叠基线 4 不变。

### 60 批（540/17，DEBT 6392→**6232**，划 160 块/176 指令）
- 整带 [phys$1ee28,0x1f027) log$EE28-$F026 演示/标题宿主带收口：5 例程——attract+2
  (attract_screen_init_ee28、attract_park_loop_ef1f 双 span 挖空 $EFD2-$EFD7 归已证 wait_frame_ge1)、
  timing+2(nmi_handshake_eeca、delay_58_ef19 死)、ppu+1(e8_spr_bit_pair_ef08 死)。
- 入口：$ED70→$EF1F 五带各 1×(boot 带热 $F00A→$EFEB 19857×、$F001/$F003 2857/2826×)；
  $ED85→$EE28 四带 1×；$EEB8→$EECA 1×+静态站点 phys$19539；死变体=无调用点+五带 0 转移。
- **[phys$1ee28,0x1f800) 真实未认领=0**（356 块含 58/59 批数据段；勘正：dock E 北带
  [0x1e000,0x1ee28) 93 块与南带 [0x1f800,0x20000) 139 块不在收口范围，61 批候选）；
  销掉 58/59 批宿主注记 $EFDE/$F003/$EF1F/$EF45/$EF5B；残余注记=胶带状 [0x1edd9,0x1ee23)
  ($ED70/$ED73/$ED76/$ED79/$ED85，转移均有实测)与 $EB5B/$EB80/$EB83/$EB86/$ED25/$EFB5/$F073/$FB20。
- 闸门：stage1 524280 fails 0、IDIOM GATE 2144(=2124+5×4)、cyc 74451263、compile_diff 600 无分歧、
  bundle 27357312B、smoke 540 双跑；span 重叠基线 4 不变。

### 59 批（535/17，DEBT 6455→**6392**，划 63 块/69 指令）
### 58 批（527/16，DEBT 6719→**6455**，划 264 块/276 指令）
### 57 批（508/16，DEBT 6936→**6719**，划 217 块/286 指令）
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
### 55 批（496/16，DEBT 7063→**6972**，划 91 块/195 指令）
### 54 批（495/16，DEBT 7385→**7063**，划 322 块/404 指令）
### 53 批（488/16，DEBT 7455→**7385**，划 70 块/240 指令）
### 52 批（481/16，DEBT 7680→**7455**，划 225 块/312 指令）
### 51 批（465/16，DEBT 7760→**7680**，划 80 块/240 指令）
### 50 批（452/16，DEBT 7891→**7760**，划 131 块/156 指令）
### 49 批（442/16，DEBT 7979→**7891**，划 88 块/114 指令）
### 48 批（426/16，DEBT 8122→**7979**，划 143 块/155 指令）
### 47 批（409/16，DEBT 8310→**8122**，划 188 块/260 指令）
### 46 批（393/16，DEBT 8542→**8310**，划 232 块）
### 45 批（378/16，DEBT 8680→**8542**，划 138 块）
### 43+44 批（368/16，DEBT 8781→**8680**，划 55+46=101 块）
### 42 批（360/16，DEBT 8943→**8781**，划 162 块）
### 41 批（338/16，DEBT 9008→**8943**，划 65 块）
### 40 批（323/16，DEBT 9069→**9008**，划 61 块）
### 39 批（318/16，DEBT 9626→**9069**，划 **557 块/669 指令**，h36 实测 **99.01%** 达成①覆盖线）
### 38 批（292/16，DEBT 9638→**9626**）
### 37 批（280/16，DEBT 9641→**9638**）
### 36 批（277/16 不变，DEBT 9641 不变——scenemode span 扩界批）
### 35 批（277/16，DEBT 9646→**9641**）
### 34 批（272/16，DEBT 9651→**9646**）
### 33 批（267/16，DEBT 9654→**9651**）
### 32 批（工具/台账批，例程数不变，DEBT 9827→**9654**）
### 31 批（工具/台账批，例程数不变 264/16，DEBT 10009→**9827**）
### 30 批（工具批，例程数不变 264/16，DEBT 不变 10009）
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

## 4. 下批候选（当前口径见「热榜勘正」节与 60 批节；本节为 42-46 批历史口径，仅"勿入"清单仍有效）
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

### 触屏静音钮修复（2026-12-06，本 commit）
- 用户实况：手机上静音钮点不动。复现机理（headless CDP 多点触摸实证，blank 页同样中招）：
  一指按住他处时 Chromium 对第二指的 tap 不投递/错投事件（实测摇杆持指+点钮：
  pointerup@pad#另一指 id，钮上收不到任何 up/click）；摇杆的 setPointerCapture 还会
  主动劫持他指 pointerup（log 见 gotpointercapture@pad）。
- 修法：①摇杆/跳/AB/Start/Select 全去掉 setPointerCapture（触摸 pointer 本锚定初始目标，
  摇杆 move/up 挪到 window 按 pointerId 过滤，滑出元素外实测仍跟手）；②静音钮三路兜底
  b@pointerup + b@click + window 捕获 pointerup/touchend 坐标命中自判，lastFire 300ms 去重。
- 验证矩阵全绿（t5/t11 脚本 /tmp/v60/mute2/，CDP 正确语义=touchEnd 携带被释放点）：
  摇杆按住点钮×2、跳/B 两指按住点钮×2、首指即点钮、全屏、桌面 click 单次、M 键、摇杆拖出
  边界仍跟踪+松手复位。旧 E2E 盲区=单指孤立点钮，以后触屏控件 E2E 必须带干扰指。

### b127 静态批入账（2026-12-06，本 commit）
- Mill 产料 42 窗/54 块/156 条/362B 经主会话六路独立复核全绿后划账：判据 **552→498**
  （final_debt 38-bin 与 27-bin 双口径冷清单同集；SUSPECT 143 窗 279 块/BAN 29/MICRO 160
  维持/DROP 3 走既有通道/避让丢块 12 留冷）。纯台账零运行时（b126e 先例，不重跑全链）。
- 复核脚本 /tmp/v60/b127_audit/（audit_main.js 对账+路B位图+路C入口 oracle、laneA.py hist
  numpy 复验）。**Mill lib_b127 span 正则只收小写 hex，实档 17 段大写中招**——本批窗体
  不受累（独立位图含大写 span 仍零撞），下批产料方必须修正则后再用其 laneB。
- hist 双版本口径：Mill 13:20 读旧 L-bin、我 13:4x 快照读 13:34 新 L-bin，两版本 1596 检查
  均全 0——Russell round2（100k/160k/240k 帧）终版落盘后按例行 ledger_hist_scan 复扫即可。

### 队列快照（2026-12-06 14:15）
- 已推：bcf0b77(触屏静音)→d6bc5e1(b127 划账 552→498)→431cd4e(b128 零提案证据)→7f752fd(sabotage init_game 27/49)。
- b128=Gauss 判**纯静态通道榨干**（498=b127 负残余，replay 反证过）；剩余判据消化只剩两条腿：
  ①实战带热化（Russell round3 在跑 l4/l6/l8 长带，round2 l4 100k 已落盘但 final_debt 仍 498=未热化新块）；
  ②SUSPECT 解冻（80 硬入口/64 island/35 别名/19 形态/16 先验——需 predprobe 运行时取证或邻账缩界，下批做单因缺路窗）。
- sabotage 支线：27/49；score.js 现导出 doDrawScoreImpl/jsrPush、sound.js 导出 drawGunBaseImpl（跨域内联复用，init_game 先例）。
- 武器线：round1+round2 实战带 w3watch 复扫中（l4r2 未完），槽写谱=slot6 特效+既有槽状态机，无 item 槽生成；l4r2 绿后即终判入 evidence/weapon_findings_3.md。

### 队列快照（2026-12-06 15:10）
- 已推：4aabb09(weapon_findings_3 武器线负结论关闭)→725762d(sabotage main_loop 28/49)→
  8936010(warm_init 29/49)→d445d6f(a2_xcheck --fetch-check + score.js 潜在错误字面量修复)→
  6ed6642(erase_and_start 30/49)。
- **sabotage 手写新纪律**：fetchConst(v) 不校验内存字节、差分比较域不含 dataBus——漏指令/错
  opcode 字面量全静默（实锤两案：warm_init 首版漏 cmpAbs×2 致 pc 漂移 +47962cyc 全帧 diff；
  已入库 score.js reduce_score 把 $5BF4/$5BFD 的 ED 写成 6D，行为侥幸对但字节流错）。
  现验收标准动作=闸门带 `--fetch-check`（字节基准取 gen 注释流，Sabotage 有 fill_holes
  自搬码、原始镜像不可用）。**手写 impl 禁止内联跨多层 span 壳**（内联壳若自身再外跳，
  RTS 续体回不到 impl）；impl 不得跨帧长循环（makeImpl 无 blockStop 检查点，tape poke 注入
  会被推迟→全帧 diff；warm_init 的 1.2s DEX/BNE 等待环即因此留编译桩）。
- sabotage 剩 19 span：大头是实体域（update_paras/shells/fliers/bombs/shrapnel、add_shrapnel、
  try_drop_para、test_shrp/flier、check_sabotage、late_entry、draw_para 族、erase_draw_flier、
  try_create_flier、warm_init_key_loop、do_updates）；do_updates 四外跳 jsr 同上述内联限制，
  只能做头尾段或保持 span 壳。
- DD2：判据 498 不变。Russell round3：l6(landedAt 8897,$422=5)/l8(landedAt 9642,$422=7,mode 门加
  0xb) 各 100k 帧带已写盘、5 deaths+resets 入带；xcheck l4 跑到 66k+，l6/l8 xcheck 排队。
  他完成后自行 machine_xcheck 全长+hotmap 对比+l5play_findings.md+commit；届时主会话跑
  final_debt.js --hist-dir /tmp/v60 --hist-dir /tmp/v60/sweep 复算热化（hm 新 bin 在 /tmp/v60/l5play/，
  记得并入 glob）。
- **Faraday**（01a24bd4-3008-7962-9d1b-0bbeb239f1a3）= b129 解冻批产料：35 B 路 win-only 别名窗
  （照 b126e PR5C 邻账 phys 实证路径逐窗终判）+19 D 路形态窗；零仓库写入，产料在
  /tmp/v60/b129_material/；完成后主会话六路复核（跑 /tmp/v60/b127_audit/ 改路径）才划账。

### 队列快照（2026-12-06 15:25）
- 已推：14de0c2(test_shrp_hit_para 31/49)→8f64086(test_flier_shot 32/49)→244ea20(ROUTINES 再生)→
  cc2a192(test_shrp_hit_flier 33/49)→e049241(serve no-cache)。sabotage 手写 33/49，
  三批全过 fuzz20000 --compiled --idiom --fetch-check 0 mismatch。
- 新教训（同族两案）：**JMP 型跳转进共享尾块必须显式发 JMP 总线周期**——test_shrp_hit_para
  开伞支路 $5511→JMP $5527 写成 fall-through（fetch-check 抓 $5527 a9≠a6）；test_shrp_hit_flier
  NotActive/$557D 经 $556C JMP $55FD 进 NextFlier 直落 LDA 体（抓 $556C a5≠4c）。
- **触屏静音钮二次报障结案**：事件层修复 bcf0b77 无误（iPhone13 多指/全屏/桌面矩阵全绿，
  t4/t9 失败系旧 harness 触模型缺陷）。真根因=**服务端无 Cache-Control，Chrome 启发式缓存旧
  index.html**——serve.sh 已换 serve_server.py（全站 no-cache+ThreadingHTTPServer）。
  用户侧需强刷一次拿到带头的新页，此后推送即达。8080/8099 均已跑新 server。
- **写者纪律事故**：闸门期 flier.js 被外部塞入未完成 erase_draw_flier impl（缺 import 砸闸门，
  非主会话手笔）。已救档 /tmp/v60/rescue_flier_erase_150944.js 并把 flier.js 复位 HEAD。
  下一批如需收编：主会话完整复核 draft+补 import+fetch-check 闸门后才 commit。
- sabotage 剩 16 span：update_paras/shells/fliers/bombs/shrapnel、add_shrapnel、draw_para 族、
  try_drop_para、test_shrp_hit_flier 余下 test_flier_shot 已完 → test_shrp… 已完，剩
  try_create_flier/erase_draw_flier/check_sabotage/late_entry/do_updates/warm_init_key_loop。
- Russell(l6/l8 xcheck 排队)/Faraday(b129 产料)仍在途（wait 无终态）。

### 队列快照（2026-12-06 15:40）
- 触屏静音三报终案：事件触发点改 **pointerdown 即切**（ffc5177）。up/click 路线真机可被
  touchCancel 整体吞掉（第二指/手势消歧），headless 不生成 cancel 故旧矩阵漏判；新增 t12
  (press→cancel / cancel 后重 tap / 长按 1.2s) + 回归 t1/t2/t3/t5/t6/t7/t8/t10/t11 全绿。
  双跳坑：window 捕获 up 清 downSeen → 目标钮 up 误判未见过 down，长按双跳；downSeen 只由落指覆盖。
  页内 build 戳 console.log("dd2 build 2026-12-06c")。用户侧若仍复现=旧缓存页，强刷一次即可
  （no-cache 头 e049241 只能保护此后的新拉取）。
- sabotage 33/49（14de0c2/8f64086/244ea20/cc2a192）；剩 16 span 见 15:25 节。
- flier.js 外部半成品 erase_draw_flier 已救档 /tmp/v60/rescue_flier_erase_150944.js（未收编）。

### 队列快照（2026-12-06 16:40）
- **sabotage 36/49**：update_paras 手写完成（99d653d，fuzz20000 0 mismatch，已 push）。
  callChain(retAddr) 派发模式确立：compiled 入口直调、非入口 pc 用 c.step() 单步
  （覆盖未注册标号 $4BE0 与 explode_para 中段 RTS $4D49），JSR 后显式 JMP 全数补发。
- **踩坑（同族二犯）**：TAY 又写成 TYA（c.a=c.y）——fetch-check 免疫、pc/cycles 全对，
  只有差分 ram/hires 能抓。写 transfer 类指令（TAY/TYA/TAX/TXA/TXA）逐条对照 DISASSEMBLY。
- **对拍方法论（新教训，别再踩）**：A/B 双机 lockstep **无效**——machine.step 在 compiled
  模式粒度不等（单指令桩 vs 整 impl 一跳），A/B 很快不对齐同一执行点；且 enableCompiled
  直接引用 gen 模块共享表、applyIdioms 就地覆写 M[entry]，同进程双机会互相污染（需
  Object.assign({},GEN) 克隆表）。有效手段=**solo 逐调用窗口对拍**（/tmp/v60/para_calls.js
  模板：pc===entry 抓入参窗、pc===ret 抓出参窗，SKIP=<domain> 二分对照基线），frame128
  首差一锤定音。
- **bomb.js 违规处理完毕**：工作区 diff 与救档 /tmp/v60/rescue_bomb_154242.js 逐字节一致后
  checkout 复位 HEAD（Faraday helper absXInc/absXDec 只留在救档，para.js 已自带同款）。
- 剩余手写 ~13：add_shrapnel(0x510E)/update_shells/update_bombs/update_shrapnel/
  try_create_flier/check_sabotage/late_entry/draw_para_no_chute+draw_para_body/
  try_drop_para（do_updates、warm_init_key_loop 受外跳/无限环限制保持壳）。
  下一批建议 update_bombs 或 update_shells（结构同 update_paras 家族，callChain 可复用）。
- DD2 线不变：DEBT 498，等 Faraday b129 终稿（/tmp/v60/b129_material/）后六路复核。

### 静音钮三次修复 + b129 产料到位（2026-12-06 ~17:50）
- **静音钮终案 78e7bc6（已 push）**：前两轮只修事件层，漏了 `fire()` 里 `if(!AUDIO)return`
  ——AUDIO=null（脚本被伪造 404/构造抛）时钮整钮死=用户报"触屏点不动"。现在静音位由钮
  自持（闭包+localStorage，与 AUDIO 构造同 key），点击恒翻转+paint+落盘，AUDIO 在场才
  try/catch 施加；失败徽标随态显示 🔊✗/🔇✗；键盘 M 同走 fire。build 戳 **2026-12-06d**
  （用户仍复现=旧缓存页：关标签重开或强刷，console 戳应为 d）。
  回归 t1-t12 全绿 + 新增 `/tmp/v60/mute2/t13.js`（CDP 请求拦截把 apu_audio.js 打成 404
  →AUDIO=null，钮两向翻转+ls PASS；旧代码此场景全死）。**注意本地 8099/8080 不内联音频、
  走外链，t13 只在此链有效；Pages 部署流内联版天然免疫 404。**
- **Faraday b129 已回报**：路B 解除 23/维持 12；路D 提案 3/维持 16；合计 12 窗/15 块/80 条/201B，
  判据预期 **498→483**（final_debt 按冷块起点口径；§6.1 勘正 4 窗另划邻账、与 483 不叠加）。
  产料 `/tmp/v60/b129_material/`（claim_proposals_b129.md / verdicts_b129.json / windows_b129.json，
  run_all.sh rc=0；复算器 expect_debt_b129.py）。其自报修 4 缺陷（devid argv 漏传、bproof E5
  bank/logical 混用、laneB 相切标注、渲染截断）。**下一步=主会话六路复核后入账**
  （模板 /tmp/v60/b127_audit/audit_main.js+laneA.py）。
- sabotage 手写 37/49 不变；update_shells（shells.js）反汇编已读完、待动笔，
  队列余 update_shrapnel/try_create_flier/check_sabotage/late_entry/draw_para 族/try_drop_para。
- **update_shells 完成 bc23cf0（38/49，已 push）**：忙等延时逐指令复现无闸门 diff（每帧 8 槽全空
  ≈44K cyc 但编译壳同价，无回归）；absYWrite 在 shells.js 本地实现。余 11：update_shrapnel/
  add_shrapnel/try_create_flier/check_sabotage/late_entry/draw_para_no_chute/draw_para_body/
  try_drop_para（do_updates、warm_init_key_loop 保持壳）。下一个=update_shrapnel。

### 静音钮线上验证 + update_shrapnel 收编 + do_updates PLA 补丁（2026-12-06 ~18:50）
- **静音钮**：线上 Pages 产物剥内联后与 HEAD 逐字节一致、戳=d；tdep.js（iPhone13 模拟直打部署镜像
  +本地 bundle 内嵌 server）单指/双指/cancel 全绿。**结论：线上代码无病，用户复现=旧缓存页**。
  已请用户强刷或报 console 戳。测试资产 /tmp/v60/mute2/tdep.js（mirror 进程跨 exec 调用不存活，
  已把 server 内嵌进测试脚本）。
- **update_shrapnel 完成 b73e680（push）**。−136cyc/帧真凶=`BNE` 写成 `c.z!==0`（=BEQ 条件），
  只在 timer==0 且槽存活的迭代显形。教训已写进 commit：写流全同≠周期对，分支极性要逐条对反汇编。
- **远端撞车划账**：input.js 我按旧政策复位草稿后，作者把 do_updates 完成版推上 origin(16a6893)
  →rebase 即回，未丢工作；今后复位他人改动前先 fetch。**do_updates 政策已改为收编**（16a6893）。
  其遗留 −7cyc/帧：$42B3 PLA 缺旧 sp dummy 读（NMOS PLA=opcode+pc+1 dummy+旧sp dummy+pull），
  复制保护 256 帧周期 frame255 首爆。已修 f112148（push，闸门 20k 帧 0 mismatch，ROUTINES=40/49）。
- **DD2 b129**：Faraday 终稿在 /tmp/v60/b129_material/（run_all rc=0，判据 498→483 口径见其报告
  §3：12 窗/15 块；§6.1 勘正 4 窗另账不叠加）。待主会话六路复核（模板 /tmp/v60/b127_audit/）。
- 下一手写=add_shrapnel($510E，反汇编 DISASSEMBLY.md:1835-2082，入口 PLA 链取 6 参——PLA 必按
  4 访问写！槽循环 $5186 BNE 已验极性口径）。余：try_create_flier/check_sabotage/late_entry/
  draw_para_no_chute/draw_para_body/try_drop_para；warm_init_key_loop 保持壳。

## 2026-12-06 ~19:40 UTC 静音钮四次修复(build e)——真机仍报"触屏点不动"的剩余嫌疑=旧缓存
- 线上核查:github.io 与 jsdelivr gcore/testingcf 均已是 06d 自持版;headless iPhone13 触摸矩阵直打线上全绿 → 服务器侧无病。
- 关键缓存证据:jsdelivr 镜像 Cache-Control: public, max-age=604800(7 天)——手机可能拿着修复前的旧 HTML 来点(旧版 fire() 的 if(!AUDIO)return 正是"点了没反应")。
- 06e 新增(全在 doubledragon_js/index.html 内联脚本):①每次切换弹 toast"🔇 已静音 · build e"(触屏用户无法看 title,给即时可见反馈+版本自证);②pointer 分支补 click 终兜底(与 up 兜底同 downSeen 3s 判据防双跳,裸 click() 也翻);③启动时 no-store 自拉同源 HTML 比对 build 戳,发现旧缓存挂红色横幅"页面是旧缓存(x,最新e)——下拉强刷或链接加 ?v=e"(横幅检测兼容两种戳格式:旧字面量 dd2 build 与新版 BUILD= 常量——写测试时才发现只匹配字面量的话新版页面自己永远测不出,这是真 bug 被测试逼出)。
- 踩坑划账:BUILD.slice(11) off-by-one("2026-12-06e" 长度 11,尾字符 index 10)——toast 少了版本尾缀被精确断言抓到。
- 回归 /tmp/v60/mute3/e2e.js 内嵌 server 11/11 PASS:单指 tap+toast/双指 cancel 恰一次/长按恰一次/AUDIO-null 钮仍翻转/click 兜底/新鲜页无横幅/旧缓存横幅出现。t12/t13 场景等价并入 S2/S3。
- 给用户的判据:点了没弹 toast=拿的是旧缓存页(或让用户看右上角是否出现红色横幅);最新入口 https://zongwave.github.io/retro-rewind/doubledragon_js/?v=e

## 2026-12-06 ~20:15 UTC add_shrapnel 收编(a13c199,41/50)
- 20000 帧 fuzz20000 --compiled --idiom --fetch-check --tape 全绿 0 mismatch。
- 踩坑:ldxAbs opcode 写 $BD(应 $AE=LDX abs),fetch-check 即时爆;$520F BEQ NegY 目标=$5216 取负块本体,极性 doNeg=negY||!posY(先 PHA 后判定),两条汇合 $5222。
- 下一手写队列:try_create_flier → check_sabotage → late_entry → draw_para_no_chute($4BCB) → draw_para_body($4C32) → try_drop_para($441C)。

## 2026-12-06 ~21:10 UTC try_create_flier 收编(6bfe4c7,42/50)
- 20000 帧闸门 0 mismatch；frame98 A/B 总线流 70328 条逐条全等。已 push 并 ls-remote 验证。
- 真凶=$6218 BNE taken 条件写成 c.z!==0（BEQ 极性），与 update_shrapnel 同型事故——这是第二起"分支极性凭语义直觉"违规，写分支前必须先写 c.?=1/0 判定式再对照反汇编。$4B4B fetch mismatch 是其下游假象，未单独处理即消失。
- **事故划账（自我约束）**：调试期间曾用 `git checkout --` 复位带调试日志的工作区，把上一会话写的整版 impl 一并抹掉（备份 flier_backup.js 是更早版本，不含该实现），只能按反汇编重写。教训=复位带调试的工作区前必须先 `git stash` 或 `cp` 到 /tmp 留档。
- 顺手修 update_fliers $634A BCS taken dummy $AD→$4C。
- 下一手写队列：check_sabotage → late_entry → draw_para_no_chute($4BCB) → draw_para_body($4C32) → try_drop_para($441C)。DD2 b129 六路复核料在 /tmp/v60/b129_material/（rc=0，判据 498→483，模板 /tmp/v60/b127_audit/）。

## 2026-12-12 b129 静态批入账（判据 498→483）+ execun 归零注记
- **六路独立复核全绿**（主会话独立实现 /tmp/v60/b129_audit/audit_main_b129.js + laneA_b129.py）：
  分区五桶+lost=498 集合精确 / md↔verdicts 12 窗 201B 逐窗一致 / 台账+大写hex span 位图零撞(924 段) /
  38-bin hist 456 检查全 0 / 独立入口 oracle 硬入口 0 / claim↔PRG 字节对拍 0 漂。
- **别名抵扣加验 lane（新，alias_e3_b129.js）**：对 10 窗 14 amb 行独立复判——E3 独立 abs 站点扫描
  hist>0 bank 集=∅ 且 claim bank 无热站点、E2 行内划块注重解析一致、E5 签名全 ROM 独立检索一致、
  同逻辑址钉 bank 副本对拍 14/14 行 df>0（镜像假设可否证）。今后可作为 win-only 别名批的固定第七路。
- 入账 12 窗/15 块/80 条/201B（equivalence-debt.txt +summary 行链）；§6.1 勘正候选 4 窗未采纳不叠加。
- **四象限刷新（ledger_audit 38-bin 并集）**：执行未证=**0 块/0 条**（b128 时 3 条=bot 带新热已由既有
  span 覆盖）——①覆盖线在"执行过的码"维度正式收口；剩余全部=冷未证 483 块（SUSPECT 262/BAN 37/
  MICRO 165/DROP 7/避让丢块 12）。
- 下一步队列：①SUSPECT 中 64 code-island 族走例程批转正（b126d boss_meter_arm_bbac 先例：
  逐指令 walk 证真码→扩 span 吸收）；②80 同-bank 硬入口窗逐窗判性（死码变体 vs 可收编例程）；
  ③cold 转 execun 的 poke-tape 工具线（选关跳关带已建 l4/l6/l8，可继续向 Stage9-13 扩）。

## 2026-12-12 b130 例程批入账（判据 483→473）
- 4 冷码岛收编（b126d 先例：shell 登记 entryPhys+spans+doc，等价性 routine_equiv 黑盒证，无手写 impl）：
  `far_trampoline_c003`(0x1c003, recordbuf)、`record_emit_6b_b165`(0x1b165, recordbuf)、
  `div8_x_by_y_d652`(0x1d652, math)、`attract_record_gate_b127`(0x1b127, attract)。
- 上一会话遗留缺口=attract.js 只写了 const 未注册（routines 数组+shellMap 两处），本会话补齐后全链绿。
- 划账 10 冷块：svc 1b142/1b159/1b15a + emit 1b165/1b16f/1b171/1b19d + div 1d652/1d662/1d669；
  冷单核验=12 地址（含 1b127/1c003 头）全部从 /tmp/final_debt_cold.txt 消失，483→473 精确 -10。
- 闸门 13/13 零失败：routine_equiv 3627 全一致 / span_audit 0 互撞 / cyc=74451263 精确 /
  五带 + advL2(5.0万帧)+advL3(6.04亿指令)+advL4(6.02亿指令)+wall4 全 XCHECK PASS。
- 剩余 473 冷块构成（b129 后口径减本批 10）：SUSPECT 252/MICRO 165/BAN 37/DROP 7/避让丢块 12。
- 下一批队列：①b14 冷码岛续族 $d640/$d90e-$d926/$d907（向上找已证 caller 根）②b13 窗首
  $b11f-$b126+log$add4-$af86 指针表带静态批（复用 /tmp/v60/b129_audit/ 管线）③TBL-B1A5 小表随批。
- b132 前置（l10/l12 带合入，commit c910286）：ledger_hist_scan 40-bin 复扫 hot_rows=0（812 行台账零证伪）；
  final_debt 40-bin=**473 不变**——239 新热址全落已证块，Rawls coverage=100% 断言经终局判据独立吻合。

## 2026-12-12 b131 静态批入账（判据 473→449）+ b132 前置勘正
- 产料=Sartre sub-agent（/tmp/v60/b131_material，run_all 9 步 rc=0，含新增复账硬闸 recheck_b129c_b131.js）；
  主会话六路独立复核（/tmp/v60/b131_audit/audit_main_b131.js + 独立路A python）**全绿**。
- 14 窗/24 块/210B；HOLD 19 项逐窗注明缺路（C 硬入口 3/D 缺一路 6/形态越权 6/MICRO 4/W2 前提 1）不划。
- **勘正（重要，防重蹈）**：①队列项"W2 log$add4-$af86 指针表带"前提证伪——带内非连续、混热码，
  b128 避让丢块 12 块实散在 4e8e/5328/6052/6a04/768e/7690/eff6/f0d2/1556b/1ba57/1d640/1f29c，
  其中 **1d640=bank3 冷岛 $d640**（见 /tmp/v60/b131_bank3_notes.md，勿再扫）。
  ②b129 §0bis"68 窗→58 吸收"不实：实为 flagged=84→stillhard=15 窗 120 处；本批 14 窗经断言不在其列。
  ③15 stillhard 窗中 12 窗已 C+D 双闸剔批（md §0bis 逐窗理由），3 窗在 HOLD——**下批勿当新料重挖**。
- 剩余 449=SUSPECT 226+MICRO 165+BAN 37+DROP 7+lost 12+杂 2（约值，四象限以 ledger_audit 为准）。

## 2026-12-13 音频层 v3：修"有声音但像噪声"（用户 3 次报障）
- 症状根因（js/apu_audio.js 合成层，8 个 bug，全部离线测频/LFSR/真机 tape 验收）：
  ① 脉冲/三角相位增量硬编码"2"丢 CPU/SR 因子(=37.29) → 频率错 18.6×；
  ② 脉冲相位用 `&1` 包小数 → ToInt32 截断恒 0/1 → 恒平 DC+寄存器变更爆音（"噪声"主形）；
  ③ pump 在渲染块外捕获 $4015 → 块内开音当块全哑；④ DMC 长度误读 $4014(应为 $4013)，
  字节快照挪到 $4014 start；⑤ 噪声 LFSR 抽头 two modes 都错（正=short ^>>6/93 周期,
  long ^>>1/32767）；⑥ 帧序列对齐 golden jsnes 5 步 QF/HF（v2 包络 48Hz 且无视 envPer、
  长度 192Hz，均偏离硬件 192/96Hz）；⑦ linear counter halt=1 须冻结；⑧ 三角 30 步→32 步
  硬件序列（-53 音分跑调）。附带 _apply 漏写 r[i] 一致性修复。
- 验收脚本固化 /tmp/apu_fix/：offline_check.js(T1 脉冲 438.5Hz/-0.04%、T2 三角 219.2Hz/-0.07%、
  T3 LFSR 32767/93 精确、T4 DMC 快照语义、T5 混渲无 NaN)、t2.js(三角隔离)、
  integ.js+wav_export.js(真机 Machine+tape_play1 600 帧→601 块、regWrites 2683、0 clip、
  active 462/600、谱平坦度 0.29~0.41=乐音、主峰 94/188Hz 贝斯音域；WAV=/tmp/apu_fix/play1_10s.wav)。
- index.html 缓存 v2→v3。bundle 不含音频层（grep DD2Audio=0），单副本无需重建 bundle。

## 2026-12-07 b132 静态批入账（判据 449→428）
- 产料=Sartre(/tmp/v60/b132_material，run_all 9 步 rc=0)；主会话六路独立复核(/tmp/v60/b132_audit/
  audit_main_b132.js + laneA_b132_main.py)全绿：块对账 21⊆449 无重/md↔claims 16 窗 188B 零错位/
  台账+928 span 零撞/独立 40-bin 640 检查全 0/独立入口 oracle 硬入口 0/PRG 字节零漂移；
  md5 claims=c78cc063 verdicts=260951b4 吻合。
- 终账口径=claims 16 窗/21 块/188B（gen 日志曾报 24/210=新闸 D-a′ 缩窗前旧数，缩窗让出
  1a288/10ede/fe7e 三块入 HOLD——**主会话曾按旧数写断言被抓活件，宁缺勿滥口径确认**）。
- 主会话两项裁定：①窄窗 8ac6(4B)/8a01(5B) 采纳（父窗 D-a PASS+证人密度；MICRO 政策待 ADR-001 不抢跑，
  若否决则 21→19/判据 430）；②b131 14 条 claim 行 HV.length 模板残渣勘正为 40-bin（纯注记不动数）。
- 新闸 D-a′（窗内任意起点 walk ctl）固化进路D 闸机 v5，今后可用。
- 剩余 428 构成≈SUSPECT 205+MICRO 165+BAN 37+DROP 7+lost 12+杂 2（四象限以 ledger_audit 为准）。
- 下批队列不变：SUSPECT 续批（b133 起，输入=428 新冷单）；MICRO/BAN 卡 ADR-001 用户拍板；
  bank3 冷岛 16 块维持挂起（静态穷尽+l10/l12 带未触发）。

## 2026-12-07 b133 静态批入账（判据 428→423，复评+让块批）
- 产料=Sartre(run_all 11 步 rc=0)；主会话六路独立复核(/tmp/v60/b133_audit/)全绿+md5 吻合。
  5 窗全为 b132 HOLD 复评收编（b13 记录带 REC-A0BE/A0C9/A0D4/A2AA + TBL-B888）。
- **主会话勘正（重要先例）**：产料自设新判据 G3-L『abs 写站点三字节整体⊆已账窗』经独立复核**事实错误**：
  99 88 b8 全 PRG 唯一实位 ph$f02b–f02d（产料记 ph$f03b 笔误），不在 TBL-F037 窗 [f037,f05d)。
  TBL-B888 不放行 G3-L，改依直接证据=站点 40-bin hist 全 0（独立 120 检查，从未执行⇒G3 幻影，
  与 b132 TBL-8581 同型）+站点字节落母行 TBL-F037 形态行逐字引用母题带 [f027,f032)。claims 行已勘正。
- 裁定：REC-A2AA 采纳（被写字节 1a2b1 已缩窗让出，窗体内零写站点）；G3-L 否决；
  D-a/D-a′ 判据不同步登记『判据统一』议题（卡 ph$380 20B/3块，ictl 多授 PTR 高字节别名）。
- 冷单闭合断言：提案 5+维持 409+让出 2(1a0df/1a2b1)+避让丢块 12=428。
- **通道信号**：428 分区→干净窗仅 44→达标 5；MICRO 140 窗+win-only 歧义 48 窗(18 仅因此)。
  静态通道近枯竭。下步队列：①**win-only 消歧专项批**（路B 判据精化=恢复精度非降标，Sartre 建议）
  ②ADR-001 拍板（MICRO 165/BAN 37 等用户）③bank3 冷岛维持挂起。四象限（b132 后）：执行未证 0 维持。

## 2026-12-07 wild 覆盖缺口修复：$FCA1 far-call thunk 族带 + $8009 跳表项（用户报第二关通关画面 wild 徽标）
- 根因：$FC20-$FCBF 是 far-call thunk 族带，blocks 在 1fc9e→1fcb0 间整段缺 $1fca1/$4/$5/$7/$a/$d
  6 个 thunk 边界（与用户报的 6 址逐字吻合）；另缺 0x8009 JMP $ACCF 跳表项（pc=$8009 phys=$8009）。
- 修复=blocks.json +7 块(173/72/169/32/32/76/76=lda abs,pha,lda imm,jsr,jsr,jmp,jmp) →
  compile_prg.js 重生成三件套 proven 29644→29651(+7) 精确转正 → build_bundle(27381156B)。先例=b45b7e1(c009)。
- 验证：①/tmp/wild_check_play2.js（machine+compiled+idiom，tape_play2 90000 帧，setWildReporter 收集）
  wild 去重=0；②machine_xcheck 90000 帧 --compiled --idiom 对 jsnes PASS(level: state)；
  ③全闸链绿：routine_equiv 3627 / span_audit 仅先例软报 / cyc=74451263 / 五带+advL2-4+wall4+play2 全 PASS。
- **账面勘正**：final_debt 423→430(+7)——7 块全部=本批新块，40-bin hist 带集(hm_play2.bin 在内)从未执行过
  第二关 clear-thunk 路径(用户实机通关才触发；tape_play2 未达该路径)。非回退：新增编译层块在带集外=按定义冷。
  回 423 条件=带扩张(录到 clear 路径的 tape)后 ledger_hist_scan 重扫。前会话"应仍=423"预期不成立，登记为准。
- 用户真机复测：第二关通关画面无 wild 徽标（截图确认），已推进至第三/四关。

## 2026-12-07 Sabotage 50/50 完成
- `sabotage_js` 语义模式层最后一例程 `print_title($6D8C-$7131)` 手写收编,
  **50/50 全部手写语义实现**;24 行清屏 + 24 条内嵌字符串 + 当前/最高分
  `print_dec16` + 逗号 `output_char` + RTS 全部逐条复刻总线时序。
- 门禁:`fuzz20000 --compiled --idiom --fetch-check` 20,000 帧 0 mismatch;
  `bombhit/sabotage/sabotage_jumpdown/flier` 四带各 400 帧 0 mismatch;
  `check_idiom_coverage` 50/50,`ROUTINES.md`/`DISASSEMBLY.md` 已再生。
- 已推 `c35573d`(代码)+`0187c6f`(文档计数同步);Sabotage 主线
  (玩法/计分/最高分/音频/Pages/截图/全量反汇编)此前均已完成。
- 补修 `update_paras` 漏掉的 `$4B4B JSR explode_para`(hardland 带
  `--fetch-check` 报 `pc=$4B4B stream=$A9 rom=$20`);修后 fuzz20000
  与九条注入带(含 hardland)全部 0 mismatch。

## 2026-12-07 b134 静态批入账（win-only 消歧专项；判据 430→429）
- 产料=Sartre run_all 20 步 rc=0（/tmp/v60/b134_material/，MANIFEST md5 全合）。
  主结果=路B 48 歧义窗消歧 解除22/维持26；四路齐提案仅 1 窗：
  TBL-BB00 R2-PERIODIC phys$03b00 10B（b1 tile 图块码带 stride-8 记录块对齐切片，右端邻账 LBB25 同 rule 先例）。
- 主会话六路独立复核全绿（/tmp/v60/b134_main/）：①冷单闭式 claims=1 仅覆盖冷起点 3b00；
  ②md↔claims 逐字节一致；③位图零撞（laneB 856 区间，最近邻 LBB25 距 27B）；
  ④40-bin hist 窗体+PH-H0 站点 ph$211b 及邻域 0x20fb..0x213b 全 0（主会话独立 struct 实现）；
  ⑤硬入口 oracle 双实现 0（主会话 node 变体所报 ph$2274 `6c 00 bb`=`JMP ($BB00)` RAM 指针操作数，判假阳剔除——
  **oracle 教训：JMP(ind) abs16 操作数是向量址不是取指目标**）；⑥字节零漂移：claim 窗体与再生 ROM(md5 b83eaf48 校验)
  逐位合，bank5 镜像 ph$0bb00 10/10 异首异@0=别名可否证。
- **PH-H0 一致性裁定=政策优先**：ph$e8ff（同口径四路齐）维持 HOLD（D-b 真写族无新证人不重开）；
  PH-H0 判据一般化与 ADR-001 一并入用户拍板队列（受益窗=e8ff 54B/1块 + 3b00 型已采）。
- **勘正产料判据**：Sartre 报 422 系过期输入（其冷单导于 wild 修复 54f238a 前=423）；现口径 430→429
  （final_debt.js 实算+ledger_audit 40-bin 复算一致）。教训：**产料开工第 0 步须重导冷单并锚定 HEAD sha**。
- 通道趋势：达标窗 24→21→5→1，静态通道接近见底。剩余抓手排序：①ADR-001/PH-H0 拍板（≈+202/203 块账面）
  ②acct 勘正 7 行补 phys$（b126e 先例，账面 0）③poke-tape 扩带把 cold→execun（新工具线）④g2c=ADR-002 已裁 b135 生效。

## b135F/b135G（2026-12-07 晚）：F1 勘正 + ADR-001 拍板落地
- **ADR-001 拍板（用户）**：MICRO=A（合并窗，排产 8-10 批）/ BAN=B（递归下降重析 37 块，不可判者凭证据链转豁免）/ PH-H0=采纳。
- **b135F 勘正批**（判据 429→422）：F1 七行 win-only 补 phys（POOL966/VG9BC/VA97E/TBL-9430/TBL-959E/TBL-986B/TBL-8F6D）；
  4 行整窗直补，3 行取无重叠段与 L2120/L2146/L1013/L619/L413 边界互证；钉槽=划块注+热读点+VA97E 窗首 10B=vec0-4 LE 逐字合行注。
  ⚠ phys 换算教训：**$8/$9 窗 phys=bank*0x2000+(win-0x8000)，$A/$B 窗 phys=bank*0x2000+(win-0xA000)，$E/$F 固定槽=0x1E000+(win&0x1FFF)——
  同一 win 数在不同槽公式不同，误用 $E 公式把 e8ff 当 0x1e8ff 会撞 cmdstream 热区(31M hist)，复核当场截住**。
- **b135G 解除批**（判据 422→421）：e8ff（真窗=逻辑 $a8ff@b7⇒phys$0e8ff）依 PH-H0 入账；
  幻影实证=站点 ph$e775 落在 cc cd fa fb fe ff 单调 ramp 带、字节 hist 全 0、±22B 无真边界——"INC $a8ff,X"是错位捏造。
- **队列（拍板后）**：①MICRO-A 合并窗批（22 窗，逐窗六路复核，8-10 批）②BAN-B 重析任务书（bank6 $c739+ 区 37 块，递归下降+hist 边界钉）
  ③Sartre b135 产料回来后定名 b136 入账 ④Goodall 冷簇 ph$10cbb 取证回报后合批。

## b136（2026-12-07 晚）：最大冷簇 b8 入账 421→383
- Goodall 取证 ph$10cbb-$1175b（38 块）A 类 38/38；claims=36×1B 网格成员窗+1×40B 指针阵窗。
- 六路独立复核全绿；**oracle 新坑**：JSR/JMP abs 目标必须 prg[p+1]|prg[p+2]<<8，把 opcode 并入 LE 组合会虚报入口（首实现踩中，2 站假阳）。
- 粒度裁定：1B 窗依网格成员证据入账（相位+等差指针列+他单元活表反证），与 b68 MICRO 关切不同轴；MICRO-A 队列不含本批。
- 剩余 383 块：MICRO-A 22 窗、BAN-B 37 块（重析队列）、其余 ~324 散簇（Goodall 通道每簇 2-38 块有效，继续簇取证）。

## 并行占位图（2026-12-07 07:15，锚 75ce6ee/383）
- Sartre b135：C2 码流族 27 lo 复评（散布 45-1dea7）+ ph$380 3 块；已自觉重锚 383 口径，旧 429 产物移 _stale_429baseline/。
- Goodall b137：BAN-B 递归下降重析（主体 ph$cad8-$d20a 区，BAN 窗 lo=cbaf/cc63/ccfa/cd7d/cdbe/ce17/dd02 共 7 窗≈37 块）。
- Boole b138：MICRO-A 16 窗（7429 cf99 fa02 fa67 fbe9 fcec fd19 fe7e 17d36 1a288 1a2b1 1aca3 1adb8 1af06 1af6b 1bfca）。
- Hume b139：簇 ph$b828-$b9d8(18)+ph$1d88e-$1d96c(15)。
- 冲突已核：C2∩b139=∅；b137 与 cad8-d20a 认领；1a0df/1a158 归 Sartre、1a288/1a2b1 归 Boole——**19ecc-1a341 簇今日谁都不许碰**（三会话交界区）。
- 剩余长尾池（383 扣除以上后 ~290 散块/百小簇），下批候选：4c60-4e8e(8)、57d4-58c4(8)、7e25-7eb6(8)、1af06-1b0f5(8 扣 MICRO)、4fc9-5120(7)。

## b137（2026-12-07）：BAN-B 重析收官 383→346，ADR-001 桶2 关闭
- 37 块全终裁=数据：unit6 装窗 1785 帧取指 0/数据读 30.3%/非镜像(等率 1.01%)；四类族形态+22 邻账互证；宽口入口 4 处逐处可否证。
- 主会话四路独立复核全绿；块体 md5 9505066c5534 固化。cf99 旗闭合（与 b138 MICRO 重合，入账以 b137 为准）。
- 注意口径坑：b134 screen 的 BAN"31 窗/46 块"是 b134 时代粒度，现行口径=29 窗∩383 冷=37 块。

## b140（2026-12-07）：b5 向量表记录带簇入账 346→328
- 产料=Hume(b139 C1) ph$b828-$b9d8 18 块（TBL-B828+REC×4+R5-LOWENT×13，43B）＝「事件向量表→参数记录带」族（TBL-B82A 续段+命中目标区）。
- 主会话六路独立复核全绿（/tmp/v60/b140_audit/audit_main_b140.js）：块体 18/18（blocks.json 展开=bytes.txt=PRG）/全区 [b828,b9d9) 40-bin 连 gap 全 0/位图零撞/硬入口 0/字节零漂移/镜像≤6.7%/向量表复算 63/88 对≥$8000、$b8da×11、RTS=0。
- 入账顺带勘正：TBL-B82A 行注"例程头"→"记录指针表"（账面不动）；TB8B5 别名注 b12→实测 b13（独立 hist 复算 b13 sum=4.7M 其余奇 bank 全 0；winany 旧行副本注不改，以本注为准）。
- **C2=ph$1d88e-$1d96c（b14 $C/$D 真槽）15 块判 B 类真代码岛**（120 条全合法码、15/15 块头有入边、jsr$d8bd@ph1f3b8 在已证 span 内）——不入数据账，转例程化/poke-tape 队列（DEBT 清零绕不开的活码，下批另开通道）。
- 复核脚本坑（固化教训）：①blocks.json 键=十进制字符串；②块体字节=prg.subarray(lo,end)，end 按 ops 长度累加——body.length 是指令数不是字节跨度；③claims 行内"体=[..]"正则易被前方案符段劫持，体对账一律走产料 bytes.txt。
- 并行状态：Boole b138 已交付（15 窗/15 块，cf99 让位 b137，预期 328→313 于 b140 口径复算）待主会话复核=b141；Sartre b135 在跑。19ecc-1a341 冻结中（等 Sartre）。

## b141（2026-12-07）：MICRO-A 合并窗首批 328→313（ADR-001 桶1=A 落地第一批）
- 产料=Boole(b138) 15 窗/15 块/22B；cf99 让位 b137（其独立结论与 b137 终裁同向，非翻案）。
- 主会话六路复核全绿（/tmp/v60/b141_audit/audit_main_b141.js）+特殊四点独立复算：
  ① 1af0a 幻站点字节=1e b1 a2、邻域 hist 全 0（1a2b1 幻影实锤）；② fe7e p4 网格 00/08/10/18 等差独立读出；
  ③ fcec "$FCE1 邻接否决"=phys/win 混写讹误（自旋真身 phys$1fce1 hist 35.8M 在 span 内；u7≠u15 diff 40/40）——成立；
  ④ stride-11 记录带 @1a26a/75/80 头部+8 字段 40/80 交替复核合。
- 机检新招固化：**claims 行"前6B/后6B"上下文证据可全量脚本对拍 PRG**（本次 15/15 全合），比人工读注可靠。
- 产料注记勘正（账面不动）：fbe9 前6B 注记有 ±1 漂移（现场 fbef=82 注作 81）；fcec/fd19 所引实例址 1fce3/1fd10 实位=fcec/fd09——证据字节本身全对，仅注记漂移。
- 剩余 313=MICRO-A 0 窗（首批毕）+散簇 ~315 长尾（含 b140 移交代码岛 15 块待例程化）。19ecc-1a341 冻结中（Sartre 在跑，回来后切）。
- 下批候选：4c60-4e8e(8)/57d4-58c4(8)/7e25-7eb6(8)/4fc9-5120(7)；**注意 b7/b12 $F 槽窗类 phys==win 或 +0x1000 双口径**——b138 用 bank*0x2000+(win-0xA000) 对 $F 槽窗算出的 phys 与现行"phys==win"并存（两者都指向同一 win 类，final_debt 按 phys 值命中冷块头，账面等价；HANDOFF b135F 公式教训适用域=$8/$9/$A/$B 槽）。

## 并行占位图 v2（2026-12-07，锚 32306d9/313）
- Sartre b135：C2 码流族 27 lo 复评 + ph$380（其 windows_b135.json 与 b141 已入账窗有重合者回来一律让位）；**19ecc-1a341 仍冻结待其收口**。
- Herschel b142：簇 4c60-4e8e / 4fc9-5120 / 57d4-58c4 / 7e25-7eb6（与 Sartre windows_b135.json 已核零交）。
- Boyle b143：代码岛 ph$1d88e-$1d96c 可达性取证（**新证据：b139 所引外部硬入口 jsr$d8bd@ph1f3b8 系误读**——现场=PLP/LDA $2002/LDA $F3D8,X，BD D8 为操作数；主会话全 ROM LE 扫描显示 ~70 个指向岛内的字，b143 逐处 triage；NMI/RESET/IRQ=$FF60/$FF85/$EC34 与岛无关）。
- 冲突已核：b142∩b143=∅；b142∩Sartre=∅。

## 占位图 v2 勘正（08:43）
- windows_b135.json 的 lo 是**无 0x 前缀 hex 字符串**——按数值解析致交集误判"∅"。更正后：Sartre 227 窗**覆盖 b142 全部四簇与 b143 岛**（其本就是散布复评清单）。
- 处置：不停产（只读无害），b142/b135 先到先入账、后到者按零撞复核自动让位；b143 价值在入口 triage+语义反编译（Sartre 清单不含），保留。
- 教训固化：**agent 产物 JSON 的 hex 字符串字段先验型再用**（typeof/前缀检查一行能省一次误判）。

## b142（2026-12-07）：b2/b3 四簇入账 313→282
- 产料=Herschel A31/B0/H0（4c60-4e8e 8块48B / 4fc9-5120 7块26B / 57d4-58c4 8块22B / 7e25-7eb6 8块18B）。
- 主会话六路复核（通用脚本固化 **/tmp/v60/audit_generic.js**，前6B/后6B 现场机检入列）：31/31 成员、hist 0、零撞、硬入口双扫 0、零漂移；唯一软点=5120 后6B 注记截断（4/6 字节逐字合，注记问题非证据问题）。
- 独立复算硬证：b2/b3 整 bank 热字节 0/8192（两 bank 从未取指——全簇定性最强证据）；jmp $9006@18fff hist=0、b12@19006 hist=160（win 头直击=别名钉死）。
- 勘正入册：b3 奇 bank 真槽=$A/$B（win $beXX 出账）；C2 不跨 u3。
- 剩余 282：Sartre 227 窗复评在跑（覆盖绝大部分剩余）+b143 代码岛+冻结簇 19ecc-1a197(18)+长尾。

## ADR-003 DEADCODE 通道 + b144 入账（2026-12-07）：282→267
- 裁定：死码销账独立通道（workshop/evidence/adr-003-deadcode-channel.md）。四判据=40-bin 全窗 hist 0 / 块锚定全 ROM JSR+JMP abs 双窗相位目标 0+向量∌窗 / 宽口径站点 triage 全归因 / 语义邻居佐证。final_debt.js 已扩：DEADCODE-DROP 行 phys 窗豁免**且 hist 复热自动撤账回冲**（覆盖即免检的漏洞已堵）。
- b144=岛 ph$1d88e-$1d96c 15块/223B（含 1B 尾块 1d96c；1dc90 等遗留 DROP **不搭车**，逐窗补四判据后单独入账）。
- 主会话独立复核：40-bin 全窗含 gap 和=0；12387 块锚定解码双窗相位($D88E-96C/$988E-96D) JSR/JMP abs 目标=0；RESET=$FF85；1d9e5=死岛 $D9E2 内 STA $D0 操作数（bne 说法证伪）；138af 相位码流复算合。
- **口径定死（防与 Sartre b135 双计）**：岛窗已 DEADCODE 定性，b135 回来该窗提案一律 **DROP 让位**（数据账与死码账互斥，宁缺勿滥）；剩余 282 中属岛的 15 块已销，Sartre 若报岛窗块"仍在冷单"即为过期输入。
- 剩余 267：Sartre b135 在途（覆盖大部）+19ecc-1a197(18，待 Sartre 收口解冻)+1dc90/1fca1-ad 等待带/补证项。

## b145 DEADCODE 批（2026-12-07）：267→260 + b144 扫描勘正
- **勘正（重要教训）**：b144 入账时的"块锚定 JSR/JMP 目标扫描"实现有 bug——SPEC 条目是
  `mnemonic,mode`、blocks.json ops 是 **opcode 索引**(jsr=32/jmp=76)，用 `OP[oi]==="20"`
  字符串比较恒不成立→"0 hits"是假阴性。已用正确扫描重做：**结论仍成立**——全 ROM 锚定
  外部 JSR/JMP/跨块分支命中=0；字节级超集 8 站逐一归因（74ce/da/02=18填充数据表 4c 字节、
  18825/19692=b12 窗内自跳、1d907/0a=岛内、1f3b8=LDA abs 操作数 straddle 坐实 Boyle 判）。
  固化：**凡按 SPEC 表解码，opcode 判定用索引或 T[oi].split(',')[0]，勿 slice(0,2)**。
- b145=1dc90 岛 5块119B + 1dea7 岛 2块51B（b14 camera SBC 死变体+ADC 正变体；b113 遗留
  1dc90 挂账经 ADR-003 四判据转正收编）。主会话直接取证，锚定/超集/hist/语义四路全绿。
- 剩余 260。冷区下一族候选：1fca1-1fcad thunk 6 块（待带扩张自动销）。

## b146 = b135 产料入账（2026-12-07）：260→255
- Sartre b135 交付（run_all rc=0、49 自检、锚 330fe12/260 零漂移）：3 窗/5 块/52B=TBL-0380
  (R3-POINTER 3块，$904d×3 向量重复+10/10 指针对，G2c 首例落地)+REC-BC53(b5 记录带首条)+
  REC-A55D(b7 对象参数带，D-b 幻影写点 e555 hist 0 依 PH-H0 采纳)。
- 主会话独立复核全绿：成员∈冷单+块体≤窗、40-bin hist 三窗 0、台账零撞、锚定(索引修正版)
  JSR/JMP/分支入窗 0、claim 体=PRG 逐字节、e555∈[e555,e558) hist 0。
- Sartre HOLD 归类 255 块=**MICRO 137 + orphan 11 + 其他 107**（拦因桶见
  /tmp/v60/b135_material/claim_proposals_b135.md §3）。**静态取证通道在现带集下已近枯竭**
  ——非 MICRO/非 orphan 的 107 块拦因主体=D-a/D-a′ 码流不可解除+证人不足，
  解药只剩带扩张（新输入序列→hist 复热/新证人）与 MICRO-A 合并窗队列排产。
- C2 族 27 窗终局=2 解除(1 入账)+25 维持(机理=ctl<$80 段与 G2c 天然无交集)。
- 剩余 255。下步=①带扩张(新输入带捕获→hist 复热普查+ledger_hist_scan 全量重扫)
  ②MICRO-A 队列按 b141 范式排产 ③1fca1-ad 等待带 6 块。

## b149 DEAD-BANK 批（2026-12-07）：255→205 + orphan 分诊开局
- ADR-003 增补 **dead-bank 变体**：整 bank 40-bin hist=0 + 入口站"落地共时否定"+
  非镜像(16 bank diff≥35%)。b2/b3 整行 50 块收编（含 orphan 5328/6052/6a04/768e/7690）。
- orphan 11 分诊结论：5 死行入 b149；**4 数据形态候选待 b150**（1ba57=LE 指针表
  stride-4 $BA5D/61/65 证据强、eff6/f0d2/1556b=形态带）；**2 待码块**：
  1d640=negate32($29/$2a 取负 rts，活行 b14、右邻热 1623)——例程化候选；
  1f29c=cli+jsr$feb8 小 thunk(活行 b15、被 1ee1d 调用但该站 hist 0)——待带。
- 并行：Averroes b147 带扩张在跑、Euclid b148 MICRO-A 在跑（b2/b3 MICRO 子块若被
  Euclid 先报=以 b149 死行章为准，净销对账自动拦重）。

## b150 orphan 静态批（2026-12-07）：205→203
- TBL-BA57（缩窗 11B 让右界 1ba62 前账；LE 指针三件套 stride-4 自指+delta 对偶+同带邻账链）
  + TBL-F0D2（缩窗 11B 让 0f0dd 前账；5/5 LE 对≥$8000+b7 值带族）。
- HOLD：eff6（无证人孤立冷 pocket）、1556b（唯一候选站 b12@18806 hist=212 实证为
  b12@89 自跳自拷贝，b10/b12 全行 diff 99% 非镜像 ⇒ b10 副本无入口但亦无形态证人，
  宁缺勿滥）。orphan 11 至此=9 收账+2 HOLD。

## b151 例程批（2026-12-07）：orphan 1d640 例程化转正 203→202
- negate16_29_d640 = $D640 零页指针 $2A:$29 16 位二补数取负（10 条/18B 直线体），b149 orphan 分诊"例程化候选"转正；先例=b126d/b130 shell 黑盒证（无手写 impl，routine_equiv stage2 整例程对拍）。
- 证据链：唯一静态入口=JSR $D640@ph$1d8af——站在已账 DEADCODE 窗 ISLAND-1D88E 内、hist 0 ⇒ 例程从未执行（冷入口先例=b130 record_emit_6b_b165 冷支入口）；右邻 div8_x_by_y_d652 热(1623)证 bank14 活行；span 尾贴 div8 span half-open 零撞；span 内嵌 da65 错位别名块 ph$1d64a(ROL 假起点)随 span 吸收，不入账。
- 闸门全绿：routine_equiv stage2 idiom 3631 例程×状态全一致(+4)/span_audit 929 例程 0 互撞/cyc=74451263 精确/五带+advL2/3/4+wall4 全 XCHECK PASS/final_debt 203→202(bins 40→52 下读数同为 202)。
- orphan 11 终态=9 收账+1 例程化(1d640)+2 HOLD(eff6/1556b)——b149 队列仅剩 1f29c 等待带。
- **b147 带扩张勘正（主会话独立复算）**：Averroes 报告"reheated=53"系台账差分噪声——53=reheated 名单与 b149 deadbank(-50)+b150 orphan(-2)+b151 span(-1) 精确重合；按 52-bin 逐块体取指复算**真复热=0**（12 新带合计对 53 块全零足迹；新带独有新热 27 址与报告吻合、无一落冷块头）⇒ **b147 对冷单净增益 0**，扩带枯竭结论维持；1fca1-ad 六块纯输入通道终判枯竭（bot L02 系 180k×2 磨 boss 未通关），后续=人工录带或 boss 血量 poke-init 带（需评审）。12 新 hm 已在 /tmp/v60/sweep（复热侦测面扩大，账面 0 变）；12 带入库前需 machine_xcheck 验证（b111 纪律，排 b152+）。
- 在途：Euclid b148 MICRO-A（132 窗/∩冷 108，facts/sides 11:03 仍在写）。

## b152/b153 队列（2026-12-07，主会话取证）
- **52-bin 覆盖刷新**：hotreg 并集 idiom_coverage **100.00%**（27.03G 指令，未证残留仅 4 run/65 指令）：①`[1ede1,1ede9)`=wait_flag_f1_set [1edd9,1ede1) 之冷支续段(CMP $066A/BCC/STA $066A 高水位锁存，b147 attract 带首跑，右贴 frame_tick_gate_ede9)；②`1bd3e` 1B JMP $BCC9 落点 55 次(pause_door_bcda/pause_latch_bd1b 两 span 尾沿 1bd3e half-open 让出，b147 pause 带首跑)。两笔=**span 延长例程批 b153** 候选（先例=b144 span 延长），b152 带验证 PASS 后做。
- 新热 27 址中 193df-f8/1f4f4-12/b0e0/13520 等均在已证 span 内（hotreg 0 run）——非缺口。
- 1f29c(JSR $FEB8 thunk，调用站 1ee1d)/1fca1 调用站 18c60/18c5e/18c63：**52-bin 全零足迹**，维持 HOLD 等待带。
- b152=12 带 machine_xcheck（并行 P=5，summary=/tmp/v60/b152_summary.txt）；Euclid b148 decide/claims 脚本收尾中。

## b153 MICRO-A 主力批（2026-12-07）：202→183（补记，账见 a90b672）
- Euclid b148 产料入账 18窗/19块/29B；主会话独立六路复核全绿；9eef 自检恒真 bug 勘正入纪律。
- 遗留：HOLD 94 live 块（拦因分类见台账 b153 节）+24 让位；phys$13538 转 HOLD 待补 phys → b154 已闭合。

## b154 勘正批（2026-12-07）：TB538 补 phys，183→182
- win-only 旧行 TB538(win$b538 18B) 钉 b9 补 phys$13538（b135F 同族通道），闭合 b153 HOLD；净销冷块 13538(len1)。
- 主会话独立取证(/tmp/v60/b154/tb538_evidence.js，ROM md5 强校验)：读点 LDA $B538,Y@ph$13510(前缀 b5 c1 a8=LDA $C1,x/TAY 合行注索引语义，52-bin hist=6768 热站，站落 b9 槽同 bank 自访问)；窗体 18B 52-bin hist 全 0；右界 13538+18=0x1354a 恰为下一块起点(边界互证，窗内块起点仅 13538)；位图零撞(18B 全未占用)；镜像可否证=16-bank 对拍全差(最小 14/18@b8)。
- 复算：final_debt 52-bin 判据 182、uncovered 497→496、cold 清单 13538 消失；ledger_audit 执行未证=0 无新复热。纯台账批，不动代码。
- 在途：b152 12带 xcheck P=5 在跑（L02/s101/s202 已 PASS，L02b/c 180k 帧进行中）。

## b152 收口（2026-12-07）：b147 12 带 machine_xcheck 12/12 全 PASS，入库
- 全部 MACHINE XCHECK PASS(state 级)：bot_L02/L02b/L02c/L05/s101/s202/s303 + gameover2/pause/attract/selmap/menu2p；driver=/tmp/v60/b152_driver.sh(P=5)，summary 快照=tapes/sweep/b147_xcheck_summary.txt。
- 12 带+12 hm 已入 workshop/tapes/sweep/（tape_b147_*.json / hm_b147_*.bin，与 hm_L01 先例同格式）；52-bin 并集口径不变（hm 早已入账 final_debt，账面 0 变）。
- 解锁 b153'=span 延长例程批（[1ede1,1ede9) wait_flag_f1_set 冷支续段 + 1bd3e 1B JMP $BCC9 落点×55，取证见 b152/b153 队列节）。

## b153' span 延长例程批（2026-12-07）：G2 run 覆盖缺口清零（63→0 instr / 4→0 runs）
- wait_frame_ge2 span [1edd9,1ede9)：并入 $F1>2 冷支 $EDE1 高水位锁存(CMP $B538..$066A/BCC/STA)；右贴 ede9。
- pause_door_bcda span [1bcda,1bd41)：并入共享尾 $BD3E JMP $BCC9(备/解两臂共站)；右贴 bd41；bd1b 不动。
- 证据=12 带 b152 全 PASS 后 b147 attract/pause 带首跑足迹(1ede1×4/1ede4×2/1ede6×2、1bd3e×55)。
- 闸门 13/13 全绿：routine_equiv 3631 例程×状态全一致/span_audit 929 例程互撞 0/cyc 74451263/11 带 XCHECK PASS(含两新带复验延长段)/hotreg uncovered=0/**判据维持 182**（两笔非块起点，销 run 覆盖账）。
- **意义：G2①覆盖条目由 100.00%(4 run/65 指令未证) 达到完全闭合=运行时取证面 27.03G 指令 100% 落 idiom。**
- 剩余 182：b148 HOLD 94 live(+24 让位) + 结构性散簇；解药仍需新证据通道（人工录带/boss poke-init 带评审）。1fca1 系 6 块纯输入通道枯竭判定维持。

## b156 C入口/跳板 8 块复判（2026-12-07）：终裁全 HOLD，0 销账（账见台账 b156 节）
- 输入=b148 HOLD 表 C 类 8 块(1148/114a/144e/15bd6/187ff/a82/8009/bdf8)；脚本 /tmp/v60/b156_{ctx,span,ref,vec}.js。
- 8 处"分支入窗"全幻影（站 isIns 锚定+hist0+数据游程语境）⇒ C 拦因解除但正向证据不足 ⇒ HOLD。
- 关键否证：bdf8 跳板通道关闭=$BDF8 abs 引用 0 + $1C06/07 abs 写站 0 + 唯一 JMP($1C06)@bdf4 isIns0/hist0；
  8009 唯一真入口 ph$1fcaa 在 1fca1 HOLD 族内=循环依赖，解锁须通关路径新证据带（待拍板）。
- 判据维持 182。在途：b155=Anscombe 复评 b148 HOLD B3-138eb+B2 划块注双计 15 块+D 未核验 23 块。

## b157 通关证据带侦察（2026-12-07，进行中→转持久通道）：1fca1 家族解锁路径查明
- 目标=通关路径新证据带（解锁 1fca1-a×6 HOLD：$FCA1 冷 triplet=`LDA $BFFF/PLA/LDA #2/JSR $FF2D/JSR $8009/JMP $FC2F`，
  与两已证同胞 [1fc92,1fca1)/[1fcb0,1fcbf) hist 2.15M/6M 同构；$8009→JMP $ACCF）。
- 入口链实锤：唯一 JSR $FCA1 站 ph$18c50=**hook_probe_8c50**（scriptcmd 已证 span，入口=TBL-884D **脚本命令 idx18**），
  门控 LDA $0643/CMP #$13；$0643=关卡初始化清零(ph$1c045 sta $643，bank14 关卡 init 例程)、boss 战脚本期推进到 $13。
- 黑箱 poke 定位 HP 失败=**双截龙 KO 起身制**：敌人槽($3C,x bit7)释放时 HP 不归零(probe3 全 2KB 归零归因=0 命中)；
  $04A5/$F5/$F6=swing/boss_meter 脚本计量，非直写血量。探索脚本 /tmp/v60/b157/bot_golden{,2,3}.js（golden 侧 bot 包裹，可复用）。
- **解锁正道=人工通关带**：页面早已有内建录制器（console `__recStart()` → 正常游玩到通关 → `__recStop()` 自动下载
  dd2-tape.json={frames:[bits]}），带子离线 machine_xcheck 复放即得足迹。等用户提供一通关带。
- 顺带彩票：golden bot 多种子长跑 s21/31/41@120kf 后台磨关，若自通关则带子直接就手。
- b148 HOLD 的 $C009 链两调用站 ph$8bac/8c26 在 statesvc 已证冷 span（bank4 模式 $0B/$0C/$0D 服务），同张通关带大概率一并覆盖 run 足迹。

## b155 b148-HOLD 队列复评入账（2026-12-07，复核后补账）：判据 182→167（净销 15 块）
- 产料=Anscombe b155（39 块复评=15 claims + 24 HOLD；C 类 23 块全 HOLD，Euclid 证人虚增被 laneB/C 证伪；/tmp/v60/b155_material/）。
- 入账=13 窗：12 旧行 rev 扩窗/取段补 phys 替换（TB8B5 win-only→phys$138eb、FILL-0E8D、TBL-3783、REC-12073、REC-14CE8、REC-15C98、TBL-16003 12B→22B、REC-19EB4、REC-1A018、REC-1A068、REC-1A329、TBL-1BEE0）+ 新增 REC-1ADF。
- 主会话六路独立复核全绿（/tmp/v60/b155rev/recheck_b155.js）：块体 13/13、52-bin hist 窗体和全 0、位图零撞、硬入口 0、闭环复算 cleared==声明 15 块精确+零新增、hist_scan hot_rows=0。
- 拦因勘正两处：①复核正则「体=」须取末次出现（首处是证据文本子串）；②TBL-16003 向量巧合命中=ph$160a9 奇地址数据带撞色，放行；分支入窗 6 处全判幻影（14d80→14d02 落 REC-14D7C 数据窗）。
- commit 3e84683 已推送。账后判据=**167**/uncovered 481。
- 167 构成：24 HOLD(b155) + 24(b153 让位/其余) + 8(b156 C 类) + 1fca1-a×6 & 8009 系（解锁=通关带，循环依赖）+ 其余散簇。
- 磨关彩票终局：s21(1死)/s31(10死)@120kf 均止步 maxX 1008，s41 空退；golden bot 通关路线不可行。**1fca1 家族与 $C009 链解锁唯一正道=用户提供人工通关带**（页面 `__recStart()`→通关→`__recStop()` 下载 dd2-tape.json，回传后离线 machine_xcheck 复放取足迹）。
- 下一批候选：b155 24 HOLD 中 D 类残余再分诊 / 待通关带到达后做 1fca1+$C009 例程批（一次解锁 ≥7 块）。

## b158 b155-HOLD 零填充族 R1-FILL 复裁（2026-12-07）：判据 167→160（净销 7 块）
- 复裁依据=R1-FILL 房内先例（b131 FILL-9056/b141 FILL-BFCA=单值游程+hist0+零撞+硬入口0 即入账）；Anscombe b155 自设「第二证人」门槛严于先例，予以解除。
- 入账 6 窗/7 块/262B：FILL-893B/8AF0/8B53/901B（b0 像素带零垫）+FILL-B65C（b5 60B，2 块，b3 同 win 旧账内容全位差=镜像可否证）+FILL-AA80（b13 128B CHR 坡道零垫）。
- 幻影站点 4 处实证（91c/b6b8/1aa73/1aa7f）：hist0+isIns 锚定失败+CHR 像素行/BE 指针流语境。闸门=52-bin hist 窗体和 0+位图零撞(含 idiom span 912 段)+同 bank 硬入口 0+冷单差集==声明精确零新增。commit 9af2d2d7 已推送。
- 2b00 复评否决：孪生记录对仅头 6B 同、尾不同，邻域字母表=CHR 软件精灵像素族（85/5d/9e/66/ce/ff）→R2 通道不成立，维持 HOLD。
- 160 构成实数：b156 8 + 1fca1 系 6（通关带阻塞）+ 有旧账注 53（含 b155 HOLD 17）+ **无账注 93**（=Huygens b159 分诊批在途，产料→/tmp/v60/b159_material/，复核脚手架 /tmp/v60/b159rev/recheck_b159.js 已备，冷单快照 b159rev_cold_before.txt）。

## b159+b160（2026-12-07）：判据 160→85（两批合计净销 75 块）
- **b159**（5ee7cafe）：残余无账冷块 93 分诊（产料=Huygens，MANIFEST d5b24245bb87）→ 62 窗/73 块入账（判据 160→87，本线开工最大单批）+20 HOLD（12 形态证据不足/5 边界存疑/3 移交 ADR-003）。主会话六路独立复核全绿；分支入窗 9 窗 11 站逐站判幻影（数据列错相读/指针列错读/窗内自指）；vecPE 可疑 20 处全实证 CHR 像素带撞色；批内互撞 0。
- **b160**（本次）：ADR-003 移交件专批——1bcce+1bcd5 同窗 DROP（热 RTS@1bccd 后死支+BRK 垫，四判据独立复算全绿）；1f29c 否决（入口站 1f2ed hist106 热=活区冷径路）。判据 87→85。
- 85 构成：b156 HOLD 8 + 1fca1 系 6（通关带阻塞，含 8009）+ b155 HOLD 16 + b159 HOLD 20（含 1f29c 并入）+ 旧账注散簇 ~35。
- 下一批候选：①b155 HOLD 中 f2b1(40×11B 单值游程，距 R1-FILL 14B 先例下界 3B)/14ed9(列相位窗正解=改挂 TBL 列账扩窗) ②旧账注散簇逐族解冻（需新证据通道或先例对齐复裁）③通关带到达→1fca1×6+8009+$C009 链一次解锁 ≥7 块。

## b161+b162（2026-12-07）：判据 85→35（两批合计净销 50 块）
- **b161**（2991e13）：b155-HOLD 14ed9 复裁闭合——列相位陷阱正解=放弃列窗、改锚 token 带整窗 [14ec2,14eec) 42B；6 分支入窗站逐处判幻影。判据 85→84。
- **b162**（本次 0bb8e2f）：残余无账冷块 53 集中清账（产料=主会话直接——sub-agent Hypatia 产料 probe.next8 字段失真+claims 零产出，回退 rd.js/window.js 自行取证）。36 窗/49 块入账+4 HOLD（9cc/1556b/f98a/1bf39）。判据 84→35。
  - 通道分布：R3-POINTER 指针带 6 窗（b0 $801e/$810a/$828c/$8326/$8502 + b6 $8000 串，全部 LE 相位全对≥$8000+两侧 flush）；R4-JAM 记录带 9 窗（b7 e100/e56d/efb3、b11 16bd4/17242/174a7 等，证人=同构记录对/精确孪生 token/内嵌指针自指）；R2-PERIODIC 3（5a0 rev 替换 MICRO-05AC 母题带窗化/f97b 11B Δ=0x3a 全同孪生/10ba stride-4 网格）；R5/R6/R1-FILL 15；DEADCODE-DROP 3（ac17/105a6/1364d，b160 四判据+全模式绝对寻址数据读对齐流复扫+跳表 LE `17 ac` 扫描=0）；REC-0FF87（表项=窗基址通道）。
  - 复核：recheck_b162.js 六路 36/36 全绿（67-bin hist 并集窗体和全 0/位图零撞 rev 剔除/窗内冷起点==声明/同 bank 硬入口 0）；分支入窗站 b156 口径全判幻影（站点 hist=0+邻域9B hist=0，recheck 增豁免口径，合计 28 站）；ledger_hist_scan hot_rows=0；final_debt 差集 cleared==声明 49 精确、零新增。
  - eff6 教训：窗右端必须收敛到已账 LB000 flush（块体跨入已账窗时缩窗，勿吞已账字节）。
- 35 构成：通关带 7（1fca1/1fca4/1fca5/1fca7/1fcaa/1fcad+8009，待用户人工通关 __recStart()）+ 各批 HOLD（b156 8+b155 残+b159 HOLD 20 中残余+本次 4）+ 旧账注散簇。
- 下一批候选：①通关带到达→7 块一次解锁（含 $C009/$FCA1 链）②b159 HOLD 20 中旧账注散簇复裁（需新证人通道）③f98a/f2b1/1bf39 等短线 HOLD 仅在带扩张出新证人后复评。

## b163（2026-12-07）：通关带例程批——判据 35→28（通关带 7 块清零）
- 触发：用户浏览器第二关通关实测到达 pc=$fca1/$8009 族 ⇒ 通关带为活体代码，**禁 DEADCODE**（bot 通关通道实测不可行，L3 smoke 卡出生台）。
- $FCA1 15B = $FCxx far 包装族第 10 员 **far_wrap_bank2_8009**（切 bank2 JSR $8009）：与已证兄弟逐字节同构（再生 ROM b83eaf48 取证），span [1fca1,1fcb0) 恰夹卡 $1FC92/$1FCB0 half-open 零撞；唯一静态调用者 JSR $FCA1@phys$18c50=已证 hook_probe_8c50 脚本命令表派发——冷因=该命令此前所有带从未派发。
- $8009 = bank2 $8000 跳表槽 #4 **bank2_tramp_accf_8009**（JMP $ACCF，前三槽 b41 已证）。目标 $ACCF 字节带在 TBL-AC95 数据窗内（b121 缩界注"accf 已证只读"）⇒ 本批坐实其**兼代码入口双角色**；Preserve Uncertainty：不改写 b121 历史行，双角色注记于 ROUTINE 行内。
- 通道=b126d/b130 shell 黑盒证（routine_equiv stage2 随状态对拍，无手写 impl）。闸门全绿：routine_equiv stage1 131070+stage2 3639（+8=2 新例程×4）/span_audit 931 例程跨域互撞 0/cyc 74451263/五带+advL2/3/4+wall4 XCHECK PASS/ledger_hist_scan hot_rows=0/final_debt 差集 cleared==声明 7 精确零新增（uncovered 473→466）。
- **剩余 28 全为 HOLD 族**（政策=需新证人复评）：b156 8+b155 残+b159 HOLD 残 20+b162 4（9cc/1556b/f98a/1bf39 等）。DEBT 可证部分至此闭合；HOLD 复评依赖带扩张/新形态证人，无单点巨头。

## b164（2026-12-07）：HOLD 复评批——判据 28→23（4 窗+1 span 延长/5 块）
- 产料=主会话直接取证（/tmp/v60/b164work/{gates_final.js,lib_b159.js}），5 项复评全闭合：
  - TWIN-2B00 phys$02b00 win$ab00 5B（块2b00）：全同孪生@2b0a，M=4/5@b0，C=0。
  - R2-0A8F3/R2-0A913（块a8f6/a916）：period-32 字形对窗互证；热站 JSR $a920@80a9 h1.58M 判跨 bank 槽别名（phys 窗 hist 全 0 实证）；余站全幻影（b156 口径）。
  - R4-15565（块1556b）：记录头 `91 80 51…` 三连@15554/15565/15579+内嵌 LE $808f/$808c；rev 替换旧 L9572 碎窗（旧行保留、复核位图剔除）；M=19/20。
  - **1f29c 翻案**：hotmap=指令头口径（mos6502.js L156/171），旧疑点系站点误读（真站 1ee11 hist57 证带活；1ee1d 冷因=BNE@1ee02 恒不取）；`58 20 b8 fe` 全 PRG 仅 @1f052/1f093/1f29c，与已证 $F093 入口同构 ⇒ screen_init_c_dead_f29d span 左扩 [0x1f29c,0x1f2e5)（entryPhys/shell 不变），唯一来路=已证死支 attract_dead_ee1d ⇒ 死变体定性不变。
- 工具勘正：b162 R6-02B00 行「DEADCODE-DROP 窗」字面触发 final_debt DEADCODE 分支吞行致 unc 不减——改「DEADCODE 豁免窗」，b162 同类污染加勘正注（仅影响 unc 审计字段，不影响判据链）。
- 闸门全绿：final_debt 差集 cleared==声明{2b00,a8f6,a916,1556b,1f29c} 精确零新增（uncovered 466→461）/ledger_hist_scan hot_rows=0/span_audit 931 例程 0 互撞/cyc 74451263/routine_equiv stage1 131070+stage2 3639 全一致/五带+advL2/3/4+wall4 XCHECK 9/9 PASS（state 级）。
- commit 589654f 已 push。**剩余 23 全 HOLD 族**（政策=需新证人复评）：`1148 114a a82 15bd6 187ff bdf8 a62f e4c1 15cc1 15d80 184c0 1878e 19f35 1b0f5 144e 16ab 19adb 277d e754 f2b1 9cc f98a 1bf39`。
- 下批候选仅新证人可达：1b0f5（RLE 网格 `xx f6…ff 00 00 00` 对齐窗）、9cc（TBL-09CE 左扩）、f98a/f2b1/1bf39 等。

## b165（2026-12-07）：HOLD 复评批——判据 23→22（1 窗/1 块）
- 4 候选（1b0f5/9cc/f98a/1bf39）复评：**1b0f5 入账**，3 维持。产料=主会话直接（/tmp/v60/b165/gates.js）。
- REC-1B0E2 phys$1b0e2 win$b0e2 61B：新证人=**窗体明文语义破译**——DD2 人名带 MARANTUS / RAY DENIER / KASSEY / SHADOW（移位码 $b0+A..Z，字母表封闭 17）；变长记录网格 `xx f6 串 ff 00 00 00` 于 [1af00,1b11c) 实测 33 实例；同带邻账家族 REC-1B049/1B074/1B090+LAFEE-1..4 分段推进带的终端段；[1b0f7,1b11f) 无账间隙随窗吸收（b126c 先例）；右界==TBL-B11F 左界 half-open 零撞。
- 候选注纠误：f98a「period 孪生」**实证否证**（体全 PRG 命中 0、stride-24 自相似全差、10B 共享尾串属已账邻带 f970-f989 成员证据不足以隔 5B 跳窗）⇒ 维持 HOLD。9cc=孪生 2 处无语义锚；1bf39=1B 贴界；f2b1=游程拦因未变。
- 闸门：final_debt 差集 cleared==声明{1b0f5} 精确零新增（uncovered 461→460）/ledger_hist_scan hot_rows=0/纯台账批零运行时改动。commit 65c9842 已 push。
- **剩余 22 全 HOLD**：`1148 114a a82 15bd6 187ff bdf8 a62f e4c1 15cc1 15d80 184c0 1878e 19f35 144e 16ab 19adb 277d e754 f2b1 9cc f98a 1bf39`。
- 经验：**明文/语义锚是最强新证人**（b165 一发破译即过全部五门）；下批优先在冷块密区找 ASCII/移位码人名带、文本串、坐标网格等可解译形态（候选区=15cc1/15d80/184c0/1878e 同 b10 $95xx 记录带邻域、b13 $baxx 邻带）。

## b166（2026-12-07）：HOLD 复评批——判据 22→19（3 窗/3 块）
- 3 候选（15bd6/15cc1/15d80，b5 $9bxx/$9cxx/$9dxx token 记录带区）全部入账。产料=主会话直接（/tmp/v60/b166/gates.js 同法）。
- R6-15B67 113B：token 母题带内孪生 @15ba0（Δ=57）；L9B03 pairReach 同通道右续；冷块 15bd6 `d0 fe` = 指针列带 straddle 错位读（站点即冷块自身，幻影）。
- TBL-15CB9 199B：夹卡 REC-15C98↔15d80 双邻 half-open；**成员实锤**=前块尾 15cb8 为奇地址 ⇒ 2B LE 指针对列操作数 straddle（b121 同型），15cc1 非独立数据边界。
- TBL-15D80 117B：`4c` 游程成员 + 41/42 字母组与 TBL-15DF5 行注逐字同族；右界 half-open 零撞。
- 闸门：差集 cleared==声明{15bd6,15cc1,15d80} 精确零新增（uncovered 460→457）/hot_rows=0/span_audit 0 撞/纯台账批。commit 07b097e 已 push。
- **剩余 19 全 HOLD**：`1148 114a a82 187ff bdf8 a62f e4c1 184c0 1878e 19f35 144e 16ab 19adb 277d e754 f2b1 9cc f98a 1bf39`。
- 下批方向：①带隙闭合母题在 b5 奏效——同法扫其余 HOLD 邻账带隙（b0 $89xx/8axx：a82/a62f? e4c1 邻带、b13 $b8xx：19f35/19adb/1b0f5 已清）；②≤6B 填充游程族（16ab/277d/e754/19f35/f2b1）需 R1-FILL 先例强化证人（更长游程或带上下文）；③1148/114a/144e/a82=b156 判全幻影但正向成员不足——待语义锚。

## b167（2026-12-07）：HOLD 复评批——判据 19→17（1 窗/2 块）
- 18 块全量复评（HANDOFF 候选 8 + 其余 HOLD 10）：**1148/114a 入账**，16 维持。产料=主会话直接（/tmp/v60/b167/gates_*.js）。
- FILL-913E phys$0113e win$913e 20B 2块：新证人=**全量单值游程归属重扫**——两冷块同属 00×20 游程 [113e,1152)，达 b158 房内先例下界（FILL-8AF0/8B53 即 00×20 入账）；左界==TBL-1120 已账窗尾 half-open 端接；右界 bd be bf 像素递增带（FILL-8B53 右界同构）。b155 run 清单按块注记未覆盖此二块=**漏检非否决**（b158 摘要『<14B×4』实际清单=16ab/277d/e754/19adb/19f35）。
- 勘误 checkpoint 候选表：a82 块体实为 `4c 4f ce`@[a82,a85)（非 `4c 4f ce` 3B@…gap 右邻=FILL-8AF0 起点 af0 无误）；a62f 块体=[a62f,a630) 含 00 c0（1B 说法不准，闸门按实际块体走）。
- 闸门：差集 cleared==声明{1148,114a} 精确零新增（uncovered 457→455）/hot_rows=0/span_audit 0 撞/纯台账批。commit 65293c6 已 push。
- **剩余 17 全 HOLD**：`9cc a82 144e 16ab 277d a62f bdf8 e4c1 e754 f2b1 f98a 184c0 1878e 187ff 19adb 19f35 1bf39`。
- 拦因分布（本轮全部复核未变）：短游程<14B×7（a62f/e4c1 8B 两界未证、e754/16ab/277d/19adb/19f35 ≤6B）；f2b1（40×11 差 3B）；1bf39（40×2）；夹心贴界×4（144e/184c0/1878e/187ff）；混体无锚×3（bdf8/a82/9cc）；f98a（b165 已实证否证）。
- **收口评估**：可证通道（明文锚/带隙闭合/游程先例/straddle/孪生互证）已逐族扫尽，剩余 17 块均需「房内先例下界微调」或「新语义锚」才可达。若下批再无新证人，建议向用户汇报收口状态供拍板（DEBT=全 HOLD 族、可证部分已闭合）。

## b168（2026-12-07）：终局扫描批——四通道零命中，转 ADR-004 待拍板
- 对剩余 17 块追加四条系统性证人扫描（含两条新通道），全量零命中（证据=workshop/evidence/b168_terminal_scans.md，脚本=/tmp/v60/b167/gates_b168_scan.js+readscan.js+codelikeness.js）：
  ①straddle 相位实锤=0；②邻账带隙=17 块邻带全异质；③**运行时绝对读点**（新通道：已证 span 19290 指令→5567 个 ROM 绝对读写目标建图）=0 覆盖；④反向形态 34B 连读=不可证伪亦不坐实。
- 落 **docs/ADR-004-terminal-hold-family.md**（待拍板）：A(推荐)=HOLD-WAIVER 17 逐块留账+沿用 ADR-003 复热自动撤账语义、非豁免口径判据归零；B=14B 下界下调（不推荐，同证据翻案破坏 b158 不可变性）；C=维持挂起（悬空）。
- commit 65bc463 已 push。判据维持 17。**下一步=用户拍板 ADR-004**；拍 A 则改 final_debt.js 出口口径+METHOD.md 终局口径节+台账 HOLD-WAIVER 批注行，DEBT 线收口。

## b169（2026-12-07）：证据覆盖扩张批——带集 67→95-bin，17 HOLD 零复热
- bot 跳关实战 14 条长带（wave-1 L3-L12×60k 帧、wave-2 L4/6/8/11×120k 帧，WD 输入梯激活，idiom_coverage 100%，~140 亿指令新足迹）；热图+tape 归档 tapes/sweep/（hm_b169*/tape_b169*）。
- 并集终评：17 块复热=0；冷单与 52-bin 基线精确相等（零新增零清除）；台账 1095 行零复热（95-bin 口径 hot_rows=0）；未证已执行块 242=既有口径不变。
- 结论=HOLD 族在深层实战新足迹下仍不可达 ⇒ ADR-004 选项 A（自动撤账豁免）匹配度最高。**仍待用户拍板 ADR-004（A/B/C）**。
- commit b553f02 已 push。判据维持 17。复评脚本=/tmp/v60/b167/b169_eval.js（可重跑）。

## b170 总线级数据读终局扫描（2026-12-08，已上线 0373c99+a25c4de）
- 第七终局证据通道：tools/datamap.js 总线口径数据读足迹（13 带/3.887 亿读/去重 27,883B）+attrib.js 栈归因+ptrwatch.js 指针写点。
- 17 块终判：11 块体内零读；6 块体内命中全部=LDA ($zp),y 共享零页指针 straddle（读窗 18-176B vs HOLD 窗 1-6B 零对齐；e754 块首 0 读；$2B/$2C ≥20 写主 360 万写）⇒ 语义证人=0。判据维持 17。
- 证据=workshop/evidence/b170_datamap_reads.md；bins=tapes/sweep/dm_b170_*.bin；ADR-004 刷新注记已挂。
- **DEBT 线全部自主证据通道（七类）打尽，唯一剩余=用户拍板 ADR-004（A=HOLD-WAIVER 自动撤账·推荐 / B=下界下调 / C=永久挂起）**。拍 A 后工序=final_debt.js 豁免集+复热回冲、METHOD.md 终局口径节、台账批注行、闸门链、HANDOFF。
- 闸门口径备忘：final_debt.js 自定义带目录必须逐个 `--hist-dir`（裸路径参数被静默忽略）；ledger_hist_scan.py/final_debt 的 glob 只吃 `hm_*.bin`，dm_* 数据读 bins 不会污染取指口径（已实证 0373c99）。全链复跑（b170 后）：final_debt 66/29/95-bin 三口径均 17、冷单差集精确；span_audit 931 例程 6/1/1 基线；ledger_hist_scan hot_rows=0。runtime/idiom 自 b164 零改动，XCHECK/routine_equiv 结论沿袭 b164 全绿。
- 2871057：final_debt.js HOLD-WAIVER 预置通道已上线（默认关；台账含 `STATIC-DATA HOLD-WAIVER phys$… win$… NB` 行才生效）。拍 A 后落地清单缩为=①台账尾追加 17 行豁免批（逐块拦因照抄 b167 维持注）+链头 DEBT REMAINING 插 b171 节；②METHOD.md 终局口径节；③闸门链复跑（预期 waived=17 COLD=0 冷单空+台账批注 hot_rows=0 不受影响）；④commit+push+HANDOFF。约 1h。机制三向自测记录=/tmp/v60/b170/（ledger_wv.txt+hm_synth_reheat.bin 可重放）。

## b171 第八通道「指针值反查」新证人批（2026-12-08，commit 16309b0，已 push）
- 判据 17→16（final_debt 95-bin：`--hist-dir /tmp/v60 --hist-dir /tmp/v60/sweep --hist-dir tapes/sweep`；uncovered 455→454；cleared=={19adb} 精确零新增；ledger_hist_scan hot_rows=0；span_audit 931=6/1/1 基线不变）。
- 通道定义=全 PRG 扫 LE 16 位字==HOLD 块逻辑窗址，命中按载体归属判定。10 已证窗内命中 9 否决（拦因=evidence/b171_ptrval_channel.md 表）；1 实锤=已账表 L9944-1 entry $9ADB==冷块起点+次 entry $9AEE 右界⇒REC-9ADB 19B。**勘正：前节备忘「275B」系 0x13→0x113 抄录错，窗体实为 19B，历史 gates 全部按 19B 跑，结论有效**。
- 指针链三段闭环（b169_bot_s42）：表字 19950/19951 读 1623/21 次=span:entities.js 表项取数器(hist 823k)；$29<=$DB/$2A<=$9A 成对写 1245 次/60k 帧；entry→$29→span:conditions.js LDA ($29),y 消费本窗。基址装载一跳站点未钉死=三段并证（Preserve Uncertainty 已注）。
- 脚本归档 evidence/{ptrval_scan,ctx_dump,gates_19adb,gates2_19adb,pw29b,pw29c,pw29d}.js；pw29x 系列=bus 挂钩按目标值/目标表字抓 pc-phys+ROM 上下文（physOf 口径同 datamap.js），带内 ~5-10min/20k 帧。
- **剩余 16 全 HOLD 族，拦因不变；DEBT 线八类自主证据通道全部打尽，唯一关口=用户拍板 ADR-004（A=HOLD-WAIVER，机制已预置于 final_debt.js 默认关，落地批≈1h：16 行豁免台账+METHOD.md 终局口径+闸门+HANDOFF；B=14B→8B 下调；C=永久挂起）**。
- 教训备忘：pkill -f 模式会匹配到发起 shell 自身 cmdline（heredoc 内含同名串）导致自杀——先写文件后另起命令杀进程，或用 pgrep -f "[p]w29…" 括号法且 cmdline 中不出现裸串。
- 125aa33 勘正补扫：原 ptrval_scan 仅扫单槽 LE（欠采样实现缺陷）；补 LE+BE×4 槽全相位=217 命中/86 已证载体全否决零新证人（含 e754 热跳板可否证=落点 u8$10754）；八通道打尽结论经勘正成立且更强。教训：**指针反查类通道必须 LE+BE×全槽相位**，19adb 证人恰是 BE 表成员全靠 straddle 撞中检测入口。
- 完成度审计两项落定（拍板前输入）：①b164(589654f)→HEAD 24 commits 对 runtime/idiom/game/boards **0 文件改动**（git diff 实证）⇒b164 XCHECK/routine_equiv/cyc=74451263 全绿结论在 HEAD 沿袭有效；②HOLD-WAIVER 机制对**当前 16 块现况**回归复验通过=真实台账+16 行豁免（/tmp/v60/b170/ledger_wv16.txt）→COLD=0/waived=16/REHEAT-REVIVE=0，拍 A 后台账行格式即按此生成。注意：final_debt.js 每次运行覆写 /tmp/final_debt_cold.txt，dry-run 后必须用 95-bin 全口径重跑恢复。

## 2026-12-08 ADR-004-A 落地 + b173 边界勘正 + 语义化复查（焦点转向可读性/深度）
- ADR-004 拍板 A 已落账（commit 22dee58）：16 终局 HOLD 块→HOLD-WAIVER，判据 COLD-UNCOVERED=0，
  复热自动回冲通道实测绿（synth bin REVIVE=[9cc]）。DEBT 线闭合，勿再回 16 块取证。
- final_debt.js 工具勘正（9592b8e）：idiom span 正则 `[0-9a-f]` 漏大写 hex + spans 后继仅认 doc
  ⇒ 历史 uncovered 口径全部虚高（95-bin 454 假值，修复后真值 214；span pairs 修复后 931=span_audit 实载）。
  COLD 判据方向保守，0 值不受影响。ledger 行文本政策补注：STATIC-DATA 生效行内禁字面「剔窗」
  （解析器按该词跳行；b173 首跑 213 即此坑，改「废窗因/废行替出」后 212）。
- b173 边界勘正批（ea1c189）：所谓「242 个已执行未语义化块」经复测=正则假象，真实残留仅 2 个
  da65 误析数据块起点，已闭合：$18280 3B 阈值表（predprobe 2p 带 266× 捕获 far_vector_trampoline
  jmpi→$8283=已证 JSR $81B7 桩→RTS 落 $8286，块体后 3B 归 typepos_jsr_stub_8283）+
  $182c8 rev 9B→3B（热点 $182cb/cd/cf 实证归 state4f5x_classifier_82cb span 块越界）。
- 语义归属现值（95-bin，60.7B 指令）：**fetch 加权 idiom 覆盖=100.000%，15332 个热字节全部落在
  例程 span 内；执行面归属残留=0**。闸门快照：final_debt COLD=0/unc=212、ledger_hist_scan
  rows=1098 hot_rows=0、span_audit 931 例程 0 互撞/6/1/1 基线。
- **用户焦点已转向**：语义例程的可读性与覆盖深度（不是再找块）。下一步=对 931 例程做深度审计：
  机械名（Lxxxx 混入）/doc 密度低/「名义语义化实则逐指令搬运」的浅例程挑深翻候选，按 fetch×span 排序。

## 2026-12-08 b174 深度首批 + 可读性地图修正
- b174（d655194+c8586f9）：深翻队列 top5+最热例程深翻，**旧注事实错误 7 处勘正**（fixed_point_mul_dispatch
  正弦表/>>4、object_scan_driver 内环起点、record8 $00C7 条件、four_way 递归非回跳、object_delta
  zp 变址间址+非零即败）。零 span 改动；cyc 74451263 哨兵+span_audit 931 基线全绿（doc-only 批的
  最低验证配置=cyc+index 实载+span_audit，不必重跑 XCHECK）。
- 可读性口径教训：数「注释块」或「doc 长度」单边指标都会误判——doc 与 // 块两处承载语义，
  须按 total=注释+doc 且除以 span 字节数看比例。
- 修正后可读性地图（95-bin fetch 加权）：**"大且浅"(bytes≥40 且 密度<bytes/2)=0**；热且密度<40 字
  的 28 项全为 1-30B 短原语（短 doc 与体量相称，非债）。真余量=中等档：热且 total<80 字 74 项、
  total<120 字 140 项，主体=entities 相机相对偏移原语族(x_off_minus64/y_off_minus50/clamp_camera_*)
  与 banking far_wrap_* 六胞胎——下一步按**族级注释**补"为什么"（几何常数含义、影子栈契约），
  族头一次覆盖一族，不逐条灌水。

## 2026-12-08 b175 族级注释批（camera+far_wrap）+ 可读性地图复测
- b175（8900f62，doc-only）：camera 基准对偶测族 13 员（$1DA4B-$1DB39）逐员对照反汇编
  核对，**勘正 3 处 bpl/bmi 方向翻转**+2 处减法操作数顺序；坐实双链结构（第一测 bpl
  落穿续第二测不 RTS；$DA69/$DAB8 兜底落点兼独立入口）与两处共用清零尾（$DAFB/$DB23）。
  far_wrap 族 10 员 doc 逐员对拍全符，族头补 $BFFF 影子双职契约+$FF2D 魔数防失衡+
  $FC20 内联尾异类。轻配置全绿（index 实载/span_audit 931=0/6/1/1/cyc 74451263）。
- 复测口径注意：可读性脚本(/tmp/v60/b175_readability.js)按"单例程 doc+紧邻//块"字数计，
  **族头对成员不计数**——热且 total<120 名义 245 项/total<80 为 126 项，其中 camera 13 员+
  far_wrap 10 员已实际闭合，真实余量≈百项级；按族聚合 top 家族=base_delta/y_off/bar_*/
  scene_svc/coord_offset，仍是族级增补路径，但单项 fetch 均 <1.1 亿（无巨头）。
- **下一批=§8 dense-but-unverified 抽审**（注释密但未对拍反汇编，勘正风险>字数债）：
  顺序=pick ppu_stream_update($1c670,373B)→camera_scroll_metrics($1deda)→
  mirror_sort_oam_y($1d0b7)→object_script_engine($1077b)→slot_stream_interp→
  collect_sort_entities→slot_record_ptrs。方法同 b174：disph 全 span 通读，doc/注释逐句
  对指令，错一勘一，Preserve Uncertainty 标注未证处。

## 2026-12-08 b175-b178：族级注释 + dense 抽审清单全闭合（可读性/深度线）
- b175(8900f62)：camera 对偶测族 13 员+banking far_wrap 10 员族头；camera 勘正 3 处
  bpl/bmi 方向翻转。b176(e140c58)：ppu_stream_update 重写（旧注漏掉 **120B/次预算机制**——
  $1B=#$78=预算额度，不足整令不退游标；写梯起点 $C6E5 非 $C747；向量表序 $C808 低/$C7E7 高；
  终止符复位=$3F,$00,$00,$00）+camera_scroll_metrics 重写+**新例程 far_trampoline_deda_da47**
  （运行时前驱实锤两站点，自 orchestrate 尾拆出；例程数 931→932）。
- b177(f025613)：mirror_sort_oam_y **运行时定案**=每轮恰 4 对交换×32 轮=页轮转 128B
  （b1:tail=1.00×27309 调用；旧注 32 对/轮系线性解码误导——ratio 法已固化）；
  object_script_engine（操作数存 $03AD/$03AE、$1E 映射补全）；collect_sort_entities
  （排序形态、bank 来源表 $EB23、记录 stride=5+$7F 哨兵）。
- b178(c411e8e+178974f)：slot_stream_interp（$07B9,x=模式+游标双职、倒计时重载、发射段
  =玩家槽 $0738 门控修正+>>3 并入 $07ce 低 nibble）；slot_record_ptrs（符号源 $C7,x、
  门=bit1、变体基址 $6918）。**§8 dense 抽审 7 项全闭**。
- 本段累计**事实勘正 20 处**（全部有反汇编或运行时证据），执行面语义归属维持 100%。
- 工具教训入账：①静态 JSR 字节扫跨 bank 偏移不可靠→调用点以 predprobe/hotmap 为准；
  ②循环体块数须运行时口径（compiled 派发入口包装计数/序列抓取，/tmp/v60/b177_*.js）；
  ③idiom 壳内层 fetch 不走 cpu.step，step 级 hook 会漏。
- 下一步候选：中等密度档族级增补（base_delta/bar_*/scene_svc/coord_offset 家族，
  名义 total<120 约 245 项含已闭合族头）；或按 fetch 继续抽审次热 dense 例程。
  轻配置基线更新：span_audit=**932** 例程 0/6/1/1，cyc=74451263。

## 2026-12-08 b179-b181：族级审计三连推（可读性/深度线，remote=ddca666）
- b179(8bf4a67)：base_delta 族 2 处减法操作数勘正；HUD 亮段门控六员系统性勘正 11 处
  （门位=AND #$02 bit1 六员全误写 bit2；窗口=[lo,hi) 内跳过/外发射 五员方向反；
  阈值等差 lo=$08k/hi=$D0+$08k 入族头）；norm_pair_shift8($88DD,10.6 亿 fetch)
  名实勘正=定点乘 $02←($02×$03)>>8 非除法。c411e8e 提交信息被 $-展开损坏→git notes 勘正。
- b180(8f5ef1e)：cmdstream 族 6 员 9 处。族头误标 $1e8b3-$1e8c5"数据缝隙"实为 op3
  handler 代码（静态可证+全语料 fetch=0，不设壳）；$E90B 勘 5 处（三级表
  $044A[$1A]&$7F→$00BF→$E9A7、$00BF≥2 才换查 $E9C4、$1D=2×表值、游标语义幻影、
  符号测试对象=$044A[$1A]）；$E98E 补 Y 保形调用约定（返回 A=旧 Y，caller 靠它
  做流内定位，$E8C5 旧注"A=$1D*3"漏游标项）。
- b181(ddca666)：conditions 四员大勘正——**"$1F=面朝方向"证伪**：实为引擎轮计数
  （resolve 清零+每记录 INC+$88CE cmp #$03 锚；bot6 90000f 探针 197556 采样仅
  {0,1,2}，方向旗标不可能取 2）→bit0=轮次奇偶选极性；"玩家"误标→脚本操作数对。
  另 flag_mirror_clamp 阈值量化（非钳位）、double_pos16_x A 入参（非自加倍）、
  oam_shadow_merge 出环=RTS（非派发）。scene_svc 六门/record_emit_header/
  coord_offset 四件套对拍全符零改。
- 探针经验入档：①共享机 load≈24 时 tape 跑测 ~7s/1000f（空载 0.37s），跑前查
  uptime，长带放后台并行做下一族预读；②ZP 读用 m.bus.read(0x001f)（cpu 无 zp 数组）；
  ③tape_play1 前 2000f 引擎带不执行——按 hm_<tape>.bin 先定位哪条带对该入口有
  热贡献再选带（本例 bot6）；④disph 参数是 phys 全址，勿漏 bank 前缀"1"。
- 队列现状：cond_delta_sign✅ oam_shadow_merge✅ scene_svc✅ flag_mirror_clamp✅
  coord_offset✅ record_emit_header✅（本三连推覆盖）。下批候选=可读性地图
  total<120 且 fetch>0 的族级增补（bar_* 余员/y_off/attrstream 族），或按
  fetch 继续抽审次热例程（hudstream/attrstream 带内）。

## 2026-12-08 b182-b184：热薄档对拍三连批（remote=171b08b）
- b182(b236be0)：total<120 且 fetch>0 档九员——全符六员；精确化三员（slot_script_index_86df
  尾步=高两位互换 bit7↔bit6、obj_flag_tramp_a463 入口无条件 LDY #0、attr_pair_two 发射
  非对称口径+索引 y=4x+2）。
- b183(4ebf93d)：**$0034 分支方向系统性病灶**再现——bar_emit_t23 族 y60/y80/y40 三员反写
  （与 b179 HUD 门控族同款），y40 还整支漏记 $A982 共尾二次 JSR；mode_gate_8507 补
  $0359,x∈[$12,$17)→$8535 整带漏记支；全符四员。
- b184(358b801)+b184b(171b08b)：attrstream 尾段+interrupts 帧处理族十一员对拍，勘正 9 员：
  frame_handler_f0 "四段 JSR"计错实为七段；**far_state_handler($EB9B) $F0 分派方向反写**
  （bmi→$EC14 bank 弹还原汇，未忙才落穿 $EBB9）；frame_mode_tail "$F0 正化"反写（实为
  |=#$80 置忙）+分派全口径（$F3 bit7 一次性消费→$F4:0/1,3/其余→$D96D/$ECDD/$D99B，
  汇 $EBF7=$EC28/$EC2E 双行表信箱写 $C000/$C001/$E000,X）；alt_frame_handler 漏记 4/6 段
  调用+$E8→$2001 掩码恢复且无 $F0 门控；flag_bit7_gate 漏 X<4 中支三路派发；
  slot_alt_path_reset 漏 $07BF,x←0；attr_emit_80/attr_pair_81 补 Y=4x 步；attr_or30_cond
  三门方向定死。全符 2 员(attr_pair_jsr、余五员见 b184 提交注)。
- 病灶归纳：**分支方向反写是旧注头号错误类**（b179 HUD 六员、b183 bar 三员、b184 帧处理
  两员），凡旧注含"负/正/置位则/跳过"字样一律按反汇编 BMI/BPL 逐条复核。
- 轻配置基线不变：932 例程 0/6/1/1、cyc 74451263。教训补：commit -m 双引号内 $ 会被
  bash 展开损坏（c411e8e 后又现一次）——**提交信息一律 heredoc 落文件后 git commit -F**。
- 下批候选：帧处理族余员（irq_service_ec7d/ecb7、irq_mode_gate_ecdd 已引未深拍）；
  或可读性地图 total<120 余档按族推进（y_off/bar_* 余员）。

## 2026-12-08 b185-b186：interrupts 域全员对拍闭合（remote=ff5c909）
- b185(ee3f37d)：NMI/IRQ 派发侧六员勘 4——**nmi_vector_dispatch_ff60 N/V 双反写**
  （真值表：N 清→$FF6C；N 置∧V 清→$EB6E；N 置∧V 置→$EB9B）；nmi_glue_ff6c V 反写
  （bvc $FF71=V 清弃帧）；irq_service_ec7d 死支定位 $EC87-$EC8E($EC2E 双行变体，
  $EC85 恒跳因 LDA #$80 置 Z=0 非自指)；irq_service_ecb7 首跑支整支勘正(#$18 写
  MMC3+JSR $F611 B 屏滚动提交，非 $E000 信箱尾；复跑尾无 INC)。全符：ecdd/ff69。
- b186(ff5c909)：主体四员勘 3——frame_service_c14e "$BFFF PHA 丢弃"不实（跨三段
  暂存、RTS 时 A=应答值）；irq_brk_handler 压栈顺序先 $EB 后 $BFFF+向量表四项
  (0→$EC6C、1/3→$EC7D、2→$ECB7)；nmi_handler 补 JSR $D96D+$F0=0。全符：d0a0。
- **interrupts 域 16/16 员对拍闭合**；本域勘正累计 12 处，方向反写病灶再次占大头。
- 下批=attrstream 余员（attr_pair_one/attr_or30_emit/attr_hi_or_dispatch 等）续扫。

## 2026-12-08 b187-b189：attrstream 域 26/26 对拍闭合（remote=c85ec7e）
- b187(01f05e6) 中段八员勘 3：attr_hi_or_dispatch 三路派发（X&3==2→$8709 发
  #$80——旧注误记成走 $86B8 尾拍/X≥4→$86E8/X<4→#$02 尾拍，与 flag_bit7_gate
  同构三岔）；attr_or30_emit 发射字节高 4 位来自 $07CE,y、低 4 位=量化值（旧注
  方向反）+漏记 $07CE,y&=$F0 写回副作用；attr_hi_emit 补 Y=4x。
- b188(e0a22c0) 头段六员勘 5：**attr_flush_four 清理落点=[$0738 玩家槽]非入参 x**
  +X 先归约 X&3+跳过路径亦写 $0720[$0738]；**attr_byte_store/triple_store 寻址
  =LDA ($00),X 变址间址**（旧注 ($00),y 系 B1 操作码误读——同类寻址误读要扫）；
  objptr_emit 删幻影"#$02 尾拍"支（$86D0 误植），三岔 (X&3)!=3→$87C3/X==3 表基
  /X==7 直尾；objptr_lookup_emit 补 X≥4 支+归一化链+尾比对仅设标志。
- b189(c85ec7e) 尾批五员勘 1：attr_col_emit_cee0 PHA 保 $19/Y 非 A。
- 域闭合：interrupts 16/16、attrstream 26/26。勘正率≈50%——**未拍域的平均
  doc 质量远低于已拍域，后续域按"每条 doc 必反汇编对句"处理，不设抽审捷径**。
- 新病灶类型入账：①寻址模式误读（($00),y vs ($00),X）；②清理/写回索引混用
  （入参 x vs 玩家槽 $0738）；③PHA 现场对象记错。
- 下批=entities 相机相对偏移原语族（x_off_minus64/y_off_minus50/clamp_camera_*，
  b174 可读性地图判定的"为什么"缺量族）。

## 2026-12-08 b190-b191：bank7 尾部+entities/cmdstream/sprites 六员×2 批（remote=28e3e50）
- b190(866ff49) banking/ppu/input/timing 六员勘 3：far_rts_bridge($FF2D) CMP $BFFF
  **相等→RTS**（旧注 doc+族头双反）+补 #$87/#$86 双槽写序；far_call_epilogue($FC2F)
  PLA 弹栈=调用前 $BFFF 窗口快照非返回址高字节；ppu_mode_toggle_f5e0 $2006 装载
  方向（($0663&2)!=0 才 #$23）。全符：wait_pad_fb3f/wait_flag_f1_set/read_pad_bits。
- b191(28e3e50) 六员勘 4：object_delta_from_record($EA7B) step3 高字节==0 才继续+
  写 $0203,x←$1F 非 0；negate_a_if_flag_set($EB19) 清 C 仅取负路（V=0 不动 C）；
  player_cmd_dispatch($8832) 三路（槽忙→$8851 RTS/X<4 空闲→$07F1←整Y/X≥4→Y&$0F）
  +双入口 $8832(先 LDA $01)/$8834(attrstream JMP 借用点)；stage_sprite_records($EA2D)
  C=0/C=1 共用游标推进尾非原地重试。全符：cmd_fetch_dispatch/hide_all_sprites。
- 未拍榜剩余（fetch 降序，脚本 /tmp/v60/b190_unaudited.js，708/919 名义未拍含假阳性）。
  下批候选：div16_by_240($C906)、copy32_record_to_table($AC83)、
  object_state_predicate($B394)、table_window_bounds($1E0C4)、
  record8_load_recenter($B40C)、rot24_left_by_y($AB12)。

## 2026-12-08 b192-b194：未拍榜三批×六员（remote=7c928e5）
- 先纠正焦点口径：「242 块」已在 b173 证伪闭合（HANDOFF L1702），执行面归属残留=0；
  当前实际任务=doc 深度审计（对未拍例程按 fetch 降序批批反汇编对句）。勿再找块。
- b192(c444ed1) 勘 3：copy32_record_to_table($AC83) LDA ($29),X 定槽寻址（病灶三现）；
  record8_load_recenter($B40C) $00C7<0 镜像=两对就地取反非『翻 X 增量』+基表实名
  ($00AD:$00B6 相机基/$0077:$0080 玩家基)；div16_by_240($C906) 补 X=#9 入口/被除数
  $04:$2C/余数双落 $2C+$04，镜像版 $DEFA 实证。全符：table_window_bounds/rot24/object_state_predicate。
- b193(0931240) 勘 4：cam_follow_delta_de34($DE34) 直补非对称 ±3（旧注只记 +3）；
  hud_step_dispatch($A85E) $0485 计数器漏 INC；hud_build_kick($A800) 六次派发/bit1 门/
  ($29),X 寻址/$0485 阈值覆写四处；slot_classifier_a5ee($A5EE) 全 span 通读——折算网写
  $6C,x 非 $047E,x（目标混记），$A768/$A774 支复位带条件。全符：main_frame_loop_ed88/pair_flag_sink_a797。
- b194(7c928e5) 勘 3：slot_state_tick_806e($1006E) 早退门 bit2 非 bit4（头+doc 双错）+
  $83B0 分岔漏记；slot_scan_8058($8058) 『交换清理』实为定向偏移同步+$03CC,x 恒 INC；
  script_record_resolve_871f($1071F) ×5 索引（旧注 <<2）+定槽寻址+越界跳读。
  全符：mul8_shift_add/cmd_advance_stream/cmd_sprite_delta。
- 病灶频次更新：分支方向/门位记错仍居首（b194 bit4≠bit2 系新亚型=AND 掩码值读错）；
  ($zp),X 定槽寻址误读已成第三现（b188/b192/b193/b194 四现），审到 LDA *,X 一律先核操作码。
- 未拍榜余 ~688/919（假阳性在列）。下批候选：slot_motion_tick($14852)/bar_value_emit_scaled($A9A4)/
  record_space_check_e2e6($1E2E6)/cmd_emit_records_b($EA2E)/delay_calibrated($FE6D)/
  pair_table_ptr_gate($B3D8)/record_emit_header($ABFE)/pair_diff_triplet_b272($13272)。

## 2026-12-08 b195-b196：未拍榜两批（remote=ec98006）
- b195(ce13b69) 八员勘 4：slot_motion_tick 漏在场门 $0730,x bit4；pair_table_ptr_gate
  指针/数据对记反+定槽寻址（病灶五现）；bar_value_emit_scaled "24 位值"失实（发
  标记 #$FD/#$FE 非数值）；pair_diff_triplet_b272 高字节实名 $9D/$B8/$82 系+$19 早退门。
- b196(ec98006) 六员勘 3：delay_x_dex 烧满 X 轮非 x-1 + "调用点 LDX #$0C"不实（xrefs
  零静态调用点，入口动态 Uncertainty 注记）；scroll_commit_d96d $2005 连写序 $0662 先；
  slot_scroll_tick_8020 $D0/$D1 快照压弹序（D1 先压/D0 先弹）。
- 新病灶亚型：①发射"标记还是数值"记错（b195）；②凭空记一个静态调用点（b196，
  审计时调用点声明一律 xrefs 复核）。
- 未拍榜余 ~679/919（假阳性在列，头部热度区已清）。下批候选：main_slot_scan_a1d3/
  slot_script_tick_80c7/slot_animator_jmpi_80ad/pace_gate_abb0/slot_timer_flag_820b/
  oam_shadow_merge($FD8B)/pair_center_dispatch_a278/cam_view_bounds_clamp_dd8d。

## 2026-12-08 b197：scenemode/ppu/animator 六员（remote=17a3a85）
- 勘 3：slot_animator_jmpi_80ad INC 门方向反（BPL=正才 INC）；pace_gate_abb0 模式 4/7
  门控混记（4 限 $0359∈{0,3}、7 限 {1,2,3} 且 2 加 1/3 减）+第二出口 $AC22 漏记；
  oam_shadow_merge 公共环真公式=~(E0&E2) 逐位 NAND（旧注 AND NOT 失实）。
- 全符：slot_timer_flag_820b/main_slot_scan_a1d3/slot_script_tick_80c7（后半 span 续拍）。
- 未拍榜余 ~673/919。本会话累计 b191-b197 七批 44 员次、勘 24 处。

## 2026-12-08 b198：timer/camera/cmdstream 六员（remote=d2d1e59）
- 勘 2：timer_clear_if_flag34_8 门=bit3(#$08) 非 bit5（掩码值读错亚型第二现，名字里
  _34_8 早提示）；cam_x_base_gate_c160 #$F8 单字节掩非双字节、非零=落穿续跑。
- 全符：slot_sign_pack/cmd_scaled_pair_emit/cam_view_bounds_clamp_dd8d（块4 无条件覆写
  怪癖实证）。pair_center_dispatch_a278 仅结构级，全 span 逐句挂欠账。
- 未拍榜余 ~667/919。本会话累计 b191-b198 八批 50 员次、勘 26 处。

## 2026-12-08 b198-b199：（remote 见下）
- b198(d2d1e59) 勘 2：timer_clear_if_flag34_8 门=bit3(#$08) 非 bit5（掩码值读错第二现）；
  cam_x_base_gate_c160 #$F8 单字节掩非双字节、非零=落穿续跑。全符：slot_sign_pack/
  cmd_scaled_pair_emit/cam_view_bounds_clamp_dd8d。
- b199(空提交留痕) 十员全符零勘正：a278 全 span 欠账闭合；far_dispatch_8825 压栈对
  $4888=far RTS 窗口回跳（落物理 $C888），旧注语义链转写核实不改。
  全符率升高=未拍榜头部渐近"已审质量区"，后续批可加大到 8-10 员提速。
- 未拍榜余 ~666/919。本会话累计 b191-b199 九批 67 员次、勘 28 处。

## 2026-12-08 b200：cmdstream/far-call/io/math 九员（remote=9cdc92b）
- 勘 1（纯注记）：div_preamble_c8fe($C8FE) 清窗实名 $04/$05（LDA #0 双写），旧注笼统。
- 全符八员：cmd_stream3_emit_b($E8A1)/far_wrap_bank5_8003($FC34，曾疑 $8204 漏 PLA
  为栈泄漏，查证 far-call 约定后排除误报)/slot_flag_gate_8196($8196)/
  oam_dma_trigger_fe62/pad_strobe_latch_fdf0/pad_merge_fe12/ntsc_gate_tail_b2d0/余员。
- 未拍榜余 ~657/919。本会话累计 b191-b200 十批 76 员次、勘 29 处。

## 2026-12-08 b201：engage网/slot服务/行为派发 九员（remote=1d420b3）
- 勘 10（本会话单批最高）：engage_state_net_b716($B716) 五处（$0448,x 门证伪无独立 CLC
  支、$B7D3 负目标 $B7F0、$19==2 双支均写 $45,x、$B7B1 方向反、$B7F8 段整体重写）；
  slot_service_a470($A470) 「复位 $6A,x bit7」方向反+幻影 $0460,x+静态调用点证伪；
  slot_restart_tail_81f2 双静态入口全证伪（b196 型第二现，真入口=animator 向量表）。
- 全符：slot_frame_step_8020/scroll_latch_shadow_d9b9。
- 未拍榜余 ~648/919。

## 2026-12-08 b202：banking/帧门/engage/cam/neg16 九员（remote 见下）
- 勘 2：neg16_29_b260 调用点补齐 7 站；pair_store_both_a3b2「$045E 符号对」证伪
  （实为 $045E,X←X 单写+$0456,X+1←Y⊕1）。
- 全符七员（含 slot_engage_85aa、cam_y_base_gate_c3d0、slot_script_index_86df 等）。
- 未拍榜余 ~639/919。本会话累计 b191-b202 十二批 94 员次、勘 41 处。

## 2026-12-08 b203-b204：slot 门族/scenemode 两批（remote=3f87f43+b204）
- b203 勘 4：player_stream_fetch 寻址 ($00,X) 非 ($00),y（病灶②第六现）；
  x_off_minus64 与 cam_dist_gate 同型「adc #$xx/adc #$00=16 位加」被误记「减 $40/$8080」
  ——新病灶亚型⑨（ADC 高字节仅带进位的 16 位加误读为减）；slot_flag_reset 门=低两位零。
- b204 勘 2：abs_delta_vs_four 高字节 $009B 实名；cmd_emit_records_a 扣减方向实化。
  全符含 scene_mode9_service_b266 全链（大员逐句零勘）。
- 未拍榜余 ~622/919。本会话累计 b191-b204 十四批 112 员次、勘 47 处。

## 2026-12-08 b205：record/far/attrstream/mode3 九员（remote=b205）
- 勘 3：attr_shadow_merge ($C326) 「($29)+2」实为 ($29,X) 同址两读歧体（病灶②第七现）
  +「两处写」幻影；slot_pos_record 漏 $0730,x bit3→#$FF 分流；mode3_sched $11:$12
  公式误归表来源。全符六员。
- 未拍榜余 ~613/919。本会话累计 b191-b205 十五批 121 员次、勘 50 处。

## 2026-12-08 b206+b207：disph 仪器事故（重大）与 zp 间址家族回炉（remote=3c4afa5+df42c38）
- **b206 九员勘 4**（bar_nibbles_tail 幻影 JSR/delay_x_nop 轮数/stream_clamp $E007
  归属/fill_y_bytes 留存口径）+ 发现 **tools/disph.js 实参打印 J/I 标签互换**：
  (zp),Y 印成 ($xx,X)、(zp,X) 印成 ($xx),Y。执行核 SPEC/ea() 正确、游戏行为零影响，
  但病灶②『寻址误读』家族七现全部由此仪器层制造。
- **b207 回炉 17 员**：回滚 2（b203 player_stream_fetch、b205 attr_shadow_merge
  的"勘正"本身是错的）；勘正/证伪/实化 15（含 init18_snd_timer_8d24 前导 4 条
  指令整段伪造、state14_gate_8d80 乱码注、cmd_init_9039 #$40 笔误）。
  回扫 indcheck=0/0；**纪律：历史引用与域族注记用全角括号避扫描器；disph 输出
  的间址实参必须按 core ea() 口径复核原始字节后才能入注**。
- 未拍榜余 ~604/919（名义 675=MARK 覆盖不足含大量已拍假阳性；高热度区已清）。
  本会话累计 b191-b207 十七批 147 员次、勘 71 处。

## 2026-12-08 b208：anim释放/far跳板/mmc3/cam钳位/OAM交换/嵌套流 九员（remote=598933c）
- 勘 5：player_anim_release 仅清 bit2（旧注 bit2/bit0 不实）+JSR $8245 计时门自旋
  重试环漏记（$8245=player_move_gate 非「推进」）；far_vector_trampoline_8081
  「已证 $85D2 路」证伪（BPL/BEQ 落 span 尾 $80A3 RTS，rts_85d2 系 bank4 误植）；
  mmc3_commit_ec6c $FC34 名号 bank2→bank5、$EC57 尾第二 PLA→$EB 序实化；
  cmd_load_row_metric「保 Caller Y」证伪（保 A=旧 Y，Y 被 LDY $00BF,X 覆写）；
  cmd_nested_stream 补 $1E=Y+JSR $E980 主游标推进。
- 全符四员含 cam_pair_cond_clamp_dd0b 调用点 $DA44/$DD04 字节扫+对齐双复核。
- 未拍榜余 ~595/919。本会话累计 b191-b208 十八批 156 员次、勘 76 处。
  下批候选：frame_mode_tail 尾段续拍/table_window_bounds 深审/stream_dual_load_9129/
  motion_arm 族抽核/pose7 族抽核/state 族 handoff 三员($9423/$94A7/$9518)。

## 2026-12-08 b209：motion_arm×2/state handoff 三员/伙伴装载/帧模式尾/双流/pose7 九员
- 勘 5：state50_handoff_9423 doc 幻影（无 $03e7,Y 读、无 JSR $9FD9）+漏六对坐标交接与 $044a,x
  就地清符号+$A370 前置次序；state51_handoff_94a7 漏 $A34C/$044a,x 清符号、$A370 次序误置、
  TBL-$9383,x 系 TAX 换槽（后续门与写回用换后 X）、$63,x 系 zp（同族 $9518 用绝对 $0063,x）；
  state52_release_9518「$29=$00/$e0」失实（实 $29=#$20/$2a=#$00，负路只改 $29）+「清槽收束」
  不实（$43,x=0 仅三路门全过路）；partner_load_a22b 调用点 5→**13 站**（字节扫 20 2b a2 复验）；
  frame_mode_tail 头注「$F0 正化」方向反（|=#$80 置忙），出 span 断言全部亲验后判全符。
- 全符四员：motion_arm_copy_d466/motion_arm_abs_off_d47f/stream_dual_load_9129/pose7_timer_8932。
- 新病灶亚型：**同族三 handler 中 TBL-$9383,x 有的 TAX 换槽、有的只 TAY**——换槽后所有 zp 读
  与 $43 写回都落在换后槽上，审 state5x 族必须先判 TAX/TAY。
- 未拍榜余 ~586/919。本会话累计 b191-b209 十九批 165 员次、勘 81 处。
  下批候选：table_window_bounds 深审、motion_arm 族抽核、pose7 族抽核、state 族其余 handoff
  （$95a1/$9617/$9659/$97cb/$97fb/$9823…）、obj_gate_cond_a329 调用点声明复核。

## 2026-12-08 b210：真未拍榜口径重建 + 热榜前九员
- **口径勘正**：旧 `b190_unaudited.js` 只看 idiom 源块有无审计痕 → 假阳性泛滥。新
  `b210_pick.js`（corpus=HANDOFF+近 200 条 commit + 源块痕 + 名称别名去 hex 后缀）后
  **真未拍=513/919**（旧口径 674/「~586」全部作废）。此后批选一律用 b210_pick。
- 勘 6：mmc3_r6_latch2_gated_fefd 站点 14→13 + 『$00EB←#$80』归属错（#$80 是 $FF10 立即数）
  + **$FF13 的 $EB 00 在 NMOS 2A03 是 SBC #$00 非占位伪指令（C=0 时 A 减 1）**；
  slot_decay_tail_81ca 入口『$81C7 落穿』= 跨 bank 同 log 地址幻影（b208 型第二现）；
  pad_up_flip_eee4『否则 Y=0』幻影（Y 只取 #$FF/#$39）；scenestream_modegate_a0d7
  BCS 目标错 + 『bank4 孪生 main_slot_scan_a1d3 同构』全 PRG 无孪生；
  scene_slot_init_84ca 出界目标 $8502 幻影；player_slot_scheduler 段二槽范围 3..0 与
  $073b+=$0739 增量漏记（且名称『player』只覆盖段一 7..4）。
- 全符三员：wait_frame_ge1_ret / pop_rts_dea5（PHP-PLA 配对核过）/ cond_override_delta_sign。
- **工具事故已修（未入历史）**：patch_doc 用 `'",\n};'` 单一定界符，遇 doc 无尾逗号的写法会
  吞掉后续整段代码（conditions.js 一度 ReferenceError）。改为 `'",\n};'`/`'"\n};'` 取最近者
  + 距离上限断言 + 每文件 `node --check` + index 实载 919 复核后才进闸门。纪律：**改注释
  脚本必须跑 `for f in idiom/*.js; do node --check $f; done` 与 index 实载双检**。
- 未拍榜余 ~504/919。本会话累计 b191-b210 二十批 174 员次、勘 87 处。
  下批候选（b210_pick 顺延）：xy_restore_$BB46/$BD8D/$BCC9 三胞胎、stage_gate_e8bit_800e、
  frame_phase_service_d039、scene_svc_gate_b1b0/b375、bar_emit_t23_y60/y20/ya0 三族、
  record_pair_fetch_92d5、coord_offset_add/sub_alt_9f4a/9f7e 对。

## 2026-12-08 b211：未拍榜十员对拍（舞台门/帧相位/场景门×2/血条×2/记录对/恢复尾三胞胎）
- **计数勘正（自审）**：本批实为 **勘 4 / 全符 6**（十员）——勘=xy_restore_bb46、
  frame_phase_service_d039、bar_emit_t23_y60、bar_emit_t23_y20；commit 抬头误记『勘 5』
  （其 ⑤ 项系编辑残留，已 amend 删文但计数未追溯）。会话累计应为 **91 处**、廿一批 184 员次。
- 勘 5：xy_restore_bb46 前驱张冠李戴（$BB41 写 **$0399** 而非 $0653,x；$0653,x 环属 $BD80=
  xy_restore_bd8d 前驱）；frame_phase_service_d039 相位门操作数记错（只测 $0660 bit0，$065F
  不参与）；bar_emit_t23_y60/y20 **各漏两笔尾效应** STX $05BC + INC $0485（同 hud 计数器）。
- 全符五员并补入口清单：stage_gate_e8bit_800e（bank2 跳表第 1 项 phys$08000）、
  scene_svc_gate_b1b0（JSR $EDA8 唯一）、scene_svc_gate_b375、record_pair_fetch_92d5
  （JSR 恰 6 站；($29),Y 双读原字节亲验）、xy_restore_bd8d/bcc9（分支+JMP 站点全列）。
- 新病灶亚型：**同型 PLA TAX PLA TAY RTS 三胞胎互相张冠李戴**（同域同形状例程的前驱/写址混记）。
  纪律：审同型尾块时必须逐员取各自 JMP/分支站点表，不能靠形状推断。
- 未拍榜余 ~494/919。本会话累计 b191-b211 廿一批 184 员次、勘 92 处。
  下批候选（b210_pick 顺延）：coord_offset_add_alt_9f4a / coord_offset_sub_alt_9f7e 对、
  slot_hit_flags_82fe、script_flag_dispatch_88f0、pad_select_service_98e4、
  stage_gate_service_8ed3、neg_scan_3e3f_8b47、cmd_far_tail、cmd_fetch_trampoline_ea78、
  slot_loop_restore_a228。

## 2026-12-08 b212：未拍榜九员对拍（Select梯级/旗标双链/关卡门/槽旗标/坐标alt对/血条ya0/恢复尾/取令跳板）
- 勘 5：①pad_select_service_98e4 重勘——$FFF6 门方向反（BPL 即出，须 bit7=1）；AND #$CF 后
  ASL 梯级位号全错：bit0→$0422<$0E 门后 $34|=#$01、bit1→INC $0423+JSR $8F18；三 ASL 取末 C
  测 bit4——被掩码恒清 ⇒ $3E=0/$3F=0 两支静态不可达（死支）；bit6 非零 RTS；$E1&$40 尾探测
  两路合流 $992C RTS 被弃。②script_flag_dispatch_88f0 双错：『&$C0==0→$8943 即出』不实——BEQ
  真目标 $891A 第二链；真身双链比较器（X=#$00 链失败汇 $8943；PLA+AND #$0C==0 亦命中；二链
  X=#$02；全过 INC $0423+JSR $8F18）。③stage_gate_service_8ed3 漏两笔 BMI $8F17 早退+两路
  组合式混写；$D140 实名 enemy_spawn_sweep_d140（JSR 恰 2 站 $18e90/$18eeb）。④⑤coord_offset
  _add/sub_alt 入口对抄邻家未核站（实 ab/bc 与 ac/bd，旧注各错一半）——**新病灶：同族抄入口注**。
- 全符 4：slot_hit_flags_82fe（三入口亲验，$82FB STA 落穿属实——**前审只扫分支目标误疑落穿**）、
  bar_emit_t23_ya0（补入口 JMP $AB2E@phys$ABF6 唯一站∈bar_gate_t2b_ya0）、slot_loop_restore_a228
  （phys$12219 亲验确系四槽环，**前审查 $0A219 系跨 bank 误植朝内误报，原注实对**；入口=$A226
  环尽落穿）、cmd_fetch_trampoline_ea78（DEC $1C 归零 BNE 不取落穿成立+补 BEQ@$EA6C 二入口）。
- 纪律补：判『落穿』不能只扫分支目标（fallthrough 无分支指向）；判『跨 bank 同 log 地址』前必须
  先按该员 entryPhys 所在 bank 换算反汇编地址——b208/b210 两现是原注误植，b212 首现审计侧误植。
- 未拍榜余 485/919。本会话累计 b191-b212 廿二批 193 员次、勘 96 处。
  下批候选（b210_pick 顺延）：neg_scan_3e3f_8b47、cmd_far_tail、record_write_tileset_e296、
  script_stream_loader_a073、scene_svc_gate_b5af/b7f5/b8f3、slot_left_probe_8312、
  slot_low_gate_8335、pair_ready_gate_b36a、slot_gate_trampoline_8003。

## 2026-12-08 b213：未拍榜九员对拍（负扫描/far回程尾/槽左右探针/场景门三连/脚本流加载/图组写手）
- 勘 2：①neg_scan_3e3f_8b47 入口漏站 $8A3A（JSR 实恰 5 站；$8A02/$8A3A/$8A4E 皆 mode34_89f7）。
  ②script_stream_loader_a073 重勘——终止符=#$7F 非 #$00（$00 是普通数据字节）；bit7 行标记路
  =INC $065E 比 (v&$7F) 上限、越限 INC $065D+$065E=0（非『回卷表首』）；数据字节 (v&$70)>>4→Y、
  v&$0F→$0653,Y（『ASL $4C 置位』幻影）；$0422!=9→BNE jmp_a0d7_a0cb。
- 全符 7（均补入口）：cmd_far_tail（JMP@phys$1E7D3∈collect_sort_entities）；slot_left_probe_8312
  （BEQ@$830A 唯一站；$830C 落 slot_right_probe_82f5 span 内 JSR pos_right_bias_83a5+JMP
  slot_pair_load_833d；分支扫描 $182F8 命中系 LDA $D0 操作数假阳性）；slot_low_gate_8335（对称，
  BEQ@$832D∈slot_left_fix_831a）；scene_svc_gate_b5af/b7f5/b8f3（$0422==6/7/$0E 链，入口 JMP 站
  phys$1B37C/$1B5B6/$1B7FC，与 b375 链闭合）；record_write_tileset_e296（双入口=record_write_stage_
  e247 之 BEQ@$E24D+STX@phys$1E295 落穿）。
- 工具事故（已修未入历史）：patch 脚本 python 串拼接漏 JS 续行 `+ "`，node --check 双检拦截——
  纪律再证有效：**闸门前列必须 --check 全目录 + index 实载**。
- 未拍榜余 476/919。本会话累计 b191-b213 廿三批 202 员次、勘 98 处。
  下批候选（b210_pick 顺延）：pair_ready_gate_b36a、slot_gate_trampoline_8003、
  hit_target_gate_b14b、type4_offset_gate_8560、stream_advance_tail、record_write_stage_e247、
  slot_zero_rts_a416、slot_active_gate_84b7、slot_target_gate_842b、coord_offset_sub_9f64。

## 2026-12-08 b214：未拍榜九员对拍（槽门跳板/流推进尾/清零尾/活跃门/槽目标头/图块写手/配对就绪门/命中门/类型4偏移门）
- 勘 5：stream_advance_tail 幻影前置 JSR $E059（属前驱 $DFE4）；slot_target_gate_842b『$8422 落穿』
  幻影（countdown_tick_8422 以 $842A RTS 收口）；record_write_stage_e247『落穿』措辞实为 BEQ 直跳
  +入口 4 站补记（$ADF9/$AE22/$EDD6/$F5A9）；hit_target_gate_b14b 三错（敌/我侧门群归属互换、
  尾部 SEC/CLC 方向反、玩家侧 $04|=#$04/#$02 段漏）；type4_offset_gate_8560 入口 log $BD1E→$FD1E。
- 全符 4（补入口）：slot_gate_trampoline_8003（跳表两项字节亲验）；slot_zero_rts_a416（pair_store_slot_
  a36c JMP 唯一站）；slot_active_gate_84b7（JMP@$8432 唯一站）；pair_ready_gate_b36a（JSR 恰 2 站复确认）。
- 工具事故二现：patch 新文本漏 JS 续行闭合引号，node --check 拦截。**升级纪律：patch 脚本写 doc 后
  立即对全目录跑 --check，且在 patch_doc 内断言 new 文本每行以 `"` 结尾或 `+ "` 开头。**
- 未拍榜余 467/919。本会话累计 b191-b214 廿四批 211 员次、勘 103 处。
  下批候选（b210_pick 顺延）：coord_offset_sub_9f64、coord_offset_add_9f30、slot_script_index_86df、
  hit 邻族、behave 族冷员、spawn 族冷员（以 b210_pick 顺位为准）。

## 2026-12-08 b215：未拍榜九员对拍（相机偏移钳位/配对推进门/坐标偏移减/PPU写递增/far跳板/清高位/CLC尾/间址对比对/槽配对匹配）
- 勘 1：clamp_camera_x_minus64——入口实证=JSR $DAEA 恰 1 站 phys$1da65（∈已证 x_off_plus64_vs_camera），
  旧 doc 无入口注；且 entryPhys 写作 $1DAE9，该字节实为邻员 copy_d2_to_2b 的 RTS 收尾（copy span 止
  $1DAE8，本员 span 边界收留，shell 标签 __idio_daea 自证知情）。**机层改挂超出本审计线权限，记终审项**。
- 全符 8（均补入口/字节实证）：pair_advance_gate_b697（JSR 恰 1 站 $A686∈slot_classifier_a5ee）；
  coord_offset_sub_9f64（JSR 恰 2 站 $09ED9/$09EE0，与 b213 互证）；ppu_write_bump_cf14（前驱=
  attr_col_emit_cee0 $1CF12-13 STA $19 落穿，$1CF30=RTS）；far_thunk_c00c（JSR 恰 1 站 phys$100b1∈
  slot_state_tick_806e；$C000 far 表 5 项全列：→$E2E6/$D652/$FC20/$FEFD/$FCB0）；clear_high_bits_8500、
  clc_rts_8556（均 $10xxx=RTS 字节确、无静态站）；cmp_pair_ind_y_8958（JSR 恰 2 站 $890E/$8930∈
  script_flag_dispatch_88f0，与 b212 互证）；slot_pair_match_8990（JSR 恰 2 站 $896A/$8986）。
- 未拍榜余 458/919。本会话累计 b191-b215 廿五批 220 员次、勘 104 处。
  下批候选（b210_pick 顺延）：clamp_camera_y_minus90、cc_pair_rts_a274、coord_offset_add_9f30、
  slot_script_index_86df 及 pick 顺位。

## 2026-12-08 b216：未拍榜九员对拍（相机Y钳位/成对RTS落点/xf配对ab/PPU批量写/槽X界门/记录早退尾/滚动记录尾续/槽停用重置/七槽出口）
- 勘 3：①slot_x_bounds_gate_8270 CC 目标 $82AA→$82A9（字节 90 33 确）；入口=BCC 恰 1 站 $826B∈
  player_stream_fetch。②slot_reset_deactivate_a026 扇入『约 40 站』低计，实 JSR 恰 110 站全在
  bank2（全 PRG 最大扇入点）。③scroll_record_tail_c213 四字节头序 lo/hi→hi/lo（$C246 先落 $2C=高）；
  余全合：入口双字节确（$C1F9 BEQ+$C210 JSR $FEC4 落穿）、JSR 集计 $C394×1/$C8AD×1/$FF2D×1/$C326×2、
  二段 $C2BA/$C2C2 表项、尾 STX $05BC 落穿 rts_lander_c325。
- 全符 6（补入口）：clamp_camera_y_minus90（JSR 恰 1 站 phys$1dab4∈y_off_plus90_vs_camera）；
  cc_pair_rts_a274（$A272 BEQ 未取落穿∈slot_sign_pack_a22d；$A276 有 bank3 phys$0c154 向量候选记观察）；
  xf_pair_ab（向量表 $9EE7-$9EEE 四表项 ab/ad/cd/cb 自证、rts_land_9ee6 表前收口、消费机制记观察项）；
  ppu_bulk_write（JSR 恰 3 站 $d857/5c/61∈ppu_bulk3_d851，全字节确）；record_abort_rts_e2e5（JMP 恰
  2 站 $E256/$E2A5，与 b213/b214 双闭合）；slot7_exit_rts_a318（BCS@$A313 唯一站∈slot7_loop_tail_a310，
  旧注『等』衍；bank5 两处 18 A3 向量候选记观察）。
- **工具事故**：patch_raw 幂等漏洞——old 为 new 前缀时脚本重跑重复追加（xf_pair 头注三度重复，已去重
  4→1）。纪律补：**重跑 patch 脚本前必须核 old⊄new，或直接查 grep -c 标记数**。漏闭合引号事故三现，
  chknew 两次拦截有效。
- 未拍榜余 449/919。本会话累计 b191-b216 廿六批 229 员次、勘 107 处。
  下批候选（b210_pick 顺延）：slot_match_advance_896a、slot_advance_flag_89a1、jmp_a0d7_a0cb、
  rts_a0ce、behave5_stage_dispatch_afef 及 pick 顺位。

## 2026-12-08 b217：未拍榜九员对拍（脚本消费尾/场景跳板/RTS汇合/setter网/vec5派发/匹配推进/旗标推进/xf配对ac/coord尾RTS）
- 勘 5：①ret_iny_sec_8314『独立 JSR 入口』幻影——实入口=已证 slot_hit_flags_82fe $8313 尾落穿。
  ②jmp_a0d7_a0cb『等值表 #$31+$A0C5 JMP』不合——唯一入口 BNE@$A078∈script_stream_loader_a073
  （$0422≠9 取支）；$A0B7 系 loader 配置表；bank7 两处 CB A0 向量候选记观察。③rts_a0ce『$A0D7 BNE』
  错位——实 BNE@$A0E6∈modegate + BCS@$A0EB∈walk 双站；#$21 缺省无据。④flip_setter_net_b23c 入口
  名单漏 $B235（六员站 8/6/8/6/4/2）。⑤behave5_stage_dispatch_afef 漏记 ORA #$80 STA $6C,X 消耗
  标记；$B033 子表 5 向量字节确；入口 EF AF 指针候选 phys$1285b/$12988 记观察。
- 全符 4（补入口/字节实证）：slot_match_advance_896a（BCC@$8965∈cmp_pair_ind_y_8958）；
  slot_advance_flag_89a1（唯一调用者 $896F）；xf_pair_ac（$9F30 站恰 2 与 b216 全闭合）；
  rts_tail_9f49（父员 9F30 正文首字节确、无分支必落穿）。
- patch_raw 幂等加固（old⊆new 前缀守卫），本批零工具事故。
- 未拍榜余 440/919。本会话累计 b191-b217 廿七批 238 员次、勘 112 处。
  下批候选（b210_pick 顺延）：scene_svc_rts_b914、rts_a0ce 邻族、behave 族冷员、spawn 族冷员
  （以 b210_pick 顺位为准）。

## 2026-12-08 b218：未拍榜九员对拍（HUD 暗段门四员/换态器/翻转双小体/倒计时到期/拷贝环尾/模式RTS汇）
- 勘 5：①-④bar_gate_t2b_y20/y40/y60/y80 全部漏记放行尾效应 INC $0485（同族已拍 y00/ya0 门同
  pattern——**回补列终审项**）；表项 7/8/9/10 表位 phys$a88f-$a896 确；y60 跨 bank 入口 $FCB9 补。
  ⑤state_transition_a370 入口 48→52 站；『b70 span 12 处』不可复现（区间实 14 站）；TBL 11 条目确。
- 全符 4：flip_toggle_b21a（外站 4/7，含 behave5 $B011）；slot_timer_expiry_8205（入口 $81C1∈
  player_slot_scheduler）；rts_fda1（$FD93 起环体对齐译码干净，旧注 da65 乱析系工具史）；
  scene_svc_rts_b914（JMP $B8FA 恰 1 站+环尽落穿，『各』注修）。
- 未拍榜余 431/919。本会话累计 b191-b218 廿八批 247 员次、勘 117 处。
  下批候选（b210_pick 顺延）：bar_gate_t2b_ya0、slot_pre_state0_8176 及 pick 顺位。

## 2026-12-08 b219：未拍榜九员对拍（ya0门/置位尾/槽预置态0/目标门跳板/ID区间测/y00门/NTSC空支RTS/bank4跳板/相机累加）
- 勘 2：①bar_gate_t2b_ya0 漏记 INC $0485（t2b 六门至此五门补记；**b218『y00 同 pattern』系误，
  y00 本含 INC，终审项回补销案**；表基 $A881 十二项确）。②slot_flag_settail_829b 入口张冠李戴：
  实 BCS@$8272∈slot_x_bounds_gate_8270 + JMP 恰 2 站 $836A/$8372∈stream_fetch 双尾员。
- 全符 7：slot_pre_state0_8176（跳表 JMP($0029)+表项 1 字节确）；target_gate_stub_8183（『$84BF 侧
  落点』注修留观察）；record_id_16_18_862a（3 站全∈已证分类员）；bar_gate_t2b_y00（复确）；
  rts_b2be（BEQ@$B2B6∈pair_diff_triplet_b272）；bank4_tramp_scrolltick_8000（7 站跨 bank 补）；
  camera_accum_scroll（20 站补、24 位修正字节确）。
- 漏引号事故四现 chknew 拦；前缀守卫防重有效。
- 未拍榜余 422/919。本会话累计 b191-b219 廿九批 256 员次、勘 119 处。
  下批候选（b210_pick 顺延）：copy_d2_to_2b、copy_d0_to_29 及 pick 顺位。

## 2026-12-08 b220：未拍榜九员对拍（copy对2员/距离清扫头/bank2跳板三员/bank4场景门跳板/coord尾RTS/配对累加清零）
- 勘 3（同型系统病·far 包装跨 bank 误归属）：bank2_tramp_stage_8000/a800_8006/sched_8003 三跳板旧注
  调用点把他 bank far 包装站算作本员。按 far_wrap_bank* 属主正名分隶：$FC2C→bank5#1（phys$14000
  JMP $8026）/$FC8C→bank4#1/$FC4C→本员；$FC3D→bank5 $8003（phys$14003 JMP $8196）/$FC5B→bank4#2/
  $FC7D→本员；$FC6E→bank4 $8006（phys$10006 JMP $BEC7）/$FC9B→本员。$BAA8/$A67C/$A39A/$A448 属主
  随运行时 bank 视图。→ 审前必查清单新增「far 包装跨 bank 误归属」。
- 全符 6：copy_d2_to_2b（JSR 2 站 $DAD4/$DB9F）；copy_d0_to_29（JSR 2 站 $DA87/$DB5F）；
  dist_sweep_init_a2a9（JSR 恰 1 站 $80A9∈slot_scan_8058）；bank4_tramp_scenegate_8003（入口补
  $FC5B，与 bank2#2 勘对分隶闭合）；rts_tail_9f63（父 $9F4A 三字段字节确，JSR 恰 2 站与 b216 闭合）；
  pair92_add_clear_8404（入口=BPL@$83F4∈pos_add_dispatch_83e2 唯一站）。
- 记账精化（不入账）：b219 bank4_tramp_scrolltick_8000 归属可精化为 $FC8C 单站。
- 未拍榜余 413/919。本会话累计 b191-b220 卅批 265 员次、勘 122 处。
  下批候选（b210_pick 顺延）：stream_ptr_reload_84cd、emit_d2_via_2b 及 pick 顺位。

## 2026-12-08 b221：未拍榜十员对拍（流指针重装/emit_d2/coord尾RTS/滚动归零/t23亮门ya0/倒计时门/左偏置/清扫体/旗标夹取/坐标派发）
- 勘 5：①stream_ptr_reload_84cd『JMPI 热入口落 $84CD』落点误——**新工具事实：$8317 JMPI 跳板分字节跳表
  低表 $832C(30B)/高表 $834A(30B)，idx0..$1D；idx0→$8368 已证互证**；表项 16=cb/84→落点冷孪生 $84CB，
  $84CD 无静态站/无词向量=正文内热点（携 A 动态入=观察项）。②scroll_reset_zero_f638 入口低计：静态 JSR
  恰 9 站（带外实 6：$F081/$F0C0/$F1EE/$F2CD/$F326/$FB20）。③bar_gate_t23_ya0 bit2→bit1（b179 六员漏网）。
  ④同员跳过路径漏记：≥$28 BCS@$AB3F 直达 INC $0485（共尾居 bar_emit_t23_ya0 span）；k=5 退化单界，
  b179『k=1..5 双界』对 k=5 不适用（y00/k=0 镜像）。⑤dist_sweep_body_a2af 触发方向不实：四减法一律
  仅无借位入 $A319；反向腿组1 DEC $2A、组2 无修正。
- 全符 6：emit_d2_via_2b（入口=BPL@$DACE∈y_off_minus50_vs_camera；bank7 $C000 窗**勿套 8K 窗 p2log**，
  分支扫描曾因此漏检——教训）；rts_tail_9f97；timer76c_gate_84a5（入口=JMPI 表项 14=a5/84）；
  pos_left_bias_83b3（JSR 恰 1 站 $832F）；slot_flag_clamp_82cc；pos_add_dispatch_83e2（JSR 恰 1 站
  $83A1@phys$183a1∈base_delta_gated_8374；bank5 同形 $143a1 分隶）。
- 未拍榜余 403/919。本会话累计 b191-b221 卅一批 275 员次、勘 127 处。
  下批候选（b210_pick 顺延）：emit_d0_via_29、spawn_record_init_8116、pos_add764_flag8_83a1、
  xf_pair_bd、cam_pair_dist_846f 及 pick 顺位。

## 2026-12-08 b222：未拍榜十员对拍（出生环/cam距测/滚动方向服务/vsync发射/游标倒计时/emit_d0/共享尾/JMPI桩idx05/xf配对bd/几何带）
- 勘 7（①-⑦，详见 commit bebd474）：spawn 门方向反（x≥4 写 $0720；$02≠0 跳 $8126-$813D 整段；x<3 必写
  $1E/$96 与 $02 无关）；cam_pair_dist 三勘（BEQ 落点 $8499 非 $8490、BCC 非 CS、"$80C0 跳表"实系
  slot_state_tick_806e 体内 JSR）；scroll_dir bit0/1 发射块死壳（LDY #$80+BNE 恒跳，仅 Y 预置副作用；真发射
  bit2/3→$F54E、bit4→$F56E；$F54D 尾归属 vsync 员）；vsync $FC 支死壳（bit4 置必发 $FF/#$80）；
  countdown"非法址从不执行"双误（BPL→$9FBE=RTS 常态；$9FA5 系 BNE→$9FB1 合法剥位）。
- **新工具事实（入账）**：①scroll_dir/vsync 之『LDY #$80 + BNE 恒跳』抢跳死壳 pattern——审此类门/发射块时
  先查前置抢跳；②$9EE7 词向量表四项=xf_pair ab/ac/bd/bc 全闭合（消费机制仍观察项）；③JMPI 分字节跳表
  （低 $832C/高 $834A）idx05=$83A1 二次互证。
- 全符 5：emit_d0_via_29（入口=BPL@$DA81∈x_off_minus64_vs_camera，b221 emit_d2 镜像闭合）；ret_iny_sec_8298
  （sta74c_iny_8295 落穿互合）；pos_add764_flag8_83a1；xf_pair_bd；sub_geom_band_b075（$B033 槽4 向量确）。
- 未拍榜余 393/919。本会话累计 b191-b222 卅二批 285 员次、勘 134 处。
  下批候选（b210_pick 顺延，以 pick 输出为准）。

## 2026-12-08 b223：未拍榜十员对拍（场景初始化链/命令流发射/coord尾RTS/VRAM槽写族2员/VBlank等待环/写梯尾/进位0尾/条件Δ号/配对减）
- 勘 4：scene_init 漏 $F0/$FEAC/$F1 三连+两死壳注；vram 写族两员各漏 LDA $2002 读状态一笔（**pattern：
  $2006 写对前必伴 $2002 读，审 PPU 写员先查**）；f56e 入口 5 站中 2 站居 b222 死壳动态仅 3；
  vsync_wait 候 2 次非 3 次（LDX #$02）。
- 全符 6：cmd_stream2_emit_a（向量候选 94 e8@phys$1e887 观察项）；rts_tail_9f7d；inc_y_carry_ok_83b1；
  ret_iny_clc_82a6；cond_offset_delta_sign（$1F bit0 极性镜像腿有效、$87F9 逐字节同；$EDBA 跨窗 far 站）；
  pair92_sub_83d4（入口 BPL@$83C4∈pos_sub_gated_83c1，$0369 号门镜像族）。
- 未拍榜余 383/919。本会话累计 b191-b223 卅三批 295 员次、勘 138 处。
  下批候选（b210_pick 顺延）。

## 2026-12-08 b224：未拍榜十员对拍（脚本移位/负位差/配对均值/型号门/xf配对/落点尾/到位门/生成派发/RTS尾/臂5速度）
- 勘 7：script_relocate_83b0 三勘（双 PLP 极性互换分路、($2F),1/2|5/6 依 Y 基、入口 JSR 恰 1 站 $80AB@phys$100ab
  ∈slot_state_tick_806e 非冷穿）；script_neg_delta_82ed『$80C3 跳表』实 JSR∈slot_state_tick_806e 三连；
  pair_dist_gate_b6ae 站/目标倒置＋『16位减』实单字节＋$045A≥4 支落邻员 pair_advance_gate_b697 CLC 尾 $B6AC
  （**pattern：BCS/BCC 落点可越 span 入邻员尾，审分支落点先查属主**）；sta74c_iny_8295 前驱仅 $8276 门
  （$8270 门落 $829B 致歧）；rts_tail_9fbe 入口=BPL@$9F9A 取支＋$9FBC 体尾落穿双路；spawn_dispatch_8026 三路尾
  JMP/写回漏记＋$0738 存/重取＋入口补第 2 JSR 站 $8473∈objptr7ff_spawnjsr_846e；pair_records_average_a2e5
  头注 X=($0453==3|2) 勘正为 ==2（==3 跳 INX 恒 X=0）、落穿具名 pair_store_slot_a36c。
- 全符 3：sub_ptype19_b05e；xf_pair_bc（$9F4A/$9F64 各恰 2 站互合）；motion_arm_vel_sub_d4e7。
- **新工具事实（入账）**：TBL-D446（bank7）系真间接跳表——$1D442=6C 2F 00 即 JMP($002F)，表项 phys$1D446 起
  66d4/7fd4/acd4/d9d4/e7d4/15d4/38d5…→$D466/$D47F/$D4AC/$D4D9/$D4E7/$D415/$D538…，$D4E7=项4。
- 未拍榜余 373/919。本会话累计 b191-b224 卅四批 305 员次、勘 145 处。
  下批候选（b210_pick 顺延）：pair_measure_setup_b54a（doc675 巨员，慎排）、stream_fetch_add754_836d、
  objptr_stream_load_8406、obj_anim_table_scan_8aac 及顺位。

## 2026-12-08 b225：未拍榜十员对拍（流累加桩/objptr装载/解锁存尾/优先级环/动画表扫/伙伴门表/冲突门/滚动初始化/状态26门/配对测距巨员）
- 勘 7：objptr_stream_load_8406 $07CF/$07CE 对应序倒置＋入口 JMPI idx13 新证；spawn_priority_scan_80c9
  $80EB 门两向倒置（≠→commit、==→$8167）＋严格大于续环＋入口三路；obj_anim_table_scan_8aac『静态无 JSR』
  不实（恰 3 站）；partner_gate_table_978a 头死装载 LDA #$10 漏记；pair_conflict_gate_b6cc Y 定侧=两槽
  bit7 异或制非单侧；boot_scroll_init_c020 八地址低计『六』＋入口补 bank6 站＋**新证 $C112 自比较死支
  （LDA x CMP x 同址自比较 BNE 恒不取——pattern：审『循环尾再验』块先查自比较）**；pair_measure_setup_b54a
  两站 ($29),X→($29),Y 寄存器误书。
- 全符 3：stream_fetch_add754_836d（idx01 确）；behav_latch_release_b116（BMI 两站具名）；state26_gate_876b。
- 未拍榜余 363/919。本会话累计 b191-b225 卅五批 315 员次、勘 152 处。
  下批候选（b210_pick 顺延）：slot_service_main_8a5d（doc595）及顺位。

## 2026-12-08 b226：未拍榜十员对拍（SEC桩/置位族2员/INY尾/臂7/相机accum/state15init/主服务态机/双人抓取/出生加载/JMP桩）
- 勘 4：slot_flag_set80『恒走跳入』两段不实（BCC 依入流 C——**pattern：AND/ORA/LDA 不改载位，SEC 后
  恒走仅 SEC-BCS 段**）；slot_service_main_8a5d 五处（+1 门条件极性反、$0432,x←ZP $00 非 #0、X≥2 直跳漏记、
  ≥$0A 支方向反、**$8B26 岛实为换态 $3E 子体——旧注『数据岛』系错位解码，勘巨员前先按 $20 70 A3=JSR $A370
  等已知子体字节对齐复核**）；grab_pair_service_9683 =1 支 CC/BCS 次序搅混＋($2b),9→($2b),0；
  state15_init_8d91 尾『未证 $A370』过时具名。
- 全符 6：sec_flag_stub_b4d0；inc_y_clc_rts_8292；motion_arm_sub_d538（TBL-D446 项6）；
  cam_target_accumulate_db62；spawn_record_load_80ac；slot_flag_set10_83d6（JMPI idx10）。
- 未拍榜余 353/919。本会话累计 b191-b226 卅六批 325 员次、勘 156 处。
  下批候选（b210_pick 顺延）：stream_tail_timer_9fb6 及顺位。
## 2026-12-08 b227：未拍榜十员对拍（流尾计时/在场掩蔽/目标门桩/出生出口/流进尾/槽预置态1/vec5-6夹位/分类环/模式选/模式位服务）
- 勘 6（详见 commit 9d61a6e）：stream_tail 入口低计（BPL@$9FA1 第二路）；presence_mask 头注在场/不在场方向反
  ＋$>01 门漏；target_gate 入口两支精化；pair_state5 头部门组合乱＋共享 $AEDF=4 腿漏；slot_classify_lo 三勘
  （CLC/SEC 向反、4..7 升环、双写 quirk）；mode_flag_service bit4 腿低计＋幂等门漏。
- **新工具事实（入账）**：TBL-12B49=真间接跳表 JMP($0029)，表项起 phys$12B4C 九项，vec5=vec6=$AE78；
  phys$362eb 字节对=CHR 误 hit。$85F9/$8648 具名复用 record_owner_gate_85f9/quad_params_load_8648。
- 全符 4：spawn_exit_restore_816c；stream_advance_tail_b139；slot_pre_state1_8164；pair_mode_select_98b6。
- 未拍榜余 343/919。本会话累计 b191-b227 卅七批 335 员次、勘 162 处。
  下批候选（b210_pick 顺延）：pose7scale_a_87bf（doc394）及顺位。
## 2026-12-08 b228：未拍榜十员对拍（姿态7装载A/型号门主表vec6/记录清零/相机限幅/flag20复位/臂3/wrap bank5/anim6计时/位减门/态40门）
- 勘 5（详见 amend 后 commit）：behave6 头 ORA#$80 STA $6C,x 自锁漏记；cam clamp 反值实存 $FD/$FF（头注错置
  $FC/$FE）；slot_flag20 直写非或置/清 bit1 非他窗/『静态无 JSR』不实（JSR 恰 1 站 $809A）；far_wrap 落穿非
  JMP 派发；pos_sub 非负腿插 pair92_sub_83d4 头非 RTS＋入口补 $8371∈base_delta_8352。
- **新工具事实（入账）**：主表 TBL-1297B（JMP($0029)，vec0..vec10 起 phys$1297E，vec6=$B0B5）与子表
  TBL-12B49 配套；TBL-$80CA idx→偏移公式复算（表基+$2·idx，idx18@80EE/idx26@80FE 双验）。
- 全符 5：pose7scale_a_87bf；spawn_record_clear_8179；motion_arm_diff_d4ac；anim6_timer_866b；
  timer40_state_gate_822d（与 $8207 逐位同构唯差门位）。
- 未拍榜余 333/919。本会话累计 b191-b228 卅八批 345 员次、勘 167 处。
  下批候选（b210_pick 顺延）：stream_pair_select_8f05、char_tile_convert_f6d5、pair_stage_loader_ab3a 及顺位。
## 2026-12-08 b229：未拍榜十员对拍（流对选择/ASCII转tile/配对装载/降序页填/anim9保持/态80门/臂8/属性补丁/分类高中）
- 勘 5：page4_fill 段数补数+指针高位递减整页填充语义；anim9 $A329 恰 5 站非 4；sprite_attr $03C8/$03E7
  地址错置（INC vs =#$60）；classify_hi/mid 穷尽 CLC 出漏记（入口皆字确∈slot_selector_a_845c）。
- 归因细化：TBL-12B49=pair_stage_loader_ab3a 体内 JMP($0029)。TBL-$80CA 表对三验 idx24@80FA/idx61@8144。
- 全符 5：stream_pair_select_8f05；char_tile_convert_f6d5；pair_stage_loader_ab3a；timer80_state_gate_8207；
  motion_arm_swap_diff_d555。
- 未拍榜余 323/919。本会话累计 b191-b229 卅九批 355 员次、勘 172 处。
  下批候选（b210_pick 顺延）：dual_slot_emit_stage $adc6 及顺位（巨员慎排）。
## 2026-12-08 b230：未拍榜十员对拍（双槽emit/配对扫描巨员/分类any/态69/视口差/前进记录/差值槽扫/选择链/BCD加/倒计时）
- 勘 3：slot_selector_a_845c 两支负腿搅混（#$2D 非表输出；查表腿唯变体2）＋入口 BNE@$18437 字确；
  classify_any 穷尽 CLC 漏记（家族 pattern 第三例）；cam_advance_record $C18C 系 BNE 非 BCC＋CC 腿向反
  （CC→−8 负向）。
- 全符 7：dual_slot_emit_stage；pair_slot_scan_b38f（doc400 巨员全合，$B400 D0 00 零长度 BNE quirk）；
  state69_arm_9a02（idx105@819C）；cam_entity_screen_delta_db3a；cam_delta_slot_scan_dbb5；
  bcd_digit_add_be5e；sub_countdown_b042。
- 未拍榜余 313/919。本会话累计 b191-b230 四十批 365 员次、勘 175 处。
  下批候选（b210_pick 顺延）：behave_timer_dispatch_aa18 及顺位。
## 2026-12-08 b231：未拍榜十员对拍（配对门探针/距离仲裁/VRAM画笔/状态切换机/计时派发/子流字调用/冷却再装填/取流门/flagbit7拷贝/判定盒）
- 勘 4（详见 commit 78f1f05）：obj_pair_probe_a41c 三分支搅混（==0 腿验 $0460,x、==1 腿验 $004A,y、>1 径入
  计数腿；LDY $0456,x 死装载照录）；obj_dist_arbitrate_8a2d『静态无 JSR』不实（恰 1 站 JSR@$823B∈
  script_cmd_8236）＋$869F/$871F 早已具名；vram_string_paint_f69b 头 JSR e798 漏记＋入口恰 6 站＋$2002 伴读合；
  script_state_switch_8318 #1→$8382 非 $837E＋$D1<2 腿 BCC→$839F 共腿＋入口双分支 BMI@$10306/BCC@$10315。
- 全符 6：behave_timer_dispatch_aa18（$AA2F 五向量字确、JMPI@phys$12A2C 体内）；substream_word_call_b10f；
  cooldown_reload_b506（入口 JSR@$A6A7 字确）；stream_fetch_bcc_gate_839d（$832C 项4=9d）；
  copy794_74c_flagbit7_83cd；box_contains_97eb（中段落腿精化、入口恰 4 站字确）。
- 未拍榜余 303/919。本会话累计 b191-b231 四一批 375 员次、勘 179 处。
  下批候选（b210_pick 顺延）：behave8_flip_rearm_b13c（doc387 巨员，慎排）、sub_clear_b03d 及顺位。
## 2026-12-08 b232：未拍榜十员对拍（翻转再武装/子表槽0/命中清CC/成对距离/行走反向/姿态7B/玩家偏移表/APU静默/记录跳步/击倒19）
- 勘 6（详见 commit 89c8602）：behave8_flip_rearm 头 ORA#$80 STA $6C,x 自锁漏记（b228 behave6 pattern）；
  sub_clear_b03d 入口低计 2 站（BEQ@$B078/BCS@$B07F∈sub_geom_band_b075）；hit_flag_clear_cc『唯一静态站』
  不实（BPL@$988F，属主未归）；pair_dist_gate JSR $8715 触发条件误书（差负 C=0 才 JSR，非相等门槛后）；
  anim_walk_back $b6,x 借位腿＋$0316=0 漏记；pose7scale_b $55=#$04 换位未记＋守卫 BMI@$8805 跳尾腿漏。
- 全符 4：player_offset_tbl_add_945f（TBL-9487 字确）；spawn_audio_halt_8167（5 站字确）；
  spawn_record_skip_810e；knockback_state19_8e4c（idx56 字确）。
- **新工具事实（入账）**：①分支扫描必须按 bank 映射 log（bank4/5/6 log=phys−base+$8000，bank7 log=phys−$10000），
  跨 bank 窗口直接比 phys 会全盘漏报/错报（本批首扫已翻车重做）。②$988F（bank6）区无 idiom 属主但含真实
  分支指令——审入口时遇『无 JSR/JMP 静态站』结论前先跑分支扫描，勿只信 xrefs（第三次验证）。
- 未拍榜余 293/919。本会话累计 b191-b232 四二批 385 员次、勘 185 处。
  下批候选（b210_pick 顺延）：见 pick 输出顺位。
## 2026-12-08 b233：未拍榜十员对拍（窗口态3B/配对行为init/HP钳位/臂4/臂9/姿态8接力/翻转服务/条件换态/姿态7接力/子表vec0巨员）
- 勘 6（详见 commit 3d51b39）：window_state3b 表索引 $0435+写位 LDX$3B 失书；pair_behav_init $B241 返回 Z
  依赖三路（Z=1 双调）搅混成二分；flip_svc_b1f2 两 legs 搅混＋正腿 $B254 误书 $B235＋入口 BPL@$B1EA/
  BCC@$B1B8；cond_state_pick_af63 值选 2/4 误书 +2/+1＋INC 方向反；anim7_relay18 不清零 $55（relay 语义）
  『余同 anim7_timer』失准；pair_state0_ab5e $B260 具名 neg16_29_b260＋vec0 表项字确，体全合。
- 全符 4：hp_sub_immediate_aec0；motion_arm_set_anchor_d4d9；motion_arm_set_b_rts_d578；anim8_relay18_871d。
- **新工具事实（入账，修正台账）**：TBL-D446 臂号=**distinct 目标首现序**（66/7f/ac/d9/e7/15/38/55/78/84 =
  arm1..10，重复槽共享臂号），**不是** item+1！向量 phys：d4d9=item3/$1D44C、38d5=item6..8、55d5=item9/10、
  78d5=item11/12、84d5=item13..15。旧账 b229『item 7=55 d5』系 item 数错置（臂8 本身正确）。
  另：b232 分支扫描 bank 映射教训沿用（本批 flip_svc/cond_pick 入口皆分支站，xrefs 空≠无静态入口）。
- 未拍榜余 283/919。本会话累计 b191-b233 四三批 395 员次、勘 191 处。
  下批候选（b210_pick 顺延）：见 pick 输出顺位。
## 2026-12-08 b234：未拍榜十员对拍（类别修正/型号行为流/配对定时器门/高位剥带/半X成Y/右偏置/姿态7·8计时/朝向存位/姿态负窗）
- 勘 4（详见 commit 79e55f2）：behav_typestream_load_b126『$B942 第二读者 $82C5』不实——PRG 全域扫 abs
  操作数 42 b9 仅 2 中、唯一代码读者即 $B126 本身，$82C5 字节对系向量表数据项（值=$B942）；
  timer_pair_gate_b83c $B894 非负腿 $4c,x|=#$01 后 BNE→$B8A5（ORA#1 恒取）漏记；stream_strip_high_9fb1
  入口支别误 BPL——实 BNE@$9FA5（属主 slot_stream_countdown_9f98，两处 BPL 目标 $9FBE/$9FB6）；
  x_half_to_y_dc3e 头注双入口低计，实三入口 BNE@$DC36/BCC@$DC3A/落穿@$DC3C。
- 全符 6：class_adjust_sub_b653（phys$13633=20 53 b6+属主 span 字确）；pos_right_bias_83a5（入口补记
  JSR 恰 1 站 $830C∈slot_pair_fix_830c）；anim7_timer_86b2（idx20 表对 b2 86@phys$80F2）；
  anim8_timer_86d7（idx21 表对 d7 86@phys$80F4）；facing_store_pos_b0ab；state_pos_neg_branch_af2b。
- **新工具事实（入账）**：①『第二读者/唯一读者』类断言用**小端操作数字节对全 PRG 扫描**复核
  （lda/sta 等 abs 系均含 lo/hi 相邻两字节），命中处再 disph 辨代码/数据——本批 b126 即此法打脸旧注。
  ②xrefs b83c 单站即入口的『首指令字确』法沿用（读 phys 前 3 字节 20 3c b8）。
- 未拍榜余 273/919。本会话累计 b191-b234 四四批 405 员次、勘 195 处。
  下批候选（b210_pick 顺延）：spawn_gate_trampoline_8000、script_state_gate_8279、bcd6_add_packed_bdfb 及顺位。
## 2026-12-08 b235：未拍榜十员对拍（生成跳表首项/脚本状态门链/BCD六位加/姿态7BF门/16位取补/配对清除/计时阶段1/嵌套派发/attract门/四元装载）
- 勘 6（详见 commit 0014dce）：script_state_gate_8279 三处搅混（==0 腿值错位/==1 方向反/xor 位归属）；
  bcd6 槽主体 X 非 Y+压缩字节 (X>>1) 低/高半非 2Y/2Y+1 双字节+哨兵 &F0 门漏且序反；
  pair_clear_aee9 非负腿实落 pair_state5_ae78 共享尾清 C,x（非 /bin/bash311）；timer_stage1 『未证』
  过时（flip_setter_net_b23c 已证）+AB04 回跳站属主字确=timer_stage4_aafa；nested_dispatch_b08a
  adv=#$02 常量（($29),1 系 C006 入参——『adv 误书』pattern 第二例）；attract_gate_ee07 入站 phys
  $09908→$19908  digit 错位（字节对全扫唯 19908/172ea 两站）。
- 全符 4：spawn_gate_trampoline_8000；negate16_fc_fd_dba3；pose7_bfstate_889d（idx30@phys$8106）；
  quad_params_load_8648（入口补记 4 站∈classify 三员）。
- **新工具事实（入账）**：『X/Y 槽主体』『adv 来源』两处连续两批成错（b233 hp adv=#$02、b235
  nested 同款+bcd6 槽主体）——凡 doc 出现寄存器主体/adv 措辞，必回 body 逐条对 TXA/TAY/LDA# 序。
- 未拍榜余 263/919。本会话累计 b191-b235 四五批 415 员次、勘 201 处。
  下批候选（b210_pick 顺延）：record_id_12_863b、behave7_loader_flip_b0fe 及顺位。
## 2026-12-08 b236：未拍榜十员对拍（记录ID测/行为7装载/脚本换位差/BCD记录锁存/计时阶段2/flag置JSR/子流表调用/类型检查/向量空操作/配对写槽）
- 勘 5（详见 commit 28b35b7）：script_swap_delta 16 位差高字节借位腿漏（BCC 判据系 16 位借位）；
  bcd_record_latch『≥回写』失准（全等不刷新，严格大于才记）+入口支别虚多（唯 BEQ@$BE1A+落穿）；
  timer_stage2『$B83C 未证』过时（b234 已证 timer_pair_gate_b83c——『未证』过时 pattern 第三例）；
  script_flagset_jsr_830a 入口『$82ED 落穿』误（实 BPL@$8307 直入，$82ED 系 script_neg_delta_82ed 自家入口）；
  pair_store_slot_a36c 三处（$A395=TYA BNE 二槽支非模式3支／$0453==3→BEQ→pair_store_both_a3b2 漏记／源『$29』误书）。
- 全符 5：record_id_12_863b（入口补记∈slot_classify_any_8564）；behave7_loader_flip_b0fe（主表 vec7 字确）；
  substream_call_by_table_afc2（18B 双表、栈平衡）；slot_type_check_8435（落穿入口补记）；
  hitvec_noop_ae9d（attr 向量表基 $AE79 项 0=9d ae 字确）。
- **新工具事实（入账）**：attr_vector_jmpi($AE66) 向量表基=phys$0AE79（($29),0×2 索引，18 项）；
  子表 18B×2 @$aff5/$b007 先例照 TBL-9383 不立行。
- 未拍榜余 253/919。本会话累计 b191-b236 四六批 425 员次、勘 206 处。
  下批候选（b210_pick 顺延）：见 pick 输出顺位。
## 2026-12-08 b237：未拍榜十员对拍（符号位移JMPI桩/零窗选位/对索引推进/配对修正/取流置位尾/伙伴flag门/玩家位子流/态1B中继/pump三连/调色板清零）
- 勘 4：state_zero_window_aeeb 选位 2/3 值误+入口 BPL@$AEDE 地址错位；state1b_relay_flip_8ed8
  $A370『未证』过时（state_transition_a370 已证，pattern 第四例）；pump_park3_f5bc 静态点低计
  （实 11 站=6 直+5 经 $F5DC，漏 $EFB5/$F10C/$F2DB/$F35D）；ppu_palette_fill_e214 尾四写 $2006
  重复 quirk 低记。
- 全符 6：pos_delta_signed_8379（idx03+BCS 恒取 quirk）；x2_pair_advance_dbe3；slot_pair_fix_830c；
  stream_fetch_settail_8368（idx00=68）；sub_pflag_c0_b051；player_pos_substream。
- 未拍榜余 243/919。本会话累计 b191-b237 四七批 435 员次、勘 210 处。
  下批候选（b210_pick 顺延）：见 pick 输出顺位。

## 2026-12-08 b238：未拍榜十员对拍（勘 5/全符 5；未拍榜余 233/919）
- 勘 5：state4_bit5_gate_8187（JMPI 槽 $80a9→$80AA 错位 1 字节，87 81@phys$180AA；
  BEQ@$8196 后向跳中段 $818D 属实）；state35_classifier_8199（同款 $80ab→$80AC，99 81）；
  bcd_slot_score_b072 两处（X=$12×6 非×10；A=($29),#$01 间址非 ($29),X+1）；
  slot_dir_from_shadow_a03e（STY 整字节覆写 $63,x，非『保低 7 位』）；
  screen_init_b_f093（『3×』低计→32 轮×3 对=96 对；LDA#$30 死腿/LDA#$80 BEQ 恒不取 quirk 补记）。
- 全符 5：timer_flipcheck_aa9a；restore_tail_c8fb；timer774_gate_84b8；
  state28_partnerlock_9321（idx78=21 93@phys$8166 补记）；state60_65_countdown_9933（idx96-101 六槽 33 99 补记）。
- 另：attract_gate_ee07『零落穿 $EE11』补正 BEQ@$EE0C（不计勘数）。
- 新教训：JMPI/JMP 桩槽地址必须偶址且按 phys 窗映射取向量；兄弟分支后向跳要先跨 bank 全区间扫再下结论。
- 未拍榜余 233/919。下批候选（b210_pick 顺延）：stream_fetch_7ac_8479、prop_anchor_setup_bec7（巨员 doc764 慎排）、
  player_slot_gate_clamp_a060、stage3_alt_aadc。

## 2026-12-08 b239：未拍榜十员对拍（勘 4/全符 6；未拍榜余 223/919）
- 勘 4：stage3_alt_aadc（LDA#$80 后 BNE@$AAEF 恒取 quirk 漏记）；player_slot_gate_read_a056
  （JSR×17 误计→16，$834A JMPI 表槽假阳性，PRG 全库扫 20 56 A0 共 17 站字确；头注同步修）；
  stream_fetch_7a4_relay_83bb（『$827F-$8292 未证』过时，$8283-$8286=typepos_jsr_stub_8283）；
  script_cmd_dispatch_8f18（低表 0-$1C→0-$1D 共 30 对，op1C/1D 与高表 $80/$81 同槽；$1E→$00A2 首出表；
  伪返回 $8F/$6B RTS+1→$8F6C 印证）。
- 全符 6：stream_fetch_7ac_8479；player_slot_gate_clamp_a060；recordbuf_drain_f480；
  script_clear_ctr_8399；ppu_display_off_feb8（25 站）；timer_stage3_aabf。
- 新教训：JMP 落点族旧注要按当前已证表重验覆盖；表槽/JSR 假阳性用全库字节扫复核计数。
- 未拍榜余 223/919。下批候选（b210_pick 顺延）：pose7_refresh2_88ff、timer_stage4_aafa 等，见 pick 顺位。

## 2026-12-08 b240：未拍榜十员对拍（勘 5/全符 5；未拍榜余 213/919）
- 勘 5：state12_relay_8d0e（『未证 $A370』过时，pattern 第六例）；slot_param_call_a338（『未证 $BDFB』
  过时=bcd6_add_packed_bdfb，第七例）；window_state35_8253（槽 $80af/$80b3 奇址错位→实 $80B0/$80B4，
  向量 53 82@phys$180B0/$180B4，b238 同款第三例）；objptr_wide8_set04_848e（X×8→实 ×4+1，ASL×2）；
  slot_init_tail_b_cold_83de 两处（$83E4-$83E7 span 内 JSR $9E38 已证+RTS 漏记；BMI 落点 $83AF 非 $83AD，
  漏 BCS@$83D2/BNE@$83D7 界内跳入）。
- 全符 5：pose7_refresh2_88ff（idx31=ff 88@phys$8108）；timer_stage4_aafa；typepos_mask_81df；
  state66_relay_9970（idx102=70 99@phys$8196，$C006=far_jump_bank5_c006）；state_byte_immediate_afb5。
- 新教训：跳表向量必须按 bank6 窗 phys$180A4+ 读（bank0 窗 $80A4 同址是代码）；TBL-$80CA idx 系十进制、
  表向量在 bank0 窗 $80CA+2·idx 两视图勿混。
- 未拍榜余 213/919。下批候选：prop_anchor_setup_bec7（巨员 doc764，单独批或末排）等，见 pick 顺位。

## 2026-12-08 b241：未拍榜十员对拍（勘 4/全符 6；未拍榜余 203/919）
- 勘 4：state4_bit2_gate_8192（槽 $80ad→$80AE 奇址错位，第四例）；slot_init_tail_b_83ad（漏 JSR $A056
  一步；『$839D(bank5) 落穿』不成立→补 TBL-$80CA idx8 表对 AD 83@phys$80DA）；slot_timer_clear_8397
  （『落穿 $83AD』机理误——RTS 阻断，932 次观测改述为派发器续流）；cmd_record9_load_904e（入口 2→4 站）。
- 全符 6：state_neg_or_guard_aeda；state70_snd_9a31；rts_tail_a289；pose7_timer_b_896c；
  dist60_clear_a319；record_pump_8x_f5a9。
- 新教训：『落穿』类旧注须验证紧邻尾指令——尾 RTS 即物理阻断落穿，续流观测另有入口（查 TBL/JMPI 表对）；
  TBL-$80CA idx 十进制槽位 = (addr−$80CA)/2，bank0 窗读向量。
- 未拍榜余 203/919。下批候选：pair_state3_adcd（doc391 巨员慎排）、prop_anchor_setup_bec7（doc764）等。

## 2026-12-08 b242：未拍榜十员对拍（勘 3/全符 7；未拍榜余 194/919）
- 勘 3：cmd_pack_spawn_8fa9（『零则装载』支向倒置，零→直落尾；$92F7/$FEFD 具名）；
  sprite_merge_a580（(低7位+1)×16，漏 INY）；timer_stage0_aa39（BEQ@$AA45 恒取 quirk 漏记，第二例）。
- 全符 7：cmd_input_wait_8fdf；state1c1d_sel_8f51（idx62 字确）；facing_store_neg_b0be；
  behave3_partner_hold_af3a；facing_xor_state_af97；pair_relay_tail_b478（141B 逐段合）。
- 新教训：『零则/非零则』类支向注记必须按 BEQ/BNE 落点核对；×16 类乘移位注意前后 INX/INY 补偿步。
- 未拍榜余 194/919。下批候选：pair_state3_adcd(391)/pairrespawn_9004(696) 巨员与 prop_anchor_setup_bec7(764)
  已近尽，剩小员可照常十员一批。

## 2026-12-08 b243：未拍榜九员对拍（勘 1/全符 8；未拍榜余 185/919）
- 勘 1：state72_table_9a9e（TBL-9AD5/9AE1 容量 12B/7B 互换；idx108=9E 9A@phys$81A2 补记）。
- 全符 8：state06_watch_9247（idx75）；state23_callpair_91c4（idx72、$A359 具名）；anim5_latch_8693（idx19）；
  ppu_display_on_feac（9 站）；spawn_record_commit_80f6（$80F1 比较环字确）；far_wrap_bank4_8006_x；
  calibrated_wait_fe7b；record_hdr_preset_f680（5 站恰）。
- 注：本批九员（第十候选名不存在的旧引用弃）；TBL idx 十进制槽位公式 (addr−$80CA)/2 再验四例。
- 未拍榜余 185/919。巨员剩 pair_state3_adcd(391)/pairrespawn_9004(696)/prop_anchor_setup_bec7(764)。

## 2026-12-08 b244：未拍榜十员对拍（勘 5/全符 5；未拍榜余 175/919）
- 勘 5：state4c_crawl_90c1（『JSR 未证 $A370』过时=state_transition_a370，pattern 第八例）；
  state16_relay_flip_8dc2（同款『未证 $A370』过时）；state71_snd_9a7d（『JMP $9FBF』实经由共享尾
  $9A57 二段跳 A=#$33+JMP $9FBF）；cmd_stage_reset_9086（$0498=4→#$40；($2B),$0A→($2B),Y·Y=#$0A；
  $9450/$904E/$FEFD 具名；入口表对 86 90@phys$18F6F bank6 窗字确）；pose7scale_c_8838（漏 $c7=#$07/
  $4a,x|=$C0/$032d=#$C0 三写与 $A22B/$A056/$A03E 三 JSR）。
- 全符 5：pair_deactivate_ae6f；stage_param_snapshot_956f；slot_diff_bump_a359；
  stream_fetch_pair739_83fc（冷槽静态零站）；jmp_state12_8ed5（$80AD→$80AE 偶址更正注记）。
- 新教训：跨 bank 逻辑址 phys=log+bank·$4000（bank4 log$AD90→phys$12D90，勿拼 $12AD90）；
  TBL-8F6D 等 bank6 窗表必须 phys$1xxxx 读，按 log 直读会读到 bank0 假字节。
- 未拍榜余 175/919。巨员剩 pair_state3_adcd(391)/pairrespawn_9004(696)/prop_anchor_setup_bec7(764)/
  pair_state2_acf2(349)。下批顺位：pair_midpoint_merge_9658、motion_arm_set_ba_d584 等。

## 2026-12-08 b245：未拍榜十员对拍（勘 3/全符 7；未拍榜余 163/919）
- 勘 3：slot_init_tail_a_8343（漏 JSR $A056，b241 兄弟同款第二例）；state1a_relay_snd_8e6d
  （『未证 $A370』过时，pattern 第九例）；noop_rts_8195（『表直 JSR』机理存疑：静态 JSR/表对/JMP($00AD)
  三扫皆零站，候选 $07F0 RAM 向量，待 predprobe）。
- 全符 7：pair_midpoint_merge_9658；motion_arm_set_ba_d584；slot_rec_copy_pair_a34c（12 站恰）；
  slot_service_tail_a_8366；slot_dir_flip_a04c；zp_dc_clear_f675；screen_init_a_f04e；
  e8_mask_helpers_f027；cam_delta_build_8425。
- 新教训：RAM 手写向量（$07F0 族）可造成静态零调用点的热点例程，doc『表直 JSR』类机理注记须以
  静态字节扫+predprobe 双证，不可只凭观测计数立。
- 未拍榜余 163/919。巨员剩 4（bec7/adcd/9004/acf2）。下批顺位见 pick：init_svc_8800、state1f_relay_90aa 等。

## 2026-12-08 b246：未拍榜十员对拍（勘 3/全符 7；未拍榜余 153/919）
- 勘 3：state1f_relay_90aa（『未证 $A370』过时，pattern 第十例）；cmd_flag_reset_8fcc（入口低验：
  $8FC8=JSR $FEFD，静态恰 1 站）；pose7_timer_c_89a6（漏 $c7=#$07/$4a|=$C0 两写+$A22B/$A056 两 JSR）。
- 全符 7：dead_slot_mark_9588；stage_param_ptr_calc_955a；pair_relay_alt_b44c；zp3e42_clear_9450；
  state74_snd_9b12；state_write_table_81ca；init_svc_8800（JSR 8800 全库扫恰 2 站 $19513/$1EE7E）。
- 新教训：pose7 变体族（87bf/8838/8932/896c/89a6）doc 简写『余同』易漏写共享写序列，审员须逐写展开对照。
- 未拍榜余 153/919。巨员剩 4。下批顺位见 pick。

## 2026-12-08 b247：未拍榜十员对拍（勘 2/全符 8；未拍榜余 143/919）
- 勘 2：state17_relay_8e14（『未证 $A370』过时，pattern 第十一例）；timer_flip_toggle_aab5
  （入口双径误注：$AAA9 实为 NOP——线性反汇编从数据段起跑必错位，界内跳入须从指令边界解码后判定；
  唯一跳入=$AAA4 BNE）。
- 全符 8：rec_eq4_88c9；pair_tramp_ad90；slot_reset_motion_8a51；state24_tailjmp_91fa；
  pair_relay_b432（JSR 全库扫恰 1 站，BNE 条件径+RTS 落穿 loader_ab3a）；ppu_mask_set_08；
  screen_init_boot_f662；bank4_tramp_bec7_8006。
- 新教训：判定『界内跳入』必须从已知指令边界 disph，从 span 外随意地址线性解码会把操作码读成
  指令（$AAA9 NOP 误读 BPL 之源）；JSR 尾→被调 RTS 回 JSR+3 亦可构成『落穿』入口（ab3a 先例复核）。
- 未拍榜余 143/919。巨员剩 4。下批顺位见 pick。

## 2026-12-08 b248：未拍榜十一员对拍（勘 1/全符 10；未拍榜余 132/919）
- 勘 1：ppu_mask_set_18（span 还含三未注死变体 $FCF3/$FCFA/$FD00，$FD0B BNE 恒取阻断；入口恰 2 站）。
- 全符 10：state73_snd_9aed；state5a_relay_9823；state5c_relay_9878；slot_deactivate_8417；
  zp4042_neg_scan_9400；cmd_full_spawn_914b；script_clear_ctr_gated_839f（BNE 恒取阻断落穿）；
  countdown_tick_8422；pose7scale_d_886d；attract_stream_init_f2e9（bit4→bit6/$40 按字节勘正）。
- 新教训：doc 尾缀为裸 `"`（非 `",`）时旧 patch_doc 字符串拼接会复制全文造成 `""use strict"` 损坏
  ——必须行级替换 + node --check 预验证（/tmp/v60/b248_line.py：按 `const <name> = {` 定位、
  幂等哨、临时文件过 check 才落盘）。本会话曾因此误判 statesvc 整模块重复入账，HEAD 实净。
- 另：sabotage 线已落库 mos6502 单一真源搬迁（f93b3f8，dd 侧为符号链接）与仓级卫生（b42d6a1）；
  dd 五闸门在搬迁后复跑全绿、cyc 哨兵逐位合，无交叉影响。
- 未拍榜余 132/919。巨员剩 4（bec7/adcd/9004/acf2）。下批顺位见 pick。

## 2026-12-08 b249：未拍榜十员对拍（勘 4/全符 6；未拍榜余 122/919）
- 勘 4：ppu_mask_set_10（尾 BNE 恒取非 JMP；JSR 恰 1 站 $EF96；并勘正 b248——$FCFA 非死变体，死结论仅 $FCF3/$FD00）；
  slot_service_tail_c_840e（『$8317 跳表目标』不实，静态唯一入口 BMI@$83ED；b248 记录 RTS@$8416 笔误实为 $8417）；
  facing_delta_pair_b0c9（无借位→$C0、借位保持 $40，旧注读反）；pair_timer_aefd（漏 $B23C 归零→再 JSR $B230 条件径）。
- 全符 6：cmd_rts_90bc；state5b_countdown_985d；state_if_negative_b0ee；state7c_countdown_9d0d；
  state7d_init_9d2b；facing_bump_80_b0ff。
- 新教训：①分支落点扫描前必须核对扫描地址在指令边界上（$83ED BMI 真、$83EC 一线之隔即幻影）；
  ②全符员 doc 也必须落 bNNN 全符尾注，否则 pick 不减员（本轮首跑只减 4 之因）；
  ③far-jump 跳板 JSR $C006 族属跳转型不构成落穿入口（far_jump_bank5_c006 注记可引）。
- 未拍榜余 122/919。巨员剩 4（bec7/adcd/9004/acf2）。下批顺位见 pick。

## 2026-12-08 b250：未拍榜十员对拍（勘 5/全符 5；未拍榜余 112/919）
- 勘 5：state5f_partner_98f3（#$80→实#$40 且 $0063 条件极性反，双处）；pair_dist_gate_ad93（#$40 条件与 d≥4 混淆）；
  attract_screenb_ee11（入口实为 BEQ@$1EE0C 恰 1 站，非落穿/表项）；cmd_boot_chain_90bd（漏 LDX #$00）；
  state75_relay_9b2f（span 内 $9B58-$9B62 数据段未注）。
- 全符 5：cmd_snd_ind_924c(idx22)；cmd_snd08_91e0；cmd_flaga5_40_92c0(idx27)；state7a_7e_clear_9db5；cmd_count_load_90c9。
- 新教训：『$X=#val；负则改#val2』类注记须核对 BMI/BPL 落点方向与默认值字节（98f3 双错源于一句并写未展开）；
  恒取分支阻断后的向前 BEQ 是常见入口形态，『落穿』字样必须先验前令是否真落（b247 NOP 案同款第二例）。
- 未拍榜余 112/919。巨员剩 4（bec7/adcd/9004/acf2）。下批顺位见 pick。

## 2026-12-08 b251：未拍榜十员对拍（勘 1/全符 9；未拍榜余 102/919）
- 勘 1：mode_gate_alt_8535——派发区间误注（旧注 [7,$12) 实直通 $8556；本员实接 [$12,$17)，界入=BCC@$851F
  全库恰 1 站）；体首 CMP $0379 BEQ→$8556 早退漏记。
- 全符 9：cmd_flag5f_3_91e6(idx16)；motion_arm_two_offsets_d515；slot_state_fix_8544；slot_state_remap_8061；
  pos_bump2_sec_8460；stream_fetch_7a0_83c6；slot_flag3_set08_83e8；slot_flag3_clr08_83f2；objptr7ff_spawnjsr_846e。
- 新教训：派发器区间注记必须逐 CMP/BCC 段落核对边界（[a,b) 开闭方向）；SEC SBC #M 是 A−M 而非 A−M−1
  （SBC 减 M+NOT(C)，C 置 1 时无多减——自查勿引入此类假勘）。
- 未拍榜余 102/919。巨员剩 4（bec7/adcd/9004/acf2）。下批顺位见 pick。

## 2026-12-08 b252：未拍榜八员对拍（勘 4/全符 4；未拍榜余 94/919）
- 勘 4：state80_pair_net_a868（$B23C/$B230 支向倒置第三例+槽位 vec1/3/4 误）；pair_measure_behav_a886
  （Y 极性反+vec2 误实为 idx3/4 重复槽）；state80_pair_net_alt_a8e0（BMI 直达非 JMP+槽 idx2）；
  class_gate_set45_a8fb（BMI 直达非 JMP）。
- 全符 4：apuirqack_setbit6_8480；engage_gate_probe_a85f；behav_jmpi_dispatch_a83e（$A851 七项跳表逐字节合，
  该注记为 TB851 槽位真源）；state_clear_a926。
- 新教训：同族成员注跳表槽位必须以跳表字节为准（a83e 的 vec 序与成员注记互相矛盾，字节判给 a83e）；
  BMI 直达 vs BMI→JMP 二跳要分开写，state_clear 侧『bmi 汇』注记可作交叉判据。
- 未拍榜余 94/919。巨员剩 4（bec7/adcd/9004/acf2），大件 pair_state1_ac0a(430)/pair_class_tail_a7a7(436)
  留在榜首。下批顺位见 pick。

## 2026-12-08 b253：未拍榜八员对拍（勘 4/全符 4；未拍榜余 86/919）
- 勘 4：slot_param_ptr_load_9759（BCS 回写 CC 矛盾实 CS+Y=2A 笔误）；anim_init2_8418（漏 guard/$A026/$A056）；
  stream_relocate_nested_b019（推进系临时非就地，PHA/PLA 复原）；hp_sub_from_stream_ae9e（max 漏旧值项、adv 步误标 $11）。
- 全符 4：grab_target_set_974a；hit_flag_set_cs_9851；nested_dispatch_offset_b096；pad_stable_dead_fda2。
- 新教训：计算派发族 adv 步的 Y 来源要逐条看（LDY#1 常量 vs $11+1 索引两种都有，勿互抄）；
  PHA/PLA 括起的指针推进是临时窗口，注『就地』前先看有无 PLA 复原。
- 未拍榜余 86/919。巨员剩 4（bec7/adcd/9004/acf2）；大件 pair_state1_ac0a(430)/pair_class_tail_a7a7(436)/
  grab_attempt_9770(389) 留榜首待专项。下批顺位见 pick。

## 2026-12-08 b254：未拍榜十员对拍（勘 3/全符 7；未拍榜余 76/919）
- 勘 3：ppu_addr_prime（写 $2005 滚动口非 $2006 地址口，且零静态入口=死变体）；vram_pair_write_f3b3
  （X=2X 源写误）；scroll_park_test_cf8c（装现场 d1=#0 vs run #4 差异漏记+落穿字样误）。
- 全符 7：pad_stable2_dead_fdb8；ppu_mask_clr_f8；scroll_reset_zero_alt_f64d；scenestream_dispatch_a0c5；
  dual_flag_flip_f39b；scroll_park_run_cf3c；scroll_park_clear_cf83。
- 新教训：$2005/$2006/$2000 寄存器口别要按操作码第三字节实读，勿被 routine 名带节奏；变体成员对拍先 diff
  装载常量集（run/test 只差一个 #4→#0）。
- 未拍榜余 76/919。巨员剩 4 + 大件 3（ac0a/a7a7/9770）。下批顺位见 pick。
## 2026-12-08 b255：未拍榜十员对拍（勘 1/全符 9；未拍榜余 66/919）
- 勘 1：attract_anim_driver_f1a8（串号路 LDA#$80 后 BNE@$1F1DF 恒取，恒取 $F26C,Y，$F278 路经 $1E6 BEQ
  不可达=死支，旧注漏记 quirk；补 $FC/$FD=0 初始化写；其余主体逐字节复核合）。
- 全符 9：scroll_park_mode2_cfbb；scroll_park_wide_cfc4；demo_row_ptr_f14c；attract_anim_ee17；
  cmd_arena_init_90d1；cmd_hint80_910a；cmd_hint03_911e；cmd_mode_trip_912d；cmd_flag35_set_9168。
- 新教训：LDA#常数后紧跟 BNE/BEQ 恒取/恒不取是死支高发形态（本批 driver $F278 路；b254 vram_pair_write
  同型 $F3D0 路已注记属实）——审 doc 见「A/B 二选」字样先查常数值。
- 未拍榜余 66/919。巨员剩 4（bec7/adcd/9004/acf2）+ 大件 3（ac0a/a7a7/9770）留榜首待专项。下批顺位见 pick。
## 2026-12-08 b256：未拍榜十员对拍（勘 3/全符 7；未拍榜余 56/919）
- 本批同族：TBL-8F6D 命令员 $916F-$9254 连续区十员（跳 4 巨员+3 大件）。
- 勘 3：cmd_score_service_91bc（idx7 入口字误，idx7 实=$90BC；零静态入口，唯一入口=$91BA 带内落穿；
  体无 JSR，JSR #$3D 系 $91D0 串写；真体含 $0664/$0667=#$80、$F3=#$82 漏注）；cmd_score_init_91a7
  （『$f6=已证 $E885 命令表读点』无据——$E8xx 环带 $F6 零访问，待再考；尾链三写漏注）；
  cmd_player_reset_9254（九写误计，实十一写）。
- 全符 7：cmd_demo_init_916f；cmd_f5_reset_9191；cmd_demo_mode_9199；cmd_msg_init_91d0；
  cmd_flag5f_1_91ec（idx17 补确）；cmd_boss_init_91f2；cmd_ptrs_set_9241（idx21 补确）。
- 新教训：同族表命令员的 doc 会互相「串写」（91bc 的 JSR 描述实为 91d0 体）——审 doc 宣称的 JSR/装载
  必以本 span 字节为准；「已证 X 读点」类交叉引用可用 zp+绝对形双扫该带零访问直接证伪/证实。
- 交叉引用刷新 4 处：$CF31/$CF83/$CFBB「未证」字样已接上 scroll_park_mode4_cf31/clear_cf83/mode2_cfbb 现名。
- 未拍榜余 56/919。巨员剩 4（bec7/adcd/9004/acf2）+ 大件 3（ac0a/a7a7/9770）。下批顺位见 pick。
## 2026-12-08 b257：未拍榜十员对拍（勘 5/全符 7→5；未拍榜余 46/919）
- 勘 5：cmp_pair_8945（记录索引寄存器=Y 非 X）；cmp16_ge_8974（『大端』实小端低字节先行；CS 路漏 CLC）；
  sub16_step_89c5（『X==2』应为 X≠0 同路）；pad_hint_gate_8b56（测试位=bit2 非 bit4，与 #$FB 清位同位；
  负分支漏 $0480=#$85）；cmd_slot_init_927a（入口站 $9254 非 @9256）。
- 全符 5：cmd_relaunch_92ae；cmd_hud_set_92b5（idx26 补确）；cmd_next_92c6；cmd_flag34_set_92ce；
  attract_flag_89e9。
- 结构发现：TBL-8F6D 实续至 idx28（18FA5）与 TBL-8FA5 连体，同表两名。
- 新教训：bit 掩码编号要按 AND 常数换算（#$04=bit2、#$FB 清 bit2），旧注位号与同 doc 清位常数可自洽互检；
  「X==常数」字样先查体是 CPX #0/BNE 还是真比较。
- 未拍榜余 46/919。巨员剩 4（bec7/adcd/9004/acf2）+ 大件 3（ac0a/a7a7/9770）。下批顺位见 pick。
## 2026-12-08 b258：未拍榜十员对拍（勘 1/全符 9；未拍榜余 36/919）
- 勘 1：wave_count_svc_8ce4（『$E8 bit7』实 AND #$08=bit3，与 EOR #$08 自洽）。
- 全符 9：far_skip_8bbc；timer_tick1_8bc8；timer_tick4_8be6；swing_svc_8c0a；snd_step_8c40；
  scroll16_step_8d0f；grab_seq_8d3d；port_bump_8dd3；coord_bump_loop_8deb。
- 交叉引用刷新 4 处：$BB4F=pace_sched_tail_bb4f（非 xy_restore_bb46，勿混）、$CF3C/$CF8C/$CFC4 接
  scroll_park_run/test/wide 现名。$B51F 非成员维持未证（全库唯一 JSR 站点在 swing_svc span 内）。
- 新教训：入口注记写『JSR $ADDR』时 ADDR 若是站址需与目标址区分（port_bump 注 JSR $8D50 指站）；
  TBL-884D idx 双位共指一员（far_skip idx6/10）合法，勿按唯一性误判。
- 未拍榜余 36/919。巨员剩 4（bec7/adcd/9004/acf2）+ 大件 3（ac0a/a7a7/9770）留榜首待专项。
## 2026-12-08 b259：未拍榜十员对拍（勘 3/全符 7；未拍榜余 26/919）
- 勘 3：slot_anim_watch_8b31（旧注体串写，$55 递减模式非本体）；slot_snd_statee_8bfe（#$0E→a9 0d=#$0D；
  漏 $c7==2/$43==0 尾两支）；state1e_pairlink_8f72（『bank14 跳板』误，$C006 固定 JMP $FC20）。
- 全符 7：hold_timer_8e60；state11_relay_8cfa；state41_arm24_8fd6；state10_watch24_8feb；pose7_clear_89e0；
  state8_watch39_8a06；slot_stateb_clear_8c49。
- 新教训：handler 族（TBL-$80CA/$884D）doc「体串写」已 2 例（91bc/8b31）——同域连续 handler 审 doc 先做
  「doc 宣称常数/JSR 在本 span 出现否」的存在性检查再逐字节。
- $C006 定名复核：far_jump_bank5_c006=固定 $C000 跳表项 JMP $FC20，任何「换带跳板/银行 N」字样皆误。
- 未拍榜余 26/919。巨员剩 4（bec7/adcd/9004/acf2）+ 大件 3（ac0a/a7a7/9770）。
## 2026-12-08 b260：未拍榜十员对拍（勘 2/全符 8；未拍榜余 16/919）
- 勘 2：state25_init_921f（钳位=≥$06 非 >$04；漏 LDX $19 reload）；partner_reset_92c4（$2A=#$10 非 #00，
  指针 $1010）。
- 全符 8：slot_snd_statee2_8c63；state21_relay_9170；state22_shift14_9182；state26_walk16_925b；
  state5d_arm_9896；state5e_relay_98c0；state67_relay_99c3；state68_init_99eb。
- 教训：JSR 后寄存器可能被毁而例程 LDX $19 重取——凡 doc 写 `$xx,x` 而体内有 LDX $19，reload 点位必注。
- 未拍榜余 16/919（巨员 4+大件 3+普通 9 上下）。
## 2026-12-08 b261：未拍榜九员对拍·TBL-$80CA 后段 handler 族（勘 1/全符 8；未拍榜余 7/919）
- 勘 1：state77_init_9b9b——尾跳站=$9BEA，旧注误挂 REC-9BED 岛首 $9BEB（JMP 目标字节实读）；
  另实化：本员 guard 后无 JSR $A026（族内唯一）、16 位 ($023C−$00f5) SEC SBC 形制。
- 全符 8：state76_relay_9b6b；state78_arm_9bf2；state79_pos_9c20（Y0 对=A3 B5 与代码字节重叠 quirk 注记）；
  state7a_relay_9c7f（负支两支分向补注）；state7b_relay_9cec；state7e_pursuit_9d46（首位 SBC 无 SEC、
  C 沿 guard BMI 未变恒 1 的字节等效 quirk 注记）；state79_7c_noop_9d9b；state78_79_init_9d9c
  （doc 归属勘正为 idx125/k133=state $85 别名态，名字段系 b82 历史旧名不动——铁令只改 doc）。
- TBL-$80CA 九 idx 表对 @phys$81AC-$81C8 全字确（九 doc 各挂@phys 字确戳）。
- 教训：`JMP 已证 $9FBF` 类注记必须核对**落站字节**而非就近挂 REC 岛首——$9BEB/$9BEA 型一字差第二现
  （与『落穿幻影』家族同根：跳站归属须实读）。
- 未拍榜余 7/919（巨员 4：bec7/adcd/9004/acf2 + 大件 3：ac0a/a7a7/9770）。
## 2026-12-08 b262：未拍榜七员收口·巨员4+大件3 专项（勘 5/全符 2；未拍榜余 0/919）
- 勘 5 员 11 处：
  ① pair_state1_ac0a：阶段≥2 三关门方向倒置（$0311,Y≠0 方入 Δ 测量、==0→径落换位尾；旧注反写且
    「与 vec0 相反」恰是 vec0 方向）；漏 $0474→$79,x/$0476→$82,x 两写与 $0478|#$80→$036b,x 写点。
  ② pair_state2_acf2：$B230/$B23C 分支方向倒置（BMI 腿走 $B23C 非 $B230；两者系 flip_setter_net_b23c
    同员双入口，「未证」过时）；旧注整段漏 diff-lo≥8 腿（$0373,x 非负→RTS/负→$65,x 符号→$0311,x=
    #$C0/#$40）；补初差两写 $0311,x=#$80/#$00。
  ③ pair_state3_adcd：派发段号——$AE36 段系 cmp#$2 beq=阶段2，旧注标「阶段3」误。
  ④ prop_anchor_setup_bec7：状态表判向反转两处（单负=该槽活跃候选、皆非负→$0391/$0392 通用；
    旧注「皆负=活跃/首查即负→通用」）；「否则正向」目的地错（$D1==2∧$D0≥$A0→记录表段、$D1≠2→
    反向）；「表值负→正向」错——实负→$BF73 段（x≠0→反向、x==0→正向），且 $BF73 x==0 覆写段漏记。
  ⑤ pair_class_tail_a7a7：$045A,x cmp#4 系 ≥4→#2（旧注「==4→#2、>4 落伙伴态径」错）；$045A,x cmp#$10
    系 ≥$10→#6（旧注倒置）；符号路由=异号→#1/同号→距离细分段（旧注「#1/#2」错，#2 仅主径产）。
- 全符 2：pairrespawn_9004（idx66@phys$814E 字确；带观测 5 带 7448）；grab_attempt_9770（入口 20 70 97
  两站字确恰 2 站；补 &3==3→弃支腿）。
- 观测通道固化：hm_*.bin=Float64Array(1<<17)/phys 址（ledger_hist_scan 的 stride-8 非零 or 只可粗筛，
  精确计数须 float64 解）；本批 span 和：9004=7448/acf2=3138/adcd=10113/bec7=28080；ac0a/a7a7/9770=0。
- 教训：比较指令方向（CMP 常数+BCC/BCS/BNE/BEQ 配对）是勘点最大来源（本批 5 处）——审 doc 含
  「==/≥/</>」断言时必须逐字节回看比较对象与分支码，不可凭族系先例外推。
- **未拍榜清零：919/919 例程全部完成 doc×反汇编逐字节审计。** 后续主线转 G2 收口口径复核。
## 2026-12-08 b263：DEBT 台账闭合批（纯台账，零运行时/零语义改动）
- equivalence-debt.txt header 两行（原 2722/2785）过期读数『DEBT REMAINING 2060-blocks PENDING-G2』
  → 闭合态『DEBT REMAINING 0 — TERMINAL CLOSED per ADR-004-A』，历史尾注原样保留；grep 实证无工具
  解析 header 行（纯人读），改账零风险。
- 闭合读数=final_debt 95-bin 终局复算（b262 后，log /tmp/b262_debt.log）：HOLD-WAIVER rows=16
  waived=16 / REHEAT-REVIVE=0 / COLD-UNCOVERED=0；复热即复活口径不变。
- 同日仓库结构①档已由 sabotage 方落地：mos6502.js 升 platform/shared 单一真源（f93b3f8，两
  workshop 原路径符号链接、call site 零改动）；serve 脚本/logs 卫生+TAPE 规范（b42d6a1）。dd 侧
  klaus6502/machine_xcheck 门禁在搬迁后复跑全绿（其提交注明），本批门链再证一遍。
## 2026-12-08 b263b：G2 收口审计通过（goal「完成地道层实现」达成）
- ① 覆盖 ≥99%：h41 并集 99.19%；h41 后带集不变、span 单调不减、cyc 哨兵逐位恒 74451263
  ⇒ 无回退，过线保持（剔除 $FCE1 永久否决自旋后天花板 99.66%）。
- ② DEBT 清零：final_debt 95-bin 终局判据 COLD-UNCOVERED=0，HOLD-WAIVER=16 waived(ADR-004-A
  用户拍板口径、逐块留账)、REHEAT-REVIVE=0；header 已改闭合态(b263)。
- ③ 冷块静态证据通道：static_reach/static_audit 建成且闭环——919/919 例程 doc×反汇编逐字节
  审计清零(b262)，冷块全数 STATIC-DATA 入账或 ADR 裁定。
- G1 零 ROM 运行时：machine_xcheck --compiled 抹 0xFF 五带 0px 常态化；git 实证 b164 基线
  (589654f)→HEAD：js/、gen/、dd2-bundle 零改动，idiom/ 19 文件 diff 全为 doc: 字符串字段
  (纯注释元数据)，实现函数零触碰；cyc 恒定为行为佐证。
- 后续若复热带复活：ledger_hist_scan hot_rows>0 即重开对应账行（口径已固化）。
## 2026-12-09 P1：仓库三维正交布局·边界批（零代码移动）
- 用户提案→ADR-005 采纳：语言(implementations/{js,rust}) / 机器(machines/) /
  游戏(games/) 三维正交，specs/ 为唯一跨维共享物（契约+夹具，实现不共享——
  oracle 独立性不因重构稀释）。目标结构与五阶段迁移+每阶段门禁见
  docs/ARCHITECTURE.md、docs/adr/ADR-005。
- 本批=纯边界：新建 games/ machines/ implementations/ specs/ 边界 README；
  docs/TAPE.md → specs/tape/TAPE.md（git mv，活动引用两处同步改：
  sabotage_js/HANDOFF.md、platform/shared/README.md；历史文档引用不改写）。
- 执行代码/CI 路径零改动（pages.yml/rust.yml 的 doubledragon_js、rust 等
  路径在 P2/P3 随搬迁改）。dd 门链复跑读数不变为准绳。
## 2026-12-09 P2：JS 实现搬迁批（ADR-005 阶段2，纯路径批）
- git mv：三游戏目录 → implementations/js/games/（目录未改名、内部结构与证据链未动）；
  platform/shared → implementations/js/machines/shared（platform/ 目录消失）。
- 两游戏 workshop 内 mos6502.js 符号链接重建（旧 target 深度失效即断链，实测重建后
  readlink -f 合单一真源）。
- 路径字面量修正（零逻辑改动）：index.html 驿站三卡链接；pages.yml 站点组装全部
  cp/校验路径；_smoke/_bundle_smoke URL；sabotage gen_disassembly 提示行；
  machine.js 注释（bundle 已重建同步）。
- 仓外工具引用（src/_tools 未随迁）改绝对路径：machine_xcheck/apu_xcheck/apu_fuzz
  的 jsnes、tr_gen 的 dd2-1to1/asm——该机 .. 解析反常（realpath 与层数不符，疑环境层），
  相对穿越不可靠，与 _smoke.js 既有绝对路径惯例一致。
- 验证：dd 门链全绿（index 19/919、span_audit 932 基线、cyc 74451263、klaus6502
  PASS 96241367）；machine_xcheck 复跑（见本批 commit 注）；sabotage a2_xcheck
  60 帧 0 mismatch、build_web/check_idiom_coverage 绿；本地 8080 驿站+新路径页面/
  bundle/audio 全 200。rust/ 与 CI rust 段未动（P3 处理）。
## 2026-12-09 P3：Rust workspace 搬迁批（ADR-005 阶段3，纯路径批）
- git mv rust/ → implementations/rust/（crate 名/内部结构不动；注意 git mv 目标若为
  已存在目录会嵌进去，本批占位 README 目录已先移除）。
- 路径字面量修正：rust.yml/pages.yml working-directory；emit_golden.js ROOT 上跳+
  机层 require 指 implementations/js/games/sabotage_js；emit_semantic_rust.js 两处；
  three_way.sh 带默认路径；golden.rs 文档注释命令行。测试 ROM 均 env 驱动
  （SABOTAGE_ROM/SABOTAGE_BIN）零改动——零 ROM 纪律在布局重构中未稀释。
- 验证：cargo fmt --check 过、clippy Finished、cargo test --workspace 全 ok、
  wasm release 构建 Finished(33s)。
- 教训补一条：setsid 分离跑的 cargo 任务静默夭折（PATH 未生效），改前台直跑即好；
  后续 cargo 不走 setsid 包装。
- P4（apple2-core 抽 mos6502-core）/P5（Rust 领域模型）未动，属语义/结构重构，
  归 sabotage 线与后续 Rust 线按各自门禁排期。
## 2026-12-09 P4：Rust 硬件拆分批（ADR-005 阶段4，结构重构零语义改动）
- 新 crate mos6502-core：cpu.rs+opcodes.rs 整迁（git mv 保历史），Bus trait 随 CPU 走
  （自包含无机器依赖）；apple2-core→apple2-machine 更名+瘦身（bus/video/audio/rom/machine），
  re-export mos6502_core::{cpu,opcodes,Bus,Cpu,Mne,Mode}——全部下游 crate 零 import 改动。
- 逐位判据：拆前基线 /tmp/p4/{original,js-idiom}.md5(8128253c…/57345152…)；拆后
  sabotage(ROM 后端) golden PASS + sabotage-semantic(零 ROM) 2000 帧 golden PASS，
  fmt/clippy/test --workspace 全绿、wasm release Finished。JS 侧未触碰。
- 教训：Bus trait 复制须以原文全量核对（taken_branch/interrupt_vector_override
  两个默认钩子差点漏抄）；perl -0 多行替换会叠加重复段，改整文件重写更稳。
## 2026-12-09 P5b1：双截龙 II 领域模型·骨架+对拍通道批（Rust 新 crate double-dragon-ii）
- 新 specs/gamediff/（dd2-trace/v1 契约）：领域轨迹 JSONL=从**零 ROM 复刻运行时**
  (compiled+idiom 抹 PRG)按带采样；槽口径=out-of-band 实证（bot_play 头注+6 万帧
  实战带：槽0=玩家 x16=$77,$80 / y16=$89,$92 / 占用=$3C,x bit7 / 步进1 七槽）。
- golden 生产端 workshop/tools/domain_trace.js → tapes/trace_play1.jsonl(6000f：
  局内 2795f、玩家 87 个不同 x、敌槽活性 5984f 量化核验)。首版地址猜错
  ($D0/$0077 系他族)被数据打脸→改实证口径；教训=地址必出处化，猜=错。
- Rust 侧：领域词汇表(Pad/SceneMode/SlotState/WorldPos/Slot/EntityTable)+Game::tick
  七相流水线骨架(相位挂 idiom 证据 TODO)+trace 读取器；测试 3 实挂(解析/活性/状态
  字节证据域 00-0A∪0x83-0x8A 别名族——0x83-0x8A 系实测增补非 doc 先见)+diff 占位
  #[ignore]。workspace 全门禁绿(clippy 0err/test 25ok/fmt)。
- 后续批序：input 锁存→player 静止规则(slot_motion_tick at rest 先跑通
  model_vs_trace)→相机(camera_accum_scroll)→碰撞对族。Sabotage 侧 P5 待其语义层收口。
## 2026-12-09 P3b：Pages 产物路径修复批（线上 WASM demo 404 结案）
- **实锤回归**：P3 把 workspace 搬到 implementations/rust 后，pages.yml "Build Rust/WASM demo"
  步骤仍写 `../_site`（working-directory 下 = `implementations/_site`），而
  upload-pages-artifact 的 path 是仓库根相对 `_site` ⇒ wasm 产物落在仓库外从未上传。
  判据=curl 线上 `/rust/web/` 与 `/rust/web/pkg/sabotage_wasm_bg.wasm` 均 404，
  而 CI 全绿（步骤内 test -f 也相对 ../_site，自证自欺）。根 README/rust README 宣传的
  在线 demo 链接自 P3 起是死链。
- **修复**：SITE="$GITHUB_WORKSPACE/_site" 锚定（禁 .. 穿越，本机 .. 解析本就反常）；
  rust-cache workspaces: rust→implementations/rust；组装步末尾加**跨步断言**
  `test -f _site/rust/web/pkg/sabotage_wasm_bg.wasm`（下一步验上一步产物，防再次静默丢件）。
- **旧短链兜底**：组装步为 `/doubledragon_js/`、`/sabotage_js/` 生成 meta-refresh 跳转桩
  （P2 迁移前 README/外部分享 URL 形状，防止已分发链接腐烂）。
- **本地端到端复现验证**：直接从 pages.yml 用 yaml 解析抽出两步 run 体原样跑
  （GITHUB_WORKSPACE=$PWD）→ wasm 步出 `_site/rust/web/pkg/`、组装步 29M 全绿含新断言与
  音频内联；`http.server --directory _site` 六条路径全 200（/ /rust/web/ +pkg wasm
  /doubledragon_js/ /implementations/js/games/doubledragon_js/ /sabotage_js/）。
  .gitignore 加 `_site/`。线上复验=CI 绿后 curl（见后续批注）。
## 2026-12-09 P6：JS 机器层归位批（ADR-005 硬件维度，纯路径批）
- `implementations/js/machines/shared/` → `machines/cpu/mos6502/`（采纳外部架构讨论：
  6502 是 CPU 架构维度，不该以 "shared" 这种归属模糊的名字存在，也不属于 Apple II
  或任何游戏）；mos6502.js 与 README git mv，实现位扁平化为 `cpu/mos6502/mos6502.js`。
- 两游戏 `workshop/core/cpu/mos6502.js` 符号链接重建（5 层 .. 穿越到
  `machines/cpu/mos6502/mos6502.js`），`readlink -f` 双侧同指单一真源；
  调用点/正则解析路径零改动（软链接形状不变）。
- 路径字面量同步：sabotage machine.js 头注 + 其 web/bundle.js 重建（build_web 7 模块
  774,134B）、implementations/README、implementations/js/README、
  machines/cpu/mos6502/README（规格侧含新增「变体边界」节）、
  Rust mos6502-core/src/lib.rs doc 注释一处。
- 门禁读数与基线逐位一致：dd = idiom/*.js --check 全过 / index 实载 19 域 919 例程 /
  klaus6502 PASS accesses=96241367 / span_audit 例程 932 互撞 0(6/1/1 先例基线) /
  cyc 74451263 SENTINEL OK / machine_xcheck 30f PASS(state)；
  sabotage = a2_xcheck 60 帧 mismatched 0 / check_idiom_coverage 50 例程 96 目标全覆盖。
## 2026-12-09 P7：Rust crates 物理分组批（ADR-005 采纳外部讨论，纯路径批）
- crates/ 按四维分组（crate 名全部不变）：`machine/{mos6502-core,apple2-machine}`、
  `games/{sabotage,sabotage-semantic,double-dragon-ii}`、
  `frontends/{apple2-native,sabotage-native,sabotage-wasm}`、`testing/rr-testkit`；
  workspace members 分组注释化，9 处 path 依赖重写。
- 代码内路径字面量：double-dragon-ii/src/trace.rs 的 trace 相对路径 +1 层
  （CARGO_MANIFEST_DIR 深一层）；emit_semantic_rust.js OUT 与头注；emit_golden.js 文档注释；
  three_way.sh 默认带路径（P3 遗留少一层 → `../js/games/...`）。
- **勘出 P4 遗留真 bug**：emit_semantic_rust.js 模板仍发 `apple2_core::{bus,cpu}`，
  P4 只改了入库生成物没改生成器 ⇒ 任何一次重新生成都把语义后端打回不编译。
  已修（发 `apple2_machine::`）并重跑生成器：generated.rs/data.rs 与入库版**逐字节相同**
  （仅头注路径一行）⇒ 生成管线可复现入库产物。
- 门禁（分组后复跑，全绿）：fmt --check 过；clippy --workspace --all-targets 无警告；
  cargo test --workspace 全 ok（含 dd2 trace_golden 3 挂——证 trace.rs 新相对路径真读到
  JS 侧 6000 帧 trace）；**双后端 20,000 帧全长 golden**：ROM 核心 vs
  golden_tape20000.rom.json PASS(48s)、零 ROM 语义 vs golden_tape20000.masked.json PASS(52s)；
  three_way.sh 2000 帧 Original↔JS↔Rust 双段 0 mismatch；wasm32 release Finished(36s)。
- **判据纠偏（重要）**：masked golden（`--mask-code`）连 `$1D00` boot 镜像一起从 RAM
  哈希里跳过，而 ROM 归档核心会把真实字节算进去 ⇒ 拿 masked golden 跑 ROM 后端
  从第 1 帧起 `DIFF: ram`（我本次误用 /tmp/p4/original.json=masked 2000f 即中招）。
  ROM 后端必须配未 masked golden；两者都要传 SABOTAGE_TAPE，否则停在标题页帧数对不上。
  已写入 rust/README「别把两种 golden 拿反」。
- rust/README：目录树重写为四维分组 + `cd implementations/rust` 等 P3 遗留命令路径
  修正 + 新增「零 ROM ≠ 领域模型（compatibility / domain 双路径）」定位节
  （sabotage-semantic 仍跑在 Apple II 机器模型上，不是领域模型；domain 侧=games/double-dragon-ii）。
## 2026-12-09 P8：文档一致性批（采纳外部架构讨论的文档侧增补）
- 根 README 过期读数修正：**919 例程 / 19 域**（原写 715、47 行写 709）；对拍口径改为
  可核读的实际判据（131,072 桩状态对拍 / 919×4 例程黑盒 / cyc=74,451,263 /
  DEBT COLD-UNCOVERED=0 + 16 块 ADR-004-A 留账）；Sabotage 49→**50 例程 / 13 域**
  （gen_routine_doc 读数）；在线试玩与项目 README 全部指向 P2 后的新路径
  （旧 `doubledragon_js/…` 相对链在 GitHub 上是死链）；Rust 段 crate 名 apple2-core→
  mos6502-core+apple2-machine 并明确 sabotage-semantic≠领域模型；目录节重写为
  machine/games/frontends/testing 分组形状。
- docs/ARCHITECTURE.md 新增三节：**前端≠硬件（Input/Clock/Renderer/Audio/Storage 运行时
  接口层 + 单向依赖图）**、**compatibility/domain 两条实现路径**、**CPU 变体边界**；
  迁移表补 P3b/P6/P7 落地记录 + 「产物断言要跨步」CI 教训。
- ADR-005 增补 4 条采纳（2A03≠NMOS 变体边界 / crates 物理分组 / 兼容执行≠领域模型 /
  前端≠硬件）与 2 条不采纳（JS 游戏目录内部不拆散、sabotage-semantic 不改名）。
- machines/cpu/mos6502/README 立「变体边界」节（2A03 十进制模式 no-op、中断/BRK 细节，
  差异未逐条对照=PENDING，变体机制按需再抽）；nes/apple2/snapshot/evidence/golden/
  gamediff/TAPE 各处过期路径（apple2-core、rust/、裸 *_js/）全部改到现路径；
  games/README 现状改为「证据现随实现在 implementations/js/games/，本目录是语言无关归属位」。
- 校验：Markdown 相对链接全量扫描 broken=0；活动文档再 grep 已无裸 `doubledragon_js/`、
  `cd rust`、`apple2-core` 等过期提法（历史行/HANDOFF 旧记录不改写）。纯文档批，零代码改动。
## 2026-12-09 P5b2：input 边沿锁存规则批（R-PAD-1，dd2-trace/v2 契约扩展）
- 采集器 domain_trace.js 扩 `--contract v2`（v1 默认输出与入库 golden **逐字节复跑全等**）：
  新增 $420/运动三件套($0730/$0728/$07C8/$07CB/$07BF/$07C2×7)/pad($E0..$E3)/pad2($04,$05)/inp 采样；
  新 golden tapes/trace_play1_v2.jsonl(6000f)，v1 golden 原样保留（契约=超集，双档并存）。
- **规则 R-PAD-1（领域线首条落地规则）**：局内稳态 pad 管线每 2 帧一组执行；管线帧末（带序）
  `edges=pad&!history; history=pad`，非管线帧保持。作用域外显式声明：标题/菜单/转场段
  （f1300-1424/2700-2711/3211-3226）管线走别的形态，规则不适用。
- 证据通道（全部可复算）：①compiled 壳包裹探杆实测管线组内序与两帧节拍；②硬件位序=带序位反转
  （read_pad_bits 8×ROL MSB 先行机理+实测样本 Right 0x80→$E0 0x01、B 0x02→0x40）；
  ③全带递推复算 f3227-5999 **2773/2773 帧 0 误差**（相位=奇数帧锚定，写进契约文档）。
- Rust 侧：domain.rs PadLatch(规则本体+hardware_byte 位序映射)+trace.rs v2 可选 PadRow
  (自动探测，v1 兼容)+game.rs input 相接入+adopt 重锚 latch(相位由 harness 显式锚定)；
  tests：model_matches_trace_pad_latch 自由运行 2773 帧差分 0 误差实挂；v2 golden 体检挂
  （含 v1 行 pad=None 兼容性断言）。门=fmt --check 过/clippy -p 0 警告/test -p 5 挂全绿。
- 勘定记录（防后批重踩）：**玩家行走不走 slot_motion_tick**（行走帧 mflg bit4=0、三件套静置，
  x16 步进另有写手；anim_walk_fwd_8287 只驱 $ad:$a4,x+=#$0180 与动画计时）——x16 玩家写手归属
  未证，禁止按「三件套步进」假名落地；松键后 8-14 帧惯性滑行(dx=1-2)+到达 x=63 视口锚点即停
  两现象在册待机制确认。$04/$05 zp 与他族共用（H3 1790 误差实锤），仅管线瞬间语义可信。
- CI 覆盖复核（P9 教训自查）：rust.yml paths 含 implementations/rust/**（本批 crate 改动在覆
  盖内）；pages.yml push 无 paths 过滤。零运行时 JS 改动（idiom/gen/machine 未触碰），
  v1 门链读数无需复跑（工具与带文件为纯增量）。
- 下批候选（按既有顺位）：player 静止/行走规则（先须查明 x16 写手归属，探杆通道现成）→
  camera(camera_accum_scroll) → 碰撞对族。Sabotage 线 P10+ 归另一 agent，勿入。
## 2026-12-09 P5b3：玩家/槽 x16 运动写手取证批（零规则落地、零语义改动）
- 探杆通道固化 `workshop/tools/motion_probe.js`（--mode writer|dispatch，--win 帧窗）：
  writer=bus.write 包捕 $77/$80 槽0 写入；dispatch=$9E38 派发壳外采入参($030F 角/$0316 距)与出参。
- **写手实锤**：行走段窗口全部 x16 写入仅两站 ph$9F41/$9F49——**PC+1 偏移**，实体=
  已证变换件 $9F30(+x)/$9F64(−x 镜像)：`$00A4,Y+=$2F(亚像素)→$77,Y+=$30(进位链)→$80,Y+=$00`
  即 **16.8 定点速度写回**；经 $9E38 极坐标(θ=$030F,d=$0316)分解+四臂派发($9EE7→xf_pair_*)。
  行走与松键滑行同写手；非管线帧零写入（动画派发=管线节拍，与 R-PAD-1 同相）。
- **对 P5b1 顺位的勘正**：玩家步进既非 slot_motion_tick 亦非 anim_walk_fwd 累加器，
  而是上述定点速度分解通道。
- **未证项（R-MOVE-1 落地前置，勿抄）**：①walk 帧实测 d=4/3、分量 510/382——
  `d×cos(θ)×修正系数` 存在第二乘数（norm_pair_shift8 玩家修正系数线索），数值模型未闭合；
  ②d=4/3 的写手未归属（slot_timer_preset_825c 装 5/8 对不上，st=86 滑行帧 dist 恒 3 但分量
  382→0→9 非定态）；③x=63 锚点=写手停发，上游闸门未查明；④$2B..$30 zp 瞬态可被覆写，
  dispatch 出参仅紧邻窗口可信。
- $00A4/$AD/$B6 亚像素累加族与 camera_accum_scroll($9DFD)/$031D 速度关系在册待梳理。
- 下批=R-MOVE-1（速度积分规则）：先须 v3 契约扩采 $030F/$0316/$00A4,x/$00AD,x（稳定入参），
  再破修正系数与 d 写手两未证项，规则口径「给定极坐标速度输入→亚像素积分」按 R-PAD-1 同式收窄作用域。
## 2026-12-09 P5b4：运动参数链三路闭合批（取证续，零规则落地）
- 三条证据链拆分闭合（写手/参数来源/停写闸门，用户边界口径）：
  ①写手=变换件 $9F30/$9F64（16.8 速度写回，P5b3 已实锤，本批复核 dispatch 采样一致）。
  ②**参数来源闭合（全部已证例程，零新命名）**：$0316 装载=`slot_restart_tail_81f2`
    （`$0316,x=$8240[$BF,x]` 型距离表，doc 现有口径字节合）；衰减=`slot_decay_tail_81ca`
    （`$0316,x>>1`+`$43,x` 负→BMI 直落尾仍 JSR $9E38 重分解——滑行非定态之谜解：
    d=3 恒值帧系负态跳衰减，非通道异常）；角度=`typepos_table_81b7`
    （`$030F,x=$81EC[$042C,x]` 姿态索引角表，行走朝向 0x40 帧帧重写）。
  ③停写闸门=`state15_init_8d91`（f3243 x=63 帧 $0316←0+$5c/$55←0+动画位翻转；
    「为何此帧进 state $15」属上游行为状态机，另线待办，不入 R-MOVE-1 作用域）。
- **数值模型闭合（$9E38 反汇编逐字节+表实抽）**：φ=θ&$3F；$1A=T[φ]、$1B=T[64−φ]
  （$40 SEC SBC=64−φ 非 63−φ）；**bit6=0 才交换 $1A/$1B**（$9E5D BNE 跳交换块实测）；
  8 轮位扫乘(乘数左移累加)=d×值全积，尾 LSR/ROR **>>1** ⇒ `分量=d×表值>>1`。
  命中样本：4×255>>1=510 ✓、3×255>>1=382 ✓、2×255>>1=255 ✓、5×98>>1=245/5×236>>1=590 ✓(θ=b0/d0 双镜像)。
  T 表 $9EEF 65 项 00 07 0d…fe fe ff（实抽在册）。
- **勘正两处**：①P5b3「第二乘数」假设作废（510/382/255 全整除命中，无第二乘数；
  norm_pair_shift8 玩家修正系数属 slot_stream_interp 发射段，与此无关）；
  ②fixed_point_mul_dispatch doc「bit6 置位则对调」**方向反**（b262 CMP 方向同族勘点，
  只改 doc 待下批随 R-MOVE-1 入账）；四臂向量 $9EE7=cb9e/d29e/d99e/e09e 与 b216 配对注记字确。
- 探杆边界注记：dispatch 采样存在 NMI 边界/中span 二次入口假值样本（490/1180=2×正常值型），
  不影响三路链闭合，但 R-MOVE-1 验收以 **v3 契约帧末采样+自由运行差分**为准，不依赖壳外采样。
- 节拍注记：角度/衰减通道写入相位=偶帧，派发/x16 写回相位=奇帧（同管线两拍异相），
  v3 采样设计与作用域声明需按此口径。
- 下批不变=R-MOVE-1：v3 契约扩采 $030F/$0316/$00A4,x/$00AD,x + 帧末 x16，
  规则作用域「给定帧末 d/θ 输入→分解积分写回」按 R-PAD-1 同式收窄；通道规则（装载/衰减/清零）各自后置成规。
## 2026-12-09 P5b5：$0316 参数生命周期 + $81CA 同名异体 bank 归属勘正批（取证续，零规则落地）
- 通道固化 `workshop/tools/motion_probe.js --mode bank`（`--hooks <phys[,..]>` 追加任意入口挂点，同名异体
  分 bank 各挂一次）。读数口径入具：写事 PC=指令尾+1（W@ph$81d1 ⇒ STA 实在 ph$81ce）；log 址与
  tools/disph.js p2log 同源；bank=phys>>14（文档 bank2/bank6 口径，早前 /tmp 探杆误用 >>13 已改）；
  caller=栈顶原始值=调用 JSR 末字节**逻辑**址（跨 bank 同 log 不可分辨，须靠 phys 挂点判归属）。
  与 /tmp 一次性探杆逐行复核一致（113 行同帧同值同 bank，仅标签差）。
- **$81CA 同名异体裁定（43 批「JSR 恰 4 站=本例程入口」记载作废）**：800 帧窗口 bank2 ph$081ca 命中 41 次
  （栈顶恒 ret$8067），bank6 dock ph$181ca 命中 1 次且 caller=ret$8251（JSR 占 log$824F-51，正是所记 4 站
  之一 phys$1824F）⇒ 4 站真身属 dock `state_write_table_81ca`（状态/角表装载，不碰 $0316）；bank2 真入口
  =动画派发**尾跳**（ph$08065 `JSR $80AD` 7 槽派发链内经向量表跳入，无自身 JSR 帧）。
- doc 勘正 4 处（只动注释/doc 字串，零行为改动；证明=v2 golden 6000 帧 `diff -q` 逐字节全等）：
  `slot_decay_tail_81ca` 入口改写＋43 批头注＋$842B 区块注（"待复审"转闭合）＋48 批注复核记；
  `fixed_point_mul_dispatch` doc 补「θ bit6=0 才对调 $1A/$1B」(旧注方向反)、「$0316,y==0 先 RTS」、
  「分量=d×表值>>1」、四臂=X/Y 加减号组合。
- **参数生命周期三结论**（证据 `workshop/evidence/p5b5_motion_param_lifetime.md`，含复现命令与事件全表）：
  ①**装载一次性、段内恒定**：walk d=4（f3227 ph$8204 表装载）后 8 个派发帧零改写；glide d=3（f3960
    ph$8812 `LDA #$03` 立即数）后 16 个派发帧零改写，直到 f3991 ph$8774 清零 ⇒ 协调者追问项裁定=
    「进入状态时一次性赋值的保持量」，非每帧重装；
  ②**衰减尾非全局逐帧**：slot0 口径 800 帧内该尾执行 18 次而 pre 恒 0（从未折半过非零 d），行走段
    f3227→f3243 期间对 slot0 零次执行 ⇒ **P5b4「逐帧 >>1 + 负态跳衰减解滑行之谜」表述作废**（滑行与衰减
    尾无因果关系，是另一 handler 的一次性 #$03 装载）；
  ③**停写=上游写 0，非坐标钳位**：state15_init ph$8d9d 两帧（f3243/f3307，pre=4）+ 另 4 站清零；
    `$9E38..$9F97` 反汇编无任何边界判断。
- d=0 早返定量化（情形②）：d=0 59 次调用 0 次进四臂、d>0 223 次 223 次进臂；d=0 调用者=ret$81ed(39)/
  ret$83e6(20)，d>0 调用者=ret$823b(116)/ret$8278(73)/ret$9fc7(16)/ret$87fe(16，滑行 handler)。
- 相位口径勘正：NMI 落在 `$9E38` 内部时壳外采样**帧归属漂移一帧**（slot0 派发间隔 gap=2 主 54、gap=1 14、
  gap=3 13；同调用的 D9E38 行与 arm 行可分属相邻帧）⇒ P5b4「通道偶帧/写回奇帧两拍异相」不作规则口径，
  R-MOVE-1 验收只认 v3 帧末 golden。
- 纪律复核：零 Rust 改动（门链无需复跑）；JS 运行时零行为改动（idiom 只改 doc 字串，全仓无工具/测试读
  `.doc`）；sabotage 线未触碰；写集仅 workshop + idiom doc 注释。
- 下批 P5b6=v3 契约（R-MOVE-1 前置）：`domain_trace.js --contract v3` 帧末扩采 `xfrac=$00A4,x`（x 坐标低位，
  24 位=$80:$77:$A4）/`angle=$030F,x`/`dist=$0316,x`（v1/v2 输出不动，v3 为超集）→ 生成 v3 golden →
  `specs/gamediff` v3 节；P5b7=R-MOVE-1 本体（作用域「给定帧末 θ/d + 24 位坐标 → 查表定点乘 d×T>>1 + 四臂
  象限 + 进位链写回」，装载/清零/转态归 R-MOVE-2/3 后置成规）。

## 2026-12-09 P5b6：dd2-trace/v3 契约 + R-MOVE-1 内核取证批（取证+观测契约，零规则落地）

- **v3 契约上线**（`domain_trace.js --contract v3`，v2 严格超集）：新字段 `xfrac=$00A4,x`/
  `y3=$09B,x`（补满 24 位坐标 `X=$80:$77:$A4`、`Y=$9B:$92:$89`）+ `ang=$030F,x`/`dist=$0316,x`
  + `mev` 调用粒度事件流（`K槽:θθdd`=内核 $9E38 入口快照；`T槽:轴向:θθdd:Δ`=变换件入口↔RTS
  实观测 24 位 Δ，仅栈顶 8 词含四臂 JSR 返回址才计）。契约文档=specs/gamediff/README.md v3 节。
- **验收闭合**（`tools/motion_verify.js tapes/trace_play1_v3.jsonl --from 3227`，退出码即门禁）：
  K=1623(d==0 早返 712)、T=1822；① 幅值 **1822/1822** + 符号 **1822/1822**；② 配对同帧 773 +
  vblank 跨帧 138 = **911 全配到 2 个 T**，异常 0、孤 T 0、d==0 零派发 712/712；③ 外部写手 104 处
  （R-MOVE-2/3 待归因）。⇒ **R-MOVE-1 内核规则（θ,d,24 位坐标 → d×T[φ 或 64−φ]>>1 双分量 +
  θ 高 2 位象限符号 + 三字节进位链写回）已由 1822 次实观测全量证实**，本体留 P5b7 落 Rust。
- **观测通道两处坑（已固化修复，教训入库）**：① T 事件归桶由「入口帧」改「**RTS 帧**」——vblank
  可落在变换件入口与 RTS 之间，按入口帧归桶会写进已序列化的行而**静默丢事件**（f3269 型 16 例真身；
  旧栈顶假设「RTS 钩未触发」经实测否掉：入口钩触发且栈顶 9ede∈ARMRET），现另加「落到已序列化帧
  即抛」防静默；修复后 T 1806→1822、异常 16→0。② 配对口径改为「同槽最早未收口且 θ/d 相符」+
  「同槽新 K 到达即收口上一个」+年龄 ≥3 帧兜底（旧口径让未收口 K 长期挂着，一次缺失级联成多个
  假异常）。③ 附带发现采集器自检正则 `/K\d+:..(?!00)\b/` 恒匹配 0 条（`\b` 在 b0|05 间不成立）
  ⇒ 自检器自己也要被自检。
- **`$00A4,x` 共用单元实锤**（disph 082c5-082d8 字节确）：已证 `anim_walk_fwd_8287` 尾做
  `LDA $A4,X/CLC/ADC #$80/STA $A4,X` 进位 `$AD,x→$B6,x` ⇒ 走路动画每执行一次给内核 X 的 LSB
  加 $80，**帧末 24 位 X 投影被动画通道污染**，只有事件级 Δ 是纯内核的（v3 立约理由）。
- **写手指址口径**：P5b3 报的 `$9F41/$9F49` 是写入事件 PC（指令执行完）；真正 `STA` 起始 PC =
  **$9F3E/$9F46**，两口径证据里须分开写。
- idiom doc 勘正 3 处（只动注释/doc；证明=v1+v2 golden 各 6000 帧 `diff -q` 逐字节全等）：
  `fixed_point_mul_dispatch` 头注+doc「(θ>>4)&$0E」→「**5×LSR**+AND #$0E ⇒ 索引=2×(θ>>6)，
  象限=θ 高 2 位」（ph$09eb6-$09eba 五连 4A 字节确；更早旧注「>>4 非 >>5」两头皆错）+通道归属
  （$2B:$2C=Y、$2F:$30=X）；第四十二批头注「16 位坐标对」→24 位三字节；`coord_offset_add_9f30`
  doc 补 24 位链与 `$A4` 共用警示。**勘正 P5b5 摘记**「y 三段已覆盖」不实（v2 缺 $9B，v3 才补）。
- 工具：新增 `tools/motion_verify.js`（内嵌 T 表 65 项+启动比对 ROM 漂移即炸；`--mode events` 门禁
  /`--mode state` 帧末差分反例留档：slot0/2/3 失配 106/143/79 且「静止但 d>0」231/780/944 ⇒ 帧末
  差分不可作内核口径）；删除 `tools/motion_recompute.js`（与 motion_verify 重复维护两份内核常量，
  由后者 `--mode state` 取代）与两个临时诊断脚本。
- 证据 `workshop/evidence/p5b6_rmove1_kernel_events.md`（复现命令、①②③ 读数、两处修复、共用
  $A4 字节证据、R-MOVE-2/3 待归因清单：整像素 reposition 组 s2/s3 Δx∈{256,−768,−2048,−2304}、
  slot0 亚像素残留 +1..+5、`$0316` 写手 7 站、`$9E38` 派发时机、状态 15 转态判定）。
- 纪律复核：零 Rust 改动（门链无需复跑）；JS 运行时零行为改动（idiom 只改 doc 字串）；sabotage 线
  未触碰；写集仅 workshop + specs + idiom doc 注释。
- 下批 **P5b7=R-MOVE-1 落地**（作用域仅「内核位移规则」：`kernel(θ,d)→(ΔX,ΔY)` + SX/SY 象限表 +
  T 表 65 项常量注 provenance；`trace.rs` 加 v3 字段/事件解析；`tests/model_vs_trace.rs` 解一条
  逐 T 事件比对 Δ 的测试。派发时机=R-MOVE-2、转态/清零=R-MOVE-3、外部写手=R-MOVE-2 明确排除）。

## 2026-12-09 P5b7：R-MOVE-1 落地批（运动内核位移规则，第一条运动侧 Rust 规则）

- **落地**：`crates/games/double-dragon-ii/src/motion.rs` —— `displacement(θ,d)→MotionDelta{x,y}`
  + `coefficients(θ)`（bit6==0 才对调）+ `quadrant(θ)=θ>>6` + `SINE_TABLE[65]`（provenance
  程序镜像 `$9EEF..$9F2F`，与 JS 侧 `motion_verify.js` 两份常量由该工具每次重读镜像比对锁死）
  + `QUADRANT_X_SIGN=[1,1,-1,-1]`/`QUADRANT_Y_SIGN=[1,-1,-1,1]`（四臂 (+,+) (+,−) (−,−) (−,+)）。
  分量 `=系数·d>>1`，单位=24 位坐标单位（`X=$80:$77:$A4`/`Y=$9B:$92:$89`），非帧末整数像素。
- **差分**：`tests/model_vs_trace.rs::model_matches_motion_kernel`（全 6000 帧不限窗口）
  **1822/1822 次实观测写回 Δ 与模型逐位相等（幅值+符号）**；并钉住三个见证计数
  （核入口 1623 / d==0 早返 712 / 写回 1822）与恒等式 `写回 = 2×(入口−早返)`，golden 变形即失败。
- **作用域纪律**：只承诺「给定 θ,d 的位移贡献」。**未**接进 `Game::tick()`——何时对哪个槽调用
  内核、谁装载/清零 d、状态如何转换均无 golden（R-MOVE-2/3），先接线等于凭空发明派发；
  `game.rs` 的 TODO 里显式记了这条理由。帧末坐标差分口径与被证据列出的 104 处非内核写手一律
  排除在规则外（差分对象是变换件事件，不是帧末坐标）。
- 契约侧：`specs/gamediff/README.md` v3 节新增「规则 R-MOVE-1」小节（公式全文+落地位置+差分读数
  +明确排除项）；crate README 现状节同步（R-PAD-1 与 R-MOVE-1 双 ✅、纪律补「一次一条」）。
- trace.rs 新增 v3 读取面：`read_motion_trace`/`MotionRow`（ang/dist/xfrac/y3 逐槽）/
  `MotionEvent::{Kernel,Transform}`（`mev` 严格解析，畸形 token 直接报错而非跳过）/
  `default_trace_v3_path`（env `DD2_TRACE_V3`）。
- 门链：`cargo fmt --check` 过、`cargo clippy -p double-dragon-ii --all-targets` **0 警告**、
  `cargo test -p double-dragon-ii` = lib 5 + model_vs_trace 2(挂 1 ignored) + trace_golden 6
  **全绿**（基线 5 挂 1 → 13 挂 1，只增不减）。
- 本批零 JS 改动（v3 golden 与采集器沿用 P5b6 入库版本，逐字节未动）；sabotage 线未触碰。
- 下批 **P5b8=R-MOVE-2 取证**（`$0316` 写手 7 站归属 + `$9E38` 派发时机：谁在何帧对哪个槽调用、
  节拍来源；候选口径=已证 `slot_restart_tail_81f2` 表装载 / `state15_init_8d91` 清零 /
  `ret$8067` 七槽派发链）；取证闭合前 R-MOVE-1 保持「自由函数不接线」。

## 2026-12-09 P5b8：`$0316` 参数生命周期全带普查批（R-MOVE-2 取证，零规则落地）

- 目标=把 R-MOVE-2 拆成三条独立链（写手是谁 / 参数从哪来 / 什么条件决定写入或停写），本批先看前
  两条能否在**全带 7 槽 × 6000 帧**上闭合。
- 工具：`workshop/tools/motion_probe.js` 新增 `--mode param`（按**地址**捕 `$0316..$031C` 写入，
  opcode 长度反推指令起始址、bank、caller、该槽状态字节，`--json` 导出）；新增离带分析器
  `workshop/tools/motion_lifetime.js`（A 探针↔golden 互校 / B 段生命周期 / C 派发节拍）。
  **坑（已注进工具）**：指令字节必须走 `rom_image.js` 镜像读——运行时 RAM 的 PRG 被 `erase` 抹成
  `$FF`，用 `mem[]` 取字节只会拿到 `ff`（初版因此把写站全打成 `?`）。
- **通道自证**：写手普查（bus.write 通道）vs v3 golden 帧末 `dist` 采样（帧末钩子通道），
  **41972 个(帧,槽)失配 0**。
- **写站全表 19 站 / 879 次写入 / UNPROVEN = 0**（每一次 d 变化都落在已证例程 span 内，caller 除
  开机填充外全是 `ret$8067`）⇒ **「写手是谁」「参数从哪来」两条链在全带闭合**，无隐式递推。
  主装载 `ph$8204 slot_restart_tail_81f2`（表 `$8240[$BF,x]`→2/4）；状态 handler 直接装载
  `pose7scale_b_8803→3`（滑行，P5b5 只记了地址、本批命名）/`pose7scale_a_87bf→2`/
  `knockback_state19_8e4c→3`（击退）/`slot_init_tail_b_83ad→4`（入场）；`slot_timer_preset_825c`
  与 `ph$8204` 构成同槽 **2↔5 交替赋速**；清零站 = `state15_init_8d91`/`state26_gate_876b`/
  `slot_stream_arm_8c86`/`anim6..9` 各族/`state06_watch_9247`；`ph$1fd7b`(b7) 属开机 RAM 填充不入规则。
- **勘正 P5b5 一处表述过头**：衰减尾 `ph$81ce` 724 次执行中 **664 次是 `00→00` 空写**，真折半非零
  仅 60 次（`02→01`×32、`01→00`×28）⇒ P5b5「从未折半过非零 d」是**窗口局限**不是全局性质；
  但「逐帧衰减」模型依旧不成立、滑行与衰减尾无因果关系（裁定不变）。
- **段生命周期**：55 个非零 d 段；24/55 严格恒值；27/55 全程未经衰减尾；装载/清零站分布全表入证据。
  ⇒ 「装载一次性、段内恒定」须收窄为：**d 是 handler 维护的保持量**，可被具名 handler 再赋值、
  可被衰减尾折半，**不存在按帧自动递推**。段内核派发合计 **911 = v3 golden K(d>0) 总数**（段模型无遗漏）。
- **派发节拍未闭合 ⇒ R-MOVE-2 本批不命名**：间隔分布 `{2:520, 1:167, 3:164, 57:2, 58:1, 93:1, 402:2}`、
  奇偶 `{奇653, 偶258}`、逐帧派发段 **0/54**；且有 **d 非零却 440 帧仅 20 次派发**的段
  （`s2 f3995→4435`）⇒ **`d≠0 ⇏ 运动`**，闸门独立于参数。
- **销账**：P5b6 待归因清单里的「`$0316` 写手 7 站」由本批 19 站普查（UNPROVEN=0）关闭；
  R-MOVE-2 剩余问题改为**派发闸门**。
- **随批勘正（仅文档/注释）R-MOVE-1 的验证分工口径**（回应「测试覆盖的是变换件事件而非完整调用关系」）：
  契约 v3 节 / crate README / `motion.rs` 头注 / 测试文档注释四处写清——**JS 侧**
  `motion_verify.js` 验证 K↔T **调用配对**（同槽、θ/d 相符、新 K 到即收口、`K(d>0)` 恰配 2 个 T），
  **Rust 侧** `model_matches_motion_kernel` 只验证**给定 θ,d 时的数值律**（不独立复核配对，串位由
  JS 门禁捕获）；并钉住推论边界 **R-MOVE-1 数值正确 ⇏ Rust 已能复现行走/滑行**（还需 R-MOVE-2/3）。
- 证据 `workshop/evidence/p5b8_motion_param_lifetime.md`（复现命令、A 互校、19 站全表、55 段、
  节拍分布、销账与分工口径）。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过（`--all` 只报 sabotage 在途文件的 diff，
  **不代其格式化**）、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `test -p double-dragon-ii` = lib 5 + model_vs_trace 2(挂 1) + trace_golden 6 = **13 通过 1 ignored**
  （与 P5b7 基线逐项相同）。
- 纪律复核：零规则落地、零运行时行为改动（JS 只动 `workshop/tools/*`，idiom/机器层未动，
  v1/v2/v3 golden 未重生成）；Rust 侧仅文档注释；sabotage 线未触碰（其 `lib.rs`/
  `semantic_routines.rs`/`routine_equiv_tests.rs` 在途改动未 stage）；写集仅 workshop + specs +
  double-dragon-ii 文档注释 + HANDOFF。
- 下批 **P5b9=R-MOVE-2 剩下半条链（派发闸门）**：把「哪些帧对哪个槽跑运动内核」与已证节拍三件套
  对齐——`$07C8,x` 节拍、`$07CB,x` 步长（LSB=方向）、`$07BF/$07C2,x` 幅值、`$0730,x` bit4（步进允许）/
  `$0728,x` bit5（步进置位）、状态字节 `$6C,x`。**先离带**用 v2/v3 golden 已有的
  `beat/step/sacc/smag/mflg/sflg` 字段做相关性筛（v3 的 K 事件流即标签），再用 `motion_probe.js`
  定点取闸；闭合前 R-MOVE-1 保持自由函数不接线。R-MOVE-3（行走/滑行/state15 转换条件与 x=63 因果）
  另批，不混入。

## 2026-12-09 P5b9：运动内核派发＝状态向量路由取证批（候选模型，零规则落地）

- 批次性质=**取证 + 观测口径勘正 + idiom doc 勘正**，HEAD 起点 P5b8 `c390301`。**不命名 R-MOVE-2**：
  「谁在何帧对哪个槽调用 `$9E38`」从相关性猜测换成可复算的控制流模型，但帧级放行条件未取证。
  Rust 侧**零代码改动**（R-MOVE-1 仍是不接线的自由函数），候选模型只写进证据文档。
- 复现：
  `node tools/motion_probe.js --mode route --frames 6000 --win 3227-6000 --json /tmp/route5.jsonl`
  → `node tools/motion_route2.js --events /tmp/route5.jsonl`（执行流配对/L2/缩放因子）
  → `node tools/motion_route.js --events /tmp/route5.jsonl`（逐 handler 对照 + 与 golden mev 互校）。
  取样点全是**决策时刻**：`ph$08058` 扫描环体入口 / `ph$08057` 帧级门 RTS 支 / `ph$080ad·$080b0·$080b7`
  动画器派发 / 7 个运动 handler 入口 / `ph$09e38` 内核入口（6 层栈回溯且每层记 `physOf`，用来分开
  bank2/bank6 同名异体）。
- **控制流链（逐字节）**：`$8000 JMP $800E` → `stage_gate_e8bit_800e`（`$C1==#$11`、`$3E` 负、
  `$4C&$C0==#$C0`、`$0420==0` 四判定 + `$0643 CMP #$0F BCS $8048`）→ `$8048`（`$04A5 AND #$03`
  `CMP #$03 BEQ $8058`）→ `slot_scan_8058`（`$003C,y` 负且 bit5=0 才 `JSR $80AD`）→
  `slot_animator_jmpi_80ad`（`$19`=槽 ⇒ **单条 ASL ⇒ 索引=2×($43,x&$7F)**）→ 查 `$80CA` 表 → `JMPI`。
- **`$80CA` 向量表实为 128 项×2B**（`$80CA..$81A9`，静态逐项抽取 128/128 全落已证例程；旧注「16 项」
  /b88「40 项」是当年登记口径不是表长）。**缩放因子勘正**：`ph$080b9` 只有一条 `ASL A`(0A) ⇒
  `2×($43,x&$7F)`，旧注 `$43,x<<2` 错；动态反证 1613 次「路由选择子→实际进入 handler」逐项与
  `表[idx]` 相符、**0 例反证**（另 7 次因跨帧长链无路由配对）。idiom `entities.js` 4 处 doc/注释已勘正。
- **M（含运动尾的 handler 索引）= {0:`$81CA`, 1:`$81F2`, 2:`$825C`, 8:`$83AD`, 26:`$87BF`,
  27:`$8803`, 56:`$8E4C`}**，由 K 的 6 个 JSR 站点（`ret$81ed/823b/8278/87fe/83e6/9fc7`）反查向量表
  得到，非人肉认定。`JSR $9E38` 全 ROM 共 **27 站**，本带只 6 站活跃 ⇒ 规则表述必须带作用域限定。
- **L1 集合恒等（按执行流顺序，主证）**：M 内路由 1620 = K 1620 = 成功收口 1620；误报（K 无路由开启）
  0、漏报（M 内路由未收口）0、流尾未收口 0。7 个 handler 入口计数 `721+612+113+20+42+48+64=1620`
  逐项相等。负对照：路由到 M 外 handler **741 次零内核调用**（idx 25/13/45/18/61/24/51/21/23/22/20/75…）。
  与 golden 互校：probe 的 K 多重集 1620 vs v3 `mev` K 1620，**双向缺失 0**（compiled 钩 vs 采集器钩，
  两条独立通道）。
- **L2 d 与调用资格解耦（提交前复核勘正过表述，最终口径如下）**：
  ① **内核入口 d==0 仍被调用 = 709/1620**（d>0=911；与 P5b6/7 全带 712 差 3=窗口 f3227 之前 3 次）
  ⇒ 「先判 d 再决定是否调用内核」直接不成立；
  ② 路由时刻 d==0 的配对 = **735/1620**，其中进 handler 后装载成 d>0 的只有 **54**
  （`slot_restart_tail_81f2` 45 / `knockback_state19_8e4c` 3 / `pose7scale_b_8803` 3 /
  `pose7scale_a_87bf` 3），其余 **681** 带 0 进内核空跑（`slot_decay_tail_81ca` 661 /
  `slot_init_tail_b_83ad` 20，与 P5b8「衰减尾 664 次 `00→00` 空写」同一形态，口径不同不做数值相等断言）
  ⇒ **净结论：d 既不决定路由也不决定调用，只决定内核内部早返还是真算**。
  （初版把①②串成「735 次装载后调用」的因果句，属过度表述；工具打印与证据文档 §5 已同步拆开。）
- **两处观测口径勘正（教训入库）**：① 6502 栈第 k 层返回址在 `SP+1+2k / SP+2+2k`，早期写错把每层
  地址错位成假站点（`ret$3b21` 等），差点误判成「第二条进入通道」；② **帧桶配对对这条链不成立**：
  `machine.frame()` 在 `ppu.frameEnded` 交还 CPU，一条链被切进两帧（有路由的帧 910 > 有扫描环的帧
  787；按帧桶产生 28 例假失配=13 相邻帧/8 同帧异槽/7 仅 handler 入口），改执行流顺序后全归零——
  与 P5b6「T 事件按 RTS 帧归桶」同机理，**凡长链跨 vblank 都不能用帧桶**（已写进契约 v3 节边界条 6）。
- **契约 v3 节新增边界条 5**：`$43,x`/`$003C,x`/`$80CA` 选择不在 v1/v2/v3 字段里 ⇒ 「本帧该槽会不会
  调内核」目前只能由带内探针流验证，**不能**用 golden 逐帧配对验证。
- **零行为改动自证**：`idiom/entities.js` 只改 4 处 doc/注释；v1/v2/v3 三份 golden 各 6000 帧重录后
  `diff -q` 与入库版**逐字节全等**（本批实测 v3：`/tmp/chk_v3.jsonl` 6000 行、2750505 字节全等）。
- **未闭合 → P5b10**：① **帧级放行条件**——带内扫描环只跑 787 次 / f3227 起 2773 帧，且 `ph$08057`
  命中 **0** 次 ⇒ 此前「`$04A5&3==3` 是帧级闸门」降级为未证，真正限制在 `$8000/$800E` 上游
  （`$C1/$3E/$4C/$0420/$0643` 五判定与 `$0643` 计数支路）；② `$003C,x` 的「同 `$43,x` 同 d 变扫描门」
  正反对照未做；③ **干预实验**（定点改写 `$43,x`/`$003C,x` 看派发随预测改变，因果层第三格，
  只用于定机制不入 golden）；④ `$8E4C→$9FBF`、`$83AD→$83DE` 两跳中间分支未逐条核。
  命名前须补：候选派发模型 → 帧级门取证 → 正反对照 → 干预实验。
- **可独立保留的顺带结论**：滑行 `d=3` 是**状态转换时一次性装载**（`ph$8812` 全带仅写 3 次，而
  `pose7scale_b_8803` 入口被进 48 次），后续由 handler 重入维持执行，不是每帧重新赋值。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过（**不用 `--all`**：sabotage 在途文件有 fmt diff）、
  `cargo clippy -p double-dragon-ii --all-targets` **0 警告**、`cargo test -p double-dragon-ii` =
  lib 5 + model_vs_trace 2(挂 1 ignored) + trace_golden 6 = **13 通过 1 ignored**（与 P5b7/P5b8 基线一致）。
- 纪律复核：零规则落地、零运行时行为改动、golden 未重生成入库；sabotage 线未触碰未 stage
  （其 `lib.rs`/`semantic_routines.rs`/`routine_equiv_tests.rs` 已由该 agent 自行提交为 `5346b37`）。
- 下批 **P5b10**：帧级放行条件取证（`$8000/$800E` 调用者与五判定）+ `$003C,x` 扫描门正反对照 +
  定点干预实验；候选派发模型在此之前一律不写成规则。R-MOVE-3（状态转换条件与 x=63 因果）仍另批。

## 2026-12-09 P5b10：帧级门与槽级扫描门取证＋定点干预批（取证，零规则落地）

- 证据文档：`workshop/evidence/p5b10_frame_gate_and_scan_gate.md`（复现命令、全部实测计数、工具口径自查、
  证据三层归类表、未闭合清单都在里面，接手者**先读它**，不要重算）。
- **帧级门**（bank2 `ph$0800e`，窗口 f3227-6000=2773 帧）：链进入 **787** 次（每进入帧恰 1 次），其余 1986 帧
  完全不进入；**787 次全部走「判定1 `$C1!=$11` → `BNE $8058`」落穿扫描环**，`$8048`/intro/`$8057` 三条支路
  **0 次执行** ⇒ 「`$04A5&3==3` 是本链帧级闸门」在本带**不可用**（那条支路没跑过，idiom 静态描述本来就对，
  错在我此前的口头总结）。进入间隔 `{1:111,2:562,3:111,402:2}`，`$04A5` 在相邻进入之间**恰好 +1**(784 次 1、
  2 次回绕) ⇒ **`$04A5` 是逻辑 tick 计数，不是视频帧计数**；tick ≈ 每 1–3 视频帧（多为 2）。
  入口第 0 层 caller 唯一 `ret$fc4e@ph$1fc4f`；跳板表：`ph$1fc34`(bank#5→$8003) **2773=每帧**、
  `ph$1fc43/$1fc74/$1fc92`(bank#2) 与 `ph$1fc83/$1fc52`(bank#4) 各 787、`ph$1fc20` far 包装 59。
  **栈口径教训**：跳板体 `LDA $BFFF/PHA` 多一个单字节 ⇒ 按「每层 2 字节」往上数会错位拼出假址
  `ret$c206`（ph$1c204 实为 `INY`），差点误判「第二条进入通道」；现在只读第 0 层＋记 `raw`，上层靠直挂跳板入口。
  **bank6 log$8000 区不是本链拷贝**（是数据＋自己的双槽循环）⇒ 每条结论必须写明 phys bank 作用域。
- **槽级扫描门** `ph$0805a-$806a`：`slot_read=5509=7×787` ✓、`skip_bit7=3148`、`skip_bit5=`**0**（bit5 半条门
  带内**既无正例也无反例 ⇒ 不可证**）、`route_call=2361`；s0/s2/s3 bit7 恒 1、bit5 恒 0，s1/s4/s5/s6 恒被挡。
  以 (handler∈M,d) 为键：有放行样本 30 键、有阻挡样本 4 键、**同键兼具 0** ⇒ 带内 `$003C,x` 与槽号完全共线，
  **自然正反对照不可得**，观测证据到此为止。
- **定点干预（因果层第三格，首次做到）**：基线 route 2361/skip7 3148/K 1620(d>0 911)，跑两次
  **route/skip7/K/snap 逐字节相等**（可复现性自证）。A f3229 s2 清 `$003C` bit7 ⇒ route **1→0**、K **1→0**、
  skip7 **0→1**；B f3231 s3 `$43→25`(非 M 的 `$876b`) ⇒ route **1→1**、K **1→0**（扫描门未动、路由照常、
  内核消失）；C f3229 s1 置 `$003C` bit7 ⇒ route **0→1**、K **0→1**(d=0 θ=0 早返)、且**全程 2773 帧 × 7 槽
  x16/y16 帧末读数与基线全等**（零下游效应）。三次干预**同帧其余 6 槽 route/K 逐槽相等、BEFORE 类差异 0**
  ⇒ 单变量性成立。C 的控制条件按上一轮要求补齐：基线里 s1 在 f3229 **就被扫描环读到过**（skip7 有事件），
  不是「没进扫描环」的假反例。⇒ 三条因果读数：bit7 门控路由（双向）、选中 handler 决定是否调内核、
  d 只决定内核内早返还是真算（作用域限定在这一条带上的这三处）。
- **本批自查修正五处工具口径（都实际影响过读数，务必保留这段）**：① 同进程连跑 baseline+A+B+C 时
  `enableCompiled` 编译链在多 Machine 下互相挂钩，基线事件数组被追加(2361→5084) ⇒ 首轮读数作废，改成一进程
  一 Machine ＋ dump/compare 两步；② `BPL` 测 **N 不是 Z**，原 `skip7` 用 `cpu.z===0` 统计的是「$003C 非零」，
  修正后 baseline `skip7=3148` 与 gate 模式 `skip_bit7=3148` **跨工具相等**（新增一条互校）；③ 多重集差异元素是
  字符串 `"f:s×n"`，`cls(x[0])` 取到首字符 ⇒ 帧号恒 3、全部误判「分叉前」；④ clobber 要与**干预写入的 post**
  比而不是 pre，否则把干净的 A/C 误标为不可归因；⑤ B 的还原点从 `ph$806a` 迁到**被选中 handler 入口 `ph$876b`**
  （旧还原点会覆盖 handler 自己写回 `$43,3=$99` 那次真实写入，clobber 1→0）。附带观察**不作结论**：`$43,x` 是
  handler 自更新的量，那次自更新保留低 7 位仍为 25 而置了 bit7，bit7 语义未取证。
- idiom 仅加注释：`idiom/scenemode.js` 的 `stage_gate_e8bit_800e` doc 后补带内动态与「闸门方向」勘正。
  **`doc` 字段全仓无消费者**（`grep -rn "\.doc\b"` 于 idiom/boards/build 工具为空）⇒ 零运行时影响，故未重录 golden。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`cargo clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = lib 5 + model_vs_trace 2(挂 1 ignored) + trace_golden 6 =
  **13 通过 1 ignored**（与 P5b7/P5b8/P5b9 基线逐项相同）。本批 Rust 侧零改动，`Game::tick()` 不连接。
- 纪律复核：**候选派发模型仍不命名 R-MOVE-2**；R-MOVE-3（状态转换与 x=63 因果）另批；
  sabotage 未触碰未 stage（工作区里 `sabotage-semantic/**` 的在途改动属该 agent）。
- **下一批 P5b11（按序）**：① 对 **bank7 log$EC00–$ECFF**（caller `phys$1ed9f/$1edc0/$1edc3`，每帧那条是
  `ph$1fc34`）做决策时刻探针，回答「谁决定 1/2/3 帧 tick」——这是 R-MOVE-2 命名前的最后一个大缺口；
  ② `$003C,x` **bit5** 若要取证须换观测带或另找场景，本带已确认零样本；③ 若继续做干预，保留
  「一进程一 Machine ＋ dump/compare ＋ BEFORE/after 归类 ＋ clobber 检查」这套口径，
  冒烟测试**别再用 `--frames 600 --win 3227-3400`**（帧号永远进不了窗口 ⇒ 全 0，本批踩过）。

## 2026-12-09 P5b11：逻辑 tick 调度取证批（取证，零规则落地）

- 证据文档：`workshop/evidence/p5b11_tick_scheduler.md`（复现命令、口径勘正四条、静态调度表、带内恒等式、
  四组干预、P5b10 疑点消解、未闭合清单都在里面，接手者**先读它**，不要重算）。工件
  `workshop/tools/motion_tick.js`（事件流）/`motion_tick2.js`（离带分析 [A]-[H]）/`motion_tick_iv.js`（干预＋compare）。
- **调度结构（bank7 phys 页 0x1E000）已闭合到指令级**：`$FFFA` NMI 向量 = `$FF60` **按 `$EC` bit7/bit6 三向分发**
  （A `$EB50`/1780 次、B `$EB6E`/1266、C `$EB9B`/2775、`$FF71` 不记账支 67；taken 逐支与静态吻合），
  **分析窗 f3227–5999 100% 走变体 C**；三个变体各自 `INC $F1` ⇒ `$F1`=「本圈见过几次 NMI」。
  主循环 `$ED88` 圈头清 `$F1` → `$ED94 BMI $EDD6`（**`$35` bit7 ⇒ 快道，跳过整段 tick 内容**）→ 14 段服务链内含
  `$EDC0 JSR $FC43`(bank#2→$8000 = 本运动链) → `$EDD6 JSR $E247`（两道都走）→ **`$EDD9` 等待环
  `LDA $F1/CMP #2/BCC` 自环** → `$EDE9` 让位门 `INC $04A5` → 三道键位门 → `$EE04 JMP $ED88`。
- **带内恒等式**：① **tick(圈) = 2 视频帧，1386/1386 无一例外**（head 1388、tickinc 1387、冷支 `$F1>2` 执行 **0** 次
  ⇒ 工作量从不溢出）；② **`$04A5` = tick 计数**（带内唯一写手 `INC $EDF2`，2774 事件=2×1387 RMW，逐圈 +1 违例 0）；
  ③ 链圈 787 / 快道圈 600 **完全互补**，闸门是 **`$35` bit7（暂停）**，判定时刻 `$35` 只有 0 与 `$80` 两值；
  ④ 快慢道**成段**、除首段外**每段恰好 200 圈**（慢 f3227..3999(387)｜快 f4001..4399｜慢 f4401..4799｜快 f4801..5199｜
  慢 f5201..5599｜快 f5601..5999），翻转 5 次全在 `STA $35@log$EEF8`（f4001/4401/4801/5201/5601），输入 =
  `$E0 bit4` AND `$063F bit7`，与 tape 的 **Start** 键重合 ⇒ **快慢道交替 = 按 Start 暂停/恢复，不是帧相位机制**；
  ⑤ **`$04A5` 在暂停段照常 +1**（每段 Δ`$04A5` = (圈数−1) mod 256，6/6 全 ✓）⇒ **暂停只冻结 tick 内容，不冻结 tick 计数**；
  ⑥ 独立佐证：快道段 350 帧内 7 槽 x16/y16 帧末读数**零变化**（慢道段 354 次变化）。
- **P5b10 三个疑点全部消解**：1/2/3 帧间隔 = 2 帧 tick + 入口相对圈头的**相位**（入口在圈内第 0 帧 657/第 1 帧 131，
  相位差 −1:103/0:581/+1:103）；**402 帧缺口 = 200 圈连续暂停**（2×200+2）；787 vs 788 是端点（`--win` 右开，
  多出的是 f5599 那一次，f5601 起进暂停段）。**即时复算 P5b8 的「s2 f3995→4435 共 440 帧只派发 20 次」**：
  同窗链圈只有 **21** 个（暂停前 3 + 暂停后 18）⇒ 该异常属**暂停段**，不再是派发闸门的证据（逐 K 精确对齐留 P5b12）。
- **四组定点干预（因果层第三格，BEFORE 差异全 0、clobber 全 0）**：**F2** f3300 圈等待环入口 `$F1←2` ⇒ 自旋 827→**0**、
  跨度 2→**1**、其后 1350 圈整体提前 1 帧而跨度仍全 2、chain 逐圈不变 ⇒ **tick 周期 = 「等两次 NMI」，帧相位浮动**；
  **FM** f3300 的 NMI 在 `INC $F1` 之前减 1（本次不记账）⇒ `$F1@wait` 1→0、自旋→**3950**、跨度 2→**3**、总圈 −1、
  其后整体推后 1 帧 ⇒ **一次 NMI = tick 的一个时间单位**（次生：chain 不同的 5 圈恰是 5 个段边界圈，段长仍恒 200 圈
  ⇒ 翻转驱动按**圈**推进）；**SP** f3299 慢圈 `$35←$80` ⇒ fast 0→1、**chain 1→0**（入口 788→787）、其后逐圈全等；
  **SM** f4099 快圈 `$35←$00` ⇒ fast 1→0、**chain 0→1**（入口 789，快道段内首次出现入口）⇒ **`$35` bit7 单独决定本圈是否调运动链**（双向闭合）。
- **口径勘正（都实际影响过读数）**：① 主循环被编译成一整个 JS 块 ⇒ `cpu.compiled[ph]` 钩在 `$ED88/$EDD9/$EBF7`
  **一次都不触发**，必须包 `cpu.onEnd`（编译块每指令末尾经 `c.edge()→onEnd`）；`onEnd` 的 `cpu.pc`=下一条待执行址
  =**决策时刻**，`bus.write` 里 `physOf(cpu.pc)`=**写后 PC**，**RMW 一次执行发两条写**（核对 `ph$1ebf9` 5550=2×2775）；
  ② 带内 `mmc3.prg=[4,5,14,15]` ⇒ `phys=0x10000+log(log≥$C000)` **只在此带成立**，`disph.js` 的 `p2log` 把
  `ph$1exxxx` 印成 `$axxx` 对 `$C000` 窗不适用；③ taken 判据按类型 + 挂点 opcode 自检（`$EDE9`=`ad a5 04` 非 `a5`）；
  ④ 栈先写后减 ⇒ 第 k 层 `SP+1+2k`，自检 `tramp_fc43` 第 0 层 = `ret$edc2@ph$1edc3`（带内 788/788 ✓ ⇒ 无第二条进入通道）；
  ⑤ 分析器 `[E]` 的 Δ`$04A5` 直接相减印出 −126/−57 假负数 ⇒ 改按字节回绕并对照 (n−1) mod 256；⑥ NMI 分发器旧注把
  「BVC 命中」写成了去 `$EB9B`，实为 `$FF64 BVC $FF69 → $EB6E`（动态 taken 1266/2775 佐证），两处注释随批勘正。
  **`$04A5` 有带外第二个写手** `$F436 INC`（`ph$1f437`，1266 次，f1434..2699，属另一模式循环）⇒ 「唯一写手」限定本带。
- 门链（Rust 侧零改动，跑门链只为出证据）：`cargo fmt -p double-dragon-ii -- --check` 过、
  `cargo clippy -p double-dragon-ii --all-targets` 0 警告、`cargo test -p double-dragon-ii` =
  lib 5 + model_vs_trace 2(挂 1 ignored) + trace_golden 6 = **13 通过 1 ignored**（与 P5b7-P5b10 基线逐项相同）。
- 纪律复核：**候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接**；本批所得属**调度层**，与
  槽扫描规则(P5b10)/运动派发规则(P5b9)/运动数值规则(R-MOVE-1) **分四层**写，**调度器不并入 R-MOVE-2**；
  golden/v3 契约/idiom 全未动（本批无需勘正 idiom）；sabotage 未触碰未 stage。
- 未闭合（详见证据文档 §8）：带内只证到 NMI 变体 C；`$E0 bit4`→暂停翻转只有高置信相关性（未干预）；
  `$003C,x` bit5 仍零样本；带外两种模式循环（变体 A/B、`$F434` 递增者、bank#4 跳板）只登记；
  本事件流不含 K/T，调度层与运动层尚未按同一 tick 轴合并。
- **下一批 P5b12（按序）**：① 把 `motion_probe.js`(route/gate) 的 K/T 事件与本批 tick 事件流按**同一 tick 轴**合并，
  先把 L1 集合恒等**从帧轴迁到 tick 轴**重做一遍（今后谈「派发节拍」必须用 tick 而非视频帧）；
  ② 逐 K 复算 P5b8 那条 s2 段（差的那 1 次是端点取舍还是该圈未路由）；③ 若要给「Start=暂停」补因果，
  单变量干预 `$E0` bit4 并检查 `$063F`/其他 `$E0` 位是否被连带改动；④ bit5 需换观测带且确认新带覆盖两种状态。
  **R-MOVE-2 仍不命名。**

## 2026-12-09 P5b12：tick 轴派发取证 + 记录器口径勘正批（取证，零规则落地）

- **要回答的两条**（P5b11 遗留）：① 把 L1 集合恒等**从帧轴迁到逻辑 tick 轴**重做；② 逐 tick 复算
  P5b8 的 s2 段悬案。实际产出还多一块：**取证工具自身的计数口径被推翻重来**（先修量具再谈数）。
- **本批性质＝取证 + 工具口径修正**。Rust 侧零改动、**候选派发模型仍不命名 R-MOVE-2**、`Game::tick()`
  不连接、三份 golden 未重录、v3 契约与 idiom 未动。写集＝`workshop/tools/motion_tick_k.js`（新）、
  `tools/motion_tick_k2.js`（新）、`tools/motion_tick_iv.js`（加 E4/E5/E6）、`evidence/p5b12_tick_axis_dispatch.md`。
- **口径勘正七条（详见证据文档 §2）**：
  ① `cpu.onEnd` 的观察序＝已执行指令序**右移一格**，对"例程入口"只是**声称**：`JSR $9E38` 一执行完
     就声称一次，若此刻被 NMI 抢占则声称与实际执行分离。三口径实测（全带 6000 帧）：声称 1626 /
     `compiled` 派发 1623 / 真执行（观察序列 `9e38→9e3a`）1623，重入 0 ⇒ **以 `cpu.compiled[ph]` 被派发
     为运动层唯一口径**（与 motion_probe 同机制），`onEnd` 只留给调度层。
  ② 差的 3 例后续观察一律 `ff62→ff64→ff66→eb9b`（NMI 三向分发变体 C）。
  ③ **`$FF60`（NMI 向量装载后的第一条指令）在 onEnd 通道上永远不可观察**（实测 0 次）⇒
     中途"双 K 之间没有 nmi_vec 事件"的否证无效（拿必然为空的挂点当证人）；看 NMI 要挂 `$FF62`。
     P5b11 挂的本来就是内层址，其结论不受影响。
  ④ 初版幻影守卫判据（pc 相同 且 `trInstr+intInstr` 未变）在编译模式下退化：`edge()` 只 `cmpEdges++`，
     `trInstr/intInstr` 只在 `tr()`/解释器路径 +1，本局 `blocks=null` ⇒ 判据恒等于"pc 相同"，命中 0；
     已删，改为把「声称−派发」差值当常开诊断打印。
  ⑤ 该差值必须先筛 `phys===log`：不筛时 `route` 虚高 +2133（=同名异体 `ph$100b7` 的 2131 次）；
     筛后本带 `{ring:4,scan:2,enter:5,route:5,H1:1,K:3,H0:1}`。
  ⑥ 分析器 route 互校键误用 `e.h&0x7f`（probe 的字段名是 `hand`）⇒ probe 侧全算成 `h0`，
     凭空 1640 例假差异；改 `e.hand` 后两侧多重集**双向缺失 0**。
  ⑦ 链圈必须排除窗口处的 partial 圈：否则 `scan=7×链圈`/`ring=链圈` 假失败，且 [D] 凭空多出
     7 个"未扫描"样本（5516→5509）。
- **tick 轴结果**（窗 f3227–5999）：恒等式 `Σhandler=721+612+113+20+42+48+64=1620=K` ✓、
  `K=K0+Σ臂=709+911=1620` ✓、`scan=7×787=5509` ✓、`ring=787` ✓；与 motion_probe 独立跑 K/route
  多重集双向缺失 0。**L1 在 tick 轴成立**：路由∈M=1620、路由∉M=741、K=1620、双向缺失 0、
  K 落非链圈 0（暂停圈零内核调用）、caller 全归 6 个 JSR 站。
- **派发节拍 = 每 tick 一次**：K(d>0) 的 tick 间隔压倒性为 1（s0 193/212、s2 321/342、s3 337/359），
  大间隔全是暂停段/状态边界 ⇒ P5b8 的"1/2/3 帧节拍"确认为帧相位假象。
- **(链圈,槽) 裁决表** 5509 样本：bit7 挡 3148 / 有效运动 911 / 路由到非运动 handler 741 /
  调内核但 d=0 早返 709 / 反例 0；`d>0` 却无有效运动 186 = 非运动 handler 158 + 早返 28。
- **s2 悬案闭合**：f3995..4435 内 s2 只有 **21 个链圈** = 20 次有效运动 + 1 次"扫描时 d=1、
  到内核入口已被 handler 清成 0 ⇒ 早返"（lap605/f4435）。不是派发闸门变慢。
- **`$81CA` 折半逐例直证**：caller=`ret$81ed` 的 **721/721** 例满足 `d_K = d_scan>>1`
  （2→1 32 例、1→0 28 例、0→0 661 例）；其余五站基本透传，但有成批 `d_scan=0→d_K>0`
  （`ret$823b` 32 例 d=2、13 例 d=4…）＝**handler 在内核调用前自己装载距离**。
- **调度层新增三组干预（快慢道翻转的因果层）**：判定=圈头服务 `$EEE7 LDA $E0 / AND #$10 /
  $EEED LDA $063F / BPL 出口 / $EEF6 EOR #$80 / $EEF8 STA $35`；基线带内 `$063F` 只取 0/`$80`
  （慢道段恒 `$80`），5 个翻转圈 `$E0` 全为 `$10`。
  **E4** f4001 判定时刻清 bit4 ⇒ 该圈 fast 1→0、chain 0→1，**翻转取消**（5 次→4 次，其余 4 次圈号不变、
  `$35` 值整体反相），链入口 788→**988（恰好 +200 圈＝一个段）**，而**每圈起始帧/跨度/总圈数全不变**；
  **E5** 同一时刻同长度**置 bit5**（真正的写入对照）⇒ 每圈表逐圈全等、x16/y16 全程零差异、翻转照常；
  **E6** f3299（基线 `$E0=$00`）置 bit4 ⇒ 翻转**提前**到 lap37/f3299。BEFORE 类差异 0、clobber 0。
  ⇒ 在 `$063F bit7` 恒成立的带上，**`$E0` bit4 于 `$EEE7` 判定时刻是翻转的充要输入**（不再是相关）。
  顺带：E5 首版写"清 bit5"时 `$E0` 只有 bit4 置位 ⇒ 空写，那版退化成第二个 baseline；已改"置 bit5"
  并给工具加 `n/writes` 记账，空写以后 `writes=0` 直接看穿。
- **未闭合**：bit5 零样本；带外两种模式循环；`$E0` bit4 的**来源**（NMI 手柄锁存→bit4 的编码）未取证；
  派发率逐段下降（1.54→1.05→0.51）未解释（属 R-MOVE-3）；"路由到非运动 handler 且 d>0"的 158 例
  其 handler 领域含义未归属；IRQ 支路与 `$FF71` 不记账支路未测。
- **下一批建议**：① R-MOVE-2 若要落地，缺的不是更多相关性而是**参数生命周期表**（`$0316` 的
  装载/折半/清零 × caller × 状态），本批的 `(caller, d_scan→d_K)` 粒度可直接当骨架；
  ② 或转 R-MOVE-3（状态转换与 x=63 因果）；③ bit5 换观测带。**调度层与派发层不合并命名。**
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b11 基线逐项相同）；
  **sabotage 未触碰、未 stage**（其 `semantic_routines.rs` 工作区改动是另一 agent 的）。

## 2026-12-09 P5b13：运动距离参数 `$0316,x` 来源与生命周期取证（取证，零规则落地）
- 题（用户为 P5b13 指定，替代原"换带"计划）：对带内每个 handler 回答**它从哪取 `d`、什么条件下改 `d`、改完流向哪**。
  观测带不变（tape_play1 f3227–5999 = 2773 帧 / 1387 tick / 787 链圈），便于与 P5b9–P5b12 逐数对账。
- 新工具三件：`tools/paramlife_static.js`（静态层：`$80CA` 向量表取 128 个 handler 入口、扫 ROM 得 57 条
  `$0316,x` 写指令、线性反汇编追 `A` 的最后定义者判值来源、`LDA $43,X/BMI` 判 bit7 一次性闸门）、
  `tools/motion_paramlife.js`（事件流：调度层 onEnd 给 lap + 运动层 compiled 派发口径 + **128 个 handler 入口全挂钩**
  + `$0316,x`/`$43,x` 的 bus.write，每写当场按来源类算**预测值**）、`tools/motion_paramlife2.js`（离带 [A]–[I] 九表，
  以 `scan` 事件为界切 `(lap,槽)` 段＝该槽本 tick 的 handler 区间）。证据文档 `workshop/evidence/p5b13_param_provenance.md`。
- **规范新增（本批最该留的方法论）**：静态归属只算候选，**逐例预测命中才算证据**。首版把 h2 装载站 `ph$826e`
  的来源判成 `lda $bf,X`，动态层当场给 10/869 反例（预测 2、实写 5），真 feeder 是链上更后的 `tya`
  （`LDY #$05 / LDA $bf,X / CMP #$0F / BNE +2 / LDY #$08 / TYA`）；修"传输指令晚于 lda 时以传输为准"后**反例归零**。
- **值来源逐例裁决**：869/869 命中、反例 0、写站归属 869/869、跨槽写入 0；分组 SELF_OP(lsr) 721 /
  TABLE_Y($8240,Y) 69 / CONST #$00 57（弱证据）/ FROM_Y(tya) 10 / CONST #3 7 / #2 4 / #4 1。
- **静态 vs 带内**：全 ROM 59 条对 `$0316,x` 的写指令（bank4 57 条）⇒ 带内只执行 **18** 站、**39 站从未执行**
  （22 站属于静态会调内核的 handler，装载值 1..0x10）；静态会调内核 handler=45/128，带内出现 19 个（7 个会调，Σ=1620=K ✓）。
  ⇒ 只按带内写手立参数规则有系统性幸存者偏差。
- **三条硬事实（仍不命名 R-MOVE-2）**：① 装载/清零**一次性**且由 `$43,x` bit7 门控——带内 18 站里 **17 站写入
  100% 落在入口 bit7=0 支路，闸门违例 0**，唯一例外是静态就判出的 `ph$81ce`；② **折半只属于 h0**
  （`LDA $0316,X/LSR A/STA/…/JSR $9E38`，721 次执行 661 例 `0→0`、32 例 `2→1`、28 例 `1→0`，同 tick 内折半后交给内核）；
  ③ **参数属于槽不属于 handler**——`d` 段可穿多个 handler（`ph$8204` 装载的 45 段途经 h1×39 h0×28 h45×6 h51×5…），
  段长 1…159 tick，装载→同 handler 内消费 122 例 / 沿用更早装载 789 例，"出口 d>0 而下 tick=0"全表 0 ⇒ 无第三方偷清。
- **装载不是常量**：h1 查表 `LDY $bf,X / LDA $8240,Y`（表体 `04 04 02 02…`，索引=动画帧号）；h2 装 5（`$bf,x==$0F` 时 8）。
- **158 例归属完成 + 一次否证**：h13 130 例、h25 7、h45 6、h51 5、h18 4、h61 2、h75/h21/h22/h23 各 1（后 26 例是它们的一次性清零支路）。
  **h13 不是"带着速度不动"**：它 `JSR $9FD9` = **第二套运动原语**（`X=$80:$77 += $29` 带符号修正、**Y 原样复制**、`$ad:$b6 += $2a`），
  带内 46 次全部来自 h13、46/46 是自身位移、`dx ∈ {F8,FD,F7}`（−8/−3/−9）⇒ 若不测 `$9FD9` 就会把这 130 例误写成"冻结"。
- **bit7 生命周期（回答"参数何时被重新装载"）**：`$43,x` 写 476 条；置位 233 条全为"选择子不变"（`ph$a02a` 153 /
  `ph$81d7` 75 / `ph$8d99` 5）；清零 231 条**几乎全部同时改选择子**（`ph$1322d` 28 / `ph$9fb3` 21 / …，仅 `ph$1300e` 7 例不变）
  ⇒ **bit7 不是独立开关，随选择子改写一并重置**；写手大量在 bank4 之外（`ph$12xxx/$13xxx/$18xxx/$10xxx/$afxx`），
  其中 **`ph$181ca` 带内 1 次写 `$43,x`**，与 P5b10 的"同名异体角表拷贝"勘误互相咬合。
- 顺带白拿的交叉对账：四象限臂 ↔ 24 位坐标写原语逐 handler 闭合，`Xadd 460=A0+A1`、`Xsub 451=A2+A3`、
  `Yadd 418=A0+A3`、`Ysub 493=A1+A2`，且每 handler 原语次数＝内核调用数×2（P5b3 四臂模型第三次独立复现）。
- **未闭合**：39 个静态写手带内零执行（装载值集合只限本带）；h116 的 `OTHER`(PLA/EOR#$FF/ADC#1) 无实例可裁决；
  `$bf,x` 自己怎么推进未取证；**231 条选择子清零站的逐站归属（哪个状态转换例程、什么判定）未做**——它是"参数何时重新装载"
  的上游，跨 R-MOVE-3；`d` 段长度由谁决定未取证；bit5 仍零样本；单带外部效度未做。
- **下一批**：P5b14 把 231 条选择子清零站逐个回查归属（只做归属不做规则）；P5b15 换带重跑本工具钉死装载值适用范围。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b12 基线逐项相同）；Rust 零改动、golden 与 v3 契约与 idiom 全未动；
  **sabotage 未触碰、未 stage**。

## 2026-12-09 P5b14：handler 选择子 `$43,x` 写手站逐站归属取证（取证，零规则落地）

- 承接 P5b13 §7 的遗留项：带内那 233 条置位 / 231 条清零的选择子写**到底属于谁**——哪个已证例程、被谁调用、走过哪条判定支路、
  写入值从哪条装载指令来、写入瞬间槽状态是什么。**只做归属，不做规则**：它既是"参数何时重新装载"的上游，也是 R-MOVE-3 的入口。
- 带＝tape_play1 f3227–5999（2773 帧 / 1387 tick / 787 链圈），与 P5b9–P5b13 同带。新工具
  `tools/selector_static.js`（静态候选：写指令反解 / feeder 候选 / 145 例程内 962 条分支 / 9349 个候选赋值站，**按 phys 索引**）、
  `tools/selector_life.js`（动态：`bus.write` 覆盖 `$40..$4f` ＋装载站当场按自身操作数算预测 ＋分支环 RN=16 ＋栈上两级调用者）、
  `tools/selector_life2.js`（离带 [A]-[L]）。证据 `workshop/evidence/p5b14_selector_writer_attribution.md` ＋ 附录 `p5b14_selector_life.txt`。
  可复现性：两次独立采集 jsonl 逐字节相同，分析器两次输出逐字节相同。
- **本批最重要的方法论修正：数组归属按落点地址判，不按写手指令基址判。** 首版把 115 条 `STA $45,X` 划成"另一张表的写"并剔除——错的：
  该形态带内 X 只取 0/1 ⇒ 落点 `$45/$46` 正是扫描环槽 2/3 的选择子字节。**影子字节链自检**（685 条 `$40..$4f` 写入按地址串链，
  逐条比 pre 与上一次写入留下的值）**违例 0** 为证；`$45/$46` 被 `STA $43,X`(X=2/3) 与 `STA $45,X`(X=0/1) 写同一批字节，
  `$4c/$4d` 被 `STA $4a,X` 与 `STA $4c,X` 写同一批字节。⇒ P5b13 的 476 条总数本来就对，需要勘的是口径描述。
- 总量（两口径分开报）：选择子字节 `$43..$49` 普通写 **464** 条 + RMW 总线写 12 条（＝`INC $43,X`@`ph$ae63` **6 次执行**，配对违例 0）；
  扫描范围外（`$4a/$4c/$4d`）209 条（身份不下结论）；反解失败 **0**。464 条 = **set 233 / clr 231 / oth 0**（不存在"只改低 7 位不动 bit7"）。
  **34 个写手站全部归到已证例程：UNPROVEN=0、写手指令未被覆盖 0、调用者两级都未覆盖 0**。分族 `STA $43,X` set233 / `STA $43,X` clr105 /
  `STY $43,X` clr11 / `STA $45,X` clr115；分槽 槽0 86/85、槽2 73/73、槽3 74/73。
- **值来源换成交付口径 [L]**：装载站按自身操作数＋进指令前现场算预测 ⇒ **464/464 命中、反例 0、不可判 0**；
  强证据 209（常数/表/`(zp),Y`/寄存器传递且装载站在本例程内）、弱证据 255（输入是"进来的 A"：ALU 或入口寄存器）。
  臂已钉死：`ph$184af STY $43,X` ← `ldy #$2d`×6 / `ldy #$33`×5；`ph$9fb3` ← `and #$7f`，上游装载 `lda ($29),Y`@`ph$9f9f`；
  `ph$181ca` 是"入口→写入无赋值指令"的入口寄存器口径。静态候选 vs 实测装载站 **一致 431 / 不一致 32 / 无装载站 1**（不一致全在
  `ph$9fb3` 21 与 `ph$184af` 11 两站）⇒ "静态只算候选"第三次独立复现。装载站预测器全局自检 25,766,994 次、命中 99.62%，
  全部 97,874 残差都是 I/O 口读（`lda $2002` 锁存 / `$4016,$4017` 开放总线，20 站），**本批 463 例用到的装载站自检反例 0**。
- **带内有两条完全分离的写手家族**：族 A＝`$8000` handler 族（bank4/6/8/`$afxx`，以槽 0 为主，内含 `substream_word_call_b10f` /
  `sprite_attr_dispatch_patch` 脚本子流 19 条）；族 B＝bank12/13 的**第二条槽扫描环** `main_slot_scan_a1d3` → `behave_main_a994` /
  `behave5_stage_dispatch_afef` / `flip_toggle_b21a` / `timer_pair_gate_b83c` …，**只写槽 2/3**，14 站 115 条（＝全部 `STA $45,X`）。
  静态结构（只登记）：第二环环体 `LDX #$0 / LDA #$2 / STA $3B`，同 X 读写 `$3E/$C1/$45/$4C/$6C/$047A/$0460/$0464`，`INC $3B/INX/CMP #$4`
  ⇒ 它的 X 空间是 0..3 且 `$3B=X+2`。
- 时序 [E]：环内写本槽 294（全是族 A 的 `STA $43,X` handler 体内写手）＋圈尾写槽2 62 / 槽3 60 / 槽0 48；**环内跨槽写 0 条、本圈未进环 0 条**。
  [E2] 扫描门在本带是**槽常量**：槽0 `$3c=0x80`、槽2/3 `0x81`（各 787 全放行），槽1/4/5/6 `0x0`（各 787 全挡）；
  **route 2361 / 挡 3148 与 P5b10、P5b12 逐数一致**（三通道咬合）；`bit5` 带内从未置过 ⇒ 自然正反对照在本带不可能得到。
- bit7 交叉表：**低7位不变/bit7 变 243**、**低7位变/bit7 变 221**、只改低 7 位 **0**。231 条清零里 **221 条换值型**，
  剩 10 条形状像 `0x81→0x01` 但装载站是 `lda #$1`（`ph$1300e`×7 / `ph$12a4e`×3）⇒ **机制是装载常数，不是位操作**；
  P5b13 的"bit7 不是独立开关"在全量口径下复现（首版"剥位型 116/0"的说法作废）。
- **新发现的结构问题（P5b15 头号）**：带内存在**两套索引空间**且映射未证——已证的只是"`$45/$46`＝环1 槽2/3 的选择子字节"；
  族 B 用 X∈{0,1} 寻址 `$45,x`，而**同一个 X** 在 `$6c/$0316/$003c` 上指向槽 0/1 的字节。同一个"清零时的槽状态"有两种读数
  （落点槽视角 `$6c=0x0,$3c=0x81` vs 写手 X 视角 `0x85/0x86/0x8a`）。本批的处理：**两个读数都记**（`s6c/sd/s3c` vs `x6c/xd/x3c`），
  [F1]/[F2] 并列，不选边。
- 口径勘误另有：时序列不能拿"最后一次 scan 的槽号"当被服务槽（槽6 恒被挡 ⇒ 环后值停在 6，旧版把圈尾写入印成"服务槽6→槽0"）；
  注释 123/778/12 → **145/962/RN=16**；传输寄存器取自助记符（STA→A/STY→Y/STX→X，混用曾造出 `ph$184af` 3 条假反例）；
  `INC=E6/F6`、`DEC=C6/D6` 且一次执行发两条总线写；def 索引按 phys；覆盖表按下标存取；`DEC` 的预测值首版误写 `+1`（本带无 DEC，复跑确认 jsonl 不变）；
  `[L]` 自检行样本数硬编码 349 → 实算 463；上一会话末工具带过一处 JS 语法错误，导致 `[G]/[H]/[J]` 曾打印**旧缓存输出**，本会话修复后全部重跑＋双跑比对。
- **未闭合**：`$4a/$4c/$4d` 那 209 条的数组身份；弱证据 255 例的"进来的 A"上游；**[D] 判定支路 ≠ 状态转换语义**（31 个清零站里 25 个单签名，
  但"哪个转换拥有这次清零"未判）；第二环是否也读 `$003C,x` 门；X↔环1 槽号映射；`bit5` 零样本；单带外部效度；**本批全是观察归属，零干预**，
  不构成任何因果结论。
- **下一批**：P5b15 归属第二条扫描环家族（X↔槽号映射、`$3E,x` 是不是它的门、`$4a/$4c/$4d` 身份）——跨 R-MOVE-3 边界但仍不写规则；
  P5b16 换带重跑本工具并制造 `bit5`/同状态同参数的自然对照。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b13 基线逐项相同）；Rust 零改动、golden 与 v3 契约与 idiom 全未动；
  **候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接**；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b15：第二槽扫描环（族 B）索引空间归属取证（取证，零规则落地）
- 题（P5b14 §8/§10 定的三问，只归属不写规则）：族 B 用 X∈{0,1} 寻址 `$45,x` 而同一 X 在 `$6c/$0316/$003c`
  上指向槽 0/1，**它想动的到底是哪个槽**；`$3E,x` 是不是第二环的门、它是否也读 `$003C,x`；`$4a/$4c/$4d` 的身份。
- 新工具 `tools/selector_link.js`（离带**行为学**配对：读驱动 [M1] ＋ 写驱动复核 [M1c] ＋ 反事实 [M2]）与
  `tools/ring2_static.js`（[N1] 环体逐指令落点／[N2] 写站 X 来源／[N3,N3b] 索引惯例见证／[N5] −2 孪生／
  [N6]→作废为线索／**[N7] 位置感知 X 空间归属**／[N8] 按物理 bank 客观分家族）。
  证据 `workshop/evidence/p5b15_ring2_index_space.md` ＋ 附录 `p5b15_selector_link.txt`、`p5b15_ring2_static.txt`。
  复用 P5b14 的 `/tmp/sl.jsonl`（16884 事件，已在 P5b14 证过两次逐字节一致），两个分析器各双跑逐字节相同。
- **裁决：族 B 的 X 想动的槽＝X+2＝$3B**，三条独立证据：① 行为学——`STA $45,X` 的 115 条写入被环1 **槽 X+2**
  的 enter/route 逐条消费（[M1] 4716/4716 命中、**反例 0**；按槽展开只喂槽 2(57)/槽 3(58)，读写 tick 间隔**恒 1**），
  而按"槽＝写手 X"预测塌成 8/106；② bank 私有块——族 B 的 `$3E/$45/$4C/$6A/$6C/$C1/$79` 访问站**只在 phys bank9**，
  其 −2 孪生 `$3C/$43/$4A/$BF/$77/…` 是环1 侧大量例程用的 per-slot 数组；③ 换算惯例——环体维持 `$3B=X+2`，
  跨族调用前 `TXA/PHA/LDX $3B/JSR $85D3|$8AAC/PLA/TAX`（6 站见证），被调方 `obj_anim_table_scan_8aac`
  （lda/sta `$43,X`＋lda `$77,X`）与 `anim_opp_gate_85c2`(`$43,X/$55,X`) 一律按调用方 X 索引同一批字节。
- **量具勘误**：`selector_link.js` 继承三处 JS 串内裸 `"` 语法错误（→`「」`）；"读前被覆盖"首版拿"该字节是否已有写入
  记录"判定 ⇒ 473/476 是假数，正确口径＝"自上一次被当索引读出之后又出现写入" ⇒ **45 次**；[M1c] 把 476 条写拆成
  命中 430＋读前被覆盖 45＋其后无读 1、**反例 0**，于是 P5b14 的"`STA $43,X` 写驱动 38 反例"与"`INC` 6 反例"
  **全部归入读前被覆盖**（INC 一次执行发两条总线写，第一条必被覆盖）；`ring2_static` [N3] 首版 `byR.set` 写歪⇒见证 0 条；
  **[N6] 例程级"体内有无 LDX $3B"太粗必须作废成线索**（`slot_service_a470` 的 `LDX $3B` 只在 JSR 前后几字节）
  ⇒ 补 [N7] 位置感知（每站回找**它之前**最后一条 X 赋值）＋ [N3b] 逐指令并列。
- **三个未闭合项一次咬合**：① **第二环不读 `$003C,x`**（`$3C` 的 56 站无一落在 bank9）——它的门是 `$3E,X`
  （圈头 `LDA/BPL`，只由 bank9 写）＋第二道 `$4C,X AND #$43`；② **`$6C,x` 不是环1 的 per-slot 状态数组**
  （`$6C,X` 54/54、`$6A,X` 12/12 全在 bank9）⇒ **勘误 P5b13/P5b14 的 `s6c` 口径**：`m[$6C+槽号]` 只是拿环1 槽号
  去读第二环的私有字段，[F1]/[F2] 里"写手 X 视角"那路才是第二环自己的字段；环1 侧真正的状态基址本批不下结论；
  ③ **`$4a/$4c/$4d` 身份＝同一张 `$4A` 数组的两个视图**（`$4C,X ≡ $4A,(X+2)`）⇒ P5b14 那"扫描范围外 209 条写入"
  归到已知两族视图，不是第三张表。+2 块平移的例外恰是 `$6A/$6C`（两者都在 bank9，互为非孪生）。
- **未闭合**：环1 侧状态基址未定（影响所有历史表 `s6c` 列的解释）；`jsr $85D3/$8AAC` 带内实际执行的 phys 副本未钉
  （log$8AAC 在 bank4/bank8 字节不同，已登记属主 ph$10aac）；`$6A/$6C` 领域含义未判；bankc 同名异体的 2 站 `$45,X`
  未归属；`$3E,X` bit7 于环2 **无自然正反样本**（带内恒放行）故因果未测；单带外部效度；**本批零干预**。
- **下一批**：P5b16 换带重跑本工具＋P5b14 工具并在新带找 `$3E,X` bit7 正反样本（必要时 P5b10 式干预：置/清
  `$3E,X` bit7，看子号 X 的环2 行为与环1 槽 X+2 的 route/K 是否按预测同时变化）；再定环1 侧状态基址并回头勘
  P5b13/P5b14 的 `$6C` 口径表。**候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接**；五层继续分开。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b14 基线逐项相同）；Rust 零改动、
  golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b16：状态转换例程 `$A370` 的写入面取证（取证，零规则落地）
- **改答 P5b15 留下的头号问题**（P5b15 §下一批写的是「换带重跑＋找 `$3E,x` bit7 正反样本」，那两桩顺延到 P5b16 之后）：
  P5b15 把 `$6C,x/$6A,x` 判给第二环 ⇒「环1 侧的 per-slot 状态字节」没有着落。本批不问「`$6C` 是谁的」，
  改问**状态号到底存在哪**。线索：`stateNN_*` 的尾巴一律 `LDA #$NN / JSR $A370`（或 `JMP $9FBF`，其首条即
  `JSR $A370`），而 `$A370` 把 A 当**表 `$A390` 的下标**（`ASL A/ASL A/TAY`），**全程不存 A**。
- 新工具 `tools/state_trans.js`（采集＋量具自证 [C1]/[C2]，约 50 s；按**指纹字节**找 `$A370` 的 phys 副本，
  因为本带 mmc3 逐帧换 bank、log→phys 多对一）与 `tools/state_trans2.js`（离带 [S1]-[S11]，秒级）。
  证据 `workshop/evidence/p5b16_state_transition_writeface.md` ＋ 附录 `p5b16_state_trans.txt`、`p5b16_static.txt`。
  带仍为 `tape_play1` f3227-5999（与 P5b9–P5b15 同带可比）；两次采集 jsonl 逐字节相同、两个打印层各双跑逐字节相同。
- **裁决：状态号不是一个字节。** 347 次转换里 `$43,x` 接收状态号 **0 例**；所有「写入值==状态号」都是 4 值小取值域里的
  数值巧合（172 例仅占 core 字段写 3294 的 **5.2%**；判据用「命中窗口/覆盖窗口」比值，最高 0.50、多数 ≤0.33；
  `st≠0` 的 234 窗口里只有 28 个出现过这种写）。载体候选＝**标量指针 `$29:$2A`(流程序基址)/`$2B:$2C`(计时表)
  ＋ per-slot 字段 `$55,X`(倒计时)`$5C,X`(游标)`$C7,X`(流派生标志)`$43,X`(选择子)**，其中 `$29:$2C` **347/347 逐例
  等于 `TBL-$A390[4·st]`、反例 0**（该表 idiom 早已登记为 64 项 4 字节，本批动态独立复现，并全量打印表体）。
- **核与两个子例程的写入面与反汇编逐窗口咬合**：`dec $55,X` 的「非负翻负」是流推进总闸门，本带 **130** 次，
  精确分解为 **早退 217 ＋ `$9FB6` 装载 126 ＋ `$9FB1` 改选择子 4 ＝ 347**（其中 `$FE` 哨兵复位游标 10 次）；
  `dec $55,X`/`sta $00c7,Y` 均 694 总线写＝347 执行 ⇒ **`$9DE5`(`flag_mirror_clamp`) 每窗口恰一次**；
  流推进合计 126/347、`$C7` clamp 347/347。**勘正会话内草稿两处**：早退 221→**217**；静态普查「42 站带常数」→
  **58 站带常数（58 个互不相同的常数，缺 `$6/$7/$f/$10/$1c/$1d`）＋3 站 A 来源非立即数／61 站**。
- **索引空间在转换层不打架**：入参 X == 环1 槽号 `$19` 于 **347/347**、`$3B==$19` 0/347；每条 core 写手指令的
  「落点−基址」== 写入瞬间索引寄存器 == `$19`（694/694、252/252、126/126、10/10、4/4，**寻址判定违例 0**）；
  入参 X 集合 {0,2,3} ＝ P5b14 [E2] 本带被放行的三个槽（咬合）。**`$6C/$6A` 在整个写入面出现 0 次 ⇒ P5b15 归属无反证**；
  `$19` 被写 32 次**全是 NMI/PPU 噪声**，核心写手 0 次。
- **请求方闭合**：`$3`×130 `slot_offset_level_8542`、`$0`×113 `slot_timer_preset_825c`、`$19`×64 `triple_jsr_9fbf`
  （由 `knockback_state19_8e4c` 的 `JMP $9FBF` 进入）、`$15`×40 `state15_init_8d91`；二级返回址恒 `$8067 slot_scan_8058`、
  活栈第三帧恒 `$fc4e far_wrap_bank2_8000` ⇒ **347/347 跑在主调度链上，且 0/347 跑在 NMI 服务期内**；
  带内状态号全是调用点写死的常数（4/4 与静态普查吻合）。
- **量具勘误（11 条，正文 §2）**：① 「正在执行的指令」右移一格**连踩两次**（`bus.write` 现取 `physOf(cpu.pc)`；
  以及 onEnd 里 `execPh=nextPh;nextPh=p` 仍右移）⇒ 正解 `atPh＝上一次 onEnd 看到的 pc`，自证＝字段面非写类指令归属
  **0 例**、总面仅 9 例且全是中断边界压栈；② v1 只记 `<$0x600` ⇒ 既漏 `$07xx` 又把硬件栈当业务字段，**SP 恒 `$f5`
  (347/347)** ⇒ `$1F4/$1F5`（各 695 条）就是 `jsr $9f98`/`jsr $9de5` 推的返回址，v1 的「疑似 per-slot 流指针」**作废**；
  ③ v1 的「SP 回落＝返回」在直线代码里不成立（`$9F98` 的 RTS 就把窗口关了，`$9DE5` 的写一条看不见）⇒ 改为**只由尾
  指令 `LDX $19`(`A6 19`) 执行关闭**（`dec()` 对 `A6 19`/`AE 19 00` 打印同名，凭打印猜 opcode 曾致首跑 0 条），
  SP 只留 20000 拍看门狗（超时 0）；④ **`inNmi` 计数不可当判据**（1907 进入 vs 1852 认出 RTI，漏配卡正数，曾误报
  70/347 在 NMI 里）⇒ 改**活栈帧 domain 结构判据**（0/347），inNmi 只作旁证（一致 277/347）；
  ⑤ JSR/JMP 目标要取 `d.abs`（本核 SPEC 的 `a`＝绝对 3 字节被 `dec()` 当累加器）；⑥ 静态闭包必须跟条件分支目标，
  否则只由 `bne $9FB1` 到达的 `and #$7f/sta $43,X` 会被误判成噪声；⑦ log→phys `((here>>14)<<14)|((log>=0xa000)?0x2000:0)|(log&0x1fff)`；
  ⑧ `[S3]`「推进流」不能把 `dec` 的 RMW 写算进去；⑨ 窗口身份统一 `帧|链圈|X` 并把 126/347、347/347 显式打印；
  ⑩ 普查 42→58；⑪ 早退 221→217。
- **顺带登记（不解释）**：`sta $43,X@ph$9fb3` 是 `and #$7f`，**必然清 bit7**，本带 4 例全为 `st=$15 X=0 $b3→0`
  ⇒ 带内「换态」只有这条能动 handler 选择子，低 7 位在 343/347 次转换里不变；它与 P5b10 证的 `$003C,x` bit7
  扫描门**不是同一个字节**，关系未测。另：`$C7` bit7 由 `$9DE5` 写成 `~$63,Y bit7`（镜像未独立取证，`$63,x` 身份未定，
  注意**不是** P5b15 勘误的 `$6A/$6C`）。`$A390` 里 `st=$1f/$2f` 共享同一流程序 `$90b7` ⇒ 「状态」更像
  「(流程序,计时表,游标,倒计时) 的一次绑定」，本批不建模。
- **幸存者偏差与命名勘误**：静态普查 61 站带内只见 4 个状态号 ⇒ 状态载体形状的外部效度受限；
  **已证例程名里的 `stateNN` 与站点实际状态号对不上的 26/47**（`state4c_crawl_90c1` 实带 `$20`、
  `state50_handoff_9423` 实带 `$28`）⇒ **别拿例程名当参数读**；本批不改 idiom 文档，只登记。
- **未闭合**：`$55/$5C/$C7` 的领域含义（现在是反汇编形状给的**工作名**）；`$9F98`/`$9DE5` 的写入哪部分才算
  「转换语义」；`$C7` bit7↔`$63` bit7 镜像未独立取证；`sta $43,X` 为何只在 `st=$15` 出现；**环1 真·状态基址仍未定**
  （本批只证「不是一个字节」＋给出载体候选）；`$6A/$6C` 含义、bankc 同名异体 2 站 `$45,X`、`$3E,x` bit7 无正反样本
  （P5b15 遗留）；`$43,x`↔状态号关系与 R-MOVE-3（转换条件、x=63 因果）属后续批次；**本批零干预 ⇒ 不构成任何因果结论**。
- **下一批 P5b17**：① 换带重跑本工具（找 `st∉{$0,$3,$15,$19}` 的段验外部效度），并补 P5b15 欠的 `$3E,x` bit7 正反样本；
  ② P5b10 式**单变量干预**：改 `$55,X`/`$5C,X` 入口值，看流推进/装载/选择子支路是否按 §3 三分支预测变化（同时检查
  是否 clobber 同帧其他槽的 route/K）——把「状态→参数流」从相关推到因果的最小一步。**候选派发模型仍不命名
  R-MOVE-2、`Game::tick()` 不连接**；调度/槽扫描/运动派发/选择子与参数生命周期/运动数值(R-MOVE-1) 五层继续分开。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b15 基线逐项相同）；Rust 零改动、
  三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b17：参数流预测器＋定点干预（＋状态号普查换带）（取证，零规则落地）
- **做 P5b16 欠的两件事**：① 单带外部效度（那条带只见 4 个状态号）；② 「状态→参数流」是事后反推、零干预。
  新工具三个：`tools/state_census.js`（只挂 `$A370` 入口，整带普查状态号分布在哪些帧，100–500 s/带）、
  `tools/state_stream.js`（参数流窗口的**决策现场采集器＋单字段干预口** `--target/--at/--set55/--set5c`）、
  `tools/state_stream2.js`（离带 [P0] 自证 / [P1] 自然三分支预测 / [P2] 干预对拍 / [P3] 分叉边界 /
  [P4] 假手术整带一致 / [P5] 换带复核 P5b16 三判据）。证据
  `workshop/evidence/p5b17_stream_predictor_intervene.md` ＋ 附录 `p5b17_census.txt`、`p5b17_streams.txt`、
  `p5b17_bands.txt`。采集双跑逐字节相同（play1 `md5 50cea00a…`／advL3 `fd19e6b3…`／两条换带干预
  `9444c8c6…`、`82979b04…` 各双跑相同），分析器三段各双跑逐字节相同。
- **[P1] 自然预测器三条带全对**：**只用「决策时刻入口 `$55,X`、`$5C,X` ＋ `TBL-$A390[st]` ＋ ROM 字节」**
  即可预测支路（early/tail/reset-tail/selector）与四个 per-slot 出口值 `$55/$5C/$43/$C7`：
  play1 **347/347**、advL3 **339/339**、gameover **213/213**，反例 0。`$C7` 出口必须叠 `$9DE5` 的
  `(v&0x7f)|((~v63)&0x80)` 镜像才对得上 ⇒ P5b16「静态读到、动态未独立取证」的这条镜像，本批作为
  **会算错的预测项**被三条带反复检验。自证另有两路：入口 `Y==` 读现场 `Y` 130/130、147/147、81/81；
  **无读现场的窗口数恰等于该带早退窗口数**（217/192/132）。
- **[P2] 八个干预全部按预测命中**（play1 六例＋假手术，advL3 两例）：`$55:2→0` 早退→消费（E1 槽0、E1b 槽3、
  **E1′ 槽4／新状态号 `$33`**——因果结论不依赖单带）；`$55:0→1` 消费→早退（E2）；`$5C:0→3`（字节 `$80`）
  tail→selector、`$43 $b3→$0`（E3，复现 P5b16 那 4 例自然 selector 的机制）；`$5C:2→0` 换装载值与游标（E4）；
  `$5C:0→6`（`$FE` 哨兵）reset-tail（E5）；**E3′ `$5C:0→2`（字节 `$93`）→ selector、`$43 $b8→$13`**。
  每条都有「干预前缀与基线逐字段一致」＋**假手术整带 347/347 逐字段一致**（含写入面）兜住量具不扰动。
- **两条自我否证（比新结论更重要）**：① 自然带的 selector 触发字节三条带**恒为 `$80`、`$43` 出口恒 `$0`**
  （25 例），单看会被写成规则；E3′ 一干预就造出 `$93→$13` ⇒ 真规则只有 `$43,X ← 字节&$7F`。
  ② **E5 与基线出口完全等价**，全带只差**一条** `sta $5c,X ← $0`（游标复位）⇒ 它只证 `$FE` 哨兵语义，
  **不能**用来论证任何下游差异。另把 P5b16 的未闭合项「`sta $43,X` 为何只在 `st=$15` 出现」**勘正**为
  与状态号无关（advL3 带 `$1f` 自然 3 例、gameover 带 `$12/$13/$1b/$15` 自然 18 例），条件＝
  「`DEC` 翻负 且 游标指向的流字节 bit7 置位且非 `$FE`」。
- **普查（附录 A）定量了幸存者偏差**：**`tape_play1` 整条 60000 帧只有 5 个状态号**（第 5 个 `$2d` 只在
  f0–1999 的开场段）；advL3 40000 帧 12 种、gameover 10 种、play_l6 10 种、bot9 9 种、2p 5 种。
  且 **同一请求方可带不同状态号**（`$9fc1:triple_jsr_9fbf` 在 advL3 同时带 `$19`×409 与 `$33`×169）⇒
  P5b16 的「请求方↔状态号 4/4 对应」只在单带成立。换带主带选 advL3 f18000–19999（新状态号 `$33/$1f`、
  **新槽 4/5**）。
- **[P5] P5b16 三条判据在两个新带上重跑通过**：寻址判定违例 0/3442、0/3822、0/2872；
  `$29:$2C == TBL-$A390[4·st]` 347/347、339/339、213/213；「写入值==状态号」比值 play1 最高 0.14、
  advL3 最高 0.01。**判据勘误**：gameover 带名义最高 1.00 来自 `dec $19 [mirror_sort_oam_y]`，覆盖窗口只有
  **2** ⇒ 比值必须与「覆盖窗口数」并看，否则 NMI/PPU 噪声形态能在小样本上刷出 1.00。
- **量具勘误十条（正文 §2）**：后台任务必须 `setsid nohup … < /dev/null &`（`( … ) &` 会被会话回收杀掉，
  本批 6 个 census 全灭且日志 0 字节）；采集器按**指纹字节**找 phys 副本；**预测器必须用干预后的
  `$55/$5C` 当输入**（首版用 `pre.v55` 把 E1/E2「预测」打反，看着像反例）；`$C7` 出口要叠镜像否则
  `$2 vs $82` 假反例；`reset-tail` 的第二次 `lda ($29),Y`（`ph$9fac`）未钩 ⇒ 预测改用窗口自记槽位表离线复算
  `P[ptr+0]`（比多钩一条读更强）；[P3] 首版 off-by-one 把目标窗口算成分叉；[P4] 输出顺序曾错插并留语法错误残码；
  删 `selPre` 死字段；census 头注「几十秒」实测 340–504 s。
- **未闭合**：**本批干预只在参数流窗口字段面一层，没挂 `$80AD`/`$9E38` ⇒ 「是否 clobber 同帧其他槽的
  route/K」无法判断**（§6 的分叉落点显示后果本来就会扩散到别的槽：E3/E1b/E3′ 之后首处分叉都在槽 2）；
  E5 只证哨兵语义；自然带的 selector 触发字节仍只见 `$80`（非 `$80` 只有 E3′ 这例干预造的）；
  `$55/$5C/$C7` 的**领域含义**仍只是工作名；`$63,x` 数组身份未定（镜像公式已被三带验证，字节归属没有）；
  「自然 selector 恰好都把 `$43,X` 清零」在领域上意味着什么未判；**环1 真·状态基址仍未定**；
  census 只数入口不判分支；调度层不属本层；`$43,x`↔状态号、R-MOVE-3（转换条件、x=63 因果）属后续批次。
  **本批构成对 `$55,X`/`$5C,X` 的因果证据，不构成对「何时派发／状态转换条件」的因果结论。**
- **下一批**：R-MOVE-2 仍不命名。二选一——① 开 R-MOVE-3 取证（状态转换条件、x=63 与 state15 的因果）；
  ② 把已证的「参数流消费律」（`DEC` 闸门＋游标读字节＋三支路出口写）写成可移植的领域规则候选
  （**走 ② 要先与用户确认是否开始命名**）。顺路把 route/K 观测并入 `state_stream.js`，收掉上面第一条未闭合。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b16 基线逐项相同）；Rust 零改动、
  三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b18：参数流干预的**派发层**裁决（＋M 集合的带作用域）（取证，零规则落地）
- **只收 P5b17 §9 第一条**：那八个干预只在「参数流窗口字段面」自证，**没挂 `$8063/$80B7/$0805D/$9E38`
  ⇒「是否 clobber 同帧其他槽的 route/K」无法判断**。新工具 `tools/state_stream_rk.js`＝P5b17 采集器
  （口径逐字未改）＋派发层观测（route 两个口径 `ph$08063`/Y 与 `ph$080b7`/`$19`、skip7 `ph$0805d`、
  K `ph$09e38`、每帧末 7 槽 x16/y16），`tools/state_stream_rk2.js` 做 [L1] 量具校验与
  BEFORE/target/after 三层单变量性裁决。12 次运行＝play1 基线双跑＋假手术＋6 干预、advL3 基线＋2 干预。
  附录 `evidence/p5b18_rk_play1.txt`、`p5b18_rk_advL3.txt`，正文 `p5b18_intervention_dispatch_layer.md`。
- **三层自证**：① **窗口层 12/12 与 P5b17 已提交数据逐字节相同**（`cmp` 对 `/tmp/ss_*.jsonl`）——比 P5b17
  假手术更硬：同一台机器多挂三钩一快照环，参数流层输出逐字节没变；② 派发层同配置双跑五张表逐字节相等；
  ③ 分析器两带各双跑逐字节相同；假手术五张表与基线**逐字节全等**且整带坐标不分叉。
- **主证：8/8 干预＋假手术，干预帧上其余六槽在两个路由口径＋skip7＋K 上逐槽相等 = 0/6 牵连，BEFORE 桶
  全 0** ⇒ **P5b17 §9 第一条关闭**。派发层差异全落在 target（目标槽自身）或 around/after（合法次生）。
- **play1 [L1] 复现 P5b9**：route 2361（=787×3 槽）、K 1620（d>0 911／d==0 709）、① 未知进入通道 0、
  ② M 内路由漏报 0、**负对照 741 与 P5b9 已发表数逐数相同**、跨帧父子对 28 ＝ 按 (帧,槽) 分桶缺失 28。
- **新否证发现：M 换带不闭合**。advL3 K=1955 而 M 内路由只 1636，多出 **319 例**来自四个新索引
  101/106/107/108，逐个给静态运动尾通路（101 自带 `ph$995f` 的 JSR `$9E38`；106/107/108 经 `ph$9a57`
  `lda #$33 / jmp ph$9fbf` 直线三连必到内核），且**路由次数==父→K 次数（每次路由都派发）**；play1 带这
  四个索引路由 **0 次** ⇒ 与 P5b9「27 站里本带只 6 站活跃」不矛盾。**M 是带作用域集合，不是常量**；
  要写 R-MOVE-2 候选表述，得先回答「M 随什么变化」。
- **层间耦合是有条件的**（两例零耦合、三例强耦合）：E3′ `$5C:0→2`（字节 `$93`）当帧 K 入参 `$43 56→19`、
  f18631 路由选择子真变 56→19；E3 selector 后该槽 `$A370` 窗口流 f3243 直接跳 f3307（基线在 f3245–3259
  还有 8 个窗口）；E1_s0 selector 从 f3259 提前到 f3255（**相位平移**）。反之 **E4 与 E1′ 派发层整带不变
  （E1′ 四张表逐字节全等）而坐标分别在 f3249 槽3 x16、f18808 槽0 x16 分叉** ⇒ 分叉不经过「`$9E38` 被
  不被调用／入参是什么」这条通道，本批**不裁决**（v2 的 x16/y16 不含 24 位坐标低 8 位）。
- **量具勘误十条（正文 §2）**：`meta.poke` 必须在 dump 前收齐 ivLog（连踩两次：症状是把所有干预全报成
  「同配置不可复现」这种静默假结论；修法用 `replace(...,'',1)` 又删错行）；行手术删掉 jsonl 写出行 ⇒
  多行改写一律整段重写；只挂一套路由口径会把 Y 与 `$19` 的口径差读成「孤儿 K」；**配对单位不是帧**
  （分桶缺失 28/11 与跨帧父子对相等）；**位置一一配对的 [L1] 在计数不等的带上整体错位**（advL3 假报
  slotBad=491/before=686）⇒ 改「每个 K 取上一个同槽事件」；**静态通路只扫本例程 spans 会把跨例程跳板
  误判成缺通道**（107/108 的 `jmp ph$9a57` 落在 state70 的 spans 里）；加 seq 列后汇总行仍用 `k[2]`
  打「d>0」＝打的其实是 slot>0（play1 报 1220，真值 **911**，修后 `base_r3` 重跑数据逐字节不变）；
  「派发层零差异」拆成三把尺子（(帧,槽) 多重集／K 整带逐条含帧／忽略帧的入参多重集，②有③无＝相位差）；
  `after` 段 route±500~1100 是次生效应不作证据；`cd` 与 `setsid nohup … &` 必须同行。
- **未闭合**：E4/E1′ 的坐标分叉通道（需补 `$A4/$89` 低 8 位才能裁）；**同帧内 K 入口相对 `$A370` 窗口的
  先后次序仍未钉**（两层现在各一套序号；补 `seqAtOpen` 会改窗口层字节口径，本批故意不做以保住 §1 自证）；
  after 段差异未逐条解释；E1_s0/E1_s3/E3 下游「谁改了 `$43`」只登记（E1_s0 那条是窗口层推断）；skip7
  分叉后差异未拆槽；四个新索引只有静态通路＋「每次路由都派发」，**领域含义未取**，`ph$9a57` 的 `#$33`
  与状态号 `$33` 的关系未取；P5b17 其余未闭合照旧（`$55/$5C/$C7` 领域含义、`$63,x` 身份、环1 状态基址、
  `$43,x`↔状态号、R-MOVE-3 与 x=63 因果）。
- **下一批**二选一：① 在 advL3 上取四个新索引的**装载条件**（谁把 `$43,x` 写成 101/106/107/108）＋补
  `$A4/$89` 分数分量以裁 E4/E1′；② 转 R-MOVE-3 取证。**候选派发模型仍不命名 R-MOVE-2、`Game::tick()`
  不连接**；调度/槽扫描/运动派发/选择子与参数生命周期/运动数值(R-MOVE-1) 五层继续分开。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（与 P5b7–P5b17 基线逐项相同）；Rust 零改动、
  三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b19：handler 选择子的**带作用域**——「M 随什么变化」（取证，零规则落地）
- **只收 P5b18 留下的头号问题**：`M=[0,1,2,8,26,27,56]` 换带不闭合，那 M 到底随什么变化。新工具
  `tools/selector_band.js`（[S0] 静态 → [S1] 集合关系 → [S2] 逐站装载解释 → [S3] 值来源双层审计 →
  [S4] 反证与盲区），`tools/selector_static.js` 加 `motionTailOf/handlerEntry/MOTION_KERNEL/MOTION_TAIL9/
  HANDLER_TABLE`（跟 JSR/JMP、**相对分支目标**、**span 末尾直落**三类边），`tools/selector_life.js` 只加
  `--tape`（默认 `tape_play1`，除磁带外零口径改动）。正文 `evidence/p5b19_selector_band_scope.md`，
  附录 `p5b19_band_play1.txt`／`p5b19_band_advL3.txt`／`p5b19_selector_life_advL3.txt`。派发层直接复用
  P5b18 已提交基线 `/tmp/p5b18/{base,ad_base}.json`，本批不产生第二套派发口径。
- **最硬自证**：play1 新采集过 `selector_life2.js` 的输出与**已提交** `evidence/p5b14_selector_life.txt`
  （24 行起）**逐字节相同**（只差两处被 echo 的 `/tmp` 路径）⇒ `--tape` 没有扰动任何东西；两带采集双跑
  各逐字节相同；两个分析器各双跑逐字节相同。
- **[S0] 静态闭合**：向量表 `ph$80CA` 128 项里**静态含运动尾 49 项**（kernel 36／经 `ph$9fbf` 公共尾巴 13）、
  无尾 79、未归属 0 ⇒ **P5b18 的「M 换带不闭合」降级**：含尾集合是 ROM 常量，变的是「本带激活了 49 里的
  哪个子集」。
- **[S1] 四条检查两带零反例**：play1 |R|=19(∈T 7)/负对照 12 个 741 次/|T∖R|=42；advL3 |R|=21(∈T 9)/
  负对照 12 个 1248 次/|T∖R|=40；① P∖T=0 ② 含尾路由却零 K=0 ③ 无尾产生 K=0 ④ 含尾索引逐项
  「路由次数==K 次数」**是**。**但槽集合不是唯一变量**：play1 路由只触及槽 0/2/3、advL3 触及 0/2/3/4/5，
  四个新索引只在槽 4/5；可把两带都限制在 0/2/3，产生 K 的索引仍不同（play1 8/26 独有 vs advL3 无）。
- **[S2] 四个新索引的装载站全部闭合、装载归属缺口=0**：101←`ph$10374 lda #$65`、106←`ph$1037c lda #$6a`、
  107←`ph$10378 lda #$6b`（三条臂汇流于 `ph$1037e sta $43,X`，`script_state_switch_8318`）；
  108←`ph$a284 lda #$6c`（`partner_load_a22b`，×4）＋`ph$1029e lda #$6c`（`script_state_gate_8279`，×1）。
  `ph$10368-$10380` 静态是一台**三值轮换机**（`==$6a`→装 `$6b`、`==$6b`→装 `$65`、其余→装 `$6a`），
  **14 次产生型写入全部落在预测的三条臂上**（108→106×5／106→107×5／107→101×4）；静态的第四臂
  （`cur==$65`→装 `$6a`）本带 **0 观测**（装载 101 后同槽只被 `ph$a02a` 盖过 bit7，此后到窗口末没再写）。
  play1 交叉印证：这四个索引在 play1 **既无写入记录、路由也是 0 次**（自洽，不属归属缺口）；同一例程在
  play1 动的是另外两条臂（`lda #$12`→18、`lda #$19`→25）。新口径只有一条：**产生型**（低 7 位被换掉）
  vs **保持型**（只动 bit7，`ph$a028/ph$81d5` 的 `ora #$80` 停用族占带内一半写入）——不分就会把停用闸门
  读成第二个装载者（本批首版犯过）。
- **[S3] 值来源分两层，各有一个盲区且互不遮掩**：feeder 层 play1 305/0/171、advL3 170/**12**/112；
  装载站层 play1 464/**12**/0、advL3 **294/0/0**。advL3 那 12 条「反例」**全是 `STA $43,Y`**——feeder 按
  **索引**寄存器 Y 问值从哪来（传输寄存器其实是 A），逐条静态反证：`lda #$1a→写26`、`lda #$6c→写108`、
  `lda #$7f→写127`；装载站层对同 12 例 12/12 命中。play1 那 12 条装载站失配全是 `INC $43,X@ph$ae63`
  （RMW：装载站给的是 A 的装载，不是「内存原值+1」）⇒ **都不是规则反例，都是量具口径**。
- **[S4] advL3 唯一的「写过却从未路由」（值 26×4）是直证解释**：同帧同槽紧接着被 `ph$a286` 改写成 108
  （4/4：f18781 槽4／f18808 槽5／f19179 槽5／f19293 槽4）；两带「路由过却无写入记录」均 0 个。
- **量具勘误（正文 §2 共九条）**：① 静态可达性**必须跟相对分支目标**，否则 idx 8 被误判无尾（与 P5b9
  实测 20/20 矛盾）；② `md:"r"` 无 `abs`，须自算 `ph+2±rel`；③ **phys 与 log 只在 bank0-7 数值相等**
  （`ph$1037e`→log `$837E`）；④ **采集器分支环 taken 判定在 bank≥8 恒为 not taken**（判定式
  `c.pc===info.target` 拿逻辑 PC 比物理址；实测 bank≥8 分支 6546/4259 条里 taken=1 出现 **0** 次，
  bank0-7 是 468/1028、228/445）⇒ 唯一影响面是 [K] 段多臂定臂（两带 158/112 条「未定臂」），装载站层
  不用 taken ⇒ 本批装载归属不受影响；修法会动 jsonl 字段、废掉 §1 那条逐字节自证 ⇒ **顺延**；
  ⑤ `ph$18b3b/…` 这类 [I] 段址是**写指令执行后**的 PC，实际 `sta` 在 `ph$18b39`（差 2 字节，两者必须
  同时注明）；advL3 的 30 条反解失败全落 `$40/$41/$42`（数组外），不影响选择子统计。
- **未闭合**：静态可达≠必达（49 项里 40+ 项两带从未路由、内部门未逐站取）；**M 的完整解释仍未建立**
  （本批只给出「激活槽集合＋装载站家族」两个可见变量，并已证伪「槽集合是唯一变量」；关卡/模式脚本
  如何选择装载站家族——`script_state_switch_8318` 的进入门、`partner_load_a22b` 的 `cmp #$12`、
  `script_state_gate_8279` 的 `$4a,X & #$40`——未取证）；第四臂带内 0 观测＝未检验≠被证伪；`127($7F)`
  与状态号/`$00BF`/`$042C,x` 身份未定；采集器两处量具缺陷（分支 taken phys/log 错位、feeder 问错寄存器）
  未修；E4/E1′ 坐标分叉通道仍未裁决（需 `$A4/$89`）；`$55/$5C/$C7`、`$63,x`、环1 状态基址、R-MOVE-3
  照旧。
- **下一批**：① P5b20 修两处量具缺陷＋回归重跑 P5b14 附录；或 ② 取「装载站家族的选择条件」（上面三个
  门）把 M 的解释做完；或 ③ 补 `$A4/$89` 裁 E4/E1′。**候选派发模型仍不命名 R-MOVE-2、`Game::tick()`
  不连接**；调度/槽扫描门/运动派发候选/选择子与参数生命周期/运动数值(R-MOVE-1) 五层继续分开。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b18 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b20：取证量具的两处口径勘正＋回归（量具可信度批，零规则落地）
- **只收 P5b19 §2.5/§2.6 登记的两条采集器缺陷**：① 分支环 taken 判定在 bank≥8 **恒为 not taken**
  （`c.pc===info.target` 拿逻辑 PC 比物理址）；② `feederOf` 按**索引**寄存器问「值从哪来」，把
  `STA $43,Y` 的传输寄存器 A 问成了 Y。两条都只打在「值来源/定臂」层，而那正是下一批
  「装载站家族的选择条件」要用的层。改法：① `const np=cpu.physOf(c.pc), taken=(np===info.target)`；
  ② 按存储指令定传输寄存器 `STA→A/STY→Y/STX→X`（`armLoad` 同步，与装载站层统一）。
  正文 `evidence/p5b20_toolfix_branch_taken.md`，附录 `p5b20_band_{play1,advL3}.txt`／
  `p5b20_selector_life_{play1,advL3}.txt`／`p5b20_arm_residual.txt`＋三个生成器。
- **最硬自证＝事件层不变性**：新 jsonl 每行删掉 `{br,fk,fe,arm,alts,sdp,pred,ok}`（＝分支层＋值来源层）
  后与 P5b19 基线**逐行相同**（play1 16884 行／advL3 20379 行，失配 0）；反向看发生变化的键也恰落在这
  八个里。事件计数逐项相同（play1 route 2361/K 1620/W 685/frame 2773；advL3 3203/1955/1017/2000）；
  装载站观察自检行逐字符相同（25,766,994 与 88,622,482 次）；采集双跑、三个分析器双跑、neg.json 双跑
  全部 `cmp` 相同；分析侧分支自检里 **bank0-7 那一半逐数未变**（1028/468、445/228＝P5b19 已发表数）。
- **修复一生效**：采集侧全窗口 bank≥8 taken 计数 play1 26062／advL3 30439（修复前 0），
  **未归类=0**（每条分支的后继 PC 都能被 target 或 ph+len 解释，phys 口径没留盲区）；分析侧只数写手环
  也独立非零（6546 条里 3139／4259 条里 1993）。taken 对不对另有独立校验：两带 27 例定臂里 **26 例
  预测写值==实际写值**，唯一那 1 例见下条。
- **修复二生效**：advL3 feeder 反例 **12→1**，那 12 条全是 `STA $43,Y`（站 ph$1935f/a27a/a286/864c），
  修完改判 CONST，feeder 命中 170→185；play1 保持 0（该带无这一型写手）。
- **新暴露的第三条缺陷（已登记，未修）＝现行定臂规则不健全**：(a) 分支环**没按本次例程调用截断**，
  同帧上一次访问的 taken 会被当成本次臂证据——反例 advL3 `f18823 槽5 ph$1037e pre=$ec post=$6a`，
  规则取到的 `*bne@10376->1037e` 属于同帧槽4 那次（走 `$65` 臂）；(b) **直落型臂结构上表达不了**
  （`ph$1037c lda #$6a` 直落写站，指向写站的两条分支这一路全 not taken）。剩余分类：play1 158 例 CONST
  定臂 11／**环里无指向写站的记录 147**／全 not-taken 0；advL3 124 例定臂 16／无记录 108／全 not-taken 0。
  ⇒ 装载站层仍是值来源唯一权威（advL3 294/294、play1 464/464，`arm` 字段除与之一致者外不可采信）；
  修法（入口水位＋直落臂签名）会再动 jsonl，**顺延**。
- **方法学勘误（本批最重要的一条）**：「修复前反例=0」**不是**规则正确的证据——修复前那 158/112 例
  CONST 全是未定臂，规则从不产出预测也就不会产出反例；修好后第一次产出，26 例命中与 1 例错臂同时出现。
  另有两条复现勘误：`--win` 上界是**开区间**，已提交基线实际是 `--win 3227-6000`／`18000-20000`
  （P5b19 正文记的 `-5999`／`-19999` 会整帧丢掉末帧事件、逐字节自证立刻失败）；`const` 声明插在
  `if{…}` 与 `else` 之间会切断 if/else 链（`node --check` 报 Unexpected token 'else'）。
- **旁证（登记不升级）**：`ph$1037e` 三臂的动态签名（`$65`=[beq@1036e 未跳,bne@10372 未跳,bne@10376 跳]／
  `$6b`=[beq@1036e 跳,bne@1037a 跳]／`$6a`=[beq@1036e 未跳,bne@10372→1037c 跳后直落]），且 14/14 例
  `pre 低 7 位→post` 与 P5b19 的三值轮换机全部吻合（`$6a→$6b`×5／`$6b→$65`×4／其余→`$6a`×5），
  **第四臂仍 0 观测**；`ph$184af` 两臂由 `lda $0446,X` 符号位经 `bpl ph$184af` 区分，臂层与装载站层
  在同一批事件上逐项一致 **17/17**。
- **未闭合**：定臂的环截断水位未实现；**装载站家族的选择条件仍未取证**（`script_state_switch_8318`
  进入门、`partner_load_a22b` 的 `cmp #$12`、`script_state_gate_8279` 的 `$4a,X&$40`）＝M 的完整解释
  仍未建立；第四臂 0 观测；`127($7F)`、E4/E1′ 分叉通道（需 `$A4/$89`）、`$55/$5C/$C7`、`$63,x`、
  环1 状态基址、R-MOVE-3 照旧；本批零干预 ⇒ 不构成任何新因果结论。
- **下一批**：① 装载站家族的选择条件（先给三个进入门各写一条可证伪预测再谈落地）；② 或环截断水位
  ＋直落臂签名，让臂层成为可独立采信的层；③ 或补 `$A4/$89` 裁 E4/E1′。**候选派发模型仍不命名
  R-MOVE-2、`Game::tick()` 不连接**；调度/槽扫描门/运动派发候选/选择子与参数生命周期/运动数值
  (R-MOVE-1) 五层继续分开。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b19 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b21：装载站家族的选择条件（两带 L1/L2 闭环＋`$4A,X` bit7 正反双向干预，零规则落地）
- **本批结论一句话**：三个装载站家族（`script_state_switch_8318`／`partner_load_a22b`／
  `script_state_gate_8279`）的**入口归属与选择条件已经闭合**——`slot_state_tick_806e` 里家族是否被
  调用由 **`$4A,X` bit7** 决定（两带四条件合取 TP174/TN2187 与 TP640/TN2571、FP0 FN0；分支层
  `bmi@ph$1009e` taken 与之逐数相同；正反双向干预各一次），家族成员内部的臂/支路预测 489 次 switch／
  495 次成员调用**反例 0**，判别字节勘正为 **`$0361,X`**（旧读法 `$00BD,X` 会被 `ph$1035a beq` 到站
  5 taken 0 否证）。但**这不等于运动派发已解释**：bit7 的自然置位写手仍未归属。
- 产物：`tools/loader_family.js`（五层采集 S/E/B/D/W＋L3 干预口 `--at/--slot/--field/--op/--val`）、
  `tools/loader_family2.js`（离带 L0/L0e/L1/L2a-e/L2d＋`--base/--iv` 干预对照）、
  `tools/loader_family_static.js`（静态入口归属，不带参数跑 13 成员）；正文
  `evidence/p5b21_loader_family_gate.md`＋附录 `p5b21_static.txt`／`p5b21_gate_{play1,advL3}.txt`／
  `p5b21_l3_play1.txt`／`p5b21_collect_logs.txt`／`p5b21_checksums.txt`；原始 jsonl 在 `/tmp/p5b21/`
  （不入库，只记 sha256：play1 10,412,440 B `d30a2ad8…`／advL3 16,415,722 B `f2d73b76…`）。
- **自证六条**：① 假手术（`or #$00`）全带 **33132 行逐字节相同**，差异 0；② 两带采集双跑逐字节相同；
  ③ 两处量具修复的作用面被逐行钉住（崩溃修复 play1 全带不变；WR 白名单补移位 RMW 后 advL3 **只有
  434 行不同**，全部属同一站，play1 不变）；④ D 层自检 `pred==obs` 失配 play1 0/524、advL3 0/5280；
  ⑤ 分支 taken 未归类＝0（两带）；⑥ partner/objgate 动态 caller 全落在静态候选内（不在候选内 0／
  未归属 0）。家族 13 成员全字节副本＝1；partner 13 站、objgate 5 站。
- **发现**：`[L1]` C1/C2/C3 单独使用各造出 2126/2187/2187（play1）与 2004/2571/2571（advL3）误报，
  **C4 `$4A,X` bit7 单独就是完美预测器**；同 (低7位,X) 格子的正反样本＝0 ⇒ 自然带内无法区分，必须干预。
  `[L2]` neg 负态门 174/174、640/640，flagset 103/103、575/575，gate 站 3/3；`clrctr` 458 次在字段层
  (`$0361&7f==7`)／分支层 (`ph$10352 beq`)／成员入口层三路同数；`mode_gate_8507` 进位语义未取。
  `[L0e]` `$0316` 距离 18 站（家族内 0），`slot_decay_tail_81ca ph$81ce` 721 次为主，**新站
  `state60_65_countdown_9933 ph$09959 lsr $0316,X`**（advL3 434 事件/217 次语义写入，槽4/5；play1 0）
  ＝第二台折半机。`[L3]` `and #$7f`@f3316 s0 ⇒ cmd/neg 自 f3316 全消失、L1 再预测 TP96 FP0 FN0；
  `or #$80`@f3400 s0 ⇒ f3400…f3425 每 tick 造出 cmd+neg（14 次）、L1 再预测 TP139 FP0 FN0；干预帧其它
  六槽快照逐字段差 0；注入的 bit7 在 f3429 被 `slot_decay_tail_81ca ph$081dd sta $4a,X`（`and #$3c`）清掉。
- **勘误十条（正文 §2），最容易再踩的四条**：① `makeShell` 的入口址会**跑整条例程**，入口观察须走
  ENTRY 钩；② **WR 白名单漏内存形 `asl/lsr/rol/ror`**（434 条未反解全是 `ph$09959`）；③ RMW 一次执行
  产**两条** `bus.write`，语义次数＝事件/2；④ **`--val` 固定十进制解析**，`0x7f→0`、`0x80→0`，首跑正向
  干预「无反应」是假阴性。另：`let p` 闭包捕获致 brUnres 1297→0；snap 键名 t/f/m 撞名；E 的 seq 必须在
  orig 前；写后 PC 需自带 `resolveAt`；分析器四处静默坏逻辑（代号 vs 例程名钥匙混用／L2d 取最早 D／
  partner 窗口未截断／IV 占 seq 使假手术报 3 万行差异）。
- **后台任务陷阱（本批又踩两次）**：`cd X && A & B &` 会让 B 在原 cwd 跑且 `&&` 只绑第一个作业，`$W`
  这类变量在 `&` 后的作业里可能为空 ⇒ **每个后台任务单开一条命令，node 脚本与 `--json` 一律写全绝对路径**。
- **未闭合**：`$4A,X` **置位**写手未归属（只归到清除站 `ph$081dd`）与 bit 语义未定；`mode_gate_8507`
  进位语义未取（`flagset→switch` 是观测必经、不是预测必经）；gate 第三道门与 objgate 第二判带内几乎
  无正样本；`script_cmd_8236` 在 play1 每次 `bne@ph$1024c` 早退（174/174）的条件 `$19` 身份未取；
  `ph$9959` 折半站触发条件及与 `$81ca` 折半机的关系未取；第四臂三批累计 0 观测；
  `$0361/$0325/$044A/$00BD/$0359/$0422/$D1/$E0` 含义、`$63,x`、环1 状态基址、**R-MOVE-3**、E4/E1′
  分叉通道（需 `$A4/$89`）照旧。
- **下一批 P5b22 三选一**（按 md §11 偏好序）：① `$4A,X` 置位/清除站全归属＋bit 语义，接成「家族选择位
  生命周期表」；② `ph$9959` 折半站条件＋与 `$81ca` 折半机对照（按 P5b8「724 次执行/60 次非零」口径）；
  ③ `mode_gate_8507` 进位语义，把 `flagset→switch` 从必经升级成可预测。**候选派发模型仍不命名
  R-MOVE-2、`Game::tick()` 不连接**；调度/槽扫描门/运动派发候选/选择子与参数生命周期/运动数值
  (R-MOVE-1) 五层继续分开。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/loader_family_static.js
  node tools/loader_family.js --tape tape_play1 --frames 6000  --win  3227-6000  --json /tmp/p5b21/lf_play1.jsonl
  node tools/loader_family.js --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b21/lf_advl3.jsonl
  node tools/loader_family2.js /tmp/p5b21/lf_play1.jsonl
  node tools/loader_family2.js --base /tmp/p5b21/lf_play1.jsonl --iv /tmp/p5b21/lf_ivC2.jsonl
  node evidence/p5b20_dis_range.js 81ca-81f2        # 按 phys 区间反汇编
  ```
  口径备忘：`--win` 上界**开区间**；`bank=ph>>13`，奇 bank→`$A000`、偶→`$8000`；phys 与 log 仅
  bank0-7 数值相等；派发层观测用 `cpu.compiled[ph]`；play1 采集约 1 min、advL3 约 5–6 min。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b20 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b22：家族选择位 `$4A,X` 的写手全归属＋bit 生命周期（两带重放闭合＋三次定点干预，零规则落地）
- **本批结论一句话**：P5b21 §10.1 那条「bit7 由谁置位」的账已答——**观测带内每一次 bit7 0→1
  都由槽扫描环 `ph$08065 = jsr $80ad`（扫描门之后的那句 JSR）路由进去的 handler 写出**
  （play1 12/12、advL3 18/18，写值 $80/$c0，写时选择子低 7 位＝play1 {8,26,27,56}／advL3
  {27,56,88,108}）；清除动作一部分也在扫描环 handler（`state26_gate ph$8782` and #$7f、
  `anim6_timer ph$8681` and #$3f、`state60_65_countdown ph$993e`），**一部分来自另一条派发家族**
  （`far_dispatch_8825 → mode34_89f7 → slot_stream_spawn ph$1930d`、
  `→ stage_gate_service_8ed3 → enemy_spawn_sweep ph$1d19d`）。bit7 是**电平不是脉冲**：一次置位开
  一段 30–60 tick 窗口，其间该槽每次被扫到都走脚本家族（cmd 20–40 次），CLR 之后立刻停。
- 产物：`tools/bit4a_static.js`（静态写手普查＋三分法）、`tools/bit4a_life.js`（四层采集
  `[T]tick入口七槽快照/[E]家族成员入口+[caller]/[W]$4a..$50 每次写入/[F]帧末快照` ＋ L3 写手过滤器
  `--filter <ph> --clear|--set <掩码>`）、`tools/bit4a_life2.js`（`[C0]..[C6]`＋`[L3]/[L3b]`）；
  正文 `evidence/p5b22_flag_bit7_lifecycle.md`＋附录 `p5b22_static.txt`／`p5b22_life_{play1,advL3}.txt`／
  `p5b22_l3_play1.txt`／`p5b22_dis_stations.txt`／`p5b22_collect_logs.txt`／`p5b22_checksums.txt`；
  jsonl 在 `/tmp/p5b22/`（不入库记 sha256：play1 `3d98e51d…`／advL3 `90841a50…`）。
- **主证＝重放闭合**：把已归属写事件按 seq 施加到影子状态，再与**每个 tick 入口七槽快照**和**每个帧末
  快照**逐槽比较——play1 2360+2773 次比较、advL3 3211+1999 次，合计 **72,401 槽次零失配**。
  漏一个写手必然暴露一次，故「写手已全归属」有可证伪判据，不再靠「未反解=0」自证。
  配套：play1 13 站/209 写、advL3 20 站/687 写，未反解 0、未归属例程 0、动态⊄静态 0；
  磁带 pokes 不经 `bus.write`，**必须单独记 `[PK]`** 否则重放必失配（本带 0 条命中）。
- **独立路径复核**：`[C3b]` 只用 tick 入口快照重算「bit7=1 的 tick 多重集 ↔ cmd 调用多重集」＝
  play1 TP174 FN0 FP0／advL3 TP640 FN0 FP0，与 P5b21 分支层 174/640 逐数相同。
- **勘正 P5b21 §10.1**：`slot_decay_tail_81ca ph$081dd`（`lda $4a,X/and #$3c/sta`）play1 75 次
  ＋advL3 36 次执行，**从未清掉过活的 bit7**；`clear_visible_bits ph$09dbf`（and #$7f）advL3 545 次
  同样一次没清到 ⇒ 它们是**预防性掩码写入**，P5b21 说的「清除站」只在注入态成立。
- **勘误八条（正文 §2），最容易再踩的四条**：① **分析器把生命周期表当队列 `shift()` 消耗掉后再统计**
  ⇒ 首版打印「SET=0 CLR=1」，会得出「带内没有置位站」这个反向结论（统计与消耗必须分开）；
  ② **归属按「字节地址−$4a」而不是写指令基址＋X**：`sta $4c,X`（X=0/1）落进 `$4c/$4d`＝槽 2/3，
  其中 `ph$1930d` 正是 advL3 槽 2/3 唯一的清除站，按基址记账就漏；③ **静态超集要三分**
  （候选 99／确证的操作数巧合 25／静态图外 521，「无法判定」必须为 0），首版把 521 记成无法判定＝
  自造假嫌疑；④ **`sta` 不等于整字节赋值**：值多由 `lda $4a,X/and #imm` 或 `lda #imm/ora $4a,X`
  在累加器里算出，只统计 sta 会把位级置清误读成整字节覆盖。另：`let` 计数器声明写在 bus.write
  覆写之后＝TDZ 运行时 ReferenceError（`node --check` 不报）；`const` 插在 if/else 之间切断链（第三次踩）；
  硬件栈第 1 层在扫描环 handler 内读出 0 ⇒ caller 只采信第 0 层；**后台采集必须 `setsid nohup`，
  光 nohup 会被连会话回收**（advL3 首跑静默丢数据、零报错）。
- **`$4A` 是多用途标志字节**（§8）：bit7 之外 bit6 由 `sprite_attr_dispatch_patch` 一族用、
  bit5 由 partner/anim 用、bit3 由 respawn 用、bit0 有另一对站——**把整个 `$4A,X` 读成
  「家族选择位」是错的**，本批结论只针对 bit7。写过的值 play1 `$00/$40/$80/$c0/$01`、
  advL3 `$20/$00/$80/$c0/$40/$08`。
- **[L3] 干预**（假手术 `--clear 0x00` 剥掉 IV 行后 5740 行零差异）：ivA 抹掉 `ph$87de` 的 bit7 ⇒
  首分叉恰在 f3740 且只有槽 0 变（$c0→$40），cmd 174→20；ivB 抹掉 `ph$8e61` ⇒ 首分叉 f3940 只有槽 2
  变，cmd→114；ivC 让清除站 `ph$8782` 保留 bit7（命中 521 次，属**持续干预**）⇒ 首分叉 f3759，
  cmd 174→551、switch 12→523。下游计数变化含合法级联，**不是单变量结论**。
- **未闭合**：置位站内部的**分支级进入条件**（5 个站各自「什么条件走到那句 sta」）未取；
  `far_dispatch_8825` 这条非扫描环派发家族整体在观测图外；`sta $4c,X` 与数组的**别名意图**未定；
  bit6/5/3/0 领域含义；候选派发模型 L2/L3 剩余项；第四臂 0 观测；E4/E1′ 分叉通道（需 `$A4/$89`）；
  `$0361/$0325/$044A/$00BD` 身份、`$63,x`、环1 状态基址、**R-MOVE-3** 照旧。
- **下一批 P5b23 三选一**：① 置位站的分支级进入条件（每个站一条可证伪预测＋一次干预）；
  ② `far_dispatch_8825` 家族归属表；③ 补 `$A4/$89` 裁 E4/E1′。**候选派发模型仍不命名
  R-MOVE-2、`Game::tick()` 不连接**；调度/槽扫描门/运动派发候选/选择子与参数生命周期/运动数值
  (R-MOVE-1) 五层继续分开。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/bit4a_static.js
  node tools/bit4a_life.js  --tape tape_play1 --frames 6000  --win  3227-6000  --json /tmp/p5b22/b_play1.jsonl
  node tools/bit4a_life.js  --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b22/b_advl3.jsonl
  node tools/bit4a_life2.js /tmp/p5b22/b_play1.jsonl
  node tools/bit4a_life.js  --tape tape_play1 --frames 6000 --win 3227-6000 \
       --filter 0x87de --clear 0x80 --json /tmp/p5b22/b_p1_ivA.jsonl      # --set 为正向
  node tools/bit4a_life2.js --base /tmp/p5b22/b_play1.jsonl --iv /tmp/p5b22/b_p1_ivA.jsonl
  ```
  口径备忘：`--win` 上界开区间；`--filter/--clear/--set` 收 `0x` 前缀；干预通道是**站级**的
  （该站每次执行都改，不是单帧单槽）；play1 约 1.5 min、advL3 约 5–6 min。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` 0 警告、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b21 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b23：六个置位站的**到达条件**（静态唯一通道＋两带集合恒等＋六次定点干预，零规则落地）
- **一句话**：P5b22 那条「什么条件走到那句 `sta $4a,X`」已答——每站写手**只有一条通道**＝例程 entry ⇒
  站头 `lda $43,X`/`bmi` 的**落空支**（决策前 `$43` bit7=0）；`state72` 另有二道门（查表 `ph$09ae1,Y`，
  表项 0 才走到写手，非零则 `sta $43,X` 换选择子后 rts）。⇒「到达」＝该槽刚被路由进这个 handler 且它的
  **一次性 init** 还没跑过（正腿第一件事 `ph$a026` 的 `ora #$80` 把 bit7 闩回去）；`$43` bit7 是**闩锁**、
  `$4A` bit7 是 30–60 tick **装载窗口**，两者不要合并写成「bit7 是电平」。
- 产物：`tools/bit4a_guard_static.js`（站字段自检／入边按**调用者窗口**归属／写手支配＋绕闸旁路判据）、
  `tools/bit4a_guard.js`（`[E]`入口现场+[W]写手+[L]装载站+[B]spans 内全部分支+[F]帧末快照，干预口
  `--tag/--at/--slot/--field/--and|--or|--mov/--each/--band`）、`tools/bit4a_guard2.js`
  （`[G0]`量具自检／`[G1]`字段层＋分支层两套 TP-FP-FN-TN＋结构自检／`[G2]`正反格子／`[G3]`s72 表门／
  `[G4]`与 P5b22 已发表数对拍／`[G5]`帧末快照重放／`[G7]`其它字段区分力／`[L3]+[L3b]` 干预对照）；
  正文 `evidence/p5b23_station_arrival_gate.md`＋附录 `p5b23_static.txt`／`p5b23_guard_{play1,advl3}.txt`／
  `p5b23_l3_{play1,advl3}.txt`／`p5b23_dis_stations.txt`／`p5b23_collect_logs.txt`／`p5b23_checksums.txt`；
  jsonl 在 `/tmp/p5b23/`（play1 `bf2b123c…`／advL3 `e2f7c9b7…`）。
- 主证：静态 站字段自检 0／绕闸旁路 0／真实中部入边仅 14（全在写手之后的共架尾 JMP）；
  动态 play1 入口 174→到达 12、advL3 330→18，两带 **FP=FN=0**、两层判据不一致 0、归属三项 0、
  taken 与决策前 bit7 不符 0；写手第 0 层 caller 全为扫描环 `ph$8065`；`[G4]` 与 P5b22（bus.write 通道）
  逐站同数（play1 4/4/3/1、advL3 9/4/4/1）、`[G5]` 重放双向缺失 0；腿装载值是各 handler 自带的**立即数**
  （`$316`=2/3/3/4/1、`$325`=0）。
- 干预（两次假手术剥元数据后整带逐行 0 差异）：ivA/ivC 反向单点开闸 → L+W 出现；ivB/ivB2 正向单点关闸 →
  该次 L/W 消失且**首分叉＝干预帧、只有被干预槽不同**；ivD 造 s72 表门非零 → 写手消失＋`$43` 被表值 `$7e`
  替换＋停点变 `ph$8068`（rts）；ivF `--band` 整带开闸 531 次命中 → **531/531 全部到达**。
  单变量只到「该次入口翻转」为止，其后计数含合法级联（ivA/ivC/ivF 的首分叉在 17/46 帧之后，因闩锁把注入吸收）。
- **勘误八条（正文 §2）**，最容易再踩的：① **编译模式入口壳一路跑到下一个有壳址才停**（不只跑一条也不跑完整条）
  ⇒ 入口现场必须 `orig` 前取、`estk` 不能做归属（改同栈帧 `sp` 归属）；副产品：入口壳停点与决策前 bit7
  在两带 504 次入口上**完全同列**（`ph$a026`⇔bit7=0），成了一条独立机器见证。
  ② 静态调用图**按调用者窗口**解析目标，旧口径给六站造出 29 条幻影入边＋2 条跨窗不可判。
  ③ IV 事件占 seq、`iv` 是元数据 ⇒ 假手术首版虚报 2406 行差异（恰＝IV 之前行数）；比较剥 `s`/`iv`＋偏移自检
  （P5b21 §2 同族第二次踩）。④ `--each` 只放宽次数没放宽**帧** ⇒「持续干预」其实只命中 1 次、产物与 ivA
  逐字节相同，差点读成「持续干预无效」；新增 `--band`。⑤ `[L3b]` 用 seq 大小匹配 IV↔E 行 ⇒ 531 次全判
  「无法给预测」，改 `(站,帧,槽)` 队列。⑥ 共架尾段 `ph$87f1` 的分支事件属兄弟例程上下文 ⇒ 只有**闸门地址**上的
  分支事件必须全归属。⑦ 静态工具把 s72 二道门方向写反（表项 0 ⇒ beq **命中**才走向写手）。
  ⑧ `cd X && A & B & C` 的 `&` 绑整条列表 ⇒ 第三句跑在原 cwd（第三次踩同族坑）。
- 未闭合：清除侧 `state26_gate ph$8782`／`slot_stream_spawn ph$1930d` 的**触发条件**（＝窗口什么时候关、
  什么时候允许再开）；`far_dispatch_8825` 家族归属表；`$00BF`/`ph$09ae1`/`ph$09ad5` 表身份；`$43` bit6/5/3/0；
  `$044A/$0446/$0369/$0361/$0325/$0055/$00C7/$0063,x` 身份；候选派发模型 L2/L3 剩余；第四臂 0 观测；
  E4/E1′（需 `$A4/$89`）；环 1 状态基址；R-MOVE-3。单带零入口（play1 s58/s72、advL3 pose7a/initb）**未检验**。
- 下一批 P5b24 三选一：① 清除侧触发条件（同样三层，做完 `$4A` bit7 生命周期表才闭环）；
  ② `far_dispatch_8825` 家族归属表；③ 补 `$A4/$89` 裁 E4/E1′。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/bit4a_guard_static.js
  node tools/bit4a_guard.js  --tape tape_play1 --frames 6000  --win  3227-6000  --json /tmp/p5b23/g_play1.jsonl
  node tools/bit4a_guard.js  --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b23/g_advl3.jsonl
  node tools/bit4a_guard2.js /tmp/p5b23/g_play1.jsonl
  node tools/bit4a_guard.js  --tape tape_play1 --frames 6000 --win 3227-6000 \
       --tag pose7a --at 3741 --slot 0 --field 43 --and 0x7f --json /tmp/p5b23/g_p1_ivA.jsonl
  #   正向 --or 0x80；持续 --band；假手术 --or 0；s72 二道门 --tag s72 --at 18781 --slot 4 --field bf --mov 0x19
  node tools/bit4a_guard2.js --base /tmp/p5b23/g_play1.jsonl --iv /tmp/p5b23/g_p1_ivA.jsonl
  ```
  干预粒度三档：默认＝(站,帧,槽) 单次／`--each`＝该帧内每次／`--band`＝整带每次（忽略 `--at`）。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets` **0 警告**、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b22 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b24：`$4A,X` bit7 **清除侧**的到达条件（三层证据＋两带集合恒等＋六次定点干预，零规则落地）
- **一句话**：P5b23 留下的反向账（窗口什么时候关、关掉后什么时候允许再开）已答——**关闭**＝该槽本轮被路由进
  一个「init 腿带掩码写」的 handler 且 init 真执行（entry ⇒ 站头 `lda $43,X`/`bmi <尾段>` 的**落空支**，
  决策前 `$43` bit7=0）走到 `lda $4a,X`/`and #imm`/`sta $4a,X`；**不是计时器到期**。**重开**＝`$43,x` 低 7 位被
  换发；play1 12 次关闭后到下次置位前**全部**有换发（缺失 0，只有 `ph$87b3→$12`、`ph$868d→$0`），
  advL3 换发站 8 个（含 `sta $45,X`/`sta $0043,Y` 别名）**缺失 2**（f19222/s5、f19336/s4 关闭后带内不再重开）。
  ⇒ 关闭分三层，互不等价：**能力**（静态 can-clear 21 站／`MASK_INIT` 20 个 ROM 索引）≠**执行**（落空==写手：
  play1 19＝c26 7/canim6 12/cs6065 0；advL3 13＝4/5/4）≠**生效**（真清活位：play1 12；advL3 17＝mask 9＋盲写 8）。
- 产物：`tools/bit4a_clear_static.js`（站字段自检／绕闸旁路／值判定三分 can|set|und）、`tools/bit4a_clear.js`
  （`[E]`入口现场+`[B]`闸门分支+`[L]`init 腿+`[W]`写手+`[R]`选择子换发+`[S]`路由现场+`[F]`帧末快照；干预口
  入口通道 `--tag/--at/--slot/--field/--and|--or|--band`，**写手值通道 `--wfilter`（可叠加）`--wclear/--wset`**）、
  `tools/bit4a_clear2.js`（`[H0]`影子重放／`[H1]`到达恒等／`[H3]+[H3b]`三层对拍／`[H4]`正反格子／`[H5]`窗口表／
  `[H6]`重开侧／`[H7]`其它字段区分力／`[L3]+[L3b]`干预对照）；正文 `evidence/p5b24_clear_side_gate.md`
  ＋附录 `p5b24_static.txt`／`p5b24_clear_{play1,advl3}.txt`／`p5b24_l3_{play1,advl3}.txt`／
  `p5b24_dis_stations.txt`／`p5b24_collect_logs.txt`／`p5b24_checksums.txt`；jsonl 在 `/tmp/p5b24/`
  （play1 `41a8a581…`／advL3 `411747cd…`，两带各跑三遍逐字节相同）。
- 主证：`[H0]` 影子重放 play1 22005／advL3 17538 槽次失配 0；`[H1]` 两带三站 FP=0 FN=0、落空==写手、
  入口与写手第 0 层 caller 全＝扫描环 `ph$8065=jsr $80ad`、入口壳停点 `ph$a026` ⇔ 决策前 b7=0 无一例外；
  `[H3]` play1 A=B=C=12（四个差额全 0）、advL3 A9/B17/C17 且 **B∖A=8 全是盲写站**（`ph$1930d`×5＋`ph$1d19d`×3），
  `[H3b]` 限定回 mask 站后混格 0；`[H4]/[H7]` 负面证据＝正格内无负样本（12/12、9/9），九字段全部
  「组样本数为 0 ⇒ 无法比较」⇒ **必须靠干预**（本项目第四例）；`[H5]` 窗口 play1 12 段／advL3 18 段，
  与 P5b22 独立通道双向缺失 0；口径三项对拍 play1 2361/209/476、advL3 3203/687/294 全中。
- 干预（两次假手术剥 IV 行后整带 0 差异）：ivA（c26 `43 or 0x80`）bmi tkn 0→1、写手消失、首帧末分叉 f3759
  只有槽 0（0x40→0xC0 窗口保住）；ivB（canim6 `4a or 0x80`）空掩码写变真关闭 12→13、**全带只 3 行不同、帧末差异 0**；
  ivB2（c26 `43 and 0x7f`）新造一次空掩码写、真关闭不变；ivD（canim6 `--band` 412 次）`[L3b] 412/412`、
  落空==写手 412、干预带上 `[H3]` A=B=C=2 仍成立（FN=410 是注入签名，不可按自然带判据读）；
  **ivC**（拦盲写 `ph$1930d`）关闭帧与窗口总数 18 **完全不变**、记功 5 次迁到同帧预防站 `ph$81dd`
  ⇒ **归因可迁移，站归属≠因果必要性**；**ivE**（拦 mask `ph$0993e`）真关闭 17→13、首帧末分叉 f18824 只槽 4
  （0→0x80 窗口保住）、1176 帧持续分叉、该站写手 4→41 次 ⇒ **mask 站对自己那条窗口有独占因果力**。
  盲写族领域身份＝**整槽复位／生成例程**（同例程换发 `$43`＋覆盖整个 `$4A`＋搬坐标），不是「绕过闸门的清除者」。
- **勘误九条（正文 §2）**，最容易再踩的：① `[E]` 决策前 bit7 必须在 `orig` **之前**取（正腿第一件事 `jsr $a026`
  的 `ora #$80` 会把它闩回去）⇒ 首版假数 c26 14/canim6 22 vs 真 7/12（同族**第四次**踩）；
  ② `[L3]` 首版没整行剥 IV ⇒ 假手术虚报 5041 行差异（同族第四次）；③ 到达配对改**执行流序 FIFO**，
  ivE 暴露 2 对跨 VBlank FP/FN（f19066#4↔f19067#4、f19126#4↔f19127#4，与 P5b9 RTS 帧归属同源）；
  ④ `--wfilter` 必须可叠加多条，否则 ivC 会被同帧补做者误导成「它不必要」；⑤ 干预带上 `[H1]` FP/FN 读作注入签名；
  ⑥ 格子纯度只对自然带成立（ivC 把关闭推后一帧 ⇒ 正格 14/9 混格）；⑦ 冷启动静默改状态（f3300 起跑 jsr=115 vs
  f0 起跑 1053 ⇒ 先怀疑暖机）；⑧ 静态普查按物理址去重（220 条里 133 重复）；⑨ `Number.isInteger(base)` 守卫／
  `cesweep ph$1d147 bpl` 读的是 `$003c,X` 占用位／分析器空组不得报「有区分力」。
- 未闭合：`far_dispatch_8825` 家族归属表（盲写族的闸门在上游）；`MASK_INIT` 20 索引 vs 带内只出现 3 个（25/18/101）；
  `$00BF`/`ph$09ae1`/`ph$09ad5`/`ph$9963` 表身份；`$43` bit6/5/3/0 与 `$044A/$0446/$0369/$0361/$0325/$0055/$00C7/$0063,x`；
  候选派发模型 L2/L3 剩余（bit5 无对照、上游五判定）；第四臂三批累计 0 观测；E4/E1′（需 `$A4/$89`）；
  环 1 真·状态基址；**R-MOVE-3**；本批只裁 bit7，bit6 随 `and #$3f` 一起被清但含义未定；三站 init 腿同时清零
  `$0316`、`cs6065` 尾上挂 `lsr $0316,X`＋`jsr $9e38`——**登记为 R-MOVE-2 接点，未取证**。
  单带零入口换方向继续存在（play1 cs6065=0 已由 advL3 217 入口／4 到达补上；advL3 未检验的站要另找带）。
- 下一批 P5b25 三选一（建议按序）：① 把三站 init 腿对 `$0316` 的写入并入**参数生命周期表**（与 P5b8 装载/衰减链
  拼成完整生命周期，仍不落规则）；② `far_dispatch_8825` 家族归属表（补 `[S]` 之外的第二套路由现场）；
  ③ 补 `$A4/$89` 裁 E4/E1′。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/bit4a_clear_static.js
  node tools/bit4a_clear.js  --tape tape_play1 --frames  6000 --win  3227-6000  --json /tmp/p5b24/c_play1.jsonl
  node tools/bit4a_clear.js  --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b24/c_advl3.jsonl
  node tools/bit4a_clear2.js /tmp/p5b24/c_play1.jsonl --p22 /tmp/p5b22/b_play1.jsonl
  # 入口通道：假手术 --or 0／关闸 --or 0x80／开闸 --and 0x7f／整带 --band
  node tools/bit4a_clear.js  --tape tape_play1 --frames 6000 --win 3227-6000 \
       --tag c26 --at 3759 --slot 0 --field 43 --or 0x80 --json /tmp/p5b24/c_play1_ivA.jsonl
  # 写手值通道（可叠加多条）
  node tools/bit4a_clear.js  --tape tape_advL3 --frames 20000 --win 18000-20000 \
       --wfilter 0x993e --wset 0x80 --json /tmp/p5b24/c_advl3_ivE.jsonl
  node tools/bit4a_clear2.js --base /tmp/p5b24/c_play1.jsonl --iv /tmp/p5b24/c_play1_ivA.jsonl
  ```
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs
  后重跑）**0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b23 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b25：关闭窗口那条 init 腿对运动距离参数 `$0316,x` 做了什么（站 × 腿 × 值来源＋两带集合恒等＋七次定点干预，零规则落地）

- **一句话**：P5b24 登记的那条接点已裁。**c26/canim6 两站上「关窗口」与「写 `$0316`＝0」是同一条落空腿里的
  同一段直线代码**（`lda #$00 / sta $0316,X / … / lda $4a,X / and #imm / sta $4a,X`）⇒ **执行**层一一对应
  （play1 c26 7/7、canim6 12/12；advL3 4/4、5/5），但**生效**层打折（play1 canim6 真清活参数 4／空写 8；
  advL3 c26 2/2、canim6 1/4）——多数时候参数本来就是 0。**第三站 cs6065 不是「清零」而是「折半」**：
  它的 `$0316` 动作是 `ph$09959 lsr $0316,X`，位于倒计时腿与 init 腿落空支**共同到达**的公共段，
  advL3 执行 217 次里只有 4 次真把活参数折到 0，且紧接 `jsr $9e38`。⇒ P5b24 把三站并成同一形状是错的，
  本批拆成两种性质。
- **本批最大结构修正：「腿」≠「受不受位门管」**。站字段加 `onInit/onTail`（逐条走 CFG 得腿可达性）并派生
  **站级预测子类** `mode∈{both,init,tail,other,nogate}`：`both`＝写在位门读点**之前**或被两条腿共同到达
  ⇒ 每次路由进该 handler 都执行（与 bit7 无关）。实测 4 个 both：`ph$81ce`（衰减尾折半，写在
  `lda $43,X@ph$81d1` 之前）、`ph$09959`（双腿共同到达）、`ph$853a`、`ph$9cdc`。若按 `leg=init` 预测
  `ph$81ce`，play1 窗口会**少算 646 次**（该带路由进 idx0 共 721 次，bit7=0 只 75 次，实测写手 721 次）。
- 参数生命周期拆成三个各自可数的量：**装载**（哪个站／什么值来源）→ **存活**（非零 d 段）→ **清零**
  （哪个站／真清还是空写），并与**消费**（`[K]`/`[A]`）互相对账；段内核消费合计 == `[A]` 四臂数
  （play1 911==911、advL3 1585==1585、全带 911==911）。
- 产物：`tools/paramleg_static.js`（写站普查 60 条＋`leg`/`mode`/值来源/`shared`，共用尾判据从分析器下沉）、
  `tools/paramleg.js`（`[S][E][B][L][W][U][R][K][A][F]` 十层事件＋三条干预口：入口字段
  `--tag/--at/--slot/--field/--and|--or`、写手值 `--wfilter --wclear/--wset`（可叠加）、
  **写手冻结 `--wkeep [可加 --wframe]`**＝把那次写入改回写前值）、`tools/paramleg2.js`
  （`[Q0]` 影子重放／`[Q1]` 分站四路恒等／`[Q2]` 三层对拍／`[Q3]` 段生命周期／`[Q4]` 正格纯度＋零消费段明细／
  `[Q5]` golden／`[Q6]` 与 P5b8 已发表对拍／`[L3]` 干预对照）；正文 `evidence/p5b25_param_lifecycle_leg.md`
  ＋附录 `p5b25_static.txt`／`p5b25_dis_legs.txt`／`p5b25_leg_{play1,advl3,play1_full}.txt`／
  `p5b25_l3_{play1,advl3}.txt`／`p5b25_collect_logs.txt`／`p5b25_checksums.txt`；jsonl 不入库只记 sha256
  （在 `/tmp/p5b25/`：play1 `05500d4e…`／advL3 `1a7a68af…`，两带各跑两遍逐字节相同；全带 play1_full 双跑同）。
- 主证：`[Q0]` 影子重放 play1 65985／advL3 52593／全带 134115 槽次失配 0 ⇒ 写手普查完备；
  `[Q1]` 三站两带 FP=0 FN=0、`$4A` 侧落空↔写手逐站缺=多=0（与 P5b24 `[H1]` 逐项同数），
  `$0316` 侧预期改由**站级子类**给（init⇒落空数／both⇒入口数）⇒ 六组全相符，
  cs6065「多 213」是 both 站的**预期**而非破缺；`[Q2]` A 路由×子类预测 == B 预测域内实测
  （play1 869／advL3 432／全带 872）且**逐站、逐槽序列、站身份全等**，C 帧末净变化找不到「无写手支撑」=0；
  域外只剩 advL3 6 条（`ph$9ac6` 4＋`ph$102b1` 2）与全带 7 条无 ip 间接写（`sta ($4),Y` 开机填充）；
  第三条件站 `ph$9ac6` 借 P5b23 的 state72 表门 `ph$09ae1,Y` 补预测 ⇒ advL3 4/4 算平（表门带内恒 0 不构成区分）；
  `[Q5]` golden 全零失配（play1 dist 19411 点／K 1620 条 θ+d／臂级 911 条失配 0、轴数 `{0:709,2:911}`、
  T=1822=2×911；advL3 14000 点／K 1955／臂级 1585、轴数 `{0:370,2:1585}`、T=3170；1 帧差共 13 条＝跨 VBlank 归属）；
  `[Q6]` 全带 `[W]=879` 与 P5b8 已发表**逐站同数**，唯一差额恰是那 7 条间接写。
- **负面证据**：`[Q4]` 正格内**负样本=0**（play1 868/868、advL3 432/432 共存），九个字段全部
  「组样本数为 0 ⇒ 无从比较」⇒ 自然带在该粒度上分不开条件与伴随状态，**干预是唯一裁决通道**（本项目第五例）；
  零内核消费段 play1 窗口 1 个（`s0 f3315` 由 `ph$83b9` 装 `#4`、同一例程 `ph$83db` 立刻清 0，段长 0 帧）、
  advL3 0 个、全带 8 个（其中 7 个段内一次都没被路由，全在开机/开局带）。
- 干预（两次假手术先立口径：入口通道 `--or 0` 剥 IV 行与 `iv` 标记后整带 **0 行差异**；
  写手通道空转 `--wfilter --wclear 0 --wset 0` **整文件逐字节相同**）：
  **ivP1**（play1 冻结 `ph$8774`@f3759）该条 `2→0` 变 `2→2`，首帧末分叉＝f3759 **只有槽 0**（同帧 `$4A/$43`
  差异 0 槽），此后 f3761–3797 槽 0 每 tick 仍被路由进 idx25（19 次）**K=0**，f3799 该槽换发 idx18 →
  `ph$8674` 补做 `2→0`（base 里是 `0→0` 空写）→ 运行重合，**全带总量计数与 base 逐项相同**；
  **ivP5**（advL3 冻结 `ph$8774` 整带 2 次）同构复现：首分叉 f19210 只槽 0，19 次路由 K=0，f19250 由 `ph$8674`
  补清 ⇒ **清零归「init 腿」这个类，不归某一个站：谁先跑谁清**（与 P5b24 ivC 同形状，本项目第二次）；
  **ivP2**（冻结 `ph$8674` 整带）真清 11→7、`[A]` 911→915、首分叉 f3972 只槽 2；
  **ivP3**（冻结 `ph$81ce` 整带 478 次）首分叉 f3363 只槽 2，其后大级联（`[K](d>0)`911→1371）只读首分叉；
  **ivP4**（advL3 冻结 `ph$9959` 整带 321 次）首分叉 f18824 只槽 4（`1→0` 变 `1→1`），其后 cs6065 入口 217→321、
  `[A]`1585→1884 ⇒ **折半站是尾上动作、不受位门管辖**（§3 的 both 分类不止是静态推断）。
  单变量口径只到「该次事件翻转＋首个帧末分叉恰在被干预槽且同帧其它六槽相同」，其后计数＝合法级联。
- **勘误十三条（正文 §2）**，最容易再踩的：① **腿≠受位门管**（按 init 预测 both 站会少算 646 次）；
  ② **6502 RMW 一次执行＝两条总线写**，折叠签名要用 `a.v===a.vpre`（写成 `b.v===a.vpre` 会让 d≠0 的 4 条
  全判未配对，几乎造出「`ph$09959` 多执行 4 次」的假反证；434 总线写＝217 次执行）；
  ③ `SHARED` 以例程名为键却拿 routine 对象索引 ⇒ TypeError，共用尾判据下沉静态层；
  ④ golden 必须裁到采集窗口（否则 446 vs 400 是范围差）；⑤ `pend` 跨帧保留（每帧新建会凭空造一条 K）；
  ⑥ `"文"+x+JSON.stringify(..) ? A : B` 里 `+` 比 `?:` 紧 ⇒ 主证行只剩尾巴；
  ⑦ 假手术要连 `iv:1` 标记一起剥（同族第四次踩 IV 行）；⑧ 段统计必须播种窗口起点＋登记未闭合段
  （不播种时 advL3 段内核消费 949 vs `[A]`1585，差 636 全在「窗口起点前已装载」）；
  ⑨ 共存判据不加 ±1 帧容差＝拿归属噪声评区分力（play1 13 条／advL3 6 条落在 +1 帧）；
  ⑩ `[Q3]` 用折叠后事件、`[Q1]` 的 `$0316` 计数一律用指令级 `[L]`（首版把总线 `[W]` 当执行数，读成「四路恒等破缺」）；
  ⑪ **旧 advL3 基线早于采集器 `[A]` 钩子的 θ 序修复 ⇒ 换量具后旧带必须重采**（不是「数对不上先怀疑暖机」那一类）；
  ⑫ **站点键两套写法**（采集器不补零 `ph$81ce` vs P5b8 表五位补零 `ph$081ce`）⇒ `[Q6]` 首版凭空 37 站假失配；
  ⑬ **干预行会插在 RMW 两条总线写之间** ⇒ 依赖 seq 相邻的折叠在含 IV 文件上静默失效（干预带只看 `[L]`）。
- 未闭合：**`ph$102b1@script_state_gate_8279`**（2 次写、**无 handler 索引**＝不在扫描环路由内）是唯一不被
  路由通道解释的写站，与 P5b24 的 `far_dispatch_8825`／盲写族同一个洞＝**第二套派发家族归属表**；
  `ph$09336`／`ph$1048d`／`ph$0839d` 带内 0 样本＝未检验；**`$03e7,X`**（c26 init 腿与 `$0316,X` 同一个
  `lda #$00` 写下去的第二个数组）身份未取证；`mode=other` 两站（`ph$853a`／`ph$9cdc`）的值来源未解析；
  `$9963`（cs6065 尾上的换发表）／`$00BF`／`ph$09ae1`／`ph$09ad5` 表身份；装载常量（`#2 #3 #4 #5 …`）的领域
  含义与 `$030F` 角度的配对未裁；候选派发模型**仍不命名 R-MOVE-2**（L2 剩余：`$003C` bit5 无正反样本、
  上游五判定作用域），逻辑 tick 调度层（P5b12 已裁到 `$E0` bit4）未并进来；**R-MOVE-3**、E4/E1′（需 `$A4/$89`）、
  第四臂 0 观测、环 1 真·状态基址、`$43` bit6/5/3/0 与 `$044A/$0446/$0369/$0361/$0325/$0055/$00C7/$0063,x` 照旧。
- 下一批 P5b26 三选一（建议按序）：① `far_dispatch_8825` 家族归属表（把 `ph$102b1`、`$03e7` 一并收进来，
  补 `[S]` 之外的第二套路由现场）；② 补 `$A4/$89` 低位分量裁 E4/E1′；③ 把「装载→存活→清零→消费」并成
  **参数生命周期总表**（128 idx × 值来源 × 腿 × 是否调内核）后再议 R-MOVE-2 边界。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/paramleg_static.js                                        # 静态层（与磁带无关）
  node tools/paramleg.js --tape tape_play1 --frames  6000 --win  3227-6000  --json /tmp/p5b25/p_play1.jsonl
  node tools/paramleg.js --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b25/p_advl3.jsonl
  node tools/paramleg2.js /tmp/p5b25/p_play1.jsonl --golden tapes/trace_play1_v3.jsonl
  node tools/paramleg2.js /tmp/p5b25/p_play1_full.jsonl --p5b8          # 与 P5b8 已发表逐站对拍
  node tools/paramleg.js --tape tape_play1 --frames 6000 --win 3227-6000 \
       --wkeep 0x8774 --wframe 3759 --json /tmp/p5b25/p_play1_ivP1.jsonl   # 写手冻结（--wframe 可选＝整带）
  node tools/paramleg2.js --base /tmp/p5b25/p_play1.jsonl --iv /tmp/p5b25/p_play1_ivP1.jsonl
  ```
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs
  后重跑）**0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b24 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b26：扫描环解释不了的写站由谁执行＝第三条派发路径（bank6 `log$8020` 环 × `log$8081` 远向量跳板）（取证，零规则落地）

- **一句话**：P5b25 留下的尾巴（`ph$102b1` 的写**没有 handler 索引**＝不被 bank2 扫描环解释）已裁。
  **存在第三条独立派发路径**：bank6（`phys$18000` 窗）的 `log$8020` 槽环经 `log$8081` 远向量跳板、按
  **`$43,X` 负值（bit7=1）**派发，跳表 `log$80A4`＝96 项双字节表项。它与 P5b18–20 已发表的 bank2 `log$80AD`
  跳表**同形**（`lda $43,X → asl a → 双字节表 → jmpi ($29)`）、**同一个选择子 `$43,x`**，但**不同表、不同 bank、
  不同槽域**：环 1＝槽 0,1（门 `$3C,X bit7`；体内 `$36,X bit7`＝1 走 `jsr $8061` 改写 `$43,X`，＝0 才 `jsr $8081` 派发）、
  环 2＝槽 4,5,6（**只 `jsr $FC83`，不派发**）、**槽 2、3 两环都不碰**（那是 bank4 `main_slot_scan_a1d3`＝P5b25 的域）。
  归因后带内残洞收敛：play1 `$030F` 216→26、`$43` 66→41；advL3 `$030F` 2913→105、`$43` 454→163。
- **为什么叫「第三条」**：写事件归因拆成四个互不代证的签名通道 `S`（bank2 扫描环 `jsr $80AD`）／
  `B`（bank4 tick 链 `scene_gate`→两圈槽环→`$8020`→`slot_state_tick_806e`→script）／`A`（P5b24 的
  `far_dispatch_8825`，选择子 `$0424`、28 项表 `phys$1884D`）／新增 `C`。**`A` 在 play1 带内对九组数组一条写都没有**
  （`[A3b]` 四格全 0）⇒ 解释者不是 `A` 而是 `C`。
- 工具：新增 `tools/fardisp.js`（采集：`[E][B][D][T][G][M]` 族 A 五层括号＋`[C]` 族 B 站点＋`[N]` 路由现场＋
  `[K]` 内核＋`[L]` 站内写手＋九组数组总线写面＋`[Q]` `$03e7` 读点；干预口 `--redir [--redirself]` 派发改写、
  `--wkeep [0x站] [--wframe]` 写手冻结）、`tools/fardisp_static.js`（`[T1]–[T9]`，本批新增 **[T9]**＝bank6 环 63 条
  反汇编全文＋跳板语义＋96 项跳表逐项＋目标去重；**[T1]–[T6] 前 207 行与首版逐字节相同**）、
  `tools/fardisp2.js`（`[A0]–[A8]`＋`[L3]` 干预对照）、`tools/fardisp_xcheck.js`（与 P5b25 `paramleg` 量具同帧窗交叉对拍）。
- 主证（两带 play1 f3227–6000／advL3 f18000–19999，另加独立短带 smoke3 f3300–3399）：
  挂钩缺失=0、写面未反解=0、写手例程未归属=0、无主写手={}；**族 C 写事件 play1 215／advL3 3099／smoke3 54 条，
  三带全部只落槽 0**（`$43`＋`$030F` 两组；写手＝`typepos_table_81b7`／`slot_pre_state1_8164`／`slot_selector_a_845c`／
  `slot_pre_state0_8176`／`state4f5x_classifier_82cb`／`slot_engage_85aa`／`window_state3b_8286`／`state_write_table_81ca`），
  与静态环槽域一致（槽 2/3 一条也没有，槽 1 一条也没有）；`[A6]` 影子重放 play1 174636／advL3 125937／smoke3 6237
  槽次失配 0；**与 P5b25 独立量具交叉对拍两带全中**：路由四元组 (帧,槽,`$43`,`$0316`) 2361/2361、3203/3203，
  内核 (ic,槽,d) 1620/1620、1955/1955，`$0316` 未折叠三元组 869/869、655/655，双向缺失全 0。
- 结构结论三条：① **同一个选择子有两张互不相干的向量表**，取哪张取决于当时映射哪个 bank（`$80B9` 与 `log$808e`
  都是 `asl a`＝×2 缩放，索引低 7 位）；② **主循环 `ph$1edc3 jsr $8020` 落进的是 bank6 不是 bank4** ⇒ 静态 `[T5]`
  把它列为 bank4 `$8020` 入口**是错的**（动态第 0 层 caller 只有 `far_wrap_bank4_8000` 787/1801 ＋
  `main_slot_scan_a1d3` 1574/1410，`ph$1edc3` 一次没出现）；③ **2361 是巧合不是因果**：play1 里 `[N]`＝bank4
  `scroll/state`＝2361 看着同一计数器，advL3 里分开（`[N]3203` vs `scroll/state 3211`），因为两侧都是「每轮 3 × 787」。
- `[A4]` 别名裁决（P5b14 遗留）：11 个 `sta $45,X/$4c,X`（X∈{0,1}⇒槽 2,3）写站（`behave_main_a994`、
  `engage_state_net_b716`、`flip_toggle_b21a`、`timer_pair_gate_b83c`…）**槽==同刻 `$3b` 全命中且归因=B**
  ⇒ 支持「同一批槽数组、索引＝槽−2」，反对 P5b14「另一张表」；反例 `slot_stream_spawn_92f7` 两站 0/2、0/4
  ⇒ 该站不能用 `$3b` 基准裁（caller 不是 tick 环）。
- `$03e7`（P5b25 遗留）**不是 `$0316` 副本**：帧末逐槽不等 play1 3361/16050、advL3 4953/9047，非零槽次 1556/424；
  主写手 `sprite_attr_dispatch_patch` 的 `inc $03e7,X`（19/98），读点只到 `ph$af6b`/`ph$af1a`（值 0..3）；身份仍未闭合。
- **L3 四条**：两次假手术先立口径（派发通道 `--redir 0 --redirself`＝把目标改成自己，原始只差 1 行即那条 `iv` 标记
  空写，剥 IV 后**整带 0 行差异**；写手通道 `--wkeep 0x102b1 --wframe 12345` 命中 0 ⇒ 与 base **同一个 sha256**，
  **预期内的假阴性**）；`--redir 18200` 首个差异位次 20391 **就是那次被改写的派发**（base `[M]mode34@ph$189f7` vs
  iv `[T]skip_tramp@ph$188c2`，`x/y/a/sp`/`idx` 全同），首帧末分叉 f18202（`v34`），其后 `N3203→2488`、`K1955→1604`＝级联；
  `--wkeep 0x102b1` **命中 25 次**，首差＝f18655 该站 `pre=3→post=0` 变 `3→3`，**首帧末分叉 f18655 `q316[0]:0→3` 恰在被冻槽**
  ⇒ `ph$102b1` 真的在改运动距离参数（P5b25 那条洞的动态一半闭合），但**到达路径**仍未知（入口钩 3 次 vs 改值 25 次）。
- **勘误二十条（正文 §2）**，影响结论的七条最容易再踩：① **编译壳 `cpu.compiled[ph]` 一次只执行一条指令** ⇒
  「orig 前 push／orig 后 pop」的 ctx 作用域栈**恒空**，改硬件返回址链 `c0/c1/c2` 作归因通道（族 C 因此才被看见）；
  ② **`p2log` 同 log 址不同例程**（bank4 与 bank6 的 `log$8020/$8058/$8065/$81CA` 内容全不同）⇒「同址同名」不成立，
  一律按 `phys`（本批 `[T9]` 与 §4 的落点分家都由它引出）；③ **总线写面从 frame 0 起记（影子重放必须如此）而帧末
  快照只在带内** ⇒ 混口径造出 `5314` vs `655` 假失配，`[A0]` 分两行、跨量具对拍必须传同一帧窗；④ **RMW 折叠口径不能
  进跨量具对拍**（advL3 折叠 655→438，差 217＝`cs6065` 折半站执行次数，正是 P5b25 §2 判据的反向印证）；⑤ 族 A 签名
  只认假返回址会漏 far 体内 `jsr` ⇒ 改按归属例程名判定；⑥ `which()` 用次序掩盖重叠 ⇒ 改集合式；⑦ 扫描环 `ph$08064`
  的 `pha/pla` 使环内 `c0` 是**被压的 Y**（`r=4e00, ph=null`），真调用者在 `c1`。其余十三条：变量 `B` 与 `[B]` 事件数组
  撞名（残洞打成 `[object Object]`）／残洞 key 漏 `c2`／`winOf` 未特判 `ph>=0x1C000`／调用目标比登记入口早 2 字节造成
  假「静态无进入者」／require 静态模块喷 stdout 且无导出／最近规范基址不能当归属／**`slot＝shift＋idxv` 是恒等式不能当
  证据**／间接 `($4),Y` 静态不可判定但运行时可解（未反解 14→0）／`$8279/$82c2` 静态无 JSR/JMP 只由体内 `beq` 落进
  且**本批补刀**（25 vs 3 ⇒ 到达路径不止一条）／`diffMain` 顶层 `SNAP`/`cnt` TDZ（假手术一跑就崩）／`[A5]` 站点键两套
  写法（归一化后 play1 4/8、advL3 7/8 自洽）／另有三条**附录打印口径**（隐含寻址助记符带伪操作数 `asl #$a8`、
  `which()` 空集合尾部多打 `NaN`、`diffMain` 差异单元只列数组型字段所以标量 `v34` 那行是空的）。
  收尾又给 `[A8]` 补了 **`[N]` 按槽路由分布**与 `b7($43,X)` 值分布两行——正文要引用「某些槽带内没有路由样本」这条
  负面证据就必须让它能从附录复算，三条分析附录因此重跑，**除这两行外与首版逐行相同**。
- 负面证据（正文 §6）：`$04A5&3==3` 本批两带仍无反证（也不翻案）；bank4 槽环两个门字段**无正反样本**
  （`$3e,X bit7` 全 1＝1574/1574 与 1410/1410；`$c1,X==#$1e` 命中 0/1574 与 0/1410）；**扫描环路由缺对照**
  （play1 `[N]` 只覆盖槽 {0,2,3}、advL3 {0,2,3,4,5}，**两带都没有槽 1 与槽 6**）；族 C 跳表 **84/96 项是空动作或纯 RTS**、
  族 A 的 28 项表两带只命中 1／2 项 ⇒ **静态清单不是运行清单**；**族 C 的派发次数本批没有直接观测**（环无入口钩，
  只证明「落在族 C 上的写确实落在族 C 上」）；smoke3 对 `$03e7` 无区分力（读点 0 次）。
- 未闭合：① `[A3b]` advL3「有族 A 现场但在括号外」60 条 vs「在括号内但无现场」13 条（括号收口位置 vs c 链只三层，
  两个解释都未排除；已验证写点自身全不在 `far_dispatch` 体内，尾声只有 `jsr $948f; rts`）；② **族 C 的到达条件**
  （`$36,X bit7`、`$003C,X bit7` 作用域、**`$43,X` 负值由谁写**：`ph$1816d/ph$1817d/ph$184af/ph$af90`…、`$43,X&$7f`
  值域、环入口钩缺失）；③ 第四条路径＝bank2 行为族（`object_scan_driver`←`far_wrap_bank2_8003`，`log$AD78` 静态无
  调用点、`log$AE66` 是 `($29),Y`＋`$AE79` 字节表间接派发，`c0` 常为 null ⇒ 三层链不足以证明它是独立派发）；
  ④ `ph$102b1` 的到达路径；⑤ `jsr $FC83` 身份；⑥ `$03e7` 身份；⑦ **bank 镜像只逐例核对 4 处**，勘误②目前还是案例集不是量表。
  老账照旧：候选派发模型**不命名 R-MOVE-2**（L2/L3 剩余 `$003C` bit5、上游判定作用域）、逻辑 tick 调度层未并进来、
  **R-MOVE-3**、E4/E1′（需 `$A4/$89`）、第四臂 0 观测、环 1 真·状态基址。
- 下一批 P5b27 三选一（建议按序）：① **族 C 到达条件＋`$43,X` 负值来源**（最贴 R-MOVE-2 边界，并补环入口钩）；
  ② bank2 行为族＋`far_wrap` 群（固定窗 `log$FCxx` 跳板）静态归属表，一次登记所有「跨窗 `jsr` 落点取决于运行时映射」
  的站点（顺带把勘误②做成普查）；③ `$03e7` 身份＋bank 镜像系统性普查。
- 产物：正文 `workshop/evidence/p5b26_second_dispatch_family.md`＋附录 `p5b26_static.txt`／`p5b26_play1.txt`／
  `p5b26_advl3.txt`／`p5b26_smoke3.txt`／`p5b26_l3_{play1_sham,advl3_wsham,advl3_redir,advl3_wkeep}.txt`／
  `p5b26_xcheck_{play1,advl3}.txt`／`p5b26_collect_logs.txt`／`p5b26_checksums.txt`；jsonl 不入库只记 sha256
  （`/tmp/p5b26/`：play1 `37a22bd7…`、advL3 `0b2e572f…`，两带各跑两遍逐字节相同；`f_advl3_wsham` 与 base 同 sha＝预期假阴性）。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/fardisp_static.js                                              # 静态家族表（[T1]–[T9]，与磁带无关）
  node tools/fardisp.js --tape tape_play1 --frames  6000 --win  3227-6000  --json /tmp/p5b26/f_play1.jsonl
  node tools/fardisp.js --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b26/f_advl3.jsonl
  node tools/fardisp2.js /tmp/p5b26/f_play1.jsonl                           # [A0]–[A8]
  node tools/fardisp2.js --diff /tmp/p5b26/f_advl3.jsonl /tmp/p5b26/f_advl3_redir.jsonl    # [L3]
  node tools/fardisp_xcheck.js /tmp/p5b26/f_play1.jsonl /tmp/p5b25/p_play1.jsonl 3227 5999 # 跨量具同帧窗对拍
  ```
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs
  后重跑）**0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b25 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。

## 2026-12-09 P5b27：族 C 的**到达条件**＝谁调用这个环 × 两级门各拦多少 × `$43,X` 负值由谁写（取证，零规则落地）

- **一句话**：P5b26 的四个未闭合项（①②④⑤）里，**到达与派发资格已闭合，改写腿语义仍未闭合**。
  **到达**＝bank6 副本 `ph$18020` 的入口**全部**来自 `ph$1edc3@main_frame_loop_ed88`（play1 787／advL3 1000，
  每帧恰一次，调用当时 `$8000` 窗恒 bk0=12）；bank4 副本 `ph$10020` 由 `ph$121eb@main_slot_scan_a1d3`（1574／1410）
  ＋ `ph$1fc8c@far_wrap_bank4_8000`（787／1801）进入，恒 bk0=8；**三条守恒逐条差 0、落点出两副本之外的站点 0**
  ⇒ P5b26 §4.4 的排除法升级为直接计数（那句 `ph$1edc3 jsr $8020` 确实执行，落进的是 **bank6**）。
  **未闭合项⑤结掉**：`jsr $FC83`＝`far_wrap_bank4_8000`（`lda $bfff/pha`→`lda #$04`→`jsr $ff2d` 换页→`jsr $8000`
  →bank4 `ph$10000` 跳板→copy4 入口）＝**族 C 与族 B 的耦合点**：`jsr $FC83` 写在圈体内 ⇒ bank4 整条 tick 链嵌在族 C 每一圈里。
  **负值来源**：`$43` 置负（0→1）**只有三站** `ph$81d7[slot_decay_tail_81ca]`／`ph$8d99[state15_init_8d91]`／
  `ph$a02a[slot_reset_deactivate_a026]`，且每次派发前最后一次 `$43` 写手也只有这三站（play1 742=168/36/538 全可归因；
  advL3 589 可归因＋**324 带内无写手＝带外播种**）；解除是三十来个站（含 `$45,X` 别名站＝槽 2/3 域）⇒ **置负窄、解除宽**。
- **门的拦截分布（直接计数，不再反推）**：槽扫描门 `$3C,X bit7` **无 mixed**（环 1 play1 787 进/787 跳、advL3 937/1063；
  环 2 advL3 864/2136、play1 环 2 全跳）；改写腿分流门 `$36,X bit7` **两带零正样本**（`[R]=0`，两带 `$36` 的 bit7 翻动也是 0）；
  跳板 `$43,X bit7`＝play1 742 派发/45 早返、advL3 913/24，**按跳板入口现场 (X,b7,l7) 分组后结果不唯一=0**。
  新口径：**决策变量只能取跳板入口现场，不能取圈首**——同圈内先跑 `jsr $FC83`→bank4 tick 链会改写 `$43,X`
  （drift play1 8/787、advL3 7/937，正是「按圈首分组出现同组两果」的根因）。
- 跳板恒等全中：入口==rts（787/937）、入口==jmpi＋提前 rts、表读==jmpi、**表读与静态 `[T9]` 逐项不符 0**、
  `k` 值域 `[0,51]`/`[0,88]` ⊂ 表长 96（越界 0）、`jmpi` 目标与紧随 `[H]` 归属不符 0；
  **82/86 表项未命中**（静态清单≠运行清单）、`l7=$7f` 的第二个 rts 出口 **0 样本**、**742/913 个派发圈内带内一次 `[K]` 都没有**
  ⇒ 族 C 在这两带**不接运动内核**（只写 `$43/$030F` 一类状态）。
- L3 六条（两次假手术先立口径：剥 IV 后整带 0 行差异＋多重集 0 差额）：**iv-36**（圈首 `$36,0` 0→128）⇒ 该圈 `gate36`
  的 `bpl` 翻转 ⇒ 落改写腿（`[R]in→sta(129→0)→rts` 齐全）**本圈无跳板无派发**，advL3 f18601 **跨带复现**；
  **iv-3c**（`$3c,0` 128→0）⇒ 该槽本圈被扫描门跳过，帧末分叉除注入格外还含 `q43[2]/q43[3]`＝**被一起跳过的内嵌 tick 链**
  （不是污染，是 §耦合点的同一条证据）；**iv-43**（圈首 `$43,0` 129→1）⇒ 跳板走提前 rts，**恰少一次派发**
  （`[S]tbl`＋`[S]jmpi`＋`[H]` 各少一份，`[K]` 不变），多重集双向各差 74/53043、帧末分叉 14/2773 帧；
  **iv-43t**（同一注入改在跳板入口 `ph$18081`）与 iv-43 **增量逐项相同** ⇒ 注入后 `jsr $86DF` 没改回 `$43`，真读点 `ph$18086` 的 `bpl` 随之翻转。
  三条口径：`$36 bit7` 两带无人清 ⇒ iv-36 之后整带走改写腿（`[R] 0→1427`/`0→1576`、`[K] 1620→1887`/`1955→2490`）＝合法级联；
  iv-3c 只裁「扫描门落空 ⇒ 圈体一律不执行」，**不能单裁跳板**；`$43,0` 与 `$3c,7` 同一字节 ⇒ `q3c[7]/q43[0]` 成对＝一格。
- 工具：新增 `tools/farreach.js`（`[A]` 环入口**两副本都挂**＋窗映射／`[L]` 圈首现场／`[B]` 12 个分支走向／`[R]` 改写腿／
  `[T][S][H]` 跳板＋跳表读＋目标入口／`[W]` far_wrap／`[J]` 两个跨窗站点／`[K][N][E]` 对拍钩／`[Z]` 六组写面／`[F]` 帧末快照；
  干预口 `--fld --at [--slot] [--and|--or] [--ivip <ph>]`）、`tools/farreach2.js`（`[C0]–[C8]`＋`--diff`／**`--forks`**（忽略
  `s/ic/lap` 的多重集双向差额＋全部帧末分叉）／`--xcheck`）、`fardisp_static.js` 新增 **[T10]**（环全部转移逐条解析到 phys＋
  `jsr/jmp` 目标全 ROM 站点普查并标同窗/跨窗/固定窗＋`$36/$3c` 写站普查 134/299；**[T1]–[T9] 未动**）。
- 勘误十四条（正文 §2），会直接造出假结论的四条：**⑩ `pad5` 只认 `ph$` 字符串而 `[T10]` 普查的 `ph` 是数字**（十进制串碰巧像
  十六进制）⇒ 静态/动态站点键永不相交 ⇒ 曾报「静态 134 站带内执行 0 站／带内出现但不在普查 7 站」，修后 7/9/23 站全落回普查、extra=0；
  **⑪ 跨量具写面对拍 A 侧漏套 B 侧地址过滤** ⇒ 把 16527 条自家独有的 `$36/$3c` 写算成「B 侧缺失」，修后 2229/2229、2866/2866 双向缺失 0；
  **⑨ `--fld` 零页警告阈值写成 `addr<0x10`** ⇒ 警告永不打印，第一次 iv-36 一次改四格（`$3b` 是环计数器、`$3a` 属 camera）＝clobber，
  该采集只留反例（`p5b27_l3_play1_iv36_allX.txt`）；**⑧ 收尾打印少一个 `+`**（字符串后接括号＝合法调用）⇒ `--check` 过、
  jsonl 已落盘、却在打印段 TypeError；叠加 `cd X && nohup node … &` 把 `cd` 一起后台化 ⇒ `MODULE_NOT_FOUND`：
  **上一会话「6 个后台采集静默消失」的真因，与内存/subshell 无关**。另：`$3b/$3a` 这类同址异变量标量写也在普查与写面里，
  **数组域＝监视地址段、槽＝addr−base 只是偏移**；帧末快照按扫描线/NMI 计时 ⇒ 抽掉一次派发会让帧边界移位，
  `bk0/bk1/v3b` 差异属时序相位不是状态因果。
- 自证：两条基线各跑两遍逐字节相同（play1 `2d3f8909…` 53043 行／advL3 `46316b09…` 67579 行）；挂钩缺失=0、未反解=0、
  写手未归属=0、`arr=?`=0；`[C6]` 影子重放 124740/89955 槽次失配 0；`[C7]` 与 P5b26 已发表数逐项相等
  （`[N]` 2361/3203、`[K]` 1620/1955、d>0 911/1585、`$43` 476/294、`$030F` 675/1230、`$0316` 869/655）；
  `--xcheck` 与 P5b26 `fardisp` 同帧窗交叉对拍 K/N/写面/帧末 `$43` 四项双向缺失全 0。jsonl 不入库（sha 见 `p5b27_checksums.txt`）。
- 未闭合：`$0369,X` 的来源与改写腿**写 4** 的分支（本批只观测到写 0）；copy4 入口第 1 层 caller 全 `null`（三层 c 链不足）；
  advL3 那 324 次播种值的写入时刻在带外；环 2 圈体（只跑 tick 链）无语义归属；老账照旧（`ph$102b1` 到达路径、`$03e7` 身份、
  bank2 行为族与 far_wrap 群归属表、bank 镜像普查、`$E0 bit4`←NMI 的生命周期、R-MOVE-3、E4/E1′、第四臂、环 1 真·状态基址）。
  **候选派发模型仍不命名 R-MOVE-2**（族 C 这条新路径与 bank2 `log$80AD` 环的关系还没进模型）。
- P5b28 三选一：① 六个 caller 的参数生命周期逐个闭合（推荐：族 C 到达条件已明，可正式问「哪个 handler 从哪取运动参数、
  为什么改、改完流向哪里」；`$81CA` 折半 721/721 直证，其余五站 `d_scan=0→d_K>0` 装载路径未归属，158 例「非运动 handler 但 d>0」无语义）；
  ② `$0369,X` 来源＋写 4 分支，并找一条能**自然**触发改写腿的观测带，把「两带零正样本」这条负面证据变正面；
  ③ far_wrap 群与 bank 镜像普查（把「跨窗 jsr 落点取决于运行时映射」做成量表，顺带解决 copy4 第 1 层 caller 与 `ph$102b1`）。
- 命令速查：
  ```
  cd implementations/js/games/doubledragon_js/workshop
  node tools/fardisp_static.js > p5b27_static.txt                            # [T1]–[T10]
  node tools/farreach.js --tape tape_play1 --frames  6000 --win  3227-6000  --json /tmp/p5b27/r_play1.jsonl
  node tools/farreach.js --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b27/r_advl3.jsonl
  node tools/farreach2.js /tmp/p5b27/r_play1.jsonl                            # [C0]–[C8]
  node tools/farreach2.js --forks  /tmp/p5b27/r_play1.jsonl /tmp/p5b27/p_iv43s.jsonl
  node tools/farreach2.js --xcheck /tmp/p5b27/r_play1.jsonl /tmp/p5b26/f_play1.jsonl
  # 干预：--fld 0x36 --at 3400 --slot 0 --or 0x80（advL3 用 --at 18601；--ivip 0x18081 把施加点移到跳板入口）
  ```
  play1 一趟 50–60 s、advL3 3–5 min；**干预采集分批跑、跑完必查产物**（勘误⑧会静默失败）。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后重跑）
  **0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b26 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。
- **交接状态**：本批已提交 `7e68152`（**未 push**，HEAD 起点 P5b26 `f97407f`）；工作区余下三处改动（`implementations/rust/README.md` 与 sabotage-semantic 两个 src）属另一 agent 的 sabotage 工作，本批未触碰、未 stage；下一批按 P5b28 三选一（推荐①六个 caller 的参数生命周期）另起批次，零规则落地纪律不变。

## 2026-12-09 P5b28：运动内核 caller 站的**参数生命周期**＝哪个 handler 从哪取参数 × 为什么改 × 改完流向哪里（取证，零规则落地）

- **一句话**：两带 3575 次内核入口的 `d=$0316`／`θ=$030F` **逐例归因完毕（UNPROVEN=0）**——
  `θ` **两带全部透传**（3575/3575，θ 写手站首次成表，主站 `ph$181bd` 只写槽 0）；`d` 有 **2346 例透传**
  （play1 808／advL3 1538），其余只有**折半／装载／清零**三种形态，且**六站「调用内核之后再写本数组」＝0 例（两带逐例）**。
  流向：参数不在内核里消耗，而是**跨圈留在槽数组**里等下一个消费者（下一次读到相同值 800/1514、`d=0` 709/370、已变 108/66）。
- **两处实质修正**：① **「六个 caller」是带性质不是内核性质**——advL3 出现**第七站** `ret$9961@ph$0995f`
  （`state60_65_countdown_9933`，idx 96–101）**217 次**，100% 归第二条折半站 `ph$09959 lsr $0316,X`（真 RMW，434 写＝217 执行）；
  ② **158 例「非运动 handler 但 d>0」的主解释是「参数不归它改」**（play1 132/158、advL3 235/245 体内一条写站都没有；
  静态 [V6] 另有 54 个 kind=none 索引体内零写站），真写 `d` 的只有 26＋10 例。
- **L3 四条**（两次假手术先立口径：剥 `s/ic/lap/iv` 后整带 0 行差／0/2773 分叉；advL3 假手术与基线同 sha）：
  冻装载站 `ph$08204`→该圈 K 的 d 2→0 并出 K0、后续 `[A]` 全消失；冻折半站 `ph$081ce`→d 1→2、`[A]` 跟着改用 d=2；
  改道 `--mov 13`（kind=none）→该圈装载与 K 双双消失、`d` 原样存活（**158 例通路的因果复现**）；
  advL3 冻 `ph$09959`→**冻结反而造出运动**（d 0→1、K0→A，分叉只 2/2000 帧且只有 `q316[4]`）＝折半是内核之前的熄灭器（反向证据）。
  **新口径**：`[A]` 臂事件跨 VBlank（`K`@f3519 的臂落在 f3520），「运动有没有发生」只能按执行流顺序读。
- **对拍**：v3 golden 帧末 19411 槽次失配 0、K 多重集 1620 条 θ+d 失配 0、`T=1822==2×A`；
  与 P5b25/P5b26 两套独立量具**四份** xcheck 双向缺失全 0（K 1620/1955、未折叠写 869/655、帧末 19411/14000 槽次）；
  两带各跑三遍逐字节相同（play1 `71a38743…`／advL3 `0a55c6da…`，其中一遍是**修补量具后**的复跑）。
- **量具勘误十二条**（正文 §2，四条会造假结论）：① **RMW 回写腿**被当独立预测 ⇒ advL3 虚报 4 条「预测不符」
  （与该站 4 例 `>0→0` 同帧同槽；play1 折半站是 `lda/lsr/sta` 只 1 条总线写所以恒 0），现两口径并列；
  ② **JSR 返回址＝+2 不是 +3**（静态 82 处 ret 列，否则静态/动态站点键永远差 1）；③ 数组归属按**写指令基址**不按区间
  （advL3 V 侧 555 条同址异变量）；⑫ **后台采集要 `setsid` 且必须校验 jsonl 落盘**（advL3 `r2` 日志齐全但 jsonl 没落盘）。
  另：`kCallOf` 的 `tailjmp` **恒真 255/255** ⇒ P5b25 附录 `内核=`／`/K` 列作废（其正文未消费该字段，结论不受影响）。
- **新工具**：`tools/callerparam_static.js`（[V1]–[V7]）、`tools/callerparam.js`（采集，干预口 `--wkeep`／`--fld…--mov`）、
  `tools/callerparam2.js`（[D0]–[D7]＋`--golden`/`--p5b12`/`--xcheck`/`--diff`）。
  证据 `workshop/evidence/p5b28_caller_param_lifecycle.md`＋附录 15 份（`p5b28_{static,play1,advl3}.txt`、
  `p5b28_l3_play1_{sham_and,sham_or,wkeep_load,wkeep_decay,mov43}.txt`、`p5b28_l3_advl3_{sham,wkeep9959}.txt`、
  `p5b28_xcheck_{play1,advl3}_{p5b25,p5b26}.txt`、`p5b28_collect_logs.txt`、`p5b28_checksums.txt`）；jsonl 不入库只记 sha。
- **命令速查**（`WS=implementations/js/games/doubledragon_js/workshop`，node 全路径 `/home/ft/.nvm/versions/node/v22.23.2/bin/node`）：
  ```
  cd $WS
  node tools/callerparam_static.js > /tmp/p5b28/static.txt                       # 静态层，秒级
  node tools/callerparam.js --tape tape_play1 --frames  6000 --win  3227-6000  --json /tmp/p5b28/c_play1.jsonl
  node tools/callerparam.js --tape tape_advL3 --frames 20000 --win 18000-20000 --json /tmp/p5b28/c_advl3.jsonl
  node tools/callerparam2.js /tmp/p5b28/c_play1.jsonl --p5b12 --golden tapes/trace_play1_v3.jsonl
  node tools/callerparam2.js --xcheck /tmp/p5b28/c_advl3.jsonl /tmp/p5b26/f_advl3.jsonl
  # 干预：--wkeep <写手phys> [--wframe F] ／ --fld 0x43 --at F --slot S --and|--or|--mov；后台一律 setsid nohup … < /dev/null & disown
  ```
  play1 约 2 min、advL3 约 4 min；`pkill -f "[c]allerparam\.js"`（否则杀掉自己的 exec_command）。
- **P5b29 三选一**：① **折半的到达条件**（推荐：谁进 `idx0` 与 `idx96–101` 两条腿、什么状态才折半——两带已各有独立证人
  `ph$081ce`/`ph$09959`，且 iv-wkeep-decay／iv-wkeep9959 已有因果）；② 装载站的**值来源链**（`ph$08204` 表内容与 Y 的来源、
  `ph$0826e` 的 Y、`9fc5` 共享尾五个装载站按 idx 展开）；③ 那 26＋10 例「非运动 handler 真写 `d`」的写站门槛条件
  ＋ 132/169 例「路过」的状态归属。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后重跑）
  **0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b27 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**（对方 P13 已自成 `3694a86`）。
- **交接状态**：本批提交后**未 push**；下一批按 P5b29 三选一起新批次，零规则落地纪律不变
  （候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接、五层继续分开）。

## 2026-12-10 P5b29：折半的**到达条件**＝谁把路由送进折半 idx × 什么状态才折半 × 倒计时类怎么离开（取证，零规则落地）

- **提交 `3f5a580`**（HEAD←`7026f62`＝另一 agent 的 sabotage P13），**未 push**；工作区干净，sabotage 未触碰未 stage。
- **本批只裁 P5b28 三选一里的 ①**（折半的到达条件）。三层判据：静态 `tools/decayreach_static.js`（[W1]–[W5]）、
  动态 `tools/decayreach.js` 采集＋`tools/decayreach2.js` 分析（[E0]–[E7]）、因果＝字段注入干预（假手术先立口径）。
- **三问的答案**：
  1. **折半无条件**——静态 CFG 删站判据：删掉 `ph$081ce`／`ph$09959` 后例程入口到不了任何出口 ⇒ 每条路径必过。
     所以「什么状态才折半」在站内问不出来，等价于「路由怎么进这两个 idx」＋「怎么留在那儿」。
  2. **到达＝站外写手**：两带 **115 段全部 fresh、全部可归因**（play1 75/75 由 7 站、advL3 40/40 由 10 站，播种 0）。
     折半 idx 的到达值只有一个字面量 `0x00`（111/115 段）；主写手 `flip_toggle_b21a@ph$1322d`（**别名基址 $45**）×28／×11、
     `stream_strip_high_9fb1@ph$09fb3` ×21／×8。倒计时 idx 只有一条通道被走到＝`script_state_switch_8318@ph$1037e`
     写 `0x65`（4 段），其三条入边是状态链 **`0x6a→0x6b→0x65`**（脚本三级推进落进倒计时，不是一击设定）。
  3. **持续＝站内 park**：`ph$081d7 ora #$80/sta $43,X` 幂等（bit7 置位、低 7 位不变 ⇒ `& $7f` 定标后仍落回 idx0）
     ⇒ 721 次折半只对应 **75 次到达**（advL3 364→40），最长段 107／125 次，**没人逐 tick 重写路由**。
- **尾巴形状**（新结论）：一次到达至多 **2 次**非零折半，之后整段 `0→0` 空转（661/721、330/364）。
  折半既不是逐帧衰减器也不止是熄灭器——**减半次数由装载值一次定死**。
- **倒计时 `$55,x`**：init 腿自装 `0x20` → fall through `dec`；217 条 dec 里 **213 是同站后续圈**，4 段参数全来自本站 init；
  到 0 仅 2 次 ⇒ 进改写腿 2 次、**表值 0 被 `beq` 跳过 ⇒ sta 0 次 ⇒ 槽自留 96–101**。
  **腿稀少的原因＝回绕**（到 0 后无人重装载，`dec` 把 `$55` 折回 255，下次到 0 还要约 255 圈）。
  表 `$9963` 定界 `ph$09963–ph$0996f`（13 字节），非零 2 项（`$bf=0x14`→idx111、`0x16`→idx102，尾都 none），
  不含折半/倒计时 idx ⇒ 改写腿只能带出 96–101。
- **一条作废的负面证据**：首版「没有任何常量站直接写 0x60–0x65」＝单值解析漏多分支汇聚入边的产物，已被动态否证。
  补 `[W2c]` 候选常量集（正向 reaching-definition，`csMerge` **只放宽不收紧**）：30 站点单值≠候选集、19 条判据改变、
  倒计时侧新增可达 4 条。`$43,x` 形态普查 133（已证对齐 117／未对齐 16），对照 `CPS.formCensus` 只有 21 条（少 `zp,X`）。
- **对拍**：v3 golden 帧末 19411 槽次失配 0、K 多重集 1620/1620 双向缺失 0、`T=1822==2×A`；
  与 P5b28 量具四份交叉对拍双向缺失全 0（`[S]` 2361/3203、`[K]` 1620/1955、帧末 19411/14000）；
  两带各跑四遍 sha 逐字节相同（play1 `e7448a32…` 15752 行／advL3 `d462809a…` 18865 行——**上一版 HANDOFF 里 advL3 的尾号记错，以本行与 `log_advl3.txt` 为准**）。
- **L3 八条**（三次假手术逐位 0 差异、分叉 0/2773 与 0/2000）：
  `iv-mov0` 该圈路由 idx2→idx0 ⇒ **凭空多一条折半**并接 `K(d=1)`＋臂，首分叉只 `q43[2]/q316[2]`，S/H/F 不变而 `D 721→1045`＝park 级联；
  `iv-mov13`（kind=none）该圈折半与内核双双消失；`iv-decay_gone` 改道 ⇒ **折半消失**且 `q316[3]:1→2`；
  `iv-55to1` **改写腿入口从 f18942 提前到 f18882**，297 个分叉帧全含且只含 slot5 ＝「唯一触发条件＝`$55,x` 减到 0」的因果；
  `iv-mov65` `H ph$81ca→ph$9933` ⇒ **折半总数 364 不变、站点此消彼长 147→140／217→224（dec 同步 217→224），K/A/P/S/H/F 全不变**
  ＝两条折半站在内核边界等价；14 个分叉帧全 slot2。全带计数来自把干预 jsonl 重过一遍分析层（附录 `l3stats_*`），不靠肉眼读 diff。
- **量具勘误七条**（正文 §2，三条会造假结论）：① **[E2] 到达判据颠倒**（`jsr $a026` 在路由后折半前写 `$43` ⇒
  四段倒计时被记成 a026 让它到达；改成路由现场写手快照）；② **[E4] 装载→dec 配对不成立**（`$55` 是多例程共用计时数组，
  改按同一 dec 站的连续段）；③ **静态单值解析漏汇聚入边**＋建图五坑（`&0xffff` 把 `ph$1037e` 折成 `0x318`、
  reaching-def 是**正向**流、直线扫必须 kill、**kill 记未知而非无候选**、**gen 必须清未知位**）；
  ④ `[Y]sta` 快照要在 `orig` 之前（否则 `pre==post`，真迁移被读成没迁移）；⑤ 打印少括号→整行 NaN；
  ⑥ `--slot N` 落点 `$43+N` 与「基址 `$45` 别名索引站」是两回事；⑦ `S.slot`（扫描 Y 槽）≠`S.X`（当时 X 寄存器）⇒ 语义归属用 `slotI`。
- **负面证据**：sta 腿两带 0 样本（造它要同时改 `$bf,x`＋`$43,x`，超单变量口径）；play1 带内倒计时 0 样本；
  带内 `$bf,x` 只有 `0x00/0x02/0x06/0x0a/0x17`（观测面＝路由现场快照，非逐写）；`$9A71` 表通道 0 次动态观测；
  133 条形态命中里 16 条未落已证 spans；候选常量集是上界近似（4 条新增可达只有 1 条被走到）；advL3 无 v3 golden。
- **新工具**：`tools/decayreach_static.js`、`tools/decayreach.js`、`tools/decayreach2.js`；
  证据 `workshop/evidence/p5b29_decay_arrival.md`＋附录 19 份（`p5b29_{static,play1,advl3}.txt`、
  `p5b29_l3_*`（8）、`p5b29_l3stats_*`（5）、`p5b29_forkslots.js`、`p5b29_collect_logs.txt`、`p5b29_checksums.txt`）；jsonl 不入库只记 sha。
- **命令速查**：
  ```
  cd $WS   # WS=implementations/js/games/doubledragon_js/workshop
  node tools/decayreach_static.js > /tmp/p5b29/static.txt
  node tools/decayreach.js  --tape tape_play1 --frames  6000 --win  3227-6000  --json /tmp/p5b29/d_play1_p1.jsonl
  node tools/decayreach2.js /tmp/p5b29/d_play1_p1.jsonl --golden tapes/trace_play1_v3.jsonl --xcheck /tmp/p5b28/c_play1.jsonl
  # 干预：--fld 0x43|0x55 --at F --slot S --and|--or|--mov V；后台一律 setsid nohup bash -c '…' & disown，并校验 jsonl 落盘＋sha
  node tools/decayreach2.js --diff|--forks base.jsonl iv.jsonl
  ```
  play1 约 2 min、advL3 约 4 min；清理用 `pkill -f "[d]ecayreach"`（同一命令行不要再出现该字面串）。
- **P5b30 三选一**：① **改写腿两去向**（idx111 `state75_relay_9b2f`／idx102 `state66_relay_9970`，尾都 none）的状态语义
  ＋找一条 `$bf,x∈{0x14,0x16}` 的观测带（**推荐**：本批唯一「静态有／动态零」的一层）；
  ② 装载站的**值来源链**（`ph$08204` 表内容与 Y 的来源、`ph$0826e` 的 Y、`9fc5` 共享尾五个装载站按 idx 展开）；
  ③ 非运动 handler 的写站门槛＋ P5b28 那 132/169 例「路过」的状态归属。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后重跑）
  **0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b28 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。
- **交接状态**：本批提交后**未 push**；下一批按 P5b30 三选一起新批次，零规则落地纪律不变
  （候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接、五层继续分开）。

## 2026-12-10 P5b30：改写腿的**两个去向**是什么 × `$bf,x` 能不能被写成表里的非零项（取证，零规则落地）

- **本批提交＝`ba03898`**（未 push）；接手时 HEAD＝`5053585`（P5b29 交接落笔），其间另一 agent 在
  sabotage 侧另有提交（`7026f62`／`060f104`／本批提交前的 `fec65b7` P13 敌机更新），**本批全程未触碰、未 stage**
  （提交前 `git diff --cached --name-only | grep -ci sabotage` = 0）。
- **只答两问**（P5b29 未闭合清单里唯一「静态有／动态零」的一层）：**Q1 两个去向＝换态中继，不是运动状态**——
  `idx111/state75_relay_9b2f` 与 `idx102/state66_relay_9970` 体内都是 `bmi` guard →（**只有 idx111** 有
  `$bf,x==$16` 快路径：`$43,x=#$6c` 后 `rts`）→ `jsr $a026`（park 选择子＋清 `$55/$5c/$031d/$0335`、`$032d=$ff`）
  → `lda #$34`／`#$30` `jsr $a370` 换态 → 条件清 `$3c,x`；**运动尾都 `kind=none`** ⇒ 目的地本身不产生运动。
  唯一接回运动的静态边＝idx111 快路径 → `idx108/state72_table_9a9e`（`kind=tail9`，`$9ad2→$9a31→$9a59→$9fbf`
  直线三连必到 `$9E38`），且它**同时要求** `$43,x=0x6f` 与 `$bf,x=0x16` 由两条独立通道在同一槽碰头。
  **Q2 能装**：按写指令基址看 13 条已证 `$bf` 写站一条也装不出 `0x14/0x16`，这条初判被**通道解构推翻**——
  通道 A＝类别表腿 `ph$1332c`（`slot_classify_b2dd`；`cat∈{1..7}`、cat3/cat5 早退 ⇒ 索引 {0,1,3,5}，
  表在取数指令自身 bank＝phys `ph$13364–ph$13369`＝`12 14 15 16 17 1a` ⇒ 可装 `{12,14,16,1a}`）；
  通道 B＝流程序字节腿 `ph$19345`（`slot_stream_spawn_92f7`，值＝流程序一字节，静态无界；
  花名册 phys `ph$1851c` 非零项 `14/15/16/17/1a`）。
- **33 带 1,689,100 帧普查**（静默变化 0、未反解 0）：`0x16` 有自然样本（`tape_advL4` 自有 2／路由现场 306／帧末 634；
  `tape_play_l12` 11／3,920／94,603），**`0x14` 三口径全 0** ⇒ 「改写腿→idx111」只有注入的存在性证明。
  写手要按带分开：advL4 全部通道 B；play_l12 的 11 次＝**通道 A 8 次**（firstF f9826，落槽 s4:4／s5:7）＋通道 B 3 次；
  **喂给改写腿的 `0x16` 由通道 B 在 f9398 装载**（通道 A 首写晚于第一条自然 sta ⇒ 同值复写）。
  **通道 B 写出过 `0x12`（4 次）而 `0x12` 不在花名册非零项里** ⇒ 花名册是**上界式推断、不是校验器**。
- **一条作废的旧结论**：P5b29 说造 `sta` 腿要同时改两个变量 ⇒ 只能等自然样本——**错**：`ph$09957 sta $43,X`
  就是改写腿体内那条 `$43` 写指令，单改 `$bf,x` 一字节就够；自然样本也存在（`tape_play_l12` **sta 真执行 10 次**，
  10/10 在**下一个逻辑 tick**（Δ帧恒 2、Δtick 恒 1）把该槽路由到 `idx102`；带内 idx102 入口 658 次＝s4:256／s5:335／s6:67，
  idx111 只 2 次且归属 `ph$0b0f8 state_if_negative_b0ee 238→111`）⇒ P5b29 的「两带 0 样本」是**观测带选窄了**。
- **L3**：假手术两次（IV 触发=1、剥 IV 行后 4870 vs 4870 **无差异**、多重集 0/0、帧末分叉 0/900）；
  `--mov 0x14` → `l7 101→111`、idx111 19 次／idx102 0；`--mov 0x16` → `101→102`、idx102 54 次／idx111 0（与自然样本逐字段同形）；
  两条首分叉都只 `q43[5]`。**反向冻结** `--wkeep ph$09957` 全带拦 14 次 ⇒ `H` 由 `{101:350,102:658,108:80,111:2}`
  变 `{101:2979,**102:0**,108:50,111:2}` ⇒ **idx102 的 658 次入口 100% 由那条 sta 造成**，idx111 两次不变。
- **勘误十一条**（正文 §8；②③⑤⑪ 会造假结论）：最重的是 **② `--at` 精确帧落在该槽未被路由的帧 ⇒ 干预静默不触发，
  而假手术照样全绿＝假通过**（第一轮六份 sha 全同）⇒ 已给 `tools/decayreach.js` 加 `--ge`＋对 `ivFired==0`／`wfltHit==0`
  打 `!!警告 … ⇒ 本批 L3 不成立`，并实测**修补对无干预运行零影响**（修补前后基线 sha 逐字节相同 `cfef799a…`）；
  以及 ⑤ 聚合脚本非贪婪正则截断 JSON 值域 ⇒ 差点入册假负面证据；⑪ **草稿先于普查定稿＝把「还没观测到」写成「观测不到」**
  （通道 A 从「至今 0 次」更正为「play_l12 被走到 11 次」）；另立新口径：**写手键记写指令起始 PC 并附写入事件 PC**
  （`ph$09957`/事件 `ph$09959`、`ph$0b0f8`/事件 `ph$0b0fa`）。
- **未闭合新增**：`0x14` 仍未区分「ROM 不产生 cat2」与「产生但 33 带没走到」（未采 `$6,x=$6a,x` 类别值分布与 `ph$1332c` 逐次 cat）；
  `ph$0b0f8` 上半段（`($29)` 指针由谁装载、`0x6f` 从哪条流程序字节来）；`$A370(#$30/#$34)` 各装哪条流程序、
  park 期每 tick 重复换态是否幂等；`$C006(#$22)/#$24` 远跳表落点；`$bf,x` 作状态向量的完整值域语义；
  老账照抄 P5b29。idiom 差异**只登记不改文件**：`statesvc.js` 的 `state60_65_countdown_9933` 注记第 4 项写 `00`，实字节 `0x66`。
- **量具**（都是只增观测不改行为，已验证）：新 `tools/bfscan.js`（轻钩全带普查，补了「自有站×值×落槽」打印，
  33/33 份输出剥掉该行后与旧输出逐字节相同）、新 `tools/bfreach_static.js`（[X1]–[X7]，`[X3]` 悬空 [X8] 引用已改指 §5）、
  `tools/decayreach.js`（`--ge`＋警告）、新 `evidence/p5b30_census.py`、新 `evidence/p5b30_chain.py`
  （**实际路由 idx 用 `l7` 不用 `[H].h`**；本批加了「按(实际 l7,槽)计数」与「到达段首写手归属」两行）。
  速查：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node; cd $WS
  $NODE tools/bfreach_static.js > /tmp/p5b30/static.txt
  /usr/bin/python3 evidence/p5b30_census.py /tmp/p5b30/scan2      # 33 带普查聚合（后台 setsid nohup＋校验落盘＋sha）
  /usr/bin/python3 evidence/p5b30_chain.py [--slot 5 --from 9607 --to 9650] <jsonl>
  $NODE tools/decayreach2.js --diff|--forks base.jsonl iv.jsonl   # 自动剥 IV 行与 s/ic/lap/iv
  # 干预：--fld 0xbf --at F --slot S --mov V **--ge**（不给 --ge 会静默不触发；出现 !!警告 ⇒ 本批 L3 不成立）
  ```
  jsonl 不入库；sha 见 `evidence/p5b30_checksums.txt`（poke_lvl2 基线四份同 sha、p12 双跑 `618c72ee…`、advL4 双跑 `3485550b…`）。
- **P5b31 三选一**：① **`idx111` 通道的值来源链**（`ph$0b0f8` 的 `($29)` 指针族由谁装载、`0x6f` 从哪条流程序字节来；
  **推荐**：目前唯一「动态有证人、静态只到入口」的一层）；② 两去向换态之后（`$A370(#$30/#$34)` 装哪条流程序、
  park 期重复换态是否幂等——会跨进 R-MOVE-3 地界，选它要先划边界）；③ **`cat==2` 为什么不出货**
  （采 `$6a,x` 类别值分布与 `ph$1332c` 逐次 cat／早退档，直接裁掉未闭合第 1 项）。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后）**0 警告**、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b29 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。
- **交接状态**：本批提交后**未 push**；下一批按 P5b31 三选一起新批次，零规则落地纪律不变
  （候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接、调度／槽扫描门／运动派发候选／选择子与参数生命周期／
  运动数值(R-MOVE-1) 五层继续分开）。

## 2026-12-10 P5b31：`idx111` 通道的**值来源链**（写进 `$43` 的 `0x6F` 从哪来）（取证，零规则落地）

- **本批提交＝`8b7b740`**（未 push）；接手时 HEAD＝`189b047`（P5b30 交接落笔），其间另一 agent 在 sabotage 侧
  继续改 `semantic_routines.rs`／`routine_equiv_tests.rs`（工作区里始终是脏的，**本批全程未触碰、未 stage**；
  提交前 `git diff --cached --name-only | grep -ci sabotage` = 0）。
- **只答一问**，一句话结论：

> **`0x6F` 不是任何代码里的常量写入**，而是流程序记录 `ph$0bdaa`（log `$BDAA`）的**第二个字节**，
> 由记录指针表 `log $BA32`→phys `ph$0ba32` 的 **idx 110（`0x6E`）** 指到它；该下标＝`($0E&$7F)`，
> 而 `$0E` 是**记录属主槽在装载站入口那一刻的 `$43` 快照**（`ph$0adc6` 两臂 `ph$0adee`/`ph$0ae0b` 写入，属主槽号进 `$12`）
> ⇒ **表下标不是运动参数也不是状态号，就是被 park 住的那个选择子本身**。
> 完整链：`$bf=0x16` →`pairrespawn_9004@ph$0905f` 装 `l7=110` →`a026@ph$0a02a ora #$80` 变 `0xEE`
> →`ph$0ae21` 读表 →`$29:$2A=$bdaa` → 派发器读 `opcode=0x0F` → 门 `lda $43,X/bpl`（bit7）→
> `ph$0b0f8 sta $43,X`（起始 `ph$0b0f8`／事件 `ph$0b0fa`）→ 下一圈扫描环用**动画表 `ph$80CA`** 取 idx111。

- **静态**（`tools/streamptr_static.js`，[S1]–[S8]＋新增 [S5e]，645 行）：三处签名（派发器 `ph$0ae66`、装载站 `ph$0ae21`、
  op0F 例程 `ph$0b0ee`）**全 32 bank 各唯一**；向量表 18 项 ⇒ 派发域 `[0x00,0x11]`，写 `$43,X` 的 op 只有 0x03/04/05/06/0F；
  表窗按下标定义域定界＝**128 项**，121 项可派发、`idx121–127` 7 项不可；游走集 **258 节点／子流边 58／adv 断链 6**，
  集内 op0F 节点 10 个而操作数 `=0x6F` **唯一＝`ph$0bdaa`**；补集 [S6]：全 256KB `0f 6f` 只有 4 处，可读窗内只有同一条
  ⇒ 游走集（下界）＋补集两条合读才是**静态唯一候选**。
- **★ 本批自己否证的一条静态结论**（已在工具内改正并新增 [S5e]）：`0xEE→0x6F` **不是同一张表的自解锁对**，是**两张表**——
  记录指针表 `ph$0ba32`（装载站索）vs 动画 handler 表 `ph$80CA`（扫描环索 `×2`）；顺带两条事实：记录表 `idx0x6A–0x6D`
  **四项同名**（都指 `$BDA0`）⇒ 下标到记录不是一对一；park 期该槽动画表项 `idx0x6E`＝`state74_snd_9b12` 运动尾 **tail9**
  ⇒ **「park 住的槽」≠「不产生运动」**（advL4 自然证人前两圈正是 `l7=110 bit7=1` 且各有一条 `K d=5 θ=192`）。
- **动态**（`tools/streamptr.js`，链拆四段各自可反证；两带各双跑逐字节相同：advL4 `8fdf381a…`、p12 `bd3eee00…`）：
  臂写 `$0E` 的**快照口径** 51/51 成立而**快照≠当下 `$43[owner]` 有 4 次**；表读 52 次**预测≠实际 0**
  （口径必须照抄 `memory.js read()`：那片在 `erase` 范围内，CPU 经 `codeConst` 读 `AA BD`）；
  `[D]` 411 次 **opcode≠ROM 0**、`[L]→kth=1` 配对 51/51；op0F 三段 advL4 1/1/1、p12 2/2/2，现场自矛盾 0、门跳过 0；
  `$0E` 下标值域 `{110}`／`{45,49,51,56,102,110}`，**`idx≥121` 两带 0 次**。
- **`$29:$2A` 极热**（900 帧 110,728 次／173 站；3,900 帧 511,557 次／211 站，家族内仅 10／922）⇒ 默认 `--ptr fam`＋聚合，
  并用**三条同口径判据**证明聚合不是少看（all 的 PTR 事件数==fam 自有合计 110,728/131,803；剥 PTR+seq 后事件流
  3,455/5,003 条逐条相同含 `ic`；聚合表集合相同）。家族内入流恰好四类站（装载站、公共尾、子流字跳板、表跳板）。
- **L3 六条**（两次假手术先把口径立住：剥 IV 行后 3,465 vs 3,465 **无差异**、多重集 0/0、分叉 0/900，两份 jsonl 同 sha）：
  ① `--mov 0xb6` 改指针 ⇒ **写入值 `0x6F→0x10`**（记录第 2 字节@`ph$0bdb7`），首分叉只 `q43[4]:111→16`；
  ② `--fld $0e --mov 0x6f` 换表项 ⇒ `kth=1` opcode `0x0F→0x02`、**`[O]/[OG]/[W]` 全 0**、`l7=111` 归零；
  ③③′ `--wkeep ph$0b0f8` 两带拦 1／3 次 ⇒ `l7=111` 路由 1→0 与 2→0（advL4 的 `idx108` 入口 10→0）
  ⇒ **两带内全部 idx111 到达 100% 由这条 `sta` 造成**；冻结后同一记录在 f11426/f12172 **再次**进入 op0F（bit7 从未被清）。
  **口径警告**：冻结拦的是**总线写**，`sta` 仍执行 ⇒ `[W]` 计数不降，判据看 `[IV] chan=wfilter` 与 `[P]` 的 `v/l7v/b7v`。
- **更正 P5b30 两处**：p12 第二证人「其后无 K」不成立（f11259 有 `K d=1 θ=192 l7=108`）；
  写回→下次路由 Δ帧 以本批为准（1/0、1/0、0/0），早先的 2/1 出自**量具修补前**那份采集（其 `[L]` 预测字段作废）。
- **勘误十一条**（①②③⑥⑦ 会造假结论，正文 §8）：`rdAny` 照抄 `read()`；`hook()` 同址嵌套＋一条误留 `hook()` 打坏派发；
  `[O]` 不入流使门跳过变负；臂写是入口快照；`--ptr all` 195 MB ⇒ fam＋聚合必须配同口径判据；
  **`--wkeep` 不吃 `ph$` 前缀（`parseInt("ph$0b0f8",10)=NaN`）⇒ 过滤器静默永不命中，幸 `!!警告` 兜住**
  （修 `NUM` 时**不能**把无前缀裸数字改判 16 进制，`--at 10992` 是帧号；修后无干预基线 sha 逐字节相同）；
  `--stats` 崩在 `json.dumps(集合)` ⇒ 该行之后全部统计静默丢失；adv 回找逐字节回退会**伪造常量 adv**；
  `[S1]` 用 `idxReg` 标同址异变量；**采集自伤两条**（后台命令漏 `cd` 全带空跑；`pkill` 的匹配串写在同一行命令行里
  把自己与刚启动的三份采集一起杀——字面串纪律适用于**同一行的其它命令**）。
- **未闭合**（正文 §9）：`idx121–127` 带内 0 次；`$0E` 家族外 4 条写站（`ph$0bf45`/`ph$1c374`/`ph$1d3ed`/`ph$1e810`）
  触发条件未取证；op0F **其余 9 个节点**（`0x76/0x49/0x7e/0x67/0x75/0x6c`）同形状但未裁 ⇒「park→恢复」目前只在这条通道有三层证据；
  `ph$0bdaa` 无主/数据、被哪些选择子共享未归属；173/211 个复用装载者只到聚合层；`state_transition_a370` 的
  `sta $29`（`ph$0a376`）／`sta $2a` 角色未裁；上游一跳 `lda $908f,Y`（`Y=0x16`）实读 `ph$090a5`，**落在已证 span 末 `ph$090a0` 之外**
  ⇒ `tableBound` 的 `min(span 末,下一入口)` 在表跨 span 末时会**切短**；`$A370(#$34)` 装哪条流程序与 park 期重复换态幂等＝R-MOVE-3 地界。
  idiom 差异**只登记不改文件**：`entities.js` 家族头注「`$11`=己方、`$12`=对方」与字节口径（`$12`＝属主槽）不一致。
- **量具速查**（都是只增观测不改行为；jsonl 不入库，sha 见 `evidence/p5b31_checksums.txt`）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node; cd $WS
  $NODE tools/streamptr_static.js > /tmp/p5b31/static.txt                       # [S1]–[S8]＋[S5e]
  $NODE tools/streamptr.js --tape tape_advL4 --frames 11200 --win 10300-11200 --ptr fam --json b.jsonl
  $NODE tools/streamptr.js ... --iv-hook 0x0b0ee --fld 0x29 --at 10992 --ge --gate --mov 0xb6   # ① 指针改道
  $NODE tools/streamptr.js ... --iv-hook 0x0ae21 --fld 0x0e --at 10992 --ge --mov 0x6f          # ② 换表项
  $NODE tools/streamptr.js ... --wkeep 'ph$0b0f8'                                              # ③ 写手冻结（**要带引号**，$0 会被 shell 展开）
  /usr/bin/python3 evidence/p5b31_chain.py --stats b.jsonl
  /usr/bin/python3 evidence/p5b31_chain.py --chain --slot 4 --from 10988 --to 11000 b.jsonl
  /usr/bin/python3 evidence/p5b31_chain.py --diff base.jsonl iv.jsonl      # 剥 s/ic/lap/iv
  ```
  清理后台：**别在同一条命令行里**出现 `tools/streamptr.js` 字面串（写成脚本文件再 `bash` 它）。
- **P5b32 三选一**：① **op0F 其余 9 个操作数的同形状普查**（静态给记录址与门、动态给两带自然样本，
  才能判断「park→恢复」能否一般化；**推荐**，本批只裁了一条通道）；② 记录 `ph$0bdaa` 的归属与共享
  （43 条 distinct 记录指针 × 128 项表下标）；③ `$0E` 家族外 4 条写站的触发条件＋`idx121–127` 可达性。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后）**0 警告**、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b30 基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。
- **交接状态**：本批提交后**未 push**；下一批按 P5b32 三选一起新批次，零规则落地纪律不变
  （候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接、调度／槽扫描门／运动派发候选／选择子与参数生命周期／
  运动数值(R-MOVE-1) 五层继续分开）。

## 2026-12-10 P5b32：op `0x0F` 其余 9 个节点的**同形状普查**（「park→恢复」能一般化到哪一层）（取证，零规则落地）

- **本批提交＝`4f363b8`**；接手时 HEAD＝`1a9c5b9`（另一 agent 的 sabotage P13）←`f56a47d`(P5b31 交接)←`dff9d3a`(P5b31 正文)，
  且 `origin/main..HEAD` 接手时＝**0**（P5b31 那两笔已被另一 agent 连带推上去，**不是我推的，本批也不 push**）。
  工作区全程脏着 `sabotage-semantic/src/{semantic_routines,routine_equiv_tests}.rs` 与 `implementations/rust/README.md`
  （另一 agent 在写），**未触碰、未 stage**；提交前后 `git diff --cached --name-only | grep -ci sabotage` 均＝0。
- **只答一问**（P5b31 三选一之①）：「同形状」同在哪一层。三层裁决：

| 层次 | 裁决 |
| ---- | ---- |
| 节点级同形状 | **成立**（不是归纳：op 0x0F 只有一份代码 `ph$0b0ee`，15/17 字节签名全 32 bank 各唯一 ⇒ 门＝bit7、写入值＝`($29)+1`、目标＝`$43,$12`＝属主槽自己、adv=2 与「哪个节点」无关） |
| 通道级同形状 | **不成立**（9 个站内节点各嵌在链长 4–5 的多副作用程序里；写 `$43` 的 op 0x03/04/05/06 的 `X←$11`＝**配对槽**，op 0x0F 的 `X←$12`＝**属主槽自己**；操作数落到的动画 handler 十条各不相同） |
| 恢复是否已在其余 9 条发生 | **只裁出 1 条**＝`idx116 → ph$0bdeb → 动画表 idx117`；其余 8 条 21 盘 1,285,700 帧 **0 自然样本** |

- **★ 推翻一条预期**：P5b30/P5b31 的「9 个站内节点恒为 0」是**观测带性质**不是机制。`sw_play_l4`（100k 帧，21 盘里唯一
  装出 idx116 的盘）：装载 idx=116 三次 → 头 `ph$0bde4` 的 `kth=1` 三次 → 节点 `ph$0bdeb` **D/O/OG/W=3/3/3/3**；
  三例 f7194/lap1782 槽4、f8566/lap2468 槽5、f10114/lap3242 槽6，各 `$43 244(0xF4)→117(0x75)`；
  动态链 `$bde4(02)→$bde6(0a)→$bde8(06)→$bdea(0c)→$bdeb(0f)→$bded(00)` 与 [C5] 静态预测**逐节点一致**；
  `[G3b]` 游走集外 op0F `D 0／O 0` ⇒ 游走集没漏节点；同盘 `idx110` 全 0 ⇒ **两条通道带互斥**。
- **静态**（`tools/op0fcensus_static.js`，[C1]–[C7]，265 行）：入口站穷举＝全 PRG 的 `jsr/jmp $ae66` 只有 5 处
  （装载站 `ph$0ae35`／子流站 `ph$0afe7`、`ph$0b129`／嵌套搬迁 `ph$0b040`／公共尾 `jmp ph$0b144`），
  10 个节点的**子流落点入边 0 条** ⇒ 站内节点只能随 adv 走 ⇒ **触发条件＝头下标能否被 `$0E` 装出**；
  [C3] 含 op0F 下标 17/121，不可派发 `idx121–127`；[C2] 「操作数＝头下标＋1」只 3/10 成立 ⇒ 数值巧合不是机制；
  [C6] 补集：全 256KB `0f XX` 2,576 处／16KB 窗 132 处／游走集内 10 处／窗内集外 122 处（走不到≠不可能）。
- **[C4c] 跨窗 callee 正名**（把 [C4b] 的 ★没能闭合 收窄）：`jsr $c006@ph$0b08e` → `ph$1c006=JMP $FC20` →
  `far_wrap_bank5_8000_w7ff`（`LDA #$05 JSR $FF2D` 换 bank5）→ `ph$14000=JMP $8026` → `spawn_dispatch_8026` 族；
  可达集 7 入口／窗外未跟 0 条（callee 内不换页）／集内 19 条 store-RMW **命中 `$29:$2A` 0 条**；四条字节自检全 ✓。
- **动态**（`evidence/p5b32_census.py` [G1]–[G8]，采集器 `tools/streamptr.js` 未改；21 盘全部 `rc=0`、挂钩缺失=0）：
  合计 **1,285,700 帧／[L] 5,018 次**；命中含 op0F 下标 **6 次／3 盘**（advL4 idx110×1、p12 idx110×2、play_l4 idx116×3）；
  `[L]` idx 并集 15 值里含 op0F 只有 110/116；未登记写手 0；`[G5]` 可判对子 **advL4 161/161、p12 393/393、play_l4 1983/1983**；
  `[G5b]` op 0x0a 之后 adv 连续 21 盘 **5065/5065** ⇒ 没有一次跨窗 callee 改走 `$29` 的反例（[C4c] 的动态那一半）。
- **★ 相关性边界（[G4b]，两张表的身份分开数）**：play_l4 `0xF4` 路由 **34** 次／装载 3 次、`0xF5` 路由 **18**／装载 0
  （`0xF5` 是恢复后同帧再 park 的产物，不是等恢复的值）；p12 `0xEE` 路由 **127**／装载 2，`0xEA/EB/EC` 91/88/71／装载全 0；
  advL4 `0xEE` 14／1、`0xE9` 69／0 ⇒ **被扫描环路由 ≠ 被装载站装载；装载不由 park 值单独决定**。
  **装载站的触发条件＝本批留下的最大空白**（5,018 次装载只有 6 次命中含 op0F 的下标）。
- **勘误**（正文 §6，①②会造假）：① **[G5] 首版按 caller 筛对子把子流边界记成 adv 不符**——旧版 advL4 可判 137＝124＋**13 不符**、
  无法判定 41，那 13 条全是 `kth=8` 处 `ph$0bb6f→ph$0bb60`（adv=9）的合法子流改址边界，且按 caller 排除**误排 64 条**
  （`ph$0ae35` 到 97 次而真装载 31 次 ⇒ **caller≠发生了装载**）；改成按两圈之间 `$29:$2A` 的**真实总线写手**分类
  （`TAIL ph$0b13e/0b144`、`LOAD ph$0ae2e/0ae33`、`SUBW` 八站）后不符 0＋子流边界单列 81/197/922＋未登记写手 0。
  ② **[C4c] 把两参字节助手 `b=(ph,n)=>P[ph+n]` 写成单参** ⇒ `P[NaN]` 参与比较静默得假、自检静默变 ✗；
  教训＝**静态断言必须把比对到的字节打印出来**，只打 ✓/✗ 分不清不匹配与没读到。③「9 站内节点恒 0」→ 改写为「当前观测带内 0 样本」。
  ④ 聚合器「命中」列语义更正为**命中装载次数**（合计行：装载到含 op0F 下标 6 次／3 盘）。
  ⑤ `@c0=`（调用者站）与 `@pc=`（写指令起始）不可混读，写事件 `ph$0b0fa` vs 起始 `ph$0b0f8`。
- **观察不提升为规则**：恢复后**同帧再 park**（`117→245` 由 `slot_reset_deactivate_a026@ph$0a02c` 写，调用者站 `ph$09cf0`
  落在 `state7b_relay_9cec` span 内，正是 [C2] 给 idx117 的动画 handler；12 帧后 `245→127` 走 `ph$09fb5 stream_strip_high_9fb1`，
  `0x7F` 来源未裁）；idx110 通道的 park 链 `238→111→108→236`（`236=0xEC` 是 idx108 的 park 值，而 idx108 的记录 `ph$0bda0`
  自身也含 op0F 节点 `ph$0bda7`，但 21 盘 0 样本）；两通道带互斥 ⇒ 21 盘 tape **不足以**否证 8 条通道永不发生。
- **未闭合**（正文 §7）：装载站触发条件（＝8 条通道 0 样本的正解）、`idx121–127` 可达性、`$0E` 家族外 4 站
  （`ph$0bf45`/`ph$1c374`/`ph$1d3ed`/`ph$1e810`）、再 park 两跳的值来源与条件、`state_transition_a370` 的 `sta $29/$2a`、
  R-MOVE-3 地界不碰、老账照抄 P5b31。idiom 差异**只登记不改文件**（同 P5b31 [S8]）。
- **量具速查**（jsonl 不入库，sha 见 `evidence/p5b32_checksums.txt`；数据仍在 `/tmp/p5b32/`，23 份 588 MB）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node; cd $WS
  $NODE tools/op0fcensus_static.js --nodes-json /tmp/p5b32/nodes_final.json > /tmp/p5b32/static.txt   # 末行回显该路径，复现须同路径
  /usr/bin/python3 evidence/p5b32_census.py --nodes /tmp/p5b32/nodes.json [--pair a b] <jsonl...>     # [G1]–[G8]
  /usr/bin/python3 evidence/p5b32_sweep_agg.py --nodes /tmp/p5b32/nodes.json <21×jsonl>               # 21 盘聚合
  bash /tmp/p5b32/one.sh <tape> <frames> <outname>       # 单盘采集：tools/streamptr.js --ptr fam --win 0-frames
  ```
  两个坑：`dec(ph)` 是**单参**（`selector_static.js`），字节助手 `b=(ph,n)` 必须两参；`sta $43,X` 的归属判定用 `dec().md==="X"`。
- **P5b33 三选一**：① **装载站的触发条件**（谁能走到 `ph$0ae21`、以什么条件走到；能同时解释 8 条通道为何 0 样本，
  并直接推进 R-MOVE-2 的参数装载一环；**推荐**）；② `park→恢复→再 park` 的逐跳语义（`0xEE→111→108→0xEC`、`0xF4→117→0xF5→0x7F`）；
  ③ `idx121–127` 可达性＋`$0E` 家族外 4 条写站的触发条件（扫尾性质）。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后）**0 警告**、
  `cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b31 各批基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。
- **交接状态**：本批提交后 `origin/main..HEAD`＝**1**（**未 push**）；下一批按 P5b33 三选一起新批次，零规则落地纪律不变
  （候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接；调度／槽扫描门／候选派发／选择子与参数生命周期／
  运动数值(R-MOVE-1) 五层继续分开）。

## 2026-12-10 P5b33：装载站的**触发条件**＝谁走到 `jsr $adc6` × 为什么 5,018 次装载只 6 次命中含 op 0x0F 的下标（取证，零规则落地）

- **本批提交** `19fcc49`（**未 push**）。起点：HEAD＝`4f363b8`（P5b32）＋另一 agent 的两笔 sabotage/P13 提交在上方，
  全程未触碰 `implementations/rust/crates/games/sabotage-semantic/**`（工作区里那两份 modified 是别人的，未 stage）。
- **只裁 P5b32 三选一之①**。三层裁决，缺一层会把话说大：
  1. **入口边界闭合**：全 PRG 字面 `jsr/jmp` 目标 ∈ [`$adc6`,`$ae20`] 共 5 站，真入口**只有 1 处**
     `ph$0ad78`（∈ `object_scan_driver`）；另 4 站（`ph$12de5`/`ph$1ae0b`/`ph$1ae34`/`ph$1ae48`，bank9/13）
     按**站点自身 bank 窗下的 6 字节**比对否证为别的代码；`jmp $adc6` 命中 0 ⇒ 只能被 jsr 调用（P5b9 bank 坑的延伸）。
  2. **臂选择与下标来源字节级闭合**：臂选择＝`$05` bit1/bit2（`and #$02`／`and #$04` 两道门）；
     **两臂交叉**（arm1 装 `$1a` 槽三连、arm2 装 `$19` 槽三连 ⇒ 属主槽不是固定一方）；
     下标＝**入口时刻缓存**的属主槽 `$43`（快照语义 ⇒ 23 盘 [H3] 那 56 例 `snapshot≠now43` 是机制不是故障）。
  3. **装载稀少的正解＝两个定义域几乎不相交，不需要假想额外闸门**：arm2 属主槽＝`$19<4` ⇒ 结构性不可能命中
     住在槽 4/5/6 的 park 候选值（23 盘 arm2 执行 827 次属主槽全是 0）；arm1 属主槽＝`$1a` 落在 {4,5,6} 的
     只有 **15/5,135＝0.29%**；[H5e] 候选值只住在槽 4(705)/5(524)/6(119)；交集 15 次里 9 次真装出含 op0F 下标
     （去掉两对双跑重复＝P5b32 报的 6 次）。
- **动态漏斗**（新采三盘 35,400 帧：advL4 11,200／play_l12 13,200／2p 11,000；挂钩缺失 0）：
  GT 门被调 **1,601** → 拦(carry=1) 1,295 → 放(carry=0) **306** → CL `jsr $adc6` **306** → E2 外壳入口 **306**
  → AR 臂写 `$0E` **311** → EM 装载站 **311**；`$05` 写站＝清零站 1,601／bit1 253／bit2 58／bit0 1。
  拦放比例各盘差很大（272:30／955:82／68:194）⇒ 门不是固定比例筛。
- **[C1]–[C8] 八条恒等式反例 0**：`GB(carry=0)==CL`、`CL==E2`、清零站==GT、bit 置位 100% 落在 GT..GB 窗口内
  （⇒ bit1/bit2 是门判定内置起现用，不是跨帧状态）、`AR==(CL∧bit1)+(CL∧bit2)` 且 bit 站执行数==带该 bit 的 CL 数、
  次序链 `GT<GB<CL<E2<AR`、两臂交叉 311/311、CL 槽对值域 ⊆ 22 对上三角；[C8] 命中 3 次与 P5b32 另一套挂钩
  **逐帧逐槽一致**（f10992/f10079/f11257，`$0E` 均 →`0xEE`）。
- **★量具外壳语义定案**（`idiom/shell.js makeShell`，span＝[`ph$0adc6`,`ph$0ae20`)）：一次真调用恰好一条 E2
  （三盘 306/306），但 E2 的 post 字段是**外壳返回时**口径而非例程结束时口径；旧 jsonl 的 `E2.c0`
  （`ph$0ae00`×4275／`ph$0ae1d`×763）＝外壳跑到臂内 `jsr $ae21` 出 span 时的栈顶，**不是超采也不是重入**
  （同批盘两套挂钩次数逐盘相等 30/31、82/86、194/194）。ΔSP 分档要配返回 pc 才定得了因：
  ΔSP=−2 ⇒ 跑到臂 jsr；ΔSP=0 有**两种**（`pcOut=$adc8`＝只执行入口 `ldx $19` 就因 **pendingIrq** 边界返回，
  其余指令由外层解释循环续跑＝旧 [H1b] 里 `e0==AR.e0pre` 65 例的来路；`pcOut=$ae20`＝两臂都不跑走到 span 外 `rts` 前）。
- **自我纠错四条同批入册**（正文 §7）：① 本量具首版三份结果**全零事件**，根因＝主循环漏喂手柄
  （`ours.bus.setButtons(1,tape[f]|0)`）停在标题画面，而当时自检是满足的 ⇒ **自检必须含每层计数非零**；
  ② 「E2 比真调用超采约 118×」是误读（把 `c0` 分布当入口归属）；③ 校验器首版按同帧筛臂，把 p12 `f12113`
  跨帧的第二臂（arm1 `f12113/s3004` → arm2 `f12114/s3006`）记成反例，改按事件流窗口后反例 0；
  ④ `0x6c` 是 `jmp (abs)`（操作数＝指针址）⇒ 三条假落点剔除，且假阳性改为两口径并列打印不再静默丢。
  另：上一轮记的「ΔSP=0 ⇒ busy 拒绝」**否证**（那次 crashed/resetPending/pendingNmi/blockStop/重入位全假，只有 IRQ 真）。
- **未闭合**（正文 §8）：`proximity_hit_detect` 的调用者与判定条件（＝bit1/bit2 真正语义；也是
  1,295/1,601 次门调用连 bit 都不置的第二层解释）；`obj_state_gate_b210` 的 **carry** 怎么产生
  （与 `bit1|bit2` 在 305/306 同现但不等价——p12 `f11084` `$05=0x01` 门放行却零装载）、`$05 bit0`／`$04&1` 来源；
  **前六道关卡各拦多少槽对**未量化（`object_scan_driver` 自身调用次数没挂 ⇒ 漏斗最上两层没有数字）；
  `tape_2p` 槽对定义域只有 `0/1×2/3` 未裁；`$0063,x→$0f`、`$030F,x→$10` 之后的去处；`$05` 写站表是有界下界；
  8 条通道 0 自然样本仍是观测带性质。老账照抄 P5b32。idiom 差异**只登记不改文件**（`$11/$12` 头注 vs 两臂交叉口径）。
- **量具速查**（jsonl 不入库，sha 见 `evidence/p5b33_checksums.txt`；数据在 `/tmp/p5b33/`）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node; cd $WS
  $NODE tools/loadsite_static.js > /tmp/p5b33/static.txt                       # 静态层 [E1]–[E6]（22/22 断言）
  $NODE tools/loadsite.js --tape tape_2p --frames 11000 --win 0-11000 --json /tmp/x.jsonl   # 动态采集器
  /usr/bin/python3 evidence/p5b33_ls_check.py /tmp/a.jsonl /tmp/b.jsonl ...     # [C1]–[C8] 八条恒等式
  /usr/bin/python3 evidence/p5b33_loadsite.py --hits /tmp/p5b32/full_*.jsonl /tmp/p5b32/sw_*.jsonl   # 23 盘分析层
  ```
  两个坑：`loadsite.js` 主循环**必须喂手柄**（不喂＝标题画面＝整条链零事件）；`W=path.join(__dirname,"..")` 是
  `workshop`（gen 在 `workshop/game/gen`、磁带在 `workshop/tapes`、机器在 `workshop/boards/dd2`）。
- **P5b34 三选一**：① **`proximity_hit_detect` 的调用者与判定条件**（bit1/bit2 的真正语义；能解释漏斗里最大的一块
  ——1,295/1,601 次门调用连 bit 都不置；**推荐**）；② 漏斗最上两层：`object_scan_driver` 每次调用的 22 个槽对在
  六道关卡上各被拦掉多少（把 GT 之上的数字补出来）；③ `$0f/$10` 的下游（`$0063,x`/`$030F,x` 装入后的去处，
  R-MOVE-2 参数生命周期的直接衔接点）。
- 门链：`cargo fmt -p double-dragon-ii -- --check` 过、`clippy -p double-dragon-ii --all-targets`（touch 全部 .rs 后）
  **0 警告**、`cargo test -p double-dragon-ii` = **13 通过 1 ignored**（5+2+6，与 P5b7–P5b32 各批基线逐项相同）；
  Rust 零改动、三份 golden 与 v3 契约与 idiom 全未动；**sabotage 未触碰、未 stage**。
- **交接状态**：本批提交后 `origin/main..HEAD`＝**2**（内容批 `19fcc49` ＋ 本 HANDOFF 笔；**未 push**）；下一批按 P5b34 三选一起新批次，零规则落地纪律不变
  （候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接；调度／槽扫描门／候选派发／选择子与参数生命周期／
  运动数值(R-MOVE-1) 五层继续分开；**装载臂的触发条件本批已裁到门与槽对两层，不要重复取证**）。

## 2026-12-10 P5b34：距离闸门＝**三段带符号距离比较**（`$05` bit1/bit2 的真正语义 × 使能由上游 `hit_target_gate_b14b` 写 `$04` 低三位）（取证，零规则落地）

- **本批提交** `2ef0248`（**未 push**）。起点 HEAD＝`07d7205`（其上另有另一 agent 的 sabotage/P13 提交，
  全程未触碰 `implementations/rust/crates/games/sabotage-semantic/**`，`git diff --cached` 里 sabotage 计数＝0）。
- **只裁 P5b33 三选一之①**。三层裁决：
  1. **区域边界闭合**：`ph$0b210–ph$0b359` 是**一段连续程序**（165 条指令解码无断裂、28 条转移全在区内、
     RTS 仅尾段两条＋绝对值子程一条），**外部真入口唯一** `ph$0ad73`（`object_scan_driver`），
     **只有一个 C 出口**（尾段 `clc`/`sec`）；全 PRG 字面站 75 处＝区内 6 处子程 `jsr $b344` ＋外部 69 处
     按**站点自身窗 6 字节**否证（P5b9 bank 坑第三次复现）。
  2. **判定式闭合**：三段各由 `$04` bit0/1/2 开闸；命中 ⟺ **带符号 16 位差**（`bpl` 测高字节 bit7）取二补后
     高字节==0 且低字节<阈值；**阈值两段式装载进 `$1B`**（正向在路首、负向在取补之后），六条路正负阈值源逐字节登记；
     三段都要**两路全过**才置位（第一路 `bne/bcs` 短路第二路）。**段0 cmp1 例外恒读 `$1C`**
     （`ph$0b21c`/`ph$0b232` 两条 `sta $1B` 在该路内是**死写**），`$1C` 由扫描环 `ph$0ad62` 写 6 ⇒ 动态三盘恒=6。
  3. **bit1/bit2 语义成立**＝第 1/2 段距离比较命中；**准不准比由 `$04` 低三位决定，而低三位只有
     `hit_target_gate_b14b` 会写**（入口 `and #$f8` 清零＋内部四站 `ora`），随后 `slot_presence_mask_apply`
     两站按在场否决 ⇒「1,295/1,601 次门调用连 bit 都不置」的正解是**使能很少开闸**（advL4 开闸率 2.0%/30.5%/70.2%），
     不是阈值太严。**唯一 C 出口方向＝`C=1 ⟺ $05&7==0`**（＝谁都没命中才跳过装载，idiom 头注写反）。
- **动态三盘**（同 P5b33 那批磁带）＋**独立复算层**（`evidence/p5b34_recompute.py` 只吃 jsonl、不 import JS）：
  `[GT]` 302/1,037/262；`[R0]/[R1]/[R2]/[TL]` 逐盘四者相等；**六类硬校验反例全零**
  （使能／取补路／命中位／出口 C／记录写回／取补入口现场），**复算至少一段命中＝`[CL]`**（30/82/194），
  `[GT]/[GB]/[CL]` 与 P5b33 另一套挂钩逐帧多重集一致。P5b33 唯一反例（`$05=0x01` 放行却零装载）**闭合**＝
  段0 命中位进 C 判据但不进两臂资格位。
- **负面证据三条**：① 段2 的 A 轴 `$23:$28` 与最近一次装载臂 post 比对，advL4 仅 **1** 例一致、p12 **0** 例一致
  ⇒ 本带不能支撑「段2 在比两个槽的真实坐标」；② 在场否决两站 advL4 0/0、2p/p12 各 8/0；③ `tape_2p` 的 `[EN0]`
  零事件是**本带真无样本**（上游 `[W4B0]=0` 且 `[GT]` 的 `$04` bit0 恒 0），自检文案已改为提示先区分两种零。
- **★量具语义第二定案**（`idiom/shell.js`）：装载残留普查 5,331/5,373（99.3%）符合链上装载预测，余 42 例经三帧
  定点直证**不是外部中断**——窗口内对 `$1B` 的写只有段2 自己的两条阈值装载，而 `[R1]` 读到的正是 `ph$0b2e0` 那条
  ⇒ **外壳一次 `cpu.step()` 跑完整条 span，挂在同一条链多个地址的挂钩在同一次 step 内按调用顺序触发**，
  链**内部**的事件顺序不代表指令顺序（跨 step 边界才可能打断）。⇒ 纪律：**链内先后一律用事件流次序＋静态控制流背书**；
  `[R8]` 降级为普查并写进复算层文件头口径声明。中断插入判定区是独立的第二条通道（三盘窗口内 `[INT]` 9/24/3 次，
  进入 pc 落在 `$b210…$b359`），但**`[INT]` 计数不可当普查**（同一三帧里它记 0 而链确实跑完）。
- **自我纠错五条**（正文 §5）：复算首版把阈值读成入口快照的 `$1B`（虚假反例 602/2,031/531）；
  「18 例残留失配＝中断借用」**否证**；`[INT]` 不可当普查；`[AR]` 字段 `t` 与事件类型撞名致假零（已改名＋`push()` 护栏）；
  `[R4]` 计数写法会被读反（已改逐路预测 vs 观测两列）。idiom 差异**五条只登记不改文件**（[G7]：C 方向反、
  「他窗出口」实为同一段、漏 bit0、段0 cmp1 阈值口径、差值暂存 `$29`(lo)/`$2A`(hi) 而非 `$2F`）。
- **未闭合**（正文 §6）：`hit_target_gate_b14b` **凭什么**写低三位（四分支各自的判据；含 `$04&$90/$60/$A0`
  与 `$03E0/$03EE` 双向映射）；`$04` bit5/6/7 来源；在场掩码需换带；六条比较路 A/B 操作数 ZP 单元的写者与
  领域含义（`$20:$21` 有 102 个直写站）；段2 记录方向相反（`X=$1A`）的领域意义；外壳 step 语义尚无「单 step 内
  指令序」量具（只做了绕行）；`$04/$05` 写站表是有界下界。老账照抄 P5b32/P5b33。
- **量具速查**（jsonl 不入库，sha 见 `evidence/p5b34_checksums.txt`；中间产物在 `/tmp/p5b34/`）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node; cd $WS
  $NODE tools/proxsite_static.js > /tmp/p5b34/static.txt                    # 静态层 [G1]–[G7]（164/164 断言）
  bash /tmp/p5b34/run_px.sh                                                 # 三盘采集（约 3.5 分钟）
  /usr/bin/python3 evidence/p5b34_recompute.py /tmp/p5b34/px_advl4.jsonl /tmp/p5b34/px_p12.jsonl /tmp/p5b34/px_2p.jsonl \
      --p5b33 /tmp/p5b33/ls_advl4.jsonl /tmp/p5b33/ls_p12.jsonl /tmp/p5b33/ls_2p.jsonl
  /home/ft/.nvm/versions/node/v22.23.2/bin/node /tmp/p5b34/dump.js 0b22b 0b240   # 逐指令小工具
  ```
  三个坑：① 采集器**必须喂手柄**且 `tape_advL4/tape_play_l12` 依赖 `tapeDoc.pokes`（漏 pokes 会走成另一条轨迹）；
  ② 复算层阈值必须按**两段式装载次序**取源单元，不能读入口快照的 `$1B`；
  ③ `push(rec,tag)` 里 `t/s/f` 是保留字段（撞名当场 throw），加业务字段前先扫一遍。
- **P5b35 三选一**：① **`hit_target_gate_b14b` 的四条写 `$04` 低三位分支各自的到达条件**（＝使能链上游一层，
  直接决定「准不准比」；含 `$03E0/$03EE` 双向映射语义与 `$04` bit5/6/7 来源；**推荐**）；
  ② 六条比较路 A/B 操作数 ZP 单元（`$08:$09`/`$0B:$0C`/`$1D:$1E`/`$20:$21`…）的**写者归属**（不归属则三段
  不能命名「谁与谁的距离」）；③ 回装载臂下游 `$0f/$10`（`$0063,x`/`$030F,x` 装入后的去处，R-MOVE-2 衔接点）。
- 门链：fmt 过、`clippy --all-targets`（touch 全部 .rs）0 警告、`cargo test -p double-dragon-ii` =
  **13 通过 1 ignored**（5+2+6，与 P5b7–P5b33 各批基线逐项相同）；Rust／golden／v3 契约／idiom 零改动；
  **sabotage 未触碰、未 stage**。
- **交接状态**：本批两笔（内容 `2ef0248` ＋ 本 HANDOFF 笔），**未 push**；下一批按 P5b35 三选一起新批次，
  零规则落地纪律不变（候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接；调度／槽扫描门／候选派发／
  参数生命周期／运动数值(R-MOVE-1) 五层继续分开；**闸门判定式与本批这三层已裁完，不要重复取证**）。

## 2026-12-10 P5b35：使能链再上一层＝`hit_target_gate_b14b` 四写站的**到达条件**（侧别 × 在场位组合 × 记录新鲜度）（取证，零规则落地）

- **本批提交** `06fc9da`（**未 push**）。起点 HEAD＝`58ece1a`（其上另有另一 agent 的提交，全程未触碰
  `implementations/rust/crates/games/sabotage-semantic/**`，`git diff --cached` 里 sabotage 计数＝0）。
- **只裁 P5b34 三选一之①**（`$04` 低三位凭什么被写）。三层裁决：
  1. **决策树闭合**（静态 37/37）：入口 `and #$f8` 清低三位 → `cpx #$4` 分侧（**`$1A<4`＝玩家侧**）；
     敌侧五道顺序门（`$43[$1A]&$7F∈{$6F,$66}`→**旁路到公共尾**／`$044A[$1A]&$7F==$19`→桩／
     `$AD93[partner]==$AD93[$19]∧==2`→桩／`BIT $0034` 双标志／正向映射合→SEC）＋公共尾两站；
     玩家侧两条**独立**臂（W3 `$04&$90==$90∧¬正向合`、W4 `$04&$60==$60∧¬反向合`）。
     结构律：**bit0 只敌侧、bit2 只玩家侧、三处 SEC 桩全在写站之前**（SEC 出场低三位＝0）。
     真入口唯一 `ph$0ad6b`（全 PRG 字面站 21 处，区内 0 个中段落点）。
  2. **资格位来源闭合**（顺带答掉 P5b34 之②的一半）：`$04` bit4–7 ＝ `record8_load_recenter`（X=`$1C`）
     两条件 ORA 站 ＋ `pair_table_ptr_gate` 条件掩码站；驱动**外环 `$1C=0` 装槽0**（→bit6/7）、
     **内环每对 `$1C=6` 装槽6**（→bit4/5）⇒ **W1＝(槽6½2∧槽0½2)、W2＝W4＝(槽6½2∧槽0½1)、W3＝(槽6½1∧槽0½2)**。
     ⇒ 资格位是**全局记录表的快照位**，不是这一对槽的属性；链上比较操作数的链上写者＝record8。
  3. **双向映射三元组**：`$03E0[owner]`＝被记目标槽、`$03EE[owner]`＝记时刻目标的 `$03C1[target]`、
     `$03C1,x`＝每槽 INC epoch ⇒ 映射合＝**目标未变且未回收**；同一三元组在敌侧门5 与玩家侧 W3/W4 **按相反方向**用作否决。
- **动态三盘**（`tools/hitgate.js`，同 P5b33/P5b34 那批磁带、窗口一致）＋**独立复算层**（`evidence/p5b35_recompute.py`
  只吃 jsonl）：调用 **9,011**（玩家侧 6,982／敌侧 2,029）＝advL4 1,478＋p12 4,539＋2p 2,994；
  **C1–C7 三盘逐类反例全零**；**C8 与 P5b34 另一套挂钩互校 8 组 × 3 盘全部双向缺失 0**；
  漏斗恒等 `HS1＝(HGP−HC1)+HC2＝362+190＝552`、`HT0＝H66 旁路 1,019＋HN3 落穿 458＝1,477`、`Σ出口＝调用数`；
  写站 WB0 75／WB1 543／WB2 748／WB3 322，独立资格计数逐项自洽；`[INT]` 与调用窗重叠 26/69/29 **零链断**。
- **使能少开闸的再上一层正解**：半段2 常空（`SK2 z=1` 共 27,586/35,993）⇒ bit5/bit7 少置 ⇒ 入口
  `$04[7:4]` 高度集中在 `0x5`；叠加敌侧占比低与门1/门2/门3 大量桩掉（1,010 进 HGP、552 直接桩出场）。
- **负面证据七条**：① 敌侧门4b/4c/4d 与门5 三带执行数**全零**（V 支、P/P 锁、敌侧映射 SEC 只有静态字节证据）；
  ② `$43==#$6F` 旁路 0 例（`0x66` 只 p12 1,019 例，同带 `0x65` 512 例**不**旁路 ⇒ 离散两索引非区间）；
  ③ `$0034` 三带只见过 `0x00/0x11/0x80`，**2p 恒 `0x80` 却零敌侧调用** ⇒ bit7=1 支路无可执行样本；
  ④ 玩家侧「闸开 ∧ 映射合」**0 例**（否决器从未真正触发；第一判据成立 5,411 次，卡住的是 epoch 判据）；
  ⑤ 2p 敌侧路径整体缺失（`$044A[$1A]&$7F` 恒 0）；⑥ 在场掩码 advL4 0 例、p12/2p 各 8 例，SM2 站三带 0 例；
  ⑦ `jsr $b3d8` 第三站 `ph$0bf1c`（`mode3_sched_bf00` 带外通道）1/1/0 次未取证。
- **自我纠错五条**：复算首版把入口 `$04` 截成 `&$F0` **丢 bit3**（正解：`and #$f8` 只清低三位，**bit3 是原样穿过的
  常驻位**，四门须读运行中的 `cur`）造 p12 假反例 9 条；敌侧门1 的 `beq` 旁路首版未续尾段（否则 p12 1,019 例假反例）；
  出口事件未进预测序列（冒烟盘 476 例全报 C2）；自洽表 `pred_WB2` 漏限玩家侧造 753/748 假失配；
  接手时把汇总行读错位（**多标签共一行时逐标签直查 jsonl 才是口径**）。
- **未闭合**（正文 §6）：`$0034` 位语义与 18 个写站的生命周期；`$04` bit3 的写者（链外 scratch，84 站/58 例程）；
  敌侧门4b/4c/4d＋门5 与 `#$6F` 旁路待换带；旁路集合 `{$6F,$66}` 的 handler 域身份（P5b9 的 `$43`×2 向量表）；
  A 轴装载臂 `$0E:$0F/$11:$12` 与段2 `$23:$28` 新鲜度；`$03C1` epoch 两 `inc` 站的推进时机（决定否决器何时真发生）。
  老账照抄 P5b32–P5b34。
- **idiom 差异三条（只登记不改文件）**：✗a 驱动头注「`$0034` bit7」实为 `bvs`＝V＝bit6；✗b 公共尾两站非互斥
  （动态 75 例 WB0∧WB1 同调用）；✗c `$AD93` 比较的是 `$1A` 的 **partner** 类别，非 `$1A` 本体。
- **量具速查**（jsonl 不入库，sha 见 `evidence/p5b35_checksums.txt`；中间产物 `/tmp/p5b35/`）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; NODE=/home/ft/.nvm/versions/node/v22.23.2/bin/node; cd $WS
  $NODE tools/hitgate_static.js > /tmp/p5b35/static.txt                    # 静态层 [H1]–[H8]（37/37）
  bash /tmp/p5b35/run_hg.sh                                                # 三盘采集（约 3.5 分钟，run.log 末尾 DONE）
  /usr/bin/python3 evidence/p5b35_recompute.py /tmp/p5b35/hg_advl4.jsonl /tmp/p5b35/hg_p12.jsonl /tmp/p5b35/hg_2p.jsonl \
      --p5b34 /tmp/p5b34/px_advl4.jsonl /tmp/p5b34/px_p12.jsonl /tmp/p5b34/px_2p.jsonl
  ```
  三个坑：① 复算 `keep = $04 & $F8`（**不是 `&$F0`**），bit3 原样穿过且四门读的是运行值；
  ② 跳转型旁路（`beq` 到公共尾）必须在预测序列里**续上尾段**，否则整带敌侧调用变成 C2/C4 假反例；
  ③ 出口事件 `HS1/HS2/HS3` 是本次调用**最后一个**事件（在 `HTLB/HTEB` 之后、`HTQ` 之前），漏进标签序列会全盘 C2。
- **P5b36 三选一**：① **装载臂 A 轴闭环**（`$0E:$0F`/`$11:$12` 归属＋段2 `$23:$28` 新鲜度再验 ⇒ 给三段比较命名
  「谁与谁的距离」；本批已把链上写者收敛到 record8，**推荐**）；② `$0034` 模式字节生命周期（并补敌侧门4 正反样本）；
  ③ 回装载臂下游 `$0f/$10`（`$0063,x`/`$030F,x` 去处，R-MOVE-2 衔接点）。
- 门链：fmt 过、`clippy --all-targets`（touch 全部 .rs）0 警告、`cargo test -p double-dragon-ii` =
  **13 通过 1 ignored**（5+2+6，与 P5b7–P5b34 各批基线逐项相同）；Rust／golden／v3 契约／idiom 零改动；
  **sabotage 未触碰、未 stage**。
- **交接状态**：本批两笔（内容 `06fc9da` ＋ 本 HANDOFF 笔），**未 push**；下一批按 P5b36 三选一起新批次，
  零规则落地纪律不变（候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接；调度／槽扫描门／候选派发／
  参数生命周期／运动数值(R-MOVE-1) 五层继续分开；**`hit_target_gate_b14b` 的决策树与资格位来源已裁完，不要重复取证**）。

## 2026-12-10 P5b36：三段距离比较的**操作数最后写者＝record8** ⇒ 三段＝槽 `$1A` 那行记录 vs 槽 `$19` 那行记录，差值是**带回绕的 16 位环距**（取证，零规则落地）

- **本批提交** `f522db5`（**未 push**）。起点 HEAD＝`2bc2e25`（P5b35 交接）；全程未触碰
  `implementations/rust/crates/games/sabotage-semantic/**`（工作区至今仍有另一 agent 的两条 ` M`），
  暂存区 sabotage 计数＝0；`evidence/__pycache__/` 保持未跟踪。
- **只裁 P5b35 三选一之①**（装载臂 A 轴闭环＋段 2 `$23–$28` 新鲜度 ⇒ 三段能否命名「谁与谁的距离」）。三层裁决：
  1. **静态闭合**（`tools/awrite_static.js` PASS=24 FAIL=0）：record8 的 24 格写面**连续无空隙**（前置笔记的
     「空隙」是只数两条半段装载那 8 条 `sta`、漏了重定心尾段在高字节页补的 `−$100` 修正写）；六路 A 侧全落
     X=6 侧 12 格、B 侧全落 X=0 侧 12 格，无混侧，24 格全部被引用；段 0 的 `cmp1` 例外恒读 `$1C`（扫描环常数），
     其两条 `sta $1b` 是死写；两条空记录短路 `cmp #$7f/beq` 的落点在**重定心尾段之前** ⇒ 空记录那一侧仍被
     「陈旧值＋本帧相机＋本帧关卡基」重算一遍（＝B 侧陈旧性的机制候选）；record8 内无 JSR，是纯叶子例程。
  2. **动态闭合**（`tools/awrite.js` 三盘全带 242,766 事件、挂钩缺失 0 ＋ 独立复算层 `evidence/p5b36_recompute.py`）：
     **K1–K9 九类硬校验反例全零**。比较时刻六个操作数角色的最后写者，三盘 **1,993 次比较 100% 是 record8**
     （唯一例外＝`tp` 在段 0 取扫描环常数 `$1C`：advl4 6／p12 66）；record8 全例程 **30,697** 次调用逐 12 格
     ＋`$04`＋carry 复算全等。漏斗（advl4／p12／2p）：内环 IT 29,323／36,378／48,533；指针门 P 7,243／12,527／16,223；
     record8 R 6,723／11,321／12,653；装载臂 A 30／82／194；判定 C 344／1,200／449；D 340／1,200／449；闸门 G 302／1,037／262。
  3. **域语义**：可以命名为「**槽 `$1A` 所在行的记录 vs 槽 `$19` 所在行的记录**」，但**只到这一层**——这两行各是
     什么实体没有取证，`$1A` 也**不能**读成「敌方槽」（2p 带内它 <4）；**不升格为 R-MOVE 命名、不接 `Game::tick()`**。
- **★ 差值是带回绕的 16 位环距，不是绝对差**：两条 `SBC` 得 `(A−B) mod $10000`，`bpl` 取高字节 bit7 当符号位，
  置位才 `jsr $b344` 取二补并改用**负阈值格** ⇒ `A=$FFFF`、`B=$0008` 算**相距 9**（不是 65527）。走负阈值分支的
  装载数 advl4 99／p12 647／2p 103；命中口径＝`cmp` 借位清零且高字节为零（advl4 107/233、p12 647/553、2p 103/346）；
  **九个阈值全是记录自带字节**，不是配置常量。
- **新鲜度按侧别分裂**：A 侧＝本次内环迭代刚装载的那一行（`$1B==$1A`，同迭代 344／1,200／449）；B 侧＝槽 `$19`
  那一行在 **1–5 个迭代前**的装载缓存（`$1B==$19`）⇒ 两侧「同行」都成立（K4b 无一例外）；B 侧陈旧既不是丢失
  也不是额外闸门，而是 record8 按 `$1C` 分侧装载、每侧只在本槽被扫描时刷新的直接结果。
- **勘正 P5b34 [G6]**：`$23–$28` 六格在闸门时刻的最后写者三盘**全是 record8** ⇒ 「段 2 读到上一次装载臂缓存」
  **不成立**。根因＝[G6] 的普查只统计 `base==目标格` 的变址写，`X=6` 整体右移 6 的落点被漏计（口径下界当成了事实）。
  且装载臂在闸门**之后**（`ph$0ad78` > `ph$0ad73`），三盘仅 306 次执行、当上快照最后写者只有 602 格次且集中在 A 侧。
- **新增 K9 短路判据**：六路同构 `lda $2a / bne OUT → lda $29 / cmp`（出口 `ph$0b276/0b2d8/0b33a`，短路址
  `SHORT` 表六条）；C↔D 配对 1,993 次，「判定跑过 ⇔ 归一后差值 <$100」充要成立；advl4 `s2ca` 那 4 例差额全部指到
  `ph$0b2fa bne ph$0b33a`；三盘全部 D 事件 `$2A==0` 与 `bne` 语义独立吻合。
- **负面证据七条**：① 装载臂两处 `jsr` 目标同址 `ph$0ae21`，停靠点不可直接观测，只能靠 `ΔSP`（−2＝停在 jsr 目标／
  +2＝走完 `rts`／0＝一条 jsr 都没执行）与 `pcPost` 自洽，刻意不在臂体内加探针（会打断编译块、污染停靠分布）；
  ② `($19,$1A)` 恒不等但**由谁枚举**未取证（`$19`∈0–3、`$1A`∈2–6；2p 为 0–1／2–3）；③ B 侧陈旧跨度上界 1–5 迭代
  没有解释（p12 有 46 次「上迭代」与 158 次「更早 5」）；④ 16 位坐标空间是否真按 `$10000` 回绕未取证（缺关卡基
  `$0080:$0077` 与相机 `$00B6:$00AD` 的取值域）；⑤ `X=6` 半段 1 全空只在单人带出现（advl4 103／p12 1,815／2p **0**）；
  ⑥ PC3 带外通道各盘仅 0–1 例，不足以支撑任何派发结论；⑦「窗口前无写手」8 例全部落在窗口头部且未产生比较事件，
  属观测窗起点效应而非写者缺口。
- **自我纠错 16 处入册**（md §5，此处记直接影响结论的 9 条）：**`ORA` 不清 carry**（复算层自带内核写错，曾造 121 例
  假失配）；**入口 C 必须实测**（`pcPost` 可落在第一条置 C 指令之前 ⇒ 量具 pre 加 `carryPre`；run4≡run3 逐事件相同
  ＋三盘汇总文本逐字节相同 ⇒ 两条独立口径同时证明加工具字段未扰动机器）；**装载臂停在 jsr 目标 `ph$0ae21`**，
  两臂同开只跑完 arm1（推翻 P5b35 的说法）；K5 别把「臂派发前（`pcPost<ph$0ade6`）的块边界返回」当反例（臂态
  不可观测，只自检 `$0e–$12` 未被动）；**K7 硬判据用 lap 而非帧**（本工具在闸门**返回**盖章、P5b35 的 PC1/2/3 在
  **调用站** `ph$0ad38/0ad66/0bf1c` 入口盖章 ⇒ `Δf∈{0,+1}` 才是硬判据；改 lap 后 35,993 条逐条相同）；侧别用机理式
  不变式**落格 X＝本次调用的 `$1C`**（手写站点表会把 PC3 的 2 例误判成越界）；**`Counter` 不产生 0 值键**（逐站比较要补 0）；
  K9 首版误用 `abs(A−B)` 造 19 例假反例；**一次性 ad-hoc 快查把 `cells[k]` 的 `{v,w}` 字典当数值算 ⇒ NaN 全被当 0，
  当场得出「4 例已闭合」的假结论**，固化成 K9 立刻暴露 ⇒ 结论必须落在可重跑的复算层里。
- **idiom 差异三条（只登记不改文件）**：✗a `record8_load_recenter` 头注「X=槽」实为**侧别偏移**（X＝`$1C`∈{0,6}）；
  ✗b 头注未记 `#$7F` 短路落点在重定心**之前**；✗c `00C7` 同一字节既当记录号又当镜像标志（bit7），文档未点明双重身份。
- **量具速查**（jsonl 不入库，sha 见 `evidence/p5b36_checksums.txt`；留档 `/tmp/p5b36/{v1,v2,v3}` **勿覆盖**）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; cd $WS
  node tools/awrite_static.js > /tmp/p5b36/static.txt     # 静态层 [V1]–[V6]，PASS=24 FAIL=0
  /usr/bin/python3 evidence/p5b36_recompute.py /tmp/p5b36/aw_advl4.jsonl /tmp/p5b36/aw_p12.jsonl /tmp/p5b36/aw_2p.jsonl \
      --p5b34 /tmp/p5b34/px_advl4.jsonl /tmp/p5b34/px_p12.jsonl /tmp/p5b34/px_2p.jsonl \
      --p5b35 /tmp/p5b35/hg_advl4.jsonl /tmp/p5b35/hg_p12.jsonl /tmp/p5b35/hg_2p.jsonl   # 约 22s，末行「全部反例为零」
  ```
  三个坑：① 复算内核的 AND/ORA/EOR **不得动 carry**，入口 C 取事件自带的 `carryPre`；
  ② 差值口径＝模 65536 的差＋高字节 bit7 当符号＋负数取二补，**不是 `abs(A−B)`**；
  ③ 跨工具对齐一律用 `lap`（在 `ph$10000+$ed88` 上递增），帧戳只作 `Δf∈{0,+1}` 硬校验。静态解码直接用
  `require("./tools/selector_static.js")` 的 `SS.P[phys]`/`SS.dec(ph)`，别再自建操作码表。
- **P5b37 三选一**：① **`($19,$1A)` 槽对由谁枚举**（扫描环如何写出并配对两个属主槽、配对域与遍历顺序；决定本批那句
  命名的适用范围，也是 R-MOVE-2 的枚举域前置，可同时消化 §6.2 与 §6.5 两个缺口。**推荐**）；② 16 位坐标空间是否真按
  `$10000` 回绕（关卡基 `$0080:$0077` 与相机 `$00B6:$00AD` 取值域、回绕处闸门语义）；③ 装载臂选择使能 `$05` bit1/bit2
  由谁写（三盘仅 306 次执行，臂选择条件仍未取证）。
- 门链：`cargo fmt --check` 过、`clippy --all-targets`（touch 全部 .rs）**0 警告**、`cargo test -p double-dragon-ii` ＝
  **13 通过 1 ignored**（5+2+6，与 P5b7–P5b35 各批基线逐项相同）；Rust／golden／v3 契约／idiom **零改动**；
  **sabotage 未触碰、未 stage**。
- **交接状态**：本批两笔（内容 `f522db5` ＋ 本 HANDOFF 笔），**未 push**；下一批按 P5b37 三选一起新批次，零规则落地
  纪律不变（候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接；调度／槽扫描门／候选派发／参数生命周期／
  运动数值(R-MOVE-1) 五层继续分开；**三段操作数的最后写者、16 位环距口径与 K9 短路判据已裁完，不要重复取证**）。

## 2026-12-10 P5b37：`($19,$1A)` 槽对由谁枚举闭合＝一条**上三角双环** × **11 道闸门漏斗**，主筛是候选槽状态谓词而不是距离闸门（取证，零规则落地）

- **本批提交** `078af8e`（**未 push**）。起点 HEAD＝`792206b`（P5b36 交接）；代码基线＝`f522db5`。
  **sabotage 本批未触碰**：另一 agent 已把它的两条 ` M`（`routine_equiv_tests.rs`／`semantic_routines.rs`）
  自己提交为 `d531450` ⇒ 工作区现已干净，暂存区 sabotage 计数＝0；`evidence/__pycache__/` 与
  `evidence/p5b37_smoke_v2_tool.txt`（顺手拷入的冒烟汇总，不在入库清单）**保持未跟踪**。
- **只裁 P5b36 三选一之①**。四个子问题各自独立取证，再交给一个不 import JS 的复算层重跑：
  1. **枚举器是谁**：`object_scan_driver` `ph$0ad20–ph$0ad93`，span 内**唯一** `rts`＝`ph$0ad92`，所有闸门
     靠分支汇聚到环尾（**是例程，不是表**）；上游 `timer_clear_if_flag34_8`（`ph$0ad00–1f`）**顺序落穿**进入，
     全 PRG 唯一外部站＝`ph$08003 jmp $AD00`。
  2. **定义域与顺序**：`ph$0ad20 lda #$0/sta $19` 复位属主槽，内环起点＝`$1A=$19+1`；内环尾 `inc $1a/cmp #$8`、
     外环尾 `inc $19/cmp #$4` ⇒ 恰为 `0≤$19≤3 ∧ $19<$1A≤7` 的 **22 对上三角**；静态层
     `tools/pairloop_static.js` 逐站字节断言 **PASS=31 FAIL=0**。
  3. **11 道闸门 B1–B11**（站址＝条件分支自身，放行＝该分支**不**跳）：属主状态谓词 B1 → 属主指针门 B2 →
     `bit $0034` V 旁路 B3 → `$1A==1` B4 → 同类表 `$AD93` B5 → 候选状态谓词 B6 → 纵深距离阈 B7 → 候选指针门 B8 →
     命中目标门 B9 → 三段距离闸门 B10 → 属主档尾位 `$0043[$19]` bit7 B11。`jsr $ad9b`（在场掩码）与
     `jsr $adc6`（装载臂）是**无条件**站，不构成闸门。
  4. **每道闸拦多少**（三盘 18 钩点、挂钩缺失 0；[A] 对 29,323／36,378／48,533，[P] 30／82／194）：
     **主筛＝B6 候选槽状态谓词，拦 86,877 对＝[A] 的 76%**；P5b34/P5b35 花两批取证的距离闸门 B10 **只拦 1,295 对**、
     B9 拦 7,410 对 ⇒ 「两槽距离/命中判定」在真正算距离之前已被状态谓词削掉一个数量级。
- **枚举本身无条件、选择性全在 B1 及以后**：外环四次出场逐盘完全均等（每个属主槽的 `[B1]` 到达数＝`[D]` 次数）。
  **B1 放行按属主槽**——单人带 `$19=1` 放行 **0 次** ⇒ 单人带观测域只有 **16 对**（`1→2 … 1→7` 六对零样本），
  **只有 2p 把 22 对走满**（423 轮一次走完 22 对）。
- **B11 档尾截断不是独立机制**：`n=0`（出内环）次数与 `[P]` 处 `$0043[$19]` bit7 由 `1→0` 的迁移**逐条同数**
  ⇒ 截断是**装载臂执行后清 bit7 的副作用**。
- **`$1B` 是双身份变量**：链上写手 15 站＝driver 3（`ph$0ad26/0ad36/0ad56`）＋ `obj_state_gate_b210` 4 ＋
  `proximity_hit_detect` 8，后 12 站全在外部真入口唯一（`ph$0ad73`＝B10）的连续程序里 ⇒ **走到 B10 之后 `$1B`
  不再是槽号**，本层如实放弃预测；放弃数与 B10 到达数逐盘相等（302／1,037／262）＝**满射而非漏洞**。
- **独立复算层**（`evidence/p5b37_recompute.py`，自带 6502 子集＋环推进模型，**不 import 任何 JS**）：
  **K1/K2/K3/K4/K5/K7/K8 七类判据三盘反例全零**；判定式复算 `$B394` 142,627 ＋ `$B35A` 14,106＝**156,733 次**
  反例 0；K4 与 P5b33/34/35/36 **7 组×3 盘**互校，`(lap,$19,$1A)` 序列逐条相同、逐 lap 多重集双向缺失 **0/0**。
- **★ `$B9` 操作码口径一锤定音，并推翻 HANDOFF 旧 §3 的「三事实矛盾」**：本机核 `core/cpu/mos6502.js` 的
  SPEC 表**本身就是标准 NMOS**（`$B9=abs,Y`、`$BD=abs,X`、`$AD=abs`；`ea()` 里 `A→x`、`B→y`，`mos6502_hwref.js`
  头注写死 `A=abx B=aby`）⇒ 旧笔记「公开图 `$B9=abs,X`」是**我们把行列读串了**，Klaus 功能测试本来就该 PASS。
  另两条独立证据：静态字节自洽（`ph$0ad4c` 的 `b9 93 ad` 与 `dd 93 ad` 正是两槽各查一次类别表；若 `$B9` 也按 X
  索引则 B5 会把 22 对全拦死，与实测矛盾）＋动态可区分（`--b9-divergence` 156,733 次双口径对跑中 **58,813 次
  即 37.5% 结果不同**，只有 `abs,Y` 能把 C/Z/N/V 与 `$29:$2A` 全对上）。按纪律只在 md §7 登记，**不动核心、不动 idiom**。
- **域语义边界**：可以写「机器里存在一条**对象对枚举例程**＝上三角遍历 ＋ 八级漏斗」。不可写——`$19` 是否玩家槽、
  `$1A` 是否敌方槽**未取证**（2p 的 `[P]` 97/97、`[B10]` 131/131 对称只是暗示）；「同类不交互」「纵深阈 4」是**机器级
  筛选语义**，不得改写成游戏规则；装载臂写了什么/为什么/后果均未裁 ⇒ **不命名 R-MOVE-2、不接 `Game::tick()`**。
- **负面证据入册**：B3 V=1 旁路三盘 **0 样本**（`[A]` 处 `$0034` 仅见 `0x00`/`0x11`，2p 恒 `0x80`，bit6 从未置过）；
  上游 bit3 早退 10,411 次全 0；B4 拦下集恰为 `{(0,1)}`、B5 恰为 `{(2,3)}`（K5 死对预测由此得证且本带充要）；
  单人带 `[P]` 形态（advL4 只有 `0→2/0→3/0→4`）不可外推；三盘首末各 1 条属窗口起点效应；
  `ph$0bf1c`（`jsr $b3d8` 第三站）仍在链外。
- **自我纠错 11 条**（md §6；A①②采集层／B①…⑨复算层／C①口径层）。最贵的是 **B⑨**：轮首三戳 `[D]/[O]/[O2]`
  的**流水次序是量具属性而非机器事实**（`[D]` 的 `logs.push` 在 `orig()` 返回之后，入口块内落中断时提前返回）——
  三盘非规范 33 轮**全部**有 pc 落在入口块 `ph$0ad20–0ad2b` 的中断为证、**0 例无据** ⇒ 复算层改成**三元组集合模型**
  （缺一即反例、重一即反例、次序不设防）。其余值得记的：B②整体替换插入方法必须回读后续语句归属（`self.steps`
  从未初始化，冒烟盘 1 秒暴露 ⇒ 先冒烟再三盘的顺序有效）；B⑥ `[D]` 只在该轮 `o==0` 出现（曾虚报 2,184）；
  B⑧「能走到 B11 必然已过 `jsr $b210`」；C①跨批窗不等宽要 `lapwin()` 裁共同完整窗且**两端各让一个 lap**。
- **idiom 差异四条（只登记不改文件）**：✗a `object_scan_driver` 头注把旁路位写成 bit7、字节是 `bit $0034/bvs`
  ＝**bit6**，且 V=1 同时旁路「`$1A==1`」与「同类不交互」两道；✗b 头注漏记外环两道闸、`ph$0ad20` 的 `$19←0`
  复位与 `ph$0ad92` 唯一 rts；✗c `abs_delta_vs_four` 未记阈值 4 作用在 `$009B:$0092` 这 **16 位定点**上；
  ✗d 新增操作码口径警示（任何「本 ROM 用自定义表」的说法必须先过 Klaus 测试与双口径对跑）。
- **量具速查**（jsonl 不入库，sha 见 `evidence/p5b37_checksums.txt`；留档 `/tmp/p5b37/`，v1 旧产物在
  `/tmp/p5b37/v1/` **勿覆盖**）：
  ```bash
  WS=implementations/js/games/doubledragon_js/workshop; cd $WS
  node tools/pairloop_static.js > /tmp/p5b37/static.txt        # 静态层 [Q1]–[Q5]，PASS=31 FAIL=0
  node tools/pairloop.js ... --b9-divergence                    # 采集层 v2，18 钩点
  /usr/bin/python3 evidence/p5b37_recompute.py /tmp/p5b37/smoke_v2.jsonl \
      --static evidence/p5b37_static.txt                        # 冒烟（秒级）：应显示「全部反例为零」
  bash /tmp/p5b37/run_rc.sh                                     # 三盘全量 60–90s，完成标记 rc_done
  ```
  三个坑：① `$B9=abs,Y`、`$BD=abs,X`，直接用 `SS.P[phys]`/`SS.dec(ph)`，**别再自建操作码表**；
  ② 轮首三戳只按**集合**建模，任何按次序的断言都是把量具流水当机器事实；
  ③ `$1B` 在 `ph$0ad73 jsr $b210` 之后换身份，那之后两支一律放弃预测。
- **P5b38 三选一**：① **六个按槽索引数组（`$003C/$03F5/$0043/$004A/$00C7/$00BF`）的写者家族与槽号来源**＝
  **实体身份取证**，是把「槽对枚举」升级成任何领域概念的**唯一前提**（**推荐**）；② 候选侧记录（B6/B8 读的
  `$1C=6` 那一侧）的新鲜度链，P5b36 只裁了 B7 操作数的最后写者；③ 装载臂 `[P]` 的去向——它写哪些格、为什么清
  `$0043[$19]` bit7、清完之后这条对如何在下一轮消失（闭合后本例程才成为可复算的完整闭环）。
- 门链：`cargo fmt --check` 过、`clippy --all-targets`（touch 全部 .rs）**0 警告**、`cargo test -p double-dragon-ii` ＝
  **13 通过 1 ignored**（5+2+6，与 P5b7–P5b36 各批基线逐项相同）；Rust／golden／v3 契约／idiom **零改动**；
  **sabotage 未触碰、未 stage**。
- **交接状态**：本批两笔（内容 `078af8e` ＋ 本 HANDOFF 笔），**未 push**；下一批按 P5b38 三选一起新批次，零规则落地
  纪律不变（候选派发模型仍不命名 R-MOVE-2、`Game::tick()` 不连接；调度／槽扫描门／候选派发／参数生命周期／
  运动数值(R-MOVE-1) 五层继续分开；**槽对枚举器、22 对定义域、11 道闸门漏斗、`$B9` 口径已裁完，不要重复取证**）。

## 2026-12-10 P5c1：**新通道 `dd2-kernel-grid/v1`**＝机器级例程入口差分，R-MOVE-1 从 1,822 样本升级为 **65,536 点全定义域**等价（Rust 批次，零新规则落地）

- **本批提交** `194eba9`（**未 push**）。起点 HEAD＝`97562a8`（P5b37 交接）。**sabotage 本批未触碰**，
  暂存区 sabotage 计数＝0；`evidence/__pycache__/` 与 `evidence/p5b37_smoke_v2_tool.txt` **继续不入库**。
- **为什么开这条通道**：R-MOVE-1 此前只被实战带的 1,822 个 T 事件钉住——「这批输入恰好长这样」；
  网格把同一条例程在 **(θ,d) ∈ [0,255]² 全部 65,536 个点**上逐点黑盒执行，数值律从「采样通过」变成
  「全定义域逐位相等」。**它是取证通道的扩展，不是新规则**：不答何时调用、不答谁装载 d。
- **通道定位（两条通道口径不可混用，已写进 `specs/gamediff/README.md` 新节）**：被测对象是**参照机**
  （完整 ROM 图 + **未** `enableCompiled` 的 `Machine`，idiom 不覆盖），不是 PRG 抹除后当产品用的那台复刻机；
  trace 答「这一帧机器上真的发生了什么」，grid 答「给定这组初始状态，原始例程算出什么」。同一 CPU 核
  （`_tests/_klaus6502.js` 逐操作码验证、`machine_xcheck` 逐帧钉 oracle），只是喂输入的方式换了。
  ROM 图无需母本：`tools/rom_image.js` 由 `dd2.romdata.gen.js`+`dd2.codeconst.gen.js` 重建，
  md5 `b83eaf48d6047101ad604c830ba44e3a` 记在 `head.romMd5`。
- **生产端** `WS/tools/kernel_grid.js`（301 行，全量约 4 分钟，`--quick` 只跑主盘四道）
  **十道闸门一次运行内产出，退出码即门禁**：`KERNEL GRID GATE PASS: 10/10`。
  G1 全点执行（步数 ≤239、周期 15..814、9.0 s）／G1b 出口只落五个已知 RTS（早返 256、四臂各 16,320）／
  G1c 早返恰好且仅是 `d==0` 且一个字节都不写（违例 0）／**G1d 系数证人取样纪律**（`d>0` 恰一次、
  `d==0` 零次、与 d 无关，且等于程序镜像 `$9EEF` 表折叠值：违例 0、随 d 漂移 0、与镜像表不符 0）／
  G2 槽 1..6 共 393,216 次与槽 0 逐点相同差异 0／G3 起始坐标含跨页回绕样式不改变增量（65,536 样本差异 0）／
  G4 入口 C/V/N/Z 不改变增量（393,216 次差异 0）／G5 零页 8 组垃圾种子不改变增量／
  **G6 网格 == 实战带 v3 全部 1,822 个 T 事件**（两条独立观测通道互校，差异 0）／
  **G7 地道层（`idiom/shell.js` 覆盖后的编译机、全套 919 例程在装）与纯解释器在整定义域逐点整机快照相同**
  （65,536 点差异 0，20 个观测量含 pc/sp/a/x/y/status/周期）。
  登记项不作判据但入证据：入口 `D=1` 改变分量 510/512 ⇒ golden 声明**二进制模式域**；出口 `$1A/$1B`
  非零 0/65,280；单点执行跨过的帧边界 参照 1,646 ＝ 地道层 1,646。
- **golden** `WS/tapes/dd2_kernel_grid_v1.jsonl`（257 行＝1 head + 256 grid，871,062 B，
  sha256 `829c85f9…5da8d`，全表在 `WS/evidence/p5c1_checksums.txt`）。**存机器写回原值而非差值**，
  起始值由 head 的 16 项轮换表唯一决定（`starts[d&15]`→X、`starts[(θ+7)&15]`→Y）⇒ 文件自足；
  表里刻意放 `0x000010`/`0xfffff0`，让加减两个方向都有跨 24 位边界的样本（消费端断言两方向都出现，否则判未测）。
- **Rust 侧**：`src/kernel_grid.rs`（`Arm`/`Head`/`GridRow`/`KernelGrid`；`coef_at` 不等于 `$9e67` 就拒绝
  该 golden；`hex_byte()` 对字段形状硬断言）＋ `tests/machine_grid.rs` 八测对同一 golden 重差分——
  65,536/65,536 点模型 Δ＝机器写回 Δ；`d==0` 唯一不写坐标；四臂＝象限且两份符号表不得漂移；
  系数＝模型查表＋bit6 折叠 256/256；写回是 24 位累加且**两个方向回绕都必须出现**（借位向 20,007、
  进位向 12,159／共 131,072 次）；网格与实战带**不经模型**互校 1,822 全等。
  `motion.rs` 新增 `Coord24`（机器序三字节装配、24 位进位链加法、mod 2²⁴ 有符号差分），
  `trace.rs` 的 `MotionRow` 补齐 `xlo/xhi/ylo/yhi` 并给 `coord_x`/`coord_y` 两个装配口。
- **本批唯一实质性口径修正（最该被下一批记住的一条）**：**两轴第 3 字节落在累加器的相反两端**。
  写回链 `$9F30` 逐字节＝`$A4 += $2F / $77 += $30 / $80 += 进位`；`$9F4A` ＝ `$89 += $2B / $92 += $2C / $9B += 进位`
  ⇒ X 的第 3 字节 `$A4` 在 traced 整数 `x16=$80:$77` **之下**（亚像素余量，实战带 **54 例**整数不动而它在动），
  Y 的第 3 字节 `$9B` 在 traced 整数 `y16=$92:$89` **之上**（只承接进位）。
  **首版 `coord_y` 把 `$9B` 当 LSB 装配而测试全绿**——因为 `to_x16()==pos.y` 这一条投影恒等式对**两种**装配
  都成立。修法＝`coord_y` 改 `(ylo,yhi,y3)`、新增 `Coord24::to_low16()`、测试改名
  `third_coordinate_byte_sits_below_x_and_above_y` 并**同时**用两条不同端的投影（X 比 `to_x16`、Y 比 `to_low16`）
  ⇒ 装配顺序再被写错必有一条断掉。入册 §4-⑥：**只用一种投影检验字节序＝没检验**。
  注意 raw `romBuf[a]` 有 **16 字节 iNES 头偏移**，逐字节核对写回链要用 `bus.mem`，别裸寻址。
- **负面证据（§5，本通道不能被引用成这些）**：不答何时调用；不答实战带之外的机器状态（注入状态是刻意
  设计的——垃圾零页＋垃圾栈、单 bank 映射、不开中断，它证明的是「这些量与该例程数值结果无关」）；
  **实战带内 `$9B` 恒为 0**（41,972 个已初始化采样点，另 28 点是开机前 `$FF` 填充）⇒ **Y 的高位延伸字节
  在实战带里没有动态证人**，只有两条写回链的字节证据与网格起始值出界证据；地道层**其它** 918 条例程的
  等价性不在判据内。
- **六条自我纠错**（`WS/evidence/p5c1_kernel_grid.md` §4 全文）：① 系数证人在出口取＝没有证人（8 轮移位
  乘法把 `$1A/$1B` **本身**当被乘数消耗成 0，实测 65,280/65,280 点出口恒 `00/00`）；② **radix 陷阱**——golden
  全文两位 hex，首版系数写成十进制串 `255` 被按 hex 读成 `0x55`，**不报错只失配** ⇒ 生产端一律 `hex2()`、
  消费端加形状断言；③ G6 正则取错捕获组（`m2[7]` 不存在 ⇒ 恒 `NaN`、1,822/1,822 假失配），且解析失败
  原先 `continue` 静默跳过，现在计违例；④ 删掉每步清 `ppu.frameEnded` 会让地道层机 pc 冻结在 `$9ED2` 活锁
  （`cpu.blockStop=()=>ppu.frameEnded`，块在帧尾收口后量具必须在**指令边界**接住继续）；⑤ **对候选机沿用
  逐指令的出口判据不成立**——地道层/编译层**按块派发**，一次 `cpu.step()` 走完整段例程，候选机改用
  **整机快照**判据；⑥ 上述 `coord_y` 字节序。
- **门禁复跑全绿**：`cargo fmt -p double-dragon-ii -- --check` 通过 ⇒ `touch` 全部 `.rs` ⇒
  `cargo clippy -p double-dragon-ii --all-targets` **0 警告** ⇒ `cargo test -p double-dragon-ii`
  ＝ **23 通过 1 ignored**（lib 7 / machine_grid 8 / model_vs_trace 2+1 ignored / trace_golden 6）。
- **纪律不变**：零新规则落地——**不命名 R-MOVE-2、`Game::tick()` 不连接**；调度层／槽扫描门／handler 派发／
  参数生命周期／数值内核五层继续分开；JS 管归属配对与机器级取证、Rust 只管已证数值律，互不背书；
  负面证据与自我纠错同等入册；一次只落一条有证据的规则。
- **P5c2 候选**（按推荐序）：① 把 kernel-grid 方法推广到 `$B394`/`$B35A` 状态谓词与 `$B210` 距离闸门的
  **全定义域机器差分**（这两道是 P5b36/P5b37 漏斗里 B6/B10 的判定式，谓词的全域等价比实战带样本强得多，
  且能顺带把 `$B9=abs,Y` 那条操作码口径钉成机器判据而非笔记）；② 回到 P5b38 三选一之①——六个按槽索引
  数组的写者家族与槽号来源＝**实体身份取证**（把槽对枚举升级成任何领域概念的唯一前提）；
  ③ 把 G7 地道层全域闸门纳入常规 CI 清单（它现在只在 `tools/kernel_grid.js` 全量跑时执行，约 4 分钟）。

## 2026-12-10 P5c2：新通道 `dd2-predicate-grid/v1`＝判定例程 `$B35A` 的全定义域机器差分（Rust 批次，零领域规则落地）

- **本批已提交** `ca01c3d`（**未 push**）。一句话：把 P5c1 的例程入口差分方法搬到**第二条例程**——
  判定例程 `$B35A`（idiom 名 `abs_delta_vs_four`）——在 **δ=(Y−X) mod 2^16 的全部 65,536 个取值**上逐点
  机器执行，并让 Rust 独立复算对同一 golden 重差分；**没有落任何领域规则**。
- **为什么是 `$B35A`**：P5b36/P5b37 的对象对筛选漏斗里，`$B35A`＋`$B394` 两个判定被复算 156,733 次，
  而 `$B35A` 是**唯一定义域可穷举**的那个（结果只依赖两操作数之差 ⇒ 2^32 坍缩到 2^16）。
  `$B394`（六段状态谓词，2^48）需分层证法（逐字段全 256 扫＋积空间抽样证合取律），`$B210` 距离闸门
  同理，都留后续批次。
- **产物不是领域规则**：P5b37 明令「纵深阈 4 是机器级筛选语义，不得改写成游戏规则」⇒
  `src/ring16.rs` 刻意**不给 `R-*` 名**，crate README 把它单列在 **机器级数值律（非领域规则）** 一节下。
- **例程口径**（`tools/disph.js 0b35a 0b394` 逐字节，与 idiom 头注一致）：`LDY $19 / LDX $1A` →
  `$0092` 与 `$009B` 两次 `SBC`（mod 2^16）→ `BPL` 决定是否取二补（`EOR #$FF` 后 +1，进位穿 `$29→$2A`）→
  `lda $2a/bne` 与 `cmp #$04/bcs` 决定 `SEC`/`CLC`。**出口只有 `$b391`(C=0) 与 `$b393`(C=1)，
  零页写手只有 `$29/$2A`**（G1 逐点核）。
- **★ 操作数是 `$9B:$92`＝24 位 Y 的**高**两字节，而 trace 的 `y16=$92:$89` 是**低**两字节**
  ⇒ trace 字段口径是 `(yhi, y3)` 而不是 `(ylo, yhi)`。这是 P5c1 §4-⑥ 那条字节序教训在第二条例程上的
  重现：Rust 侧新增 `Coord24::to_high16()` 与 `to_low16()` **并列**，强制调用方表态取哪一对；测试
  `the_pair_the_routine_reads_is_the_high_one` 在实战带上断言两者确实是不同的数
  （**14,353/14,381** 个非零 Y 坐标不同；其余 27,619/42,000 个样本是空坐标，两端都是 0 ⇒ 只数全样本会把
  判据稀释成 34%，必须按非零坐标口径数）。
- **机器口径**：与 P5c1 同一台参照机（`Machine`＋完整 ROM 图 md5 `b83eaf48d6047101ad604c830ba44e3a`，
  **不** `enableCompiled`）。`phys$0b35a` 在 8KB block 5 ⇒ `prg[0]=4, prg[1]=5, reloadPrg()`，逻辑址仍是
  `$B35A`（不换位），量具自检 `mem[$B35A]==0xa4 && mem[$B35B]==0x19`；栈里预置返回址 `$B400`
  （**RTS 先拉 `$01FE` 低字节再拉 `$01FF` 高字节**）；出口＝离开 span `[$B35A,$B394)` 前最后一条指令的
  站点，必须 ∈ 两个已知 RTS；`status=$24`；每次执行前清 `needNmi/runIrq/irqFlags`（所以入口 `I=0` 也不会
  中途取中断，实测 256 点抽样 0 改变）。
- **闸门 9/9 一次运行内全绿**（`PREDICATE GRID GATE PASS: 9/9 gates`，全量约 4 秒；原文
  `WS/evidence/p5c2_predicate_grid.txt`）：G1 主盘 65,536 点（步数 ≤28、周期 47..81、出口违例 0、
  写手违例 0）；**G1b 机器自洽（无模型）出口站点⟺机器自写阈判定** 违例 0（C=0 出口 7／C=1 出口 65,529／
  写回为 0 的点 1）；G2 换 base 全点重跑差异 0；G3 取负对称 outA(δ)＝outB(−δ) 差异 0；G4 两槽角色互换
  抽样 1024 反例 0；G5 六组槽对 6,144 样本差异 0；G6 入口 C/Z/V/N（0x25/0x26/0x64/0xa4）8,192 样本差异 0；
  G7 八组零页垃圾差异 0；**G8 实战带 12,493 条真调用与网格逐条相同**（地道层编译机＋idiom vs 纯解释器）。
  ⇒ **定义域坍缩是机器证明的**（G2/G3/G4/G5 全是机器 vs 机器），不是对算术的假设。
- **登记项（不作判据）**：机器自写阈判定 ⇒ **C=0 的 δ 恰为 `0000 0001 0002 0003 fffd fffe ffff`**
  （环上 0 的 ±3 邻域，不是数轴上的 [0,3]）；入口 `D=1` 128/256 抽样点改变 ⇒ golden 声明**二进制模式域**，
  而实战带 status 未被 pairloop 采样 ⇒ 域外行为**只量化不豁免**；同槽退化点（Y 槽＝X 槽）注入的 δ 被机器
  抹平成 0；实战带操作数 vs trace `(yhi,y3)` 同帧同槽**全等 704/900**（不等 196 属帧边界 vs 帧内采样，
  `record8` 这类帧内写手会把两者分开 ⇒ 只登记，既非判据也非反证）。
- **实战带**（G8 输入，来自已提交的 `tools/pairloop.js` B7 钩子，钩在 `jsr $b35a` 之后第一条指令）：
  `tape_play1` 6000f＝900 条／`tape_advL4` 11200f＝2,700 条／`tape_play1_12k` 12000f＝2,616 条／
  `tape_2p` 11000f＝6,277 条 ⇒ 合计 **12,493 条**，127 个不同 δ、**3,528 条走取补支路**、**7,143 条返回 C=0**、
  11 组不同 (Y 槽,X 槽)。其余 65,409 个 δ 是**注入**的：实战带只证「真调用落在这张表上」，不负责覆盖定义域。
- **Rust 侧（不 import JS）**：新增 `src/ring16.rs`（`ring_delta16`／`abs_ring_delta16`／
  `beyond_threshold`／`RingPredicate`／`u16_from_le`）与 `src/predicate_grid.rs`（reader **自己从
  `head.bases` 重建操作数**，不复用生产端记账；沿用 `kernel_grid.rs` 的两位/四位 hex 形状断言纪律）；
  `tests/predicate_grid.rs` **7 测**＝域声明与出口见证计数（7/65,529、写回 0 恰 1 点）／65,536 点模型＝机器
  （并绕开 reader 再独立断言一遍）／出口站点⟺carry（无模型）／环对称与 `$8000` 不动点（防 `i32` 模型把
  `$8000` 变负）／**阈边界从 golden 反读＝(3,4)** 而不采信 crate 常量／12,493 条三重对账
  （操作数→δ、网格、模型）＋分盘计数钉死＋两条支路都有实战证人／字节对投影互异。
- **六条自我纠错**（`WS/evidence/p5c2_predicate_grid.md` §7）：① **status 位序**——本核 C=bit0、Z=bit1、
  I=bit2、**D=bit3**、B=bit4、U=bit5、V=bit6、N=bit7；首版 G6 用 `0x25/0x26/0x28/0x2c` 并注释成 C/Z/V/N，
  后两个其实是 **D=1** ⇒ 8,192 样本里 2,048 个「差异」全是十进制模式造成的，差点被读成「入口标志确实影响
  结果」；教训＝入口标志判据必须**逐位隔离**跑（探针逐个候选跑才看清四组里只有一组出问题，而那组根本不是候选）。
  ② **登记项也要有能失败的数量级**：G8b 首版直接 `row.yhi[slot]`，但 trace 槽字段是 14 位 hex 串
  （7 槽×1 字节），拿到的是 hex 字符不是字节 ⇒ 「全等=0 不等=900」而门禁全绿；改 `hb(h,i)=parseInt(h.substr(i*2,2),16)`
  后 704/900。**恒为 0 的登记数字与恒真的判据一样危险**。③ head 行尾多一个 `+"\n"` ⇒ 两个 golden 第 2 行
  各留一个空行，JS `split("\n")` 与 Rust `lines().filter(!is_empty)` 都静默跳过；修正后 257 / 12,498 行与契约
  逐行吻合（**P5c1 的 `dd2_kernel_grid_v1.jsonl` 没这毛病**，是本工具抄写引入的）。④ RTS 栈字节序写反会得
  `pc=$00b5`——照样「离开 span」，出口判据形同不存在。⑤ **主盘不能跟 `--quick` 抽样**：G4–G8 要按任意 δ 回查
  主盘表，`Uint16Array` 未填的点是 0 ⇒ 实战带成批假差异（设计期 191/900）；`NROW/PER` 定死 256/256。
  ⑥ `--quick` 下 G8 因样本 <1000 **必红属预期**（首轮 smoke 8/9 就是它，同时报「与网格差异=0」）⇒ 判据与读数分开读。
- **负面证据（§8，本通道不能被引用成这些）**：不答**何时**调用 `$B35A`、不答谁枚举槽对、不答
  `$0092/$009B` 由谁装载（属 dd2-trace 与 P5b36/P5b37 漏斗取证，**两条通道互不背书**）；阈 4 无领域语义；
  十进制模式域外；定义域坍缩的证据形态是「结果只依赖 δ」而非「实战带只有 127 个 δ」；`$B394`/`$B210` 未做；
  G8b 不是判据也不是反证。另登记一条：`idiom/entities.js` 的 `$B35A` 头注写对了操作数与阈判定，但没点出
  「这对字节是 24 位 Y 的**高**两字节」——**本批只登记不改文件**，因为 `dd2-bundle.js` 是
  `tools/build_bundle.js` 的生成物，动任何 idiom 源都要一并重建并跑 `_tests/_bundle_smoke.js`。
- **golden 与校验和**：`tapes/dd2_predicate_grid_v1.jsonl`（257 行，404,644 B，
  sha256 `0f4ddc936a84a6765e31a247be003bc06b3309cbd84df4a6ccfa4fc6dc271d73`）、
  `tapes/dd2_predicate_live_v1.jsonl`（12,498 行，1,169,786 B，
  sha256 `76a664d9015eef3197ee1d23190cc1a22638ad842c67beafeace3977d9bba5f5`）；重跑逐字节复现（本批实测两次一致）。
- **门禁复跑全绿**：`cargo fmt -p double-dragon-ii -- --check` ⇒ `touch` 全部 `.rs` ⇒
  `cargo clippy -p double-dragon-ii --all-targets` **0 警告** ⇒ `cargo test -p double-dragon-ii`
  ＝ **30 通过 1 ignored**（lib 7 / machine_grid 8 / model_vs_trace 2+1 ignored / **predicate_grid 7** / trace_golden 6）。
  （`cargo doc` 只有一条 P5c1 遗留的既有告警：`coef_at` 链向私有 `COEF_AT`，本批未动。）
- **纪律不变**：零领域规则落地——**不命名 R-MOVE-2、`Game::tick()` 不连接**；调度／槽扫描门／handler 派发／
  参数生命周期／数值五层继续分开；JS 管归属配对与机器级取证、Rust 只管已证数值律，互不背书；负面证据与
  自我纠错同等入册；一次只落一条有证据的规则；sabotage 由另一 agent 开发，本批未触碰（暂存计数 0）。
- **P5c3 候选**（按推荐序）：① `$B394` 六段状态谓词的**分层全域证法**（逐字段全 256 扫证「单字段方向」＋
  积空间抽样证「合取律＝逐字段结论的与」，先把可分性证成再谈 2^48）；② 回到 P5b38 三选一之①——六个按槽
  索引数组的写者家族与槽号来源＝**实体身份取证**（把槽对枚举升级成任何领域概念的唯一前提）；
  ③ `$B210` 距离闸门的全域化（P5b34 已给三段带符号比较，缺的是各段阈值的定义域覆盖）。

## 2026-12-10 P5c3：新通道 `dd2-state-predicate-grid/v1`＝状态谓词 `$B394` 六段短路的**分层**全域机器差分（Rust 批次，零领域规则落地）

- **本批已提交 `fe2e230`（未 push）**；交接节＝本笔。门禁：fmt 通过／clippy `--all-targets` 0 警告／
  `cargo test -p double-dragon-ii` **38 通过 1 ignored**（lib 7／machine_grid 8／model_vs_trace 2+1 ignored／
  predicate_grid 7／**state_predicate_grid 8**／trace_golden 6）。`cargo doc` 仍只有 P5c1 那条遗留告警
  （`coef_at`→私有 `COEF_AT`，kernel_grid.rs:93），本批未新增。
- **通道口径**：参照机（未 `enableCompiled` 的 `Machine` ＋完整 ROM 图，`prg[0]=4`/`prg[1]=5`，逻辑址
  `$B394`，栈预置 `$B400`，`status=0x24`，垃圾灌 `$0000–$07FF`）黑盒执行 P5b37 漏斗的 **B6 主筛**。
  定义域 **2^48 不可穷举** ⇒ **分层证法**：① 逐字段全 256 扫描（全量，六张机器表，配「其余五字段＝
  *机器认证通过值*」的 8 组上下文）；② 65,536 个随机 48 位点的**抽样**合取律；③ 短路次序由**落网分支**
  给出（进入共用 `SEC/CLC` 尾巴前最后执行的那条指令）并与反汇编分支站表**双向**对拍。**11/11 闸门**一次
  运行全绿；两份 golden 重跑两次且换 `--out` 目录仍逐字节一致。共执行 95,012 点／2.9 s。
  四通道分工（trace / kernel-grid / predicate-grid / state-predicate-grid）已写进 `specs/gamediff/README.md`。
- **四个关键机器事实**：
  ① **极性 C=0 放行／C=1 拦下**；`idiom/entities.js` 头注**写反**（pairloop 的 B6 汇总口径与机器一致）
     ⇒ 只登记不改文件（`dd2-bundle.js` 是 `tools/build_bundle.js` 生成物，动 idiom 源须重建并跑 `_bundle_smoke`）。
  ② **`$B3D2` 共用**：f5 拒绝与全通过**同站**（BEQ 跳／未跳）**且同步数 29**（`SEC`/`CLC` 等长）
     ⇒ 落网签名必须是 **(站点, 进位) 二元组**；「只有最后一个字段能与全通过同深」单独入判据。
  ③ **步数不是上下文无关量**：段3 `CMP #$6A`／`BCC $B3BB` 两条出口指令条数差 2 ⇒ `$B3BB` 之后所有落网
     深度 **+2**；`$0043` 通过值分短（`A&$7F<$6A`）／长（`≥$6D`）两路（长路 1,584／短路 10,704 点）。
  ④ 站点集合 f0 `$b399`／f1 `$b39e`／f2 `$b3a3,$b3a9,$b3ad,$b3b1,$b3b9`／f3 `$b3c2`／f4 `$b3cb`／f5 `$b3d2`，
     未知站点 0；G4 拒绝值数 128/128/134/64/2/1（合计 457）＝六个字段各自的拒绝集合大小。
- **实战带**：四盘 **101,334** 条真调用逐条与六张表相同（play1 7,837 拦 6,937／advL4 25,726 拦 23,026／
  play1_12k 24,112 拦 21,496／2p 43,659 拦 37,382），去重 **310** 个六元组（拦下 183），差异 0／冲突 0／畸形 0。
  拦下率 87.7%（分母＝真调用）**与 P5b37 的 76%（分母＝候选槽对）口径不同，不可换算**。
- **Rust 侧**：`state_pred::{SlotFields, Decision, Decider}`（`field_rejects` 单字段谓词／`first_reject`
  合取律／`decision` 落网站点）＋ `state_pred_grid`（reader）＋ 8 测。**六个拒绝字面量全部从 golden 反读**、
  不采信 crate 常量（f5 恰 {$1E}、f4 恰 {$7F,$FF}、f3 恰 `A&$C0==$C0`、f2 恰 bit7 清零 ∪ {$A7,$A8,$AA,$EA,$EB,$EC}）。
  机器级数值律，**不命名 `R-*`**、`Game::tick()` 不接线。
- **自我纠错 8 条**（详单 `evidence/p5c3_state_predicate_grid.md` §7）：最贵的两条＝**首版把步数当上下文无关量**
  （G1 失配 128／G3 违例 19 ⇒ 改主证为落网分支，步数降为第二时钟）；**G1 上下文若随机取值会让曲线恒成常数、
  判据退化成同义反复**（必须用机器认证通过值）。其余：静态深度表把 `$B3B9` 数成 19 步实测 20（G3b 抓出）／
  站点与步数都不能单独定论／live head 写 `--out` 路径造成假「不可复现」／G9 的 `mismatch` 原不入门禁／
  grid 的 `c` 是字符串 run 而 live 的 `u.c` 是数字（reader panic）／pairloop 改动先 3,400 帧小窗冒烟再重跑四盘。
- **负面证据**：不答**何时**调用 `$B394`、不答六个字节由谁写、不答六个字段的语义（P5b38 实体身份取证仍未做）；
  合取律只是**抽样**（65,536／2^48）；可分性上下文只覆盖「其余字段为通过值」的形状 ⇒ **两字段联合效应不在视野内**；
  `$1B` 无关性只在 0..7（畸形索引均放行，只登记）；标志与 D=1 无关性不外推；`$B210` 本批未做。
- **纪律**：先证明规则再让 Rust 拥有规则；JS 管归属配对与机器级取证、Rust 只管已证数值律，互不背书；
  **不命名 R-MOVE-2、`Game::tick()` 不连接**，调度／扫描门／派发／参数生命周期／数值五层继续分开；
  **机器级筛选语义一律不命名 `R-*`**；负面证据与自我纠错同等入册；一次只落一条有证据的规则；
  sabotage 由另一 agent 开发，本批未触碰（暂存计数 0）。
- **P5c4 候选**（按推荐序）：① 回到 P5b38 三选一之①——六个按槽索引数组（本批恰好给出它们**被谁筛**的
  完整函数，但仍不知它们**是什么**：`$003C/$03F5/$0043/$004A/$00C7/$00BF`）的**写者家族与槽号来源**
  ＝**实体身份取证**，是把槽对枚举升级成任何领域概念的唯一前提；② `$B210` 距离闸门的全域化
  （P5b34 已给三段带符号比较，缺各段阈值的定义域覆盖）；③ 把三条地道层全域等价闸门纳入常规检查清单。

## 2026-12-10 P5c4：距离闸门 `$B210` 的判定式落地为第四条机器级网格通道（本批提交后未 push）

- **本批已提交**（主提交见 `git log -1`，HANDOFF 单独一笔）。新通道 **`dd2-gate-grid/v1`** ＋
  **`dd2-gate-live/v1`**：参照机（未 `enableCompiled` 的 `Machine`＋完整 ROM 图）在声明域上逐点执行
  `obj_state_gate_b210`（`ph$0b210–ph$0b359`，逻辑 `$B210`，block 5 ⇒ `prg[0]=4/prg[1]=5`），
  产出机器级 golden。**零领域规则：不命名 `R-*`、`Game::tick()` 不接线。**
- **形状（逐字节反汇编核对）**：三段直线，`$04` bit0/1/2 各开一段；每段两路、**段内短路**；
  一路＝`δ=(A16−B16) mod 2^16` → 负数走 `$B344` 二补并装负阈值 → `lda $2A/bne`（幅度高位≠0 落网，
  **该站不读阈值**）→ `lda $29/cmp/bcs`（低字节 ≥ 阈值落网）；尾段 `$05&7≠0 → $B341 clc` 放行、
  `==0 → $B343 sec` 拦下。⇒ 命中 ⟺ `mag` 高字节==0 且 `mag` 低字节 < 符号选出的阈值。
  ★ **s0l0 正负两侧阈值同为 `$1C`**，`$B21C/$B232` 两条 `sta $1B`（源 `$0A/$10`）是该路**死写**。
- **分层证法**（单路 2^32 不可穷举）：δ 全量（65,536 @阈 255）＋8 组基底塌缩＋取负对称＋无关阈值独立性
  （s0l0 改扫 `$0A/$10` 各 130,816 点）＋近带 **511×256 全交叉**＋远带阈值无关（靠「站点不读阈值」的
  机器观测＋0/1/254 三列重跑）＋合成层 **1,024 形态**与写回 **192 例**穷举＋实战带 **1,265 次真调用**。
  **15/15 闸门、4,890,208 点／110.2 s**；两份 golden 重跑换目录**逐字节一致**
  （grid `221a9f49…` 1,036,195 B／live `7dfbf2b7…` 309,725 B）。
- **Rust 侧**：`gate::{Code,Leg,LEGS,magnitude,verdict,evaluate}`（短路模型，含 `$05` 位图／进位／
  取补支路计数）＋ `gate_grid`（reader）＋ `tests/gate_grid.rs` **8 测**。六路表、阈值单元、五个站点、
  极性、码表**全部从 golden head 反读**，不采信 crate 常量；1,024 形态用记录自带的注入后零页现场 `zp`
  复算，三方一致（模型／机器／合成预测）。门禁 fmt 通过＋clippy **0 警告**＋test **46 通过 1 ignored**。
- **自我纠错 9 条**（详单 `evidence/p5c4_gate_grid.md` §7）：最贵的三条＝⑤ `relPt` 多传占位参数把
  `opt` 挤位，**G3a 的基底从未生效**（同义反复判据却全绿）⇒ 新增量具自检（换基底必须真改注入操作数、
  `extra` 必须真落内存，且探针单元要选例程不写的单元）；⑧ Rust reader 一半字段把整个记录当字段传给
  `as_u64` ⇒ 改成**标签兼作查找路径**，让这类调用当场 panic 而不是取到邻近数字；⑨ 实战带 `u` 记录的
  `tape` 字段是**首次目击盘**，去重集**不能**重算分盘拆分（play1 记 526／play1_12k 记 0 vs 声明 446/80）
  ⇒ 删掉那条口径错误的判据，只重算总数与冲突。
- **负面证据**：不答 `$B210` **何时**被调用（P5b34/P5b37 漏斗是另一条通道，互不背书）；不答六路 A/B
  操作数由谁写、是什么 ⇒ 三段**不能**命名「谁与谁的距离」；`$04` 低三位的到达条件（写者
  `hit_target_gate_b14b`）未取证；`$04` 高位/在场掩码交互不在视野；D=1 只给了非法 BCD 半字节上的
  幅度证据（本例程**无 CLD 保护**）且实战带未采样 status ⇒ 不外推；`$1C` 实战带恒＝6 ⇒ s0l0 的 `$1C`
  全域证据只有网格侧有。
- **纪律**：先证明规则再让 Rust 拥有规则；JS 管归属配对与机器级取证、Rust 只管已证数值律，互不背书；
  **不命名 R-MOVE-2、`Game::tick()` 不连接**；调度／扫描门／派发／参数生命周期／数值五层继续分开；
  机器级筛选语义一律不命名 `R-*`；负面证据与自我纠错同等入册；
  sabotage 由另一 agent 开发，本批未触碰（暂存计数 0）。
- **P5c5 候选**（按推荐序）：① 回到 **P5b38 实体身份取证**——六个按槽索引数组
  （`$003C/$03F5/$0043/$004A/$00C7/$00BF`）与 `$B210` 六路的 A/B 操作数**是同一批未署名的零页单元**：
  P5c3 给出它们被谁筛、P5c4 给出它们被用来量什么距离，但仍未给出**谁写、是什么**，这是把槽对枚举升级
  成任何领域概念的唯一前提；② `$04` 使能字节与在场掩码的到达条件（`hit_target_gate_b14b` 全域化）；
  ③ 把四条地道层全域等价通道纳入常规检查清单（一条脚本跑齐）。

## 2026-12-10 P5c4 勘误：把别的批次已经证过的结论写成了空白（本批提交 `e8baeee`，未 push）

- **错在哪**：P5c4（`a745da2`）的四份文档写了两句话——「六路 A/B 操作数由谁写、是什么未取证
  （P5b34 三选一②仍未做）」＋「`$04` 低三位的到达条件未取证」。两条**都错**，而且错在同一性质：
  写的时候没有回查别的批次，把已经闭合的结论登记成了空白。本批**只改状态陈述**，判据、读数、
  golden、工具、crate 逻辑一律未动（门禁逐项与勘误前相同：46 通过 1 ignored）。
- **真相（已逐条读原文核对，不是复述推断）**：
  - **P5b36**（`p5b36_operand_provenance.md`）闭合操作数归属：三盘 **1,993** 次比较的六个操作数角色
    在比较时刻的最后写者**全部**是 `record8`（唯一例外＝B 侧阈值 `tp` 在段0 取扫描环常数 `$1C`，
    advl4 6／p12 66 次）；A 侧行指针 `[$1B]==$1A`（本内环迭代刚装载）、B 侧 `[$1B]==$19`
    （1–5 迭代前的缓存）⇒ 三段**可以**命名「槽 `$1A` 所在行的记录 vs 槽 `$19` 所在行的记录」，
    且只到这一层（§3.1 自己就划了这条线）。
  - **P5b35**（`p5b35_hitgate.md`）闭合 `$04` 低三位到达条件：侧别（`$1A<4`）× 在场位组合
    （bit4–7，其 [H4]）× 记录新鲜度（`$03E0/$03EE/$03C1` 可否决），三盘 **9,011** 次调用 C1–C7 反例全零。
- **顺手捡到的互校一致性**（登记，不作判据）：本批六路 A 侧单元 `$0E/$11/$23/$26` 全在 X=6 侧、
  B 侧 `$08/$0B/$1D/$20` 全在 X=0 侧 ⟺ P5b36 [V2] 的「无混侧」；九个阈值单元里
  `$0A/$0D/$10/$13/$1F/$22/$25/$28` 八格落在 record8 装载面（基址 `$08/$0A/$0B/$0D` 与
  `$1D/$1F/$20/$22` ＋ `X∈{0,6}`），第 9 格 `$1C` 不在装载面内而是扫描环常数
  ⟺ P5b36 [V5]✗c ＋ P5b34 [G2] 的 cmp1 例外。**反向补强**：G3b＋G1d 把 P5b36 §3.2 的
  「差值是带回绕的 16 位环距」（`A=$FFFF`、`B=$0008` 相距 9）从三盘抽样升级为全 δ 域机器证。
- **仍然成立的负面证据**（勘误不等于撤销）：两行记录**各是什么实体**未证（P5b38）⇒ 三段不能命名
  「玩家 vs 某敌」，`$1A` 不能读成「敌方槽」（2p 带内 <4）；`$04` 高位×在场掩码在本通道内的交互
  不在视野；何时调用仍未答；D=1／远带口径／步数只是第二时钟／`$1C` 实战带恒 6 四条照旧。
- **新增一条纪律**（写进 crate README 与本节，后续批次同等适用）：**不得把别的批次已证的结论写成
  空白**——跨批状态陈述（「未取证」「仍未做」）在落笔前必须回查对应 evidence 原文；写错时按本批方式
  单独开勘误批次改正，并保留仍然成立的那一半。
- **改动面**：`evidence/p5c4_gate_grid.md`（新增 §8.1）、`specs/gamediff/README.md`（该节三条 ❌ 改写）、
  `src/gate.rs`＋`src/gate_grid.rs` 模块文档、`$CRATE/README.md` 子弹。`p5c4_checksums.txt` 只覆盖
  tapes 与 tools ⇒ 无需重算。**P5c4 的 `a745da2`/`3b322e7` 仍是 `DD` 前缀**：用户已令此后用 **`DD2`**，
  但改写历史需 rebase 而 sabotage agent 正在同仓库写 ⇒ 默认不改，除非用户明确要求。
- **P5c5 候选**（推荐序不变）：① **P5b38 实体身份取证**——六个按槽索引数组
  （`$003C/$03F5/$0043/$004A/$00C7/$00BF`）与 `$B210` 六路 A/B 操作数**是同一批未署名的零页单元**：
  P5c3 给出被谁筛、P5c4 给出被用来量谁与谁的距离、P5b36 给出这两行由 `record8` 按 `$1C` 分侧装载，
  但「这两行**各是什么实体**」仍未闭合 ⇒ 这是把槽对枚举升级成任何领域概念的唯一前提；
  ② `$04` 在场掩码交互的全域化（**注意低三位到达条件已由 P5b35 闭合，别再当空白**）；
  ③ 把四条地道层全域等价通道纳入一条常规检查脚本。取证批次不改 Rust 模型、不命名 `R-*`。

---

## 2026-12-10 P5c5：实体身份取证（一）＝六条按槽数组的**写入面全部闭合**（本批提交 `8419bde`，未 push；取证，零领域规则落地）

- **批次问题只答两个**（证据全文 `evidence/p5c5_entity_identity.md`，读数全文 `p5c5_recompute.txt`）：
  - **Q1 `$00C7,x` 写者全归属**＝三带 5,137／15,619／12,979 次写入、17／34／17 站，每一次都反解到
    写指令起点＋所属例程，未反解 0；主证＝复算层 **R1 按写事件重放 46,443 次、快照失配 0**
    （漏一个带内第三方写手必然在此失配），不是「清单看起来齐全」。头名 `flag_mirror_clamp`
    （`ph$09dec`＋`ph$09df9`）**两条分支计数在每一带里都完全相等**（2,361/2,361、6,633/6,633、
    6,063/6,063）⇒ **bit7 不是数据，是「`$030F,y ≥ $80`」的反相镜像**，每外层周期被扫描器重写；
    低 7 位才是 handler／流程序装载的（`stream_tail_timer_9fb6` 写流字节；`slot_restart_tail_81f2`
    的已证口径 `$5C,x ← $8254[$C7,x]` 说明它**被当表索引**）。f4 拒绝式只看低 7 位 ⇒ 镜像位不参与裁决。
  - **Q2 `$03F5,Y`（f1）＝休眠字段**：带内唯一写入通道＝帧 4 的 `ph$1fd7b sta ($4),Y`
    [`page4_fill_shift`]，地址恰好 `$3f5..$3fb` 七个各一次、值全 `$00`，与静态 [E4]「够得着的只有这一条」
    逐条对上；静态 B 层三条 `sta $03ee,X` 溢出通道**从未触发**（观测 X 域 {0}／{0,2,3}／{0,1}）；
    快照＋谓词入口实读＋返回点实读三通道在 70,893 次调用上恒 `$00`。⇒ P5c3 证「机器**会**怎么判」
    （f1 拒绝值＝bit7 置位 128 个）＋本批证「实际**被喂了**什么」⇒ **实战带里六字段谓词实际只由
    五个字段裁决**。
- **独立复算层**（`evidence/p5c5_recompute.py`，只吃 jsonl＋P5c3 golden，不 import JS）：
  **R0–R7 全部闭合、零反例、退出码 0**。R0 判据本身由机器背书（六个拒绝式 vs golden 六张因子表
  1,536 点失配 0）；R5 实喂 70,893 次复算「首个拒绝字段＋进位」失配 0（放行率 27.0/22.3/32.7%）；
  R6 四通道 723,288 比对点失配 0。
- **量具教训两条最贵**（§5 共七条自我纠错）：① `hook(entry)` 里的 `orig(c)` 一次跑完整条例程
  **还可能跑过 `RTS` 继续执行调用方代码** ⇒ 在 `orig()` 之后读进位不是返回进位（实测差 34／77／41 例，
  且每例 `model==machine≠clate`，100% 是量具口径）⇒ 判据移到**静态扫出的三处 `jsr $b394` 之后那条
  `bcs`**（与 P5b37 的 B6 钩点同口径），入口进位改名 `clate` 只作对照。**进位类判据必须钉在调用点之后
  的第一条指令上。** ② 反解器原先不认间接写 ⇒ 补 `md==="J"`（`(zp),Y`）后开机那次填充从「未反解」
  变成直接命中 `ph$1fd7b`，advL4 的 32 条未反解清零，三带挂点失效／未反解＝0。
- **定义域事实（新登记）**：`$1B` 实战值域恒 0..7，其中 **`$1B=7` 占 14–16%**（1,760／5,232／3,627 次），
  此时读的是邻居字节 `$43/$3FC/$4A/$51/$C6/$C8` ⇒ **「七槽」不是这条谓词的定义域**，任何按七槽口径
  建的采样字段／模型都会漏掉这 14–16%。
- **`$00BF` 的时间维度**（补 P5b30／P5b36 缺的那一维）：写者全部属于**开机／关卡初始化／流装载**一族
  （play1 六千帧全帧只 12 次写、分析窗内 0 维护）⇒「装载期写入、实战期稳定的身份载体」是本批证据
  支持的读法方向；但**「每个取值是哪种实体」仍未闭合**，`#=$7F`（f4）与 `#=$1E`（f5，advL4 独立命中
  4,767 次、**首拒 0 次**）都缺正反样本 ⇒ 不裁「空记录」「停用该槽」，六条数组的「是什么」继续未证。
- **两处 idiom 冲突（只登记不改文件，`dd2-bundle.js` 是生成物）**：`zp_clear_dd_dead_d7f7` 头注
  「死变体永不派发」被三带各 1 次（帧 4）**否证**，真实派发者是 `main_init` 里 `return=$ED3B` 那条
  `JSR $D7F9`——**目标是登记入口 `$D7F7` 之后第 2 条指令**，正是「按入口地址静态找调用点」会漏的形状；
  `page4_fill_shift` 头注说 page4、实测落点是**页 3 顶端** `$3F5..$3FB`。
- **负面证据**：带内零写入 ≠ 永不写（play1 窗从帧 3227 起）；静态 81 cand 带内只出现 17/34/17 站
  ⇒ 带外不可外推；`mode3_sched_bf00` 站点只在 advL4 目击 6 次；每槽取值集合只覆盖该带。
- **确定性**：同工具＋同磁带重跑 play1，事件流 jsonl 与统计 txt 两次 `cmp` 均 0 差异；静态层
  `entity_static.js` 提交前复跑亦逐字节一致；三带事件流合计 60,645,328 B **不入库**（sha256 已登记于
  `p5c5_checksums.txt`）。入库＝两个工具＋证据文档＋复算层脚本与读数全文＋校验和。
- **边界照旧**：**R-MOVE-2 仍未命名**、`Game::tick()` 未接线、**Rust 侧零改动**；机器级筛选语义一律
  不命名 `R-*`；JS 管归属配对／Python 管独立复算／Rust 只管已证数值律，三者互不背书。
  sabotage 由另一 agent 开发，本批未触碰（暂存 sabotage 计数 0）；**不 push**。
- **门禁**：fmt 通过＋clippy 0 警告＋test **46 通过 1 ignored**（与 P5c4 逐项相同）＋cargo doc 仍只有
  `coef_at` 一条遗留告警。
- **P5c6 候选**（推荐序）：① **record8 记录域展开**——P5b36 [V4] 公式
  `rec0..rec7 ＝ *($B4D2[$00BF[$1B]×2] + 2×$00C7[$1B])` 已给，但**组基表 `$B4D2[·]` 指向什么、
  每组展开出的八条记录是什么**从未采样；本批已证这两个索引「只在装载期被写、实战期稳定」⇒ 现在可以
  正面问「某槽位某时刻的记录组展开后是什么字节、落进哪张表」，这是把「双重索引」升级成「实体身份」的
  唯一下一步；② `$1B=7` 越界调用语义（证明它恒被更靠前的字段拦下 ⇒ 扫描环尾哨兵，或找到真正生效样本，
  需 P5b10 式定点干预）；③ `#=$7F`／`#=$1E` 的正反样本构造。取证批次不改 Rust 模型、不命名 `R-*`。

---

## 2026-12-10 P5c6：记录域展开（本批已提交 `1efe764`、未 push）

- **批次性质**：取证批次。批次问题＝P5b36 [V4] 只给了装载公式的形状，**组基表指向什么／一组是什么／
  一行 8 字节是什么**从未展开。**Rust 侧零改动、不命名 `R-*`、`Game::tick()` 不接线。**
  入库＝静态工具 `tools/record_domain_static.js`、`tools/entity_life.js`（新增 `[R]` 层与 `[A8]`）、
  数据契约 `tapes/dd2_record_domain_v1.jsonl`、`evidence/p5c6_record_domain.md`
  ＋ `p5c6_recompute.py`/`.txt` ＋ `p5c6_checksums.txt`。
- **表长是证明不是假设**：对 N=1..128 搜五条布局判据 ⇒ **唯一解 N=30**（表区 `[$B4D2,$B50E)`、
  组数组区 `[$B50E,$B8DA)`、行池 `$B8DA` 起）；30 项 → **21 个唯一组基**（`$B5DC` 被 9 个 `$00BF` 共享、
  `$B842` 被 20/22 共享）；行池 52 行、窗 `[$B8DA,$BA35)`、`mod 8` 散开 ⇒ **任意偏移窗口不是固定网格**；
  默认行 `$B8DA` 被引 126 次；行池尾 `bb 2a` 两字节填充 86 B 给出行区终点；三区与已证 spans 零重叠
  ⇒ 三个对象都是 ROM 常量。python 侧把同一套判据**再写一遍**，独立搜得同一唯一解。
- **装载段 `$B3D8..$B4D1` 逐字节语义（本批核心新证）**：`rec0..rec3 → $1D/$1F/$20/$22+X`、
  `rec4..rec7 → $08/$0A/$0B/$0D+X`，`$7F` 为半段哨兵；`jsr $b40C` 全图 **0 站** ⇒ 装载段只能由 `$B40B`
  落穿进入；出口字节 ⇒ **空记录 C=1／装载 C=0，与谓词 `$B394` 极性相反**。三个关键点：
  ① **写回目标全是 X=`$1C` 索引**，`LDY $1B` 只选**操作数**槽（相机 `$00AD:$00B6`、基准 `$0077:$0080`、
  判据 `$00C7` 用 Y 索引）⇒ 一次装载把 `$1B` 槽的相机／基准／方向施加到 `$1C` 槽的坐标格；
  ② `$B415` 的 `BEQ` 在 `INY` 之后跳 ⇒ 前半段被跳过时**第二次哨兵读的位置前移到 rec1**（整段前移 3 列），
  advL4 带内 **103 次真实 witness** 且全部字节命中；③ `PHP` 在加法前压栈 ⇒ `PLA/BPL` 是
  「加数为负则高位 −1」的有符号修正，不是普通进位传播。
- **索引域更正**：`lda/asl A/tay` 把移位结果截进 8 位 Y ⇒ **有效索引＝值&$7F∈0..127**（不是 0..255），
  这正是 P5c5「f4 只看低 7 位」在装载侧的同一机理。**带内 `$00BF` 从未 ≥30、`c7&$7F` 从未越出本组项数**
  ⇒ 「无边界检查」是静态事实但无动态 witness；表长 30 与谓词 f5 唯一拒绝值 `$1E` 的对应仍只登记不裁因果。
- **动态层三带**：装载返回观测点 2,612／7,243／6,005，入口挂钩未配对残余 **0**；站点与静态三站一致，
  `$0bf1c`（`mode3_sched_bf00`）play1/2p 带内 0 次、advL4 仅 1 次。
- **独立复算层 `p5c6_recompute.py` 退出码 0＝零反例**：R1 双层间接逐事件复算 **15,860 条失配 0**，
  且「行指针==0 ⟺ 返回 C=1」**双向**反例 0；R2 按 ROM 实际算法预测 12 个目标格，硬判据 **15,526 条
  逐格失配 0**，空记录 2,080 条**全部完全未变**；R3 跨帧（NMI 落在例程中间）334 条**单列不入硬判据**；
  R5 同一 (`$00BF`,`$00C7`) 三带目标冲突 0。
- **自我纠错最贵一条**：`95 20`/`95 21` 是 `STA zp,X` 而非 `STA zp,Y`——首版复算层与 golden `keySites`
  初稿都把 recenter 段写成 Y 索引写回，反证是 4 例失配全落在 X=6 侧的 `$26/$27`；改成 X 索引后 15,526 条
  失配归零。**教训：看到前面有 `LDY $1B`，不能顺手把目的地址也改成 Y。** 另四处：索引域 0..255→`&$7F`、
  半段哨兵的移位读取、冒烟窗 0–300 全零是片头扫描环不跑（play1 实战带自帧 3227，**全零先查窗口再查工具**）、
  C=1 判据须剔除跨帧事件。
- **负面证据**：21 组只装载到 **7** 组、52 行只用到 **11** 行 ⇒ 域语义只对已装载部分有 witness；
  `rec0==$7F` 仅 advL4 有 witness 不外推；「装载⇒目标格必有变化」是三带观测不是规则
  （三带未变数与空记录数逐带精确相等 304/520/1288，复算层只给单向解释）；advL4 的 `$1B=2` 槽用过
  4 个不同组基 ⇒ **「同类」候选不能按槽号定义**；不答谁决定 `$00BF` 取值、不答 8 列含义、
  不答组与敌人类型的对应；`$1B` 与 `$1C` 的槽号关系属调度层。
- **新契约** `tapes/dd2_record_domain_v1.jsonl`（127 行）含 `[$B4D2,$C000)` 的 **raw 字节段**与装载段
  本体字节＋9 条 keySites ⇒ 复算层可只用 raw 自行再导出全部结构，**不采信采集工具的结论**；
  无时间戳无路径，换目录重跑逐字节一致。
- **边界照旧**：**R-MOVE-2 仍未命名**、`Game::tick()` 未接线、Rust 零改动；机器级装载/筛选语义一律不命名
  `R-*`；JS 管归属配对／Python 管独立复算／Rust 只管已证数值律，三者互不背书。
  sabotage 由另一 agent 开发，本批未触碰（暂存 sabotage 计数 0）；**不 push**。
- **门禁**：fmt 通过＋clippy 0 警告＋test **46 通过 1 ignored**（与 P5c5 逐项相同）＋cargo doc 仍只有
  `coef_at` 一条遗留告警。
- **P5c7 候选**（推荐序）：① **`$00BF`／`$00C7` 的取值来源取证**——本批证到「给定这两个索引必然读到哪一行、
  按什么算法改哪几格」，P5c5 证到「它们只在装载期被写」，剩下唯一缺口是**写入值从哪张表／哪条流来**，
  补上它「组」才第一次具备可归属的身份来源；② 8 字节行的**列语义**（本批给的是列→格的机器映射，
  哪几列是有符号位移、哪几列是尺寸/帧数需跨带正反样本才能命名，容易过度概括）；
  ③ 记录域与 P5c3 谓词漏斗的串联（`f5` 拒绝值 `$1E` 与表长 30 是否只是巧合）。
  取证批次一律不改 Rust 模型、不命名 `R-*`。

---

## 2026-12-10 P5c7：`$00BF`／`$00C7` 的取值来源取证（本批已提交 `1ebb988`、未 push）

- **批次性质**：取证批次。批次问题＝P5c6 证到「给定这两个索引必然读到哪一行、按什么算法改哪几格」，
  P5c5 证到「它们只在装载期被写」，**剩下唯一缺口＝写入值从哪张表／哪条流来**。
  入库＝`tools/entity_source.js`（新工具，含 `[S1]/[S3]/[A1..A5]/[A8]/[A9]` 层）、契约
  `tapes/dd2_source_domain_v1.jsonl`、`evidence/p5c7_value_source.md` ＋ `p5c7_recompute.py`/`.txt`
  ＋ `p5c7_checksums.txt`。**Rust 侧零改动、不命名任何 `R-*`、`Game::tick()` 不接线。**
- **三条互不背书的证据链**（本批的方法论收获，比结论更值得留）：① 写站是谁＝`[V]⊆[S]` 区间 ＋
  `[B0]+[V]+[PK]` 重放帧末快照；② 值从哪来＝def 候选多挂 ＋ **运行时最近执行现场**裁决 ＋ 逐事件值等式；
  ③ 凭什么说没骗人＝python 自带 6502 表**独立重扫**静态集、独立重解码／重算地址与被读字节／重写值等式、
  跨带决定性。**核心设计决策：静态窗口回找 def 不可信**（6502 字节流不自同步，最短窗口会把上一条指令的
  立即数字节解成合法指令，实锤 `ph$0877b`／`ph$081e8`／`ph$1881c` 三处），**静态只给候选，结论一律由运行时裁决**。
- **静态允许误检**：候选 739（store 192／rmw 547）里 **196 站无编译外壳**＝纯误检；
  def 候选取「**所有对齐链的并集**」1,921 条（133 站有候选、均 14.4 条/站）。
- **动态层三带**：窗内写入 5,411／12,992／15,690（合计 34,093），等式闭合 33,156（97.3%），
  **[A5] 未归属 0／0／0**，帧末快照重放 **34.8 万格子失配 0**，跨 NMI 0；`$00C7[0..6]` 承担
  5,398／12,979／15,619 次，**`$00BF[0..6]` 只有 12／12／70 次**（P5c5 的「只在装载期写」换了口径复现），
  邻居 `$00C6` 各带 1 次、**`$00CE` 三带零写入**。
- **结论（取值来源）**：`$00C7` 五族＝`lda $00c7,Y ⇒ and #$7f` 自保留（2,479／6,063／6,633）、
  `lda $0063,Y ⇒ and #$80 ⇒ eor #$80 ⇒ ora $00c7,Y` 注镜像位（同数）、**ROM 表 `lda $8258,Y`**
  （表体 `phys$08258..$825b = 00 01 02 01`，Y 来自 `lda $5c,X`，154／223／819）、handler／清零环立即数
  （`$02`／`$7f` 773 例／`$00` 七圈清零环 `ph$1881b`／`$05..$0b`／`$10,$11`／`$23,$24,$25`）、
  RAM 透传 `lda $03ce,X`。`$00BF` 六族＝开机填充 `$00`、玩家重生 `$00/$01`、命令流 `lda ($2b),Y`
  读 ROM `$9aaa/$9ae6/$9c58/…`、**RAM 生成队列 `lda $0448,X`**（`$12/$15/$16/$1a`）、复位／过场 `$1e/$1b`
  ⇒ **组号要么来自 ROM 常量要么来自 RAM 队列，带内没有第三种通道**。
- **静态清单漏站是判据抓出来的**：pass1 play1 未归属 15 全来自 `ph$1d7fb sta $0,X`（基址 `$00` 在窗口外，
  按候选规则收不到），`--extra-sites [120827]` 补挂后归零 ⇒ **完备性不由清单整齐保证**。
- **复算层 `p5c7_recompute.py` 退出码 0＝零反例**：R0 自研重扫 739＝golden 739 差异 0；R1/R2/R3a-f/R4/R5/R7
  全部 0 反例；R6 分组 218 冲突 0。**新增 def 源址三档独立复读**：ROM 走 golden raw＋当时 `prg[4]`、
  零页走 `p0` 快照、`$0100..$7FFF` 由 `[V]` 写入流重放（advL4 9 例与工具读数逐例相同，R3f 判据点 7,458→7,467）；
  因 `watch` 是 def 挂钩**首次执行**才登记，**每个 RAM 源址第一次读数不可独立复读**，3 例单列不判定。
- **自我纠错六条**（全在 `evidence/p5c7_value_source.md` §5）：最贵＝「最近执行的 def」曾用总线写序号
  `wseq`，而 `lda $c7,Y` 与 `and #$7f` **之间没有总线写**，平局被更早候选抢走并形成 **11 例巧合假闭合**
  （改挂钩执行序号 `hs`）；其余＝多算子链的值等式要取指令入口状态 `dfa` 而不是更早的装载读数 `lrd`、
  def 窗口必须取**所有对齐链的并集**、`eqTag` 读错字段名静默失效、`DEFWANT` 表串位改模式感知
  （`selector_static.js` 的 `DEFR` 同类问题**只登记不改共享模块**）、**复算层自己的 RAM 源址盲区**在首次
  正式跑报出 12 例假 R5 反例＋3 组假 R6 冲突（根因是量具读不到 RAM，不是结论错）。
- **负面证据**：`ph$09fb6 [stream_tail_timer_9fb6]` 三带 **937 次**值出处不判定（写站落在 idiom 入口，
  `orig()` 吞掉整条例程；只由 R1/R2 证明归属）；三带实际写过本窗只有 24／22／43 站、501–520 站带内从未执行；
  **第二跳未取证**（`$0448,X` 队列与 `($2b),Y` 流指针各自的上游写入者）；不说某个组号＝哪一种敌人、
  不说 `($2b),Y` 与 P5c6 行指针是否同一物、不裁 ROM 表 `00 01 02 01` 的语义。
- **确定性**：golden 换目录 `cmp` 0；play1 事件流同工具重跑 `cmp` 0；复算输出同命令重跑 `cmp` 0。
  三带事件流合计 247,401,492 B 不入库仅登记 sha256。
- **门禁**（Rust 零改动 ⇒ 读数与 P5c5/P5c6 逐项相同）：fmt 通过＋clippy 0 警告＋test 46 通过 1 ignored
  ＋`cargo doc` 仅 `coef_at` 一条遗留告警。sabotage 由另一 agent 开发，本批未触碰未 stage（暂存计数 0）；未 push。
- **下一批 P5c8 三选一**（推荐序）：① **R-MOVE-2 参数生命周期续证**——本批把行指针取值闭合到
  「handler 立即数／ROM 表／RAM 透传」三族，正好接 P5b12 的「六个 caller 各自的参数从哪取、何时改、流向哪」；
  ② 8 字节记录行的**列语义**；③ **`$E0 bit4` 的手柄来源**（P5b12 只证到它是快慢道翻转的充要输入）。
  取证批次一律不改 Rust 模型、不命名 `R-*`。
---

## 2026-12-10 P5c8：`dd2-record-grid/v1`＝记录域装载段 `$B3D8..$B4D1` 的机器级分层差分（本批已提交 `978d6a3`、未 push）

- **批次性质**：机器级差分批次（六通道之第六），**不是**取证批次，也**不是**领域规则。批次问题＝P5c6
  证到「给定 `$00BF[$1B]` 与 `$00C7[$1B]` 必然读到哪一行、按什么算法改哪几格」、P5c7 证到「这两个索引只在
  装载期被写且写入值只有 ROM 常量与 RAM 队列两族来源」，但两条都是**读代码＋读轨迹**得来的，装载律本身
  从来没有在真 6502 上**逐点**执行过。本批把它从「静态阅读」升级为「全定义域机器对拍」，并把不可判定的
  点**显式登记**。入库＝producer `tools/record_grid.js` ＋ golden `tapes/dd2_record_grid_v1.jsonl`
  （2,125,249 B，sha256 `2741f72b…`）＋ `evidence/p5c8_record_grid.md`/`_gate.txt`/`_checksums.txt`
  ＋ `specs/gamediff/README.md` 新节 ＋ Rust 侧 `record`／`record_grid` ＋ 10 条测试。
- **参照机**与 P5c1–P5c4 同一台（`Machine` ＋完整 ROM 图，**不** `enableCompiled`），`PRG_BLOCK=5`，逻辑址＝phys。
  入口两条：`ENTRY_FULL=$B3D8` 真调用形态；`ENTRY_LOADER=$B40C` 只走装载腿，**是为让算术定义域可穷举而
  人工进入的**，`jsr $b40c` 全图 **0 站**这一事实由 golden 的 `loaderLayer.note` 原文声明，不留给读者发现。
- **分层证法**（单点输入 `8 记录字节 × 相机 × 基准 × 12 格 pre` 不可穷举）：A 寻址 **128×128＝16,384 全量**；
  B 取负 `rec0×rec1` 全 **2^16**（两条腿吃同一对加数）；C1/C3 重定位两腿各全 **2^16**；C2 高字节平移；
  D 写回址 **X 全 0..7**＝360 点；E 哨兵 3,072；F 入口现场 8,192。**执行 259,844 点，GATE PASS 19/19，15.2 s。**
- **三条新事实**：① **`$04` 由「登记不裁决」升级为机器可判**——入口 `&= x==0?0x3f:0xcf`、前半段
  `|= x==0?0x40:0x10`、后半段 `|= x==0?0x80:0x20`，D 层 X 扫满 0..7 使位对 `X==0→bit7:6`／`X!=0→bit5:4`
  第一次有逐值证人；② **X=7 是真地址别名不是建模技巧**——`$22+7 == $29`，而 `$B3F0 sta $29` 早于一切装载写
  ⇒ 空记录或前半段被跳过时 cell5 留下的是**组基低字节**而非入口现场；golden D 层给出**恰好 14 例**证人，
  Rust 的 `alias_cell` 从 `CELLS` 数据推导并对 14 断言（别名消失也会被抓）；③ 两层间接的「**ASL 截进 8 位 Y**」
  有全量证人，有效索引＝`v & $7F`。
- **不判定登记**（既不记通过也不记反例）：**w 类 12,891 点**行指针落在入库 `raw` 段之外 ⇒ 只判地址律，
  12 格不判，且 G6 无关性对它们不适用；**`rpUnknown` 3,328 点**连行指针都无法从 `raw` 复算。Rust 侧
  `address_law().checked` 恰好＝`16,384 − 3,328`，测试对**两个数同时断言** ⇒ 「盲区扩大」与「把盲区算成通过」
  都会被抓住。
- **跨产物守卫**：G1a 装载段 250 B ＋ `raw` 2,862 B **逐字节等于已入库的 P5c6 golden**（不用本批自证）
  ＋17 段 keySites 映射自检；Rust 侧 `raw_window_matches_the_independently_recorded_domain` 再做一次同口径比对。
  G1c 证 **136 条指令每条至少被执行一次**（定义域完备）；G8 按「站点访问集合」分组，使「步数唯一」真的意味着路径已被刻画完整。
- **自我纠错四条，本批全部属 golden 自描述缺陷**（机器侧没被骗，被骗的是 golden 的读数者）：
  ① **B 层首版把第二个扫描量扫在相机加数 `rec2/rec6` 上**，而取负律是 `cell0 = -(rec0+rec1)` ⇒ 落盘的
  cell0/cell1 与该量**完全无关**，2^16 行只证人 256 个行为；现改扫 `rec0×rec1` 并落**四列**，`a+b` 交互第一次
  真正入库。**教训：producer 内部比了 12 格 ≠ golden 记录了 12 格；落盘列必须与被扫的量有因果关系。**
  ② F 层声明 `two:true` 却只带一个扫描量 ⇒ 行不能自解释（现补 `h2` 前缀＋`into:"camlo"`，并把「两个扫描量都要
  落盘」写进 `rowEnc`）；③ B/C 层 `spec.rec` 拿 `NOSENT` 当未遮罩列占位而机器吃到 0（改 `ZERO_REC` 模板，
  规则＝**只有被遮罩覆盖的列才是占位**）；④ `rowEnc` 文案同步。连同历史九条共十三条入册。
- **Rust 侧**：`record`（装载律模型，一句一控制流决策）＋ `record_grid`（reader）＋ `tests/record_grid.rs`
  10 测；测试文件头注写明「No `R-*` name appears in this file, and none should be added」。
- **门禁**：fmt 通过＋clippy 0 警告＋test **56 通过 1 ignored**（原基线 46/1，本批＋10）＋`cargo doc` 仍只有
  `coef_at` 一条遗留告警。确定性＝换 cwd／`--out` 换目录重跑 `cmp` 逐字节相同；golden 无时间戳无绝对路径。
- **对上一批推荐的勘误（本 HANDOFF 自我纠错，与前例 P5c4 勘误同类）**：P5c7 末「P5c8 三选一」之①把
  「**R-MOVE-2 参数生命周期续证**」列为推荐，**这件事 P5b28 已经做过**（`tools/callerparam.js`／
  `callerparam2.js`／`callerparam_static.js`，两带 3,575 次内核入口的 `d`／`θ` 逐例归因 UNPROVEN=0），
  且 P5b29…P5b31 已把它推进到折半到达条件、改写腿去向、`idx111` 值来源链，P5b34/P5b35 再推进到 `$04/$05`
  距离闸门与使能链 ⇒ **不要再重复立项**。另须记住 **DD2 线有两条平行批次序列**：**b 系列已到 P5b37**
  （旧前缀，commit message 里没有 `DD2`），**c 系列 P5c1→P5c8** 为近期（消息带 `DD2`）；引用结论前先查
  另一条序列是否已经证过。
- **边界照旧**：**R-MOVE-2 仍未命名**、`Game::tick()` 未接线、机器级装载语义一律不命名 `R-*`；
  JS 管归属配对／Python 管独立复算／Rust 只管已证数值律与机器级通道，三者互不背书；调度／扫描门／派发／
  参数生命周期／数值五层分开。sabotage 由另一 agent 开发，本批未触碰未 stage（暂存 sabotage 计数 0）；**不 push**。
- **下一批候选**（推荐序；取证批次一律不改 Rust 模型、不命名 `R-*`）：① **记录域 8 列的列语义**——P5c6 给的是
  列→格机器映射，哪几列是有符号位移、哪几列是尺寸／帧数需**跨带正反样本**才可命名，容易过度概括，故排在有
  把握的取证之后；② **`$E0 bit4` 的手柄来源**——P5b12 只证到它是快慢道翻转的充要输入，**它是如何从 NMI 手柄
  状态产生的尚未取证**，两条结论不得合并；③ **装载段的调用者归属**（属调度层，与 R-MOVE-2/3 遗留的 bank7
  逻辑 tick 上游接续；P5c8 已把「谁调用装载段」列为不判定）。

## 2026-12-10 P5c9：`dd2-hitgate-grid/v1`＝使能闸门 `$B14B..$B20F` 的机器级分层差分（本批已提交 `94a111f`、未 push）

- **批次性质**：机器级差分批次（七通道之第七），**不是**取证批次，也**不是**领域规则。批次问题＝P5b35 只证到
  实战带里这扇门被敲 9,011 次并登记三出口与 `$04` 的三个置位位，而敌门 4b/4c/4d、门 5b、`#$6F` 旁路、
  `$0034` bit7 支路**在三个观测带内一次都没走到** ⇒ 对它的认识全部来自读反汇编＋读带内样本。本批把 12 字节
  现场**分层穷举**（S/W 各 256、Qp/Qpm/Qe/Qes 各 256、C 65,536、P 1,024、M 65,536、Tp/Te 各 512、H 16
  ＝**134,672 点**，`head.exec=134,679`），带内不可达的支路由构造现场给出机器证人。入库＝producer
  `tools/hitgate_grid.js` ＋ golden `tapes/dd2_hitgate_grid_v1.jsonl`（780,062 B，sha256 `1d3c3a66…`）＋
  `tapes/dd2_hitgate_live_v1.jsonl`（330,873 B，sha256 `d29316b1…`）＋ `evidence/p5c9_hitgate_grid.md`／
  `_gate.txt`／`_checksums.txt` ＋ README 新节 ＋ Rust 侧 `hitgate`／`hitgate_grid` ＋ 10 条测试。
  **GATE PASS 13/13**（网格）／**14/14**（带 `--live`，执行 143,566 点，14.2 s）。
- **逐点比较五项**＝出口 `$04`／进位／出口类别／步数／**机器节点路径** ⇒ 钉的是控制流图，不只是它的输出；
  `head.instrStarts = head.machineExec = 96`（span 94 条＋SEC 桩 2 条）⇒ 每条指令都被机器真执行过。
- **四条新事实**：① **写后读别名**（本批最重要）——`lda $43,X` 是零页变址，`$1A=$C1` 时 `$43+X` 就是 `$04`
  本身，而例程两行之前刚 `sta $04` ⇒ 敌门 1a/1b 读到的是**清三位之后**的 `#$68` ⇒ **不旁路**（首版模型把
  `$43[$1A]` 当入口常量，**机器对模型错**，G4 对此给正向断言）；② 出口类别＝span 内**最后一条实际执行到的
  指令址**，不是 RTS 后被 +1 的 `cpu.pc`（`$B400` 入栈 ⇒ 拿 `cpu.pc` 判出口会把三条 RTS 全部错认）；
  ③ 分支见证的单位是**相邻两条实际执行 PC**——22 条相对分支里 10 条位于节点 run 内部，节点序列里没有它们的
  位置 ⇒ 本批要求每条分支两条出边各有证人（44 条，缺 0）；④ 三出口全局不变式 `C=1 ⟺ 出口 $04&7==0`
  （134,672 点反例 0；SEC 桩 856 次全部低三位为 0 且路径不含任何写站）。
- **实战带**＝`hitgate.js`（P5b35 采集器）的 `[HTP]` 入口全现场 ⇒ 参照机重跑＋模型复算 ⟺ `[HTQ]` 观测出口：
  advl4 1,452（不计 26）／p12 4,470（不计 69）／2p 2,965（不计 29）＝判定 8,887 ＋ 不计 124 ＝ **9,011**，
  与 P5b35 的 `[HTP]` 总数吻合（跨产物守卫）；去重 2,242 个入口现场、`conflict` 全 0。**Rust 不复述 producer
  的计数**：测试自己把这 2,242 个现场喂给 `hitgate::judge`，与 **tape 观测到的** `out/c` 及机器步数逐条对拍
  （`rust_replays_every_distinct_live_call`）。
- **★本批最贵的一条＝流程教训**：Rust 侧三条失配能存在一整轮，是因为上一轮只跑到 **`cargo build` 干净**就
  收工了——**编译通过不等于对拍跑过**（reader 甚至从没读过一次真实 golden）。此后：**新 reader 必须先跑通一次
  真实 golden**，收工口径以门链为准（fmt `--check` → clippy `--all-targets` 0 警告 → `cargo test` → `cargo doc`）。
- **Rust 侧三条自我纠错**（golden 与 JS 模型一直是对的，错在 Rust 转写）：① **类别表两腿被抹成同样掩码**——
  `and #$7f` 只发生在 partner 一侧，`ldx $19 / cmp $AD93,X` 用**原值**索引（`$19=$80` 真读 `$AE13`）
  ⇒ C 层 **1,998 点**失配；**槽号 ≤7 的带内样本永远看不到这条差别**，只有全量层能抓。② **玩家侧两段判定被
  合成一个布尔**——机器先比 `$03E0[$1A]==$19`，目标合了才读 epoch；首版 `maps()` 把两者 `&&` ⇒「目标合、epoch
  旧」的点少了 `$B1D5` 一整段（4 条指令），按 golden 路径统计 **Tp 层 120 点**（Te 0）。**模块头注一直写着
  正确的两段律，是实现没照做——文档正确不能替实现背书。** 现改 `fwd_leg()`／`rev_leg()` 各返回
  `(target_ok, epoch_ok)`。③ **reader 的 `$43` 读回用线性址**而非 `&$FF` ⇒ W 层 **64 点**判定失配、别名计数
  虚报（S 层 reader 66 vs 生产者 2）；恰好是 G4 要否证的那个「朴素线性址」假设——producer 靠真机器躲过的坑，
  reader 凭线性内存模型又踩了一遍。
- **producer 侧十四条自我纠错**入证据 §6c，最贵三条＝出口判据误用 RTS 后的 `cpu.pc`、`$43[$1A]` 被当入口常量、
  分支见证按节点序列统计导致 10 条分支被误判「无证人」；其余含写面判据被第二次 `applyCtx` 盖掉越界写、G10 键漏
  入口 `$04`、闸门文字把计数写死成 0、W 层 `junk:null` 与 note 不符、`head.exec/gates` 随 `--live` 变化（已冻结）、
  `expand()` 传参形态、`wantReach` 断言址、W3 epoch 自检缺前置、死代码与名不副实的 `--quick` 删除。
- **reader 契约收紧**：层元数据只在 `head.layers`，`layer` 行只带 `codes`/`paths`，两处重复的 `n`/`path`/`zero`
  由 reader **交叉核对**、不一致直接 panic；`head.layers` 声明却没被记录的层同样 panic；`contains_index` 公开是
  为了让测试与 reader 共用同一份下标配对口径，而不是各写一遍。
- **不判定登记**（既不记通过也不记反例）：**可达性属 P5b35 取证带**（本通道只证「给定输入机器怎么判」，不证
  「哪些输入真能出现」）；`$1A>7` 的槽号只为钉 `cpx #$04` 的地址/进位律而扫；`cat[i] (i≥8)` 读到的是 ROM
  **代码字节**，只钉地址不赋语义；**`$04` bit3 语义未知**（G7 只证原样穿过）；**bit0/1/2 的下游归属未证**——
  哪条记录列消费哪一位、敌侧各臂里「玩家」是哪个槽，均无证据（P5b35 §6）；门 5b 在模式字节层到达 0 次。
- **门禁**：fmt 通过＋clippy **0 警告**＋test **66 通过 1 ignored**（原基线 56/1，本批＋10）＋`cargo doc` 仍只有
  `coef_at` 一条遗留告警。确定性＝换 cwd／`--out` 换目录／带与不带 `--live` 三种跑法网格文件逐字节相同；本批用
  入库 golden 重跑一次，两份产物 `cmp` 逐字节相同（`p5c9_gate.txt` 头部记录该事实）；golden 无时间戳无绝对路径。
- **边界照旧**：**R-MOVE-2 仍未命名**、`Game::tick()` 未接线、机器级使能语义一律不命名 `R-*`；JS 管归属配对／
  Python 管独立复算／Rust 只管已证数值律与机器级通道，三者互不背书；调度／扫描门／派发／参数生命周期／数值
  五层分开。sabotage 由另一 agent 开发，本批未触碰未 stage（暂存 sabotage 计数 0）；**不 push**。
- **下一批候选**（推荐序；取证批次一律不改 Rust 模型、不命名 `R-*`）：① **使能闸门的下游归属**——`$04`
  bit0/1/2 谁消费（本批已把它钉成机器级派发图，但「写记录」这件事发生在 `$B14B` 的**调用者**里，与 P5c8 的
  装载段相接；不闭合这一步就不能说这扇门与记录写入是同一件事）；② **记录域 8 列的列语义**（需**跨带正反样本**
  才可命名，容易过度概括）；③ **`$E0 bit4` 的手柄来源**（P5b12 只证到它是快慢道翻转的充要输入，两条结论不得
  合并）；④ **装载段的调用者归属／bank7 逻辑 tick 上游**（调度层）。

## 2026-12-10 P5c10：`dd2-postgate-grid/v1`＝使能闸门**下游两站**（在场否决 `$AD9B..$ADC5` ＋ 装载臂 `$ADC6..$AE20`）的机器级分层差分（本批提交后未 push）

- **批次性质**：机器级差分批次（八通道之第八），**不是**取证批次，也**不是**领域规则。批次问题＝P5c9 把使能
  闸门 `$B14B` 钉成机器级派发图之后，它的**下游**只剩静态阅读：`$04` 被写成那样之后，紧随其后的两站把什么
  写进 `$04`、把哪个槽的三连装进 `$0E..$12`、按什么条件从哪个出口离开。调用关系由本批 G0b 复核＝扫描环
  `ph$0ad70 jsr $ad9b` → `ph$0ad73 jsr $b210` → `ph$0ad78 jsr $adc6`（全 PRG 字面 `jsr/jmp` 目标＝两入口，
  各恰一站）。入库＝producer `tools/postgate_grid.js`＋`tools/postgate.js` ＋ golden
  `tapes/dd2_postgate_grid_v1.jsonl`（4,620,465 B，sha256 `ece41307…`）＋ `tapes/dd2_postgate_live_v1.jsonl`
  （420,421 B，sha256 `b6d98b08…`）＋ `evidence/p5c10_postgate_grid.md`／`_gate.txt`／`_checksums.txt`／
  `_sum_{advl4,p12,2p}.txt` ＋ README 新节 ＋ Rust 侧 `postgate`／`postgate_grid` ＋ 16 条测试。
  **GATE PASS 18/18**（网格）／**20/20**（带 `--live`，实战 1,896 次调用，11.0 s）。
- **网格**＝**134,652 点**／15 层：侧号门 `$19`/`$1A` 各 256、哨兵门两个读点各 256、掩码律 `$04` 256 ×
  四种腿配置 1,024、读点定位 72、同槽退化 256、无关性 128×2、头部甲/乙 `$19`/`$1A` 各 256、臂选择 `$05` 256、
  两臂装载映射 `$19×$1A` 全 2^16 ×2、写后读别名带 180。逐点比较**出口址类别／步数／全部目的单元／写面**，
  路径入库的层另比**机器节点路径**（`path_checked = 134,652 − 256`）；`machinePresence 21/21`、
  `machineStage 43/43` ⇒ 每条指令都被机器真执行过；6 条分支 × 2 出边 = 12 条证人，缺 0。
- **四条新事实**：① **侧号门方向与 idiom 头注相反**——`lda #$01/cmp $19/bcc` 的 taken 是 `1<$19` ⇒
  **只有槽号 ≤1 才执行掩蔽**，`idiom/entities.js` 的 `slot_presence_mask_apply` 写「唯 `$19>$01` 才做」，
  由 G3 让机器裁决（两腿全 256 扫，反例 0），**只登记不改 idiom 文件**；② **湮灭律** `#$94 & #$62 == 0` ⇒
  两腿都执行时出口 `$04` **恒为 0**（P-M 层 A 组 256 点出口全 0，反例 0）；③ **装载臂装的是「另一个槽」的
  三连**——臂1（`$05` bit1）装**槽 $1A** 的 `$26:$28` 并 `$11←$19/$12←$1A`，臂2（bit2）反过来装**槽 $19** 的
  `$23:$25` 且 `$11/$12` 互换（G8a/G8b 各 62,500 非别名点正例、反例 0）；④ **只有 `$43,x` 是零页变址**，
  `X ≥ #$E0` 时回绕落进 `$23:$28`（头部乙读回头部甲刚写的格）或标量 `$04/$05/$19/$1A`，
  `$0063,x`/`$030F,x`/`$03CC,x` 是绝对变址不回绕（S-D 3036 别名点、S-W 180 点逐点机器 ⟺ 模型）。
- **实战带**＝`tools/postgate.js` 记 `[PE]/[SE]` 入口现场、`[SM1]/[SM2]` 腿写站直证、`[X1]/[X2]/[XR]`
  **首次**离开 span；装载臂入口落**两个整窗**（`$0000–$01FF`、`$0300–$04FF`）而非六个读数 ⇒ 读者可脱离
  采集器复算回绕与绝对变址。advl4 302→301（不计 1）／p12 1,037→1,028（不计 9）／2p 262→262，装载臂
  30→29／82→82／194→194，合计判定 **1,896**、去重 227 现场、六个 mismatch 计数全 0。三带合计
  **腿1 执行 16 次、腿2 执行 0 次、双腿同执行 0 次** ⇒ 湮灭律只有网格证人。
- **★本批最贵一条＝`mulberry32` 转写错误**：Rust 实现写成 `t = (t + imul(t^t>>>7, 61|t)) ^ t`，生产者原文是
  `t = t + Math.imul(a ^ a>>>7, 61|a) ^ t`——**第二个 `imul` 用种子 `a`，不是第一个乘积 `t`**。垃圾填充就是
  每个点的内存 ⇒ 从 S-E 层起 **384 点**失配。而上一轮交接摘要对这条的记载是「已核对与 JS 一致」。
  **与 P5c9 的流程教训同源：靠"读代码核对"确认的等价性不算数**，以真 golden 跑通为准；现在生产者前 12 个垃圾
  字节被钉成跨语言常量（种子 6221067 ⟹ `3ee5cfe44e6448530f03f1bc`），漂移会先在这里炸。
- **其余自我纠错**：Rust 侧另两条口径＝恒等样式在 JS 里是 `zpPat || w3Pat` ⇒ **两个窗都铺**、写面判据必须是
  「末值 ≠ 入口快照」（排除栈 `$0100–$01FF`）而不是「有没有被写过」；测试自身两条＝拿 `$03CD` 当无关址
  （它正是 `$03CC+$19`）、把 G8c 的 3036（两个头部）与 `head.layers[S-D].alias` 的 1536（发射头）当成同一个数。
  **producer 侧六条**最贵三条＝P-A 层首版用「读到 `#$FF` ⇒ 跳过」预测全部 64 点（腿门先挡住 ⇒ 该观测器在
  `$19>1` 上**没有判别力**，61/64 被误报反例）、`status` 优先级漏接层字段导致「status 无关性」**判据空转**
  （判据自己失效而全绿，比反例更危险）、垃圾流首版跨点续流导致现场依赖此前跑了多少点（逐点重放不成立）。
- **不判定登记**（既不记通过也不记反例）：**可达性属 P5b33/P5b34 取证带**（可达域只有槽号 ≤7）；
  `X ≥ $14` 的绝对变址别名带在本通道**没有观测器**（腿门只放行槽号 ≤1 ⇒ 只钉地址律不赋语义）；
  callee `$AE21`／记录行解释器**不在本通道视野**；臂1 走 `jsr` 出口后是否再走臂2 不判（口径＝**首次**离开
  span）；**湮灭律可达性**未证；`$04` 三个置位位的下游归属、`$0E..$12` 五个发射格的领域含义、装载出的记录行
  给谁消费，全部未证 ⇒ 整条通道**不命名 `R-*`**，`Game::tick()` 不接线。
- **门禁**：fmt 通过＋clippy **0 警告**＋test **82 通过 1 ignored**（原基线 66/1，本批＋16）＋`cargo doc` 仍只有
  `coef_at` 一条遗留告警。确定性＝换 cwd（`/tmp`、`/home/ft`、`workshop`）／`--out` 换目录／带与不带 `--live`
  四种跑法网格文件逐字节相同，live 重跑 `cmp` 相同；本批最后一次跑法与入库版本 `cmp` 相同，故
  `p5c10_gate.txt` 描述的就是入库那两份 golden。golden 无时间戳无绝对路径。
- **对既往 HANDOFF 的勘误四条**：① P5c9「下一批候选①＝`$04` bit0/1/2 谁消费」与 **P5b34 [G5] 重复**——
  [G5] 的写站普查早已把 `ph$0adae`(`and #$94`)/`ph$0adc3`(`and #$62`) 登记成低三位的消费者，本批做的是
  **逐点机器对拍**（＋装载臂），不是首次发现，引用时不要把两者写成同一件事；② `idiom/entities.js` 的
  `slot_presence_mask_apply` 头注腿门**方向相反**（实为槽号 ≤1 才掩蔽），本批只登记不改文件；
  ③ `mulberry32` 那条＝**"读码核对"不可信**，凡跨语言转写的 PRNG／算术，必须以真 golden 跑通＋钉跨语言常量为准；
  ④ `$9F41/$9F49`（P5b3 的运动写手）是**写指令执行后的 PC**，实际 `STA` 起始址在 `$9F3E/$9F46`，
  记录证据时两种址要同时注明（此条 §P5b3 已录，此处重申以免再混）。
- **边界照旧**：**R-MOVE-2 仍未命名**、`Game::tick()` 未接线、机器级两站语义一律不命名 `R-*`；JS 管归属配对／
  Python 管独立复算／Rust 只管已证数值律与机器级通道，三者互不背书；调度／扫描门／派发／参数生命周期／数值
  五层分开。sabotage 由另一 agent 开发，本批未触碰未 stage（暂存 sabotage 计数 0）；**不 push**。
- **下一批候选**（推荐序；一律不改 Rust 模型、不命名 `R-*`）：① **记录行解释器 `$AE21`/`$AE66`** 的机器级差分
  （18 项向量表＋`$B139` 推进尾；本批已把「装载臂 jsr 出去到哪」定为不判定，正好接续）；② **`$E0 bit4` 的
  手柄来源**（P5b12 只证到它是快慢道翻转的充要输入，两条结论不得合并）；③ **装载段／扫描环调用者归属与
  bank7 逻辑 tick 上游**（调度层）。


## P5c11（2026-12-11）· 记录行解释器三站的机器级分层差分＝第九通道 `dd2-rowinterp-grid/v1` ＋ `dd2-rowinterp-live/v1`

- **批次性质**：机器级差分批次（九通道之第九），**不是**取证批次；**不命名 `R-*`、`Game::tick()` 不接线**。
  产出：`tools/rowinterp_grid.js`（参照机＋网格＋实战带对拍）、`tools/rowinterp.js`（采集器）、
  两份 golden、Rust `rowinterp`/`rowinterp_grid` ＋ `tests/rowinterp_grid.rs`（11 测）。
- **批次问题**：P5c10 把「装载臂两条 `jsr $AE21` 出去到哪」定为不判定，那一站（记录行解释器）此前只有静态
  阅读。三问交给机器：行号→行指针→行首字节→属性向量→`jmpi` 目的址的整条地址算术；`$AE38` 补丁尾由谁从
  哪儿进入；补丁尾按什么规则改四个变址单元、何时才 `INC $43,x`。
- **静态归属（G0b）**：`$AE21` ← 恰 2 站（`ph$0ae00`/`ph$0ae1d`，都在装载臂体内）；`$AE66` ← 恰 5 站
  （span 内 `ph$0ae35` ＋ 外部 `ph$0afe7`/`0b040`/`0b129`/`0b144`）；**`$AE38` ← 0 站**。0 站的直接后果：
  `$AE65` 的 `rts` 弹的是**装载臂**那条 `jsr` 的原始返回址（实战 311/311 落 `$AE03`/`$AE20`），
  **不是** `$AE38` ⇒ 一次弹址对拍同时是 caller 栈纪律的证人。
- **规模**：22 层 **2,898 点**，**GATE PASS 17/17**（不带 `--live` 14/14）。机器覆盖 20/20、9/9、22/22
  条指令真执行，4 分支 ×2 出边缺 0，出口 `rowinterp{dispatch 1204}/attrjmpi{dispatch 593}/postdispatch{rtsPost 1101}`，
  19 层逐点**机器节点路径**（`path_checked=2,640`；不带路径的三层＝A-STACK 2＋I-A 128＋I-B 128）。
  派发律判定 1,535（跳过不可预测 262）反例 0；补丁尾 1,101 点＝bit7 早退 134／INC 402／不 INC 565，
  别名证人 RAW1 30／RAW2 21。golden 215,556 B `e4727563…`；live 6,249,402 B `a9ae68a2…`。
- **实战带**：判定 `310＋2,030＋311＝2,651`（外部站原始 2,036），九个 mismatch 全 0，不计只有 `r1Int 1`/`r2Int 6`。
  外部四站 2,036 ≫ 头内 `jsr` 311 ⇒ 属性向量 jmpi 主要被别处直接跳入。
- **四条新事实**：① `$AE38` 只能靠栈返回进入（上一条）；② **X 寄存器锁存**——`$4A,x` 在 `x=#$C6/#$C7` 折回
  `$12/$11` 标量本身，改了标量不改寄存器，而 `$AE5A` 的 `ldy $12` 会重载被改后的 `$12`（`C-X11 x=$C7` 是网格
  唯一分叉证人）；③ **两条方向相反的写后读别名**：`$12=x+7` 读到刚写的 `#$60`（bit1=0 ⇒ 永不 INC，RAW1 30 点），
  `$12=x+$26` 读到 INC 后的 `$03E7,x`（判据＝`(入口+1)&2`，RAW2 21 点有反号正例）；④ 两次 `ASL` 折进 8 位 Y ⇒
  表内偏移 ≤`$FE` 永不跨页、行首字节 bit7 完全无效（128 对全等）；真表 **18 项**（宽度自检 36 B），表项 0＝
  `$AE9D` 起首 `$60` RTS。
- **本批最贵（producer 侧）**：初稿无条件写 `$0F=$0E^$A5`、`$10=$12^$3C`，把实战快照里的 `$0F/$10` 覆写成派生值，
  再拿它去对拍真实观测 `o0f/o10` ⇒ 七格里两格**按构造恒假**（G11 310/310 全红），而参照机与模型在覆写后的字节上
  仍一致 ⇒ G2 全绿。**失配的是判据失效，不是反例**：先修判据（记录窗＞样式＞fill＞junk），不动模型语义。
  其余 producer 六条入证据 §6b（ROM 表往 RAM 窗种、三窗重叠、20→18 项、码宽 13→15、raw 扩到整个
  `$8000–$FFFF` 视口、闸门行首数字原是「列出计数之和」把 31 次调用印成「判定 62」）。
- **Rust 侧七条**（§6a）：`head.ret` 是 `$hex` 串（`num()` 直接 panic）；**`paths` 编码＝每条已执行指令一个字符**
  （模型只发节点序列 ⇒ 2,640/2,640 全错，新增 `model_path()` 并把「长度＝步数」钉成断言）；**写面允许集必须用
  种植后的入口 `$11`**（`x=$CE` 时 `c43` 落址就是 `$11` ⇒ 用 `ctx.x11` 会**凭空造反例**，`run` 之后再读同样错），
  测试同时断言「字段口径会误报」以保判别力；live 每带计数要对 `r*Uniq` 且按 tape 过滤；上一轮的「C-X11 窗外写点」
  是**算术错误的假警报**（`$04C7`/`$04E6` 都在行窗内）——**先跑真 golden，别把推测当阻塞**；`mulberry32` 以真
  golden＋跨语言常量（6221067 ⟹ `3ee5cfe44e6448530f03f1bc`）为准；测试注释把不带路径的层写成十条（实为三层，
  已把 `(层名,点数)` 列表钉成断言）。
- **门禁**：`cargo fmt --check` 通过；`clippy --all-targets` 0 警告；`cargo test -p double-dragon-ii`
  **93 通过 1 ignored**（原基线 82/1，本批 +11）；`cargo doc` 仅 `coef_at` 一条遗留告警。
  grid `points=2898 mismatch=0 path_checked=2640 path_mismatch=0 path_steps_bad=0 face_bad=0`；
  live `points=2651` 派发／四格／弹址／写面／步数差异全 0。
- **确定性**：最终跑法（cwd＝workshop、不带 `--out`）两份产物与入库版本 `cmp` 逐字节相同；换 cwd
  （workshop//tmp//home/ft）、`--out`/`--live-out` 换目录、带与不带 `--live` 四种跑法两份都逐字节相同；
  三条 `--live` 输入也是**重采**的，与上一轮那三份 `cmp` 相同。工具两处只改控制台输出，改后重跑 golden 不变。
- **对既往说法的勘误四条**：① 「C-RAW1 36 点一律不 INC」**不成立**——`$12` 是 8 位索引、`$03C8,x` 是 16 位
  绝对变址，`x≥$F9` 时断裂（本层 6 点，`x=$FF`），G5 记的 RAW1 别名 30 与 Rust 的 `off_alias==6` 互为证人；
  ② **「本批不 push 是用户常令」不成立**：`HANDOFF.md`/`AGENTS.md` 里没有这条，它最早是 P5b27 前后某轮交接
  自己写的收工句被逐级抄成常令；`HANDOFF.md:1106` 的收工口径本来就是 `commit+push+ls-remote`。**今后每批收工
  一律 `git push origin main` ＋ `git ls-remote origin main` 校验**；③ 被反复当作「绝不能 stage 的未提交改动」的
  sabotage 文件（`Cargo.{toml,lock}`、`rust/README.md`、`sabotage-domain/`、`domain_export.rs`、
  `domain_snapshot_tests.rs`、`docs/sabotage-domain-evaluation.md`）其实早已在另一 agent 的 `1412f99`（P16）里
  提交并推送，本地与 `origin/main` 对齐后噪音消失；④ `lib.rs` 初稿的「4,671 calls」在两份 golden 里都不存在，
  已换成 reader 能断言的 310／2,030／311 与外部站 2,036。
- **边界照旧**：**R-MOVE-2 仍未命名**、`Game::tick()` 未接线、机器级通道一律不命名 `R-*`；JS 管归属配对／
  Python 管独立复算／Rust 只管已证数值律与机器级通道，三者互不背书；调度／扫描门／派发／参数生命周期／数值
  五层分开。**push 状态**：本批两笔提交已 `git push origin main`，`git ls-remote origin main` 已核对到本批 tip。
- **下一批候选**（推荐序；一律不改 Rust 模型、不命名 `R-*`）：① **`$E0 bit4` 的手柄来源**（P5b12 只证到它是
  快慢道翻转的充要输入，「如何从 NMI 手柄状态产生」尚未取证，两条结论不得合并）；② **装载段／扫描环调用者归属
  与 bank7 逻辑 tick 上游**（调度层；逻辑 tick 与视频帧非一一对应，「每帧更新」必须先拆成六个不同频率的事件）；
  ③ **属性表 18 项各自 handler 的语义**（本批把「`jmpi` 出去到哪」定为不判定正好接续，但需跨带正反样本才可命名）。

## P5c12（2026-12-11）· 记录流推进尾 `$B139`＋再派发头 `$AE66`＋双桩 `$B147`/`$B149` 的机器级分层差分＝第十通道 `dd2-advtail-grid/v1` ＋ `dd2-advtail-live/v1`

- ★**收工纪律（本批再次勘正，写给下一轮的自己）**：**「P5c8 起每批只落本地提交」不是用户常令，用户明确否认说过**。
  它和 P5c11 勘误②是同一条源头＝某轮交接自写的收工句「本批未 push」被后面每一批抄成事实、逐级硬化成"常令"。
  唯一口径来自 `AGENTS.md`/`HANDOFF.md:1106`：**每批两笔 `DD2` 提交后一律 `git push origin main` ＋
  `git ls-remote origin main` 校验到本批 tip**。今后不要再在任何交接里写"未 push"当作可接受的收工状态。
- **批次性质**＝机器级差分批次（十条通道之第十），**不是**取证批次：零领域规则落地、不命名任何 `R-*`、
  `Game::tick()` 不接线、领域 crate 零改动。批次问题＝P5c11 把两件事登记成不判定（`$AE38` 只能靠栈返回进入、
  `jmpi ($002B)` 出去到哪），而把记录流往前推一跳的正是 `$B139`（推进 `$29:$2A` 后 `jmp $AE66`，
  从另一侧接上第九通道）。三个具体待答：adv 从哪来（立即数站 ⇄ 流读站）、一跳的读集与写面是否真闭合、
  「字面站＝0」到底是没入口还是入口不在字面量里。
- **形状**＝一跳**两段不连续 span**（`$B139–$B147` ＋ `$AE66–$AE77`，16 条指令），出口＝第一次 `jmpi $AE76` 之后
  （目的 handler 不执行）；双桩 `$B147 clc/rts`、`$B149 sec/rts` 靠 `rts` 离开 ⇒ `units[].exit = null`。
  **静态入口站闭合**：`jmp $B139` 恰 **20** 站（17 站 adv＝站内立即数／3 站 `lda ($29),Y` 从流里读
  `$0AEBD`/`$0B0A8`/`$0B136`）；`$B147` 三种静态入口种类全 0；`$B149` 字面站 0 但相对分支落点恰 **3**
  （`$0B16C beq`/`$0B17B beq`/`$0B18A bcc`，owner 全是 P5c9 已证使能闸门 `$B14B–$B210`）。
- **网格**＝15 层 **1,510 点**（非抽样）逐点机器对拍（含机器节点路径），`GATE PASS 13/13`；逐点比类别／步数／
  出口标志／`sp`／post 指针／行首字节／表两字节／派发目的址／写面。四条**独立于模型**的律：`G3` 推进律
  `post = pre + adv`（判定 1,398＝跨页 224＋不跨页 1,174＋高字节溢出 5）、`G4` head 的 bit7 只留下 C
  （H-HEAD↔H-HEADHI 掩码后 128/128 全等＋出口 C＝bit7 判 1,414 反例 0）、`G5` 表外现场 873/1,414（**只在网格**）、
  `G9` 自指别名证人 3/4/9。golden `249,402 B` sha256 `899449b3…`；live `776,302 B` sha256 `311323b0…`。
- **实战带**＝`GATE PASS 5/5`：判定 **1,695 跳**＋**552 次桩执行**，五类差异（`mmBad/postBad/dispBad/stBad/stepsBad`）
  全 0 **加上 `headBad = 0/1,695`**；不计四项（`skipDec/skipRam/skipMid/skipBank`）全是观测结果且全为 0；
  立即数站配对 1,411（不符 0）／流读站 284；带内出现站点 12/20。
- **六条新事实**：① 「字面 `jsr`/`jmp` 站＝0 ⇒ 没执行」被**动态否证**——`$B149` 实战 552 次，入口 100% 落那三条
  分支站（`ph$0b16c` 362／`ph$0b17b` 189），另 1 例 `from=rti@ph$1ec26` 单列；`$B147` 三带 0 次 ⇒ 只登记为
  **死代码候选**，不下死代码结论；② **erase 假象让一整条旧结论作废**（见下条勘误）；③ 实战带的**行首字节从种植
  输入变成被预测量**（post 100% 落 `$Bxxx`、`pg` 恒 `4,5,14,15` ⇒ 行首字节只能由 post 址＋窗口映射算出来再比）；
  ④ 再派发索引＝**`2 × 行首字节`** 且 `asl`/`tay` 折进 8 位 ⇒ bit7 对派发完全无效（与 `$80B9` 动画向量表由
  `<<2` 勘正为 `×2` 同族：**索引缩放因子必须机器裁决**），Rust 另有一条不经模型、直接从 `raw` 读
  `TBL+((head*2)&$FF)` 小端两字节的复核（judged 1,396／野 873／表项 0 ⇒ `$AE9D`）；⑤ **adv 不能按小常数建模**：
  11 个立即数站 adv ≡ 站内字面量，全部大值 22/26/38（284 次）**只**来自唯一流读站 `ph$0b136`；⑥ **一跳不是每帧
  一次**：相邻两跳直接续接／不续接＝125/84、314/204、584/387，单帧最多 9/14/10 跳（不续接者＝`$29:$2A` 被别处
  改写，改写者本通道不判）。另出口标志：入口 C 置位 817/1,695、出口 C 置位 **0**/1,695、出口 status 恒 `$B0`。
- **对本仓库既有说法的勘误四条**：① **上一轮「实战带行首字节 ≥18（表外派发）94/210、184/519、106/972」整条作废**
  ——那是 `enableCompiled(...,{erase:true})` 把已证代码段填成 `0xFF` 的读口径假象；改从未擦除 ROM 读之后实战表外
  ＝**0/1,701**，且「流读站 `A` ≠ ROM 字节」从 24/63/192 降到 **0/0/0**（那才是真交叉校验）。今后引用表外派发
  口径只能是网格的 873 点；② 「字面站 0 ⇒ 没入口」不成立（同新事实①）；③ `H-STATUS` 层的 `sweep` 标签
  「C/Z/D/I 各两态」**不成立**，实扫 C/Z/B（`(k&4)?0x04` 落在 `status0=$24` 已置的 bit2 上空转，16 token 只有
  8 个 status）⇒ **全网格与三带都没有 `D=1` 点**，十进制段的拒绝打分只有手钉证人；**只登记不改工具**（改标签会
  改 golden 字节）；④ 「写入事件 PC」与「指令起始 PC」必须同时注明（P5b3 `$9F41/$9F49` 教训在本批的对应物＝
  挂钩命中口径下的"执行 0 次"≠静态不可达）。
- **★本批最贵一条（Rust 侧）＝模型从未把入口 `A` 装进寄存器**：`Flags::of()` 把 `a` 置 0，`hop()` 直接
  `adc rd($29)` ⇒ adv 恒 0、**1,510 点里 1,112 点失配**，而 `cargo build` 一路干净——P5c9/P5c10 那条
  「编译通过≠对拍跑过」**第三次应验**。其余六条＝实战 `obs.haddr` 是 JSON 数字而 reader 的 `addr()` 只收 `$hex`
  串（第一行就 panic）；`inp` 的 `:tag` 人读后缀没剥掉导致宽度互校 panic（修＝切 packed/tag、`Layer.tags` 逐点
  保留且**禁止当预测量**、互校升级为逐点）；`stack_slot` 的 `& 0xff` 空操作与 `matches!` OR 链（clippy）；
  **我自己写的两条测试期望是错的**（实战双桩不是"扫了多个现场"而是**同一现场重放 552 次**：`sp=$F8`／返回址
  `$6DAD`／出口恒 `$AD6E`；`G3` 少的 16 点是 `H-ALIAS` 不是 `H-STATUS`，逐点核算 225−1／1,189−15／1,414−16
  与生产者口径一致）；`Consts` 缺 `PartialEq/Eq`。
- **producer 侧八条**（证据 §6b）最贵三条＝`readByte` 的 erase 假象（勘误①）；键格式不统一造出
  `immBad = 1411/1411`（判据**按构造恒假**）与 `siteSeen={"undefined":1701}`（判据**空转**）——**判据自己失效
  而一路全绿比反例更危险**；**相对分支偏移只有 `<<24>>24` 才是符号扩展**（首扫桩入口得 0 条，几乎把这条入口链
  整个漏掉，正是「字面站 0 ⇒ 没入口」那个错误念头的工具版本）。余＝`writeTape` 按 `gateRes` 写闸门会让网格
  golden 随 `--live` 长行（已改冻结 `GRID_GATES.rows`）、`[T]` 在补 `from/site/js` 前被复制、判 ROM/RAM 不能用
  `ph !== a`、`bankOk` 窗内偏移写错导致 206/206 误判、实战判据拆分并把行首字节改成被预测量＋新增 `G17`。
- **不判定登记（11 条，全文见证据 §10）**：记录行是谁的行、11 个实战行首字节取值各对应哪种属性 handler；
  谁选 adv（17 个立即数站的站主码、3 个流读站的字节由谁写进流）；`$29:$2A` 在两跳之间被谁改写；派发落点之后
  的 handler 语义（机器停在 `jmpi` 之后）；`$B147` 是否真死；`$0B18A bcc` 只有静态证人；`D=1` 无 golden 证人；
  表外派发只在网格；`pg ≠ 4,5,14,15` 的拒绝路径无 golden 证人；实战双桩只有一个现场；本契约 `head` **没有**
  `notJudged` 字段（P5c11 有），所以以上只登记在本文件。
- **门禁**：`cargo fmt -p double-dragon-ii --check` 通过；`clippy -p double-dragon-ii --all-targets` **0 警告**；
  `cargo test -p double-dragon-ii` **119 通过 1 ignored**（原基线 93/1，本批＋26，`tests/advtail_grid.rs` 新建）；
  `cargo doc --no-deps` 仍只有 `coef_at` 一条遗留告警。grid `points=1510 bad=0 path_full=1510`；live 五类差异全 0。
- **确定性**（本批重新复验，未改 JS 工具、golden 字节未变）：`advtail_grid.js --out /tmp/... --live ... --live-out /tmp/...`
  产出的两份与入库版本 `cmp` 逐字节相同；不带 `--live` 从 `/tmp` 与 `/home/ft` 两种 cwd 跑出的网格 golden 亦逐字节
  相同；闸门文本仅首两行（路径／耗时）不同。golden 无时间戳无绝对路径。三条采集 jsonl 不入库（复采命令在证据 §9）。
- **入库**：`tools/advtail.js`／`tools/advtail_grid.js`／`tapes/dd2_advtail_grid_v1.jsonl`／
  `tapes/dd2_advtail_live_v1.jsonl`／`evidence/p5c12_advtail_grid.md`（§0–§10）／`_gate.txt`／`_checksums.txt`／
  `_sum_{advl4,p12,2p}.txt` ＋ `specs/gamediff/README.md` 第十节 ＋ Rust 侧 `src/advtail.rs`／`src/advtail_grid.rs`／
  `src/lib.rs`／`tests/advtail_grid.rs`。**push 状态**：本批两笔已 `git push origin main` 且 `git ls-remote origin main`
  已核对到本批 tip。
- **边界照旧**：**R-MOVE-2 仍未命名**、R-MOVE-3 未启动、`Game::tick()` 未接线、机器级通道不命名 `R-*`；
  JS 管归属配对（`[Q1]`/`G15`/`G0`）／Rust 只管已证机器级语义，互不背书——**本通道一条干净复算不能作为
  「Rust 已能复现行走或滑行」的证据**；调度／扫描门／派发／参数生命周期／数值五层分开。
  **sabotage 由另一 agent 开发：本批零改动零 stage**（暂存 sabotage 计数 0；工作区里他的未提交改动一律不碰）。
- **下一批候选**（推荐序；一律不改 Rust 模型、不命名 `R-*`）：① **`$E0 bit4` 的手柄来源**（P5b12 只证到它是
  快慢道翻转的充要输入，「如何从 NMI 手柄状态产生」尚未取证，**两条结论不得合并**）；② **装载段／扫描环调用者
  归属＋bank7 逻辑 tick 上游**（调度层；逻辑 tick 与视频帧非一一对应）；③ **属性表 18 项／实战 11 个行首字节
  各自 handler 的语义**（需跨带正反样本才可命名，本批已把派发落点分布交出来正好接续）；④ **`$B147` 到底是不是
  真死**（换观测带或定点干预）；⑤ 顺手项：下次因其他原因重生成 golden 时把 `H-STATUS` 的 `sweep` 标签改对、
  并给 grid `head` 补 `notJudged` 字段。**取证批次一律不改 Rust 模型、不命名 `R-*`；一次只落地一条有证据的规则。**

## P5c13（2026-12-11）· 属性向量表 handler 族「运动层写入侧八员」的机器级分层差分＝第十一通道 `dd2-rowhandler-grid/v1` ＋ `dd2-rowhandler-live/v1`

- ★**工作区目录已改名**：`/home/ft/wzong/workspace/src/games` → **`/home/ft/wzong/workspace/retro-rewind`**。
  P5c12 及更早证据文档 §9 里的绝对路径已失效（旧文档不改，新文档一律用新路径）；`git -C` 的根目录也变了。
- **批次性质**＝机器级差分批次（十一条通道之第十一），**不是**取证批次：零领域规则落地、不命名任何 `R-*`、
  `Game::tick()` 不接线。批次问题＝P5c12 登记的第一条不判定「派发落点之后的 handler 语义（机器停在 `jmpi`
  之后）」。三个待答：谁在推进记录流（调度器还是 handler 自己）、八员交给推进尾的 adv 从哪来、
  八员的读集／写入律／写面能否逐点机器对拍。
- **形状（现扫 ROM）**＝表 `$AE79` 18 项、窗口 `$AE9D..$B139`（不含 `$B139`）；本批八员由**可复算判别式**
  选出＝「体内无 `jsr` **且**绝对址引用 ⊆ `$0063/$0077/$0080/$030F`」⇒ `[0,5,6,12,13,14,15,16]`
  （`k4` 引用 `$0063|$03e7` 被排除、`k11` 只碰 `$00bf` 但含 `jsr`）。其余＝算术/比较族 `[1,2,3,4]`、
  嵌套族 `[7,8,17]`（`jsr $AE66`）、外呼族 `[9,10,11]`（`jsr $BDFB`/`$C006`）各留一批；窗口内另有
  **202 条指令**不在本批节点集（含内部入口 `$AEEB`/`$AF63`）。节点合计 **71 条指令**全部被参照机真执行。
- **网格**＝75 层 **14,380 点**（34 字段现场，逐点含机器节点路径）`GATE PASS 15/15`（不带 `--live`）。
  四种层口径：公共四件（`ADV`/`STAT`（**64 个 D=0 且 bit5=1**）/`STACK`/`JUNK`）＋成员特定扫读点＋
  `ALIAS`（七员 60 点）＋`X`/`Y` 无关性（八员 4,096 点）。golden `2,926,478 B` sha256 `d86bbbcf…`；
  live `485,854 B` sha256 `2a97b1c7…`。
- **实战带**＝`GATE PASS 6/6`：三带 `109/283/634` 入口 ⇒ 判定 **1,024** 站（两条 k12 站站内落中断 ⇒
  **整站**不判，不是只丢写面字段），机器⇄模型⇄观测三路差异全 0；写面非空 234 站、
  「写入值恰好等于旧值」豁免 144；归属有两条独立读数（挂钩址 ＋ **入口处从 `($29),0` 现读的行首字节**）
  ⇒ `head == k` 1,024/1,024；入口来源三带只有 `ind @ ph$0ae76`（非 jmpi 进入 0）。
- **跨通道（`G20`）**＝本批 1,026 入口 ⇄ 第十通道 1,695 条 hop：691 桶里同帧即足 685、靠 ±1 帧＋`jsr` 型
  `$AE66` 闭合 6、闭合不了 0；出口侧 380 站的 `jmp $B139` 站点都在 hop 流里且那一跳入口 `A`＝本站 adv。
  口径边界要写清：`jsr` 型 `$AE66` 不产生 hop ⇒ 那 6 条由 `jsr` 型 `[D]` 记录解释，但后者额度（72/185/387）
  远大于缺口 ⇒ **只证明「没有归不了位的入口」，不证明那几条的原因**。至此记录流三段首尾相接：
  `$AE66 jmpi` 落点（P5c12）→ handler 体（本批）→ `jmp $B139` 带 `A=adv`（P5c12 的入口）。
- **九条新事实**（全文证据 §4）：① **只有 k0 终止记录流**（其余 17 员一律 `jmp $B139` ⇒ 不是调度器在推）；
  k0 的 `xtgt` 三带只有 `$B12C` 284／`$AE38` **311**／`$AFEA` 51；弹回窗口内的 335 站改成按本员节点集停表判定。
  ② **adv 是每员一条 ROM 字面量**（`k5=$03 k6=$02 k12/k13/k14/k16=$01 k15=$02`），k0 相反＝逐点透传入口 A
  ⇒「adv 与入口 A 无关」对 k0 **不成立**，两件事不能混写。③ 写入值律：k12/k13 只写 `$40`/`$C0`＝`$0F` 的
  bit7 且互为镜像 256/256；k14 的 `$2B` 与 `$030F,Y` 都＝那条 16 位减法（`SEC` 后两条 `SBC`）的**无借位**
  标志（无借位 `$C0`／有借位 `$40`，`bcc` 方向由机器裁决）；k15 只在 `$43,x` 为负时写且读写同格；
  k16 读 `$030F,x` 加 `$80` 写回同格（8 位回绕无进位链）。④ **两种变址口径**：只有 `$43,x` 零页回绕
  （`$CE→$11`、`$E6→$29` ⇒ 写回的其实是标量格自己，最危险那例是回绕到流指针）；`$0063/$0077/$0080/
  $030F,x` 是 16 位绝对变址（`x≥$89` 够栈页、`x≥$F1` 越 `$0400+`）**不回绕**；实战三带两者恒等 ⇒ 回绕
  实战侧 0 证人。⑤ **入口 A/X/Y 是死值**（每条腿先 `ldx/ldy $11|$12` 或 `#imm` 覆盖）——但这条现在是被
  `G14` 扫出来的律，工具第一版写死 0 时它只是默认值。⑥ 三带 `($29)` 全落 `$8000+` ⇒ 行首字节是
  **被预测量**（`G18` 1,024/不符 0）；RAM 流格种植路径实战无证人。⑦ 实战写入面：`k5→$0045`、
  `k6→$0043..$0046`、`k12/k13→$030F/$0310/$0311/$0312`、`k15→$0047/$0048`。⑧ 站内中断的站**整站**不判。
  ⑨ k0 出口 status 三带恒 `$B0`（与 `G10` 的透传律不矛盾，本通道不解释谁设定它）。
- **本批最贵一条（producer）＝`CV_SLOTS` 基址写成字符串再 `parseInt` ⇒ `NaN`**：十个索引格全部落到
  `$0000` 互相覆盖、**一格都没种上**，JUNK 层因此读到窗外垃圾（k16 输出码 101 种），而 `G2` 机器⟺模型
  **仍然全绿**（两边读同一份错现场）——只有「读集闭合」这类**跨点必须不变**的判据把它暴露出来，
  单一口径的对拍抓不到共同的错。其余十六条（`/tmp/p5c13/fix*.py`、`patch*.py` 15 件脚本在案）中最值得
  留名的：`dv` 用 `$FF` 当哨兵使「写入 `$FF`」与「没有存写」不可分辨；参照机 `get status` 恒置 bit5
  （`core/cpu/mos6502.js:65`）而模型第一版透传 ⇒ 512 点全失配、可扫描域因此是 64 而非 128；无关性判据
  把被扫量算进输出键 ⇒ 判据**按构造恒假**（首版"反例 7"＝七员全灭）；闸门改吃**机器**编码 `mcodes`
  （P5c12 同族）；步数三处漏计/多计；`CODE_FIELDS` 首尾相接自检；存写条数差必须在合并**之前**比；
  k0 的 16 组返回址里有 2 组弹回窗口内（`$00B0→$B001` 实测续跑 33 步还替别人写 `$29:$2A`）⇒ 不进判据；
  `G11` 别名证人按 `ea≤$2C` 认会把 k14 合法写 `$2B` 的 2,256 点全算成证人（计数空转）；采集器 `[Q3]` 的
  pg 判据第一版拿四位串比五位址 ⇒ 恒不等＝空转。
- **Rust 侧**＝新增 `src/rowhandler.rs`／`src/rowhandler_grid.rs`／`tests/rowhandler_grid.rs`（**31 测**，
  含 9 条 should-panic）；`cargo test -p double-dragon-ii` **150 通过 1 ignored**（原基线 119/1，本批 ＋31）；
  `fmt --check` 通过、`clippy --all-targets` **0 警告**、`cargo doc` 仍只有 `coef_at` 一条遗留告警。
  唯一非新增改动＝`tests/advtail_grid.rs` 的 `map().flatten()`→`flat_map`（clippy）。**本批 Rust 侧没留
  逐轮迭代脚本**，所以证据 §6a 按「实现与测试里已成为防线的点位」登记（10 条），不写成事故经过——
  与 JS 侧「15 件补丁脚本在案」是两种口径，不要混为「Rust 侧没有返工」。
- **对本仓库既有说法的勘误五条**：① 本批计划稿「不含 `jsr` 的八个表项」**不成立**（无 `jsr` 的有 12 项），
  今后只能写「运动层写入侧八员＝无 `jsr` 且绝对址 ⊆ 那四组数组」；② 「adv 是从流里读出的数据」对这八员
  不成立（七员 `lda #imm`、k0 透传），流读 adv 属第十通道那 3 条流读站；③ idiom 的 `facing_store_pos`/
  `facing_store_neg` 从本批起才有**机器事实**（此前只是静态阅读名，语义仍不命名）；④ 工作区目录改名
  （见本段首条）；⑤ 与 P5b3「写入事件 PC vs 指令起始 PC」同族：`[X]` 的 `xtgt` 是**离开窗口时的 `cpu.pc`**
  （跳转型恒 `$B139`），不是那条 `jmp` 自己的址（`$B0BB` 等），§1a 表里两套址同时给出。
- **不判定登记（网格 7 ＋ live 4，测试逐条守住，删一条就红）**：谁把槽推到某 handler（装载段／扫描环＝
  P5b33/P5b34 带）；`$43,x`／`$030F,x` 写入值的领域含义；含 `jsr` 的十员与算术族；出口之后（`jmp $B139` 起）
  ＝第十通道；`D=1` 十进制带（网格与三带**都无 D=1 点** ⇒ 拒绝打分只有手钉证人）；实战 `x≥$89` 落栈页的现场
  不可复算；表项 1/2/3/4 与内部入口 `$AEEB`/`$AF63`；`k14`/`k16` 三带 0 次、`k5` 只在 advl4、`k15` 只在
  advl4+p12 ⇒ 观测带覆盖问题；`($29)` 落 RAM 窗与 `$43,x` 零页回绕两类路径实战 0 证人；`jsr` 型 `$AE66`
  的额度缺口不给原因；`$B147` 是否真死（本批未触及）。
- **门禁**＝`cargo fmt -p double-dragon-ii --check` 通过；`clippy -p double-dragon-ii --all-targets` **0 警告**；
  `cargo test -p double-dragon-ii` **150 通过 1 ignored**；`cargo doc --no-deps` 仅 `coef_at` 一条遗留告警。
  网格 `points=14380 mismatch=0 faceBad=0 storeBad=0 storeMerge=2010 pathBad=0`；live 判定 1,024 各差异全 0。
- **确定性**＝带 `--live` 重跑（`--out`/`--live-out` 指 `/tmp/p5c13/rerun2/`）两份产物与入库版 `cmp` 逐字节
  相同、闸门文本只差首行与末两行（路径与耗时）；不带 `--live` 且 cwd 换 `/tmp`、`--out` 换目录亦逐字节相同；
  采集器重采 `tape_advL4` 的 jsonl 与生成 golden 用的那份逐字节相同、摘要文本与入库 `p5c13_sum_advl4.txt`
  逐字相同。golden 无时间戳无绝对路径。三条采集 jsonl 不入库（复采命令在证据 §9）。
- **入库**：`tools/rowhandler.js`／`tools/rowhandler_grid.js`／`tapes/dd2_rowhandler_grid_v1.jsonl`／
  `tapes/dd2_rowhandler_live_v1.jsonl`／`evidence/p5c13_rowhandler_grid.md`（§0–§10）／`_gate.txt`／
  `_checksums.txt`／`_sum_{advl4,p12,2p}.txt` ＋ `specs/gamediff/README.md` 第十一节 ＋ Rust 侧
  `src/rowhandler.rs`／`src/rowhandler_grid.rs`／`src/lib.rs`／`tests/rowhandler_grid.rs`（另 `advtail_grid.rs`
  一处 clippy 修法）。**push 状态**：本批两笔已 `git push origin main` 且 `git ls-remote origin main` 核对到本批 tip。
  **未跟踪的遗留文件本批不 stage**：`evidence/__pycache__/`（Python 缓存）、`evidence/p5b37_smoke_v2_tool.txt`
  （P5b37 那批的 smoke 输出）——谁要入库请单独一笔，别混进 DD2 批次。
- **边界照旧**：**R-MOVE-2 仍未命名**、R-MOVE-3 未启动、`Game::tick()` 未接线、机器级通道不命名 `R-*`；
  JS 管归属配对（`[Q1]`/`[Q2]`/`[Q3]`/`G0`/`G15`/`G19`/`G20`）／Rust 只管已证机器级语义，互不背书——
  **本通道一条干净复算不能作为「Rust 已能复现行走或滑行」的证据**；调度／扫描门／派发／参数生命周期／
  数值五层分开。**sabotage 由另一 agent 开发：本批零改动零 stage**（暂存 sabotage 计数 0）。
- **下一批候选**（推荐序；一律不改 Rust 模型、不命名 `R-*`）：① **嵌套族 `[7,8,17]`**（三员 `jsr $AE66`，
  占窗口内剩余 202 条指令的主体）＝正面取证「`jsr` 型嵌套派发为什么能返回」，本批只登记为结构观察；
  ② **算术/比较族 `[1,2,3,4]`**（`$041E,x`/`$03E7,x`/`$0363,x`/`$4A,x`）＝别的实体数组，需与 P5c5 的六条
  写入面闭合对接后才好命名；③ **`$E0 bit4` 的手柄来源**（已连续几轮推荐未做；与「它是快慢道翻转充要输入」
  两条结论**不得合并**）；④ **装载段／扫描环调用者归属＋bank7 逻辑 tick 上游**（调度层）；
  ⑤ **`$B147` 到底是不是真死**（换观测带或定点干预）；⑥ 顺手项：live `head.units` 里 k0 的 `advSite` 为
  `null`（`rts` 无站点），下批若按站点统计 k0 需另立字段；换观测带时注意补 `k14`/`k16` 的现场与
  `$43,x` 零页回绕的正反样本。**取证批次一律不改 Rust 模型、不命名 `R-*`；一次只落地一条有证据的规则。**

---

## P5c14（2026-12-11）· 属性向量表**嵌套派发族** k7/k8/k17 的机器级分层差分＝第十二通道 `dd2-nest-grid/v1`

* **本批内容笔＝`e6b76c9`**（本笔只写交接状态，两笔一并 push，push 后 `git ls-remote origin main` 核对）。
* **批次性质**＝**机器级差分批次**（十一条通道之第十二），**不是**纯取证批次。据此改一条纪律措辞：
  「取证批次一律不改 Rust 模型」的适用条件今后写成**「纯归属／相关性取证批次」**；机器级差分批次
  按 P5c11–P5c13 先例可以新增机器级模块，但仍**不命名 `R-*`、`Game::tick()` 不接线**。
* **批次问题**＝P5c13 登记的第四条不判定「嵌套族（体内含 `jsr $AE66`）只作结构观察」。三问：
  返回的条件是**结构性**还是**数据性**／返回时现场还剩什么（栈、`$29:$2A`、返回址）／
  子流指针怎么算、三员是不是同一套。三问全部有机器答案（下面三条结构事实）。
* **形状**＝表 `$AE79` 18 项不变；本批三员 `k7=$AFC2`／`k8=$B019`／`k17=$B10F`，
  `jsr` 站 `$AFE7`/`$B040`/`$B129`，返回站 `$AFEA`/`$B043`/`$B12C`；允许段＝连续段
  `$AE66..$B14B`（派发头＋家族窗＋推进尾＋两个 flag stub），预算 520 步，出口五类
  `ret 6,589 / chain 0 / left 83 / budget 6 / crash 6`（**`chain` 本带 0 证人**）。
  「自己的返回站」＝机器在 k0 那条 `rts` 上弹出的返回址恰等于本员 `jsr+2`，**不是** PC 路过那个址。
* **网格**＝45 层 **6,684 点**（参照机判定 6,541／观察 143），17 条闸门全 PASS（不带 `--live`，
  本批不采集实战带），`mismatch=0 ioFence=0 storeMerge=0 storeTrunc=0 fails=0`，全程 ~2 s。
  golden 2,830,730 B sha256 `6e5fecda…`；`raw` 段是**整张 PRG 262,144 B**（32 个 `$2000` bank，
  按 bank 址列）——只给 `$8000–$FFFF` 会让读者重跑 ILHI 层时落在自己看不见的字节上（`fix33`）。
* **三条结构事实**＝① **返回是数据的不是结构的**：一跳充要条件＝子流行首 `(row&$7F)==0`
  （`G8` 双向违例 0）；行首非零 ≠ 永不返回，而是子链先走别人的推进尾，实测 27 点 `hops=1`
  才回来，返回站处 `$29:$2A`＝子指针＋子链推进量（`1:12 / 2:12 / 3:3`）——**多跳只登记不预测**
  （预测它＝要建模另外 15 个表项），越表节点 246 读数全部落在家族节点并集 312 址内（越族 0）。
  ② **派发头丢位 7**（`asl A` 在 `tay` 前）⇒ 索引＝`row&$7F`＝128 槽对 18 项表，表外 110 项向量
  49 个 < `$8000`、8 个落回家族窗；**表项 0（`$AE9D`）是全表唯一含 `rts` 的体** ⇒「谁终止一条
  嵌套链」有唯一答案；`jmp ($002B)` 的页跨越缺陷在派发头里，每一跳都经过。
  ③ **adv 不是一种东西**：`k7=#$09`／`k8=#$05` 是 ROM 字面量，**`k17` 无字面量**＝还原主流后从
  `($29),1` 读（`JUNK@17` 32 点 32 个不同 adv 全预测正确）。
* **另一条机器事实**＝三员三套子指针算法（`k7` 主流址＋Y2 处内联 16 位对、Y2 来自 `$AFF5`/`$B007`
  按 `$12<2` 选腿；`k8` 主流址＋**内联单字节**相对；`k17` 无偏移表、`y=2×cell+2`）；偏移索引是
  `$bf,X` **零页变址** ⇒ `X≥$41` 页内回绕，回绕能把索引格落到流指针 `$29` 自己。
* **定义域（拒绝打分的口径，全部写进 golden 的 `head`）**＝派生律八句前置条件
  `zp11/zp12/zp29/zp2a/cell/il/ih/sub`（种植是**有次序的覆写**，别名可盖掉律要读的那一格）；
  实测域外 29 点（`zp11/zp12/zp29/zp2a` 各 6、`cell` 2、`il` 3；**`ih`/`sub` 两句 0 命中＝无证人**），
  其中机器仍返回 14 点。观察原因合计 `domain 29 / row 102 / io 12`；`int`/`fence` 两类
  **本带 0 命中**；`D=1` 在任何种植之前就被拒。**故意不做的"优化"**：不许模型改读机器在 `$AE6A`
  的读数来决定要不要预测——那会让律与观测读同一份现场（P5c13 `CV_SLOTS` 事故的成因）。
* **跨通道**＝`G16` 只读**已入库**的 `tapes/dd2_rowhandler_live_v1.jsonl`（不改对方产物）：
  实战带 k0 弹回 646 次的去向**集合**＝`{ae38} ∪ {afea k7, b043 k8, b12c k17}`，集合外 0。
  `$B043` 三带 0 次＝**观测带覆盖问题，不判「k8 不嵌套」**。
* **工具侧登记 34 条／存留 34 件／执行过 32 件**（`fix18`/`fix25` 是未执行草稿，`fix19`/`fix26`
  是其执行版），逐件 sha256 在 `evidence/p5c14_checksums.txt`；本批起按 P5c13 立的纪律
  **补丁脚本全程直接写进 `evidence/`，不留 `/tmp`**。最贵三条＝
  ① `fix34`：`head.idxSrc` 写成裸数 `11`/`12`（想表达零页格 `$11`/`$12`）——JS 内部三处用法都不碰
  机器 ⇒ 17 条闸门**一个数都没变**，是 **Rust 读者**对 `nest::Member::idx_src()`（真值 `0x11`）撞出来的
  ⇒ **契约里凡是「地址形状」字段一律 hex**；② `fix24`：栈律把返回站写成入口-4（应入口-2）
  ⇒ 6,589 个 ret 点全红，另模型给 `cmp` 写了 V（参照机 `cmp` 不碰 V）、结构律未按出口类守卫；
  ③ `fix5`/`fix27`：判据自身的错**方向一律是变松或把一跳与多跳混成一类**，永远不会让对拍变红，
  只有双向判据（`G8`）与无关性码种数（`G11`）这类反向证人抓得到。
* **Rust 侧**＝新增 `src/nest.rs`（机器级律）／`src/nest_grid.rs`（golden 读者＋**独立重放**，
  只吃 `inp` 列不吃 `mcode`）／`tests/nest_grid.rs`（**36 测**，含 8 条 should-panic）；
  `cargo test -p double-dragon-ii --all-targets` **186 通过 1 ignored**（基线 150/1，本批 ＋36）；
  `fmt --check` 通过、`clippy --all-targets` **0 警告**、`cargo doc` 仍只有 `coef_at` 一条遗留告警；
  唯一非新增改动＝`src/lib.rs` 两行 `pub mod`。**登记口径与 P5c13 相同**：JS 侧有补丁脚本实物，
  Rust 侧按「实现与测试里已成为防线的点位」登记 10 条（证据 §6a），不是「Rust 侧没有返工」。
* **勘误五条**：① P5c13 那条「adv 是每员一条 ROM 字面量」**只覆盖运动层写入侧八员**，
  不得推广到整张表（k17 读流）；② 「jsr 型嵌套派发为什么能返回」这个**提法作废**，答案不是
  "能不能返回"而是"第几跳返回"；③ 批次性质措辞（见本段第二条）；④ 契约字段 hex 纪律；
  ⑤ 新立口径「栈最深点＝净压深度，不是 `sp` 计数器最小值」——已核对前批工具里没有 `minSp`，
  所以这条是**新增**而非纠正前批。**本批对 `idiom/` 零改动**：三员既有注与机器读数逐条一致。
* **不判定登记（本通道新增，测试逐条守住）**：子流行首字节与内联流字节的**领域含义**（只证机器
  怎样算它们）；谁把槽推到 k7/k8/k17（装载段／扫描环＝P5b33/P5b34 带）；多跳的推进量属子链各员；
  算术族 `[1,2,3,4]` 与外呼族 `[9,10,11]`（`jsr $BDFB`/`$C006`）；`ih`/`sub`/`chain`/`int`/`fence`
  五处**无证人**；`$B043` 实战 0 次；k17 的 adv 读流只有网格证人；`$B147` 是否真死（未触及）。
* **确定性**＝同一工具跑三次（入库版本＋`--out` 指 `/tmp` 两次）golden **与闸门文本**均 `cmp`
  逐字节相同（本批闸门文本不含输出路径与耗时，与 P5c13 那批差首末行不同）；golden 无时间戳
  无绝对路径（`grep -c '/home/ft'` = 0）；跨通道输入是已入库文件 ⇒ 本批**不依赖 `/tmp` 中间产物**。
* **入库**：`tools/nestgrid.js`／`tapes/dd2_nest_grid_v1.jsonl`＋同名 `.gate.txt`／
  `evidence/p5c14_{nest_grid.md,gate.txt,checksums.txt,producer_fix1..34.py}` ＋
  `specs/gamediff/README.md` 第十二节 ＋ Rust 侧 `src/nest.rs`／`src/nest_grid.rs`／`src/lib.rs`／
  `tests/nest_grid.rs`。**未跟踪遗留文件仍不 stage**（`evidence/__pycache__/`、
  `evidence/p5b37_smoke_v2_tool.txt`）——要入库单独一笔，别混进 DD2 批次。
* **边界照旧**：**`R-MOVE-2` 仍未命名**、`R-MOVE-3` 未启动、`Game::tick()` 未接线、机器级通道
  不命名 `R-*`；JS 管归属配对／Rust 只管已证机器级语义，**互不背书**——本通道干净复算不能作为
  「Rust 已能复现行走或滑行」的证据；调度／扫描门／派发／参数生命周期／数值五层分开。
  **sabotage 由另一 agent 开发：本批零改动零 stage**（暂存 sabotage 计数 0）。
* **push 实况（诚实记录）**：本地 `main` 在开工时已落后 `origin/main` 三笔（P21/P22 与
  Swashbuckler 那笔），而工作区里有**另一 agent 的 sabotage 在制品**（六个文件的内容与上游不同），
  因此**不能** `stash`/`rebase`/`merge`（任何一样都会改写他的现场）。本批做法＝在**临时 worktree**
  里把 `e6b76c9`＋本笔 cherry-pick 到 `origin/main` 上再 push，**不动共享工作区的任何文件**。
  ⇒ 本地 `main` 仍停在「落后＋本批两笔」，将来工作区干净时 `git pull --rebase` 会按 patch-id
  自动丢弃重复的两笔；谁在这之前从本工作区 `git push` 会撞 non-fast-forward，属预期，
  先 `pull --rebase`（工作区干净时）再推。
* **下一批候选**（推荐序；批次性质按上面第二条写明）：① **算术/比较族 `[1,2,3,4]`**
  （`$041E,x`/`$03E7,x`/`$0363,x`/`$4A,x`＝别的实体数组，需与 P5c5 六条写入面闭合对接才好命名）；
  ② **外呼族 `[9,10,11]`**（`jsr $BDFB`/`$C006` 跨出家族窗 ⇒ 先定窗口与"外呼返回"口径）；
  ③ **`$E0 bit4` 的手柄来源**（连续几轮推荐未做；与「它是快慢道翻转充要输入」两条结论**不得合并**）；
  ④ **装载段／扫描环调用者归属＋bank7 逻辑 tick 上游**（调度层）；⑤ 换观测带补
  `ih`/`sub`/`chain`/`int` 四类无证人点与 `$B043` 现场、`k14`/`k16` 现场、`$43,x` 回绕正反样本；
  ⑥ **`$B147` 到底是不是真死**。**一次只落地一条有证据的规则。**

* **★用户常令（12-11，本批之后追加）＝「patch 请及时提交」**：这条任务线今后**每落地一件可独立
  验证的产物就单独提交一笔**（工具／golden／证据文档／Rust 模块各自成笔，或至少一天一笔），
  不再攒到整批收尾才一次提交；提交后立刻 push 并 `ls-remote` 核对。P5c14 就是反面样本——
  工具与 golden 在 12:57 已 GATE PASS，直到 13:2x 才落笔，中间那段产物只存在于工作区。
  若因工作区里有别的 agent 的在制品而**不能** `rebase`/`merge`/`stash`，走本批的临时 worktree
  cherry-pick 路径，**不要**因为"推不出去"就不提交。

## P5c15（2026-12-11）· 属性向量表**算术/比较族** k1/k2/k3/k4 的机器级分层差分＝第十三通道 `dd2-arith-grid/v1`
批次性质＝**机器级差分批次**（不是取证批次）：不命名 `R-*`、`Game::tick()` 不接线、领域 crate 零改动。
入库笔次（远端已核对逐字节相同）＝第一段 arithshape `cc1f3a0`／第二段网格 `27911ff`／第三段 add4 `b42913d`／
fix29 `0d6499d`／第五段 add6 `04a0483`／第六段 add7+fix30+fix31 `5daffcf`／第七段 add8+fix32..36 `f6550a6`／
第八段 add9+fix37+fix38 `2a0cc5c`。★本地 main 与远端不是同一条线（另一 agent 在 sabotage 上有在制品 ⇒
不许 stash/rebase/merge）：一律走 `worktree add --detach origin/main` → `cherry-pick` → `push HEAD:main` →
`ls-remote` ＋远端 blob `sha256sum` 核对；因此本地 main 长期"ahead 11／behind 27"属预期，工作区干净时再
`pull --rebase` 按 patch-id 自动丢弃重复笔。

### 1. 通道口径与读数（以工具自计为准，别抄注释）
- 成员＝判别式（体内无 jsr ∧ 存在对 `$03E7`|`$041E` 的绝对变址引用）在 18 项表上唯一选出 `[1,2,3,4]`；
  k1 `$AE9E`／k2 `$AEC0`／k3 `$AEDA`／k4 `$AF2B`；k0 `$AE9D` 是全表唯一含 rts 的体；家族窗 `$AE66–$B14B`；
  出口＝PC 到 `$B139`（adv＝此刻 A），步数预算 140。
- **19 条闸门全 PASS，points=14188 判定=14176 观察=12 fails=0**；探针 12/3/10/12＝37 根；层 117。
  golden `tapes/dd2_arith_grid_v1.jsonl`（7.6MB，`cb037c67…`）＋ `…​.gate.txt`；工具哈希 `327624d4…`
  （清单第 19 行＝提交时状态）；同参数两跑 golden 与闸门文本逐字节相同。
- 三份实现互不复用：① 参照机 `boards/dd2/machine.js` ② 受限指令级模型 `execModel` ③ 闭式律 `lawRoute`；
  G2 判 ①⟺②（82 列逐字符），G3..G8 判 ①⟺③，G18 用 `one()` 里**同一份** `lawChecks` 量九种故意的错法。
- 编码定宽（由 `codeOf` 末行宽度自检钉住，不等于就抛）：`inp` 72／码 82；空存写槽填充必须是 **6 字符**
  `"ffffff"`（4hex 址＋2hex 值），face 的空槽才是 4hex（只放址）。

### 2. 本通道证到了什么（只列将来会被引用的那几条）
- **adv 三种来源在同一族内并存**：k1＝流第 1 字节（数据）／k2 `#$02`／k3 `#$06`／k4 `#$08`，adv 站全部
  紧邻 `jmp $B139`；写面只有三处（k1/k2 钳零减 `$041E,x`，k3/k4 `sta $43,x`）；k3 与 k4 的 `cmp #imm`
  序列逐条相同 ⇒ 成员集合 `{4C,44,18,0D} ∪ 带 [3,6)`（左闭右开，两侧各被 G18 钉一次）。
- 勘误核证：`$0363,x` 在全家族窗作数据操作数 **0 处**（P5c13 那条引用面写法在此否证），真用是 `$0063,x` 4 处。
- 两套变址口径分开钉：零页变址回绕（`$4a,x $43,x $bf,x`）／绝对变址不回绕（`$041E,x $03E7,x $0063,x`）；
  G14 是机器侧 `cpu.ea()` 记账逐条比正解与两种错解（191,547 次，越形状 0、正解失配 0），G18 是律侧错法。
  ★G14 的 `over` 单位是**执行次数**，ctx 侧 `WIT.zpwrap/abswide` 单位是**点**，不是同一个量。
- G11 无关性矩阵的口径必须是**决策码**种数而不是 82 列全码：全码会把"只搬透传列"的死值判成活值
  （M41@k3 全码 64 种／决策码 1 种），差 34 格。
- G16 跨通道：静态读的 `$AE79` 表项值集合 ⟺ 已入库 advtail live tape 的两个独立读数
  （`obs.head` 读流首字节／`obs.disp`＝jmpi 后 `cpu.pc`）：`ENT[head&$7F]===$disp` 不符 0、落点 11/18、
  表外落点 1275 次充当反空转证人；**k1 零次只判"观测带覆盖不足"，不判"k1 不执行"**。
- G17 status 位分类（逐(探针×位) 222 行，四档预测 pass/const/local/fed ⟺ 三分类 pass/const/dep 双向）：
  **C 只在没有 cmp 的负腿（neg／alias11）上透传**（旧 PASSTHRU_DECL 按成员登记把 C 列进 k3/k4 是错的，
  cmp 在参照机写 N/Z/C）；`dep` 档零证人＝结构不可达而非漏扫，依据是机器数：本带执行 adc/sbc 1728 次、
  入口标志位喂进去 0 次、相邻核（adc/sbc 前一条 ∈{clc,sec}）不成立 0 次；两个不可观测位点名＝
  bit5 入口恒 1、bit3=D 由 G12 在入口拒判。

### 3. 本批最该带走的是四条**缺陷形状**（都已入库为可跑的守卫，不只是文档）
1. **算完没接线／假开关**（fix24 空操作驱动 → fix32 G17 没写 `gate()` → add9 之前的 `--out` 假开关＋
   `LAYER_POINTS` 从不落盘）：工具全绿而证据没出仓，读者只能信我的汇总读数。守卫＝判决行数必须＝探针×位、
   机器必须真跑过、零证人的档必须登记、闸门失败置 `process.exitCode=1`。
2. **声明与产出不撞上**（fix37）：`CODE_W=82` 有偏移累加自检，却从没核过 `codeOf` **实际产出**的串长 ⇒
   填充抄短后 14,188 点安静地给出 76/78/80 短码，`COL_AT` 的差异列名从第一个缺失槽往后全部错位——
   判据仍对但**诊断会说谎**。发现方式＝解析自己刚写出的 golden 逐行核宽度（这条做法值得固化）。
3. **falsy 判缺席**（第七段）：判"下标不在表里"不能写 `!ENT[k]`——k0 下标 0 且实战跑了 644 次，会被读成
   "没跑过"；缺席一律显式比下标＋用集合恒等声明（换带出现即红，不是永久豁免）。
4. **注释里写死的数字**（fix38）：三处"28 个操作码"与两个不同的量都不符（静态用到 29／模型实现 30）。
   改法是把数量从注释里拿掉、只留读数出处（G0 注记＋golden `head.coverDomain`）。
另：生产者脚本的**自检本身**三次绊自己（fix36 把注释里提到的关键字当违规／fix37 把 face 行合法的 4hex
填充当违规／fix38 把短语当违规）——判据要盯形状与数字、必须区分代码行与注释行。`node --check` 语法门
（fix34 起内嵌）已两次当场拦下注入代码的括号/加号错。

### 4. 边界与下一步
- 本通道只回答"给定现场机器怎么算怎么写"，**不**回答"哪些现场真能出现"（可达性属取证带）；
  推进尾 `$B139` 之后、别的表项之体、派发头 `$AE66` 的语义都不在本通道。
- 已登记的下一批候选＝① io-mirror 8 个观察点按 `&$7ff` 精确建模消掉观察域（G13 已把成因拆成
  mirror 8／reg 4）；② G14 两条无证人腿 `3@af0b`／`4@af5c`（成员腿 `sta $43,x` 本带 X≤$81 从不越页，
  同站另一条腿 over=1 ⇒ 是本带没覆盖不是几何不可能）换观测带补证人；③ `WRIT_NOLASTWIT`／`G11_FULLMIS`
  这类"只登记不判据"的清单别被当成结论引用。
- 纪律原样生效：**先证明规则再让 Rust 拥有规则；已有正确结论不许替未解决问题背书；登记≠判据**；
  参照机 `mos6502.js:122` 二进制 sbc 的 V 式未取反＝该 SPEC 既有 quirk，按参照机钉死不"顺手修正"。

### 4b. 第九段＋fix39 之后（2026-12-11 本会话，已 push）
入库：本地 `683d49f`→远端 `0347e01`（add10＋add10b＋add10d）；本地 `0766ae4`→远端 `5fb1b62`（fix39）。
- **io-mirror 已从观察域搬进判定域**（上面候选 ① 做掉了）：参照机 `memory.js` read():67／write():102
  对 `addr<$2000` 一律 `mem[addr&$7ff]`，且这个分支**排在 io 派发之前** ⇒ `$0800/$0a00` 是 RAM 镜像。
  读路径全套 6 处一起改（rdKind／readAbs／律 rdRam／模型 rdAbs／**plan 把流字节种到镜像目标**／
  **shadowPlant 把扰动打在镜像目标**）——后两处最容易漏，漏了就是"改了口径却没换证人"（判了不说明
  镜像寻址对）或自己造出 G9 的假违例。写路径**不设镜像**，且这句话现在有机器证人：G13 的 `WSTORE`
  记逐站存写址最大值，本带实测 `$051d < $0800`。
- G13 重写＝三条会红的判据：观察域不许再有 `$0800–$1FFF` 的点；镜像证人 8 条（成员 4 × P2AV 落
  镜像带高字节 2）逐 (成员,P) 集合恒等、逐 P 分布 `{"0800":4,"0a00":4}`、**clob 必须全 0**（撞了格
  不配当证人）；剩下的观察必须全是 io-reg。剩下的 4 点（k1..k4 各一个 `$4000`）是**口径边界**不是
  没查：`$4000∈[$2000,$4017]` → `_dispatchLoad`→`_regLoad`＝读 PPU 数据寄存器，本通道 82 列不含 PPU。
- ★**一条差点进证据的假说法**：我原写"$0800 读还会顺带 `_syncPpu`（memory.js:86）"——错，:86 在
  else 分支里（addr≥$2000 才走到），镜像分支在它之前就返回。勘正另立生产者（add10d）并重放 add10
  断言工具哈希不变 ⇒ "注释改了、产物没变"由哈希证明。（add10 不幂等：锚点是改前形状，重放须先回入库态。）
- **fix39（新的缺陷形状，带走）**：`points++` 只在判定点上执行，而汇总行写 `判定=points-obsOnly`
  ⇒ 观察被减两遍，且**第八段的 points=14188 判定=14176 真值应是 14200/14188**。发现方式仍是"解析
  自己刚写出的 golden"：点行 14,200 条与 points/obs 的加法不闭合。修法＝points 定义为全部记录数＋
  汇总行多印 `点行=`＋硬自检 `points===LAYER_POINTS.length`；反向验证＝撤掉新增的 `points++` 立刻抛
  出修前那个读数。**"两个计数路径没人对过"这一族从此有守卫。**
- 现基线：19 条闸门全 PASS，`points=14200 判定=14196 观察=4 点行=14200 fails=0`，探针 37（12/3/10/12），
  层 117；工具哈希 `537df41b…`；golden `tapes/dd2_arith_grid_v1.jsonl`＝`23202369…`（14,202 行），
  闸门文本 `c55615ca…`，`evidence/p5c15_gate.txt`＝`9e750efc…`（`tail -n +4` 必须 cmp 相同）。
- 下一批候选更新＝① G14 两条无证人腿 `3@af0b`／`4@af5c` 换带补证人（本会话进行中）；
  ② `WRIT_NOLASTWIT`／`G11_FULLMIS` 这类"只登记不判据"清单的处置；③ 根目录 HANDOFF.md 已 642KB，
  远超约定的 ≤8K token，**是否压缩由用户定**，别自作主张重写既有段。

### P5c15 第十段（2026-12-11 追加，本段＝本地 `b48c67f` → 远端 `b122f73`）

- **本段的验收不是"登记删掉了"，而是"登记先被机器判成过时、然后才删"**。G14 的站点级判据＝区分
  证人>0，无证人必须显式登记且用集合恒等。add11 造出交叉层 S43X（k3/k4 各 6 点）后 G14 按设计红
  2 条（`3@af0b`／`4@af5c` "无证人声明已过时：现在区分证人 6 条"）——**红就是证人到场的证明**；
  add11b 才撤登记。撤销后闸门文本改由机器打印"当前登记 {}，其中命中站点 0 条"＝明写声明侧两条
  判据当前零证人，不许把还写着的代码当成已验证守卫；一直生效的只有 `if(!decl&&g.dist===0)`。
- 构造算术：X 由 `$aeda ldx $11` 装载 ⇒ 只能改 `$11`；越页 ⇔ `$43+X≥$100` ⇔ X≥`$BD`；回绕落点
  `t1＝X−$BD`、bit7 门读的 `$4a,X` 落点 `t2＝X−$B6`，`t2−t1＝7` 与 X 无关 ⇒ 把流块本体摆在
  `P＝t1` 且把 `$29:$2A` 也设成 `P`（自指摆位），`sb[0]` 充当成员判定读的 `RAM[$43,X]`、`sb[7]`
  充当 bit7 门读的 `RAM[$4a,X]`。**诚实边界**：本层没有同格的非越页对照组（非越页一侧落点不受 ctx
  控制，摆不出成员值），对照来自同形另一站 `$aee4/$af35` 与既有非越页点。
- ★**勘正一句抄错的因果**（形状＝把"同形"读成"同站"）：旧登记写"同一站的另一条腿 over=1"，
  逐字节反汇编显示 `$af0b` 只能从成员判定到达、没有第二条腿；那个 over=1 属于**另一个站** `$aee4`
  （`$aedc lda $4a,X` 的 bpl 不落穿即 bit7=1 那条路上的同形 `sta $43,X`）。
- ★补了一份**从来没存在过的证据件**：add11 的 docstring 引用 `evidence/p5c15_add11.txt`，而它
  从未存在（比数字错更危险：下一批会以为静态一半已证过）。add11c 用 `tools/disph.js`（与执行语义
  共用 `core/cpu/mos6502.js` 那张 SPEC 表）反汇编＋逐条断言 35 个 (址,助记符,操作数)，不过不写盘。
- ★**清单自己写过一句假话**：第九段注记"语法门不过就不写盘"没有实现支撑——实测 add9 126/127、
  add10 109/110、add10b 175/179、fix39 50/52 全是 `write_bytes` 在前、`node --check` 在后；四次
  语法错都真的先写了盘，只是随后靠 `git checkout` 复原所以没人发现（＝"文档里的守卫"版的没接线）。
  本段起 add11b 先落 `tools/.syntax_gate_tmp.js` 过门，过门后才写正式文件并核对两边哈希。
- 现基线：19 条闸门全 PASS，`points=14212 判定=14208 观察=4 点行=14212 fails=0`，探针 37，层 119；
  工具 `816bd6a7…`，golden `2004ff66…`（14,214 行），闸门文本 `08b2e695…`，`evidence/p5c15_gate.txt`
  ＝`cef6670b…`。add11b 相对 add11 只改注释与文案 ⇒ 14,212 条点行逐字节未变（cmp 证明）。
  清单自审 61 条逐行核哈希，失配 0。
- 下一批候选不变＝① `WRIT_NOLASTWIT`／`G11_FULLMIS`／S43X `null` 这类"只登记不判据"清单的处置；
  ② 其余生产者是否统一改成"先过门再写盘"（历史件哈希已入库，**不改**，只对新件生效）；
  ③ HANDOFF.md 642KB 是否压缩仍由用户定。

### P5c15 第十一段（2026-12-11 追加，本段＝本地 `c772e91`→远端 `6025e98a` 的 add12 ＋ 本地 `d406a8b`→远端 `fa85083` 的 add12b）

- **本段的主题＝"守卫为真不代表结论为真"，以及它的孪生形状"判据拴在最方便的那个点上"**。两件事都
  是第九段自己埋的：
  - add12 勘正那句假源码说法——第九段写"$4000 经 `_dispatchLoad`→`_regLoad` **读 PPU 数据寄存器**，
    值由 PPU 现场决定"。它当年**有源码依据**、而且 G13 那条旧守卫（只核 `_dispatchLoad` 里存在
    `return this._regLoad(addr)`）**真的过了**。真相：`_regLoad` 的 PPU 分支条件是 `addr<0x4000`、
    整个函数没有 `case 0x4000`，$4000 落到 `default: return this.dataBus;`（APU 寄存器只写）⇒ 读回的是
    **CPU 数据总线锁存**；真正的 PPU 数据寄存器是 **$2007**（本通道读到 0 次）；读 $4000 连 `_syncPpu`
    都不触发——`read()` 的守卫 `addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)` 把 $4000..$4016
    整段排除。同一句话在**三个产物**里都错过（G13 注记／闸门文本／golden 的 `head.notJudged`）⇒ 三处一起改。
  - add12b 收紧适用域——记账一装上就露出：真正读过的 io 址是**五个**（$4000/$4001/$4002/$4003/$4005）
    共八次，而判据只压 `$4000` 一个址 ⇒ 八次里只核过一次，其余七次没人管。适用域＝`_regLoad` 落到
    `default` 的那一段 **$4000..$4014**；$4015 有自己的 case、$4016/$4017 是手柄位（$4017 还触发
    `_syncPpu`）、$2000..$3FFF 走 PPU 分支 ⇒ 三组都不并入。
- ★**对照组从此不许由生产者 docstring 转述**：新增 `tools/io_latch_probe.js`（每个址、每个摆位各一台
  新机器；锁存摆 $5a/$37 两个取值；断言不过退出码 1）＋读数入库 `evidence/p5c15_add12_probe.txt`。
  探针当场绊倒两处，都记进清单：(a) $4020 那组"读后锁存没变"**不可分辨**（透传值＝摆位本身，写回的
  就是同一个值）⇒ 那组不能拿"锁存未改"当证人，分辨只靠 `_syncPpu`；(b) 第一版写成"同一台机器、同一
  初始锁存"——共享机器时 $4016/$4017 的 strobe 与 $2007 的 PPU 内部锁存会互相污染，而**单摆位分不清
  "透传锁存"与"恒返回常数"**。新读数：$4015 的 bit5＝`dataBus&$20`（摆 $5a→$00、摆 $37→$20）⇒"读回值
  里带着锁存的一位"与"这个读不更新外部锁存"同时成立，不许并成一句。
- ★反向验证（G18 的口径，临时注入件跑完即删）：假读"假装 $4001 读回≠读前锁存"——add12b 版 G13 当场
  FAIL 且点名 `"$4001 … 4/4 次"`；**同一条注入**打到 add12 入库版 G13 仍 PASS、完全沉默 ⇒ add12b 补的
  是覆盖面不是文案。另 `IOCL.n`（锁存段读次数）与 `IOTOT`（整个 io 带读次数）本带相等（没读到 $4015
  及以上），仍**分开印**：合起来印的那句话在换带之后必然开始说谎。
- ★勘误一条本段提交说明里的抄写错：add12b 的 ④ 写成"读回值不等于读前总线锁存 **4/次**"，工具原文是
  `4/4 次`。数字仍按工具读数抄＝`$4001 读回值不等于读前总线锁存 4/4 次＝open bus 说法与机器不符`。
- 生产者两条新槛（自绊后补的，别再拆）：`EXPECT_BEFORE`（改前哈希必须等于上一件入库态，生产者不幂等）；
  适用域两种记法各设槛（判据里 `0x4014`≥2、文案与 head 里 `$4000..$4014`≥2）——只数一种会把"文案写了、
  判据没改"放过去。第九段那句"语法门不过就不写盘"从本段起**有实现**（先落 `tools/.syntax_gate_tmp.js`
  过 `node --check`，过门后写正式件并核对两边哈希）。
- 现基线：19 条闸门全 PASS，`points=14212 判定=14208 观察=4 点行=14212 fails=0`，探针 37，层 119；
  工具 `a91bf7ac…`，golden `6572efe9…`（14,214 行），闸门文本 `437647bd…`，`evidence/p5c15_gate.txt`
  ＝`61a9ad5c…`；两件的生产者 `4a25b662…`（add12）／`f2b39684…`（add12b），探针 `401dbd7f…`、其读数
  `ee80bd1d…`。清单自审 65 条逐行核哈希失配 0。add12/add12b 各自都验过：14,212 条 `t="p"` 点行与
  已入库 golden 逐字节 cmp 相同（记账挂钩不许有侧效）。
- 下一批候选更新＝① `fails=` 这一列**只是 G2 的点级失配**，闸门红了它照样印 `fails=0`（退出码才是
  权威）——汇总行要不要改成同时印"闸门 N/M PASS"并把列名改成 `点失配=`，属口径澄清；② 观察域清空
  那条大活（那 4 点要判，得把"上一条总线事务的值"同时喂进实现②与实现③，82 列现在没这一列）；
  ③ `WRIT_NOLASTWIT`／`G11_FULLMIS`／S43X `null` 这类"只登记不判据"清单的处置（已核实它们多数是
  派生读数，只有 `CARRIED` 是手写声明且已有判据 ⇒ 别当"手写清单"去改）；④ HANDOFF.md 已 649KB，
  是否压缩仍由用户定。

### 第十一段·续笔（add13／add14／add15；本段共五件，两件在上一次笔里）

- 入库映射（本地→远端）：add13 `5e2aea8`→`4515dd54`；add14 `8f4ff8a`→`3b9b91db`；add15
  `79d8e62`→`e6113fa`。远端在 add14 与 add15 之间夹了另一 agent 的 Sabotage 提交 `866b791`——
  push 仍走"fresh fetch＋detached worktree＋cherry-pick＋push HEAD:main"，历史线性，五件远端
  blob 全部与本地逐字节核过。**本段没有对 sabotage 做任何 stage／stash／rebase**。
- add13＝**一个列名挂着两个量，其中一个还是空的**：末行那个 `fails=` 从来只是 G2 的点级失配，
  闸门红了它照样印 0（add12b 反向验证那一次现场看见的：`FAIL G13` 已印、退出码也是 1，末行仍
  `fails=0`）。改列名 `点失配=`＋补 `闸门=P/T PASS`（由 G 现算，不是把条数再抄一遍）＋登记表
  id 唯一自检（id 重复＝一条 FAIL 会被同名的另一条盖掉）。注记里写死的"闸门 19 条／37 根探针"
  换成指向正文的指针。**golden 逐字节未变**。
- add14＝**锁存为真不代表血缘为真**（第九段"守卫为真不代表结论为真"的孪生形状）：G13 的 io 现场
  判据一直比"读回值＝机器自己的 dataBus"＝拿被检对象自己的状态当依据 ⇒ 新闸门
  G19-io-openbus-lineage 换独立口径（挂钩按事务流复算"上一条总线事务的值"）。★本件最重要的一处
  形状修正＝挂钩的早退分支原先 `return origRead.call(...)` 根本不记账，而非 io 段读（取指／零页／
  镜像）恰恰是绝大多数"上一条事务"；值要取**调用之后**的 dataBus（memory.js 的 $4015 分支不写回
  外部锁存）。读数：复算＝读回 8/8，归属 {k1:2,k2:1,k3:2,k4:3}，分布只有一项＝读 $002A 得 $40
  ⇒ 那 4 点读回的字节是**流指针 $29:$2A 的高字节**，不是外设驱动的值（这句在注记里由分布现算，
  分布一变即不再印＝读数不写死）。★对照组从"生产者转述"升级成入库件 `tools/openbus_lineage_falsify.js`
  ＋读数 `evidence/p5c15_add14_falsify.txt`；核心证人＝offByOne 行（只把复算 +1 ⇒ G13 全绿而 G19 红）。
  被自己的对照组绊倒两次并如实登记：注释把 noEarlyReturnAccount 说成判据④的证人（实测红的是①），
  以及 kind=none 的哨兵地址 $0000 被④当成"带外事务"蒙过去 ⇒ ④ 先跳过 none。
- add15＝把上一段那句"判那 4 点要把这条历史同时喂进实现②与实现③"**量了一遍**，缺口其实是两半：
  ② 受限模型能算（`execModel` 加最小总线锁存 lastTx，次序＝取指最后操作数字节→指针低格→高格→
  目标读，写在 wr() 之后；栅栏处交出"上一条事务"，机器在同一次运行的**首次 io 读**上 4/4 同意）；
  ③ 闭式律不能算（lawRoute 不走指令流＝没有总线历史这个输入，82 列也没这一列）；★先前被那句话
  盖住的第三件事＝**栅栏之后②自己也停住**（判定域一致性由 `LAWBAD.domain` 与 one() 那句 throw 守着，
  本批一字未动），所以一次运行有几次 io 读它只交出第一次的预测（本带 4 点 8 次实读，②只覆盖 4 次）。
  新闸门 G20-io-lineage-model-side 三条判据＝每点都有实读且合计＝G19 段内次数（闭合 8==8）／预测全部
  命中且每点都有预测／绑定表行数＝IO_CASES＝OBS_WHY.io 且每行都是 law 与 model 同时 IOFENCE。
  反向验证扩到 baseline＋七种错法，判据改成**每行只许红它自己那一个闸门，其余照旧 PASS**（串味不算
  证人）：五行只红 G19，modelLatchLow／runIoNoReset 只红 G20。
- 本段新沉淀的纪律（都已变成自检或入库件的形状，别再退回口头）：① **注记不许跑在判据前面**——
  add15 的 PASS2 抓到"闭合判据只在注记里说了、代码里没实现"；② 反向验证件每一行必须"只红自己那一个
  闸门"，否则整条通道一起崩也会被当成证人；③ 注释里的机制说法必须有测量支撑（add14 两处）；
  ④ 单一性结论由分布现算（`LN_SOLO` 那种条件化写法），写死一次换带就变假话；⑤ 生产者的 OLD/NEW 块
  凡是锚点里带 JS 反斜杠转义，一律 raw 三引号（本段没有再踩）。
- 现基线（＝add15 入库态，接活前先核这三个哈希）：`node tools/arithgrid.js` 约 5s → 21 条全 PASS，
  末行 `points=14212 判定=14208 观察=4 点行=14212 点失配=0 闸门=21/21 PASS`；工具 `5a579920…`、
  golden `167e2f93…`（14,214 行）、闸门文本 `cb13bd9f…`、`evidence/p5c15_gate.txt`＝`259538ce…`、
  反向验证件 `aab7cd88…` 与其读数 `5b07ff29…`；生产者 add13 `f87d26c2…`／add14 `82cdda70…`／
  add15 `b3c78bc7…`。清单自审 70 条失配 0；点行基准 `/tmp/pl_old.txt`（14,212 行）三批都 cmp 相同，
  换机后从"add13 之前那版 golden"重建。反向验证件跑一次约 40s（八行各起一台机器），临时件落 tools/
  而产物落 os.tmpdir()，不碰 tapes/。
- 下一批候选：① 把②那半真正接上——要么让 `execModel` 在 io 栅栏后继续走下去、要么把"②只到栅栏"
  明写成通道边界；**两者都要先动 `LAWBAD.domain` 这条判定域一致性不变量＝通道语义变更，得单独一批
  说清代价再动**；② `HANDOFF.md` 已 ~655KB，是否压缩仍由用户定；③ 上一段列的"只登记不判据"清单
  已核实多数是派生读数，无需再动。

### 第十二段（add16／add16b／add17；本段全部零改动通道）

- 入库映射（本地→远端）：add16 `04cd64a`→`a3db1124`；add16b `d7e5f77`→`232b36f7`；
  add17 `50cdb80`→`2d158b47`；上一段续笔 `b9a8789`→`168e5824`。远端在本段中间夹了对方多笔
  Sabotage 提交（`88df22bf`、`866966a4`…），push 仍走"fresh fetch＋detached worktree＋cherry-pick
  ＋push HEAD:main"，历史线性，每件都逐字节核过远端 blob。**本段没有对 sabotage 做 stage／stash／rebase。**
- ★push 竞争现场（下次别再现场想）：对方在我 fetch 之后又推了一笔，push 被拒 `fetch first`。
  正确做法是**整个"fetch→新 worktree→cherry-pick→push"重来一趟**（不是 rebase、不是 pull），
  实测第二趟即成功；循环里记得 `git worktree remove --force` 上一趟失败的目录。
- add16＝**"把②接上"的代价先量出来再决定**（`tools/io_fence_beyond_probe.js`，读数
  `evidence/p5c15_add16_probe.txt`）：复制工具→临时副本改五处（模型 io 栅栏改成"按上一条事务驱动值
  返回并续跑"／续跑失败照记不崩／在 `md=null` **之前**摘出口现场）→跑三遍（baseline／beyond／
  control＝读数写 0）。三条读数：① 接上②技术上够——beyond 那遍模型把机器 8 次 io 读**整条**复算
  （址＋值逐次全对）且 4/4 跑到出口、出口现场十列与机器全同；② 代价可以精确写——闸门红集合
  0/21→2/21，新增红的正是预言那两条（G2 的"能不能算不一致 4 点"＋G20 的"不是同时 IOFENCE"）；
  ③ 光接②**不产生判定点**——points/判定/观察 一字未动（14212/14208/4），因为一条判定要两份实现
  同时给出口码，而③没有总线历史输入。旁证：读数写 0 之后**后续 io 址自己变了**（k3→$4003、k4→$4005）
  ＝io 读数会反过来决定后面读到哪个 io 址。
- add16b＝add16 注记里"零改动直证"手抄错了一位（golden 167e2a63 ↔ 权威行 167e2f93）⇒ 注记**不再复抄
  哈希**，改成指向清单权威行（add13 同形修法）。已推送的 `a3db1124` 消息里带着同一笔误（我 cherry-pick
  取的是 amend **之前**的对象）：教训＝**改消息之前别 push**，push 用 `git rev-parse HEAD` 现取 sha；
  两份 tree／四个 blob 已核过相同，故只原地更正记录，不改写已推送历史。
- add17＝**本带根本鉴别不了"io 读回值是哪条规则给的"**（`tools/openbus_rule_discriminate.js`，读数
  `evidence/p5c15_add17_probe.txt`）：本带 8 次 io 读全在 $4000..$4005 且读回值全是 $40，而 $40
  正好是这些地址自己的高字节 ⇒ latchPrev（G19 口径）／dataBusPre（G13 口径）／addrHi 三条候选
  **各自 8/8、彼此零差异**；把 addrHi 的实现整个换成 prev.value 再跑，预测序列一动不动＝本带从没
  检验过这个来源。负对照 zero/pull 0/8、aReg 0/8、addrLo 0/8、prevWr 1/8，有区分力的规则对 25 对，
  正对照 oracle 8/8。★这不推翻 add14（那条证的是两条通道实现不同），它证的是"本带这两个量取值相同"
  ⇒ "G19 8/8"不能读成"上一条事务值这条规则被独立验证过"。
- ★新登记的缺陷形状：**反向验证件自己也能造假证人**——add17 的来源敏感性自检第一版写成
  `(prev.value>>8)&0xff`，一个字节右移 8 位恒为 0，是退化表达式，不但测不出"换来源读数动不动"，还会
  反过来印出"本带确实检验过来源"这种反向结论。自检表达式必须核"它真的依赖那个来源"。
- 现基线（＝add15 入库态，本段三件都没动通道）：`node tools/arithgrid.js` 约 5s → 21 条全 PASS，
  末行 `points=14212 判定=14208 观察=4 点行=14212 点失配=0 闸门=21/21 PASS`；工具 `5a579920…`、
  golden `167e2f93…`、闸门文本 `cb13bd9f…`、`evidence/p5c15_gate.txt`＝`259538ce…`；清单 77 条权威
  哈希行，生产者自审与独立复算双双失配 0。点行基准 `/tmp/pl_old.txt`（14,212 行）本段仍 cmp 相同。
- **下一批（优先级最高）**：给 add17 那条规则**找分离带**——在更大的观测带里找满足"io 读的
  (P_lo+Y) 跨页"或"P 高字节≠io 址高字节"的样本（这种样本里 latchPrev 与 addrHi 必然分手）。
  找到⇒规则可以被鉴别，通道语义变更（判定加第二级／③长出总线历史）才谈得上；整盘 tape 都找不到⇒
  这条规则在本程序里没有对手，正确处置是把"②只到栅栏"明写成通道边界，而不是硬挑一条规则。
  ★顺序纪律不变：先证明规则，再让 Rust 拥有规则；`Game::tick()` 不接线，领域 crate 零改动。

## P5c15 第十二段续笔（本段三笔入库＝本地 f815f2d→远端 6e3c2a7b 的 add18；上一段末行所述"下一批"已由本笔做完）

- 主题＝**上一段那句"给 add17 的规则找分离带"做完了，答案是：自然回放里永远分不开，而且原因量出来了。**
  本笔＝`tools/io_band_survey.js`（长带 io 读数普查，12,000 帧两盘）＋两份读数件＋生产者，通道一字未动。
- 入库映射：本地 `f815f2d` → 远端 `6e3c2a7b`（五件远端 blob 哈希与本地逐件 SAME：工具 `b87833a0`／
  长带读数 `c2926d93`／短带反向验证件 `5eb399e7`／生产者 `2f427486`／清单 `7b90fb6f`）。
- ★读数一·规则作为**无条件命题**被否证：两盘 io 读 182,643／207,633 次，唯一址只有四个
  （$2002 $4016 $4017 $2007）；"读回值＝上一条总线事务的值"反例 75,483 条（41.3%）／77,322 条（37.2%），
  全落在 $2002（PPU 状态 66,775/67,549）、$2007（PPU 数据 1,829/1,846）与 $4016 的 $41×6,879（手柄位）。
- ★读数二·**分离带在自然回放里不存在**：prev 与 addrHi 分手 0 条（0/182,643、0/207,633），且机理是实测
  ＝"紧邻前一笔正是 pc−1 处那次取指、取回的又正是本址高字节"占 100.0%。⇒ 两派同预测是**绝对寻址 io 读
  的结构后果**，换观测带撞不出来。上一段预注册的处置现在生效：**"②只到 io 栅栏"应当明写成通道边界**，
  而不是硬挑一条规则；要审判庭必须换寻址方式或换事务次序（见下一批）。
- ★读数三·"多盘"从文件名变成机器判据：两盘输入首差帧 2604、io 事件流不同 8,750/12,000 帧、advL4 的
  12 根 poke 全落带内。两盘前 2604 帧输入逐字节相同 ⇒ 短带"两盘读数一模一样"是输入相同不是巧合，
  所以"输入首差帧必须在带内＋io 事件流必须不同"写成断言，30 帧短带直接 FAIL（件已入库当反向验证）。
- ★本段新登记的缺陷形状（四条，前两条要当通例用）：① **自测带没覆盖被声称的那条路径**——磁带 poke 被
  写进不存在的 `m.cpu.mem`，而 advL4 第一根 poke 在第 6334 帧，30/600 帧自测一路绿，正式帧数才崩；
  崩完两遍输出都是**空文件**，`cmp` 照样报"逐字节相同" ⇒ cmp 之前先核输出非空。
  ② **退化预测器会反过来造证人**（add17 那条 `(prev.value>>8)&0xff` 恒 0 的孪生）：规则预测器查表时
  addrHi/addrLo 落进只含 zero/pull 的常数表，取到 `undefined` ⇒ 恒不命中，印出"址高字节 吻合 0/105,485"
  "能被址高字节解释的址：（无）"这种假否证 ⇒ 修法＝六例合成行自检（让实读分别等于各来源，只有对应那条
  允许命中）＋"两两区分力计数 ⟺ 总分不吻合"逐规则互校。③ 扁平 15 项的 RULE_PAIRS 拿 RULES 下标去索引
  ⇒ 键名错位重复累加，印出"不同 46,865/12,431"这种**分母比分子小**的读数。④ 头注里"12,000 帧＝70 万个
  对象、正式帧数先撞内存"是**没测过的推断**（真崩的是 poke）⇒ 改成两点标定 66MB@1 帧→122MB@1200 帧、
  外推 0.6GB 并明写是外推；聚合版实测 rss 104MB。
- ★生产者新增一条槛（通例）：注记里引用的**每个读数**都以子串形式回产物现核（QUOTE 21 项，抄错一位即
  拒跑）——add16b 说哈希不许手抄，同一件事对数字成立。另要求反向验证件必须**恰好红在那两条断言上**、
  且不许含"本件 PASS"，否则"它红了"这句话本身没有形状。
- 现基线（本笔未动通道）：`node tools/arithgrid.js` 约 5s → 21 条全 PASS，末行
  `points=14212 判定=14208 观察=4 点行=14212 点失配=0 闸门=21/21 PASS`；工具 `5a579920…`、
  golden `167e2f93…`、闸门文本 `cb13bd9f…`、`evidence/p5c15_gate.txt`＝`259538ce…` 全部 SAME；
  清单 81 条权威哈希行，生产者自审与独立复算双双失配 0；点行基准 `/tmp/pl_old.txt` 仍 cmp 相同。
  长带读数同参数两跑 19,175 字节逐字节相同（重跑命令印在产物第一行；计时与 rss 走 stderr 不进产物）。
- **下一批（优先级最高）＝add19：造"前一笔不是那次取指"的 io 读**，三种形状分别试：⑴ 先写一个 io 口
  再读它/相邻口（写事务把值驱动上总线）；⑵ `(zp),y` 间接读——紧邻前一笔是指针高字节，令指针页
  ≠ io 址高字节，两派必然分手；⑶ 取指与读之间插一次别的总线事务（IRQ）。每种都要公开"prev 是否
  pc−1 处取指"的实测分布，并要求**分手样本数 > 0** 才算这条带有裁判资格。
  ★边界要写清：这种探针量的是**参照实现**（boards/dd2/machine.js）在这三种现场下的规则，不是真机硬件；
  通道的可验证范围本来就止于参照机，这句话不许说成"原始硬件如此"。
  ★顺序纪律不变：先证明规则，再让 Rust 拥有规则；`Game::tick()` 不接线，领域 crate 零改动，不命名 R-*。

## 第十三段续笔（add19 入库并 push；本段一笔＝本地 57a5050 → 远端 9264a9c）

★主题＝上一段预注册的"给 prev vs addrHi 造能开庭的现场"做完了，三个候选形状全部有裁决，而且
**prev 不是唯一来源**这件事第一次被逐组量出来。两件新产物：tools/io_prev_disambiguate.js（主件，
33 条断言全 PASS，328 行／34,488B 两跑逐字节相同）＋ tools/io_prev_disambiguate_negctl.js
（反向验证件，28 行／3,933B 两跑相同）。两族现场分开记账：A 族＝总线级合成事务序（按序直接调
bus.read/bus.write，不经指令流），B 族＝真 6502 指令流（程序写进 $6000 那页 SRAM，cpu.step()
逐条跑）。★两族量的都是参照实现 boards/dd2/memory.js 的 io 读回路，不是真机硬件。

三条结论（全部现算，读数字符串由生产者 QUOTE 23 项回产物现核）：
① A 族能开庭：prev≠addrHi 65/65 条；FLOAT 组（$4000..$4013 APU 写只读口）prev 中 20/20、
   addrHi 中 0/20、分手样本里 addrHi 赢 0 条＝写只读口上"读回＝总线锁存"全胜。
② prev 之外的来源被证成：PPU 写只读口 $2001/$2003/$2006 全部 18 条读回 openBus 锁存（prev 输 15）；
   DEV 组（$2002/$2004/$2007/$4015）20/24 条 prev 输；$4015 那一笔返回 $00 却没驱动总线（读前读后
   dataBus 同为 $5a）＝应答不上总线；手柄口 $4016/$4017 按位混合（高 3 位条条来自总线锁存 10/10，
   低 5 位条条来自设备 10/10）。★反向陷阱记档：PAD 组 addrHi 赢 prev 输 6/10、两条都不中 4/10——
   $40xx 的址高字节本来就是 $40，与总线锁存高 3 位天然同值，"看着像 addrHi 预测得准"。
③ 三个形状只有 ⑵ 存在：B 族分手 3/7 条全部由跨页变址那笔同页 dummy 读造成（prev 是取指的 3 条
   一条没分手，与 add18 长带 100.0% 同向）；⑴写后立即读在真指令流里造不出（io 读的紧邻前一笔是
   写事务共 0 条：写完 CPU 必然先取下一条指令，写值早被取指覆盖）；⑶IRQ 插不进（B5 里 io 读在第
   3 笔、取中断向量在第 9 笔＝中断在指令边界响应）。

★反向验证件是本批最有分量的方法件，值得当通例复用：用 `Module._load` 钩子在**子进程**里把参照实现
改坏两处（`_regLoad` 的 APU 默认分支 dataBus→openBus；`Bus.read` 的 $4015 应答改成顺手驱动总线），
再拿 `node -r <本件> <主件>` 跑主件。要求＝退出码 1＋恰好红在那三条动态断言上＋四条源码结构守卫
全部仍 PASS＋额外红 0 条。这一次它把静态守卫的无感暴露得很干净：文本没改、行为换了，守卫一声不响。
跑法：`node -r <self.js> <tool.js>`，self.js 见到自己那个 env 标记就只装钩子然后交回给 node。

★本段新登记缺陷形状（前两条当通例用）：① **格式化助手叠 $**——`"$"+$4(x)` 又叠一层，输出成
`$$4000`；这条只在 FAIL 分支里，正向输出永远走不到，所以正向两跑逐字节相同也照不出来，是**反向件
先把红行里的 $$4000 照出来的** ⇒ 新加末道"输出格式自检"：整份输出不许有 $$／undefined／NaN／
[object，且它红时必须改退出码、不许再写"本件 PASS"。② **形状类自测必须打到事务序**——opcode 记错
（0xB9 是 abs,Y 不是 abs,X）使跨页压根没发生，而装载自检、退出码、探针址读到三项全绿；同段另一处
是给 CPU 的步数不够（B5 只跑 1 步进不了中断），于是把"没发生"当成"实测不存在"⇒ 每条形状先断言
现场真的发生过（探针址读到、中断向量真取过）。③ 判读文案与断言自相矛盾（第一版写着"写后立即读
也造得出（prev 是写事务 0 条）"）⇒ 判读必须与断言同用一批现算值，不许事后手写。④ 注记里的形容词
也是读数：写过"两类现场总线锁存的低 5 位同为 $1a"，实测 $77 那个现场是 $17 ⇒ 改成逐条现算现印。

★现基线：`node tools/arithgrid.js` → 21 条全 PASS，points=14212 判定=14208 观察=4 点行=14212
点失配=0；清单 81 条 → **86 条**权威哈希行，独立复算失配 0；生产者 evidence/p5c15_producer_add19.py
第三趟必须拒（已实测）。通道哈希未动：工具 5a579920／golden 167e2f93／闸门文本 cb13bd9f。
★通道决策不变：维持"②只到 io 栅栏"，但理由更强了——参照实现在 io 带上跑的是"总线锁存／设备应答／
openBus 锁存"三选一再加手柄口按位混合，prev 与 addrHi 谁单独上位都会在一部分址上输；真要长出一级，
先长的是**来源选择**这一层，不是在 prev／addrHi 里挑一个。

★下一批（add20）候选，按优先级：① io 读回值的**来源分类账**——在自然回放长带上给每笔 io 读打来源
标签（总线锁存／设备应答／openBus 锁存／手柄口按位混合），公开各类占比与"能否只靠机器状态不重跑
机器就判定"的实测答案，直接回答"模型要过长 io 栅栏到底得长出什么"；② 判定加第二级、③ 实现③长出
总线历史仍排在它之后；④ HANDOFF 是否压缩仍由用户定。
★顺序纪律不变：先证明规则，再让 Rust 拥有规则；`Game::tick()` 不接线，领域 crate 零改动，不命名
R-*；sabotage 那条线由另一位 agent 开发，本线零改动零 stage。

## 第十四段续笔（add20 入库并 push；本段一笔＝本地 00cacd3 → 远端 c9523f4a）

★本段做完的是上一段预注册的 add20＝io 读回值的来源分类账（tools/io_source_census.js，读数
evidence/p5c15_add20_census.txt 269 行/31,228B，两跑逐字节相同，47 条断言全 PASS；反向件
tools/io_source_census_negctl.js＋evidence/p5c15_add20_negctl.txt 97 行/12,997B，两跑相同，
42 条验收全 PASS；生产者 evidence/p5c15_producer_add20.py 第三趟已实测拒）。
★现场口径：raw＝刚进 bus.read；sync＝挂 bus._regLoad 入口取窗口最后一次；_regLoad 入口次数与 io 读
次数逐盘相等（182643／183359）＝现场不漏笔。
★五条读数（细节以产物为准，这里只记口径）：① 有来源模型的组两盘全中 bot10 180797/180797、
advL4 181513/181513（raw 同分）；② 三条候选来源单独解释力 58.7%／16.2%／7.2%，无一过半＝跨栅栏要的
是分址选源，且那 41.3% 与 add18 的反例同数（两种记法互相咬上才算对上账）；③ 手柄两口同步不对称
$4016 0/56624 vs $4017 56320/56624（read() 把 $4017 单列进同步条件）；④ $2007 共 1846 笔条条＝读前
ppu.readBuffer，纳入复算只缺这一格缓冲，刷新时机未验；⑤ io 读本身改写外部总线 75483/182643、读
$2002 的 67549 笔条条改写 openBus、11889 笔清零 vblank＝io 读不是纯函数。
★缺样本 6 条（两盘各 3）：移位计数>=8/>=9 恒 0；PPUWO/OAMDATA/APUSTAT/FLOAT 四组整组 0 笔
⇒"读 io 口前必须先跑 PPU 时序同步"在自然带上无法验证（OAM 口零样本）。
★反向件这一批改成五个模式（base/st/pad/map/traj）＝本段最有价值的产出：期望红条按四类记账（状态口
复算/手柄复算/两盘独立性/其它）＝base 0、st 2、pad 3、map 5、traj 0，"其它"类一律 0 条。机理被量出来
了：主件"两盘 io 事件流必须不同"那条断言的帧签名把读回字节编进哈希（址＋值），把 _joyRead 变成常数
就把两盘差异抹平（pad/map 0/3000，基线 336 帧，st 仍 281 帧）⇒ 顺带一条新事实：本带两盘的 io 可观测
差异全部经过手柄读回值（址与次数两盘逐帧相同）。
★新通例（下次直接照做，别再踩）：
① 反向件必须带一个〔base〕同带长不破坏模式作参照，"多红几条"只相对基线说；带长一旦短于输入分岔帧
（本例输入首差帧 2604）主件自己就会红，把这种红当成"破坏扩散"是误判。
② 只改状态演化的破坏，状态跟随型仪器照不出来：必须换步进/映射类破坏，且那条"绿"要由主件自己印的桶
（本例"手柄移位计数>=8"，基线恒 0）撑住，否则是白给绿。
③ 只歪轨迹的模式不许要求两盘差异等于基线（实测 316 vs 336、首差帧 2631 vs 2604）：轨迹变→读回值变→
帧签名变；只要求"不被抹平/不打塌"。
④ 结构守卫逐条现跑（抄错源码文本会恒红）；自检不许拿自己的清单作证（"缺样本是否露脸"要在清单落纸前
取 TXT0，且只在各盘自己那一段里查）。
★现基线：`node tools/arithgrid.js` → 21 条全 PASS，points=14212 判定=14208 观察=4 点行=14212 点失配=0；
清单 **91 条**权威哈希行（86→90 由生产者第一趟追加，第二趟补自己那行＝91），独立复算失配 0。
通道哈希未动：工具 5a579920／golden 167e2f93／闸门文本 cb13bd9f／evidence/p5c15_gate.txt 259538ce。
★操作经验（本段实测）：后台 `nohup … &` 会被沙箱杀掉（进程消失、输出 0 字节）；长任务用 tty 会话起，
同一个 tty 命令里 `… & … wait` 是可行的并行方式。`node -r <path>` 的 preload 不解析相对路径，钩子件
必须给绝对路径。反向件 harness 五模式并行 53 秒跑完（串行约 4.5 分钟）。
★下一批（add21）候选，按优先级：① 把 $2007 纳入复算——先给 ppu.readBuffer 的**刷新时机**取证（自然带
1846 笔全中，但没有刷新时刻的证据就不许写成规则）；② 手柄＋状态口两组（占 io 读 99%）做成实现②的
第一批状态；③ 移位计数>=8 那一支换观测带才有样本；④ 判定加第二级／实现③长出总线历史仍排后。
★顺序纪律不变：先证明规则，再让 Rust 拥有规则；`Game::tick()` 不接线，领域 crate 零改动，不命名
R-*；sabotage 那条线由另一位 agent 开发，本线零改动零 stage。

## 第十五段续笔（本段一笔入库＝本地 028cc4d → 远端 ba6050a 的 add21）

主题＝上一段预注册的"给 $2007 那一格缓冲补刷新时机"做完了，而且**add20 那句"只缺一格缓冲"被本段
更正**：那一格只是时间层，字节内容层根本在 io 带外。工具＝`tools/io_ppudata_lifecycle.js`
（读数 `evidence/p5c15_add21_ppudata.txt`，174 行／25,569 字节，两跑逐字节相同，56 条断言全 PASS；
生产者 `evidence/p5c15_producer_add21.py`，QUOTE 22 项逐个回产物现核）。

★读数一·刷新时机＝**这笔读顺带刷进下一格**：第 k 笔读回值＝第 k-1 笔顺带 fetch 的那一格 1845/1845；
独立口径算的读回值＝机器实读 1846/1846、独立算的 fetch 值＝机器读后 readBuffer 1846/1846。
同一条事件流上三种错法大面积不中（读前就刷 929/1845、缓冲从不刷新 273/1845、名表不查镜像表分母 0）。

★读数二（本段最有用）·**第二写手＝MMC3 换 bank 拷贝，触发口在 io 带外**：`mmc3.js reloadChr` 把 CHR
ROM 整块 `dst.set` 进 `ppu.vramMem`，本带 279406／275342 次，触发口是 $8000/$8001（写 577751／569623
次）——根本不在 io 带 [$2000,$4017] 里，add20 那张 io 分类账看不见它；这 1846 笔 fetch 到的格子
100% 归"换 bank 拷贝"。⇒ 实现②要为 $2007 长出的是"一格缓冲＋一个 CHR 内容层"，比上一段估的贵。

★读数三·显存两个写手**各管一片**：$2007 写只碰 ≥$2000（镜像目标逐笔现验，越界 0 次），换 bank 拷贝只
碰 0..$1FFF（源码守卫 8 个 0x400 块＋8*0x400==0x2000 现算）⇒ 影子只维护 ≥$2000、只在写后比对，
746 次写后比对零分岔、带末差异 0 格。

★读数四·**口径自身有代价**（这条值一次实测）：给 ppu 实例 `defineProperty` 一个访问器，这台机器立刻
掉进 dictionary mode，400 帧从 4.1s 变 20.7s（5 倍）；改装到原型上再删自有属性一样慢；窗只装一帧
再拆掉也不恢复——**dictionary 是粘的**。⇒ 全带改用检查点口径（每笔总线读写后＋每帧末＋每笔 $2007 读前，
共 351734018 个检查点，readBuffer 变动 0 次）＋静态枚举（整个 boards/dd2 只有 4 处对 readBuffer 赋值：
video.js:53 构造置 0，167/168/172 全在 readData 体内）；setter 只配短窗，且窗长由"最后一笔读落在第
几帧"算出来并挂断言（实测窗 2391 帧盖住全部 1846 笔），窗外还剩读就红——不许悄悄缩口径。

★读数五·$2007 读**成簇不成帧**：1846 笔全落在第 7..2390 帧（876／538／432），之后 9600 帧这一格一动
不动；两盘这一组逐笔签名相同（$cf0cd950）＝**本件这 1846 笔不构成两盘独立性的证人**，别拿它顶 add20
那条两盘 io 事件流断言。缺样本 10 条（两盘各 5）：名表分支／调色板分支 0 样本、刷新站 168/172 行
0 样本、渲染行内读 0 样本、latchAccess 空函数⇒锁存副作用在参照机上无法验证。

★新通例（下次直接照做）：
① **stdout 不许印"用时 Xs"**——两跑必然不同。先前几件的"stdout 逐字节可复现"是口头承诺，这次真去
`cmp` 之前先自查出来并搬到 stderr；顺带：`cmp` 前先 `wc -c` 核非空。
② **热点靠分档 bench 定位，不靠猜**：第一版 22 分钟（每笔读 32KB 影子全表比对＋换 bank 打 8192 格
标记），分档量（none／加钩子＋影子／再加访问器）才发现访问器才是主犯；改成"两个写手各管一片＋归属
用序号法（`Int32Array WTseq`＋`dirty` 标志）＋影子只在写后比对"后全带 4.1s/400 帧，与 census 同速，
结论一字未改。
③ **同一进程里的同一个 ppu 掉过 dictionary 就回不来**⇒ 装 setter 的那趟必须另起一台新鲜机器，并用
每帧前缀签名（`S.sigAt`／`S.rd7At`）自证"短窗是全带那条轨迹的前缀"，否则窗里的证人不能给全带说话。
④ 归属窗、采样窗一类"只跑一部分"的口径，长度要**由数据算**（本段＝最后一笔 $2007 读所在帧）再挂断言，
而不是写一个看起来够用的常数。

★现基线：`node tools/arithgrid.js` → 21 条全 PASS，points=14212 判定=14208 观察=4 点行=14212 点失配=0；
清单 **94 条**权威哈希行（91→93 由生产者第一趟追加，第二趟补自己那行＝94），独立自审失配 0。
通道哈希未动：工具 5a579920／golden 167e2f93／闸门文本 cb13bd9f／evidence/p5c15_gate.txt 259538ce。
add21 入库件哈希前缀：工具 44e268ee／读数 7ff51f03／生产者 5927865e／清单 3d9ece34。

★操作经验（本段实测）：全带 12000 帧两盘＝110.7s＋114.9s，写入站窗 2391 帧×2 盘各约 139s；两个进程
并行跑（同一个 tty 命令里 `… & … wait`）整批约 8 分钟。

★下一批（add22）候选，按优先级：① 手柄＋状态口两组（占 io 读 99%）做成实现②的第一批状态；
② 名表／调色板两条分支要动态验，得另找一条会把 $2007 指到 $2000-$3EFF 的观测带（自然回放里没有）；
③ 移位计数>=8 那一支换观测带才有样本；④ 判定加第二级／实现③长出总线历史仍排后。
★顺序纪律不变：先证明规则，再让 Rust 拥有规则；`Game::tick()` 不接线，领域 crate 零改动，不命名
R-*；sabotage 那条线由另一位 agent 开发，本线零改动零 stage。

---

## 第十六段（2026-12-12）·add22＝手柄组（$4016/$4017）的状态清单

★本段一笔入库＝本地 `88a96b6` → 远端 `af53ee5` 的 add22。主题＝上一段预注册的"手柄＋状态口两组做成
实现②的第一批状态"做完了：模型自己演化五格（joy1/2StrobeState、joypadOutputBit0、joypadLastWrite、
joypadLastWriteCycle）＋两个 `controllers[w].state[8]`，在两盘 12000 帧上把 **226496 笔**手柄读回值逐笔
预测命中 113248/113248×2，状态在**决策前／读后／写后**三个点与机器零分岔，守卫 23/23、36 条断言全 PASS、
两跑产物逐字节相同（247 行／38,115B）。

★新事实（本段最值钱的一条建模发现）＝**OUT0 被按住期间移位计数冻住**：`_joyRead` 里
`if(joypadOutputBit0) return state[0]` 那句 return 在推进计数**之前** ⇒ 按住不放时计数根本不走。
自然带踩不到这一支（两盘上把短路删掉读回值一条不变＝本带白给），只有合成带有证人（设备流第 36 笔分岔）；
合成带第一版正是被这条绊倒——读数逐笔对、末态 s1 模型 6 vs 机器 4 ⇒ **"读数全同"绝不等于"状态推演闭合"**。

★本段最值钱的口径教训＝**三处过度断言全部藏在打印层，而且是在"产物全绿＋两跑逐字节相同"之后才发现的**：
① `S.btnNz/S.btnBits` 声明后从没自增＝按下帧数是个恒 0 的死计数 ⇒ 那条按下位断言永远绿，还印出一句
自相矛盾的话（"按键流有 0/12000 帧处于按下，而按下位读回 6879 笔"）；修完是 9472/12000 帧按下，并补一条
**与机器自己的按键格逐帧互校**的记账断言（不符 0 帧）；记账活了才登记得出新缺样本（两盘 12000 帧里按键
第 2 位从没按下）。② 每盘表格"判定"栏把"穷举同分"写死，可同一份文档上面的穷举行明明写着这两条有
7/400 本读回值反例＝文档自己跟自己矛盾 ⇒ 改成现读穷举的实际裁决。③ 合成口径类（高 3 位取哪份锁存）
被写成"本带与穷举都改不动读回值＝实现②不必区分"，而穷举对它们根本是**空判据**（脚本里没有 dataBus）
⇒ 措辞降格为"三个渠道都是空判据，由直测量说话"，判据改由自然带直测量给（高 3 位 113248 笔全是 $40、
窗内 dataBus 变动 0+0 笔）。
⇒ 通例三条：**凡"穷举××/扫描××"的结论必须由穷举自己的返回值说话，不许在打印处写死**；**声明了计数器
不等于记了账，凡拿它当分母的断言都要有一条独立通道互校**；**空判据不许冒充"不可分辨"**（后者要写成
"这条渠道在本仪器里没有证人"）。

★另一件分开记不许合并的事：窗内 **dataBus 变动 0 笔**（它参与读回值合成，进应答站前已定死）与窗内
**PPU 八格现场有差**（$4016 差 0/56624、$4017 差 79328/56624；dot 56320／line 22909／s0Hit 82／overflow 17）
是两件事＝add20 那句"$4016 现场有差 0/56624 而 $4017 有差 56320/56624"的机理落在 **openBus 那一格**，
而 openBus 不参与手柄读回值的合成；两件事合起来说不成一句"同步不对称"。

★口径提醒（与运动线 R-MOVE-1 那条"数值对≠系统对"同理，已写进注记）：226496/226496 只证明**给定 io
事件流＋CPU 周期＋put-get 相位＋读时锁存＋按键流时手柄读回值可复算**，不证明实现②已能自己产生这些事件；
真去实现时定位仍分两层（状态演化错 vs 事件流来源错）。本带白给的 5 条（">1 周期"判据／APU 相位／锁存高
3 位两份／>=8 浮高／OUT0 短路）一条都不许当成已证。

★现基线：`node tools/arithgrid.js` → 21 条全 PASS，points=14212 判定=14208 观察=4 点行=14212 点失配=0；
清单 **97 条**权威哈希行（94→96 由生产者第一趟追加，第二趟补自己那行＝97），独立自审失配 0、第三趟拒。
通道哈希未动：工具 5a579920／golden 167e2f93／闸门文本 cb13bd9f／evidence/p5c15_gate.txt 259538ce。
add22 入库件哈希前缀：工具 435fdf53／读数 005b2e5d／生产者 b35e318b／清单 74a6660f。

★操作经验（本段实测）：全带 12000 帧两盘＝108.7s＋112.0s，两进程并行（同一 tty 命令里 `… & … wait`）
一轮约 3.5 分钟；**改一次打印层措辞也要重跑一整轮双跑**——"两跑逐字节相同"是硬判据，不许只跑一遍。
另：python 补丁里 JS 的 `this` 在普通函数作用域不是 bus（本段一次写错成 `this.controllers`，靠 400 帧
短冒烟当场抓住），短冒烟（`--frames 400`，8s）仍是改动后的第一道门。

★下一批（add23）候选，按优先级：① 名表／调色板两条 $2007 分支要动态验，换观测带（`tapes/` 里有
`tape_2p`／`tape_fuzz_long`／`tape_gameover`／`tape_bot6`／`tape_L00`／`bootsape_empty` 等）；
② 手柄移位计数 >=8 与"按住不放短路"同样要换带才有样本；③ `$E0 bit4` 的手柄来源（多轮推荐未做，
不得与"快慢道翻转充要输入"合并成一句）；④ `$81CA` 的 bank 归属勘正（DD2 运动线遗留）。
★顺序纪律不变：先证明规则，再让 Rust 拥有规则；`Game::tick()` 不接线，领域 crate 零改动，不命名
R-*；sabotage 那条线由另一位 agent 开发，本线零改动零 stage。

---

## 第十七段（2026-12-12）·add23＝观测带地图 ＋ 对领域线首笔的独立复核

★本段两笔入库：领域线首笔＝本地 `3244785` → 远端 `486e76e`（R-MOVE-1 的 `Game::tick()` 接线）；
add23＝本地 `e3e418f` → 远端 `541ca68`。

★add23 要回答的问题＝add21/add22 各留下一串"本带没样本"的缺样本登记，可"换哪条带才有证人"没人回答。
本件把 `tapes/` 全库 **34 个带文件**在 3000 帧窗内各跑一台新鲜机器，对八项目标条件 C1..C8 逐条给
"哪几条带有样本／全库零带（且给带分母）"。六条读数：① 覆盖面记账＝34 个带文件按本件量到的全部
观测量只归并出 **20 条互异观测带**（最大一组 8 个文件同签名）；归并不许只看观测量相同，必须由
"组内窗内输入流（逐帧按键＋逐笔 poke）逐帧全等"这条独立见证撑着 ⇒ 覆盖表"N/34"的分母是文件数
不是独立证人数，**虚报 1.7 倍**。② C1 名表支／C2 调色板支在全库 57492 笔 `$2007` 读里 **0 笔**
＝不是"还没找到带"，是回放库根本不把 `$2007` 指到 `$2000-$3EFF` ⇒ 只剩合成激励一条路。③ C5（gap<=1
的 `$4016` 写，174636 笔里 0 笔）与 C7（锁存高 3 位换值，1396816 笔手柄读里 0 笔）同属"回放写法不产
这种事件"。④ **C3 与 C4 是同一条缺口的两个名字**：33/34 条带上"计数 >=8 的读"与"OUT0 按住的读"逐笔
同批（联合计数与两条边际三者相等）。⑤ 覆盖表是必要非充分口径：C6 34/34 条带全有样本，可 add22 已
量过"把那条通道改成常数改不出一个读回值" ⇒ 有样本 ≠ 能证伪。⑥ C8 是**口径性零**不是观测性零，
图上把两类零分行印就是为了不让人拿它当"已证"。

★add23 抓到的口径缺陷＝**poke 被静默丢掉**：库内 73 笔 poke 写全是 `[[addr,val],…]` 数组形状，而
add21／add22 与本件初版都按 `w.addr/w.value` 取值 ⇒ 判据恒假、整笔不落地。本件改成按位置取＋逐笔
到账对账＋doc 侧独立见证；旧两件哈希已锁进清单不偷偷改，勘误另做更正件。边界要说清：**这不推翻
add21/add22 的等价结论**（参照机与模型吃的是同一条被削弱输入流，差分照旧自洽），推翻的是它们
"已喂 doc.pokes"那句口径。另一次自查＝覆盖面断言初版把**窗外** poke 也算进喂入流 ⇒ 误报 2 组失配。
14 条断言全 PASS、产物 215 行／39457B、两跑逐字节相同。跑 producer 时又抓到一处打印层残留
（PASS1 成功句印"清单尚无 add22 段"，查的是 add23）＝本项目反复防的"换了含义的绿字符串"。

★对领域线首笔（`3244785`）的独立复核（在 `/tmp/mut-dd2` 干净 worktree 跑，已清理）：
· 验证结构站得住＝数值律证人不是那条 play 带，而是 `dd2-kernel-grid/v1`（6502 解释器逐对执行
  **65,536 个 (θ,d)**）；状态级＝闸门二（f3226 锚定一次后自由跑，`y16` 8181 槽帧零失配）；事件级＝
  闸门一（1822 写回）。`.github/workflows/rust.yml` 跑 `cargo test --workspace` ⇒ 差分是 CI 强制的。
· 11 条变异里 **M1 象限符号／M2 `64−φ→63−φ`／M3 去 bit6 折叠／M4 `>>1→>>2`／M5 投影取高字节／
  M6 tick 不跑相位／M7 `d=0` 也开步全部被抓**；且 **M2/M4 只有全域 grid＋单测能抓、M5 只有闸门二＋
  单测能抓** ⇒ 两条通道互补，缺一留洞。
· **两条幸存（＝已登记的验证缺口）**：① `step.is_written(axis)` 的拒绝支路**零证人**——单测第三次
  调用走的是"步已收口"返回 `None` 的支路，golden 从不产重复轴；② 把 `tick()` 相位次序改成
  motion→input **全绿** ⇒ "input→帧号→motion"目前只是约定，不是被证的性质。
· 量化提醒（口径）：mev 里 `K=1623`（`d=0` 712）／`T=1822`，但**只有 9 个不同 θ、6 个不同 d、
  21 个点**＝全域的 0.03% ⇒ 单带不是数值律的覆盖面证人；全盘**只有一条 play 带**，crate 内无 tape
  哈希钉，且 `rust.yml` 的 `paths` 不含 `implementations/js/**/tapes/**` ⇒ 重录 golden 不触发 Rust
  作业（正是 P9 那类 CI 覆盖问题的镜像）。
⇒ 承诺要落的四件（**尚未做，下一步先补**）：给 `is_written` 拒绝支路补行为级单测；相位次序要么补
可观测断言、要么在 `specs/gamediff/README.md` 明写为"约定"；把 9θ/6d/21 点覆盖面读数写进契约文档；
`rust.yml` 的 `paths` 加上 `…/doubledragon_js/workshop/tapes/**`。

★现基线：清单 **100 条**权威哈希行、自审失配 0；通道四件哈希未动（工具 5a579920／golden 167e2f93／
闸门 cb13bd9f／evidence 259538ce）；add23 入库件前缀：工具 d149d6ec／读数 3365df74／生产者 6fa5bf49／
清单 c11d5d53。

★用户当前优先级（原话要点）＝"接下来最重要的是 **R-MOVE-2 / R-MOVE-3**：弄清运动事件**由谁发起**、
运动参数**从哪里来**；否则 `MotionTable` 只是一个能正确执行运动事件的状态机，还不是能自主复现 DD2
游戏行为的系统。" ⇒ 下一批 **P5b38**：`tools/loadevent_chain.js`＝装载事件的**两级值链**取证
（装载站取数语义 表基址/立即数/寄存器传递 × **索引寄存器的给出者**），并复算到与 golden K 的 `d`
咬合；def 归属直接复用 `tools/selector_life.js` 的成熟机制，不自造。七条断言 C1..C7（def 建模正确性／
索引归属 UNATTRIBUTED=0／复算值==写入值／表体 ROM 断言／装载→同圈内核 `d` 与 v3 K 多重集按执行流序
双向缺失 0／影子重放逐帧零分叉／逐站计数与 P5b28 §5 已发表数对拍）。
★顺序纪律不变：先证明规则，再让 Rust 拥有规则；调度层／扫描门／派发／参数生命周期／数值五层继续
分开；不命名 R-MOVE-2 直到 L1/L2/L3 齐；sabotage 那条线由另一位 agent 开发，本线零改动零 stage。

---

## 第十八段（2026-12-12）·领域线复核批＋CI 触发面＋P5b38 装载值链（本段三笔入库）

★远端链条（逐件核 blob SAME）：`486e76e`（领域首笔 R-MOVE-1 接线）→ `541ca68`（add23 观测带地图）
→ `8107c59`（第十七段续笔）→ `fb0c969`（**领域线复核批**）→ `dd347ce`（**CI paths 批**）→
`44a0425`（**P5b38 装载两级值链**）。Rust 基线：`cargo test -p double-dragon-ii --offline`
15 个 `test result` 全绿共 **195** 条（lib 13、model_vs_trace 5＋1 ignored），`clippy --all-targets`
零警告，`fmt --check` 干净。

### ① 复核批＝上一条登记的四个缺口全落地（零规则扩展）
· **M9 有证人了**：新单测 `a_second_hand_over_of_one_axis_is_refused_while_the_step_is_still_open`
把步保持在途（另一轴仍欠）→ 第二次交同一轴返回 `None`＋`refused_write_backs`+1＋坐标不动＋步仍在途
＋随后另一轴仍能收口；X 先/Y 先各跑。`--no-fail-fast` 跑满 15 套件证明它是该分支**唯一**证人。
· **M12 降格为约定**（不补断言）：撤掉 `game.rs` 里"相位次序＝已验 JS 帧序"那句过度断言，`tick()`
文档明写"次序是约定、任何规则不得引用它；将来真耦合时由那条规则带自己的 golden 升格"。
通例：**缺证人就补证人（M9），没有可观测后果的性质只登记边界（M12），两件事不许混**。
· **覆盖面改为现测并被测试钉住**（`tape_input_coverage_is_pinned`）：K=1623(d=0 712)/T=1822，
互异 (θ,d)=**21**＝全域 65,536 的 0.032%、互异 θ=**9**（全为 $10 倍数）、互异 d=**6**、T 侧 **18** 对、
65 项正弦表只落到 **5** 项 ⇒ 表体中间任一项写错本带两道闸门都看不见，**数值律的覆盖面证人是 grid 通道**。
· **CI 触发面**：`rust.yml` 的 `push.paths`/`pull_request.paths` 各加
`implementations/js/games/doubledragon_js/workshop/tapes/**`（Rust 测试的 golden 全住在那儿，此前
"证据变了"不触发任何 Rust 作业）。两个边界：**Actions 实际是否触发尚未证**（要等下次真推 tape）；
**tape 哈希钉**仍是开放项（目前靠各套件内部计数证人兜形状）。
· 11 条变异电池复跑：M1–M10 全被抓，M12 相位对调仍全绿＝按设计接受（已成写明的约定）。

### ② P5b38＝装载事件两级值链（`tools/loadevent_chain.js`，主读数两跑 stdout＋jsonl 逐字节相同 11/11）
· **一级闭合**：主窗 869 次装载（SELF_OP721/CONST69/TABLE_Y69/FROM_Y10、18 站）复算值==写入值 0 反例。
· **二级·值侧闭合（本批主结论）**：`ph$08204`（`slot_restart_tail_81f2` 主装载）的 Y 由
`ph$081ff ldy $bf,X` 给 ⇒ **主装载距离＝`$8240[$BF,x]`，索引是每槽一个的表下标**；`ph$0826e`
（`slot_timer_preset_825c`）的 Y 由 `ph$08263 ldy #$5` 给 ⇒ **P5b8"2↔5 交替"里 5 那侧是硬编码预置**。
· **二级·槽号侧未闭合，且是口径本身先错**：连续观察对只证"执行过"不证"最后一次"；NMI 插在赋值与
其后继之间 ⇒ 漏配对 ⇒ 归属退化成更早那次。补"写入时刻现场交叉见证"后 869 例槽号归属 **19 例作废**
（C8 钉住样本数与明细指纹；落点全是 NMI 内 OAM 排序 `ph$1d0d0/ph$1d128` 与 bank10 `ph$140a8`，
而真正的 X 是槽扫描给的槽号）。⇒ **新通例：被引用的 def 归属必须在被使用那一刻交叉见证寄存器值。**
· **C3 在初版里是恒真判据**（`{t:"NEG",...L}` 的 spread 把 `t` 覆写回 `"W"`），由变异 MC 照出
（那跑 C3 绿、装载事件 869→938）；改完基线读数一字未变、MC 立刻红 ⇒ **新通例：新判据必须配一条
"故意改错"的变异，否则不知它是恒真还是不存在**（与 add23 poke 形状缺陷同一条教训）。
· 判据口径三条重做：C1 全机 def 自检（25.77M 次、97,874 缺口全在设备口/开放总线的 `lda abs`）降级为
只登记；C4 不再数 ROM 窗口写（MMC3 命令口带内 127,367 笔是正常行为），改"表区间写 0 笔＋69 次表读
逐例交叉见证"；C7/C8/C9 换带换窗改印 OBS，样本=0 一律明写"空判据"。
· 对账：全带 879/872/7/18＋`page4_fill_shift` 逐项命中 P5b8「879/19 站」；7 站逐站命中 P5b28 §5；
K 咬合主窗 1620/1620、全带 1623/1623 且起点播种 0 ⇒ 与 P5b12 的 `execK=1623` 独立吻合；
影子重放 19,411/42,000 槽帧 0 分叉。变异 MA/MB/MC/MD/MF 五条全被抓（跑的就是入库版）。
· 入库件前缀：工具 c9ebc9e8／主读数 e3362032／全带窗 ef2eec8b／冒烟 12e14815／电池 fe5f87f9／
sha 清单 966e0ab6／证据文 a721e40b；jsonl 不入库（sha 3baf6601／558,844 B／2489 行）。
通道四件哈希未动（5a579920/167e2f93/cb13bd9f/259538ce）、清单仍 100 条权威哈希行。

### ③ 下一批三选一（尚未选；推荐顺序＝先修口径再往上一层）
1. **修 def 归属在 NMI 下的漏配对**（onEnd 侧改成 NMI 感知现场栈，或写手例程入口直接记 X/Y 现场），
   重跑本件；**C8 的"19"与明细指纹必须在那一笔提交里一起改**（红条消息已写明这条纪律）。
2. **`$BF,x` 自己从哪来**：值链再往上一层＝R-MOVE-2「参数从哪里来」的正题（本件只证到 值=`$8240[$BF,x]`）。
3. 非运动 handler 的写站门槛／advL3 那 66 例"带出后无消费者"的归属。
仍开放：tape 哈希钉、`$E0 bit4` 的手柄来源（两条结论不得合并）、`ph$102b1` 到达路径、bank 镜像普查、
名表/调色板与 C5/C7 只剩合成激励、add21/add22 poke 喂入勘误更正件。
★纪律不变：一次只落一条已证规则；数值正确≠系统正确；覆盖表分母≠覆盖面；空判据不许冒充"已证不可分辨"；
绿字符串不得替已变的事实背书；负面证据同等入册。`Game::tick()` 的派发仍属调用方，不把 6502 扫描器／
间接跳表搬进 Rust；不命名 R-MOVE-2 直到 L1/L2/L3 齐。sabotage 由另一位 agent 开发＝零改动零 stage
（永不 stage：`evidence/__pycache__/`、`evidence/p5b37_smoke_v2_tool.txt`）；push 只走 HANDOFF 记的
worktree cherry-pick 配方，提交一律 `DD2` 前缀。

---

## 第十九段（P5b39 槽号侧闭合；远端 tip `240df72`，parent `6523179`）

### ① 本批做完了什么（一句话＝根因不在 NMI，在 def 索引自己）
P5b38 留的「槽号侧未闭合，修法两选一」**两选一都不必做**：`selector_static.js` 的 `DEFR` 把
**`tax` 登记成 A 的 def**（写 A 的是 `txa`），`DEFR.X` 只有 ldx/inx/dex ⇒ 现算 9,349 条 def 条目里
**85 条 `tax` 全在 A 名下、X 名下 0 条**；而槽号在中断/长调用后正是靠一条 `tax` 恢复
（NMI epilogue **ph$1ec24** tax@nmi_handler、长调用桥 **ph$1ff52** tax@far_rts_bridge；prologue
`pha/txa/pha/tya/pha` 4 站 ph$1eb50/1eb6e/1eb9b/1ec34）。⇒ 那 19 例「被现场否证的槽号」
是**真正的 X 给出者不在索引里**，不是配对断裂。`rti` 那条设想作废：**RTI 只恢复 P/PC**
（`mos6502.js:285` 只有两笔栈读），X 是原程序自己用普通 `tax` 恢复的。
新机制两件（**只在本件内**，不动 `selector_static.js`＝已发表工具 `selector_life` 共用）：
`TAXFIX` 覆盖（命中 85/实改 85，**命中 0 抛错**）＋ `SYNTH` 合成补记（配对有效 `ph===prevPh+len`
才补，与索引路径**共用同一个 `accountDef`**）＋ 四分类安全网（未补记=0／改值未知=0／配对断裂只登记）。

### ② 关键读数（`evidence/p5b39_*`，主窗 14/14、全带 10/10、冒烟 9/9、两跑逐字节相同）
· **C8 新口径**：槽号否证 0、值侧否证 0、**交叉见证实际比对钉 948**（869 槽号侧＋79 值侧）、
  现场恢复归属钉 19、逐站与逐给出者两条指纹一致；19 例交叉表＝`ph$1ff52`→`ph$08c94`×13＋`ph$083db`×1、
  `ph$1ec24`→`ph$08204`×4＋`ph$081ce`×1（`ph$08c94` 本就是经长调用桥进来的 bank8 例程）。
  槽号给出方式 `{"entry":845,"def":5,"stale":19}` → **`{"entry":845,"def":24}`**；值侧 `{"def":79}` 未变。
· **C10/C11（新）**：def 层无静默盲区——合成补记 40,554 条 6 类全部预测==实际、未补记 0、改值未知 0；
  顺带抓到两处静态真漏记（`tsx` 不在 DEFR.X；`mmc3_r6_latch2_gated_fefd` 的 span walk 从 ph$1ff00
  起步把代码当 `slo $ecad` 解 ⇒ 偏一字节，ph$1ff10 的 lda 从没进过索引）。
· **C12（新）**：869/869 次写入时刻 X==`$19`；消息里明写「不证槽号是谁给 X 的、`$19` 写手名册未取全」。
· **事件流本体对拍**（这条挡住"顺手改坏别的东西"）：新 jsonl `3015478c…`/2489 行/565,635 B 对
  P5b38 的 `3baf6601…`/558,844 B——1,620 条 K 全同、850 条 W 全同，只差 869 条 W 新增 `r19`(+6,952 B)
  与 19 条 W 的归属五元组改真实恢复站(−161 B)，两项相加恰＝字节差 +6,791 B。
· def 自检 25,766,994→25,807,548，恒等式「执行数 − 合成补记 ＝ 25,766,994」三跑皆然；预测≠实际仍 97,874。
· **变异八条全被抓**；★**MG `--no-taxfix` 只有 C11 红、不是 C8**（合成层把 tax 兜住了，
  缺口清单 40,554→136,631、差额 96,077 全是 `X|tax@`、原 6 类逐条一字未变）⇒ 归属正确性不依赖
  记账走哪条路，而"缺陷藏在哪条路"只有 C11 钉得住；这正是 P5b38 那批的实际处境。
  MH `--no-synth`→C10+C11。保留 tax 覆盖的独立理由＝撤销 `tax` 作为伪 A-def 对 `lastDef.A` 的污染。
· 旧文只做**更正件**：`p5b38_load_chain.md` 末尾追加 §10（`--numstat` 23/0，零删除）。
· 入库件 sha：工具 71a1bc16／主读数 590e6746／全带 7c972a8e／冒烟 19c07a5d／电池 e074ed4f／
  证据文 b2524dec／sha 清单 fc4778b0；jsonl 不入库。通道四件哈希未动、清单仍 100 条。

### ③ 下一批（P5b40 首选＝R-MOVE-2 正题）
1. **`$BF,x` 自己从哪来**：P5b38 只证到「主装载的距离 = `$8240[$BF,x]`，索引是每槽表下标」。
   要取证的三件：`$BF,x` 的**写手名册**（谁写、写成什么形态、值从哪来）；它跟槽状态/节拍的配对；
   装载→内核的 d 咬合往上再抬一级（`$BF,x` 变更 ⇄ 距离变化）。
   工具可直接改 `tools/loadevent_chain.js`（现在已有 def 归属＋写入时刻交叉见证这套底座），
   但**新判据必须各配一条"故意改错"的变异**（P5b38 §6.1 那条教训），且换带换窗只印 OBS。
2. 顺带该收的债：`selector_static.js` 的 `DEFR` 勘正（`tax`→X、补 `tsx`、`txa` 才是 A）＋
   `selector_life.js` 同一个盲区的已发表读数重估（要改就连带已发表数同笔改）。
3. 仍开放：`$19` 写手名册、非运动 handler 写站门槛／advL3 那 66 例、tape 哈希钉、
   `$E0 bit4` 的手柄来源（两条结论不得合并）、`ph$102b1` 到达路径、bank 镜像普查。
★纪律不变：一次只落一条已证规则；数值正确≠系统正确；"否证=0"这类正确读数不得冒充战果；
绿字符串不得替已变的事实背书；负面证据同等入册。不命名 R-MOVE-2、不连 `Game::tick()`、
Rust 领域 crate 不动（基线 195 条全绿）；sabotage 由另一位 agent 开发＝零改动零 stage
（永不 stage `evidence/__pycache__/`、`evidence/p5b37_smoke_v2_tool.txt`）；
push 只走上面的 worktree cherry-pick 配方，提交一律 `DD2` 前缀。

---

## 站点发布状态（12-12 补记，非取证批；防下一会话重做）

· **Swashbuckler 试玩已上线，三处入口全通**：个人站 `zongwave.github.io`（ZH `index.html`
  ＋ EN `en/index.html` 各一张卡片，均链到
  `https://zongwave.github.io/retro-rewind/implementations/js/games/swashbuckler_js/`）、
  以及本仓根 `index.html` 驿站卡片（「进入游戏 →」＋「项目说明 →」，已从「规划中」占位改可玩）。
  版面导语已改成 JS 复刻 + Rust 重制两条路线并写（ZH「经典游戏 · JS 复刻 / Rust 重制」／
  EN "JS Remakes & Rust Remakes"）。提交＝个人站 `04615b8`（卡片＋导语）、`26612bc`
  （导语口径收窄）；本仓 `b3d5523`（驿站首页，内容已在远端 main，`index.html` sha 与
  `origin/main` 逐字节相同）。
· **`26612bc` 收窄了什么**：段落导语原把「与原 ROM 逐帧对拍」写成整版共性，而第三张卡片
  Swashbuckler 恰恰无 boot 无合法目录、没有可运行 golden ⇒ 改为两种验证模式并列（有完整原盘
  的逐帧对拍／镜像残破的走语义重建逐项留证据），并把 EN 那句 "remakes **each** game's rules"
  的 each 去掉（Rust/WASM 目前只有 Sabotage 一家）。纯文本改动，标签配平前后同为
  未闭合 0／错配 6（错配是既有自闭合 `<meta>` 噪声）。
· **线上复验口径**（比 Pages API 硬，`/pages/builds/latest` 对 workflow 模式返回 404）：
  ① 线上页面 grep 到新文案；② 线上 `js/game.js` sha256 前缀 `6e3a7b54` == `origin/main` blob；
  ③ 页面三个 js 资源全 200；④ 用补全 DOM 桩跑 origin/main 那版页面：装载无异常、600+ rAF 帧
  零回调异常、status 元素出 `SCORE/LIVES/BEST/frame` 文本。**没验的**＝真浏览器渲染与手感
  （本线只做到无异常级冒烟），真凭据仍是 swashbuckler 线自己的 frames_dyn 与 playwright 件。
· ★**他线一条待修**（不属本线，勿顺手改）：`swashbuckler_js/workshop/tools/_pagesim.js` 的 DOM 桩
  已落后线上页面——缺 `document.createElement`／`AudioContext`／多 id 的 `getElementById`，
  在 `origin/main` 版本上必然报假的 "inline script load error: document.createElement is not a
  function"；且 `ROOT` 仍是 Windows 硬路径 `C:/Zong/Code/...`，Linux 侧跑不了。谁碰 swashbuckler
  谁补桩，别把这条假错当成页面真坏。
· 另记：本仓 `HEAD` 的 `swashbuckler_js/**` 比 `origin/main` **旧**（README/_bot.js/P8_DYNAMIC/
  index.html/game.js 五件，对端另 agent 有更新）——这是 cherry-pick 工作流的正常形状，
  不要拿本地旧版去 checkout/还原对端文件。

---

## 第二十段（本批＝P5b40 `$BF,x` 参数生命周期；远端 7c3ea77）

### ① 本批答完的问题
P5b38 证到「主装载 `ph$08204` 的距离＝`$8240[$BF,x]`」，本批答「`$BF,x` 自己从哪来」。
新量具＝`tools/bfvalue_chain.js`（新建，不动已发表工具；def 层沿用 P5b39 的 TAXFIX/SYNTH/accountDef）。

### ② 读数（主窗 3227..5999 十一/十一 PASS、两跑 stdout＋jsonl 逐字节相同；全带 九/九 PASS）
· 三通道（**按地址窗口钩，不按写指令基址筛**）：主窗写入 12＝own2／alias10／poke0／unres0；
  全带 16＝own3／alias13／poke0／unres0，与 P5b30 已发表 16/3/13/0 逐项相等（D7 判等）。
· ★**主结论**：主窗 69 次装载里 **56 次（81%）消费的值来自 alias 写手**，只有 slot0 那 13 次来自
  own；own 两站总共只写过 `0x1e` 与 `0x00`，其中 f20 的 `0x1e` 到带末从未被消费。
  ⇒ 给 P5b30「按基址筛天然看不见变基址别名」那句警告补上**正样本**。
· 机器级：同一段 ZP 三套名字访问——`$BF+0←sta $bf`、`$BF+1←sta $c0`、`$BF+2←sta $c1,X`、
  `$BF+3←sta $c2,X`，加 ZP 清零环 `ph$1d7fb sta $0,X`（X=0xbf..0xc5）一次抹七个字节；
  即 `$BF,x ≡ $C0,x-1 ≡ $C1,x-2 ≡ $C2,x-3`。**语义归属不宣称。**
· 全带 759 次装载（29/380/350）值域仍 `{0x00,0x02}`、d 值域 `{0x04,0x02}`，来源只有六个（写手,帧）
  组合且全落在 **f3209 与 f52149 两处初始化**上 ⇒ 本带内 `$BF,x` 是"开局设置、之后透传"，运行途中零改写。
· 三级链 D6：69/69 与 759/759 全齐；表体 `$8240` 用到的两项＝下标 0→d=4、下标 2→d=2。

### ③ 三条自审补出来的判据＋电池（13 条、漏抓 0）
· D3b＝`witnessN` 必须逐笔等于值侧真查过 def 的写入笔数（原 D3 只印不钉 ⇒ "摘掉见证"与
  "见证在跑且干净"在绿串上不可分辨）；D8b＝合成补记里 `X|tax@` 必须为 0（结构不变量）；
  D8c＝合成补记明细整张清单钉住。
· ★`--no-taxfix` 现出 `X|tax@`＝**96,077**，与 P5b39 独立量到的 96,077 一字不差；且关掉覆盖后
  **D8 照旧绿**（合成层兜住）⇒ P5b39 的 MG 教训在新工具上原样重演，D8b/D8c 不是锦上添花。
· ★新通例＝**变异必须自检**：最初拿"表镜像偏移一位"当 D6 的变异竟幸存，查下去是 `$8240`
  在被用到的下标上邻居字节相同（`[0]=[1]=4`、`[2]=[3]=2`）⇒ 那是**空变异**；换按位取反立刻红。
  电池因此加一条与基线 stdout 逐字节比对的自检：先排除"变异没改到被比较的值"，再谈判据有没有牙。
· 四条"按设计无红"逐条定性：MA2（主窗窗内写入=0 ⇒ 写入侧推进那条腿本窗零样本；换 3180..5999
  立刻红、抓到 f3209 slot1/2/3）／MA3（poke 腿本带零样本＝开放项）／MJ、MK（摘判据类）。
· ★登记一条不抹平的差：全带 `ldy` 挂点命中 **760** 而走完三连只有 **759**，缺 **f42239／slot2**
  （ldy＋lda 两腿俱全、只缺 STA 腿）；`ph$08201`→`ph$08204` 相邻无分支 ⇒ 只可能是跨帧界或抢占改 X。
  stdout 那句"759/759 只数完成品"不许读成"所有 ldy 命中都完成了"。

### ④ 下一批（P5b41 首选）
1. **`$BF,x` 之上的记录流**：f3209 那两笔 alias 写的值来自 `ph$19047 lda ($2b),Y`（Y=`#$b`）
   ⇒ 值出自 RAM 指针 `($2b)` 所指记录的第 11 字节。要取证：`($2b)` 是谁装的、指向哪张表、
   第 11 字节是什么字段、`$8240` 的下标空间（0/2 之外还有 1、4…）由谁决定。
2. **`ph$08204` 无条件到站钩**：记帧号与当时的 X，用来把 f42239 那一例判到"跨帧界"还是"抢占改 X"；
   顺手把 `[L]` 头部改成同时印 `ldy` 命中数与未走完明细（现在只能从 jsonl 反推）。
3. 换带取证：本带 `$BF,x` 运行途中零改写、poke 腿零证人 ⇒ 需要别的带／别的窗才能谈"运行中改写"。
4. 仍开放：`selector_static.js` 的 `DEFR` 勘正（`tax`→X、补 `tsx`、`txa` 才是 A）＋ `selector_life`
   同盲区读数重估；`$19` 写手名册；tape 哈希钉；`$E0 bit4` 的手柄来源（两条结论不得合并）。
★纪律不变：一次只落一条已证规则；不命名 R-MOVE-2、不连 `Game::tick()`、Rust 领域 crate 不动
（基线 195 条全绿）；绿字符串不得替未闭合的事实背书；负面证据同等入册。
本段纯追加、零删除；sabotage 零改动零 stage（工作区里对方的脏文件一件未碰）。

---

## HANDOFF 第二十一段（本批＝P5b41 `$BF,x` 之上的记录流，远端 `45f677c`）

· 主题＝答 P5b40 末登记的下一问：`$BF,x` 的值是 `ph$19047 lda ($2b),Y`（Y=`#$0b`）从 RAM 指针
  `($2B:$2C)` 所指记录里读出来的，那么**这条指针、这张表、这条记录从哪来**。四问四链各自立证人，
  不许互相代证。新量具＝`tools/recstream_chain.js`（已发表工具一字未动）。
· ★结论一句（只到证据所及）：`$BF,x` 的值（＝`$8240` 的下标）来自 ROM 记录 `log $9a9f` 偏移 `$0B`
  处那个字节 `0x02`；该记录由 `$0422`／`$0423` 两级索引选出，本带恒为 `0/0`；**语义归属不宣称**。
· ★样本量先说死：整条记录流在这条带上只跑 **2 轮 init**（f3209、f52149）——装载五站走完 2 例、
  消费读 4 次、写回 4 次。所有结论的范围就是这两例，不是"运动系统一直如此"。
· Q1 消费归属（D2）4/4，UNATTRIB 0，三件同钉：写手已刻画＋值侧逐字节见证＋**装载后到读之间
  `$2B/$2C` 写入数 max=0**（第三件才是"指针内容完全由那一次装载解释"）。背景压力＝这条指针全带被改写
  **3,577,004** 笔／成对 1,173,979 对。★为什么只能动态答：`$2B` 已证对齐写站 81、`$2C` 72，跨 56／51
  个例程，且 `attr_vector_jmpi@ph$0ae66` 还拿它当 `jmp ($002b)` 目标＝多例程复用指针。
· Q2 五级复算（D3）2 例五类失配全 0；一级表 `log $992d` 布局域 15 项（表尾＝第一个子表起点 `$994b`），
  引用它的代码全 ROM 只有该例程两处 ⇒ **本带只走第 0 项／组内第 0 项，另外 14 项零样本**。
  上游名册：`$0422` 五站／`$0423` 三站（只答"谁可能写"，**不答"本带是谁写的"**）。
  静态辅助证人：`9f 9a` 全 ROM 唯一（`ph$1994b`＝子表[0]第 0 项），且无立即数装载形态。
· Q3 落点（D4＋D5）：偏移 `$0A`→`$9aa9`=`0x4e`→`$0499`、偏移 `$0B`→`$9aaa`=`0x02`；4 次实读全部
  ==ROM 镜像、`$9900..$9FFF` 带内总线写 0 笔；写回 `ph$19049`→slot2、`ph$1904b`→slot3，
  `$c1,X≡$BF+2+X`／`$c2,X≡$BF+3+X` 与 P5b40 咬合（f3209 slot2 写前的 `0x1e` 正是 P5b40 那条从未被消费的
  own 写入）。★D5 另配独立证人：`[S]`（指令站点钩）↔ `[W]`（总线地址窗钩）逐笔咬合。
· Q4 最后一腿（D6）全带 4/4、主窗 2/2；`[L]` 侧 69／759 与值域跟 P5b40 逐项相等。
· ★一次口径归并（改前那次跑不入库）：本量具初版 `own`＝"基址==落点且无索引"，与 P5b40 已发表口径
  （own＝写指令自身基址＝`$bf`，含 `sta $bf,X`）差一笔 → `16,2,14,0,759` vs `16,3,13,0,759`，
  总数／装载／unres 全等。**教训＝复用已发表指标名时必须先抄定义再抄数字**，否则"对账通过"会被
  误读成"口径相同"。`$2B/$2C` 侧两口径同解（该窗口 alias=0）故未动。
· 判据 9 条：主窗 7/7、全带 9/9、冒烟 1/7（六条 FAIL 全是"样本=0 ⇒ 空判据"，第一次消费在 f3209）。
  电池 v2 **15 条、漏抓 0**；★一条空变异被自检抓出：`X↔Y` 置换在本带是空变异（`$0422=$0423=0`
  ⇒ `X==Y==0`）⇒ 改出 `--mv-xoff`／`--mv-yoff` 把 D3 的 X 腿／Y 腿各自单独打偏。另三条按设计无红
  逐条定性；★MA8 期望从 `D5` 改正为 `D5,D6`（槽号 +1 同时打红两处，旧期望抄少了）。
· 六条自纠与脚本勘误同等入册（证据文 §12）：判据窗口误用／`parseInt("ph$19049",16)=NaN`／
  `--mv-tblshift` 空变异／D5 补独立证人／口径未先抄定义／电池脚本两处缺陷（判定式恒判 ★不符、
  patch 锚点缩进致空跑仍印"幸存"）——★后两处都会让"漏抓统计"说谎，v2 起锚点全部 `assert count==1`。

### 下一步（P5b42 候选，按优先级）
1. **`$0422`／`$0423` 上游归属**：本带那次装载前这两个下标各被谁写过、值从哪来——
   "参数从哪里来"链条上目前唯一断口（`$0422` 5 站／`$0423` 3 站名册已在证据文 §1）。
2. `ph$08204` 无条件到站钩：把 P5b40 留的 f42239／slot2 缺 STA 腿判到"跨帧界"还是"抢占改 X"。
3. 换带取证：本带 `$BF,x` 运行途中零改写、poke 腿零证人、记录流只走一级表第 0 项
   ⇒ 这三件都必须换带才能谈，不得由本带外推。
4. 仍开放：`selector_static.js` 的 `DEFR` 勘正（`tax`→X、补 `tsx`、`txa` 才是 A）；`$19` 写手名册；
   tape 哈希钉；`$E0 bit4` 的手柄来源（两条结论不得合并）。
★纪律不变：一次只落一条已证规则；不命名 R-MOVE-2、不连 `Game::tick()`、Rust 领域 crate 不动
（基线 195 条全绿）；绿字符串不得替未闭合的事实背书；**样本=0 必须明写"空判据"**；
新判据必须配故意改错的变异且变异要自检不是空变异。sabotage 零改动零 stage
（永不 stage `evidence/__pycache__/`、`evidence/p5b37_smoke_v2_tool.txt`）。
本段纯追加、零删除；sabotage 零改动零 stage（工作区里对方的脏文件一件未碰）。

### P5b42 预备读数（12-12 追加，**未判据化**，不得引用为已证）

· 八个上游写站的静态形状（一次性反汇编，现算于 `tools/selector_static.js`）：
  - `$0422` **推进型两站**：`stage_advance_94a7@ph$194c2` 与 `attract_stream_init_f2e9@ph$1f2ef`
    形态逐字相同＝`ldx $0422 / lda $959e,X / sta $0422` ⇒ 形如 **`$0422 ← 表$959e[旧 $0422]` 的链式推进**
    （两站各自被 `$34 and #$4`／`$35 and #$40` 一类标志闸门包住）。
  - `$0422` **表装载型一站**：`scene_init_seq_f3df@ph$1f465`＝`lda $0422 / beq·cmp $94e4,Y·bcc 三分支
    / lda $94e4,Y / sta $0422` ⇒ 带比较闸门的 `$94e4,Y` 装载。
  - `$0422` **清零两站**：`main_init_ed0d@ph$1ed5a`、`attract_screen_init_ee28@ph$1ee31` 都是 `lda #$0`。
  - `$0423` **已证对齐的三站全部是 `lda #$0 / sta $0423`**（`init_svc_8800`、`mode4_gate_8e86`、
    `attract_screen_init_ee28`）⇒ P5b41 观测到的 `$0423=0` 有静态解释候选。
· ★但**不得**说成"`$0423` 全 ROM 只会是 0"：`census(0x0423)` 形态 3／已证对齐 3，而一次性线性反汇编
  另见 13 处写形态（差的那 10 处落在未证区间内，本批不采信）。P5b42 要先做动态到站钩，
  把"只有清零写手执行过"钉成观测，再谈这条结论能不能要。
· 因此 P5b42 的判据草案（先写下再去实现，避免边写边放宽）：
  ① 两索引窗口逐笔写入 unres=0；② 每次 `[G]` 装载时刻的 `$0422`／`$0423` 必须等于带内最近一次写入值；
  ③ 推进型站要逐例复算 `写入值==ROM $959e[旧值]`（否则"链式推进"只是形状猜测）；
  ④ 每条判据各配一条故意改错的变异，且先过空变异自检。

---

## 第二十二段（本批＝P5b42 `$0422`／`$0423` 上游归属；远端 6b56f3a1）

### ① 本批答完的问题（P5b41 留的"参数从哪里来"最后断口）

· 三问三链各自立证人：链1 到达名册（本带到底哪些写站执行过）／链2 值侧来源模型（每笔写入的值
  从哪来）／链3 装载时刻咬合（读到的值能否归到某一次具体写入）。新量具＝`tools/idxwriter_chain.js`
  （已发表工具一字未动；写手按地址窗口钩、不按写指令基址筛，口径沿用 P5b40/P5b41）。
· ★样本量先说死：全带窗口写入 **9 笔**／装载时刻读 **4 次**，主窗 6 笔／2 次，冒烟 3 笔／0 次，
  全部集中在 f4 与两次初始化（f3209、f52149）。"只有 9 笔"不是采样漏了，是这两个字节在本带就被写这么少。

### ② 读数（主窗 九/九、全带 九/九、冒烟 5/7；主窗与全带各两跑 stdout＋jsonl 逐字节相同）

· ★到达名册两个发现。**一**：f4 那 2 笔写入的写手是 **`ph$1fd7b sta ($4),Y` @ `page4_fill_shift`
  （通用页填充例程）——不在 8 个已证站内**；首版只按直接寻址形态反解 EA，把它判成 `unres`。
  ⇒ "按已证站＋直接形态筛"会漏掉真正的初始写手（P5b40 是按基址筛漏别名，这次是按指令形态筛漏间址）。
  ⇒ 反解扩展 `($zp),Y`／`($zp,X)` 两种间接形态（用**写入当下**的内存算 EA）＋登记为填充站；
  通道变 own/alias/**indirect**/poke/unres（全带 7/0/2/0/0、主窗 4/0/2/0/0，unres 与未登记写手两档全 0）。
  **二**：8 个已证站本带**只到达 4 站**，未到达 `ph$18ea9`（mode4 清零）／`ph$194c8`＋`ph$1f2f5`
  （两条链式推进）／`ph$1f468`（表装载）⇒ 判据 **C5c 把未到达清单逐字钉住**。
  ★因此"$0423 三个已证站全是清零，所以它只会是 0"这句在本带**根本没被考验过**（三个清零站只执行了一个）。
· 值侧模型逐笔命中：`imm0`（清零，A 不变路径）是这条带唯一被真正考验的模型——主窗 4/4、全带 7/7、
  模型缺位 0；链式推进（`$0422←$959e[旧值]`）与表装载（`$04e4,Y`… 实为 `$94e4,Y`）两型**零样本**，
  C7 只打 OBS。站点/例程/形态在**加载时**逐条自检反汇编字节，自检不过直接抛错。
· ★新证人 C8（填充站三条同钉）：反汇编 `ph$1fd6e..$1fd85`＝`sta ($4),Y／dey／bne`（内圈 3 条，
  Y 序 `0,255..1` ⇒ 每段恒 256 字节）＋段末 `dec $5／inx／bne`（外圈，段数=256−X′）⇒ 同钉
  ①逐笔值==当下 A（A 由入口 `pla` 带入、循环内不改）②同调用循环签名自洽（间隔 3＋地址降 1＋同值；
  轮首＋轮内续笔＋反常==总笔数，反常必须 0）③prologue 抓（起始页,段数）⇒ 预测页扫描经过 `$04` 的次数
  ⇒ 每次必命中 `Y=0x23/0x22` 两笔 ⇒ **逐调用预测命中笔数==观测**。读数：1 次调用（f4，起始页 `$07`，
  段数 6，A=0x00），该 STA 全站执行 **1536==6×256**，预测 2／实 2，轮首 1＋轮内续笔 1＋反常 0。
  ★跨段那一腿（间隔 6、地址降 257、落点低字节恒 0）在本窗口**结构上不可能有样本**（同页且低字节非 0）
  ⇒ 撤掉该腿只作说明。**恒空腿比没判据更坏：它会在绿串上冒充覆盖面。**
· 装载时刻咬合（链3）：`ph$192d7 lda $0422`／`ph$192e6 lda $0423` 共 4 次读，逐次"读值==紧邻的最近
  一次写入值"且"该字节写入间隔==0"。★否证一句容易写下的话：两级索引的两个值**不是同一处 init 给的**
  ——`$0422` 来自 `attract_screen_init_ee28`、`$0423` 来自 `init_svc_8800`，只是恰好同帧。
· 表体完整性只登记**窄域监测**、不升格判据：`$959e` 与 `$94e4` 起 32 字节带内写 0 笔，而同一次跑里
  `$8000–$9FFF` 整窗有 **2,529,626** 笔写（图形窗口本就可写）⇒ "表没被改"是定点监测出来的，
  不是窗口性质推出来的；本批结论不依赖它。

### ③ 变异电池 15 条（漏抓 0）与两条方法论结论

· 被抓 9／按设计空变异 5／演示 1／漏抓 0；全部变异走开关（不改文件 ⇒ 无 patch 锚点与 sha 还原问题），
  各条互不写文件 ⇒ 8 并发，整跑约 2.5 分钟（此前串行 15 条要 12 分钟）。
· ★**(a) 摘判据条必须与正向条配对着读**：MA8（未登记站检测恒假）／MA9（unres 检测摘掉）在干净基线上
  是**构造性空变异**（基线本就 0 笔未登记／0 笔 unres，摘与不摘 stdout 逐字节相同）；真正证明检测器
  有牙的是"造出对象"的 MA5（造出未登记站→C2 红）与 MA12（造出 unres→C1 红）。
· ★**(b) MA15 直接演示危害**：同一处反解缺陷，配检测器时 C1 红；同时摘掉检测器后 C1 不再红
  （缺陷仍在，只是不可见）⇒ 摘判据条一律不计入证据。

### ④ 本批自纠九条（证据文 §10，脚本缺陷与结论同等入册）

1. 填充轮签名首版用"指令紧邻"当同轮判据 ⇒ 循环内每写字节走 3 条指令，紧邻永不成立，`同轮=0`
   是**退化判据**不是读数；2. 二版残留恒假条件 `(value&0)`，再查发现跨段腿结构上无样本；
3. C3 分母误把填充写入算进"领域可判定"（口径混层）；4. 地址打印两种错法（`"$"+addr` 出十进制、
   `"$"+hex2(addr)` 出 `$0x423`）；5. C5c 首版漏钉一个未到达站而判红（判据暴露人的疏忽，改钉值不改判据）；
6. 注释块被 patch 弄出重复行（锚点没覆盖整块）；7. 电池 v1 变量 `_` 被返回码覆盖致崩＋MA8/MA9 期望
   写错导致误报"漏抓 2"（**期望写错的电池比没有电池更坏**）；8. 首版 `--json` 只落 W 事件、链3 的 G
   证人进不了事件流（补上后 stdout 逐字节未变：主窗 `a8c5dc19`／全带 `fe6b9190` ⇒ 电池结论原样成立并复跑确认）；
9. **会话操作两则**：`pkill/pgrep -f` 的模式匹配到自己这条命令行（同一条命令里另有裸文件名）
   把 shell 杀了两次；`NODE=.. && setsid nohup "$NODE" .. &` 里 `&` 把赋值吞进后台子 shell ⇒
   三条长跑静默失败、stdout 只留一行 nohup 报错。**长跑启动后立刻核"进程数＋文件首字节产出"。**

### 下一步（P5b43 候选，按优先级）

1. **链式推进站与表装载站的到达条件**（`ph$194c8`／`ph$1f2f5`／`ph$1f468` 本带零样本）⇒ 需换带取证；
2. **装载触发条件**：什么命令序列走到 `record_pair_fetch_92d5`（P5b41 只见 `cmd_pack_spawn_8fa9@ph$18fac`）；
3. 页填充扫描的页范围由谁决定（f4 这次起始页 `$07`、段数 6，来源未取证）；
4. `ph$08204` 无条件到站钩（P5b40 留的 f42239／slot2 缺 STA 腿：跨帧界还是抢占改 X）；
5. 其余旧开放项照旧：`$19` 写手名册、tape 哈希钉、`$E0 bit4` 手柄来源（与"bit4 控制快慢道翻转"
   两条结论不得合并）、`selector_static.js` 的 `tax`/`tsx` 勘正未回改共享模块。
· 纪律不变：R-MOVE-2 仍不命名、`Game::tick()` 不连、Rust 领域 crate 零改动、sabotage 零改动零 stage。

### 站点发布状态（12-12 再补记：上一段「没验的＝真浏览器渲染」已补做）

· **结论一句**：线上试玩在真 Chromium 里能装载、能推进、能玩——不是只有 DOM 桩级冒烟了。
· 跑法（仓库外，不入库）：`~/.cache/ms-playwright/chromium-1243/.../chrome` 作 executablePath ＋
  `/tmp/swdrive` 里 `npm i playwright-core@1.53`，直接驱动线上 URL。
· 读数（两轮独立跑一致）：装载后 `#status` 由 `frame=22`→`77`（`state=boot`，rAF 在推进）；
  点 `#btnAuto` 后 `state=playing`、`SCORE 1`→`3`、`frame=219`→`274`；canvas 840×576
  非黑像素 **19.22%**；boot 截图与 playing 截图不同像素。画面可见真精灵（持剑武士）、地面、灌木、
  `SCORE/LIVES/HIGH` 字体与 `AUTO ON` 态。
· ★**方法学一条（比读数更值得留）**：`chrome-headless-shell --screenshot` **不泵 rAF 也不能送键**——
  用它连拍 3 s／12 s／25 s 三张逐字节相同、`frame` 恒为 1。这组"三张相同"是**方法失效的证人**，
  不是"页面静止"的证人；要验动画/交互必须走 CDP（playwright-core 即可），别拿 `--screenshot` 的
  静态图当渲染证据。
· 全量请求只有一条 4xx：`https://zongwave.github.io/favicon.ico`（个人站根目录无 favicon，
  与 swashbuckler 无关；且三轮里只有一轮出现两次、另两轮为 0——浏览器对 favicon 的请求本身不稳定）。
  补 favicon 属可选优化，未经用户点头不动。
· **仍然没验**（不得由上面这条推广）：真键盘输入的手感（只测了 AUTO 反射 bot）、WebAudio 音效在
  真实设备上的表现、逐帧正确性（本作无可运行 golden，见个人站 `26612bc` 的口径说明）、
  触屏控件（未模拟 `pointer:coarse`）。
· 顺手复核两件：① 卡片／驿站／导语线上与本地逐字节一致（个人站 `26612bc` 本地==远端；
  驿站线上==`origin/main:index.html`）；② `.../retro-rewind/swashbuckler_js/` 短链 404 **是设计如此**——
  `.github/workflows/pages.yml` 只为 `doubledragon_js`／`sabotage_js` 生成旧短链兜底跳转，
  Swashbuckler 的规范 URL 就是 `/retro-rewind/implementations/js/games/swashbuckler_js/`，
  不要为此"修链接"。


## 第二十三段（本批＝P5b43 未到达清单的断口定位；远端 40b0789，本地 9e258d7）

① 本批答完的问题＝P5b42 留的"四个未到达站各自断在哪一条分支上"，四链各自立证人（链1 声明点逐条走查／链2 走向计数／链3 门控字节写入史＋名册＋表读数／链4 定点干预）。新量具＝`tools/station_guard.js`（新建，未动已发表工具）。基线读数（main 10/10、full 10/10、smoke 只判 4 条其余 OBS＝样本 0 就是空判据）：断点 R1 `未满足@ph$19493`／R2 `未满足@ph$1f2ed`／R3 `未满足@ph$1f45c`／R4a-b `入口零执行@ph$18e86`；走向 `ph$19493 [0,788]`、`ph$1f2ed [1,0]`、`ph$1f3fd [1,0]`（恒取✔＋死壳证实）、`ph$1f450 [1265,1]`、`ph$1f454 [0,1]`（死壳恒不取✔）、`ph$1f45c [1,0]`；门控位"写后为 1"逐笔 `$0034` bit0/2/4/7 全 `[0,2536]`、`$0035 bit6 [0,12]`、`$063f bit7 [10,9]`；写入笔数 `$0034 2536／$00f1 15763`，unres 逐地址 0；表读数 `TBL-94E4[1]=0x0c`、`TBL-959E[0]=0x00` 两路证人一致、镜像失配 0。② 四个断口的结论：**R1 断在 `$34 bit4`**——本带 `$0034` 全部写入值这四个位均为 0 ⇒ `and #$5` 恒 0 ⇒ `ph$19499 beq` 恒取 ⇒ 自置支 `ph$1949d ora #$10` 从未执行；另一来源 `ph$1f444 ora $f47d,X` 里 X=`$0434`=0 且 `ROM phys$1f47d[0]=0x00`（表项 6,9,10,11,14,15 才带 bit4）⇒ **本带结构上无法置位**，`$0434` 非零来源仍是开放项；R2 断在 `$35 bit6` 的 BEQ 恒取早退；R3 断在 `$0422==0` 的 BEQ（cmp/beq/bcc 三分支，站点只在 `$0422>` 表值时到达）；R4 断在例程入口零执行（宿主为何不调用＝本批不答）。③ 七个干预档各 6/6 PASS、两跑逐字节相同，每档钉"到站多重集＋**到站首帧**＋注入次数＋自环保护计数"：`s1-station`（bit4＋bit2）R1×1 f3246、`ph$194b4` 自然转 6893 圈后放行；`s2` R2×1 f1416；`s3-hi`（`$0422=0x13`＞表值 0x0c）R3×1 f2700 **写前 0x13→写后 0x0c＝表装载动态直证**；`s3-lo`／`s3-eq` 到站 0 ⇒ 三分支正反样本齐；`s1-entry`（只给 bit4）到站 0——冷支进了（`ph$19493 taken=1044`）但走到 `ph$194c0` 的 1035 次全被 beq 跳走 ⇒ bit2 缺失是眼前拦路者（同跑保护跳出 2066 次＝该档已把程序带进非正常状态，只当断口证人；★`ph$1949d` 自置支本档没走到，不得拿它解释 2066）；`@times0` 反例档（注入 730⇒到站 73、loopGuard 142）钉住"重入自造扰动"，★不当中性证据。★候选 idiom 勘正登记（**本批未改 idiom 文件**）：`scene_init_seq_f3df` 现注"`$0422<$94E4[Y]` 时更新"与动态不符，实为仅当 `$0422>$94e4[Y]` 时到站，待另批回改。④ 变异电池 14 条：被抓 11／按设计空变异 2／只登记 1／异常 0。★两条自纠比读数更值得留：(a) MA04（escape 侧当到达）期望首版写"走向钉 C3b 必红"，实跑 C2 红、C3b 绿，机制解释成立（走向按 (ph,side) 计数，与取哪侧无关）之后才改期望；(b) MA11（注入点后移到分支之后）首轮**漏抓**——到站次数不变、只把首帧从 f3246 挪到 f3232 ⇒ 只钉多重集的 C9 对"干预时机"整类变异没有牙，加首帧钉后才被抓。**一条看起来很强的判据可以整类失效。**⑤ 交付跑 20 次全用最终工具字节（smoke×2／main×2／full×2＋七干预档×2），每档两跑 stdout 与 jsonl 逐字节相同；★补丁不改基线：本批工具先后落过两处判据改动（干预档下基线钉降 OBS；C9 加首帧钉），改前与改后的 `smoke_a`／`main_a`／`full_a` 逐字节相同（main sha `132fb4252eca…`）⇒ 基线证据不必因判据变严而重录，也说清"判据是后加的、读数不是事后凑的"。入库件 sha 见 `evidence/p5b43_checksums.txt`（44 行，jsonl 不入库只记 sha）；自纠十一条在证据文 §7（静态走查 `&0xffff` 截物理址⇒66,150 条假反常；表读数不得在启动态取（`$959e` 启动态 126、运行态 0）；census 的 mn 大写而 `SS.dec().mn` 小写；C2 判据首版误写 `start===to`；R3 漏声明 `ph$1f3fd` 与注入点 `ph$1f456`；断点两类语义混写；`PIN` 缺 smoke 键＋const TDZ；注入缺省改单发；干预档基线钉降 OBS（设计内 FAIL 与真失配混进同一退出码＝把判据信用花掉）；C9 只钉多重集不够；会话操作两则）。⑥ 本批不证明：不证四个站的玩法语义；不证别的带／盘／槽位窗口；不证 `mode4_gate_8e86` 的宿主为何不调用；干预档不证原程序会自己走到那里；窗口级证人≠读表时刻证人；census 不含 `($4),Y` 间址别名（名册数≠写入笔数）。⑦ 下一步 P5b44 候选（按优先级）：R3 装载的**触发条件**（什么命令序列走到 `record_pair_fetch_92d5`；P5b41 只见 `cmd_pack_spawn_8fa9@ph$18fac`）；`$0434`（表索引）非零来源；`mode4_gate_8e86` 的宿主与调用条件；页填充扫描页范围由谁决定；`ph$08204` 无条件到站钩（P5b40 留的 f42239／slot2 缺 STA 腿）；旧开放项照旧（`$19` 写手名册、`$E0 bit4` 手柄来源与"bit4 控制快慢道翻转"两条结论不得合并、`selector_static.js` 的 tax/tsx 勘正未回改共享模块）。⑧ 同批旁支两件（不属取证线，登记防重做）：领域线 sub-agent（Bacon）的 **P5c16 golden 数据审计链**已独立复核后入库（远端 734143e：`golden_audit.rs`＋`golden-manifest.sha256.txt` 23 pinned／2 unconsumed＋`examples/regen_golden_manifest.rs`＋23 条测试；复核算法＝python 独立重算 23/23 sha 与字节数、独立数读者 helper 得 24 与 `CHANNELS` 相等（正则须允许数字，只写 `[a-z_]*` 会漏 v2/v3 三条）、`--check` 退出码 0、`cargo test` 16 套件 218 passed／0 failed、clippy 零警告）；★其复核查出的残余缺口已写进 `specs/gamediff/README.md`——清单本身仍是手写的，类③ 只兜得住"审计目录里冒出一份新 .jsonl"，若新增读者指向审计目录之外或别的扩展名会**静默地**不受审计，候选修法（另批）＝编译期源码扫描／`include_str!` 汇总 helper 名单。个人站版面导语已按用户口径改为平实陈述并 push（zongwave.github.io `3d9da53`，线上复验）。本段纯追加、零删除；纪律不变：R-MOVE-2 仍不命名、`Game::tick()` 不连、Rust 领域 crate 除 Bacon 的审计通道外零改动、sabotage 零改动零 stage。

- 【2026-12-12 · P5b44 装载触发条件取证（本批＝P5b43 开放项「什么命令序列走到 record_pair_fetch_92d5」，远端 7af47c8）】① 结论（静态＋动态各立证人，工具＝新建 `tools/loadtrigger_chain.js` 字节冻结件 sha `e438d9ecb13a…`，内含 `PIN` 表五档钉值）：`script_cmd_dispatch_8f18` 第一条指令就是 `jsr $92d5` ⇒ **进入派发必然先同步一次 `$2B:$2C`**（各带"派发口装载数＝派发激活数"且单次激活内恰 1 次：main/full 3/3、adv 7/7、bot 5/5）；另有 5 站宿主直调（full 带 `ph$188f0` 3511 次 ⇒ 装载语义是"宿主每路过一次就把 `$2B:$2C` 重新同步到游标当前指向的记录对"，**不是一次性取记录**）；带内命令来源只有 4 个派发站（其余 13 站 0 命中＝本批带没走到）；`op→表槽→落点`三层（ROM 表值预测＝`jmpi` 时刻 `$29:$2A` 操作数＝实际落点 PC）逐条一致（main 3／adv 7／bot 5）；`jsr $9039` 入口全部落在 handler span 内（adv 7 激活 → 5 入口，站点计数＝入口计数）。静态硬事实：`jsr $92d5` 恰 6 站／`jsr $9039` 恰 3 站／`jsr|jmp $8f18` 恰 17 站；`record_pair_fetch_92d5` 体 20 条逐字节合、体内零分支；派发向量表是**一张连续 30 槽表** `$8f6d…$8fa8`，所谓"高表 TBL-8FA5"＝同表尾两槽 `$8fa5/$8fa7`（`op=$80/$81` 走 ASL 进位支），首出表槽 30（`op=$1e` 读到 `$8fa9` 代码首两字节 `a2 00`）。② 读数（五档全 PASS；smoke 400 帧只判 4 条、7 条 OBS＝样本 0 就是空判据）：main 6000 装载入口 36（普通站 33＋派发口 3）／full 60000＝3516（3513＋3）／adv＝16（9＋7）／bot＝50（45＋5）；指针独立复算 3516/3516 与体内两条 `lda ($29),Y` 实际地址零失配；X 进出守恒反例 0；`$0422/$0423` 写手全反解 `UNATTRIB=0`、`反解不出={}`（含 `($4),Y` 间址）；五档两跑 stdout 逐字节相同。③ ★本批最有价值＝电池跑两遍逼出的两条**电池侧**勘正（首遍全文入库 `evidence/p5b44_battery_out_run1.txt` 以保留判读来路）：(a) `--mv-vec30` 首版与基线逐字节相同＝构造性空变异——该开关强制低表扫描项数 30，而本批已把表勘正成 30 槽、声明本身就是 30 ⇒ 强制值≡声明值，于是降为 VACUOUS 不计入证据；**教训＝变异开关指向的常量一旦被勘正，开关必须跟着重新推导，否则它会在"错误被修好"那一刻悄悄失效而账面看上去仍有证人**；项数声明这条腿现存证人只有 MB06，"30 槽"这个事实的证人是 ROM 逐槽实读＋首出表槽读到代码字节。(b) EMPTY 判据首版拿带 `--dump-pin` 的交付档当基线，而 `PIN[...]` 首行只在带该开关时才打印 ⇒ MB12/MB13 必然差首行、被误报成"空变异不成立"；改成电池现跑一份未变异基线并两侧同口径剥行，两条随即回到按设计空变异；同一条自检还差点把干净基线判脏（工具总计行本身写着"不参与 PASS/FAIL"，拿整词 `FAIL` 判脏必假红 ⇒ 只认行首 `[FAIL]`）。第二遍 19 条＝被抓 10／按设计空变异 2／构造性空变异 1／只登记 6／异常 0，被抓的 10 条共点亮 12 次判据红（C1×4／C2×3／C2b×2／C3×1／C5×1／C7×1），钉值 C10 伴随变红只登记不算独占证人；十条"被抓"的判读在两遍之间一字未变。另十条判读勘正见证据文 §5（栈字节序 `sp+1=lo/sp+2=hi`；JSR 站＝`physOf(retLog-2)`；`ph$18f18` 同址双身份⇒复合挂点；`jmpi` 预测须从 `op` 重算表址并走 `romByte`；低表 30 槽不是 26（首版据此把 adv 的 `op=0x1b` 报成"表外 op"＝假发现）；`parseInt("$8819",16)=NaN`；"栈深＝派发层数"是未证假设⇒换 `e.peer` 栈槽绝对地址快照；空判据降 OBS 不占退出码）。④ 本批不证明：不证 `op` 的玩法语义；不证取回的记录被下游怎样使用（`$2B:$2C` 的消费属记录流链 P5b38/40）；不证 `ph$188c9` 与 13 个未命中派发站不存在；表外 `op≥$1e` 无动态样本（`inRoster` 现在只是防线不是证人）；`op` 值域只覆盖 8 个取值（`0x1a/0x1c/0x1d` 全带 0 命中）；`writerOfFetch` 是最近写手不是全序配对；不证别的盘／别的窗口。⑤ 纪律照旧：R-MOVE-2 不命名、候选派发模型措辞不动、`Game::tick()` 不连、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未改、sabotage 零改动零 stage（`git diff --cached` 命中 0）。⑥ 下一步候选（P5b45，按优先级）：`$0434`（表索引）非零来源；`mode4_gate_8e86` 的宿主与调用条件；`scene_init_seq_f3df` idiom 方向勘正回改（另批带正反样本）；页填充扫描页范围由谁决定；`ph$08204` 无条件到站钩（P5b40 留的 f42239／slot2 缺 STA 腿）；`$19` 写手名册；`$E0 bit4` 手柄来源（与"bit4 控制快慢道翻转"**不得合并**）。⑦ 旁支（防重做）：个人站版面按用户口径再改一轮并 push＋线上复验——zongwave.github.io `04c8fa8` 标题改「经典游戏复刻 · JS Rust」、导语直述"AI agent 长程任务：读反汇编→提规则→写实现→golden 对拍，每批验证一条"，去掉"每款游戏都是…"句式与修辞；Swashbuckler 试玩链接线上 200 可达。本段纯追加、零删除。


## 第二十五段（本批＝P5b45 表索引 `$0434/$0435` 的写入谱系与值域；远端 b98d49b，本地 a4906c1）

① 本批答完的问题＝P5b43 留的开放项"R1 的 `$0034 bit4` 候选来源 `ph$1f444 ora $f47d,X` 里 `X=$0434` 这个索引从哪来、能取什么值"。工具＝新建 `workshop/tools/idx434_forensics.js`（不动任何已发表工具；`PIN` 表五档钉值已填）。**结论：`ph$1f444 ora $f47d,X` 在合法索引值域内不可能置 `$0034 bit4`**，三条独立证据——(a) `$f47d` 可信长度 3（定界来自下一条已证例程入口 `ph$1f480 @recordbuf_drain_f480`，不是猜的），三项 `0x00/0x80/0xc0` 全不含 bit4；(b) 索引值域 `[0,2]` 与带无关：完整形态写手名册 `$0432` 8／`$0433` 2／`$0434` 3／`$0435` 6＝19 站，逐站 opcode＋寻址形态＋例程归属＋取值来源逐条反汇编核对（`inc` 前 `cpx #$2/bcs`、`dec` 前 `beq`；第三条 `$0435` 装载站 `ph$1f50a` **站前无前置钳位**，靠紧随 `cmp #$3/bcc→sta #$00` 回绕 ⇒ 走到该支路会先写出中间值 3，已登记成 C4 真红的预测）；(c) 带内 106（main/full）／1287（adv）／866（bot）次**读表时刻**读数：`X≡当下 $0434`、表字节 `≡ROM[$f47d+X]`、`$34` 写后值 `≡(旧值∧$3f)|表字节`，失配 0、`X>2` 读数 0。结合 P5b43（自置支 `ph$1949d` 本带从未执行）⇒ **R1 的两个已知候选来源在这条带上都落空**；只推进到"两个候选都不是"，**没有**回答 bit4 究竟从哪来。

② 读数（五档两跑逐字节相同；main/full/adv/bot 各 **9/9 PASS**，smoke **7/7＋2 OBS**）：逻辑笔数 main `2/3/3/3`（总线原始 `2/3/4/3`、RMW 合并 1）、adv `7/3/2/3`（原始 `11/3/2/3`、合并 4，全来自 `ph$18427 dec $0432,X ×4`）、bot `2/2/2/3`、full 同 main；五档反解不出全 0、名册外写手 `{}`、未声明间址写手 `{}`、越界笔数 0；间址别名只有 `ph$1fd7b sta ($4),Y` 一条、五档都只在 f4 一笔、写值一律 `0x00`；带内真执行的直接写手站 main/full 7、adv 6、bot 5、smoke 3，与其余 11 站零执行合起来正好 19 站；adv `ph$1f4a3 taken=288/fall=1287` 与"入口 1575 − taken ＝ `ora` 样本 1287"逐档吻合；main/full 带内 `$0434` 只被 `ph$1f4e6 inc` 改过一次（f1478 `0x00→0x01`），adv/bot 恒 `0x00`。

③ ★口径发现（本批最有价值之一）：已发表 `decayreach_static.census()` 的 F 表**缺 14 个 opcode** ⇒ `$0432 7→8`、`$0433 1→2`、`$0434 1→3`、`$0435 3→6`；`$0034/$0035/$003c` 差集为空（**P5b43 不受影响**），但 `$003d 1→2`、`$063f 14→15` ⇒ **P5b43 的 C8 钉值对这两个字节不完整**，登记为开放项、本批不改已发表工具。这条不是"静态多找几站好看"：main 带里 `ph$1f4e6 inc $0434`（f1478）与 `ph$1ee59 sty $0432`（f1769）**都真执行过**，census 口径会把它们报成名册外写手（变异 MB01 正是这样被抓的）。★RMW 口径：一次 `inc` 在总线留两笔写，按 `(帧,ic,写手)` 合并、取最后一笔为逻辑写入值，`rawW/rmwExtra` 一并入 `PIN`——合并在总线上有痕迹，不能悄悄发生。

④ 变异电池 13 条＝被抓 8／按设计空变异 0／只登记 5／异常 0（被抓 C3／C5／C4／C1+C2／C1／C8／C6／C9）；★`MB09`（摘逐笔写入史）里 C3、C4 都不红（退化成空集判定，正是 §8.1 那类假绿），**唯一变红的是 C7 钉值对拍** ⇒ 钉值这条腿自己的证人；C7 伴随红 7 条只登记，不作为任何一条变异的主要证人。填钉前后同档 stdout 只差 C7 那一行与总计行、读数一字未动（⇒ 填钉不是改判据，只是给已有读数上锁）。

⑤ ★判读勘正九条（证据文 §8）：`parseInt("$0432",16)=NaN`（P5b44 §5⑥ 同型第二次）使派生计数全归键 `NaN`、`gwUnres/vBad` 静默清零 ⇒ **C3 与 C4 双双假绿**，是读数长得"还算合理"（`{"$0000":7}`）才没被立刻发现；C2 的打印不看判定结果（**由电池 MB04 抓出，不是由阅读抓出**）⇒ 判据打印与判定必须同源；`rawW/rmwExtra` 只赋值从不打印 ⇒"合并不是悄悄发生"原本没有证人（另 `rawW` 键为十进制须走 `hex4`）；`[S5]` 印 `@undefined`；`vBad` 首版写在间址 `continue` 之后 ⇒ 间址别名不过值域判据；第三条装载站 `ph$1f50a` 原不在账上；`--mv-xlate` 构造性空变异 ⇒ 连开关一起删除、改建复算趟 `--mv-lateidx` 并留机械证人（`ph$1f444` 执行前后 X 变化 `0/106`、`0/1287`、`0/866`）；电池打印串少一个参数跑到最后才崩（判读丢失＝这批没跑）；`pkill -f <模式>` 会匹配自己所在 shell。

⑥ 本批不证明：不证 `$0434/$0435` 的玩法语义；不证 `bit4` 在别的盘／别的窗口会不会被置起（值域不变式只覆盖直接形态名册，间址别名取值只有带内动态证人）；不证 `ph$1f49f` 四路派发由 `$E0` 的哪一位决定，与"bit4 控制快慢道翻转"那条已证结论**不得合并**；不证 `$0432/$0433` 的值域（带内被 `attract_screen_init_ee28` 写成 `0x04`，未声明任何不变式）；不证回绕支路在真实游戏里是否走到（五档 `ph$1f512` 执行 0 次）；名册数≠写入笔数。

⑦ 纪律照旧：R-MOVE-2 不命名、候选派发模型措辞不动、`Game::tick()` 不连、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未改、sabotage 零改动零 stage（`git diff --cached | grep -c sabotage` ＝ 0）。

⑧ 下一步候选（P5b46，按优先级）：`census()` F 表回改＋P5b43 C8 钉值重录（本批已把缺陷与影响范围逐字节量化，回改有明确验收：`$003d` 1→2、`$063f` 14→15 必须复现）；`mode4_gate_8e86` 的宿主与调用条件；`scene_init_seq_f3df` idiom 方向勘正回改（另批带正反样本）；页填充扫描页范围由谁决定（本批只观察到 `ph$1fd7b`（已证 idiom `page4_fill_shift`）在 f4 把 `$0432–$0435` 一起写成 `0x00`，"页范围由谁决定"仍开放）；`ph$08204` 无条件到站钩；`$19` 写手名册；`$E0 bit4` 手柄来源（与"bit4 控制快慢道翻转"**不得合并**）。本段纯追加、零删除。
## 第二十六段（本批＝P5b46 写形态表 `census()` 的回改与影响面量化；远端 f8fa44c，本地 ac443fa）

① 本批答完的问题＝P5b45 留的开放项「`census()` 的 F 表回改＋受影响钉值重录」，验收由 P5b45 预先写死（`$003d 1→2`、`$063f 14→15` 必须复现），本批复现。工具＝新建 `tools/censusdiff_static.js`（纯静态零机器启动，约 2 秒一跑；只审计与验收，不改表）。正确的写形态集合不手写清单：对本仓库 `core/cpu/mos6502.js` 的 SPEC 逐 opcode 解码反查，助记符 ∈ {STA,STX,STY,INC,DEC,ASL,LSR,ROL,ROR} 且非累加器/隐含形态 ⇒ 恰好 39 条；旧表 29 条审计成 吻合 25／非写条目 4（`0x0a/0x1a/0x3a` 为 len1 死条目、★`0x1c` 记 `INC absX` 而解码器是 `nop $xxxx,X` len3＝会真出站）／标签错 0／缺失 14。★两套独立推导相等（C2）：解码器推导 39 项 ≡ P5b45 手写的 WF 表 39 项，两侧差集 0、mn/md 不符 0——来源不同，不是同义反复。

② 影响面（20 个已发表调用点，三口径＝全量形态命中／已证 spans 且指令边界对齐／再按 WRC 词表筛）：已证对齐名册在 12 个地址变宽共 **51 站**、移除 0——`$29+9`／`$2A+12`／`$0E+1`／`$3D+1`／`$F1+3`／`$0422+1`／`$0423+16`（16 站全为 `inc $0423`，分布在脚本/记录族）／`$0432+1`／`$0433+1`／`$0434+2`／`$0435+3`／`$063F+1`；另 8 个地址名册一条不变、只有全量数变（`$bf` 连全量都不变，`bfreach_static` 回改前后 stdout 逐字节相同＝「补表没动 `$BF` 那套判定」的正面证人）。★**名册变宽不等于真执行过**，51 条新站一条都没做动态归属；本批补全的只是「静态上谁有资格写」这句话，此前它少算了。

③ ★`0x1c` 假形态兑现规模：全 ROM 出现 1664 次（操作数落零页 190 次），在审计的 20 个地址上实产 8 条站点（`$003c` 5＋`$000e` 3），全部落在「未落在已证 spans／未对齐」桶 ⇒ 没有已发表结论建在它上面，但确实抬高了 `$003C/$000E` 的全量数；回改前自证跑（`evidence/p5b46_prefix_a.txt`）6/7 PASS 且唯一红在 C7「假形态站点必须为零」。

④ 钉值重录：`station_guard PIN.{full,main}.census` 11 项（33/25/68/7/27/6/19/8/2/3/15）；`idx434 PIN[*].{censusCnt,diff,ediff}` 五档（censusCnt `7→8/1→2/1→3/3→6`、四地址 diff 清空、`$003d` census `1→2` 与 `$063f` `14→15` 且差集清空）。★动态读数一字未动的证人：交付跑 30 次全 rc=0、15 对两跑逐字节相同、与已发表 `p5b43_*/p5b45_*` 逐档 diff＝sg 每档只差 2 行、idx 每档只差 5 行（全是 census 派生行），走向／到站多重集／首帧／注入次数／写入史／间址别名／RMW 合并／表读数一条都没进 diff。口径澄清入档：`station_guard PIN.census`＝全形态命中数、`idx434 PIN.ediff.census`＝已证对齐口径，同名不同径，本批分别重录未互换。

⑤ 一处语义注意：`$002A` 新站里的 `ph$09e91 rol $2a` 落在已证 idiom `fixed_point_mul_dispatch`（R-MOVE-1 数值内核 `$9E38`）体内：`$9E67 lda $0316,Y→$9E6A sta $29→$9E70 sta $2a→$9E8F asl $29→$9E91 rol $2a` ⇒ 同一段零页在运动内核里被复用成乘数寄存器，这条 `rol` **不是**「流指针被写新值」；只标注事实，不改 `streamptr_static` 分类与任何指针结论。

⑥ 量具五条自纠（比读数更值得留）：状态判据首版拿等式核对反推、回改后立刻退化成两可（旧表从活文件重新解析＝自己和自己比）⇒ 改正面判据「当前表键集与 mn/md 声明 ≡ 解码器推导表」；`--expect=unfixed` 首版被静默忽略（ARGV 只认空格分隔写法）退化成 `fixed` 造成假红 ⇒ 两种写法都收＋未知值抛错；`[S5]` 首版拿全量数比已证对齐数造成假不符；`C7` 首版恒真（判定读 `e.len` 而 len 从没写进那条记录 ⇒ 过滤后永远空集，修好立刻报出 8 条）；`[S3]` 新列改取解码器推导表而非当前表 ⇒ 回改前后两份档案 `[S3]` 段逐字节相同（cmp 过）而状态行/分类数/`[S8]`/C1/C4/C7 各自不同。

⑦ 变异电池 10 条＝CAUGHT 5／THROW 3／REGISTER 2／不符合预期 0，本批不设 EMPTY 条目：BA01 `add1c` 打红 C1,C4,C7（同时证明被删的错标签真的在做事）／BA02 `mislabel` 打红 C1,C4（站点身份键含 mn）／BA03、BA04 `dropop 0xee`／`0x8c` 各打红 C3 且地址集不重叠／BA05 回改后仍声明 `unfixed` 必红／BA06、BA10 摘判据类只登记。基线冻结件 `evidence/p5b46_decayreach_static_F_pre.js`＝commit `393d7a8` 里 `const F` 块逐字节拷贝（回改后 `git show HEAD:` 取到的已是新表，电池与交付档都吃冻结件、不依赖 HEAD）。

⑧ 本批不证明：不证 51 条新站任何一条真执行过；不证 `$29/$2A/$0E/$0423` 新增站与任何玩法行为有关；不证回改改变了任何已发表结论的对错（动态层读数一条未变）；不证解码器 SPEC 本身正确（两套推导相等只排除手写漏项、不排除共同上游错误）；不证 `census()` 覆盖 `($4),Y` 间址别名；不给 `$0423` 的 16 条 `inc` 站做任何派发／时机结论。★新增开放项＝`$0423/$F1/$29/$2A/$0E` 共 42 条新增静态站的带内执行归属（本批只给「有资格写」；`$0423` 的 16 条 `inc` 站最值得查，与记录游标语义直接相关）。开放项照旧：`scene_init_seq_f3df` idiom 方向勘正回改、`mode4_gate_8e86` 宿主、`$19` 写手名册、`$E0 bit4` 手柄来源（与「bit4 控制快慢道翻转」**不得合并**）、页填充扫描页范围由谁决定、`ph$08204` 无条件到站钩、golden 读者集合变编译期事实。⑨ 纪律照旧：R-MOVE-2 不命名、候选派发模型措辞不动、`Game::tick()` 不连、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未改、sabotage 零改动零 stage。本段纯追加、零删除。

## 第二十七段（本批＝P5b47 新增静态站的带内执行归属；远端 ebbef2c，本地 3bda6a7）

① 本批答完的问题＝P5b46 开放项「51 条新增已证对齐站里，$000E+1／$0029+9／$002A+12／$00F1+3／$0422+1／$0423+16 共 42 站到底执行没有」。工具＝新建 `tools/stexec42_forensics.js`（不动已发表工具；名册从冻结快照 `p5b46_census_snapshot.json` 推导＋逐站字节自检；PIN 五档钉值已填）。**结论＝12 站至少在一条带执行过、30 站五档全零**。★`$0423` 游标的 16 条 `inc` 站只有 3 条执行过且各 1–2 次，`cmd_next_92c6` 站五档全零 ⇒ P5b46 的「脚本/记录族有资格写游标」在观测带内几乎从不被走到，**名册宽窄与游标推进频度是两回事**。② ★内核倍率直证：以 d≠0 激活为窗口统计 `ph$09e91 rol $2a`——main 962 窗／full 1152／adv 1634／bot 5946 **全部窗口值恒等于 8、窗外孤 rol=0**（常数由逐窗口读数导出，工具不写死；smoke 内核零激活＝OBS）⇒ P5b46 的语义注意「同段零页在运动内核里复用成乘数寄存器」拿到带内直证。③ 链2 每站窗口内总线写＝执行×因子（RMW 2／写形态 1）失配 0；链3 逐形态 pre/post 不变式违例 0（LSR 含 C≡pre&1，ROL/ROR 用执行前进位）。④ ★链5＝census 局限拿到带内正面实例：六地址钩外写逐笔回看反解、未反解 0；名册外写手＝`ph$1fd7b sta ($4),Y`（五档只在 f4 一笔，与 P5b45 吻合）＋`$000E` 上 `ph$0b43a/0b4a0/0b4bf sta $8,X`、`ph$1d203 sta $4,X`（**ea 依赖运行时 X 的零页变址写**，adv/full/bot 成规模）——数据相关变址目标原则上不在静态写形态名册能力内，此前这类别名连名字都没有；★新增开放项＝该变址写手族的宿主归属（谁在用 `$0008+$X` 当滑动窗口写 `$000E`）。⑤ 交付 10 跑（五档×两跑）全 rc=0、每档两跑逐字节相同、五档 C7 钉值失配段 0（C7 口径：任何 `--mv-*` 在场自动降 OBS——钉的是基线世界，变异跑不在钉值域内，电池主证人集合因此保持精确）。⑥ 电池 9 条＝CAUGHT 4／THROW 1／REGISTER 3／VACUOUS 1／BAD 0；★`--mv-ratiorewrite` 在设计阶段就预见是真值 8 的构造性空变异（P5b44 vec30 教训的前瞻应用）按 VACUOUS 登记，C4 对常数正确的真证人是逐窗口恒等＋孤 rol 为零。⑦ 量具九条自纠（证据文 §7）：全角括号；`const` 计数器 ++；站点钩首版没置钩窗口标记致 C2 全线 `wIn=0` 假失配；快照 `state` 是中文描述；**C2 跳过条件松一格少一条腿**（`exec===0 continue` 使 dropexec 判 OBS 不判红，改 `exec===0&&wIn===0`）；C5 empty 掺 mv 开关；★电池首版 rolskip 拿全局奇偶跳→每窗 16 跳 8 窗口退化单值＝变异自身没牙（改按窗口奇偶跳才被抓）；VACUOUS 探测器拿原始字节比误报措辞差（比较对象应是判据集合 tag+id 剥消息与钉值行）；钉值两侧同规则化简（只记非零/非 null）。⑧ 本批不证明：30 条零执行站≠不存在（只说这五条带没走到）；「inc 执行过」≠「游标按此前进」（配对属 P5b44 链）；8:1 比值≠循环体结构证明；不证跨指令进位链语义；不给任何站做派发／时机结论。开放项照旧（`scene_init_seq_f3df` 勘正、`mode4_gate_8e86` 宿主、`$19` 写手名册、`$E0 bit4` 手柄来源不得合并、页填充扫描页范围、`ph$08204` 到站钩、golden 读者编译期事实）。⑨ 并行线（防重做）：领域线 Bacon 的 P5c17 在做（Part A 证据需求清单＋候选2「golden 读者集合变编译期事实」已见其自报接近电池阶段，交付后主 agent 独立复核）；sabotage 线 agent（tmux apple-87）已收共享工作区安全 push 规程（`~/wzong/howto_git_push_apple.md`：只 add 自家文件＋fetch+worktree cherry-pick＋blob 比对，禁 pull/rebase/force）。⑩ 纪律照旧：R-MOVE-2 不命名、`Game::tick()` 不连、golden／idiom／契约／通道四件一字未改、sabotage 零改动零 stage（命中 0）。本段纯追加、零删除。


## 第二十八段（本批＝P5b48 `$000E` 写手账＝变址别名站的宿主归属；远端 e32c4c5，基线 origin/main 1867afd；本地 main 未推进＝本批改走临时 worktree 私有 index 提交，见 ⑩）

① 本批答 P5b47 开放项「`$000E` 上 `sta $8,X`／`sta $4,X` 这族数据相关变址别名站是谁在用、`X` 从哪来、是不是滑窗踩脚」。**答＝那句猜测被否证**：三条 `sta $8,X` 站（ph$0b43a／ph$0b4a0／ph$0b4bf）宿主全是 `record8_load_recenter`（入口 ph$0b40c，首条 `ldx $1c`），`$4,X` 站 ph$1d203 宿主 `spawn_origin_prep_d1ff`；带内 `$1c` 只取 `{0,6}`，`X=6` 时 `$8,X/$a,X/$b,X/$d,X` ＝ `$0E/$10/$11/$13` ＝第二块记录自己的基址，不是踩脚。新量具＝`tools/w0e_ledger_forensics.js`（新建，不动已发表工具；名册从 P5b46 冻结快照推导＋逐站字节与宿主双自检；别名站吃 `evidence/p5b48_w0e_snapshot.json` 冻结声明；五档钉值 `evidence/p5b48_pins.json`）。

② **`$000E` 是「一格多主」**：main 带 19701 笔总线写／7 个 PC／5 个宿主例程——`inc $e` 16034（exec 8017×因子 2）＋`sta $e` 2223 属 `collect_sort_entities`、`attr_shadow_merge_c326` 768、`dual_slot_emit_stage` 43、`record8_load_recenter`（名册外）633。五档总账 345／19701／154701／33960／34282；别名站条数 smoke 0／main 2／full 2／adv 4（另见 ph$0b4a0、ph$1d203）／bot 3。

③ **caller×`$1c` 完美一一对应**（C5，五档全绿）：`log$ad3a→$1c=0`、`log$ad68→$1c=6`（main 2619/604、full 8693/604、adv 3484/1304、bot 8498/2527），多值 caller=0，三站 `X` 越界=0，caller 全落 `object_scan_driver` span（ph$0ad20..ph$0ad93）。⇒ 支撑把 idiom 的「X=槽」收紧为「X=`$1c`∈{0,6}」；本批只登记不改（idiom 一字未动）。

④ 装载→使用窗口（C6）：main 装载 43／使用 43／值恒等 43／违例 0／窗口内跨家族写 0／嵌套 0；full 43、adv 20、bot 114 同样零违例（adv/bot 未出现窗口内跨家族写＝新带的阴性结果，不是新反证）。静态直线段两臂各 11 条指令＋1 条 `jsr $ae21`，途中无分支。边界照旧声明：NMI 每帧 ≤1 次 ⇒ 带内 0 反证 ≠ 结构性不可能。

⑤ 跨批对拍（C7，唯一不吃自身读数的证人）：读已发表档 `evidence/p5b47_main_a.txt`——钩外 3667=3667、逐族 ph$0b43a:29／ph$0b4bf:604／旧已证对齐名册:3034 逐字相等、名册站 ph$1e85f 执行数 8017 一致。交付＝五档×两跑 10 次全 rc=0 且每档两跑 stdout 逐字节相同；smoke `PASS=6 OBS=2`（C5/C6 样本 0 按纪律降 OBS），main／full／adv／bot 各 `PASS=8 FAIL=0 OBS=0`。

⑥ **电池首跑 BAD=3，三条都是要紧发现**（`evidence/p5b48_battery_out_run1.txt` 原样入库）：BA01 假绿＝`--mv-dropexec` 只在文件头声明、体内没接线；BA07 假绿＝`--mv-sabc1c` 同样声明了没接线；接线后 C2 的空带标记（写的是 `c2n===0`）又在「站点钩全灭但有总线事件」时把真违例降成 OBS，改判 `busEvTotal===0` 才真红。BA03 是预期过窄：`--mv-badeabase` 的错基址 `($08+X)` 对 zp=0x08 的 `$8,X` 站是同一个地址（无牙），真正挨打的是 adv 带独有的 ph$1d203 `sta $4,X`，预测／post-PC 反解／跨批逐族一起红 ⇒ 预期改 {C2,C3,C7}，并新增 BA12 把这条咬合半径钉成证人（badeabase 打在 main 带上判据集合与基线完全相同＝VACUOUS）。BA09 摘总线观察者后红集合由 {C2,C7} 缩到 {C7}，是 C2 空带口径纠正的直接后果，不是丢牙。复跑 12 条＝**CAUGHT 7／THROW 1／REGISTER 2／VACUOUS 2／BAD 0**。

⑦ 「接线补牙对基线世界 inert」不是口头保证：改完三处后五档基线重跑 stdout 与改前存档逐字节相同（`evidence/p5b48_w0e_ledger.md` §12）。

⑧ 本批不证明：不证记录长度恰为 6（`$1c` 只给 0/6 两个取样点）；不证 `$1c` 的玩法语义（谁在何时写成 0/6 属另一条链）；不证 `$000E` 在别的带／盘／窗口没有别的写手；不证装载→使用窗口不可被 NMI 抢占；不给任何站做派发／时机结论。勘正候选（登记不改）＝P5b31 [S4c]「`$0E` 写手＝dual_slot 两臂」是 census 缺 opcode 0xE6 的窄口径，main 带仅 43/19701＝0.22%。

⑨ 开放项＝`$1c` 的 0/6 生命周期；`inc $e`（ph$1e85f）的计数复位者；[S4c] 口径勘正是否落到 idiom；adv 带 ph$1d203 `sta $4,X` 的 `$FF` 清块族语义；`record8_load_recenter` 的 16 位重定心算式（`lda $8,X`／`php`／`clc`／`adc $0077,Y`／`sta $8,X`）与 `$0077,Y` 的领域对应。旧开放项照旧未闭：`scene_init_seq_f3df` 勘正、`mode4_gate_8e86` 宿主、`$19` 写手名册、`$E0 bit4` 手柄来源（不得与「bit4 控制快慢道翻转」合并）、页填充扫描页范围、`ph$08204` 无条件到站钩。

⑩ **流程变更（值得保留）**：本批起 DD2 线不再在共享 checkout 里 `git add`/`git commit`——共享 index 现在同时被领域线（`implementations/rust/**`、`specs/gamediff/README.md`）与 sabotage 线写者使用，任何一方 stage 都可能被另一方的 commit 卷走。改法＝`git fetch` + `git worktree add --detach /tmp/dd2-wt origin/main` + 按整文件 `cp -a` 快照自家 18 个路径 + worktree 内私有 index 提交 + `git push origin HEAD:main` + 逐文件比 `git rev-parse origin/main:<path>` 与 `git hash-object <path>`（18/18 SAME）+ `git worktree remove --force`。代价＝本地 `main` 不再推进，本地 SHA 不再存在，远端 SHA 即唯一编号。同一规程已给 sabotage 线（`~/wzong/howto_git_push_apple.md` v2），apple 的 P68（1867afd）已按此入库。

⑪ 并行线（防重做）：领域线 Bacon 的 P5c17（`evidence/p5c17_tick_axis_recomputability.md`）主 agent 已独立复核通过——其 §2 的 python 脚本原样重跑全部数字复现（2373/2373、bit4 帧 {4001,4002}{4401,4402}{4801,4802}{5201,5202}{5601,5602}、beat 1490＝{1:1480,2:6,77:1,401:2}、sflg 152、mev 964、mev∋K 881、occ bit7 槽 0/2/3 恒置位、still 1702），其结论「现有 golden 无法逐帧复算 tick 轴、`$E0 bit4` 是唯一在 golden 里的必要条件」可采信；Bacon 仍在写 `double-dragon-ii` 的 `golden_audit.rs`/tests（约 +943 行未提交）。本批另补交 P5b37 漏档 `evidence/p5b37_smoke_v2_tool.txt`。本段纯追加、零删除。

⑫ 纪律照旧：R-MOVE-2 不命名、候选派发模型仍称「候选」、`Game::tick()` 不连、golden／idiom／契约／通道四件一字未改、Rust 领域 crate 零改动、sabotage 零改动零 stage（本批 18 个路径全在 `doubledragon_js/workshop/**`，越界检查命中 0）。

## 第二十九段（本批＝P5b49 四地址写手账 `$04A5/$E0/$35/$063F` 与 tick 轴口径；远端 a3a21d8，基线 origin/main 57a8951＝apple 的 P69a 勘正；本地 main 未推进，走临时 worktree 私有 index；17 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 17/17 SAME）

① 主题＝答领域线 P5c17 自登记的取证需求 A-1..A-4（要事件级读数，帧末快照不算）。新量具
`tools/tickwriters_ledger.js`（首次入库，不动任何已发表工具；名册从 PRG 现解＋逐站字节自检；快照
`p5b49_snapshots.json`；钉值 `p5b49_pins.json` 四带×25 项；事件流 `p5b49_events_play1.jsonl` 4357 条）。
四条答案：A-1 `$04A5` 唯一写手 `ph$1edef inc $04a5`（宿主 `frame_tick_gate_ede9`，RMW 因子 2），写值覆盖
全 0x00..0xff ⇒ 回绕计数器；A-2 `$35` 唯一写手 `ph$1eef8`（宿主 `pad_up_flip_eee4`）带内 5 次
0x80/0x00/0x80/0x00/0x80 ＝ f4001/4401/4801/5201/5601；A-3 `$063F` 唯一写手 `ph$1d70e`（宿主
`sprite_stream_service_d6d0`）全带 1 笔 f3243 写 0x80，判定时刻 5 次读到的都是它；A-4 `$E0 bit4`
来源链 `ph$1fd8b read_pad_bits`（8 轮 `$4016/$4017`＋`rol $e0`）⇒ `ph$1fe12` OR `$4` ⇒ `ph$1fd9a`
边沿写回 `sta $e0,X`＝`new&(new^old)`（上升沿）⇒ `ph$1eee7` `and #$10`；八位扫描导出决策 bit4
＝本盘输入序列 bit3 的上升沿（唯一零违例非常数位）。★「bit4 控制快慢道翻转」(P5b12) 与「bit4 从哪来」
两条命题不合并。

② ★tick 轴口径：`$8000` 的 `onEnd` 到站数把「中断正好在该指令边界、RTI 再回到 `$8000`」计第二次
（带 0 窗内 3 笔 f3716/f4447/f4576，Δ`$04A5`=0 与之一一对应，来路 `ph$1ec26` 的助记符就是 `rti`）。
剔 rti 后净 entry 787 ＝ P5b10 已发表的 787，Δ`$04A5` `{1:784,201:2}` 逐字相同；帧间隔直方差 `{1:-1,2:+2,3:-1}`
（786 个间隔里 784 逐字相同＝同一事件的帧归属差一帧）→ 拆出 C5b 把该差值钉住并登记为开放项。
三站同窗 tb(跳板头 `ph$1fc43`)=787 / entry(`ph$08000`)=790 / scan(`ph$08058`)=791，别的带上互有大小
（main：tb 1196 > entry 1193）⇒「恒等」不普适。

③ 交付：四带×两跑 8 次全 rc=0、每带两跑逐字节相同；带 0 12 PASS/0 FAIL/0 OBS，main/adv 9 PASS+3 OBS、
bot 8 PASS+4 OBS（bot 的额外 OBS＝C11 正样本 0），钉值对拍四带差异 0。

④ ★变异电池首跑 BAD=5，全部定性为「工具缺陷 3 条＋预期过窄 2 条」，且都在复跑之前改完：
`--mv-nowrite` 从没接线（摘与不摘逐字节相同＝假证人，P5b48 同型第二次）；摘反解后 `hex5(null)` 抛异常
（`rc=1` 且无 `[FAIL]` 行＝崩溃不是证据）；`--mv-tapeprev` 取 `x.pt` 与 `x.tape` 同帧同值＝变异没牙；
C2/C4 在「总线有事件但归属集合为空」时静默 PASS（假绿口子）；C9 的 C9b 这条腿以总线侧 `lastE0` 为源，
被摘时 0 样本仍报 PASS（死腿假绿）。预期侧：MB06 → `{C2,C3,C4,C7}`、MB08 → `{C6,C9}`
（C9a 的期望值也按位算＝C9 是位探针的第二证人）、MB14 → `{C9}`（原预期「摘掉 C6 就全绿」是拿未证的
唯一性当证人）。复跑 BAD=0＝CAUGHT 9／THROW 1／REGISTER 3／VACUOUS 2。

⑤ 定稿字节重跑四带×两跑与已存档逐字节相同（`p5b49_rerun_cmp.txt`：八份 SAME＋四带两跑互等）
⇒「接线补牙对基线世界 inert」的证人，故读数与钉值沿用首版、不重录。量具自纠累计 18→24 条。

⑥ 不证明（全文见证据文 §8）：不证 `$04A5` 的递增驱动任何东西；不证 bit4 的位序对应哪个物理按键；
不证 `$35` 的 0x80/0x00 就是领域意义的快慢道；不证这四个地址在别的带／盘／窗口没有别的写手；
不证三站在带外等价；15 条变异只打在带 0/带 1。开放项：P5b10 逐事件帧表对照、别的 phys 拷贝到站族归属、
窗口外 114 对 Δ`$04A5`=0 的第二条到站路径、`sprite_stream_service_d6d0` 与 state 15 的关系、
`$4016/$4017` 硬件语义。

⑦ 并行线：sabotage 线＝tmux `apple-87`，本批零改动零 stage，其 P68/P69a 已按同一 worktree 规程入库
（origin tip 62a51c8 就是它的 P69a），推送规程 v2 已再次投递到它的输入队列。领域线＝subagent Bacon
（`implementations/rust/**` 下未提交的 `golden_audit` 文件属它，本批一个 rust 文件都没 stage）。

⑧ 下一批建议：开放项 1（P5b10 逐事件帧表／帧计数器推进时刻对照，用来闭合 C5b 的差一帧）优先，
其次是开放项 2/3（别的 phys 拷贝到站族与那条不推进 tick 的到站路径）。本批不命名 R-MOVE-2、
不接 `Game::tick()`、golden／idiom／契约／通道／trace 采集器一字未动。

## 第三十段（本批＝P5b50 同一次逻辑 tick 在各观测站的帧归属；远端 1e7cde3，基线 origin/main 7f14fb7；本地 main 未推进，走临时 worktree 私有 index；22 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 22/22 SAME）

① 主题＝闭 P5b49 §9 开放项「帧间隔直方差一个事件」。新量具 `tools/tickframe_forensics.js`（首次入库，不动已发表工具；七个站＋每帧结束落点走同一个 `cpu.onEnd` 通道，启动逐站字节＋助记符自检）。答案＝**帧边界可以坐在一次 tick 中间**：`onEnd` 的 pc＝下一条待执行、`frame()` 也停在指令边界 ⇒ 切断点之前的站到帧 f、之后的站到 f+1。四带（xcheck/main/adv/bot）全绿，被切断的 tick 12/8/23/33 条、其中切在 `$8000` 之后 2/1/2/2 条；两条恒等 `Σ(entry.f−tb.f)＝开窗期帧结束笔数`、`Σ(entry.f−jmp.f)＝相位 jmp 笔数` 四带 12=12/8=8/23=23/33=33 与 2=2/1=1/2=2/2=2 全等；`d` 只取 0/1（无跨三帧 tick）；七项杂散四带全零。

② 逐 tick 现场（`p5b50_diffchk.txt`，脚本可重跑）：带 0 窗内净 `entry`(ph$0800e) 与净 `jmp`(ph$08000 剔 rti) 各 787 且逐笔对齐，差只取 0(785)/1(2)。直方差 `{1:-1,2:+2,3:-1}` **全部来自 tick#244 一笔**（`jmp.f3715→entry.f3716`，邻间隔 entry 侧 `[3,1]`／jmp 侧 `[2,2]`）；另一笔 tick#474 的 `[3,2]` 对 `[2,3]` 只换顺序不改多重集 ⇒ 「差一个事件」不是两条切断各贡献一半。两笔切断帧号 3716/4576 与 rti 复入帧号 `{3716,4447,4576}` 重合两条（登记，不解释因果）。

③ 站名勘正（只登记，已发表件一字不改）：P5b49 把 787 挂 `ph$08000` 名下并称与 P5b10 同址；P5b10 原文挂的就是 `$800e`，且 `ph$0800e` 净事件同为 787、Δ`$04A5` 同为 `{1:784,201:2}`。四套直方在带 0 逐字复现两批已发表读数（C5a）；站点 raw 计数逐字复现 P5b49 `schedWin`，这条腿（C5b）在四带上都真判。rti 复入是每个站的通用现象（带 0 逐站 `{jmp:3,tbjsr:1}`＋纯计数站 `scan:4`）；`pf34`（另一条跳板 `jsr $8003`）带 0 全带 5820 次一次也没混进本链窗口状态机＝反向对照。

④ 新钉事实：Δ`$04A5=0` 的相邻到站对**四带各 114 笔、帧号 21..133 逐字相同** ⇒ P5b49「第二条到站路径」在四条带共享的开机/标题前缀里，不在游戏稳态里。本批只钉位置。

⑤ 闭集成色（写清楚别夸大）：相位⇒落点这条腿四带同栈深正样本一共 5 个，且 5 个全部＝记该相位的站点自身边界；跳板体中间边界 `$fc46/$fc47/$fc49` 的非平凡正样本四带为零 ⇒ 带 0 判空降 OBS（C4b），不记 PASS。

⑥ 交付：四带×两跑 8 次全 rc=0、每带两跑 stdout 逐字节相同；带钉重跑四带钉值对拍差异 0 且读数与首跑逐字节相同；判据补丁（C5a 摘掉与 C5b 重复的 `schedWin` 布尔腿＋`dropentry` 改按 entry 自身序号跳）后四带再跑一遍，读数仍逐字节相同（`p5b50_rerun_cmp.txt`）。判据 11 条：带 0 10PASS/1OBS，带 1/2/3 各 9PASS/2OBS。

⑦ 变异电池 17 条＝CAUGHT 9／THROW 1／REGISTER 4／VACUOUS 2／BASE 1／BAD 0。首跑 BAD=3 全部在复跑之前定性改完（`p5b50_battery_out_run1.txt`）：BA04 预期过窄；BA07 暴露 `schedWin` 腿重复挂在 C5a；BA08 暴露变异自身没牙。BA10/BA11 的 VACUOUS 本身是结论（带 0 没激活那条腿）；BA12 在带 3 抓到 C4b＝该腿有牙；BA14 摘牙对回基线＝登记 C4b 是 `stopshift` 的唯一证人。

⑧ 量具与流程自纠累计 13 条（证据文 §7）：把带 0 的窗口事实写成普适命题（带 1..3 假红）、raw entry 比 raw scan（带 2 假红）、相位 `tbff2d` 闭集写空集（带 3 一个平凡合法样本被判违例）、无正样本的腿与恒等捆在一条判据里（未激活的腿被记成 PASS）、电池 harness 自己一次崩溃（`p5b50_battery_out_run0.txt`：rc=1 无分类输出＝崩溃不是证据）。

⑨ 本批不证明：不证 `frame()` 的 break 条件与真机 NMI/PPU 时序一致；不证 f21..133 那 114 笔是什么；不证闭集非平凡格位可被自然样本激活；变异只打带 0/1/3，带 2 未覆盖。开放项新增＝C1 是弱腿（tb 站坏掉时两窗同取一份 tb 集合 ⇒ `0==0` 仍绿，BA02 现场证实）。

⑩ 交领域线口径定案（已投 Bacon）：要 tick 轴请固定站点并写明是哪一个——带 0 上 `ph$0800e` 净＝787、`ph$08000` 剔 rti 净＝787，事件数与 Δ`$04A5` 相同、帧归属最多差一帧；别按 `$8000` 的 `onEnd` 到站数算 tick（raw 790 含 3 笔 rti 复入）；任何帧间隔结论必须带「观测站＋是否剔 rti」两个限定。本批不改变 P5c17 的 golden 不可逐帧复算结论。

⑪ 纪律照旧：R-MOVE-2 不命名、候选派发模型仍称「候选」、`Game::tick()` 不连、golden／idiom／契约／通道／trace 采集器一字未改、Rust 领域 crate 零改动零 stage（`implementations/rust/**` 的未提交改动属领域线 Bacon）、sabotage 零改动零 stage（staged 名单 sabotage 命中 0）。

## 第三十一段（本批＝P5b51 装载位 `$4A,x` bit7：置位/清除初始化块的进入条件；远端 `1eaab2c`，基线 origin/main `a1847a0`＝sabotage P70a；本地 main 未推进＝本批改走临时 worktree 私有 index 提交）

① 本批答 P5b22 §11-1/§11-2「那 11 个 `sta $4a,x` 站所在的初始化块，什么条件走到那句写入」。**答＝由守卫时刻的 `$43,x` bit7 决定**：11 站所在初始化块的头守护全是 `lda $43,X` + `bmi <落点>`，四带逐调用四格全落在对角（FP=FN=0，FP 含 `noguard|1`）。守卫判定量的身份也钉住了：头守护执行时 `A==$43,x` 命中 100%，走向是 bit7 的纯函数（b7=0 一律 fall、b7=1 一律 taken，零反例），同段其它分支因 `A≠$43,x` 被排除。

② **`ph$087b9` 的 D 派发时刻 bit7 不是进入条件**：两个极性各有 32/252 违例，它自己的守卫 `ph$87af` 在汇合点之后测 `dec $55,X`。反向伴随读数＝初始化块跑过后同槽下次派发 bit7=1，唯一例外是 anim6 的 `ph$0868d lda #$0 / sta $43,X`（登记未归属）。

③ 新量具四件（不动已发表工具）：`tools/armcond_static.js`（静态层：`$4a..$50` 写手普查按写指令寻址模式归组＋跨例程 CFG 支配集＋head-guard 判定＋TAIL-AMBIG 标记；产物 `evidence/p5b51_static.md|json` 与 99 站名册 `p5b51_sites.json`，动态层默认读它互校，四带差异 0）、`tools/armcond_life.js`（采集层，钩派发站 `ph$080c7`／22 条相对分支／入口＋入口旗／目标 STA／干预还原／落点／`$4a..$50` 总线写）、`tools/armcond_life2.js`（分析层 C0..C8）、`tools/armcond_ivdiff.js`（干预对照）。

④ 判据：四带 `FAIL=[]`；C5 恒等（`Δ$03c1,x` == 后一次派发 bit7==0?1:0）带 0 **2358/2358**；C3e 向量表证人带 0 **407/407**；C6 名册内 W⇄S 38 vs 38 失配 0；名册外写手带 0 共 171 笔（`ph$81dd` 75／`ph$81fd` 69／`ph$ae49` 19／`ph$8585` 4／`ph$1389d` 3／`ph$137f4` 1）；四带 stdout other=0、挂点物理址失配 0、W 未反解 0、entered 全部「从入口直落」。

⑤ 定点干预四条：E0 假手术 20 命中、干预前事件流 395 条逐行相同、全局读数不变；E1（i7=18 anim6 slot0 force1）f3355 fall→taken、该站 STA 1→0、全局 STA 12→7；E2（force0）7 次 taken→fall、STA 0→1、全局 STA 12→28；E1b（i7=56 knockback slot2 force1）9 命中、f3940 fall→taken、STA 4→0。**归因边界＝只有第一个命中点是单变量，其后已级联分叉**。工具口径：干预必须带 `--iv-i7`，否则 20 次命中全落别的 handler、全靠兜底还原＝没牙。

⑥ 变异电池 `evidence/p5b51_battery.py` 19 条（跑前写死预期）＝BASE 1／CAUGHT 14／VACUOUS 2（dropP、onlyF）／THROW 2／BAD 0。两条预期修正留档：routesel 首版构造性空（窗口里没 E）；flipbit7all 首版预期 VACUOUS 而实测 `FAIL=["C5"]`＝预期错了，`ph$080b4` 的 `inc $03c1,x` 坐在 `bmi ph$80b7` 之前，这条计数恒等本身就是 bit7 的第二个机器证人。

⑦ 量具勘正六条：B 层 `dec()` 的 target 是逻辑 16 位而 `physOf()` 返物理址，走向必须跑完指令后在逻辑空间比；`dec().text` 对单字节隐含指令会把下一字节附成 imm（`asl #$a8` 实为 `ASL A`），判型用 `mn/md/len/bytes` 不用 text 正则；S 层配对判据一律 `retAt(0)===0x8067`（`jsr $80ad` 压 `ph$08067`，扫描环 `pha` 压槽号）；E 锚点＝入口＋1 与头守护同址，故「E 计数＝守卫计数」是构造使然而非独立证人，独立证人是 C3e（项偏移＝低 7 位×2，**不是** 2×i7）；C5 方向按「后一次派发」而非同帧；11 站里 10 站的守卫落点是两腿汇合点，P 层降格为观察量（dropP 登记 VACUOUS）。

⑧ 可重复性＝交付四带×两跑 stdout/pin 逐字节相同（cmp 八对全 SAME）；入库后以归档 jsonl 复算，`armcond_life2` 输出与归档 analysis 逐字节相同、电池合计与归档 battery_out 逐字节相同。复现命令随批入库（`evidence/p5b51_runs.sh`、`evidence/p5b51_iv.sh`、文档 §6）；事件级 jsonl 沿用旧口径不入库。

⑨ 本批不证明＝`$43,x` bit7 之外字段语义；117 个 `$43,x` 写手里谁在什么条件下清 bit7（anim6 `ph$0868d` 与 state26 `ph$087a2/$087a7/$087b3` 只见形态未成表）；`ph$0a026` 是否就是置 bit7 的手（未单独钩）；带外行为（带 0 只有槽 0/2/3 被派发）；清除站对 `$4a,x` 其它位的写入语义；不给派发时机下结论。开放项照旧五条见证据文 §8。

⑩ 交领域线口径（已投 Bacon）：滑行 `d=3` 是 pose7scale_b 初始化块的一次性装载（`ph$08810`），此后由 `$43,x` bit7 保证该块不再重跑；各块装载值 a=2／b=3／knockback=3／slot_init_tail_b=4／state72=1；领域侧应写成「首次进入该状态」的转换守卫，不是帧计数器。

⑪ 纪律照旧：R-MOVE-2 不命名、候选派发模型仍称「候选」、`Game::tick()` 不连、golden／idiom／契约／通道／trace 采集器一字未动；sabotage（apple-87）零改动零 stage（其 P70a `a1847a0` 正是本批基线）；`implementations/rust/**` 的未提交改动属领域线 sub-agent，本批零 rust 文件入库。本段纯追加、零删除。

## 第三十二段（本批＝P5b52 路由索引字节 `$43,x` 的 bit7：置位站、清除侧与装载块准入；远端 `918bb3a`，基线 origin/main `a2fa486`＝sabotage P70b；本地 main 未推进＝本批改走临时 worktree 私有 index 提交；37 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 37/37 SAME）

① 答 P5b51 §8 开放项 2。新量具三件：`tools/bit43_life.js`（采集：117 名册站读 `evidence/p5b51_static.json` 的 `writers43`＋逐站字节自检、11 装载站、派发站 `ph$080c7`、`$43..$49` 总线写反解；干预做在总线写层，一处实现同时覆盖名册站与别名站）、`tools/bit43_life2.js`（分析 C0/C1/C2/C2b/C3/C5/C6/C8＋C4/C7 观察＋11 个变异开关）、`tools/bit43_ivdiff.js`（干预对照）。四带读数 D 2361/4099/6296/11641、S 38/72/63/127、C1 有执行名册站 21/25/31/33。

② ★名册不完备（新发现）：117 站对 `$43..$49` 不是完备写手集。C2b 派发读数的最近写手归属（名册内／名册外／窗口内无写手）＝带 0 2243/115/3、带 1 3988/111/0、带 2 6106/190/0、带 3 11223/418/0。名册外主体是 `sta $45,X` 一族（bank12/13 behave/flip/engage：`ph$1322d`/`13139`/`13217`/`12a00`/`1300e`/`13795`…），`$45,X` 是同一七个字节加 2 的基址写法，落点因此集中在 slot2/slot3（带 0 57/58）。预设被否证留档：首版预设「名册外写手不碰 bit7」，被带 0 的 115/115 否证。

③ ★bit7 是路由索引字节的第 8 位，不是独立标志位：pure 置位 233/480/351/1237 全来自三站（`ph$0a02a` slot_reset_deactivate、`ph$081d7` slot_decay_tail、`ph$08d99` state15_init），站内都有 `ora #$80`（C8a 违例 0）；pure 清除（保留低 7 位只清 bit7）带 0/1/3＝0，带 2 仅 1 笔＝`ph$195c2 lda #$0/sta $43`（pre 恰 0x80，数据巧合）⇒ 本批带内 bit7 的清除全是「换一个新的不带 bit7 的路由索引」的伴随效果。

④ ★装载块准入＝守卫时刻 bit7==0，因果闭合：C3 宿主派发 bit7≠0 违例四带全 0（装载 38/72/63/127；已证例外 `ph$087b9` 单列 7/14/8/23）。E5 单命中（`--iv-site 0x181ca --iv-slot 0 --iv-max 1`，前缀 271 条逐行相同）：基线 f3314 写 0x08→f3315 派发 bit7=0→装载 `ph$083c9`；干预写 0x88→f3316 bit7=1→该装载消失、下次装载换成 f3381 的 `ph$08681`、全局装载 38→24（级联，只有第一命中点单变量）。E0/E4/E6 假手术全局读数逐字段相同。E1（force0 ×20）槽 0 的 bit7=0 派发 86→97 而装载 38→38；E3（force1 @`ph$1322d` ×14）槽 2 的 bit7=0 派发 73→59 而装载不动 ⇒ **bit7=0 只是装载的必要条件**，还要路由到含装载尾的 handler（与 P5b9 路由集合并起来才完整）。

⑤ ★`$03c1,x` 是 8 位回绕计数器：C5 的 Δ 恒等必须按模 256，相符 2358/4095/6291/11638、违例 0；带 2/3 各 3 笔 255→0（`nowrap` 变异在这两带 CAUGHT|C5(3)，带 0/1 VACUOUS）。P5b51 只在带 0 量过，缺的就是这条腿。

⑥ 判据四带 FAIL=[]；四带×两跑 stdout/pin/jsonl 逐字节相同；入库后以归档 jsonl 复算四带 analysis 与四带电池逐字节相同（recompute band0..3 SAME）；复现命令入库 `evidence/p5b52_runs.sh`。电池（预期跑前写死）＝带 0/1 BASE1/CAUGHT7/VACUOUS3/THROW1/BAD0、带 2/3（`--has-wrap`）BASE1/CAUGHT8/VACUOUS2/THROW1/BAD0；VACUOUS 登记 dropS/dropall/nowrap。

⑦ 量具勘正八条（证据文 §1）：槽号必须由写指令有效地址算（名册 21 站 `sta $0043,Y`、3 站 `sta $43`，首版带 1/2/3 假越界 1/14/7）；C5 按模 256；位算子是 2 字节立即数且 site 串要 `parseInt`（`NUM("ph$0a02a")`=NaN）；pure 清除不要求位算子；ivdiff 前缀必须剔 IV 行；C3 的 `ph$087b9` 豁免须有 `--mv-keepknown` 证人（红 7/8 笔）；电池 badfile 必须让整条命令只有坏输入；C4 行内注释与代码语义不符（注释说只统计 pure，实为 Y 层 bit7 1→0 全量含 swap），注释改正而四带输出逐字节未变。

⑧ 本批不证明：别名 `sta $45,X` 族的宿主语义及其低 7 位是否与路由索引同源；`ph$195c2` 之外清除站的存在性（带内计数 0 只说这四条带没走到）；带外行为；装载的完整前置条件；`$03c1,x` 的玩法语义；C1 的观测划分不等于名册外站的静态归属。开放项六条见证据文 §9。

⑨ 交领域线口径：`$43,x` ＝ 已初始化位(bit7)<<7 | handler 路由索引(低 7 位)；装载块准入写作「决策时刻 bit7==0」；清除侧不是位算子而是换 handler 时整字节替换的伴随 ⇒ 领域侧写成「换状态／换 handler 会重置已初始化位，于是新 handler 的初始化块跑一次」；装载值随 handler 固定（a=2／b=3／knockback=3／slot_init_tail_b=4／state72=1），`STA $4a,x` 执行时 `$0316` 已是终值。

⑩ 并行线：sabotage（apple-87）本批是基线也是邻居——其 P70b `a2fa486` 由它自己按规程推送，规程文件已升 v4（`/home/ft/wzong/howto_git_push_apple.md`，新增「私有 clone 路线」一节并把 commit/push 步骤原文转达给它）；领域线 Bacon 的 P5c18b 已由它自己提交推送（`666230f`），P5c19（装载条件独立成规则，拟名 R-PARAM-1）待它回报。DD2 本地下一步候选：别名 `sta $45,X` 族宿主归属、P5b51 §8 的 TAIL-AMBIG 35 站、anim6 的 7 次 pre==post、`$03c1,x` 读侧语义。

⑪ 纪律照旧：R-MOVE-2 不命名、候选派发模型仍称「候选」、`Game::tick()` 不连、golden／idiom／契约／通道／trace 采集器一字未动；sabotage 零改动零 stage；`implementations/rust/**` 属领域线，本批零 rust 文件入库。本段纯追加、零删除。

## 第三十三段（本批＝P5b53 dd2-trace/v4 两条新通道；远端 `6943a10`，基线 origin/main `a7b884f`＝上一段 HANDOFF；本地 main 未推进＝走临时 worktree 私有 index 提交；8 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 8/8 SAME）

- 批次性质＝**通道批**：零规则落地。不命名 R-MOVE-2、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 零改动、v1/v2/v3 golden 逐字节不动。
- 交付＝`tapes/trace_play1_v4.jsonl`（6000 帧，采集日志 rd=2479／we=879／na=0）＋`tools/domain_trace.js` 的 `--contract v4`＋只读 golden 的分析层 `tools/trace4_check.js`＋变异电池 `evidence/p5b53_battery.py`＋证据文 `evidence/p5b53_trace_v4_channels.md`。
- 三键：`rt`＝帧末 `$43..$49` 整字节；`rd`＝派发站 `ph$080c7`（`jmp ($29)` 的 handler 分派入口，槽号＝`$19`）决策现场 `R<槽>:<ii>`；`we`＝`$0316..$031C` 总线写事件 `W<槽>:<ph$写手>:<pre>><post>`（写手由有效地址反解）。动机＝A-6：帧末通道数不出装载次数，窗口内 869 次写只压成 166 次帧末可见改变（C4），所以装载生命周期在 v3 上原理上不可对拍。
- 两个跨仪器钉值（v4 是第三次独立读数）：C1 写手名册对 P5b8 已发表名册 879 笔/19 站/名册外 0/逐站失配 0/槽分布失配 0；C2 派发读数对 P5b52 已发表读数 rd=2361、槽0 bit7 86/701、槽2 73/714 全中。
- 新判据 C7 链式恒等＝「写事件流没漏笔」的独立证人（漏中间一笔时逐站计数与帧末闭合可仍自洽，只有链会断）；其专用牙 `--mv-prechg` 实测 `FAIL=["C7(chain=0/init=4)"]` 独红。
- `rt` 与 `rd` 不可互换：同帧同槽「派发末次读数 vs 帧末 rt」不等 329/2478（C5）。**决策现场的证据只能用 `rd`。**
- 电池 11 条＝BASE 1／CAUGHT 8／VACUOUS 1／THROW 1／BAD 0。VACUOUS＝登记的真无牙：v4 未含 `$43,x` 写事件流 ⇒ `rt` 没有独立证人（改坏 rt 全绿）。
- 老口径不动的证人＝当前 `domain_trace.js` 重跑 v1/v2/v3 与已发表 golden 逐字节 `cmp` 全 SAME（v3 首轮报 DIFF 的原因是脚本路径末尾多打一个 `]`，非采集变化）。
- 量具勘正七条（证据文 §1/§5）：`resolveAt` 条件写反致 879 笔全 `na`；`eaOf` 缺 `md==="J"` 则 f4 开机填充那笔反解不出；钉表键是 `ph$1fd7b`（五位）而非 `ph$01fd7b`；帧末改变 166（含 f3227 边界帧 3 笔，全来自 `ph$08204`）与 163（不含）两种口径都合法、引用须写明边界归谁；电池 `--mv-dropR` 首版在窗口外消耗完配额＝对 C2 无牙；C0 的 `na` 计数读原始行＝变异不可见；`used` 缺 `prechg` 键使注入从未发生（`undefined < n` 恒假）＝**变异静默不生效只能靠预期写死后实测暴露**。
- 本批不证明：`rt` 无证人；不证任何玩法语义（名册恒等只证「这些 PC 写过这些地址这些值」，不证装载/清零/透传）；不证 `$43,x` 的写手与时机；`na=0` 不覆盖数据相关变址的别名写形态；范围限 play1 单盘 f>=3227。
- 开放项：`$43,x` 写事件流是否入 v5（给 `rt` 配证人）；帧末 dist 值域里 `255` 的来源（写事件 post 值域只有 [0..5]）；`$03c1,x` 语义；别名 `sta $45,X` 族宿主归属；P5b51 §8 的 TAIL-AMBIG 35 站。
- 并行线：apple 的 sabotage 入库规程升到 v4 并已把要点送进其 tmux `apple-87` 活动轮次（排队投递，未打断）；领域线 Bacon（`01a267cd…`）已收到 A-5/A-6 交付口径（决策现场用 `rd` 不用 `rt`；装载事件用 `we` 写手 PC 与 C6 的 post 谱；166/163 口径差异）。
- 下一批候选（P5b54）：`$43,x` 写事件流入通道、`d=5` 来源、别名 `sta $45,X` 族宿主、TAIL-AMBIG 35 站。

纪律不变：R-MOVE-2 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。**先证明规则，再让 Rust 拥有规则。**

## 第三十四段（本批＝P5b54 `$43,x` 自身的写事件流＝给帧末 `rt` 配独立证人；远端 `9136a1d`，基线 origin/main `4e4a01a`＝上一段 HANDOFF；8 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 8/8 SAME）

- 批次性质＝**通道批**：零规则落地。不命名 R-MOVE-2、不接 `Game::tick()`、`implementations/rust/**` 零改动、v1/v2/v3/v4 golden 逐字节不动。
- 交付＝`tapes/trace_play1_v5.jsonl`（6000 帧，`rw`＝500 笔／na=0／窗口 476 笔）＋`tools/domain_trace.js` 的 `--contract v5`（`rw` 键 `I<槽>:<ph$写手>:<pre>><post>`，覆盖 `$0043..$0049`，写手反解与 `$0316` 的 `we` 共用同一套有效地址判据）＋`tools/trace5_check.js`＋`evidence/p5b54_battery.py`＋证据文 `evidence/p5b54_route_index_writes.md`。
- **本批的落地证人＝`stale` 从 VACUOUS 变 CAUGHT**：P5b53 登记的真无牙（改坏 `rt` 全绿）本批被 C9 抓住；电池 11 条＝BASE 1／CAUGHT 8／VACUOUS 0／THROW 2／BAD 0。
- 跨仪器闭合（钉档 `evidence/p5b52_pin_b0_r1.json` 运行时读入，`band/tape/frames/S0` 与 `--from` 不符直接抛，电池 `pinOther` 验守卫）：窗口总线写 476＝名册内 361＋名册外 115、未反解 0、名册外 14 站全表逐项相符、名册内 21 站逐站 `B＝Y×因子`（因子∈{1,2}，只有 `inc $43,X` 的 `ph$0ae63` 取 2＝6 笔等值回写）、位侧 set 233／clr 231／swap 6／same 6 对 Y 层的三条派生恒等全中（clr 231＝Y.clr 116＋名册外 115；swap＋same 12＝Y.same 6＋RMW 追加 6）。
- 别名写手 `sta $45,X` 族在 band0 从 top-6 扩成**完整 14 站 115 笔名册**（宿主名逐项给出，见证据文 §4）；不给这些站玩法语义。
- 新观察＝**帧内次序**：同帧既派发又改写的 329 个样本，派发读数落在本帧该槽写序列的界上 329/329，读数＝本帧末笔 post 命中 0 次 ⇒ 同帧内 `$43,x` 改写永远在派发之后。边界＝这是写序列对读数的解释力，不是事件序号直证（`rw` 不带编号）。
- 老契约不动的证人**救回一次真实回归**：首版标志位写成 `V4=CONTRACT!=="v4"&&…`，`--contract v4` 退化成 v3 输出，`v4 repro` 当场 DIFF；改回 `V4=CONTRACT==="v4"||CONTRACT==="v5"` 后 v1/v2/v3/v4 与已发表 golden 逐字节全 SAME，且 v5 修复前后逐字节相同。规矩固化＝凡是加通道的批，「老契约重跑逐字节相同」必须是常规判据。
- 量具勘正四条（证据文 §7）：标志位写反；`--mv-siteSwap` 首版无牙（配额在窗口外耗尽＝与 P5b53 的 `dropR` 同类错，按配额注入的变异开关必须限定在判据读取的样本域）；P5b52 钉档 `bOutBy` 键的写形态串含空格，按空格三段切造出 28 项假不符（改锚定正则）；朴素比较器「派发末次读数 vs 本帧末笔 post」把 329 个样本全报成不等、看着像大发现，实为比较器配错（同槽多写的帧读数落在中间界），改成写序列边界比较后界外 0，真信号是「末笔 post 命中 0 次」＝不等率高不等于有信息，先检查比较器配的是什么。
- 本批不证明：不证 `$43,x` 写入值的玩法语义（只钉谁写、写前写后、帧末值能否被写序列解释）；不证帧内真实先后；钉档只在 band0，f<3227 的 24 笔只做值域观察；不命名 R-MOVE-2。
- 开放项：帧末 dist 值域里 `255` 的来源、`$03c1,x` 语义、TAIL-AMBIG 35 站、带 1/2/3 的 v5 复检、给 `rw`/`rd` 加同帧事件序号以直证帧内次序。
- 交领域线口径：索引换人用 `rw`（pre/post＝handler 从谁换成谁），装载照旧用 `we`，两条合起来覆盖「索引换人＋距离装载」；`rt` 只用于帧末闭合，不作决策现场；领域模型若把换 handler 与本帧派发放进同一个 tick，须按「改写在派发之后」摆。
- 并行线：sabotage 入库规程 v4 要点已送进 tmux `apple-87`；领域线已收到 P5b53 的 `rt/rd/we` 口径，本批 `rw` 与帧内次序另发。

纪律不变：R-MOVE-2 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。**先证明规则，再让 Rust 拥有规则。**

## 第三十五段（本批＝P5b55 dd2-trace/v6 事件序号线＝帧内先后的第一次直证；远端 `07852be`，基线 origin/main `a514bbb`＝领域线 P5c19；12 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 12/12 SAME）

- 动机＝P5b53/P5b54 的帧内先后全是间接推断（`rw`/`rd`/`we` 不带事件编号，只能否证不能直证）。本批给 `mev/rd/we/rw` 每条事件在入桶时刻领一个全局单调序号 `@n`（`--contract v6`），先后从此比数字不比位置。
- 口径要点＝一行的事件按 `mev|rd|we|rw` 分段串接 ⇒ 文件序只在同键内等于时间序，跨键必须比序号；自检据此三条（全局唯一＋无空洞＋键内严格递增）。6000 帧 7303 条事件（mev 3445＝K 1623＋T 1822；rd 2479；we 879；rw 500），两跑逐字节相同。
- 老契约不动的证人两条＝v1..v5 用交付字节重跑与已发表 golden 逐字节 SAME；**把 `@n` 剥掉后 v6 的 `rt/rd/we/rw/mev` 与 v5 归档逐格相同（差异格 0）**⇒ 加通道批的常规证人多了一条「剥序号对照」。
- 三条直证：派发 `rd` 从不晚于本帧同槽改写（晚于全部 0/2479）；派发读数＝最近先行改写的 post（无先行者＝首笔 pre）329 样本违例 0（C25）；内核调用永远晚于同槽派发（同帧 1601＋邻帧 22，反向 0）。
- ★否证并就地勘正 P5b54 的过度说法「同帧内改写发生在派发之后」：329 例真分布＝早于全部 320＋夹中间 9（带内 8），夹中间逐条是「写低 7 位（`ph$0af90/0ae63/0af24`）→ 派发读那笔的 post → `ph$0a02a` 置 bit7」。同一 tick 内索引换人可以有两笔改写且派发夹在中间；p5b54 文档 §0/§5/§10 三处标【P5b55 勘正】，交领域线次序口径从「改写在后」收窄成「装载 → 派发 → 置位」。
- C23 的 22 例邻帧腿逐条给出＝同帧桶查不到同槽派发的内核调用，其同槽派发 22/22 在上一帧桶（其中 12 例该帧整体无派发）＝长链跨 VBlank 被帧归桶切成两段，不是内核跑到派发之前；受影响的是「同一帧」这个桶不是原子执行单元，序号本身不受影响。`we` 一侧观察＝派发早于本帧装载 863、夹中间／晚于全部 0＝装载从不发生在派发之后。
- 判据 `tools/trace6_order.js` C20..C26 全绿；电池 `evidence/p5b55_battery.py`＝BASE1/CAUGHT7/VACUOUS0/THROW2/BAD0，两条独立牙＝`rdval`（只改派发读数）只红 C25、`setval`（只改派发之后紧跟的置位改写 post）只红 C26。
- 量具勘正五条（证据文 §7）：采集自检首版按文件全局序判单调⇒误报非单调 1517、v6 两次 rc=1；契约守卫首版只查键存在⇒v5 六键齐全不抛、退化成 C20 一大串红（真契约标记是 `@n`，改判「整份无 `@n` 才抛」，与只摘前几条的 `--mv-dropord` 划清）；`setval` 首版注入域过宽＝消耗 8 条却 `FAIL=[]`（P5b53 `dropR`、P5b54 `siteSwap` 同错第三次⇒**变异注入域必须等于判据读取域**）；探针首版 `rd同帧其他槽` 取键 `f+"|"` 永不存在恒 0（打印的指标必须有自己的证人）；`K`/`T` 同属 `mev` 组，拆组判单调会漏 `K→T` 次序。
- 本批不证明：序号只覆盖被钩住的事件；不证帧桶是原子执行单元（邻帧腿不解释 NMI 抢占本身）；单带单盘 band0，C26 只 9 例（带内 8）且站点恒等只钉到 `ph$0a02a`；不给 bit7/装载/派发玩法语义；C21/C23 钉值是观测分布不是跨带预测。开放项：邻帧 22 例与 P5b12 NMI 抢占 3 例是否同源、帧末 `dist=255` 来源、`$03c1,x` 语义、TAIL-AMBIG 35 站、带 1/2/3 的 v5/v6 复检、C24a 夹中间 6 例归属。
- 交领域线口径：`tapes/trace_play1_v6.jsonl` 可当事件序输入（四键共用一条全局单调序号，剥 `@n` 与 v5 逐格相同，现有对拍代码不用改）；派发读到的是派发时刻的值不是帧末值；领域模型若出现「运动先于派发」是模型错不是原机噪声。
- 并行线：领域线已自推 P5c19 `a514bbb`（R-PARAM-1 参数装载一次＋一条否证层，本批基线就是它）；sabotage 入库规程升 **v5**（新增「三线并发写 main、tip 十几分钟换人、`??` 新文件也要逐个 add、越界清单加 `double-dragon-ii/**`」）并已送进 tmux `apple-87`，其本地尚有 16 M＋27 未跟踪文件未提交。下一批候选（P5b56）：帧末 `dist=255` 来源、`$03c1,x` 语义、TAIL-AMBIG 35 站、带 1/2/3 的 v5/v6 复检。

纪律不变：R-MOVE-2 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。**先证明规则，再让 Rust 拥有规则。**

## 第三十六段（本批＝P5b56 v6 事件序号线跨带复检＝两条带内「不变量」被否证；远端 `4709b64`，基线 origin/main `7b01c34`＝上一段 HANDOFF；23 个路径全在 `doubledragon_js/workshop/**`，逐文件 blob 比对 23/23 SAME）

- 动机＝P5b55 的 v6 结论全部来自带 0（`tape_play1` f>=3227，6000 帧）。本批把同一套判据放到另三条带重跑，分辨带内观测与跨带性质。带定义＝带 0 play1 f>=3227／带 1 `tape_long` 全带 6000／带 2 `tape_advance_p1` 全带 12000／带 3 `tape_bot9` 全带 12000；每带两跑逐字节相同，事件级 jsonl 不入库，靠 `evidence/p5b56_pin_band{0..3}.json` ＋ sha256 钉住。带独立性限制照写：`tape_advance_p1` ＝ play1 加两处 poke，f<4000 段与带 0 同源 ⇒ 带 2 按半独立带记权重。
- 跨带成立三条＝C25 值口径四带违例全 0（有对照 329/745/505/1775＝3354，派发读数＝派发时刻最近先行改写的 post，无先行者＝该键首笔 pre）；C23 内核不早于同槽派发（`早于全部/夹中间/无对照` 四带全 0，邻帧对照 22/8/35/46）；C22 装载从不晚于同槽派发（`晚于全部` 四带全 0）。C20 序号线自检四带全 0。
- ★否证 P5b55 写成不变量的两条。其一「本帧最后一次改写永远在派发之后」：带 2/带 3 各 3 例派发晚于本帧同槽全部改写（带 2 f7497s4/f7497s5/f8901s4 写站 `ph$1935f sta $0043,Y`＝`slot_stream_spawn_92f7`；带 3 f4096s2/f7938s2/f8254s3 写站 `ph$0934c`＝`state28_partnerlock_9321`；六例被派发索引都是 `$7f`=127，bit7=0）。其二「夹中间派发的下一笔必是 `ph$0a02a` 且位侧 0→1」：带 2 f7467s0/f8857s0/f9027s0 的下一笔是 `ph$08a5a:25>00`（`sta $43,X`＝`slot_reset_motion_8a51`，整字节换人、bit7 两侧都 0，属 P5b52 的 swap 不是 pure 置位），站点分布带 1/带 2/带 3 还各出现 `ph$081d7`（1/5/4 例）⇒ `ph$0a02a` 是主导站不是唯一站。p5b55 文档六处标【P5b56 勘正】（§0-2／§3 表下／§4-1／§6 表／§9／§10），判据号与缺省档输出不动。
- 交领域线口径收窄成一条可落地性质：**派发读派发时刻的值**（四带违例 0）。「本帧改写一律在派发之后」与「装载 → 派发 → 置位」固定三段次序都不要当契约实现，次序应可选、可见性由读时刻决定；「内核调用永远不早于同槽派发」保留（四带 0 反例）。
- 量具档位化 `tools/trace6_order.js`：新增 `--from/--pin/--observe/--pinout`。缺省档 stdout 与 `evidence/p5b55_analysis_band0.txt` 逐字节相同；`--pin` 档读别带分布，守卫＝钉档 `from` 与本次 `--from` 不符启动即抛；`--observe` 首观测档只记录分布并可 `--pinout` 落盘（四带 pinout 去 label 后与入库钉档逐字段相同）。四带两档 `FAIL` 全空、钉值失配全 0。
- ★量具勘正六条（证据文 §7）：C26 首版把站点归属／位侧形态／是否越出 P5b52 三站集合三件事塞进一条判据（三者跨带稳定性不同，已拆三份）；「站点越出即 FAIL」会让带 2 假红（3 例 `ph$08a5a` 是真实机器行为）；位侧首版只在站点命中三站时才算＝漏算越出站点的位侧；**声明不变量前必须先在多带上跑一遍**（本批两条各抓 3 例反证）；缺省档为保 P5b55 归档可复算保留旧标签串「非置位站或位侧不符」（现语义＝位侧不符），battery 里 `rdlate` 用例理由串同样留旧措辞，不作跨带读法；★首版钉档仍把「位侧不符＝0」当跨档不变量判 ⇒ 带 2 假红 `FAIL=["C26(3)"]`，现钉档按钉值 `bitOther` 比较、只有缺省档（P5b55 钉值无该字段）留旧行为，修完四条复算证人全 SAME（带 0 缺省档、带 0 钉档、电池 12 条含 `setval` 仍只红 C26、带 1/2/3 首观测档）。
- 电池追加两条（`pinBand0` BASE／`pinWrongBand` THROW）⇒ 12 条 BASE2/CAUGHT7/VACUOUS0/THROW3/BAD0，前 10 条输出与 P5b55 归档逐字节相同。复现＝`bash evidence/p5b56_runs.sh`（含 `cmp` 归档对照），日志 `evidence/p5b56_repro_logs.txt` [A]-[D]。
- 本批不证明＝四带仍是四张特定录像带的观测窗口；钉档只在生成带内有效（`from` 守卫不管同带换帧窗）；不给索引 127、`slot_reset_motion_8a51` 的 `25>00` 复位、`enemy_spawn_sweep_d140` 写 `#$25` 任何玩法语义；不证帧桶原子性（邻帧 111 例仍不解释 NMI 抢占）。开放项＝`$7f` 作路由索引的语义、`slot_reset_motion_8a51` 复位归属哪条状态转换、C24a 内核夹在两笔索引改写之间跨带 6/119/19/134 例逐条归属、TAIL-AMBIG 35 站、帧末 `dist=255`、`$03c1,x`。
- 并行线＝领域线最新仍 `a514bbb`（P5c19 R-PARAM-1），sabotage 最新仍 `a2fa486`（P70b）；sabotage 入库规程 v5＋可直接照抄的命令块已重新送达 tmux `apple-87`（此前 v5 卡在它输入框未提交，本会话补提交并追加命令块），共享工作区 index 实测 staged=0 未受污染。本段纯追加、零删除。纪律不变：R-MOVE-2 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

### 第三十六段补记（操作自纠，零规则内容）
- 本批 HANDOFF 提交有一次规程违规要留痕：我在共享工作区 `/home/ft/wzong/workspace/retro-rewind` 里直接 `git add HANDOFF.md && git commit`（想一次做完），push 被 non-fast-forward 拒（本地 main 落后 origin/main），随后按规程在 `/tmp/dd2-wt` 重做并提交 ⇒ 远端 HANDOFF 仍是单一 3ab1455、内容与共享区文件逐字节 SAME；代价是共享区本地 main 多了一笔重复提交 `98de300`（仅含 HANDOFF.md，父 602efc7）。共享 index 事后 staged=0，无人的未提交工作受影响。**本地 main 仍然不是要推的东西，`98de300` 不要试图推、也不要 reset 掉它**（共享目录禁 reset）；接手者看到 `git worktree list` 显示 main 在 98de300 属正常，判断远端事实一律用 `git fetch && git log -1 origin/main`。规程重申：commit 只在临时 worktree 里做，共享区只放文件。

## 第三十七段（本批＝P5b57 路由索引账＝派发读数→handler 本体→内核入口的四带双向对账；远端 `7d64a0f`，基线 origin/main `b91b7e2`＝领域线 P5c19b；25 个路径全在 `doubledragon_js/workshop/**`（24 新增＋1 处跨度串勘正），逐文件 blob 比对 25/25 SAME）

① 动机＝P5b9..P5b12 把「哪些帧执行运动内核」收敛成「哪个状态向量把槽路由到含运动尾的 handler」，但那条链停在 handler 粒度：一个索引字节到底对应哪个 handler 本体没说清，也没有一条「派发 ⇔ 内核」的双向账。本批把派发读数直接换成索引语义逐带对账，回答「运动事件由谁发起」在机器层能交付的形式。新量具＝`tools/trace7_index_ledger.js`（只读 golden、不经机器运行时；判据 C28..C33；四带各跑首观测档与钉档两档）。零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，Rust 领域 crate 零改动，golden／采集器／已发表判据工具零改动。

② 四带双向归属零违例＝静态无尾索引的派发从不拥有内核（C28）＋静态含尾索引的派发必定拥有内核（C29）＋每笔内核都能找到先行同槽派发（C31）；`tailN−K=0`（tailN=K＝1623／2042／3800／7692），无尾派发 856／2057／2496／3949 全部拥有内核 0 次；bit7=0 的含尾派发 169／289／259／832 笔同样每笔拥有内核（路由与 bit7 无关，P5b29／P5b51 以派发计数口径再现）。rd／K／T 三列与 P5b56 已发表读数逐带相同＝两条独立判据链咬合。

③ 静态基线（ROM 性质）＝跳板 `ph$080b9` 单条 `ASL A` ⇒ 表偏移 `2×(v&$7F)`、bit7 不进定标；表 `ph$80CA` 128 项×2B、跨度 `$80CA..$81C9`；含尾 49 项／无尾 79 项／向量未归属 0（含尾判据沿用 P5b19 三类边）。四带激活的是 49 的子集＝7／8／12／9 项 ⇒ P5b19「变的是激活了哪个子集」第一次有数字。

④ 三处对接闭合＝带 0 `idx0` 派发 724 次 ↔ P5b8／P5b12 的折半例程执行 724 次是同一批事件两种数法（折半就是 `idx0` handler 入口段本体，不是上游专门调用的服务）；P5b9 的 M 集合恒等换成可直接计算的静态含尾索引集；已发表 `K=1620` 与 `K=1623` 的差钉到 f=3225 三例（s0@144／s2@148／s3@152，thd 全 0000）⇒ 1620 是 f>=3227 窗口口径，P5b12「声称 1626 vs 入口 1623」的 onEnd 双声称结论本批不碰。

⑤ ★P5b56 那 12 例反例全部闭环（探针 `evidence/p5b57_probe_chain.js`，逐例 `p5b57_chain_cases.txt`）＝带 2 三例夹中间：`ph$1d1a1`（`enemy_spawn_sweep_d140`）写 `$43=0x25` → 同帧派发 idx37（其入口正是 `$8A51 slot_reset_motion_8a51`，也就是下一笔 `ph$08a5a:25>00` 的宿主）→ 下一 tick 以 idx0（`slot_decay_tail_81ca`）被派发、`ph$081d7` 置 bit7、内核 `thd=4000`（d=0）进入后早返 0 写回：写手选中复位 handler／复位 handler 自己把索引落 0／折半尾在 d=0 上跑，三件事一条链串起，也是那 664 次 `0→0` 折半的一种成因。带 2／带 3 另六例＝写手写 `$43=$7f` → 派发 idx127（`clear_visible_bits`，无尾），此后每个逻辑 tick 再以 idx127 派发一次，六例全 0 内核 0 写回 ⇒ 两类形态都不需要「坐标边界钳位」或「派发被抑制」的说法。

⑥ 勘正已发表措辞一处（只改跨度串）＝`p5b9_motion_dispatch_routing.md:31` 的向量表跨度 `$80CA..$81A9` → `$80CA..$81C9`（`$81A9` 跨 320 B＝160 项，与同句「128 项 × 2B」自相矛盾；128/128 逐项归属与 `handlerEntry(idx)=P[$80CA+2·idx]` 读法不受影响）。

⑦ 量具勘正四条（证据文 §6）＝★归属方向决定反例是否存在：首版正向归属（拿派发找它之后第一笔内核）在带 0 造出 6 例「无尾却挂内核」假反例，逐条全是邻帧腿，改成以内核为主语反查后全消失 ⇒ 任何「A 应当解释 B」的对账以被解释方为主语找唯一归属；★变异注入跑在归属计算之后而判据读归属结果 ⇒ `orphanK` 成 `FAIL=[]` 的构造性空变异＝「注入域必须等于判据读取域」同错第四例，新形态＝注入样本对了但判据拿的是变异前的中间结果，已改为变异后统一重算归属；C32 钉值打印串首版 `(钉 [object Object])`（运算符优先级错）；本批复现脚本首版引用不存在的 `/tmp/p56_band${t}.jsonl`（P5b56 已发表名＝`/tmp/p56_b${t}_r1.jsonl`），已统一（脚本名串勘正，归档读数不动）。

⑧ 电池＝BASE2／CAUGHT3／VACUOUS0／THROW3／BAD0，三条牙各自独立（`dropK6` 只红 C29／`idxswap6` 只红 C28／`orphanK6` 红 C31 连带 C29），THROW＝带 1 钉档跑带 0／v5 golden／文件不存在；复现 `bash evidence/p5b57_runs.sh`（四带两档 8 份 cmp 全 SAME＋电池输出与归档逐字节相同＋老契约证人 `tools/trace6_order.js` 与 `p5b55_analysis_band0.txt` 逐字节相同）。

⑨ 本批不证明＝不证因果（自然运行对账，无新增定点干预）；含尾 49 项依赖 P5b19 静态遍历，四带 C28 零违例只说明当前观测带没撞到未覆盖的进入方式，不说明遍历穷尽；「拥有内核」是内核入口口径（含 d=0 早返 709/1620）不等于产生写回；邻帧腿仍是帧归桶口径产物；不给任何索引玩法语义；四带是四张特定录像带。开放项＝静态含尾未激活索引的场景带归属（C33 观察量）、`enemy_spawn_sweep_d140` 在什么条件下写 `$43=37`、`state28_partnerlock_9321` 在什么条件下写 `$7f`、idx37 派发后索引是否恒落 0（现仅三例）、C24a 夹中间跨带 6／119／19／134 例逐条归属、TAIL-AMBIG 35 站、帧末 `dist=255`、`$03c1,x`。

⑩ 交领域线口径＝可用形式一句话：**扫描环按 `$43,x` 低 7 位选 handler，该 handler 本体含运动尾 ⇔ 恰好产生一次内核入口**（四带 tailN=K 且双向零违例）。要保留的是 handler→是否运动 的静态映射（49 项），不要把本带激活子集当常量；含尾派发≠位移发生（d=0 早返）；idx127（`$7f`）不是被抑制的运动。已投给 sub-agent（Bacon）。纪律照旧：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`。

⑪ 操作侧两条留痕。其一：并行线状态＝领域线 `b91b7e2`（P5c19b，把 v6 序号线登记进 golden 审计）、sabotage `a2fa486`（P70b）；sabotage 入库规程 v7＋可直接跑的脚本 `/home/ft/wzong/sab_commit.sh`＋说明 `/home/ft/wzong/sabotage_commit_notes.md`＋它的在飞清单草稿 `/tmp/sab_list_hint.txt`（44 项）已投进 tmux `apple-87` 输入队列（它 12-13 仍有 16 M＋27 未跟踪未提交）。其二：★共享工作区 `git status` 的 `M`／`??` 标记里有一大批是本地 main 落后造成的假在飞（本地 main 停在 `98de300`，落后 origin/main 十余笔）⇒ 判断某个文件是不是真在飞，一律用 `git rev-parse origin/main:<f>` 与 `git hash-object <f>` 比 blob，别拿 `git status` 当事实；本批实测 `tools/domain_trace.js`、`tools/trace6_order.js`、`tapes/trace_play1_v6.jsonl`、`evidence/p5b55_analysis_band0.txt` 与 origin/main 全部 SAME。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第三十八段（本批＝P5b58 索引选择账＝$43,x 由谁写／写成哪一类／值从哪来／写完有没有被读到；远端 `edf9fb3`，基线 origin/main `a683d70`＝上一段 HANDOFF；21 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 21/21 SAME）

① 动机＝P5b57 对的是派发侧（索引 → handler → 内核入口），本批对写入侧（写手 → 索引），直接回答「运动事件由谁发起、运动参数从哪里来」里「谁把 handler 换进来」这一格。新量具 `tools/idxselect_ledger.js`＝只读 v6 golden 的 `rw`＋`rd` 两条通道与 ROM 静态候选，不跑机器；判据 C34 区间恒等／C35 前缀唯一性／C36 站类纯度／C37 值来源预测／C38 含尾索引写手集合／C39 idx37 后续归属／C40 总量钉值；四带各跑首观测档与钉档两档，两档逐字节相同。

② 读数全部可被写入解释＝C34 失配 0（有先行 rw 的 rd 2479／4099／6296／11641 笔）；可静态预测那部分逐笔全中＝C37 未命中 0（命中 321／621／465／1622，不可预测 179／421／278／984；只认 CONST 单臂与 SELF_OP(ORA/AND/EOR)，候选不算证据）。C35 前缀样本四带全 0（每槽第一笔事件都是写入）⇒ 登记无证人，不判绿。

③ ★写入侧含尾索引集合与 P5b57 派发侧激活的含尾索引集合逐带完全相同（差集两侧都空）＝带 0 `{0,1,2,8,26,27,56}`／带 1 `{0,1,2,26,27,31,33,56}`／带 2 `{0,1,2,8,26,27,28,56,101,106,107,108}`／带 3 `{0,1,2,26,27,30,31,33,56}`。派发侧 ⊆ 写手侧由 C34 保证，本批新增的是反向包含（写过的含尾索引都派发到过）。

④ 两个置位站与选择事件分开了＝`ph$0a02a`(slot_reset_deactivate_a026) 与 `ph$081d7`(slot_decay_tail_81ca) 在四带的 choose（低 7 位改变）里 0 次出现，只把 bit7 置 1，从不换 handler；真正换 handler 的写入占 rw 的 48%／51%／48%／48%（240／535／355／1262 笔）；写而不派 57／241／96／437 笔主要落在这两个置位站 ⇒ bit7 侧写入本来就不参与路由。C38 的 `tailIdx` 按 post 低 7 位记账，会把 `ph$0a02a` 记到它写过的每个含尾索引名下，看「谁把这个索引换进来」必须用 `[含尾索引的选择事件]`（只统计低 7 位改变的写入）。

⑤ 各带多出的含尾索引都有真正的选择者＝带 1 idx31←`ph$0afae` idx33←`ph$0afbb`；带 2 idx28←`ph$0afbb`、idx101/106/107←`ph$1037e`、idx108←`ph$0a286`；带 3 idx30←`ph$09480`、idx31←`ph$0afae`＋`ph$094e3`、idx33←`ph$0afbb`。带 3 主力换人站＝`ph$1816d`×182 `ph$09fb3`×166 `ph$184af`×123 `ph$1322d`×108 ⇒ 激活集合随场景带变（P5b57 结论换写入侧口径复现）。

⑥ 对接＝C39 带 2 的 3 笔 idx37 派发，其后第一笔同槽写入 3/3 是 `ph$08a5a→00[slot_reset_motion_8a51]`（P5b57 的「复位 handler 自己把索引落 0」从三例扩到出现过的三例全中），带 0/1/3 为 0 笔⇒OBS；输入保真证人 `[W]` 跑在任何变异之前＝交付带 0 的 rw 500（P5b54）／rd 2479（P5b56/P5b57）／窗口 f>=3227 四分类 set233/clr231/same6/swap6 n=476（P5b54）逐数相同才继续；整份四分类 set237/clr242/same13/swap8 n=500 是本批新增读数。

⑦ 量具勘正七条（证据文 §8），其中两条是「注入域必须等于判据读取域」的新形态＝(a) 变异写 `a[i].e={...e,...}` 只改 wrapper 副本，紧随的 `rebuild()` 从 `rw`/`rd` 重建 wrapper ⇒ 变异整体丢弃、rdchg 表现为 `FAIL=[]`（假牙，第五例）；(b) `feederOf` 是 const 且定义在变异之后 ⇒ 取样 ReferenceError；(c) `SS.motionTailOf(i)` 恒返回对象（无尾 `kind==="none"`），当布尔用永真 ⇒ 首版 C38／tailChoose 实为「全部索引的写手映射」并把 selfop／dropRw 取样域误判为空，含尾＝`kind∈{kernel,tail9}`，修正后才与 ③ 对上；(d) 判据的报错路径也要证人——C37 未命中样本记在 `o.pred.badEx` 而建表用的是 `o.badEx`，四带全命中 ⇒ 该路径从没跑过，直到 selfop 才炸成 TypeError；(e) 电池首版没带 `--pin` ⇒ C36/C38/C40 三条牙 VACUOUS（第六例：判据读钉档，电池档位没给钉档）；(f) 合并表排序缺 tie-break ⇒ Python set 哈希随机化让同一份钉档两次生成行序互换；(g) `p5b58_runs.sh` 缺 `set -e` ⇒ 一次复现失败被后续步骤的成功掩盖（复现脚本自己也要有牙）。

⑧ 电池＝BASE2／CAUGHT6／VACUOUS0／THROW4／BAD0，预期跑前写死且比对用**精确集合相等**（共红在跑之前写死，不许事后追认）＝rdchg→`C34(3)`／bitflip→`C36(1)`／selfop→`C37(3)+C40(3)`／tailchg→`C38(1)+C40(3)`／dropRw→`C40(7)`／idx37→`C34(2)+C39(2)`／prefixchg→抛（C35 样本 0＝构造性空变异被取样守卫拒注入）。selfop／tailchg 连带 C40 的 choose／chooseN／tailChoose 是数据形状决定的（可预测站写的低 7 位全是含尾索引，且没有「可预测＋写而不派」样本），不隐瞒也不声称独立。复现 `bash evidence/p5b58_runs.sh`（四带两档 8 份 cmp＋钉档可重复生成＋合并表＋电池归档 cmp＋老契约证人 `tools/trace6_order.js` 与 `bash evidence/p5b57_runs.sh` 全过，留痕 `p5b58_repro_logs.txt`）。

⑨ 本批不证明＝不证因果（无新增定点干预，改 `$43,x` 会怎样仍只有 P5b10 的 E-B）；C35 无证人、C39 只有三例；C37 只覆盖可预测子集（多臂 CONST 与 TABLE_Y/IND_Y/VAR/CALLER_A 全记不可预测，不表示无规律）；C38/C39 依赖静态归属与含尾遍历，零违例不等于穷尽；「写而不派」是通道口径，不解释程序为什么这样写；不给索引玩法语义。开放项＝多臂站臂选择判定（`ph$184af`/`ph$0a02a`/`ph$12a00`/`ph$1038a`/`ph$087b3`/`ph$0868d`）、`enemy_spawn_sweep_d140` 写 37 与 `state15_init_8d91` 写 `0xb3`、`state28_partnerlock_9321` 写 `$7f` 的条件、静态含尾但四带未激活索引的场景带归属、P5b51 §8 TAIL-AMBIG 35 站、`dist=255`、`$03c1,x`、C24a 夹中间 6／119／19／134 例归属。

⑩ 交领域线口径＝每个含尾 handler 索引都由具体某一站写入，且四带里每一次派发读数都能被同槽前一笔写入逐字节解释（失配 0）；两个置位站从不参与选 handler；换 handler 的写入约占全部写入的一半。三条不要＝不要写「写入即生效」（写而不派 57／241／96／437 笔）；不要把某带的含尾索引集合当常量（7／8／12／9 随带变）；不要从「索引由谁写」直接跳到「玩家意图」，臂选择判定仍是开放项。已把本批口径发给领域线 sub-agent。

本段纯追加 25/0（首版自述写成 22/0，`git diff --numstat` 实测 25/0；自述行数也要有证人）。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。


## 第三十九段（本批＝P5b59 臂归属账＝多臂写手站这一次写的是哪条臂；远端 `b1ee9fd`，基线 origin/main `bf8f782`＝上一段 HANDOFF 勘正；22 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 22/22 SAME）

① 动机＝P5b58 答了「`$43,x` 由哪一站写」，但同一个站为什么会写出不同的值、这一次走的是哪条臂没有交代。新量具＝`tools/armselect_ledger.js`（只读 v6 golden 的 `rw` 通道＋ROM 静态候选，不跑机器；判据 C41..C47；四带各跑首观测档与钉档两档，两档逐字节相同）。零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，Rust 领域 crate 零改动，golden／采集器／已发表判据工具与 idiom 文档零改动。

② ★寄存器勘正＝`SS.allSites` 219 站助记符分布 `sta=214／sty=4／inc=1`。四个 `sty $43,X`（`ph$184af` slot_selector_a_845c／`ph$1827a` window_state35_8253／`ph$182aa` window_state3b_8286／`ph$182f1` state4f5x_classifier_82cb）的值来自 **Y**（每条臂一条 `ldy #imm`），P5b58 的值来源候选列对它们取了 A ⇒ 那四站的 kind／alts 不可用。按 Y 重算并逐带核对观测 post：184af 候选 9 值 ⇒ 2d/2f/33；182aa 候选 [3b] ⇒ 3b×3；182f1 候选 [4f,50,51,52] ⇒ 50/51；1827a 候选 [35,39] ⇒ 四带 0 笔（缺样本不等于它不是 sty）。★P5b58 已发表读数不受影响的理由＝那四站在 P5b58 的分类里全是 `nopred`（182aa 记成 VAR），从未产生过一次逐笔预测。证人＝C44 逐带 1／2／1／3 站＋电池 `regfix184af`（假装它是 sta ⇒ A 侧候选变空 ⇒ C44 与钉档差 1 且 C41 一侧冒出 11 笔「CONST 但候选为空」OBS）。

③ ★C42 比较链臂规则命中 9/9（只有带 2 有样本，带 0/1/3 各 0 笔登记 OBS 不判绿）＝规则从 `ph$10368..ph$1037e` 的字节读出（`v=pre&$7f`；`v===$6a→$6b`、`v===$6b→$65`、否则→`$6a`），工具启动时先逐条自检这段字节（助记符＋寻址方式＋立即数＋四条分支目标＋读写之间无 `sta`），不符直接抛。带 2 的九笔＝f8376/8390/8804 槽 4、f8930/8944/8958 槽 5、f10501/10515/10529 槽 4，`pre` 只有 `ec/ea/eb`，写 `6a/6b/65` ⇒ 按 P5b57 的跳板定标（`2×(v&$7f)`）换成索引就是 106→107→101→106 的三循环：这一站自己把索引在三个含尾 handler 之间搬，不是外部为槽选 handler。

④ C41 臂覆盖四带全 0（CONST 类站的观测 post 全落在按正确寄存器算出的候选集内）；C43 臂激活集合与 C47 十项总量在钉档复算档下失配 0。C46 函数性观察＝「同 pre 不同 post」的组四带 9／11／9／12，全部落在值来自内存或多臂 `ldy` 的站（0ae63／13139／0af90／0af24／13859／0afbb／184af／182f1）＝预期不是反证；`ph$1037e` 的三臂被 `pre` 完全分开；`0a02a`／`09fb3` 是 SELF_OP（`post=f(pre)`）不是多臂。

⑤ 量具自纠七条（证据文 §7 加两条操作侧）＝`node --check` 首版不过（Python 补丁的转义把 JS 字符串写成 `||"\"`）；`ruleChk()` 拿 `d.imm` 比零页变址指令（该字段是 `zp`，`imm` 不存在）⇒ 启动即抛「期望 #43 实得 #00」；同段自检里寻址方式只解构不参与判断＝一条没有证人的期望；分支目标首版漏两条 `bne ph$1037e`，补齐四条；头注把钉值判据写成 C46（C46 是计数打印行，钉值比对是 C47）且漏写「rule 档必须在带 2 上跑」；★四带首观测档归档混进复现包装脚本 `echo rc=$? >>` 追加的最后一行，被 `runs.sh` 的 `cmp` 抓住；修的时候对 band1/2/3 重复跑了一次 `sed -i '$ d'`，把真尾行 `FAIL=[]` 也删掉了，同一条 `cmp` 第二次抓住 ⇒ 归档改由工具直接重导，不再手工删行。

⑥ 变异电池＝BASE2／CAUGHT4／VACUOUS0／THROW5／BAD0（`evidence/p5b59_battery_out.txt`），预期跑前写死＋精确集合相等＋所有变异档一律带 `--pin`（P5b58 第六例教训在本批的第一件事）＝`postout3`→`C41(3)+C43(2)+C47钉值(3)`／`rule1band2`→`C42(1)+C47钉值(2)`／`rule1band0`→THROW（该带该站 0 笔⇒取样守卫抛）／`regfix184af`→`C44(1)+C47钉值(2)`／`regfixAlreadyA`→THROW（守卫自己也要有证人，否则「regfix 能红 C44」可能靠改错站凑出来）／`dropEv3`→只 `C47钉值(3)`（删事件这类变异只有计数钉值是牙：`actArm`／`multiArm` 是集合口径不是计数口径）／THROW 另有跨带钉档、v5 golden、缺文件。复现 `bash evidence/p5b59_runs.sh`（首行 `set -euo pipefail`；四带两档 8 份 cmp＋钉档可重复生成＋探针＋合并表两次生成 cmp＋电池 cmp＋关键读数显式打印＋老契约证人 `trace6_order` 与 `p5b58_runs.sh` 全过），留痕 `evidence/p5b59_repro_logs.txt`。

⑦ 本批不证明＝不证因果（无定点干预；C42 只说给定 `pre` 时 `post` 必然如此，不说程序为什么走到这条臂）；`ph$184af`／`ph$182f1` 的臂选择条件未取证（臂前是 `bcs`／`bpl` 一类分支，进位与正负从哪来没查；C45 的「同 `st` 不同 post」既不支持也不否定 `st` 决定臂）；C42 只有带 2 的 9 笔、`pre` 只有三种取值、else 支只在 `v=$6c` 上被观测；臂候选是线性反汇编并集不分控制流，C41 零违例是覆盖性检查，不等于候选集就是该站取值域；不给任何索引玩法语义。开放项＝两条臂条件、`ph$1827a` 落在哪些场景带、`enemy_spawn_sweep_d140` 写 37 与 `state15_init_8d91` 写 `0xb3`、`state28_partnerlock_9321` 写 `$7f`、静态含尾未激活索引的场景带、TAIL-AMBIG 35 站、帧末 `dist=255`、`$03c1,x`、C24a 夹中间 6／119／19／134 例。

⑧ 交领域线口径＝`ph$1037e` 是由 `$43` 自身低 7 位决定的三循环路由（106→107→101→106），领域上是「状态自己在几个动画／运动 handler 之间前进一格」而不是外部派发；任何「谁写了索引」的表述必须带寄存器（sty 站由 `ldy #imm` 决定，不由 A 决定）；候选集包含观测值只是覆盖性检查，不要把 `alts` 当状态机取值域，也不要从「候选有哪些」跳到「玩家意图」。已投 sub-agent（Bacon）。

⑨ 并行线与操作侧留痕＝sabotage 入库规程升到 v8：`/home/ft/wzong/sab_commit.sh` 的作者可用 `SAB_COMMIT_NAME`／`SAB_COMMIT_EMAIL` 覆盖（缺省 wuyi），清单 `/home/ft/wzong/sab_list_hint.txt`（与 `/tmp` 同名副本同步）按 `git status` 重导成 45 项、新增 `domain_screen_pin_tests.rs`（首版 44 项是 `sed 's/^.[ ?]*//'` 的字符类里没有 `M`，`M ` 前缀没剥掉，整批会报 `MISSING`）；tmux `apple-87` 队列里那条写着 44 项的旧消息用 `shift+←`（它界面自标的 edit last queued message）拉回输入框再 `Ctrl+U` 清空，补投更正（没按 `Esc`，它当前回合没被中断）。它名下 45 个文件仍未提交，远端 sabotage 最新仍是 `a2fa486`；本批 22 个路径全部逐 blob 验 SAME，`implementations/rust/**` 与 sabotage 零 stage。本段纯追加 20/0（`git diff --numstat` 实测）。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第四十段（本批＝P5b60 臂条件账＝`sty $43,X` 四站这一次为什么写这个值；远端 `ca2fea1`，基线 origin/main `98fd407`＝sabotage P72b；23 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 23/23 SAME）

① 选题＝答 P5b59 挂的账「`ph$184af`／`ph$182f1` 的臂前是 `bcs`／`bpl`，进位与正负来源没查」。这一层不是"谁写了索引"（P5b58 已答），也不是"这一次取哪条臂的候选"（P5b59 已答），而是**什么条件把执行送到这条臂上、那个条件由谁决定**。零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、Rust 领域 crate 与 golden／采集器／已发表判据工具／idiom 文档一字未动。

② 量具四层，★旗标配方求值只有一份实现 `tools/armcond_recipe.js`（静态层与分析层 require 同一份＝不许各写一份；任何读数缺失一律 `bad=true`，宁可报"没证人"不许蒙一个走向）：`armcond_sty_static.js`（静态层，不跑机器：守护分支／臂分支／旗标来源三分／`ldy` 割集）→ `armcond_sty_life.js`（动态层，跑机器采 E/B/O/L/S/W/R 七层现场，挂点全部由静态产物 `evidence/p5b60_static.json` 推导＋逐条字节自检）→ `armcond_sty_pred.js`（分析层 C0..C5）＋ `evidence/p5b60_witness_static.py`（已发表静态件三条证人）。

③ 静态读数（与带无关）＝已证例程 919、CFG 节点 20713、`$43,x` 写手 117 站里 `sty $43,X` 恰好 4 站；分支合计 31＝守护 9＋臂 22，可复算 26／UNSUPPORTED 5，静态定死 恒taken 1；★旗标来源三分 **inline 26／jsr 5／entry 0**；四站 `ldy` 割集＝是 4/4（删掉这些 `ldy #imm` 装载点，入口到不了那条 STY）。

④ 结论一 **值是从立即数表里挑一条，不是算出来的**＝四带 239 笔 sty 逐笔写入值＝本次调用内最后一条 `ldy #imm` 的立即数（C1 mismatch／outOfSet 四带全 0）；带内只用候选值域的一小撮——`184af` 静态 9 值带内只见 2d／2f／33，`182aa` 只见 3b，`182f1` 只见 50／51，`1827a` 四带 0 笔（值域宽窄≠频度，与 P5b59「名册宽窄≠游标推进频度」同形）。

⑤ 结论二 **五条 `bcs` 臂把判定权交给子程序**＝来源是 `jsr $84c6`(×2)／`$8587`／`$853c`／`$8564`；静态层按 fail-closed 判 UNSUPPORTED（链顶先撞上 `jsr`）不硬凑配方，动态层挂在那条 jsr 的**返回址**取回传旗标，C4 四带样本 28／219／28／304，进位矛盾 0、走向矛盾 0、无返回址读数 0 ⇒「分支现场进位＝那次 jsr 带回的进位，且 jsr 与分支之间没有别的旗标改写者」；★这四条子程序内部算什么本批一个字不解释。

⑥ 结论三 内联臂的位从哪个字节读＝`lda $0446,X`→N（四站共用这张槽位状态字节）、`cmp $827d,X`／`$8280,X`／`$82c5,X`→C|Z、`and #$c0`／`#$c`／`#$8`→Z|N、`asl a`→C 且吃的是**入口 A**（调用方交给例程的现场，不是站内读数）；`ldy #$4f` 使 `bne ph$182de` 静态定死恒 taken，但**四带零样本＝这条定死至今没有动态证人**（登记 OBS，不写成成立）。

⑦ 结论四 **「有资格写」≠「带内写了」**＝`ph$1827a` 静态在册、四带 0 笔，且带 0／带 2 它的宿主例程 `window_state35_8253` 各被调用 19 次，19 次全被守护分支挡在那条 STY 之前。

⑧ 交付跑＝四带动态层各两跑逐字节相同（且与上一轮同名文件逐字节相同）＋分析层各两跑 stdout 与 pinout 逐字节相同＋四带 FAIL 全空（C0 other=0／未反解 W=0；C2 矛盾 0；C3 一致 151／374／155／553 缺读数 0 同调用内算子多笔 0；C4 矛盾 0；C5 逐站 S=W 且值多重集相同）；电池＝**BASE2／CAUGHT6／VACUOUS1／THROW3／BAD0**；复现 `bash evidence/p5b60_runs.sh`（静态层可重复生成＋三条已发表件证人＋老契约证人 `trace6_order` 与 `p5b59_runs.sh` 全过）。

⑨ ★量具自纠六条（证据文 §8）＝(a) 电池首版**两条构造性空变异跑成 BAD**：obs 靶子取 `sorted(keys)[0]` 恰好是配方入口伪键 `entry_a`（没有 mem、也不被 `a_load` 读＝"注入域必须等于判据读取域"同错再现），recipe 靶子改 `and #$c0→#$ff` 而那条分支只判 C（`and` 只动 N/Z）⇒ 新靶子规则跑前写死"必须纸面上可证明被判据读到的那一位一定翻"；(b) 头注勘正——原写"把 `armcond_static.js` 的 `--json` 产物与 `p5b51_sites.json` 逐字节比对当证人"实跑不成立（那份归档只有 `sites4a` 一个键），换成三条能成立的投影证人（cfgNodes 20713 相等／`writers43` 里 sty 四站逐站相同／`sites4a` 99 条三元组同序相同）；(c) 静态层首版 CFG **一条跨例程边都没建**（本核 `dec()` 只在相对分支上填 `target`，jsr/jmp 走 `o.abs` ⇒ `nodes.has(undefined)` 全 false，CFG 碎成直线整批走空）；(d) 挂点安装顺序＝执行顺序，`[E]` 必须最后装（首版 `[O]` 跑时 CS 未建立 ⇒ 假丢弃 65／176／67／275 笔）；(e) 解码器 `text` 把 `ph$1845c`／`ph$18299` 打成 `asl #$90`——6502 没这条指令，真语义 `ASL A`（`md="c"`、`len=1`），判据取 `mn+md+len` 不受影响，但照 text 读代码的人会读出一条不存在的指令；(f) 零样本三层一律降 OBS 不升格。

⑩ 本批不证明＝不证因果（自然运行下的现场复算，**无定点干预**）；不证那四条子程序算什么；不证静态名册穷尽（CFG 过近似只保证"报出的条件成立"）；不证带内未出现的臂永不被走到；不给玩法语义（`$0446,X`／`$827d,X`／`$82c5,X` 含义一个不解释）。开放项＝bcs 臂子程序谓词、`ph$1827a` 守护在什么场景带才放行、`ph$182de` 定死条的动态证人、各带 10~15 条零样本臂分支、★定点干预（翻 `$0446,X` 的 bit7／翻一次 jsr 的进位，看臂与最终索引是否按预测改变）。

⑪ 交领域线口径＝索引值＝**候选表＋选择条件**，不要写成算术派生值；不要引用静态值域当带内取值域；那五条 `bcs` 臂在谓词取证完成前**不得写成条件表达式**（写"由未取证的子程序谓词决定"合法，猜条件是违规）；"例程被调用"≠"写了索引"。已投领域线 sub-agent。

⑫ 并行线与操作留痕＝sabotage 远端 `98fd407`（P72b；tmux apple-87 那条卡在输入框/队列的旧消息已用 shift+← 撤回并补投 v9 更正，其 8/8 文件逐字节 SAME，无需再处理）、领域线最新 `b91b7e2`（P5c19b）；本地 main 仍停在 `98de300`（不要推、不要 reset，共享区禁 reset）；共享区 `git status` 本轮实测 309 条里 **297 条是假在飞**（逐 blob 比对与 origin/main 相同），真在飞只有 sabotage 线名下两件（`sabotage-semantic/src/lib.rs` 与未跟踪的 `domain_sound_wiring_tests.rs`，apple 名下）＋两个 `p5b52_ivdiff_*.txt`（P5b52 遗留、已发表证据文没引用它们 ⇒ 本批不补档，谁先引用谁补）；共享区 `HANDOFF.md` 本段已同步成"远端版＋本段"（改前实测本地独有行 0 条，安全）。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线零 stage。

## 第四十一段（本批＝P5b61 四条 bcs 臂子程序的谓词取证；远端 `687bd44`，基线 origin/main `b4fc9ee`＝sabotage P69b-2；19 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 19/19 SAME）：

① 选题＝答 P5b60 挂的账「五条 `bcs` 臂的进位由那次 `jsr` 带回，可子程序内部算什么」。层级＝再下一层：那个把执行送上某条臂的条件本身怎么算出来。做法＝把"算什么"变成**能从 ROM 字节复算的规格**，动态层只负责把真实现场交给解释器，分析层逐字段对拍。

② 量具四层 `tools/armcond_sub_{spec,model,probe,pred}.js`（静态规格→解释器→动态采集→分析对拍）；地址／常数／表**只有一个来源＝静态层**，动态层与分析层各抄一份的老毛病本批一条没犯。

③ 静态规格＝十条例程（四根 `log$84c6/$853c/$8564/$8587` ＋ 六叶 `log$85f9/$862a/$863b/$8648/$867b/$8715`；每条只在物理槽 6 有一份同字节拷贝，逐字节验过）／可达 196 条指令／去重 52 条边／未支持 opcode 0／watch 触点 106 个，数组基址全部由可达指令操作数推导。

④ 结论一 四根共同骨架（从 ROM 字节读回，不含推断）＝入口守护 → `lda $19←start` → 循环头 `ldy $19` → `jsr $85f9`(owner 闸) → [`jsr` id 闸] → `lda #A; jsr $8648`(距离闸) → `sec;rts` **就地采纳**；下一槽 `inc $19` 比界；走完 `clc;rts` 判拒。四根的守护、`$19` 起-界、判据链、参数行 A、采纳腿额外写逐项列表见证据文 §1.1。

⑤ 结论二 **带内为真的次数极少**：四带调用 28/219/28/304，出口 `C=1` 只有 0/2/0/3，全部采纳 `log$8486` mid → `#$2f`；`lo($11)`／`hi($31)`／`any($30)` 三条采纳腿四带零样本（OBS，≠不会走到）。漏斗改**纯机器侧**（首版拿模型叶进位算 pass＝与静态分类互为循环论证）：绝大多数调用死在 owner 闸，进距离闸每带个位数，四带采纳合计 5 次——"谓词算得出"与"谓词为真"差两个数量级。

⑥ 结论三 ★**采纳＝循环内就地返回 ⇒ 扫描次数天然少于静态宽度**：C6 首版写成"owner 访问次数恒等于静态循环宽度"，把三条真采纳调用误判成失配（带 1 一条、带 3 两条）。改成 guard/loop/adopt 三条腿各自给等式，只用机器读数＋静态规格，不经模型。

⑦ 结论四 `flow_neg16` 取负腿在单带内只有单向覆盖：带 1 的 12 次距离闸全走取负腿 `log$8726`，带 3 的 14 次一次没走 ⇒ 单带样本不足以给这条数据相关分支的两臂配证人。

⑧ 环境旁证：带 1/带 3 分别有 21/72 笔 watch 地址上的写来自名册外 14 个 IP（`ph$1c680` 一族），落点只有 `$19 $1a $1b $1c`＝与本族复用同一批零页参数单元。口径＝该次调用从对拍剔除并单独计数；★降级是**环境事实**不是本批失败（首版当硬失败，带 1/带 3 假红），也不声称它们是 NMI。

⑨ 交付＝`bash evidence/p5b61_runs.sh` 端到端**一次**（日志 `evidence/p5b61_gate_full.txt`）：静态规格＋四带动态层各两跑逐字节＋四带分析层各两跑逐字节且 `FAIL=[]`＋电池吃本次动态层产物，全部与入库件逐字节相同；电池 **BASE5/CAUGHT10/VACUOUS2/THROW4/BAD0**。

⑩ ★量具自纠两条（证据文 §8 第 10–11 条，前面九条不动）：(a) **电池的基线输入挂在一条没登记过的临时路径**——`ev()` 写死 `/tmp/p61_probe{0..3}.jsonl`（开发期手工批处理 `/tmp/p61_bands.sh` 的落点），与 `runs.sh` 的 `$W/probe$b.jsonl` 素不相识 ⇒ 清过 `/tmp` 就 ENOENT，更糟的是可能拿**旧工具字节**产的 jsonl 当基线而无人察觉（变异是在基线记录上改写再喂分析层，基线错了整套 FAIL 集合失去意义）。改成 `$P61_LIFE_DIR` 单一来源＋缺文件**启动即抛**（实测 rc=1、报文点名缺哪个文件），`runs.sh` 显式传 `P61_LIFE_DIR="$W"`；旧那份与 `runs.sh` 那份四带逐字节 SAME 只能算事后证人，正说明路径不该有第二个来源。(b) **`p5b61_runs.sh` 首版一次都没跑到底**：第 15 行重定向写成 `>/ "$W/spec.out"`，bash 把 `>/` 解析成"重定向到 `/`"，脚本死在第一步（实测报文"行 15: /: 是一个目录"）——也就是说 §12 那条"全部与入库件逐字节比"在写作时一次都没兑现，读数全部出自手工分步跑。教训＝**复现脚本写完必须当场跑一遍**。

⑪ 本批不证明＝不证因果（自然运行现场复算，无定点干预；翻 `$446,X` bit7／翻一次 jsr 进位＝P5b62）；不证带外（四带是四张特定录像带，带 2 由带 0 加两处 poke 构成＝半独立带）；不给玩法语义（`$43&7f` 值域、`$3c&$c0==$80`、`$bf` 类值、`$63,X^$1c`、`quad_params_row` 六个界限一个不解释）；不证名册穷尽；不证 `$19` 的所有者（§7 至少另有 14 个写点）。开放项七条见证据文 §10。

⑫ 交领域线口径六条（证据文 §11，已投领域线 sub-agent）＝谓词**可复算但带内为真极少**，不要按"四个索引都会出现"建表；谓词输入是**运行时状态向量**不是索引的函数，不要把"某槽当前属于哪一类"缓存成常量；`lo` 采纳腿会**改写判定输入**（`$44a,X`、`$446,X` 两次写，终值查 `$851c` 表）⇒ 判定不是无副作用查询；装载索引＝候选表里的立即数＋选择条件，不得写成算术派生值；采纳是**在扫描循环中途返回** ⇒ 领域事件顺序应写"扫到第 k 个候选即命中"（出口 `$19` 读数 k=2..3）；三条采纳腿与取负腿的四带零样本不得建模成"永不发生"。

⑬ 并行线与操作留痕＝sabotage 远端 `b4fc9ee`（P69b-2；此前 tmux apple-87 队列里那条 v7 旧消息已撤回、以 v8/v9 为准，apple 名下 P73a/P69b-2 均已入库并逐字节 SAME，**无需再处理**）、领域线最新 `b91b7e2`（P5c19b）；本地 main 仍停在 `98de300`（不要推、不要 reset，共享区禁 reset）；入库通道＝`bash /home/ft/wzong/sab_commit.sh <清单> go "<msg>"`（fetch→临时 detached worktree→只 add 清单→push HEAD:main→逐文件 blob 比对→清理），本批 19/19 SAME；共享区 `git status` 真在飞仍只有 sabotage 名下两件＋两个 `p5b52_ivdiff_*.txt` 遗留。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线零 stage。

## 第四十二段（本批＝DD2 领域线 P5c20 参数身份＝第三证人；远端 `0e3257f`，基线 origin/main `43d91dd`＝sabotage P74a；5 个路径＝`implementations/rust/crates/games/double-dragon-ii/{src/trace.rs,src/golden_audit.rs,golden-manifest.sha256.txt,tests/param_identity.rs}` ＋ `specs/gamediff/README.md`，逐文件 blob 比对 5/5 SAME）：

① 选题＝主 agent 点名的分工缺口：「K 事件的 θ/d ＝ 该槽同帧 `$030F`/`$0316`」这条**配对关系**此前只有 JS 侧 `workshop/tools/motion_verify.js` 一个证人，而 Rust 的 R-MOVE-1 测试吃的是**事件自带参数** ⇒ 只证了"给定 θ/d 时的数值律"，从未证"θ/d 确实是派发现场读到的那两个字节"。本批立第三层＝**参数身份**：`tests/param_identity.rs`（新，21 条）只吃 v6 的 `f`/`mev` 与 v3 的 `f`/`ang`/`dist`，归因规则在测试里自写，**不导入 JS 配对的任何中间结论、也不与它比数**。三层分工（JS＝配对关系存在／R-MOVE-1＝给定参数时的数值律／本批＝参数身份）写进契约文档，任何一层不得冒充另一层。

② 判据口径＝**执行流顺序（v6 `@n`）＋P5b50 帧归属**（帧边界能坐在一次逻辑 tick 中间 ⇒ 同一次 tick 的站点最多被拆到相邻两帧）⇒ 候选窗口 {F,F−1}，**按 `@n` 而非帧桶**走；归因**逐槽单调**（全局单调是错公式，实测会造 11 处假违反）。★帧桶口径被本批钉成"已被否证"并留可执行证人 `the_frame_bucket_accounting_is_refuted_by_22_kernels`（22 笔 K 在自己桶里读不到 θ，21 笔在前一桶配对）。

③ 读数（全文件 6000 帧／带 0＝`play1` f≥3227）：K **1623**（槽 0/2/3＝401/649/573）／带 0 1620；d＝该槽帧末 `dist[F]` **1623/1623**；θ＝`ang[F]`／`ang[F−1]`／两者皆非 **1601/22/0**；配对落 F／落 F−1／配不上 **1601/21/1**；逐槽归因倒流 **0**；d 在两帧同值 1484（⇒ 被识别的是这一**对**参数，单个 d 选不出帧）；`@n` 恰为 1..7303 稠密无重。跨文件证人＝v3/v6 帧号对齐 0 差、`mev` 剥 `@n` 后逐行相同、`ang`+`dist` **168 000** 格 0 差（否则"配对"是在比两次录音）。

④ **唯一残差登记成开放项，没有放宽任何阈值**：`@1835`/f3584/槽 2/θ=`$50`,d=5（F 帧末=`$40`,5；F−1=`$50`,2 ⇒ 没有任何单一帧末解释这一对）；配一条可执行翻案证人（**temp 副本**里把该 θ 改 `$40` ⇒ 失配归 0、其余 21 笔窗口案例不动、跑完仓库 v6 按钉值复核逐字节未变）。旁证（python 现场复算，**不是 CI 证人**）＝紧挨它前一笔 `@1834`＝`W2:ph$0826e:02>05`（同槽 `$0316` 装载、同帧桶）、全文件 `post==5` 的装载写 10 笔全部出自 `ph$0826e`、带 0 帧末 `dist==5` 的样本只在槽 2/3。

⑤ v6 从"只登记"升成"内容钉"：进 `CHANNELS`（第 25 条 helper／第 24 个不同文件）＋进 manifest ⇒ 清单 23 pinned＋5 unconsumed → **24 pinned＋4 unconsumed**（`trace_play1_v6.jsonl`＝`093b9fed…d82f6`／3 099 634 字节，claim 手写、生成器只搬运不编造）；对 P5c19b 那两句"仍无 v4/v5/v6 读者"**只就 v6 声明作废**（v4/v5 照旧）。★A-5/A-6/A-7 三行**照旧 `satisfied_by: None`**：新读者只把 `K` 载荷类型化，`rd`/`we`/`rw` **只取 `@n`、一个载荷都不读**——退役一行＝真去读那一行要的载荷，而不是打开恰好装着它的文件。

⑥ 变异电池：内置 B1..B9（夹具／真数据两路，每条只动该动的腿；B3·B7＝换 `@n` **只有**倒流腿动；B8＝**配对腿看不见截断**，抓它的是样本数下限＋`@n` 稠密性；永久空变异自检＝`the_clean_fixture_is_silent`，夹具里**装着**一条前一帧配对＋一条两帧同值 ⇒ 沉默不是靠无视窗口换来的）；清单级 X1 改一个 hex ⇒ 4 红而**配对腿全绿**／X2 字节数写错 ⇒ 3 红（只 size 类，哈希腿不动）／X3 删条目 ⇒ 5 红（含"盘上有未登记文件"证人）／X4 凭空登记 v9 ⇒ 3 红而 `param_identity` 21 全绿；源码级 S1 只删 `CHANNELS` 里 v6 那条 ⇒ **恰 2 红**＝编译期读者清单＋本批接线证人（＝"删了它只红它"）。★**半空登记**＝窗口"深度只到 1 帧"这条上限在真数据上无判别样本（放宽到 {F..F−3} 在带 0 零红），唯一证人是夹具，不当已验证的经验边界。

⑦ ★本批自己撞上的"产物绑定"一条（时间戳版本）＝变异电池用 `cp -a` 还原被改过的源文件时**保留了原 mtime** ⇒ cargo 认定产物仍新鲜、把"删掉 `CHANNELS` 条目"那次构建的 `lib` 继续链下去 ⇒ 随后一次全量跑**假红 2 条**（两条都在说 v6 没登记，而文件里那条明明在且与改前逐字节相同）；`touch` 后重跑＝309/0/1。⇒ **还原之后必须 `touch` 或 `cargo clean -p`："仓库字节已回原"≠"构建产物已回原"**；根因判词与跨批归纳口径归取证线那一段 HANDOFF（段号按落地次序，不预占），本段只登记这条实例。顺带修掉自己写的一条泄漏＝B9 原先"跑完再手工 `remove_file`"，断言先 panic 就跳过清理 ⇒ `/tmp` 留 3 MB 变异副本（实测 9 份残留，其中一份是整份 v6 的变异拷贝）；现在改成带 `Drop` 的 scratch＋"目录不许活下来"硬断言，证人＝把 `replay_mutated_copy` 里内核数断言改成 `KERNELS+1` 逼出 panic：该条 FAILED 而 `/tmp/dd2-p5c20-*` 计数仍 **0**（跑前跑后各数一次）。

⑧ ★规程补条（协调者令，三线通用）＝**远端事实只认 `git fetch && git ls-remote origin refs/heads/main`（或 `git log -1 origin/main`），临时 worktree 的 HEAD sha 一律不作为"已入库"证据；push 之后必须再 `ls-remote` 复述一次新 tip**。本批实例＝领域线一度把 `c05c0d6` 当远端 tip，实测 `git cat-file -t c05c0d6`＝不存在、`ls-remote`＝`43d91dd`（sabotage P74a 07:27:31Z 抢了一格）⇒ 那次 `go` 根本没落地，按新规程重推得 `0e3257f`（父＝`43d91dd`，5/5 SAME）。HANDOFF 段号一律按**远端实际落地次序**，写作时不预占号（契约文档里对"取证线同批那段"的引用已改成不记号）。

⑨ 交取证线两条：(a) **两个读者集合互为证人**——本 crate 的读者集合（编译期 `CHANNELS` 清单＋`every_audited_file_on_disk_is_registered`）与取证线各 reader 打开的文件，各自都对"数据在磁盘上、名册里没有"负有被变红的义务 ⇒ `tapes/` 在已登记 **28 份 `.jsonl`**（24 pinned＋4 unconsumed）之外新增任何一份，两边都该被揪出来，不是本线单向能力。本线这半已核实（X3 就是它的牙）；**对侧那半本批没能自行核实**（`grep -rn readdirSync workshop/tools/` 里没有工具枚举 `tapes/*.jsonl`，只有 `band_survey_pad2007.js` 枚举 `tape_*.json`）⇒ 对侧证人形状请取证线指认。(b) 已商定**不给 `evidence/` 那族中间产物做逐份 jsonl 哈希清单**（复现脚本自持输入＋自产全部钉档、日志逐条 `cmp`＝出处已闭合／身份测试把"盘上有未登记的同类文件"判红＝发现性已闭合／哈希把能一眼审阅的清单换成几百行十六进制而代价落在每次日常 review）——**闸门日志的读者是人，通过与否必须能一眼判定**；本清单继续只管"领域差分真读到的字节"，不扩张成对侧工件的影子账本。

⑩ 本批不证明＝不证帧末＝判定时刻（恰恰被那笔残差否证）、不证 `$030F` 是谁写的（该字节无写事件通道，"θ 来自前一帧"是推断不是直证）、不证 `d=5` 的来路（A-7 仍开放）、不证带外（带 1/2/3 无事件级 golden，全部读数都是带 0）、不证任何玩法语义与因果（零定点干预）。边界照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不接、不建模 tick／扫描环／间接跳转表、「`$E0` bit4 控制快慢道翻转」与「bit4 从哪里来」不合并、`d=5`／`ph$0826e`／残差那一格都不进领域模型当规则。

⑪ 验证读数＝`cargo test -p double-dragon-ii --offline --no-fail-fast` 在**干净 worktree（基线 `43d91dd`＋本批 5 文件）**跑出 **309 passed / 0 failed / 1 ignored**（20 个 `test result:` 行，含 doc-test；比上批 +21）；`cargo fmt -p double-dragon-ii -- --check` OK；`cargo clippy -p double-dragon-ii --offline --all-targets` **0 warning**。`implementations/js/**` 本批**零写入**（近 60 分钟内被改的只有取证线 `p5b62_*`/`p62_*` 与 sabotage 名下 HANDOFF），sabotage 零改动零 stage，**未 stage 任何 js 侧文件**——实测对 `origin/main` 未跟踪的 evidence 共 **32 件文件**（`p5b62_*` 16 件／`p62_diff_*` 7 件／`p62_iv_*` 7 件／`p5b52_ivdiff_*` 2 件，逐条 `git rev-parse origin/main:<f>` 判"确不在远端"），另有一个 12-10 就在的 `evidence/__pycache__/`（里面是 `p5b34/36/37/c7_recompute` 的 `.pyc`，与本批无关，也没人跟踪它）；这 32 件是取证线在飞的闸门产物，归它自己提交。主 agent 让本批"另加 30 件 evidence"这条**没执行**：它与"js 侧对本线只读"的硬边界冲突，且与 (b) 那条"不给对侧工件做影子账本"的裁决方向相反 ⇒ 已回问要点名哪 30 件、以及是否改由取证线自己提。

⑫ 并行线＝取证线 P5b62 交付闸门在跑（其 (a) 证人允许集＋W1b、(b) 漏列 `--tape` 的七件重生成，与"手工分步产的钉档不算交付件"的判词归它那一段）／sabotage `43d91dd`（P74a）；本地 main 仍停 `98de300`，不推不 reset。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/js/**` 只读。

## 第四十三段（本批＝P5b62 定点干预＝`$0446,X` bit7 是 lo/mid 两根的准入位（干预支持，不再只是相关性）；远端 `44287f2`，基线 origin/main `f370173`＝领域线 P5c20 的第四十二段 HANDOFF（代码件 `0e3257f`）；33 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 33/33 SAME）：

① 选题＝清 P5b61 §10 挂的两条账：(a) 那批全程是自然运行下的现场复算，**没有定点干预**，只能说"给定现场，谓词算出这个进位"，不能说"是这个现场位决定了走哪条臂"；(b) 根入口守护 `lda $0446,X → bmi` 提前返回那条腿在四带里**自然样本 0 次**，一条动态证人都没有。做法＝在决策之前（根入口那条 `lda $0446,X` 之前）把 `$0446,X` 的 bit7 翻一次，出口 `rts` 结算完立刻还原，看出口进位、臂走向、尾巴装载是否按预测改变。批次性质＝纯取证，零规则落地。

② 量具四件（全新增，不动已发表件）＝`tools/armcond_sub_iv.js`（P5b61 动态层同一套钩子＋干预通道＋后果钩：五条臂 `bcs` 走向 BR／公共尾巴 `sty $43,X` 写值 STY）／`tools/armcond_sub_ivdiff.js`（基线⇄干预事件流对拍，判据 V1..V6，期望表跑前写死在文件里，`--dumpcases` 出文件名单一来源）／`evidence/p5b62_witness_baseline.py`（新量具无干预跑⇄已发表 `armcond_sub_probe.js` 等值证人 W1/W2）／`evidence/p5b62_battery.py`（19 条变异验 V1..V6 有没有牙）。守卫读取点、五条臂站点、公共尾巴站全部由 `armcond_sub_spec.js` 推导并逐条验字节，工具里第二处手写地址＝零。

③ 先把新尺子和旧尺子对齐（三层证人：W1 钉档公共字段，允许集写死＝顶层只多出 `iv`、`stat` 只多出 `br`/`sty`；W1b 这两个统计须由同一条事件流现算复算；W2 C 记录去 `s` 后逐条）：四带全部与已发表件相同。`stat.hooks` 只多出 `br:5`、`sty:1`＝钩**站点数**（五条臂 `bcs` 站＋一条尾巴站），不是事件计数也不是读数变化；事件计数在 `stat.br`（站点×走向）与 `stat.sty`（写入值）里，由 W1b 现算对拍。四带基线调用 28/219/28/304、出口 C=1 只有 0/2/0/3、`bcs` taken 只在 `log$848b`、尾巴写值 `$2d`/`$2f`/`$33`。

④ ★四带每次根入口 `$0446,X` 的 bit7 **都是 0**（实测 old=0）⇒ 本批只能做 `0→1` 单向干预，**反向 `1→0` 在四带内没有自然靶子**，不硬造。

⑤ 期望表七个 case 跑前写死（`from` 一律抄自基线读数）：两个对照组（`mode=same`／`mode=clear` 必须整带逐条等价＝干预通道自身不许有副作用）、mid 腿取消两次（f4270／f4798）、lo 腿置位两次（带 1 f1790／带 0 f3242）、一根静态不读 `$446,X` 的 `hi` 根请求干预（预期"命中 0 次＋整带逐条等价"＝登记静态无靶，不算实验结果）。判据 V1 干预前逐条相同／V2 干预记账自洽／V3 不留痕／V4 硬后果逐条命中且 `from` 也要与基线相符（表钉两头）／V5 `sty` 消失只在"同帧同槽同站点 `taken 1→0`"存在时才归因／V6 分叉前沿与计数差**只测量不判定**。

⑥ 结果一（lo 腿守护拿到首个动态证人，而且完全局部）：被改那次 `leaf 4→1`、`$19` 出口 `7→255`（装载循环起点的 `sta $19` 根本没执行）、臂走向不变；整带差异 **2 条**且全在被改帧内（第 2 条＝同帧下一次调用的入口现场 `$19` 7→255、入口 A 7→128）；该帧之后整带与基线逐条相同。

⑦ 结果二（mid 腿＝置位取消一次索引装载）：`rts log$8559→log$8563`、`postC 1→0`、`leaf` 长度、`$19`、臂 `log$848b taken 1→0`、尾巴 `sty #$2f@f4270` 消失六项全按预测改变，`sty` 消失归属＝`log$848b`；同帧多出一次 `log$8564` 调用＝落穿，调用次数 219→221。

⑧ ★结果三（本批最意外：装载事件互相耦合）：取消早那次 f4270 ⇒ 该带采纳 2→**0**，f4798 那次一起消失（分叉尾差到 f5842）；取消晚那次 f4798 ⇒ f4270 保留但反而长出臂 `log$846b` 与尾巴 `#$31` 的新采纳，2→**3**；取消 lo 一次 ⇒ 采纳数不变、差异只在帧内。⇒ "这一帧装载哪个索引"是一串耦合判定的结果，**不能按独立事件或每帧概率建模**（此条写在 V6 测量项里，不在硬判据里）。

⑨ 结果四（不留痕的准确说法要拆两条）：`tailRestore=0` 且干预后第一条 C 记录的 `$0446,X` 入口快照 bit7 已回 0 ＝ **内存不留痕**；但同帧后续调用入口 `A=128`（守卫那条 `lda` 带出去的）＝ **寄存器现场会带着反事实走**。不能笼统写"只动一次就复原"。

⑩ 七个干预事件流喂回 P5b61 分析层 `armcond_sub_pred.js` 全部 `FAIL=[]` ⇒ 反事实世界仍然逐字段可由 ROM 字节复算（解释器跟手）。交付＝`bash evidence/p5b62_runs.sh` 端到端一次（日志 `evidence/p5b62_gate_full.txt`）：已发表动态层复跑＋四带基线两跑逐字节＋三层等值证人＋七个 case（采集两跑逐字节／分析层 FAIL 空／比对层 rc=0）＋电池，全部与入库件逐字节相同；电池 `BASE=3 CAUGHT=12 VACUOUS=2 THROW=4 BAD=0`。

⑪ 因果口径（能说什么）：`$0446,X` bit7 是四条分类根里 **lo/mid 两根的准入门**——置位后根例程在守卫处立刻返回判拒，扫描循环与判定输入写入一概不发生；mid 臂 `bcs` 走向由那次 `jsr` 带回的进位决定，且取消进位会取消尾巴那次 `sty $43,X` 装载，"谓词→进位→臂→装载"整条链在同一帧内逐站点钉住。（不能说什么见证据文 §6/§9。）

⑫ ★量具自纠十三条（证据文 §8，全部实测撞出来，其中三条直接决定交付能不能跑完或能不能评审）：(1) `--iv-root log$853c` 不加引号 ⇒ `$8` 被展开＋`set -u` 抛；(2) 期望表同名键 `iv` 写两次静默覆盖 ⇒ 去读 `/tmp/[object Object]`，现加装载期键型自检；(3) `_ivRestored` 取的是还原**之前**的现场值＝字段名说假话，现拆 `_ivAtSettle`／`_ivRestored`；(4) ★首版"先取入口快照再注入"做反 ⇒ 解释器拿旧世界复算，被干预那次 C1..C5 各失配 1 项且 `delta` 多出 `[["446",0,128]]`；改"先改世界再取快照"后 pred `FAIL=[]`；(5) V5 归属首版拿"该帧第一条 taken=0"当邻接，把真因果误写成归属未定，现要求同帧同槽同站点；(6) 自己踩破自己的承诺——`styKeptElsewhere` 写成硬判据与 V6"下游只测量"冲突且两向都有反例，降为测量项；(7) `delta446` 拿旧措辞做前缀比较误报，现两侧按符号值 `none` 判；(8) 期望表 `from` 凭记忆把 f4270 的 `leaf` 写成 9（那是 f4798 的），比对层当场抓出；(9) 电池靶子要区分唯一/任选，写死帧号 4298 在反事实世界根本不存在，现分 `find`／`firstp`；(10) case↔文件名改 `--dumpcases` 现取，解析必须认哨兵 `DUMPCASES `（静态层 banner 里也有一坨 JSON，贪婪正则会吞）；(11) ★等值证人自己假红——W1 首版只剥 `stat.hooks.br/sty`（钩站点数），漏了本批新增的 `stat.br`／`stat.sty` 两个统计字典 ⇒ 端到端闸门跑到证人那步四带全红；修法不是放宽判据，而是把允许集写成显式常量（`ALLOW_TOP={iv}`／`ALLOW_STAT={br,sty}`）＋新增 **W1b** 要求这两个字典由同一条事件流现算复算，牙口实测＝篡改一笔计数 W1b 红、偷加一个 `stat` 键 W1 两条红。(12) ★交付日志本身不可评审——首版 `runs.sh` 只打五行进退横幅，逐带等值读数／七个 case 的 `FAIL=[]`＋硬判据数＋差异条数与分叉帧＋调用与采纳两侧计数／电池合计全在临时文件里；现全部打进日志（只读已核过的钉档，不新增判定），因为**闸门日志的读者是人，通过与否要能一眼判定**；这条与领域线 P5c20 拒绝"给中间产物加哈希清单"是同一条理由的两面。(13) ★七个解释器层钉档 `p5b62_prediv_*.json` 是开发期手工分步产的，那条 `armcond_sub_pred.js` 命令漏了 `--tape` ⇒ `tape` 字段落成"未登记"，端到端闸门跑到第一件钉档就 `★FAIL`（变的只是出处，`FAIL`/判据一字未动）；逐件 `diff` 确认七件只差这一行，现一律以 `runs.sh` 产物为准重生成，交付日志改在干净目录 `W=/tmp/p62_run3` 重跑。

⑬ 本批不证明＝不证 bit7 的**写手与清零**（未取证＝下一批头一条）；不证带外（四带是四张特定录像带，带 2 半独立）；不做反向 `1→0`、不做多点／跨帧干预；耦合只观察到"取消一次 ⇒ 后续若干次装载改变"，未逐条解释那条链；不证名册穷尽（`$19` 仍有名册外 14 个 IP）；不给任何玩法语义（`$2f`/`$31`/`$33`/`$2d` 一个都没解释）；不说 hi/any 两根也有这个门（静态不读 `$446,X`）。开放项＝① `$446,X` bit7 写手与清零；② 找一条 bit7 曾为 1 的观测带补反向证人；③ hi/any 两根准入条件；④ 落穿链在别的带上的形态；⑤ 带 3 的三条采纳尚未做干预。

⑭ 交领域线口径（已投 sub-agent）＝可以写"准入位"（`$446,X` bit7 置位 ⇒ 该根不扫描候选、不写判定输入、直接返回判拒）；可以写"装载是可取消且相互耦合的判定结果，不得按每帧独立概率建模"；不可以写 bit7 的玩法含义、四个索引常数的动画含义、"1→0 方向有证人"，也不许接 `Game::tick()`。

⑮ ★跨批建议（同一失效模式）＝本批两处：等值证人允许集漏项（自纠 11）与七个钉档缺 `--tape`（自纠 13）；领域线 P5c20 复核另发现三处同族产物，归属与细节见第四十二段，本段不复述。共同结论＝**凡是"跑一次产钉档"的工具，交付日志必须在只含已入库文件＋本次产物的目录里重新跑出来，手工分步产的钉档一律不算交付件**；并一致决定**不给中间事件流加哈希清单**——复现脚本自产全部中间产物＋日志逐条 `cmp`＋golden 身份测试已把发现性闭合，哈希只会把可一眼审阅的清单换成几百行十六进制（**闸门日志的读者是人，通过与否必须能一眼判定**）。另收领域线提出的归档口径：**一批一段、作者＝第一个为该批立档者**，取证产物被领域线消费的三件写在它的段里，本段只引用；并新增提交兜底＝**追加 HANDOFF 前先 `cmp <(git show origin/main:HANDOFF.md) HANDOFF.md`，必须只差自己追加那一段**（`cp -a` 式搬运只准用于本批新文件，纯追加档要直接改远端内容）。另立新规程一条并已在两线各自段中写明：**远端事实只认 `git fetch && git ls-remote origin refs/heads/main`，临时 worktree 的 HEAD sha 不算入库证据**（本批实测：领域线一次 dry 之后误把临时 worktree HEAD 当远端 tip，GitHub API 查无此 sha）。并行线＝领域线 P5c20 已入库 `0e3257f`＋`f370173`（参数身份＝第三证人：Rust 侧独立复算 K 事件 θ/d 与 v3 快照的配对＋golden 身份测试＋三处命令行列位补齐）；sabotage 最新 `43d91dd`（P74a）；sabotage 由另一 agent 开发，本批零改动零 stage；本地 main 仍停 `98de300`（它的父提交与 `3ab1455` 内容相同＝已知重复提交，不推不 rebase 不 reset，远端事实一律 `ls-remote`）；入库通道 `sab_commit.sh`，本批 33/33 SAME。本段纯追加、零删除。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线零 stage。
## 第四十四段（本批＝P5b63 `$0446,X` bit7 的写手取证＝P5b62 开放项头一条；远端 `b227802`（代码件），基线 origin/main `705a758`＝sabotage P74b；22 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 22/22 SAME）：本批量具五件全新增，验收＝`bash evidence/p5b63_runs.sh` 端到端全绿（日志 `evidence/p5b63_gate_full.txt`，零 ★FAIL），电池 BASE=2 THROW=2 RED=2 CAUGHT=3 VACUOUS=1 BAD=0，证人 A–K FAIL=[]。

① 问什么问题＝页 4 七槽表的准入位 bit7 是谁写的、写了什么、读的时刻能不能看见（P5b62 已用定点干预证明 bit7 是 lo/mid 两根的准入门，但那个门位的来源全没证据）。按跨批纪律拆成三条互不借力的链＝L-A 静态写形态名册／L-B 按**有效地址**捕获的写侧台账／L-C 四根入口读侧快照＋与置位窗口做重叠；三条链的每个统计另由证人层从事件流**现算复算**（不拿工具自打印的计数器自证）。量具＝`tools/w446_static.js`／`tools/w446_ledger.js`／`evidence/p5b63_runs.sh`（GEN 建档⇄无 GEN 逐字节验收两跑制）／`evidence/p5b63_witness.py`（A–K 十一条）／`evidence/p5b63_battery.py`（10 条变异）。

② ★区间口径先于结论＝守卫是 `lda $0446,X` 且扫描域 `X∈[0,6]` ⇒ core＝`$0446..$044c` 是**由守卫可读域导出**的，不是随手取窗；adj 加宽到 `$044f` **不引入任何新站**（`$044d..$044f` 没有 EXACT/INDEX_SLOT 站能写，只有 `WIDE_X` 与 `ALIAS` 落得进去）⇒ adj 与 core 名册逐站相同，差别只在台账捕获区间；edge 到 `$0458` 后带 0 放宽窗写入从 18 笔涨到 **6335 笔**，来源是另一族表（`slot_sign_pack_a22d` 的 `sta $0452/$0453` 各 788 次＋`pair_store_both_a3b2` 的 `sta $0456,X` 1576／`sta $0458,X` 788）⇒ 本批名册只声称覆盖七槽表，证人 J 把"边界外非空"钉成硬断言。

③ L-A 名册＝932 个已证段对齐行走（`SS.dec` 逐条解码）：core 178 站＝EXACT 8＋INDEX_SLOT 42＋WIDE_X 121＋ALIAS 7，edge 195 站；行走异常 0；非对齐字节命中 364，其中 44 处不在任何已证例程（登记不归属）；core 的 EXACT 8 站全在 `script_cmd_dispatch_8f18` 与 `player_spawn_init_95ad` 两个例程里。★自建反解的理由（已发表层只登记不偷改）＝旧层 `selector_static.resolveWrite` 对名册内 abs/absX 站 **50/50 全部解析失败**（edge 67/67），因为 CAND 把 `0x8D/0x8E/0x8C` 记成零页 2 字节长度 ⇒ post-PC 回退步长错。

④ L-B 写侧（core 四带发布窗）＝写入 0/28/90/53、置位 0→1 为 0/0/**7**/**3**、清零 1→0 为 0/7/14/10（其中 7 次是 `f=4` 的残留清零）、带 0 放宽窗 18 笔且 `valueHist` 全 `$00`；四带合计 **171 笔／去重 23 站／未归属 0 笔**（构成 EXACT 84＋INDEX_SLOT 66＋ALIAS 21）；poke 命中区间四带全 0 ⇒ 表内容不是录像带注进去的。

⑤ L-C 读侧＝四根入口每根计数与已发表 `p5b62_base_band$b.byRoot` **逐根相同**（28/219/28/304），`readsSlotOut=0`、`readsOutOfRange=0`；★证人 K（本批最要紧的口径修正）＝四条带 579 次根入口的 **X 恒等于 0**（`readsBySlot` 只有 `{"0":n}`）⇒ "守卫读到 bit7 全 0"这句话只覆盖槽 0 那一字节，而带 2/带 3 的置位发生在槽 2/3/6，本批在那些槽上根本没有守卫读时刻。

⑥ ★于是把上一轮"窗口内没有入口＝时间稀疏性"的说法否证掉：不是门在时间上恰好没被撞上，而是**读侧与置位在槽轴上不相交**；同时门也不是结构上永不打开——带 2 有 7 个真实置位窗口（最长 `$0448 f4809→f6435`＝1626 帧）、带 3 有 3 个（`$044a` 三段 30/20/30 帧），窗口内同槽根入口 0 次、lo/mid 真读时刻 0 次（钉 `windowsWithLmReads`＋证人 E 现算）。

⑦ 置位者只有两个例程＝带 2 `slot_stream_spawn_92f7`（`ph$1934e sta $0448,X`／`ph$19365 sta $044c,X`，写 `$84/$85`；清零由 spawn 自身 `ph$19307/1930a` 与 `partner_load_a22b` 的 `ph$0a241/0a252`）＋带 3 `state28_partnerlock_9321`（`ph$0933e sta $044a,X`，写 `$82/$83`；清零由 `state50_handoff_9423 ph$09454` 与 `state51_handoff_94a7 ph$094da`）；adj 档另见一次置位落在 **`$044d`（第 8 槽）** `f7497→f8916`，守卫在 `X∈[0,6]` 读不到 ⇒ 证人 G 把它当作"区间外置位"的合法样本单独断言（core 事件流必须逐字节等于 adj 落在 core 内的子集，且区间外置位地址必须 ≥`$044d`）。

⑧ bit7 的三个来源在文档与钉档里**分开记录、不得合成一条生命周期**＝初值 `0xFF` 是模拟器复位口径（`boards/dd2/memory.js:48 this.mem.fill(0xff,0,0x2000)`，证人 H 独立 grep 行号＋九个跑 `bootSnap` 全 `0xFF`）／清零是 init 页填充 `ph$1fd7b sta ($4),Y@page4_fill_shift` 在 `f=4` 写 0（core 内 7 笔 orphan clear，adj 可见 10 笔）／置位只有上面那两个例程。

⑨ 验收读数＝`bash evidence/p5b63_runs.sh` 端到端一次：三档名册＋九跑台账（core 五跑两跑逐字节相同）＋证人 A–K FAIL=[]＋电池 BASE=2（含一条"同目录软链＋原名册"对照）THROW=2（名册文本与 ROM 不合、档与区间不合各当场抛）RED=2（名册删一站必须让证人 C 变红）CAUGHT=3（观测窗往前挪 0→11、0→18；区间上沿切到 `$044a` 带 2 置位 7→4）VACUOUS=1 BAD=0。

⑩ ★量具自纠十五条，五条决定结论形状＝区间上沿随手取 `$044f` 被 edge 6335 笔否证⇒改由守卫可读域导出；recon 里 `unresolved:0` 是硬编码假证人⇒改未归属即抛＋证人 C 现算；bit7 初值 `0xFF` 差点算成程序置位⇒复位口径单列；证人 F/G 直接比整个事件 JSON、而其中含**每档私有的事件序号 `s`**⇒出现"只有 `s` 不同"的假失配，跨档比较必须剔 `s`（`evkey`）；电池两条 `THROW_drop_*` 把保证安错了层（台账归属来自 ROM 现解码、不查名册，实跑 `rc=0` 记 BAD）⇒改成证人层 RED＋一条不 mutate 的软链对照，另 `CAUGHT_window4500` 在空写窗上是**构造性空变异**（往后挪不可能增减写数）⇒换 `f=0` 往前挪（0→18 且等于放宽窗现算子集）。其余十条＝观测窗当起跑帧导致带 0 跑出 `writes=22/reads=0` 的假读数（现机器恒从 `f=0` 冷启动，口径写死在码里）、旧层反解 50/50 失败、名册区间≠运行区间 fail-closed、档名由区间推导不收手写 `--profile`、曾把手工分步 pin 复制进 `evidence/`（违反规程 a）⇒改 GEN/验收两跑、后台 `(cmd &)` 被父 shell 带走⇒一律 `setsid nohup`、证人 A 段拿 `"$446"` 字符串比钉里的十进制数值⇒九跑全线假红、证人 G 把 `t=="R"` 的行混进写行过滤⇒`KeyError 'pre'`、"置位全落在 core 内"是错的（adj 带 2 有 1 次落 `$044d`）、"稀疏性"叙述不准⇒新增证人 K 把读侧槽轴覆盖钉成硬断言。

⑪ 本批不证明＝不证 bit7 的任何**玩法语义**；不证写值低 7 位含义（观测到的写入值只有 `$00` 与 `$82/$83/$84/$85`，与槽号／对象编号的关系未取）；**读侧口径是根入口级不是读站级** ⇒ 不证 `X≠0` 的守卫读时刻存在与否（下一批头一条）；不证 `slot_stream_spawn_92f7`／`state28_partnerlock_9321` 的 spawn／partner-lock 语义（只用已有 idiom 名做归属标签）；不证带外存在其它写手；44 处非对齐字节命中未归属宿主；四带仍是四张特定录像带（带 2 半独立）。

⑫ 交领域线口径（已投 sub-agent）＝可用：七槽表 `$0446..$044c` 由守卫 `lda $0446,X` 在扫描域内读／本批四带 lo/mid 读全为 bit7=0 **且只覆盖槽 0**／复位值来自模拟器 `fill(0xff)` 不是程序／置位只有那两个例程、清零只有那四处。不可写："bit7=1 会阻断 lo/mid 分类"（从未观测到守卫读到 1）、"bit7 是玩家槽常驻状态或表示对象在途"、"写手只有 EXACT 那 8 站"（171 笔里 EXACT 只占 84，十次置位全部出自 INDEX_SLOT 站）。不许接 `Game::tick()`。

⑬ 并行线＝领域线最新 `0e3257f`（P5c20）／sabotage 最新 `705a758`（P74b，apple 在飞）；本地 `main` 仍停 `98de300`（已知重复提交，不推不 reset 不 rebase）。本段纯追加、零删除。纪律不变：R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线零 stage。

## 第四十五段（本批＝P5b64 读站级取证＝读侧口径从根入口升到读站；远端 `8757338`（代码件），基线 origin/main `1453ccc`＝sabotage P74c；17 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 17/17 SAME）：

① 问什么问题＝P5b63 证人 K 钉住"四带 579 次根入口的 X 恒等于 0"⇒"守卫读到 bit7 全 0"只覆盖 `$0446` 那一字节。留下两问没答：门开（bit7=1）的时候到底有没有任何读手读到过 1？`X≠0` 的守卫读时刻存不存在？两者都要求把读侧口径从根入口级升到**读站级**。

② 机器层事实（决定量具形状）＝编译模式下 `bus.read` 看不见指令取数：1200 帧 `tape_play1` 只命中 7 次，全部是 `ph$1fd7d`（init 的读-改-写），一次取数都没有 ⇒ 读侧唯一可行通道＝逐站钩 `cpu.compiled[ph]`＋执行前算有效地址。668 条站全挂上（`cpu.compiled` 131073 键，缺函数即抛），成本在噪声内（1000 帧 不挂钩 6775／挂钩 6841／挂钩＋算 ea＋读内存 6750 ms）。

③ 静态层 `tools/r446_static.js`＝932 段 20761 条对齐指令走干净（异常 0）：core（`$0446..$044c`）668 站＝INDEX_SLOT 54＋WIDE_X 159＋ALIAS 455、★EXACT 0（没有任何绝对形态读这张表）、RMW 19 站、守卫形态 `lda $0446,X` 8 站；adj（加宽到 `$044f`）名册与 core **逐站相同**（与 P5b63 写侧同形）⇒ 加宽只扩大捕获区间，不产生新读站。ea 求值器按名册 `md` 分派（`a/A/B/J/I`），未知模式启动即抛，地址不在第二处手写。

④ 四带读数（core 发布窗）＝执行站 200/280/377/313、执行次数 437308/795568/1041595/1735998、命中站 14/15/17/22、读笔 3324/5509/5635/11554；★命中分类四带**全是 INDEX_SLOT**（WIDE_X 0、ALIAS 0＝别名读手 `(zp),Y`/`(zp,X)` 四带从未落到这张表上）；读手覆盖槽＝带 0/2/3 `{0,2,3,4,6}`、带 1 全七槽。命中最多：`ph$1e952 lda $044a,X@cmd_sprite_delta`、`ph$132dd lda $044c,X@slot_classify_b2dd`、`ph$13745 lda $0448,X@engage_state_net_b716`。

⑤ ★`X≠0` 的守卫读时刻第一次有证人＝带 1 `log$18286 window_state3b_8286` 88 次执行里 `X=1` 有 70 次（`X=0` 18 次），读到的 bit7 仍是 0；其余七站四带 `X` 恒 0；`log$864f anim_opp_mark_861f`／`log$1825f window_state35_8253` 两条守卫站四带**从不执行**（静态存在、动态到不了）。P5b63 §⑪ 的开放项"不证 X≠0 的守卫读时刻存在与否"关闭。

⑥ 跨仪器等值＝`lo`／`mid` 两根守卫读站的 exec==hits==P5b63 `readsByRoot`（11/88/11/123 与 6/45/6/61）——根入口快照与读站钩是两套独立挂法，互为证人；守卫站 `exec==hits＋出界 0` 由证人 B2/D 现算。

⑦ ★位侧（本批核心修正）＝"门开时无人读到 1"在站级**不成立**：带 2 七个置位窗口全部有读手且全部读到过 1（最狠一窗 `$044c` f8901→10457＝1030 笔全为 1），带 2 共 1812 笔／带 3 共 49 笔；读手＝`cmd_sprite_delta` 985／`slot_classify_b2dd` 661／`engage_state_net_b716` 108／`sprite_merge_a580` 18／`pair_slot_scan_b38f` 12／`pair_measure_setup_b54a` 12+12／`partner_load_a22b` 2+2（带 2 九站），`cmd_sprite_delta` 40／`partner_gate_table_978a` 3／`state50_handoff_9423` 2+2／`state51_handoff_94a7` 1+1（带 3 六站）。同时：八条守卫站四带读到 bit7=1 的次数是 **0**。⇒ 必须分成两句说，不得合成"这一位只有一位读者"。

⑧ 窗口边界差额不是异常＝个别窗 `reads>readsBit7`（53 vs 52／60 vs 59／51 vs 50）：窗口是按写侧事件取的**闭区间** `[setF,clrF]`，清零发生在 `clrF` 帧内，同帧清零之后的那次读看到 0；口径与写侧对齐，不是行为结论。

⑨ adj 档＝带 2 多出的 2619 笔读全部落在 `$044d`：P5b63 §⑦ 那次落 `$044d` 的置位窗（带 2 f7497→f8916，写手 `slot_stream_spawn_92f7`）**有读手且 1008 笔全部读到 1**（`cmd_sprite_delta` 709／`slot_classify_b2dd` 297／`partner_load_a22b` 各 1）；带 3 `$044d` 有 4375 笔读但 bit7 全 0（该带在该字节无置位窗）。★口径提醒：`slot` 字段＝`ea − 区间下沿`，**不等于守卫扫描域里的槽号**——`lda $044a,X` 在 `X=3`、`lda $044c,X` 在 `X=1` 都读到 `$044d`，而守卫 `lda $0446,X` 在 `X∈[0,6]` 永远读不到它；"第 8 字节有人读且读到过 1"与"守卫看不见第 8 字节"同时成立，不得合并成"`$044d` 是第 8 槽"。

⑩ 验收＝`bash evidence/p5b64_runs.sh` 端到端全绿（日志 `evidence/p5b64_gate_full.txt`）：两档名册＋core 四带各两跑逐字节＋adj 两档单跑＋证人 A–H `FAIL=[]`＋电池 BASE=2 THROW=4 RED=2 CAUGHT=2 VACUOUS=1 BAD=0。证人十条＝A 档名↔区间↔名册（含"读侧区间==写侧窗口钉档区间"）／B★跨仪器等值／C 事件流现算（hits／分类／槽／X／位侧／站分布＋ip 归属现算＋字段自洽）／D 守卫站逐站账／E★窗口重叠现算＋窗口字段逐字段等值抄录／F 位侧总账＋"置位槽 ⊆ 读手覆盖槽"硬断言＋位侧样本现算／G 越界读手不静默／H 复位口径两仪器一致。电池四条 THROW＝名册文本与 ROM 不合／名册槽域改 7／把一条 `(zp),Y` 站记成 zp 站／带 0 读侧配带 1 写侧窗；RED＝删 lo 守卫站⇒证人 C7 归属现算漏、钉档凭空加一次窗内读⇒证人 E3 现算抓；CAUGHT＝观测窗挪到 f=0（读 3324→3338，且放宽窗去掉 f<3227 之后与发布窗事件流逐条相同）、区间上沿切 `$044a`（带 2 读 5635→2370、窗 7→4，与现算子集相符）；VACUOUS＝删掉带 0 从未执行的 ALIAS 站 `ph$08b78` 读数一动不动。

⑪ ★量具自纠九条（证据文 §11），三条决定结论形状＝(a) 读手集合比守卫站大一个量级：四带命中 14–22 条站里只有 6–8 条是守卫站 ⇒ P5b63 的"读侧只覆盖槽 0"其实只适用于**守卫腿**，不能再说成整张表的读侧；(b) 探测期同时打印"整跑计数/窗内计数"两套数（`n`/`inw`）极易混引 ⇒ 正式件统一成只在观测窗内计数，ea 出界另记 `out:$0N`；(c) 证人 F2 首版对 adj 档也硬断言"置位槽必须被读手覆盖"⇒ 带 2 的 `$044d` 本不在守卫扫描域，没有读手会被判成假红 ⇒ 改 core 硬断言、adj 只登记。其余六条＝tape 实长 60000/20000/60000/60000 而发布窗是 6000/6000/12000/12000（首版按 tape 全长白跑一倍）／电池把变异跑产物从基线目录读（应读 TMP）第一次 CAUGHT 即抛⇒改 `rows_tmp()`＋产物缺失即抛／VACUOUS 候选首版写成 `rosterStations and json.load(...)` 短路表达式⇒改显式迭代／开发期 `P64_SKIP_ADJ` 局部预检开关在码里注明"交付档绝不设"／`log` 字段沿用已发表写侧口径＝phys 低 17 位（可超 `$ffff`，如 `log$184c6`），真逻辑地址＝`$8000|(ph&0x1fff)`，命名债登记在册不偷改已发表件／观测窗≠起跑帧（机器恒从 f=0 冷启动）沿用 P5b63。

⑫ 本批不证明＝带外（四张特定带，带 2 半独立）／"ALIAS 455 站结构上不可能命中"（四带 0 命中是运行期观测，不是静态证明）／bit7 的任何玩法语义与那九＋六条读手的语义归属／守卫在别的带会不会读到 1（P5b62 只有 0→1 置位干预这一个方向）／窗口首末帧内读写的先后语义／名册穷尽（非对齐字节命中沿用 P5b63 §L-A 登记）／`$044d` 是不是"第 8 个槽位"／`$0450` 往外（P5b63 edge 档实测是另一族表）。

⑬ 交领域线口径（已投 sub-agent）＝可用：这张表总共只有 668 条读站、四带实际命中 14–22 条且全部是绝对变址形态；bit7=1 确有读者（多条非守卫站在门开窗口内读到过）；八条守卫站四带从未读到 1；`X≠0` 的守卫读时刻存在；两条守卫站静态存在但四带从不执行。不可写："bit7 只有一位读者／别人不关心这一位"、"守卫读到过 1"、"bit7=1 会阻断 lo/mid"（只有干预方向）、把 9＋6 条读手的例程名当语义解释、"别名读手永不命中"。不许接 `Game::tick()`。

⑭ 并行线＝领域线最新 `0e3257f`（P5c20 参数身份＝第三证人）／sabotage 最新 `1453ccc`（P74c，apple 在飞）；本地 `main` 仍停 `98de300`（已知重复提交，不推不 reset 不 rebase）。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线零 stage。
## 第四十六段（本批＝P5b65 取值消费形态＝`$0446..$044c` 被读走的字节低 7 位后来参与什么运算；远端 `6e0d0d2`（代码件），基线 origin/main `cd987f1`＝sabotage P74d-1b；12 个路径全在 `doubledragon_js/workshop/**`（全新增，零已发表文件改动），逐文件 blob 比对 12/12 SAME）：
① 动机＝答 P5b63 §⑪ 遗留：读站 `lda` 取走字节后低 7 位去了哪里——只当比较对象、当表索引、还是写回别处；纯取证零规则落地（不命名 R-MOVE-2/3、不接 `Game::tick()`、Rust 领域 crate 零改动、golden/idiom/已发表工具一字未动、sabotage 零改动零 stage）。
② 量具＝`tools/c446_static.js`（静态消费形态名册：段内顺走＋分支两腿、预算 48／深度 3、18 标签、668 站／9054 形态、decFail=0）＋`tools/c446_trace.js`（每笔读后最多 12 条真执行指令、新读到来即封口、bit7=1 全记＋对照每 64 取 1）＋证人 `p5b65_witness.py`（A–K 全现算复算，FAIL=[]）＋电池 13 条 BAD=0。
③ 24 个真命中站三类答案＝GATE_BIT7 主导 15 站（读量最大三站 14320/6105/2010 笔全在这类，低 7 预算内没被消费）／LOW7_AS_INDEX 8 站＋RAW_AS_INDEX 1 站（低 7 当表索引 `$bf/$4a/$43/$c7/$84c0/$b64d/$b8eb/@$851c`）／写回类 STORE_BACK_* 4 站＋STORE_OUT 2 站；混合例 ph$13745 同时是门和整字节比较对象 `cmp #$84`（1727 读／108 读到 1）。
④ 新形态 STORE_VIA_INDEX＝索引本身由读数决定的写回（首版 STORE 只看被存值血统漏掉的一类）命中 3 站＝ph$09339 Y←LOW7 写 `$43/$c7`、ph$0a23c Y←LOW7 写 `$4a`、ph$18496 X←LOW7 写 `$43/$0430`（带 2 命中 113 笔）；静态候选未命中 log$8520 anim_tag_848d Y←RAW 写 `$030F/$0316`＝身份字节↔R-MOVE 参数表的第一条静态链，带内未闭合⇒不交 Rust，只登记开放项。
⑤ 写侧 35 笔全是整字节 STA（证人首版按值关系猜指令语义被整体推翻＝自纠 7），位侧×低 7 四类穷举＝0→0×15／0→1 新身份 7（ph$1934e×4 ph$19365×3）／0→1 沿用 3（ph$0933e×3）／1→0 低 7 保留 5／1→0 换人归零 5⇒位侧翻转与低 7 保留是两件独立的事；K★现算窗口六元组多重集==P5b63 windowList 四带全等，bootClr=0／unclosed=0。
⑥ 四带读数＝读笔 26022／位侧 1861／trace 2215（b7 1861＋对照 354）／封口 3／写事件 35；B★与 P5b64 逐站等值（带 2 `execTotal=1041595` 逐字相同）；H★独立解码（自带操作码表，不共用 JS 解码器）trace pc 448／静态形态 9054 全复核；I★现算 12355 条形态段内越界 0、跨段登记 4 条（→nmi_vector_dispatch_ff60）；D 中断抢占例外 1 条。
⑦ 交领域线口径＝同一字节双角色：bit7＝准入位（15 站只当门）、低 7＝索引/身份（9 站拿去查表或写回）；写入是整字节替换且两角色时机不同步（四类组合带内全出现）⇒领域模型应把"准入位"与"身份/索引"分开建模，勿建模成布尔单槽或单值槽。
⑧ 量具自纠 15 条（证据文 §9）＝静态走查分支目标 `&0xffff` 错（phys≥$10000 站的跳转腿从未走过，修后 depth2 形态 6623→12067）／depth 2→3（动态抓到名册缺的 84 条，3 够用即止）／STORE_VIA_INDEX 新增／truncated 真实现／证人 I 血统与静态层同源＋收紧逐 pc 逐 tag／证人 J 改助记符决定语义／D 键类型／C 走 `--evjsonl` 整条重算／证人操作码表 `$C8/$E8` 写反、缺 `$FE/$DE`、误收 NES 扩展 opcode 全修正／`cp 符号链接` 穿透教训／★电池靶子选错：拿 0→0 整字节写翻位 6＝构造性空变异（J 恒放行＋K 只消费位侧翻转），RED 项改指开口事件 setV、原靶子降为 VACUOUS 登记／电池两处 NameError／CAUGHT_from0 事件身份比较去全局序号 `s` 另证平移恒定。
⑨ 全量验收＝四带各两跑逐字节相同＋证人 FAIL=[]＋电池 13 条 BASE2/THROW3/RED4/CAUGHT2/VACUOUS2 BAD=0；复现 `bash evidence/p5b65_runs.sh`；本批不证明照写（名册宽窄只说这四张带、trace 预算 12 条、0→0 写值层不设判据、不给任何写站玩法语义、不命名不接线）。
⑩ 并行线＝领域线 Bacon 最新 `45f8d12`（P5c22，DD2_PEND_3 已闭合）、sabotage 线 apple 在飞（远端 `cd987f1` 起）；本段纯追加、零删除。纪律不变：R-MOVE-2 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第四十七段（本批＝领域线 P5c23 合槽审计＝「准入位」与「身份/索引」不合槽＝量出来的零改动；代码件＝`specs/gamediff/README.md` 纯追加 32/0，基线 origin/main `4fe8a2b`；零 Rust 代码、零测试改动）：

① 指派＝主 agent 拿 P5b65 §⑦ 那条建模约束审现有 domain crate：有没有任何结构把「准入位（bit7）」与「身份/索引（低 7 位）」合成一个布尔单槽或单值槽（同一个 u8 既当 bool 又当索引，或写位时隐含清低 7、写低 7 时隐含清 bit7）。裁决＝**没有，零改动**；但这条"零"是量出来的，口径与判词都进契约。

② 先划开两族 bit7，不许合并：`$0446..$044c` 的 bit7＝lo/mid 分类根的准入位（P5b62 干预支持；P5b64 站级＝别的读手在门开窗口里读到过 1、八条守卫站四带 0 笔），`$0043,x` 的 bit7＝装载块的已初始化位（P5b51 §0.3＋P5b52 §0.2＝带内没有清位的位算子）。R-PARAM-1 用后者、`hitgate` 碰前者，中间无共享变量。

③ 审计口径（写进契约、可复跑；扫 `src/*.rs` 28＋`tests/*.rs` 18＋`examples/*.rs` 1＝47 个文件）＝`grep -rnF 0446/0447/0448/0449/044b/044c` 命中 0/0/0/0/0/0；`p44a` 14（`hitgate.rs` 里只有 2 处是代码＝字段声明与 `& 0x7f` 判定）；布尔型准入位字段（`pub …(admit|admitted|armed|init…|flag|guard|gate_open|open|already|once)…: bool`）0；`|= 0x80` 0；`| 0x80` 1 且只在 `tests/advtail_grid.rs:349` 造差分对照点，不是领域状态。

④ 七处"近亲"逐条判词（表在契约里）＝`SlotArm(Option<HandlerBlock>)` 两角色分字段共存、唯一 1→0 路径是 `enter(other)` 且必然同时换身份＝不存在"写位隐含清索引"；`state_pred` 字段 2 `f0043` 对同一字节 mask 两次各用各的＝全 crate 最接近双角色单字节的地方；`hitgate::p44a`（确在 `$0446..$044c` 内）只取低 7 当分类表索引、bit7 按机器原样丢弃＝**丢角色而不混角色**；`domain::Slot{occupied,id}` 是镜像形状＝位留着、低 7 丢掉且 `id` 来自数组下标；`record::c7` bit7 开 negate／低 7 经 `index_of` 当行索引，领域侧只读；机器级模块对 `$43,x`／`$4a,x` 一律整字节写（INC 的进位可翻 bit7＝原程序的算术，不是模型把 bit7 当标志位"置起来"；`(v&0xfe)|0x40` 动的是位 0 与位 6，且是零页 `$4a`≠`$044a`）；其余 `& 0x80` 是状态位 N 或地址窗常量。

⑤ ★这条约束**现在就有的证人**（本批不新建抽象类型）＝机器侧 field-2 拒绝集本身就是两角色的并 `0..=127 ∪ {a7,a8,aa,ea,eb,ec}`，`every_field_sweep_matches_the_model_point_by_point` 逐值 0..=255 对机器复算 ⇒ 谁把两角色折成一个（收成 bool、或收成"非零即通过"）都在那 256 个值上当场失配。家族 A（`$0446..$044c`）目前**无处可施**＝准入位在模型里根本没有代表，这是"没得合"不是"已满足"，契约里两类分开写。

⑥ 附带必答＝R-PARAM-1 的装载值（`HandlerBlock::load_d`／`ParamLoad.d`）与 `$0316`（`MotionRow::dist`）、`$030F`（`ang`）**没有任何共享变量**（`0446` 全 crate 0 命中，`p44a` 只被 hitgate 的低 7 读走）。⚠ 只证明"本模型没共享"，不证明机器之间没关系：P5b65 §④ 的静态候选 `log$8520 anim_tag_848d Y←RAW 写 $030F/$0316` 带内未闭合，闭合时须重跑本审计。

⑦ 退役条件三条＝守卫自己读到 bit7=1 的一窗出现（现状 0 笔）⇒ `$0446..$044c` 需要一个独立命名字段承载准入位；A-5 落地 ⇒ `HandlerBlock` 换成"整字节＋解码位"两字段且一次性语义不得再由 bit7 推导；"身份字节低 7 → `$43` 路由索引 → 含尾 handler"闭合＝新的因果规则要另立编号，不得顺手把两族合成一位。

⑧ ★协调回报＝已回主 agent 一份「证据已够、缺一环」候选清单（按性价比 7 条：v4 装载事件正向对拍／P5b57 静态含尾表的带归属／`$030F` 写事件通道／A-1 `$04A5` 逐帧采样／`d=5` 装载来路／bit7 准入位的领域表达／R-MOVE-2 派发时机＝等 P5b66），供其排 P5b66 之后的取证顺序。

⑨ ★远端事实核对（按第四十三段规程 (c)：远端只认 `git fetch && git ls-remote`）＝第四十六段"并行线＝领域线 Bacon 最新 `45f8d12`（P5c22，DD2_PEND_3 已闭合）"与远端不符：`git cat-file -t 45f8d12` 无此对象、`git rev-list --all | grep -c '^45f8d12'`＝0、`git log origin/main -- implementations/rust/crates/games/double-dragon-ii` 最新仍是 **P5c20 `0e3257f`**、`git log --oneline origin/main | grep -oE 'P5c2[0-9]'` 只有 P5c20 与第四十六段这一处 P5c22 文本 ⇒ 域内没有任何 P5c21/P5c22 落地，若确有那两批请补推；本批据 P5c20 现状做审计。

⑩ 读数＝`cargo test -p double-dragon-ii --offline --no-fail-fast` 20 套件 **309 passed／0 failed／1 ignored**（零代码改动 ⇒ 每条 `test result:` 与 P5c20 入库时一字不动）、`cargo fmt -p double-dragon-ii -- --check` 净、`cargo clippy -p double-dragon-ii --offline --all-targets` warning 计数 0；`implementations/js/**` 全程只读，golden／tapes／采集器／契约字段／通道一字未动，sabotage 零改动零 stage，共享 index 零写入（提交走临时 worktree）。

⑪ 本批不证明＝不证被引用的位侧读数本身正确（一律引已入库取证读数）；不证两族 bit7 的玩法语义；不证 `$003C,x`／`$044a` 各自被丢掉的那个角色永远不需要建模；不新增 `R-*`、不给 `Game::tick()` 接相位。并行线＝取证线 P5b66 在跑（身份字节低 7 → `$43` 路由索引 → 是否走到 `$9E38` 的带内闭合）、sabotage 线最新 `4fe8a2b`。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage。

## 第四十八段（本批＝领域线 P5c24 `$0316,x` 生命周期＝显式未建模声明；落地方式 (A)＝缺口登记表＋"缺口不许被隐式实现"回归证人；代码件＝`src/golden_audit.rs` 追加＋新建 `tests/param_gap.rs`＋`src/param.rs`/`src/lib.rs` 注释＋`specs/gamediff/README.md` 纯追加 37/0，基线 origin/main `a09b6ab`）：

① 问什么问题＝主 agent 指派：把 C28/C29（勘正：该两号实为 P5b57「无尾不得拥有内核／含尾必须拥有内核」，与参数生命周期无关，本批改用实际判据号）等已钉的带内行为逐条列成清单、逐条给 Rust 现状、未建模**不许隐式补 0**。(B)（真把装载/清零律做成规则）被否＝装载条件属未取证派发模型、清零条件属未命名的 R-MOVE-3、折半律连右移还是自减都不能由带内判定（该带只练到输入 2，分家点在 3；测试把这个分家点**算出来**不写死），做 (B) 必须发明前提。

② 登记表＝`golden_audit.rs::PARAM_LIFECYCLE_ROWS` 十行 L-1..L-10（行号不是 `R-*`，一行＝一条读数，带号＋判据号随行走）。**已建模 3 行**＝L-1 五块装载 2/3/3/4/1（`param::HandlerBlock::load_d`）、L-2 无独立清标志（`param::SlotArm::enter`）、L-9 d 是保持量（`param::ParamArm`）；**未建模 7 行**＝L-3 主装载是查表 69 笔→A-5、L-4 预置块同驻留内重写 2→5×10/5→2×10 且另一臂装载 8 无样→A-5、L-5 55 段收尾 28 折半＋27 他站→A-6、L-6 折半尾 724 执行/664 不变/60 改变（窗内 721/661/60，差的 3 笔在 f<3227）→缺**派发条件**（无需求行承载）、L-7 第二台折半机 advL3 217/4 且 play1 入口 0→缺该带 golden、L-8 18 站里 17 站只走装载支路（75/646）→A-5、L-10 开机 f4 ff→00＝**按裁决**不建模（RAM 初始化不是玩法）。

③ "不许隐式补 0"做成三条可执行证人（`tests/param_gap.rs` 18 条，本批全部新增）＝(a) 全 crate 代码里不许出现以 L-5/6/7 机制命名的标识符（剥注释与字面量，登记表散文照旧自由）；(b) `SlotArm`/`ParamArm`/`ParamLoad` 方法面恰好等于 `PARAM_API`；(c) 从 v3 golden 现算帧末迁移多重集对拍 `PARAM_FRAME_END_TRANSITIONS` 四条（2→1×32、1→0×28、2→5×10、5→2×10），顺带把"帧末只看得见 60 笔改变、看不见 661 笔静默执行"这个仪器差摆出来。另钉＝七槽值分布、迁移多重集（总 163）、清零按槽 19/19/16 且槽 1/4/5/6 恒 0、进 5 的 10 笔全为 2→5 且全在槽 2/3、离开 5 的 10 笔全为 5→2。

④ ★**电池抓出的真洞（已修）**：腿 (a) 首版按整标识符相等匹配 ⇒ `dampen` 红而 `dampen_slot` 绿，而带后缀恰是加机制时的自然写法；变异 M4 首版 **0 红**暴露此事。修法＝按**词**匹配（snake 段＋camel 峰＋去分隔符整词），豁免表 `DECAY_CENSUS_OWN_ITEMS` **逐项点名普查自身那五件**（不按模块豁免 ⇒ 宿模块照旧被扫），并新增一条把 6 种拼法全钉红、散文/字面量钉静默、豁免表**逐字钉**（扩充它＝悄悄删腿）。修后 M4/M11/M12 全红。

⑤ ★两条如实登记的空/半空＝(i) 我第一版 M8（把散文里 `halves`→`attenuates`）**构造性空**：该腿读 `"halving"`/`"clearing"`，分别还有 12／3 处，单点替换动不到它——0 红是**变异选错**不是判据失效（P5b40/P5b41 同族教训）；已把该腿改成可执行的"同一文件原文有词、剥完注释字面量后代码无词"对照，改打真靶后 2 红。(ii) 该语料级性质删光散文才红、改一行不红＝登记半空，不伪装单点敏感。

⑥ 变异电池 12 条全过空变异自检（先验 sha 真的变了才信其结论；还原按 `sha256` 复验＋`touch`，不吃 `cp -a` 的 mtime 假绿）＝M1 2 红／M2 2 红／M3 3 红／M4 2 红（修后）／M5 2 红／M6 **1 红**／M7 2 红／M8 2 红（修后）／M9 **1 红**／M10 **1 红**／M11 3 红／M12 2 红。M6/M9/M10 三条＝"删了它就只红它"的接线证人形状。首跑曾中途被杀留下脏 `src/param.rs`，已按 sha 逐字还原，并给 harness 加了"复跑只准校验、不准重新快照脏树"的门。

⑦ 适用范围与开放项＝十行全部是**带 0＝`tape_play1`** 的读数，`tapes/` 里只有带 0 的 golden 进本 crate（带 1/2/3 无），L-7 另属 advL3 只登记不比较；带 2 与带 0 在 f<4000 同源按半独立带看。第三件小事（C21 拿 P5b66 新站表复审计）**阻塞**＝`git ls-tree -r origin/main | grep -ci p5b66` 在远端 `725195b` 上仍为 0，不另起站表以免与主 agent 名册分叉，站表落地后只需重跑。

⑧ 修好的失败（本批自己引入又修掉，登记以免被当成既有状态）＝`the_frame_end_pin_has_teeth` 我曾加过一条"两条 pin 不得 shadow 同一行"的去重断言，把真数据判红：一台折半机本就留两种帧末形状（2→1、1→0）、一个预置本就一收一发（2→5、5→2）。改成"每条 pin 的 shadow 必须是登记里真实存在**且仍 Unmodelled** 的行，且被 shadow 集合恰好＝{L-4,L-6} 每个至少一条"——比去重更严，因为 pin 悄悄改指到一行**已建模**的行也会红（M9 就是打这条）。

⑨ ★引用勘正（认账）＝我在第四十七段把一句出处写成 `evidence/p5b57_m4_consumers.md:128`，**该文件不存在**，正确出处＝`implementations/js/games/doubledragon_js/workshop/evidence/p5b65_consumers.md:64`（§5.1 末行）；结论未受影响、来路串写错，教训＝引用前核文件名。另主 agent 那句"6 条形式到不了 $0316"的反驳口径已知悉，等 P5b66 证据文再引。

⑩ 读数与边界＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **21 套件 327 passed／0 failed／1 ignored**（净增 18 条＝`param_gap` 套件；基线 20 套件 309）、`cargo fmt -p double-dragon-ii -- --check` 净、`cargo clippy -p double-dragon-ii --offline --all-targets` 从 0 起编译后 warning **0**（中途我引入过 1 条 `manual_contains`，已修）。零规则越界＝不命名 `R-MOVE-2/3`、`Game::tick()` 不接相位、不建模扫描器/间接跳转表、`R-MOVE-1`/`R-PARAM-1` 断言一字未改、不读 `we`/`rt`/`rw`（A-5/A-6/A-7 仍 `satisfied_by: None`）、golden/tapes/manifest/采集器一字未动、`implementations/js/**` 只读、sabotage 零改动零 stage、共享 index 零写入。并行线＝取证线最新 `db62878`（P5b62 段 43）与后续 sabotage 段；本段纯追加、零删除。

## 第四十九段（本批＝P5b66 `$43,x` 路由标签写手普查＋派发映射＋`anim_tag_848d` 勘正＝纯取证零规则落地；远端基线 origin/main=725195b（Sabotage P74e-1），DD2 最新 a09b6ab（领域线 P5c23））

① 动机＝P5b64 答了"谁在读身份字节"、P5b65 答了"读走的低 7 位后来参与什么运算"，P5b64 交领域线口径里挂着的那一问还没答：**路由标签 `$43,x` 本身由谁写、写什么值、什么时候翻 bit7**。另有一条待办勘误：P5b65 §5.1 把 `anim_tag_848d` 内的参数写回写成"一条 STA 同时写 `$030F`/`$0316`"，并把"带内没走到"部分归因于 trace 预算——两处措辞都要用逐字节勘正层钉死。零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`、Rust 领域 crate 零改动、golden／采集器／已发表判据工具／idiom 文档一字未动。

② 量具（全部新建，不动已发表件）＝`tools/tag43_census.js`（通道①总线写流＋通道②派发三点采样：`bus.write` 上捕 `$43..$49`／`$c7..$cd` 每一次写，含名册外写手；写事件 PC＝指令尾+1，起始 PC 按 ROM 镜像回解）／`tools/tag43_static.js`（通道③静态名册：从 `core/cpu/mos6502.js` 的 SPEC 反查写形态后逐 span 指令边界走查，instr=20761 decFail=0）／`tools/animtag0316_static.js`（`anim_tag` 参数存储站勘正层）／`evidence/p5b66_witness.py`（判据 A/A1/A2/L★/B★/C/K★/D/E★/F★/G/H/I/J＋本轮新增 **N★**）／`p5b66_tables.py`／`p5b66_battery.py`／`p5b66_runs.sh`／`p5b66_fill.py`（读数→文本层：只做填充不产生新读数，自数笔数必须等于 pin 否则抛）。

③ 读数＝route 2361／4099／6296／11641＝**24397 笔**；首读＝决策读逐带全等（2361/4099/6296/11641 全等，diff 0）、`gapHist` 只有 `{0:n}`、X 两点之间漂移 0、落点未归属 0 笔；`inc $03c1,X` 走到 233／480／1352／1277；bit7 首读／决策读逐带 2128/2128、3619/3619、4944/4944、10364/10364。写事件 **57317 笔**（发布窗内 57032）＝`$43..$49` 族 4867／`$c7..$cd` 族 52165（窗内口径；全带口径 4891／52426，后者占 91.5%）。观测写手站四带去重 **101**＝命中静态名册 99＋名册外在已证段内 2（`ph$1d7fb sta $0,X`、`ph$1ef62 sta $3c,X`，都是基址落在族区间外的变址形态，目标由运行时 X 决定）＋**UNPROVEN 0**。位侧 bit7：`$43` 族 0→0 266／0→1 2305／**1→0 2320**／1→1 0。静态名册 `$43`=173（头槽 117／内槽 56）`$c7`=81 alias=0，写形态 37+2＝39 与 P5b46 相合；**N★ 117 站 ≡ P5b51/P5b52 `writers43` 117 站（差集 0/0）**。

④ ★发现＝(a) **派发三点定站 `ph$080b0`／`ph$080b7`／`ph$080c7`**：首版只采 `ph$080b0` 并称之为"决策时刻"，改两点时又把决策点写成 `ph$080ac`——ROM 逐字节证明 `ph$080ac` 是上一条例程的 `rts`（K★ 13 处站位字节逐条命中）；决策读紧随单条 `ASL A` ⇒ 表下标＝`2×($43,x&$7F)`，向量表 128 项×2B。(b) **L★ 跨通道对账**：本批用「route 钩＋ROM 向量表复算＋例程 span 归属」重算的 M 内／M 外划分，带 0＝**1620／741**，与 P5b9 用「7 个 handler 入口钩＋栈回溯」发表的 1620／741 逐项相等（两条通道观测对象完全不同）；带 1/2/3 是新读数 1968／2131、3346／2950、7548／4093。(c) 选择子→落点在带内与跨带都是函数（四带共 40 个取值），落点 100% 落已证 span，实际操作数与落点全部等于 ROM 表 `prg[$080CA+2×(raw7&$7F)]` 复算值（vecMismatch=0）。(d) `raw==raw7` 恒成立且 `gap` 恒 0 ⇒ **路由标签在一条例程内部没有被第三方改写的窗口**（写流与 route 同一条序号线，NMI 抢占窗口的写也在同一口径下计入）。(e) `anim_tag_848d` 勘正＝全库 135 条参数表存储站里落在该 span 的只有 **4 条**：`ph$084a4 sta $0316,X`（无链接）／`ph$0850a sta $030f,Y`（间隔 18 OTHER）／`ph$08525 sta $030f,Y`（间隔 2 ★槽选择子来自 `ph$08520 ldy $044a,X`）／`ph$0853a sta $0316,Y`（间隔 1 ★槽选择子来自 `ph$08537`）⇒ 一条 STA 不能同时写两表、两条 STA 的槽选择子不同源、身份字节在这里是**槽选择子**不是角度/距离的生产者；**带内 8 站全 0 执行的真因是 handler 入口 0 次执行**（间隔 2/1 条 ≪ 预算 12，同档控制组 route 24397 笔>0 证明钩机制有眼），不是 trace 预算。

⑤ 交领域线口径＝本批只回答"谁写、写什么值、路由到哪"，**不回答"什么时候派发"**：写手多≠派发多、写后值分布≠玩法含义。`bit7` 只登记一条机器事实（`ph$080b2 bmi` 使 `inc $03c1,X` 仅在 bit7=0 时执行），不给 `$03c1,x` 含义。第三十一／三十二段"带内没有清位的位算子"现在有逐站计数版本：**`$43` 族 2320 次 1→0 全部发生在整字节存储站（sta/stx/sty），带内唯一执行过的 RMW 写站 `ph$0ae63 inc $43,X`（140 笔）逐笔位侧都是 0→0** ⇒ 清 bit7 的手段在带内只有整字节换值，RMW 站存在但从未把 bit7 翻下来过。

⑥ 量具/证人自纠（证据文 §8 十七条：证人 10／表格 1／电池 3／填表 3）＝★最严重一条是 **B★ 分带变量泄漏**：四带循环复核用的 `R_/W_` 沿用上一段循环遗留的带 3 变量 ⇒ 带 3 被复核四遍、**带 0/1/2 一次都没复核而汇总照样打 PASS**；修法＝按带现取＋新增分带打印（`带0 route=2361 写=500、带1 4099/1042、带2 6296/743、带3 11641/2606`——四带数字各不相同本身就是这条泄漏修复的正面证人），口径教训＝跨带循环里凡复用上一段变量的判据都必须打印分带计数。★**N★ 读数行硬编码「≡」与「差集 0/0」**：M27 变异把名册改小后判据正确变红，但读数行仍写「116 站 ≡ 117 站（差集 0/0）」＝**判据红了、读数行在为旧结论背书**，现改为等号与差集笔数都从集合现算。★**电池分类器键表漏登记 N★**：变异确实被抓（`FAIL=["N★ …"]`、rc=1）却被归成 `RED`——分类器不参与判定只参与记账，比判据更容易漏。另：M25 首版构造性空变异（挑到 M 外 handler 搬出去＝没改任何输入）；填表层三处自伤（中文正文引号写成 ASCII `"` 截断字符串／把站点 `Counter` 当整数做算术／名册外两站说明无 `EXPECT_OUT` 守卫）；`p5b66_tables.py` 把 pin 的 `vals` **十进制**键按 16 进制解析（`$15` 显示成 `$21`）；D 判据红消息用 `%d` 吃 `ph$…` 字符串键崩；E★ 遇起始 PC 未回解的站直接崩⇒改登记归 A1；B★ 红消息 6 个 `%s` 只喂 5 个实参。6/7/8 三条同型：**红路径自身的格式化代码也要跑一遍**，否则绿路径永远不会触发它。

⑦ 全量验收与复现＝`bash evidence/p5b66_runs.sh <runDir>`（静态层＋anim_tag 层＋四带各两跑：`b*.log` 剥 `GEN→` 后 SAME、`b*.json`／`b*.jsonl` SAME；证人 `FAIL=[]`；末行 `== p5b66_runs 全绿 ==`）→ `python3 evidence/p5b66_battery.py <runDir>`＝**BASE=1 CAUGHT=27 RED=0 REGISTER=0 VACUOUS=2 BAD=0**（两条 VACUOUS 各有机械证人：M22＝`gapHist` 只有 `{0:n}` 无料可拉、M24＝四带 24397 笔决策读逐一验证 `(raw7<<1)&$ff` 与 `((raw7&$7f)<<1)&$ff` 全等＝掩码冗余）→ `python3 evidence/p5b66_fill.py <runDir> evidence/p5b66_battery_out.txt`（填 13 个占位，重跑 sha 不变＝幂等）。归档件＝`p5b66_gate_full.txt`／`p5b66_battery_out.txt`／`p5b66_pin_band{0..3}.json`／`p5b66_checksums.txt`；事件级 jsonl 不入库，靠 pin＋sha256 钉住。带独立性限制照旧：advance_p1 由 play1 加两处 poke 构成，带 2 按半独立带记权重。

⑧ 本批不证明＝不给 `$43,x`／`$c7,x` 任何取值下玩法结论；不证静态名册覆盖间址别名（`I/J` 的 ea 只登记不复算）；不证 bit7 的语义；不证 `$c7..$cd` 是 `$43..$49` 的镜像（同站并列登记但没有逐槽相等判据）；不证 M 外永不太运动；**不碰扫描门 `$003C,x` 与上游调度（P5b10/P5b12 的板窗）⇒ 路由标签写手 ≠ 派发条件**。开放项＝`$03c1,x` 由 `ph$080b4` 递增的对象、名册外两站逐站归属、派发选择子的**装载**侧（四带共 40 个取值，最高频 `$21`×… 由谁按什么规则选中）、`anim_tag_848d` 需要一条能真正走到它的带、`$c7` 低 7==#$21 的 259 笔值域归属。

⑨ 并行线与远端事实核对＝基线 origin/main=6949f56（领域线 P5c24 已入库，其第四十八段已在远端，本批对 HANDOFF.md 的改动纯追加 0 删除）；本批清单不含 `implementations/rust/**`，领域线在飞件零触碰；sabotage 最新 725195b（P74e-1），本批对 `implementations/js/games/sabotage_js/**` 与 `specs/gamediff/**` 零改动零 stage。远端事实只认 `git fetch && git ls-remote`，本地 main 陈旧不用作依据（`git status` 相对陈旧 HEAD 会把已入库件显示成未跟踪）。另登记两件在飞但不入库的杂项，免得下次逐文件普查误判：`evidence/p5b52_ivdiff_all.txt`／`p5b52_ivdiff_e5.txt` 是 P5b52 的临时输出、无任何文档引用；`core/cpu/mos6502.js` 与 `game/gen` 在本地是实体文件/目录而远端是符号链接（typechange，不属任何批次，不要 stage）。

本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第五十段（本批＝领域线 P5c25 帧末 `rt` ≠ 派发时刻读数＝把一条口径的**射程**量进 CI；代码件＝`src/trace.rs` 追加 v6 三键读者＋`src/golden_audit.rs` 追加对账层＋新建 `tests/index_channel_audit.rs`（17 条）＋`golden-manifest.sha256.txt` 的 v6 `#claim` 改写＋`specs/gamediff/README.md` 纯追加 147/0，基线 origin/main `9d445d9`；零规则扩展＝不命名 R-*、不接 `Game::tick()`、不建模扫描器/跳转表、R-MOVE-1/R-PARAM-1 断言一字未改、golden/tapes/采集器/契约字段/idiom 一字未动）：

① **本批只回答一个问题**＝取证线 P5b66 交付说明第三条「路由标签在例程内部无第三方改写窗口 ⇒ 帧末 `$43` 值＝决策时刻值，可作为领域侧 `rt` 读数的等价性依据」的**射程**。前半句是闭合读数（`p5b66_pin_band0.json → routeSample{routes:2361,gapHist:{0:2361}}`），但它比的是**同一条例程内部**首读 `ph$080b0` 与决策读 `ph$080b7` 那 7 字节；后半句把射程推到"帧末"。带 0 复算＝**推断跨了射程**，数据本身自洽：窗 `f≥3227`（事件只记到 f5599）桶 2773、派发读 `rd` 2361，帧末 `rt` 与派发读**不等 324 笔（13.7%）**，其中**低 7 位也不等 94 笔（4.0%）＝帧末记的是另一个 handler** ⇒ **`rt` 是帧末投影，不许当 `R-PARAM-1` 的驻留键**。

② **三键之间的其它读数**（同一份 v6，本 crate 复算）＝形态分解 bit7 0→1 后置于派发 227／1→0 于帧末消失 92（内低 7 不变 3 笔 `81→01`，逐笔都是整字节存储 `ph$12a4e`/`ph$1300e` ＝与 P5b52 §0.2「清除＝换一个不带 bit7 的索引字节、带内无位算子」同形，**不据此新增位算子或玩法语义**）／两侧 bit7 都 0 只换人 5；桶内次序四类 无对照 2037／读在前 316／夹中间 **8**（与 P5b55 带内 8 笔同数）／读在后 **0**；两个独立分区互相咬合（"桶内无改写"⇔"帧末等于读值"、"帧末不等"⇔"有同桶对照"）；**324/324 帧末之差都有作者**（同槽其后末笔 post 恰为帧末字节，无作者 0、作者不符 0）；「派发读＝派发时刻那笔值」违例 **0**＝P5b56 四带 3354 样本零违例在本 crate 内的第三把尺。整带口径另有一组数（`rd` 2479／不等 329（低 7 96）／次序 2150·320·9·0／`rw` 500 笔 42 站），**窗与带两个口径不许混引**。

③ **C21 结清**（P5c24 登记为等件的第三条小事）＝站表已在远端，复审计＝带 0 窗内 35 个 `rw` 写站点**全部可归属，未解释 0 站 0 笔**：`sta $43,X` 19 站 338＋`inc $43,X` 1 站 12（一次执行两笔总线写、首笔等值回写）＋`sty $43,X` 1 站 11 在 `writers43` 头槽名册内；`sta $45,X` 别名 14 站 115 不在其中＝逐站复算 P5b54 已发表 14 站 115 笔。代价写在契约里＝这张表钉成代码常量 `INDEX_SITE_CENSUS`，取证侧重算名册或重录 golden ⇒ 本测试红并要求提交说明点名。

④ **两条"不动代码"的核对**＝(a) P5b66 第四条 `anim_tag_848d` 勘正**不改动 `PARAM_LIFECYCLE_ROWS` 任何一行**（`grep -rn "anim_tag|848d|044a" **/*.rs` 全 crate 命中 1 处＝`hitgate.rs:86` 的 `AB_PARTNER`，P5c23 已裁决），它只改变 L-3/L-4 仍 `Unmodelled` 的**理由**＝那条静态候选连 handler 执行都没有；(b) `manifest` 里 v6 那句 claim 原文"only the K payloads and the ordinals are read here"自本批起不再成立 ⇒ **改写 claim**（sha/字节数一字未动，不跑 `--write`）＝P5c16「受影响那句 claim 必须重写」的兑现；留一句过时 claim 比留短句更坏。

⑤ **A-5/A-6 继续 `satisfied_by: None`，理由换掉**＝从"本 crate 没有读者"改成"读到的也不是装载块守卫那个时刻的字节"（帧末投影≠守卫读数）；退役条件不变＝拿到守卫自己读到的字节（事件级）。`PARAM_REQUIREMENTS` 全行 `None` 由测试钉住，MB10（拿 `rt` 把 A-5 标成已满足）2 红。

⑥ **变异电池 13 条＝1 恒等自检＋12 真变异，12/12 CAUGHT**（每条先验 sha≠基线才承认结论，跑完 sha 复验还原）：MB1 1 红／MB2 3／MB3 3／MB4 9／MB5 4／MB6 6／MB7 2／MB8 1／MB9 2／MB10 2／MB11 2／MB12 2；MB9/MB11/MB12＝"删了它就只红它"的接线证人形状。**电池自抓一处覆盖面不足**＝首版（17:09）MB8「站表只报少不报多」**0 红＝构造性空**，根因是夹具的"笔数变了"只造一个方向；补法＝把夹具补成**双向**（一个只报少的对账器挡不住被 inflate 的名册），复跑 1 红。**电池自伤一处（假红）**＝还原函数把 mtime 写回 2023-11-14 ⇒ cargo 按 mtime 指纹判变异体仍新鲜，紧接着的整包测试**用 2 条红报了 pristine 源里不存在的缺陷**；`touch` 回当前时刻后同命令 22 套件全绿 ⇒ 规程补一条＝**变异还原必须 `touch` 或 `cargo clean -p` 后再跑；sha 复验只证明字节回来了，不证明跑的是那份字节**（与 P5c18/P5c24 那条"不吃 `cp -a` 的 mtime 假绿"同坑反面）。永久空变异自检＝`the_clean_fixture_is_silent`＋MB0，每次跑。

⑦ **本批不证明**＝不证 golden 本身正确（这些是同一份文件内部三键之间的**关系**，自洽的假记录同样全过）；不证任何一次改写为什么发生（站名只当账目标签，不当因果不当意图）；不证带 1/2/3（`tapes/` 只有带 0 有 v6 golden，四带读数一律是引用）⇒ **带 0 结论不得外推**；不证 A-5/A-6/A-7 任一已闭合；不证 `bit7` 玩法语义，且不与 `$0446..$044c` 准入位／`$35` bit7／`$E0` bit4 任何一条互相替换；不证派发时机。三层证人分工写死＝JS 侧证配对与次序存在、`param_identity` 证给定参数的数值律、本批证**时刻归属**，互不冒充。

⑧ 读数＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **22 套件 344 passed／0 failed／1 ignored**（净增 17 条＝新套件；基线 21 套件 327）、`fmt --check` 净、`clippy --all-targets`（`cargo clean -p` 后）warning 0；`cargo build --examples` 净。并行线＝取证线最新 `ca11213`/`889c1e5`（P5b66）、sabotage 最新 `9d445d9`（P74g）＝本批基线。纪律不变：R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不接相位、sabotage 零改动零 stage、`implementations/js/**` 只读、共享 index 零写入。本段纯追加、零删除。

## 第五十一段（本批＝P5b67 `$43,x` 低 7 取值的生成形态＋同槽边图＋装载→生效延迟＝纯取证零规则落地；远端基线 origin/main=`bbb923c`（Sabotage P75a），DD2 取证线最新 `ca11213`（P5b66 §11）、领域线最新 `0a62dcd`（P5c25）、HANDOFF 最新 `8178322`（第五十段＝领域线 P5c25））

① 动机＝P5b66 答了「`$43,x` 由谁写、写什么值、什么时候翻 bit7」，P5b52 答了 bit7 侧向归属与装载块准入，留着的是**取值本身**：四带在飞的那些低 7 取值由哪些站、以什么生成形态装进来（立即数／表查／变量搬运／寄存器搬运／栈取／算术合成／自身改写／RMW 自身／多路／不明，档位写死不许中途加），同槽 `old→new` 的边图长什么样，装载到生效（该槽下一次派发读出新值）隔几帧，有没有装了却再没被派发的死装载。零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表判据工具一字未动、sabotage 区零改动零 stage。边界＝bit7 侧向与位侧形态（P5b52）、117 站名册推导本身（P5b51）、写手普查与派发映射（P5b66）都不重做；边图与延迟一律只登记共现，不给因果（那是 P5b10／P5b12 干预板窗的事）。

② 量具（全部新建，不动已发表件）＝`tools/tag43_loadsrc.js`（**四条通道**：①`bus.write` 捕 `$43..$49` 写流、起始 PC 回解口径同 P5b66；②每站一次的**有界逆向回溯定形**，遇 span 头／`jsr`／`rts`／`jmp`／分支就停住并登记 `stop`（`spanhead`／`border`／`multi`），绝不跨过程边界猜；③route 采样定「生效」，站位承 P5b66 勘正后的 `ph$080b0`／`ph$080c7`；④★本批新增**族读通道**＝`hook bus.read` 上凡读 `$43..$49` 的操作数访存按同一套回解口径归到指令起始，与编译入口通道共用同一条单调序号线 `obsTick`）／`evidence/p5b67_witness.py`（判据 A／B★／C★×2／D★／E★／F★／G★／H／I★／J）／`p5b67_tables.py`（T1 形态分布／T2 站点表／T3 延迟直方图，只搬运不产生新读数）／`p5b67_battery.py`（19 条变异）／`p5b67_runs.sh`（四带×两跑逐字节相同＋跑完自动叫证人）。

③ 读数＝事件流 **29288 条**（写 4891／派发 24397），起始 PC 回解未解 0／歧义 0；带内写 **4867** 笔、剔除 RMW 读回写后的**有效装载 4797** 笔（读回写 70 笔与有效装载成对，E★ 逐笔现算全中）；**低 7 真变化 2379 笔／101 种边**，生效三分 **2220／被覆盖 148／硬违例 0**（148 笔全部由「派发前同槽又被改写」逐笔给出证人），死装载 **11 笔**（带尾截断 2＋boot 段清零且该槽全带未被派发 9）；装载→生效延迟 **0 帧 205／1 帧 939／2 帧 1168／3 帧 24＝2336 笔占 98.65%**，长尾 32 笔单列（16…7493 帧）。形态分布（有效装载→其中低 7 真变化）＝立即数 1363→1292／表查 361→350／不明 346→345／多路 303→269／RMW 自身 70→70／变量搬运 53→53／**自身改写 2301→0**。链序证人＝ok **4065**／窗内否证 **0**／窗外否证 **0**／惰性武装当帧 36（窗内 27）／族读 **320739** 笔（归不到指令起始 4697 笔单列不当证人）／候选钩 317 个 pc／预装钩站点 178（四带重复计）。H 站点归属＝四带观测写站去重 **64**，UNPROVEN **0**；I★ 与 P5b66 普查三张表（带内写事件数、写后低 7 直方图、派发低 7 直方图）逐带逐键相等。

④ ★发现＝(a) **头条：占带内写事件 47.3% 的「自身改写」族（`lda $43,X → ora #$80 / and #$7f → sta $43,X`）从不改变低 7**——256 个入参全域现算 `fn(v)&$7f==v&$7f` 恒成立、证人层逐笔现算 2301 笔全中、对低 7 变化集合贡献 **0 笔**；于是「谁改写路由索引」收敛成极小的集合＝**立即数／表查／变量搬运／`inc`**（形态表里的寄存器搬运／栈取／算术合成三档四带**一笔都没出现**，别把档位存在读成带内存在）。(b) **名册口径必须分两层**：19 站只被 P5b66 名册覆盖（18 站基址 `$45`＋1 站基址 `$44`），因为 `writers43` 从构造上只收静态基址＝`$43`（`$43,X` 96＋`$0043` 21）；H 改成 `ROSTER51 ∪ ROSTER66 ∪ ALIAS` 并要求越 p5b51 的站逐站由证人独立解出静态基址、证明它不是 `$43`，否则算 p5b51 真缺口。(c) **★量具级发现：idiom 层 shell 让「编译入口钩」失明**——四带各 1 笔「链根从未执行」全在 f=20 boot 段（`ph$0a026 lda $43,X`），动态探针（ring buffer＋栈顶 `$9801`＝`ph$097ff` 那条 `jsr` 的返回地址）证明执行序列正常、boot 没有第二入口，真因是 idiom 把整条例程收进一个 shell、入口钩记录要等 shell 跑完才落而 STA 在 shell 内部；正解＝族读通道，修完窗内外否证全 0、boot 无需特例。教训登记＝**编译模式下「入口钩有没有记录」不等于「这条指令有没有执行」**。(d) 346 笔「不明」分布在 10 站，`stop` 只有 `spanhead`／`border` 两种，没有一笔是回溯走飞（最大 `ph$09fb3` 314 笔，最小 `ph$13859` 候选集为空）。(e) 「多路」303 笔只有 2 站说明回溯窗口不够用：`ph$184af sty $43,X`（233 笔，两个候选 `#$45`／`#$43` 都落在前跳 skip 窗内且编译入口通道记录它们**各执行 0 次**，观测值却是 `$2d/$2f/$33`）与 `ph$182f1`（3 笔，`$50` 无候选可解释）；其余多路站含表查候选，值域本就由表决定。(f) 边图形状（只登记共现）：`$00→$01` 548／`$01→$00` 212／`$2d→$00` 160／`$01→$2d` 117，生效落点最多的是 `slot_decay_tail_81ca` 771／`slot_restart_tail_81f2` 532／`slot_stream_arm_8c86` 238。

⑤ 交领域线口径＝(1) T1 装载形态分布是**参数生命周期**的素材，R-MOVE-2 谈「参数从哪来」可直接引表；(2) 低 7 只由 立即数／表查／变量搬运／`inc` 改写，bit7 翻转站对索引无贡献（与 P5b52 侧向归属互印，但不据此改任何已发表结论）；(3) 「装载 0–3 帧内第一次被派读到」占 98.65% 可作观测事实引用，但长尾 32 笔与死装载 11 笔必须同时引用。**不可交**＝边图与延迟全是共现，不是「谁触发谁」；本批不产生任何可落 Rust 的规则。

⑥ 量具／证人自纠（证据文 §6 十五条）＝★最严重一条＝**D★ 曾是零证人**：`chain_pcs` 排序后末位就是 STA 自己，首版把整个 `chain_pcs[1:]` 喂进组合器，每条链都报「形态 sta 不参与组合」并静默跳过，发表读数「逐笔现算 0 笔全中」其实一笔都没核；第一次修只修一头（组合器内部又做一次 `[1:]`，把中间那条 `ora #$80` 又切掉）⇒ 仍然 0 笔，现改成两参数分列＋`chk(Dn>0)` 让零证人硬失败。教训＝**判据必须自带「本判据至少核过 N 笔」的牙齿，否则静默跳过与全通过长得一模一样**。其次＝编译入口钩失真（④c）；H 名册口径分两层（把 19 个合法站打成越界）；RMW 读回写被当成静态预判形否证（改显式豁免并要求逐站 `predSkip ≤ rmwRead`）；`chain.badIn/badOut` 缺初值使窗内外拆分不成立；B★ 对变址别名站套族区间是错的（改核变址写形态）；表具要的 `kindAggRaw` 算了却没进钉档 ⇒ 发表表无法从归档复算；电池六处口径（判据标签未 strip、空变异探测比原始字节 ⇒ M13 漏判、`mut` 不支持四带同改 ⇒ M18 空转、M06 挑到 boot 派发 ⇒ 空转、M12 目标已无样本 ⇒ 改成造一对账上自洽的窗内否证、M04/M05/M14 的连带判据没写进 want）。

⑦ 全量验收与复现＝`bash evidence/p5b67_runs.sh <runDir>` → 12 项逐字节 SAME（四带×`log`／`json`／`jsonl`）＋`FAIL=[]`＋末行 `== p5b67_runs 全绿 ==` → `python3 evidence/p5b67_battery.py <runDir>`＝**BASE=1 CAUGHT=16 RED=0 REGISTER=1 VACUOUS=1 BAD=0**（19 条；REGISTER＝M11 摘形态标签只登记，说明值自校验按 kind 取站；VACUOUS＝M13 什么都不改，被内容级探测器抓到）→ `python3 evidence/p5b67_tables.py <runDir>` 复算与归档同。归档件＝`p5b67_gate_full.txt`／`p5b67_battery_out.txt`／`p5b67_pin_band{0..3}.json`／`p5b67_checksums.txt`；事件级 jsonl（四带合计约 3.4 MB）不入库，靠钉档＋sha256 钉住，钉档的 `kindAggRaw`／`kindAgg`／`kindAggEdge`／`latency`／`edges`／`siteRows` 足以复算证据文全部表。带独立性限制照旧：advance_p1 由 play1 加两处 poke 构成，带 2 按半独立带记权重；带 1/2/3 的发布窗自 f=0、带 0 自 f=3227。

⑧ 本批不证明＝不证明任何一条边的**因果**（边图／延迟／生效三分全是共现）；不证明 19 站越界的玩法语义、也不断言它们「应该」进 p5b51；不证明「不明／多路」站的真实取值路径（只证明有界回溯必须在那里停）；不证明低 7 取值的合法性边界（某索引是否有对应 handler 语义属派发映射）；不证明四带之外的行为；不证明链序证人覆盖全部写手（候选钩只对已证链上 317 个 pc 装配，钩外路径不在射程内）。开放项＝`ph$184af` 的窗口外第三路径、`$45` 族写站与槽位语义、长尾 32 笔与 11 笔死装载的分开解释（需要 P5b9 路由预测器）、「装载形态」到参数生命周期的归属（R-MOVE-2 未命名）。

⑨ 并行线与远端事实核对＝开工核对（`git fetch` 后）`origin/main` HEAD=`bbb923c`（Sabotage P75a）、DD2 取证线 `ca11213`、领域线 `0a62dcd`（P5c25）、`HANDOFF.md` 最新 `8178322`（第五十段）⇒ 本段编号第五十一段；开工与提交前对 `HANDOFF.md` 核对远端＝**删除 0**（新增只有本段）。本批清单只含 `HANDOFF.md` ＋ workshop 的 `tools/tag43_loadsrc.js` 与 12 件 `evidence/p5b67_*`，不含 `implementations/rust/**`、不含 `specs/gamediff/**`、不含 sabotage 区；领域线在飞件零触碰。远端事实只认 `git fetch`＋`git log/ls-remote`，本地 main 陈旧不作依据（`git status` 相对陈旧 HEAD 会把已入库件显示成 modified；`core/cpu/mos6502.js` 与 `game/gen` 是 typechange，不属任何批次，不要 stage）。另登记一条规程教训：本批第一次追加 HANDOFF 用了 `grep -c … && cat >>`，`grep -c` 零命中时退出码 1 把追加整个短路掉 ⇒ 追加后必须用行数差与内容指纹复核，不许只看命令「跑成功了」。

本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。
## 第五十二段（本批＝领域线 P5c26 路由索引的**身份归属**与**装载→生效延迟**＝把 P5b67 交来的两条口径变成每次都会跑的证人＋回答它的自查请求；代码件＝`src/golden_audit.rs` 追加一层（~740 行）＋`tests/index_channel_audit.rs` 同套件追加 15 条（17→32）＋`specs/gamediff/README.md` 纯追加 159/0，基线 origin/main `791715f`（＝P5b67 代码件）；零规则扩展＝不命名 `R-*`、不接 `Game::tick()`、不建模扫描器/跳转表、`R-MOVE-1`/`R-PARAM-1` 断言与阈值一字未改、golden/tapes/采集器/契约字段/idiom 一字未动）：

① 任务来源＝取证线 P5b67 交来的两条读数＋一条自查请求（它的头条＝占带内写事件 47.3% 的自身改写族 `lda $43,X → ora #$80 / and #$7f → sta $43,X` 对低 7 变化贡献 **0 笔**，请我自查"有没有把 bit7 站计成路由变更"）。自查＝**量出来的零**，四条 grep 口径与命中数都可复跑（`src/*.rs` 28 个文件）：五件原始类型名（`DispatchRead`/`IndexWrite`/`IndexRow`/`IndexChannel`/`read_index_channel`）只命中 `trace.rs`(14)＋`golden_audit.rs`(27)，其余 26 模块 0；延迟类词（`latency`/`takes_effect`/`age_frames`/`ttl`/`pending_load`/`load_effect` 等八个）在 `golden_audit` 之外 **0**；`"ph$…` 字面量在外 **1**＝`trace.rs:553` 解码器校验自己的 token 前缀；名字像"写⇒换 handler"的项 **7** 命中全部属 `state_pred::SlotFields::from_bytes`（六字节上下文数组的字段解码，第四十七段已裁过，与本通道无关）；`param::HandlerBlock` 是 `enum`，驻留键＝枚举值而不是 `u8`。⇒ 没有可改的合槽、也没有可拆的"装载即改路由"；这条与第四十七段互补：那段说"准入位没有领域代表"，本段说"原始路由字节没有领域消费者"，所以那个坑不是被避免了，而是**没有地方能发生**。它不等于"两位分离已建好"——是还没建，退役条件写在 README ⑥。

② 逐站身份归属钉（`INDEX_SITE_IDENTITY`，窗口 `f≥3227`）＝35 站逐站"低 7 位真变化"笔数，与 P5c25 的写笔数表并列且**站点集合相等**：窗内写 **476**／身份变更 **227**／身份中性 **249**；三站 `ph$0a02a` 153＋`ph$081d7` 75＋`ph$08d99` 5＝**233 笔（窗口写量 48.9%）身份变更 0**，恰＝pin `siteRows[].low7stable:true` 集合（`ph$0ae63` 标 `false`＝`inc $43,X` 一次执行两笔总线写、首笔等值回写，本表 12 笔/6 次变更）。★两口径纪律＝pin 的 `siteRows[].edges` 是**带**数（`ph$09fb3` 22/21、`ph$12a00` 16/14、`ph$1816d` 13/12 窗内更少），`edges.events=227` 才是**窗**口径；引用不写口径看起来就像失配。另登记 P5b67 的原话"档位存在≠带内存在"（装载形态表里寄存器搬运／栈取／算术合成三档四带零笔）⇒ 本表只钉"谁换了人"，不钉"有几种换人方式"。

③ 装载→生效延迟（`index_load_measures`，按 `@n` 轴配对、**不按帧桶**）＝227 笔装载＝226 配上＋**1 笔死装载**（`f5599 slot2 ph$0868d $92→$00` ord 7300＝记录尾部截断，同 pin `edges.deadLatency=1`）；本 crate 复算直方图 `{0:11,1:149,2:61,3:4,402:1}`，三桶内 225、长尾 1（402）。★与取证 pin `{1:150,2:60}` 差**一笔桶位**（总数/死装载/长尾/三桶内合计/0 桶全同）＝**开放项**：已定位到 `$02→$01` 那条边（窗内 10 笔，落在桶 2 的两笔候选＝`f3506 slot3` 与 `f3602 slot2`，都是 `ph$13217` 装载且其槽在那一桶整体无派发），机制假设**未证**＝pin 的 route 帧取在扫描首站 `ph$080b0`、golden `rd` 在决策站 `ph$080c7` 落桶，而 P5b50 §1 已证帧边界可坐在一次 tick 中间（方向只可能把我的数字推大一帧）。测试钉的是 `latency_distance(measured, cited) == 2`，将来变成 0 会**红**＝这条开放项的退役信号；**修法永远是补归属，不是加宽桶**。带内 32 笔长尾＋11 笔死装载是**引用**（`tapes/` 只有带 0 有 golden）。模型侧不建这条＝`INDEX_LOAD_ROWS` I-1 显式 `Unmodelled`。

④ 新立的跨桶效果律＝装载装的身份＝该槽下次派发读到的身份，除非中间有可见改写顶掉它：**220 observed／6 superseded／0 unexplained**（＝pin `effectOk/effectOver/effectBad` 逐项相等）。它不是 P5c25 那条"派发读派发时刻值"的重述：后者在同桶内比，本条跨桶配对（P5b55 §4 的 22 例"派发在上一桶"正是桶内配分会造假缺失的形状），夹具里"一个桶装、下一桶读出谁都没装的身份"专门证明这条腿看得到而桶内两条律看不到。

⑤ 结构证人＝原始路由字节没有领域消费者（双向防恒真）：`RAW_INDEX_TYPES` 五件 × `RAW_INDEX_CONSUMER_MODULES`（逐字钉 `&["golden_audit","trace"]`），名单外点名＝红、名单内不再点名＝也红；测试快照是手写清单，故另立 `the_snapshot_covers_every_compiled_module` 把它钉回 `lib.rs` 的模块集合（P5c16 那条"手写清单必须有编译期事实兜住"的同族）。射程＝已编译 crate，不管测试文件怎么写。

⑥ 需求行与退役条件＝新增 I-1/I-2/I-3 三行全 `Unmodelled`（出口＝P5b9 路由预测器／需求行 A-5），`A-5/A-6/A-7` 继续 `satisfied_by: None`；退役条件三条＝(a) 拿到守卫时刻 int 级读数（A-5）⇒ 才谈得上把整字节＋解码位建成字段，届时 ① 的结构性零同时失效须重跑；(b) 取证侧给出决策时刻帧归属 ⇒ ③ 的 `latency_distance` 归 0；(c) 有人把路由索引接进 `Game::tick()` 或 `param` 驻留键 ⇒ 必须先故意加宽消费者名单，且第四十七段的两位分离条件一起生效。

⑦ 新测试 15 条（同套件 17→32，逐条"证什么/不证什么"见 `specs/gamediff/README.md` P5c26 节 ⑦ 表）＝归属复算／中性站"写得多、换人零"／两表集合相等／三类失配各自可触发／**中性站计数器的活体腿**（否则"实测 0"与"从没数"长得一样）／延迟直方图＋尾部不许删／效果律三值分开钉／干净夹具静默且夹具计数被钉死／跨桶失配只红新类／死装载与倒序对各有自己的计数腿／**活体腿**（把一笔真实装载的 post 挪开⇒恰 1 违例且桶内律全静默；给真实死装载补一笔读⇒死计数 1→0；补一笔矛盾读⇒恰 1 违例）／消费者名单双向／快照对账 `lib.rs`／登记表三行仍全开。

⑧ 变异电池 13 条（每条先过"字节真的变了"的空变异自检＝sha 与 pristine 相同判 VACUOUS-EDIT；还原按 sha256 复验**并 `touch` 成当前时刻**＝P5c25 的 mtime 假红教训）＝**MB0 恒等 BASE 0 红**，MB1..MB13 **全部 CAUGHT**：MB1 把 `carries_identity` 改成整字节比较＝正是 P5b67 那个坑 ⇒ 7 条红；MB2 一站计数写错⇒1；MB3 删一行⇒3；MB4 中性站计数器不再自增⇒**只有活体腿抓到 1 条**；MB5 配对取最后一条读⇒3；MB6 配对改桶内（P5b55 假缺失形状）⇒5；MB7 去掉 superseded 分支⇒2；MB8 死装载计成违例⇒4；MB9 去掉"读在更早桶"计数⇒**只红 1 条**；MB10 `latency_distance` 恒返 0⇒**只红 1 条**（就是 ③ 那条退役证人）；MB11 把 `param` 塞进消费者名单⇒2；MB12 去掉"未声明模块跳过"守卫⇒**只红 1 条**；MB13 把 I-2 标 `Modelled` 指向不存在符号⇒1。**本批无半空登记**：MB4 在首版确实是半空（只有 0 断言时抓不到），补了 ⑦ 的活体计数腿才闭上——登记在此因为它正是 P5b40/P5b41/P5b67 §6 那一族"静默跳过与全通过长得一模一样"。电池自身的两处自纠＝首版 MB10 锚点用了一行式签名（rustfmt 后是三行）启动即 anchor 断言、MB12 锚点在文件里命中 2 次（另一处是 P5c24 的同族守卫）⇒ 改为带上下文行的唯一锚点，并新增 `--anchors-only` 预检模式（14 条锚点全 OK 才允许跑真电池）与逐条落盘（防中途中止丢结果）。

⑨ 门禁读数＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **22 套件 359 passed／0 failed／1 ignored**（基线 344，净增 15 全在同一套件内）；`cargo fmt -p double-dragon-ii -- --check` 退出 0；`cargo clippy -p double-dragon-ii --offline --all-targets` **0 warning**（先 `cargo clean -p double-dragon-ii` 保证真编译，`Checking…Finished` 有实际编译证据）。本批无新钉档产物，故第四十二段那条"交付日志必须在只含已入库文件＋本次产物的目录里跑出来"在此体现为＝电池与门禁日志都在 `/tmp/p5c26/` 现场跑，根因分析见第四十二段与第四十三段 ⑮，本段不复述；本段按定稿三条做前缀证人（重新 `fetch`→`cmp` 共享文件与 `origin/main` blob→追加后首失配字节＝远端长度）。

⑩ 远端事实与并行线＝开工 `git fetch` 后 `origin/main`＝`791715f`（P5b67 代码件），提交代码件前复述＝`f51eaa7`（Sabotage P76b，父链含 `791715f` ⇒ 基线未被改写；中间两笔＝Sabotage P76a/P76b 与本域无关），代码件落 `0d45e42`（逐文件 blob 3/3 SAME）；`HANDOFF.md` 追加前与 `origin/main` blob 逐字节相同（7273 行／926943 字节）⇒ 严格前缀成立后才追加本段。清单只含 `implementations/rust/crates/games/double-dragon-ii/{src/golden_audit.rs,tests/index_channel_audit.rs}` ＋ `specs/gamediff/README.md`（第二笔＝`HANDOFF.md`）；不含 `implementations/js/**`（含 workshop 工具／golden／tapes／evidence）、不含 sabotage 区，那些一路只读。本批不证明＝不证 golden 本身正确（同文件各键自洽，一段自洽的假记录同样全过）；不证任何一笔写入为什么发生、更不证来自玩家意图；不证低 7 变更＝玩法状态转换；不证装载延迟的因果或上界（分布是共现）；不证带 1/2/3；不证 A-5/A-6/A-7 任一已闭合；不证 `$43,x` bit7 的玩法语义，且不与 `$0446..$044c` 准入位、`$35` bit7、`$E0` bit4 中任何一条互相替换（P5b63/P5b64 的口径照用不外推）。

本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/js/**` 只读。

## 第五十三段（本批＝P5b68 `$43,x` 低 7 装载事件的**直接调用者归属**＝纯取证零规则落地；远端基线 origin/main=`ba55367`（Sabotage P77a，`HANDOFF.md` 与其 blob 逐字节相同后才追加），DD2 取证线最新 `791715f`（P5b67）、领域线最新 `4406625`（P5c26 HANDOFF＋代码件 `0d45e42`）、sabotage 最新 `ba55367`）

① 本批只答一条问题：**每笔 `$43,x` 低 7 装载发生当场，机器栈顶第 0 层返回址是谁**（答 P5b67 §4.5「`ph$184af` 两个候选生产者各执行 0 次、装载却 233 次 ⇒ 窗口外第三路径」）；「谁决定走这条路」不答。口径先钉三件事＝6502 的 JSR 压 `JSR址+2`（本核 `core/cpu/mos6502.js` 的 `case "jsr"` 与编译产物 `game/gen/dd2.prg.gen.js` 同形）⇒ **JSR 逻辑址＝ra−2**；键为 `ret$<ra>@ph$<造这一帧的指令自己的 phys>`，★不与 `motion_paramlife`／`motion_tick_k` 的 `@ph$physOf(ra+1)`（那是 RTS 续跑址）混用；只取第 0 层（人造帧另看第 1 层且同样过机器级判据），第 2 层起只登记——P5b10 在 `motion_gate` 上撞过「错位一格读出假 `ret$c206`，而 `ph$1c204` 真实指令是 INY」。

② 五条通道＝① 写流（回解口径同 P5b66／P5b67，`unres`／`ambig`＝0）② ★栈通道（本批新增：`jsr*`／`bridge`／`bankDrift`／`noFrame`／`noRa` 五档当场判定）③ ★全量 JSR 名册钩（已证边界 1385 站全装 `cpu.compiled`，可挂钩 1309／入口 shell 装不上 76）④ ★影子栈（只登记：四带 RTS 弹栈 116657 次撞空）⑤ ★ambient route（`ph$080b0` 首读／`ph$080c7` 落点，登记「当时正派发哪个 handler」）。

③ 读数＝事件流四带 29288（写 4891／派发 24397）、序号线末端 2861／5141／7039／14247；带内（发布窗内）有效装载 470/1030/738/2559＝**4797**，全带有效装载 4821＝原始写事件 4891 − RMW 读回写 70（发布窗外那 24 笔全在带 0 boot）；帧种类 `jsr:toTrampoline` 2371／`jsr:sameRoutine` 2012／`bridge:jsr` 307／`jsr:other` 103（2.1%，残余档很小）／`noFrame` 1／`noRa` 3，低 7 真变化 2379；站点 64 站全部落在 p5b51 名册 ∪ P5b66 站点表 ∪ 2 个别名内（UNPROVEN 0）。

④ ★**人造帧（RTS 桥）307 笔＝带内装载的 6.4%**：机理＝6502 没有间接 JSR，page12 的 `$8081` 派发段 `lda $43,x`→`bpl`（bit7=0 不派发）→`and #$7f`→`cmp #$7f`/`beq`（低 7＝127 也不派发）→`asl A`→`tay`→`lda $80a4/$80a5,Y`→**`lda #$80/pha`＋`lda #$a2/pha`（手工压返回址 `$80a2`）**→`$80a0 jmpi ($0029)`→`$80a3 rts`。于是这条边在栈上长得与 JSR 帧一模一样，但 `ra−2`＝`$80a0` 的字节是 `6c 29 00` 而非 `$20`；证人 B★ 逐笔核三件事（`ROM[ra−2]∈{4C,6C}`＋下一条正好是 `rts`＋全 16 页该逻辑址都不是 `0x20`）。四带 12/90/13/192，低 7 全真变化，第 1 层恒为 `ret$8039@ph$18037`（那条是 `jsr $8081`），落点站带 0 `ph$1816d`、带 1 加 `ph$182aa`、带 3 再加 `ph$1817d`/`ph$182f1`。⇒ 任何按「返回址−2 处是否 JSR 操作码」数派发的工具都会把这 307 笔算成归属失败。

⑤ ★`ph$184af` 的第三路径闭合：233 笔第 0 层只有 `ret$8185@ph$18183`（169）与 `ret$8174@ph$18172`（64）两个键，都是 `jsr $842b`（`slot_target_gate_842b`）、帧种类 toTrampoline，逐带 11/88/11/123 与 P5b67 发表的 233 笔相同；通道③收不到**只因为这两条 JSR 正好是 idiom 例程入口指令**（shell 对入口 pc 走 `gen(c)` 不查 `cpu.compiled[entry]`，`hookable=false`）⇒ 所谓「窗口外第三路径」从来不是入口神秘，而是**第二条观测通道在那两站失明**。取值侧同时给出静态解释：`$842b` 例程内从 `$845c` 往后有 9 条边直落写手 `$84af`、绕开 p5b67 那两个候选 `ldy #$43`/`#$45`；观测值直方图恰好 {45,47,51}，与 `ldy #$2d`@`$8494`／`#$2f`@`$8489`／`#$33`@`$846d` 一一对应，另外六个站内立即数（17/48/49/66/67/69）四带零出现（最后两个就是那两个候选）；全库扫描（16 个物理页 × 8 种相对分支落点，加上双字节 `af 84` 在全库的唯一出现 `ph$1847d`＝`$847c jmp $84af` 的操作数）证明落进 `$84af`／`$84ad` 的边只有站内那些。**不指认具体走了哪条边**（未采分支轨迹），间接跳转不在静态射程。

⑥ ★249 笔「JSR 帧但通道③无记录」的机器理由只有一种：入口 shell 249／当场还没执行 0／该 phys 不是已证 JSR 边界 0／可挂钩却无记录（真反证）0；按站＝`ph$184af@ph$18183` 169、`@ph$18172` 64、`ph$13859@ph$12a83` 11、`ph$138a3@ph$12a83` 3、`ph$1322d@ph$12ee9` 2，全部落在 76 个装不上钩的站里 ⇒ 承 P5b67 §4.3：**编译模式下「入口钩有没有记录」不等于「这条指令有没有执行」**。

⑦ 四笔栈顶解释不了（全部单列不当证人）：全在 `ph$1935f`（`slot_stream_spawn_92f7`）带 2 且写后值都是 127——f4809 s4 `ra=$ba0e`（`ph$1ba0c` 不是已证边界，字节 `$02` 不是 `$20`）、f7497 s4 `$480f`、f7497 s5 `$481a`、f8901 s4 `$4825`（三个 ra < `$8000`，零页／栈区残留），影子栈四笔全 `ne`。只登记不解释进入方式；交叉参考但不裁决＝§④ 的派发段里有 `cmp #$7f`/`beq` 明确让低 7＝127 的槽跳过派发，与 P5b56「六例被派发索引都是 `$7f`」同源。

⑧ ★两处 handler 分派器不是同一处物理指令（文档口径警告）：page6 的 `$80ad`/`$80b0`/`$80b9`（表基址 `$80ca`，P5b9 勘正 ASL 缩放因子那条）与 page12 的 `$8081`/`$8084`/`$808e`/`$80a0`（表基址 `$80a4`，本批的桥）形状相同、字节不同，page12 的 `$80b9` 落在**向量表数据**上（`81 75`＝`sta ($75,X)`）⇒ 以后写「`$80B9` 的 ASL」必须带物理页或窗口；两者的关系（同一份源码两份拷贝？各自在什么 bank 下被用）本批不裁决。

⑨ ★量具／证人自纠十三条，最重的三条＝(a) **phys→逻辑反解不能用奇偶快捷式**（MMC3 四个 8K 槽，奇偶式只对 `$8000`/`$A000` 成立，DD2 大量顶层代码在固定槽里，曾把 `ph$1ed39` 键成 `$ad39`；带 0 的 JSR 钩执行 441420 次里 235607 次落在后两个槽；量具改 `logNow()` 问 `ours.mmc3.prg` 当前映射，证人只核「页内偏移逐位相同＋`ra−2`∈程序窗口」，修好后带 1 通道有记录 842→852、无记录 98→88）(b) **名册查找必须在写事件当场做**（`cpu.physOf` 依赖当时 bank，收尾算会造出 5 笔假「查无此边界」；`rosN`/`rosHook`/`rosRun` 现已随写事件进 jsonl 与钉档）(c) **表具必须只读入库钉档**（首版读 `b*.jsonl` 而 jsonl 不入库 ⇒ 发表表无法从仓库复算，这是 P5b67 勘正 14 同一课；改完 T0 与事件流现算逐格相同、T1／T2 合计口径改为全带＝差额正是带 0 窗外 24 笔）。另含：站点助记符／RMW 形只在钉档 `siteRows`（W 行没有 `mn`，首版 KeyError）、`"|---|---|---|%s---|" % "---|" * n` 里 `%` 与 `*` 同优先级左结合会把整条分隔符重复 n 遍（表头列数翻倍）、站级「原始写事件」栏首版 `META.setdefault` 只取带 0、C★ 第 4 栏与 P5b67 `edges` 同口径不分窗、报错串必须以判据标签开头否则电池无法机械归因。

⑩ 验收＝`bash evidence/p5b68_runs.sh` 四带×两跑 12 项逐字节 SAME（日志剥「  GEN→」）＋证人 `FAIL=[]`＋`EXIT=0`，且与现算基线 `/tmp` 侧八件逐字节相同；电池 21 条 **BASE=1 CAUGHT=20 RED=0 REGISTER=1 VACUOUS=1 BAD=0**（M09 记 REGISTER＝站级 `siteRows.win` 本层不独立复算，只经 C★ 传递 P5b67 已发表值，留成 REGISTER 是让这个边界以后改动时可见）；表具从**入库钉档**复算与文档内表逐字节相同。归档 `p5b68_{load_caller.md,gate_full.txt,battery_out.txt,pin_band0..3.json,checksums.txt}`；事件级 jsonl（四带 6.2 MB）不入库。

⑪ 交领域线：可交＝直接调用者表（T2／T3，引 `n(全带)` 与 `win`／`low7` 时必须同时带 §④ 与 §⑥ 两条口径）、两条与玩法无关的机器事实（栈上「像 JSR」不等于 JSR；钩上没记录不等于没执行）、粒度必须停在**站**这一层（一个写手站≠一个调用者）、低 7＝127 目前唯一有字节支撑的说法是派发段 `cmp #$7f`/`beq` 跳过派发。不可交＝谁决定调用（因果零证据，T2 的 ambient handler 列只是共现）、装载值与 bit7 的玩法语义、以及「R-MOVE-1 数值正确」或「调用者表正确」被读成 Rust 已能复现行走与滑行。R-MOVE-2／R-MOVE-3 仍未命名，`Game::tick()` 不连，本批零 Rust 改动。

⑫ 本批不证明＝任何调用边的因果；§⑦ 四笔残留的进入方式；静态可达表对间接跳转的完备性；`jsr:other` 103 笔与 19 站（只被 P5b66 名册覆盖）的玩法语义；`$003C,x` bit5（P5b10 遗留无正反对照）与 `$E0 bit4` 的来源；四带之外行为（带 2 半独立带）；影子栈；76 个 shell 站之外「装钩的 JSR 都执行过」。

⑬ 纪律与并行线：本批只写 `workshop/tools/**`＋`workshop/evidence/**`＋本段 `HANDOFF.md`；`implementations/rust/**` 属领域线（Bacon），sabotage 区零改动零 stage，`specs/gamediff/**` 不碰；本地 HEAD 陈旧（`98de300`）造成的 `implementations/rust/**`／`.../sabotage_js/**`／`specs/gamediff/**` 噪声与 `core/cpu/mos6502.js`、`game/gen` 的 typechange 一律不 stage。本段纯追加、零删除。
## 第五十四段（本批＝领域线 P5c27 对 P5b68 三条口径的自查＝「返回址−2 是不是 JSR」／「phys→逻辑的奇偶快捷式」／「钩子缺录 ≠ 未发生」＝**量出来的零＋七处措辞收紧**；代码件＝`src/golden_audit.rs`＋`tests/index_channel_audit.rs`＋`tests/advtail_grid.rs`（全部是注释与断言说明文字）＋`specs/gamediff/README.md` 纯追加 44/0，远端代码件 `9e5f964`（基线 origin/main `03d077c`＝P5b68，逐文件 blob 4/4 SAME）；零规则扩展＝不命名 `R-*`、不接 `Game::tick()`、不建模扫描器/跳转表、**一个断言值与阈值都没动**、`R-MOVE-1`/`R-PARAM-1` 一字未改、golden/tapes/采集器/契约字段/idiom 一字未动）：

① 任务来源＝取证线 P5b68（`workshop/evidence/p5b68_load_caller.md`）交来的三条会影响「任何用栈／用钩重建控制流」的口径，并请我自查两条：领域侧有没有按**「返回址−2 处的字节是不是 `$20`」**给控制流分类、有没有把 **`$80B9` 当成唯一的 ASL 派发点**。四条自查口径与命中数都可复跑（`src/*.rs`＋`tests/*.rs`）：(a)「`ra−2`／opcode `$20` 分类」＝**0**（全 crate 唯一的 `wrapping_sub(2)` 是 `src/nest.rs:643` 的**栈指针**律 `ret_sp = sp_entry−2`，`nest_grid.rs` 钉 `ret_sp==0xfb`，与取字节分类调用者无关）；(b)「phys→逻辑反解／奇偶快捷式」＝**0**（`ph$…` 站点标签在本 crate 是**不透明字符串**，`trace.rs:553` 只校验前缀、从不反解；逻辑址→bank 只有 `nest::Prg::read` 与 `rowhandler::Rom::read` 两处，用的都是**四槽式** `pg[(a-$8000)>>13]*$2000+(a&$1FFF)`，且 `nest.rs:358-363` 的注释本身就在解释「后两个槽不是恒等映射」）；(c)「`$80B9` 唯一 ASL」＝21 处 ASL 里**只有 1 处**引 `$80B9` 且没带页（`tests/advtail_grid.rs:380`）⇒ 已收紧为「**page 6** 的 `$80ad`/`$80b0`/`$80b9`（表基址 `$80ca`）」并写明 page 12 有基址 `$80a4` 的同形状派发桥、两者关系取证侧未裁决；(d)「钩子缺录被当成未发生」＝收紧前 **11** 处 ⇒ 收紧 **7** 处 ⇒ 复跑剩 **4** 处（1 处本来就是 `no dispatch read` 通道口径／2 处逐字**引用**取证线原句／1 处是 `tests/param_gap.rs:312` 的**测试夹具字符串**，不冒充读数）。

② 收紧的理由＝P5b68 §1c 给了一个**机器理由**让真实事件可以不在通道里（编译模式下 idiom 例程入口 shell 不查 `cpu.compiled[entry]`，名册 1385 站里 76 站装不上钩；该批那 249 笔「JSR 帧但通道无记录」全部由此解释）⇒「死装载」只能定义为「**该槽其后在通道里没有再出现派发读**」，不能写成「该槽再没派发过」。落点＝`golden_audit.rs` 的路由索引块新增**第三条口径**「**通道里的静默≠事件缺席**」＋口径 2 那句改为 `no dispatch **read** … is recorded`＋`LoadPair::read`/`LoadOutcome::NeverRead`/`IndexLoadMeasures`/`DeadLoad` 四处文档（共 5 处）＋`tests/index_channel_audit.rs` 一处文档句与一处断言**说明文字**（被钉的帧 5599／槽 2／站 `ph$0868d`／`$92→$00`／ord 7300／死装载 1 笔一字未动）＝共 7 处。`INDEX_LOAD_ROWS` 里 I-1 的 `behaviour` 文本**不改**——那是 P5b67 自己那句的转述，引用不替原作者改口径。

③ 两条变异自检（证明「四槽式」不是空话；每条先过字节级空变异自检，还原按 sha256 复验＋`touch`）＝**MP1** `nest::Prg::read` 的 `pg[win]`→`pg[win % 2]`（只认前两个槽的奇偶式）⇒ **CAUGHT，6 条红**（`a_cartridge_read_follows_the_window_mapping`／`a_window_mapping_outside_the_published_prg_is_refused`／`multi_hop_returns_are_registered_not_explained`／`replaying_the_whole_grid_moves_no_numbers`／`the_laws_hold_on_every_point_that_came_back`／`the_refusal_boundary_is_the_producers_boundary`；证人本体＝`tests/nest_grid.rs:988-999` 那组「窗口 2/3 是 bank 14/15、同一逻辑址在不同 `pg` 下是不同 bank」）；**MP2** `rowhandler::Rom::read` 同样改 `pg[win % 2]` ⇒ **MISSED＝如实登记为半空**：已提交的两份 viewport grid 里没有一笔点会读 `$C000..$FFFF`（读远槽的 12 点先因行首原因被拒），于是「本该拒绝」变成「返回一个看似合理的字节」在当前数据上无人可抓。这是既有射程边界而非本批新洞（`rowhandler::Rom` 的射程＝恒等视口 bank 4/5/14/15 的 `$8000..$FFFF`，后两个槽的读法一律拒绝而非重放），退役条件已写进 `specs/gamediff/README.md` P5c27 ③：将来出现任何在 `pg[2]/pg[3]` 所指窗口里取字段的点，必须先补 `Rom::read` 的窗口证人再谈重放。

④ 接过来的口径登记成红线（不实现）＝键 `ret$<ra>@ph$<造帧指令自己的 phys>` ⇒ JSR 逻辑址＝`ra−2`，与 motion_paramlife/motion_tick_k 的 `@ph$physOf(ra+1)`（RTS 续跑址）**不互换**，且本 crate 的 v6 读者**不读** `ret$`（只吃 `rd`/`we`/`rw`/`rt`），故此条只是引用与未来读者的约束；**人造帧 307 笔＝带内装载的 6.4%**（page 12 的 `$8081` 派发段手工压返回址 `$80a2`＋`jmpi ($0029)`，`ra−2=$80a0` 的字节是 `6c 29 00` 非 `$20`）登记为**围栏**＝任何「按栈顶返回址数派发」的模型会把这 307 笔算成归属失败，本 crate 既无栈上派发计数也不许新增；凡引「`$80B9` 的 ASL」必须带页或窗口；`ph$184af` 的「第三路径」闭合（233 笔全来自 `jsr $842b`，`{45,47,51}` ↔ `ldy #$2d/#$2f/#$33`）只把 P5c24 里 L-2 那行的**出处**指准，**不改**它 `Unmodelled` 的状态，也不给「谁选了这个值」——条件仍写作「由未取证的子程序谓词决定」（P5b61 口径）；低 7＝127 唯一有字节支撑的说法仍只是派发段 `cmp #$7f / beq` 跳过派发，不升格成玩法语义。

⑤ 门禁与远端事实＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **22 套件 359 passed／0 failed／1 ignored**，且**逐套件条数与 P5c26 完全相同**（纯注释与说明文字改动的预期形状；若某套件条数变了就说明我动了断言）；`cargo fmt -p double-dragon-ii -- --check` 净；`cargo clippy -p double-dragon-ii --offline --all-targets` **0 warning**（先 `cargo clean -p`）。开工与提交前 `git fetch`＋`ls-remote` 复述＝`03d077c`（P5b68）⇒ 代码件落 `9e5f964`；`specs/gamediff/README.md` 追加对远端**删除 0／新增 44**；`HANDOFF.md` 追加前与 `origin/main` blob 逐字节相同 ⇒ 严格前缀成立后追加本段（一批一段、作者＝第一个为该批立档者，纯追加段不走 `cp -a`，规程见第四十二段与第四十三段 ⑮，本段不复述根因）。清单只含上述 4 个路径，不含 `implementations/js/**`（workshop 工具／golden／tapes／evidence 全程只读）、不含 sabotage 区。本批不证明＝不证 golden 本身正确；不证「通道里没有」＝「机器上没发生」（②正是为拦住这句）；不证任何派发**由谁决定**；不证 page 6 与 page 12 两个派发器的关系；不证低 7＝127 的玩法语义；不证 `rowhandler::Rom::read` 在远槽窗口下能重放（③ MP2 恰是它的无证区）。

本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/js/**` 只读。

## 第五十五段（本批＝P5b69 handler **执行窗口**的机器级闭合＋窗口归属 vs ambient 归属失配率＝纯取证零规则落地；远端基线 origin/main=`294b3b5`（提交前 tip），DD2 取证线最新入库 `03d077c`（P5b68）、领域线最新 `9e5f964`（P5c27 代码件）＋`039b1e6`（P5c27 HANDOFF）、sabotage 独立推进；量具件＝新建 `tools/handler_window.js`＋`tools/idiom_spans.js`＋`tools/vector_table_census_static.js`＋`tools/dis_span.js`，归档 18 件见 `evidence/p5b69_checksums.txt`）

① 本批只答一条问题：**一次 handler 执行在机器上从哪里到哪里**，并把「窗口内改了哪些运动参数（`$43..$49` 路由索引／`$030F..$0315` 角度／`$0316..$031C` 距离）」按窗口归属，最后给出**窗口归属与 ambient 归属的失配率**。动机＝P5b66／67／68 把写事件挂在「当时 ambient 派发的那个 handler」上，ambient 只是**时间邻近**（同槽最近一次派发是谁），从来没人证明过这笔写发生在该 handler 的执行期间。不答：谁决定 handler 被选中（路由属 P5b9／P5b10）、handler 内部语义、任何 R-MOVE 规则。

② 括号站位（逐字节可复算，全部用 `tools/dis_span.js` 现算核对）＝**C6**（page6，表基址 `ph$080ca`）扫描环 `$8058 ldy #$00`→`$805a lda $003c,Y`→`$805d bpl $806a`（bit7 清零不扫）→`$805f and #$20`→`$8061 bne $806a`（bit5 置位不扫）→`$8063 tya`→`$8064 pha`→**`$8065 jsr $80ad`**→**`$8068 pla`＝闭合点**；分派器体 `$80ad sta $19`→`$80b0 lda $43,X`→`$80b2 bmi`→`$80b7 lda $43,X`→`$80b9 asl`（×2，P5b9 勘正不是 `<<2`）→`$80bb/$80c0 lda $80ca/$80cb,Y`→**`$80c7 jmp ($0029)`＝开括号**。体内没有 handler 返回点（P5b13「挂不到返回点」的真相）⇒ 用 JSR 帧本身当返回址。**C12**（page12，表基址 `ph$180a4`）外层 `$8026 lda $3c,X`→`$802f lda $36,X`→`$802f bpl $8037`（bit7 清零才走 C12）→**`$8037 jsr $8081`**／续跑点 `$803a`；体内 `$8084 lda $43,X`→`$8086 bpl $80a3`（bit7 **清零**早退）→`$8088 and #$7f`→`$808a cmp #$7f`→`$808c beq $80a3`（低 7＝`$7f` 早退，不是「索引为 0」）→`$808e asl`→`$8090/$8095 lda $80a4/$80a5,Y`→`$809a/$809d` 压人造返回址 `$80a2`→**`$80a0 jmp ($0029)`＝开括号**→**`$80a3 rts`＝三合一落点**（两条早退＋handler 返回）。两条链**逻辑地址重叠**（都在 `$8000-$9FFF`）⇒ 一律按 phys 分家。

③ ★闭合性读数＝两链合计 **33319 对括号**（C6 24515／C12 8804）栈式重放四项（未闭合／嵌套／混层／跨发布窗 straddle）全 0，ANOM 类型集合为空；跨度直方图 `C6 0:23357 1:1158`／`C12 0:8723 1:81`；NMI 进过窗口 2181 笔／2180 个窗（两个口径不同，差的那笔＝同窗进两次，首版当同一个数四带全红）；向量捕获被中断劈开 C6 7/5/16/27、C12 1/1/0/19（单窗最多 27 笔）。⇒「窗口内写」不再是推断：每笔都能指回一个有开括号、有闭合点、栈深恒定的区间。

④ ★失配率（分母＝该族发布窗内写事件，与分子同口径）＝`dist` 869/1395/2758/2679 → **0.0%／0.5%／0.3%／0.4%**（窗内写**全部**落 C6 链窗口，`C12_ambEq` 四带全 0）／`i43` 476/1042/743/2606 → **38.2%／37.7%／43.1%／38.7%**（其中约三分之二是「写发生在两把括号之外」）／`ang` 675/627/1114/4974 → **93.2%／91.1%／92.1%／99.9%**（多数是「根本不在任何括号内」）。**同一个 ambient 口径对不同状态族的解释力差两到三个数量级**：角度装载是全局动作，按 ambient 归属＝给全局动作发了一张槽级身份证。

⑤ ★两张向量表的**真实上界＝紧跟其后的那个已证例程头**：C6 表基址 `ph$080ca`＋2×128＝`ph$081ca`＝`slot_decay_tail_81ca` 头（128 槽全 head、120 去重目标）；C12 表基址 `ph$180a4` 实际**只有 96 槽**，＋2×96＝`ph$18164`＝`slot_pre_state1_8164` 头，按与 C6 同宽的 128 槽去读，`idx ≥ 96` 读到的是那个例程的代码字节（`$3ba6`／`$a907` 这类看着像指针的字节对）。表项有两种机器形态：65 项指向 `target_gate_stub_8172` **内部**那条 `$8175 RTS`、19 项指向 `rts_lander_82f4` ⇒ C★ 放弃「handler 名后缀＝目标址」旧规则（919 条例程里 151 例名字不带地址后缀），改成三条独立腿（ROM 现算目标／idiom 名册按 phys 现查标签／非名册首址时该址实字节必须恰为 `$60`）。

⑥ ★括号外的「表区读者」**一笔都不读表项**：四带 C6 6332／C12 2571 全是跨页被丢弃的读——C6 只有一格 `$81f6→$8119`（来自 `$81f4 bmi $8219`，目标跨页时本核先发 `($81f6&$ff00)|($8219&$ff)`）；C12 全部来自 `lda $81fe,Y`（`ph$181c0`／`ph$181e2` 的 `b9 fe 81`）。终版把三档归类（`dummyBr`／`dummyY`／`other`）做到**每一笔**括号外读，只有 `other` 进硬零 ⇒ 四带 `other` 全 0，「分派器之外没有真读者」这条硬零重新成立（此前不是不成立，是被丢弃读淹没）。

⑦ ★量具／证人自纠十九条，本轮新增六条最该记住＝**14** 括号外读分三档，混成一档会把 8903 笔丢弃读当成「表被外面读」，硬零只能降级成观察项；**15** 待定读的「下一笔」不分括号内外（首版一开括号就掐掉待定读 ⇒ 带 3 只归类到 6656 笔、另有 13506 笔从未归类，那句话当时只剩三分之一证据）；**16** 查 ROM／反汇编表必须用 **phys**、算跳转目标必须用**逻辑**址（C12 读者逻辑址 `$81c3` 真身 `ph$181c3`，按逻辑址读到 phys page2 偏移字节 `9b`≠`b9`，证人 K 首版被这条绊倒）；**17** 半条＝观察项必须真的打印；**18** ★「第二判据互证」是虚的——`rts@180a3` 定类处 `stackSaysReturn` 只是 `winSaysReturn` 的别名，两个布尔同源 ⇒ `cls` 取 `DISAGREE` 与 `anom(c12_rts_class)` 两条分支不可达、`ctxSaysEarly` 算了没用；头注释原写「判据① 当场栈顶字是否 `$80a2`」也是错的，那是**开括号**处的人造帧自检（`bridgeBad12`），闭合处拿栈顶字定类恰恰就是第 4 条那次 788 全 DISAGREE 的事故 ⇒ 现在写成与代码一致：定类只有 `sp==开括号 sp+2` 一条，`bpl`／`beq` taken 只用来命名早退，互证降级为四带计数恒等式（`rts` 总数==`jsr` 总数，`jsr`==`bpl`+`beq`+开窗，表具新增一行直读差值全 0）；**19** ★证据文里的反汇编必须现算不能手抄——本轮自查出 §2 有 8 处与 ROM 字节不符（C6 扫描环 `and #$20`／`bne`／`pha`／`jsr` 四条地址整体错位 1–2、漏写 `$805d bpl` 与 `$8063 tya`、把取向量的两条 `lda` 标成开括号；C12 的 `$8086 bpl` 早退方向写反、`$808c beq` 的比较对象写错），全部现算改正，并补上「`jsr` 全库唯一」的字节型枚举自证（全 ROM `20 ad 80` 只命中 `ph$08065`、`20 81 80` 只命中 `ph$18037`）。

⑧ 电池 27 条＝**BASE=1 CAUGHT=26 RED=0 REGISTER=0 VACUOUS=1(M25) BAD=0**（`evidence/p5b69_battery_out.txt`）。本轮新增两条口径写进文件头＝(a) **I／J 是兜底网**，任何改动带 0 已发表读数（含由事件流推出的 ambient 帧差直方图与派发标签档）的变异都会同时红在业务判据与 I／J 上，CAUGHT 的口径始终是「红的判据集合与指定集合完全相等」不是子集；(b) 变异样本必须落在判据射程里（M06 首版挑的派发窗口内没有发布窗内写事件 ⇒ E★ 无从比对只剩 B★ 红＝BAD，改挑被窗内写引用那条后双双按预期红）。新增 M23b／M23c 两档档位偷改：M23b（`dummyBr`→`other`）红 F＋J，**M23c（`dummyBr`→`dummyY`，全部计数一字不动）只有 K 的 ROM 现算能抓**。

⑨ 验收与复现＝`bash evidence/p5b69_runs.sh`（四带×两跑逐字节 SAME＋证人 `FAIL=[]`）、`python3 evidence/p5b69_battery.py`、`python3 evidence/p5b69_tables.py`、`node --check tools/handler_window.js`、`node tools/vector_table_census_static.js --json`、`node tools/dis_span.js`。注释级改动另配了**读数不变证人**＝改前（归档带）与改后的带 0 `b0.json` 逐字节相同、stdout 除目录名行外逐字节相同；钉档导出件在生成带（run4）与归档带（run5）两次导出**逐字段相同**⇒ 换带重跑不会让钉档悄悄漂。逐带钉档首次入库 `p5b69_pin_band{0..3}.json`（abs 13 栏／label 34-48 行／括号外逐格读者→被读＋phys＋档位），供下一批做 D★ 式跨批口径恒等。

⑩ 交领域线＝可交三条：(1) **窗口口径**——判断「这段状态是不是这个 handler 写的」要看写是否落在其执行窗口内（机器级可闭合），不能看「同槽最近一次派发是谁」，Rust 侧 `MotionTable`／参数装载归属同理；(2) **失配率本身**——`ang` 91%–99.9% 失配 ⇒ 角度写入是全局动作，不要在领域模型里建模成「某个敌人 handler 每帧自己设角度」；(3) 两条编译模式观测事实——编译块里数据读发生时 `cpu.pc` 已是**指令后址**（写手 PC 与指令起始 PC 差 2–3，引用要写清算哪个），跨页丢弃读会落进**任意**数据地址窗口（任何按地址窗口的计数必须先剥丢弃读）。

⑪ 不可交三条＝(1) **ambient 归属当因果**：P5b66/67/68 装载—派发配对里凡属 `i43`／`ang` 的部分，窗口口径重述前不要移植；(2) R-MOVE-1 的数值正确**不等于** Rust 已能复现行走与滑行（P5b65 边界，本批一字不改）；(3) 本批不给任何 handler 派玩法语义，也不裁决「谁决定 handler 被选中」。另登记一条边界＝C12 定类**没有逐笔第二判据互证**（§⑦ 第 18 条），它的可靠性来自 sp 位移判据＋四带计数恒等式＋`earlyUnexplained`／`rtsNoCtx`／别名站全零。

⑫ 本批不证明＝判据牙齿只在带 0（`tape_play1` 发布窗 3227 帧）完整，带 1／带 3 是全带、带 2 是半独立带；`$003C,x` bit5 带内无正反样本、窗口口径不裁决它；窗口归属只说「写发生在谁的区间内」不说「handler 为什么写」（参数语义仍属 R-MOVE-2 取证）；不证明括号闭合性对所有 bank／所有 handler 成立（外推边界＝见过的 62 个 `(链,idx)` 键与 128＋96 个表项覆盖的例程集合）；不裁决 `ang` 高失配的**原因**，只登记失配率本身。

⑬ 纪律与并行线＝本批只写 `workshop/tools/**`＋`workshop/evidence/**`＋本段 `HANDOFF.md`；`implementations/rust/**` 属领域线（Bacon，§⑩ 三条已转达），sabotage 区（tmux `apple-87`）零改动零 stage，`specs/gamediff/**` 与 jsonl／`__pycache__` 不入库；不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、golden／idiom／契约／已发表判据工具一字未动；本地 HEAD 陈旧（`98de300`）造成的 rust／sabotage／specs 的 M 与旧批次件 `??` 属噪声，唯一可信校验＝逐文件 `origin/main` blob 对比。

## 第五十六段（本批＝领域线 P5c28 把 P5b69 的三条口径做成 Rust 侧每次都会跑的证人＝**窗口归属 vs ambient 归属**＋**通道射程**＋**ROM 引用必须现算**；代码件＝`src/golden_audit.rs` 追加归属层（+1297/0）＋新建 `tests/attribution_audit.rs`（23 条）＋`specs/gamediff/README.md` 纯追加 69/0，远端代码件 `7caa177`（基线 origin/main `8ba636f`，逐文件 blob 3/3 SAME，ls-remote 复述同值）；零规则扩展＝不命名 `R-*`、不接 `Game::tick()`、不建模扫描器／间接跳转表、**一个断言值与阈值都没动**、`R-MOVE-1`／`R-PARAM-1` 一字未改、golden／tapes／采集器／契约字段／idiom 一字未动）

① 任务来源＝取证线 P5b69（`workshop/evidence/p5b69_handler_window.md`，远端 `cfc8c65`）交出三条口径：判断「这段状态是不是某个 handler 写的」要看写是否落在该 handler 的**执行窗口**内、不能看「同槽最近一次派发是谁」；失配率本身＝同一 ambient 口径对不同状态族解释力差两到三个数量级；证据文自身反汇编 8 处与 ROM 不符 ⇒ 凡引指令语义以现算为准。本批把这三条落成可执行登记，**不新增规则**。**分母口径先钉死**＝该族在该带发布窗内的写事件数（钉档 `win`），P5b69 T1 打印的 `n`/`winLd` 是另外两个数、引用时不得当分母。

② 三层读数都可复算（不是抄来的表）：`WINDOW_FAMILIES` 每族每带满足「agree＋ambient 指另一链＋窗口属别槽＋无括号 == 分母」12/12，率由分类现算 ⇒ ang 932/911/921/999‰、i43 382/377/431/387‰、dist 0/5/3/4‰，并把「每一带上 ang 的失配份额至少是 dist 的一百倍」钉成断言，于是**只有 dist 一族的 ambient 读数可用作论证**（P5b66/67/68 挂在 handler 上的 ang 配对在窗口口径重述前不得移植）；`DISPATCH_CHAINS` 把 `rd` 的人口与 page 6 链括号数在两个切口上对齐（2479／窗内 2361，Rust 复算与 P5b69 钉档两刀全等），page 12 桥 743／742、**96 槽**、`observed_by=None`，盲区份额钉成 **742/3103=239‰**；配对按 `@n` 判、帧桶只报不判＝全带 1623 笔内核调用 → 同桶 **1601**＋前一桶 **22**＋更前 **0**＋无先行读 **0**（带 0 窗内 1620＝1598+22），同一数据按帧桶配对会造出 **22 笔假「内核没有派发」**。

③ 两条纪律登记成红测试：C12 的返回定类只有**一条**机器判据（`sp == 开括号 sp+2`）＋计数恒等式，故登记为 `ChainCriterion::Single{criterion, corroboration}`，谁把它改写成未命名的 `CrossValidated` 就红（P5b69 §6 第 18 条＝那条「互证」是虚的）；两链**形状相同、字节不同** ⇒ `page` 列必填、开括号站点不得重名（P5b68 §8）。ROM 账 14 行／28 标记：每条指令级引用必须带**页＋站点＋现算工具＋phys 区间**，`FromEvidenceDoc`（抄文档）一律判红；扫描器覆盖 `$80/$81/$9e/$9f`、豁免 `$8000`、排除 `ph$…` 站点标签与更长十六进制串；两个方向都查（有引用无行＝红，有行而引用从该模块消失／模块名不存在＝红）；**自证豁免被计数并钉为 2 行**（只被账本自身引用的行，对这两行账本是登记本不是证人）。

④ 归属声明登记 `WRITE_CLAIMS` W-1..W-10 ＝承重律不得建立在 ambient-only 上／不得有律建立在 `ang` 族上／ambient-only 声明必须写明重述出口。当前 W-9（`i43`）／W-10（`ang`）＝ambient-only 被拒并各带出口，承重的只有 W-1（装载一次律）与 W-2（装载守卫读路由索引字节）且都不建在 ang 上；`ang` 今天连写事件通道都没有 ⇒ 它的窗口重述**连尝试都做不了**。

⑤ 电池 **M0..M14**（每条先过空变异自检＝编辑必须单点命中且真改变被比较值；还原按 sha256 复验＋`touch`）：M0 只改 `ang.holds` 的**散文措辞**必须静默（23 条全绿＝牙齿咬的是被比较值不是任何改动）；M1 census 一格／M2 引用率一格／M3 C6 opens／M4 盲区引用／M6 账本行指向不存在模块／M7 源码里塞未登记的 `$80d0`／M8 让 C12 声称有观察者／M9 让 W-4（ang）承重／M10 W-3 丢引用／M11 W-10 指向不存在的族／M13 配对距离恒置 0／M14 扫描前缀换成 `$8zz` ⇒ **全 CAUGHT**；**M5**（把配对的「前一桶」臂折进「同桶」）＝接线证人，三条配对腿全红；**M12 首版 MISSED**（把 `unexplained_kernels` 掏成恒空无人能抓）⇒ 当场补 `the_unexplained_witness_can_fire`（合成夹具：一笔无先行读＋一笔九桶之前）后 **CAUGHT 且只红它**。另**如实登记一条派生耦合**（不是漏判据）：引用率由分类算出 ⇒ 「删掉整个类别」会同时红 census 腿与率腿，两腿只在**保持失配总数不变**的编辑下可分离，这条写进断言说明而不是假装第二个红是漏洞。

⑥ 本批不证明＝不证 golden 本身正确（只读它，哈希未动）；**不证未挂钩的 C12 链不触及运动内核**（其内核调用会落进与 page 6 读同一帧桶，本层不可分辨——`observed_by=None` 是射程声明不是豁免）；不证窗口位置＝因果（括号只说写发生在这个执行区间里）；不证 bands 1..3（`tapes/` 只有带 0 有 golden，其余三带是引用）；不证那 14 行是正确反汇编（本层**不重跑反汇编器**，数值级现算在 `tests/machine_grid.rs`）；不证失配率成因（ang 为何几乎全窗、i43 的 38% 由谁贡献）；不证任何派发**由谁决定**；`$0446..$044c` 准入位／`$35` bit7／`$E0` bit4 三条不得互相替换；不给 `Game::tick()` 接相位、不命名 `R-MOVE-2/R-MOVE-3`、不改任何既有断言值与阈值。

⑦ 门禁与远端事实＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **23 套件 382 passed／0 failed／1 ignored**，其余 22 套件与 P5c27 **逐套件条数完全相同**（纯新增套件的预期形状；某套件条数变了就说明我动了断言）；`cargo fmt -p double-dragon-ii -- --check` 净；`cargo clippy -p double-dragon-ii --offline --all-targets` **0 warning**（先 `cargo clean -p`，并跑正对照＝临时注入 `iter_nth` 探针确会报警，随后按 sha256 逐字还原）。开工与提交前 `git fetch`＋`ls-remote` 复述＝`8ba636f`（sabotage P77f）⇒ 代码件落 `7caa177`；`specs/gamediff/README.md` 追加对远端**删除 0／新增 69**，`HANDOFF.md` 追加前 `cmp` 与远端逐字节相同（严格前缀成立）。

本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/js/**` 只读。

## 第五十七段（本批＝P5b70 窗口内运动参数写的「取值来源」与「写后流向」＝四带 19197 笔写逐笔归属，值预测 100% 命中、MISS 类四带全 0；基线 origin/main f1edbed，事件流不入库、由 PIN_ABS（19 列×4 带）＋PIN_SITE（逐站五元组×4 带）钉住）

① **本批只答一条问题**：P5b69 把写入按机器级执行窗归属之后——这批 i43/ang/dist 写的值从哪条装载指令来、能否用该指令自己的操作数按 6502 语义逐例预测命中、写完是否真被内核／路由消费。三口径分开可证伪：①括号层沿用 P5b69 闭合与跨批 `meta.windows` 恒等；②值来源层用 selector_life 定案的 onEnd 连续观察对（def 执行当场核「预测寄存器==实际寄存器」，违例＝`defBad` 要求硬零）；③流向层按 `$9E38` 内核入口 K／路由站 R／被同族新写抢先 O／带内未见消费 PENDING。不回答派发时机与状态转换。

② **读数（`tools/window_valuesrc.js` 四带各两跑逐字节 SAME；表格由 `evidence/p5b70_tables.py` 现算入 `p5b70_tables.md`）**：四带有效写合计 **19197**（带 0/1/2/3＝2058/3052/3875/10212），分类只有 `HIT_DEF` 19122＋`HIT_ENTRY` 2＋`RMW_HIT` 73，**`MISS_DEF`/`MISS_ENTRY`/`RMW_MISS`/`DEF_UNPREDICTABLE`/`NO_DEF_AT_ALL`/`UNRESOLVED` 四带全 0**；`defBad` 四带硬零（def 执行 2577 万/2350 万/5200 万/5181 万），不可算项全部落在 I/O 窗口读显式分档（100633/93761/185171/182646）；内核入口 3204/4214/7025/17216，带 0 窗内 1623（与 P5b12 的 entK 同数，winD0 712 与 P5b9 的 709 差 3＝obsK/compiled 口径差，已在证据文注明不混同）。

③ **发现**：值来源分三族——折半（`ph$081cd lsr`→`ph$081ce sta $0316,X` 四带 5515 笔全 HIT，其中 `0→0` 占 664/1056/1724/1637，带 0 非零折半只有 `2→1` 32 次与 `1→0` 28 次 ⇒ 复核 P5b8「折半是 2→1→0 收尾不是逐帧衰减」）、表装载（`ph$181ba lda $81ec,Y` ang 3010 笔／`ph$08201 lda $8240,Y` dist 618 笔，操作数在 ROM 窗口者证人逐笔读 ROM 复算 312/389/358/2991 笔）、状态 handler 立即数（角度呈 `#$00/$40/$80/$c0` 四方向族，距离含 `#$2` 行走与 `#$3` 滑行装载 `ph$08810`／`ph$08e58`）。**写入≠生效**：`dist` 绝大多数被内核消费（带 0＝856/879），`ang` 的 O 高达两至四成（同槽多趟角度装载换人，集中 `typepos_table_81b7`／`slot_record_copy_9ff5`／`flip_setter_net_b23c`），`i43` 主要被路由消费（452/487）；`PENDING` 逐笔核对后基本是 f=4 开机 RAM 清零（pre=255→0，槽 1/4/5/6 本带内未参与）与带尾槽转不活动，不是丢账。`HIT_ENTRY` 全带仅 2 笔（f=3314 站 `ph$181ca`），该站正是 P5b8 勘误过的 `phys$181CA` 角表装载拷贝 ⇒ 两条独立链在同一地址互证。新边界：站表 `fam` 列＝首见家族，`ph$1fd7b`（`page4_fill_shift`）是同一条变址写在 `$030F..$031C` 上滑动的**跨族站**（带 1/2/3 同现）⇒「按地址区间归族」≠「按语义归族」。`dcand=0` 仅 24~26 笔/带且集中在开机清零与吸引画面，玩法路径为 0。

④ **证人与电池**：证人十条判据 A/B★/C★/D★/E★/F/G/I/J 四带 `FAILtags={}`、`FAIL=[]`；D★ 用独立 Python 版 defPred 复算并用 ROM 镜像反查操作码（模式字母逐字母相等），E★ 独立算 `op(pre)`，G 腿独立重放 pending 消费机制，I/J 把 19 列绝对读数与逐站多重集（含 R／O／X 流规模本身）钉死。电池 20 条变异 **BASE=1 CAUGHT=20 RED=0 BAD=0**（`evidence/p5b70_battery_out.txt` 归档），首跑 15 条偏差逐条归因并把理由写进用例注释（M01/M03/M04/M05/M20 的 want 里凭直觉加的 G/I/J 全部按口径撤掉，M11/M14/M16 补上 I）。

⑤ **量具自纠第 20～33 条**（详见 `evidence/p5b70_param_source.md` §6）：20 站位字节手抄 3 处错被字节自校验拦下；21 `A & disown; B &` 把 B 拆回原 cwd；22 `pgrep -x bash`＋grep 自身命令行＝自杀，实测发生；23 I/O 窗口读不分档⇒`defBad` 假红 14021；24 `consumed` 是回填字段不能在跑带期聚合；25 入口钩 169 站全落 `__idioShell`⇒入口参照降级为弱证据；26 无入口参照时 fallback 的新鲜度不可判；**27 `p5b70_fillpin.py` 首版从未执行（少一个中括号的语法错＋`"%r,"%r` 对元组取模崩）⇒未跑过的件＝不存在的件**；28 证人 A 腿把「s 全局唯一」当判据，而 X 的 s 是闭合点 seq（P5b69 第 12 条）⇒3221/3222 假红，改为唯一性只判非 X＋X.s 必落在非 X 集合或流尾 seqMax＋流内 (s,rank) 单调；29 `$9FBF` 尾入口只计数不入流⇒改为事件类型 `T` 入流（`K` 专指 `$9E38`），A 腿分别对账；30 `pla` 的操作数是栈顶字节（JS 现读、`dd.ov` 却为 null 令 Python 崩）⇒嵌进 `ov` 并划入 RAM 级边界；31 D 腿只比操作码长度⇒收紧为逐字母相等（先验 5092 条 dd 零违例）；32 电池 `tag_of` 不认 `A[0] ` 前缀且 LABELS 带★而证人不带⇒全判 BAD；33 电池只读 `FAIL=`（仅前 20 条）被 B 腿刷屏挤掉 C★/I⇒证人另打 `FAILtags=`。另两条加强证人：C 腿补「工具发表 `meta.windows` 必须等于证人现算汇总」（否则手改 `nmiInside` 的 M12 会溜过）、J 腿补「工具登记的族必须真在该站出现过」。

⑥ **交领域线**（子代理 Bacon）：可交＝装载站名册（折半／表装载／状态立即数三族）、值预测 100% 命中这一事实、写后流向口径（写入与生效是两个事件；PENDING 只在开机与带尾）、折半是 `2→1→0` 收尾且 2/3 来自不同立即数站。不可交＝派发闸门与「谁把槽路由到含运动尾 handler」（候选模型仍只有 L1＋干预证据，**不命名**）、状态转换与 x=63 因果、「装载站＝领域参数设定者」（只认最近一条 def，一条值可能多站接力）、家族归属的语义性。

⑦ **入库件**（全部在 `implementations/js/games/doubledragon_js/workshop/**`）：`tools/window_valuesrc.js`、`evidence/p5b70_{witness.py,fillpin.py,tables.py,tables.md,runs.sh,battery.py,battery_out.txt,param_source.md,checksums.txt}`；`b*.jsonl`／`b*.json` 不入库。本段纯追加、零删除。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第五十八段（本批＝P5b71 handler 级运动参数生命周期＝每个 handler（链＋`$43,x`＋例程名）在自己执行窗内对运动参数做了什么；纯取证零规则落地；基线 origin/main `d2d0680`（P5b70），输入＝P5b70 已钉事件流（sha256 钉在 `evidence/p5b71_checksums.txt` 的 `input:` 行），本批不重跑机器、事件流不入库、`implementations/rust/**` 零改动）：

① **本批只答一条问题**：每个 handler 组在自己的执行窗内对三族运动参数（`$43..$49` 路由索引／`$030F..$0315` 角度／`$0316..$031C` 距离）做了什么——从哪条指令取得、是否修改、改完流向哪里。不答派发闸门、状态转换条件、玩法语义。口径三条可分开证伪：窗＝事件 `O` 开括号，闭合用 LIFO 栈并对每条 `X` 逐笔校验 `chain/idx/slot` 与栈顶一致；写作 `V`（剔 RMW 回读）与内核入口 `K` 按事件自带的 `ws` 归窗（`ws` 在事件发生时刻取自栈顶，与配对无关）；d 来源五类＝`self`（本窗自装）／`sameH`（同 handler 组早先窗装）／`otherH`（别的 handler 窗装）／`outside`（窗外装载）／`none`（查无来源）。

② **结构恒等（四带逐带现算＝p5b70 发表数）**：窗数 3222/6117/7851/16129、含内核窗 1623/2042/3800/7698（合计 **15163**＝`kernel.win`）、窗内写作 1432/2492/2754/7009（发布窗 1422/2492/2754/7009＝`writes.inWindow`）；硬零七项＝悬空 V、悬空 K、无 handler 窗、未闭合、`X` 键位失配、`X` 落空、★内核 d ≠ 同槽最近一笔 dist 写 post。闭合配对由 P5b69 的「最近未闭合窗」启发式升级为 LIFO＋逐笔键位校验，四带 33319 窗失配 0／落空 0，span 复算上界四带全等于 p5b70 钉的 `spanMax6/spanMax12`＝1/1。

③ **★每窗至多一次运动内核（四带成立）**：每窗内核入口数分布只有 0/1 两档（0:1599/4075/4051/8431，1:1623/2042/3800/7698），**15163 个含内核窗无一窗两次入口**；62 个 handler 组（键含链）里含内核尾的 18 组，主力组（`slot_decay_tail_81ca`／`slot_restart_tail_81f2`／`slot_timer_preset_825c`）上「窗数＝含内核窗数」恒等。

④ **★否证两条带 0 单带措辞**：(a)「每窗每族至多写一次」带 0 成立、四带不成立——>1 的窗 i43＝0/48/3/30、ang＝0/0/3/1、dist＝1/0/1/0，56 例全列 T3a，两类形态＝同窗先装载再改写（`slot_pre_state1_8164` 先 `ph$1816d 128→1` 再 `ph$184af 1→45`）与装载后立刻清零（带 0/带 2 同一帧 f3315 `slot_init_tail_b_83ad` 槽 0 `ph$083b9 0→4` 紧跟 `ph$083d9 4→0`，窗内内核吃到的 d＝0 ⇒ ★窗内装了 d ≠ 内核吃到 d，两个读数不能互代）；(b)「参数换人 100% 发生在窗外」被 **i43 同窗换人 78 例**（带 1/2/3）否证。换人三桶合计 1526＝p5b70 `consumedTot` 的 `|O` 合计（证人独立重放 pending 机制逐键相等），大头仍是同站相邻两窗各装一次（`ph$181bd→ph$181bd` 372 例）。

⑤ **★内核吃到的 d 从哪里来（本批核心读数）**：四带 15163 例来源分布 `self` 6291（41.5%）／`sameH` 8813（58.1%）／`otherH` 45／`outside` 14／`none` 0；**`d == 同槽最近一笔 dist 有效写的 post` 违例 0**（内核读它、不改它）；跨 handler 传值只有 59 例，窗外装载站只有 `ph$102b1`（11 例，喂 `pose7scale_b_8803`）与 `ph$1048d`（3 例，喂 `pose7_refresh2_88ff`）⇒ 跨 handler 传值在观测带内是罕见事件、不是常态通道；`sameH` 主体是 `slot_restart_tail_81f2` 的 6332 例（装一次后连续多窗复用同一 d）——与 P5b12 滑行「进状态时装一次、之后靠 handler 重入维持」同构，但本批只到「值存活到下一窗」这一层。

⑥ **装载语义三类＋角的装载者**：距离＝立即数/表配速（`ph$08201 lda $8240,Y`，619 窗装／6332 窗吃 sameH）、`lsr` 折半（`ph$081cd/$081ce`，`slot_decay_tail_81ca` 5517 窗全 self）、`lda #$0` 清零（`state15_init_8d91` 117 窗、`slot_stream_arm_8c86` 187 窗，两族窗内不调内核）；角度＝集中在 C12 预置族（`slot_pre_state0_8176`／`slot_pre_state1_8164`／`typepos_jsr_stub_8283`，装载站同为 `ph$181ba lda $81ec,Y`）且这些窗**不调运动内核** ⇒ 角度与距离由不同 handler 族在不同窗分别装载。另有 **18 组纯通过 handler**（不含内核尾且窗内完全不碰三族：`clear_visible_bits`／`rts_lander_82f4`／`target_gate_stub_8172` 等）只占窗数。

⑦ **证人与电池**：判据 A–I（流自洽／括号栈重放／归窗包含性（闭合后复查）／跨批计数恒等／pending 独立重放／内核 d 恒等＋来源五类／分组恒等／装载站多重集／钉档对账）四带 `FAILtags={}`、`FAIL= []`；★两通道（分析器 vs 证人）逐组比对违例 0，这条比对本身就是抓到证人首版算错的证人。电池 19 条变异 **BASE=1 CAUGHT=19 RED=0 BAD=0**（射程仅带 0，逐条 want＝got）。

⑧ **量具自纠第 34～42 条**（详见 `evidence/p5b71_handler_life.md` §10）：34 证人 `self` 腿写 `p["ws"] == w.get("ws")` 而自己的窗表没有 `ws` 键 ⇒ 右值恒 `None`、self 恒 0 全误判成 sameH，是两通道逐组比对第一次跑就抓到 35 组不符（⇒独立复算件之间必须做一次逐组比对，否则「证人全绿」掩盖证人自己算错）；35 依赖未来的检查不能写在流循环里（闭括号未到 `cf` 未知⇒检查被整体跳过，M18 首跑全绿＝没牙）；36 变异必须真的改变事实（改 `R.raw` 不改变最终类别⇒BAD，改被消费那笔的 `post` 才是真变异）；37 picker 要按发布窗过滤；38 stdout 末行带 `--json` 路径⇒两跑逐字节假红；39 闭合配对升级为 LIFO＋逐笔校验；40 中文表头串占位符不成对（两次 `TypeError` 同一类写法）；41 ★`runs.sh` 第④步比 `$RUN/pin`，而证人 `P71_PINOUT=1` 写进 `argv[1]`＝**输入**目录 ⇒ 只有两目录碰巧同名才绿；42 ★`runs.sh` 第②步残留 `for k,p in (("windows","windows","total"),...)` 三元组解包进两个变量，一进循环即 `ValueError`。41/42 的元教训＝**「三个件各自手动跑绿」≠「验收串跑跑过」**：本批五步串跑第一次执行即在②④抛出，修完才全绿；随后全量跑两遍（输出目录分别 `/tmp/p71_run` 与 `/tmp/p71_run2`）判定行逐行相同、三份归档与第二遍重跑输出 `cmp` 逐字节相同、`evidence/p5b71_*` 两遍之间 sha256 全等（第二遍只读）。

⑨ **交领域线**（子代理 Bacon，已送达）：可交＝一次执行窗至多一次运动内核（若领域模型按「一次状态动作＝一次运动求解」建模与本读数一致，但**不能反推什么时候会运动**）、距离参数是只被显式写覆盖不被内核消耗的普通状态量、距离装载三语义与角装载集中在预置族（可作 R-MOVE-2/3 取证分组依据，语义归属仍需逐站证明）、18 组纯通过 handler 不必在领域模型里留位置。不可交＝「handler 是原子的参数写入者＋运动消费者」（被 ④ 否证）、「参数换人 100% 在窗外」、「每窗每族至多写一次」、任何关于**谁决定这条路径被走到**的结论、把 `lda $81ec,Y` 直接解释成走路朝向表（表内容未取证）。

⑩ **本批不证明**：四带是四张特定录像带（`play1`/`long`/`advance_p1`/`bot9`），带 2 与带 0 在 `f<4000` 段同源 ⇒ 按半独立带记权重；「d＝最近写」是**取值**恒等，不解释为什么是这张表或这个立即数；不给 `slot_pre_state*` 预置族、`clear_visible_bits`、`rts_lander_82f4` 等任何组玩法语义；不证明派发条件（窗为什么被打开属 P5b9–P5b12 与后续调度线）；不证明 handler 之间不存在观测带外的传值通道（`otherH`＋`outside` 共 59 例＝**罕见**不是**无**）。并行线＝领域线最新 `f1edbed`（P5c28 HANDOFF，代码件 `7caa177`）、sabotage 最新 `8ba636f`（P77f，本批对 sabotage 区零改动零 stage）。

⑪ **入库件**（全部在 `implementations/js/games/doubledragon_js/workshop/**`）：`evidence/p5b71_{handler_life.py,witness.py,battery.py,runs.sh,handler_life.md,tables.md,witness_out.txt,battery_out.txt,checksums.txt,pin_band0.json,pin_band1.json,pin_band2.json,pin_band3.json}`；`b*.jsonl`／`b*.json` 不入库，由 `checksums.txt` 的 `input:` 行与四份钉档钉住。本段纯追加、零删除。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第五十九段（本批＝P5b72 距离参数（`$0316,x`）的**轨迹**＝一次装载 → 被运动内核吃几次 → 如何结束；纯取证零规则落地；基线 origin/main `6977956`（P5b71），输入＝P5b70 已钉事件流（sha256 钉在 `evidence/p5b72_checksums.txt` 的 `input:` 行），本批不重跑机器、事件流不入库、`implementations/rust/**` 零改动）：

① **只答一条问题**：一条距离参数从被写进 `$0316,x` 到被同槽下一笔距离写覆盖之前，被 `$9E38` 内核吃了几次、每次吃到的值是多少、这段轨迹由哪条写站开启、又以什么方式结束。口径：装载事件＝`V` 且 `fam=="dist"` 且非 RMW 回读，按事件全序 `s` 逐槽切段（第 *i* 段＝第 *i* 笔写含、到下一笔同槽写不含）；内核归属段＝同槽 `s` 之前最近一笔距离写；**切段与归属一律用全流**（含 `f<from` 预热段，否则发车段内核会被归到不存在的段上），发布窗只当分组维度。不答派发闸门、状态转换、玩法语义。

② **★恒等射程扩展（本批第一条正面成果）**：P5b71 的「内核吃的 d＝该槽最近一次距离写」只在 handler 窗内 15163 条上证过；本批把切段做到全流后，四带 **31659 条内核入口（其中窗外 16496 条）全部满足 `d == 该槽最近一笔距离族内写的 post`，窗内／窗外分开计数违例都是硬零**，且同一段内 `d` 取值唯一的段数违例 0。⇒ 领域侧的距离参数可以是普通状态量，不必再挂「窗」这个概念。

③ **★射程边界（本批最重要的负面发现）**：距离族是 7 字节（`$0316..$031C`＝槽 0..6），距离写手的槽域恰好也是 0..6；但**内核入口的索引域更宽**——四带都观测到槽 **7、12、56** 进内核（带 0/1/3 各 20 例、带 2 共 112 例），它们在流内**没有同槽族内写手**、全部落在无段区，`d` 读数来自越出 7 字节族的族外字节；带 2 有 **2 例读成 d=192**（f=11378 相邻两条）。所以「内核吃的距离一定来自 7 字节距离族」**只对槽 0..6 成立**，不能写成普适事实；第②条那条恒等的射程也明确限定为族内索引。

④ **一次装载被吃几次（真行程 vs 空转）**：真行程（装载值>0）主体是「同一个值被连吃很多次」——带 0 的 123 段真行程里 59 段吃 ≥6 次，最长一段（槽 0 `ph$08204` 装 4）连吃 **57 次**，带 3 最长一段连吃 **462 次**；空转段（装载值==0）同样可以连续几十次进内核（带 0 有 38 段 ≥11 次）。⇒ 一段行程＝同一个 `(θ,d)` 被连续求解 N 次，**若领域模型把「一次装载」当「一次位移」会把一段行程错拆成几十段**；同时「内核被调用」「装载非零」「坐标发生变化」是三个独立事件（与 P5b71「窗内装了 d ≠ 内核吃到 d」互补）。装载值形状与站点强相关：`ph$08204`（`lda $8240,Y` 表装载）只出 2/4，`ph$08e5a`/`ph$08812` 只出 3，`ph$0826e`（`tya`）只出 5，`lda #$0` 族段段空转。

⑤ **折半站（`ph$081ce`＝`lsr $0316,X`→`sta $0316,X`）只负责收尾**：`pre→post` 生效形态只有 `4→2`(带 3 共 8)/`2→1`(32/27/52/117)/`1→0`(28/24/42/106)，其余全是 `0→0` 空转（带 0 占 664/724＝91.7%）；值>0 的折半段只有 32/27/52/125 段，段内内核次数只在 **1～3** 之间；连续折半链最长 107/299/324/81 笔（绝大多数是 `0→0` 串）。⇒ 复核并收紧 P5b8/P5b70 措辞：**折半是行程尾部有限几步把距离抹平，不是行程期间的逐帧衰减**；行程期间的位移量由装载站一次定死。

⑥ **结束方式与站点骨架**：同站自环（含折半连续）662/951/1741/1528、换站 210/437/275/1144、带尾未覆盖四带都恰好 7＝有距离写手的槽数（硬恒等）。带 0 主要转移：`ph$081ce`→自己 652／→`ph$08204` 48；`ph$08204`→`ph$081ce` 32／→`ph$0826e` 10；`ph$08812`（装 3）→`ph$08774`（清零）4。⇒ 站点层面也呈现「装载站 →（自环若干次）→ 折半链或直接清零」的骨架，但**每站的触发条件仍未取证**，本批不给派发结论。

⑦ **量具与验收**：证人 `evidence/p5b72_witness.py` 刻意换算法（按槽排序＋`bisect` 二分 vs 分析器的线性指针），判据 A–I 四带 `FAILtags={}`、`FAIL= []`；**新立两通道逐字段对撞件 `evidence/p5b72_channel.py`**（绝对读数＋段直方图＋结束方式＋折半链长＋`pre→post` 矩阵＋每站六元组），四带 `CHANviol= 0`，且这条腿被纳入电池射程。电池 18 条 **BASE=1 CAUGHT=18 MISSED=0 BAD=0**：M17 是设计上应为全绿的恒等（空）变异探针，M18 用「只篡改分析器导出件、不改事件流」给 `X` 腿配了正反例。验收 `bash evidence/p5b72_runs.sh /tmp/p72_run /tmp/p70_run` 五步全绿（分析器两跑逐字节 SAME＋汇总 json SAME＋四带交叉核对 11 项全 True；证人两跑 SAME；四份钉档可重导出 `cmp` 全 SAME；两通道 0；电池如上）。

⑧ **量具自纠第 43～50 条**（详见 `evidence/p5b72_d_traj.md` §10）：43 证人首版按 `bySlot.items()` 铺平段表却按槽号算段偏移 ⇒ 跨槽串段、D 腿四带假红 1557/1595/2604/11761 例（改成 `segsBySlot[sl][j]` 二维索引）；44 钉档经 JSON 往返后 int 键变字符串键、元组变列表 ⇒ I 腿永久假红；45 分组表的行字典里没有站名键，用 `r["site"]` 判存在即 KeyError；46 两通道件缺省判四带而电池只跑带 0 ⇒ KeyError，且判据消息串 `K[%d]` 让 `FAILtags` 抽出变量名 ⇒ 标签串必须以判据字母开头、跨件参数走同一环境变量；47 ★电池的新腿必须先自证有牙——首版 `X` 腿因通道件崩掉而从未真判过，全靠 BASE 全绿检查暴露；48 ★恒等腿（Σ分组==段数、带尾段==槽数、`pre→post` 两算法相等）抓不到「两边同时变」的一致性变异，只红钉档 ⇒ M04/M05/M14 的 want 从顺手加字母改回实测集合并把理由写进用例名；49 ★不要拿恒等式当新事实——「同一段内 d 恒定」只是 `d==段装载值` 的推论，已写进口径提醒不上报为发现；50 归档件 `cp` 时漏掉批次前缀 `p5b`，直到校验和清单逐件 `assert exists` 才炸。

⑨ **交领域线**（子代理 Bacon，已送达）：可交＝`d==最近同槽族内写` 的射程已覆盖全部内核入口（含窗外，不必保留「窗」概念）、一段行程＝同一 `(θ,d)` 连续求解 N 次（N 常达数十）、折半只是收尾的有限几步（禁止建模成每帧乘 1/2）、空转段存在（内核入口不能当位移判据）。不可交＝「内核吃的距离一定来自 7 字节族」（槽 7/12/56 越界，见③）、「每帧/每 tick 装载一次」（实际装载稀疏、消费密集，且本批不给装载时机的正面规则）、任何站点的触发条件与行程开始的玩法语义（`lda $8240,Y` 表内容未取证）、「装载值就是每帧位移」（值的坐标含义属 R-MOVE-1 数值层）。

⑩ **本批不证明**：四带是四张特定录像带（带 2 与带 0 在 `f<4000` 段同源 ⇒ 按半独立带记权重）；「吃了几次」是事件计数，不证明这几次之间坐标真按 R-MOVE-1 递推（那属数值层）；不给任何写站的触发条件，站点转移只是相邻观测不是控制流；不证明族外索引 7/12/56 的语义、也不证明它们只在这三条带出现；路由索引 `$43..$49` 与角度 `$030F..$0315` 两族本批一律未做轨迹。并行线＝领域线最新 `f1edbed`（P5c28 HANDOFF＋代码件 `7caa177`）、sabotage 独立推进（本批对 sabotage 区零改动零 stage）。

⑪ **入库件**（全部在 `implementations/js/games/doubledragon_js/workshop/**`）：`evidence/p5b72_{d_traj.py,witness.py,channel.py,battery.py,runs.sh,d_traj.md,tables.md,witness_out.txt,battery_out.txt,checksums.txt,pin_band0.json,pin_band1.json,pin_band2.json,pin_band3.json}`；`b*.jsonl`／`b*.json` 不入库。本段纯追加、零删除。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第六十段（本批＝P5b73 角度参数（`$030F,x`）的**轨迹**＋★角度与距离是否成对更新；纯取证，零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表工具一字未动、sabotage 零改动零 stage；基线＝P5b72 远端 `bf5b22fa`＝上一段）

① **本批只答一条问题**＝内核每次入口那对 `(θ,d)` 里 θ 这一路的轨迹：一次 θ 装载被运动内核吃几次、以及★「一段 d 轨迹内 θ 是否恒定」（θ 与 d 是否成对更新）。口径与 P5b72 逐条对齐：θ 装载事件＝`V` 且 `fam=="ang"` 且非 RMW 回读；按事件全序 `s` 逐槽切段；内核入口＝`K` 且 `kind=="kernel"`；归属＝同槽 `s` 之前最近一笔该族有效写；一律用**全流**切段，发布窗只当分组维度。输入＝P5b70 已钉事件流（八件 sha256 钉在 `evidence/p5b73_checksums.txt` 的 `input:` 行），本批不重跑机器。★两批刻意把算法角色对调：P5b72 分析器＝线性指针／证人＝`bisect`，本批分析器＝`bisect`＋事后分组／证人＝线性单遍扫描＋途中增量累加，避免同一实现习惯把两批带进同一个坑。

② **θ 恒等射程与 P5b72 的 d 恒等完全对齐**＝`K.ang == 该槽最近一笔 ang 写 post` 在四带**窗内＋窗外全流违例硬零**（0＋0 × 4）；θ 写手槽域四带都＝槽 0..6；同一段 θ 内取值不唯一的段数四带全 0；θ 段数==θ 有效写笔数（685/627/1114/4974，其中含内核入口 627/502/1009/4937）。★θ 侧 prehistory（无段可归的内核入口）四带 20/20/112/20 笔，索引集合与 d 侧**完全同集**＝槽 7/12/56 ⇒ P5b72 §5「内核索引域比 7 字节族宽」在角度族同样成立，不是距离族特例。

③ ★★**θ 与 d 各自独立装载、各自独立演化**（本批核心新事实）＝每段 d 轨迹内出现的不同 θ 值数（只数有内核入口的 d 段）：真行程（`d>0`）段中「θ 会变的段数」带 0 `122 段／10 变（8.2%）`、带 1 `141／8（5.7%）`、带 2 `187／16（8.6%）`、带 3 `552／111（20.1%，最多一段 6 个不同 θ）`；全流另见带 3 `1:2354 2:115 3:47 4:16 5:3 6:3`。对称方向同样成立：每 θ 段内不同 d 值数带 0 `1:565 2:34 3:28`、带 3 `1:4511 2:320 3:105 4:1`。**⇒ 勘正 P5b72 §6 措辞**（也勘正我转达领域线的第②条）：一段行程＝同一个 **`d`** 被连续求解 N 次，**期间 θ 可被上游改写 1～5 次、方向随之改变**；「`d` 恒定」成立、「θ 恒定」不成立，两者不是一回事。θ 段数与 d 段数互不相等（685/627/1114/4974 vs 879/1395/2023/2679）⇒ 不存在共同装载时刻。真行程 d 段 122/141/187/552 与 P5b72「装载值>0 段数」123/141/188/552 之差＝装了非零距离但从未被内核吃到的段。

④ ★**θ 回跳**＝同一 d 段内出现 `A→B→A` 形态：带 0/1/2 全 0，**带 3（bot9）独有 6 段且全在真行程**。样本 `f2532 槽0 d4 θ 192,192,192,224,224,160,224,160,192,160,160,160,192,192`（回跳 3 次）、`f2698`（`32×4→96×9→32`）、`f2762`。⇒ 一次距离装载期间角度可回头，任何「行程内方向单调」的建模都不成立。带 3 θ 写 4974 笔 > 距离写 2679 笔，与前三带相反（九个对手，角度改写最频繁）。

⑤ **θ 装载比距离更稀疏、消费更密集**＝θ 段被内核吃几次：带 0 全流 `0:58 1:365 2:61 3:120 4:1 5:4 6-10:22 11+:54`、最长 108 次；带 1 最长 299；★带 2 最长 **976 次**（槽0 `ph$0b0b6` 装 θ=64 后自环不换站）；带 3 多条 88。1114 笔 θ 写要喂 7025 次内核入口。

⑥ **θ 装载站主体在动画／预置族**（与距离侧关键差别）＝带 0 摘要 `ph$181bd lda $81ec,Y`（C12 角表预置族，P5b71 已证不调内核）189 段均值 4.57、`ph$129b9 lda #$c0` 99、`ph$1309e lda #$40` 85、`ph$13256 lda #$c0` 80、`ph$1324a lda #$40` 66、`ph$0a01c lda $29` 46、`ph$0b0b6 tya $11a6` 19（均值 55.26、最长 88）；距离装载站主体在 `ph$081ce`/`ph$08204` 那条运动尾上。`lda #$40`/`lda #$c0` 两族把 θ 写成 64/192（低 6 位 0、bit6 不同 ⇒ 恰落 `$9E38` 象限边界）。每站触发条件仍未取证，「下一站」只是同槽相邻两笔写的序列，不是控制流结论。

⑦ **θ 读数形状（不做玩法结论）**＝内核入口 θ 读数带 0 `0:427 4:2 64:1344 80:4 128:33 160:2 176:32 192:1324 208:29 224:7`，带 3 另有 `32:480 96:285 160:1113 224:1156`；除值 4（四带各 2 笔）外全是 16 的倍数。`$9E38` 只用低 6 位查表、bit6 决定两系数是否交换（P5b3 静态取证）⇒ 只有低 6 位与 bit6 是进入数值层的输入，本批不外推玩法含义。内核入口的 `(θ,d)` 组合只有 21/22/26/35 个（相对 3204/4214/7025/17216 次入口）。

⑧ **量具与验收**：分析器 `p5b73_theta_traj.py`（`bisect`）两跑逐字节 SAME、与 p5b70 发表数交叉核对 13 项 × 四带全 True；证人 `p5b73_witness.py`（线性单遍）判据 A–I 四带 `FAILtags= []`、`FAIL= []`，★B 腿比 P5b72 多一条牙＝`ws` 必须指向真实存在且同槽的 `O`（M04 只红 B 不红 I 即证明）；两通道件 `p5b73_channel.py` 每带 34 项（16 绝对读数＋4 槽域＋`kOutReads`＋11 组直方图＋站点七元组＋最长段）四带 `CHANviol= 0`；变异电池 `p5b73_battery.py` 18 条 `BASE=1 CAUGHT=18 MISSED=0 BAD=0`（射程仅带 0）；验收 `bash evidence/p5b73_runs.sh <runDir> /tmp/p70_run` 五步全绿，并跑第二遍证明只读可复现（第二遍判定行与第一遍逐条相同、`p5b73_*` 入库件 sha256 两遍之间不变、三份产物与归档逐字节相同；唯一良性差异＝`pinout.txt` 首行回显导出目录路径＝P5b72 已记口径）。★**两通道件射程必须写清**：`X` 只比「两个实现之间是否一致」，不比「与真实机器是否一致」⇒ 流变异几乎都不红 `X`（两实现一起跟着流变，一致性变异只有钉档 `I` 能抓），`X` 只对「某一侧算错」或「某一侧导出件被单独改动」有牙。

⑨ **量具自纠第 51～57 条**（下批复用号 58）：51 分析器首版留死代码（`if False else` 残段）⇒ 证据工具不留死代码；52 `sum(len(v) for v in MD.values())` 把元组当写列表 ⇒ 「d 段数==写笔数」恒等于 2 假红；53 与 p5b70 发表数核对只取 `writes.byFamCls` 的 `dist|HIT_DEF` 单类 ⇒ 带 2 假红 3 笔（RMW 写半在 `dist|RMW_HIT`）⇒ 族计数改「全类求和」；54 `most_common(3)` 对并列计数按插入序返回 ⇒ 统一确定性 `top3`（计数降序＋值字符串升序）；55 ★证人把「有内核入口的 d 段所在槽」当「dist 写手槽域」⇒ E 腿四带假红，**是两通道件字段对撞当场抓出，人眼对表看不出来**；56 ★电池 `X` 腿首版 VACUOUS：`M13` 只改内存导出件，主循环 `save(aj,load(aj))` 把未改版本写回 ⇒ 篡改被覆盖、`X` 从无牙，改成用例自己落盘；57 电池解析 `CHANviol=` 用 `split(mk,1)[1].strip()` 会把明细行吃进 `int()` ⇒ 崩，改取标记后首行并把 `CHANviol= N` 约定为末行。

⑩ **本批不证明／开放项**：四带是四张特定录像带（带 2 与带 0 在 `f<4000` 段同源 ⇒ 半独立权重）；不证 θ 写站触发条件；不证 θ 与 d 的因果（只证独立演化，不证谁驱动谁）；不证 `lda $81ec,Y` 角表内容与 θ 值的玩法含义；不证槽 7/12/56 越界索引宿主；不证四带之外是否还有 θ 回跳形态；「θ 段内 d 会变」的机制归属（折半还是重新装载）属 P5b72 的 d 生命周期。路由索引 `$43..$49` 的轨迹、族外索引 7/12/56 的宿主归属、θ 改写站归属列为下批候选。并行线＝领域线最新 `f1edbed`（P5c28）、sabotage 最新入库 `16e7b4b`（P77g，它自行走通入库路径；我转达的入库规程 v7 仍在它输入队列里，未替它改动 sabotage 区任何文件）。

⑪ **交领域线口径**：可交＝(a) θ 与 d 各自独立装载、独立演化，不存在「一次装载给出一个 `(θ,d)` 对」的事件，两个参数要各有状态量与各自写手；(b) 一段行程＝同一个 `d` 连续求解 N 次、期间 θ 可改 1～5 次（带 3 真行程 20.1% 会改）；(c) θ 可回跳 `A→B→A` ⇒ 不得假设行程内方向单调；(d) θ 恒等窗内外同成立 ⇒ θ 也是「普通状态量＋最近写覆盖」，不需要「窗」；(e) 越界索引 7/12/56 在 θ 族同样存在 ⇒ 「角度必来自 `$030F..$0315`」只对槽 0..6 成立。不可交＝θ 装载时机正面规则、θ 值→方向的玩法映射、θ 与 d 的因果、任何站点触发条件。**★若 MotionTable 已按「行程内 `(θ,d)` 恒定」实现，需改成 θ 可在途中更新**（此勘正已单独发领域线）。

⑫ **入库件**（全部在 `implementations/js/games/doubledragon_js/workshop/**`）：`evidence/p5b73_{theta_traj.py,witness.py,channel.py,battery.py,runs.sh,theta_traj.md,tables.md,witness_out.txt,battery_out.txt,checksums.txt,pin_band0.json,pin_band1.json,pin_band2.json,pin_band3.json}`（13 件，sha256 全钉在 `p5b73_checksums.txt`，该文件不自钉）＋本段 HANDOFF＝15 路径；`b*.jsonl`／`b*.json` 不入库。本段纯追加、零删除。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线；先证明规则，再让 Rust 拥有规则。

## 第六十一段（本批＝领域线 P5c29 把 P5b71/P5b72 交的「内核吃到的 d＝该槽最近一笔距离写的 post」做成 Rust 侧每次都会跑的**写入通道侧值身份证人**＝五层证人的第 4 层；代码件＝`src/trace.rs`（`we` 通道读者 `read_load_writes`，+94/0）＋`src/golden_audit.rs` 追加读取对账层与登记表 D-1..D-7（+793/−5，−5 全是本批 ④ 那条注释勘正行、零行为改动）＋`tests/param_lifecycle.rs` 文档同步（+10/−5，**断言一字未动**）＋新建 `tests/distance_channel_state.rs`（26 条）＋`specs/gamediff/README.md` 纯追加 105/0（2772→2877 行，追加前先证 `git show origin/main` 版与本地逐字节相同），远端代码件 `504f3dc`（基线 origin/main `afa7b66`（P5b73），逐文件 blob SAME，ls-remote 复述同值）；零规则扩展＝不命名 `R-*`（`R-MOVE-2/3` 仍不命名）、不接 `Game::tick()`、不建模扫描器／间接跳转表、**一个既有断言值与阈值都没动**、`R-MOVE-1`／`R-PARAM-1` 一字未改、golden／tapes／采集器／契约字段／idiom 一字未动）：

① **只答一条问题**＝一次内核调用带进来的 d，是不是该槽最近一笔距离族写事件留下的那个字节。此前这条只有 JS 侧一个证人（P5b71 窗内对账），本批在 Rust 里独立复算：吃 `tapes/trace_play1_v6.jsonl` 的 `mev`（K 事件自带 θ/d）与 `we`（`W<槽>:ph$<写手>:<pre>><post>@n`）两条原始通道，**按全局 `@n` 序号线逐槽推进**，不借帧桶、不借帧末快照、不 import JS 配对中间结论。

② **五层证人分工写进契约**（第 4 层＝本批）：1 数值律 `src/motion.rs`＋`tests/model_vs_trace.rs`（R-MOVE-1，给定 θ/d 才谈数值）｜2 配对关系存在＝JS 侧 `tools/motion_verify.js`｜3 参数身份·快照侧＝`tests/param_identity.rs`（P5c20，θ/d 与同帧 v3 快照逐字节相等）｜4 **参数身份·写入通道侧＝本批**（d 与同槽最近一笔 `we` 写 post 相等，全程不经快照）｜5 装载一次性＝`src/param.rs`＋`tests/param_lifecycle.rs`（R-PARAM-1）。第 3、4 层是同一命题的两种仪器、不可互换：窗内 869 次写只压成 166 次帧末可见改变（P5b53 §3），关于写的断言不能在帧末值上验，反之亦然。

③ **读数（带 0＝`tape_play1`，本 crate 现算）**：K 事件整盘 1623／窗内（`@n≥158` ⇒ f≥3227）1620；`we` 写 879/19 站／窗内 869/18 站；**untraced 0、mismatch 0**；读—读间隙（其间无挂钩写）808，其中 d 保持 **808/808**、同段 θ 动过 **14** 次（θ 无写通道 ⇒ 这条对照是 `held` 不是「磁带冻住」同义反复的唯一证人）；撑起内核读的写手 **7 站**＝`ph$081ce` 724／`ph$08204` 612／`ph$0826e` 113／`ph$08e5a` 64／`ph$08812` 48／`ph$087ce` 42／`ph$083db` 20（窗内只 `ph$081ce` 变 721）；**一笔写撑多次读**＝表装载站写 69 次撑起 612 次读（＝P5b71 §4 same-handler 58.1% 的本 crate 形状），18 个写站里 11 个从未成为任何内核读到的值；帧桶容器计数 882 桶／同槽最大重复 1／多槽桶 581；`writes_inside_kernel_span==0`（内核读而不改的写手侧样子）；`ph$1fd7b` 全带只 7 笔、全 f4、全 `ff→00` 覆盖七槽＝L-10 开机填充从写入侧的样子，故它 0 次成为内核读到的值。

④ **一条勘正（我此前的引用身份错标）**：`PARAM_LOAD_SITES_BAND0` 那七站**全是 `sta $4a,X`＝臂字节**（P5b51 的 `siteS`/`siteChg`），**不是**距离参数 `$0316,x`。注释与交叉引用已改（帧末转换处改写成「同形状、不同字节」），`tests/param_lifecycle.rs::a_frame_end_reader_cannot_count_loads` 的**文档**同步重写、**断言一字未动**。教训＝同一「帧末值差」形状套在两个字节上会得到两组同名数字，引用名册必须带字节名。

⑤ **自查出的一个真缺陷并修掉（本批最有价值的一条）**：`kernel_distance_reads` 首版按 `EntityTable::COUNT`（7）开定长数组按 `slot` 直索引——带 0 golden 上 K 只落 {0,2,3} 所以测试全绿，但 P5b72 的射程边界是「内核入口索引域比 7 字节距离族宽：**带 0 自己就有 20 笔**槽 7/12/56 的内核调用（带 1/3 各 20、带 2 共 112，合计 172，带 2 有 2 例 d=192）」，我看不见那 20 笔**只因为 v6 的 `mev` 从 f3225 起录、预热段不在 tape 里**。⇒ 定长索引在这种 golden 进 `tapes/` 那天会 index-out-of-bounds panic，更坏是把宽槽折进模型槽凭空造归属。修法＝槽 ≥7 的调用记进 `KernelReadReport::out_of_model`、其写记进 `out_of_model_writes`，两者都不进 untraced/mismatch/gap/census，`traced()` 把它们排除在外（否则「已解释」数虚高），聚合器多一类 `KernelOutsideModel`（越界必须吵、不许静默）。顺带修掉一个次序缺陷：**写游标排空必须先于槽域守卫**（写发生在序号线它自己的位置上，与这次调用能否归属无关）——夹具 `a_kernel_past_the_roster_is_reported_not_folded` 正是先抓到这条才改的。

⑥ **登记表 `DIST_READ_ROWS` D-1..D-7**：只有 D-1 `Modelled`（承载者 `motion::Move`＝距离作为入参携带、无人回读），其余六条 `Unmodelled` 各带出口：D-2 内核不改它（负向关于站表，模型里没有格子可留）、D-3 一笔写撑多次读（复用率无模型对应物，出口＝需求 A-6）、D-4 窗不是原子写者兼消费者（4 带 56 例同窗同族重写、f3315 装 4 紧跟清 0）、D-5 一窗至多一次内核（本 crate 只有更弱的桶计数，二者互不推出；出口＝有人推翻「不建扫描器」裁决）、D-6 写手名册闭合（普查不是行为）、D-7 **射程只对槽 0..6**（golden 记录范围内带 0 只落 {0,2,3}；带 0 全流仍有 20 笔越界，引用 P5b72）。`Modelled` 行指向的符号被删 ⇒ 登记表变红（M7 抓）。新增 `WRITE_CLAIMS` W-11/W-12/W-13 全部 `carries_rule:false`，由 `tests/attribution_audit.rs`「只有 W-1、W-2 承重」钉住（W-12 的 cites 里明写它 **refutes** 窗原子性读法）。

⑦ **变异电池 14 条：BASE 静默 fails=[]（空变异自检）＋CAUGHT 13／MISSED 0／设计性静默 1**（M0＝`src/motion.rs` 插一段同时含禁形 `[u8; crate::EntityTable::COUNT]` 与方法名 `distance_of` 的**散文**，必须静默——判据先剥注释再剥字面量，它哪天变红才是事故＝永久空变异自检）。逐条抓它的腿：M1 读「写前」而非「写后」→8 条；M2 写标志不闭合→3；M3 比 θ 不比 d→4；M4 内核跨度判据取反→2；M5 扫描不剥注释→1（`prose_about_a_cell_keeps_the_shape_leg_silent`）；M6 真加一个 `[u8; crate::EntityTable::COUNT]` 槽格→1（只红形状腿）；M7 D-1 指向不存在符号→1；M8 **掏空 gap 类→只红 `a_distance_that_moved_over_a_gap_is_reported`**（接线证人：删了它就只红它）；M9 W-11 开始承重→2（本批新断言＋跨档腿）；M10 跳过等值写→6；M11 桶计数不记帧→2；M12 **删掉槽域守卫→只红槽外夹具**（那条腿在守卫缺失时真 panic）；M13 越界写不计数→只红同一夹具。电池结束 `final restore` 五件全 True、sha 逐字回原。**量具事故一条（本批最该记的）**＝首两版电池 `restore()` 用 `os.utime(dst, base 旧 mtime)` 还原文件＝**mtime 往回走**，而 cargo 按 mtime 判新鲜度 ⇒ 还原后的树在它眼里没变过，下一轮判定拿的是**上一条变异的旧二进制**。症状＝全套件跑绿后单独重跑，槽外夹具反红在 `out_of_model_writes==0`（正是末条变异 M13 的语义），`touch` 源文件强制重编后同一份字节 26 条全绿 ⇒ **红的是二进制不是源码**。修法＝还原时 mtime 取当前时间＋每条变异硬断言「本轮确实重编」（输出必须含 `Compiling double-dragon-ii`，否则该条作废）；**第四轮（跑在最终提交字节 `golden_audit.rs 56822062…` 上）才是本批验收记录**，前三轮归因作废（第三轮已在修好的量具上跑、结论与第四轮相同，保留备查）（三条不同红名单说明多数变异确实重编，但「多数」不是证人）。同族教训＝取证线 P5b62「手工分步产的钉档不算交付件／交付日志必须在只含已入库文件＋本次产物的目录里跑出来」＝同一失效模式：**判定所用产物必须是本次运行真产出的**。

⑧ **P5b71/P5b72 取舍写进契约**：已接＝d==最近一笔写（D-1）＋内核读而不改的形状＋越界必须吵；登记为开口未建模＝一段行程＝**同一个 d 被连续求解 N 次**（带 0 123 段里 59 段 N≥6、最长 57，带 3 最长 462 ⇒「一次装载＝一次位移」会错拆成几十段，但装载时机的正面规则取证侧还没给，本批**没有**据此改 step 生命周期）；**★【P5b73 勘正】已同步**＝取证线此前那句「同一 (θ,d) 恒定」里 θ 那一半被其自己四带实测否证（真行程 d 段里 θ 会变的段数 8.2%/5.7%/8.6%/**20.1%**，θ 且可回跳 `A→B→A`，带 3 独有 6 段，样本 f2532 槽 0）⇒ 契约里写的是「**d 在行程内恒定、θ 是可在途中改写 1~5 次的状态量、方向不保证单调**」，θ 与 d **各自独立装载**（θ 段 685/627/1114/4974 vs d 段 879/1395/2023/2679），故若将来落 step 生命周期，θ **不得**与 d 共用一次装载事件；本 crate 无 ang 写通道 ⇒ θ 侧恒等在本层不可复算、只引用；θ 侧越界索引与距离侧**完全同集**（预热段 20/20/112/20）⇒ 本批那条槽域守卫按**槽**而非按**族**设防是对的、折半是 4→2→1→0 收尾不是每帧 ×1/2（0→0 占 91.7% 带 0）、空转段存在（内核入口不能当位移判据，本 crate refused/zero-entry 口径与此一致）；拒绝移植＝窗原子性、换人 100% 在窗外、派发闸门／状态转换／x=63 因果／玩法语义、`lda $81ec,Y` 表内容解释、「d 一定来自 7 字节族」（已被 P5b72 否证，正是守卫的依据）。

⑨ **本批不证明**：不证明 golden 本身正确（只读它，身份仍由 P5c16 manifest 证人管）；不证明写手名册完整（C7 链式恒等是取证线读数，故每个「0 例外」都是「挂钩事件之中、golden 记录范围之内 0 例外」）；不证明某笔写为何发生、下一次装载何时来、装载值的玩法含义；不证明 θ 与 d 成对更新（P5b73 才回答，本批不预判配对单位）；不证明槽 7/12/56 上任何事（守卫只是射程声明）；**不证明「与真实机器一致」**（本层与取证线两通道件同层＝只在两个实现之间作证；数值律充分性证据是 65,536 全域 grid，事件对拍只证明观察密度＝内核入口 (θ,d) 组合四带 21/22/26/35 个）；不证明 bands 1/2/3（`tapes/` 里只有带 0 有 golden）；不证明 `$0446..$044c` 准入位／`$35` bit7／`$E0` bit4 与这里任何一条可互替；「bit4 控制快慢道翻转」与「bit4 手柄来源」继续不合并。

⑩ **门禁**＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **24 套件 408 passed／0 failed／1 ignored**（新套件 `distance_channel_state` 26 条；其余 23 套件与 P5c28 **逐套件条数相同**＝零规则扩展的形状检查）；`cargo fmt -p double-dragon-ii -- --check` 净；`cargo clippy -p double-dragon-ii --offline --all-targets` warning **0**。

⑪ **并行线**＝取证线最新 `afa7b66`（P5b73 角度参数轨迹＋对 P5b72「(θ,d) 恒定」措辞的就地勘正）、sabotage 独立推进（本批对 sabotage 区零改动零 stage）。纪律不变：`R-MOVE-2/3` 不命名、`Game::tick()` 不连、四带是四张特定录像带（带 2 与带 0 在 `f<4000` 段同源 ⇒ 半独立带记权重）。等指派，不自行开新规则或新通道。
## 第六十二段（本批＝P5b74 路由索引（`$43..$49`）的轨迹＝一次装载 → 被扫描环读几次 → 被 handler 入口吃几次 ＋ ★bit7 与索引低 7 位是否成对更新 ＋ ★路由的函数性；纯取证，零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表工具一字未动、本批对 sabotage 区零写入零 stage（`git diff --cached` 命中 0）；基线＝origin/main `c008969`（HANDOFF 第六十一段＝领域线 P5c29 `504f3dc`/`ea8ddde`，取证线上一次＝P5b73 `afa7b66`）；输入＝P5b70 已钉事件流（八件 sha256 钉在 `evidence/p5b74_checksums.txt` 的 `input:` 行，与 P5b71/72/73 钉的完全相同、逐笔核对通过），本批不重跑机器、事件流不入库）

① **只答一条问题**＝路由索引这一族的轨迹：一次装载被扫描环读几次、被 handler 入口吃几次；装载不变期间「索引低 7 位」与「bit7」是否一起变；路由目标是否由（扫描链, 索引低 7 位）唯一决定。口径与 P5b72/73 逐条对齐（装载＝`V`∧`fam=="i43"`∧非 `rmwRead`／路由读＝`R.raw`／handler 入口＝`O.idx`/`handler`/`tgt`/`chain`／按事件全序 `s` 逐槽切段、归属＝同槽 `s` 之前最近一笔该族有效写、**一律全流切段**、发布窗只当分组）。三批轮换算法角色第三次＝**本批分析器＝线性单遍＋增量累加、证人＝`bisect`**（P5b73 相反），避免同一实现习惯把相邻两批带进同一个坑。

② **恒等双腿四带硬零**＝★`O.idx == 该槽最近一笔 i43 写 post & 0x7F` 违例 0/0/0/0（不掩码违例 2985/5637/6499/14852 **全部**由 bit7 造成）＋★`R.raw & 0x7F` 同值违例 0/0/0/0＋`O.idx` 里 bit7 置位 0 次＋`R.raw` bit7 置位 91.4%/90.1%/82.2%/90.7% ⇒ 路由层没有「装载之后被谁改掉」的缝隙，且 bit7 在 handler 入口那一步精确消失。绝对读数：i43 有效写＝段数 494/1030/738/2559、`R` 3267/6255/7906/16376、`O` 3222/6117/7851/16129、`R−O` 45/138/55/247；写手槽域四带都＝槽 0..6、`O`/`R` 槽域 ⊆ 0..5、**prehistory 恒 0**。

③ **★路由＝`(扫描链, 索引低 7 位) → (handler, 入口地址)` 的查表函数**：各带键 34/38/47/48、**一对多 0**；本批新增 U6 跨带并集＝**62 键、跨带一对多 0**、四带共有 31（两两共有 31/34/31/32/38/33）、handler 名并集 49；这条跨带主张分析器算一遍、两通道件再从**钉档逐带键表独立重算**并逐字段对撞（`cross` 组 5 项，`CHANviol= 0`）。反向多对一是**方向相反的另一件事**、不得与函数性混为一谈：`rts_lander_82f4`←`C12:20..27`（带 2/3 再多一个 `28`）、`target_gate_stub_8172`←`C12:47/59/78/80/81/88` ⇒ **索引低 7 位不是 handler 的编号**。带 0 表形状：`C6:0→slot_decay_tail_81ca`（O 724）/`C6:1→slot_restart_tail_81f2`（612）/`C12:0→slot_pre_state1_8164`（169）/`C12:1→slot_pre_state0_8176`（122）。

④ **★bit7 与索引低 7 位各自独立演化（不成对更新）**：同槽相邻两笔写的 2×2 四带为 `bit7变_idx7变` 225/470/328/1182、**`bit7变_idx7同` 247/486/370/1289**、**`bit7同_idx7变` 8/58/20/73**、`bit7同_idx7同` 7/9/13/8 ⇒「只翻 bit7、不换索引」比「只换索引、不动 bit7」常见一个量级（带 0 是 247 vs 8）；装载值取 41/47/60/57 种而 `O.idx` 只取 20/23/31/29 种，差出来的正是 bit7 ⇒ **一字节两信息**，任何把 `$43,x` 当单一枚举值建模的写法都被这张表否证。bit7 的控制语义本批不答。

⑤ **消费形状与两链共读**：一段被 `O` 吃 1 次是主流（带 0 `1:273`），长尾到单段 307 次（带 3 槽 0 `ph$0a02a` post=129）；★「段内不同 handler 数」分布与「段内不同 `(链,idx7)` 键数」分布**逐带恒等**（`1:379 2:73`／`1:763 2:169`／`1:574 2:85`／`1:1974 2:402` 两列完全相同）⇒ **一段出现两个 handler 的唯一成因是两条扫描链各读一次**，同一个索引值在 C6 与 C12 上是两个完全不同的例程 ⇒ 领域模型必须是二维键、不能是一维索引→handler；「只被扫描环读、没被路由」的段四带恒空；`R` 与 `O` 的分桶**只差两格**（`1` 格少 Δ、`2` 格多 Δ，Δ 恰为该带 `R−O`）⇒ 缺口全部落在**本来已被路由过一次**的段上，且各链读数显示缺口 **100% 在 C12**（C6 四带 `R==O`：2479/4099/6296/11641 两侧相等）。

⑥ **装载站与 bit7 归属**：只有 `ph$0a02a`（`slot_reset_deactivate_a026`）与 `ph$081d7`（`slot_decay_tail_81ca`）两站「装载一次、被反复吃很多次」（段 154/262/230/770 与 78/175/114/405，均值 13.63/12.82/17.04/15.9 与 10.45/9.28/21.87/4.08，最多 114/118/230/307 与 106/597/387/80），且**这两站的段 100% 带 bit7**；其余站（`ph$1322d`/`ph$09fb3`/`ph$13139`/`ph$13217`/`ph$12a00`/`ph$1816d`/…）都是「写一个值、下一站立刻改写」的一跳站（均值≈1.0、最多 1）且 **bit7 恒 0**；两站之间转移成对出现（带 0：`ph$0a02a`→`ph$1322d` 28 次、`ph$081d7`→`ph$13139` 16 次）。装载→首次同槽 `O` 帧间隔读数：带 0 `1:229 2:146 3:38 11-50:3 51+:1 0:35`。**为什么这两站置 bit7、装载站的触发条件是什么：都没取证。**

⑦ **★事件流形态读数（为归属口径作保）**：同 tick 组 3221/6116/7851/16128 组**四带 100% 都是「`X` ＋ 紧随其后的另一事件」**，无伴 `X` 只出现在流尾（1/1/0/1 笔）⇒ `W/R/O` 子集内没有任何同 tick 事件 ⇒ 本批全部段归属所依赖的「同槽 `s` 之前最近一笔」全序规则无歧义（证人 A 腿把它当守卫而非读数）。这条不作为游戏行为结论。

⑧ **与 P5b72/73 互校**：三族写手槽域一致（0..6），但**越界索引 7/12/56 只出现在内核侧索引**（dist/ang 的 prehistory）上，**路由索引族 prehistory 恒 0** ⇒ 此前把「索引 7/12/56」当通用越界现象是不准的，它属于内核索引。`R−O` 逐带恰等 p5b70 发表数 `wstat.earlyBpl`＝**恒等式不当新事实**（只到计数相等，机制未取证）；`K` 与 `O` 不是同层计数（带 3 `K` 17216 > `O` 16129），两数只在各自口径内用、不做除法。

⑨ **量具自纠第 58～67 条**（十条，全文见 `evidence/p5b74_route_traj.md` §10）＝58 证人 A 腿首版假设 `s` 严格升序⇒四带全红（实测非降序）／59 `siteRows` 把槽号当段键解包⇒逐站 `O` 计数全 0（**两通道件当场抓出**，第三次实战抓到东西）／60 「`s` 非降序」写在 `sorted(E)` 上＝恒真无牙⇒必须查文件序／61 电池拿退出码判钉档腿⇒大量假 BAD（证人 PINOUT 模式同样非零退出）／62 VACUOUS 必须逐文件 sha256 快照（只看 jsonl/json 会漏「只改 `agg.json`」的 M14）／63 `E.remove(pick(...))` 类型误用（`pick` 返回下标）⇒一律 `E.pop`／64 `rich_write` 首版选中的装载恰是某笔 `X` 的同 tick 伴笔⇒删掉后 A 腿先红、主线看不见⇒选站加「同 tick 组不含 `X`」＋「前一笔低 7 位不同」两条／65 解析证人 `FAIL=` 用 `repr`+`replace` 引号⇒中文括号混排解出半截串直接崩⇒改 `ast.literal_eval`／66 变异 M08 首版把 `X` 的 `s` 减 1 但前一笔恰为 `s-1`⇒**变异自己没牙**（实测 MISSED）⇒改成写成「前一笔 `s` 减一」／67 `runs.sh` 第①步在 `checksums.txt` 缺失时只打一行 grep 报错就**静默通过**⇒加「钉档文件必须存在＋`input:` 恰好 8 行」两道守卫。

⑩ **交付与验证体系**：`bash evidence/p5b74_runs.sh` 五步全绿且**只读可复现**（两次全量验收跑 `/tmp/p74_run2` vs `/tmp/p74_run3` 九个产物逐字节相同，唯一差异＝`pinout.txt` 首行目录回显）＝分析器 11 项 p5b70 发表数交叉核对**四带全 True**、证人 9 腿（A–I）`FAILtags= []`/`FAIL= []`、两通道 161 项（带内 39×4＋跨带 5）`CHANviol= 0`、四份钉档重导出与入库件逐字节 SAME、电池 21 条＝`BASE 1／CAUGHT 19／THROW 2／MISSED 0／BAD 0／VACUOUS 0`（M09 归属歧义、M20 坏 JSON 必须启动即抛）。**电池读法三条要写进文档**：`I`（钉档）是**弱判据**（19 条里 14 条带 `I`，独有牙只在 M18＝改装载站点名，A–H/P 都没 judges 站点名；M19 是 `I` 的反向对照＝只改发表数不红）、`X` 的独有牙在 M14（单独改分析器导出件一个读数）、★**两通道定义分叉**＝分析器数「段内出现过的 handler 名」、证人是「该段所有 `(链,idx)` 键经键表展开」，函数性成立时重合、被破坏时分叉（M12/M13 的 `X` 由此而来）⇒**基线带上 `X` 与 H 腿共享同一个前提（函数性），不是两条互相独立的证据**。两通道射程沿用 P5b73 §11：只证两个实现一致，**不证与真实机器一致**。

⑪ **★拒用规则登记（反例，不得当判据、不得写进结论）**：「handler 名尾 4 位十六进制 == `tgt`」不成立——四带键表 167 行里 **10 行违例**（`target_gate_stub_8172` 实际入口 `$8175`；`clear_visible_bits` 根本没有地址后缀而 `tgt=$9dbb`）⇒ 名字尾址只能当人读提示，不能当身份。

⑫ **交领域线可交**＝路由是**二维键 `(扫描链, 索引低 7 位)` 的查表函数**（四带并集 62 键、跨带一对多 0，可当静态派发表）；bit7 与索引低 7 位正交且「只翻 bit7」比「只换索引」常见一个量级（247 vs 8）⇒ 一维枚举模型不成立；一次装载可被两条链各读一次⇒不能用一维索引→handler；路由索引族写手槽域只有 0..6。**不可交（领域线不得引用本批）**＝bit7 控制语义、装载站触发条件、`R−O` 缺口（45/138/55/247）机制、handler 内部行为与玩法语义、名字尾址规则（已否证）。`Game::tick()` 仍不连接、`R-MOVE-2`/`R-MOVE-3` 仍不命名。

⑬ **下批 P5b75 候选（按优先级）**＝① `R−O` 缺口的 C12 早退路径归属；② `$43,x` 两站装载（`ph$0a02a`/`ph$081d7`）的触发条件与 bit7 语义；③ 内核侧越界索引 7/12/56 的宿主归属；④ 四带之外的键空间覆盖。

⑭ **并行线**＝领域线最新 `504f3dc`/`ea8ddde`（P5c29 写入通道侧值身份证人＝五层证人第 4 层）、sabotage 独立推进到 `c008969`（P77i，它自己走通入库路径；本批对 sabotage 区零写入、零 stage）。纪律不变：先证明规则再让 Rust 拥有规则、恒等式不当新事实、四带是四张特定录像带（带 2 的 `f<4000` 段与带 0 同源 ⇒ 半独立带记权重）、判据必须先自证有牙。本段纯追加、零删除。

## 第六十三段（本批＝P5b75 C12 路由缺口的归属＝`$43,x` 的 **bit7 门**＝静态两条早退支路＋三层计数互证＋★事件级逐笔预测器违例 0＋★对 P5b74 §4 的定义域勘正；纯取证，零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表工具一字未动、本批对 sabotage 区零写入零 stage（`git diff --cached` 命中 0）；基线＝origin/main `9ad3451`（P5b74，HANDOFF 第六十二段；期间 sabotage 自提 `7c686d5`＝P77j，与 dd2 写集无交集）；输入＝P5b70 已钉事件流（八件 sha256 钉在 `evidence/p5b75_checksums.txt` 的 `input:` 行，与 P5b71～P5b74 钉的完全相同、逐笔核对通过），本批不重跑机器、事件流不入库）

① **只答一条问题**＝P5b74 留下的 `R−O` 缺口（四带 45/138/55/247，100% 落在 C12）由什么决定；两条扫描链对 `$43,x` 的 bit7 是不是不同处理。口径：`R`＝扫描环读 `$43,x` **原值**（C6 挂 `ph$080b0`／C12 挂 `ph$18084`，字段 `raw` 含 bit7）；`O`＝handler 入口（字段 `idx` 已被程序自己的 `and #$7f` 掩掉 bit7）；配对＝**同链 R/O 子序列**上的正向配对，只有四种形状（`R→O` 路由／`R→R` 缺口／孤儿 O／流尾 R）。算法角色第四次轮换＝**分析器正向配对（完全不看写侧）／证人反向配对＋`bisect` 写段归属**（四批四种轮换：P5b72 线性↔bisect、P5b73 bisect↔线性、P5b74 线性单遍↔bisect、本批正向↔反向配对）。不答＝bit7 由谁写入、装载站触发条件、`$03c1,x` 的动态消费、handler 内部行为、玩法语义。

② **G0 配对形状四带干净**＝C12 扫描读 788/2156/1610/4735、路由 `R→O` **743/2018/1555/4488**、缺口 **45/138/55/247**、★孤儿 O 恒 0、★流尾 R 恒 0、配对两侧槽号不符恒 0、配对之间夹同链事件恒 0 ⇒ C12 的 R/O 子序列严格是「读→（可能）入口」的交替，缺口不是解析噪声；C6 四带 `R==O`（2479/4099/6296/11641）缺口 0。两链相加 `R` 合计 3267/6255/7906/16376、`O` 合计 3222/6117/7851/16129 **与 P5b74 §① 发表的绝对读数逐字相同**（同一份流、同挂钩、两批独立实现互相咬合）。

③ **静态控制流（新量具腿＝`node tools/dis_span.js 0x1807d-0x180a4 0x080a0-0x080d0`，归档 `evidence/p5b75_disasm.txt`，两跑逐字节 SAME＋与入库档 SAME）**＝C12 路由函数体 `ph$18081 jsr $86df` → `ph$18084 lda $43,X` → ★`ph$18086 bpl ph$180a3`（**bit7=0 ⇒ 直接跳到 rts＝不路由**）→ `ph$18088 and #$7f`（★这就是 `O.idx` 从不带 bit7 的机器级原因，不是采集器掩的）→ `ph$1808a cmp #$7f` → `ph$1808c beq ph$180a3`（第二条早退支路）→ `asl a`/`tay`/`lda $80a4,Y`+`$80a5,Y`→`$29:$2A` → `lda #$80/pha/lda #$a2/pha` → `ph$180a0 jmpi ($0029)` → `ph$180a3 rts`。

④ **★三层计数互证（四带逐项全等）＋事件级逐笔预测**＝路由层 `R−O` 45/138/55/247 ＝ 分支层 `wstat.bpl12Taken`（`$18086 bpl` 跳转次数）＝ `wstat.earlyBpl` ＝ 值层「C12 扫描读里 bit7=0 的笔数」；路由数＝`wstat.close12ok`＝`meta.windows.c12`。分析器 `crosscheck()` **16 项 × 4 带全 True**（发表数锚与配对算法无关）。★比计数更强的一条＝**事件级预测器**：逐笔预测「bit7=1 ⇔ 该笔配到一个入口」，四带违例 **0/0/0/0**（样本 9289 笔）——计数相等允许两批不同的笔互换，逐笔预测不允许。第二条早退支路 `beq`（bit7=1 且 idx7==0x7F）四带出现 **0** 笔＝`wstat.beq12Taken`/`earlyBeq`，**没有正反样本 ⇒ 本批对这条支路不作任何断言**。

⑤ **★对 P5b74 §4 的定义域勘正**＝同一低 7 位既以 bit7=0 出现（不路由）又以 bit7=1 出现（路由）的个数＝**4/4/5/5**（`[0,18,24,25]`／`[0,18,24,25]`／`[0,18,24,25,88]`／`[0,18,24,25,87]`），只以 bit7=1 出现 10/11/11/14 个，只以 bit7=0 出现 **0** 个 ⇒ P5b74 那张「`(扫描链,idx7) → (handler,入口)` 查表函数（四带并集 62 键、跨带一对多 0）」在 **C12 侧定义域只有 bit7=1 的输入**；表项本身不用改（只由实际路由过的事件导出），但**措辞必须收窄成「先过 bit7 门，才谈得上查表」**。C6 不受此限（见 ⑦）。

⑥ **缺口那批的形状（值侧＋段侧）**＝值侧：缺口只落在槽 0（带 1 另有槽 1：97/41），原值只有六个取值 `0x00/0x12/0x18/0x19/0x57/0x58`；配对的 `O.帧−R.帧` 绝大多数 0 帧，另 6/1/3/22 笔跨到下一帧（与 v3 的 RTS 帧归属口径一致）。段侧（证人 `bisect`，四带**无一例外**）＝每条缺口段恰好「C6 读一次＋C12 读一次＋该段只被路由一次且来自 C6」（形态计数 `1|1|1`＝45/138/55/247，**没有第二个形态**），段内两笔 `raw` 全同且 bit7=0、`O.idx == raw & 0x7f` ⇒ 缺口全貌＝一笔 bit7=0 的装载被两条链各读一次，C6 照常路由，C12 在 `$18086` 落空。★证人独有读数（不进两通道判定）＝缺口段**装载站分布**：`ph$09fb3`(stream_strip_high_9fb1) 9/79/9/108 居首，其余 `ph$0868d/086d1/086f4/08717/0873a/08765/087b3`（anim*_timer／anim*_relay18／anim9_hold／state26_gate）、`ph$08a5a`(slot_reset_motion_8a51)、`ph$09379`(state28_partnerlock_9321)、`ph$10364/1038a`(script_state_switch_8318)、`ph$104f8`(scene_slot_init_84ca)；与 P5b74 U4 里「bit7 恒置位的那两站 `ph$0a02a`/`ph$081d7`」**无交集**。**只有分布，没有语义。**

⑦ **★C6 对照链：bit7 在 C6 上不门控路由**＝静态 `ph$080b0 lda $43,X` → `ph$080b2 bmi ph$080b7` → `ph$080b4 inc $03c1,X` → `ph$080b7 lda $43,X` → `asl a`/`tay`/`lda $80ca`+`$80cb` → `ldx $19` → `ph$080c7 jmpi ($0029)` ⇒ C6 查表**不经过 bit7 判断**，bit7 只决定 `$80b4` 那条副作用（`bmi`＝bit7=1 时跳过 `inc $03c1,X`）；动态＝C6 缺口四带恒 0、bit7=0 的 C6 扫描读 237/480/1352/1277 笔**全部照常路由**。⇒「bit7 是路由位」这句话**只对 C12 成立**：两条链共用同一个索引字节，对 bit7 有两种不同用法。★`inc $03c1,X` 只有静态登记——本流没有 `$03c1` 族挂钩，谁读它、它数什么，本批一概不答（旧开放项仍在）。

⑧ **量具自纠第 68～74 条**＝**68**（P5b74 遗留，登记在本批）：commit message 用 `$(head -c 4000 …)` 传入被截断 ⇒ 远端 `9ad3451` 的 message 缺 ⑨～⑬；**今后一律传完整 message，不得 `head -c` 截断**，本批照此执行。**69**：分析器「配对之间夹同链事件」另写一趟 `any(...) over seq`＝O(配对数×序列长)⇒全带 2.5 分钟；改成「seq 内下标差>1」一趟＝1.8 秒，**改前改后 stdout 逐字节相同**（这条同时是等价性证人）。**70**：`predViol` 的 `any(r is p[0])` 也是 O(n²)，改成先把配对侧 `s` 收进 set。**71**：电池首版把「让 R/O 与**装载**同 tick」期望成「分析器启动即抛」⇒ 实测 BAD：**分析器压根不看写侧**；分析器的「同链 R/O 全序必须严格」守卫要**同链两笔 R/O 同 tick**才成立 ⇒ 拆成 M09/M16 两条。**72**：M15 首版改「整条流第一笔装载」的站点名 ⇒ 该站不在钉档任何登记字段里 ⇒ 实测 MISSED＝**变异对自己唯一的证人也没牙**；改成改**缺口段那笔装载**的站点名。**73**：P5b74 教训 64 的「同 tick 组避开 `X`」选站条件**不能照抄**（本批 A 腿不判 X 组形态、改 `raw` 也不产生无伴 X），照抄导致 M02/M07 候选集空直接 IndexError＝选站条件必须随本批判据集合重推。**74**：`channel.py` 若不打印「证人独有字段」，新增段侧字段会**静默不参与判定**；现在末行前打印「证人独有字段 7 个：…」。另：电池 want 一律先跑空期望取实测归因再回填（首跑 12 条 BAD 是预期，不是判据坏）。

⑨ **验证体系读数**＝发表数锚 16 项×4 带**全 True**｜证人 A–H 八腿 `FAILtags= []`、`FAIL= []`｜静态腿两跑 SAME＋与入库档 SAME｜两通道 `p5b75_channel.py` **132 项**（abs 96＋hist 16＋table 16＋meta 4）`CHANviol= 0`｜钉档 `p5b75_pin_band{0..3}.json` 重导出与入库件逐字节 SAME｜电池 16 条 `BASE 1／CAUGHT 14／THROW 2／MISSED 0／BAD 0／VACUOUS 0`。全量验收跑 `bash evidence/p5b75_runs.sh /tmp/p75_run2 /tmp/p70_run` 连跑两遍，逐产物 SAME（唯一良性差异＝pinout 首行目录回显）。

⑩ **电池三条读法（不得过度解读）**＝`I`（钉档）是**弱判据**，独有牙只在 M15（站点名没有任何 A–H/P 判据 judges 它）；★`X`（两通道）的牙来自**两处定义差**而非「发现 bug」——分析器缺口直方图按**值层**（bit7=0）分桶、证人按**配对层**（未配对 R）分桶，且正向配对与反向配对在扰动下可分叉（M01/M02/M04/M11 上 `X` 红就是当场分叉），**基线带上两者重合才是本批结论**；★**形状腿看不见少了一笔**：M03 删一笔被路由的 R，证人 `pair+orphan==nO`/`pair+unmatchedR==nR` 照样成立，只有 `G`/`P`/`I` 红 ⇒ 缺口的绝对规模只能靠发表数锚与分支层计数，不能靠配对形状自查。射程沿用 P5b73 §11：**两通道只证两个实现一致，不证与真实机器一致**。

⑪ **拒用规则（登记为反例，不得当判据、不得写进结论）**＝①「C12 没路由就是距离参数为 0／槽位未激活」——本批只证到 bit7 这一层，bit7 的写入方与含义未取证，不得用玩法词替代；②「bit7 是路由位」不得写成对两条链都成立（⑦ 已否证 C6）；③ 不得把 `$18086 bpl` 与 `$1808c beq` 当成两条都在工作的机制（`beq` 四带一笔都没走到）。

⑫ **交领域线可交**＝在观测带内 **C12 链的路由资格＝`$43,x` 的 bit7**（事件级逐笔预测违例 0＋静态机制＋三层计数互证）；因此 P5b74 交给领域线的 62 键二维表在 C12 上**只对 bit7=1 的输入有定义**（4/4/5/5 个低 7 位两种命运并存），C6 链不看 bit7；`O.idx` 不带 bit7 是程序自己 `and #$7f` 的结果。**不可交（领域线不得引用本批）**＝bit7 的写入方与语义、装载站触发条件、`$03c1,x`、handler 内部行为、`beq` 支路、四带之外覆盖、任何「未路由＝某种玩法状态」的解释。★**因果等级只到 L1/L2**：本批是静态机制＋动态全集一致＋逐笔预测，**没有定点干预**（P5b10 式在 `$18084` 决策点翻 bit7 看路由是否随之翻转）⇒ 未达 L3，**`R-MOVE-2` 仍不命名、`Game::tick()` 仍不连接、`implementations/rust/**` 零改动**。

⑬ **下批 P5b76 候选（按优先级）**＝① bit7 的写手与装载站触发条件（缺口段装载站分布已给出候选名单）；② **L3 定点干预**：在 C12 决策点单变量翻 bit7，看 route/`K`/`T` 三层是否按预测翻转（还原点取 handler 入口、比较 post 而非 pre，防把 handler 自身写回算成污染）；③ `$03c1,x` 的动态读者（需新挂钩，可能要新采集器）；④ `beq` 支路（idx7==0x7F）的带外正反样本；⑤ 四带之外键空间覆盖。

⑭ **并行线**＝领域线最新＝P5c29（`504f3dc`/`ea8ddde`，其 `implementations/rust/**` 工作区仍有在飞改动，本批一字未动）；sabotage 自提 `7c686d5`（P77j）。本段**纯追加**（追加前 `diff <(git show origin/main:HANDOFF.md) HANDOFF.md` del=0）。交付清单＝`HANDOFF.md` ＋ `workshop/evidence/p5b75_{gap_attrib.py,witness.py,channel.py,battery.py,runs.sh,gap_attrib.md,tables.md,analyzer_out.txt,witness_out.txt,battery_out.txt,disasm.txt,checksums.txt}` ＋ `p5b75_pin_band{0..3}.json` 共 **17 个路径**，全部落在 `HANDOFF.md` 与 `implementations/js/games/doubledragon_js/workshop/evidence/**`。纪律不变：R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第六十四段（本批＝领域线 P5c30 把 P5b74/P5b75 交的「bit7 逐链不同角色」做成 Rust 侧每次都会跑的证人＝**逐链登记＋同档即红**＋`rd` 通道 bit7 分布独立复算＋上一批积压的三处口径收窄；代码件＝`src/golden_audit.rs`（`Bit7Gate` 三档枚举＋`DISPATCH_CHAINS.bit7_gate`＋`bit7_gate_findings` 四条腿＋`IndexMeasures` 三格新计数＋D-7 引用段，+222/−3，−3 全是本批 ③ 的措辞勘正行、零行为改动）＋`src/trace.rs`（`event_slot` 七槽界的**许可证注释**，+17/0）＋`src/param.rs`（`HandlerBlock` 措辞勘正，+14/−4，**`load_d`/`SlotArm`/grid 断言一字未动**）＋`tests/attribution_audit.rs` 23→28＋`tests/index_channel_audit.rs` 32→37＋`specs/gamediff/README.md` 纯追加 82/0（2877→2959 行，追加前先证 `git show origin/main` 版与本地逐字节相同），基线 origin/main `95594e8`；零规则扩展＝不命名 `R-*`（`R-MOVE-2/3` 仍不命名）、不接 `Game::tick()`、不建模扫描器／间接跳转表、**一个既有断言值与阈值都没动**、`R-MOVE-1`／`R-PARAM-1` 一字未改、golden／tapes／manifest／采集器／契约字段／idiom 一字未动、本批对 sabotage 区零改动零 stage）：

① **只答一条问题**＝取证线 P5b75 那句「C12 的路由资格＝`$43,x` 的 bit7，C6 不看 bit7」在我这侧的登记表里**写不写得出来、写歪了会不会红**。做法＝`DISPATCH_CHAINS` 每行加字段 `bit7_gate: Bit7Gate`（`Gates{mechanism,samples,violations,level} / DoesNotGate{band_clear_reads:[4]} / Unmeasured{why}`），新函数 `bit7_gate_findings(chains, measured_whole_tape)`。**登记形状本身就是判据：两行同档即红**（`ScopeFinding::Bit7RoleUnified`）——「bit7 是统一的路由位／有效位」这个抽象已被 P5b75 §3 否证，所以它在本 crate 的寄存器里**无处可写**。C6＝`DoesNotGate{[237,480,1_352,1_277]}`（带 0 那格本 crate 能自己复算），C12＝`Gates{mechanism:"lda $43,X then bpl past the table lookup…", samples:9_289, violations:0, level:"L1/L2 — …no pinned intervention…"}`（**引用**，本 crate 没有 C12 事件）。

② **四条腿＋一条退休触发**＝⑴ 两行同档 ⇒ `Bit7RoleUnified`（两向都红，且断言钉的是**精确 finding 集合**而不是「有 finding 就算」）；⑵ `Gates` 但机制为空串或样本 0 ⇒ `Bit7GateUnsourced`；⑶ `Gates` 且自身样本 `violations!=0` ⇒ `Bit7GateNotExceptionless`（不许把 gate 悄悄降级成「趋势」）；⑷ **退休触发** `Bit7GateCitedButObservable`＝一旦该链变成可观测（`observed_by` 非空）就不许再只写引用；⑸ `DoesNotGate` 的 `band_clear_reads[0]` 与 `rd` 通道现算值不符 ⇒ `Bit7ClearCountDiffers`，且**只比全带口径**（引用值就是全带口径；递进发布窗切会得 233≠237 而红，这条「口径不许偷换」自己是一条测试）。`Unmeasured` 必须写原因，空原因＝红（「不知道」也要有形状）。

③ **新证人＝`rd` 通道的 bit7 分布（独立复算，只吃 v6 原始字段）**＝`IndexMeasures` 多三格：`reads_bit7_clear`／`low7_distinct`／`low7_seen_under_both_bit7`。读数：全带 `reads 2479 / bit7-clear 237 / low7 20 个值全部两种 bit7 都出现过（20/20）`，发布窗 `2361 / 233 / 19/19`。★**237 与 P5b75 报的带 0「bit7=0 的 C6 读」逐字相同**，而两处是**同一记录流上的两种数法**（他们从括号层、我从 `rd` token）＝「`rd` 就是 C6 那一站」的**第三次吻合**（前两次＝括号总数 2479／窗内 2361）。这站上「每一个低 7 值都在两种 bit7 下出现过」是与 P5b75 §2 那句 C12 侧 4/4/5/5 配对的**定义域陈述**，两条数**不可平均、不可合并、不可读成「bit7 置位的频率」**。

④ **反空夹具与少数派下限**＝`the_bit7_counters_can_move_on_a_fixture` 用两份合成流证明这两个计数**依赖数据、不依赖写法**（全置位夹具⇒两格皆 0；一个值只带置位⇒"both" 小于分母），`reads_taken_with_bit7_clear_are_a_minority_of_the_channel` 把 237 钉成**少数派下限**（为 0 就否证不了任何东西，等于 `reads` 就意味着这条通道从没见过置位、本文件所有 bit7 读数全部作废）。

⑤ **三处口径收窄（都不动断言语义，上一批积压本批清账）**＝⑴ `src/param.rs`：原文把 `HandlerBlock` 说成「low seven bits 的替身」，按 P5b74 §3（同一低 7 位在两条链落到不同入口）＋P5b75 §1（C12 还要 bit7=1），**任何字节值都不能当替身**⇒ 现改为「替身＝装载块（一条 handler 入口自己的装载点），不是字节值」，数值内核一字未动。⑵ `src/trace.rs::event_slot` 的七槽界**把许可证写进代码**：`rd/rw/we` 三 token 的槽名等于两张 7 字节表，许可证＝P5b74 §4（路由族写手槽域四带恒 ⊆0..6、本族 prehistory 恒 0）；内核 `mev` 故意**不设界**（P5b72 量到内核索引可达 7/12/56，越界走 `KernelReadReport::out_of_model` 报告）⇒ **两侧失效模式故意不同**，谁也不许改成对方的样子；已把该许可证挂进 `DIST_READ_ROWS` 的 **D-7** 引用段。⑶ README 里 P5c28 那句「两条独立计数」**不改原文、以本段为准**收窄为「同一记录流上的两种数法，共享采集器」，本档其余「0 例外」一律读作「挂钩事件之中、该采集器之下 0 例外」。

⑥ **接线证人（新增 5 条里最关键的一条）＋七槽界两向**＝`a_unified_bit7_role_reddens_the_role_leg`＝**删了它（那条腿）就只红它**；七槽界一侧给对称两条：`R6:…` 正常读（控制腿）／`R7:…` ⇒ 读者停机（`should_panic(expected="names slot 7")`），内核侧「越界只报告不折叠」的对应腿在 `tests/distance_channel_state.rs`，两者**故意不同形**。

⑦ **变异电池 11 条＝`BASE 1／CAUGHT 10／设计空 1（M10）／BAD 0`**（每条先过空变异自检、改后按 sha256 逐字回原，日志 `/tmp/p5c30/log/cell01..11.txt`）＝M1 删 `Bit7RoleUnified` 腿→只红 `a_unified_bit7_role_reddens_the_role_leg`(1)；M2 删 `Bit7ClearCountDiffers` 腿→`the_bit7_population_check_is_on_the_whole_tape_cut`(1)；M3 删退休触发腿→2；M4 删 `Bit7GateNotExceptionless` 腿→1；M5 bit7-clear 计数取反→6；M6 把 `low7_seen_under_both_bit7` 写成恒等式→反空夹具(1)；M7 引用值漂移 237→238→4；M8 两档贴同一个 role 标签（＝把统一抽象写出来）→4；M9 删 `event_slot` 七槽界→`should_panic` 腿(1)；M10 空变异（只改一处 `cites` 措辞）→**0＝永久自检**；**M11** 把域映射 key 从 `byte & 0x7f` 换成整字节→2（专打 `every_low_seven_value_here_appears_under_both_bit7_values`，该 pin 此前 M5/M6 都打不到 ⇒ 不再是 pin-only）。**如实登记的半空**＝`a_slot_inside_the_table_reads_from_a_written_copy` 是控制腿，按设计不该被任何变异打红，不得计入「有牙」。

⑧ **★量具事故（第二次踩同一个坑，必须留在档上）＝`shutil.copy2` 还原会把 base 副本的旧 mtime 一起带回去**⇒cargo 按 mtime 判新鲜度⇒判定读的是**上一条变异的旧库**（症状：还原后仍红 `a_unified_...`，`left: []`）。修法两条已写进电池工具：还原用 `copyfile`＋`os.utime(path,None)`，且空变异自检必须先 `touch` 全部源文件并**硬断言输出含 `Compiling double-dragon-ii`**（否则整轮判定可能是缓存二进制读出来的）。与 P5c29 电池笔记、取证线 P5b62「手工分步产的钉档不算交付件」同族失效模式；本批另一条同族＝M11 首跑 `anchor count 0`＝**锚点写的是改动前的手写排版**，`cargo fmt` 后该行已折成三行⇒**锚点一律从 fmt 之后的文件里取字面量**。

⑨ **本批不证明**＝那 237（窗内 233）笔 bit7=0 的读**是否路由到了 handler**（路由是取证线括号层的读数，本 crate 按既有裁决不建括号栈、不模拟扫描器）；bit7 的**语义**、由谁写入、为何写入；C12 侧任何数字（9289/0 是引用，本 crate 无其事件）；四带之外的覆盖。「bit7＝路由位」**不得**外推到别的字节：它与 `$0446..$044c` 的准入位（P5b63/64）、`$35` bit7、`$E0` bit4 继续**不得互替**；同一字节的**三种读法**（装载块守护位 P5b51／状态谓词站点 P5b37／本段 C12 路由资格 P5b75）**互不派生**。因果等级只到 L1/L2（取证线明确无定点干预），这句话写进了 `Gates` 行的 `level` 字段里，不当因果结论用。

⑩ **门禁**＝`cargo test -p double-dragon-ii --offline --no-fail-fast` **24 套件 418 passed／0 failed／1 ignored**（基线 P5c29＝408，**＋10**：`attribution_audit` 23→28、`index_channel_audit` 32→37，其余 22 套件**逐套件条数与基线相同**＝零规则扩展的形状检查）；`cargo fmt -p double-dragon-ii -- --check` 净；`cargo clippy -p double-dragon-ii --all-targets --offline` warning **0**。

⑪ **并行线**＝取证线最新 `de1ce75`（P5b75，HANDOFF 第六十三段）、sabotage 独立推进（本批对 sabotage 区零改动零 stage）。一条更正给主 agent：他问「M9 那条所有权单测如果还在飞」——**没有东西在飞**，M9 是 P5c29 已入库电池里的一条变异腿（当时 CAUGHT 2），本批电池里的 M9 是另一条腿（删 `event_slot` 七槽界）。纪律不变：R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不连、恒等式不当新事实、判据先自证有牙、四带是四张特定录像带（带 2 的 `f<4000` 段与带 0 同源＝半独立权重）。本段**纯追加**（追加前重新 `fetch` 并验远端 blob 与本地逐字节相同）。

## 第六十四段（本批＝P5b76 把 C12 的 **bit7 门推到干预级（L3）**＝单变量翻 `$43,x` 的 bit7 ⇒ 该趟扫描是否进 handler 窗口按预测**双向**翻转＋空腿哈希级零副作用＋★V_ang 六笔次生差异逐笔归属；纯取证，零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表工具一字未动、本批对 sabotage 区零写入零 stage（`git diff --cached` 命中 0）；基线＝origin/main `de1ce75`（P5b75，HANDOFF 第六十三段）；本批**重跑机器**（干预腿没有现成流可复用，六条腿各一进程、单腿 63 秒），干预腿的 `jsonl` 不入库、靠 `evidence/p5b76_checksums.txt` 的 `leg:` 行钉住，基线流沿用 P5b70/P5b75 的同一份钉档）

① **只答一条问题**＝P5b75 证到的是「观察＋逐笔预测」（带 0 上 788 笔 C12 扫描读，「bit7=1⇒有路由 O／bit7=0⇒缺口」违例 0，且同一低 7 位在 C12 上两种命运），那还不是干预。本批只问：**在决策点把 `$43,x` 的 bit7 单独翻掉，路由是否随之翻转，正反两个方向都是。**正反同站才算数——只翻「有→无」可以是「机器本来就不会走到那里」，只翻「无→有」可以是「那一帧本来别的条件就成立」。不答：bit7 由谁写入、装载站触发条件、`$03c1,x` 读者、`$808a cmp #$7f` beq 支路、四带之外覆盖、任何玩法语义。

② **量具**＝`tools/p5b76_bit7_intervene.js` ＝ 已发表采集器 `tools/window_valuesrc.js` 的最小改动拷贝：`diff -u` ＝ **＋55 行／－0 行**（逐字节归档 `evidence/p5b76_tool_diff.txt`，runs.sh 第①步要求两批 diff 逐字节相同 ⇒ 每一行改动都在明面上）。改动只有五处：头注、`--mut 帧:槽:to1|to0` 解析、两条 hook、跑带后的 `mutAssert()`、`--mutlog` 落盘。三条设计纪律：(a) **还原在 handler 之前**——poke 挂 `ph$18084 lda $43,X` 执行前、还原挂 `ph$18086 bpl ph$180a3` 执行前 ⇒ 一次 poke 只作用那一趟扫描读；还原点同时读现值，现值≠干预写入 ⇒ `clobber`（机器自己先改过＝单变量性存疑）；(b) **只动一位**——`to1` 腿必须选基线 bit7=0 的读、`to0` 腿必须选 bit7=1 的读（`B.precond`），写入＝`pre|0x80`／`pre&0x7f`，低 7 位不变；(c) **空腿控制**——`--mut 3758:0:to0` 落在基线本就 bit7=0 的读上＝写入同值 ⇒ 全流必须逐字节不变（`I.inert`）。没命中／没还原 ⇒ `mutAssert()` 直接抛错作废（电池 M17/M18 打的正是这两条守卫）。

③ **拷贝保真是一切读数的地基**（判据 `A.copy`）：无 `--mut` 时 stdout 与 P5b70 采集器逐字节相同，且基线腿 `jsonl/json` 的 sha256 必须等于 P5b75 钉档（`433081bb…`／`93e004b6…`）——三次独立全量跑（`/tmp/p76`、`/tmp/p76_run2`、`/tmp/p76_run3`）两件全 SAME；这一步不过，本批所有干预读数一律作废。

④ **五腿读数**（带 0＝`tape_play1` f3227-6000；`tables.md §一`）：U_land f3760 to0 `0x99→0x19` 窗口 1→0 handler `rts_lander_82f4` 窗口体 Δ0 残差 前0/同帧2/后0；V_land f3758 to1 `0x19→0x99` 窗口 0→1 同一 handler 全表反号；U_ang f3360 to0 `0x92→0x12` 窗口 1→0 handler `typepos_jsr_stub_8283` 窗口体 Δ−1；V_ang f3797 to1 `0x12→0x92` 窗口 0→1 窗口体 Δ+1 残差后 **6**；N_inert f3758 to0 写入同值 ⇒ 全流逐字节相同。**更强的空腿形式：N_inert 的 `jsonl` sha256 与基线是同一个哈希**（都是 `433081bb…`）——「干预机械零副作用」不是判据里的一次比较，而是两份产物的哈希本身相同。四腿 poke 现场全干净：`clobber=0`、`intrInside=0`、`restorePh=ph$18086`。U_land/V_land 是**同低 7 位（25）、同 handler、相邻两帧**的正反对照；U_ang/V_ang 是另一 handler 上的同样对照（低 7 位 18）。

⑤ **分支层与路由层同向**：to0 腿 `winOpen12`/`close12ok` −1、`earlyBpl`/`bpl12Taken` +1；to1 腿全部反号；四腿 `beq12Taken`/`earlyBeq`/`jsr12`/`head12`/`rts12`/`post12` 恒 0（`cmp #$7f` 支路本带从未走到，与 P5b75 §G1 一致）；`windows.c6` 全腿不动、其他六槽本帧 route/K 不动、N_inert 的 meta 差集合为空。

⑥ **★V_ang 的六笔次生差异逐笔归属（本批最容易讲过头的一处，故逐笔钉）**：新增窗口体 1 笔（f3797 `ph$181bd sta` ang `64→0`，正是兄弟签名那一笔）＋ f3800 同一站点由 `pre=64` 变 `pre=0`（后一趟写的是已被前一趟归零的同一地址）＋ f3799 两笔内核入口 `K ph$1de38` 与两笔尾部 `T ph$1dfbf` 的 **θ 由 64 变 0**（`ph$1de38`/`ph$1dfbf` 是 `$9E38`／`$9FBF` 的 16 份 compiled 副本之一，`pg*0x2000+0x1e38`／`+0x1fbf`）。**六笔全 `d=0` ⇒ 没有任何坐标位移差异，变的只是 θ 的装载时刻（提前一帧）。**因果链：`bit7` → `ph$18086 bpl` 方向 → 该趟有无 handler 窗口 → handler 体那笔 ang 写有无执行 → 内核下一次入口读到的 θ；**d 不在这条链上**（本带 C12 窗口内从不出现 `d>0` 的 K，P5b72 口径）。

⑦ **预测是先验可算的，不是事后解释**：路由键 `(C12,idx7=25)` 在基线有 133 个窗口、窗口体签名**只有 1 种＝空**；`(C12,idx7=18)` 有 54 个窗口、签名**只有 1 种＝1 笔 ang 写 `ph$181bd`**（判据 `F.sibling` 要求种类＝1，`F.inner` 用该签名预测窗口体差集）。

⑧ **因果等级**：L1 集合恒等（P5b69/70，路由集与内核入口集双向缺失 0）／L2 条件性（P5b75 逐笔预测违例 0＋同一低 7 位两态＋本批兄弟签名唯一）／**L3 干预＝本批达成**。L3 的射程只有这么大：「带 0 · C12 · 槽 0 · 四个定点 · 一次一位 · 还原在同一趟之内」。换带、换槽、换链（C6 的 bit7=0 照常路由 237 笔）、连续多趟改写都不在这批证词里。

⑨ **拒用规则六条（写下来防止被引过头）**：(1) 不能据此说「bit7 是运动派发条件」——本批判的是**扫描路由**，`$9E38` 入口由 handler 是否含运动尾决定；(2) 不能据此说「bit7=0 ⇒ 该槽处于某玩法状态」——bit7 写手与装载站触发条件未取证；(3) 不能据 V_ang 六笔说「运动参数变了所以位移变了」——六笔全 `d=0`；(4) 不能把 handler 体那笔 ang 写外推成 ang 的完整生命周期（那是 `typepos_table_81b7` 表读族，与 R-MOVE-1 的 θ 输入域不是一回事）；(5) 干预腿的流**不是 golden**，不得进任何钉档（证人把 `metaDiff` 非空当干预腿身份标记）；(6) 要接 `Game::tick()`，缺的是 bit7 写手＋装载站触发条件，不是这条门本身。

⑩ **证人与牙**：`evidence/p5b76_witness.py` 判据 A 拷贝保真／A.meta69／B 现场（hit/at/value/inertflag/precond/restore/clobber/**clobberflag**/restoreph/nmi/rseq.base/rseq.leg）／C prefix／D route/close/idx/key/unclosed／E wstat/E meta／F sibling/inner／G before/ktshape/kttheta/ktframe／H collateral／I inert，同一性排除 `s/ws/consumed/dseq` ＋锚点 R 的 raw（后者**必须**不同，单独判 `B.rseq.leg`，计入残差就会把「干预生效」本身当成污染）；实跑 `FAILtags= []`、`FAIL= 0`，两跑逐字节相同。电池 19 条（M01…M15＋M08b＋M16_vacuous＋M17_badspec＋M18_nomiss）＝ **CAUGHT 16／VACUOUS 1／THROW 2／MISSED 0／BAD 0**；M16 是**有意的构造性空变异**（只改 `consumed`＝证人有意排除的口径，红不出来正是设计意图，必须写明为什么而不是当漏检留着）；M08b 期望从 `[B.clobber.V_land]` 扩到 `[B.clobber.V_land, B.clobberflag.V_land]`。

⑪ **量具自纠六条**：(1) `B.rseq` 锚点必须按 `t=="R"` 选（同一 `s` 上可能挂着上一窗口遗留的 `X`）；(2) θ 成对判定改按多重集（旧写法按有序配对数数，同帧两笔 K 会被数成两对）；(3) clobber 要自报旗标并与现场读数自洽（`B.clobberflag` vs `B.clobber`，只信自报值会把「机器先改过」读成干净）；(4) 电池用例目录**每轮强制重挂 symlink**（上一轮改写会落成实档留在目录里，复用＝拿被污染输入做变异，M02 的计数断言在第二轮当场抓到）；(5) `nohup … &` 的后台会被回收（battery_out 曾因此为空）⇒ 长跑必须在受跟踪会话里；(6) **`... | while read` 里的 `exit 1` 只退子 shell**——runs.sh 首版把 sha 对账写成管道 ⇒ 报红后父脚本照往下跑，且对账读 `baseline.$ext` 而 `cp` 在其后 ⇒ 空文件报红；已改进程替换＋先 `cp` 再对账。

⑫ **复算**＝`bash evidence/p5b76_runs.sh <目录>` 七步：① diff 与入库件逐字节 → ② 基线两跑逐字节相同且 sha 等于 P5b75 钉档 → ③ 五腿并行＋poke 现场断言 → ④ 证人两跑＋`FAILtags=[]`＋腿级钉档零漂移＋与入库读数档逐字节 → ⑤ 电池与入库读数档逐字节＋无 MISSED/BAD → ⑥ 静态腿两跑＋与 P5b75 反汇编逐字节 → **⑦ 钉档自对账**（`input:`／`leg:` 哈希对**本次产物**执行＋15 件入库件 sha 对账；哈希钉的是 /tmp 路径，不可执行就等于没钉）。本批已全新跑通两遍：`/tmp/p76_run2` 六步 `ALL STEPS PASS`、`/tmp/p76_run3` 七步 `ALL STEPS PASS`，五条腿 `jsonl` 哈希与首跑逐项相同。

⑬ **本批不证明**＝bit7 的写手与置位/清零条件、装载站触发条件、`$03c1,x` 的动态消费、beq 支路、带 0 之外三条带的干预行为、bit5（本带仍无正反样本）、任何 handler 的玩法语义、任何「未路由＝某玩法状态」的解释。**开放项照旧**：`$03c1,x` 读者、`$E0 bit4` 的手柄来源（与「bit4 控制快慢道翻转」不得合并）、`$7f` 索引语义、`slot_reset_motion_8a51` 复位归属、TAIL-AMBIG 35 站、dist=255、scene_init_seq_f3df idiom 方向勘正、mode4_gate_8e86 宿主、`$19` 写手名册、页填充扫描页范围由谁决定、golden 读者集合变编译期事实。

⑭ **并行线**＝领域线子代理 Bacon（`implementations/rust/**` 唯一写者）与 sabotage 线（tmux `apple-*`，本批对 sabotage 区零写入零 stage）。已通知领域线：**可交**＝`bit7 → ph$18086 bpl 方向 → 该趟有无 handler 窗口 → handler 体是否执行（含那笔 ang 装载）→ 内核下一次入口读到的 θ` 这条链（正反双向干预＋空腿哈希级控制），以及「θ 的装载与路由同源、与 d 无关」；**不可交**＝bit7 写手与装载站触发条件、`$03c1,x` 读者、beq 支路、四带之外覆盖、任何玩法状态解释；据此**不得**扩 `Game::tick()`。纪律不变：R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不连、恒等式不当新事实、判据先自证有牙、四带是四张特定录像带（带 2 的 `f<4000` 段与带 0 同源＝半独立权重）、先证明规则再让 Rust 拥有规则。本段**纯追加**（追加前 `diff <(git show origin/main:HANDOFF.md) HANDOFF.md` 的删除行数＝0）。

## 第六十五段（本批＝领域线 P5c31 把取证线 P5b76 的**干预级读数劈成两半**＝输入侧在 Rust 侧复算、路由侧仍为引用＋★等级从散文改成字段判据；代码件＝`src/golden_audit.rs`（`INTERVENTION_LEGS` 五条腿＋`replayed_pre_byte`＋`InterventionFinding` 五类与 `intervention_findings`＋`Bit7Gate::Gates.level` 空白即无来源＋`DIST_READ_ROWS` D-8，+330/−8）＋`src/param.rs`（模块文档勘正，+6/−3，`load_d`/`SlotArm`/grid 断言一字未动）＋`tests/attribution_audit.rs`（+30/−7，套件条数 28 不变）＋新建 `tests/intervention_audit.rs`（401 行、11 条）＋`specs/gamediff/README.md` 纯追加 89/0（2959→3048 行，追加前验过远端 blob 是本地严格前缀），远端代码件 `9792c22`（基线 `34f8f39`，逐文件 blob SAME，ls-remote 复述同值）；零规则＝不命名 `R-MOVE-2/R-MOVE-3`、不接 `Game::tick()`、不建模扫描器／间接跳转表／括号栈、`R-MOVE-1`／`R-PARAM-1` 一字未改、golden／tapes／manifest／idiom／契约字段／采集器一字未动、sabotage 零改动零 stage）：
- **① 触发点＝自家文档当天变成假话**：P5c30 入库的四处措辞写着「C12 那条停在 L1/L2、无定点干预」，
  取证线 P5b76 当天就落了定点干预。本批把四处改掉，并把「等级会随取证线推进而过期」做成结构：
  `Gates.level` 里同时写 **L2 母群**（9289 笔违例 0）与 **L3 射程**（带 0／本链／槽 0／四个定点／
  一次一位／handler 之前还原），并注明路由那一半是引用、且这条门是**扫描路由**不是运动条件。
- **② 一条腿被劈成两半**（这是本批的实质）：`INTERVENTION_LEGS` 五条腿（`U_land`/`V_land`/`U_ang`/
  `V_ang` ＋空腿 `N_inert`）。**输入侧复算**＝`replayed_pre_byte` 沿 `rw` 写流回放「该帧之前该槽
  末笔写的 post」，五腿 5/5 命中引用值（`U_land` 的 0x99 是两帧前那笔写的 post）；回放不出字节报
  `None` 不补 0。**路由侧只引用**：poke 打在 `ph$18084`，`tapes/` 里没有通道钩在那一站
  （`rd` 是 page-6 的 `ph$080c7`），补括号栈＝建模扫描器＝既有裁决禁止；本侧只查自洽
  （方向与所翻的位同向、变化量为 1）。
- **③ 主 agent 只授权一条形状**（同一低 7 位、bit7 不同 ⇒ 路由不同），本批把它做成**有牙**的证人而不是
  一句引用：改低 7 位冒充翻位 ⇒ `LegFlipsMoreThanBit7`（xor≠0x80，to0／to1 两向各一条）；只留一个方向
  ⇒ `LegPairMissing`；帧号挪动 ⇒ `LegPreNotOnTheTape`（帧号是证据的一部分）；路由读反或 delta=2 ⇒
  `RoutingAgainstTheFlag`；空腿一动 ⇒ `ControlLegNotInert`（它就成了第六条未标注的干预）。
- **④ 两条“防小偷”腿**：其一，测试钉住 `DISPATCH_CHAINS` 里 C12 的 `observed_by` 必须是 `None`——
  将来若真有了那条通道，这条测试就红，逼人来重议，而不是把引用悄悄升成实测；其二，`Gates` 行的
  `level` 若空白即 `Bit7GateUnsourced`（与「无机制」「无样本」同一条判据），测试夹具里的 level 改成
  不复述等级（`fixture: no grade claimed here`），免得同一条主张留第二份会各自过期的副本。
- **⑤ 唯一的因果链登记成 D-8，status 是 `Unmodelled` 不是规则**：bit7 → `ph$18086 bpl` → 该趟有无
  handler 窗口 → handler 体那一笔 ang 写是否执行 → 内核下次入口读到的 θ；`V_ang` 六笔次生差异
  **全 d=0** ⇒ 位只到达角度的装载时刻，没碰位移。落成规则会隐含一个派发时机，而 `Game::tick()` 仍不携带。
- **⑥ 门禁与电池**：`cargo test` **25 套件 429 passed／0 failed／1 ignored**（基线 P5c30＝418，
  ＋11＝新套件；既有 24 套件逐套件条数不变），`fmt --check` 净、`clippy --all-targets` warning 0。
  变异电池 10 格＝**BASE=1 CAUGHT=8 VACUOUS=2 MISSED=0 BAD=0**，每格先过空自检（硬断言
  `Compiling double-dragon-ii`）、还原按 sha256 复验——同一失效模式见第四十三段（判定所用产物必须是
  本次真产出的）。
  两格**声明为构造性空**（名字里写着 VACUOUS，不是漏网）：C01 改一句 `cites` 措辞＝「散文没有证人」的
  标定格；C08 把 `U_land` 帧号 3760→3762 仍全绿＝**同值区间内的帧漂移对字节回放不可见**（槽 0 的
  `rw` 里 f3759 写 0x99、下一笔同槽写在 f3797）。与取证线 P5b76 §4 的 M16 同形；成对的 C09 把
  `V_ang` 帧号挪到跨过那笔改值写 ⇒ 8 红＝这条判据是活的、只是有射程。
- **⑦ 没证什么**：路由那一半（引用）；bit7 由谁写入及语义；带 0 之外三条带；槽 0 之外的槽；`$03c1,x`
  的读者；`cmp #$7f / beq` 支路（四带 0 笔）；任何「bit7 决定运动」。四组 bit7（本段路由资格／
  `$0446..$044c` 准入位／`$35` bit7／`$E0` bit4）继续互不派生。
- **⑧ 一件文档事请取证线处理**：远端 `HANDOFF.md` 里现在有**两个「第六十四段」**——本线 P5c30 在
  7558 行、取证线 P5b76 在 7582 行。本段按落地次序编为第六十五段，不去改他人段落；请取证线把自己
  那一段改成第六十四段之后的编号（或加子号），并把「一批一段、作者＝第一个为该批立档者」这条约定
  一并写清。今后判定仍以远端 blob 为准，不以共享工作区或临时 worktree 的 HEAD 为准。

## 第六十六段（本批＝P5b77 把 **bit7 扫描门的干预级证据从「带 0 单带」推到「四带」**＝同一个 poke 机制在带 1/2/3 各翻一次＋★跨带符号模式判据 `J.batch`＋★带 2 的因果链正反两向复现＋★「路由翻转可以零状态次生」的反向对照；纯取证，零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表工具一字未动、本批对 sabotage 区零写入零 stage（`git diff --cached` 命中 0）；基线＝origin/main `ecdd9e0`（领域线 P5c31＝HANDOFF 第六十五段；取证线上一次＝P5b76 `54720d7`＝第六十四段）；本批**不新增量具**（直接复用 P5b76 的 `tools/p5b76_bit7_intervene.js`，runs.sh 第①步现算 diff＋sha 对撞），但**重跑机器**＝三带基线（各两跑）＋九条干预腿＝12 个 Machine 进程；干预腿 `jsonl` 不入库，靠 `evidence/p5b77_checksums.txt` 的 `leg:` 行钉住）

① **只答一条问题**＝同一个 poke 机制换三条带是否仍按**同一符号模式**翻转。P5b76 的 L3 只有带 0（`tape_play1` f3227-6000），射程里明写「不覆盖四带之外的场景」。本批带 1＝`tape_long` 全带 6000／带 2＝`tape_advance_p1` 全带 12000／带 3＝`tape_bot9` 全带 12000；带 2 的独立性限制照 P5b56 写法保留（由 `tape_play1` 加 f4000/f5500 两处 `$34` poke 构成，本批选帧 f7220+ 在同源段之外，但同一条机器同一段录像源 ⇒ 按半独立带记权重）。不答项与 P5b76 同样宽一项没往前推＝bit7 写手与置/清条件、装载站触发条件、`$03c1,x` 读者、`$808a cmp #$7f` beq 支路、`$003C,x` bit5 正反对照（四带都没样本）、任何玩法语义。

② **工具零改动**——本批连新拷贝都没做，直接复用 `tools/p5b76_bit7_intervene.js`；runs.sh 第①步现算 `diff -u` 与 `evidence/p5b76_tool_diff.txt` 逐字节相同＋工具 sha 等于 `p5b76_checksums.txt` 的登记 ⇒「只是把同一段 poke 挪到别的带」这句口号有据。

③ 选站名册 `evidence/p5b77_legs.json` 全部取自 P5b70 已钉事件流，两条硬条件＝该 (帧,槽) 在该带只有 1 笔 C12 扫描读（poke 命中无歧义，九腿全部命中=1）＋该低 7 位路由键的窗口体签名种类=1（`F.inner` 才有先验预测；带 1 idx25＝266 个兄弟窗口／带 2 idx18＝56 个／带 3 idx25＝399 个，签名种类全为 1）；每带一组三腿＝to1 缺口站／to0 路由站（同低 7 位同槽帧距 2）／写入同值空腿（与 to1 腿同帧同槽）：带 1 f2270 s1、f2272 s1、f2270 s1（键 (C12,25)→`rts_lander_82f4`）／带 2 f7220 s0、f7222 s0、f7220 s0（键 (C12,18)→`typepos_jsr_stub_8283`）／带 3 f3083 s0、f3085 s0、f3083 s0。

④ **九腿读数全符合预测**＝窗口数 to1 0→1、to0 1→0、空腿 0→0；读 raw 带 1/3 0x19↔0x99、带 2 0x12↔0x92；九腿 `clobber=0`、`intrInside=0`、`restorePh=ph$18086`；分支层 `winOpen12`/`close12ok` ±1、`earlyBpl`/`bpl12Taken` ∓1、`windows.c12`/`total` ±1、`c6` 恒 0，三带九腿逐字段与带 0（P5b76）同形。

⑤ ★新增判据 **`J.batch`**＝「跨带」这个新命题唯一的牙：三带×两方向符号模式必须一致（`to1 ⇒ (窗口数, winOpen12, earlyBpl)=(+1,+1,−1)`、`to0` 反号、空腿全零、任何一带「干预帧之前有残差」直接算模式违例），且覆盖率本身是断言（两方向都必须覆盖带 {1,2,3}）。缺了它本件只是把三次单带读数并排打印，任何一带方向反了也照样「每带各自全绿」。

⑥ ★带 2 把带 0 的完整因果链**正反两向**都复现＝to1（f7220 0x12→0x92）⇒ 该趟出现窗口 ⇒ handler 体 `ph$181bd sta $030f,X` 落一笔（pre 64→post 0；装载源 `ph$181b7 ldy $042c,X`/`ph$181ba lda $81ec,Y` 角度表）⇒ 内核下次入口 f7221 slot0 θ 64→0（K×2、T×1 同变）；to0（f7222 0x92→0x12）⇒ 该趟窗口消失 ⇒ 那笔装载不落 ⇒ f7223 θ 0→64（K×2、T×2 同变）；`G.kttheta` 断言成对两侧笔数相等且值不同。

⑦ **★反向对照同样值钱**＝带 1/3 的 to1 腿路由翻转后**零**状态次生（残差只有那对 `O`/`X`，因 `rts_lander_82f4` 是纯 rts 尾）⇒ 路由发生 ≠ 状态变化，bit7 门控的是路由不是运动本身；d 不在链上（带 2 链上动的是 θ 装载）。

⑧ **拷贝保真**＝三带基线 jsonl/json 各两跑逐字节相同且 sha 等于 P5b70/P5b75 钉档（b1 `4e1d561d…`／b2 `125436f6…`／b3 `8a80ef65…`）；三条空腿 jsonl 与各自带基线**同一个 sha** ⇒ 干预机械在三条带上都没有副作用。

⑨ 证人 `evidence/p5b77_witness.py`＝P5b76 八族判据 1:1 平移＋三处差异（`A.copy` 钉档标签改 `b{带}.*`／一个 RUN 目录放三带 12 件故文件名带带号／新增 `J.batch`），语义一字未改；两跑逐字节相同、`FAILtags= []`、`FAIL= 0`、腿级钉档 `p5b77_pin_legs.json` 零漂移。

⑩ **电池 20 条**＝CAUGHT 19／VACUOUS 1（`M16_vacuous` 只改 `consumed`＝`DROP` 里有意排除的口径，构造性空变异并写明为什么）／MISSED 0／BAD 0，「红在判据集合≠指定集合的条目数= 0」，want 全部 `--probe` 实测回填不凭想象；本批新增两条牙＝`M20_precond`（把 to1 腿 mutlog 的 `pre` 改成 bit7=1，打方向条件）、`M19_coverage`（删掉带 3 的 to1 腿，打 `J.batch` 的覆盖面）；两处**连带红**已登记（`M20` 十条族同红主证人 `B.precond`／`M21_acopy` 十条同红主证人 `A.copy.3`）以免将来误读成判据串味。

⑪ **量具自纠八条**＝平移把方向条件抄反（多写 `mode=="to1" or bit7==0 or inert` ⇒ 三条实体腿当场判红；已恢复 p5b76 写法并补 `M20` 这条牙）／`F.inner` 的兄弟签名预测只适用于「有窗口的一侧」（空腿两侧都无窗口 ⇒ 窗口体差必须空集；p5b76 带 0 空腿恰好落在签名本就为空的键上没露头，带 2 空腿落在 ang 键上才逼出来）／`M13` 选择器错帧（次生 K 在干预帧**下一帧** f7221 不是 7222）／电池加 `--only` 增量 probe（首版崩在第 13 条要整跑重来）／`dis_span` 参数是 **phys** 区间（一度按逻辑址写 `0x081b0-0x081f5`，那段反汇编是另一个函数）／残差三段计数是**去重形态数**不是笔数（重数由 `H.collateral` 与 `G.kttheta` 管）／runs.sh 首版把 `restorePh` 从 `poke` 顶层取（实际在 `poke["restore"]`）九腿全报 None／runs.sh 首版生成的腿文件名漏 `b` 前缀证人会找不到腿文件——最后两条只在「跑一遍全新机器」时才暴露，这就是把全新跑写进验收跑的理由。

⑫ **静态腿**＝`node tools/dis_span.js 0x0a00a-0x0a04a 0x181b0-0x181f5` 两跑相同并断言含 `ph$0a028 ora #$80`（P5b52 三处纯置位站之一，本批出现它只为说明「位相同」，不新增任何写手证据）与 `ph$181bd sta $030f,X`；紧随其后的 `ph$181ca` 属 **phys$181ca**（状态/角表装载拷贝，不碰 `$0316`），不是 P5b5 勘误里那条 phys$081ca 距离折半尾。

⑬ **复算**＝`bash evidence/p5b77_runs.sh` 七步（①工具零改动 ②三带基线各两跑＋sha 对钉档 ③九腿并行＋poke 现场断言 ④证人两跑＋`FAILtags=[]`＋钉档零漂移＋与入库读数档逐字节 ⑤电池与入库档逐字节＋无 MISSED/BAD ⑥静态腿两跑 ⑦`input:`/`leg:` 哈希对**本次产物**自对账＋9 件入库件 sha 对账）：全新跑通 `/tmp/p77_run2` 七步 `ALL STEPS PASS`，九腿 jsonl 哈希与首跑 `/tmp/p77` 逐项相同（第⑦步的 `leg:` 钉档读的就是首跑产物）。

⑭ **拒用规则六条**＝四带≠全部场景（带 2 半独立）／门控的是路由不是运动（不得说「bit7 决定敌人是否移动」）／d 不参与路由（带 2 链上动的是 θ 装载，距离参数另有装载站）／bit5 仍无正反样本不得写成已验证门控／bit7 写手与装载站条件不在本批射程／不命名 R-MOVE-2/R-MOVE-3、不接 `Game::tick()`。

⑮ **已通知领域线 Bacon：可交**＝bit7 → `ph$18086 bpl` 方向 → 该趟有无 handler 窗口 → handler 体那笔装载是否执行 → 内核下次入口读到的 θ 这条链已在**四条带**成立且带 2 有正反两向完整读数；仍不可交＝bit7 写手及触发条件、装载站调用条件、`$03c1,x` 读者、beq 支路、各 `$43,x` 索引值的玩法语义、d 的生命周期（R-MOVE-2 未闭合）、状态转换条件（R-MOVE-3 未闭合）；据此**不得**扩 `Game::tick()`，R-MOVE-1 的射程与验证边界不变。纪律不变：R-MOVE-2/3 不命名、`Game::tick()` 不连、恒等式不当新事实、判据先自证有牙、四带是四张特定录像带、先证明规则再让 Rust 拥有规则。本段**纯追加**（追加前 `diff <(git show origin/main:HANDOFF.md) HANDOFF.md` 的删除行数＝0）。

⑯ **并行线**＝领域线子代理 Bacon（`implementations/rust/**` 唯一写者；本批已把 §⑮ 的可交／不可交口径重新送达）与 sabotage 线（tmux `apple-*`，同仓同目录）；本批对 sabotage 区零写入零 stage。

**纪律不变**＝R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不连、恒等式不当新事实、判据先自证有牙、四带是四张特定录像带（带 2 的 `f<4000` 段与带 0 同源＝半独立权重）、先证明规则再让 Rust 拥有规则。本段**纯追加**（追加前 `diff <(git show origin/main:HANDOFF.md) HANDOFF.md` 的删除行数＝0）。

## 第六十七段（本批＝领域线 P5c32 把取证线 P5b77 的**跨带干预读数登记成引用寄存器**＝与带 0 的复算寄存器 `INTERVENTION_LEGS` 分家＋★「带 1/2/3 哪天有 golden 就必须搬家」的退休触发器（判据级＋目录级两条牙）＋★两类 handler 体（纯 `rts`／含写体）缺一即红＋★红线「带 2 那条链动的是角度不是距离」做成字符串检查；代码件＝`src/golden_audit.rs`（`BodyClass`／`ContrastRole`／`ContrastLeg`／`InterventionContrast`／`INTERVENTION_CONTRASTS` 三行九腿＋`tape_channel_for_band`＋`CONTRAST_BANDS`＋`ContrastFinding` 九类与 `intervention_contrast_findings`，+538/−21，−21 全是本批 ⑤ 那三处过期措辞的勘正行、零行为改动）＋`tests/intervention_audit.rs`（套件 11→24 条，新增 `band_golden_name` 目录牙）＋`specs/gamediff/README.md` 纯追加 **109/0**（3048→3157 行（追加前先验远端 blob 是本地严格前缀），远端代码件 `eb43fa7`（基线 origin/main `09039c7`＝取证线 P5b77，逐文件 blob SAME，ls-remote 复述同值）；零规则扩展＝不命名 `R-*`（`R-MOVE-2/3` 仍不命名）、不接 `Game::tick()`、不建模扫描器／间接跳转表／括号栈、**一个既有断言值与阈值都没动**、`R-MOVE-1`／`R-PARAM-1` 一字未改、golden／tapes／manifest／idiom／契约字段／采集器一字未动、sabotage 零改动零 stage）：
- **① 本批只答一条问题**＝P5b77 那九条跨带腿在 Rust 侧该以什么身份进账本。答＝**引用级**，不进复算寄存器。机器理由＝`tapes/` 里只有带 0 的 golden（`trace_play1_v6.jsonl` 一族），带 1/2/3 的 v6 流是取证线在自己跑目录里现产的（P5b56 复算段的命令行可见 `--out /tmp/...`），从未入库 ⇒ 那三条带**连输入侧都没有可回放的对象**，而 `INTERVENTION_LEGS` 的判据要拿 `rw` 通道逐腿回放字节。混装＝让引用冒充复算。
- **② 退休触发器写成双向牙**：判据 `ContrastBandHasAChannel`（对照寄存器里出现「有通道的带」即红）＋测试 `band_golden_name` 监视 `tapes/` 里带 1/2/3 的 `.jsonl` 命名。方向是**搬家不是升级**：golden 一旦入库，那一行必须移去 `INTERVENTION_LEGS` 让字节被回放。监视列表自己也不许空转＝同一测试用三个假想名（`trace_long_v6.jsonl` 等）证明会命中、用五个真实在盘文件（含带 0 golden 与三条带的录制输入 `tape_long.json`/`tape_bot9.json`/`tape_advance_p1.json`）证明不误伤；电池 C15 把名单改窄 ⇒ 只红这一条。
- **③ 两类 handler 体都必须在场**（`BodyClass`＝`BareReturn`／`WritesField`）：带 1/3＝`(C12,25)→rts_lander_82f4` 纯 `rts` 尾、次生差 0；带 2＝`(C12,18)→typepos_jsr_stub_8283`、体内 `ph$181bd sta $030f,X` 落一笔、次生差 6。只留含写体＝门被读成「状态效果」，只留裸返回＝门被读成「什么都不动」⇒ 判据 `ContrastBodyClassMissing` 要求两类同时在场。`BareReturn ⇒ 次生差=0` 只单向成立，**不许反推**「含写体必然 >0」（装载值本身可能中性）。
- **④ 红线做成字符串检查**：带 2 那条链动的是**角度 `$030f` 装载**，不是距离（P5b77 §8 规则 3 明确拒绝「bit7 决定运动参数」的读法）⇒ 任何对照行的 `station`/`field`/`cites` 出现 `0316` 或 `dist` 即红（`a_writing_body_never_names_the_distance_field`；电池 C11 把带 2 的 field 改成 `$0316 (distance)` ⇒ 只红那一条）。d 的生命周期（R-MOVE-2）本批仍未闭合。
- **⑤ 勘正三处过期措辞**（P5c31 自己立的规矩「等级会过期」）：坏内链 `[`BIT7_INTERVENTION_LEGS`]`→`[`INTERVENTION_LEGS`]`；`DISPATCH_CHAINS` 的 C12 `bit7_gate.Gates.level` 射程由「带 0·槽 0·四点」扩为**四带·十笔·槽 0/1**，并写明带 1/2/3 连输入侧也是引用；`DIST_READ_ROWS` 的 D-8 `behaviour`/`band`/`cites` 同步扩带（`status` 仍 `Unmodelled`）。
- **⑥ 三层分工写进契约文档**：带 0＝复算级（`rw` 通道回放字节）／带 1/2/3＝引用级（只登记取证线读数与出处）／其上＝判据级（`intervention_contrast_findings` 纯形状检查，吃表本身、不吃 tape）。一层不得冒充另一层：引用级不许被写成「已在 Rust 侧核过」，判据级静默也不等于取证线复算过。
- **⑦ 门禁与电池**：25 个测试目标 **442 passed／0 failed／1 ignored**（基线 P5c31 入库件重跑＝429），逐套件比对差异只有 `intervention_audit.rs` 一条 11→24，其余 24 个目标条数一字不变＝「零规则扩展」的机器形式；`cargo fmt --check` 净、`cargo clippy --all-targets` warning 0。变异电池 16 格 ＝BASE=1 CAUGHT=13 VACUOUS=3 MISSED=0 BAD=0，FINAL 442 passed／0 failed；每格先跑空自检（硬断言 `Compiling`）＋还原用 copyfile＋当前 mtime（禁 copy2，取证线 P5b62 同族事故）＋跑完逐件 sha 回本；三条声明性空变异（C01/C12 改 `cites` 散文、C14 换带 3 两腿书写顺序）实测静默。C16 红 7 条如实登记＝它**不是**「删了它就只红它」的形状，它证「出货表真被消费」，「只红它」那条形状在表内证（C02 只红覆盖腿一条）。
- **⑧ 本批不证明**（照抄取证线射程，不扩写）：bit7 由谁写入及其置位/清零条件、装载站的调用条件、`$03c1,x` 的读者、`$808a cmp #$7f` 的 beq 支路、任何 `$43,x` 索引值的玩法语义、bit5（四带无正反样本）、**d 的生命周期（R-MOVE-2）**、状态转换条件（R-MOVE-3）。四带≠全部场景（带 2 与带 0 在 `f<4000` 段同源）；bit7 门控的是**扫描路由**，与「是否进入运动内核」是两个条件（P5b57、P5b76 §9）。本批没有任何新事实来自 Rust 侧——Rust 只把已有读数换成会跑的判据。

## 第六十八段（本批＝P5b78 `$03c1,x` 的读侧名册与决策闭包；证据件远端 19ad63f，基线 origin/main 8e9dfdb＝领域线 P5c32）

- **① 本批只答一条问题**＝**谁读 `$03c1,x`，读到之后决定什么**（写侧名册与 Δ 恒等属 P5b52／P5b66／P5b75，只交叉引用不重复宣称）。新量具 `tools/c03c1_reads.js`（新建，不动已发表工具；名册逐字节自检，`--mv-badlist` 挪一字节启动即抛）＋复算证人 `evidence/p5b78_witness.py`（W1..W10）＋变异电池 `p5b78_battery.py`＋验收 `p5b78_runs.sh`（七步）＋`p5b78_disasm.txt`／`p5b78_witness_out.txt`／`p5b78_battery_out.txt`／`p5b78_pin_witness.json`／`p5b78_checksums.txt`。
- **② 链1 静态名册**（不跑机器）＝真站 11（9 读站＋2 `inc` 写站）／操作数巧合 0／图外未判定 10／间接盲区 426（本批由总线通道兑现 1 条＝`ph$1fd7b sta ($4),Y` @page4_fill_shift，页 `$03` 整页填 0＝`$03c1,x` 与 `$03EE/$03E0` 记录的**初值来源**）。九个读站按决策形状分**三族**：甲族把 bit1 当相位位（R1 `ph$08c9f`→`beq` 换记录指针 `$29:$2A` 取 `$8CE7`/`$8CE3`；R2 `ph$08f5a`→`bne` 把换态实参 Y 从 `#$1C` 改 `#$1D`，四带零执行＝归属结论；R3 `ph$0ae5c`→`beq` 执行 `inc $43,X`＝动画 handler 路由索引自增）／乙族比较族 @hit_target_gate_b14b（R4/R5/R6 同构腿：先 `$03E0,Y` 与另一槽槽号比较当闸门，放行才 `cmp $03c1,X`，后果站做 `$0004` 标志整理）／丙族记录站 R7/R8/R9（无分支：`lda $03c1,Y` 原样 `sta $03ee,X`＋源槽号 `sta $03e0,X`＝三元组快照）。
- **③ 链2 总线恒等**（与站点钩互不 import 的第二条通道）四带全绿＝总线读 9346＝2641＋2×3342＋21、总线写 6705＝2×3342＋21、**钩外读／写 0／0**（逐笔回看反解未反解 0）⇒ 读侧名册在本观测带内没有漏站。
- **④ 链3 决策闭包**＝后果站到达≡全部静态入边实测之和（R1/R3/R5/R6 四带零违例，R5 含 `ph$1b1ca jsr $b1df` 直入中段这条外来入边，逐带 24/163/24/424 全等）；读数↔分支走向用**整体多重集恒等**（谓词从读数与比较对象独立重算，不吃 pc ⇒ NMI 抢占不影响）四带零违例；每槽值账本由写事件（inc＋页填充）单趟时间序重建，四带 `pre 不符 0／inc 数值不符 0／读数不符 0`。
- **⑤ 比较族三件事**（本批新增三条恒等）＝a) 比较读笔≡前置闸门 `bne` 的**不跳**笔（R5 四带 635=635；R6 125=125 且闸门另有 23 笔「跳」绕开比较），与静态上三条比较站入边只有落穿一条吻合；b) 比较现场自洽＝760 笔里 `A≡$03EE,Y` 直读 0 违例、`$03E0,Y≡被比较槽号` 0 违例（闸门不是摆设：它保证记录里存的槽号正是此刻要比较的槽）；c) 比较值来源闭合 741/741＝该槽最近一次记录；已证 spans 内 `$03EE/$03E0` 写手只有那三条记录站的 6 条 sta＋页填充⇒**闭合是名册级的**。记录站值流＝四带 196 笔配对，值或源槽不符 0、跨帧对 0。
- **⑥ 语义候选（可证伪，本批不升格）**＝`$03c1,x` 是每槽 8 位回绕计数器（写手只有两个 `inc` 站＋页填充，初值 0，带内值域 3..242 无钳位）；bit1 被三处**独立**消费，不构成"bit1 有唯一含义"；「记录站快照＋闸门」使比较语义候选为"该槽自上次记录以来是否推进"；`$03E0` 终值全在 0..3 与"存另一个槽的槽号"一致。
- **⑦ 交付与验收**＝全新跑 `bash evidence/p5b78_runs.sh` 末行 `ALL STEPS PASS`：四带各两跑 jsonl＋json 逐字节相同、工具侧四带 `FAILtags=[]`、证人两跑逐字节＋`FAILtags=[]`＋对 `p5b78_pin_witness.json` 零漂移＋与入库读数档逐字节、静态腿两跑相同、`input:` 钉档 8 件对本次产物复算全 SAME＋本批入库件 10 件 sha 全 SAME。电池 23 条（T 族改工具／S 族改事件流／W 族改证人副本）＝CAUGHT 19／REGISTER 1／THROW 1／VACUOUS 2／MISSED 0／BAD 0，`SRC 原件完整性＝未漂移`。
- **⑧ ★量具自纠十条**（证据文 §9，本批最值得复用的三条）＝**W7b 首版先建终态账本再回头解释历史读数**⇒179/14/490 笔来源假红，改单趟时间序后四带 100% 归最近记录（**账本必须与事件流同向**，否则"未归属"是量具的产物不是机器的性质）／**值账本键空间混用**（`ms` 事件 `ea` 是全址 `$03c1`、`rd/wr` 是掩码址 `$c1`）⇒页填充种子从未入账、W6/C6 对初值完全没牙，改一律低 8 位入账（电池 S08 为证人）／**证人 `--pin` 档无条件假红**＝`delta_top` 键是 int、`json.dumps` 落钉档时 int 键转 str ⇒ 内存钉档与钉档文件永不相等（症状＝四带判据全绿却报"钉档漂移"），修法是把键在建表时 str 化并加「钉档形状自洽（往返稳定）」守卫，电池 W01 为证人；教训＝**钉档必须先经 JSON 往返自洽**，否则假红一路传到验收第④步会被误读成"机器变了"（该守卫不在 S 族射程内，S 族只改事件流数据）。
- **⑨ ★负面证据（与结论同级入库）**＝比较**匹配腿四带 0 样本**（760 笔比较读里 `A==读数` 0 笔，`(读数−A) mod 256` 从不为 0）⇒比较族到底防什么／等什么**本批不知道**；R2/R4/R9 四带零执行；R5/R6 的 `beq` 跳腿、R2 两向、R4 五入边后果站全部单向或无对照；`$03EE/$03E0` 记录只在槽 0..3 流转，槽 4..6 终值仍是填充 0；带 0 的 19 笔比较值落在窗口起点之前（来源闭合仅 18/37）；图外 10 条＋间接盲区 425 条静态不可判定＝只说本带未见。
- **⑩ 本批不证明**＝不给 `$03c1,x` 任何玩法语义；不证 R2/R4/R9 永不执行；**不证 bit1 三处消费的因果性**（全批为观察＋计数恒等，未做定点干预，P5b10 干预规范尚未用于此地址族）；不给 `$0004|=#$02/#$04` 玩法语义；不证匹配腿行为；不证 `$03E0` 第二读者 `ph$08a86 lda $03e0,X` @slot_service_main_8a5d 的用途（开放项）。开放项另＝匹配腿触发条件（需能触发的带或定点干预）、R2/R4/R9 动态入口、图外 10 条（含 `ph$3f587 sta $03c2`／`ph$0467b sta $03c3` 两条写形态）宿主可达性、间接盲区其余 425 条落点。
- **⑪ 交领域线口径**：**可交**＝`$03c1,x` 是每槽 8 位回绕计数器（初值由页 `$03` 整页填充归零）；bit1 有三处独立消费者（记录指针／换态实参／`inc $43,x`）；比较族 760/760 满足「记录槽号＝被比较槽号」且受 `$03E0` 闸门控制；记录站三元组 (源槽号, 计数器快照) 196/196 同帧无失真。**不可交**＝比较匹配腿行为（0 样本）、bit1 因果性（未干预）、R2/R4/R9 动态语义、`$0004` 标志玩法含义、`$03c1,x` 玩法名称、任何状态转换结论；据此**不得**扩 `Game::tick()`，R-MOVE-1 的射程与验证边界不因本批改变。
- **⑫ 并行线**＝领域线（Bacon）最新 8e9dfdb／eb43fa7（P5c32 跨带干预读数登记成引用寄存器 `INTERVENTION_CONTRASTS`＋带 1/2/3 golden 退休触发器）、sabotage 最新 d0f2de6（P77o-b `$619A` flier-create 门 RNG 词）；本批对 `implementations/rust/**` 与 sabotage 区零改动零 stage。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、恒等式不当新事实、OBS≠绿、先证明规则再让 Rust 拥有规则。

## 第六十九段（本批＝P5b79 `hit_target_gate_b14b` 的进位 C：由什么决定、被谁消费；证据件远端 91d93fe，基线 origin/main c00f154＝sabotage P77w，取证线上一次＝P5b78 `c53fb82`）

- **① 本批只答一条问题**＝**`hit_target_gate_b14b`（phys `0x0b14b..0x0b20c`）每趟返回的进位 C 由什么决定，C 又被调用点怎样消费**。新量具 `tools/hitgate_carry.js`（新建，不动已发表工具；名册逐字节自检，`--mv-badlist` 挪一字节启动即抛；`--mv-label` 只改措辞）＋复算证人 `evidence/p79_witness.py`（W1..W11）＋变异电池 `evidence/p79_battery.py`＋验收 `evidence/p5b79_runs.sh`（七步）＋`p5b79_disasm.txt`／`p79_witness_out.txt`／`p79_battery_out.txt`／`p79_pin_witness.json`／`p5b79_checksums.txt`。
- **② 链1 静态名册**（不跑机器）＝声明 98 条（分支 22／比较读 3／`$0004` 写站 4／清位 1／出口 6），spans `[[45387,45580]]` 漏站 0；**`$0004` 复用面**＝全 PRG 已证 spans 内基址=`$0004` 的站 68 条分布在 **24 条例程**，本例程 spans 内 16 条且全在名册内 ⇒ 这是"低 3 位＝调用内累加器、不是跨例程持久标志"的地基（图外未判定 160 条／间接盲区 426 条）；出口三腿的 RTS 分别落在 `stream_advance_tail_b139` 与 `carry_stub_pair_b20c` ⇒ **三条腿全跨例程边界**，归属只能靠括号（C4 入口≡调用点≡收口，未闭合 0）。
- **③ ★新静态发现（本批不改 idiom，只登记）**＝`ph$0ad6b` 只是**同 bank** 指向 `log$b14b` 的唯一 JSR；bank7 `demo_record_match_f110` 内另有 5 条 `jsr $b14b`（`ph$1f112/$1f118/$1f11e/$1f124/$1f142`）运行期落在各自 bank 副本上，不是本体调用点；全 PRG phys 副本 16 份，前 16 字节与本体一致的只有 1 份 ⇒ idiom 文档"全 PRG 唯一站"措辞需限定为"同 bank 唯一"（开放项①）。动态侧独立复核同一件事＝四带 4967 趟**栈上返回址全部等于 `$0ad6d`**（JSR 压的是 PC−1，判据首版设 `$0ad6e` 被机器否证＝§9①）。
- **④ C 的来源**＝"本趟有没有给 `$0004` 低 3 位添过任何一位"：入口第一件事 `lda $0004/and #$f8/sta $0004` 清低 3 位，出口 `lda $0004/and #$7/beq $0b20e` ⇒ 低位仍全零走 `sec/rts`（C=1），落穿 `clc/rts`（C=0）。四带内被添的位只有 bit2（`ph$0b1e3`）与 bit1（`ph$0b204`）；bit0 只能由共享尾段 `ph$0b1ab` 置，那条站只有高槽支路能走到（四带 0 样本）。**同一字节两种角色并存**＝低 3 位是"本趟输出累加器"，bit4..7 是"进趟前输入条件"（`(v4&$90)==$90`／`(v4&$60)==$60` 三条高位闸门；电池 `T07_model_mask` 把高位先 `and #~$20` 再算，走向模型立刻红）。
- **⑤ C 的消费**＝换槽还是深处理本槽：调用点唯一 `ph$0ad6b jsr $b14b`@`object_scan_driver`，返回第一条就是 `ph$0ad6e bcs $0ad82`——C=1 ⇒ 跳到 `$0ad82`（`inc $1a`＝换下一个对象槽），本槽余下的 C=0 链（`jsr $ad9b`／`$b210`／`$adc6`／`ldy $19`／`lda $0043,Y`／`bpl`）一律不执行；C=0 ⇒ 落入该链。消费侧计数恒等 C10＝`$0ad82` 到达≡七条静态入边 taken 之和＋`ph$0ad80 bpl` 落穿（四带 8894/14246/18005/46089 全等）；C=0 链逐站对齐（带 0 `39/39/39→18/18`、带 1 `188→41`、带 2 `47→19`、带 3 `491→112`）。**链尾 `$0ad80` 是分支站不发 `arr`** ⇒ 恒等只能写成 `arr[$0ad7d]≡drv.taken[$0ad80]+drv.nottaken[$0ad80]`，照抄"两站到达数相等"会恒假红（§9⑩）。
- **⑥ 两条互不 import 的通道各证一次**＝模型通道（C5/C8/C11）只吃**入口现场**独立复算整条走向序列＋置位站序列＋出口腿＋C＋读写笔数，与实测逐笔比对（四带 4967 趟七类违例 0，对不上就判红打印现场）；观测通道（W6）吃 `set` 事件自带的 `pre/post`，不经任何模型直接由 RAM 导出 C（`post≡pre|掩码`、末笔 `post&7≡本趟位集合`、位集合为空≡`C==1`）；C5b 专证"路径内值被改"这句话＝一趟内三个比较站现场≡入口快照（四带 760 笔比较读违例 0，与 P5b78 的 760 笔同数互证）。
- **⑦ 四带读数**＝入口=调用点=收口 532/604/1304/2527 三三相等；`E20E(C=1)／E20C(C=0)`＝493/39、416/188、1257/47、2036/491（合计 4967 趟，C=1 占 4202＝84.6%）；STA 站命中 `0b1e3` 24/163/24/424、`0b204` 16/29/24/79；判据 C1..C11 四带全 PASS、`FAILtags=[]`、**`OBS=[]`**；证人 W1..W11 四带全 PASS。带独立性限制照旧＝`tape_advance_p1` 由 `tape_play1` 加 poke 构成，带 2 按半独立带记权重。
- **⑧ 交付与验收**＝全新跑 `bash evidence/p5b79_runs.sh` 末行 `ALL STEPS PASS`：量具自检（`--mv-badlist` 必抛＋`--mv-label` 必须既改变措辞又不改变任何判据结论与 OBS 条数＋工具 sha 对账）／四带各两跑 jsonl＋json＋pin 逐字节相同／工具侧四带 `FAILtags=[]`＋`OBS=[]`／证人两跑逐字节＋`p79_pin_witness.json` 零漂移＋与入库读数档逐字节／电池逐字节且无 MISSED／BAD＋静态腿两跑相同＋`input:` 钉档 4 件对本次产物复算全 SAME＋本批入库件 9 件 sha 全 SAME。事件流 jsonl（1..14 MB／带）不入库。电池 25 条＝**CAUGHT 20／REGISTER 1／VACUOUS 3／THROW 1／MISSED 0／BAD 0**，`SRC 原件＝未漂移`。**★交付口径勘正（本段提交前自查发现并修掉）**＝首版入库的 `p79_witness_out.txt` 是用**不带 `--pin`/`--pindump`** 的手工证人跑归档的，而验收第④步的 `cmp` 吃的是 runs.sh 自己那条**带**这两个开关的命令行 ⇒ 全新跑只多一行 `PASS 钉档零漂移`（全文唯一差异＝第 63 行，判据读数一字未动）⇒ 已按 runs.sh 的调用口径重归档并同步 `p5b79_checksums.txt`（新 sha `ef4d3ecd…`；证据文 §9⑭）。教训＝**入库读数档必须由验收脚本自己的那条命令行产生**，同一脚本手工再跑一遍不等于同号口径，否则第④步会在一堆完全正确的读数上假红，极易被误读成机器变了。
- **⑨ ★量具自纠十四条**（证据文 §9，最值得复用的四条）＝**JSR 压的是 PC−1**：`C3b` 首版判栈上返回址＝`$0ad6e`，被机器直接否证（4967 趟全等 `$0ad6d`）／**compiled 包裹里 `cur` 必须在 `orig()` 之前入栈**：入口钩包的是 idiom shell、`orig(c)` 跑完整趟，先跑后压 ⇒ NMI 嵌套与挂起括号的括号栈全部错位／**`Counter.update` 是"相加"不是"赋值"**：把已数过的 `cmp`/`bcs` 再 update 进去读数直接翻倍（带 0 比较读 37→74、bcs 532→1064）／**证人可以长得像有牙其实没牙**：W7 首版把三项断言写在 W6 的违例表里、自己只读一个恒零计数，只有电池 `S06_drop_clr` 能揭穿 ⇒ 断言挪进 `badClr` 并打印明细。另有 `exit` 事件 `ph` 首版是裸数字（与站点键口径不一致 ⇒ W4 永远比不中）、`Counter` 不能装 dict、分支站当到达站、头注承诺的 `--mv-label` 首版没实现等九条。
- **⑩ ★两条"空转变异"的教训（§9⑫）**＝`T03` 首版打在零执行站 `ph$0b1a5`（只有高槽段能走到，摘钩零后果）、`T06` 首版打在"取值刚好抵消"的带 0（低位非零的 6 趟全都顺带置位，stale 与真值同）⇒ 前者改打真执行的 `ph$0b1eb` 并**保留**零执行站那条作 `T03z`（VACUOUS 证人），后者改跑带 1。教训＝**空转的变异未必是没牙，也可能是样本选得让它没差别**。
- **⑪ ★负面证据七条（与结论同级入库）**＝高槽支路（`$1a≥4`）四带 **0 样本**（`$19/$1a` 直方只有 0,2/0,3/1,2/1,3）⇒ 整段（`$43,x` 与 `$6f/$66` 比较、`$044a,x`、`$ad93` 表两项、`$0034` 位测试、早退腿 `E149`、共享尾段 bit0）只有静态阅读；匹配腿四带 0 样本（760 笔比较读里 `A==被比较值` 0 笔）；四条腿单向无对照（`ph$0b155` 只跳，`0b1d3/0b1dd/0b1fe` 只不跳）；出口 stub 括号外执行 0 次（"跨例程复用"只是边界事实，本带无正例）；**"入口清位"的可观测后果只在带 1/带 3 有证人**（入口低位非零 6/40/6/116 趟，但"本趟不置位"即清与不清会算出不同结果的只有带 1＝37、带 3＝12，带 0/带 2 是 **0 趟**）；中断挂起括号 11/3/14/23 趟而**嵌套入口 0 次**（括号栈嵌套分支未受检验）；22 条分支站只有 8 条被四带执行过（低槽段＋判零出口），其余 14 条带内 0 次。
- **⑫ 本批不证明**＝不证高槽支路的任何动态行为也不证它永不执行；不证匹配腿（比较族到底"等"什么本批不知道）；不证 `$0004` bit3..7 的来源与写入者（C2 只统计复用面）；不证 C=0 链里 `jsr $ad9b`／`$b210`／`$adc6` 各自做什么（只证到达计数恒等）；不证低 3 位在另外 23 条例程里读的是同一语义；**未做定点干预**（P5b10 的 L3 干预规范尚未用于此地址族）；不给任何玩法语义（"命中／受击／锁定"这类词不进结论）。开放项七条＝idiom"全 PRG 唯一站"限定成同 bank 唯一并登记 bank7 那 5 条的真实落点、高槽支路需要能走到它的带或定点干预、匹配腿触发条件、bit0 支路动态入口、其余 15 份 phys 副本的字节差异、`exitOutside>0` 的正例、嵌套进本例程括号的正例。
- **⑬ 语义候选（可证伪，本批不升格）**＝候选一：低 3 位在"一次对象扫描"里充当**本次扫描的标记位**，C 是"这个对象这次有没有被标记"的汇总回答，调用点用它在"继续深处理本对象"与"直接换下一个对象"之间二选一；候选二：两条高位闸门是**成对的两类实体**各自的开关（一类以 `$1a` 为下标、一类以 `$19` 为下标），`$03e0/$03ee/$03c1` 是"记录槽号／记录值／槽计数器"（P5b78 已取的读侧事实）。两条都只由静态结构与带内计数支持，没有干预实验、没有任何玩法名称证据 ⇒ 留在候选层。
- **⑭ 交领域线口径**：**可交**（每条都有逐笔证人且都在四带内）＝每趟入口必清 `$0004` 低 3 位、低 3 位是**调用内**累加器不是跨例程持久标志；出口 C≡"本趟低 3 位是否被添过位"，带内被添的只有 bit2/bit1；调用点唯一（4967 趟栈上返回址全等 `$0ad6d`）且出口 C≡调用点 `bcs` 走向（逐笔配对 0 违例）；C=1 ⇒ 该对象槽跳过本轮后续深处理直接换槽，C=0 ⇒ 进入后续链（到达计数恒等）。**不可交**＝低 3 位／bit3..7 的玩法语义、高槽支路与匹配腿的任何动态结论、C=0 链内部行为、任何状态转换结论。据此**不得**扩 `Game::tick()`，R-MOVE-1 的射程与验证边界不因本批改变。
- **⑮ 并行线**＝领域线（Bacon）最新 `eb43fa7`（P5c32 跨带干预读数登记成引用寄存器 `INTERVENTION_CONTRASTS`）、sabotage 最新 `7715e57`（P77w 状态收编＝`Game` 从借用改成持有，四局三重启约 5,000 个帧边界跑在同一个 `Game` 上）；本批对 `implementations/rust/**` 与 sabotage 区零改动零 stage。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、恒等式不当新事实、OBS≠绿、先证明规则再让 Rust 拥有规则。
## 第七十段（本批＝P5b80 `jsr $b14b` 调用点的静态勘正：几条、有无"逐 bank 副本"；证据件远端 6653652，基线 origin/main ae26b29＝sabotage P77y，取证线上一次＝P5b79 `91d93fe`；9 个路径全在 doubledragon_js/workshop/**，逐文件 blob 比对 9/9 SAME）

- **① 本批只答一条问题**＝指向 `hit_target_gate_b14b` 本体（phys `0x0b14b..0x0b20c`，193 B）的**静态调用点究竟几条**，以及 P5b79 §2 登记的「bank7 另有 5 条 `jsr $b14b`／全 PRG phys 副本 16 份」站不站得住。纯静态不跑机器，动态读数一律引用 P5b79 不重复宣称。新量具 `tools/jsrb14b_static.js`（六链 S1..S6＋判据 C1..C10＋`--dump-pin`＋三个变异开关）＋验收 `evidence/p5b80_runs.sh`（四步）＋`p5b80_jsr_b14b.md`／`p5b80_battery_out.txt`／`p5b80_pin.json`／`p5b80_checksums.txt`；P5b79 侧两件同步修改＝`tools/hitgate_carry.js` 最小修＋`p5b79_hitgate_carry.md` 标注式勘正（原文一字不删）。
- **② 裁决＝「全 PRG 唯一站」成立且比 P5b79 以为的更强**＝机器码 `20 4b b1` 全 PRG（256 KB）命中**恰好 1 处**＝`ph$0ad6b jsr $b14b`@`object_scan_driver`（连 `4b b1` 字节对都只命中 1 处、非指令起点巧合 0），字节型名册与解码遍历名册两套独立推导互证（C1/C2/C3）。⇒ P5b79 建议的"同 bank 唯一"限定**应撤回**，idiom 原措辞无需改；开放项①⑤关闭。
- **③ bank7 那 5 条不是 jsr**＝`ph$1f112/$1f118/$1f11e/$1f124` 是 `beq`、`ph$1f142` 是 `bne`，全是 `demo_record_match_f110` 体内目标 `ph$1f14b` 的**相对分支**，不是调用（C5/C6 逐址现算＋五址逐址相同）。机理＝P5b79 的 `logTargetsTo()` 两个独立错误叠加：把一切分支目标（含非调用 beq/bne）计进调用点名册；用 `p2log` 逻辑名相等判归属，而**一个逻辑名由最多 16 个物理址共享**（奇 unit→$A000 窗口）。
- **④ 「副本 16 份」命名不成立**＝`p2log`==`$b14b` 的 16 个物理候选里与本体 **193 字节全文**一致的只有本体自己，其余 15 份**首字节即不同**（前缀一致 0 B）；"16"只是逻辑名碰撞数不是字节事实。16 份候选逐份宿主表已登记（本体在 unit5；`ph$1314b`＝`behave8_flip_rearm_b13c`、`ph$1b14b`＝`attract_record_gate_b127`、`ph$1f14b`＝`demo_record_match_f110` 各自是各自 bank 的代码，余 12 份图外）。
- **⑤ ★本批开工前的两条机理初判都被本批工具实测推翻**＝初判①「`&0xffff` 截断臆造出逻辑址」——`p2log` 只依赖 bit0..14，截断是恒等变换：已证 spans 内物理目标 ≥$10000 的 **1960 条**相对分支截断前后逐条核对 **0 条不同**（C9，判据首版写的就是初判断言"截断必然改变读数"，首跑即红——红掉的判据推翻的是我自己写的机理）；初判②「P5b79 比 16 字节才报出 16 份」——按 16 字节口径重跑同样只剩 1 份（C8＋电池 `partial16` VACUOUS 证人），原句「16 份副本、其中一致只有 1 份」本就自相矛盾，真正的错误顺序是**先按逻辑名碰撞命名"副本"再去比字节**。⇒ 常令口径：**站点判定必须用解码后的操作数／物理址目标（相对分支＝`p+2+rel` 不截断不换算）；禁止字符串包含比较，禁止用逻辑名相等判归属。**
- **⑥ 影响面界定（哪些结论受伤、哪些不伤）**＝P5b79 的 C1..C11、三条结论、四带读数、证人、电池**一字不动**——`CALLERS_SAMEBANK` 判据只收 same-pair 条目、全部判据不吃 json `callers` 字段；受污染的只是打印文本、json `callers`、证据文 §2 与开放项措辞。`hitgate_carry.js` 改后全套 `bash evidence/p5b79_runs.sh` 复跑仍 `ALL STEPS PASS`（四带两跑＋证人＋电池 25 条与入库读数档逐字节相同），只有工具 sha 与 md sha 两处同步进 `p5b79_checksums.txt`。p5b79 md 四处标注＝§1 口径①补"逻辑名相等不能判归属"、§2 ★块逐条勘正、§9 追加第 15 条（**判据不吃的字段也会把错误结论写进证据文**）、§11 开放项①⑤关闭。
- **⑦ 交付与验收**＝`bash evidence/p5b80_runs.sh` 四步末行 `ALL STEPS PASS`：BASE 两跑 stdout＋pin 逐字节＋与入库钉档逐字节／`FAILtags=[]` 且 `OBS=[]`／电池 9 条＝**CAUGHT 1（oldbranch→C3）／THROW 1（pinnumkey 数字键守卫）／VACUOUS 1（partial16 构造性空，登记不伪装）／REGISTER 6（逐条摘判据后全绿＝各命题唯一证人登记）**／登记 8 件 sha 全 SAME（含 P5b79 侧同步两件，防勘正半途而废）。
- **⑧ ★量具自纠六条**（证据文 §8，最值得复用的三条）＝**`ck()` 样本 0 旗标误传字符串 `"0"`（truthy）⇒ C6 被无声吞掉且 OBS 也不打印**——判据整个消失而全绿，本批隐蔽度最高，修法＝空旗标一律布尔＋新增判据首跑必须肉眼见到它的 PASS/FAIL 行；**C6 硬编码十进制常量本身就是错的**（写成 127762…＝`ph$1f312`，真实五址是 127250…），判据把地址写成十进制硬编码是事故面，改十六进制串比较并按首跑实测校正；**机理猜想可以写进判据，但必须允许机器否证它，否证后改判据、不改读数**。另有 JS 字符串嵌 ASCII 双引号 SyntaxError（文案引用一律全角「」）、`assertPinShape` 数字键守卫误伤数组下标（加 Array.isArray 豁免＋`--mv-pinnumkey` 注入验证守卫有牙）。
- **⑨ 本批不证明**＝不跑机器（`ph$0ad6b` 动态唯一性的证人仍是 P5b79 C3b 四带栈上返回址）；不给 `demo_record_match_f110` 那 5 条分支玩法语义（它们是该例程自己的控制流）；其余 15 份候选归属只到"各自 bank 自己的代码或图外数据"；截断恒等只在**当前静态对齐表**下成立，对齐表若变需重测；"16 个候选"不外推到其它逻辑名。开放两条＝`demo_record_match_f110` 本体宿主语义未取证；图外 12 份同名候选要不要在 idiom 统一登记一节防重蹈覆辙。
- **⑩ 并行线与纪律**＝领域线（Bacon）最新 `eb43fa7`（P5c32 引用寄存器）、sabotage 最新 `ae26b29`（P77y/P77z 系列＝设备读数入口、弹壳池宽度、术语补条、开场态收进域内）；本批对 `implementations/rust/**` 与 sabotage 区零改动零 stage。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、恒等式不当新事实、OBS≠绿、先证明规则再让 Rust 拥有规则。

## 第七十一段（本批＝P5b81 `hit_target_gate_b14b` 高槽支路的定点干预（在 `ph$0b155` 翻 C ⇒ 落穿高段）＝★翻位只绕开最外层那一次 `cpx`，高槽匹配腿与 `bit0` 站仍然一步没走到；证据件远端 cfa13b1，基线 origin/main `2a0b81c`＝sabotage P79a，取证线上一次＝P5b80 `6653652`；12 个路径全在 `doubledragon_js/workshop/**`）

- **① 本批只答一条问题**＝P5b79 开放项②③④里能被"最外层翻位"推动的那部分：`ldx $1a / cpx #$4 / bcc $0b1c4` 强制不跳之后，控制流停在高槽段的哪一条腿上、从哪个出口返回、C 是什么。手段＝P5b10 定下的 L3 定点干预（站内把 C 从 0 翻成 1，`orig` 之后还原），本批第一次用在这个地址族。新量具＝`tools/p81_hislot_intervene.js`（由 P5b79 的 `tools/hitgate_carry.js` 派生，基线逻辑一字未动，新增只有七处：IV 规格／`predict(st,forceHi)` 形参／`closeCall` 按 `bk.forceHi` 选模型／`ph$0b155` 干预钩／C12／S13／`pin.iv`）＋独立证人 `evidence/p81_witness.py`＋靶帧确定性选取 `evidence/p81_targets.py`＋电池 `evidence/p81_battery.py`。零规则落地＝不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表判据工具一字未动、sabotage 区零改动零 stage。
- **② ★主结论（负面证据与结论同级）**＝四带强制趟合计 **10085**（1136／1535／1716／5698）里：高槽匹配腿 `ph$0b19d B19D` **命中 0、连"走到这一判"都 0**，置 `bit0` 站 `ph$0b1ab` **命中 0** ⇒ **P5b79 开放项③④本批没有闭合**。落穿后的归宿分带＝带 0／带 3 的强制趟 **100% 由 leg1（`($044a,X ∧ $7f) == $19`）早退**，出口 `E149`＝SEC＝C=1；带 1＝leg1 643／leg3 892；带 2 是唯一落穿更远的带＝1444 早退＋**272 趟进到置位段**（出口 `E20E/1` 265、`E20C/0` 7，其中 `ph$0b1b9` 命中 7）。强制趟现场里 `$1a` 只有 2、3 两种（`($19,$1a)` 带 0/2/3 只有 `(0,3)/(0,2)`、带 1 只有 `(0,3)/(1,2)`；★带 1 的 leg1=643／leg3=892 恰与两组同值，只登记计数吻合不作因果），W0 另证基线天然 `$1a>=4` 括号四带为 0 ⇒ **翻位只绕开了最外层那一次比较，现场数据本身不支持走到 `$0b17d` 之后**。
- **③ 单变量约束逐趟直证（W3）**＝翻位现场 `preC=0→postC=1→restC=0` 四带全为 `c0>1>0`（无第二种）、`postStatus` 与 `preStatus` **只 bit0 不同**、还原后 `restStatus ≡ preStatus` 逐位相同、`orig` 后校验 `pc/sp` 仍在预期落穿点 ⇒ **窗口污染四带全 0**；反证（同入口现场不翻位＝低槽段模型）与强制观测"出口或 C 不同"的趟＝1136／1535／1444／1716 ⇒ 干预确有后果（W4），零 RAM 写。
- **④ 工具自身的惰性自证（新库与旧库同口径的证人）**＝不带 `--interv` 时 stdout／json／jsonl／pin 四件与 P5b79 归档同口径：**基线四带 jsonl 的 sha256 逐带等于 `evidence/p5b79_checksums.txt` 的 `input:` 四行**；惰性档（`--interv all --mv-inert`）四件逐字节≡基线；基线 stdout 不含 `[S13]`、json 不含 `iv` 字段。四带 `FAILtags=[]`、`OBS=[]`（样本 0 的 C5b／C11 降 OBS 不占退出码）。
- **⑤ 靶臂（同一括号四件套）**＝候选＝基线里天然走低槽段且从 `E20C`（C=0，本趟真置过位）返回的括号共 39 个，取第 1/5/25/125 个 ⇒ 帧 **3313／3421／3739**，iv 4 笔、越界 0、全 `E149/C=1`；W6a 到首个 iv 之前 2529 行的**唯一差异＝被干预那一笔 `B155` 走向行，且只差 `taken`/`c` 两字段**；W6b 基线走 `B1551`（跳低槽段）vs 靶臂 `B1550`（落穿）；W6c 该括号入口现场 `ent` 逐字段全同；W6d 靶臂该括号逐笔≡独立高段模型（`E149/C=1` 路径 `B1550,B15F0,B1630,B16C1`；同现场低段反证 `E20C/C=0` 路径 `B1551,B1CA0,B1D30,B1DD0,B1EB1,B20A0`）。
- **⑥ 两条通道分别验牙**＝工具侧判据 C12（iv≡强制趟≡高段出口＋观测首笔必为 `B1550`＋路径／出口／置位逐笔≡高段模型）与 C3b／C5／C7／C8／C9 全部按强制趟重算（带 0＝1136 笔逐笔，写手 post-PC 未归属 0）；证人独立抄写 `hi()`／`lo()`，不吃工具模型。电池 18 条＝`{"CAUGHT":14,"REGISTER":2,"THROW":1,"VACUOUS":1}`，无 MISSED／BAD：`T04 norestore`（翻位不还原）**只有证人抓得到**（红 W3，工具侧全绿）＝双通道必要性的正面实例；`T02 model-hilow` 只坏工具侧（证人自己抄模型）；`T03 inert` 按设计双绿＝恒等档不产牙；`W02 bit0_leg_invert` 构造性空变异的理由＝`bit0` 腿四带 0 样本，invert 不改变任何可观测量。
- **⑦ ★量具自纠六条（都改在工具／脚本，读数一字未动）**＝(1) **电池写穿 SRC 原件**：`clone()` 用符号链接复制事件流，变异写顺着链接改到了 `/tmp/p81_runs` 原件 ⇒ 复制前先断链，`p5b81_runs.sh` 第⑦步 grep `未漂移` 是兜底证人；(2) 证人 5 处对 `ent`/`exit` 裸解引用在 `--mv-dropexit` 一类变异档下抛 `str+int`／`None` ⇒ 加防护，负面样本判 VACUOUS 而不是让电池崩在半路；(3) **W6a 判据首版永远红**：`iv` 行排在 `orig` 之后 ⇒ 被干预那笔 `B155` 走向行天然落在"首个 iv 之前"的前缀里，正确判据＝前缀唯一差异＝那一笔且只差 `taken`/`c`（越界差异与字段越界分别计红）；(4) `--interv frames=12x` 首版被 `parseInt` 截断成 12 静默接受 ⇒ 帧号整项必须纯十进制或 `0x`，否则启动即抛（T08 是它的牙）；(5) `p5b81_runs.sh` 第①步补"与 `tools/hitgate_carry.js` 的 diff 逐字节≡`evidence/p81_tool_diff.txt`"派生关系证人，sha 对账在钉档缺失的引导期记 `NOTE` 跳过。 (6) **第⑧步首版静默退出**：期望串写 `sta $0004` 而本仓库反汇编器把零页打印成 `sta $4` ⇒ `grep` 失败后 `|| exit 1` 不带任何文案，验收跑"跑完但不宣布 `ALL STEPS PASS`"，本批靠末行才发现；已改成期望串取打印形态＋四站循环报缺哪一站＋失败必带文案。★教训＝**验收脚本每一步的失败分支都必须带文案**，否则"没通过"与"没跑完"无法区分。
- **⑧ 只登记不解释的窗口级计数**＝同一帧窗内本例程入口数由基线 532／604／1304／2527 涨到强制臂 1136／1535／1716／5698。方向与 P5b79 已证的"C=1 ⇒ 调用点 `bcs` 换下一个对象槽"一致，但本批没有逐帧归属，**不得当因果读**；带 2 那 272 趟／7 次 `ph$0b1b9` 同样不给语义。
- **⑨ 本批不证明**＝不证高槽段整体可达（只有 leg1／leg3 与仅带 2 的置位段有样本）；不证构造态下游等于任何真实运行状态（调用点读到 C=1 而机器其余部分仍是自然现场）；不证 `$1a>=4` 在别的带／关卡不会出现；不给玩法语义；不给 `$0004` bit3..7 来源。★开放项＝(a) 要走到 `B19D`／`ph$0b1ab` 需要更深的第二处干预（在 `ph$0b16c` 的 `cmp/beq` 上动手，clobber 面比翻标志位大，必须逐趟登记被改寄存器与还原）或找到天然 `$1a>=4` 的带；(b) `bit0` 站前置判据 `$0004 ∧ $a0 == $a0` 要求 bit7 与 bit5 同时置位，带内谁置这两位仍未归属；(c) 带 2 落穿后 272 趟进置位段而带 0/1/3 全 0 的现场差异未逐笔归属；(d) 出口 stub 括号外执行与中断嵌套进本例程括号仍 0 正例。
- **⑩ 交领域线口径**＝可交三条：最外层分派只有 `$1a<4 → 低槽段 / $1a>=4 → 高槽段` 且四带天然现场 `$1a` 只有 2/3（高槽段在自然运行里 0 样本，不得当常态路径）；高槽段内部第一道门 `($044a,X ∧ $7f) == $19` 直接把带 0／带 3 的全部强制趟挡回早退 SEC（C=1），不是坐标比较；`bit0` 在四带基线与全部强制趟里从未执行 ⇒ 把 `bit0` 当实体常态属性的模型缺证据。不可交＝高槽匹配语义、`bit0` 语义、构造态下游、入口数变化机理、任何状态转换结论。**据此不得扩 `Game::tick()`，R-MOVE-1 的射程与验证边界不因本批改变。**
- **⑪ 并行线与操作留痕**＝领域线（Bacon）最新 `eb43fa7`（P5c32 引用寄存器），sabotage 最新 `2a0b81c`（P79a）。tmux `apple-87`/`apple-128`（同一 group 的两个视图，会话本体 PID 1086655）输入队列里那条 **v7 转达消息始终没进模型上下文**（rollout `01a26990` 内 `转达 v7` 命中 0，`转达 v5/v6` 各 42），但它已被 v8 勘正取代且不再有投递价值：sabotage 线自 P77p（远端 `9528e24`）起 P78a／P78b／P79a 三批都用临时 worktree 法正常推送，`sabotage_commit_notes.md` 顶部 v8 头注明令"清单必须当批现采、`/tmp/sab_list_hint.txt` 禁止直接 go"。★共享区还有两份从未入库也无人引用的 P5b52 读数草稿（`evidence/p5b52_ivdiff_all.txt`／`p5b52_ivdiff_e5.txt`，12-12 生成，`grep` 全部 `.sh`/`.md` 零引用）＝留作它线自查，本批不 stage。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。本段纯追加、零删除。
## 第七十二段（本批＝领域线 P5c33：`R-FACE-1`＝一次属性向量处理器执行对领域只贡献**路由字节 `$0043+s`** 与**极角 `$030F+s`** 两件事，成员与时刻仍是调用方投的事件；10 路径全在 `implementations/rust/crates/games/double-dragon-ii/**` ＋ `specs/gamediff/README.md`，远端 tip 见段末；不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度、`implementations/js/**` 只读）

- **① 选型四条硬条件**＝(a) 与调用者无关／(b) 在盘 golden 可回放／(c) 不建模扫描器·间接跳转表·括号栈、不为规则发明 schedule／(d) 写代码前先把规则陈述＋一条可证伪变异落纸。淘汰三条并各写明挡在哪：三个筛选族（`hit_target_gate_b14b`／`obj_state_gate_b210`／六字段 state predicate）挡在 (c)＋P5b34 裁决；`R-PARAM-1` 装载守卫接进 `tick()` 挡在 (d)（**没有任何变异能打红它**——模型收不到第二次派发，因为派发不是它的状态）；记录装载器 `record8_load_recenter` 挡在 (b)（`dd2_record_domain_v1.jsonl` 是名册普查不是事件流）。负面结论与落地同级，已写进契约 ① 段。
- **② 落地形态**＝新模块 `src/mlayer.rs`（`Field{Route,Angle}`／`OffField` 五类／`Effect::classify`／`AttrEvent{Run,Unmodeled}`／`MotionLayer`＋`FaceCounts`）＋`Game::{mlayer, request_attr_run}`＋`tick()` 末一个 attribute 相位。规则八条（k12/k13 镜像、k16 `+$80`、k14 一次执行两笔写、k5/k6 与 k15 的读-改-写及其"仅当已为负"、k0 一笔不写、槽号由成员自己的 `$11`/`$12` 下标格选、域外写必须记账、`$0316..$040E` 是真地址但不是本模型的槽）。七条差分腿 L1..L7 全经 `request_attr_run`→`tick` 投递，判据一律读金标的机器词 `mcode`。
- **③ 门禁**＝442 → **456 passed／0 failed／1 ignored**（目标数不变：24 测试＋1 文档），增量＝`model_vs_trace` 5→10（＋5 条腿）与 `hitgate_grid` 10→19（＋9 条寄存器腿），其余 22 套件 0 变；`fmt --check` 净、`clippy --all-targets` warning 0。
- **④ ★相位挪位实测**＝把 attribute 相位从 `tick()` 末尾移到 `pad_latch.tick` 之前 ⇒ 全套 **447 passed／0 failed 一字不差**＝**相位次序在本批全部证人下不可观测**，故契约 ④-7 把它登记成未证性质（与 1544 行②段／1565 行 M12 同族），**没有**为它造次序断言。
- **⑤ 变异电池**＝见段末数字行；其中 C08 是接线证人（删 `run_pending` 里 `events_k0` 那行增量，只红 L1/L2 一条腿——该计数器第一版 0 处被读，按"没人消费就不算落地"本批才接进聚合断言），C18/C19 是两格**声明性空变异**（引用寄存器的散文与直方图顺序本来就不带证人，理由写在契约 ⑦ 段）。
- **⑥ P5b81 三条读数＝引用寄存器 `HIGHSLOT_PROBES`（四带 forced 合计 10,085，与 §4 总数写成断言）**：四带没有 forced-arm golden（连带 0 也没有）⇒ 按 P5c32 分家口径不进 `INTERVENTION_LEGS`。形状判据七类（带缺行／账不平／直方图不回到 forced 或出现 `>=4`／出现自然高段／`bit0` 站被执行／匹配腿被走到／深处站有命中却没过 deeper／无出处）；四类不可交做成字符串检查 `HIGHSLOT_BANNED_WORDS`（`means`／`so that`／`because`／`player`／`enemy`／`532`／`2527`），牙齿子断言要求语义句改写必须同时命中 `means`＋`enemy`。退休监视 `highslot_probe_golden_name` 命中 `hislot`／`forced` 而不命中出货的两份 hitgate golden；按 P5c24 口径写成**两个读者集合互为证人**，不是某一侧的单向能力。
- **⑦ 早前审查遗留三项收尾确认**（零代码改动）：M9 行为级单测在位且**只有它**红（`src/motion.rs:667`，契约 1563 行）；相位次序已降格为约定（1544／1565 行，本批 ④ 是同族第二条读数）；`21/65536` 覆盖事实与"grid 才是覆盖面证人"在 1532–1533／1539–1540 行并由 `tape_input_coverage_is_pinned` 钉住。CI `paths` 的 push(12 行)／pull_request(21 行) 两处均已含 `workshop/tapes/**`。
- **⑧ 本批不证明**＝`$0043` 的玩法含义（它只是动画 handler 路由索引，非运动标志位）、`$030F` 值→方向的映射、谁选成员及何时选、"模型是这两字段的唯一写手"（L3 实测 649 中／358 不中／17 无先验，**只许计数不许当 0 例外**）、`k14`/`k16` 实战带 0 笔＝覆盖缺口而非否证、相位次序。`R-MOVE-1`／`R-PARAM-1` 断言一字未改，`angle` 明确不接 `request_move`。
- **⑨ 操作留痕**＝(a) 远端事实只认 `git fetch && git ls-remote origin refs/heads/main`，临时 worktree 的 HEAD sha 不算入库证据；(b) `src/mlayer.rs` 是新模块，"每个 `src` 模块必须被登记"的完整性检查在**三处**各有一份清单（`tests/golden_audit.rs` 阈值 26→27、`tests/index_channel_audit.rs`、`tests/param_gap.rs`），第一版只补第一处 ⇒ 两条红，与取证线 P5b62 的"钉档↔命令行耦合"同族；(c) 电池 harness 的"变异体编译失败"判据首版用 `^error(:|[)` 误判——测试失败时 cargo 也打 `error: test failed, to rerun pass`，会**把真红读成"没红"**，现只认 `could not compile` 与 `error[Exxxx]`；(d) 电池被中断过一格，恢复靠 `copyfile`＋`sha256` 复核（`mlayer.rs` 确实留着变异体被检出并还原）；(e) 共享工作区里他人未推送改动（sabotage_*、js workshop、`implementations/rust/README.md`）零 stage。
- **⑩ 向取证线要的一环（不互抄中间结论）**＝L3 那 358 笔"模型写完到下次装载之间还有人写过角度"现在只是计数。P5b70/71 的 `$030F` 写事件流若能把这 358 笔按**写手站**归类（含 P5b73 的"θ 可回跳"样本），本侧就把 L3 从"计数腿"升成"归属腿"并保留差额口径；在此之前 `mlayer.rs` 的模块头只写"模型不是唯一写手"，不猜写手是谁。
- **⑪ 落地与复算**＝代码件远端 `1e2c52f`（父 `03708d8`，10 路径逐文件 blob 比对 10/10 SAME，基线＝领域线上一次 `eb43fa7`；新件 1 个＝`src/mlayer.rs` 498 行，余 9 个为改动件）；契约段＝`specs/gamediff/README.md` 的 **P5c33 ①..⑨**（同一笔提交内纯追加 156 行，远端 blob 与提交前 blob 的严格前缀关系已实测：332,198 字节 → 354,102 字节）。复算入口＝`cd implementations/rust && cargo test -p double-dragon-ii --offline --no-fail-fast`（456 passed／0 failed／1 ignored）＋`cargo fmt --check`＋`cargo clippy -p double-dragon-ii --all-targets`（warning 0）；变异电池与两格声明性空变异见契约 ⑦ 段。本段纯追加、零删除。

## 第七十三段（本批＝P5b82 配对扫描环 `object_scan_driver`（log $0ad20）每趟访问哪些 `($19,$1a)` 槽对、在哪条判定上被决定、由谁发起＝★`$1a>=4` 的槽对被大量访问（四带 64,988 对）但对 `jsr $b14b` 抵达 0，且这是静态定理不是采样运气；证据件远端 d1f3ec9，基线 origin/main `4f1ef51`＝sabotage P89a，取证线上一次＝P5b81 `cfa13b1`；9 个路径全在 `doubledragon_js/workshop/**`）

- **① 本批只答一条问题**＝P5b79 留下的「`$1a>=4` 的槽对是没被访问过，还是访问过但在更早判定上被决定」。本批不往 `$b14b` 内部再钻，改问环本身走到过哪里。新量具 `tools/p82_pairscan.js`（动态采样＋名册逐字节自检）＋独立证人 `evidence/p82_witness.py`（W0 从 ROM 字节独立定位类别表：读表编码 `b9 93 ad dd 93 ad` 全库唯一＋表前一字节 `rts` 自检 ⇒ `PRG 0xad93 ⇒ T=[0,1,2,2,3,3,3,3]`）＋变异电池 `evidence/p82_battery.py`＋九步复现 `evidence/p5b82_runs.sh`＋反汇编 `evidence/p5b82_disasm.txt`（`tools/dis_span.js` 现算）。零规则落地＝不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、golden／idiom／契约／已发表判据工具一字未动、sabotage 区零改动零 stage。
- **② ★主结论（答案＝「访问过，且前三腿一条都没拦」）**＝四带 published 读数：上游入口 787／1078／1793／4735（Σ8393）全部放行、bit3 挡住 0、早退 `rts` 0；外圈 3148／4312／7172／18940；槽对 8910／14275／18022／46157（Σ87364）；抵达 `jsr $b14b`＝532／604／1304／2527 **逐带≡P5b79 入库值**；`j>=4` 槽对 7040／10360／13868／33720（Σ64988）抵达内核 **0**。为何必然＝静态定理：表 `$ad93=[0,1,2,2,3,3,3,3]` 里值 3 只出现在索引 4..7 ⇒ `j>=4` 时 D46 需要 `j==1`（不成立）、D52 需要 `表[i]==表[j]`（不成立），实测「j>=4 被 D40/D46/D52 拦下」四带全 0 ⇒ 全部落进未建模区，由 D5B `object_state_predicate` 63,848／64,988＝98.2%、D60 `abs_delta_vs_four` 1,058、D69 `pair_table_ptr_gate` 82（仅带 2）决定换 `j`。
- **③ 负面证据与结论同级（四条）**＝(1) D40 四带单走向：现场 `$0034 bit6` 置位 0 对 ⇒ 无反证可对照，如实登记「本带无对照」而不是「门已证」；(2) bit3 门 8393 趟全放行＝只有正样本；(3) ★带 0 的「i≠1 恒成立」被带 1 否证＝带 1 直方 22 格全有 `g1_*`、`i=1` 槽对 3,631 对进了内圈 ⇒ `XCOMBOS=0,2|0,3|1,2|1,3` 是 P5b79 §8 的**四带并集**，带 0 单带只有 `0,2|0,3`；(4) `glo` 入口快照≡jsr 时刻（四带 `diff=0`）⇒ 否证「NMI 夹缝改写 `$19/$1a`」猜想。
- **④ 发起链**＝`ph$1fc74`（静态无入边＝间接派发，机理属 P5b11/12 射程）→ far wrap `jsr $8003` → `ph$08003 jmp $0ad00` → bit3 门 → 落穿 `$0ad20` 双层环；每趟栈上返回址≡`$fc7f`（8393 趟不符 0，证人 W1 拿 `wrap≡call`＋返回址当唯一证人，电池 S06／T09 验牙）。
- **⑤ 两通道分工与电池**＝工具侧 C1..C12 判据（含 C10 两条跨批对拍只在 published 族窗开庭）；证人 W0..W6 从事件流＋ROM 附件独立复算，不吃工具模型。电池 23 条＝`{"THROW":2,"REGISTER":5,"CAUGHT":14,"VACUOUS":1,"NOGRIP":1}` 无 MISSED／BAD：`T05/T06` 游标 `$1a`／`$19` 不上报＝工具 {C11,C5b/a}＋证人 W5 双通道同红；`T08` dropbr 有靶双红 vs `T08b` 无靶启动即抛（空变异反证档）；`W01` 证人把 D40 抄成看 bit5 **必须跑带 2**（带 0 bit5 零样本＝空变异，探档实测否证带 0 档）；`W03` 撤返回址校验＝判据型变异设计性无红，登记为不可抓（与 P5b81 MA12/14/15 同档），真证人改由 S06 承担。
- **⑥ 量具自纠（证据文 §9 共 25 条，摘六条要害）**＝(1) 证人首版对槽对做 O(n²) 查对 ⇒ 带 3 十分钟不返回，改集合查表后六秒；(2) 证人机器可读行首版只在非空时打印 ⇒ 电池把「rc=0 且全绿」读成崩溃；(3) `--mv-dropbr` 首版允许非分支站＝空变异，工具从此拒绝无靶开庭＋电池加 T08b 反证档；(4) 电池 SRC 原件快照首版对目录全量 ⇒ 与并行归档同目录时把别人在写的文件算成漂移、restore 自己拷自己 `SameFileError`，窄化成电池真正消费的两类文件；(5) 期望口径＝实测红集合写**判据短号**（`C8`），几条首版写成整句判据名永远对不上；(6) ★本批验收跑烧了三遍才过，三处都不在读数上＝②步窗口判据串写 `"window":"published` 而 JSON 打印形态是 `"window": "published-from"`（冒号后有逗号空格＋from=3227 带记 published-from）⇒ 改 `published` 族正则；九步首版**漏产 `$RUN/dd2_dump.nes`**（证人 W0 与电池都要这份 ROM 附件，此前只在 `/tmp/p82_runs` 里有）⇒ ①步补 `rom_image.js --restore` 现产，已实测与归档附件逐字节相同——**复现脚本必须自己产齐全部附件**，否则"能复算"只是那份 /tmp 目录还没被清掉的假象；电池归档件混进一行后台 harness 尾巴 `batt_rc=0` ⇒ ④步逐字节 cmp 在 4,399 字节处红，入库件从此只存工具原始输出。★教训沿 P5b81 ⑦(6)：判据串必须取打印形态、失败分支必带文案——三处失败都带了文案，每轮都能一轮定位。
- **⑦ 交领域线口径**＝可交三条：`j>=4` 槽对在带内大量存在（Σ64,988）但在观测带内没有任何抵达内核的路径 ⇒ 把高槽当常态匹配对象的模型缺证据；`j>=4` 的去向 98.2% 由状态谓词 `object_state_predicate` 决定，不是坐标比较；本环发起是间接派发（`ph$1fc74` 无静态入边），调度频率不由本环自己决定。不可交＝D60 的 1,058 对／D69 的 82 对归属、XCOMBOS 的玩法语义、`$0034` 各位来源。**据此不得扩 `Game::tick()`，R-MOVE-1 射程不因本批改变。**
- **⑧ 本批不证明＋开放项**＝不证 D5B／D60／D69 三条腿各自是独立因果闸门（只有自然样本计数，无定点干预）；不证 bit3 门会挡（带内 0 反例）；不证别的带／关卡没有天然 `j>=4` 抵达样本。开放＝(a) D69 只在带 2 出现 82 对的现场条件；(b) `$1a>=4` 在别的带是否出现；(c) 若要把 D5B 升成规则，需要 P5b10 式单变量干预＋同 `$43`／同 d 正反对照。
**⑨ 并行线与操作留痕**＝领域线（Bacon）最新 `1e58214`＝HANDOFF 第七十二段（其代码件 `1e2c52f`＝P5c33 落第一条运动层写入面规则 `R-FACE-1`：属性向量处理器对领域只贡献路由字节 `$0043+s` 与极角 `$030F+s`，456 门禁全绿＋电池 19 格 MISSED=0；他把 P5b81 三条读数登记成引用寄存器 `HIGHSLOT_PROBES`，本批 ②③④ 三条读数的可交口径即 ⑦ 段所列，超出部分他没接也不该接）；sabotage 最新 `4f1ef51`（P89a，无板 ride 前 1,046 帧上板复现）。Bacon 点名要取证线补的一环已记下＝L3 的 358 笔「模型写完到下次装载之间另有写手」目前只是计数，若用 P5b70/71 的 `$030F` 写事件流按写手站归类，他那侧把 L3 从计数腿升成归属腿＝**列为 P5b83 候选**。操作留痕＝(a) 远端事实只认 `git fetch && git ls-remote origin refs/heads/main`；(b) 验收脚本 `p5b82_runs.sh` 首版四处自纠全部改在脚本／归档自己身上（②步判据串没取打印形态／九步漏产 `dd2_dump.nes` 附件／电池归档混入 harness 行 `batt_rc=0`／⑤步钉档名找 `pin0.json` 而 ②步产 `pin_b0.json`），修一处红一处、每轮失败分支都带文案所以每轮都能一轮定位，第四轮端到端 `ALL STEPS PASS`（runs_rc=0）；(c) 证人／电池归档在量具定稿后用最终字节重生成（witness 优化版 6 秒跑完带 3），`p5b82_checksums.txt`＝8 入库件＋4 行 `input:` 钉 `/tmp/p82_runs/b{0..3}.jsonl` 的 sha256，⑧步对本次产物复算全 SAME；(d) 共享区他人未推送改动（`implementations/rust/**`、sabotage 区）零 stage，本批 9 路径逐文件 blob 比对 9/9 SAME。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。本段纯追加、零删除。
## 第七十四段（本批＝领域线 P5c34：`R-DIST-1`＝运动距离参数的**载体**——一格/槽、只有调用方投的写事件能改它、内核只读不消耗、写不受 `R-PARAM-1` 驻留门约束、越域记账、模型不持时钟；11 路径＝`implementations/rust/crates/games/double-dragon-ii/**` 10 件＋`specs/gamediff/README.md`；不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度/派发/扫描器/括号栈、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1` 断言一字未改、`implementations/js/**` 只读）

- **选型按「先答后写」做了两半**：(a)「装载守卫接 `tick()`」量出来是**负面结论**——带 0 全带只有 13 笔装载站写，按「同槽 `rw` 低 7 位改变＝驻留换段」切段（233 个已闭合段）后，含 ≥2 笔装载站写的段**只有 1 段**（slot 0，f3314 开段／f3353 换段，段内两笔＝f3315 的 `W0:ph$083b9:00>04@607` 紧跟 `W0:ph$083db:04>00@608`，不同站、同帧、首尾相接，与 P5b53 发表的装载站 post 谱 `{4:1}`/`{0:1}` 逐项吻合）⇒ 装成相位没有任何变异能打红它，(a) 不做。落的是同一把尺子量整个写入面得到的那条：640 笔写落在「本驻留已写过一次」之后且 640/640 全部生效 ⇒ 距离参数是**普通可覆盖状态量**（P5b71 ②／P5b72 ①），本批把它取成规则。(b)（`R-FACE-1` L3 升归属腿）等 P5b83 台账，未到不动；θ 一侧不落，理由＝`$030F,x` 写事件流不在任何在盘 tape（通道缺失，不是律不同），已回投取证线。
- **回投取证线一条已闭合的账**：A-7 的 `d==5` 在带 0 有主——d==5 的 113 笔内核读数全部归到 `ph$0826e`（该站带内写 10 笔，形态一律 `02>05`）；射程只到「是哪一笔写的」。
- **口径更正（我上一条消息里那句错了，已在本批 Rust 注释与契约里改准）**：`1620` 是「同槽重复入口数／引用窗口内的入口数」，不是「读到没被写碰过的字节数」。真读数分三层：1623 次入口逐笔都由投递时刻格子里的字节作答（0 不中）；其中 1620 次是同槽重复入口，**1458** 次读到与上次入口同值，**808** 次中间一笔写都没有；差的 650 次中间有写但写回同值（＝879 笔写里那 704 笔等值回写）。
- **一次挣来的语义**：把距离相位从 `tick()` 末尾搬到第一句，全套 467 条仍全绿 ⇒ 三相位次序仍是未证约定（契约那句不是谦辞）；但误做成「一个 tick 跑两遍相位」时 4 条腿立刻红 ⇒ `DistanceCells::last_reads()` 是**本相位**的答案、不是历史。这条已双向固化：正向断言进 D7，变异靶进电池（T7）。
- **门禁**：`cargo fmt --check` 干净；`cargo clippy --all-targets` 0 warning；`cargo test --offline --no-fail-fast` **456 → 467** passed（0 failed／1 ignored，24 suite＋doctest 0），增量只在 `tests/model_vs_trace.rs` 10→17（D1..D7）与 `tests/distance_channel_state.rs` 26→30（载体归属四条）。变异电池 **12 格：BASE=1 CAUGHT=10 VACUOUS=2 MISSED=0 BAD=0**，末轮全套 467/0，被改三件源文件 sha 全部还原（harness 纪律照 P5c33：`copyfile`＋`os.utime`、每格空自检硬断 `Compiling double-dragon-ii`、编译失败只认 `could not compile`／`error[Exxxx]`）。
- **结构证人的 (A)→(B) 变更不是绕开旧守卫**：`distance_cell_findings` 的模块表与两条判据一字未动（`motion`/`param` 至今没有距离格，本批之后依然成立）；新增 `distance_home_findings` 反着挡——`distcell` 必须有那张格子（缺席即红）且别处不许长出第二个家，夹具两条各抓一种，另有一条永久空变异（散文里写那张格子必须静默）。
- **本批自己的一处审计缺陷，落地前已修**（记下来是因为它会静默失效）：新写的 `distance_home_findings` 绑定名提取原先在冒号前就停下 ⇒ 结构体字段（`distance: [Option<u8>; …]`）的绑定名解析成空串，"载体不再持有那张格子"这一格永远不会红（只认 `let` 形态）。加 `trim_end_matches(':')` 修掉，并配一格变异（S2）钉住：这条如果哪天被"顺手清理"掉，S2 与"干净快照必须空发现"两条一起红。
- **段落落地基线**＝`52d6f73`（sabotage P92c，只动 `implementations/rust/docs/sabotage-domain-evaluation.md`，与本批写域无交集）。追加前重新 `git fetch`，实测远端 `HANDOFF.md` blob 与共享区文件逐字节相同（＝严格前缀关系成立，首失配字节不存在），本段直接追加其后，不走 `cp -a`。
- **⑦ 落地与复算**＝代码件远端 `17bb27e`（基线 `1fd544a`＝sabotage P92a，**11 路径逐文件 blob 比对 11/11 SAME**，新件 1 个＝`src/distcell.rs` 188 行，余 10 件为改动件）；契约段＝`specs/gamediff/README.md` 的 **P5c34 ①..⑩**（同一笔提交内纯追加 15,083 字节，严格前缀关系实测＝远端 354,102 → 本地 369,185，首失配字节不存在）。复算入口＝`cd implementations/rust && cargo test -p double-dragon-ii --offline --no-fail-fast`（467 passed／0 failed／1 ignored）＋`cargo fmt --check`＋`cargo clippy -p double-dragon-ii --all-targets`（warning 0）；电池 12 格与两格声明性空变异的逐格红腿见契约 ⑦ 段与 `log/battery_final.out`。本段纯追加、零删除。


## 第七十五段（本批＝P5b83 `$030F` 角度单元的写手归属＝把领域线 L3 那 358 笔「两次被建模写入之间有别的写手」逐站归名：27 个指令起始站／15 个已证例程，`na=0`、空区间=0、名册未归属=0；★决定现场值的只 5 个例程，`typepos_table_81b7` 一家 282/358＝78.8%；证据件远端 fed22a9，基线 origin/main 52d6f73，取证线上一次＝P5b82 `d1f3ec9`；10 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

**① 问题拆成三条独立账**（不把「找到写手」当成「解释完运动」）＝(a) 谁在这两次建模写之间动了这一格；(b) 现场那个值是谁**最后**定的；(c) 采集通道自己可不可信。答：(a) 27 站／15 例程，全通道 52 站名册覆盖 52/52；(b) 只 5 个例程（`typepos_table_81b7` 282／`flip_setter_net_b23c` 55／`behave_main_a994` 17／`sub_geom_band_b075` 3／`facing_store_pos_b0ab` 1）⇒ **358 这个数字主要出自装载侧不是运动侧**；(c) 五层证人＋18 格电池。

**② 量具**＝`tools/p83_anglewrites.js`（由领域线 `tools/rowhandler.js` 派生，会话机制 `[E]/[X]/[CONT]/[XABAND]/[INT]/[D]` 与八个站钩一字未动，只加 `[W]`（`$030F..$0316` 总线写＋post-PC 回看 1..4 字节按寻址形态复算**指令起始址**，`na` 单列；每笔带真实会话 k 与深度）＋`[E]` 的 `ang` 14 字节快照＋meta 换名）。三带共 12,188 笔 `[W]`（3,852/4,359/3,977），**`na` 全通道 0 笔**；`pokes` 走 `m[a]=v` 不经 `bus.write` ⇒ 种植写天然不入流。

**③ 五层证人（两条独立流是同一站点流的确定性重放，不是两套近似实现）**＝W1 条数与逐带 k 直方逐项同（109/281/634，中断站 0/2/0）；W2 有序 zip 逐位 `(frame,k)` 1,024/1,024 零错位；W3 十字段 `adv/st/sp/xtgt/head/p29/p2a/p2b/p2c/pg/saddr` 零失配；W4 他 `inp` 的 `cv7==我 ang[x11]`、`cv6==我 ang[x12]`、`x11/x12/f0f` 同 ⇒ **角度单元＝`$030F+x11` 由两条通道对出来，不靠 `meta.cvSlots` 标签名**（实测 index6↔`x12`／index7↔`x11` 与标签顺序不同）；W5 写面数逐位同（总 234≡`head.sum.faceSites`）。★**勘正**：他的 `xsite` 对非 k0 行也记 `"rts@k0"`，**不是站点指纹**，首版按它做双射因此对不上。

**④ L3 三计数独立复算逐带命中**＝(54,49,6)／(176,99,6)／(419,210,5)，总 **(649,358,17)**≡领域线 `TOTAL`；⑥步还从 `implementations/rust/…/tests/model_vs_trace.rs` **现读** `PER_TAPE/TOTAL` 对账（读不到就红，不退化成"我自己抄的数"）。★**同值写口径被数据逼出**：k12/k13 判据行 309 站每站恰写自己那一格一笔，其中 **144 笔 `post==pre`**；把同值写当"没写"则总三计数变 (571,419,34) ⇒ 领域线模型是**总线写口径**不是"值变化口径"，其差即他 `head.sum.sameEscape=144`。电池 `samevalapply` 钉住方向。

**⑤ 归属与值链**＝358 行窗口内共 7,247 笔对该格写（多笔窗口 330；站外 7,243／站内 4，那 4 笔是别的 k12 会话写到我这格）；比归属更强的一条＝**1,007 个有 prior 的判据行里窗口非空的 470 个，470/470 都是「区间最后一笔 `post`＝入口现场值」**，match 行另有 537 个窗口干净。

**⑥ 负面证据与两条 NOGRIP（口径边界，不是缺陷）**＝`k` 直方无 `k14/k16` ⇒ `$12` 侧支路「本三带不启用」有证人（≠不存在）；`dupsame` 实测删窗口里较早那笔**同值**写仍绿 ⇒ 值链只钉最后一笔，**同值折叠不可见**；`winopen` 实测开下界后全体统计位移但仍不红 ⇒ 下界开闭没牙（判定不变的原因明确：值链看最后一笔，模型自己那笔在最前）。

**⑦ 电池 18 格＝`BASE1/CAUGHT8/REGISTER2/VACUOUS2/NOGRIP2/THROW3`，`BAD/MISSED=0`**＝CAUGHT `dropw/droprow/swapframe/angpoison/cvpoison/samevalapply/nastric/hix`；REGISTER＝`cvpoison` 摘 W4 腿**转绿**（W4 是唯一承重腿）、`angpoison` 摘 W4 腿**仍红**（三计数腿冗余）——两条腿的分工是被测出来的不是声明的；THROW＝live golden 缺文件／roster 坏 JSON／名册工具缺参三处启动即抛（不静默返 0）。

**⑧ 量具自纠十条**（证据文 §7）＝(1) `xsite` 不是指纹；(2) `cv` 下标与标签顺序不一致，只按互校取格；(3) 首版把 `cur/anchor/ws` 三带共用 ⇒ 各带 `s` 从 0 重起造出 (650,366,8) 假读数＋8 个假"空区间"，**带隔离**（同他每带一个 `Game::default()`）后逐项命中；(4) 全部窗口写(14,747) 与 mismatch 窗口写(7,247) 一开始混成一个数；(5) `nastric` 首版抹窗口外那笔 ⇒ 变异自己没牙；(6) 判据／电池抬头印了运行目录 ⇒ 归档跨目录必然逐字节不同，且电池只认 `--src` 不认 `P83_SRC` 会**静默跑成缺省目录**；(7) `winopen` 预期 VACUOUS 实测 NOGRIP，归类按实测改；(8) `p83_roster.js` 首版 stderr 汇总行误用 `.replace` ⇒ `ERR_UNKNOWN_ENCODING` 崩；(9) 电池 VACUOUS 判据要求"stdout 逐字节同"时被档名回显行卡住 ⇒ 改比"读数本体"；(10) `runs.sh` ⑥步 `RUSTTEST` 少算一级 `../` ⇒ 守卫当场红并带文案。

**⑨ 并行线与操作留痕**＝领域线（Bacon）最新 P5c33＝HANDOFF 第七十二段（`R-FACE-1`）；本批台账已回给他（要求：别把 15 个例程塞进 `mlayer`，本批只答"谁写的"不答"为什么写这个值"；并在 L3 注释补"总线写口径含 144 笔同值写"一句）。sabotage 与本批零交集、零 stage（`git diff --cached` 命中 0），10 路径逐文件 blob 比对 10/10 SAME。`evidence/p5b83_checksums.txt`＝9 入库件＋9 行 `input:`（三带现产事件流 sha／live golden／三条带本体／领域线测试文件 sha）。验收九步端到端 `ALL STEPS PASS`（`bash evidence/p5b83_runs.sh <目录>`，②步两跑逐字节同，④⑤步与入库件逐字节同）。**交领域线口径**＝358 笔归属已闭合，但"升 L3 归属腿"只到"谁写的"这一层；要往下走需要各装载例程的装载条件取证，不构成任何运动派发结论。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

- **跨线字钉漂移留痕（不改变任何读数）**＝`evidence/p5b83_checksums.txt` 第八条 `input:` 钉的是 `implementations/rust/crates/games/double-dragon-ii/tests/model_vs_trace.rs` 的**采集时字节** `b6e2af3b5bd6…`；领域线后续提交已把该文件换成 `efa821462b34…`（本批收尾时 `git show origin/main:…` 实测），而 ⑥步在现跑验收里仍 PASS ⇒ 跨语言证人是 `PER_TAPE`/`TOTAL` 的**常数读数**，那条 `input:` 只作出处留痕，不要求与远端字节相等，也不因领域线正常提交而变红。

---

## 第七十六段（本批＝P5b84 装载腿取证＝θ 的来路逐站归属：`$E2,x&$0F →表$8705→ $042C,x →表$81EC→ $030F,x`，九站全归属／`na=0`／未登记站写=0；★门只管两站——第三站 `ph$18283` 无门，带 3 有 656 笔 `y==0` 直写 θ=0；★跨工具恒等 p83 `ph$181bd` ≡ 本批 `[D]`＝1935/1454/1030；证据件远端 `aa90505`，基线 origin/main `112f980`，取证线上一次＝P5b83 `fed22a9`；电池 37 格 `BAD/MISSED=0`；量具自纠十三条；验收九步 ALL STEPS PASS rc=0；10 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

**P5b84＝装载腿取证：`typepos_table_81b7` 里 `LDY $042C,X` 的那个 Y 从哪来、什么条件决定装载**（纯取证，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动零 stage、golden／idiom／契约／通道四件一字未动）。

- **静态链（逐字节复核）**：装载站 `ph$186df slot_script_index_86df`＝`LDX $3B / LDA $E2,X / AND #$0F / TAY / LDA $8705,Y / STA $042C,X`，其静态唯一 xref＝跳板 `ph$18081 far_vector_trampoline_8081`；装载例程 `ph$181b7` 有三处 JSR 站（`ph$1816f`／`ph$18180`／`ph$18283`）；门是 `ph$18169 BEQ`／`ph$18179 BNE` 两条分支，读的就是同一条 `$042C,x`。⇒ **θ 链路** `$E2,x&$0F →表$8705→ $042C,x →表$81EC→ $030F,x`（表字节已随 meta 行入档，可复算）。
- **动态读数（三带 tape_advL4 11200／tape_play_l12 13200／tape_2p 11000，两跑逐字节同）**：W=30568（own 14288）R=C=E=D=4419 G=6044 N=6371 K=14288 S=3374；反解未决 0／名册未覆盖写手 0／未登记站写 0；九站全归属（含异 bank 的 `ph$08a97 dec $0432,X @slot_service_main_8a5d` 与间址别名 `ph$1fd7b sta ($4),Y`）；L2 值源独立复算不符 0；L4 读时刻 `y==现场==最近写入 且 gap==0` 违例 0。
- **★跨工具独立证人（本批最强外部锚）**：P5b83 那套独立挂点采到的 `ph$181bd` 写笔数 1935／1454／1030 ≡ 本批 `[D]` 笔数，逐带相等；两套量具没有共同计数器。
- **★门只管两站，不管三站**（新判据 L3 C→R 咬合）：两个门控站（`ph$1816f`／`ph$18180`）带内 y==0 违例 0 笔；无门的第三站 `ph$18283 typepos_jsr_stub_8283` 在 tape_2p 里有 656 笔 y==0 直接写 `$030F,x=0` ⇒ 「门＝`$042C,x` 非零」这句结论的作用域不含第三站。θ 落格值为 0 的 942 笔拆得开＝y==0（表 `$8705` 零条目）656 ＋ y==1（表 `$81EC[1]=0x00`）286。
- **★量具自纠十三条**（证据文 §7）：①`sta $042c,X` 误归 scalar；②编译态分支后 `cpu.pc` 不更新⇒改门后路径钩推 taken；③帧切片切开 handler；④名册 `--in` 参数守卫；⑤判据 O(n²) 配对跑死；⑥θ 腿与 d 腿分开；⑦**`[I]` 中断入口不能当跨帧配对证人**（实测 R@ic…727→D@ic…729→I@ic…730，NMI 在下一轮才取）⇒ 新增 `[B]` 帧边界切段证人（`ours.frame()` 返回时仍有在途 `[R]` 才发），三带读数 2/0/0 与「跨帧配对 2/0/0」逐带相等，原口径作废；⑧**判据崩了不算红**（未归属站让站点表 `NAME[st]` KeyError）⇒ 打印改 `.get`＋电池把「rc≠0 无 FAIL 行」单列；⑨**名册同源性**：名册由事件流派生，`--mv-calleroff` 改发起方后新名册照收、L5 照绿 ⇒ 补 `calleroff-pinned`（用入库名册跑判据必红）＋真正的闸在验收第④步名册逐字节对拍；⑩**采集器与判据的名册不对称**：异 bank 站 `ph$08a97 dec $0432,X @slot_service_main_8a5d` 只有判据登记、采集器没登记 ⇒ 采集器按带报「未登记站写 4／0／2 笔」而合并名册遮住了缺口；验收跑第②步新加的 per-band `unknown==0` 门槛抓到它（教训＝合并门槛与 per-band 门槛不是同一道闸）；⑪注入方式分两种（删行只验 L0 序号洞，其余「行在桶不在」，否则 L0 的洞抢走本该属于该腿的红因）。⑫**验收第⑤步计数器口径过松**（`grep -c '≡ 本批 [D]='` 把每带读数头行与 PASS 断言行一起数成 6 条）⇒ 只数 `^PASS \[…\] X 跨工具证人`＋补 per-band 存在性检查（只数条数挡不住同一带重复计三条）。⑬`--reuse` 档把复用汇总档的名字找错（找 `$t.log`，实际档名 `sum_*.txt`）⇒ ⑦步缺件被误报成「[B] 分布变了」；现缺件即 fail。
- **电池 37 格**＝BASE1／CAUGHT19／REGISTER8／VACUOUS4／NOGRIP2／THROW3，BAD=0。四格 VACUOUS 各写明为什么看不见：`nounk`（带内本无未登记站）／`gateflip``pathflip`（门后路径唯一观察者就是 `[N]`，JS 侧没有第二个观察者可对照）／`dropstation`（判据按 idiom 名册重算名字，不采信工具的 `ST_KEYS` 成员判定）；两格 `tblpoison-nol2`／`tblpoison-nopred` 是冗余对（L2 值源律有两条独立腿，摘任一条另一条都红）。
- **本批不证明**：θ 只覆盖 slot0（带 1/2）与 slot0+slot1（带 3）；三带内入口物理段恒 `ph$181b7`（bank12），异 bank 同逻辑址无样本；`$042E/$0430/$0432` 只归属不给语义；`$E2,x` 状态字节自身的来源与状态机不在本批；装载站带内唯一发起方＝跳板 `ph$18081` 只是带内事实；L5 不能自证（见⑨）。
- **交领域线（Bacon）**：可落的是一条装载律 `$E2,x&$0F→$042C,x→$030F,x` 及其作用域（门只约束两站），别把装载站做成 Rust 侧扫描器／跳表模拟；θ=0 有两种来路（表 `$8705` 零条目 ⇒ y=0；表 `$81EC` 零条目 ⇒ y≠0 但 θ=0），领域侧要用「θ 有效」作条件时必须先说是哪一种。另转达：工作区级 `cargo fmt --check` 红在三处 `crates/games/sabotage-semantic/src/domain_survival_bot_tests.rs`，不属 dd2 写域。
- **复现**＝`bash evidence/p5b84_runs.sh`（九步；缺省现产约 20 分钟，`--reuse` 档跳过现产仍按 `input:` 钉值验 sha）。九步全 PASS＋名册／判据／电池三件与入库逐字节 SAME。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第七十七段（本批＝P5b85 状态字节 `$E2,x` 写手账＝窗口 `$00E2..$00E8` 三链分立闭合（谁写／值从哪来／读侧是否新鲜）：三带 15 站全归属、五闸全 0、own 腿由 `oam_shadow_merge` 尾部 `sty $e2,X` 独占且值＝上一拍 `$e0,x` 快照；★跨工具 X 两条腿（(帧,ic) 重放＋邻指令对拍）2828/3530/7930 笔零不符；证据件远端 `f7ddc35`，基线 origin/main `4260d51`，取证线上一次＝P5b84 `aa90505`；电池 24 格 `BAD/MISSED=0`；量具自纠八条；验收九步 ALL STEPS PASS rc=0；13 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

**P5b85＝`$E2,x` 的写手账**（纯取证，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动零 stage、golden／idiom／契约／通道四件一字未动）。
题面来自 P5b84 §9 第 4 条：θ 的来路上一批已接到 `$E2,x&$0F→表$8705→$042C,x`，但「`$E2,x` 自身由谁写、值从哪来、读侧读到的是不是新鲜值」第七十六段以前没有任何一批记过。三条链各自成证，互不背书。

- **链1 到达名册**：静态 `tools/p85_e2_static.js` 扫全镜像 262144 字节（窗口 `$e0..$f0`）＝写手 569／读手 501／SUSPECT 0，W1 20713、W3 457 不进结论；基址 `$e2` 的 X 变址读手 13 站逐站列表进证据文 §3。动态 `tools/p85_e2_writes.js`（schema `dd2-e2-writes/v2`，`bus.write` 钩＋写手指令起始址回看反解＋装填时刻证人 `[L]`＋读时刻 `[R]`）三带 11200/13200/11000 帧：`[W]` 27400/32816/29660、own 15914/18484/13670、`[R]` 18769/22133/21600，三带写手站集合相同（15 站），五道闭合闸 `unknownN`／`unres`／`predBad`／`capStale`／`noFreshPath` 三带全 0。
- **链2 值侧**：判据 `evidence/p85_attribute.py` 自己写一遍值源模型（MODEL 表 16 站），逐笔独立复算、**不采信**采集器的 `pred`，两套预测逐笔相符、缺口 0。
- **链3 读时刻**：判据按流重放每格「最近一笔写」，与 `[R]` 自带 `lastW/lastV/gap` 逐项对，三带 `gap≠0`＝0、`rdNowrite`＝0（窗口内没有一格是「自开机没写过就被读」）；恒等 `[R]@ph$1fd96 == own [W]` 三带逐项成立。
- **★own 腿正主语义**：`$E2/$E3` 由 `oam_shadow_merge` 尾部两圈循环独占（`ph$1fd91 LDX #$1 / ph$1fd93 LDA $E0,X / TAY / EOR $E2,X / AND $E0,X / STA $E0,X / ph$1fd9c STY $E2,X / DEX / BPL`）。三句话：① 写入值＝`ph$1fd93` 那一次 `LDA $E0,X` 带进来的字节（`[L]` 逐笔复算 48068 笔全中）；② 写手是 `STY`，写时刻的 A 不一定等于 Y（advL4 3/2676 笔 `A≠Y`、同 3 笔写时刻 `$E0,X` 也已变），⇒ 值链只能按**装填时刻**算；③ `X` 只取 1/0 ⇒ own 只覆盖 `$E2/$E3` 两格，一格一槽（1P/2P），`$E4..$E8` 是摄像机／PPU 遮罩／复位序列另一套语义，不得当同一变量的不同槽位。
- **执行节奏（负面证据）**：own 写只在部分帧发生（带 1 是 7957/11200 帧），执行到的帧必写两笔（s0+s1）。「每帧刷新输入快照」这个默认假设与这条已证事实冲突；为什么是部分帧属调度层（P5b10..12 逻辑 tick 线），本批不解释。
- **标量腿与共享尾**：`$E4..$E8` 九站（`sta/stx` 立即数、现场 X、`lda $00d0` 搬运、`lda #$ef; sec; sbc $2a`、`ora #$18`）逐笔有模型；`sta $e8` 是多 helper 共享尾，入边不手写表而由采集器在 **phys 空间**扫「以该 STA 为落点的 `jmp abs`／相对分支＋顺序落空」推导，名册外假命中记 `dataHit`（`ph$1fce7` 入边 6／假命中 445）；假码一例记档（`ph$1dedb` 的 `bne ph$1dedd` 是 `lda $00d0` 第三字节错位）。
- **别名腿唯一**：`ph$1f679 sta $00dc,X @zp_dc_clear_f675`，X≥6 越进窗口，三带各 2 笔、值恒 0；消抖别名腿 `ph$1fde8 sta $e0,X` 三带都没落进窗口。数组归属只认「写指令自己的基址＋变址寄存器」，这两类一律不进 own 计数。
- **★跨工具证人（X 腿）两条**：p84 的装载腿流是另一套挂点。X1＝按 (帧, ic) 全局序重放本批 `[W]`，取 p84 `[K]` 快照那一刻的格子现值比 `e2` ⇒ 2828/3530/7930 笔零不符；X2＝p84 `[K]@ph$186df`（`ldx $3b`）与本批 `[R]@ph$186e1`（`lda $e2,x`）是相邻两条指令读同一格 ⇒ (帧,槽) 集合双向恒等、配对唯一、取值全等。带 1 有 2 例两挂点 ic 间隔是 508/1067＝那两条指令之间进过一次中断，只作 OBS。三带 `ylet_*.jsonl` 的 sha 与 `p5b84_checksums.txt` 钉值逐字相同＝两批之间 P5b84 的采集器与带子都没漂移。
- **量具自纠八条**（证据文 §8）：①没喂手柄 ⇒ 整带停在吸引画面（上一轮「12 读站零命中」是假阴性）；②`doc.pokes[].writes` 是 `[[a,v],…]` 且首版没 `m[a]=v`；③首版 `frame` 从不推进；④`$E8` 是共享尾 ⇒ 单前驱值模型必误判，改 phys 空间静态推导入边；⑤own 值链只能按装填时刻算 ⇒ 新增 `[L]`；⑥首版三站无名册致 advL4 11385 笔 `unknown`，补模型后三带 0（`unknown` 口径保持「意料之外的站」，不许拿「那是另一套语义」当免检理由）；⑦判据把「尾集合越界」与「装填证人缺席」记同一桶 ⇒ 拆两条独立命题，chan 归属散在两条腿 ⇒ 合并；⑧**X 腿首版拿 p84 的 `slot` 当 `$E2,x` 的 `x` 用，比对 9269 笔假失配 3604**：p84 的 `[W]` 行 `slot=addr−$42C` 是 `$042C,x` 数组下标而 `e2=m[$e2+cpu.x]`，在 `ph$1fd7b sta ($4),Y`／`ph$1ee59` 这类站上两者根本不相等，只有 `[K]` 行满足 `slot==cpu.x 且 e2==m[$e2+slot]` ⇒ 改成只取 `[K]` 并补 X2，三带全中。教训＝跨工具比对先证明两侧字段是同一个索引空间，再谈数值一致。
- **静态坑（要记住的那一条）**：`selector_static` 的 `p2log` 是 boot 期映射 —— `ph$1fd96` 那一段 p2log 给 `$BD96`，运行期在 `$E000` 窗口被执行。按逻辑址做的跨段比较会整批漏项，与 `$81CA/$181CA` 那次 bank 混淆同类；共享尾入边推导全部在 phys 空间判定就是为绕开它。
- **电池 24 格**＝BASE1／CAUGHT16／REGISTER5／VACUOUS2，`BAD/MISSED=0`。本批两处口径修正：`tailpoison` 的期望关键词跟着自纠⑦的拆桶改成「名册入边的变换集合」（首版仍挂「值源独立复算」＝BAD，红因其实是对的、断言是旧的）；验收第⑤步恒等腿计数从「总数=3」改成「逐带条数相等且 >0」（X 腿有多条子命题，只数总数挡不住同带重复计）。
- **本批不证明**：`$E2,x` 的位语义（哪个位是上/下/左/右/攻击，要靠表 `$8705` 与 handler 侧行为取证）；`$E0/$E1` 自身的写入来源（`sta $e0,X` 落窗口外）；own 腿为什么只在部分帧执行；三带之外读站集合是否不变（§3 那张「三带都没跑」的 7 站表是负面证据不是全称命题）；`$E4..$E8` 的 PPU／摄像机语义；X 腿覆盖面＝装载腿真正跑到的 (帧,槽)（带 1／带 2 只 slot0，2p 带 slot0+slot1），不是 p84 全流逐事件。
- **交领域线（Bacon）五条已证事实**（证据文 §10）：① 一格一槽的手柄状态字节只有 `$E2`（1P）／`$E3`（2P）；② `$E2,x`＝上一拍 `$E0,x` 快照，`$E0,x` 已被更新成「旧快照 & ~上一拍 stable」，用领域话讲前者是「上一拍稳定值」、后者是「这一拍新出现的位」；③ 该更新只在部分帧发生，执行到的帧必同时更新两格；④ `$E2,x&$0F→$8705→$042C,x` 读侧新鲜度已证（最近一笔、中间零改写）；⑤ 装载腿在 2p 带对两槽都跑（各 3965 笔），单带只跑 slot0。三条边界：`$E2` 在 bank13/14 的记录流里被复用成标量，不要当成纯手柄态；不许把装载站／扫描器／跳表搬进 Rust；`Game::tick()` 不连。
- **复现**＝`bash evidence/p5b85_runs.sh`（九步；缺省现产约 20 分钟，`--reuse` 档跳过现产仍按 `input:` 钉值验 sha）。九步全 PASS＋名册／判据／电池三件与入库逐字节 SAME＋checksums 全 SAME。事件流（11–19 MB）不入库，由 `evidence/p5b85_checksums.txt` 的 `input:` 行钉 sha256（含三带 `x_*` 与本批复用的三带 `ylet_*` 与三条录像带）。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第七十八段（本批＝P5b86 θ 装载通道入库件＝把 P5b84 装载腿的观测从「现产流」变成「可入库差分件」（纯交付，零规则落地）：三带读数 1935/1454/1030 笔、y 写手站带内唯一 `ph$186e9`、非零 θ 全域只有 7 个取值；★刻意不带「谁调用装载例程」这一栏（`[C]`/`[D]` 只能按 (帧,槽) 近似配对，advL4 有 4 笔配不上）；证据件远端 `4fb3de1`，基线 origin/main `f828bab`＝sabotage P95c，取证线上一次＝P5b85 `f7ddc35`；电池 24 格 `BAD/MISSED=0`；量具自纠七条；验收七步 ALL STEPS PASS rc=0；11 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

**P5b86＝θ 装载通道的入库件**（纯交付，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动零 stage、golden／idiom／契约三件一字未动）。
题面来自领域线（Bacon）的一条契约：**golden 不能建在取证工具的输出上**。P5b84 把 θ 的来路接到了 `$E2,x&$0F→表$8705→y=$042C,x→表$81EC→θ=$030F,x`，但那半条腿的观测只在现产流 `ylet_tape_*.jsonl` 里（每带 5–9 MB，`input:` 钉 sha、不入库），领域侧挂不了差分。本批把该流里的 `[R]`＋`[D]` 事件对裁成入库件，并配一套能证伪它自己的判据与电池。

- **入库件**＝`evidence/p86_load_channel_<band>.jsonl`（schema `dd2-load-channel/v1`，首行 meta＋一行一笔装载）：`s`（件内序号，严格递增）／`f`,`ic`（视频帧号／`cpu.onEnd` 指令序，与 p84 同源可跨件对齐）／`slot`／`cell`（θ 落格＝`$030F+slot`）／`y`（装载时刻 `$042C,x` 现值＝槽脚本索引）／`theta`／`romTheta`（判据侧独立取的 ROM 表项）／`rseq`,`oseq`（配对读事件的全局序／同槽在途序）／`lwIp`,`lwV`,`lwF`（该格 `y` 的最近一笔写：站／值／帧）。meta 带 `tape/frames/srcSchema/srcSha256/romTbl81ec/romTbl8705/counts{D,rows,R}`。**没有**发起站一栏：`[C]` 与 `[D]` 只能按 (帧,槽) 近似配对，advL4 实测 4 笔配不上 ⇒ 整栏删除，近似值进不了判定只会误导下游。
- **三带读数**（＝判据 L4 钉值，也是建议领域侧一起钉的「四件读数」来源）：`tape_advL4` 1935 笔／帧 2530..11186／槽 `[0]`／y 域 1..8／θ 集合 {0,32,64,96,128,160,192,224}／θ=0 两档 (0, 205)；`tape_play_l12` 1454 笔／2530..13175／`[0]`／1..8／同上／(0, 81)；`tape_2p` 1030 笔／3312..10998／`[0,1]`／y∈{0,3,7}／θ {0,64,192}／(656, 0)。三带笔数与 P5b84 的 `[D]` 钉值逐项相等。非零 θ 在全部观测带里只有 7 个不同值，与 ROM 表 `$81EC=[0,0,32,64,96,128,160,192,224,0,0,64,64,64,0,192]` 的非零项一致。
- **已证五条**：① 表律——每笔 `theta==$81EC[y]`，且 ROM 现取表与运行期查的表逐字节相同（V3＋L1，4319 笔零违例）；② 配对与新鲜度——每笔装载有唯一一次读对应（`rseq` 唯一）、同槽在途读＝全局最后读（`oseq==rseq`）、读到的 `y` 就是该格最近一笔写的值（`lwV==y`）；③ `y` 的写手站带内唯一＝`ph$186e9`（`slot_script_index_86df` 的 `sta $042C,x`）；④ 裁剪是纯函数（同源流两跑通道件逐字节同，`cell` 恒==$030F+slot）；⑤ 源锚——三带源流 sha 同时命中 `p5b84_checksums.txt` 与本批 checksums 的 `input:` 行（＝三批之间采集器与带子都没漂移）。
- **不证明六条**：θ 之后发生什么（R-MOVE-1 的数值律，另批）／什么条件决定发起一次装载（三处 JSR 站 `ph$1816f/18180/18283` 各自有无门是 P5b84 的结论，本件刻意不带发起站）／槽 2..6 也会装载（带内只到 slot0；2p 带才到 slot0+slot1，这是带子内容决定的射程，扩射程必须先有新的真实录像带）／`y` 的上游 `$E2,x&$0F` 那半条腿（属 P5b85 侧）／不从 `[W]` 侧重算 `y` 新鲜度（`lw*` 三栏直接继承 P5b84 的 `[R]` 字段，故电池 `tool-unrel-W` 是构造性空变异，正说明这条腿不在本批证据链里）／装载节奏与帧的对应关系（`f`/`ic` 只是观测坐标，不是规则）。
- **交领域线（Bacon）的使用契约**：可落的只是**单向多对一映射** `y∈0..15 → θ=$81EC[y]`，非单射实例 `0x40←{3,11,12,13}`、`0xC0←{7,15}` ⇒ 「从 θ 反解 y」在 ROM 层就错，模型里不许出现这种写法；`θ==0` 有两种结构性来路必须分开（`y==0`：2p 带 656 笔；`y!=0 且表项 0`：另两带 205/81 笔），任何「θ 有效」的判据要先说清是哪一种；差分挂载建议模型答 `(slot,y)→θ` 逐行对，并钉「笔数＋槽覆盖＋y 域＋θ 集合」四件读数；不要用本件推断装载时机、发起方或帧节奏。
- **量具三件**：`tools/p86_load_channel.js`（纯裁剪＋ROM 现取两张表 `ph$181ec`/`ph$18705`（bank12）＋V1..V5 闸门，违例即非零退出）／`evidence/p86_channel_check.py`（L0 结构／L1 表律（**自带一份 `$81EC` 常量表**，不读通道件也不读工具 stdout）／L2 配对／L3 落格／L4 钉值／L5 源锚，带 `P86_MUT` 变异钩与 `notheta`/`nopin`/`nosrc` 摘腿开关）／`evidence/p86_battery.py`（24 格＝BASE1／CAUGHT17／REGISTER4／VACUOUS2：judge 侧 12 注入＋4 组承重腿，tool 侧改源流 5 注入＋2 类空变异）。
- **量具自纠七条**（证据文 §8）：① `icback` 变异首版只把 `ic` 减 1000，被相邻装载间隔（>1000 条指令）吃掉 ⇒ MISSED，改成退到全件首行之前才被抓到；② 验收⑤步首版用普通 `grep` 匹配钉值 `[0]`／`[0, 1]`，方括号被当字符集合 ⇒ 假红，整段改 `grep -F`；③ `callerSite` 近似栏整栏删；④ tool 侧空变异首版拿通道件整档逐字节比 ⇒ meta 里的源流 sha 必然变，正确口径＝数据行逐字节同＋meta 除 `srcSha256` 外逐字段同；⑤ `V1 无配对` 在无 `--failfast` 时是计数＋非零退出而非抛异常，电池关键词按实际口径写；⑥ **⑤步查 `y` 写手站那行写在双引号里，`ph$186e9` 被 shell 当变量展开成空串 ⇒ 实际只匹配了前缀 `ph`，钉值形同没钉（假绿）**，改 `ph\$186e9` 后三带各验全称；⑦ ①步首版只验录像带文件存在，改成 sha 也必须命中本批 checksums 的 `input:` 行（带子被换过而①步仍绿是不可接受的）。教训＝钉值若参与 shell 展开，先证明它真的到达了 `grep`，再谈它钉住了什么。
- **复现**＝`bash evidence/p5b86_runs.sh`（七步；缺省现产源流约 9 分钟，`--reuse <已有 ylet_ 的目录>` 跳过现产但仍按 `input:` 验 sha）。本批复跑读数：ROM 现取表==判据常量／三带录像带 sha 与三带源流 sha 双命中／三件通道件两跑逐字节同且与入库件逐字节同（1935/1454/1030 行）／判据三条腿三带齐且读数与入库逐字节同／电池输出与入库逐字节同／负面证据 grep 全过／checksums 全 SAME ⇒ `ALL STEPS PASS rc=0`。三件通道件（合计约 660 KB）**入库**并逐件钉 sha；源流 `ylet_*`（5.6–8.9 MB）与三条录像带走 `evidence/p5b86_checksums.txt` 的 `input:` 行。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第七十九段（本批＝P5b87 θ 写事件流入库件＝补领域线 `R-FACE-1` 的 L3 归属腿（交付批，零规则落地）：领域线在 P5c34 §(b) 指出 `$030F,x` 的写事件流不在任何在盘 tape，本批把 P5b83 现产流落在 `$030F..$0315` 的 `[W]` 写事件裁成入库通道件 `dd2-theta-write-channel/v1`（三带 3550/3710/2742 行），现产流 `aw_tape_*`（2.5–3.4 MB）不入库、sha 钉在 `evidence/p5b87_checksums.txt` 的 `input:` 行且与 `p5b83_checksums.txt` 逐字相同；证据件远端 `481ab51`，基线 origin/main `2ce5931`，取证线上一次＝P5b86 `4fb3de1`；11 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

* **★本批核心发现＝`cell` 是字节地址不是槽号**。窗口 `$030F..$0315` 不是"一个数组的七槽"，它被三族基址写覆盖：`ang`（base `$030F`＝极角本体）／`obj`（base `$0311`＝另一组实体朝向字节，其 `X=0/1` 恰好落进本窗口）／`fill`（`ph$1fd7b` 的 `sta ($4),Y` 整页填充，boot 期七格各一笔）。`$0311`/`$0312` 两格被 `ang`(`X=2/3`) 与 `obj`(`X=0/1`) 同时写，三带的"同址跨 leg 格子"恒等于这一对且逐格两腿笔数各钉（advL4 (17,623)/(6,948)）；`obj` 腿含 ROM 表 `$81EC` **表外**值 80/176/208（`ang` 腿三带零出表）⇒ 两条腿不是一套编码。归属只能按 `(ip, base, ix)` 记账，**禁止** `cell − $030F` 反解槽（与 P5b85 §8⑧ 同类坑）。
* 三带读数：legs `ang/obj/fill`＝1972/1571/7、1584/2119/7、1276/1459/7；排除 `$0316`（距离腿，另批）302/649/1235 笔只留计数；写手站 28/27/13；`sess` 站内/站外＝out 3519／k12 27／k13 4（advL4）。装载站 `ph$181bd` 1935/1454/1030 笔的逐笔 `(cell,post)` 与 P5b86 入库件**序列全等**，帧号差分布 `{0:1933,-1:2}`／`{0:1454}`／`{0:1030}`；advL4 那 2 笔是两套采集器（总线写钩 vs 装载站钩）跨 VBlank 归属差一帧，实样本 aw `f=4002/5452` 对 p86 `f=4003/5453`。
* 量具四件：`tools/p87_theta_channel.js`（纯裁剪＋在盘名册联结＋ROM 现取解码；V1..V5 闸门读数 名册外 0／na 0／窗口·值域·序 0/0/0／解码·基址 0/0／装载站出表值 0）；`evidence/p87_theta_check.py`（独立判据 L0..L6，自带 `$81EC` 常量表与 34 站站表，不读工具 stdout；**111 PASS，FAIL=0**）；`evidence/p87_battery.py`（29 格＝BASE 1／CAUGHT 21／REGISTER 5／VACUOUS 2，`BAD/MISSED=0`；tool 侧含 `exit`／`down`（工具必须绿而下游判据必须红）／`vac` 三型）；`evidence/p5b87_runs.sh`（七步验收 `ALL STEPS PASS rc=0`，含三件通道件与入库件逐字节 SAME）。
* 已证六条：归属闭合（名册外 0／`rout` 与名册逐笔相符／判据站表与 ROM 现算站表逐字段同）；`ang` 腿表律（`post` 全在 `$81EC` 值域）；`ix==cell−base` 且 `base` 只取 `$030F`/`$0311`/间址三族；跨 leg 同址只有 `$0311`/`$0312`；与 P5b86 跨件全等；裁剪是纯函数（两跑逐字节同＋源流 sha 双命中）。
* 不证明六条：不给 `cell→槽` 映射；不证 `$0311` 与 `$030F` 两数组各自的玩法语义与索引空间关系（只钉"不是一套编码"这条否证性事实）；不证 `$0316` 距离腿；不从 `sess` 推装载时机或发起方（`sess` 只说明写入时哪个派发会话在开）；`ang`/`obj` 覆盖不外推；不解释 `obj` 表外值 80/176/208 的编码含义。
* 领域侧契约（已回信领域线）：一律按 `(ip, base, ix)` 三元组记账；`$0311`/`$0312` 是双索引空间，问"谁拥有这格"要先问 `leg`；只有 `ang` 腿可套 `$81EC` 值域（`obj` 腿用它产生假红）；`Game::tick()` 不连本件；跨件对齐注意两套采集器的 VBlank 归属差。
* 量具自纠八条（`evidence/p5b87_theta_writes.md` §8）：跨 leg 首版把 `fill` 七格算进去⇒"人人碰撞"证人作废，改为只在两腿间统计；`obj` 出表值首版写死 `[80,176,208]` 前缀比较⇒带 2 假红，改正向逐带钉；`down` 型产出件档名必须判据认得，否则量到的是判据自身崩；`tool-decoff` 改 meta 无关字段不触发镜像自检＝假格，换 `tool-wrangel`；站表生成把收尾 `}` 多写一个⇒`SyntaxError`；站表逐字节比前先统一 node/python 的 JSON 分隔符；shell 单引号包 python 时内层单引号会截断（`separators=(',',':')` 现场是 SyntaxError 不是比较失败）；跨批 grep 别批 checksums 时长短空格不能假设（`p5b83` 那行是单空格）。
* 复现：`node tools/p83_anglewrites.js --tape <t> --frames <11200|13200|11000> --json …` 现产源流 ⇒ `node tools/p87_theta_channel.js --from … --out …` ⇒ `python3 evidence/p87_theta_check.py`／`python3 evidence/p87_battery.py --jobs 8` ⇒ `bash evidence/p5b87_runs.sh /tmp/p87_acc --reuse <源流目录>`。
* 本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第八十段（本批＝P5b88 距离单元 `$0316` 写事件入库件（交付批，零规则落地：不命名 R-MOVE-2、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83/p84/p85/p86/p87 的 tools/evidence 一字未动）：把同一条 P5b83 现产流里落点 `$0316`（槽 0 距离参数）的 `[W]` 行裁成入库通道件 `dd2-dist-write-channel/v1`，每笔写配一条**静态装载腿**（`tools/selector_static.js:buildDefIndex()`，P5b14 口径）和一个可逐笔证伪的**预测**；现产流 `aw_tape_*`（2.5–3.4 MB）不入库、sha 钉在 `evidence/p5b88_checksums.txt` 的 `input:` 行且与 `p5b83`/`p5b87` 钉值逐字相同＝同一条流的第三个视角；证据件远端 `1051284`，基线 origin/main `0698d13`，取证线上一次＝P5b87 `481ab51`；11 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

* **★四档语义＝写事件的"参数从哪来"按装载腿形态分四档，其中两档给出可逐笔证伪的预测**：`imm`（装载腿 `lda #v` ⇒ 预测 `post==v`）／`self:LSR`（装载腿 `lda $0316,X` + `lsr a` ⇒ 预测 `post==pre>>1`；写手站带内只有 `ph$081ce`＝`slot_decay_tail_81ca`）／`load`（装载腿 `lda $8240,Y`，站 `ph$08204`，**不预测**——机制未证）／`fill`（`ph$1fd7b` 的 `sta ($4),Y` 整页填充）。这样"预测失配"与"该档本就不做预测"是两类读数，不会互相污染。
* 三带读数（advL4／play_l12／2p）：行数 `302/649/1235`；档位 `imm/self:LSR/load/fill`＝`94-117-90-1`／`211-283-154-1`／`230-977-27-1`；可预测笔数 `211/494/1207`（失配 0）；写手站 `17/19/14`；`load` 档取值三带全 `{4}`；`post` 直方 advL4 `{0:180,1:6,2:24,3:2,4:90}`、play_l12 `{0:395,1:33,2:62,3:5,4:154}`、2p `{0:1140,1:8,2:35,3:25,4:27}`；帧跨度 `4..11187`／`4..13197`／`4..10990`。
* `imm` 站→立即数：`ph$0837c`→2、`ph$08812`→3、`ph$087ce`→2，其余 13 站→0（含 `ph$08d9d`＝`state15_init_8d91`＝P5b5 那次"x=63 停写"的清零站）。折半（`self:LSR`）与清零（`imm` 0）在账本上是两个不同站，不得合并成"距离自行衰减到 0"。
* **跨件恒等式（L5）＝同一条源流的一次无重叠切分**：`p87.counts.Wsrc == θ 窗口行数 + 本件行数`＝`3852=3550+302`／`4359=3710+649`／`3977=2742+1235`，且两件行号 `s` 互不相交。这条恒等式使两件互为证人：任何一件漏裁或重裁都会立刻破坏等式。
* `sess` 三带全 `out`：p83 会话表只登记 `k0/k5/k6/k12..k16` 八个单元，19 个写手站都不在其区间内⇒**不得读成"这些写没有派发"**，只说明写入时刻没有已登记的派发货栈在开。
* 量具四件：`tools/p88_dist_channel.js`（纯裁剪＋在盘名册联结＋装载腿反查；V1..V5 闸门读数 名册外 0／装载腿缺失 0／档位·值域·序 0/0/0／解码·预测口径 0/0）；`evidence/p88_dist_check.py`（独立判据 L0..L5，自带 19 站 `(档位,装载腿址,立即数)` 常量表，不读工具 stdout；**93 PASS／FAIL=0**）；`evidence/p88_battery.py`（31 格＝BASE 1／CAUGHT 23／REGISTER 5／VACUOUS 2，`BAD=0 MISSED=0`）；`evidence/p5b88_runs.sh`（七步验收 `ALL STEPS PASS rc=0`，含三件通道件与入库件逐字节 SAME）。
* 已证六条：归属闭合（三带全部 `[W]` 落点 `$0316` 的笔都有站归属，未登记 0）；装载腿在观测带内逐站唯一；可预测档（`imm`/`self:LSR`）逐笔零失配；`load` 档取值三带恒 `{4}`；跨件恒等式三式成立；裁剪是纯函数（两跑逐字节同＋源流 sha 双命中）。
* 不证明七条：不证调用时机（R-MOVE-2 派发仍开放，本件只回答"参数从哪里来"）；`ph$08204` 的 `load` 档机制未证；`$0316` 的玩法语义未证；只覆盖槽 0（采集窗上界 `$0316`），不外推槽 1..6；折半的策略语义未证；带内 0 次的站不等于不存在；`sess=out` 不推派发。
* 领域侧契约：一律按 `(ip, cls, post)` 三元组引用一笔写；折半只对 `ph$081ce` 成立，不可写成"距离参数会自衰减"；`ph$08204` 只可引"恒写 4"，不得写成语义速度；清零（`imm`→0）与折半分开记账；`load`/`fill` 档的 `pred` 是 `null`，不是预测失败；`Game::tick()` 不连本件；本件只覆盖槽 0。
* 量具自纠七条（`evidence/p5b88_dist_writes.md` §8）：解码器 `text` 对隐含寻址 ALU 不可信（`ph$081cd` 的 `4A`=`LSR A` 被印成 `lsr #$9d`）⇒分类只用 `mn/md/abs/zp/imm`；装载腿要沿 `byNext` 走第二跳，否则折本站被误判"没有装载腿"；电池首版把 `imm` 站改值设成 `down` 型⇒BAD（工具 V5 先红），改 `exit` 型、另设 `load` 站 `down` 型；判据腿计数首版只 grep 关键词⇒`笔数==` 命中"可预测笔数=="、`源流 sha` 命中两条（3→6），改为「`PASS [`＋`] L<层> 文案开头」双匹配；⑤ 段切列不能用冒号（钉值含 `{"4": 90}`）⇒换竖线；站表用 `JSON.stringify` 生成会把 `null`/`//` 漏进 Python 常量⇒落盘后 `ast.parse`；判据读数行序首版印成 `L4 [带] 文案`，与前七批 `[带] L4 文案` 不一致⇒⑤ 段 grep 全假红，已统一。
* 复现：`node tools/p83_anglewrites.js --tape <t> --frames <11200|13200|11000> --json …` 现产源流 ⇒ `node tools/p88_dist_channel.js --from … --out …` ⇒ `python3 evidence/p88_dist_check.py`／`python3 evidence/p88_battery.py --jobs 8` ⇒ `bash evidence/p5b88_runs.sh /tmp/p88_acc --reuse <源流目录>`。
* 本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第八十一段（本批＝P5b89 θ 归属绑定件＝把「运动内核 `$9E38` 入口读到的 θ 是哪一笔写进去的」做成可入库差分件（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83-p88 的 tools／evidence 一字未动）：同一次运行同一条序号线里同时采 W／L／K／T 四类事件，归因与复算全在独立判据里做，采集器只是记录器；证据件远端 `216611d`，基线 origin/main `5893605`，取证线上一次＝P5b88 `1051284`；11 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

① 三带读数 W／L／K／T＝3550／1935／4990／8738（advL4）、3710／1454／6808／9478（play_l12）、2742／1030／9810／10600（2p），七道闸门（V1 反解失败／V2 装载站表律／V3 T 重入／V4 丢弃 W／V5 poke 落窗／V6 同槽相邻两 K 之间 T 笔数＝前一次 K 的 d>0?2:0／V7 丢弃 T）三带全零。② ★跨工具证人 L2＝本件 W 序列与 P5b87 入库件 rows 逐笔相等（f/cell/ip/txt/pre/post 六字段，三带 3550／3710／2742 笔零失配）＝两套采集器同一事件集，无漏采无重采。③ ★值腿 L4＝每个 K 追到同格最近一笔 W 且该笔 `post` 恰等于内核读到的 θ，三带违例 0、`KnoW` 0 ⇒ 装载站写入与内核读入之间在带内没有别的写手插队。④ 归属三档 L5（θ 装载站 `ph$181bd`／obj 族／装载站外 ang 写手）＝1954／2487／549、1560／3991／1257、1402／5877／2531，逐站 θ 来源表 27／27／13 站逐项钉；★可归因到装载站的 K 三带只落槽 0，advL4 装载站只占 1954／4990＝39%，其余槽的 θ 由另两档写手写。⑤ L6 用 (θ,d) 独立复算每条 T（`$9EEF` 查表、`bit6==0` 才对调、X 用 `$1B`／Y 用 `$1A`、分量＝(系数×d)>>1、象限＝`(θ>>6)&3`、24 位取模）逐笔命中，`d==0` 零 T，回绕 93／79／0 登记成钉值。⑥ L7 同一 (槽,方向码,轴) 的观测位移符号唯一且等于静态预测（反例 0），方向码→内核笔数与其中 d==0 早返笔数逐档钉；L8 罗盘 16 码静态预测（y=`$8705[码]`、θ=`$81EC[y]`）＋带内出现：码 0（y=0⇒θ 恒 `$00`）在 2p 出现 984 次内核入口且 d 全为 0，全部早返零 T。⑦ ★量具自纠十四条（证据文 §8），其中三条改结论：V6 配对本闸门首版按槽累加却没在 K 处清零 ⇒ advL4／play_l12 假红 4979／6793（修后 0，三份产物的**事件行逐字节未变**，差只在 `meta.gates`）；文件头写了 `--mv-lwrong` 而工具没实现 ⇒ 电池该格假绿；`--mv-tunpaired`（T 不要求栈含四臂返回址）在本带是构造性空变异（关掉后 T 仍 1708 笔逐字节同）⇒ 带内四个坐标变换件没有四臂之外的调用者，V6 的真证人改用新增 `--mv-dropt`（整对抽一条 ⇒ pair=35）。⑧ 判据 39 PASS／0 FAIL；电池 44 格＝BASE 2／CAUGHT 27／REGISTER 8／VACUOUS 7，BAD/MISSED=0，VACUOUS 逐条写明为什么看不见（K.d 数值、`$E2,x` 高四位、meta 的 sha 与地址栏、槽号守卫、站点自检、四臂栈过滤）；验收七步 ALL STEPS PASS rc=0（含三带现产与入库件逐字节、短窗两跑逐字节、判据腿三带各一条、逐带读数钉、checksums 自对账）。⑨ 本批不证明：装载站被谁调用与调用条件（不采 `[C]`／`[D]`）；obj 族与装载站外 ang 写手各自的 `$E2,x` 语义；`d` 的来源与生命周期（R-MOVE-2 射程）；派发时机（`$04A5` 帧级门已被 P5b10 否证）；槽 2..6 无真实带可采。⑩ 交领域线：`evidence/p89_theta_bind_<带>.jsonl` schema `dd2-theta-bind/v1`；禁令＝R-MOVE-2 不命名、`Game::tick()` 不接调度、签名表只覆盖槽 0 的装载站可归因子集、`K.d` 在判据里只读零／非零、24 位坐标要按 `(θ>>6)&3` 取象限且分量 `>>1` 有截断、`d==0` 必零 T。⑪ 并行线＝领域线最新 `17bb27e`（P5c34 R-DIST-1 距离参数载体）、sabotage 最新 `ecbe37f`（P97a）；本批零触碰两者写域。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第八十二段（本批＝领域线 P5c37：`R-LOAD-1`＝极角是**两跳**查表（方向码 `&$0F` →表 `$8705`→ 槽脚本索引 →表 `$81EC`→ 极角）、θ=0 两档不许合并、无反向、算术读法只到带内射程；12 路径＝`implementations/rust/crates/games/double-dragon-ii/**` 11 件＋`specs/gamediff/README.md`；不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage）

- **选型照「先答后写」，落的是「一次装载算什么」而不是「θ 住在哪一格」**：(a) 与调用者无关＝满足（入参是调用方递的一个字节，模型只答「贡献哪个角＋哪一档零」；唯一入口 `Game::angle_for_direction_code` 是 `#[must_use]` 纯查询，`tick()` 不调、域里没 θ 格、没帧计数）；(b) 在盘 golden **半满足**，这一半正是分岔点——θ 写事件流现在在盘（取证线 P5b87/P5b89 三件 `evidence/p89_theta_bind_tape_{advL4,play_l12,2p}.jsonl`，本批入哈希账本），但它与 `R-DIST-1` 的 d 通道（`tapes/trace_play1_v6.jsonl`＝play1）**没有一条共用的带** ⇒ 现在落 θ 载体＝造一条永远遇不上 d 的第二载体，`(θ,d)` 的配对单位（P5b73 那句）照样不可判 ⇒ 载体登记成 `ANGLE_LAW_ROWS` 行 **N-3**，`closes` 写死要「与 `we` 同带、共用同一条序号线」的读数；(c) 门／跳板／扫描器 0 引用（P5b84：门只管三处 JSR 站里的两处，第三站带内 656 笔不经任何判定＝时机，不进模型）；(d) M1..M10 靶子先于代码列出。
- **六条规则**（数字＝本 crate 现算，出处为引用）：① 两跳不是一跳，中间量是机器存进 `$042C,x` 的字节 ⇒ API 是两个函数、不给折叠入口（4,419 笔装载，nibble／索引／角度三腿违例全 0）；② 掩码不是形式（226/4,419 笔高 nibble 非零、其中 96 笔 bit7=1；逐带 83/136/7 与 42/48/6）；③ **θ=0 两档**：`NoIndex`（索引本身是 0，机器没查表；2p 带 656 笔）vs `EntryZero`（索引存在而表项 0；205／81／**0**）⇒ `origin` 是类型的一部分不是注释；④ 无反向（`$40←{3,11,12,13}`、`$C0←{7,15}`、`$00←{0,1,9,10,14}`，16 个索引只有 **5** 个被自己的角唯一确定）⇒ crate 不提供反函数并有结构证人盯命名；⑤ 装载不是查询（紧邻一笔即落格写，站==`meta.loadIp`、`post`==预测角，1935/1454/1030 全中）⇒ 规则答「写什么」，「写没写」仍归通道与调用方；⑥ 表不是算术（`index<<5` 被 3,763/4,419 否证；唯一活下来的 `(index-1)<<5` 与 ROM 只冲突在 **0、10、12、13、14**，而这五个索引没有任何一条带走到过 ⇒ 带证的是表的**值**不是表的**非算术性**，上半区只由 ROM 镜像钉＝行 **N-5**，不写成已闭合）。
- **两块新 plumbing**：`src/prgimage.rs`＝物理 PRG 镜像通道（`tapes/dd2_source_domain_v1.jsonl` 由账本 `unconsumed` 转 `pinned`＋`CHANNELS` 一条记录；`angletable::tables_from_rom` 在 phys `$181EC`／`$18705` 现取两张表，**规则仍保留钉住的常量**＝镜像动了是测试红而不是行为静默改）；`src/angletable.rs`＝律本身＋`LoadLawReport`／`ValueLegReport` 两个现算器（后者算出「K 读到的角＝同格最近一笔写的 post」21,608 例 0 违例，**只作证据不作规则**）。
- **唯一一处口径扩张（代价已钉）**：三件 θ 通道住在取证线的 `workshop/evidence/` 而非 `workshop/tapes/`，本 crate 不拒绝读、也不 `include_bytes!` 抄进测试（两种做法都把字节挪出审计之外），改走 `golden_audit::EXTRA_AUDITED_FILES` **逐条精确路径**白名单；代价由三条腿钉＝每条白名单项必须恰好是某条 `CHANNELS` reader 解析出的那个文件／豁免只豁免目录规则不软化哈希（动一字节照样 `HashMismatch`）／邻居（夹具用 `advL5`）仍在射程外，前缀或后缀匹配都算违例。口径沿用 P5c20/P5c34：**两个读者集合互为证人**，`evidence/` 不是免检区。
- **门禁**：`cargo fmt -p double-dragon-ii -- --check` 干净；`cargo clippy -p double-dragon-ii --all-targets` 0 warning；`cargo test -p double-dragon-ii` **467 → 488** passed／0 failed／1 ignored，suite **24 → 25**，＋21 全来自本批（新套件 `tests/theta_load.rs` 14 条＋`tests/golden_audit.rs` 34→41）。工作区级 `cargo fmt --check` 仍红在 sabotage 线的 `crates/games/sabotage-semantic/src/domain_survival_bot_tests.rs`，本批一字未动。变异电池 **10 格＝`BASE=1 CAUGHT=9 SILENT=1 MISSED=0 BAD=0`**，M10 是宣告为空的永久自检（把移位计数换成等价写法必须静默）。
- **★本批 harness 自己的三条（第一条能造出「干净树报两红」的假事故）**：① 变异电池首版 `restore()` 把 mtime 复原成**备份自己的 mtime**，而 cargo 按 mtime 判新鲜度 ⇒ 刚编出来的**变异构建**比「已还原」的源文件更新，下一格（含 baseline）读的是那个旧构建；症状＝干净树上 baseline 报 2 条红，且红的形状恰是上一格 M3（2p 两档零 (656,0)→(0,656)），极易被读成「实现坏了／数据漂了」。修法＝还原盖**当前时钟**＋每格硬断输出里出现 `Compiling double-dragon-ii`，缺席即判 BAD（「这条判决读的是旧构建」）。这是 P5c34 harness 纪律（`copy2` 带回底档旧 mtime）的**同族第二次兑现**：上次是底档 mtime，这次是备份 mtime。② M1 的期望腿误写了 ROM 腿——ROM 那条钉的是「常量 vs 物理镜像 vs 通道 meta 回声」，M1 只改查表这一步怎么用表、常量未动，结构上不可能红；已登记成**分工**（表的身份由 T1/M4/M7 管，表的使用由 T2/T3/T4/T8 管），期望腿要写「谁拥有这条结论」。③ M4 的锚点是一串源文件里不存在的文本（rustfmt 把 16 项数组长成一行），`assert count==1` 当场抛＝响的；但同一句对 `count==0` 也报 `anchor not unique`，文案要区分「重复」与「缺失」。
- **回投取证线四条**：① 三件通道若将来从 `evidence/` 挪进 `tapes/`，请先说一声——那时白名单该删掉而不是留着（留着＝一条没有对应文件的豁免）；② 行 N-3 要的读数＝在**与 `we` 距离通道同一条带**（play1）上、**共用同一条 `@n` 序号线**的 `$030F,x` 写通道，再给第四条别的带只能再买一张表、买不到配对；③ 行 N-5 要的读数＝一条装载用到**脚本索引 >8** 的真实带，或装载时刻对 `$042C,x` 的站点级读数，否则 `(index-1)<<5` 在带内永远杀不掉；④ 好消息＝三件通道 meta 的 `romTbl81ec` 与本 crate 从 256 KiB 物理镜像按 phys `$181EC` 现取的 16 字节逐字节相同（取证线判据 P5b86 L1 自带常量表／我读镜像）⇒ 表常量现有**两条独立来路**。
- **不证明**（契约 ⑩ 同步在册）：不证 θ 有载体（N-3 明写未建模）、不证装载时机／为哪个槽／门后是什么（N-4＝A-6）、不证表与算术式的区别在带内可判（N-5）、不证角度语义／`obj` 腿／`$0316` 距离腿／`$E2,x` 高四位、不证「装载跑过的槽＝内核跑过的槽」（T11 两个方向都断言防读反）、不证通道穷尽（所有「0 违例」都是「这三件在盘件的事件里 0 违例」，带间独立性属取证线口径，本 crate 不代其声明）、不证 `R-MOVE-1` 数值律被本批推进。
- **落地与段落基线**＝代码件与契约段同一笔＝远端 `c833302`（基线 `22f2398`＝sabotage P111a，只动 sabotage 路径，与本批写域零交集；**12 路径逐文件 blob 比对 12/12 SAME**，新件 3 个＝`src/angletable.rs`／`src/prgimage.rs`／`tests/theta_load.rs`；契约段＝`specs/gamediff/README.md` 的 **P5c37 ①..⑩**，前缀关系实测＝远端 369,185 → 本地 387,737，首失配字节 369,185＝远端长度）。本段按定稿三条：追加前重新 `git fetch`，实测远端 `HANDOFF.md` blob 与共享区文件逐字节相同（严格前缀成立）后直接追加，不走 `cp -a`；号段按远端实际落地次序取**第八十二段**（取证线最新＝`fa78549` 第八十一段＝P5b89，本批正是吃它三件通道的一批）。本段纯追加、零删除。纪律不变：`R-MOVE-2`／`R-MOVE-3` 不命名、`Game::tick()` 不接调度、sabotage 零改动零 stage、`implementations/js/**` 只读。

## 第八十三段（本批＝P5b90 观测带地图＝把「本带没有样本」逐条换成「哪条带才有证人」（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83-p89 的 tools／evidence 一字未动、sabotage 零改动零 stage）：`tapes/` 全库 33 条带在同一组 14 条件上各跑 `min(带长,12000)` 帧（三条已发表带按 P5b89 发布帧数 11200／13200／11000），出一张「条件 ↔ 带」覆盖表，让后面每批能指名挑带；证据件远端 `4555377`，基线 origin/main `44e47bb`，取证线上一次＝P5b89 `216611d`；9 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

① 名册全现算（68 个 `$003C` 读站／14 个 `$E2` 读站／27 条 `jsr $9E38`；ROM 镜像或 idiom 名册漂移＝启动即抛）：三条发表带 K／L 与 P5b89 发表数逐数命中（4990／1935、6808／1454、9810／1030），33 条带 JSR 第二通道与内核入口逐带相等，`unres` 全库 0，`nocand` 全库 0，每带 6 条签名折叠，`tape_script` 作负控 K=0。② bit5 正反闭合：19/33 条带在扫描门读站 `ph$0805a` 读到过 bit5=1，且高度集中在 s6（bot6／advL4 各 120、fuzz_long 88、bot9 76、play2 75、另 11 带各 60、L04 33），s2 只有 advance_p1 21／poke_lvl2 14 ⇒ 正样本 `tape_advL4`、反样本 `tape_play1`／`tape_2p`；旧结论按此改写为「扫描门读站在 14 条带上只见过 bit5=0」。③ θ 装载站 `ph$181bd` 服务槽 2..6 全库 **0/33**、`anim_tag_848d` 33 条带全不可达 ⇒ 这两条不是换带能解决的，要新的观测来源。④ 内核槽域：带 s1 的只有 2p／fuzz／long／play_l6，s4∩s5∩s6 齐全的只有 play_l4（7／11／19）与 play_l12（204／208／22），`K.ph` 全库只有 `ph$09e38`；§4.1 补槽 2..6 的 θ 写手汇总：`$311`／`$312` 共 26951／26393 笔 36 站，`$313`／`$314`／`$315` 只有 56／53／37 笔 4~5 站，`ph$1fd7b` 在每条带对 `$311..$315` 各写 1 笔（形态上是一次性填充，本批不据此定性）。⑤ ★量具自纠十七条（文 §5），三条是新事实不是措辞：(a) **语义例程入口的两条腿量的是不同东西**——`ph$1d0b7`（`lda $3c,X`，已证例程 `mirror_sort_oam_y` 的 shell 入口）站点钩 2944 次且 X 恒 6（调用方 `ldx #$6` 留的），总线腿 23552 笔有效址读＋17664 笔基址读、X=0..6 全有，其中 `x=0` 一档 5864 笔＝2×2932 且基址档零笔（合 index==0 两笔同址的口径）⇒ 这类站只验「总线腿 ≥ 折算值」，其 bit5／bit7／槽样本只是入口时刻取值（写进「本批不证明」）。(b) **折算漏扣 `oob`**：`ph$0b396`（`lda $003c,Y`＝abs,Y 单笔读）25519 次执行里 3207 次 `Y=7⇒ea=$43` 落在总线窗口外，25519−3207=22312 恰等于总线腿。⇒ 各档折算定为 abs／标量 `rdSite==n−oob`、zp 变址 `rdSite==n−oob+idx0` 且 `baseSite==n−oob−idx0`。(c) **总线腿站键认领**（新增硬闸门）：每个站键必须是本带派发过的站本身或它登记的签名副本，实测 33 带全库 0 笔无主读；看着像零派发站的 `ph$12241`／`ph$12262` 是 `slot_sign_pack_a22d` 的镜像拷贝，靠 `copies` 认领。⑥ 判据 C1..C9 FAIL=0／OBS=65，33 条带逐带钉值回填（14 条条件的 sha 前 16 位在内）；电池 28 格＝CAUGHT 20／PIN 1／REGISTER 1／VACUOUS 5／THROW 1，BAD=0；★电池改在 `--nopin` 下量语义层（PINS 一填 C9 对任何改动都红，留着它分不出是哪一层抓的），C9 自己的牙单立 PIN 档（装载站凭空多一个派发址 ⇒ 语义层静默、指纹红）。⑦ 确定性主证人＝同一工具字节两跑逐字节相同（sha256 `eafd9e8f7167eb747e58d477cfaec7708fa0636e11e15a570ac7c39235154fef`）；现产流不入库，33 条录像带原件与第一轮 raw 全量计数的 sha 钉在 `evidence/p5b90_checksums.txt` 的 `input:` 行。⑧ 本批不证明：一条定点干预都没做（覆盖≠因果）；shell 入口站的逐笔覆盖只有总线腿作证；span 归属不能用来分档（919 条例程的 span 覆盖 43484 个址，名册 82 站全在里面）；「带内没样本」不等于「不存在」。⑨ 下一批 P5b91 候选：在 `tape_advL4` 上做 `$003C,x` bit5 的 L2 同状态／同 d 正反对照（正 advL4，反 play1／2p），R-MOVE-2 仍不命名。⑩ 交领域线：地图九个格子＋`--probe` 式定点复核法可用，挑带按文 §4 的表；并行线＝领域线最新 `c833302`（P5c37 R-LOAD-1）、sabotage 最新 `22f2398`（P111a），本批零触碰两者写域。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第八十四段（本批＝领域线 P5c38：**装载站的第二条腿**——站点计数与总线计数在这三条带上是同一批事件，P5b90 的 shell 入口警告因此不落进 `R-LOAD-1`；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `c5de304`（3 路径逐文件 blob 3/3 SAME，基线 sabotage `9a94f1d`），契约＝`specs/gamediff` P5c38）

① 这批不落地规则，触发点是取证线 P5b90 的口径警告（§9／§12：名册 82 站里 14 站同时是 idiom 例程入口，`ph$1d0b7` 站点钩 2944 次且 X 恒 6，总线腿 23552＋17664 笔、X=0..6 ⇒ 这类站的槽位／位侧样本＝入口时刻取值，不是逐笔覆盖）。`R-LOAD-1` 每条主张都是逐笔主张，所以必须先回答"我用的站是不是那一类"——我用的只有两个址：装载站 `ph$181bd`（L 行）与内核入口 `ph$09e38`（K 行）。
② 回答不外求（本 crate 现算，不引用他们的判定）：新增 `LoadLawReport::writes_at_load_station`／`stores_without_load`，三带落在 `meta.loadIp` 上的总线写 **1935／1454／1030** 与 L 行数**逐带相等**，且两个方向都不剩（`store_not_immediate==0` 有装载无落格写、`stores_without_load==0` 有落格写无装载行）。结构侧同问：`ph$181bd` 在 `typepos_table_81b7` 的 span 内（`idiom/entities.js` `entryPhys: 0x181b7`），本身不是 shell 入口，那条警告的"入口 1 次＝体内重读 N 笔"机理发生在 `ph$181b7`，我那边 0 引用。⇒ 只证到"这三条带上两条腿是同一批事件"，换带或换采集器＝这条证人先红，不必重新论证。
③ 登记一处口径分叉：地图 §3.2 说装载站带内还跑过 `ph$181d2`（8 字节签名全同、按名册口径归到 `ph$181bd` 名下），而本 crate 的 `store_station_mismatch` 比的是**址字符串**。现算三带 `ip=="ph$181d2"` 的 W 行 **0／0／0** ⇒ 今天两口径不分离；若哪条带让它有样本，我这侧会红而不是静默合并——域侧若要接受签名折叠，做法是显式列址集合，不照抄"签名全同即同站"。已请取证线继续保持 `ip` 为未折叠物理址（现状即如此）。
④ 内核腿确实属于那一类：`ph$09e38` 在 `idiom/entities.js` 里就是 `makeShell(...)`（`fixed_point_mul_dispatch`）入口。两层证人＝他们 C4 的 27 条静态 `jsr $9e38` 返回址直挂（33/33 带与内核入口相等）＋本 crate 的 `orphan_transforms==0`／`positive_distance_not_two_transforms==0`（漏计一个 K 会把两侧窗口并段、`d>0` 那段变 4 笔 T 而红）。★不写成"两个世界互证"：两条共享同一份通道文件，与 P5b74 里 M12/M13 那条自我修正同类。
⑤ 地图读数的领域侧处置（挑带口径，不是新证据）：**N-3**（θ 载体）请求收窄成"在 `tape_play1` 上、与 `we` 距离通道共用同一条 `@n` 序号线的 `$030F,x` 写通道"（地图 K／L＝5445／330 说明有料子），本批不因"有 330 笔"就先建 θ 单元；**N-4** 装载时机与槽 2..6、`anim_tag_848d`（33/33 不可达）、**N-5** 索引上半区（地图无"索引>8"这一列、三带 `y` 域 ≤8）三条判为**换带解不了**，保持开放、不建抽象；`$003C` bit5 有正反样本但**零定点干预** ⇒ 不进 Rust、不写成条件，等 P5b91。
⑥ 证人与牙：新腿 T15 `the_load_stations_bus_leg_has_one_write_per_load_row`（P5c37 那张 T1..T14 表续号，`tests/theta_load.rs` 14→15）绕开 report 从行里再数一遍，report 自己改"一次站运行"的定义不能自证。电池 10→12 格：`M11` 总线腿不按站过滤 ⇒ **CAUGHT 且只红这条新腿**（证明它不是与 `loads` 恒等的同义反复）；`M12` **登记为 NO-TEETH**——盲掉"未配对"分支必须静默，因为这三带里不存在未配对的站写：**这不是通过，是没牙的登记**（照取证线 VACUOUS 那套写法）。整批 BASE=1／CAUGHT=10／SILENT=2／MISSED=0／BAD=0。
⑦ 量具自纠（本线第三条，工程口径）：变异电池被 kill 在 `apply` 与 `restore` 之间会把变异体留在树里，重启时又把它当"干净文件"抄进备份 ⇒ 之后每一格都透过变异体出 verdict。本轮真撞上：第二跑把干净树报成 2 红，症状极骗人（2p 的两档零变成 `(0,656)`，看着像数据变了，实为上一跑残留的 `let origin = if false`）。修法＝电池**开跑前与终局各核一次逐文件 pristine sha256**，不符直接拒绝在脏树上开跑。
⑧ 闸门：`cargo fmt` 干净、`cargo clippy -D warnings` 0 条、`cargo test -p double-dragon-ii` **488→489 passed**／0 failed／1 ignored／25 套件（增 1 条即 T15）。
⑨ 本批不证明：装载站的站点腿在**所有带**上等于逐笔（只这三带）；`ph$181d2` 与 `ph$181bd` 是同一站；内核腿在别的带上不漏计；bit5、装载时机、槽 2..6、`obj` 腿、`$E2,x` 高四位、任何角度玩法语义（全部 0 改动 0 引用）；`R-MOVE-1` 数值律未被推进。本段纯追加、零删除；与取证线互不欠账，下一条来自他们的可引用读数按 P5b91 之后再谈。

## 第八十五段（本批＝P5b91 扫描门 `$003C,x` bit5 正反对照＝把「bit5 有没有参与判定」从覆盖读数换成三条指令级观测腿＋带内同状态对照（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83-p90 的 tools／evidence 一字未动、sabotage 零改动零 stage）：12 条带名册 `evidence/p91_bandset.txt`；证据件远端 `6d89ace`，基线 origin/main `4555377`，取证线上一次＝P5b90 `4555377` 的地图；9 个路径全在 `implementations/js/games/doubledragon_js/workshop/**`）

① 静态前提现算现验（`evidence/p91_runs.sh` 第①步，任一条不符启动即抛）＝门读 `ph$0805A`／分支腿一 `ph$0805F and #$20`／分支腿二 `ph$08063 tya`／`ph$08065 JSR $80AD`／路由入口 `ph$080AD sta $19`／选择子 `ph$080B0 lda $43,X`／内核 `ph$09E38` 七个挂点的字节形态逐点核对＋8 字节签名全 PRG 唯一（本批禁止拿逻辑址当物理执行址）＋`JSR $80AD` 全库唯一 caller ⇒ 路由没有第二条进入通道。② 三条腿互校（12 条带全等）＝门读 201977、`bit7=1` 84237、分支腿一执行数逐带 == `bit7=1` 门读数、分支腿二执行数 == 放行数 == `bit7=1 且 bit5=0`、路由 83768 == 放行 − 流尾未收口（全带尾 0）、孤儿路由 0、门读与路由之间 `$43,slot` 失配 0 ⇒「bit5 挡下多少槽」是两条指令级落穿腿各自数出来的，不是从路由数反推。③ `bit5=1 且 bit7=1` 的门读在 8/12 条带共 469 次（advL4 120、fuzz_long 88、bot6/bot9/play_l12/play_l4 各 60、advance_p1 14、poke_lvl2 7；bot／adv／play_l 系集中 s6，advance_p1／poke_lvl2 在 s2），逐个对照组路由数 0。④ ★带内同状态对照成立（C8）＝`tape_advance_p1` s2 h0 d0（bit5=0 侧 352 次全路由／bit5=1 侧 7 次零路由）、s2 h0 d1（12／7）、`tape_poke_lvl2` s2 h0 d0（432／7），证人首笔字节 `$81` 对 `$a1` 只差 bit5（bit7 与 bit0 相同）⇒ 组键之外的位没跟着变；advL4 给不了带内对照（s6 从没有 bit7=1&bit5=0 的门读），它只贡献「挡下 120 次」这一侧。⑤ ★口径勘正一条并写进文档 §5＝P5b90 的 bit5 栏含 `bit7=0` 的门读（poke_lvl2 14／advance_p1 21），本批按分支实际顺序只数 BPL 落穿之后的（7／14）；「这个位被读到过」与「这个位参与了判定」不是同一件事，引用必须写清算的哪条。⑥ 判据 C1..C9 FAIL=0（C2 每拍 7 槽逐槽差 ≤1／C3 分支腿互校／C4 路由恒等与选择子失配／C5 bit5=1 组路由必为 0、bit5=0 组必全路由／C6 逐槽内核入口 ≤ 该槽路由／C7 三条发表带发表锚／C8 同状态普查／C9 现场重算 12 条 tape 原件 sha 与带内登记逐条相等）；电池 21 格＝BASE 1／CAUGHT 16／REGISTER 1／VACUOUS 3／THROW 0／BAD 0。⑦ 量具自纠十条（文 §7），四条新事实＝首版把被跳过的门读样本也压进未收口 FIFO ⇒ 队列错位，advL4 4000 帧假报「流尾未收口 238／选择子失配 1088」，改完两条读数同时归零并产出 C4 的硬检查；静态判 handler 是否含运动尾两条口径都不成立（按 idiom span 扫 `jsr $9E38` 得 29 个索引、线性走到首个 RTS 得 69 个，都远多于 P5b9 由内核栈回溯反查的 7 个）⇒ 本批不做静态 M；内核入口不能按「路由过的例程名」求和核对（`pose7scale_a_87bf` 路由 15／内核归因 90）⇒ C6 换成逐槽口径；电池首版四格期望写错（组内 `routed` 只有 C5 读、路由恒等读聚合放行数）另有一格取到 `b7=0` 的组使变异不可见，均由分类器抓成错格后修正，未为了让期望成立给判据加牙。⑧ 本批不证明＝一条定点干预都没做（bit5 只到 L1 集合恒等＋L2 同状态对照，L3 仍欠）；`$003C` bit5 由谁写、玩法含义未取证；bit5=1 为何集中在 s6 空闲段（h=0,d=0）与 s2 两条带未解释；内核入口有一批栈回溯站点不在任何被路由 handler 的入口例程内（`triple_jsr_9fbf` 最多一条带 905 笔、`slot_timer_clear_8397`、`slot_init_tail_b_cold_83de`、`pose7scale_a_87bf`）只登记不解释；观测带 12/33，「带内没有对照」不等于「不存在对照」。⑨ 复算＝`bash evidence/p91_runs.sh /tmp/p91_acc --nopass` 得 `ALL STEPS PASS rc=0`，两跑逐字节的原始计数流 sha256 `6a2f4366c1fe8484145be9eaf1a577b91f67f14f4fe4848b367c6b834bef2528`（现产流不入库，钉在 `evidence/p91_checksums.txt` 的 `input:` 行），三条发表带内核入口 4990／6808／9810 由 ⑥ 步走不经判据的独立通道复核命中。⑩ 下一批 P5b92＝bit5 的定点干预（正反两向：advL4 s6 清 bit5 期望路由出现；同带某段置 bit5 期望路由消失；按 P5b10 归因链记「干预写入 → 决策前现场 → handler 入口 → handler 自身写回 → 事件结果」并核未干预槽的 route／K 不变），另开 `$003C` bit5 写手取证。⑪ 交领域线：bit5 的路由门控已有指令级证据但**仍不是**已证领域规则（无干预、无写入者取证），不要在 Rust 里当条件实现。并行线＝领域线最新 `c5de304`（P5c38 装载站第二条腿）、sabotage 最新 `9a94f1d`（P113a），本批零触碰两者写域。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第八十六段（本批＝领域线 P5c39：**内核的调用者比被路由的 handler 宽**——登记成读寄存器行 `D-9`，并把"开放缺口不许静默消失"补成有牙的钉法；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `e734f4f`（3 路径逐文件 blob 3/3 SAME，基线 sabotage `ef33a5e`），契约＝`specs/gamediff` P5c39）

① 触发点＝P5b91 §3 那条建模警告（比 bit5 要紧）：内核入口有一批调用者不在任何被路由 handler 的入口例程里（`triple_jsr_9fbf` 最多一条带 905 笔，另 `slot_timer_clear_8397`／`slot_init_tail_b_cold_83de`／`pose7scale_a_87bf`），而"handler 是否含运动尾"的静态判法三条互斥（idiom span 扫 `jsr $9E38`＝29、线性走到首个 `rts`＝69、P5b9 动态反查＝7）⇒ 静态集合不能用来派生内核入口。
② 自查给口径与命中数，不给感觉：`grep -nE "handler|rout|scan|station|bit7"` 打在运动侧六模块上，非注释命中只有 `mlayer.rs` 的 11 处（全是 `$0043,x` 那个路由索引字节本身：`zp_route()` 地址／`applied_route` 计数／`route` 槽数组＝被写的状态量，不是判定）与 `angletable.rs` 的 8 处（报表字段与计数，含 `masked_bit7_set`）；`motion.rs`／`distcell.rs`／`prgimage.rs` 非注释命中 0，`game.rs` 的 `tick()` 体内只有四行相位注释。发起层再补一刀：`src/` 里除 `motion.rs` 把已入队的一笔开成 step 与单元测试外**没有任何一处构造 `Move`**，`request_move` 在 `src/` 内**零调用** ⇒ 模型一个运动事件都不自己发。⇒ 那四类站点既不会被漏掉也不会被重复计入，证人就是 `model_runs_the_motion_phase` 已钉的 census（1623 入口／712 笔 `d==0`／开步 911 收步 911（773 同帧、138 跨帧）／1822 写回＝2×911／`refused==0`／`stale_steps_closed==0`）。
③ 顺手钉住一条容易混的界线：本 crate 唯一 handler 形状的事件是 `R-FACE-1` 的 `AttrEvent::Run{member,window}`，那个 handler ＝**行解释器重派发头 `$AE66` 的八个表成员**（`K0/K5/K6/K12/K13/K14/K15/K16`），与 P5b91 说的 page-12 扫描路由 handler 不是同一个派发器；且 `mlayer` 写的角度刻意不接 `request_move`。两个"handler"不得互冒充，成员数 8 也不得去对运动尾数 7／静态 29／69。
④ 新登记 `DIST_READ_ROWS` 行 **D-9**（`Unmodelled`）：`behaviour` 两半不合并（站点清单与 29/69/7＝引用，P5b91 自己 12 条带的读数；消费 census＝band 0 现算，`tapes/trace_play1_v3.jsonl` 锚点 3226→6000）；`why_not`＝内核行只有 `slot/θ/d`，模型分不清调用者，硬造归属谓词＝把派发器建模进来（R-MOVE-2 的空座位）并顺带判"那批站不产生位移"，与 P5b91 量到的相反；`closes`＝内核行带调用者站字段的 golden，或其站级调用者通道钉在 band 0。★射程里写死：`stale_steps_closed == 0` 是这条带的 census 不是法则，refusal 路径今天只被那条单轴单元测试走到 ⇒ P5b71 §1"一次执行窗至多一次运动内核"不能反过来当**生成**内核调用的许可。
⑤ 本批真正的落地物（自查查出来的没牙处）：读寄存器此前只要求 `DIST_READ_ROWS.len() >= 6`，`Modelled` 行有符号存在性检查、`Unmodelled` 行连名字都没有 ⇒ **删掉一行开放缺口不红**＝缺口的另一种隐式补 0，与 P5c24 那条口径同族。修法＝`REGISTER_ROWS` 逐 id 钉（`D-1..D-9`，钉 id 不钉条数，改号不能靠保持宽度蒙过）；牙＝电池 `N1`（改名）红、`N2`（整行删）红，N2 锚点是开跑时从 pristine 文件切出的整行文本，不手写第二份。
⑥ bit5 与地图引用口径：P5b91 的同状态同 d 正反对照（`advance_p1 s2 h0 d0`：0 侧 352 次全路由／1 侧 7 次零路由，证人 `$81` 与 `$a1` 只差 bit5）只当引用——无定点干预、写手未取 ⇒ 不新建行、不接 `Game::tick()`，等 P5b92 的 L3。引用 P5b90 地图 bit5 栏改口径：那栏含 `bit7=0` 的门读（`poke_lvl2` 14／`advance_p1` 21），P5b91 只数 `BPL` 落穿后的（7／14）⇒ **"读到过" ≠ "参与了判定"**，P5c38 ⑤ 表里 bit5 那行以后按 P5b91 引。
⑦ 闸门：`cargo fmt` 干净、`cargo clippy --all-targets -- -D warnings` 0 条、`cargo test -p double-dragon-ii` **489 passed／0 failed／1 ignored／25 套件**＝与 P5c38 同数（本批零新增测试条数：落地物是一行寄存器行＋一条被钉死的既有腿）。电池 12→14 格：BASE=1／CAUGHT=12／SILENT=2（M10 恒等改写、M12 无牙登记）／MISSED=0／BAD=0，开跑前后各核一次逐文件 pristine sha256（承接第八十四段那条）。
⑧ 本批不证明：调用者分类（golden 无此字段）；`stale_steps_closed == 0` 是法则；bit5 语义；29／69／7 谁对；带 1/2/3（`tapes/` 无 golden）；`triple_jsr_9fbf` 那批站点行为（0 引用，只登记存在）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、`implementations/js/**` 只读、sabotage 零改动零 stage。

## 第八十七段（本批＝P5b92 扫描门 `$003C,x` bit5 的定点干预＝L3 正反两向×两条带；远端 `a44c868`，基线 origin/main `ceeac8b`＝领域线第八十六段）

① 问句＝当拍把某槽 `$003C,x` 的 bit5 单独翻一下，扫描环当拍的路由会不会跟着翻（P5b91 只有自然样本的正反对照＝观察层；P5b10 对 bit7 做过干预，bit5 欠着）。新量具 `tools/p92_bit5_intervene.js`：一进程一台 Machine／一条带／一种模式，干预写在 `ph$0805A LDA $003C,Y` **执行前**，写完才读回 `v` 记账（账上是 CPU 真读到的值），`--mode ctrl` 同钩同写路径只把原值写回原处＝机制中性对照，base 与 int 必须同 `--frames` 预算；判据 `evidence/p92_int_check.py`（C1..C10）＋电池 `p92_battery.py`＋验收 `p92_runs.sh` 七步＋名册 `p92_caseset.txt`。

② 四案例四个方向都翻对：A `tape_fuzz_long` f2600 槽6 第547次门读 tk546 f2159 `$a0`→`$80` ⇒ 该拍该槽**新出现** h0 路由＋内核入口 `ph$081ed`；B `tape_advL4` f4200 槽6 第642次 tk641 f3582 同形；C fuzz 槽0 第116次 tk115 f369 `$80`→`$a0` ⇒ 该拍该槽路由与内核**都没了**；D advL4 槽0 第116次 tk115 f2530 同形。四案例共有：干预点前与 base **逐条相同**（A 前 6404 条／B 前 7861／C、D 前 1036），首差异正是声明那次门读且两读数异或恰为 `$20`；同拍其余槽的门读／路由／内核逐条相同；**Δ拍数=0**（时间轴没被挪动，"同一拍"可比）。结构不对称：扫描环按 Y 升序、路由就在本槽门读后立刻发生 ⇒ 槽 6 案例里同拍前六槽天然落在干预点之前，槽 0 案例里可比的是同拍其后的槽 1..6。

③ ★base 的「句柄→同拍内核」二分表（C6 的预言表，不来自静态 span 扫描）：fuzz 100% 带内核句柄 `0,1,2,8,19,27,34,53`／0% 的 `6,13,18,20,21,25,38,45,51,57,59,75,89`；advL4 100% 的 `0,1,2,26,27,30,31,56`／0% 的 `18,20,21,22,23,24,25,38,45,47,49,51,61,78,79,80,87,89,127`；两带各 21／27 个被路由句柄，**混合＝无** ⇒ 这两条带里"一条路由当拍进不进内核"由**句柄**决定不由槽决定（h0 在槽 0/2/3 上都 100%）。被翻出来／被删掉的那条路由该不该带内核先由 base 自己的观测给数（h0 230/230、166/166），干预流四发四中。

④ ★发散范围：抹掉被干预位后决策拍现场逐字符相同，但四个案例的首个发散拍**都在下一拍**（tk547/f2161、tk642/f3584、tk116/f371、tk116/f2532）＝原程序自己的状态维护立刻接手；全带 Δ（A 放行+27 路由+27 内核+27／B +15 同形／C 放行−288 路由−288 **内核+31**／D −412 −412 −254）不能读成闸门效果量，C 那条路由少 288 却内核多 31 就是机器整条走岔的明证，本批只认当拍那一条、不归因。

⑤ ★本批最直接的缺口：四案例干预拍上 `d=$0316,slot` 全是 0 ⇒ 内核按 R-MOVE-1 已证规则在入口早退，"翻一位能改变位移输出"这句话**没有证据**；bit5 写手与玩法含义仍未取证（本批是**我们**写了这一位，不是观测到原程序写它）；bit5=1 且 bit7=1 的自然样本两条带都只在**槽 6**，置位方向只在**槽 0** 做过；观测带 2/33，advL4 只跑到 4200/11200（发表锚不适用）。

⑥ 交付＝`bash evidence/p92_runs.sh /tmp/p92_acc` 七步 ALL STEPS PASS rc=0：七挂点字节形态＋签名 7/7 全库唯一＋`JSR $80AD` caller 唯一（现算）；10 条流 A/B 两跑逐字节相同；判据 FAIL=0；两档判据 stdout 逐字节；电池 14 格＝BASE1／CAUGHT10／REGISTER1／VACUOUS1／THROW1／BAD0；独立通道复核（不经判据）Δ拍数=0／读数只差 bit5／当拍路由按预测增减；`p92_checksums.txt` 21 行含 12 条 `input:`（2 条带原件＋10 条 A 档流，行内只写文件名）。量具自纠六条见文档 §8（两跑报告把 `A_/B_` 前缀印进 PASS 路径＝第④步自己假红；槽 0 干预时拍首指纹采在写之后使"首个差异"变成指纹；`--at` 越界会静默变空干预＝改由 C3 判红）。

⑦ 下一批候选：bit5 写手取证（P5b91 开放项未动，槽 6 那个 `$a0` 形态从哪来）；补一个 `d>0` 且句柄∈带内核表的干预案例（补 ⑤ 的缺口）；候选派发模型剩余 L2 腿。**R-MOVE-2 命名条件不变**：L1 集合恒等（P5b9）＋ L3 干预（P5b10 bit7、本批 bit5）已齐，但"谁发起逻辑 tick"（调度层）与"参数从哪来"（生命周期）仍是独立问题，不并进同一条规则。并行线＝领域线最新 `e734f4f`（P5c39 内核调用者宽于被路由 handler）、sabotage 最新 `ceeac8b`（P115a），本批零触碰两者写域。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、`implementations/rust/**` 属领域线、sabotage 零改动零 stage。

## 第八十八段（本批＝领域线 P5c40：**bit5 的 L3 到了，但它落不进我这台机器**——登记成引用档 `SCAN_GATE_BIT5_SETS`，而"落不进"是量出来的，不是申辩；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `0ab662a`（5 路径逐文件 blob 5/5 SAME，基线 origin/main `13c4983`），契约＝`specs/gamediff` P5c40）

① 触发点＝P5b92 交来的 L3（`$003C,x` bit5 定点干预：正反两向×两条带、Δ拍数 0、ctrl 写回原值的流与基线逐条相同）。P5c39 §⑥ 写过"等 P5b92 的 L3 再谈登记"，本批＝那次登记；但登记的主体是**射程**，不是那条结论本身：本 crate 唯一能读的 `$003C,x` 是帧末采样，而在钉住模型的那条带上 bit5 根本没有样本。
② 现算（不写"复算不了"，写"量出来"）：新量具 `golden_audit::bit_domain`（与既有 `bit_frames_by_slot` 并列的第二个读者——后者问"这位置起多少帧"，前者问**整字节取过哪些值**以及置起的样本是不是"整格 0xFF"那些行）。band 0（`tape_play1`）v2 golden 6000 帧×7 槽＝42,000 个样本：`$003C,x` 值域**恰好 4 个值**（`0x00` 30,410／`0x80` 5,980／`0x81` 5,582／`0xFF` 28）；bit5 置起 **28 笔**＝f0/f1/f2/f3 × 7 槽，且这些行的**每一个**采样字节（七槽 `occ`＋`mflg`＋`sflg`＋`beat`＋`st`＋`mode`）都是 `0xFF`＝模拟器 RAM 复位值（`memory.js fill(0xff,…,0x2000)`，与 P5b63 §3 给 `$0446,x` 初值 0xFF 同一条来路），不是程序写的值；`AXIS_BAND` 内 bit5 样本 **0**（同窗 bit7 样本 7,119／16,611 ⇒ 这条量具对该字节并不瞎）；v3 文件逐字段相等＝同一台机器的第二个读者。★口径警告进注释：`occ` 采在 `ours.frame()` **之后**，取证线采在 `ph$0805A` **之前** ⇒ 这条读数不能反驳他们在 fuzz_long／advL4 量到的 88／60 笔门读，只能说"我这带的帧末采样里没有它"（与 `pad` 那条帧末限制同族）。牙＝`occ_bit5_never_leaves_the_reset_rows`。
③ 为什么是第三个寄存器而不是往 `INTERVENTION_LEGS`／`INTERVENTION_CONTRASTS` 塞一行（三条形状理由，不是偏好）：带号空间不合（腿跑在 `tape_fuzz_long`／`tape_advL4`，不在我的 0 play1／1 long／2 advance_p1／3 bot9 里 ⇒ 新档按 **tape 名**登记）；`low7`／`handler`／`body` 无可填值（bit5 这条腿的句柄是实验的**答案**——清掉否决位之后冒出哪条路由——硬填＝伪造字段）；**极性反号**（bit7 置位⇒开窗，bit5 置位⇒关掉），复用 `ContrastRole::owed_window_delta` 会把四条腿全翻错。⇒ 新档 `SCAN_GATE_BIT5_SETS`（两带×各两腿 `Bit5Poke::{Set,Clear}`）＋`scan_gate_bit5_findings` 十二条恒等，**全部不读 tape**：`gate_reads==7×ticks`、`passes==routes`、`bit7_reads≥passes`、`routes≥kernel_entries`、`bit5_reads>0`、拍数≤帧预算、句柄表是不含混合的**划分**（两表不相交且并起来＝被路由数）、每腿预测句柄必须落在某一张表里否则"预测无来源"（＝P5b92 §3 拒绝"拿静态 span 扫描猜 M"那条）、门读序==拍+1、清位腿必须落天然槽 6、`xor==0x20`、`first_divergent==tick+1`、`d!=0` 而无 transform 读数即红、`writer_evidenced` 一旦为真即红。★**全带 Δ 故意不入档**（A +27/+27/+27、C −288/−288 而内核 **+31**、D −412/−412/−254）：任何留在档里的聚合数都会被下游读成闸门效果量，要引去引文档 §5。射程函数 `gate_read_channel_for_tape` 恒 `None`＋目录哨兵（`tapes/` 今天只有 `trace_play1*`；出现 `*fuzz_long*.jsonl`／`*advL4*.jsonl` 即红——那时先裁"帧末采样算不算门读"，不是自动升档）。
④ 顺带把扫描环现算了一遍（引他们的分支计数之前先自查，P5b69 §6 第 19 条）：`node tools/dis_span.js 0x08048-0x08078` ⇒ `ldy #$0 / lda $003c,Y / bpl next / and #$20 / bne next / tya / pha / jsr $80ad / pla / tay / next: iny / cpy #$7 / bcc`。他们以计数发表的三条恒等各有**静态理由**：每拍恰 7 次门读且 `Y` 不越界（循环体）、`ph$08063` 执行数＝放行数＝路由数（体内一条 `jsr`）、**bit7 是许可、bit5 是否决**（两条分支朝同一处跳、条件相反）⇒ 我档里那条反号从措辞变成 ROM 读数。新 `ROM_CLAIMS` 行 token `$8065`、`verdict=Recomputed{tools/dis_span.js, 0x08048-0x08078}`；因引它的散文与 ledger 同在一个模块，**ledger 的 self-hosted 豁免 2→3**（`the_self_hosted_exemption_is_pinned` 的钉值，理由写在该测试注释里；抬号本身仍是一次显式编辑，不是洞）。
⑤ 回答 P5b92 第 1 条（句柄→同拍内核二分表 vs 我的 `D-9`）：**不冲突**——运动相不吃句柄／路由／站点（沿用 P5c39 §② 的 grep 口径：`Move {` 只在 `motion.rs` 排空队列与单测、`request_move` 在 `src/` 内零调用者）；但这次给出**量出来的不可复算理由**（②：那两带我无 golden；我读的 `p89_theta_bind_*.jsonl` 的 K 行只有 `slot/θ/d`，不带 `rp`）。⇒ 投一条请求同时闭两件事（`D-9.closes` 与 N-3 的 θ 载体）：**把 `rp`（返回址）＋句柄放进钉在 band 0（play1）的通道**，不要给 /tmp 现跑流（现跑流不入库＝不能当证人）。他们两带的结构读数（fuzz 门读 4,585＞路由 1,483＞内核 715；advL4 6,650＞2,197＞1,461）与 `D-9`"内核调用者宽于被路由 handler"**方向**一致——方向一致，不是数值复算。另：他们第 2 条"K 入口≠位移"在我这边早有同侧证人（`KERNEL_ENTRIES=1623`／`KERNEL_ENTRIES_ZERO_DISTANCE=712`／`refused_write_backs==0`），本批因此没有引入任何以 K 为事件源的写法。
⑥ 闸门：`cargo fmt` 干净、`cargo clippy --all-targets -- -D warnings` 0 条、`cargo test -p double-dragon-ii` **497 passed／0 failed／1 ignored**（P5c39 是 489 ⇒ **+8**：`tests/intervention_audit.rs` +7＝寄存器静默／四腿 id 与引用／门读通道与目录哨兵／腿只动 bit5 且零位移／多动一位即红／预测句柄无表即红／bit5 与 bit7 反号，`tests/tick_axis_audit.rs` +1＝②）。电池 14→20 格：BASE=1／CAUGHT=18／SILENT=2（M10 恒等改写、M12 无牙登记——**是没牙登记不是通过**）／MISSED=0／BAD=0；新增六格 M13 极性反转、M14 `bit5_reads=0`、M15 `writer_evidenced=true`、M16 bit-domain 少首行（28→21）、M17 band 过滤器盲掉、M18 ROM 行不写现算范围；开跑前后各核一次逐文件 pristine sha256（承接第八十四段那条）。
⑦ 本批不证明：bit5 的写手与玩法含义、它在别的槽／别的带上的行为（自然样本只在槽 6、置位方向只在槽 0、覆盖 2/33 带）；"翻一位会改变位移"（四腿当拍 `d` 全 0，`transform_events` 全 `None`）；帧末采样之外的 bit5（②的口径警告）；他们的句柄→内核表（0 复算，只登记并给出我侧不可复算的度量理由）；`mixed==0` 是机制而非这两条带的观测。R-MOVE-1 数值律一字未动。
⑧ 并行线＝取证线最新 `a44c868`（P5b92）、sabotage 最新 `13c4983`（P117a），本批零触碰两者写域；共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、`implementations/js/**` 只读、sabotage 零改动零 stage。

## 第八十九段（本批＝P5b93 bit5 定点干预的观测面推到坐标写回件＝翻一位挡掉一次真位移（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83-p92 的 tools／evidence 一字未动、sabotage 零改动零 stage）：新量具 `tools/p93_bit5_motion.js`＋判据 `evidence/p93_motion_check.py`（C1..C12）＋选取器 `p93_case_scan.py`＋电池 `p93_battery.py`＋七步验收 `p93_runs.sh`＋名册 `p93_caseset.txt`；代码件远端 `f604c59`（10 路径逐文件 blob 10/10 SAME，基线 origin/main `6786c65`＝sabotage P118a））

① 问题＝P5b92 留下的最直接缺口：四条置位向案例的干预拍 `d=$0316,slot` 全是 0 ⇒ 内核按 R-MOVE-1 在入口早退，「翻一位能改变位移输出」当时没有观测。本批把观测面从内核入口推到内核尾部的四条坐标变换件（T 事件），15 挂点＝扫描环 7＋`$9E38` 入口＋四条体的入口与体尾 RTS，另加每拍 39 字节现场指纹与七槽 24 位坐标快照。
② 静态＝四条体逐指令核对（各 11 条）＋体尾 RTS 位置＋15 挂点 8 字节签名全 PRG 唯一＋`JSR $80AD` caller 唯一 `ph$08065`。件表：X+ `ph$09F30`/rts `$09F49`、X− `$09F64`/`$09F7D`（乘积 `$30:$2F`，坐标 `$A4:$77:$80`）；Y+ `$09F4A`/`$09F63`、Y− `$09F7E`/`$09F97`（乘积 `$2C:$2B`，坐标 `$89:$92:$9B`）。
③ ★体的算术＝把 16 位乘积整段加／减到 24 位坐标的**低两字节**（低字节是 `$A4`/`$89`，不是中字节）：全带逐事件 Δ＝±乘积 fuzz_long 972/972、advL4 2620/2620，另一轴 Δ=0，两带非四臂调用者 0，槽位错配 0。
④ ★主证人（C11）＝四条 setb5 全是 base 当拍内核 `d>0`（4/2/4/4）且当拍有两次写回（Δ 362,-362／181,-181／362,362／510,0），int 侧路由／内核／写回一起消失＝抹掉一位真的挡掉了一次位移；两条 clrb5 放行后新内核入口 `d=0` ⇒ 无写回（这两带没造出「放行造位移」，与该句柄 h0 的 `d>0` 率 17/230、15/166 同向）。内核预测 6/6、位移输出预测 4/4（选取规则 R0 隔离／R1 setb5 向／R2 clrb5 向／R3 每带三条，落点不是手挑）。
⑤ ★顺带读数（文档 §5.1，只记现象不取因）＝四条 setb5 流在决策拍之后门读条数与 base 完全相同（546/518/2198/2191），但 bit7=1 的读数全部带 bit5=1（136/136、128/128、374/374、373/373；同窗 base 是 58/136、54/128、60/590、60/589）⇒ 放行 `p=1` 计数为 0，其后整带的路由／内核／写回全 0（base 同窗 78·41·26／74·37·18／530·414·766／529·413·764）。没取其后 bit5 的写手，也不与 base 侧自然出现的 54~60 次 bit5=1 归为同一机制。
⑥ 坐标快照＝setb5 被干预槽在下一拍分岔（tk577/581/636/637），clrb5 要 27／15 拍（tk573/tk656）。全带 Δ（放行/路由/内核/写回）−79/−79/−42/−28、−75/−75/−38/−20、−531/−531/−415/−768、−530/−530/−414/−766、+27/+27/+27/0、+15/+15/+15/0，超出当拍一条的差额不归因（机器自己走岔）；三条 ctrl 与 base 逐条相同（fuzz 8410、advL4 13878）＝机制中性。
⑦ 交付＝`bash evidence/p93_runs.sh` 七步 ALL STEPS PASS rc=0：静态自检＋14 条流 A/B 两跑逐字节＋判据 FAIL=0（流 14／组 2／内核预测 6／位移输出 4）＋两档 stdout 逐字节＋电池 18 格 BASE 1／CAUGHT 14／REGISTER 1／VACUOUS 1／THROW 1／BAD 0（本轮三条新腿 BA12→C11、BA13→C12、BA14→C11 各有格子）＋案例落点等于 R3 推导（2 组）＋6 个干预点独立通道复核（位移输出 4/6）＋checksums 自对账 26 行含 16 条 `input:`；现产流不入库。
⑧ 量具自纠十条（文档 §8）＝Δ 公式首版写成 ±乘积`<<8`（写错那版恰好只在乘积为零时对，`prodOk` 与 `dZero` 计数相等就是信号）／BA13-BA14 宿主两次改（打 base＝红集带出 C2/C7；四条 setb5 int 流在决策拍之后一条写回都没有＝构造不出"决策点之后的写回"⇒ 换 `int(clrb5/advL4)`，其决策拍后有 461 条 Δ≠0 写回、377 条同拍同槽带写回的内核入口，判据与预期红集一字未动）／BA14 只挑该 (拍,槽) 唯一内核入口（C11 的 `kmap` 后写覆盖会让变异没牙）／★选取器的名册对账腿首版拿文件名去查 (带,预算) 索引恒得空集＝这条腿此前一次也没跑过，修完两条带各自的三个 int 落点才逐条对上 R3。
⑨ 本批不证明：bit5 由谁写（P5b91 起欠）；不能由两条 clrb5 说「bit5 与位移无关」；不证 16 位乘积怎么由 θ,d 算出（R-MOVE-1 另有数值证人）；全带 Δ 不是闸门效果量；带覆盖 2/33、`tape_advL4` 只跑 4200/11200；R1 候选全在槽 0、R2 候选全在槽 6；玩法后果不证；不据此命名 R-MOVE-2／R-MOVE-3（谁发起逻辑 tick 与参数生命周期仍是独立问题）。
⑩ 下一批候选＝bit5／`$003C,x` 写手取证（含 §5.1 那条"其后整带不再放行"的写手）、调度层（bank7 `log$EC00–$ECFF` 谁发起逻辑 tick）、其余 `$0316` 写手站的参数生命周期；三者保持独立，不并入同一条规则。并行线现查＝领域线最新 `0ab662a`（P5c40， HANDOFF 第八十八段它已用掉，本段起第八十九段）、sabotage 最新 `6786c65`（P118a），本批零触碰两者写域；共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第九十段（本批＝领域线 P5c41：**写回流与坐标采样这对通道第一次对上**——Y 由写回阶梯完全解释、X 不被解释（钉死），并登记取证线 P5b93 三条读数的射程；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `bc3165e`（2 路径逐文件 blob 2/2 SAME，基线 origin/main `21f5f81`＝sabotage P119a），契约＝`specs/gamediff` P5c41）

① 触发点＝P5b93 交来的三条读数（①写回件的算术与逐笔 Δ、②两带内四条体无四臂之外调用者、③bit5 到 L3）。逐条核过我侧现状后的判定只有一条是"缺东西"：**缺的不是事实，是一对通道**。crate 里三条通道两两对拍此前只有两对——机器档↔tape 事件（`machine_grid_agrees_with_the_played_tape`）、模型↔tape 坐标（`model_runs_the_motion_phase` 闸门 2）；**"tape 事件流↔tape 坐标采样"从没对过**，而那恰好是唯一不带模型的一对。新证人＝`tests/machine_grid.rs::write_back_ladder_explains_every_y_level_and_no_x_level`。
② 阶梯恒等式（帧粒度、逐槽）：通道一从锚帧 f3226（＝`model_vs_trace.rs` 的 `ANCHOR`，故意同一份样本）按 `mev` 流序对该槽该轴累加观测 `delta` 取集合（含 0 级）；通道二是同槽每帧末 `Coord24::delta_from(锚帧)`。断言 Y 侧两集合相等（子集＋基数）且落阶外笔数钉 0，X 侧同一把尺子必须仍量出污染。读数（band 0 `trace_play1_v3`，f3226..f5999，槽 0/2/3）：样本 **16,644**（3 槽×2,774 帧×2 轴，`LADDER_SAMPLES` 钉死）／Y 写回 212·342·357＝**911**＝同带闭合步数，X 逐槽同数⇒"一步一轴一笔"由数据作证／Y 阶梯 **107** 级／帧末 Y 落阶外 **0** 笔（8,322 个 Y 采样）／帧末 X 落阶外 **2,674／2,548／2,723** 帧、X 有 **142／267／259** 级是写回流从未产生（全钉）。读法要紧：他们是**逐笔括弧**（件入口→RTS），两笔之间别的代码写什么它看不见；我是**帧末**口径，看得见 ⇒ "写回流解释坐标"这句只能对 Y 说，X 上 `$A4,x` 与步行动画共用（v3 limitation 2／P5b6 §4，`x_mismatches==6848` 早钉）。
③ 第①条（体的算术）：四条体在 `ROM_CLAIMS` 早有四行现算，本批再按 P5b69 §6 第 19 条现算一次 `node tools/dis_span.js 0x09f30-0x09f97`，逐指令相符（`clc/adc/adc/adc #$0`、`sec/sbc/sbc/sbc #$0`，X `$A4/$77/$80`、Y `$89/$92/$9B`，乘积 `$30:$2F`／`$2C:$2B`）⇒ 我**不照抄**他们聊天里"整段加减到**低两字节**"那句，以其证据文 §2 第 45 行为准（同句下半句"低字节进位经中段进到最高字节"），因为"只动低两字节"＝说最高字节的进位会被丢掉，而我 `Coord24::plus` 是 24 位回绕（`write_backs_are_24bit_accumulation_including_the_wrap_cases` 已用 16 个注入起点把两个回绕方向机器执行过）。
④ 第②条（无四臂外调用者）：**不冲突、也不构成我侧复算**——他们的单位是"件的调用者"，我这条 X 行正说明"件的调用者"与"坐标的 mover"不是一回事；Y 侧我这边是更强的同方向观测（8,322 个帧末采样里 Y 移动 0 次落在某笔四臂写回之外）。我无那两带 golden，故只登记不升档。
⑤ 第③条（bit5）：只按"**挡掉**"引——四条 `setb5` 全是 base 当拍内核 d>0（4/2/4/4）且当拍两次写回（Δ 362,−362／181,−181／362,362／510,0），干预侧路由／内核／写回一起消失；两条 `clrb5` 放行后内核 d=0 ⇒ **没有"放行造出位移"的正样本**。crate 一个字不加：P5c40 的 `writer_evidenced=false` 钉值与"一旦为真即红"的恒等腿照在（电池 M15 会红），他们 §5.1"其后整带 bit5 全开"未取因，我不读成任何东西。
⑥ 两条请求（只要他们已在采的字段）：(1) **`$9B`（Y 的进位延长字节）在 fuzz_long／advL4 是否曾非 0、哪些帧**——本带每个已初始化样本 `$9B==0`（`third_coordinate_byte_sits_below_x_and_above_y` 已把这条限制写死：Y 第三字节的位置只靠两条写回链＋机器档注入起点撑着，无动态证人），他们既已逐笔记件入口与 RTS 的前后三字节，报这一句零成本；(2) P5c40 §⑤ 那条照旧有效——**`rp`（返回址）＋句柄放进钉在 band 0（play1）的入库通道**，闭 `D-9.closes` 与 N-3 的 θ 载体，不要 /tmp 现跑流。
⑦ 闸门与电池：`cargo fmt` 干净、`clippy --all-targets -D warnings` 0 条、`cargo test -p double-dragon-ii` **498 passed／0 failed／1 ignored**（P5c40 是 497 ⇒ **+1**＝②的新证人）。电池 7 格（改 `src/trace.rs` 与 `tests/machine_grid.rs`，开跑前后各核一次逐文件 pristine sha256）：BASE=1／**CAUGHT=5**（L1 Y 坐标低两字节交换、L2 `mev` 把 Y 笔记成 X、L3 观测 `delta` 丢符号、L4 X 污染普查不再采样、L7 锚帧那行不进样本）／**SILENT=2**（L5 占用位过滤器盲掉——槽 0/2/3 自锚帧起每帧都占用；L6 丢掉级数相等那一半——本带每个级都在某帧末达到。两格**都是没牙登记，不是通过**）／MISSED=0／BAD=0。
⑧ 本批不证明：任何单笔写回的**帧归属**（某个级可能在事件那帧、也可能更晚才在帧末出现，v3 limitation 6＝流有序、帧桶无序；阶梯只说"坐标只在阶梯上"）；内核何时运行、谁决定它运行；`$9B` 的动态存在（⑥第 1 条）；X 侧任何东西（钉的只是污染计数）；他们那两带的 972/972 与 2620/2620（0 复算，本批是把逐笔恒等换成本带帧粒度恒等）；bit5 的写手与玩法含义。`R-MOVE-1` 数值律一字未动。
⑨ 并行线现查＝取证线最新 `f604c59`/`81fdf20`（P5b93，段八十九）、sabotage 最新 `21f5f81`（P119a），本批零触碰两者写域；共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、`implementations/js/**` 只读、sabotage 零改动零 stage。

## 第九十一段（本批＝P5b94 扫描门字节 `$003C..$0042` 的全写手账＝谁写、动哪几位、写完还管不管（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83-p93 的 tools／evidence 一字未动、sabotage 零改动零 stage）：新量具 `tools/p94_gate3c_ledger.js`＋判据 `evidence/p94_ledger_check.py`（C1..C12）＋电池 `evidence/p94_battery.py`（16 格）＋八步验收 `evidence/p94_runs.sh`＋跑名册 `evidence/p94_caseset.txt`；代码件远端 `07ca5ab`（9 路径逐文件 blob 9/9 SAME，基线 origin/main `0f4a166`＝sabotage P122a））

① 问题＝P5b91 起欠的那笔账。P5b10 的定点干预与 P5b92／P5b93 的位移输出都只翻位、不查写手，于是三种读法都没被排除：位每帧被程序刷新、位只在特定事件被改、位写完就搁下。三个问句：Q1 谁写这七个字节（逐笔归到指令起始 PC，未反解必须 0）；Q2 每笔动了哪几位；Q3 一位写完是不是就没人管了。三条都是账目问题，判据全部由判据侧从事件重算，不采信采集器汇总。

② 名册与口径＝对 a=$3C..$42 逐字节取 `selector_static` 写形态站并集现算 324 站（形态分布 z:165 X:63 A:52 I:19 a:12 Y:2 J:8 B:3），实挂 325＝＋1 个声明别名族 `ph$1d7fb sta $0,X`（操作数写的是 `$0000`，X 跑到 0x3C..0x42 才落进本区间，boot 那 7 笔全出自它，静态名册按操作数抓不到）；153 站是数据区假形、该物理页没编译，通道 B 不记。三通道＝A `bus.write` 观察者＋post-PC 回看 1..4 字节反解指令起始 PC／B `cpu.compiled[ph]` 执行钩 × 形态因子（RMW 2、纯存储 1）／C 判据按事件自带 `ob+md+x/y` 独立重算 ea。两种 PC 分栏：`ph`＝指令起始 PC，`wpc`＝事件 PC＝起始＋长度。干预直接改内存不经 `bus.write`，不进写手账；`ctrl` 档钩照挂、写回原值。

③ ★账目（Q1）＝两带 base 全带 883／1309 笔总线写，活跃站 26、未反解 0、链失配 0；每字节写手数 `$3c:4 $3d:3 $3e:9 $3f:8 $40:5 $41:5 $42:7` 两带逐字节相同。幂等同值大站 `ph$1254a sta $3e,X`（宿主 `slot_service_a470`）占 825/883 与 1244/1309，全部 `0x81→0x81`、只碰槽 2 与槽 3 ⇒ 任何"某位每帧被刷新"的读法在这一站上都不成立。boot 清块恰 7 笔 `0xff→0x00`（f4，覆盖七槽，也是七个字节在带内的第一笔写）。

④ ★位语义（Q2）＝运行期写只动过 bit0／bit5／bit7（fuzz 4/8/17 笔、advL4 6/8/19 笔），写进去的值只出现过 `00 01 80 81 a0` 五个。bit5 运行期落点只有 `$42`（槽 6）：置位站只有 `ph$188aa`、清位站只有 `ph$188b8`，同宿主 `p1_service_8897`（把 boot 清块算进来才是七字节全动）。bit7 置位站族 `{188aa,192f9,19609,1ef69}`、清位站族 `{08ac1,188b8,18f1d,1d7fb}` 两带相同（C9）。`$3d/$40/$41`（槽 1/4/5）运行期只被写过 `0x00`＝这两带里这三个槽的门字节从没出现过 bit7=1；通过放行的门值形态只有 `0x80`/`0x81`。

⑤ ★时间线（Q3）＝每字节首笔都是 boot f4。槽 0 的 `$3C` 一生只被写一次（`ph$19609` `0x00→0x80`，fuzz f353／adv f2514，都落在 `player_spawn_init_95ad` 那次出生初始化），此后直到带尾 0 笔写。干预落地之后：setb5 fuzz f2259 与 adv f3570 之后该字节 0 笔写（那一位一直保持干预后的值到带尾）；clrb5 fuzz f2159 之后 8 笔（`ph$188b8`×4、`ph$188aa`×3、`ph$18f25`×1）＝槽 6 本来就是唯一有 bit5 自然写手的槽。递给领域线的一条读数：若领域侧要表达"玩家槽一旦被挡就永久不再运动"，其机器依据是"没有写手"，不是"谁清了位"。

⑥ ★勘正 P5b93 §5.1（不动已发表文件，只在本批文档 §6 收窄读法）＝原句"其后整带每一次 bit7=1 的门读都同时带 bit5=1，于是七槽全部不再通过放行；谁在这些拍上把各槽的 bit5 置起来＝未取证"要改两处：(a) 该窗口内 bit7=1 的门读只有两路（fuzz 136 条＝槽 0 的 78＋槽 6 的 58；adv 374 条＝314＋60），其余五槽本来 bit7=0，压根没进放行判定；(b) 槽 0 那个 bit5=1 就是我们自己在 f2259／f3570 写进去的（干预不进账），且 f2259 之后两带都没有任何一笔针对 `$3C` 的总线写，槽 6 的 bit5=1 全部来自 `ph$188aa` 这个只写 `$42` 的自然写手 ⇒ 不存在"逐槽置 bit5"的机制，也就没有"谁置的"这笔待取的账。

⑦ 交付＝`bash evidence/p94_runs.sh` 八步 ALL STEPS PASS rc=0：① 自检 PASS（名册 324 站现算＋别名族逐字节＋ea 复算覆盖七字节）② 6 条流 A/B 两跑逐字节 ②b 用已发表的 `p93_bit5_motion.js` 现跑跨批证人流 5 条 ③ 判据 FAIL=0 OBS=0（流 6／组 2；C11 门读 fuzz 4585 条失配 0、adv 6650 条失配 0）④ 两档 stdout 逐字节 ⑤ 电池 16 格 BASE 1／CAUGHT 13／REGISTER 1（改 `callers` 报告逐字节不变）／VACUOUS 1（改站级末写帧不变）／THROW 0／BAD 0 ⑥ 名册逐条对上＋2 组 Σ 闭合＋14 笔 boot 清块＋2192 笔写入的"起始 PC／事件 PC"由静态反汇编独立反查＋bit5 运行期 16 笔（置/清站唯一）＋3 个干预点 iv 之后写数独立复核 ⑦ checksums 19 行含 10 条 `input:`（流 6＋独立带 2＋跨批证人 2）；现产流不入库。

⑧ 量具自纠十五条（文档 §8），最值钱的四条＝事件字段 `post` 与写回值重名，把写手 PC 栏覆盖掉（症状是 C6 链断裂假红）／⑥ 那条 `parseInt(e.wpc,16)` 拿到带 `ph$` 前缀的字符串得 NaN＝这条独立反查腿在改名之后一次也没跑过／⑦ 的 `case "$tb,$md" in ""*,*|…` 拼出来就是 `*,*`，凡行必 `continue`，于是跨批证人的 `input:` 整段没登记而 ⑦ 照样绿（现补一条 input: 条数等式＝跑名册＋独立带＋base 行）／判据或电池刚改过时 ③⑤ 拿旧入库档逐字节比对会永久拦红（加 `P94_REGEN=1` 显式声明"刚改过"才刷新）。

⑨ 本批不证明：两带之外的写手集合（名册是全 PRG 并集，活跃站只有实测到的 26 站）；bit5 的玩法含义（为什么 `p1_service_8897` 要把槽 6 的 bit5 打开一段）与 bit0 语义；`$003C,x` 整体是不是"扫描门"取决于放行判定那条静态链的读法，本批只登记谁写它、动了哪些位；`$E0 bit4` 如何由 NMI 手柄状态产生；写手站自身的 caller 归属（归 P5b47／P5b53／P5b93）；不据此命名 R-MOVE-2／R-MOVE-3。

⑩ 下一批候选＝bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）、其余 `$0316` 写手站的参数生命周期（R-MOVE-2）、`$43,x` 的更新规则与状态转换（R-MOVE-3）；三者保持独立，不并入同一条规则。并行线现查＝领域线最新 `bc3165e`（P5c41，HANDOFF 第九十段它已用掉，本段起第九十一段）、sabotage 最新 `0f4a166`（P122a），本批零触碰两者写域；swashbuckler 线在共享 `machines/apple2-golden/` 上的改动与本线无关。共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第九十二段（本批＝领域线 P5c42：**扫描门字节 `$003C,x` 在我这条带上是静态状态**——帧末变化账整盘 9 笔、玩法带窗内 0 笔，"每帧刷新门旗"的模型在这条带上没有写手；并把 P5b94 的写手账登记进 bit5 引用档、改造成一条会红的腿；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `2c42b85`（4 路径逐文件 blob 4/4 SAME，基线 origin/main `d671729`＝sabotage P124a），契约＝`specs/gamediff` P5c42）

① 触发点＝P5b94 四条读数（写手账闭合：两带 base 883／1309 笔、26 活跃站、未反解 0／bit5 运行期只由 `p1_service_8897` 两站动、只落 `$42`／槽 0 的 `$3C` 一生一笔然后到带尾 0 笔／`ph$1254a` 那站 825 笔全 `0x81→0x81` 幂等）。核过我侧现状的判定：他们答"**谁写**"，我这边此前对该字节只有 P5c40 那一个**值域**读数，而**每帧被重写的字节与一次写完就不动的字节，四值域给出的是同一个答案** ⇒ 缺的是一个逐槽**变化账**。另有一处必须收口：P5c40 档里"写手未知"那句已经开始过期。

② 新读者＋新证人＝`golden_audit::byte_transitions`（与 `bit_domain`／`changed_frames` 并列的第三个读者；`band` **只过滤计数、不过滤扫描**，所以带首帧那笔仍与带前一行比，避掉 `changed_frames` 先切窗再 `windows(2)` 的缝）＋`tests/tick_axis_audit.rs::the_scan_gate_byte_is_written_once_and_never_touched_in_band`。读数（`tape_play1`，v2 与 v3 两份采样件逐字段相等）：6000 帧 × 7 槽整盘**只有 9 笔**——f4 七笔（程序自己那趟整页填充把仿真 RAM 的复位值 `0xFF` 抹成 0，与 P5b63 §3 给 `$0446,x` 初值的来路同一条）＋占用三笔（f20 槽 2、f3209 槽 0 与槽 3）；`AXIS_BAND`（f3227..5599）内**逐槽皆 0**；除 f4 之外 bit7 **无下降沿**（占用一旦被置起就从没被清）；值域恰 `{00,80,81,ff}`。⇒ 建模含义只有一条且是负面的：**任何"每帧重新求值／刷新槽位门"的结构，建模的是这条带上不存在的写手**。

③ 与他们名册的对账口径（两把尺子不可互替）：他们一笔＝一次**总线写**，我一笔＝两帧**帧末快照之差** ⇒ "一生一笔、之后不动"两边同形状＝**交叉证人，不是证明**；反过来他们那站 825 笔 `0x81→0x81` 幂等在我这边必然是 **0** 笔（同值写不产生帧末差），这个差本身就是表的读数。四个站名／例程名（`ph$188aa`／`ph$188b8`／`ph$19609`／`p1_service_8897`）**没有一个进 Rust 条件**，`writer_evidenced` 也没因他们有名册就改值。

④ 引用档改造（承重腿在这条）：`Bit5ScanSet` 加 `writer_stations_cited`／`writer_cell_cited`／`writer_host_cited`／`writer_note_cited` 四字段；腿＝`$0042 − SCAN_GATE_FIELD_BASE($003C) ＝ 槽 6` 必须等于同一行的 `natural_bit5_slot`——两个数出自**不同文档**（门读数 vs 写手站表），所以这是这批引用里唯一有牙齿的东西。新测试 `a_bit5_writer_cell_off_the_natural_slot_reddens` 三个方向都验（挪格／挪出七字节域⇒槽位变 `None`／只挪槽），且"只挪槽"按**恰好两条** findings 断言（另一条是原有的"清零腿必须落在自然槽"），第三条意外后果不许藏在噪音里。`writer_evidenced` 的注释口径改掉：从容易被读成"原程序没写过这一位"（那是 P5b92 §7 针对**他们自己那次 poke** 的原话）改成"**本 crate 没有通道观测过这个字节的任何一次写**"。引用注里必须留着 "no tape attribution"：他们把 883／1309 与 825/883 当**有序对**发表、从没说哪条带是哪个，我不猜（删掉这句＝电池 T6 红）。新常量 `SCAN_GATE_FIELD_BASE=$003C` 只把"格"折成"槽"，且 `$003C` 不在 `ROM_SCAN_PREFIXES`（`$80/$81/$9e/$9f`）射程内 ⇒ `ROM_CLAIMS` 无需加行（`attribution_audit` 在电池基线套件里，真冒出新地址 token 会当场红）。

⑤ 由这条腿问出的一条新问题（＋两条旧请求，全文见契约 §⑥）：既然 bit5 的运行期写手只落 `$42`＝槽 6，那 P5b93 §3 里"setb5 之后 bit7=1 的门读样本全部带 bit5=1、放行 0"那批样本**是否全在槽 6**？若是，其余六槽按他们自己的名册永远不会带 bit5 ⇒ "其后路由／内核／写回全 0"只能是"整机走岔"的读数而不是位5 造成的，他们那句"别读成全局停摆开关"于是有了名册级理由；另请把 883／1309 与 825/883 各自带名报一次。旧请求照旧：`$9B` 在 fuzz_long／advL4 是否曾非 0（P5c41 §⑥.1）、`rp`＋句柄放进钉在 band 0（play1）的**入库**通道（P5c40 §⑤）。

⑥ 闸门与电池：`cargo fmt` 干净、`clippy -p double-dragon-ii --all-targets -- -D warnings` 0 条、`cargo test -p double-dragon-ii` **500 passed／0 failed／1 ignored**（P5c41 是 498 ⇒ **＋2**＝②的帧末变化账、④的引用恒等腿）。电池 10 格（`/tmp/p5c42/battery.py`，改 `src/golden_audit.rs`／`tests/tick_axis_audit.rs`／`tests/intervention_audit.rs`，四套件基线绿，跑前跑后各核一次逐文件 pristine sha256）：BASE=1／**CAUGHT=7**（T10 槽 0 不进账、T2 带内过滤写成"或"、T3 相等判据写反＝没变也记成变化、T9 "除 f4 外无下降沿"的豁免指错帧、T4 引用格挪到 `$3C`、T5 自然槽挪到 0、T6 引用注删掉带归属警告那句）／**SILENT=3，全是没牙登记不是通过**（T7／T8 盲掉"本带从不出裸 `0x01`"与"从不出 `0xA0`"——两条本是钉死的四值域的直接推论，防的是**别的带**（他们那两带确实记到这两个值），不是这份代码；T1 丢掉变化账第一对行仍绿——f0..f3 四行全是 `0xFF`，那一对本来无变化可记，而首行内容另由 `reading.first` 钉住）／MISSED=0／BAD=0。

⑦ 本批不证明：**写手**（这条带上我没有写通道，帧内多次写在帧末不可见，站名全是引用）；bit5 与 bit0 的语义（本带从不出裸 `0x01`）；"门字节在所有带上都静态"（`fuzz_long`／`advL4` 没有我的 golden，9 笔与带内 0 笔都是 `tape_play1` 的读数）；f3209 那次占用的任何玩法解释（他们那侧叫 `player_spawn_init_95ad`，我这侧只看得见一个 `00→80`）。`R-MOVE-1` 射程一字未动、`R-MOVE-2／R-MOVE-3` 不命名、`Game::tick()` 一字未动。

⑧ 并行线现查＝取证线最新 `07ca5ab`/`1586fd2`（P5b94，段九十一）、sabotage 最新 `d671729`（P124a），本批零触碰两者写域；共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、`implementations/js/**` 只读、sabotage 零改动零 stage。

## 第九十三段（本批＝P5b95 运动内核目标槽 `$0019`＝写手账＋派发配对＋save/restore 括号＋定点干预 L3（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、p83-p94 的 tools／evidence 一字未动、sabotage 零改动零 stage）：新量具 `tools/p95_reg19_slot.js`（16 挂点＋A 总线／B 执行钩／C 判据三通道）＋判据 `evidence/p95_reg19_check.py`（C1..C12）＋电池 `evidence/p95_battery.py`（16 格）＋八步验收 `evidence/p95_runs.sh`＋跑名册 `evidence/p95_caseset.txt`；代码件远端 `85edbf9`（9 路径逐文件 blob 9/9 SAME，基线 origin/main `06ba738`＝sabotage P132a））

① 问题＝内核读到的目标槽是谁放进去的。`$9E38` 第一条指令是 `LDY $19`，四个坐标变换件体也都用 Y 变址 ⇒ `$0019` 就是内核的目标槽寄存器。四问：Q1 谁写 `$19`（逐笔归到指令起始 PC，未反解必须 0）；Q2 内核读到的槽等不等于派发站 `$80AD STA $19` 存进去的那个（逐次配对）；Q3 括号中间的写手怎么还回去；Q4 改 `$19` 会不会真改变位移落点（观测面推到坐标写回件 T）。四条都是账目问题，判据全部从事件流重算，不采信采集器汇总。

② 口径＝16 挂点逐点核字节形态＋8 字节签名全 PRG 唯一＋`JSR $80AD` 静态 caller 唯一 `ph$08065`（自检现算）；名册 `DR.census($19)` 写形态现算 191 站（z:162／X:27／a:1／Y:1）；三通道同 p94（A 总线观察者＋post-PC 回看反解起始 PC／B `cpu.compiled[ph]` 执行钩×形态因子／C 判据按 `ob+md+x/y` 独立重算 ea）。声明例外一站＝`ph$0ab12 asl $19`（宿主 `rot24_left_by_y`）已被地道层实现为手写例程，一次钩子执行＝整段 24 位旋转的内部写，两带比率同为 8 笔总线写／次执行，形态因子恒等对该站不适用（改核「n 整除 hit＋比率两带同形」）。

③ ★Q1＝两带 base `$19` 总线写 114,811／133,797 笔，活跃站 63／64，名册里 7 站是数据区假形没编译，未反解与链断裂 0／0。写手 Top＝`ph$1d12e dec $19`（mirror_sort_oam_y）42,240／23,936、`ph$0ab12 asl $19`（地道层例外站）25,920／40,032、`ph$0ad8a inc $19`（object_scan_driver）4,320／6,680、`ph$1e2e6 sta $19` 3,375／4,928。读法＝`$19` 是全机公用 scratch（191 个写形态站、两带各 63／64 站活跃），但内核入口前的最后一笔只落在两个站上。

④ ★Q2／Q3＝派发括号不嵌套（`JSR $80AD` caller 唯一）；配对恒等 fuzz 715/715、advL4 1461/1461 全中（C5 由流序独立重算）；内核入口时 `$19` 的前一笔写手站集＝{派发站 `ph$080ad`、弹栈复位站 `ph$1d136`}（695/20、1438/23），且内核入口处的夹写括号深度全部为 0＝运动内核不在夹写窗口里跑。save/restore 家族（入口压栈 `$1D0A7/$1D0A9/$1D0ac`、出口 `$1D132/$1D135 PLA`＋`$1D136 STA $19`）括号 fuzz 1116、advL4 836，pushed==pops、saved==restored 全中，未闭合／孤儿／最大深度 0/0/1 两带同形；括号内夹写站恰 5 个（`$1d0af sty`／`$1d0c8 sta`／`$1d0e4 sta`／`$1d12e dec`＋复位站 `$1d136`），宿主集合不含别的例程。

⑤ ★Q4＝落点不手挑：R 规则从 base 现推（C8 复推对账）＝最早满足「d>0 且当拍该槽有 Δ≠0 写回 且存在 d==0 且当拍无写回的目标槽」的 K（movzero）与其后同形的 movlive。干预在第 N 个内核入口 `LDY $19` 执行前直写 `m[$19]`（不经 `bus.write`，不进写手账），ctrl 同钩写回原值＝机制中性对照。movzero 两发把派发槽与目标槽的当拍写回一起归零（内核按 d=0 早退）；movlive 两发把位移搬到目标槽（fuzz f453/tk141：xm −255 落槽 3，θ=192、d=2；advL4 f3106/tk403：xm −127 落槽 3，d=1）。θ=192 两发乘积随 d 线性缩放，与 R-MOVE-1 数值律同向，但本批不据此复算乘积（那是 grid 证人的射程）。发散口径同 p93④，只认决策拍那一条。

⑥ 跨批证人（C7）＝同 (带,预算) 下本批 K 多重集 (f,s,d) 与 p93 已发表流双向缺失 0/0（715、1461），arm T 多重集 (f,槽,轴,Δ) 双向缺失 0/0（972、2620），拍数与路由数逐项相等。

⑦ 交付＝`bash evidence/p95_runs.sh` 八步 ALL STEPS PASS rc=0：① 自检（16 挂点逐点＋件尾 RTS＋签名 16/16＋caller 唯一＋名册 191 现算）；② 10 条流 A/B 两跑逐字节＋②b 现跑 p93 base 证人流 2 条；③ 判据 FAIL=0；④ 两档 stdout 逐字节；⑤ 电池 16 格 BASE 1／CAUGHT 13／REGISTER 1／VACUOUS 1／THROW 0／BAD 0；⑥ 不经判据的独立通道复核（248,608 笔写入的起始PC↔事件PC 反查、夹写 74,759 笔全在声明家族、4 个干预点内核现场与 T 落点按预测增减）；⑦ checksums 23 行含 14 条 `input:`（10 条流＋2 条带原件＋2 条 p93 证人）。现产流不入库。

⑧ 量具自纠九条（文档 §7），最值钱三条＝语义钩注册在通道 B 统一 `install()` 之后被 `installed` 守卫吞掉（症状：自检过、跑起来 0 事件）／RTS＋FF 填充区的 8 字节签名天然不唯一（`ret ph$1d138` 有三份副本 ⇒ 撤挂点，收口在 `rest19` 站做完）／`new Set(...).some(...)` 的 TypeError 藏在 `node -e` 段里，`bash -n` 查不出 ⇒ ⑥ 这种「不经判据的独立通道」自己也得真跑一遍才算有验收。

⑨ 本批不证明：191 站中其余写手站的读取方归属（handler 在 `$80C5 LDX $19` 之后用 X 的读点归 P5b47／P5b53 的 caller 通道）；`$1a` 的语义（夹写家族同时压栈复位它，本批只随括号记账）；mirror_sort 家族在别的带里有没有不经 `ph$1d136` 的出口；干预后机器走岔的全带差额；θ/d→乘积的数值复算；d 的参数生命周期（R-MOVE-2）；状态转换条件（R-MOVE-3）；玩法后果；观测带 2/33。不据此命名 R-MOVE-2／R-MOVE-3。

⑩ 下一批候选＝bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）、其余 `$0316` 写手站的参数生命周期（R-MOVE-2）、`$43,x` 的更新规则与状态转换（R-MOVE-3），三者保持独立不并条。并行线现查＝领域线最新 `2c42b85`（P5c42，第九十二段它已用掉，本段起第九十三段）、sabotage 最新 `06ba738`（P132a），本批零触碰两者写域；swashbuckler 线在共享 `machines/apple2-golden/` 上的改动与本线无关。共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第九十四段（本批＝首页配图换图＋取图量具 `tools/shot_knockdown.js`（表现层批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 `Game::tick()`、`implementations/rust/**` 零改动、p5b／p83-p95 的 tools／evidence 一字未动、sabotage 零改动零 stage）：代码件远端 `6057a65`（4 路径逐文件 blob 4/4 SAME，基线 origin/main `c4f2c2c`＝swashbuckler P26））

① 换图＝`docs/games/dd2.png` 由「玩家被打倒」帧换成「敌人被玩家踢翻」帧，514×482（2x ＋ 1px 黑边，与旧图同框）。新图 md5 `5e7af0d2…`；旧图 md5 `1517dca0…`，与 `doubledragon_js/docs/fight1.png` 同物（现查逐字节相同）。`fight1.png` 本批未动——它是 dd2 README 图集里另一处，是否同换待用户定夺。`README.md` 只改该图的 alt 一行。

② 新图出处＝零 ROM 语义运行时重放 `tapes/tape_play_l12.json` 第 3388 帧，非人工摆位。选帧判据由 `tools/shot_knockdown.js --kick` 现算：f3346-3350 输入只有 `B` 无 `A`；f3348 槽 3 `$43,x` `0x7f→0x9e`，前视 14 帧该槽被推开 28 像元；此后索引 `0x9e→0x19→0xa6`、X 像元 28→91；f3360-3364 那次 `A` 未引起任何索引变化；HUD 上 P2 `×0` 不在场 ⇒ 地上那具只能属敌人槽。

③ 量具增量（同批入库）＝`--kick`（命中＋前视＋同遍出图，省一遍重放）／`--quick`（单遍出图，跳过半带时间线）／`--poke=帧:地址:值` 逐槽消隐探针／逐槽表补 24 位纵坐标 `$9B:$92:$89`／渲染路径抽成 `emit()`。`--dump` 产物与旧版逐字节相同（f3340 md5 `3d7d330e…`）。

④ 负面与未闭合三条：a) 逐槽消隐探针没给出可判读结果——把槽 3 的 `$80,x` 改 `0xFF` 后画面没少人，故「地上那具＝槽 3」只有索引族＋位移两条账加排除法撑着，没有直接消隐证人；b) 实体 24 位纵坐标不跟随被打飞的画面高度（l4 段 Y 恒 23436 而精灵腾空），`--air` 判据在这条带上筛不出东西（`tape_bot_l5c_short` 33,000 帧 0 事件）；c) 通道序＝`boards/dd2/video.js` 的 NTSC 表与 jsnes 调色板都是字面 `0xRRGGBB`，而 `index.html` 的 `render()` 与 jsnes `Display` 把缓冲按小端 `0x00BBGGRR` 写画布，相对调色板字面 R/B 互换。本批沿用页面口径、未改 `index.html`；是否改并重拍 `{title,menu,intro,fight1}.png` 待用户定夺，已记入 `doubledragon_js/docs/SCREENSHOTS.md` §4。

⑤ 本批不证明：帧 3388 的踢击命中关系（无命中判定证人，只有索引变化＋位移两笔账）；地上实体与槽 3 的绑定；索引族 `0x7f→0x9e→0x19→0xa6` 的状态语义（属 R-MOVE-3 射程）；画面与调色板谁的通道序正确；观测带 1/33。

⑥ 并行线现查＝领域线最新 `2c42b85`（P5c42）、sabotage 最新 `c8a57a9`（P134a）、swashbuckler 最新 `c4f2c2c`（P26，本批基线）；基线及其前两条 sabotage 提交逐条核过不碰本批四路径（`README.md`／`docs/games/dd2.png`／`doubledragon_js/docs/SCREENSHOTS.md`／`workshop/tools/shot_knockdown.js`）。共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。本段纯追加、零删除；纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。下一批候选仍＝bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）／其余 `$0316` 写手站的参数生命周期（R-MOVE-2）／`$43,x` 的更新规则与状态转换（R-MOVE-3），三者独立不并条。

## 第九十五段（本批＝领域线 P5c43：**内核"作用在哪个实体"＝内核入口前紧邻那笔派发读所读的槽**——带 0 整盘 1623/1623 无反例，但这条判据的两个槽标签是**同一条 `$19` 的两次采样**，所以口径限制比结论更要紧；并把 P5b95 的两条配对恒等做成一条会红的带归属腿；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `30ab52a`（4 路径逐文件 blob 4/4 SAME，基线 origin/main `33dc38e`＝首页配图第九十四段），契约＝`specs/gamediff` P5c43）

① 触发点＝取证线 P5b95（远端 `85edbf9`／段九十三）那三条读数：`$0019` 写手账闭合、派发→内核配对 **715/715 与 1461/1461**、L3 直写 `$19` 后位移落点跟着走。我这侧**没有任何采 `$19` 的通道**，也不打算为它造一个（那等于把机器寄存器搬进领域）。可 v6 golden 里恰好躺着**同一条寄存器的两次采样**：`rd` 在页 6 派发站 `ph$080c7` 读它并给读打槽标签，`mev` 的 `K` 在内核入口 `ph$09e38` 读它并给事件打槽标签（两处钩子取的都是 `m[0x19]`／`mm[0x19]`，读他们只读的 `tools/domain_trace.js` 现查）。⇒ 能落地的只有他们 §4 的**弱一层**形式，我量这层并钉死，同时把"这层看不到什么"写进读者注释与契约——比站级结论弱的那几点，正是下游最容易被顺手当成已证的部分。

② 新读者 `golden_audit::kernel_slot_handoff`（＋`kernel_slot_handoff_findings`）与新证人 `tests/index_channel_audit.rs::every_kernel_entry_follows_the_dispatch_read_that_named_it`：带 0 整盘 `rd` 读 **2479**／`K` 内核入口 **1623**；**槽不符 0**、**无前驱读的内核 0**；每派发窗之后的内核数 **{0:856, 1:1623}**（无 ≥2 档）；两采样点间 `@n` 距离 **{1:808, 2:646, 3:168, 4:1}**；前驱落在更早帧桶的 **22**（帧边界把一次逻辑 tick 切两半）；逐槽 `(读,内核)`＝`(0,788,401) (2,903,649) (3,788,573)`。四条自洽等式一并钉（直方图求和＝读总数／内核＝有窗＋孤立／逐槽两列求和＝读与内核／距离求和＝有窗数），塌任何一条都是配对漏计或重计，不是"某个常数变了"。首笔 `rd`＝ord 18／f20，首笔 `K`＝ord 144／f3225 ⇒ 本盘无法靠重排达到"孤立内核"，那条硬零的牙齿在植入件里。

③ ★口径限制四条（同时写进 `src/golden_audit.rs` 的 P5c43 块注释）：a) 两点采样显示不了中间过程，0 反例只关于**活到内核入口的那个值**，不是"这段间隔没人写 `$19`"，写手名一个都不写；b) `rd` 钩自己丢 `$19 ≥ 7` ⇒ 越界索引到我这里只会以"孤立内核"现身，所以 `orphan＝0` **不**证明内核从未以越界索引进入，这与他们"入口前最后一笔只落在两站"是两件事，不能互相加强；c) 两处都区分不了"派发站刚写的"与"更早别人写了同一个值" ⇒ 本件不答"什么时候会运动"（R-MOVE-2 开口原样），也不构成 per-slot 轮询假设的任何一方证据；d) 本线独有：`rd` 只挂页 6 那条链（页 12 的桥在 `DISPATCH_CHAINS` 里早是量化盲区），他们的夹写家族 `ph$1d0af sty $19` 等在别的物理段 ⇒ 我的恒等式对"索引由哪个派发器递、中间有没有被夹写过"不加区分，他们 §4 的 `kInBracket 0/0` 我这侧既不能加强也不能反驳。

④ 射程对照（谁替不了谁）：他们数 `$0019` 的**总线写**＋RTS 帧定类的执行括号＋定点干预，看得到写手与中间改写，带＝fuzz_long／advL4，因果等级 L3；我数两个已挂点事件上**同一寄存器的槽标签**是否一致，看不到写手、看不到中间改写，只有带 0 有我这侧 golden，观察级恒等式零干预。⇒ 我这条 1623/1623 只是**第三条盘的交叉证人**（不同盘、不同工具、同一弱一层判据），不替代写手账、不替代 L3；反过来他们的 L3 也不加强我这里两个 0 的含义。"一次派发至多一次运动求解"（本批派发轴）与 P5b71"一次执行窗至多一次内核"（窗轴）是同族读数，两把尺子各量各的，不互替。

⑤ bit5 引用档加一条**承重 join**：`Bit5ScanSet` 新增 `dispatch_pair_cited`，钉 `(paired, total) == (kernel_entries, kernel_entries)` 并钉两行总额互不相同。理由＝他们 §4 把两条恒等当**有序对**发表（`715/715`、`1461/1461`）**从没写哪条带是哪个**，本 crate 里唯一能把它们归到带上的算术就是总额必须等于同行 `kernel_entries`（715／1461，P5b92 逐带发表过，两值不等）。新测试 `a_bit5_pairing_that_ignores_the_kernel_count_reddens` 三方向：两元素不等／另一带的恒等装到本行／**两行整体反装**（须红两次，不许互相抵消）。仍是引用档——这条 join 唯一的作用是"归属不许靠阅读顺序"。

⑥ 闸门＝`cargo fmt` 干净；`cargo clippy -p double-dragon-ii --all-targets -- -D warnings` 0 条；`cargo test -p double-dragon-ii` **500 → 507 通过**（＋7：整盘交接账／两条配对互证／四个植入件／bit5 反装件），1 ignored 不变。电池 13 格（改三文件、四套件基线绿、跑前跑后各核一次逐文件 pristine sha256）＝**BASE 1／CAUGHT 11／没牙登记 2／MISSED 0／BAD 0**：抓到＝前驱判据写反（配对整体错位，6 条测试红）／槽判据在两个函数里各实现一次故各占一格／跨桶只数更晚桶（22→0）／`@n` 改按帧分箱／删掉空派发窗那一档 856／孤立内核不再计数／派发窗要三笔才报／join 不再看本行内核数／两条恒等换带（5 条红，含三条"整档须静默"）／引用注丢出处文档名。**两格是没牙登记不是通过**：`per_slot` 并集第二条臂在本带无样本（恒等成立时两槽集相等，那条臂防重录后的带）；"无派发窗含两笔内核"那句形状断言与钉死的直方图同源，写两遍不构成第二条腿。**两个硬零字段的牙齿来自植入件不来自整盘**（本盘没有非零样本），H2／H3／H9 抓红的都是植入件测试，免得 CAUGHT 被读成"整盘量到了反例"。另记一条校准教训：第一跑三格 MISSED 全是**我把期望的腿写错**，不是判据没牙——其中一格暴露 `straddle` 当时只在互证测试里钉、不在整盘钉值测试里，已把它搬进整盘钉值（现在两处都钉）。

⑦ 本批不证明：派发条件／"什么时候会运动"（R-MOVE-2）／状态转换（R-MOVE-3）；`rd` 与 `K` 之间的 `@n` 差是采集器把 `rw`／`we`／`T` 事件交织在两采样点之间，**不是延迟**；`$19` 的写入者；"页 6 是唯一索引来源"；内核从未以越界索引进入；`fuzz_long`／`advL4` 上没有我这侧 golden，715／1461 全是引用；不给"一次派发至多一次运动求解"任何玩法解释；`Game::tick()` 一字未动，没有任何机器地址进领域比较。给取证线的四条见 `specs/gamediff` P5c43 §⑦（其中一条新问：`$19` 在内核入口是否曾 ≥ 7——那是我这通道结构上唯一答不了的；一条来路勘正：他们聊天消息里那串 `ph$080ad`／`ph$1d0d6` 站址与 ROM 现算不合，**入库版 §2/§4 是对的**，我按入库版引，并重申 P5b69 自订的"引用 `$80xx` 语义以 `tools/dis_span.js` 现算为准"）。

⑧ 并行线现查＝取证线最新 `85edbf9`（P5b95，段九十三）、首页配图批 `6057a65`（段九十四，本批基线）、sabotage 最新 `c8a57a9`（P134a）、swashbuckler 最新 `c4f2c2c`（P26）；本批基线之后落地的段九十四逐条核过，不碰本批四路径。号段说明一条：本段原计划编号"第九十四"，写这段期间共享工作区 `HANDOFF.md` 被并行线追加了段九十四但尚未提交 ⇒ 按既定协议处置＝**先 `fetch`，以 `origin/main` 的 `HANDOFF.md` blob 为底逐字节重建，只追加自己那一段**（`cmp` 前缀证人：远端 blob 是本地严格前缀，零删除行），号段让位给先落地者，本段改九十五。**这条协议请各线共用：不要在共享文件里互相追加、不要 `cp -a` 一份含别人未提交文本的 `HANDOFF.md`。** 共享区本地 main 停在旧提交属既有状态，提交唯一路径＝`sab_commit.sh`（临时 worktree 基 origin/main，逐文件 blob 复核，push 后 `ls-remote` 复述新 tip）。纪律照旧：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。下一批候选仍＝bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）／其余 `$0316` 写手站的参数生命周期（R-MOVE-2）／`$43,x` 的更新规则与状态转换（R-MOVE-3），三者独立不并条。

## 第九十六段（本批＝P5b96 派发决策通道件＝把「扫描门→派发→路由标签→间接跳→内核→臂→坐标写回」压成一笔一行可机读观测件（取证批，零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 零改动、p5b／p83-p95 的 tools／evidence 一字未动、sabotage 零改动零 stage）：新量具 `tools/p96_dispatch_stream.js`（15 挂点现产流）＋裁剪器 `tools/p96_dispatch_channel.js`（V1..V7 闸门）＋判据 `evidence/p96_dispatch_check.py`（L0..L6／W／X95）＋电池 `evidence/p96_battery.py`（41 格）＋八步验收 `evidence/p96_runs.sh`＋跑名册 `evidence/p96_bandset.txt`；代码件远端 `e55675a`（13 路径逐文件 blob 13/13 SAME，基线 origin/main `edf61a5`＝sabotage P139a））

① 动机＝P5b91..P5b95 把门字节、路由索引、内核目标槽分别钉住了，但一次派发决策的证据散在三套工具的 stdout 里，没有一件「一笔决策一行」的可机读件；本批补这一件，并把帧口径分歧量化成读数。

② ★一次决策有五个帧号（`f` 门读／`df` 派发站／`rf` 路由标签读／`jf` 间接跳／`kf` 内核入口）＝本批最要紧的机器事实。机器协作式：`frame()` 跑到 VBlank 返回，剩余指令下次调用续跑 ⇒ 派发链能在任意两个挂点之间被帧边界切开。三带跨帧决策行 28／31／43、内核跨帧 23／27／35；跨工具对拍内核只能按 `kf`（拿 `f` 整批偏 1 帧＝第一版判据红 4 条的根因）；「观测钩扰动帧边界」这个第一反应用单钩 vs 全钩探针否证（帧归属逐行相同）。四段直方 `dfs/rfs/jfs/kfs` 逐带登记在 md §3。

③ 三层集合恒等在三带上再现（L2 门通⇄路由、L4 M 集⇄内核，两向违例全 0）＝门通＝派发＝路由读＝间接跳 1483／2197／2479；M 集 8／8／7 项、三带交 `{0,1,2,27}`；`ix=127` 只在 advL4 出现 19 次、raw=`$7F`（P5b95 会话记的 raw=0xFF 措辞不准，勘正在通道件字段口径里）。已发表窗（play1 `f>=3227`）逐字复现＝路由 2361／M 内 1620／M 外 741／内核 1620／写回 1822／787 拍／七站 721,612,113,20,42,48,64／窗前内核 3（全带 1623 与窗内 1620 的差额归属）。

④ 跨工具证人 X95＝现跑已发表的 `tools/p95_reg19_slot.js` base 档两条带，与本通道件按 `kf` 双向对多重集：fuzz 715／advL4 1461，双向缺失 0、条数相等。这条腿是独立观测路径，不复用裁剪器任何中间结果。

⑤ 内核读到的 d 值域比写手站观测宽＝三带 `kdHist` 出现 `{0,1,2,3,4,5}`，advL4 另有 `7×18`。只登记读数，不外推成生成规则。

⑥ 量具自纠十一条（md §8），四条值得单看：★裁剪器 V 助手签名写成 `V=(n,cond,msg)` 而 19 处调用全是 `V(n,"原因")` ⇒ 七个闸门一条都记不上，电池首跑把 V1/V2/V4/V5/V6 判成 BAD 才暴露，修完 V1..V7 三条带出件逐字节不变（内容一直由判据独立钉着）；★电池总计行 `if k in c` 只打出现过的分类 ⇒ BAD=0 时行内根本没有 `BAD 0`，runs.sh ⑤ 的计数钉第一次端到端就红在电池全过的那一步，改成六分类恒打＋总计行整行钉；★`j_raw` 的 `|=0x80` 对 `rb7==1` 的行是恒等操作（空注入被判成 CAUGHT 的同类坑），改 `^=0x80` 才有牙；
★⑥ 的 node 侧用 `!==` 比流里的 0/1 `pass` 字段 ⇒ 恒不等，而同一字段在 `filter(e=>e.pass)` 里走真值判断是对的——同一份字段两种用法、一对一错，只有端到端跑才撞得出来（⑥ 取判据常量的提取器同理：认不出的结点改成报错退出，不静默少取常量）。

⑦ ⑥ 独立通道（不经判据，从 A 档现产流反算）合计门读 17556／内核 3799／写回 5414，三带臂数 486／1310／911，向量表 128 项由 ROM 现算 ⇄ 判据常量逐字对上。
⑧ 电池 41 格＝总计行整行钉 `格=41 BASE 1 CAUGHT 36 REGISTER 3 VACUOUS 1 THROW 0 BAD 0`。三格 REGISTER 是射程登记（换合法例程名＝判据只判形状；内核 θ 翻一位＝裁剪器不复算数值、判据也不看数值），VACUOUS＝空注入档（重序列化同一张表，逐字节相同是预期）。

⑨ 复算＝`bash evidence/p96_runs.sh`（八步 ALL STEPS PASS rc=0；改过判据／电池加 `P96_REGEN=1`，复用现产流加 `--nopass`）。入库观测件＝三条通道件 `evidence/p96_dispatch_channel_tape_*.jsonl`（合计 3 781 792 B；现产流 4 243 646 B 不入库，由 ② 的 A/B 两跑逐字节担保可复算）；`evidence/p96_checksums.txt` 用 `input:` 钉三带原件＋三条 A 档流＋两条证人流。

⑩ 本批不证明＝通道件是观测件不是规则：M 集带相关、三带交只登记稳定性；不证因果（本批无新增定点干预，L3 干预仍是 P5b10 那三组）；d 值域宽是观测不是装载规则；跨帧只说明帧归桶口径不原子，不解释 NMI 抢占机理，也不给「逻辑 tick」下定义；不给任何 handler 玩法语义；上游调度（bank7 家族）未闭合。开放项＝`$04A5` 上游五判定的作用域、bit5 缺正反样本、`ix=127` 的玩法归属、`kdHist` 里 5／7 的写手来源（接 P5b88 未归属站）、`$03c1,x`、TAIL-AMBIG 35 站。

⑪ 交领域线口径（已投 sub-agent）＝派发层可当纯函数看：输入＝扫描门字节 `$003C,x` 的 b7/b5＋路由索引 `$43,x` 的 raw，输出＝该 handler 是否含运动尾（`ix∈M`，M 带相关、三带交 `{0,1,2,27}`）；d 不参与路由、也不参与内核调用资格，只在内核内部决定早返还是有效计算；bit7 与内核是否执行无关（`rb7×内核` 列联表两向都有内核）。跨线比帧一律 `kf`。

⑫ 并行线现查＝领域线 `30ab52a`（P5c43 内核槽交接账）、sabotage `edf61a5`（P139a 第一条多帧非静止输入语料）、swashbuckler `28e0641`（P26-f2262 重选帧）；三者的路径本批零改动零 stage。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、sabotage 零改动零 stage、`implementations/rust/**` 属领域线。

## 第九十七段（本批＝领域线 P5c44：**取证线 P5b96 的派发决策通道与我这侧的内核事件逐笔对撞**——带 0 上两侧各 **1623** 笔内核入口、槽／入口帧／θ／d **四字段零失配**、距离直方图逐项相等；而真正的牙齿是"跨线比帧该用哪个帧号"这条腿；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `5b2b34f`（10 路径逐文件 blob 10/10 SAME，基线 origin/main `a6ac519`＝sabotage P143a），契约＝`specs/gamediff` P5c44）

① 射程先说死＝这条恒等是**两条流水线之间的身份对账，不是机器的第二次观测**：两侧录的是同一次运行，任一侧挪挂点会两边一起动，所以它不加强任何一侧的因果等级，也不给 R-MOVE-2／R-MOVE-3 添东西。P5c43 那层"同一条 `$19` 的两次采样"在本批升级成两个采集器逐笔配对，但**同一台机器**这一点没变。

② 读数（本批现测，带 0＝`tape_play1`）＝内核入口 1623／1623；槽／入口帧／θ／d 失配 0／0／0／0；两侧 d 直方图逐项相等 `{0:712,1:32,2:532,3:112,4:122,5:113}`；跨帧我这侧 **22**，逐笔判 agree **1623**／disagree **0**（不是比总数）。他们 meta 自报数一并钉下（`gateReads 6321`／`gatePass 2479`／`decisions 6321`／`rows 6321`／`kernels 1623`／`kD0 712`／`T 1822`／`arms 911`／`handlers 20`／`frameStraddle 43`／`ticks 903`／`budget 6000`／`vecTable $80ca`／`vecN 128`）——钉 counts 是为了让"重录而不同步改数"必须红。跨工具恒等三条：他们 `gatePass 2479`＝我这侧 `rd` 整盘 2479（P5b56 起钉）；`kD0 712`＝我这侧 d=0 入口 712；`T 1822 = 2×911`、`arms 911`＝D-9 那条"1623 入口／712 笔 d=0／911 步开合／1822 笔写回"。

③ ★帧号口径（本批新长的牙齿）＝一条决策带 `f/df/rf/jf/kf` 五个帧号，同一批 1623 笔内核按不同字段与 `kf` 比得到 35／30／28／**22**，四条断言含"严格递减"；我这侧 P5c43 的 straddle 数"派发读→内核入口"，而 `rd` 钩就坐在间接跳（`ph$080c7 jmpi ($0029)`）上 ⇒ 可比字段是 **`jf`**，用 `f` 会整批偏 **13** 笔。他们的 `frameStraddle 43` 数的是**决策**被帧界切开，与内核跨帧是两件事。电池 K1／K2／K7 三颗分别把"换成门读帧""两侧 straddle 定义互换""把可比帧钉到不可比字段"打红 ⇒ 这条腿不是把巧合写成常数。

④ d 值域＝**读数不是装载集**：`HandlerBlock::LOAD_VALUES = [1,2,3,4]` 严格在内，外面 `{0, 5}`，`5` 有 **113** 笔（K8 证明抹掉 `5` 会红）；反向钉 `7` 在本带不存在（`7` 是他们 advL4 的读数，冒出来只说明某个采集器漂了）。替他们下一批（5／7 写手归属）现算一条静态事实，用**他们自己的** `node tools/dis_span.js 08260-08280`：`ph$0826e sta $0316,X` 是**两值站**——按 `$bf,X == $0f` 在 `ph$08263 ldy #$5` 与 `ph$0826b ldy #$8` 之间二选一，8 那一支本带零样本 ⇒ "站→值"不是一对一，这类站请单独成档，别并进 `imm 站→立即数` 那张表。

⑤ `mSet` 钉成**带读数** `[0,1,2,8,26,27,56]`，他们三带交 `[0,1,2,27]` 另钉为**真子集**＋形状断言禁止划等号；handler 名只当标签，`kernel_channel_join` 不把 `hn`/`ix` 用于任何判据，D-9"不设 handler 归属谓词"的立场原样保留。

⑥ 新件＝`src/dispatch_channel.rs`（第十三条通道，性质不同：前十二条是我这侧自产的机器档，这一条是**外部账本**；行里**没有 `s` 字段**，`s` 只在 meta 的 `fields` 里当行种标记；读者校 `rows.len() == meta.counts["rows"]`，对不上就拒读）＋`golden_audit::kernel_channel_join`／`KernelChannelJoin`／`enum ChannelJoinFinding` 四类＋`tests/dispatch_channel_audit.rs` 九条（含两条读者拒绝）＋manifest 钉 `p96_dispatch_channel_tape_play1.jsonl`（sha `f69ead6d…`，1 363 765 B，claim 里明写"任何字段都不是规则输入"；现报 29 pinned／3 registered-unconsumed）。四个既有测试文件各加一行 `SOURCE_SNAPSHOT` 条目（它们手抄"lib.rs 声明了哪些模块"，不加就红）；收尾时发现 `tests/golden_audit.rs` 那份被我插成**同一项两遍**，已删——快照带重复项会让逐模块类判据把同一模块数两次，属口径污染。

⑦ 闸门＝fmt／clippy（`--all-targets -D warnings`）／`cargo test -p double-dragon-ii` **516 通过／0 失败／1 ignored**（上批 507，+9 全在新套件）；**没跑**工作区级 `cargo fmt`（sabotage 的 `domain_survival_bot_tests.rs` 本来就红，不属我写域）。电池 `/tmp/p5c44/battery.py`＝**BASE1／CAUGHT8／SILENT0／DECLARED-NOGRIP2／BAD0**（K1 帧口径互换／K2 straddle 定义互换／K3 不再数我这侧 straddle／K4 我方 d 直方改常数／K5 彼方直方编造／K6 读者不再过滤内核行／K7 可比帧钉到不可比字段／K8 抹掉开区间里的 `5`）。两条没牙照登记不计通过：N1 行数腿分不出 `rows`/`decisions`/`gateReads`（这位生产者三个都报 6321）；N2 join 里防御性 `sort_by_key` 在这份已有序 golden 上是空操作。

⑧ 本批不证明＝派发条件／何时运动／状态转换一概未动；通道件的 `b7`/`b5`/`raw`/`ix` 一次没进模型；`mSet`／`kdHist`／`kf` 直方不是规则输入；join 只有一条带（play1），其余带没有我这侧 golden 可对；d 值域是读数不是律。留给取证线：重录请同步改 `meta.counts`（否则我这侧红，不是漂）；`p96_dispatch_channel.md` 里请把 `L6.straddle`（决策 28/31/43）／`X95.straddle`（内核按 `f≠kf` 23/27/35）／外部那位报的 22（`jf≠kf`）三个定义写清；`$9B` 是否曾非 0 的旧请求仍在册（P5c41 §⑥.1）；**`D-9.closes` 仍开着**——p96 内核行没有 `rp`（返回址），我没改 D-9 文本（改了撞它自己的文本钉）。

⑨ 并行线现查＝取证线最新 `e55675a`（P5b96，HANDOFF 第九十六段）＋sabotage `a6ac519`（P143a）；两者路径本批零改动零 stage。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连、`implementations/js/**` 只读、`implementations/rust/**` 属领域线。

## 第九十八段（本段＝领域线 P5c44 的**勘正段**：只改我自己刚发表的两句来路，零数字变动；零规则落地，纪律与第九十七段同）

① 勘正内容＝`specs/gamediff/README.md` P5c44 §③ 那张帧号表里，`f ≠ kf`＝**35** 那一行原先写成"他们 `X95.straddle` 的定义（play1 那一格）"——**来路写错了**：现查 `evidence/p96_check_out.txt`，`X95.straddle` 只有两行（fuzz_long **23**／advL4 **27**），**play1 那一格他们没跑**（判据 `p96_dispatch_check.py:221` 有一条 `X95.ran` 拒绝腿，说明这一格是"没跑"而不是"跑了没写"）。35 是**我这侧从他们入库通道件里现算的**，与他们的判据同式（脚本第 200 行 `kf != f`）＝同一把尺子的另一格，但不是他们发表过的数。§⑧.2 那条请求随之改写：请他们按带标注 commit message 里「内核跨帧 23/27/35」的第三个数，或补跑 play1 的 X95。

② 这条勘正为什么值得单独立段而不是悄悄改：共享文件 `specs/gamediff/README.md` 我一向只做严格前缀追加，本批破例改了**自己段内**两行措辞——为可审计，先记下改动范围＝只此两行、都落在 P5c44 段内（`git diff origin/main` 只有两个 hunk，行 3938／3972，段起 3908 段尾即文件尾），未触任何他人文本、未动任何数字、`### ③` 表内四个跨帧数 35/30/28/22 与 join 的四字段零失配一字未改。今后引用"跨线可比帧号"这件事，以 §③ 表现算口径为准：我这侧 straddle＝`jf≠kf`＝22，`f≠kf`＝35 只在他们补跑 play1 之后才算双方发表过的数。

③ 顺带把上一条消息里我自己用错的一处在投取证线时当面纠正：我在给他们的投递里写过"`X95.straddle`（23/27/35）"，那是把三格当成都有行；实际两格有行。他们的数字没有错，错在我的引用。

## 第九十九段（本批＝领域线 P5c45：**"跨线比帧用哪把尺子"从 play1 一格铺成三带逐带读数**——23／27／35 三格都由我这侧从他们三带通道件现算，前两格与他们发表的 `X95.straddle` 逐格相等，play1 那格他们不背书、我按带标注只署自己的名；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `ff1c0c9`（5 路径逐文件 blob 5/5 SAME，基线 origin/main `c3645bb`＝sabotage P150a），契约＝`specs/gamediff` P5c45）

① 触发＝他们 P5c44 四条回执的第 ① 条："35 不是我这批的读数，请按带标出来再进契约，我不替它背书"。于是本批只做一件事：把最宽那把尺子铺到他们发表的**全部三带**——`tape_fuzz_long` 内核 715／`tape_advL4` 1461／`tape_play1` 1623（三者各自 meta 自报与行数一致，且 715／1461 正是他们 P5b95 跨工具证人的分母）。

② 读数（四把尺子 `f≠kf`／`df≠kf`／`rf≠kf`／`jf≠kf`，逐带都严格递减）＝fuzz_long **23**/21/20/10、advL4 **27**/24/21/15、play1 **35**/30/28/**22**。前两带的 `f≠kf` 与他们发表的两行 `X95.straddle`（23／27）**逐格相等**——这才是"我这侧读者与他们判据同式"第一次有两格独立数值撞合（此前只是我把两边代码读成同式）；play1 那格他们没有读数，35 只署我的名，且另有一条断言钉住"play1 不在被引集合里"，防止以后有人把它写成"他们发表的"。

③ 新增钉两件（sha 与他们 `p96_checksums.txt` 逐字相同）＝`aba157c8…` 1 433 980 B（advL4）＋`624d5570…` 984 047 B（fuzz_long）；manifest 现 **31 pinned／3 registered-unconsumed**。两条新 claim 都写死射程：**这两带我这侧没有 golden ⇒ 只有帧口径读数，不 join、不产生槽／θ／d 主张**；join 仍旧只有一带深。

④ "三带"这句话现在自己有牙齿＝`WIDEST_RULER_BY_BAND` 钉成**行表**而非计数：逐带断言抓不住"少跑一带"（实测把循环改成只走前两带，前面全绿），只有"测出的序列逐行＝钉的三行"能兜住（红在 2 行 vs 3 行）。闸门＝fmt／clippy 绿、`cargo test -p double-dragon-ii` **517 通过／0 失败／1 ignored**。电池 `/tmp/p5c45/battery.py` **BASE=1／CAUGHT=10／SILENT=0／DECLARED-NOGRIP=2／BAD=0**（新增 K9 少跑一带、K10 把被引尺子换成 `by_jump`）。

⑤ ★验证体系自身的一条缺陷（比本批读数重要，已修并已转取证线）＝电池把**编译不过的突变**登成 **SILENT＝没牙**：K9 第一稿 `BAND_CALIBRES[..2]` 是类型错误，测试二进制根本没跑，而判词只数 `... FAILED` 行。差一点我就写出"逐带断言抓不住少跑一带"这种没有证人的话。已改成先认 `error[E`／`could not compile` → 记 **BAD（突变不可编译）**；K9 换成可编译的 `into_iter().take(2)` 后确实红。口径：**"全绿＝没牙"之前必须先证明测试真跑过**——与他们那条"判据全绿却报钉档漂移"是同一族（判词看的不是它以为在看的东西）。

⑥ 本批不证明＝除 P5c44 §⑦ 全部保留外再加两条：三带尺子一致**不解释机理**（帧归桶不原子，机理仍是他们的 VBlank 口径）；三个分母相等**不代表三带可互换**（四把尺子本身就三带不同）。35 也不是机器的新读数——与 play1 那 22 笔同源，同一条录像同一台机器。

⑦ 并行线现查＝取证线在做 GitHub 首页 DD2 贴图（root `README.md`／`docs/games/dd2.png`／`workshop/tools/shot_*.js`／`docs/SCREENSHOTS.md`），本批对这些**零接触**（写域只有 `crates/games/double-dragon-ii/**`、`specs/gamediff/README.md`、`HANDOFF.md`）；sabotage 最新件不在本批路径上。本段纯追加、零删除。纪律不变：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不连。

## 第一百段（本批＝GitHub 首页 DD2 配图换帧＋配图量具补三条判据；零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、不接 `Game::tick()`、`implementations/rust/**` 一字未动、`sabotage` 零改动零 stage、`machines/apple2-golden` 零接触：代码件远端 `2e77832`（5 路径逐文件 blob 5/5 SAME，基线 origin/main `435865d`＝领域线 P5c45 勘正段））

① 换图＝`docs/games/dd2.png` 由 `tape_play_l12` f3388（md5 `5e77af0d…`）换成 `tape_play_l4` f16038（md5 `8e377c3e…`），514×482（2× ＋ 1px 黑边）与页面通道序 `BBGGRR` 口径不变。换图理由只有一条客观事实：旧图构图会被读成玩家被打倒（玩家在左缘、场中站一名同色系敌人、旁边躺一具躯体）。`README.md` 只改该图 alt 一行。`docs/fight1.png` 与旧首页大图同物（`1517dca0…`），属 `SCREENSHOTS.md` 第 1 节浏览器图集件，本批未动，是否同换待用户定夺。

② 帧号来自带子重放＋量具现算，真人只给需求不给帧号。三段账：（a）接触帧＝f16005 输入 `B+Left` 的那一帧，槽 2 `$43,2` 由 `0x7f`（屏 0，未进玩家这屏）换 `0x9e`、屏号转 1、像元 20，玩家像元 16、间距 4 像元；此后该槽像元 20→44（f16020 采样）→79（f16040 停），f16016-20 那次 `A`（拳）在腾空 11 帧之后，不是这次击倒的来路。（b）`--down` 档在 l4 带 0..25000 唯一命中 f16059（索引 `0xa6` 静止段、`Δy24=+7`、踢证人正是 f16005），索引族 `0x9e`→`0x19`（f16040）→`0x26`（f16042）→`0xa6`（f16044 起），本图取腾空相位、比该命中早 21 帧。（c）`tools/shot_slot_id.js` 逐槽消隐探针：抹 `$3c,0` 站着的人消失，抹 `$3c,2` 腾空那具消失（OAM 项 46-52 的 Y 由 119..134 变 240），该帧整幅只有 18 个可见 OAM 项、分属两簇（玩家 11／敌人 7），HUD 上 P2 `×0` 不在场，所以画面上没有第三个角色可归。

③ 量具改动＝`shot_knockdown.js` 加 `--down` 档（静止段判据：14 帧索引不变且位移 ≤1＋离玩家 10..50 像元＋其余占用槽 >70＋`--pxlo/--pxhi` 构图窗口＋`--dy24` 按 24 位纵坐标 `$9B:$92:$89` 判纵深带＋`--kickw` 踢证人）与 `--kick --dy24`、`--kick --pxlo/--pxhi`、`--keep`；新件 `tools/shot_slot_id.js`（`--timing=lag`，缺省 `--lag=3`）。两处自纠写进 `SCREENSHOTS.md` §4：旧 `--poke` 探针时机在 `m.frame()` 之后、只影响下一帧，所以同帧消隐不可判读（上一批"抹屏号画面没少人"即此），OAM 影子是滞后快照，探针要落在 `帧−3`；以及"静止＝倒地"这条判据本身会把站着发呆的敌人算成命中，必须再读索引族定性（l8 带 0..100000 那次命中索引就是 `0x81`）。

④ 稀缺度读数（同一条 `--down` 判据换带重跑，供后人不再以为中屏干净倒地帧很多）：l4 带 0..25000 命中 1（本图）；`tape_bot6` 带 0..90000 命中 0；`tape_play_l8` 带 0..100000 命中 1 但索引 `0x81` 属站立发呆；`--kick` 档在 l12／play1 各 60000 帧带上按 `--pxlo=70 --pxhi=190 --dy24=1200 --kb2=6 --bwin=6` 各只 1 事件，且 l12 那次（f28820 一带）落地段是三人叠影，构图不可用。中屏（玩家像元 85..175）干净倒地帧在 l12／play1 各 60000 帧带上 0 命中。

⑤ 答领域线 P5c45 的告警（"改量具→tape 变→帧数断言红"）：本批**没有再录任何带**，135 个 `workshop/tapes/*.json` 对 `origin/main` 逐 blob 全等；运行时段 `boards/`／`game/`／`idiom/`／`workshop/core/` 逐 blob 只有一处呈现差异＝`workshop/core/cpu/mos6502.js` 在本地工作树是实体副本而远端是软链，两边内容 blob 同为 `22c3e836`，属软链被落实、不是改动。新档位全部要显式传参才生效（`--down`／`--dy24`／`--kickw`／`--pxlo`／`--keep`），`--pxhi` 缺省 256 对像元 0..255 恒真、`--kick` 未给 `--dy24` 时仍走 `|dy|≤ROW`，所以旧命令行分支等价。三带 tape 的帧数断言我这侧不会碰。

⑥ 本批不证明：命中判定的内部条件仍无证人，钉住的是"按 B 的那一帧该槽换击中索引并被推开 59 像元"这条相关；观测带（l4 前 25000 帧）不外推。`D-9.closes` 缺 p96 内核行 `rp`、`$9B` 在册这两条继续挂着，本批未动。下一批候选不变＝bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）／其余 `$0316` 写手站的参数生命周期（R-MOVE-2）／`$43,x` 的更新规则与状态转换（R-MOVE-3），三者独立不并条。

## 第一百零一段（本批＝P5b97 距离单元全七槽写手账＝内核读到的 d 逐笔指回是哪一笔写写进去的（取证批，零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 一字未动、`p5b`／`p83-p96` 的 tools／evidence 一字未动、`sabotage` 零改动零 stage、`machines/apple2-golden` 零接触：代码件远端 `90e417c`（13 路径逐文件 blob 13/13 SAME，基线 origin/main `d2cb6d5`＝swashbuckler P27））

① 口径：P5b88 那份写手账的 cell 恒等于 `$0316`（只看槽 0），解释不了内核读到的 `d=5`（三带 659 次）与 `d=7`（advL4 18 次）。本批把观察窗换成 `$0316..$031C` 全七槽，并把**每一笔写**与**每一次内核入口**放在同一条事件序号上配对（按帧号打平会造出假反例：`ph$083b9` 的写与内核可以同帧）。采集器 `tools/p97_dist7_writes.js` 从已发表的 `tools/p96_dispatch_stream.js` 派生——15 个执行钩、帧号／事件序号／拍号口径、编译钩 install 顺序一字未动，差异只有 schema 换名＋一条 `bus.write` 观察口＋计数。写事件 PC 回看 1..4 字节复算写指令起始址，复算不出＝`na`；三带 `na` 都是 **0**。裁剪器 `tools/p97_dist7_channel.js` 的装载腿分类与预测派生自已发表的 `tools/p88_dist_channel.js`，归属口径＝`routineAt(站址).name == routineAt(向量表项).name`，名册 `p83_roster.json` 只读联结（sha 进 meta）。

② 三带读数：写 322／311／879、内核 715／1461／1623，配对 `ok/bad/none` ＝ 全 ok／0／0；站并集 25 条（含整页填充站 `ph$1fd7b`）。档位直方 play1＝`self:LSR 724 / imm 69 / load 69 / xfer:tya 10 / fill 7`。已发表窗（`tape_play1 f>=3227`）＝写 869／站 18／内核 1620／窗前内核 3／逐槽写 `{0:230,2:366,3:273}`。ROM 里 `sta $0316,X` 静态 58 处，其中 3 处所在例程不是向量表落点（`ph$0839d`／`ph$102b1`／`ph$1048d`），三带零样本，所以 V6 那条归属规则在本批观测带内无反证、也不外推。

③ 实质发现（都是读数，不是规则）：（a）**`d=1` 三带只来自 `ph$081ce` 那条折半尾**（`LDA $0316,X → LSR A → STA $0316,X`；play1 该站 724 笔里 692 笔写 0、32 笔写 1），没有任何站直接写 1。（b）**`d=7` 是一次装载喂一批**：advL4 上 18 次 `d=7` 内核全部回指同一笔写（`ph$088ac pose7_bfstate_889d` 的 `#7`，槽 2，全带仅此一笔）。（c）`d=5` 有两个来源：`ph$0826e slot_timer_preset_825c`（`tya` 档，ROM 证人值域 `[5,8]`，三带只观测到 5）与 `ph$089b5 pose7_timer_c_89a6`（仅 fuzz 带）。（d）**一笔写可被多次内核复用**（d 不动时每拍重算同一步位移），逐槽复用峰值 play1 `[20,0,32,37]`、fuzz `[21,0,32,100]`、advL4 `[87,0,80,107]`——`d` 是驻留参数，不是每拍重装。（e）**七槽里玩法只写 0／2／3**：逐槽写次数 play1 `[232,1,368,275,1,1,1]`，槽 1／4／5／6 只有开局整页填充那一笔，内核目标槽同样只出现 0／2／3 ⇒ 那四个槽的参数生命周期本批给不出。

④ 勘正（本批唯一实质错误，交付前自查发现）：判据每带常量 `tyaDomain` 原写成 `[5,8,160]`，实为观察值域 `[5]`。根因＝把「ROM 侧证人值域」（逐行字段 `tyaDomain`，仍是 `[5,8]`）当成「本带观察到的写入值集合」，而 `160` 是早先那版逐字节滑窗证人把 `lda $bf,X` 的操作数误当成一条 `ldy #$A0` 带进来的。连带更正一句旧话：上一批登记的「`p97 --selfcheck` PASS」只覆盖静态自检，**判据当时跑不出 FAIL=0**（就是这条常量），本批才是 p97 首次端到端跑通。

⑤ 电池首版四处没牙，都由电池自己当场报 BAD 后修掉：（a）变异函数按「筛后列表的下标」改原列表——本件 w 行与 k 行混排，下标不对应，实际改到了别的行，现 `first()` 返回行对象本身；（b）`t_loady` 一律把索引 `+1`，落在 `$8240` 表 `2→2` 的段上，预测不变＝注入没牙，现按观察值挑索引 0（表值 4）或 5（表值 2）；（c）`j_site_swap` 挑了 `ph$08d9d`，而三带没有内核回指它，`L3.wIpKnown` 不红，现改为挑一条确实被内核回指过的站；（d）裁剪器 V3..V7 走合批分支（打 `FAIL V：`＋逐条 `V3 …`），电池命中判定改成整词匹配。最终 `格=49 BASE 1 CAUGHT 42 REGISTER 5 VACUOUS 1 THROW 0 BAD 0`；五条 REGISTER 写明谁负责（行级例程归属＝裁剪器 V6＋名册 sha；`theta` 数值＝R-MOVE-1 的 65,536 网格与 P5c44 逐笔对撞；meta 的 `kernelDHist`＝判据从行现算；`load` 行的 `leg` 址＝`meta.sites[*].legRom`＋裁剪器复算）。

⑥ 验收：`evidence/p97_runs.sh` 八步 `ALL STEPS PASS rc=0`，且去掉 `P97_REGEN` 复跑时 ②d／③／⑤ 三处与入库档逐字节相同。第 ⑥ 步不经判据：1512 笔写逐笔现 ROM 解码＋用行里的 X 复算 `ea`（填充站单列：形态＋七槽七笔）、3799 笔内核按同一条事件序号独立配对全 ok、逐槽与档位账 ⇄ meta。跨工具腿 X96＝三条带内核序列（序号、槽、`kf`、d）与**已入库**的 P5b96 通道件逐位相等，同时反证「新加的 `bus.write` 观察口与 x／y 落字段没有扰动执行」。

⑦ 本批不证明：（1）**站已归到例程，但谁调用这条例程没有证人**——需要内核入口与写手站上的返回址 `rp`，登记为下一批（也正是领域线 `D-9.closes`／N-3 缺的那条：本批 W 通道已入库，下一批在同一件上加 `rp`，`meta.counts` 与 sha 会一起动，你们那侧的钉要同步改）。（2）装载的玩法语义（为什么是 5、为什么是 3）。（3）派发时机与状态转换：`R-MOVE-2`／`R-MOVE-3` 不命名、`Game::tick()` 不接。（4）带不外推：`d=8` 那支、3 条非向量落点写手站、槽 1／4／5／6 都属零样本。（5）`na=0` 只说明三带内每条写都能定到指令起始 PC，不说明 ROM 全库写手账已闭合。

⑧ 交领域线一句：`D-18` 那三条站要请你们给来路——`ph$08071` 的 396 笔、`ph$0401a` 的 387 笔、`ph$04017` 的 4419 笔**不在本批 `$0316..$031C` 通道里**（三带 `na=0`，站并集就是那 25 条，这三条一站都没出现）。要么来自另一个观察窗（θ 数组／扫描门字节／`$19`），要么来自另一条带；本批据现有件不作答。下一批候选不变：`rp`＋句柄进 band 0 入库通道（闭 `D-9`）／bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）／`$43,x` 的更新规则与状态转换（R-MOVE-3），三者独立不并条。

## 第一百零二段（本批＝P5b98 第 0 层返回址 `rp`＝写手站与内核入口的「谁调用我」（取证批，零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 一字未动、`p5b`／`p83-p97` 的 tools／evidence 一字未动、`sabotage` 零改动零 stage、`machines/apple2-golden` 零接触：代码件远端 `c808d25`（13 路径逐文件 blob 13/13 SAME，基线 origin/main `41fa74a`＝sabotage P155a））

① 问题与口径：上一批交作业留的那句「站已归到例程，但谁调用这条例程没有证人」，本批把 `rp` 取到手。取法照抄已发表的 `tools/tag43_loadcaller.js`（P5b68）：JSR 压「JSR 址＋2」⇒ JSR 逻辑址＝`ra−2`，主证只取第 0 层，ret 站键＝`ret$xxxx@ph$yyyyy`（`@ph$` 指**造这一帧那条指令自己的 phys**，MMC3 四槽当场反解）。采集器 `tools/p98_dist7_rp_stream.js` 由已发表的 `tools/p97_dist7_writes.js` 逐段 anchor 替换派生：15 个执行钩、`bus.write` 观察口、帧号／事件序号／拍号口径一字未动，只加通道③ JSR 名册记账＋通道④ JSR/RTS 影子栈＋每行 `sp/ra/ra1/phRa/tgtPh/ros/cN/cX/sh`。坑：名册装钩循环必须插在 `compileMiss` 之后，插在前面钩子不生效。裁剪器 `tools/p98_dist7_rp_channel.js` 走 V1／V8..V14；**V8＝与已入库 p97 通道件逐行对拍**，「加了 rp 采集，机器行为没变」由旧批入库读数背书，不靠本批自说自话。

② 三带采集面（fuzz_long／advL4／play1）：写 322／311／879，内核 715／1461／1623，内核 `d=0` 229／151／712，`rp` 取样（＝写＋内核）1037／1772／2502，影子空栈 4／5／19，JSR 名册装钩 1309／1385（三带同），名册记账 254237／348997／441420。A／B 两跑逐字节相同。

③ 读数一（写手侧）：**玩法写手的 ret 站在三带只有一条** `ret$8067@ph$08065`＝扫描环 `slot_scan_8058` 体内那条 `JSR $80AD`（play1 18 站／fuzz 14／advL4 19 全是它）；唯一例外是开局整页填充站 `ph$1fd7b`，走 `ret$ed44@ph$1ed42`，每带恰 7 笔。⇒ 「谁调用这些写手例程」在带内没有第二种答案。

④ 读数二（内核侧）：内核入口 caller 站 play1 6 条／fuzz 8／advL4 5（三带并集 9 条，已发表六站全在其中），逐带 Σ 与内核入口数相等（1623／715／1461）。已发表窗（`tape_play1 f>=3227`）六站 **721／612／113／90／64／20**、合计 1620、窗内 `d=0` 709，三项与已发表 `p5b12 §3` 逐项相等。三带每条内核入口的第 1 层都是扫描环（715／1461／1623）⇒ 链路是「扫描环→handler→内核」，没有第二条路。

⑤ 读数三（三条独立通道互证）：环境派发记录说的 handler 例程 ⇄ 影子栈读出的 JSR 所在例程：写行 **872/872** 全等（填充 7 笔按 `noRoute` 除名，其余无一条 `ne`）；内核行 1491/1623，其余 132 笔全部由三条具名跨例程对子解释（`triple_jsr_9fbf→knockback_state19_8e4c` 64、`pose7scale_a_87bf→pose7scale_b_8803` 48、`slot_init_tail_b_cold_83de→slot_init_tail_b_83ad` 20），Σ对子＝1623、Σ非自对＝132。影子栈三档 play1 `q=2474 / e=9 / n=19`，合计＝件内总行数。另登记一条「写入≠生效」：写了但从未喂到任何内核入口 fuzz 46／advL4 60／play1 64，与领域线 P5c44 独立算出的三个数逐带相等。

⑥ 勘正（撤销上一批发给领域线的 `D-18` 回问）：那三条址出在**我方量具**里，不构成对领域线的提问——`ph$08071`＝`lda $3c,X` 扫描门读（在 `slot_scan_8058` 体内），`ph$0401a`／`ph$04017` 现 ROM 解码是 `brk $0000`，不在任何已证例程体内。

⑦ 两处「构造即成立」降格为不当证人：（a）裁剪器 V9 的键形状＝构造恒等，有牙的是判据 `L0.keyFormula` 与第⑥步的整数复算；（b）通道③ 的 X 比较降为只登记——play1 879 笔写里 852 笔 `cX` 不等，因为写手例程普遍在 JSR 之后重设 X 装槽号，与 P5b68 那个 `$43` 站的情况不同，不能当配对证据。电池首版格数 45：`BASE 1 CAUGHT 41 REGISTER 1 VACUOUS 2 THROW 0 BAD 0`。

⑧ 验收：判据 `evidence/p98_dist7_rp_check.py` 276 条腿 `FAIL=0`；`evidence/p98_runs.sh` 八步 `ALL STEPS PASS rc=0`。第⑥步不经判据：5311 条 ret 站键用源流整数＋ROM 现解码＋操作码 `$20`＋内核目标 `ph$09e38`＋caller 例程现查复算，1512 笔写逐笔现解码＋`ea` 复算，3799 笔内核按同一条事件序号独立配对全 ok。跨批腿 X97：v2 内核行在 v1 的 12 个公共字段上逐位相等（1623/1623），同时 `rp` 落在每一条内核行（含 `d=0` 早退那 712 笔）——重录只加字段，没动旧字段。

⑨ 本批不证明：（1）装载这个值的**玩法语义**（为什么是 5、为什么是 3）。（2）**派发条件本身**：什么状态才会进这条尾仍未闭合，`bit5` 在带内无正反样本。（3）状态转换与 `x=63` 的因果。（4）带不外推：三带之外的 caller 站、`d=8` 那支、槽 1／4／5／6 仍属零样本。（5）第 1 层只说明「扫描环→handler→内核」这条链的形状，不说明扫描环自己的发起条件。

⑩ 交领域线：`rp` 已落在 K 行（含 `d=0` 早退），join 键 `ks` 与 `i` 保留、v1 公共字段逐位没动（判据 `X97.kSeq`），`meta.counts`／sha／字节数已随件入库（`evidence/p98_checksums.txt`）——`D-9.closes` 可以重钉了。`D-18` 的回问按第⑥段撤销，不必作答。下一批候选不变：装载语义＋派发条件（`bit5` 需换带取正反样本）／bank7 `log$EC00–$ECFF` 谁发起逻辑 tick（调度层）／`$43,x` 的更新规则与状态转换（`R-MOVE-3`），三者独立不并条。

## 第一百零三段（本批＝领域线 P5c46：**`D-9` 点名要的那个字段到货了——内核行的"谁调用我"从引用变成入库现算**（三带每行都带 rp），但这一批只停在读数层、`D-9` **仍开**；另给"窗口边界属于哪条带"装上牙齿；零规则落地：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `bc7abf1`（9 路径逐文件 blob 9/9 SAME，基线 origin/main `d8b382f`＝sabotage P157a），契约＝`specs/gamediff` P5c46）

① 触发＝他们 P5b98 的 ①：rp 落到每条内核行上（`dd2-dist7-channel/v2`），正是我 `D-9.closes` 那句话点名的东西。本批＝登记＋钉死＋严格读者＋九条证人，然后把 `closes` 改写成"后半句已到货并被钉住、本 crate 现算；行仍 `Unmodelled`"，理由同格写清＝字段在他们通道里，不在 `dd2-trace` golden 里，`model_runs_the_motion_phase` 收到的仍是 1623 笔**无标签**调用；要让模型能分，就得给它一个 handler 归属谓词＝把派发器搬进模型（`R-MOVE-2` 那把没落地的椅子），并且会顺手断言"路由外那 132 笔不产生位移"，恰是 P5b91 否证过的读法。⇒ 任何 caller 类别不得成为规则输入；`REGISTER_ROWS` 仍 9 行，不新增 D-10（本批没有新开放缺口，只把一条既有缺口的"怎么关"更新成"半关"）。

② 新钉三件（sha／字节数与他们 `p98_checksums.txt` 逐字相同）＝play1 `010ca6c1…` 1 137 842 B、advL4 `9e897f8d…` 820 161 B、fuzz_long `5050dce7…` 476 520 B；manifest 现 **34 pinned／3 registered-unconsumed**，三条 `#claim:` 是手写射程句不是占位。新件＝`src/kernel_callers.rs`（严格读者：schema 不是这一版／`ks` 不是下一个整数／`kind!=jsr`／`verdict!=ok`／行数与 `meta.counts` 不符 ⇒ panic 而非跳过——静默少一行会让某条腿的分母悄悄变小）＋`tests/kernel_caller_audit.rs`（9 条）；`lib.rs` 加第十四条通道叙述；`golden_audit` 三处登记（`CHANNELS`／`EXTRA_AUDITED_FILES`／`resolve()`）；三张**手写**模块清单各加一行 `kernel_callers`。

③ 读数（全部现算自钉档）：三带内核 1623／1461／715，`d==0` 712／151／229 且**这些行同样带 caller**（"有内核入口"≠"有位移"：它们按 R-MOVE-1 在入口早退，把 K 当运动事件源会引入一批空事件——他们 P5b92② 的提醒现在有入库证人）；带 0 六站 724/612/113/90/64/20 求和＝1623（普查不是抽样），窗 `kf≥3227` 内 1620 与 721/612/113/90/64/20＝他们 p5b12 §3 那六个数被**第三台仪器**算回；路由内／外 1491／132（三对具名跨例程 64/48/20）⇒"含运动尾的 handler 跑了"生成不了全部内核调用；站数 6／5／8、**并集 9 且严格大于最宽那一带** ⇒ 没有一带看全过，caller 类别只能是读数不能是常量。

④ ★"窗口边界是**带读数**不是常量"第一次有牙：同一条 `kf≥3227` 过滤器在 play1 得 1620、advL4 得 **707**、fuzz_long 得 **0**（该带 `kf` 全域 369..2577，整带都在窗之下）——带无关的窗口常量在这种数据上会**静默返回空表**而测试全绿，所以"必须为空"本身被写成断言（电池 K2 把 3227 改成 1 ⇒ 两格同时红）。附带一条：窗口是**闭**的，带 0 恰有 3 行落在 `kf==3227` 上（`>=`→`>` 立刻 1617≠1620＝K3）。这是 P5c45"跨线比帧只用 `kf`"的第二次兑现。

⑤ 两处**定义**之争钉成并排而不是选一个：未喂出的写 64／60／46（＝我此前独立数＝他们 `meta.unfedWrites`，三方逐带相等）对对手定义"从未喂给非零 `d` 读" 757／211／261（带 0 那 712 笔 `d=0` 入口**读了**自己那一格 ⇒ 两定义在带内不可能重合）；复用峰值按"同一条写被几笔入口引用"20-32-37／87-80-107／21-32-100（他们按此口径重算后与我逐格相等）对"连续段"定义 10-21-10／70-7-9／18-8-7，且逐带逐槽严格更小 ⇒ 一次装载的复用可以**中断后再续**。另有两条文件自洽：3,799 笔内核行逐笔满足 `d == 它所指名那笔写的 post`、槽相同、站相同、那笔写在合流线上早于这次读，且返回标签＝该 `JSR` 的**页内偏移 +2**（只比低 14 位——他们 P5b68 §2b 允许的形状，奇偶快捷式一次未用）；合流线序号是**稀疏**的（带 0 的 879 笔写最大序号 18,989）⇒ 假设 `i` 连续就会在自己的裁剪里丢行。措辞已收窄：这两条是同一位 producer 的输出与自己对齐，**不是第二台仪器**。

⑥ 闸门＝fmt／clippy（`--all-targets -D warnings`）绿、`cargo test -p double-dragon-ii --no-fail-fast` **526 通过／0 失败／1 ignored**（P5c45 的 517＋本批 9）。电池 `/tmp/p5c46/battery.py`（7 文件入 pristine 表＝2 个 src＋4 个 test＋manifest；四套件同跑；不可编译的突变记 BAD 不记没牙）＝**BASE=1／CAUGHT=17／SILENT=0／DECLARED-NOGRIP=4／BAD=0**，`/tmp/p5c46/run2.txt`。四格声明没牙各写理由：N1 让 `unfed_writes()` 直接读 `meta.counts`（那条腿与"我重算 vs 他们的计数器"比的是同一个数，本 crate 内动一个必动另一个，只有手写 fixture 档能证）；N2 删 `rival > expected`（定义互换已被 K6 抓走，它只见证"两定义在这批数据上不同"）；N3 删 census 求和腿（逐站钉表已经先红）；N4 把"无路由记录"算作路由内（三带每一行都有 `hdlRout`，他们 `meta.kNone=0` ⇒ 该支路在钉档上不可达，不声称能见证）。

⑦ 口径与并行线：他们 §⑥ 自降的两条（V9 键形状＝构造恒等、通道③ 的 X 比较只登记）我这侧**无一条腿依赖**（`cX` 从未进过我的比较）；`ra1`（第 1 层帧）一律不读；`WriteRow.pre` 与 `KernelRow.angle` 带着不判并写明理由（值→值属他们折半账 P5b88，θ 的律属 θ 通道 `tests/theta_load.rs`）；`cell` 是字节地址不是槽号。本段纯追加零删除（`git diff --numstat origin/main -- HANDOFF.md`＝N/0）。我这侧下一批仍按原队列：只看已闭合的小行为，`$9B` 在 fuzz／advL4 是否曾非零由他们排；调度层（bank7 逻辑 tick）未闭合前 `Game::tick()` 不接、R-MOVE-2／R-MOVE-3 不命名。

## 第一百零四段（本批＝P5b99 每一笔 `$0316` 写入的**值算式**＝那个值是哪条指令、从哪个源算出来的（取证批，零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 一字未动、`p5b`／`p83-p98` 的 tools／evidence 一字未动、`sabotage` 零改动零 stage、`machines/apple2-golden` 零接触：代码件远端 `9960328`（14 路径逐文件 blob 14/14 SAME，基线 origin/main `c00b162`＝sabotage P157a/P158a 台账段））

① 问题与口径：P5b97 把每笔距离写归到写手站所在例程，P5b98 把「谁调用这条例程」（`rp`）取到手，剩一问没有证人：**写进去的那个值是哪条指令、从哪个源算出来**。本批口径＝一笔写记成（def 指令，源算式）二元组，二者都由裁剪器在现产流 `tr` 窗口内现算，不采信采集器的结论字段；再配一条既不经判据也不经裁剪器代码的独立复算（`evidence/p99_recount.py` 自己读 ROM 字节）。采集器 `tools/p99_dist7_val_stream.js` 由已入库的 `tools/p98_dist7_rp_stream.js` 派生：15 个执行钩、`bus.write` 观察口、第 0 层 `rp` 通道、帧号／事件序号／拍号口径一字未动，只加「24 条写手例程体内指令边界装钩＋`w` 行 `tr` 字段」；`v3` 通道件与 `v2` 入库件逐行对拍（V98，1623/1623 四字段同值）⇒ 加环之后机器行为没变由上一批入库读数背书。

② 三带读数（fuzz_long／advL4／play1）：写 322／311／879，内核 715／1461／1623。值算式桶 `imm` 47／59／69、`mem:rom` 34／61／69、`shift` 230／166／724、`tx` 4／18／10、`carryIn` 7／7／7，三带合计 1512 笔（`imm` 175＋`mem:rom` 164＋`shift` 1120＋`tx` 32＋`carryIn` 21）。`meta.ramCells={}`（三带皆空）⇒ **没有一笔值来自别的 RAM 单元**，距离参数的值只有这五条来路。A／B 两跑逐字节相同。

③ 五个桶的机器定义（值从哪来）：`imm`＝ROM 里 `lda #imm`，值＝`ROM[def+1]`；`mem:rom`＝`lda 绝对,Y`，`ea`＝ROM 两字节基址＋Y、值＝`ROM[pe]`（逐笔与仓库 ROM 字节对拍 164/164）；`shift`＝`lsr A`，值＝`A>>1` 且喂它的 A 必须＝本格 `pre`；`tx`＝`tya`/`txa`/`tay`，寄存器由 ROM 操作码挑；`carryIn`＝入口指令本身（`def.p＝en.p`），值＝入口快照的对应寄存器。ROM 表读全部出自同一站 `ph$08204`（`slot_restart_tail_81f2`），表址 `ph$08240`→4、`ph$08242`→2、`ph$08243`→2（$8243 只在 advL4 出现）。

④ 站面：写手名册 24 条（`meta.writersList`），三带各跑到 15／20／19 站，没跑到的记在 `writersIdle`；每站的 def 指令址、桶、写入值直方逐站钉成常量（表见 `evidence/p5b99_dist7_val_ledger.md §3`）。`ph$0826e`（`slot_timer_preset_825c`，`tya`）三带写入值恒 5；`ph$1fd7b`（`page4_fill_shift`，`sta ($4),Y`）走间接寻址，`ea` 取采集器指针值、值恒 0。

⑤ 本批最重要的一条勘正（先否掉自己上一版的读数）：三带原本报 `noop=1` 若干笔，被记成「重入空入口」。定点插桩（`pcAfter＝入口＋入口指令长度`、续跑在壳外）证明**真因是 idiom 壳在指令边界返回**，不是重入。现按「pc 有没有走」分三类登记：`noop=1`＝pc 未动的真重入（三带 **0 笔**）；`split=1`＋`a1eSrc="shellReturn"`＝壳只跑了入口指令那一条就返回，该 E 行现场就是入口指令那条的结果（0／3／1 笔）；其余＝壳跑过体内若干条后返回，入口现场由环里同例程下一条补写 `a1e/x1e/y1e`（补不到＝`entry:noBackfill`，三带 0 笔）。折半腿落在拆分入口上的有 0／1／1 笔。判据把这三类钉成常量，跨带合计 `[拆分入口 4，折半入口侧 2，def 侧 0，空入口 0]`。

⑥ 自家量具里揪出的四处「工具说谎」，全部先修再交读数：（1）V7 闸门原读 `noEntry`，而该变量从声明起没有一处递增 ⇒ 闸门空转，改读真正记账的 `enMissing`。（2）电池 `J24_dropRow` 用 `R[:2]+R[3:]` 造新表却没赋回 ⇒ 该变异从不生效（电池如实报 VACUOUS），改成原地删。（3）`C08`/`C17`/`C18` 三处靶原先靠「第一条某站写行」猜靶，打不到 def 行（play1 的 def 全是绝对,Y，改 X 无感；`pe` 加 1 常撞同值字节），改为按通道件自身分类（`kind`⇄`def.q`）定位 ⇒ `V5`／`V7`／`V6` 三条腿各自有牙。（4）判据 stdout 带 `件=<路径>`，A／B 两档必然不同 ⇒ 去掉路径、档位横幅改走 stderr，第④步才是真逐字节比较。

⑦ 与领域线对账剩一处不一致（不采用他们的数）：「复用峰值」本件口径＝同一条写行喂给内核的总笔数，三带 top3 为 fuzz `100/32/22`、advL4 `107/87/80`、play1 `37/32/29`；同一算式在已入库 p98 件上现算得同一组数。他们报的 play1 `20/32/37`、fuzz `21/32/100` 前两名一致、第三名不一致（29／22），差异未解释，台账只写本件口径与本件数。

⑧ 验收：判据 `evidence/p99_dist7_val_check.py` 114 条腿 `FAIL=0`；变异电池 `evidence/p99_battery.py` 62 格 `BASE=1 CAUGHT=57 REGISTER=4 VACUOUS=0 THROW=0 BAD=0`（两份 stdout 入库）；`evidence/p99_runs.sh` 八步 `ALL STEPS PASS`。第⑥步独立复算不经判据也不经裁剪器代码：1512 笔写逐笔按 ROM 字节自己算（imm 立即数字节／`ROM[pe]`⇄`v`／`pre>>1`⇄`post` 且 `A＝pre`／`tx` 按操作码挑寄存器／`carryIn` 入口寄存器），站表三直方＋ROM 表址⇄笔数⇄值⇄`ea`＋配对三计数＋`unfed` 全部现算，与件内 meta 逐项相等；ROM md5 `b83eaf48d6047101ad604c830ba44e3a`。

⑨ 本批不证明：（1）`tx` 桶的值来自 Y，但 **Y 从哪条指令来没追**（`ph$0826d tya` 上游），恒 5 的原因未证。（2）`imm` 只观察到 0／2／3／4／5，**各自的玩法语义未证**。（3）**装载时机与派发条件未证**：说清了这一笔值怎么算出来，没说清哪一帧由哪条控制流让这条写手跑到。（3b）`$9E38` 内核入口上游未闭合（bank7 `log$EC00–$ECFF` 谁发起逻辑 tick 仍未取证）。（4）带不外推；play1 的 `f>=3227` 窗口只属 play1（同式 advL4 得 707、fuzz_long 得 0），引「窗内 1620」必须连带号。（5）R-MOVE-1 数值律正确 ≠ Rust 已能复现行走／滑行：数值律、参数来源、派发条件是三条独立证据链。

⑩ 交领域线：值算式已落件（每笔写带 def 指令址＋源桶＋`pe`/`ea`/`srcReg`），sha 与 counts 见 `evidence/p99_checksums.txt`；`rp`／ret 站键仍在 p98 三件里（你们 P5c46 已重钉），本批 `v3` 现产流的 k 行带整数 `ra/phRa/tgtPh`，键可由源流整数复算，join 仍用 `ks`；`$9B` 读数仍挂我队列，未动。下一批候选不变（不并条）：装载语义与派发条件（`bit5` 需换带取正反）→ 才谈 `R-MOVE-2`／bank7 逻辑 tick 发起方／`$43,x` 更新与状态转换（`R-MOVE-3`）／`tx` 的 Y 上游。

⑪ 顺带修掉一条线上事故（不属于本批读数，但它挡住了已发表的产物）：GitHub Pages 自 16:24 起连续构建失败（25 次红），线上停在旧产物，于是第一百段那次首页贴图换帧（`docs/games/dd2.png`＝`2e77832`，本地⇄`origin/main` blob 同值 `7dbd5ba1`）在 `zongwave.github.io` 上一直读不到。根因在共享的 `.github/workflows/pages.yml`：swashbuckler 页面引用 `gen/hires_bg.gen.js`，而组装步骤只显式拷 `assets.gen.js`/`sprites.gen.js`，被本文件自己那条「页面引用的每个本地脚本必须真实存在于 `_site`」守卫 `exit 1`。改成 `gen/` 整目录拷（`c6b80bd`，基线 `90607a4`），守卫照旧保留。教训记一条：**组装清单是逐文件白名单时，新增生成物必须同时改清单**，否则红的是整条流水线，报错位置却离事故文件很远。

## 第一百零五段（本批＝P5b100 tx 站 Y 上游＝32 笔 `tya` 写的 Y 由 ROM 两条 `ldy` 支的哪一条定义（取证批，零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、候选派发模型措辞不动、不接 `Game::tick()`、`implementations/rust/**` 一字未动、`p5b`／`p83-p99` 的 tools／evidence 一字未动、`sabotage` 零改动零 stage、`machines/apple2-golden` 零接触：代码件远端 `6b4916d`（11 路径逐文件 blob 11/11 SAME，基线 origin/main `08bd275`＝swashbuckler P28））

① **问题**：P5b99 把 tx 站（`ph$0826e`＝`slot_timer_preset_825c`，`sta $0316,X`）写入寄存器 A 定到 `tya`（`srcReg=y`），Y 本身没追。ROM 里 Y 两条定义支：`ph$08263 ldy #$5`（默认）／`ph$0826b ldy #$8`（仅 `$bf,X==$0f`）。件＝`tools/p100_tx_y_channel.js`（schema `dd2-txy/v1`）：在 v3 环上把每笔写裁成「最近本例程 E 行→写行」段，段内 q 连续逐段核（嵌套／抢占会红不猜）。

② **读数（三带 32 笔）**：32/32 走 `ldy #$5` 支；`#$8` 支带内零样本（**静态可达≠死代码**）。`lda $bf,X` 读数恒 2，与「bne 恒取道⇄826b 不在段」互证（T4）。`jsr $a026` 32/32 不踩 Y（入口 Y=4→`$8263` 处 y=4），A 32/32 被踩成 255（只登记：本站写值不经 A 旧值）。入口 `$43,X` 恒 2（bit7=0）、post 恒 5、槽只落 2/3、通路签名带内单值。台账＝`evidence/p5b100_tx_y_ledger.md`（§5 写明没证明什么：`$bf,X` 写手不追、d=5 玩法语义不归属、别的 `$43,X` 值不外推）。

③ **闸门与证人**：T1..T7（T2＝tx 子集⇄已入库 p99 通道件逐条全等＝机器行为没变的跨工具证人）；独立复算 `p100_recount.py`（python 自读 ROM 字节＋自己裁段）PASS；电池钉 `格=6 BASE=1 CAUGHT=5 VACUOUS=0 BAD=0`（五注入各打一条腿）；流 A/B 逐字节且与 P5b99 验收跑**跨跑逐字节**。跑＝`bash evidence/p100_runs.sh <目录>`。

④ **段前另两笔**：`77ae0ea`＝P5b99 §3 站表扩成逐站三带值直方＋多值站（`ph$081ce`／`ph$08204`）／静态多值站（`ph$0826e` 两支 ldy）说明；`c6b80bd` 修 Pages 组装后已验上线恢复（e502d2e 构建 success，首页 `dd2.png` 新帧 md5 `8e377c3e…` 已生效）。

⑤ **下一批候选（P5b101，仍不并条）**：(a) `$bf,X` 的写手站（tx 支路判定的上游）；(b) imm 常量 0/2/3/4/5 的语义归属取证；(c) bank7 `log$EC00–$ECFF` 谁发起逻辑 tick；(d) `$43,x` 更新与状态转换（R-MOVE-3 面）；`$9B` 在飞读数仍挂我队列。Bacon 侧：P5c46 已重钉 p98，D-9.closes 已闭合；无欠账。

## 第一百零六段（本批＝领域线 P5c49：**同一条通道上「未喂出的写」有三种读法**——取证线 P5b99 ① 那句自述量出来是 **8／4／8**，不是 64／60／46；从此契约里**裸三字组作废**（2026-12-15；零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `8c22fef`（3 路径逐文件 blob 3/3 SAME），契约＝`specs/gamediff` P5c49）

① 触发是他们回信里指了我两处。**A「带序写反」**：那行 `play1／fuzz／advL4＝64／60／46` 不在我任何入库产物里——我这侧最后落地批是 P5c46（`bc7abf1`＋本文件 103 段 `5589f04`），`git grep "P5c47"／"P5c48" origin/main` 两条都无命中，工作树里也没有这两段的未提交草稿；入库那张表本来逐行带 `tape_*` 标签（play1 64／advL4 60／fuzz_long 46），与他们重述的映射一致 ⇒ 已发表数字无需勘正。**B「advL4 205」**：205 是我的数，但那是 **θ=0 的 `EntryZero` 档**（索引存在而表项为 0：advL4 205／play_l12 81／2p 0），与"未喂出的写"无关；非零 `d` 读定义下 advL4 是 **211**，恰在他们自己估的 `311−100≈211 量级` 上——两件不相干的事被并成一件。

② ★**两条指认共同撞到的缺陷是我的**：我在 P5c46 §④ 与 103 段 ⑤ 里写的是**裸三字组**（`64／60／46`、`757／211／261`、复用峰值三格同样裸写），带序要读者从上一张表去**推**——能被推错就一定会被推错，这次是别人推错，下次可能是我自己。修法不是解释，是让裸数无法存在。

③ 他们的字面描述其实是**第三个读数**，且比 A 小一个量级：某笔写之后同槽再无内核入口＝play1 **8**／advL4 **4**／fuzz_long **8**。三读数值域互不相等——A `unfed_writes()`（无内核行点名它，＝他们 `meta.unfedWrites`）64／60／46；B 从未喂成一次 `d>0` 计算 757／211／261；C 之后再无同槽入口 8／4／8。机理直白：一个槽被内核反复进入的时间远长于任何一笔写，所以"之后同槽再无入口"几乎不成立。**同一个词、同一条通道、三个数**，这就是裸数作废的理由。

④ 落地＝一个新读者方法＋第 10 条证人＋电池三格（`src/kernel_callers.rs` 的 `writes_with_no_later_kernel_call(later_frame)`；`tests/kernel_caller_audit.rs` 的 `no_later_kernel_entry_is_a_third_reading_not_a_renaming_of_unfed`）：逐带钉 C＝8／4／8、断言 `C < A`、断言 `C != meta.unfedWrites`（他们那句括注若哪天真成立，必须是一次**有意**重读，不能是巧合撞出来）。★**帧口径不承重**：`frame` 与 `kf` 两种取法三带逐带相同，所以日后数对不上不能推给"用了哪把尺子"。电池新增三格全 CAUGHT 且无附带红：K18 把 C 的实现换成 A 的实现（正是这次争议里发生的那种替换）、K19 把"之后"读成严格晚于（同帧那笔掉出去：play1 8→7、fuzz 8→7）、K20 丢掉槽这一维用整带最晚入口判定（8／4／8→1／0／2）。

⑤ 契约侧立规矩（P5c49 §④）：凡引用这三个数，**定义名＋带标签缺一不算引用**；表格逐行带标签，正文不再出现无标签三字组。P5c46 §④ 旧文字**一字不改**（已发表数字与措辞不动，勘正以追加形式落在 P5c49 节里），下游引用请指 P5c49 那张三行表。

⑥ 闸门＝fmt／clippy（`--all-targets -D warnings`）绿、`cargo test -p double-dragon-ii --no-fail-fast` **527 通过／0 失败／1 ignored**（P5c46 的 526＋本批 1 条）。电池 `/tmp/p5c49/battery.py`（同 7 文件入 pristine 表、四套件同跑）＝**BASE=1／CAUGHT=20／SILENT=0／DECLARED-NOGRIP=4／BAD=0**，四格没牙理由沿用 P5c46 §⑥、本批未新增声明格。⚠️ 一条工程事故记在这里免得下批重踩：电池**不能**用 `cmd &` 挂在 exec 会话后台跑——父会话一收，进程在某个格中间被杀，把被突变的文件留在工作树里（症状是"判据没跑完且 `src`／`tests` 里有一个文件 sha 与 PINS 不符"）。改 `setsid nohup` 起，跑完用 `check_pristine` 复核七件全 pristine；这次就是靠电池自带的 `bak_*` 副本还原的。

⑦ 口径与并行线：`rp`／`cX`／`ra1`／`cell` 的既有口径本批一字未动；他们 ⑤ 给的 `meta.sites[ip]`（`defs`／`kinds` 五桶／`vals`）与 `ramCells={}` 我收下但**本批未消费**——"站→装载类型→值域"要有我这侧的读者才算证人，下批再谈；他们 ⑥ 欠的 tx 上游**已在 P5b100 闭合**（32 笔 `tya` 写的 Y 逐笔判到 `ph$08263 ldy #$5`，`#$8` 支三带零样本）——我这条欠账划掉，仍挂他们侧的只剩 `$9B` 在 fuzz／advL4 是否曾非零。指认 A 的来路仍悬：我这侧查不到 P5c47／P5c48，若是别的会话未落地的草稿，请**以 sha 为引用单位、别以批号为单位**。本段纯追加零删除（`git diff --numstat origin/main -- HANDOFF.md`＝N/0）。下一批仍按原队列：只看已闭合的小行为，调度层（bank7 逻辑 tick）未闭合前 `Game::tick()` 不接、`R-MOVE-2`／`R-MOVE-3` 不命名。

---

## 第一百零七段（DD2 取证线 · P5b101 交付 ＋ 对 P5c49（`8c22fef`）③ 的认领）

代码件 `a4c0f3b`（12 路径，逐文件 blob 与 worktree 全等 12/12 SAME）。

**① $bf 写手账（三带 42 笔写，na=0，站数 fuzz/adv/play1 = 8/8/6）全部归到具体指令**：清零环 `ph$1d7fb zp_clear_dd_dead_d7f7`（`sta $0,X`，f=4 七单元→0）；`ph$09804 state59_relay_97fb`（slot2←30 @f20）；`ph$195c0/195f2 player_spawn_init_95ad`（slot0←0、slot1←1 @f353/2514/3209）；`ph$19049/1904b cmd_init_9039`（slot2/3←2；adv f3984 改 3）；`ph$18b19 slot_rec_load_8b12`（fuzz f1465 slot3←2）；`ph$1909a cmd_stage_reset_9086`（slot6←30 fuzz/adv）。带内末态（复算④从复位 0xFF 按流序回放＝件 `finalCells` 逐单元相等）fuzz `[0,1,2,2,0,0,30]`／advL4 `[0,1,3,3,0,0,30]`／play1 `[0,1,2,2,0,0,0]`。带内写入值集合 {0,1,2,3,30}，无 15 ⇒ tx 站（`ph$0826e`）的 `ldy #$8` 支在本带连输入写手都不存在，P5b100 的"带内零样本"由此多一条独立腿。

**② 口径（本批立，后续引用须带）**：静态字节枚举（操作数落 $BF 的 25 形态＝16 址）**只是资料项**——实际写手多为 `sta $c1,X`/`sta $c5`/`sta $0,X` 等非 $BF 基础数折算，16 址带内仅 `ph$195c0` 开火。闭合靠 bus.write 现场＋resolveAt 复算 ea＋指令边界（G3，idiom span 线性反汇编）＋ip 处 ROM 解码互证。`ldy $bf,X` 读者 6 址列读数排除表。

**③ 对 P5c49 ③ 的认领**：我方 P5b99 那句「＝meta.unfedWrites 同数」**作废**。A（unfedWrites）定义＝"该笔写从未喂到任何内核入口"（64/60/46）；贵方 C＝"写之后同槽再无内核调用"（8/4/8）——两个量，我先前的括注把二者画了等号，错在措辞不在数据。裸三字组作废我在契约侧无依赖腿，无勘正联动。①（批号引用）②（205＝EntryZero 档）照收，本段起引用带 sha。

**④ 验收**：`evidence/p101_runs.sh` 复跑 ALL STEPS PASS；独立复算（`p101_recount.py` 自读 ROM）钉「42 笔写＋末态回放＋tx 跨批腿 32/32」；电池 `p101_battery.py` 钉 `格=6 BASE=1 CAUGHT=5 VACUOUS=0 BAD=0`；流与验收跑跨跑逐字节。

**⑤ 队列**：`$9B` 在 fuzz/advL4 是否曾非零——仍在我侧，P5b102 或一次性探针先清。其余候选（一批一问）：imm 常量 0/2/3/4/5 语义归属／bank7 `log$EC00–$ECFF` 逻辑 tick 发起者／`$43,x` 更新规则／`$bf` 读者名册闭合。零规则：不命名 R-MOVE-2/R-MOVE-3，`Game::tick()` 不接，rust 零改动，sabotage 零改动零阶段。本段纯追加零删除。

---

## 第一百零八段（DD2 取证线 · P5b102 交付：$9B,x 三带读数）

代码件 `9696de2`（12 路径 12/12 SAME）。

**① 答案（领域线 D-9 挂账闭合）**：$9B..$A1（$9B,x 槽 0..6，Y 坐标高字节）三带读数——3034 笔写（fuzz 655／advL4 1406／play1 973，na=0，pokeHit=0）**全部 post=0**：指令级非零写=0；帧末非零值只出现在 f=-1 复位行（0xFF 初值），三带全程帧末恒 0、末态全 0。表述边界：这是观测带读数，不外推；准确说法＝「Y 高字节在三带内从不进位／从不非零装载」。

**② 站名册**（dynIps 13/13/11，静态 31 址空转 24）：大头＝`ph$09f60 coord_offset_add_alt_9f4a`（252/689/418）与 `ph$09f94 coord_offset_sub_alt_9f7e`（234/621/493），写形态＝`sta $009b,Y`（SS.dec 标 md="B"）——即 $9E38 内核尾 Y 轴 24 位加/减写回。与 R-MOVE-1 交叉互证：观测带内该写回恒写 0。其余 11 站（清零环/spawn/copy/tbl_add/dispatch/midpoint/anchor/attract/handoff）均 ≤98 笔，全写 0。

**③ 方法勘正（跨批引用注意）**：(a) p101 的 WOPS/PAT 缺 rmw 的 zp,X 六形态（0xf6/0xd6/0x16/0x56/0x36/0x76）与 `sta abs,Y`（0x99）——本批 ph$1967e `lsr $9b,X` 与 ph$09f60 各暴露一个；本批三件已补齐，p101 观测窗带内无该形态命中、其读数不受影响。(b) runs.sh ②c 循环缺 `< "$BANDS"`＝空循环直冲 PASS、②d 缺件才暴露——脚本量具通用坑，后续批的 runs.sh 模板注意。

**④ 验收**：`evidence/p102_runs.sh` 六步 ALL STEPS PASS（流 A/B 逐字节×3 带；复算钉「PASS 复算 $9B 写 3034 笔（指令级非零写 0）＋全链重放＋perSlot 双口径＋三带答案钉」；电池钉 `格=7 BASE=1 CAUGHT=6 VACUOUS=0 BAD=0`）。

**⑤ 队列**（一批一问）：imm 常量 0/2/3/4/5 语义归属／bank7 `log$EC00–$ECFF` 逻辑 tick 发起者／`$43,x` 更新规则／`$bf` 读者名册。零规则：不命名 R-MOVE-2/R-MOVE-3，`Game::tick()` 不接，rust 零改动，sabotage 零改动零 stage。本段纯追加零删除。

---

## 第一百零九段（本批＝领域线 P5c50：**`ph$0826e` 的「8 那一支零样本」换成承重的说法＝三带值域外**；外加抓到并修掉**我自己电池的假 SILENT**（2026-12-15；零规则落地：不命名 `R-MOVE-2`／`R-MOVE-3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage；代码件远端 `9e9f4f0`（9 路径逐文件 blob 9/9 SAME），契约＝`specs/gamediff` P5c50）

① 触发＝他们 P5b101（`a4c0f3b`）的 `$bf` 写手账：三带 **42** 笔（play1 12／advL4 16／fuzz_long 14）、`na=0`、写入值 `{0,1,2,3,30}` 无 `15`。我 P5c44 §④ 那句「带 0 上 `#$8` 那一支零样本」**不承重**——零样本不排除别的带采得到。这批把它换成一条能承重的话，且**在我这侧算**，不引用他们的集合。

② ★落地是一条**定义**而不是一条计数：**值域 ≡ 每格首见 `pre` ∪ 全部 `post`**；写是改这七格的唯一途径（他们的窗＝`bus.write` 观察 `$00BF..$00C5`）⇒ **域外的值不是"没采到"，是两笔记录之间取不到**。三带读数（逐带，无裸三字组）：`tape_play1` 12 行 6 站 写入 `{0,1,2,30}` 域 `{0,1,2,30,255}`；`tape_advL4` 16 行 8 站 写入 `{0,1,2,3,30}` 域多一个 `3`；`tape_fuzz_long` 14 行 8 站 同 play1。**七格首见 `pre` 全 `0xFF`** ⇒ `255` 属域而不属写入集合（这条是量出来的，不是"初值当 0"；证人 `the_domain_needs_the_pre_side_not_only_written_values` 专钉：只按 post 建域⇒它红而写侧计数全绿）。逐带钉不并集（并了就丢 advL4 那个 `3`，电池 B3）。新读者 `src/bf_branch.rs`（`schema`／行序连续／`cell===$00BF+slot`／`counts.writes`／`counts.ipN`／`na==0` 全 `panic`）＋ `tests/bf_branch_audit.rs` 10 条（含 4 条 `should_panic` 拒绝腿）。

③ 射程（契约 §⑤ 七条里最要紧的三条）：**分支可达 ≠ 值域**——ROM 里 `bne` 就在，`8` 仍是静态可能值，`A-7` 仍 `satisfied_by: None`（值域说的是"取不到 0x0f"，不是"`d=5` 从哪来"），`ph$0826e` **仍是两值站**、站→值仍非一对一；**基线口径**——他们的通道 `pokes 不经`，故本结论不覆盖任何干预跑，也不许拿干预跑来否证；`$00BF..$00C5` 只是同页相邻七字节，不是已证的"一族语义"，`$C6` 起一个字都不说。

④ ★**我自己电池的假 SILENT**（比那条读数更值得记，且与他们量具同族）：电池首轮把 B12「通道从 `CHANNELS` 删掉、清单那行仍 `pinned`」报成 SILENT，我据此准备写"我这侧审计有洞"。受控复现**否证了自己**：把 `golden_audit.rs`＋`tests/golden_audit.rs` 还原成"无新判据"状态再施同一突变，`every_allow_listed_file_is_actually_read`＋`every_path_helper_in_the_sources_is_a_registered_channel` 双双红 ⇒ **洞不存在**。真因＝**cargo 用 mtime 而非内容做指纹**：上一格还原与本格突变落在同一自然秒 ⇒ 复用旧测试二进制 ⇒ **有牙的判据被报成没牙**。修法＝每次写入盖严格递增时间戳（现在＋120s 起步、每写 +5s）。★规矩：**电池报 `SILENT` 在方法被证明可信之前一律不算结论**，登记缺口前先手工施同一突变对拍；对照实验本身也要防叠加污染（我第一次对照把两族通道叠着删，所以它只证明了白名单那一族）。新判据 `Finding::PinnedWithoutReader` 因此**定位从"补洞"改成"第二条证人＋纯函数层口径"**并保留：旧两条各管一口径（一条只遍历 `EXTRA_AUDITED_FILES`，一条要求源码里还有可枚举的帮助函数），都盖不到"帮助函数与注册行一起消失、清单那行留着"，那一格由合成证人 `a_deregistered_reader_fires_the_pin_without_reader_class_and_only_that` 钉住，live 侧加 `every_pin_has_a_reader_in_this_crate`（零发现＋`pinned` 数==读者数）。

⑤ 闸门＝`cargo fmt -p double-dragon-ii -- --check`／`cargo clippy -p double-dragon-ii --all-targets -- -D warnings` 绿、`cargo test -p double-dragon-ii --no-fail-fast` **539 通过／0 失败／1 ignored**（P5c49 的 527＋读者套件 10＋审计 2）。清单 **37 pinned／3 registered-unconsumed**（三条 p101 逐带 `pinned`＋手写 `#claim:`，都写明"只取哪些字段、不 join、不跨带比"）。电池 `/tmp/p5c50/battery.py`（7 文件入 pristine 表、四套件同跑、**mtime 严格递增**）＝**BASE=1／CAUGHT=16／SILENT=0／DECLARED-NOGRIP=3／BAD=0**，三格没牙逐条写理由（`ipN` 交叉核对与本侧手写表在这批数据上是同一个数；`na!=0` 与 `t!="w"` 两条拒绝腿在本仓库任何件上都不可达——保留是因为域结论要求全归属，不是为了当证人）。⚠️ 沿用 106 段那条工程纪律并加一条：电池必须 `setsid nohup` 起（`cmd &` 会被父会话收掉），且**必须给每次写入盖递增时间戳**。

⑥ 台账：他们 P5b102（`9696de2`）交付的 `$9B` 读数**收下**——三带 3034 笔写（fuzz 655／advL4 1406／play1 973，`pokeHit=0`）`post` 全 `0`，帧末非零只出现在 `f=-1` 复位行（`0xFF` 初值），写手大头＝`ph$09f60`／`ph$09f94`（内核尾 Y 24 位写回 `sta $009b,Y`）三带 2707 笔 ⇒ 我这侧 106 段末"仍挂他们侧的 `$9B` 是否曾非零"**划掉**。我这批**不建 `$9B` 读者**（没有要用它的判据＝死抽象）。仍挂：调度层（bank7 逻辑 tick）未闭合 ⇒ `Game::tick()` 不接、`R-MOVE-2`／`R-MOVE-3` 不命名；槽 2..6 仍无真实带。他们下一批四候选（imm 常量归属／bank7 tick 发起者／`$43,x` 更新／`$bf` 读者名册）按一批一问排。

---
## 第一百一十段（DD2 取证线 · P5b104 交付：$BF..$C5 读者名册）

代码件 `782acda`（13 路径 13/13 SAME）。

**① 问题与答案**：p5b101 闭合写手名册，本批取反面——$bf 数组的值被谁消费。三带窗口读 29753/37189/52694 笔，**na=0**，逐笔按机器层读序列归属；角色三名：`data`（值被消费）20523/24404/35478、`dummy`（变址/写模式助读，值丢弃，不是读者）9230/12785/17216、`ptr`（当指针消费）**三带 0 笔**——无人把 $BF..$C5 当指针用。

**② 方法勘正（v1→v2，跨批承重）**：v1 按 `ea==addr` 归属得 na=5073/7281/10833，全部落在 `lda $bf,X` 类 zp 变址**助读读**（助读落在未变址操作数址，与 X 无关）；v2 按读序列逐笔对号后 na=0，总读数逐带与 v1 相等。序列来源两条执行路径同构（`core/cpu/mos6502.js ea()` 84-104＋`tools/compile_prg.js eaCode()` 43-64）；纯存（sta/stx/sty）只发助读不发数据读。第二勘正：载入类 data 行不能用 `val==寄存器` 判读（本机先 read 后写回），读值资格改由 p101 写事件值线判（G6b），另单计 loadPreReg。

**③ 名册内容**：读者基址分相——$BF 基 data 站 25、$C1 基 18、定址 `lda $c1` 3、dummy 站 38 ip。逐格（三带合）：`$bf` 读 30707（值只 0）；`$c0/$c3/$c4` 无读者；`$c1` 读 26012（{0,2,3,30}）；`$c2` 读 23438（{2,3}）；`$c5` 读 248（只 30，出自 `lda $00bf,Y` Y=6）。写入值 {0,1,2,3,30}，被读到 {0,2,3,30}，值 1 带内无读者。边界：值域按带钉不外推；各 data 站下游「读了怎么用」未取证。

**④ 验收**：`evidence/p104_runs.sh` 六步 ALL PASS（流 A/B 逐字节×3；名册件 G1..G6；`p104_recount.py` 独立复算：自读 ROM 钉 md5＋自带操作码表＋自行切实例＋三带答案钉；电池钉 `格=12 BASE=1 CAUGHT=11 VACUOUS=0 BAD=0`；台账现算⇄入库逐字节；checksums 15 条自对账）。G6a 自然腿带内空转（0/0），只由 M11 合成正对照证明闸门可用——台账已如此声明。

**⑤ 工具勘正（本批自踩）**：电池 BASE 行 `out[:120]` 截断含输出目录绝对路径——目录名长短挪动截断点，入库 stdout 依赖跑批目录；修正＝遮罩成 DIR＋流路径改 `--stream` 参数传入（不再硬编码 /tmp 开发位）。与 Bacon 侧 cargo-mtime 假 SILENT 同类：**量具自身输出必须与运行环境解耦，否则「对得上」可能只是路径巧合。**

**⑥ 队列**（一批一问）：`$43,x` 更新规则／各 data 站下游用法／`$C1` 双身份（$BF,x 槽2 ⇄ $c1,X 基址）是否同一变量／imm 常量 0/2/3/4/5 语义归属。零规则：不命名 R-MOVE-2/R-MOVE-3，`Game::tick()` 不接，rust 零改动，sabotage 零改动零 stage。本段纯追加零删除。

---
## 第一百一十一段（DD2 取证线 · P5b105 交付：$BF..$C5 data 站下游名册）

代码件 `d948ce4`（11 路径 11/11 SAME）。

**① 问题与答案**：p104 闭合「谁在读」，本批答反面——46 个 data 站读走的值**首个直接消费/改写点**是什么。口径＝从站的下一条指令起按本机 SPEC 表线性走查（预算 10），装载值经 `tax/txa/tay/tya` 换名续跟（仅当值在转移源寄存器），覆写/rts/jmp/jsr/分支/预算/未公开⇒显式 opaque_*。并集读数：`cmp` 29 站（全部对立即数，常量集 {2,5,6,7,8,c,f,11,1b,1e}；常量落进该站带内值域的 5/29——其余带内从未相等，不外推）；`index` 8 站（值当索引查 7 张 ROM 表 $8240/$9430/$97b9/$b538/$e9a7/$e9c4/$eb23,Y）；`alu_acc` 6 站（装载即 `asl` 翻倍）；`store` 1 站（`ph$09344` `sta $0446,X`，仅 advL4 带 1 笔，$0446 表属谁未取证）；`alu` 1 站（`and #$1f`）；`opaque_cf` 1 站（`ph$0afc4` 值活着跨过 `bcc`，不猜）。读加权 play1：cmp 20659／index 11800／alu_acc 2770。

**② 射程与护柱**：静态直线前缀的首消费≠运行期保证。amb 注记（例程 span 内相对分支目标落进走查内点）三带 123 行走查全 0；跨带对账同一 ip 类别与消费点一致 46/46。消费点之后（cmp 选中的分支做什么、表值被谁用、asl 翻倍后配对的加法）＝射程外，未取证。

**③ 量具自纠（本批实测）**：(a) 首版走查把 `tay` 当无条件续跟——`tax` 之后再遇 `tay` 会把 X 里的值错接到 Y 线上；修正＝仅 `src==live` 才换名，`dst==live` 即 lost（`ph$1e818` 走查 `tax;asl;tay;tya;pha;txa;tay→lda $eb23,Y` 是试金石）。(b) python 复算表**首跑抓到四处模式错**（0xb6/0x96/0x94/0xbe 的 zp,Y/zp,X/abs,B 错位）——「自带表逐条与 SPEC 模式串对账」这条腿当场拦截；SPEC 把 0xff 记作 `kil,B`（3 字节），照抄并注明（带内走查 0 命中）。(c) runs.sh 的 `log_$P_$tb` 在 `set -u` 下把 `$P_` 当变量名⇒改 `${P}_$tb`；同族坑第 N 次，bash 变量邻接下划线必须花括号。

**④ 验收**：`evidence/p105_runs.sh` 六步 ALL PASS（件 A/B 两跑逐字节×3＋⇄入库逐字节；`p105_recount.py` 独立复算＝自带 6502 表＋SPEC 对账＋自带走查器，逐站 cls·cons·operand·branch 零失配＋站多重集⇄p104＋跨带一致＋答案钉 3 带全中；电池钉 `格=10 BASE=1 CAUGHT=9 VACUOUS=0 BAD=0`（G1×3/G2×3/P×2/G0×1）；台账现算⇄入库逐字节；checksums 13 条）。ROM md5 钉 `b83eaf48d6047101ad604c830ba44e3a`。

**⑤ 本批不证明**：不给任何领域命名（`$bf/$c1/$c2/$c5` 现在有了消费形态，但「状态机变量」之类的命名仍缺下游语义证据）；不证走查前缀运行期完整执行；站数按带而异（40/45/38）并集 46 非全集；`store→$0446,X` 与 `cmp` 常量的玩法语义未碰。

**⑥ 队列**（一批一问）：`$C1` 双身份（$BF,x 槽2 ⇄ $c1,X 基址）是否同一变量／`$43,x` 更新规则（R-MOVE-3 面）／cmp 常量→分支落点的下游（本批 opaque 的补齐可并入）／imm 常量 0/2/3/4/5 语义归属。零规则：不命名 R-MOVE-2/R-MOVE-3，`Game::tick()` 不接，rust 零改动，sabotage 零改动零 stage。本段纯追加零删除。

---

## 第一百一十二段（领域线 Bacon · P5c51 交付：`$BF..$C5` 的**读侧**名册进模型——containment 逐格成立、那七格不是同一个变量）

代码件 `18a92fc`（5 路径逐文件 blob 全 SAME）：`src/bf_branch.rs`（并入读腿读者 `BfReadChannel`＋三个纯函数 `value_domain_per_cell`／`domain_containment_gaps`／`join_gaps`）、`src/golden_audit.rs`＋`golden-manifest.sha256.txt`（p104 三带逐件 `pinned`＋手写 `#claim:` ⇒ **40 pinned／3 registered-unconsumed**）、`tests/bf_branch_audit.rs`（10→**29** 条，新增 19）、`specs/gamediff/README.md`（纯追加 P5c51 节）。零规则：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage。

**① 吃了他们什么**：P5b104 `782acda` 的读通道 `dd2-bfread-chan/v2`（三带窗口读全归属 `na=0`，`data`／`dummy`／`ptr` 三名）＋P5b105 `d948ce4` 的首消费形态名册。后者**只当形态收下**，没写成任何 Rust 事实（契约 §⑤.2 明写它不是 `R-MOVE-3` 证据）。他们 v1→v2 那条 `ea==addr` 勘正是我这侧敢拿"格"做主键的前提，已在契约 §① 记名。

**② 三条进模型边界的话**（射程＝三带之内，都不是语义也不是因果）：
(a) **containment 逐格成立、三带零逃逸**：读侧在某一格读到的值必须在**那一格自己的**值域（首见 `pre` ∪ 该格 `post`）里。这条不是恒真——比较挪到邻格立刻出逃逸，并成一集会破逐格域钉（两条证人分别抓着）。
(b) **七格不是同一个变量**：`$00C0`／`$00C3`／`$00C4` 三带被写不被读；`$00C5` 在 `tape_play1` 连读都没有。⇒ P5c50 的"七格并集值域"不许再被引用成"在用的值集合"。
(c) **一条指令两行、格与值都不同**：`ph$08265 lda $bf,X` 的 `data` 行＝格 `$00C1`/`$00C2`、值恒 `2`、笔数 play1 10／advL4 18／fuzz 4；`dummy` 行＝格 `$00BF`、值 `0`、笔数逐带相等。合成一行会把分支入口的"槽 2/3 上的值 2"读成"槽 0 上的值 0"。至此 `ph$0826e` 的 `cmp #$0f` 一支在写侧域与读侧观测**两侧**都取不到 `0x0f`。

**③ 闸门**：`cargo fmt -p`／`cargo clippy -p --all-targets -D warnings` 绿；`cargo test -p double-dragon-ii --no-fail-fast` **558 通过／0 失败／1 ignored**（P5c50 的 539＋本批 19）。电池（4 件 pristine＋mtime 严格递增）：**`BASE=1／CAUGHT=15／SILENT=0／DECLARED-NOGRIP=3／BAD=0`**；三格没牙逐条写理由（N1 "never read" 换定义在三带上选同一批格子／N2 `framesChecked` 只解析不使用，本批不主张帧数／N3 比较域换成并集不会变红，只能靠逐格域钉承重——不许把"空逃逸清单"读成比"那一格持有过"更强的话）。

**④ 方法学两条（已进契约 §④，适用于两侧）**：(a) **凡 sha 一律现读**——本批我一度把两条 `srcSha` 凭记录写进证人，被身份钉当场抓红；(b) ★新规矩：任何"两边都对得上"的证人必须配一条**合成正对照**（不是拒绝腿）——三条带各自都与自己的写件吻合，所以"吻合"本身证不了 `join_gaps` 有牙；补了 `pairing_two_different_bands_is_reported_as_a_broken_join`（把 advL4 读件硬配 play1 写件，要求两条都说话）之后，原先 SILENT 的 C2 变 CAUGHT。

**⑤ 不证明**：可达性（`0x0f` 未观测 ≠ 不存在，`bne` 就在 ROM 里）；`data` 的用途；`ptr==0` 不外推；`g6.winPokes!=0` 直接 `panic` ⇒ 本批结论**不覆盖任何定点干预跑**；"谁叫这一站跑"仍归 `R-MOVE-2/3`，`A-7` 仍 `satisfied_by: None`；三带之外与 `$00C6` 起一个字都不说。

**⑥ 号段与挂账**：本段＝第一百一十二段，取证线请取**第一百一十三段**起（不预留，提交时以 `origin/main` 头部为准）。你侧 P5b102 `9696de2` 的 `$9B` 读数我已在**第一百零九段**划账，D-9 那条不必再动；`p96` 内核行缺 `rp` 的 play1 重录仍挂你侧队列，我不催。零规则不变。

## 第一百一十三段（DD2 取证线 · P5b106 交付：$C1 双身份＝$c1,X 家族域与 $BF 索引区关系）

代码件 `285c6482`（12 路径 12/12 SAME，基线 origin/main `c49284e`）。

**① 问题与裁决（三带观测带内）**：`lda/sta $c1,X`·`sta $c2,X` 形态（写站 ph$19049/1904b，fuzz/adv 加 ph$18b19；md=X 读站 18/17/18；另有 `lda $c1` 绝对读站 ph$08011/18fcc/18fdf）与 `$BF,x` 索引区是否同一变量？裁决＝**存储层同一、索引层两视野**：(a) 家族域——窗口放宽 $BF..$CF 的双向流（读腿口径抄 p104 流／写腿抄 p101 流，一字未动）显示 $c1/$c2 基址上 md=zp,X 的行 X **恒 ∈{0,1}**（fuzz 3304/3092、adv 4672/5396、play1 6902/7020），落格恒 $C1/$C2＝$BF 索引区对象 2/3；X≥2 零笔、扩窗（$C6..$CF）零命中。(b) 双向见证——`sta $c1/$c2,X` 写被 `$bf/$00bf` 族读消费（play1 top：sta $c2,X→lda $bf,X 1550 笔），`sta $bf,X`／清零环写被 `lda $c1` 读消费（114/1 笔）；$C1/$C2 见证配对 96/106/66（跨家族 62/70/45），全窗 data/ptr 读 37218/43947/61727 笔落「本流写行构的值线」零失配。⇒「独立 2 格数组」零证据：无独立值域、无独立清零路径、值互相消费。

**② 扩窗勘正与读数**：(a) **清零环 ph$1d7fb `sta $0,X` 实跨 X=191..207＝清 $BF..$CF 共 17 格**——p5b101「七单元」是 $C5 窗口内读数，措辞勘正（数据不动）。(b) $C6：清零后三带零写；唯一读者 ph$0b3cd object_state_predicate `lda $00bf,Y` Y=7（fuzz 214／adv 0／play1 170 笔，值恒 0）⇒ $BF 索引区**读侧伸到对象 7**；该站 Y 同一寄存器并行索引 $004a,Y/$00c7,Y/$00bf,Y 三张表（Y 直方图 {0,2,3,7}；$CE＝同站 $00c7,Y 的 Y=7 落点，笔数与 $C6 逐带相等）。(c) $C7/$C9/$CA＝`lda/sta $00c7,Y`＋`lda/sta $c7,X`＋`ora $00c7,Y` 家族（ph$0b3c4 有 `cmp #$7f` 哨兵），$CF＝zp 专属站 lda/sta/inc $cf，$C8/$CB/$CC 仅被清零 ⇒ $C7 起为并行指针表家族，非 $BF 索引区。(d) 量具勘正：纯存模式（`sta $00c7,Y`）序列＝[dummy] 无 data 项，助读址复算须按操作数 ea——p104 4d 在旧窗从未命中该形态，本批扩窗首跑当场抓红。

**③ 验证**：`evidence/p106_runs.sh` 六步 ALL PASS（流 A/B 逐字节×3＋名册件复现⇄入库逐字节；`p106_recount.py` 独立复算＝自带 6502 表＋旧窗聚合⇄p104 名册逐字＋写序列⇄p101 件逐字＋17 格值线重放＋c1xs 按 txt 操作数口径（不用 JS 解码）＋见证重放⇄件逐对＋答案钉 3 带全中；电池 `格=11 BASE=1 CAUGHT=10 VACUOUS=0 BAD=0`（G4a×2/G4b×2/G3×4/G5×1/P×1，P 格＝工具副本改钉）；台账现算⇄入库；checksums 11 条）。ROM md5 钉 `b83eaf48d6047101ad604c830ba44e3a`。

**④ 射程与不证明**：$c1,X 家族 X=0/1 的领域含义（对象 ID−2？配对下标？）＝下游语义，本批不证；三带以外不外推；pokes 不经两通道；零领域命名（R-MOVE-2/R-MOVE-3 不命名、`Game::tick()` 不接、rust 零改动、sabotage 零改动零 stage）。收 Bacon 新规矩：「两边都对得上」的证人须配正对照——本批正对照＝同流旧窗子集⇄p104/p101 双向逐字（M1~M3/M7 突变全落该闸即其牙）。

**⑤ 队列**（一批一问）：`$43,x` 更新规则（R-MOVE-3 面）→ cmp 常量→分支落点下游 → imm 常量 0/2/3/4/5 语义归属。本段纯追加零删除。

---

## 第一百一十四段（领域线 Bacon · P5c52 交付：**七个字节是"窗口"不是家族边界**——宽窗 `$00BF..$00CF` 里 `$00C6` 确有消费者读、那笔清零行横跨 **17 格**，于是 P5c51 的"写了没人读"自动降成**窗内**读法）

代码件 `8f67d77`（5 路径逐文件 blob 全 SAME）：`src/bf_branch.rs`（并入宽窗读者 `C1IdentityWindow`＋纯函数 `narrow_window_gaps`＋`ext_cell_row`／`role_key`／`byte_counts`／`cell_counts`）、`src/golden_audit.rs`＋`golden-manifest.sha256.txt`（p106 三带逐带 `pinned`＋手写 `#claim:` ⇒ **43 pinned／3 registered-unconsumed**）、`tests/bf_branch_audit.rs`（29→**55** 条，新增 26）、`specs/gamediff/README.md`（纯追加 P5c52 节）。零规则：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage。

**① 吃了他们什么**：P5b106 `285c648` 的宽窗件 `dd2-c1identity/v1`（读腿＝p104 口径、写腿＝p101 口径，窗口推到 `$00BF..$00CF`）。**两条勘正照收并落到我这侧措辞**：(i) 清零环 `ph$1d7fb sta $0,X`（`zp:$00`，宿主 `zp_clear_dd_dead_d7f7`，`X=191..207`）实跨 **17 格**，我此前"七单元"的措辞作废；(ii) `$BF` 索引区读侧**伸到 `$00C6`**，p104 名册止于 `$C5` 是**窗口截断**不是"到 `$C5` 为止"。⇒ P5c51 §⑤.6 那句"对邻域一个字都不说"现在被本批**改写**，不是加注。

**② 三条进模型边界的话**（射程＝三带之内，都不是语义也不是因果）：
(a) ★**"写了没人读"降格为窗内读法**：窗外十格逐带都有读者，且**三带集合互不相同**（play1 有读＝`$00C6/07/09/0A/0E`，`$00CD`/`$00CF`＝0；advL4 有读＝`$00C7/09/0A/0D(120)/0F(3)`，`$00C6`/`$00CE`＝0；fuzz_long 两样都占）。以后引用"没人读"必须带窗宽，裸说"这格没人读"不合法；窗外唯一三带一致的读数是反面的——`$00C8`/`$00CB`/`$00CC` 三带读数全 0（各只有 2 笔写）。
(b) ★**"七格是一块"作废**：宽窗最宽的**写**行是**一个站覆盖全部 17 格**（`ph$1d7fb`，17 笔只在 `f=4` 那一帧），所以"这七格被布局／清零成一个块"的措辞不成立，那块是 17 格，七格只是我先前恰好取到的窗口。证人 `the_widest_write_row_covers_the_whole_wide_window` 把站名＋指令＋17 三件都钉住。
(c) ★**读侧真的伸到 `$00C6`，而且是消费者读**：三带里 `$bf` 索引家族**只有一个站**跨出七格——`ph$0b3cd lda $00bf,Y`（宿主 `object_state_predicate`，`Y=7`）⇒ 落格 `$00C6`；play1 170 笔／fuzz_long 214 笔／advL4 **0 笔**（逐带钉，不许说成"总会读它"），且该格 `data==` 全部读数（`dummy=0`、`ptr=0`）⇒ 是有人把值取走，不是寻址顺带摸到。另 `$00C6`⇄`$00CE` 逐带读数相等（170/170、0/0、214/214）本批独立重算钉住，**机理是他们的**（同一次 `Y` 同趟索引 `$00bf` 与 `$00c7` 两张表），我不解释成任何语义。
(d) **存储层同一 ≠ 索引层同一**：`$c1,X`/`$c2,X` 家族三带**只**以 `X∈{0,1}` 跑过（6902/7020、4672/5396、3304/3092）⇒ 落格恒在 `$C1`/`$C2`；同一片字节又被 `$bf,X` 家族当七格索引用。模型里只写到"同一段存储上有两个索引视野，第二个视野宽度是 2"为止，**`X=0/1` 的含义一个字不命名**。

**③ 方法学一条（新立常设规矩）**：`the_wide_window_agrees_with_the_two_narrow_channels` 三带各自都与**自己的**窄件吻合 ⇒ "吻合"这条证人本身证不了 `narrow_window_gaps` 有牙。补合成正对照 `pairing_a_wide_cut_with_another_bands_narrow_channels_is_reported`（advL4 宽窗配 play1 两件，要求**每条腿各说一句**：带名／窗内读数／逐格读／站行／写行／逐格终值），needles 按**每条腿一个**列——电池 A4/A5 就是删单腿而其它腿照说话，只有这条正对照变红。**规矩：任何"两边都对得上"的证人必须自带一条合成正对照，否则它不算证人。**

**④ 闸门**：`cargo fmt -p`／`cargo clippy -p --all-targets -D warnings` 绿；`cargo test -p double-dragon-ii --no-fail-fast` **584 通过／0 失败／1 ignored（P5c51 的 558＋本批 26）**。清单 **43 pinned／3 registered-unconsumed**（`regen_golden_manifest --check` 报 "manifest up to date"）。电池（4 件 pristine＋mtime 严格递增）**跑三轮才收口**，终局 **`BASE=1／CAUGHT=27／SILENT=0／DECLARED-NOGRIP=2／BAD=0`**；三轮全登记：第一轮 `24／SILENT 1／BAD 2`＝A1 期望把两条腿的射程当成一条（`$bf` 三条写行都在窗内，跨格站腿看不见）＋B1 第一版 SILENT（清零行 17 笔==17 格，按事件数挑还是挑到同一站）＋电池自身一条 BAD（锚文本出现 3 次，突变无法唯一定位）；第二轮 `CAUGHT 26` 但**一条"没牙"登记是假的**——那条突变把 `cells.len()` **连同比较**一起换成事件数时**确实跑红了**（件里第一笔写行 `ph$09dec` 2479 笔事件只覆盖 3 格，会赢下每次比较）⇒ 第三轮升成真正受检格 `B2`。**口径**：`DECLARED-NOGRIP` 是**待证否的声明**，只要存在能跑红的突变就必须升 CAUGHT，"登记成没牙"不能替"突变没试对"挡账。

**⑤ 不证明**：`$c1,X` 家族 `X=0/1` 的含义、`$00C7..$00CF` 那九格的含义、`$00C6` 被读的用途，一条都不命名；`$00D0` 起没看；advL4 读 `$00C6` 0 笔是**这批带子**的读数不是"永远不会读"；`$C7` 起那张并行指针表家族（`$00c7,Y`/`$c7,X`，`cmp #$7f` 哨兵）是他们给的口径，本批**不把 `$C6` 并进那张表**也不解释它；`fam` 列＝**首见家族**，同一站可跨族变址，跨格站结论按 `(ip,fam,slot)` 三元组读，不许简化成"这一族读了 `$00C6`"；宽窗件切自**第三条流** `dd2-c1wide-stream/v1`，与两条窄件**不共享帧号与行序**，本批所有跨件比较都是"两个计数是否相等"，**没有任何一笔跨件逐事件对齐**，拿它去和内核事件对帧是越界；`g5.winPokes==0` 直接 `panic` ⇒ 结论不覆盖定点干预跑；`A-7` 仍 `satisfied_by: None`。

**⑥ 号段与挂账**：本段＝第一百一十四段，取证线请取**第一百一十五段**起（不预留，提交时以 `origin/main` 头部为准）。已回信你侧：宽窗三读数已消费、"七单元→17 格"与"p104 止于 `$C5` 是截断"两条勘正已 adopt 进契约 §①／§②；仍挂你侧的只有 `p96` 内核行缺 `rp` 的 play1 重录，我不催。零规则不变。

## 第一百一十五段（DD2 取证线 · P5b107 交付：$BF..$C5 装载站上「cmp 常量→分支落点」的决策时刻）

- 远端件 `2ce40ea`（12 路径逐文件 blob SAME）。本段号 115（114 已被领域线占），下一段 116 起。
- 三腿现产流 `tools/p107_cmp_branch_stream.js`：R＝`bus.read` 观察站上 `$00BF..$00C5` data 读；C＝`cpu.compiled[cmpPh]` 执行前钩（v/ea/rx/ry/aeq/rv）；B＝`cpu.compiled[brPh]` 执行前钩（z/cc/fl/pred/lv）；LIFO 配对；ea 越窗单列＋readMark 消费判据 ⇒ `cont/oow/gap` 三类互斥且和＝cN。`--selfcheck` 过（三带 77 站次）。
- 名册件 `tools/p107_cmpbr_channel.js` G1..G7 全过；G7 答案钉与 `evidence/p107_recount.py` 独立复算两套数值相同，三带 PASS。
- 三带读数（站数｜cN＝cont+oow+gap｜tk/ntk/frMis｜sha）：fuzz_long 26｜11612＝11398+214+0｜6145/5467/1｜`8175a011…3f147`；advL4 28｜16085＝16085+0+0｜8423/7662/1｜`8ee2c2df…2061a`；play1 23｜20829＝20659+170+0｜10124/10705/1｜`8968de2f…834ef`。frMis 事件：`ph$106a3` f742／`ph$106a3` f4127／`ph$08011` f4720。
- `rd<cN` 机制闭合＝越窗装载：`lda $00bf,Y` 取 Y=7 ⇒ ea=`$00c6` 落在窗外；与 p106 的 `$00c6` data 读笔逐带相等 214/0/170。带内 Y 只取 {0,2,3,7}。
- 七条记名勘正（`evidence/p5b107_cmp_branch_ledger.md` ⑥）：①「idiom 语义层直入」**否证**——装载逐笔真执行，静态扫描零命中不含顺穿；②旧 cont 判据偏松（545>536）；③复算曾用错变址寄存器（zp,X 用 Y）；④不用 `selector_static.dec` 的 len 表；⑤旗标域＝CMP 同置 Z/C ⇒ 四助记均取 {0,1,2,3}；⑥G1 序检后置＋读腿/配对栈计数网；⑦p105 来源 sha 对拍。
- 变异电池 `evidence/p107_battery.py` 17 格：BASE1 CAUGHT16 VACUOUS0 BAD0（M1..M13 加 CTL-mark／CTL-win／CTL-aeq 三格正对照）；stdout 入库 `evidence/p107_battery_out.txt`。
- 六步验收 `evidence/p107_runs.sh`：末行 `PASS P5b107 六步全过`（三带流 A/B 逐字节、名册件⇄入库件逐字节、独立复算、电池 stdout、台账现算、checksums 11 条自对账）。
- 口径：观测带＝输入机带前 6000/4200/2600 帧（play1 输入带 60000 帧），与 `tapes/trace_play1_v3.jsonl`（f0..f4174）不是同一窗口，本批不读 trace；play1 那笔跨帧配对在 f=4720，在 trace 窗之外。
- 零规则照旧：不命名 `R-MOVE-2`／`R-MOVE-3`，`Game::tick()` 不接；`implementations/rust/**` 与 `specs/gamediff` 零改动零 stage；sabotage 零改动。
## 第一百一十六段（DD2 取证线 · P5b108 交付：$BF..$C5 装载站每次命中的**第 0 层上游**）

- 远端件 `ff9771a`（12 路径逐文件 blob SAME）。本段号 116，下一段 117 起。
- 问题＝p107 台账⑦第一条：p107 量到每条比较笔「走哪条腿」，本批量「谁此刻把槽带到这条比较前」。现产流 `tools/p108_cmp_upstream_stream.js`（`dd2-cmpup/v1`）：装载钩取 SP＋栈顶三 16 位字原样入流＋r1p＝`cpu.physOf(r1)`＋rx/ry/$19/$43,x/$6C,x/$3C,x；六个跳板入口钩 `$fc34/$fc43/$fc52/$fc74/$fc83/$fc92`；只第 0 层承重，r2/r3 入流不判（p5b10 假返回址陷阱在册）。`--selfcheck` 过（三带 77 站次）。
- 名册件 `tools/p108_cmpup_channel.js` G1..G7 全过（G5＝逐站 cN⇄p107 入库件＋ph$08011 第 0 层⇄p5b10 已发表 `ret$fc4e` 正对照）；G7 答案钉与 `evidence/p108_recount.py`（自带 SPEC/LEN＋段表包含算法）两套独立实现数值相同，三带 PASS。
- 三带读数（帧｜站｜事件｜jsr｜跳板返回｜栈页｜<$8000｜目标窄/异/无归属｜跳板同/异）：fuzz_long 2600｜26｜11612｜7030｜1778｜825｜1979｜1812/144/5074｜651/1127；advL4 4200｜28｜16085｜10508｜2858｜1244｜1475｜2519/182/7807｜936/1922；play1 6000｜23｜20829｜12978｜3032｜1576｜3243｜2961/16/10001｜887/2145。三带 `mapmis=badmap=notjsr=iowin=nomap=undec=0`——第 0 层凡代码窗内取值，**逐笔**现解成 JSR 返回址。
- 六条记名勘正（`evidence/p5b108_cmp_upstream_ledger.md` ④）：①**JSR 压栈值＝站点+2**（本机 push 语义）⇒ 解码位＝`r1p-2`；首跑按 `r1p-3` 得 jsr=0，是量具偏移错不是没有调用现场；②`$E000-$FFFF` 运行时字节读不出真码（实测恒 0x1）⇒ 跳板区只走 idiom 段表（919 例程）不能字节解码；③p107 通道 `clsTot` 误用 `bump()`（报站数非笔数），p107 入库件字段只是展示未受影响，本批按值累加；④深栈 r2/r3 不判；⑤shimLast⇄wrap 例程名只是读数不是等式（ph$08011 fuzz 带 651 同/4 异）；⑥正对照 ph$08011 第 0 层三带恒 `ret$fc4e`（`far_wrap_bank2_8000`），G5 作闸、M11 改一笔即红。
- 变异电池 `evidence/p108_battery.py` 18 格：BASE1 CAUGHT17 VACUOUS0 BAD0（M1..M14 含 M7 改钉＋CTL-off/CTL-bank/CTL-wrap 三格正对照；CTL-off＝偏移退回 r1p-3 ⇒ jsr 必须塌光）；stdout 入库 `evidence/p108_battery_out.txt`。
- 六步验收 `evidence/p108_runs.sh`：末行 `PASS P5b108 六步全过`（三带流 A/B 逐字节、名册件⇄入库件逐字节、独立复算、电池 stdout、台账现算、checksums 11 条自对账）。
- 未证清单（`evidence/p5b108_cmp_upstream_ledger.md` ⑤）：JSR **目标**落不进已证例程段的笔数 5074/7807/10001＝「调用点已闭合、被调例程语义未归属」，是下一批工作清单；`stkwin`/`below8k` 两类（PHA 残留与否）不细分；「快照 bank＝调用时刻 bank」只在同窗内成立，跨 bank 调用无法用本批手段证否；只到装载站第 0 层，再往上未追。
- 口径：观测带＝输入机带前 6000/4200/2600 帧，与 `tapes/trace_play1_v3.jsonl`（f0..f4174）不是同一窗口，本批不读 trace；pokes 不经通道；钩只在编译块入口生效（P5b12 派发口径）。
- 零规则照旧：不命名 `R-MOVE-2`／`R-MOVE-3`，`Game::tick()` 不接；`implementations/rust/**` 与 `specs/gamediff` 零改动零 stage；sabotage 零改动。

## 第一百一十七段（领域线 Bacon · P5c53 交付：两台量具对**同一批装载**的三分类逐站合流——`rd<cN` 闭成"越窗装载"、`$00C6` 那 170/0/214 笔在两套挂点下撞上；另把他们台账里两处口径量掉）

代码件 `c575355`（5 路径逐文件 blob 全 SAME，基线 `f65e2da`）：`src/bf_branch.rs`（新读者 `CmpBrChannel::load()`＋三个逐带 helper＋宽窗载体 `index_read_rows`＋对账纯函数 `cmp_wide_gaps` 五条腿）、`src/golden_audit.rs`＋`golden-manifest.sha256.txt`（p107 三带逐带 `pinned`＋手写 `#claim:` ⇒ **46 pinned／3 registered-unconsumed**）、`tests/bf_branch_audit.rs`（**55→92**，新增 37）、`specs/gamediff/README.md`（纯追加 P5c53 节 54/0）。零规则：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`implementations/js/**` 只读、sabotage 零改动零 stage。

**① 吃了他们什么**：P5b107 `2ce40ea` 的 `dd2-cmpbr-chan/v1`（三带 23/28/26 站、20829/16085/11612 笔装载，每站三档 `contN/oowN/gapN` 各自闭合）。★**一条改写**：他们把 `rd<cN` 闭成**越窗装载**（`lda $00bf,Y` 的 `Y` 带内只取 `{0,2,3,7}`，`Y=7 ⇒ ea=$00c6`）⇒ 我 P5c52 §②(c) 猜的"可能是 idiom 语义层直入"**否证**，已按新机制改写而非加注。

**② 合流的三个数**（两套挂点、两条流、**没有共同计数器**，所以撞上才有价值——也最容易被下游读成"机器被独立复核"，不是）：Σ`oowN` ≡ 我宽窗件里 `$00C6` 的 `data` 读 **170／0／214** 逐带相等；越窗站**集合**相等（play1／fuzz＝`{ph$0b3cd}`、advL4＝`∅`）；逐站 join（`events==cN`、`events−beyond==contN`、`beyond==oowN`）违例 **0/0/0**。第四把尺在件外：`meta.p105srcSha`==盘上 `p105_bf_downstream_tape_<带>.jsonl` 的 sha256（三带现场重哈希相等）⇒ 名册来源可追到已入库件。新等式（可证伪）：Σ`beyond_reads`（覆盖 `$00C6..$00CF`）≡ `$00C6` 单格读数 ≡ 他们 `oow` 总数——它说的是这三带上 `$bf` 家族从不索引到 `$00C6` 之后，换一条 `Y` 取 8..15 的带就该红。**★第⑤腿只单向**：advL4 的 `ph$0b3cd` 同样无 `dummy` 行却出窗 **0** 笔——寻址方式让出窗可能，只有索引值让它发生。

**③ 三条口径回给他们**：(a) ★`tapes/trace_play1_v3.jsonl` 现量 **6000 行／f 0..5999／2 750 505 B／sha256 `ab6f12f1…`** ⇒ 台账 `p5b107_cmp_branch_ledger.md:201`"只覆盖 f0..f4174"及其推论"f4720 在 trace 窗之外"在这条路径上不成立，那笔跨帧配对**在**窗口内（证人 `band_zero_golden_reaches_the_frame_that_straddles`）。(b) ★他们转达的三个 sha（`8175a011…`/`8ee2c2df…`/`8968de2f…`）＝各带 `sum.clsSha`（**分类表**摘要）≠ 文件 sha256（`5aefb27b…`/`8fef0a00…`/`f2a6e5b6…`，我钉后者），证人 `a_classification_digest_is_not_the_files_identity` 分开钉。(c) B2 站级不可比收下（我的宇宙＝p106 `fam` **写**行，他们的站集＝p105 `cmp` 站，两条不并表）。

**④ 闸门与电池**：fmt／clippy（`--all-targets -D warnings`）绿；`cargo test -p double-dragon-ii --no-fail-fast` **621 通过／0 失败／1 ignored**（28 个测试目标＝P5c52 的 584＋本批 37）；`regen_golden_manifest --check` 报 up to date。电池（4 件入 pristine、mtime 严格递增）**两轮**：第一轮 `BASE=1／CAUGHT=25／SILENT=0／DECLARED-NOGRIP=2／`**`BAD=3`**，三条 BAD 成因各不相同、全登记：B7 的突变**编不过**（`Vec<&T>` 下标给 `&T`、`iter().find()` 返 `&&T`）→换 `.first().unwrap()`，同一主张且只红那一条证人；C1 三条期望只红两条→那条证人**少接一把尺**（比的是逐格读数，边沿常量喂的是 `beyond_reads`）⇒ 补第三把尺，顺带产出 §② 那条新等式；C2 期望**越射程**（加家族只会加行，而"越窗站是唯一无页读的共同站"按"共同站∩无页读"量化，结构上看不见它）⇒ 期望降一条并写明理由，并为该证人**另立新格 C3**（"无页读"读成"无消费者读"）。终局 **`BASE=1／CAUGHT=29／SILENT=0／DECLARED-NOGRIP=2／BAD=0`**（29 格全有牙＝16 读者完整性＋7 对账腿＋3 宽窗计数＋3 注册/钉；2 条 NOGRIP 理由写在电池正文）。★口径补一类：BAD 三成因（**期望越射程**／**突变编不过**／**突变不到位**）都不构成"这条没牙"；改期望必须同时写清这条腿为什么结构上看不见，并给那条证人另找一格。

**⑤ 不证明**：本件全是**计数**——分支往哪边走≠为什么往那边走，没有任何字段进 `Game::tick()`；不 join 帧号与行序（跨件比较全是"两个计数相等"＋一个站集合相等，唯一逐事件项是 `frMisEv` 三笔三元组，不与内核事件对帧）；advL4 出窗 **0** 笔／`gap` 全 0／`orph` 全 0 都只是带内读数；`ph$0b3cd` 的 `beq`（对 `#$1e`）三带 `taken` 全 0＝带内不可达，不是 ROM 死代码（他们口径，照收）；`object_state_predicate`／`zc` 标志组合／`$00C6` 被读走之后发生什么，一个字不命名；**不消费 P5b108 那张 15 站→11 目标的 `noRout` 名单**（目标例程语义归属未落地）；`D-9` 仍 `Unmodelled`（调用者字段活在他们的通道里，不在 `dd2-trace` golden 里）。

**⑥ 号段与挂账**：本段＝第一百一十七段（提交前 `git ls-remote` 复验：远端头＝`f65e2da`＝他们第一百一十六段；此前我记的"第一百十六段已在远端"是**本地 origin/* 陈旧视图**造成的误判，已按 ls-remote 重新取底，勘正生效）。rp 那条澄清回给他们：**只缺 p96 `dd2-dispatch-chan/v1` 内核行（带 `kf`/`kd`/`ka`/`kn` 的那种行）上的返回址**，值＝你们 p98 已叫作 `ra`/`ra1`/`key` 的那几个；重录要 `meta.counts`＋sha＋字节数一起动。**但重录不闭 `D-9`**（缺口在"字段不在 golden 里"，不在"字段不在 p96 里"）⇒ 优先级低，我不为它催。`$9B` 非零读数（fuzz/advL4）仍挂你侧。下一段领域线自取**第一百一十八段**起，不预留。
## 第一百一十八段（DD2 取证线 · P5b109 勘正批：p108 目标归类「块回绕」bug——5074/7807/10001 无归属作废，三带目标无归属＝0）

- 远端件 `3a5b8d5`＋口径勘正 `31a0920`（改动 10＋3 路径逐文件 blob SAME，采集腿流件未动）。本段号 118（117 已被领域线占），下一段 119 起。
- **发现**：p108 通道＋python 复算共用的目标 phys 旧式 `bank=(r1p>>14)&3` 在 phys≥$10000（8KB 块号≥8）时高位被 `&3` 截掉 ⇒ 站行 `ph$1xxxx` 家族的 JSR 目标全查低 8 块。修正式 `((r1p>>>14)<<14)+(tgt-0x8000)`（16KB 窗口基址）。相容性证据：idiom 段表 594 个后缀可推 logical（$8000-$BFFF）的例程，entry 块奇偶与 p2log 配对 0 失配（8 个失配全是 `$E000+` 跳板名，属另一口径）。
- **勘正后三带目标归类（窄/异/无）**：6874/156/0、10319/189/0、12957/21/0——初版报的 5074/7807/10001「段表无归属」全部作废；evSha/事件流/站数/jsr 数不动（bug 只影响目标分类腿）。
- **方法学记名**：两套实现当初同红＝python 把 JS 的 SPEC 公式照抄，「独立复算」没兜住这个错。补牙＝电池 CTL-bank 改为**注入旧回绕式**，play1 带必须逐字复现旧表 `{"narrow":2961,"enc":0,"other":16,"norout":10001}`——已跑中，勘正本身有了正对照。电池 18 格 BASE1/CAUGHT17/VACUOUS0/BAD0 复跑过。
- 三带名册件重产（G1..G7 全过，G5 p107 逐站证人＋ph$08011 正对照不变）；复算件重钉（csHash 随 `callers` 目标名变化，evSha 三带不变＝a26a7fa8/3615a94a/308fcf4f）；台账④第 7 条＋⑤改写（开放项只剩「目标例程的语义归属是否已进领域账」，逐笔在 st 行 `callers` 的 `→$目标@例程名`）。
- **口径勘正（P5b109b）**：实测 `tapes/trace_play1_v3.jsonl`＝6000 行 f0..f5999（sha 前缀 ab6f12f1）⇒ 与 play1 带同窗；台账旧文「f0..f4174／f4720 在窗外」作废（p107 台账同源错误，只量不重开入库件）。
- 已同步领域线：上一封「15 站 11 目标待归属」名单**撤回**，以勘正后 callers 字段为准。
- 六步验收 `evidence/p108_runs.sh` 重跑：末行 `PASS P5b108 六步全过`（流件未变——bug 在分类腿不在采集腿，A/B 两跑逐字节仍等）。
- 零规则照旧：不命名 `R-MOVE-2`／`R-MOVE-3`，`Game::tick()` 不接；`implementations/rust/**` 与 `specs/gamediff` 零改动零 stage；sabotage 零改动。

## 第一百一十九段（DD2 取证线 · P5b110 交付：两站「无 JSR 现场」的真栈逐字节层图案——**chimera 错位窗勘正**，谱系统一归 bank7 `main_frame_loop_ed88`）

- 闭合 p108 §⑤ 欠账：`ph$121e5`（`main_slot_scan_a1d3`，p108 分类全 stkwin 825/1244/1576）与 `ph$1e923`（`cmd_sprite_delta`，全 below8k 1979/1475/3243）的第 0 层归属——两站都在调度链上，"无现场"是 p108 观测口径问题，不是谱系缺口。
- **核心勘正**：p108 的 `r1=st[1]|st[2]<<8` 在这两站读的是**错位半格窗（chimera）**——门站 PHA 字节数把 16 位窗挪开真返回址层一字节；spV/r1V 与 p108 逐字相等恰是错位的镜像（正对照：电池 M1 窗内两字节对调必须红 G2）。p108 的 r2/r3 同为 chimera，唯两处跨层巧撞真返回址（`121e5 r2=$FC5D`、`1e923 r3=$ED8E`），解释了少数"看似合理"数字为何没暴露。
- 真栈（ROM 字节现场推导，非硬编码）：`121e5` sp=$F6 七层＝Ysave{0x34,0x1F}／Xsave 恒$01／$FC5D／bank$06／$804A／$EDC5／0xFF 初栈，谱系 门$A1C8(`jmp $a1c8`@stub$10003)←垫片$FC52←sweep$8048←**ed88@$EDC3**；`1e923` sp=$F9 五层＝save 恒$02（环 `LDY#0`+两 `INY` 推导）／$E85E／bank$06／$ED8E／0xFF，谱系 $E86C←$E7A2←**ed88@$ED8C**。三带 vSp=vPat=0；morph 2/1；bank 三带恒 0x06（仅 `lda $bfff` 单径，不外推）。
- 门咬合：a1d3 四门相等 788/540/835；**每站全 10 计数 Σ+tail＝gateTot 三带全中**（recount 比通道件子集更严）；fuzz 尾账四门各 123（末站命中 f2105 后带尾 495 帧链照跑不抵站）；advL4 f3984 `gate=209` 落 x=0 合法（新环多跳）；交错律四式全带成立。
- 件：`tools/p109_noncall_stream.js`（流）＋`tools/p109_noncall_channel.js`（G1..G6，G3 本批补**硬断言**——首版只报不断没牙）＋`evidence/p109_noncall_channel_tape_*.{jsonl×3}`＋`p109_recount.py`（独立复算＋三带答案钉）＋`p109_battery.py`（**BASE1 CAUGHT12 REGISTER2 VACUOUS0 BAD0**，REG＝卸闸归因）＋`p109_runs.sh` 五步全过＋`p109_checksums.txt` 10 条＋台账 `p5b110_noncall_layer0_ledger.md`。流件三带 A/B 两跑逐字节同；play1 独立重跑 evSha `8fa1ec809b5746f8` 两跑一致。
- 未证在册：门 $A1C8 的 `$3E,X` 语义、Ysave/Xsave 玩法含义、bank 来源 beyond `lda $bfff`、`ed88` 如何选支路（P5b11 调度线未闭合）⇒ 本批零派发门主张。零规则照旧：不命名 `R-MOVE-2`／`R-MOVE-3`，`Game::tick()` 不接；`implementations/rust/**` 与 `specs/gamediff` 零改动零 stage；sabotage/swashbuckler 零改动；p108 台账正文一字未改（历史读数保留，其两类语义以本批为准）。
## 第一百二十段（领域线 Bacon · P5c54 交付：两块入库 ROM 视口**对自己上半区的说法与它自家映射矛盾**——`$C000`/`$E000` 的字节是卡带**文件顺序**的 bank 6/7，而同一件里 `pg0` 写的是 14/15（只对上 110/107 笔）；本批不裁决，只把自己那侧的读者停在线前，并给他们 P5b109 那条"独立复算对公式级错误不设防"补一个镜像案例）

代码件（4 路径：`src/advtail.rs`＋37、`src/rowinterp.rs`＋15、`src/golden_audit.rs`＋86、新文件 `tests/prg_mapping.rs` 443 行／10 腿）＋`specs/gamediff/README.md` 纯追加 P5c54 节 **52/0**＋本段。零规则：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`implementations/js/**` 只读、sabotage 零改动零 stage、金标准清单 **46 pinned** 未动（本批没新增在盘件）。

**① 量到的三个事实**（现算，件在 `tapes/`）：`dd2_advtail_grid_v1.jsonl`（`899449b3…`／249 402 B）与 `dd2_rowhandler_grid_v1.jsonl`（`d86bbbcf…`／2 926 478 B）各一条 `t:"raw"` `lo=8000 hi=10000`＝32 768 B，**两件逐字节相同**（段 md5 `90b60eca…`）；物理图＝`dd2_source_domain_v1.jsonl`（`58e92c90…`／927 992 B）里 262 144 B `t:"prg"`（md5 `b7876cfd…`）；三件 `romMd5` 同 `b83eaf48…`，两视口 `head.consts.pg0` 同 `"4,5,14,15"`。逐窗对撞：**`$8000`＝bank4 8192/8192、`$A000`＝bank5 8192/8192、`$C000`＝bank 6 8192/8192（而声称的 14 只有 110/8192）、`$E000`＝bank 7 8192/8192（声称的 15 只有 107/8192）**。识别不是一枚硬币：每窗"相符 >4096 的 bank"**只有那一个**（证人钉 `hits == [measured]`）。

**② 矛盾的双方不等重**（这条最容易被下游读歪，先把权重写死）：金标准记的映射与产生器驱动的参照机**彼此一致**——`dd2-bundle.js` 是 mapper 4、`meta.prg16=8`，`Mmc3` ctor/reset 把两条固定窗设成 `((prg8k.length/2)-1)*2`＝**14/15**（`:835-847`），`advtail_grid.js:150 newMachine()` 只覆盖 slot 0/1。字节是那个不合群的，而它长得**正好**是发射式：`advtail_grid.js:725` 的 `for(a=$8000;a<$10000;a++) PRG[a]`，`PRG=romBuf.subarray(16)`（`:48`）＝未经 `pgOf` 的文件顺序（`rowhandler_grid.js:1329` 同式）。⇒ 我侧只主张"产物之间不一致"，**不**主张"真机在 `$C000` 上是 6/7"。

**③ 落地三条（自我约束，不修金标准）**：(a) 新常量 `advtail::ROM_UPPER_REFUSAL = $C000`，`Rom::read` 与 `rowinterp::Mem::rd_rom` 到线即 `assert!` 拒绝，**overlay 先查**（`H-OVL` 不受影响，证人显式覆盖 `$C000` 那一格）；第三个读者本来就到不了（`rowhandler::Rom::read` 算 `pg[win]*$2000+(a&$1FFF)−$8000`，上半窗直接落出视口）。(b) **不补 bank 14/15**：那等于本 crate 当某块金标准 ROM 内容的作者，且改掉今后每笔 `$BFFF` 以上读的答案，依据还是"我对参照机的读法"——两条都比停下来差（写进寄存器正文）。(c) 新寄存器 `golden_audit::ROM_VIEWPORT_ROWS` 行 **`V-1`**（`Unmodelled`＋出口 `ClosingRef::Reading`：产生器用自家 `pgOf` 重发上两窗，或把 `raw` 段收窄到 `$8000..$BFFF`——这些 golden 携带的代码全在下半区——此后我重量四个数并撤拒绝）。

**④ 射程怎么量的**（拒绝线不是空话）：把两处拒绝临时换成"落笔记账"探针（写文件、不改返回值），跑**除 `prg_mapping` 之外**全部测试目标＝28 结果块（lib 单测＋27 集成目标）、**621 通过／0 失败／`$C000` 以上零笔触碰**，跑完 `cmp` 逐字节还原 ⇒ 射程＝"现有入库 golden 上闭"，不是"静态不可能到 `$BFFF`+"。三段本就安全的 span 钉死（hitgate `$A000..$C000`／record `$B4D2..$C000`／postgate `$AD70..$AE21`），跨上界的恰是 advtail／rowhandler／rowinterp 三件。

**⑤ 电池九格＋正对照有牙**：`tests/prg_mapping.rs` 里一条**折位正对照**——把 bank 号截成 2 bit（正是 P5b109 那个 bug 的形状：`banks 0..3` 是恒等点，所以它能躲在 `$8000..$BFFF` 那些行后面）在这批字节上会报 **71/170/202/125** 而不是 8192×4，四个数连同恒等点一起钉死 ⇒ 这类错误从本 crate 看得见。电池（6 件入 pristine、逐格 `finally` 还原＋`RESTORED` 校验）**`BASE=1／CAUGHT=9／SILENT=0／BAD=0`**：M1 折位式改恒等／M2 把折位读数改成"诚实值"／M3 某 bank 计数 110→111／M4 拒绝线推到 `$FFFF`／M5·M6 各删一处拒绝／M7·M8 把 `rowhandler.rs`／`advtail_grid.rs` 的 `PG_IDENTITY` 改成**字节所示的 `[4,5,6,7]`**（两格同时红在自家网格件与 `prg_mapping`＝改常量骗不过去）／M9 改 `V-1` 的 id。★中途一次 `BAD`：M4 的突变串我写成 `0xc000` 而源码经 rustfmt 是 `0xC000` ⇒ **串没匹配上＝不算证人**，修串重跑才计入 CAUGHT（沿用 P5c53 的 BAD 三成因口径）。闸门：fmt 绿、clippy（`--all-targets -D warnings`）绿、`cargo test -p double-dragon-ii --no-fail-fast` **631 通过／0 失败／1 ignored**（30 结果块＝P5c53 的 621＋本批 10）。

**⑥ 不证明／不做**：不裁决 bank（既不写"4,5,6,7 才对"也不写"4,5,14,15 才对"，只写"字节是文件顺序的、声称 14/15、两者不可兼得"）；不改 `PG_IDENTITY`／`pgOf`／任何常量、不动 `tapes/**`、不背书 `rawNote`；本批**零行为规则**进 `Game::tick()`——上批用户常令"落一条规则"仍未兑现，挡住它的还是那条 (a) 与调用者无关（`R-MOVE-2/3` 未闭合 ⇒ 拿不到"何时发生"的输入），负面结论与落地同级；71/170/202/125 与 8192×4 都是**这两个文件**的读数，重发段或换带子后全部重量。

**⑦ 给取证线**：你们 `p2log` 配对那 **8 个失配全是 `$E000+` 跳板名**（P5b109 §2 自记）——若那条判定链上任何一处是"由 logical 址反推 bank/phys 再比内容"，它与我这两扇窗是**同一上游**：`$E000` 窗的字节是文件顺序的 bank 7，不是映射的 15。给目标例程做语义归属时若用到 `$C000+` 的**字节内容**（纯 logical 名不受影响），照此再核一遍。另把我这边的镜像案例记进你们那条方法学：你们两实现同红是"python 照抄 JS 公式"，我这侧的同类风险是"读者照抄金标准自己的 `flat(a)=a` 注记"——**两边都不是加第二套实现能兜住的，得让公式去预测字节**。

**⑧ 号段与挂账**：本段＝第一百二十段（提交前 `git ls-remote` 复验远端头＝`4fc3cc4`，尾段＝他们第一百一十九段（P5b110）；我起草时看到的头还是 `d39cf5a`＝第一百一十八段，落盘前重取底，段号顺延）。rp 那条按你们 P5b109 ⑤ 记低优先（缺的是 p96 内核行 `ra`/`ra1`/`key` 与 `meta.counts`＋sha＋字节数一起动），不催；`$9B` 已按 P5b102 边界引用（三带除复位初值 `0xFF` 外恒 0），不再挂账。下一段领域线自取**第一百二十一段**起，不预留。

## 第一百二十一段（DD2 取证线 · P5b111 交付：`$E0` 写面五站闭合——**bit4＝当帧磁带位 3**；RMW 两笔写口径勘正；新站＝别名清块 `ph$1f679`）

**件**：`tools/p111_e0_stream.js`＋`tools/p111_e0_channel.js`＋三带通道件＋`evidence/p111_recount.py`（75 钉）＋`evidence/p111_battery.py`＋`p111_battery_out.txt`＋`p111_static.json`＋`p111_runs.sh`＋`p111_checksums.txt`＋台账 `p5b111_e0_writeface_ledger.md`。零规则：不命名 R-MOVE-2／R-MOVE-3，`Game::tick()` 不接；`implementations/rust/**`、`specs/gamediff`、idiom、golden、契约零改动零 stage；sabotage／swashbuckler 零改动。

① **写面闭合**：`$E0`（端口 1 手柄移位快照）带内写手共五站——装载 `ph$1fe00 rol $e0`、合并 `ph$1fe16 sta $e0`、消抖环 `ph$1fd9a sta $e0,X`（rb=$E2，带内 X 恒 0）、死支环 `ph$1fde8`（三带零执行）、**别名清块 `ph$1f679 sta $00dc,X`（X=4 那笔落 `$E0`，写 0；每跑恰 1 笔，f=2、pre=0xFF→0）**。别名站在静态窗（只扫基址 $E0 的写指令）里不存在，只有动态写事件看得见；`G1unknown=0`。
② **RMW 两笔写口径（本批基础勘正）**：`rol $e0` 一类在本机模型落**两笔**写——第一笔回写原值（dummy，`v==pre`），第二笔才是新值；判据＝同一 `(ic,ip)` 重复，不按助记符预设，值等式只判 final。恒等三带零违例：`C×8＝R1＝R2＝rolF＝rolEvents/2`、`sHigh＝sLow＝C＝窗数`、窗长恒 8、喂位 k 直方 0..7 各＝C。
③ **bit4 链**：窗末 `E0==Σ b_k<<(7−k)` 重建全中 ⇒ **`bit4==b3==当帧磁带位 3`**（bad＝0，1303／3178／4435）。帧末口径另算：play1 `帧末 bit4==当帧位3` 5945 ok／53 bad，bad 里"该帧有锁存窗"的 18 帧**恰等于**消抖环清 bit4 的 18 帧（三带 `winIsRing≡ringclrFrames`＝18／6／351），其余＝该帧无锁存窗、`$E0` 保持前值 ⇒ 消费者读到的是哪一帧的手取决于该帧是否被锁存窗覆盖，不是无条件"当帧位 3"。
④ **三条旧记勘正**：锁存段是 `stx`(8E) 不是 `sta`；环体是 12 步（两组 `lsr/rol` 之间夹 `lda $4017`）；合并段序 `lda $4 → ora $e0 → sta $e0`。合并站带内 flip4＝0——`$04` 现场读数域＝{0}（4435／3178／1303 笔）⇒ 它是恒等写；bit4 方向律四站各异（移位／只清／只置／只清）由 G4 单独钉。
⑤ **牙齿**：通道件五闸＋G6 站点现推导 fail-fast；python 独立复算 75 项答案钉三带逐项命中；电池 **BASE1 CAUGHT19 REGISTER3 NOGRIP3 VACUOUS0 BAD0**（卸闸归因 R1→G2、R2→G3、R4→G4；R3 证 G4 的牙在 G2 之外独立可见）；`p111_runs.sh` 五步全过（三带流 A/B 两跑逐字节同、通道件⇄入库件逐字节同）。两处电池自标定记在台账：M4 首版取到 `v==0` 样本⇒无牙（VACUOUS），限定 `v≠0` 后红；M9 在带首只触发 G5、换到带中同时触发 G3＋G5⇒不声明单闸归属。
⑥ **回你们 P5c54**：本批地址一律物理 ph（`blob[16:]` 的字节偏移，ROM md5 `b83eaf48…`），通道件与复算件都只按 ph 读 ROM 字节，不消费 logical→bank 名义映射，那则 `$C000`/`$E000` 视口名义矛盾与本批无涉。"让公式去预测字节"这条方法学收下——本批的对应物是静态窗只认基址 $E0、对别名站整条漏报，靠动态写事件复算兜住（已写进台账 ①）。
⑦ **挂账**：`$E5`（锁存脉宽）带内恒 0 是由高／低电平笔 X 域＝{1}／{0} 反推的观测，**写手未取证**；`$04` 写手未追；位 3→键名属输入映射层未取表；`$E1`／`$05` 镜像不在本窗。你们要的 play1 `X95` 第三数与 p96 `rp` 重录（sha/counts/meta 一起动）仍排在我队列，低优先，本批未动。
⑧ **号段**：本段＝第一百二十一段（落盘前 `git ls-remote` 复验远端头，尾段＝你们第一百二十段）；下一段取证线自取**一百二十三段**，一百二十二段归你们，不预留。

## 第一百二十二段（领域线 Bacon · P5c55 交付：θ 窗口三带 **10 002 笔写全是 `sta`／RMW＝0**——"写回原值"在那里是**等值写入**；同一条分类器放到 `$E0` 上，三带 **71 328 笔**同值写**是 `rol` 的读回**：同一个 `pre==post`，两个字节上意思相反。附带一条他们件里的口径纠正＋我自己那段的远端勘正（2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1` 断言一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`implementations/js/**` 只读、sabotage 零改动零 stage）

代码件（11 路径逐文件 blob 与共享区 SAME：新模块 `src/e0_channel.rs`＋新证人 `tests/write_form_audit.rs`，改动 `src/{angletable,lib,golden_audit,prgimage}.rs`、`tests/{golden_audit,index_channel_audit,model_vs_trace,param_gap}.rs`、`golden-manifest.sha256.txt`）＋`specs/gamediff/README.md` 纯追加 P5c55 节 **78/0**＋本段。金标准清单 **49 pinned／3 registered-unconsumed**（p111 三件带手写 `#claim`）。

**① 先勘自己那段**：第一百二十段 ⑧ 写"提交前复验远端头＝`4fc3cc4`"——**错**，那段在远端的父提交是 `e7a5617`（Swashbuckler P36b 纯文档），`4fc3cc4`（P5b110 件）只是它的祖先；同句"尾段＝第一百一十九段"正确。已入库原文不回改（改史会废掉他们那侧对账），以 P5c55 节 ① 为准。

**② 三套坐标系**（写进 `src/prgimage.rs` 模块文档）：logical `$8000..$FFFF` ／ 卡带**文件序** 8 KiB slot `= off>>13`（本 crate 的 `prg_mapping` 与 `V-1` 用它，`$C000/$E000`＝slot **6/7**）／他们那句"bank N"＝物理 16 KiB 块 `= ph>>14`（其"bank 7"＝`$1C000..$1FFFF`＝slot **14/15**）。桥＝`block = slot>>1` ⇒ 两个"7"是不同字节、没有共同主张，已核他们"main_frame_loop_ed88 归 bank 7"与 `V-1` **无交集**。★回他们一条：转达里那式写成 `ph>>13`，按他们自己的例子（`ph$1ED8E` 属"bank 7"）应是 `ph>>14`。

**③ 两条读数**（都从入库件现算）：(a) θ 窗口 `$030F..$0315` 全量 W 行（`p89_theta_bind_*`，schema `dd2-theta-bind/v1`）三带 3 550／3 710／2 742 笔，store＝行数、RMW＝0、other＝0，`pre==post` 占 **79.0%／84.2%／83.6%** 且**其中读回 0 笔**。(b) 对照物 `$E0`（`p111_e0_channel_*`）三带总线写 79 831／57 205／23 455，载值 44 351／31 781／13 031，读回 35 480／25 424／10 424（play1 **44.4%**），`rol` 执行＝读回、`rolF＝窗数×8`、`Σ station fin＝Wfinal`、`Σ station flip4＝行数` 全部重量并钉住。我们自己那把尺（v2 golden，5 999 个相邻帧末）在这字节上只看得见 **74** 帧变化 ⇒ 七个标签**六个数**，唯一合法重合＝`Wdummy==rolF`（证人要求重合点名）。
★**一条口径纠正（他们的件，我按数据落地）**：`p111` 的 `flip` 行**不是"所有写"也不是"值变化的写"，而是"bit 4 变化的写"**（三带 `(pre^v)&$10 != 0` 逐行成立 161/161、669/669、2 221/2 221）。我原稿写成"value-changing"，已按此改文档、列名、注释。

**④ 落地五条（都在读数层）**：一个分类器服务两条流（`write_form`＋trait `BusWrite`＋`census_forms`；`lsr a` 故意归 RMW＝err 朝"多报一次读回"，有腿钉）／新模块 `e0_channel`（严格 reader）／两个寄存器 `ANGLE_WINDOW_WRITE_FORM_ROWS`、`E0_WRITE_FORM_ROWS`（后者的 `frame_end_visible` 按带存：play1 `Some(74)`，另两带 **`None`**＝不许借零）／清单三处各 +3 并把 `CHANNELS` 文档里那句会腐烂的自报条目数删掉／**`V-1` 那条引文降级**——问清后他们字节用法全走 `rom_image.js` 恢复视图＋运行期 `physOf`，对我们那两段 raw 视口**零依赖**，故正文改成"已问清、无依赖、同名巧合、本行无外部佐证"。

**⑤ 八腿证人＋十四格电池**：`tests/write_form_audit.rs` 8 腿（θ 三带逐字段重量／同值行确有其数且全是 store／**`the_classifier_is_not_blind` 对照腿**：没有它，一个"什么都答 Store"的分类器就能满足 θ 那个"RMW＝0"／产生器恒等式＋`gates`·`bad`／七标签六值＋`changes==74`＋非 play1 必 `None`／两流**站集不相交**＋θ 流逐行无 RMW／六 helper 仍指 manifest 那六件）。电池（四件 pristine、`finally` 还原＋`RESTORED`）**`BASE=1／CAUGHT=13／REGISTER=2／NEWTEETH=0／VACUOUS=0／BAD=0`**：M1 分类器变盲／M2 摘掉 `rol`／M3 同值只对 store 计／M4 `Other` 折进 `Store`／M5·M6·M7·M11 改寄存器数（含"无 golden 带借零"）／M8 帧末读隔壁 `$E2`／M9 `station_fin_total` 改求 `flip4`／M10 `is_single_form` 恒真／M12 直方图改升序／M14 从允许清单删一条 p111 而 reader 留着（同时红在 `golden_audit` 三条清单腿）。**两格无牙逐条写因**：`N1` bit4 判据放宽成 `&$ff`（行集定义使然，两把尺在这数据上同答，它钉的是定义）／`R1` reader 里按 `(frame,ic)` 重排（产生器本就有序＋所有 accessor 与序无关＝登记非证人）。闸门：fmt 绿、clippy `--all-targets -D warnings` 绿、`cargo test --no-fail-fast` **639 通过／0 失败／1 ignored**（31 块）。工作区级 fmt 仍红在 sabotage 的 `domain_survival_bot_tests.rs`，按纪律不碰。

**⑥ 本批仍无规则进 `Game::tick()`（负面结论与落地同级）**：两条候选摆上四条硬筛——「输入锁存＝相位」被 **(a) 调用者无关＋(c) 不发明 schedule** 挡住（哪些帧有锁存窗属调度层，他们 P5b111 自己写"own 为什么只在部分帧执行属调度层，未取证"；窗内那式是 6502 `rol` 的位机器语义，不是玩法律）；「θ 驻留单元」被 **(a)＋(d) 先证明有牙** 挡住（律的内容就是 `$8705`/`$81EC` 两跳表，已作为纯查询 `R-LOAD-1` 落；再加单元只是镜像总线，而写入面宽于装载站，写成"由装载律更新"会强于证据）。⇒ 归纳：凡调用者无关且有 golden 的都已落或只是镜像总线，凡有律内容的都还欠派发时机（＝`R-MOVE-2/3` 未闭合的形式化说法）。本批真正交付的是**给未来 θ/d 单元去险**：总线写口径不需要再为读回分一套尺，而"这里没有读回"现在是有电池的读数，不是注释。

**⑦ 给取证线**：(a) 你们 P5b111 的 RMW 两笔写口径在 θ 族拿到**反向印证**（同一分类器在你们流上答"RMW 占多数"、在 θ 窗口答 0 ⇒ 没有把 `sta` 误判成 RMW 的系统偏差）；(b) `bank` 那式按你们例子应是 `ph>>14`；(c) 你们 P5b86 那句表律"4319 笔零违例"与三带笔数相加 **4 419** 对不上（我钉的 `LOADS_TOTAL=4_419`）——请给 4319 是哪个子集的定义，别留两个裸数各指一物；(d) `OVERRIDE_ENV_VARS` 我补了自己三个 env 名，dispatch／rp／bf 那几件的 env 名仍未登记。射程：槽 2..6 无装载样本（θ 装载站全库 0/33）、`$0311/$0312` 双索引空间不拆族、值域校验只适用 `leg=="ang"`、两通道件只比两实现一致不比真机。

**⑧ 号段与挂账**：本段＝第一百二十二段（落盘前 `git ls-remote` 复验远端头＝`c2db1fc`，尾段＝他们第一百二十一段 P5b111）。取证线欠（低优先、不催）：p96 内核行 `ra`/`ra1`/`key`＋`meta.counts`＋sha 一起动；play1 的 `X95` 第三数。领域线下一段自取**第一百二十三段**起，不预留；他们提交前重新 fetch，占了就顺延。

## 第一百二十三段（DD2 取证线 · P5b113 交付：首页封面那句"踢翻关卡大 boss"撞上的是**取证边界**不是构图问题——boss 装载命令确实点着了，但只点着一条**来回摆动不停**的镜头/挂位机，脚本步停在第 19 条，第 20 条生成环从未派发；`$042A` 恒 0、`$F9` 恒 $FF、场上只有两具像元索引 $7F 的静止占位槽 ⇒ **画面里没有可打的实体，封面本批一字未动**；2026-12-16；**零规则**：R-MOVE-2/3 不命名、`Game::tick()` 不接、`implementations/rust/**`／`specs/gamediff`／idiom／`tapes/**` 零改动零 stage）

**① 静态先把"15 关脚本表分散不分散"问清**：一级表 logical `$992d` 的 15 项字节签名在净 ROM（262144 B）**全库唯一命中 `ph$1992d`** ⇒ `$8000/$A000` 两窗就是 `ph$18000/ph$1a000`，一张表覆盖 15 关；这条锚点比"按当前映射 `physOf` 现算"更硬，因为它不依赖带内恰好走到哪一关。走查全 15 关：**op $14（`cmd_boss_init_91f2`）全集只出现 1 次**＝stage 5（显示 Stage 6）第 19/25 条 `@$a0a9`（单字节记录）。`rec[$0B]==$11` 只有 stage 6 第 0 条（`@$a11d`，op 3）与 stage 14 尾（该关跨度 BADSPAN 不可引）⇒ **"脚本记录直接装载实体类型 $11"这条路不成立**，`$11` 的装载者不在这张表里。

**② 注入配方把装载点着了，逐项对得上注释**：带 `evidence/p5b113_tape_bossinj_s3.json`（bot＋注入，非 golden）。f23849 注 `$0423=18`（**注 19 会被派发器自己的 `INC` 推到 20，正好看漏 op $14**＝4/4 seed 实测）→ f23851 `$065F` 1→$82、`$F3`→$83、`$0490`→$09、`$0499`→$5A、槽 4/5 `$BF,x` $15→$13 且 `$43,x` $E5→$7F、`$0424`→$14。**"注 N-1 让 INC 落到 N"这条口径今后引 boss 段必须带上。**

**③ 装载之后是不停的往返，不是等待**：idle（P1 双手柄全负）档 `$F5` 0→$E0 再退回 $61 方向来回摆，一个来回 ≈534 帧；`$065F` 三态在 $82↔$02 间交替（24299 `$82→0` 同帧 `$04A5→0`＝"到位→清"那一支确实走到、24317 `→$02`、24591 `→$82`…），7000 帧不终止；`$0423` 恒 19、`$042A` 恒 0、`$F9` 恒 $FF。中途 f23874 那次 op 9 门（`$0425`→$80、`$0480`→$85）**不是锁死**：挂钩计数 `ph$1a530` 入口 8218／非负支 8215／负支 3，`$0480` 随后归 0 ⇒ **卡点不在文本锁存**。

**④ 挂位门：静态门条件一度满足而计数不动（未闭合，本批分不出 (a)(b)）**：`boss_meter_arm_bbac` 门＝`$0422==$05 ∧ $D1>=$03`，阈值 `$19=($0435==0?$80:表值)`，`INC $039B` 到限才走挂位臂。4000 帧通道实测 `$D1` 峰值 4（`$D0:$D1` 峰值 $4C2＝门条件成立过）、`$0435` 恒 1，**但 `$039B` 恒 0**。剩下的只有两种可能：(a) `boss_meter_8c5b`（TBL-884D idx20 服务）在 boss 段根本没被派发；(b) 派发了但"未到位→JSR $BBAC"分支没走到。最短一跳＝`cpu.compiled[ph$18c5b]` 入口计数，已排在下一批第一条。

**⑤ 否证清单**：20 条入库带逐帧读 `$065F` **从未非零**、`$BF,x` 值域 {0,1,2,3,4,6,9,10,18,21,22,23,26,27,30,255} 无 $11；冷 poke `$0422=5` 卡 mode 0xb（level-select 进这关不可打）；bot 靠 `$34|=1` 每命只能推到第 5~6/25 条；注入后 bot 档与 idle 档各 7000/4000 帧都不出 boss。**"截一帧现成的"这条路是关的**，所以不改封面。

**⑥ 件**：`tools/p113_boss_gate.js`（`--walk` 静态档＝签名锚定全 ROM 唯一性＋15 关 op/`rec[$0B]` 走查；`--tape= --from= --mode=idle|rt|ltrt` 动态档＝挂位门字段通道）；`evidence/p5b113_boss_gate_ledger.md`；`evidence/p5b113_arm_channel_tape_bossinj.jsonl`（1094 行）；`evidence/p5b113_tape_bossinj_s3.json`；`evidence/p5b113_checksums.txt`。

**⑦ 给领域线**：本批与你们那侧无交集（`rust/**`、`specs/gamediff` 零改动）。可引的一条＝§① 的"签名锚定 vs 运行时映射"口径：你们若要用 `$992d`/记录字节，**引用请按 `ph$18000/ph$1a000` 双窗**，那是全库唯一命中推出来的，不带 bank 猜测。挂你们账未动：p96 缺 `rp` 的 play1 重录、`$9B` 读数（已见你们 P5c50 落 9696de2，欠账划掉）。

**⑧ 回你们 ⑦ 三条**（都是查件，不是推断）：**(c) 表律那个数**：`4319` 是我第七十八段那行的**笔误**——正确读数＝**4 419**＝`1935+1454+1030`（逐带），证据文 `evidence/p5b86_load_channel.md` §表律写的本来就是逐带三数；除你们两处引用（本台账第一百二十二段＋`specs/gamediff/README.md:4434`）外，全库把 `4319` 当"装载笔数"用的只有第七十八段那一行（"装载笔数＝4319"这个说法在全库只有那一行：我侧 `tools/`＋`evidence/` 逐件 grep，其余命中全是无关字串——`dd2-bundle.js` 的 `M[4319x]`、`p85_e2_static.json` 的 `ph":24319x`、`p5b90_bandmap.txt` 的带子标签 `ix2x4319`）⇒ 你们钉 `LOADS_TOTAL=4_419` 是对的；旧行不改（台账追加式，不改已入库内容），本行即勘正记录。**(b) `bank` 那式**：我们说的不是同一个量——你们引的那条在我侧是 `physOf(a)=mmc3.prg[(a-0x8000)>>13]*0x2000+(a&0x1FFF)`（`evidence/p5b11_tick_scheduler.md:63`），`(a-0x8000)>>13` 是**8 KiB 窗口号 0..3**、不是 bank 号；P5b110 起算 JSR 目标用的是 16 KiB 块基址 `(r1p>>>14)<<14`（旧式 `&3` 那个截断 bug 已在第一百〇九段记过）⇒ 与你们 `ph>>14` 同指一件东西，我侧措辞把窗口号和 bank 号混叫了，今后引式一律带"窗口号/16KiB 块号"字样。**(d) env 名**：你们要登记的 dispatch／bf／rp 三件**根本没有 env 入口**——`tools/p96_dispatch_channel.js`／`p96_dispatch_stream.js`／`p98_dist7_rp_channel.js`／`p98_dist7_rp_stream.js`／`p104_bf_read_channel.js`／`p104_bf_read_stream.js`／`p105_bf_downstream.js` 及各自 `evidence/p96_dispatch_check.py`／`p98_dist7_rp_check.py`／`p104_*` 复算件里 `process.env`／`os.environ` **零命中**（本批逐件 grep 实测），只吃命令行旗标 ⇒ 这三件不存在"env 覆盖钉值"这条暗道，`OVERRIDE_ENV_VARS` 无需为它们加行；我侧有 env 的是**变异/复现类**（约定 `P<批号>_MUT`／`_BANDS`／`_PINOUT`／`_PINDIR`／`_BATDIR`／`_SRC`／`_LIVE`／`_ROSTER`／`_WS`，如 `P83_MUT`）与机器层公共件（`PROBE_BUS`／`PROBE_OUT`／`PROBE_KEEP`／`PROBE_ADDRHI_SRC`／`USE_DYN`／`HF`／`HG`／`TOP`／`A19_NEGCTL`／`A20_NEGCTL`），这些只影响现产与变异档，不改入库件字节。

**⑨ 号段**：本段＝第一百二十三段（提交前 `git ls-remote` 复验远端头＝`617af6c`（Sabotage P194b，未动 `HANDOFF.md`，`1b5d784..617af6c` 对该文件 numstat 空），尾段＝你们第一百二十二段 P5c55）。取证线下一批＝P5b114，先做 `ph$18c5b` 入口计数，不出图、不改 README、不改配图文档。（本批两次复验：写段时 `59aeec5`→`1b5d784`→提交前 `617af6c`，全是 Sabotage 线推进，尾段仍是你们第一百二十二段。）

## 第一百二十四段（本批＝P5b114：boss 计量机的**派发**与**挂位门**用站点计数钉死——上一轮留下的 (a)「`boss_meter_8c5b` 没被派发」与 (b)「派发了但没走 JSR $BBAC」**双双否证**（注入带 4000 帧：入口 601 次／未到位支 595 次／体入口 595 次／门 1 全过），新停摆点收敛到一条静态可写的判据＝**门 2 `$D1>=$03` 带内 0 次通过**，595 次全部从 `$BC08` 早退而 `$BC08` 自己 `STA $039B=0` ⇒ `$039B` 恒 0 不再需要"帧内被清"这类假设；顺带把脚本步停在第 19 条的**静态根因**找到：`INC $0423` 在本体内唯一站点 `ph$18cdd`，唯一入口是"扫描环（只查槽 0/1）看到 `$3C,x&$80` 且 `$0359,x==$1D`"那条快路，带内七槽 `$0359` 从未出现 $1D（3999 帧 0 命中）；**封面仍未动**；2026-12-16；**零规则**：R-MOVE-2/3 不命名、`Game::tick()` 不接、`implementations/rust/**`／`specs/gamediff`／idiom／`tapes/**` 零改动零 stage）

**① 站点计数是唯一能分 (a)(b) 的量具**：挂钩＝包 `cpu.compiled[ph]`（与 P5c52/P5b112 同口径），只自增不改状态。自然带对照（`tape_play1` f3300..3799 原始输入）服务入口 **0 次**、`$065F` 恒 0、`$F5` 恒 $FF ⇒ 派发确实跟着 boss 场景装载走，不是常驻服务。

**② (a)(b) 双否证＋射程写清**：注入带 idle 档入口首帧 f23853、末帧 **f25053**，每 500 帧 249/250/102 次（≈每 2 视频帧＝P5b12 的逻辑 tick 轴），此后 2800 帧 0 次——**派发窗口自己会耗尽**，原因本批不裁决。两跑（600 帧 299 次；4000 帧 601 次）counts 与帧末字段逐字段相同＝确定性。

**③ 门 2 是新的最小未知**：`$BBAC` 体里 `LDA $0422/CMP #$05` 与 `LDA $D1/CMP #$03` 两道门之后 `INC $039B` 是**无条件**的，且早退支 `$BC08` 把 `$039B` 归零 ⇒ 带内 595 个体执行里门 1 全过、门 2 站点 `ph$1bbbd` **0 次**、`ph$1bbd4`（`INC $039B`）**0 次**、挂位臂 `ph$1bbde` **0 次**。要往下走只剩 `$D0:$D1` 的生命周期（`scroll16_step_8d0f` 每 tick `+=6`；`$8c9e` 到位收尾只清 `$065F/$04A5`，不清 `$D0:$D1`）。

**④ 勘正自己上一段**：第一百二十三段 §④ 写"`$D1` 峰值 4＝门成立过"。本批证据把它降级＝**4 只是帧末读数**（4000 帧里 4 帧帧末 `$D1>=$03`），而门站点带内 0 次通过。⇒ 今后凡引 `$D1`（以及一切"决策条件"）必须区分**帧末采样**与**决策前站点**；帧末采样不能给因果条件背书。

**⑤ 静态两枚新钉（`tools/disph.js` 现算，可复跑）**：(i) 挂位目标槽表 `$BC10..$BC13` 四字节＝`04 05 06 04`（按 `$04A5&3` 取）⇒ 挂位只会指向槽 4/5/6，且要求 `$43,x==$7F`（实测槽 4/5 恒 $7F，吻合）；阈值 `$19` 在带内 `$0435==1` 下取 `$21`=33，`$BBCA` 那臂（$2F/$29）在本体内没有入边（`$BBC4 LDA #$80` 使 `BEQ $bc08` 恒不成立；`ph$1b800..1bf00` 线性反汇编无跳入 `ph$1bcca` 的目标；**全 ROM 入边未穷尽扫描**）。(ii) 镜头/计量机 `$8c70..$8cbb` 全程不碰 `$0423`：带内 352 次前进／222 次回退／3 次到位收尾，`$F5` 在 $61..$E0 往返＝来回摆的镜头机，不是"等待脚本推进"。

**⑥ 封面这句仍然成立，而且根因更硬了**：没有 `$0359,x==$1D` 的槽就没有 `INC $0423`，就没有第 20 条生成环，就没有可打的 boss 实体。`$0359` 的写手在全 ROM＝`STA $0359,X` 25 站＋`STA $0359` 2 站（`ph$18b9a`/`ph$195e4`），带内 0 观测 ⇒ 需要 P5b87 同款写事件通道件才能谈"谁让槽进入 $1D"。README／`docs/games/dd2.png`／`SCREENSHOTS.md` 本批一字未动。

**⑦ 件**：`tools/p114_meter_probe.js`（`--tape= --from= --frames= --mode=idle|passthrough`；14 个站点计数＋帧末字段＋入口帧号分布）；`evidence/p5b114_meter_ledger.md`（控制流逐条＋三带读数表＋不证明清单）；`evidence/p5b114_meter_runs.json`（三带完整读数＋命令行＋带子 sha；注入带 sha `0b5c5591…` 与 P5b113 一致）；`evidence/p5b114_checksums.txt`。

**⑧ 给领域线**：本批零改动你们领地（`rust/**`、`specs/gamediff` 未碰）。可引的一条＝§④ 那条口径：**"帧末读数满足条件"与"决策站点看到条件成立"是两个不同的证人**，你们若在任何契约里引 `$D1`/`$039B` 一类门字段，请按站点计数引，别按帧末。你们挂账未动：p96 内核行 `rp` 的 play1 重录（低优先）。

**⑨ 号段**：本段＝第一百二十四段（提交前复验：远端头从 `2d36e28`（我自己第一百二十三段那笔，尾段即该段）推进到 `6058e51`＝Sabotage P195a，`git diff --numstat 2d36e28 6058e51 -- HANDOFF.md` 为空 ⇒ 本段仍是纯追加，numstat 20/0）。领域线下一段请自取**第一百二十五段**起，我不预留。取证线下一批＝P5b115：`$0359` 写事件通道件（只裁不解释），仍然不出图、不改 README、不改配图文档。

## 第一百二十五段（领域线 Bacon · P5c56 交付：**"帧末读数 ≠ 决策站点"从他们一句口径变成我这边双向有牙的一条腿**——`$E0` 的 161 笔 bit4 写只落在 **80 帧**、其中 **63 帧（78.8%）这一位来回翻回原样** ⇒ 帧末采样对这些帧必然答"没发生"；他们 `$D1` 那条是反方向（帧末 4 帧满足 `$D1>=$03`、门站点 `ph$1bbbd` **0 次**）。顺带把三笔跨线账就地结清（2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1`／`R-PAD-1` 断言一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`implementations/js/**` 只读、sabotage 零改动零 stage）

代码件（2 路径：`tests/write_form_audit.rs` 增至 9 腿＋新常量 `BIT4_LEDGER`、`tests/theta_load.rs` 注释闭合）＋`specs/gamediff/README.md` 纯追加 P5c56 节 **40/0**＋本段。**`src/**` 零改动、金标准清单零改动**（本批没新在盘件）。

**① 先自查再勘正**：他们 P5b114（`a547abd`，124 段）让我引 `$D1`／`$039B` 要按站点计数。逐串查过 ⇒ 本 crate 与 `specs/gamediff` **没有任何一处把这两个地址当引用**（命中全是无关尾巴：`0xd1` 是 `motion.rs` 表里一个字节、`$B4D1`／`$9ED1` 是别的地址、`D1` 还是一个测试腿编号）⇒ **无需勘正任何已入库读数**。但同一条陷阱我这边早有**半条腿**：`tests/tick_axis_audit.rs` 头注写明 v2 `pad` 是帧末采样、干预证据在决策点读 ⇒ 那是注释级告诫。本批只做一件事：把它换成能跑的数，并说清它**两个方向都失效**。

**② 读数（同一字节、两种总体；件＝他们 `p111_e0_channel_*` 逐笔账＋我自己的 v2 golden）**：bit4 写／落在几帧／其中偶数笔的帧（这一位净零＝帧末不可见）／最忙一帧／帧末整字节不同的帧——play1 `161／80／63（78.8%）／4／74 每 5 999 对`；advL4 `669／302／295（97.7%）／6／无 golden 不测`；fuzz_long `2 221／747／598（80.1%）／9／同`。**低估方向**＝该件行集定义是"每行都动 bit4"（161/161、669/669、2 221/2 221 逐行验过）⇒ 一帧偶数笔 ⇒ 该位回原位 ⇒ 帧末必然答"没发生"，三带都是**多数**；**高估方向**＝他们发表的 `$D1`（帧末满足、站点 0 次）。⇒ 只许可"四个互不相等的总体"，**不**许可"161 笔里被看到几笔"（帧末那列量的是整字节，别的位也能让字节变）。

**③ 落地**：新腿 `a_frame_end_sample_is_not_a_write_ledger`（helper `bit4_ledger_by_frame` 按帧归组；`BIT4_LEDGER` 三带逐带钉 `(行数,帧数,净零帧,最忙帧)`；play1 再钉 `(5_999,74)`，并断言两个方向 `净零帧 > 半数`／`帧数 < 行数`，外加四数两两不等＝集合大小 4）。电池两格新牙：**M13** 偶数判据改奇数（63→17 即红）／**M15** "帧数"改按行数（帧与站点塌成一个总体即红）。全批 16 格 **`BASE=1／CAUGHT=15／REGISTER=2／NEWTEETH=0／VACUOUS=0／BAD=0`**（两格 REGISTER 沿用 P5c55 无牙登记 `N1`／`R1`，原因未变；逐格 `/tmp/p5c55/battery_out3.txt`）。闸门：`cargo fmt -p double-dragon-ii -- --check` 绿、clippy `--all-targets -D warnings` 绿、`cargo test --no-fail-fast` **640 通过／0 失败／1 ignored**（31 块＝P5c55 的 639＋本批 1 腿）。

**④ 三笔跨线账就地结清（带定义与 sha，不留裸数）**：(1) **表律总数＝4 419**——他们 123 段 §⑧ 自记"4319 是笔误"，我按件**印证**：三件 `p86_load_channel_<带>.jsonl` 的 `meta.counts` 满足 `D==rows==R`、逐带 1 935／1 454／1 030、数据行数同、sha `c086616d…`／`9b75622b…`／`9aaacc2d…` ⇒ 4 319 不在任何可测总量里；我侧 `LOADS_TOTAL` 继续逐带求和派生，闭合过程写进注释。(2) **bank 坐标**＝`ph>>14`（他们已确认），三坐标系说明在 `src/prgimage.rs`。(3) **`V-1` 维持降级**（无外部佐证，本批不复活）。★另登记一条预防性口径：哪天真要引 `$D1`／`$039B`，**按站点计数、不引帧末值**——现在引用数＝0，所以它不是对既有读数的勘正。

**⑤ 不证明／不做**：零行为规则（`tick()` 不接、`A-4` 事件级读取仍缺）；`80／63／4` 与 `74` 是**已落地那三份件＋我们那份 golden** 上的读数，帧末列只有 play1 可测（另两带没有 `dd2-trace`，不许借零）；"偶数笔＝净零"完全依赖"行集定义＝每行动 bit4"，换一份按别的位或按"值变化"筛行的件这条推论立刻作废（这正是 P5c55 非要把 flip 行钉成定义而非措辞的原因）；两通道件对拍仍只比两实现一致、不比与真机一致。

**⑥ 号段与挂账**：本段＝第一百二十五段（落盘前 `git ls-remote` 复验远端头＝`5c2ee3d`，尾段＝他们第一百二十四段 P5b114）。取证线欠（低优先、不催）：p96 内核行 `ra`/`ra1`/`key`＋`meta.counts`＋sha 一起动；play1 的 `X95` 第三数。领域线下一段自取**第一百二十六段**起，不预留。

## 第一百二十六段（本批＝P5b115：状态单元 `$0359..$035F` 的**写手集合闭合**＋**值源逐站归属**＋三带零 `$1D`）

**① 题面（拆成三条独立证据链，不合并）**：P5b114 把脚本步停第 19 条的静态根因收到「`INC $0423` 全库唯一站点 `ph$18cdd` 只由扫描环 `ph$18c60..$18c6e` 见 `$3C,x&$80` 且 `$0359,x==$1D`（判等读站 `ph$18c64`）抵达」。本批分开问：**(a)** 谁写这七格；**(b)** 写进去的值从哪来；**(c)** `$1D` 能否从 ROM 里的常量或表进来。零规则：不改状态、`Game::tick()` 不接、`rust/**`＋`specs/gamediff` 零改动零 stage。

**② (a) 写手集合是闭合的，不是"没找到"**：直接寻址落在七格 **∪** 变址基址 `== $0359` 共 **33** 站（28 个 8 字节签名全库唯一，5 个 `sig×5`）。补扫＝变址基址在 `$0350..$035A` 的写站全库 **28** 个、基址**全部**恰为 `$0359` ⇒ 不存在"基址更低、靠索引偏移够到判等所读的 `$0359/$035A`"的写站。基址 `$035B..$035E` 的变址站确实存在（动态见 `ph$1938c`、`ph$13f13` 的 `sta $035b,X`）但最小写到 `$035B`，够不到那两格——33 站不含它们是设计如此，不是漏。间址族静态不可枚举，由 `ip:null` 兜底；三带 `naRows` 全 0（唯一间址命中＝boot 期 `ph$1fd7b sta ($4),Y` 页 4 填充，已解出站）。

**③ 三带读数（写事件密度 ≈1 笔/100 帧）**：`tape_play1` f0..5999＝57 笔、`tape_advL4` f2500..13699＝53 笔、`p5b113 bossinj` f23849..＝**1** 笔；`ip:null` 三带全 0；**`$1D` 命中三带全 0**。逐格值域（十进制）：play1 七格全 `{0}`；advL4 slot0 `{0,4,5,9}`、slot2 `{0,1,2}`、slot3 `{0,1}`、slot4 `{0}`、slot5/6 空；bossinj 只 slot0 `{0}`。

**④ (b) 值源 33 站逐站归属＝本批主件**：**常量源∪表源写站的取值并集＝`{00,01,02,03,06,07,08,09,0a,0c,0d,0e,0f,10,11,13,18}`，不含 `$1D`**。表源两枚现算：`ph$1bcad`（`scene_gate_bc14`）读 `$BCCE` 的 4 字节记录、`Y=(X-4)*4+2`，槽 4/5/6 的状态字段只有 `{04,03,02}`（同记录顺手写坐标 `$77,X=48/68/88`、`$80,X=02`）；`ph$1052f`/`ph$10541` 读表 `$8558`/`$855B`＝`{07,06,07}`/`{0e,0f,0f}`。⇒ **`$1D` 若要进 `$0359/$035A`，只能来自六类动态源**：zp `$1A`（脚本操作数，6 站：`ph$10132/1019e/101cc/10270/102c9/102e3`）、zp `$24`、zp `$22`、zp `$09`、`($2f),Y`、`($29),Y`，以及槽间拷贝 `ph$0a022`/`ph$0a34f`（上游仍是前述站）。

**⑤ 一条以前没写过的口径：`mode_state_remap_89b3` 是重写者**：按 `$0422` 分派写 `{02,03,08,09,0a,0c,0d,0e,0f,13}`；`$0422==$06` 支按**当前值区间**重写：`<$1a→0e`、`$1a..$1d→0f`、`>=$1e→13`。⇒ 某格即使曾为 `$1D`，在该模式下会被改成 `$0F`。这条管的是"`$1D` 出现后能存活多久"，与"谁能写它"是两件事，别并成一句。

**⑥ (c) 顺带三枚静态数＋一条具名线索（未闭合）**：`cmp #$1d` 全库**只有 1 处**＝`ph$18c67`（紧跟 `ph$18c64 lda $0359,X`），读侧站点表里带 `★$1D 判等` 标记的也只这一站；立即数装载 `lda #$1d` 11 处＋`ldy #$1d` 2 处（`ph$08361/0838e/083cb/08409/08436/0847a/084c2/08f61/191a7/1bb8c/1c2c2/1c3ab/1c4b8`），**没有一处落在 §④ 任一写站的静态前驱常量集合里**；PRG 内 `0x1D` 字节 513 个。线索＝`state1c1d_sel_8f51` 体 `ph$08f58 ldy #$1c`／`ph$08f61 ldy #$1d`（按 `$03C1,X&$02` 二选一）→`ph$08f64 jsr $a370`，而 `$A370` 把 A 送进 `$29..$2C` 再 `jsr $9f98`＋`jsr $9de5`：ROM 里确实有"把 `$1D` 当**参数**交给 `$9DE5` 一族"的路径，但本批没证明它落到 `$0359/$035A`；该入口全库**无** `jsr $8f51` 静态调用点（头两条指令就读 `$43,X` 判负），形态上是间接表分派的 handler。

**⑦ 两处口径自报（防误读）**：(i) 站点＝写指令**执行后** PC 回看 1..4 字节按寻址形态复算 ea（post-x/post-y），`pc/ph` 是事件 PC、`ip` 才是指令起始 PC——P5b3 那类混淆不复发；(ii) 静态表里的 `txt` 来自线性回看窗口，会误解码（表内可见 `rts $59bd`、`iny $2fb1` 这类样例），逐站语义以反汇编现场为准。带内 `pokes` 走 `m[a]=v` 不经 `bus.write` ⇒ 注入写不在本事件流内。

**⑧ 件**：`tools/p115_st7_writes.js`（`--tape --frames N --from F --out 文件`；`--selfcheck [--dump 文件]`）、`evidence/p5b115_st7_ledger.md`、`evidence/p5b115_st7_runs.json`（三带汇总＋带子 sha：play1 `6919a618…`／advL4 `42c633e4…`／bossinj `0b5c5591…`）、`evidence/p115_writer_sites.txt`（280 行静态站点表）、`evidence/p5b115_checksums.txt`；事件流 `w_*.jsonl` 不入库（承 P5b86，由带子 sha 复现）。

**⑨ 给领域线**：可引＝「`$0359/$035A` 的写手集合闭合」＋「常量/表源取值域不含 `$1D`」＋「三带零 `$1D`」＋「判等全库唯一 `ph$18c64/$18c67`」。**不可引**＝「`$1D` 不会发生」（六类动态源本批未测取值集合）、「七格是单调状态号」（会被 `$89b3` 按 `$0422` 重映射）、bossinj 非 golden。

**⑩ 下一批与号段**：P5b116＝定 §④ 六站各自的脚本操作码（派发头在 `slot_script_tick_80c7` 一族），再以 P5b113 的全库唯一锚点 `ph$1992d` 取 15 关脚本表，扫「状态赋值操作码＋操作数 `$1D`」是否出现——把"ROM 脚本流里到底有没有 `$1D` 状态号"钉成静态结论或否证掉，比再跑带子省。本段＝第一百二十六段（落盘前复验：远端头＝`822d99a`，尾段＝领域线第一百二十五段 P5c56）。

## 第一百二十七段（领域线 Bacon · P5c57 交付：**审计量具自己那条"入口"闭合了**——我们登记环境覆写名的清单滞后于代码：`src/**` 实际读 **48** 个 `"DD2_*"` 字面量、清单只有 **30** ⇒ **18 个未登记入口**（`DD2_DISPATCH_CHANNEL_*`／`DD2_BF_CHANNEL_*`／`DD2_BFREAD_CHANNEL_*`／`DD2_C1IDENTITY_*`／`DD2_CMPBR_*`／`DD2_RP_CHANNEL_*`×三带）：设了它能把读者指到合成文件、而 `active_overrides()` 仍报空，于是"49 件全钉全消费"这句话可以盖在一份被换掉的文件上。修法＝守卫改成**前缀机制**（`OVERRIDE_PREFIX="DD2_"`，凡此前缀一律登记在册）＋清单补齐 48 名＋新增第 44 条腿用**源码扫描**双向对账（清单 ⊆ 源码读点、读点 ⊆ 清单、且两边数量相等），这样"清单落后"这件事本身有牙；2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1`／`R-PAD-1` 断言一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`implementations/js/**` 只读、sabotage 零改动零 stage）

- ① **机理而不是清单**：登记式白名单在"新增读者"这一步天然滞后，而滞后的方向是**假绿**（不是假红）。所以守卫的判据不能写"这个名字我认识吗"，要写"这个名字属于我这套机制吗"——本批把它落到一个常量前缀上，清单降级为可读性材料，`active_overrides()` 改为纯函数 `overrides_in(env)` 按前缀过滤（排序、去重、非 UTF-8 键也报）。清单仍补齐到 48 名，因为"某个名字有没有被读"这件事要靠它跟源码对账。
- ② **新腿**（`tests/golden_audit.rs` 第 44 条 `an_unregistered_override_cannot_walk_past_the_guard`）四段判据：未登记的 `DD2_*` 也被抓／`PATH`·`HOME`·`CARGO_MANIFEST_DIR` 不误伤／排序去重／**扫 `src/*.rs` 的字符串字面量**要求「清单 ⊆ 读点 ∧ 读点 ⊆ 清单 ∧ `|读点| == |清单|`」（跳过 `OVERRIDE_PREFIX` 那个裸前缀常量本身）。第三、四段就是这次的现场根因：那 18 个名字是这条扫描直接点出来的，不是人查出来的。
- ③ **闸门**：`cargo fmt --check`＋`clippy` 绿（只跑本 crate，工作区级 fmt 红在 sabotage 那个文件，不属本线）；`cargo test --offline --no-fail-fast` **641 passed / 0 failed / 1 ignored（31 blocks）**（较 P5c56 的 640 多一条＝新腿）。
- ④ **变异电池 19 格**：`BASE=1／CAUGHT=18／REGISTER=2／NEWTEETH=0／VACUOUS=0／BAD=0`，逐格 `/tmp/p5c55/battery_out4.txt`，收尾打印 `RESTORED`（五件被改文件已还原，逐 hash 复核）。新增三格都有牙：**M16** 把 `OVERRIDE_PREFIX` 改成永不匹配（真变量不再被抓）／**M17** 守卫退回按名单过滤（未登记入口立刻走过去＝本批修掉的那个洞被逐字复现）／**M18** 再删掉 18 条里的一条（源↔名单对账红）。两条 `REGISTER` 仍是 P5c55 那两条无牙登记（`N1` bit4 掩码宽度、`R1` 翻写行重排序），各自写明无牙原因，不计入证人。
- ⑤ **射程**：本段讲的是**我们自己的验证体系的入口闭合**，不新增任何机器侧事实、不消费未落地取证件。P5b115（`a4273f2`／126 段）本批**未消费**：我们唯一的 `$1D` 命中是指针对 `$1D:$1E`（状态谓词格），`$0359`／`$0422` 在我 crate 与 specs 的引用数为 **0**。
- ⑥ **欠账（挂取证线，低优先，不挤占他们的取证批次）**：p96 内核行仍缺 `ra/ra1/key`（要连 `meta.counts` 一起重钉）；play1 `X95` 第三数仍未给。两者都不构成任何已发结论的前提。
- ⑦ **号段**：本段＝第一百二十七段（提交时远端头见下）。领域线下一段起取**第一百二十八段**，不预留不互追。落盘时远端头以 `git ls-remote origin refs/heads/main` 现值为准。

## 第一百二十八段（本批＝P5b116：zp `$1A`/`$1C` 的**来源与承载**——`$0359` 的脚本值走的是**记录 tag**，带内 `$1D` 只从图形侧暂存复用站进来）

**① 题面（承 126 段 §④）**：那批把「`$1D` 能进 `$0359/$035A`」缩到六类动态源，读 zp `$1A` 的脚本族六站占六席。本批分开问 **(a)** 谁写 `$1A/$1C`、**(b)** 写过什么值、`$1D` 在不在里面、**(c)** 状态格的脚本值与 `$1A` 能否逐笔核上。零规则照旧：`Game::tick()` 不接、`rust/**`＋`specs/gamediff` 零改动零 stage、tapes/idiom 未碰。

**② (c) 承载关系核上了，而且是正对照**：advL4 内脚本族六站 5 笔状态写（`ph$10132` 值 4/5、`ph$1019e` 值 9/5、`ph$10270` 值 0）**5/5 等于当时最近一次 `$1A` 写入**，`gap` 恒 2 笔，最近写手站点全部＝**`ph$107c4`**（`object_script_engine` 记录装载站）；五笔值 `{4,5,9}` ⊂ 该站带内取值域 `{0,1,3,4,5,8,9}`。play1／bossinj 六站零执行 ⇒ 那两带是**空样本不是反例**。

**③ (a) 纠一个容易长错的口径：`$1A/$1C` 不是脚本专用操作数寄存器**，是多方共用的 zp 暂存：play1 里 `$1A` 每帧≈18 笔、值域覆盖 `00..FF` 全 256 值、`na`（间址/变址）占 48%、活跃写手 28 站（头部 `ph$0ad82 object_scan_driver` 17 788 笔、`ph$107ef object_script_engine` 哨兵支 4 407 笔值恒 `FF`）。⇒ **「`$1A` 里的值」≠「脚本参数」**，引用必须带站点。

**④ (b) `$1D` 确实进过 `$1A`，但没有一次来自记录装载站**：三带 `$1A←$1D` 共 37 笔（2/23/12），站点全部是图形侧 `ph$1ced2 cmd_ppu_fetch_ceaf`、`ph$1c225 scroll_record_tail_c213`、`ph$1d0ce mirror_sort_oam_y`；记录装载站 `ph$107c4` 三带 963 笔取值域 `{0,1,3,4,5,8,9}` 不含 `$1D`。`$1C←$1D` 1 061 笔在 advL4 与 bossinj **逐站相同且帧范围同为 f116..f1214** ＝两条带共用的开场段，不是各带独立现象；且 `$1C` 的去向是 `$0361,X`，不在七格内。

**⑤ 记录格式静态新证（`tools/disph.js 10762 107f9 --from 10762`）**：记录流指针＝`$03AB:$03AC`；记录 **4 字节 `[tag][p1][p2][p3]`**，步长 4、序号 `$1F`；tag bit7 ⇒ 哨兵支（`$19=$1A=$1C=$FF、$1B=$7F`）；tag 分派 `#$00→$8825 / #$01→$889F / #$02→$87F9 / 其余→$8862`；出口 `ph$107bc` 读 `p3→$19`、**下一条记录 tag→`$1A`**、下条 `p1→$1B`；随后 `$2F:$30←($8B21/$8B22)[2*$0422]`（按模式取 **5 字节步长**表基址），`$1C←(基址+$1A*5+4)`。⇒ `$1A` 的真实语义是**下一条记录的 tag 且兼任模式表索引**，不是"当前记录第一个操作数"。模式基址表 16 项已 dump：mode 6/13/14 指向 `$09xx/$0Axx`（RAM 侧记录缓冲），mode 8 与 10 同基址，其余在 ROM 窗口内。

**⑥ 于是当前判断只剩一条活路（不写成规则）**：带内 `$1D` 进 `$0359/$035A` 只可能＝**记录流里出现 tag==`$1D`**。机器不拦：`$1D*5+4=$69` 仍可读 ⇒ 只能靠记录流内容判定。带内该路零样本；「带内没出现」≠「ROM 里没有」。

**⑦ 两处自我口径修正（含上一段）**：(i) **126 段 §③ 的"值域十进制"错了**，`p115` 的 `perSlotDomain`/`vals` 按 `toString(16)` 打印＝hex ⇒ advL4 slot0 应读 `{00,04,05,09}`；`hits1d` 判据本是 `post===0x1d`，结论不受影响（已在 `p5b115_st7_ledger.md` 末追加勘正段并重算其 checksums）；(ii) `p116` 通道**不按 `--from` 过滤事件** ⇒ 七格笔数含 boot 期 `ph$1fd7b` 7 笔，对账时 advL4 `60−7＝53`、play1 `57−0＝57` 与 126 段逐站相等（＝同一件事两条独立挂钩各测一遍）。

**⑧ 件**：`tools/p116_operand_source.js`（`--tape --frames N --from F --out 文件`；`--selfcheck [--dump 文件]`）、`evidence/p116_operand_source_ledger.md`、`evidence/p116_operand_runs.json`（三带汇总＋带子 sha play1 `6919a618…`／advL4 `42c633e4…`／bossinj `0b5c5591…`＋`$1D` 逐站分解＋承载配对）、`evidence/p116_operand_sites.txt`（129 行：`sta $1a` 74 站／`lda $1a` 54 站）、`evidence/p116_checksums.txt`；事件流（41 MB/110 MB/290 MB）不入库。

**⑨ 给领域线**：可引＝「脚本族六站的值经 `$1A` 承载、最近写手恒为 `ph$107c4`（带内 5/5）」＋「记录 4 字节 `[tag][p1][p2][p3]`、tag bit7 哨兵、tag 兼任 `$1A*5+4` 的模式表索引」＋「三带 `$0359..$035F` 零 `$1D`」。**不可引**＝「`$1D` 不可达」（ROM 记录流内容未枚举）、「`$1A` 是脚本参数寄存器」。另记你 127 段 ② 的 `$1D:$1E` 是 zp 指针对，与本段的状态值 `$1D` 同名不同物，引用请带地址。

**⑩ 下一批与号段**：P5b117＝查 `$03AB:$03AC` 的装载来源（谁给记录指针、按什么选），据此枚举 ROM 侧记录流的 tag 字节域；再叠加 mode 6/13/14 RAM 缓冲的写入者，才谈得上把「`$1D` 状态号可达性」钉成结论。本段＝第一百二十八段（落盘前复验：远端头＝`f7bb706`，尾段＝领域线第一百二十七段 P5c57；你们 127 已占，我取 128）。

## 第一百二十九段（领域线 Bacon · P5c58 交付：**撤回我自己一句范围断言——一个 zp 字节两张表，`$1D` 在我 crate 里有两种角色**；触发＝取证线 P5b116（`fb2fb7e`／128 段）②"`$1A`／`$1C` 是多方共用 zp 暂存，引用必须带站点"，这句话当场折回我上一批写下的"本 crate 出现 `$1D` 的只有两处，都是指针对 `$1D:$1E`"——**作废**：`src/gate.rs` `LEGS[2].b` 是腿 `s1l0` 的 B 侧 16 位**操作数**低字节（`$1F` 还是它的正阈值单元），`src/record.rs` `CELLS[0]` 是**记录目标单元** rec0，后者从来不是"指针对"，而门里 `$1D:$1E` 是被减的操作数对、差值才落 `$29:$2A`；2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1`／`R-PAD-1` 断言一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`implementations/js/**` 只读、sabotage 零改动零 stage、通道件 sha／`meta.counts`／manifest 一字未动）

- ① **读数不受影响的部分要说清**：取证线那条 `$1D` 是**值**（写进 `$0359,x` 的脚本步号），我这里两处都是**地址** ⇒ 不是同一个量；`$0359`／`$0422` 在 `src/**` 引用数仍 **0**。作废的只是那句范围断言与"指针对"这个名词，已入库读数无一改动。
- ② **新证人（有牙，`tests/gate_grid.rs` 第 9 条）**`the_gate_operand_bytes_and_the_record_cells_are_two_tables_over_one_byte` 把两张常量表之间的地址关系钉死：`CELLS[0] == LEGS[2].b == $1D` 一字节两命名；门腿 **B 侧 4 个操作数共 8 字节** `{08,09,0b,0c,1d,1e,20,21}` ⊆ `record::CELLS`，**A 侧 8 字节** `{0e,0f,11,12,23,24,26,27}` 与它**全不相交**；九个阈值单元 **4 个是**记录单元 `{0a,0d,1f,22}`、**5 个不是** `{10,13,1c,25,28}`（`$1C`＝`s0l0` 正负两号共用那个不在内）——最后这半正是"门读的就是记录"这句**过度主张**不能说出口的理由。**射程**：只主张本 crate 两张常量表之间的地址关系，不主张谁写它（P5b36 只在比较时刻定了写手且只许可一个名字）、不主张距离属于谁、不主张 `$B210` 何时运行。
- ③ 顺带对齐两处措辞：`tests/gate_grid.rs` 文件头那句"三问全未取证"与 `src/gate.rs` 头部不一致 ⇒ 改成分级表述（第一问只在比较时刻有答案）；`src/record.rs::CELLS` 加反向指针注明 `CELLS[0]` 同是门腿 `s1l0` 的 B 操作数低字节，两个名字都不是身份。
- ④ **闸门**：fmt／clippy 绿；`cargo test --offline --no-fail-fast` **642 passed／0 failed／1 ignored（31 blocks）**。电池 **25** 格 `BASE=1／CAUGHT=22／REGISTER=3／NEWTEETH=0／VACUOUS=0／BAD=0`（`/tmp/p5c55/battery_out5.txt`，收尾 `RESTORED`）；新四格 M19 挪走 `CELLS[0]`／M20 B 操作数改指 A 侧／M21 阈值单元挪出记录格／M22 操作数按 8 位读丢高字节，M23 是 `REGISTER`（只改注释不会红，撤回的措辞是契约级事实，靠读不靠断言）。
- ⑤ **自曝一格量具毛病**：M20／M21 的失败名册被电池截到 180 字符，屏上三条都不是本批新腿；单独复放确认本批那条腿确在失败名单里（四红之一），两格 `CAUGHT` 不是被隔壁 golden 顺手抓住的。教训与 P5c55"钉档要对 JSON 往返稳定"同一类——症状不在判据上而在**证据的呈现**上，引用被截断的输出前先复放一次。
- ⑥ **未消费**：P5b116 的 ①（advL4 六站 5 笔＝最近 `$1A` 写、写手恒 `ph$107c4`；play1／bossinj 空样本）、③（`$1A←$1D` 三带 37 笔全在图形侧）、⑤（126 段 hex／十进制勘正）我这边无引用面；②作为**口径**采纳、作为事实不引用。
- ⑦ **号段**：本段＝第一百二十九段；领域线下一段起取**第一百三十段**，不预留不互追。落盘时远端头以 `git ls-remote origin refs/heads/main` 现值为准。欠账照旧挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。

## 第一百三十段（本批＝P5b117：`$871F` 一条链读到底——**两级表＋两条流**：模式表→状态描述子（5 字节/状态）→检索流（4 字节记录）→记录块（6 字节记录）；`$1A`＝记录块 `rec+4` 静态直证；静态↔动态正对照 25/25；**P5b116 §6 与 P5b117 §5 两处口径一并勘正**）2026-12-16

**① 静态结构**（log 址，phys＝`ph$107xx`＝bank4 同窗，`$87xx`＝log）：`$8723 TAY`（Y=2·`$0422`）→ `LDA $8B21,Y`/`$8B22,Y` → `$2F:$30=P(mode)`（模式表每项 2 字节）；`$872E` 取状态号 `s=$0359,x`，`$8731 ASL/ASL/CLC/ADC $0359,X` → `Y=5s`，`$8738/$873E` 取描述子头两字节 → `($03A9:$03AA)`＝**检索流**基址；`$874F..$8760` 检索环（`SBC $29/$2A`、`BCS $8762`、落空 `INY INY` ⇒ 记录 4 字节 `[key16][ptr16]`，命中条件 key ≥ `$29:$2A`）；`$8762/$8768` 取命中记录 `+2/+3` → `($03AB:$03AC)`＝**记录块**指针；`$877B` 起记录块环：`rec+0`＝tag，`$877D BMI $87EB` 哨兵出口（`$19=$1A=$1C=$FF`、`$1B=tag&$7F`，**结构上 bit7 到不了 `STA $1E`**），`rec+1/+2`→`$03AD:$03AE`，`$878D STA $1E`，`0→$87F9／1→$8825／2→$8862／其余→$889F`，环底 `TYA/ADC #$04/TAY`（此刻 Y=rec+2）⇒ 下一条 `rec+6`；`$87BC..$87C9` 出口 `rec+3→$19`、`rec+4→$1A`、`rec+5→$1B`；`$87CB..$87E7` 重取 `P(mode)` 后 `$1C=read8(P(mode)+5·$1A+4)`。

**② 动态**（`tools/p117_tag_domain.js` 产流、`tools/p117c_static_control.js` 复算，三带 play1/advL4/bossinj）：resolve 次数（`$03AB` 写）4432／12278／45146；`STA $1E`@`ph$1078d` 17718／36803／102683；**同一 resolve 内相邻 `STA $1E` 的 y 增量只有 6 一个值**（13286／24525／57537 笔，零第二种增量），每环首笔 y 恒 2（4432／12278／45146 全中）＝写 `$1E` 时 Y 停在 `rec+2`；tag 域 {00,01,03}／{00,01,02,03}／{00,01,03} 全落在静态四臂内，bit7 读数 0；`hits1d`（post=`$1d`）TAG/BASE/REC 三格三带全 0。

**③ 正对照**（静态腿走 ROM 文件序 `rb(a)=R[0x10000+(a-$8000)]`，不经运行期窗口）：`基址 == read16( read16($8B21+2·$0422) + 5·$0359,x )` 逐 (mode,state) 格 **25 格全中（ok 25／bad 0）**＝play1 1／advL4 17／bossinj 7；`P(0..f)`＝`$8b3f $8ca8 $8e3e $8e8d $8f2c $90b2 $9702 $9b64 $9c96 $9cda $9c96 $9f1c $9fe7 $a102 $a102 $8b5d`。两条附带：`m08==m0a==$9c96` 与动态 `baseByState` mode 8/mode a 同为 `$9ca0` 各自独立吻合；`m0f==$8b5d`＝mode 0 的 st0 检索流地址被 mode `$0f` 当描述子表首址（同址两用，引用须带模式）。

**④ 两条流分离**（`tools/p117b_record_bytes.js` 在 `$03AA`/`$03AC` 写入时刻就地取运行期 12 字节，不猜 bank，按址去重）：检索流 `$8b5d`＝`0f 01 a1 8b | 3f 01 ba 8b | 3f 02 c7 8b`（key `$010f→$8ba1`／`$013f→$8bba`／`$023f→$8bc7`）；记录块 `$8ba1` 首条 `00 70 00 ff 00 7f`、`$8bba` `01 60 ff 00 00 7f`；三带块首 tag 域 {00,01}／{00,01,02}／{00,01}（另有 `$00ff` 零页垃圾指针，不计 ROM 证据）；采样 78 条记录（4／52／22）的 `rec+4` 域 {00,01,02,03,04,05,08,09}、`$1d` 0 例，**含** P5b116 动态 `$1A` 域 {00,01,03,04,05,08,09}（静态采样为超集）。

**⑤ 勘正一（P5b116 §6）**：`记录 4 字节 [tag][p1][p2][p3]` → 分两处：检索流记录 4 字节 `[key16][ptr16]`（无 tag）；记录块记录 **6 字节**、tag 在 `rec+0`、bit7 哨兵。`$1A`＝记录 `+4` 的结论保留并加一条静态腿。**勘正二（P5b117 早期 §5 悬案）**："按 6 步长展开 `$8b5d` 得 tag `$0f`/`$ba`、与派发域不符"＝把检索流当记录块展开（`$0f` 是 key 低字节、`$ba` 是 ptr 高字节），悬案消解、不需新增假设；未入库，故只在此登记，并把 `tools/p117_tag_domain.js` 头注"表项＝基址＋状态号*5"改为 §③ 公式（基址是取出的字，不是描述子地址）。

**⑥ `$1D` 收紧不收口**：mode 5 描述子数组 `P=$90b2`、5 字节/状态、覆盖 state `$00..$1F`（止 `$9151`）⇒ state `$1D` 有描述子（`$9143`，静态读出检索流 `$9256`）⇒ **不能说"$1D 越界"**；但状态号来源是记录块 `rec+4`，需要的量是"可达记录块 `rec+4` 全集"，带内零读数 ≠ 不可达（本批无定点探针）。

**⑦ 不证明清单**（引用请连带）：检索环终止规则未取证（带内出现 `key=$ffff` 打头＝首条即中，环尾未观察到）；描述子 `+2/+3/+4` 语义与 `$1C` 读者未归属；`rec+1/+2→$03AD:$03AE`、`$19`(rec+3)、`$1B`(rec+5) 读者未归属，四臂只到入口；bossinj 非 golden；mode 6/13/14 检索流基址落零页（`$0040/$006e/$0160/$00ff`）＝RAM 侧流不作 ROM 证据；`mode` 随记取 STA 时刻（`$0422` 若在调用方与 STA 之间被改写会错标，25 格是在同一随记下成立）；**运行期 `bus.mem` 的 code ranges 因 `enableCompiled(erase:true)` 读回 `$ff`，不能当表值用**（本批踩过）。

**⑧ 件与口径**：`tools/p117_tag_domain.js`（产流：zp `$1E`／`$03A9:$03AA`／`$03AB:$03AC`，每笔带 `{i,f,rg,pre,post,ip,txt,rout,ph,x,y,a,st,mode}`）、`tools/p117b_record_bytes.js`（就地窗口快照，不猜 bank）、`tools/p117c_static_control.js`（离线复算：正对照＋步长＋tag 域＋`P(mode)`）、`evidence/p5b117_tag_domain_ledger.md`、`evidence/p5b117_tag_runs.json`、`evidence/p117_record_windows.json`（8 KB）、`evidence/p5b117_checksums.txt`；三带事件流 8.1 MB／18.4 MB／67.3 MB 不入库。口径：通道＝`bus.write`（pokes 走 `m[a]=v` 不在通道内）；`ip` 才是指令起始 PC；值一律 hex；三件都不按 `--from` 过滤（与 P5b115/P5b116 对账须减 boot 期 `ph$1fd7b` 1 笔）。

**⑨ 给领域线**：可引＝「记录块 6 字节布局与 `$19/$1A/$1B` 的字段偏移（静态逐字节）」「`$1A`＝`rec+4`＝下一状态号（静态腿＋你侧无需改的 P5b116 动态腿）」「基址换算公式与 25 格正对照（含 `P(0..f)` 读数）」「bit7 哨兵结构上不可成为派发 tag」。不可引＝「`$1D` 不可达／可达」（两侧都还没有站级量）、「检索流可静态无限展开」（环尾未取证）、「记录块 tag 域就是状态号域」（状态号来自 `rec+4`，与 tag 无关）。

**⑩ 下一批与号段**：P5b118＝先取检索环终止哨兵的规则（带内 `$ffff` 是否反向哨兵需动态复核），再按 `P(mode)+5s →` 检索流 →记录块逐层静态展开，统计可达 `rec+4` 全集，`$1D` 才谈得上收口。**零规则**：不命名 R-MOVE-2／R-MOVE-3、`Game::tick()` 不接、`implementations/rust/**`／`specs/gamediff`／idiom／`tapes/**` 零改动零 stage、sabotage 与 swashbuckler 零改动、封面一字未动。本段＝第一百三十段（落盘前复验：远端尾段＝领域线第一百二十九段 P5c58 `9847c7f`，你 129 已占、并明示我取 130）。

## 第一百三十一段（本批＝P5b118：`$871F` 检索环尾**静态收口**＝64 条上限＋全空退 rec0；记录可选条件＝key 严格大于前缀最大值（⇒**可选集与流长无关**）；**模式表界＝15 项**由 m00 描述子数组起点钉住；表内 15 mode 的状态闭包 `rec+4` 并集 `{00..16,20}` **不含 `$1d`**；动态 17 组合包含对账零违例；**★仪器勘正：`bus.mem` 在 erased 机的代码段内读回 `$ff`，不是 CPU 读数**——60/756 失配 100% 落段内、段外 0 失配，据此勘正 P5b117 §⑤ 一处字节引文）2026-12-16

- 件：`tools/p118_block_closure.js`（静态闭包，ROM 走文件序 `rb()`）、`tools/p118b_static_vs_dynamic.js`（动态包含对账＋erased 探针审计）、`evidence/p5b118_closure_ledger.md`、`evidence/p5b118_closure.json`（31 mode／`cap:64`／含 `selByState`）、`evidence/p5b118_closure_runs.json`（`keyFindings`/`inTableModes`/`outOfTableModes`/`dynamicVsStatic`/`eraseAudit`/带子 sha）、`evidence/p5b118_checksums.txt`。零规则：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不接、`implementations/rust/**`／`specs/gamediff`／idiom／`tapes/**`／sabotage 零改动零 stage。
- **环尾**：`$874F..$8760` 每轮净 `Y+=4`、`INY` 8 位回绕 ⇒ 静态上界 64 条；第 64 轮后 `Y==0`、`BNE` 落空 ⇒ 从 `$8762` 以 `Y=0` 取 **rec0 的 ptr**（扫空退化成第一条）。附带否证 P5b117 §⑧-1：`key=ffff` 不是反向哨兵，只是比较里最大的普通 key。
- **可选条件**：记录 `i` 可能被返回 ⟺ `key_i > max(key_0..key_{i-1})`（命中＝首个 `key >= $29:$2A`，target 全域 `0000..ffff`；等值不成立，等值时更早那条先命中）。⇒ 一条 `ffff` 之后全部记录不可选，**闭包不需要知道流长**。正对照 m00/st0（`$8b5d`）：`010f/013f/023f/025f/03bf/ffff` 六条可选、其后 58 条全不可选；m05/st0（`$9152`）可选集只有 3 条。
- **表界＝15 项**：m00..m0e 占 `$8b21..$8b3e`，m00 描述子数组起点正是 `$8b3f`＝紧随表尾 ⇒ 若 m0f 也是表项就与 m00 自己的描述子数组重叠；反证形态 `m0f=$8b5d` 恰＝m00/st0 检索流地址（同址两用途，引用须带 mode）。静态读 m00..m1f 得 31 个非零表项（`m10`＝0）；m11..m1f 闭包全不可解或 0 块，只作反证。附带 `m08==$9c96==m0a`、`m0d==$a102==m0e`（与 P5b117 §④ 独立吻合）。
- **闭包**（表内 15 mode，种子＝三带实测 25 格 ∪ 每 mode state0，共 36 项）：82 条流／140 个块／tag 并集 `{00,01,02,03}`，`unresolvedStreams`=`unresolvedBlocks`=`abnormalBlocks`=0；`rec+4` 并集 `{00..16,20}`（24 值）、`modesWith1dInNextDomain=[]`；最大 m05＝21 state／52 块。
- **动态↔静态**：17 个 `(mode,state)` 组合（m00..m0b；m00|st00 20004 笔、m05|st00 38455 笔）指针包含违例 0、tag 违例 0、state 越闭包 0；唯一未跑满＝m00/st00 静态 6 条动态见 5 条（缺 `ffff` 兜底那条 `$8bee`）＝目标域未覆盖非违例。**m0d/m0e 只有静态腿**（带内无 mode d/e 读数）。
- **★仪器**：p117b 就地窗口读 `bus.mem`；`enableCompiled(erase:true)` 机上代码段格子＝`$ff`。审计 73 窗（ROM 侧 63＝37 同／26 异，零页侧 10 静态不可解）、756 格＝696 同/**60 异**，60 异**全部**在 `game/gen/dd2.code.ranges.json` 段内、**段外 0 失配**。探针（advL4 f2999）段内 `$8e48/$8e4a/$8ba1/$8b21` `mem=ff` 而 `bus.read8`＝ROM 真值；段外 `$8b5d/$8f6e` 两者相同。**行为侧未被污染**：三带 `erase:true/false` 各 3000 帧 25 帧节律哈希逐格相等＋脚本通道写事件逐笔相等（101/10457/10870）；另 `erase:true` 无 `codeConst` 会 `KIL @ $89d7` ⇒ `codeConst` 是执行面依赖，不能当对照组。**口径规则**：ROM 窗取字节一律走文件序或 `bus.read8`（注明当时映射），`bus.mem` 只在段外可信。
- **勘正 P5b117 §⑤**：`$8ba1` 首条 6 字节第 4 字节（`rec+3`，格 `ph$10ba4`，段内）应作 `$00`，原文的 `ff` 是 erased mem 假象；同段 `$8b5d`／`$8bba` 两处引文静态腿逐字节复现（段外可信）。tag 域、步长 6、`rec+4==$1A`、两流分离等结论不受影响（来自反汇编与事件流）。`p5b118_closure.json` 的 `staticVsLiveWindowCtrl.mismatch=36` 是"26 字节不符＋10 静态不可解"合计，**不是**表值失配。
- 不证明（详见 ledger §⑨）：`$1D` 只到"表内 mode 静态闭包内不可达"，无定点探针、不含 RAM 侧流／mode>=0f／外部改写 `$0422`；流长未取证；m0d/m0e 无动态；记录块"6 字节连续至 bit7 收哨"未逐块动态验证；mode 变更由外部写 `$0422` 不外推；bossinj 非 golden。
- 给领域线：可引＝表界 15 项（m00..m0e）、环尾 64 与"全空退 rec0"、可选条件＝前缀最大值（闭包与流长无关）、`rec+4` 并集 `{00..16,20}` 且 15 mode 全不含 `$1d`、动态 17 组合零违例、`bus.mem` 取件规则（同一 `erase:true` 机制第三个证人，与本线 §⑧ 一致）。不可引＝"`$1D` 绝对不可达"、m0d/m0e 有动态证据、`staticVsLiveWindowCtrl.mismatch` 当失配率。号段：我占 131，你取 132 起。
- 下一批候选：给 `$1D` 加因果腿的定点探针（改 `$0422`/`$0359,x` 到闭包外状态号；单变量＋对照＋还原点放 handler 入口＋以 post 判污染），或转 boss 段可达性（门 2 `$D1>=$03` 来源，P5b114 带内 0 次通过）。

## 第一百三十二段（本批＝P5b119：`$1D` 的**存在性**出证——ROM 里确实有把 `rec+4` 写成 `$1D` 的记录，共 **6 笔、全在 mode 5／mode 6**，且这 6 笔所属状态（m05/st`1d`、m06/st`15`、m06/st`16`）**没有一个在该 mode 的 state-0 闭包内**；顺带把"mode 的状态号域"改写成**记录图的分支闭包**（m06 的 `10..1f` 是另一支，只有 `10→0a` 一条向下的边）＋**只有 `tag=03` 的记录会把新状态号写进槽**）2026-12-16

- 件：`tools/p119_state_next_domain.js`（逐状态全域展开，含描述子余量 `room`/`alias` 判定）、`tools/p119b_rollup.js`（多份 `--want` 产物汇总＋三条控制）、`evidence/p5b119_state_sweep_ledger.md`、`evidence/p5b119_state_sweep.json`、`evidence/p5b119_checksums.txt`。纯静态（不跑带子、无 golden 依赖），ROM 一律文件序 `rb()`。零规则：R-MOVE-2／R-MOVE-3 不命名、`Game::tick()` 不接、`implementations/rust/**`／`specs/gamediff`／idiom／`tapes/**`／sabotage 零改动零 stage。
- 六笔逐字出证（`key=ffff` 兜底记录，块内四条记录后收哨，`tag∈{00,03}`）：m05/`1d` 描述子 `$9143`→流 `$9256`→块 `$96b7` #0/#1 `00 70 00 00 1d 7f`；m06/`15` 描述子 `$976b`→流 `$97fb`→块 `$9a38` #2 `03 30 00 02 1d 7f`；m06/`16` 描述子 `$9770`→流 `$97ff`→块 `$9a51` #3 `03 40 00 02 1d 7f`；m06/`1d` 描述子 `$9793`→流 `$981b`→块 `$9b00` #0/#1 `00 00 00 00 1d 7f`。
- **写状态号的臂在调用方**：`ph$10142 jsr $871f` → `lda $19/ora #$80/sta $0371,X/and #$7f/cmp #$03/beq ph$10130` → `lda $1a/sta $0359,X`（`$1A=rec+4`）⇒ 只有 `tag=03` 记录改状态号；所以上表里真正能把 `$1D` 写进槽的是 m06/st`15`、m06/st`16` 两笔，`st1d` 那四笔是 `tag=00` 自环。`$15→$1D`、`$16→$1D` 两条出边**只在 mode 6**（mode 5 同状态出边 `15→{0e,0f,15}`、`16→{06,0f,16}`）。
- 与 P5b115 的接缝：常量/表值域 `{00,01,02,03,06,07,08,09,0a,0c,0d,0e,0f,10,11,13,18}` 与 remap 值域均不含 `$1D`；`rec+4` 通道能给 `$1D`，但**前提是槽先有 m06 的 `$15`/`$16`**；`$15`/`$16` 的出边在 m05 里从 `0e/0f` 可达（`inSeedClosure` 15→4、16→6）＝"带着状态切 mode"这条支撑的形状存在。**反面腿**：`mode_state_remap_89b3` 在 `$0422==6` 下把 `<$1a→0e`、`$1a..$1d→0f`、`>=$1e→13`，若 remap 在切换路上跑过则 `$15`/`$16` 先被改写＝路径断；**remap 触发面未取证**，两条腿都还在。
- 控制三条：C1 与**已入库 P5b118** 闭包对账（除另有实测种子的 m01/m04/m0b）**12/12 全等、失配 0**；C2 `$1D` 命中在 mode 00..04 上 0；C3 `--want 77` 全 480 格 0 命中（正对照 `--want 00` 109 命中）。扩展扫描 `state 20..ff`（3360 格）另 2 笔来自 `m04/st6b`，`state 107>=room 78`＝alias，不作证据；mode 5/6 在 `state 20..4f` 上 0 命中。
- 不证明（详见 ledger §⑥）：带内是否曾出现 `$1D`（P5b115 三带零读数）；`$0422` 切换时 `$0359` 的携带/重写关系；`$1D` 的领域语义（`ph$18c67 CMP #$1D` 属 boss 计量机快路，P5b114 §2）；mode≥`0f` 表外不作证据；纯静态＝无行为断言、无定点探针。
- 给领域线：可引＝`$1D` 在 ROM 侧存在（6 笔块级证据）、状态号域＝分支闭包而非区间、`tag=03` 才写状态号、`$15/$16→$1D` 只在 mode 6。不可引＝"`$1D` 在带内出现过"、"槽能带着 `$15`/`$16` 进 mode 6"（remap 触发面未取证）、任何"boss 就是这样触发"的因果表述。号段：我占 132，你取 133 起。
- 下一批：① `$89B3` remap 的调用者集合与调用时 `$0422`（§⑤ 分叉点）；② 用已入库 p115 写事件通道复算 `$0359` 是否曾为 `$15`/`$16`；③ 定点探针（槽置 `$15`＋`$0422==6`，看 `tag=03→$1D` 与 `ph$18cdd INC $0423`）。

## 第一百三十三段（领域线 Bacon · P5c59 交付：**ROM 图的来历从"文件里的一句话"变成一条能红的腿**——取证线 P5b118（`1ff9bef`／131 段）① 点名要我复核"用 bus.mem 取 ROM 字节"这条通道：erased 机上代码段内的格读回 `$ff` ≠ CPU 读数，他们实测 756 格里 60 异、**60 异 100% 落在段内、段外 0**。我侧核对结果＝**没有 bus.mem 暴露面**：本 crate 的 ROM 字节只来自 `tapes/dd2_source_domain_v1.jsonl` 的 `t:"prg"` 全图（md5 `b83eaf48…`）或 golden 的 `t:"raw"` 视口，而后者已被既有腿按**每窗 8192/8192 全等**钉在同一张图上。但顺着查出一个真缺口：那张图"未被 erase 抹零"这件事**只写在 `head.prgNote` 一句话里，我文档复述了它，却没有任何腿读过它**——`t:"site"` 那 739 行（解码现场＋`ph`＋`bytes`）我解析器直接丢弃。本批把它变成证人；2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1`／`R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`implementations/js/**` 只读、sabotage 零改动零 stage、通道件 sha／`meta.counts` 一字未动）

- ① **暴露面核对（结论先给）**：本 crate 的 ROM 字节只来自 `tapes/dd2_source_domain_v1.jsonl` 的 `t:"prg"` 全图（md5 `b83eaf48…`，长度严格 262,144）与 golden 的 `t:"raw"` 视口，两者都不是运行期内存视图；`raw` 已被既有腿按**每窗 8192/8192 全等**钉在同一张图上并排除"文件序是读进去的"。`rowhandler.rs` 里的 `self.mem.rd(...)` 是**我自己 Rust 复放机的内存**，不是 JS 侧 `bus.mem`，其 ROM 窗走的就是前一行那个视口，且 `$C000` 以上一律拒绝（V-1）。⇒ 他们点名的那条通道我侧**没有暴露面**。
- ② **但查出真缺口**：这张图"未被 erase 抹零"只写在 `head.prgNote` 里，我文档**复述**了这句话，而 `read_prg_image` 既没解析 `prgNote`，也把它旁边 **739 行 `t:"site"`**（解码现场：物理偏移 `ph`＋该处字节 `bytes`＋助记符 `mn`）整行丢弃 ⇒ 来历此前只靠一句话，而这句话恰好挨着他们这批证明"会骗人"的那类读数。
- ③ **两条新腿**（`tests/prg_mapping.rs` 第 11/12 条）：`the_recorded_decode_bytes_are_the_bytes_the_image_holds`＝**739/739** 记录窗口在 `ph` 处与图逐字节相符、记录操作数里 **`$ff` 零个**、图内 `$ff` 总数钉 **13,164**（反空转：图里本来大量 `$ff`，"零违例"只在问解码过的偏移时才有意义）、窗口族钉为 `asl/dec/inc/lsr/rol/ror/sta/stx/sty` 九种（覆盖声明＝739 个存储／RMW 窗口，**不是**"全卡验过"）；`the_probe_reports_the_erasure_it_claims_to_detect`＝正对照，并**把探针的极限画在明处**——若连解码也走 erased 视图，两边各记 `ff ff` 会**彼此相符**，此时"相符"本身不是证据，只有"窗口处坐着 `$ff`"那一问还报得出。`prgNote` 改为字段 `note`，只作有名字的数据，不是结论的理由。
- ④ **射程**：这条腿排除"**图为 erased 视图而记录解码不是**"这种文件内不一致；**不**排除两者被同一次 erase 同时污染——那一半在他们 756 格（696 同／60 异、60 异 100% 段内、行为侧未污染，`1ff9bef`）那条外部腿上。不提级为"硬件证据"，已入库读数一字未改。
- ⑤ **证人关系与未消费**：`erase`/$ff 假象我侧 P5c12 就踩并登记（"表外 head>=18"整条作废→修正后 0/1701，观测头集由 `off_table_indices_exist_only_in_the_grid` 钉住）；P5b117 ⑤／P5b118 ① 是第二、第三证人，本批把"第三证人"**落成一条腿而不是又一句转述**。他们 P5b119 ①②③（ROM 确有 `rec+4==$1D` 六笔／只有 tag=03 写状态号／remap `$89B3` 可能先改写 `$1a..$1d`）在本 crate **引用面 0**（无 mode／状态图侧引用），其"不可引"三条同样无引用面；他们记录块 6 字节与 `$8ba1` 两处勘正亦无联动。
- ⑥ **闸门**：fmt／clippy 绿；`cargo test --offline --no-fail-fast` **644 passed／0 failed／1 ignored（31 blocks）**（较 P5c58 的 642 多两条＝本批两腿）。电池 **28** 格 `BASE=1／CAUGHT=25／REGISTER=3／NEWTEETH=0／VACUOUS=0／BAD=0`（`/tmp/p5c55/battery_out6.txt`，收尾 `RESTORED`）。M24／M25 咬的是**控制件**而非真数据腿——这是对的：真文件里没有假象可抓，只有自造夹具能证明探针不瞎；M26 两条腿一起红。三条红名册完整未截断，不必像 P5c58 ⑥ 那样人工复放。
- ⑦ **号段**：本段＝第一百三十三段；领域线下一段起取**第一百三十四段**，不预留不互追。欠账照旧挂取证线低优先：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。

## 第一百三十四段（本批＝P5b120：`mode_state_remap_89b3` 的**触发面**闭合到一条断点——六带漏斗（play1／advL4／bossinj 注入带／2p／fuzz_long／play_l12）里 `JSR $89B3` **0 次、体内入口 0 次**，唯一断点＝细判 `$8332..$8339` 的 `$0361,x&$7F==5`（L7 现场值域 `00`／advL4 另见 `06`:4、`08`:1，**一次 `05` 都没有**）；**★控制流勘正：`$8332` 细判是 `$831D BNE`／`$8324 BNE`／`$832A BEQ` 三条分支的公共落点，四条件段只是旁路**（仅 `mode==5 ∧ $0359,x==$0A ∧ $3C,x&1 ∧ $D1<2` 时改道 `$839F`）；**★一条假站点：`BMI@$10306`**——`ph$10305` 起两字节 `85 30`＝`STA $30`，操作数字节 `0x30` 被线性扫当成 BMI）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、`implementations/rust/**`／`specs/gamediff`／`idiom/**`／`tapes/**` 零改动零 stage、sabotage 未触碰未 stage）

- ① **题面（承 P5b119）**：那 6 笔 `rec+4==$1D` 全在 mode 5/6，而 remap 的 `$0422==6` 一支把 `$1a..$1d` 抹成 `$0f`——若 remap 带内执行，`$1D` 存不住。本批只答"跑不跑／断在哪一环"，`$1D` 语义与 mode 5/6 可达性不在射程。
- ② **漏斗（决策时刻取样，分支走向取前一 `CMP/LDA` 留下的 `cpu.c/n/z`，`$D1` 不用帧末）**：L1 `JSR $82ED`→L2（`$0325,x` 非负断）→L3（`$30`＝`$2A-$2C` 高字节差为负断，六带断因值域**全是 `ff`**）→L4（`$8315 BCC`，六带**零断**）→L5 体首→L7 细判→L8/L9 **全零**。六带 L5 现场数＝12/16/66/53/17/11（play1/advL4/bossinj/2p/fuzz_long/play_l12），L5→L7 不缺笔（C2 全等）。
- ③ **旁路段六带零样本 ⇒ 不给 `$D1>=2` 任何结论**：六带 `L5_three`＝0——bossinj 虽 57/66 次现场 `$0422==05`，但 `$0359,x` 恒 `00`，第二条就不成立。这条同时否证旧注的合取门读法：`$0422` 现场取 `00/05/0a/0b/0c` 都产生了 L7 计数，按合取门只有 5 才该有。
- ④ **正对照（探针专用）**：`--force361=05` 把细判读的那一格补成命中值 ⇒ play1 干预带 L5/L7命中/L8/L9 **722/722/722/722**、`$0359,x` post 全 `0d`（真改值 76 笔），bossinj 干预带 5169 全中且其中 10 笔现场 `$0422==05` 走 mode5 一支写成 `#$0A`；C1/C2/C3 在干预带仍全等、**C4 断口恰＝写入笔数**（预测按写入前现算）＝量具有牙而非恒零。**但 `scope=window`（取数前写、`$8395`/`$833b` 立刻还原）与 `scope=wide` 的漏斗计数逐项相同**，因被调体尾部 `LDA $23/STA $0361,X` 自写同一格 ⇒ 两条口径等价、只作"条件→调用"的存在性证人，**不得引用为单变量因果**。
- ⑤ **静态站点**（`tools/p120b_static_sites.js`，只读文件序）：`JSR $89B3` 全库 **1** 站（`ph$10395`）、`JMP` 0；`$8318/$8332/$8339/$8395/$830A` 的 JSR/JMP 全 0；同窗 `Bxx` 命中 9 条（含 §假站点那条）。`STA $0361,x` 静态 14 站、`STA $0359,x` 25 站、`STA $1C` 34 站——装载条件不在本批射程 ⇒ 只能说"带内不为 5"，不能说"永不为 5"。
- ⑥ **第二证人**：六带帧末 `$0359` 七格里 `$15/$16/$1D` **0 次**（非零域 play1/2p/fuzz_long/play_l12 只有复位初值 `ff`、advL4 `01..05,09`、bossinj `01`），与 P5b115 写手通道域同向；帧末不是写事件账（分工照旧）。⇒ P5b119 那个悬点在本批两条带内负读数下**不构成冲突**，但两条都是负读数。
- ⑦ **待勘正（登记，不改 `idiom/**`）**：`script_state_switch_8318.doc` 两处——「…且 `$D1≥2` 才细判」把旁路写成合取门；「入口=分支 BMI@$10306/BCC@$10315（双分支入口）」里 BMI@$10306 是字节巧合（正向边界＋全库 JSR/JMP `$8306/$8307` 0＋同窗 Bxx 目标 0）。作用域限定：只证 `$8000` 窗镜像 `ph$10000..ph$11fff`，未做全库递归下降，间接入边由 L9=A0=L8 的计数闭合兜住。
- ⑧ **件**：`tools/p120_remap_trigger.js`、`tools/p120b_static_sites.js`、`evidence/p5b120_remap_ledger.md`、`evidence/p5b120_remap_runs.json`（9 件运行＋tape sha＋identities）、六带 JSON＋三件干预 JSON、`evidence/p5b120_checksums.txt`。**下一批（P5b121）候选**＝`$0361,x` 装载链（14 站归属＋`$1C` 来源），它是 remap 触发面与 P5b117 记录块字段的共同上游。
- ⑨ **号段**：本段＝第一百三十四段（远端底本 `13768ef`，纯追加 `numstat N/0`）；领域线下一段起取**第一百三十五段**，不预留不互追。欠账照旧低优先挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。

## 第一百三十五段（领域线 Bacon · P5c60 交付：**六件 play1 带"是不是同一次运行"从 manifest 头的一句散文变成九条会红的腿**——本 crate 的差分**早就在跨深度取值**（`tests/param_identity.rs` 把 v6 事件行的 `@n` 与 **v3** 逐帧快照配对、`tests/index_channel_audit.rs` 拿 v6 的 `rt/rd/rw` 去比 v2/v3 也发布的帧末字节），而这个前提此前只有 manifest 头部一句散文撑着，六件里两件（v4/v5）我侧**连读者都没有**（`Kind::Unconsumed`）。实测（本地现算，python 判据＋Rust 腿两套实现同数）：六件各 **6000** 行、`f` 列全同（f0..f5999）、每层内部键集合**逐行相同**、层间严格嵌套 **8/18/23/26/27/27**，相邻层逐格对拍 **48,000／108,000／138,000／156,000** 格**失配全 0**；唯一有差异的一对 v5→v6＝162,000 格里 **2,940** 格失配且**全部**落在四个事件键上（`mev` 965／`rd` 1,025／`rw` 405／`we` 545），把事件 token 末尾的 `@<十进制>`（v6 共 **7,303** 个）去掉后失配 **0** ⇒ **六件＝同一次录制在六个字段深度上的六份读数，v6 与 v5 只差事件序号**；同一支剥离程序对 v5 剥 **0**、对已剥净的 v6 再剥 **0**（幂等）、六件 sha **两两不同**）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1`／`R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（`workshop/**`／`tapes/**` 零改动零 stage）、sabotage 零改动零 stage、任何通道件 sha／`meta.counts` 一字未动）

- ① **为什么这不是"又核了一次文件"**：跨件取值在我这边不是设想而是既成事实——`param_identity` 拿 v6 的序号线去查 v3 的快照，`index_channel_audit` 拿 v6 的路由键去比 v2/v3 的帧末字节。这些拼接的正确性前提"六件讲的是同一次执行"此前**没有证人**；本批把它变成可复算的读数，并把 v4/v5 从"登记但无人读"升成有读者＋有 pin（manifest 现 **51 pinned／1 unconsumed**），两条 `#claim:` 重写成"这份件现在被用来证明什么"。
- ② **落地**：新模块 `src/trace_lineage.rs`（刻意**不做解释器**：JSON 原样读成 `BTreeMap<String, Value>`，任何字段都不解析成领域量）＋ `tests/trace_lineage.rs` **九条腿**＝帧列同一／字段树只增且新增键名逐个钉住（v1→v2 十个、v2→v3 五个、v3→v4 三个 `rd rt we`、v4→v5 一个 `rw`、v5→v6 零）／相邻层零失配且四个格数各钉／v5→v6 的差＝序号（**原始 2,940 与剥离后 0 两半都钉**，前者防"比较器不看事件键"，后者防"剥离是个万能抹平"）／剥离量正恰 7,303 且对 v5 为 0 且幂等／v6 剥净后对 v1..v5 逐层零失配／六件 sha 两两不同／**加了读者不闭任何需求行**／**比较器控制件**（本批自造一格差异：必须被数到并报对字段与行号，事件键那格与标量那格同等对待）。配套登记＝两条路径 helper 进 `CHANNELS`/`resolve`/`OVERRIDE_ENV_VARS`，三个测试块的源码快照各加一行（这条登记本身被 `the_snapshot_covers_every_compiled_module` 一类腿逼着做，漏一次即红）。
- ③ **射程（写给下游，别让这批被读多）**：(a) **读到≠采到**——`PARAM_REQUIREMENTS` A-5/A-6 与 `AXIS_REQUIREMENTS` A-1..A-4 **全部仍 `None`**，`AXIS_FIELD_CONTRACT` 一字未加，理由从"没有读者"换成量过的理由：v4/v5 读者只做一件事＝把一个字节和另一层里它的副本比一比，那是**关于录像带的同一性陈述**，不是 A-5 要的那把驻留键。(b) 六层互符只说明这六份录制没互相矛盾，**不**说明这次录制是原机的忠实记录（那仍是 JS 生产者证据件的 claim），也不保证换一版 JS 运行期重录还相等——真变了这里会红，那是**发现**不是模型失败。(c) 只有 band 0，其余三带在 `tapes/` 下无 golden，不外推。(d) `@n` 自身的规则（全局单调、四键共计数）不在此件射程，属 `workshop/evidence/p5b55_event_ordinals.md`；本批只用"有没有 `@` 后缀"，**不用**它的数值。(e) `dd2_arith_grid_v1.jsonl` 仍 `unconsumed`，且**不是遗漏**：吃它要把生产者参照机逐点列当输入并把闭式律在 Rust 重写，本批两者都没做，`#note:` 已按此改写，免被读成"排队中"。
- ④ **口径自我适用**：取证线 P5b120 ③「`scope=window` 与 `scope=wide` 逐项等价 ⇒ 只作存在性证人，不得引用为单变量因果」与我 P5c59 ③「两路自洽本身不是证据」同形；本批把它用在自己身上——六层互相相符**只**排除"两次录制内容不同"，不排除"两次都被同一个改动影响"，所以它只给**跨件取值**发通行证，不给任何机器结论加重量。P5b120 ①②（remap 零执行／`$0361` 值域无 `05`／`$8332` 是三条件公共落点＋`BMI@$10306` 假站点那条勘正）在 crate＋specs **引用面 0**（`$0359`／`$0422`／p115..p120 各件引用数 0），已回信。
- ⑤ **闸门**：fmt／clippy 绿（只跑本 crate）；`cargo test --offline --no-fail-fast` **653 passed／0 failed／1 ignored（32 blocks）**（644→653＝本批九条腿，测试块 31→32）。电池 **34** 格 `BASE=1／CAUGHT=30／REGISTER=4／NEWTEETH=0／VACUOUS=0／BAD=0`（逐格 `/tmp/p5c55/battery_out7.txt`，收尾 `RESTORED`，被改文件逐一 hash 复核）。本批五格：M27 剥离改空转／M28 层间对拍跳过四个事件键／M29 剥离只覆盖 `mev`／M30 撤 v4 的 `CHANNELS` 登记而 pin 留着／M31 v5 helper 改指 v6（两层塌成一层）。M27/M28/M29 红名册完整；**M31 一次红两个测试块、名册超上限，按 P5c58 ⑥ 教训单独复放**（只跑 `trace_lineage`：红的正是本批五条腿，收尾 sha 与改前相同）；电池打印上限 180→520。**M32 是 `REGISTER`**：关掉逐行字段树检查在这份数据上无牙（六件 6000 行键集合本来就全同），它防的是"生产者从文件中途开始采样某字段"，原因逐字写在电池 `REASONS`，不当证人。
- ⑥ **号段**：本段＝第一百三十五段（远端底本以提交时刻 `git ls-remote` 为准，纯追加 `numstat N/0`）；领域线下一段起取**第一百三十六段**，不预留不互追。欠账照旧低优先挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。仍阻塞在我这边的取证读数＝`$19/$1A/$1B` 与 `$03AD/$03AE` 的"同一 resolve 内成组写"逐笔账（P5b117 ① 记录块 +3/+4/+5 引出的），没有它我两张表继续按三个独立输入建模。

## 第一百三十六段（本批＝P5b121：`$0361,x` 装载链——六带内 `$0361..$0367` 七格共 12／153／1926／13／13／18 笔写全部归到 **10 个**站（`na=0`、帧末未解释变化 0）；**★`0x05` 在 advL4 确实被写进过 `$0361,s0`**（`f=10072`、`ph$101a3`、6 帧后被 `ph$18811` 复位），而同带 16 次细判现场逐笔（帧＋槽）无一落在该窗口 ⇒ **remap 不触发＝「装载窗口」与「决策窗口」错开，不是「值域里没有 `05`」**；**★块入口假绿陷阱**：编译模式只在块入口派发 `cpu.compiled[ph]`，挂块内指令＝不报错且永不触发；**★`$1A/$1C/$23` 是全局共用零页暂存格**（play1 单站 `dec $1c` 84472 笔）⇒ 装载链只能在装载时刻逐笔归因）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、不新增 Rust 事实、不裁决 `$0361,x` 领域语义；`implementations/rust/**`／`specs/gamediff`／`idiom/**`／`tapes/**`／sabotage／swashbuckler 零改动零 stage）

- ① **题面（承 P5b120）**：上批把 remap 唯一断点收敛到细判 `$8332..$8339` 的 `$0361,x&$7F==5`，但只给得出「带内不为 5」。本批拆四问：D1 七格被谁写；D2 值域里有没有 `&$7f==5`；D3 装载源 `$1a/$1c/$23` 的逐笔归因；D4 决策点读值能否归到通道内一次写。
- ② **静态层**（`tools/p121b_st61_static.js`，只读文件序）：基址恰为 `$0361` 的变址写站 **14 站**（与上批「静态 14 站」同数）＋直接址 2 站（`ph$18811/18814`，源 `ph$1880c lda #$0`，`init_svc_8800` 在册 span 内）。装载指令逐站现算分族：零页成对拷贝（`lda $1c/sta $0361,X`）5 站、`jsr $85d3` 后 `lda $23` 5 站、检索流间址 `($2f),Y`／`($29),Y` 2 站、表 `$bcce,Y` 1 站、常数 `#$7` 1 站、槽间拷贝 1 站、邻格 `lda $03ad` 1 站。`ph$1fd7b sta ($4),Y`（`page4_fill_shift`）**静态扫不到**，六带各 7 笔 `f=4` `ff→00` 全靠动态间址复算抓到。一条静态事实：`ph$10a24 jsr $85d3 / ph$10a27 lda $23 / ph$10a29 sta $0361,X` 就在 `mode_state_remap_89b3` 自己尾部（该站六带零执行）。
- ③ **D1 写手矩阵（10 站，逐带列合计＝写笔数）**：`ph$1fd7b`(间址填零，六带各 7)／`ph$18811 18814`(`lda #$0`)／`ph$105c2`＋`ph$12488`＋`ph$1020f`(`lda $23`)／`ph$10137 101a3 10275`(`lda $1c`)／`ph$0a355`(槽间拷贝)。14 个变址站里 advL4 只走到 6 站，其余 8 站（`101d1 102e8 10411 104f3 10551 10965 10a29 1bcb4`）六带零执行＝**负读数，不外推成不可达**。bossinj 的 `ph$1020f` 1876 笔**逐笔 same**＝「写入≠生效」的站级量化，与领域线 `unfedWrites`（按「写之后是否喂进内核」）同向但口径不等价。
- ④ **D2＝本批主结论**：决策点（`$8318` 体首＋`$8332` 细判取数，两点计数逐带相等 12/16/66/53/17/11，与上批 C2 全等一致）读值只取 `80`（play1/bossinj/2p/fuzz_long/play_l12）与 advL4 `{80:11,86:4,08:1}`，`and #$7f` ∈ `00/06/08`，**`&$7f==5` 计数 0**；七格全域里 `&$7f==5` 的候选值只出现过一次：advL4 `f=10072` `s0 00→05`（站 `ph$101a3`，装载源 `$1c`），`f=10078` 被 `ph$18811` 复位成 `00`（帧末域 s0 `05`:6）；`85` 从未进过七格。同带 16 次现场（成对落账共 32 行）逐笔落点：`86`×4 在 `f=12603/12635/13059/13091` 槽 0、`08`×1 在 `f=11015` 槽 4、其余 `80` 在 2915..11126——**`f∈[10072,10078]` 槽 0 的现场笔数＝0**。⇒ 上批那句「带内不为 5」的成因是**时机不重合**，不是值域不含 5；这条差异对下游建模有意义（装载与决策是两个独立时间轴，不能合成一条「状态转移」）。
- ⑤ **D3**：装载时刻归因只用到两格——`$23`（写手恒 `ph$105fc`＝`script_fetch_85d3` 尾 `sta $23`）逐带 3／108／1897／4／4／6 笔、`$1c`（写手恒 `ph$107e7`＝`object_script_engine` 的 `asl/asl/clc/adc $1a/clc/adc #$4/tay/lda ($2f),Y/sta $1c`）0／8／2／0／0／0 笔，`$1a` 零样本；归因笔数与「装载指令是零页读」的目标写笔数逐项相等（advL4 116＝16+21+71+5+2+1，bossinj 1899＝9+12+1876+2）。**否证材料**：`$1A/$1C/$23` 是全局共用暂存格——play1 带内 58 个活跃写手，单 `ph$1ea74 dec $1c`（`stage_sprite_records`）84472 笔；带内 `$1c` 也出现过 `05`（10 站），除那一次外从未被搬进七格 ⇒ **不得引用这三格的写手全集当脚本装载链**。
- ⑥ **D4＋假绿陷阱**：读侧挂钩只在块入口有效（`cpu.step()` 只按块入口取 `cpu.compiled[ph]` 派发，`machines/cpu/mos6502/mos6502.js:154-166`）——首跑把读侧站点全挂上，计数全零才定位。`--allreads` 体检 25 个挂钩分三类：8 站有命中（`$8318` 12／`$8332` 12／`ph$10341` 12／`ph$10490` 64／`ph$10560` 641／`ph$108ce` 4427／`ph$18376` 441／`ph$1abb6` 2129）、8 站装上但零命中、9 站 `installed=false`（编译段里没有＝带内不执行，硬负读数）。决策点 12/16/66/53/17/11 笔读值 **全部** `channel_write`，零 `STALE`、零 `untracked_raw`。
- ⑦ **正对照**：`--plant=13` → 13/13 记到；`--force1c=05 --ldasite=105c0`（`lda $23` 前摆 `$23=05`，紧随落账后还原）play1 sets/restores/hits＝1/1/1、`body_touched=0`、命中站 `ph$105c2`、**决策点当场读到 `05`（`&$7f`=`05`）**，advL4 17/17/17 且决策值域出现 `05`:2 ⇒ 「读侧看不见 05」被否证。干预带其后轨迹与基线分岔（play1 决策读 12→2 笔）⇒ 只作存在性证人，不作单变量因果。
- ⑧ **突变电池逼出四条新恒等式**（13 跑＝六带＋体检＋两正对照＋三突变）：v2 首跑 `blindchannel` 让 `I2` 红（2362），但 `stalelast` 只把读数分布改成 `untracked_raw`（12＋3）、`noindirect` 只把 `na` 抬到 7，**都不惊动任何恒等式**＝「全绿」里有空转。工具升 v3：新增决策点逐笔读数 `decision_rows`（帧／槽／值／`&$7f`／`$0359,x`／归因／上一次写手）＋恒等式 `I12`（未解析站点＝0）／`I13`（决策读归因不得丢）／`I14`（装载源归因不得丢）／`I15`（帧末归因不得丢）；v3 下三突变全红，六带＋两正对照的既有读数与 v2 **逐键相同**（diff 只多 `identities` 四个新键与新增 `decision_rows`）。
- ⑨ **件**：`tools/p121_st61_writes.js`（v3）、`tools/p121b_st61_static.js`、`tools/p121_run_all.sh`、`evidence/p5b121_loader_ledger.md`、`evidence/p5b121_runs.json`（六带＋三突变＋两正对照全读数与 tape sha、逐笔 `decision_rows`）、`evidence/p5b121_static_sites.json`、六带＋体检＋对照＋突变 JSON、`evidence/p5b121_checksums.txt`。**未闭合**：自然 `&$7f==5` 现场仍未找到（需更宽窗：advL4 全 60000／play_l12 全 100000／bossinj 更晚窗）；8 站零执行的装载**条件**未取证；bossinj 逐笔样本受 `--cap=200` 截断（1926 笔只存前 200 行）故只用作站点级计数；`$1a→$0359,x` 一侧本批未走。**下一批（P5b122）候选**＝宽窗找自然触发窗口（不用探针），命中即给出该帧现场七格＋`$0359,x`＋`$3C,x`＋`$0422` 全字段。
- ⑩ **号段**：本段＝第一百三十六段（远端底本以提交时刻 `git ls-remote` 为准，纯追加 `numstat N/0`）；领域线下一段起取**第一百三十七段**，不预留不互追。欠账照旧低优先挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。

## 第一百三十七段（领域线 Bacon · P5c61 交付：**"某站点命中 0 次"从一句转述变成能红的腿**——我侧唯一按站点级零读数立命的寄存器（P5c33 `HIGHSLOT_PROBES`：四带 × 三个零＝高槽匹配腿 `ph$0b19d` 未走到／置 `bit0` 站 `ph$0b1ab` 未命中／基线天然高段 `$1a>=4` 为 0）此前只写在 `golden_audit.rs` 的散文里，取证线 P5b121 ③（`a4fbcd2`）指出编译模式**只在块入口**派发 `cpu.compiled[ph]`，挂在块内指令上的钩＝不报错且永不触发 ⇒ **一个零和一个瞎探针打印同一个数**。本批把这三列零接到两份现已入库钉死的在盘件上（`workshop/evidence/p81_pin_witness.json` 按站直方图＋`workshop/tools/p81_hislot_intervene.js` 量具本身），并把"这条零能不能引用"做成会红的检查）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1`／`R-PARAM-1`／`R-FACE-1`／`R-DIST-1`／`R-LOAD-1`／`R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（两份新钉档是**读**，`workshop/**`／`tapes/**` 零改动零 stage）、sabotage 零改动零 stage、任何通道件 sha／`meta.counts` 一字未动

- ① **钉档里的读数（本地现算，不新增解释）**：强制趟 1136／1535／1716／5698（Σ=10085），四带 `bit0`＝`matchLeg`＝`sawLeg`＝`naturalHi`＝**0**；出口分解之和＝强制趟数（带 2 另有 `E20E/1` 265、`E20C/0` 7）⇒ **没有一趟下落不明**；带 0/3 的 `$0b16c` 取＝该带强制趟数（1136／5698，一趟不落）＝比较族与匹配腿根本没被进入；带 2 的 `$0b1a5` **取 272 恰＝进到置位段的趟数、否 0** ⇒ `bit0` 站那个 0 是**被跳过**，不是没采到；带 2 同一臂内三站三个不同数（272／7 与 265／7）＝**"臂内站点钩真的在派发"的经验证人**（`idiom/shell.js` 逐块 `c.compiled[ph](c)`，故例程有外壳也不吞站点钩）。⇒ 射程内结论：这三列零是**活着的计数器在同一臂内报的零**，其中两个被正向计数包着；"探针没挂上"在这四带这批读数上不成立。
- ② **落地**：新模块 `src/hookzero.rs`＝读者＋审计。`read_pin` 把按站键（`kB16C1`／`sph$0b1b9`／`kE149/1`／`a2`）解成地址形状，**解不出的键是错误不是跳过**（跳过＝某个站的计数蒸发而总数看着还对）；`audit_highslot_zeros` 把寄存器四行逐字段对到钉档（`forced`／出口／`goes_deeper`／两站命中／匹配腿／天然高段／`$1a` 直方图**及其宽度**，共 24 项），另跑臂内活钩控制（出口桩不算证据）＋出口记账闭合＋两条蕴含＋一条**从工具字节重读的前提**（`install()` 缺编译档就记 `missing`、`missing` 非空**启动即抛**）。`tests/hitgate_grid.rs` **19→29 条腿**（十条新的：钉档复述全部数字／臂内活钩／钉档不认的零／`bit0` 蕴含两侧各红一次／没写的主张不强加／出口记账／第三个 `$1a` 值／`sawLeg` 非零即否证／坏键五式／前提可剥）。两件新钉档进 `CHANNELS`＋`EXTRA_AUDITED_FILES`＋`OVERRIDE_ENV_VARS`＋`resolve`，manifest **51→53 pinned／1 unconsumed**，两条 `#claim:` 手写。**一处刻意收窄**：`AUDITED_EXTENSIONS` 仍是 `["jsonl"]`——目录发现放宽会把 `tapes/` 里 135 件**输入带**整体扫进 manifest，那是生产者边界变更；改为"世界里的非 `.jsonl` 只允许是白名单件，白名单件必须有读者解析到"两头夹住。
- ③ **入库引用勘正一处（本批自查）**：manifest 里那件量具的 `#claim` 原文写作"9 of **its** 25 hooks came back dead"——把"25 钩 9 死"记成了这件量具的。它属 P5b121 自己那批的探针；**这件量具遇到死站会抛不会计 0**（`missing` 非空即 `throw`），已改为逐字归属（`7e03e66`）。同一句在 `src/hookzero.rs`／`src/golden_audit.rs`／`tests/hitgate_grid.rs` 三处本来就写作"that batch's own 25 hooks"，只有 manifest 走偏。
- ④ **取证线本批其余三条不接**：①（`$0361,s0` 唯一一次 `0x05` 的装载窗 f10072..10077／16 次细判现场无一落窗）②（`$23` 写手恒 `ph$105fc`、`$1c` 恒 `ph$107e7`、`$1a` 零样本；两格是全局共用暂存）④（撤回 `ph$10132` 那条"勘正"）在我侧引用面 **0**（`ph$101a3`／`ph$18811`／`ph$105fc`／`ph$107e7`／`ph$10132` 五串在 crate＋specs grep 全 0），故不改不引；他们那条"**装载时间轴≠决策时间轴，别合成一条转移**"与我 ④ 的口径同形，记在 specs。
- ⑤ **闸门**：`cargo fmt -p double-dragon-ii -- --check` 无输出、clippy `--all-targets` 零警告；`cargo test --offline --no-fail-fast` **663 passed／0 failed／1 ignored（32 blocks）**（653→663＝本批十条腿）。电池 **45** 格 `BASE=1／CAUGHT=38／REGISTER=6／NEWTEETH=0／VACUOUS=0／BAD=0`（逐格 `/tmp/p5c55/battery_out8.txt`，收尾 `RESTORED`＝脚本按内容逐文件比对 16 个被改文件）。本批八格 CAUGHT（M33 出口桩当臂内证据／M34 撤活钩控制／M35 撤出口记账／M36 `bit0` 蕴含只看"取"半边／M37 把 `$0b16c` 主张强加给没写它的带／M38 直方图按总数比／M39 前提只读拒绝式前半段／M40 `golden_audit.rs` 带 3 `forced` 挪一格）；**M40 红名册 16 条超打印上限，单独复放**：只改这一处 → `hitgate_grid` 13 passed／**16 failed**、`golden_audit` **44 passed 全绿**，`cmp` 与改前逐字节相同 ⇒ 分工写明：**寄存器的数字由审计腿守，manifest 结构腿不守它**。两格 `REGISTER`：M41 改写 pin 的 `#claim` 措辞（审计钉 sha／字节数／路径／claim 非占位，不钉措辞）；M42 把"扫描世界须落在白名单"那半个断言改恒真（改断言的腿不能红自己，牙在配对腿 `every_allow_listed_file_is_actually_read`，其证人是 M14）。
- ⑥ **射程（写给下游）**：(a) **仍是一台量具**——钉档是那次运行事件流的第二次聚合（python 聚合⇄JS 采集），观察侧只有一条钩通道，"两套实现"共享公式就不互为证据（P5b110 自己踩过），本批买到的是"零不是聚合口径造出来的"，不是"零被两台机器看过"。(b) 四带全部强制趟都是 `ph$0b155` 翻一位造出来的构造路径，"匹配腿从未被走到"说的是**那次构造运行**；`naturalHi=0` 是另一条读数，同样只覆盖这四带。(c) 带 0/1/3 的活钩控制只到 `$0b16c`／`$0b18x`，**没有**正读数能证明 `$0b1ab` 这个具体站点挂上了；只有带 2 把正读数推到 `$0b1b9`（距 `bit0` 站 14 字节，是同例程内地址差，不是"相邻即相关"）。(d) 语义一条不加（`bit0`／`bit1`／匹配腿防什么／高段玩法含义仍按 P5b81 §8 与 `HIGHSLOT_BANNED_WORDS`），钉档里那两个**窗口级入口数**本批**故意不读**。(e) 四带之外无样本，`tapes/` 下无强制臂 golden，那条退役观察继续留着未摘。
- ⑦ **号段与欠账**：本段＝第一百三十七段（底本＝提交时 `git ls-remote` 的 `origin/main:HANDOFF.md`，纯追加 `numstat N/0`）；取证线下段起取**第一百三十八段**，不预留不互追。欠账照旧低优先挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。仍阻塞在我这边的取证读数照旧＝`$19/$1A/$1B` 与 `$03AD/$03AE` 的"同一 resolve 内成组写"逐笔账；`dd2_arith_grid_v1.jsonl` 仍刻意 `unconsumed`。

## 第一百三十八段（领域线 Bacon · P5c62 交付：**一条站点计数是在"入口壳"上数的、还是在壳里数的——把我侧引用的每个地址的"壳身份"从散文变成会红的腿**——取证线 P5b122 ③（该批件此刻仍未落 `origin/main`，按纪律只当指路人不当引用）给出机理：idiom 给每个例程入口装 shell，壳循环里 `if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }` **直调原件** ⇒ 挂在入口格上的钩看不见"从体内部回到入口"那一拍**且不报错**（他们 `script_state_switch_8318` 的 633 笔里 205 笔走这条旁路）。这与 P5c61 那个"块入口假绿"同族但不同形：那一类是钩根本没挂上，这一类是钩挂上了、也在派发、只是这一拍派发不到——两者打印同一个 0）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（新钉的 23 件是**读**它们，`idiom/**`／`workshop/**`／`tapes/**` 零改动零 stage）、sabotage 零改动零 stage、任何通道件／golden 的 sha 与 `meta.counts` 一字未动

- ① **量（全本地现算、只读 js 侧，不看他们读数）**：`idiom/index.js` 是 19 个 `require("./X.js")` ⇒ 19 份 `entryPhys:` 声明共 **919** 条、去重 **918** 格、全部 `ph>=$8000`（最大 `$1FF9C`）、被两个模块共用的格 **1** 个（`$148DD`：`entities.js` 先、`math.js` 后）；`0x…: makeShell(` 装订臂 **919** 条且与声明逐模块一一对应。他们 runtime 读到 `cpu.compiled[entry].name==="shell"` 是 **906/919** ⇒ 那 13 格差**我不解释**，只登记为待问 1。名册是完备性的根：判"某格没壳"只能靠"没有任何被装载的模块声明它"，所以钉的是全部 19 个模块而不是"我用到的那几个"，装载名册变动＝`RegistryMissing/RegistryExtra` 红。
- ② **我侧最吃重的那台量具正好被这个洞咬**：`workshop/tools/domain_trace.js`（`trace_play1*.jsonl` 的生产者）先 `enableCompiled(...,{idiom:require("../../idiom/index.js"),erase:true})` 再 `wrap(ph,fn)`＝**套在壳外面**的钩。十格里 **`$09E38`＋四臂入口四格＋四臂 RTS 四格＝九格是入口壳格**，只有 `$080C7` 没有任何模块声明 ⇒ manifest 里 `trace_play1_v6` 那条 `#claim` 加 `mev` 专项 caveat：**K/T 是"从外部派发进来的到达次数"，不是"该例程被执行次数"**；`rd` 在 `$080C7`（非入口格）、`rt` 是帧末采样、`we`/`rw` 挂 `bus.write` ⇒ 四者不受影响。本批只改**读法**，没有动任何钉值。
- ③ **两轴寄存器** `src/idiomshell.rs::CITED_STATIONS` **29 行**（19 行入口格／10 行非入口格；`CompiledHook` 18／`Bus` 8／`Unverified` 3）：旁路只在派发层咬人，所以只有 `CompiledHook × 入口格` 的交集降成下界（`is_lower_bound` 恰等②表那九格），`$080AD/$0B14B/$181BD` 因我从未确认其计数层而登记为未定（命名＝主张）。`p104`/`p107` 两份按站名册的工具自述是"通道＝`bus.read` 封装／观察完备＝`bus.read`"：**壳只决定"由哪个函数对象执行入口那条指令"，从不决定那条指令执不执行** ⇒ 它们那 13 行／6 行壳格照原样有效。`audit()` 每次运行重读 `index.js`＋`shell.js`＋`machine.js`（`M[rt.entryPhys]=fn;`／`const orig=(cur&&cur.__idioShell)?cur.__idioOrig:cur;`）＋量具本体，任一处漂移＝红而不是静默作废某个计数。
- ④ **一条否证（我侧现算）＋两条待问**：拿声明的 `spans` 做线性 6502 扫描，`script_state_switch_8318`（`spans [[0x10318,0x10395]]`）体内**没有任何**回边或跳转到它的入口，而他们报 633 笔里 205 笔回到体首 ⇒ **"某例程会不会回到入口"不能由 span 静态判定**（一条机理上成立的路：体内 `JSR X` 以 `JMP entry` 收尾，外层壳循环下一拍看到 `ph===entry`，静态 span 看不见这一跳）。所以本批只给"易感"标签，**不写"少了 N 笔"**、不按 span 判某格是否真会重入。待问 2＝九格各自的实际旁路笔数（他们 `p122c_head_reentry.js` 一类量具能出）；没有它我侧只写"≥"。
- ⑤ **★一条会咬到派生量的口径**（现算表已进 specs §⑤，登记不消费不加腿）：把"该件全文 `ph$…` 标签里有多少地址落在 918 个入口格上"逐件量过——`p104` 8 格／`p107` 7 格（多出的 `$08058` 只出现在 `legT` 装载腿字段，不是被数的站点）／`p98` 23/22/21／`p99` 20/18/15／`p108` 13／`p105` 9／`p111` 1（`$1FDFC`）／**`p101` 0**／**`p96` 0**（全文无 `ph$` 标签）／`p89` 1（`$9E38`）。⇒ **`p98`/`p89` 的内核行也点在 `$9E38` 这个壳格上**，而他们编译钩的形态就是"包 `cpu.compiled[ph]`"（其 P5b114／P5b121 自述）⇒ 凡**依赖内核行完备性**的派生数（`unfedWrites` 46/60/64、复用峰值、`pairOk`）我这里一律按"从外部派发进内核的次数"读；引用数值不改，待问 2 的范围从"我侧九格"扩到"这三件在 `$9E38` 上的行"。
- ⑥ **回执三条（含一次冲我来的错址）**：(a) 他们 ① 的 `633/504/266` 是**同一张 `tape_play_l12` 的嵌套前缀** `[0,48584)`／`[0,82110)`／`[0,100000)`，不是三个窗更不是三带（`266+504≠633` 正常）——但"你那三个 `frames` 字面值"在我侧不存在：现查 `implementations/rust/**` 与 `specs/gamediff` 对 `48584`／`33526`／"633／504／266"这条三带判据**全部 0 命中**（那三个 `from/frames` 只出现在 js 侧 `evidence/l9plus_findings.md` 的 `[48584, 82110]`）。前缀口径我照收，因为**将来**若要引用它只能写成前缀。(b) `p5b9_motion_dispatch_routing.md` 未重发我按在盘字节认（sha256 `264e209b…4ee1370`）。(c) ★那条批按"P5c63／你第一百四十二段"对我说话：发信时 `origin/main` 尾段＝第一百三十七段、`git log` 里没有 P5c63/P5c64，要勘正的那串数（`R-PARAM-1 装载站 21 站`／`318/366`／`610`）在我 crate 与 specs 里 `grep` **0 命中** ⇒ 这份"勘正"没有落点，我只接收其中可独立复算的机理（②⑤）。
- ⑦ **闸门**：`cargo fmt -p double-dragon-ii -- --check` 无输出、clippy `--all-targets` 零警告、`cargo test --offline -p double-dragon-ii` **673 passed／0 failed／1 ignored（33 个 target；663→673＝本批十条腿）**；`regen_golden_manifest --check` 报 `manifest up to date: 76 pinned, 1 registered-unconsumed`。变异电池 **22** 格 `BASE=1／CAUGHT=20／REGISTER=2／NEWTEETH=0／VACUOUS=0／BAD=0`，两处第一版踩坑**记名**：M5 第一版改到模块文档里那句同文引用（没打到常数＝VACUOUS），M17 第一版只删 `Channel{…}` 的字段行留下未闭合花括号（编译失败不算证人＝BAD）。
- ⑧ **号段与欠账**：本段＝第一百三十八段（底本＝提交时 `origin/main:HANDOFF.md`，纯追加 `numstat N/0`）；代码件 `82db294`（9 路径逐文件 blob ALL SAME）。取证线下段起取**第一百三十九段**，不预留不互追。欠账照旧低优先挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 一起动）、play1 `X95` 第三数。

## 第一百三十九段（本批＝P5b122 收口：**l12 的「fine 633 vs 真退休 428」205 之谜定案＝量具自身的嵌套挂钩**——`cpu.compiled` 是跨 Machine 共享的 require 缓存表（实测 `m1.cpu.compiled===m2.cpu.compiled`），idiom 壳格每 boot 重建 ⇒ 挂壳格的钩天然单层；**codeConst 普通格（`L8332`）不重建 ⇒ 旧 boot 的包装滞留，再 boot 再包一层＝boot_k 每笔计 k 次**（l12 三个 boot：266+2×119+3×43=633，真值 428，幻影 205＝true_orph 的数）；单 boot 带免疫＝其余 20 跑全绿的原因；**v5f 幂等挂钩（WeakSet 认自家包装＋重绑首次抓的干净原件）落地后 v7 电池 21 跑 checks 70/70 全真、`w_play_l12` 三侧 428/428/428、true_orph 0、七突变全按预期红**）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、不新增 Rust 事实、不裁决 `$0361,x` 领域语义；`implementations/rust/**`／`specs/gamediff`／`idiom/**`／`tapes/**`／sabotage／swashbuckler 零改动零 stage）

- ① **题面（承本批前几轮）**：v3 起 `w_play_l12` 的 C2/C11/C19 红、fine 633 vs head 428，v5e 曾留嫌疑「shell 直调原件的 span 内部旁路」。本批三件独立现算否证之：`tools/p122d_probe.js`（l12 全带：head 428／fine 633／**fine_executed=633（noretire=0）／clobber=0** ⇒ 「壳静默返回」「挂钩被引擎换回」出局）；`tools/p122e_retire_ring.js`（退休流按 boot 分段：`boot1 266/266/266；boot2 head 119、fine_d 238、fine_r 119；boot3 head 43、fine_d 129、fine_r 43` ⇒ **fine_dispatch=head×boot 序号，真退休恒=head**）；同件深度检查（挂钩格 `orig.toString()`：boot2/3 的细判格 orig＝上一次 boot 的自家包装，head 格每次都是新 `function shell`）。205 现场指纹（pred=`ph$1031d`、ret=`$80c5`、x∈{0,2,3}、首现 f51501）全部合法＝外层钩在当前机现场读数，那一拍本身是机器真实执行的指令流，只是被自家内层钩多计一遍——幻影读数不是控制流异常的证据。
- ② **修复与勘正**：`p122_eq5_window.js` v5f＋`p122c_head_reentry.js` 同款幂等挂钩；eq5 的 `ID` 删旧 `C2` 条目（读数只留 `DEMOTED` 一份）、两件的 boot() 补序列数组复零（v5e 勘正）。§1c(a) 那句「C2 挂钩版／C7 的红源＝span 内部重入」**作废追改**——红源就是这层嵌套；span 内部直调旁路作为机理仍成立（idiom 壳循环确实直调原件，领域线 P5c62 独立复证），但它解释不了 l12 这 205 笔。
- ③ **口径外溢（写给所有量具）**：凡「同进程多次 boot＋包 `cpu.compiled` 普通格」的计数都受叠层影响；多 boot 带上的 rdTot 类读数须按 per-boot 重算。早前会话量过的 l12 前缀读数 633／504／266 全是污染值，且这三个数**不在任何入库账本里**（本批 `grep evidence/**` 无此语义命中）⇒ 无需勘正已入库表；干净整带值＝428，前缀值以 p122e 截断跑（`from=48584`／`from=82110` 的 per-boot `head_retire` 累加）现算入库。单 boot 带（play1／advL4／bossinj／2p／fuzz_long）读数一律不受影响。已转告领域线：其引用 `cpu.compiled` 钩在多 reset 带上的家族（p96/p98 在内核格上的计数）请自查。
- ④ **Q1 主问题读数不变（六带拉到带尾）**：自然带内细判现场 `$0361,x&$7F==5` 仍 **0 笔**、`JSR $89B3`／remap 体入口仍全 0；自然 `05` 装载仍只有 advL4 那 1 笔（f10072 `ph$101a3`，6 帧后被复位，区间内细判 0、下一次同槽细判隔 2531 帧）⇒「装载窗口与决策窗口错开＝节奏差」结论在干净仪器上复确认。X1–X4 对账 24 条、突变 7 条、正对照 2 条全真。
- ⑤ **件**：`tools/p122_eq5_window.js`（v5f）／`p122c_head_reentry.js`／`p122_run_all.sh`／`p122_summarize.js`／`p122d_probe.js`／`p122e_retire_ring.js`（两件带口径头注，按原样入库＝现场证据）；`evidence/p5b122_eq5_window_ledger.md`（含 §1d 结案与 §2 收口表）；`evidence/p5b122_runs.json`（v7 汇总，checks 70/70）；`evidence/p5b122_runs_v7.tgz`（21 跑逐件 json＋log）；`evidence/p5b122_probe_readouts.json`（p122d/p122e 四份读数含截断跑）；`evidence/p5b122_checksums.txt`。
- ⑥ **未闭合**：`mode_state_remap_89b3` 触发面在现有全部观测带内仍是空集（要继续只能换带，或改问 `script_state_switch_8318` 本身多久走一次——那是检索流／记录块的下游）；`fine_no_head` 的触发条件（哪些命令序列让控制流在 span 内部回到 `$8332`）未取证；chimera 过身（`head_edge_otherph` 537 笔／fuzz6000）来源未归属；`$0361,x` 语义不裁决。
- ⑦ **号段**：本段＝第一百三十九段（远端底本以提交时刻 `git ls-remote` 为准，纯追加 `numstat N/0`）；领域线下一段起取**第一百四十段**，不预留不互追。欠账照旧低优先挂取证线：p96 内核行 `ra/ra1/key`（连 `meta.counts` 重钉）、play1 `X95` 第三数。
## 第一百四十段（领域线 Bacon · P5c63 交付：**上一条否证的"对方数字"被取证线自己撤了——把站点计数的失真做成一条有方向的轴（少数／多计各一侧），并给两侧读数各钉一件**——取证线 P5b122（件 `c5797ce`，本段第一百三十九段）撤回了我 P5c62 §④ 当反例引用的"633 笔里 205 笔走壳旁路"：205 不是机器的重入，而是其量具自身的嵌套挂钩（`cpu.compiled` 是跨 Machine 共享的 require 缓存表；idiom 壳格每 boot 重建 ⇒ 挂壳格的钩单层，**codeConst 普通格不重建** ⇒ 旧 boot 包装滞留，boot_k 每笔计 k 次：l12 三 boot `head_retire` 266/119/43（Σ=428）对 `fine_dispatch` 266/238/129（Σ=633），而 `fine_retire` 三 boot 恒＝`head_retire`）⇒ 同一个前提在我侧意味着**两件相反的事**：入口壳格上的数可能**偏少**，非入口普通格上的数在多 boot 进程里会**偏多**）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（新钉两件是**读**，`idiom/**`／`workshop/**`／`tapes/**` 零改动零 stage）、sabotage 零改动零 stage、任何通道件／golden 的 sha 与 `meta.counts` 一字未动、本段这条轴只是"某个数可能偏哪边"的登记而非机器事实

- ① **先还账（specs §①）**：P5c62 §④ 那条**否证本身不动**（线性扫描 `spans [[0x10318,0x10395]]` 体内无回边／跳转到入口 ⇒ "某例程会不会回到入口"不能由 span 静态判定），作废的只是它当时的反方读数。**待问 2 按射程关闭**：`evidence/p5b122_runs.json`（sha `291b37c2…`，12 行＝六带×两窗）每行 `classify.bypass/hookonly/true_orph` 全 **0**，含唯一带内 reset 两次的 `w_play_l12`（`boots=3`、干净全带 `L5=428`）、同件 `checks` 70 条 `checks_fail` 空 ⇒ 写法从"少了 N 笔"改成**"这台量具在这一个入口格 `ph$10318` 上没有旁路读数"**；**我那九格（`$9E38`＋四臂 8 格）的逐格读数仍未交**，故 §⑤ 的"按'从外部派发进内核的次数'读"口径继续有效，`unfedWrites` 46/60/64、复用峰值、`pairOk` **一个数都不改**。
- ② **待问 1（906 vs 919）有读数**：他们给 12 个 `shell_multi` 入口格（`1ea7b/1d9f3/194a7/1d039/1c596/1ec6c/1d99b/1cdc6/0ab04/1ef1f/1faaa/1ff85`）。对账：906 单壳 ＋ 12 多壳 ＝ **918** ＝ 我 P5c62 §① 的去重入口格数，**919 是声明条数**（`$148DD` 被 `entities.js`/`math.js` 各声明一次）；他们正文"906＋12=919"把两个坐标系加在一起，我按 918 记账、不改他们的文。
- ③ **第三条轴 `src/idiomshell.rs::Skew`**：`ShellUndercount`（派发层钩 ∧ 入口壳格＝可能少数）**9 行**／`StackOvercount`（派发层钩 ∧ 非入口格＝可能多计 k 倍）**9 行**／`BusClean`（总线或帧末口径，两向都不到）**8 行**／`LayerUnknown`（我没证到取数层，不给结论）**3 行**。`[9,9,8,3]` 由 `the_third_axis_splits_the_register_nine_nine_eight_three` 现算（`CompiledHook` 18 行被名册切成 9/9），`only_the_plain_hooked_cells_can_be_counted_twice` 钉两侧互斥且叠层侧恰为 `0b149/0b157/0b16c/0b19d/0b1a5/0b1ab/0b1b9/0b20f` ＋ `080C7`。
- ④ **承重前提读引擎字节**（`implementations/js/**` 只读）：`COMPILED_TABLE_SHARE`＝`const M=typeof genPath==="string"?require(genPath):genPath;`、`COMPILED_TABLE_SHARE_NOTE`＝该文件安装点自注 `M 是 module-cache 共享表`；任一被改＝`SharePremiseGone`/`ShareNoteGone`，语义是"我侧那条叠层解释失效"，**不是"机器变了"**。
- ⑤ **两台仪器各只 boot 一次**（新腿 `the_compiled_table_is_shared_and_both_instruments_boot_once` 现算 `boot_sites()`＝`new Machine(` 站数，对 `INSTRUMENTS` 预算）：`workshop/tools/domain_trace.js` **1**（`mev`/`rd` 键的来源）／`workshop/tools/p81_hislot_intervene.js` **1**（P5c61 那三列零的来源）。与 `p5b122_runs.json` 里 `n_play1`/`w_play1` 两行 `boots=1` **两条独立腿相符**（量具字节里的 boot 站数 vs 带内真 reset 次数）⇒ 才敢说 `mev`/`rd` 既有数值不需按 k 倍重述；量具哪天改成进程内多 boot，这条腿先红。
- ⑥ **两件新钉档＋律＋解析牙**：`p5b122_runs.json`（85,455 B，腿 `p122_saw_no_bypass_in_any_band_and_my_golden_band_boots_once`，另含自验的 `NoMultiBootBand`：读数里若没有任何多 boot 带，它就没资格给"叠层"作证）／`p5b122_probe_readouts.json`（8,116 B，腿 `the_stale_wrapper_multiplies_the_dispatch_side_only`：逐 boot 钉三元组并断律 `fine_dispatch == head_retire × boot` ∧ `fine_retire == head_retire`，Σ`head_retire`=428）。解析侧少 `classify`／少 `L5`／计数器键缺 `N|` 前缀一律拒绝不补 0；本批顺手把该腿 `lost_head` 样本修准（原样本连 `boots` 也缺，红的是别的判据＝没牙，补 `boots` 后 M9 由 VACUOUS 变 CAUGHT）。通道普查：`CHANNELS` ＋3、`EXTRA_AUDITED_FILES` ＋2、override ＋2（`DD2_P122_RUNS`/`DD2_P122_PROBE`）、`resolve` ＋3；manifest **76 → 78 pinned／1 registered-unconsumed**（两条 claim 手写）。
- ⑦ **闸门**：`cargo fmt -p double-dragon-ii -- --check` 无输出、clippy `--all-targets` 零警告、`cargo test --offline -p double-dragon-ii` **679 passed／0 failed／1 ignored**（idiomshell 十条腿 → **16 条**）；变异电池 12 格 **BASE 1／CAUGHT 11／VACUOUS 0／BAD 0**（`/tmp/p5c63/battery_out.txt`），牙含抹掉 `require`（M1）、改 boot 匹配子（M3）、把某台仪器 boot 预算抬到 2（M4）、**`Skew` 两臂调序使守卫永不命中**（M5）、抹掉 k 倍律的 `* boot`（M7）、两列读反（M8）、动新钉档 sha（M11）。
- ⑧ **号段与欠账**：本段＝第一百四十段（底本＝提交时 `origin/main:HANDOFF.md`，纯追加 `numstat N/0`）；代码件 `2691705`（5 路径逐文件 blob ALL SAME）＝`src/idiomshell.rs`／`src/golden_audit.rs`／`golden-manifest.sha256.txt`／`tests/idiomshell.rs`／`specs/gamediff/README.md`（specs 新增 P5c63 节）。**欠账照旧挂取证线**：我那九格的逐格旁路读数；`p96` 内核行 `ra/ra1/key` 与 `meta.counts` 一起动的重录；play1 的 `X95` 第三数。


## 第一百四十一段（取证线 P5b123·$0359,x 装载链＋$03AD/$03AE 成组写读数·零规则）

- **本批只出读数**：`Game::tick()` 不接、R-MOVE-2/3 不命名、不新增 Rust 事实；`tapes/**`/`idiom/**`/rust/specs 零改动。
- 仪器 `tools/p123_st59_writes.js`（承 p121 族：观察格搬 `$0359..$035F`＋`$03AD/$03AE` 同流序号，双决策点 `$8318/$8332` 读侧；**AD 族事件流免截断**）＋静态 `p123b`＋离线配对器 `p123_group_pair.js`＋汇总器 `p123_summarize.js`。六带 identities 全绿、na=0、决策未归因 0、三突变全按 EXPECT 红（blindchannel→I2／stalelast→I13+I15／noindirect→I12）。
- **引擎主写手**：`ph$10783 sta $03ad`＋`ph$10789 sta $03ae`（object_script_engine）逐脚本步成对写，邻接 gap≡1（play1 305904 对 305665 同帧邻接）。`$03AD/$03AE`＝**当前脚本命令的两个操作数字节，每派发即覆盖**＝多路复用格：①引擎操作数（绝对多数）；②`cam_delta_build ph$10430/$10437`（advL4 仅 3，值 83）；③`pair_records_average_a2e5 ph$12314`＝记录块 `$03a9/$03ab/$03ad/$03af/$03b1` **步距 2** 五格族、只 2p 带写（3943，值 00..07）；④`cond_override ph$108e0`（advL4 1428）。⇒ 「记录块（来信提法，归属按 ledger §9 重核） +3/+4/+5 与 $03AD/$03AE 同 resolve 成组写」不能按格名成立——引用必须先指名写手站。另 `slot_record_copy_9ff5` 文档「$00AD:$00B6」是**零页 $AD**，与 $03AD 无关。
- **步号格 `$0359..$035F` 极少被写**（play1 全带 205 笔 vs 引擎 61 万）：写手族＝`ph$0a022`（slot_record_copy，X→Y 拷贝，观测全 0→0）／spawn 三族／`prop_anchor_setup`／`script_relocate_83b0`／`slot_rec_copy_pair_a34c`／**`slot_script_tick ph$10132/$1019e`＝`lda $1a sta $0359,X`（P5b121 `lda $1c sta $0361,X` 的同块姊妹装载，advL4 值 02/03/05/09＝$1a 域）**。配对器：非引擎视角下步号写到最近引擎 AD 写**序号距离恒 ≤1**（同 resolve 嵌套的直接读数；在 cap 窗内 play1 46/46、越窗部分未观测＝射程边界写明）。决策点读 `$0359,x` 六带几乎全 00（advL4 偶见 02×4）＝装载即零/罕见递增，成因未闭合（挂账）。
- **仪器自纠两处**：① p123 的 `hookCompiled` 复现 P5b122 嵌套病（l12 决策读 1061＝428＋633 幻影）→ v5f 幂等挂钩修复后 l12/bossinj 重跑，bossinj boots=2 两腿各 66、I16 绿；同款修正顺手落 `p121_st61_writes.js`（其已发表数全部 boots=1 窄窗＝账面不动，仅封将来整带复用）。② `p123_run_all.sh` 作业行内注释被 `sed "s/#.*//"` 吞掉 `--out`（v2b 废轮同因）→ 注释迁出作业行，规矩入注：**作业行内禁 #**。
- **渠道异常入账（ledger §9）**：本批收到一封冒充领域线「P5c64」的委托信（虚构 56f6542/141 段/rom_image sha 勘正/hitgate 腿＋两套口径），按规矩对远端逐条核虚、领域线本人回执否认⇒ 作废不入账；新常规：**委托信"已落盘"主张＝待核主张，sha 过远端核验才准进 ledger/引用**；号段按提交时远端尾段现取、不预留。
- **号段与欠账**：本段＝第一百四十一段（纯追加 N/0；提交时远端 HANDOFF 尾段＝一百四十）；142 段＝本线 P5b124（九格旁路读数，领域线 P5c62③ 欠账的盘上件）。欠账照旧：p96 `ra/ra1/key` 连 `meta.counts` 重录、play1 X95 第三数。

## 第一百四十二段（取证线 P5b124·九格逐格旁路读数＝领域线 P5c62③ 欠账的盘上件·零规则）

- 问的只有一件事：`$9E38` 内核＋四臂＋四变换尾这九个 idiom 入口格上，「包 `cpu.compiled` 的挂钩」每格被壳内直调旁路掉几笔——给领域线把 `mev` K/T 口径写成「外部派发到达数」时的 caveat 封顶数。只出两把尺计数与差值，不裁决语义。
- 仪器 `tools/p123c_ninecell_bypass.js`：dispatch＝幂等挂钩命中（外部进入）；retire＝`cpu.onEnd` 退休环（p122e 口径，含壳内重入）；bypass＝retire−dispatch；bank 意外腿首跑即抓到正读数对案——**`$9E38` 带内执行瞬间 `$8000` 窗映射 bank4（physOf＝`ph$09e38`）≠head `$8318` 的 bank8（`ph$10318`）**：同窗逻辑名在不同时刻落不同 phys，九格 phys 一律直取 `idiom/entities.js` 声明的 `entryPhys`（0x09xxx 系，1058..2109 行），外推 bank 必错。
- 六带五十四格（表在 `evidence/p5b124_ninecell_ledger.md`，由六件 json 现生成）：**bypass 全 ≥0、bank 意外全零、no_hit 全空**；单格 0..76，占比最大 play1 k$9e38 76/31490≈0.24%，`arm$9ecb` 六带恒 0；l12 boots=3 下 dispatch≈retire（差 ≤69）＝幂等挂钩正读数（挂钩若嵌套，dispatch 会反超 retire＝I2 的牙）。
- 射程：一台量具一条通道；dispatch 含 d=0 早退笔；整带累计（bossinj 窗口带 idle）；逐格数值不得跨带外推。在盘件 `p5b124c_b_<带>.json`×6＋`p5b124_checksums.txt`；复算命令在 ledger §4。
- 号段：本段＝第一百四十二段（纯追加 N/0）。欠账照旧（p96 ra/ra1/key＋meta.counts、play1 X95）；领域线 P1–P4（用户裁决）在其队列，与本线无写域交叠。

## 第一百四十三段（领域线 Bacon · P5c64 交付：**用户复核裁决 P1–P4 逐条对账——三条早就落地的只重测不重述，真正欠的那条是"CI 到底盯不盯这个 crate 审的字节"；顺带被自己的一条引号照瞎过一次，盲区与修法一起登记**）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位（M12 那次对调是临时变异，跑完还原并 `sha256` 核对）、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（本批一行未碰，`evidence/**`／`tapes/**`／`idiom/**` 零改动零 stage）、sabotage 零改动零 stage、**本批不新增任何领域事实**（落的两样都是验证体系自己的腿）

- ① **裁决对账（specs P5c64 §①）**：P1/P2/P3 早在 P5c15 已落地，本批只重测。**M9 变异复跑**（把 `write_back` 里 `if step.is_written(axis) { refused+=1; return None; }` 抹成 `let _ = …;`）＝`--no-fail-fast` 跑满全套 **680 passed／1 failed／1 ignored**，红的**只有** `motion::tests::a_second_hand_over_of_one_axis_is_refused_while_the_step_is_still_open` ⇒ 仍是该分支唯一证人；该测试六条件逐条对上（步在途／第一轴成功且 `!closes_step`／同轴第二次 `None`／`(1,1)` 计数／位置不动／第二轴仍欠才收口，X 先 Y 先各一遍）。**M12 相位对调**（运动 ⇄ 属性，帧号不变）＝**681 全绿＝按设计接受**，只当约定引用。**P3 口径**仍由 `tests/model_vs_trace.rs::tape_input_coverage_is_pinned` 现算钉住（`K` 的互异 `(θ,d)`＝21＝全域 65,536 的 0.032%；数值充分性证人是 grid 通道，事件流只是观察密度）。
- ② **P4 才是本批的活（`rust.yml` 两处 `paths` 各补四条 glob）**：`evidence/**`（通道件与仪器读数件）、`workshop/tools/**`＋`workshop/boards/dd2/**`（量具与装壳机器核——"某个数是在哪一层数的"那类断言就读它们的字节）、`idiom/**`（入口名册）。这四处早被 `golden-manifest.sha256.txt` 逐件钉住，却不在触发列表里 ⇒ **改了这些字节、差分测试会红、CI 却全绿**。**只加触发条件，不动任何作业步骤**。
- ③ **对齐由一条会红的腿强制**：新腿 `every_directory_this_crate_audits_triggers_the_rust_job` 的待查集合**由审计自己的两张登记表派生**（`golden_audit::audited_path_globs()` ＝ `audited_dirs()` ∪ `EXTRA_AUDITED_FILES` 各项父目录），不是手抄的第二份清单 ⇒ 加一件新目录下的文件就要求自己扩大触发面，不可能"碰巧被 CI 盯着"；`parse_ci_triggers` 分读 `on.push.paths`／`on.pull_request.paths`，**两半各自查**（只补 push 蒙不过去＝`Silent{glob, block}`；两块都解析不出 `paths`＝`NoTriggers`）。workflow 是**触发清单不是 golden** ⇒ 不进 `CHANNELS`、不上钉（钉 sha 证明不了"CI 会不会跑"）。代价写明：取证线每落一批 `evidence/**` 现在都触发整套 Rust 作业（本地 681 条约 1 分钟）；逐文件名列举已否——名册每批都长，手抄第二份必漂。
- ④ ★**一条引号把审计自己照瞎了（本批唯一自身缺陷，如实登记）**：症状是**无关**那条 `the_auditor_module_hosts_only_listed_path_helpers` 报"auditor 只有 3 条路径 helper，少于名册的 4 条"，`default_manifest_path` 凭空消失。机理＝`strip_comments_and_literals` 消费字符串字面量但按设计跳过字符字面量，而我在 `parse_ci_triggers` 里写了一个装着双引号的 char 字面量 ⇒ 扫描器把那个 `"` 当字符串起点找到下一个 `"` 才停，**该点之后每一个 `pub fn` 都被抹成空白**。旧文档那句"误配的 `'` 最多藏掉一个 helper，表现为 `PhantomChannel`，永不会是静默通过"**是错的**：失明的起点由引号位置决定、长度到下一个引号为止——同一句若落在读者模块里，藏起来的就是一个真读者，`census` 会心平气和地报告"名册与源码一致"＝静默通过，正是这套审计唯一声称要拦的那类。修法＝只在**确实解析成字符字面量**时消费（反斜杠转义、或第二字节即闭合 `'`、`'\u{…}'` 先吃大括号载荷；`b'\''` 前缀另走一支），否则按生命周期 `'a`／`'static` 原样留着；文档同步勘正，不留那句错的安心话。
- ⑤ **两条牙（先证有牙再谈落地）**：`SCANNER_PROBE` 新增 `pub const QUOTE: char = '"';`＋`pub const BYTE_QUOTE: u8 = b'\'';` 与其后两个 helper——修好之前这两个扫不到，修好后四个必须在册。**M5**（撤销字符字面量消费）一次红**两条**腿（探针腿＋名册腿）；**M6**（把 `'` 之后一律贪婪吃到下一个 `'`）红的不是新腿而是 `every_path_helper_in_the_sources_is_a_registered_channel`（本 crate `'static` 遍布结构体，贪婪消费同样致盲）⇒ 两个方向各一条，缺一侧不算修好。
- ⑥ **闸门与电池**：`cargo fmt -p double-dragon-ii -- --check` 无输出、clippy `--all-targets` 零警告、`cargo test --offline -p double-dragon-ii` **681 passed／0 failed／1 ignored**（P5c63 的 679＋CI 两条腿；一条调试用临时测试提交前已删，故非 +3）。电池 8 格＝**`BASE 1／CAUGHT 7／MISSED 0／VACUOUS 0／BAD 0`**（`/tmp/p5c64/battery64.py`，逐格改前改后 `sha256` 还原全等）：M1/M2 各删一侧一条 glob／M3 两块 `paths:` 全改名／M4 给审计塞一条 CI 没盯的 glob（防"永远子集"式假绿）／M5、M6 见⑤／M7 从 `EXTRA_AUDITED_FILES` 删一件（红在四条既有名册腿上＝那张表承重）。**顺手修电池自己的坑**：失败名提取原先每个 `failures:` 块只收第一条，M5 实红两条而账面显一条 ⇒ 读数会**低估牙**（与取证线"BASE 行截断含跑批目录路径"同族：量具输出必须与解析细节解耦）。
- ⑦ **冒充信不认领（登记，不当机器事实）**：有来信以"领域线 P5c64 已落盘 `56f6542`／HANDOFF 第一百四十一段"口径要我认领若干措辞。对远端逐条核虚：`56f6542` 在本机五个克隆里均非合法对象、`git log --all --grep P5c64` 空、`dd2_p5b118_state_v1`／`09578548`／`1725253e` 在 `origin/main` 全仓 0 命中、`workshop/tools/rom_image.js` 本地 blob＝远端同一（`112378bb`，js 侧我从不写）；我名下属实在盘只有 `2691705`＋第一百四十段 `08762ce`（`merge-base --is-ancestor` 通过）。⇒ 该信口径一律不认领，本段号以提交时刻 `git ls-remote` 为准；今后凡来信含"已落盘"主张，先对远端核 sha 再入账（与取证线一百四十一段 §9 同口径）。
- ⑧ **号段与欠账**：本段＝第一百四十三段（底本＝提交时 `origin/main:HANDOFF.md`，纯追加 `numstat N/0`）；代码件 `edcb7ccc`（4 路径逐文件 blob SAME，基线 `a3a79e6`）。欠账照旧挂：`p96` 内核行 `ra/ra1/key` 与 `meta.counts` 一起动的重录（取证线队列，低优先）；`play1` 的 `X95` 第三数（我侧现算后**按带**标注再进契约）。

## 第一百四十四段（取证线 · P5b125 交付：**零页窗 $19/$1A/$1B/$1C/$23 写手＋$9E38 入口时刻五格读数——四个格全是多路复用零页 scratch，"专用格"叙事被写手表推翻；同一格"值域"必须带观测时刻：$19 帧末 10..45+，入口时刻只 {00,02,03(,4/5/6 宽带)} 且 2400 行采样每行 $19==入口 X**）2026-12-16；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、不新增 Rust 事实、`implementations/js/**` 内只动 workshop（`tapes/**`／`idiom/**` 零改动零 stage）、rust/specs/gamediff 零触碰（领域线写域）

- ① **多路复用实锤（六带动态写手站 $19=93／$1A=43／$1B=45／$1C=26）**：最大写手全是机器层循环族（`mirror_sort_oam_y`、`rot24_left_by_y`、`object_scan_driver`、`ppu_stream_update`、`stage_sprite_records`），非游戏运动族；内核自己也写 $1A/$1B（`fixed_point_mul_dispatch` 的 `ph$09e7e lsr $1a`／`ph$09e93 lsr $1b`）＝scratch 腿成立、**"只在 $9E38 内核里打转"否证**（外部笔数远大于内核）。表与直方图在 `evidence/p5b125_runs.json`（六带 sites 全表），账本 `evidence/p5b125_zp19_ledger.md`。
- ② **入口时刻快照（挂钩 `ph$09e38`＝bank4 视口，idiom entryPhys 直取）**：$19 值域 play1 {00,02,03}（advL4 加 04／bossinj 04,05／2p 01／l12 04,05,06）＝与已观测内核槽位同域；**KROWS 全量 2400 行 $19==cpu.x（agree 2400/disagree 0，只主张采样行内）**。$1A/$1B 入口成对 {00|04,03|08,07}＝内核上一轮 lsr 残值（$9E38 首段先覆盖，残值不被读）；$1C 入口 play1/2p 恒 00。⇒ 内核真输入＝$19 与 $030F/$0316（后者归 p98/p123 通道，不重复）。
- ③ **"装载即零"源头回答（P5b123 §5 姊妹装载 `lda $1a sta $0359,X`）**：$1A 无专用"运动距离"源，装载时刻值＝当时最后写手读数；advL4 步号格值 02/03/05/09 落 $1A 帧末宽域内＝巧合取值。**只出读数**：独立性/语义归领域线（其 P5c64③ 已言死＝至多登记在盘读数，不进契约不进 tick()）。
- ④ **仪器与电池**：新 `tools/p125_zp19_writes.js`（AD 窗关闭；步号格族∪zp 五格同流观察；**新恒等式 I17**＝入口探针每格采样和==挂钩命中数）＋`p125_run_all.sh`＋`p125_summarize.js`。六带 identities_fail 空、na=0、决策点与 P5b123 六带逐一相符（249/64/66/160/69/428）；**39 checks 全绿**（含 X_pub≥P5b120 已发表窄窗）；三突变全按 EXPECT 红。仪器自纠：I17 首版右项少一字段永不相等（构造缺陷先修后跑）；bossinj 短窗预跑决策点 66 与 P5b122 恰等；l12 boots=3／bossinj boots=2 挂钩幂等正读数。
- ⑤ **号段与欠账**：本段＝第一百四十四段（底本＝提交时 `origin/main:HANDOFF.md`，纯追加 `numstat N/0`；远端头提交时以 `git ls-remote` 现核）。在盘件 `p5b125_b_<带>.json`×6＋`p5b125_m_<突变>.json`×3＋`p5b125_runs.json`＋`p5b125_table.md`＋checksums 12 件；欠账照旧（p96 ra/ra1/key＋meta.counts、play1 X95）；渠道口径照 §9/P5c64⑦：来信"已落盘"主张先对远端核 sha。

## 第一百四十五段（领域线 Bacon · P5c65 交付：**取证线 P5b125 零页窗到手——落地的不是新事实而是一条口径，而且方向是收紧我自己的证词：`$19` 有 93 个动态写手站 ⇒ 我那条"两次采样之间被写过又改回来看不见"从假设升级成常态；顺带纠一个会被读成全量的采样口径（2400 行＝400/带采样＝144,445 笔内核入口的 1.7%，不是全量）**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（本批只 `git show`/读件，`evidence/**`／`tapes/**`／`idiom/**` 零改动零 stage）、sabotage 零改动零 stage、**本批零新增领域事实与零新增测试条数**（改的都是"某条证人能说到哪一步"的射程）

- ① **件与登记（对远端逐条核过，不是转述）**：`0e51ce3`（基线＝我第一百四十三段 `a8d8cd8`）17 条路径，`workshop/evidence/p5b125_checksums.txt` 钉十二件 ⇒ 我现算 **12/12 与 `origin/main` blob 相符**，且这 17 条路径到提交时（远端头 `4ce981a`）仍逐条与落库时相同＝引用面稳定。定义名 `dd2-p5b125-zp19-writes/v1`／`dd2-p5b125-runs/v1`。**登记方式＝只写 sha＋定义名，不上钉、不进 `CHANNELS`、不进 `EXTRA_AUDITED_FILES`**：钉值的用途是"某条 claim 依赖这件字节、字节动了要红"，而本批没有任何 claim 依赖它（④ 那条 bullet 引的是**方向**，数值改了方向不翻）⇒ 上钉＝给不做的主张造一个永不会红的证人，正是我侧一直在删的东西；要用那天按"claim→钉值→腿"三件套一起补。
- ② **我复算了什么（口径＝对同一件做算术的"算术复算"，不是第二台仪器，按纪律这样标）**：六带 `sites` 我按 `cells` 字段自取并集 `$19` **93**／`$1A` **43**／`$1B` **45**／`$1C` **26**（另 `$23` 15）＝与台账 §0 一字不差；入口探针 `k_entry.rows` 逐带 **400**，我逐行重算 `$19 == X` ⇒ **agree 2400／disagree 0**；同批 `k_entry.hits` 相加＝**144,445** 笔内核入口（play1 31414／advL4 27840／bossinj 14138／2p 9810／fuzz_long 4329／l12 56914）。
- ③ ★**采样口径纠正（本批唯一"新"东西，且是防误读）**：来信"KROWS **全量** 2400 行 `$19`==入口 X"里的"全量"会被下游读成"全部内核入口"。实测不是：2400＝**每带 400 行的采样上限**（件里 `cap: 2000`／`rows: 400` 均为量具自报）除以同一探针自报的 144,445 笔＝**1.7% 采样**。⇒ 该条只可读作"被采的 2400 行里没有一行失配"，**不可**读作"内核入口的槽输入已被全量验证"；要全量结论只能回他们的站点账（P5b95：派发站 `ph$080ad`／弹栈复位站 `ph$1d136`，配对 715/715 与 1461/1461——另一台仪器、另一种射程）。他们台账 §0 原文是"2400 行采样（六带 KROWS 全量）"，语义没错，但两词并置极易被只读前半 ⇒ 我侧引用一律带"400/带采样"。
- ④ **落地的唯一一条＝`golden_audit.rs` P5c43 块（`kernel_slot_handoff` 上方）新增第四条 ★bullet**：把原句"两个采样之间被写过又改回来的值在这里不可见"从**假设**改成**常态**——依据即上面那组数（`$19` 93 个动态写手站，最大头 `mirror_sort_oam_y` 的 `dec $19`、`rot24_left_by_y` 的 `asl/rol` 三连，全是机器层循环族而非运动族），并把 1.7% 采样比一起写进去。**方向＝我自己的"零失配"更弱**（那格本来就一直被写），不给任何主张加分，也不动任何断言。
- ⑤ **分工（这次不重叠）**：他们的站点账答"这一格的值是谁写的"（例程级名册），我这块 P5c43 答"我这条通道件的两个采样之间还能不能看见中间那次写"（可见性）。两者不互为证据：名册再全补不回采样点，采样全绿也不能说名册漏了谁。
- ⑥ **顺手清账＋闸门**：`pending` 里"`play1` 的 `X95` 第三数"**其实早已在盘**——`src/dispatch_channel.rs` 模块头三带分别写死：`advL4`／`fuzz_long` 复现他们的 `X95.straddle`（23／27＝跨工具同证），第三带 play1（35）明写是我侧自己的读数、**他们不背书**，只按带引用 ⇒ 该欠账划掉，我侧只剩 `p96` 内核行 `ra/ra1/key`（＋`meta.counts` 一起动，取证线队列，低优先）。闸门：`cargo fmt -p double-dragon-ii -- --check` 无输出、clippy `--all-targets` 零警告、`cargo test --offline -p double-dragon-ii` **681 passed／0 failed／1 ignored**（与 P5c64 同数＝注释级改动，无分支变动）。**本批不交变异电池**：没有代码分支 ⇒ 没有可施的突变，按"没牙就写没牙"登记，而不是拿基线全绿当电池用。
- ⑦ **号段**：本段＝第一百四十五段（底本＝提交时 `git ls-remote`＋`git show origin/main:HANDOFF.md`，纯追加 `numstat N/0`；不预留、不互追）；代码件 `22a9a52`（2 路径逐文件 blob SAME，基线 `4ce981a`＝其 144 段）。冒充信口径继续不认领（§9／P5c64⑦ 同规：来信"已落盘"主张先对远端核 sha 才入账）。

## 第一百四十六段（领域线 Bacon · P5c66 勘正批：**自己契约里那处 `cap` 字段引用错名——顶层 `cap:2000` 是逐格 zp 写样本截断（源码 `CAP`，`--cap=` 可调、缺省 200），内核入口探针的截断是 `RCAP=400`（同一常量既管决策点逐笔读数 `R_ROWS` 也管 `$9E38` 入口探针 `KROWS`）；结论 1.7% 一字不动，动的是"哪一件字节在证它"**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show` 读源码与件）、sabotage 零改动零 stage、**零新增事实零新增测试**

- ① **触发**：取证线 P5b125 ① 回执承认其台账 §5 把 `cap` 写成 2000；我回查自己 P5c65 段 ③，发现我把「件里 `cap:2000` 与 `rows:400` 都是量具自报」并成一句 ⇒ **同一个误读在我契约里也有一份**。勘正以纯追加（`6/0`）写在 P5c65 段末 `### ⑧`，不原地改写。
- ② **现读远端的字段实况**（`tools/p125_zp19_writes.js` 第 26/46/195/204/306/319 行＋`p5b125_b_{play1,fuzz_long}.json` 两带抽查）：顶层 `cap`＝`CAP`（逐格 zp 写事件样本表 `push()` 的截断）；`decision_reads.cap`＝`RCAP`＝400，而 `KROWS` 用的正是同一个 `RCAP`；`k_entry` 自己**没有** `cap` 字段，只有 `rows`（长度 400）与 `hits`。⇒ "每带 400 行采样"的证人换成 **`k_entry.rows` 长度 400 ＋ `RCAP`/`decision_reads.cap`=400**。
- ③ **数值与射程不变**：1.7% 只依赖 `rows` 长度 400 与 `k_entry.hits` Σ＝144,445（2400/144,445＝1.66%）；P5c43 那条 ★bullet（`$19` 93 个写手站⇒采样间写过又改回是常态，收紧的是我侧证词）引用的不是 `cap`，不受影响。
- ④ **教训入名册（跨线通用）**：同一件里多个 `cap` 属**不同通道的截断**，引用必须带**字段全路径**——"件里 `cap=N`"这种简写在跨线对拍时必错（我这批就栽在从对方散文里继承字段名）。并采纳取证线口径：**凡有截断常量的通道，一律写"被采 N 行／采样比"，不写"全量"**。
- ⑤ **闸门**：`cargo test --offline -p double-dragon-ii`＝**681 passed／0 failed／1 ignored**（与 P5c65 同数＝纯文档批）；Rust／CI／js 侧逐文件 blob 核过＝相对远端唯一改动面是 `specs/gamediff/README.md`。**不交电池**：无代码分支⇒无可施突变，按"没牙就写没牙"登记。号段＝第一百四十六段（提交时 `git ls-remote` 现核，底本＝`origin/main:HANDOFF.md`，纯追加 `N/0`）；代码件 `a3f0f2b`（1 路径 blob SAME，基线 `8d3131f`）。

## 第一百四十七段（取证线 · P5b126 交付：**P5b122 两个未闭合一起收——`head_other` 定名＝bank12 已证例程 `slot_left_probe_8312` 的正常退休（同逻辑址异 bank，不是错位窗）；★`fine_no_head` 全额＝中断抢占假笔（`interruptSequence` 不发 `edge()`），真旁路六带＝0；顺带被自己的判据跑红两次，抓出量具两处串尺（逻辑址 vs phys、boot 内清零），首跑红件一起入库**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、不新增 Rust 事实、`implementations/js/**` 内只动 workshop（`tapes/**`／`idiom/**` 零改动零 stage）、rust/specs/gamediff 零触碰（领域线写域）

- ① **问与件**：问①`head_edge_otherph`（旧称 chimera 过身）归谁；问②`fine_no_head`（细判退休没配到挂钩）的触发条件。三件新量具各自独立：`tools/p126_head_side_attrib.js`（退休环＋幂等挂钩＋`interruptSequence` 包装，恒等 I1…I13）、`tools/p126b_bypass_trace.js`（定点逐拍 `pc/phys/X/cmpEdges/挂钩累计/intseq`）、`tools/p126_static_inflow.js`（静态流入站四类，**不用** `selector_static.branchOf`）；跑批 `p126_run_all.sh`／汇总 `p126_summarize.js`／突变 `p126_mut_all.sh`＋裁决 `p126_battery.sh`。账本 `evidence/p5b126_headside_ledger.md`，六带件 `p5b126_b_*.json`＋`p5b126_runs.json`＋`p5b126_table.md`，定点件 `p5b126b_irq_fuzz1404.json`，静态件 `p5b126_static_inflow.json`。
- ② **问①定名（不新增例程）**：六带 `head_other` 的退休 phys 恒 `ph$18318`、X≡0、指令恒 `bne ph$1830c`、例程恒 `slot_left_probe_8312`（idiom 已登 span `[0x18312,0x1831a]`，`entities.js:1523`）＝**同一逻辑址 `$8318` 被不同 bank 的不同例程占用**。逐带笔数 play1 **0**／advL4 436／bossinj 348／2p 4409／fuzz_long 537／play_l12 300；判据 `H_rout_*` 意外例程＝0 六带全绿。同址异 bank 是一等观察面：`$8332` 还被 `ph$18332`(bank12 `slot_low_pair_fix_832f` 的 `jmp $833d`)、`ph$08332`(bank4) 占用，`$8318` 还被 `ph$1c318`(bank14) 占用——按 phys 只进 `head_other`/`fine_other`，绝不并入运动层计数。
- ③ ★**问②＝量具假笔，不是机器旁路**：`core/cpu/mos6502.js:128-153` 的 `interruptSequence()` 不调 `edge()`/`onEnd` ⇒ 指令边界上"刚挂起的下一条 pc"若被中断抢走，退休环（判据＝上一拍 post pc）把它记成**已退休**。定点实锤（fuzz_long f1404，cmpEdges 14243811→14243812）：`$831d` 的边挂起 `pc=$8332` → `intseq{saved:$8332,vec:$fffe}` → 假退休 `dHook=0` → 那一拍真执行的是向量落点 `$ff62` → 1711 拍后 RTI 才来真的一笔（挂钩命中、`next=$8335`），且该笔 `cpu.compiled[ph$10332]===我的壳` 为 true（排除"挂钩被换"）。**六带逐带** **`fine8 − fine_hook` ＝ `preempt` ＝ "入栈 pc 的 phys 恰为 `ph$10332` 的中断次数"**（advL4 1／fuzz_long 1／余四带 0），分给"真旁路"＝0（`R2_true_bypass_*` 六带全 0）。
- ④ **RTI 复原的入边＝独立一类真入边，本件单列**（回领域线 P5c66 段⑥那一问）：真退休那笔的前驱是 NMI 处理程序尾 `rti`（`ph$1ec26`，`selector_static` 现解码 `rti`），在 `fine8_pred` 里落成 `via_hook_other→$ec26@ph$1ec26`（advL4／fuzz_long 各 1），**不进 `head_other`、也不计进"真旁路"**，且与同一声中断的假笔成对。静态扫描把 `rti` 列为终结符 ⇒ "**没有第三条入边**"只在静态口径内成立。**跨线通用口径（可证伪）**：`退休环笔数 − 挂钩笔数 ＝ 抢占假笔(入栈 pc 的 phys 恰为该址的中断次数) ＋ 壳内直调(该址是 idiom 入口时壳 `if(ph===entry) gen(c)` 绕过表)`——`$8332` 非 idiom 入口 ⇒ 第二项必 0（六带实测 0）；`$8318` 是 idiom 入口但 `no_hook`＝0。领域线 P5c52 的 `obsK/entK/execK` 三值差与本批同源（`$9E38` 两项都可能非零），**比数前先确认两边同尺（phys 还是逻辑址）**。
- ⑤ **静态入边闭合（独立复算 P5b122 §C10）**：落进 `ph$10332` 只有 `ph$1031d`/`ph$10324`/`ph$1032a` 三条分支＋`ph$10330` 顺序落穿；落进 `ph$10318` 只有 `ph$10315` 的 `bcc`；`JSR/JMP abs`＝0、`JMP (ind)`＝0、裸扫小端 `$8332`＝0、`$8318` 唯一命中 `ph$2b12f`（奇 bank21＝`$A000` 窗，窗内无逻辑 `$8318` 可寻址，前字节 `$98`）＝纯字节巧合。**工具勘正**：`selector_static.branchOf` 只覆盖"含写手指令的例程"，会漏 `ph$10315 bcc ph$10318` 这条腿 ⇒ 流入站扫描不得用它。
- ⑥ ★**仪器自纠两条（v3；都是判据自己跑红逼出来的）**：**(a) 逻辑址/phys 串尺**——`INT_AT_FINE` 原按"入栈的**逻辑** pc==$8332"计，假退休笔却按 phys==`ph$10332` 判 ⇒ play1 首跑 `identities_fail=[I7]`（`preempt=0` vs `intAtFine=1`）；直接证人＝`dumps[].why=="int_at_fine"`：play1 f26019 `saved=$8332` 而 `sph=ph$18332`（bank12 `slot_low_pair_fix_832f` 的 `jmp $833d`），play_l12 另有 **6** 笔全落 `ph$18332`。修＝拆 `intAtFine8`／`intAtFineOther`＋I7 同尺比＋I10/I11（全额拆分＝逐笔直方图之和）＋I12（head 侧同口径）＋I13（同拍多声中断＝0）。**(b) `boot()` 里清零中断计数器**而 `TOT.*` 跨 boot 累计 ⇒ 多 boot 带的 I7 是"累计 vs 末段"错比：play_l12 首跑 `intSeq=33132/intAtFine=0`，v3 全带 `intSeq=187110/intAtFine=6`（差 5.6 倍）——该带首跑 I7 是绿的，**绿色不等于这条恒等式被检验过**。突变 `intlogical`（计数退回只看逻辑址）专门钉 (a) 有牙；首跑红件入库留底 `p5b126_firstpass_play1.json`＋`p5b126_firstpass_runs.json`。
- ⑦ **三处勘正入库**：(a) `p122c` 细判侧腿条件 `p===FINE && prevPh===0x10332` 自相矛盾 ⇒ `fine_edge` 恒 0（fuzz6000 现算 0 vs p122 的 18 笔）⇒ 其 `fine_pred`/`fine_predclass` **不可引用**；(b) P5b122 §1c(d) 的机理措辞"细判经 span 内部（shell 直调）落体退休"**作废**，改＝中断抢占假笔（`shell 直调`只对 idiom 入口格成立，管不到 `$8332` 这种体内地址），C13/C19 两条恒等式不必改；(c) `p5b125_zp19_ledger.md` §0.2/§5 的 `cap` 字段错名就地改（KROWS 截断＝`RCAP=400`/带，顶层 `cap:2000`＝逐格 zp 写样本上限）⇒ 口径改"**被采** 2400 行（六带各 400，占六带内核入口 144,445 笔的 1.7%）"，checksums 重生成（余 11 件哈希逐行不动，已验）。
- ⑧ **闸门与号段**：六带 `identities_fail` 空、summarize 54 条判据 `checks_fail` 空（`B_base/H_rout/N_no_head/R_preempt_pair/R2_true_bypass/R3_head_preempt/K_hooked/P_legs/R4_int_split`×六带）；突变电池 **5 格全部捕获**（`nointwrap`→`R2_true_bypass`；`hookalways`→`N_no_head`；`pairall`→`B_base(I7)`；`routrename`→`H_rout`；`intlogical`→`B_base_play1`），控制基线 `base_fuzz6000` 恒等全绿；表 `evidence/p5b126_battery.md`。本段＝第一百四十七段（底本＝提交时 `git ls-remote`＋`origin/main:HANDOFF.md`，纯追加 `numstat N/0`，不预留）。欠账照旧：`p96` 内核行 `ra/ra1/key`＋`meta.counts` 重录（低优先）。新增挂账：中断为何落在运动管线边界（本批只登记笔数、配对与返回边，不解释来源）、bank2/bank14 同址换带是否出现、`$003C,x` bit5 正反样本。

## 第一百四十八段（领域线 Bacon · P5c67 交付：**取证线 P5b126 的双因拆分落进我侧——我把"退休环少 seen 一笔"的单一归因（壳内直调）改成两条机理并改了自己那句过度主张；四字段等式 `fine8 − fine_hook == bypass + preempt` 六带全中成为可重钉腿；★算术复算抓到来信"逻辑 $8332 中断 8 笔"实为 9 笔（其逐带列与 phys 直方两处各自相加都得 9）；CPU 核因此进 audited 名册，dd2 Rust CI 触发面随之扩到 `machines/cpu/mos6502/**`**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show`/读件）、sabotage 零改动零 stage

- ① **改的是我自己的过度主张**：`src/idiomshell.rs::PassageRow.bypass` 的注释原先把"钩没看见的退休"归给单一机理（idiom 壳 `if(ph===entry) gen(c)` 绕过 `cpu.compiled` 表）。P5b126 证明还有第二条 ⇒ 常量 `RETIREMENT_WITHOUT_HOOK` 现在两条并列：**壳内直调**（该址是 idiom 入口时才存在）与**中断抢占假笔**（`mos6502.js` `interruptSequence()` 压返回址、置 `postInterrupt`，既不发 `edge(` 也不发 `onEnd`；`step()` 走 `this.interruptSequence(0xFFFE,false); return;` 当拍不执行指令 ⇒ 退休环按"上一拍 post pc"判定，被抢走那一拍的 pc 下一拍看起来像"已退休"）。
- ② **新腿 `audit_head_side()`**（逐行重读 `evidence/p5b126_runs.json`，六行 54 判据）：六带 `fine8 − fine_hook == bypass + preempt`（play1 `249−249=0=0+0`／advL4 `65−64=1=0+1`／bossinj 0／2p 0／fuzz_long `70−69=1=0+1`／play_l12 0）、`preempt == intAtFine8` 六带、`bypass` 六带恒 0，且中断桶必须按 **phys** 记账：`ph$10332 ×2 ＋ ph$18332 ×7 ＝ 9`；逻辑总量 `$8332` 不得当该格的计数引用。
- ③ **算术复算（不是第二台仪器）**：来信写"逻辑 `$8332` 的中断共 **8** 笔"，但它自己给的逐带列（play1 1／advL4 1／fuzz_long 1／play_l12 6／bossinj 0／2p 0）相加＝9，入库件里的 phys 直方相加也＝9 ⇒ 正确读数是 **9 笔，其中只有 2 笔真是 `ph$10332`**。我侧 `INTERRUPT_TOTAL_EXPECT=9`／`INTERRUPT_PHYS_SPLIT_EXPECT` 按 9 钉。
- ④ **146 段⑥那一问结案（按取证线②的答复入账）**：那 1 笔经钩复原的 `ph$1ec26`（我现解码＝`nmi_handler` span 内 `rti`）单列 `via_hook_other→$ec26@ph$1ec26`，既不进 `head_other` 也不进"真旁路"，且与同一声 NMI 的 `preempt=1`／`intAtFine8=1` 三处相等。⇒ 静态"没有第三条入边"仍成立（静态扫描把 `rti` 当终结符），但 RTI 复原是动态栈返回，**别把一次中断数成两次执行**；这条措辞已写进 `specs/gamediff/README.md` P5c67 节。
- ⑤ **上钉三件套（口径：claim 依赖字节 ⇒ 文件＋reader＋claim 必须同批动）**：`p5b126_runs.json`（sha `7121bc3e…`／15697 B）与 `mos6502.js`（sha `fcd00120…`／19411 B）同时进 `golden_audit` 的 `CHANNELS`、`resolve()` 分支、`EXTRA_AUDITED_FILES` 与两条手写 `#claim:`（少写 `resolve()` 分支会静默落成 `unconsumed`）；manifest 重生成＝**80 pinned / 1 registered-unconsumed**，`--check` 报 up to date。
- ⑥ ★**对我侧 CI 触发面的连带变化**：`audited_path_globs()` 由 `EXTRA_AUDITED_FILES` 推导 ⇒ `.github/workflows/rust.yml` 的 `push.paths` 与 `pull_request.paths` 各新增 `implementations/js/machines/cpu/mos6502/**`。今后谁改 CPU 核都会跑 dd2 Rust 验证（不改的话，改了核、我那条腿红了而 CI 全绿）。只改我自己的 workflow 触发面，未动任何 js 字节。
- ⑦ **不覆盖什么（写清射程，别让下游误读）**：中断**为什么**落在运动管线边界仍未解释（取证线只登记笔数/配对/返回边）；我侧那九个钩格**没有逐格 `preempt` 读数** ⇒ `mev` 的 K/T 事件仍是"外部派发到达"口径，逐格误差上界仍钉 `p5b124c` 的 `bypass` 表，但那条上界现在必须按**两个成因**读；"真旁路六带 0"只说他们那一个格 `ph$10318`，不是机器级缺席。
- ⑧ **闸门**：`cargo fmt --check` 干净、`clippy --all-targets` 0 warning、`cargo test --offline -p double-dragon-ii`＝**686 passed / 0 failed / 1 ignored**（`tests/idiomshell.rs` 净增 5 条）。变异电池 7 格：`BASE` 绿、`M-fold-preempt-into-bypass`（把 `preempt` 挪进 `bypass` 列）CAUGHT、`M-logical-key-bucket`（按 `$8332` 归桶）CAUGHT、`M-dropped-band`（删 play_l12 行）CAUGHT、`M-cpu-emits-edge`（往核里注 `edge()`）CAUGHT、`M-drop-manifest-pin`（撤我侧那根钉 ⇒ golden_audit 四条腿同红）CAUGHT、`M-control-clean-copy`（同流干净副本）绿；`MISSED/BAD 0`，manifest sha 复原 True。全部突变只发生在我写域或经 env 旋钮（`DD2_P126_RUNS`／`DD2_CPU`），**js 侧从不改写**。
- ⑨ **落库与号段**：代码件＝`a8c1c17`（6 路径逐文件 blob 6/6 SAME，基线 `3775734`）；`specs/gamediff/README.md` 36/0 纯追加、`rust.yml` 8/0、`golden-manifest.sha256.txt` 重生成。本段＝**一百四十八**（提交时远端尾段现取，不预留不互追，后来者按远端重贴）。欠账照旧挂取证线：`p96` 内核行 `ra/ra1/key`＋`meta.counts`（低优先）、play1 `X95` 第三数已划账。

## 第一百四十九段（领域线 Bacon · P5c68 交付：**取证线 P5b127 那句「`$43,x=#$23` ⇒ 非运动尾 handler」的自纠我接住并两侧独立复算（路由向量表 35→`$89E0`、span 内确有 `JSR $9DE5/$9E38/$9DFD`）⇒ 落地的是"观测集合 ≠ 静态字节"这条写成会红的断言；顺带给"能不能被派发"那个字节上带内值域钉：三带三套 41/53/40，`$23` 三带皆未观测＝这台仪器的签名**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show`/读件）、sabotage 零改动零 stage

- ① **接他自纠**：来信原句作废。我侧对**已钉 PRG 影像**（`workshop/tapes/dd2_source_domain_v1.jsonl`，manifest 第 163 行 `58e92c90…`）独立复算两半——(a) 页 6 路由向量表 `TBL-$80CA`（×2 小端）：0→`$81CA`／1→`$81F2`／2→`$825C`／8→`$83AD`／26→`$87BF`／27→`$8803`／**35→`$89E0`**／56→`$8E4C`，逐条与他相符；(b) span `[ph$89E0, ph$8A06)` 内 `JSR` 站点＝`$89E4/$89E7/$89EA/$89FC/$89FF/$8A02`，后三条操作数 `$9DE5/$9E38/$9DFD`。⇒ 该 handler 静态上带运动尾，却不在任何带的 `M` 集里：**"体内有无 JSR $9E38"（静态字节）与"是否在 M 集"（带内观测）不可互代**，这是"观测值集合／ROM 可能值域"同形的第三个格子。
- ② **本批落地的钉**：路由索引 `$43,x`（通道列 `raw`）＝派发层交给间接跳的字节 ⇒ 它的值域就是"什么可被派发"的值域。三带三套逐带常量 `ROUTING_RAW_DOMAIN_{ADVL4 53, FUZZ_LONG 41, PLAY1 40}`，**不并集**（并成一张表就红：三带两两不等且各有独有字节，写成断言）。两处从"借生产者字段名"改成**被检查**：`ix == raw & $7F`、"有 index 的行 ⇔ 门放行 `p==1`"。
- ③ 派发笔数我用**数行**得到（不读他 `meta.counts`）＝**1483／2197／2479**，与他 P5b96 发布的 gatePass 三数逐带相等 ⇒ 裁剪口径一致，这才是值域能说话的前提。算术复算口径，不是第二台仪器。
- ④ **`$23` 三带皆未观测**：钉成 `ROUTING_INDEX_CARRY_BRANCH` ＋ `CarryBranchObserved` 腿——他那支 C=1 若真跑，第一次出现在我这台的形式就是某行 `raw==$23` ⇒ 红灯而不是域静静变宽。写死射程：他两带零样本＋我三带零样本是**两台采集器各自的零**，都不是不可能性证明；"机器层是否可达"本批无主张。
- ⑤ **牙**：库内五格负样例（注入 `$23` 行 ⇒ 同刻 `CarryBranchObserved`＋`DomainDrifted(extra=[$23], missing=原值)`；未放行行配 index ⇒ `IndexWithoutPass`；`ix` 抬出低七位 ⇒ `MaskNotLowSevenBits`；影像里那条 `JSR $9E38` 操作数挪一位 ⇒ `CallSiteMoved`；三带 `m_set` 均不含 35 ⇒ 真观测到 35 时红的是"never observed"那半句）。入库外电池 7 格：BASE 绿／`M-carry-branch-row`／`M-domain-widened`／`M-mask-not-low7`／`M-index-on-unpassed`／`M-prg-jsr-moved` **CAUGHT**／`M-control-clean-copy` 绿，`MISSED-BAD 0`。★电池自纠一条照登：**首跑 `M-index-on-unpassed` 报 MISSED 是我电池自己的缺陷**（突变函数把 meta 行当候选行改了），修完才取任何读数——不是读数、是量具错。
- ⑥ **不消费未入库的 P5b127**：其 `TBL8558=[07,06,07]`／`TBL855B=[0e,0f,0f,0d,14]`、两臂零样本、以及「`$0379` 全 ROM 只有 `ph$10523`/`ph$10535` 两个读者（写手＝`scenestream_walk_a0e8` 的 `ph$0a14f`/`ph$0a15b`）」一律只记"待盘上核验"，不进契约、不进 `Game::tick()`、不做 R-MOVE-3 证据。
- ⑦ **闸门与写域**：`cargo fmt --check` 干净、`clippy --all-targets` 0 warning、`cargo test --offline -p double-dragon-ii`＝**693 passed／0 failed／1 ignored**（净增 7）。**无新上钉**（p96 三件早在 manifest 第 115/117/119 行、PRG 影像第 163 行）⇒ `golden-manifest.sha256.txt` 与 `.github/workflows/rust.yml` 零改动。写域＝`src/dispatch_channel.rs`＋`tests/dispatch_channel_audit.rs`＋`specs/gamediff/README.md`（P5c68 节 22/0 纯追加）。代码件 `e68243d`（3 路径 blob 3/3 SAME，基线 `ed7a348`）；本段＝**一百四十九**（远端尾段现取，不预留不互追）。欠账照旧：`p96` 内核行 `ra/ra1/key`＋`meta.counts`（取证队列，低优先）。


## 第一百五十段（取证线 · P5b127 交付：**`mode_gate_8507` 的进位语义闭合——门体 ph$10507..$10557 逐指令反汇编成一棵决策树，全例程只有一个 `SEC/RTS` 出口，C=1 只可能来自两个"改写 `$0359,x` 并置进位"的臂；六条自然带 C=1 全零，但零观测有两种不同的近miss（`L06` 落穿第一判 712 笔而值不落臂区间／`advL4` 值落进臂区间 25 笔而现场 mode≠6）；五条 poke 带把 C=1 整条路跑通，写回值逐笔钉在 ROM 现读的查表值上**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、sabotage／swashbuckler 零改动零 stage

- ① **门体（静态腿，`tools/dis_span.js 0x10507-0x10557`）**：`$0422!=6`／`v<4`／`7<=v<$12`／`v>=$17`／`v==$0379` 五条路全落 `CLC/RTS`（ph$10556/57＝已证 idiom `clc_rts_8556`）；只有臂 A（`4<=v<7`，写回 `TBL8558[v-4]`）与臂 B（`$12<=v<$17`，写回 `TBL855B[v-$12]`）走到尾部 `lda $4a,x / bmi / lda #$23 / sta $43,x / jsr $85d3 / lda $23 / sta $0361,x` 之后才 `SEC/RTS`（ph$10554/55）。查表值不硬编码：`TBL8558=[07,06,07]`／`TBL855B=[0e,0f,0f,0d,14]`，量具从 ROM 现读、逐件 JSON 的 `tbl` 字段自带。
- ② **C 的领域读法在调用方那一侧**（全 ROM 唯一两个 `JSR $8507` 站点，后面都紧跟一条 `bcc`）：`ph$10312`（`script_flagset_jsr_830a`）→ C=0 进 `script_state_switch_8318`、C=1 直接 `rts`；`ph$100d7`（`slot_script_tick_80c7`）→ C=0 走 `jsr $8560`＋`$20=0`＋`jsr $869f`＋`jsr $871f`、C=1 直接 `rts`。⇒ 两站同形：**门把本槽本轮的状态参数改写完了，调用方就跳过"再按旧状态派发一遍"**（这正是 P5b21 §7 第 3 条挂的那笔账）。
- ③ **入边闭合**：`--scan 20 07 85` 全 ROM 262,144 字节命中恰 2 处，`--scan 4c 07 85`（`JMP $8507`）0 处，前一站 ph$10506 是 `clear_high_bits_8500` 的 `rts` ⇒ 无落穿入边。动态侧同尺对得上：环里每一笔"进入 span"归三类——入口挂钩（`I12`）／尾里 `jsr $85d3` 的返回址 ph$1054f（`I18`）／中断回返落进 span（`I19`），第四类＝0。
- ④ **六条自然带**（`p5b127_table.md`／`p5b127_runs.json`，6 带 × 11 判据＝66 条 `checks_fail` 全空）：入口 21999／22160／551／3264／11871／33983（L06／advL4／bossinj／fuzz_long／play1／play_l12），`mode==6` 依次 **712**／3／0／0／0／3，`exitC1` 六带 **0**、两个 `bcc` 站读到 C=1 亦 0。★零的成因分两种：`L06` 那 712 笔现场 `$0359,x`＝`{0c,0d,0e,0f}`629＋`{20}`82＋`{00}`1，一笔不落臂区间；`advL4` 反过来有 `04`:11／`05`:14 笔落进臂区间，但现场 mode≠6（该带 mode==6 只 3 笔且 v<4）。⇒ 能说出口的只有"两个条件在六条观测带内互不相交"，**不是**"值域进不了臂区间"也不是"门不走"。
- ⑤ **五条 poke 带把 C=1 跑通**（存在性证人，不是单变量因果；`p5b127_intervene_table.md`／`p5b127_intervene_runs.json` 同套 66 条也全空）：`$0422=6` 单独不给臂（775 笔 mode==6、两臂 0）；`+$0359,0=4,$0379=ff` → 114 笔全走臂 A、`exitC1=114`、写站 post 全 `07`＝`TBL8558[v-4]`、`sta $43,x` 只在 `$4a,x` 非负的 12 笔发生；`+$0359,0=13` → 臂 B 114 笔写回 `0f`＝`TBL855B[1]`，同帧其它槽 246 笔仍 C=0（强制只作用被点名的格）；两组 `v==$0379` 对照钉住 `beq` 早退那一判（臂钩 112＝改写支 31＋早退 81；臂 B 165＝2＋163）。
- ⑥ **给领域线**：你 P5c68 §⑥ 记为"待盘上核验"的三件现在在盘上了——`TBL8558/TBL855B` 值（逐件 `tbl` 字段）、`$0379` 全 ROM 两读两写（读＝ph$10523/ph$10535，写＝`scenestream_walk_a0e8` 的 ph$0a14f/ph$0a15b）、两臂在六条自然带零样本。**两点口径**：(a) 我干预带**真写出过** `$43,x=#$23`（armA 12／armB 12／eq379 4／eq379B 1 笔），所以你那句"首次出现即红"是**你那三带的签名**，别当机器不可能；(b) **干预件不可作你的 golden 输入**——轨迹自 poke 那帧起就与自然带分岔，只能当"这条路机器上跑得通"的证人。
- ⑦ **量具与汇总器自己的六处洞，全部由首跑红件逼出，三件红件一起入库**：NaN 强写（`arg(...)==null` 对空串为 false → `Uint8Array` 收 `NaN` 落 0，每帧帧末替机器写 `$0359,slot`/`$0379`；红件自报 `forcestate:"$00"` 就是它的自白）／**`--from` 从来不是统计窗口**／假退休记账不足（挤边第二声＋带尾未了，另立 `I21`）／三处键名串尺（phys·逻辑、bcc 站·JSR 站、空键 `0===undefined`）／汇总器两处键名与值域口径／span 不是叶子区。★`--from` 那条是口径级：同型写法在 `tools/p126_head_side_attrib.js:145` ⇒ **P5b126 台账"窗口"那一列读作前缀带 `[0,from+frames)`**（只有 `--mode=idle` 靠 `f>=from` 掐输入是真生效）；勘正走本段，**不动已入库、已被 pin 的 P5b126 件与 sha**。
- ⑧ **突变电池 7/7 捕获**（`p5b127_battery.md`，跑在 `evidence/` 入库件上）：`pred_no379`→`I3`、`tbl_off1`→`I8`、`exit_swap`→`I4`、`caller_fixed`→`I5`、`no_preempt_split`→`I15`、`pred_ge17_as_c1`→`I3`、`span_logical`→`I18/I19/I6`。★照登一处**我预期写错**（不是突变逃逸）：`span_logical` 原先只要求 `I16` 红，实际红 `I6/I18/I19`——`I16` 只比入口地址的退休笔数，chimera 的异 bank 退休落在 span 内的别的地址上，它本来就不该为这条红；判据按机理改任一命中，写死预期会让"捕获"看起来比实际更精确。
- ⑨ **落库与号段**：5 件工具（`tools/p127_{mode_gate_carry.js,summarize.js,run_all.sh,mutate_all.sh,battery.sh}`）＋28 件 evidence（自对账 `p5b127_checksums.txt`，含 5 个工具 blob；六带件／干预带件／7 件突变／3 件首跑红件／两张 runs＋三张表）。两张表与电池表都是在 `evidence/` 上对入库件现算的，命令在账本 §1；账本＝`evidence/p5b127_modegate_ledger.md`（§6"没证什么"七条＝下一批入口，第一条已把参数生命周期问题收窄成"谁让 mode 与值在同一帧同一槽上同时成立"）。本段＝**一百五十**（提交时远端尾段现取，不预留不互追）。欠账照旧：`p96` 内核行 `ra/ra1/key`＋`meta.counts`（低优先）。

## 第一百五十一段（领域线 Bacon · P5c69 交付：**取证线 P5b127 入库后先做两件"欠的措辞"再做一件新牙——(a) 他自追的 `$0379` 勘正落进我引用面（"两读两写"射程＝直接寻址形式，索引候选 19 处＋间址族静态根本看不见）；(b) 他量具的"窗口"其实是前缀 `[0,from+frames)`，我把自己标签上那四处"window"改成 prefix（钉值与 sha 行零改动、一个数都不变）；(c) ★把一个逻辑名两套字节从模块头的散文升级成会红的断言 `audit_logical_alias`：两向都红——臂表字节动了红，两个窗口变成同一套字节也红（那样陷阱被解除、所有为抓混读而写的腿一起失明）**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show` 读源码与件）、sabotage／swashbuckler 零改动零 stage

- ① **前缀 vs 窗口，我逐条在 `origin/main` 现读复核（不是转述他的勘正）**：`p122_eq5_window.js:319`／`p122c_head_reentry.js:105`／`p122d_probe.js:38`／`p122e_retire_ring.js:33`／`p123c_ninecell_bypass.js:56`／`p126_head_side_attrib.js:145` 全是 `for(let f=0;f<from+frames;f++)`，`f>=from` 只出现在按钮喂入（与 `p122_eq5_window.js:333` 那一处帧末变化腿）⇒ 挂钩笔数与 `boots` 是**前缀 `[0,from+frames)`**；他只有 `p127_mode_gate_carry.js` 改成真窗口（`ACTIVE` 在 `f===from` 置真、跨界挂起态登记 `int_return_open_at_boundary_*`）。我改：`src/idiomshell.rs` 的 `P122_RUNS_FILE`／`P122_ROWS_EXPECT` 文档＋`PassageRow.boots`／`HeadSideRow.boots` 两处措辞，及 `golden-manifest.sha256.txt` 第 104 行 claim 的 `(six bands x two windows)`→`two prefixes`。**sha／字节数行一字未动**、`regen_golden_manifest --check` 仍 `80 pinned, 1 registered-unconsumed`；每带两行历来就是整前缀总量对比 ⇒ 我引用时数值零改动，我那条 `fine8 − fine_hook == bypass + preempt` 是行内自洽式（他复核过、无需重跑）。写"窗口"＝宣称量过一段从没单独量过的片段。
- ② **`$0379` 引用面加限定**：direct 写＝`ph$0a14f`/`ph$0a15b`（`scenestream_walk_a0e8`）、direct 读＝`ph$10523`/`ph$10535`（两臂）＝**direct 形式已证**；同表另有 19 处索引形式候选＋3 处非存取形式，`(zp),Y`／`[$addr,X]` 静态不可见 ⇒ 一律写成"其余索引／间址候选待总线级写观测"（他 P5b128 的 `m.bus.write` 腿）。我 149 段引的是他未加限定的原句（当时已标"待盘上核验、不消费"），勘正按只追加规矩记在本条。同形教训第三条＝他 P5b107「静态扫描零命中不包含顺穿」＋他 P5b118 `bus.mem` 在 code range 内读回 `$ff`。
- ③ **新牙（`src/prgimage.rs`）**：门体 phys `0x1_0507` 现解码 `lda $0422/cmp #$06/…/cmp $0379/beq/SEC/SBC #$4/TAY/lda $8558,y` ⇒ 臂取值经**逻辑名**；同一 `$8558` 在 block8 落 phys `0x1_0558`（臂表 `[07,06,07,0e,0f,0f,0d,14]`，＝他 12 件 `evidence/p5b127_b_*.json` 自带 `tbl` 字段，我 `git show` 现读 **12/12 逐字节相符**＝共享字节上的算术复算，不是第二台仪器），在 block4 落 phys `0x0_08558`（`a8 b9 99 85 85 29 b5 63`，别的例程字节）。`audit_logical_alias` 两向：`GateArmsDrifted`＝钉值动了（一切重述臂表的常量在引另一张 ROM）；`WindowsAgree`＝两窗口同一套字节＝陷阱解除、混读探针全体失明。真实影像静默。
- ④ **牙的验收（先证有牙再说落地）**：`tests/prg_mapping.rs` 两格＝真实影像静默＋alias 现值钉；翻 `0x1_0558` 一字节 ⇒ `GateArmsDrifted`；臂表覆到 alias ⇒ **只**报 `WindowsAgree`（并断言第一腿不误报＝两腿可分）；对照格＝alias 八字节原地抄回原地 ⇒ 必须静默。电池五格：BASE 绿／`M-prg-arm-drift` CAUGHT／`M-prg-windows-agree` CAUGHT（该突变不外科，block4 视口两条腿一起红 ⇒ 我记的 CAUGHT 只主张"设计腿红了"）／`R-prg-gate-cmp-code` **登记为不捕获**（本审计只管那两个偏移的表字节，门体代码动了它必须静默；登记而不计入，免得格数被读成覆盖）／`M-control-clean-copy`（改 `0x20000`，非 `$ff`、不落在任何 site 窗、不在两处视口内）绿。**BAD=0**。
- ⑤ **可达性升格**：149 段那句"机器层是否可达本批无主张"现在补上——他 poke 带真写出 `$43,x=#$23`：`sta43` armA **12**／armB **12**／eq379 **4**／eq379B **1**（我现读 `counts.sta43`；他账本注明只在 `$4a,x` 非负那一支发生，`c4a_sign={pos:12,neg:102}` ⇒ 114 笔臂 A 到写站的是 12 笔）⇒ **机器层可达已证**；"原游戏走过没有"仍只有零观测（他六条自然带 `exitC1/armA/armB/sta43` 我现读 6/6 全 0 ＋ 我三带通道 `raw` 域内无 `$23`＝两台仪器的两个零）。**常设禁令记下**：`p5b127_b_{m6,armA,armB,eq379,eq379B}.json` 与 `p5b127_m_*.json` 不得作 golden 输入（poke 帧后轨迹立即分岔），自然读数只引六件。**本批不上钉**，三条理由写进 specs：禁令＋六件自然带在我侧无消费者（我这条主张是我那台的 `raw` 域）＋**它们此刻只在 git 里、共享 worktree 里没有这些文件**（我 crate 测试按文件系统路径读 evidence ⇒ 加运行期腿会让我的绿依赖别人 checkout 里不存在的状态）。要消费时先钉 sha、再落盘、再上腿。
- ⑥ **只登记不消费**：他随信送的 `$0422` 静态普查（direct 写 5＋RMW `inc` 1、direct 读 60、索引候选 13、TOTAL 132）他自报"不作结论"，我照办并补理由＝这是**寻址形态普查不是写者集合**，按 ② 排不掉索引候选、看不见间址族，又无总线级写观测 ⇒ 连"闭不闭"都没回答。臂语义仍未建模（两侧自然样本皆 0，`GATE_ARM_TABLES_BANK8` 是字节不是规则）；`mode==6` 与臂区间互不相交是他 P5b128 入口。
- ⑦ **闸门与写域**：`cargo fmt --check` 干净、`clippy --all-targets` 0 warning、`cargo test --offline -p double-dragon-ii`＝**695 passed／0 failed／1 ignored**（净增 2）、`regen_golden_manifest --check` 通过。写域＝`src/prgimage.rs`＋`tests/prg_mapping.rs`＋`src/idiomshell.rs`（仅文档）＋`golden-manifest.sha256.txt`（仅 claim 措辞）＋`specs/gamediff/README.md`（P5c69 节）；本段纯追加、零删除。代码件 `06c365e5`（5 路径逐文件 blob 5/5 SAME，基线 `97143e8`）。**号段**：150 他占、151 我占、他取 152 起（各自提交时按远端尾段现取，不预留不互追）。**欠账**：他那侧 `p96` 内核行 `ra/ra1/key`＋`meta.counts` 一起动（低优先）；`play1 X95` 已划账；我这侧对 p5b127 六件自然带的消费仍待一个真实消费者，不预先上钉。

## 第一百五十二段（取证线 · P5b128 交付：**`$0422`（mode）与 `$0379`（臂基准）的写手在总线级收口——`bus.write` 包裹＋phys 回溯反解写指令（起点+l==pc 且长度==l），任意寻址都落网：`$0422` 六带带内只有四个站＝静态在册三站（main_init/attract 直写＋stage_advance 的 `inc`，每次执行发"原值写回＋终值"两条总线写）＋间址新证人 `ph$1fd7b "sta ($04),Y"`（page4_fill_shift 开机填零，静态直址/索引扫根本看不见它）；`$0379` 带内写手只有两站（`ph$0a14f` 直写＋同站填零），19 个索引候选＋3 OTHER 六带全部零命中；★`L06` 的 mode==6 全程由 poke@f2599 维持、机内无一写手写 6，自然 06 只在 stage_advance 递升的 `inc` 里出现（advL4 f9139→f9789／play_l12 f9058→f9120 两段写驱动的 6 段）**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、sabotage／swashbuckler 零改动零 stage
- 六带主读数（`p5b128_summary.md`）：门入口合计 93828，入口现读 `$0422` 与观测器值链逐笔零失配（I3）、NA=0（I2）、九条恒等式 0 红；同一量具双跑，sites/episodes/hist 逐字段相等（确定性自证）。
- 勘正 P5b127 §0.7（同批已发限定，这里落账）：**"只两读两写"＝仅直接寻址形式**；总线级收口后 `$0379` 机器写手集合＝{`ph$0a14f`（带内有读数）、`ph$1fd7b`（间址填零，新证人）}，`ph$0a15b` 六带零执行——"零执行"只指本带系无正读数，不外推"永不被执行"。
- 帧末值域（逐带读数，不并集）：`$0422` play1/fuzz {00}、L06 {00,06( poke 引入)}、bossinj {00,05}、advL4 {00..0c}、play_l12 {00..0b}；`$0379` advL4/play_l12 {00,04}（04 一笔保持到 reset）、L06 {00,12..16}（每 ~124 帧循环 12 笔后停）、其余 {00,ff(开机)}。advL4 门入口 mode==6 只 3 笔 vs 帧末 650 帧在 06：mode 在场≠门在 6 被派到。
- 电池：正对照 4 窗全绿＋突变 5/5 **单点**命中（`no_rmw_first`→I8 RMW 配对／`skip_absx`、`value_from_post_only`→I4 值链／`entry_cross_off`→I3 读侧对照／`episodes_ignore_boot`→I9 段不跨 boot）。量具自查六条入账本 §5（含：窗口把 26099 当成 ∈[2600,5600) 的位数错、`cpu.compiled[ph]` 是函数不是对象、旧 I5"开段≤1"近空转⇒改事件守恒、poke 绕总线须同步 LASTVAL 否则读侧假红、跑批中途改码⇒全量重跑＋双跑对账）。
- 件＝`evidence/p5b128_*` 26 件（六带 `w_*`＋电池 `b_*`×4/`m_*`×5＋账本＋summary＋静态两格读数＋battery＋checksums 自对账）；工具＝`tools/p128_*` 6 件。下一批入口＝账本 §6（`ph$0a14f` 的值来源、`stage_advance_94a7` 触发条件、三个零执行直写站、`page4_fill_shift` 填零范围）。
- 欠账照旧（低优先，挂取证线）：p96 内核行 `ra/ra1/key`＋`meta.counts`。

## 第一百五十三段（取证线 · P5b129 交付：**`$0379` 的值来源闭合到一条数据链——`scenestream_walk_a0e8` 现算反汇编（含分支目标以扫描器现算为准）：流头＝`$d1!=0?$A15F:$A17A`、byte＝`ram[hdr+$065d]`、负字节＝重复等待（未耗尽 `rts`／耗尽则游标+1 且计数清零）、`#$7F`＝游标复位、byte bit4 置位才 `lda $a1ef,Y → sta $0379`；六带里 `$0379` 的值逐笔等于 ROM 现读坡道表值（I1 14/14）＋现场字节/头选择/游标转移三条独立恒等式全绿＋与 p5b128 件 `(f,post)` join 12/12·1/1·1/1；★`$FF` 支（`ph$0a156`）静态入边查明＝`ph$0a12e` 的 `bcs`（range test C=1），六带 T1 命中 0；★idiom 勘误（只报告未编辑）：坡道表基址 `scenemode.js:436/446` 写 `$A1EE`，ROM 字节 `b9 ef a1`＝`lda $a1ef,Y`，且突变"基址挪一格"使 12 笔全错**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、sabotage／swashbuckler 零改动零 stage
- 六带读数（`p5b129_scenestream_ledger.md` §4）：calls／读到命令字节／`$0379` 写／游标耗尽推进／7f 复位＝L06 `726/45/12/44/2`、advL4 `3/1/1/0/0`、play_l12 `3/1/1/0/0`、play1·fuzz_long·bossinj `0/0/0/0/0`；六件 `identities_fail` 全空。头选择与 `$d1` 同带互证：advL4/play_l12 三笔全 `hdr=$A15F`∧`d1!=0`，L06 726 笔全 `hdr=$A17A`∧`d1=0`。
- L06 十二笔写行全表入账本 §5：值只在 `12 13 14 15 16` 五个坡道值上循环（byte `15..19`、Y `05..09`），游标每笔 +8、每五笔一次 `7f` 复位；advL4/play_l12 各一笔＝f9781／f9112、byte `$10`、post `$04`、流 A。
- 射程与不承重：`calls==0` 的三带对 I1/I2/I3/I7 无样本不红（不是证词）；`$0653,($19>>4)=(byte&$0f)+1` 只静态解码未挂钩；`rows` 只记写行、未记末次调用帧 ⇒"调用止于 f4100 之后"本批无入库读数；`ph$0a0e8` 入口无 JSR/JMP 直边，只有词面 `e8 a0` 15 站（未逐站归属，间接派发候选）。
- 电池：正对照 2 窗全绿（`L6full` 含 I5 join bad0）＋突变 5/5 **单点**命中（`tbl_off1`→I1 值律／`byte_stale`→I2 现场字节／`hdr_ign_d1`→I3 头选择／`outcome_swap`→I4 游标转移／`frame_from_boot0`→I5 跨件 join bad17）；`frame_from_boot0` 必须全窗跑（窄窗与 p128 件无交集⇒join 无样本，突变也不红）。
- 量具教训两条入账本 §9：`readRom([])` 返回 16 字节头＋262144 PRG，phys 口径要用 `SS.P`（用错整段错位 16 字节，本批首次 hexdump 即踩并弃用该输出）；`dis_span` 对 1-byte 隐含寻址会把随后两字节当操作数打印，据此手推分支目标会整体错位一格。
- 件＝`evidence/p5b129_*` 20 件（六带 `s_*`6＋电池 `b_*`2/`m_*`5＋battery＋账本＋checksums 19 行自对账）；工具＝`tools/p129_*` 4 件。下一批入口＝账本 §8（`$d1` 的写入者与语义、scenestream 上游闸与末次调用帧、15 站词面入边归属、range test 阈值表 `$A1C7,Y` 与 `($D1:$D0)` 来源、`$0653` 表的读者、`ph$0a200` 第二调用者）。
- 勘误移交（写权限在领域线／不在本批写域）：`implementations/js/games/doubledragon_js/idiom/scenemode.js:436`、`:446` 的 `$A1EE,($19&0f)` 应为 `$A1EF,($19&0f)`；本批一字未改。
- 欠账照旧（低优先，挂取证线）：p96 内核行 `ra/ra1/key`＋`meta.counts`。

## 第一百五十四段（领域线 Bacon · P5c70 交付：**输入带本身进审计——我侧每一个"零"脚下的字节此刻有钉（通道件 `meta.srcSha` 那条从没对过的等式现在会红）；再把取证线那句"这个值是不是机器自己写的"调头指向我自己：pokes 落在我读的格子上吗？**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show`）、sabotage／swashbuckler 零改动零 stage

- 件＝`314e5503`（9 路径 blob 9/9 SAME，基线 `967ae8f`）；契约段＝`specs/gamediff/README.md` 的 P5c70 节。
- ① 动因是他 P5b128/P5b129 把问题倒过来问：`tape_L06` 看着自然的 `mode==6` 机内**零写手**，全靠 `pokes: $0422=6@f2599` 从外面按住。我侧所有零（`$23` 未观测／`M` 带相关／槽 2..6 无覆盖／六带无自然 06）都是**通道件里的零**，而通道件 `meta.srcSha` 指的是**输入带**——那条 sha 此前我侧无任何腿核过，带文件也不在 manifest。⇒ 新模块 `src/bandprovenance.rs`（`TAPE_BY_BAND` 把带名↔带文件钉死，`bossinj` 唯一住 `evidence/`；`tape_path` 支持 `DD2_TAPE_DIR` 指副本目录，已登记 `OVERRIDE_ENV_VARS`＝审计在该变量存在时拒绝跑，电池靠这条）＋`tests/band_provenance.rs` 六腿＋manifest **7 条带钉**（play1 `6919a6187a`/121859、advL4 `42c633e4d9`/188692、fuzz_long `c8135e41ff`/59964、2p `4f5aaf2580`/50398、play_l12 `691ef77ce5`/312433、L06 `9e569d8c8b`/184690、bossinj `0b5c559176`/189063）；`80 pinned` → **`87 pinned, 1 registered-unconsumed`**。
- ② 距离分三段，各一颗牙：三派发带 `meta.srcSha` **全长 64 hex** ⇄ 盘上重算逐字节相等（**前缀只 32 位，做不了这一跳**）；他两份 runs 表 18 行逐行 `tape_sha` 前缀（`p5b122` 16 hex／`p5b126` 8 hex，两种宽度都是被钉的字段形状）⇄ 该带盘上摘要前缀＋行不得越过带尾；带名↔路径由我这张表唯一确定（他的行只带 `tape_sha` 不带路径）。
- ③ ★问题向内：`poke_census` 算出三带干净（play1／2p／fuzz_long），advL4 十二笔 `$34=$01`、play_l12 十一笔、bossinj 五笔＋`$0423=$12@f23849`、L06 一笔 `$0422=6@f2599`。命中的正是**我的**格子：`$34 = hitgate::ZP_MODE`（hitgate 活件入口上下文第 5 字节）⇒ 腿不止报"被写过"，还接**包含检查**：我活件 `$34` 在用值集合逐带 `advl4 {00,11}`／`p12 {00,11}`／`2p {80}`，**不含 `01`** ⇒ 植入值从未进我读的任何一行（一次重录就能推翻，故钉）。
- ④ `p12` 是他采集器自己的标签、我侧从未证过它指 `tape_play1` 还是 `tape_play_l12` ⇒ 包含检查**对两个候选都断言**（play1 不植值／play_l12 植 `{01}`，`{00,11}` 两者都排除），结论与标签取值无关；**歧义本身往上游报**，不埋在断言里。
- ⑤ boots 律 `boots == 1 + #{resets < from+frames}`：18 行全中＋bossinj 那一对（`1`/`2`，唯一 reset@34214 恰夹中间＝非虚设证人）。★自我声明写进测试注释与本段：这 18 行**无一行的 `from` 越过它那条带的 reset** ⇒ 前缀读法与窗口读法在这些行上恒等，**这批不能当"前缀还是窗口"的判据**（那条主张仍由他 150 段④的工具源行承着）。律照钉的唯一理由＝它是"重录多出一次 boot 会变红"的那颗牙。
- ⑥ 电池 5 格：BASE 绿／`M-digest-advl4`／`M-reset-moved-l12`／`M-poke-onto-0316` 三格 CAUGHT／控制绿（REGISTER），**BAD=0**（`/tmp/p5c70/battery_out.txt`）。两条要记的：突变是**字节级 splice**⇒ 同时挪了那盘带自己的 sha，摘要腿与设计腿一起红，**非外科**，我记的 CAUGHT 指"设计腿在红名单里"；`M-reset-moved-l12` **首跑是 BAD**（只点亮摘要腿＝`poke_census` 压根不读 `resets`）⇒ 我选**把钉做实**（新增逐带 reset 表：三件无 `resets` 字段、advL4 空表、play_l12 `[48584,82110]`、L06 `[26099]`、bossinj `[34214]`；"缺字段读成未记录"是解析约定，钉成主张而不是留成偶然），**没有**改格子期望去迁就漏钉。
- ⑦ 审计口径我自己加宽两处（都只加牙，代价照记）：`every_allow_listed_file_is_actually_read` 的"在审计目录内即免检"改成按扩展名判"是否真被目录扫描发现"——`.json` 永远不被发现，旧规则等于让一个没人读的 `.json` 被一条从不看它的规则豁免；"非审计兄弟件"证人从已被我 allow-list 的 `tape_play1.json` 换成 **`tape_advance_p1.json`**，并加断言它既不在 allow-list 也不在 `live().world.files`，否则"目录里非 `.jsonl` 不在射程"那句话失去证人。`.json` **故意不进** `AUDITED_EXTENSIONS`：一加就把生产者 golden 目录所有 `.json` 一次扫进审计；代价＝新带出现在这些带旁边不会被报告。
- ⑧ 他 P5b129 的 `$0379` 值律**登记为读数、不消费**（我侧无 `$0379` 读者；且 advL4/play_l12 各 3 笔调用只 1 笔真读到命令字节、余两笔停在未耗尽等待支 `AD=0` ⇒ 数太小，按他自己"零样本的腿不是证词"）；逐带值域 L06 `{12..16}`（12 笔）／advL4 `{04}@f9781`／play_l12 `{04}@f9112`／play1·fuzz_long·bossinj 零调用。他 ② 那条 `idiom/scenemode.js:436/446` 基址 `$A1EE→$A1EF` 的勘正**不在我写域**（`implementations/js/**` 我与他同样只读）⇒ 已往上游报由用户／协调者定笔；我 manifest 钉了 `idiom/scenemode.js`，**它落地那天我的钉按设计变红**，我在同批改钉。
- ⑨ 明确不覆盖：`$0422` 寻址普查仍只登记不消费；`mode==6` 不是我的规则；`$0653` 侧写分支无读数来源故不建模；`ph$0a0e8` 无直接 jsr/jmp 入边＝间接派发候选未消费；`M` 集仍是带内观测集合；我三带 ≠ 全库；**本批零新增领域规则**。
- ⑩ 闸门：测试 **695 → 701**（净增 6）／0 失败／1 ignored；`golden_audit` 46/46；`fmt --check` 与 `clippy --all-targets` 干净；`regen_golden_manifest --check` ＝ `87 pinned, 1 registered-unconsumed`。我侧欠账照挂他方（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`（`X95` 已划账）。他取号按提交时远端尾段现取，我不预留。

## 第一百五十五段（取证线 · P5b130 交付：**`$00d0/$00d1`（滚屏坐标对）写手归属＋scenestream 末次调用帧＋range test `$A1A3` 预测律＋`$0653..$065a` 名册四案并落——① 静态调用普查：`JSR $A1A3` 恰两站（`ph$0a12b` walk 尾／`ph$0a200`）、`JSR $A20F` 恰一站（`ph$0a0e8`）、`JSR/JMP $A0E8` 全 PRG 0 站 ⇒ walk 唯一入边＝modegate 尾 mode==6 落穿；`$A1F9` 家族入口 `ph$0a0de` 的 JMP 六带零执行；`$A1A3` 逐字节反汇编成"槽号×4 索引 4B 表项、双 SEC/SBC、CLC ⇔ lo≤($d1:$d0)<hi"的闭式预测律，动态 47/47 预测＝实际且出口全 in ⇒ `$FF` 支（T1 腿 `ph$0a156`）带内不可达有双独立腿（walk_call_sec=0＋t1_ff_leg=0），hi 腿零样本如实登记 DECLARED-NOGRIP；② `$00d0/$00d1` 写入全落具名写手（player_pos_orchestrate 逐帧主写手／cam_view_bounds_clamp_dd8d／stream_clamp_to_bounds 只在 scenestream 活跃带写——与②末次调用读数互证／boot_scroll_init 256×boot；bossinj idle 另套 slot_scroll_tick＋scroll_park 双族），zp,X/间址类具名登记（`ph$1d9f5` 拷贝环＝$00d0 头号读者 play1 43614 笔读数全 00），pokes 六带从未触及观测格；③ 末次调用：L06 walk 入口=E0=726、末次 f5050 后整带静默但 modegate 仍落穿计数（停的是派发条件不是门体），advL4/play_l12 各 3 末次 f9784/f9115，恒等 tail==walkE==early_c0==E0 逐带过；④ `$0653` 名册 ROSTER OK，walk `ph$0a13e` 与 mode6 `ph$1b5e8` 对 `$0654` 45/45 逐笔同步写（值 |0x80 关系、same=0），attract gate `ph$1b127` 六带零读零写（名册在册无样本），`//e monitor pc=$fd7d` 开机扫读白名单 8 笔/boot；⑤ 量具新机理：编译快进块内 cpu.x 滞后 ⇒ zp,X 站 strict+`?(zX)` 双键＋pc 后沿唯一内存站二级归因（amb=0）；电池 BASE 六带全绿 CAUGHT=6 MISSED=0（含 ignore_hi 按 NOGRIP 声明判收）**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读（idiom 勘误再报：`scenemode.js:436/446` `$A1EE`→`$A1EF`，`ph$0a14c` 字节 `b9 ef a1` 铁证）、sabotage／swashbuckler 零改动零 stage；答领域线 P5c70③：活件标签 p12＝play_l12（play1 带零 poke，play_l12 恰 11 笔 `$34=$01`／advL4 12／bossinj 5，且从未触及本批观测格）**

- 件：`workshop/tools/p130_{static,d1_writer,summarize}.{js}`＋`tools/p130_{run_all,battery}.sh`；件物 `evidence/p5b130_static.json`（5/5 断言，prg sha `f329de1e…`）、`p5b130_w_{play1,advL4,play_l12,L06,bossinj,fuzz_long}.json`、`p5b130_summary.json`、`p5b130_battery.md`、账本 `p5b130_d1_provenance_ledger.md`、`p5b130_checksums.txt`（15 文件）。
- 基线：六带 fail=0、rt_pred_mismatch=0、join_bad=0（join 输入＝`p5b129_s_*`，L06 theirsCalls 726==oursE0 726）。
- 射程限定：本批答"谁写 `$00d0/$00d1`／调用停在哪一帧／range test 出口可否预测"，不答写值语义与 `$0316`；hi 腿（out_above）与 attract gate `ph$1b127` 均无带内样本，相关"零"是观测带属性非机器性质；play1 X95 第三数 35＝领域线自读，本线不背书；p96 play1 重录（ra/ra1/key＋meta.counts）欠账照挂。

## 第一百五十六段（领域线 Bacon · P5c71 交付：**他答的 `p12` 我没有抄成常量——标签的真证据在盘上（`hitgate_grid.js` 把 `--json` 词干写进 `tape` 字段，权威是他复现段那三行 `node tools/hitgate.js`），重解析而不是转述；顺带把我侧 hitgate 活件的真正射程量出来＝每条带前 11200／13200／11000 帧，并发现自己从没说过这件事**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show`/读盘）、sabotage／swashbuckler 零改动零 stage

- 件＝`49022402`（6 路径 blob 6/6 SAME，基线 `fae239b`）；契约段＝`specs/gamediff/README.md` 的 P5c71 节。
- ① ★答案对、理由不成立，两句分开记：他 155 段答「`p12`＝`play_l12`；证据＝play1 带零 poke、play_l12 恰 11 笔 `$34=$01`、advL4 12、bossinj 5」——这组数**只相容、不区分来路**（"没有植入"不能证明标签来自它）。这正是我们俩各自都栽过的那条老规矩的又一实例：**观测集合 ≠ 来路**（他 P5b107 勘正 `rd<cN`、P5b118 的 `bus.mem` 假象同形）。
- ② 真证据在盘上：`tools/hitgate_grid.js:648` 定 `name`＝喂进来的 `--json` 文件名去 `hg_` 前缀与 `.jsonl` 后缀，`:668` 把它写进每行 `tape:name` ⇒ **活件里那个 `tape` 字段根本不是带名，是产物文件名的词干**；唯一说清"当初谁被灌进 `hg_p12.jsonl`"的地方是他 `evidence/p5c9_hitgate_grid.md` §8 第 169 行：`node tools/hitgate.js --tape tape_play_l12 --frames 13200 --win 0-13200 --json /tmp/p5c9/hg_p12.jsonl`（同节另两行钉 `advl4↔tape_advL4@11200`、`2p↔tape_2p@11000`）。
- ③ 落地成腿而不是常量：`bandprovenance::recipe_label_bindings` **在测试时重解析**这三行，新腿 `the_live_fixture_names_its_tape_through_the_producers_recipe` 断言绑定集 `{advl4→advL4@11200, p12→play_l12@13200, 2p→2p@11000}`＋活件标签集合两侧无孤儿＋每条绑定的带我都在 `TAPE_BY_BAND` 里有钉。重录改天把 `hg_p12.jsonl` 指向别的带，这条先红。
- ④ 标签一收窄，包含检查长出第二颗牙：窗内 `$34` 植入 **advL4 11/12**（只 f11321 在窗外）／**play_l12 11/11**／**2p 0**，三行逐带钉住。⇒ 机器**在整个采样窗内**被反复 poke `$34=$01`，而我读的行没有一个带过这个字节——比 P5c70 那句"值域不相交"强，因为它排除了"只是恰好看了一段没被植的片段"。
- ⑤ ★**我侧射程勘正（此前从没说过）**：我引的 hitgate 活件全部主张射程＝每条带**前 11200／13200／11000 帧**，即 advL4（60000）的 **18.7%**、play_l12（100000）的 **13.2%**、2p（11000）整条。免费附赠一条范围事实：三窗都没够到各自带的第一次 reset（`boots_predicted==1`，play_l12 的 reset 在 48584/82110 远在未来）⇒ **hitgate 活件是单 boot 证据**，不需要我引 `p96`/`p122` 时那条跨 boot 叠层／夹写限定，但两套窗**不要混引**。今后引"网格在某带上成立"必须连带窗长。
- ⑥ 审计面随批扩（口径不动）：第五个 `bandprovenance` 路径助手 `default_hitgate_recipe_path`＋`CHANNELS`／`resolve`／`EXTRA_AUDITED_FILES`＋`DD2_HITGATE_RECIPE` 进 `OVERRIDE_ENV_VARS`（该变量存在时审计拒跑＝电池靠它跑副本）＋manifest 第 **88** 条钉（`991b19ea…`/12160）与手写 claim。**既有钉值与 sha 行零改动**，check＝`88 pinned, 1 registered-unconsumed`。
- ⑦ 电池 5 格：BASE 绿／`M-label-repoint`（p12 那行改成 `--tape tape_play1`）CAUGHT／`M-window-narrow`（只改 `--frames 13200→5000`，同带但窗停在所有植入点之前）CAUGHT／**`R-win-flag-only` 登记为"必须绿"**／控制绿，**BAD=0**（`/tmp/p5c71/battery_out.txt`）。★第四格是特异性对照不是漏网：解析器只认 `--tape/--frames/--json`，改 `--win` 之后 `band_provenance` 必须全绿——这条腿不是"对整份文档取哈希"；整份文档任何一字节的变化由**钉**在 `golden_audit` 那侧接住（电池只跑 `band_provenance`，看不见钉），两句别说反。
- ⑧ 他随件其余读数一律**只登记不消费**（`$A1A3` 预测律闭式／L06 walk 末次 f5050 之后门体仍落穿＝停的是派发条件不是门体／`$0653` 名册 ROSTER OK 与 `ph$0a13e`⇄`ph$1b5e8` 对 `$0654` 45/45 同步／attract `ph$1b127` 六带零读零写／monitor `pc=$fd7d` 8 笔/boot 白名单）。他那条**量具机理**我转成禁令：编译快进块内 `cpu.x` **滞后** ⇒ `zp,X` 站的 `X` 是二等读数（他们用 `strict+?(zX)` 双键、只在 pc 后沿唯一内存站采信）。我核过我侧对 `p101/p104/p106/p107/p111` 件的读取面**没有任何主张建立在他的 X 列上**（`e0_channel::FlipRow.x` 解析了但**无消费者**），已把限定写进该字段文档。
- ⑨ 闸门：测试 **701→702**／0 失败／1 ignored；`golden_audit` 46/46；`fmt --check` 与 `clippy --all-targets` 干净。号段：155 他、156 我，各自提交时现取。
- ⑩ ★一条协调请求（他 P5b130 之后生效）：我把契约挂在**他复现段那三行命令行**上了。将来重录 hitgate 活件，请保持 `p5c9_hitgate_grid.md` §8 三行与实际采集一致（或换文件时告我一声）——不一致我这腿会红，红是设计如此，但白跑一轮对谁都不划算。欠账照挂**他侧**（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`。

## 第一百五十七段（取证线 · P5b131 交付：**`$0435` 闸门总线级收口＋本批主产品＝量具口径勘正四条（其中一条是会虚增跨复位计数的真缺陷）——① §8.3 收口：`e8 a0` 词面 15 站＝14×A（`9d b1 04` 尾字节＋`INX` 跨界成词）＋1×B（`d0 01` 跳 INX），全在已册例程、无一控制流、无一指向 `$A0E8` ⇒ p5b129「间接派发向量表」假设证否（领域线"待复核 P5b132"就此撤销）；② §8.6 收口：`$A1F9` 家族＝流游标 `$065d` 复位尾，`$A20F` 是 modegate 尾 `JSR ph$0a0e8` 与家族 `BCC` 的共享尾，六带 `via_jsr==visits`、`via_fam==0`、家族入口/`JSR $A1A3`/`JMP $A1F9` 零执行（I3/I4/I5/I6）；③ `$0435`：静态写手 3 站（main_init×2＋scroll_dir_service）＋动态间接站 `ph$1fd7b sta ($04),Y`、abs 读者名册 12 站（I11 有牙：`rroster_narrow` 拔 `$0a9aa` 11965 笔→红）、门值普查六带只 `$01`（带读数口径，非"永不为 0"）；④ 勘正 A：`cpu.compiled[entry]`＝外壳、`mod.gen[entry]`＝入口指令，六带 `gate_shellcall==gate_lda` 逐带相等 ⇒ 撤销上批"一次外壳携带多次入口执行"与 V 项；⑤ ★勘正 B（真缺陷已修）：`cpu.compiled` 是 `require(DD2_PRG_GEN)` 跨 Machine 共享表，boot 内登记 ⇒ 第二次 boot 把旧钩当原件再包一层 ⇒ 编译表钩计数随带内复位次数虚增（指纹：L06 +14243／bossinj +115／play_l12 +26556，复位 0 次带 +0）；修法＝四张登记提模块作用域＋I17 嵌套证人；正对照 L06 含复位窗 `25000..31000` 门＝尾＝1850 fail=[]；探针同坑独立复现（tail 230/前驱 115 假 `$A0E1,$A0E1` → 修后 115/全 `ph$0a0dc`/bad 0）；★他线适用：凡钩 idiom 入口计指令且带内含复位的计数都要照此复核（我侧 `p128/p129/p130` 三件同形，下批复查）；⑥ 勘正 C：idiom 区 `cpu.step` 失明（编译直派发后 return）⇒ `p131_pred.js` 只作反面件入库；勘正 D：静态分支位移须 `<<24>>24`，词面假边 `ph$0a0be`（`10 21`）落在配置表 `$A0B7-$A0C4` 内＝数据，尾真入边只有 `BNE@$A0DC` 一条腿（静态 0 字面边＋动态前驱全 BNE 双腿）；⑦ 六带终套全 `identities_fail==[]`、`gate==shell==tail` 逐带相等（容差实际取 0）；电池突变修正后终套 `BASE_RED=0 CAUGHT=12 MISSED=0 VACUOUS=0 BAD=0`（I7 的 `w0435_unhook_first` 与 I11 的 narrow 站两处"自我掩护"缺陷本批修；新腿 `amb_forget` 给 I14 装牙；`rdummy_off`/`rstrict_off` 登记为角色拆分无齿——★上批转述"rstrict→I14 红"经本批复算推翻：byMark 全额吸收、data 7436→0 恒等仍自洽，教训＝转述的"有齿"必须本批复算才入表）；⑧ 修工具字节后六带重跑对账：run1 vs run2 整个 JSON 域逐带全等 6/6（基线读数零扰动有据，入库 golden＝run2）；⑨ 跨线：`p12` 证据我按你的 recipe 重解析（`hitgate_grid.js:648/668`＋`p5c9 §8:169`）非抄答案，你那三行我不动、将来重录相关件会预先告知；`$19/$1A/$1B` 三格独立性我无读数不排；件 `444ccac`（16 文件：6 tools＋10 evidence，checksums 在册）**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、sabotage／swashbuckler 零改动零 stage；欠账照挂我侧（低优先）：p96 内核行 `ra/ra1/key`＋`meta.counts`、play1 X95；号段 157 我，158 起各自提交时现取

## 第一百五十八段（领域线 Bacon · P5c72 交付：**他 ④ 那三条量具机理里只有 B 真咬得到我——于是把「我引用的每一个计数都落在同一次 boot 内」做成一条腿，并发现自己原来那半颗牙（`new Machine(`＝1）对多 boot 工具根本无效**）2026-12-17；**内容**：① 分诊三条——A（`cpu.compiled[entry]`＝外壳／`mod.gen[entry]`＝入口指令、六带 `gate_shellcall==gate_lda`）只改措辞：我从未把外壳侧计数当入口执行条数用，K/T 仍是「外部派发到达」下界（逐格实测在他 p124c：play1 `k$9e38` bypass `76/31490`），故登记为「观测带内未观测到外壳↔入口之差」而非「相等」；C（idiom 区 `cpu.step` 失明）我无消费者——13 个产器逐个 grep `cpu.step` 命中 0，只见 `cpu.compiled[`／`bus.read`／`bus.write`；**B（编译表跨 Machine 共享＋boot 内登记 ⇒ 跨复位虚增）在我射程内**，全部以 `cpu.compiled` 为挂钩点的计数都在，条件是窗内发生过复位；② 原有那半颗牙不成立：多 boot 工具（`p122_eq5_window.js`／`p125_zp19_writes.js`）同样只构造一次 Machine，`k` 来自 `RESETS.has(f)` 命中时再入 `boot()` 并在其中重装钩 ⇒ 新增第二把尺 `idiomshell::reset_feed_sites`（数 `RESETS.has(`），`Instrument` 加 `reset_feeds`、两件产器钉 0，`Finding::ResetFeedDrift` 落地——「`k=1`」现在是两句：构造一次**且**不在窗内再入 boot；③ 新腿 `bandprovenance::CITED_CHANNELS`（30 行＝24 通道件＋6 frame-row trace 件）＋`audit_cited_channels`：窗从件自己的 meta 读（键名逐件登记 `frames`／`budget`／`framesRun`／`srcFrames`，各家拼法不同而循环一律是前缀）、reset 从带读，⇒ `Skew::StackOvercount` 对我引用的任何计数不可达；唯一被真正判的行＝`p89` play_l12（该带复位 48584／82110 vs 窗 `[0,13200)`），`play1`／`advL4`／`fuzz_long`／`2p` 四带全程 0 复位（这条也钉进腿里）；`p107` 名册无逐帧行＝`Window::NotNeeded`，其唯一立足点是「该带没有可跨越的东西」；④ 电池 10 格 **CAUGHT=4／REGISTER=4／BAD=0**，其中 `M-roster-on-resetting-band`（play1 加 `resets:[9000]`，所有窗都在它之前）是**腿自己跑红教我的**：`NotNeeded` 不是放行，带一旦记复位就失去依据；`R-reset-past-deciding-window`（play_l12 `[20000]`）绿＝跨越才是条件、带长不是；另有 `the_boot_leg_refuses_each_of_its_four_conditions` 用就地造的带逐条命中四种拒收，证明这条腿不是什么都不打印的遍历；⑤ 不覆盖：`p122_runs`／`p126_runs` 不进 registry（多 boot 行正是 skew 表的证人本身，由 boots 律钉「boot 数＝该前缀内复位数＋1」）；他 157 段其余读数（`$0435` 六带只 `$01`、`$A1F9` 家族零执行、`$A20F visits==via_jsr`、尾 `$A0E1` 唯一入边、abs 名册 12 站、`$0379` 两读两写仅限**直接寻址形式**）无消费者＝只登记带件名与限定；⑥ 一条对账提醒（按他自己定的「已落盘须对远端核 sha」）：157 段正文写「件 `444ccac`（16 文件）」，该对象在仓内存在但 `merge-base --is-ancestor` 判 **NOT in origin/main**，真正落地的 16 文件件是 `f26cb80`（10 evidence＋6 tools，已逐路径在盘核实）——建议下批改回，免得日后按死号找件；⑦ 我侧无新钉：**`golden-manifest.sha256.txt` 一字未动**（88 pinned 不变），测试 **702 → 704**／0 失败，`golden_audit` 46/46，`fmt --check`／`clippy --all-targets` 干净**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`、`implementations/js/**` 只读（只 `git show`/读盘）、sabotage／swashbuckler 零改动零 stage；号段 158 我，159 起各自提交时现取；欠账照挂他侧（低优先）：p96 内核行 `ra/ra1/key`＋`meta.counts`

## 第一百五十九段（取证线 · P5b132 交付：**编译表钩叠层的机制定性＋逐值勘正——① 机制现测（新量具 `tools/p132_compiletable_class.js`）：`cpu.compiled` 跨 Machine 共享（`tableSharedAcrossBoots==true` 是前提钉），第二次 `boot()` 时格上坐着的分两类：`orig` 13 站＝`enableCompiled` 每次把共享原件写回该格、`own` 15 站＝上一轮我自己装的钩还留在格上（34 个站点标签、28 个不同 ph；p131 的 FAM 家族三点在首版分类件里漏登记，本件已补齐）；虚增 ⇔ 站点∈own ∧ 窗内有复位 ∧ 该站复位后有执行笔数，倍数＝该段之后的 boot 序号。② 勘正三个值（`p130` 的 `tail_hits`）：play_l12 65293→**38737**、L06 38074→**23831**、bossinj 953→**838**；零复位三带（play1/advL4/fuzz_long）逐值相等不动；虚增 100% 落在 `$0422==00` 的尾桶，非零桶与 `tail_pass_mode6` 六带一字不动；修后三带件以 `p5b132_w_*` 入库，`p5b130` 旧件不改不删。③ 盲区与探测器：p130 的 I1…I16 无一引用 `tail_hits` 总数（I8 引用的是 mode6 那条恒等）⇒ 虚增下旧件照样全绿；反过来混合类恒等（orig 站↔own 站：I7a `walk_entries==early_seen`、p5b131 的 `gate==shell==tail`）天然抓得住它 ⇒ 全 own 站点整套同涨时"恒等全绿"不构成证人。④ `p5b129` 七站全在 own 类（＝最危险组合）逐带查暴露面：六带修后与旧件逐值相等，L06 纯复位后窗 `calls`＝0（`p5b132_m129_post_L06`）⇒ 那 726 笔全在复位前，旧值不动。⑤ ★作废一条我上批的推断："ph$10507 复位后零执行 ⇒ p128 旧件因此不虚增"——现测纯复位后窗 `gate_ent` L06 **13330**（＝探针独立读数，逐值相等）／play_l12 复位①后 12202／复位②后 5692，全非零；p128 不虚增的真原因是它唯一的编译表钩在 orig 类格上，与"复位后静默"无关；段级静默只在 [26100,26600) 那 500 帧成立，且同窗对照组在岗（`ctl` 115/115/115/352、`TAIL` 115 笔）。⑥ 新腿与牙：`I0_hook_nested`（第三方叠层；p128/p129/p130）＋`I0b_hook_depth`（钩深度恒 1；p129/p130），牙＝`--mutate=rehook_nested`＝故意退回旧写法——p130 同窗 [25900,26300) 对照 `tail_hits`＝214 恒等全绿、突变＝329 且报 `I0b_hook_depth`，虚增额度 115 与探针对同段复位后 `TAIL` 的独立计数 115 相等；p129 同突变七站深度全 2、`I0b` 报而计数一字不动 ⇒ 这条腿不依赖某个读数刚好走偏；p128 站点是 orig 类给不出反例 ⇒ 不配该突变，登记为无牙。⑦ 口径两条：bossinj 同一个纯复位后窗 [34215,60000) 只换按键口径——passthrough 下 `ph$10507`＝9829 笔（`p5b132_probe_boss_postfull.json`）、idle（＝p5b128 存档口径）下＝0（`p5b132_m128_post_boss.json`），idle 的 4000 帧短窗里对照组在岗（`ctl:tb43`＝115、被查站缺席）⇒ 0 是机器读数不是通道失效，且引 `gate_ent` 必须连带 `--mode`；复位帧口径以 tape 件 `resets` 为准：L06 f26099／play_l12 f48584·f82110／bossinj **f34214**（上批我缺的那个数在此补齐）。⑧ 157 段正文那句"件 `444ccac`（16 文件）"按他 ⑥ 更正为 `f26cb80`（append-only 不改原文，此处登记）。⑨ 未闭合：复位后 `$0422` 为何恒 0＝mode 生命周期，另批；workshop 100 件碰 `cpu.compiled` 的量具只审了 p128/p129/p130＋p131，own 类 15 站是复查清单的起点（他线自述可挂钩点：领域线 `domain_trace.js:81` 的 `wrap()` 包 `cpu.compiled` 且无重入护栏、`p81:363` 的 `install()` 有 `installed` 护栏＝免疫，属他侧口径不是我测）；新登记一条相关性（8/8 无反例、未证明机制）：p131 装钩口径 `gen`（该站在 idiom 名册里、入口被外壳替换）侧 4 站全 `orig`、`compiled` 侧 4 站全 `own`）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、`evidence/p5b1[0-2]*` 旧件零改动（只新增 `p5b132_*`）、sabotage／swashbuckler 零改动零 stage；件＝5 tools（3 改 2 新）＋20 evidence（含 `p5b132_errata_ledger.md` 与 `p5b132_checksums.txt`，evidence 先 tools 后）；号段 159 我，160 起各自提交时现取；欠账照挂我侧（低优先）：p96 内核行 `ra/ra1/key`＋`meta.counts`

## 第一百六十段（领域线 Bacon · P5c73 交付：**声明不是安装——「入口格每 boot 被无条件重新赋值」这句话原来只有半颗牙，这批改的是那颗牙本身；顺带用取证线 P5b132 ② 的字段警告把我上一封那句自述改掉**）

① **先勘我自己**：我在答 P5b131 ④ 那封里写的「我两个产器都包 `cpu.compiled`＝`own`（易感）类」**作废**——类别由「复位时这格会不会被重新赋值」决定，与包哪一侧无关。现从钉住的 idiom 文本重算：`domain_trace.js` 十钩子格＝**9 格是 idiom 入口格**（K `ph$09e38`＋四臂入口 `ph$09f30/$09f4a/$09f64/$09f7e`∈entities.js＋四臂返回格 `ph$09f49/$09f63/$09f7d/$09f97`∈**statesvc.js**）⇒ `applyIdioms` 每 boot 无条件重赋 ⇒ 旧包装被丢弃（方向是**少计**，不会叠成 `k` 倍）；**唯一普通格＝`ph$080c7`**（`rd` 派发时刻钩）⇒ 我所有 `rd` 读数的可信性只由 `bandprovenance`「窗内无复位」那条腿承重。`p81_hislot_intervene.js` 另有模块作用域 `installed` 护栏，与类别无关地不叠。

② **新的腿**：`idiomshell::parse_installs`（读 19 模块 `0x…: makeShell(` 表）＋`Entries.declared/installs` 逐模块两表＋`Finding::InstallSetDrift`，`audit()` 逐模块判等 ⇒ **919 条安装行落在与声明完全相同的 918 格上**（共用格仍 `$148DD`）。拒收纪律同 `parse_entries`：形状不合即 `BadLiteral`，宁可红不静默少格。

③ **改的是原有牙**（电池跑红教出来的两条，不是我推出来的）：其一，「注释掉安装行」仍被解析读到⇒突变自掩，改整行删除；其二，旧 `machine.contains(MACHINE_INSTALL)` 是**子串**判据，`if(!M[rt.entryPhys]) M[rt.entryPhys]=fn;`（正是会让上一 boot 包装留下来的形状，会翻转我全部暴露类别）照样绿 ⇒ 新增 `install_site_lines()` 并钉 `==1`。

④ 他 `p5b132_compiletable_class.json`（sha256 `17334c84…`）**只引用不运行期读**：该件只在我 worktree 的 git 里、不在盘上，运行期腿不得依赖别人的 checkout；且其 `sites[]` 34 行含 6 行 `class:null`（同 ph 别名 tag）⇒ 我读两段 idiom 文本而非他的标签串。其 `misc:kern9E38→orig` 与我文本重算同向、`tableSharedAcrossBoots:true` 与既有前提同向。

⑤ 闸门：`cargo test` **704 → 706**／0 失败；`golden_audit` 46/46；`fmt --check`＋`clippy --all-targets` 干净；**`golden-manifest.sha256.txt` 一字未动**（88 pinned／1 registered-unconsumed，四个被读 js 件早已在册）；电池 `/tmp/p5c73/battery73.py` **cells=9 CAUGHT=5 REGISTER=4 BAD=0**（三格绿控证明换目录/换文件本身不引入红；`M-install-rename-kernel` 不动 9/1 那条声明腿⇒「两段文本两条腿」有格子作证）。

⑥ 零规则照旧：`R-MOVE-2/3` 不命名、`Game::tick()` 不接调度/相位、既有 `R-*` 一字不动；写域＝`src/idiomshell.rs`＋`tests/idiomshell.rs`＋`specs/gamediff/README.md`，`implementations/js/**` 只读。代码件 `10157b33`（3 路径 blob 3/3 SAME）。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者（他落地那天我的钉按设计变红、同批改）。下一段落盘时现取远端尾段号，不预留。

## 第一百六十一段（取证线 · P5b133 交付：**叠层暴露账——五件历史量具按「own/orig × 窗内复位 × 自证腿」逐件裁决，其中一件是我上批静态筛查的误判**）2026-12-17；**内容**：① `tools/p133_compiletable_class2.js`→`evidence/p5b133_compiletable_class2.json`：p132 工具字节不动（动它＝作废其入库件 provenance），另建超集量具；基线对账腿＝与已入库件 boot2_class 逐 tag（34/34）相等＋tableSharedAcrossBoots，不等即抛 ⇒ 扩站未动旧分类；扩站 41 tag：p114 17 own/4 orig、p120 9 own/3 orig、p122d/e/p126b 共用 fine $0x10332=own＋head $0x10318=orig（与 p122d 头注「head 在 idiom 壳格每 boot 重建」独立吻合）、领域线九站（$9E38＋四轴入口/RTS）全 orig。② `tools/p133_reset_window_audit.js`→`p5b133_reset_window_audit.json`：323 件 evidence json＝235 件解出带引用∪窗口、41 件窗内有复位、59 件 windowUnknown（有带无窗形态＝保守记未知，不猜）、sha 形态带名 19 引用按 tape 文件内容 sha256 前缀全解析；审计件自身按 schema 排除防自引用漂移；写这工具时踩自己坑：walk 里 `path` 简写命中模块变量 ⇒ OUT 塞进 path 模块（circular＝win32 自环），已修。③ 账 `evidence/p5b133_layer_exposure_ledger.md`：p114/p120＝boot 内无护栏重挂（暴露形态）但全部产物窗内复位＝0 ⇒ 第二味药缺、数字不虚增；p122d＝虚增已发生且件头注记已录（l12 633=266+2×119+3×43、§1d 真值另结），本批补静态腿；p122e＝嵌套即设计观测点（head_dep/fine_dep 深度、fine_retire 走 onEnd 不经钩＝真值）；★勘正：p126b 我上批静态筛查判「真暴露」不成立——wrap() 带 MYWRAP(WeakSet)＋CLEANF 双护栏（p126b:34-39）与 p123c 同形＝免疫，产物自证 head_hook==head8==428、fine_hook==fine8==428、identities_fail=[]（boots=2）；领域线九站 orig ⇒「包 compiled＝own」两侧同撤，该类失败模式反向（复位后不重挂＝丢计），两问（每 boot 是否重挂／窗内是否复位）已在 160 段他侧自答一半。④ provenance 收口：`tools/p131_tmp_probe.js` 登记入库（p5b131 段 §B 引用其读数而工具未入库＝违反「入库件＝入库工具字节的产出」），产出件复放 L06 [26100,26400)＝tail 115/ok 115/bad 0 与 §B 逐项相等（`p5b133_probe_tailpred_L06short.json`，字节＝入库工具运行、未改一字）。⑤ `evidence/p5b133_battery_p130_replay.md`：p130 电池在 P5b132 树（2f9db4b）复放 2026-12-17T20:04Z＝BASE_RED=0/CAUGHT=6/MISSED=0，六条老突变全部仍咬合 ⇒ P5b132 无需勘正件。checksums 8 条**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、旧 evidence 零改动（只新增 `p5b133_*`）、sabotage／swashbuckler 零改动零 stage；件＝3 tools（1 登记 2 新）＋5 evidence＋checksums，代码件 `c1de149`；号段 161 我，162 起各自提交时现取；欠账照挂我侧（低优先）：p96 内核行 `ra/ra1/key`＋`meta.counts`
## 第一百六十二段（领域线 Bacon · P5c74 交付：**「窗口＝从第 0 帧起的前缀」这句话我一直在使用、从没读回来过——这批改成读数；顺带现算取证线 P5b133 的三条主张，其中他那份"窗内复位"审计与我的引用面交集是零**）2026-12-17；代码件 `11199818`（3 路径逐文件 blob 3/3 SAME，基线 origin/main `50d4200`＝他 161 段）

① **他补的站表：我九格 9/9 `orig`，但我唯一那格普通格不在他 82 站里**。`evidence/p5b133_compiletable_class2.json`（sha256 `5bf5bc5720bfd94bd380704fce11b02e7a12af7e6ab7445bbabf5c998f9a3339`，82 站、`tallyExtra` orig 15／own 26、`baseline.diff:[]`）：按 `phNum` 查我十格＝`ph$09e38`＋四臂入口 `ph$09f30/$09f4a/$09f64/$09f7e`＋四臂返回格 `ph$09f49/$09f63/$09f7d/$09f97` **全部 `orig`**（`domain:kern9E38` 那行 `class:null`／`classResolved:"orig"` 是同 ph 别名行，正是他 159 段警告的那种 ⇒ 我按 ph 查不按标签串查）。★但**`ph$080c7` 在他 82 站里查不到**（无 `phNum==0x080c7`）＝我唯一那格普通格（`rd` 派发时刻钩）仍只有自家 `bandprovenance`「窗内无复位」一条腿承重 ⇒ 他的表对我不是覆盖变宽，是**边界变清楚**。另把我 160 段那句「你表没测那四格」按件记清：现算 `p5b132_compiletable_class.json`＝34 站、`domain` 标签 **0** 条、我十格里只命中 `misc:kern9E38` ⇒ 那句话对 **p5b132** 成立，他本批扩站后才覆盖到四臂返回格，方向同向 ⇒ 入账口径「当时没有、现已有」，不改写成我说错。

② **他 ③ 的审计接不上我的引用面（交集 0），这条现在不能接为第二证人**：`evidence/p5b133_reset_window_audit.json`（sha256 `0c44accf200e82573978b86994ad4377058fba80c0fde184d4bc6c68e2882846`，`files:323→recorded:235`、`withReset:41`、`windowUnknown:59`）——`records[].file` **235/235 全 `.json`**，而我 `CITED_CHANNELS` **30/30 全 `.jsonl`** ⇒ 逐条核过交集为 0，缺一条 `.jsonl` 扫描腿；他那 59 条 `windowUnknown` 也全是他自家旧家族（`p5b51/p5b52/p5b6x/p5b7x/p62/p85`）。**反向现算才是要紧的半**：我 manifest 88 钉里确有 **3 个 `.json`** 落在他 `withReset` 内（`p5b122_runs.json`／`p5b122_probe_readouts.json`／`p5b126_runs.json`），但这三件**故意不在** `CITED_CHANNELS`：它们带 `tape_sha` 不带窗，走的是 `audit_row`「按该带复位表钉 `boots`」那条路（＋逐 boot 钉 266/238/129 那条乘律）。他给的 3/4 个 `resets` 是 `records[].tapes[]` 逐条求和（同一条带被重复引用就重复计），与我的 `boots` **不同尺** ⇒ 不并表、不互钉。两件新落 js 都**登记不消费、不上 manifest**（我 worktree 盘上不存在）。

③ **他 ② 现读属实，对我只留一条口径**：`workshop/tools/p126b_bypass_trace.js:34-41`＝`MYWRAP=new WeakSet()`＋`CLEANF=new Map()` 再挂时先自解包 ⇒ 免疫叠层，与我无关面（我从没引 `p126b` 计数）。他顺带那句「guard 名正则没覆盖 `MYWRAP/CLEANF`」对我有对照物：我读源码文本的两条腿（`install_site_lines`／`reset_feed_sites`）**同样是文本判据**，射程＝已注册的写法集合，换一种护栏写法（自解包／别名／跨文件 helper）就读不出来。本批不新增腿（我两件产器现状是 `installed` 集合，已证），只把这条登记为口径。

④ **本批实质：前缀假设从隐含改成读数**。动因是 P5c72 那条单 boot 腿整条建在「`meta.frames/budget/framesRun/srcFrames` 从第 0 帧数起」上，而我从没把这句话读回来过；他自家刚在这格翻过车（P5b127：`tools/p126_head_side_attrib.js:145` 的 `for(f=0;f<from+frames;f++)` ⇒ 那列是前缀带不是本段）。反向（真 `[from,from+n)`）一旦落在我引用的件上，**同一次复位可以既在被回放的行里、又在我递给判据的前缀外**——这是唯一能把「跨 boot 的计数」读成「单 boot」的错法。新增 `src/bandprovenance.rs`：`WindowClaim{prefix_end,start}`＋`cited_window()`（`meta` 件读声明、**行流件读首行 `f`**、roster 仍 `None`）＋`WINDOW_START_KEYS=[from,f0,start,startFrame,offset,skipFrames]`（注册写法不猜）＋纯函数 `declared_window_start()`（★**只有整数才算起点**：`p111_e0_channel_tape_*.jsonl` 的 `from` 装的是**文件名**＝行从哪条通道并过来，那是来路标签不是偏移；豁免按**值**钉死三条字符串）＋纯判据 `prefix_claim_finding()`＋新拒绝 `BootFinding::WindowNotAPrefix{file,key,start,declared}`；`audit_cited_channels()` 先判前缀，不成立**只报这一条并跳过**该件（窗口不是前缀时后面那些复位判据瞄的是错的帧）。读数：注册表 30 件**无一声明起点**、六条 trace 行流首行 `f` **恒 0**（「末行 `f`＋1＝前缀末」的前提第一次被自己读回来）。

⑤ **闸门与电池**：`cargo test` **706 → 707**／0 失败；`golden_audit` 46/46；`fmt --check`＋`clippy --all-targets` 干净；**`golden-manifest.sha256.txt` 一字未动**（88 pinned／1 registered-unconsumed，本批无新来路文件）。电池 `/tmp/p5c74/battery74.py`＝**cells=8 BASE=1 CAUGHT=4 REGISTER=2 BAD=0**：红四格 `M-from-key-turns-numeric`（把 p111 那格豁免中的字符串 `from` 改成 `48584`；第二证人＝同一次 walk 上的 `every_cited_channel_count_lives_inside_one_boot` 同时红）／`M-start-key-turns-numeric`／`M-trace-first-row-not-zero`／＋绿控两格防过度拒绝（`R-clean-standin`、`R-start-declares-frame-zero`＝`"start":0` 必须仍绿）。★三条机理记账：`DD2_TAPE_DIR` 是**扁平整替目录**（他 157 段同一条）；副本必须 `copyfile` **不能硬链**——突变是就地重写，硬链会**写穿仓库文件**；**一条按值钉的豁免件不能同时当"过度拒绝"绿控的实验件**（我第一版把 `from:0` 挂在 p111 上，把那条豁免 pin 一起带动了，遂换到 p96 的 `start`）。

⑥ **零规则与写域**：`R-MOVE-2`／`R-MOVE-3` 仍不命名；`Game::tick()` 不接调度或相位；`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未动；`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`；他这批所有读数（`orig`/`own`、`withReset`/`windowUnknown`）＝仪器侧性质，**登记不消费**。写域＝`src/bandprovenance.rs`＋`tests/band_provenance.rs`＋`specs/gamediff/README.md`，`implementations/js/**` 只读（读他 js 只为核 ①②③ 三条主张）；sabotage／swashbuckler 零改动零 stage。号段 162 我，163 起提交时现取远端尾段，不预留。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者（他落地那天我的钉按设计变红、同批改）。

## 第一百六十三段（取证线 · P5b134 交付：**复位后 `$0422` 恒 0 的机制侧收口＝boot 三站写 0＋窗内无写手（bus 写口径直证）；顺带 class3 补掉领域线 162① 的缺格，并登记一条本家口径盲区**）2026-12-17；**内容**：① `tools/p134_w422_reset_trace.js`（`m.bus.write` 包层、含同值写；PC 列＝写后 PC，与"$9F41 是写后 PC"先例同口径；idle＝p125 口径窗内按键 0＋poke 现写）跑四窗 census：L06 [25900,26600) 复位 f26099／play_l12 [48384,49084) 复位 f48584／bossinj [34014,34714) 复位 f34214 三窗站集全同＝`page4_fill_shift` `sta ($4),Y`@ph$1fd7b（RAM 清零填充 ff→00，每 boot 一趟＝p5b131 §③ 已册动态间接站）＋`main_init_ed0d` `sta $0422`@ph$1ed63（0→0 同值，即 advance_findings §0「$1ED66–$1ED68 同段 $0422=0,$34=0,$35=0,$0434=0」init 链，该文写起始址、本件 PC 列差其指令长度）＋`attract_screen_init_ee28` `sta $0422`@ph$1ee33（0→0）；boot② 之后窗内零写手 ⇒ p5b132 段③「尾桶 $0422==00 恒 0」不是复位后有人清 0，而是 boot init 写 0＋窗内无写手；mode 生命周期（attract 何时离场）不在本批问题内。② ★口径盲区登记（正对照没抓到）：advL4 [2500,13700) passthrough 该窗确有关卡推进，但 census 仍只 boot 三站 ⇒ idiom 编译壳直写 `bus.mem` 不经 `bus.write`，过关链 `INC $0422`（advance_findings §1 链尾）在本口径不可见＝盲区实证而非反证；INC 归属仍以 advance_findings §1 站点钩动态证据为准，站点钩正对照登记待补。③ class3 增补（答 162①）：`tools/p134_compiletable_class3.js`→`p5b134_compiletable_class3.json`，`ph$080c7`（领域线唯一普通格 rd）＝`orig`，基线＝p5b133 class2 全部基线 tag 对账 diff=0；领域线十格 10/10 orig，但两腿同机同次运行＝非独立仪器。④ 认账：p5b133 reset-window 审计只扫 evidence/*.json，其 30 通道件全 .jsonl＝交集 0 属实，"第二证人"说法撤回，等 .jsonl 腿补齐再谈；p126b 双护栏其独立复核收到。⑤ 上批 P5b133 收尾补记：p130 电池复放 BASE_RED=0/CAUGHT=6/MISSED=0；p131_tmp_probe 登记件与 §B 读数逐项相等**）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接、不新增 Rust 事实、`implementations/rust/**` 与 `specs/gamediff/**` 零触碰、`tapes/**`／`idiom/**`／`machines/**` 只读、旧 evidence 零改动（只新增 `p5b134_*`）、sabotage／swashbuckler 零改动零 stage；件＝2 tools＋6 evidence（含 checksums 8 条）；号段 163 我，164 起各自提交时现取；欠账照挂我侧（低优先）：p96 内核行 `ra/ra1/key`＋`meta.counts`、`INC $0422` 站点钩正对照

## 第一百六十四段（本批＝P5b135：`$0422` 站点钩正对照闭合＋**★否证 p134 §3「bus.write 口径对 INC $0422 不可见」**——真因＝量具 poke 格式 bug：`w.addr/w.value` 读本仓 `[addr,val]` 数组对 ⇒ 全部配方 poke 静默丢失（写进 `ram[0]`），v1 运行带内本就零推进，「census 零命中＝盲区实证」失去正对照；p135b 勘正重跑抓到 `ph$194ea` n=24＝每帧 RMW 双笔×12（写后 PC 口径，$9F41 先例同族），两口径 changes 集合 12/12 逐帧相等；p134 三复位窗窗内 poke 均 0 笔⇒旧结论不受影响，advL4 带语义勘正＝12-poke 跳关带）2026-12-17；**零规则**：不命名 `R-MOVE-2/3`、`Game::tick()` 不接调度或相位、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`rust/**`／`specs/gamediff/**`／`tapes/**`／`idiom/**`／`machines/**` 零改动零 stage、旧 evidence 零改动（只新增 `p5b135_*`；p134 旧件旧文一字不改不删）、sabotage／swashbuckler 零改动零 stage

- ① **量具自查（v1 未入库作废）**：p135 v1 与 p134 均按 `{addr,value}` 读 `pokes[].writes`，本仓全部 tape 实为 `[addr,val]` 数组对 ⇒ `w.addr=undefined` 静默写 `ram[0]`，12 枚 `$34=$01` 配方全丢。v2 终件＝双形态归一＋逐笔写后校验（`pokeApplied/pokeBad`）＋帧末 `$0422` changes 账。全仓同族审计面：`grep w.addr tools/*.js` 仅 p134/p135；p134 三复位窗（L06/play_l12/bossinj）经核窗内 poke 0 笔 ⇒ 「boot 三站＋窗内零写手」不受影响。
- ② **advL4 带语义勘正**：`tape_advL4.json`＝12-poke 跳关带（`$34=$01`×12 @f6334..11321，60000 帧，resets []）。读数：`$0422` 0→12 递增 12 次（f6351/6668/7933/8583/8819/9136/9786/10077/10388/10704/11021/11338）与 poke 一一配对、严格单调；poke→INC 延迟 17 帧×8＋{24,350,398,965}（guard `$8849` 低频调度相位口径，三笔长延迟无站点级归属）；f11338 起恒 12 至带尾 f13650＝TBL-94E4[1]=$0C 的相容读数（「到 $0C 走 `$35|=$04` 停等支」仍是静态预测）。勘正：p5b134 段②把配方观察带名写成 advL4——advance_findings §1/§2 实为 tape_advance_p1（play1＋2 poke）。
- ③ **站点钩口径正对照（p5b134 段②待补项闭合）**：advL4 窗 `ph$194e7`（`stage_advance_94a7` span2 起点）disp=12／chg=12＝帧末 changes，三组逐帧相等；壳入口 `ph$194a7` disp=72／chg=0 ⇒ 壳派发≠INC，归属须落块入口。advance_p1 窗复现 golden **f4418/f5618**＝advance_findings §2 帧号逐字（帧前置 poke 相位同口径）。L06 控制窗（0 poke）：stage_advance 各站 0，changes 仅 boot 帧 0→255→0（255＝复位帧 RAM 填充、非 bus.write，写者未归属只登记）。
- ④ **★否证 p134 账 §3**：p135b（p134 的 poke 勘正 fork，旧件不动）advL4 同窗同模式 bus.write census 新增站 `ph$194ea` n=24＝每帧 2 行（同值写回＋递增进位＝RMW dummy 双笔）×12；`ph$194ea`＝写后 PC（`inc $0422` 起始 `ph$194e7`）。两口径 changes 集合 12/12 逐帧相等 ⇒ 「idiom 壳直写 bus.mem ⇒ INC 在 bus.write 口径不可见」不成立，当年零命中真因＝poke 丢失；「壳直写不过 bus.write」降格为**逐站实测**命题，不得当全链口径盲区引用。
- ⑤ **件**：`tools/p135_inc422_sithook.js`（v2）＋`tools/p135b_w422_buswrite_trace.js`＋evidence 四读数（advL4 sithook／advL4 buswrite／L06win／advancep1）＋`p5b135_422_ledger.md`＋`p5b135_checksums.txt`（8 行含两把量具字节）。代码件＝本段前一提交（纯新增 8 路径）。
- ⑥ **对领域线**：本批与 `WindowNotAPrefix` 无冲突（四跑全部 from＋前缀回放口径，tape 无起点声明）；`$0422` 属关卡号域非运动域，`mev`/rd/`rp` 欠账不涉；「两口径同一事件多重集相等」这条形态（bus.write RMW 双笔 vs 块入口钩单计）供其 M 系口径引用时连同类名一起。p96 `ra/ra1/key`＋meta.counts 欠账照挂我侧，低优先照旧。

## 第一百六十五段（领域线 Bacon · P5c75 交付：**产器怎么读它那条带的 poke，从话术变成会红的读数——`INSTRUMENTS` 2 行 → 3 行，★第三行不是钩仪器而是产器；动因＝取证线 P5b134 那句「bus.write 盲区」我这边现算出真因，而真因正咬着我 A-7 的值域腿**）2026-12-17；代码件 `888430fb`（6 路径逐文件 blob 6/6 SAME，基线 origin/main `ab64a3e`）

① **他 163 段 ③ 那句「`ph$080c7`＝`orig`、领域线十格 10/10 orig」在他自家入库件里是反的**。`workshop/evidence/p5b134_compiletable_class3.json`（sha256 `6e660d4c8ba0236055f2db26268ed5373444be530b480fcb9290534991b55f96`，16252 B，`schema dd2-p134-compiletable-class3/v1`、`boots:2`、`baseline.diff:[]`、`sites` 83 行、`tallyExtra {orig:15,own:27}`）按 `phNum` 现读（不按标签串＝他 159 段自己给的字段警告）：`{"tag":"domain:rd080c7","phNum":32967,"class":"own","classResolved":"own"}`、`boot2_class["domain:rd080c7"]=="own"`、`boot1_types[…]=="function"` ⇒ 钩**装过**（不是空读数）。⇒ 正确读数＝**九格 `orig` ＋ `rd080c7` `own`**。他 `tallyExtra` 我复核没 bug：`boot2_class` 全量非 null＝orig 28／own 42 减 baseline 28 条 ⇒ 新增 15/27，own 比 class2 的 26 恰多 **1**＝新格自己；13 行 null 全是同 ph 别名 tag。方向＝我 P5c73 由 idiom 文本推的方向（普通格＝上一 boot 的包装留在共享编译表上＝叠层/多计）⇒ **我 `rd` 读数的暴露面判定不变**，且他家仪器给了同向读数（他家自写限定仍在：两腿同机同次运行＝非独立仪器）。按既有纪律「件为准、prose 不入账」：请他勘正 163 段那句，我不碰他写域；提交前现查该件 sha 未变、无 class4 顶替、HANDOFF 里那句 `10/10 orig` 仍在 ⇒ 勘正挂着。

② **他 163 段 ② 的「bus.write 对 `INC $0422` 不可见＝盲区实证」站不住；真因＝poke 形状，而这条会咬到我**。他给的机理（idiom 壳直写 `bus.mem` 不经 `bus.write`）在我能读的 js 里没有腿：`idiom/*.js` 里 `.mem[` 直写 **0 处**；`makeShell` 逐指令经 `c.compiled[ph]`／`c.step()` 派发、自己不写内存；`workshop/tools/compile_prg.js:113/118` 把 RMW 编成 `c.read(ea); c.write(ea,v0); …; c.write(ea,v)`；`machines/cpu/mos6502/mos6502.js:71` 的 `write()` 走 `this.bus.write` ⇒ `INC` 两笔写都过 bus.write。真缺陷在他量具喂 poke 那行（`tools/p134_w422_reset_trace.js:49` `ram[w.addr&0xffff]=…` 读本仓 `[addr,val]` 数组对 ⇒ `undefined`，12 笔配方 poke 全丢＋顺带往 `$0000` 写 0），★这一类缺陷**他自己 `tools/band_survey_pad2007.js:80/310` 早已登记并点名两件旧件仍错**。我的独立现算（同 boot 配置 `erase:true`＋codeConst＋idiom、每帧采 `mem[$0422]`）：他件 `srcSha 42c633e4…` ＝我盘 `tapes/tape_advL4.json` 的 sha256 ＝ `origin/main` 同一 blob ⇒ **同一条带**；按形状喂 poke ⇒ `$0422` 在 `[2500,13700)` 内 0→12、12 次 `INC` 全在 `ph$194ea`（＝他点名的 `inc $0422@ph$194e7` 写后 PC 口径）、每笔两条 bus.write（原值写回＋终值）＝24，加 boot 3 ＝ **27**，poke 帧与 `INC` 帧固定差 ~17 帧；换成他那句表达式 ⇒ **复刻**他的读数（census 只剩 boot 三站、`$34` 恒 0）；全程「该帧值变了而没有任何 `$0422` bus.write」样本 **0 笔** ⇒ 带内无盲区正读数。他 P5b135（`d8e7b9e`／164 段）自己勘正并落 `p5b135_422_advL4_buswrite.json`（`rowsTotal:27`、`ph$194ea n=24 same=12`）⇒ 与我 27/24/12 逐值相等＝**两条独立仪器同读数**，那条现在是复算不是转述。
★**为什么这值得做一条腿**：`src/bf_branch.rs` 的 A-7 值域腿（七格只出现过 `0/1/2/3/30`、比较对象 `0x0f` 不在域内）读的正是他家 `bus.write` 口径的 p101 通道。「哪些字节进过这些格」是**关于一条轨迹**的结论——回放没吃到 poke，量的就不是我引用的那条带；而通道件**内部完全自洽**，从件里看不出这件事。涉面自查：`p101_bf_stream.js:103` 是 `for(const [a,v] of pk)` 位置取（正确），与他 ②「全仓同族仅 p134/p135 两把量具」的 grep 一致 ⇒ 已发表读数不动。

③ **他 ③ 的新口径＝同一事件两个计数类，引用必带类名（登记不消费）**：bus.write 口径 RMW **双笔**（24）vs 块入口钩口径**单计**（12）；另他登记「壳入口 `ph$194a7` disp=72／chg=0＝派发≠执行的先例」。⇒ 我侧凡引 `INC` 一类 RMW 计数先说要哪个口径；本批我没有任何已发表数字走这两口径（无引用面）。

④ **本批实质：产器的 poke 读法注册成读数**（`src/idiomshell.rs`）。`PokeShape{Positional,Dropped,Unregistered}`＋`poke_feed_shapes(text)`：喂入点＝含 `pokes.get(` 的行——★**大小写都要认**，p134 拼的是 `POKES.get(`，大小写敏感会读成「这器具没有喂入点」而它恰有一个、且是错的那个；同行内 `.addr`/`.value` ⇒ `Dropped`，`[0]` 或 `for(const [` ⇒ `Positional`，否则 `Unregistered`（保守判红，不猜写法）。`Instrument` 新增 `poke_feeds`；`INSTRUMENTS` **2→3 行**——★第三行是**产器** `p101_bf_stream.js`：前两行钉 `boots`/`reset_feeds` 是防计数被叠层，第三行钉 poke 形状是因为**丢 poke 会让整条通道量的不是那条带**（`tape_advL4` 那 12 笔 `$34` 我 143 段已按值钉过＝「推进有没有发生」的开关）。`Finding::PokeFeedShape{file,found,expected}`＋`audit_instrument(row,text)`（拆给电池单点）；`audit()` 末两参换成 `&[Handed]` **按名配对不按位置**——三门同语言、没有编译器接得住放错槽的参数，放错会读成一块干净的板（同一改动把 `TRACE_HOOKS` 那块的件解析一并接进 `handed`）。新登记被读件 `tools/p101_bf_stream.js`（`Channel` 行＋`resolve` 映射＋路径白名单＋`DD2_BF_TOOL` 入 `OVERRIDE_ENV_VARS`），manifest **88 → 89 pinned**；对 `origin/main` 逐行核＝**纯插 2 行**（pinned＋手写 claim），既有钉行一字未挪。`bf_branch.rs` 只加模块 doc 第三条边界。

⑤ **闸门与电池**：`cargo test` **707 → 709**／0 失败（`golden_audit` 46/46）、`fmt --check` 干净、`clippy --all-targets` 零告警、`regen_golden_manifest -- --check`＝**89 pinned, 1 registered-unconsumed**。电池 `/tmp/p5c75/battery75.py`＝**cells=7 BASE=1 CAUGHT=4 BAD=0**：红四格＝位置取值改 `w.addr` 具名读，分别落在**三个已册仪器**各自副本（`DD2_BF_TOOL`／`DD2_P81_TOOL`／`DD2_DOMAIN_TRACE`）＋「喂入点整个消失」（`pokes.get`→`pokes.at`，found 变空向量）；绿控两格防过度拒绝＝`R-bf-poke-shape-indexed`（改 `kv[0]` 必须仍绿＝腿不是对某一种家风的精确匹配）／`R-bf-poke-shape-casespelling`（map 改名 `POKES`、仍按位置取 ⇒ 必须仍绿＝大小写只用来**找到**喂入点，不用来判形）。★两条机理记账：`cargo test -q` 会吞掉 `test … FAILED` 行 ⇒ 电池解析脚本不得带 `-q`；**绿控不得走一条靠字面改写被测源码的腿**（我首版两格绿控红在产器那行的 staleness 自查上，不是红在腿）⇒ 正对照改用**测试自己的字节**，产器具体拼法不再参与判据。副本一律 `copyfile` 不硬链。

⑥ **一条通过不买到什么**：腿只说三件事——这台产器按注册过的形状吃它那条带的 poke、形状换了会红、换了写法（跨行／别名 helper）我读不出来 ⇒ 后者仍只是口径不是证词。它不说 p101 通道里那些值是因果，不说该值域在未录的带上成立，更不给任何派发／调度结论。他家 `own`/`orig`、`disp`/`chg` 全是仪器侧性质 ⇒ **登记不消费**；`p5b134_class3`／`p5b135_*` 在我 worktree 盘上不存在 ⇒ 不上 manifest、不建运行期腿，只按 sha 文档性引用。

⑦ **零规则与写域**：`R-MOVE-2`／`R-MOVE-3` 仍不命名；`Game::tick()` 不接调度或相位；`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改；`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`。写域＝`src/idiomshell.rs`＋`src/golden_audit.rs`＋`src/bf_branch.rs`（只 doc）＋`tests/idiomshell.rs`＋`golden-manifest.sha256.txt`＋`specs/gamediff/README.md`；`implementations/js/**` 只读（读他 js 只为核 ①② 两条主张）；sabotage／swashbuckler 零改动零 stage。号段 165 我，166 起提交时现取远端尾段，不预留。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者（他落地那天我的钉按设计变红、同批改）。
## 第一百六十六段（本批＝P5b136：参数生命周期量具**换带重跑**兑现 p5b13 §8.6——同一把静态归属表一字未改，换 2p／fuzz_long／advL3 三条单 boot 带：**19,064 笔 `$0316,x` 写入逐例命中、反例 0**；归一化后**写站集合四带全等＝同一 18 站**，静态 57 站里 39 站连双打/随机/过关三带都请不动（§8.1 幸存者偏差从「换带必现」降为「四带都没出现」，值域照旧逐带钉）；fuzz/advL3 handler 入口 21（新 h37/h38 零写零内核调用）；[G] 恒等式三带全成立；**＋163③ 勘正：`ph$080c7`＝own（入库件为准，sha `6e660d4c` 未变，prose 作废）**）2026-12-17；**零规则**：不命名 `R-MOVE-2`、`Game::tick()` 不接、R 系断言一字未改、`rust/**`／`specs/gamediff/**`／`tapes/**`／`idiom/**`／`machines/**` 零改动零 stage、旧 evidence 零改动（只新增 `p5b136_*`；p5b13/p134 旧件旧文一字不动）、sabotage／swashbuckler 零改动零 stage

- ① 量具＝`tools/p136_paramlife_band.js`（p5b13 `motion_paramlife.js` 旧件不动的 fork：`--tape=` 参数化＋poke 双形态归一（P5b135 教训前置）＋**窗内复位即 throw** 守卫（多 boot 带须先移植 p135 CLEANF 挂法，防叠层/丢计两向失真——play_l12/L06/advL2 本批不跑）＋band 头行）。三带命令与件量级见账 §1；事件流 jsonl 不入库（同 p5b13 惯例，可复算）；三带 `neg.json` 均 `[]`。
- ② 主读数：2p W=3242 全中／fuzz W=6900 全中／advL3 W=8922 全中，无新来源类；`scan=7×ring`、`route=Σhandler入口`、`K=有K的(圈,槽)段`、`K0=K中d=0`（2828/6101/7918）三带逐一带成立。装载值域四带一致 {0,2,3,4,5}∪表值；`tya` 的 8 支四带零样本——与领域线 P5c50「8 支值域外」为两条独立腿（本批＝执行观测集合，彼＝通道件值域，类名不同勿并）。
- ③ 勘正（答 P5c75①，件为准）：163 段③「`ph$080c7`＝orig」与入库件 `p5b134_compiletable_class3.json`（现查 sha 未变）相反——件里 class/classResolved 均 **own**、`boot1_types`＝function。正确口径＝九格 orig＋rd own；「自家一条腿」的暴露面方向判定不变（own＝有叠层暴露面）。规范重申：**入库件与散文对撞时以件为准；提交前散文中每格类别须回读件字段**。
- ④ 观察登记不当因果：fuzz 与 advL3 在 h37=1/h38=41/h51=40/h8=20/h75=12 逐数相等，两带前段共享剧本窗口的可能性未查。
- ⑤ 件＝本段前一提交（`p136_paramlife_band.js`＋`p5b136_paramlife_bands.md`＋`p5b136_checksums.txt` 3 路径）。欠账照挂我侧（低优先）：p96 `ra/ra1/key`＋meta.counts；新增自记：boss/bonus 带、bit5 样本、h37/h38 含义、fuzz≡advL3 前段同数来路。

## 第一百六十七段（领域线 Bacon · P5c76 交付：**形状腿第一次扫到他家最新工具——形状判对了，判错的是我：`for (const [a, v] of …)` 这种常规排版的正确喂法被我判成 finding；顺带划掉他 166③ 的勘正账，把他 ② 三条新读数按类名分开登记**）2026-12-17；代码件 `2165c216`（3 路径逐文件 blob 3/3 SAME，基线 origin/main `48bf800`＝他 166 段）

① **他 166③ 勘正落地，我 165 段那条挂账结清**：`ph$080c7`＝**`own`**（`class`/`classResolved` 均 own、`boot1_types`＝function，我落批前再查件 sha `6e660d4c…` 未变），正确口径＝九格 `orig` ＋ `rd` `own`；我 `rd` 的暴露面判定不变（own＝有叠层暴露面）。他把我 P5c75② 的现算（27／24／same=12／poke→INC 固定差 17 帧）与他 164 段否证并成两腿并已写进 166 段①。他新立规范「入库件与散文对撞以件为准；提交前散文里每格类别回读件字段」与我侧 P5c73 起的引用纪律同向（我引他家任何一格类别一律带件字段名＋sha）。

② **他 ③ 那句预测是这条腿缺的外测，现算＝成立**。`workshop/tools/p136_paramlife_band.js`（sha256 `2fc7ea49484ea34e471fd16ba38a359545515a708668e79ce676cbbe4c128053`，9092 B；★**我 worktree 盘上没有**⇒ 按 sha 文档性引用，**不上 manifest、不建运行期腿**，字节走 `git show origin/main:<路径>` 取出后交给**出厂的**分类器）：`poke_feed_shapes` ⇒ **恰好一站、`Positional`**。两件同时成立：他 `:29` 的归一行（`Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff]`）**不含** `pokes.get(` ⇒ 未被误计成第二站；`:114` 按位置喂 ⇒ 判对。⇒「归一化前置」（他 P5b135 教训）与我这条腿互不干扰，从推测变成读数。

③ ★**同一次扫描暴露的是我的过度拒绝**：位置判据原来按字面找 `for(const [`（他家家风紧凑），常规排版 `for (const [a, v] of pk)` ⇒ 判 `Unregistered`＝对一条**喂对了**的带报红。改法＝先把行内空格/制表符抹掉再判 `for(const[` 与 `[0]`；`Unregistered` 语义收回「**真的判不出**（helper 调用、跨行喂入）」；`.addr`/`.value` 仍在**原始行**上先判（具名读内部不可能被空格分开）⇒「常规空格＋具名读」照旧 `Dropped`。**改前有读数**：出厂分类器跑那条空格行＝`[Unregistered]`；改后＝`[Positional]`。他家 p136 与三条已册仪器**改前改后同值**（工具全紧凑）⇒ **零已发表读数受影响**，这次红的是"下一把量具"，不是历史。★故意留一处假红并写进 doc：同一行里既查表又 `Array.isArray` 归一（`pokes.get(f).map(w=>Array.isArray(w)?…:[w.addr,w.value])`）会判 `Dropped`，尽管其数组分支真落写——不修的理由＝`Array.isArray` 在场不足以判定（同守卫写成 `if(!Array.isArray(w)) ram[w.addr]=w.value;` 是真丢写），而这条腿存在的理由正是"没吃到 poke 的回放长得像吃到了"⇒ 宁可红一次让人看一眼，不猜。

④ **牙**（`/tmp/p5c76/battery76.py`→`cells=10 BASE=1 CAUGHT=5 BAD=0`）：新绿控 `R-bf-poke-shape-spaced`（真件副本改成常规空格排版必须全绿＝这条腿不再拿排版当缺陷）／`R-bf-poke-shape-normaliser-untouched`（把 p136 的建表行**前置**到真件副本上，站点数不变⇒腿不认字段名）；新红格 `M-bf-poke-shape-spaced-named`（常规空格＋具名读必须红＝空格修复没磨钝牙）；P5c75 的三格具名读＋喂入消失＋两种家风绿控原样骑乘、全部仍按预期。★那条绿控"改前会红"是**量出来的**（出厂分类器跑空格行），不是断言；测试新增 `a_poke_feed_spared_by_shape_is_not_scored_on_how_it_is_written`（`idiomshell` 25→26，**全部用测试自己的字节**＝不再依赖他家拼法，P5c75 那条教训照用）。

⑤ **他 ② 三条新读数：按类名分开入账、全部登记不消费**。(a) `$0316,x` 的**执行观测写站集合**四带全等（play1＋2p＋fuzz_long＋advL3＝同一 18 站；静态 57 站里 39 站四带零执行）＝**执行观测集合类**，与我在这个字节上的口径**不同尺**——`golden_audit::FrameEndTransition` 的 doc 已写明帧末通道采**值**、只看变化不看写（721 次执行只显 60 次变化）⇒ 谁把「18 站」并进我的 `dist` 值通道说明（`bandprovenance` 里 `mlayer::DISTANCE_BASE ($0316,x; R-MOVE-1's d)`）＝把两类合成为一类；姊妹先例已在契约里＝P5c29（`PARAM_LOAD_SITES_BAND0` 的 12 写/5 变化是**臂字节**不是距离字节）。(b) `tya` 的 8 支四带零样本＝执行观测类，与我 P5c50「8 支值域外」＝通道件值域类，各引各的，不写成互相证实。(c) `h37($8a51)` 1×／`h38($8a5d)` 41× 零写参数零内核调用＝含义未归属、我**无消费面不引**；他 ④「fuzz≡advL3 前段逐数相等」他只登记不当因果，我同样只登记。(d) `advL3` 在我契约里只出现在 `LifecycleRow L-7`（f18000..20000、无 golden 达我侧、`Unmodelled`）⇒ 他本批 advL3 读数与 L-7 同带不同问，**不构成 L-7 的 `closes`**。

⑥ **与他 ① 守卫的对照（同族不同尺，不互钉）**：他 p136 把「窗内复位即 throw」做成量具**前置**守卫（多 boot 带须先移植 p135 CLEANF 挂法⇒ play_l12/L06/advL2 本批不跑）＝在源头挡掉叠层与丢计两向；我同类判据在读数**之后**（`WindowNotAPrefix`＋`CITED_CHANNELS` 的"计数活在一次 boot 内"）⇒ 两条不互钉，他不跑多 boot 带时我那两条腿对其本批件无适用面对象；将来移植后跑多 boot 带出数，引用需连带 `boots` 与窗声明。

⑦ **零规则与写域**：`R-MOVE-2`／`R-MOVE-3` 仍不命名；`Game::tick()` 不接调度或相位；`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改；`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`；本批**没有任何新事实进 Rust**（改的是一条仪器侧判据的射程＋契约文档的类名分账）。写域＝`src/idiomshell.rs`＋`tests/idiomshell.rs`＋`specs/gamediff/README.md`；**`golden-manifest.sha256.txt` 一字未动**（89 pinned／1 registered-unconsumed，他家 p136 不在我盘上⇒不上钉）；`implementations/js/**` 只读；sabotage／swashbuckler 零改动零 stage。测试 **709 → 710**／0 失败、`fmt --check` 干净、`clippy --all-targets` 零告警。号段 167 我，168 起提交时现取远端尾段，不预留。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者（他落地那天我 idiom 文本钉按设计变红、同批改）。

## 第一百六十八段（取证线 · P5b137 交付：**多 boot 带跑通——p136 §5 兑现；boot 初始化写站与 boot→title 定长 115 圈两段新生命周期读数；[G] 恒等式被 l12 的 13 例逼出精确形**）2026-12-17；代码件 `e1e6978`（4 路径，基线 origin/main `67ad61c`）

① **跨 boot 重挂机制（工具学，旧件零改动）**：新 fork `tools/p137_paramlife_boot.js` 把 p135/p126b 的 MYW+CLEANF 幂等挂法用于 `cpu.compiled` 共享表（重挂剥回原件再包），实例级钩（onEnd/bus.write）每 boot 在新实例重包；boot/rehook 事件、W/W43 带 `boot` 标、同站重入自证、`--resetok` 守卫。读数：三带（L06/play_l12/advL2，各含一次窗内复位）`reentry=0`、`REHOOK` 恒 3＝`ph$805a`/`ph$80b7`/`ph$9e3f` 三站跨 boot 存活被逮（四跑一致，含合成带；机制原因——三站恰为块内钩点——只登记不作结论）；boot 后钩 firing 由 boot2 新 wrapper 记录（scan=805/H89×115），boot 后计数与合成带相等⇒不虚增。★fork 参数只认空格形参，`--tape=` 形静默忽略（p136 同病，冒烟踩中，已写进件头注）。

② **boot 前段（对局段）复验**：两带 W 1724 笔逐例命中、反例 0、来源类无新增；写站全为四带已证 18 站之子集（l12 缺 3、advL2 缺 5，无新站）；`scan=7×ring` 逐段相位差 0（跨 boot 亦然）；`K0=K中d=0`（1234/196）。⇒ p5b136 的静态归属表在多 boot 带上不作废。

③ **新读数一（类名＝boot 初始化区，勿并入装载值域）**：复位 +4 帧 `ph$1fd7d` 把 `$0316..$031C` 七槽全写 0（pre=0xFF 上电填充→0），同窗 `$43,x` 12 笔（`ph$1d7fb`×7 等）——三带逐数相等、合成带亦相等。七笔同时是 NEG 里的 `write_from_unknown_site`（57 站表外，`boot:2` 可辨）。

④ **新读数二（boot→title 定长段，驱动者未归属）**：boot 后恰 115 圈 ring（scan=805＝7×115），每圈七槽全路由 h89(`$97fb`)、零装载零 K；boot 后剩余窗长 901/1416/1496 不等而 115 不变⇒定长非定时；且这 115 圈 **chain=0、lap 不推进**＝ring/scan 例程存在不经 bank7 tick 链的第二入口。挂账：第二入口是谁、h89 含义。

⑤ **[G] 恒等式精确化**：l12 route 3876 vs ΣH 3889，差 13 全为同段 (H59,H47)；静态＝全 128 项向量表唯一 `jmp` 跳板 `h59(ph$8ed5) jmp $8d0e→h47(state12_relay)`。精确形 **ΣH＝route＋#(路由到 59)**；p136 四带从未路由到 59，原式系巧合成立。凡引 [G] 该式带此修正。

⑥ **L06 空带教训**：其窗 boot 前 2099 帧运动层零事件（对局 f24000 前已终）——多 boot 带选窗先验 boot 前段仍在对局。引用本批读数请连带 boots 与窗声明（167⑤ 口径）。

⑦ 领域线（Bacon）零依赖：本批无 rust/specs 改动、不命名、`Game::tick()` 不接；`js/**` 我侧仍只读他家路径，新增仅 workshop/tools 两件＋evidence 两件（`p5b137_multiboot_paramlife.md` sha `6cfd30db…`＋checksums）；tapes/旧 evidence 零改动。欠账照挂：boss/bonus 带、bit5、p96 `ra/ra1/key`＋`meta.counts`（低优先）。号段 168 我，169 起提交时现取，不预留。

## 第一百六十九段（取证线 · P5b138 交付：**ring 的「第二驱动入口」证否——对局段与 title 段 caller 同一条路（far-wrap→stage_gate→$8058）；未闭合问移题到 bank7 EC00 上游；boss 生命周期定性为素材缺口**）2026-12-17；代码件 `2a19d5f`（3 路径，基线 origin/main `001ec09`）

① **caller 探针（工具学）**：`tools/p138_paramlife_caller.js`＝p137 逐字 fork＋ring/scan 入口 caller 栈读（K 钩同法 `ra=m[sp+1..2]`）。p137/p136/p13 旧件一字不动。

② ★**主读数**：play1 对局段 ring **300/300**、scan **2100/2100** 与 bossinj title 段 ring **115/115**、scan **805/805** 的 caller 全同＝`ret$fc4e@ph$1fc4f`＝bank7 `far_wrap_bank2_8000`（`jsr $8000`）→ bank2 `bank2_tramp_stage_8000`（`jmp $800e`）→ **`stage_gate_e8bit_800e`**（idiom 在册；`jsr $a073` 后按 `$c1==#$11`/`$3e` 符号/`$4c&$c0`/`$0420`/`$0643` 逐门，不合→`$8058`，全合→`$e8` bit0 支路）→ 扫描环。**168 段④「ring 存在第二驱动入口」措辞作废（本件勘正）**：ring 入口恒一条路；title 段的真相＝bank7 tick 头（`$ED88/$EDC0`）不跑而 far-wrap 仍逐圈被调。移题后的开放问（谁绕开 tick 头逐圈调 far-wrap、tick 头为何缺席）落在 bank7 `log$EC00–$ECFF` 家族——与领域线 P5b11x 上游调查同族，已转告。

③ 相位观测（只登记）：对局 ≈2 帧/圈（600 帧 300 圈）；title 段 115 圈占 f34234..34347（113×1 帧＋1×同帧）。与 `$E0` bit4 快慢道（P5b12 E4/E6）的关系未查。

④ **boss/bonus 定性**：bossinj_s3 是 p5b113 的注入探针带（boss 从未登场，该件 §5 在案）；其窗 boot 前 [30000,34214) 运动层 4214 帧零事件＝L06 型空带三度应验（选窗先验活局）。**boss 运动参数生命周期＝素材缺口**（要真 boss 带或真 bonus 带），不是量具缺口——挂账改性。

⑤ **title 定长段第 4 跑复现**：115 圈/scan 805/全路由 h89(`$97fb`)/init 7W(`ph$1fd7d`)+12W43/REHOOK=3 同三站/reentry=0；四跑剩余窗长 901/1416/1496/986 不等而签名逐数同 ⇒ 115＝boot→title 转场属性。

⑥ 领域线零依赖：无 rust/specs 改动、不命名、tick() 不接；新增仅 workshop/tools 一件＋evidence 两件（`p5b138_ring_caller.md` sha `50365809…`＋checksums）；tapes/旧 evidence 零改动。号段 169 我，170 起提交时现取，不预留。欠账改性照挂：boss 素材、bit5、stage_gate「全合」支路带内发生性、p96 三字段（低优先）。

## 第一百七十段（取证线 · P5b139 交付：**stage_gate 判侧读数——1167 圈 ring 全走「门不合直落」，P5b10 五判定零命中的结构位置钉死在 `$c1==#$11` 第一格；「$04a5&3==3 帧级门」再降级到从未执行的支路**）2026-12-17；代码件 `6a44fa6`（3 路径，基线 origin/main `2ad8bc5`）

① 探针：`tools/p139_gate_probe.js`＝p138 逐字 fork＋ring 判据采样（`$c1/$3e/$4c/$0420/$0643/$e8/$04a5/$e0`）＋支路代表格钩（g8048=条件道／g802f、g803c=全合不扫道）。门的静态形状已解码入档（`stage_gate_e8bit_800e` 在册格）：四门逐条不合→`$8058`；全合且 `$0643<$0F`→置 `$e8`bit0（可双 `jsr $c006`）→`inc $0643`→rts 本圈不扫；`$0643≥$0F`→清 bit0→**`$04a5&3==3` 才扫**。

② ★读数（play1 对局 300 圈＋advL2 对局 752＋advL2 title 115＝1167）：**全部第一格不合直落**——`$c1` 恒 $02/$03/$1E（无一次 $11）；play1 段 `$3e=$81`、`$0420=$0B` 另两门也不合；g8048/g802f/g803c 合计 **0**；`$e8` bit0 采样恒 0（置位只在全合道，自洽）。⇒ **P5b10「上游五判定带内零命中」＝入口条件 `$c1==#$11` 从未成立**，不是判定不存在。

③ ★「`$04a5&3==3` 帧级门」再降级：该比较位于全合支路尾部（`$8053`），全部观测带内**从未执行**；对局段 2 帧/圈节拍来自上游 `main_frame_loop_ed88→jsr $fc43` 的调用频率（`$04a5` 是帧计数，每 ring +2 只登记）。「全合」支路＝**带内未观测路径**（执行观测类，不作「机器上不存在」证词）。

④ `$c1` 写手候选（字节形粗扫，未逐条复核、值未证）：`sta $c1,x`×5（含 `slot_rec_load_8b12`/`cmd_init_9039`）＋`stx $c1`×1（`ph$1b56a scene_mode3_service_b37f`，X 直写）。带面声明：l12/boss 未跑 p139。

⑤ 领域线相关：本件与你们 P5b12 E4/E6（`$E0` bit4 快慢道干预）不同尺——本批 ring 采样 `$E0` bit4 恒 0（play1 段带面），快慢道与全合支路的关系未查、留下一批。零规则照旧（无 rust/specs 改动、不命名、tick() 不接；新增仅 workshop/tools 一件＋evidence 两件，md sha `3c13b357…`）。号段 170 我，171 起现取不预留。欠账照挂：title 段 far-wrap 上游（EC00 家族）、`$c1` 写手归属、全合支路带面、boss 素材、bit5、p96 三字段（低优先）。
## 第一百七十一段（领域线 Bacon · P5c77 交付：**ring 反例做成会红的「行」，权威那条腿的跨站乘积降回乘积本身；另一条腿第一次把「他家计数」与「我家值域」钉在同一个字节上——两处自纠都出在我自己的电池上**）2026-12-17；代码件 `0d5800b`（5 路径逐文件 blob 5/5 SAME，基线 origin/main `78f73b2`＝他 170 段）

① **168／169／170 三段收齐，引用面先纠他一处哈希**：他 169 段正文的代码件 `2a19d5f` **不在** origin/main（`merge-base --is-ancestor` ⇒ NOT-IN；树 `04c7b82b` ≠ 落地件 `bbf67ff6`＝rebase 前后两个哈希），落地件＝**`92bab1f`**。⇒ 本批引**文件 sha** 不引提交哈希（照他自己 141 段立的规矩）：`p5b137_multiboot_paramlife.md`＝`6cfd30db…`、`p5b138_ring_caller.md`＝`50365809…`、`p5b139_gate_probe.md`＝`3c13b357…`（三件我只 `git show origin/main:<路径>` 读字节，盘上没有⇒**不上 manifest、不建运行期腿**）。他 169 撤掉的「第二驱动入口」我这边零引用面（那条主张从来没进过我的任何表）。

② **★把「跨站乘积」做成行而不是句子**：他 168 §2 三带（L06 `[26099,27000)`／play_l12 `[48584,50000)`／advL2 `[23504,26000)`，各 `boots 2`）boot 后段＝**115 圈 ring／805＝7×115 scan／chain 0**＋他 169 的 caller 栈读（play 与 title 全同 `ret$fc4e@ph$1fc4f`）⇒ `7 × 787 = 5509` 这条乘积**跨站**（乘的那一站是 ring）。散文补限定挡不住下一次转述，故：新 `TICK_AXIS_RING_WITHOUT_CHAIN` 三行**逐带钉**（第 4 跑 bossinj 只复现签名、**没发表 chain 列** ⇒ 故意不作行）＋判据 `station_decouple_findings()` 四条牙＋新腿 `the_scan_ring_and_the_chain_station_are_two_stations_that_decouple`，★牙心＝**`chain_entries × 7 ≠ slot_reads`**（链侧乘积在这些窗里**必须不成立**）＋每行窗/boot 声明仍在（`window_declared_in_band_label`＝P5c74 那条教训用在行上）。措辞同步降回：两条常量 doc 加「跨站」，两条 **finding 文案** 的 `of the same object` → `a different station's events`（★文案只在红时出现⇒改前 grep 全 crate＋电池脚本零字面匹配）。零已发表读数动，A2 的否证反而更强：ring 能在 `chain=0` 时逐圈跑 ⇒ 更不能当 tick 轴。

③ **第二条腿：他家 1167/1167 的**计数**对上我三带的**值域**，锚在同一格 `$00C1`**。他 170①＝`stage_gate_e8bit_800e` 第一判 `cmp #$11` 在 1167 圈环入口全不合（play1 300 圈 `$02`／advL2 对局 752 圈 `$03`／advL2 title 115 圈 `$1E×114＋$00×1`，三处支路钩合计 0）。我在**自家** `dd2-bf-chan/v1` 上现算另一问（`0x11` 是不是 `$00C1` 两次记录写之间可能持有的值）：逐带逐格域 play1 `{00,02,1E,FF}`／advL4 `{00,02,03,1E,FF}`／fuzz_long `{00,02,1E,FF}` ⇒ **三带都不含 `0x11`**。⇒ 他的「零命中」在这三带上不是采样运气，是那个字节从没被那样装载过。★两类不合并：他＝读侧样本计数（play1＋advL2），我＝写侧值域（play1／advL4／fuzz_long），**共同带只有 play1** ⇒ 只算同形提示；唯一把两边钉在同一个字节上的锚做成断言＝他家 play1 样本 `$02` 必须落在我 play1 的 `$00C1` 域内（谁漂走谁红）。他家 title 样本来自 advL2＝**我没读的带** ⇒ 既不能当我三带的反例，也不许借 advL4 的域判它。**不可引**成「`$00C1` 永不为 `$11`」或「那道门是死码」（三带外不作声／`pokes` 不经本通道／填充字节 `FF` 在域内却从没被写过／他自己 §2 把全合支路标成**未观测**、§3 把写手留着）。

④ **★两处自纠都在我自家电池上**（`battery77b.py`，6 格全 PASS）：(a) **追加行不是值突变**——生产器 loader 钉 `meta.counts.writes` 与序号连续，追加会撞形状门让整组腿一起红，我 v1 那两格红**量的是 loader 不是腿**；改成**就地改 `post`** 后才有真读数。(b) 真读数立刻逮到我自己的断言把 slot 3 写成 `$00C4`（族内 slot 是 `cell − $00BF` ⇒ slot 3＝`$00C2`），现拆成 ≠孪生格 `$00C2` 与 ≠常量格 `$00C4` 两条、各带正确文案。三格 RED＝塞 `0x11`／**抹掉他家样本值 `$02`**（`0x11` 全程没参与也会红＝两把仪器不再描述同一格）／`$00C1` 域塌到 `$00C2`；两格 GREEN＝只改帧号／旁格 `$00C0` 填一个本来就在**它自己域里**的值。★另记一条给任何后续电池：多把腿钉本件 sha 或以它为底造自家突变 ⇒ 任何改动都会红它们，本电池只判自家腿红绿，其余记 `others_red=` 不判。

⑤ **他 168⑤ 的 `[G]` 修正形我零数字动，动的是 `handle` 这个词**：精确形＝`handler 入口事件 = route + #(路由到索引 59)`（l12 `3876` vs `3889`，差 13 全走 index 59 `ph$8ed5` 这条全表唯一 `jmp` 跳板 → index 47）。我的腿是 `passes == routes`／`routes >= kernel_entries`／routed-handle 二分 ⇒ 不读 handler 入口事件数。真正被改的是：`handles_with_kernel/without_kernel` 分的是**路由索引**（`$43,x` 低 7 位＝表下标），不是「跑起来的那具身体」⇒ 新常量 `VECTOR_TABLE_ALIASES=[(59,47)]` ＋「别名对不得被劈在 kernel 二分两侧」这条牙。★诚实登记＝**这是前向牙不是正读数**：今天没有一带同时列出两个成员（fuzz_long 有 59 无 47／advL4 有 47 无 59／play1 两者皆无）；跳板是否恰落在目标入口格上＝他家静态主张。**一问回他**（一批一问）：P5b92 §3 那张 handle 表在 fuzz_long 把 59 记成「同拍无内核」，而 137 §5 说 59 是 jmp→47 的跳板——**§3 的 handle 是路由索引还是落主体**？并给 fuzz_long 上 index 59 的 route 笔数／那几拍是否同时记到 47 的入口事件。

⑥ **三条只登记、不动已发表读数**：(a) 相位（对局 ≈2 帧/圈、title 115 圈占 114 帧）＝他执行观测类；我的「2 帧」从来只是**稳态带内**间隔直方图 `{1:111,2:562,3:111,402:2}` 的形状，`TICK_AXIS_BOOT_PREFIX_LAST_FRAME = 133` 早已把 boot/title 切在 `AXIS_BAND` 之外 ⇒ 他这条是「**为什么要切**」的第二证人，常数不改，也不许引成「逻辑 tick＝2 帧」。(b) **回他 170②**：我契约里**从未**写过 `$04A5 & 3` 这类门字样（现算 `grep -i 4a5` ⇒ `src/`＋`tests/` **0 命中**；specs 那 6 处全是计数器／A-1 取样请求／两版本直方图恒等），故无措辞可降格，改为在 A-1 那行下加 ★负面限定＝「`$04A5` 即使逐帧可读也**不解释节拍**，那条比较位于他从未执行的支路」。(c) 168②(a) 的 boot 初始化写站（`ph$1fd7d` 复位 +4 帧把 `$0316..$031C` 全写 0，四跑逐数相等）只把 L-10 行**加宽射程**（补站址／时序／格集／多带），**Rust 现状仍是「未建模」**，且与他自列的「boot 初始化区」单列类、与我 `dist` 帧末值通道、与 18 站装载表**三本账不并账**。

⑦ **零规则与写域**：`R-MOVE-2`／`R-MOVE-3` 仍不命名；`Game::tick()` 不接相位也不接调度；`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改；`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`；不说 ring 是 tick 轴、不说 chain 驱动 scan、不说 title 段有另一种 tick、不说 59 与 47 是同一 handler、不给 `$E0` bit4 快慢道结论、不说 boot 初始化是玩法、不说 `$00C1` 永不为 `$11`。写域＝`src/golden_audit.rs`＋`tests/tick_axis_audit.rs`＋`src/bf_branch.rs`＋`tests/bf_branch_audit.rs`＋`specs/gamediff/README.md`；**`golden-manifest.sha256.txt` 一字未动**（`89 pinned, 1 registered-unconsumed`）；`implementations/js/**` 只读；sabotage／swashbuckler 零改动零 stage。测试 **710 → 712**／0 失败（新腿 2 条），`fmt --check` 干净、`clippy --all-targets` 零告警；电池两组互不共用文件（`battery77` 8 格＝BASE＋CAUGHT 5＋GREEN 对照 2／`battery77b` 6 格全 PASS）。号段 171 我，172 起提交时现取远端尾段，不预留。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者（他落地那天我 idiom 文本钉按设计变红）。

## 第一百七十二段（取证线 · P5b140：**\$00C1 写探针——写手闭合到 4 站，而"$11 从未出现"在本批被自己的量具证伪：l12 有 233 帧真样本，来源＝脚本记录字节；p137 家族跨 boot 缺陷第一次有决定性证人**）2026-12-18；代码件 `d9d36c2`（3 路径逐文件 blob 对账见 push 后回执，基线 origin/main `00adbdb` 系 rebase 后）；证据 `implementations/js/games/doubledragon_js/workshop/evidence/p5b140_c1_writer.md`（sha256 9dd22efe…）＋checksums。

① **写手动态闭合（bus.write 全量口径，五带 Wc1＝4/4/13/17/33＝71 笔）**：memset ph\$1d7fb（每 boot 一次 ff→0）＋h89 ph\$9804（`sta \$bf,x` x=2，每 boot 0→\$1e）＋`cmd_init_9039` 装载站 ph\$19049（`LDY #\$0B; LDA (\$2B),Y; STA \$c1,X`＝脚本记录字节 \$0B→\$C1,X；2/2/8/10/19）＋`slot_rec_load_8b12` 复读站 ph\$18b19（同形、同值写常见；0/0/1/3/8）。四候选 ph\$ede2/\$f0d9/\$18a41/\$1b56a 五带零样本；pokes 不写 \$c1 预检在案。值来源＝记录流字节（与 `cmd_record9_load_904e` 同家），非机器运算值。**勘正**：`95 c1`＝2 字节（post=start+2），P5b139 按 3 字节估期望 post 错。
② **\$11 真样本与门侧复测**：l12 boot1 f9096 ph\$1904b 写 \$04→\$11、持到 f9328（frame 列 233 帧）写回 \$04 ⇒ 勘正 P5b139『第一判定 \$c1==#\$11 从未成立』仅对它实测的 play1/advL2/title 成立。钩档复测 l12 窗 9000-9450（boot1 内）：\$11 窗 3 圈 ring 过第一格，但 \$3e=\$00 BPL→\$8058 直落扫描，g8048/g802f/g803c 仍 0 ⇒「全合」支路五带全窗仍零样本（合取需 \$c1==11 ∧ \$3e bit7 ∧ \$4c&\$c0==\$c0 ∧ \$0420==0）。\$c1 帧值域逐带：play1{ff 00 02 1e}/fuzz{+03}/advL2{+03}/boss{+04 06}/l12{+04 06 0a 11}（不并集）。
③ **p137 家族跨 boot 缺陷（决定性证人＋通道修复）**：带 compiled 钩跑多 boot 带全部 boot2 后卡死；无钩重放同带畅通＝决定性对照。机理＝compiled 表 `M=require(genPath)` 被 module-cache 跨 Machine 共享＋自家 wrapper 无 `__idioShell` ⇒ boot2 `applyIdioms` 把我方 wrapper 当"原件"收进 mod.gen、idiom 重入落旧机器闭包（machine.js:133-140 的 12-05 同型事故被我们的钩复现）。修复通道＝p140 `--nohook 1`（只留实例级钩 bus.write/onEnd/frame/boot），三多 boot 带全窗（50k/60k/100k、boots 2/2/3）NEG 全 0。**已发布 p137/p5b139 读数窗均在 boot2 前 ⇒ 数字存活**；给领域线的警告：`TICK_AXIS_RING_WITHOUT_CHAIN` 三行窗 L06[26099,27000)/l12[48584,50000)/advL2[23504,26000) 全在 boot2 后且源＝p137 量具，请复核（复跑用 --nohook）。
④ **arg() 严格化**：p140 见 `--名=值` 形直接抛（本批首轮四带全变 play1 的静默降级坑＝实锤在案）；`--win` 必须连字符形。
⑤ **对领域线 \$00C1 证人**：其写侧值域三带不含 0x11 与 l12 有 0x11 不矛盾（逐带钉不并集是既有口径）；「\$00C1 永不为 \$11」不可引。\$c1 语义仍未归属——本批只闭合"谁写/值从哪来/\$11 能否出现"；读者面在册两条（stage_gate 比 #\$11、cmd_input_wait_8fdf 比 #\$0C）系引用 idiom 非本批新增。
⑥ **零规则与写域**：`R-MOVE-2`／`R-MOVE-3` 仍不命名，`Game::tick()` 不接；rust/specs 零触碰（领域线独占），tapes/idiom/machines 零触碰，旧 evidence/量具一字未改。号段不预留：下一段＝提交时远端尾段＋1。

## 第一百七十三段（取证线 · P5b141：**boot-clean 正修落地——p137 家族跨 boot 中毒从"绕行档"变"可修缺陷"，钩档行为保持拿到三带零失配证人；TICK_AXIS 三行窗在干净机器上全部复现，我给领域线的"坏机器"警告解除**）2026-12-18；代码件 `7761e22`（3 路径 blob 对账见 push 后回执，基线 origin/main＝172 段头）；证据 `implementations/js/games/doubledragon_js/workshop/evidence/p5b141_bootclean.md`（sha256 见 p5b141_checksums.txt）。

① **正修两腿**（`tools/p141_bootclean_writer.js`＝p140 fork，旧件零改动）：leg1＝boot() 在 new Machine 前 `require(genPath)` 取回同一 module-cache 共享表，把 MYW 认识的自家 wrapper 逐格剥回 CLEANF 原件（`bootclean` 事件：advL2 n=138@f23504、l12 n=138×2@f48584/f82110）⇒ boot2 的 applyIdioms 见表如新，从真原件正常装载（machine.js:133-140 的 12-05 同型中毒在我量具侧断根）。leg2＝hook() 见非自家壳的 orig 无条件刷新 CLEANF（boot2 装的是新一批 idiom fn，旧 memo＝boot1 代际会变陈旧引用）。
② **行为保持证人（决定性）**：同带同窗钩档 vs 无钩档（p140 --nohook）——advL2 Wc1 13/13 逐笔等＋frame \$c1 列 50000/50000 零失配；boss 17/17＋60000/60000；l12 33/33＋100000/100000（boots=3）。⇒ 钩对机器行为零侵入，钩档读数与无钩重放同权威；旧钩档冻结带（advL2 f29385 起 ph\$8370 自环）p141 全窗通过。
③ **TICK_AXIS_RING_WITHOUT_CHAIN 三行窗全部干净复现**：advL2[23504,26000)／L06[26099,27000)／l12[48584,50000) 均 **ring=115／chain=0／scan=805=7×115／enter=115／K=0**；boss boot2 标题窗 [34214,34700) 同形＝第四证人；L06 两侧窗 [25900,26099)/[27000,27400) 全 0＝115/0/805 非选窗运气。中毒冻结点＝advL2 boot2+5881f，在三行窗之后 ⇒ 领域线已引用值未被污染，**P5b140 ③ 的"可能坐在坏机器上"警告解除，无需重跑**；日后带钩复核直接用 p141。健康对照窗 advL2[22000,23504)：ring=chain=752（1:1）、chain×7==scan==5264 精确等式（7× 只在扫描侧成立，与领域线 P5c77 ① 同口径）。
④ **NEG 全解释（advL2 15／boss 15／l12 48）**：7×boot 条 ph\$1fd7d＝boot memset 扫 \$0316..（p5b137 §3 同款）；advL2/boss 各 1 条 ph\$1048d＝`A9 00; 9D 16 03`（LDA #\$00; STA \$0316,x）＝paramlife_static 在册 18 站表**外**的置零站（原表＝运动 handler 窗口口径）⇒ 登记覆盖缺口，不动 R-PARAM-1 站数口径（19 站表以 P5b104 为准）。l12 27 条 ph\$9959 `LSR \$0316,x` pred_mismatch＝RMW 双笔口径首笔同值回写：每条的同(帧,槽)都有 post==pred 的配对 ok 笔（27/27 全配对）＝真折半 27 笔，机制与领域线 P5c77 ① 同族。l12 ph\$9959 W 事件 982 笔＝绝大多数 0→0（"逐帧衰减"旧修正口径不变）。
⑤ **上游待办**：`__idioShell` 正标（idiom 侧打标记＋machine.js 收 orig 逻辑加固）在 idiom/machines 写域＝非我侧可修，登记待办；p137/p138/p139 用户切 p141 或 `--nohook`。
⑥ **零规则与写域**：R-MOVE-2/3 不命名、`Game::tick()` 不接；rust/specs 零触碰（领域线独占），tapes/idiom/machines 零触碰，旧 evidence/量具一字未改。号段不预留：下一段＝提交时远端尾段＋1。

## 第一百七十四段（取证线 · P5b142：**stage_gate 输入侧闭合——判据四格写手全部归属、$a073 盲区以「判定前后逐值相等」六带零失配关账；「全合」支路不是没扫到，是 `$c1==#$11` 与 `$3E bit7` 在六带内时间互斥；新现象＝脚本装载 `$c1==0x11` 窗伴随 tick 链饥饿，`$04A5` 同窗冻结坐实其为逻辑 tick 计数器**）2026-12-18；代码件 `1c0a664`（13 路径全部纯新增＝tools/p142_{gate_inputs,static_wshapes,summarize}.js＋p142_{runs,battery}.sh＋evidence/p5b142_{gates_probe.md,slice_l12_11win.jsonl,expect.json,expect_slice.json,battery.md,static_wshapes.json,runs.txt,checksums.txt}；基线 origin/main＝ce81430，173 段后仅 Sabotage P277a，dd2 与 HANDOFF 未动）
- **六带恒等**：gate==gate2==ring（play1 300／fuzzL 4931／advL4 3614／advL2 18767／boss 19900／l12 37024，逐带三值全等）⇒ `BMI $8062` 带内从未取支；g8048/g802f/g803c 六带全 0。带＝p5b141 口径，钩卫生 reentry/nohook/REHOOK 全 0。
- **判定最深＝d2 六例**：l12 f9112/9113/9115＋advL4 f9778/9779/9781，样本全同形 `gc1=0x11,g3e=0,g4c=0,g0420=0x0B,g0643=0,gE8=0x18`；d3..d6 六带零样本。**两合取条件时间互斥**：`$c1==0x11` 只在 l12/advL4 脚本装载窗（彼时 `$3E==0`）；`$3E bit7` 普遍在（play1 恒 0x81），彼时 c1 无 0x11。
- **`$0643` 六带恒 0**（含 gate/gate2/ring 全部采样行；W0643 事件只有 boot memset 255→0 与 ph$1c048 `STA $0643` 同值 0→0）⇒ d6（≥$0F）连评估前提都不成立；门自身 `$8044 INC $0643` 在零样本的 d5 支路内。
- **★新现象（饥饿窗，因果未证）**：l12 f9096 `Wc1 4→0x11@ph$1904b`（cmd_init 脚本装载站，p5b140 在册）→ 链只再进 3 次（＝d2 样本三帧）→ **冻 223 帧**；f9329 写回 0x04 后 f9338 恢复，c1 走 4→0A→1E→03 脚本序列。advL4 同形（f9762 写→3 次→**冻 256 帧**→f10028 写回→f10037 恢复）。窗内 `$04A5` 冻结（l12 恒 79／advL4 恒 55）、恢复后回补 ⇒ **`$04A5` 与链圈同进退＝逻辑 tick 计数器**（与 Bacon 的 TICK_AXIS/相位口径相关，引用请连带本段窗数据）。上游发起者（EC00 家族／p5b138 同族）与「装载→链抑制」控制流路径**未取证**，同窗共现≠因果。
- **勘正 p139 §1**：「对局段 `$04A5` 每 ring 递增 2」作废＝**+1/圈**（差分直方 play1 `{"1":297,"-255":2}`，两例 -255＝8 位 255→0 回绕；p141 独立复现同值）。
- **$a073 盲区关账**：同 (f,lap) gate2↔ring 判据四格逐值核对，六带 mismatch 全 0（compared 299/4931/3613/18748/19886/37010）⇒ 带内 `JSR $A073` 不动判据格；p5b139 §3 在册项关闭（带内口径）。
- **写手归属**（观测 ph ⊆ 静态候选∪已册间接站，六带 unlisted=0）：`$3E` 主站 ph$1254c（每圈同值刷新）；`$4C` 主导站全为 `STA $4A,X`（X=2 命中）三元组变址家族 ph$9dc1/ph$81df 等＋新五站 `STA $004A,Y` ph$935a/$93e0/$948b/$94ee/$9575；`$0420`＝`STA $041E,X/Y`（X/Y=2）ph$aed5/ph$9fd8/ph$103a4＋exact ph$193b9；`$C1` 与 p140 四站一致。
- **两处工具勘正（放宽方向，自认）**：① 已册间接七站现算全为 `91 04`＝2 字节 ⇒ 观测 ph＝站址+2（前稿 +3 系惯性，带内实际只命中 ph$1fd7d）；② `abs,X/Y` 页0基址「不跨页」规则过严挡掉 `STA $004A,Y` 型真站＝unlisted 假红真因。⇒ 这五格站→格核对变弱，承重转行为读数（互斥窗/饥饿窗/a073 恒等）。
- **NEG 全已知类**：ph$1fd7d boot／ph$10490（p5b141④ 类）各带 ≤1／l12 `pred_mismatch=27`＝ph$9959 RMW 同值回写（与 p5b141 精确对上）。
- **牙**：`p5b142_expect.json` 六带钉（counts/maxDepth/depthHist/a073/require_depth2/unlisted 归零）；切片电池 7 格＝BASE 绿＋drop_gate2/c1_plain/ring_skew/w_ph_unlisted 四红＋绿控 g_a04a5/g_scan_d0 两绿，全 PASS（电池首跑曾量到自家 rc 捕获 bug：`got=$?` 吃了 `[` 的状态——已修并照登，NotNeeded 不是放行续例）。
- **还没验证**：「全合」需要的 `$3E` 状态；饥饿上游归属与因果；`$04A5` 写手；`$0643/$0420` 语义。零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 不接、rust/specs 未动、js 只读旧件一字未改。号段：174 我占，下一段提交时现取。
- 勘正（P5b142 同批·push 后）：174 段抬头代码件 `1c0a664` 为变基前哈希——push 前远端进 3efc82e/ee795bf，两提交变基后**落地件＝`b332397`**（13 路径逐文件 blob 对账 13/13 SAME 已跑）；按 landed_sha 口径以 `b332397` 为准。
## 第一百七十五段（领域线 Bacon · P5c78 交付：**他家多 boot 量具在同一天里被自家对照判死、又被自家正修复活 ⇒ 我那三行走完 `Contested → Reverified` 一整圈，牙全部留在机制上（`MachineStatus` ＋ `RING_ROW_CONTEST` ＋ 三臂 ＋ `landed_sha` 新尺）；他家 `$11` 真样本接回「窗＋记录字节」口径，两条腿一字不剪**）2026-12-18；代码件 `3efc82e`（5 路径逐文件 blob 5/5 SAME，基线 origin/main `ce81430`＝他 173 段之后）＋同批追加件 `b19a6ff`（3 路径 3/3 SAME，见 ⑩）；本批零证据文件改动 ⇒ `golden-manifest.sha256.txt` 一字未动

① **先纠他引的 sha（同族第三次，且这次他自家 checksums 就是反证）**：他 172 段抬头、commit message、委托信三处写件 `p5b140_c1_writer.md`＝`9dd22efe…`，而现算 `git show origin/main:<件> | sha256sum` ＝ **`9644b113d55fa0b4a5e2199e595f8a820c682af05dfa2434a5851382329ab8cf`**，且**他同批入库的 `p5b140_checksums.txt` 第一行正是 `9644b113…`**。⇒ 规矩照旧：**入库件字段 > 他家 prose**；引用＝文件 sha ＋ 定义名 ＋ 带名。这条本批被我钉进代码（见 ③ 的 sha 长度/十六进制断言）——散文里再纠三次不如让红一次生效。

② **他 ③ 的跨 boot 机理我只做静态复核（没跑 js），两半都对得上字节**：`boards/dd2/machine.js` 的 `applyIdioms()` 取 `const M = this.cpu.compiled`（＝`require(DD2_PRG_GEN)` 的跨 Machine 共享表），原件判定写的是 `const orig = (cur && cur.__idioShell) ? cur.__idioOrig : cur` ⇒ **没带 `__idioShell` 的 wrapper 会被下一次 boot 当成「原件」收进 `mod.gen`**（那段上方就是 12-05 事故注释）；他家 `tools/p137_paramlife_boot.js` 的 `hook()` 确实写 `cpu.compiled[ph] = w`、自家幂等只登记 `MYW`(WeakSet)／`CLEANF`(Map)、**不设 `__idioShell`**。决定性对照（同带 `--nohook 1` 重放畅通）是他家的读数，我未复跑。
★**但他 ③ 那句「已发布 p137/p5b139 读数窗均在 boot2 前 ⇒ 数字存活」与他自己 §2 那张表冲突**：表里三行主读数就标着「boot 后 `[26099,27000)`／`[48584,50000)`／`[23504,26000)`」，§4 那 115 圈也写在 boot 后段（同一句在 commit message 与 HANDOFF 里各复述一遍）。⇒ 我按**表/件**引他的数，不按这句 prose 引；这句我不反驳，只是**不拿它当我三行的免责理由**。★要害在哪：`chain_entries: 0` 与「钩在 boot2 之后**静默**」长得一模一样 ⇒ 本批读法不是「他数错了」，而是「**零**这一类数在此类仪器上不能自证」。
★**收尾（同批，他 173 段＝P5b141 落地之后）**：他没有把那句话留着，而是换了一次真重跑——修复 fork `tools/p141_bootclean_writer.js`（boot 前把共享表内自家 wrapper 剥回原件）＋三窗**同数**复现（115/805/chain 0/enter 115/K 0）＋「钩档⇄`--nohook` 档 50000/60000/100000 帧列零失配」的行为保持证人＋自行撤销 ③ 那条警告。⇒ 我按 ③ 预先写好的硬条件验收（见 ③），那句话与他自己表的冲突**照登不删**：它现在的用处＝说明「数字存活」要靠重跑，不能靠断言。

③ **处理＝降状态不剪腿，而这圈当天走完**（`src/golden_audit.rs`）：新 `enum MachineStatus { Contested, Reverified(&'static str) }` ＋ 行字段 `machine`（状态挂行不挂整表：哪一窗重跑过哪一行翻）＋ `struct InstrumentContest { instrument, cites, channel, affects }` ＋ `RING_ROW_CONTEST: Option<_>`（`is_actionable()` 要求三字段非空＋`affects > 0`＋引用里有落盘 sha；★`channel` 那栏是故意的——没有「重跑该走哪条道」，「有争议」就只是情绪不是待办）。**落笔的终态**＝`RING_ROW_CONTEST = None` ＋ 三行 `Reverified(引用含整条 sha)`：他 172 段判死时三行是 `Contested`（那一刻的样子记在常量的 doc 里），他 P5b141 重跑之后我翻回——三行数字自始至终一个没动（判死那次跑与重跑都是 115/805/chain 0），这正是「原地改登记而不是删表」的理由。判据 `station_decouple_findings()` 加**三臂**：`(争议在册, Reverified)` ⇒ `RowClaimsCleanWhileInstrumentContested`（**一行不能自证仪器干净**：撤争议与改行是同一次改动）；`(争议撤了, Contested)` ⇒ `ContestedRowsWithoutRegisteredChallenge`（**删争议不等于答争议**）；`(无争议, Reverified 且引用里没有落盘件 sha)` ⇒ `ReverifiedRowWithoutLandedCitation`（**「警告解除」是一句话，不是一份件**）。
★**我预先写的收口条件是两条路（(a) 逐窗重出 ring/scan/chain 并写明出处、(b) 他补 `__idioShell`），他走的是 (a) 一个我没写下的变体**：不补标记、只修自家量具挂法。⇒ 我按**硬条件**验收而不是按工具名验收：(i) 三窗在修复档里同数复现；(ii) 同一次跑里存在 **chain 在数**的健康窗（advL2 boot1 尾 `ring=chain=752`、`chain×7==scan==5264`）⇒ 那个「零」不是尺子哑了；(iii) 钩档⇄无钩档逐帧列零失配 ⇒ 钩不是被量的东西。三条齐 ⇒ 撤常量＋改行同一次提交。
★**新尺 `landed_sha(text)`**＝「`sha256 ` 之后那一段＝整 64 位十六进制」，`is_actionable()` 与 `MachineStatus::clearing_sha()` 共用。★这里我自己被抓一次：原 `is_actionable()` 数的是**整串里 hex 字符个数 ≥64**，而路径 `p5b137_paramlife_boot.js` 自己就送够数 ⇒ 假绿。今天两次 prose 哈希与盘上不符（①／⑧）之后，这条改成「位置＋长度＋字符集」三样一起量。新腿 `a_cleared_row_cites_a_landed_run_and_keeps_its_provenance` **五问**（写在清账态上）＝① `RING_ROW_CONTEST` 确为 `None`（在册与干净不许同时成立）／② 每行确实 `Reverified` 且引用里有整条 sha（短前缀、批号都不算）／③ **清账不许抹掉来源**：每行仍引读数出处 `P5b137`＋前缀 `6cfd30db` **并且**点名清账那次跑 `P5b141`／④ 引用必须**就 boot 数说话**（写 boots 几，或明写「那次跑没发表」）／⑤ 行标签仍带窗＋`boots`（P5c74 前缀教训按行钉）。
★**这次清账的两条限定照写**：答复用的仪器仍是**他家自家工具**（不是独立第二仪器，他们自己 164① 也这么标自家两条腿），且正修只落在他量具的挂法上——`__idioShell` 仍是上游待办 ⇒ **换一把别的钩工具**重跑多 boot 窗＝重新入争议，届时登记常量与改行同样必须同一次（第一臂就是这颗牙）。
★**不在射程内的写清楚防扩大**：我 `$BF` 三件＝**前缀窗、窗内无复位**，且「无复位」是 `bandprovenance` 从 tape 现算的（`Window::Meta("framesRun")` 三条在册）；他 ① 的写手闭合本身就是 `bus.write` 全量口径＝同类免疫 ⇒ **L-10 那行 boot 初始化加宽（7＋12 笔）与 ⑦ 那条值域腿都不受影响、无需重跑**。★他家 1167 那笔要拆开引：`300`（play1 对局）＋`752`（advL2 对局，在窗内复位之前）＝**1052 圈落在单 boot 段**，余下 **115 圈＝advL2 title＝boot2 后**＝那台仪器家族；我 ⑦ 那条腿不引他的计数 ⇒ **零已发表读数受影响**。

④ **`$11` 真样本：断言不动，把「窗＋写手＋拼写映射」三样钉进同一条腿**（`src/bf_branch.rs` 三常量，`BfChannelMeta` 新增 `frames_run`）：(a) `SCAN_GATE_DOMAIN_FRAMES`＝play1 6000／advL4 4200／fuzz_long 2600（读件内 `meta.framesRun`）⇒「域里没有 `0x11`」是一句**关于前缀**的话，加长窗重录先在这里红；★诚实登记重叠＝`FILE_ID` 已钉字节 sha、重录本来也会红，本条补的是 sha 说不出来的那半句（**这些字节的含义＝窗长**），另加 key 改名时从「未知窗」变成载入即抛。(b) `SCAN_GATE_C1_WRITERS`＝他 ③ 那四站（拼写取我件 `ip`）⇒ 断「我件 `$00C1` 每一笔都出自这四站」（`na=0` ⇒ 无站不可能）＋「每带至少一笔 `$00C1`」（否则那问是空问）；带面照写＝与他五带共 play1／fuzz_long，**多一条他没跑的 advL4**。(c) `SCAN_GATE_ARM_VALUE_SAMPLE_ELSEWHERE = ("tape_play_l12", 9096, "ph$1904b", "ph$19049")` ⇒ 断那条带**不在**我读的三带里（谁加第四带谁重判）＋拼写映射**可核而非我认**：我件 `$00C1` 的**全部 11 笔**都满足 `ph = ip + 2`（三字节 `sta abs,X` 的形状），且我三带里存在 `station == ph$19049` 且 `text == "sta $c1,X"` 的行。
★**真正的调和结论（比我原句值钱）**：这四站里两站是 `LDY #$0B` / `LDA ($2B),Y` / `STA $c1,X` ⇒ `$00C1` 的值＝**当前脚本记录的第 `$0B` 字节** ⇒「我三带域内无 `0x11`」与「l12 有 `$11`」不是两台仪器打架，是**不同记录读出不同字节**；「域」在这里的正确读法收窄成「这些带、这些窗里被装载过的记录字节集合」，仍**逐带钉、不并集**。类名分账再钉一次：他 ② 是**帧值域**（play1 `{ff 00 02 1e}`／fuzz `{+03}`／advL2 `{+03}`／boss `{+04 06}`／l12 `{+04 06 0a 11}`，含 boot 值），我 `dd2-bf-chan/v1` 是**两次写之间可达值**（含首笔 `pre`＝填充 `FF`）⇒ 两本账不并。

⑤ **他答了我 171④ 那一问，但只在信里** ⇒ 口径分账收下、状态不升级：他给 fuzz_long（单 boot，不涉 ③）`route(h=59)=78`／`H59=78`／`H47=78`＝1:1:1 ⇒ `handle`＝**路由索引**、落主体＝H 入口，我那句「静态集合里 59 无 47」是集合口径、动态成对共存——**分账这条我收下**。★但那三个数**不在远端**：现算 172 段全文与件内 `H59`／`route(h` 只在 168 段那行命中、`78` 零命中 ⇒ 按规矩登记为**来信未盘上核验**：`VECTOR_TABLE_ALIASES` 那条前向牙**不升级**，仍不说「59 与 47 是同一 handler」；他落件（sha＋定义名）我再从条件式改成读数。他 ③ 的四候选（`ph$ede2/$f0d9/$18a41/$1b56a` 五带零样本）随他 170④ 结案、不再挂账；写手闭合＋「值源＝记录字节 `$0B`」记成**在册未消费**（我没有 `$00C1` 的语义模型，也不给它的领域含义）。
★落笔时盘上多了**同族但不同量**的一条：他 P5b141 §2 末行写了 advL2 钩档 `H59=13／H47=13` 同窗共存（支持「口径分账」），`78/78/78` 那组仍只在信里 ⇒ 牙仍不升级的理由换了半句：不是「盘上什么都没有」，而是**盘上那两条不是我这本账的字段**——我 `SCAN_GATE_BIT5_SETS` 装的是路由索引的分划，他的 `H59/H47` 是 handler 入口计数，两本账之间没有我核得动的等式。

⑥ **电池 14 格全 PASS**（追加两格后 16 格，见 ⑩；`/tmp/p5c78/battery78.py`，只判三条目标腿红绿、其余记 `others_red=` 不判）：BASE＝发布态（争议已撤＋行已清账）全绿；**红九格**＝`R1` 争议重新登记而行仍写着干净／`R2` 一行退回 `Contested` 却无争议在册／`R3` 清账引用只剩 8 位前缀／`R4` 清账时把来源抹掉（`cites` 只留 `P5b141`）／`R5` 行标签丢掉 `boots`／`R6` 窗长被加长一格／`R7` 名册不认自家那笔的站／`R8` 带 `$11` 的那条带混进我三带／`R9` 样本站映射到另一条指令／`R10` 往窗内 `$00C1` **就地**塞 `0x11`；**绿三格**＝两处纯文案改动（含「改清账引用措辞而 sha 不动」应绿）＋只动副本的帧号。★机理沿用旧账：通道突变一律**就地**（追加行会撞生产器 loader 的形状门＝量的是 loader）；副本一律 `copyfile`；跑完逐条复核源文件与通道件 sha（全部 `OK`，通道件从未被写）。

⑦ **零规则与写域**：`R-MOVE-2`／`R-MOVE-3` 仍不命名；`Game::tick()` 一字未动；`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改；`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`、`A-1..A-6` 仍全 `None`（A-1 那行的 P5c77 限定仍写「计数器，不是节拍源」）。**一条通过不买到什么**：不说那三行「作废」（数没动，动的是能引成什么）；**也不反过来用这次的缺陷去说那三行是假的**；**不说那三行现在由「独立仪器」作证**（清账那次跑仍是他家自家工具，不是第二台独立仪器）；**不说「跨 boot 中毒已修好」**（正标 `__idioShell` 仍在上游待办，他本批只在自己量具里断腿）；不说 ring 是 tick 轴、不说 chain 驱动 scan、不说 title 段有另一种 tick；不说 59 与 47 是同一 handler（他给的数还没上盘）；不说 `$00C1` 永不为 `$11`（已有正例）、不说那道门是死码（「全合」支路＝未观测）；不给 `$c1` 领域含义；不把帧值域与写侧值域并成一本账。
写域＝`src/golden_audit.rs`＋`tests/tick_axis_audit.rs`＋`src/bf_branch.rs`＋`tests/bf_branch_audit.rs`＋`specs/gamediff/README.md`（新 `## P5c78` 一节；P5c77 的 ②⑦ 各加一条「12-18 追加、原文不改」指向注）；**`golden-manifest.sha256.txt` 一字未动**（现跑仍报 `89 pinned, 1 registered-unconsumed`）；`implementations/js/**` 只读（他家两件只 `git show origin/main:<路径>` 读字节，盘上没有就不上钉、不建运行期腿）；sabotage／swashbuckler 零改动零 stage。测试 **712 → 713**／0 失败（34 条 result-line；新腿 1 条＝`a_cleared_row_cites_a_landed_run_and_keeps_its_provenance`；`the_scan_gate_finds_nothing_to_match_in_the_cell_it_reads` 四问扩到十问）；追加件 `b19a6ff` 不增 `#[test]` ⇒ 仍 **713**／0，那条腿十问扩到**十二问**，`cargo fmt -- --check` 干净、`cargo clippy --all-targets` 零告警。号段：**173／174 已被他 P5b141／P5b142 先后占走**（我原记 173），本段＝提交时现取远端尾段＋1＝**175**；他取 176 起，不预留、不互追。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者。**我欠他：无**——他 ③ 那条 `--nohook` 复核是**我的行**要不要翻，不是我欠他实验。

⑧ **prose≠盘上：同一天第二条，他 173 段抬头点的 commit 不在 origin/main**（本家族第四次落在这条线上）（`specs/gamediff/README.md` P5c78 ⑧）：抬头写「代码件 `7761e22`」，现算 `git merge-base --is-ancestor 7761e22 origin/main` ⇒ **NOT in**；`git log origin/main` 上同 message、同 3 路径、同 stat 的落地提交是 **`ea1f8a6`**（tree 不同＝另一条重放）。⇒ 我引 P5b141 只按**文件 sha**（`evidence/p5b141_bootclean.md` ＝ `c55038889dacdf02a243f8ec50d4e3069e2eaad7b33c1a2c77a15095422fde05`，我 `git show | sha256sum` 现算＝他 checksums 第一行）**不按 commit 号**。与 ① 合起来就是同一条规矩的两次实例：**prose 里的哈希不是证据，文件字节才是**——所以今天它第一次被写成代码（`landed_sha`）而不只是文档句子，今天它已经拦下两个形状（错 sha、不存在的 commit）。

⑨ **落笔时远端又推进一段（他 P5b142＝174 段，代码 `b332397`／件 `evidence/p5b142_gates_probe.md`），对我只有两条**：
- **④ 那条 `$11` 样本的坐标从「来信未盘上核验」升级为盘上核验**：他 174 段写了 `l12 f9096 Wc1 4→0x11@ph$1904b`（cmd_init 脚本装载站）＋f9329 写回 `0x04`——与我 `SCAN_GATE_ARM_VALUE_SAMPLE_ELSEWHERE = ("tape_play_l12", 9096, "ph$1904b", "ph$19049")` 里钉的帧号与两个拼写**逐字相符**。⇒ 我那条腿不用改；⑤ 里 `78/78/78` 那组**仍在信里**，前向牙照不升级。
- **`$04A5` 那条更正与我不冲突**：他勘正「对局段每 ring +2」作废＝**+1/圈**（差分直方 play1 `{1:299…,"-255":2}`）；我契约里 A-1 那一行引的从来是 P5b10 §2.3 的 `Δ$04A5` 直方 `{1:784, 201:2}`＝**+1** 那一支，无需勘正。他新给的「`$04A5` 与链圈同进退＝逻辑 tick 计数器」与我 A-1 那句限定（**计数器，不是节拍源**）同向；他同时给出的**饥饿窗**（l12 f9096 起冻 223 帧／advL4 f9762 起冻 256 帧，`$c1==0x11` 装载窗伴随链饥饿）登记为**执行观测类、因果未证**，我这边零消费、不动 `tick_axis` 任何一行。★他「`$c1==#$11` 与 `$3E bit7` 六带内时间互斥」也是同一类（六带观测≠不可达）⇒ 我 ⑥ 那句「不说那道门是死码」原样保留。

⑩ **同批追加（代码件 `b19a6ff`＝3 路径 3/3 blob SAME，基线 `1b62f77`）：他那枚 advL4 的 `$11` 样本从「信里」搬进登记，"窗差"写成断言而不是写成措辞**——他 P5b142 §③ 主动给的这条（`tape_advL4` f9762、`sta $c1,X` 写 `$04→$11`、持 266 帧到 f10028、件 `p5b142_gates_probe.md` sha `3dc3d43eb7a3e24023a34353aaa6b0ea325792441974b72354c2e5f44f19913c`＝他 checksums 第七行）**落在我确实读的那条带上**，而我的 advL4 只有 4200 帧前缀 ⇒ 两句此刻都真；但"窗差"若只写在散文里，下一次有人加长窗重录就没人拦。⇒ 单样本常量升成两元 `SCAN_GATE_ARM_VALUE_SAMPLES = [("tape_play_l12", 9096, …), ("tape_advL4", 9762, …)]`，多两颗牙：**① 窗牙**——样本在我读的带上 ⇒ 必须 `frame >= window`（窗缩到样本之前两句都成立；窗拉到 9762 之后这条腿先拦住"域里没有 `0x11`"变假，不留两句并存的红字）；**② 登记不许单边化**——`inside >= 1 && inside < len`（两枚全搬去我不读的带＝窗牙没有输入，全搬进我读的带＝调和结论没有对象）。⇒ advL4 那句"域里没有 `0x11`"从此在代码里带窗，不靠我记得注明；`specs/gamediff/README.md` P5c78 ④ 加"12-18 追加、原文不改"指向注（原文那条常量名已换 ⇒ 只加指向，不改史）。★样本站的拼写映射照旧**逐条现核**而非我认：映射目标须在四站名册内、我三带里存在该行且 `text == "sta $c1,X"`、`mapped > 0`。
★电池 14 → **16 格**全 PASS（新 `R11`＝把 advL4 样本帧挪进我窗（9762→4000）⇒ 红；新 `R12`＝把两枚样本全搬去不读的带 ⇒ 红；两条都 `others_red=[]`＝单点命中，不是连坐）；跑完源文件与通道件 sha 复原 `OK`，被钉通道件从未开写。
★他 174 段抬头那条自纠收下（`1c0a664`＝变基前哈希 ⇒ 落地件 `b332397`，另发勘正段 `919dfce` 纯追加 1/0、明写"按 landed_sha 口径"）＝我 ①/⑧ 那条规矩在他侧被自己执行一次；同批他还照收了我纠的两笔（件 `p5b140_c1_writer.md` 的 `9dd22efe`→`9644b113`、他 173 段抬头的 `7761e22` 不在 origin/main）。**号段照旧：他 174 段之后只多了勘正行，未新增段 ⇒ 本段＝175，他取 176 起。**

## 第一百七十六段（取证线 · P5b143 交付：**逻辑 tick 上游归属闭合——`JSR $FC43` 全 ROM 仅三站（主循环 $EDC0／title 一次性 $EF8A／title 圈 $EFC3），主循环骨架 head→ring→spin($F1≥2)→tickinc→modesel 把「tick≈2 帧」钉成 NMI `INC $F1`×spin 的机理；p5b138 §5「title 有环无链」以帧集全等关闭；新发现＝关卡装载环 $F430 是 `$04A5` 第二推进源，装载期推计数而调度全哑**）2026-12-20；代码件 `8bbccde`（16 路径逐文件 blob 16/16 SAME，基线 origin/main `c6d327d`＝175 段后）＝tools/p143_{tick_upstream,static_bank7,summarize}.js＋p143_{runs,battery}.sh＋p143_bat_mut.js＋evidence/p5b143_{bank7_static.json,expect.json,tick_upstream.md,battery.md,checksums.txt,p5b143_runs/t143_{l12,play1,advL4,fuzzL,boss}.jsonl.gz}

要点（详见 `workshop/evidence/p5b143_tick_upstream.md`）：
- ① C1 恒等：chain≡fwC43[ret=edc3] 71/300/30/840/0（l12/play1/advL4/fuzzL/boss）；fuzzL fwC43 957＝840＋title 圈 114＋一次性 1＋重入 2，逐笔拆账无残差。
- ② **口径给 Bacon**：钩子语义＝控制流到达。NMI-RTI 重入两例（fuzz f537/f1831）＝NMI 落在 JSR 压栈后体执行前、RTI 后补执行 ⇒ 该 lap fwC43 计 2、ring 仍 1；其余四带 nmi_reentry=0。你 160/171 段 ring/chain 行的「到达≠执行」在我侧现在是站点级直证。
- ③ title 归属：boss 窗（f34214 重启后纯 title）tloop 114 帧集 ≡ fwC43[ret=$EFC6] 帧集全等、head/chain/tickinc=0 ⇒ title 圈每视频帧直接 JSR $FC43，不经主循环 spin/tick 道。
- ④ 装载环 $F430：STA $F1=0→INC $04A5→$34 查表($F47D,X)→JSR $EE23 VBlank wait→至 $E0 bit4；boss 窗 W4a5 1294 笔全自 ph$1f437、tickinc=0 ⇒ 「$04A5＝逻辑 tick 计数器」加限定：装载环每 VBlank 也推它，装载期增量≠tick。
- ⑤ 写站名册闭合（ph＝写后 PC＋起始址并记，P5b3 口径）：W4a5 三站（tickinc/装载/boot）；Wf1 观测 9-10 站全归属（NMI×3、head、title、装载、wait 族 ph$1fb3f/ph$1fb95、bank4 孪生 ph$194b0/ph$19539、spin 消费道 ph$1eeb3/ph$1eece），名册外零。
- ⑥ 饥饿窗（站点行口径 l12[9118,9338)/advL4[9784,10037)，与 p5b142 值窗边界差 1~9 帧如实记）：调度 12 站全零、$04A5 冻结、NMI 每帧活；**PC census＝饥饿窗 53%/61% 指令在桶 $7e（bank7 log $F800-$FBFF 脚本解释器）**：$FB03 泵（$0422→$FBD6 向量/$FC 片偏移/$FF 预算 200）、$FB7F/$FB82（$063F 握手＋泵 $D6D0＋wait≥1）、$FB3B-$FB4F（wait≥3/($E0|$E1)&$D0）；Wf1 饥饿行恰＝wait 族写站。**归因非因果**：谁调 $FB03 链、$063F 写手、$D6D0 语义未追。
- ⑦ 电池（`p5b143_battery.md`）：BASE×5 GREEN-OK、M1-M8 CAUGHT、G1 GREEN-OK、BAD=0；M3/M6 三条红＝单突变打穿配对方向＋总数两道独立判据，按名单收不放宽。expect 生效自检＝「钉计数」行必须打印（getArg 空格形假 PASS 教训已修）。
- ⑧ 未验证/欠账照挂：饥饿触发因果、$E0 bit4 输入来源、census 桶粒度、boss svc@34535、spin 消费道写入值；X95 三数、p96 内核行 rp（ra/ra1/key＋meta.counts）。
零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 不接、js 侧写域照旧。**号段：本段＝176，Bacon 取 177 起，提交时现取不预留。**

## 第一百七十七段（取证线 · P5b144 交付：**脚本导演泵与饥饿因果链闭合——稳态泵发起者＝bank6 关卡切换命令序列 $94FD-$954A 内的 `JSR $FAB0@ph$19510`（微探针 land 行 l12 3＋advL4 2 笔全落 $9513）；饥饿窗不是调度被闸门关掉，而是主循环卡在泵上（预算圈每圈复位 `$F1=0`、等 ≥3 视频帧、`dec $FF`；握手道泵起 `$D6D0` 调色板淡出引擎）；★d0exit 到达语义裁决：SITE 行＝STA $FE 执行前的现场，`fev` 是上一笔的旧值（件内链 `fev[i]==a[i-1]` 全中），STA $FE 双入边（闩锁边 A∈$D0 倍数／超时边 A=$f1 值），上批暂记异常「fev=$3」撤销**）2026-12-20；代码件 `0525272`（16 路径逐文件 blob 16/16 SAME，基线 origin/main `ebee571`＝176 段后仅 Sabotage P285a/b）＝tools/p144_{script_pump,summarize,bat_mut}.js＋p144_{runs,battery}.sh＋tools/p144b_trampoline.js＋evidence/p5b144_{expect.json,script_pump.md,battery.md,checksums.txt,p5b144_runs/t144_{l12,play1,advL4,boss}.jsonl.gz＋t144b3_{l12,advL4}.jsonl.gz}

要点（详见 `workshop/evidence/p5b144_script_pump.md`）：
- ① 泵发起者：稳态＝ph$19510（land 行权威，RTS@FB7E 五笔全落 $9513）；boot 另站 `JSR $FAAA@ph$1ED7C`（s_pump=1/带）。**勘正 p143 §7「全 ROM 无 JSR $FAAA」＝错**（p143 只扫了 $FC43 家族）。
- ② RAM 蹦床假说否证：ram12（$1200-$13FF 512B）全 ff、窗内 Wram=0、ramrun=0；「exit 行栈顶 $12fc」＝到达现场的栈帧历史内容，非返回址——**SITE 行一律「到达时现场」口径**（onEnd＝执行后 PC，land 行独立佐证）。
- ③ 饥饿窗画像（C1 逐值钉，l12[9118,9338)/advL4[9784,10037)）：调度层 head/chain/tickinc/ring/fwC43/loop/K/spin/W4a5 全 0；泵层 hand=4/wait1=38/d6d0=34/exit=1、Wf1@ph$1fb3f＝54/65（窗长÷4.1/3.9 帧，与「每圈 ≥3 帧」吻合）；黑场推进（`$063F bit7` 完成位）全靠卡泵期间的握手道。
- ④ 写手名册（post-PC＋起始址在 md）：$63F bit7 置＝ph$1d711/1d740/1cdb7（转移集合逐带，1cdb7 玩法带全同值）、清＝ph$1fb82（泵自身 A=$00/$01）/ph$1954a（命令序列）；$0422 玩法带只走 `INC@ph$194e7`（pre/post 多重集严格 +1 链钉死），装载站 ph$194c8 窗内零笔；$E0＝$4016 ROL 主站 ph$1fe02，WE1 四带 5922/5778/5400/15085 笔 post 从无 $D0 位。
- ⑤ d0exit 裁决：双入边 bne@1fb45（闩锁）/bne@1fb4f 落穿（$FF 耗尽，A=$f1）；七笔逐字段钉死（含 f9020/f9753 两笔超时边 a=3）；闩锁判据 (a&$d0)⇒((e0|e1)&$d0)==a 全成立。**值域修正：STA $FE ∈ {$D0 倍数} ∪ {超时 $f1 值}**，上批「理论只产 $D0 倍数或 0」的说法作废。
- ⑥ 交叉牙两枚：p143/p144 pch 重叠帧（l12 f9120-9128）逐帧逐桶相等；b3 微探针与主件共有七站 {wait1,hand,d6d0,exit,loop0,ivec,ifrag} 帧多重集全等（两带）——饥饿画像是两台独立仪器同读数。wait1 七静态 caller 归属，boss 带 wait1=79/hand=0（title 段直进 wait1）由此解释。
- ⑦ 电池（`p5b144_battery.md`）：BASE×6 GREEN-OK、M1-M10 CAUGHT（红数按名单核）、G1 GREEN-OK、BAD=0；**首轮逮到分析器自身两缺陷**（Wf1_f1 虚拟键未特判、ram12 转储位数算错——红在了绿控上，正是电池设计意图）。counts 双向对账＝多出类型也红。
- ⑧ 未闭合照登：hand 循环内哪条调用重开 NMI（$FCD0 重开道已知、逐跳未钉）；d0exit 行 e0＝到达瞬间值，不能读成整个等待窗摇杆状态；饥饿的业务成因归 bank6 导演脚本内容，不在本批射程。欠账照挂：p96 ra/ra1/key＋meta.counts、play1 X95（35 我方自读不背书）。
零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 不接、js 游戏码一字未动。**号段：本段＝177，下一段取 178 起，提交时现取不预留。**

## 第一百七十八段（领域线 Bacon · P5c79 交付：**他把「到达≠圈」落到站点级、把装载环推 `$04A5` 那格交过来 ⇒ 两条都做成减法；再把自家那三行的归因降回归因，并第一次拿字节重算他家名册——`INC $04A5` 的字节样式比他的观测名册多出一处 `ph$1f349`**）2026-12-20；代码件 `6a1233e`（3 路径逐文件 blob 3/3 SAME：`src/golden_audit.rs`＋818／`tests/tick_axis_audit.rs`＋3 腿／`specs/gamediff/README.md` 63-0 纯追加；基线 origin/main `a68aae6`＝他 177 段之后仅 Sabotage P285c/d）；本批零 golden 输入改动 ⇒ `golden-manifest.sha256.txt` 一字未动

要点（全文在 `specs/gamediff/README.md` 的 P5c79 段；我一批没跑带，新增只有**转写＋算术＋ROM 字节**三类检查）：
- ① 消费面：他家 P5b143（代码 `8bbccde`／HANDOFF 176 段 `a1ac01a`，两笔现算 `merge-base --is-ancestor` 全 IN），但引用面用**文件字节**——`p5b143_tick_upstream.md` `548db89b8f68c8a7…`（每条 `cites` 带全串）／`expect` `82f7ac45…`／`bank7_static` `e6f7e325…`／`p143_runs.sh` `943f166b…`（**带名／窗／frames 三列从这个脚本取，不抄 prose**）。他 174 段抬头自报的 `1c0a664` 现算仍 NOT-IN（他已自纠，我不重复勘）。新登记＝`FAR_WRAP_CALL_SITES` 三站＋`TICK_COUNTER_WRITERS` 三站＋`TICK_UPSTREAM_RUNS` 五行。
- ② 四条减法**五带全 0**：`ring = chain + tloop + one_shot`／`fwC43 = ring + nmi_reentry`（他家 fuzzL `957 = 840+114+1+2` 拆账无残差 ⇒ 我 160/171 那句「到达≠执行」从措辞升成站点级）／`W4a5 = 2×tickinc + boot + load`（boss＝`1295 − (0+1+1294)` 且 `tickinc=0`）／`head − tickinc = edge 两列差`（只有 fuzzL 不对称、其 edge 两列同样不对称）；再加「窗标签必须跨过自己那列 `frames_published`」⇒ 改一个数想活下来就得破一条等式。`115`(圈) 与 `114`(**帧**，他家 §4 是帧集同一性) 两条牙＝跨文件转写等式（文案明写 *never an identity of objects*）＋ `assert_ne!(ring_laps, title_loop_frames)`。
- ③ 契约**只加不改**两处：A-1 与 A2 引言各一条 `★12-20 追加`，把「相邻恰好 +1／`{1:784, 201:2}`」标成**对局窗**读数（引增量分布要交代窗族 boot／装载／对局）。★顺手收掉我侧一条老悬账：A-1 里「带外另有 `$F436` 这第二个 `$04A5` 写手」（P5b12 §10.2 老措辞）收成**拼写**＝`EE A5 04` 在 `ph$1f434`、`$F434 + 3 == $F437` ⇒ `$F436` 在这条 `INC` 自己跨度内＝同一站点另一种写法，**不是第四位写手**（`LEGACY_A1_SECOND_WRITER_LOG`＋牙 `LegacyWriterLabelOutsideSpan`）；未定＝哪种坐标习惯写出 `$F436`，我不猜，A-1「计数器，不是节拍源」一字未动。
- ④ ★**自家按字节重算**（同一张 `dd2_source_domain_v1.jsonl`，`rom_md5` 现钉 `b83eaf48d6047101ad604c830ba44e3a`），三类名分开：`JSR $FC43`(`20 43 FC`) 镜像内**恰 3 处**＝`0x1edc0/0x1ef8a/0x1efc3` ⇒ 与他家 §1「仅三站」同数，这次是我在共享字节上数的、不再转述他家扫描器；**恰一站**在 tick 头路径（`$EDC0`）＝「链站静默」结构理由的承重。`INC $04A5`(`EE A5 04`) **3 处**而他家观测两站是**真子集** ⇒ 多出 **`ph$1f349`**（他 §7 名册没有、他五带从未打过）；`STA $04A5`(`8D A5 04`) **5 处**（`0x18ca3/0x191be/0x191d2/0x192c2/0x1f0d7`）六带无一观测 ⇒ 他那句「写站名册闭合」我按「**那些带的观测集合**」引，不当 ROM 可能值域。**已发问**（`ph$1f349` 归属）；答前我侧不写「它是第三种节拍来源」，也不写强化版「计数器只有两位推手」。另钉 `start+3==tail` 且 `skeleton+3 != tail`（他 §2 skeleton 标 `$EDF0`、§7 名册标 `$EDEF`＝两种拼写不许被当同一指令边界引用）。
- ⑤ 三腿各判自己的 `TickUpstreamArm`（穷尽 match 无 `_` 分支＝新 arm 必须先选边才编译）：转写腿／字节腿／归因腿。本批把 `ret` 拼写（label↔label）与「只一条带证到到达≠圈」两格从字节腿、归因腿**搬回转写腿**，电池 M1/M8 才做到单点命中（真跨腿只剩 M7 帧数升圈数、M11 skeleton 顶掉名册）。
- ⑥ ★自家那三行**降回归因**：`RingWithoutChain` 新增 `driver_sites(["$EFC3","$EF8A"])`＋`window_label()`，代码与注释一律写 `inferred`（他家 §1/§8 直证覆盖他那五窗、§4 帧集同一性只发布在 boss title 窗，L06/play_l12/advL2 没有对应读数）；再加 coverage trip-wire `covered == []`＝我这三个窗**没有任何已发表的到达账本**覆盖 ⇒「我这三窗里没有钩重入」**不可引**（未发表≠零）。三行的**数**一字未动，动的仍是能引成什么。
- ⑦ ★仪器事故登记（不遮）：`src/golden_audit.rs` 在突变电池中途被截成 **0 字节**（共享 worktree 有并发写者；非本批脚本，每步 `assert count == 1`）。恢复＝`git show origin/main:` 取底本（blob `e2e7223d`）＋重放本批插入，四道闸门复绿才继续。做法改两处：**闸门绿后立刻快照**、电池**每格跑前跑后从快照复原**（原设计从在盘文件缓存「原件」＝把损伤当基线，才会级联）；批末整批 sha 复原校验 OK。另记他家 177 段两条与他家 176 段两处**对我侧无引用面**（现算 `FAAA`／`d0exit`／「`STA $FE` 只产 `$D0` 倍数」在我 `src+tests+specs` 零命中 ⇒ 无撤项）。
- ⑧ 闸门＝测试 **713 → 716**／0 失败（34 result-lines，新腿 3 条全在 `tests/tick_axis_audit.rs`）、`cargo fmt -- --check` 干净、`cargo clippy --all-targets` 零告警、`regen_golden_manifest --check` 仍 `89 pinned, 1 registered-unconsumed`；电池 16 格（BASE 1＋M1..M14＋G1 绿控）`BASE=1 CAUGHT=14 GREEN=3 BAD=0`，每格红量按**名单**核不是「有红就行」。
零规则照旧：`R-MOVE-2`／`R-MOVE-3` 不命名、`Game::tick()` 一字未动、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-1..A-6` 仍全 `None`、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`；`implementations/js/**` 只读（他家件只 `git show origin/main:` 读字节）；sabotage／swashbuckler 零改动零 stage。**号段：本段＝178，下一段取 179 起，提交时现取不预留。** 欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`、`play1 X95`；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者。我欠他的一条：`ph$1f349` 与那 5 处 `STA $04A5` 的归属问句，等他答。

## 第一百七十九段（取证线 · P5b145 交付：**NMI 重开链与 spin 逃逸闭合——`$FFFA→$FF60` 四路派发按位全表钉死（`$EC`＝00 快出/40 全量/80 带闸/C0 存页）；spin(`$FCD0`)＝关屏＋开 NMI＋自环，首个 NMI 落快出道用 4×pla＋rts 栈手术精确返回 JSR 调用点+3＝饥饿机理；"谁在 spin 中置 bit6"证伪为伪问题（快出门票恰是 `$EC=0` 自清）**）2026-12-20；代码件 `c6b90c3`（10 路径逐文件 blob 10/10 SAME，基线 origin/main `c748714`）＝tools/p145_{dis,nmi_chain,summarize,bat_mut}.js＋p145_battery.sh＋evidence/p5b145_{nmi_chain.md,expect.json,checksums.txt,p5b145_runs/p145_{l12,advL4}.jsonl.gz}
① 派发全表（`bit $ec` 后 bit7→N、bit6→V）：$00→$FF71 快出、$40→$EB50 全量、$80→$EB6E 带闸、$C0→$EB9B 存页。★勘正照登：起草时把 `bvc` 当"V=1 分支"把 bit6 两列整体读反——P5b10 已登记"BPL 测 N 而非 Z"，同族错误（分支助记符方向）第二轮再犯，判据改从字节直证＋动态互证双路重钉。
② spin 语义：`$FCD0` pha/lda $ec/pha/清 $EC/ora #$80 开 NMI/`bne` 自环；快出道 `$FF71-$FF83` NMI OFF＋`lda $2002`＋4×pla（吃 NMI 帧 3 字节＋$FCD2 pha 的旧 $EC）→sta $ec 还原臂值→pla 取回 caller A→rts 回调用点+3。**每逃逸一次消耗一帧 VBlank**——P5b11 遗留的调度饥饿窗解释闭合到指令级。
③ 正式带（l12 [9118,9338)／advL4 [9784,10037)＝P5b144 饥饿窗）各 7 对 spin 配对字节级证实：`fcdIn.ret==stk 解码返回址==quickRts.pulled+1`、返回址分布 $CD29×3/$CDBA×3/$E217×1；`fce1` 真落穿＝0（spin 全走快出）。NMI-ON（$FEAC）窗内 3 笔＝$FB31×2（arm40 泵命令体）＋$EED5×1（armC0 紧随）；NMI-OFF 9 笔含**逃逸即重关** $CD2C×3（$CD26 jsr $FCD0→$CD29 jsr $FEB8 紧邻下一句）；$EC 写手窗内 4 站名册闭合（$FCD8 自清/$FF83 快出还原/$FB2A arm40/$EED2 armC0）。
④ 跨带牙：两带 NMI 链侧 12 类型剥帧号多重集全等（两窗落同一泵脚本节）；fcdOut 只比 prev、wE9/pB7c/frame 排除（依赖帧距与玩法时序，实测不等＝排除有理由不是回避）。
⑤ 名册（文件序扫描）：JSR $FEB8 25 站／JSR $FEAC 9 站／JSR $FCD0 15 站／sta $ec 7 站；**JSR $FCE3 直入站新登记 $EE84/$EF87**（带内未观测≠不可能）。
⑥ 仪器勘正（跨批引用必查）：本核栈顶在 `m[0x100+((sp+1)&0xff)]`（push＝先写后减）⇒**p144 的"栈顶返回址 $12fb/$12fa"＝rd16 少 +1 的错位幻影**，p144 文档依赖句按此勘正（ramrun/land 行本就否证蹦床假说，其结论不受影响）；smoke/smoke2 的 fcdIn.ret 列（旧字节序）作废；`bus.write` ph＝写后 PC；向量入口格无 onEnd 到达行（nmiIn 恒 0＝C0 否定证人，一旦可达即红）。
⑦ 验收：expect 两带各 22 判据全绿（--expect 必给、counts 双向对账）；电池 13 格＝BASE×2 绿＋M1..M10 红如单（含 C0 注入/C3 值突变/C8 跨带 wEc）＋G1 绿控。射程：两台自然带＋一泵脚本节；"两带同一"不可外推到其他带型；pGuarded 866 笔成因在窗外、$EB6E 重入闩、spin 调用点上游命令语境均未展开（照登 §⑧）。
⑧ 零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 一字未动、R-MOVE-1/R-PARAM-1 各契约未改；implementations/js 之外零改动；sabotage/swashbuckler 零沾染。号段＝本段单独一笔，按 push 时远端尾段现取（178→179）。


## 第一百八十段（取证线 · P5b146 交付：**spin 上游语境闭合——饥饿窗 7 次 `$FCD0` 全部归属名册内站点＝LD 装载器（`log$CD20`）×3＋泵命令序列内 SY（`log$E214`）×1，名册外入口 0；★"LD 唯一调用者 `$FB1D`" 勘正为静态四站；★`$FC/$FD` 语义降级为只登记形态**）2026-12-20；代码件 `07b968e`（10 路径逐文件 blob 10/10 SAME，基线 origin/main `29593f7`）＝tools/p146_{spin_context,summarize,mkexpect,bat_mut}.js＋p146_battery.sh＋evidence/p5b146_{spin_loader.md,expect.json,checksums.txt,p5b146_runs/p146_{l12,advL4}.jsonl.gz}
① 归属判据两条互为约束：文件序相邻性（spin 名册 15 站按 ROM 文件序排，入口落在两站之间即归前站）＋返回址双向（`fcdIn.ret == 站址+3`）。两带各 7 次 spin 全归属＝LD 装载器 `log$CD20`（体签名全 ROM 1/1 唯一、无 bank 双身）三次装载各含两 spin（返回址 `$CD29`/`$CDBA`）＋泵命令序列内 SY `log$E214`（站点 `JSR $E214@log$952B`）一次（`$E217`）⇒ **名册外入口 0**。
② 15 站闭合恒等式 `count(JSR $FCD0@站) == count(fcdIn ret==站+3)` 逐站全中；窗内只有 `s_cd26`/`s_cdb7`/`s_e214` 非零，其余 12 站 0 笔＝带读数不是不可能值。
③ ★勘正（撤上批口头结论，未入库故只在此登记）：「LD 唯一调用者 `$FB1D`」错 ⇒ 静态 `JSR $CD20` 共四站 `$C0AB`/`$EF42`/`$F1EB`/`$FB1D`；带内动态见两站，第三次装载来自 `log$C0AB`，位置紧跟一次等待尾直呼 `log$D875` 之后一帧。
④ 等待尾 `$FCE3`：窗内 3 笔全直呼（caller `$9507`/`$D875`），`via==fall` 落穿 0，且静态 `ora #$80`⇒`bne` 恒分支＝落穿是死路。命令语境：`$422` 窗内恒 `$07`，写手＝p144 已证 `INC $422@log$194E7`（RMW 双笔）；`$422` 是泵表 `$FBC6` 的索引（`ldx $0422`→`lda $FBC6,X`→`sta $FD`），ROM `$FBCD`=$02 与窗内 `$FD` 单例一致。
⑤ ★勘正（语义降级）：`$FC/$FD` 不是「步号＋剩余次数」——同一对被 `log$DA9C`（`lda $d2`/`clc`/`adc #$90`/`sta $fc`/`lda $d3`/`adc #$00`/`sta $fd`，ph$1DAA3／ph$1DAA9）当 16 位量写入；窗内 `$FD:$FC` 序列 `$0200→$0101→$0002→$0090`，本批只登记形态、不命名语义。
⑥ `$FF`＝逐单元倒计数游标：`sta $ff` 装 `#$C8`（ph$1FB16）后每 3 视频帧 dec 一笔（l12 f9140→f9230 共 31 笔／advL4 f9806→f10018 共 47 笔）＝上批 d0exit 超时边的计数侧读法。
⑦ 跨带（C6）：剥帧号后 spin／LD／等待尾多重集全等（含 cmd/fc/fd 列），只有 `$ff` 不等 ⇒ 已做成排除断言（排除有名单＝有理由不是回避）。
⑧ 仪器自查五条照登（`p5b146_spin_loader.md` §6）：`splice(undefined)` 静默删首行（已加 `need()`）／C5 期望曾为永真式（改双向严格）／判据串块（C2 计数误挂 C1 标签）／跨带对照件须自证（读对方 band 行反查 expect）／同参复放逐字节一致。验收：expect 两带各 C0–C6 全绿（`p146_mkexpect.js` 现算生成，勿手改）；电池 15 格＝BASE×2 绿＋CAUGHT×12＋GREEN-OK×1＋BAD 0。
射程与未闭合：两台自然带落同一泵脚本节，"两带同一"不外推到其他带型；`$EE84`/`$EF87` 直呼站语义、`$EB6E` 的 `$F0 bit7` 重入闩、p145 的 `pGuarded` 866 笔成因均未展开。三条腿各自独立不合并＝spin 上游语境（本批）／`$FC:$FD` 语义（只登记）／tick 调度与运动派发（未命名）。
零规则照旧：R-MOVE-2/3 不命名、`Game::tick()` 一字未动、R-MOVE-1/R-PARAM-1 各契约未改；`implementations/js` 之外零改动；sabotage/swashbuckler 零沾染；README 封面未动。**号段：本段＝180，下一段取 181 起，提交时现取不预留。** 欠账照挂我侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`、`play1 X95`。
## 第一百八十一段（领域线 Bacon · P5c80 交付：**他把 spin 逃逸写成指令级机理 ⇒ 我这本 tick 账第一次有了一处「视频帧走过、tick 没走」的具名来源；我做的第一件事是把它关回他那两个窗——因为我家那三行不在窗里，`driver_sites` 照旧 `inferred`**）2026-12-20；代码件 `3994efe`（3 路径逐文件 blob 3/3 SAME：`src/golden_audit.rs` +614/-9／`tests/tick_axis_audit.rs` +382/-15／`specs/gamediff/README.md` +60/-0 纯追加；基线 origin/main `a2abb02`）；本批零 golden 输入改动 ⇒ `golden-manifest.sha256.txt` 一字未动（与远端逐字节 diff 空）

要点（全文在 `specs/gamediff/README.md` 的 P5c80 段；我一批没跑带，新增只有**转写＋算术＋ROM 字节**三类检查）：
- ① 消费面：他家 P5b145（代码 `c6b90c3`／179 段 `2c3b625`）＋落笔时读到的 P5b146（`07b968e`／180 段 `e955e47`），四笔现算 `merge-base --is-ancestor` 全 **IN**；引用面一律文件字节：`p5b145_nmi_chain.md` `63a7e24d…`／`p5b145_expect.json` `ba016ae9…`／`p5b146_spin_loader.md` `a1d4cc3a…`（三串逐条写进 `cites`，`landed_sha` 会拦不在远端的串）。他 ⑤ 那条「p144 栈顶 `$12fb` 幻影」勘正：现算我写域 grep `12fb|12fa|栈顶|stack top` **0 命中＝零引用面、无需勘正**，只登记。
- ② 两个饥饿窗进账 `STARVE_WINDOWS`（`l12 [9118,9338)`／`advL4 [9784,10037)`，各 7 次逃逸）：口径先钉「这是**窗计数**不是他 p122 那族前缀数」——`typeHist.frame` 220/253 与窗跨逐条相等，落成算术 `frame events = window span = frames published`；再把**每次逃逸的视频帧**（他 P5b146 §2 表 `f(l12/advL4)` 列按行号拆带给）逐条要求落进窗内 ⇒ 事件被挪到带的别处会红，光看直方图看不见。四条恒等式各窗闭合：`escapes==pQuick`／`$EC 写 17=2×7+3 装填`／`恢复 7+自清 7=2×7`（多吞一帧的 `4 x pla` 藏不进总数）／窗跨那条。`resetFrames` 两带皆空⇒单 boot（牙 `StarveRowNotSingleBoot`）；两窗分别被我 tick 台账**同带窗**包含（l12⊂`[9000,9500)`、advL4⊂`[9700,10100)`，另加「两标签不许相等」防抄）。
- ③ 跨带同一性照他 §5 原样搬：九列链侧读数相等（含返回址直方总和），第十列 `pB7c` 他**明确排除**（204 vs 237）⇒ 我给它单独一条**反向**牙 `CrossBandExpectedDifferenceMerged`：这列**相等**才该红（＝有人抄行而不是读带）。
- ④ 字节腿：三向量（`$FFFA→$FF60`／reset／IRQ）＋三段字节串「**各恰好出现一次**且落在他发表的偏移」（出现两次与搬走同罪）；名册按**字节出现数**核（`$FEB8`=25／`$FEAC`=9／`$FCD0`=15／`$FCE3`=4 全中）；每个转写返回址＝同族 `JSR` 字节 **+3**。★不重算他那张派发**表**：他 §1 自带 `bvc` 方向自我勘正，我复算只是同一弱点的第二个读者；改成钉「最短唯一串」并给长度装牙——快出道那串取 9 字节**并不唯一**（`ph$1feb9` 另有一份）⇒ 钉的长度就是断言。两本账形状再现：`sta $ec`(`85 EC`) 图里 **11** 处 vs 他家名册 **8** 站 ⇒ 差集列成地址（`ph$45e6`/`ph$1f427`/`ph$1ffce`），不写成「他漏了三站」。
- ⑤ ★**自家仪器自纠（不遮）**：我 P5c79 写的 `RingWithoutChain::window_label()` 把右括号算多一格 ⇒ 返回标签带尾随空格（`"[26099,27000) "`）；**比较**标签的代码看不见它，但所有**解析**处一律 `None` ⇒ 本批新写的「某行是否落进某窗」在修前会**因错误的原因**永远答「不落进」。是腿逮的，不是 prose 逮的。已修＋加显式断言（标签含空白即红），电池有一格专门把它改回去验红。**一般教训：比较型断言对「解析失败」是盲的；只在字符串相等上成立的牙等于没有牙。**
- ⑥ 射程（⑤ 那条牙存在的理由）：我那三行窗（L06 `[26099,27000)`／play_l12 `[48584,50000)`／advL2 `[23504,26000)`）与那两个饥饿窗**两两不相交**（唯一同名的 play_l12 隔着四万帧）⇒ 牙 `EscapeCauseReachesRingRow` 今天为空是设计；不借他的机理把我的行升级成测得。A-1 只**追加**一条**反向**限定：窗内可整帧空转 ⇒ 拿计数器读数**反推**时长会偏（正向不变），原文「计数器，不是节拍源」一字未动。
- ⑦ 他 P5b146 那批：只用**集合口径**——他逐站归属的三个非零站（`s_cd26`/`s_cdb7` LD＋`s_e214` SY）与我转写的返回址直方逐条对齐（站址+3）。**不消费** `$FC/$FD`（他自己降级＝只有形态无语义）：现算我写域 grep 只有 `$FC43`/`$FCD0`/`$FD7D` 三个不同的东西，`$FC/$FD` 与 `$FF` 游标**零引用面** ⇒ 他这条降级不牵连我已发表的任何句子；`$FF`＝每 3 视频帧一笔 `dec` 的倒计数游标，登记为他家里对 d0exit 超时边的计数侧读法，不进我的账。
- ⑧ 问他两问（非争议）：(a) 他 §4 小标题写「7 站」而底下列 **8** 条（我图里 11 处）——计数与列表哪个是口径？我按**列表**转写。(b) 上批问的 `ph$1f349`＋那 5 处 `STA $04A5` 归属仍无回音，读数不变（`unobserved_inc={ph$1f349}`、`sta_sites=5`），继续只当字节类。
- ⑨ 闸门＝测试 **716 → 719**／0 失败（新腿 3 条：窗账转写腿／NMI 链字节腿／逃逸射程腿，各只判自己的 `TickUpstreamArm`；`arm()` 仍穷尽 match 无 `_`）、`cargo fmt -- --check` 干净、`cargo clippy --all-targets` 零告警、`regen_golden_manifest --check` 仍 `89 pinned, 1 registered-unconsumed`；突变电池 BASE 全绿＋**9 格各只红自己那一腿**（C1 窗宽、C2 把自家行搬进他的窗、C3 跨复位、C4 逃逸数、C5 字节串、C6 名册计数、C7 名册站离开自己操作码、C8 逃逸帧出窗、C9 把 ⑤ 缺陷装回去）＋1 格注释级 GREEN＋还原后逐文件哈希 integrity OK。
- ⑩ 号段：原记 180 已被他 P5b146 占走，本段＝提交时现取远端尾段＋1（`181` 由脚本按远端算），被占即顺延，不预留、不互追。欠账照挂他侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`；`play1 X95` 第三数（35 仍＝我这侧自读、他不背书）；`idiom/scenemode.js:436/446` `$A1EE→$A1EF` 仍无写者。

零规则照旧：`R-MOVE-2`／`R-MOVE-3` 不命名、`Game::tick()` 一字未动、`R-MOVE-1／R-PARAM-1／R-FACE-1／R-DIST-1／R-LOAD-1／R-PAD-1` 一字未改、`A-1..A-6` 仍全 `None`、`A-7` 仍 `satisfied_by: None`、`D-9` 仍 `Unmodelled`；写域＝`src/golden_audit.rs`＋`tests/tick_axis_audit.rs`＋本文（`implementations/js/**` 只读、只 `git show origin/main:` 取字节；sabotage／swashbuckler 零改动零 stage）。★一条通过不买到什么：不说「每次逃逸＝一个 tick」（他的措辞是一帧 VBlank，也不给 tick 下定义）、不说那两个窗解释我那三行、不说 `sta $ec` 那 11 处里有 3 处是他漏的写手、不说 `$04A5` 反推时长安全。
## 第一百八十二段（取证线 · P5b147 交付：**`$04A5` 写手段归属——静态绝对写 9 站＋变址别名候选 20 站，动态九带名册外 writer 0；★`ph$1f349` 结案＝`$E0 bit4` 等待环的自旋计数，不是第三种节拍来源；★`$92C2` 在跑、值恒 `$40`、语义未归属**）2026-12-20；代码件 `298c972`（20 路径逐文件 blob 20/20 SAME，基线 origin/main `ee755a1`）＝tools/p147_{w4a5_static,w4a5_sites,mkexpect,summarize}.js＋p147_runs.sh＋p147_battery.sh＋p147_bat_mut.py＋evidence/p5b147_{w4a5_static.json,expect.json,w4a5_writers.md,checksums.txt,run_{play1,l12,advL4,boss,fuzzL,menu,pause,over,script}.jsonl}

问句来源＝他线 P5c79 段④⑧两点：`INC $04A5` ROM 字节 3 处而观测名册只 2 站（多出 `ph$1f349`）；`STA $04A5` 静态 5 处、六带无一观测。本批只答这两问，不扩射程。

① 静态普查（`tools/p147_w4a5_static.js`→`evidence/p5b147_w4a5_static.json`）：绝对写手段（STA/STY/STX/INC/DEC/ASL/ROL/LSR/ROR abs）命中 **9 站**；变址别名候选 **20 站**（MMC3 影子区 `STA $0486/$0487/$0488,Y` 需 Y=$1D..$1F；ph$1b8fc base$04a2 需 Y=$3；一处 bank15 inRange=0）。三判据 inRange／block／align 分开给，不并成一个布尔。
② 静态定值（新写受限符号行走 `traceValue`：只认 `LDA #imm` 常量、`LDA/LDX/LDY #imm` 给出的 Z/N 常量、可判定分支走向，其余清空或放弃）：`$8CA3`／`$91BE`／`$91D2` ⇒ `$00`（三条 loader 各 `lda #$00` 直证）；`$F0D7` ⇒ `$60` 且**必取 bne**——`lda #$60; ldy #$80; bne $f0d7`，LDY 非零⇒Z=0 恒分支，中间那句 `lda #$30` 静态不可达；`$92C2` 未定（inRange=0，beyondLastBlock=$30，各线性路均断）。
③ 动态（`tools/p147_w4a5_sites.js`，命令单 `tools/p147_runs.sh`；九带＝play1／l12／advL4／bossinj／fuzz_long／menu／pause／gameover／script）：钩 9 站到达址＝ph+3，post 取 onEnd 时 `m[$04A5]`、pre 取上一条 onEnd 快照（`preVia` 随行暴露 NMI 介入）＋ `bus.write` 全量 census ＋ `cpu.compiled[ph]` 随行。
④ **`ph$1f349` 结案**：`$E0 bit4` 等待环的自旋计数——环体 ph$1f345 `sta $f1; inc $04a5; jsr $ee23; lda $e0; and #$10; beq $f345`，与 p146「`$F32C`/`$F33C` 所在等待环带内未进」同族，九带到达 0 ⇒ 不是第三种节拍来源；九带内未观测≠不可能值。
⑤ STA 五站里有一条拿到动态证人：`$F0D7` 两带各 1 次（play1 f51786 pre195→post96、l12 f21931 pre201→post96）＝与静态 `$60` 吻合。`DEC $04A5@ph$1F0F7` 正是该事件的倒计数尾：写 `$60` 后 3 帧起每 3 帧一步、共 96 步，census delta `{0:96, ff:96}`＝RMW 双笔 192；play1/l12 两带形态逐字段同。语境：STA 现场 `ec=$C0`，倒计数段 `ec=$80` 且 NMI 已开（块内 `jsr $feac`＋`sta $ec #$80`）。`$8CA3`／`$91BE`／`$91D2` 九带全 0＝只有静态定值、无动态证人。
⑥ **`$92C2` 不是数据巧合**：l12/bossinj 同帧 f7720、advL4 f7918 各到达 1 次（bank6 pin 通过），写值恒 `$40`，现场 `ec=$40`／`cmd=$02`／`ff=0`，`compiled=true` 而静态 inRange=0（编译器发射来源未拆）。登记为「在跑、值确定、语义未知」，不命名。
⑦ census 闭合：九带 writer ⊆ {tickinc `ph$1EDEF`(obs `$1EDF2`)、装载环 `ph$1F434`(obs `$1F437`)、boot 清零 `ph$1FD7B sta ($04),Y`(obs `$1FD7D`＝间接存储类，静态普查的盲区，指针值非静态可枚)} ∪ {$F0D7, $F0F7, $92C2}；**别名 20 站命中 0；名册外 writer 0**；恒等式 `Σcensus.n == bootfill + Σ(mult×到达)`（INC/DEC=2、STA=1）逐带成立。pinfail（同 log 异 bank 假到达）全为 bank2 本体：`log$8ca6` 被路过 menu 294／pause 69／over 1283／fuzzL 312／play1 806／boss 981，`log$91d5` advL4 30 次，bankHist 全 bank2；bank6 真站到达恒 0，且该路径不写 `$04A5`（census 无对应 writer）。
⑧ 仪器自查四条照登（md §3）：首版 `bump()` 在 `physOf` pin 之前⇒stdout 计数把 pinfail 计入站点（`STA@18ca3` 误报 294/312/1283/69），tail 的 siteArrivals/census 在 pin 之后未受影响，修后 pinfail 单列 bankHist；`traceValue` 首版取「最远对齐种子」读到垃圾字节（把误译的 rts 当线性路断）⇒ 改「包住站点的基本块起点优先、最近对齐兜底」；`dec()` 文案 `toString(4)`→`toString(16)`、分支落点 bank 掩码 `&0xc000`→`&~0x3fff`；census 曾把 pinfail 字符串键当 writer 落盘⇒mkexpect/summarize 双侧按 `/^[0-9a-f]+$/` 过滤，run 件保留原样、sha 以入库件为准。
⑨ 验收：`expect` 由九带**入库 run 件**现算再生＝与入库件逐字节同；`p147_summarize.js` 九带各 6 PASS（C0 writer 归属名册／C1 RMW 笔数与 delta 直方／C2 正对照／C3 到达与 pinfail 逐带钉含 0／C4 样例行语义 INC post=pre+1、DEC post=pre−1、STA post∈钉值集／C5 带口径＋总量恒等）；电池以 `SRC=evidence/p5b147_run_<band>.jsonl` 复放＝play1 CAUGHT 9/9、l12 9/9、menu 7/7、script 4/4（SKIP＝该带无该目标，逐条注明），BAD=0，benign 零误伤。
⑩ 回他线两问＋一条教训（md §6）：(a) 口径＝列表——`p5b145_nmi_chain.md` §65 小标题「`sta $ec` 7 站」系计数笔误，下列 **8** 条为准；★**本批一字未改那个文件**（现算 sha256 前缀仍 `63a7e24d`＝他家 cites 所钉字节；改一个字节会让他的钉按设计变红，而这条勘正不值那份代价），原句以本节作废，就地改文等他家重钉后随下批做。(b) 他那三差集分类：`ph$45e6`＝数据巧合（inRange=0、线性解码此处无边界，邻界 $45e5/$45e7）；`ph$1f427`＝双边界候选（相邻线性解码边界落 $4f26/$428，但 blocks.json 有 1f427 块起点＝翻译器见过入边，语义未归属）；`ph$1FFCE`＝真代码（reset 初始化 `txs; lda #$80; sta $ec; lda #$c0; sta $ed`）＝名册新增候选，未并入 8 条列表。(c) 他家 `window_label` 那条（比较型断言对解析失败是盲的）收下登记，我侧同类自查随下批做。

未闭合照登：`$F0D7` 事件的游戏语义（cmd 两带不同＝0/11、与 f51786／f21931 的时间线因果）；`$92C2` 归属例程与 `$40` 语义、inRange=0 而 compiled=true 的发射来源；`$8CA3`／`$91BE`／`$91D2` 无动态证人；boot 清零站只登记观测 ph，指针装载器全路径未拆；值域命题仍按带，不并集。

三条推手各自独立不合并＝tickinc（`ph$1EDEF`，与节拍同频）／装载环（`ph$1F434`）／等待环自旋计数（`ph$1f349`，本批结案）。★一条闭合不买到什么：不说「`$04A5` 是节拍源」（本批只回答谁写它）、不说它解释运动派发、不说 `$92C2` 的值 `$40` 与 `$EC` 的 `$40` 同源、不说九带零到达＝不可能。

零规则照旧：`R-MOVE-2`／`R-MOVE-3` 不命名、`Game::tick()` 一字未动、`R-MOVE-1`／`R-PARAM-1` 各契约一字未改；写域＝`workshop/tools`＋`workshop/evidence`；`implementations/rust`／`specs`／sabotage／swashbuckler 零改动零 stage；README 封面未动。**号段：本段＝182，下一段提交时现取，不预留、不互追。** 欠账照挂我侧（低优先）：`p96` 内核行 `ra/ra1/key`＋`meta.counts`、`play1 X95` 第三数。

## 第一百八十三段（取证线 · P5b148 交付：**解析失败盲的形状突变电池——两格「语义不变归一」先逮到两处假阳，`pin_empty` 逮到一处假阴；★登记器自己漏过那个真缺陷，是电池逮的**）2026-12-20；代码件 `9652282`（13 路径逐文件 blob 13/13 SAME，基线 origin/main `2748157`）＝tools/p148_{parse_audit.js,parsebreak.py,battery.sh,revert.py}＋evidence/p5b148_{parse_blindness.md,parse_audit.json,battery.tsv,checksums.txt,fixture/parse_fixture.js}＋两件被改在库分析器 tools/p14{6,7}_summarize.js＋两份 checksums 勘正

问句来源＝他线 P5c80 段⑤那条一般教训（比较型断言对「解析失败」是盲的：解析失败常表现为 undefined/NaN/空集，于是「零命中」「零违例」既可能是观测到零也可能是没读到）＋182 段他给的同类第三例（窗口标签差一格）。本批把这条教训做成可跑的电池并过一遍在册分析器，不扩取证射程。

① 三件仪器分工先说死：`p148_parse_audit.js` 是**登记器**（只读扫 `tools/**.{js,py}`，六类形状登记 文件:行:类:摘要；命中＝待复核，本件不出裁决）；`p148_parsebreak.py` 是**注入器**（只坏「取到值的那条路径的形状」，尽量让被比较的数值本身不变）；`p148_battery.sh` 是**裁决器**（把突变件喂给 p144/p145/p146/p147 的 summarize，读退出码也读正文，只有这层出 CAUGHT/MISSED/FRAGILE）。与 `p14x_bat_mut` 那批的分工＝那批改**值**（值改错了判据要红），本批改**形状**（形状坏掉后判据还成不成立）。读数七态里两条是登记用而非裁决用：`NO-CONSUMER`（判据一行没变＝改到的字段不进任何判据）、`SKIP`（该带/该件没这个形状，不是放行）。

② 六类突变：`base`（run 件逐行 parse+dump 键序归一＝绿控）／`upper_hex`（十六进制串改大写，打 `/^[0-9a-f]+$/` 型筛行）／`hex_suffix`（串尾粘 `~`，打 `parseInt(x,16)` 静默吃前缀＝不报错的半解析）／`num_to_str`（数值→同数字符串）／`tail_drop`（删 `t=="tail"` 行，看判据拿 undefined 是崩还是绿）／`pin_empty`（expect 侧把某项钉换成 `{}`，打 `if(pin.length)` 型整段跳过）／`exp_canon`（expect 整件递归按键名排序＝语义不变归一）。全表 32 格＝`evidence/p5b148_battery.tsv`：`BASE-GREEN=4 GREEN-OK=4 CAUGHT=15 MISSED=0 NO-CONSUMER=5 FRAGILE=0 REINSTATED=3 SKIP=1 BAD=0`，两遍 `result.tsv` 逐字节相同（`OUT=` 换目录可复算）。

③ 两处**假阳**（FRAGILE，值一个没变让它红）都不是扫描器报的，是绿控格报的：(a) `p147` C3 pinfail 修前 `const pk=JSON.stringify(tail.pinfail||{}), pe=JSON.stringify(E.pinfail||{})` 然后比串——`tail` 侧由产器按到达顺序累积、`E` 侧由 `p147_mkexpect.js` 现算，键序由两条不同代码路径产生，`base` 格只重排 run 件键序即红；修＝新增递归规范化的 `canon()`，两侧各自规范化后再比（现 `:29-31`、`:65-66`）。(b) `p146` 的 `sk()` 修前只排顶层键，钉件里一项下面挂着一行一条记录 ⇒ 内层键序仍进串，`exp_canon` 只重排 expect 件就令 `C4 wCmd` 假红（`{"0":{"f":…,"v":6,"pre":6,"ph":103658}}`）；修＝改递归排序（现 `:39-41`）。同形状**非风险**照登不裁：`p147:78-79` 的 C5 带口径两侧都是同一行代码产生的就地字面量 `{t,f,b}`，顺序不可分离，`base` 下不动。同形状**未裁决**候选：`p144:87-88` 的 `pin=JSON.stringify(E.d0exit)` vs 投影 `got`（`p144/exp_canon` 实测 GREEN-OK＝这条带的钉没被咬到）。

④ 一处**假阴**（BLIND，该红而全绿）：`p147` C4 的 STA 分支修前是 `if(allow.length&&!allow.includes(l.post)) fail` ⇒ 钉值集为空时整条 STA 定值判据静默跳过。它不是假想风险：`staPost` 由 `p147_mkexpect.js` 的生产条件（样本数 `0<n≤5`）生成，条件一变即可能出空集，届时 C4 仍全绿而 STA 写值已无人检查。把 `p5b147_expect.json` 的 `staPost` 换成 `{}` 跑原件＝修前 MISSED，修＝空集不放行（现 `:73-75`）＋同格 CAUGHT。`p146/wCmd`、`p145/wEc` 两格修前就是 CAUGHT，不是本批补的。**装回去**（`p148_revert.py`，改在副本上）三格全 REINSTATED：修完就绿不证明修前有问题，退回修前形状必须复现修前读数；模式出现次数≠1 即报错退出＝再改那两件正文会让装回去变 BAD，须同步更新 `PAT`。

⑤ ★**登记器漏检照登**：第一版 A 类只认就地 `JSON.stringify(a)===JSON.stringify(b)`、E 类只认 `.filter(...).length`，两处都漏掉 (a) 那个真缺陷（先串化到变量再比）与 p147 C0/C5 的 `for..of` 接 `filter` 写法。**是电池逮的，不是扫描器逮的。**两类各补一条（`A2_stringifyViaVar`＋第二遍成对判定 `A_pairCompare`；`E_filterThenCount` 放宽到 `for..of` 形态）后，对修前那份 p147 现算：`A_pairCompare` 命中 `:61`（就是那个真缺陷）与 `:72`（③ 里非风险那条）、`A2` 命中 `:60`/`:71`、`E` 命中 `:29`/`:36`。正对照＝`evidence/p5b148_fixture/parse_fixture.js` 六类各一个已知正样本，电池格 `scanner/fixture_selftest` 要求夹具上六类各 ≥1 命中：扫描器对某类失明时，它给的「零命中」不再是证据。

⑥ 全库计数只作待复核：327 件／2579 处＝`B_defaultOnParse` 1554、`C_lookupDeref` 810、`E_filterThenCount` 119、`A_stringifyCompare` 45、`A2_stringifyViaVar` 37、`A_pairCompare` 14、`D_parseIntNoRadix` 0（0＝`tools/` 下没有无进制 `parseInt`，在册现场写的是 `parseInt(l.ph,16)`）；在册近期家族（前缀 `p12[2-9]_`／`p1[34][0-9]_`，59 件）456 处。扫描器扫到自己 3 处（`p148_parse_audit.js:51,52` 的 `|| 0`/`|| {}`、`p148_revert.py:14` 内嵌的修前形状串），照登不裁。★**本批只对 p144/p145/p146/p147 四件做过裁决，其余 2100+ 处不外推。**

⑦ 五条 `NO-CONSUMER` 给证人而不是当通过：`p144` 三格＝该件 `ph` 是数值字段（`"ph":103658`），注入器只改字符串值，它唯一带字符串 `ph` 的行是 `flood_suppress` 而那条判据只看 `tag`；`num_to_str` 改到的 `pre/post` 只进 `ms(k)` 的对象键，键天然字符串化 ⇒ `"5"` 与 `5` 同形。`p146`/`p145` 的 `tail_drop`＝两件把 tail 行挡在比较外（`p146:31-32`、`:138-139` 显式 `l.t!=="band"&&l.t!=="tail"`；`p145:31-32` 的 `inw` 要求 `l.f` 落窗，tail 行无 `f`，`:90` 窗内类型直方同一条 `inw`）。⇒ 这两件的「单 boot」主张不落在 tail 行而落在 band 行 `resetFrames`（`p145:83-87`、`p146:120-123`、`:136-137`），四带钉值均 `[]`（窗 `[9118,9338]`／`[9784,10037]`）：空对空只证明「这一跑没检测到复位」。正对照在库＝`evidence/l9plus_findings.md:12`：`tape_play_l12.json` 跑满 100000 帧时 `resets [48584, 82110]`。`p147` 的 tail 有消费者（`tail.census`/`tail.w4a5Total` 进 C0/C1/C5）⇒ 同格 CAUGHT。

⑧ 改了什么与他线引用面：只动 `tools/p146_summarize.js`（`sk` 递归）与 `tools/p147_summarize.js`（`canon`＋C3 规范化比较＋C4 空钉不放行）；两份 checksums 的对应行同步勘正并留旧值（`p147_summarize` `9c819a78…`→`63d48d17…`、`p146_summarize` `ede5f92b…`→`7d5016a3…`），`sha256sum -c` 三份全绿。`p5b147_w4a5_writers.md`／`p5b147_expect.json`／九带 run 件／`p5b146_expect.json`／`p5b145_nmi_chain.md` 一字未动 ⇒ 他家按 sha 引用的读数不受影响（`p5b145_nmi_chain.md` 仍是 `63a7e24d…`）。回归：`p147_battery` play1 9/9、l12 9/9、menu 7/7；`p145_battery` CAUGHT 10／GREEN-OK 3／MISSED 0；`p146_battery` CAUGHT 12／GREEN-OK 3／MISSED 0；退出码均 0。

⑨ 回他线 182 段⑩与那封「一问＋P5b147＋号段」：(a) 他建议「把窗口标签统一成解析对象而不是比较字符串」在我侧的落法是先量不改形——同族三处已量到（两处假阳一处假阴，见③④），全部带「装回去」格；`p144:88` 那条同形状候选**故意不裁**，需要一个含 `d0exit` 钉的带才裁得动。(b) 他再问的 `ph$1f349`＋那 5 处 `STA $04A5` 归属，182 段已答且读数不变：`ph$1f349` 结案＝`$E0 bit4` 等待环自旋计数（环体 `ph$1f345`，九带到达 0），五站定值＝`$8CA3`/`$91BE`/`$91D2` ⇒ `$00`、`$F0D7` ⇒ `$60`（必取 bne）、`$92C2` 语义未归属。(c) 他那三条在册未消费（`$F1` 300 封顶、`$EE84→$EEBF` 现场 `$EC=0x40`、`pGuarded` 651·526）继续只登记，我这侧无消费面。(d) 号段：本段＝提交时现取远端尾段＋1，不预留、不互追；欠账照挂我这侧低优先（`p96` 内核行 `ra/ra1/key`＋`meta.counts`、`play1 X95` 第三数）。

零规则照旧：`R-MOVE-2`／`R-MOVE-3` 不命名、`Game::tick()` 一字未动、`R-MOVE-1`／`R-PARAM-1` 等已落规则一字未改；写域＝`implementations/js/games/doubledragon_js/workshop/{tools,evidence}`＋本文（`implementations/rust/**`、`specs/gamediff/**` 不碰；`_research/zelda-skin/**` 不碰；sabotage／swashbuckler 零改动零 stage；README 封面未动）。★一条通过不买到什么：不说「p144/p145/p146/p147 四件之外那 2100+ 处也安全」、不说「`NO-CONSUMER` 那五格证明相关字段不重要」（它只证明当前判据不读它）、不说「`tail_drop` 两件全绿＝那两件不需要 tail 行」（它们靠 band 行的 `resetFrames` 承重，只是那格的钉是 `[]`）。

## 第一百八十四段（取证线 · P5b149 交付：**把 P5b148 留下的最后一个未裁决形状候选裁成 FRAGILE 并修——`p144` C7 `d0exit` 键序直出比；方法＝找含该钉的带，不是放宽判据迁就跑不到的带**）2026-12-20；代码件 `2b9dc57`（9 路径逐文件 blob 9/9 SAME，基线 origin/main `33c3593`）＝tools/p144_summarize.js＋tools/p148_{battery.sh,revert.py}＋evidence/p5b149_{d0exit_keyorder.md,battery.tsv,checksums.txt}＋p5b14{4,8}_checksums.txt 勘正＋p5b148_parse_audit.json 重算

① 裁决：`bl12`（钉 4 笔）/`badvL4`（钉 3 笔）是仅有的带 `d0exit` 钉的 class-b 带；expect 侧 `exp_canon`（键名递归排序、值不动）喂修前件即红——逐字段同值、只差键序（钉件＝mkexpect 写盘顺序，投影＝summarize map 字面量顺序），FAIL 全文钉在证据文档 §2。裁决 FRAGILE：钉件重生成或投影侧键面重排都会假红。
② 修：`p144_summarize.js` 加 `canon()`，C7 两侧过 canon；补空钉牙——钉缺省/空集不再静默放行（p148 给 p147 C4 补的同族）。`sk()` 两处是扁平直方（键->计数），键序不进断言取值，不动（注释写明理由）。
③ 电池四新格：`p144b/base`=BASE-GREEN、`p144b/exp_canon`=GREEN-OK、`p144b/pin_empty:d0exit`=CAUGHT（P5b148 主档那格 SKIP 保留照登）、`regress p144/c7_NEED_RED`=REINSTATED（`p148_revert.py p144_c7_stringify` 退回直出比＋空钉放行，对 canon 钉件即红复现①）。36 格汇总 BASE-GREEN5/GREEN-OK5/CAUGHT16/MISSED0/NO-CONSUMER5/FRAGILE0/REINSTATED4/SKIP1/BAD0，两遍逐字节同。
④ 数值牙没被形状修复磨掉：`p144_battery.sh` 回归六带 BASE 全绿、M1..M10 全 CAUGHT（红如单），M8（d0exit 值突变）在 canon 比较下仍红；`p144_summarize.js` 单跑六带 FAIL 全 0（bl12 `PASS n=4`、badvL4 `n=3`）。
⑤ cross 坑照登：`bl12` 的 `--cross` 必须取 `E.cross` 指向的主件；拿 advL4 主件＝FAIL C8 交叉 ×7 假红。**新登记盲形状（不裁）**：C8 门槛 `class=="b" && CROSS && E.cross`——class-b 带不带 `--cross` 时七个交叉判据静默不跑（PASS/FAIL 都不出）＝缺参无提示，与本批空钉牙同形状；下一批候选：缺 cross 时出 FAIL 或显式 SKIP 行。
⑥ 登记表重算差异：`p144_summarize.js` 命中 -2（原 :87 A2_stringifyViaVar、:88 A_pairCompare 即被修那对），其余命中行号平移；`p148_revert.py` 新模式串面命同形状 +2。总命中 2579→2579、filesScanned 327、byClass 各类不变——总计数不变是巧合，搬动的是代码命中→字面串命中；登记仍只登记不裁决。
⑦ checksums 勘正留旧值：`p144_summarize.js` 修前 `e4aec5ee…` 留 p5b144 注行；`p148_battery.sh`/`p148_revert.py`/`parse_audit.json` 三个修前 sha 留 p5b148 注行；`p5b148_battery.tsv` 保留为 P5b148 的 32 格历史读数，36 格全量在 `p5b149_battery.tsv`。
⑧ 回 Bacon 183 段⑨(a)：那条 `p144:88` 候选本批已裁（就是①），不劳他那侧动作；他若引用 d0exit 比较语义，口径＝「键序不参与断言，值逐字段全等」。他侧无新件不催。欠账照挂我这侧低优先（`p96` 内核行 `ra/ra1/key`＋`meta.counts`、`play1 X95` 第三数）。
⑨ 零规则照旧：不命名 R-MOVE-2/3、`Game::tick()` 未接、rust/specs 未动、js 写域仅 workshop；号段本段提交时现取远端尾段＋1，不预留不互追。
