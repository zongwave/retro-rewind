//! Machine-level law of the record-stream advance tail `$B139` and the two flag
//! stubs behind it — the tenth channel — against the `dd2-advtail-grid/v1`
//! golden (1,510 stratified points) and the `dd2-advtail-live/v1` replay of the
//! three real call tapes (1,695 hops, 552 stub entries).
//!
//! **No `R-*` name appears in this file, and none should be added.** The tail is
//! record-stream plumbing: which entity a record row names, who chooses the
//! advance value, and why a handler ever *branches* into `$B149` instead of
//! falling through to it are all unevidenced. Nothing pinned here may be quoted
//! as a game rule, and nothing here reaches [`double_dragon_ii::Game::tick`].
//!
//! The evidence split, which no test below may blur:
//! * **JS owns attribution** — that a given hop's `A` came from site `ph$0b093`
//!   rather than from the stream, that a stub entry came from one of the three
//!   branch stations, that the reference machine and the producer's model agree
//!   point by point. Those are the `[Q1]`/`[Q6]`/`G0`/`G15` observations in
//!   `workshop/tools/advtail.js` and `advtail_grid.js`.
//! * **this crate owns the rule given a context** — "plant this window, enter
//!   `$B139` with this `A`, and the hop leaves these four cells, dispatches
//!   *here*, and exits with these flags". A clean replay here is a statement
//!   about machine behaviour over the swept domain; it is **not** evidence that
//!   this crate can reproduce walking or sliding, which would need the dispatch
//!   timing (R-MOVE-2, not named) and the parameter lifecycle.
//!
//! Producer and contract: `workshop/tools/advtail.js`,
//! `workshop/tools/advtail_grid.js`, `specs/gamediff/README.md`
//! (dd2-advtail-grid/v1), evidence `workshop/evidence/p5c12_advtail_grid.md`.

use double_dragon_ii::advtail::{
    self, advance, code, code_width, plant, run, stack_slot, win_pat, Ctx, Rom, Unit, DISP,
    SITE_COUNT, SITE_IMM, SITE_STREAM, SP0, ST1, ST1_HI, ST2, ST2_HI, STATUS0, TAIL, TAIL_HI, TBL,
    TBL_N,
};
use double_dragon_ii::advtail_grid::{
    code_field, decode_inp, default_advtail_grid_path, default_advtail_live_path, live_replay,
    read_advtail_grid, read_advtail_live, replay, Consts, Grid, Layer, Live, PG_IDENTITY,
};
use double_dragon_ii::postgate::mulberry32_next;
use std::collections::BTreeSet;

