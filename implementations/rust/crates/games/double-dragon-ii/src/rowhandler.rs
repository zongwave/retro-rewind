//! Machine-level law of the *attribute-vector handlers* — the eleven channel,
//! machine-level only.
//!
//! **No `R-*` name appears in this file, and none should be added.** These are the
//! bodies the re-dispatch head `$AE66` jumps *into* ([`crate::advtail`] covers the
//! jump itself): 18 table entries at `$AE79`, of which this crate models the eight
//! *motion-layer write side* members — `k = 0, 5, 6, 12, 13, 14, 15, 16`. What a
//! record row means in game terms, who routes a slot onto a handler, and what the
//! written byte *is* outside the machine all stay unevidenced, so nothing here may
//! be quoted as a game rule and nothing here reaches [`crate::Game::tick`].
//!
//! ```text
//! $AE66 jmpi (table[k])            <- P5c12 turned this landing into machine fact
//!   k0  $AE9D rts                  <- the only terminator: control returns to $AE38
//!   k5  $AF97 ... lda #$03 / jmp $B139
//!   k6  $AFB5 ... lda #$02 / jmp $B139
//!   k12 $B0AB -\                   $B0B3 tya / ldx $11 / sta $030f,X / lda #$1 / jmp $B139
//!   k13 $B0BE -/  (shared public tail, reached by k13's own `jmp $B0B3`)
//!   k14 $B0C9 ... lda #$01 / jmp $B139
//!   k15 $B0EE ... lda #$02 / jmp $B139
//!   k16 $B0FF ... lda #$01 / jmp $B139
//! ```
//!
//! The two structural facts that make this channel worth having, both re-derived
//! from the ROM by the producer (`G0`) rather than copied from idiom notes:
//! * **every member except `k0` leaves through `jmp $B139`** — the record stream is
//!   not driven by a scheduler, each handler jumps back into the advance tail, and
//!   `k0`'s single `rts` is the stream's only terminator;
//! * the members are selected by a *reproducible* predicate, not a hand-picked
//!   list: no `jsr` **and** every absolute address the body references lies in the
//!   four motion-layer arrays `$0063/$0077/$0080/$030F`. Twelve members have no
//!   `jsr`; the other four (`k1..k4`) do arithmetic/comparison on *other* entity
//!   arrays and are left to a later batch, as are the nested-dispatch family
//!   (`jsr $AE66`) and the out-call family (`jsr $BDFB`/`$C006`).
//!
//! What the eight members actually write is the point of the batch: `$43,$11` and
//! `$43,$12` (the handler-routing index evidenced by P5b9/P5b10) and `$030F,$11` /
//! `$030F,$12` (the polar angle that feeds the motion kernel `$9E38`, R-MOVE-1's
//! subject). Machine facts, still no semantics:
//! * `k12`/`k13` can only ever write `$40` or `$C0`, chosen by `$0F`'s bit 7, and
//!   they are exact mirrors of each other ([`sign_value`]);
//! * `k14`'s written value is the *no-borrow* flag of one 16-bit subtraction —
//!   `$0080:$0077` at `$12` minus the same shape at `$11`, after `SEC`
//!   ([`no_borrow16`]) — written twice, once to `$2B` and once read back from it;
//! * `k5`'s stream offset depends on the *sign* of a three-way XOR, so the two legs
//!   read different stream bytes ([`eor_sign_leg`]);
//! * `k15` writes only when `$43,x` is negative, and reads and writes the *same*
//!   cell; `k16` reads and writes `$030F,x` and adds `$80` with no carry chain;
//! * only `$43,x` is zero-page indexed (it wraps inside page 0 and can write back a
//!   scalar cell itself); the other three arrays are 16-bit indexed, so a large
//!   index reaches the stack page and `$0400+` instead of wrapping.
//!
//! Deliberately *not* modelled: decimal mode. With `D = 1` the reference
//! interpreter takes a decimal path through `k14`'s two `SBC`s and `k16`'s `ADC`,
//! and a real 6502 on an invalid BCD byte is undefined — [`Ctx::entry_decimal`]
//! marks such a context and [`run`] is never asked to score one.
//!
//! Producer and contract: `workshop/tools/rowhandler_grid.js`,
//! `specs/gamediff/README.md` (dd2-rowhandler-grid/v1), evidence
//! `workshop/evidence/p5c13_rowhandler_grid.md`.

use crate::postgate::mulberry32_next;

