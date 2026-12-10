//! Reader for the `dd2-record-grid/v1` golden.
//!
//! Same instrument as [`crate::gate_grid`], applied to the record domain's
//! *loader* (`$B3D8..$B4D1`): the producer
//! (`workshop/tools/record_grid.js`, P5c8) enters the routine on the plain 6502
//! interpreter — full ROM image, no compiled fast path, no idiom override — once
//! per point from an injected machine state, and records what the machine itself
//! wrote. [`crate::record`] re-diffs that; nothing here is a game rule.
//!
//! The loader's single-point input is `8 record bytes × camera × base × 12 entry
//! cells`, so the full product is nobody's enumeration. The channel is therefore
//! *stratified*, and each layer states its own domain in the golden:
//!
//! * **A** — the two-level indirection over *all* 128 × 128 `($00BF, $00C7)`
//!   pairs, entered the way the three real call sites enter it (`jsr $B3D8`).
//!   Three classes: `z` null row pointer, `p` row pointer inside the committed
//!   [`crate::record::Raw`] window, `w` outside it. `w` points prove the address
//!   law only: their twelve cells depend on bytes this contract does not carry,
//!   and that is declared ([`Head::classes`]), not scored as a pass.
//! * **B** — the negate stage, both legs, over all 2^16 addend pairs.
//! * **C1/C3** — the four 16-bit signed re-centring adds, addend × low byte over
//!   all 2^16; **C2** — the high byte only translates the result.
//! * **D** — the destination cells follow `X = $1C`, all eight `X` values, on
//!   real whole-routine calls (this is also the only layer where the `X = 7`
//!   alias of [`crate::record::alias_cell`] is live).
//! * **E/F** — the two sentinel paths and the entry state that survives a
//!   skipped half.
//!
//! Layers B/C/E/F enter at [`crate::record::ENTRY_LOADER`], which no real caller
//! uses (`jsr $b40c` exists nowhere in the call graph, P5c6 evidence \[S5\]): that entry is
//! how the arithmetic domain became enumerable, and the golden says so in
//! [`Head::loader_note`]. Consequence worth knowing when reading the code below:
//! the mask stage at `$B3D8` is *not* executed there, which is only invisible
//! because every loader-layer point carries `$04 = 0` on entry.
//!
//! Every swept value must be recoverable from the row itself, so each layer
//! ships a [`Spec`] — the fixed part of the point — plus a fixed-width row that
//! carries the swept values and the machine's observed bytes. A row that could
//! not be decoded without the producer's source is not a golden.
//!
//! What this channel cannot prove: who calls the loader, what the eight columns
//! *mean*, which entity a group number is, and how slot `$1B` (operands) relates
//! to slot `$1C` (destinations) — that is the scheduling layer. No `R-*` name
//! belongs to anything in this file.
use crate::record::{
    self, alias_cell, Addr, Load, Raw, CELLS, ENTRY_FULL, ENTRY_LOADER, EXIT_EMPTY, EXIT_LOADED,
    SPAN_HI, SPAN_LO, TAB,
};
use std::path::Path;

/// Contract id this reader accepts, and the sibling tape it cross-checks.
pub const CONTRACT: &str = "dd2-record-grid/v1";

/// The header's claims about the domain, kept verbatim so a test can assert them.
#[derive(Clone, Debug)]
pub struct Head {
    pub contract: String,
    pub rom_md5: String,
    /// Sampling mode of the producer. A sampled golden must never be mistaken
    /// for the full one, so every test reads this flag.
    pub sampled: bool,
    pub prg_block: u8,
    pub entry_full: u16,
    pub entry_loader: u16,
    pub span_lo: u16,
    pub span_hi: u16,
    pub exit_loaded: u16,
    pub exit_empty: u16,
    /// Twelve destination cells, in the golden's column order.
    pub cells: [u8; 12],
    /// Per-cell role text, as the golden states it.
    pub cell_role: Vec<String>,
    pub sentinel: u8,
    /// Group-index cell / X cell / `$04` / the two index bytes / operand pairs.
    pub idx_cells: IdxCells,
    /// The `$04` bit rule as text (the reader re-derives it, tests assert it).
    pub m4_rule: String,
    /// Carry polarity as text.
    pub polarity: String,
    pub classes: Classes,
    /// Fixed inputs of the A layer.
    pub a_layer: ALayer,
    /// Where the producer parked its synthetic record rows, and why.
    pub row_ram: u16,
    pub loader_note: String,
    /// Instruction starts inside the span, and which of them no point executed.
    pub instr_starts: usize,
    pub instr_miss: Vec<u16>,
    pub executed: usize,
    pub gates_pass: usize,
    pub gates_fail: usize,
}

/// Zero-page cells the routine indexes through, per the header.
#[derive(Clone, Debug)]
pub struct IdxCells {
    /// Slot selector for the operands (`$1B`).
    pub slot_cell: u8,
    /// Slot selector for the destinations (`$1C`).
    pub slot_x: u8,
    /// The masked status byte (`$04`).
    pub m4: u8,
    /// Group index (`$00BF`) and row index (`$00C7`) base addresses.
    pub bf: u8,
    pub c7: u8,
    /// Camera operand pair (low, high) and base operand pair.
    pub cam: [u8; 2],
    pub base: [u8; 2],
}

