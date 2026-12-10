#!/usr/bin/env node
"use strict";
/* Generate the ROM-free Rust semantic backend for Sabotage.
 *
 * Inputs (all committed, no ROM needed):
 *   sabotage_js/workshop/gen/sabotage.prg.gen.js   per-instruction JS compiler output
 *   sabotage_js/workshop/gen/sabotage.data.gen.js  sparse post-boot RAM + entry state
 *   sabotage_js/workshop/gen/sabotage.code.ranges.json
 *   sabotage_js/workshop/tools/disasm6502.js       opcode -> mnemonic/mode tables
 *
 * Outputs:
 *   implementations/rust/crates/games/sabotage-semantic/src/generated.rs  one arm per instruction
 *   implementations/rust/crates/games/sabotage-semantic/src/data.rs       RAM triples + entry constants
 *
 * The emitted Rust mirrors the JS compiler's bus choreography instruction for
 * instruction: opcode/operand bytes are literals, every fetch/read/write is
 * explicit, and each arm ends with edge() just like the JS function does.
 */
const fs = require("fs");
const path = require("path");
const { MN, MD, LEN } = require(path.join(__dirname, "../../js/games/sabotage_js/workshop/tools/disasm6502.js"));

const ROOT = path.join(__dirname, "..");
const JS_GEN = path.join(ROOT, "../js/games/sabotage_js/workshop/gen");
const OUT = process.env.SABOTAGE_RUST_OUT_DIR
  ? path.resolve(process.env.SABOTAGE_RUST_OUT_DIR)
  : path.join(ROOT, "crates/games/sabotage-semantic/src");

const H = (n) => "0x" + (n & 0xffff).toString(16).toUpperCase().padStart(n > 0xff ? 4 : 2, "0");
const HX = (n, w) => "$" + (n & 0xffff).toString(16).toUpperCase().padStart(w, "0");

// ---- parse the committed JS compiler output ------------------------------
const txt = fs.readFileSync(path.join(JS_GEN, "sabotage.prg.gen.js"), "utf8");
const re = /^\/\/ \$([0-9A-F]{4}) ((?:[0-9A-F]{2} )+)\s+(\S+)\s+(\S+)(.*)$/gm;
const insns = [];
const byteAt = new Map();
let m;
while ((m = re.exec(txt))) {
  const addr = parseInt(m[1], 16);
  const bytes = m[2].trim().split(/\s+/).map((x) => parseInt(x, 16));
  const op = bytes[0];
  const mn = MN[op];
  const mode = MD[op];
  if (!mn || !mode) throw new Error("unknown opcode $" + op.toString(16) + " at $" + addr.toString(16));
  if (bytes.length !== LEN[mode]) throw new Error("length mismatch at $" + addr.toString(16));
  for (let i = 0; i < bytes.length; i++) byteAt.set(addr + i, bytes[i]);
  insns.push({ addr, bytes, mn, mode });
}
if (insns.length !== 3163) throw new Errorerse("expected 3163 instructions, got " + insns.length);
function nbAt(addr) { return byteAt.has(addr) ? byteAt.get(addr) : 0; }

// ---- 6502 -> Rust emitter (mirrors sabotage_js/workshop/tools/emit6502.js)
function eaCode(mode, b, store) {
  const z = b[1] || 0;
  switch (mode) {
    case "z":
      return { s: `let ea = fetch_const(c, bus, ${H(z)}) as u16;`, ea: "ea" };
    case "X":
      return { s: `let eb = fetch_const(c, bus, ${H(z)}); let _ = c.read(bus, eb as u16); let ea = eb.wrapping_add(c.x) as u16;`, ea: "ea" };
    case "Y":
      return { s: `let eb = fetch_const(c, bus, ${H(z)}); let _ = c.read(bus, eb as u16); let ea = eb.wrapping_add(c.y) as u16;`, ea: "ea" };
    case "a":
      return { s: `let elo = fetch_const(c, bus, ${H(z)}); let ehi = fetch_const(c, bus, ${H(b[2] || 0)}); let ea = ((ehi as u16) << 8) | (elo as u16);`, ea: "ea" };
    case "A":
    case "B": {
      const R = mode === "A" ? "c.x" : "c.y";
      const dummy = store
        ? `let _ = c.read(bus, (eb & 0xFF00) | (ea & 0x00FF));`
        : `if (ea & 0xFF00) != (eb & 0xFF00) { let _ = c.read(bus, (eb & 0xFF00) | (ea & 0x00FF)); }`;
      return { s: `let elo = fetch_const(c, bus, ${H(z)}); let ehi = fetch_const(c, bus, ${H(b[2] || 0)}); let eb = ((ehi as u16) << 8) | (elo as u16); let ea = eb.wrapping_add(${R} as u16); ${dummy}`, ea: "ea" };
    }
    case "I":
      return { s: `let ez = fetch_const(c, bus, ${H(z)}); let _ = c.read(bus, ez as u16); let ep = ez.wrapping_add(c.x); let elo = c.read(bus, ep as u16); let ehi = c.read(bus, ep.wrapping_add(1) as u16); let ea = ((ehi as u16) << 8) | (elo as u16);`, ea: "ea" };
    case "J": {
      const dummy = store
        ? `let _ = c.read(bus, (eb & 0xFF00) | (ea & 0x00FF));`
        : `if (ea & 0xFF00) != (eb & 0xFF00) { let _ = c.read(bus, (eb & 0xFF00) | (ea & 0x00FF)); }`;
      return { s: `let ez = fetch_const(c, bus, ${H(z)}); let elo = c.read(bus, ez as u16); let ehi = c.read(bus, ez.wrapping_add(1) as u16); let eb = ((ehi as u16) << 8) | (elo as u16); let ea = eb.wrapping_add(c.y as u16); ${dummy}`, ea: "ea" };
    }
    case "i":
    case "m":
    case "r":
    case "c":
      return { s: "let ea = 0u16;", ea: "ea" };
    default:
      throw new Error("eaCode: mode " + mode);
  }
}

