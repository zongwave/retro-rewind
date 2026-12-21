"use strict";
/* zelda-skin P-Z4：256KB CHR 扩展派生 ROM 装配器（红线：原 ROM/gen 只读，产物只落 out/**）。
 * 改动集合（全部逐站断言后写入；任何一处原值不符＝停手）：
 *   头 byte5: 0x10→0x20（CHR 16→32 个 8K 组＝256 页×1K；machine.js parseNes 页表按此构建，无硬编码）
 *   PRG 5 字节（站点表＝share_audit 动态读数 + 模式搜索字节级钉死，notes-pZ4.md §3）：
 *     0x1904c #$40→#$80（配置装载站#1 的 R0 常数；MMC3 chrSel=1 ⇒ cmd0→slot4/5＝精灵 $1000 半）
 *     0x1909a #$40→#$80（配置装载站#2 同常数，f4790 带段实测走它）
 *     0x19af5/0x19c67/0x19e40 $42→$82（关卡配置表 R1 项＝cmd1→slot6/7；f5154/f6603/f7068 各装载一次）
 *   追加 128KB：page128=copy(64)+字典 art@pos(t<0x40)、page129=copy(65)+art@pos(t-0x40)、
 *              page130=copy(66)+CLEAR art@{2f,3e,3f}、page131=copy(67)+art@{0e,0f,1d,1e,1f,2e}、
 *              page132..255 全 0x00（填充登记：无任何站点指向，$FF1E 桩永远写 ≤$82/$5c/$00/临时 $74-$7e）。
 * 不动清单（证人进 json）：0x19ab9=$4e（boss 配置）、0x1ef33=$5c（标题）、1fd7d boot $00、
 *   第二族 #\$5A@0x190a0（f4790 段 R1；该段 p0 无 R1 读数）、overlay 1cd4c-63（存-还原读活 RAM＝对补丁透明）。
 * 门（本脚本内自检，红＝不产出）：
 *   A1 输入 md5/长度/byte5；A2 逐站原值；A3 产物 vs 原 diff＝恰 {byte5}∪PRG5 站（0..0x40010 区间）；
 *   A4 前 128KB CHR 逐字节＝原（sha 证人）；A5 逐页 art 回读解码＝字典位图逐字节；
 *   A6 page132+ 全零；A7 控制件（--ctrl 另产）＝仅头 1B＋追加页全 copy、PRG 逐字节＝原。
 * 用法：node chr_ext_asm.js [--root=/tmp/pz4/main] [--outdir=out]
 * 级别＝〔实测〕。*/
"use strict";
const fs = require("fs"), path = require("path"), crypto = require("crypto");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const ROOT = arg("root", "") ? path.resolve(arg("root")) : null;
const G = ROOT ? path.join(ROOT, "implementations/js/games/doubledragon_js")
               : path.join(__dirname, "..", "..");
const ROM = require(path.join(G, "workshop/tools/rom_image.js")).readRom([]);
const { TILES: D0 } = require("./skin_tiles.js");        // R0 六相字典 62 枚（P-Z3）
const { TILES: D1 } = require("./skin_tiles_r1.js");     // CLEAR 9 枚（本批）
const OUT = path.resolve(__dirname, arg("outdir", "out"));
const sha = b => crypto.createHash("sha256").update(b).digest("hex");
const md5 = b => crypto.createHash("md5").update(b).digest("hex");

const ORIG_MD5 = "b83eaf48d6047101ad604c830ba44e3a";     // rom_image 重建图（抽取期登记同源）
const CHR0 = 0x20010, CHRB = 0x40010;                    // 原 CHR 区 [0x20010,0x40010)
if (md5(ROM) !== ORIG_MD5 || ROM.length !== 262160 || ROM[5] !== 0x10)
  throw new Error(`A1 输入不符：md5=${md5(ROM)} len=${ROM.length} byte5=${ROM[5]}`);
const STATIONS = [
  { off: 0x1904c, old: 0x40, neu: 0x80, imm: true, op: 0xa9, what: "LDA #$40 立即数（配置装载站#1 → $0498 → MMC3 cmd0 每帧重放）" },
  { off: 0x1909a, old: 0x40, neu: 0x80, imm: true, op: 0xa9, what: "LDA #$40 立即数（配置装载站#2，f4790 段实测）" },
  { off: 0x1ff1c, old: 0x40, neu: 0x80, imm: true, op: 0xc9, what: "CMP #$40 立即数（CPU $FF08 重放例程 $FF0B；★计时承重：BEQ-taken 2 周期 vs BEQ+BDC 4 周期，见 notes-pZ4.md §3）" },
  { off: 0x19af5, old: 0x42, neu: 0x82, what: "关卡配置表 R1 项 #1（f5154 装载）" },
  { off: 0x19c67, old: 0x42, neu: 0x82, what: "关卡配置表 R1 项 #2（f6603 装载）" },
  { off: 0x19e40, old: 0x42, neu: 0x82, what: "关卡配置表 R1 项 #3（f7068 装载＝CLEAR 所在配置）" }];
