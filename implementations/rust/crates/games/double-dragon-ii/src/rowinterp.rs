//! Machine-level law of the record-row interpreter's three stations, as
//! re-implemented in plain Rust and diffed against [`crate::rowinterp_grid`].
//!
//! **No `R-*` name appears in this file, and none should be added.** The three
//! stations are machine plumbing whose game meaning is unevidenced: the emitter
//! cells `$0E..$12`, the row pointer `$29:$2A`, the attribute vector `$2B:$2C`
//! and the four indexed cells `$43,x`/`$4A,x`/`$03C8,x`/`$03E7,x` are all
//! addresses the P5b line has never given a domain reading for, so a pass here
//! is a statement about machine behaviour and nothing here reaches
//! [`crate::Game::tick`].
//!
//! The three stations, in the order the golden names them:
//!
//! ```text
//! rowinterp($AE21)  sprite_attr_dispatch_patch head
//!     $29:$2A = ROM[$BA32 + 2*($0E & $7F)]        (ASL folded into 8-bit Y)
//!     jsr $AE66                                   (pushes #$AE37)
//!     — falls through into attrjmpi, stops at the first jmpi
//!
//! attrjmpi($AE66)  attr_vector_jmpi — also entered from four outside stations
//!     y = ROM[($29),0]; t = (2*y) & $FF           (the row byte's bit 7 is lost)
//!     $2B:$2C = ROM[$AE79 + t]
//!     jmpi ($002B)  = channel edge; the target handler is NOT executed
//!
//! postdispatch($AE38)  the patch tail after the handler's rts
//!     if $43,x bit7 => rts                        (no patch at all)
//!     $03E7,x += 1;  $4A,x = ($4A,x & $FE) | $40;  $03C8,x = #$60
//!     if $43,x < $14 or >= $17 => rts
//!     if $03C1[$12] bit1 clear => rts
//!     $43,x += 1;  rts
//! ```
//!
//! Three things a reader would otherwise guess wrong:
//!
//! * `$AE38` has **no literal `jsr`/`jmp` site anywhere in the PRG** (P5c11 G0b):
//!   it is reached only because `jsr $AE66` pushed `#$AE37` and the dispatched
//!   handler ends in an `rts`. What `$AE65` pops is therefore the *loader arm's*
//!   original return address, not `$AE38`;
//! * the row pointer and the attribute vector come from **ROM**, so planting one
//!   means overriding ROM bytes — see [`plant`]'s overlays;
//! * only `$43,x` and `$4A,x` are zero-page indexed. `x >= $C6` wraps them onto
//!   the `$11`/`$12` scalars themselves; the 6502 latches X at each `ldx $11` and
//!   a later write to `$11` does *not* change the register, while `ldy $12` at
//!   `$AE5A` re-reads the possibly-rewritten `$12`. [`postdispatch`] restates
//!   that latch, because treating X as an aliasable scalar gets the one witness
//!   point (`x = $C7`) wrong.
//!
//! What this file deliberately does **not** model: the handler the `jmpi`
//! dispatches to (18 table entries, all outside the channel), whether `$0E..$12`
//! can hold the values the grid plants, and who calls the three stations beyond
//! the sites the golden enumerates.

use std::rc::Rc;

use crate::postgate::mulberry32_next;

/// Row-pointer table (ROM): `head.romPatch[0]`.
pub const PTAB: u16 = 0xba32;
/// Attribute vector table (ROM), 18 entries at `$AE79..$AE9C`.
pub const TBL: u16 = 0xae79;
/// Return address preset into the stack for grid points (`head.ret`).
pub const RET: u16 = 0xb400;
/// Default junk seed (`head.junkSeed`).
pub const JUNK_SEED: u32 = 0x5e_ed0b;
/// The `jmpi ($002B)` that ends both dispatch channels.
pub const DISP_PC: u16 = 0xae76;
/// The `rts` that ends the patch tail.
pub const RTS_PC: u16 = 0xae65;

/// Entry of the dispatch head.
pub const ROWINTERP_ENTRY: u16 = 0xae21;
/// Entry of the attribute-vector `jmpi`.
pub const ATTRJMPI_ENTRY: u16 = 0xae66;
/// Entry of the post-dispatch patch tail (stack-entered only).
pub const POSTDISPATCH_ENTRY: u16 = 0xae38;

/// Node addresses of the dispatch head, in golden order (`head.nodes.rowinterp`).
pub const ROWINTERP_NODES: [u16; 4] = [ROWINTERP_ENTRY, 0xae35, ATTRJMPI_ENTRY, DISP_PC];
/// Node addresses of the attribute `jmpi` (`head.nodes.attrjmpi`).
pub const ATTRJMPI_NODES: [u16; 2] = [ATTRJMPI_ENTRY, DISP_PC];
/// Node addresses of the patch tail, in golden order (`head.nodes.postdispatch`).
/// Every exit path ends on [`RTS_PC`], which is why the golden's last node is
/// reached from four different places.
pub const POSTDISPATCH_NODES: [u16; 7] = [0xae38, 0xae3e, 0xae50, 0xae56, 0xae5a, 0xae63, RTS_PC];
/// Instructions per node, indexed like [`ROWINTERP_NODES`]; the reader re-diffs
/// the golden's step count against the node sequence with these.
pub const ROWINTERP_NODE_STEPS: [u8; 4] = [10, 1, 8, 1];
/// See [`ROWINTERP_NODE_STEPS`].
pub const ATTRJMPI_NODE_STEPS: [u8; 2] = [8, 1];
/// See [`ROWINTERP_NODE_STEPS`].
pub const POSTDISPATCH_NODE_STEPS: [u8; 7] = [3, 8, 3, 2, 4, 1, 1];

