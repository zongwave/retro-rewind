"use strict";
/* zelda-skin P-Z3 阶段②：皮肤静态门 V1＋出图初筛（承重＝数值门；PNG/ASCII 只给人眼）。
 * 只读 ROM/tapes/idiom/machines；写入只允许本目录 out/**。级别＝〔实测〕。
 *
 * mode=render  某装载帧合成图（ASCII；--png= 另出 PNG）。--src=skin|orig|derived（derived＝派生 ROM 盘上字节）｜--both=1
 * mode=gate    六相静态门（每相**每装载帧**都跑，不抽样）：
 *   G1 字典完整性：枚清单里每一枚都在字典里有位图（缺＝红，不再假装是"两路清单比较"）。
 *   G2 墨形不退：逐枚逐像素「原版有墨 ⇒ 皮肤也有墨」必须成立（＝skin_snap R1 的机器化）。
 *      ⇒ 挡住 整枚画空、半枚（抹半张）、字典偷换一枚（位图对调墨形必变）、接缝断口。
 *      ★勘正（P-Z3 自查）：旧版 G2 是"格级墨存在性"、G3 是"交界相接点"，两者都有构造性盲区：
 *        重叠格里抹掉一整枚＝格子照样有墨（实测 $15 站窗 109/109 全重叠，抹掉不红）；
 *        抹掉同格上半也不动交界行。旧版 G1 两路渲染吃同一张清单⇒恒 0＝构造性空门。
 *        三条都已拆，换成下面这组每条都能被自己的牙跑红（--mode=teeth 五案例全红才算有牙）。
 *   G4 调色板槽 ⊆ {pal0,pal1}。
 *   G5 字典逐枚：非全空＋图色 ≤3＋行法（^[.123]{8}$）。
 *   G6 预算门：六相并集枚数 ≤ --budget(87) 且全部落常驻半 R0；否则 FAIL 停手报线主（不自扩预算）。
 *   信息行（不设门、只登记）：皮肤相对原版的**新增墨格**数＝"只增不退"里"增"的量（帽尖/耳朵/盾缘）。
 * mode=teeth   牙：五种故意错画 ⇒ 对应门必须变红（门不红＝门是假的）。目标枚从窗口数据里现选，
 *   并且每个案例先断言"突变确实落在被检数据上"（不可达＝没牙＝该案例 FAIL，防空变异）。
 * 例：node skin_check.js --mode=gate --seq=<六相 seq 件,...>
 */
const fs = require("fs"), path = require("path"), zlib = require("zlib");
const S = require("./skin_sheet.js");
const { TILES } = require("./skin_tiles.js");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
/* 实测运行时精灵调色板（skin_pal.js：f8501/f12800/f14800 同值；f7101 时 pal0 第 3 色＝#476DFF）
 * 像素值→色：1/$3F11..14、2/$3F12..15、3/$3F13..16（值 0＝透明）*/
