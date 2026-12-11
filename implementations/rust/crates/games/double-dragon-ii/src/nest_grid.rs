//! Reading and replaying the **`dd2-nest-grid/v1`** golden — the twelfth channel.
//!
//! **No `R-*` name appears in this file, and none should be added.** A reader and a
//! differ carry no game meaning: what this module can say is only that a planted
//! machine context reproduces the machine's word, point by point. Nothing here reaches
//! [`crate::Game::tick`], and no clean replay here is evidence about when the motion
//! layer runs for a slot.
//!
//! The golden is the machine's own log: for every grid point it stores the planted
//! context (`inp`) and the machine's exit readings (`mcode`, an 81-character word —
//! [`crate::nest::code`] documents the layout). This module decodes both sides and runs
//! the point through [`crate::nest`] *independently*, which is what makes the diff a
//! cross-check instead of a restatement:
//!
//! ```text
//!   inp  ──► nest::plant ──► nest::derive ──► nest::law_clauses ──► predict / refuse
//!                                                                        │
//!                                                        code(Out) ── compare ── mcode
//! ```
//!
//! Two separate questions are counted separately, on purpose:
//! * **the prediction boundary** — does this crate refuse exactly the points the
//!   producer refused? (The producer also refuses on interrupts, which a re-player
//!   cannot see; the golden carries `head.law_domain.obs_why` so the two sets can be
//!   reconciled instead of silently merged.)
//! * **the numbers inside the boundary** — the 81-character word, column by column.
//!
//! The laws over *machine* words ([`Replay::stack_bad`] and friends) are re-derived
//! from the planted scene and the golden's own readings, not from this crate's model,
//! so they keep holding even for points the model refuses to predict.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::nest::Prg;
use crate::nest::{
    self, advance_want, derive, law_clauses, member_of_k, plant, predict, read_kind, Ctx, Kind,
    Member, Refusal,
};

/// Golden schema this module understands.
pub const CONTRACT: &str = "dd2-nest-grid/v1";
/// Width of the encoded input word (`head.enc.inp_w`).
pub const INP_W: usize = 62;
/// Input columns, in the producer's order.
pub const INP_FIELDS: [(&str, usize); 28] = [
    ("k", 2),
    ("a", 2),
    ("st", 2),
    ("x", 2),
    ("y", 2),
    ("sp", 2),
    ("x11", 2),
    ("x12", 2),
    ("f0f", 2),
    ("p29", 2),
    ("p2a", 2),
    ("p2b", 2),
    ("p2c", 2),
    ("seed", 8),
    ("flag", 2),
    ("bf", 2),
    ("il", 2),
    ("ih", 2),
    ("sb0", 2),
    ("sb1", 2),
    ("sb2", 2),
    ("sb3", 2),
    ("stk0", 2),
    ("stk1", 2),
    ("pg0", 2),
    ("pg1", 2),
    ("pg2", 2),
    ("pg3", 2),
];
/// Code columns as `(name, offset, width)`; `crate::nest::CODE_W` is the total.
pub const CODE_FIELDS: [(&str, usize, usize); 25] = [
    ("cls", 0, 2),
    ("steps", 2, 3),
    ("status", 5, 2),
    ("sp", 7, 2),
    ("adv", 9, 2),
    ("xtgt", 11, 4),
    ("p29", 15, 2),
    ("p2a", 17, 2),
    ("p2b", 19, 2),
    ("p2c", 21, 2),
    ("hops", 23, 3),
    ("minSp", 26, 2),
    ("s", 28, 4),
    ("row", 32, 2),
    ("retSp", 34, 2),
    ("retP", 36, 4),
    ("ea1", 40, 4),
    ("dv1", 44, 2),
    ("ea2", 46, 4),
    ("dv2", 50, 2),
    ("ea3", 52, 4),
    ("dv3", 56, 2),
    ("ea4", 58, 4),
    ("dv4", 62, 2),
    ("face", 64, 17),
];

/// `(offset, width)` of one code column.
#[must_use]
pub fn code_field(name: &str) -> (usize, usize) {
    CODE_FIELDS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map(|&(_, off, w)| (off, w))
        .unwrap_or_else(|| panic!("unknown code column {name}"))
}

/// One hex column of a code word as a number.
#[must_use]
pub fn field(code: &str, name: &str) -> u32 {
    let (off, w) = code_field(name);
    assert!(
        code.len() >= off + w,
        "code word too short for {name}: {} < {}",
        code.len(),
        off + w
    );
    u32::from_str_radix(&code[off..off + w], 16).unwrap_or_else(|e| {
        panic!(
            "code column {name} = {:?} is not hex: {e}",
            &code[off..off + w]
        )
    })
}

