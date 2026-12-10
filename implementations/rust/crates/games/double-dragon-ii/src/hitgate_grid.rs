//! Reader for the `dd2-hitgate-grid/v1` golden: the enable gate `$B14B..$B20F`
//! executed on the plain 6502 interpreter over stratified, mostly exhaustive
//! input domains, plus `dd2-hitgate-live/v1` — the same model replayed over the
//! real call band recorded by P5b35's collector.
//!
//! **No `R-*` name appears in this file, and none should be added.** What the
//! three record bits mean downstream is unevidenced (P5b35 §6), so a pass here
//! is a statement about machine behaviour, never a game rule, and nothing here
//! reaches [`crate::Game::tick`].
//!
//! The golden stores only *verdicts* per point (`head.codeRule`) plus the layer
//! recipe (`ctxDefaults`, per-layer `fix`/`sweep`, `writeOrder`, fill seed). To
//! re-diff it, this reader rebuilds the input of every point the way the
//! producer planted it — fill, write order, then **read back** — so the
//! zero-page aliases the routine falls into are inputs here too rather than
//! disagreements. [`replay`] reports the count of rebuilt points whose readback
//! differs from what was planted, and the test compares that count with the
//! golden's own per-layer `alias` field: if the reader's memory model drifts,
//! that number stops matching even while every verdict still happens to agree.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use crate::hitgate::{self, Exit, Gate, Verdict};

/// Channel name, as the golden's `head.chan`.
pub const CONTRACT: &str = "dd2-hitgate-grid/v1";
/// Companion live channel.
pub const LIVE_CONTRACT: &str = "dd2-hitgate-live/v1";
/// Zero page size the producer fills before each point.
pub const PAGE_FILL: usize = 0x800;

/// One point's declared input, before the plant/readback pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ctx {
    /// `$04`
    pub s04: u8,
    /// `$19`
    pub s19: u8,
    /// `$1A`
    pub s1a: u8,
    /// `$43[$1A]`
    pub h43: u8,
    /// `$044A[$1A]`
    pub p44a: u8,
    /// `$0034`
    pub m34: u8,
    /// `$03E0[$19]`
    pub e19: u8,
    /// `$03EE[$19]`
    pub ee19: u8,
    /// `$03C1[$19]`
    pub c119: u8,
    /// `$03E0[$1A]`
    pub e1a: u8,
    /// `$03EE[$1A]`
    pub ee1a: u8,
    /// `$03C1[$1A]`
    pub c11a: u8,
}

/// Names as the golden spells them, so a rename in the producer fails here.
const FIELDS: [(&str, usize); 12] = [
    ("q04", 0),
    ("s19", 1),
    ("s1a", 2),
    ("h43", 3),
    ("p44a", 4),
    ("m34", 5),
    ("e19", 6),
    ("ee19", 7),
    ("c119", 8),
    ("e1a", 9),
    ("ee1a", 10),
    ("c11a", 11),
];

impl Ctx {
    fn from_json(v: &Value, what: &str) -> Ctx {
        let mut c = Ctx::default();
        let obj = v
            .as_object()
            .unwrap_or_else(|| panic!("{what}: expected an object of context bytes"));
        for (k, val) in obj {
            if let Some((name, i)) = FIELDS.iter().find(|(n, _)| n == k) {
                c.set(*i, byte(val, &format!("{what}.{name}")));
            }
        }
        // Fields the object does not mention keep the head's default, which is
        // exactly why the golden has to spell `ctxDefaults` out.
        c
    }
    fn set(&mut self, i: usize, v: u8) {
        match i {
            0 => self.s04 = v,
            1 => self.s19 = v,
            2 => self.s1a = v,
            3 => self.h43 = v,
            4 => self.p44a = v,
            5 => self.m34 = v,
            6 => self.e19 = v,
            7 => self.ee19 = v,
            8 => self.c119 = v,
            9 => self.e1a = v,
            10 => self.ee1a = v,
            _ => self.c11a = v,
        }
    }
    fn get(&self, i: usize) -> u8 {
        match i {
            0 => self.s04,
            1 => self.s19,
            2 => self.s1a,
            3 => self.h43,
            4 => self.p44a,
            5 => self.m34,
            6 => self.e19,
            7 => self.ee19,
            8 => self.c119,
            9 => self.e1a,
            10 => self.ee1a,
            _ => self.c11a,
        }
    }
    /// Overlay in the producer's order: defaults, then layer fix, then the
    /// point's swept fields.
    pub fn overlay(&self, over: &Ctx, fields: &[usize]) -> Ctx {
        let mut c = *self;
        for f in fields {
            c.set(*f, over.get(*f));
        }
        c
    }
}

