//! Reader and replay for the `dd2-rowhandler-grid/v1` golden — the eight
//! motion-layer write-side members of the attribute-vector table, each executed on
//! the plain 6502 interpreter over stratified input domains — plus
//! `dd2-rowhandler-live/v1`, the same members observed on the three real tapes.
//!
//! **No `R-*` name appears in this file, and none should be added.** A handler body
//! is machine plumbing at this level (see [`crate::rowhandler`]): what the byte it
//! writes *means*, who routes a slot onto it, and what the record row it came from
//! describes are evidenced elsewhere or not at all, so a pass here is a statement
//! about machine behaviour and nothing here reaches [`crate::Game::tick`].
//!
//! Division of evidence, which no test below may blur:
//! * **JS owns attribution** — that a given entry really came from table index `k`
//!   rather than from a neighbouring body, that a member's exit continued into the
//!   advance tail of the tenth channel, that the reference machine and the
//!   producer's model agree point by point (`G0`/`G1`/`G15`/`G20` of the golden and
//!   `workshop/tools/rowhandler.js`).
//! * **this crate owns the rule given a context** — "plant this window, enter this
//!   member with these scalars, and the member writes these cells, advances these
//!   bytes and leaves here with these flags". A clean replay here is **not**
//!   evidence that this crate can reproduce walking or sliding: that would need the
//!   dispatch timing and the parameter lifecycle, which are still open batches.
//!
//! The golden ships the whole cartridge viewport `$8000..$FFFF` in its `raw`
//! segment, listed by logical address under `head.consts.pg0`, so a reader can
//! reproduce the live channel's row-head read (the stream pointer sat in the
//! cartridge window on all three tapes) without owning a ROM image.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::rowhandler::{
    self, code, cv_addr, cv_eff, plant, plant_eff, run, store_law, Ctx, Mem, Member, Out, Rom,
    ALIAS_CELLS, CODE_W, CV_SLOTS, FLAG_BITS, FLAG_CELLS, FLAG_PAT, FLAG_STK, FLAG_STREAM, WIN_N,
};

/// Channel name, as the grid golden's `head.schema`.
pub const CONTRACT: &str = "dd2-rowhandler-grid/v1";
/// Companion live channel.
pub const LIVE_CONTRACT: &str = "dd2-rowhandler-live/v1";
/// Width of a packed context (`head.enc.inpW`).
pub const INP_W: usize = 74;

/// One field of a point's packed context (`head.enc.inpFields`). Widths are in
/// characters, two per byte. The order is the producer's, not alphabetical, and
/// `s2`/`stk*` sitting *after* the ten `cv` cells is a real quirk of the packing —
/// a reader that sorted the fields would decode every point wrong.
pub const INP_FIELDS: [(&str, usize); 34] = [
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
    ("s0", 2),
    ("s1", 2),
    ("cv0", 2),
    ("cv1", 2),
    ("cv2", 2),
    ("cv3", 2),
    ("cv4", 2),
    ("cv5", 2),
    ("cv6", 2),
    ("cv7", 2),
    ("cv8", 2),
    ("cv9", 2),
    ("s2", 2),
    ("stk0", 2),
    ("stk1", 2),
    ("pg0", 2),
    ("pg1", 2),
    ("pg2", 2),
    ("pg3", 2),
];

/// Field offsets of [`rowhandler::code`], in characters
/// (`head.enc.codeFields`).
pub const CODE_FIELDS: [(&str, usize, usize); 15] = [
    ("cls", 0, 2),
    ("steps", 2, 2),
    ("status", 4, 2),
    ("sp", 6, 2),
    ("adv", 8, 2),
    ("xtgt", 10, 4),
    ("p29", 14, 2),
    ("p2a", 16, 2),
    ("p2b", 18, 2),
    ("p2c", 20, 2),
    ("ea1", 22, 4),
    ("dv1", 26, 2),
    ("ea2", 28, 4),
    ("dv2", 32, 2),
    ("face", 34, 13),
];

/// One field of the code word as `(offset, width)` in characters.
pub fn code_field(name: &str) -> (usize, usize) {
    CODE_FIELDS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map_or_else(|| panic!("no code field {name}"), |(_, o, w)| (*o, *w))
}

/// One code field read out of a code word.
pub fn field(code: &str, name: &str) -> u32 {
    let (off, w) = code_field(name);
    u32::from_str_radix(&code[off..off + w], 16).unwrap_or_else(|e| panic!("field {name}: {e}"))
}

/// One store slot of a code word, `None` when the slot is the declared sentinel.
/// `dv` has **no** sentinel — a handler may legitimately write `$FF` — so presence
/// is decided by `ea` alone, which cannot reach `$FFFF` inside the planted window.
pub fn store_at(code: &str, i: usize) -> Option<rowhandler::Store> {
    let ea = field(code, &format!("ea{i}"));
    if ea == 0xffff {
        assert_eq!(
            field(code, &format!("dv{i}")),
            0xff,
            "an empty store slot must pad its value field too"
        );
        return None;
    }
    Some(rowhandler::Store {
        ea: u16::try_from(ea).expect("store address"),
        dv: field(code, &format!("dv{i}")) as u8,
    })
}

/// The machine's merged store list, straight out of a code word.
pub fn stores_of(code: &str) -> Vec<rowhandler::Store> {
    (1..=2).filter_map(|i| store_at(code, i)).collect()
}

/// The write face of a code word: addresses whose value actually changed. The
/// field leads with a `|` separator and then holds three `hex4` slots.
pub fn face_of(code: &str) -> Vec<u16> {
    let (off, _) = code_field("face");
    assert_eq!(
        &code[off..off + 1],
        "|",
        "the face field leads with a separator, not an address"
    );
    (0..3)
        .map(|i| {
            let part = &code[off + 1 + i * 4..off + 5 + i * 4];
            u16::from_str_radix(part, 16).unwrap_or_else(|e| panic!("face slot {i}: {e}"))
        })
        .filter(|a| *a != 0xffff)
        .collect()
}

/// The code-word key with the named fields projected out. `*-STACK` layers must
/// drop `sp`, because `sp` is both the swept input and an exit reading; projecting
/// it is what makes "the whole code word is independent of `sp`" a claim that can
/// fail instead of one that is true by construction.
pub fn code_key(code: &str, drop: &[&str]) -> String {
    CODE_FIELDS
        .iter()
        .filter(|(n, _, _)| !drop.contains(n))
        .map(|(_, o, w)| &code[*o..*o + w])
        .collect()
}

/// One declared layer (`head.layers[]`), cross-checked against its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerHead {
    pub id: String,
    pub m: Member,
    pub n: usize,
    pub sweep: String,
    pub fix_note: String,
    pub note: String,
}

