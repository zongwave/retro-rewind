//! Reader and replay for the `dd2-rowinterp-grid/v1` golden — the record-row
//! interpreter's three machine stations (`sprite_attr_dispatch_patch` at
//! `$AE21`, `attr_vector_jmpi` at `$AE66`, `post_dispatch_patch` at `$AE38`)
//! executed on the plain 6502 interpreter over stratified input domains — plus
//! `dd2-rowinterp-live/v1`, the same three stations observed on the real call
//! tapes.
//!
//! **No `R-*` name appears in this file, and none should be added.** The three
//! stations are machine plumbing (see [`crate::rowinterp`]), so a pass here is a
//! statement about machine behaviour and nothing here reaches
//! [`crate::Game::tick`].
//!
//! Division of evidence, which this reader deliberately cannot bridge on its
//! own: the *JS* producer owns the attribution questions (which site entered a
//! station, which point belongs to which layer, that the machine and its model
//! agree point by point); this reader owns only the numeric/behavioural rule —
//! "given this planted context, the station leaves these cells with these values
//! and this many steps". A clean replay here says nothing about whether any of
//! those contexts can occur in a real game.
//!
//! Like the seventh and eighth channels, layer metadata is duplicated on
//! purpose (`head.layers` and the layer row) and cross-checked here rather than
//! trusted; `head.bad` must be zero, and the golden ships one `raw` segment
//! covering the whole logical ROM viewport `$8000..$FFFF` so a reader can
//! reproduce every ROM read without a ROM image.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use serde_json::Value;

use crate::rowinterp::{self, Ctx, Ru};

/// Channel name, as the golden's `head.chan`.
pub const CONTRACT: &str = "dd2-rowinterp-grid/v1";
/// Companion live channel.
pub const LIVE_CONTRACT: &str = "dd2-rowinterp-live/v1";
/// Every context key the golden encodes (`head.fixEncoding`).
pub const CTX_KEYS: [&str; 31] = [
    "v0e",
    "x11",
    "y12",
    "v04",
    "v05",
    "sp",
    "c43",
    "c4a",
    "crow0",
    "row1",
    "row4",
    "row5",
    "cE7",
    "cC1",
    "ptReal",
    "ptLo",
    "ptHi",
    "atLo",
    "atHi",
    "zp29",
    "zp2a",
    "idPat",
    "rowPatOn",
    "attrPatOn",
    "fill",
    "junk",
    "status",
    "lo",
    "hi",
    "row",
    "rs",
];

/// One node of a station's node table (`head.nodes`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub a: u16,
    pub n: u8,
    pub kind: String,
    pub taken: Option<u16>,
    pub next: Option<u16>,
}

/// One station's declared shape (`head.rout`).
#[derive(Clone, Debug)]
pub struct Routine {
    pub name: String,
    pub entry: u16,
    pub span: (u16, u16),
    pub ranges: Vec<(u16, u16)>,
    pub cells: Vec<u8>,
    pub exit: Vec<(String, u16)>,
    pub code_width: usize,
}

/// `head.layers` entry for one layer.
#[derive(Clone, Debug)]
pub struct LayerHead {
    pub id: String,
    pub ru: String,
    pub n: usize,
    pub path: bool,
    pub tags: bool,
    pub bad: usize,
    pub cls: Vec<(String, usize)>,
    pub fields: Vec<(String, usize)>,
    pub fix: Value,
}

/// One layer row.
#[derive(Clone, Debug)]
pub struct Layer {
    pub id: String,
    pub ru: Ru,
    pub n: usize,
    pub path: bool,
    pub fields: Vec<(String, usize)>,
    pub fix: Value,
    pub inp: String,
    pub codes: String,
    pub paths: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
}

impl Layer {
    /// Hex width of one point's code.
    pub fn code_width(&self) -> usize {
        rowinterp::code_width(self.ru)
    }
    /// Hex width of one point's `inp`.
    pub fn inp_width(&self) -> usize {
        self.fields.iter().map(|(_, w)| w).sum()
    }
    /// The golden's code for point `i`.
    pub fn code(&self, i: usize) -> &str {
        let w = self.code_width();
        &self.codes[i * w..i * w + w]
    }
    /// The machine's node path for point `i`, if this layer recorded paths.
    pub fn path(&self, i: usize) -> Option<&str> {
        self.paths.as_ref().map(|p| p[i].as_str())
    }
}

/// One `raw` segment of the golden.
#[derive(Clone, Debug)]
pub struct RawSeg {
    pub lo: u32,
    pub hi: u32,
    pub bytes: Vec<u8>,
}

/// The grid golden.
#[derive(Clone, Debug)]
pub struct Grid {
    pub contract: String,
    pub batch: String,
    pub rom: String,
    pub prg_block: u8,
    pub status0: u8,
    pub junk_seed: u32,
    pub ret: u16,
    pub routines: Vec<(Ru, Routine)>,
    /// `head.nodes`, per station, in golden order.
    pub nodes: Vec<(Ru, Vec<Node>)>,
    /// `head.romPatch`: the two regions the producer restores per point.
    pub rom_patch: Vec<(u16, usize)>,
    /// `head.realTable`.
    pub real_table: RealTable,
    /// The golden's `raw` segments; the replay needs exactly one, the viewport.
    pub raw: Vec<RawSeg>,
    /// `head.layers`, kept so a test can quote the producer's own bookkeeping.
    pub layer_heads: Vec<LayerHead>,
    pub layers: Vec<Layer>,
    pub counts: Counts,
    pub not_judged: Vec<String>,
    pub gate_names: Vec<String>,
    pub gates: (usize, usize),
}

/// `head.realTable` — the real attribute-vector table in ROM.
#[derive(Clone, Debug)]
pub struct RealTable {
    pub addr: u16,
    pub bytes: usize,
    pub entries: usize,
    pub values: Vec<u16>,
    pub rts0: usize,
}

/// `head.counts`.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub points: usize,
    pub layers: usize,
    pub machine: Vec<(String, usize)>,
    pub instrs: Vec<(String, usize)>,
    pub trans: Vec<(String, usize)>,
}

