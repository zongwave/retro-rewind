//! Machine-level law of the *nested dispatch* family — the twelfth channel,
//! machine-level only.
//!
//! **No `R-*` name appears in this file, and none should be added.** These are the
//! three table entries that re-enter the dispatch head with `jsr $AE66`
//! ([`crate::rowhandler`] covers the eight members that do *not* jump; [`crate::advtail`]
//! covers the advance tail). What a record row means in game terms, who routes a slot
//! onto these handlers and what the sub-stream *is* outside the machine all stay
//! unevidenced, so nothing here may be quoted as a game rule and nothing here reaches
//! [`crate::Game::tick`].
//!
//! ```text
//! k7  $AFC2 ... ldy $11 / lda ($29),Y ... jsr $AE66 -> ret $AFEA ... lda #$09 / jmp $B139
//! k8  $B019 ... ldy $11 / lda ($29),Y ... jsr $AE66 -> ret $B043 ... lda #$05 / jmp $B139
//! k17 $B10F ... ldy $12 / lda ($29),Y ... jsr $AE66 -> ret $B12C ... (adv read from stream)
//!
//! $AE66 dispatch head (seven instructions, re-derived from the ROM by the producer):
//!   ldy #$00 / lda ($29),Y / asl A / tay / lda $AE79,Y / sta $2B / lda $AE7A,Y /
//!   sta $2C / jmp ($002B)
//! ```
//!
//! The five machine facts this channel exists to state, all of them re-diffed against
//! the golden (see [`crate::nest_grid`]) rather than read out of idiom notes:
//! * **the head drops bit 7** (`asl A` before `tay`), so the vector index is
//!   `row & $7F`: 128 indexable slots against an 18-entry table, and entry 0 (`$AE9D`,
//!   a single `rts`) is the *only* body containing an `rts` — i.e. the only thing that
//!   ever ends a nested chain;
//! * **returning is data, not structure**: the chain comes back exactly when the
//!   sub-stream's row head byte satisfies `(row & $7F) == 0`. A non-zero row head does
//!   *not* mean "never returns", it means the chain hops on through another entry
//!   until some hop lands on entry 0 — the golden registers those multi-hop returns
//!   (`head.multihop`) and this module deliberately does not predict them;
//! * **the stack law, measured as net push depth**: `pha` three times, one `pla` back
//!   before the `jsr`, so the return site sees `sp = entry - 2`, the deepest point is
//!   `entry - 4` and the exit is back at the entry value ([`StackLaw`]). Sampling
//!   `sp` per instruction is *not* this law: with a small entry `sp` the counter wraps
//!   below `$00` and the numeric minimum is no longer the deepest point;
//! * **the three members compute the sub-stream pointer three different ways**
//!   ([`derive()`]): `k7` reads an inline 16-bit pair at `main + y2` with `y2` from ROM
//!   tables `$AFF5`/`$B007` (leg chosen by `$12 < 2`), `k8` reads one *single* inline
//!   byte (relative) with `y2` from `$B04E`/`$B060`, `k17` has no table at all
//!   (`y2 = 2*cell + 2`) and reads a 16-bit pair;
//! * **the advance value handed to `$B139` is not one thing either**: `k7` = `#$09`,
//!   `k8` = `#$05` (ROM literals) but `k17` restores the main stream pointer and then
//!   reads `($29),1` — data, not a literal ([`advance_want`]).
//!
//! Two boundaries this module keeps on purpose:
//! * **the derivation law has a domain** ([`law_clauses`], eight clauses). Planting is
//!   an *ordered overwrite*, so an aliasing `$bf,X` index or an inline cell that
//!   collides with the stream pointer puts a different value in the cell the law reads.
//!   Outside the domain the machine is doing pointer arithmetic from *the scene*, and
//!   the closed form does not describe it: [`predict`] refuses those points. It must not
//!   "fix" this by reading the post-plant scene — that would make the law and the
//!   observation read the same memory, which is exactly the failure P5c13's
//!   `CV_SLOTS` incident produced.
//! * **decimal mode is refused** ([`Ctx::entry_decimal`]), and any point whose path
//!   touches `$0800..$7FFF` is refused: neither the RAM window nor the cartridge
//!   viewport describes that range.
//!
//! Producer and contract: `workshop/tools/nestgrid.js`,
//! `specs/gamediff/README.md` (dd2-nest-grid/v1), evidence
//! `workshop/evidence/p5c14_nest_grid.md`.

use crate::postgate::mulberry32_next;
use crate::rowhandler::{stack_slot, win_pat, PG_IDENTITY, SEED0, SP0, STATUS0};

/// Inclusive start of the allowed execution range: the dispatch head.
pub const NEST_LO: u16 = 0xae66;
/// Exclusive end of the allowed execution range: past the two flag stubs.
pub const NEST_HI: u16 = 0xb14b;
/// Re-dispatch vector table base (18 entries, 2 bytes each, little endian).
pub const TBL: u16 = 0xae79;
/// Table length in entries — *not* the number of indexable slots.
pub const TBL_N: usize = 18;
/// Indexable slots: `asl A` makes the row head byte a 7-bit index.
pub const INDEX_SLOTS: usize = 128;
/// Table entry 0: a single `rts`, the only terminator of a nested chain.
pub const K0: u16 = 0xae9d;
/// The advance tail every member (and every hop) jumps to.
pub const ADVANCE: u16 = 0xb139;
/// The dispatch head's `jmp ($002B)`; the model must reproduce its page-cross rule.
pub const HEAD_JMPI: u16 = 0xae76;
/// The dispatch head's `asl A` — where bit 7 of the row head byte disappears.
pub const HEAD_ASL: u16 = 0xae6a;
/// The dispatch head, instruction mnemonics in order (re-derived by the producer).
pub const HEAD_LAW: &str = "ldy lda asl tay lda lda jmpi";
/// The only RAM window this channel plants and reads.
pub const WIN_N: usize = 0x800;
/// Step ceiling for a *predicted* point. The machine allows far more (it has to walk
/// multi-hop chains); a predicted one-hop chain never needs it.
pub const STEP_LIMIT: u32 = 140;
/// Entry status the producer plants when a layer does not sweep one.
pub const STATUS_PLANT: u8 = STATUS0;
/// Entry stack pointer the producer plants when a layer does not sweep one.
pub const SP_PLANT: u8 = SP0;
/// The four ROM offset tables. Only `k7`/`k8` have one; `k17` computes its offset.
pub const OFF_TBL: [(&str, u16); 4] = [
    ("k7lo", 0xaff5),
    ("k7hi", 0xb007),
    ("k8lo", 0xb04e),
    ("k8hi", 0xb060),
];
/// Offset-table length in bytes; adjacency of the two legs is the only witness
/// for this number (the producer checks `$B007 - $AFF5 == 18`).
pub const OFF_LEN: usize = 18;