const UNTouched = [
  { off: 0x19ab9, must: 0x4e, why: "boss 配置 R1 项（page78/79）：p0 在其上有读数且他槽 40/49 位 → 范围外，不判不换" },
  { off: 0x1ef33, must: 0x5c, why: "标题 R0 常数（f4 一次；页面 92/93 不在换 bank 站点链上）" },
  { off: 0x1909f, must: 0x5a, why: "装载站#2 的 R1=#$5A（f4790 段；该段 p0 R1 可见读数=0，登记）" }];
for (const s of STATIONS) if (ROM[s.off] !== s.old) throw new Error(`A2 站点原值不符 @0x${s.off.toString(16)}：${ROM[s.off]}≠${s.old}`);
for (const u of UNTouched) if (ROM[u.off] !== u.must) throw new Error(`A2 不动清单原值不符 @0x${u.off.toString(16)}：${ROM[u.off]}≠${u.must}`);
if (ROM[16 + 0x1904c - 1] === undefined) throw new Error("range");   // no-op 边界哨
// LDA 操作码上下文（防“值对但站错”）：0x1904b/0x19099 必须是 A9；表项无操作码⇒登记 16B 记录指纹
for (const s2 of STATIONS) if (s2.imm && ROM[s2.off - 1] !== s2.op)
  throw new Error(`A2 操作码上下文 @0x${(s2.off-1).toString(16)}＝` +
    ROM[s2.off-1].toString(16) + ` ≠ 登记 op=` + s2.op.toString(16) + `（非该指令的立即数）`);
// A8 同源对：R0 装载站（A9 #old）与比较器（C9 #old）必须同旧值同新值，只改一边＝造原机没有的慢路径
{ const load = STATIONS.filter(x => x.imm && x.op === 0xa9), cmp = STATIONS.filter(x => x.imm && x.op === 0xc9);
  if (load.length && cmp.length !== 1)
    throw new Error(`A8 有 ${load.length} 个 R0 装载站却配了 ${cmp.length} 个比较器站（须恰 1，见 notes §3）`);
  for (const c of cmp) for (const l of load)
    if (c.old !== l.old || c.neu !== l.neu)
      throw new Error(`A8 比较器 0x${c.off.toString(16)} 与装载站 0x${l.off.toString(16)} 旧/新值不成对`); }
const rec = off => sha(ROM.subarray(off - 8, off + 8));

function encode(art) {                                    // 2bpp 交错：8 行 plane0 + 8 行 plane1
  const p0 = Buffer.alloc(8), p1 = Buffer.alloc(8);
  for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
    const v = +art[y][x], bit = 7 - x;
    if (v & 1) p0[y] |= 1 << bit;
    if (v & 2) p1[y] |= 1 << bit;
  }
  return Buffer.concat([p0, p1]);
}
const pg = i => ROM.subarray(CHR0 + i * 1024, CHR0 + (i + 1) * 1024);   // 原页 i
function buildPage(dstPage, srcPage, arts) {              // arts: Map pos→16B
  const b = Buffer.from(pg(srcPage));
  for (const [pos, bytes] of arts) {
    if (Math.abs(bytes.length - 16) !== 0) throw new Error("art 非 16B");
    b.set(bytes, pos * 16);
  }
  return b;
}
const a0 = new Map(), a1 = new Map();
for (const k of Object.keys(D0)) { const t = parseInt(k, 16); (t < 0x40 ? a0 : a1).set(t & 0x3f, encode(D0[k].art)); }
const R1POS = new Map([[130, new Map()], [131, new Map()]]);
for (const k of Object.keys(D1)) { const t = parseInt(k, 16);
  const bank = 66 + (t >= 0xc0 ? 1 : 0), page = bank + 64;
  R1POS.get(page).set(t & 0x3f, encode(D1[k].art)); }
const pages = [
  buildPage(128, 64, a0), buildPage(129, 65, a1),
  buildPage(130, 66, R1POS.get(130)), buildPage(131, 67, R1POS.get(131))];
const pad = Buffer.alloc(124 * 1024, 0);                   // page132..255
const build = (hdr, prgPatched, withArt) => {
  const b = Buffer.from(ROM);                              // 头+PRG+CHR 基底
  b[5] = hdr;
  if (prgPatched) for (const s of STATIONS) b[s.off] = s.neu;
  const app = withArt ? Buffer.concat([...pages, pad])
    : Buffer.concat([pg(64), pg(65), pg(66), pg(67), pad]);  // 控制件：纯 copy＋零
  return Buffer.concat([b, app]);
};
const DER = build(0x20, true, true);                       // 皮肤件
const CTRL = build(0x20, false, false);                    // 控制件（未打补丁＝只头+追加）
// —— 门 ——
const diffs = []; for (let i = 0; i < 0x40010; i++) if (DER[i] !== ROM[i]) diffs.push(i);
const want = [5, ...STATIONS.map(s => s.off)].sort((a, b) => a - b);
if (JSON.stringify(diffs) !== JSON.stringify(want))
  throw new Error(`A3 diff 越界：${diffs.map(x => "0x" + x.toString(16))} ≠ ${want.map(x => "0x" + x.toString(16))}`);
