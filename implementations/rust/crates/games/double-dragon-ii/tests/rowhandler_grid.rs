//! Machine-level law of the *attribute-vector handlers* — the eleven channel —
//! against the `dd2-rowhandler-grid/v1` golden (14,380 planted handler contexts
//! over 75 layers) and the `dd2-rowhandler-live/v1` replay of the 1,024 handler
//! entries the three real battle tapes judge.
//!
//! **No `R-*` name appears in this file, and none should be added.** A handler body
//! at this level is record-stream plumbing: which entity a record row names, who
//! routes a slot onto one of these eighteen table entries, and what the byte a
//! member writes *means* as a game object are all unevidenced. Nothing pinned here
//! may be quoted as a game rule, and nothing here reaches
//! [`double_dragon_ii::Game::tick`].
//!
//! The evidence split, which no test below may blur:
//! * **JS owns attribution** — that a given entry really came from table index `k`
//!   and not from the neighbouring body, that an exit continued into the tenth
//!   channel's `$B139`, that the reference machine and the producer's model agree
//!   point by point (`G0`/`G1`/`G15`/`G20` of the golden, plus
//!   `workshop/tools/rowhandler.js`).
//! * **this crate owns the rule given a context** — "plant this window, enter this
//!   member with these scalars, and it writes these cells, hands `$B139` this
//!   advance byte, and leaves here with these flags". A clean replay is a statement
//!   about machine behaviour over the swept domain; it is **not** evidence that this
//!   crate can reproduce walking or sliding, which would still need the dispatch
//!   timing (R-MOVE-2, not named) and the parameter lifecycle.
//!
//! Producer and contract: `workshop/tools/rowhandler_grid.js`,
//! `workshop/tools/rowhandler.js`, `specs/gamediff/README.md`
//! (dd2-rowhandler-grid/v1), evidence `workshop/evidence/p5c13_rowhandler_grid.md`.

use double_dragon_ii::postgate::mulberry32_next;
use double_dragon_ii::rowhandler::{
    code, cv_addr, cv_eff, eor_sign_leg, merge_stores, no_borrow16, plant, plant_eff, run,
    sign_value, stack_slot, store_law, win_pat, zp_alias, Ctx, Member, Rom, Store, ADVANCE,
    ALIAS_CELLS, CODE_W, CV_SLOTS, FACE_SLOTS, FAM_LO, FLAG_CELLS, FLAG_PAT, FLAG_STK, FLAG_STREAM,
    MAX_STORES, MERGED_MAX, MOTION_ABS, PATCH_TAIL, PG_IDENTITY, PUBLIC_TAIL, SCALAR_CELLS, SEED0,
    SP0, STATUS0, TBL, TBL_N, WIN_N,
};
use double_dragon_ii::rowhandler_grid::{
    code_field, code_key, decode_inp, default_grid_path, default_live_path, face_of, field,
    live_replay, read_grid, read_live, replay, store_at, stores_of, Layer, CODE_FIELDS, CONTRACT,
    INP_FIELDS, INP_W, LIVE_CONTRACT,
};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// One row of the member census: `k`, entry, `jmp $B139` station, advance literal,
/// instructions in the body.
type Census = (u8, u16, Option<u16>, Option<u8>, usize);

fn grid() -> double_dragon_ii::rowhandler_grid::Grid {
    read_grid(default_grid_path())
}

fn live() -> double_dragon_ii::rowhandler_grid::Live {
    read_live(default_live_path())
}

fn layer<'a>(g: &'a double_dragon_ii::rowhandler_grid::Grid, id: &str) -> &'a Layer {
    g.layers
        .iter()
        .find(|l| l.id == id)
        .unwrap_or_else(|| panic!("no layer {id}"))
}

/// Decode a layer's points. Reading the context instead of the raw token is what
/// lets a test state a premise ("`$11` is held fixed here") instead of guessing it
/// from the layer's prose.
fn ctxs(l: &Layer) -> Vec<Ctx> {
    l.inp
        .iter()
        .enumerate()
        .map(|(i, token)| decode_inp(token, &format!("{} #{i}", l.id)))
        .collect()
}

/// Distinct machine code words of a layer, with the named fields projected out.
fn kinds(l: &Layer, drop: &[&str]) -> usize {
    let mut seen: Vec<String> = Vec::new();
    for word in &l.mcodes {
        let key = code_key(word, drop);
        if !seen.contains(&key) {
            seen.push(key);
        }
    }
    seen.len()
}

/// Layers whose id ends with this suffix.
fn swept<'a>(g: &'a double_dragon_ii::rowhandler_grid::Grid, suffix: &str) -> Vec<&'a Layer> {
    g.layers.iter().filter(|l| l.id.ends_with(suffix)).collect()
}

