# 游戏驿站 · Game Hub

浏览器游戏合集，全部为自包含页面（内嵌 CSS/JS 或自带本地引擎，无 CDN 依赖、无构建），静态服务器直接托管。

## 游戏一览

<table>
<tr>
<td width="50%" align="center">
  <a href="doubledragon_js/"><img src="docs/games/dd2.png" width="360" alt="双截龙 II JS 复刻"></a><br>
  <b><a href="doubledragon_js/">双截龙 II · JS 复刻</a></b><br>
  <sub>纯 JS 精细复刻（非模拟器壳）：原 ROM 逻辑逐指令编译为 JS、美术/数据离线抽取，运行时零 ROM 代码；<br>像素动画/三连拳/踢/肘/空中飞踢、顿帧击退、三层视差、刀鞭枪、6 敌 4 关、双人，多段演示逐帧对拍 0px。</sub>
</td>
<td width="50%" align="center">
  <a href="contra/_mini.html"><img src="docs/games/contra_mini.png" width="360" alt="魂斗罗 JS 复刻"></a><br>
  <b><a href="contra/_mini.html">魂斗罗 · Contra</a></b><br>
  <sub>JS 自绘复刻（canvas 版 <code>_mini.html</code>）：横版闯关、跳/卧/斜射、S/M/F/R 武器切换、3 命、每关 BOSS；<br>另有 jsnes 真机模式入口。</sub>
</td>
</tr>
<tr>
<td align="center">
  <a href="tank/"><img src="docs/games/tank.png" width="360" alt="坦克大决战"></a><br>
  <b><a href="tank/">坦克大决战</a></b><br>
  <sub>经典 Battle City：保护鹰徽基地、全歼敌军，5 关、4 种敌机、6 类道具。</sub>
</td>
<td align="center">
  <a href="mario/"><img src="docs/games/mario.png" width="360" alt="超级玛丽"></a><br>
  <b><a href="mario/">超级玛丽</a></b><br>
  <sub>NES《Super Mario Bros (World)》真机模拟（jsnes），双人触屏。</sub>
</td>
</tr>
<tr>
<td align="center">
  <a href="sunsetriders/"><img src="docs/games/sunsetriders.png" width="360" alt="日落骑士"></a><br>
  <b><a href="sunsetriders/">日落骑士</a></b><br>
  <sub>SNES《Sunset Riders (US)》真机模拟（EmulatorJS），横版西部射击。</sub>
</td>
<td align="center">
  <a href="salamander/"><img src="docs/games/salamander.png" width="360" alt="沙罗曼蛇"></a><br>
  <b><a href="salamander/">沙罗曼蛇</a></b><br>
  <sub>横版卷轴射击：火力/护盾升级、弹幕、3 关 BOSS。</sub>
</td>
</tr>
<tr>
<td align="center">
  <a href="bubblefighter/"><img src="docs/games/bubblefighter.png" width="360" alt="泡泡堂"></a><br>
  <b><a href="bubblefighter/">泡泡堂</a></b><br>
  <sub>放泡泡困炸敌人清场，道具提速/加范围/加连炸，多关递增难度。</sub>
</td>
<td align="center">
  <a href="tetris/"><img src="docs/games/tetris.png" width="360" alt="俄罗斯方块"></a><br>
  <b><a href="tetris/">俄罗斯方块</a></b><br>
  <sub>经典 10×20 消行，7-bag、暂存/预览、等级提速、软/硬降。</sub>
</td>
</tr>
<tr>
<td align="center">
  <a href="gomoku/"><img src="docs/games/gomoku.png" width="360" alt="五子棋"></a><br>
  <b><a href="gomoku/">五子棋</a></b><br>
  <sub>15×15 经典五子棋，双人 / 人机对战、悔棋、连珠高亮、战绩存档。</sub>
</td>
<td align="center">
  <a href="2048/"><img src="docs/games/2048.png" width="360" alt="2048"></a><br>
  <b><a href="2048/">2048</a></b><br>
  <sub>滑动合并数字，相同翻倍冲刺 2048，可撤销、最高分。</sub>
