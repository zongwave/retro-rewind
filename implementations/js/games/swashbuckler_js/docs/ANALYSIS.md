# Swashbuckler (Apple II, 19xx) ROM 镜像分析与 JS 复刻可行性评估

- 分析对象：`/tmp/swash/Swashbuckler (19xx)(-)[po].po`，143360 B = 35 轨 × 16 扇 × 256（PO 序）
- 来源页：https://www.planetemu.net/en/rom/apple-ii-games/swashbuckler-19xx-po （zip 43621B，TOSEC 风格命名，年份/厂商字段为空；页面本身**无截图**，schema.org 条目只有名字）
- 分析方式：全盘扫描 + Applesoft 令牌流脱敏还原 + 逐扇熵/形态分类（只读，未修改仓库；工作产物在 `/tmp/swash/`）
- 附件：`/tmp/swash/sector_map.txt`（逐扇分类图）、`/tmp/swash/strings.txt`（全盘大写串）

---

## 1. 镜像里能读出什么

### 1.1 关键结论：数据扇内容是**明文**，坏的是引导/目录（见 §2）

全盘不存在任何 XOR/置换加密的痕迹：Applesoft 令牌流、DOS 3.3 字符串表、图形页游程都是原样字节。
唯一"高熵"的一扇是 **PO 偏移 0x4200 = T04/S02，香农熵 7.99 bit/字节**（近随机，见 §2 判读）。
其余"密文感"区域其实是 **HGR 高清图形页**（大量 0x00/0x7F/0xFF 游程，熵 2.5–3.5）。

### 1.2 逐扇形态图（PO 轨×扇，图例见文件头）

```
     0123456789abcdef
T00  DDDD..DDDDDHDDDD   ← DOS 3.3 主引导/错误串残片；T00/S11 熵7.06；T00/S0B 见下
T01  DDDDDDDTTDDDDDDD
T02  TEEEEEEEEEEEGDDE
T03  DEEDDDDDDDDDDDDE   ← 0x33d8 起：分数条 ASCII
T04  DDHDDDDDDDDDDDDD   ← ★T04/S02 = 全盘唯一近随机扇(7.99)
T05  GGGGGGGGGGDGGGGG   ┐
T06  GGGGGGGGGGGGGGGD   │ 图形页块（HGR 形态）
T09  GGGGGGGGEGEGGGGE   │
T10  GGGEGGEGGGEGGGGG   │
T11  GGGGGEGGGGGGGGGG   │
T13  GGGGGGGGGGGGGGGG   │ ← 与 T25 逐字节相同（见 §2）
T15  GGGGGGGGGGGGGGGG   │
T17  GEEEEEEEEEEEEEEG   ← S01..S0E 全 0；S0F = 破损的 VTOC（§2）
T18  EDEDETTTDEDTDGEE   ← ★T18/S05..S07 = HELLO/说明书程序明文
T19  GGGGGGGGGGGGGGGG   ┐
 ...（T19–T34 几乎全 G）│ 16 轨图形/关卡数据，明文
T34  GDDGEGGGGGGEGGGD   ┘
```

分类统计：G(图形类) 368 扇 / D(代码·数据) 124 / 空 59 / 文本 7 / 高熵 2。
**没有"加密区"**；未识别文本仅 7 个文本扇，说明文本资产极少（游戏自身字符串几乎只有说明书 + 分数条 + 片头），主体是 1 段引导 + 3 个二进制/图形块。

### 1.3 还原出的加载器（Applesoft，T18/S05 起，PO 0x120fe–0x129xx）

令牌名已按标准 Applesoft 表校正后人工归位（机器脱敏会把相邻令牌错位，故下面是整理版）：

