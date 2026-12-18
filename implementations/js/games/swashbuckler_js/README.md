# Swashbuckler（Apple II, 1982, Datamost）· 语义重建 + 字节级 golden 对拍 — ✅ 可玩原型（真实标题页美术已接入）

一款剑斗游戏的 Apple II 磁盘镜像。**本项目定位：证据驱动的玩法重建（语义重建）为主轴**，并随 P30/P33/P34/P35 推进到**字节级 golden 对拍收口**（见下方「2026-12-16 勘正」）——两条路线共存，均已在库内可复现。

## 2026-12-16 勘正：字节级 golden 对拍路线已达成（叠层于旧结论之上）

本节以下「为什么不是字节级复刻」系 **2026-12-03 早期结论**（当时仅持有一张半破 nibble→PO 转储，故判"无 golden 可对拍"），已被后续工作**部分推翻**，保留作历史记录：

- **P12/P22–P30**：apple2js 动态取证栈在本仓库可离线运行（`implementations/js/machines/apple2-golden`，P8 起用于取证）；破解盘引导成功，按 `$0A8F` 帧界抓取真机 golden 帧（`workshop/evidence/p25_renderhires_1215/golden/dv_hires_f*.bin`），JS 引擎 `renderHires` 双缓冲页修复后与 golden **D-move 1:1 全量对拍 0/8192**（权威门 `p30_cmp_pages.js`；P33 改 lag-1 口径为 1:1）。
- **P34 盘系溯源**：Asimov 全量镜像命中 6 变体＋源盘，母盘/破解盘/.po 钉到具名归档；**原始 `Swashbuckler.nib` 可得**；`(clean rip).dsk` 与母盘仅差 472B 且**游戏数据轨逐字节相同**。
- **P35 路由 (c) boot 评估**：原始 `.nib`（nibble 原生直挂）与 `(clean rip).dsk`（fmt=do）**双双引导进实战**，沿用 `$0A8F` 帧界抓帧，12 帧与破解盘 golden **逐字节 0/8192**（含 D-move 全序列 b42f7ba1/a85f6d67…），clean-rip==nib 互等 ⇒ **golden oracle 现已可从原始派生态盘独立复现，不依赖破解盘**（复现器 `workshop/evidence/p35_boot_eval_1216/p35_boot_capture.ts`）。

权威证据索引：`workshop/evidence/`（p25_bgcross / p25_renderhires / p26 / p27 / p28 / p29 / p30 / p31 / p34 / p35）。

## 为什么不是字节级复刻（2026-12-03 早期结论，部分被上方勘正推翻；保留历史）

开局时仅持有唯一一张**半破的 nibble→PO 转储**（残缺盘，非加密盘）：无 DOS 3.3 卷标志、VTOC 目录碎片左移 11 字节且文件名 bit7 被剥、T13/T25 逐字节重复、整条磁道全零——在当时口径下**AppleWin/MAME 挂载失败、无 boot、无合法目录 ⇒ 无 golden 可对拍**。详见 [`docs/ANALYSIS.md`](docs/ANALYSIS.md)。
（P34/P35 后：`.nib`/clean-rip/crack 变体皆可引导并逐字节复现 golden——"无 golden"一条已不成立，见上勘正块。）

## 残存材料（明文，可重建玩法）

- **完整 Applesoft 引导链**（T18/S05-S08）：打字机说明书 → `BLOAD FIRSTFILE` → `BLOAD SWASHBUCKLER` → `CALL -4096`。
- **玩法明证**：A/D 左右移动、S 转身、L/M 分高度刺击（至少三档）；敌人 PIRATES / SAMARIS / DOGS / SNAKES / SPIDERS；双分数 HUD；片头设定 1683 年西班牙海域海盗旗舰、"EN GARDE"。
- **图形资产**：约 368 个明文 HGR 图形扇 + 124 个数据扇（全盘无 BSAVE 头，页拼装序待从装载码序列/结构指纹恢复）。

