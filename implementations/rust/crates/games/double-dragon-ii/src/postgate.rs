//! Machine-level law of the two stations that sit **after** the enable gate
//! `$B14B`, as re-implemented in plain Rust and diffed against
//! [`crate::postgate_grid`].
//!
//! **No `R-*` name belongs to anything in this file.** Both routines are still
//! machine plumbing: `slot_presence_mask_apply` (`$AD9B..$ADC5`) masks three bits
//! of `$04` per side, and `dual_slot_emit_stage` (`$ADC6..$AE20`) copies one
//! slot's triple into the emitter cells before handing control to the record-row
//! interpreter at `$AE21`. Who sets `$04`/`$05`, what the three bits mean in game
//! terms and what the emitted row is *for* are unevidenced (P5b34 §6.3, P5b33
//! §8.8), so this is filter-shaped machine semantics: it never reaches
//! [`crate::Game::tick`].
//!
//! The two laws, one statement per control-flow decision, in instruction order
//! (the order matters: the second head can read back what the first head just
//! wrote, see [`stage`]):
//!
//! ```text
//! presence($AD9B)                            stage($ADC6)
//! -----------------------------------------  ------------------------------------------
//! if $19 > 1  => leg1 skipped                x = $19: $23 = $43,x  $24 = $0063,x  $25 = $030F,x
//! if $03CC[$19] == $FF => leg1 skipped       x = $1A: $26 = $43,x  $27 = $0063,x  $28 = $030F,x
//! else $04 &= $94                            if $05 & 2 => $0E..$10 = $26,$27,$28
//! if $1A > 1  => leg2 skipped                                         $11 = $19  $12 = $1A  => Arm1
//! if $03CC[$1A] == $FF => leg2 skipped       else if $05 & 4 => $0E..$10 = $23,$24,$25
//! else $04 &= $62  (reads what leg1 wrote)                                            $11 = $1A  $12 = $19  => Arm2
//!                                            else Rts
//! ```
//!
//! Three things are worth stating explicitly because they are what a reader
//! would otherwise guess wrong:
//!
//! * the side gate is `lda #$01 / cmp $19 / bcc`, i.e. it masks **only for slot
//!   numbers `<= 1`** — the direction the idiom doc has backwards (P5c10 G3 lets
//!   the machine decide, and the idiom file is left untouched);
//! * `$94 & $62 == 0`, so when *both* legs run the byte is annihilated: the exit
//!   value is `0` whatever came in ([`annihilated`]);
//! * only `$43,x` is zero-page indexed and can wrap onto the six head cells (or
//!   onto `$04`/`$05`/`$19`/`$1A`); `$0063,x`, `$030F,x` and `$03CC,x` are
//!   absolute-indexed and cannot. Where the wrap happens the *second* head reads
//!   what the *first* head just stored, so the model must read after writing
//!   rather than treating `$43,x` as an entry constant.
//!
//! What this file deliberately does **not** model: the callee `$AE21` and the
//! record-row interpreter behind it, and whether arm 1 would still fall through
//! to arm 2 after the `jsr` returns — the channel's exit criterion is the
//! *first* exit from the span, so [`stage`] stops there as well.

/// Entry of the presence veto.
pub const PRESENCE_ENTRY: u16 = 0xad9b;
/// Low end of the presence span (inclusive).
pub const PRESENCE_SPAN_LO: u16 = 0xad9b;
/// High end of the presence span (exclusive).
pub const PRESENCE_SPAN_HI: u16 = 0xadc6;
/// The only exit of the presence veto (`rts @$ADC5`).
pub const PRESENCE_EXIT_RTS: u16 = 0xadc5;
/// Node addresses of the presence routine, in golden order (`head.nodesP`).
/// [`presence`] returns the subsequence its own decisions imply, so the reader
/// can diff control flow and not only output.
pub const PRESENCE_NODES: [u16; 7] = [0xad9b, 0xada1, 0xadaa, 0xadb0, 0xadb6, 0xadbf, 0xadc5];
/// Node addresses of the stage routine, in golden order (`head.nodesS`).
pub const STAGE_NODES: [u16; 7] = [0xadc6, 0xadd6, 0xade6, 0xadec, 0xae03, 0xae09, 0xae20];
/// Node addresses of the two mask write stations (a leg "executed" iff the node
/// path visits them; the live channel uses exactly this criterion).
pub const LEG1_WRITE: u16 = 0xadaa;
pub const LEG2_WRITE: u16 = 0xadbf;
/// Masks of the two legs. Their conjunction is zero — the annihilation law.
pub const MASK1: u8 = 0x94;
pub const MASK2: u8 = 0x62;
/// Slot number above which a leg is skipped (`lda #$01 / cmp $19 / bcc`).
pub const SIDE_GATE_MAX: u8 = 1;
/// Sentinel value that skips a leg.
pub const SENTINEL: u8 = 0xff;
/// Occupancy table the two legs read, indexed absolutely by slot number.
pub const PRESENCE_TABLE: u16 = 0x03cc;