/// One point's verdict as recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    /// `$04` on exit.
    pub s04: u8,
    /// Which `RTS` was taken.
    pub exit: Exit,
    /// Instructions executed.
    pub steps: u8,
}

/// A swept field: either a closed range or an explicit value list.
#[derive(Clone, Debug)]
pub struct Sweep {
    pub field: String,
    pub field_index: usize,
    pub vals: Vec<u8>,
}

/// Layer metadata as the golden declares it.
#[derive(Clone, Debug)]
pub struct LayerHead {
    pub id: String,
    pub n: usize,
    pub path: bool,
    pub zero_fill: bool,
    pub note: String,
    pub sweep: Vec<Sweep>,
    pub fix: Ctx,
    /// Points whose planted context was overwritten by another plant (alias).
    pub alias: usize,
}

/// One layer: metadata plus the recorded verdicts.
pub struct Layer {
    pub head: LayerHead,
    pub codes: Vec<Code>,
    /// Node-index paths, one string per point, only for `path` layers.
    pub paths: Vec<String>,
}

/// Per-instruction coverage row.
#[derive(Clone, Debug)]
pub struct CovRow {
    pub addr: u16,
    pub mnemonic: String,
    pub seen: bool,
}

/// Golden header fields the reader needs.
#[derive(Clone, Debug)]
pub struct Head {
    pub contract: String,
    pub batch: String,
    pub rom: String,
    pub entry: u16,
    pub span: (u16, u16),
    pub stub: u16,
    pub exits: (u16, u16),
    pub cat_table: u16,
    pub raw: (u16, u16),
    pub prg_block: u8,
    pub status0: u8,
    pub fill_seed: u32,
    pub defaults: Ctx,
    pub nodes: Vec<u16>,
    pub node_sizes: Vec<u8>,
    /// `kind` / `taken` / `next` per node, so the reader can re-check that the
    /// golden's own control-flow graph is closed (every edge lands on a node
    /// start) without trusting the producer's gates.
    pub node_kinds: Vec<String>,
    pub node_taken: Vec<Option<u16>>,
    pub node_next: Vec<Option<u16>>,
    pub instr_starts: usize,
    pub exec: usize,
    pub machine_exec: usize,
    pub gates_pass: usize,
    pub gates_fail: usize,
}

/// The whole grid golden.
pub struct Grid {
    pub head: Head,
    /// ROM window the golden committed, used for the category table.
    pub raw: Vec<u8>,
    pub layers: Vec<Layer>,
    pub cov: Vec<CovRow>,
    node_index: HashMap<u16, usize>,
}

impl Grid {
    /// `head.nodes` order, which is exactly the index alphabet of the path
    /// strings.
    pub fn node_index(&self, a: u16) -> usize {
        *self
            .node_index
            .get(&a)
            .unwrap_or_else(|| panic!("node ${a:04x} is not in head.nodes"))
    }
    /// The category table as the machine's ROM window holds it.
    pub fn cat(&self) -> &[u8] {
        let start = usize::from(self.head.cat_table) - usize::from(self.head.raw.0);
        &self.raw[start..start + 0x100]
    }
    /// Rebuild the points of a layer in the producer's expansion order (last
    /// swept field fastest).
    pub fn points(&self, l: &Layer) -> Vec<Ctx> {
        let mut out = Vec::with_capacity(l.head.n);
        let total: usize = l.head.sweep.iter().map(|s| s.vals.len()).product();
        assert_eq!(total, l.head.n, "layer {}: sweep size", l.head.id);
        for idx in 0..total {
            let mut ctx = self.head.defaults.overlay(&l.head.fix, &all_fields());
            // `cross` walks the fields in declaration order and lets the **last**
            // one change fastest; decomposing `idx` from the end reproduces that.
            let mut rest = idx;
            for sw in l.head.sweep.iter().rev() {
                let len = sw.vals.len();
                assert!(len > 0, "layer {}: empty sweep on {}", l.head.id, sw.field);
                ctx.set(sw.field_index, sw.vals[rest % len]);
                rest /= len;
            }
            out.push(ctx);
        }
        out
    }
}

fn all_fields() -> Vec<usize> {
    (0..FIELDS.len()).collect()
}

