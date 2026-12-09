# HANDOFF — 双截龙 II JS 复刻任务（2026-12-01）

> 本文件只交代「doubledragon_js」这一个任务的实现方法与实现情况，供接任者读取。
> 全局驿站交接见 `workspace/src/HANDOFF.md`。

---

## 0. 一句话现状（先看这个）

**素材层面：一小部分是真机 ROM 采样（英雄/敌人各十几帧）。渲染层面：仍是自写大块色块，与真实 ROM 游戏画面差很远。**

用户 2026-12-01 直接反馈：**"你现在的 js 的游戏画面还是大块的马赛克，与真实 rom 游戏渲染差的太多了！"**
这是**事实，不是可以靠文档掩盖的**。接任者的第一目标应当是：让 JS 版画面真正接近 ROM，而不是继续"图集是真机采的"这种局部正确。

---

## 1. 任务定位（重要，先对齐认知）

| 页面 | 本质 | 画面 |
|---|---|---|
| `games/doubledragon/`（NES 真机页） | **jsnes 跑原版 ROM** | ✅ 内建就是原版像素，无需复刻 |
| `games/doubledragon_js/`（本任务） | **从零手写"复刻版"** | ❌ 手绘大色块 + 少数真机精灵 |

**关键认知**：真实 ROM 的画面 = CHR 图块 + 属性表(attr) + 调色板 + 精灵 OAM，由 PPU 逐像素渲染。
我们做的是一个**全新的游戏**，只是把主角/敌人的少量精灵图换成了从 ROM 里抠出来的真像素。
所以"画面像不像 ROM"取决于：背景、敌人、动作帧、HUD、动画时序有没有全部用 ROM 数据——而目前**绝大多数没有**。

---

## 2. 已经做了的事（真实存在的成果）

### 2.1 真机素材采集管线 ✅（这部分是真，且方法可复现）
- 用 jsnes 把**原版 `doubledragon.nes` 跑进真实战斗**（Start/A/Select 组合，rules：约 40 轮内命中 combat，以画面 skin>80 判据）。
- 每帧读取 **`nes.ppu.spriteMem`(OAM) + `ptTile`(CHR 解码) + `palColors`($3F00 运行时真调色板)**，完全来自 ROM 运行时，**零手绘、零猜测**。
- 按 4–16px 邻接聚类出「独立角色」，把聚类逐相位渲染成透明 PNG（调色板取真机值）。
- 产出：
  - `js/hero_atlas.js`：英雄 12 帧 = idle×4 / walk×4 / punch×2 / kick×2
  - `js/enemy_atlas.js`：敌人 8 帧 = 仅 idle/走姿
- 每帧带 `foot/footRel` 脚底锚点；已修复**垂直锚点抖动 4px→0px**（此前复查意见 #1）。
- 采集脚本留档：`/tmp/cap_phases.js` `/tmp/track2.js` `/tmp/recwalk3.js` 等（不在仓库，需重跑）。

### 2.2 诚实测量仪器：OAM 序列门 ✅（数量级对了）
- `_tools/headless/oam_gate.js` + `doubledragon_js/_tests/_oam_gate.js`
- 固定输入（站立→右走→出拳）下逐帧记录两侧相位序列：
  - ROM 侧：29~31 个 OAM 相位
  - JS 侧：2 个粗粒度状态
- 结果如实上报：**序列不一致**。这把"素材 vs 渲染"的差距量化了，但**没有消灭差距**。

### 2.3 idle 动画时序：真机实测为静态单姿态 ✅（小改进）
- 站定 300 帧逐帧采 OAM：英雄姿态 tile 集合**恒定 130+ 帧** → 原版 idle 就是静态单姿态。
- JS idle 已改为单帧，不再自写"11fps 呼吸"。

---

## 2.5 本轮：背景素材加载逻辑改为 ROM 真机优先
- 用户反馈"画面还是大块马赛克、与 ROM 差太多"→ 根因：背景全手绘。
- 方案：`js/bg_atlas.js` 新增 city 背景（真机多帧中位合成 256×240），`game.js` 的 `drawBackdrop` 优先加载真机背景。
- 现状：stage1(city) 已换真机背景；stage2/3/4 仍手绘（待采对应关背景图）。
- 复现：`_tests/_smoke.js` 全绿；页面截图可看到紫色城市背景 + 真机角色精灵。

## 2.8 用户二轮反馈修复（2026-12-01）
- **大门跟着走**：删除了"含玩家出生点/大门"的单屏截图背景（只做远景衬底也错，直接全删），背景回归可滚动手绘视差。
- **玩家渲染**：确认走真机透明图集（HERO_SCALE 2.4，约95px高）；v3 图集已透明。
- 教训：单屏截图不能当卷轴背景；连续 ROM 场景卷轴仍需多屏拼接/nametable 重建（未做）。

## 3. 为什么画面还是"大块马赛克"（必须讲清）