```basic
 100 : TEXT : HOME
 105 : PRINT "SWASHBUCKLER INSTRUCTIONS - COMPLIMENTS OF THE SMASHING SLEDGEHAMMER!!!"
 110..160 : 字符画：剑/十字形，四个方向标注 J  L  /  I /  M，另有一幅 "A   S   D"
 200 : PRINT "HELLO, THIS IS SWASHBUCKLER. A FAST MOVING GAME WHERE YOU TRY TO KILL
            PIRATES, SAMARIS, DOGS, SNAKES, SPIDERS, ETC... . YOU WILL NEED SOME
            INSTRUCTIONS ON HOW TO MOVE SO WHEN YOU ARE READY TO SEE INSTRUCTIONS PRESS 'I'."
 210 : PRINT "IF YOU DON'T WANT INSTRUCTIONS, THEN PRESS 'N'."
 220 : GET I$ : IF I$="I" THEN GOTO 100        : REM 看说明
 230 : IF I$="N" THEN GOTO 1000                : REM 直接开
  50 : TEXT : HOME
1000 : PRINT "THE INSTRUCTIONS ARE LISTED BELOW." ::
1010 : PRINT "TO MOVE RIGHT YOU PUSH 'D'." ::
1020 : PRINT "TO CHANGE THE DIRECTION THAT YOU ARE LOOKING TOWARDS, PUSH 'S'." ::
1030 : PRINT "TO MOVE LEFT YOU PUSH 'A'." ::
1040 : PRINT "TO STAB SOMETHING OF YOUR HEIGHT, PUSH 'L'." ::
1050 : PRINT "TO STAB SOMETHING BELOW YOUR HEIGHT, PUSH 'M'." : ON ... GOTO ...
1060 : PRINT "TYPE A KEY WHEN YOU ARE READY."; : GET R$ : RUN
     : ON ... GOTO 6 : PRINT "BE READY FOR THE UNEXPECTED!"
     : END : POKE 10,0 : HIMEM : LOMEM ...
     : ON ... GOTO 19 : PRINT "     "
     : ON ... GOTO 19 : PRINT I
     : FOR I = ...                          : REM 进度点动画
     : PRINT "............"
     : PRINT ".BLOAD FIRSTFILE"             : REM 实际执行 BLOAD（脱敏把 BLOAD 折成了 PRINT 形态）
     : GOSUB 899                            : REM 899 号子程序 = POKE 1093,0 : CALL -4096（跳 $0445）
```

第二段（T18/S07–S08，PO 0x129ff–0x12dxx）是同一套说明的副本 + `BLOAD SWASHBUCKLER` + 同一个 899 子程序；
第三、四段（PO 0x12b17、0x12bcc）是**同一程序的第 3/4 份切片**（扇 12af0/12b7a/12d41 三处 `BLOAD SWASHBUCKLER`）。

**加载器在做什么（一句话）**：明文 Applesoft 引导 → 打字机式说明（含 I/J/L/M 剑向图与 A S D 移动图）→
`BLOAD FIRSTFILE`（跳 $0445）→ 二段 `BLOAD SWASHBUCKLER`（真正的游戏主体）→ 同一跳板再跳。
说明程序本身**无校验、无自解密**——保护不在 BASIC 层，在引导/磁道层（§2）。

### 1.4 片头/正文文本资产（多为 HGR 页内像素文字，存在列交叠错位）

| PO 偏移 | 轨扇 | 内容 |
|---|---|---|
| 0x033d8 | T03/S03 | `YOUR SCORE = ` / `HIGH SCORE TO DATE = `（双分数 HUD） |
| 0x03600 | T03/S06 | `THE YEAR IS 1683, THE PLACE IS THE [SPANISH MAIN]` / `ANYTHING THAT MOVES IS YOUR ENEMY` |
| 0x0357a | T03/S05 | `...SPANISH MAIN. YOU ARE ON BOARD THE FLAG[SHIP]...` / `...AND MEANS YOU SERIOUS HARM.` |
| 0x0347a | T03/S04 | `[..]SHIP OF THE PIRATE CAPTAIN. YOU HAVE ...` |
| 0x0377f | T03/S07 | `WELCOME ABOARD MATEY.... JUST ONE FRIEND ... YOUR SWORD.` |
| 0x03700 | T03/S07 | `...SO EN GARDE'... AND GOOD LUCK ...` |
| 0x1210c | T18/S05 | 破解者署名 `COMPLIMENTS OF THE SMASHING SLEDGEHAMMER!!!` |
| 0x01884 | T01/S08 | DOS 3.3 命令令牌表（INIT…BSAVE/BLOAD/B RUN） |
| 0x01773 | T01/S07 | DOS 3.3 错误串表（LANGUAGE NOT AVAILABLE…NO BUFFERS） |