</td>
</tr>
<tr>
<td align="center">
  <a href="flappy/"><img src="docs/games/flappy.png" width="360" alt="像素鸟"></a><br>
  <b><a href="flappy/">像素鸟</a></b><br>
  <sub>Flappy Bird 夜间像素版，重力/扇翅物理、无尽水管、最高分。</sub>
</td>
<td align="center">
  <a href="snake/"><img src="docs/games/snake.png" width="360" alt="贪吃蛇"></a><br>
  <b><a href="snake/">贪吃蛇</a></b><br>
  <sub>经典贪吃蛇，记最高分与最长身长。</sub>
</td>
</tr>
<tr>
<td align="center">
  <a href="sudoku/"><img src="docs/games/sudoku.png" width="360" alt="数独"></a><br>
  <b><a href="sudoku/">数独</a></b><br>
  <sub>9×9 数独，四档难度、唯一解、笔记/提示/求解演示、自动存档。</sub>
</td>
<td align="center"></td>
</tr>
</table>

## 规划中 · Apple II 复刻线 🚧

<table>
<tr>
<td width="50%">
  <b><a href="sabotage_js/README.md">Sabotage（Apple II, 1981）· JS 复刻</a></b><br>
  <sub>俯视导弹防御射击。已有全量人工注释反汇编清单（≈3.4K 指令，双截龙的 1/8.5），硬件面仅 11 个软开关、零磁盘 I/O；可行性已评审通过（<a href="sabotage_js/docs/FEASIBILITY.md">报告</a>），拟复用自研 6502 核 + apple2js golden 对拍。待开工。</sub>
</td>
<td width="50%">
  <b><a href="swashbuckler_js/README.md">Swashbuckler（Apple II, 19xx）· 语义重建</a></b><br>
  <sub>剑斗游戏。唯一已知镜像为半破 PO 转储（无 boot/目录，无 golden 可对拍）⇒ 定位为基于残存明文数据（Applesoft 引导链 + 说明书 + ~368 个 HGR 图形扇）的玩法级重制。取证已完成（<a href="swashbuckler_js/docs/ANALYSIS.md">报告</a>），待开工。</sub>
</td>
</tr>
</table>

## 运行
```bash
./serve.sh start     # 启动本地服务（目录即 games/ 根）
./serve.sh status
./serve.sh stop
# 换端口: GAMES_PORT=8081 ./serve.sh start
```

## 测试
- `sudoku/_tests/`：`node _coretest.js && node _smoke2.js && node _smoke3.js`（node 无头）
- `tank/_tests/`：`node _maptest.js` + `node _smoke.js` `node _combat.js`（puppeteer 无头，需本地服务）
- `flappy/_tests/`、`tetris/_tests/`、`gomoku/_tests/`：`node _smoke.js`（puppeteer 无头）
- `doubledragon_js/workshop/`：自研 6502/MMC3/2C02/APU + 编译产物逐帧对拍闸门（xcheck / compile_diff / fuzz 等）
- puppeteer 依赖复用 `../_tools/headless/node_modules`，运行前设 `NODE_PATH`。

## 说明
- 数据（最高分/进度）仅存访问者浏览器 localStorage。
- **双截龙 II JS 复刻**（[`doubledragon_js/`](doubledragon_js/README.md)）：开发期用 da65 反汇编原 ROM，将 CPU 逻辑逐指令编译为 JS 函数、美术/数据抽成资产表；运行时不加载、不执行任何 ROM 代码，并以「从生成表重建的原 ROM 经 jsnes 运行」作 oracle 逐帧对拍。详见其 README 与 `workshop/`。
- **魂斗罗**（[`contra/`](contra/)）：`_mini.html` 为 JS 自绘复刻版；主页面另有真机模式（按 [vermiceli/nes-contra-us](https://github.com/vermiceli/nes-contra-us) 用 cc65 汇编出与原版字节一致的 ROM 后经 jsnes 运行）。
- 各图均为本站页面实际运行截图。
