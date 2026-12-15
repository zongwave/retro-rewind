# P26-f2262：README 右帧换"双翼夹击"新选帧证据（2026-12-15）

## 背景（为何旧帧 f7818 作废）
- 用户指令：README 首页 swashbuckler 拼图右帧换成"左右两侧都有敌人进攻"。
- §15p（ea59a62）已交付 f7818 双翼帧并入 origin/main；但 **P26（71ed6cc）改动 js/game.js
  （makeZP 初姿 `$08DE 0x11→0x12`、`$09D1 0x18→0x19` + r0B43 补全五段钳位）**使同一 7819 步演化漂移：
  render_verify 实测 f=7819：`E9/09CD=0xc0`（bit6=1）**双敌均已死**，亮绿只剩玩家 648px，
  双敌为 GREEN_DIM 尸体 ⇒ 现引擎已无法复现 §15p 双翼画面，必须重选帧。
- 现引擎基线：makeZP 后同一 bot seed7 轨迹与 §15p 时代不同（初姿差 1 影响整条 7819 步演算）。

## 重扫（bot seed7，确定性无 RNG）
- 工具 `scan_wing.js`：`botRun(7, 80000)` 循环 step-then-label（候选 f = 第 f+1 步后状态，同 scan2 差 1 口径）。
- 过滤条件：state=playing；右敌存活 `($00E9&0xC0)==0x80` 且左敌存活 `($09CD&0xC0)==0x80`；
  真两翼 `rr>=ed && ll<=ed`；双距 dR/dL ∈ [3,16]；玩家非刺中被击 `$E8!=0x0F`；
  无 hit/fx/struck/death 特效；非死亡定格（rp/lp 排除 0x16/0x17/0x1D/0x1E）；无低位生物在场。
- score = sym*2 + offCenter(|ed-20|) + max(0,dR-11)+max(0,dL-11) + (rp==0x11?0:1)+(lp==0x19?0:1)。
  ⇒ **704 候选**；**f=2262 score=0 首选**：`ed=20 rr=28 ll=12 dR=8 dL=8 sym=0`（完全对称、玩家正中），
  `rp=0x11 lp=0x19 pp=0x08`（右起手/左逼近/玩家居中待机），`E9/09CD=0x80` 双活、lo=false/false。
- 备用帧：f2265、f3043、f3023（后二者 pp=0x0a 或 dR/dL=9 对称性略逊）。

## 口径（scan↔home_shot 差 1）
- scan_wing 候选 f=2262 = **第 2263 步后状态**（step 先于记录）；home_shot 循环 `f<FRAME` 走 FRAME 步 ⇒
  home_shot 用 **FRAME=2263** 与所选候选一致（同 §15p scan2↔FRAME 差 1 先例）。
- ascii2262.js 已按同一口径：FRAME=2263。

## 生成与验证（纯文本 + 像素）
- `workshop/tools/home_shot.js`：ROOT 用 __dirname 相对解析（Linux 可跑）；**FRAME 7819→2263** + 注释选帧依据。
- 重生成确定性：两次运行同 blob **620ca086f079793f4d15d18930d6769218144892**（`node` 重放验证）。
- 通道级对拍（PIL 解码 PNG vs 内存逐像素 RGBA r/g/b 三通道 raw，勿用 subarray——RGBA 缓冲直取首 3 字节
  会混入 alpha 错位）：
  - PNG 左半（标题页） vs 内存 title raw：**0 diff**；
  - PNG 右半（战斗帧） vs 内存 right raw：**0 diff**；
  - 新 PNG 左半 vs 旧 PNG 左半：**0 diff**（标题页未动）；新右半 vs 旧右半：637218 diff（确为换帧）。
- render_verify.js 交叉核对（同引擎同态）：f=2262（≡2263 步）`ed=20 rr=28 ll=12 dR=8 dL=8`，
  三体亮绿簇 `[90,124]=521px / [153,194]=474px(玩家) / [203,249]=575px`，间隔≥29px 无重叠。
  每帧恒定顶部横幅簇 `[6,10,22]/[12,34,100]/[40,45,19]` = 竞技场顶端装饰（固定场地件，非生物）。
- 画面构成：左敌 0x19 逼近、玩家居中待机（0x08）、右敌 0x11 起手——"左右两侧都有敌人进攻"三体同时在场。

## 生产件
- 重生成 `docs/games/swashbuckler.png`（568×192 = 左标题页 280 + gap 8 + 右战斗帧 280），
  blob=620ca086f079793f4d15d18930d6769218144892（旧 8c901acf…）。
- 提交清单：docs/games/swashbuckler.png + workshop/tools/home_shot.js + HANDOFF-Swashbuckler.md（§15s）。