function opndCode(mode, b) {
  if (mode === "i") return { s: `let v = fetch_const(c, bus, ${H(b[1] || 0)});`, v: "v" };
  if (mode === "c") return { s: "", v: "c.a" };
  const e = eaCode(mode, b, false);
  return { s: e.s + ` let v = c.read(bus, ${e.ea});`, v: "v" };
}

const LD = { lda: "c.a", ldx: "c.x", ldy: "c.y" };
const ST = { sta: "c.a", stx: "c.x", sty: "c.y", sax: "(c.a & c.x)" };
const ALU = {
  ora: "c.a |= v; nz(c, c.a);",
  and: "c.a &= v; nz(c, c.a);",
  eor: "c.a ^= v; nz(c, c.a);",
  adc: "c.adc(v);",
  sbc: "c.sbc(v);",
  cmp: "c.cmp(c.a, v);",
  cpx: "c.cmp(c.x, v);",
  cpy: "c.cmp(c.y, v);",
  axs: "let t = (c.a & c.x).wrapping_sub(v); c.c = (c.a & c.x) >= v; c.x = t; nz(c, c.x);",
  bit: "c.v = ((v >> 6) & 1) != 0; c.z = (v & c.a) == 0; c.n = (v >> 7) != 0;",
};
const RMW = {
  asl: "v = c.asl(v);",
  lsr: "v = c.lsr(v);",
  rol: "v = c.rol(v);",
  ror: "v = c.ror(v);",
  dec: "v = v.wrapping_sub(1); nz(c, v);",
  inc: "v = v.wrapping_add(1); nz(c, v);",
  slo: "v = c.asl(v); c.a |= v; nz(c, c.a);",
  sre: "v = c.lsr(v); c.a ^= v; nz(c, c.a);",
  rla: "v = c.rol(v); c.a &= v; nz(c, c.a);",
  rra: "v = c.ror(v); c.adc(v);",
  dcp: "v = v.wrapping_sub(1); c.cmp(c.a, v);",
  isb: "v = v.wrapping_add(1); c.adc(v);",
};
const BR = {
  bpl: "!c.n",
  bmi: "c.n",
  bvc: "!c.v",
  bvs: "c.v",
  bcc: "!c.c",
  bcs: "c.c",
  bne: "!c.z",
  beq: "c.z",
};
const IMPL = {
  tay: "c.y = c.a; nz(c, c.y);",
  tax: "c.x = c.a; nz(c, c.x);",
  txa: "c.a = c.x; nz(c, c.a);",
  tya: "c.a = c.y; nz(c, c.a);",
  tsx: "c.x = c.sp; nz(c, c.x);",
  txs: "c.sp = c.x;",
  iny: "c.y = c.y.wrapping_add(1); nz(c, c.y);",
  dey: "c.y = c.y.wrapping_sub(1); nz(c, c.y);",
  inx: "c.x = c.x.wrapping_add(1); nz(c, c.x);",
  dex: "c.x = c.x.wrapping_sub(1); nz(c, c.x);",
  clc: "c.c = false;",
  sec: "c.c = true;",
  cli: "c.i = false;",
  sei: "c.i = true;",
  clv: "c.v = false;",
  cld: "c.d = false;",
  sed: "c.d = true;",
  php: "c.push(bus, c.status() | 0x30);",
  pha: "c.push(bus, c.a);",
  pla: "let _ = c.read(bus, 0x100 | c.sp as u16); c.a = c.pull(bus); nz(c, c.a);",
  plp: "let _ = c.read(bus, 0x100 | c.sp as u16); let s = c.pull(bus); c.set_flags_from_stack(s);",
  rts: "let _ = c.read(bus, 0x100 | c.sp as u16); let lo = c.pull(bus); let hi = c.pull(bus); c.pc = ((hi as u16) << 8) | (lo as u16); let _ = c.read(bus, c.pc); c.pc = c.pc.wrapping_add(1);",
  rti: "let _ = c.read(bus, 0x100 | c.sp as u16); let s = c.pull(bus); c.set_flags_from_stack(s); let lo = c.pull(bus); let hi = c.pull(bus); c.pc = ((hi as u16) << 8) | (lo as u16);",
  kil: "c.crashed = true;",
};

