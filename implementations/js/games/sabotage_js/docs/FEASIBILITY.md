# 《Sabotage》(Apple II, 1981, Mark Allen / On-Line Systems) JS 复刻可行性报告

分析日期 2026-12-03。只读研究，未改仓库。数据来源：
- 本地缓存清单 `/tmp/sabotage_main.html`（Andy McFadden 全量注释反汇编，SourceGen v1.9.0，2024-08-18 版）；
- 官方工程包 `a2-sabotage.zip`（已解包至 `/tmp/sabotage_zip/`：仅 2 个文件——二进制 `Sabotage` 14,080 B + SourceGen 工程 `Sabotage.dis65`，FileDataCrc32=848128508）；
- 项目页 `/tmp/sabotage_index.html`；pixjuan/hfeiges 研究笔记（gist e3e26a07…，经 GitHub API 取得）；
- GitHub API 对候选 golden 模拟器的存在性/许可/活跃度实测（2026-12-03）。
下文所有 "$xxxx" 地址均指清单中段落，可自行核对。

---

## 1. 代码规模与结构

### 1.1 实际代码量（对清单逐行统计）
- 清单可解析指令行 **≈3,408 条**（分区域求和），约 7.4 KB 指令字节；整个镜像 14,080 B 中其余 ≈6.6 KB 是数据/精灵表/残留垃圾。
- 全局标签 **207 个**（例程入口与变量/表名各半，另 21 个 `.eq` 硬件/屏幕定义）；`jsr` 目标仅 44 个（大量尾跳转/内联，结构非常"扁平"）。
- 对照 doubledragon_js：29,177 条编译指令 / 426 例程 ⇒ **Sabotage 指令量 ≈1/8.5，例程数 ≈1/5～1/6**。

### 1.2 地址分工（清单实测分区表）
| 区域 | 内容 | 指令数(约) |
|---|---|---|
| $1D00-$1DB4 | boot 桩：FillHoles($1D1F)、擦除自己($1D50)、$2000-$5FFF→$4000-$7FFF 重定位($1D5A)、CP 挂钩($1D78-$1DAF)、jmp EraseAndStart($1DB2) | 70 |
| $4000-$4260 | ColdInit/WarmInit、主循环 MainLoop($40B4)、难度/波次调度($40BF-$4127)、键盘 D/F/开火($416C-$419E)、摇杆选择与角度钳位($41A1-$41E5)、Delay41K($4207)、ReadPaddle($4212，注明"copied from monitor PREAD")、CheckButton($423F) | 254 |
| $4261-$42F3 | SelfDestruct($4266)、CP 周期校验($427A/$428B)、EraseAndStart($42BC)、游戏全局变量($42D5 起) | 75 |
| $42F4-$46D4 | 弹/机/伞实体结构数组、TryDropPara($441C)、DropPara($454D，含 RNG)、RedrawGun($4624) | 291 |
| $46D5-$4ABD | 炮塔 19 角度精灵表（7 位移变体，43 处 hi-res 可视化预览块大多在此） | 数据 |
| $4ABE-$4D49 | 伞兵下落/落地/绘制(UpdateParas/DrawPara*/CheckFallHit/ExplodePara) | 305 |
| $4D4A-$510D | **hi-res 行地址表 LineAddrHigh/Low($4D5E/$4E1E 各 192 项)**、abs7/mod7 查表($4EDE/$4FF6) | 数据 |
| $510E-$58F7 | 弹片系统(AddShrapnel/UpdateShrapnel/DrawShrapFrag/三类碰撞) + 弹片精灵表 | 638 |
| $58F8-$5CEB | 破坏判定 CheckSabotage($58F8)、行走伞兵绘制、分数 Increase/Reduce/DrawScore | 368 |
| $5CEC-$6199 | InitGame/FireShell/UpdateShells/TestParaShot 等弹道与命中 | 426 |
| $619A-$6D77 | TryCreateFlier/UpdateFliers/EraseDrawFlier、TestFlierShot、炸弹(TryDropBomb/UpdateBombs/DrawBomb/TestBombShot 含清单标注的 $6AE0 结构步长 bug)、ExplodeGun、**MakeSounds($6C5C，16 字节音型表 sound0-9 @ $6D78)** | 768 |
| $6D78-$71D2 | 标题/说明=**文本页**输出(InAZ_PrintInline 内联串、OutputChar、text_line_addrs)；$71D3 起 557B 残留垃圾 | 186 |
| RAM 变量 | $00-$7F 零页指针；$42D5-$4343/$42F5-$4624 等实体数组：弹 8×9B、机 4×10B、弹片 14×12 平行数组、炸弹 2×9 平行数组、地面高度 40 列（项目页 Under the Hood 一致） | — |