/// Golden-shape guard. If either file stops carrying what the contract declares,
/// every test below would quietly compare less than it claims to.
#[test]
fn golden_describes_itself() {
    let g = grid();
    let l = live();
    assert_eq!(CONTRACT, "dd2-rowhandler-grid/v1");
    assert_eq!(LIVE_CONTRACT, "dd2-rowhandler-live/v1");
    assert_eq!(g.rom_md5.len(), 32, "rom_md5 is an md5, not an image");
    assert_eq!(
        g.rom_md5, l.rom_md5,
        "grid and live disagree on the cartridge the tapes ran"
    );
    assert_eq!(
        g.raw.bytes.len(),
        0x8000,
        "the raw viewport is $8000..$FFFF, which is what makes the live row-head read possible"
    );
    // `bytes[0]` is `$8000`: the first entry of the attribute table.
    assert_eq!(g.raw.bytes[usize::from(TBL - 0x8000)], 0x9d);
    assert_eq!((g.tbl, g.tbl_n), (TBL, TBL_N));
    assert_eq!(
        g.window,
        (FAM_LO, ADVANCE),
        "the window ends where the tenth channel begins"
    );

    // Static census of the eight members: entry, the `jmp $B139` station, the
    // advance literal, and the instruction count of the body.
    let want: Vec<Census> = vec![
        (0, 0xae9d, None, None, 1),
        (5, 0xaf97, Some(0xafb2), Some(3), 14),
        (6, 0xafb5, Some(0xafbf), Some(2), 6),
        (12, 0xb0ab, Some(0xb0bb), Some(1), 9),
        (13, 0xb0be, Some(0xb0bb), Some(1), 10),
        (14, 0xb0c9, Some(0xb0eb), Some(1), 16),
        (15, 0xb0ee, Some(0xb0fc), Some(2), 8),
        (16, 0xb0ff, Some(0xb10c), Some(1), 7),
    ];
    let got: Vec<Census> = g
        .units
        .iter()
        .map(|u| (u.m.k(), u.entry, u.adv_site, u.adv_static, u.instrs))
        .collect();
    assert_eq!(got, want, "the member census moved");
    assert_eq!(
        got.iter().map(|u| u.4).sum::<usize>(),
        71,
        "71 instructions"
    );
    assert_eq!(g.units.iter().filter(|u| u.rts_only).count(), 1);
    for u in &g.units {
        assert_eq!(u.rts_only, u.m == Member::K0, "only k0 is rts-only");
        assert!(
            u.span.0 <= u.span.1 && u.span.1 < ADVANCE,
            "{}: span",
            u.m.k()
        );
        let nodes = &g
            .nodes
            .iter()
            .find(|(m, _)| *m == u.m)
            .unwrap_or_else(|| panic!("no node table for k{}", u.m.k()))
            .1;
        assert_eq!(nodes.len(), u.instrs, "k{}: nodes vs instrs", u.m.k());
        assert!(
            nodes.contains(&u.entry),
            "k{}: entry not in its own body",
            u.m.k()
        );
        if let Some(site) = u.adv_site {
            assert!(
                nodes.contains(&site),
                "k{}: the jump station is not in its own body",
                u.m.k()
            );
        }
    }
    assert_eq!(g.nodes.iter().map(|(_, v)| v.len()).sum::<usize>(), 71);
    // The shared public tail sits *below* `k13`'s entry, which is why `k13` reaches
    // it with a backward `jmp` and `k12` reaches it by falling through.
    let tail_nodes = |k: u8| {
        g.nodes
            .iter()
            .find(|(m, _)| m.k() == k)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    for k in [12u8, 13] {
        assert!(
            tail_nodes(k).contains(&PUBLIC_TAIL),
            "k{k} does not run the tail"
        );
    }
    assert!(
        PUBLIC_TAIL
            < g.units
                .iter()
                .find(|u| u.m == Member::K13)
                .map(|u| u.entry)
                .expect("k13"),
        "the public tail must be reached by a backward jump from k13's entry"
    );

    // The partition, and the membership predicate this batch claims to derive.
    assert_eq!(g.families.write, vec![0, 5, 6, 12, 13, 14, 15, 16]);
    assert_eq!(g.families.arith, vec![1, 2, 3, 4]);
    assert_eq!(
        g.families.nojsr,
        [0, 1, 2, 3, 4, 5, 6, 12, 13, 14, 15, 16],
        "the no-jsr family is the eight write members plus the arithmetic four"
    );
    assert_eq!(g.families.nest, vec![7, 8, 17]);
    assert_eq!(g.families.foreign, vec![9, 10, 11]);
    assert_eq!(
        g.families.write,
        g.units.iter().map(|u| u.m.k()).collect::<Vec<_>>()
    );
    assert_eq!(
        g.families.jsr_targets.len(),
        g.families.nest.len() + g.families.foreign.len()
    );
    let refs_of = |table: &[String], k: u8| -> Vec<String> {
        let stem = format!("k{k}=");
        table
            .iter()
            .find(|s| s.starts_with(&stem))
            .unwrap_or_else(|| panic!("no {stem} entry in the census"))
            .trim_start_matches(&stem)
            .split('|')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect()
    };
    let motion: Vec<String> = MOTION_ABS.iter().map(|a| format!("${a:04x}")).collect();
    for k in 0..TBL_N {
        let mine = refs_of(&g.families.abs_refs, k);
        let in_write = g.families.write.contains(&k);
        let only_motion = mine.iter().all(|r| motion.contains(r));
        assert!(
            !in_write || only_motion,
            "k{k} is in the write family but references {mine:?} outside the motion arrays"
        );
        if !g.families.nojsr.contains(&k) {
            assert!(
                !in_write,
                "k{k} has a jsr target, so the membership predicate must have excluded it"
            );
        }
    }

    // Contract widths, including the two offsets that a naive reader gets wrong.
    assert_eq!(INP_W, 74);
    assert_eq!(INP_FIELDS.len(), 34);
    assert_eq!(
        INP_FIELDS.iter().map(|(_, w)| w).sum::<usize>(),
        INP_W,
        "the inp field table must tile the packed token exactly"
    );
    assert_eq!(INP_FIELDS[26], ("cv9", 2), "cv9 is the last cell");
    assert_eq!(
        INP_FIELDS[27],
        ("s2", 2),
        "the producer packs s2 *after* the ten cv cells, so a reader that sorted the \
         fields would decode every point wrong"
    );
    assert_eq!(
        code_field("dv2"),
        (32, 2),
        "dv2 follows ea2, not ea2's offset plus two"
    );
    assert_eq!(code_field("ea1"), (22, 4));
    assert_eq!(code_field("face"), (34, 13));
    assert_eq!(CODE_W, 47);
    let mut at = 0usize;
    for (name, off, width) in CODE_FIELDS {
        assert_eq!(off, at, "code field {name} does not follow its predecessor");
        at += width;
    }
    assert_eq!(
        at, CODE_W,
        "the code field table must tile the word exactly"
    );
    assert_eq!(g.consts.face_slots, FACE_SLOTS);
    assert_eq!(g.consts.max_stores, MAX_STORES);
    assert_eq!(g.consts.merged_max, MERGED_MAX);
    assert_eq!(g.consts.status0, STATUS0);
    assert_eq!(g.consts.sp0, SP0);
    assert_eq!(g.consts.seed0, SEED0);
    assert_eq!(g.consts.pg, PG_IDENTITY);
    assert_eq!(g.consts.step_budget, 40);
    assert_eq!(
        g.consts.k0_return_judged, "14/16",
        "the k0 return-address sweep lost or gained judged pairs"
    );
    assert_eq!(g.consts.k0_return_inside.len(), 2);
    assert_eq!(
        g.consts.out_of_scope.len(),
        202,
        "the window's unmodelled bytes moved"
    );
    assert_eq!(g.consts.not_judged.len(), 7);

    // Gates: the golden ships its own verdicts, and this crate re-derives the same
    // quantities independently below.
    assert_eq!((g.grid_gates_pass, g.grid_gates_total), (15, 15));
    assert_eq!(
        g.gates.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
        vec![
            "G0-static-census",
            "G1-machine-coverage",
            "G2-machine-vs-model",
            "G3-adv-literal",
            "G4-store-law",
            "G5-sign-value",
            "G6-borrow-law",
            "G7-entry-a-irrelevant",
            "G8-read-set-closure",
            "G9-stack",
            "G10-flag-passthrough",
            "G11-alias-witness",
            "G12-entry-node",
            "G13-write-face",
            "G14-entry-xy-irrelevant",
        ]
    );
    assert!(
        g.gates.iter().all(|x| x.ok),
        "the golden reports a failing gate"
    );
    assert_eq!(g.layers.len(), 75);
    assert_eq!(g.heads.len(), g.layers.len());
    assert!(g
        .layers
        .iter()
        .all(|x| !x.sweep.is_empty() && !x.note.is_empty()));
    assert_eq!(
        g.layers.iter().map(|x| x.n).sum::<usize>(),
        14_380,
        "the grid's point count moved"
    );
    assert_eq!(l.gates.len(), 6);
    assert!(
        l.gates.iter().all(|x| x.ok),
        "the live golden reports a failing gate"
    );
    assert_eq!(
        l.gates.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
        vec![
            "G15-live-machine-vs-model",
            "G16-live-observed",
            "G17-live-write-face",
            "G18-live-head-cartridge",
            "G19-live-per-unit-coverage",
            "G20-live-cross-channel",
        ]
    );
}

/// The batch claim, stated as counters rather than as prose: this crate's model
/// reproduces the reference machine on all 14,380 planted contexts, and the laws
/// re-derived from the planting contract alone hold everywhere.
#[test]
fn grid_replays_with_zero_divergence() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(r.points, 14_380, "the grid's point count");
    assert_eq!(r.bad, 0, "model vs the golden's model words");
    assert!(r.samples.is_empty(), "first divergences: {:?}", r.samples);
    let law = &r.law;
    assert_eq!(law.model_bad, 0);
    assert_eq!(law.machine_bad, 0, "model vs the reference machine's words");
    assert_eq!(
        law.law_bad, 0,
        "G4: the store law alone must predict every store"
    );
    assert_eq!(
        law.sign_bad, 0,
        "G5: the sign leg alone must predict the written byte"
    );
    assert_eq!(
        law.borrow_bad, 0,
        "G6: the 16-bit compare alone must predict the byte"
    );
    assert_eq!(
        law.readback_bad, 0,
        "k14 must read back from $2B what it wrote there"
    );
    assert_eq!(
        law.exit_carry_bad, 0,
        "k14's exit carry must be the no-borrow flag"
    );
    assert_eq!(
        law.adv_layer_bad, 0,
        "G3/G7: the advance literal ignores entry A"
    );
    assert_eq!(
        law.k0_adv_bad, 0,
        "k0 is the pass-through witness: adv is entry A"
    );
    assert_eq!(
        law.xy_layer_bad, 0,
        "G14: no member reads entry X or Y before loading it"
    );
    assert_eq!(
        law.junk_layer_bad, 0,
        "G8: an unplanted window changes no outcome"
    );
    assert_eq!(
        law.stack_layer_bad, 0,
        "G9: nothing but k0's rts touches the stack"
    );
    assert_eq!(
        law.sp_entry_bad, 0,
        "the seven jumping members return with sp untouched"
    );
    assert_eq!(
        law.k0_pop_bad, 0,
        "k0's exit is the popped return address plus one"
    );
    assert_eq!(law.k0_sp_bad, 0, "k0's rts pops two bytes");
    assert_eq!(
        law.other_flag_bad, 0,
        "G10: status bits 5..2 pass through, bit 5 is set"
    );
    assert_eq!(
        law.cv_flag_bad, 0,
        "G10: the five flag-only members leave C and V alone"
    );
    assert_eq!(
        law.entry_bad, 0,
        "G12: the first executed instruction is the table entry"
    );
    assert_eq!(
        law.path_bad, 0,
        "G1: an executed instruction outside the node table"
    );
    assert_eq!(
        law.face_orphan, 0,
        "G13: a changed address with no store to explain it"
    );
    assert_eq!(
        law.face_out_of_window, 0,
        "G13: a changed address outside the planted window"
    );
}

