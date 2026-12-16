//! Machine-level law of the record-stream *advance tail* `$B139` and the two
//! flag stubs behind it — the tenth channel, machine-level only.
//!
//! **No `R-*` name appears in this file, and none should be added.** The tail is
//! record-stream plumbing: it moves a 16-bit stream pointer by one byte count and
//! re-dispatches through the attribute-vector table that [`crate::rowinterp`]
//! already covers from the other side. What a record row *is*, which entity a row
//! names and who chooses the advance value all stay unevidenced, so nothing here
//! may be quoted as a game rule and nothing here reaches [`crate::Game::tick`].
//!
//! One hop (`Unit::Hop`) is deliberately *two* discontiguous spans, because that
//! is what the machine runs between the two observable events:
//!
//! ```text
//! $B139 clc / adc $29 / sta $29 / lda $2a / adc #$00 / sta $2a / jmp $AE66
//! $AE66 ldy #$00 / lda ($29),Y / asl / tay / lda $AE79,Y / sta $2B
//!       lda $AE7A,Y / sta $2C / jmpi ($2B)          <- the hop ends here
//! ```
//!
//! and the two stubs are `$B147` (`clc`/`rts`) and `$B149` (`sec`/`rts`), which
//! have **no literal `jsr`/`jmp` target anywhere in the PRG** yet are entered
//! hundreds of times on a real tape — see the golden's `G14` gate and §4 of the
//! P5c12 evidence: "0 literal sites" is a statement about the disassembly, not
//! about reachability.
//!
//! The law itself is short enough to state exactly, which is the point of this
//! channel:
//! * the pointer advance is `post = pre + adv` with `CLC`, the high byte taking
//!   *only* the low byte's carry, and no clamping at 16 bits;
//! * the re-dispatch index is `(head << 1) & $FF` into an 18-entry little-endian
//!   table at `$AE79`; a head byte `>= 18` walks off the table into ROM code bytes,
//!   a band the *grid* sweeps but the tapes never showed — every one of the 1701
//!   observed hops had its head inside the table, because the earlier "94/210
//!   off-table" reading was an erased-memory artifact of the collector (§5 of the
//!   P5c12 evidence);
//! * the row head byte's bit 7 survives nowhere except as the carry the `ASL`
//!   leaves behind, because `ASL` folds the index into 8-bit `Y`;
//! * the exit flags are computed by the last flag-setting instruction of the hop,
//!   so they do not depend on the entry status at all (only `I`/`D`/`B`/`U` pass
//!   through).
//!
//! Deliberately *not* modelled here: the decimal mode. With `D = 1` the reference
//! interpreter takes a decimal path through `$B13A adc $29`, but a real 6502 on an
//! invalid BCD byte is undefined, so an interpreter's decimal read is not hardware
//! evidence — [`Ctx::entry_decimal`] marks such a context and [`run`] refuses to
//! score it rather than inventing a rule.

use std::collections::BTreeMap;

use crate::postgate::mulberry32_next;

/// Hop entry: the advance tail's first instruction.
pub const TAIL: u16 = 0xb139;
/// Exclusive end of the tail span (also the `clc` stub's entry).
pub const TAIL_HI: u16 = 0xb147;
/// Re-dispatch head entry, reached by `$B144`'s `jmp`.
pub const DISP: u16 = 0xae66;
/// The `jmpi ($002B)` that ends a hop.
pub const JMPI: u16 = 0xae76;
/// Exclusive end of the re-dispatch span (and of the `sec` stub's span).
pub const DISP_HI: u16 = 0xae77;
/// `clc`/`rts` stub.
pub const ST1: u16 = 0xb147;
/// Exclusive end of the `clc` stub's span.
pub const ST1_HI: u16 = 0xb149;
/// `sec`/`rts` stub.
pub const ST2: u16 = 0xb149;
/// Exclusive end of the `sec` stub's span.
pub const ST2_HI: u16 = 0xb14b;
/// Attribute-vector table base (18 entries, 2 bytes each, little endian).
pub const TBL: u16 = 0xae79;
/// Attribute-vector table length, in entries.
pub const TBL_N: u8 = 18;
/// The only RAM window this channel plants and reads.
pub const WIN_N: usize = 0x800;
/// Entry status the producer plants when a layer does not sweep one.
pub const STATUS0: u8 = 0x24;
/// Entry stack pointer the producer plants when a layer does not sweep one.
pub const SP0: u8 = 0xfd;
/// Default junk-stream seed (`head.consts.seed0`).
pub const SEED0: u32 = 0x5e_ed0b;
/// Literal `jmp $B139` sites in the PRG (`head.sites`).
pub const SITE_COUNT: usize = 20;
/// How many of those take `adv` from an `lda #adv` immediate.
pub const SITE_IMM: usize = 17;
/// How many take `adv` from the stream itself via `lda ($29),Y`.
pub const SITE_STREAM: usize = 3;