/// `mulberry32`, the producer's page filler. Bit-identical to the JS original:
/// `Math.imul` is a 32-bit wrapping multiply, and the returned fraction's top
/// eight bits are what `(rnd()*256)|0` keeps.
fn mulberry32_next(state: &mut u32) -> u32 {
    *state = state.wrapping_add(0x6d2b_79f5);
    let mut t = (*state ^ (*state >> 15)).wrapping_mul(1 | *state);
    t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
    t ^ (t >> 14)
}

fn fill_page(seed: Option<u32>) -> Vec<u8> {
    let mut mem = vec![0u8; PAGE_FILL];
    if let Some(mut st) = seed.filter(|s| *s != 0) {
        for b in mem.iter_mut() {
            *b = (mulberry32_next(&mut st) >> 24) as u8;
        }
    }
    // seed 0 and "no seed" both mean a zeroed page, matching the producer.
    mem
}

/// The read-back context: what the routine actually sees after the whole plant,
/// including the cells another plant overwrote.
#[derive(Clone, Copy, Debug)]
pub struct Effective {
    /// Read-back of the twelve scalars, in the order [`crate::hitgate::Gate`] takes them.
    pub g: [u8; 12],
}

/// Plant a point's context into a filled page and read it back the way the
/// producer does, returning both the effective scalars and whether they differ
/// from what was planted (i.e. an alias point).
pub fn plant_and_readback(mem: &mut [u8], ctx: &Ctx) -> (Effective, bool) {
    // `head.writeOrder`, without the fill step (done by the caller) and without
    // the junk-extra / spec-map steps the grid never uses.
    mem[0x3e0 + usize::from(ctx.s1a)] = ctx.e1a;
    mem[0x3ee + usize::from(ctx.s1a)] = ctx.ee1a;
    mem[0x3c1 + usize::from(ctx.s1a)] = ctx.c11a;
    mem[0x3e0 + usize::from(ctx.s19)] = ctx.e19;
    mem[0x3ee + usize::from(ctx.s19)] = ctx.ee19;
    mem[0x3c1 + usize::from(ctx.s19)] = ctx.c119;
    mem[usize::from(hitgate::ZP_STATE)] = ctx.s04;
    mem[usize::from(hitgate::ZP_SLOT_A)] = ctx.s19;
    mem[usize::from(hitgate::ZP_SLOT_B)] = ctx.s1a;
    mem[(usize::from(hitgate::ZP_ANIM) + usize::from(ctx.s1a)) & 0xff] = ctx.h43;
    mem[usize::from(hitgate::AB_PARTNER) + usize::from(ctx.s1a)] = ctx.p44a;
    mem[usize::from(hitgate::ZP_MODE)] = ctx.m34;

    let s19 = u16::from(mem[usize::from(hitgate::ZP_SLOT_A)]);
    let s1a = u16::from(mem[usize::from(hitgate::ZP_SLOT_B)]);
    let cell = |base: u16, i: u16| mem[usize::from(base) + usize::from(i)];
    // `lda $43,X` is **zero-page** indexed: the effective address wraps at $FF, so
    // the read-back must wrap too. Reading `$0043 + $1A` as a 16-bit address is
    // what a linear-memory model is tempted to do and what the 6502 does not do —
    // for `$1A >= $BD` it would read past $FF and call the point an alias that the
    // machine sees as an ordinary bypass witness (P5c9, the W layer's wrap law).
    let zcell = |base: u8, i: u16| mem[usize::from(u16::from(base) + i) & 0xff];
    let mut e = [0u8; 12];
    e[0] = mem[usize::from(hitgate::ZP_STATE)];
    e[1] = s19 as u8;
    e[2] = s1a as u8;
    e[5] = mem[usize::from(hitgate::ZP_MODE)];
    e[3] = zcell(hitgate::ZP_ANIM, s1a);
    e[4] = mem[usize::from(hitgate::AB_PARTNER) + usize::from(s1a)];
    e[6] = cell(0x03e0, s19);
    e[7] = cell(0x03ee, s19);
    e[8] = cell(0x03c1, s19);
    e[9] = cell(0x03e0, s1a);
    e[10] = cell(0x03ee, s1a);
    e[11] = cell(0x03c1, s1a);

    let alias = (0..FIELDS.len()).any(|i| e[i] != ctx.get(i));
    (Effective { g: e }, alias)
}

