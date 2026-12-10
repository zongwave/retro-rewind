//! Reader for the `dd2-postgate-grid/v1` golden — the two stations downstream of
//! the enable gate (`slot_presence_mask_apply` at `$AD9B..$ADC5` and
//! `dual_slot_emit_stage` at `$ADC6..$AE20`) executed on the plain 6502
//! interpreter over stratified input domains — plus `dd2-postgate-live/v1`, the
//! same two routines observed on the three real call tapes.
//!
//! **No `R-*` name appears in this file, and none should be added.** Both
//! routines are machine plumbing whose game meaning is unevidenced (P5b34 §6.3),
//! so a pass here is a statement about machine behaviour and nothing here
//! reaches [`crate::Game::tick`].
//!
//! Each layer row is self-describing: `fix` holds the context keys the layer
//! never changes, `fields` names the keys it does change together with their
//! hex widths, and `inp` is those fields concatenated per point. Layer metadata
//! lives in `head.layers` **and** in the layer row, and this reader cross-checks
//! the two copies and panics on any disagreement — the same contract the
//! seventh channel enforces, because a golden that quietly stops describing its
//! own points is worse than no golden.
//!
//! [`replay`] rebuilds every point's memory the way the producer planted it
//! (fill, `extra` witnesses, the two `$03CC,x` read cells, then the four scalar
//! cells), runs [`crate::postgate`] over it and compares the resulting code
//! string with the golden's. Where a layer records the machine's node path, the
//! replay also compares the *node sequence* the model's own decisions imply, so
//! control flow is diffed and not only output.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use crate::postgate::{self, Ctx, StageExit};

/// Channel name, as the golden's `head.chan`.
pub const CONTRACT: &str = "dd2-postgate-grid/v1";
/// Companion live channel.
pub const LIVE_CONTRACT: &str = "dd2-postgate-live/v1";
/// Golden code width of a presence point: class + steps + `$04`.
pub const PRESENCE_CODE_W: usize = 5;
/// Golden code width of a stage point: class + steps + eleven cells.
pub const STAGE_CODE_W: usize = 25;

/// One node of a node table (`head.nodesP` / `head.nodesS`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub a: u16,
    pub n: u8,
    pub kind: String,
    pub taken: Option<u16>,
    pub next: Option<u16>,
}

/// One routine's declared shape.
#[derive(Clone, Debug)]
pub struct Routine {
    pub name: String,
    pub entry: u16,
    pub span: (u16, u16),
    pub cells: Vec<u8>,
    pub nodes: Vec<Node>,
}

impl Routine {
    /// Index of a node address, as the golden's `paths` rows spell it.
    pub fn index(&self, a: u16) -> usize {
        self.nodes
            .iter()
            .position(|n| n.a == a)
            .unwrap_or_else(|| panic!("{}: ${a:04x} is not a node start", self.name))
    }
}

/// `head.layers` entry for one layer.
#[derive(Clone, Debug)]
pub struct LayerHead {
    pub id: String,
    pub ru: String,
    pub n: usize,
    pub path: bool,
    pub tags: bool,
    pub alias: usize,
    pub bad: usize,
    pub cls: Vec<(String, usize)>,
    pub fields: Vec<(String, usize)>,
    pub fix: Value,
}

