"use strict";
/* P8: ML body static disassembly for Swashbuckler main disk.
 * Reuses sabotage workshop disasm6502 tables (build-time tool). Disk is DOS-order .do:
 * file offset = track*4096 + sector*256. */
const fs = require("fs");
const path = require("path");
const { MN, MD, LEN, operandText } = require("../../../sabotage_js/workshop/tools/disasm6502.js");
const DSK = path.join(__dirname, "..", "_unzip_probe", "Swashbuckler (19xx)(-).dsk");
const imgBuf = fs.readFileSync(DSK);
function imgFor(diskOff, base) {
  return { read(addr) { return imgBuf[diskOff + (addr - base)]; } };
}
const hx = (n, w) => "$" + n.toString(16).toUpperCase().padStart(w, "0");
function disasmOne(img, diskOff, addr) {
  const op = img.read(addr);
  const mn = MN[op], md = MD[op], len = LEN[md];
  const bytes = [];
  for (let i = 0; i < len; i++) bytes.push(img.read(addr + i));
  return { addr, bytes, mn, mode: md };
}
function disasmRange(diskOff, base, len) {
  const img = imgFor(diskOff, base);
  const out = [];
  let a = base;
  const end = base + len;
  while (a < end) {
    const insn = disasmOne(img, diskOff, a);
    if (a + insn.bytes.length > end) { insn.mn = "DB"; insn.mode = "?"; insn.bytes = insn.bytes.slice(0, 1); }
    out.push(insn);
    a += insn.bytes.length;
  }
  return out;
}
function fmt(ins) {
  const op = ins.mode === "?" ? ".byte $" + ins.bytes[0].toString(16).toUpperCase() : operandText(ins);
  return hx(ins.addr, 4) + "  " + ins.bytes.map((b) => b.toString(16).toUpperCase().padStart(2, "0")).join(" ").padEnd(8) + "  " + ins.mn + " " + op;
}
function dump(diskOff, base, len, title) {
  console.log("=== " + title + " (disk " + hx(diskOff, 5) + " -> " + hx(base, 4) + ", len " + hx(len, 4) + ") ===");
  for (const ins of disasmRange(diskOff, base, len)) console.log(fmt(ins));
}
const cmd = process.argv[2];
if (cmd === "boot") {
  dump(0x000 + 2, 0x0202, 0xFE, "boot sector T0S0");
} else if (cmd === "dis") {
  dump(parseInt(process.argv[3], 16), parseInt(process.argv[4], 16), parseInt(process.argv[5], 16), "disasm");
} else if (cmd === "scan") {
  const diskBase = parseInt(process.argv[3] || "2000", 16);
  const memBase = parseInt(process.argv[4] || "A000", 16);
  const nsec = parseInt(process.argv[5] || "32", 10);
  const list = disasmRange(diskBase, memBase, nsec * 256);
  const per = Array.from({ length: nsec }, () => ({ ins: 0, refs: 0, b1: 0 }));
  for (const ins of list) {
    const s = (ins.addr - memBase) >> 8;
    if (s < 0 || s >= nsec) continue;
    per[s].ins++;
    if (ins.bytes.length === 1) per[s].b1++;
    if (ins.mode === "a" || ins.mode === "J") {
      const w = (ins.bytes[2] << 8) | (ins.bytes[1] || 0);
      if (w >= memBase && w < memBase + nsec * 256) per[s].refs++;
    }
  }
  per.forEach((v, s) => console.log("sec " + String(s).padStart(2) + " " + hx(memBase + s * 256, 4) + " ins=" + String(v.ins).padStart(3) + " 1byte%=" + Math.round(100 * v.b1 / v.ins) + " inRangeRefs=" + String(v.refs).padStart(2)));
} else {
  console.log("usage: boot | dis <diskOffHex> <baseHex> <lenHex> | scan [diskBaseHex] [memBaseHex] [nsec]");
}