/// The page a point is planted into. Identical for every point of a layer, so
/// [`replay`] builds it once and clones it.
pub fn page_for(grid: &Grid, l: &Layer) -> Vec<u8> {
    fill_page(if l.head.zero_fill {
        None
    } else {
        Some(grid.head.fill_seed)
    })
}

/// Rebuild one point end to end.
pub fn point_verdict(grid: &Grid, l: &Layer, ctx: &Ctx) -> (Verdict, bool) {
    let mut mem = page_for(grid, l);
    let (eff, alias) = plant_and_readback(&mut mem, ctx);
    let g = Gate {
        s04: eff.g[0],
        s19: eff.g[1],
        s1a: eff.g[2],
        h43: eff.g[3],
        p44a: eff.g[4],
        m34: eff.g[5],
        e19: eff.g[6],
        ee19: eff.g[7],
        c119: eff.g[8],
        e1a: eff.g[9],
        ee1a: eff.g[10],
        c11a: eff.g[11],
        cat: grid.cat(),
    };
    (hitgate::judge(&g), alias)
}

/// Diff one layer against its recorded verdicts.
#[derive(Debug, Default)]
pub struct Replay {
    pub id: String,
    pub n: usize,
    pub code_bad: usize,
    pub path_bad: usize,
    pub alias: usize,
    /// Points whose recorded exit was the SEC stub.
    pub stub_points: usize,
    /// Recorded stub paths that contain a bit station — must stay 0: the stub is
    /// below the entry's clear and above nothing that writes.
    pub stub_wrote_a_bit: usize,
    /// Points breaking `carry == (exit $04 & 7 == 0)`.
    pub invariant_bad: usize,
    pub first: Vec<String>,
}

/// Re-run a whole layer through [`crate::hitgate`] and compare every point.
pub fn replay(grid: &Grid, l: &Layer) -> Replay {
    let mut r = Replay {
        id: l.head.id.clone(),
        ..Default::default()
    };
    let points = grid.points(l);
    let page = page_for(grid, l);
    let stations: Vec<String> = [
        hitgate::N_WB0,
        hitgate::N_WB1,
        hitgate::N_WB2,
        hitgate::N_WB3,
    ]
    .iter()
    .map(|a| format!("{:02x}", grid.node_index(*a)))
    .collect();
    for (i, ctx) in points.iter().enumerate() {
        let mut mem = page.clone();
        let (eff, alias) = plant_and_readback(&mut mem, ctx);
        let v = judge_effective(grid, &eff);
        if alias {
            r.alias += 1;
        }
        r.n += 1;
        if !hitgate::invariant(&v) {
            r.invariant_bad += 1;
        }
        let want = l.codes[i];
        if want.exit == Exit::Stub {
            r.stub_points += 1;
            if l.head.path {
                let p = &l.paths[i];
                if stations.iter().any(|ix| contains_index(p, ix)) {
                    r.stub_wrote_a_bit += 1;
                }
            }
        }
        let got = Code {
            s04: v.s04,
            exit: v.exit,
            steps: v.steps,
        };
        if got != want {
            r.code_bad += 1;
            if r.first.len() < 3 {
                r.first.push(format!(
                    "{}#{i} ctx {:?} => {:02x}{}{:02x}, want {:02x}{}{:02x}",
                    l.head.id,
                    ctx,
                    got.s04,
                    got.exit.code(),
                    got.steps,
                    want.s04,
                    want.exit.code(),
                    want.steps
                ));
            }
            continue;
        }
        if l.head.path {
            let p: String = v
                .visits
                .iter()
                .map(|a| format!("{:02x}", grid.node_index(*a)))
                .collect();
            if p != l.paths[i] {
                r.path_bad += 1;
                if r.first.len() < 3 {
                    r.first
                        .push(format!("{}#{i} path {p} want {}", l.head.id, l.paths[i]));
                }
            }
        }
    }
    r
}
/// Run the model on an already-read-back context.
pub fn judge_effective(grid: &Grid, eff: &Effective) -> Verdict {
    let g = Gate {
        s04: eff.g[0],
        s19: eff.g[1],
        s1a: eff.g[2],
        h43: eff.g[3],
        p44a: eff.g[4],
        m34: eff.g[5],
        e19: eff.g[6],
        ee19: eff.g[7],
        c119: eff.g[8],
        e1a: eff.g[9],
        ee1a: eff.g[10],
        c11a: eff.g[11],
        cat: grid.cat(),
    };
    hitgate::judge(&g)
}