/// One of the three nested-dispatch members.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Member {
    /// `$AFC2`, offset from `$11`, inline 16-bit pair, `adv = #$09`.
    K7,
    /// `$B019`, offset from `$11`, inline *single* byte (relative), `adv = #$05`.
    K8,
    /// `$B10F`, offset from `$12` with no table, inline 16-bit pair, adv read back.
    K17,
}

impl Member {
    /// Table index of this member.
    pub fn k(self) -> u8 {
        match self {
            Member::K7 => 7,
            Member::K8 => 8,
            Member::K17 => 17,
        }
    }
    /// Body entry address.
    pub fn entry(self) -> u16 {
        match self {
            Member::K7 => 0xafc2,
            Member::K8 => 0xb019,
            Member::K17 => 0xb10f,
        }
    }
    /// The `jsr $AE66` instruction address.
    pub fn jsr(self) -> u16 {
        match self {
            Member::K7 => 0xafe7,
            Member::K8 => 0xb040,
            Member::K17 => 0xb129,
        }
    }
    /// `jsr + 3`: where `rts` comes back to.
    pub fn ret(self) -> u16 {
        self.jsr().wrapping_add(3)
    }
    /// Which scalar cell feeds the indexed offset read: `$11` for `k7`/`k8`, `$12`
    /// for `k17`. Both are *zero-page* indexed reads of `$bf,X`, so they wrap.
    pub fn idx_src(self) -> u8 {
        match self {
            Member::K7 | Member::K8 => 0x11,
            Member::K17 => 0x12,
        }
    }
    /// Whether the sub-stream pointer is an inline 16-bit pair (`k7`/`k17`) or a
    /// single inline byte added to the main pointer (`k8`).
    pub fn sub_pair(self) -> bool {
        !matches!(self, Member::K8)
    }
    /// The ROM-table pair for the two legs, or `None` for `k17` (no table).
    pub fn off_legs(self) -> Option<(u16, u16)> {
        match self {
            Member::K7 => Some((0xaff5, 0xb007)),
            Member::K8 => Some((0xb04e, 0xb060)),
            Member::K17 => None,
        }
    }
    /// The `adv` ROM literal, or `None` for `k17` (whose `adv` is stream data).
    pub fn adv_lit(self) -> Option<u8> {
        match self {
            Member::K7 => Some(0x09),
            Member::K8 => Some(0x05),
            Member::K17 => None,
        }
    }
}

/// Map a table index onto this batch's members. Anything else — the eight plain
/// members, the arithmetic family, the out-call family — is refused with a message
/// that says why, because folding them onto these three would silently extend the
/// channel past what the golden observed.
#[must_use]
pub fn member_of_k(k: u8) -> Member {
    match k {
        7 => Member::K7,
        8 => Member::K8,
        17 => Member::K17,
        other => panic!(
            "k{other} is not one of this batch's three nested-dispatch members (7/8/17); \
             the eight plain members belong to dd2-rowhandler-grid/v1 and the arithmetic, \
             out-call and hop-into-others families have no channel yet"
        ),
    }
}

/// Plant-step bits (`head.enc.flagBits`).
pub const FLAG_PAT: u8 = 1;
/// Offset-index cell `$bf,X` planting.
pub const FLAG_CELLS: u8 = 2;
/// Inline stream byte(s) planting.
pub const FLAG_INLINE: u8 = 4;
/// Sub-stream block (four bytes) planting.
pub const FLAG_SUB: u8 = 8;
/// Stack-top planting.
pub const FLAG_STK: u8 = 16;
/// Plant bits in declaration order.
pub const FLAG_BITS: [&str; 5] = ["pat", "cells", "inline", "sub", "stk"];

/// One golden point: the planted context, before any memory exists.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    /// Which member to run.
    pub m: Member,
    /// `A` at entry — dead for all three members (each leg overwrites it).
    pub a: u8,
    /// Entry status. `D = 1` makes the point undecidable.
    pub st: u8,
    /// Entry `X`, dead: every leg loads `X` from `$11`/`$12` or an immediate.
    pub x: u8,
    /// Entry `Y`, dead for the same reason.
    pub y: u8,
    /// Entry stack pointer.
    pub sp: u8,
    /// `$11` — the offset-index source for `k7`/`k8`.
    pub x11: u8,
    /// `$12` — the leg selector, and `k17`'s offset-index source.
    pub x12: u8,
    /// `$0F`.
    pub f0f: u8,
    /// `$29` — main stream pointer low.
    pub p29: u8,
    /// `$2A` — main stream pointer high.
    pub p2a: u8,
    /// `$2B` — dispatch scratch, also usable as a buffer.
    pub p2b: u8,
    /// `$2C`.
    pub p2c: u8,
    /// Junk-window seed; every point starts from its own fill.
    pub seed: u32,
    /// Which plant steps apply ([`FLAG_BITS`]).
    pub flag: u8,
    /// The offset-index cell value planted at `$bf,X`.
    pub bf: u8,
    /// Inline stream byte, low (for `k8` this single byte *is* the offset).
    pub il: u8,
    /// Inline stream byte, high (pair-style members only).
    pub ih: u8,
    /// The four sub-stream bytes planted at the sub-stream pointer.
    pub sb: [u8; 4],
    /// Two bytes to plant at the stack top, so `k0`'s `rts` can find this member.
    pub stk: Option<[u8; 2]>,
    /// The MMC3 window mapping for cartridge reads.
    pub pg: [u8; 4],
}

impl Default for Ctx {
    fn default() -> Ctx {
        Ctx {
            m: Member::K7,
            a: 0,
            st: STATUS_PLANT,
            x: 0,
            y: 0,
            sp: SP_PLANT,
            x11: 1,
            x12: 2,
            f0f: 0,
            p29: 0,
            p2a: 4,
            p2b: 0,
            p2c: 0,
            seed: SEED0,
            flag: FLAG_PAT,
            bf: 3,
            il: 0,
            ih: 0,
            sb: [0; 4],
            stk: None,
            pg: PG_IDENTITY,
        }
    }
}