impl Grid {
    /// Look up a layer by id.
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }
    /// A station's declared shape.
    pub fn routine(&self, ru: Ru) -> &Routine {
        &self
            .routines
            .iter()
            .find(|(k, _)| *k == ru)
            .expect("routine")
            .1
    }
    /// A station's node table.
    pub fn node_table(&self, ru: Ru) -> &[Node] {
        &self.nodes.iter().find(|(k, _)| *k == ru).expect("nodes").1
    }
    /// Index of a node address in a station's table, as `paths` spells it.
    pub fn node_index(&self, ru: Ru, a: u16) -> usize {
        self.node_table(ru)
            .iter()
            .position(|n| n.a == a)
            .unwrap_or_else(|| panic!("{}: ${a:04x} is not a node start", ru.as_str()))
    }
    /// The golden's logical ROM viewport, shared with every planted [`Ctx`].
    pub fn viewport(&self) -> Rc<Vec<u8>> {
        assert_eq!(
            self.raw.len(),
            1,
            "the golden must ship exactly one raw segment"
        );
        let seg = &self.raw[0];
        assert_eq!(
            (seg.lo, seg.hi),
            (
                u32::from(rowinterp::ROM_LO),
                u32::from(rowinterp::ROM_LO) + rowinterp::ROM_N as u32
            ),
            "the raw segment must be the whole logical ROM viewport"
        );
        Rc::new(seg.bytes.clone())
    }
    /// Byte at a viewport address, for tests that read the golden's ROM directly.
    pub fn rom_byte(&self, a: u16) -> u8 {
        let seg = &self.raw[0];
        let i = u32::from(a)
            .checked_sub(seg.lo)
            .expect("address below the raw segment");
        seg.bytes[usize::try_from(i).expect("address above the raw segment")]
    }
    /// Rebuild point `i` of `layer`'s planted context.
    pub fn ctx(&self, layer: &Layer, i: usize) -> Ctx {
        let per = layer.inp_width();
        assert_eq!(
            layer.inp.len(),
            per * layer.n,
            "layer {}: inp length {} is not {} points x {per}",
            layer.id,
            layer.inp.len(),
            layer.n
        );
        decode_ctx(
            layer.ru,
            &layer.fix,
            &layer.fields,
            &layer.inp[i * per..(i + 1) * per],
            self.junk_seed,
            &layer.id,
            i,
        )
    }
}

/// What a full replay found.
#[derive(Clone, Debug, Default)]
pub struct Replay {
    /// Points rebuilt and judged.
    pub points: usize,
    /// Points whose recomputed code differs from the golden's.
    pub mismatch: usize,
    /// First mismatch, as `layer#i want=… got=…`.
    pub first: Option<String>,
    /// Points whose layer recorded a node path.
    pub path_checked: usize,
    /// Points whose model node sequence differs from the machine's.
    pub path_mismatch: usize,
    /// Points where the golden's own path disagrees with its step count.
    pub path_steps_bad: usize,
    /// Points whose recomputed write face leaves the station's declared set.
    pub face_bad: usize,
}

/// Replay every grid point through [`crate::rowinterp`].
pub fn replay(grid: &Grid) -> Replay {
    let viewport = grid.viewport();
    let mut r = Replay::default();
    for layer in &grid.layers {
        let ru = layer.ru;
        let table = grid.node_table(ru);
        for i in 0..layer.n {
            r.points += 1;
            let ctx = grid.ctx(layer, i);
            let mut mem = rowinterp::plant(&ctx, Rc::clone(&viewport));
            // The producer's G7 derives the patch tail's allowed set from the
            // *entry* `$11` after planting, not from the context field: a
            // planted cell may land on `$11` itself and shift the set. It must
            // be read before the run, because the patch tail overwrites `$11`
            // through the `$4A,x` alias exactly at `x = $C7`.
            let x_entry = rowinterp::planted_x11(&mem);
            // One run per point: the code string, the node sequence and the
            // write face must come from the same decisions, or two checks could
            // cancel each other's disagreements out.
            let out = rowinterp::run(&mut mem, ru, ctx.sp);
            let got = out.code(ru);
            let want = layer.code(i);
            if got != want {
                r.mismatch += 1;
                if r.first.is_none() {
                    r.first = Some(format!("{}#{} want={want} got={got}", layer.id, i));
                }
            }
            let allowed = rowinterp::write_face(ru, x_entry);
            if !rowinterp::face_allowed(&out.face, &allowed) {
                r.face_bad += 1;
            }
            if let Some(path) = layer.path(i) {
                r.path_checked += 1;
                let model = model_path(&out.nodes, table);
                if model != path {
                    r.path_mismatch += 1;
                }
                let sum: usize = path
                    .chars()
                    .filter(|c| *c != '?')
                    .map(|c| {
                        let idx = c.to_digit(10).expect("node index digit") as usize;
                        usize::from(table[idx].n)
                    })
                    .sum();
                let steps = usize::from(u8::from_str_radix(&want[1..3], 16).expect("steps hex"));
                if sum != steps {
                    r.path_steps_bad += 1;
                }
            }
        }
    }
    r
}

/// The golden's `paths` encoding for a model node sequence: one character per
/// *executed instruction*, the node's index at its first instruction and `?`
/// for the rest (the producer maps each executed PC through its node table).
pub fn model_path(nodes: &[u16], table: &[Node]) -> String {
    let mut s = String::new();
    for a in nodes {
        let idx = table
            .iter()
            .position(|n| n.a == *a)
            .unwrap_or_else(|| panic!("${a:04x} is not a node start"));
        assert!(idx < 10, "node tables must stay within one digit per index");
        s.push((b'0' + idx as u8) as char);
        for _ in 1..usize::from(table[idx].n) {
            s.push('?');
        }
    }
    s
}

/// Live-band golden: distinct entry contexts harvested from the call tapes.
#[derive(Clone, Debug)]
pub struct Live {
    pub contract: String,
    pub rom: String,
    /// Judged calls per station, plus the external `attrjmpi` site total.
    pub calls: (usize, usize, usize, usize),
    pub rows: Vec<LiveRow>,
    pub tapes: Vec<TapeRow>,
    /// `head.notCounted`, verbatim.
    pub not_counted: Vec<(String, usize)>,
}

