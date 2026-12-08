//! NMOS 6502 opcode matrix: mnemonic + addressing mode for all 256 opcodes.
//! Mirrors the SPEC table used by the JavaScript reference core.

use crate::cpu::{Mne, Mode};

#[derive(Clone, Copy, Debug)]
pub struct Op {
    pub mne: Mne,
    pub mode: Mode,
}

pub static OPS: [Op; 256] = [
    Op {
        mne: Mne::Brk,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Slo,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Asl,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Slo,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Php,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Asl,
        mode: Mode::Accum,
    },
    Op {
        mne: Mne::Anc,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Asl,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Slo,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bpl,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Slo,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Asl,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Slo,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Clc,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Ora,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Asl,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Slo,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Jsr,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::And,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Rla,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Bit,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::And,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Rol,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Rla,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Plp,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::And,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Rol,
        mode: Mode::Accum,
    },
    Op {
        mne: Mne::Anc,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Bit,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::And,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Rol,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Rla,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bmi,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::And,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Rla,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::And,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Rol,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Rla,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Sec,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::And,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::And,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Rol,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Rla,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Rti,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Sre,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Lsr,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Sre,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Pha,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Lsr,
        mode: Mode::Accum,
    },
    Op {
        mne: Mne::Alr,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Jmp,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Lsr,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Sre,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bvc,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Sre,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Lsr,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Sre,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Cli,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Eor,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Lsr,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Sre,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Rts,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Ror,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Pla,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Ror,
        mode: Mode::Accum,
    },
    Op {
        mne: Mne::Arr,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Jmpi,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Ror,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bvs,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Kil,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Ror,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Sei,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Adc,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Ror,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Rra,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Sax,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Sty,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Stx,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Sax,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Dey,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Txa,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Xaa,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Sty,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Stx,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Sax,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bcc,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Sax,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Sty,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Stx,
        mode: Mode::ZpY,
    },
    Op {
        mne: Mne::Sax,
        mode: Mode::ZpY,
    },
    Op {
        mne: Mne::Tya,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Txs,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Sty,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Sta,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Stx,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Sax,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Ldy,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Ldx,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Ldy,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Ldx,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Tay,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Tax,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Ldy,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Ldx,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bcs,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Ldy,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Ldx,
        mode: Mode::ZpY,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::ZpY,
    },
    Op {
        mne: Mne::Clv,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Tsx,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Las,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Ldy,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Lda,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Ldx,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Lax,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Cpy,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Dcp,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Cpy,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Dec,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Dcp,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Iny,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Dex,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Axs,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Cpy,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Dec,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Dcp,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Bne,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Dcp,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Dec,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Dcp,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Cld,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Cmp,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Dec,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Dcp,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Cpx,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::IndX,
    },
    Op {
        mne: Mne::Cpx,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Inc,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::Zp,
    },
    Op {
        mne: Mne::Inx,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Cpx,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Inc,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::Abs,
    },
    Op {
        mne: Mne::Beq,
        mode: Mode::Rel,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Imm,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::IndY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Inc,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::ZpX,
    },
    Op {
        mne: Mne::Sed,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::Implied,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::AbsY,
    },
    Op {
        mne: Mne::Nop,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Sbc,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Inc,
        mode: Mode::AbsX,
    },
    Op {
        mne: Mne::Isb,
        mode: Mode::AbsY,
    },
];