### 1.5 可确证的玩法要素

- 键位（文本明证）：`D` 右移、`A` 左移、`S` 改变面朝方向、`L` 刺**同高**目标、`M` 刺**低于自身**目标（下蹲/低刺）。
- 字符画暗示还有 **`I` = 刺上方目标**（图中 I 在上、J 左、L 右、M 下），但说明正文只列了 L/M 两档 ⇒ 攻击至少 3 档高度（上/平/下），与"同高/低于你"的措辞一致。
- 敌兵种类：`PIRATES, SAMARIS, DOGS, SNAKES, SPIDERS, ETC...`（"SAMARIS"疑为 *SARACENS/corsairs* 的拼错/俚写，报告按原文保留）。
- 关卡目标：无目标说明，只有"快打"（A FAST MOVING GAME）+ `BE READY FOR THE UNEXPECTED!` ⇒ 有突发/陷阱事件。
- 计分：即时分 + 历史最高分（HIGH SCORE TO DATE）双轨。
- 舞台：1683 年西班牙海域 / 海盗船长旗舰（横版甲板场景），台词式片头。
- ⇒ 类型判定：**横版高清(HGR)剑斗过关动作游戏**，一屏一屏推进，靠四向 + 三档高度刺击清敌。

---

## 2. 保护类型判定 & 能否被 AppleWin/MAME 直接挂载

### 2.1 硬证据

1. 全盘 `D5 AA 96`（地址场同步）出现 **0** 次；`DE AA EB`（数据场）也 **0** 次 ⇒ 这不是 nibble 镜像，**且已无任何磁道级信息**。
2. DOS 3.3 卷标志 `D7 AB A5 EB` / 逆序 `EB A5 AB D7`：PO 序与 DO→PO 序全盘扫描均 **0** 次 ⇒ 全盘没有 VTOC 的"身份证"。
3. ProDOS 超级块（`00 00 70 <len>`）无有效候选；`FF 04 08 00`（Applesoft 程序头）全盘 **0** 次。
4. PO 偏移 0x11f00（= T17/S15 与 T18/S00 交界，DO 序 T17/S03 = VTOC 槽位）**确实有 DOS 3.3 目录碎片**：
   `FF 11 | 0E 11 0F | 00×6 | [82] "HELLO"…$A0填充 | [06 00] [84] "SWASHBUCKLER"… | [02 00 FF 0B] "RE "`
   文件名是**纯 bit7=0 的大写 ASCII + $A0 填充**（磁盘上 VTOC 目录项本应 bit7=$80）⇒ 该扇被 nibble→sector 解码**截头/丢位**：
   - 目录项基址相对标准 VTOC 左移 **11 字节**（前 11 字节 = `01 06 00 02 02 FF 10 0F 00 EB A5`，其末 4 字节正是卷标志 D7 AB A5 EB 的"另一半"，丢失 ⇒ 解释了全盘找不到卷标志）；
   - 条目类型字节高位半字节被丢（HELLO 项 `0x12`、SWASHBUCKLER 项 `0x84`，真值应为 `$82/$8A` 一类）；
   - 全盘按 DOS 3.3 目录项模板扫描 560 扇，**再找不到第二个"干净目录扇"** ⇒ T13/T25 之外没有目录可用。
5. `T13` 与 `T25` **逐字节相同**（md5 `cb822a03…`）；T24/T30/T32 与 T16/T26/T28 形态高度相似 ⇒ 存在**整轨复制/解码错位**。
6. `T17/S01..S0E`（3.5KB）全 0x00，落在引导/VTOC 应该在的位置附近 ⇒ 引导链是**空洞**而不是"加密的乱码"。
7. 唯一近随机扇 `T04/S02`（0x4200，256B）：既不像代码也不像图形，符合**保护用的特殊磁道数据/校验表残留**，但也可能只是一次解码失败的废扇。