/// Entry of the dual-slot emit stage. `Arm1`/`Arm2` leave through `jsr $AE21`,
/// i.e. the channel's criterion is *first exit from the span*.
pub const STAGE_ENTRY: u16 = 0xadc6;
/// Low end of the stage span (inclusive).
pub const STAGE_SPAN_LO: u16 = 0xadc6;
/// High end of the stage span (exclusive) — the `jsr $AE21` itself is outside.
pub const STAGE_SPAN_HI: u16 = 0xae21;
pub const STAGE_EXIT_ARM1: u16 = 0xae00;
pub const STAGE_EXIT_ARM2: u16 = 0xae1d;
pub const STAGE_EXIT_RTS: u16 = 0xae20;
/// Arm select bits of `$05`; bit 1 wins when both are set.
pub const ARM1_BIT: u8 = 0x02;
pub const ARM2_BIT: u8 = 0x04;
/// The eleven destination cells, in golden column order.
pub const CELLS: [u8; 11] = [
    0x0e, 0x0f, 0x10, 0x11, 0x12, // emitter: triple, then the two slot numbers
    0x23, 0x24, 0x25, 0x26, 0x27, 0x28, // the two head triples
];
/// Cells a stage point is allowed to write.
pub const STAGE_WRITE_FACE: [u8; 11] = CELLS;
/// Cell a presence point is allowed to write.
pub const PRESENCE_WRITE_FACE: [u8; 1] = [0x04];

/// The two memory windows a point may touch: `$0000..$0200` (zero page and its
/// mirror, so `$0063,x` with `x > $9c` is still inside) and `$0300..$0500`
/// (`$030F,x` reaches `$040e`, `$03CC,x` reaches `$04cb`).
pub const LO_LO: u16 = 0x0000;
pub const LO_N: usize = 0x0200;
pub const HI_LO: u16 = 0x0300;
pub const HI_N: usize = 0x0200;
/// Stack window, excluded from the write face (`jsr` pushes twice per arm).
pub const STACK_LO: u16 = 0x0100;
pub const STACK_HI: u16 = 0x0200;
/// Default seed of the junk fill, as the golden names it.
pub const JUNK_SEED: u32 = 0x5e_ed0b;

/// Compile-time guard that the span bounds above spell the same addresses the
/// golden's `head.rout` does (`$AD9B..$ADC6`, `$ADC6..$AE21`).
const _: () = assert!(PRESENCE_SPAN_HI == 0xadc6);
const _: () = assert!(STAGE_SPAN_HI == 0xae21);
const _: () = assert!(PRESENCE_SPAN_LO == PRESENCE_ENTRY && STAGE_SPAN_LO == STAGE_ENTRY);

/// The input of one point, in the shape the golden encodes it. `None` for
/// `cell19`/`cell1a` means "that cell is not planted" (the fill decides it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ctx {
    pub v04: u8,
    pub v05: u8,
    pub s19: u8,
    pub s1a: u8,
    pub cell19: Option<u8>,
    pub cell1a: Option<u8>,
    /// Identity style over both windows, `mem[a] = a & $FF`. The producer ORs
    /// the two style flags (one flag styles both windows), and no layer of this
    /// golden sets exactly one of them.
    pub zp_pat: bool,
    /// Identity style, see [`Ctx::zp_pat`].
    pub w3_pat: bool,
    /// One byte over both windows, if set.
    pub fill: Option<u8>,
    /// `mulberry32` junk fill, restarted from this seed for every point.
    pub junk: Option<u32>,
    /// Witness writes `(addr, value)`, applied after the fill.
    pub extra: Vec<(u16, u8)>,
    /// Entry processor status; `None` is the golden's default.
    pub status: Option<u8>,
    /// Live-band windows: the collector records the two windows verbatim, so a
    /// stage point's full input travels with the tape instead of with the
    /// collector. Longer than a window is rejected by [`plant`].
    pub lo: Option<Vec<u8>>,
    pub hi: Option<Vec<u8>>,
}

