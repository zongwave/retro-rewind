# DD2 侧人物图形资源清单（塞尔达皮肤调研 · 取证部分）

> 本文只登记**被证实**的内容；每条给出证据（文件+偏移/行号，或可复算命令）。
> 分级标记：〔实测〕=本批字节级/运行时实测；〔入库〕=仓库既有已证结论（引路径）；〔公开资料〕=未对字节验证。
> 复算器：本目录 `dump_dd2_sprite.js`（只读；输出样本在本目录 `dumps/`、`png/`）。

## 0. ROM 与 CHR 静态体检〔实测〕

- 数据镜像：`gen/dd2.romdata.gen.js:4` meta `mapper:4, prg16:8, chr8k:16, mirroring:horizontal, md5 b83eaf48d6047101ad604c830ba44e3a`；
  重建全 ROM（含 codeconst 回填代码字节）由 `workshop/tools/rom_image.js buildRom()` 自校验同一 md5。
- CHR 区 = 文件偏移 `0x20010..0x3FFFF`，16 页 × 8192B（页 p 起始 `0x20010+p*0x2000`）。逐页体检（`node dump_dd2_sprite.js --stats`，全表在 `dumps/` 内可复算）：
  - 无整页重复（16 页 md5 两两不同）；每页 8×8 图块 512 枚中全空/全 `$ff` 的 0~163 枚；
  - 页 7/8/10/13/15 几乎无空格（15~27 枚），页 11/14 空格多（163/145 枚，偏背景/稀疏块）。

## 1. ★ CHR 切换结构：精灵图形区“玩家半常驻 + 敌人半切换”〔实测，验证用户要点 2〕

DD2 用 MMC3（mapper4）的 CHR 1KB 窗口。运行时实测三帧的 8×1K 槽位快照（`dump_dd2_sprite.js` 输出）：

| 帧 | mmc3.chr(1K 页号) | 精灵表 $1000-$1FFF（槽4..7） | 含义 |
|---|---|---|---|
| tape_play_l4 f16038（战斗） | `[12,13,14,15, 64,65,66,67]` | `64,65 / 66,67` | 玩家半=页8 前 2K；敌人半=页8 +2K 起 |
| tape_play1 f4000（剧情） | `[0,1,2,3, 64,65,78,79]` | `64,65 / 78,79` | 玩家半同上；敌人半=页9 +6K 起 |
| tape_2p f6000（双人） | `[0,1,2,3, 64,65,78,79]` | `64,65 / 78,79` | 同上 |

结构与用户要点 2 所述一致，且可写成 tile 号口径：**OAM tile `$00-$7F` → PPU `$1000-$17FF` = MMC3 R0（常驻半，实测恒为 1K 页 64/65）；tile `$80-$FF` → `$1800-$1FFF` = MMC3 R1（按场景/对象切换）**。
即：OAM 图块号本身就编码了“常驻（玩家侧）/切换（敌人·特殊对象侧）”两半。

- 提交机制（入库）：影子 `$0498/$0499` 经命令号 `#$80/#$81` 写 `$8000/$8001` 提交 R0/R1——`idiom/banking.js:183` `mmc3_r6_latch2_gated_fefd`（$FEFD 序，全 PRG 13 个 JSR 站点）；背景四影子 `$049C-$049F` 经 `#$82..#$85` 批量提交——`idiom/banking.js:170` `mmc3_r6_latch4_fec4`。
- 写站点（本批静态扫描，码字还原图上找 `8D 98/99 04`，全在 codeconst 标记的代码区）〔实测〕：
  - `STA $0498`（R0 常驻半）仅 4 站：文件偏移 `0x1904d`(bank6 +0x103d)、`0x1909b`(b6 +0x108b)、`0x1cd70`(b7 +0x0d60)、`0x1ef34`(b7 +0x2f24)。
  - `STA $0499`（R1 切换半）11 站：`0x08bb9`(b2 +0x0ba9)、`0x08c33`(b2 +0x0c23)、`0x18db9`(b6 +0x0da9)、`0x19052`(b6 +0x1042)、`0x190a0`(b6 +0x1090)、`0x190e8`(b6 +0x10d8，DATA 字节)、`0x19196`(b6 +0x1186)、`0x19242`(b6 +0x1232)、`0x192b7`(b6 +0x12a7)、`0x1cd6c`(b7 +0x0d5c)、`0x1ef39`(b7 +0x2f29)（10 码站）。
  - 对照：boss 装载命令执行现场 `$0499 44→5A`（入库，`workshop/evidence/p5b113_boss_gate_ledger.md` §2）＝“敌人半随对象切换”的运行时证人；本批三帧读到 `R1=0x42/0x44/0x4E` 三值，同为该口径。