/// The plant bits every grid layer uses: pattern fill, offset cell, inline bytes and
/// the four-byte sub-stream block. The producer calls the same set `F_ALL`.
pub const FLAG_ALL: u8 = FLAG_PAT | FLAG_CELLS | FLAG_INLINE | FLAG_SUB;

impl Ctx {
    /// The producer's `BASEOF`: the scene every grid layer starts from, so a test can
    /// state a premise ("`$11` stays at 1 here") instead of reconstructing a context
    /// from prose. Layers differ from this in exactly the fields they sweep.
    #[must_use]
    pub fn base(m: Member) -> Ctx {
        Ctx {
            m,
            st: STATUS_PLANT,
            sp: SP_PLANT,
            x11: 1,
            x12: 2,
            p29: 0,
            p2a: 4,
            bf: 3,
            il: 0x80,
            ih: 0x06,
            flag: FLAG_ALL,
            ..Ctx::default()
        }
    }

    /// Whether this point sits in the undecidable decimal band.
    pub fn entry_decimal(&self) -> bool {
        self.st & 0x08 != 0
    }
    /// The 16-bit main stream pointer `($29),Y` reads through.
    pub fn stream_addr(&self) -> u16 {
        u16::from(self.p29) | (u16::from(self.p2a) << 8)
    }
    /// The scalar cell whose value indexes `$bf,X`.
    pub fn idx(&self) -> u8 {
        match self.m.idx_src() {
            0x11 => self.x11,
            _ => self.x12,
        }
    }
}

/// Where a 16-bit address lands, from this channel's point of view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Inside the planted RAM window `$0000..$07FF`.
    Ram,
    /// Inside the cartridge viewport `$8000..$FFFF`.
    Rom,
    /// `$0800..$7FFF`: neither aperture — the point is refused, not guessed.
    Io,
}

/// Which aperture a 16-bit address reads through.
#[must_use]
pub fn read_kind(a: u16) -> Kind {
    if usize::from(a) < WIN_N {
        Kind::Ram
    } else if a >= 0x8000 {
        Kind::Rom
    } else {
        Kind::Io
    }
}

/// One PRG bank: the cartridge is read in 8 KB windows.
pub const BANK: usize = 0x2000;

/// The cartridge PRG image, **bank-addressed**: bank `b` lives at `b * $2000`, and a
/// logical address reads through the page mapping as
/// `bytes[pg[(a - $8000) >> 13] * $2000 + (a & $1FFF)]` — the same expression the
/// producer's `pgOf` uses.
///
/// This is *not* [`crate::rowhandler::Rom`], which is built on a viewport covering
/// `$8000..$FFFF` only. That shape quietly assumed the mapping is the identity one for
/// the upper windows, and it is not: under `pg = [4,5,14,15]` window 2 is bank 14 and
/// window 3 is bank 15, whose bytes live at `$1C000`/`$1E000`. The golden therefore
/// ships the whole PRG (see the `t:"raw"` line), so a re-player never has to refuse a
/// point just because it cannot see a byte the reference machine could read.
#[derive(Clone, Debug)]
pub struct Prg {
    /// Bank-addressed PRG bytes.
    pub bytes: Vec<u8>,
}

impl Prg {
    /// A PRG image from the golden's `raw` segment.
    pub fn new(bytes: Vec<u8>) -> Prg {
        Prg { bytes }
    }

    /// One logical read under `pg`. A mapping that points outside the published image
    /// is refused rather than guessed.
    pub fn read(&self, a: u16, pg: &[u8; 4]) -> u8 {
        let win = usize::from(a.wrapping_sub(0x8000)) >> 13;
        let off = usize::from(pg[win]) * BANK + usize::from(a & 0x1fff);
        *self.bytes.get(off).unwrap_or_else(|| {
            panic!(
                "cartridge read ${a:04x} under pg={pg:?} maps to offset {off:#x}, outside                  the published {}-byte PRG",
                self.bytes.len()
            )
        })
    }
}

/// The planted RAM window.
#[derive(Clone, Debug)]
pub struct Mem {
    /// `$0000..$07FF`, stack page included.
    pub ram: Vec<u8>,
}

impl Mem {
    fn new() -> Mem {
        Mem {
            ram: vec![0; WIN_N],
        }
    }
    /// One RAM read; anything outside the window is a bug in this module, not a
    /// value to be invented.
    pub fn rd(&self, a: u16) -> u8 {
        *self.ram.get(usize::from(a)).unwrap_or_else(|| {
            panic!(
                "model read outside the declared RAM window: ${a:04x} (only $0000-$07FF; \
                 $0800-$7FFF has to be refused as IO by the caller)"
            )
        })
    }
}

/// The producer's planting order, which is part of the law: window fill, scalars,
/// the `$bf,X` index cell, the inline stream byte(s), the sub-stream block, the stack
/// top. The last three come **after** the scalars, which is what turns an aliasing
/// index (`$bf,X` wrapping onto `$29`/`$2A`) or an inline cell colliding with the
/// stream pointer into an executable grid point instead of an excluded case.
///
/// Returns the window; [`law_clauses`] then says whether the closed-form derivation
/// still describes what is actually in it.
#[must_use]
pub fn plant(ctx: &Ctx, rom: &Prg) -> Mem {
    let mut mem = Mem::new();
    let mut seed = ctx.seed;
    for (i, cell) in mem.ram.iter_mut().enumerate() {
        *cell = if ctx.flag & FLAG_PAT != 0 {
            win_pat(i)
        } else {
            (mulberry32_next(&mut seed) >> 24) as u8
        };
    }
    for (addr, val) in [
        (0x11u16, ctx.x11),
        (0x12, ctx.x12),
        (0x0f, ctx.f0f),
        (0x29, ctx.p29),
        (0x2a, ctx.p2a),
        (0x2b, ctx.p2b),
        (0x2c, ctx.p2c),
    ] {
        mem.ram[usize::from(addr)] = val;
    }
    let d = derive(ctx, rom);
    if ctx.flag & FLAG_CELLS != 0 {
        mem.ram[usize::from(d.cell_addr)] = ctx.bf;
    }
    if ctx.flag & FLAG_INLINE != 0 && d.i_kind == Kind::Ram {
        mem.ram[usize::from(d.i_addr)] = ctx.il;
        if ctx.m.sub_pair() && usize::from(d.i_addr) + 1 < WIN_N {
            mem.ram[usize::from(d.i_addr) + 1] = ctx.ih;
        }
    }
    if ctx.flag & FLAG_SUB != 0 && d.s_kind == Kind::Ram {
        if let Some(s) = d.sub {
            for (i, v) in ctx.sb.iter().enumerate() {
                let a = usize::from(s) + i;
                if a < WIN_N {
                    mem.ram[a] = *v;
                }
            }
        }
    }
    if let Some(stk) = ctx.stk {
        mem.ram[stack_slot(ctx.sp, 1)] = stk[0];
        mem.ram[stack_slot(ctx.sp, 2)] = stk[1];
    }
    mem
}