fn grid() -> Grid {
    read_advtail_grid(default_advtail_grid_path())
}
fn live() -> Live {
    read_advtail_live(default_advtail_live_path())
}
fn layer<'a>(g: &'a Grid, id: &str) -> &'a Layer {
    g.layers
        .iter()
        .find(|l| l.id == id)
        .unwrap_or_else(|| panic!("no layer {id}"))
}
/// One field of a golden code word, by name.
fn field(u: Unit, code: &str, name: &str) -> u32 {
    let (off, w) = code_field(u, name);
    u32::from_str_radix(&code[off..off + w], 16).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Golden-shape guard. If the file stops carrying what the contract declares,
/// every test below would quietly compare less than it claims to.
#[test]
fn golden_describes_itself() {
    let g = grid();
    assert_eq!(g.rom_md5.len(), 32, "rom_md5 is an md5, not an image");
    // The two files must describe the same cartridge, or the live replay would
    // be scoring the model against a ROM the tapes never ran.
    let l = live();
    assert_eq!(g.rom_md5, l.rom_md5, "grid and live disagree on the ROM");
    assert_eq!(
        g.raw.bytes.len(),
        0x8000,
        "the raw viewport is $8000..$FFFF"
    );
    assert_eq!(
        g.raw.read(TBL, &Default::default()),
        0x9d,
        "$AE79 is the table's first low byte"
    );

    // Station shapes.
    assert_eq!(g.units[0], (Unit::Hop, TAIL, 16));
    assert_eq!(g.units[1], (Unit::St1, ST1, 2));
    assert_eq!(g.units[2], (Unit::St2, ST2, 2));
    assert_eq!(TAIL_HI, ST1, "the tail's exclusive end is the clc stub");
    assert_eq!(ST1_HI, ST2);
    assert_eq!(ST2_HI, 0xb14b);
    assert_eq!(DISP, 0xae66);
    assert_eq!((g.tbl, g.tbl_n), (TBL, TBL_N));
    assert_eq!(
        g.fullpath
            .iter()
            .map(|(u, p)| (*u, p.chars().count()))
            .collect::<Vec<_>>(),
        vec![(Unit::Hop, 16), (Unit::St1, 2), (Unit::St2, 2)],
        "the node table is the crate's instruction sequence, not a copy that drifted"
    );

    // Static entry census: 20 literal sites, and the split that says *where* the
    // advance value comes from.
    assert_eq!(g.sites.len(), SITE_COUNT);
    assert_eq!(g.sites.iter().filter(|s| s.kind == "imm").count(), SITE_IMM);
    assert_eq!(
        g.sites.iter().filter(|s| s.kind == "stream").count(),
        SITE_STREAM
    );
    assert_eq!(SITE_COUNT, SITE_IMM + SITE_STREAM);
    assert!(
        g.sites.iter().all(|s| s.mn == "jmp"),
        "the census accepted a mnemonic that is not jmp"
    );
    for s in g.sites.iter().filter(|s| s.kind == "imm") {
        assert!(
            s.imm.is_some(),
            "imm site ${:04x} carries no immediate",
            s.site
        );
    }

    // The producer's own bookkeeping, quoted rather than trusted.
    assert_eq!(g.grid_gates_total, 13, "the grid gate set changed shape");
    assert_eq!(g.grid_gates_pass, 13, "a grid gate failed: {:?}", g.gates);
    assert_eq!(
        g.gates.len(),
        g.grid_gates_total,
        "gate rows vs head.gates.names"
    );
    let names: BTreeSet<&str> = g.gates.iter().map(|x| x.name.as_str()).collect();
    for n in [
        "G0-static",
        "G1-machine-coverage",
        "G2-machine-vs-model",
        "G3-advance-law",
        "G4-head-bit7",
        "G5-out-of-table",
        "G6-read-set-closure",
        "G7-write-face",
        "G8-table-endianness",
        "G9-alias-selfread",
        "G10-stub-carry",
        "G11-exit-status",
        "G16-stub-entry-sites",
    ] {
        assert!(names.contains(n), "grid golden lost gate {n}");
    }
    let names: BTreeSet<&str> = l.gates.iter().map(|x| x.name.as_str()).collect();
    for n in [
        "G12-live-machine-vs-model",
        "G13-live-observed",
        "G14-live-stub-entry-closure",
        "G15-live-site-coverage",
        "G17-live-stub-replay",
    ] {
        assert!(names.contains(n), "live golden lost gate {n}");
    }
    assert!(g.gates.iter().all(|x| x.ok), "a grid gate row is not ok");
    assert!(l.gates.iter().all(|x| x.ok), "a live gate row is not ok");

    // Layer bookkeeping, pinned as a table so a layer being dropped is loud.
    let want = [
        ("H-ADV", 256),
        ("H-PRELO", 256),
        ("H-CROSS", 48),
        ("H-PREHI", 23),
        ("H-WRAP", 13),
        ("H-HEAD", 128),
        ("H-HEADHI", 128),
        ("H-2D", 256),
        ("H-OVL", 18),
        ("H-ALIAS", 16),
        ("H-UNREL", 128),
        ("H-STACK", 128),
        ("H-STATUS", 16),
        ("S1-STATUS", 48),
        ("S2-STATUS", 48),
    ];
    assert_eq!(
        g.layers
            .iter()
            .map(|x| (x.id.as_str(), x.n))
            .collect::<Vec<_>>(),
        want.to_vec()
    );
    assert_eq!(want.iter().map(|(_, n)| n).sum::<usize>(), 1_510);

    // Constants the reader is allowed to reuse only if the golden repeats them.
    assert_eq!(
        g.consts,
        Consts {
            status0: STATUS0,
            sp0: SP0,
            seed0: advtail::SEED0,
            pg: PG_IDENTITY,
        }
    );
    assert_eq!(
        advtail::SEED0,
        6_221_067,
        "the seed is a cross-language constant"
    );
}

/// Every point, both files, end to end: the model in `advtail` reproduces the
/// whole observable outcome, and nothing is skipped on the way.
#[test]
fn grid_replays_clean_and_live_replays_clean() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(r.points, 1_510, "not every point was replayed");
    assert_eq!(r.bad, 0, "model vs golden: {:?}", r.samples);
    // The machine executed a full node path on every point of every layer.
    assert_eq!(r.law.path_full, 1_510);
    assert_eq!(r.law.path_bad, 0);

    let l = live();
    let lr = live_replay(&l, &g.raw);
    assert_eq!(lr.rows, 1_695);
    assert_eq!(lr.stub_rows, 552);
    for (name, n) in [
        ("golden vs model", lr.golden_model_bad),
        ("machine vs model", lr.machine_bad),
        ("post pointer", lr.post_bad),
        ("dispatch target", lr.disp_bad),
        ("exit status", lr.status_bad),
        ("steps", lr.steps_bad),
        ("row head byte", lr.head_bad),
        ("stub golden vs model", lr.stub_golden_model_bad),
        ("stub machine vs model", lr.stub_machine_bad),
        ("stub rts exit", lr.stub_exit_bad),
        ("stub exit carry", lr.stub_carry_bad),
    ] {
        assert_eq!(
            n, 0,
            "live replay: {name} diverged; samples {:?}",
            lr.samples
        );
    }
    assert!(lr.samples.is_empty());
}

/// The advance law, on its own numbers, with witnesses — a counter that never
/// fires proves nothing, so each direction is counted separately.
#[test]
fn advance_law_holds_with_witnesses_in_both_directions() {
    let r = replay(&grid());
    let law = &r.law;
    assert_eq!(law.adv_bad, 0);
    assert_eq!(
        law.adv_points, 1_414,
        "every hop point, both cross directions"
    );
    assert_eq!(law.cross + law.noncross, law.adv_points);
    assert_eq!(law.cross, 225, "page-cross witness count moved");
    assert_eq!(law.noncross, 1189, "same-page witness count moved");
    assert_eq!(law.wrap, 5, "the 16-bit overflow band lost its witnesses");
    assert!(law.wrap > 0, "without these, \"no clamping\" is untested");

    // Scope note, not a mismatch: the producer's G3 note says "判定 1398、跨页
    // 224、不跨页 1174", and its loop literally skips `H-ALIAS` — there the head
    // byte is planted onto `$29`/`$2A` itself, so the *token's* `p29` is not what
    // the machine adds to. This counter reads the pointer out of the planted
    // window instead, so it can judge those points too and does: 16 more points,
    // 1 of them a page cross, all of them holding. The two scopes reconcile point
    // by point rather than one of them being wrong.
    let gg = grid();
    let al = layer(&gg, "H-ALIAS");
    let mut cross = 0;
    for inp in &al.inp {
        let ctx = decode_inp(inp, "H-ALIAS");
        let (mem, _ov) = plant(&ctx);
        let (_, _, c, _) = advance(ctx.a, mem.ram[0x29], mem.ram[0x2a]);
        cross += usize::from(c);
    }
    assert_eq!(al.n, 16, "H-ALIAS is the layer G3 leaves out");
    assert_eq!(cross, 1);
    assert_eq!(
        law.cross - cross,
        224,
        "G3's cross count is this minus H-ALIAS"
    );
    assert_eq!(
        law.noncross - (al.n - cross),
        1_174,
        "the same for same-page"
    );
    assert_eq!(
        law.adv_points - al.n,
        1_398,
        "and the point count agrees too"
    );
}

