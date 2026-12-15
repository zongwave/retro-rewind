"use strict";
/* 配图取材工具（README 首页贴图用）：用**零 ROM 语义运行时**（编译层＋地道层，与发行 bundle
 * 同一份实现、同一份 PPU 渲染器）重放录像带，
 *   ① --scan  找「敌人被玩家踢中后翻倒」的帧：敌人换动画路由索引＋被击退＋新态维持够久＋玩家踢(B)；
 *   ② --dump  把指定帧的 PPU 帧缓冲写成 PNG（2× 放大＋1px 黑边，口径同既有 docs/games/dd2.png）。
 * 不加载、不执行 ROM 代码：PRG 代码字节抹 0xFF，只跑构建期生成的指令流与地道层例程。
 * 用法:
 *   node tools/shot_knockdown.js --tape=tapes/tape_play_l4.json --frames=12000 --scan
 *   node tools/shot_knockdown.js --tape=... --frames=12000 --dump=3960,3968 --outdir=/tmp/shot
 *   阈值 --kb=2 --hold=12 --row=24 --near=40 --win=10 --top=20
 * 口径: 输入 bits＝标准 NES(A=bit0,B=bit1,Select=2,Start=3,Up=4,Down=5,Left=6,Right=7)；
 *   槽 0＝玩家；占用 $3C,x bit7；X 屏号=$80,x 像元=$77,x；纵坐标=$89,x；动画路由索引=$43,x
 *   （与 bot_play／machine_xcheck／p83-p95 同一套零页口径）。
 * 像素字节序：默认与发行页面同一转换（页面把帧缓冲当 0x00BBGGRR 直写画布 ABGR，
 *   jsnes 自带 Display 也是这个约定）；--rgb 改按调色板字面 0xRRGGBB 取色。两者只差 R/B 通道序。*/
const fs = require("fs"), path = require("path"), zlib = require("zlib");
const WS = path.join(__dirname, "..");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const has = k => process.argv.some(a => a === "--" + k || a.startsWith("--" + k + "="));
const TAPE = arg("tape", "tapes/tape_play_l4.json");
const NFR = parseInt(arg("frames", "12000"), 10);
const OUTDIR = arg("outdir", "/tmp/shot");
const SCALE = parseInt(arg("scale", "2"), 10);
const NS = parseInt(arg("slots", "7"), 10);           // 槽数（0＝玩家，1..6 敌人）
const ROW = parseInt(arg("row", "24"), 10);           // 同行判定：|dy| 上限
const NEAR = parseInt(arg("near", "40"), 10);         // 攻击距离：同屏 |dx| 上限（像元）
const DY24K = parseInt(arg("dy24", "0"), 10);       // >0：命中须同一纵深行（24 位纵坐标差上限）
const WIN = parseInt(arg("win", "10"), 10);           // 按键窗口：踢需在最近 N 帧内出现过
const MIN_KB = parseInt(arg("kb", "2"), 10);          // 击退：16 帧内敌人远离玩家的像素下限
const MIN_HOLD = parseInt(arg("hold", "12"), 10);     // 新动画态维持帧下限
const LOOK = 16;                                      // 击退前视帧数
const { Machine } = require(path.join(WS, "boards/dd2/machine.js"));
let m, ram;
function boot() {
  m = new Machine(require(path.join(WS, "tools/rom_image.js")).readRom([]));
  m.enableCompiled(require(path.join(WS, "game/gen/dd2.prg.gen.js")), {
    codeConst: path.join(WS, "game/gen/dd2.codeconst.gen.js"),
    ranges: path.join(WS, "game/gen/dd2.code.ranges.json"),
    erase: true, idiom: require(path.join(WS, "..", "idiom", "index.js"))
  });
  ram = m.bus.mem;
}
boot();
const doc = JSON.parse(fs.readFileSync(path.join(WS, TAPE), "utf8"));
const frames = doc.frames || [], pokes = new Map((doc.pokes || []).map(p => [p.frame, p.writes]));
const resets = new Set(doc.resets || []);
/* --poke=帧:地址:值（十六进制，可重复）：在那一帧的 m.frame() 之后直写 RAM，
 * 用于逐槽消隐探针（把某槽的屏号 $80,x 挪走，看画面上少掉哪个影像）。只喂给探针档，
 * 已发表配图一律用不带 --poke 的那一遍。*/