/// Width of one golden code string for the dispatch head (`head.codeRule`).
pub const CODE_W_ROWINTERP: usize = 21;
/// Width for the attribute `jmpi`: class + steps + destination + four cells.
pub const CODE_W_ATTRJMPI: usize = 15;
/// Width for the patch tail, same shape as [`CODE_W_ATTRJMPI`].
pub const CODE_W_POSTDISPATCH: usize = 15;

/// `$0000..$0200`: zero page and its mirror, so `$43,x`/`$4A,x` wrap inside it.
pub const LO_LO: u16 = 0x0000;
/// Bytes in the low window.
pub const LO_N: usize = 0x0200;
/// `$0300..$0400`: `$03C1,y`, `$03C8,x`, `$03E7,x` at their lowest index.
pub const HI_LO: u16 = 0x0300;
/// Bytes in the high window.
pub const HI_N: usize = 0x0100;
/// `$0400..$0500`: the row window, plus the reach of the absolute-indexed cells.
pub const ROW_LO: u16 = 0x0400;
/// Bytes in the row window.
pub const ROW_N: usize = 0x0100;
/// Stack window, excluded from the write face.
pub const STACK_LO: u16 = 0x0100;
/// End of the stack window.
pub const STACK_HI: u16 = 0x0200;
/// The logical ROM viewport the golden ships (`raw`: `$8000..$10000`).
pub const ROM_LO: u16 = 0x8000;
/// Bytes in that viewport.
pub const ROM_N: usize = 0x8000;
/// Size of each ROM overlay region the golden restores per point.
pub const OVERLAY_N: usize = 0x100;

/// Highest row pointer that keeps the `row5` witness cell inside the row window;
/// mirrors the producer's `$04FB` bound.
pub const ROW_PTR_MAX: u16 = 0x04fb;

/// Station under test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ru {
    /// `sprite_attr_dispatch_patch` head through the first `jmpi`.
    Rowinterp,
    /// `attr_vector_jmpi` on its own account.
    Attrjmpi,
    /// The patch tail after the handler's `rts`.
    Postdispatch,
}

impl Ru {
    /// The golden's `ru` spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Ru::Rowinterp => "rowinterp",
            Ru::Attrjmpi => "attrjmpi",
            Ru::Postdispatch => "postdispatch",
        }
    }
    /// Parse the golden's `ru` spelling.
    pub fn parse(s: &str) -> Ru {
        match s {
            "rowinterp" => Ru::Rowinterp,
            "attrjmpi" => Ru::Attrjmpi,
            "postdispatch" => Ru::Postdispatch,
            other => panic!("unknown station {other}"),
        }
    }
    /// Node table of this station, in golden order.
    pub fn nodes(self) -> &'static [u16] {
        match self {
            Ru::Rowinterp => &ROWINTERP_NODES,
            Ru::Attrjmpi => &ATTRJMPI_NODES,
            Ru::Postdispatch => &POSTDISPATCH_NODES,
        }
    }
    /// Instructions per node, indexed like [`Ru::nodes`].
    pub fn node_steps(self) -> &'static [u8] {
        match self {
            Ru::Rowinterp => &ROWINTERP_NODE_STEPS,
            Ru::Attrjmpi => &ATTRJMPI_NODE_STEPS,
            Ru::Postdispatch => &POSTDISPATCH_NODE_STEPS,
        }
    }
}

/// Style: row-pointer table entry `i`. Real (live-band) points read ROM instead.
pub fn row_ptr(i: u8) -> u16 {
    0x0400 + 8 * u16::from(i & 0x1f)
}
/// Style: byte at row offset `j`, which keeps the attribute index `<= $7E`.
pub fn row_pat(j: usize) -> u8 {
    (2 * (j & 0x3f)) as u8
}
/// Style: attribute table entry `j` points at the table's own bytes.
pub fn attr_pat(j: u8) -> u16 {
    // Cannot carry out of 16 bits: the offset peaks at $FE.
    TBL + 2 * u16::from(j & 0x7f)
}
/// Grid-style value of `$0F`, derived from `$0E` so the two emit columns cannot
/// coincide by accident and hide a column misalignment.
pub fn f0f(v0e: u8) -> u8 {
    v0e ^ 0xa5
}
/// Grid-style value of `$10`, derived from `$12` — same reason as [`f0f`].
pub fn f10(y12: u8) -> u8 {
    y12 ^ 0x3c
}