/// Which of the three units one golden point runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// `$B139..$B146` plus `$AE66..$AE76`, ending at the `jmpi`.
    Hop,
    /// `$B147` `clc`/`rts`.
    St1,
    /// `$B149` `sec`/`rts`.
    St2,
}

impl Unit {
    /// The golden's two-character unit class (`CLS`).
    pub fn cls(self) -> u8 {
        match self {
            Unit::Hop => 0,
            Unit::St1 => 1,
            Unit::St2 => 2,
        }
    }

    /// Inverse of [`Unit::cls`], fatal on anything the golden does not define.
    pub fn from_cls(v: u8) -> Unit {
        match v {
            0 => Unit::Hop,
            1 => Unit::St1,
            2 => Unit::St2,
            other => panic!("unit class {other} is not one of hop/st1/st2"),
        }
    }
}

/// One golden point: the planted context, before any memory exists.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    /// Which unit to run.
    pub u: Unit,
    /// `A` at entry — the advance value for a hop, ignored by the stubs.
    pub a: u8,
    /// `$29` to plant, or `None` to leave the window fill in place.
    pub p29: Option<u8>,
    /// `$2A` to plant.
    pub p2a: Option<u8>,
    /// Entry status. `D = 1` makes the whole point undecidable.
    pub st: u8,
    /// Entry stack pointer.
    pub sp: u8,
    /// Junk-stream seed; every point starts its own stream.
    pub seed: u32,
    /// Use the deterministic window style instead of the junk stream.
    pub pat: bool,
    /// Row head byte to plant (at [`Ctx::haddr`], or at the pointer this context
    /// advances to when no address is given).
    pub head: Option<u8>,
    /// Explicit planting address for [`Ctx::head`].
    pub haddr: Option<u16>,
    /// Attribute-table overlay: `(index, low byte, high byte)`, live for one run.
    pub ovl: Option<(u8, u8, u8)>,
    /// Two bytes to plant at the stack top, for the stubs' `rts`.
    pub stk: Option<[u8; 2]>,
}

impl Default for Ctx {
    fn default() -> Ctx {
        Ctx {
            u: Unit::Hop,
            a: 0,
            p29: None,
            p2a: None,
            st: STATUS0,
            sp: SP0,
            seed: SEED0,
            pat: false,
            head: None,
            haddr: None,
            ovl: None,
            stk: None,
        }
    }
}

impl Ctx {
    /// Whether this point falls in the undecidable decimal-mode band.
    pub fn entry_decimal(&self) -> bool {
        self.st & 0x08 != 0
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
}

/// The first logical address this crate refuses to read out of the committed
/// viewport.
///
/// The viewport is listed with `flat(a) = a`: byte `$8000` first, `$FFFF` last.
/// That is the cartridge **file** order, and it agrees with what the reference
/// machine could see exactly where the file order and the recorded window mapping
/// agree, which is `$8000..$BFFF` (windows 0/1 = banks 4/5 of the published PRG
/// image, `8192/8192` byte matches each). Above `$BFFF` they do not: the
/// viewport's upper half is byte-for-byte banks 6/7, while the golden's own
/// `head.consts.pg0` = `4,5,14,15` puts banks 14/15 behind those windows, and
/// those banks match the committed bytes only `110/8192` and `107/8192` times.
/// That is not a third opinion about the mapping: the golden's own `pg0` and the
/// emulator's reset logic for this ROM's header (`prg16 = 8`, so the fixed pair
/// resets to the last 16 KiB = banks 14/15) agree with each other, and the bytes are
/// the statement that does not fit — the segment was listed by iterating the raw
/// cartridge image at the logical address instead of through the mapping the same
/// file describes.
///
/// A read at `$C000` and above would therefore return a plausible byte off a bank the
/// reference machine never had, so [`Rom::read`] refuses. It also does **not**
/// substitute banks 14/15 from the published image: that would make this crate the
/// author of a golden's ROM content. The gap and its exit are registered as
/// [`crate::golden_audit::ROM_VIEWPORT_ROWS`] row `V-1`, and `tests/prg_mapping.rs`
/// measures every count named above and witnesses the refusal from both readers.
pub const ROM_UPPER_REFUSAL: u16 = 0xC000;

/// ROM viewport `$8000..$FFFF` (`head.raw` of the grid golden).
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