/// One layer row.
#[derive(Clone, Debug)]
pub struct Layer {
    pub id: String,
    pub ru: String,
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
    /// Hex width of one point's code, from the routine under test.
    pub fn code_width(&self) -> usize {
        match self.ru.as_str() {
            "presence" => PRESENCE_CODE_W,
            "stage" => STAGE_CODE_W,
            other => panic!("layer {}: unknown routine {other}", self.id),
        }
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
    /// The producer's tag for point `i`, if this layer tagged its points.
    pub fn tag(&self, i: usize) -> Option<&str> {
        self.tags.as_ref().map(|t| t[i].as_str())
    }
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
    pub presence: Routine,
    pub stage: Routine,
    /// `ph$0ad70..ph$0ae21` — the scan-loop call sites plus both spans, verbatim.
    pub raw: (u16, u16, Vec<u8>),
    /// `head.layers`, kept so a test can quote the producer's own per-layer
    /// bookkeeping (`cls`, `alias`, `sweep`) next to the replay.
    pub layer_heads: Vec<LayerHead>,
    pub layers: Vec<Layer>,
    pub counts: (usize, usize, usize),
    pub gate_names: Vec<String>,
    pub gates: (usize, usize),
}

impl Grid {
    /// Look up a layer by id.
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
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
    /// Points whose golden layer recorded a node path.
    pub path_checked: usize,
    /// Points whose model node sequence differs from the machine's.
    pub path_mismatch: usize,
    /// Points where the golden's own path disagrees with its step count
    /// (`sum(node.n over the path)` must equal the code's step field).
    pub path_steps_bad: usize,
    /// Stage points whose recomputed write face leaves the declared set.
    pub face_bad: usize,
}

/// Replay every grid point through [`crate::postgate`].
pub fn replay(grid: &Grid) -> Replay {
    let mut r = Replay::default();
    for layer in &grid.layers {
        let nodes = if layer.ru == "presence" {
            &grid.presence
        } else {
            &grid.stage
        };
        let presence_layer = layer.ru == "presence";
        for i in 0..layer.n {
            r.points += 1;
            let ctx = grid.ctx(layer, i);
            let mem = postgate::plant(&ctx);
            // One model run per point: the code string and the node sequence
            // must come from the same decisions, or the two checks could cancel
            // each other's disagreements out.
            let (got, model_nodes) = if presence_layer {
                let p = postgate::presence(&mem);
                (postgate::presence_code(&p), p.nodes)
            } else {
                let st = postgate::stage(&mem);
                if !postgate::face_allowed(&st.face, &postgate::STAGE_WRITE_FACE) {
                    r.face_bad += 1;
                }
                (postgate::stage_code(&st), st.nodes)
            };
            let want = layer.code(i);
            if got != want {
                r.mismatch += 1;
                if r.first.is_none() {
                    r.first = Some(format!("{}#{} want={want} got={got}", layer.id, i));
                }
            }
            if let Some(path) = layer.path(i) {
                r.path_checked += 1;
                let model = model_nodes
                    .iter()
                    .map(|a| nodes.index(*a).to_string())
                    .collect::<String>();
                if model != path {
                    r.path_mismatch += 1;
                }
                let sum: usize = path
                    .chars()
                    .map(|c| {
                        let idx = c.to_digit(10).unwrap_or(9) as usize;
                        nodes.nodes.get(idx).map(|n| usize::from(n.n)).unwrap_or(0)
                    })
                    .sum();
                let steps = usize::from(u8::from_str_radix(&want[1..3], 16).unwrap_or(0));
                if sum != steps {
                    r.path_steps_bad += 1;
                }
            }
        }
    }
    r
}

/// Live-band golden: distinct entry contexts harvested from the three tapes.
#[derive(Clone, Debug)]
pub struct Live {
    pub contract: String,
    pub rom: String,
    /// Judged presence/stage calls across all tapes, and distinct contexts.
    pub calls: (usize, usize, usize),
    pub rows: Vec<LiveRow>,
    pub tapes: Vec<TapeRow>,
}

/// One distinct call site. Presence rows are fully described by five scalars;
/// stage rows carry both planted windows verbatim.
#[derive(Clone, Debug)]
pub struct LiveRow {
    pub ru: String,
    pub tape: String,
    /// Times this context was seen in the band.
    pub n: usize,
    pub v04: u8,
    pub v05: u8,
    pub s19: u8,
    pub s1a: u8,
    pub cell19: Option<u8>,
    pub cell1a: Option<u8>,
    /// Observed exit `$04` (presence) — the tape's own reading.
    pub obs_out: Option<u8>,
    /// Observed leg execution string, e.g. `"10"` (presence).
    pub obs_legs: Option<String>,
    /// Observed first exit from the span (stage).
    pub obs_cls: Option<String>,
    /// Observed eleven destination cells (stage).
    pub obs_cells: Option<[u8; 11]>,
    pub lo: Option<Vec<u8>>,
    pub hi: Option<Vec<u8>>,
}

/// Per-tape counters, as the producer left them.
#[derive(Clone, Debug)]
pub struct TapeRow {
    pub name: String,
    pub p_calls: usize,
    pub s_calls: usize,
    pub p_uniq: usize,
    pub s_uniq: usize,
}

impl Live {
    /// Presence rows.
    pub fn presence_rows(&self) -> impl Iterator<Item = &LiveRow> {
        self.rows.iter().filter(|r| r.ru == "presence")
    }
    /// Stage rows.
    pub fn stage_rows(&self) -> impl Iterator<Item = &LiveRow> {
        self.rows.iter().filter(|r| r.ru == "stage")
    }
    /// Rebuild a row's planted context. Presence points fill the rest of memory
    /// with `$00` (the collector's shape); stage points plant the recorded
    /// windows.
    pub fn ctx(&self, row: &LiveRow) -> Ctx {
        let mut ctx = Ctx {
            v04: row.v04,
            v05: row.v05,
            s19: row.s19,
            s1a: row.s1a,
            cell19: row.cell19,
            cell1a: row.cell1a,
            junk: None,
            ..Ctx::default()
        };
        if row.ru == "presence" {
            ctx.fill = Some(0);
        } else {
            ctx.lo = row.lo.clone();
            ctx.hi = row.hi.clone();
        }
        ctx
    }
}

/// Read the live golden.
pub fn read_postgate_live<P: AsRef<Path>>(path: P) -> Live {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut contract = String::new();
    let mut rom = String::new();
    let mut calls = (0, 0, 0);
    let mut rows = Vec::new();
    let mut tapes = Vec::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => {
                contract = v["chan"].as_str().expect("chan").to_string();
                rom = v["rom"].as_str().expect("rom").to_string();
                assert_eq!(contract, LIVE_CONTRACT);
                calls = (
                    num(&v["pCalls"], "head.pCalls"),
                    num(&v["sCalls"], "head.sCalls"),
                    num(&v["uniq"], "head.uniq"),
                );
                for (k, key) in [
                    ("pOut", "pOut"),
                    ("pLeg", "pLeg"),
                    ("sCls", "sCls"),
                    ("sCells", "sCells"),
                    ("model", "model"),
                    ("conflict", "conflict"),
                ] {
                    let n = num(&v["mismatch"][key], &format!("head.mismatch.{k}"));
                    assert_eq!(
                        n, 0,
                        "the producer recorded {k} mismatch(es) in its own band"
                    );
                }
            }
            "u" => rows.push(read_live_row(&v)),
            "tape" => tapes.push(TapeRow {
                name: v["name"].as_str().expect("tape name").to_string(),
                p_calls: num(&v["pCalls"], "tape.pCalls"),
                s_calls: num(&v["sCalls"], "tape.sCalls"),
                p_uniq: num(&v["pUniq"], "tape.pUniq"),
                s_uniq: num(&v["sUniq"], "tape.sUniq"),
            }),
            other => panic!(
                "{}:{}: unknown live record type {other}",
                path.display(),
                no
            ),
        }
    }
    assert!(!rows.is_empty(), "live golden has no call sites");
    assert!(!tapes.is_empty(), "live golden has no tape rows");
    assert_eq!(calls.2, rows.len(), "head.uniq vs the number of rows");
    Live {
        contract,
        rom,
        calls,
        rows,
        tapes,
    }
}