/// The destination cells a station's code string reports, in column order.
/// Unused trailing slots are zero; see [`cell_count`].
pub fn cells(ru: Ru, x: u8) -> [u16; 7] {
    let xf = u16::from(x);
    match ru {
        Ru::Rowinterp => [0x0e, 0x0f, 0x10, 0x11, 0x12, 0x29, 0x2a],
        Ru::Attrjmpi => [0x29, 0x2a, 0x2b, 0x2c, 0, 0, 0],
        Ru::Postdispatch => [
            (0x43 + xf) & 0x00_ff,
            (0x4a + xf) & 0x00_ff,
            0x03c8 + xf,
            0x03e7 + xf,
            0,
            0,
            0,
        ],
    }
}

/// Number of destination columns in a station's code string.
pub fn cell_count(ru: Ru) -> usize {
    match ru {
        Ru::Rowinterp => 7,
        Ru::Attrjmpi | Ru::Postdispatch => 4,
    }
}

/// Golden code width of a station.
pub fn code_width(ru: Ru) -> usize {
    match ru {
        Ru::Rowinterp => CODE_W_ROWINTERP,
        Ru::Attrjmpi => CODE_W_ATTRJMPI,
        Ru::Postdispatch => CODE_W_POSTDISPATCH,
    }
}

/// The input of one point, in the shape the golden encodes it. `None` for a
/// planted cell means "not planted — the fill or a style decides it".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ctx {
    /// Station under test; decides where `$29:$2A` comes from.
    pub ru: Ru,
    pub v0e: u8,
    pub x11: u8,
    pub y12: u8,
    pub v04: u8,
    pub v05: u8,
    pub sp: u8,
    /// Planted witness cells; their addresses come from [`Head`], never elsewhere.
    pub c43: Option<u8>,
    /// See [`Ctx::c43`].
    pub c4a: Option<u8>,
    /// See [`Ctx::c43`].
    pub crow0: Option<u8>,
    /// See [`Ctx::c43`].
    pub row1: Option<u8>,
    /// See [`Ctx::c43`].
    pub row4: Option<u8>,
    /// See [`Ctx::c43`].
    pub row5: Option<u8>,
    /// See [`Ctx::c43`].
    pub ce7: Option<u8>,
    /// See [`Ctx::c43`].
    pub cc1: Option<u8>,
    /// Row-pointer table entry bytes; absent means the style value.
    pub pt_lo: Option<u8>,
    /// See [`Ctx::pt_lo`].
    pub pt_hi: Option<u8>,
    /// Attribute table entry bytes; absent means the style value.
    pub at_lo: Option<u8>,
    /// See [`Ctx::at_lo`].
    pub at_hi: Option<u8>,
    /// `$29:$2A` planted directly, which is how `attrjmpi` gets its row pointer.
    pub zp29: Option<u8>,
    /// See [`Ctx::zp29`].
    pub zp2a: Option<u8>,
    /// Read the row-pointer table from real ROM instead of planting it. Only the
    /// live band sets this: a real `$BA32` entry is not a style value.
    pub pt_real: bool,
    /// Identity style over the low and high windows (`mem[a] = a & $FF`).
    pub id_pat: bool,
    /// Row-window style [`row_pat`].
    pub row_pat_on: bool,
    /// Attribute-table style [`attr_pat`].
    pub attr_pat_on: bool,
    /// One byte over all three windows, if set.
    pub fill: Option<u8>,
    /// `mulberry32` junk fill, restarted for every point.
    pub junk: Option<u32>,
    /// Entry processor status; the model never reads it, but a decode must be
    /// total, and the grid's independence gate sweeps it.
    pub status: Option<u8>,
    /// Recorded windows (live band); a present window decides every byte of it.
    pub lo: Option<Vec<u8>>,
    /// See [`Ctx::lo`].
    pub hi: Option<Vec<u8>>,
    /// See [`Ctx::lo`].
    pub row: Option<Vec<u8>>,
    /// Read-set planted last: the live band seeds the real return address here.
    pub rs: Vec<(u16, u8)>,
}

impl Default for Ctx {
    fn default() -> Self {
        Ctx {
            ru: Ru::Rowinterp,
            v0e: 0,
            x11: 0,
            y12: 0,
            v04: 0,
            v05: 0,
            sp: 0xfd,
            c43: None,
            c4a: None,
            crow0: None,
            row1: None,
            row4: None,
            row5: None,
            ce7: None,
            cc1: None,
            pt_lo: None,
            pt_hi: None,
            at_lo: None,
            at_hi: None,
            zp29: None,
            zp2a: None,
            pt_real: false,
            id_pat: false,
            row_pat_on: false,
            attr_pat_on: false,
            fill: None,
            junk: Some(JUNK_SEED),
            status: None,
            lo: None,
            hi: None,
            row: None,
            rs: Vec::new(),
        }
    }
}

