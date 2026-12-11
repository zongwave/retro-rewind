//! Reader and replay for the `dd2-advtail-grid/v1` golden — the record-stream
//! advance tail `$B139` (plus its `clc`/`rts` and `sec`/`rts` stubs) executed on
//! the plain 6502 interpreter over stratified input domains — plus
//! `dd2-advtail-live/v1`, the same unit observed on the three real call tapes.
//!
//! **No `R-*` name appears in this file, and none should be added.** The tail is
//! machine plumbing (see [`crate::advtail`]), so a pass here is a statement about
//! machine behaviour, and nothing here reaches [`crate::Game::tick`].
//!
//! Division of evidence, which this reader deliberately cannot bridge on its own:
//! the *JS* side owns attribution — which of the 20 sites fed a hop its advance
//! value, which station entered a stub, that the reference machine and the
//! producer's model agree point by point. This reader owns only the numeric and
//! behavioural rule: "given this planted context, the hop leaves these four cells
//! and dispatches here, with these flags". A clean replay here says nothing about
//! whether any of those contexts can occur in a real game, and — importantly —
//! **it is not evidence that the Rust model can reproduce walking or sliding**:
//! that would need the dispatch timing and the parameter lifecycle, which live in
//! other batches.
//!
//! Layer metadata is duplicated on purpose (`head.layers` and the layer row) and
//! cross-checked here rather than trusted. The golden ships one `raw` segment
//! covering the whole logical ROM viewport `$8000..$FFFF`, so a reader can
//! reproduce every ROM read — including the off-table indices — without a ROM
//! image.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::advtail::{self, Ctx, Rom, Unit};

/// Channel name, as the golden's `head.schema`.
pub const CONTRACT: &str = "dd2-advtail-grid/v1";
/// Companion live channel.
pub const LIVE_CONTRACT: &str = "dd2-advtail-live/v1";

/// The MMC3 window mapping this crate can replay: `$8000` window = bank 4,
/// `$A000` window = bank 5, `$C000`/`$E000` = 14/15, which makes the flat ROM
/// offset equal the logical address, so `head.raw` (listed by logical address)
/// *is* the cartridge the machine read.
///
/// A point whose `pg` differs is refused rather than guessed at: reading the
/// cartridge through the wrong bank yields a plausible byte and a silent lie.
/// All 1695 judged live hops carry this mapping, so nothing is refused today;
/// the assertion is what keeps that true if a tape ever moves the windows.
pub const PG_IDENTITY: [u8; 4] = [4, 5, 14, 15];

/// One field of a point's packed context (`head.enc.inpFields`). Widths are in
/// characters, two per byte.
pub const INP_FIELDS: [(&str, usize); 19] = [
    ("u", 2),
    ("a", 2),
    ("p29", 2),
    ("p2a", 2),
    ("st", 2),
    ("sp", 2),
    ("seed", 8),
    ("flag", 2),
    ("head", 2),
    ("ovlIdx", 2),
    ("ovlLo", 2),
    ("ovlHi", 2),
    ("stk0", 2),
    ("stk1", 2),
    ("haddr", 4),
    ("pg0", 2),
    ("pg1", 2),
    ("pg2", 2),
    ("pg3", 2),
];

/// `head.enc.flagBits`, in bit order.
pub const FLAG_BITS: [&str; 7] = [
    "pat",
    "headPlanted",
    "ovl",
    "stk",
    "haddrExplicit",
    "p29Planted",
    "p2aPlanted",
];

/// Field offsets of [`advtail::code`] for a hop, in characters.
pub const HOP_FIELDS: [(&str, usize, usize); 11] = [
    ("cls", 0, 2),
    ("steps", 2, 2),
    ("status", 4, 2),
    ("sp", 6, 2),
    ("pc29", 8, 2),
    ("pc2a", 10, 2),
    ("head", 12, 2),
    ("tlo", 14, 2),
    ("thi", 16, 2),
    ("disp", 18, 4),
    ("face", 22, 17),
];

/// Field offsets of [`advtail::code`] for either stub; both stubs share a layout
/// and differ only in the carry they leave (`G10`).
pub const STUB_FIELDS: [(&str, usize, usize); 6] = [
    ("cls", 0, 2),
    ("steps", 2, 2),
    ("status", 4, 2),
    ("sp", 6, 2),
    ("postTarget", 8, 4),
    ("face", 12, 17),
];

/// One field of [`advtail::code`], as `(offset, width)` in characters. This is the
/// same table the golden ships in `head.enc.codeFields`, cross-checked there.
pub fn code_field(u: Unit, name: &str) -> (usize, usize) {
    let table: &[(&str, usize, usize)] = match u {
        Unit::Hop => &HOP_FIELDS,
        Unit::St1 | Unit::St2 => &STUB_FIELDS,
    };
    table
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|(_, o, w)| (*o, *w))
        .unwrap_or_else(|| panic!("unit {u:?} has no code field {name}"))
}

/// One entry of `head.sites`: a literal `jmp $B139` and where its `A` comes from.
#[derive(Clone, Debug)]
pub struct Site {
    /// The `jmp` itself.
    pub site: u16,
    /// `jmp` or `jsr` (the census only accepts `jmp`).
    pub mn: String,
    /// `imm` (`lda #adv`) or `stream` (`lda ($29),Y`).
    pub kind: String,
    /// The immediate, for `imm` sites.
    pub imm: Option<u8>,
    /// The instruction feeding `A`.
    pub src: u16,
}