/// The closed-form derivation of the sub-stream pointer, *before* looking at the
/// planted scene (that comparison is what [`law_clauses`] is for).
#[derive(Clone, Copy, Debug)]
pub struct Derivation {
    /// The scalar cell that feeds the indexed read (`$11` or `$12`).
    pub idx: u8,
    /// `$bf,X` — zero-page indexed, so it wraps inside page 0.
    pub cell_addr: u16,
    /// Value the law assumes the index cell holds.
    pub cell_v: u8,
    /// The byte added to the main stream pointer to find the inline stream byte(s).
    pub y2: u8,
    /// The **main** stream pointer at entry.
    pub main: u16,
    /// Where the inline stream byte(s) sit.
    pub i_addr: u16,
    /// Aperture of [`Derivation::i_addr`].
    pub i_kind: Kind,
    /// The sub-stream pointer, or `None` when the inline cell itself is unreachable.
    pub sub: Option<u16>,
    /// Aperture of [`Derivation::sub`] (`Io` when there is no sub-stream at all).
    pub s_kind: Kind,
}

/// The closed-form derivation of the sub-stream pointer: what the law says the
/// machine will compute, **without looking at the planted scene** (that comparison is
/// what [`law_clauses`] is for).
///
/// Three members, three algorithms — that is the point of this function, not an
/// accident of it:
/// * `k7`: `y2 = [$AFF5|$B007][cell]`, sub-stream pointer = the **inline 16-bit pair**
///   at `main + y2`;
/// * `k8`: `y2 = [$B04E|$B060][cell]`, sub-stream pointer = `main +` one **inline byte**
///   (its inline cell is an offset and its high byte is inert — G11 proves that by
///   counting output codes over the 48-point inline sweep);
/// * `k17`: no table at all, `y2 = 2*cell + 2`, sub-stream pointer = inline 16-bit pair.
///
/// All three index `$bf,X` as a **zero-page** read, so a large `X` wraps inside page 0
/// and the index cell can land on a scalar cell; that is a domain question
/// ([`law_clauses`]), not something this function hides.
#[must_use]
pub fn derive(ctx: &Ctx, rom: &Prg) -> Derivation {
    let idx = ctx.idx();
    // `$bf,X` is a *zero-page indexed* read: the address is 8-bit, so `X >= $41`
    // wraps inside page zero. Kept as a u16 for the window indexing, but masked — an
    // unmasked `0xbf + X` silently plants at `$1xx`, which is where the first version
    // of this batch put the offset cell and lost every `X11`/`X12` point.
    let cell_addr = u16::from(0xbfu8.wrapping_add(idx));
    let cell_v = if ctx.flag & FLAG_CELLS != 0 {
        ctx.bf
    } else {
        win_pat(usize::from(cell_addr))
    };
    let y2 = match ctx.m.off_legs() {
        // k17: no table at all — the offset is arithmetic on the index cell.
        None => (cell_v << 1).wrapping_add(2),
        Some((lo, hi)) => {
            // Leg selector is `$12 < 2`; the offset itself is a ROM byte read. The
            // producer's PG layer guarantees window 1 stays bank 5, so the mapped
            // read is the logical byte.
            let base = if ctx.x12 < 2 { lo } else { hi };
            rom.read(base + u16::from(cell_v), &ctx.pg)
        }
    };
    let main = ctx.stream_addr();
    let i_addr = main.wrapping_add(u16::from(y2));
    let i_kind = read_kind(i_addr);
    let (sub, s_kind) = if i_kind == Kind::Io {
        (None, Kind::Io)
    } else if ctx.m.sub_pair() {
        let s = u16::from(ctx.il) | (u16::from(ctx.ih) << 8);
        (Some(s), read_kind(s))
    } else {
        let s = main.wrapping_add(u16::from(ctx.il));
        (Some(s), read_kind(s))
    };
    Derivation {
        idx,
        cell_addr,
        cell_v,
        y2,
        main,
        i_addr,
        i_kind,
        sub,
        s_kind,
    }
}

/// One clause name of the derivation's domain.
pub type Clause = &'static str;
/// Clause names, in the order the producer declares them (`head.law_domain.clause_names`).
pub const CLAUSE_NAMES: [(&str, &str); 8] = [
    ("zp11", "偏移索引的 X 源格 $11"),
    ("zp12", "选腿格／k17 的索引源 $12"),
    ("zp29", "流指针低字节 $29"),
    ("zp2a", "流指针高字节 $2A"),
    ("cell", "偏移索引格 $bf,X"),
    ("il", "内联流字节低格"),
    ("ih", "内联流字节高格（pair 式）"),
    ("sub", "子流块四格（行首字节在内）"),
];