/// Addresses decided by the scalars alone — the producer's `resolveHead`, and the
/// only source of planted addresses in this crate.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// `$0E & $7F`, the row-pointer table index (bit 7 is dropped by `ASL`).
    pub pidx: u8,
    /// The bytes written into (or read from) `$BA32 + 2*pidx`.
    pub p_lo: u8,
    /// See [`Head::p_lo`].
    pub p_hi: u8,
    /// Row pointer the head installs into `$29:$2A`.
    pub tab_ptr: u16,
    /// `$29:$2A` as the point left it (`attrjmpi`'s own input), if known.
    pub zp_ptr: Option<u16>,
    /// The row pointer this station will actually dereference.
    pub ptr: Option<u16>,
    /// The four indexed addresses, computed from the *scalar* `$11`.
    pub a43: u16,
    /// See [`Head::a43`].
    pub a4a: u16,
    /// See [`Head::a43`]. Absolute-indexed: never wraps into zero page.
    pub ac8: u16,
    /// See [`Head::a43`].
    pub ae7: u16,
}

/// Resolve scalars into addresses and the row-pointer entry, mirroring the
/// producer's `resolveHead`. `rom` is the golden's logical viewport.
pub fn resolve_head(ctx: &Ctx, rom: &[u8]) -> Head {
    assert!(rom.len() >= ROM_N, "the golden's ROM viewport is short");
    let pidx = ctx.v0e & 0x7f;
    let pat = row_ptr(pidx);
    let zp_ptr = match (ctx.zp29, ctx.zp2a) {
        (Some(l), Some(h)) => Some(u16::from(h) << 8 | u16::from(l)),
        _ => match &ctx.lo {
            Some(w) if w.len() > 0x2a => Some(u16::from(w[0x2a]) << 8 | u16::from(w[0x29])),
            _ => None,
        },
    };
    let (p_lo, p_hi) = if ctx.pt_real {
        let p = usize::from(PTAB - ROM_LO) + usize::from(2 * u16::from(pidx));
        (rom[p], rom[p + 1])
    } else {
        (
            ctx.pt_lo.unwrap_or(pat as u8),
            ctx.pt_hi.unwrap_or((pat >> 8) as u8),
        )
    };
    let tab_ptr = u16::from(p_hi) << 8 | u16::from(p_lo);
    let xf = u16::from(ctx.x11);
    Head {
        pidx,
        p_lo,
        p_hi,
        tab_ptr,
        zp_ptr,
        ptr: if ctx.ru == Ru::Attrjmpi {
            zp_ptr
        } else {
            Some(tab_ptr)
        },
        a43: (0x43 + xf) & 0x00_ff,
        a4a: (0x4a + xf) & 0x00_ff,
        ac8: 0x03c8 + xf,
        ae7: 0x03e7 + xf,
    }
}

/// The memory a point runs on: three RAM windows plus the two ROM overlays a
/// point may override.
#[derive(Clone, Debug)]
pub struct Mem {
    pub lo: Vec<u8>,
    pub hi: Vec<u8>,
    pub row: Vec<u8>,
    /// Overlay copy of `$BA32..`, restored from the viewport for every point
    /// (the producer's step ⓪) so no point leaks its table into the next.
    pub ov_ptab: Vec<u8>,
    /// Overlay copy of `$AE79..`; see [`Mem::ov_ptab`].
    pub ov_tbl: Vec<u8>,
    /// The golden's ROM viewport, shared rather than copied.
    pub viewport: Rc<Vec<u8>>,
}

impl Mem {
    /// Read a RAM address; outside the three windows the model must not read —
    /// the same rule that makes the producer count a point as "not judgeable".
    pub fn rd(&self, a: u16) -> u8 {
        if a >= ROM_LO {
            return self.rd_rom(a);
        }
        if let Some(i) = win(a, LO_LO, LO_N) {
            self.lo[i]
        } else if let Some(i) = win(a, HI_LO, HI_N) {
            self.hi[i]
        } else if let Some(i) = win(a, ROW_LO, ROW_N) {
            self.row[i]
        } else {
            panic!("read outside the planted windows: ${a:04x}");
        }
    }
    /// Read ROM through the two overlays.
    ///
    /// Reads at or above [`crate::advtail::ROM_UPPER_REFUSAL`] are refused: this
    /// channel's `raw` segment is the same cartridge-file-ordered viewport (its own
    /// note claims "logical address = phys" for all of `$8000..$FFFF`), and the upper
    /// half of that claim is not evidence for what the reference machine had behind
    /// `$C000`/`$E000` — see [`crate::golden_audit::ROM_VIEWPORT_ROWS`] row `V-1`.
    /// The two reads this channel actually makes from ROM are the row-pointer table
    /// at `$BA32` (index masked to `0..=127`, so the far end is `$BB31`) and the
    /// attribute table at `$AE79`, both inside `$8000..$BFFF`; a wild row pointer
    /// above `$BFFF` therefore stops here instead of returning a file-order byte.
    pub fn rd_rom(&self, a: u16) -> u8 {
        assert!(a >= ROM_LO, "ROM read below the viewport: ${a:04x}");
        assert!(
            a < crate::advtail::ROM_UPPER_REFUSAL,
            "ROM read at ${a:04x} is inside the viewport's upper half, listed in file order \
             and not under the recorded mapping (V-1)"
        );
        if a >= PTAB && usize::from(a) < usize::from(PTAB) + OVERLAY_N {
            return self.ov_ptab[usize::from(a) - usize::from(PTAB)];
        }
        if a >= TBL && usize::from(a) < usize::from(TBL) + OVERLAY_N {
            return self.ov_tbl[usize::from(a) - usize::from(TBL)];
        }
        self.viewport[usize::from(a - ROM_LO)]
    }
    /// Write a RAM address (stack writes are legal and simply live in `lo`).
    pub fn wr(&mut self, a: u16, v: u8) {
        if let Some(i) = win(a, LO_LO, LO_N) {
            self.lo[i] = v;
        } else if let Some(i) = win(a, HI_LO, HI_N) {
            self.hi[i] = v;
        } else if let Some(i) = win(a, ROW_LO, ROW_N) {
            self.row[i] = v;
        } else {
            panic!("write outside the planted windows: ${a:04x} = {v:02x}");
        }
    }
    /// A destination cell; stations only report cells inside the windows.
    pub fn cell(&self, a: u16) -> u8 {
        self.rd(a)
    }
    fn set_overlay(&mut self, a: u16, v: u8) {
        if a >= PTAB && usize::from(a) < usize::from(PTAB) + OVERLAY_N {
            self.ov_ptab[usize::from(a) - usize::from(PTAB)] = v;
        } else if a >= TBL && usize::from(a) < usize::from(TBL) + OVERLAY_N {
            self.ov_tbl[usize::from(a) - usize::from(TBL)] = v;
        } else {
            panic!("overlay write outside the two table regions: ${a:04x}");
        }
    }
}

