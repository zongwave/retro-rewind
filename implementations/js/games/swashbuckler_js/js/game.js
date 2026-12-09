/* Swashbuckler — gameplay reconstruction prototype (route b, zero ROM).
 * 证据来源 (implementations/js/games/swashbuckler_js/docs/ANALYSIS.md, strings.txt):
 *   - 移动: A 左 / D 右 / S 转身
 *   - 刺击: 十字 J L / I M —— L=与你同高, M=低于你, I=高位, J=身后
 *   - 敌人: PIRATES / SAMARIS / DOGS / SNAKES / SPIDERS
 *   - HUD:  YOUR SCORE · HIGH SCORE TO DATE (0x33d8 / 0x33e8)
 *   - 片头: 1683 SPANISH MAIN · SHIP OF THE PIRATE CAPTAIN · "SO EN GARDE"
 * 本文件同时可 headless 运行做确定性自检: node js/game.js --headless [frames] [seed]
 * 离屏渲染到 RGBA 缓冲 (280x192, HGR 原生分辨率), 不依赖 DOM。
 */
'use strict';

const W = 280, H = 192;

// ---------- 像素精灵 (7px 列, '.'=off  '#'=on) ----------
const SPRITES = {
  // 剑客 (向右; 左向用镜像)
  idle: [
    '...#...',
    '...##..',
    '...##..',
    '..#.#..',
    '.#..#..',
    '#...#..',
    '##..###',
    '###..##',
    '..##...',
    '..#.#..',
    '..##...',
    '##....#',
  ],
  lunge: [
    '...##..',
    '...##..',
    '.#.##..',
    '####...',
    '..##...',
    '#.##...',
    '##.#...',
    '.##....',
    '...#...',
    '...#...',
    '...#...',
    '.......',
  ],
  // 海盗 (中高, 与你同高)
  pirate: [
    '...#...',
    '..###..',
    '..###..',
    '..##...',
    '.#.#...',
    '#..#.#.',
    '##...##',
    '.#..##.',
    '.#..#..',
    '.##....',
    '.#.#...',
    '.......',
  ],
  // 武士 SAMARIS (与你同高)
  samari: [
    '..#.#..',
    '..###..',
    '..##.#.',
    '..#....',
    '..###..',
    '....#..',
    '..##. #',
    '.###.##',
    '..##.#.',
    '..#....',
    '....#..',
    '.......',
  ].map(r => r.replace(/ /g, '.')),
  // 狗 (低位)
  dog: [
    '........',
    '.##...#.',
    '#..##..#',
    '#.######',
    '##..####',
    '.####...',
    '.#..#...',
    '..#..#..',
  ],
  // 蛇 (低位)
  snake: [
    '#........',
    '##.......',
    '.#.......',
    '...#....#',
    '....##.##',
    '.......##',
    '........#',
    '.........',
  ],
  // 蜘蛛 (高位)
  spider: [
    '#...#...#',
    '.##.#.##.',
    '#..###..#',
    '.##.#.##.',
    '#...#...#',
    '.........',
  ],
  // OGRE(推断剪影):右侧高举钉头棒
  ogre: [
    '.....###',
    '.....#.#',
    '..#..###',
    '.###....',
    '#####.#.',
    '#.###.#.',
    '..###.#.',
    '..#.#...',
    '..#.#...',
    '.##.##..',
    '.#...#..',
    '##...##.',
  ],
};
function normalize(def) {
  const rows = def.map(r => r.replace(/ /g, '.'));
  const h = rows.length, w = Math.max(...rows.map(r => r.length));
  const grid = [];
  for (let y = 0; y < h; y++) {
    grid[y] = [];
    for (let x = 0; x < w; x++) grid[y][x] = rows[y][x] === '#';
  }
  return { grid, w, h };
}
function mirror(grid) {
  return grid.map(row => row.slice().reverse());
}