/// Does a packed index path (`"00011317…"`) contain a given two-hex node index?
///
/// Public because the test suite re-derives side membership from recorded paths
/// and must use exactly the reader's pair-alphabet matching, not a second
/// implementation of it.
pub fn contains_index(path: &str, index2: &str) -> bool {
    let b = path.as_bytes();
    b.len().is_multiple_of(2)
        && b.chunks(2)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .any(|c| c == index2)
}

/// [`plant_and_readback`] for callers that only want the effective scalars.
pub fn effective(ctx: &Ctx, seed: Option<u32>) -> (Effective, bool) {
    let mut mem = fill_page(seed);
    plant_and_readback(&mut mem, ctx)
}

fn hex_n(s: &str, digits: usize, what: &str) -> u16 {
    assert_eq!(
        s.len(),
        digits,
        "{what}: expected {digits} hex digits, got {s}"
    );
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: bad hex {s}: {e}"))
}

fn byte(v: &Value, what: &str) -> u8 {
    match v {
        Value::Number(n) => {
            n.as_u64()
                .unwrap_or_else(|| panic!("{what}: expected an integer, got {n}")) as u8
        }
        Value::String(s) => hex_n(s, 2, what) as u8,
        other => panic!("{what}: expected a byte, got {other}"),
    }
}

fn num(v: &Value, what: &str) -> usize {
    v.as_u64()
        .unwrap_or_else(|| panic!("{what}: expected a number, got {v}")) as usize
}

fn read_sweep(v: &Value, layer: &str) -> Vec<Sweep> {
    let arr = v
        .as_array()
        .unwrap_or_else(|| panic!("layer {layer}: sweep must be an array"));
    arr.iter()
        .map(|s| {
            let f = s["f"]
                .as_str()
                .unwrap_or_else(|| panic!("layer {layer}: sweep field without a name"))
                .to_string();
            let field_index = FIELDS
                .iter()
                .find(|(n, _)| *n == f)
                .unwrap_or_else(|| panic!("layer {layer}: unknown swept field {f}"))
                .1;
            let vals = if let Some(vs) = s.get("vals").and_then(Value::as_array) {
                vs.iter()
                    .map(|x| byte(x, &format!("layer {layer}.{f}")))
                    .collect()
            } else {
                let from = byte(&s["from"], &format!("layer {layer}.{f}.from"));
                let to = byte(&s["to"], &format!("layer {layer}.{f}.to"));
                (u16::from(from)..=u16::from(to)).map(|x| x as u8).collect()
            };
            Sweep {
                field: f,
                field_index,
                vals,
            }
        })
        .collect()
}

/// Layer metadata is declared in `head.layers`, not on the `layer` records.
///
/// The golden duplicates `id`/`n`/`path`/`zero` on both sides; [`read_hitgate_grid`]
/// cross-checks the two copies, so a producer that changes one and not the other
/// is caught here rather than silently re-interpreting the recorded verdicts.
fn read_layer_head(v: &Value) -> LayerHead {
    let id = v["id"].as_str().expect("layer id").to_string();
    LayerHead {
        n: num(&v["n"], &format!("layer {id}.n")),
        path: v["path"].as_bool().expect("layer path"),
        zero_fill: v["zero"].as_bool().expect("layer zero"),
        note: v["note"].as_str().unwrap_or("").to_string(),
        sweep: read_sweep(&v["sweep"], &id),
        fix: Ctx::from_json(&v["fix"], &format!("layer {id}.fix")),
        alias: num(&v["alias"], &format!("layer {id}.alias")),
        id,
    }
}

fn read_codes(s: &str, n: usize, layer: &str) -> Vec<Code> {
    assert_eq!(
        s.len(),
        n * 5,
        "layer {layer}: {} hex chars for {n} points",
        s.len()
    );
    (0..n)
        .map(|i| {
            let at = |k: usize| &s[i * 5 + k..i * 5 + k + 1];
            let s04 = u8::from_str_radix(&s[i * 5..i * 5 + 2], 16).expect("v04 hex");
            let exit = Exit::from_code(at(2).parse::<u8>().expect("exit digit"))
                .unwrap_or_else(|| panic!("layer {layer}: bad exit code {}", at(2)));
            let steps = u8::from_str_radix(&s[i * 5 + 3..i * 5 + 5], 16).expect("steps hex");
            Code { s04, exit, steps }
        })
        .collect()
}