fn win(a: u16, lo: u16, n: usize) -> Option<usize> {
    if a >= lo && usize::from(a - lo) < n {
        Some(usize::from(a - lo))
    } else {
        None
    }
}

fn stk(sp: u8, off: u8) -> u16 {
    0x0100 + u16::from(sp.wrapping_add(off))
}

/// Plant a point, in the golden's `head.writeOrder`: restore both overlays, fill
/// the three windows (record > style > fill > junk), write the five scalars,
/// patch the row-pointer entry, patch the attribute entry, plant the witness
/// cells, preset the return address, then apply the read-set.
pub fn plant(ctx: &Ctx, viewport: Rc<Vec<u8>>) -> Mem {
    let h = resolve_head(ctx, &viewport);
    let slice = |base: u16| {
        let from = usize::from(base - ROM_LO);
        viewport[from..from + OVERLAY_N].to_vec()
    };
    let mut m = Mem {
        lo: vec![0u8; LO_N],
        hi: vec![0u8; HI_N],
        row: vec![0u8; ROW_N],
        ov_ptab: slice(PTAB),
        ov_tbl: slice(TBL),
        viewport,
    };
    // ① windows. A recorded window decides every byte of that window (entries
    // past its end are `$00`); styles and junk apply only to windows without a
    // record. One junk stream per point, drawn lazily: a window that needs no
    // junk consumes no draws, which is what makes every point replayable on its
    // own.
    let mut draws = ctx.junk.map(|seed| {
        let mut st = seed;
        std::iter::from_fn(move || Some((mulberry32_next(&mut st) >> 24) as u8))
    });
    {
        let mut fill_win =
            |rec: &Option<Vec<u8>>, pat: bool, dst: &mut Vec<u8>, lo: u16, n: usize| {
                assert_eq!(dst.len(), n, "a planted window changed width");
                for (i, d) in dst.iter_mut().enumerate() {
                    let a = lo + i as u16;
                    *d = if let Some(w) = rec {
                        w.get(i).copied().unwrap_or(0)
                    } else if pat {
                        if lo == ROW_LO {
                            row_pat(i)
                        } else {
                            (a & 0x00_ff) as u8
                        }
                    } else if let Some(b) = ctx.fill {
                        b
                    } else if let Some(s) = &mut draws {
                        s.next().expect("the junk stream is infinite")
                    } else {
                        0
                    };
                }
            };
        fill_win(&ctx.lo, ctx.id_pat, &mut m.lo, LO_LO, LO_N);
        fill_win(&ctx.hi, ctx.id_pat, &mut m.hi, HI_LO, HI_N);
        fill_win(&ctx.row, ctx.row_pat_on, &mut m.row, ROW_LO, ROW_N);
    }
    // ② scalars — only the five that exist as context fields. `$0F`/`$10` are
    // *not* scalars: with a recorded window they are recorded bytes, and only a
    // style point derives them. Deriving them unconditionally (what a first draft
    // did) overwrites two of the seven compared cells and makes the live gate
    // unsatisfiable by construction — see the batch evidence file.
    m.wr(0x0004, ctx.v04);
    m.wr(0x0005, ctx.v05);
    m.wr(0x000e, ctx.v0e);
    m.wr(0x0011, ctx.x11);
    m.wr(0x0012, ctx.y12);
    let recorded = |a: usize| ctx.lo.as_ref().map(|w| w.get(a).copied().unwrap_or(0));
    m.wr(0x000f, recorded(0x0f).unwrap_or_else(|| f0f(ctx.v0e)));
    m.wr(0x0010, recorded(0x10).unwrap_or_else(|| f10(ctx.y12)));
    // ③ row-pointer table entry (skipped when the point reads real ROM).
    if !ctx.pt_real {
        let a = PTAB + 2 * u16::from(h.pidx);
        m.set_overlay(a, h.p_lo);
        m.set_overlay(a + 1, h.p_hi);
    }
    // ④ attribute table entry, indexed by the row's first byte.
    let rb = row_byte(ctx, &h, &m);
    if ctx.at_lo.is_some() || ctx.at_hi.is_some() || ctx.attr_pat_on {
        let aidx = rb.unwrap_or_else(|| {
            panic!("attribute entry planted while the row byte is unpredictable")
        });
        let a = TBL + 2 * u16::from(aidx & 0x7f);
        let pat = attr_pat(aidx);
        m.set_overlay(a, ctx.at_lo.unwrap_or(pat as u8));
        m.set_overlay(a + 1, ctx.at_hi.unwrap_or((pat >> 8) as u8));
    }
    // ⑤ witness cells; every address comes from the head.
    let row_off = |k: u8| -> u16 {
        match k {
            0 => 0,
            1 => 1,
            2 => 4,
            _ => 5,
        }
    };
    for (k, v) in [
        (0u8, ctx.c43),
        (1, ctx.c4a),
        (2, ctx.crow0),
        (3, ctx.row1),
        (4, ctx.row4),
        (5, ctx.row5),
        (6, ctx.ce7),
        (7, ctx.cc1),
        (8, ctx.zp29),
        (9, ctx.zp2a),
    ] {
        let Some(v) = v else { continue };
        let a = match k {
            0 => h.a43,
            1 => h.a4a,
            2..=5 => {
                h.ptr
                    .unwrap_or_else(|| panic!("row witness planted with no resolvable row pointer"))
                    + row_off(k - 2)
            }
            6 => h.ae7,
            // Absolute-indexed and 16-bit: `$03C1 + $12` peaks at `$04C0`,
            // so the two spellings of a cell part company only through the
            // 8-bit wrap of `$12` itself.
            7 => 0x03c1 + u16::from(ctx.y12),
            8 => 0x29,
            _ => 0x2a,
        };
        m.wr(a, v);
    }
    // ⑤b preset return address, before the snapshot the model rts-es through.
    m.wr(stk(ctx.sp, 1), (RET & 0x00_ff) as u8);
    m.wr(stk(ctx.sp, 2), (RET >> 8) as u8);
    // ⑥ read-set last: the live band's real return address beats the preset.
    for (a, v) in &ctx.rs {
        m.wr(*a, *v);
    }
    m
}