/// Exclusive end of the handler window: `$B139` is the advance tail, i.e. the
/// *next* channel, and this crate never executes it.
pub const FAM_LO: u16 = 0xae9d;
/// Attribute-vector table base (18 entries, 2 bytes each, little endian).
pub const TBL: u16 = 0xae79;
/// Attribute-vector table length, in entries.
pub const TBL_N: u8 = 18;
/// The shared public tail of `k12`/`k13` (`tya` …).
pub const PUBLIC_TAIL: u16 = 0xb0b3;
/// The advance tail every member (except `k0`) jumps to.
pub const ADVANCE: u16 = 0xb139;
/// The record-stream interpreter's patch tail, i.e. where `k0`'s `rts` normally
/// returns to (`$AE37` pushed, `+1` = `$AE38`).
pub const PATCH_TAIL: u16 = 0xae38;
/// The only RAM window this channel plants and reads.
pub const WIN_N: usize = 0x800;
/// Entry status the producer plants when a layer does not sweep one.
pub const STATUS0: u8 = 0x24;
/// Entry stack pointer the producer plants when a layer does not sweep one.
pub const SP0: u8 = 0xfd;
/// Default junk-stream seed (`head.consts.seed0`).
pub const SEED0: u32 = 0x5e_ed0b;
/// The four motion-layer arrays that define this batch's membership predicate.
pub const MOTION_ABS: [u16; 4] = [0x0063, 0x0077, 0x0080, 0x030f];
/// Scalar cells planted by every point, in planting order.
pub const SCALAR_CELLS: [u16; 7] = [0x11, 0x12, 0x0f, 0x29, 0x2a, 0x2b, 0x2c];
/// The scalar cells a zero-page wrap can accidentally be written back into
/// (`G11`); `$2B`/`$2C` are excluded because writing `$2B` is `k14`'s *job*.
pub const ALIAS_CELLS: [u16; 5] = [0x0f, 0x11, 0x12, 0x29, 0x2a];
/// Write-face slots in the code word (`head.consts.faceSlots`).
pub const FACE_SLOTS: usize = 3;
/// Raw (pre-merge) stores a point may perform (`head.consts.maxStores`).
pub const MAX_STORES: usize = 3;
/// Stores after same-address merging (`head.consts.mergedMax`).
pub const MERGED_MAX: usize = 2;

/// One of the eight modelled table members.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Member {
    /// `$AE9D rts` — the stream's only terminator.
    K0,
    /// `$AF97` — two-`EOR` stream byte into `$43,$11`, `adv = 3`.
    K5,
    /// `$AFB5` — stream byte at `+1` into `$43,$11`, `adv = 2`.
    K6,
    /// `$B0AB` — `$40`/`$C0` by `$0F`'s sign into `$030F,$11`, `adv = 1`.
    K12,
    /// `$B0BE` — `k12`'s mirror.
    K13,
    /// `$B0C9` — 16-bit no-borrow flag into `$2B` and `$030F,$11`, `adv = 1`.
    K14,
    /// `$B0EE` — read-modify-write of `$43,$12` from the stream, `adv = 2`.
    K15,
    /// `$B0FF` — `$030F,$12 += $80`, `adv = 1`.
    K16,
}

impl Member {
    /// The golden's two-character class (`CLS`, the index into the member list).
    pub fn cls(self) -> u8 {
        match self {
            Member::K0 => 0,
            Member::K5 => 1,
            Member::K6 => 2,
            Member::K12 => 3,
            Member::K13 => 4,
            Member::K14 => 5,
            Member::K15 => 6,
            Member::K16 => 7,
        }
    }

    /// Inverse of [`Member::cls`], fatal on anything the golden does not define.
    pub fn from_cls(v: u8) -> Member {
        match v {
            0 => Member::K0,
            1 => Member::K5,
            2 => Member::K6,
            3 => Member::K12,
            4 => Member::K13,
            5 => Member::K14,
            6 => Member::K15,
            7 => Member::K16,
            other => panic!("member class {other} is not one of k0/k5/k6/k12/k13/k14/k15/k16"),
        }
    }

    /// The table index this member is reached through.
    pub fn k(self) -> u8 {
        match self {
            Member::K0 => 0,
            Member::K5 => 5,
            Member::K6 => 6,
            Member::K12 => 12,
            Member::K13 => 13,
            Member::K14 => 14,
            Member::K15 => 15,
            Member::K16 => 16,
        }
    }

    /// Inverse of [`Member::k`]. An entry outside this batch's eight — the arithmetic
    /// family `k1..k4` or either `jsr` family — is refused, never folded onto `k0`.
    pub fn from_k(k: u8) -> Member {
        match k {
            0 => Member::K0,
            5 => Member::K5,
            6 => Member::K6,
            12 => Member::K12,
            13 => Member::K13,
            14 => Member::K14,
            15 => Member::K15,
            16 => Member::K16,
            other => panic!("table entry {other} is not one of this batch's eight members"),
        }
    }

    /// `head.units[].advStatic` — the literal `lda #adv` before the member's one
    /// `jmp $B139`. `None` for `k0`, which passes `A` through instead.
    pub fn adv_static(self) -> Option<u8> {
        match self {
            Member::K0 => None,
            Member::K5 => Some(3),
            Member::K6 => Some(2),
            Member::K12 | Member::K13 | Member::K14 | Member::K16 => Some(1),
            Member::K15 => Some(2),
        }
    }