/// One declared layer (`head.layers`) — cross-checked against its row.
#[derive(Clone, Debug)]
pub struct LayerHead {
    pub id: String,
    pub u: Unit,
    pub n: usize,
    pub code_w: usize,
    pub inp_w: usize,
}

/// One layer row.
#[derive(Clone, Debug)]
pub struct Layer {
    pub id: String,
    pub u: Unit,
    pub n: usize,
    /// The packed contexts, tag stripped (see [`Layer::tags`]).
    pub inp: Vec<String>,
    pub codes: Vec<String>,
    pub paths: Vec<String>,
    /// The producer's per-point provenance tag, kept verbatim and never parsed.
    /// Layers that vary a swept dimension by hand carry one after a colon —
    /// `H-CROSS` marks the pointer it crossed on (`:p00a00`), `H-OVL` the overlay
    /// index (`:i07`), `S*-STATUS` the planted return address (`:rb400`) — and
    /// layers that sweep it blindly leave the field empty. It is documentation
    /// for a human reader of the golden, *not* an input: nothing in this crate
    /// may predict from or compare against it, since a tag a producer derived
    /// from the outcome would make any such check true by construction.
    pub tags: Vec<String>,
}

impl Layer {
    /// The provenance tag of point `i` (`""` when the layer carries none).
    pub fn tag(&self, i: usize) -> &str {
        &self.tags[i]
    }
}

/// One gate row, grid- or live-scoped.
#[derive(Clone, Debug)]
pub struct Gate {
    pub scope: String,
    pub name: String,
    pub ok: bool,
    pub note: String,
}

/// The grid golden.
#[derive(Clone, Debug)]
pub struct Grid {
    pub rom_md5: String,
    pub units: Vec<(Unit, u16, usize)>,
    pub fullpath: Vec<(Unit, String)>,
    pub sites: Vec<Site>,
    /// Literal `jsr`/`jmp` targets of `$B147` plus `$B149`. Zero — and that fact
    /// alone says nothing about reachability.
    pub stub_sites: usize,
    /// The `ph$xxxxx:mn` census of relative branches landing on `$B149`: the
    /// reason the stubs are not dead code (`G16`).
    pub stub_branch: Vec<String>,
    /// The same census for `$B147` (empty) and for the tail entry (empty).
    pub stub_branch_b147: usize,
    pub tail_branch: usize,
    /// The proven enable-gate span those three branches live in.
    pub gate_span: (u16, u16),
    /// `head.consts.pg0`, cross-checked against every point's `inp`.
    pub pg: [u8; 4],
    pub tbl: u16,
    pub tbl_n: u8,
    pub heads: Vec<LayerHead>,
    pub layers: Vec<Layer>,
    pub gates: Vec<Gate>,
    pub grid_gates_pass: usize,
    pub grid_gates_total: usize,
    pub raw: Rom,
    pub consts: Consts,
}

/// `head.consts`, as numbers this crate can assert against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consts {
    pub status0: u8,
    pub sp0: u8,
    pub seed0: u32,
    /// `head.consts.pg0` — the mapping `head.raw` is listed under, and the one
    /// every point's `inp` has to repeat.
    pub pg: [u8; 4],
}

/// Counters and divergence lists from replaying the whole grid through
/// [`crate::advtail`].
#[derive(Clone, Debug, Default)]
pub struct Law {
    pub adv_points: usize,
    pub adv_bad: usize,
    pub cross: usize,
    pub noncross: usize,
    pub wrap: usize,
    pub bit7_points: usize,
    pub bit7_bad: usize,
    pub ovl_points: usize,
    pub ovl_bad: usize,
    pub alias_lo: usize,
    pub alias_hi: usize,
    pub alias_other: usize,
    pub alias_bad: usize,
    pub stub_pairs: usize,
    pub stub_bad: usize,
    pub face_bad: usize,
    pub wild_heads: usize,
    pub disp_in_tbl: usize,
    pub disp_out_tbl: usize,
    pub dec_skipped: usize,
    pub path_full: usize,
    pub path_bad: usize,
}

/// One replay pass over the grid.
#[derive(Clone, Debug, Default)]
pub struct Replay {
    pub points: usize,
    pub bad: usize,
    pub samples: Vec<String>,
    pub law: Law,
}

/// Replay every point: run the model on the planted context and compare the whole
/// code word against the golden's, then re-derive the four laws independently of
/// the model from the planting contract plus the golden's own numbers.
pub fn replay(grid: &Grid) -> Replay {
    let mut r = Replay::default();
    let heads: BTreeMap<&str, &LayerHead> = grid.heads.iter().map(|h| (h.id.as_str(), h)).collect();
    for layer in &grid.layers {
        assert!(
            heads.contains_key(layer.id.as_str()),
            "layer {} is not declared in head.layers",
            layer.id
        );
        let full = grid
            .fullpath
            .iter()
            .find(|(u, _)| *u == layer.u)
            .map(|(_, p)| p.clone())
            .unwrap_or_default();
        for (i, inp) in layer.inp.iter().enumerate() {
            let code = &layer.codes[i];
            r.points += 1;
            let ctx = decode_inp(inp, &format!("{} #{i}", layer.id));
            if ctx.entry_decimal() {
                r.law.dec_skipped += 1;
                continue;
            }
            let out = advtail::run(&ctx, &grid.raw);
            let mine = advtail::code(ctx.u, &out);
            if mine != *code {
                r.bad += 1;
                if r.samples.len() < 12 {
                    r.samples
                        .push(format!("{} #{i}: golden {code} model {mine}", layer.id));
                }
            }
            if !layer.paths.is_empty() {
                r.law.path_full += usize::from(layer.paths[i] == full);
                r.law.path_bad += usize::from(layer.paths[i] != full);
            }
            check_laws(layer, &ctx, code, &mut r.law);
        }
    }
    r
}