/// One layer row.
#[derive(Clone, Debug)]
pub struct Layer {
    pub id: String,
    pub m: Member,
    pub n: usize,
    pub sweep: String,
    pub fix_note: String,
    pub note: String,
    /// The packed contexts, provenance tag stripped.
    pub inp: Vec<String>,
    /// The producer's model words.
    pub codes: Vec<String>,
    /// The reference machine's words — **the gates all read these**, because a gate
    /// reading the model would stay green while model and gate were wrong alike.
    pub mcodes: Vec<String>,
    /// The machine's executed node path, one hex character per executed
    /// instruction, `?` for a node outside the member's table.
    pub paths: Vec<String>,
    /// Per-point provenance tags, kept verbatim and never parsed. A tag records how
    /// a point was built; nothing may predict from it.
    pub tags: Vec<String>,
}

/// One gate row, grid- or live-scoped.
#[derive(Clone, Debug)]
pub struct Gate {
    pub scope: String,
    pub name: String,
    pub ok: bool,
    pub note: String,
}

/// One table member as `head.units[]` declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub m: Member,
    pub entry: u16,
    /// The member's single `jmp $B139` (`None` for `k0`, which returns).
    pub adv_site: Option<u16>,
    pub span: (u16, u16),
    pub instrs: usize,
    pub rts_only: bool,
    pub adv_static: Option<u8>,
}

/// The grid golden.
#[derive(Clone, Debug)]
pub struct Grid {
    pub rom_md5: String,
    pub tbl: u16,
    pub tbl_n: u8,
    /// The proven handler window; `$B139` onward belongs to the tenth channel.
    pub window: (u16, u16),
    pub units: Vec<Unit>,
    /// `head.nodes[]`: each member's node table, in address order.
    pub nodes: Vec<(Member, Vec<u16>)>,
    pub families: Families,
    pub consts: Consts,
    pub heads: Vec<LayerHead>,
    pub layers: Vec<Layer>,
    pub gates: Vec<Gate>,
    pub grid_gates_pass: usize,
    pub grid_gates_total: usize,
    pub raw: Rom,
}

/// `head.families` — the table's partition, derived from ROM by the producer.
#[derive(Clone, Debug, Default)]
pub struct Families {
    /// This batch's eight members.
    pub write: Vec<u8>,
    /// `k1..k4`: arithmetic/comparison on *other* entity arrays.
    pub arith: Vec<u8>,
    /// Every member whose body contains no `jsr`.
    pub nojsr: Vec<u8>,
    /// The nested-dispatch family (`jsr $AE66`).
    pub nest: Vec<u8>,
    /// The out-call family (`jsr $BDFB`/`$C006`).
    pub foreign: Vec<u8>,
    /// Per-member absolute-address references, verbatim.
    pub abs_refs: Vec<String>,
    /// Per-member zero-page indexed references, verbatim.
    pub zp_refs: Vec<String>,
    /// Per-member `jsr` targets, verbatim.
    pub jsr_targets: Vec<String>,
}

/// `head.consts`, as numbers this crate can assert against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consts {
    pub status0: u8,
    pub sp0: u8,
    pub seed0: u32,
    pub pg: [u8; 4],
    /// `head.consts.k0ReturnJudged`, e.g. `"14/16"`.
    pub k0_return_judged: String,
    /// The return addresses whose `+1` lands back inside the handler window.
    pub k0_return_inside: Vec<String>,
    pub step_budget: usize,
    pub face_slots: usize,
    pub max_stores: usize,
    pub merged_max: usize,
    /// Window instructions belonging to the other two families.
    pub out_of_scope: Vec<String>,
    pub not_judged: Vec<String>,
}

/// Counters from replaying the whole grid through [`crate::rowhandler`]: the
/// model's own divergence, plus laws re-derived from the planting contract and the
/// golden's *machine* words rather than from the model.
#[derive(Clone, Debug, Default)]
pub struct Law {
    pub points: usize,
    pub model_bad: usize,
    pub machine_bad: usize,
    /// `G4`: whole store list re-derived from the planted memory alone.
    pub law_points: usize,
    pub law_bad: usize,
    /// `G5`: `k12`/`k13` sign values, plus witnesses for all four legs.
    pub sign_points: usize,
    pub sign_bad: usize,
    pub sign_legs: [usize; 4],
    /// `G6`: `k14`'s borrow law, `$2B` read-back and exit carry.
    pub borrow_points: usize,
    pub borrow_bad: usize,
    pub readback_bad: usize,
    pub exit_carry_bad: usize,
    pub leg_borrow: usize,
    pub leg_no_borrow: usize,
    /// `G7`: the seven `*-ADV` layers each collapse to one outcome. `k0`'s
    /// `*-ADV` layer makes the *opposite* claim (entry `A` passes through), so its
    /// multiplicity is scored by [`Law::k0_adv_bad`] point by point instead — the
    /// two counters have exactly one owner each.
    pub adv_layers: usize,
    pub adv_layer_bad: usize,
    /// `G3`/`G7`: `k0` points whose `adv` is not the entry `A`.
    pub k0_adv_bad: usize,
    pub k0_adv_points: usize,
    /// `G14`: entry `X`/`Y` irrelevance.
    pub xy_layers: usize,
    pub xy_layer_bad: usize,
    /// `G8`: read-set closure (`*-JUNK` layers).
    pub junk_layers: usize,
    pub junk_layer_bad: usize,
    /// `G9`: `sp` irrelevance and passthrough, `k0`'s pop law.
    pub stack_layers: usize,
    pub stack_layer_bad: usize,
    pub sp_entry_bad: usize,
    pub k0_pop_bad: usize,
    pub k0_sp_bad: usize,
    pub k0_pop_points: usize,
    pub k0_wrap_witness: usize,
    /// `G10`: flag passthrough.
    pub other_flag_bad: usize,
    pub cv_flag_points: usize,
    pub cv_flag_bad: usize,
    /// `G11`: alias witnesses and merged same-address stores. The per-member splits
    /// are the ones the golden's own `G11` note lists, so a witness that disappears
    /// from one member names that member instead of a global total.
    pub zp_alias_writes: usize,
    pub hi_alias_writes: usize,
    /// Scalar cells rewritten through the `$43,x` wrap, per member.
    pub alias_scalar: [usize; 8],
    /// Stores at `$0400+` through a 16-bit index, per member.
    pub alias_hi: [usize; 8],
    pub store_merge: usize,
    /// `G12`/`G1`/`G13`.
    pub entry_bad: usize,
    pub path_bad: usize,
    pub path_points: usize,
    pub face_orphan: usize,
    pub face_out_of_window: usize,
    pub face_points: usize,
    pub member_points: [usize; 8],
}