    /// The two zero-page scalars this member indexes its arrays with.
    pub fn index_cells(self) -> &'static [u8] {
        match self {
            Member::K5 | Member::K12 | Member::K13 => &[0x11],
            Member::K6 => &[0x11],
            Member::K14 => &[0x12, 0x11],
            Member::K15 | Member::K16 => &[0x12],
            Member::K0 => &[],
        }
    }
}

/// The ten indexed cells, in the golden's fixed planting order: five arrays (four
/// motion arrays plus `$43`) times two index sources. `FROM_11`/`FROM_12` name
/// which scalar supplies the index.
pub const CV_SLOTS: [(&str, u16, u8); 10] = [
    ("v63x", 0x0063, 11),
    ("v63y", 0x0063, 12),
    ("v77x", 0x0077, 12),
    ("v77y", 0x0077, 11),
    ("v80x", 0x0080, 12),
    ("v80y", 0x0080, 11),
    ("v0fx", 0x030f, 12),
    ("v0fy", 0x030f, 11),
    ("v43x", 0x0043, 11),
    ("v43y", 0x0043, 12),
];

/// The 16-bit address of indexed cell `i` for this context. Only `$43,x` is
/// zero-page indexed, so its *effective* address is [`cv_eff`], not this.
pub fn cv_addr(ctx: &Ctx, i: usize) -> u16 {
    let (_, base, src) = CV_SLOTS[i];
    let idx = if src == 11 { ctx.x11 } else { ctx.x12 };
    base.wrapping_add(u16::from(idx))
}

/// The address the machine actually touches for indexed cell `i`: `$43,x` wraps
/// inside page 0, everything else is a 16-bit absolute index. On the three live
/// tapes the two agree at every cell (`head.sum.cvEffNe16 = 0`).
///
/// Note that this is *not* what the grid plants: the producer's grid side plants at
/// [`cv_addr`] and only the live side plants at the effective address
/// (`head.cvEffRule`), so the two calibres are two different planting rules, and
/// mixing them silently rewrites the stream pointer at `$29:$2A` through the
/// `$43,x` wrap.
pub fn cv_eff(ctx: &Ctx, i: usize) -> u16 {
    let (_, base, src) = CV_SLOTS[i];
    let idx = if src == 11 { ctx.x11 } else { ctx.x12 };
    let a = base.wrapping_add(u16::from(idx));
    if base == 0x0043 {
        a & 0x00ff
    } else {
        a
    }
}

/// One golden point: the planted context, before any memory exists.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    /// Which member to run.
    pub m: Member,
    /// `A` at entry — passed through only by `k0`, overwritten by all others.
    pub a: u8,
    /// Entry status. `D = 1` makes the whole point undecidable.
    pub st: u8,
    /// Entry `X`, which no member reads before loading it (the `*-X` layers).
    pub x: u8,
    /// Entry `Y`, same.
    pub y: u8,
    /// Entry stack pointer.
    pub sp: u8,
    /// `$11` — the routing/angle index on the `$11` side.
    pub x11: u8,
    /// `$12` — the index on the `$12` side.
    pub x12: u8,
    /// `$0F` — the sign source for `k12`/`k13`.
    pub f0f: u8,
    /// `$29` — stream pointer low.
    pub p29: u8,
    /// `$2A` — stream pointer high.
    pub p2a: u8,
    /// `$2B` — the re-dispatch scratch the members may also use as a buffer.
    pub p2b: u8,
    /// `$2C`.
    pub p2c: u8,
    /// Junk-stream seed; every point starts its own stream.
    pub seed: u32,
    /// Which of the four plant steps apply (`head.enc.flagBits`).
    pub flag: u8,
    /// The three stream bytes at `($29),Y` for `Y = 0/1/2`.
    pub stream: [u8; 3],
    /// The ten indexed-cell values, in [`CV_SLOTS`] order.
    pub cv: [u8; 10],
    /// Two bytes to plant at the stack top, for `k0`'s `rts`.
    pub stk: Option<[u8; 2]>,
    /// The MMC3 window mapping for cartridge reads.
    pub pg: [u8; 4],
}

/// `head.enc.flagBits`, in bit order.
pub const FLAG_BITS: [&str; 4] = ["pat", "cells", "stream", "stk"];
/// Plant-step bits.
pub const FLAG_PAT: u8 = 1;
/// Indexed-cell planting.
pub const FLAG_CELLS: u8 = 2;
/// Stream-byte planting.
pub const FLAG_STREAM: u8 = 4;
/// Stack-top planting.
pub const FLAG_STK: u8 = 8;

impl Default for Ctx {
    fn default() -> Ctx {
        Ctx {
            m: Member::K0,
            a: 0,
            st: STATUS0,
            x: 0,
            y: 0,
            sp: SP0,
            x11: 1,
            x12: 2,
            f0f: 0,
            p29: 0,
            p2a: 4,
            p2b: 0,
            p2c: 0,
            seed: SEED0,
            flag: FLAG_PAT,
            stream: [0; 3],
            cv: [0; 10],
            stk: None,
            pg: PG_IDENTITY,
        }
    }
}