fn read_live_row(v: &Value) -> LiveRow {
    let ru = v["ru"].as_str().expect("row ru").to_string();
    let obs_cells = v["obsCells"].as_str().map(|s| {
        assert_eq!(s.len(), 22, "obsCells must be eleven hex byte pairs");
        let mut out = [0u8; 11];
        for (i, b) in out.iter_mut().enumerate() {
            *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).expect("obsCells hex");
        }
        out
    });
    LiveRow {
        ru: ru.clone(),
        tape: v["tape"].as_str().expect("row tape").to_string(),
        n: num(&v["n"], "row.n"),
        v04: opt_byte(&v["v04"], "row.v04").unwrap_or(0),
        v05: opt_byte(&v["v05"], "row.v05").unwrap_or(0),
        s19: opt_byte(&v["s19"], "row.s19").unwrap_or(0),
        s1a: opt_byte(&v["s1a"], "row.s1a").unwrap_or(0),
        cell19: opt_byte(&v["cell19"], "row.cell19"),
        cell1a: opt_byte(&v["cell1a"], "row.cell1a"),
        obs_out: opt_byte(&v["out"], "row.out"),
        obs_legs: v["legs"].as_str().map(|s| s.to_string()),
        obs_cls: v["obsCls"].as_str().map(|s| s.to_string()),
        obs_cells,
        lo: v["zp"].as_str().map(|s| hex_bytes(s, "row.zp")),
        hi: v["w3"].as_str().map(|s| hex_bytes(s, "row.w3")),
    }
}