    /// One ROM read, with the point's table overlay applied on top. The overlay
    /// is what lets the golden cover a real table entry (the `H-OVL` layer)
    /// without rewriting the committed ROM image.
    ///
    /// An address at or above [`ROM_UPPER_REFUSAL`] is refused rather than
    /// answered from the viewport's upper half; see that constant. Every point of
    /// the committed golden reads inside `$8000..$BFFF`, so the refusal is closed
    /// for the goldens in `tapes/` and only becomes reachable if a future tape
    /// moves a stream pointer or a dispatch target above `$BFFF`.
    pub fn read(&self, a: u16, ov: &BTreeMap<u16, u8>) -> u8 {
        if let Some(v) = ov.get(&a) {
            return *v;
        }
        assert!(
            a < ROM_UPPER_REFUSAL,
            "model read at ${a:04x} is inside the viewport's upper half, which the golden lists \
             in cartridge-file order rather than under its own recorded mapping (V-1)"
        );
        let off = usize::from(a)
            .checked_sub(0x8000)
            .unwrap_or_else(|| panic!("model read below the ROM viewport: ${a:04x}"));
        *self
            .bytes
            .get(off)
            .unwrap_or_else(|| panic!("model read past the committed ROM window: ${a:04x}"))
    }
}

/// The window style the producer plants when a layer asks for a pattern.
pub fn win_pat(i: usize) -> u8 {
    (2 * (i & 0x3f)) as u8
}

/// Plant the window exactly in the producer's fixed order: fill, `$29`/`$2A`,
/// stack, row head, table overlay. The order is part of the law — planting
/// `$29`/`$2A` *after* the fill is what lets a hop read back the byte it just
/// wrote (the `H-ALIAS` witnesses).
pub fn plant(ctx: &Ctx) -> (Mem, BTreeMap<u16, u8>) {
    let mut mem = Mem::new();
    let mut seed = ctx.seed;
    for (i, cell) in mem.ram.iter_mut().enumerate() {
        *cell = if ctx.pat {
            win_pat(i)
        } else {
            (mulberry32_next(&mut seed) >> 24) as u8
        };
    }
    if let Some(v) = ctx.p29 {
        mem.ram[0x29] = v;
    }
    if let Some(v) = ctx.p2a {
        mem.ram[0x2a] = v;
    }
    if let Some(stk) = ctx.stk {
        mem.ram[stack_slot(ctx.sp, 1)] = stk[0];
        mem.ram[stack_slot(ctx.sp, 2)] = stk[1];
    }
    let mut ov: BTreeMap<u16, u8> = BTreeMap::new();
    if let Some(head) = ctx.head {
        let ha = match ctx.haddr {
            Some(a) => a,
            None => {
                let (lo, hi, _, _) = advance(ctx.a, mem.ram[0x29], mem.ram[0x2a]);
                u16::from(lo) | (u16::from(hi) << 8)
            }
        };
        assert!(
            usize::from(ha) < WIN_N,
            "planted head address ${ha:04x} is outside the planted window"
        );
        mem.ram[usize::from(ha)] = head;
    }
    if let Some((idx, lo, hi)) = ctx.ovl {
        let base = TBL + 2 * u16::from(idx);
        ov.insert(base, lo);
        ov.insert(base + 1, hi);
    }
    (mem, ov)
}

/// The advance law, on its own: `post = pre + adv` from a cleared carry, the high
/// byte taking only the low byte's carry. `cross` is the page-cross witness flag
/// and `wrap` the 16-bit overflow, which the routine does **not** clamp.
pub fn advance(a: u8, p29: u8, p2a: u8) -> (u8, u8, bool, bool) {
    let sum = u16::from(a) + u16::from(p29);
    let lo = sum as u8;
    let hi_sum = u16::from(p2a) + ((sum >> 8) & 1);
    (lo, hi_sum as u8, sum > 0xff, hi_sum > 0xff)
}

/// What one unit leaves behind. Fields a unit does not produce are `None` rather
/// than zero, so a missing field cannot be mistaken for a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Out {
    /// Instructions executed inside the unit's span.
    pub steps: u8,
    /// Hop only: the address the `jmpi` left the CPU at.
    pub disp: Option<u16>,
    /// Stub only: the popped return address plus one.
    pub post_target: Option<u16>,
    /// `$29` on exit.
    pub pc29: u8,
    /// `$2A` on exit.
    pub pc2a: u8,
    /// Hop only: the row head byte the hop actually read.
    pub head: Option<u8>,
    /// Hop only: the table entry's low byte it read.
    pub tlo: Option<u8>,
    /// Hop only: the table entry's high byte it read.
    pub thi: Option<u8>,
    /// Exit status.
    pub status: u8,
    /// Exit stack pointer.
    pub sp: u8,
    /// Written RAM addresses, ascending.
    pub face: Vec<u16>,
}