impl Ctx {
    /// Whether this point falls in the undecidable decimal-mode band.
    pub fn entry_decimal(&self) -> bool {
        self.st & 0x08 != 0
    }

    /// The 16-bit stream pointer `($29),Y` reads through.
    pub fn stream_addr(&self) -> u16 {
        u16::from(self.p29) | (u16::from(self.p2a) << 8)
    }
}

/// The MMC3 mapping the committed `raw` viewport is listed under, and the one
/// every point of both goldens carries: it makes the flat ROM offset equal the
/// logical address.
pub const PG_IDENTITY: [u8; 4] = [4, 5, 14, 15];

/// ROM viewport `$8000..$FFFF` (`head.raw` of the grid golden), read through a
/// point's window mapping.
#[derive(Clone, Debug)]
pub struct Rom {
    /// Viewport bytes, base `$8000`.
    pub bytes: Vec<u8>,
}

impl Rom {
    /// A viewport from the golden's `raw` segment.
    pub fn new(bytes: Vec<u8>) -> Rom {
        Rom { bytes }
    }

    /// One cartridge read under `pg`. `flat(a) = pg[(a-$8000)>>13]*$2000 +
    /// (a&$1FFF)`; the committed viewport only covers banks 4/5/14/15, so a
    /// mapping that points a window outside it is refused rather than guessed.
    pub fn read(&self, a: u16, pg: &[u8; 4]) -> u8 {
        let win = usize::from(a.wrapping_sub(0x8000)) >> 13;
        // `bytes[0]` is `$8000`, so the flat address still has to lose the base.
        let off = usize::from(pg[win]) * 0x2000 + usize::from(a & 0x1fff) - 0x8000;
        *self.bytes.get(off).unwrap_or_else(|| {
            panic!(
                "cartridge read ${a:04x} maps to offset {off:#x}, outside the committed \
                 viewport (pg={pg:?} only covers banks 4/5/14/15)"
            )
        })
    }
}

/// The planted RAM window.
#[derive(Clone, Debug)]
pub struct Mem {
    /// `$0000..$07FF`.
    pub ram: Vec<u8>,
}

impl Mem {
    fn new() -> Mem {
        Mem {
            ram: vec![0; WIN_N],
        }
    }

    /// One RAM read, with the declared read set enforced.
    pub(crate) fn rd(&self, a: u16) -> u8 {
        *self.ram.get(usize::from(a)).unwrap_or_else(|| {
            panic!("model read outside the declared RAM read set: ${a:04x} (only $0000-$07FF)")
        })
    }
}

/// The window style the producer plants when a layer asks for a pattern.
pub fn win_pat(i: usize) -> u8 {
    (2 * (i & 0x3f)) as u8
}

/// Stack byte `off` above the entry pointer, as an absolute address.
pub fn stack_slot(sp: u8, off: u8) -> usize {
    0x0100 + usize::from(sp.wrapping_add(off))
}

/// Plant the window in the producer's fixed order: fill, scalars, indexed cells,
/// stream bytes, stack top. The order *is* part of the law — cells and stream
/// bytes are planted **after** the scalars, so an aliasing index plants its value
/// on top of the scalar cell it wraps onto, which is how "writing `$43,x` writes
/// the scalar itself" becomes an executable grid point instead of an excluded one.
pub fn plant(ctx: &Ctx) -> Mem {
    plant_at(ctx, false)
}

/// [`plant`] with the **effective**-address cell rule, i.e. the live channel's
/// caliber: the collector plants and reads `$43,x` at its wrapped address, so a
/// replay of a live row has to plant there too. On the three shipped tapes the two
/// rules agree at every cell (`head.sum.cvEffNe16 = 0`), so today this differs from
/// [`plant`] only on grid points with a large index — which is exactly where the
/// two calibres must not be silently interchanged.
pub fn plant_eff(ctx: &Ctx) -> Mem {
    plant_at(ctx, true)
}

fn plant_at(ctx: &Ctx, wrap43: bool) -> Mem {
    let mut mem = Mem::new();
    let mut seed = ctx.seed;
    for (i, cell) in mem.ram.iter_mut().enumerate() {
        *cell = if ctx.flag & FLAG_PAT != 0 {
            win_pat(i)
        } else {
            (mulberry32_next(&mut seed) >> 24) as u8
        };
    }
    for (i, cell) in SCALAR_CELLS.iter().enumerate() {
        let v = match i {
            0 => ctx.x11,
            1 => ctx.x12,
            2 => ctx.f0f,
            3 => ctx.p29,
            4 => ctx.p2a,
            5 => ctx.p2b,
            _ => ctx.p2c,
        };
        mem.ram[usize::from(*cell)] = v;
    }
    if ctx.flag & FLAG_CELLS != 0 {
        for i in 0..CV_SLOTS.len() {
            let a = usize::from(if wrap43 {
                cv_eff(ctx, i)
            } else {
                cv_addr(ctx, i)
            });
            assert!(a < WIN_N, "cell {i} plants outside the window at ${a:04x}");
            mem.ram[a] = ctx.cv[i];
        }
    }
    if ctx.flag & FLAG_STREAM != 0 {
        let base = usize::from(ctx.stream_addr());
        assert!(
            base + 2 < WIN_N,
            "stream address ${base:04x} is not inside the planted window, so the three \
             stream bytes cannot come from the cartridge viewport either"
        );
        for (j, v) in ctx.stream.iter().enumerate() {
            mem.ram[base + j] = *v;
        }
    }
    if let Some(stk) = ctx.stk {
        mem.ram[stack_slot(ctx.sp, 1)] = stk[0];
        mem.ram[stack_slot(ctx.sp, 2)] = stk[1];
    }
    mem
}

