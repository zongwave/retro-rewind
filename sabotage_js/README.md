# Sabotage（Apple II, 1981）· JS 复刻 — 🚧 规划中

[On-Line Systems 1981](https://6502disassembly.com/a2-sabotage/) 的俯视导弹防御射击游戏。本项目目标是按本仓库 [双截龙 II](../doubledragon_js/README.md) 的同一标准做**纯 JS 复刻**：运行时零 ROM 代码，逐帧对拍 golden。

## 可行性（已评审，结论：可行）

- **有全量人工注释反汇编清单**（SourceGen / Andy McFadden）：≈3,408 条指令（7.4KB）、207 个全局标签、约 70-90 个例程——只有双截龙 II 的 1/8.5。
- **硬件面极窄**：全程序仅 11 个 `$C0xx` 软开关（键盘/SPKR/显示开关/按键摇杆）；图形 = hi-res page1 XOR 绘制 + 7 位移精灵 + 像素 AND 碰撞。**零 DOS、零磁盘 I/O**——预载 RAM 后跳 `$4000` 即可运行。
- **拷贝保护可整体删除**：其"屏幕洞"递推校验在干净仿真下永不触发，JS 实现无需保留。
- 详见 [`docs/FEASIBILITY.md`](docs/FEASIBILITY.md)（含地址分区表、软开关清单、CP 机理、golden 选型实测）。

## 拟用路线

复用自研 NMOS 6502 核 + 新写薄 Apple II 总线；golden 用 [whscullin/apple2js](https://github.com/whscullin/apple2js)（MIT，周期精确）比对原始字节流 + SPKR 事件流。施工 = 双截龙同款：仿真基线 → 编译层抹零 → 长带 fuzz → 按清单建语义模式层（Idiom Layer）→ 数据构建期抽取。估 8-12 批。

## 版权卫生

游戏 ©1981 法人作品：**镜像/二进制不入库**，美术/数据仅构建期抽取；McFadden 清单无开源许可，本项目只采纳其事实结论，不转载原文。

## 状态

- [x] 可行性评审（2026-12-03）
- [ ] apple2js golden 基线与薄总线
- [ ] 编译层 + 对拍管线
- [ ] 语义模式层与玩法验收