impl Default for Ctx {
    fn default() -> Self {
        Ctx {
            v04: 0,
            v05: 0,
            s19: 0,
            s1a: 1,
            cell19: None,
            cell1a: None,
            zp_pat: false,
            w3_pat: false,
            fill: None,
            junk: Some(JUNK_SEED),
            extra: Vec::new(),
            status: None,
            lo: None,
            hi: None,
        }
    }
}

/// The memory a point actually runs on, after planting.
#[derive(Clone, Debug)]
pub struct Mem {
    pub lo: Vec<u8>,
    pub hi: Vec<u8>,
}

impl Mem {
    /// All-zero windows.
    pub fn zeros() -> Mem {
        Mem {
            lo: vec![0u8; LO_N],
            hi: vec![0u8; HI_N],
        }
    }
    /// Read a planted address. Anything outside the two windows is a model bug:
    /// the two routines only ever touch these windows, and the producer's
    /// readback (`applyCtx`) only ever copies them.
    pub fn rd(&self, a: u16) -> u8 {
        if let Some(i) = win_index(a, LO_LO, LO_N) {
            self.lo[i]
        } else if let Some(i) = win_index(a, HI_LO, HI_N) {
            self.hi[i]
        } else {
            panic!("read outside the planted windows: ${a:04x}")
        }
    }
    /// Write a planted address. Stack writes are legal (the two `jsr`s push) and
    /// simply live inside the low window; [`face`] decides what counts as a hit.
    pub fn wr(&mut self, a: u16, v: u8) {
        if let Some(i) = win_index(a, LO_LO, LO_N) {
            self.lo[i] = v;
        } else if let Some(i) = win_index(a, HI_LO, HI_N) {
            self.hi[i] = v;
        } else {
            panic!("write outside the planted windows: ${a:04x} = {v:02x}");
        }
    }
    /// The three cells the stage heads read for slot `x`. Only `$43,x` wraps.
    pub fn triple(&self, x: u8) -> [u8; 3] {
        [
            self.rd((0x43_u16 + x as u16) & 0x00_ff),
            self.rd(0x0063 + x as u16),
            self.rd(0x030f + x as u16),
        ]
    }
}

fn win_index(a: u16, lo: u16, n: usize) -> Option<usize> {
    if a >= lo && ((a - lo) as usize) < n {
        Some((a - lo) as usize)
    } else {
        None
    }
}

/// Cells whose value differs from `entry`, ascending, stack window excluded.
/// The golden's machine-side criterion is "final value differs from the entry
/// snapshot", not "was written", so a cell written and then written back is not
/// on the face — and a cell written twice with different values appears once.
pub fn face(entry: &Mem, now: &Mem) -> Vec<u16> {
    let mut out = Vec::new();
    for i in 0..LO_N {
        let a = LO_LO + i as u16;
        if (STACK_LO..STACK_HI).contains(&a) {
            continue;
        }
        if entry.lo[i] != now.lo[i] {
            out.push(a);
        }
    }
    for i in 0..HI_N {
        if entry.hi[i] != now.hi[i] {
            out.push(HI_LO + i as u16);
        }
    }
    out
}

/// `mulberry32`, the generator the golden's junk fill uses. Returns the raw
/// 32-bit word; the fill takes the top 8 bits (JS `(rnd()*256)|0`).
pub fn mulberry32_next(state: &mut u32) -> u32 {
    *state = state.wrapping_add(0x6d2b_79f5);
    let a = *state;
    // JS, copied literally — `t = t + Math.imul(a ^ a>>>7, 61|a) ^ t`, i.e. the
    // second `imul` takes the *seed* `a`, not the first product `t`. It also
    // reads as the canonical mulberry32, which is how a transcription of it
    // against `t` was "verified by reading" in an earlier pass and got the fill
    // wrong on every byte: the first twelve draws for the golden's default seed
    // are pinned in `tests/postgate_grid.rs` precisely so that cannot happen
    // again quietly.
    let t = (a ^ (a >> 15)).wrapping_mul(1 | a);
    let t = t.wrapping_add((a ^ (a >> 7)).wrapping_mul(61 | a)) ^ t;
    t ^ (t >> 14)
}

