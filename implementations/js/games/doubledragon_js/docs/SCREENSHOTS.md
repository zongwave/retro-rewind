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
- 仓库首页大图 `docs/games/dd2.png` 自本批起不走浏览器截图，改用第 4 节的方法产出。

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

## 4. 首页大图：零 ROM 语义运行时直接出图
量具 `workshop/tools/shot_knockdown.js`。以 `enableCompiled(..., {erase:true, idiom})` 起机——PRG 代码字节抹 `0xFF`，
不加载也不执行 ROM，只跑构建期生成的指令流与地道层例程（与发行 bundle 同一份实现、同一份 PPU 渲染器）；
重放 `workshop/tapes/*.json`，取 `ppu.snapshot()` 出 2× PNG（514×482，四周 1px 黑边）。

当前这张＝`tape_play_l12` 第 **3388** 帧。同段证据链由 `--kick` 档现算，不靠目测：

- f3346-3350 输入只有 `B`（踢），没有 `A`；
- f3348 槽 3 的动画路由索引 `$43,x` 由 `0x7f` 换 `0x9e`，前视 14 帧被推开 28 像元；
- 此后该槽索引 `0x9e → 0x19 → 0xa6`（倒地/起身一族），X 像元从 28 挪到 91；f3360-3364 那次 `A` 没引起任何索引变化；
- 站着的只有 P1（HUD 上 P2 `×0`，不在场），所以街面上仰倒的那具只能属于敌人槽。

复算：

```bash
cd workshop
# 选帧：整带扫「玩家按着 B ＋ 身边敌人当帧换索引 ＋ 前视被推开够远」，命中处出接触窗前后各几帧
node tools/shot_knockdown.js --kick --tape=tapes/tape_play_l12.json --frames=30000 \
     --kb2=5 --bwin=4 --look=14 --maxev=30 --outdir=/tmp/kk
# 出图：--quick 只跑一遍重放（跳过半带时间线）；出图行打印逐槽 屏号/X像元/24位纵坐标/动画索引
node tools/shot_knockdown.js --quick --tape=tapes/tape_play_l12.json --frames=3425 \
     --dump=3384,3386,3388,3390 --outdir=/tmp/shot
```

`--poke=帧:地址:值`（十六进制，可重复）是逐槽消隐探针：把某槽的屏号 `$80,x` 挪走，看画面上少掉哪个影像。
已发表配图一律取**不带** `--poke` 的那一遍。本批那次探针没给出可判读的结果（把槽 3 的屏号改成 `0xFF` 后
画面没少人），所以"地上那具＝槽 3"目前只有索引族与位移两条账撑着，靠的是上面第 4 条排除法。

### 通道序（出图前先定的一件事）
`boards/dd2/video.js` 的 `NTSC` 表与 jsnes 的调色板都是字面 `0xRRGGBB`；而 `index.html` 的 `render()` 把帧缓冲
直接写进画布的 `Uint32Array`（`u[i]=buf[i]|0xff000000`），jsnes 自带 `Display` 也是 `buf32[i]=0xff000000|buffer[i]`
（注释自称 "NES BGR"）——小端下这等于把 R、B 交换。本仓库四张已发表配图与在线试玩页都是页面口径，
工具默认跟页面（`--rgb` 才按调色板字面出图），新首页图沿用页面口径以免和其余配图对不上。
是否把 `index.html` 的通道序改成调色板字面并重拍 `{title,menu,intro,fight1}.png`，另案。