/// The laws, re-derived from the planted context plus the golden's own code word —
/// not read back out of the model. Each counter has to have witnesses for the
/// statement to mean anything, which is what the test crate pins.
fn check_laws(layer: &Layer, ctx: &Ctx, code: &str, law: &mut Law) {
    let get = |name: &str| -> u32 {
        let (off, w) = code_field(ctx.u, name);
        u32::from_str_radix(&code[off..off + w], 16)
            .unwrap_or_else(|e| panic!("{}: bad {name} field: {e}", layer.id))
    };
    match ctx.u {
        Unit::Hop => {
            // Advance law, from the planted pointer and the swept adv.
            let (mem, _ov) = advtail::plant(ctx);
            let (lo, hi, cross, wrap) = advtail::advance(ctx.a, mem.ram[0x29], mem.ram[0x2a]);
            law.adv_points += 1;
            law.cross += usize::from(cross);
            law.noncross += usize::from(!cross);
            law.wrap += usize::from(wrap);
            law.adv_bad +=
                usize::from(get("pc29") != u32::from(lo) || get("pc2a") != u32::from(hi));
            // Row head bit 7 only survives as the carry the ASL leaves behind.
            let head = u8::try_from(get("head")).expect("head byte");
            let status = u8::try_from(get("status")).expect("status byte");
            law.bit7_points += 1;
            law.bit7_bad += usize::from((status & 1 != 0) != (head & 0x80 != 0));
            // Table endianness, wherever a layer covered a real entry.
            if let Some((_idx, lo_b, hi_b)) = ctx.ovl {
                law.ovl_points += 1;
                let want = u16::from(lo_b) | (u16::from(hi_b) << 8);
                law.ovl_bad += usize::from(get("disp") != u32::from(want));
            }
            // What the hop read as the row head: the byte it had just written when
            // the pointer came back onto `$29`/`$2A`, otherwise the planted byte.
            let post = u16::from(lo) | (u16::from(hi) << 8);
            if usize::from(post) < advtail::WIN_N {
                let want = match post {
                    0x29 => {
                        law.alias_lo += 1;
                        lo
                    }
                    0x2a => {
                        law.alias_hi += 1;
                        hi
                    }
                    _ => {
                        law.alias_other += 1;
                        mem.ram[usize::from(post)]
                    }
                };
                law.alias_bad += usize::from(get("head") != u32::from(want));
            }
            // Written addresses inside the declared write face.
            let (foff, _) = code_field(ctx.u, "face");
            for k in 0..4 {
                let part = &code[foff + 1 + k * 4..foff + 5 + k * 4];
                if part != "ffff" {
                    let a = u16::from_str_radix(part, 16).expect("face address");
                    law.face_bad += usize::from(!matches!(a, 0x29..=0x2c));
                }
            }
            law.wild_heads += usize::from(head >= advtail::TBL_N);
            let disp = get("disp") as u16;
            let in_tbl =
                disp >= advtail::TBL && disp < advtail::TBL + 2 * u16::from(advtail::TBL_N);
            law.disp_in_tbl += usize::from(in_tbl);
            law.disp_out_tbl += usize::from(!in_tbl);
        }
        Unit::St1 | Unit::St2 => {
            let status = u8::try_from(get("status")).expect("status byte");
            law.stub_pairs += 1;
            law.stub_bad += usize::from((status & 1 != 0) != (ctx.u == Unit::St2));
        }
    }
}

/// Rebuild one point's context from its packed `inp` token.
pub fn decode_inp(inp: &str, what: &str) -> Ctx {
    let mut at = 0usize;
    let mut take = |name: &str, w: usize| -> u32 {
        let (n, width) = INP_FIELDS
            .iter()
            .find(|(f, _)| *f == name)
            .unwrap_or_else(|| panic!("no inp field {name}"));
        let _ = n;
        assert_eq!(*width, w, "{what}: field {name} width moved");
        let tok = &inp[at..at + w];
        at += w;
        u32::from_str_radix(tok, 16).unwrap_or_else(|e| panic!("{what}: {name} {tok}: {e}"))
    };
    let u = Unit::from_cls(take("u", 2) as u8);
    let a = take("a", 2) as u8;
    let p29 = take("p29", 2) as u8;
    let p2a = take("p2a", 2) as u8;
    let st = take("st", 2) as u8;
    let sp = take("sp", 2) as u8;
    let seed = take("seed", 8);
    let flag = take("flag", 2) as u8;
    let head = take("head", 2) as u8;
    let ovl_idx = take("ovlIdx", 2) as u8;
    let ovl_lo = take("ovlLo", 2) as u8;
    let ovl_hi = take("ovlHi", 2) as u8;
    let stk0 = take("stk0", 2) as u8;
    let stk1 = take("stk1", 2) as u8;
    let haddr = take("haddr", 4) as u16;
    let pg = [
        take("pg0", 2) as u8,
        take("pg1", 2) as u8,
        take("pg2", 2) as u8,
        take("pg3", 2) as u8,
    ];
    assert_eq!(at, inp.len(), "{what}: inp length vs field table");
    assert_eq!(
        pg, PG_IDENTITY,
        "{what}: window mapping {pg:02x?} is not {PG_IDENTITY:02x?}; the committed `raw` \
         viewport is only valid under the identity mapping, so this point cannot be \
         replayed by reading it"
    );
    let bit = |i: u8| flag & (1 << i) != 0;
    // Sentinel discipline, straight out of head.enc.sentinels: the two planted
    // bits decide, the values must be zero when unplanted, and the unused
    // sentinels must sit at their declared values so a producer that stops
    // planting is visible rather than silently absorbed.
    assert!(
        bit(5) || p29 == 0,
        "{what}: $29 unplanted but the field is {p29:02x}"
    );
    assert!(
        bit(6) || p2a == 0,
        "{what}: $2A unplanted but the field is {p2a:02x}"
    );
    if !bit(4) {
        assert_eq!(
            haddr, 0xffff,
            "{what}: haddr given without the explicit bit"
        );
    }
    if !bit(2) {
        assert_eq!(
            ovl_idx, 0xff,
            "{what}: overlay index without the overlay bit"
        );
    }
    Ctx {
        u,
        a,
        p29: bit(5).then_some(p29),
        p2a: bit(6).then_some(p2a),
        st,
        sp,
        seed,
        pat: bit(0),
        head: bit(1).then_some(head),
        haddr: bit(4).then_some(haddr),
        ovl: bit(2).then_some((ovl_idx, ovl_lo, ovl_hi)),
        stk: bit(3).then_some([stk0, stk1]),
    }
}

