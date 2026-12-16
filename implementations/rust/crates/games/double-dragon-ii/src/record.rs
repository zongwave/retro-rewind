//! Machine-level law of the record loader `$B3D8..$B4D1`, as re-implemented in
//! plain Rust and diffed against [`crate::record_grid`].
//!
//! **No `R-*` name belongs to anything in this file.** The loader is the second
//! indirection of the record domain: `$00BF[$1B]` picks a *group*, `$00C7[$1B]`
//! picks a *row* inside that group, the row's eight bytes are loaded into twelve
//! zero-page cells of slot `$1C`, and the two 16-bit operands of slot `$1B`
//! (camera `$00AD/$00B6`, base `$0077/$0080`) re-centre four of them. Which
//! entity a group is, what each of the eight columns *means*, and who calls the
//! loader are all unevidenced (P5c6 §6, P5c7 §6), so this is filter-shaped
//! machine semantics: it never reaches [`crate::Game::tick`].
//!
//! The law, one statement per control-flow decision (byte-level semantics as
//! certified by P5c6 §2 and now re-diffed point by point on the machine):
//!
//! ```text
//! mask   $04 &= if x == 0 { 0x3f } else { 0xcf }
//! group  = le16(raw[$B4D2 + 2*(bf & 0x7f)])           // ASL into 8-bit Y
//! rowptr = le16(raw[group + 2*(c7 & 0x7f)])
//! rowptr == 0  =>  carry set, nothing written
//! rec0 != 0x7f =>  cells 0,2,3,5 = rec0..rec3, $04 |= x==0 ? 0x40 : 0x10
//! y        = if front { 4 } else { 1 }                // INY before the BEQ
//! rec[y] != 0x7f => cells 6,8,9,11 = rec[y..y+4], $04 |= x==0 ? 0x80 : 0x20
//! cells[3],cells[9] += sext16(camera)                 // PHP/PLA/BPL sign fix
//! c7 bit 7 => cells[0] = -(cells[0]+cells[2]), cells[6] = -(cells[6]+cells[8])
//! cells[0],cells[6] += sext16(base)
//! carry clear
//! ```
//!
//! Two details are easy to get wrong and both are machine-checked here rather
//! than inferred: the twelve destinations are indexed by **`X = $1C`** while the
//! operands are indexed by **`Y = $1B`**, and a half that the sentinel skips
//! keeps its **entry state** in those cells and is *still* re-centred — so the
//! pre-values are inputs to the law, not noise ([`Load::pre`]).
//!
//! One alias is real, not a modelling trick: for `x = 7` the destination cell
//! `$22+7` *is* `$29`, one of the two zero-page cells the group base is stored
//! in, and that store happens before any load store ([`alias_cell`]).

/// Entry of the routine as the three real call sites use it (`jsr $B3D8`).
pub const ENTRY_FULL: u16 = 0xb3d8;
/// Entry of the load leg alone. Only the grid enters here, to make the
/// arithmetic domain enumerable; the live game never does (P5c6 evidence \[S5\]: `jsr
/// $B40C` exists nowhere in the graph).
pub const ENTRY_LOADER: u16 = 0xb40c;
/// Span of the routine, and its two exits.
pub const SPAN_LO: u16 = 0xb3d8;
pub const SPAN_HI: u16 = 0xb4d2;
pub const EXIT_LOADED: u16 = 0xb4cf;
pub const EXIT_EMPTY: u16 = 0xb4d1;
/// Group-base table, i.e. the first level of indirection.
pub const TAB: u16 = 0xb4d2;
/// Value that skips a half of the record.
pub const SENTINEL: u8 = 0x7f;
/// The twelve destination cells, in the order the golden columns use.
///
/// These are addresses, not a variable: `$1D` here is `CELLS[0]`, and the same
/// byte is the low half of leg `s1l0`'s B operand in [`crate::gate::LEGS`]. The
/// gate names it "operand", this module names it "record cell"; neither name is
/// the byte's identity, and the address relation between the two tables is what
/// `tests/gate_grid.rs::the_gate_operand_bytes_and_the_record_cells_are_two_tables_over_one_byte`
/// pins.
pub const CELLS: [u8; 12] = [
    0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, // rec0..rec3, then the re-centred pair
    0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, // rec4..rec7, then the re-centred pair
];
/// Cell indices written by each stage.
pub const FRONT_CELLS: [usize; 4] = [0, 2, 3, 5];
pub const BACK_CELLS: [usize; 4] = [6, 8, 9, 11];
/// Shape bits, as the golden names them.
pub mod shape {
    pub const FRONT: u8 = 1;
    pub const BACK: u8 = 2;
    pub const RECENTER: u8 = 4;
    pub const EMPTY: u8 = 8;
    pub const NEG: u8 = 16;
}