/// How many points fell in each row-pointer class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes {
    /// Row pointer is zero: empty record, nothing written.
    pub empty: usize,
    /// Row pointer inside the committed window: twelve cells are decidable.
    pub present: usize,
    /// Row pointer outside it: address law only.
    pub outside: usize,
    /// Points where the reader cannot even recompute the row pointer.
    pub unknown: usize,
}

/// The A layer's fixed inputs; only `($00BF, $00C7)` sweep across it.
#[derive(Clone, Debug)]
pub struct ALayer {
    pub slot: u8,
    pub x: u8,
    pub cam: [u8; 2],
    pub base: [u8; 2],
    pub s04: u8,
    pub pre: [u8; 12],
}

/// One row of the A layer: 128 consecutive row indices for one group index.
#[derive(Clone, Debug)]
pub struct ARow {
    /// `$00BF` for this row (the group index).
    pub group: u8,
    /// Row-index stride: `1` in a full golden, `>1` when sampled.
    pub stride: usize,
    /// Class per point.
    pub cls: Vec<u8>,
    /// Row pointer the machine read, per point.
    pub rp: Vec<u16>,
    /// Carry the machine returned with, per point.
    pub carry: Vec<bool>,
    /// `$04` and the twelve cells — recorded only for decidable points (`z`/`p`),
    /// in point order, which is exactly why `cls` travels with them.
    pub s04: Vec<u8>,
    pub post: Vec<[u8; 12]>,
}

/// Which operand a swept value doubles as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Into {
    None,
    CamLo,
    CamHi,
    BaseLo,
}

/// The fixed half of a B/C/E/F point: everything the row does *not* sweep.
#[derive(Clone, Debug)]
pub struct Spec {
    pub x: u8,
    pub c7: u8,
    pub cam: [u8; 2],
    pub base: [u8; 2],
    pub pre: [u8; 12],
    pub rec: [u8; 8],
    /// Bit `i` of `vmask[k]` set ⇒ the `k`-th swept value lands in record column
    /// `i`. Columns not named by either mask keep [`Spec::rec`].
    pub vmask: [u16; 2],
    /// Bit `i` set ⇒ the *first* swept value lands in entry cell `i`.
    pub pmask: u16,
    pub into: Into,
}

impl Spec {
    /// Rebuild one point's inputs from the row's two swept values. This is the
    /// only place the golden's row encoding is interpreted.
    pub fn point(&self, v0: u8, v1: u8) -> SweepPoint {
        let mut rec = self.rec;
        for (k, slot) in rec.iter_mut().enumerate() {
            if self.vmask[0] & (1 << k) != 0 {
                *slot = v0;
            }
            if self.vmask[1] & (1 << k) != 0 {
                *slot = v1;
            }
        }
        let mut pre = self.pre;
        if self.pmask != 0 {
            for (k, slot) in pre.iter_mut().enumerate() {
                if self.pmask & (1 << k) != 0 {
                    *slot = v0;
                }
            }
        }
        let mut cam = self.cam;
        let mut base = self.base;
        match self.into {
            Into::None => {}
            Into::CamLo => cam[0] = v1,
            Into::CamHi => cam[1] = v1,
            Into::BaseLo => base[0] = v1,
        }
        SweepPoint {
            x: self.x,
            c7: self.c7,
            cam,
            base,
            rec,
            pre,
        }
    }
}

/// Inputs of one loader-layer point, after [`Spec::point`].
#[derive(Clone, Copy, Debug)]
pub struct SweepPoint {
    pub x: u8,
    pub c7: u8,
    pub cam: [u8; 2],
    pub base: [u8; 2],
    pub rec: [u8; 8],
    pub pre: [u8; 12],
}

impl SweepPoint {
    /// The model's input for this point. `bf` is inert: the loader layers are
    /// entered past the indirection, with the row pointer handed over directly.
    fn load(&self) -> Load<'_> {
        Load {
            x: self.x,
            // The loader layers never touch the indirection: the row pointer is
            // handed over directly, so the index bytes are inert here.
            bf: 0,
            c7: self.c7,
            cam: self.cam,
            base: self.base,
            s04: 0,
            rec: &self.rec,
            pre: self.pre,
            alias: None,
        }
    }
}

/// One decoded row of a B/C/E/F layer: the swept values and what the machine
/// wrote in the columns the layer declares.
#[derive(Clone, Debug)]
pub struct SweepRow {
    pub v0: u8,
    pub v1: u8,
    pub observed: Vec<u8>,
}

/// One B/C/E/F layer: a spec, the columns it recorded, and its rows.
#[derive(Clone, Debug)]
pub struct SweepLayer {
    /// Golden line type (`B1`, `C1`, `C2`, `C3`, `E`, `F`).
    pub kind: &'static str,
    pub tag: String,
    pub spec: Spec,
    /// Cell indices the recorded bytes belong to.
    pub cols: Vec<usize>,
    /// Whether the row carries the first swept value too.
    pub two: bool,
    pub rows: Vec<SweepRow>,
}