/// Which clauses of the derivation's **domain** are broken on this planted scene.
///
/// The precondition is one sentence: *every cell the law reads still holds what the
/// law assumes*. Planting is an ordered overwrite, so it really can break — measured
/// examples in the golden: `k8` with `X = $6A` wraps `$bf,X` onto `$29` and overwrites
/// the low pointer byte, so the real sub-stream pointer is `$040F`, not the `$0480` the
/// closed form gives; `k17` with `il = $C0` plants its sub-stream block on top of its
/// own index cell, so `cell_v` becomes 0 and the whole offset/inline chain shifts.
///
/// Deliberately **not** fixed by reading the post-plant scene inside `derive`: that
/// would make the law and the machine reading agree by construction, which is the
/// `CV_SLOTS` failure mode (P5c13). The point of this function is that the two
/// readings stay separate and the disagreement becomes a counted, named set of points.
#[must_use]
pub fn law_clauses(ctx: &Ctx, mem: &Mem, d: &Derivation) -> Vec<Clause> {
    let mut bad: Vec<Clause> = Vec::new();
    let mut chk = |cond: bool, name: Clause| {
        if !cond && !bad.contains(&name) {
            bad.push(name);
        }
    };
    chk(mem.rd(0x11) == ctx.x11, "zp11");
    chk(mem.rd(0x12) == ctx.x12, "zp12");
    chk(mem.rd(0x29) == ctx.p29, "zp29");
    chk(mem.rd(0x2a) == ctx.p2a, "zp2a");
    chk(mem.rd(d.cell_addr) == d.cell_v, "cell");
    if ctx.flag & FLAG_INLINE != 0 && d.i_kind == Kind::Ram {
        chk(mem.rd(d.i_addr) == ctx.il, "il");
        if ctx.m.sub_pair() && usize::from(d.i_addr) + 1 < WIN_N {
            chk(mem.rd(d.i_addr + 1) == ctx.ih, "ih");
        }
    }
    if ctx.flag & FLAG_SUB != 0 && d.s_kind == Kind::Ram {
        if let Some(s) = d.sub {
            for (i, v) in ctx.sb.iter().enumerate() {
                let a = usize::from(s) + i;
                if a < WIN_N {
                    chk(mem.rd(a as u16) == *v, "sub");
                }
            }
        }
    }
    bad
}

/// The stack law, written down once. Two of the three numbers were wrong in the
/// first version of this batch (`minSp` *and* the return-site `sp` both as
/// `entry - 4`), which turned every one of the 6,589 returning points red — the
/// machine readings (entry `$FD`, return site `$FB`, deepest `$F9`) are the witness
/// for the numbers below.
///
/// The body pushes with three `pha` and pulls one back with `pla` before the `jsr`,
/// so the `jsr` itself is the deepest point: net four bytes pushed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StackLaw {
    /// `sp` where `rts` comes back to (`jsr + 3`).
    pub ret_sp: u8,
    /// Deepest point, expressed as net push depth from the entry `sp`.
    pub min_sp: u8,
    /// `sp` on exit, at `$B139`.
    pub exit_sp: u8,
}

impl StackLaw {
    /// The law for a given entry stack pointer.
    #[must_use]
    pub fn new(sp_entry: u8) -> StackLaw {
        StackLaw {
            ret_sp: sp_entry.wrapping_sub(2),
            min_sp: sp_entry.wrapping_sub(4),
            exit_sp: sp_entry,
        }
    }
}

/// The `adv` the member hands to the advance tail `$B139`:
/// `k7` = `#$09` (`$AFF0`), `k8` = `#$05` (`$B049`) — ROM literals — while `k17` has
/// **no literal at all**: after restoring the main stream pointer it does
/// `ldy #$1 / lda ($29),Y`, i.e. the advance value is data from the main stream.
///
/// `mem` is the **planted** window: the restored pointer is the entry pointer, and the
/// byte has to come from the scene the law prepared, not from a mid-run snapshot
/// (same discipline as [`law_clauses`]).
#[must_use]
pub fn advance_want(ctx: &Ctx, mem: &Mem, rom: &Prg) -> u8 {
    if let Some(v) = ctx.m.adv_lit() {
        return v;
    }
    let p = u16::from(mem.rd(0x29)) | (u16::from(mem.rd(0x2a)) << 8);
    let a = p.wrapping_add(1);
    match read_kind(a) {
        Kind::Ram => mem.rd(a),
        Kind::Rom => rom.read(a, &ctx.pg),
        Kind::Io => panic!(
            "k17 advance source ${a:04x} is in neither aperture; such a point must be \
             refused as IO before the advance law is asked"
        ),
    }
}

/// One store performed by a member run, in execution order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Store {
    /// Effective address written.
    pub ea: u16,
    /// Value written.
    pub dv: u8,
}

/// Why this channel declines to predict one point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The inline cell, the sub-stream pointer or `k17`'s advance source sits in
    /// `$0800..$7FFF`: no aperture describes the read, so both sides would be guessing.
    Io,
    /// One or more clauses of the derivation's domain are broken; the machine is doing
    /// pointer arithmetic from the scene.
    LawDomain(Vec<Clause>),
    /// `(row & $7F) != 0`: the chain does not come back in one hop, and what it does
    /// hop through belongs to the *other* table entries, which have no channel here.
    Row,
    /// `D = 1`: the reference interpreter takes a decimal path and a real 6502 on an
    /// invalid BCD byte is undefined.
    Decimal,
}

/// What a predicted run leaves behind. Every field corresponds to a column of
/// `head.enc.code`, so the diff is column-wise and a divergence names itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Out {
    /// Instructions executed (the final `$B139` is *not* one of them).
    pub steps: u32,
    /// Exit status, with bit 5 set as both the reference machine and a real 6502 read it.
    pub status: u8,
    /// Exit `sp`.
    pub sp: u8,
    /// `A` on exit — the advance value handed to `$B139`.
    pub adv: u8,
    /// Where control left: `$B139` for a predicted run.
    pub xtgt: u16,
    /// `$29` on exit (already restored to the entry value).
    pub p29: u8,
    /// `$2A` on exit.
    pub p2a: u8,
    /// `$2B` on exit.
    pub p2b: u8,
    /// `$2C` on exit.
    pub p2c: u8,
    /// Advance-tail entries crossed: `0` for every predicted point.
    pub hops: u32,
    /// Deepest stack point, `entry sp - max net push depth`.
    pub min_sp: u8,
    /// The sub-stream pointer the derivation computed.
    pub sub: u16,
    /// The row head byte at that pointer.
    pub row: u8,
    /// `sp` seen at the return site.
    pub ret_sp: u8,
    /// `$29:$2A` seen at the return site — for one hop this is still the sub-stream
    /// pointer; a multi-hop return sees a pointer the sub-chain advanced.
    pub ret_p: u16,
    /// Stores performed, execution order, stack page excluded.
    pub stores: Vec<Store>,
    /// RAM cells outside the stack page that differ from the planted window.
    pub face: Vec<u16>,
}

/// Flags as the model tracks them: bit 1 of the status byte is `Z` in the reference
/// interpreter, and the `b` bit is a shadow nothing in this path ever writes.
#[derive(Clone, Copy, Debug)]
struct Flags {
    n: bool,
    v: bool,
    c: bool,
    z: bool,
    b: bool,
    d: bool,
    i: bool,
}