/// The committed ROM window the two indirections may be resolved inside.
#[derive(Clone, Debug)]
pub struct Raw {
    pub lo: u16,
    pub bytes: Vec<u8>,
}

impl Raw {
    pub fn new(lo: u16, bytes: Vec<u8>) -> Self {
        Raw { lo, bytes }
    }
    fn covers(&self, a: u16, n: usize) -> bool {
        let i = match usize::from(a).checked_sub(usize::from(self.lo)) {
            Some(i) => i,
            None => return false,
        };
        i.checked_add(n).map(|e| e <= self.bytes.len()) == Some(true)
    }
    /// The eight record bytes at `rp`, or `None` when `rp` leaves the window.
    pub fn row_at(&self, rp: u16) -> Option<[u8; 8]> {
        if !self.covers(rp, 8) {
            return None;
        }
        let i = usize::from(rp) - usize::from(self.lo);
        let mut r = [0u8; 8];
        r.copy_from_slice(&self.bytes[i..i + 8]);
        Some(r)
    }
}

/// One point of the addressing law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Addr {
    /// Group base read through the table.
    pub group: u16,
    /// Row pointer read through the group; `None` when the read itself left the
    /// committed window, which is a declared blind spot, not a failure.
    pub row: Option<u16>,
}

/// Both indirections share this index arithmetic: `ASL A` truncates into 8-bit
/// `Y`, so the effective index is `v & 0x7f` and bit 7 never participates.
pub fn index_of(v: u8) -> u16 {
    (u16::from(v) << 1) & 0xff
}

/// `table -> group -> row pointer`, resolvable only where both reads land inside
/// [`Raw`]. A `None` field is the contract's "cannot recompute here" marker.
pub fn resolve(raw: &Raw, bf: u8, c7: u8) -> Option<Addr> {
    let group = le16(raw, TAB.checked_add(index_of(bf))?)?;
    let row = le16(raw, group.wrapping_add(index_of(c7)));
    Some(Addr { group, row })
}

fn le16(raw: &Raw, a: u16) -> Option<u16> {
    if !raw.covers(a, 2) {
        return None;
    }
    let i = usize::from(a) - usize::from(raw.lo);
    Some(u16::from(raw.bytes[i]) | (u16::from(raw.bytes[i + 1]) << 8))
}

/// Inputs of one loader execution. Everything the routine can read is here, so
/// the golden's junk-independence gate is a claim about *this* list being
/// sufficient, not about the producer's hygiene.
#[derive(Clone, Debug)]
pub struct Load<'a> {
    /// `$1C`: indexes all twelve destinations.
    pub x: u8,
    /// `$00BF[$1B]`: group selector.
    pub bf: u8,
    /// `$00C7[$1B]`: row selector; bit 7 alone switches the negate stage on.
    pub c7: u8,
    /// `$00AD[$1B]` / `$00B6[$1B]`: signed 16-bit camera operand.
    pub cam: [u8; 2],
    /// `$0077[$1B]` / `$0080[$1B]`: signed 16-bit base operand.
    pub base: [u8; 2],
    /// `$04` on entry: the mask stage reads it before it rewrites it.
    pub s04: u8,
    /// The eight record bytes. Ignored when the row pointer is zero.
    pub rec: &'a [u8; 8],
    /// Entry state of the twelve destination cells: survives in every cell that
    /// a skipped half did not overwrite, and is then re-centred anyway.
    pub pre: [u8; 12],
    /// `(cell index, value)` for a destination that aliases the `$29` group-base
    /// store; see [`alias_cell`]. `None` when entering at [`ENTRY_LOADER`].
    pub alias: Option<(usize, u8)>,
}

