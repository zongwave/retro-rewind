# 塞尔达侧清单（NES The Legend of Zelda, 1987）

## 0. 前置结论：本机没有任何 Zelda ROM〔实测〕

- `find / -maxdepth 6 -iname "*.nes"`（2026-12-20，命中 110 个）：去重后全部属于 contra / mario(smb) / dd2 家族（`/tmp/contra_u.nes`、`/tmp/fc_roms/ROM/0763/Double Dragon II (U) (PRG0) [!].nes`、`archive/{mario,contra}` 等）；
- `find / -maxdepth 8 \( -iname "*zelda*" -o -iname "*legend*" \)`：无 ROM 命中（仅 numpy/boost 的 legendre 与两张无关 png）；
- `~/wzong`、`implementations/js/machines/`（apple2-golden/cpu/systems）、`archive/` 下亦无。

**⇒ 前置条件：用户须提供 Zelda 1 (U)E 版 `.nes`（iNES，header 可自校验）。在此之前，塞尔达侧一切图形结论只能是〔公开资料〕级。**
拿到 ROM 后的对字节工序（照 DD2 同款）：解析 header（mapper1）→ CHR 8KB 页切分/去重 → 用 zeldawiki 精灵表对位 → 逐角色登记「tile 号段 × 调色板 × 帧」，与本文 §2 轮廓逐条对账。

## 1. 平台事实（用户任务给的“待核实常识”核验结果）

| 常识陈述 | 核验 |
|---|---|
| Zelda1＝MMC1（mapper1）、DD2＝MMC3（mapper4） | 与 zeldawiki 条目一致〔公开资料〕；Zelda1 具体 PRG/CHR 容量（一般记载 128KB PRG/32KB CHR、CHR 按 8KB 切换）**未对字节验证**，等 ROM |
| CHR 均为 8KB 页×2bpp | 2bpp 成立：NES PPU 硬件性质；DD2 侧本批已在字节上证实（`dd2-sprites.md` §0）。Zelda1 侧未验 |
| 精灵硬件同为 8×8/8×16、每枚 3 色+透明 | 成立（PPU 同一颗）。**注意 DD2 实测只用 8×8 对象堆人物**（`dd2-sprites.md` §2/§4），Zelda1 用 8×8 还是 8×16 未验 |
| 映射差异的实际影响 | MMC1 的 CHR 切换粒度（8KB/4KB）与 MMC3 的 1KB 粒度不同 ⇒ Zelda 原图在 DD2 里可用的“常驻/切换”两半预算（DD2：各 2KB）需要重排 tile 号；这是**皮肤搬运的容量规划问题，不是硬件障碍** |

## 2. NES1 角色轮廓（全部〔公开资料〕，未对字节验证）

zeldawiki 名录为 2026-12-20 经站点 API 抓取（`Category:Enemies_in_The_Legend_of_Zelda` 49 项、`Category:Bosses_in_The_Legend_of_Zelda` 7+1 项、`Category:Moblins` 50+ 变体），来源是二级站点，站点自身归类也可能混入系列命名（见勘正框）：

- **人物**：Link（绿衣勇者）、Zelda（塞尔达公主，NES1 中为结尾静态像+通关图，游戏内可玩性无）、Ganon（最终 boss，人形/猪形两态）。
- **NES1 敌群（名录原样）**：Armos、Bubble(蓝/红)、Darknut(蓝/红)、Gibdo、Goriya(蓝/红)、Keese、Leever(蓝/橙/红)、Like Like、Moblin(蓝/红)、Octorok(蓝/红)、Rope、Rock、Tektite(蓝/红)、Vire、Wizzrobe(蓝/红)、Zol、Gel、Zora、Wall Master、Stalfos、Geldman、Gleeok(头)、Gohma(蓝/红)、Lanmola(蓝/红)、Moldorm、Peahat、Pols Voice、Trap、Stone Statue、Fire Monster、Ghini 等。
- **NES1 boss**：Aquamentus、Dodongo、Digdogger、Gohma、Queen Gohma、Manhandla、Gleeok、Ganon。
- 用户点名的 **Poe**：不在上列 NES1 敌群名录内（站方单列 Category:Poes，本批未抓）——**存疑待核**；**Lynel**：出现在站方 NES1 分类里，但通识认为 Lynel 首秀于 ALttP——**矛盾待核**，映射表里两档都给了位置。
- 帧数/尺寸轮廓（通识，全部未验证）：Link 大地图形象为小型人形（一般记载 8×16 级）、行走 2~3 相位/方向、挥剑 2~3 帧；多数小怪 8×8 单枚或 2 枚、2 相位动画（蓝/红同图换色——与 DD2「同 sprite 集换色」思路同构）；大型怪（Aquamentus/Dodongo/Gohma 等）由多枚 8×8 组合、高 3~5 字节块。

> **勘正框（防抄错）**：zeldawiki 分类名 “in_The_Legend_of_Zelda” 不排除指系列而非 NES1 单作；Moblins 分类下 Big Blin/Stone Blin 等大多为后续作品命名。任何一行进实现前，必须拿 ROM 字节逐行重钉。

## 3. BotW boss 列表（仅命名/层级参考档，zeldawiki 页面 2026-12-20 抓取）

Stone Talus(+Junior/Senior/Luminous/Rare/Igneo/Talus 泰坦/Frost)、Hinox(+Youngest/Middle/Oldest Kin、Blue、Black)、Stalnox、Molduga、Molduking、Windblight/Fireblight/Thunderblight/Waterblight Ganon（四神兽）、Master Kohga、Monk Maz Koshia、Calamity Ganon、Dark Beast Ganon。
**NES1 没有对应像素**（Talus/Hinox/Molduga/Blight 均为后世作品；Moldorm 是 NES1 的“祖先形态”）。
**两栏口径（线主裁决 2026-12-20，见 `README.md` §七）**：① 命名/层级参考＝B 档不变，不进映射表的可执行行；② **可自绘＝L3~L4 原创美术**（BotW 是 3D、无 NES 像素对照物）⇒ 本档恰恰是 boss 档最现实的素材来源，因为 **DD2 侧 boss 图形本身尚未取证**（P5b113：现有带子 boss 从不生成实体）＝唯一"只能自绘"的一档。主角仍建议以 NES1 Zelda 为像素源。

## 4. 「Characters by Group」页核验〔公开资料〕

`Category:Characters_by_Group`（抓取同页）实际只列**子分类**（Chasm Investigation Team / Gerudo Soldiers / Hudson Construction / Stable Workers / YunoboCo / Zonai Survey Team 等，多为 TotK 组织），**不是按种族的分组总览**；种族/族群分组散在 `Category:<种族名>`（如 Category:Moblins）。用它做“人物映射与敌兵分类”时按后者逐族抓。
