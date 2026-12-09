# 游戏截图与查看方法

复刻页面的截图全部在**无头浏览器里真跑 JS 复刻代码**产出，不经过 ROM。

## 1. 截图：headless Chromium + puppeteer
- 静态服务器起本仓库（`tools/serve.sh`，本地端口如 8391）。
- puppeteer（共享安装在 `src/_tools/headless/node_modules`）以 playwright 自带
  chromium 可执行文件（`~/.cache/ms-playwright/chromium-*/chrome-linux-arm64/chrome`）
  加载 `doubledragon_js/index.html`。
- `page.keyboard.down("Enter")` / `page.click("#btnStart")` 推进游戏
  （标题→开局→移动→打斗），每步等待数秒让帧跑出来，`page.screenshot()` 落 PNG。
- 参考脚本：`/tmp/chk_shot.js`；README 配图 `docs/{title,menu,intro,fight1}.png` 即此产物。

## 2. 深看：直接读 PPU 状态重绘图元
页面暴露 `window.__nes`。`page.evaluate` 内可读：
- `ppu.spriteMem`（OAM 64 项）、`ppu.ptTile`（CHR 图块像素）、`ppu.palColors`（调色板）。

在离屏 canvas 上按精灵翻转位/调色板手工重绘单个精灵簇，`toDataURL('image/png')`
导出。`/tmp/cap_phases.js` 按 OAM 图块签名给每个动画相位单独出 sprite sheet
（附脚底 Y），用于逐个核对敌人/相位。

## 3. 查看：缩图后 view_image，只作初筛
- PNG 先 `convert` 缩到长边 ≤768px，单请求 ≤2 张（图片随 history 每轮重发，token 贵）。
- 只用于目测初筛：黑屏/错位/NaN 色块/漏投影。
- **正确性判据不看图**：五带 machine_xcheck 与 jsnes 参考逐帧比 framebuffer
  （`frame buffer diff px: 0`），routine_equiv / IDIOM 闸门为数值对拍。