/// One distinct call context, with the three recorded windows verbatim.
#[derive(Clone, Debug)]
pub struct LiveRow {
    pub ru: Ru,
    pub tape: String,
    /// Times this context was seen in the band.
    pub n: usize,
    pub sig: String,
    pub sp: u8,
    pub v0e: u8,
    pub x11: u8,
    pub y12: u8,
    pub v04: u8,
    pub v05: u8,
    pub lo: Vec<u8>,
    pub hi: Vec<u8>,
    pub row: Vec<u8>,
    /// Steps the *producer's* model counted; a cross-language model check, not
    /// the judgement (the judgement is `obs`/`disp`/`postPc`, which are tape
    /// observations).
    pub steps: usize,
    /// Observed destination-cell finals, in [`rowinterp::cells`] order.
    pub obs: Vec<u8>,
    /// Observed dispatch target (dispatch stations only).
    pub disp: Option<u16>,
    /// Observed `rts` target (patch tail only).
    pub post_pc: Option<u16>,
    /// The patch tail's effective X and its entry stack top, as recorded.
    pub x: Option<u8>,
    pub stk: [u8; 2],
}

/// Per-tape counters, as the producer left them.
#[derive(Clone, Debug)]
pub struct TapeRow {
    pub name: String,
    pub judged: [usize; 3],
    pub uniq: [usize; 3],
    /// Every `*Bad*`/`*Conflict*` counter on the row, summed.
    pub bad_total: usize,
}

impl Live {
    /// Rows of one station.
    pub fn rows_of(&self, ru: Ru) -> impl Iterator<Item = &LiveRow> {
        self.rows.iter().filter(move |r| r.ru == ru)
    }
    /// Rebuild a row's planted context: recorded windows only, no styles, no
    /// junk, and the row-pointer table read from real ROM.
    pub fn ctx(&self, row: &LiveRow) -> Ctx {
        let mut ctx = Ctx {
            ru: row.ru,
            v0e: row.v0e,
            x11: row.x11,
            y12: row.y12,
            v04: row.v04,
            v05: row.v05,
            sp: row.sp,
            pt_real: true,
            junk: None,
            fill: None,
            id_pat: false,
            row_pat_on: false,
            attr_pat_on: false,
            lo: Some(row.lo.clone()),
            hi: Some(row.hi.clone()),
            row: Some(row.row.clone()),
            ..Ctx::default()
        };
        if row.ru == Ru::Postdispatch {
            // The producer seeds the real loader-arm return address through the
            // read-set, on top of the `$B400` preset.
            ctx.rs = vec![
                (0x0100 + u16::from(row.sp.wrapping_add(1)), row.stk[0]),
                (0x0100 + u16::from(row.sp.wrapping_add(2)), row.stk[1]),
            ];
        }
        ctx
    }
}

/// What a live replay found. Every counter compares the Rust model against a
/// *tape observation*, never against the producer's model.
#[derive(Clone, Debug, Default)]
pub struct LiveReplay {
    pub points: usize,
    pub dispatch_mismatch: usize,
    pub cells_mismatch: usize,
    pub post_pc_mismatch: usize,
    pub face_bad: usize,
    /// Model step counts that differ from the producer's model (cross-check).
    pub steps_mismatch: usize,
    pub first: Option<String>,
}

/// Replay the distinct live contexts through [`crate::rowinterp`]. `viewport`
/// comes from the *grid* golden; the live golden ships no ROM bytes, only the
/// same `head.rom` md5, which the caller asserts.
pub fn live_replay(live: &Live, viewport: &Rc<Vec<u8>>) -> LiveReplay {
    let mut r = LiveReplay::default();
    for row in &live.rows {
        r.points += 1;
        let ctx = live.ctx(row);
        let mut mem = rowinterp::plant(&ctx, Rc::clone(viewport));
        let x_entry = rowinterp::planted_x11(&mem);
        let out = rowinterp::run(&mut mem, row.ru, ctx.sp);
        let note = |r: &mut LiveReplay, what: String| {
            r.first.get_or_insert(what);
        };
        if out.cell_vals != row.obs {
            r.cells_mismatch += 1;
            note(
                &mut r,
                format!(
                    "{} {} want cells {} got {}",
                    row.tape,
                    row.ru.as_str(),
                    row.obs
                        .iter()
                        .map(|v| format!("{v:02x}"))
                        .collect::<String>(),
                    out.cell_vals
                        .iter()
                        .map(|v| format!("{v:02x}"))
                        .collect::<String>()
                ),
            );
        }
        match (row.ru, row.disp) {
            (Ru::Postdispatch, None) => {
                if out.post_target != row.post_pc.unwrap_or(0) {
                    r.post_pc_mismatch += 1;
                    note(
                        &mut r,
                        format!(
                            "{} postdispatch want postPc {:04x} got {:04x}",
                            row.tape,
                            row.post_pc.unwrap_or(0),
                            out.post_target
                        ),
                    );
                }
            }
            (_, Some(disp)) => {
                if out.disp != disp {
                    r.dispatch_mismatch += 1;
                    note(
                        &mut r,
                        format!(
                            "{} {} want disp {disp:04x} got {:04x}",
                            row.tape,
                            row.ru.as_str(),
                            out.disp
                        ),
                    );
                }
            }
            (_, None) => panic!(
                "live row for {} has neither disp nor postPc",
                row.ru.as_str()
            ),
        }
        let allowed = rowinterp::write_face(row.ru, x_entry);
        if !rowinterp::face_allowed(&out.face, &allowed) {
            r.face_bad += 1;
        }
        if out.steps != row.steps {
            r.steps_mismatch += 1;
        }
    }
    r
}