fn hex_u8(inp: &str, off: usize) -> u8 {
    u8::from_str_radix(&inp[off..off + 2], 16).unwrap_or_else(|e| panic!("inp byte @{off}: {e}"))
}

/// Decode one `inp` word into a plantable context.
///
/// Columns follow [`INP_FIELDS`] exactly, so every offset below is the running sum
/// of the declared widths — `head.enc.inp_w` is the total and is asserted against
/// the word length before anything is read. The `stk` columns are a *pair*: the
/// `stk` plant bit decides whether they mean anything at all (the golden carries no
/// per-column null marker), so the bit decides, not the values.
#[must_use]
pub fn decode_inp(inp: &str, what: &str) -> Ctx {
    let want = INP_FIELDS.iter().map(|(_, w)| w).sum::<usize>();
    assert_eq!(want, INP_W, "{what}: INP_FIELDS widths do not sum to INP_W");
    assert_eq!(
        inp.len(),
        INP_W,
        "{what}: inp width {} != {INP_W}",
        inp.len()
    );
    let mut ctx = Ctx {
        m: member_of_k(hex_u8(inp, 0)),
        ..Ctx::default()
    };
    ctx.a = hex_u8(inp, 2);
    ctx.st = hex_u8(inp, 4);
    ctx.x = hex_u8(inp, 6);
    ctx.y = hex_u8(inp, 8);
    ctx.sp = hex_u8(inp, 10);
    ctx.x11 = hex_u8(inp, 12);
    ctx.x12 = hex_u8(inp, 14);
    ctx.f0f = hex_u8(inp, 16);
    ctx.p29 = hex_u8(inp, 18);
    ctx.p2a = hex_u8(inp, 20);
    ctx.p2b = hex_u8(inp, 22);
    ctx.p2c = hex_u8(inp, 24);
    ctx.seed = u32::from_str_radix(&inp[26..34], 16).unwrap_or_else(|e| {
        panic!(
            "{what}: inp column seed = {:?} is not hex: {e}",
            &inp[26..34]
        )
    });
    ctx.flag = hex_u8(inp, 34);
    ctx.bf = hex_u8(inp, 36);
    ctx.il = hex_u8(inp, 38);
    ctx.ih = hex_u8(inp, 40);
    ctx.sb = [
        hex_u8(inp, 42),
        hex_u8(inp, 44),
        hex_u8(inp, 46),
        hex_u8(inp, 48),
    ];
    let (s0, s1) = (hex_u8(inp, 50), hex_u8(inp, 52));
    ctx.stk = if ctx.flag & nest::FLAG_STK != 0 {
        Some([s0, s1])
    } else {
        None
    };
    ctx.pg = [
        hex_u8(inp, 54),
        hex_u8(inp, 56),
        hex_u8(inp, 58),
        hex_u8(inp, 60),
    ];
    ctx
}

/// Encode a context back into an `inp` word, using the widths this module declares in
/// [`INP_FIELDS`].
///
/// This exists so the round trip can be tested: [`decode_inp`] followed by
/// `encode_inp` must return the golden's own token for every point. A column dropped,
/// duplicated or re-ordered breaks that immediately, which is the only defence against
/// a re-player quietly reading field 12 where the producer wrote field 14 — the exact
/// mistake the first version of this module made with `seed`.
#[must_use]
pub fn encode_inp(ctx: &Ctx) -> String {
    let mut out = String::with_capacity(INP_W);
    let mut push = |v: u32, w: usize| out.push_str(&format!("{v:0w$x}"));
    for (name, w) in INP_FIELDS {
        let v: u32 = match name {
            "k" => u32::from(ctx.m.k()),
            "a" => u32::from(ctx.a),
            "st" => u32::from(ctx.st),
            "x" => u32::from(ctx.x),
            "y" => u32::from(ctx.y),
            "sp" => u32::from(ctx.sp),
            "x11" => u32::from(ctx.x11),
            "x12" => u32::from(ctx.x12),
            "f0f" => u32::from(ctx.f0f),
            "p29" => u32::from(ctx.p29),
            "p2a" => u32::from(ctx.p2a),
            "p2b" => u32::from(ctx.p2b),
            "p2c" => u32::from(ctx.p2c),
            "seed" => ctx.seed,
            "flag" => u32::from(ctx.flag),
            "bf" => u32::from(ctx.bf),
            "il" => u32::from(ctx.il),
            "ih" => u32::from(ctx.ih),
            "sb0" => u32::from(ctx.sb[0]),
            "sb1" => u32::from(ctx.sb[1]),
            "sb2" => u32::from(ctx.sb[2]),
            "sb3" => u32::from(ctx.sb[3]),
            "stk0" => u32::from(ctx.stk.map_or(0, |s| s[0])),
            "stk1" => u32::from(ctx.stk.map_or(0, |s| s[1])),
            "pg0" => u32::from(ctx.pg[0]),
            "pg1" => u32::from(ctx.pg[1]),
            "pg2" => u32::from(ctx.pg[2]),
            "pg3" => u32::from(ctx.pg[3]),
            other => panic!("unknown inp column {other}"),
        };
        push(v, w);
    }
    assert_eq!(out.len(), INP_W, "encoded inp width");
    out
}

