# 游戏驿站 · Game Hub

浏览器游戏合集（可选 数独 / 坦克大决战 / 像素鸟）。全部为自包含单页 HTML（内嵌 CSS/JS，无依赖、无构建），静态服务器直接托管。

| 游戏 | 路径 | 说明 |
|------|------|------|
| 数独 | `/sudoku/` | 9×9 数独，四档难度、唯一解、笔记/提示/求解演示、自动存档 |
| 坦克大决战 | `/tank/` | 经典 Battle City：保护鹰徽基地、全歼敌军，5 关、4 种敌机、6 类道具 |
| 像素鸟 | `/flappy/` | Flappy Bird 夜间像素版，重力/扇翅物理、无尽水管、最高分 |
| 俄罗斯方块 | `/tetris/` | 经典 10×20 消行，7-bag、暂存/预览、等级提速、软/硬降 |
| 五子棋 | `/gomoku/` | 15×15 经典五子棋，双人 / 人机对战、悔棋、连珠高亮、战绩存档 |
| 2048 | `/2048/` | 滑动合并数字，相同翻倍冲刺 2048，可撤销、最高分 |
| 沙罗曼蛇 | `/salamander/` | 横版卷轴射击：火力/护盾升级、弹幕、3 关 BOSS |
| 超级玛丽 | `/mario/` | **真·超级玛丽（NES《Super Mario Bros》(World) ROM 模拟）**：jsnes 模拟原版，双人触屏 |
| 双截龙 | `/doubledragon/` | **真·双截龙II（NES《The Revenge》ROM 模拟，MMC3）**：jsnes 模拟，双人同屏 |
| 泡泡堂 | `/bubblefighter/` | 放泡泡困炸敌人清场，道具提速/加范围/加连炸，多关递增难度 |
| 魂斗罗 | `/contra/` | **真·魂斗罗（美版 NES ROM 模拟）**：cc65 反汇编编译 sha512 一致 ROM，jsnes 模拟 |
| 贪吃蛇 | `/snake/` | 经典贪吃蛇，记最高分与最长身长 |
| 双截龙 II · JS | `/doubledragon_js/` | **纯 JS 精细复刻**（依据 NES ROM 反汇编分析，非模拟器壳）：像素动画/三连拳/踢/肘/空中飞踢、顿帧+击退+出招霸体、三层视差场景、刀鞭枪、6 敌、4 关、Willy、双人 |

## 运行
```bash
./serve.sh start     # 启动本地服务（目录即 games/ 根）
./serve.sh status
./serve.sh stop
# 换端口: GAMES_PORT=8081 ./serve.sh start
```

## 测试
三个子游戏各自带 `_tests/`：
- `sudoku/_tests/`：`node _coretest.js && node _smoke2.js && node _smoke3.js`（node 无头）
- `tank/_tests/`：`node _maptest.js`（关卡图元校验）+ `node _smoke.js` `node _combat.js`（puppeteer 无头，需本地服务已启动）
- `flappy/_tests/`：`node _smoke.js`（puppeteer 无头）
- `tetris/_tests/`：`node _smoke.js`（puppeteer 无头：消行计分/旋转/暂存/堆叠/结束）
- `gomoku/_tests/`：`node _smoke.js`（puppeteer 无头：胜负判定/悔棋/人机应手）
- puppeteer 依赖复用 `../_tools/headless/node_modules`，运行前设 `NODE_PATH`。

## 说明
- 数据（最高分/进度）仅存访问者浏览器 localStorage
- 2026-11-30 由 flash-next 部署于 .30(huangshan)

## 参考与重写说明（魂斗罗 / 双截龙）
- **魂斗罗** `/contra/`：**真机模式**（推荐）——按 [vermiceli/nes-contra-us](https://github.com/vermiceli/nes-contra-us) 官方流程，
  用 cc65 将反汇编编译出与原版字节一致的 `contra.nes`（sha512 校验通过），经 jsnes 在浏览器模拟（`games/contra/`）。
  旧的自绘实现保留在 `games/contra/_mini.html`。详见 `_tools/nes-contra-us/ANALYSIS.md`。
- **双截龙 II** `/doubledragon/`：参考 [commercial-game-sources/double_dragon_ii](https://github.com/commercial-game-sources/double_dragon_ii)（PC/DOS 源码）
  的反派设定(williams/roper/linda/abobo/captain/大Boss Willy)、武器(刀/鞭/枪)、招式(拳/踢/膝/肘/飞踢)、
  关卡节奏，**从零重写**，非原程序运行。
- 两作均为本仓库自实现代码，原仓库仅作机制/设定的参考资料（本地克隆于 `_tools/`）。
- **JS 自主复刻版** `/doubledragon_js/`：用 `da65` 对 NES 双截龙II 原版 ROM 反汇编（见 `_tools/dd2-disasm/`，
  含 ANALYSIS.md），按分析出的机制（双人/拳踢肘膝/刀鞭枪/六敌/四关/HUD）用纯 JS 实现；记录键 ddjs.hi / ddjs.stage。

> **超级玛丽**：本页直接运行 NES SMB(World) 原版 ROM。`Warsen/SuperMarioBros-C` 是该 NES 反汇编(SMBDis)的 C/C++ 翻译，运行时也必须提供原版 ROM(PRG0) 取 CHR 画面——与本站/`mario/` 同源。分析见 `_tools/smb-c/ANALYSIS.md`。

> **NES 真机页的双人触屏**：`/contra/` 与 `/doubledragon/` 两页均内置「🎮 触屏手柄」——P1/P2 两组触屏键，映射进 1P/2P 手柄，支持平板双人同屏或触屏单机；键盘仍可全程使用。<br>实测键位（按试玩校准）：魂斗罗 **X=跳、Z=射击**（P2 小键盘 7=跳/9=射击）；双截龙II **X=拳、Z=踢**（跳跃键待用户确认）。