### 1.3 Apple II 硬件面（全程序仅 11 个 $C0xx 引用，逐个点名）
`KBD $C000`、`KBDSTRB $C010`（键盘读+清选通，MainLoop $416C）；`SPKR $C030`（MakeSounds 用 delay loop 控周期翻转，$6CB4-$6CC9，纯时序发音）；显示软开关 `$C050/$C051/$C052/$C054/$C057`（TEXT off/full off/page1/HIRES，一次性设置）；`BUTN0 $C061`（开火键）；`PADDL0 $C064,x` + `PTRIG $C070`（模拟摇杆定时放电读数，11 周期限额循环，决定摇杆→角度）。
- **hi-res 绘制**：仅 hi-res page1($2000)，**全 XOR 画/擦**（项目页明述）；每个形状备 **7 份位移变体**（边移动边换图形=螺旋桨转动动画）；像素级碰撞=取两块位图字节 AND 测试；行地址查 LineAddrHigh/Low 表，X=列(÷7)+位( mod7) 用 abs7/mod7 表。彩色是偶/奇字节伪彩色（colors_even/odd、ground_color_e=$2A 绿/odd=$55 紫，$5646）。
- **零 ROM 调用、零 DOS 调用、零磁盘 I/O**：全清单无任何 $F800+、$9D00+、$C08x 引用（实测枚举）。甚至不读 VBLANK($C02A)——帧节奏靠 Delay41K/ Delay168/声效 delay 的净耗时代码自然形成（"768 帧≈40 秒"，项目页）。
- 目标机型定 **Apple II/II+（NMOS 6502）**：与我们已过 klaus 测试的核同型号，不需要 65C02。

## 2. 拷贝保护与 boot

### 2.1 "屏幕洞"机制（清单 $1D1F 填、$428B 验）
- 开机在文本页 1 的 **8 个"屏幕洞"($0478 起，间隔 $80，每个 8 字节)** 写入由 `EOR #$65 / ADC #$92` 递推的 64 字节图形（$1D1F FillHoles；注释原文："verified later as part of the copy protection… altered by any I/O activity… prevents somebody halting the game on the title screen and saving a memory image"）。
- 主循环侧 `DoUpdates($427A)` 每帧 `inc cp_check_ctr`，**每 256 帧（8 位计数器回绕）用同样的 EOR/ADC 数学重算并逐字节比对**($428B-$42B8)；不匹配→ `jsr SelfDestruct`($4266)：把 $0000-$7FFF 全部写 0 后无限循环（内存自毁）。
- 配套硬措施（boot 桩 $1D78-$1DAF）：把 **BRK($03F0)、RESET($03F2)、NMI($03FB)、IRQ($03FE)、Applesoft & 向量($03F5)、Ctrl-Y($03F8) 六个入口全部指向 SelfDestruct**，并改写 MON_PWREDUP($03F4) 使 Ctrl-Reset 也无法回监视器；$1D50 先擦掉自身页首；主循环 $412A 还查 `set_to_one($4263)`（被 boot 置 1），被清 0 则跳过大部分更新。
- **复刻口径**：这套 CP 全部是"内存驻留自检"，**不读盘**。在干净模拟器里游戏自身永不写洞、不碰磁盘，洞图案永不变 ⇒ 校验永远通过、SelfDestruct 永不触发——**golden 对照时可原样保留（零成本），JS 语义重写时可整体删除**。唯一必须复现的是初始条件：boot 桩已置 `set_to_one=1`、洞已填；若 golden 直接预载 RAM 从 $4000 起跑，需预置 $4263=1、$42F0=$20 并先跑 FillHoles（或直接预填 64B 图案）。