impl SweepLayer {
    /// Cells the model disagrees with the machine about, across this layer.
    pub fn divergences(&self, row_ptr: u16) -> Vec<String> {
        let mut bad = Vec::new();
        for r in &self.rows {
            let p = self.spec.point(r.v0, r.v1);
            let got = record::load(row_ptr, &p.load());
            for (n, col) in self.cols.iter().enumerate() {
                if got.post[*col] != r.observed[n] {
                    bad.push(format!(
                        "{} v=({:02x},{:02x}) cell{} model={:02x} machine={:02x}",
                        self.tag, r.v0, r.v1, col, got.post[*col], r.observed[n]
                    ));
                }
            }
        }
        bad
    }
}

/// One D-layer point: a real whole-routine call with `X = $1C` swept.
#[derive(Clone, Debug)]
pub struct DRow {
    pub group: u8,
    pub row_idx: u8,
    pub x: u8,
    pub c7: u8,
    pub cls: u8,
    pub shape: u8,
    pub carry: bool,
    pub s04: u8,
    pub pre: [u8; 12],
    pub row_ptr: u16,
    pub post: [u8; 12],
}

/// The whole golden: header, ROM window, and every layer.
#[derive(Clone, Debug)]
pub struct RecordGrid {
    pub head: Head,
    pub raw: Raw,
    pub a: Vec<ARow>,
    pub b: Vec<SweepLayer>,
    pub c: Vec<SweepLayer>,
    pub e: Vec<SweepLayer>,
    pub f: Vec<SweepLayer>,
    pub d: Vec<DRow>,
}

/// What the addressing law says for one `($00BF, $00C7)` pair, per this reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Row pointer is zero.
    Empty,
    /// Row pointer inside the committed window.
    Present,
    /// Row pointer outside it, or unreadable from the window alone.
    Outside,
}

impl Class {
    /// The single-character spelling the golden uses for this class.
    pub fn digit(self) -> u8 {
        match self {
            Class::Empty => b'z',
            Class::Present => b'p',
            Class::Outside => b'w',
        }
    }
}

impl RecordGrid {
    /// Resolve both indirections from the committed window alone.
    pub fn resolve(&self, bf: u8, c7: u8) -> Option<Addr> {
        record::resolve(&self.raw, bf, c7)
    }

    /// Class of a point, from the *machine's* row pointer (so a wrong address
    /// law cannot quietly move a point into a decidable class). A pointer that
    /// is readable but has no window to point into stays [`Class::Outside`].
    pub fn class_of(&self, machine_rp: u16) -> Class {
        if machine_rp == 0 {
            Class::Empty
        } else if self.raw.row_at(machine_rp).is_some() {
            Class::Present
        } else {
            Class::Outside
        }
    }

    /// Points this reader can recompute the row pointer for, and mismatches.
    pub fn address_law(&self) -> (usize, Vec<String>) {
        let mut checked = 0usize;
        let mut bad = Vec::new();
        for row in &self.a {
            for (i, want) in row.rp.iter().enumerate() {
                let c7 = (i * row.stride) as u8;
                // A point where *this* reader cannot reach the pointer is the
                // declared blind spot ([`Head::classes`] `unknown`): no verdict,
                // neither pass nor counter-example.
                let Some(Some(rp)) = self.resolve(row.group, c7).map(|a| a.row) else {
                    continue;
                };
                checked += 1;
                if rp != *want {
                    bad.push(format!(
                        "($00BF, $00C7)=({:02x}, {:02x}) reader row {rp:04x} machine {want:04x}",
                        row.group, c7
                    ));
                }
            }
        }
        (checked, bad)
    }