/// Read the grid golden.
pub fn read_hitgate_grid<P: AsRef<Path>>(path: P) -> Grid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut head: Option<Head> = None;
    let mut raw: Option<Vec<u8>> = None;
    let mut layers: Vec<Layer> = Vec::new();
    let mut cov: Vec<CovRow> = Vec::new();
    let mut layer_heads: HashMap<String, LayerHead> = HashMap::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => {
                assert_eq!(v["chan"].as_str().expect("chan"), CONTRACT);
                let defaults = Ctx::from_json(&v["ctxDefaults"], "head.ctxDefaults");
                let extra: Vec<(String, Value)> = v["ctxDefaults"]
                    .as_object()
                    .map(|o| {
                        o.iter()
                            .filter(|(k, _)| !FIELDS.iter().any(|(n, _)| n == k))
                            .map(|(k, x)| (k.clone(), x.clone()))
                            .collect()
                    })
                    .unwrap_or_default();
                for (k, x) in &extra {
                    let empty = match k.as_str() {
                        "e" | "ee" | "c1" => x.as_object().map(|o| o.is_empty()) == Some(true),
                        "junkExtra" => x.is_null(),
                        _ => false,
                    };
                    assert!(
                        empty,
                        "head.ctxDefaults.{k} is not empty: this reader would have to plant it too"
                    );
                }
                let declared = v["layers"]
                    .as_array()
                    .unwrap_or_else(|| panic!("head.layers must be an array"));
                assert!(!declared.is_empty(), "head.layers declares no layer");
                layer_heads = declared
                    .iter()
                    .map(|l| {
                        let h = read_layer_head(l);
                        (h.id.clone(), h)
                    })
                    .collect();
                let nodes: Vec<u16> = v["nodes"]
                    .as_array()
                    .expect("head.nodes")
                    .iter()
                    .map(|n| hex_n(n["a"].as_str().expect("node addr"), 4, "head.nodes.a"))
                    .collect();
                let node_sizes: Vec<u8> = v["nodes"]
                    .as_array()
                    .expect("head.nodes")
                    .iter()
                    .map(|n| byte(&n["n"], "head.nodes.n"))
                    .collect();
                let edge = |n: &Value, k: &str| match &n[k] {
                    Value::Null => None,
                    other => Some(hex_n(
                        other.as_str().expect("node edge address"),
                        4,
                        "head.nodes.edge",
                    )),
                };
                let nlist = v["nodes"].as_array().expect("head.nodes");
                let node_kinds: Vec<String> = nlist
                    .iter()
                    .map(|n| n["kind"].as_str().expect("node kind").to_string())
                    .collect();
                let node_taken: Vec<Option<u16>> = nlist.iter().map(|n| edge(n, "taken")).collect();
                let node_next: Vec<Option<u16>> = nlist.iter().map(|n| edge(n, "next")).collect();
                head = Some(Head {
                    contract: v["chan"].as_str().expect("chan").to_string(),
                    batch: v["batch"].as_str().expect("batch").to_string(),
                    rom: v["rom"].as_str().expect("rom").to_string(),
                    entry: hex_n(v["entry"].as_str().expect("entry"), 4, "head.entry"),
                    span: (
                        hex_n(v["span"][0].as_str().expect("span lo"), 4, "head.span.0"),
                        hex_n(v["span"][1].as_str().expect("span hi"), 4, "head.span.1"),
                    ),
                    stub: hex_n(v["stub"].as_str().expect("stub"), 4, "head.stub"),
                    exits: (
                        hex_n(
                            v["exits"]["clc"].as_str().expect("clc"),
                            4,
                            "head.exits.clc",
                        ),
                        hex_n(
                            v["exits"]["sec"].as_str().expect("sec"),
                            4,
                            "head.exits.sec",
                        ),
                    ),
                    cat_table: hex_n(
                        v["catTable"].as_str().expect("catTable"),
                        4,
                        "head.catTable",
                    ),
                    raw: (
                        hex_n(v["raw"][0].as_str().expect("raw lo"), 4, "head.raw.0"),
                        hex_n(v["raw"][1].as_str().expect("raw hi"), 4, "head.raw.1"),
                    ),
                    prg_block: byte(&v["prgBlock"], "head.prgBlock"),
                    status0: byte(&v["status0"], "head.status0"),
                    fill_seed: num(&v["fillSeed"], "head.fillSeed") as u32,
                    defaults,
                    nodes,
                    node_sizes,
                    node_kinds,
                    node_taken,
                    node_next,
                    instr_starts: num(&v["instrStarts"], "head.instrStarts"),
                    exec: num(&v["exec"], "head.exec"),
                    machine_exec: num(&v["machineExec"], "head.machineExec"),
                    gates_pass: num(&v["gates"]["pass"], "head.gates.pass"),
                    gates_fail: num(&v["gates"]["fail"], "head.gates.fail"),
                });
            }
            "raw" => {
                let lo = hex_n(v["lo"].as_str().expect("raw lo"), 4, "raw.lo");
                let hi = hex_n(v["hi"].as_str().expect("raw hi"), 4, "raw.hi");
                let h = v["hex"].as_str().expect("raw.hex");
                assert_eq!(
                    h.len() as usize / 2,
                    usize::from(hi - lo),
                    "raw window size"
                );
                raw = Some(
                    (0..h.len() / 2)
                        .map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).expect("raw byte"))
                        .collect(),
                );
            }
            "layer" => {
                let id = v["id"].as_str().expect("layer id").to_string();
                let n = num(&v["n"], &format!("layer {id}.n"));
                let head2 = layer_heads
                    .remove(&id)
                    .unwrap_or_else(|| panic!("layer {id}: not declared in head.layers"));
                assert_eq!(head2.n, n, "layer {id}: n differs from head.layers");
                assert_eq!(
                    head2.path,
                    v["path"].as_bool().expect("layer path"),
                    "layer {id}: path differs from head.layers"
                );
                assert_eq!(
                    head2.zero_fill,
                    v["zero"].as_bool().expect("layer zero"),
                    "layer {id}: zero differs from head.layers"
                );
                let codes = read_codes(v["codes"].as_str().expect("layer codes"), n, &id);
                let paths = if head2.path {
                    let ps: Vec<&str> = v["paths"]
                        .as_str()
                        .expect("layer paths")
                        .split(',')
                        .collect();
                    assert_eq!(ps.len(), n, "layer {id}: path count");
                    ps.iter().map(|s| s.to_string()).collect()
                } else {
                    Vec::new()
                };
                layers.push(Layer {
                    head: head2,
                    codes,
                    paths,
                });
            }
            "cov" => {
                for row in v["rows"].as_array().expect("cov rows") {
                    cov.push(CovRow {
                        addr: hex_n(row["a"].as_str().expect("cov a"), 4, "cov.a"),
                        mnemonic: row["mn"].as_str().expect("cov mn").to_string(),
                        seen: num(&row["seen"], "cov.seen") == 1,
                    });
                }
            }
            other => panic!("{}:{}: unexpected record {other}", path.display(), no),
        }
    }
    let head = head.expect("the grid golden carries a head line");
    assert!(
        layer_heads.is_empty(),
        "head.layers declares {} layer(s) the file never records: {:?}",
        layer_heads.len(),
        {
            let mut ids: Vec<&str> = layer_heads.keys().map(String::as_str).collect();
            ids.sort_unstable();
            ids
        }
    );
    assert!(
        head.cat_table >= head.raw.0
            && usize::from(head.cat_table) - usize::from(head.raw.0) + 0x100
                <= raw.as_ref().map_or(0, Vec::len),
        "the category table must sit inside the committed raw window"
    );
    let node_index = head
        .nodes
        .iter()
        .enumerate()
        .map(|(i, a)| (*a, i))
        .collect();
    Grid {
        head,
        raw: raw.expect("the grid golden carries a raw line"),
        layers,
        cov,
        node_index,
    }
}

