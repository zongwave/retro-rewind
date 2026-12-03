"use strict";
/* Minimal NMOS 6502 disassembler used at build time only.
 * Decodes the code ranges recorded in translated/layout.json from the user's
 * own 14,080-byte Sabotage image. No listing text is stored in this repo. */
const SPEC = `brk,m ora,I kil,m slo,I nop,z ora,z asl,z slo,z php,m ora,i asl,c anc,i nop,a ora,a asl,a slo,a
bpl,r ora,J kil,m slo,J nop,X ora,X asl,X slo,X clc,m ora,B nop,m nop,B nop,A ora,A asl,A slo,A
jsr,a and,I kil,m rla,I bit,z and,z rol,z rla,z plp,m and,i rol,c anc,i bit,a and,a rol,a rla,a
bmi,r and,J kil,m rla,J nop,X and,X rol,X rla,X sec,m and,B nop,m nop,B nop,A and,A rol,A rla,B
rti,m eor,I kil,m sre,I nop,z eor,z lsr,z sre,z pha,m eor,i lsr,c alr,i jmp,a eor,a lsr,a sre,a
bvc,r eor,J kil,m sre,J nop,X eor,X lsr,X sre,X cli,m eor,B nop,m nop,B nop,A eor,A lsr,A sre,B
rts,m adc,I kil,m rra,I nop,z adc,z ror,z rra,z pla,m adc,i ror,c arr,i jmpi,a adc,a ror,a rra,a
bvs,r adc,J kil,m rra,J nop,X adc,X ror,X rra,X sei,m adc,B nop,m rra,B nop,A adc,A ror,A rra,A
nop,i sta,I nop,i sax,I sty,z sta,z stx,z sax,z dey,m nop,i txa,m xaa,i sty,a sta,a stx,a sax,a
bcc,r sta,J nop,i sax,J sty,X sta,X stx,Y sax,Y tya,m sta,B txs,m nop,m sty,A sta,A stx,A sax,B
ldy,i lda,I ldx,i lax,I ldy,z lda,z ldx,z lax,z tay,m lda,i tax,m lax,i ldy,a lda,a ldx,a lax,a
bcs,r lda,J nop,i lax,J ldy,X lda,X ldx,Y lax,Y clv,m lda,B tsx,m las,B ldy,A lda,A ldx,B lax,A
cpy,i cmp,I nop,i dcp,I cpy,z cmp,z dec,z dcp,z iny,m cmp,i dex,m axs,i cpy,a cmp,a dec,a dcp,a
bne,r cmp,J nop,i dcp,J nop,X cmp,X dec,X dcp,X cld,m cmp,B nop,m nop,B nop,A cmp,A dec,A dcp,A
cpx,i sbc,I nop,i isb,I cpx,z sbc,z inc,z isb,z inx,m sbc,i nop,m isb,i cpx,a sbc,a inc,a isb,a
beq,r sbc,J nop,i isb,J nop,X sbc,X inc,X isb,X sed,m sbc,B nop,m isb,B nop,A sbc,A inc,A isb,B`;
const T = SPEC.split(/\n/).flatMap((r) => r.trim().split(/\s+/)).filter(Boolean);
if (T.length !== 256) throw new Error("SPEC entries " + T.length);
const MN = T.map((e) => e.slice(0, e.indexOf(",")));
const MD = T.map((e) => e.slice(e.indexOf(",") + 1));
const LEN = { m: 1, c: 1, i: 2, r: 2, z: 2, X: 2, Y: 2, I: 2, J: 2, a: 3, A: 3, B: 3 };

function decode(img, ranges, labels = {}) {
  const out = [];
  for (const [start, end] of ranges) {
    let a = start;
    while (a < end) {
      const op = img.read(a);
      const mn = MN[op];
      const md = MD[op];
      const len = LEN[md];
      if (!mn || !len) throw new Error("bad opcode $" + op.toString(16) + " at $" + a.toString(16));
      if (a + len > end) throw new Error("instruction crosses code range end at $" + a.toString(16));
      const b = [];
      for (let i = 0; i < len; i++) b.push(img.read(a + i));
      out.push({ addr: a, bytes: b, mn, mode: md, label: labels[a] || null });
      a += len;
    }
  }
  return out;
}

function operandText(insn) {
  const b = insn.bytes;
  const z = b[1] || 0;
  const w = ((b[2] || 0) << 8) | z;
  const hx = (n, wd) => "$" + n.toString(16).toUpperCase().padStart(wd, "0");
  switch (insn.mode) {
    case "m": return "";
    case "c": return "A";
    case "i": return "#" + hx(z, 2);
    case "z": return hx(z, 2);
    case "X": return hx(z, 2) + ",X";
    case "Y": return hx(z, 2) + ",Y";
    case "a": return hx(w, 4);
    case "A": return hx(w, 4) + ",X";
    case "B": return hx(w, 4) + ",Y";
    case "I": return "(" + hx(z, 2) + ",X)";
    case "J": return "(" + hx(z, 2) + "),Y";
    case "r": {
      const off = z < 0x80 ? z : z - 256;
      return hx((insn.addr + insn.bytes.length + off) & 0xffff, 4);
    }
    default: throw new Error("mode " + insn.mode);
  }
}

module.exports = { decode, operandText, MN, MD, LEN };