/// Plant a point's context into memory, in the golden's fixed write order: fill
/// the two windows, then the `extra` witnesses, then the two `$03CC,x` read
/// cells, then `$04`/`$05`/`$19`/`$1A`.
pub fn plant(ctx: &Ctx) -> Mem {
    let mut m = Mem::zeros();
    // The fill draws `$0000..$01FF` first and `$0300..$04FF` second from a
    // stream restarted for this point, one draw per byte of both windows.
    let junk = ctx.junk.map(|seed| {
        let mut st = seed;
        (0..(LO_N + HI_N))
            .map(|_| (mulberry32_next(&mut st) >> 24) as u8)
            .collect::<Vec<u8>>()
    });
    let pat = ctx.zp_pat || ctx.w3_pat;
    for (i, cell) in m.lo.iter_mut().enumerate() {
        *cell = fill_byte(ctx, &junk, (LO_LO + i as u16, i), LO_LO, pat);
    }
    for (i, cell) in m.hi.iter_mut().enumerate() {
        *cell = fill_byte(ctx, &junk, (HI_LO + i as u16, LO_N + i), HI_LO, pat);
    }
    // An `extra` witness outside the two windows is invisible to the producer's
    // readback as much as to this model, so it is dropped rather than fatal.
    for (a, v) in &ctx.extra {
        if win_index(*a, LO_LO, LO_N).is_some() || win_index(*a, HI_LO, HI_N).is_some() {
            m.wr(*a, *v);
        }
    }
    if let Some(v) = ctx.cell19 {
        m.wr(PRESENCE_TABLE + ctx.s19 as u16, v);
    }
    if let Some(v) = ctx.cell1a {
        m.wr(PRESENCE_TABLE + ctx.s1a as u16, v);
    }
    m.wr(0x0004, ctx.v04);
    m.wr(0x0005, ctx.v05);
    m.wr(0x0019, ctx.s19);
    m.wr(0x001a, ctx.s1a);
    m
}

/// Fill priority: recorded window > identity style > single byte > junk.
/// `addr` is the address being filled, `draw` its position in the junk stream
/// (the producer draws once per byte of the low window, then per byte of the
/// high window), and `win_lo` the address the window starts at.
fn fill_byte(ctx: &Ctx, junk: &Option<Vec<u8>>, pos: (u16, usize), win_lo: u16, pat: bool) -> u8 {
    let (addr, draw) = pos;
    let window = if win_lo == LO_LO { &ctx.lo } else { &ctx.hi };
    if let Some(w) = window {
        let off = (addr - win_lo) as usize;
        if off < w.len() {
            return w[off];
        }
    }
    if pat {
        (addr & 0x00_ff) as u8
    } else if let Some(b) = ctx.fill {
        b
    } else if let Some(v) = junk {
        v[draw]
    } else {
        0
    }
}

/// Where a presence point ended, and what it wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presence {
    pub out: u8,
    pub steps: u8,
    pub leg1: bool,
    pub leg2: bool,
    pub face: Vec<u16>,
    /// Nodes this routine's own decisions visited, as addresses.
    pub nodes: Vec<u16>,
}

impl Presence {
    /// The golden's leg string, e.g. `"10"` when only leg 1 executed.
    pub fn legs(&self) -> String {
        format!(
            "{}{}",
            if self.leg1 { '1' } else { '0' },
            if self.leg2 { '1' } else { '0' }
        )
    }
}