/// One replay pass over the grid.
#[derive(Clone, Debug, Default)]
pub struct Replay {
    pub points: usize,
    pub bad: usize,
    pub samples: Vec<String>,
    pub law: Law,
}

/// Replay every point: run this crate's model on the planted context, compare its
/// code word against **both** golden words, then re-derive the laws from the
/// planting contract and the machine's word — independent of the model.
pub fn replay(grid: &Grid) -> Replay {
    let mut r = Replay::default();
    for layer in &grid.layers {
        let head = grid
            .heads
            .iter()
            .find(|h| h.id == layer.id)
            .unwrap_or_else(|| panic!("layer {} is not declared in head.layers", layer.id));
        assert_eq!(head.m, layer.m, "layer {}: member drift", layer.id);
        let entry = grid
            .units
            .iter()
            .find(|u| u.m == layer.m)
            .unwrap_or_else(|| panic!("member {} missing from head.units", layer.m.k()))
            .entry;
        let nodes = grid
            .nodes
            .iter()
            .find(|(m, _)| *m == layer.m)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let mut kinds: Vec<String> = Vec::new();
        for (i, inp) in layer.inp.iter().enumerate() {
            let what = format!("{} #{i}", layer.id);
            let mcode = &layer.mcodes[i];
            r.points += 1;
            let ctx = decode_inp(inp, &what);
            assert_eq!(
                ctx.m, layer.m,
                "{what}: packed member differs from the layer"
            );
            r.law.member_points[usize::from(ctx.m.cls())] += 1;
            if ctx.entry_decimal() {
                panic!(
                    "{what}: a D = 1 point reached the grid. Decimal mode is undecidable on an \
                     invalid BCD byte, so the producer must register such points, never score them"
                );
            }
            let mem = plant(&ctx);
            let out = run(&ctx, mem.clone(), &grid.raw);
            let mine = code(layer.m, &out);
            if mine != layer.codes[i] {
                r.bad += 1;
                r.law.model_bad += 1;
                if r.samples.len() < 12 {
                    r.samples
                        .push(format!("{what}: golden {} model {mine}", layer.codes[i]));
                }
            }
            if mine != *mcode {
                r.law.machine_bad += 1;
            }
            // Machine path: the first executed node is the table entry, and no
            // executed instruction falls outside the member's declared node table.
            if !layer.paths.is_empty() {
                r.law.path_points += 1;
                let path = &layer.paths[i];
                r.law.path_bad += usize::from(path.contains('?'));
                let first = path
                    .chars()
                    .next()
                    .unwrap_or_else(|| panic!("{what}: empty machine path"));
                let want = first
                    .to_digit(16)
                    .and_then(|d| nodes.get(d as usize).copied());
                r.law.entry_bad += usize::from(want != Some(entry));
            }
            // Layer-level collapse checks, computed on the machine words.
            let drop: &[&str] = if layer.id.ends_with("-STACK") {
                &["sp"]
            } else {
                &[]
            };
            let key = code_key(mcode, drop);
            if !kinds.contains(&key) {
                kinds.push(key);
            }
            check_point(&ctx, &mem, &out, mcode, &mut r.law);
        }
        // A "does not depend on the swept register" layer must collapse to exactly
        // one outcome; two outcomes are a witness *against* the layer's own note.
        let collapse_bad = kinds.len().saturating_sub(1);
        let suffixes: [(&str, &str); 5] = [
            ("-ADV", "adv"),
            ("-STACK", "stack"),
            ("-JUNK", "junk"),
            ("-X", "xy"),
            ("-Y", "xy"),
        ];
        for (suffix, kind) in suffixes {
            if !layer.id.ends_with(suffix) {
                continue;
            }
            match kind {
                "adv" => {
                    r.law.adv_layers += 1;
                    // `k0`'s `*-ADV` layer is the *opposite* claim (A passes
                    // through), so its multiplicity is not a failure; `check_point`
                    // pins the passthrough point by point instead.
                    if layer.m != Member::K0 {
                        r.law.adv_layer_bad += collapse_bad;
                    }
                }
                "stack" => {
                    r.law.stack_layers += 1;
                    if layer.m != Member::K0 {
                        r.law.stack_layer_bad += collapse_bad;
                    }
                }
                "junk" => {
                    r.law.junk_layers += 1;
                    r.law.junk_layer_bad += collapse_bad;
                }
                _ => {
                    r.law.xy_layers += 1;
                    r.law.xy_layer_bad += collapse_bad;
                }
            }
        }
    }
    r
}

/// Re-derive one point's laws from the planted memory, the machine's word, and —
/// for the merge witness — the model's raw store list.
fn check_point(ctx: &Ctx, mem: &Mem, out: &Out, mcode: &str, law: &mut Law) {
    let m = ctx.m;
    let got = stores_of(mcode);
    law.points += 1;
    law.law_points += 1;
    if store_law(m, mem) != got {
        law.law_bad += 1;
    }
    let status = field(mcode, "status") as u8;
    law.other_flag_bad += usize::from((status & 0x3c) != (ctx.st & 0x3c));
    if matches!(
        m,
        Member::K5 | Member::K6 | Member::K12 | Member::K13 | Member::K15
    ) {
        law.cv_flag_points += 1;
        law.cv_flag_bad +=
            usize::from((status & 1) != (ctx.st & 1) || (status & 0x40) != (ctx.st & 0x40));
    }
    // Nothing but `k0`'s `rts` touches the stack, so for the other seven `sp` has to
    // come back out unchanged; `k0`'s own `sp + 2` law is scored by `k0_sp_bad`.
    if m != Member::K0 {
        law.sp_entry_bad += usize::from(field(mcode, "sp") != u32::from(ctx.sp));
    }
    match m {
        Member::K0 => {
            let lo = mem.rd(rowhandler::stack_slot(ctx.sp, 1) as u16);
            let hi = mem.rd(rowhandler::stack_slot(ctx.sp, 2) as u16);
            let popped = u16::from(lo) | (u16::from(hi) << 8);
            law.k0_pop_points += 1;
            law.k0_pop_bad +=
                usize::from(field(mcode, "xtgt") != u32::from(popped.wrapping_add(1)));
            law.k0_sp_bad += usize::from(field(mcode, "sp") != u32::from(ctx.sp.wrapping_add(2)));
            law.k0_wrap_witness += usize::from(popped == 0xffff);
            // `k0` is the pass-through witness: adv *is* the entry A.
            law.k0_adv_points += 1;
            law.k0_adv_bad += usize::from(field(mcode, "adv") != u32::from(ctx.a));
        }
        Member::K12 | Member::K13 => {
            law.sign_points += 1;
            let want = rowhandler::sign_value(mem.rd(0x0f), m == Member::K13);
            law.sign_legs[usize::from(m == Member::K13) * 2 + usize::from(want == 0xc0)] += 1;
            law.sign_bad += usize::from(got.len() != 1 || got[0].dv != want);
        }
        Member::K14 => {
            law.borrow_points += 1;
            let nb = rowhandler::no_borrow16(mem);
            let want = if nb { 0xc0 } else { 0x40 };
            law.leg_no_borrow += usize::from(nb);
            law.leg_borrow += usize::from(!nb);
            law.borrow_bad += usize::from(got.len() != 2 || got[0].dv != want || got[1].dv != want);
            law.readback_bad += usize::from(field(mcode, "p2b") != u32::from(want));
            law.exit_carry_bad += usize::from((status & 1 != 0) != nb);
        }
        _ => {}
    }
    // `G11`: same-address merging is visible only in the model's raw list.
    law.store_merge += usize::from(out.merged.len() != out.stores.len());
    let cls = usize::from(m.cls());
    for st in &got {
        let scalar = ALIAS_CELLS.contains(&st.ea);
        let hi = st.ea >= 0x0400;
        law.zp_alias_writes += usize::from(scalar);
        law.hi_alias_writes += usize::from(hi);
        law.alias_scalar[cls] += usize::from(scalar);
        law.alias_hi[cls] += usize::from(hi);
    }
    // `G13`: every changed address needs a store that explains it.
    law.face_points += 1;
    for a in face_of(mcode) {
        law.face_out_of_window += usize::from(usize::from(a) >= WIN_N);
        law.face_orphan += usize::from(!got.iter().any(|s| s.ea == a));
    }
}