for (const a of process.argv.filter(x => x.startsWith("--poke="))) {
  const ps = a.slice(7).split(":");
  const f = parseInt(ps[0], 10), ad = parseInt(ps[1], 16), v = parseInt(ps[2], 16);
  const k = f >>> 0;
  if (!pokes.has(k)) pokes.set(k, []);
  pokes.get(k).push([ad, v]);
}
const occ = s => (ram[0x3c + s] & 0x80) !== 0;
const sx = s => ram[0x80 + s], px_ = s => ram[0x77 + s], sy = s => ram[0x89 + s], sh = s => ram[0x43 + s];
/* 整带时间线：每帧每槽记 屏号/像元X/Y/动画索引/占用，另存每帧输入位；扫描段做前视。*/
const NF = Math.min(NFR, frames.length);
const T = { scr: new Uint8Array(NF * NS), x: new Uint8Array(NF * NS), y: new Uint8Array(NF * NS),
            h: new Uint8Array(NF * NS), on: new Uint8Array(NF * NS), bits: new Int32Array(NF),
            y92: new Uint8Array(NF * NS), y9b: new Uint8Array(NF * NS) };
/* --kick：单遍扫描。命中（玩家按着 B＋身边敌人当帧换动画路由索引）当场记下，
 * 前视到期（被推开够远且新态维持住）时把接触窗前后各几帧直接出图，省掉第二遍重放；
 * 快照留在最近 KEEP 帧的环里，环外的帧不出图。*/