/// One judged hop from the live channel.
#[derive(Clone, Debug)]
pub struct LiveRow {
    pub tape: String,
    pub frame: usize,
    pub seq: usize,
    pub site: String,
    pub kind: String,
    pub inp: String,
    pub code: String,
    pub mcode: String,
    pub d29: u8,
    pub d2a: u8,
    pub head: u8,
    pub haddr: u16,
    pub disp: u16,
    pub st: u8,
    /// `obs.pg`, the window mapping the collector read off the machine. Checked
    /// against the point's own `pg0..pg3` so the two channels cannot drift.
    pub pg: String,
}

/// Per-tape counts (`head.bands`).
#[derive(Clone, Debug)]
pub struct Band {
    pub name: String,
    pub recs: usize,
    pub t: usize,
    pub h: usize,
    pub judged: usize,
    pub skip_int: usize,
    pub skip_dec: usize,
    /// Post landed in the `$0000-$07FF` window: the collector records no RAM
    /// snapshot, so such a hop is counted and not scored. Zero on all three tapes.
    pub skip_ram: usize,
    /// Post landed between the two windows — not replayable at all. Also zero.
    pub skip_mid: usize,
    /// The span's own code page was not the one `pg[1]` selects. Zero as well.
    pub skip_bank: usize,
    pub stub_judged: usize,
}

/// The live golden.
#[derive(Clone, Debug)]
pub struct Live {
    pub rom_md5: String,
    pub bands: Vec<Band>,
    pub rows: Vec<LiveRow>,
    /// Judged `$B147`/`$B149` entries from the same tapes.
    pub stubs: Vec<LiveStub>,
    pub gates: Vec<Gate>,
    pub imm_bad: usize,
    pub stub_exec: usize,
    /// `sum.stubSeen`, keyed `st1`/`st2`.
    pub stub_seen: BTreeMap<String, usize>,
    /// Entries whose `from` was neither of the three proven branch stations nor
    /// an `rti` resumption (the latter counted separately, `sum.stubFromRti`).
    pub stub_from_bad: usize,
    pub stub_from_rti: usize,
    /// Head bytes the model predicted against what the tape showed (`G13`).
    pub head_bad: usize,
    pub head_judged: usize,
}

/// One judged stub entry. Its only planted input is the return address sitting on
/// the stack, so `exit` — what the real machine did next — is a real prediction.
#[derive(Clone, Debug)]
pub struct LiveStub {
    pub tape: String,
    pub frame: usize,
    pub seq: usize,
    pub u: Unit,
    /// Station the step-history says transferred into the stub.
    pub from: String,
    /// `beq->entry` / `bcc->entry` / `rti`.
    pub from_ok: String,
    pub sp: u8,
    pub st: u8,
    /// The two bytes at `sp+1`/`sp+2` at entry, low first (`obs.ret` is a four
    /// hex-character string, e.g. `"6dad"`).
    pub ret: [u8; 2],
    /// `pc` after the `rts`.
    pub exit: u16,
    pub inp: String,
    pub code: String,
    pub mcode: String,
}

/// What a live replay found.
#[derive(Clone, Debug, Default)]
pub struct LiveReplay {
    pub rows: usize,
    pub golden_model_bad: usize,
    pub machine_bad: usize,
    pub post_bad: usize,
    pub disp_bad: usize,
    pub status_bad: usize,
    pub steps_bad: usize,
    pub head_bad: usize,
    pub stub_rows: usize,
    pub stub_golden_model_bad: usize,
    pub stub_machine_bad: usize,
    pub stub_exit_bad: usize,
    /// An exit carry that did not match the stub (`clc` leaves 0, `sec` leaves 1).
    pub stub_carry_bad: usize,
    pub samples: Vec<String>,
}

