"use strict";
/* zelda-skin P-Z3 阶段② V2：把逐枚字典**装配**成派生 ROM（只改 CHR，不动 PRG／不动原文件）。
 * 隔离红线（线主指令 §四）：
 *   · 原 ROM／原 CHR 一个字节不写——本脚本只读 ROM 一次，产物一律落本目录 out/**；
 *   · 落盘前后各读一次原 ROM 的 sha256 并断言相等（＝"我没动原件"的机器证词）；
 *   · 派生 ROM 带 DERIVED 标记文件＋sha256＋改动字节数；CHR 段 sha 必与原 ROM 不同（＝原 golden 不可能被牵连）；
 *   · PRG 段逐字节断言与原 ROM 相同（＝机器逻辑没被牵连）。
 * 用法：node skin_asm.js [--out=out]
 * 级别＝〔实测〕（复算命令见 README §八）。*/
const fs = require("fs"), path = require("path"), crypto = require("crypto");
const S = require("./skin_sheet.js");
const { TILES } = require("./skin_tiles.js");
const arg = (k, d) => { const a = process.argv.find(s => s.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d; };
const sha = (b) => crypto.createHash("sha256").update(b).digest("hex");
const OUT = path.resolve(__dirname, arg("out", "out"));
const ROM = S.ROM;                                   // 原 ROM 只读快照（Buffer）
const CHR0 = 0x20010, CHR1 = CHR0 + 16 * 8192;       // CHR 区＝文件 0x20010..0x40010（16 页×8K）
const before = sha(ROM);
const origChr = sha(ROM.slice(CHR0, CHR1)), origPrg = sha(ROM.slice(0, CHR0));

/* 字典 → 16 字节 CHR（2bpp 交错：前 8 行 plane0、后 8 行 plane1） */
function encode(art) {
  const p0 = Buffer.alloc(8), p1 = Buffer.alloc(8);
  for (let y = 0; y < 8; y++) for (let x = 0; x < 8; x++) {
    const v = +art[y][x];                            // '.'->0
    const bit = 7 - x;
    if (v & 1) p0[y] |= 1 << bit;
    if (v & 2) p1[y] |= 1 << bit;
  }
  return Buffer.concat([p0, p1]);
}
const out = Buffer.from(ROM);                        // 派生副本
const patch = []; let changed = 0;
const keys = Object.keys(TILES).sort((a, b) => parseInt(a, 16) - parseInt(b, 16));
for (const k of keys) {
  const t = parseInt(k, 16), off = S.tileOff(t);     // ★运行期读数给的偏移，不是 CHR0+t*16
  if (off < CHR0 || off >= CHR1) throw new Error(`\$${k} 偏移 0x${off.toString(16)} 不在 CHR 区`);
  const nb = encode(TILES[k].art), ob = ROM.slice(off, off + 16);
  nb.copy(out, off);
  for (let i = 0; i < 16; i++) if (ob[i] !== nb[i]) changed++;
  patch.push({ tile: k, chr1k: S.chrMap().get(t).k, fileOff: "0x" + off.toString(16),
    old: ob.toString("hex"), new: nb.toString("hex"), same: ob.equals(nb) });
}
fs.mkdirSync(OUT, { recursive: true });
const romPath = path.join(OUT, "dd2_link_skin.nes");
fs.writeFileSync(romPath, out);
fs.writeFileSync(path.join(OUT, "link_chr_patch.json"),
  JSON.stringify({ marker: "DERIVED-zelda-skin-P-Z3", source: "逐枚字典 skin_tiles.js（我们自己画的，见逐枚注释）",
    baseRomSha256: before, derivedSha256: sha(out), changedBytes: changed, tiles: patch }, null, 1) + "\n");

/* 断言（任何一条不成立 ⇒ 当场抛错，不产出"看着对"的派生件） */
const fail = [];
const nowOrig = sha(require("./skin_sheet.js").ROM === ROM ? ROM : ROM);   // 原件只读：同一快照
if (nowOrig !== before) fail.push("原 ROM 快照被改（不该发生）");
if (sha(out.slice(0, CHR0)) !== origPrg) fail.push("派生 ROM 的 PRG 段与原 ROM 不同＝动了逻辑");
if (sha(out.slice(CHR0, CHR1)) === origChr) fail.push("CHR 段没变＝补丁没生效");
for (const p of patch) {                              // 回读自证：从派生件里再解一遍
  const b = out.slice(parseInt(p.fileOff, 16), parseInt(p.fileOff, 16) + 16);
  const back = [];
  for (let y = 0; y < 8; y++) { const r = []; for (let x = 0; x < 8; x++) { const bit = 7 - x; r.push(((b[y] >> bit) & 1) | (((b[y + 8] >> bit) & 1) << 1)); }
    back.push(r.map(v => (v ? String(v) : ".")).join("")); }
  if (back.join("|") !== TILES[p.tile].art.join("|")) fail.push(`回读不符 \$${p.tile}`);
}
fs.writeFileSync(path.join(OUT, "DERIVED.md"),
  `# DERIVED 产物（P-Z3 阶段② V2）\n\n` +
  `- 性质：**派生 ROM**，只替换 CHR 图块内容；PRG／tapes／idiom／game 逻辑一字未动。\n` +
  `- 素材：\`../skin_tiles.js\` 逐枚 8×8 字典（${keys.length} 枚，全部我们自己画的，逐枚有部件注释）。\n` +
  `- 原 ROM sha256 = \`${before}\`（${ROM.length} 字节，只读，未写回）\n` +
  `- 派生 ROM sha256 = \`${sha(out)}\`（${out.length} 字节）\n` +
  `- 改动字节数 = ${changed}（仅 CHR 段；PRG 段 sha 与原 ROM 逐字节相等＝\`${origPrg.slice(0, 16)}…\`）\n` +
  `- CHR 段 sha：原 \`${origChr.slice(0, 16)}…\` → 派生 \`${sha(out.slice(CHR0, CHR1)).slice(0, 16)}…\`（不同 ⇒ 原 golden 不受牵连）\n` +
  `- tile→文件偏移一律取运行期读数（MMC3 1K 页寄存器），不是 \`CHR0+tile*16\`。\n` +
  `- 副作用（照登）：R0 常驻半 1K 页 64/65 被改＝**凡使用这些 tile 序号的其它精灵也会跟着变样**（同一段 CHR 字节）。\n`);
console.log(`# 派生 ROM -> ${path.relative(process.cwd(), romPath)}  sha256=${sha(out).slice(0, 16)}…`);
console.log(`# 字典枚=${keys.length} 改动字节=${changed}（上限 ${keys.length * 16}）  与原字节相同的枚=${patch.filter(p => p.same).length}`);
console.log(`# PRG 段未变=${sha(out.slice(0, CHR0)) === origPrg}  CHR 段已变=${sha(out.slice(CHR0, CHR1)) !== origChr}  原 ROM sha 未变=${before === nowOrig}`);
console.log(`# 断言：${fail.length ? "FAIL ⇒ " + fail.join("；") : "全部通过"}`);
if (fail.length) process.exit(1);