const PALFIX = { 0: { 1: 0x000000, 2: 0x0019bc, 3: 0xc7d1ff }, 1: { 1: 0x000000, 2: 0xdc0e22, 3: 0xff7981 } };
function png(w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; rgb.copy(raw, y * (w * 3 + 1) + 1, y * w * 3, (y + 1) * w * 3); }
  const ct = []; for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; ct[n] = c >>> 0; }
  const crc = b => { let c = 0xffffffff; for (const x of b) c = ct[(c ^ x) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
  const chunk = (t, d) => { const len = Buffer.alloc(4); len.writeUInt32BE(d.length);
    const td = Buffer.concat([Buffer.from(t, "ascii"), d]); const cc = Buffer.alloc(4); cc.writeUInt32BE(crc(td)); return Buffer.concat([len, td, cc]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", zlib.deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0))]);
}
let OVERRIDE = null;                                   // teeth 用：临时顶掉某枚位图
/* V3 用：--src=derived ＝**不读字典**，直接按运行期文件偏移解派生 ROM 的 CHR 字节。
   与字典等值这件事由 skin_v3.js 的"派生 ROM 逐枚解出 == 字典位图"断言承重，这里只如实解盘上字节。*/
let DER = null;
function derivedRows(t) {
  if (!DER) DER = fs.readFileSync(path.resolve(__dirname, arg("derived", "out/dd2_link_skin.nes")));
  const o = S.tileOff(t), b = DER.slice(o, o + 16), out = [];
  for (let y = 0; y < 8; y++) { const r = []; for (let x = 0; x < 8; x++) { const bit = 7 - x; r.push(((b[y] >> bit) & 1) | (((b[y + 8] >> bit) & 1) << 1)); } out.push(r); }
  return out;
}
function rowsOf(t, src) {
  const k = t.toString(16).padStart(2, "0");
  if (OVERRIDE && OVERRIDE[k]) return OVERRIDE[k].map(r => r.split("").map(c => (c === "." ? 0 : +c)));
  if (src === "orig") return S.tileRows(t);
  if (src === "derived") return derivedRows(t);   // 派生 ROM 盘上字节（V3）
  const e = TILES[k]; if (!e) return null;             // 缺字典项＝G1 计数，不在这抛
  return e.art.map(r => r.split("").map(c => (/[123]/.test(c) ? +c : 0)));
}
function render(ents, src) {
  const X0 = Math.min(...ents.map(e => e.x)), Y0 = Math.min(...ents.map(e => e.y));
  const W = Math.max(...ents.map(e => e.x)) + 8 - X0, H = Math.max(...ents.map(e => e.y)) + 8 - Y0;
  const grid = Array.from({ length: H }, () => Array(W).fill(null));
  for (const e of ents.slice().sort((a, b) => (b.seq || 0) - (a.seq || 0))) {   // NES：OAM 序号小者优先⇒逆序落笔
    let rows = rowsOf(e.tile, src); if (!rows) continue;
    if (e.V) rows = rows.slice().reverse();
    if (e.H) rows = rows.map(r => r.slice().reverse());
    const gy = e.y - Y0, gx = e.x - X0;
    for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
      const v = rows[y][x]; if (!v) continue;
      const py = gy + y, px = gx + x;
      if (py < 0 || py >= H || px < 0 || px >= W) continue;
      grid[py][px] = { v, pal: e.pal };
    }
  }
  return { W, H, grid };
}
const CHM = { 1: "1", 2: "2", 3: "3" };
const ascii = (r) => { const o = []; for (let y = 0; y < r.H; y++) o.push(String(y).padStart(2) + " " + r.grid[y].map(c => (c ? CHM[c.v] : ".")).join("")); return o; };
function loadFrames(files) { const out = []; for (const f of files) for (const fr of S.seqFrames(f)) { fr.ents.forEach((e, i) => { e.seq = i; }); out.push(fr); } return out; }
/* 静态门主体：G1 字典完整性／G2 墨形不退（逐枚逐像素 ⊇）／G4 调色板槽；G6 并集在调用处判 */
function gate(files, labels, quiet) {
  const R = { frames: 0, g1: 0, g2: 0, g4: 0, added: 0, union: new Map(), touchedTiles: new Set() };
  files.forEach((fp, i) => {
    const name = (labels && labels[i]) || path.basename(fp);
    const frames = loadFrames([fp]); let b1 = 0, b2 = 0, b4 = 0, added = 0; const det = [];
    for (const f of frames) {
      R.frames++;
      const pals = [...new Set(f.ents.map(e => e.pal))];
      if (pals.some(p => p > 1)) { b4++; if (det.length < 8) det.push(`f${f.f} G4 用了 pal${pals.join("/")}`); }
      for (const e of f.ents) {
        const k = e.tile.toString(16).padStart(2, "0");
        R.union.set(k, e.tile < 0x80 ? "R0" : "R1");
        const m = rowsOf(e.tile, "skin");
        if (!m) { b1++; if (det.length < 8) det.push(`f${f.f} G1 字典里没有 $${k}`); continue; }
        R.touchedTiles.add(k);
        const o = S.tileRows(e.tile);
        let miss = 0, add = 0;
        for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
          const oi = !!o[y][x], mi = !!m[y][x];
          if (oi && !mi) miss++; else if (!oi && mi) add++;
        }
        if (miss) { b2++; if (det.length < 8) det.push(`f${f.f} G2 $${k} 退墨 ${miss} 格（原版有墨处皮肤为空）`); }
        added += add;
      }
    }
    R.g1 += b1; R.g2 += b2; R.g4 += b4; R.added += added;
    if (!quiet) console.log(`## ${name}：装载帧=${frames.length}  G1(缺字典)=${b1} G2(退墨枚次)=${b2} G4(超槽)=${b4}` + (det.length ? "\n#   " + det.slice(0, 8).join("\n#   ") : ""));
  });
  return R;
}
const g5bad = () => { const out = [];
  for (const [k, e] of Object.entries(TILES)) { const vals = new Set(); let ink = 0;
    for (const r of e.art) for (const c of r) { if (c === ".") continue; vals.add(c); ink++; }
    if (!ink) out.push(`\$${k} 全空`); if (vals.size > 3) out.push(`\$${k} 图色 ${vals.size}＞3`);
    for (const r of e.art) if (!/^[.123]{8}$/.test(r)) out.push(`\$${k} 行法「${r}」`); }
  return out; };

const MODE = arg("mode", "render");
if (MODE === "render") {
  const at = +arg("at"), files = (arg("seq", "") || "").split(",").filter(x => x);
  const fr = loadFrames(files).find(f => f.f === at);
  if (!fr) throw new Error(`seq 件里没有装载帧 f${at}`);
  console.log(`# f${at} 枚=${fr.ents.length}（枚清单＝原版实测组合表，皮肤不改它）`);
  console.log("# 逐枚 tile/pal/H-V/格(行,列)：" + fr.ents.map(e => `$${e.tile.toString(16)}p${e.pal}${e.H ? "H" : ""}${e.V ? "V" : ""}`).join(" "));
  for (const src of (arg("both") === "1" ? ["orig", "skin"] : [arg("src", "skin")])) {
    const r = render(fr.ents, src);
    console.log(`\n# src=${src} 合成 bbox ${r.W}x${r.H}`);
    for (const l of ascii(r)) console.log(l);
    if (arg("png")) {
      const rgb = Buffer.alloc(r.W * r.H * 3);
      for (let y = 0; y < r.H; y++) for (let x = 0; x < r.W; x++) {
        const c = r.grid[y][x]; const col = c ? PALFIX[c.pal][c.v] : 0x303030;
        rgb[y * r.W * 3 + x * 3] = (col >> 16) & 255; rgb[y * r.W * 3 + x * 3 + 1] = (col >> 8) & 255; rgb[y * r.W * 3 + x * 3 + 2] = col & 255; }
      const p = path.resolve(__dirname, arg("png").replace(/\.png$/, "") + `_${src}.png`);
      fs.mkdirSync(path.dirname(p), { recursive: true });
      fs.writeFileSync(p, png(r.W, r.H, rgb));
      console.log("# PNG -> " + path.relative(process.cwd(), p) + `（${r.W}x${r.H} 1 倍；实测调色板；人眼初筛，不是正确性证据）`);
    }
  }
  process.exit(0);
}
if (MODE === "teeth") {
  const one = [(arg("seq") || "").split(",").filter(x => x)[0]];
  const clone = (o) => JSON.parse(JSON.stringify(o));
  const frames = loadFrames(one);
  const used = new Map();                                   // tile -> 出现次数
  const inkTop = new Map();                                 // tile -> 原版上半墨格数
  for (const f of frames) for (const e of f.ents) {
    const k = e.tile.toString(16).padStart(2, "0");
    used.set(k, (used.get(k) || 0) + 1);
    if (!inkTop.has(k)) { const o = S.tileRows(e.tile); let n = 0; for (let y = 0; y < 4; y++) for (let x = 0; x < 8; x++) if (o[y][x]) n++; inkTop.set(k, n); }
  }
  const byUse = [...used].sort((a, b) => b[1] - a[1]).map(([k]) => k);
  const cases = [];
  const run = () => gate(one, ["牙窗"], true);
  /* E1 整枚画空：目标＝该窗用得最多的枚（可达性＝出现 ${used} 次>0）⇒ G2 必须红 */
  const t1 = byUse[0];
  OVERRIDE = { [t1]: ["........", "........", "........", "........", "........", "........", "........", "........"] };
  { const R = run(); cases.push([`E1 把 \$${t1} 画成整枚全空（本窗 ${used.get(t1)} 帧用到）`, R.g2 > 0, used.get(t1) > 0]); }
  /* E2 半枚：抹掉上半 4 行，目标＝上半有墨的常用枚 ⇒ G2 必须红 */
  const t2 = byUse.find(k => inkTop.get(k) >= 2) || byUse[0];
  OVERRIDE = { [t2]: ["........", "........", "........", "........", ...clone(TILES[t2].art).slice(4)] };
  { const R = run(); cases.push([`E2 抹掉 \$${t2} 上半 4 行（半枚；原上半墨=${inkTop.get(t2)}）`, R.g2 > 0, inkTop.get(t2) > 0]); }
  OVERRIDE = null;
  /* E3 字典偷换：对调窗内两枚的位图（墨形不同）⇒ G2 必须红 */
  const shape = (k) => TILES[k].art.join("/");
  const pair = (() => { for (let i = 0; i < byUse.length; i++) for (let j = i + 1; j < byUse.length; j++)
    if (shape(byUse[i]) !== shape(byUse[j])) return [byUse[i], byUse[j]]; return null; })();
  let e3ok = false, e3reach = false;
  if (pair) {
    const [a, b] = pair; const sa = clone(TILES[a].art), sb = clone(TILES[b].art);
    TILES[a].art = sb; TILES[b].art = sa;
    e3ok = run().g2 > 0; e3reach = true;
    TILES[a].art = sa; TILES[b].art = sb;
    cases.push([`E3 对调 \$${a} 与 \$${b} 的位图（字典偷换）`, e3ok, e3reach]);
  } else cases.push(["E3 找不到两枚墨形不同的常用枚（案例不可达）", false, false]);
  /* E4 第 4 色注入：往字典塞一枚含非法字符/超色的 → G5 必须抓到 */
  {
    TILES.zz = { pal: 0, note: "牙：假 4 色枚", art: ["44444444", "44444444", "44444444", "44444444", "44444444", "44444444", "44444444", "44444444"] };
    const bad = g5bad().filter(s => s.includes("$zz")).length;
    delete TILES.zz;
    cases.push(["E4 字典塞一枚非法字符 '4'（2bpp 画不出第 4 色）", bad > 0, true]);
  }
  /* E5 缺字典项：删一枚窗内必用枚 ⇒ G1 必须红（旧版这里会直接抛＝不算门红，先补计数腿再测） */
  {
    const k = byUse[0]; const saved = TILES[k]; delete TILES[k];
    const R = run(); TILES[k] = saved;
    cases.push([`E5 删掉字典里的 \$${k}（缺字典项）`, R.g1 > 0, used.get(k) > 0]);
  }
  let ok = 0;
  for (const [name, red, reach] of cases) {
    const verdict = !reach ? "案例不可达＝没牙（假）" : red ? "红（门有牙）" : "没红（门是假的！）";
    console.log(`# ${name} ⇒ ${verdict}`);
    if (reach && red) ok++;
  }
  console.log(`# 牙结论＝${ok}/${cases.length} 红`);
  process.exit(ok === cases.length ? 0 : 1);
}
/* gate（默认） */
const files = (arg("seq", "") || "").split(",").filter(x => x);
if (!files.length) { console.log("# 需要 --seq=<seq 读数件,...>"); process.exit(1); }
const ZH = { stand: "站立", walk: "行走", hit: "受击", down: "倒地", atkA: "攻击A(拳)", atkB: "攻击B(踢)", jump_extra: "跳跃(附加)", clear_extra: "过关(附加)" };
const labels = files.map(f => { const m = path.basename(f).match(/(?:v1_seq_|l4_W\d_|)([a-zA-Z]+[AB]?)_/); return (m && ZH[m[1]]) || path.basename(f); });
const R = gate(files, labels);
const g5 = g5bad();
const BUD = +arg("budget", "87");
const uR1 = [...R.union].filter(([, h]) => h === "R1");
/* V1 交付：逐相枚清单（工具产，不手算） */
files.forEach((fp, i) => {
  const one = gate([fp], [labels[i]], true);
  const u = [...one.union].sort((a, b) => parseInt(a[0], 16) - parseInt(b[0], 16));
  console.log(`## V1 枚清单 ${labels[i]}：${u.length} 枚（R0 ${u.filter(([, h]) => h === "R0").length}／R1 ${u.filter(([, h]) => h === "R1").length}） ` + u.map(([k, h]) => "$" + k).join(" "));
});
console.log(`\n# G5 字典逐枚（非全空＋≤3 图色＋行法）违规=${g5.length}${g5.length ? " ⇒ " + g5.join(" ") : ""}`);
console.log(`# G6 预算门：六相并集枚=${R.union.size}（R0 ${R.union.size - uR1.length}／R1 ${uR1.length}） 上限 ${BUD} ⇒ ${R.union.size <= BUD && !uR1.length ? "PASS" : "FAIL（停手报线主，不自扩预算）"}` + (uR1.length ? `；R1 清单=${uR1.map(([k]) => "$" + k).join(" ")}` : ""));
console.log(`# 信息：皮肤新增墨格合计=${R.added}（"只增不退"里"增"的量＝帽尖/耳朵/盾缘等；不设门，登记）`);
const pass = R.g1 === 0 && R.g2 === 0 && R.g4 === 0 && !g5.length && R.union.size <= BUD && !uR1.length;
console.log(`# 静态门结论＝${pass ? "PASS" : "FAIL"}（装载帧合计=${R.frames}；G1=${R.g1} G2=${R.g2} G4=${R.g4}）`);
process.exit(pass ? 0 : 1);