/// Hand-computed boundary table for the advance law, written out rather than
/// read off the model — the model and this table agreeing is the assertion.
#[test]
fn advance_boundaries_are_hand_computed() {
    // adv, pre, expected post, cross?, wrap?
    let cases: [(u8, u16, u16, bool, bool); 8] = [
        (0x00, 0x0480, 0x0480, false, false), // adv 0 is the identity
        (0x01, 0x0480, 0x0481, false, false),
        (0x80, 0x0480, 0x0500, true, false), // low byte carries once
        (0xff, 0x0480, 0x057f, true, false),
        (0x01, 0x04ff, 0x0500, true, false), // the cheapest page cross
        (0xff, 0x04ff, 0x05fe, true, false),
        (0x01, 0xffff, 0x0000, true, true), // wraps: no clamp anywhere
        (0xff, 0xffff, 0x00fe, true, true), // both bytes wrap, independently
    ];
    for (a, pre, want, cross, wrap) in cases {
        let (lo, hi, c, w) = advance(a, pre as u8, (pre >> 8) as u8);
        let got = u16::from(lo) | (u16::from(hi) << 8);
        assert_eq!(got, want, "adv {a:02x} + {pre:04x}");
        assert_eq!(
            (c, w),
            (cross, wrap),
            "adv {a:02x} + {pre:04x} witness flags"
        );
    }
    // The high byte takes *only* the low byte's carry: entry C is irrelevant, so
    // a pre with the high byte at $FF and any carry must not clamp or saturate.
    let (lo, hi, _, wrap) = advance(0x02, 0xfe, 0xff);
    assert_eq!((lo, hi), (0x00, 0x00));
    assert!(wrap);
}

/// Bit 7 of the row head byte survives nowhere except as the carry the `ASL`
/// leaves behind — and the 128 `H-HEAD`/`H-HEADHI` pairs are what make that a
/// measured statement instead of a reading of the disassembly.
#[test]
fn head_bit7_only_survives_as_the_carry() {
    let r = replay(&grid());
    assert_eq!(r.law.bit7_bad, 0);
    assert_eq!(
        r.law.bit7_points, 1_414,
        "not every hop was checked for bit 7"
    );

    let g = grid();
    let a = layer(&g, "H-HEAD");
    let b = layer(&g, "H-HEADHI");
    assert_eq!(a.n, 128);
    assert_eq!(b.n, 128);
    let mut pairs = 0;
    let mut bad = 0;
    let mut carry_pairs = 0;
    for i in 0..a.n {
        let ha = field(Unit::Hop, &a.codes[i], "head") as u8;
        let hb = field(Unit::Hop, &b.codes[i], "head") as u8;
        assert_eq!(
            hb,
            ha | 0x80,
            "pair {i} is not the same head with bit 7 set"
        );
        // Same everything except the head byte and the carry it leaves.
        let norm = |c: &str| -> String {
            let mut s = c.to_string();
            let st = u8::from_str_radix(&c[4..6], 16).expect("status");
            s.replace_range(4..6, &format!("{:02x}", st & 0xfe));
            s.replace_range(
                code_field(Unit::Hop, "head").0..code_field(Unit::Hop, "head").0 + 2,
                "00",
            );
            s
        };
        pairs += 1;
        bad += usize::from(norm(&a.codes[i]) != norm(&b.codes[i]));
        // And the carry itself is exactly bit 7, on both sides.
        for c in [&a.codes[i], &b.codes[i]] {
            let st = field(Unit::Hop, c, "status") as u8;
            let head = field(Unit::Hop, c, "head") as u8;
            carry_pairs += 1;
            assert_eq!(st & 1 != 0, head & 0x80 != 0, "carry != bit 7 in {c}");
        }
    }
    assert_eq!((pairs, bad), (128, 0));
    assert_eq!(carry_pairs, 256);
}

/// The re-dispatch index is `(head << 1) & $FF` into the 18-entry little-endian
/// table at `$AE79`. Recomputed straight from `raw`, without going through the
/// model at all — which is the point: this is the check that would have caught a
/// `<< 2` in the index arithmetic, the scaling correction the forensic line recorded
/// for the **page-6** dispatch family (`$80ad`/`$80b0`/`$80b9`, table base `$80ca`;
/// P5b9, restated with pages by P5b68 §2b — page 12 has a same-shaped dispatching
/// bridge at base `$80a4` whose relation to page 6 is deliberately not decided, so a
/// citation without a page is not a citation).
#[test]
fn index_is_two_times_the_head_and_the_table_is_little_endian() {
    let g = grid();
    let mut judged = 0;
    let mut bad = 0;
    let mut in_table = 0;
    let mut wild = 0;
    let mut endianness = 0;
    for l in &g.layers {
        for i in 0..l.n {
            let ctx = decode_inp(&l.inp[i], &l.id);
            if ctx.u != Unit::Hop || ctx.ovl.is_some() || ctx.entry_decimal() {
                continue;
            }
            let c = &l.codes[i];
            let head = field(Unit::Hop, c, "head") as u8;
            let y = head.wrapping_mul(2); // one ASL, folded into 8-bit Y
            let at = TBL.wrapping_add(u16::from(y));
            let lo = g.raw.read(at, &Default::default());
            let hi = g.raw.read(at.wrapping_add(1), &Default::default());
            judged += 1;
            bad += usize::from(
                field(Unit::Hop, c, "tlo") != u32::from(lo)
                    || field(Unit::Hop, c, "thi") != u32::from(hi),
            );
            // The dispatch target is those two bytes read back little endian.
            let disp = field(Unit::Hop, c, "disp") as u16;
            bad += usize::from(disp != u16::from(lo) | (u16::from(hi) << 8));
            in_table += usize::from(head < TBL_N);
            wild += usize::from(head >= TBL_N);
            if head == 0 {
                endianness += 1;
                assert_eq!(
                    field(Unit::Hop, c, "disp"),
                    0xae9d,
                    "entry 0 of the real table is $AE9D, which only a little-endian read gives"
                );
            }
        }
    }
    assert_eq!(
        bad, 0,
        "index scaling or endianness moved ({judged} points)"
    );
    assert!(judged > 1_000, "the recomputation barely ran: {judged}");
    assert_eq!(
        wild, 873,
        "off-table heads are the grid's band, not the tapes'"
    );
    assert!(in_table > 0 && wild > 0, "both bands need witnesses");
    assert!(endianness > 0);
}

