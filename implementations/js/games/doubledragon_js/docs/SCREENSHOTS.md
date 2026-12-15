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

当前这张＝`tape_play_l4` 第 **16038** 帧（关卡 4 工业段，敌人腾空未落地那一拍）。换掉上一张 `tape_play_l12` 第 3388 帧，理由只有一条：上一张的构图会被读成玩家被打倒，玩家在左缘，场中站着一名同色系敌人，旁边躺着一具躯体。

帧号来自带子重放加量具现算，不是人眼挑图。三段账如下。

**一、接触帧（逐帧现读）**：输入 f15995-98 `B+Left+Right`、f16002-05 `B+Left`、f16006 `B+Right`。槽 2 的动画路由索引 `$43,2` 在 f16004 还是 `0x7f`（屏号 0，尚未进玩家这一屏），f16005 变 `0x9e`、屏号转 1、像元 20，玩家像元 16，间距 4 像元。`0x7f → 0x9e` 与上一张配图那条被击中的索引转换同一条，这次落在按着 B 的那一帧上，且敌人贴着玩家。此后该槽像元 20→23→27→31→34→38→41→44（f16005…16020 采样）一路远离，到 f16040 停在 79。玩家 `$43,0` 在 f16002…16012（偶帧采样）是 `0xd0`，f16018…16032 是 `0xad`。f16016-20 那次 `A`（拳）在敌人腾空 11 帧之后，不是这次击倒的来路。

**二、静止段（`--down` 档）**：在 `tape_play_l4` 带 0..25000 上扫干净倒地构图，判据＝躯体槽 14 帧索引不变且位移 ≤1 像元＋离玩家 10..50 像元同屏＋其余占用槽离玩家 >70 像元＋玩家像元 40..210＋纵深带 `|Δy24|≤1500`＋静止段前 20 帧内走过 ≥6 像元＋静止段前 60 帧内踢证人。该带唯一命中 f16059（槽 2，玩家像元 41，躯体像元 79，间距 38，索引 `0xa6`，`Δy24=+7`，踢证人 f16005），就是上面那一脚的落点段。索引族：`0x9e`（腾空，f16005…16038）→ `0x19`（f16040）→ `0x26`（f16042）→ `0xa6`（f16044 起静止到 f16064 以后）。玩家像元在这段里 16→43，24 位纵坐标恒为 18176，与躯体的 18183 差 7，同一纵深行。本图取腾空相位 f16038，比静止段那次命中早 21 帧。

**三、归属（`tools/shot_slot_id.js` 逐槽消隐探针）**：探针要落在第 `帧−3` 帧（`--timing=lag --lag=3`）。OAM 影子是滞后快照，同帧写 RAM 对本帧零差分；上一批用 `--poke` 做同帧消隐，"改了屏号画面没少人"就是踩了这条。f16038 现测：抹 `$3c,0`，左边站着的人消失；抹 `$3c,2`，腾空那具消失（OAM 项 46 至 52 的 Y 从 119..134 变 240，X 各退 6）。该帧整幅只有 18 个可见 OAM 项，分属这两簇（玩家 11 项，敌人 7 项），画面里没有第三个角色，HUD 上 P2 是 `×0`（不在场）。

同一条 `--down` 判据换带重跑的命中数，记下来免得后人以为中屏干净倒地帧很多：`tape_play_l4` 带 0..25000 命中 1（本图这一条）；`tape_bot6` 带 0..90000 命中 0；`tape_play_l8` 带 0..100000 命中 1，但那具的索引是 `0x81`，是站着发呆的敌人，不是倒地。"静止"必须再读索引族才能定性。

复算：

```bash
cd workshop
# 接触帧与索引族：--quick 只跑一遍重放，出图行打印逐槽 屏号/X像元/24位纵坐标/动画索引
node tools/shot_knockdown.js --quick --tape=tapes/tape_play_l4.json --frames=16009 \
     --dump=16003,16004,16005,16006,16007,16008 --outdir=/tmp/pin
# 静止段判据（一遍整带重放，25000 帧约 4 分钟）
node tools/shot_knockdown.js --down --tape=tapes/tape_play_l4.json --frames=25000 \
     --nearlo=10 --nearhi=50 --far=70 --pxlo=40 --pxhi=210 --dy24=1500 \
     --kickw=60 --nopstill --step=6 --maxev=14 --outdir=/tmp/dv
# 逐槽消隐探针：--timing=lag 必带，lag 缺省 3
node tools/shot_slot_id.js --tape=tapes/tape_play_l4.json --frames=16042 --frame=16038 \
     --slots=0,2 --field=3c --timing=lag --lag=3 --outdir=/tmp/sid
# 出正式图：同帧两次独立重放（--frames=16039 与 16065）逐字节相同，md5 8e377c3e…
node tools/shot_knockdown.js --quick --tape=tapes/tape_play_l4.json --frames=16039 \
     --dump=16036,16038 --outdir=/tmp/shot
```

本图不证明：不命名 `R-MOVE-2`／`R-MOVE-3`，不接 `Game::tick()`；命中判定的内部条件仍无证人，上面钉住的是"按 B 的那一帧该槽换击中索引、随后被推开 59 像元"这条相关；观测带（`tape_play_l4` 前 25000 帧）不外推到其它关卡与其它带。

`--poke=帧:地址:值` 是 `shot_knockdown.js` 里的旧探针，时机在 `m.frame()` 之后，只影响下一帧，所以拿它做同帧消隐不可判读；归属改用 `tools/shot_slot_id.js` 的 `--timing=lag`。已发表配图一律取不带 `--poke` 的那一遍。`docs/fight1.png` 与旧首页大图同物（md5 `1517dca0…`），属第 1 节浏览器路线的图集件，本批未动。

### 通道序（出图前先定的一件事）
`boards/dd2/video.js` 的 `NTSC` 表与 jsnes 的调色板都是字面 `0xRRGGBB`；而 `index.html` 的 `render()` 把帧缓冲
直接写进画布的 `Uint32Array`（`u[i]=buf[i]|0xff000000`），jsnes 自带 `Display` 也是 `buf32[i]=0xff000000|buffer[i]`
（注释自称 "NES BGR"）——小端下这等于把 R、B 交换。本仓库四张已发表配图与在线试玩页都是页面口径，
工具默认跟页面（`--rgb` 才按调色板字面出图），新首页图沿用页面口径以免和其余配图对不上。
是否把 `index.html` 的通道序改成调色板字面并重拍 `{title,menu,intro,fight1}.png`，另案。