/// Read the grid golden.
pub fn read_rowinterp_grid<P: AsRef<Path>>(path: P) -> Grid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut head: Option<Grid> = None;
    let mut declared: HashMap<String, LayerHead> = HashMap::new();
    let mut layers: Vec<Layer> = Vec::new();
    let mut raw: Vec<RawSeg> = Vec::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => {
                let (g, heads) = read_head(&v);
                head = Some(g);
                declared = heads.into_iter().map(|h| (h.id.clone(), h)).collect();
            }
            "raw" => {
                let lo = addr32(&v["lo"], "raw.lo");
                let hi = addr32(&v["hi"], "raw.hi");
                let hex = v["hex"].as_str().expect("raw.hex");
                assert!(hi > lo, "raw segment ${lo:x}..${hi:x} is empty or reversed");
                assert_eq!(hex.len() / 2, usize::try_from(hi - lo).unwrap(), "raw size");
                raw.push(RawSeg {
                    lo,
                    hi,
                    bytes: hex_bytes(hex, "raw.hex"),
                });
            }
            "layer" => {
                let layer = read_layer(&v);
                let h = declared
                    .remove(&layer.id)
                    .unwrap_or_else(|| panic!("layer {}: not declared in head.layers", layer.id));
                assert_eq!(
                    h.ru,
                    layer.ru.as_str(),
                    "layer {}: ru differs from head.layers",
                    layer.id
                );
                assert_eq!(
                    h.n, layer.n,
                    "layer {}: n differs from head.layers",
                    layer.id
                );
                assert_eq!(
                    h.path, layer.path,
                    "layer {}: path differs from head.layers",
                    layer.id
                );
                assert_eq!(
                    h.fields, layer.fields,
                    "layer {}: fields differ from head.layers",
                    layer.id
                );
                assert_eq!(
                    h.fix, layer.fix,
                    "layer {}: fix differs from head.layers",
                    layer.id
                );
                assert_eq!(
                    h.bad, 0,
                    "layer {}: the producer itself recorded {} machine/model mismatches",
                    layer.id, h.bad
                );
                if h.tags {
                    assert!(
                        layer.tags.is_some(),
                        "layer {}: head.layers says the points are tagged but the row has none",
                        layer.id
                    );
                }
                if layer.path {
                    assert!(
                        layer.paths.is_some(),
                        "layer {}: path is declared but no paths were written",
                        layer.id
                    );
                }
                layers.push(layer);
            }
            "cov" => { /* coverage rows; the layer replay does not need them */ }
            other => panic!(
                "{}:{}: unknown grid record type {other}",
                path.display(),
                no
            ),
        }
    }
    let mut grid = head.expect("grid golden has no head row");
    grid.layer_heads = declared.values().cloned().collect();
    assert!(
        declared.is_empty(),
        "head.layers declares layers the file never wrote: {:?}",
        declared.keys().collect::<Vec<_>>()
    );
    grid.layers = layers;
    grid.raw = raw;
    assert!(!grid.raw.is_empty(), "grid golden has no raw row");
    assert_eq!(
        grid.viewport().len(),
        rowinterp::ROM_N,
        "the shipped raw segment must be exactly the logical ROM viewport"
    );
    for (a, n) in &grid.rom_patch {
        let (lo, hi) = (grid.raw[0].lo, grid.raw[0].hi);
        let (from, end) = (u32::from(*a), u32::from(*a) + *n as u32);
        assert!(
            from >= lo && end <= hi,
            "romPatch ${a:04x}+{n} is outside the shipped raw segment"
        );
    }
    assert_eq!(
        grid.layers.len(),
        grid.counts.layers,
        "head.counts.layers disagrees with the layer rows"
    );
    assert_eq!(
        grid.layers.iter().map(|l| l.n).sum::<usize>(),
        grid.counts.points,
        "head.counts.points disagrees with the layer rows"
    );
    grid
}