/// The witnesses behind those zeroes, pinned so that a future change of coverage
/// shows up as a changed count instead of a still-green run that scored less.
#[test]
fn witness_census_is_pinned() {
    let g = grid();
    let law = replay(&g).law;
    assert_eq!(law.points, 14_380);
    assert_eq!(
        law.member_points,
        [1328, 2390, 1605, 1732, 1732, 2256, 1605, 1732],
        "points per member, in class order k0/k5/k6/k12/k13/k14/k15/k16"
    );
    assert_eq!(law.member_points.iter().sum::<usize>(), 14_380);
    assert_eq!(law.law_points, 14_380, "every point scored the store law");
    assert_eq!(law.face_points, 14_380, "every point scored the write face");
    assert_eq!(
        law.path_points, 14_380,
        "every point scored the machine path"
    );
    assert_eq!(law.k0_adv_points, 1328);
    assert_eq!(law.k0_pop_points, 1328);

    // G5. `ldy #$c0` sits *after* the branch, so it runs on the leg the branch does
    // not take: k12 loads $C0 when `$0F` is negative, k13 when it is positive. The
    // two counts are asymmetric precisely because every non-`F0F` layer holds
    // `$0F = $00`, i.e. positive: 128 of k12's 1,732 points write $C0, and 1,604 of
    // k13's do. Inverting the legs would swap the two numbers.
    assert_eq!(law.sign_points, 3464, "k12 + k13 points");
    assert_eq!(
        law.sign_legs,
        [1604, 128, 128, 1604],
        "[k12 $40, k12 $C0, k13 $40, k13 $C0]"
    );

    // G6: the borrow leg is the minority, and `$2B` absorbs the double write.
    assert_eq!(law.borrow_points, 2256, "k14 points");
    assert_eq!(law.leg_borrow, 246);
    assert_eq!(law.leg_no_borrow, 2010);
    assert_eq!(law.leg_borrow + law.leg_no_borrow, law.borrow_points);
    assert_eq!(
        law.store_merge, 2010,
        "k14's no-borrow leg writes $2B twice"
    );

    // G11: indexed writes that land back on a planted scalar, or past the window.
    assert_eq!(law.zp_alias_writes, 35);
    assert_eq!(law.alias_scalar, [0, 25, 9, 0, 0, 0, 1, 0]);
    assert_eq!(law.alias_scalar.iter().sum::<usize>(), 35);
    assert_eq!(law.hi_alias_writes, 78);
    assert_eq!(law.alias_hi, [0, 0, 0, 19, 19, 21, 0, 19]);
    assert_eq!(law.alias_hi.iter().sum::<usize>(), 78);
    assert!(
        law.alias_scalar[usize::from(Member::K12.cls())] == 0,
        "k12 indexes $030F absolutely, so no wrap can reach a scalar"
    );
    assert_eq!(
        law.zp_alias_writes + law.hi_alias_writes,
        113,
        "alias witnesses are the whole point of the *-ALIAS layers"
    );

    // G9: the wrap case of k0's rts, and the layer shapes that carry them.
    assert_eq!(
        law.k0_wrap_witness, 8,
        "popped pairs that wrap $01FF back to $0100"
    );
    assert_eq!(law.adv_layers, 8);
    assert_eq!(law.stack_layers, 8);
    assert_eq!(law.junk_layers, 8);
    assert_eq!(law.xy_layers, 16);
    assert_eq!(
        law.cv_flag_points, 9064,
        "k5/k6/k12/k13/k15 points, the flag-only five"
    );
    let flag_only: usize = [
        Member::K5,
        Member::K6,
        Member::K12,
        Member::K13,
        Member::K15,
    ]
    .iter()
    .map(|m| law.member_points[usize::from(m.cls())])
    .sum();
    assert_eq!(law.cv_flag_points, flag_only);
}

/// The five irrelevance layer families. A layer that claims independence has to
/// collapse to one outcome *while its own swept input really varies* — otherwise
/// the claim is vacuous, which is the failure mode this test exists to catch.
#[test]
fn irrelevance_layers_collapse_but_their_sweeps_are_real() {
    let g = grid();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for l in &g.layers {
        let id = l.id.as_str();
        let ctx = ctxs(l);
        let distinct = |pick: fn(&Ctx) -> u8| -> usize {
            ctx.iter().map(pick).collect::<BTreeSet<u8>>().len()
        };
        let distinct_seeds = ctx.iter().map(|c| c.seed).collect::<BTreeSet<u32>>().len();
        if id.ends_with("-ADV") {
            assert_eq!(distinct(|c| c.a), l.n, "{id}: entry A is not swept");
            if l.m != Member::K0 {
                assert_eq!(
                    kinds(l, &[]),
                    1,
                    "{id}: adv is a literal, so A cannot matter"
                );
            }
            *seen.entry("-ADV").or_insert(0) += 1;
        } else if id.ends_with("-STACK") {
            assert_eq!(distinct(|c| c.sp), l.n, "{id}: sp is not swept");
            // `sp` is both a swept input and an exit reading, so the claim that has
            // to survive is the one with `sp` projected out. Without the projection
            // the seven jumping members still spread over all 256 words, which is
            // what makes the projection a real test rather than a tautology.
            assert_eq!(
                kinds(l, &["sp"]),
                1,
                "{id}: nothing but rts touches the stack"
            );
            if l.m != Member::K0 {
                assert_eq!(kinds(l, &[]), l.n, "{id}: the sp field alone must vary");
            }
            *seen.entry("-STACK").or_insert(0) += 1;
        } else if id.ends_with("-JUNK") {
            assert_eq!(distinct_seeds, l.n, "{id}: the junk seed is not swept");
            for c in &ctx {
                assert_eq!(
                    c.flag & (FLAG_CELLS | FLAG_STREAM | FLAG_STK),
                    FLAG_CELLS | FLAG_STREAM | FLAG_STK,
                    "{id}: a junk point must plant everything it reads, or the fill is not junk"
                );
            }
            assert_eq!(kinds(l, &[]), 1, "{id}: the fill is never read");
            *seen.entry("-JUNK").or_insert(0) += 1;
        } else if id.ends_with("-X") || id.ends_with("-Y") {
            let axis = if id.ends_with("-X") {
                |c: &Ctx| c.x
            } else {
                |c: &Ctx| c.y
            };
            assert_eq!(distinct(axis), l.n, "{id}: its own axis is not swept");
            assert_eq!(kinds(l, &[]), 1, "{id}: no member reads entry {id} first");
            *seen.entry("-XY").or_insert(0) += 1;
        }
    }
    let want: BTreeMap<&str, usize> = [("-ADV", 8usize), ("-JUNK", 8), ("-STACK", 8), ("-XY", 16)]
        .into_iter()
        .collect();
    assert_eq!(seen, want, "the irrelevance families changed shape");

    // k0's own stack law, point by point rather than as a collapse: the pop is
    // `$0100+sp+1:$0100+sp+2` read as two separate slots, plus one, sp plus two.
    for l in &swept(&g, "-STACK") {
        if l.m != Member::K0 {
            continue;
        }
        for (i, c) in ctxs(l).iter().enumerate() {
            let word = &l.mcodes[i];
            assert_eq!(
                field(word, "xtgt"),
                u32::from(PATCH_TAIL),
                "{}: rts target",
                l.id
            );
            assert_eq!(
                field(word, "sp"),
                u32::from(c.sp.wrapping_add(2)),
                "{}: sp",
                l.id
            );
            assert_eq!(field(word, "steps"), 1, "{}: rts is one instruction", l.id);
            assert_eq!(
                stack_slot(c.sp, 2),
                0x0100 + usize::from(c.sp.wrapping_add(2)),
                "the slot address must wrap inside the stack page"
            );
        }
    }
}

/// `k13` is `k12` with the branch inverted and the same public tail, so the two
/// `F0F` layers have to be exact mirrors: same address, same face, values differing
/// in bit 7 only.
#[test]
fn k12_and_k13_are_exact_mirrors() {
    let g = grid();
    let a = layer(&g, "K12-F0F");
    let b = layer(&g, "K13-F0F");
    assert_eq!((a.n, b.n), (256, 256));
    let mut by_f0f: BTreeMap<u8, (String, String)> = BTreeMap::new();
    for (ctx, word) in ctxs(a).into_iter().zip(&a.mcodes) {
        by_f0f.insert(ctx.f0f, (word.clone(), String::new()));
    }
    assert_eq!(by_f0f.len(), 256, "the F0F sweep lost a value");
    for (ctx, word) in ctxs(b).into_iter().zip(&b.mcodes) {
        let slot = by_f0f
            .get_mut(&ctx.f0f)
            .unwrap_or_else(|| panic!("no k12 twin for $0F = {:02x}", ctx.f0f));
        slot.1 = word.clone();
    }
    for (f0f, (k12, k13)) in by_f0f {
        assert_eq!(&k12[34..], &k13[34..], "$0F = {f0f:02x}: the face field");
        assert_eq!(field(&k12, "p29"), field(&k13, "p29"));
        assert_eq!(
            field(&k12, "adv"),
            1,
            "both members hand $B139 the literal 1"
        );
        assert_eq!(field(&k13, "adv"), 1);
        let v12 = field(&k12, "dv1") as u8;
        let v13 = field(&k13, "dv1") as u8;
        assert!(v12 == 0x40 || v12 == 0xC0, "k12 wrote {v12:#04x}");
        assert_eq!(
            v12 ^ v13,
            0x80,
            "$0F = {f0f:02x}: the mirrors must differ in bit 7 only"
        );
        assert_eq!(
            v12,
            sign_value(f0f, false),
            "$0F = {f0f:02x}: k12's leg disagrees with the law"
        );
        assert_eq!(
            v13,
            sign_value(f0f, true),
            "$0F = {f0f:02x}: k13's leg disagrees with the law"
        );
    }
}

