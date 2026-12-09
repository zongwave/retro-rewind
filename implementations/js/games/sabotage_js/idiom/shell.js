"use strict";
/* Semantic routine shells for Sabotage.
 *
 * A shell is installed at a routine entry in the per-instruction compiled
 * map. It keeps executing compiled instructions while PC stays inside the
 * routine's span, then returns to the machine dispatcher. Calls out of the
 * span are left to the normal dispatcher, so the caller's continuation is
 * resumed at the next machine step. This is deliberately transparent: the
 * shell changes dispatch shape, not instruction semantics or bus cycles.
 */

function spanHas(spans, pc) {
  for (let i = 0; i < spans.length; i++) {
    const s = spans[i];
    if (pc >= s[0] && pc < s[1]) return true;
  }
  return false;
}

function makeShell(entry, spans, gen) {
  const busy = new Int8Array(1);
  if (spans.length === 1) {
    const lo = spans[0][0], hi = spans[0][1];
    return function shell(c) {
      if (busy[0]) return;
      busy[0] = 1;
      try {
        for (let guard = 0; guard < 65536; guard++) {
          if (c.crashed || c.pendingNmi || c.pendingIrq) return;
          if (c.blockStop && c.blockStop()) return;
          const pc = c.pc;
          if (pc < lo || pc >= hi) return;
          if (pc === entry) {
            gen[entry](c);
            continue;
          }
          const fn = c.compiled[pc];
          if (fn) fn(c); else c.step();
        }
      } finally { busy[0] = 0; }
    };
  }
  return function shell_multi(c) {
    if (busy[0]) return;
    busy[0] = 1;
    try {
      for (let guard = 0; guard < 65536; guard++) {
        if (c.crashed || c.pendingNmi || c.pendingIrq) return;
        if (c.blockStop && c.blockStop()) return;
        const pc = c.pc;
        if (!spanHas(spans, pc)) return;
        if (pc === entry) {
          gen[entry](c);
          continue;
        }
        const fn = c.compiled[pc];
        if (fn) fn(c); else c.step();
      }
    } finally { busy[0] = 0; }
  };
}

/* A hand-written semantic routine: `impl(c)` must reproduce the original
 * instruction stream's bus accesses and cycle count exactly (the differential
 * compares both), but is free to use loops/expressions instead of one function
 * per instruction.  The busy guard keeps re-entrant dispatch from nesting. */
function makeImpl(entry, impl) {
  const busy = new Int8Array(1);
  return function implShell(c) {
    if (busy[0]) return;
    busy[0] = 1;
    try { impl(c); } finally { busy[0] = 0; }
  };
}


/* Shared tail for a hand-written routine: reproduce the original RTS bus
 * accesses (dummy fetch, dummy stack read, two pulls, dummy return read). */
function doRts(c, opcode) {
  c.fetchConst(opcode);
  c.readConst(c.pc, 0x0);
  c.read(0x100 | c.sp);
  const lo = c.pull(), hi = c.pull();
  c.pc = ((hi << 8) | lo);
  c.read(c.pc);
  c.pc = (c.pc + 1) & 0xffff;
  c.edge();
}

/* Addressing helpers for hand-written routines.  Each reproduces the exact
 * operand fetches and dummy reads of the compiled instruction form. */
function zpRead(c, addr) {
  const ea = c.fetchConst(addr);
  return c.read(ea);
}
function zpWrite(c, addr, v) {
  const ea = c.fetchConst(addr);
  c.write(ea, v);
}
function absRead(c, base) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  return c.read((ehi << 8) | elo);
}
function absWrite(c, base, v) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  c.write((ehi << 8) | elo, v);
}
function zpInc(c, addr) {
  const ea = c.fetchConst(addr);
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
}
function zpDec(c, addr) {
  const ea = c.fetchConst(addr);
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
}
function absInc(c, base) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const ea = (ehi << 8) | elo;
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 + 1) & 0xFF; c.nz(v); c.write(ea, v);
}
function absDec(c, base) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const ea = (ehi << 8) | elo;
  const v0 = c.read(ea); c.write(ea, v0);
  const v = (v0 - 1) & 0xFF; c.nz(v); c.write(ea, v);
}
function zpXRead(c, addr) {
  const eb = c.fetchConst(addr);
  c.read(eb);
  return c.read((eb + c.x) & 0xFF);
}
function absXRead(c, base) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  if ((ea & 0xFF00) !== (eb & 0xFF00)) c.read((eb & 0xFF00) | (ea & 0xFF));
  return c.read(ea);
}
function absXWrite(c, base, v) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.x) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));      // STA abs,X dummy read (always)
  c.write(ea, v);
}
function absYRead(c, base) {
  const elo = c.fetchConst(base & 0xFF), ehi = c.fetchConst(base >> 8);
  const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
  if ((ea & 0xFF00) !== (eb & 0xFF00)) c.read((eb & 0xFF00) | (ea & 0xFF));
  return c.read(ea);
}
function indYRead(c, zp) {
  const ez = c.fetchConst(zp);
  const elo = c.read(ez), ehi = c.read((ez + 1) & 0xFF);
  const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
  if ((ea & 0xFF00) !== (eb & 0xFF00)) c.read((eb & 0xFF00) | (ea & 0xFF));
  return c.read(ea);
}
function indYWrite(c, zp, v) {
  const ez = c.fetchConst(zp);
  const elo = c.read(ez), ehi = c.read((ez + 1) & 0xFF);
  const eb = (ehi << 8) | elo, ea = (eb + c.y) & 0xFFFF;
  c.read((eb & 0xFF00) | (ea & 0xFF));      // 6502 dummy read (always)
  c.write(ea, v);
}

/* Branch tail shared by hand-written routines: operand fetches, optional
 * taken-branch dummy read (including the 6502 page-cross read), cycle edge. */
function branch(c, opcode, off, taken, dummy) {
  c.fetchConst(opcode);
  c.fetchConst(off);
  if (taken) {
    if (c.onTakenBranch) c.onTakenBranch();
    c.readConst(c.pc, dummy);
    const t = (c.pc + (off < 0x80 ? off : off - 0x100)) & 0xFFFF;
    if ((t & 0xFF00) !== (c.pc & 0xFF00)) c.read((c.pc & 0xFF00) | (t & 0xFF));
    c.pc = t;
  }
  c.edge();
}

function makeDomain(domain, routines, functions, gen = {}) {
  return { domain, routines, functions, gen };
}

module.exports = { makeShell, makeImpl, doRts, branch, zpRead, zpWrite, zpXRead, absRead, absWrite, zpInc, zpDec, absInc, absDec, absXRead, absXWrite, absYRead, indYRead, indYWrite, makeDomain };