/// Replay every live row: the crate's own model must reproduce both the
/// producer's model word and the machine's word, and — through the row's observed
/// fields — what the real tape showed.
pub fn live_replay(live: &Live, rom: &Rom) -> LiveReplay {
    let mut r = LiveReplay::default();
    for row in &live.rows {
        r.rows += 1;
        let ctx = decode_inp(&row.inp, &format!("live {} #{}", row.tape, row.seq));
        let out = advtail::run(&ctx, rom);
        let mine = advtail::code(Unit::Hop, &out);
        if mine != row.code {
            r.golden_model_bad += 1;
            if r.samples.len() < 12 {
                r.samples.push(format!(
                    "{} #{}: golden {} model {mine}",
                    row.tape, row.seq, row.code
                ));
            }
        }
        if mine != row.mcode {
            r.machine_bad += 1;
        }
        r.steps_bad += usize::from(out.steps != 16);
        r.post_bad += usize::from(out.pc29 != row.d29 || out.pc2a != row.d2a);
        r.disp_bad += usize::from(out.disp != Some(row.disp));
        r.status_bad += usize::from(out.status != row.st);
        // The row head is the byte the cartridge held at the post pointer, so the
        // model has to produce it, not receive it.
        r.head_bad += usize::from(out.head != Some(row.head));
        assert_eq!(
            row.pg,
            pg_string(),
            "{} #{}: obs.pg disagrees with the point's own window mapping",
            row.tape,
            row.seq
        );
    }
    for row in &live.stubs {
        r.stub_rows += 1;
        let ctx = decode_inp(&row.inp, &format!("live stub {} #{}", row.tape, row.seq));
        let out = advtail::run(&ctx, rom);
        let mine = advtail::code(row.u, &out);
        if mine != row.code {
            r.stub_golden_model_bad += 1;
            if r.samples.len() < 12 {
                r.samples.push(format!(
                    "{} #{} stub: golden {} model {mine}",
                    row.tape, row.seq, row.code
                ));
            }
        }
        if mine != row.mcode {
            r.stub_machine_bad += 1;
        }
        r.stub_exit_bad += usize::from(out.post_target != Some(row.exit));
        r.stub_carry_bad += usize::from((out.status & 1 != 0) != (row.u == Unit::St2));
    }
    r
}