/// Read the live golden.
pub fn read_rowinterp_live<P: AsRef<Path>>(path: P) -> Live {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut contract = String::new();
    let mut rom = String::new();
    let mut calls = (0, 0, 0, 0);
    let mut uniq = 0usize;
    let mut rows = Vec::new();
    let mut tapes = Vec::new();
    let mut not_counted = Vec::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        // The record type is matched as a whole value, never by its first
        // character: the per-tape rows carry a numeric `t`.
        match v["t"].as_str() {
            Some("head") => {
                contract = v["chan"].as_str().expect("chan").to_string();
                rom = v["rom"].as_str().expect("rom").to_string();
                assert_eq!(contract, LIVE_CONTRACT);
                calls = (
                    num(&v["calls"]["rowinterp"], "head.calls.rowinterp"),
                    num(&v["calls"]["attrjmpi"], "head.calls.attrjmpi"),
                    num(&v["calls"]["postdispatch"], "head.calls.postdispatch"),
                    num(
                        &v["calls"]["attrjmpiExternal"],
                        "head.calls.attrjmpiExternal",
                    ),
                );
                uniq = num(&v["uniq"], "head.uniq");
                for (k, key) in [
                    ("r1Disp", "r1Disp"),
                    ("r1Cells", "r1Cells"),
                    ("r2Disp", "r2Disp"),
                    ("r2Cells", "r2Cells"),
                    ("r3Cells", "r3Cells"),
                    ("r3Pc", "r3Pc"),
                    ("scalWin", "scalWin"),
                    ("model", "model"),
                    ("conflict", "conflict"),
                ] {
                    let n = num(&v["mismatch"][key], &format!("head.mismatch.{k}"));
                    assert_eq!(
                        n, 0,
                        "the producer recorded {k} mismatch(es) in its own band"
                    );
                }
                if let Some(o) = v["notCounted"].as_object() {
                    not_counted = o
                        .iter()
                        .map(|(k, c)| (k.clone(), num(c, "head.notCounted")))
                        .collect();
                }
                let g = &v["gates"];
                assert_eq!(num(&g["fail"], "head.gates.fail"), 0, "a live gate failed");
                assert_eq!(
                    num(&g["pass"], "head.gates.pass"),
                    g["names"].as_array().expect("gate names").len(),
                    "head.gates.pass disagrees with head.gates.names"
                );
            }
            Some("u") => rows.push(read_live_row(&v)),
            Some(other) => panic!(
                "{}:{}: unknown live record type {other}",
                path.display(),
                no
            ),
            None => {
                let bad_total = v
                    .as_object()
                    .expect("tape row")
                    .iter()
                    .filter(|(k, _)| k.contains("Bad") || k.ends_with("Conflict"))
                    .map(|(_, x)| num(x, "tape counter"))
                    .sum();
                tapes.push(TapeRow {
                    name: v["name"].as_str().expect("tape name").to_string(),
                    judged: [
                        num(&v["r1"], "tape.r1"),
                        num(&v["r2"], "tape.r2"),
                        num(&v["r3"], "tape.r3"),
                    ],
                    uniq: [
                        num(&v["r1Uniq"], "tape.r1Uniq"),
                        num(&v["r2Uniq"], "tape.r2Uniq"),
                        num(&v["r3Uniq"], "tape.r3Uniq"),
                    ],
                    bad_total,
                });
            }
        }
    }
    assert!(!rows.is_empty(), "live golden has no call sites");
    assert_eq!(uniq, rows.len(), "head.uniq vs the number of rows");
    let (mut r1, mut r2, mut r3) = (0, 0, 0);
    for t in &tapes {
        assert_eq!(t.bad_total, 0, "tape {}: counters are not all zero", t.name);
        r1 += t.judged[0];
        r2 += t.judged[1];
        r3 += t.judged[2];
        for (i, ru) in [Ru::Rowinterp, Ru::Attrjmpi, Ru::Postdispatch]
            .iter()
            .enumerate()
        {
            assert!(
                t.uniq[i] <= t.judged[i],
                "tape {}: more distinct {} contexts than judged calls",
                t.name,
                ru.as_str()
            );
            let same_tape = rows.iter().filter(|r| r.tape == t.name).count();
            assert!(
                same_tape >= t.uniq[i],
                "tape {}: fewer rows for this tape than its distinct contexts",
                t.name
            );
            assert_eq!(
                rows.iter()
                    .filter(|r| r.tape == t.name && r.ru == *ru)
                    .count(),
                t.uniq[i],
                "tape {}: distinct {} contexts disagree with the rows",
                t.name,
                ru.as_str()
            );
        }
    }
    assert_eq!(
        (r1, r2, r3),
        (calls.0, calls.1, calls.2),
        "tape totals vs head.calls"
    );
    for (ru, want) in [Ru::Rowinterp, Ru::Attrjmpi, Ru::Postdispatch].iter().zip(
        tapes
            .iter()
            .map(|t| t.uniq)
            .reduce(|mut a, b| {
                for (x, y) in a.iter_mut().zip(&b) {
                    *x += y;
                }
                a
            })
            .expect("tapes"),
    ) {
        assert_eq!(
            rows.iter().filter(|r| r.ru == *ru).count(),
            want,
            "{} distinct contexts vs the tape rows",
            ru.as_str()
        );
    }
    Live {
        contract,
        rom,
        calls,
        rows,
        tapes,
        not_counted,
    }
}

fn read_live_row(v: &Value) -> LiveRow {
    let ru = Ru::parse(v["ru"].as_str().expect("row ru"));
    let obs = hex_bytes(v["obs"].as_str().expect("row obs"), "row.obs");
    let want = rowinterp::cell_count(ru);
    assert_eq!(
        obs.len(),
        want,
        "row.obs must hold {want} cells for {}",
        ru.as_str()
    );
    assert_eq!(
        v["cells"].as_str().map(|s| s.len()).unwrap_or(0),
        want * 2,
        "row.cells must hold {want} cells for {}",
        ru.as_str()
    );
    let lo = hex_bytes(v["lo"].as_str().expect("row.lo"), "row.lo");
    let hi = hex_bytes(v["hi"].as_str().expect("row.hi"), "row.hi");
    let row = hex_bytes(v["row"].as_str().expect("row.row"), "row.row");
    assert_eq!(
        lo.len(),
        rowinterp::LO_N,
        "row.lo must be the whole low window"
    );
    assert_eq!(
        hi.len(),
        rowinterp::HI_N,
        "row.hi must be the whole high window"
    );
    assert_eq!(
        row.len(),
        rowinterp::ROW_N,
        "row.row must be the whole row window"
    );
    let stk = v["stk"]
        .as_array()
        .map(|a| {
            assert_eq!(a.len(), 2, "row.stk must be two bytes");
            [byte(&a[0], "row.stk.0"), byte(&a[1], "row.stk.1")]
        })
        .unwrap_or([0, 0]);
    if ru == Ru::Postdispatch {
        assert_ne!(stk, [0, 0], "the patch tail must carry its entry stack top");
    } else {
        assert_eq!(
            v["stk"].as_array(),
            None,
            "only the patch tail carries a stack top"
        );
    }
    LiveRow {
        ru,
        tape: v["tape"].as_str().expect("row tape").to_string(),
        n: num(&v["n"], "row.n"),
        sig: v["sig"].as_str().expect("row sig").to_string(),
        sp: byte(&v["sp"], "row.sp"),
        v0e: byte(&v["v0e"], "row.v0e"),
        x11: byte(&v["x11"], "row.x11"),
        y12: byte(&v["y12"], "row.y12"),
        v04: byte(&v["v04"], "row.v04"),
        v05: byte(&v["v05"], "row.v05"),
        lo,
        hi,
        row,
        steps: num(&v["steps"], "row.steps"),
        obs,
        disp: v["disp"].as_str().map(|s| hex_n(s, 4, "row.disp")),
        post_pc: v["postPc"].as_str().map(|s| hex_n(s, 4, "row.postPc")),
        x: v["x"].as_u64().map(|x| x as u8),
        stk,
    }
}