/// Overlay points: a layer that rewrites one table entry and shows the hop
/// dispatching through it. 18 points, one per real entry.
#[test]
fn overlay_points_cover_all_eighteen_entries() {
    let g = grid();
    let l = layer(&g, "H-OVL");
    assert_eq!(l.u, Unit::Hop);
    let mut idx = BTreeSet::new();
    let mut bad = 0;
    for i in 0..l.n {
        let ctx = decode_inp(&l.inp[i], "H-OVL");
        let (oi, lo, hi) = ctx.ovl.expect("H-OVL plants an overlay");
        idx.insert(oi);
        let want = u16::from(lo) | (u16::from(hi) << 8);
        bad += usize::from(field(Unit::Hop, &l.codes[i], "disp") != u32::from(want));
    }
    assert_eq!(bad, 0);
    assert_eq!(idx.len(), usize::from(TBL_N), "not every entry was covered");
    assert_eq!(idx.iter().min(), Some(&0));
    assert_eq!(idx.iter().max(), Some(&(TBL_N - 1)));
    // The reader's own count, independent of this loop.
    assert_eq!(replay(&g).law.ovl_bad, 0);
}

/// The read set and the write face, re-derived per point.
#[test]
fn write_face_stays_inside_the_declared_cells() {
    let r = replay(&grid());
    assert_eq!(r.law.face_bad, 0, "a point wrote outside $29..$2C");

    // Stubs write nothing at all: their face field is four absent slots. Note the
    // declared `face` field starts at the `|` separator, as `head.enc.codeFields`
    // says, hence the +1 here and in the reader.
    let g = grid();
    for id in ["S1-STATUS", "S2-STATUS"] {
        let l = layer(&g, id);
        let (off, w) = code_field(l.u, "face");
        assert_eq!(
            &l.codes[0][off..off + 1],
            "|",
            "the face field starts at the separator"
        );
        for c in &l.codes {
            assert_eq!(
                &c[off + 1..off + w],
                "ffffffffffffffff",
                "{id} wrote something: {c}"
            );
        }
    }

    // Read closure, from the points rather than from the gate note: a hop reads
    // the junk stream only as the row head, so 128 different streams under one
    // pointer must give one outcome.
    let l = layer(&g, "H-UNREL");
    assert_eq!(l.n, 128);
    let kinds: BTreeSet<&str> = l.codes.iter().map(|c| c.as_str()).collect();
    assert_eq!(kinds.len(), 1, "the junk stream leaked into the outcome");
    // Same for the stack: 128 different (sp, stack) settings differ in the sp
    // field and in nothing else a hop can observe.
    let l = layer(&g, "H-STACK");
    assert_eq!(l.n, 128);
    let (spo, spw) = code_field(Unit::Hop, "sp");
    let kinds: BTreeSet<String> = l
        .codes
        .iter()
        .map(|c| {
            let mut s = c[..spo].to_string();
            s.push_str(&c[spo + spw..]);
            s
        })
        .collect();
    assert_eq!(kinds.len(), 1, "the stack contents leaked into the hop");
    let sps: BTreeSet<&str> = l.codes.iter().map(|c| &c[spo..spo + spw]).collect();
    assert!(
        sps.len() > 1,
        "H-STACK stopped sweeping sp, so this proves nothing"
    );
}

/// The write-after-read aliases: when the pointer comes back onto `$29`/`$2A`,
/// the hop reads the byte it has just written.
#[test]
fn pointer_aliased_onto_its_own_cells_reads_the_new_byte() {
    let r = replay(&grid());
    assert_eq!(r.law.alias_bad, 0);
    assert_eq!(r.law.alias_lo, 3, "self-referential $29 witnesses");
    assert_eq!(r.law.alias_hi, 4, "self-referential $2A witnesses");
    // The producer's G9 note counts "普通 9" inside H-ALIAS only; this counter
    // runs over every hop point, which is why it is 1,407 rather than 9.
    assert_eq!(r.law.alias_other, 1_407);
    assert_eq!(
        r.law.alias_lo + r.law.alias_hi + r.law.alias_other,
        r.law.adv_points
    );

    let g = grid();
    let l = layer(&g, "H-ALIAS");
    let self_lo = l.tags.iter().filter(|t| t.as_str() == ":p0029a00").count();
    assert!(self_lo > 0, "H-ALIAS lost its tagged $29 points");
    // Tags are documentation, never an input: the point above must actually read
    // back the byte the model just wrote at $29, whichever way the tag reads.
    for i in 0..l.n {
        let ctx = decode_inp(&l.inp[i], "H-ALIAS");
        let (mem, _ov) = plant(&ctx);
        let (lo, _, _, _) = advance(ctx.a, mem.ram[0x29], mem.ram[0x2a]);
        if ctx.haddr.is_none() && lo == 0x29 && ctx.p2a == Some(mem.ram[0x2a]) {
            assert_eq!(
                field(Unit::Hop, &l.codes[i], "head") as u8,
                lo,
                "tag {:?}: the hop read something other than its own write",
                l.tag(i)
            );
        }
    }
}