/// [`PG_IDENTITY`] in the golden's `obs.pg` spelling.
fn pg_string() -> String {
    PG_IDENTITY
        .iter()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// A four hex-character byte pair, low byte first.
fn hex_pair(v: &Value, what: &str) -> [u8; 2] {
    let text = v
        .as_str()
        .unwrap_or_else(|| panic!("{what}: expected four hex characters, got {v}"));
    if text.len() != 4 {
        panic!("{what}: expected four hex characters, got {text:?}");
    }
    [
        u8::from_str_radix(&text[0..2], 16).unwrap_or_else(|e| panic!("{what} low: {e}")),
        u8::from_str_radix(&text[2..4], 16).unwrap_or_else(|e| panic!("{what} high: {e}")),
    ]
}

/// `head.consts.pg0`, e.g. `"4,5,14,15"`.
fn pg_list(v: &Value, what: &str) -> [u8; 4] {
    let text = v
        .as_str()
        .unwrap_or_else(|| panic!("{what}: expected \"4,5,14,15\", got {v}"));
    let out: Vec<u8> = text
        .split(',')
        .map(|x| {
            x.trim()
                .parse::<u8>()
                .unwrap_or_else(|e| panic!("{what}: bad bank {x:?}: {e}"))
        })
        .collect();
    if out.len() != 4 {
        panic!("{what}: expected 4 windows, got {}", out.len());
    }
    [out[0], out[1], out[2], out[3]]
}

fn str_list(v: &Value, what: &str) -> Vec<String> {
    v.as_array()
        .unwrap_or_else(|| panic!("{what}: expected an array, got {v}"))
        .iter()
        .map(|x| {
            x.as_str()
                .unwrap_or_else(|| panic!("{what}: items are strings, got {x}"))
                .to_string()
        })
        .collect()
}

fn num(v: &Value, what: &str) -> usize {
    v.as_u64()
        .unwrap_or_else(|| panic!("{what}: expected a number, got {v}")) as usize
}

fn byte_of(v: &Value, what: &str) -> u8 {
    match v {
        Value::Number(n) => n.as_u64().unwrap_or_else(|| panic!("{what}: {n}")) as u8,
        Value::String(s) => u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: {e}")),
        other => panic!("{what}: expected a byte, got {other}"),
    }
}

/// Accepts `$ae66`, `ph$0ae66` and plain JSON numbers alike. The number spelling
/// is not decoration: the live channel's `obs.haddr` is a number because the
/// collector took it straight out of a JS integer, and a reader that only
/// accepted strings would panic on the first live row instead of replaying it.
fn addr(v: &Value, what: &str) -> u16 {
    if let Some(n) = v.as_u64() {
        assert!(n <= 0xffff, "{what}: ${n:x} does not fit 16 bits");
        return n as u16;
    }
    let s = v
        .as_str()
        .unwrap_or_else(|| panic!("{what}: expected a $hex string or a number, got {v}"));
    let s = match s.split_once('$') {
        Some((_, rest)) => rest,
        None => s,
    };
    let s = s.strip_prefix('0').unwrap_or(s);
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: bad hex {s}: {e}"))
}

fn unit_of(s: &str) -> Unit {
    match s {
        "hop" => Unit::Hop,
        "st1" => Unit::St1,
        "st2" => Unit::St2,
        other => panic!("unit {other} is not hop/st1/st2"),
    }
}

fn read_gates(v: &Value) -> Gate {
    Gate {
        scope: v["scope"].as_str().unwrap_or("grid").to_string(),
        name: v["name"].as_str().expect("gate name").to_string(),
        ok: v["ok"].as_bool().expect("gate ok"),
        note: v["note"].as_str().unwrap_or("").to_string(),
    }
}

/// Read the grid golden.
pub fn read_advtail_grid<P: AsRef<Path>>(path: P) -> Grid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut grid: Option<Grid> = None;
    let mut raw: Option<Rom> = None;
    let mut layers: Vec<Layer> = Vec::new();
    let mut gates: Vec<Gate> = Vec::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => grid = Some(read_head(&v)),
            "raw" => {
                let hexs = v["hex"].as_str().expect("raw.hex");
                assert_eq!(addr(&v["lo"], "raw.lo"), 0x8000, "raw base moved");
                assert_eq!(hexs.len() % 2, 0, "raw hex length");
                let bytes: Vec<u8> = (0..hexs.len() / 2)
                    .map(|i| u8::from_str_radix(&hexs[i * 2..i * 2 + 2], 16).expect("raw byte"))
                    .collect();
                raw = Some(Rom::new(bytes));
            }
            "layer" => layers.push(read_layer(&v)),
            "gate" => gates.push(read_gates(&v)),
            other => panic!("{}:{}: unknown record {other}", path.display(), no),
        }
    }
    let mut grid = grid.expect("grid head");
    grid.raw = raw.expect("raw ROM viewport segment");
    let declared: BTreeMap<String, LayerHead> = grid
        .heads
        .iter()
        .map(|h| (h.id.clone(), h.clone()))
        .collect();
    for layer in &layers {
        let h = declared
            .get(&layer.id)
            .unwrap_or_else(|| panic!("layer {}: not declared in head.layers", layer.id));
        assert_eq!(h.u, layer.u, "layer {}: unit differs from head", layer.id);
        assert_eq!(h.n, layer.n, "layer {}: n differs from head", layer.id);
        for token in &layer.inp {
            assert_eq!(
                h.inp_w,
                token.len(),
                "layer {}: an inp token is not {} characters after its tag was stripped                  (a tag is a colon and a suffix, never a wider field)",
                layer.id,
                h.inp_w
            );
        }
        assert_eq!(
            h.code_w,
            layer.codes[0].len(),
            "layer {}: code width",
            layer.id
        );
        assert_eq!(layer.n, layer.inp.len(), "layer {}: inp count", layer.id);
        assert_eq!(
            layer.n,
            layer.codes.len(),
            "layer {}: codes count",
            layer.id
        );
        assert!(
            layer.paths.is_empty() || layer.paths.len() == layer.n,
            "layer {}: paths count",
            layer.id
        );
        assert_eq!(
            layer.tags.len(),
            layer.n,
            "layer {}: tags count (one per point, empty where untagged)",
            layer.id
        );
    }
    assert_eq!(
        layers.len(),
        grid.heads.len(),
        "declared layers without rows: {:?}",
        grid.heads
            .iter()
            .map(|h| h.id.clone())
            .filter(|id| !layers.iter().any(|l| &l.id == id))
            .collect::<Vec<_>>()
    );
    grid.layers = layers;
    grid.gates = gates;
    grid
}