### 2.2 判读（可信结论）

- **保护类型**：**半破的 DOS 3.3 盘 nibble→PO 转储**。即：原版带有自定义引导/非标地址场（常规 RWTS 读不出全部扇，属经典 Apple II 拷贝保护），有人做了 sector dump 并把游戏数据按标准 6-and-2 解码出来了（所以数据扇是明文），但 **boot 轨 + VTOC + 部分特殊扇解码失败并被错位/清零**。
  盘上**没有字节级加密**（不是 XOR、不是自解密），因此它不是"加密盘"而是"**残缺盘**"。
- **AppleWin / MAME / linapple 能否直接挂载**：**不能**。
  - 无 `D5 AA 96` ⇒ MAME 的 `disc`/`.wob` 路径根本没有可寻址扇区；
  - `.po` 挂进 AppleWin 后 `PR#6`/`BRUN` 必然失败：无合法 boot 轨（T17 大片为 0）、无合法 VTOC（卷标志缺失、目录错位 11 字节、类型字节半字节丢失）；
  - 任何"能挂载"的表象只会得到 `DISK VOLUME NOT FORMATTED` 之类。
- **对复刻的真实含义（很重要）**：逐位复刻路线被**这个镜像文件**堵死，但**没有被"保护"堵死**——因为游戏载荷本身是可读的。
  要拿到完整盘，需要的是**重新找到原始 nibble 镜像（.nib/.wob/.dsk）**，而不是"破译密码"；
  或者绕开目录：按扇手工重建 `FIRSTFILE` / `SWASHBUCKLER` 两个 BLOAD 块（数据在盘上，但**装载地址与长度字段恰好在损坏的目录项里**，需靠静态分析 6502 入口点 + 图形页布局反推）。

---

## 3. 溯源（本网络环境下未能完成，附已尝试清单）

**结论：本沙箱无法完成溯源，需要换机器/换出口再做。** 实测（2026-12-03，同一台 .30）：

| 目标 | 结果 |
|---|---|
| `archive.org` / `www.archive.org` / `web.archive.org` | TCP 连接超时（80/443 均不通） |
| `intelligentcomputerscienceclub.com`（IFCC 全量 Apple II 目录，含保护/破解信息） | 不通 |
| `8bitlogiches.com` | 不通 |
| `duckduckgo.com` / `html.duckduckgo.com` / `lite.duckduckgo.com` | 不通 |
| `google.com`、`r.jina.ai`、`api.allorigins.win`(522)、`corsproxy.io`(403 需 key) | 不通/不可用 |
| `www.apple2.org` | 可通，但 `/wiki/doku.php` 直接 301 到首页（该站无 wiki 路径），拿不到目录页 |
| `www.planetemu.net`（源页） | 可通；**该 ROM 页无截图、无厂商/年份**，只有一个 schema.org 名字 |
| `betaarchive.com` | 403 |
| `github.com` / `api.github.com` | 可通；`search/repositories?q=swashbuckler`（81 个命中）**无任何 Apple II 相关条目**；code search 需鉴权 |
| Bing 检索（8 组查询词：`"swashbuckler" apple ii`、`site:apple2.org`、`"1683" "spanish main"`、`"smashing sledgehammer"` 等） | 出口被切成中文词典结果集，**零有效命中**（CN 边缘节点把技术查询降级为词典卡） |

**2026-12-16 复核（同一环境，03:20 UTC 实测）：整体封锁未见变化，且 apple2.org 线索定性收口为死路。**

| 目标（2026-12-16 再探） | 结果 |
|---|---|
| `archive.org` 直连 + `/advancedsearch.php?q=swashbuckler&output=json` | 均 `000`（80/443 TCP 超时，与 12-03 一致） |
| `intelligentcomputerscienceclub.com` 首页 + `database/search.php?q=swash` | 均 `000` |
| `html.duckduckgo.com` 直查 + `r.jina.ai` 代理 | 均 `000` |
| `www.apple2.org` | `200` 可达，但**定性收口**：站内一切路径（`/software.html`、`/games.html`、`/downloads.html`、`/software/`）一律 302→首页；首页自述 "over 500 images of Apple ][ Hardware"，**纯硬件图站、无任何软件/游戏目录/搜索** ⇒ 下表待办 #3 的 apple2.org 线索确认死路，剔除 |