fn read_head(v: &Value) -> (Grid, Vec<LayerHead>) {
    let chan = v["chan"].as_str().expect("chan").to_string();
    assert_eq!(chan, CONTRACT);
    let rout = &v["rout"];
    let routine = |key: &str| {
        let r = &rout[key];
        Routine {
            name: r["name"].as_str().expect("routine name").to_string(),
            entry: addr(&r["entry"], "rout.entry"),
            span: (
                addr(&r["span"][0], "rout.span.0"),
                addr(&r["span"][1], "rout.span.1"),
            ),
            ranges: r["ranges"]
                .as_array()
                .expect("routine ranges")
                .iter()
                .map(|p| {
                    (
                        addr(&p[0], "routine range lo"),
                        addr(&p[1], "routine range hi"),
                    )
                })
                .collect(),
            cells: r["cells"]
                .as_array()
                .expect("routine cells")
                .iter()
                .map(|c| addr(c, "routine cell") as u8)
                .collect(),
            exit: r["exit"]
                .as_object()
                .expect("routine exit")
                .iter()
                .map(|(k, e)| (k.clone(), addr(e, "routine exit")))
                .collect(),
            code_width: num(&r["codeWidth"], "rout.codeWidth"),
        }
    };
    let routines = vec![
        (Ru::Rowinterp, routine("rowinterp")),
        (Ru::Attrjmpi, routine("attrjmpi")),
        (Ru::Postdispatch, routine("postdispatch")),
    ];
    for (ru, r) in &routines {
        assert_eq!(
            r.code_width,
            rowinterp::code_width(*ru),
            "{}: golden code width disagrees with the crate",
            ru.as_str()
        );
        assert_eq!(
            r.cells.len(),
            rowinterp::cell_count(*ru),
            "{}: golden destination cells disagree with the crate",
            ru.as_str()
        );
        assert_eq!(
            r.entry,
            match ru {
                Ru::Rowinterp => rowinterp::ROWINTERP_ENTRY,
                Ru::Attrjmpi => rowinterp::ATTRJMPI_ENTRY,
                Ru::Postdispatch => rowinterp::POSTDISPATCH_ENTRY,
            },
            "{}: golden entry disagrees with the crate",
            ru.as_str()
        );
        let want = match ru {
            Ru::Postdispatch => ("rtsPost".to_string(), rowinterp::RTS_PC),
            _ => ("dispatch".to_string(), rowinterp::DISP_PC),
        };
        assert!(
            r.exit.contains(&want),
            "{}: golden exit is not {:?}",
            ru.as_str(),
            want
        );
    }
    let nodes = ["rowinterp", "attrjmpi", "postdispatch"]
        .iter()
        .map(|k| {
            let ru = Ru::parse(k);
            let table = v["nodes"][k].as_array().expect("node table");
            let parsed: Vec<Node> = table
                .iter()
                .map(|n| Node {
                    a: addr(&n["a"], "node.a"),
                    n: byte(&n["n"], "node.n"),
                    kind: n["kind"].as_str().expect("node kind").to_string(),
                    taken: n["taken"]
                        .as_str()
                        .map(|s| addr(&Value::String(s.to_string()), "node.taken")),
                    next: n["next"]
                        .as_str()
                        .map(|s| addr(&Value::String(s.to_string()), "node.next")),
                })
                .collect();
            let steps: Vec<u8> = parsed.iter().map(|n| n.n).collect();
            assert_eq!(
                steps,
                ru.node_steps(),
                "{}: the golden's per-node steps disagree with the crate",
                ru.as_str()
            );
            let addrs: Vec<u16> = parsed.iter().map(|n| n.a).collect();
            assert_eq!(
                addrs,
                ru.nodes(),
                "{}: the golden's node addresses disagree with the crate",
                ru.as_str()
            );
            (ru, parsed)
        })
        .collect();
    let real_table = {
        let t = &v["realTable"];
        let entries: Vec<u16> = t["values"]
            .as_array()
            .expect("realTable.values")
            .iter()
            .map(|x| hex_n(x.as_str().expect("table entry"), 4, "realTable entry"))
            .collect();
        let real = RealTable {
            addr: addr(&t["addr"], "realTable.addr"),
            bytes: num(&t["bytes"], "realTable.bytes"),
            entries: num(&t["entries"], "realTable.entries"),
            rts0: num(&t["rts0"], "realTable.rts0"),
            values: entries,
        };
        assert_eq!(
            real.addr,
            rowinterp::TBL,
            "realTable.addr is not the crate's table"
        );
        assert_eq!(
            real.bytes,
            2 * real.entries,
            "realTable width vs entry count"
        );
        assert_eq!(
            real.values.len(),
            real.entries,
            "realTable values vs entry count"
        );
        real
    };
    let rom_patch: Vec<(u16, usize)> = v["romPatch"]
        .as_array()
        .expect("romPatch")
        .iter()
        .map(|p| {
            (
                addr(&p["addr"], "romPatch.addr"),
                num(&p["n"], "romPatch.n"),
            )
        })
        .collect();
    for (a, n) in &rom_patch {
        assert_eq!(
            *n,
            rowinterp::OVERLAY_N,
            "romPatch width disagrees with the crate"
        );
        assert!(
            [*a] == [rowinterp::PTAB] || [*a] == [rowinterp::TBL],
            "romPatch region ${a:04x} is not one of the crate's two tables"
        );
    }
    assert_eq!(
        rom_patch.len(),
        2,
        "the golden must declare exactly two patch regions"
    );
    let counts = {
        let c = &v["counts"];
        let pairs = |k: &str| {
            c[k].as_object()
                .unwrap_or_else(|| panic!("head.counts.{k} must be an object"))
                .iter()
                .map(|(a, n)| (a.clone(), num(n, "head.counts")))
                .collect::<Vec<_>>()
        };
        Counts {
            points: num(&c["points"], "head.counts.points"),
            layers: num(&c["layers"], "head.counts.layers"),
            machine: pairs("machine"),
            instrs: pairs("instrs"),
            trans: pairs("trans"),
        }
    };
    let gate_names: Vec<String> = v["gates"]["names"]
        .as_array()
        .expect("gate names")
        .iter()
        .map(|s| s.as_str().expect("gate name").to_string())
        .collect();
    let gates = {
        let g = &v["gates"];
        assert_eq!(num(&g["fail"], "head.gates.fail"), 0, "a grid gate failed");
        let pass = num(&g["pass"], "head.gates.pass");
        assert_eq!(
            pass,
            gate_names.len(),
            "head.gates.pass disagrees with head.gates.names"
        );
        (pass, 0)
    };
    let not_judged = v["notJudged"]
        .as_array()
        .expect("notJudged")
        .iter()
        .map(|s| s.as_str().expect("notJudged entry").to_string())
        .collect();
    assert_eq!(
        addr(&v["ret"], "head.ret"),
        rowinterp::RET,
        "head.ret disagrees with the crate"
    );
    let grid = Grid {
        contract: chan,
        batch: v["batch"].as_str().expect("batch").to_string(),
        rom: v["rom"].as_str().expect("rom").to_string(),
        prg_block: byte(&v["prgBlock"], "head.prgBlock"),
        status0: hex_n(v["status0"].as_str().expect("status0"), 2, "head.status0") as u8,
        junk_seed: num(&v["junkSeed"], "head.junkSeed") as u32,
        ret: addr(&v["ret"], "head.ret"),
        routines,
        nodes,
        rom_patch,
        real_table,
        raw: Vec::new(),
        layer_heads: Vec::new(),
        layers: Vec::new(),
        counts,
        not_judged,
        gate_names,
        gates,
    };
    let heads = v["layers"]
        .as_array()
        .expect("head.layers")
        .iter()
        .map(read_layer_head)
        .collect();
    (grid, heads)
}