const KICK = has("kick"), KEEP = parseInt(arg("keep", "26"), 10);
const LOOKK = parseInt(arg("look", "16"), 10), MIN_KB2 = parseInt(arg("kb2", "8"), 10);
const LEAD = parseInt(arg("lead", "6"), 10), TAIL = parseInt(arg("tail", "4"), 10);
const MAXEV = parseInt(arg("maxev", "8"), 10), BWIN = parseInt(arg("bwin", "0"), 10);
const AIR = parseInt(arg("air", "0"), 10);   // >0：要求前视窗内敌人 24 位纵坐标高出玩家 ≥AIR
const PXLO = parseInt(arg("pxlo", "0"), 10), PXHI = parseInt(arg("pxhi", "256"), 10);   // 玩家像元窗口：首页构图要两侧留白
/* --quick：只要 --dump 时跳过整带时间线那一遍（重放一遍即可出图）*/
const TPASS = !has("quick") || has("scan") || has("kick") || has("down");
const ring = new Map(), ring2 = new Map(), R2 = 40, pend = [], kickRows = [];
for (let f = 0; TPASS && f < NF; f++) {
  if (resets.has(f)) boot();
  const bits = frames[f] | 0;
  T.bits[f] = bits;
  m.setButtons(1, bits); m.frame();
  if (pokes.has(f)) for (const [a, v] of pokes.get(f)) ram[a] = v;
  const live = occ(0) && sx(0) <= 3;                  // 玩家在屏内且屏号可信（hi>3＝瞬态垃圾）
  for (let s = 0; s < NS; s++) {
    const i = f * NS + s, o = live && occ(s) && sx(s) <= 3;
    T.on[i] = o ? 1 : 0;
    T.scr[i] = sx(s); T.x[i] = px_(s); T.y[i] = sy(s); T.h[i] = sh(s);
    T.y92[i] = ram[0x92 + s]; T.y9b[i] = ram[0x9b + s];   // 纵坐标＝$9B:$92:$89（24 位，p5b 已证）
  }
  if (f % 5000 === 0 && f > 0) console.error("  重放 " + f + "/" + NF);
  if (has("down")) { ring2.set(f, m.ppu.snapshot()); while (ring2.size > R2) ring2.delete(ring2.keys().next().value); }
  if (KICK) {
    ring.set(f, m.ppu.snapshot());
    while (ring.size > KEEP) ring.delete(ring.keys().next().value);
    for (let i = pend.length - 1; i >= 0; i--) {          // 前视到期→判定＋出图
      const c = pend[i];
      if (f < c.f + LOOKK) continue;
      pend.splice(i, 1);
      const j = c.f * NS + c.slot, q = (c.f + LOOKK) * NS + c.slot;
      if (!T.on[q] || T.h[q] !== T.h[j]) continue;        // 新态没维持到前视尾
      const kb = T.scr[q] !== T.scr[j] ? 99 : (c.dx <= 0 ? T.x[q] - T.x[j] : -(T.x[q] - T.x[j]));
      if (kb < MIN_KB2) continue;
      const y24 = (i2) => T.y9b[i2] * 65536 + T.y92[i2] * 256 + T.y[i2];
      let air = 0;                                       // 前视窗内最高的腾空量（屏幕向上＝数值变小）
      for (let u = 0; u <= LOOKK; u++) {
        const a = (c.f + u) * NS + c.slot, b2 = (c.f + u) * NS;
        if (!T.on[a] || !T.on[b2]) continue;
        const d = y24(b2) - y24(a);
        if (d > air) air = d;
      }
      if (air < AIR) continue;
      kickRows.push([c.f, c.slot, c.dx, c.dy, "0x" + T.h[j - NS].toString(16), "0x" + T.h[j].toString(16),
                     LOOKK, kb, air].join("\t"));
      if (kickRows.length <= MAXEV)
        for (let u = -LEAD; u <= 0; u++) if (ring.has(c.f + u)) emit(c.f + u, ring.get(c.f + u));
      if (kickRows.length <= MAXEV && ring.has(c.f + TAIL)) emit(c.f + TAIL, ring.get(c.f + TAIL));
    }
    let bheld = (bits & 2) !== 0;                          // 玩家此刻按着 B＝踢
    for (let u = 1; !bheld && u <= BWIN; u++) bheld = (T.bits[f - u] & 2) !== 0;   // 允许提前 N 帧按下
    if (live && bheld) {
      if (T.x[f * NS] < PXLO || T.x[f * NS] > PXHI) continue;
      for (let s = 1; s < NS; s++) {
        const i = f * NS + s, pl = f * NS;
        if (!T.on[i] || !T.on[i - NS] || T.h[i] === T.h[i - NS]) continue;
        const dx = T.x[i] - T.x[pl], dy = T.y[i] - T.y[pl];
        if (T.scr[i] !== T.scr[pl] || Math.abs(dx) > NEAR) continue;
        // 同一纵深行：给了 --dy24 就按 24 位纵坐标 $9B:$92:$89 判——只比 $89 低字节会在跨页时把同一行误判成不同行
        if (DY24K > 0) {
          const dd = (T.y9b[i] * 65536 + T.y92[i] * 256 + T.y[i]) - (T.y9b[pl] * 65536 + T.y92[pl] * 256 + T.y[pl]);
          if (Math.abs(dd) > DY24K) continue;
        } else if (Math.abs(dy) > ROW) continue;
        pend.push({ f, slot: s, dx, dy });
      }
    }
  }
}
if (KICK) {
  console.log("# --kick 命中＝玩家按着 B＋同屏同行 |dy|≤" + ROW + " 且 |dx|≤" + NEAR +
              " 的敌人当帧换动画路由索引＋前视 " + LOOKK + " 帧被推开 ≥" + MIN_KB2 +
              "px（B 允许在命中前 " + BWIN + " 帧内按下；玩家像元在 " + PXLO + ".." + PXHI + " 窗口内）且新态维持到前视尾" + (AIR ? "＋前视窗内敌人高出玩家 ≥" + AIR : "") + "；事件=" + kickRows.length +
              "，每事件出图 ≤" + (LEAD + 2) + " 帧（f-" + LEAD + "…f 与 f+" + TAIL + "），上限 --maxev=" + MAXEV);
  console.log("frame\tslot\tdx像元\tdy\t旧索引\t新索引\t前视帧\t击退px\t腾空量");
  for (const r of kickRows) console.log(r);
  process.exit(0);
}