/// The row's first byte, as far as it is predictable (producer's `resolveRow`).
fn row_byte(ctx: &Ctx, h: &Head, m: &Mem) -> Option<u8> {
    match h.ptr {
        None => {
            assert!(
                ctx.crow0.is_none(),
                "row byte planted but the row pointer is unpredictable"
            );
            None
        }
        Some(ptr) if !(ROW_LO..=ROW_PTR_MAX).contains(&ptr) => {
            assert!(
                ctx.crow0.is_none(),
                "row byte planted while the row pointer ${ptr:04x} is outside the row window"
            );
            eff_byte(ctx, ptr, m)
        }
        Some(ptr) => {
            let off = usize::from(ptr - ROW_LO);
            if let Some(v) = ctx.crow0 {
                Some(v)
            } else if let Some(w) = &ctx.row {
                Some(w.get(off).copied().unwrap_or(0))
            } else if ctx.row_pat_on {
                Some(row_pat(off))
            } else {
                eff_byte(ctx, ptr, m)
            }
        }
    }
}

/// Entry byte of an address, only where it is predictable; `None` for a junk
/// fill, which is exactly when the producer declines to predict a point.
fn eff_byte(ctx: &Ctx, a: u16, m: &Mem) -> Option<u8> {
    if a >= ROM_LO {
        // The overlays already carry the step-③ patch, if any.
        return Some(m.rd_rom(a));
    }
    for (rec, pat, lo, n) in [
        (&ctx.lo, ctx.id_pat, LO_LO, LO_N),
        (&ctx.hi, ctx.id_pat, HI_LO, HI_N),
        (&ctx.row, ctx.row_pat_on, ROW_LO, ROW_N),
    ] {
        if let Some(i) = win(a, lo, n) {
            if let Some(w) = rec {
                return Some(w.get(i).copied().unwrap_or(0));
            }
            if pat {
                return Some(if lo == ROW_LO {
                    row_pat(i)
                } else {
                    (a & 0x00_ff) as u8
                });
            }
            return None;
        }
    }
    None
}

/// Exit class of a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// Left through the first `jmpi`; carries the dispatch target.
    Dispatch,
    /// Left through the `rts` at `$AE65`; carries the popped address plus one.
    RtsPost,
}

impl Exit {
    /// The golden's one-hex-digit class.
    pub fn digit(self) -> char {
        match self {
            Exit::Dispatch => '0',
            Exit::RtsPost => '1',
        }
    }
}

/// What one station produced: everything the golden's code string reports, plus
/// the node path and write face for a reader that wants them.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub exit: Exit,
    pub steps: usize,
    /// Dispatch target; `0` on the `rts` exit, as the golden spells it.
    pub disp: u16,
    /// Destination cells, final values, in [`cells`] order.
    pub cell_vals: Vec<u8>,
    /// `rts` target (popped plus one) — deliberately not part of the code.
    pub post_target: u16,
    /// Nodes this run's own decisions visited.
    pub nodes: Vec<u16>,
    /// Addresses whose final value differs from the planted entry, ascending,
    /// stack window excluded.
    pub face: Vec<u16>,
}