/// `head.members[]` — one nested member's contract.
#[derive(Clone, Debug)]
pub struct MemberHead {
    /// Table index.
    pub k: u8,
    /// Body entry.
    pub entry: u16,
    /// The `jsr $AE66` site.
    pub jsr: u16,
    /// `jsr + 3`.
    pub ret: u16,
    /// Which scalar cell indexes `$bf,X` (`$11`/`$12`).
    pub idx_src: u8,
    /// Which ROM offset table the member uses (`k7`/`k8`), if any.
    pub off_src: Option<String>,
    /// `pair` (inline 16-bit) or `rel` (inline single byte).
    pub sub_law: String,
    /// `lit` (ROM immediate) or `stream1` (read back from the main stream).
    pub adv_kind: String,
    /// The literal, for the `lit` kind.
    pub adv_lit: Option<u8>,
    /// Nodes in this member's own body.
    pub nodes: usize,
    /// Branch sites inside the body.
    pub branches: Vec<u16>,
}

/// `head.multihop` — the accounting for chains that hop before they come back.
#[derive(Clone, Debug, Default)]
pub struct Multihop {
    /// `hops -> points`.
    pub returns: BTreeMap<String, usize>,
    /// `(return-site pointer - sub-stream pointer) -> points`.
    pub delta: BTreeMap<String, usize>,
    /// Off-member node *reads* performed by multi-hop points.
    pub offmember_reads: usize,
    /// The distinct off-member nodes those reads touched.
    pub offmember_nodes: Vec<String>,
    /// How many of those reads landed outside the family node union.
    pub offfamily_reads: usize,
    /// Size of the family node union (18 table bodies plus the shared segments).
    pub family_union: usize,
    /// The producer's own note.
    pub note: String,
}

/// `head.law_domain` — how many points fell outside the derivation's domain.
#[derive(Clone, Debug, Default)]
pub struct LawDomain {
    /// Points outside the domain.
    pub points: usize,
    /// Of those, how many the machine still brought back to the return site.
    pub machine_returned: usize,
    /// `clause -> points`.
    pub clauses: BTreeMap<String, usize>,
    /// Clause names as declared by the producer.
    pub clause_names: BTreeMap<String, String>,
    /// `refusal reason -> points`.
    pub obs_why: BTreeMap<String, usize>,
}

/// `head.cross_channel` — the eleventh channel's k0-return destinations.
///
/// The head deliberately keeps only the *set* claim (`outside_return_sites` empty) plus
/// the read count: how often each destination happens belongs to that channel's
/// observation band, so this channel does not restate those counts as its own law.
/// Counts are still available — recount them from the tape with [`cross_returns`] — and
/// the two must agree, which is what keeps the set claim from resting on a stale number.
#[derive(Clone, Debug, Default)]
pub struct CrossChannel {
    /// Which tape the reads came from.
    pub src: String,
    /// Number of k0 returns read.
    pub reads: usize,
    /// Destinations outside {direct exit} ∪ {the three return sites}; must be empty.
    pub outside: Vec<String>,
    /// Where a *directly* dispatched k0 returns to.
    pub direct_exit: String,
    /// `return-site address -> member`.
    pub return_sites: BTreeMap<String, String>,
    /// The producer's own caveat, kept verbatim: it is what stops a reader from
    /// turning "b043 never happens here" into "k8 never nests".
    pub note: String,
}

/// One gate row (`head.gates[]`).
#[derive(Clone, Debug)]
pub struct Gate {
    /// Gate id, e.g. `G15-multihop`.
    pub id: String,
    /// Whether it passed.
    pub ok: bool,
    /// Its note, kept verbatim so a reading can be quoted from the golden.
    pub note: String,
}

