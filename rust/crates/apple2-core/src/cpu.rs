//! NMOS 6502 (2A03) core — cycle-accurate bus choreography.
//!
//! Direct port of the JavaScript reference core in
//! `sabotage_js/workshop/core/cpu/mos6502.js`, itself validated against jsnes
//! and the Klaus Dormann functional test suite.
//!
//! Bus contract: exactly one `Bus::read`/`Bus::write` call per 6502 cycle,
//! with the same access sequence as the golden oracle. Implied opcodes end
//! with a discarded read of PC; zp,x/y do a dummy read of the unindexed base;
//! abs,x/y and (zp),y do a fixup dummy on page-cross or store; RMW reads,
//! writes back the old byte, then writes the new one; JSR/RTS/RTI/PLA/PLP
//! carry their stack dummies; branches do their taken/cross dummies.
//!
//! Flag/ALU semantics are the Klaus-verified logic from the hwref core; the
//! undocumented-op quirks (ARR's C/V, ALR, ANE mask) follow the jsnes oracle.

use crate::bus::Bus;
use crate::opcodes::OPS;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mne {
    Dec,
    Pha,
    Pla,
    Brk,
    Ora,
    Kil,
    Slo,
    Nop,
    Asl,
    Php,
    Anc,
    Bpl,
    Clc,
    Jsr,
    And,
    Rla,
    Bit,
    Rol,
    Plp,
    Bmi,
    Sec,
    Rti,
    Eor,
    Sre,
    Lsr,
    Alr,
    Jmp,
    Jmpi,
    Bvc,
    Cli,
    Rts,
    Adc,
    Rra,
    Ror,
    Arr,
    Bvs,
    Sei,
    Sta,
    Sax,
    Sty,
    Stx,
    Dey,
    Txa,
    Xaa,
    Bcc,
    Tya,
    Txs,
    Ldy,
    Lda,
    Ldx,
    Lax,
    Tay,
    Tax,
    Bcs,
    Clv,
    Tsx,
    Las,
    Cpy,
    Cmp,
    Dcp,
    Iny,
    Dex,
    Axs,
    Bne,
    Cld,
    Cpx,
    Sbc,
    Isb,
    Inc,
    Inx,
    Beq,
    Sed,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Implied, // m
    Accum,   // c
    Imm,     // i
    Zp,      // z
    ZpX,     // X
    ZpY,     // Y
    Abs,     // a
    AbsX,    // A
    AbsY,    // B
    IndX,    // I  (zp,X)
    IndY,    // J  (zp),Y
    Rel,     // r
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RmwOp {
    Asl,
    Lsr,
    Rol,
    Ror,
    Dec,
    Inc,
    Slo,
    Sre,
    Rla,
    Rra,
    Dcp,
    Isb,
}

/// CPU register file and flags.
///
/// `b` is the bit-4 shadow: it is never written after reset (PLP/RTI ignore
/// bits 4/5, pushes do not touch it), matching the reference core.
#[derive(Clone, Debug)]
pub struct Cpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub c: bool,
    pub z: bool,
    pub i: bool,
    pub d: bool,
    pub v: bool,
    pub n: bool,
    pub b: bool,
    pub crashed: bool,
    pub reset_pending: bool,
    pub pending_nmi: bool,
    pub pending_irq: bool,
    pub post_interrupt: bool,
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    /// Reset state used by the reference oracle: PC at $8000, SP unset.
    pub fn new() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0,
            pc: 0x8000,
            c: false,
            z: true,
            i: true,
            d: false,
            v: false,
            n: false,
            b: true,
            crashed: false,
            reset_pending: false,
            pending_nmi: false,
            pending_irq: false,
            post_interrupt: false,
        }
    }

    #[inline]
    pub fn status(&self) -> u8 {
        0x20 | if self.n { 0x80 } else { 0 }
            | if self.v { 0x40 } else { 0 }
            | if self.d { 0x08 } else { 0 }
            | if self.b { 0x10 } else { 0 }
            | if self.i { 0x04 } else { 0 }
            | if self.z { 0x02 } else { 0 }
            | if self.c { 0x01 } else { 0 }
    }

    #[inline]
    pub fn set_status(&mut self, s: u8) {
        self.c = s & 0x01 != 0;
        self.z = s & 0x02 != 0;
        self.i = s & 0x04 != 0;
        self.d = s & 0x08 != 0;
        self.b = s & 0x10 != 0;
        self.v = s & 0x40 != 0;
        self.n = s & 0x80 != 0;
    }

    /// PLP/RTI: bits 4/5 (B and unused) are ignored when pulling status.
    #[inline]
    pub fn set_flags_from_stack(&mut self, s: u8) {
        self.c = s & 0x01 != 0;
        self.z = s & 0x02 != 0;
        self.i = s & 0x04 != 0;
        self.d = s & 0x08 != 0;
        self.v = s & 0x40 != 0;
        self.n = s & 0x80 != 0;
    }

    #[inline]
    pub fn read<B: Bus>(&mut self, bus: &mut B, addr: u16) -> u8 {
        bus.read(addr)
    }

    #[inline]
    pub fn write<B: Bus>(&mut self, bus: &mut B, addr: u16, val: u8) {
        bus.write(addr, val);
    }

    #[inline]
    pub fn fetch<B: Bus>(&mut self, bus: &mut B) -> u8 {
        let v = self.read(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    #[inline]
    pub fn fetch16<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let lo = self.fetch(bus) as u16;
        ((self.fetch(bus) as u16) << 8) | lo
    }

    #[inline]
    pub fn push<B: Bus>(&mut self, bus: &mut B, v: u8) {
        self.write(bus, 0x100 | self.sp as u16, v);
        self.sp = self.sp.wrapping_sub(1);
    }

    #[inline]
    pub fn pull<B: Bus>(&mut self, bus: &mut B) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.read(bus, 0x100 | self.sp as u16)
    }

    #[inline]
    pub fn nz(&mut self, v: u8) {
        self.z = v == 0;
        self.n = v >> 7 != 0;
    }

    pub fn adc(&mut self, v: u8) {
        if self.d {
            let a0 = self.a;
            let mut lo = (self.a & 0x0f) as i32 + (v & 0x0f) as i32 + self.c as i32;
            let mut hi = (self.a >> 4) as i32 + (v >> 4) as i32;
            if lo > 9 {
                hi += 1;
                lo += 6;
            }
            if hi > 9 {
                hi += 6;
            }
            self.c = hi > 0x0f;
            self.a = (((hi << 4) | (lo & 0x0f)) & 0xff) as u8;
            self.v = ((!(a0 ^ v) & (a0 ^ self.a)) >> 7) & 1 != 0;
            self.nz(self.a);
            return;
        }
        let t = self.a as u32 + v as u32 + self.c as u32;
        self.c = t > 255;
        self.v = ((!(self.a ^ v) & (self.a ^ (t as u8))) >> 7) & 1 != 0;
        self.a = t as u8;
        self.nz(self.a);
    }

    pub fn sbc(&mut self, v: u8) {
        if self.d {
            let a0 = self.a;
            let mut lo = (self.a & 0x0f) as i32 - (v & 0x0f) as i32 - (1 - self.c as i32);
            let mut hi = (self.a >> 4) as i32 - (v >> 4) as i32;
            if lo < 0 {
                lo += 10;
                hi -= 1;
            }
            let cc;
            if hi < 0 {
                hi += 10;
                cc = false;
            } else {
                cc = true;
            }
            self.a = (((hi << 4) | lo) & 0xff) as u8;
            self.c = cc;
            self.v = (((a0 ^ v) & (a0 ^ self.a)) >> 7) & 1 != 0;
            self.nz(self.a);
            return;
        }
        let t = self.a as u32 + (!v) as u32 + self.c as u32;
        self.c = t > 255;
        self.v = (((self.a ^ v) & (self.a ^ (t as u8))) >> 7) & 1 != 0;
        self.a = t as u8;
        self.nz(self.a);
    }

    #[inline]
    pub fn cmp(&mut self, r: u8, v: u8) {
        self.c = r >= v;
        self.nz(r.wrapping_sub(v));
    }

    #[inline]
    pub fn asl(&mut self, v: u8) -> u8 {
        self.c = v >> 7 != 0;
        let r = v << 1;
        self.nz(r);
        r
    }

    #[inline]
    pub fn lsr(&mut self, v: u8) -> u8 {
        self.c = v & 1 != 0;
        let r = v >> 1;
        self.nz(r);
        r
    }

    #[inline]
    pub fn rol(&mut self, v: u8) -> u8 {
        let c = self.c;
        self.c = v >> 7 != 0;
        let r = (v << 1) | c as u8;
        self.nz(r);
        r
    }

    #[inline]
    pub fn ror(&mut self, v: u8) -> u8 {
        let c = self.c;
        self.c = v & 1 != 0;
        let r = (v >> 1) | ((c as u8) << 7);
        self.nz(r);
        r
    }

    pub fn interrupt_sequence<B: Bus>(&mut self, bus: &mut B, vector: u16, is_brk: bool) {
        if !is_brk {
            self.read(bus, self.pc);
            self.read(bus, self.pc);
        }
        self.push(bus, (self.pc >> 8) as u8);
        self.push(bus, self.pc as u8);
        // NMI hijack / IRQ release are machine-specific; the generic core
        // exposes them through `Bus::interrupt_vector_override`.
        let vector = bus.interrupt_vector_override(is_brk).unwrap_or(vector);
        self.push(
            bus,
            (self.status() & 0xcf) | if is_brk { 0x30 } else { 0x20 },
        );
        self.i = true;
        let lo = self.read(bus, vector);
        let hi = self.read(bus, vector.wrapping_add(1));
        self.pc = ((hi as u16) << 8) | lo as u16;
        self.post_interrupt = true;
    }

    /// Execute one instruction (or one interrupt/reset sequence).
    pub fn step<B: Bus>(&mut self, bus: &mut B) {
        if self.crashed {
            return;
        }
        if self.reset_pending {
            self.reset_pending = false;
            self.sp = 0;
            // The oracle's reset runs the generic interrupt sequence, so it
            // includes the two dummy opcode fetches (7 cycles total).
            self.read(bus, self.pc);
            self.read(bus, self.pc);
            self.read(bus, 0x100);
            self.sp = 0xff;
            self.read(bus, 0x1ff);
            self.sp = 0xfe;
            self.read(bus, 0x1fe);
            self.sp = 0xfd;
            let lo = self.read(bus, 0xfffc);
            let hi = self.read(bus, 0xfffd);
            self.pc = ((hi as u16) << 8) | lo as u16;
            self.i = true;
            self.post_interrupt = true;
            return;
        }
        if self.pending_nmi || self.pending_irq {
            self.pending_nmi = false;
            self.pending_irq = false;
            self.interrupt_sequence(bus, 0xfffe, false);
            return;
        }
        let op = self.fetch(bus);
        let entry = OPS[op as usize];
        self.exec(bus, entry.mne, entry.mode, op);
        let (nmi, irq) = bus.instruction_end();
        if nmi {
            self.pending_nmi = true;
        }
        if irq {
            self.pending_irq = true;
        }
    }

    /// Effective address, performing the oracle's addressing bus cycles.
    fn ea<B: Bus>(&mut self, bus: &mut B, md: Mode, write: bool) -> u16 {
        match md {
            Mode::Zp => self.fetch(bus) as u16,
            Mode::ZpX => {
                let b = self.fetch(bus);
                self.read(bus, b as u16);
                b.wrapping_add(self.x) as u16
            }
            Mode::ZpY => {
                let b = self.fetch(bus);
                self.read(bus, b as u16);
                b.wrapping_add(self.y) as u16
            }
            Mode::Abs => {
                let lo = self.fetch(bus) as u16;
                ((self.fetch(bus) as u16) << 8) | lo
            }
            Mode::AbsX | Mode::AbsY => {
                let lo = self.fetch(bus) as u16;
                let hi = self.fetch(bus) as u16;
                let base = (hi << 8) | lo;
                let idx = if md == Mode::AbsX { self.x } else { self.y };
                let a = base.wrapping_add(idx as u16);
                let cross = (a & 0xff00) != (base & 0xff00);
                if cross || write {
                    self.read(bus, (base & 0xff00) | (a & 0x00ff));
                }
                a
            }
            Mode::IndX => {
                let z = self.fetch(bus);
                self.read(bus, z as u16);
                let p = z.wrapping_add(self.x);
                let lo = self.read(bus, p as u16) as u16;
                let hi = self.read(bus, p.wrapping_add(1) as u16) as u16;
                (hi << 8) | lo
            }
            Mode::IndY => {
                let p = self.fetch(bus);
                let lo = self.read(bus, p as u16) as u16;
                let hi = self.read(bus, p.wrapping_add(1) as u16) as u16;
                let base = (hi << 8) | lo;
                let a = base.wrapping_add(self.y as u16);
                let cross = (a & 0xff00) != (base & 0xff00);
                if cross || write {
                    self.read(bus, (base & 0xff00) | (a & 0x00ff));
                }
                a
            }
            _ => 0,
        }
    }

    #[inline]
    fn opnd<B: Bus>(&mut self, bus: &mut B, md: Mode) -> u8 {
        if md == Mode::Imm {
            self.fetch(bus)
        } else {
            let a = self.ea(bus, md, false);
            self.read(bus, a)
        }
    }

    fn rmw<B: Bus>(&mut self, bus: &mut B, md: Mode, op: RmwOp) -> u8 {
        let a = self.ea(bus, md, true);
        let v = self.read(bus, a);
        self.write(bus, a, v);
        let nv = match op {
            RmwOp::Asl => self.asl(v),
            RmwOp::Lsr => self.lsr(v),
            RmwOp::Rol => self.rol(v),
            RmwOp::Ror => self.ror(v),
            RmwOp::Dec => {
                let r = v.wrapping_sub(1);
                self.nz(r);
                r
            }
            RmwOp::Inc => {
                let r = v.wrapping_add(1);
                self.nz(r);
                r
            }
            RmwOp::Slo => {
                let r = self.asl(v);
                self.a |= r;
                self.nz(self.a);
                r
            }
            RmwOp::Sre => {
                let r = self.lsr(v);
                self.a ^= r;
                self.nz(self.a);
                r
            }
            RmwOp::Rla => {
                let r = self.rol(v);
                self.a &= r;
                self.nz(self.a);
                r
            }
            RmwOp::Rra => {
                let r = self.ror(v);
                self.adc(r);
                r
            }
            RmwOp::Dcp => {
                let r = v.wrapping_sub(1);
                self.cmp(self.a, r);
                r
            }
            RmwOp::Isb => {
                let r = v.wrapping_add(1);
                self.adc(r);
                r
            }
        };
        self.write(bus, a, nv);
        nv
    }

    fn branch<B: Bus>(&mut self, bus: &mut B, cond: bool) {
        let off = self.fetch(bus);
        if !cond {
            return;
        }
        bus.taken_branch();
        self.read(bus, self.pc);
        let delta = if off < 0x80 {
            off as i32
        } else {
            off as i32 - 256
        };
        let t = (self.pc as i32 + delta) as u16;
        if (t & 0xff00) != (self.pc & 0xff00) {
            self.read(bus, (self.pc & 0xff00) | (t & 0x00ff));
        }
        self.pc = t;
    }

    fn exec<B: Bus>(&mut self, bus: &mut B, mn: Mne, md: Mode, _op: u8) {
        match mn {
            Mne::Lda => {
                let v = self.opnd(bus, md);
                self.a = v;
                self.nz(v);
            }
            Mne::Ldx => {
                let v = self.opnd(bus, md);
                self.x = v;
                self.nz(v);
            }
            Mne::Ldy => {
                let v = self.opnd(bus, md);
                self.y = v;
                self.nz(v);
            }
            Mne::Lax => {
                let v = self.opnd(bus, md);
                self.a = v;
                self.x = v;
                self.nz(v);
            }
            Mne::Sta | Mne::Stx | Mne::Sty | Mne::Sax => {
                let v = match mn {
                    Mne::Sta => self.a,
                    Mne::Stx => self.x,
                    Mne::Sty => self.y,
                    _ => self.a & self.x,
                };
                let a = self.ea(bus, md, true);
                self.write(bus, a, v);
            }
            Mne::Ora => {
                let v = self.opnd(bus, md);
                self.a |= v;
                self.nz(self.a);
            }
            Mne::And => {
                let v = self.opnd(bus, md);
                self.a &= v;
                self.nz(self.a);
            }
            Mne::Eor => {
                let v = self.opnd(bus, md);
                self.a ^= v;
                self.nz(self.a);
            }
            Mne::Adc => {
                let v = self.opnd(bus, md);
                self.adc(v);
            }
            Mne::Sbc => {
                let v = self.opnd(bus, md);
                self.sbc(v);
            }
            Mne::Cmp => {
                let v = self.opnd(bus, md);
                self.cmp(self.a, v);
            }
            Mne::Cpx => {
                let v = self.opnd(bus, md);
                self.cmp(self.x, v);
            }
            Mne::Cpy => {
                let v = self.opnd(bus, md);
                self.cmp(self.y, v);
            }
            Mne::Axs => {
                let v = self.opnd(bus, md);
                let t = (self.a & self.x) as i32 - v as i32;
                self.c = t >= 0;
                self.x = t as u8;
                self.nz(self.x);
            }
            Mne::Bpl => self.branch(bus, !self.n),
            Mne::Bmi => self.branch(bus, self.n),
            Mne::Bvc => self.branch(bus, !self.v),
            Mne::Bvs => self.branch(bus, self.v),
            Mne::Bcc => self.branch(bus, !self.c),
            Mne::Bcs => self.branch(bus, self.c),
            Mne::Bne => self.branch(bus, !self.z),
            Mne::Beq => self.branch(bus, self.z),
            Mne::Asl | Mne::Lsr | Mne::Rol | Mne::Ror => {
                let op = match mn {
                    Mne::Asl => RmwOp::Asl,
                    Mne::Lsr => RmwOp::Lsr,
                    Mne::Rol => RmwOp::Rol,
                    _ => RmwOp::Ror,
                };
                if md == Mode::Accum {
                    self.read(bus, self.pc);
                    self.a = match op {
                        RmwOp::Asl => self.asl(self.a),
                        RmwOp::Lsr => self.lsr(self.a),
                        RmwOp::Rol => self.rol(self.a),
                        RmwOp::Ror => self.ror(self.a),
                        _ => unreachable!(),
                    };
                } else {
                    self.rmw(bus, md, op);
                }
            }
            Mne::Dec => {
                self.rmw(bus, md, RmwOp::Dec);
            }
            Mne::Inc => {
                self.rmw(bus, md, RmwOp::Inc);
            }
            Mne::Slo => {
                self.rmw(bus, md, RmwOp::Slo);
            }
            Mne::Sre => {
                self.rmw(bus, md, RmwOp::Sre);
            }
            Mne::Rla => {
                self.rmw(bus, md, RmwOp::Rla);
            }
            Mne::Rra => {
                self.rmw(bus, md, RmwOp::Rra);
            }
            Mne::Dcp => {
                self.rmw(bus, md, RmwOp::Dcp);
            }
            Mne::Isb => {
                self.rmw(bus, md, RmwOp::Isb);
            }
            Mne::Anc => {
                let v = self.fetch(bus);
                self.a &= v;
                self.nz(self.a);
                self.c = self.n;
            }
            Mne::Alr => {
                let v = self.fetch(bus);
                let r = self.lsr(self.a & v);
                self.a = r;
            }
            Mne::Arr => {
                let v = self.fetch(bus);
                let t = self.a & v;
                self.a = ((t >> 1) | ((self.c as u8) << 7)) & 0xff;
                self.nz(self.a);
                self.c = self.a >> 6 != 0;
                self.v = (((self.a >> 6) ^ (self.a >> 5)) & 1) != 0;
            }
            Mne::Xaa => {
                let v = self.fetch(bus);
                self.a &= self.x & v;
                self.nz(self.a);
            }
            Mne::Bit => {
                let v = self.opnd(bus, md);
                self.v = (v >> 6) & 1 != 0;
                self.z = (v & self.a) == 0;
                self.n = v >> 7 != 0;
            }
            Mne::Jmp => {
                self.pc = self.fetch16(bus);
            }
            Mne::Jmpi => {
                let lo = self.fetch(bus);
                let hi = self.fetch(bus);
                let ptr = ((hi as u16) << 8) | lo as u16;
                let l = self.read(bus, ptr);
                let h = self.read(bus, (ptr & 0xff00) | ((ptr.wrapping_add(1)) & 0x00ff));
                self.pc = ((h as u16) << 8) | l as u16;
            }
            Mne::Jsr => {
                let lo = self.fetch(bus);
                self.read(bus, 0x100 | self.sp as u16);
                let r = self.pc;
                self.push(bus, (r >> 8) as u8);
                self.push(bus, r as u8);
                let hi = self.read(bus, self.pc);
                self.pc = ((hi as u16) << 8) | lo as u16;
            }
            Mne::Rts => {
                self.read(bus, self.pc);
                self.read(bus, 0x100 | self.sp as u16);
                let lo = self.pull(bus);
                let hi = self.pull(bus);
                self.pc = ((hi as u16) << 8) | lo as u16;
                self.read(bus, self.pc);
                self.pc = self.pc.wrapping_add(1);
            }
            Mne::Rti => {
                self.read(bus, self.pc);
                self.read(bus, 0x100 | self.sp as u16);
                let s = self.pull(bus);
                self.set_flags_from_stack(s);
                let lo = self.pull(bus);
                let hi = self.pull(bus);
                self.pc = ((hi as u16) << 8) | lo as u16;
            }
            Mne::Brk => {
                self.fetch(bus);
                self.interrupt_sequence(bus, 0xfffe, true);
            }
            Mne::Php => {
                self.read(bus, self.pc);
                self.push(bus, self.status() | 0x30);
            }
            Mne::Plp => {
                self.read(bus, self.pc);
                self.read(bus, 0x100 | self.sp as u16);
                let s = self.pull(bus);
                self.set_flags_from_stack(s);
            }
            Mne::Pha => {
                self.read(bus, self.pc);
                self.push(bus, self.a);
            }
            Mne::Pla => {
                self.read(bus, self.pc);
                self.read(bus, 0x100 | self.sp as u16);
                self.a = self.pull(bus);
                self.nz(self.a);
            }
            Mne::Tay => {
                self.read(bus, self.pc);
                self.y = self.a;
                self.nz(self.y);
            }
            Mne::Tax => {
                self.read(bus, self.pc);
                self.x = self.a;
                self.nz(self.x);
            }
            Mne::Txa => {
                self.read(bus, self.pc);
                self.a = self.x;
                self.nz(self.a);
            }
            Mne::Tya => {
                self.read(bus, self.pc);
                self.a = self.y;
                self.nz(self.a);
            }
            Mne::Tsx => {
                self.read(bus, self.pc);
                self.x = self.sp;
                self.nz(self.x);
            }
            Mne::Txs => {
                self.read(bus, self.pc);
                self.sp = self.x;
            }
            Mne::Iny => {
                self.read(bus, self.pc);
                self.y = self.y.wrapping_add(1);
                self.nz(self.y);
            }
            Mne::Dey => {
                self.read(bus, self.pc);
                self.y = self.y.wrapping_sub(1);
                self.nz(self.y);
            }
            Mne::Inx => {
                self.read(bus, self.pc);
                self.x = self.x.wrapping_add(1);
                self.nz(self.x);
            }
            Mne::Dex => {
                self.read(bus, self.pc);
                self.x = self.x.wrapping_sub(1);
                self.nz(self.x);
            }
            Mne::Clc => {
                self.read(bus, self.pc);
                self.c = false;
            }
            Mne::Sec => {
                self.read(bus, self.pc);
                self.c = true;
            }
            Mne::Cli => {
                self.read(bus, self.pc);
                self.i = false;
            }
            Mne::Sei => {
                self.read(bus, self.pc);
                self.i = true;
            }
            Mne::Clv => {
                self.read(bus, self.pc);
                self.v = false;
            }
            Mne::Cld => {
                self.read(bus, self.pc);
                self.d = false;
            }
            Mne::Sed => {
                self.read(bus, self.pc);
                self.d = true;
            }
            Mne::Las => {
                let a = self.ea(bus, md, true);
                let v = self.read(bus, a) & self.sp;
                self.a = v;
                self.x = v;
                self.sp = v;
                self.nz(v);
            }
            Mne::Nop => match md {
                Mode::Implied => {
                    self.read(bus, self.pc);
                }
                Mode::Imm => {
                    self.fetch(bus);
                }
                _ => {
                    let a = self.ea(bus, md, false);
                    self.read(bus, a);
                }
            },
            Mne::Kil => {
                self.crashed = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestBus {
        ram: [u8; 0x10000],
        reads: u64,
        writes: u64,
    }

    impl TestBus {
        fn new() -> Self {
            Self {
                ram: [0; 0x10000],
                reads: 0,
                writes: 0,
            }
        }
    }

    impl Bus for TestBus {
        fn read(&mut self, addr: u16) -> u8 {
            self.reads += 1;
            self.ram[addr as usize]
        }

        fn write(&mut self, addr: u16, val: u8) {
            self.writes += 1;
            self.ram[addr as usize] = val;
        }
    }

    fn run_one(opcode: u8, a: u8, c: bool) -> (Cpu, TestBus) {
        let mut bus = TestBus::new();
        bus.ram[0x0200] = opcode;
        let mut cpu = Cpu::new();
        cpu.pc = 0x0200;
        cpu.a = a;
        cpu.c = c;
        cpu.step(&mut bus);
        (cpu, bus)
    }

    #[test]
    fn accumulator_rmw_ops_actually_execute() {
        let (cpu, bus) = run_one(0x0a, 0x81, false); // ASL A
        assert_eq!(cpu.a, 0x02);
        assert!(cpu.c);
        assert!(!cpu.z);
        assert!(!cpu.n);
        assert_eq!(bus.writes, 0, "accumulator ASL must not write memory");
        assert_eq!(bus.reads, 2, "opcode fetch + discarded PC read");

        let (cpu, _) = run_one(0x4a, 0x03, false); // LSR A
        assert_eq!(cpu.a, 0x01);
        assert!(cpu.c);
        assert_eq!(cpu.n, false);

        let (cpu, _) = run_one(0x2a, 0x80, true); // ROL A
        assert_eq!(cpu.a, 0x01);
        assert!(cpu.c);

        let (cpu, _) = run_one(0x6a, 0x01, true); // ROR A
        assert_eq!(cpu.a, 0x80);
        assert!(cpu.c);
        assert!(cpu.n);
    }

    #[test]
    fn memory_rmw_ops_still_write_back() {
        let mut bus = TestBus::new();
        bus.ram[0x0200] = 0xe6; // INC $10
        bus.ram[0x0201] = 0x10;
        bus.ram[0x0010] = 0x7f;
        let mut cpu = Cpu::new();
        cpu.pc = 0x0200;
        cpu.step(&mut bus);
        assert_eq!(bus.ram[0x0010], 0x80);
        assert!(cpu.n);
        assert_eq!(bus.writes, 2, "RMW writes the old byte, then the new one");
        assert_eq!(bus.reads, 3, "opcode, operand and memory read");
    }
}
