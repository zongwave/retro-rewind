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

function makeDomain(domain, routines, functions, gen = {}) {
  return { domain, routines, functions, gen };
}

module.exports = { makeShell, makeImpl, doRts, makeDomain };