/* --down：找「玩家站着、身边一具不动的躯体、其余敌人都不在附近」的画面——首页配图要的干净构图。
 * 判据：躯体槽连续 FLAT 帧索引不变且位移 ≤1 像元；离玩家 [NEARLO,NEARHI] 像元、同屏；
 *      其余占用槽离玩家 >FAR 像元（或压根不占用）；玩家自己的动画索引在整段里也不变（站着不动）。*/
if (has("down")) {
  const FLAT = parseInt(arg("flat", "14"), 10), NEARLO = parseInt(arg("nearlo", "10"), 10);
  const ARRV = parseInt(arg("arrv", "6"), 10);
  const NEARHI = parseInt(arg("nearhi", "55"), 10), FAR = parseInt(arg("far", "80"), 10);
  const EVERY = parseInt(arg("every", "3"), 10), STEP = parseInt(arg("step", "6"), 10);
  const DY24 = parseInt(arg("dy24", "0"), 10);      // >0：躯体与玩家须在同一纵深带（24 位纵坐标差上限）
  const PSTALL = !has("nopstill");                  // 玩家索引整段不变（站着）；--nopstill 放开
  const NEARK = parseInt(arg("neark", "40"), 10);
  const KICKW = parseInt(arg("kickw", "0"), 10);     // >0：要求静止段前 N 帧内有"踢"证人（玩家按 B＋同屏同距＋该槽当帧换动画索引）
  const kickWit = (f, s) => {
    if (!KICKW) return -1;
    for (let u = f; u > Math.max(1, f - KICKW); u--) {
      const i = u * NS + s, pl = u * NS;
      if (!T.on[i] || !T.on[i - NS] || !T.on[pl] || T.h[i] === T.h[i - NS]) continue;
      if ((T.bits[u] & 2) === 0) continue;                     // 玩家按着 B＝踢
      if (T.scr[i] !== T.scr[pl] || Math.abs(T.x[i] - T.x[pl]) > NEARK) continue;
      return u;
    }
    return -1;
  };
  const y24 = (i) => T.y9b[i] * 65536 + T.y92[i] * 256 + T.y[i];
  const rows = [];
  let last = -999;
  for (let f = FLAT + 1; f < NF - 1; f += STEP) {
    const pl = f * NS; if (!T.on[pl]) continue;
    if (T.x[pl] < PXLO || T.x[pl] > PXHI) continue;
    let pStill = true;
    for (let u = f - FLAT; u <= f; u++) if (T.h[u * NS] !== T.h[pl]) pStill = false;
    if (PSTALL && !pStill) continue;
    for (let s = 1; s < NS; s++) {
      const i = f * NS + s; if (!T.on[i]) continue;
      let still = true;
      for (let u = f - FLAT; u <= f; u++) {
        const j = u * NS + s;
        if (!T.on[j] || T.h[j] !== T.h[i] || Math.abs(T.x[j] - T.x[i]) > 1 || T.scr[j] !== T.scr[i]) still = false;
      }
      if (!still) continue;
      if (ARRV > 0) {                                   // 这具躯体是"被打到这里停下的"：静止段之前 20 帧内走过 ≥ARRV 像元
        const w0 = (f - FLAT - 20) * NS + s, w1 = (f - FLAT) * NS + s;
        if (w0 < 0 || !T.on[w0] || !T.on[w1]) continue;
        if (Math.abs(T.x[w1] - T.x[w0]) < ARRV) continue;
      }
      const d = Math.abs(T.x[i] - T.x[pl]);
      if (T.scr[i] !== T.scr[pl] || d < NEARLO || d > NEARHI) continue;
      const kw = kickWit(f, s);
      if (KICKW > 0 && kw < 0) continue;
      const dy = y24(i) - y24(pl);
      if (DY24 > 0 && Math.abs(dy) > DY24) continue;
      let clear = true;
      for (let t = 1; t < NS; t++) {
        if (t === s) continue;
        const k = f * NS + t;
        if (T.on[k] && (T.scr[k] === T.scr[pl] ? Math.abs(T.x[k] - T.x[pl]) <= FAR : false)) clear = false;
      }
      if (!clear) continue;
      if (f - last < EVERY * STEP) continue;
      last = f;
      rows.push([f, s, T.x[pl], T.x[i], d, "0x" + T.h[i].toString(16), "0x" + T.h[pl].toString(16), dy, kw].join("\t"));
      for (let u = 0; u <= EVERY; u++) { const q = f + u * STEP; if (q < NF && ring2.has(q)) emit(q, ring2.get(q)); }
      if (rows.length >= MAXEV) { f = NF; break; }
    }
  }
  console.log("# --down 判据＝躯体槽 " + FLAT + " 帧索引不变且位移 ≤1 像元＋离玩家 " + NEARLO + ".." + NEARHI +
              " 像元同屏＋其余占用槽离玩家 >" + FAR + " 像元＋玩家像元 " + PXLO + ".." + PXHI +
              (DY24 ? "＋纵深带 |Δy24|≤" + DY24 : "") + (PSTALL ? "＋玩家自身索引不变" : "＋玩家索引可变") +
              "＋静止段之前 20 帧内走过 ≥" + ARRV + " 像元（被打到这儿停下的）" + (KICKW ? "＋静止段前 " + KICKW + " 帧内的踢证人（B＋同屏 ≤" + NEARK + "px＋换索引）" : "") + "；事件=" + rows.length + " 上限 --maxev=" + MAXEV);
  console.log("frame\tslot\t玩家像元\t躯体像元\t间距\t躯体索引\t玩家索引\tΔy24\t踢证人帧");
  for (const r of rows) console.log(r);
  process.exit(0);
}