### 2.2 boot 方式
- zip 里的 `Sabotage` 是**分析用内存拼接图**（我按字节实测验证）：offset 0x000→$1D00（$1D00-$1FFF，boot 槽），offset 0x300→$4000（$4000-$739F 游戏本体，$71D3 后是 557B 残留）。不是 DOS 文件头，也不是盘片镜像。
- $1D00-$1DB4 占据 Apple II 经典 **DOS 3.3 boot 槽**；$1D03/$1D4C 的 `.junk` 是原标准 boot 块被覆盖后的残留（含 "LDY#0/LDA $1D4C,Y/STA $101,Y/CPX#4/RTS" 式 DOS boot-2 尾码）⇒ 原盘是 DOS 3.3 格式盘的盘引导（非 BLOAD 手启）。
- **注意一个清单未闭环点**：$1D00 桩自己**完全不做磁盘读**（全程序无 $C08x），但它一进门就假设 $2000-$5FFF 已装着游戏并直接重定位——真正把游戏读进 $2000 的上游加载码（盘片 boot 链的前段）**不在这份分析物里**。对复刻无碍：无论用 Asimov 母盘（archive.org `a2_asimov_sabotage`，本网络不可达未能验包内容）让 golden 走真 boot 链，还是直接 RAM 预载 + 跳 $4000/ColdInit，**游戏运行时零磁盘依赖**是清单可证的硬事实。

## 3. 复刻路线对比

### 3.1 golden 模拟器生态（GitHub API 实测）
| 候选 | 结论 |
|---|---|
| **whscullin/apple2js** | ★519，MIT，TS/JS，活跃(2026-11)。II 与 //e，submodules 含 `cpu6502`（jsLife 生态 j65 周期精确 NMOS 核）+ 快核双 CPU；jest 测试体系。**首选 golden**。 |
| mikedaley/web-a2e ("ApplEm") | MIT，周期精确 //e/II+ (WASM 核 applem-core)，信号级复合视频，很新(2026 活跃)。可作第二 oracle。 |
| ct6502/apple2ts | ★112，MIT，TS，活跃。备选。 |
| nicholasbs/appletoo | ★59，**GPL-3.0**，停更 2017；其 NTSC artifact 解码思路可参考，**代码不可抄**（GPL 传染），独立进程当 oracle 不违规。 |
| MAME (mamedev/mame) | 整体 GPL（LICENSE 自述 "GNU General Public License"），apple2 驱动质量最高，CLI/headless 可做批处理 golden，但重、且逐帧锁步接口要自己缝。 |
| linapple / AppleWin / ivanizag/izapple2 | C/C++/Go，板测引用过 linapple 那套；当离线交叉验证可用。 |
| 用户提示的 `antoniovignaud/apple2.js`、`azais/coconut`、"Canary" | **GitHub API 404/未检索到**（前者与后者仓库不存在于该地址；Canary 未找到对应 Apple II 项目）。不采用。 |

关键设计点：golden 比对建议对齐 **CPU 状态 + $2000 帧缓冲原始字节 + 文本页 + $C030 翻转事件序列**，而不是解码后的彩色画面——artifact 伪彩色查表是我们自己渲染层的事，两台对照机都比原始字节即可完全绕开"彩色解码是否同模型"问题；文本洞区按普通 RAM 建模即可（见 §2.1）。