    /// Classification agreement: only where the reader can recompute the pointer
    /// does a class comparison mean anything.
    pub fn class_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for row in &self.a {
            for (i, want) in row.rp.iter().enumerate() {
                let c7 = (i * row.stride) as u8;
                let Some(a) = self.resolve(row.group, c7) else {
                    continue;
                };
                if a.row.is_none() {
                    continue;
                }
                let got = self.class_of(*want).digit();
                if got != row.cls[i] {
                    bad.push(format!(
                        "($00BF, $00C7)=({:02x}, {:02x}) class {} machine {}",
                        row.group, c7, got as char, row.cls[i] as char
                    ));
                }
            }
        }
        bad
    }

    /// The load law over the A layer's decidable points (`z` ∪ `p`).
    pub fn a_layer_divergences(&self) -> (usize, Vec<String>) {
        let mut checked = 0usize;
        let mut bad = Vec::new();
        let h = &self.head.a_layer;
        for row in &self.a {
            // Per-row, because the observation runs are stored per row.
            let mut decidable = 0usize;
            let n = row
                .cls
                .iter()
                .filter(|c| **c != Class::Outside.digit())
                .count();
            if n != row.s04.len() || n != row.post.len() {
                bad.push(format!(
                    "A row group {:02x}: {} decidable points but {}/{} observations",
                    row.group,
                    n,
                    row.s04.len(),
                    row.post.len()
                ));
                continue;
            }
            for (i, cls) in row.cls.iter().enumerate() {
                if *cls == Class::Outside.digit() {
                    continue;
                }
                let c7 = (i * row.stride) as u8;
                let rp = row.rp[i];
                let rec = if rp == 0 { [0u8; 8] } else { self.row_at(rp) };
                let l = Load {
                    x: h.x,
                    bf: row.group,
                    c7,
                    cam: h.cam,
                    base: h.base,
                    s04: h.s04,
                    rec: &rec,
                    pre: h.pre,
                    // $B3D8 with X = 0 stores the group base into $29, which is
                    // not one of the twelve cells for X = 0.
                    alias: alias_cell(h.x).map(|c| (c, self.group_low(row.group))),
                };
                let got = record::load(rp, &l);
                checked += 1;
                // $04 and the twelve cells were recorded only for decidable
                // points, so they are indexed by their own counter.
                let k = decidable;
                decidable += 1;
                if got.carry != row.carry[i] {
                    bad.push(format!(
                        "A ({:02x},{:02x}) carry model={} machine={}",
                        row.group, c7, got.carry, row.carry[i]
                    ));
                }
                if got.s04 != row.s04[k] {
                    bad.push(format!(
                        "A ({:02x},{:02x}) $04 model={:02x} machine={:02x}",
                        row.group, c7, got.s04, row.s04[k]
                    ));
                }
                if got.post != row.post[k] {
                    bad.push(format!(
                        "A ({:02x},{:02x}) cells model={:02x?} machine={:02x?}",
                        row.group, c7, got.post, row.post[k]
                    ));
                }
            }
        }
        (checked, bad)
    }

    /// Empty records must leave all twelve cells on their entry state. The A
    /// layer is the honest witness for this: real entry, real indirection.
    pub fn empty_record_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        let pre = self.head.a_layer.pre;
        for row in &self.a {
            let mut k = 0usize;
            for (i, cls) in row.cls.iter().enumerate() {
                if *cls == Class::Outside.digit() {
                    continue;
                }
                if *cls == Class::Empty.digit() && row.post[k] != pre {
                    bad.push(format!(
                        "A ({:02x},{:02x}) empty record wrote {:02x?}, entry {:02x?}",
                        row.group,
                        (i * row.stride) as u8,
                        row.post[k],
                        pre
                    ));
                }
                k += 1;
            }
        }
        bad
    }

    /// Every B/C/E/F layer against the model, using the row pointer the
    /// producer handed to the loader.
    pub fn sweep_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for layer in self
            .b
            .iter()
            .chain(self.c.iter())
            .chain(self.e.iter())
            .chain(self.f.iter())
        {
            bad.extend(layer.divergences(self.head.row_ram));
        }
        bad
    }

    /// Row-index stride of a sweep layer's rows is 1; the swept *values* come
    /// out of the rows themselves, so this only guards the encoding.
    pub fn sweep_shape_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for layer in self
            .b
            .iter()
            .chain(self.c.iter())
            .chain(self.e.iter())
            .chain(self.f.iter())
        {
            for r in &layer.rows {
                if r.observed.len() != layer.cols.len() {
                    bad.push(format!(
                        "{} row ({:02x},{:02x}) carries {} bytes for {} columns",
                        layer.tag,
                        r.v0,
                        r.v1,
                        r.observed.len(),
                        layer.cols.len()
                    ));
                }
            }
            if layer.rows.is_empty() {
                bad.push(format!("{} layer carries no rows", layer.tag));
            }
        }
        bad
    }

    /// The D layer: destination cell = `X + base`, so this is where "X indexes
    /// the destination, Y indexes the operand" is actually diffed. The D layer
    /// shares the A layer's fixed operands and entry `$04` — the producer feeds
    /// both layers from one constant set, and the header states it once.
    pub fn d_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for r in &self.d {
            if r.cls == Class::Outside.digit() {
                continue;
            }
            let rec = if r.row_ptr == 0 {
                [0u8; 8]
            } else {
                self.row_at(r.row_ptr)
            };
            let alias = alias_cell(r.x).map(|c| (c, self.group_low(r.group)));
            let l = Load {
                x: r.x,
                bf: r.group,
                c7: r.c7,
                cam: self.head.a_layer.cam,
                base: self.head.a_layer.base,
                s04: self.head.a_layer.s04,
                rec: &rec,
                pre: r.pre,
                alias,
            };
            let got = record::load(r.row_ptr, &l);
            if got.shape != r.shape {
                bad.push(format!(
                    "D group {:02x} row {:02x} X {} shape model={} machine={}",
                    r.group, r.row_idx, r.x, got.shape, r.shape
                ));
            }
            if got.carry != r.carry {
                bad.push(format!(
                    "D group {:02x} row {:02x} X {} carry model={} machine={}",
                    r.group, r.row_idx, r.x, got.carry, r.carry
                ));
            }
            if got.s04 != r.s04 {
                bad.push(format!(
                    "D group {:02x} row {:02x} X {} $04 model={:02x} machine={:02x}",
                    r.group, r.row_idx, r.x, got.s04, r.s04
                ));
            }
            if got.post != r.post {
                bad.push(format!(
                    "D group {:02x} row {:02x} X {} cells model={:02x?} machine={:02x?}",
                    r.group, r.row_idx, r.x, got.post, r.post
                ));
            }
        }
        bad
    }

    /// The `$04` bit pair the header states: `X == 0` moves bits 7:6, anything
    /// else moves bits 5:4. Read off the D layer, which sweeps `X`.
    pub fn m4_bit_pairs_hold(&self) -> bool {
        self.d.iter().all(|r| {
            // Entry mask plus the two stage bits, and nothing else: $04 starts
            // at zero on every D point, so the exit value *is* the rule.
            let front = if r.x == 0 { 0x40 } else { 0x10 };
            let back = if r.x == 0 { 0x80 } else { 0x20 };
            let want = (u8::from(r.shape & record::shape::FRONT != 0) * front)
                | (u8::from(r.shape & record::shape::BACK != 0) * back);
            r.s04 == want
        })
    }

    /// Points per class, as this reader counts them from the layer rows.
    pub fn counted_classes(&self) -> Classes {
        let mut c = Classes {
            empty: 0,
            present: 0,
            outside: 0,
            unknown: 0,
        };
        for row in &self.a {
            for (i, cls) in row.cls.iter().enumerate() {
                match cls {
                    b'z' => c.empty += 1,
                    b'p' => c.present += 1,
                    _ => c.outside += 1,
                }
                // Same rule as the producer's: unknown means the row pointer
                // itself could not be read out of the window, whichever of the
                // two indirections failed.
                match self.resolve(row.group, (i * row.stride) as u8) {
                    None => c.unknown += 1,
                    Some(a) if a.row.is_none() => c.unknown += 1,
                    _ => {}
                }
            }
        }
        c
    }

    /// Total A-layer points.
    pub fn a_points(&self) -> usize {
        self.a.iter().map(|r| r.cls.len()).sum()
    }

    /// Total points across every layer of the golden.
    pub fn points(&self) -> usize {
        let sweeps = self
            .b
            .iter()
            .chain(self.c.iter())
            .chain(self.e.iter())
            .chain(self.f.iter())
            .map(|l| l.rows.len())
            .sum::<usize>();
        self.a_points() + sweeps + self.d.len()
    }

    /// The eight record bytes at a row pointer. Only legal for `p` points; a
    /// caller that asks for anything else is asking the golden for bytes it
    /// does not carry, so this asserts rather than guessing zeros.
    pub fn row_at(&self, rp: u16) -> [u8; 8] {
        assert!(
            self.raw.row_at(rp).is_some(),
            "row pointer {rp:04x} is outside the committed window"
        );
        self.raw.row_at(rp).expect("inside the window")
    }

    /// Group base low byte, i.e. the value the `$29` store leaves behind.
    pub fn group_low(&self, bf: u8) -> u8 {
        let a = TAB.wrapping_add(record::index_of(bf));
        let i = usize::from(a) - usize::from(self.raw.lo);
        self.raw.bytes[i]
    }
}