/// The two stubs: `clc`/`rts` and `sec`/`rts` are identical apart from the carry,
/// and the pair is swept 48 ways each.
#[test]
fn stubs_differ_only_in_the_carry_and_return_through_the_stack() {
    let r = replay(&grid());
    assert_eq!(r.law.stub_pairs, 96);
    assert_eq!(r.law.stub_bad, 0);

    let g = grid();
    let a = layer(&g, "S1-STATUS");
    let b = layer(&g, "S2-STATUS");
    assert_eq!((a.n, b.n), (48, 48));
    let (co, cw) = code_field(Unit::St1, "postTarget");
    assert_eq!((co, cw), (8, 4));
    let mut pairs = 0;
    for i in 0..a.n {
        let ca = &a.codes[i];
        let cb = &b.codes[i];
        let sa = field(Unit::St1, ca, "status") as u8;
        let sb = field(Unit::St2, cb, "status") as u8;
        assert_eq!(sa & 1, 0, "the clc stub left C set");
        assert_eq!(sb & 1, 1, "the sec stub left C clear");
        assert_eq!(
            sa & 0xfe,
            sb & 0xfe,
            "the stubs differ in more than C: {ca} / {cb}"
        );
        assert_eq!(
            &ca[co..co + cw],
            &cb[co..co + cw],
            "the two stubs popped to different places"
        );
        assert_eq!(field(Unit::St1, ca, "steps"), 2);
        assert_eq!(field(Unit::St1, ca, "sp"), field(Unit::St2, cb, "sp"));
        pairs += 1;
    }
    assert_eq!(pairs, 48);

    // And the return address itself: `rts` pops sp+1/sp+2 and leaves at popped+1.
    let ctx = Ctx {
        u: Unit::St2,
        sp: 0xfb,
        stk: Some([0x6d, 0xad]),
        ..Default::default()
    };
    let out = run(&ctx, &Rom::new(Vec::new()));
    assert_eq!(out.post_target, Some(0xad6e), "rts target");
    assert_eq!(out.sp, 0xfd, "rts leaves the stack pointer popped");
    assert_eq!(out.status & 1, 1);
    assert!(
        out.face.is_empty(),
        "a stub writes nothing, so face must be empty"
    );
    assert_eq!(stack_slot(0xfb, 1), 0x01fc);
    assert_eq!(stack_slot(0xff, 2), 0x0101, "the stack wraps at page one");
}

/// Entry `N/V/Z/C` never survive the hop (the last flag-setting instruction wins)
/// while `I/D/B/U` always do — on the grid *and* on the real tapes.
#[test]
fn exit_flags_recompute_nvzc_and_pass_the_rest_through() {
    const PASS: u8 = 0x3c; // I, D, B, U
    const RECOMPUTED: u8 = 0xc3; // N, V, Z, C
    let g = grid();
    let mut judged = 0;
    for l in &g.layers {
        for i in 0..l.n {
            let ctx = decode_inp(&l.inp[i], &l.id);
            if ctx.entry_decimal() {
                continue;
            }
            let exit = field(ctx.u, &l.codes[i], "status") as u8;
            assert_eq!(
                exit & PASS,
                ctx.st & PASS,
                "{} #{}: pass-through bits moved: entry {:02x} exit {exit:02x}",
                l.id,
                i,
                ctx.st
            );
            judged += 1;
        }
    }
    assert_eq!(judged, 1_510);

    // H-STATUS is the layer that sweeps the entry flags. Two things a reader has
    // to get right about it, both measured here rather than taken from its
    // `sweep` label ("入口 status 16 组合（C/Z/D/I 各两态）", which overstates
    // it — see the evidence's errata):
    // * 16 tokens carry only 8 distinct statuses, because one of the four swept
    //   terms re-sets bit 2 that `status0 = $24` already holds;
    // * the bits that really move are C, Z and **B**; D is never set anywhere in
    //   the grid, which is why the decimal refusal has no golden witness.
    // `N/V/Z/C` still come out identical over all 16, which is worth something
    // precisely because C and Z are among the swept bits.
    let l = layer(&g, "H-STATUS");
    let nvzc: BTreeSet<u8> = l
        .codes
        .iter()
        .map(|c| field(Unit::Hop, c, "status") as u8 & RECOMPUTED)
        .collect();
    assert_eq!(nvzc.len(), 1, "exit NVZC depended on the entry flags");
    let swept: BTreeSet<u8> = (0..l.n)
        .map(|i| decode_inp(&l.inp[i], "H-STATUS").st)
        .collect();
    assert_eq!(
        swept,
        [0x24u8, 0x25, 0x26, 0x27, 0x34, 0x35, 0x36, 0x37]
            .into_iter()
            .collect(),
        "the entry-flag layer moved"
    );
    let differing: u8 = swept.iter().fold(0, |acc, s| acc | (s ^ 0x24));
    assert_eq!(differing, 0x13, "only C, Z and B are swept");
    assert_eq!(
        g.layers
            .iter()
            .flat_map(|l| l.inp.iter())
            .filter(|t| decode_inp(t, "sweep").entry_decimal())
            .count(),
        0,
        "the grid has no decimal witness to lose"
    );

    // Real-machine witness: the tapes' own exit status also passes I/D/B/U
    // through from the entry status inside the same row.
    // Real-machine witnesses, and they are better ones than the grid's: on the
    // tapes 817 of 1,695 hops enter with C set and *every* one leaves with C
    // clear, `B`/`U` are set at both ends, and `D` is clear at both ends.
    let l = live();
    let mut rows = 0;
    let mut entry_carry = 0;
    let mut exit_carry = 0;
    let mut entries = BTreeSet::new();
    let mut exits = BTreeSet::new();
    for row in &l.rows {
        let ctx = decode_inp(&row.inp, "live row");
        assert_eq!(
            row.st & PASS,
            ctx.st & PASS,
            "{} #{}: the machine did not pass I/D/B/U through",
            row.tape,
            row.seq
        );
        assert!(!ctx.entry_decimal(), "a decimal live row appeared");
        entries.insert(ctx.st);
        exits.insert(row.st);
        entry_carry += usize::from(ctx.st & 1 != 0);
        exit_carry += usize::from(row.st & 1 != 0);
        rows += 1;
    }
    assert_eq!(rows, 1_695);
    assert_eq!(entries, [0x30u8, 0x31].into_iter().collect());
    assert_eq!(exits, [0xb0u8].into_iter().collect());
    assert_eq!(entry_carry, 817, "the live entry-carry witness count moved");
    assert_eq!(exit_carry, 0, "a live hop kept its entry carry");
}