function emitBody(insn) {
  const { addr, bytes: b, mn, mode } = insn;
  const nb = nbAt(addr + LEN[mode]);
  const D = `let _ = read_const(bus, c.pc, ${H(nb)});`;
  const body = () => {
    if (LD[mn] !== undefined) {
      const { s, v } = opndCode(mode, b);
      return `${s} ${LD[mn]} = ${v}; nz(c, ${v});`;
    }
    if (mn === "lax") {
      const { s, v } = opndCode(mode, b);
      return `${s} c.a = ${v}; c.x = ${v}; nz(c, ${v});`;
    }
    if (ST[mn] !== undefined) {
      const e = eaCode(mode, b, true);
      return `${e.s} c.write(bus, ${e.ea}, ${ST[mn]});`;
    }
    if (ALU[mn] !== undefined) {
      const { s, v } = opndCode(mode, b);
      const alu = ALU[mn].replace(/\bv\b/g, v);
      return `${s} ${alu}`;
    }
    if (RMW[mn] !== undefined) {
      if (mode === "c") return `${D} let mut v = c.a; ${RMW[mn]} c.a = v;`;
      const e = eaCode(mode, b, true);
      return `${e.s} let v0 = c.read(bus, ${e.ea}); c.write(bus, ${e.ea}, v0); let mut v = v0; ${RMW[mn]} c.write(bus, ${e.ea}, v);`;
    }
    if (BR[mn] !== undefined) {
      const off = b[1] || 0;
      const so = off < 0x80 ? off : off - 256;
      return `let _bo = fetch_const(c, bus, ${H(off)}); if ${BR[mn]} { let _ = read_const(bus, c.pc, ${H(nb)}); let t = c.pc.wrapping_add(${H(so & 0xffff)}); if (t & 0xFF00) != (c.pc & 0xFF00) { let _ = c.read(bus, (c.pc & 0xFF00) | (t & 0x00FF)); } c.pc = t; }`;
    }
    switch (mn) {
      case "anc": return `let iv = fetch_const(c, bus, ${H(b[1] || 0)}); c.a &= iv; nz(c, c.a); c.c = c.n;`;
      case "alr": return `let iv = fetch_const(c, bus, ${H(b[1] || 0)}); c.a = c.lsr(c.a & iv);`;
      case "arr": return `let iv = fetch_const(c, bus, ${H(b[1] || 0)}); let t = c.a & iv; c.a = (t >> 1) | if c.c { 0x80 } else { 0 }; nz(c, c.a); c.c = ((c.a >> 6) & 1) != 0; c.v = (((c.a >> 6) ^ (c.a >> 5)) & 1) != 0;`;
      case "xaa": return `let iv = fetch_const(c, bus, ${H(b[1] || 0)}); c.a = c.a & c.x & iv; nz(c, c.a);`;
      case "nop":
        if (mode === "m") return D;
        if (mode === "i") return `let _ = fetch_const(c, bus, ${H(b[1] || 0)});`;
        { const e = eaCode(mode, b, false); return `${e.s} let _ = c.read(bus, ${e.ea});`; }
      case "jmp":
        if (mode === "a") return `let jlo = fetch_const(c, bus, ${H(b[1] || 0)}); let jhi = fetch_const(c, bus, ${H(b[2] || 0)}); c.pc = ((jhi as u16) << 8) | (jlo as u16);`;
        throw new Error("jmp mode " + mode);
      case "jmpi":
        return `let jlo = fetch_const(c, bus, ${H(b[1] || 0)}); let jhi = fetch_const(c, bus, ${H(b[2] || 0)}); let jp = ((jhi as u16) << 8) | (jlo as u16); let jl = c.read(bus, jp); let jh = c.read(bus, (jp & 0xFF00) | (jp.wrapping_add(1) & 0x00FF)); c.pc = ((jh as u16) << 8) | (jl as u16);`;
      case "jsr":
        return `let slo = fetch_const(c, bus, ${H(b[1] || 0)}); let _ = c.read(bus, 0x100 | c.sp as u16); let sr = c.pc; c.push(bus, (sr >> 8) as u8); c.push(bus, sr as u8); let shi = read_const(bus, c.pc, ${H(b[2] || 0)}); c.pc = ((shi as u16) << 8) | (slo as u16);`;
      case "brk":
        return `let _ = fetch_const(c, bus, ${H(nb)}); c.interrupt_sequence(bus, 0xFFFE, true);`;
      case "las": {
        const e = eaCode(mode, b, true);
        return `${e.s} let v = c.read(bus, ${e.ea}) & c.sp; c.a = v; c.x = v; c.sp = v; nz(c, v);`;
      }
      case "kil": return "c.crashed = true;";
      default:
        if (IMPL[mn] !== undefined) {
          const impl = IMPL[mn];
          if (impl.startsWith("let _ = c.read(bus, 0x100") || mn === "rts" || mn === "rti") {
            return `${D} ${impl}`;
          }
          return `${D} ${impl}`;
        }
        throw new Error("no emitter for " + mn + " mode " + mode + " (op $" + b[0].toString(16) + ")");
    }
  };
  return body();
}