/// Flags for the hand-transcribed instructions, kept bit-exact.
#[derive(Clone, Copy, Debug)]
struct Flags {
    a: u8,
    c: bool,
    v: bool,
    z: bool,
    n: bool,
    other: u8,
}

impl Flags {
    fn of(st: u8) -> Flags {
        Flags {
            a: 0,
            c: st & 1 != 0,
            v: st & 0x40 != 0,
            z: st & 2 != 0,
            n: st & 0x80 != 0,
            other: st & 0x3c,
        }
    }

    fn status(&self) -> u8 {
        self.other
            | u8::from(self.v) << 6
            | u8::from(self.z) << 1
            | u8::from(self.c)
            | u8::from(self.n) << 7
    }

    fn sz(&mut self, v: u8) {
        self.z = v == 0;
        self.n = v & 0x80 != 0;
    }

    fn lda(&mut self, v: u8) {
        self.a = v;
        self.sz(self.a);
    }

    fn adc(&mut self, m: u8) {
        let sum = u16::from(self.a) + u16::from(m) + u16::from(self.c);
        self.v = ((!(self.a ^ m) & (self.a ^ sum as u8)) & 0x80) != 0;
        self.c = sum > 0xff;
        self.lda(sum as u8);
    }
}

/// Plant, then run one point. Panics when the model would have to read outside
/// the declared read set, or when the entry asks for decimal mode — the caller is
/// expected to screen both out first (see [`advance`] and [`Ctx::entry_decimal`]).
pub fn run(ctx: &Ctx, rom: &Rom) -> Out {
    assert!(
        !ctx.entry_decimal(),
        "entry D = 1 is the undecidable decimal band; the caller must not score it"
    );
    let (mut mem, ov) = plant(ctx);
    match ctx.u {
        Unit::Hop => hop(ctx, &mut mem, rom, &ov),
        Unit::St1 | Unit::St2 => stub(ctx, &mem, ctx.u == Unit::St2),
    }
}

/// One hop, one instruction per line. The read set is `($29, $2A, mem[post],
/// ROM)` and the write set is `{$29, $2A, $2B, $2C}` — `G6`/`G7` on the producer
/// side and [`crate::advtail_grid`] here are what keep that claim honest.
pub fn hop(ctx: &Ctx, mem: &mut Mem, rom: &Rom, ov: &BTreeMap<u16, u8>) -> Out {
    let base = mem.ram.clone();
    let mut f = Flags::of(ctx.st);
    // `A` at entry is the advance value the caller loaded (`lda #adv` or
    // `lda ($29),Y` at one of the 20 sites). Setting a register does not touch
    // the flags, so this happens before `clc` and leaves N/Z/V/C as the entry
    // status had them — `G11` is what pins that the *flags* never come from here.
    f.a = ctx.a;
    let mut steps = 0u8;
    f.c = false;
    steps += 1; // $B139 clc
    f.adc(rd(mem, 0x29));
    steps += 1; // $B13A adc $29
    let lo = f.a;
    mem.ram[0x29] = lo;
    steps += 1; // $B13C sta $29
    f.lda(rd(mem, 0x2a));
    steps += 1; // $B13E lda $2a
    f.adc(0);
    steps += 1; // $B140 adc #$00
    let hi = f.a;
    mem.ram[0x2a] = hi;
    steps += 1; // $B142 sta $2a
    steps += 1; // $B144 jmp $AE66
    f.z = true;
    f.n = false;
    steps += 1; // $AE66 ldy #$00
                // One instruction, two address ranges: the grid plants its stream inside the
                // $0000-$07FF window, while on a real tape the stream pointer sits in the
                // cartridge window the whole time. A RAM-only read cannot replay a tape.
    let ptr = u16::from(lo) | (u16::from(hi) << 8);
    let head = if usize::from(ptr) < WIN_N {
        rd(mem, ptr)
    } else {
        rom.read(ptr, ov)
    };
    f.lda(head);
    steps += 1; // $AE68 lda ($29),Y
    f.c = f.a & 0x80 != 0;
    let shifted = f.a << 1;
    f.lda(shifted);
    steps += 1; // $AE6A asl
    let y = f.a;
    f.sz(y);
    steps += 1; // $AE6B tay
    let tlo = rom.read(TBL + u16::from(y), ov);
    f.lda(tlo);
    steps += 1; // $AE6C lda $AE79,Y
    mem.ram[0x2b] = f.a;
    steps += 1; // $AE6F sta $2B
    let thi = rom.read(TBL + 1 + u16::from(y), ov);
    f.lda(thi);
    steps += 1; // $AE71 lda $AE7A,Y
    mem.ram[0x2c] = f.a;
    steps += 1; // $AE74 sta $2C
    let disp = u16::from(mem.ram[0x2b]) | (u16::from(mem.ram[0x2c]) << 8);
    steps += 1; // $AE76 jmpi ($2B)
    Out {
        steps,
        disp: Some(disp),
        post_target: None,
        pc29: lo,
        pc2a: hi,
        head: Some(head),
        tlo: Some(tlo),
        thi: Some(thi),
        status: f.status(),
        sp: ctx.sp,
        face: face_of(&base, &mem.ram),
    }
}