- **推论（替换设计硬约束）**：不能把 CHR 区当静态图集整块替换。任何皮肤素材必须按“常驻半 2KB（=128 枚 8×8）/ 切换半 2KB”两笔预算规划，且每个场景的切换半必须与敌人/对象组一同预算。

## 2. 精灵输出管线（硬件层）〔入库+实测〕

- OAM 影子 `$0200`，4B/枚（Y, tile, attr, X），64 枚；帧尾 `$2003←$00, $4014←$02` 触发 DMA——`idiom/ppu.js:111/120`（`oam_shadow_merge`/`oam_dma_trigger_fe62`，entryPhys `$FE62`）。
- 隐藏＝把 Y 写 `$F0`：`idiom/sprites.js:9` `hide_all_sprites`（`$D83E`）；计数版 `idiom/sprites.js` `oam_hide_partial_d828`。
- 记录流→OAM：`idiom/sprites.js:25` `stage_sprite_records`（`$EA4D`）——`($2D),y→$0201,x`、`($2B),y EOR $1B→$0202,x`（attr 有 EOR `$1B` 修正），视口外（C=0）回退重试，`$1C` 计数。
- 槽记录区轮转：`idiom/sprites.js:47` `mirror_sort_oam_y`（`$D0B7`）——活跃槽扫描 `x=0..6`（7 槽，`$3C,x` 负=占用）；OAM 页每 64B=16 枚记录为一槽位带，32 轮×4 对交换把页轮转 2 槽。**⇒ 同一枚角色的 OAM 条目序号/顺序逐帧漂移，任何按 OAM 顺序归属的判据必须改按排序多重集**（本批量具踩坑后已按此修，见 `dump_dd2_sprite.js --anim`）。
- 帧模式（三帧实测一致）：`spriteSize=8×8`（`$2001` bit5=0）、精灵 pattern 表在 `$1000` 侧（bit3=1）——`boards/dd2/video.js:109 updateCtrl1`。DD2 人物不是用 8×16 硬件对象，而是 8×8 对象堆叠〔实测〕。

### 2.1 装载节拍与帧内时序〔实测 P-Z2，本批新增；直接决定"快照该取在哪"〕

复算：`node billy_attr.js --mode=order --tape=../../workshop/tapes/tape_play1.json --lo=3990 --hi=3999`（日志 `dumps/pipeline_order_play1_3990-3999.txt`）

| 观测 | 读数 | 后果 |
|---|---|---|
| 装载节拍 | **每两帧一批＝30Hz**；同批内容被连续两个装载周期各 DMA 一次 | 相位单位＝**装载帧**，PNG 拼版一格＝一个装载帧 |
| 装载帧帧内次序 | `DMA($FE62 用上一批内容) → hide($D83E 全页 Y←$F0) → stage($EA4D)+delta($EA7B) 写新一批 → 帧末` | **快照必须取帧末**；取 hide 之前＝上一批内容（本批第一版因此 704/704 全错配） |
| 非装载帧帧内次序 | `DMA → mirror_sort($D0B7 轮转条目号) → 帧末`，无 stage/delta | 条目号在两个装载帧之间还会被轮转 ⇒ 序号更不可信 |

### 2.2 归属口径 C-ATTR〔实测 P-Z2〕：写入现场逐枚盖章

`idiom/entities.js:33 object_delta_from_record`（entryPhys `$EA7B`）是每枚记录必经的视口换算；**其入口处零页 `$1A`＝本枚所属实体槽号**、游标 `$04A7>>2`＝本枚 OAM 条目号 ⇒ **逐枚当场盖章**，与 OAM 顺序无关，因此对 §2 那条 `mirror_sort` 轮转免疫。
配套自检（`--mode=check`，play1 f3980-4030 与 l4 f7600-8000 均为 0 违例）：入口游标条目==该调用实改条目 704/704、6203/6203；`$1A` 越界 0；同帧同枚多槽冲突 0；帧末可见但未盖章 0。
**勘正（登记，不改别人文件）**：`idiom/entities.js` 该函数头注写「输入: X=对象槽」**不实**——入口处 `X`＝影子字节游标 `$04A7`，槽号在 `$1A`。
读数与反证（9 种错归变异＋因果消隐）见 `notes-pZ2.md` §3-§4。

## 3. 实体槽（工作 RAM 口径）〔入库〕