/// `$AD9B..$ADC5`, one statement per decision. `entry` is the memory as planted.
pub fn presence(entry: &Mem) -> Presence {
    let mut mem = entry.clone();
    let mut steps = 0u8;
    let mut leg1 = false;
    let mut leg2 = false;
    let mut nodes = Vec::with_capacity(7);
    // node $AD9B: side gate 1 (3 instrs)
    nodes.push(PRESENCE_NODES[0]);
    steps += 3;
    if mem.rd(0x0019) <= SIDE_GATE_MAX {
        // node $ADA1: sentinel gate (4 instrs)
        nodes.push(PRESENCE_NODES[1]);
        steps += 4;
        let slot = mem.rd(0x0019);
        if mem.rd(PRESENCE_TABLE + slot as u16) != SENTINEL {
            // node $ADAA: $04 &= #$94 (3 instrs)
            nodes.push(PRESENCE_NODES[2]);
            steps += 3;
            let v = mem.rd(0x0004) & MASK1;
            mem.wr(0x0004, v);
            leg1 = true;
        }
    }
    // node $ADB0: side gate 2 (3 instrs)
    nodes.push(PRESENCE_NODES[3]);
    steps += 3;
    if mem.rd(0x001a) <= SIDE_GATE_MAX {
        // node $ADB6: sentinel gate (4 instrs)
        nodes.push(PRESENCE_NODES[4]);
        steps += 4;
        let slot = mem.rd(0x001a);
        if mem.rd(PRESENCE_TABLE + slot as u16) != SENTINEL {
            // node $ADBF: $04 &= #$62, reading what leg 1 just wrote (3 instrs)
            nodes.push(PRESENCE_NODES[5]);
            steps += 3;
            let v = mem.rd(0x0004) & MASK2;
            mem.wr(0x0004, v);
            leg2 = true;
        }
    }
    // node $ADC5: rts (1 instr)
    nodes.push(PRESENCE_NODES[6]);
    steps += 1;
    Presence {
        out: mem.rd(0x0004),
        steps,
        leg1,
        leg2,
        face: face(entry, &mem),
        nodes,
    }
}

/// Does the side gate let a slot's leg mask `$04` at all?
pub fn side_gate_allows(slot: u8) -> bool {
    slot <= SIDE_GATE_MAX
}

/// Does the sentinel gate let a leg mask `$04`, given the value it reads?
pub fn sentinel_allows(read_at_table: u8) -> bool {
    read_at_table != SENTINEL
}

/// The annihilation law: both legs executing forces the byte to zero, because
/// `$94 & $62 == 0`.
pub fn annihilated() -> bool {
    MASK1 & MASK2 == 0
}

/// Where a stage point left the span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageExit {
    Arm1,
    Arm2,
    Rts,
}

impl StageExit {
    /// Golden class digit: `0` arm1, `1` arm2, `2` rts.
    pub fn code(self) -> u8 {
        match self {
            StageExit::Arm1 => 0,
            StageExit::Arm2 => 1,
            StageExit::Rts => 2,
        }
    }
    pub fn from_code(v: u8) -> Option<StageExit> {
        match v {
            0 => Some(StageExit::Arm1),
            1 => Some(StageExit::Arm2),
            2 => Some(StageExit::Rts),
            _ => None,
        }
    }
    /// Golden name of the class, as the live tape spells it.
    pub fn name(self) -> &'static str {
        match self {
            StageExit::Arm1 => "arm1",
            StageExit::Arm2 => "arm2",
            StageExit::Rts => "rts",
        }
    }
    /// The span-internal address the channel calls this exit.
    pub fn exit_pc(self) -> u16 {
        match self {
            StageExit::Arm1 => STAGE_EXIT_ARM1,
            StageExit::Arm2 => STAGE_EXIT_ARM2,
            StageExit::Rts => STAGE_EXIT_RTS,
        }
    }
}

/// Which arm the `$05` gate takes: bit 1 first, then bit 2, else `rts`. The
/// other six bits of `$05` are irrelevant (P5c10 G7 sweeps all 256 values).
pub fn arm_of(v05: u8) -> StageExit {
    if v05 & ARM1_BIT != 0 {
        StageExit::Arm1
    } else if v05 & ARM2_BIT != 0 {
        StageExit::Arm2
    } else {
        StageExit::Rts
    }
}

/// What a stage point computed.
#[derive(Clone, Debug)]
pub struct Stage {
    pub exit: StageExit,
    pub steps: u8,
    pub cells: [u8; 11],
    pub face: Vec<u16>,
    /// Nodes this routine's own decisions visited, as addresses.
    pub nodes: Vec<u16>,
}