/// One point row.
#[derive(Clone, Debug)]
pub struct Row {
    /// Layer id, e.g. `SUBROW@7`.
    pub layer: String,
    /// Table index of the member the point ran.
    pub k: u8,
    /// Encoded planted context.
    pub inp: String,
    /// The machine's code word.
    pub mcode: String,
    /// The producer's model word, or `None` for an observed (unpredicted) point.
    pub rcode: Option<String>,
    /// Machine exit class.
    pub cls: String,
    /// Advance-tail entries the machine crossed.
    pub hops: u32,
    /// Machine step count.
    pub steps: u32,
    /// Write-face size.
    pub wfn: usize,
    /// Write-face addresses, comma separated.
    pub wf: String,
}

/// The whole golden.
#[derive(Clone, Debug)]
pub struct Grid {
    /// `head.schema`.
    pub schema: String,
    /// `head.rom_md5`.
    pub rom_md5: String,
    /// `head.head_law`.
    pub head_law: String,
    /// `head.rts_members`.
    pub rts_members: Vec<u8>,
    /// `head.vec_hits`: vector address -> indices that point at it.
    pub vec_hits: BTreeMap<String, Vec<usize>>,
    /// `head.vec_offtable` counts.
    pub vec_offtable: (usize, usize, usize),
    /// `head.off_tables`: name -> (address, bytes).
    pub off_tables: Vec<(String, u16, Vec<u8>)>,
    /// `head.members`.
    pub members: Vec<MemberHead>,
    /// `head.plantOrder`.
    pub plant_order: Vec<String>,
    /// `head.multihop`.
    pub multihop: Multihop,
    /// `head.law_domain`.
    pub law_domain: LawDomain,
    /// `head.cross_channel`.
    pub cross_channel: CrossChannel,
    /// `head.laws` — the producer's one-line statements, kept verbatim.
    pub laws: BTreeMap<String, String>,
    /// `head.gates`.
    pub gates: Vec<Gate>,
    /// `head.points`.
    pub points_head: usize,
    /// `head.obs_only`.
    pub obs_only_head: usize,
    /// `head.enc.inp` — the producer's own column table, read verbatim so a test can
    /// hold [`INP_FIELDS`] against it.
    pub enc_inp: Vec<(String, usize)>,
    /// `head.enc.code` — the producer's own code columns.
    pub enc_code: Vec<(String, usize, usize)>,
    /// `head.enc.inp_w` / `head.enc.code_w`.
    pub enc_w: (usize, usize),
    /// `head.enc.face_slots` / `head.enc.merged_max`.
    pub enc_slots: (usize, usize),
    /// `head.enc.cls` — exit-class codes.
    pub cls_codes: BTreeMap<String, usize>,
    /// The cartridge viewport (`t:"raw"`), so the re-player never reads a JS-side file.
    pub rom: Prg,
    /// Every point row, in golden order.
    pub rows: Vec<Row>,
}

/// Everything a full replay counts. The split between `code_bad` (numbers inside the
/// prediction boundary) and the two refusal-mismatch lists (the boundary itself) is
/// the point: a channel that quietly predicted *more* than the producer would show up
/// in the second list, not as a green run.
#[derive(Clone, Debug, Default)]
pub struct Replay {
    /// Points replayed.
    pub points: usize,
    /// Golden rows the producer predicted.
    pub predicted: usize,
    /// Rows both sides predict.
    pub both_predict: usize,
    /// Rows where this crate's code word differs from the machine's.
    pub code_bad: usize,
    /// Up to a dozen differing rows, formatted for a failure message.
    pub code_samples: Vec<String>,
    /// The producer predicted them, this crate refused.
    pub golden_predicted_here_refused: Vec<String>,
    /// This crate predicted them, the producer refused.
    pub golden_refused_here_predicted: Vec<String>,
    /// Refusals by reason, from *this* crate's own analysis.
    pub refusals: BTreeMap<String, usize>,
    /// Broken domain clauses, counted here.
    pub clause_hist: BTreeMap<String, usize>,
    /// Domain points (the scope the laws below are quotable on).
    pub law_points: usize,
    /// Returning points inside that scope (`cls == ret`).
    pub ret_points: usize,
    /// Stack-law violations in the machine's own readings.
    pub stack_bad: usize,
    /// `$29:$2A`-restore violations.
    pub restore_bad: usize,
    /// Return-site law violations (`retP == s`, `xtgt == $B139`, one hop only).
    pub ret_site_bad: usize,
    /// Advance-law violations.
    pub adv_bad: usize,
    /// One-hop return-condition violations (`(row & $7F) == 0` versus `cls/hops`).
    pub return_bad: usize,
    /// Machine points that came back after at least one hop.
    pub multihop_points: usize,
    /// Distinct write-face addresses any predicted point wrote.
    pub face_addr_max: usize,
}