/// One store: address and written value, in execution order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Store {
    /// Effective address written.
    pub ea: u16,
    /// Value written.
    pub dv: u8,
}

/// What one member run leaves behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Out {
    /// Instructions executed.
    pub steps: u8,
    /// Exit status (bit 5 set, as both the reference machine and a real 6502 read it).
    pub status: u8,
    /// Exit stack pointer.
    pub sp: u8,
    /// `A` on exit — the advance value handed to `$B139`.
    pub adv: u8,
    /// Where control left the member: `$B139`, or the popped return address `+1`.
    pub xtgt: u16,
    /// `$29:$2C` read back on exit (after any store of this very run).
    pub cells: [u8; 4],
    /// Stores in execution order, before same-address merging.
    pub stores: Vec<Store>,
    /// Stores after merging, which is what the code word encodes.
    pub merged: Vec<Store>,
    /// RAM addresses whose value changed, ascending.
    pub face: Vec<u16>,
}

/// Flags, bit-exact against the reference interpreter (`core/cpu/mos6502.js`),
/// including the `V` formulas for `ADC`/`SBC` and the accumulator-first order of
/// `SBC`'s overflow term.
#[derive(Clone, Copy, Debug)]
struct Flags {
    a: u8,
    x: u8,
    y: u8,
    c: bool,
    v: bool,
    z: bool,
    n: bool,
    other: u8,
}

impl Flags {
    fn of(st: u8, a: u8, x: u8, y: u8) -> Flags {
        Flags {
            a,
            x,
            y,
            c: st & 1 != 0,
            v: st & 0x40 != 0,
            z: st & 2 != 0,
            n: st & 0x80 != 0,
            other: st & 0x3c,
        }
    }

    fn status(&self) -> u8 {
        0x20 | self.other
            | u8::from(self.v) << 6
            | u8::from(self.n) << 7
            | u8::from(self.z) << 1
            | u8::from(self.c)
    }

    fn sz(&mut self, v: u8) {
        self.z = v == 0;
        self.n = v & 0x80 != 0;
    }

    fn lda(&mut self, v: u8) {
        self.a = v;
        self.sz(v);
    }

    fn ldx(&mut self, v: u8) {
        self.x = v;
        self.sz(v);
    }

    fn ldy(&mut self, v: u8) {
        self.y = v;
        self.sz(v);
    }

    fn eor(&mut self, m: u8) {
        self.a ^= m;
        let a = self.a;
        self.sz(a);
    }

    fn adc(&mut self, m: u8) {
        let a0 = self.a;
        let sum = u16::from(a0) + u16::from(m) + u16::from(self.c);
        let r = sum as u8;
        self.v = ((!(a0 ^ m) & (a0 ^ r)) & 0x80) != 0;
        self.c = sum > 0xff;
        self.a = r;
        self.sz(r);
    }

    fn sbc(&mut self, m: u8) {
        let a0 = self.a;
        let neg = !m;
        let sum = u16::from(a0) + u16::from(neg) + u16::from(self.c);
        let r = sum as u8;
        self.v = (((a0 ^ m) & (a0 ^ r)) & 0x80) != 0;
        self.c = sum > 0xff;
        self.a = r;
        self.sz(r);
    }

    fn iny(&mut self) {
        self.y = self.y.wrapping_add(1);
        let y = self.y;
        self.sz(y);
    }
}

/// The machine state a member run mutates.
struct Machine<'a> {
    mem: Mem,
    rom: &'a Rom,
    pg: [u8; 4],
    f: Flags,
    sp: u8,
    steps: u8,
    stores: Vec<Store>,
}

impl<'a> Machine<'a> {
    /// A read: `$0000..$07FF` is the planted window, `$8000..$FFFF` the cartridge
    /// viewport under this point's mapping. Anything else is outside the declared
    /// read set and panics — a silently widening read set is exactly what the
    /// `JUNK` layers exist to catch.
    fn rd(&self, a: u16) -> u8 {
        // `a` is already 16-bit: every address the members form comes out of a
        // `wrapping_add`, so the 6502's page crossing is decided there and not here.
        if usize::from(a) < WIN_N {
            self.mem.rd(a)
        } else if a >= 0x8000 {
            self.rom.read(a, &self.pg)
        } else {
            panic!("model read ${a:04x} is in neither the RAM window nor the cartridge viewport")
        }
    }