/// One decoded instruction of the 19-opcode subset this channel transcribes.
#[derive(Clone, Copy, Debug)]
struct Ins {
    op: u8,
    len: u16,
    imm: u8,
    zp: u8,
    addr: u16,
    rel: i8,
}

/// Length of one opcode in the subset. Anything else is refused: the model must not
/// silently walk over an instruction it does not implement.
fn ins_len(op: u8) -> Option<u16> {
    let len = match op {
        0x18 | 0x38 | 0xc8 | 0x0a | 0xa8 | 0xaa | 0x48 | 0x68 | 0x60 => 1,
        0xa6 | 0xa4 | 0xa5 | 0xb5 | 0xb4 | 0xa9 | 0xa0 | 0xc9 | 0x65 | 0x69 | 0x85 | 0x95
        | 0x84 | 0xb1 | 0x90 | 0xb0 => 2,
        0xb9 | 0xbd | 0x9d | 0x99 | 0x4c | 0x6c | 0x20 => 3,
        _ => return None,
    };
    Some(len)
}

fn fetch(rom: &Prg, pc: u16, pg: &[u8; 4]) -> u8 {
    rom.read(pc, pg)
}

fn decode_at(rom: &Prg, pc: u16, pg: &[u8; 4]) -> Ins {
    let op = fetch(rom, pc, pg);
    let len = ins_len(op).unwrap_or_else(|| {
        panic!(
            "模型未转写的操作码 ${op:02x} at ${pc:04x}: this channel transcribes 19 opcodes \
             only, so a new one means the body shape changed and the channel has to be \
             re-derived, not extended quietly"
        )
    });
    let byte = |off: u16| fetch(rom, pc.wrapping_add(off), pg);
    let mut ins = Ins {
        op,
        len,
        imm: 0,
        zp: 0,
        addr: 0,
        rel: 0,
    };
    if len == 2 {
        if matches!(op, 0x90 | 0xb0) {
            ins.rel = byte(1) as i8;
        } else if matches!(op, 0xa9 | 0xa0 | 0xc9 | 0x69) {
            ins.imm = byte(1);
        } else {
            ins.zp = byte(1);
        }
    } else if len == 3 {
        ins.addr = u16::from(byte(1)) | (u16::from(byte(2)) << 8);
    }
    ins
}

/// Predict one point: derive, check the domain, and if the chain is one hop long,
/// execute the body on a **restricted transcription** of the 6502 — this is a second
/// implementation, not a call into the reference interpreter, which is what makes the
/// golden diff mean anything.
///
/// The transcription covers exactly the 19 opcodes the three bodies, the dispatch head
/// and entry 0 use. Two of them carry machine details that are easy to lose:
/// * `jmp ($002B)` is **absolute** indirect *with* the page-cross flaw: at `$2CFF` the
///   high byte is read from `$2C00`, not `$2D00`. The head executes this on every point.
/// * `asl A` before `tay` throws away bit 7 of the row head byte, which is why the
///   index domain is 128 slots over an 18-entry table.
///
/// `cmp #` deliberately does **not** touch `V`: neither the reference interpreter
/// (`core/cpu/mos6502.js:122`) nor a real 6502 writes it there, and the first version
/// of this batch did, which silently dropped `k7`'s status codes from 8 to 4.
#[allow(clippy::must_use_candidate)]
pub fn predict(ctx: &Ctx, mem: &Mem, rom: &Prg) -> Result<Out, Refusal> {
    if ctx.entry_decimal() {
        return Err(Refusal::Decimal);
    }
    let d = derive(ctx, rom);
    let clauses = law_clauses(ctx, mem, &d);
    if !clauses.is_empty() {
        return Err(Refusal::LawDomain(clauses));
    }
    // io-free also covers k17's advance source: the advance law is only quotable when
    // the byte it reads actually exists.
    let adv_io = ctx.m.adv_lit().is_none()
        && read_kind((u16::from(mem.rd(0x29)) | (u16::from(mem.rd(0x2a)) << 8)).wrapping_add(1))
            == Kind::Io;
    if d.i_kind == Kind::Io || d.s_kind == Kind::Io || adv_io {
        return Err(Refusal::Io);
    }
    let sub = d
        .sub
        .expect("non-Io derivation always has a sub-stream pointer");
    let row = match d.s_kind {
        Kind::Ram => mem.rd(sub),
        Kind::Rom => rom.read(sub, &ctx.pg),
        Kind::Io => unreachable!("Io refused above"),
    };
    if row & 0x7f != 0 {
        return Err(Refusal::Row);
    }
    Ok(run_one_hop(ctx, mem, rom, &d, row))
}

/// The restricted transcription itself. A struct rather than a pile of closures: the
/// stack, the flags and the store log all have to be mutated together, and borrowing
/// them through nested closures only hides which instruction touches what.
struct Exec<'a> {
    ctx: &'a Ctx,
    rom: &'a Prg,
    ram: Vec<u8>,
    a: u8,
    x: u8,
    y: u8,
    sp: u8,
    pc: u16,
    f: Flags,
    steps: u32,
    depth: i32,
    max_depth: i32,
    stores: Vec<Store>,
    ret_sp: Option<u8>,
    ret_p: Option<u16>,
    sub: u16,
    /// Program counters visited, oldest first. Kept so a refusal can name the path it
    /// took, the way the producer's reference machine does: an exit class alone never
    /// says *where* two models parted.
    path: Vec<u16>,
}

