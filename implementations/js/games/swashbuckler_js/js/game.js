/* Swashbuckler — 玩法引擎（P9：ML 口径 ／ P10：真实精灵渲染）
 * ===================================================================
 * 本文件不再是从盘明文猜玩法的 P6 原型，而是把 apple2js 动态取证拿到的
 * **原机 ML（$0A00-$1FFF）逐条搬进 JS**：
 *   · 变量名 = 原机地址（z.$09C2 就是原机的 $09C2）
 *   · 函数名 rXXXX = 原机例程地址（r1340 = $1340 被刺处理）
 *   · 每条规则的注释给出证据地址；只有明确写「推断」的地方才是猜测
 * 证据链与反汇编见 docs/P8_DYNAMIC.md（§3 运行时结构 / §6 键驱动实测 / §7 玩法铁证）。
 * 版权卫生（P12 修订，口径同 P10 派生资产）：$1D00 脚本表（256B）与 $1E80 步进表（96B）
 * 已从内存镜像逐字节提取内嵌。实断：两表 = 盘面静态数据（boot 阶段该页仍是填充值，
 * 开局前由装载器装入；跨独立运行逐字节相同；游戏代码全程只读，唯一写入者=装载器），
 * 且全机无 RNG（$4E 仅 INC，$0ADF 不重置）⇒ 同输入必同局面。$1E00/$1E08/$1E40/$1E48 原值保留。
 *
 * 一 tick = 原机主循环 $1827 的一次迭代 ≈ 75K cycles（P8b 实测）。
 * =================================================================== */
'use strict';

const W = 280, H = 192;

// ---------- P10 真实精灵（gen/sprites.gen.js：从原机 $6000-$9AA8 提取，$0A55/$0A15/$0A30 口径） ----------
// 浏览器：index.html 先加载 sprites.gen.js ⇒ 全局 SWASH_SPRITES；Node/测试：相对路径 require。
let SPR0 = (typeof globalThis !== 'undefined' && globalThis.SWASH_SPRITES) || null;
if (!SPR0 && typeof require === 'function') {
  for (const p of ['../gen/sprites.gen.js', '../../gen/sprites.gen.js']) {
    try { SPR0 = require(p); break; } catch (e) { /* 该路径不适用 */ }
  }
}

// ---------- P26 背景页派生资产（gen/hires_bg.gen.js：golden 抓帧 f0 纯背景 = HGR page1 8192B） ----------
let HIRESBG_B64 = (typeof globalThis !== 'undefined' && globalThis.SWASH_HIRES_BG) ? globalThis.SWASH_HIRES_BG.b64 : null;
if (!HIRESBG_B64 && typeof require === 'function') {
  for (const p of ['../gen/hires_bg.gen.js', '../../gen/hires_bg.gen.js']) {
    try { HIRESBG_B64 = require(p).b64; break; } catch (e) { /* 该路径不适用 */ }
  }
}
const HIRES_BG = HIRESBG_B64 ? b64ToBytes(HIRESBG_B64) : new Uint8Array(8192);
let SPR_CACHE = null;
function spriteSheet() {
  if (SPR_CACHE) return SPR_CACHE;
  if (!SPR0) return null;
  SPR_CACHE = SPR0.poses.map(q => ({ p: q.p, xoff: q.xoff, wb: q.wb, row0: q.row0, rows: q.rows, on: q.on, bytes: b64ToBytes(q.b64) }));
  return SPR_CACHE;
}
// P47 字形条带（sprites.gen.js glyphs ← ROM $1F00 步长8，2026-12-17 双页 golden 对拍归因）：
// $19AA 分数条带：$F9=$0E 起 5 位十进制补零（'0'=斜杠字形 '/'），$1A48 命数条带：$F9=$22，$09C2+0x30。
// $1953 绘制环 = 每字符一列、行 $A0..$A7 共 8 字节 STORE（含 $00 收尾行），经 $E3 bit7 双页各画一遍。
const GLYPHS = SPR0 && SPR0.glyphs ? b64ToBytes(SPR0.glyphs) : null;

// ---------- 1. 时序模型（$0303 延时 = 双层减法循环） ----------
const CYC_PER_TICK = 75000;                 // 一次主循环迭代 ≈ 75K cycles（$0C16 轮询点实测）
function delayCycles(p50, x) {              // $0303: 内层 DEX/BNE ≈5cy × $50，外层 ≈12cy × X
  return 7 + x * (p50 * 5 + 12);
}
function burn(w, cycles) { w.cycles += cycles; }        // 溢出在 tick 末折算成 wait 帧
function r0303(w, p50, x) { burn(w, delayCycles(p50, x)); }
function tone(w, n) { burn(w, n * 20); if (w.onTone) w.onTone(n); }   // $FCA8 BELL × n；onTone 可选音频钩子（不改时序/确定性）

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
// P15 质量项（有意偏离原机，见 docs/P8_DYNAMIC §7.20）：攻击姿态保持上限。
// 原机攻击姿态（THRUST/BACK/LOW）无任何超时：刺出后即便完全松键，$E8 永远保持出招态，
// 主循环 $10E2 每帧判定 → 敌人一走进射程就被"空砍"击杀（挂机地雷）。原机靠玩家持续按键
// + 键盘自动重复掩盖该行为；网页版触屏/单键场景没有重复流，故加衰减：连续 POSE_HOLD
// 帧无键则自动回落待机姿态。8 帧 ≈ 0.5s，大于原机键重复间隔（30cps ≈ 2 tick），不影响正常连打。
const POSE_HOLD = 8;
const ATK_POSES = new Set([0x04, 0x0A, 0x03, 0x0C, 0x05, 0x0B]);  // THRUST_L/R BACK_L/R LOW_L/R
const EXTRA_LIFE_AT = 0x17;             // $1156: 分数 == $17 加一条命
const SPEAR_AT = 0x14;              // P40 长枪兵皮肤门槛：胜 20 场（手册 new pirates appear）
const KEYMAP = { A: 0xC1, D: 0xC4, S: 0xD3, I: 0xC9, J: 0xCA, K: 0xCB, L: 0xCC, M: 0xCD };