    /// `($29),Y`.
    fn rd_ptr(&self, y: u16) -> u8 {
        let ptr = u16::from(self.mem.rd(0x29)) | (u16::from(self.mem.rd(0x2a)) << 8);
        self.rd(ptr.wrapping_add(y))
    }

    fn put(&mut self, ea: u16, dv: u8) {
        assert!(
            self.stores.len() < MAX_STORES,
            "more than {MAX_STORES} stores in one member run"
        );
        self.stores.push(Store { ea, dv });
        let a = usize::from(ea);
        assert!(a < WIN_N, "store to ${ea:04x} leaves the planted window");
        self.mem.ram[a] = dv;
    }

    /// Zero-page indexed address: wraps inside page 0.
    fn zp_x(&self, z: u8) -> u16 {
        u16::from(z.wrapping_add(self.f.x))
    }

    fn step(&mut self) {
        self.steps += 1;
    }
}

/// What a store does **not** depend on: the member's own store law, computed from
/// the planted memory alone and *not* from a run. The golden's `G4` gate applies
/// the same formulas to the machine's records; keeping them here as a function of
/// memory means this crate can re-derive them without going through [`run`] at all.
pub fn store_law(m: Member, mem: &Mem) -> Vec<Store> {
    let rd = |a: u16| mem.rd(a);
    let x11 = rd(0x11);
    let x12 = rd(0x12);
    let ptr = u16::from(rd(0x29)) | (u16::from(rd(0x2a)) << 8);
    match m {
        Member::K0 => Vec::new(),
        Member::K5 => {
            let a = rd(ptr) ^ rd(0x0063 + u16::from(x11)) ^ rd(0x0063 + u16::from(x12));
            let y = eor_sign_leg(a);
            vec![Store {
                ea: zp_alias(x11),
                dv: rd(ptr.wrapping_add(u16::from(y))),
            }]
        }
        Member::K6 => vec![Store {
            ea: zp_alias(x11),
            dv: rd(ptr.wrapping_add(1)),
        }],
        Member::K12 => vec![Store {
            ea: 0x030f + u16::from(x11),
            dv: sign_value(rd(0x0f), false),
        }],
        Member::K13 => vec![Store {
            ea: 0x030f + u16::from(x11),
            dv: sign_value(rd(0x0f), true),
        }],
        Member::K14 => {
            let v = if no_borrow16(mem) { 0xc0 } else { 0x40 };
            vec![
                Store { ea: 0x2b, dv: v },
                Store {
                    ea: 0x030f + u16::from(x11),
                    dv: v,
                },
            ]
        }
        Member::K15 => {
            let ea = (0x0043 + u16::from(x12)) & 0x00ff;
            if rd(ea) & 0x80 == 0 {
                Vec::new()
            } else {
                vec![Store {
                    ea,
                    dv: rd(ptr.wrapping_add(1)),
                }]
            }
        }
        Member::K16 => {
            let ea = 0x030f + u16::from(x12);
            vec![Store {
                ea,
                dv: rd(ea).wrapping_add(0x80),
            }]
        }
    }
}

/// `k5`'s branch: the XOR's sign decides which stream byte the member reads next,
/// because the taken leg leaves `Y` at 1 and the falling-through leg increments it.
pub fn eor_sign_leg(xored: u8) -> u8 {
    if xored & 0x80 != 0 {
        1
    } else {
        2
    }
}

/// `k12` writes `$40` when `$0F` is positive and `$C0` when negative; `k13` is the
/// mirror. `NEG` selects `k13`.
///
/// The direction comes from where `ldy #$c0` sits: it is the instruction *after*
/// `bpl`/`bmi`, so it runs on the leg the branch does not take.
pub fn sign_value(f0f: u8, neg: bool) -> u8 {
    let hi = f0f & 0x80 != 0;
    let c0 = if neg { !hi } else { hi };
    if c0 {
        0xc0
    } else {
        0x40
    }
}

/// `k14`'s predicate: `$0080:$0077` indexed by `$12` minus the same shape indexed
/// by `$11`, executed as `SEC` followed by two `SBC`s — so it is a plain unsigned
/// 16-bit compare, and "no borrow" means "greater or equal".
pub fn no_borrow16(mem: &Mem) -> bool {
    let x = mem.rd(0x12);
    let y = mem.rd(0x11);
    let lo_x = mem.rd(0x0077 + u16::from(x));
    let hi_x = mem.rd(0x0080 + u16::from(x));
    let lo_y = mem.rd(0x0077 + u16::from(y));
    let hi_y = mem.rd(0x0080 + u16::from(y));
    let a = u16::from(lo_x) | (u16::from(hi_x) << 8);
    let b = u16::from(lo_y) | (u16::from(hi_y) << 8);
    a >= b
}