### 3.2 路线 (a)：照搬 doubledragon_js 管线（编译层+对拍）
复用点：NMOS 6502 核（klaus 已过）直接可用；对拍/抹零/输入带/LEDGER 工具链同构移植。
新写面：极简 Apple II+ 总线——48K RAM（含文本页洞、hi-res page1 双分频地址公式 $2000+(y&7)*$400+(y>>3)*$28+x）、显示软开关（只需状态位）、SPKR 事件流、KBD 选通语义、PADDL 定时放电模型（golden 里键盘玩时置"立即放电"即可确定性）。**无 PPU 逐点时序、无精灵/扫描线竞争、无中断（游戏不用 IRQ/NMI/VBLANK）、无 APU**——比 NES 板薄一个数量级。
golden 用 apple2js（MIT，node 可跑），输入带=键盘事件流。规模：编译层 3.4K 指令函数、代码区间≈7.4KB，golden 侧只需 RAM 预载+跳 $4000（或 Asimov 母盘走真 boot）。

### 3.3 路线 (b)：按清单直接语义级手写 JS
这份 2024 版清单**本身就是一份高质量"语义模式层"半成品**：207 个命名标签全部带用途注释、实体结构（8×9B 弹/4×10B 机/14×12 弹片…）、游戏模式时序（768 帧/波、(N+1)*4 枚炸弹）、甚至已知 bug（$6AE0 炸弹碰撞结构步长错）都写明了。手写 JS 约 5-7 千行可覆盖全部逻辑+精灵/查表数据（构建期从 14KB 镜像抽取，同 DD2 资产抽取口径）。
风险：帧节奏是"耗时代码自然形成"的（无 vsync 同步），纯手写要逐字节还原 delay 循环的周期消耗才能行为一致；像素 AND 碰撞、7 位移精灵、摇杆定时读数这类细节凭注释重写容易引入"看似对但 golden 不对"的偏差——所以 **(b) 也必须拿 (a) 的模拟器当 oracle**，否则验收退化成截图目测。

### 3.4 推荐与工作量
**推荐 (a) 为主干、(b) 作加速器**：先建"6502 核+薄总线+apple2js golden 对拍"，编译层跑通后，语义层直接以清单命名为蓝本改写——两边例程一一对应，省掉 DD2 里最贵的"反汇编→语义发现"环节（DD2 覆盖 99% 花了 47 批，主要烧在热区扫描与语义考古；这里语义已被 McFadden 考古完毕，DEBT 台账≈3.4K 指令而非 8K+ 例程欠账）。
粗估（对照 DD2 的 29K 指令编译层/426 例程/47 批）：
- 薄总线+golden 对拍骨架：1-2 批（无 PPU/APU，纯内存映射+SPKR/KBD/PADDL）。
- 编译层（3.4K 指令函数，静态流闭合比 DD2 简单：无 bankswitch、无自修改代码疑点——重定位发生在 boot 期、运行期无写代码段）：1-2 批。
- 语义模式层（≈70-90 例程/10 域：boot 桩并入装配脚本不入层；CP 域整体删除入档）：5-8 批。
- 输入带/长时 fuzz/抹零实验常态化：随骨架附带。
合计 **≈8-12 批**，约为 DD2 工程量的 1/5～1/4。

## 4. 许可/版权注意
1. **游戏本体 © 1981 Mark Allen / On-Line Systems（商业软件，法人作品 1981 发表 ⇒ 美区版权至少到 2076）**：zip 里的 14KB 二进制、Asimov 母盘均不可随仓库分发。执行 DD2 同款纪律：仓库不存任何镜像；数据表(精灵/查表/音型)仅**构建期从用户自备镜像抽取**转 JS 表，运行时零 ROM/零镜像（清单+重定位逻辑证明运行时不需要盘）。
2. **Andy McFadden 的清单元数据页明写 "Copyright 2024 by Andy McFadden"，未附开源许可** ⇒ 默认全版权保留。可用其"事实性结论"（地址、结构、机制——思想/事实不受版权保护），**不得把清单文本/注释大段转载进仓库**；`a2-sabotage.zip` 不入库，只作本地分析输入；自产 LEDGER 注释用自己的话重写。其 SourceGen 工程格式本身（6502bench 工具）是免费闭源 Windows 工具，不构成对我们的传染。
3. golden 模拟器许可：apple2js/web-a2e 均 **MIT**——可 import 进 workshop 当 oracle，连 fork 都安全；appletoo GPL-3.0 只许独立进程调用，禁抄代码；MAME GPL 同理只当 CLI oracle。交付页只含我们自己的 JS。
4. "Sabotage" 名称与标题美术：标题画面图形/文案（InAZ 内联串、SABOTAGE 标题图）属游戏版权物，语义层里同样走构建期抽取；对外发布名建议注明 fan recreation。