/// The advance byte is a static literal for the seven jumping members and entry `A`
/// for the terminator — checked against every word the golden ships.
#[test]
fn advance_is_a_literal_or_a_passthrough_over_every_point() {
    let g = grid();
    let mut scored = 0usize;
    for l in &g.layers {
        for (i, word) in l.mcodes.iter().enumerate() {
            let ctx = decode_inp(&l.inp[i], &format!("{} #{i}", l.id));
            let adv = field(word, "adv") as u8;
            match l.m.adv_static() {
                Some(want) => assert_eq!(adv, want, "{} #{i}: advance literal", l.id),
                None => assert_eq!(adv, ctx.a, "{} #{i}: k0 must pass A through", l.id),
            }
            assert_eq!(field(word, "cls") as u8, l.m.cls(), "{}: class", l.id);
            assert_eq!(word.chars().count(), CODE_W, "{}: code width", l.id);
            scored += 1;
        }
    }
    assert_eq!(scored, 14_380);
    assert_eq!(Member::K0.adv_static(), None);
    for m in [
        Member::K5,
        Member::K6,
        Member::K12,
        Member::K13,
        Member::K14,
        Member::K15,
        Member::K16,
    ] {
        assert!(
            m.adv_static().is_some(),
            "{m:?} jumps to $B139, so it loads a literal"
        );
    }
    assert_eq!(CV_SLOTS.len(), 10);
    assert_eq!(ALIAS_CELLS, [0x0f, 0x11, 0x12, 0x29, 0x2a]);
}

/// Status discipline: the swept domain really is the 64 non-decimal values, the
/// decimal band has no witness anywhere, and the pass-through bits are readable.
#[test]
fn status_domain_is_swept_and_decimal_mode_has_no_witness() {
    let g = grid();
    let mut domain = BTreeSet::new();
    let mut points = 0usize;
    let mut check = |ctx: &Ctx, word: &str, m: Member| {
        assert!(!ctx.entry_decimal(), "a D = 1 point reached the grid");
        domain.insert(ctx.st);
        points += 1;
        let status = field(word, "status") as u8;
        assert_eq!(status & 0x20, 0x20, "bit 5 reads as set on the 6502");
        assert_eq!(status & 0x3c, ctx.st & 0x3c, "bits 5..2 pass through");
        if matches!(
            m,
            Member::K5 | Member::K6 | Member::K12 | Member::K13 | Member::K15
        ) {
            assert_eq!(status & 1, ctx.st & 1, "C must survive a flag-only member");
            assert_eq!(
                status & 0x40,
                ctx.st & 0x40,
                "V must survive a flag-only member"
            );
        }
    };
    for l in &g.layers {
        for (i, word) in l.mcodes.iter().enumerate() {
            let ctx = decode_inp(&l.inp[i], &format!("{} #{i}", l.id));
            check(&ctx, word, l.m);
        }
    }
    for row in live().rows {
        let ctx = decode_inp(&row.inp, &format!("{} #{}", row.tape, row.seq));
        check(&ctx, &row.mcode, row.m);
    }
    assert_eq!(points, 14_380 + 1024);
    for st in &domain {
        assert_eq!(st & 0x20, 0x20, "the producer never plants bit 5 clear");
        assert_eq!(st & 0x08, 0, "the decimal band is registered, never scored");
    }
    let stat_domain: BTreeSet<u8> = swept(&g, "-STAT")
        .iter()
        .flat_map(|l| ctxs(l).into_iter().map(|c| c.st))
        .collect();
    assert_eq!(
        stat_domain.len(),
        64,
        "the -STAT family sweeps exactly 64 statuses"
    );
    assert_eq!(
        stat_domain,
        (0u8..=255)
            .filter(|s| s & 0x28 == 0x20)
            .collect::<BTreeSet<u8>>(),
        "the swept domain is bit 5 set and bit 3 (decimal) clear"
    );
    assert!(
        domain.is_subset(&stat_domain),
        "a status outside the swept domain appeared: {:?}",
        domain.difference(&stat_domain).collect::<Vec<_>>()
    );
}

/// A hand-planted context: pattern fill, the crate's default scalars (`$11 = $01`,
/// `$12 = $02`, stream pointer `$0400`), and nothing else.
fn hand(m: Member) -> Ctx {
    Ctx {
        m,
        // A return pair is planted even for the members that never pop: it makes
        // k0's exit readable in the same helper, and the others ignore it.
        stk: Some([0x37, 0xae]),
        ..Default::default()
    }
}

/// The two laws that decide a written *value* without executing anything, pinned
/// by hand. `sign_value`'s direction is the one thing here that a wrong
/// transcription would not catch on its own, because a model and a gate written from
/// the same wrong reading agree perfectly — so it is also compared against the
/// golden's machine words below.
#[test]
fn value_laws_are_pinned_by_hand_and_by_the_machine() {
    assert_eq!(sign_value(0x00, false), 0x40, "k12 on a positive $0F");
    assert_eq!(sign_value(0x7f, false), 0x40);
    assert_eq!(sign_value(0x80, false), 0xc0, "the leg past bpl loads $C0");
    assert_eq!(sign_value(0xff, false), 0xc0);
    for f in 0..=255u8 {
        assert!(
            matches!(sign_value(f, false), 0x40 | 0xc0),
            "k12 wrote {:#04x}",
            sign_value(f, false)
        );
        assert_eq!(sign_value(f, true), sign_value(f, false) ^ 0x80);
    }
    // The golden's own machine words, read as `$0F -> value` rather than as a count.
    let g = grid();
    for (id, neg) in [("K12-F0F", false), ("K13-F0F", true)] {
        let l = layer(&g, id);
        for (i, word) in l.mcodes.iter().enumerate() {
            let f0f = decode_inp(&l.inp[i], id).f0f;
            let want = if f0f & 0x80 != 0 { 0xc0 } else { 0x40 };
            let want = if neg { want ^ 0x80 } else { want };
            assert_eq!(
                field(word, "dv1") as u8,
                want,
                "{id}: $0F = {f0f:02x} must write {want:#04x}"
            );
        }
    }

    // k5's leg: the taken branch leaves Y at 1, the falling-through leg increments
    // it, so the sign of the XOR chooses which stream byte is read next.
    assert_eq!(eor_sign_leg(0x00), 2);
    assert_eq!(eor_sign_leg(0x7f), 2);
    assert_eq!(eor_sign_leg(0x80), 1);
    assert_eq!(eor_sign_leg(0xff), 1);

    // $43,x is the only zero-page indexed cell, so it is the only one that wraps.
    assert_eq!(zp_alias(0x00), 0x43);
    assert_eq!(zp_alias(0xcc), 0x0f, "$43 + $CC wraps onto the $0F scalar");
    assert_eq!(
        zp_alias(0xe6),
        0x29,
        "$43 + $E6 wraps onto the stream pointer"
    );
    let mut ctx = hand(Member::K0);
    ctx.x11 = 0xe6;
    ctx.x12 = 0x01;
    assert_eq!(cv_addr(&ctx, 8), 0x0129, "$43,x as a 16-bit address");
    assert_eq!(cv_eff(&ctx, 8), 0x0029, "$43,x as the machine touches it");
    assert_eq!(
        cv_addr(&ctx, 7),
        cv_eff(&ctx, 7),
        "$030F,x is absolute and must not wrap"
    );
    ctx.x12 = 0xf0;
    assert_eq!(
        cv_eff(&ctx, 4),
        0x0170,
        "$0080 + $F0 reaches the stack page, unwrapped"
    );
    assert_eq!(cv_eff(&ctx, 6), 0x03ff, "$030F + $F0 stays below $0400");
    ctx.x12 = 0xf1;
    assert_eq!(
        cv_eff(&ctx, 6),
        0x0400,
        "one byte further and it leaves the arrays behind"
    );
    for (i, (_, base, _)) in CV_SLOTS.iter().enumerate() {
        if *base == 0x0043 {
            assert_eq!(cv_eff(&ctx, i), cv_addr(&ctx, i) & 0x00ff, "$43,x wraps");
        } else {
            assert_eq!(
                cv_eff(&ctx, i),
                cv_addr(&ctx, i),
                "${base:04x},x is a 16-bit index and must not wrap"
            );
        }
    }
}