/// Replay every point of the golden through [`crate::nest`].
#[must_use]
pub fn replay(grid: &Grid) -> Replay {
    let mut r = Replay::default();
    for row in &grid.rows {
        let what = format!("{} inp={}", row.layer, row.inp);
        let ctx = decode_inp(&row.inp, &what);
        let mem = plant(&ctx, &grid.rom);
        let d = derive(&ctx, &grid.rom);
        r.points += 1;
        let golden_pred = row.rcode.is_some();
        if golden_pred {
            r.predicted += 1;
        }
        match predict(&ctx, &mem, &grid.rom) {
            Ok(out) => {
                if !golden_pred {
                    r.golden_refused_here_predicted
                        .push(format!("{what} cls={}", row.cls));
                    continue;
                }
                r.both_predict += 1;
                let mine = nest::code(&out);
                if mine != row.mcode {
                    r.code_bad += 1;
                    if r.code_samples.len() < 12 {
                        let cols: Vec<String> = CODE_FIELDS
                            .iter()
                            .filter(|(_, off, w)| {
                                mine[*off..*off + *w] != row.mcode[*off..*off + *w]
                            })
                            .map(|(n, off, w)| {
                                format!(
                                    "{n}={}!={}",
                                    &mine[*off..*off + *w],
                                    &row.mcode[*off..*off + *w]
                                )
                            })
                            .collect();
                        r.code_samples.push(format!("{what} {}", cols.join(" ")));
                    }
                }
                r.face_addr_max = r.face_addr_max.max(out.face.len());
            }
            Err(refusal) => {
                let name = match &refusal {
                    Refusal::LawDomain(clauses) => {
                        for c in clauses {
                            *r.clause_hist.entry((*c).to_string()).or_insert(0) += 1;
                        }
                        "domain"
                    }
                    Refusal::Io => "io",
                    Refusal::Row => "row",
                    Refusal::Decimal => "int-decimal",
                };
                *r.refusals.entry(name.to_string()).or_insert(0) += 1;
                if golden_pred {
                    r.golden_predicted_here_refused
                        .push(format!("{what} {refusal:?}"));
                }
            }
        }
        // ---- laws over the machine's own readings, on domain points only ----
        let clauses = law_clauses(&ctx, &mem, &d);
        if !clauses.is_empty() || ctx.entry_decimal() {
            continue;
        }
        r.law_points += 1;
        let mc = &row.mcode;
        let entry = u32::from(ctx.sp);
        let want = |off: u32| (entry + 256 - off) % 256;
        let cls = field(mc, "cls");
        let hops = field(mc, "hops");
        let reached = field(mc, "s") != 0xffff;
        let back = cls == 0 && hops == 0;
        // Return condition, both directions (the producer's G8): on *this* model's one-hop
        // prediction, "sub-stream row head (row & $7F) == 0" ⇔ "back after one hop". A
        // non-zero row head does not mean "never comes back" — the sub-chain just needs
        // more hops, which is the sub-chain members' business, not this channel's.
        let head_zero = (field(mc, "row") as u8) & 0x7f == 0;
        if back && !head_zero {
            r.return_bad += 1;
        }
        if head_zero && !back && reached {
            r.return_bad += 1;
        }
        // The structural laws hold only where the machine actually got back to its own
        // return site: chain/left/budget/crash scenes never reach the restore, so judging
        // them against the restore/stack/return-site/adv laws is a check that invents its
        // own counterexamples.
        if cls != 0 {
            continue;
        }
        r.ret_points += 1;
        if field(mc, "retSp") != want(2)
            || field(mc, "minSp") != want(4)
            || field(mc, "sp") != entry
        {
            r.stack_bad += 1;
        }
        if field(mc, "p29") != u32::from(mem.rd(0x29))
            || field(mc, "p2a") != u32::from(mem.rd(0x2a))
        {
            r.restore_bad += 1;
        }
        // Only a one-hop return can still carry the sub-stream pointer in $29:$2A at the
        // return site; after several hops the sub-chain's advance tail has pushed it on.
        if hops == 0 && (field(mc, "retP") != field(mc, "s") || field(mc, "xtgt") != 0xb139) {
            r.ret_site_bad += 1;
        }
        if hops > 0 {
            r.multihop_points += 1;
        }
        if field(mc, "adv") != u32::from(advance_want(&ctx, &mem, &grid.rom)) {
            r.adv_bad += 1;
        }
    }
    r
}

fn addr_of(v: &Value, key: &str, what: &str) -> u16 {
    let s = v[key]
        .as_str()
        .unwrap_or_else(|| panic!("{what}.{key}: {v}"));
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}.{key}={s}: {e}"))
}