fn read_layer_head(v: &Value) -> LayerHead {
    LayerHead {
        id: v["id"].as_str().expect("layer head id").to_string(),
        ru: v["ru"].as_str().expect("layer head ru").to_string(),
        n: num(&v["n"], "layer head n"),
        path: v["path"].as_bool().expect("layer head path"),
        tags: v["tags"].as_bool().expect("layer head tags"),
        bad: num(&v["bad"], "layer head bad"),
        cls: v["cls"]
            .as_object()
            .expect("layer head cls")
            .iter()
            .map(|(k, c)| (k.clone(), num(c, "layer head class count")))
            .collect(),
        fields: v["fields"]
            .as_array()
            .expect("layer head fields")
            .iter()
            .map(|f| {
                (
                    f["f"].as_str().expect("field name").to_string(),
                    num(&f["w"], "field width"),
                )
            })
            .collect(),
        fix: v["fix"].clone(),
    }
}

fn read_layer(v: &Value) -> Layer {
    let id = v["id"].as_str().expect("layer id").to_string();
    let ru = Ru::parse(v["ru"].as_str().expect("layer ru"));
    let n = num(&v["n"], "layer.n");
    let fields: Vec<(String, usize)> = v["fields"]
        .as_array()
        .unwrap_or_else(|| panic!("layer {id}: fields must be an array"))
        .iter()
        .map(|f| {
            (
                f["f"].as_str().expect("field name").to_string(),
                num(&f["w"], "field width"),
            )
        })
        .collect();
    // The row must describe every context key exactly once, as a swept field or
    // in `fix`; a key that quietly disappears would make points indistinguishable.
    let mut seen: Vec<&str> = fields
        .iter()
        .map(|(f, _)| f.as_str())
        .chain(
            v["fix"]
                .as_object()
                .expect("layer fix")
                .keys()
                .map(|s| s.as_str()),
        )
        .collect();
    seen.sort_unstable();
    let mut want: Vec<&str> = CTX_KEYS.to_vec();
    want.sort_unstable();
    assert_eq!(
        seen, want,
        "layer {id}: fields ⊕ fix must cover every context key once"
    );
    let inp = v["inp"].as_str().expect("layer inp").to_string();
    let codes = v["codes"].as_str().expect("layer codes").to_string();
    let per: usize = fields.iter().map(|(_, w)| w).sum();
    assert_eq!(inp.len(), per * n, "layer {id}: inp length vs point count");
    let cw = rowinterp::code_width(ru);
    assert_eq!(
        codes.len(),
        cw * n,
        "layer {id}: codes length vs point count"
    );
    let paths = v["paths"]
        .as_str()
        .map(|s| s.split(',').map(|x| x.to_string()).collect::<Vec<_>>());
    if let Some(p) = &paths {
        assert_eq!(p.len(), n, "layer {id}: paths count vs point count");
    }
    let tags = v["tags"]
        .as_str()
        .map(|s| s.split(',').map(|x| x.to_string()).collect::<Vec<_>>());
    if let Some(t) = &tags {
        assert_eq!(t.len(), n, "layer {id}: tags count vs point count");
    }
    Layer {
        id,
        ru,
        n,
        path: v["path"].as_bool().expect("layer path"),
        fields,
        fix: v["fix"].clone(),
        inp,
        codes,
        paths,
        tags,
    }
}