## 5. 结论与施工步骤

**结论：可行，且是比双截龙 II 低一档难度的理想下一站**——代码量 ≈1/8.5、硬件面 11 个软开关、零 ROM/DOS/磁盘运行时依赖、CP 在干净仿真下自生自灭、语义蓝本（2024 注释清单）现成。唯一外部依赖是选一个 MIT 许可的 Apple II 模拟器当 golden（apple2js 首选），且我们已有的 NMOS 核直接对口 II/II+ 机型。

施工步骤（每步一句）：
1. 拉取 apple2js（MIT）跑通 Sabotage RAM 预载（$1D00 桩+$4000 镜像，或 Asimov 母盘真 boot），录基线轨迹（CPU 状态/帧缓冲原始字节/SPKR 事件/文本页）。
2. 我方 6502 核上写最小 Apple II+ 总线（RAM+文本洞区+hi-res page1 地址公式+§1.3 的 11 个软开关+PADDL 定时模型），键盘输入带驱动，与 apple2js 逐帧对拍至 0 diff。
3. 把 $1D00 boot 桩（FillHoles/擦除/重定位/CP 挂钩）作为"装载脚本"在测试机与我方板各跑一遍进入 $4000 同一状态（golden 保留 CP 原码；语义层版删除 CP 域）。
4. `compile_prg` 同构工具生成编译层（≈3.4K 指令函数+代码区间抹零表），`machine_xcheck --compiled` 抹零对拍全绿。
5. 长输入带（键盘带+脚本带+种子 fuzz，覆盖直升→轰炸→破坏→自毁重开全状态机）跑 2 万帧级对拍，采入口回灌，覆盖推 99.9%。
6. 按清单命名域建语义模式层（boot 不入层；input/mainloop/gun/para/flier/bomb/shrapnel/score/sound/title ≈10 域 70-90 例程），每例程 PROVEN 一条对拍证据入 LEDGER。
7. 精灵/音型/文本/查表数据构建期从 14KB 镜像抽成 JS 表，交付页零镜像零 ROM；cyc 哨兵固化防漂移。
8. 渲染层做 artifact 伪彩色查表（偶/奇像素色），输出可玩页；golden 侧始终比原始字节，不比解码色。
9. 仓库卫生三查：无 .dsk/无二进制镜像、无 McFadden 清单原文转载、MIT 依赖仅出现在 workshop/devDependencies。

## 附：证据索引（速查）
- 硬件面 11 符号表：清单头部 `.eq` 区（KBD $C000 … PTRIG $C070）；全清单 $C08x/$Fxxx/$9Dxx 引用枚举为 0。
- 屏幕洞 CP：$1D1F 注释与填码、$428B 验码、$4266 SelfDestruct、$1D78-$1DAF 六向量挂钩+PWREDUP、$412A set_to_one 检查。
- 重定位/入口：$1D5A"Relocate $2000-5fff"、$1DB2→$42BC EraseAndStart→$4000 ColdInit；镜像映射经字节级验证（$4000↔offset0x300 全部 7839/7839 字节吻合）。
- 规模数字：分区指令统计（§1.2 表）；207 全局标签、44 jsr 目标；对照 DD2 的 29,177 函数/426 例程（workshop/README.md、HANDOFF.md §1）。
- $6AE0 炸弹碰撞 bug、7 位移精灵、XOR 绘制、8 弹/4 机/2 弹/8 伞/14 弹片结构：项目页 "Under the Hood"。
- golden 候选星数/许可/活跃度：2026-12-03 GitHub API 输出（§3.1 表）；apple2js 含 cpu6502(j65) submodule 与 jest 测试，LICENSE=MIT。