/// The live bands: counts the reader arrives at on its own, pinned against the
/// head's bookkeeping so a silently truncated tape is caught.
#[test]
fn live_bands_are_complete_and_their_counters_have_witnesses() {
    let l = live();
    assert_eq!(l.rows.len(), 1_695);
    assert_eq!(l.stubs.len(), 552);
    assert_eq!(
        l.judged_per_tape(),
        vec![
            ("at_2p".to_string(), 972),
            ("at_advl4".to_string(), 207),
            ("at_p12".to_string(), 516)
        ]
    );
    let per_band: BTreeSet<(String, usize)> =
        l.bands.iter().map(|b| (b.name.clone(), b.judged)).collect();
    let per_rows: BTreeSet<(String, usize)> = l.judged_per_tape().into_iter().collect();
    assert_eq!(per_band, per_rows, "head.judged vs the rows themselves");

    // Every band: nothing was silently unplayable.
    for b in &l.bands {
        assert_eq!(b.skip_dec, 0, "{}: decimal points appeared", b.name);
        assert_eq!(b.skip_ram, 0, "{}: a post landed in the RAM window", b.name);
        assert_eq!(
            b.skip_mid, 0,
            "{}: a post landed between the windows",
            b.name
        );
        assert_eq!(b.skip_bank, 0, "{}: the span's code page moved", b.name);
        assert_eq!(
            b.h, b.t,
            "{}: a tail entry never reached the dispatch",
            b.name
        );
    }
    let pins = [
        ("at_advl4", 207usize, 3usize, 24usize),
        ("at_p12", 516, 3, 528),
        ("at_2p", 972, 0, 0),
    ];
    for (name, judged, skip_int, stub_judged) in pins {
        let b = l
            .bands
            .iter()
            .find(|b| b.name == name)
            .unwrap_or_else(|| panic!("no band {name}"));
        assert_eq!(
            (b.judged, b.skip_int, b.stub_judged),
            (judged, skip_int, stub_judged)
        );
        assert_eq!(b.judged + b.skip_int, b.t, "{name}: hops unaccounted");
    }

    // Head counters: pinned, plus the fact that each one has witnesses.
    assert_eq!(
        l.imm_bad, 0,
        "a site's immediate did not match the advance it fed"
    );
    assert_eq!(l.stub_exec, 552);
    assert_eq!(l.stub_seen.len(), 1);
    assert_eq!(
        l.stub_seen.get("st2"),
        Some(&552),
        "$B149 ran, $B147 did not"
    );
    assert!(
        !l.stub_seen.contains_key("st1"),
        "the clc stub was never entered"
    );
    assert_eq!(l.stub_from_bad, 0);
    assert_eq!(l.stub_from_rti, 1, "the one interrupt-boundary case moved");
    assert_eq!(l.head_bad, 0);
    assert_eq!(l.head_judged, 1_695);
    assert_eq!(
        l.head_judged,
        l.rows.len(),
        "every judged hop predicted its head"
    );
}

/// `0 literal sites` is a statement about the disassembly, not about
/// reachability: `$B149` has no `jsr`/`jmp` pointing at it and still ran 552
/// times, entered from exactly the three branch stations the grid census names.
/// `$B147` has none of either — which is recorded as a *dead-code candidate*
/// under this batch's observation band, not as dead code.
#[test]
fn stub_entries_close_over_the_census_and_the_tapes() {
    let g = grid();
    assert_eq!(g.stub_sites, 0, "a literal jsr/jmp to the stubs appeared");
    assert_eq!(g.stub_branch_b147, 0);
    assert_eq!(g.tail_branch, 0);
    assert_eq!(
        g.stub_branch,
        vec!["0b16c:beq", "0b17b:beq", "0b18a:bcc"],
        "the branch census into $B149 changed"
    );
    assert_eq!(g.gate_span, (0xb14b, 0xb210), "the proven gate span moved");
    for b in &g.stub_branch {
        let target = b.split(':').next().expect("station");
        let pc = u32::from_str_radix(target.trim_start_matches('0'), 16).expect("pc");
        assert!((0xb14b..0xb210).contains(&pc), "{b} is outside the gate");
    }

    let l = live();
    let proven: BTreeSet<&str> = ["ph$0b16c", "ph$0b17b", "ph$0b18a"].into_iter().collect();
    let mut froms = BTreeSet::new();
    let mut rti = 0;
    for row in &l.stubs {
        assert_eq!(
            row.u,
            Unit::St2,
            "the clc stub is expected to have no entries"
        );
        if row.from_ok == "rti" {
            rti += 1;
            // The one case the history cannot attribute to a branch: the
            // interrupt landed between the branch and the stub's first
            // instruction, so the step before the stub is the `rti` itself
            // (here at `ph$1ec26`) while the return address still points at the
            // stub entry. Program-flow attribution is unchanged, so it is
            // reported separately rather than folded into the branch stations.
            assert_eq!(row.from, "ph$1ec26", "the rti-boundary case moved");
            continue;
        }
        assert_eq!(
            row.from_ok, "beq->entry",
            "unexpected entry kind {}",
            row.from_ok
        );
        froms.insert(row.from.as_str());
        assert!(
            proven.contains(row.from.as_str()),
            "unattributed entry {}",
            row.from
        );
    }
    assert_eq!(rti, 1);
    // Which of the three the band actually showed, and that the fourth `from`
    // reading is the interrupt case and nothing else: `$0b18a` never entered a
    // stub on these tapes, so its branch simply was not taken there.
    assert_eq!(
        froms,
        ["ph$0b16c", "ph$0b17b"].into_iter().collect(),
        "the observed stub-entry stations moved"
    );
    // The stub's only planted input is the return address on the stack, so the
    // exit the model produces is a prediction of what the machine did next.
    let lr = live_replay(&l, &g.raw);
    assert_eq!(lr.stub_rows, 552);
    assert_eq!(lr.stub_exit_bad, 0);
    assert_eq!(lr.stub_carry_bad, 0);
    // What the band actually shows is narrower than the replay, and saying so is
    // part of the result: all 552 entries carry the *same* context — `sp = $F8`,
    // entry status `$33`, return address `$6DAD` on the stack — so every one of
    // them leaves at `$AD6E`. The tapes therefore replay one call context 552
    // times; the `rts` law itself (popped+1, `sp` popped, nothing written) is
    // swept and pinned by the grid's 96 stub points, not by this band.
    let mut exits = BTreeSet::new();
    let mut sps = BTreeSet::new();
    let mut contexts = BTreeSet::new();
    for row in &l.stubs {
        exits.insert(row.exit);
        sps.insert(row.sp);
        contexts.insert((row.ret, row.st));
        assert_eq!(
            row.exit,
            u16::from_le_bytes(row.ret).wrapping_add(1),
            "{} #{}: rts target is not popped+1",
            row.tape,
            row.seq
        );
    }
    assert_eq!(
        exits,
        [0xad6e].into_iter().collect(),
        "the stub exit set moved"
    );
    assert_eq!(sps, [0xf8].into_iter().collect());
    assert_eq!(
        contexts.len(),
        1,
        "the live stub band gained a second context"
    );
    assert_eq!(
        l.stubs
            .iter()
            .map(|r| (r.tape.as_str(), r.exit))
            .collect::<BTreeSet<_>>()
            .len(),
        2,
        "two tapes entered the stub: p12 and advl4, never 2p"
    );
}

