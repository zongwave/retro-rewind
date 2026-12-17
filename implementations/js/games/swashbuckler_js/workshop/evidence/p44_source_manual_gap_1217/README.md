# P44 — 源盘完整性 × 手册人物缺口归因（2026-12-17）

问题（用户）："是不是原盘数据不全？为何游戏手册里的人物在游戏里找不到？"
答案：**盘不缺**。手册人物（蝎子/蜘蛛等）在**作者源码**里齐备，但 1982 出货二进制
**没有把它们汇编进去**（是作者的取舍，不是数据丢失）。

依赖：盘 `/tmp/a2fetch/SWASHBUCKLER SOURCE PANASONIC.DSK`
sha256 `82dd146c67beafb62eb4685bec136e733afb9d03a37201f2174b1611daa1df15`（＝P34/P41 登记同一份）；
提取件 `/tmp/swash_src5/`（29 件，判据见 p41 README）。

## 手册原文（OCR 转写，图 `/tmp/p44_manual_p1..4.jpg`）
- p2 敌人清单："…killer rats, giant spiders, poisonous snakes and vicious scorpions…"
- p2 增援条款："When you win 20 duels new and even more terrible pirates appear."
- p3 键位：A/S/D + I/J/K/L/M（与 binary 一致，不展开）。
即手册宣称 4 种动物（鼠/蜘蛛/蛇/蝎）+ 海盗。

## 三层对照表
| 手册角色 | 作者源（/tmp/swash_src5） | 出货二进制（ROM $1700 表 36 姿，P38） | 复刻 js |
|---|---|---|---|
| poisonous snakes | ALL.SRC `SNAKE/SNAKE1`（.HS 形状声明） | pose 31/32（右低位出场） | ✅ 盘内字节 |
| killer rats | ALL.SRC `RAT/RAT1`（9+21 行 .HS） | pose 33/34（左低位出场；binary 开场白串里自称 "DOGS"，`/tmp/swash/strings.txt:24`） | ✅ 盘内字节 |
| giant spiders | ALL.SRC `SPIDER/SPIDER1`（18+19 行 .HS） | pose 0（**定义了但从未显示**） | 不出场（与原版一致） |
| vicious scorpions | ALL.SRC `SCORPION/SCORPION1`（各 18 行 .HS） | **不在 36 姿表内＝被裁** | 已摘除（P43 红线执行） |
| pirates（人形敌） | 6 武器职业源 FENCER/CLUB/PEG/AXE/STICK/SPEAR.SRC（如 AXE1..AXE7） | 仅 2 套人形（右 17-21+击杀 22/23；左 24-28+击杀 29/30） | ✅ |
| "more terrible pirates"（20 连胜增援） | — | 无对应素材/逻辑 | 不做（超盘即红线） |

## 判据（`node source_manual_gap.js`，输出钉在 `gap_scan_out.txt`，本会话复跑 diff=0）
1. **目录闭包无缺**：目录链 29 文件、0 条已删目录项（$E0）；MASTER.ASM 全部 `.IN`（token $8a）
   引用在目录中可解析，缺失=0。两条已知豁免＝`SWASHBUCKLER.OBJ`（`.TF` 构建输出，非输入）与
   `SWASHBUCKLER`（＝"SWASHBUCKLER VER 3.1" 名字含空格被 .IN token 截断）。
2. **无删档残留**：未被任何 T/S 链引用的自由扇区 92 个，扫描 SCORP/RAT/SPIDER/PIRATE/SAMOURAI/
   ANIMAL/MONKEY/PANTHER 等关键词命中=0——不存在"删掉的动物文件"残骸。
3. **作者源码里 8 个低位生物形状齐备**：ALL.SRC token 串 `84 2a 81 <num> 82 <NAME>` 声明
   `1:SNAKE 2:SNAKE1 3:RAT(9行) 4:RAT1(21行) 5:SCORPION(18行) 6:SCORPION1(18行) 7:SPIDER(18行) 8:SPIDER1(19行)`
   ——蝎子/蜘蛛**在源盘有真实形状数据**，与 P38"binary 无蝎子"不矛盾（源码≠出货二进制）。

## 结论
- 源盘**完整**：目录自洽、无缺失引用、无删档残留。
- 手册与游戏对不上的机理＝**作者源→出货二进制的选择**：蝎子整条被裁、蜘蛛定义未用、
  6 武器职业只留 2 套人形。手册按"作者原设计"宣传，1982 二进制按"实际汇编"发货。
- 若要恢复蝎子/蜘蛛出场，素材可**纯用源盘字节**（ALL.SRC .HS 解码，无需手绘），
  但需 EAC .HS 解码 + 引擎扩展，属独立 P，须用户点头才做。

## 局限（如实登记）
- VTOC 空闲位图不可解析（该盘系统区被重排，扇区头字节 $c4，见 P34）⇒ 判据 2 用
  "全盘未引用扇区"代替 VTOC 空闲集合，口径等价偏严（未引用⊇空闲）。
- SNAKE/SNAKE1 行数计 0 系 EAC $80-$ff 转义编码未在本工具展开（声明行本身已命中，
  数据行识别只匹配明文 `.HS` 前缀）；不影响"声明存在"结论。
- EAC `.HS`↔ROM 字节级映射仍未打通（前会话登记的限制，勿再钻）。

## 写域
本目录 4 件（README/SHA256SUMS/source_manual_gap.js/gap_scan_out.txt）＋ HANDOFF-Swashbuckler.md §35。
纯取证，零引擎/资产改动（smoke hash f074635e 口径不受影响）。

## 勘正（P45，2026-12-17 同日）
本文"取舍"结论**仅覆盖素材层**（蝎子精灵未进 $1700 姿表等）。**逻辑层盘上完整存在**
"击杀数驱动换敌/升级"：$19D5 里程碑动物入场（右杀 5/13/22→犬、左杀 6/11/19/23→蛇）、
$1A02 分数槽加赛、$15DA/$161C 节拍加速、$1A78 出生外推（顶档阈值=20），且 js 复刻已实现。
"手册人物找不到"≠"手册机制找不到"——机制在盘上就在，只缺蝎子素材与新人形素材。
详见 `../p45_wave_logic_1217/README.md`。