// P12 真表（从 fin_end 内存镜像逐字节提取；结构性质，§7.19）：
// · $1D00 脚本表 256B：255 个不同值 ≈ 近置换；脚本游标 $4E 每主循环 +1，256 回绕。
// · $1E80 步进表 96B：bit7=0 原地 / bit7,6=1,0 退避 / 1,1 逼近；&$1F=pose。
//   右半段 [1,47] pose∈{17,18,19,20}，左半段 [49,95] pose∈{24,25,26,27,28}；
//   游标初值取 $1E40/$1E48 长度表，段内 ≤7 步递减 ⇒ 索引永不越出两半段（实机 = LDA $1E80,Y）。
const SCRIPT_TABLE = [
  0x41, 0x2b, 0x9a, 0xa1, 0x43, 0x37, 0xf7, 0x86, 0x3a, 0x5e, 0xc8, 0xa5, 0x8e, 0xa2, 0xc1, 0x1c,
  0xb9, 0x14, 0x33, 0xbf, 0xa9, 0x75, 0x13, 0x72, 0x42, 0x1d, 0xc7, 0xcf, 0xc4, 0x3d, 0x95, 0x27,
  0x80, 0x84, 0xf2, 0xce, 0x99, 0xa6, 0xfb, 0x7c, 0x2a, 0xca, 0xaf, 0x16, 0xfa, 0xad, 0x40, 0x4e,
  0x35, 0x68, 0xe2, 0x46, 0xac, 0x07, 0x23, 0x02, 0x6e, 0xb6, 0xf3, 0x85, 0x63, 0x0a, 0x52, 0xd0,
  0x9d, 0x74, 0xc2, 0xda, 0x2d, 0x71, 0x0b, 0x88, 0xd9, 0x9c, 0x8c, 0x20, 0x67, 0x83, 0x79, 0x2c,
  0x5b, 0xb3, 0x4c, 0x62, 0xdd, 0xf4, 0x6d, 0x87, 0x59, 0xc5, 0xf1, 0xf5, 0x81, 0x7f, 0x3b, 0xc9,
  0x66, 0xbc, 0x12, 0x57, 0x10, 0x53, 0xe8, 0x09, 0xaa, 0x21, 0x49, 0xc0, 0x8b, 0x2e, 0x9e, 0x6b,
  0x45, 0xa3, 0x82, 0x00, 0x6f, 0xc6, 0x6a, 0xab, 0x03, 0x15, 0x58, 0x06, 0x08, 0xe4, 0xdc, 0x78,
  0xed, 0xd5, 0xfe, 0x9f, 0xa7, 0x0e, 0xfc, 0xbd, 0xff, 0x0c, 0xb0, 0xb7, 0x4d, 0xd6, 0x0d, 0xd8,
  0xb2, 0x32, 0xef, 0xde, 0x5f, 0xf8, 0x69, 0x7d, 0x7b, 0xba, 0xb4, 0x6c, 0x48, 0x92, 0xec, 0xe9,
  0xbe, 0x28, 0xe7, 0xfd, 0x17, 0x7a, 0x11, 0x8a, 0x56, 0x22, 0x04, 0xc3, 0x8d, 0x34, 0xf6, 0x2f,
  0x01, 0x26, 0x29, 0x24, 0x7e, 0x30, 0x5a, 0x76, 0xeb, 0xe1, 0x60, 0x61, 0x96, 0x3f, 0x4b, 0x77,
  0xb1, 0xf9, 0xd4, 0xe6, 0xd1, 0x90, 0x3c, 0x94, 0x97, 0xe3, 0x93, 0x50, 0x05, 0x5c, 0x89, 0xee,
  0xdf, 0x51, 0x73, 0xd3, 0x36, 0x1f, 0xd2, 0x39, 0xf0, 0xe0, 0xb8, 0x25, 0xbb, 0x8f, 0xb5, 0xdb,
  0x0f, 0x38, 0xd7, 0x3e, 0x4a, 0x64, 0xcb, 0x91, 0xa8, 0x55, 0x54, 0xcc, 0xa4, 0x65, 0x1e, 0x4f,
  0x1a, 0x5d, 0x47, 0xa0, 0x1b, 0x9b, 0x98, 0xcd, 0x31, 0xe5, 0x70, 0x18, 0xae, 0xea, 0x44, 0x00,
];
const STEP_TABLE = [
  0xd3, 0xd2, 0xd1, 0xd1, 0xd2, 0xd1, 0xd1, 0xd1, 0x93, 0x94, 0x93, 0x92, 0x91, 0x91, 0x91, 0x91,
  0x11, 0xd1, 0xd1, 0xd1, 0x92, 0x94, 0x93, 0x91, 0x11, 0xd1, 0xd1, 0xd1, 0xd1, 0xd1, 0xd1, 0x12,
  0xd2, 0xd1, 0xd2, 0xd1, 0xd2, 0xd1, 0xd2, 0xd1, 0xd1, 0xd1, 0x92, 0x91, 0x91, 0xd1, 0xd2, 0xd1,
  0x19, 0x18, 0xda, 0x19, 0x18, 0xda, 0x19, 0xdb, 0x98, 0x18, 0x19, 0x9a, 0xdb, 0xdb, 0xdb, 0xdb,
  0xda, 0x18, 0xda, 0x19, 0x18, 0x18, 0xdb, 0xdb, 0x18, 0xd8, 0x1a, 0x19, 0xd8, 0xdb, 0x19, 0xdb,
  0xdb, 0xdb, 0xdb, 0xdb, 0xdb, 0xd8, 0x1a, 0x19, 0x9b, 0x1c, 0x9b, 0x19, 0x1a, 0x18, 0x99, 0x18,
];