// ---------- 状态 ----------
function makeWorld(seed) {
  return {
    frame: 0,
    rng: mulberry32(seed || 1),
    state: 'boot',
    bootChar: 0,              // boot | instr | title | playing | over (boot/instr=盘明文 HELLO 引导流程)
    score: 0,
    combo: 0,
    best: 0,
    player: { x: 140, y: 150, face: 1, moving: 0, cooldown: 0, anim: 0, swing: 0 },
    enemies: [],
    spawnTimer: 60,
    wave: 1,
    pendingKey: null,          // headless script input
    anyPress: false,           // 浏览器侧任一键/点击的一次性边沿(开局用)
    input: { left: false, right: false, turn: false, stabI: false, stabJ: false, stabL: false, stabM: false, key: '' },
    hitLog: [],                // deterministic record for verification
  };
}
function mulberry32(a) {
  return function () {
    a |= 0; a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
// 局间重启: 保留 best, 其余干净重来
function restart(world) {
  if (world.score > world.best) { world.best = world.score; writeBest(world.best); }
  world.score = 0;
  world.combo = 0;
  world.frame = 0;
  world.state = 'playing';
  world.wave = 1;
  world.spawnTimer = 60;
  world.enemies = [];
  world.hitLog = [];
  world.player = { x: 140, y: 150, face: 1, moving: 0, cooldown: 0, anim: 0, swing: 0 };
  world.input = { left: false, right: false, turn: false, stabI: false, stabJ: false, stabL: false, stabM: false, key: '' };
  world.lastInput = {};
}
const ENEMY_TYPES = [
  { name: 'PIRATE',  band: 'mid',  score: 100, sprite: 'pirate' },
  { name: 'SAMARI',  band: 'mid',  score: 200, sprite: 'samari' },
  { name: 'DOG',     band: 'low',  score: 100, sprite: 'dog' },
  { name: 'SNAKE',   band: 'low',  score: 100, sprite: 'snake' },
  { name: 'SPIDER',  band: 'high', score: 300, sprite: 'spider' },
  // OGRE(推断):钉头大棒巨人,仅证据=abandonware 评论(§A);盘明文无此文本。hp=3, wave>=3 才出场。
  { name: 'OGRE',    band: 'mid',  score: 500, sprite: 'ogre', hp: 3, minWave: 3 },
];
const BAND_Y = { low: 168, mid: 146, high: 120 };

function spawnEnemy(world) {
  const pool = ENEMY_TYPES.filter(t => !t.minWave || world.wave >= t.minWave);
  const type = pool[Math.floor(world.rng() * pool.length)];
  const fromLeft = world.rng() < 0.5;
  const speed = 0.5 + world.rng() * (1 + world.wave * 0.15);
  world.enemies.push({
    type,
    x: fromLeft ? -12 : W + 12,
    y: BAND_Y[type.band],
    face: fromLeft ? 1 : -1,
    speed,
    hp: type.hp || 1,
    windup: 0,                    // 起手动画倒计时(推断 Parry 窗口)
    stun: 0,                      // 被格挡后的硬直
  });
}

// ---------- 输入: 边沿转事件 ----------
function frameInput(world) {
  const old = world.lastInput || {};
  const cur = world.input;
  // 刺击用按键"按下边沿"(edge latch, 与 R-PAD-1 同口径)
  const stab = {};
  for (const k of ['I', 'J', 'L', 'M']) stab[k] = cur['stab' + k] && !old['stab' + k];
  // P1 修复: 转身边沿触发, 按住 S 不再连翻
  let turnEdge = !!cur.turn && !old.turn;
  // P1 修复: anyEdge = 任意映射键按下边沿 ∪ 浏览器 anyPress 一次性旗标
  let anyEdge = !!world.anyPress || (cur.left && !old.left) || (cur.right && !old.right) || turnEdge ||
    stab.I || stab.J || stab.L || stab.M;
  world.anyPress = false;
  world.lastInput = Object.assign({}, cur);
  if (world.pendingKey) {
    const k = world.pendingKey;
    world.pendingKey = null;
    if (k === 'I') stab.I = true;
    else if (k === 'J') stab.J = true;
    else if (k === 'L') stab.L = true;
    else if (k === 'M') stab.M = true;
    else if (k === 'A') cur.left = true;
    else if (k === 'D') cur.right = true;
    else if (k === 'S') turnEdge = true;
    anyEdge = true;
  }
  return { stab, turnEdge, anyEdge };
}

// ---------- 主逻辑 ----------
function tick(world) {
  world.frame++;
  const inp = frameInput(world);
  const stab = inp.stab;
  const p = world.player;
  /* boot/instr：原盘 Applesoft HELLO 引导对话的打字机重现。文本为盘明文
   * 逐字(0x12514/0x12601/0x1267d..0x12865，"SNAKES,SPIDERS" 逗号粘连为原样)。
   * 不含任何 RNG/物理 ⇒ 不影响烟测对局哈希。 */
  if (world.state === 'boot' || world.state === 'instr') {
    world.bootChar++;
    // anyEdge 由 frameInput 归并(含 anyPress 一次性旗标与映射键边沿);此前直接读 anyPress 会被 frameInput 提前消费掉
    const key = world.input.key || (inp.anyEdge ? 'N' : '');
    if (world.state === 'boot') {
      if (key === 'N') { world.state = 'title'; world.bootChar = 0; }
      else if (key === 'I') { world.state = 'instr'; world.bootChar = 0; }
    } else if (key) {                      // instr: "TYPE A KEY WHEN YOU ARE READY."
      world.state = 'title'; world.bootChar = 0;
    }
    world.input.key = '';
    return;
  }
  if (world.state === 'title') {
    if (inp.anyEdge) {
      world.state = 'playing';
      world.pendingKey = null;
    }
    return;
  }
  if (world.state === 'over') {
    if (stab.I) { restart(world); }
    return;
  }
  // player
  p.moving = (world.input.right ? 1 : 0) - (world.input.left ? 1 : 0);
  if (inp.turnEdge) { p.face = -p.face; }
  if (p.moving !== 0) { p.face = p.moving; p.x += p.moving * 1.6; }
  p.x = Math.max(6, Math.min(W - 6, p.x));
  if (p.cooldown > 0) p.cooldown--;
  // stab resolution (edge latched)
  const dirs = { I: { dx: 0, dy: -14, band: 'high' }, J: { dx: -18, dy: 0, band: 'mid' }, L: { dx: 18, dy: 0, band: 'mid' }, M: { dx: 0, dy: 14, band: 'low' } };
  for (const k of ['I', 'J', 'L', 'M']) {
    if (stab[k] && p.cooldown <= 0 && (k === 'J' || k === 'L' ? true : true)) {
      // S 转身后, J/L 相对面相: L=正手前刺, J=背手
      const rel = (k === 'J' || k === 'L') ? (k === 'L' ? p.face : -p.face) : 0;
      p.swing = 10;
      p.cooldown = 20;
      const tipX = p.x + rel * 22;
      const tipY = p.y + dirs[k].dy;
      const band = dirs[k].band;
      let killedHere = 0;
      for (const e of world.enemies) {
        if (e.hp <= 0) continue;
        if (e.type.band !== band) continue;
        const dx = Math.abs(e.x - tipX), dy = Math.abs(e.y - tipY);
      const hit = rel !== 0 ? (dx < 14 && dy < 12) : (dx < 12 && dy < 12);
        if (!hit) continue;
        if (e.windup > 0) {            // 格挡命中(推断口径):不杀伤,攻方硬直+震退
          e.windup = 0; e.stun = 110;
          e.x += e.x < p.x ? -12 : 12;
          continue;
        }
        e.hp -= 1;                     // 多 hp 敌人(OGRE=3,推断)需多刺
          if (e.hp <= 0) { applyKill(world, e); killedHere++; }
      }
      world.hitLog.push({ f: world.frame, k, killed: killedHere });
    }
  }
  if (p.swing > 0) p.swing--;
  // enemies
  world.spawnTimer--;
  if (world.spawnTimer <= 0) {
    spawnEnemy(world);
    world.spawnTimer = Math.max(24, 70 - world.wave * 6);
  }
  for (const e of world.enemies) {
    if (e.hp <= 0) continue;
    /* Thrust/Parry/Block(推断,来源=abandonware 评论§A;盘明文无此文本):
     * 中位人形(PIRATE/SAMARI/OGRE)进入 ~26px 即停步起手 36 帧(闪白预警),
     * 到点突刺:若玩家仍在 30px 内 = game over(与触身同口径)。
     * 玩家水平刺(L/J)打中起手中的敌人 ⇒ 格挡:攻方硬直 110 帧并被震退,失去抵抗力(不得分)。
     * 低/高位兽类维持「触身=失命」原口径。 */
    if (e.stun > 0) { e.stun--; continue; }
    const dxp = world.player.x - e.x;
    if (e.type.band === 'mid' && e.windup > 0) {
      if (Math.abs(dxp) <= 30) {
        e.windup--;
        if (e.windup === 0) {
          world.state = 'over';
          if (world.score > world.best) { world.best = world.score; writeBest(world.best); }
          world.hitLog.push({ f: world.frame, struck: true, score: world.score });
          return;
        }
          continue;
        }
      e.windup = 0; // 玩家脱离则收势重来
    }
    if (e.type.band === 'mid' && Math.abs(dxp) <= 26 && e.windup === 0 && world.player.swing <= 0) {
      e.windup = 36;
      continue;
    }
    e.x += e.face * e.speed;
    if (e.type.name === 'SNAKE') e.y = BAND_Y.low + Math.sin(world.frame * 0.2 + e.x) * 6;
    if (e.type.name === 'SPIDER') e.y = BAND_Y.high + Math.sin(world.frame * 0.3 + e.x) * 10;
    // 触到玩家 = 失一命 → 出局
    const touchY = e.type.band === 'low' ? p.y + 12 : (e.type.band === 'high' ? p.y - 8 : p.y + 2);
    if (Math.abs(e.x - p.x) < 10 && Math.abs(e.y - touchY) < 14) {
      world.state = 'over';
      if (world.score > world.best) { world.best = world.score; writeBest(world.best); }
      world.hitLog.push({ f: world.frame, gameover: true, score: world.score });
      return;
    }
  }
  world.enemies = world.enemies.filter(e => e.hp > 0 && e.x > -20 && e.x < W + 20);
  if (world.frame % 400 === 0) world.wave++;
}

function applyKill(world, e) {
  world.combo++;
  const mult = 1 + (world.combo > 1 ? world.combo * 0.5 : 0);
  world.score += Math.round(e.type.score * mult);
}

// ---------- 存储 (headless 安全) ----------
function readBest() {
  try { if (typeof localStorage !== 'undefined') return Number(localStorage.getItem('swashbuckler.best') || 0); } catch (e) { /* noop */ }
  return 0;
}
function writeBest(v) {
  try { if (typeof localStorage !== 'undefined') localStorage.setItem('swashbuckler.best', String(v)); } catch (e) { /* noop */ }
}

// ---------- 渲染 (RGBA 280x192; 8-bit 绿色磷光 HGR 观感) ----------
/* 盘明文逐字(0x12514/0x12601/0x1267d..0x12865),按 280px 宽折行(46 列内)。
 * "SNAKES,SPIDERS" 逗号粘连为原样,非笔误。 */
const BOOT_TEXT = [
  "HELLO, THIS IS SWASHBUCKLER. A FAST",
  "MOVING GAME WHERE YOU TRY TO KILL",
  "PIRATES, SAMARIS, DOGS,",
  "SNAKES,SPIDERS, ETC... .",
  "YOU WILL NEED SOME INSTRUCTIONS ON",
  "HOW TO MOVE SO WHEN YOU ARE READY",
  "TO SEE INSTRUCTIONS PRESS 'I'.",
  "",
  "IF YOU DON'T WANT INSTRUCTIONS,",
  "THEN PRESS 'N'.",
];
const INSTR_TEXT = [
  "THE INSTRUCTIONS ARE LISTED BELOW.",
  "TO MOVE RIGHT YOU PUSH 'D'.",
  "TO MOVE LEFT YOU PUSH 'A'.",
  "TO CHANGE THE DIRECTION THAT YOU",
  "ARE LOOKING TOWARDS, PUSH 'S'.",
  "TO STAB SOMETHING OF YOUR HEIGHT,",
  "PUSH 'L'.",
  "TO STAB SOMETHING BELOW YOUR",
  "HEIGHT, PUSH 'M'.",
  "BE READY FOR THE UNEXPECTED!",
  "TYPE A KEY WHEN YOU ARE READY.",
];
const FONT5 = {
  A: ['01110','10001','11111','10001','10001'], B: ['11110','10001','11110','10001','11110'],
  C: ['01111','10000','10000','10000','01111'], D: ['11110','10001','10001','10001','11110'],
  E: ['11111','10000','11110','10000','11111'], F: ['11111','10000','11110','10000','10000'],
  G: ['01111','10000','10111','10001','01111'], H: ['10001','10001','11111','10001','10001'],
  I: ['111','001','001','001','111'], J: ['00111','00001','00001','10001','01110'],
  K: ['10001','10010','11100','10010','10001'], L: ['10000','10000','10000','10000','11111'],
  M: ['10001','11011','10101','10001','10001'], N: ['10001','11001','10101','10011','10001'],
  O: ['01110','10001','10001','10001','01110'], P: ['11110','10001','11110','10000','10000'],
  Q: ['01110','10001','10001','10010','01101'], R: ['11110','10001','11110','10010','10001'],
  S: ['01111','10000','01110','00001','11110'], T: ['11111','00100','00100','00100','00100'],
  U: ['10001','10001','10001','10001','01110'], V: ['10001','10001','10001','01010','00100'],
  W: ['10001','10001','10101','11011','10001'], X: ['10001','01010','00100','01010','10001'],
  Y: ['10001','01010','00100','00100','00100'], Z: ['11111','00010','00100','01000','11111'],
  '0': ['01110','10011','10101','11001','01110'], '1': ['00100','01100','00100','00100','01110'],
  '2': ['01110','10001','00110','01000','11111'], '3': ['11110','00001','01110','00001','11110'],
  '4': ['00010','00110','01010','11111','00010'], '5': ['11111','10000','11110','00001','11110'],
  '6': ['01110','10000','11110','10001','01110'], '7': ['11111','00010','00100','01000','01000'],
  '8': ['01110','10001','01110','10001','01110'], '9': ['01110','10001','01111','00001','01110'],
  ' ': ['00000','00000','00000','00000','00000'], '.': ['00000','00000','00000','00000','00100'],
  '-': ['00000','00000','01110','00000','00000'], "'": ['00100','00100','00000','00000','00000'],
  ',': ['00000','00000','00100','00100','01000'], '!': ['00100','00100','00100','00000','00100'],
};
function drawText(buf, text, x, y, color) {
  let cx = x;
  for (const ch of text.toUpperCase()) {
    const g = FONT5[ch] || FONT5[' '];
    for (let r = 0; r < g.length; r++) for (let c = 0; c < g[r].length; c++) {
      if (g[r][c] === '1') setPx(buf, cx + c, y + r, color);
    }
    cx += g[0].length + 1;
  }
  return cx;
}
function setPx(buf, x, y, c) {
  if (x < 0 || x >= W || y < 0 || y >= H) return;
  const o = (y * W + x) * 4;
  buf[o] = c[0]; buf[o + 1] = c[1]; buf[o + 2] = c[2]; buf[o + 3] = 255;
}
function drawSprite(buf, def, x, y, face, color) {
  const d = normalize(def);
  const grid = face < 0 ? mirror(d.grid) : d.grid;
  for (let yy = 0; yy < d.h; yy++) for (let xx = 0; xx < d.w; xx++) {
    if (grid[yy][xx]) setPx(buf, Math.round(x + xx), Math.round(y + yy), color || GREEN_ON);
  }
}
/* P4: 标题页派生资产（gen/assets.gen.js，构建期由 workshop/tools/gen_assets.js
 * 从 .dsk 扇区112页渲染量化——仅色板索引，无原始盘字节）。sim/headless 默认
 * 不挂资产；浏览器侧设置 world.assets 后标题页渲染真实美术。 */
function b64ToBytes(s) {
  if (typeof atob === 'function') { const bin = atob(s); const u = new Uint8Array(bin.length); for (let i = 0; i < bin.length; i++) u[i] = bin.charCodeAt(i); return u; }
  return new Uint8Array(Buffer.from(s, 'base64'));
}
function decodeTitlePage(assets) {
  if (assets._rgba) return assets._rgba;
  const bytes = b64ToBytes(assets.title);
  const rgba = new Uint8Array(assets.W * assets.H * 4);
  const pal = assets.palette;
  for (let i = 0; i < assets.W * assets.H; i++) {
    const nib = (i & 1) ? (bytes[i >> 1] >> 4) : (bytes[i >> 1] & 15);
    const c = pal[nib].rgb; const o = i * 4;
    rgba[o] = c[0]; rgba[o + 1] = c[1]; rgba[o + 2] = c[2]; rgba[o + 3] = 255;
  }
  assets._rgba = rgba;
  return rgba;
}
function render(world, buf) {
  buf.fill(0);
  /* boot/instr 打字机(纯黑底,绿色): 按 bootChar 揭示折行后的盘明文。
   * 文本见 BOOT_TEXT 注释;高/背刺键位为推断(盘 instructions 片段只有 D/A/S/L/M)。 */
  if (world.state === 'boot' || world.state === 'instr') {
    const src = world.state === 'boot' ? BOOT_TEXT : INSTR_TEXT;
    const remain = world.bootChar | 0;
    let n = 0, y = 16;
    for (const line of src) {
      if (n >= remain) break;
      drawText(buf, line.slice(0, remain - n), 8, y, GREEN_ON);
      n += line.length + 1;
      y += 9;
    }
    return;
  }
  // 背景: 大面积为黑, 边缘加抖动纹理(海面/甲板)
  for (let y = 120; y < H; y++) for (let x = 0; x < W; x++) {
    if (((x ^ y) & 1) === 0) setPx(buf, x, y, GREEN_DIM);
  }
  const p = world.player;
  // 地面水平线
  for (let x = 0; x < W; x++) setPx(buf, x, 114, GREEN_ON);
  if (world.state === 'title') {
    if (world.assets) {
      buf.set(decodeTitlePage(world.assets));
      drawText(buf, 'PRESS ANY STAB TO START', 55, 168, [255, 150, 40]);
      return;
    }
    drawText(buf, 'SWASHBUCKLER', 62, 40, GREEN_ON);
    drawText(buf, 'THE YEAR IS 1683, THE PLACE IS THE', 28, 60, GREEN_DIM);
    drawText(buf, 'SPANISH MAIN. YOU ARE ON BOARD THE', 28, 68, GREEN_DIM);
    drawText(buf, 'SHIP OF THE PIRATE CAPTAIN.', 40, 76, GREEN_DIM);
    drawText(buf, 'ANYTHING THAT MOVES IS YOUR ENEMY', 30, 88, GREEN_DIM);
    drawText(buf, "SO EN GARDE... AND GOOD LUCK...", 36, 96, GREEN_DIM);
    drawText(buf, 'A/D MOVE  S TURN', 76, 120, GREEN_DIM);
    drawText(buf, 'L THRUST  M LOW  I HIGH  J BACK', 60, 128, GREEN_DIM);
    drawText(buf, 'STAB A WINDING-UP FOE TO PARRY', 64, 136, GREEN_DIM);
    drawText(buf, 'PRESS ANY STAB TO START', 68, 148, GREEN_ON);
    return;
  }
  // HUD
  drawText(buf, 'YOUR SCORE ' + String(world.score), 6, 6, GREEN_ON);
  drawText(buf, 'HIGH SCORE TO DATE ' + String(world.best), 140, 6, GREEN_ON);
  drawText(buf, 'WAVE ' + world.wave, 6, 16, GREEN_DIM);
  // enemies (draw behind/forward)
  for (const e of world.enemies) {
    if (e.hp <= 0) continue;
    const sp = e.type.sprite;
    let col = GREEN_ON;
    if (e.windup > 0) col = ((world.frame >> 2) % 2 === 0) ? WHITE : GREEN_DIM; // 起手预警闪烁
    else if (e.stun > 0) col = GREEN_DIM;                                        // 格挡后硬直
    drawSprite(buf, SPRITES[sp], e.x - (SPRITES[sp][0].length / 2), e.y, e.face, col);
  }
  // player
  const look = p.swing > 0 ? 'lunge' : 'idle';
  drawSprite(buf, SPRITES[look], p.x - 3, p.y - 4, p.face);
  if (p.swing > 0) {
    const lx = p.x + p.face * 16;
    for (let i = 0; i < 14; i++) setPx(buf, lx + p.face * i, p.y + 2, GREEN_ON);
  }
  if (world.state === 'over') {
    drawText(buf, 'GAME OVER', 110, 80, GREEN_ON);
    drawText(buf, 'PRESS I TO RETRY', 96, 96, GREEN_DIM);
  }
  return buf;
}
const WHITE = [255, 255, 255];
const GREEN_ON = [120, 255, 120];
const GREEN_DIM = [40, 90, 40];

// ---------- headless 自检 ----------
function hash16(buf) {
  let h = 0;
  for (let i = 0; i < buf.length; i++) { h = (h * 33 + buf[i]) >>> 0; }
  return h.toString(16).padStart(8, '0');
}
function singleRun(seed, frames, script) {
  const w = makeWorld(seed);
  w.best = 0;
  // script: 每帧的按键串, 如 "ADS" -> 对应键按下; 短码 e.g. "L M I J A D S"
  for (let f = 0; f < Math.min(script.length, frames); f++) {
    const keys = script[f] || '';
    w.input = { left: false, right: false, turn: false, stabI: false, stabJ: false, stabL: false, stabM: false };
    for (const k of keys) {
      if (k === 'A') w.input.left = true;
      else if (k === 'D') w.input.right = true;
      else if (k === 'S') w.input.turn = true;
      else if (k === 'I') w.input.stabI = true;
      else if (k === 'J') w.input.stabJ = true;
      else if (k === 'L') w.input.stabL = true;
      else if (k === 'M') w.input.stabM = true;
      else if (k === 'T') w.state = w.state === 'title' ? 'playing' : w.state;
    }
    tick(w);
  }
  // render last to buffer
  const buf = Buffer.alloc(W * H * 4);
  render(w, buf);
  return { score: w.score, state: w.state, frame: w.frame, hash: hash16(buf), kills: w.hitLog.reduce((a, h) => a + (h.killed || 0), 0), go: w.hitLog.filter(h => h.gameover).length };
}
// 反射式 bot: 有敌人在刺击杀伤锥内就按对应键(用于确定性自检/自动演示)
function botKey(world) {
  const p = world.player;
  for (const e of world.enemies) {
    if (e.hp <= 0) continue;
    if (e.type.band === 'low') {
      if (Math.abs(e.x - p.x) < 16) return 'M';
      continue;
    }
    if (e.type.band === 'high') {
      if (Math.abs(e.x - p.x) < 16) return 'I';
      continue;
    }
    // mid: 按朝向判断 L/J
    const ahead = e.x - p.x;
    if ((e.windup > 0 || e.stun > 0) && Math.abs(ahead) > 26 && Math.abs(ahead) < 60) return ahead > 0 ? 'D' : 'A';
    if (Math.abs(ahead) < 30) return Math.sign(ahead) === p.face ? 'L' : 'J';
  }
  return '';
}
if (typeof require !== 'undefined' && require.main === module && process.argv.includes('--headless')) {
  const frames = Number(process.argv[process.argv.indexOf('--headless') + 1] || 600);
  const seed = Number(process.argv[process.argv.indexOf('--headless') + 2] || 42);
  // 反射式 bot 驱动: 遇到可击杀目标就按键, 录成脚本供确定性重放
  const w = makeWorld(seed);
  const script = [];
  let prevKey = '';
  for (let f = 0; f < frames; f++) {
    applyKeys(w, script[f - 1] || '');
    tick(w);
    if (f === 10 && w.state === 'title') { w.state = 'playing'; script[f] = 'T'; prevKey = ''; continue; }
    if (w.state !== 'playing') { script[f] = ''; prevKey = ''; continue; }
    const k = botKey(w);
    script[f] = k !== prevKey ? k : '';
    prevKey = k === 'L' || k === 'M' || k === 'I' || k === 'J' ? k : prevKey;
  }
  // 用只含按键的脚本跑 fresh world, 输出报告 + ASCII 帧
  const r = singleRun(seed, frames, script);
  console.log(JSON.stringify(r));
  const w2 = makeWorld(seed);
  for (let f = 0; f < Math.min(script.length, frames); f++) {
    applyKeys(w2, script[f] || '');
    tick(w2);
  }
  const buf = Buffer.alloc(W * H * 4);
  bufferAscii(render(w2, buf));
}
function applyKeys(w, keys) {
  w.input = { left: false, right: false, turn: false, stabI: false, stabJ: false, stabL: false, stabM: false };
  for (const k of keys) {
    if (k === 'A') w.input.left = true;
    else if (k === 'D') w.input.right = true;
    else if (k === 'S') w.input.turn = true;
    else if (k === 'I') w.input.stabI = true;
    else if (k === 'J') w.input.stabJ = true;
    else if (k === 'L') w.input.stabL = true;
    else if (k === 'M') w.input.stabM = true;
    else if (k === 'T') w.state = w.state === 'title' ? 'playing' : w.state;
  }
}
function bufferAscii(buf) { if (!buf) return;
  const ch = ' .:-=+*#%@';
  for (let y = 0; y < H; y += 4) {
    let line = '';
    for (let x = 0; x < W; x += 4) {
      let on = 0; for (let yy = y; yy < y + 4; yy++) for (let xx = x; xx < x + 4; xx++) { const o = (yy * W + xx) * 4; if (buf[o] > 60) on++; }
      line += ch[Math.min(9, ((on / 16) * 10) | 0)];
    }
    console.log(line.replace(/ +$/, ''));
  }
}
const API = { makeWorld, tick, render, singleRun, botKey, W, H, ENEMY_TYPES, BAND_Y, SPRITES, readBest, writeBest };
if (typeof module !== 'undefined') module.exports = API;
if (typeof window !== 'undefined') window.Swash = API;