/// Read the grid golden.
pub fn read_postgate_grid<P: AsRef<Path>>(path: P) -> Grid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut head: Option<Grid> = None;
    let mut declared: HashMap<String, LayerHead> = HashMap::new();
    let mut layers: Vec<Layer> = Vec::new();
    let mut raw: Option<(u16, u16, Vec<u8>)> = None;
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => {
                let (g, heads) = read_head(v);
                head = Some(g);
                declared = heads.into_iter().map(|h| (h.id.clone(), h)).collect();
            }
            "raw" => {
                let lo = addr(&v["lo"], "raw.lo");
                let hi = addr(&v["hi"], "raw.hi");
                let hex = v["hex"].as_str().expect("raw.hex");
                assert_eq!(hex.len() / 2, usize::from(hi - lo), "raw window size");
                raw = Some((lo, hi, hex_bytes(hex, "raw.hex")));
            }
            "layer" => {
                let layer = read_layer(&v);
                let h = declared
                    .remove(&layer.id)
                    .unwrap_or_else(|| panic!("layer {}: not declared in head.layers", layer.id));
                assert_eq!(
                    h.ru, layer.ru,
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
    grid.raw = raw.expect("grid golden has no raw row");
    assert_eq!(
        grid.layers.iter().map(|l| l.n).sum::<usize>(),
        grid.counts.0,
        "head.counts.points disagrees with the layer rows"
    );
    grid
}

fn read_head(v: Value) -> (Grid, Vec<LayerHead>) {
    let chan = v["chan"].as_str().expect("chan").to_string();
    assert_eq!(chan, CONTRACT);
    let rout = &v["rout"];
    let routine = |key: &str, nodes: &Value| Routine {
        name: rout[key]["name"]
            .as_str()
            .expect("routine name")
            .to_string(),
        entry: addr(&rout[key]["entry"], "rout.entry"),
        span: (
            addr(&rout[key]["span"][0], "rout.span.0"),
            addr(&rout[key]["span"][1], "rout.span.1"),
        ),
        cells: rout[key]["cells"]
            .as_array()
            .expect("routine cells")
            .iter()
            .map(|c| addr(c, "routine cell") as u8)
            .collect(),
        nodes: nodes
            .as_array()
            .expect("node table")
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
            .collect(),
    };
    let presence = routine("presence", &v["nodesP"]);
    let stage = routine("stage", &v["nodesS"]);
    // The declared node tables must agree with the model's constants, or the
    // layer replay would be diffing against a routine this crate does not have.
    assert_eq!(
        presence.nodes.iter().map(|n| n.a).collect::<Vec<_>>(),
        postgate::PRESENCE_NODES,
        "head.nodesP disagrees with postgate::PRESENCE_NODES"
    );
    assert_eq!(
        stage.nodes.iter().map(|n| n.a).collect::<Vec<_>>(),
        postgate::STAGE_NODES,
        "head.nodesS disagrees with postgate::STAGE_NODES"
    );
    assert_eq!(
        presence.span,
        (postgate::PRESENCE_SPAN_LO, postgate::PRESENCE_SPAN_HI)
    );
    assert_eq!(
        stage.span,
        (postgate::STAGE_SPAN_LO, postgate::STAGE_SPAN_HI)
    );
    assert_eq!(stage.cells, postgate::CELLS.to_vec());
    let layer_heads: Vec<LayerHead> = v["layers"]
        .as_array()
        .unwrap_or_else(|| panic!("head.layers must be an array"))
        .iter()
        .map(read_layer_head)
        .collect();
    assert!(!layer_heads.is_empty(), "head.layers declares no layer");
    let counts = &v["counts"];
    (
        Grid {
            contract: chan,
            batch: v["batch"].as_str().expect("batch").to_string(),
            rom: v["rom"].as_str().expect("rom").to_string(),
            prg_block: byte(&v["prgBlock"], "head.prgBlock"),
            status0: hex_n(
                v["status0"].as_str().expect("head.status0"),
                2,
                "head.status0",
            ) as u8,
            junk_seed: num(&v["junkSeed"], "head.junkSeed") as u32,
            ret: hex_n(v["ret"].as_str().expect("head.ret"), 4, "head.ret"),
            presence,
            stage,
            raw: (0, 0, Vec::new()),
            layer_heads: Vec::new(),
            layers: Vec::new(),
            counts: (
                num(&counts["points"], "counts.points"),
                num(&counts["machinePresence"], "counts.machinePresence"),
                num(&counts["machineStage"], "counts.machineStage"),
            ),
            gate_names: v["gates"]["names"]
                .as_array()
                .expect("gates.names")
                .iter()
                .map(|g| g.as_str().expect("gate name").to_string())
                .collect(),
            gates: (
                num(&v["gates"]["pass"], "gates.pass"),
                num(&v["gates"]["fail"], "gates.fail"),
            ),
        },
        layer_heads,
    )
}

fn read_layer_head(v: &Value) -> LayerHead {
    LayerHead {
        id: v["id"].as_str().expect("layer head id").to_string(),
        ru: v["ru"].as_str().expect("layer head ru").to_string(),
        n: num(&v["n"], "layer head n"),
        path: v["path"].as_bool().expect("layer head path"),
        tags: v["tags"].as_bool().expect("layer head tags"),
        alias: num(&v["alias"], "layer head alias"),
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
    let ru = v["ru"].as_str().expect("layer ru").to_string();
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
    let inp = v["inp"].as_str().expect("layer inp").to_string();
    let codes = v["codes"].as_str().expect("layer codes").to_string();
    let per: usize = fields.iter().map(|(_, w)| w).sum();
    assert_eq!(inp.len(), per * n, "layer {id}: inp length vs point count");
    let cw = match ru.as_str() {
        "presence" => PRESENCE_CODE_W,
        "stage" => STAGE_CODE_W,
        other => panic!("layer {id}: unknown routine {other}"),
    };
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

/// Rebuild one point's context from `fix` plus one `inp` token.
pub fn decode_ctx(
    fix: &Value,
    fields: &[(String, usize)],
    token: &str,
    junk_default: u32,
    layer: &str,
    point: usize,
) -> Ctx {
    let mut ctx = Ctx {
        v04: 0,
        v05: 0,
        s19: 0,
        s1a: 1,
        cell19: None,
        cell1a: None,
        zp_pat: false,
        w3_pat: false,
        fill: None,
        junk: Some(junk_default),
        extra: Vec::new(),
        status: None,
        lo: None,
        hi: None,
    };
    let mut used = 0usize;
    for (name, w) in fields {
        let tok = &token[used..used + w];
        used += w;
        set_field(&mut ctx, name, FieldTok::Token(tok), layer, point);
    }
    for key in fix
        .as_object()
        .map(|o| o.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default()
    {
        if key == "extraPairs" {
            continue;
        }
        set_field(&mut ctx, &key, FieldTok::Json(&fix[&key]), layer, point);
    }
    ctx
}

enum FieldTok<'a> {
    Token(&'a str),
    Json(&'a Value),
}

fn set_field(ctx: &mut Ctx, name: &str, tok: FieldTok<'_>, layer: &str, point: usize) {
    let what = format!("layer {layer} point {point} field {name}");
    // Parsed lazily: a swept `extra` token is six hex digits and a style flag is
    // a bare `1`/`0`, so a helper that reads "one byte" first would reject them.
    let opt_byte = |what: &str| -> Option<u8> {
        match tok {
            FieldTok::Token(t) => {
                if t.chars().all(|c| c == '-') {
                    None
                } else {
                    Some(
                        u8::from_str_radix(t, 16)
                            .unwrap_or_else(|e| panic!("{what}: bad hex {t}: {e}")),
                    )
                }
            }
            FieldTok::Json(v) => match v {
                Value::Null => None,
                other => Some(byte(other, what)),
            },
        }
    };
    let plain = || -> u8 {
        opt_byte(&what).unwrap_or_else(|| panic!("{what}: this field is never \"not planted\""))
    };
    let flag = || -> bool {
        match tok {
            FieldTok::Token(t) => t == "1",
            FieldTok::Json(v) => v.as_bool().unwrap_or_else(|| panic!("{what}: not a bool")),
        }
    };
    match name {
        "v04" => ctx.v04 = plain(),
        "v05" => ctx.v05 = plain(),
        "s19" => ctx.s19 = plain(),
        "s1a" => ctx.s1a = plain(),
        "cell19" => ctx.cell19 = opt_byte(&what),
        "cell1a" => ctx.cell1a = opt_byte(&what),
        "fill" => ctx.fill = opt_byte(&what),
        "status" => ctx.status = opt_byte(&what),
        "zpPat" => ctx.zp_pat = flag(),
        "w3Pat" => ctx.w3_pat = flag(),
        "junk" => {
            ctx.junk = match tok {
                FieldTok::Token(t) => {
                    if t.chars().all(|c| c == '-') {
                        None
                    } else {
                        Some(u32::from_str_radix(t, 16).unwrap_or_else(|e| panic!("{what}: {e}")))
                    }
                }
                FieldTok::Json(Value::Null) => None,
                FieldTok::Json(v) => Some(num(v, &what) as u32),
            }
        }
        "extra" => {
            ctx.extra = match tok {
                FieldTok::Json(Value::Null) => Vec::new(),
                FieldTok::Json(Value::Array(a)) => a
                    .chunks(2)
                    .map(|c| {
                        assert_eq!(c.len(), 2, "{what}: odd extra list");
                        (u16::from(byte(&c[0], &what)), byte(&c[1], &what))
                    })
                    .collect(),
                FieldTok::Json(other) => panic!("{what}: unexpected fix value {other}"),
                FieldTok::Token(t) => {
                    assert_eq!(t.len(), 6, "{what}: an extra token is addr(4)+val(2)");
                    if t.chars().all(|c| c == '-') {
                        Vec::new()
                    } else {
                        vec![(
                            u16::from_str_radix(&t[0..4], 16).expect("extra addr"),
                            u8::from_str_radix(&t[4..6], 16).expect("extra val"),
                        )]
                    }
                }
            };
        }
        other => panic!("layer {layer}: no such context key {other}"),
    }
}

/// The exit class of a stage code digit, for tests that read codes directly.
pub fn exit_of_code(code: &str) -> StageExit {
    let digit = code
        .chars()
        .next()
        .and_then(|c| c.to_digit(10))
        .expect("code class digit");
    StageExit::from_code(digit as u8).expect("code class 0..2")
}

fn hex_n(s: &str, digits: usize, what: &str) -> u16 {
    assert_eq!(
        s.len(),
        digits,
        "{what}: expected {digits} hex digits, got {s}"
    );
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: bad hex {s}: {e}"))
}

/// Accepts `$adc6` (logical) and `ph$0ad70` (physical) spellings alike.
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

fn opt_byte(v: &Value, what: &str) -> Option<u8> {
    match v {
        Value::Null => None,
        other => Some(byte(other, what)),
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

/// Locate the grid golden (env override `DD2_POSTGATE_GRID`).
pub fn default_postgate_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_POSTGATE_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_postgate_grid_v1.jsonl")
}

/// Locate the live golden (env override `DD2_POSTGATE_LIVE`).
pub fn default_postgate_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_POSTGATE_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_postgate_live_v1.jsonl")
}
