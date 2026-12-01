# doubledragon_js · 状态（2026-12-01 起：正式复刻 = ROM→JS 编译路线）

## 现在的口径（用户明令后重做）
"观察式手作 + 抠图采样"路线（本页旧 index.html，现 legacy.html）被判**懒得一塌糊涂**，
已按用户指定改为 **arcade-js 路线**：ROM 逐指令反汇编→编译成真 JS（操作数是字面量、
运行期不取指不译码），逐帧对拍 jsnes 跑真 ROM 作 golden oracle。

**index.html 现在是编译版入口**：页面零 .nes 请求；数据镜像里 PRG 代码字节已抹除为 0xFF，
游戏逻辑只存在于生成的 JS（`../doubledragon_asm/game/gen/dd2.prg.gen.js`，29177 个函数、
39210 条指令展开）。与 oracle 五条输入带 ×2 万帧逐帧逐像素 byte-exact（含代码抹除）。
详见 `../doubledragon_asm/README.md` 与仓库根 `HANDOFF.md`。

## 下文保留旧手作路线的问题清单（历史教训，勿再走回头路）

这是一个**素材采样真、渲染整体未接近原版**的半成品复刻：
- 做了：从原版 NES ROM 运行时抠出**少量**角色帧（英雄 12 帧 / 敌人 8 帧，透明 PNG + 脚底锚点）。
- 没做到：**画面远未达到像素级还原**——角色小、帧少、动作覆盖不全、背景是手绘色块、
  动画时序是自写近似（未对齐 ROM 计时器），整体观感与 `doubledragon/`(真机页)差距极大。

## 真实差距清单（按严重度降序）

### 1. 角色渲染远未达标（用户最不满）
- 英雄图集仅 12 帧（idle~4/walk~4/punch~2/kick~2），敌人仅 8 帧且标为 idle；
- 帧源取自 256×240 真机的**小尺寸精灵**，放大到 800×480 画布后像素粗、体量小
  （玩家约 95px 高，但细节密度远低于 ROM 的精灵观感）；
- **jump / hurt / death / throw / 各种武器动作：无 ROM 帧，回退手绘参数化小人**——
  意味着玩家一跳/一受伤就变回"马赛克火柴人"，与 idle 时"真机抠图"完全割裂。

### 2. 敌人动画几乎没有复刻
- 敌人只有 idle 帧；walk/attack/shoot/throw 全部回退手绘色块。
- 战斗中敌人走动攻击时，画面与"值机精灵"无关。

### 3. 背景完全是手绘（反复拉扯后仍如此）
- 曾尝试把"单屏真机截图"当背景 → 出现"门跟着走"；已删。
- 现在背景 = 手绘渐变天空 + fillRect 楼房视差 + 纯色地面，**跟 ROM 关卡背景无任何对应**。
- 多屏真机背景拼接 / nametable 重建工作**未做**。

### 4. 动画时序自写，未对拍 ROM
- OAM 门实测：同一固定输入下，ROM 侧出现 29~31 个 OAM 相位，JS 侧仅 2 个粗粒度状态；
- JS 的走/拳/踢帧序仍由自写 `heroFrameIdx(state, t)` + 11fps 近似驱动，未翻译 ROM 动画计时器/帧表。

### 5. 其它未达项
- 翻转 = 整体 `ctx.scale(-1,1)` 镜像，不是逐 8×8 tile 的 OAM flip；
- HUD / 道具 / 木箱 / 血条全是手写 fillRect；
- 关卡结构/波次/敌人配置是自写，不是 ROM 关卡数据。

## 已做的真实工件（供接手者复用，不夸大）
- 真机采集管线：跑原版 ROM 进战斗 → 读 `spriteMem`/`ptTile`/`palColors` → 聚类 → 逐相位 PNG。
  可复用：若继续此路线，用它补全动作/敌人/背景多屏。
- `js/hero_atlas.js`、`js/enemy_atlas.js`：透明 PNG 图集 + foot/footRel 锚点（标注了真机来源）。
- `_tools/headless/oam_gate.js` + `_tests/_oam_gate.js`：OAM 序列对拍仪器（如实上报差异，未假装通过）。
- `_research/walk_phase_clean.json`：clean-window 英雄 walk 相位序列（研究工件）。

## 接手者决策建议（别再盲目加帧）
用户已经两次明确表示"渲染不对/乱差"。继续"抠更多帧塞进去"大概率还是不达标。
若要真正接近 ROM 画面，二选一：
- **A. 老老实实用真机页**：`doubledragon/` 已是 jsnes 跑原版 ROM，像素 1:1。把用户引导到该页，
   `doubledragon_js` 明确定位为"复刻练习作"而非"像素级"。
- **B. 立项式重做**：按 arcade-js 方法，背景 nametable/attr/CHR 重建 + 全动作帧采样 +
   反汇编 bank0-6 翻译动画计时器 + 逐帧 OAM 对拍通过。这是数天级工程，不是加几帧图集能到的。
