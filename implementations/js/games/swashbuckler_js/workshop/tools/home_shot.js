// home_shot.js — README 首页 Swashbuckler 宣传拼图生成器
//   左 = 标题页 HGR 静态渲染（gen/assets.gen.js 真盘面）
//   右 = 实战战斗帧（bot seed 7 @ FRAME）
//   FRAME=2262（2026-12-15 用户指令：右帧换成“左右两侧都有敌人进攻”）
//     玩家居中待机（$E8=0x08 IDLE_R，ed=20 正中），右人形 0x11 起手 @28 + 左人形 0x19 逼近 @12，
//     双距 8=8 完全对称、双敌存活（$00E9/$09CD bit6=0）、无特效/低位生物/死亡定格。
//     注：P26 后 r0B43 补全钳位使旧 f7818 帧态漂移成“双敌已被击杀(尸体)”，重扫当前引擎最对称
//     双翼帧 f2262（score=0 首选），选帧依据见 f2262 校验。
//   依赖 gen/*.gen.js 与 js/game.js；ROOT 由硬编码 Windows 绝对路径改为 __dirname 相对解析（Linux/Win 通用）。
const fs = require('fs');
const zlib = require('zlib');
const path = require('path');
const SW_ROOT = path.resolve(__dirname, '..', '..');            // workshop/tools → swashbuckler_js/
const REPO_ROOT = path.resolve(__dirname, '..', '..', '..', '..', '..', '..');  // → retro-rewind 仓库根
const Swash = require(path.join(SW_ROOT, 'js', 'game.js'));
const ASSETS = require(path.join(SW_ROOT, 'gen', 'assets.gen.js'));
const FRAME = 2263;            // 播放步数（scan 帧号 2262 = 第 2263 步后状态，同 scan2 差 1 口径；bot seed7 = 双翼夹击最对称帧）
function crc32(b) { const t = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } let r = 0xffffffff; for (const x of b) r = t[(r ^ x) & 255] ^ (r >>> 8); return (r ^ 0xffffffff) >>> 0; }
function chunk(type, data) { const l = Buffer.alloc(4); l.writeUInt32BE(data.length); const td = Buffer.concat([Buffer.from(type, 'ascii'), data]); const c = Buffer.alloc(4); c.writeUInt32BE(crc32(td)); return Buffer.concat([l, td, c]); }
function writePng(file, rgb, w, h) {
  const raw = Buffer.alloc(h * (w * 3 + 1));
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; for (let x = 0; x < w * 3; x++) raw[y * (w * 3 + 1) + 1 + x] = rgb[y * w * 3 + x]; }
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 2;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
}
const W = Swash.W, H = Swash.H, gap = 8;
const rgb = Buffer.alloc(W * (H * 2 + gap) * 3, 18);
const buf = new Uint8ClampedArray(W * H * 4);
function blit(tileX, tileY) {   // 把 buf 画到拼图 (tileX, tileY) 左上角
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const d = ((tileY + y) * (W * 2 + gap) + (tileX + x)) * 3, s = (y * W + x) * 4;
    rgb[d] = buf[s]; rgb[d + 1] = buf[s + 1]; rgb[d + 2] = buf[s + 2];
  }
}
const w1 = Swash.makeWorld(1); w1.assets = ASSETS; w1.state = 'title';
Swash.render(w1, buf);
blit(0, 0);
const script = Swash.botRun(7, FRAME);
const w2 = Swash.makeWorld(7);
for (let f = 0; f < FRAME; f++) Swash.step(w2, script[f]);
Swash.render(w2, buf);
blit(W + gap, 0);
writePng(path.join(REPO_ROOT, 'docs', 'games', 'swashbuckler.png'), rgb, W * 2 + gap, H);
console.log('wrote docs/games/swashbuckler.png (horizontal)', (W * 2 + gap) + 'x' + H, 'frame=' + FRAME);