/// `$ADC6..$AE20`, in instruction order. The two heads *write* before the second
/// one reads, so a `$43,x` wrap onto `$23..$28` (or onto the four scalar cells)
/// is resolved from the written value, not the entry value.
pub fn stage(entry: &Mem) -> Stage {
    let mut mem = entry.clone();
    let mut steps = 0u8;
    let mut nodes = vec![STAGE_NODES[0], STAGE_NODES[1]];
    // node $ADC6: head A — slot $19 -> $23..$25 (7 instrs)
    steps += 7;
    let x = mem.rd(0x0019);
    let t = mem.triple(x);
    mem.wr(0x0023, t[0]);
    mem.wr(0x0024, t[1]);
    mem.wr(0x0025, t[2]);
    // node $ADD6: head B — slot $1A -> $26..$28 (7 instrs)
    steps += 7;
    let y = mem.rd(0x001a);
    let t = mem.triple(y);
    mem.wr(0x0026, t[0]);
    mem.wr(0x0027, t[1]);
    mem.wr(0x0028, t[2]);
    // node $ADE6: arm 1 gate (3 instrs)
    nodes.push(STAGE_NODES[2]);
    steps += 3;
    if mem.rd(0x0005) & ARM1_BIT != 0 {
        // node $ADEC: emit head B's triple, then `jsr $AE21` (11 instrs)
        nodes.push(STAGE_NODES[3]);
        steps += 11;
        let cells = [mem.rd(0x0026), mem.rd(0x0027), mem.rd(0x0028), x, y];
        return emit(mem, entry, StageExit::Arm1, steps, cells, nodes);
    }
    // node $AE03: arm 2 gate (3 instrs)
    nodes.push(STAGE_NODES[4]);
    steps += 3;
    if mem.rd(0x0005) & ARM2_BIT != 0 {
        // node $AE09: emit head A's triple, then `jsr $AE21` (11 instrs)
        nodes.push(STAGE_NODES[5]);
        steps += 11;
        // Arm 2 stores the two slot numbers the other way round.
        let cells = [mem.rd(0x0023), mem.rd(0x0024), mem.rd(0x0025), y, x];
        return emit(mem, entry, StageExit::Arm2, steps, cells, nodes);
    }
    // node $AE20: rts (1 instr)
    nodes.push(STAGE_NODES[6]);
    steps += 1;
    finish_stage(&mem, entry, StageExit::Rts, steps, nodes)
}

/// Write the five emitter cells (`$0E..$12`), then the exit snapshot. The five
/// values travel as one array because they are one record: three triple bytes
/// plus the two slot numbers in the order that arm stores them.
fn emit(
    mut mem: Mem,
    entry: &Mem,
    exit: StageExit,
    steps: u8,
    cells: [u8; 5],
    nodes: Vec<u16>,
) -> Stage {
    for (addr, value) in [0x000eu16, 0x000f, 0x0010, 0x0011, 0x0012]
        .iter()
        .zip(cells)
    {
        mem.wr(*addr, value);
    }
    finish_stage(&mem, entry, exit, steps, nodes)
}

fn finish_stage(mem: &Mem, entry: &Mem, exit: StageExit, steps: u8, nodes: Vec<u16>) -> Stage {
    Stage {
        exit,
        steps,
        cells: CELLS.map(|c| mem.rd(c as u16)),
        face: face(entry, mem),
        nodes,
    }
}

/// Golden code string of a presence point: class (`0`) + steps + `$04`.
pub fn presence_code(p: &Presence) -> String {
    format!("0{:02x}{:02x}", p.steps, p.out)
}

/// Golden code string of a stage point: class + steps + the eleven cells.
pub fn stage_code(s: &Stage) -> String {
    let mut out = format!("{}{:02x}", s.exit.code(), s.steps);
    for c in &s.cells {
        out.push_str(&format!("{c:02x}"));
    }
    out
}

/// Does a write face stay inside `allowed` (stack writes aside, which [`face`]
/// never reports)?
pub fn face_allowed(face: &[u16], allowed: &[u8]) -> bool {
    face.iter().all(|a| allowed.contains(&(*a as u8)))
}