/// One tape's live-band statistics.
#[derive(Clone, Debug)]
pub struct LiveTape {
    pub name: String,
    pub calls: usize,
    pub mismatch_live: usize,
    pub mismatch_model: usize,
    pub int_window: usize,
    pub uniq: usize,
}

/// One distinct call context of the live band, exactly as recorded.
///
/// `key` is the twelve-byte entry context in [`crate::hitgate::Gate`] field order
/// (the golden spells it out as `key` precisely so a reader does not have to guess
/// the order), `out`/`c` are what the **tape** observed on exit, and `mv`/`mc`/
/// `steps` what the reference machine replayed. `n` counts how often this context
/// occurred; `conflict` is nonzero if one entry context ever produced two
/// different verdicts.
#[derive(Clone, Debug)]
pub struct LiveRow {
    /// Entry context, `Gate` field order.
    pub key: [u8; 12],
    /// `$04` observed on exit, from the tape.
    pub out: u8,
    /// Carry observed on exit, from the tape.
    pub c: u8,
    /// `$04` replayed by the reference machine.
    pub mv: u8,
    /// Carry replayed by the reference machine.
    pub mc: u8,
    /// Instructions the reference machine executed.
    pub steps: u8,
    /// Occurrences of this context across the tape.
    pub n: usize,
    /// Times this context produced more than one verdict.
    pub conflict: usize,
    /// Tape this context came from.
    pub tape: String,
}