/// What one execution leaves behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Return carry: set only for an empty record.
    pub carry: bool,
    /// Which stages ran (see [`shape`]).
    pub shape: u8,
    /// `$04` on exit.
    pub s04: u8,
    /// The twelve destination cells on exit, in [`CELLS`] order.
    pub post: [u8; 12],
}

/// Destination cell that collides with the `$29` store, if any. `$22 + 7 == $29`,
/// so with `$1C = 7` an empty record still leaves the group base's low byte in
/// cell 5, and a skipped front half does too.
pub fn alias_cell(x: u8) -> Option<usize> {
    let want = 0x29u16.checked_sub(u16::from(x))?;
    CELLS.iter().position(|c| u16::from(*c) == want)
}

/// The re-centring add: a 16-bit operand plus the *sign-extended* eight-bit
/// value. `PHP` before the addition makes `PLA`/`BPL` subtract one from the high
/// byte exactly when the addend was negative — sign extension, not carry.
pub fn sext_add(value: u8, add: [u8; 2]) -> [u8; 2] {
    let signed = (value as i8) as i16;
    let sum = i16::from_le_bytes(add).wrapping_add(signed);
    sum.to_le_bytes()
}

/// The law itself, for a resolved row pointer (`row == 0` is the empty record).
pub fn load(row: u16, l: &Load) -> Outcome {
    let mut cell = l.pre;
    if let Some((i, v)) = l.alias {
        cell[i] = v;
    }
    let mut s04 = l.s04 & if l.x == 0 { 0x3f } else { 0xcf };
    if row == 0 {
        return Outcome {
            carry: true,
            shape: shape::EMPTY,
            s04,
            post: cell,
        };
    }
    let mut shape = 0u8;
    if l.rec[0] != SENTINEL {
        shape |= shape::FRONT;
        for (n, slot) in FRONT_CELLS.iter().enumerate() {
            cell[*slot] = l.rec[n];
        }
        s04 |= if l.x == 0 { 0x40 } else { 0x10 };
    }
    // `INY` runs before the `BEQ`, so a skipped front half starts the back half
    // one column early: the whole window slides, it is not a different test.
    let y: usize = if shape & shape::FRONT != 0 { 4 } else { 1 };
    if l.rec[y] != SENTINEL {
        shape |= shape::BACK;
        for (n, slot) in BACK_CELLS.iter().enumerate() {
            cell[*slot] = l.rec[y + n];
        }
        s04 |= if l.x == 0 { 0x80 } else { 0x20 };
    }
    shape |= shape::RECENTER; // the eight re-centring stores are unconditional
    let t = sext_add(cell[3], l.cam);
    cell[3] = t[0];
    cell[4] = t[1];
    let t = sext_add(cell[9], l.cam);
    cell[9] = t[0];
    cell[10] = t[1];
    if l.c7 & 0x80 != 0 {
        shape |= shape::NEG;
        cell[0] = (cell[0].wrapping_add(cell[2])).wrapping_neg();
        cell[6] = (cell[6].wrapping_add(cell[8])).wrapping_neg();
    }
    let t = sext_add(cell[0], l.base);
    cell[0] = t[0];
    cell[1] = t[1];
    let t = sext_add(cell[6], l.base);
    cell[6] = t[0];
    cell[7] = t[1];
    Outcome {
        carry: false,
        shape,
        s04,
        post: cell,
    }
}