/// The store law is a function of the planted memory alone, so it can be checked
/// without running anything — and it has to agree with the run that follows.
#[test]
fn every_member_writes_what_the_law_predicts_on_a_hand_planted_window() {
    let rom = grid().raw;
    let score = |ctx: &Ctx| -> (Vec<Store>, Vec<Store>, u8, u8, u16, Vec<u16>) {
        let mem = plant(ctx);
        let out = run(ctx, mem.clone(), &rom);
        let law = store_law(ctx.m, &mem);
        assert_eq!(
            law, out.merged,
            "{:?}: the law must predict the merged stores",
            ctx.m
        );
        assert_eq!(
            stores_of(&code(ctx.m, &out)),
            out.merged,
            "{:?}: the code word must round-trip the stores",
            ctx.m
        );
        assert_eq!(face_of(&code(ctx.m, &out)), out.face, "face round-trip");
        (
            out.merged.clone(),
            out.stores.clone(),
            out.steps,
            out.adv,
            out.xtgt,
            out.face.clone(),
        )
    };

    // k0: the terminator. Nothing is written, one instruction, sp + 2.
    let ctx = hand(Member::K0);
    let (stores, raw, steps, adv, xtgt, face) = score(&ctx);
    assert!(stores.is_empty() && raw.is_empty() && face.is_empty());
    assert_eq!(steps, 1);
    assert_eq!(adv, 0, "k0 passes A through, and A is zero here");
    assert_eq!(
        xtgt, PATCH_TAIL,
        "the planted stack pair points at the patch tail"
    );
    assert_eq!(
        stack_slot(SP0, 1),
        0x01FE,
        "the default sp plants its return pair at $01FE/$01FF"
    );

    // k0 again, with a return pair that straddles $01FF. The pop has to read the two
    // slots *separately*: reading two contiguous bytes from $01FF instead would
    // fetch $01FF:$0200 and land elsewhere, and the window is large enough that such
    // a bug would not even panic.
    let wrap = Ctx {
        m: Member::K0,
        sp: 0xfe,
        flag: FLAG_PAT | FLAG_STK,
        stk: Some([0xff, 0xb0]),
        ..Default::default()
    };
    let mem = plant(&wrap);
    assert_eq!(mem.ram[stack_slot(0xfe, 1)], 0xff);
    assert_eq!(
        mem.ram[stack_slot(0xfe, 2)],
        0xb0,
        "the high byte wrapped to $0100"
    );
    assert_eq!(mem.ram[0x0200], win_pat(0x0200), "$0200 is untouched fill");
    let (_, _, _, _, xtgt, _) = score(&wrap);
    assert_eq!(xtgt, 0xb100, "popped $B0FF plus one");

    // k6: always stream byte Y = 1, written to $43,$11.
    let ctx = Ctx {
        m: Member::K6,
        flag: FLAG_PAT | FLAG_STREAM,
        stream: [0x11, 0xa5, 0x22],
        ..Default::default()
    };
    let (stores, _, steps, adv, xtgt, face) = score(&ctx);
    assert_eq!(stores, vec![Store { ea: 0x44, dv: 0xa5 }]);
    assert_eq!(face, vec![0x44]);
    assert_eq!((steps, adv, xtgt), (6, 2, ADVANCE));

    // k5: the XOR's sign picks the stream byte, and the two legs cost one step apart.
    let pos = Ctx {
        m: Member::K5,
        flag: FLAG_PAT | FLAG_CELLS | FLAG_STREAM,
        stream: [0x10, 0xa5, 0x5c],
        cv: {
            let mut cv = [0u8; 10];
            cv[0] = 0x00;
            cv[1] = 0x00;
            cv
        },
        ..Default::default()
    };
    let (stores, _, steps, adv, _, _) = score(&pos);
    assert_eq!(
        stores,
        vec![Store { ea: 0x44, dv: 0x5c }],
        "positive XOR reads ($29),Y+2"
    );
    assert_eq!((steps, adv), (14, 3));
    let neg = Ctx {
        cv: {
            let mut cv = [0u8; 10];
            cv[0] = 0x90;
            cv
        },
        ..pos
    };
    let (stores, _, steps, _, _, _) = score(&neg);
    assert_eq!(
        stores,
        vec![Store { ea: 0x44, dv: 0xa5 }],
        "negative XOR reads ($29),Y+1"
    );
    assert_eq!(steps, 13, "the taken leg skips the iny");

    // k12 / k13: the two legs of one shared tail, writing into $030F,$11.
    for (m, f0f, want) in [
        (Member::K12, 0x00u8, 0x40u8),
        (Member::K12, 0x80, 0xc0),
        (Member::K13, 0x00, 0xc0),
        (Member::K13, 0x80, 0x40),
    ] {
        let ctx = Ctx {
            m,
            f0f,
            ..Default::default()
        };
        let (stores, _, _, adv, xtgt, _) = score(&ctx);
        assert_eq!(
            stores,
            vec![Store {
                ea: 0x0310,
                dv: want
            }],
            "{m:?} with $0F = {f0f:#04x}"
        );
        assert_eq!((adv, xtgt), (1, ADVANCE));
    }

    // k14: the value is the no-borrow flag of one 16-bit compare, written to $2B and
    // then to $030F,$11. The no-borrow leg also re-writes $2B, which the merge hides.
    let mut hi_lo = [0u8; 10];
    hi_lo[2] = 0x10;
    hi_lo[3] = 0x20;
    let borrow = Ctx {
        m: Member::K14,
        flag: FLAG_PAT | FLAG_CELLS,
        cv: hi_lo,
        ..Default::default()
    };
    let mem = plant(&borrow);
    assert!(!no_borrow16(&mem), "$0010 < $0020 borrows");
    let (stores, raw, steps, _, _, face) = score(&borrow);
    assert_eq!(
        stores,
        vec![
            Store { ea: 0x2b, dv: 0x40 },
            Store {
                ea: 0x0310,
                dv: 0x40
            }
        ]
    );
    assert_eq!(raw.len(), 2, "the borrow leg writes $2B once");
    assert_eq!(steps, 14, "the borrow leg skips the lda/sta pair");
    assert_eq!(face, vec![0x2b, 0x0310]);
    hi_lo[2] = 0x20;
    hi_lo[3] = 0x10;
    let keep = Ctx {
        cv: hi_lo,
        ..borrow
    };
    let mem = plant(&keep);
    assert!(no_borrow16(&mem), "$0020 >= $0010 does not borrow");
    let (stores, raw, steps, _, _, _) = score(&keep);
    assert_eq!(
        stores,
        vec![
            Store { ea: 0x2b, dv: 0xc0 },
            Store {
                ea: 0x0310,
                dv: 0xc0
            }
        ]
    );
    assert_eq!(raw.len(), 3, "$2B is written twice on this leg");
    assert_eq!(
        raw[0].dv, 0x40,
        "the pre-load $40 store is real and then overwritten"
    );
    assert_eq!(
        steps, 16,
        "the full body runs, which is the golden's instruction count"
    );
    let out = run(&keep, plant(&keep), &rom);
    assert_eq!(
        out.cells[2], 0xc0,
        "$2B must read back the compare's verdict"
    );
    assert_eq!(out.status & 1, 1, "the exit carry *is* the no-borrow flag");

    // Equal operands: "no borrow" means greater *or equal*, and the boundary is the
    // only place where a `<` and a `<=` implementation differ.
    let mut equal = [0u8; 10];
    equal[2] = 0x77;
    equal[3] = 0x77;
    let eq = Ctx {
        m: Member::K14,
        flag: FLAG_PAT | FLAG_CELLS,
        cv: equal,
        ..Default::default()
    };
    assert!(no_borrow16(&plant(&eq)), "equal is not a borrow");
    let mut hi_only = [0u8; 10];
    hi_only[4] = 0x01;
    hi_only[3] = 0xff;
    let crosses = Ctx {
        m: Member::K14,
        flag: FLAG_PAT | FLAG_CELLS,
        cv: hi_only,
        ..Default::default()
    };
    assert!(
        no_borrow16(&plant(&crosses)),
        "$0100 >= $00FF, so the high word must be able to pay for the low borrow"
    );

    // k15: read-modify-write of the *same* $43,x cell, only when it is negative.
    let mut cell = [0u8; 10];
    cell[9] = 0x81;
    let cold = Ctx {
        m: Member::K15,
        flag: FLAG_PAT | FLAG_CELLS | FLAG_STREAM,
        stream: [0x00, 0x5c, 0x00],
        cv: cell,
        ..Default::default()
    };
    let (stores, _, steps, adv, _, face) = score(&cold);
    assert_eq!(stores, vec![Store { ea: 0x45, dv: 0x5c }]);
    assert_eq!(face, vec![0x45]);
    assert_eq!((steps, adv), (8, 2));
    cell[9] = 0x7f;
    let warm = Ctx { cv: cell, ..cold };
    let (stores, _, steps, adv, _, face) = score(&warm);
    assert!(
        stores.is_empty() && face.is_empty(),
        "a positive cell is left alone"
    );
    assert_eq!((steps, adv), (5, 2), "the bpl leg skips three instructions");

    // k16: `$030F,x += $80` with no carry chain, reading and writing one cell.
    let mut cell = [0u8; 10];
    cell[6] = 0x40;
    let up = Ctx {
        m: Member::K16,
        flag: FLAG_PAT | FLAG_CELLS,
        cv: cell,
        ..Default::default()
    };
    let (stores, _, steps, adv, _, _) = score(&up);
    assert_eq!(
        stores,
        vec![Store {
            ea: 0x0311,
            dv: 0xc0
        }]
    );
    assert_eq!((steps, adv), (7, 1));
    let out = run(&up, plant(&up), &rom);
    assert_eq!(out.status & 1, 0, "$40 + $80 carries nothing");
    cell[6] = 0x80;
    let over = Ctx { cv: cell, ..up };
    let (stores, _, _, _, _, face) = score(&over);
    assert_eq!(
        stores,
        vec![Store {
            ea: 0x0311,
            dv: 0x00
        }],
        "the wrap is silent"
    );
    assert_eq!(
        face,
        vec![0x0311],
        "writing zero still changes the cell here"
    );
    let out = run(&over, plant(&over), &rom);
    assert_eq!(out.status & 1, 1, "$80 + $80 carries");
}