fn usize_of(v: &Value, key: &str, what: &str) -> usize {
    v[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{what}.{key}: {v}")) as usize
}

fn byte_of(v: &Value, key: &str, what: &str) -> u8 {
    usize_of(v, key, what) as u8
}

/// A two-digit hex byte the way the producer writes address-shaped fields.
fn hex_byte_of(v: &Value, key: &str, what: &str) -> u8 {
    let s = v[key]
        .as_str()
        .unwrap_or_else(|| panic!("{what}.{key}: {v}"));
    u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}.{key}={s}: {e}"))
}

/// An optional hex byte: the producer writes `null` for "this member has none".
fn opt_hex_byte_of(v: &Value, key: &str, what: &str) -> Option<u8> {
    match &v[key] {
        Value::Null => None,
        Value::String(s) => {
            Some(u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}.{key}={s}: {e}")))
        }
        other => panic!("{what}.{key}: {other} (expected a hex byte or null)"),
    }
}

fn string_map(v: &Value, what: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let obj = v
        .as_object()
        .unwrap_or_else(|| panic!("{what}: not an object: {v}"));
    for (k, val) in obj {
        let text = match val {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        out.insert(k.clone(), text);
    }
    out
}

fn counter_map(v: &Value, what: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    let obj = v
        .as_object()
        .unwrap_or_else(|| panic!("{what}: not an object: {v}"));
    for (k, val) in obj {
        out.insert(
            k.clone(),
            val.as_u64().unwrap_or_else(|| panic!("{what}.{k}: {val}")) as usize,
        );
    }
    out
}

fn str_list(v: &Value, what: &str) -> Vec<String> {
    v.as_array()
        .unwrap_or_else(|| panic!("{what}: not an array: {v}"))
        .iter()
        .map(|x| {
            x.as_str()
                .map(str::to_string)
                .unwrap_or_else(|| x.to_string())
        })
        .collect()
}

fn read_head(v: &Value) -> Grid {
    assert_eq!(
        v["schema"].as_str().unwrap_or_default(),
        CONTRACT,
        "golden schema"
    );
    let mut members = Vec::new();
    for m in v["members"].as_array().expect("head.members") {
        let k = byte_of(m, "k", "member");
        let jsr = addr_of(m, "jsr", "member");
        let ret = addr_of(m, "ret", "member");
        assert_eq!(ret, jsr + 3, "member k{k}: ret is jsr+3");
        members.push(MemberHead {
            k,
            entry: addr_of(m, "entry", "member"),
            jsr,
            ret,
            idx_src: hex_byte_of(m, "idxSrc", "member"),
            off_src: m["offSrc"].as_str().map(str::to_string),
            sub_law: m["subLaw"].as_str().unwrap_or_default().to_string(),
            adv_kind: m["advKind"].as_str().unwrap_or_default().to_string(),
            adv_lit: opt_hex_byte_of(m, "advLit", "member"),
            nodes: usize_of(m, "nodes", "member"),
            branches: m["branches"]
                .as_array()
                .expect("member.branches")
                .iter()
                .map(|s| u16::from_str_radix(s.as_str().expect("branch addr"), 16).expect("branch"))
                .collect(),
        });
    }
    let mut vec_hits = BTreeMap::new();
    if let Some(obj) = v["vec_hits"].as_object() {
        for (k, val) in obj {
            let list = val
                .as_array()
                .unwrap_or_else(|| panic!("vec_hits.{k}: {val}"))
                .iter()
                .map(|x| x.as_u64().expect("vec index") as usize)
                .collect();
            vec_hits.insert(k.clone(), list);
        }
    }
    let mut off_tables = Vec::new();
    if let Some(obj) = v["off_tables"].as_object() {
        for (name, val) in obj {
            let addr = addr_of(val, "addr", "off_table");
            let bytes = val["bytes"]
                .as_array()
                .unwrap_or_else(|| panic!("off_tables.{name}.bytes: {val}"))
                .iter()
                .map(|b| b.as_u64().expect("offset byte") as u8)
                .collect();
            off_tables.push((name.clone(), addr, bytes));
        }
    }
    off_tables.sort_by(|a, b| a.0.cmp(&b.0));
    let mut laws = BTreeMap::new();
    if let Some(obj) = v["laws"].as_object() {
        for (k, val) in obj {
            if val.is_string() {
                laws.insert(k.clone(), val.as_str().unwrap_or_default().to_string());
            }
        }
    }
    let multihop = Multihop {
        returns: counter_map(&v["multihop"]["returns"], "multihop.returns"),
        delta: counter_map(&v["multihop"]["ret_minus_sub_pointer"], "multihop.delta"),
        offmember_reads: usize_of(&v["multihop"], "offmember_node_reads", "multihop"),
        offmember_nodes: str_list(
            &v["multihop"]["offmember_nodes"],
            "multihop.offmember_nodes",
        ),
        offfamily_reads: usize_of(&v["multihop"], "offfamily_node_reads", "multihop"),
        family_union: usize_of(&v["multihop"], "family_node_union", "multihop"),
        note: v["multihop"]["note"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    };
    let law_domain = LawDomain {
        points: usize_of(&v["law_domain"], "points", "law_domain"),
        machine_returned: usize_of(&v["law_domain"], "machine_returned", "law_domain"),
        clauses: counter_map(&v["law_domain"]["clauses"], "law_domain.clauses"),
        clause_names: string_map(&v["law_domain"]["clause_names"], "law_domain.clause_names"),
        obs_why: counter_map(&v["law_domain"]["obs_why"], "law_domain.obs_why"),
    };
    let cross_channel = CrossChannel {
        src: v["cross_channel"]["src"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        reads: usize_of(&v["cross_channel"], "k0_return_reads", "cross_channel"),
        outside: str_list(
            &v["cross_channel"]["outside_return_sites"],
            "cross_channel.outside_return_sites",
        ),
        direct_exit: v["cross_channel"]["direct_exit"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        return_sites: string_map(
            &v["cross_channel"]["return_sites"],
            "cross_channel.return_sites",
        ),
        note: v["cross_channel"]["note"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    };
    let enc_inp: Vec<(String, usize)> = v["enc"]["inp"]
        .as_array()
        .expect("head.enc.inp")
        .iter()
        .map(|c| {
            let a = c.as_array().expect("enc.inp column");
            (
                a[0].as_str().expect("enc.inp name").to_string(),
                a[1].as_u64().expect("enc.inp width") as usize,
            )
        })
        .collect();
    let enc_code: Vec<(String, usize, usize)> = v["enc"]["code"]
        .as_array()
        .expect("head.enc.code")
        .iter()
        .map(|c| {
            let a = c.as_array().expect("enc.code column");
            (
                a[0].as_str().expect("enc.code name").to_string(),
                a[1].as_u64().expect("enc.code offset") as usize,
                a[2].as_u64().expect("enc.code width") as usize,
            )
        })
        .collect();
    let mut cls_codes = BTreeMap::new();
    if let Some(obj) = v["enc"]["cls"].as_object() {
        for (k, val) in obj {
            cls_codes.insert(k.clone(), val.as_u64().expect("enc.cls code") as usize);
        }
    }
    let mut gates = Vec::new();
    for g in v["gates"].as_array().expect("head.gates") {
        gates.push(Gate {
            id: g["id"].as_str().unwrap_or_default().to_string(),
            ok: g["ok"].as_bool().unwrap_or(false),
            note: g["note"].as_str().unwrap_or_default().to_string(),
        });
    }
    Grid {
        schema: CONTRACT.to_string(),
        enc_inp,
        enc_code,
        enc_w: (
            usize_of(&v["enc"], "inp_w", "enc"),
            usize_of(&v["enc"], "code_w", "enc"),
        ),
        enc_slots: (
            usize_of(&v["enc"], "face_slots", "enc"),
            usize_of(&v["enc"], "merged_max", "enc"),
        ),
        cls_codes,
        rom_md5: v["rom_md5"].as_str().unwrap_or_default().to_string(),
        head_law: v["head_law"].as_str().unwrap_or_default().to_string(),
        rts_members: v["rts_members"]
            .as_array()
            .expect("head.rts_members")
            .iter()
            .map(|x| x.as_u64().expect("rts member") as u8)
            .collect(),
        vec_hits,
        vec_offtable: (
            usize_of(&v["vec_offtable"], "n", "vec_offtable"),
            usize_of(&v["vec_offtable"], "low_ram", "vec_offtable"),
            usize_of(&v["vec_offtable"], "in_family", "vec_offtable"),
        ),
        off_tables,
        members,
        plant_order: str_list(&v["plantOrder"], "head.plantOrder"),
        multihop,
        law_domain,
        cross_channel,
        laws,
        gates,
        points_head: usize_of(v, "points", "head"),
        obs_only_head: usize_of(v, "obs_only", "head"),
        rom: Prg::new(Vec::new()),
        rows: Vec::new(),
    }
}

fn read_raw(v: &Value) -> Prg {
    let hexs = v["hex"].as_str().expect("raw.hex");
    let bound = |key: &str| -> u32 {
        let text = v[key].as_str().unwrap_or_else(|| panic!("raw.{key}: {v}"));
        let text = match text.split_once('$') {
            Some((_, rest)) => rest,
            None => text,
        };
        u32::from_str_radix(text, 16).unwrap_or_else(|e| panic!("raw.{key}: {e}"))
    };
    // The published image is the whole PRG in bank order, so every mapping a layer can
    // name resolves inside it. A narrower segment would make the re-player blind where
    // the machine was not — which is not a reason to refuse a point.
    assert_eq!(bound("lo"), 0, "raw base");
    assert_eq!(bound("hi"), 0x4_0000, "raw end");
    assert_eq!(hexs.len() % 2, 0, "raw hex length");
    Prg::new(
        (0..hexs.len() / 2)
            .map(|i| u8::from_str_radix(&hexs[i * 2..i * 2 + 2], 16).expect("raw byte"))
            .collect(),
    )
}

/// Read the golden. Every panic here is a contract break, not a data value: the
/// reader refuses a golden that does not describe itself the way this module reads it.
#[must_use]
pub fn read_grid<P: AsRef<std::path::Path>>(path: P) -> Grid {
    let path = path.as_ref();
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head_line = lines.next().expect("head line");
    let mut grid =
        read_head(&serde_json::from_str(head_line).unwrap_or_else(|e| panic!("head json: {e}")));
    let raw_line = lines.next().expect("raw line");
    let raw: Value = serde_json::from_str(raw_line).unwrap_or_else(|e| panic!("raw json: {e}"));
    assert_eq!(
        raw["t"].as_str().unwrap_or_default(),
        "raw",
        "line 2 must be raw"
    );
    grid.rom = read_raw(&raw);
    for line in lines {
        let v: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("point json: {e}"));
        if v["t"].as_str().unwrap_or_default() != "p" {
            continue;
        }
        grid.rows.push(Row {
            layer: v["layer"].as_str().unwrap_or_default().to_string(),
            k: byte_of(&v, "k", "point"),
            inp: v["inp"].as_str().unwrap_or_default().to_string(),
            mcode: v["mcode"].as_str().unwrap_or_default().to_string(),
            rcode: v["rcode"].as_str().map(str::to_string),
            cls: v["cls"].as_str().unwrap_or_default().to_string(),
            hops: usize_of(&v, "hops", "point") as u32,
            steps: usize_of(&v, "steps", "point") as u32,
            wfn: usize_of(&v, "wfn", "point"),
            wf: v["wf"].as_str().unwrap_or_default().to_string(),
        });
    }
    assert_eq!(
        grid.rows.len(),
        grid.points_head,
        "golden rows versus head.points"
    );
    for row in &grid.rows {
        assert_eq!(row.mcode.len(), nest::CODE_W, "mcode width {}", row.layer);
        if let Some(rc) = &row.rcode {
            assert_eq!(rc.len(), nest::CODE_W, "rcode width {}", row.layer);
        }
    }
    grid
}

/// Where the committed golden lives, relative to the repository root.
#[must_use]
pub fn default_grid_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_nest_grid_v1.jsonl")
}

/// The live tape the cross-channel gate reads (owned by the eleventh channel).
#[must_use]
pub fn default_cross_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_rowhandler_live_v1.jsonl")
}

/// Recount the k0-return destinations straight from the eleventh channel's live tape.
///
/// Read-only: this channel borrows that tape's events to check a *set*, and never takes a
/// scene from it. `head.cross_channel` keeps no per-destination counts, so a re-player
/// that wants the numbers has to derive them itself — and then the head's read count is
/// the cross-check. Destinations that never happen (the tape's band ran k8's `$B043` zero
/// times) are absent from the map, which is an observation-band fact, not a law.
#[must_use]
pub fn cross_returns<P: AsRef<std::path::Path>>(path: P) -> BTreeMap<String, usize> {
    let path = path.as_ref();
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v["t"].as_str() != Some("site") || v["k"].as_u64() != Some(0) {
            continue;
        }
        let Some(dest) = v["obs"]["xtgt"].as_str() else {
            continue;
        };
        *out.entry(dest.to_string()).or_insert(0) += 1;
    }
    out
}

/// Sanity: the member this crate picked for a row is the one its `inp` says.
#[must_use]
pub fn row_member(row: &Row) -> Member {
    member_of_k(row.k)
}

/// Whether a point's sub-stream pointer is readable at all (the `Io` refusal, spelled
/// out so a test can name the boundary without re-deriving it).
#[must_use]
pub fn sub_is_readable(ctx: &Ctx, rom: &Prg) -> bool {
    let d = derive(ctx, rom);
    d.i_kind != Kind::Io
        && d.s_kind != Kind::Io
        && read_kind(ctx.stream_addr().wrapping_add(1)) != Kind::Io
}
