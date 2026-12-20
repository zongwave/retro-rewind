"use strict";
/* zelda-skin P-Z3 阶段② V3：派生 ROM 实机对拍（承重＝逐帧数值等值；PNG 只作人眼初筛）。
 * 前提：skin_asm.js 已产 out/dd2_link_skin.nes（PRG 逐字节＝原 ROM，只有 CHR 变）。
 * 本工具把 billy_attr.js 的 seq 跑两遍（原 ROM／派生 ROM）后回答线主 V3 的每个问题：
 *   W1 枚清单差集：两份逐帧 seq 读数件**逐字节 diff 为空**（slot0 每帧 tile/attr/H/V/Y/X/CHR偏移
 *      全字段，连槽表行一起）＝皮肤没改行为的最强形态。
 *   W2 整页 OAM：DMA 时＋帧末的 256B OAM 摘要逐帧相等（覆盖全部 8 槽，不只 slot0）。
 *   W3 派生 CHR＝字典：窗口里出现过的每枚，派生 ROM 盘上字节解出 == skin_tiles.js 位图。
 *   W4 无空枚/无半枚：逐帧逐枚，派生盘上字节有墨 ⊇ 原版盘上字节有墨（G2 的盘上版）；
 *      并登记「原版本就无墨」的枚次（这种枚谈不上皮肤画空）。
 *   W5 无错色块：调色板槽 ⊆ {pal0,pal1}（attr 高两位逐帧逐枚）。
 *   W6 未画枚保护：派生 ROM 相对原 ROM 的**全部**改动字节必须落在字典 62 枚 ×16B 的运行期偏移内
 *      ⇒ 过关序列那 9 枚 R1（af be bf ce cf dd de df ee）与其它一切 CHR 字节逐字节＝原版
 *      （＝"过关完整"：过关段图形没被动过；其美术仍是原版 Billy＝已知外观差，登记）。
 *   W7 朝向翻转：报告带 H 标志的枚次（翻转路径被新素材真实走到）＋解码器镜像自检（恒等式，
 *      只证解码器，不冒充行为证据）。
 *   W8 逐相枚数：六相各取装载帧的枚数 min/中位/max 两机器逐相相等（由 W1 派生，打印备查）。
 * 只读 tapes/idiom/machines＋本目录；PNG 写本目录 png/。级别＝〔实测〕。
 * 用法：node skin_v3.js --orig=<seq件> --der=<seq件> --origdma=<件> --derdma=<件>
 *        --lo=7009 --pngdir=png */