// （P10：P6 时代的占位剪影／normalize／mirror 已退役——真实精灵在 gen/sprites.gen.js，
//   pose 号 = 原机 $1700 指针表索引，直接查表绘制，见 §15/§16。）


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
    $08DE: 0x12,        // 右人形姿态（golden 开局真值：r0A8F 前由开局脚本写成 $12）
    $09C0: 0, $09C1: 0, // 分数 16 位小端（$11F1 击杀 +1）
    $09C2: 3,           // 命（$0AE1 = 3）
    $09C3: 0xFF,        // L 键门禁（$0B1B=$FF；被刺=$80 $135C；低位生物贴脸=0 $1558/$1326）
    $09C4: 0,           // 右人形脚本门 bit7=进入步进段 bit6=段内（$1086/$1213/$1223）
    $09C5: 0,           // 右人形击杀计数（$1120）
    $09C7: 0,                       // 右人形步进段游标（$1252 段长、$124C 递减，golden 残值 0）
    $09C8: 0xD2,                     // 右人形步进段残值字节（=开局 walk-in 从 $1E80 消费的最后一步 $D2；golden 24 帧恒 210，只写不读，见 P27）
    $09C9: 0x01,                     // 步进段计时残值（golden 恒 1；非渲染，段运行期被 r121E 覆盖，见 P27）
    $09CA: 0,           // BELL 计数（$11D3）
    $09CB: 0,           // 键后计数/对拼计数（$0C25 清、$118F 增）
    $09CD: 0x80,        // 左人形：bit7=在场 bit6=已被击杀（$1427 置位）
    $09D1: 0x19,        // 左人形姿态（golden 开局真值：开局前脚本 $12/$19；r0ADF/r180D 不写这两处）
    $09D2: 0x1F,        // 右低位生物姿态（$14B3/$14BB 在 $1F/$20 间交替）
    $09D3: 0x21,        // 左低位生物姿态（$14D0/$14D8 在 $21/$22 间交替）
    $09D5: 0,           // 左人形击杀计数（$1407）
    $09D6: 0,           // 左人形脚本门（$1488/$1589）
    $09D7: 0, $09D8: 0, $09D9: 0,  // 左人形步进段（$1594/$15C5）
    $09DA: 0,           // 右人形停顿倒计时（$15DA）
    $09DB: 0x84,        // 左人形停顿倒计时（$161C）——P47g golden 开局真值（p47e：左人形 t6 才在场，
                        // 在场后 t10 首步=表姿 0x1A，倒推在场首拍前残值 0x84；左在场前 r1454 冻结不递减）
    $09DD: 0,           // 低位生物出场门限（$18CA/$1A04）
    $09DF: 0,           // 左低位生物贴脸计数，满 4 = 被刺（$156A/$1351）
    $09CE: 0x00,        // 右低位生物在场旗（bit7）
    $09CF: 0x00,        // 左低位生物在场旗（bit7）
    $09DE: 0xFF,        // 本局进行旗（$1805=$FF，$137D=0 → game over）
  };
}
// P19 视觉层状态：只影响 render，不参与 tick/计分/确定性。
// 原机 r0A8F 一次主循环可出多帧；网页每 tick 只 render 一次，命中序列会被压成一帧。
// 这里把“刺中那一刻”保留下来，并把倒地拆成 DEAD1→DEAD2 两段显示。
function makeFx() {
  return { hit: null, deathR: null, deathL: null, player: null, struck: null };
}
function makeWorld(seed) {            // P12：真表后世界与 seed 无关（实机无 RNG），签名保留兼容
  const s = seed || 1; void s;
  return {
    frame: 0, state: 'boot',          // boot | instr | title | playing | over
    z: makeZP(),
    script: SCRIPT_TABLE,              // $1D00 真表（P12，盘面静态）
    steps: STEP_TABLE,                 // $1E80 真表（P12，盘面静态）
    speed: 0x09,                       // $0366 的速度参数（里程碑改写）
    cycles: 0, wait: 0,                // 时序：本 tick 已耗 cycles / 还需空转的 tick
    keyQueue: [],                      // 键盘锁存（原机 $C000 只保留最后一个键）
    pressed: '',                       // 浏览器侧一次性边沿（标题页开局用）
    input: { key: '' },                // boot/instr 打字机流程用的文本键
    anyPress: false,
    best: 0,
    assets: null,
    bootChar: 0,
    poseHold: 0,                       // P15：攻击姿态已连续保持的无键帧数
    hitLog: [],                        // 验证用事件流水（确定性）
    lowKills: { snake: 0, dog: 0 },   // P38 回归守卫：蛇/犬低位生物累计击杀（不参与玩法语义）
    fx: makeFx(),                      // P19 视觉层：命中火花/刺姿保持/倒地残影（不改模拟状态）
    drawFrames: 0,                     // $0A8F 出帧次数（原机一迭代可出多帧）
    hires: { par: 0, p1: null, p2: null },  // P30/P47 双缓冲页模型（PAGE1/PAGE2 真缓冲 + 画页奇偶，见 renderHires）
  };
}
function restart(w) {   // $16B0 → $1803：新开局（保留 best）
  if (score(w) > w.best) { w.best = score(w); writeBest(w.best); }
  w.z = makeZP(); w.cycles = 0; w.wait = 0; w.keyQueue.length = 0;
  w.speed = 0x09; w.poseHold = 0; w.hitLog = []; w.frame = 0; w.fx = makeFx(); w.drawFrames = 0;
  w.hires = { par: 0, p1: null, p2: null };  // P30/P47：新一局清双缓冲（见 renderHires）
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
  // P26 补全（golden $0B43 反汇编实证，/tmp/golden_0b40.bin $B90-$C08）：
  // 旧实现只实现前四段，后面五个钳位/推开段全缺 ⇒ JS R08 停在 32($20) 而非 golden 30($1E)。
  if (z.$08D0 < 7) z.$08D0 = 7;                                 // $0B90-$0B9C 下限（下限分支跳过上限）
  else if (z.$08D0 >= 0x1E) z.$08D0 = 0x1E;                     // $0B9F-$0BA8 上限 $1E
  if (z.$08D8 <= 2) {                                           // $0BAB-$0BB7 左人形贴脸推它
    z.$08D1 = (z.$08D1 - 1) & 0xFF;                             // $0BB2 dec
    if (z.$08D1 === 0) z.$ED = (z.$ED + 1) & 0xFF;              // $0BB5/$0BB7：DEC 归零才拉回玩家
  }
  // P48 勘正（p48 golden blit#1096/#1276 实锤 + $0BB9-$0BCA 反汇编）：BMI 支跳 $0BC2 直接 INC，
  // **绕过 $0BBE CMP 下限**；$0BC8 回边也只回 INC。⇒ 负值 INC 到 bit7 清零（恒落在 $00）即完，下限不再碰；
  // 只有非负且 =0 才走 CMP#1→BCS 不成立→INC 到 1。旧模型两段顺跑，wrap 现场会多 +1（JS=1 vs 真机=0）。
  if ((z.$08D1 & 0x80) !== 0) {                                  // $0BBC BMI → $0BC2；$0BC8 BMI 回边
    do { z.$08D1 = (z.$08D1 + 1) & 0xFF; } while ((z.$08D1 & 0x80) !== 0);
  } else if (z.$08D1 < 1) {                                      // $0BBE/$0BC0/$0BC2：仅 0 → INC
    z.$08D1 = (z.$08D1 + 1) & 0xFF;
  }
  if (z.$08D9 <= 2) {                                           // $0BD1-$0BE2 右低位贴脸推它
    z.$08D2 = (z.$08D2 + 1) & 0xFF;                             // $0BD8 inc
    if (z.$08D2 >= 0x1E) z.$ED = (z.$ED - 1) & 0xFF;            // $0BDB-$0BE2：顶右边界玩家被拉回
  }
  if (z.$08D2 < 7) z.$08D2 = 7;                                 // $0BE4-$0BED 下限 7
  else if (z.$08D2 >= 0x1E) z.$08D2 = 0x1E;                     // $0BF3-$0BFC 上限 $1E
  if (z.$08D3 >= 0x21) z.$08D3 = 0x21;                          // $0BFF-$0C08 左低位上限 $21
}
function r0A8F(w) {                // $0A8F：物理 + 双缓冲出帧 + 5 个 actor 的绘制派发
  w.drawFrames++;
  refreshDisplay(w);   // P47：blit 间隔的文本写 ⇒ 入口把显示条带当前值刷到已有双页（见 putStripes 注）
  // P47 捕获语义：真机在 $0A8F 第一条指令（sta $EF）即采样，$0B43 尚未跑 ⇒ 快照须在钳位前。
  // 双页拷贝开销大，仅 w.snapPages=1 时做（golden 对拍 harness 开启；不参与确定性/渲染）。
  if (w.snapPages && w.hires) {
    const h = w.hires;
    w.pageSnap = { i: w.drawFrames, p1: h.p1 ? h.p1.slice() : null, p2: h.p2 ? h.p2.slice() : null, fld: Object.assign({}, w.z) };
  }
  r0B43(w);
  // P22：可选 onFrame 旁路钩子（golden 对拍用；同 onTone 先例，不参与确定性/渲染，默认无操作）
  if (w.onFrame) w.onFrame(w, w.drawFrames);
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
  const k = latchKey(w);
  if (!k) {                                   // $0C19 BPL $0C69：无键 → 只 INC $4E
    z.$E3 |= 0x80; z.$EC |= 0x80;
    z.$4E = (z.$4E + 1) & 0xFF;
    // P15 质量项：攻击姿态超时回落（原机无此逻辑，见 POSE_HOLD 定义处注释）
    if (ATK_POSES.has(z.$E8) && ++w.poseHold >= POSE_HOLD) {
      z.$E8 = (z.$E3 & 0x40) ? POSE.IDLE_R : POSE.IDLE_L;
      w.poseHold = 0;
    }
    return;
  }
  r0C1B(w, k);
}
// $0C1B 入口：跳过 $0C16 的 BIT 守卫直接进键支路（LDA $C000→$FE / STA $C010 / $09CB=0）。
// P11：$11C1/$13F6（$1186/$13BB 快循环收尾）JMP 到这里 ⇒ 结束快循环的键在【本帧】解码。
function r0C1B(w, k) {
  const z = w.z;
  const faceR = () => (z.$E3 & 0x40) !== 0;
  z.$FE = k; z.$09CB = 0; w.poseHold = 0;                      // $0C1E-$0C25
  if (w.fx) w.fx.player = null;                                // P19：新按键立即取消刺姿保持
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
  const s = w.steps[z.$09C7]; z.$09C8 = s;            // 实机 LDA $1E80,Y；Y∈[1,47]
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
    z.$09D7 = STEP_LEN_L[w.script[z.$4E] & 7];        // $15CB → $1E48 长度表（值 55-95 → 落在表后半）
    z.$09D9 = 8;
  }
  r1597(w);
}
function r1597(w) {
  const z = w.z;
  z.$09D9--;                                           // $1597 每次进入都递减
  if (z.$09D9 === 0) { z.$09D6 &= 0xBF; r146E(w); return; }   // $159C 出段
  const s = w.steps[z.$09D7]; z.$09D8 = s;            // 实机 LDA $1E80,Y；Y∈[49,95]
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
  spawnLowHitFx(w, 'R', z.$08D2);                  // P19：低位生物只给命中火花
  w.lowKills.snake++;                              // P38 回归守卫（蛇=右低位，计分照常 r11F1）
  r11C7(w); r11F1(w);                              // $166F/$1672
  z.$09CE = 0; z.$08D2 = 0x23;                     // 撤出场
}
function r1680(w) {                                // M(姿态 $05) 杀左低位生物，射程 $08DA<=$5，不加分
  const z = w.z;
  if (!(z.$09CF & 0x80)) return;
  if (z.$E8 !== POSE.LOW_L || z.$08DA > 5) return;
  spawnLowHitFx(w, 'L', z.$08D3);                  // P19：左低位生物只给命中火花
  w.lowKills.dog++;   // P38 回归守卫：左低位恒为犬（P43 红线：P40 手绘蝎子已摘除）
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
  spawnHumanoidHitFx(w, 'R', z.$08D0, z.$E8);      // P19：命中帧保留刺姿 + 受击/倒地残影
  r0A8F(w); r11C7(w); tone(w, 5);                  // $1123-$1129
  if (r11F1(w)) return;                            // 分数 +1（命中里程碑 → 直接重开本回合）
  z.$08DE = APOSE.R_DEAD2; z.$E8 = POSE.HIGH_R; r0A8F(w);   // $112F-$1138
  z.$00E9 |= 0x40;                                 // 标记已被击杀
  r11FE(w); tone(w, 2); r114F(w);
}
function r1402(w) {                                // 击杀左人形（$1402-$1430）
  const z = w.z;
  z.$09D1 = APOSE.L_DEAD1; z.$09D5++;              // $1402/$1407
  spawnHumanoidHitFx(w, 'L', z.$08D1, z.$E8);      // P19：左镜像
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

// ---------- 9b. P19 命中呈现（视觉层；不改 z、不改时序、不进 hitLog） ----------
function ageFx(w) {
  const fx = w.fx; if (!fx) return;
  if (fx.hit && ++fx.hit.age >= fx.hit.ttl) fx.hit = null;
  if (fx.player && ++fx.player.age >= fx.player.ttl) fx.player = null;
  if (fx.deathR && ++fx.deathR.age >= fx.deathR.ttl) fx.deathR = null;
  if (fx.deathL && ++fx.deathL.age >= fx.deathL.ttl) fx.deathL = null;
  if (fx.struck && ++fx.struck.age >= fx.struck.ttl) fx.struck = null;
}
function spawnHumanoidHitFx(w, side, pos, attackPose) {
  const fx = w.fx; if (!fx) return;
  fx.hit = { side, x: pos * 7 + 28, y: 104, age: 0, ttl: 3 };
  fx.player = { pose: attackPose, age: 0, ttl: 2 };
  if (side === 'R') fx.deathR = { pos, age: 0, ttl: 8 };
  else fx.deathL = { pos, age: 0, ttl: 8 };
}
function spawnLowHitFx(w, side, pos) {
  const fx = w.fx; if (!fx) return;
  fx.hit = { side, x: pos * 7 + 21, y: 116, age: 0, ttl: 3 };
}
function clearDeathGhost(w, side) {
  if (!w.fx) return;
  if (side === 'R') w.fx.deathR = null; else w.fx.deathL = null;
}
function r13BB(w) {                                // $13BB 向左出招的顿帧（$1186 左镜像，P11 实断"无效果"作废）
  const z = w.z;
  r0303(w, 0x3C, 0x3C); z.$4E = (z.$4E + 1) & 0xFF; z.$09CB++; z.$08D1--;   // $13BB-$13C7 击退左人形
  if (z.$09CB === 1) return;                       // $13CD beq → $13FF JMP $1433(RTS) = 返回
  if (z.$09C5 <= 8) return;                        // $13D1 镜像怪癖：左路仍比 $09C5（右人形击杀数），CMP $09C5 实测
  z.$08D1++; r14E4(w); r0A8F(w);                   // $13D8-$13DE 复位并让左人形先出招
  fastLoop(w, () => { z.$08D1++; r14E4(w); });     // $13E1-$13F3
  if (w.abort) return;                             // 同 $1186：被刺即离场，post/收尾不执行
  r0C1Btail(w);                                    // $13F6 JMP $0C1B
}
function r11C7(w) { r0303(w, 0x96, 0x64); }        // $11C7 击杀停顿 ≈ 1 tick
function r11FE(w) { r0303(w, 0x1E, 0x1E); }        // $11FE 短停顿
function r1186(w) {                                // $1186 对拼：击退右人形 + 无键快循环
  const z = w.z;
  r0303(w, 0x3C, 0x3C); z.$4E = (z.$4E + 1) & 0xFF; z.$09CB++; z.$08D0++;   // $1186-$1192
  if (z.$09CB === 1) return;                       // $1198 beq → $11C4 JMP $1208(RTS) = 返回
  if (z.$09C5 <= 8) return;                        // $119E: 8 >= $09C5 就返回 ⇒ 只有杀满 9 个以后才有这段
  z.$08D0--; r1261(w); r0A8F(w);                   // $11A3-$11A9
  fastLoop(w, () => { z.$08D0--; r1261(w); });     // $11AC-$11BE
  if (w.abort) return;                             // $1340 途中 JMP $180D 离场 ⇒ 后续全不执行
  r0C1Btail(w);                                    // $11C1 JMP $0C1B：本帧立即解码
}
// $143B = 快循环体（$11B1/$13E6 JSR）：左人形驱动+左人形攻击+右低位驱动+双低位贴身。
// P11 实断（5/5 dump 逐字节）：清单里 $14E0 与 $157B 都是 NOP×3+RTS 死 stub ⇒ 无操作。
function r143B(w) { r1454(w); r14E4(w); r14A5(w); r1537(w); r154A(w); }
// 快循环本体 $11AC/$13E1：BIT $C000 有键即出，否则 JSR $143B + INC $4E，$4E 回绕(256)即出。
// 全程不画帧 ⇒ 每轮只几百 cycles；post 回调 = 出环后的 $11B8/$13ED（各再动一次目标）。
function fastLoop(w, post) {
  const z = w.z;
  let n = 0;
  for (;;) {
    if (w.abort || w.keyQueue.length) break;
    r143B(w);
    z.$4E = (z.$4E + 1) & 0xFF; n++;
    if (z.$4E === 0 || n >= 256) break;            // $11B6/$13EB BNE
  }
  burn(w, n * 300);
  if (w.abort) return;
  post(); r0A8F(w);
}
// $11C1/$13F6：JMP $0C1B —— 有键 → 本帧走键支路；$4E 回绕空键 → $0C66 只出帧 + INC $4E。
function r0C1Btail(w) {
  const k = latchKey(w);
  if (k) r0C1B(w, k);
  else { r0A8F(w); w.z.$4E = (w.z.$4E + 1) & 0xFF; }
}
// ---------- 10. 敌人对玩家的攻击 ----------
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
  const hitPos = z.$ED;                            // P20：命中站位（r180D 会重置 $ED，先存）
  if (w.fx) w.fx.player = null;                    // P19：被刺时不保留刺姿
  z.$E8 = POSE.STRUCK; r0A8F(w);                   // $1340-$1344
  r0303(w, 0x28, 0xC8); tone(w, 5);                // $1347/$134A
  z.$E8 = POSE.BLANK; z.$09DF = 0; r0A8F(w);       // $134D-$1354
  r11FE(w); z.$09C3 = 0x80; tone(w, 2);            // $1357/$135A/$135F
  r136B(w);                                        // 命数 -1
  w.abort = true;                                  // 原机 JMP $180D：本帧余下指令不再执行
  r180D(w);                                        // 重开本回合（不清分数/命数；r180D 会 new 一个 fx）
  // P20：玩家被击杀可见反馈 —— 原机 $1340 先显示 STRUCK 定格帧($1340-$1344)再清空再重开；
  // 网页每 tick 只 render 一次，整段被压掉 ⇒ 玩家根本看不到自己被刺。
  // 落在 r180D 重建的 fx 上，render 在随后 ttl tick 内于命中站位画 STRUCK 闪姿（白→琥珀→暗绿）。
  // 纯视觉层：不改 z、不改时序、不进 hitLog；TTL=3 tick≈0.22s（原机定格帧<1 tick 肉眼难辨，
  // 取 3 tick 保证可读 —— 呈现层调校，同 P15 口径记录豁免）。末命被刺进 over 也短暂闪一帧。
  if (w.fx) w.fx.struck = { pos: hitPos, age: 0, ttl: 3 };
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
  // P38b 低位生物后期确定性轮换（2026-12-16；无 RNG，P15 先例质量偏差，见 docs/P8_DYNAMIC §7.18/P38b）：
  // 原机两条低位生物里程碑链（右人形击杀 $09C5∈{5,$0D,$16}→犬／左人形击杀 $09D5∈{6,$0B,$13,$17}→蛇，
  // §7.16-2/§7.17）耗尽后，只剩"分数≥$13 且偶 + $19F7/$1A04 脚本字节恰逢 $09DD/0x27/0x54"的低概率道；
  // 分数≥256（$09C1≠0）时本函数把 $09DD=#$3C ⇒ 该道近静默 ⇒ 长跑后期只有人形（用户实测 200+ 杀
  // 一直两款人形，蛇仅 8 次/犬仅 10 次且分别止步 score 176/230 后再无登场）。
  // 叠加确定性相位：总击杀 t=$09C5+$09D5，t&31=8→蛇、t&31=23→犬，每 32 杀各补一只。
  // 门禁 $09C5>22 && $09D5>23（≈t≥47）⇒ 早期流派（$0ADF/$19D5 里程碑链等）100% 原样不被触碰；
  // 补发时机钉在【双尸时刻】= 两人形皆已击杀、r1854 正要双开重生的那一 kick：
  //   此刻新旧人形都在边位、玩家静止居中，bot 来得及单杀低生位生物再迎新人形 ⇒ 不叠贴脸压力
  //   （P38 实测：无此门禁时蛇在活人形 d5 贴脸窗口内入场，bot 2340 帧附近必死；加上后 27 跑零掉命）。
  // 到场旗（$09CE/$09CF bit7）已在或未到双尸时刻则跳过（相位顺延下一 32 杀窗）。
  // 纯质量补丁：不改任何原机例程的侧写/状态语义。
  if (z.$09C5 > 22 && z.$09D5 > 23) {
    const t = z.$09C5 + z.$09D5;
    const bothDead = (z.$00E9 & 0xC0) === 0xC0 && (z.$09CD & 0xC0) === 0xC0;
    if (bothDead && (t & 31) === 8 && !(z.$09CE & 0x80)) r1A22(w);        // 右低位（蛇）入场
    else if (bothDead && (t & 31) === 23 && !(z.$09CF & 0x80)) r1A36(w);  // 左低位（犬）入场
  }
  if (z.$09C1 !== 0) { z.$09DD = 0x3C; r1A04(w); return; }        // 分数 >= 256
  if (z.$09C0 < 2) {                                                // 开局两个击杀：一次只来一个人形
    // P47g golden 实证（p47e ticks gd#7）：左人形【活着】时本支不改 $09D1（真机保持 0x19 继续动画），
    // 仅当左尸在位才重置待机姿 0x18；判位必须取 $09CD 被覆盖前的 bit6。
    if (z.$09C0 & 1) {
      const lWasDead = (z.$09CD & 0x40) !== 0;
      z.$08D1 = 0; z.$00E9 = 0; z.$09CD = 0x80;
      if (lWasDead) z.$09D1 = 0x18;
      clearDeathGhost(w, 'L');
    }
    else { z.$08D0 = 0x20; z.$09CD = 0; z.$00E9 = 0x80; z.$08DE = APOSE.R_WIND; clearDeathGhost(w, 'R'); }
    r0A8F(w); return;
  }
  if ((z.$00E9 & 0xC0) === 0x80) { r0A8F(w); return; }             // 右人形还在场
  if ((z.$09CD & 0xC0) === 0x80) { r0A8F(w); return; }             // 左人形还在场
  z.$00E9 = 0x80; z.$09CD = 0x80;                                  // $1898 双开
  clearDeathGhost(w, 'R'); clearDeathGhost(w, 'L');                // P19b：新敌已占位，撤掉同侧尸体残影
  r1A78(w);
  r0A8F(w);                                                        // P47g 反汇编实证：$1A78 各支尾 $18C3/$1ABC 均汇到 $18C4 jsr $0A8F（gd#448 L08=0/R08=32 未钳位在场 ⇒ k<5 支 $1AB9→$18B3 不经 $0B43）
}
function r1A78(w) {                                // $1A78 双开出生间距分档（P11b 逐字节实断，旧表方向反了）
  const z = w.z, k = z.$09C5;                        // 档位 = INC $08D0 / DEC $08D1 成对数（$1A92-$1AB3 级联）
  // P47g golden 实证（p47e gd#122）：k<5 时 $1AB9→$18B3 不是"保持现状"，而是写回默认边位
  // $08D0=$20 / $08D1=$00（双开后 L08 4→1=0 经 r0B43 下限钳位、R08 30=$20 经 $1E 上限钳位）。
  // k≥5 分支暂未写默认位（本切片无实机证据），留作后续 golden 归因。
  // 钳位延迟到下一次 $0A8F 入口的 $0B43（gd blit#27 现场 L08=0 未钳、gd#122 拍末已=1 实证）——JS r0A8F 入口即 r0B43，等价。
  if (k < 5) { z.$08D0 = 0x20; z.$08D1 = 0x00; return; }
  const n = k < 8 ? 6 : k < 0x0C ? 5 : k < 0x10 ? 4 : k < 0x14 ? 3 : 2;   // 5-7→$1A92(6) 8-B→5 C-F→4 10-13→3 ≥14→$1AAA(2)
  for (let i = 0; i < n; i++) { z.$08D0++; z.$08D1--; }
  r0B43(w);   // P47g 反汇编实证：k≥5 支尾 $1ABC jsr $0B43 后才汇 $18C3 出帧（k<5 支 $1AB9→$18B3 不经钳位）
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
  w.z.$09CF = 0x80; w.z.$08D3 = 0x00;
  w.z.$09D3 = APOSE.LLOW_A;   // 左低位恒为犬（P43 红线：P40 手绘蝎子已摘除）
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
  w.fx = makeFx();                                   // P19：换回合清掉上一回合的视觉残影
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
  ageFx(w);                                         // P19：视觉层按 tick 老化（不推进模拟）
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
// $0A15/$0A30 口径绘一个 pose：字节列 = pos - xoff ⇒ x = (pos-xoff)*7px；行 = row0；bit0=最左像素。
function drawPose(buf, sheet, pose, pos, color) {
  const q = sheet && sheet[pose];                    // P28: 低姿态 0x20-0x22 原字节直查（&0x1F 会误拆成 0x00-0x02）
  if (!q || !q.rows) return false;
  const x0 = (pos - q.xoff) * 7;
  for (let r = 0; r < q.rows; r++) {
    const y = q.row0 + r;
    if (y < 0 || y >= H) continue;
    for (let b = 0; b < q.wb; b++) {
      const bits = q.bytes[r * q.wb + b];
      if (!bits) continue;
      for (let i = 0; i < 7; i++) if ((bits >> i) & 1) setPx(buf, x0 + b * 7 + i, y, color);
    }
  }
  return true;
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

// ---------- 15. 姿态 → 精灵（P10：pose 号 = $1700 指针表索引，直接查表，无需镜像） ----------
// 原机左/右朝向是两套独立 pose（玩家 0x01-0x07 左向组 / 0x08-0x0E 右向组，
// actor 0x11-0x17 / 0x18-0x1E），绘制例程 $0A00/$0A08 只切显存页不镜像；
// 旧的 playerSprite/actorSprite 名称查表与镜像语义随占位美术一并退役。

// ---------- 16. 渲染（RGBA 280x192，绿色磷光观感） ----------
const WHITE = [255, 255, 255];
const GREEN_ON = [120, 255, 120];
const GREEN_DIM = [40, 90, 40];
const AMBER = [255, 170, 60];
const FOOT = 128;
// P19：命中/倒地呈现。DEAD1 = 受击站姿，DEAD2 = 倒地；先白闪一帧再转绿。
function drawDeathGhost(buf, sheet, d, pose1, pose2) {
  const pose = d.age < 2 ? pose1 : pose2;
  const color = d.age === 0 ? WHITE : d.age < 2 ? GREEN_ON : GREEN_DIM;
  drawPose(buf, sheet, pose, d.pos, color);
}
function drawHitSpark(buf, h) {
  const c = h.age === 0 ? WHITE : h.age === 1 ? AMBER : GREEN_DIM;
  const r = h.age === 0 ? 8 : h.age === 1 ? 5 : 2;
  for (let i = -r; i <= r; i++) {
    setPx(buf, h.x + i, h.y, c);
    setPx(buf, h.x, h.y + i, c);
  }
  const d = Math.max(2, r - 2);
  for (let i = 1; i <= d; i++) {
    setPx(buf, h.x + i, h.y + i, c);
    setPx(buf, h.x + i, h.y - i, c);
    setPx(buf, h.x - i, h.y + i, c);
    setPx(buf, h.x - i, h.y - i, c);
  }
}

// P22：击杀成功的确信画面 —— 击杀帧沿敌人身体画一道白/琥珀竖闪（“剑锋命中”的强反馈）
function drawKillLine(buf, pos, c) {
  const x = pos * 7 + 2;                       // 大致对准人形身体中带
  for (let y = 80; y <= FOOT - 2; y++) {
    setPx(buf, x, y, c);
    setPx(buf, x + 1, y, c);
  }
  setPx(buf, x, 79, c); setPx(buf, x + 1, 79, c); setPx(buf, x, 129, c); setPx(buf, x + 1, 129, c);
}
// P10：x 不再需要 PX() 拟合——精灵自带 (pos-xoff)*7 的原机口径；
// FOOT=128 = 人形带终止行 row1=$80（实测 pose1/5/… 头 [.., $50, $80]）。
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
  for (let y = FOOT + 2; y < H; y++) for (let x = 0; x < W; x++) if (((x ^ y) & 1) === 0) setPx(buf, x, y, GREEN_DIM);   // 甲板木纹（脚线 128 以下）
  for (let x = 0; x < W; x++) setPx(buf, x, FOOT, GREEN_DIM);
  // HUD：$1A48 用 $09C2 画一位命数数字（半逆），这里画文字
  drawText(buf, 'SCORE ' + score(world), 6, 4, GREEN_ON);
  drawText(buf, 'HIGH ' + world.best, 200, 4, GREEN_DIM);
  drawText(buf, 'LIVES ' + z.$09C2, 6, 14, z.$09C2 <= 1 ? AMBER : GREEN_ON);
  if (!z.$09C3) drawText(buf, 'THRUST LOCKED', 170, 14, AMBER);   // $09C3=0 ⇒ L 键退化成 J
  // 真实精灵：pose = $1700 索引（actor pose 字节 &0x1F），字节列 = pos（$F9=pos-xoff），y = pose.row0
  const sheet = spriteSheet();
  const fx = world.fx || {};
  // P19：先画死亡残影（DEAD1→DEAD2），再画活体；同侧仍是被击杀标记时不再重复画一次。
  // P22：倒地残影分两层 —— 前 3 tick 盖在活体/新敌之上（“倒地身+命中线”确信可见），之后垫底淡出
  if (fx.deathR && fx.deathR.age >= 3) drawDeathGhost(buf, sheet, fx.deathR, APOSE.R_DEAD1, APOSE.R_DEAD2);
  if (fx.deathL && fx.deathL.age >= 3) drawDeathGhost(buf, sheet, fx.deathL, APOSE.L_DEAD1, APOSE.L_DEAD2);
  // P19b：新派敌人可能暂时继承上一具尸体的 DEAD 姿态（$1854 双开分支不写 pose）；
  // 只要它已是活体（bit7 且 !bit6），渲染层用起手姿态顶替，避免“尸体站起来”。
  let rPose = z.$08DE, lPose = z.$09D1;
  if (!(z.$00E9 & 0x40) && (rPose === APOSE.R_DEAD1 || rPose === APOSE.R_DEAD2)) rPose = APOSE.R_WIND;
  if (!(z.$09CD & 0x40) && (lPose === APOSE.L_DEAD1 || lPose === APOSE.L_DEAD2)) lPose = 0x18;
  // P40 长枪兵皮肤：胜 20 场后，右人形活着且守卫姿态时画 pose 0x16（$8A14 手持长杆图，
  // sim 仍保持 $08DE=0x11，纯渲染替换其外观；攻击姿态 0x13/0x14 与死亡 0x16→0x17 照旧）。
  const spearSkin = (score(world) >= SPEAR_AT) && !(z.$00E9 & 0x40) && rPose === APOSE.R_WIND;
  if (spearSkin) rPose = APOSE.R_DEAD1;
  if ((z.$00E9 & 0x80) && !(fx.deathR && (z.$00E9 & 0x40)))
    drawPose(buf, sheet, rPose, z.$08D0, (z.$00E9 & 0x40) ? GREEN_DIM : GREEN_ON);  // 右人形
  if ((z.$09CD & 0x80) && !(fx.deathL && (z.$09CD & 0x40)))
    drawPose(buf, sheet, lPose, z.$08D1, (z.$09CD & 0x40) ? GREEN_DIM : GREEN_ON);  // 左人形
  if (z.$09CE & 0x80) drawPose(buf, sheet, z.$09D2, z.$08D2, GREEN_ON);                                 // 右低位生物
  if (z.$09CF & 0x80) drawPose(buf, sheet, z.$09D3, z.$08D3, GREEN_ON);                                 // 左低位生物
  // P22：击杀帧的倒地残影盖在活体之上（新敌同刻占位也不遮盖“中剑”画面）
  if (fx.deathR && fx.deathR.age < 3) drawDeathGhost(buf, sheet, fx.deathR, APOSE.R_DEAD1, APOSE.R_DEAD2);
  if (fx.deathL && fx.deathL.age < 3) drawDeathGhost(buf, sheet, fx.deathL, APOSE.L_DEAD1, APOSE.L_DEAD2);
  if (fx.deathR && fx.deathR.age === 0) drawKillLine(buf, fx.deathR.pos, WHITE);
  else if (fx.deathR && fx.deathR.age === 1) drawKillLine(buf, fx.deathR.pos, AMBER);
  if (fx.deathL && fx.deathL.age === 0) drawKillLine(buf, fx.deathL.pos, WHITE);
  else if (fx.deathL && fx.deathL.age === 1) drawKillLine(buf, fx.deathL.pos, AMBER);
  // P19：命中帧保留玩家刺姿 2 tick；之后才回到模拟里的 $E8（击杀后是 HIGH_R/L）。
  const struck = z.$E8 === POSE.STRUCK;
  let playerPose = z.$E8, playerColor = struck ? WHITE : GREEN_ON;
  if (fx.player && world.state === 'playing' && !struck) {
    playerPose = fx.player.pose;
    playerColor = fx.player.age === 0 ? WHITE : GREEN_ON;
  }
  drawPose(buf, sheet, playerPose, z.$ED, playerColor);                                                 // 玩家
  // P19：命中火花画在最上层，明确回答“这一剑有没有刺中”。
  if (fx.hit) drawHitSpark(buf, fx.hit);
  // P20：玩家被击杀反馈 —— 在命中站位画 STRUCK 闪姿（在重开后的新回合玩家之上，短暂显示）
  if (fx.struck) {
    const c = fx.struck.age === 0 ? WHITE : fx.struck.age === 1 ? AMBER : GREEN_DIM;
    drawPose(buf, sheet, POSE.STRUCK, fx.struck.pos, c);
  }
  if (world.state === 'over') {
    drawText(buf, 'GAME OVER', 106, 80, GREEN_ON);
    drawText(buf, 'PRESS ANY KEY TO RETRY', 70, 94, GREEN_DIM);
  }
  return buf;
}

// ---------- 16c. P26 黄金对拍渲染：HGR page1 8192 字节（hires 布局非线性） ----------
// off(y,c) = (y&7)*0x400 + ((y>>3)&7)*0x80 + (y>>6)*0x28 + c（40 字节/行）。
function hiresOff(y, c) { return (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28 + c; }
// P47 显示条带（$19AA 分数 / $1A48 命数）：$1953 每字符一列、行 $A0..$A7 共 8 字节 STORE（含 $00 收尾行），
// glyph 索引 = char-0x20（'0'=斜杠字形 '/'）。原机 $1989 用 $E3 bit7 在每次分值变动时把双页各重写一遍
// ⇒ 文本 STORE 落在 blit 间隔；JS 口径 = r0A8F 入口对已有双页 putStripes（捕获时刻与原机字节一致）。
function putStripes(buf, z) {
  if (!GLYPHS || !buf) return;
  const put = (col0, str) => {
    for (let k = 0; k < str.length; k++) {
      const g = (str.charCodeAt(k) - 0x20) * 8;
      if (g < 0 || g + 8 > GLYPHS.length) continue;
      for (let r = 0; r < 8; r++) buf[hiresOff(160 + r, col0 + k)] = GLYPHS[g + r];
    }
  };
  put(14, String(((z.$09C1 << 8) | z.$09C0) >>> 0).padStart(5, "0"));    // $19AA：$F9=0x0E 5 位补零
  put(34, String.fromCharCode(0x30 + ((z.$09C2 & 0x80) ? 0 : z.$09C2))); // $1A48：$F9=0x22 命数
}
function refreshDisplay(w) {
  const h = w.hires; if (!h) return;
  if (h.p1) putStripes(h.p1, w.z);
  if (h.p2) putStripes(h.p2, w.z);
}
// 与 render() 同口径（同一 $0A55 精灵数据、同一在场位判定），只是改成“每字节 7 bit 的 HGR 显存”。
// 玩家恒画（pose=$E8 pos=$ED）；actor 按在场位逐一 OR 置位（原机显存置位/无清场路径）。
// ---- P30 双缓冲页模型（2026-12-16 实证，根因：D-move 过渡帧洞）----
// 真机在 $0A8F 每帧把 5 个 actor 的 blit 交替画进 PAGE1/PAGE2（probe_blit：偶帧→PAGE1、
// 奇帧→PAGE2；dump_1700 双页 sha：PAGE2 曾短暂持有 788eebe7=pose9 内容而 PAGE1 恒为可见流；
// $1700 指针表逐帧稳定 ⇒ 非指针别名）。golden 只抓 PAGE1 ⇒ 奇数帧（画 PAGE2）对 PAGE1 是
// 不可见的，PAGE1 保留上一可见内容（两个连续边界重复同一内容：idle,idle,mov,mov,stable…）。
// 旧单页模型把 pose9 画进“可见页”，产出背面内容 788eebe7 —— 离任一 golden 最小 37 字节。
// 修复：renderHires 在调用方 world 上就地维护双缓冲（P30）：
//   w.hires.par 偶 → 本帧画 PAGE1（返回刚画内容）并存入 h.p1；
//   w.hires.par 奇 → 本帧画 PAGE2（不可见），返回上一次 PAGE1（stale 重复）。
//   返回值恒为 PAGE1（golden 口径）。
//   快照语义（新 world 单次调用，如 p28/p29 renderState）自然 par=偶=画 PAGE1，与旧行为逐字节一致；
//   顺序语义（每 $0A8F 调一次的 p26/p27/P30 对拍）得到逐帧交替的法定 PAGE1 序列。
// 由此 JS dfN ↔ golden fN 变为 1:1 全量对拍（含去重“伪影”帧 f2/f4，P26 的 lag-1 口径收口）。
function renderHires(w) {
  const z = w.z;
  const h = w.hires || (w.hires = { par: 0, p1: null, p2: null });
  if (h.par === 1) {                       // 奇数调用：本帧画 PAGE2（P47 起为真缓冲 h.p2）→ 返回 PAGE1
    h.par = 0;
    h.p2 = drawPage(w);
    if (h.p1) return h.p1;
  }
  h.par = 1;                               // 偶数调用（首帧）：本帧画 PAGE1
  h.p1 = drawPage(w);
  return h.p1;
}
// P47：整页重绘（原 $0A8F 清页+全 actor 重画口径）；PAGE1/PAGE2 各按奇偶调用走这里
function drawPage(w) {
  const z = w.z;
  const buf = Uint8Array.from(HIRES_BG);   // 真拷贝（Uint8Array.from 深拷贝，防共享底层）
  const sheet = spriteSheet();
  const blit = (pose, pos) => {
    const q = sheet && sheet[pose];                    // P28: 低姿态 0x20-0x22 原字节直查（&0x1F 会误拆成 0x00-0x02）
    if (!q || !q.rows) return;
    const c0 = pos - q.xoff;
    for (let r = 0; r < q.rows; r++) {
      const y = q.row0 + r;
      if (y < 0 || y >= 192) continue;
      const base = hiresOff(y, 0);
      for (let b = 0; b < q.wb; b++) {
        const byte = q.bytes[r * q.wb + b];
        if (!byte) continue;
        const c = c0 + b;
        if (c < 0 || c >= 40) continue;    // 横向按 40 字节行裁切（同 render() x∈[0,280) 口径）
        buf[base + c] |= byte;
      }
    }
  };
  blit(z.$E8, z.$ED);                                      // 玩家
  if (z.$00E9 & 0x80) {
    // P40 长枪兵皮肤：胜 20 场后守卫姿态局部换 pose 0x16（sim 仍 0x11）
    let rBlit = z.$08DE;
    if ((z.$00E9 & 0x40) === 0 && rBlit === APOSE.R_WIND && score(w) >= SPEAR_AT) rBlit = APOSE.R_DEAD1;
    blit(rBlit, z.$08D0);              // 右人形
  }
  if (z.$09CD & 0x80) blit(z.$09D1, z.$08D1);              // 左人形
  if (z.$09CE & 0x80) blit(z.$09D2, z.$08D2);              // 右低位生物
  if (z.$09CF & 0x80) blit(z.$09D3, z.$08D3);              // 左低位生物
  putStripes(buf, z);
  return buf;
}
// ---------- 17. 反射式 bot（确定性自检/演示用；口径完全按 $10E2 的射程表） ----------
function botKey(w) {
  const z = w.z, faceR = () => (z.$E3 & 0x40) !== 0;
  const Rlow = (z.$09CE & 0x80) ? z.$08D9 : 99;      // $165D 射程 6，$1537 贴脸 5 = 当帧被刺
  const Llow = (z.$09CF & 0x80) ? z.$08DA : 99;      // $1680 射程 5，$154A 贴脸 4 = 打掉 L 键
  const Rhum = ((z.$00E9 & 0xC0) === 0x80) ? z.$08D7 : 99;   // $10FF 射程 9
  const Lhum = ((z.$09CD & 0xC0) === 0x80) ? z.$08D8 : 99;   // $138B 射程 8
  if (Rlow === 99 && Llow === 99 && Rhum === 99 && Lhum === 99) {
    return faceR() ? 'K' : 'S';                      // 无敌人：收势待机（别再白走撞墙）
  }
  if (Rlow <= 9) {                                   // 右低位生物（蛇）：贴 5 格内当帧被刺，必须抢在出生贴脸前拉开/去杀
    if (Rlow <= 5) return 'A';                       // 贴脸：左移一步拉开（转身→下刺来不及）
    if (!faceR()) return 'S';                        // 有余量先转身面向它
    if (Rlow <= 6) return 'M';                       // $165D 射程内下刺击杀
    return 'K';                                      // 7-9：收势待机等它再近
  }
  // 已在刺距内的人形优先处理，别让另一侧趁机贴到 d<4
  const RhumIn = Rhum <= 9, LhumIn = Lhum <= 8;
  if (RhumIn && (!LhumIn || Rhum <= Lhum)) {
    if (!faceR()) return 'S';
    // d<=6 用 J'($0C)：$08DE 在步进段当帧能翻 R_WIND($11) 并贴近，THRUST_R($0A) 撞上 r1281 d<6=必死；
    // BACK_R($0C) 在 d<=6 被判格挡($1333)顶开、且 d<=5 仍能送走非起手人形($1167)，d>=7 才用 L'($0A) 正常击杀
    return (Rhum <= 6) ? 'J' : 'L';
  }
  if (LhumIn) {
    if (faceR()) return 'S';
    return 'L';                                      // $138B d<9 击杀
  }
  if (Llow <= 8) {                                   // 左低位生物：$154A 贴 4 内打掉 L 键并计数（满 4 才吃刺）
    if (Llow <= 4) return 'D';                       // 贴脸：右移一步拉开
    if (faceR()) return 'S';
    if (Llow <= 5) return 'M';                       // 下刺清掉（$1680，不加分但清场）
    return 'K';
  }
  if (Rhum <= Lhum) {
    if (z.$ED >= 0x19) return 'A';                   // 逼近但别贴右墙：$1A22 在 x=$21 出生，$ED>=28 ⇒ 出生帧 d5 必死
    return 'D';
  }
  if (Lhum > 9) {
    if (z.$ED <= 0x0D) return 'D';                   // 别贴左墙：$1A36 在 x=0 出生
    return 'A';
  }
  if (faceR()) return 'K';
  return 'S';
}

function press(w, ch) { const k = KEYMAP[ch]; if (k) w.keyQueue.push(k); return w; }

// ---------- 17b. bot 菜单自动启动口径（P37：菜单态空闲若干秒由浏览器自动开启 bot）----------
// 常量：菜单态空闲多久（毫秒）自动启动 bot。放引擎里供 index.html 消费同一值，避免双处漂移；
// 也方便 Node 回归直接断言“若干秒”的数值口径（默认 5000ms = 5 秒，原机 1 tick ≈ 73.3ms）。
const AUTO_MENU_IDLE_MS = 5000;
// 等待用户输入的“菜单态”全集（对照 tick() 里非对局的分支；playing 不在此列 ⇒ 对局中绝不抢控制）。
const MENU_STATES = new Set(['boot', 'instr', 'title', 'over']);
function isMenuState(w) { return MENU_STATES.has(w.state); }
// 单次 bot 决策并把“动作”落到 world：boot → 发 'N'（跳过说明直进 title）；
// instr/title → anyPress（“TYPE A KEY WHEN YOU ARE READY”/“PRESS ANY KEY”）；
// over → anyPress（→ restart 新一局）；playing → botKey 反射决策 → press（与 _bot.js 完全同一路径）。
// 只做决策+落盘，不 tick 不 render；返回调试用摘要子串。引擎纯增量，不改任何既有确定性。
function botAct(w) {
  if (w.state === 'boot') { w.input.key = 'N'; return 'boot:N'; }
  if (w.state === 'instr' || w.state === 'title' || w.state === 'over') { w.anyPress = true; return w.state + ':anyPress'; }
  if (w.state === 'playing') { const k = botKey(w); if (k) press(w, k); return 'playing:' + (k || ''); }
  return 'state:' + w.state;
}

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
const API = { makeWorld, tick, render, renderHires, hiresOff, botKey, press, step, score, restart, scriptRun, botRun, hash16, bufferAscii,
  W, H, SPR: SPR0, POSE, APOSE, KEYMAP, MILESTONES, readBest, writeBest, CYC_PER_TICK,
  AUTO_MENU_IDLE_MS, MENU_STATES, isMenuState, botAct };
if (typeof module !== 'undefined') module.exports = API;
if (typeof window !== 'undefined') window.Swash = API;
