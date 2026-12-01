# 数独 Sudoku — 浏览器版

自包含单页游戏（HTML + 内嵌 CSS/JS，无依赖、无构建），前端生成/求解。
部署地址：本地静态托管 `/sudoku/`

## 功能
- 四档难度：简单(36空) / 中等(46) / 困难(54) / 专家(56~60)，**唯一解**保证
- 笔记(铅笔)模式、数字键盘、擦除；错误高亮(可关)、错误计数、计时器
- 撤销/重做（含笔记状态）、提示（填正确值）、自动求解动画演示
- 完成判定 + 单局最佳成绩记录（localStorage）
- 进度**即时自动存档**，刷新/关页可"继续"恢复
- 键盘：方向键移动、1~9 输入、0/Delete/Backspace 擦除、P 笔记、H 提示、U/R 撤销/重做、N 新游戏

## 运行
```bash
./serve.sh start     # 启动服务
./serve.sh status    # 查看状态
./serve.sh stop      # 停止
# 换端口: SUDOKU_PORT=8091 ./serve.sh start
```

## 测试（node 无头冒烟，位于 _tests/）
- `_coretest.js` — 终盘合法性 / 唯一解 / 各难度空位 / 求解对拍
- `_smoke2.js` — UI 交互：选定/笔记/撤销/重做/擦除/提示/检查，四难度
- `_smoke3.js` — 完整通关判定 + 落子即时存档 + 刷新恢复 + 恢复后通关
```bash
cd _tests && node _coretest.js && node _smoke2.js && node _smoke3.js
```

## 说明
- 数据（进度/最佳成绩）仅存于访问者本机浏览器 localStorage
- 同一盘面随机挖洞可能因唯一解约束略低于理论空位（专家最多约 59）
- 2026-11-30 由 flash-next 部署于 .30(huangshan)