/// One flag stub: `clc`/`rts` or `sec`/`rts`. The `rts` pops `sp+1` (low) and
/// `sp+2` (high) and leaves at `popped + 1`; nothing else is written.
pub fn stub(ctx: &Ctx, mem: &Mem, set_carry: bool) -> Out {
    let base = mem.ram.clone();
    let mut f = Flags::of(ctx.st);
    f.c = set_carry;
    let lo = stack_slot(ctx.sp, 1);
    let hi = stack_slot(ctx.sp, 2);
    let popped = u16::from(mem.ram[lo]) | (u16::from(mem.ram[hi]) << 8);
    Out {
        steps: 2,
        disp: None,
        post_target: Some(popped.wrapping_add(1)),
        pc29: mem.ram[0x29],
        pc2a: mem.ram[0x2a],
        head: None,
        tlo: None,
        thi: None,
        status: f.status(),
        sp: ctx.sp.wrapping_add(2),
        face: face_of(&base, &mem.ram),
    }
}

/// The page-one address an `rts` pops one byte from: `$0100 + ((sp + off) & $FF)`.
pub fn stack_slot(sp: u8, off: u8) -> usize {
    0x0100 + usize::from(sp.wrapping_add(off))
}

/// A read of the $0000-$07FF window. Anything above it is a cartridge read and
/// belongs to [`Rom::read`]; the hop's row-head read picks between the two.
fn rd(mem: &Mem, a: u16) -> u8 {
    mem.ram.get(usize::from(a)).copied().unwrap_or_else(|| {
        panic!("model read outside the declared RAM read set: ${a:04x} (only $0000-$07FF is RAM)")
    })
}

fn face_of(base: &[u8], now: &[u8]) -> Vec<u16> {
    base.iter()
        .zip(now.iter())
        .enumerate()
        .filter(|(_, (b, m))| b != m)
        .map(|(i, _)| i as u16)
        .collect()
}

/// The golden's per-point code word: the whole observable outcome, hex-packed.
/// Field offsets are widths **in characters** (`head.enc.codeFields`).
pub fn code(u: Unit, o: &Out) -> String {
    let mut s = String::new();
    push(&mut s, u32::from(u.cls()), 2);
    push(&mut s, u32::from(u16::from(o.steps)), 2);
    push(&mut s, u32::from(u16::from(o.status)), 2);
    push(&mut s, u32::from(u16::from(o.sp)), 2);
    match u {
        Unit::Hop => {
            push(&mut s, u32::from(u16::from(o.pc29)), 2);
            push(&mut s, u32::from(u16::from(o.pc2a)), 2);
            push(
                &mut s,
                u16::from(o.head.expect("a hop always reads a head byte")),
                2,
            );
            push(
                &mut s,
                u16::from(o.tlo.expect("a hop always reads a table byte")),
                2,
            );
            push(
                &mut s,
                u16::from(o.thi.expect("a hop always reads a table byte")),
                2,
            );
            push(&mut s, o.disp.expect("a hop always dispatches"), 4);
        }
        Unit::St1 | Unit::St2 => push(&mut s, o.post_target.expect("a stub always returns"), 4),
    }
    s.push('|');
    for i in 0..4 {
        match o.face.get(i) {
            Some(a) => push(&mut s, u32::from(*a), 4),
            None => s.push_str("ffff"),
        }
    }
    s
}

/// Width of [`code`]'s output per unit (`head.enc.codeW`).
pub fn code_width(u: Unit) -> usize {
    match u {
        Unit::Hop => 39,
        Unit::St1 | Unit::St2 => 29,
    }
}

fn push<V: Into<u32>>(s: &mut String, v: V, digits: usize) {
    let v: u32 = v.into();
    for i in (0..digits).rev() {
        let nib = (v >> (4 * i)) & 0xf;
        s.push(char::from_digit(nib, 16).expect("hex digit"));
    }
}
