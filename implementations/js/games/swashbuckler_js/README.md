# Swashbuckler（Apple II, 19xx）· 语义重建 — ✅ 可玩原型（真实标题页美术已接入）

一款剑斗游戏的 Apple II 磁盘镜像（planetemu 存档，`(19xx)(-)` 匿名）。**本项目定位为语义重建 / gameplay reconstruction：基于残存明文软件数据重建玩法**，而非字节级复刻。

## 为什么不是字节级复刻

唯一已知镜像是一张**半破的 nibble→PO 转储**（残缺盘，非加密盘）：无 DOS 3.3 卷标志、VTOC 目录碎片左移 11 字节且文件名 bit7 被剥、T13/T25 逐字节重复、整条磁道全零——**无 boot、无合法目录，AppleWin/MAME 挂载必失败 ⇒ 没有可运行的 golden 可对拍**。详见 [`docs/ANALYSIS.md`](docs/ANALYSIS.md)。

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

若日后换网找到明文原盘（archive.org/IFCC 待溯源，见 ANALYSIS §3 待办），则升级为 [双截龙](../doubledragon_js/README.md) 同款编译层+对拍管线（Apple II 无 PPU/bank，对拍比 NES 更简单）。

## 版权卫生

原 `.po` 盘镜像与解码产物**不入本仓库**；入库的仅限分析报告与玩法规格。

## 状态

- [x] 镜像取证与保护类型判定（2026-12-03，[`docs/ANALYSIS.md`](docs/ANALYSIS.md) · [`docs/sector_map.txt`](docs/sector_map.txt) · [`docs/strings.txt`](docs/strings.txt)）
- [x] HGR 页拼装序恢复与图形资产解码（2026-12-09：标题页＝扇区 112–143 线性 + bit0=左，无重排；`gen/assets.gen.js` 为构建期派生资产；全盘扫描证实标题页是唯一位图页，实机画面为程序化绘制）
- [x] 玩法规格定稿（2026-12-10 P9：原机动态取证 → [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §7「玩法铁证」，规则表逐条带 6502 地址；旧的 P6 推断口径已作废）
- [x] JS 重制引擎与原型（`index.html` 直接可玩；2026-12-10 起引擎改为 ML 口径，`_tests/_smoke.js` 基线 `score=14 kills=14 rounds=1 hash=b9780fa8`（P12 盘内真表），`_tests/_flowsim.js` 16 组规则断言、`workshop/tools/_browsim.js` 浏览器路径集成自检）
- [x] 真实精灵渲染（2026-12-10 P10：`$1700` 指针表 36 pose 按 4 字节头口径提取 → `gen/sprites.gen.js`，OR 叠加绘制与真帧像素级对照 100% 覆盖，见 [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §8）
- [x] 音效（2026-12-11 P16：`tone()` 挂可选 `onTone` 钩子 + WebAudio 合成 $C030 扬声器 BELL（击杀/被刺 5×+2×），首次手势解锁；不复改时序/确定性，见 [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §7.21）
- [x] 命中/倒地呈现（2026-12-14 P19）：修复网页版「刺中没刺中看不出来、敌人倒地时机莫名」——命中当 tick 保留玩家刺姿 2 tick + 剑尖火花 3 tick（白→琥珀→暗绿），人形击杀额外画 8 tick 倒地残影（DEAD1 白/绿 → DEAD2 暗绿）；删除与 pose 位图重复的旧剑尖提示线。纯 render 层，不改 z/时序/计分/hitLog/确定性，见 [`docs/P8_DYNAMIC.md`](docs/P8_DYNAMIC.md) §7.23；新增 `_tests/_fx.js` 专项回归。P19b 追加：偶数分/双开时新敌人会立即占位，同侧尸体残影必须撤掉；若新活体暂时继承 DEAD 姿态，渲染层用起手姿态顶替，避免「尸体站起来」的错觉（仍是纯 render 层）。
- [x] 反射式 bot 自动操控（2026-12-11）：修复 `botKey` 自杀 bug——贴右墙等低位生物在 x=$21 出生（贴脸距离 5 当帧被刺），且刺距内人形被忽略会让对手贴到 d<4 起手必死；改为「低位生物先防后杀 + 刺距人形近 J 远 L + 逼近不贴墙」。峰值追踪复查曾发现每整局仍花 +1 奖励命一次（f≈5804，4→3）：$08DE 在步进段当帧翻 R_WIND($11) 并贴近，THRUST_R($0A) 撞 r1281 d<6=必死——已补钉为右人形 d<=6 用 J'($0C)（r1333 格挡顶开、d<=5 仍由 $1167 送走非起手人形）、d>=7 才用 L'($0A) 击杀，长跑真正零掉命（含奖励命 lives=4）。`index.html` 新增 AUTO 按钮一键启用 bot 自动游玩（全程测试操控映射）；`_tests/_bot.js` 升级为硬断言：9 seed×12000 帧零掉命（含 4→3）、score==kills=256；smoke 基线 `score=14 kills=14 rounds=1 hash=b9780fa8` 不变