/// Run one member. The transcription is one statement per 6502 instruction, in
/// execution order, including the two legs that *skip* an instruction (which is
/// why `steps` is not constant per member) and `k13`'s fall-through into `k12`'s
/// public tail at [`PUBLIC_TAIL`].
pub fn run(ctx: &Ctx, mem: Mem, rom: &Rom) -> Out {
    let base = mem.ram.clone();
    let mut m = Machine {
        mem,
        rom,
        pg: ctx.pg,
        f: Flags::of(ctx.st, ctx.a, ctx.x, ctx.y),
        sp: ctx.sp,
        steps: 0,
        stores: Vec::new(),
    };
    let mut xtgt = ADVANCE;
    match ctx.m {
        Member::K0 => {
            // $AE9D rts — the stream's only terminator: pop, `+1`, `sp + 2`.
            let lo = u16::from(m.mem.rd(stack_slot(m.sp, 1) as u16));
            let hi = u16::from(m.mem.rd(stack_slot(m.sp, 2) as u16));
            let popped = lo | (hi << 8);
            m.sp = m.sp.wrapping_add(2);
            m.step();
            xtgt = popped.wrapping_add(1);
        }
        Member::K5 => {
            m.f.ldy(0x00);
            m.step();
            m.f.lda(m.rd_ptr(0));
            m.step();
            m.f.ldy(0x01);
            m.step();
            m.f.ldx(m.mem.rd(0x11));
            m.step();
            let a = m.rd(0x0063 + u16::from(m.f.x));
            m.f.eor(a);
            m.step();
            m.f.ldx(m.mem.rd(0x12));
            m.step();
            let a = m.rd(0x0063 + u16::from(m.f.x));
            m.f.eor(a);
            m.step();
            m.step(); // $AFA7 bmi: both legs execute the branch itself
            if !m.f.n {
                m.f.iny();
                m.step();
            }
            let y = m.f.y;
            m.f.lda(m.rd_ptr(u16::from(y)));
            m.step();
            m.f.ldx(m.mem.rd(0x11));
            m.step();
            let ea = m.zp_x(0x43);
            let dv = m.f.a;
            m.put(ea, dv);
            m.step();
            m.f.lda(0x03);
            m.step();
        }
        Member::K6 => {
            m.f.ldy(0x01);
            m.step();
            let y = m.f.y;
            m.f.lda(m.rd_ptr(u16::from(y)));
            m.step();
            m.f.ldx(m.mem.rd(0x11));
            m.step();
            let ea = m.zp_x(0x43);
            let dv = m.f.a;
            m.put(ea, dv);
            m.step();
            m.f.lda(0x02);
            m.step();
        }
        Member::K12 | Member::K13 => {
            let neg = ctx.m == Member::K13;
            m.f.ldy(0x40);
            m.step();
            let v = m.mem.rd(0x0f);
            m.f.lda(v);
            m.step();
            m.step(); // the branch itself: `bpl` for k12, `bmi` for k13
                      // `ldy #$c0` sits *after* the branch, so it runs on the leg the branch
                      // does **not** take: k12 loads $C0 when the sign bit is set, k13 when it
                      // is clear. Getting this backwards is a one-bit error that flips half the
                      // grid's write values, and the machine catches it.
            if m.f.n != neg {
                m.f.ldy(0xc0);
                m.step();
                if neg {
                    // k13's own leg leaves the tail by `jmp $B0B3`; k12 falls through
                    // into it and so executes no extra instruction here.
                    m.step();
                }
            }
            // $B0B3 public tail
            m.f.lda(m.f.y);
            m.step();
            m.f.ldx(m.mem.rd(0x11));
            m.step();
            let ea = 0x030f + u16::from(m.f.x);
            let dv = m.f.a;
            m.put(ea, dv);
            m.step();
            m.f.lda(0x01);
            m.step();
        }
        Member::K14 => {
            m.f.ldx(m.mem.rd(0x12));
            m.step();
            m.f.ldy(m.mem.rd(0x11));
            m.step();
            m.f.lda(0x40);
            m.step();
            m.put(0x2b, m.f.a);
            m.step();
            let v = m.rd(0x0077 + u16::from(m.f.x));
            m.f.lda(v);
            m.step();
            m.f.c = true;
            m.step();
            let v = m.rd(0x0077 + u16::from(m.f.y));
            m.f.sbc(v);
            m.step();
            let v = m.rd(0x0080 + u16::from(m.f.x));
            m.f.lda(v);
            m.step();
            let v = m.rd(0x0080 + u16::from(m.f.y));
            m.f.sbc(v);
            m.step();
            m.step(); // $B0DE bcc: taken when C = 0, i.e. a borrow happened
            if m.f.c {
                m.f.lda(0xc0);
                m.step();
                m.put(0x2b, m.f.a);
                m.step();
            }
            m.f.lda(m.mem.rd(0x2b));
            m.step();
            let ea = 0x030f + u16::from(m.f.y);
            let dv = m.f.a;
            m.put(ea, dv);
            m.step();
            m.f.lda(0x01);
            m.step();
        }
        Member::K15 => {
            m.f.ldx(m.mem.rd(0x12));
            m.step();
            let ea = m.zp_x(0x43);
            let v = m.rd(ea);
            m.f.lda(v);
            m.step();
            m.step(); // $B0F2 bpl: positive means "leave the cell alone"
            if m.f.n {
                m.f.ldy(0x01);
                m.step();
                let y = m.f.y;
                let dv = m.rd_ptr(u16::from(y));
                m.f.lda(dv);
                m.step();
                m.put(ea, m.f.a);
                m.step();
            }
            m.f.lda(0x02);
            m.step();
        }
        Member::K16 => {
            m.f.ldx(m.mem.rd(0x12));
            m.step();
            let ea = 0x030f + u16::from(m.f.x);
            let v = m.rd(ea);
            m.f.lda(v);
            m.step();
            m.f.c = false;
            m.step();
            m.f.adc(0x80);
            m.step();
            m.put(ea, m.f.a);
            m.step();
            m.f.lda(0x01);
            m.step();
        }
    }
    if ctx.m != Member::K0 {
        // `jmp $B139`: the machine counts the instruction that leaves the window as
        // an executed step, and so does the producer's model — dropping it makes
        // *every* point of the seven jumping members one step short.
        m.step();
    }
    debug_assert!(
        ctx.m == Member::K0 || xtgt == ADVANCE,
        "every member but k0 leaves through the advance tail"
    );
    let stores = std::mem::take(&mut m.stores);
    let merged = merge_stores(&stores).expect("merged store count");
    let face: Vec<u16> = (0..WIN_N)
        .filter(|i| m.mem.ram[*i] != base[*i])
        .map(|i| i as u16)
        .collect();
    assert!(
        face.len() <= FACE_SLOTS,
        "the write face has {} addresses, more than the {FACE_SLOTS} the code word encodes",
        face.len()
    );
    Out {
        steps: m.steps,
        status: m.f.status(),
        sp: m.sp,
        adv: m.f.a,
        xtgt,
        cells: [
            m.mem.rd(0x29),
            m.mem.rd(0x2a),
            m.mem.rd(0x2b),
            m.mem.rd(0x2c),
        ],
        stores,
        merged,
        face,
    }
}