## 方法论

```
残存镜像 ──解码──▶ 明文资产（HGR→精灵表、Applesoft→文本资产）
        ──归纳──▶ 玩法规格（docs/ANALYSIS.md §1.5）
        ──手写──▶ JS 引擎重制（原型 3-7 天量级）
```

~~若日后换网找到明文原盘…则升级为对拍管线~~ —— **2026-12-16 已达成**：P34 经 Asimov 归档命中源盘/变体，P35 实证原始 `.nib` 与 clean-rip 等变体可引导，JS↔真机 golden **1:1 字节级对拍 0/8192 已收口**（`p30_cmp_pages.js` 权威门 + `p35_boot_capture.ts` 独立复现；对拍走 apple2js 动态取证栈，比 NES 侧更直接的整页 8192B 比较）。

## 版权卫生

原 `.po` 盘镜像与解码产物**不入本仓库**；入库的仅限分析报告与玩法规格。

## 状态

- [x] 镜像取证与保护类型判定（2026-12-03，[`docs/ANALYSIS.md`](docs/ANALYSIS.md) · [`docs/sector_map.txt`](docs/sector_map.txt) · [`docs/strings.txt`](docs/strings.txt)）
- [x] HGR 页拼装序恢复与图形资产解码（2026-12-09：标题页＝扇区 112–143 线性 + bit0=左，无重排；`gen/assets.gen.js` 为构建期派生资产；全盘扫描证实标题页是唯一位图页，实机画面为程序化绘制）
- [x] 玩法规格定稿（2026-12-10 P9：原机动态取证 → [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §7「玩法铁证」，规则表逐条带 6502 地址；旧的 P6 推断口径已作废）
- [x] JS 重制引擎与原型（`index.html` 直接可玩；2026-12-10 起引擎改为 ML 口径，`_tests/_smoke.js` 基线 `hash=a779d9c3`（P26 起引擎冻结钉稳，此后零漂移），`_tests/_flowsim.js` 16 组规则断言、`_tests/_fx.js` / `_tone.js` / `_bot.js`、`workshop/tools/_browsim.js` 浏览器路径集成自检）
- [x] 字节级 golden 对拍收口（2026-12-15/16 P22–P35）：apple2js 动态取证栈抓真机 golden → JS `renderHires` 双缓冲页修复 → D-move 1:1 全量 `0/8192`（`p30_cmp_pages.js`）；盘系溯源（P34）＋原始 `.nib`/clean-rip 引导复现（P35），golden oracle 可独立再生。详见 `docs/ANALYSIS.md §3` 与 `workshop/evidence/`。
- [x] 真实精灵渲染（2026-12-10 P10：`$1700` 指针表 36 pose 按 4 字节头口径提取 → `gen/sprites.gen.js`，OR 叠加绘制与真帧像素级对照 100% 覆盖，见 [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §8）
- [x] 音效（2026-12-11 P16：`tone()` 挂可选 `onTone` 钩子 + WebAudio 合成 $C030 扬声器 BELL（击杀/被刺 5×+2×），首次手势解锁；不复改时序/确定性，见 [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §7.21）
- [x] 命中/倒地呈现（2026-12-14 P19）：修复网页版「刺中没刺中看不出来、敌人倒地时机莫名」——命中当 tick 保留玩家刺姿 2 tick + 剑尖火花 3 tick（白→琥珀→暗绿），人形击杀额外画 8 tick 倒地残影（DEAD1 白/绿 → DEAD2 暗绿）；删除与 pose 位图重复的旧剑尖提示线。纯 render 层，不改 z/时序/计分/hitLog/确定性，见 [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §7.23；新增 `_tests/_fx.js` 专项回归。P19b 追加：偶数分/双开时新敌人会立即占位，同侧尸体残影必须撤掉；若新活体暂时继承 DEAD 姿态，渲染层用起手姿态顶替，避免「尸体站起来」的错觉（仍是纯 render 层）。
- [x] 反射式 bot 自动操控（2026-12-11）：修复 `botKey` 自杀 bug——贴右墙等低位生物在 x=$21 出生（贴脸距离 5 当帧被刺），且刺距内人形被忽略会让对手贴到 d<4 起手必死；改为「低位生物先防后杀 + 刺距人形近 J 远 L + 逼近不贴墙」。峰值追踪复查曾发现每整局仍花 +1 奖励命一次（f≈5804，4→3）：$08DE 在步进段当帧翻 R_WIND($11) 并贴近，THRUST_R($0A) 撞 r1281 d<6=必死——已补钉为右人形 d<=6 用 J'($0C)（r1333 格挡顶开、d<=5 仍由 $1167 送走非起手人形）、d>=7 才用 L'($0A) 击杀，长跑真正零掉命（含奖励命 lives=4）。`index.html` 新增 AUTO 按钮一键启用 bot 自动游玩（全程测试操控映射）；`_tests/_bot.js` 升级为硬断言：9 seed×12000 帧零掉命（含 4→3）、score==kills=256；smoke 基线当时口径 `hash=b9780fa8` 未因 bot 改动漂移；注：该行系 2026-12-11 记录，现行引擎基线为 `hash=a779d9c3`（见上「JS 重制引擎与原型」项）
- [x] 自动游戏功能——菜单空闲自动启动 bot（2026-12-16 P37）：菜单态（`boot`/`instr`/`title`/`over` 四个等待输入页）空闲满 `AUTO_MENU_IDLE_MS`（引擎同源常量，默认 **5000ms=5 秒**）后，`index.html` rAF 主循环自动开启 bot 自动游玩：boot 发 `N` 跳说明 → title/over/instr 任意键 → 对局走 `botKey` 反射决策（与 `_bot.js` 完全同一路径、零掉命）。任一真实按键/触摸即**夺回控制**（AUTO 关闭、空闲基准刷新），只有显式点 AUTO 按钮切到 OFF 才解除“空闲自动启动”武装。引擎新增 `botAct`/`isMenuState`/`AUTO_MENU_IDLE_MS`（纯增量，零确定性改动，基线 `hash=a779d9c3` 不变）；新增 `_tests/_autoplay.js`（菜单推进链路+长跑 8 项断言）；`workshop/tools/_browsim.js` 升级为双场景浏览器路径集成自检——场景 A 手工流（boot→title→playing+乱按+手势环）、场景 B 空闲自动 AUTO E2E（停 5s 自行开局并得分、按键夺回）。
- [x] P40 长枪兵皮肤入场（2026-12-16；蝎子部分 2026-12-17 P43 按红线摘除）：P38/P38b 精灵清点确认全库无第二敌人精灵表，回应「多敌人」需求——
  ① 长枪兵＝**纯渲染皮肤**（保留）：`SPEAR_AT=0x14`（胜 20，手册 "when you win 20 duels new pirates appear"）后右人形
  守卫姿态局部画 pose 22（`$8A14` 带长杆武器变体，**盘内真实资产**，`render()`/`renderHires()` 双路径，sim 仍 `$08DE=$11`，换皮不换行为）；
  ② 蝎子（**已摘除**）：P40 时以手绘 pose 36/37 于胜 30 替换左低位犬。红线口径（2026-12-17）＝**一切内容不许手绘、素材必须与原盘字节匹配**，
  而 P38 已证镜像无蝎子精灵 ⇒ `APOSE.SCORP_*`/`SCORP_AT` 与 `r14C2`/`r1A36`/`r1680` 分叉、`sprites.gen.js` 手绘项全部移除，
  左低位恒为犬（盘内 pose 33/34）；`_flowsim.js` 第 17 组保留长枪皮肤段并新增「高分仍犬」红线守卫。
  `_smoke.js` 基线 `hash=f074635e` 摘除后不变（score=46 kills=46 rounds=4）；全门 PASS（flowsim/smoke/autoplay/bot/fx/tone/browsim/p30）。
  详见 `docs/P8_DYNAMIC.md` §7.18/§7.25（含 P43 勘正叠层）。

- [x] **P47 kill-run 字节级对拍收口（2026-12-17）**：首个含击杀/死亡/换回合的真机完整实战 golden（1041 迭代/1649 blit）
  JS 全等复现——**字段域 1648/1648、双页域 1646/1646（b1/b2 各 8192B 零字节差）、tick 域 1040/1040**
  （`workshop/evidence/p47_killrun_1217/`，终版脚本 `p47_cmp6.js` 可复跑；golden 在 /tmp 带 sha256 指纹）。
  四大根因修复：①`extract_sprites.js` 曾 `&0x7f` 丢 hires bit7（色位/偶行白位）——**红线违规**，109 字节与原盘不符，
  现原样保留并重验 **36 pose ROM 0 字节差**，`--gen` 同步导出 ROM `$1F00` 字形表；
  ②原机分数/命数显示条带（$19AA 行160..167 c14..18 五位补零 + $1A48 c34，字形=ROM 原字节非手绘）JS 从未实现，
  现 `putStripes`/`refreshDisplay` 于 blit 间隔对真双页 STORE；③$1854 双开支缺尾 blit（$1A78→$18C3→jsr $0A8F；
  k≥5 级联尾 $1ABC jsr $0B43 已接线，flowsim 6c 断言随之勘正 $24/$20→$1E）；④blit 捕获语义= $0A8F 第一条指令
  （$0B43 钳位**前**），`w.pageSnap` 入口快照消除假滞后。renderHires 改维护**真双页** `h.p1/h.p2`。
  **`_smoke.js` 基线换代 `f074635e`→`hash=037d707d`（score=39 kills=39 rounds=3）**——r1854 尾 blit 等仿真级修复
  改动了 blit 节拍→wait→bot 轨迹，属预期换代；全门复跑绿（smoke/flowsim/fx/tone[5,2]/bot27 零掉命/autoplay8/browsim/p30 0对8192）。
  详见 `docs/P8_DYNAMIC.md` §7.26 与 `HANDOFF-Swashbuckler.md` §39。
- [x] **P48 k≥5 双开支 golden 覆盖 + 根因 E（2026-12-18）**：专采 366 键 p48_k5 golden（1876 blit）把"仅反汇编实证"级联支升格为 golden 实证
  （三域全等 1876/1876、1876/1876 双页零差、559/559；含**死亡×3→GAME OVER 全序列**首次进 golden）。
  归因出根因 E：$0B43 的 $08D1「bmi 归正环」与「下限 1」是**互斥分支**（负值 INC 恒落 $00、下限只碰非负 0），JS 顺路两段模型在 wrap 现场多 +1——已修。
  回归门全绿且 smoke hash **037d707d 零漂移**（该轨迹不经 wrap），p47e 复跑仍三域 0。详见 `docs/P8_DYNAMIC.md` §7.27、
  `workshop/evidence/p48_k5cov_1218/`、HANDOFF §41。
- [x] **P49 $1A78 级联全档 golden 实证——等值 poke 法（2026-12-18）**：真机/JS 同刻（gd[i]↔js[i-1] 记录边界）写同值 $09C5=0x0C，
  470 键带逼出深档；golden 1888 blit/529 tick **三域全等（1888/1888、双页 1886/1886 零字节差、528/528）**，
  档位覆盖 **n=4×2/n=3×4/n=2×1**、全程无 255 ⇒ **五档 6/5/4/3/2 全档 golden 实证**，§39/§41 覆盖边界结案。
  golden 仍由原盘原生 6502 跑出（poke=实验条件非手绘）；引擎零改动，smoke 037d707d 零漂移。详见 §7.28、
  `workshop/evidence/p49_k5tiers_1218/`、HANDOFF §43。