/// Rebuild one point's context from its packed `inp` token.
pub fn decode_inp(inp: &str, what: &str) -> Ctx {
    let mut at = 0usize;
    let mut take = |name: &str, w: usize| -> u32 {
        let (_, width) = INP_FIELDS
            .iter()
            .find(|(f, _)| *f == name)
            .unwrap_or_else(|| panic!("{what}: no inp field {name}"));
        assert_eq!(*width, w, "{what}: field {name} width moved");
        let tok = &inp[at..at + w];
        at += w;
        u32::from_str_radix(tok, 16).unwrap_or_else(|e| panic!("{what}: {name} {tok}: {e}"))
    };
    let k = take("k", 2) as u8;
    let m = member_of_k(k);
    let mut ctx = Ctx {
        m,
        a: take("a", 2) as u8,
        st: take("st", 2) as u8,
        x: take("x", 2) as u8,
        y: take("y", 2) as u8,
        sp: take("sp", 2) as u8,
        x11: take("x11", 2) as u8,
        x12: take("x12", 2) as u8,
        f0f: take("f0f", 2) as u8,
        p29: take("p29", 2) as u8,
        p2a: take("p2a", 2) as u8,
        p2b: take("p2b", 2) as u8,
        p2c: take("p2c", 2) as u8,
        seed: take("seed", 8),
        flag: take("flag", 2) as u8,
        stream: [take("s0", 2) as u8, take("s1", 2) as u8, 0],
        cv: [0; 10],
        stk: None,
        pg: [0; 4],
    };
    // The producer cannot reorder fields it never declared, but it *can* leave a
    // value in a slot it did not plant; the sentinel discipline below is what keeps
    // an unplanted cell from silently becoming a planted one.
    for i in 0..CV_SLOTS.len() {
        let v = take(&format!("cv{i}"), 2) as u8;
        assert!(
            ctx.flag & FLAG_CELLS != 0 || v == 0,
            "{what}: cv{i} is {v:02x} but the cells bit is clear"
        );
        ctx.cv[i] = v;
    }
    ctx.stream[2] = take("s2", 2) as u8;
    let stk0 = take("stk0", 2) as u8;
    let stk1 = take("stk1", 2) as u8;
    ctx.pg = [
        take("pg0", 2) as u8,
        take("pg1", 2) as u8,
        take("pg2", 2) as u8,
        take("pg3", 2) as u8,
    ];
    assert_eq!(at, inp.len(), "{what}: inp length vs field table");
    assert_eq!(
        ctx.pg,
        rowhandler::PG_IDENTITY,
        "{what}: window mapping {:?} is not {:?}; the committed `raw` viewport is only valid \
         under that mapping, so this point cannot be replayed by reading it",
        ctx.pg,
        rowhandler::PG_IDENTITY
    );
    ctx.stk = (ctx.flag & FLAG_STK != 0).then_some([stk0, stk1]);
    ctx
}

/// The table index in a point's `inp` is the ROM table index, not the golden's
/// class number; this is the one place that translation happens.
pub fn member_of_k(k: u8) -> Member {
    Member::from_k(k)
}

/// One judged handler entry from the live channel.
#[derive(Clone, Debug)]
pub struct LiveRow {
    pub tape: String,
    pub frame: usize,
    pub seq: usize,
    /// The entry-station sequence number this exit row is paired with.
    pub es: usize,
    pub m: Member,
    pub entry: u16,
    /// The exit station, or `rts@k0` for the terminator.
    pub xsite: String,
    /// Interrupts inside the station; judged rows always carry `0`.
    pub int: usize,
    pub inp: String,
    pub code: String,
    pub mcode: String,
    pub obs: Obs,
}

/// The collector's own readings at one station — a second machine, in another
/// process, that never saw this crate's model.
#[derive(Clone, Debug)]
pub struct Obs {
    pub adv: u8,
    pub xtgt: u16,
    pub st: u8,
    pub sp: u8,
    pub cells: [u8; 4],
    /// The row-head byte read from `($29),0` at entry.
    pub head: u8,
    /// Where that read happened; `$8000+` means the model must predict it.
    pub saddr: u16,
    pub pg: String,
    /// Number of RAM addresses the machine saw change during the station.
    pub face: usize,
    /// Number of merged stores the station's own model declared.
    pub stores: usize,
}

/// Per-tape counts (`head.bands[]`).
#[derive(Clone, Debug)]
pub struct Band {
    pub name: String,
    pub frames: usize,
    pub entries: usize,
    pub exits: usize,
    pub judged: usize,
    pub skip_int: usize,
    pub skip_dec: usize,
    pub skip_mid: usize,
    pub skip_conflict: usize,
    pub machine_model_bad: usize,
    /// Which members' row heads were seen, and how often.
    pub head_seen: Vec<(u8, usize)>,
    pub adv_seen: Vec<(u8, usize)>,
}

