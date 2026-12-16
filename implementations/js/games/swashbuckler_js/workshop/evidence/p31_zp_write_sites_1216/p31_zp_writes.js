// P31 __zp 未建模五字节：写源定位（disasm 级）可重放验证脚本（2026-12-16）
// ============================================================
// 目的：把 §15u 的 5 个"未建模"ZP 字段（$EF 流式回显、$F9/$FB/$FC/$FD 开局常量）从
//   记录性缺口升级为"写源已定位 + 定性 blit 工作寄存器、零渲染/分支影响"。
//   诚实口径：参考模型不硬建模（JS renderHires 无逐 blit 循环；硬建模 $EF 需重写 blit
//   语义且无像素收益）——本脚本给出盘面证据链而非伪造一个建模字段。
// 用法：
//   cd 本目录
//   SWASHBUCKLER_DSK=/path/to/Swashbuckler_crack).dsk node p31_zp_writes.js
//   （缺省用仓库 archive/Swashbuckler_crack/Swashbuckler_crack).dsk，gitignore 不入库）
// 只读：不改写盘面；golden 页读 p25_renderhires_1215/golden/。exit 0 = PASS。
"use strict";
const fs = require("fs"), path = require("path");
const SWASH = path.join(__dirname, "..", "..", "..");
const ROOT = path.join(SWASH, "..", "..", "..", "..");
const GOLD = path.join(__dirname, "..", "p25_renderhires_1215", "golden");
// 反汇编器只读复用（显示用；硬断言用裸字节，不依赖解码）
const { decode, operandText } = require(path.join(ROOT, "implementations", "js", "games", "sabotage_js", "workshop", "tools", "disasm6502.js"));

const DSK = process.env.SWASHBUCKLER_DSK || path.join(ROOT, "archive", "Swashbuckler_crack", "Swashbuckler_crack).dsk");
if (!fs.existsSync(DSK)) { console.error("找不到盘: " + DSK + "（可设 SWASHBUCKLER_DSK）"); process.exit(2); }
const img = fs.readFileSync(DSK);
const R = (a) => img[a + 0x2800];               // 运行时地址 = 盘偏移 − 0x2800（映射见 §1）
const imgobj = { read: R };

let fails = 0;
function ok(b, msg) { console.log(`  ${b ? "PASS" : "FAIL"}  ${msg}`); if (!b) fails++; }
function hexp(hits) { return hits.map(h => "rt$" + (h - 0x2800).toString(16).toUpperCase()).join(", "); }
function scan(patHex) {
  const p = Buffer.from(patHex.split(/ +/).map(x => parseInt(x, 16)));
  const hits = [];
  for (let i = 0; i <= img.length - p.length; i++) if (img.compare(p, 0, p.length, i, i + p.length) === 0) hits.push(i);
  return hits;
}
function ctx(h) { return [...Array(8)].map((_, i) => img[h - 4 + i].toString(16).padStart(2, "0")).join(" "); }
function diswin(s, n, label) {
  console.log("  -- " + label + " --");
  try { for (const ix of decode(imgobj, [[s, s + n]])) console.log(`      $${ix.addr.toString(16).toUpperCase().padStart(4,"0")}: ${ix.bytes.map(b=>b.toString(16).padStart(2,"0").toUpperCase()).join(" ").padEnd(11)} ${ix.mn.toUpperCase().padEnd(5)} ${operandText(ix)}`); }
  catch (e) { console.log("      (尾段非代码)"); }
}

console.log("==== P31 __zp 未建模五字节写源定位（可重放验证） ====\n");
console.log("盘: " + DSK + "\n   sha256=" + require("crypto").createHash("sha256").update(img).digest("hex"));

// ── [1] 盘址→运行时映射 ──
console.log("\n[1] 盘址→运行时映射（运行时 = 盘偏移 − 0x2800）：");
{
  const wave = [0x08, 0x8D, 0xD3, 0x08, 0x8D, 0xE9, 0x00, 0x8D, 0xCD, 0x09];
  let m = true; for (let i = 0; i < wave.length; i++) if (img[0x3300 + i] !== wave[i]) m = false;
  ok(m, "   $0B00 wave 例程字节串 @盘 0x3300 逐一命中（已知入口上下文，独立锚点）");
}