/// Off-table dispatch is the grid's band, never the tapes': every real head byte
/// the three tapes showed sits inside the 18-entry table. Recorded so nobody
/// later quotes this channel as evidence about what a head `>= 18` *means*.
#[test]
fn off_table_indices_exist_only_in_the_grid() {
    let l = live();
    let heads: BTreeSet<u8> = l.rows.iter().map(|r| r.head).collect();
    assert!(
        heads.iter().all(|h| *h < TBL_N),
        "a live head left the table: {:02x?}",
        heads.iter().filter(|h| **h >= TBL_N).collect::<Vec<_>>()
    );
    assert_eq!(
        heads,
        [0u8, 2, 3, 4, 5, 6, 7, 9, 10, 12, 13].into_iter().collect(),
        "the observed head set changed; the earlier >= 18 readings were erased-ROM artifacts"
    );
    let r = replay(&grid());
    assert_eq!(r.law.wild_heads, 873, "the grid lost its off-table band");
    assert!(
        r.law.disp_in_tbl == 0,
        "a dispatch landed back inside the table"
    );
}

/// Window mapping is asserted, never assumed: the committed `raw` viewport is
/// only the cartridge the machine read while the MMC3 windows sat at 4/5/14/15.
#[test]
fn window_mapping_is_identity_and_anything_else_is_refused() {
    let g = grid();
    assert_eq!(g.pg, PG_IDENTITY);
    assert_eq!(g.consts.pg, PG_IDENTITY);
    // Under the identity mapping the flat offset equals the logical address,
    // which is what lets `raw` be listed by logical address at all.
    for a in [TAIL, ST1, ST2, DISP, TBL] {
        assert_eq!(
            g.raw.bytes[usize::from(a) - 0x8000],
            g.raw.read(a, &Default::default())
        );
    }
    let live = read_advtail_live(default_advtail_live_path());
    assert!(live.rows.iter().any(|r| r.pg == "4,5,14,15"));
    assert!(live.rows.iter().all(|r| r.pg == "4,5,14,15"));
}

/// The reader refuses a context it cannot honour, instead of silently inventing
/// one. Each probe below is a producer bug that would otherwise look like a pass.
#[test]
fn contexts_encode_and_decode_their_sentinels() {
    let ok = packed("04", "00", "00", "00", "ffff");
    let ctx = decode_inp(&ok, "ok");
    assert_eq!(ctx.ovl, Some((0, 0, 0)));
    assert_eq!(ctx.p29, None, "bit 5 clear means the fill keeps $29");
    assert_eq!(ctx.haddr, None);
    // The correct encoding of "planted, and explicitly addressed".
    // bit 1 head planted, bit 4 explicit address, bit 5 $29 planted — and
    // nothing else, so every other field has to read back as "unplanted".
    let ok = packed("32", "20", "5a", "ff", "0300");
    let ctx = decode_inp(&ok, "planted");
    assert_eq!(
        (ctx.a, ctx.p29, ctx.head, ctx.haddr),
        (0, Some(0x20), Some(0x5a), Some(0x0300))
    );
    assert!(!ctx.pat && ctx.p2a.is_none() && ctx.stk.is_none() && ctx.ovl.is_none());
}

/// One synthetic packed context, laid out by `INP_FIELDS`.
fn packed(flag: &str, p29: &str, head: &str, ovl_idx: &str, haddr: &str) -> String {
    let tok = format!(
        "0000{p29}0024fd{seed:08x}{flag}{head}{ovl_idx}00000000{haddr}04050e0f",
        seed = advtail::SEED0
    );
    assert_eq!(
        tok.len(),
        46,
        "the synthetic token must match the golden's width"
    );
    tok
}

/// A `$29` value sitting in the field with the planted bit clear: the producer
/// stopped planting, and reading it as a pointer would be inventing input.
#[test]
#[should_panic(expected = "$29 unplanted")]
fn unplanted_pointer_field_is_refused() {
    let tok = packed("00", "20", "00", "ff", "ffff");
    decode_inp(&tok, "p29");
}

#[test]
#[should_panic(expected = "haddr given without the explicit bit")]
fn head_address_without_its_bit_is_refused() {
    let tok = packed("00", "00", "00", "ff", "1234");
    decode_inp(&tok, "haddr");
}

#[test]
#[should_panic(expected = "overlay index without the overlay bit")]
fn overlay_index_without_its_bit_is_refused() {
    let tok = packed("00", "00", "00", "00", "ffff");
    decode_inp(&tok, "ovl");
}