`js/game.js` 的渲染主体是**手写 canvas 色块**，与 ROM 无关：

1. **背景 drawSky/drawParallax**：纯 CSS 渐变 + fillRect 堆叠（楼、路、灯柱、桥）——**完全是假想的世界美术**，和 DD2 关卡 1:1 无关。
2. **敌人 drawEnemy**：除 idle 外全部回退到 `ENEMY[type]` 的纯色块小人（`#e11d48`/`#9333ea` 等），attack/shoot/throw 更回退。
3. **英雄 drawFighter**：只有 idle/walk/punch/kick 用图集，jump/hurt/death/throw/武器 全部回退到 fillRect 参数化小人。
4. **HUD/道具/木箱/血条**：全部手写 fillRect。
5. **画布 800×480，ROM 是 256×240**：即使真机精灵，也要靠 HERO_SCALE=2.0 无插值放大，视觉上仍偏"块"。

**结论**：真机精灵只占了画面一小部分；画面主体仍是自写美术 → 用户看到的"马赛克"是这些手写色块，不是 ROM 图块。

---

## 4. 若要真正"接近 ROM 画面"，可选路径（按性价比排）

### 路径 A：直接使用 NES 真机页（最省、100% 还原）✅ 已存在
- `games/doubledragon/` 就是 jsnes 跑原版 ROM，像素 1:1。
- 若用户要"像 ROM"，**应先推荐/默认用这一页**；`doubledragon_js` 的定位应是"复刻练习"，不应承诺像素级。

### 路径 B：把 jsnes 内嵌进 doubledragon_js 当渲染核心（折中、快）
- 在原有 JS 游戏外壳里，用一个隐藏 canvas 跑 jsnes 真机 ROM，把 PPU 帧直接 drawImage 到主画布。
- 优点：立即"像 ROM"；缺点：等于真机页套壳，`doubledragon_js` 不再是"复刻实现"。

### 路径 C：继续做真正的 1:1 复刻（工程量巨大，需拆 ROM 数据）
要"看起来是 DD2"，至少需要：
1. **背景**：从 ROM nametable+attr+CHR 逐 tile 拆出每关背景（首雪山关/街道关），按 256×240 网格原生渲染、再按 3x/4x 整数放大。这是最大头。
2. **动作帧全量**：idle/walk/punch/kick/hurt/jump/death/武器，逐状态从 OAM 采样全帧；敌人同理（williams/roper/linda/abobo/captain/willy）。
3. **动画时序**：反汇编 MMC3 bank0-6 定位每个动作的**帧表+计时器**（目前只反汇编了 bank0/bank7，缺 6 个 bank）——这是"逐帧对齐"的唯一办法，OAM 门测出 29 相位 vs 2 状态的分叉就在这里。
4. **HUD/道具**：按 ROM 字号/图块采样。

> 诚实评估：路径 C 不是"再加几帧图集"能到的，它需要一个**专注的 ROM 数据挖掘子项目**（背景 nametable 重建 + 全动作采样 + bank 反汇编）。当前图集采集管线复用性很高，可作为 C 的起点。

---

## 5. 当前文件清单（doubledragon_js/）

```
index.html            # 页面 + 触屏手柄 + 键位
js/game.js            # 游戏主逻辑（自写），真机精灵只用于部分状态
js/hero_atlas.js      # 英雄 12 帧真机图集（base64 PNG + meta，含 foot/footRel）
js/enemy_atlas.js     # 敌人 8 帧真机图集（仅 idle）
PIXEL_STATUS.md       # 像素级现状如实声明（与本文档一致）
_research/walk_phase_clean.json  # clean-window 英雄槽 walk 相位序列（研究工件）
_tests/_smoke.js      # 游戏功能冒烟（绿）
_tests/_oam_gate.js   # OAM 序列门（如实上报 ROM 29~31 相位 vs JS 2 状态，绿=仪器运行正常）
```

## 6. 接任者下一步建议

1. **先和用户对齐方向**：要"像 ROM"→ 直接用 `doubledragon/` 真机页（A）；要保留"复刻实现"外壳→ 内嵌 jsnes（B）；要真正的 1:1 复刻→ 立项路径 C（预算最大）。
2. 若走 C：先从**第一关背景 nametable 重建**开始（最能立刻改善"像不像"），再补全动作/敌人帧，最后做 bank 反汇编的动画时序。
3. OAM 门已就绪，可作为 C 每步的验收：让 JS 侧相位序列逐步逼近 ROM 侧。

## 7. 环境/纪律（沿用驿站规范）
- 无头浏览器：`_tools/headless`（puppeteer+jsnes），EXE 见驿站 HANDOFF。
- 冒烟：`cd _tests && NODE_PATH=…/headless/node_modules node _smoke.js`
- 采集 ROM：`doubledragon.nes` 真机页直接用；`_tools/dd2-1to1` 有 1:1 重链证明 + chr.bin 拆图。