`workshop/tools/shot_knockdown.js:29-31`（与 bot_play/machine_xcheck 同一套）：占用 `$3C,x` bit7；屏号 `$80,x`；像元 X `$77,x`；Y `$89,x`；**动画路由索引 `$43,x`**；24 位纵深 `$9B:$92:$89`。槽数 7，槽 0＝1P 玩家，1..6 敌人（该文件头注）。

本批运行时观察：
- 1P 带 f4000（剧情）：槽 0/2/3 占用（2/3＝剧情 NPC）；
- 2P 带 `tape_2p` f6000：槽 0（`$43=0x9B`）与槽 1（`$43=0x95`）同时占用 ⇒ **P2≈槽 1（观察，未做输入侧确证）**；
- `$43,x` 不是“玩家/敌人”类型标签：1P 在 l4 f16038 为 `0x81`，l4 f4000 剧情 NPC 也是 `0x81`〔实测〕——它是动画路由索引，值域跨角色复用。

## 4. 人物精灵构成：分部件 + 调色板分槽 + 重叠枚〔实测〕

### 4.1 玩家 Billy（槽 0），`tape_play_l4` f16038，踢击相位
11 枚 8×8（`docs/SCREENSHOTS.md` §4 同帧独立记账「玩家 11 项」，本批独立复现）：

| 行(Y) | 枚 (tile/attr) | 说明 |
|---|---|---|
| 113 | 0x01,0x00（attr 0x40 H, pal0） | 头 |
| 121 | 0x11,0x10（pal0 H） | 上身 |
| 129 | 0x21,0x20（0x41 pal1 H）+ **0x15（0x40 pal0）** | 腰 + 前景重叠枚（拳/发色部件） |
| 137 | 0x51,0x50（pal1 H） | 腿 |
| 145 | 0x41,0x40（pal0 H） | 脚 |

- 全部图块 `<$80` → **常驻半 R0**（CHR 文件偏移 `0x30010..0x30520`，页 8 前 2K）。
- 调色板只用 sprite pal0/pal1（`attr&3`），实测 `$3F10-1F=0f 0f 16 36 | 0f 0f 12 22 | 0f 06 16 26 | 0f 0f 1a 37`。
- 渲染初筛图：`png/l4_f16038_slot0_player_11obj.png`（18×41px@1×，与 `js/hero_atlas.js:4` `HERO_ATLAS_META` `fw≈17 fh≈40` 一致）。
- **用户要点 5 证实**：部件分行、行内分枚，各枚自带 attr 调色板槽；且存在**同格重叠枚**（0x15 压 0x21 上）→ 超 3 色由叠枚实现，不是单大图。

### 4.2 敌人（槽 2，被踢腾空相位）
7 枚：0xd3,0xd2（Y119，pal0）/ 0xe3,0xe2（Y127，pal3）/ 0xc0（Y134，pal3）/ 0xf3,0xf2（Y126，pal3）。
全部 `≥$80` → **切换半 R1**（此帧 `0x30c10..0x30f40`，页 8 +2K 起）。渲染：`png/l4_f16038_slot2_enemy_7obj.png`。
⇒ 玩家与敌人共用同一套 7 槽、同一管线，差别只在图块号段（R0/R1）与调色板。

### 4.3 剧情 NPC（standing 构图），`tape_play1` f4000
每人 10 枚＝2 列×5 行（`0x8x` 头/`0x9x`,`0xa x` 躯干/`0xe x`,`0xf x` 腿），行级调色板 pal0/2/2/3/1；全部 R1 半图块。玩家本人同帧为 8 枚横躺（`0x04..0x72`，2 行）＝倒地/剧情态。日志 `dumps/tape_play1_f4000.txt`，初筛图 `png/play1_f4000_cluster.png`。
站立人物组合＝“左右半枚成对（tile 2n/2n+1）+ 换枚换行组合出动作”，朝向由整组 `attr` bit6（H）翻转（实测 NPC 朝左组全部 H）。

### 4.4 双人 `tape_2p` f6000
36 枚可见、4 个调色板槽全在用；簇内出现 `0xc0-0xd8` 系列（R1 半的另一对象组，未归属——见开放问题）。日志 `dumps/tape_2p_f6000.txt`。
**P2 与 P1 的图块/调色板关系（O-4）已闭合于 P-Z2**〔实测，`tape_2p` f2000-10900〕：槽 1 的 62 枚 tile **⊆** 槽 0 的 70 枚（同图块集成立）；但**“调色板槽整体移位”被否证**（同帧同 tile 配对 11117 次 Δ 只有 0＝70.5%/3＝29.5%；槽 1 全程只用 pal0）。⇒ 实为"逐 tile 调色板槽表随玩家不同"；槽 0/1＝1P/2P 的身份对应仍未证。详见 `notes-pZ2.md` §7。