/// Is a row pointer decidable from the committed window (eight bytes readable)?
fn hex_n(s: &str, digits: usize, what: &str) -> u16 {
    assert_eq!(
        s.len(),
        digits,
        "{what} must be {digits} hex digits, got {s:?}"
    );
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: {e}"))
}

fn hex_byte(s: &str, what: &str) -> u8 {
    hex_n(s, 2, what) as u8
}

/// An array of bytes. The golden spells most of its bytes as two-digit hex
/// strings, but the header's fixed operand pairs as JSON numbers, so both
/// spellings are read and anything else is a corrupt golden. The rule is stated
/// once here rather than being guessed per field.
fn hex_array(v: &serde_json::Value, n: usize, what: &str) -> Vec<u8> {
    let a = v
        .as_array()
        .unwrap_or_else(|| panic!("{what} must be an array of {n} bytes"));
    assert_eq!(a.len(), n, "{what} holds {n} entries");
    a.iter()
        .map(|e| match e {
            serde_json::Value::String(h) => hex_byte(h, what),
            serde_json::Value::Number(m) => {
                let m = m.as_u64().unwrap_or_else(|| panic!("{what}: {m}"));
                u8::try_from(m).unwrap_or_else(|_| panic!("{what}: {m} does not fit a byte"))
            }
            other => panic!("{what}: {other} is neither a hex string nor a byte"),
        })
        .collect()
}

/// Read a number that *is* the value, e.g. one element of an array. The label
/// still names where it came from, for the panic message only.
fn direct(v: &serde_json::Value, what: &str) -> u64 {
    v.as_u64()
        .unwrap_or_else(|| panic!("{what} must be an integer, in {v}"))
}

fn hex_bytes(hex: &str, what: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "{what} must hold whole bytes");
    let b = hex.as_bytes();
    (0..b.len() / 2)
        .map(|i| {
            let t = std::str::from_utf8(&b[i * 2..i * 2 + 2]).expect("ascii hex");
            u8::from_str_radix(t, 16).unwrap_or_else(|e| panic!("{what}: {e}"))
        })
        .collect()
}