impl Outcome {
    /// The golden's code string for this point.
    pub fn code(&self, ru: Ru) -> String {
        let mut s = format!("{}{:02x}{:04x}", self.exit.digit(), self.steps, self.disp);
        for c in self.cell_vals.iter().take(cell_count(ru)) {
            s.push_str(&format!("{c:02x}"));
        }
        s
    }
}

fn finish(ru: Ru, o: &mut Outcome, entry: &Mem, m: &Mem) {
    // Column addresses come from the *planted* `$11`, exactly as the golden's
    // machine-side readback does; a run that rewrites `$11` mid-flight (the
    // `x = $C7` wrap) still reports the columns it was planted with.
    o.cell_vals = cells(ru, entry.rd(0x11))
        .iter()
        .take(cell_count(ru))
        .map(|a| m.cell(*a))
        .collect();
    o.face = diff_face(entry, m);
}

fn diff_face(entry: &Mem, m: &Mem) -> Vec<u16> {
    let mut out = Vec::new();
    for (a_lo, e, g, n) in [
        (LO_LO, &entry.lo, &m.lo, LO_N),
        (HI_LO, &entry.hi, &m.hi, HI_N),
        (ROW_LO, &entry.row, &m.row, ROW_N),
    ] {
        for i in 0..n {
            let a = a_lo + i as u16;
            if (STACK_LO..STACK_HI).contains(&a) {
                continue;
            }
            if e[i] != g[i] {
                out.push(a);
            }
        }
    }
    out.sort_unstable();
    out
}

fn blank(exit: Exit) -> Outcome {
    Outcome {
        exit,
        steps: 0,
        disp: 0,
        cell_vals: Vec::new(),
        post_target: 0,
        nodes: Vec::new(),
        face: Vec::new(),
    }
}

/// `headA`: install the row pointer into `$29:$2A` from the ROM table.
fn head_a(m: &mut Mem, v0e: u8) {
    let p = PTAB + 2 * u16::from(v0e & 0x7f);
    let lo = m.rd_rom(p);
    let hi = m.rd_rom(p + 1);
    m.wr(0x29, lo);
    m.wr(0x2a, hi);
}

/// `headB`: look up the attribute vector for the row's first byte.
fn head_b(m: &mut Mem) {
    let ptr = u16::from(m.cell(0x29)) | u16::from(m.cell(0x2a)) << 8;
    let r = m.rd(ptr);
    // `ASL` folds into the 8-bit Y, so the table offset never crosses a page.
    let t = (2 * u16::from(r & 0x7f)) & 0x00_ff;
    let lo = m.rd_rom(TBL + t);
    let hi = m.rd_rom(TBL + t + 1);
    m.wr(0x2b, lo);
    m.wr(0x2c, hi);
}

/// Run the dispatch head through its first `jmpi`.
pub fn rowinterp(m: &mut Mem) -> Outcome {
    let entry = m.clone();
    let mut o = blank(Exit::Dispatch);
    o.nodes.push(ROWINTERP_ENTRY);
    o.steps += usize::from(ROWINTERP_NODE_STEPS[0]);
    head_a(m, entry.rd(0x0e));
    // `jsr $AE66` is an in-span transfer: the machine pushes `#$AE37`, the model
    // only moves on, since the stack window is excluded from the face anyway and
    // the channel stops before any `rts` could pop it.
    o.nodes.push(0xae35);
    o.steps += usize::from(ROWINTERP_NODE_STEPS[1]);
    o.nodes.push(ATTRJMPI_ENTRY);
    o.steps += usize::from(ROWINTERP_NODE_STEPS[2]);
    head_b(m);
    o.nodes.push(DISP_PC);
    o.steps += usize::from(ROWINTERP_NODE_STEPS[3]);
    o.disp = u16::from(m.cell(0x2b)) | u16::from(m.cell(0x2c)) << 8;
    finish(Ru::Rowinterp, &mut o, &entry, m);
    o
}

/// Run the attribute `jmpi` on its own account (`$29:$2A` come with the point).
pub fn attrjmpi(m: &mut Mem) -> Outcome {
    let entry = m.clone();
    let mut o = blank(Exit::Dispatch);
    o.nodes.push(ATTRJMPI_ENTRY);
    o.steps += usize::from(ATTRJMPI_NODE_STEPS[0]);
    head_b(m);
    o.nodes.push(DISP_PC);
    o.steps += usize::from(ATTRJMPI_NODE_STEPS[1]);
    o.disp = u16::from(m.cell(0x2b)) | u16::from(m.cell(0x2c)) << 8;
    finish(Ru::Attrjmpi, &mut o, &entry, m);
    o
}