/* 敌人换动画路由索引的每一次，连同前视读数（维持多久、被击退多远、窗口内玩家按了什么键）*/
const trans = [];
for (let f = 1; TPASS && f < NF; f++) {
  if (!T.on[f * NS]) continue;
  for (let s = 1; s < NS; s++) {
    const i = f * NS + s, p = f * NS;
    if (!T.on[i] || !T.on[i - NS] || T.h[i] === T.h[i - NS]) continue;
    const dsc = T.scr[i] - T.scr[p], dx = T.x[i] - T.x[p], dy = T.y[i] - T.y[p];
    let g = f + 1; while (g < NF && T.on[g * NS + s] && T.h[g * NS + s] === T.h[i]) g++;
    const q = Math.min(f + LOOK, NF - 1) * NS + s;
    let kb;                                            // 正＝被推开（远离玩家），跨屏＝至少一屏
    if (T.scr[q] !== T.scr[i]) kb = 99;
    else { const dd = T.x[q] - T.x[i]; kb = dx <= 0 ? dd : -dd; }
    const win = T.bits.slice(Math.max(0, f - WIN), f + 1);
    const hasB = win.some(b => (b & 2) !== 0), hasA = win.some(b => (b & 1) !== 0);
    trans.push({ f, slot: s, old: T.h[i - NS], new: T.h[i], dsc, dx, dy, hold: g - f, kb,
                 key: hasB && hasA ? "AB" : hasB ? "B" : hasA ? "A" : "-" });
  }
}
if (has("scan")) {
  const cands = trans.filter(t => t.dsc === 0 && Math.abs(t.dy) <= ROW && Math.abs(t.dx) <= NEAR &&
                                  t.key !== "A" && t.key !== "-" && t.kb >= MIN_KB && t.hold >= MIN_HOLD)
                     .sort((a, b) => (b.key === "B") - (a.key === "B") || (b.kb - a.kb) || (b.hold - a.hold));
  console.log("# 候选＝同屏同行同距的敌人换动画索引＋前视 " + LOOK + " 帧被推开 ≥" + MIN_KB +
              "px＋新态维持 ≥" + MIN_HOLD + " 帧＋窗口内玩家按过 B(踢)；候选=" + cands.length +
              "／换索引总次数=" + trans.length);
  console.log("frame\tslot\tdx像元\tdy\t屏号差\t旧索引\t新索引\t维持帧\t击退px\t按键");
  for (const t of cands.slice(0, parseInt(arg("top", "20"), 10)))
    console.log([t.f, t.slot, t.dx, t.dy, t.dsc, "0x" + t.old.toString(16), "0x" + t.new.toString(16),
                 t.hold, t.kb, t.key].join("\t"));
}
function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3); }
  const ct = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; ct[n] = c >>> 0; }
  const crc = b => { let c = 0xffffffff; for (const x of b) c = ct[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
  const chunk = (t, d) => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length);
    const td = Buffer.concat([Buffer.from(t, "ascii"), d]);
    const cc = Buffer.alloc(4); cc.writeUInt32BE(crc(td)); return Buffer.concat([len, td, cc]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr),
                        chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}
