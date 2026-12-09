/* Swashbuckler — 玩法引擎（P9：ML 口径）
 * ===================================================================
 * 本文件不再是从盘明文猜玩法的 P6 原型，而是把 apple2js 动态取证拿到的
 * **原机 ML（$0A00-$1FFF）逐条搬进 JS**：
 *   · 变量名 = 原机地址（z.$09C2 就是原机的 $09C2）
 *   · 函数名 rXXXX = 原机例程地址（r1340 = $1340 被刺处理）
 *   · 每条规则的注释给出证据地址；只有明确写「推断」的地方才是猜测
 * 证据链与反汇编见 docs/P8_DYNAMIC.md（§3 运行时结构 / §6 键驱动实测 / §7 玩法铁证）。
 * 版权卫生：不内嵌原盘/原内存的成表数据；$1D00 洗牌表与 $1E80 步进表
 * 用确定性 PRNG 生成同构替身（结构性质见 §7 表注），8 字节姿态表 $1E00/$1E08
 * 属状态机事实，原值保留。
 *
 * 一 tick = 原机主循环 $1827 的一次迭代 ≈ 75K cycles（P8b 实测）。
 * =================================================================== */
'use strict';

const W = 280, H = 192;

// ---------- 1. 时序模型（$0303 延时 = 双层减法循环） ----------
const CYC_PER_TICK = 75000;                 // 一次主循环迭代 ≈ 75K cycles（$0C16 轮询点实测）
function delayCycles(p50, x) {              // $0303: 内层 DEX/BNE ≈5cy × $50，外层 ≈12cy × X
  return 7 + x * (p50 * 5 + 12);
}
function burn(w, cycles) { w.cycles += cycles; }        // 溢出在 tick 末折算成 wait 帧
function r0303(w, p50, x) { burn(w, delayCycles(p50, x)); }
function tone(w, n) { burn(w, n * 20); }                // $FCA8 BELL × n（$11D1/$11E1 的 $09CA 计数）

// ---------- 2. 常量表（证据地址见注释） ----------
// 玩家姿态号 $E8：键→姿态机 $0C16（bit6=1 为面向右的一组，bit6=0 面向左的一组）
const POSE = {
  BLANK: 0x00, IDLE_L: 0x01, IDLE_R: 0x08,
  HIGH_L: 0x02, HIGH_R: 0x0E,       // I  $0CE0
  BACK_L: 0x03, BACK_R: 0x0C,       // J  $0CF2
  THRUST_L: 0x04, THRUST_R: 0x0A,   // L  $0D16（$09C3=0 时退化成 J）
  LOW_L: 0x05, LOW_R: 0x0B,         // M  $0D45
  WALK_A: 0x06, WALK_B: 0x07, WALK_C: 0x09, WALK_D: 0x0D,  // A/D 的过场帧 $0CAE/$0C7C
  STRUCK: 0x0F,                     // 被刺 $1340
};
// actor 姿态（$08DE 右人形 / $09D1 左人形 / $09D2 右低位 / $09D3 左低位）
const APOSE = {
  R_WIND: 0x11, R_THRUST: 0x13, R_POINT: 0x14, R_DEAD1: 0x16, R_DEAD2: 0x17,
  L_DEAD1: 0x1D, L_DEAD2: 0x1E, RLOW_A: 0x1F, RLOW_B: 0x20, LLOW_A: 0x21, LLOW_B: 0x22,
};
// $1E00 姿态表（右人形）/ $1E08（左人形）——脚本字节 &7 索引，8 字节状态机事实
const POSE_TABLE_R = [0x11, 0x12, 0x13, 0x14, 0x15, 0x11, 0x12, 0x11];
const POSE_TABLE_L = [0x18, 0x19, 0x1A, 0x1B, 0x18, 0x1A, 0x19, 0x1B];
// $1E40/$1E48 步进段长度表（右 7/15/23/31/39/47，左 55/63/71/79/87/95 同构等差）
const STEP_LEN_R = [7, 15, 23, 31, 39, 47, 7, 31];
const STEP_LEN_L = [55, 63, 71, 79, 87, 95, 55, 63];
// $1B76 分数里程碑 → $1BD4 的 A（送进 $0366 的速度参数）
//   $15 档：A=#$09 先写 $1501，再 A=#$0B 进 $1BD4；$21/$36 档先 JSR $1BDE（A=#$13 / #$05，
//   内含 sta $C055 + $0366 X=0/Y=#$20）再 A=#$1F / #$0B 进 $1BD4；其余档只有一次 $1BD4。
const MILESTONES = [[0x15, 0x0B], [0x21, 0x1F], [0x2B, 0x1B], [0x36, 0x0B],
                    [0x3E, 0x17], [0x4A, 0x21], [0x53, 0x19], [0x62, 0x0D]];
const EXTRA_LIFE_AT = 0x17;             // $1156: 分数 == $17 加一条命
const KEYMAP = { A: 0xC1, D: 0xC4, S: 0xD3, I: 0xC9, J: 0xCA, K: 0xCB, L: 0xCC, M: 0xCD };