/// Read a number out of a record, where the label **is** the lookup path:
/// `"head.exec"` reads field `exec` of the record handed in. A label without a
/// dot is a mistake waiting to happen, so it is not accepted — use [`direct`]
/// for a value that is already the number itself.
fn num(v: &serde_json::Value, what: &str) -> u64 {
    let mut cur = v;
    if let Some((_, field)) = what.split_once('.') {
        assert!(!field.contains('.'), "{what} walks one field at a time");
        cur = &cur[field];
    } else {
        panic!("{what} names no field");
    }
    cur.as_u64()
        .unwrap_or_else(|| panic!("{what} must be an integer, in {v}"))
}

fn read_spec(v: &serde_json::Value) -> Spec {
    let vmask = v["vmask"]
        .as_array()
        .expect("spec.vmask is a pair of bitmasks");
    assert_eq!(vmask.len(), 2, "spec.vmask is a pair");
    let into = match v["into"].as_str().expect("spec.into") {
        "none" => Into::None,
        "camlo" => Into::CamLo,
        "camhi" => Into::CamHi,
        // The producer's own spelling of the base leg; both are accepted so a
        // rename cannot silently re-point a layer at the wrong operand.
        "baselo" | "basclo" => Into::BaseLo,
        other => panic!("unknown spec.into {other:?}"),
    };
    let pre = hex_array(&v["pre"], 12, "spec.pre");
    let rec = hex_array(&v["rec"], 8, "spec.rec");
    let cam = hex_array(&v["cam"], 2, "spec.cam");
    let base = hex_array(&v["base"], 2, "spec.base");
    Spec {
        x: num(v, "spec.x") as u8,
        c7: hex_byte(v["c7"].as_str().expect("spec.c7"), "spec.c7"),
        cam: [cam[0], cam[1]],
        base: [base[0], base[1]],
        pre: pre.try_into().expect("12 pre cells"),
        rec: rec.try_into().expect("8 record bytes"),
        vmask: [
            direct(&vmask[0], "spec.vmask[0]") as u16,
            direct(&vmask[1], "spec.vmask[1]") as u16,
        ],
        pmask: num(v, "spec.pmask") as u16,
        into,
    }
}

fn read_sweep(kind: &'static str, v: &serde_json::Value) -> SweepLayer {
    let cols: Vec<usize> = v["cols"]
        .as_array()
        .expect("layer.cols")
        .iter()
        .map(|c| direct(c, "layer.col") as usize)
        .collect();
    for c in &cols {
        assert!(*c < 12, "layer column {c} is not one of the twelve cells");
    }
    let two = v.get("two").and_then(|t| t.as_bool()).unwrap_or(false);
    let n = num(v, "layer.n") as usize;
    let hex = v["rows"].as_str().expect("layer.rows");
    let width = if two { 2 } else { 1 } + cols.len();
    assert_eq!(
        hex.len(),
        n * width * 2,
        "{kind} rows must be {n} rows of {width} bytes"
    );
    let bytes = hex_bytes(hex, "layer.rows");
    let fixed_v0 = if two {
        0
    } else {
        u8::try_from(num(v, "layer.v0")).expect("layer.v0 fits u8")
    };
    let mut rows = Vec::with_capacity(n);
    for i in 0..n {
        let off = i * width;
        let (v0, rest) = if two {
            (bytes[off], &bytes[off + 1..off + width])
        } else {
            (fixed_v0, &bytes[off..off + width])
        };
        rows.push(SweepRow {
            v0,
            v1: rest[0],
            observed: rest[1..].to_vec(),
        });
    }
    SweepLayer {
        kind,
        tag: v["tag"].as_str().unwrap_or("").to_owned(),
        spec: read_spec(&v["spec"]),
        cols,
        two,
        rows,
    }
}