给下一次（有外网的会话）的**精确待办**：
1. IFCC：`https://www.intelligentcomputerscienceclub.com/database/search.php?q=swash`（他们逐盘标注"是否带保护/是否破解"）；
2. archive.org 全文搜 `"Swashbuckler" apple`（限定 collections: `softwarelibrary_apple.apple2`、`apple2ripping`、`classic-apple-games`、`tosec_set_apple_2`）；
3. `apple2.net` / `8bitlogiches` 站内搜 `Swashbuckler`（~~apple2.org 论坛~~——2026-12-16 已定性为纯硬件图站、无软件目录，从待办剔除）；
4. 关键词组：`Swashbuckler 1683 Spanish Main apple`、`"SAMARIS" apple ii game`（这词很罕见，是最有判别力的指纹）、`"SMASHING SLEDGEHAMMER" apple`（破解团体名，可能在 4am/copy protection 文档里有记录）；
5. 若找到原始 `.nib/.dsk`，即可脱离本报告 §4(a) 的"重建"路线。

### 2026-12-16 溯源突破（provenance 收口）——旧 §3 结论部分作废

**本会话实测可达新的归档镜像 `https://mirrors.apple2.org.za/`（Asimov 全量镜像，旧 §3 表从未纳入），在 `ftp.apple.asimov.net/images/games/action/` 命中 6 份 Swashbuckler 变体 + 源盘，把本仓库母盘/破解盘/.po 逐一钉到具名公开归档。** 证据与复现：`workshop/evidence/p34_provenance_1216/`（`p34_provenance.js` exit 0 全断言）。