/// `head.sum`, the aggregate counters of the live channel.
#[derive(Clone, Debug, Default)]
pub struct Sum {
    pub site: usize,
    pub judged: usize,
    pub skip_int: usize,
    pub skip_dec: usize,
    pub skip_mid: usize,
    pub skip_conflict: usize,
    pub cv_addr_bad: usize,
    pub cv_eff_ne16: usize,
    pub stack_page: usize,
    pub machine_model_bad: usize,
    pub k0_in_window: usize,
    pub face_sites: usize,
    pub same_escape: usize,
    pub head_judged: usize,
    pub head_bad: usize,
    pub head_skip_ram: usize,
    pub cross_station: usize,
    pub cross_station_bad: usize,
    pub cross_station_miss: usize,
    pub per_k: Vec<(u8, usize, usize)>,
}

/// The live golden.
#[derive(Clone, Debug)]
pub struct Live {
    pub rom_md5: String,
    pub src_tapes: Vec<String>,
    /// The tenth channel this channel cross-checks against.
    pub at_tape: String,
    pub at_schema: String,
    pub units: Vec<LiveUnit>,
    pub skip_calibers: Vec<String>,
    pub not_judged: Vec<String>,
    pub not_judged_live: Vec<String>,
    pub bands: Vec<Band>,
    pub sum: Sum,
    pub rows: Vec<LiveRow>,
    pub gates: Vec<Gate>,
}

/// One member as the live head declares it.
#[derive(Clone, Debug)]
pub struct LiveUnit {
    pub m: Member,
    pub entry: u16,
    /// The `jmp $B139` station, or `None` for `k0`'s `rts`.
    pub exit: Option<u16>,
    pub adv_static: Option<u8>,
}

/// Counters from replaying the live channel.
#[derive(Clone, Debug, Default)]
pub struct LiveReplay {
    pub rows: usize,
    pub golden_model_bad: usize,
    pub machine_bad: usize,
    pub adv_bad: usize,
    pub xtgt_bad: usize,
    pub status_bad: usize,
    pub sp_bad: usize,
    pub cells_bad: usize,
    pub head_predicted: usize,
    pub head_bad: usize,
    pub face_count_bad: usize,
    pub store_count_bad: usize,
    pub merge_live: usize,
    pub adv_static_bad: usize,
    /// Cells whose effective address differs from the 16-bit one (`0` on the three
    /// shipped tapes, where the two planting calibres therefore coincide).
    pub cv_eff_ne_addr: usize,
    /// Judged rows per ROM table index.
    pub per_k: BTreeMap<u8, usize>,
    pub samples: Vec<String>,
}

/// Replay every live row: this crate's model must reproduce the producer's model
/// word, the machine word, *and* the collector's independent readings.
pub fn live_replay(live: &Live, rom: &Rom) -> LiveReplay {
    let mut r = LiveReplay::default();
    for row in &live.rows {
        r.rows += 1;
        let what = format!("{} #{}", row.tape, row.seq);
        let ctx = decode_inp(&row.inp, &what);
        assert_eq!(ctx.m, row.m, "{what}: member mismatch");
        assert_eq!(
            row.int, 0,
            "{what}: an interrupted station must not be judged"
        );
        assert_eq!(
            row.obs.pg,
            pg_string(&ctx.pg),
            "{what}: obs.pg disagrees with the point's own window mapping"
        );
        *r.per_k.entry(row.m.k()).or_insert(0) += 1;
        // Live calibre: cells plant at their *effective* address. Counting where
        // that differs from the 16-bit address keeps the two calibres from being
        // quietly interchanged if a future band ever exercises the `$43,x` wrap.
        r.cv_eff_ne_addr += (0..CV_SLOTS.len())
            .filter(|i| cv_eff(&ctx, *i) != cv_addr(&ctx, *i))
            .count();
        let mem = plant_eff(&ctx);
        let out = run(&ctx, mem, rom);
        let mine = code(row.m, &out);
        if mine != row.code {
            r.golden_model_bad += 1;
            if r.samples.len() < 12 {
                r.samples
                    .push(format!("{what}: golden {} model {mine}", row.code));
            }
        }
        if mine != row.mcode {
            r.machine_bad += 1;
        }
        r.adv_bad += usize::from(out.adv != row.obs.adv);
        r.xtgt_bad += usize::from(out.xtgt != row.obs.xtgt);
        r.status_bad += usize::from(out.status != row.obs.st);
        r.sp_bad += usize::from(out.sp != row.obs.sp);
        r.cells_bad += usize::from(out.cells != row.obs.cells);
        // The row head: on all three tapes `($29)` sat in the cartridge window, so
        // the model has to *produce* it from the viewport rather than receive it.
        if row.obs.saddr >= 0x8000 {
            r.head_predicted += 1;
            r.head_bad += usize::from(rom.read(row.obs.saddr, &ctx.pg) != row.obs.head);
        }
        r.face_count_bad += usize::from(out.face.len() != row.obs.face);
        r.store_count_bad += usize::from(out.merged.len() != row.obs.stores);
        r.merge_live += usize::from(out.merged.len() != out.stores.len());
        // adv is a static literal for every member but `k0`; the collector read it
        // off a different machine, so this is a third reading of the same fact.
        if let Some(want) = row.m.adv_static() {
            r.adv_static_bad += usize::from(out.adv != want || row.obs.adv != want);
        }
    }
    r
}