/// The merge itself, and the ceiling it exists to protect.
#[test]
fn same_address_stores_merge_and_more_than_two_addresses_is_refused() {
    let merged = merge_stores(&[Store { ea: 0x2b, dv: 0x40 }, Store { ea: 0x2b, dv: 0xc0 }])
        .expect("two addresses merge into one");
    assert_eq!(
        merged,
        vec![Store { ea: 0x2b, dv: 0xc0 }],
        "the last value wins"
    );
    let kept = merge_stores(&[
        Store { ea: 0x2b, dv: 0xc0 },
        Store {
            ea: 0x0310,
            dv: 0xc0,
        },
    ])
    .expect("distinct addresses are kept in order");
    assert_eq!(kept.len(), 2);
    assert_eq!(
        merge_stores(&[
            Store { ea: 0x2b, dv: 1 },
            Store { ea: 0x2c, dv: 2 },
            Store { ea: 0x2d, dv: 3 },
        ]),
        Err(3),
        "three distinct addresses would not fit the code word"
    );
    assert_eq!(MERGED_MAX, 2);
    assert_eq!(MAX_STORES, 3);
    assert_eq!(FACE_SLOTS, 3);
    assert_eq!(SCALAR_CELLS, [0x11, 0x12, 0x0f, 0x29, 0x2a, 0x2b, 0x2c]);
    assert_eq!(WIN_N, 0x800);
}

/// The window is planted in a fixed order, and the order *is* part of the law: cells
/// and stream bytes are planted after the scalars, so an aliasing index lands on top
/// of the scalar it wraps onto. That is what turns "writing `$43,x` writes the scalar
/// itself" from an excluded case into an executable grid point.
#[test]
fn planting_order_and_the_two_calibres_are_the_law() {
    let ctx = hand(Member::K0);
    let mem = plant(&ctx);
    assert_eq!(mem.ram[0x000], win_pat(0x000));
    assert_eq!(mem.ram[0x300], win_pat(0x300));
    assert_eq!(mem.ram[0x11], ctx.x11, "the scalars beat the fill");
    assert_eq!(mem.ram[0x29], ctx.p29);
    assert_eq!(mem.ram[0x2a], ctx.p2a);
    assert_eq!(
        mem.ram[stack_slot(SP0, 1)],
        0x37,
        "the stack pair is planted too"
    );
    assert_eq!(mem.ram[stack_slot(SP0, 2)], 0xae);

    // A wrapping `$43,x` cell: the grid calibre keeps the scalar, the live calibre
    // overwrites it. Silently using the live calibre on the grid is what once made
    // the model read `$0E00` — outside both apertures.
    let mut wrap = hand(Member::K12);
    wrap.x11 = 0xcc;
    wrap.f0f = 0x00;
    wrap.flag |= FLAG_CELLS;
    wrap.cv[8] = 0x81;
    assert_eq!(cv_addr(&wrap, 8), 0x010f);
    assert_eq!(cv_eff(&wrap, 8), 0x000f);
    let grid_side = store_law(Member::K12, &plant(&wrap));
    let live_side = store_law(Member::K12, &plant_eff(&wrap));
    assert_eq!(
        grid_side,
        vec![Store {
            ea: 0x030f + 0xcc,
            dv: 0x40
        }]
    );
    assert_eq!(
        live_side,
        vec![Store {
            ea: 0x030f + 0xcc,
            dv: 0xc0
        }],
        "the live calibre plants the cell on top of $0F, flipping the sign it reads"
    );

    // The same wrap onto the *stream pointer* is the dangerous one: the model would
    // then read its record stream from somewhere else entirely.
    let mut ptr = hand(Member::K0);
    ptr.x11 = 0xe6;
    ptr.flag |= FLAG_CELLS;
    ptr.cv[8] = 0x50;
    let rom = grid().raw;
    let straight = run(&ptr, plant(&ptr), &rom).cells;
    let wrapped = run(&ptr, plant_eff(&ptr), &rom).cells;
    assert_eq!(straight[0], ptr.p29, "the grid calibre leaves $29 alone");
    assert_eq!(
        wrapped[0], 0x50,
        "the live calibre rewrote the stream pointer low byte"
    );
    assert_ne!(
        straight, wrapped,
        "the two calibres must not be interchangeable"
    );

    // On the live channel they do agree, which is why the wrap never shows there.
    let l = live();
    let mut differing = 0usize;
    for row in &l.rows {
        let ctx = decode_inp(&row.inp, &format!("{} #{}", row.tape, row.seq));
        differing += (0..CV_SLOTS.len())
            .filter(|i| cv_eff(&ctx, *i) != cv_addr(&ctx, *i))
            .count();
    }
    assert_eq!(differing, 0, "a live row now exercises the $43,x wrap");
    assert_eq!(
        l.sum.cv_eff_ne16, 0,
        "the collector's own count of the same thing"
    );
}

/// The junk fill is a cross-language constant: the producer draws it in JavaScript and
/// this crate re-draws it in Rust, so the first twelve draws and the pattern style are
/// both pinned against numbers taken from the other side.
#[test]
fn the_junk_fill_and_the_pattern_style_match_the_producer() {
    let mut st = SEED0;
    let got: String = (0..12)
        .map(|_| (mulberry32_next(&mut st) >> 24) as u8)
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        got, "3ee5cfe44e6448530f03f1bc",
        "mulberry32 drifted between JS and Rust"
    );

    assert_eq!(win_pat(0x000), 0x00);
    assert_eq!(win_pat(0x020), 0x40);
    assert_eq!(win_pat(0x040), 0x00, "the style repeats every $40");
    assert_eq!(win_pat(0x041), 0x02);

    let ctx = Ctx {
        m: Member::K0,
        flag: 0,
        seed: SEED0,
        ..Default::default()
    };
    let mem = plant(&ctx);
    let mut st = SEED0;
    let fill: Vec<u8> = (0..WIN_N)
        .map(|_| (mulberry32_next(&mut st) >> 24) as u8)
        .collect();
    for a in [0x100usize, 0x300, 0x501, 0x7ff] {
        assert_eq!(mem.ram[a], fill[a], "junk byte ${a:04x}");
        assert_ne!(fill[a], win_pat(a), "the two fills must actually differ");
    }
    assert_eq!(
        mem.ram[0x11], ctx.x11,
        "the scalars are planted over the junk too"
    );
}

/// The code word is the only observable outcome, so its layout is the contract; a
/// field moving by two characters would silently mis-align every comparison above.
#[test]
fn code_word_layout_is_the_contract() {
    let rom = grid().raw;
    let ctx = hand(Member::K0);
    let word = code(Member::K0, &run(&ctx, plant(&ctx), &rom));
    assert_eq!(word.chars().count(), CODE_W);
    assert_eq!(&word[0..2], "00", "class k0");
    assert_eq!(&word[2..4], "01", "one instruction");
    assert_eq!(
        &word[10..14],
        "ae38",
        "back into the record-stream interpreter"
    );
    assert_eq!(
        &word[22..34],
        "ffffffffffff",
        "an unused store slot pads both its address and its value field"
    );
    assert_eq!(
        &word[34..],
        "|ffffffffffff",
        "the face field leads with a separator and then three empty slots"
    );
    assert_eq!(store_at(&word, 1), None);
    assert_eq!(store_at(&word, 2), None);
    assert!(stores_of(&word).is_empty());
    assert!(face_of(&word).is_empty());

    let six = Ctx {
        m: Member::K6,
        flag: FLAG_PAT | FLAG_STREAM,
        stream: [0x11, 0xa5, 0x22],
        ..Default::default()
    };
    let w6 = code(Member::K6, &run(&six, plant(&six), &rom));
    assert_eq!(field(&w6, "cls"), 2);
    assert_eq!(field(&w6, "ea1"), 0x44);
    assert_eq!(field(&w6, "dv1"), 0xa5);
    assert_eq!(
        field(&w6, "ea2"),
        0xffff,
        "dv has no sentinel; presence is ea's"
    );
    assert_eq!(field(&w6, "adv"), 2);
    assert_eq!(field(&w6, "xtgt"), 0xb139);
    assert_eq!(face_of(&w6), vec![0x44]);
    assert_eq!(stores_of(&w6), vec![Store { ea: 0x44, dv: 0xa5 }]);

    // Projecting a field out is what makes an irrelevance claim failable at all.
    let other = Ctx {
        stream: [0x11, 0x5a, 0x22],
        ..six
    };
    let w6b = code(Member::K6, &run(&other, plant(&other), &rom));
    assert_ne!(w6, w6b, "the two points must really differ");
    assert_eq!(code_key(&w6, &["dv1"]), code_key(&w6b, &["dv1"]));
    assert_ne!(code_key(&w6, &[]), code_key(&w6b, &[]));
    assert_eq!(code_key(&w6, &["adv"]), code_key(&w6, &["adv", "adv"]));
}