#[test]
#[should_panic(expected = "inp length")]
fn an_inp_token_of_the_wrong_width_is_refused() {
    let tok = format!("{}00", packed("04", "00", "00", "00", "ffff"));
    decode_inp(&tok, "long");
}

#[test]
#[should_panic(expected = "not one of hop/st1/st2")]
fn an_unknown_unit_class_is_refused() {
    let ok = packed("04", "00", "00", "00", "ffff");
    decode_inp(&format!("05{}", &ok[2..]), "class");
}

/// A point claiming a different window mapping is refused rather than read
/// through the committed viewport, which under another mapping is a different
/// cartridge holding a plausible-looking byte.
#[test]
#[should_panic(expected = "window mapping")]
fn a_foreign_window_mapping_is_refused() {
    let tok = format!(
        "0000800424fd{seed:08x}6100ff00000000ffff04060e0f",
        seed = advtail::SEED0
    );
    decode_inp(&tok, "refusal probe");
}

/// Decimal mode is deliberately not modelled. The golden carries no `D = 1`
/// point, so this refusal has no golden witness — it is pinned by hand, and the
/// gap is registered rather than papered over.
#[test]
fn decimal_entry_is_refused_and_the_grid_has_no_witness_for_it() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(r.law.dec_skipped, 0, "the grid now has decimal points");
    let l = live();
    assert_eq!(
        l.bands.iter().map(|b| b.skip_dec).sum::<usize>(),
        0,
        "the live bands now have decimal points"
    );
}

/// The refusal itself, pinned by hand because no golden point exercises it.
#[test]
#[should_panic(expected = "undecidable decimal band")]
fn a_decimal_point_is_refused_by_the_model() {
    let ctx = Ctx {
        st: STATUS0 | 0x08,
        ..Default::default()
    };
    run(&ctx, &Rom::new(Vec::new()));
}

/// The planted window is part of the law: fill order, the pattern layer, and the
/// cross-language constant that the producer's `mulberry32` has to match.
#[test]
fn planting_matches_the_producer_byte_for_byte() {
    // First twelve draws of mulberry32(6221067), taken from the JS generator.
    let mut st = advtail::SEED0;
    let got: String = (0..12)
        .map(|_| (mulberry32_next(&mut st) >> 24) as u8)
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(got, "3ee5cfe44e6448530f03f1bc", "mulberry32 drift");

    // Pattern layer, and the fact that the two fills differ.
    assert_eq!(win_pat(0), 0);
    assert_eq!(win_pat(0x20), 0x40);
    assert_eq!(win_pat(0x40), 0x00, "the pattern repeats every $40");
    let ctx = Ctx {
        pat: true,
        p29: Some(0x11),
        p2a: None,
        head: Some(0x5a),
        haddr: Some(0x0300),
        ..Default::default()
    };
    let (mem, ov) = plant(&ctx);
    assert_eq!(mem.ram[0], 0);
    assert_eq!(
        mem.ram[0x29], 0x11,
        "the planted pointer must beat the fill"
    );
    assert_eq!(mem.ram[0x2a], win_pat(0x2a), "unplanted $2A keeps the fill");
    assert_eq!(
        mem.ram[0x300], 0x5a,
        "the row head must be planted where the hop reads it"
    );
    assert!(ov.is_empty());

    // Planting order matters: with the head address left implicit it follows the
    // pointer *after* the advance, which is what makes an alias point exist.
    let ctx = Ctx {
        pat: true,
        a: 0x03,
        p29: Some(0x40),
        p2a: Some(0x04),
        head: Some(0x07),
        ..Default::default()
    };
    let (mem, _) = plant(&ctx);
    assert_eq!((mem.ram[0x29], mem.ram[0x2a]), (0x40, 0x04));
    assert_eq!(
        mem.ram[0x0443], 0x07,
        "the head lands at the post pointer $0443, not the pre pointer $0440"
    );
    assert_eq!(mem.ram[0x0440], win_pat(0x0440));
}

/// The code word is the observable outcome; its layout is the contract, and a
/// field moving would silently re-align every comparison above.
#[test]
fn code_word_layout_is_the_contract() {
    assert_eq!(code_width(Unit::Hop), 39);
    assert_eq!(code_width(Unit::St1), 29);
    assert_eq!(code_width(Unit::St2), 29);
    assert_eq!(code_field(Unit::Hop, "disp"), (18, 4));
    assert_eq!(code_field(Unit::Hop, "face"), (22, 17));
    assert_eq!(code_field(Unit::St2, "postTarget"), (8, 4));
    assert_eq!(code_field(Unit::St1, "postTarget"), (8, 4));
    assert_eq!(Unit::Hop.cls(), 0);
    assert_eq!(Unit::St1.cls(), 1);
    assert_eq!(Unit::St2.cls(), 2);
    assert_eq!(Unit::from_cls(1), Unit::St1);

    // A hop word assembled by hand from a hand-run point.
    let ctx = Ctx {
        pat: true,
        a: 0x02,
        p29: Some(0x80),
        p2a: Some(0x04),
        ..Default::default()
    };
    let rom = Rom::new(vec![0u8; 0x8000]);
    let out = run(&ctx, &rom);
    assert_eq!(out.steps, 16, "a hop is 16 instructions");
    assert_eq!((out.pc29, out.pc2a), (0x82, 0x04));
    assert_eq!(out.head, Some(0x04), "$0482 under the pattern fill");
    assert_eq!(out.status & 0x3c, STATUS0 & 0x3c);
    let word = code(Unit::Hop, &out);
    assert_eq!(word.len(), code_width(Unit::Hop));
    assert_eq!(&word[..2], "00");
    assert_eq!(&word[2..4], "10");
    assert_eq!(&word[8..10], "82");
    // Every hop writes $2B and $2C; it writes $29 only when the byte changed.
    assert_eq!(out.face, vec![0x29, 0x2b, 0x2c]);
    // The same point with adv 0 does not touch $29 at all.
    let ctx0 = Ctx { a: 0x00, ..ctx };
    let out0 = run(&ctx0, &rom);
    assert_eq!(out0.face, vec![0x2b, 0x2c]);
}