- **身份钉值（sha256 前 12，与 IMAGES.md/p34 逐位全等）**：
  - 母盘 `workshop/Swashbuckler.dsk` == 归档 `swashbuckler.dsk`（`8f75b435…`）== 归档 `(1982)(Datamost).do`；
  - 破解盘 `/tmp/swashld/Swashbuckler_crack.dsk` == 归档 `Swashbuckler (4am crack).dsk`（`852198e4…`），其 4am 读取文件给出完整元数据：**Swashbuckler, 1982, Datamost, 作者 Paul Stephenson, Apple ][+ 及更新, DOS 3.3, 卷 DISK VOLUME 254**；Passport 自动破解且"未打任何补丁"（自定 RWTS/系统区保护，与本案"无标准 DOS 3.3 boot、目录 bit7 剥、T13/T25 重复"吻合）；
  - 本仓库 `Swashbuckler.po` == 归档 `swashbuckler.po` == `[m instructions Sledge Hammer].do`（`d4757ec7…`，呼应关键词 "SMASHING SLEDGEHAMMER"）；
  - 另得 `Swashbuckler.nib`（`b3f3750b…`，原始 nibble 232,960B）、`(clean rip from original disk).dsk`（`c5e145fd…`）、`swashbuckler+.dsk`（`90912822…`）、`SWASHBUCKLER SOURCE PANASONIC.DSK`（`82dd146c…`）。
- **盘系亲缘（逐字节 143,360B）**：master↔clean=472B、master↔crack=518B、clean↔crack=169B——三者同一次物理转储的后代；master↔clean 的 472B 全在 T00–T03/T17/T18（自定引导、VTOC/目录、加载器文本），**游戏数据轨 T04–T16、T19–T35 逐字节相同** ⇒ "clean rip" = 同一游戏数据 + 被修补的 DOS 系统区；master↔po≈55%、master↔plus≈77% 为远亲。六 `.dsk` T00/S00 前 24B 全等 `01a527c909d018a52b4a4a4a4a09c0853fa95c853e18adfe`（`LDA $27;CMP #$09` 自定引导，非标准 DOS boot）。
- **旧待办状态**：#5（找原始 .nib/.dsk）**达成**；#1/#3/#4（IFCC/apple2.net/8bitlogiches/关键词）**被替代**——provenance 已由 Asimov 归档 + 4am 记录直接给出；#2（archive.org）仍被封锁但**对 provenance 已非必需**。
- **路由 (c) 惯性下移**：`.nib` 与 `(clean rip).dsk` 现可作为 Apple II 仿真挂载候选（apple2js 动态取证栈，P8 已用），若在可用仿真会话中可引导，即可产出真机 golden 帧、为字节级对拍铺路。**本环境未做 boot 评估**（新大块工作/另会话），此处只钉住"材料可及 + 精确 URL/哈希"。

- **路由 (c) boot 评估达成（2026-12-16 P35，勘正上句）**：上句"本环境未做 boot 评估"已被本会话勘破——apple2js 动态取证栈（`implementations/js/machines/apple2-golden`）离线跑通，`(clean rip).dsk`（fmt=do）与原始 `Swashbuckler.nib`（fmt=nib 原生 nibble 直解 232,960B）**双双引导进实战**；按 `$0A8F` 帧界抓帧，D-move 带 12 帧与已入库破解盘 golden **逐字节 0/8192**（f00=70a14c2e→f01/02=e6f65360→f03/04=b42f7ba1→f05+=a85f6d67 全序列），clean-rip==nib 同帧也逐字节互等 ⇒ **路由 (c) 的 golden oracle 已可从原始派生态盘独立复现**。停驻伪影：本盘系引导在 `$1B49/$1B4C` 同段 `BIT $C000/BPL` 等待循环，相位比破解盘偏 4 cycles，粗步进 100% 落 `$1B4C` ⇒ 旧 `swash_record.ts` 必判超时（纯 harness 口径，非盘差异）；新 `p35_boot_capture.ts` 双相位停驻即跑通。复现：`workshop/evidence/p35_boot_eval_1216/`（3 件）；盘本体 `/tmp/a2fetch/` 不入库。引擎零改动（hash a779d9c3 不变）。

---



## 4. 复刻路线评估

### (a) 字节级抽取 + 仿真复刻（先"破保护"）

- **可行性：中低，但不是因为加密。** 需要的工作分成两块：
  1. *重建盘结构*：boot 轨不存在（T17 全 0），必须**自己写一个替代引导**（或用 AppleWin 里手工 `CALL -151` 方式按扇读入原始内存）——工作量中等，但**无法验证与原盘一致**（原 boot 已永久丢失，除非拿到 nibble 原件）；
  2. *重建两个 BLOAD 块*：数据在盘上明文可取，但装载地址/长度在损坏的目录项里。要靠 6502 反汇编 + HGR 页地址（$2000/$4000）+ `POKE 1093,0 : CALL -4096` 的跳板约定反推。可行但**每一步都失去 golden 依据**（无法与真机对拍，因为没有能跑起来的原盘）。
- **风险**：(i) 无法验证 ⇒ 与 HANDOFF 的"逐帧对拍/抹零实验"验收纪律**天然冲突**，等于做一份"不可证伪"的移植；
  (ii) T04/S02 那 256B 高熵数据含义未知，可能是运行时密钥表/校验表，缺它可能永远起不来；
  (iii) 若日后拿到干净镜像，本路线成果大面积作废。
- **估计**：静态还原 35 轨 → 可反汇编的 6502 主体，约 2–4 周；"跑起来且看不出与原版差异"则**不可承诺**。

### (b) 玩法级重制（推荐主路线）

- **可行性：高。** 已从盘上直接拿到：完整键位表、三档高度刺击机制、敌人清单、双分数 HUD、片头叙事文本（1683 / Spanish Main / 旗舰 / EN GARDE）、"突发陷阱"设计意图。
- 唯一缺的是**视觉素材与关卡节奏**：HGR 图形页在盘上（T05/T06/T09–T16/T19–T34 明文），
  可以**在构建期解码 HGR 页转成 JS 精灵/调色板表**（这是允许的"资产抽取"，不是套壳跑 ROM），
  即使不知道该页属于哪一关也能得到准确的角色/背景造型；关卡顺序再用"外部截图/评测"补。
- 建议流程：① 全盘 HGR 解码 → 出 PNG 画廊（人眼或 PSNR 工具挑出真实美术帧，剔除填充页）；
  ② 用 §1.5 的机制表写玩法内核（A/S/D + I/L/M，横版一屏一屏，敌人 5 类）；
  ③ 视觉与关卡用画廊 + 外部截图对齐。
- **验收纪律**（对齐 `HANDOFF.md` 的口径，去掉不适用的 NES 专用项）：
  - 运行时 **零 ROM 字节**（不做任何"查表跑原指令"）；构建期抽取的表要注明来自 `0x____` 扇；
  - **golden 对拍**降级为：对同一输入序列录 **deterministic replay tape**，与"参考实现"（本仓库 JS 版自身的一个冻结基线）逐帧 0px 差异，防止回归；
  - 机制单测：五键各自命中/漏判、三档高度判定、双分数落盘（`localStorage`）；
  - 帧预算：与 doubledragon_js 同款 cyc 哨兵思路，改成"每帧 JS 步长恒定 + 空跑 N 帧状态哈希不变"。
- **估计**：可玩原型 3–7 天（1 人），含 HGR 抽取与画廊挑选。

### (c) 若 archive.org / IFCC 有明文版 ⇒ doubledragon_js 同款管线
> **2026-12-16 P34/P35 勘正（叠层）**：本节"当前沙箱网络无法确认其存在（§3）"的历史前提已被推翻——`mirrors.apple2.org.za`（Asimov 全量镜像，旧 §3 表未纳入）**已逐字节命中明文变体＋源盘**（P34，见 §3 溯源突破块），且原始 `.nib` 与 `(clean rip).dsk` 已在本环境 apple2js 栈**引导进实战并逐帧 0/8192 复现破解盘 golden**（P35，见 §3 路由 (c) 勘正块）。下方 (c) 管线描述保留作"若走该路线的形态"参考；实际操作中本工程已按该形态落实——apple2js 动态取证栈 + `$0A8F` 帧界 golden 抓帧 + `p30_cmp_pages.js` 1:1 对拍（纯 6502 + HGR 8KB 帧缓冲，无 PPU/bank）。


- 这是**唯一能做到"逐位一致"验收**的路线，但**当前沙箱网络无法确认其存在**（§3）。
- 一旦拿到明文 `.po`（无保护版），管线与 doubledragon 一致：语义模式层（机器码 → 语义惯用结构 → 可读命名 JS routine）+ 对拍闸门 + DEBT 台账 + 冷块静态可达性划账；Apple II 侧的对拍比 NES 更省事（无 PPU/bank，纯 6502 + HGR 帧缓冲 8KB，逐帧 CPU 状态 + 帧缓冲对比即可）。
- **决策建议**：
  1. 先由有外网的会话跑 §3 的 5 条待办（成本 <1 小时）。若命中明文版 → 走 (c)。
  2. 找不到明文版 → **直接走 (b)**，并把 (a) 的"静态反汇编 + HGR 抽取"降级为 (b) 的**资产/机制取证子任务**（抽美术帧与机制表，不承担"逐位复刻"目标）。
  3. 不建议在没有可运行原盘的情况下投入 (a) 的"字节级复刻"目标——它无法通过任何对拍验收，性价比最差。

---

## 5. 附：本次分析用的判据（便于复查）

- `D5 AA 96` ×0、`DE AA EB` ×0、`D7 AB A5 EB`/`EB A5 AB D7` ×0（PO 与 DO→PO 两序）、`FF 04 08 00` ×0、ProDOS 超块无有效候选。
- 目录碎片：PO `0x11f00` 起，条目名 bit7 全为 0 且相对标准 VTOC 左移 11 字节。
- `md5(T13) == md5(T25) == cb822a034e9ae50709eec4d897e5e2a5`。
- 最高熵：`T04/S02 = 7.99`、`T00/S11 = 7.06`；T17/S01–S0E 熵 0.07（全零）。
- 文本/令牌明文扇：T01/S07–S08（DOS 3.3）、T03/S03–S07（片头+HUD）、T18/S05–S08（HELLO + 说明 + 加载器，含 3 份重复切片）。