/// The live channel's own claim: replanting a real handler entry from three battle
/// tapes has to reproduce the reference machine, the producer's model, *and* the
/// collector's independent readings of the live machine.
#[test]
fn live_replay_reproduces_every_judged_handler_entry() {
    let g = grid();
    let l = live();
    let r = live_replay(&l, &g.raw);
    assert_eq!(r.rows, 1024);
    assert!(r.samples.is_empty(), "first divergences: {:?}", r.samples);
    assert_eq!(r.golden_model_bad, 0, "model vs the producer's word");
    assert_eq!(r.machine_bad, 0, "model vs the reference machine's word");
    assert_eq!(r.adv_bad, 0, "the advance byte handed to $B139");
    assert_eq!(r.xtgt_bad, 0, "where the member left control");
    assert_eq!(r.status_bad, 0, "exit status");
    assert_eq!(r.sp_bad, 0, "exit stack pointer");
    assert_eq!(r.cells_bad, 0, "$29:$2C read back on exit");
    assert_eq!(r.face_count_bad, 0, "the write face");
    assert_eq!(r.store_count_bad, 0, "the merged store count");
    assert_eq!(
        r.adv_static_bad, 0,
        "the literal is a third reading of the same fact"
    );
    assert_eq!(
        r.head_bad, 0,
        "the row head read out of the cartridge viewport"
    );
    assert_eq!(
        r.head_predicted, 1024,
        "every judged row has its head in the cartridge"
    );
    assert_eq!(
        r.cv_eff_ne_addr, 0,
        "the two planting calibres coincide on these tapes"
    );
    assert_eq!(r.merge_live, 0, "no live row needed a merge to agree");
    let want: BTreeMap<u8, usize> = [
        (0u8, 646usize),
        (5, 2),
        (6, 64),
        (12, 285),
        (13, 24),
        (15, 3),
    ]
    .into_iter()
    .collect();
    assert_eq!(r.per_k, want, "judged rows per table index");
    assert!(
        !r.per_k.contains_key(&14) && !r.per_k.contains_key(&16),
        "k14/k16 have no live witness; that is band coverage, not a refutation"
    );
}