fn pg_string(pg: &[u8; 4]) -> String {
    pg.iter()
        .map(|b| b.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Read the grid golden.
pub fn read_grid<P: AsRef<Path>>(path: P) -> Grid {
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
            "raw" => raw = Some(read_raw(&v)),
            "layer" => layers.push(read_layer(&v)),
            "gate" => gates.push(read_gate(&v)),
            other => panic!("{}:{}: unknown record {other}", path.display(), no),
        }
    }
    let mut grid = grid.expect("grid head");
    grid.raw = raw.expect("raw ROM viewport segment");
    for layer in &layers {
        let h = grid
            .heads
            .iter()
            .find(|h| h.id == layer.id)
            .unwrap_or_else(|| panic!("layer {}: not declared in head.layers", layer.id));
        assert_eq!(h.m, layer.m, "layer {}: member differs from head", layer.id);
        assert_eq!(h.n, layer.n, "layer {}: n differs from head", layer.id);
        assert_eq!(
            h.sweep, layer.sweep,
            "layer {}: sweep differs from head",
            layer.id
        );
        assert_eq!(
            h.fix_note, layer.fix_note,
            "layer {}: fixNote differs from head",
            layer.id
        );
        assert_eq!(
            h.note, layer.note,
            "layer {}: note differs from head",
            layer.id
        );
        assert_eq!(layer.n, layer.inp.len(), "layer {}: inp count", layer.id);
        assert_eq!(
            layer.n,
            layer.codes.len(),
            "layer {}: codes count",
            layer.id
        );
        assert_eq!(
            layer.n,
            layer.mcodes.len(),
            "layer {}: mcodes count",
            layer.id
        );
        assert!(
            layer.paths.is_empty() || layer.paths.len() == layer.n,
            "layer {}: paths count",
            layer.id
        );
        assert_eq!(layer.tags.len(), layer.n, "layer {}: tags count", layer.id);
        for token in &layer.inp {
            assert_eq!(
                INP_W,
                token.len(),
                "layer {}: an inp token is not {INP_W} characters once its tag is stripped \
                 (a tag is a colon plus a suffix, never a wider field)",
                layer.id
            );
        }
        for c in layer.codes.iter().chain(layer.mcodes.iter()) {
            assert_eq!(c.len(), CODE_W, "layer {}: code width", layer.id);
        }
        // `paths` = one character per *executed* instruction, `steps` = the same
        // count in the machine's code word: two independent renderings of one fact.
        for (i, p) in layer.paths.iter().enumerate() {
            assert_eq!(
                p.chars().count(),
                usize::try_from(field(&layer.mcodes[i], "steps")).expect("steps fits usize"),
                "layer #{i}: machine path length differs from the machine step count",
            );
        }
    }
    assert_eq!(
        layers.len(),
        grid.heads.len(),
        "declared layers without rows"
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
    let enc = &v["enc"];
    let inp_fields = field_pairs(&enc["inpFields"], "enc.inpFields");
    assert_eq!(
        inp_fields,
        INP_FIELDS
            .iter()
            .map(|(n, w)| (n.to_string(), *w))
            .collect::<Vec<_>>(),
        "the golden's inp field table differs from this crate's"
    );
    assert_eq!(num(&enc["inpW"], "enc.inpW"), INP_W, "enc.inpW");
    let code_fields: Vec<(String, usize, usize)> = enc["codeFields"]
        .as_array()
        .expect("enc.codeFields")
        .iter()
        .map(|f| {
            let a = f
                .as_array()
                .unwrap_or_else(|| panic!("enc.codeFields: entries are [name, offset, width]"));
            (
                a[0].as_str().expect("field name").to_string(),
                num(&a[1], "code offset"),
                num(&a[2], "code width"),
            )
        })
        .collect();
    assert_eq!(
        code_fields,
        CODE_FIELDS
            .iter()
            .map(|(n, o, w)| (n.to_string(), *o, *w))
            .collect::<Vec<_>>(),
        "the golden's code field table differs from this crate's"
    );
    assert_eq!(num(&enc["codeW"], "enc.codeW"), CODE_W, "enc.codeW");
    // The golden writes each bit as `"name(value)"`; split it so the *values* are
    // checked too instead of being compared as decoration.
    let flag_bits = str_list(&enc["flagBits"], "enc.flagBits");
    assert_eq!(
        flag_bits
            .iter()
            .map(|b| b
                .split_once('(')
                .map_or_else(|| b.clone(), |(n, _)| n.to_string()))
            .collect::<Vec<_>>(),
        FLAG_BITS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "the golden's flag bit names differ from this crate's"
    );
    assert_eq!(
        flag_bits
            .iter()
            .map(|b| b
                .split_once('(')
                .and_then(|(_, v)| v.strip_suffix(')'))
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or_else(|| panic!("enc.flagBits: bad bit spelling {b}")))
            .collect::<Vec<_>>(),
        vec![FLAG_PAT, FLAG_CELLS, FLAG_STREAM, FLAG_STK],
        "the golden's flag bit values differ from this crate's"
    );
    let mut units = Vec::new();
    for u in v["units"].as_array().expect("head.units") {
        let m = member_of_k(byte_of(&u["k"], "unit.k"));
        let rts_only = bool_of(&u["rtsOnly"], "unit.rtsOnly");
        let adv_site = u["advSite"]
            .as_str()
            .map(|s| addr(&Value::String(s.to_string()), "unit.advSite"));
        let adv_static = u["advStatic"]
            .as_str()
            .map(|s| byte_of(&Value::String(s.to_string()), "unit.advStatic"));
        assert_eq!(
            rts_only,
            adv_site.is_none() && adv_static.is_none(),
            "only the terminator may lack both an adv station and an adv literal"
        );
        units.push(Unit {
            m,
            entry: addr(&u["entry"], "unit.entry"),
            adv_site,
            span: (
                addr(&u["span"][0], "unit.span.0"),
                addr(&u["span"][1], "unit.span.1"),
            ),
            instrs: num(&u["instrs"], "unit.instrs"),
            rts_only,
            adv_static,
        });
    }
    let mut nodes = Vec::new();
    for n in v["nodes"].as_array().expect("head.nodes") {
        nodes.push((
            member_of_k(byte_of(&n["k"], "node.k")),
            n["addrs"]
                .as_array()
                .expect("node.addrs")
                .iter()
                .map(|a| addr(a, "node addr"))
                .collect(),
        ));
    }
    let f = &v["families"];
    let families = Families {
        write: u8_list(&f["write"], "families.write"),
        arith: u8_list(&f["arith"], "families.arith"),
        nojsr: u8_list(&f["nojsr"], "families.nojsr"),
        nest: u8_list(&f["nest"], "families.nest"),
        foreign: u8_list(&f["foreign"], "families.foreign"),
        abs_refs: str_list(&f["absRefs"], "families.absRefs"),
        zp_refs: str_list(&f["zpIdxRefs"], "families.zpIdxRefs"),
        jsr_targets: str_list(&f["jsrTargets"], "families.jsrTargets"),
    };
    let c = &v["consts"];
    let consts = Consts {
        status0: byte_of(&c["status0"], "consts.status0"),
        sp0: byte_of(&c["sp0"], "consts.sp0"),
        seed0: u32::from_str_radix(c["seed0"].as_str().expect("consts.seed0"), 16)
            .expect("consts.seed0"),
        pg: pg_list(&c["pg0"], "consts.pg0"),
        k0_return_judged: c["k0ReturnJudged"]
            .as_str()
            .expect("consts.k0ReturnJudged")
            .to_string(),
        k0_return_inside: str_list(&c["k0ReturnInside"], "consts.k0ReturnInside"),
        step_budget: num(&c["stepBudget"], "consts.stepBudget"),
        face_slots: num(&c["faceSlots"], "consts.faceSlots"),
        max_stores: num(&c["maxStores"], "consts.maxStores"),
        merged_max: num(&c["mergedMax"], "consts.mergedMax"),
        out_of_scope: str_list(&c["outOfScope"], "consts.outOfScope"),
        not_judged: str_list(&c["notJudged"], "consts.notJudged"),
    };
    let heads = v["layers"]
        .as_array()
        .expect("head.layers")
        .iter()
        .map(|l| LayerHead {
            id: l["id"].as_str().expect("layer id").to_string(),
            m: member_of_k(byte_of(&l["k"], "layer k")),
            n: num(&l["n"], "layer n"),
            sweep: l["sweep"].as_str().unwrap_or("").to_string(),
            fix_note: l["fixNote"].as_str().unwrap_or("").to_string(),
            note: l["note"].as_str().unwrap_or("").to_string(),
        })
        .collect();
    Grid {
        rom_md5: v["romMd5"].as_str().expect("romMd5").to_string(),
        tbl: addr(&v["tbl"]["addr"], "tbl.addr"),
        tbl_n: byte_of(&v["tbl"]["n"], "tbl.n"),
        window: (
            addr(&v["window"][0], "window.0"),
            addr(&v["window"][1], "window.1"),
        ),
        units,
        nodes,
        families,
        consts,
        heads,
        layers: Vec::new(),
        gates: Vec::new(),
        grid_gates_pass: num(&v["gates"]["pass"], "gates.pass"),
        grid_gates_total: v["gates"]["names"].as_array().expect("gates.names").len(),
        raw: Rom::new(Vec::new()),
    }
}

fn read_raw(v: &Value) -> Rom {
    let hexs = v["hex"].as_str().expect("raw.hex");
    // `$10000` is a legal bound here and does not fit a u16, so this reads the
    // segment bounds as 32-bit while `addr` stays 16-bit for real addresses.
    let bound = |key: &str| -> u32 {
        let text = v[key].as_str().unwrap_or_else(|| panic!("raw.{key}: {v}"));
        let text = match text.split_once('$') {
            Some((_, rest)) => rest,
            None => text,
        };
        u32::from_str_radix(text, 16).unwrap_or_else(|e| panic!("raw.{key}: {e}"))
    };
    assert_eq!(bound("lo"), 0x8000, "raw base");
    assert_eq!(
        bound("hi"),
        0x8000 + 0x8000,
        "raw end: the committed viewport has to cover the whole cartridge window"
    );
    assert_eq!(hexs.len() % 2, 0, "raw hex length");
    Rom::new(
        (0..hexs.len() / 2)
            .map(|i| u8::from_str_radix(&hexs[i * 2..i * 2 + 2], 16).expect("raw byte"))
            .collect(),
    )
}

fn read_layer(v: &Value) -> Layer {
    let id = v["id"].as_str().expect("layer id").to_string();
    let raw = |key: &str| -> Vec<String> {
        v[key]
            .as_array()
            .unwrap_or_else(|| panic!("layer {id}: {key} must be an array"))
            .iter()
            .map(|x| {
                x.as_str()
                    .unwrap_or_else(|| panic!("layer {id}: {key} items are strings"))
                    .to_string()
            })
            .collect()
    };
    let inp_raw = raw("inp");
    let mut inp = Vec::with_capacity(inp_raw.len());
    let mut tags = Vec::with_capacity(inp_raw.len());
    for token in inp_raw {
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
    // The three metadata strings are duplicated in `head.layers` and compared
    // there; reading them here (rather than leaving them empty) is what lets a
    // reader quote a layer's own sweep/note without opening the head.
    let text = |key: &str| -> String {
        v[key]
            .as_str()
            .unwrap_or_else(|| panic!("layer {id}: {key} must be a string"))
            .to_string()
    };
    Layer {
        sweep: text("sweep"),
        fix_note: text("fixNote"),
        note: text("note"),
        // Borrowed by the readers' panics above, so the struct gets a copy.
        id: id.clone(),
        m: member_of_k(byte_of(&v["k"], "layer k")),
        n: num(&v["n"], "layer n"),
        inp,
        codes: raw("codes"),
        mcodes: raw("mcodes"),
        paths: raw("paths"),
        tags,
    }
}

fn read_gate(v: &Value) -> Gate {
    Gate {
        scope: v["scope"].as_str().unwrap_or("grid").to_string(),
        name: v["name"].as_str().expect("gate name").to_string(),
        ok: bool_of(&v["ok"], "gate ok"),
        note: v["note"].as_str().unwrap_or("").to_string(),
    }
}

/// Read the live golden.
pub fn read_live<P: AsRef<Path>>(path: P) -> Live {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut head: Option<Live> = None;
    let mut rows: Vec<LiveRow> = Vec::new();
    let mut gates: Vec<Gate> = Vec::new();
    for (no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}:{}: bad json: {e}", path.display(), no));
        match v["t"].as_str().expect("record type") {
            "head" => head = Some(read_live_head(&v)),
            "site" => rows.push(read_site(&v)),
            "gate" => gates.push(read_gate(&v)),
            other => panic!("{}:{}: unknown record {other}", path.display(), no),
        }
    }
    let mut head = head.expect("live head");
    assert_eq!(
        rows.len(),
        head.sum.judged,
        "the live head's judged count and the rows it ships differ"
    );
    for row in &rows {
        assert_eq!(
            row.entry,
            head.units
                .iter()
                .find(|u| u.m == row.m)
                .map(|u| u.entry)
                .expect("member declared in head.units"),
            "{} #{}: the row's entry is not what the ROM table declares",
            row.tape,
            row.seq
        );
    }
    head.rows = rows;
    head.gates = gates;
    head
}

fn read_live_head(v: &Value) -> Live {
    assert_eq!(
        v["schema"].as_str().expect("schema"),
        LIVE_CONTRACT,
        "live schema"
    );
    let units = v["units"]
        .as_array()
        .expect("head.units")
        .iter()
        .map(|u| {
            let exit = u["exit"].as_str().expect("unit.exit");
            LiveUnit {
                m: member_of_k(byte_of(&u["k"], "unit.k")),
                entry: addr(&u["entry"], "unit.entry"),
                exit: (exit != "rts").then(|| addr(&Value::String(exit.to_string()), "unit.exit")),
                adv_static: u["advStatic"]
                    .as_str()
                    .map(|s| byte_of(&Value::String(s.to_string()), "unit.advStatic")),
            }
        })
        .collect();
    let bands = v["bands"]
        .as_array()
        .expect("head.bands")
        .iter()
        .map(|b| Band {
            name: b["name"].as_str().expect("band name").to_string(),
            frames: num(&b["frames"], "band.frames"),
            entries: num(&b["E"], "band.E"),
            exits: num(&b["X"], "band.X"),
            judged: num(&b["judged"], "band.judged"),
            skip_int: num(&b["skipInt"], "band.skipInt"),
            skip_dec: num(&b["skipDec"], "band.skipDec"),
            skip_mid: num(&b["skipMid"], "band.skipMid"),
            skip_conflict: num(&b["skipConflict"], "band.skipConflict"),
            machine_model_bad: num(&b["mmBad"], "band.mmBad"),
            head_seen: counter_map(&b["headSeen"], "band.headSeen"),
            adv_seen: counter_map(&b["advSeen"], "band.advSeen"),
        })
        .collect();
    let s = &v["sum"];
    let sum = Sum {
        site: num(&s["site"], "sum.site"),
        judged: num(&s["judged"], "sum.judged"),
        skip_int: num(&s["skipInt"], "sum.skipInt"),
        skip_dec: num(&s["skipDec"], "sum.skipDec"),
        skip_mid: num(&s["skipMid"], "sum.skipMid"),
        skip_conflict: num(&s["skipConflict"], "sum.skipConflict"),
        cv_addr_bad: num(&s["cvAddrBad"], "sum.cvAddrBad"),
        cv_eff_ne16: num(&s["cvEffNe16"], "sum.cvEffNe16"),
        stack_page: num(&s["stackPage"], "sum.stackPage"),
        machine_model_bad: num(&s["mmBad"], "sum.mmBad"),
        k0_in_window: num(&s["k0InWindow"], "sum.k0InWindow"),
        face_sites: num(&s["faceSites"], "sum.faceSites"),
        same_escape: num(&s["sameEscape"], "sum.sameEscape"),
        head_judged: num(&s["headJudged"], "sum.headJudged"),
        head_bad: num(&s["headBad"], "sum.headBad"),
        head_skip_ram: num(&s["headSkipRam"], "sum.headSkipRam"),
        cross_station: num(&s["xStation"], "sum.xStation"),
        cross_station_bad: num(&s["xStationBad"], "sum.xStationBad"),
        cross_station_miss: num(&s["xStationMiss"], "sum.xStationMiss"),
        per_k: s["perK"]
            .as_object()
            .expect("sum.perK")
            .iter()
            .map(|(k, o)| {
                (
                    k.parse::<u8>()
                        .unwrap_or_else(|e| panic!("sum.perK key {k}: {e}")),
                    num(&o["E"], "sum.perK.E"),
                    num(&o["judged"], "sum.perK.judged"),
                )
            })
            .collect(),
    };
    Live {
        rom_md5: v["romMd5"].as_str().expect("romMd5").to_string(),
        src_tapes: str_list(&v["srcTapes"], "head.srcTapes"),
        at_tape: v["atTape"].as_str().expect("head.atTape").to_string(),
        at_schema: v["atSchema"].as_str().expect("head.atSchema").to_string(),
        units,
        skip_calibers: str_list(&v["skipCalibers"], "head.skipCalibers"),
        not_judged: str_list(&v["notJudged"], "head.notJudged"),
        not_judged_live: str_list(&v["notJudgedLive"], "head.notJudgedLive"),
        bands,
        sum,
        rows: Vec::new(),
        gates: Vec::new(),
    }
}

fn read_site(v: &Value) -> LiveRow {
    let o = &v["obs"];
    LiveRow {
        tape: v["tape"].as_str().expect("site.tape").to_string(),
        frame: num(&v["frame"], "site.frame"),
        seq: num(&v["seq"], "site.seq"),
        es: num(&v["es"], "site.es"),
        m: member_of_k(byte_of(&v["k"], "site.k")),
        entry: addr(&v["entry"], "site.entry"),
        xsite: v["xsite"].as_str().unwrap_or("").to_string(),
        int: num(&v["int"], "site.int"),
        inp: v["inp"].as_str().expect("site.inp").to_string(),
        code: v["code"].as_str().expect("site.code").to_string(),
        mcode: v["mcode"].as_str().expect("site.mcode").to_string(),
        obs: Obs {
            adv: byte_of(&o["adv"], "obs.adv"),
            xtgt: addr(&o["xtgt"], "obs.xtgt"),
            st: byte_of(&o["st"], "obs.st"),
            sp: byte_of(&o["sp"], "obs.sp"),
            cells: [
                byte_of(&o["p29"], "obs.p29"),
                byte_of(&o["p2a"], "obs.p2a"),
                byte_of(&o["p2b"], "obs.p2b"),
                byte_of(&o["p2c"], "obs.p2c"),
            ],
            head: byte_of(&o["head"], "obs.head"),
            saddr: addr(&o["saddr"], "obs.saddr"),
            pg: o["pg"].as_str().expect("obs.pg").to_string(),
            face: num(&o["face"], "obs.face"),
            stores: num(&o["stores"], "obs.stores"),
        },
    }
}

/// Locate the grid golden (env override `DD2_ROWHANDLER_GRID`).
pub fn default_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_ROWHANDLER_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_rowhandler_grid_v1.jsonl")
}