// ---- emit generated.rs ---------------------------------------------------
let out = `// Generated by implementations/rust/tools/emit_semantic_rust.js — DO NOT EDIT BY HAND.
// ${insns.length} instructions from the Sabotage JS compiler output. Opcode and
// operand bytes are Rust literals; the runtime never reads the erased image.
#![allow(clippy::all)]
use crate::cpu_ext::*;
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;

/// Execute the instruction whose address is \`c.pc\`. Returns false when the
/// address has no compiled instruction (runtime-written RAM stubs, data, or a
/// wild entry); the caller then falls back to the interpreter, exactly like
/// the JS reference machine.
#[rustfmt::skip]
pub fn dispatch<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    match c.pc {
`;
for (const insn of insns) {
  const hex = insn.bytes.map((x) => x.toString(16).toUpperCase().padStart(2, "0")).join(" ");
  out += `        // ${HX(insn.addr, 4)} ${hex}  ${insn.mn} ${insn.mode}\n`;
  out += `        ${H(insn.addr)} => {\n`;
  out += `            let _ = fetch_const(c, bus, ${H(insn.bytes[0])});\n`;
  out += `            ${emitBody(insn)}\n`;
  out += `            edge(c);\n`;
  out += `        }\n`;
}
out += `        _ => return false,\n    }\n    true\n}\n`;
fs.writeFileSync(path.join(OUT, "generated.rs"), out);

// ---- emit data.rs --------------------------------------------------------
const data = require(path.join(JS_GEN, "sabotage.data.gen.js"));
const ranges = JSON.parse(fs.readFileSync(path.join(JS_GEN, "sabotage.code.ranges.json"), "utf8"));
const triples = [];
for (const [a, v] of data.ram) triples.push(a & 0xff, a >> 8, v);
let dout = `// Generated by implementations/rust/tools/emit_semantic_rust.js — DO NOT EDIT BY HAND.
// Sparse post-boot RAM (non-code bytes) and CPU state at the cold-start entry.
// Each triple is [addr_lo, addr_hi, value]; the hi-res page is omitted because
// the game clears it during init.

pub const ENTRY: u16 = ${H(data.entry)};
pub const SP: u8 = ${H(data.sp)};
pub const A: u8 = ${H(data.a)};
pub const X: u8 = ${H(data.x)};
pub const Y: u8 = ${H(data.y)};
pub const STATUS: u8 = ${H(data.status)};
pub const CYCLES: u64 = ${data.cycles};

/// CPU address ranges occupied by game code. The semantic backend never loads
/// their bytes; it fills them with $FF (the JS compiler's erase step) and
/// excludes them from RAM hashes.
#[rustfmt::skip]
pub static CODE_RANGES: &[(u16, u16)] = &[
`;
for (const [a, b] of ranges) dout += `    (${H(a)}, ${H(b)}),\n`;
dout += `];

#[rustfmt::skip]
pub static DATA: &[u8] = &[
`;
for (let i = 0; i < triples.length; i += 16) {
  dout += "    " + triples.slice(i, i + 16).map((x) => H(x)).join(", ") + ",\n";
}
dout += `];
`;
fs.writeFileSync(path.join(OUT, "data.rs"), dout);

console.log(`instructions: ${insns.length}  code ranges: ${ranges.length}  data triples: ${triples.length / 3}`);
console.log(`wrote ${path.relative(ROOT, path.join(OUT, "generated.rs"))} and ${path.relative(ROOT, path.join(OUT, "data.rs"))}`);