enum FieldTok<'a> {
    Token(&'a str),
    Json(&'a Value),
}

impl<'a> FieldTok<'a> {
    fn text(&self) -> &str {
        match self {
            FieldTok::Token(t) => t,
            FieldTok::Json(Value::String(s)) => s,
            FieldTok::Json(other) => panic!("context field must be a string, got {other}"),
        }
    }
}

/// Rebuild one point's context from `fix` plus one `inp` token.
pub fn decode_ctx(
    ru: Ru,
    fix: &Value,
    fields: &[(String, usize)],
    token: &str,
    junk_default: u32,
    layer: &str,
    point: usize,
) -> Ctx {
    let mut ctx = Ctx {
        ru,
        ..Ctx::default()
    };
    ctx.junk = Some(junk_default);
    let mut used = 0usize;
    for (name, w) in fields {
        let tok = &token[used..used + w];
        used += w;
        set_field(
            &mut ctx,
            name,
            FieldTok::Token(tok),
            &format!("layer {layer} point {point}"),
        );
    }
    for key in fix
        .as_object()
        .map(|o| o.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default()
    {
        set_field(
            &mut ctx,
            &key,
            FieldTok::Json(&fix[&key]),
            &format!("layer {layer} point {point}"),
        );
    }
    ctx
}

fn set_field(ctx: &mut Ctx, name: &str, tok: FieldTok<'_>, what: &str) {
    let text = tok.text();
    let blank = |t: &str| t.chars().all(|c| c == '-');
    let byte = |t: &str| -> u8 {
        assert!(!t.is_empty(), "{what} {name}: empty token");
        u8::from_str_radix(t, 16).unwrap_or_else(|e| panic!("{what} {name}: bad hex {t}: {e}"))
    };
    let opt = |t: &str| -> Option<u8> {
        if blank(t) {
            None
        } else {
            Some(byte(t))
        }
    };
    let boolean = |t: &str| -> bool {
        match t {
            "1" => true,
            "0" => false,
            other => panic!("{what} {name}: expected 1 or 0, got {other}"),
        }
    };
    let window = |t: &str| -> Option<Vec<u8>> {
        if t.is_empty() || blank(t) {
            return None;
        }
        assert!(t.len().is_multiple_of(2), "{what} {name}: odd window hex");
        Some(
            (0..t.len() / 2)
                .map(|i| {
                    let pair = &t[i * 2..i * 2 + 2];
                    assert!(
                        !blank(pair),
                        "{what} {name}: a null window entry would need a rule this crate does not have"
                    );
                    byte(pair)
                })
                .collect(),
        )
    };
    match name {
        "v0e" => ctx.v0e = byte(text),
        "x11" => ctx.x11 = byte(text),
        "y12" => ctx.y12 = byte(text),
        "v04" => ctx.v04 = byte(text),
        "v05" => ctx.v05 = byte(text),
        "sp" => ctx.sp = byte(text),
        "c43" => ctx.c43 = opt(text),
        "c4a" => ctx.c4a = opt(text),
        "crow0" => ctx.crow0 = opt(text),
        "row1" => ctx.row1 = opt(text),
        "row4" => ctx.row4 = opt(text),
        "row5" => ctx.row5 = opt(text),
        "cE7" => ctx.ce7 = opt(text),
        "cC1" => ctx.cc1 = opt(text),
        "ptReal" => ctx.pt_real = boolean(text),
        "ptLo" => ctx.pt_lo = opt(text),
        "ptHi" => ctx.pt_hi = opt(text),
        "atLo" => ctx.at_lo = opt(text),
        "atHi" => ctx.at_hi = opt(text),
        "zp29" => ctx.zp29 = opt(text),
        "zp2a" => ctx.zp2a = opt(text),
        "idPat" => ctx.id_pat = boolean(text),
        "rowPatOn" => ctx.row_pat_on = boolean(text),
        "attrPatOn" => ctx.attr_pat_on = boolean(text),
        "fill" => ctx.fill = opt(text),
        "status" => ctx.status = opt(text),
        "junk" => {
            ctx.junk = if blank(text) {
                None
            } else {
                Some(
                    u32::from_str_radix(text, 16)
                        .unwrap_or_else(|e| panic!("{what} {name}: bad seed {text}: {e}")),
                )
            };
        }
        "lo" => ctx.lo = window(text),
        "hi" => ctx.hi = window(text),
        "row" => ctx.row = window(text),
        "rs" => {
            ctx.rs = if text.is_empty() {
                Vec::new()
            } else {
                assert!(
                    text.len().is_multiple_of(6),
                    "{what} {name}: read-set pairs are six hex digits"
                );
                (0..text.len() / 6)
                    .map(|i| {
                        (
                            hex_n(&text[i * 6..i * 6 + 4], 4, "read-set address"),
                            byte(&text[i * 6 + 4..i * 6 + 6]),
                        )
                    })
                    .collect()
            };
        }
        other => panic!("{what}: unknown context field {other}"),
    }
}

fn hex_n(s: &str, digits: usize, what: &str) -> u16 {
    assert_eq!(s.len(), digits, "{what}: expected {digits} hex, got {s}");
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: bad hex {s}: {e}"))
}

/// Accepts `$ae21` (logical) and `ph$0ae21` (physical) spellings alike.
fn addr(v: &Value, what: &str) -> u16 {
    let s = v
        .as_str()
        .unwrap_or_else(|| panic!("{what}: expected a $hex string"));
    let s = match s.split_once('$') {
        Some((_, rest)) => rest,
        None => s,
    };
    let s = s.strip_prefix('0').unwrap_or(s);
    hex_n(s, s.len(), what)
}

/// [`addr`] for the endpoints a raw segment declares (`$10000` does not fit).
fn addr32(v: &Value, what: &str) -> u32 {
    let s = v
        .as_str()
        .unwrap_or_else(|| panic!("{what}: expected a $hex string"));
    let s = match s.split_once('$') {
        Some((_, rest)) => rest,
        None => s,
    };
    let s = s.strip_prefix('0').unwrap_or(s);
    assert!(!s.is_empty(), "{what}: empty hex");
    u32::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: bad hex {s}: {e}"))
}

fn byte(v: &Value, what: &str) -> u8 {
    match v {
        Value::Number(n) => {
            n.as_u64()
                .unwrap_or_else(|| panic!("{what}: expected an integer, got {n}")) as u8
        }
        Value::String(s) => hex_n(s, s.len(), what) as u8,
        other => panic!("{what}: expected a byte, got {other}"),
    }
}

fn num(v: &Value, what: &str) -> usize {
    v.as_u64()
        .unwrap_or_else(|| panic!("{what}: expected a number, got {v}")) as usize
}

fn hex_bytes(s: &str, what: &str) -> Vec<u8> {
    assert!(s.len().is_multiple_of(2), "{what}: odd hex length");
    (0..s.len() / 2)
        .map(|i| {
            u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap_or_else(|e| panic!("{what}: {e}"))
        })
        .collect()
}

/// Locate the grid golden (env override `DD2_ROWINTERP_GRID`).
pub fn default_rowinterp_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_ROWINTERP_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_rowinterp_grid_v1.jsonl")
}

/// Locate the live golden (env override `DD2_ROWINTERP_LIVE`).
pub fn default_rowinterp_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_ROWINTERP_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_rowinterp_live_v1.jsonl")
}