impl<'a> Exec<'a> {
    fn new(ctx: &'a Ctx, base: &'a Mem, rom: &'a Prg, sub: u16) -> Exec<'a> {
        Exec {
            ctx,
            rom,
            ram: base.ram.clone(),
            a: ctx.a,
            x: ctx.x,
            y: ctx.y,
            sp: ctx.sp,
            pc: ctx.m.entry(),
            // Z starts cleared, as the reference interpreter leaves it; every leg that
            // could read it recomputes it first. `b` is a shadow bit nothing here writes.
            f: Flags {
                n: ctx.st & 0x80 != 0,
                v: ctx.st & 0x40 != 0,
                c: ctx.st & 0x01 != 0,
                z: false,
                b: ctx.st & 0x10 != 0,
                d: ctx.st & 0x08 != 0,
                i: ctx.st & 0x04 != 0,
            },
            steps: 0,
            depth: 0,
            max_depth: 0,
            stores: Vec::new(),
            ret_sp: None,
            ret_p: None,
            sub,
            path: Vec::new(),
        }
    }

    /// Tail of the path taken, formatted for a panic message.
    fn trail(&self) -> String {
        self.path
            .iter()
            .rev()
            .take(24)
            .rev()
            .map(|pc| format!("{pc:04x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn sz(&mut self, v: u8) -> u8 {
        self.f.n = v & 0x80 != 0;
        self.f.z = v == 0;
        v
    }

    fn push(&mut self, v: u8) {
        self.ram[0x100 + usize::from(self.sp)] = v;
        self.sp = self.sp.wrapping_sub(1);
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth);
    }

    fn pull(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.depth -= 1;
        self.ram[0x100 + usize::from(self.sp)]
    }

    fn rd_abs(&self, at: u16) -> u8 {
        match read_kind(at) {
            Kind::Ram => self.ram[usize::from(at)],
            Kind::Rom => self.rom.read(at, &self.ctx.pg),
            Kind::Io => panic!(
                "IOFENCE 模型读到 io 区 ${:04x}（子指针 ${:04x}）A={:02x} X={:02x} Y={:02x} 29={:02x} 2A={:02x} 11={:02x} 12={:02x} 轨迹 {}",
                at, self.sub, self.a, self.x, self.y,
                self.ram[0x29], self.ram[0x2a], self.ram[0x11], self.ram[0x12], self.trail()
            ),
        }
    }

    fn wr_abs(&mut self, at: u16, v: u8) {
        if usize::from(at) >= WIN_N {
            panic!(
                "IOFENCE 模型写进 io 区 ${:04x}（子指针 ${:04x}）轨迹 {}",
                at,
                self.sub,
                self.trail()
            );
        }
        if !(0x100..0x200).contains(&at) {
            self.stores.push(Store { ea: at, dv: v });
        }
        self.ram[usize::from(at)] = v;
    }

    fn zp(&self, off: u8) -> u8 {
        self.ram[usize::from(off)]
    }

    fn run(&mut self) {
        let ret_site = self.ctx.m.ret();
        loop {
            if self.pc == ADVANCE {
                break;
            }
            if !(NEST_LO..NEST_HI).contains(&self.pc) {
                panic!(
                    "模型跑出允许段 ${:04x}（k{} 子指针 ${:04x}）轨迹 {}",
                    self.pc,
                    self.ctx.m.k(),
                    self.sub,
                    self.trail()
                );
            }
            if self.steps > STEP_LIMIT {
                panic!(
                    "模型步数超出 {STEP_LIMIT}，卡在 ${:04x}（k{} 子指针 ${:04x}）轨迹 {}",
                    self.pc,
                    self.ctx.m.k(),
                    self.sub,
                    self.trail()
                );
            }
            self.path.push(self.pc);
            let ins = decode_at(self.rom, self.pc, &self.ctx.pg);
            self.pc = self.pc.wrapping_add(ins.len);
            self.steps += 1;
            match ins.op {
                0xa6 => self.x = self.sz(self.zp(ins.zp)),
                0xa4 => self.y = self.sz(self.zp(ins.zp)),
                0xa5 => self.a = self.sz(self.zp(ins.zp)),
                0xb5 => {
                    let v = self.zp(ins.zp.wrapping_add(self.x));
                    self.a = self.sz(v);
                }
                0xb4 => {
                    let v = self.zp(ins.zp.wrapping_add(self.x));
                    self.y = self.sz(v);
                }
                0xa9 => {
                    let v = ins.imm;
                    self.a = self.sz(v);
                }
                0xa0 => {
                    let v = ins.imm;
                    self.y = self.sz(v);
                }
                0xa8 => {
                    let v = self.a;
                    self.y = self.sz(v);
                }
                0xaa => {
                    let v = self.a;
                    self.x = self.sz(v);
                }
                0x18 => self.f.c = false,
                0x38 => self.f.c = true,
                // iny leaves C alone.
                0xc8 => {
                    self.y = self.y.wrapping_add(1);
                    self.f.n = self.y & 0x80 != 0;
                    self.f.z = self.y == 0;
                }
                0x0a => {
                    let c = self.a >> 7;
                    self.a <<= 1;
                    self.f.c = c == 1;
                    self.a = self.sz(self.a);
                }
                // cmp #: C/N/Z only — never V.
                0xc9 => {
                    self.f.c = self.a >= ins.imm;
                    let v = self.a.wrapping_sub(ins.imm);
                    self.sz(v);
                }
                0x65 | 0x69 => {
                    let m2 = if ins.op == 0x65 {
                        self.zp(ins.zp)
                    } else {
                        ins.imm
                    };
                    let (a, c) = (u32::from(self.a), u32::from(self.f.c));
                    let r = a + u32::from(m2) + c;
                    self.f.v = ((!(a ^ u32::from(m2)) & (a ^ r)) >> 7) & 1 == 1;
                    self.f.c = r > 0xff;
                    self.a = self.sz(r as u8);
                }
                0x48 => {
                    let v = self.a;
                    self.push(v);
                }
                0x68 => {
                    let v = self.pull();
                    self.a = self.sz(v);
                }
                0x85 => {
                    let at = u16::from(ins.zp);
                    let v = self.a;
                    self.wr_abs(at, v);
                }
                0x95 => {
                    let at = u16::from(ins.zp.wrapping_add(self.x));
                    let v = self.a;
                    self.wr_abs(at, v);
                }
                0x84 => {
                    let at = u16::from(ins.zp);
                    let v = self.y;
                    self.wr_abs(at, v);
                }
                0xb1 => {
                    let lo = self.zp(ins.zp);
                    let hi = self.zp(ins.zp.wrapping_add(1));
                    let at = (u16::from(lo) | (u16::from(hi) << 8)).wrapping_add(u16::from(self.y));
                    let v = self.rd_abs(at);
                    self.a = self.sz(v);
                }
                0xb9 => {
                    let at = ins.addr.wrapping_add(u16::from(self.y));
                    let v = self.rd_abs(at);
                    self.a = self.sz(v);
                }
                0xbd => {
                    let at = ins.addr.wrapping_add(u16::from(self.x));
                    let v = self.rd_abs(at);
                    self.a = self.sz(v);
                }
                0x9d => {
                    let at = ins.addr.wrapping_add(u16::from(self.x));
                    let v = self.a;
                    self.wr_abs(at, v);
                }
                0x99 => {
                    let at = ins.addr.wrapping_add(u16::from(self.y));
                    let v = self.a;
                    self.wr_abs(at, v);
                }
                0x90 => {
                    if !self.f.c {
                        self.branch(ins.rel);
                    }
                }
                0xb0 => {
                    if self.f.c {
                        self.branch(ins.rel);
                    }
                }
                0x4c => self.pc = ins.addr,
                // jmp (abs): absolute indirect, page-cross flaw kept.
                0x6c => {
                    let ptr = ins.addr;
                    let lo = self.ram[usize::from(ptr & 0x7fff)];
                    let hi_addr = (ptr & 0xff00) | u16::from((ptr as u8).wrapping_add(1));
                    let hi = self.ram[usize::from(hi_addr & 0x7fff)];
                    self.pc = u16::from(lo) | (u16::from(hi) << 8);
                }
                // pc already points past the jsr; the machine stores pc-1 and rts adds 1.
                0x20 => {
                    let ret = self.pc.wrapping_sub(1);
                    self.push((ret >> 8) as u8);
                    self.push((ret & 0xff) as u8);
                    self.pc = ins.addr;
                }
                0x60 => {
                    let lo = self.pull();
                    let hi = self.pull();
                    self.pc = (u16::from(lo) | (u16::from(hi) << 8)).wrapping_add(1);
                }
                other => unreachable!("decode_at accepted ${other:02x}"),
            }
            if self.pc == ret_site && self.ret_sp.is_none() {
                self.ret_sp = Some(self.sp);
                self.ret_p = Some(u16::from(self.ram[0x29]) | (u16::from(self.ram[0x2a]) << 8));
            }
        }
    }

    fn branch(&mut self, rel: i8) {
        self.pc = self.pc.wrapping_add(rel as u16);
    }
}

/// Run one predicted point and package the result as one [`Out`].
fn run_one_hop(ctx: &Ctx, base: &Mem, rom: &Prg, d: &Derivation, row: u8) -> Out {
    let sub = d.sub.unwrap_or(0xffff);
    let mut e = Exec::new(ctx, base, rom, sub);
    e.run();
    let mut face = Vec::new();
    for i in 0..WIN_N {
        if !(0x100..0x200).contains(&i) && e.ram[i] != base.ram[i] {
            face.push(i as u16);
        }
    }
    let f = &e.f;
    let status = 0x20
        | u8::from(f.n) << 7
        | u8::from(f.v) << 6
        | u8::from(f.b) << 4
        | u8::from(f.d) << 3
        | u8::from(f.i) << 2
        | u8::from(f.z) << 1
        | u8::from(f.c);
    Out {
        steps: e.steps,
        status,
        sp: e.sp,
        adv: e.a,
        xtgt: ADVANCE,
        p29: e.ram[0x29],
        p2a: e.ram[0x2a],
        p2b: e.ram[0x2b],
        p2c: e.ram[0x2c],
        hops: 0,
        min_sp: ctx.sp.wrapping_sub(e.max_depth as u8),
        sub,
        row,
        ret_sp: e.ret_sp.unwrap_or_else(|| {
            panic!(
                "预测的链路没有走到自己的返回站 ${:04x}（k{}）轨迹 {}",
                ctx.m.ret(),
                ctx.m.k(),
                e.trail()
            )
        }),
        ret_p: e
            .ret_p
            .expect("the return site sets ret_p together with ret_sp"),
        stores: e.stores,
        face,
    }
}

/// Width of one encoded point (`head.enc.code_w`).
pub const CODE_W: usize = 81;
/// Write-face slots in the code word for a predicted point (`head.enc.face_slots`).
pub const FACE_SLOTS: usize = 4;
/// Merged-store slots in the code word (`head.enc.merged_max`).
pub const MERGED_MAX: usize = 4;

/// Merge stores by address, keeping the *last* value at the address first written
/// (the golden's `storeMerge` counts how often this collapses the list). More than
/// [`MERGED_MAX`] distinct addresses truncates the slots to `ffff` sentinels: a
/// predicted point cannot have that many, so on this channel truncation is a bug
/// signal rather than a packing detail.
#[must_use]
pub fn merged_stores(o: &Out) -> (Vec<Store>, bool) {
    let mut out: Vec<Store> = Vec::new();
    for s in &o.stores {
        match out.iter_mut().find(|e| e.ea == s.ea) {
            Some(e) => e.dv = s.dv,
            None => out.push(*s),
        }
    }
    let trunc = out.len() > MERGED_MAX;
    if trunc {
        return (Vec::new(), true);
    }
    (out, false)
}

/// Encode a predicted run into the golden's 81-character code word.
///
/// Two letters live in the face field and they are mutually exclusive by construction:
/// a *predicted* point writes `"|"` plus four 4-digit addresses, an *observed* point
/// writes `"|OBS"` plus count/xor/zero padding. The golden only ever shows the first
/// form to this module, because the second one belongs to points this module refuses.
#[must_use]
pub fn code(o: &Out) -> String {
    if o.face.len() > FACE_SLOTS {
        panic!(
            "预测点写面超出 {FACE_SLOTS} 址：{:?}（k 的 ret 类只可能写 $29/$2A/$2B/$2C）",
            o.face
        );
    }
    let (st, _trunc) = merged_stores(o);
    let mut s = String::with_capacity(CODE_W);
    s.push_str(&format!(
        "{:02x}{:03x}{:02x}{:02x}{:02x}{:04x}{:02x}{:02x}{:02x}{:02x}{:03x}{:02x}{:04x}{:02x}{:02x}{:04x}",
        0, // cls: a predicted run always ends at $B139
        o.steps, o.status, o.sp, o.adv, o.xtgt, o.p29, o.p2a, o.p2b, o.p2c, o.hops, o.min_sp,
        o.sub, o.row, o.ret_sp, o.ret_p
    ));
    for i in 0..MERGED_MAX {
        match st.get(i) {
            Some(e) => s.push_str(&format!("{:04x}{:02x}", e.ea, e.dv)),
            None => s.push_str("ffffff"),
        }
    }
    s.push('|');
    for i in 0..FACE_SLOTS {
        match o.face.get(i) {
            Some(a) => s.push_str(&format!("{a:04x}")),
            None => s.push_str("ffff"),
        }
    }
    assert_eq!(s.len(), CODE_W, "code width");
    s
}