/// Merge same-address stores, keeping first-appearance order and the last value —
/// which is what makes "`$2B` written twice" and "written once" the same code word
/// (`G11`'s `storeMerge` witness) while a *different* second value still shows.
pub fn merge_stores(stores: &[Store]) -> Result<Vec<Store>, usize> {
    let mut out: Vec<Store> = Vec::new();
    for st in stores {
        match out.iter_mut().find(|s| s.ea == st.ea) {
            Some(s) => s.dv = st.dv,
            None => out.push(*st),
        }
    }
    if out.len() > MERGED_MAX {
        return Err(out.len());
    }
    Ok(out)
}

/// The golden's fixed-width code word for one run (`head.enc.codeFields`).
pub fn code(m: Member, o: &Out) -> String {
    let mut s = String::new();
    push(&mut s, u32::from(m.cls()), 2);
    push(&mut s, u32::from(o.steps), 2);
    push(&mut s, u32::from(o.status), 2);
    push(&mut s, u32::from(o.sp), 2);
    push(&mut s, u32::from(o.adv), 2);
    push(&mut s, u32::from(o.xtgt), 4);
    for c in &o.cells {
        push(&mut s, u32::from(*c), 2);
    }
    for i in 0..2 {
        match o.merged.get(i) {
            Some(st) => {
                push(&mut s, u32::from(st.ea), 4);
                push(&mut s, u32::from(st.dv), 2);
            }
            // An unused slot pads *both* fields; dropping the value pad is a 6
            // character shortfall that would show up as "every point mismatched".
            None => s.push_str("ffffff"),
        }
    }
    s.push('|');
    for i in 0..FACE_SLOTS {
        match o.face.get(i) {
            Some(a) => push(&mut s, u32::from(*a), 4),
            None => s.push_str("ffff"),
        }
    }
    s
}

/// Width of [`code`]'s output (`head.enc.codeW`).
pub const CODE_W: usize = 47;

fn push(s: &mut String, v: u32, w: usize) {
    for i in (0..w).rev() {
        let digit = (v >> (4 * i)) & 0xf;
        s.push(char::from_digit(digit, 16).expect("hex digit"));
    }
}

/// The five `$43,x` zero-page wrap indices the grid sweeps, and the cell each one
/// lands on — `G11`'s alias witnesses (`$CC → $0F`, `$CD → $10`, …).
pub fn zp_alias(x: u8) -> u16 {
    u16::from(0x43u8.wrapping_add(x))
}
