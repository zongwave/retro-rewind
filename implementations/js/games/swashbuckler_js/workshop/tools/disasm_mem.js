"use strict";
/* P8: 内存镜像（apple2js dump，0x0000-0xBFFF 线性）反汇编。
 * 复用 sabotage workshop 的 6502 表。用法：
 *   node disasm_mem.js <mem.bin> <起始hex> [长度hex]   例：node disasm_mem.js cap_mem.bin 0a91 60 */
const fs = require("fs");
const path = require("path");
const { MN, MD, LEN } = require("../../../sabotage_js/workshop/tools/disasm6502.js");
const file = process.argv[2];
const base = parseInt(process.argv[3], 16);
const len = parseInt(process.argv[4] || "40", 16);
const m = fs.readFileSync(file);
const hx = n => "$" + n.toString(16).toUpperCase().padStart(4, "0");
let a = base;
const out = [];
while (a < base + len) {
  const op = m[a];
  const mn = MN[op] || "??";
  const mode = MD[op] ?? 0;
  const n = LEN[mode] || 1;
  const bytes = [];
  for (let i = 0; i < n && a + i < m.length; i++) bytes.push(m[a + i]);
  let arg = bytes.slice(1).map(b => "$" + b.toString(16).padStart(2, "0").toUpperCase()).join(" ");
  if (n === 3) arg = "$" + (bytes[2] * 256 + bytes[1]).toString(16).toUpperCase().padStart(4, "0");
  if (n === 2) arg = "$" + bytes[1].toString(16).padStart(2, "0").toUpperCase();
  out.push(hx(a) + "  " + bytes.map(b => b.toString(16).padStart(2, "0")).join(" ") + "  " + mn + " " + arg);
  a += n;
}
console.log(out.join("\n"));