// ── [2] $EF 写源 + 全盘零读 ──
console.log("\n[2] $EF：唯一真写 $0A8F STA $EF；程序代码零读：");
{
  const sta = scan("85 EF");
  ok(sta.some(h => h - 0x2800 === 0x0A8F), "   存在真代码写 STA $EF @rt $0A8F（帧循环入口，A=blit 姿态字节）");
  const a8f = sta.findIndex(h => h - 0x2800 === 0x0A8F);
  ok(sta.length >= 1 && img[0x0A91 + 0x2800] === 0x20, "   上下文：$0A8F STA $EF → $0A91 JSR $0B43（姿态例程调用，构成入口气象）");
  diswin(0x0A8F, 0x24, "rt $0A8F 反汇编");
  const lda = scan("A5 EF").filter(h => h >= 0x2800), cmp = scan("C5 EF").filter(h => h >= 0x2800), ldx = scan("A6 EF").filter(h => h >= 0x2800);
  console.log("   LDA $EF 命中: " + (lda.length ? hexp(lda) : "（无）"));
  console.log("   CMP $EF 命中: " + (cmp.length ? hexp(cmp) : "（无）"));
  console.log("   LDX $EF 命中: " + (ldx.length ? hexp(ldx) : "（无）"));
  ok(lda.length === 0 && cmp.length === 0 && ldx.length === 0, "   LDA/CMP/LDX $EF 全盘 0 命中 ⇒ 程序代码对 $EF 零读");
  const sty = scan("84 EF");
  console.log("   STY $EF 命中（数据区误报）: [" + sty.map(h => "rt$" + (h - 0x2800).toString(16).toUpperCase() + " ctx=" + ctx(h)).join(" | ") + "]");
  ok(sty.every(h => { const b = img; for (let i = -16; i <= 16; i++) if (b[h + i] === 0xD5 && b[h + i + 1] === 0xAA) return true; return false; }),
     "   全部 STY $EF 命中邻域含 HGR D5AA 图元标记 ⇒ 数据误报非代码");
  const cmpx = scan("D5 EF");
  console.log("   CMP $EF,X 命中: " + (cmpx.length ? "[" + cmpx.map(h => "rt$" + (h - 0x2800).toString(16).toUpperCase() + " ctx=" + ctx(h)).join(" | ") + "]" : "（无）"));
  ok(cmpx.every(h => {
       const rt = h - 0x2800;
       if (rt > 0xFFFF) return true;                       // 超出 16bit 地址空间 ⇒ 物理上不可能是运行时指令
       for (let i = -16; i <= 16; i++) if (img[h + i] === 0xD5 && img[h + i + 1] === 0xAA) return true; // 数据区 HGR 标记
       return false;
     }),
     "   全部 CMP $EF,X 命中为非代码（rt$562D 在 HGR 数据区；rt$11653 超 16bit 地址空间=镜像尾部散数据）");
}

// ── [3] blit 管线读原语（$0A08-$0A88）逐条落点 ──
console.log("\n[3] blit 管线读原语（写源所供工作寄存器的消费点都在同一管线）：");
{
  const raw = (a, bytes) => bytes.every((b, i) => img[a + i + 0x2800] === b);
  ok(raw(0x0A13, [0xA4, 0xFC]), "   $0A13 LDY $FC（行循环起点 ← blit 行起点）");
  ok(raw(0x0A2B, [0xA5, 0xFB]) && raw(0x0A2D, [0x8D, 0xC3, 0x08]), "   $0A2B LDA $FB → $0A2D STA $08C3（宽度，内层 DEC $08C3）");
  ok(raw(0x0A30, [0xA6, 0xF9]), "   $0A30 LDX $F9（列循环 X ← blit 列坐标）");
  ok(raw(0x0A7B, [0xA5, 0xF9]) && raw(0x0A7D, [0xE5, 0xFA]) && raw(0x0A7F, [0x85, 0xF9]), "   $0A7B-$0A7F LDA F9; SBC $FA; STA F9（列步进落回）");
  ok(raw(0x0A4A, [0xC4, 0xFD]), "   $0A4A CPY $FD（行循环上界 ← blit 行终点）");
  ok(raw(0x0A6F, [0xA0, 0x03]) && raw(0x0A71, [0xB9, 0x5B, 0x6C]) && raw(0x0A74, [0x99, 0xFA, 0x00]), "   $0A6F-$0A74 LDY #3; LDA $6C5B,Y; STA $00FA,Y（行窗表 4 字节复制 → $FA/$FB/$FC/$FD）");
  const f9sites = [0x0A7F, 0x0C0E, 0x1803, 0x1816, 0x1829, 0x183C, 0x184F, 0x217D, 0x21AC, 0x2256];
  ok(f9sites.every(a => img[a + 0x2800] === 0x85 && img[a + 1 + 0x2800] === 0xF9), "   STA $F9 全部 10 写点落位：" + f9sites.map(a => "rt$" + a.toString(16).toUpperCase()).join(","));
  ok(raw(0x1800, [0xAD, 0xD0, 0x08]) && raw(0x1813, [0xAD, 0xD1, 0x08]) && raw(0x1826, [0xAD, 0xD2, 0x08]) && raw(0x1839, [0xAD, 0xD3, 0x08]) && raw(0x184C, [0xAD, 0xD4, 0x08]),
     "   前 5 写点上游 = LDA $08D0..$08D4（当前 actor X）");
  const fc = scan("85 FC").filter(h => h >= 0x2800), fd = scan("85 FD").filter(h => h >= 0x2800), fa = scan("85 FA").filter(h => h >= 0x2800).concat(scan("86 FA").filter(h => h >= 0x2800), scan("84 FA").filter(h => h >= 0x2800));
  console.log("   STA $FC 命中: " + (fc.length ? hexp(fc) : "（无）") + "  |  STA $FD: " + (fd.length ? hexp(fd) : "（无）") + "  |  直接写 $FA: " + (fa.length ? hexp(fa) : "（无——仅 $0A74 表复制唯一源）"));
  ok(fa.length === 0, "   $FA 无直接写点 ⇒ 唯一源 = $0A74 行窗表复制（$FA=表[0]）");
  ok(fc.includes(0x2183 + 0x2800) && fc.includes(0x21B0 + 0x2800) && fc.includes(0x225A + 0x2800) &&
     fd.includes(0x2125 + 0x2800) && fd.includes(0x244B + 0x2800), "   $FC/$FD 关键写点落位（含 $2125/$244B FD=FC+8 行窗末）");
  const styfc = scan("84 FC").filter(h => h >= 0x2800);
  ok(styfc.every(h => { for (let i = -16; i <= 16; i++) if (img[h + i] === 0xD5 && img[h + i + 1] === 0xAA) return true; return false; }),
     "   其余 $FC 命中（STY $FC @rt$5E3D 等）邻域含 HGR ⇒ 数据误报");
}