// $1D00 洗牌表（256 项、近置换）：原表是盘面静态数据（5 次独立运行逐字节相同 ⇒ 非 RNG 生成），
// 出于版权卫生这里用确定性 PRNG 生成同构替身：0..255 的洗牌。
function mulberry32(a) {
  return function () {
    a |= 0; a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function buildShuffle(seed) {
  const rnd = mulberry32(seed), t = [];
  for (let i = 0; i < 256; i++) t.push(i);
  for (let i = 255; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); const s = t[i]; t[i] = t[j]; t[j] = s; }
  return t;
}
// $1E80 步进表替身：bit7=本步移动, bit6=方向(1=向玩家靠近/DEC, 0=远离/INC), &$1F=姿态
// 原表右半段(索引 0-47)姿态取 $11/$12/$13、左半段(48-95)取 $18..$1C，均为「逼近为主、偶发原地」
function buildSteps(seed) {
  const rnd = mulberry32(seed), t = [];
  for (let i = 0; i < 96; i++) {
    const left = i < 48, base = left ? 0x11 : 0x18;
    const pose = base + Math.floor(rnd() * 3);
    const roll = rnd();
    let flags = 0x80 | (left ? 0x40 : 0x40);   // 默认朝玩家逼近
    if (roll < 0.18) flags = 0x00;             // 原地姿态帧（bit7=0）
    else if (roll < 0.30) flags = 0x80;        // 后退（bit6=0 → INC，见 $1241/$15BA）
    t[i] = flags | pose;
  }
  return t;
}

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


// ---------- 3. 世界状态（字段名 = 原机地址；证据 = 写该字节的例程） ----------
function makeZP() {
  return {
    $4E: 0x00,          // 主循环迭代计数 = 脚本索引（$0C69 INC $4E，256 回绕）
    $50: 0, $51: 0,     // $0303 延时参数
    $E3: 0x40,          // bit7=上一帧无键($0A98/$0ABE) bit6=面向(0=左 1=右)；初值 $40 由 $0B2C 写
    $E8: 0x00,          // 玩家姿态/精灵号（$0C10 → $0A55）
    $EB: 0,             // 脚本字节暂存（$10B3/$1473）
    $EC: 0,             // bit7=待处理键旗（$0A94 分支）
    $ED: 0x10,          // 玩家位置，钳位 [5,28]（$0B43）
    $FE: 0,             // 最近一次键值（$0C1E，带高位）
    $00E9: 0x80,        // 右人形：bit7=在场 bit6=已被击杀（$1261 门禁 / $1140 置位）
    $08D0: 0x20,        // 右人形位置（$181B 回合初值 $20）
    $08D1: 0x00,        // 左人形位置（$180F 回合初值 0）
    $08D2: 0x20,        // 右低位生物位置（$181B）
    $08D3: 0x00,        // 左低位生物位置（$1818）
    $08D7: 0, $08D8: 0, $08D9: 0, $08DA: 0,   // 四个距离（$0B43 每帧算）
    $08DE: 0x11,        // 右人形姿态
    $09C0: 0, $09C1: 0, // 分数 16 位小端（$11F1 击杀 +1）
    $09C2: 3,           // 命（$0AE1 = 3）
    $09C3: 0xFF,        // L 键门禁（$0B1B=$FF；被刺=$80 $135C；低位生物贴脸=0 $1558/$1326）
    $09C4: 0,           // 右人形脚本门 bit7=进入步进段 bit6=段内（$1086/$1213/$1223）
    $09C5: 0,           // 右人形击杀计数（$1120）
    $09C7: 0, $09C8: 0, $09C9: 0,  // 右人形步进段游标/步长计数（$121B/$124C）
    $09CA: 0,           // BELL 计数（$11D3）
    $09CB: 0,           // 键后计数/对拼计数（$0C25 清、$118F 增）
    $09CD: 0x80,        // 左人形：bit7=在场 bit6=已被击杀（$1427 置位）
    $09D1: 0x18,        // 左人形姿态
    $09D2: 0x1F,        // 右低位生物姿态（$14B3/$14BB 在 $1F/$20 间交替）
    $09D3: 0x21,        // 左低位生物姿态（$14D0/$14D8 在 $21/$22 间交替）
    $09D5: 0,           // 左人形击杀计数（$1407）
    $09D6: 0,           // 左人形脚本门（$1488/$1589）
    $09D7: 0, $09D8: 0, $09D9: 0,  // 左人形步进段（$1594/$15C5）
    $09DA: 0,           // 右人形停顿倒计时（$15DA）
    $09DB: 0,           // 左人形停顿倒计时（$161C）
    $09DD: 0,           // 低位生物出场门限（$18CA/$1A04）
    $09DF: 0,           // 左低位生物贴脸计数，满 4 = 被刺（$156A/$1351）
    $09CE: 0x00,        // 右低位生物在场旗（bit7）
    $09CF: 0x00,        // 左低位生物在场旗（bit7）
    $09DE: 0xFF,        // 本局进行旗（$1805=$FF，$137D=0 → game over）
  };
}
function makeWorld(seed) {
  const s = seed || 1;
  return {
    frame: 0, state: 'boot',          // boot | instr | title | playing | over
    z: makeZP(),
    script: buildShuffle(0x51A3 ^ s),  // $1D00 替身
    steps: buildSteps(0x2E77 ^ s),     // $1E80 替身
    speed: 0x09,                       // $0366 的速度参数（里程碑改写）
    cycles: 0, wait: 0,                // 时序：本 tick 已耗 cycles / 还需空转的 tick
    keyQueue: [],                      // 键盘锁存（原机 $C000 只保留最后一个键）
    pressed: '',                       // 浏览器侧一次性边沿（标题页开局用）
    input: { key: '' },                // boot/instr 打字机流程用的文本键
    anyPress: false,
    best: 0,
    assets: null,
    bootChar: 0,
    hitLog: [],                        // 验证用事件流水（确定性）
    flash: 0,                          // 被刺/击杀的视觉反馈帧
    drawFrames: 0,                     // $0A8F 出帧次数（原机一迭代可出多帧）
  };
}
function restart(w) {   // $16B0 → $1803：新开局（保留 best）
  if (score(w) > w.best) { w.best = score(w); writeBest(w.best); }
  w.z = makeZP(); w.cycles = 0; w.wait = 0; w.keyQueue.length = 0;
  w.speed = 0x09; w.hitLog = []; w.frame = 0; w.flash = 0; w.drawFrames = 0;
  w.state = 'playing';
}
function score(w) { return w.z.$09C1 * 256 + w.z.$09C0; }   // $09C1:$09C0

// ---------- 4. 物理/距离 $0B43 + 出帧 $0A8F ----------
function r0B43(w) {
  const z = w.z;
  if (z.$ED <= 4) z.$ED = 5; else if (z.$ED > 0x1C) z.$ED = 0x1C;   // $0B43-$0B57 钳位 [5,28]
  z.$08D7 = (z.$08D0 - z.$ED) & 0xFF;   // 右人形距离（8 位回绕：绕到另一侧就成大数）
  z.$08D8 = (z.$ED - z.$08D1) & 0xFF;   // 左人形距离
  z.$08D9 = (z.$08D2 - z.$ED) & 0xFF;   // 右低位生物距离
  z.$08DA = (z.$ED - z.$08D3) & 0xFF;   // 左低位生物距离
  if (z.$08D7 <= 2) {              // $0B7D: $02 < $08D7 才跳过 ⇒ 贴到 2 以内就把它推开
    z.$08D0++;
    if (z.$08D0 >= 0x1E) z.$ED--;   // $0B8A: 顶到右边界则玩家被拉回
  }
  if (z.$08D0 < 7) z.$08D0 = 7;    // $0B90 下限钳位
}
function r0A8F(w) {                // $0A8F：物理 + 双缓冲出帧 + 5 个 actor 的绘制派发
  r0B43(w);
  w.drawFrames++;
  // 原机在此清 PAGE1/PAGE2 并把 $0C16 的键旗 $EC、RNG 熵源 $C054/$C055 走一遍；
  // JS 侧无显存 ⇒ 只记录出帧，噪声熵用 tick 级 RNG 替身。
  if (w.z.$EC & 0x80) w.z.$EC &= 0x7F; else w.z.$EC |= 0x80;
}

// ---------- 5. 键解码 → 姿态机 $0C16 ----------
function latchKey(w) {              // BIT $C000 / LDA $C000 / STA $C010（硬件锁存，只认最后一个键）
  if (!w.keyQueue.length) return 0;
  const k = w.keyQueue.pop();
  w.keyQueue.length = 0;
  return k;
}
function r0C16(w) {
  const z = w.z;
  const faceR = () => (z.$E3 & 0x40) !== 0;
  const k = latchKey(w);
  if (!k) {                                   // $0C19 BPL $0C69：无键 → 只 INC $4E
    z.$E3 |= 0x80; z.$EC |= 0x80;
    z.$4E = (z.$4E + 1) & 0xFF;
    return;
  }
  z.$FE = k; z.$09CB = 0;                      // $0C1E-$0C25
  z.$EC &= 0x7F; z.$E3 &= 0x7F;                // $0AB3 有键支路清 bit7
  switch (k) {
    case KEYMAP.S:                             // $0C2A 转身：翻 $E3 bit6 + 该面待机姿态
      if (faceR()) { z.$E3 &= ~0x40; z.$E8 = POSE.IDLE_L; } else { z.$E3 |= 0x40; z.$E8 = POSE.IDLE_R; }
      r0A8F(w);                                // $0C47
      break;
    case KEYMAP.D:                             // $0C7C 右移一步：过场帧→位移→过场帧→待机
      if (faceR()) { z.$E8 = POSE.WALK_C; r0A8F(w); z.$ED++; z.$E8 = POSE.WALK_D; r0A8F(w); z.$E8 = POSE.IDLE_R; }
      else { z.$E8 = POSE.WALK_B; r0A8F(w); z.$ED++; z.$E8 = POSE.WALK_A; r0A8F(w); z.$E8 = POSE.IDLE_L; }
      break;
    case KEYMAP.A:                             // $0CAE 左移一步
      if (faceR()) { z.$E8 = POSE.WALK_D; r0A8F(w); z.$ED--; z.$E8 = POSE.WALK_C; r0A8F(w); z.$E8 = POSE.IDLE_R; }
      else { z.$E8 = POSE.WALK_A; r0A8F(w); z.$ED--; z.$E8 = POSE.WALK_B; r0A8F(w); z.$E8 = POSE.IDLE_L; }
      break;
    case KEYMAP.I: z.$E8 = faceR() ? POSE.HIGH_R : POSE.HIGH_L; break;      // $0CE0
    case KEYMAP.J: z.$E8 = faceR() ? POSE.BACK_R : POSE.BACK_L; break;      // $0CF2
    case KEYMAP.K: z.$E8 = faceR() ? POSE.IDLE_R : POSE.IDLE_L; break;      // $0D04（收势）
    case KEYMAP.L:                                                                  // $0D16
      if (z.$09C3 === 0) { r0303(w, 0x5A, 0x20); z.$E8 = faceR() ? POSE.BACK_R : POSE.BACK_L; }  // 门禁 → 退化成 J
      else if (faceR()) { z.$E8 = POSE.WALK_C; r0A8F(w); z.$E8 = POSE.THRUST_R; }
      else { z.$E8 = POSE.WALK_B; r0A8F(w); z.$E8 = POSE.THRUST_L; }
      break;
    case KEYMAP.M: z.$E8 = faceR() ? POSE.LOW_R : POSE.LOW_L; break;        // $0D45
    default: r0A8F(w); break;                  // $0C66 未匹配键：照旧出帧（吃掉）
  }
  r0A8F(w);                                    // $0C66
  z.$4E = (z.$4E + 1) & 0xFF;                  // $0C69
}// ---------- 6. 右人形（actor R）驱动 $105F / $15DA / $1071 / $10AE / $1209 ----------
function r105F(w) {
  const z = w.z;
  if (!(z.$00E9 & 0x80)) return;                    // BPL $10E1
  if (z.$00E9 & 0x40) { z.$08DE = APOSE.R_DEAD2; return; }   // $1066 已击杀 → 死亡定格
  r15DA(w);
}
function r15DA(w) {
  const z = w.z;
  if (z.$09DA & 0x80) {                             // $1606 节拍倒计时
    z.$09DA--;
    if (z.$09DA === 0x80) { z.$09DA = 0; r1071(w); return; }   // $160E 数尽 → 顺 fallthrough 走一步脚本
    r0A8F(w); return;                               // $1618 → $10DE
  }
  const k = z.$09C5;                                // 节拍：杀得越多站得越勤（$86/6拍、$84/4拍、$82/2拍）
  if (k >= 0x20) { r1071(w); return; }              // $15E4 满 $20 杀 → 每拍都动
  z.$09DA = k >= 0x0C ? 0x82 : k >= 2 ? 0x84 : 0x86;
  r0A8F(w);
}
function r1071(w) {
  const z = w.z;
  if (z.$09C4 & 0x80) { r1209(w); return; }          // $1074 BMI $10AB
  const eb = w.script[z.$4E];
  if (z.$09C5 < 5) {
    if (eb >= 0x30) { r10AE(w); return; }            // $1084
    z.$09C4 |= 0x80; r10A1(w); return;               // $1086
  }
  if (eb < 0x20) { r10AE(w); return; }               // $1098
  if (eb < 0x40) { z.$09C4 |= 0x80; r10A1(w); return; }   // $109C → $1086
  r10AE(w);
}
function r10A1(w) {
  const z = w.z;
  if (!(z.$00E9 & 0x80)) return;                     // $10A1
  if (!(z.$09C4 & 0x80)) r10AE(w); else r1209(w);
}
function r10AE(w) {                                  // 每帧：脚本字节 → 姿态 + 逼近/后退
  const z = w.z;
  const eb = w.script[z.$4E]; z.$EB = eb;
  z.$08DE = POSE_TABLE_R[eb & 7];
  if (eb >= 0xE6) { z.$08D0++; z.$08DE = APOSE.R_WIND; }        // $10CB  retreat
  else if (eb < 0x64) { z.$08D0--; z.$08DE = APOSE.R_WIND; }    // $10D6  approach
  r0A8F(w);                                                      // $10DE
}
function r1209(w) {                                  // $09C4 门禁内的 8 帧步进段
  const z = w.z;
  if (z.$09C4 & 0x40) { r121E(w); return; }          // $120C BVS（段内：直接进 $121E 递减）
  z.$09C4 |= 0x40;                                   // $120E
  z.$09C7 = STEP_LEN_R[w.script[z.$4E] & 7];         // $1252 → $1E40 长度表
  z.$09C9 = 8;                                       // $1219 段长 8 帧
  r121E(w);
}
function r121E(w) {
  const z = w.z;
  z.$09C9--;
  if (z.$09C9 !== 0) { r122E(w); return; }
  z.$09C4 &= 0xBF;                                   // $1223 出段
  r10AE(w);
}
function r122E(w) {                                  // 消费一步 $1E80
  const z = w.z;
  const s = w.steps[z.$09C7 & 0x5F]; z.$09C8 = s;
  z.$08DE = s & 0x1F;
  if (s & 0x80) { if (s & 0x40) z.$08D0--; else z.$08D0++; }   // $123F-$1249
  z.$09C7--;
  r0A8F(w);
}

// ---------- 7. 左人形（actor L）驱动 $1454 / $161C / $146E / $1582（与右人形同构） ----------
function r1454(w) {
  const z = w.z;
  if (!(z.$09CD & 0x80)) return;                     // $1457
  if (z.$09CD & 0x40) { z.$09D1 = APOSE.L_DEAD2; return; }   // $145B 已击杀 → 死亡姿态
  r161C(w);
}
function r161C(w) {
  const z = w.z;
  if (z.$09DB & 0x80) {
    z.$09DB--;
    if (z.$09DB === 0x80) { z.$09DB = 0; r1466(w); return; }   // $1650 数尽 → 走一步脚本
    r0A8F(w); return;                                // $165A → $14A1
  }
  const k = z.$09D5;                                 // 左人形的节拍表与右侧相反（照抄原机，见 §7）
  if (k >= 0x19) { r1466(w); return; }               // $1626 满 $19 杀 → 每拍都动
  z.$09DB = k >= 0x08 ? 0x84 : k >= 2 ? 0x82 : 0x86; // $1628-$1642
  r0A8F(w);
}
function r1466(w) {
  const z = w.z;
  if (z.$09D6 & 0x80) { r1582(w); return; }           // $1469
  r146E(w);
}
function r146E(w) {                                   // $146E：脚本字节 → $1E08 姿态 + 逼近
  const z = w.z;
  const eb = w.script[z.$4E]; z.$EB = eb;
  z.$09D1 = POSE_TABLE_L[eb & 7];
  if (eb < 0x5A) z.$09D6 |= 0x80;                     // $1482
  if (eb >= 0xE6) z.$08D1++;                          // $148D INC=逼近玩家
  else if (eb < 0x50) { r0A8F(w); return; }            // $1495 原地
  else z.$08D1--;                                      // $149E DEC=拉开距离
  r0A8F(w);
}
function r1582(w) {                                   // 左人形 8 帧步进段
  const z = w.z;
  if (!(z.$09D6 & 0x40)) {
    z.$09D6 |= 0x40;
    z.$09D7 = STEP_LEN_L[w.script[z.$4E] & 7] % 96;   // $15CB → $1E48 长度表（值 55-95 → 落在表后半）
    z.$09D9 = 8;
  }
  r1597(w);
}
function r1597(w) {
  const z = w.z;
  z.$09D9--;                                           // $1597 每次进入都递减
  if (z.$09D9 === 0) { z.$09D6 &= 0xBF; r146E(w); return; }   // $159C 出段
  const s = w.steps[z.$09D7 % 96]; z.$09D8 = s;
  z.$09D1 = s & 0x1F;
  if (s & 0x80) { if (s & 0x40) z.$08D1++; else z.$08D1--; }   // $15B5-$15C2：bit6=1→INC=逼近玩家
  z.$09D7--;
  r0A8F(w);
}

// ---------- 8. 两个低位生物：每两帧挪一步（$14A5 / $14C2） ----------
function r14A5(w) {                                    // 右低位生物（狗/蛇一类），从右逼近
  const z = w.z;
  if (!(z.$09CE & 0x80)) return;
  if (z.$09D2 !== APOSE.RLOW_A) { z.$09D2 = APOSE.RLOW_A; return; }
  z.$09D2 = APOSE.RLOW_B;
  z.$08D2--;                                            // $14BE 无条件逼近
}
function r14C2(w) {                                    // 左低位生物，从左逼近
  const z = w.z;
  if (!(z.$09CF & 0x80)) return;
  if (z.$09D3 !== APOSE.LLOW_A) { z.$09D3 = APOSE.LLOW_A; return; }
  z.$09D3 = APOSE.LLOW_B;
  z.$08D3++;                                            // $14DB
}// ---------- 9. 玩家攻击判定 $10E2（按面向分派）+ 四条命中规则 ----------
function r10E2(w) {
  const z = w.z;
  if (z.$E3 & 0x40) {                              // 面向右
    r165D(w);                                      // M' 杀右低位
    if (z.$E8 === POSE.THRUST_R) r10FF(w);         // L' 打右人形（射程 9）
    else if (z.$E8 === POSE.BACK_R) r1167(w);      // J' 打右人形（射程 5）
  } else {                                         // $10F9 面向左
    r1680(w);                                      // M 杀左低位
    r138B(w);                                      // L/J 打左人形
  }
}
function r165D(w) {                                // M'(姿态 $0B) 杀右低位生物，射程 $08D9<=$6
  const z = w.z;
  if (!(z.$09CE & 0x80)) return;
  if (z.$E8 !== POSE.LOW_R || z.$08D9 > 6) return;
  r11C7(w); r11F1(w);                              // $166F/$1672
  z.$09CE = 0; z.$08D2 = 0x23;                     // 撤出场
}
function r1680(w) {                                // M(姿态 $05) 杀左低位生物，射程 $08DA<=$5，不加分
  const z = w.z;
  if (!(z.$09CF & 0x80)) return;
  if (z.$E8 !== POSE.LOW_L || z.$08DA > 5) return;
  r11C7(w);
  z.$09CF = 0; z.$08D3 = 0;
}
function r138B(w) {                                // 面向左时打左人形：L 射程 8，J 射程 5
  const z = w.z;
  if (!(z.$09CD & 0x80) || (z.$09CD & 0x40)) return;
  if (z.$E8 === POSE.THRUST_L) {
    if (z.$08D8 < 9) r1402(w);                     // $139F → $1402 击杀
    else if (z.$08D8 < 0x0C) r13BB(w);             // $13A6 → 空刺停顿
    return;
  }
  if (z.$E8 === POSE.BACK_L) {
    if (z.$08D8 < 6) r1402(w);                     // $13B4
    else if (z.$08D8 < 7) r13BB(w);                // $13B7 d==6 → 空刺停顿
  }
}
function r10FF(w) {                                // 面向右 L'($0A) 打右人形
  const z = w.z;
  if (!(z.$00E9 & 0x80) || (z.$00E9 & 0x40)) return;
  if (z.$08D7 >= 0x0D) return;
  if (z.$08DE === APOSE.R_WIND) { r1186(w); return; }   // $1112 对方正在起手 → 对拼
  if (z.$08D7 > 9) return;
  r111B(w);
}
function r1167(w) {                                // 面向右 J'($0C) 打右人形
  const z = w.z;
  if (!(z.$00E9 & 0x80) || (z.$00E9 & 0x40)) return;
  if (z.$08D7 >= 0x0A) return;
  if (z.$08DE === APOSE.R_WIND) { r1186(w); return; }   // $117A
  if (z.$08D7 <= 5) r111B(w);                      // $1183 → $111B
}
function r111B(w) {                                // 击杀右人形（$111B-$1149）
  const z = w.z;
  z.$08DE = APOSE.R_DEAD1; z.$09C5++;              // $111B/$1120
  r0A8F(w); r11C7(w); tone(w, 5);                  // $1123-$1129
  if (r11F1(w)) return;                            // 分数 +1（命中里程碑 → 直接重开本回合）
  z.$08DE = APOSE.R_DEAD2; z.$E8 = POSE.HIGH_R; r0A8F(w);   // $112F-$1138
  z.$00E9 |= 0x40;                                 // 标记已被击杀
  r11FE(w); tone(w, 2); r114F(w);
}
function r1402(w) {                                // 击杀左人形（$1402-$1430）
  const z = w.z;
  z.$09D1 = APOSE.L_DEAD1; z.$09D5++;              // $1402/$1407
  r0A8F(w); r11C7(w); tone(w, 5);
  if (r11F1(w)) return;
  z.$09D1 = APOSE.L_DEAD2; z.$E8 = POSE.HIGH_L; r0A8F(w);
  z.$09CD |= 0x40;
  r11FE(w); tone(w, 2); r114F(w);
}
function r114F(w) {                                // $114F：分数 $17 送一条命 + 派发下一个敌人
  if (score(w) === EXTRA_LIFE_AT) w.z.$09C2++;     // $115A
  r1854(w);
}
function r13BB(w) { r0303(w, 0x3C, 0x3C); }        // $13BB 空刺停顿（无效果）
function r11C7(w) { r0303(w, 0x96, 0x64); }        // $11C7 击杀停顿 ≈ 1 tick
function r11FE(w) { r0303(w, 0x1E, 0x1E); }        // $11FE 短停顿
function r1186(w) {                                // $1186 对拼：击退 + 无键时空转（真实代价）
  const z = w.z;
  r0303(w, 0x3C, 0x3C); z.$4E = (z.$4E + 1) & 0xFF; z.$09CB++; z.$08D0++;
  if (z.$09CB === 1) return;                       // $1198
  if (z.$09C5 <= 8) return;                        // $119E: 8 >= $09C5 就返回 ⇒ 只有杀满 9 个以后才有这段
  z.$08D0--; r1261(w); r0A8F(w);                   // $11A3-$11A9
  let n = 0;
  while (!w.abort && !w.keyQueue.length && n < 256 && z.$4E !== 0) {   // $11AC 无键 → 其余 actor 全速推进
    r1454(w); r14E4(w); r14A5(w); r1537(w); r154A(w);
    z.$4E = (z.$4E + 1) & 0xFF; n++;
  }
  burn(w, n * 300);                                // 这段不画帧 ⇒ 每轮只几百 cycles
  if (w.abort) return;
  z.$08D0--; r1261(w); r0A8F(w);                   // $11B8-$11BE
}// ---------- 10. 敌人对玩家的攻击 ----------
function r1261(w) {                                // 右人形攻击分派（按它的姿态 $08DE）
  const z = w.z;
  if (!(z.$00E9 & 0x80) || (z.$00E9 & 0x40)) return;    // $1264/$1266
  if (z.$08DE === APOSE.R_WIND) r1281(w);           // $126F
  else if (z.$08DE === APOSE.R_THRUST) r12D6(w);    // $1276
  else if (z.$08DE === APOSE.R_POINT) r131D(w);     // $127D
}
function r1281(w) {                                // 右人形起手姿态 $11：距离×玩家姿态的完整判定表
  const z = w.z, d = z.$08D7, e = z.$E8;
  if (d < 4) return r1340(w);                      // $1286 贴脸 → 被刺
  if (d < 6) { if (e === POSE.THRUST_R) return r1340(w); if (e === POSE.IDLE_R || e === POSE.BACK_R) return r1333(w); }
  if (d < 7) { if (e === POSE.IDLE_R || e === POSE.THRUST_R || e === POSE.BACK_R) return r1333(w); }
  if (d < 0x0A) { if (e === POSE.THRUST_R || e === POSE.BACK_R) return r1333(w); }
  if (d >= 0x0E) return;                           // $12C5 太远，什么都不会发生
  if (e === POSE.THRUST_R) r1333(w);               // $12CB
}
function r12D6(w) {                                // 右人形突刺姿态 $13
  const z = w.z, d = z.$08D7, e = z.$E8;
  if (d < 3 && e !== POSE.HIGH_R) return r1340(w);              // $12D6
  if (d < 4 && !(e >= 8 || e === 4)) return r1340(w);           // $12E6
  if (d < 5 && e === POSE.HIGH_R) return r1333(w);              // $12FA 高位刺格挡
  if (d < 6 && e === POSE.THRUST_R) return r1340(w);            // $130A 送上门
}
function r131D(w) {                                // 右人形指点姿态 $14：贴脸就打掉玩家的 L 键
  const z = w.z;
  if (z.$08D7 < 5) { z.$09C3 = 0; r0303(w, 0x5A, 0x5A); }       // $131D-$132D
}
function r1333(w) {                                // 格挡成功：停顿 + 把攻方顶开一层
  w.z.$08D0++;                                     // $133A
  r0303(w, 0x3C, 0x3C);                            // $1333
}
function r14E4(w) {                                // 左人形对玩家的攻击（$14E4-$1534）
  const z = w.z;
  if (!(z.$09CD & 0x80) || (z.$09CD & 0x40)) return;
  if (z.$09D1 === 0x1B) { if (z.$08D8 < 5) r1340(w); return; }             // $14F2/$151A
  if (z.$09D1 === 0x1C) {                                                       // $14F7/$1524
    if (z.$08D8 >= 5) return;
    if (z.$E8 === POSE.LOW_L) { r0303(w, 0x3C, 0x3C); return; }                  // $152F 下刺格挡
    return r1340(w);
  }
  if (z.$08D8 < 4) return r1340(w);                                            // $14FC
  if (z.$08D8 >= 5) return;
  const e = z.$E8;
  if (e >= 8 || e === POSE.HIGH_L || e === POSE.LOW_L) return;                 // $1508/$150E
  r0303(w, 0x3C, 0x3C);                                                        // $1512
}
function r1537(w) {                                // 右低位生物贴到 5 格内 = 直接吃刺（$1537）
  if (w.z.$09CE & 0x80) { if (w.z.$08D9 <= 5) r1340(w); }
}
function r154A(w) {                                // 左低位生物贴到 4 格内：打掉 L 键、计一次，满 4 次才吃刺
  const z = w.z;
  if (!(z.$09CF & 0x80)) return;
  if (z.$08DA > 4) return;
  z.$09C3 = 0;                                     // $1558
  r0303(w, 0x5A, 0x5A);                            // $155F
  z.$09CF = 0; z.$08D3 = 0;                        // $1564 这只撤走
  z.$09DF++;                                       // $156A
  if (z.$09DF >= 4) r1340(w);                      // $1574
}
function r1340(w) {                                // 被刺：定格 → 铃声 → 命数-1 → 重开本回合
  const z = w.z;
  if (w.abort) return;
  z.$E8 = POSE.STRUCK; r0A8F(w);                   // $1340-$1344
  r0303(w, 0x28, 0xC8); tone(w, 5);                // $1347/$134A
  z.$E8 = POSE.BLANK; z.$09DF = 0; r0A8F(w);       // $134D-$1354
  r11FE(w); z.$09C3 = 0x80; tone(w, 2);            // $1357/$135A/$135F
  r136B(w);                                        // 命数 -1
  w.abort = true;                                  // 原机 JMP $180D：本帧余下指令不再执行
  r180D(w);                                        // 重开本回合（不清分数/命数）
}
function r136B(w) {                                // $136B 命数-1；归零 → $09DE=0（本局结束）
  const z = w.z;
  z.$09C2--;
  if (z.$09C2 === 0) { r0303(w, 0xFF, 0xFF); z.$09DE = 0; }
}

// ---------- 11. 计分 / 里程碑 / 派敌 / 特殊出场 ----------
function r11F1(w) {                                // $11F1 分数 +1，然后 $1B76 里程碑
  const z = w.z;
  if (z.$09C0 === 255) z.$09C1++;
  z.$09C0 = (z.$09C0 + 1) & 0xFF;
  w.hitLog.push({ f: w.frame, kill: 1, score: score(w) });
  for (const [m, spd] of MILESTONES) {
    if (z.$09C0 === m) {
      w.speed = spd;                               // $0366 的速度参数
      w.abort = true; r180D(w);                    // $1BD4 → $180D 立刻重开本回合
      return true;
    }
  }
  return false;
}
function r1854(w) {                                // $1854 击杀后派发下一个敌人
  const z = w.z;
  if (z.$09C1 !== 0) { z.$09DD = 0x3C; r1A04(w); return; }        // 分数 >= 256
  if (z.$09C0 < 2) {                                                // 开局两个击杀：一次只来一个人形
    if (z.$09C0 & 1) { z.$08D1 = 0; z.$00E9 = 0; z.$09CD = 0x80; z.$09D1 = 0x18; }
    else { z.$08D0 = 0x20; z.$09CD = 0; z.$00E9 = 0x80; z.$08DE = APOSE.R_WIND; }
    r0A8F(w); return;
  }
  if ((z.$00E9 & 0xC0) === 0x80) { r0A8F(w); return; }             // 右人形还在场
  if ((z.$09CD & 0xC0) === 0x80) { r0A8F(w); return; }             // 左人形还在场
  z.$00E9 = 0x80; z.$09CD = 0x80;                                  // $1898 双开
  r1A78(w);
}
function r1A78(w) {                                // $1A78 击杀越多，两个出生点越外推
  const z = w.z, k = z.$09C5;
  if (k < 5) return;
  const n = k < 8 ? 1 : k < 0x0C ? 2 : k < 0x10 ? 3 : k < 0x14 ? 4 : 5;
  for (let i = 0; i < n; i++) { z.$08D0++; z.$08D1--; }
}
function r19D5(w) {                                // $19D5 特殊出场门（低位生物入场）
  const z = w.z;
  if (z.$09C5 === 5 || z.$09C5 === 0x0D || z.$09C5 === 0x16) { z.$09C5++; r1A36(w); return; }   // $19CF → $1A68
  if (z.$09D5 === 6 || z.$09D5 === 0x0B || z.$09D5 === 0x13 || z.$09D5 === 0x17) { z.$09D5++; r1A22(w); return; } // $19D2 → $1A6E
  if (z.$09C0 < 0x13 || (z.$09C0 & 1)) return;                      // $19F7 分数 >= $13 且为偶数
  z.$09DD = 0x0C; r1A04(w, true);                                   // $1A02
}
function r1A04(w, skipLoad) {                      // $1A04 脚本字节踩到门限 → 低位生物出场
  const z = w.z, eb = w.script[z.$4E];
  if (eb === z.$09DD) return r1A22(w);             // $1A11
  if (eb === 0x27 || eb === 0x54) return r1A36(w); // $1A18/$1A1F
}
function r1A22(w) {                                // 右低位生物出场（$1A22）
  w.z.$09CE = 0x80; w.z.$08D2 = 0x21; w.z.$09D2 = APOSE.RLOW_A;
  r0303(w, 0x6E, 0x6E);
}
function r1A36(w) {                                // 左低位生物出场（$1A36）
  w.z.$09CF = 0x80; w.z.$08D3 = 0x00; w.z.$09D3 = APOSE.LLOW_A;
  r0303(w, 0xB4, 0xB4);
}// ---------- 12. 生命周期 $0ADF / $1800 / $180D ----------
function r0ADF(w) {                                 // $0ADF 新游戏初始化（命 3、分数 0）
  const z = w.z;
  z.$09C2 = 3; z.$09C0 = 0; z.$09C1 = 0; z.$09CB = 0; z.$09DF = 0;
  z.$09C5 = 0; z.$09D5 = 0; z.$09C4 = 0; z.$09D6 = 0;
  z.$08D1 = 0; z.$08D3 = 0; z.$00E9 = 0;
  z.$09CD = 0; z.$09CE = 0; z.$09CF = 0;
  z.$08D0 = 0x1F; z.$08D2 = 0x1F; z.$09D0 = 0;
  z.$09C3 = 0xFF;
  z.$E3 = 0x40;                                     // $0B2C 开局面向右
  z.$E8 = 0x08; z.$ED = 0x11;                       // $0B30/$0B34 待机动 + 初始站位（随后 $180D 覆盖成 $10）
  z.$09D2 = 0x1F; z.$09D3 = 0x21;                   // $0B3A/$0B3D 两个低位生物的姿态初值
}
function r1800(w) {                                 // $1800 新游戏 → 直接进入回合初始化
  r0ADF(w);
  w.z.$09DE = 0xFF;
  w.z.$00E9 = 0x80;                                 // $180A
  r180D(w);
}
function r180D(w) {                                 // $180D 回合初始化（不清分数/命数）
  const z = w.z;
  z.$08D1 = 0; z.$09CE = 0; z.$09CF = 0; z.$08D3 = 0;
  z.$08D0 = 0x20; z.$08D2 = 0x20;
  z.$ED = 0x10;                                     // 玩家回中间
  z.$08C7 = 0;
  w.abort = false;
  w.hitLog.push({ f: w.frame, round: 1, score: score(w) });
}

// ---------- 13. 主循环 $1827 ----------
function tick(w) {
  w.frame++;
  if (w.state === 'boot' || w.state === 'instr') { tickPrologue(w); return; }
  if (w.state === 'title') {
    if (w.anyPress || w.input.key || w.keyQueue.length) {
      w.anyPress = false; w.input.key = ''; w.keyQueue.length = 0;
      w.state = 'playing';
      r1800(w);                                     // $1B49 PRESS ANY KEY → $16B0 → $1803
    }
    return;
  }
  if (w.state === 'over') {
    if (w.anyPress || w.input.key || w.keyQueue.length) {
      w.anyPress = false; w.input.key = ''; w.keyQueue.length = 0;
      restart(w);
    }
    return;
  }
  const z = w.z;
  w.abort = false;
  if (w.wait > 0) { w.wait--; return; }             // 原机阻塞在 JSR $0303 里：不读键也不推进脚本
  r0C16(w);
  r105F(w);
  r19D5(w);
  r1454(w);
  r14A5(w);
  r14C2(w);
  r10E2(w);
  if (!w.abort) r1261(w);                           // $1261 右人形攻击
  if (!w.abort) r14E4(w);                           // $14E4 左人形攻击
  if (!w.abort) r1537(w);                           // $1537 右低位生物贴身
  if (!w.abort) r154A(w);                           // $154A 左低位生物贴身
  if (!z.$09DE) {                                   // $1848 LDA $09DE / BNE $1827
    w.state = 'over';
    if (score(w) > w.best) { w.best = score(w); writeBest(w.best); }
    w.hitLog.push({ f: w.frame, gameover: 1, score: score(w) });
  }
  if (w.cycles >= CYC_PER_TICK) {                   // 延时/铃声折算成空转帧（时间守恒）
    w.wait = Math.floor(w.cycles / CYC_PER_TICK);
    w.cycles -= w.wait * CYC_PER_TICK;
  }
}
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

// ---------- 14. 盘明文引导流程（boot/instr 打字机，证据 = T18/S05-S08 明文） ----------
function tickPrologue(w) {
  w.bootChar++;
  const key = w.input.key || (w.anyPress ? 'N' : '');
  if (w.state === 'boot') {
    if (key === 'N') { w.state = 'title'; w.bootChar = 0; }
    else if (key === 'I') { w.state = 'instr'; w.bootChar = 0; }
  } else if (key) { w.state = 'title'; w.bootChar = 0; }   // instr: "TYPE A KEY WHEN YOU ARE READY."
  w.input.key = ''; w.anyPress = false;
}

// ---------- 15. 姿态 → 精灵（占位美术；真精灵在 $6000-$9AA8 条带里，P10 再抽） ----------
const SPRITE_EXTRA = {
  walkA: ['...#...', '..###..', '..#.#..', '..#.#..', '.#...#.', '.#...#.', '##....##', '.#....#.', '.#....#.', '..#..#..'],
  walkB: ['...#...', '...##..', '..#.#..', '..##...', '.#..#..', '#....#.', '##...##.', '.#...#..', '.#...#..', '..#..#..'],
  backStab: ['...##..', '...##..', '..####.', '.####..', '..##...##', '..##..#..', '..##.#...', '...##....', '...#.....', '...#.....'],
  lowStab: ['...##..', '...##..', '..###..', '..##...', '.##....', '###....', '.#.#...', '..##.#.#', '...#..##', '......#.', '......#.'],
  highStab: ['..#....', '..#.##.', '..####.', '..##...', '...#...', '...#...', '...#...', '...#...', '...#...', '.........'],
  struck: ['..#..#.', '..####.', '...##..', '..####.', '.##..##', '#......#', '##....##', '.#....#.', '.#....#.', '..#..#..'],
  fallen: ['........', '........', '........', '.....#..', '###..##.', '.#####..', '..#...#.', '###...##', '........', '........'],
  lungeL: null,   // 由 lunge 镜像而来
};
Object.assign(SPRITES, SPRITE_EXTRA);
SPRITES.lungeL = SPRITES.lunge.map(r => r.split('').reverse().join(''));   // 左侧突刺 = 右突刺水平镜像
// 玩家姿态 → 精灵名 + 是否镜像（bit6=1 面向右 = 不镜像；bit6=0 面向左 = 镜像）
function playerSprite(pose) {
  const f = (pose & 0x08) !== 0;                    // bit6 组（$08-$0E）面向右
  const base = pose & 0x07;
  const table = { 0: 'idle', 1: 'idle', 2: 'highStab', 3: 'backStab', 4: 'lunge', 5: 'lowStab', 6: 'walkA', 7: 'walkB' };
  if (pose === POSE.STRUCK) return { name: 'struck', face: 1 };
  if (pose === 0x09) return { name: 'walkB', face: 1 };
  if (pose === 0x0D) return { name: 'walkA', face: 1 };
  return { name: table[base] || 'idle', face: f ? 1 : -1 };
}
// actor 姿态 → 精灵名（右侧人形 $11-$17 / 左侧人形 $18-$1E / 低位生物 $1F-$22）
function actorSprite(pose) {
  if (pose >= 0x1F) return { name: pose <= 0x20 ? 'dog' : 'snake', face: pose <= 0x20 ? -1 : 1 };
  if (pose >= 0x1D) return { name: 'fallen', face: 1 };
  if (pose >= 0x18) return { name: (pose & 1) ? 'samari' : 'lunge', face: 1 };
  if (pose >= 0x11) return { name: (pose >= 0x16) ? 'fallen' : (pose & 1) ? 'pirate' : 'lungeL', face: -1 };
  return { name: 'idle', face: 1 };
}

// ---------- 16. 渲染（RGBA 280x192，绿色磷光观感） ----------
const WHITE = [255, 255, 255];
const GREEN_ON = [120, 255, 120];
const GREEN_DIM = [40, 90, 40];
const AMBER = [255, 170, 60];
const PX = p => 14 + (p - 5) * 9;                   // 原机坐标 5..28 → 屏幕 x
const GROUND = 138, LOWY = 158;
function render(world, buf) {
  buf.fill(0);
  if (world.state === 'boot' || world.state === 'instr') {
    const src = world.state === 'boot' ? BOOT_TEXT : INSTR_TEXT;
    const remain = world.bootChar | 0;
    let n = 0, y = 16;
    for (const line of src) {
      if (n >= remain) break;
      drawText(buf, line.slice(0, remain - n), 8, y, GREEN_ON);
      n += line.length + 1; y += 9;
    }
    return;
  }
  if (world.state === 'title') {
    if (world.assets) {
      buf.set(decodeTitlePage(world.assets));
      drawText(buf, 'PRESS ANY KEY TO START', 55, 172, AMBER);
      return;
    }
    drawText(buf, 'SWASHBUCKLER', 62, 40, GREEN_ON);
    drawText(buf, 'THE YEAR IS 1683, THE PLACE IS THE', 28, 60, GREEN_DIM);
    drawText(buf, 'SHIP OF THE PIRATE CAPTAIN.', 40, 76, GREEN_DIM);
    drawText(buf, "SO EN GARDE... AND GOOD LUCK...", 36, 96, GREEN_DIM);
    drawText(buf, 'A/D MOVE  S TURN  K GUARD', 60, 120, GREEN_DIM);
    drawText(buf, 'L THRUST  M LOW  I HIGH  J BACK', 52, 130, GREEN_DIM);
    drawText(buf, 'PRESS ANY KEY TO START', 68, 148, GREEN_ON);
    return;
  }
  const z = world.z;
  // 甲板纹理 + 地平线
  for (let y = GROUND + 14; y < H; y++) for (let x = 0; x < W; x++) if (((x ^ y) & 1) === 0) setPx(buf, x, y, GREEN_DIM);
  for (let x = 0; x < W; x++) setPx(buf, x, GROUND + 12, GREEN_DIM);
  // HUD：$1A48 用 $09C2 画一位命数数字（半逆），这里画文字
  drawText(buf, 'SCORE ' + score(world), 6, 4, GREEN_ON);
  drawText(buf, 'HIGH ' + world.best, 200, 4, GREEN_DIM);
  drawText(buf, 'LIVES ' + z.$09C2, 6, 14, z.$09C2 <= 1 ? AMBER : GREEN_ON);
  if (!z.$09C3) drawText(buf, 'THRUST LOCKED', 170, 14, AMBER);   // $09C3=0 ⇒ L 键退化成 J
  // 右人形($00E9/$08DE/$08D0)
  if (z.$00E9 & 0x80) drawActor(buf, world, actorSprite(z.$08DE), PX(z.$08D0), GROUND, z.$00E9 & 0x40);
  // 左人形($09CD/$09D1/$08D1)
  if (z.$09CD & 0x80) drawActor(buf, world, actorSprite(z.$09D1), PX(z.$08D1), GROUND, z.$09CD & 0x40);
  // 右低位生物($09CE/$09D2/$08D2)、左低位生物($09CF/$09D3/$08D3)
  if (z.$09CE & 0x80) drawSprite(buf, SPRITES[actorSprite(z.$09D2).name], PX(z.$08D2) - 4, LOWY, -1, GREEN_ON);
  if (z.$09CF & 0x80) drawSprite(buf, SPRITES[actorSprite(z.$09D3).name], PX(z.$08D3) - 4, LOWY, 1, GREEN_ON);
  // 玩家
  const ps = playerSprite(z.$E8);
  const struck = z.$E8 === POSE.STRUCK;
  drawSprite(buf, SPRITES[ps.name] || SPRITES.idle, PX(z.$ED) - 4, GROUND - 6, ps.face, struck ? WHITE : GREEN_ON);
  // 剑尖提示（姿态 $04/$0A/$03/$0C/$05/$0B 才有剑尖，射程可视化）
  if ([0x04, 0x0A, 0x03, 0x0C].indexOf(z.$E8) >= 0) {
    const dir = ps.face, y = GROUND + 1;
    for (let i = 0; i < 22; i++) setPx(buf, PX(z.$ED) + dir * (6 + i), y, GREEN_ON);
  } else if (z.$E8 === 0x05 || z.$E8 === 0x0B) {
    for (let i = 0; i < 18; i++) setPx(buf, PX(z.$ED) + ps.face * (6 + i), LOWY + 3, GREEN_ON);
  } else if (z.$E8 === 0x02 || z.$E8 === 0x0E) {
    for (let i = 0; i < 12; i++) setPx(buf, PX(z.$ED) + ps.face * (4 + i), GROUND - 16 + (i >> 1), GREEN_ON);
  }
  if (world.state === 'over') {
    drawText(buf, 'GAME OVER', 106, 80, GREEN_ON);
    drawText(buf, 'PRESS ANY KEY TO RETRY', 70, 94, GREEN_DIM);
  }
  return buf;
}
function drawActor(buf, world, sp, x, y, dead) {
  const def = SPRITES[sp.name] || SPRITES.idle;
  drawSprite(buf, def, x - 4, y - 6, sp.face, dead ? GREEN_DIM : GREEN_ON);
}
// ---------- 17. 反射式 bot（确定性自检/演示用；口径完全按 $10E2 的射程表） ----------
function botKey(w) {
  const z = w.z, faceR = () => (z.$E3 & 0x40) !== 0;
  const Rlow = (z.$09CE & 0x80) ? z.$08D9 : 99;      // $165D 射程 6，$1537 贴脸 5 = 被刺
  const Llow = (z.$09CF & 0x80) ? z.$08DA : 99;      // $1680 射程 5，$154A 贴脸 4 = 打掉 L 键
  const Rhum = ((z.$00E9 & 0xC0) === 0x80) ? z.$08D7 : 99;   // $10FF 射程 9
  const Lhum = ((z.$09CD & 0xC0) === 0x80) ? z.$08D8 : 99;   // $138B 射程 8
  if (Rlow <= 9 && Rlow <= Llow) return faceR() ? 'M' : 'S';
  if (Llow <= 9) return faceR() ? 'S' : 'M';
  if (Rhum <= Lhum) {
    if (Rhum > 9) return 'D';                         // 追：D 递增 $ED 逼近右侧目标
    if (!faceR()) return 'S';
    if (Rhum >= 7) return 'L';                        // $10FF 射程 9 内突刺
    return 'K';                                       // 收势待机：$1281 的 $08 组能格挡 $11 起手
  }
  if (Lhum > 9) return 'A';                           // 追：A 递减 $ED 逼近左侧目标
  if (faceR()) return 'S';
  return Lhum < 9 ? 'L' : 'K';
}
function press(w, ch) { const k = KEYMAP[ch]; if (k) w.keyQueue.push(k); return w; }

// ---------- 18. 存储（headless 安全） ----------
function readBest() {
  try { if (typeof localStorage !== 'undefined') return Number(localStorage.getItem('swashbuckler.best') || 0); } catch (e) { /* noop */ }
  return 0;
}
function writeBest(v) {
  try { if (typeof localStorage !== 'undefined') localStorage.setItem('swashbuckler.best', String(v)); } catch (e) { /* noop */ }
}
function hash16(buf) {
  let h = 0;
  for (let i = 0; i < buf.length; i++) h = (h * 33 + buf[i]) >>> 0;
  return h.toString(16).padStart(8, '0');
}
// 引导页/标题页用一次性按键语义，对局中才走 ML 的键锁存队列
function step(w, k) {
  if (w.state === 'boot') w.input.key = 'N';
  else if (w.state === 'title') w.anyPress = true;
  else if (k) press(w, k);
  tick(w);
}
function scriptRun(seed, frames, script) {
  const w = makeWorld(seed);
  for (let f = 0; f < frames; f++) step(w, script[f]);
  const buf = new Uint8ClampedArray(W * H * 4);
  render(w, buf);
  return { score: score(w), lives: w.z.$09C2, state: w.state, frame: w.frame, hash: hash16(buf),
    kills: w.hitLog.filter(h => h.kill).length, rounds: w.hitLog.filter(h => h.round).length,
    over: w.hitLog.filter(h => h.gameover).length };
}
function botRun(seed, frames) {
  const probe = makeWorld(seed);
  const script = [];
  for (let f = 0; f < frames; f++) {
    const k = probe.state === 'playing' ? botKey(probe) : '';
    script[f] = k;
    step(probe, k);
  }
  return script;
}
function bufferAscii(buf) {
  if (!buf) return;
  const ch = ' .:-=+*#%@';
  for (let y = 0; y < H; y += 4) {
    let line = '';
    for (let x = 0; x < W; x += 4) {
      let on = 0;
      for (let yy = y; yy < y + 4; yy++) for (let xx = x; xx < x + 4; xx++) { const o = (yy * W + xx) * 4; if (buf[o] > 60) on++; }
      line += ch[Math.min(9, ((on / 16) * 10) | 0)];
    }
    console.log(line.replace(/ +$/, ''));
  }
}
if (typeof require !== 'undefined' && require.main === module && process.argv.includes('--headless')) {
  const frames = Number(process.argv[process.argv.indexOf('--headless') + 1] || 900);
  const seed = Number(process.argv[process.argv.indexOf('--headless') + 2] || 42);
  const script = botRun(seed, frames);
  const r = scriptRun(seed, frames, script);
  console.log(JSON.stringify(r));
  const w = makeWorld(seed);
  for (let f = 0; f < frames; f++) step(w, script[f]);
  const buf = new Uint8ClampedArray(W * H * 4);
  render(w, buf);
  bufferAscii(buf);
}
const API = { makeWorld, tick, render, botKey, press, step, score, restart, scriptRun, botRun, hash16, bufferAscii,
  W, H, SPRITES, POSE, APOSE, KEYMAP, MILESTONES, readBest, writeBest };
if (typeof module !== 'undefined') module.exports = API;
if (typeof window !== 'undefined') window.Swash = API;