/// Read the golden. Anything malformed is a corrupt golden: panic.
pub fn read_record_grid<P: AsRef<Path>>(path: P) -> RecordGrid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("record grid golden {} missing: {e}", path.display()));
    let mut head: Option<Head> = None;
    let mut raw: Option<Raw> = None;
    let mut a: Vec<ARow> = Vec::new();
    let mut b: Vec<SweepLayer> = Vec::new();
    let mut c: Vec<SweepLayer> = Vec::new();
    let mut e: Vec<SweepLayer> = Vec::new();
    let mut f: Vec<SweepLayer> = Vec::new();
    let mut d: Vec<DRow> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                let cells = hex_array(&v["cells"], 12, "head.cells");
                let idx = &v["idxCells"];
                let cam = hex_array(&idx["cam"], 2, "head.idxCells.cam");
                let base = hex_array(&idx["base"], 2, "head.idxCells.base");
                let cls = &v["classes"];
                let al = &v["aLayer"];
                let al_cam = hex_array(&al["cam"], 2, "head.aLayer.cam");
                let al_base = hex_array(&al["base"], 2, "head.aLayer.base");
                let miss = v["instr"]["miss"]
                    .as_array()
                    .expect("head.instr.miss")
                    .iter()
                    .map(|m| hex_n(m.as_str().expect("miss addr"), 4, "head.instr.miss"))
                    .collect();
                head = Some(Head {
                    contract: v["chan"].as_str().expect("head.chan").to_owned(),
                    rom_md5: v["rom"].as_str().expect("head.rom").to_owned(),
                    sampled: v["quick"].as_bool().expect("head.quick"),
                    prg_block: num(&v, "head.prgBlock") as u8,
                    entry_full: hex_n(v["entry"]["full"].as_str().expect("head.entry"), 4, "entry"),
                    entry_loader: hex_n(
                        v["entry"]["loader"].as_str().expect("head.entry"),
                        4,
                        "entry",
                    ),
                    span_lo: hex_n(v["span"][0].as_str().expect("head.span"), 4, "span lo"),
                    span_hi: hex_n(v["span"][1].as_str().expect("head.span"), 4, "span hi"),
                    exit_loaded: hex_n(v["exits"]["loaded"].as_str().expect("exit"), 4, "exit"),
                    exit_empty: hex_n(v["exits"]["empty"].as_str().expect("exit"), 4, "exit"),
                    cells: cells.try_into().expect("12 cells"),
                    cell_role: v["cellRole"]
                        .as_array()
                        .expect("head.cellRole")
                        .iter()
                        .map(|s| s.as_str().expect("role").to_owned())
                        .collect(),
                    sentinel: hex_byte(v["sentinel"].as_str().expect("head.sentinel"), "sentinel"),
                    idx_cells: IdxCells {
                        slot_cell: hex_byte(
                            idx["slotCell"].as_str().expect("idx.slotCell"),
                            "idx.slotCell",
                        ),
                        slot_x: hex_byte(idx["slotX"].as_str().expect("idx.slotX"), "idx.slotX"),
                        m4: hex_byte(idx["m4"].as_str().expect("idx.m4"), "idx.m4"),
                        bf: hex_byte(idx["bf"].as_str().expect("idx.bf"), "idx.bf"),
                        c7: hex_byte(idx["c7"].as_str().expect("idx.c7"), "idx.c7"),
                        cam: [cam[0], cam[1]],
                        base: [base[0], base[1]],
                    },
                    m4_rule: v["m4Rule"].as_str().expect("head.m4Rule").to_owned(),
                    polarity: v["polarity"].as_str().expect("head.polarity").to_owned(),
                    classes: Classes {
                        empty: num(cls, "classes.z") as usize,
                        present: num(cls, "classes.p") as usize,
                        outside: num(cls, "classes.w") as usize,
                        unknown: num(cls, "classes.rpUnknown") as usize,
                    },
                    a_layer: ALayer {
                        slot: num(al, "aLayer.slot") as u8,
                        x: num(al, "aLayer.x") as u8,
                        cam: [al_cam[0], al_cam[1]],
                        base: [al_base[0], al_base[1]],
                        s04: num(al, "aLayer.s04") as u8,
                        pre: hex_array(&al["pre"], 12, "aLayer.pre")
                            .try_into()
                            .expect("12 pre cells"),
                    },
                    row_ram: hex_n(
                        v["loaderLayer"]["rowRam"].as_str().expect("head.rowRam"),
                        4,
                        "head.rowRam",
                    ),
                    loader_note: v["loaderLayer"]["note"]
                        .as_str()
                        .expect("head.loaderLayer.note")
                        .to_owned(),
                    instr_starts: num(&v["instr"], "instr.starts") as usize,
                    instr_miss: miss,
                    executed: num(&v, "head.exec") as usize,
                    gates_pass: num(&v["gates"], "gates.pass") as usize,
                    gates_fail: num(&v["gates"], "gates.fail") as usize,
                });
            }
            "raw" => {
                let lo = hex_n(v["lo"].as_str().expect("raw.lo"), 4, "raw.lo");
                let hi = hex_n(v["hi"].as_str().expect("raw.hi"), 4, "raw.hi");
                let bytes = hex_bytes(v["hex"].as_str().expect("raw.hex"), "raw.hex");
                assert_eq!(
                    bytes.len(),
                    usize::from(hi) - usize::from(lo),
                    "raw line must cover exactly [lo, hi)"
                );
                assert!(raw.is_none(), "one raw line only");
                raw = Some(Raw::new(lo, bytes));
            }
            "A" => {
                let cls = v["cls"].as_str().expect("A.cls").as_bytes().to_vec();
                let rp_hex = v["rp"].as_str().expect("A.rp");
                let carry = v["c"].as_str().expect("A.c");
                assert_eq!(rp_hex.len(), cls.len() * 4, "A.rp is 2 bytes per point");
                assert_eq!(carry.len(), cls.len(), "A.c is one digit per point");
                let s04_hex = v["s"].as_str().expect("A.s");
                let post_hex = v["p"].as_str().expect("A.p");
                let decidable = cls.iter().filter(|c| **c != b'w').count();
                assert_eq!(
                    s04_hex.len(),
                    decidable * 2,
                    "A.s carries one byte per decidable point"
                );
                assert_eq!(
                    post_hex.len(),
                    decidable * 24,
                    "A.p carries twelve bytes per decidable point"
                );
                let rp = (0..cls.len())
                    .map(|i| hex_n(&rp_hex[i * 4..i * 4 + 4], 4, "A.rp"))
                    .collect::<Vec<u16>>();
                let sb = hex_bytes(s04_hex, "A.s");
                let pb = hex_bytes(post_hex, "A.p");
                let mut post = Vec::with_capacity(decidable);
                for i in 0..decidable {
                    post.push(<[u8; 12]>::try_from(&pb[i * 12..i * 12 + 12]).expect("12 bytes"));
                }
                a.push(ARow {
                    group: num(&v, "A.g") as u8,
                    stride: num(&v, "A.stride") as usize,
                    cls,
                    rp,
                    carry: carry.as_bytes().iter().map(|c| *c == b'1').collect(),
                    s04: sb,
                    post,
                });
            }
            "B1" => b.push(read_sweep("B1", &v)),
            t @ ("C1" | "C2" | "C3") => {
                let kind: &'static str = match t {
                    "C1" => "C1",
                    "C2" => "C2",
                    _ => "C3",
                };
                c.push(read_sweep(kind, &v));
            }
            "D" => {
                let rows = v["rows"].as_array().expect("D.rows");
                assert_eq!(rows.len(), num(&v, "D.n") as usize, "D.n counts the rows");
                for r in rows {
                    let post = hex_array(&r["post"], 12, "D.post");
                    let pre = hex_array(&r["pre"], 12, "D.pre");
                    d.push(DRow {
                        group: hex_byte(r["g"].as_str().expect("D.g"), "D.g"),
                        row_idx: hex_byte(r["r"].as_str().expect("D.r"), "D.r"),
                        x: num(r, "D.x") as u8,
                        c7: hex_byte(r["c7"].as_str().expect("D.c7"), "D.c7"),
                        cls: r["cls"].as_str().expect("D.cls").as_bytes()[0],
                        shape: num(r, "D.shape") as u8,
                        carry: r["c"].as_str().expect("D.c") == "1",
                        s04: hex_byte(r["s04"].as_str().expect("D.s04"), "D.s04"),
                        pre: pre.try_into().expect("12 pre cells"),
                        row_ptr: hex_n(r["row"].as_str().expect("D.row"), 4, "D.row"),
                        post: post.try_into().expect("12 post cells"),
                    });
                }
            }
            "E" => e.push(read_sweep("E", &v)),
            "F" => f.push(read_sweep("F", &v)),
            other => panic!("unknown golden record {other:?}"),
        }
    }
    let head = head.expect("golden carries a head line");
    assert_eq!(head.contract, CONTRACT, "unexpected contract");
    assert_eq!(
        (head.span_lo, head.span_hi),
        (SPAN_LO, SPAN_HI),
        "golden span must match the crate's constants"
    );
    assert_eq!(
        (head.entry_full, head.entry_loader),
        (ENTRY_FULL, ENTRY_LOADER),
        "golden entries must match the crate's constants"
    );
    assert_eq!(
        (head.exit_loaded, head.exit_empty),
        (EXIT_LOADED, EXIT_EMPTY),
        "golden exits must match the crate's constants"
    );
    assert_eq!(head.cells, CELLS, "cell order must match the crate's CELLS");
    let raw = raw.expect("golden carries the raw ROM window");
    assert_eq!(raw.lo, TAB, "the raw window starts at the group-base table");
    RecordGrid {
        head,
        raw,
        a,
        b,
        c,
        e,
        f,
        d,
    }
}