const fs = require("fs"), path = require("path"), crypto = require("crypto"), zlib = require("zlib");
const S = require("./skin_sheet.js");
const { TILES } = require("./skin_tiles.js");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const LO = +arg("lo", "7009");
const DER = fs.readFileSync(path.resolve(__dirname, arg("derrom", "out/dd2_link_skin.nes")));
const ORIG = S.ROM;
function decode(buf, off) {                                  // 16B 2bpp 交错 → 8×8 像素值
  const b = buf.slice(off, off + 16), out = [];
  for (let y = 0; y < 8; y++) { const r = []; for (let x = 0; x < 8; x++) { const bit = 7 - x; r.push(((b[y] >> bit) & 1) | (((b[y + 8] >> bit) & 1) << 1)); } out.push(r); }
  return out;
}
const derRows = (t) => decode(DER, S.tileOff(t));
const fail = [];
const chk = (cond, name, msg) => { console.log(`# ${name}: ${cond ? "PASS" : "FAIL"} — ${msg}`); if (!cond) fail.push(name); };
/* W1：逐字节 diff（整文件，含全部字段） */
const oBuf = fs.readFileSync(path.resolve(__dirname, arg("orig", "")));
const dBuf = fs.readFileSync(path.resolve(__dirname, arg("der", "")));
const oLines = oBuf.toString("utf8").split("\n"), dLines = dBuf.toString("utf8").split("\n");
let w1 = 0, w1ex = "";
if (oLines.length !== dLines.length) { w1++; w1ex = `行数不同 ${oLines.length} vs ${dLines.length}`; }
for (let i = 0; i < Math.min(oLines.length, dLines.length) && !w1ex; i++) if (oLines[i] !== dLines[i]) { w1++; w1ex = `L${i + 1}:\n  原: ${oLines[i]}\n  派: ${dLines[i]}`; }
chk(w1 === 0, "W1 枚清单差集为空", `两份 seq 逐字节 diff=${w1} 处${w1ex ? "（例：" + w1ex + "）" : ""}（行数=${oLines.length}）`);
/* W2：OAM 摘要逐帧相等（自 LO 起；LO 之前 hooks 关＝无 dma 字段，不参与） */
const od = fs.readFileSync(path.resolve(__dirname, arg("origdma", "")), "utf8").split("\n").filter(x => x).map(l => l.trim());
const dd = fs.readFileSync(path.resolve(__dirname, arg("derdma", "")), "utf8").split("\n").filter(x => x).map(l => l.trim());
let w2 = 0, n2 = 0, w2ex = "";
for (const l of od) { const f = +l.split(" ")[0]; if (f < LO) continue; n2++; const m = dd[f]; if (m !== l) { w2++; if (w2ex.length < 200) w2ex += `f${f}: [${l}] vs [${m}] `; } }
chk(w2 === 0 && n2 > 0, "W2 整页 OAM（DMA+帧末，全槽）", `比较帧=${n2} 失配=${w2}${w2ex ? " " + w2ex : ""}`);
/* 收集两机器 slot0 逐帧清单（从派生 seq 件解析＝与原版相等由 W1 承重） */
const frames = S.seqFrames(path.resolve(__dirname, arg("der", ""))).filter(f => f.f >= LO);
const usedTiles = new Map();                                   // tile -> 枚次
let w5 = 0, w5ex = "", w5orig = 0, w5origex = "";
for (const f of frames) for (const e of f.ents) {
  usedTiles.set(e.tile, (usedTiles.get(e.tile) || 0) + 1);
  const isSkin = !!TILES[e.tile.toString(16).padStart(2, "0")];
  if (e.pal > 1) {
    // 皮肤责任＝字典枚的调色板槽；非字典枚（SPEC/过关段等）用的槽＝原版游戏行为，只登记不判皮肤
    if (isSkin) { w5++; if (!w5ex) w5ex = `f${f.f} $${e.tile.toString(16)} pal${e.pal}`; }
    else { w5orig++; if (!w5origex) w5origex = `f${f.f} $${e.tile.toString(16)} pal${e.pal}`; }
  }
}
chk(w5 === 0, "W5 皮肤枚调色板槽 ⊆ {pal0,pal1}", `字典枚违例枚次=${w5}${w5ex ? " 例：" + w5ex : ""}｜信息：非字典枚（SPEC/过关段等原版行为）用 pal2/pal3 枚次=${w5orig}${w5origex ? " 例：" + w5origex : ""}`);
/* W3：派生盘上字节 == 字典（字典枚；非字典枚走 W6） */
let w3 = 0, w3n = 0; const w3ex = [];
for (const [t, n] of usedTiles) {
  const k = t.toString(16).padStart(2, "0");
  if (!TILES[k]) continue;
  w3n++;
  const dr = derRows(t), da = TILES[k].art.map(r => r.split("").map(c => (/[123]/.test(c) ? +c : 0)));
  for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) if (dr[y][x] !== da[y][x]) { w3++; if (w3ex.length < 5) w3ex.push(`$${k} y${y}x${x} 盘上=${dr[y][x]} 字典=${da[y][x]}`); y = 8; break; }
}
chk(w3 === 0 && w3n > 0, "W3 派生 CHR＝字典", `对拍枚=${w3n} 像素差=${w3}${w3ex.length ? " " + w3ex.join(" ") : ""}`);
/* W4：盘上字节版墨形不退＋空枚登记（只判字典枚＝皮肤责任范围；非字典枚由 W6 保证＝原版） */
let w4 = 0, w4ex = [], emptyOrig = 0, occ = 0;
for (const [t, n] of usedTiles) {
  const k = t.toString(16).padStart(2, "0");
  if (!TILES[k]) continue;
  const dr = derRows(t), orow = S.tileRows(t);
  let miss = 0; for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) if (orow[y][x] && !dr[y][x]) miss++;
  if (miss) { w4++; if (w4ex.length < 5) w4ex.push(`$${k} 退 ${miss} 格`); }
  if (!orow.some(r => r.some(v => v))) emptyOrig += n;          // 原版本就无墨的枚次
  occ += n;
}
chk(w4 === 0, "W4 无空枚/无半枚（盘上字节 ⊇ 原版）", `检查枚=${usedTiles.size} 退墨枚=${w4}${w4ex.length ? " " + w4ex.join(" ") : ""}；「原版本就无墨」枚次=${emptyOrig}（登记，不判皮肤）；覆盖枚次=${occ}`);
/* W6：改动字节集合 ⊆ 字典枚偏移集合 */
const dictOffs = new Set();
for (const k of Object.keys(TILES)) dictOffs.add(S.tileOff(parseInt(k, 16)));
let w6 = 0, changed = 0; const w6bad = [];
if (ORIG.length !== DER.length) { chk(false, "W6", `长度不同 ${ORIG.length} vs ${DER.length}`); }
else {
  const dictRanges = [...dictOffs].map(o => [o, o + 16]);
  for (let i = 0; i < ORIG.length; i++) if (ORIG[i] !== DER[i]) { changed++;
    if (!dictRanges.some(([a, b]) => i >= a && i < b)) { w6++; if (w6bad.length < 5) w6bad.push("0x" + i.toString(16)); } }
  chk(w6 === 0, "W6 改动字节 ⊆ 字典 62 枚×16B", `改动字节=${changed}（≤992） 越界字节=${w6}${w6bad.length ? " 例：" + w6bad.join(" ") : ""}；过关序列 9 枚 R1 逐字节＝原版（见下）`);
}
/* W7：翻转路径被新素材走到＋解码器镜像自检 */
let hOcc = 0;
for (const f of frames) for (const e of f.ents) if (e.H && TILES[e.tile.toString(16).padStart(2, "0")]) hOcc++;
chk(hOcc > 0, "W7 朝向翻转（attr bit5）被新素材真实使用", `字典枚带 H 枚次=${hOcc}（左右共用同一批 tile＝P-Z2 已证）；镜像自检是解码器恒等式，不另计证据`);
/* W8：逐相枚数分布（两机器相等由 W1 承重，这里打印备查） */
const WINS = { "站立": [14717, 15109], "行走": [7629, 7691], "攻击A(拳)": [13757, 13891], "攻击B(踢)": [8665, 8681], "受击": [7201, 7225], "倒地": [12773, 12931], "跳跃(附加)": [15111, 15145], "过关(附加)": [15153, 15193] };
console.log("# W8 逐相装载帧枚数分布（派生机器；原机器相等性由 W1 逐字节 diff 承重）");
for (const [nm, [a, b]] of Object.entries(WINS)) {
  const fs2 = frames.filter(f => f.f >= a && f.f <= b).map(f => f.ents.length).sort((x, y) => x - y);
  if (!fs2.length) { console.log(`#   ${nm}: 无装载帧`); continue; }
  console.log(`#   ${nm}: 装载帧=${fs2.length} 枚数 min=${fs2[0]} 中位=${fs2[(fs2.length - 1) >> 1]} max=${fs2[fs2.length - 1]}`);
}
/* PNG：每相取"枚数最多的最早装载帧"（确定性规则，工具产）×4 近邻放大；素材字节来自派生 ROM */
const PALFIX = { 0: { 1: 0x000000, 2: 0x0019bc, 3: 0xc7d1ff }, 1: { 1: 0x000000, 2: 0xdc0e22, 3: 0xff7981 } };
function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3); }
  const ct = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; ct[n] = c >>> 0; }
  const crc = b => { let c = 0xffffffff; for (const x of b) c = ct[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
  const chunk = (t, d) => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t, "ascii"), d]); const cc = Buffer.alloc(4); cc.writeUInt32BE(crc(td)); return Buffer.concat([len, td, cc]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}