/// `dd2-hitgate-live/v1`: the same model over the real call band.
pub struct Live {
    pub contract: String,
    pub rom: String,
    pub calls: usize,
    pub uniq: usize,
    pub mismatch_live: usize,
    pub mismatch_model: usize,
    pub g12_pass: usize,
    pub g12_fail: usize,
    /// One row per distinct call context; must have [`Self::uniq`] entries.
    pub rows: Vec<LiveRow>,
    pub tapes: Vec<LiveTape>,
}

/// Twelve hex bytes, in [`crate::hitgate::Gate`] field order.
fn read_key(v: &Value, what: &str) -> [u8; 12] {
    let h = v.as_str().unwrap_or_else(|| panic!("{what}: expected hex"));
    assert_eq!(h.len(), 24, "{what}: expected 12 hex bytes, got {h}");
    let mut k = [0u8; 12];
    for (i, b) in k.iter_mut().enumerate() {
        *b = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16)
            .unwrap_or_else(|e| panic!("{what}: bad hex byte at {i}: {e}"));
    }
    k
}

/// Read the live-band golden.
pub fn read_hitgate_live<P: AsRef<Path>>(path: P) -> Live {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut head: Option<Live> = None;
    let mut rows: Vec<LiveRow> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line).expect("live json");
        match v["t"].as_str().expect("record type") {
            "head" => {
                assert_eq!(v["chan"].as_str().expect("chan"), LIVE_CONTRACT);
                head = Some(Live {
                    contract: LIVE_CONTRACT.to_string(),
                    rom: v["rom"].as_str().expect("rom").to_string(),
                    calls: num(&v["calls"], "live.calls"),
                    uniq: num(&v["uniq"], "live.uniq"),
                    mismatch_live: num(&v["mismatchLive"], "live.mismatchLive"),
                    mismatch_model: num(&v["mismatchModel"], "live.mismatchModel"),
                    g12_pass: num(&v["g12"]["pass"], "live.g12.pass"),
                    g12_fail: num(&v["g12"]["fail"], "live.g12.fail"),
                    rows: Vec::new(),
                    tapes: Vec::new(),
                });
            }
            "u" => rows.push(LiveRow {
                key: read_key(&v["key"], "live.u.key"),
                out: byte(&v["out"], "live.u.out"),
                c: byte(&v["c"], "live.u.c"),
                mv: byte(&v["mv"], "live.u.mv"),
                mc: byte(&v["mc"], "live.u.mc"),
                steps: byte(&v["steps"], "live.u.steps"),
                n: num(&v["n"], "live.u.n"),
                conflict: match &v["conflict"] {
                    Value::Null => 0,
                    other => num(other, "live.u.conflict"),
                },
                tape: v["tape"].as_str().expect("live.u.tape").to_string(),
            }),
            "tape" => {
                let t = LiveTape {
                    name: v["name"].as_str().expect("tape name").to_string(),
                    calls: num(&v["calls"], "tape.calls"),
                    mismatch_live: num(&v["mismatchLive"], "tape.mismatchLive"),
                    mismatch_model: num(&v["mismatchModel"], "tape.mismatchModel"),
                    int_window: num(&v["intWindow"], "tape.intWindow"),
                    uniq: num(&v["uniq"], "tape.uniq"),
                };
                head.as_mut().expect("live head before tapes").tapes.push(t);
            }
            other => panic!("live: unexpected record {other}"),
        }
    }
    let mut live = head.expect("the live golden carries a head line");
    live.rows = rows;
    live
}

/// Locate the grid golden (env override `DD2_HITGATE_GRID`, else repo-relative).
pub fn default_hitgate_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_HITGATE_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_hitgate_grid_v1.jsonl")
}

/// Locate the live-band golden (env override `DD2_HITGATE_LIVE`).
pub fn default_hitgate_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_HITGATE_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_hitgate_live_v1.jsonl")
}