## 5. 动画帧数据〔入库+实测〕

- 玩家动作帧（真机抠图管线，`PIXEL_STATUS.md`「已做的真实工件」）：`js/hero_atlas.js:4` `HERO_ATLAS_META` 12 帧＝idle×4/walk×4/punch×2/kick×2，foot 锚点 56；`js/enemy_atlas.js` 敌 8 帧（全标 idle）。★级别标注：这是**本仓库复刻线自己的图集切分**〔入库〕，**不是原版 ROM 的帧表实测**；皮肤侧把它当"目标帧集规格"用（`README.md` §七.2）。
- **逐帧完整重建（P-Z2 已入库）**：三窗（l4 带 f7600-8000／f8500-8700／f15090-15193）逐装载帧的槽 0 枚清单＝`dumps/l4_W*_seq.txt`（tile／attr→pal／翻转／Y,X／CHR 半区／文件偏移），相位分段与预算＝`dumps/l4_phase_slot0.txt`，逐帧初筛图＝`png/l4_W*.png`。
- walk 相位序列（jsnes 真机 clean-window）：`_research/walk_phase_clean.json`——10 个相位签名、36 帧采样（旧管线口径，槽 33..63）。
- 本批 anim 通道（`--anim` 排序签名）：剧情带槽 2 在 f5000..7500 观测到 236 次签名变化，pose 切换点如 f5302（10→13 枚）、f5312、f5316（新增 0x05,0x06 行）——说明**同一 `$43` 值下枚组合仍随相位增长**（前倾/出拳逐帧加枚）。日志 `dumps/tape_play1_slot2_anim_5000-7500.txt`。
- 帧序数据本体（哪枚组合=第几帧、计时器在哪张表）**未定位到表级**；P-Z2 补一条**反向读数**〔实测〕：槽 0 的枚集合**不是 `$43` 的单值函数**——37 个 `$43` 观测值中仅 10 个对应唯一 tile 多重集；`($43,朝向)` 58 组中唯一 18；`($43,$6C)` 109 组中唯一 43；`($43,朝向,bbox)` 142 组中唯一 135（复算 `notes-pZ2.md` §9）：`$43,x→动画资源` 的解码表在 bank2/6 数据区，属取证线在飞域（R-MOVE 参数表 `$030F/$0316` 族是运动参数不是图形帧表，`workshop/tools/animtag0316_static.js:18-20`）。→ 开放问题 O-2。

## 6. “每一关 boss”档位：当前不可清单化〔入库+实测〕

- 入库：`workshop/evidence/p5b113_boss_gate_ledger.md`——一级脚本表（logical `$992d`，ph$1992d 唯一命中）覆盖 15 关；boss 装载命令 `cmd_boss_init_91f2`（op `$14`）**全 15 关只出现 1 次**（stage idx 5）；注入实跑到装载现场但 `$042A` 从不装载、`$F9` 不离开复位、场上仅两具无血无像元占位槽。
- 本批独立复核：`tape_play_l12` 前 40000 帧扫 `$042A≠0`，仅 `[0..3] [133..172]`（开机/标题段），无任何关卡 boss 窗口——`dumps/tape_play_l12_bossfind40k.txt`。
- ⇒ 「每关小敌/每关 boss」的**槽级清单**在现有带子上做不出来（无 boss 可看）；小敌清单只能按带逐帧枚举（下节方法可复用）。关卡数与到达方法：12 可玩关（`$0422=0..11`；12=弧终点哨兵）——`workshop/evidence/l9plus_findings.md` §1。

## 7. 方法可复现性

```bash
cd implementations/js/games/doubledragon_js/_research/zelda-skin
node dump_dd2_sprite.js --stats
node dump_dd2_sprite.js --tape=../../workshop/tapes/tape_play_l4.json --frames=16038
node dump_dd2_sprite.js --tape=../../workshop/tapes/tape_play_l12.json --bossfind=40000
node dump_dd2_sprite.js --tape=../../workshop/tapes/tape_play1.json --anim=2 --lo=5000 --hi=7500
```
重放速度 ~115 帧/s（单核）；输出 PNG 为 4× 近邻放大、透明处画 `$0F` 底色，仅作人眼初筛。

**P-Z2 的复算命令**（逐帧重建／自检／反证牙／因果消隐／相位预算／O-4）集中在 **`notes-pZ2.md` §10**，脚本＝`billy_attr.js`（`order/attrtrace/check/ablate/seq/tl/teeth`）、`phase_report.js`、`o4_2p.js`、`probe_oam_writers.js`、`billy_survey.js`。全部只读，零仓库写入。
