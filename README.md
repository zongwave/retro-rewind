# 游戏驿站 · Game Hub

浏览器复刻游戏合集，自包含页面（内嵌 CSS/JS，无 CDN 依赖、无构建），静态服务器直接托管。

## 双截龙 II · JS 复刻

<div align="center">
  <a href="doubledragon_js/"><img src="docs/games/dd2.png" width="480" alt="双截龙 II JS 复刻"></a>
</div>

**[▶ 进入游戏](doubledragon_js/)** ｜ [README](doubledragon_js/README.md)

纯 JS 精细复刻（非模拟器壳）：原 ROM 的 CPU 逻辑逐指令编译为 JS 函数（操作数是字面量）、美术/数据离线抽取成资产表，**运行时不加载、不执行任何 ROM 代码**；在此之上叠加**语义模式层（Idiom Layer）**——把对拍验证过的机器码模式表达为可读命名的 JS routine。像素动画/三连拳/踢/肘/空中飞踢、顿帧击退、三层视差、刀鞭枪、6 敌 4 关、双人；多段演示与「从生成表重建的原 ROM 经 jsnes 运行」逐帧逐像素对拍 0px。开发期取证/对拍闸门见 [`doubledragon_js/workshop/`](doubledragon_js/workshop/README.md)。

## 规划中 · Apple II 复刻线 🚧

<table>
<tr>
<td width="50%">
  <b><a href="sabotage_js/README.md">Sabotage（Apple II, 1981）· JS 复刻</a></b><br>
  <sub>俯视导弹防御射击。已有全量人工注释反汇编清单（≈3.4K 指令，双截龙的 1/8.5），硬件面仅 11 个软开关、零磁盘 I/O；可行性已评审通过（<a href="sabotage_js/docs/FEASIBILITY.md">报告</a>），拟复用自研 6502 核 + apple2js golden 对拍。待开工。</sub>
</td>
<td width="50%">
  <b><a href="swashbuckler_js/README.md">Swashbuckler（Apple II, 19xx）· 语义重建</a></b><br>
  <sub>剑斗游戏。唯一已知镜像为半破 PO 转储（无 boot/目录，无 golden 可对拍）⇒ 定位为基于残存明文数据（Applesoft 引导链 + 说明书 + ~368 个 HGR 图形扇）的玩法级重制（gameplay reconstruction）。取证已完成（<a href="swashbuckler_js/docs/ANALYSIS.md">报告</a>），待开工。</sub>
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
- `doubledragon_js/workshop/`：自研 6502/MMC3/2C02/APU + 编译产物逐帧对拍闸门（xcheck / compile_diff / routine_equiv / fuzz 等，判据见其 README「验收判据」）

## 说明
- 数据（最高分/进度）仅存访问者浏览器 localStorage。
- **零 ROM 铁令**：复刻游戏运行时不得加载/执行任何 ROM 镜像（任何套壳均不算复刻）；美术/数据资产允许**构建期**从原 ROM 抽取为 JS 表，仓库内以生成表 + `workshop/tools/rom_image.js` 重建校验（md5 强校验），`.nes` 文件本身不入库。
- 早期自研小游戏（魂斗罗/坦克/沙罗曼蛇/数独/2048 等）已整体归档至 [`archive/`](archive/)，不再维护、不在本页介绍；localStorage 记录不受影响。