if (sha(DER.subarray(CHR0, CHRB)) !== sha(ROM.subarray(CHR0, CHRB))) throw new Error("A4 前 128KB CHR 被牵连");
for (const i of [128, 129, 130, 131]) {                    // 追加页逐页：与源页差异 == 16B×枚数
  const src = pg(i - 64);
  const d = DER.subarray(0x40010 + (i - 128) * 1024, 0x40010 + (i - 127) * 1024);
  let nb = 0; for (let j = 0; j < 1024; j++) if (d[j] !== src[j]) nb++;
  const exp = i === 128 ? a0 : i === 129 ? a1 : i === 130 ? R1POS.get(130) : R1POS.get(131);
  if (nb > exp.size * 16) throw new Error(`A5 page${i} 差异字节 ${nb} > 16×${exp.size}（越出涂面格）`);   // ≤：部分 art 字节恰＝原字节，逐位真凭据在下面回读
  for (const [pos, bytes] of exp)                          // 回读＝字典逐字节
    for (let j = 0; j < 16; j++)
      if (d[pos * 16 + j] !== bytes[j]) throw new Error(`A5 page${i}@${pos} 回读不符`);
}
if (DER.subarray(0x40010 + 4 * 1024).some(v => v !== 0)) throw new Error("A6 填充区非零");
{ const cd = []; for (let i = 0; i < 0x40010; i++) if (CTRL[i] !== ROM[i]) cd.push(i);
  if (JSON.stringify(cd) !== JSON.stringify([5])) throw new Error("A7 控制件动了 " + cd); }
if (DER.length !== 16 + 131072 + 262144 || DER[5] !== 0x20) throw new Error("长度/头不符");
fs.mkdirSync(OUT, { recursive: true });
fs.writeFileSync(path.join(OUT, "dd2_link_ext.nes"), DER);
fs.writeFileSync(path.join(OUT, "dd2_link_ext_ctrl.nes"), CTRL);
fs.writeFileSync(path.join(OUT, "pz4_ext_patch.json"), JSON.stringify({
  meta: { batch: "P-Z4", inputMd5: ORIG_MD5, inputLen: ROM.length,
    origChr128Sha: sha(ROM.subarray(CHR0, CHRB)),
    derivedSha: sha(DER), ctrlSha: sha(CTRL), derivedLen: DER.length,
    note: "cmd0 arg $80→页(128,129)；cmd1 $82→页(130,131)（mmc3.exec raw arg、%256）；原程序写不出 ≥$84 ⇒ 132+ 永不可见" },
  header: { off: 5, old: 0x10, neu: 0x20 },
  prgStations: STATIONS.map(s => ({ ...s, rec16: rec(s.off) })),
  untouched: UNTouched,
  pages: { 128: { src: 64, artTiles: [...a0.keys()].sort((a, b) => a - b).map(p => "$" + p.toString(16)), n: a0.size },
    129: { src: 65, artTiles: [...a1.keys()].sort((a, b) => a - b).map(p => "$" + (p + 0x40).toString(16)), n: a1.size },
    130: { src: 66, artTiles: [...R1POS.get(130).keys()].sort((a, b) => a - b).map(p => "$" + (p + 0x80).toString(16)), n: R1POS.get(130).size },
    131: { src: 67, artTiles: [...R1POS.get(131).keys()].sort((a, b) => a - b).map(p => "$" + (p + 0xc0).toString(16)), n: R1POS.get(131).size },
    pad: "132..255 全零（无站点指向）" },
  budget: { R0: `${a0.size + a1.size}/128 枚位（六相并集），常驻半页 128+129 合并视图`, R1: `9/${128} 枚位（CLEAR）`, padKb: 124 },
  shaPerAppendedPage: pages.map((p, i) => ({ page: 128 + i, sha: sha(p) }))
}, null, 1));
console.log(`装配 OK：皮肤件 ${sha(DER).slice(0, 16)}…（${DER.length}B）控制件 ${sha(CTRL).slice(0, 16)}…（${CTRL.length}B）`);
console.log(`A3 diff=${want.length} 字节 ${want.map(x => "0x" + x.toString(16)).join(" ")}`);
console.log(`A4 前128KB CHR sha=${sha(ROM.subarray(CHR0, CHRB)).slice(0, 16)}…`);
console.log(`涂面：R0 ${a0.size + a1.size} 枚 / CLEAR ${R1POS.get(130).size + R1POS.get(131).size} 枚；填充 124KB`);