/// The write face and the row head, read a second way: out of the shipped code words
/// and out of the shipped ROM viewport, instead of through the replay counters.
#[test]
fn the_live_write_face_and_row_head_have_independent_readings() {
    let g = grid();
    let l = live();
    let mut face_sites = 0usize;
    let mut store_slots = 0usize;
    let mut head_predicted = 0usize;
    for row in &l.rows {
        let what = format!("{} #{}", row.tape, row.seq);
        assert_eq!(
            face_of(&row.code).len(),
            row.obs.face,
            "{what}: the shipped face field and the observed count differ"
        );
        assert_eq!(
            stores_of(&row.mcode).len(),
            row.obs.stores,
            "{what}: the shipped store slots and the observed count differ"
        );
        assert_eq!(
            field(&row.code, "adv") as u8,
            row.obs.adv,
            "{what}: adv field vs obs"
        );
        assert_eq!(
            field(&row.code, "xtgt") as u16,
            row.obs.xtgt,
            "{what}: xtgt vs obs"
        );
        assert_eq!(
            field(&row.code, "status") as u8,
            row.obs.st,
            "{what}: status vs obs"
        );
        assert_eq!(
            field(&row.code, "sp") as u8,
            row.obs.sp,
            "{what}: sp vs obs"
        );
        face_sites += usize::from(row.obs.face > 0);
        store_slots += row.obs.stores;
        assert!(
            row.obs.saddr >= 0x8000,
            "{what}: a row whose stream pointer sat in RAM would make the row head a \
             planting input rather than a prediction, and this channel has no witness for that"
        );
        let pg: [u8; 4] = row
            .obs
            .pg
            .split(',')
            .map(|s| {
                s.parse::<u8>()
                    .unwrap_or_else(|e| panic!("{what}: obs.pg: {e}"))
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_else(|v: Vec<u8>| panic!("{what}: obs.pg has {} parts: {v:?}", v.len()));
        assert_eq!(
            g.raw.read(row.obs.saddr, &pg),
            row.obs.head,
            "{what}: the row head the model can read out of the viewport is not what the \
             collector saw at ($29),0"
        );
        head_predicted += 1;
    }
    assert_eq!(face_sites, 234, "sites that actually changed RAM");
    assert_eq!(l.sum.face_sites, 234, "the collector's own count");
    assert_eq!(store_slots, 378, "merged store slots over the whole band");
    assert_eq!(head_predicted, 1024);
    assert_eq!(l.sum.head_judged, 1024);
    assert_eq!(l.sum.head_bad, 0);
    assert_eq!(l.sum.head_skip_ram, 0, "no site fell into the RAM window");
    assert_eq!(l.sum.cv_addr_bad, 0);
    assert_eq!(
        l.sum.stack_page, 0,
        "no live row let an absolute index into the stack page"
    );
    assert_eq!(l.sum.machine_model_bad, 0);
}

/// `k0` is the terminator, so where it lands is the interesting part of the live
/// band: most returns go back *into* this window and keep running somebody else.
#[test]
fn k0_live_returns_to_three_places_and_mostly_back_into_the_window() {
    let l = live();
    let mut counts: BTreeMap<u16, usize> = BTreeMap::new();
    for row in l.rows.iter().filter(|r| r.m == Member::K0) {
        *counts.entry(field(&row.mcode, "xtgt") as u16).or_insert(0) += 1;
    }
    assert_eq!(
        counts,
        [(0xae38u16, 311usize), (0xafea, 51), (0xb12c, 284)]
            .into_iter()
            .collect::<BTreeMap<_, _>>(),
        "the return targets moved"
    );
    assert_eq!(counts.values().sum::<usize>(), 646);
    let inside: usize = counts
        .iter()
        .filter(|(a, _)| **a >= FAM_LO && **a < ADVANCE)
        .map(|(_, n)| n)
        .sum();
    assert_eq!(
        inside, 335,
        "returns that fall back into the handler window"
    );
    assert_eq!(l.sum.k0_in_window, 335, "the collector's own count");
    assert_eq!(inside + counts[&0xae38], 646);
    let per_k = |k: u8| -> (usize, usize) {
        l.sum
            .per_k
            .iter()
            .find(|(got, _, _)| *got == k)
            .map_or((0, 0), |(_, e, j)| (*e, *j))
    };
    assert_eq!(
        per_k(0),
        (646, 646),
        "the rts-into-the-window rows are still judged"
    );
    assert_eq!(
        per_k(12),
        (287, 285),
        "two k12 stations fell into an interrupt"
    );
    assert_eq!(per_k(5), (2, 2));
    assert_eq!(per_k(15), (3, 3));
}

/// The three bands, and the accounting that keeps a skipped station from being
/// silently read as a refutation.
#[test]
fn live_bands_are_three_tapes_with_their_own_accounting() {
    let l = live();
    assert_eq!(
        l.src_tapes,
        vec!["tape_advL4", "tape_play_l12", "tape_2p"],
        "the live channel replays exactly the three battle tapes"
    );
    assert_eq!(l.at_tape, "tapes/dd2_advtail_live_v1.jsonl");
    assert_eq!(
        l.at_schema, "dd2-advtail-live/v1",
        "the tenth channel is the cross-check"
    );
    let want = [
        ("tape_advL4", 11_200, 109, 109, 109, 0),
        ("tape_play_l12", 13_200, 283, 283, 281, 2),
        ("tape_2p", 11_000, 634, 634, 634, 0),
    ];
    let got: Vec<(&str, usize, usize, usize, usize, usize)> = l
        .bands
        .iter()
        .map(|b| {
            (
                b.name.as_str(),
                b.frames,
                b.entries,
                b.exits,
                b.judged,
                b.skip_int,
            )
        })
        .collect();
    assert_eq!(got, want.to_vec());
    assert!(l.bands.iter().all(|b| b.machine_model_bad == 0));
    assert!(l
        .bands
        .iter()
        .all(|b| b.skip_dec == 0 && b.skip_mid == 0 && b.skip_conflict == 0));
    let per_tape: BTreeMap<&str, usize> = l
        .bands
        .iter()
        .map(|b| (b.name.as_str(), b.judged))
        .collect();
    let mut rows: BTreeMap<&str, usize> = BTreeMap::new();
    for row in &l.rows {
        *rows.entry(row.tape.as_str()).or_insert(0) += 1;
    }
    assert_eq!(
        rows, per_tape,
        "the shipped rows must match the band accounting"
    );
    assert_eq!(l.sum.site, 1026, "stations seen");
    assert_eq!(l.sum.judged, 1024);
    assert_eq!(
        l.sum.skip_int, 2,
        "interrupted stations are excluded, not failed"
    );
    assert_eq!(l.rows.len(), l.sum.judged);
    assert_eq!(l.sum.skip_dec, 0);
    assert_eq!(l.sum.skip_mid, 0);
    assert_eq!(l.sum.skip_conflict, 0);
    assert_eq!(
        l.sum.cross_station, 380,
        "jmp stations paired against the tenth channel"
    );
    assert_eq!(l.sum.cross_station_bad, 0);
    assert_eq!(l.sum.cross_station_miss, 0);
    assert_eq!(
        l.sum.same_escape, 144,
        "the write-value-equals-old-value exemption"
    );
}

/// Both files describe the same eight handlers; if either drifted, the cross-channel
/// gate would be scoring two different batches against each other.
#[test]
fn the_two_channels_describe_the_same_eight_handlers() {
    let g = grid();
    let l = live();
    assert_eq!(l.units.len(), g.units.len());
    for u in &l.units {
        let mine =
            g.units.iter().find(|x| x.m == u.m).unwrap_or_else(|| {
                panic!("k{} is in the live head but not the grid head", u.m.k())
            });
        assert_eq!(u.entry, mine.entry, "k{}: entry", u.m.k());
        assert_eq!(
            u.adv_static,
            mine.adv_static,
            "k{}: advance literal",
            u.m.k()
        );
        assert_eq!(u.exit, mine.adv_site, "k{}: the jmp station", u.m.k());
    }
    assert_eq!(l.units.iter().filter(|u| u.exit.is_none()).count(), 1);
    assert_eq!(
        l.units.iter().find(|u| u.exit.is_none()).map(|u| u.m),
        Some(Member::K0)
    );
    assert_eq!(
        l.units.iter().map(|u| u.m.k()).collect::<Vec<_>>(),
        vec![0, 5, 6, 12, 13, 14, 15, 16]
    );
}

/// The goldens register what they do **not** prove, and this crate's own sources keep
/// the same disclaimer. A clean replay must never be allowed to imply more than these
/// lists allow.
#[test]
fn the_batch_still_refuses_every_unproven_claim() {
    let g = grid();
    let l = live();
    let refused = g.consts.not_judged.join("\n");
    for want in [
        "handler", "$43,x", "$030F,x", "jsr", "$B139", "D=1", "$AEEB",
    ] {
        assert!(
            refused.contains(want),
            "the grid's notJudged list no longer refuses {want:?}: {refused}"
        );
    }
    assert_eq!(g.consts.not_judged.len(), 7);
    assert_eq!(
        l.not_judged, g.consts.not_judged,
        "both files refuse the same seven"
    );
    let live_refused = l.not_judged_live.join("\n");
    for want in ["k14/k16", "($29)", "$AE66"] {
        assert!(
            live_refused.contains(want),
            "the live head no longer refuses {want:?}: {live_refused}"
        );
    }
    assert_eq!(l.not_judged_live.len(), 4);
    assert_eq!(
        l.skip_calibers.len(),
        5,
        "five counting calibers, each one a refusal"
    );
    let calibers = l.skip_calibers.join("\n");
    for want in ["int>0", "D=1", "($29)"] {
        assert!(calibers.contains(want), "the skip calibers lost {want:?}");
    }
    for (file, text) in [
        (
            "src/rowhandler.rs",
            include_str!("../src/rowhandler.rs").to_string(),
        ),
        (
            "src/rowhandler_grid.rs",
            include_str!("../src/rowhandler_grid.rs").to_string(),
        ),
        (
            "tests/rowhandler_grid.rs",
            include_str!("rowhandler_grid.rs").to_string(),
        ),
    ] {
        assert!(
            text.contains("No `R-*` name appears in this file"),
            "{file} lost the disclaimer that keeps this channel out of the game rules"
        );
        let named = format!("{}:", "R-MOVE-2");
        assert!(
            !text.contains(named.as_str()),
            "{file} appears to name a rule that this batch has not established"
        );
    }
}

#[test]
#[should_panic(expected = "not one of this batch's eight members")]
fn the_arithmetic_family_is_not_folded_onto_the_terminator() {
    let _ = Member::from_k(1);
}

#[test]
#[should_panic(expected = "not one of this batch's eight members")]
fn the_nested_dispatch_family_is_refused_too() {
    let _ = double_dragon_ii::rowhandler_grid::member_of_k(7);
}

#[test]
#[should_panic(expected = "not one of k0/k5/k6/k12/k13/k14/k15/k16")]
fn an_unknown_class_number_is_refused() {
    let _ = Member::from_cls(8);
}

#[test]
#[should_panic(expected = "outside the committed viewport")]
fn a_window_mapping_outside_the_shipped_viewport_is_refused() {
    Rom::new(vec![0u8; 0x8000]).read(0x8000, &[9, 5, 14, 15]);
}

#[test]
#[should_panic(expected = "neither the RAM window nor the cartridge viewport")]
fn a_stream_pointer_between_the_two_apertures_is_refused() {
    let ctx = Ctx {
        m: Member::K6,
        p2a: 0x10,
        ..Default::default()
    };
    let rom = Rom::new(vec![0u8; 0x8000]);
    let _ = run(&ctx, plant(&ctx), &rom);
}

#[test]
#[should_panic(expected = "not inside the planted window")]
fn a_stream_pointer_at_the_window_edge_cannot_hold_its_three_bytes() {
    let ctx = Ctx {
        m: Member::K6,
        flag: FLAG_STREAM,
        p29: 0xff,
        p2a: 0x07,
        ..Default::default()
    };
    let _ = plant(&ctx);
}

#[test]
#[should_panic(expected = "no code field")]
fn an_unknown_code_field_name_is_refused() {
    let _ = code_field("advances");
}

#[test]
#[should_panic(expected = "must pad its value field too")]
fn an_empty_store_slot_that_forgets_its_value_pad_is_refused() {
    // cls/steps/status/sp/adv/xtgt/p29..p2c is 34 characters; then ea1 = ffff with a
    // *populated* value field, which the contract forbids.
    let prefix = "0001b0fdaeae3800000000";
    assert_eq!(
        prefix.chars().count(),
        22,
        "everything up to and including $2C"
    );
    let word = prefix.to_string() + "ffff" + "00" + "ffff" + "ff" + "|ffffffffffff";
    assert_eq!(word.chars().count(), CODE_W);
    let _ = store_at(&word, 1);
}

/// The producer's sentinel discipline, exercised on a real token: an unplanted cell
/// must never silently become a planted one.
#[test]
#[should_panic(expected = "but the cells bit is clear")]
fn a_cell_value_without_its_cells_bit_is_refused() {
    let g = grid();
    let l = layer(&g, "K0-ADV");
    let (i, token) = l
        .inp
        .iter()
        .enumerate()
        .find(|(_, token)| {
            let flag = u8::from_str_radix(&token[34..36], 16).expect("flag field");
            flag & FLAG_CELLS == 0
        })
        .expect("K0-ADV has no point without the cells bit");
    // cv0 is the tenth-plus-one field: 40 characters in (2 hex characters per byte).
    let mut chars: Vec<char> = token.chars().collect();
    assert_eq!(&token[60..62], "00", "s2 follows the ten cells");
    chars[40] = 'f';
    chars[41] = 'f';
    let packed: String = chars.into_iter().collect();
    let _ = decode_inp(&packed, &format!("K0-ADV #{i} mutated"));
}

#[test]
#[should_panic(expected = "inp length")]
fn a_packed_token_with_a_trailing_field_is_refused() {
    let g = grid();
    let mut token = layer(&g, "K0-ADV").inp[0].clone();
    token.push_str("00");
    let _ = decode_inp(&token, "K0-ADV #0 plus a byte");
}

#[test]
#[should_panic(expected = "window mapping")]
fn a_point_under_another_window_mapping_cannot_be_replayed() {
    let g = grid();
    let token = layer(&g, "K0-ADV").inp[0].clone();
    assert_eq!(
        &token[66..],
        "04050e0f",
        "the committed viewport is banks 4/5/14/15"
    );
    let mutated = format!("{}09050e0f", &token[..66]);
    let _ = decode_inp(&mutated, "K0-ADV #0 remapped");
}

#[test]
#[should_panic(expected = "not one of this batch's eight members")]
fn a_packed_point_for_an_unmodelled_table_entry_is_refused() {
    let g = grid();
    let token = layer(&g, "K0-ADV").inp[0].clone();
    let mutated = format!("01{}", &token[2..]);
    let _ = decode_inp(&mutated, "K0-ADV #0 as k1");
}