fn read_head(v: &Value) -> Grid {
    assert_eq!(
        v["schema"].as_str().expect("schema"),
        CONTRACT,
        "grid schema"
    );
    let mut sites = Vec::new();
    for s in v["sites"].as_array().expect("head.sites") {
        sites.push(Site {
            site: addr(&s["site"], "site"),
            mn: s["mn"].as_str().expect("site mn").to_string(),
            kind: s["kind"].as_str().expect("site kind").to_string(),
            imm: s["imm"]
                .as_str()
                .map(|x| u8::from_str_radix(x, 16).unwrap_or_else(|e| panic!("site imm {x}: {e}"))),
            src: addr(&s["src"], "site.src"),
        });
    }
    let mut units = Vec::new();
    for u in v["units"].as_array().expect("head.units") {
        let un = unit_of(u["u"].as_str().expect("unit u"));
        units.push((
            un,
            addr(&u["entry"], "unit.entry"),
            num(&u["instrs"], "unit.instrs"),
        ));
        let exit_null = u["exit"].is_null();
        if un == Unit::Hop {
            assert!(!exit_null, "a hop must declare its jmpi exit");
        } else {
            assert!(exit_null, "a stub exits by rts, not by a fixed pc");
        }
    }
    let mut fullpath = Vec::new();
    for n in v["nodes"].as_array().expect("head.nodes") {
        let un = unit_of(n["u"].as_str().expect("node u"));
        let addrs: Vec<u16> = n["addrs"]
            .as_array()
            .expect("node addrs")
            .iter()
            .map(|a| addr(a, "node addr"))
            .collect();
        let fp = n["fullpath"].as_str().expect("node fullpath");
        assert_eq!(
            addrs.len(),
            fp.chars().count(),
            "node table length vs full path for {un:?}"
        );
        fullpath.push((un, fp.to_string()));
    }
    let enc = &v["enc"];
    let inp_fields: Vec<(String, usize)> = enc["inpFields"]
        .as_array()
        .expect("enc.inpFields")
        .iter()
        .map(|f| {
            (
                f[0].as_str().expect("field name").to_string(),
                num(&f[1], "field width"),
            )
        })
        .collect();
    let want: Vec<(String, usize)> = INP_FIELDS
        .iter()
        .map(|(n, w)| (n.to_string(), *w))
        .collect();
    assert_eq!(
        inp_fields, want,
        "the golden's inp field table differs from this crate's"
    );
    assert_eq!(
        num(&enc["inpW"], "enc.inpW"),
        INP_FIELDS.iter().map(|f| f.1).sum::<usize>()
    );
    for (unit_name, table) in [
        ("hop", HOP_FIELDS.as_slice()),
        ("st1", STUB_FIELDS.as_slice()),
        ("st2", STUB_FIELDS.as_slice()),
    ] {
        let got: Vec<(String, usize, usize)> = enc["codeFields"][unit_name]
            .as_array()
            .unwrap_or_else(|| panic!("enc.codeFields.{unit_name} must be an array"))
            .iter()
            .map(|f| {
                let a = f.as_array().unwrap_or_else(|| {
                    panic!("enc.codeFields.{unit_name}: entries are [name, offset, width]")
                });
                (
                    a[0].as_str().expect("code field name").to_string(),
                    num(&a[1], "code field offset"),
                    num(&a[2], "code field width"),
                )
            })
            .collect();
        let want: Vec<(String, usize, usize)> = table
            .iter()
            .map(|(n, o, w)| (n.to_string(), *o, *w))
            .collect();
        assert_eq!(
            got, want,
            "the golden's {unit_name} code field table differs from this crate's"
        );
    }
    let flag_bits: Vec<String> = enc["flagBits"]
        .as_array()
        .expect("enc.flagBits")
        .iter()
        .map(|b| b.as_str().expect("flag bit").to_string())
        .collect();
    assert_eq!(
        flag_bits,
        FLAG_BITS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "the golden's flag bits differ from this crate's"
    );
    let mut heads = Vec::new();
    for l in v["layers"].as_array().expect("head.layers") {
        let un = unit_of(l["unit"].as_str().expect("layer unit"));
        heads.push(LayerHead {
            id: l["id"].as_str().expect("layer id").to_string(),
            u: un,
            n: num(&l["n"], "layer n"),
            code_w: num(&l["codesW"], "layer codesW"),
            inp_w: num(&l["inpW"], "layer inpW"),
        });
    }
    let consts = Consts {
        status0: byte_of(&v["consts"]["status0"], "consts.status0"),
        sp0: byte_of(&v["consts"]["sp0"], "consts.sp0"),
        seed0: u32::from_str_radix(v["consts"]["seed0"].as_str().expect("consts.seed0"), 16)
            .expect("consts.seed0"),
        pg: pg_list(&v["consts"]["pg0"], "consts.pg0"),
    };
    Grid {
        rom_md5: v["romMd5"].as_str().expect("romMd5").to_string(),
        units,
        fullpath,
        sites,
        stub_sites: num(&v["stubSites"]["b147"], "stubSites.b147")
            + num(&v["stubSites"]["b149"], "stubSites.b149"),
        stub_branch: str_list(&v["stubSites"]["b149Branch"], "stubSites.b149Branch"),
        stub_branch_b147: str_list(&v["stubSites"]["b147Branch"], "stubSites.b147Branch").len(),
        tail_branch: str_list(&v["stubSites"]["b139Branch"], "stubSites.b139Branch").len(),
        gate_span: (
            addr(&v["stubSites"]["gateSpan"][0], "stubSites.gateSpan.0"),
            addr(&v["stubSites"]["gateSpan"][1], "stubSites.gateSpan.1"),
        ),
        pg: consts.pg,
        tbl: addr(&v["tbl"]["addr"], "tbl.addr"),
        tbl_n: byte_of(&v["tbl"]["n"], "tbl.n"),
        heads,
        layers: Vec::new(),
        gates: Vec::new(),
        grid_gates_pass: num(&v["gates"]["pass"], "gates.pass"),
        grid_gates_total: v["gates"]["names"].as_array().expect("gates.names").len(),
        raw: Rom::new(Vec::new()),
        consts,
    }
}

fn read_layer(v: &Value) -> Layer {
    let id = v["id"].as_str().expect("layer id").to_string();
    let arr = |k: &str, layer: &str| -> Vec<String> {
        v[k].as_array()
            .unwrap_or_else(|| panic!("layer {layer}: {k} must be an array"))
            .iter()
            .map(|x| {
                x.as_str()
                    .unwrap_or_else(|| panic!("layer {layer}: {k} items are strings"))
                    .to_string()
            })
            .collect()
    };
    let raw = arr("inp", &id);
    let codes = arr("codes", &id);
    let paths = arr("paths", &id);
    let mut inp = Vec::with_capacity(raw.len());
    let mut tags = Vec::with_capacity(raw.len());
    for token in raw {
        match token.split_once(':') {
            Some((packed, tag)) => {
                assert!(!tag.contains(':'), "layer {id}: nested tag in {token:?}");
                inp.push(packed.to_string());
                tags.push(format!(":{tag}"));
            }
            None => {
                inp.push(token);
                tags.push(String::new());
            }
        }
    }
    Layer {
        tags,
        inp,
        codes,
        paths,
        id,
        u: unit_of(v["unit"].as_str().expect("layer unit")),
        n: num(&v["n"], "layer n"),
    }
}