/// Run the patch tail. `sp` is the entry stack pointer, whose top two bytes are
/// what `$AE65` pops (the grid presets [`RET`]; the live band seeds the real
/// loader-arm return address through [`Ctx::rs`]).
///
/// X is *latched* at each `ldx $11` exactly as the 6502 does, while `$12` is
/// re-read at `$AE5A`; that asymmetry is what makes the wrap-onto-scalar
/// witnesses come out the way the machine says they do.
pub fn postdispatch(m: &mut Mem, sp: u8) -> Outcome {
    let entry = m.clone();
    let mut o = blank(Exit::RtsPost);
    let leave = |o: &mut Outcome, m: &Mem| {
        let lo = m.rd(stk(sp, 1));
        let hi = m.rd(stk(sp, 2));
        o.post_target = (u16::from(lo) | u16::from(hi) << 8).wrapping_add(1);
        o.exit = Exit::RtsPost;
        o.nodes.push(RTS_PC);
        o.steps += usize::from(POSTDISPATCH_NODE_STEPS[6]);
    };
    // $AE38: ldx $11 / lda $43,x / bmi
    o.nodes.push(POSTDISPATCH_ENTRY);
    o.steps += usize::from(POSTDISPATCH_NODE_STEPS[0]);
    let x = m.rd(0x11);
    if m.rd((0x43 + u16::from(x)) & 0x00_ff) & 0x80 != 0 {
        leave(&mut o, m);
        finish(Ru::Postdispatch, &mut o, &entry, m);
        return o;
    }
    // $AE3E: ldx $11 again, then the three patches
    o.nodes.push(0xae3e);
    o.steps += usize::from(POSTDISPATCH_NODE_STEPS[1]);
    let x = m.rd(0x11);
    let e7 = 0x03e7 + u16::from(x);
    let bumped = m.rd(e7).wrapping_add(1);
    m.wr(e7, bumped);
    let a4a = (0x4a + u16::from(x)) & 0x00_ff;
    let patched = (m.rd(a4a) & 0xfe) | 0x40;
    m.wr(a4a, patched);
    m.wr(0x03c8 + u16::from(x), 0x60);
    // $AE50 / $AE56: only #$14 <= $43,x < #$17 continues
    o.nodes.push(0xae50);
    o.steps += usize::from(POSTDISPATCH_NODE_STEPS[2]);
    let v43 = m.rd((0x43 + u16::from(x)) & 0x00_ff);
    if v43 < 0x14 {
        leave(&mut o, m);
        finish(Ru::Postdispatch, &mut o, &entry, m);
        return o;
    }
    o.nodes.push(0xae56);
    o.steps += usize::from(POSTDISPATCH_NODE_STEPS[3]);
    if v43 >= 0x17 {
        leave(&mut o, m);
        finish(Ru::Postdispatch, &mut o, &entry, m);
        return o;
    }
    // $AE5A: ldy $12 — possibly the byte the $4A,x patch has just rewritten
    o.nodes.push(0xae5a);
    o.steps += usize::from(POSTDISPATCH_NODE_STEPS[4]);
    let y = m.rd(0x12);
    if m.rd(0x03c1 + u16::from(y)) & 0x02 == 0 {
        leave(&mut o, m);
        finish(Ru::Postdispatch, &mut o, &entry, m);
        return o;
    }
    o.nodes.push(0xae63);
    o.steps += usize::from(POSTDISPATCH_NODE_STEPS[5]);
    let a43 = (0x43 + u16::from(x)) & 0x00_ff;
    let bumped = m.rd(a43).wrapping_add(1);
    m.wr(a43, bumped);
    leave(&mut o, m);
    finish(Ru::Postdispatch, &mut o, &entry, m);
    o
}

/// Run the station a context names. `sp` matters only to the patch tail.
pub fn run(m: &mut Mem, ru: Ru, sp: u8) -> Outcome {
    match ru {
        Ru::Rowinterp => rowinterp(m),
        Ru::Attrjmpi => attrjmpi(m),
        Ru::Postdispatch => postdispatch(m, sp),
    }
}

/// Addresses a station may leave changed. The patch tail's set follows the
/// **effective entry `$11`** — what [`planted_x11`] reports, i.e. what `LDX $11`
/// latches after the producer finished planting — which is why this is a
/// function and not a constant: planting a `$43` cell onto `$11` (the wrapped
/// `x = $CE` case) shifts the whole allowed set with the *rewritten* X.
pub fn write_face(ru: Ru, x: u8) -> Vec<u16> {
    match ru {
        Ru::Rowinterp => vec![0x29, 0x2a, 0x2b, 0x2c],
        Ru::Attrjmpi => vec![0x2b, 0x2c],
        Ru::Postdispatch => cells(ru, x).iter().take(4).copied().collect(),
    }
}

/// The value `$11` actually holds once a context has been planted. Reading the
/// context field instead would miss the case where a planted cell lands on the
/// scalar itself.
pub fn planted_x11(m: &Mem) -> u8 {
    m.rd(0x11)
}

/// Is a write face inside the allowed set? The stack window is always allowed:
/// calls and returns write there and it is excluded from the face by
/// construction (see `head.stackExcluded`), but keeping the union here mirrors
/// the producer's own gate rather than relying on that exclusion.
pub fn face_allowed(face: &[u16], allowed: &[u16]) -> bool {
    face.iter()
        .all(|a| allowed.contains(a) || (STACK_LO..STACK_HI).contains(a))
}