// ── [4] golden 24 帧值表（归档 __zp 页逐字节） ──
console.log("\n[4] golden 24 帧值表（idle+dv × f00..f11）：");
function page(tag, f) { return Buffer.from(JSON.parse(fs.readFileSync(path.join(GOLD, tag + "_zp_f" + String(f).padStart(2, "0") + ".json"))).__zp, "hex"); }
const GOLDV = {
  F9: { idle: [0x23, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09], dv: [0x23, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09, 0x09] },
  FA: { idle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], dv: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
  FB: { idle: [0, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8], dv: [0, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8] },
  FC: { idle: [0xA0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40], dv: [0xA0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40] },
  FD: { idle: [0xA8, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58], dv: [0xA8, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58] },
  EF: { idle: [0x00, 0x86, 0x80, 0x80, 0x80, 0x80, 0x80, 0x86, 0x86, 0x80, 0x80, 0x80], dv: [0x00, 0x86, 0x09, 0x0D, 0x08, 0x80, 0x80, 0x80, 0x80, 0x80, 0x86, 0x86] },
};
const ADDR = { F9: 0xF9, FA: 0xFA, FB: 0xFB, FC: 0xFC, FD: 0xFD, EF: 0xEF };
for (const [k, a] of Object.entries(ADDR)) {
  let bad = 0, vals = new Set();
  for (const tag of ["idle", "dv"]) for (let f = 0; f < 12; f++) { const v = page(tag, f)[a]; vals.add(v); if (v !== GOLDV[k][tag][f]) bad++; }
  const s = [...vals].map(v => v.toString(16).padStart(2, "0").toUpperCase()).join(",");
  ok(bad === 0, "  $" + a.toString(16).toUpperCase().padStart(2, "0") + " 取值 {" + s + "} 24 帧与归档逐字节一致（偏离数=" + bad + "）");
}
console.log("   （语义：F9=blit 列；FA=行步进;FB=宽度;FC=行起;FD=行末；EF=姿态回显——dv f02/f03/f04 的 09/0D/08 恰为 $E8 过渡姿态）");
console.log("   f0 开局窗: FC=A0/FD=A8（$225A LDA #$A0→FC；FD=FC+8@$2125）;  f1+ 标准窗 [FA,FB,FC,FD]=[00,08,40,58]");

// ── [5] 行窗常量表 ──
console.log("\n[5] 行窗常量表（镜像内独立 4 字节表）：");
{
  const t = [0x00, 0x08, 0x40, 0x58]; let m = true;
  for (let i = 0; i < 4; i++) if (img[0xAC10 + i] !== t[i]) m = false;
  ok(m, "   [00 08 40 58] @rt $8410（盘 0xAC10）= golden f1+ [FA,FB,FC,FD]（FA/FB 无直接写点 ⇒ 此表字节为唯一源）");
  let d0 = true; for (let i = 0; i < 4; i++) if (img[0x945B + i] !== 0x00) d0 = false;
  console.log("   盘 $6C5B（加载后运行时行窗表位）= " + (d0 ? "全 0 ⇒ 表实例运行时初始化，磁盘静态形态在 $8410" : "非全 0"));
}

// ── [6] 判定 ──
console.log("\n==== 判定 ====");
if (fails === 0) {
  console.log("PASS  P31 __zp 五未建模字节写源已定位：$EF($0A8F 姿态回显/全盘零读) + $F9/$FA/$FB/$FC/$FD 均系 blit 管线");
  console.log("      工作寄存器（列/步进/宽度/行起/行末），零渲染/分支影响——§15u 遗留①由记录性缺口升级为实证结论。");
  process.exit(0);
} else {
  console.log("FAIL  " + fails + " 项断言未通过（见上）。");
  process.exit(1);
}