/// The `raw` window carried by the **P5c6** tape (`dd2-record-domain/v1`).
///
/// Both goldens commit the same `$B4D2..$C000` window; reading it here lets the
/// test diff two independently produced files instead of trusting either one.
/// Anything malformed is a corrupt golden: panic.
pub fn read_record_domain_raw<P: AsRef<Path>>(path: P) -> Raw {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("record domain golden {} missing: {e}", path.display()));
    let mut found: Option<Raw> = None;
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        if v["t"].as_str() != Some("raw") {
            continue;
        }
        // That golden spells its bounds "$b4d2"; this one spells them "b4d2".
        let digits = |t: &str| t.trim_start_matches('$').to_owned();
        let lo = hex_n(&digits(v["lo"].as_str().expect("raw.lo")), 4, "raw.lo");
        let hi = hex_n(&digits(v["hi"].as_str().expect("raw.hi")), 4, "raw.hi");
        let bytes = hex_bytes(v["hex"].as_str().expect("raw.hex"), "raw.hex");
        assert_eq!(bytes.len(), usize::from(hi) - usize::from(lo), "raw span");
        assert!(found.is_none(), "one raw line only");
        found = Some(Raw::new(lo, bytes));
    }
    found.expect("the record domain golden carries a raw line")
}

/// Locate the grid golden (env override `DD2_RECORD_GRID`, else repo-relative).
pub fn default_record_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_RECORD_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_record_grid_v1.jsonl")
}

/// The P5c6 tape this golden cross-checks its ROM window against.
pub fn default_record_domain_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_RECORD_DOMAIN") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_record_domain_v1.jsonl")
}