/// Locate the live golden (env override `DD2_ROWHANDLER_LIVE`).
pub fn default_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_ROWHANDLER_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_rowhandler_live_v1.jsonl")
}

fn field_pairs(v: &Value, what: &str) -> Vec<(String, usize)> {
    v.as_array()
        .unwrap_or_else(|| panic!("{what}: expected an array, got {v}"))
        .iter()
        .map(|f| {
            let a = f
                .as_array()
                .unwrap_or_else(|| panic!("{what}: entries are [name, width]"));
            (
                a[0].as_str().expect("field name").to_string(),
                num(&a[1], "field width"),
            )
        })
        .collect()
}

fn u8_list(v: &Value, what: &str) -> Vec<u8> {
    v.as_array()
        .unwrap_or_else(|| panic!("{what}: expected an array, got {v}"))
        .iter()
        .map(|x| {
            x.as_u64()
                .unwrap_or_else(|| panic!("{what}: items are numbers, got {x}")) as u8
        })
        .collect()
}

fn counter_map(v: &Value, what: &str) -> Vec<(u8, usize)> {
    v.as_object()
        .unwrap_or_else(|| panic!("{what}: expected an object, got {v}"))
        .iter()
        .map(|(k, n)| {
            (
                u8::from_str_radix(k, 16).unwrap_or_else(|e| panic!("{what}: key {k}: {e}")),
                num(n, what),
            )
        })
        .collect()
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

fn bool_of(v: &Value, what: &str) -> bool {
    v.as_bool()
        .unwrap_or_else(|| panic!("{what}: expected a bool, got {v}"))
}

fn byte_of(v: &Value, what: &str) -> u8 {
    match v {
        Value::Number(n) => n.as_u64().unwrap_or_else(|| panic!("{what}: {n}")) as u8,
        Value::String(s) => u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: {e}")),
        other => panic!("{what}: expected a byte, got {other}"),
    }
}

/// Accepts `$ae66`, `ph$0ae66` and plain JSON numbers alike. The number spelling is
/// not decoration: the live channel's `obs.*` addresses come straight out of JS
/// integers, and a reader accepting only strings would panic on the first row.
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
    assert_eq!(out.len(), 4, "{what}: expected 4 windows");
    [out[0], out[1], out[2], out[3]]
}