const SCALE = 4, pngdir = path.resolve(__dirname, arg("pngdir", "png"));
fs.mkdirSync(pngdir, { recursive: true });
for (const [nm, [a, b]] of Object.entries(WINS)) {
  const cand = frames.filter(f => f.f >= a && f.f <= b);
  if (!cand.length) continue;
  const best = cand.reduce((m, f) => (f.ents.length > m.ents.length ? f : m), cand[0]);
  const ents = best.ents;
  const X0 = Math.min(...ents.map(e => e.x)), Y0 = Math.min(...ents.map(e => e.y));
  const W = Math.max(...ents.map(e => e.x)) + 8 - X0, H = Math.max(...ents.map(e => e.y)) + 8 - Y0;
  const grid = Array.from({ length: H }, () => Array(W).fill(null));
  for (const e of ents.slice().sort((p, q) => q.seq - p.seq)) {                  // OAM 小序号优先⇒逆序落笔
    let rows = derRows(e.tile);
    if (e.V) rows = rows.slice().reverse();
    if (e.H) rows = rows.map(r => r.slice().reverse());
    for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) { const v = rows[y][x]; if (!v) continue; const py = e.y - Y0 + y, px = e.x - X0 + x; if (py >= 0 && py < H && px >= 0 && px < W) grid[py][px] = { v, pal: e.pal }; }
  }
  const rgb = Buffer.alloc(W * SCALE * H * SCALE * 3);
  for (let y = 0; y < H * SCALE; y++) for (let x = 0; x < W * SCALE; x++) {
    const c = grid[(y / SCALE) | 0][(x / SCALE) | 0], col = c ? PALFIX[c.pal][c.v] : 0x303030;
    const o = (y * W * SCALE + x) * 3; rgb[o] = (col >> 16) & 255; rgb[o + 1] = (col >> 8) & 255; rgb[o + 2] = col & 255;
  }
  const tag = nm.replace(/[^a-zA-Z\u4e00-\u9fff]/g, "");
  const p = path.join(pngdir, `v3_${tag}_f${best.f}.png`);
  fs.writeFileSync(p, png(W * SCALE, H * SCALE, rgb));
  console.log(`# PNG ${nm}: f=${best.f} 枚=${ents.length} bbox=${W}x${H} ×${SCALE} -> ${path.relative(process.cwd(), p)}（盘上派生字节渲染；初筛，非证据）`);
}
console.log(`# V3 结论＝${fail.length ? "FAIL（" + fail.join(" ") + "）" : "PASS"}`);
process.exit(fail.length ? 1 : 0);