/// Read the live golden.
pub fn read_advtail_live<P: AsRef<Path>>(path: P) -> Live {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut head: Option<Live> = None;
    let mut rows: Vec<LiveRow> = Vec::new();
    let mut stubs: Vec<LiveStub> = Vec::new();
    let mut gates: Vec<Gate> = Vec::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => {
                assert_eq!(
                    v["schema"].as_str().expect("schema"),
                    LIVE_CONTRACT,
                    "live schema"
                );
                let bands = v["bands"]
                    .as_array()
                    .expect("head.bands")
                    .iter()
                    .map(|b| Band {
                        name: b["name"].as_str().expect("band name").to_string(),
                        recs: num(&b["recs"], "band.recs"),
                        t: num(&b["T"], "band.T"),
                        h: num(&b["H"], "band.H"),
                        judged: num(&b["judged"], "band.judged"),
                        skip_int: num(&b["skipInt"], "band.skipInt"),
                        skip_dec: num(&b["skipDec"], "band.skipDec"),
                        skip_ram: num(&b["skipRam"], "band.skipRam"),
                        skip_mid: num(&b["skipMid"], "band.skipMid"),
                        skip_bank: num(&b["skipBank"], "band.skipBank"),
                        stub_judged: num(&b["stubJudged"], "band.stubJudged"),
                    })
                    .collect();
                head = Some(Live {
                    rom_md5: v["romMd5"].as_str().expect("romMd5").to_string(),
                    bands,
                    rows: Vec::new(),
                    stubs: Vec::new(),
                    gates: Vec::new(),
                    imm_bad: num(&v["sum"]["immBad"], "sum.immBad"),
                    stub_exec: num(&v["sum"]["stubExec"], "sum.stubExec"),
                    stub_seen: {
                        let m = &v["sum"]["stubSeen"];
                        let mut out = BTreeMap::new();
                        for (k, x) in m.as_object().expect("sum.stubSeen") {
                            out.insert(k.clone(), num(x, "sum.stubSeen"));
                        }
                        out
                    },
                    stub_from_bad: num(&v["sum"]["stubFromBad"], "sum.stubFromBad"),
                    stub_from_rti: num(&v["sum"]["stubFromRti"], "sum.stubFromRti"),
                    head_bad: num(&v["sum"]["headBad"], "sum.headBad"),
                    head_judged: num(&v["sum"]["headJudged"], "sum.headJudged"),
                });
            }
            "hop" => {
                let site = v["site"].as_str().unwrap_or("").to_string();
                rows.push(LiveRow {
                    tape: v["tape"].as_str().expect("row tape").to_string(),
                    frame: num(&v["frame"], "row frame"),
                    seq: num(&v["seq"], "row seq"),
                    kind: v["kind"].as_str().expect("row kind").to_string(),
                    site,
                    inp: v["inp"].as_str().expect("row inp").to_string(),
                    code: v["code"].as_str().expect("row code").to_string(),
                    mcode: v["mcode"].as_str().expect("row mcode").to_string(),
                    d29: byte_of(&v["obs"]["d29"], "obs.d29"),
                    d2a: byte_of(&v["obs"]["d2a"], "obs.d2a"),
                    head: byte_of(&v["obs"]["head"], "obs.head"),
                    haddr: addr(&v["obs"]["haddr"], "obs.haddr"),
                    disp: addr(&v["obs"]["disp"], "obs.disp"),
                    st: byte_of(&v["obs"]["st"], "obs.st"),
                    pg: v["obs"]["pg"].as_str().unwrap_or("").to_string(),
                });
            }
            "st1" | "st2" => stubs.push(LiveStub {
                tape: v["tape"].as_str().expect("stub tape").to_string(),
                frame: num(&v["frame"], "stub frame"),
                seq: num(&v["seq"], "stub seq"),
                u: unit_of(v["t"].as_str().expect("stub t")),
                from: v["from"].as_str().unwrap_or("").to_string(),
                from_ok: v["fromOk"].as_str().unwrap_or("").to_string(),
                sp: byte_of(&v["obs"]["sp"], "obs.sp"),
                st: byte_of(&v["obs"]["st"], "obs.st"),
                ret: hex_pair(&v["obs"]["ret"], "obs.ret"),
                exit: addr(&v["obs"]["exit"], "obs.exit"),
                inp: v["inp"].as_str().expect("stub inp").to_string(),
                code: v["code"].as_str().expect("stub code").to_string(),
                mcode: v["mcode"].as_str().expect("stub mcode").to_string(),
            }),
            "gate" => gates.push(read_gates(&v)),
            other => panic!("{}:{}: unknown live record {other}", path.display(), no),
        }
    }
    let mut live = head.expect("live head");
    live.rows = rows;
    live.stubs = stubs;
    live.gates = gates;
    live
}

impl Live {
    /// Judged rows per tape, as the reader counted them.
    pub fn judged_per_tape(&self) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for row in &self.rows {
            if let Some(e) = out.iter_mut().find(|(n, _)| n == &row.tape) {
                e.1 += 1;
            } else {
                out.push((row.tape.clone(), 1));
            }
        }
        out.sort();
        out
    }
}

/// Locate the grid golden (env override `DD2_ADVTAIL_GRID`).
pub fn default_advtail_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_ADVTAIL_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_advtail_grid_v1.jsonl")
}

/// Locate the live golden (env override `DD2_ADVTAIL_LIVE`).
pub fn default_advtail_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_ADVTAIL_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_advtail_live_v1.jsonl")
}