/* 一帧 PPU 快照 → PNG（2× 放大＋1px 黑边）；通道序见文件头 */
function emit(f, src) {
  const W = 256 * SCALE, H = 240 * SCALE;
  const rgb = Buffer.alloc(W * H * 3);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const v = src[((y / SCALE) | 0) << 8 | ((x / SCALE) | 0)];
    const o = (y * W + x) * 3;
    if (has("rgb")) { rgb[o] = (v >> 16) & 255; rgb[o + 1] = (v >> 8) & 255; rgb[o + 2] = v & 255; }
    else { rgb[o] = v & 255; rgb[o + 1] = (v >> 8) & 255; rgb[o + 2] = (v >> 16) & 255; }
  }
  const OW = W + 2, OH = H + 2, pad = Buffer.alloc(OW * OH * 3);
  for (let y = 1; y < OH - 1; y++) for (let x = 1; x < OW - 1; x++)
    rgb.copy(pad, (y * OW + x) * 3, ((y - 1) * W + (x - 1)) * 3, ((y - 1) * W + (x - 1)) * 3 + 3);
  fs.mkdirSync(OUTDIR, { recursive: true });
  const out = path.join(OUTDIR, "f" + f + ".png");
  fs.writeFileSync(out, png(OW, OH, pad));
  console.log("wrote", out, OW + "x" + OH);
  return out;
}
if (has("dump")) {
  fs.mkdirSync(OUTDIR, { recursive: true });
  boot();
  const want = new Set(arg("dump", "").split(",").filter(Boolean).map(Number));
  if (!want.size) { console.error("--dump 需要逗号分隔的帧号"); process.exit(2); }
  for (let f = 0; f < NF; f++) {
    if (resets.has(f)) boot();
    m.setButtons(1, frames[f] | 0); m.frame();
    if (pokes.has(f)) for (const [a, v] of pokes.get(f)) ram[a] = v;
    if (!want.has(f)) continue;
    emit(f, m.ppu.snapshot());
    console.log("  通道=" + (has("rgb") ? "RRGGBB" : "页面口径 BBGGRR") + " 逐槽 " +
      [...Array(NS).keys()].map(k => occ(k) ? k + ":屏" + sx(k) + " x=" + px_(k) + " y=" + (ram[0x9b + k] * 65536 + ram[0x92 + k] * 256 + sy(k)) +
                                       " 0x" + sh(k).toString(16) : k + ":-").join("  "));
    if ([...want].every(k2 => k2 <= f)) break;
  }
}
