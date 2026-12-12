//! Machine-level law of the *nested dispatch* family — the twelfth channel —
//! against the `dd2-nest-grid/v1` golden (6,684 planted dispatch contexts over 45
//! layers, three members).
//!
//! **No `R-*` name appears in this file, and none should be added.** A nested member
//! is record-stream plumbing at this level: which record row names a handler, who
//! routes a slot onto one of the 18 table entries, what the sub-stream *is* as a game
//! object, and when the motion layer runs at all are all unevidenced. Nothing pinned
//! here may be quoted as a game rule, and nothing here reaches
//! [`double_dragon_ii::Game::tick`].
//!
//! The evidence split, which no test below may blur:
//! * **JS owns attribution** — that a kernel entry really came from the `jsr $AE66`
//!   of member `k` rather than from a neighbouring body, that a point's
//!   classification (predicted / observed, and *why* observed) is the producer's, and
//!   that the reference machine and the producer's own model agree point by point
//!   (`G0`/`G1`/`G2`/`G13`/`G15`/`G16` of the golden, plus `workshop/tools/nestgrid.js`).
//! * **this crate owns the rule given a context** — "plant this window, enter member
//!   `k` with these scalars, and the run writes these cells, hands `$B139` this
//!   advance byte, and leaves here with these flags". A clean replay is a statement
//!   about machine behaviour over the swept domain; it is **not** evidence that this
//!   crate can reproduce walking or sliding, which would still need the dispatch
//!   timing (R-MOVE-2, not named) and the parameter lifecycle.
//!
//! A second split lives inside the numbers: this crate's tests compare *one* run's
//! word against the golden's machine word. The pairing of a dispatch entry with its
//! caller, and the accounting of which `jsr` station produced which kernel entry, are
//! JS-side findings recorded in `workshop/evidence/p5c14_nest_grid.md`; no test here
//! re-proves them.
//!
//! Producer and contract: `workshop/tools/nestgrid.js`,
//! `specs/gamediff/README.md` (dd2-nest-grid/v1), evidence
//! `workshop/evidence/p5c14_nest_grid.md`.

use double_dragon_ii::nest::{
    advance_want, code, derive, law_clauses, member_of_k, merged_stores, plant, predict, read_kind,
    Ctx, Derivation, Kind, Member, Prg, Refusal, StackLaw, ADVANCE, BANK, CLAUSE_NAMES, CODE_W,
    FACE_SLOTS, FLAG_ALL, FLAG_STK, HEAD_LAW, INDEX_SLOTS, MERGED_MAX, NEST_HI, NEST_LO, OFF_LEN,
    OFF_TBL, STATUS_PLANT, STEP_LIMIT, TBL, TBL_N, WIN_N,
};
use double_dragon_ii::nest_grid::{
    code_field, cross_returns, decode_inp, default_cross_path, default_grid_path, encode_inp,
    field, read_grid, replay, row_member, sub_is_readable, Grid, Row, CODE_FIELDS, CONTRACT,
    INP_FIELDS, INP_W,
};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// The golden, read once per test (reading is a contract check, so a broken head
/// fails the test that reads it rather than a shared fixture).
fn grid() -> Grid {
    read_grid(default_grid_path())
}

/// All rows of one layer, in golden order.
fn rows<'a>(g: &'a Grid, id: &str) -> Vec<&'a Row> {
    g.rows.iter().filter(|r| r.layer == id).collect()
}

/// Predict a context's word, panicking with the refusal on failure: the point of the
/// hand-pinned tests is a *word*, so a refusal is a failed premise, not a result.
fn word(ctx: &Ctx, g: &Grid) -> String {
    let mem = plant(ctx, &g.rom);
    let out = predict(ctx, &mem, &g.rom).unwrap_or_else(|r| panic!("{} refused: {r:?}", ctx.m.k()));
    code(&out)
}

/// Derive a context, for the tests that state a closed form.
fn derived(ctx: &Ctx, g: &Grid) -> Derivation {
    derive(ctx, &g.rom)
}

/// `layer -> (points, observed)`, computed from the rows rather than from a head
/// summary, so the census below is a statement about the points and not about prose.
fn census(g: &Grid) -> BTreeMap<String, (usize, usize)> {
    let mut out: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &g.rows {
        let e = out.entry(r.layer.clone()).or_insert((0, 0));
        e.0 += 1;
        if r.rcode.is_none() {
            e.1 += 1;
        }
    }
    out
}

/// Distinct machine words among a layer's *predicted* points: the irrelevance
/// measure. An observed point has no model word, so counting it would score a
/// refusal as a distinct outcome.
fn codes(g: &Grid, layer: &str) -> usize {
    rows(g, layer)
        .iter()
        .filter(|r| r.rcode.is_some())
        .map(|r| r.mcode.clone())
        .collect::<BTreeSet<_>>()
        .len()
}

#[test]
fn golden_describes_itself() {
    let g = grid();
    assert_eq!(g.schema, CONTRACT, "schema");
    assert_eq!(
        g.rom_md5, "b83eaf48d6047101ad604c830ba44e3a",
        "the ROM the head was cut against"
    );
    assert_eq!(
        g.head_law, HEAD_LAW,
        "the dispatch head as the producer re-read it"
    );
    assert_eq!(
        g.rts_members,
        vec![0],
        "entry 0 is the only body containing an `rts`, so it is the only thing that ends a chain"
    );

    assert_eq!(g.points_head, 6684, "points");
    assert_eq!(g.rows.len(), g.points_head, "rows versus the head count");
    assert_eq!(g.obs_only_head, 143, "observed points");
    assert_eq!(
        g.rows.iter().filter(|r| r.rcode.is_none()).count(),
        143,
        "the head's observation count is the rows' observation count"
    );
    assert_eq!(census(&g).len(), 45, "layers");

    let gates: Vec<&str> = g.gates.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(
        gates,
        vec![
            "G0-static-census",
            "G0b-index-map",
            "G1-machine-coverage",
            "G2-machine-vs-model",
            "G3-derivation-law",
            "G4-restore-law",
            "G5-stack-law",
            "G6-returnsite-law",
            "G7-adv-law",
            "G8-return-condition",
            "G9-store-face",
            "G10-path-in-table",
            "G15-multihop",
            "G11-irrelevance",
            "G12-d-flag-rejected",
            "G13-law-domain",
            "G16-cross-channel",
        ],
        "the seventeen gates, in the producer's order"
    );
    assert!(g.gates.iter().all(|x| x.ok), "every gate passes");

    assert_eq!(g.enc_w, (INP_W, CODE_W), "encoded widths");
    assert_eq!(
        g.enc_slots,
        (FACE_SLOTS, MERGED_MAX),
        "write-face and store slots"
    );
    assert_eq!(g.cls_codes["ret"], 0, "the return class is code 0");
    assert_eq!(
        g.rom.bytes.len(),
        32 * BANK,
        "the golden ships the whole PRG, not a viewport"
    );
    assert_eq!(
        g.laws["index_cell"],
        "三员的偏移索引都是 $bf,X 的**零页变址**（X＝$11／k17 用 $12）⇒ X≥$41 页内回绕"
    );
}

#[test]
fn encoding_tables_are_the_producers_and_the_columns_tile_the_word() {
    let g = grid();
    let head_inp: Vec<(String, usize)> = g.enc_inp.clone();
    assert_eq!(
        head_inp
            .iter()
            .map(|(n, w)| (n.as_str(), *w))
            .collect::<Vec<_>>(),
        INP_FIELDS.to_vec(),
        "the input columns are the producer's, in order"
    );
    assert_eq!(
        g.enc_code
            .iter()
            .map(|(n, o, w)| (n.as_str(), *o, *w))
            .collect::<Vec<_>>(),
        CODE_FIELDS.to_vec(),
        "the code columns are the producer's, in order"
    );
    let sum: usize = INP_FIELDS.iter().map(|(_, w)| w).sum();
    assert_eq!(sum, INP_W, "the input columns tile the 62-character word");
    let mut next = 0usize;
    for (name, off, w) in CODE_FIELDS {
        assert_eq!(off, next, "code column {name} starts where the last ended");
        next += w;
    }
    assert_eq!(next, CODE_W, "the code columns tile the 81-character word");
    assert_eq!(
        code_field("face"),
        (64, 17),
        "the write face closes the word"
    );
    assert_eq!(code_field("steps"), (2, 3), "steps is three hex digits");
    assert_eq!(code_field("hops"), (23, 3), "hops is three hex digits");
}

#[test]
fn every_input_word_decodes_and_re_encodes_itself() {
    let g = grid();
    let mut bad = Vec::new();
    for r in &g.rows {
        let back = encode_inp(&decode_inp(&r.inp, &r.layer));
        if back != r.inp {
            bad.push(format!("{} {} != {}", r.layer, back, r.inp));
        }
    }
    assert!(
        bad.is_empty(),
        "encode∘decode moved {} words: {bad:?}",
        bad.len()
    );
}

#[test]
fn the_three_layer_scenes_are_the_producers_base_scenes() {
    let g = grid();
    for (m, layer) in [
        (Member::K7, "ADV@7"),
        (Member::K8, "ADV@8"),
        (Member::K17, "ADV@17"),
    ] {
        let base = Ctx::base(m);
        let first = &rows(&g, layer)[0];
        assert_eq!(
            encode_inp(&base),
            first.inp,
            "the base scene for k{} is the first point of {layer}",
            m.k()
        );
        assert_eq!(row_member(first), m, "the layer names its own member");
        assert_eq!(word(&base, &g), first.mcode, "and predicts its word");
    }
}

/// The three witnesses, written out rather than computed: this is what the channel
/// claims it can predict from a planted scene alone.
#[test]
fn three_hand_written_words_are_pinned() {
    let g = grid();
    let k7 = word(&Ctx::base(Member::K7), &g);
    assert_eq!(
        k7, "0002424fd09b13900049dae000f9068000fb0680002a04002900002b9d002cae|002b002cffffffff",
        "k7: 36 steps, adv #$09, sub $0680, face $2B/$2C"
    );
    let k8 = word(&Ctx::base(Member::K8), &g);
    assert_eq!(
        k8, "0002424fd05b13900049dae000f9048000fb0480002900002a04002b9d002cae|002b002cffffffff",
        "k8: same shape, adv #$05, sub $0480 (relative)"
    );
    let k17 = word(&Ctx::base(Member::K17), &g);
    assert_eq!(
        k17, "0002324fd02b13900049dae000f9068000fb0680002a04002900002b9d002cae|002b002cffffffff",
        "k17: 35 steps, adv from the stream, no offset table"
    );
    let (st, trunc) = merged_stores(
        &predict(
            &Ctx::base(Member::K7),
            &plant(&Ctx::base(Member::K7), &g.rom),
            &g.rom,
        )
        .unwrap(),
    );
    assert!(!trunc, "a predicted run never overflows the store slots");
    assert_eq!(
        st.len(),
        MERGED_MAX,
        "the scratch cells fill all four slots"
    );
}

#[test]
fn three_members_computed_the_sub_stream_pointer_three_ways() {
    let g = grid();
    let d7 = derived(&Ctx::base(Member::K7), &g);
    assert_eq!((d7.idx, d7.cell_v), (1, 3), "k7 indexes $bf,X from $11");
    assert_eq!(d7.cell_addr, 0x00c0, "zero-page indexed");
    assert_eq!(d7.y2, 5, "the hi leg ($B007) for $12 = 2");
    assert_eq!((d7.main, d7.i_addr), (0x0400, 0x0405), "main + y2");
    assert_eq!(d7.sub, Some(0x0680), "the inline 16-bit pair");
    assert_eq!(
        (d7.i_kind, d7.s_kind),
        (Kind::Ram, Kind::Ram),
        "the base scene plants both the inline cell and the sub-stream block in RAM"
    );

    let d8 = derived(&Ctx::base(Member::K8), &g);
    assert_eq!(d8.y2, 3, "k8's own table ($B060 leg)");
    assert_eq!(d8.i_addr, 0x0403, "main + 3");
    assert_eq!(
        d8.sub,
        Some(0x0480),
        "main + the single inline byte, not the pair"
    );

    let d17 = derived(&Ctx::base(Member::K17), &g);
    assert_eq!(d17.cell_addr, 0x00c1, "k17 indexes $bf,X from $12");
    assert_eq!(d17.y2, 8, "2 * cell + 2 with no table at all");
    assert_eq!(d17.i_addr, 0x0408, "main + 8");
    assert_eq!(d17.sub, Some(0x0680), "an inline 16-bit pair again");
}

#[test]
fn the_offset_index_is_a_zero_page_read_so_it_wraps() {
    // The first version of this batch wrote `0xbf + X` as a 16-bit address, which
    // planted the index cell at `$1xx` for every X >= $41 and lost 472 points. The
    // law is an 8-bit read, so the cell stays inside page zero.
    let g = grid();
    let mut ctx = Ctx::base(Member::K7);
    ctx.x11 = 0x44;
    assert_eq!(
        derived(&ctx, &g).cell_addr,
        0x0003,
        "$bf + $44 = $103 → $0003"
    );
    ctx.x11 = 0x6a;
    assert_eq!(
        derived(&ctx, &g).cell_addr,
        0x0029,
        "$bf + $6A lands on $29, the stream pointer's low byte"
    );
    ctx.x11 = 0x40;
    assert_eq!(
        derived(&ctx, &g).cell_addr,
        0x00ff,
        "the page boundary itself"
    );

    // …and the wrap is not a hypothetical: the golden contains points whose index
    // cell aliases a scalar, and the domain check names them.
    let mut alias = 0;
    for r in &g.rows {
        let ctx = decode_inp(&r.inp, &r.layer);
        if derived(&ctx, &g).cell_addr == 0x0029 {
            alias += 1;
        }
    }
    assert!(alias > 0, "the aliasing index occurs in the golden");
}

#[test]
fn the_laws_hold_on_every_point_that_came_back() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(r.points, 6684, "the replay covers the whole grid");
    assert_eq!(r.law_points, 6655, "points inside the derivation's domain");
    assert_eq!(r.ret_points, 6575, "returning points inside that domain");
    assert_eq!(r.stack_bad, 0, "G5: return-site sp, deepest point, exit sp");
    assert_eq!(
        r.restore_bad, 0,
        "G4: $29:$2A is restored after the return site"
    );
    assert_eq!(
        r.ret_site_bad, 0,
        "G6: a one-hop return carries the sub-stream pointer and leaves via $B139"
    );
    assert_eq!(r.adv_bad, 0, "G7: the advance the member hands to $B139");
    assert_eq!(
        r.return_bad, 0,
        "G8: (row & $7F) == 0 exactly when the chain came back in one hop"
    );
    assert_eq!(
        r.multihop_points, 27,
        "returns that needed more than one hop"
    );
    assert_eq!(r.face_addr_max, 2, "a predicted run touches two cells");
}

#[test]
fn the_stack_law_is_a_net_push_depth_not_a_minimum_of_the_counter() {
    let law = StackLaw::new(0xfd);
    assert_eq!(law.ret_sp, 0xfb, "three pha, one pla back, then the jsr");
    assert_eq!(law.min_sp, 0xf9, "the jsr itself is the deepest point");
    assert_eq!(law.exit_sp, 0xfd, "the member restores what it pushed");
    // Net depth, not a numeric minimum: the same law read at a low entry sp.
    let low = StackLaw::new(0x03);
    assert_eq!((low.ret_sp, low.min_sp, low.exit_sp), (0x01, 0xff, 0x03));

    let g = grid();
    let first = &rows(&g, "ADV@7")[0];
    assert_eq!(field(&first.mcode, "retSp"), 0xfb);
    assert_eq!(field(&first.mcode, "minSp"), 0xf9);
    assert_eq!(field(&first.mcode, "sp"), 0xfd);
}

#[test]
fn the_advance_is_two_rom_literals_and_one_stream_read() {
    let g = grid();
    // Literals: one value across the whole sweep, whatever A and the window hold.
    for (layer, want) in [("ADV@7", 0x09), ("ADV@8", 0x05)] {
        let seen: BTreeSet<u32> = rows(&g, layer)
            .iter()
            .filter(|r| r.rcode.is_some())
            .map(|r| field(&r.mcode, "adv"))
            .collect();
        assert_eq!(seen, BTreeSet::from([want]), "{layer} hands ${want:02x}");
    }
    // Data: k17 reads `($29),1` after restoring the pointer, so its advance follows
    // the planted window — 32 junk fills give 32 different advances.
    let adv: BTreeSet<u32> = rows(&g, "JUNK@17")
        .iter()
        .map(|r| field(&r.mcode, "adv"))
        .collect();
    assert_eq!(adv.len(), 32, "k17's advance is stream data, not a literal");
    let mut agreed = 0;
    for r in &g.rows {
        if r.rcode.is_none() || r.cls != "ret" {
            continue;
        }
        let ctx = decode_inp(&r.inp, &r.layer);
        let mem = plant(&ctx, &g.rom);
        if advance_want(&ctx, &mem, &g.rom) as u32 == field(&r.mcode, "adv") {
            agreed += 1;
        }
    }
    assert_eq!(
        agreed, 6541,
        "the advance law predicts every predicted return"
    );
}

#[test]
fn irrelevance_sweeps_are_real_sweeps_that_change_nothing() {
    let g = grid();
    // (layer, points, observed, distinct predicted words). A layer that collapses to
    // one word is only evidence if the sweep actually moved something, hence the
    // point count next to it.
    let want: [(&str, usize, usize, usize); 22] = [
        ("ADV@7", 256, 0, 1),
        ("ADV@8", 256, 0, 1),
        ("ADV@17", 256, 0, 1),
        ("XIN@7", 256, 0, 1),
        ("XIN@8", 256, 0, 1),
        ("XIN@17", 256, 0, 1),
        ("YIN@7", 256, 0, 1),
        ("YIN@8", 256, 0, 1),
        ("YIN@17", 256, 0, 1),
        ("X11@17", 256, 0, 1),
        ("BF@7", 256, 0, 1),
        ("JUNK@7", 32, 0, 1),
        ("JUNK@8", 32, 0, 1),
        ("PG@7", 4, 0, 1),
        ("PG@8", 4, 0, 1),
        ("PG@17", 4, 0, 1),
        ("STAT@7", 64, 0, 8),
        ("STAT@8", 64, 0, 4),
        ("STAT@17", 64, 0, 4),
        ("X12@7", 256, 0, 2),
        ("X12@8", 256, 0, 2),
        ("ILHI@8", 48, 0, 6),
    ];
    let seen = census(&g);
    for (layer, pts, obs, kinds) in want {
        let got = seen
            .get(layer)
            .unwrap_or_else(|| panic!("no layer {layer} in the golden"));
        assert_eq!((got.0, got.1), (pts, obs), "{layer} sweep size");
        assert_eq!(codes(&g, layer), kinds, "{layer} distinct words");
    }
    // k8's inline cell is one byte, so the high byte is inert: 48 points, 6 words.
    // The pair-style members over the same sweep reach 23 words.
    assert_eq!(codes(&g, "ILHI@7"), 23, "k7 uses both inline bytes");
    assert_eq!(codes(&g, "ILHI@17"), 23, "k17 uses both inline bytes");
    // k17 reads $12, never $11.
    assert_eq!(codes(&g, "X11@17"), 1, "k17 does not read $11");
    assert_eq!(
        codes(&g, "X12@17"),
        1,
        "k17's $12 is its index, not a leg choice"
    );
}

#[test]
fn a_predicted_word_is_a_full_word_and_an_observed_point_is_not() {
    let g = grid();
    let mut obs: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    for r in &g.rows {
        let face = &r.mcode[64..];
        if r.rcode.is_none() {
            *obs.entry(format!("{} {}", r.layer, r.cls)).or_insert(0) += 1;
            if !face.starts_with("|OBS") {
                bad.push(format!(
                    "{} observed word has no |OBS face: {face}",
                    r.layer
                ));
            }
        } else {
            if !face.starts_with('|') || face[1..].contains('O') {
                bad.push(format!(
                    "{} predicted word has a non-hex face: {face}",
                    r.layer
                ));
            }
            if r.mcode != r.rcode.clone().unwrap_or_default() {
                bad.push(format!("{} the two model words differ", r.layer));
            }
            if r.cls != "ret" {
                bad.push(format!("{} a predicted point is not a return", r.layer));
            }
        }
    }
    assert!(bad.is_empty(), "word-shape violations: {bad:?}");
    assert_eq!(
        obs,
        BTreeMap::from([
            ("ALIAS@17 left".into(), 3),
            ("ALIAS@17 ret".into(), 1),
            ("ALIAS@7 left".into(), 2),
            ("ALIAS@7 ret".into(), 2),
            ("ALIAS@8 left".into(), 2),
            ("ALIAS@8 ret".into(), 2),
            ("BF@8 ret".into(), 3),
            ("ILHI@17 left".into(), 21),
            ("ILHI@17 ret".into(), 4),
            ("ILHI@7 left".into(), 21),
            ("ILHI@7 ret".into(), 4),
            ("SUBROW@17 budget".into(), 2),
            ("SUBROW@17 crash".into(), 2),
            ("SUBROW@17 left".into(), 9),
            ("SUBROW@17 ret".into(), 9),
            ("SUBROW@7 budget".into(), 2),
            ("SUBROW@7 crash".into(), 2),
            ("SUBROW@7 left".into(), 9),
            ("SUBROW@7 ret".into(), 9),
            ("SUBROW@8 budget".into(), 2),
            ("SUBROW@8 crash".into(), 2),
            ("SUBROW@8 left".into(), 9),
            ("SUBROW@8 ret".into(), 9),
            ("X11@7 left".into(), 2),
            ("X11@7 ret".into(), 2),
            ("X11@8 left".into(), 2),
            ("X11@8 ret".into(), 2),
            ("X12@17 left".into(), 3),
            ("X12@17 ret".into(), 1),
        ]),
        "the 143 observed points, by layer and machine class"
    );
}

#[test]
fn replaying_the_whole_grid_moves_no_numbers() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(r.predicted, 6541, "points the producer predicted");
    assert_eq!(
        r.both_predict, r.predicted,
        "this crate predicts the same set"
    );
    assert_eq!(r.code_bad, 0, "column-by-column against the machine's word");
    assert!(
        r.code_samples.is_empty(),
        "divergences: {:?}",
        r.code_samples
    );
    assert!(
        r.golden_predicted_here_refused.is_empty(),
        "the producer scored points this crate refuses: {:?}",
        r.golden_predicted_here_refused
    );
    assert!(
        r.golden_refused_here_predicted.is_empty(),
        "this crate predicted points the producer only observed: {:?}",
        r.golden_refused_here_predicted
    );
    assert_eq!(r.golden_predicted_here_refused.len(), 0);
}

#[test]
fn the_refusal_boundary_is_the_producers_boundary() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(
        r.refusals, g.law_domain.obs_why,
        "the reasons this crate refuses are the reasons the producer recorded"
    );
    let mut want = BTreeMap::new();
    want.insert("domain", 29);
    want.insert("io", 12);
    want.insert("row", 102);
    let got: BTreeMap<&str, usize> = r.refusals.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let want: BTreeMap<&str, usize> = want.iter().map(|(k, v)| (*k, *v)).collect();
    assert_eq!(
        got, want,
        "29 domain + 12 io + 102 row = the 143 observed points"
    );
    assert_eq!(r.clause_hist, g.law_domain.clauses, "which clause broke");
    let names: BTreeSet<&str> = CLAUSE_NAMES.iter().map(|(n, _)| *n).collect();
    for clause in r.clause_hist.keys() {
        assert!(
            names.contains(clause.as_str()),
            "{clause} is not a declared clause"
        );
    }
    assert_eq!(g.law_domain.points, 29, "points outside the domain");
    assert_eq!(
        g.law_domain.machine_returned, 14,
        "of those, 14 still came back: the machine keeps working where the closed form stops"
    );
}

#[test]
fn a_domain_refusal_names_the_clause_that_broke_not_just_that_something_broke() {
    // The refusal carries the broken clauses for a reason: "outside the domain" has to
    // stay checkable from the planted scene, or it degenerates into "the model gave
    // up". So recompute the clause set independently of `predict` and hold it against
    // both the refusal and the producer's census.
    let g = grid();
    let mut hist: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    for r in &g.rows {
        let ctx = decode_inp(&r.inp, &r.layer);
        if ctx.entry_decimal() {
            continue;
        }
        let mem = plant(&ctx, &g.rom);
        let clauses = law_clauses(&ctx, &mem, &derive(&ctx, &g.rom));
        for c in &clauses {
            *hist.entry((*c).to_string()).or_insert(0) += 1;
        }
        match predict(&ctx, &mem, &g.rom) {
            Err(Refusal::LawDomain(named)) => {
                if named != clauses {
                    bad.push(format!(
                        "{}: refusal said {named:?}, the scene says {clauses:?}",
                        r.layer
                    ));
                }
            }
            _ => {
                if !clauses.is_empty() {
                    bad.push(format!(
                        "{}: {} clauses broken but no domain refusal",
                        r.layer,
                        clauses.len()
                    ));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "the domain check and the clause list disagree: {bad:?}"
    );
    assert_eq!(
        hist, g.law_domain.clauses,
        "the clause census recomputes from the planted scene"
    );
    assert_eq!(
        hist.values().sum::<usize>(),
        g.law_domain.points,
        "in this band every outside point breaks exactly one clause"
    );
}

#[test]
fn an_io_point_is_refused_rather_than_guessed() {
    let g = grid();
    let mut io = Vec::new();
    for r in &g.rows {
        let ctx = decode_inp(&r.inp, &r.layer);
        if ctx.entry_decimal() {
            continue;
        }
        let mem = plant(&ctx, &g.rom);
        if matches!(predict(&ctx, &mem, &g.rom), Err(Refusal::Io)) {
            assert!(
                !sub_is_readable(&ctx, &g.rom),
                "an io refusal on a readable point"
            );
            io.push((r.layer.clone(), r.inp.clone()));
        }
    }
    assert_eq!(io.len(), 12, "the io band is the ILHI sweeps only");
    assert!(
        io.iter().all(|(l, _)| l.starts_with("ILHI@")),
        "io points outside the inline-high sweep: {io:?}"
    );
    assert!(
        sub_is_readable(&Ctx::base(Member::K7), &g.rom),
        "the base scene reads fine"
    );
}

#[test]
fn a_decimal_point_is_refused_before_anything_else() {
    let g = grid();
    let mut ctx = Ctx::base(Member::K7);
    ctx.st = STATUS_PLANT | 0x08;
    assert!(ctx.entry_decimal(), "bit 3 of the entry status is D");
    let mem = plant(&ctx, &g.rom);
    assert_eq!(
        predict(&ctx, &mem, &g.rom),
        Err(Refusal::Decimal),
        "the reference interpreter's decimal path and a real 6502 disagree, so neither side scores it"
    );
    assert!(
        g.rows
            .iter()
            .all(|r| !decode_inp(&r.inp, &r.layer).entry_decimal()),
        "the grid itself carries no decimal point (G12 refuses them)"
    );
}

#[test]
fn a_one_hop_prediction_never_walks_outside_the_body() {
    let g = grid();
    for r in g.rows.iter().filter(|r| r.rcode.is_some()) {
        assert_eq!(r.hops, 0, "{} predicted with hops", r.layer);
        assert_eq!(field(&r.mcode, "cls"), 0, "a predicted run is a return");
        assert_eq!(field(&r.mcode, "xtgt"), u32::from(ADVANCE));
    }
    // G10: within the observation band, no predicted path left its own node set.
    let note = &g
        .gates
        .iter()
        .find(|x| x.id == "G10-path-in-table")
        .expect("G10")
        .note;
    assert!(note.contains('0'), "G10 kept its reading: {note}");
}

#[test]
fn multi_hop_returns_are_registered_not_explained() {
    let g = grid();
    let mh = &g.multihop;
    assert_eq!(mh.returns, BTreeMap::from([("1".to_string(), 27)]));
    assert_eq!(
        mh.delta,
        BTreeMap::from([
            ("0001".to_string(), 12),
            ("0002".to_string(), 12),
            ("0003".to_string(), 3),
        ]),
        "at the return site $29:$2A is the sub-stream pointer plus what the sub-chain advanced"
    );
    assert_eq!(
        mh.offmember_reads, 246,
        "off-member node reads by those points"
    );
    assert_eq!(mh.offmember_nodes.len(), 77, "distinct off-member nodes");
    assert_eq!(mh.offfamily_reads, 0, "none of them left the family");
    assert_eq!(mh.family_union, 312, "the family's node union");
    // And this crate refuses them: predicting them would mean modelling the other
    // fourteen table entries, which have no channel.
    let mut hops = 0;
    for r in &g.rows {
        if r.hops > 0 {
            hops += 1;
            assert!(
                r.rcode.is_none(),
                "{}: a multi-hop point was predicted",
                r.layer
            );
            let ctx = decode_inp(&r.inp, &r.layer);
            let mem = plant(&ctx, &g.rom);
            assert!(
                matches!(
                    predict(&ctx, &mem, &g.rom),
                    Err(Refusal::Row) | Err(Refusal::LawDomain(_)) | Err(Refusal::Io)
                ),
                "{}: a multi-hop point should not be predicted",
                r.layer
            );
        }
    }
    assert_eq!(hops, 49, "49 points crossed the advance tail at least once");
}

#[test]
fn the_cross_channel_claim_is_a_set_with_a_recountable_number() {
    let g = grid();
    let cc = &g.cross_channel;
    assert_eq!(cc.src, "tapes/dd2_rowhandler_live_v1.jsonl");
    assert_eq!(
        cc.direct_exit, "ae38",
        "a directly dispatched k0 goes back to $AE38"
    );
    assert_eq!(
        cc.return_sites,
        BTreeMap::from([
            ("afea".to_string(), "k7".to_string()),
            ("b043".to_string(), "k8".to_string()),
            ("b12c".to_string(), "k17".to_string()),
        ]),
        "jsr + 3 of each member"
    );
    assert!(
        cc.outside.is_empty(),
        "no destination outside the closed set"
    );

    let recount = cross_returns(default_cross_path());
    assert_eq!(
        recount,
        BTreeMap::from([
            ("ae38".to_string(), 311),
            ("afea".to_string(), 51),
            ("b12c".to_string(), 284),
        ]),
        "recounted straight from the live tape"
    );
    assert_eq!(
        recount.values().sum::<usize>(),
        cc.reads,
        "reads: {}",
        cc.reads
    );
    assert_eq!(cc.reads, 646);
    assert!(
        !recount.contains_key("b043"),
        "k8's return site happens zero times in this band — an observation-band fact, \
         not a claim that k8 never nests"
    );
}

#[test]
fn the_head_law_sizes_the_index_against_the_table() {
    assert_eq!(HEAD_LAW, "ldy lda asl tay lda lda jmpi");
    assert_eq!(INDEX_SLOTS, 128, "asl A before tay keeps seven bits");
    assert_eq!(TBL_N, 18, "the vector table has eighteen entries");
    assert_eq!((NEST_LO, NEST_HI), (0xae66, 0xb14b), "the family window");
    assert_eq!(TBL, 0xae79, "the table itself");

    let g = grid();
    assert_eq!(
        g.vec_hits
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Vec<_>>(),
        vec![
            ("ae9d".to_string(), vec![0]),
            ("afc2".to_string(), vec![7]),
            ("b019".to_string(), vec![8]),
            ("b10f".to_string(), vec![17]),
        ],
        "the four bodies this channel can name"
    );
    assert_eq!(g.vec_offtable, (110, 49, 8), "vector readings by kind");
    // The size claim, held against the golden rather than stated as arithmetic: the
    // four bodies this channel can name are all inside the table, and the indices past
    // it — exactly the 128 − 18 slots a 7-bit index can reach — read their vector out
    // of the code bytes behind the table.
    let named = g
        .vec_hits
        .values()
        .flatten()
        .copied()
        .max()
        .unwrap_or(usize::MAX);
    assert!(named < TBL_N, "a named index sat outside the table");
    assert_eq!(
        INDEX_SLOTS - TBL_N,
        g.vec_offtable.0,
        "the off-table vector readings are the slots past the table"
    );
}

#[test]
fn the_offset_tables_are_two_adjacent_pairs_of_eighteen_bytes() {
    let g = grid();
    let tables: BTreeMap<&str, (u16, usize)> = g
        .off_tables
        .iter()
        .map(|(n, a, b)| (n.as_str(), (*a, b.len())))
        .collect();
    assert_eq!(
        tables,
        BTreeMap::from([
            ("k7hi", (0xb007, OFF_LEN)),
            ("k7lo", (0xaff5, OFF_LEN)),
            ("k8hi", (0xb060, OFF_LEN)),
            ("k8lo", (0xb04e, OFF_LEN)),
        ]),
        "four tables, eighteen bytes each"
    );
    assert_eq!(
        OFF_TBL.iter().map(|(n, a)| (*n, *a)).collect::<Vec<_>>(),
        vec![
            ("k7lo", 0xaff5),
            ("k7hi", 0xb007),
            ("k8lo", 0xb04e),
            ("k8hi", 0xb060),
        ]
    );
    // Adjacency is the only witness for the length, and the golden checked it.
    assert_eq!(
        0xb007 - 0xaff5,
        OFF_LEN as u16,
        "k7's two legs are adjacent"
    );
    assert_eq!(
        0xb060 - 0xb04e,
        OFF_LEN as u16,
        "k8's two legs are adjacent"
    );
    assert_eq!(g.rows.len(), 6684);
}

#[test]
fn members_are_named_by_the_head_and_by_this_crate_agreeing() {
    let g = grid();
    assert_eq!(g.members.len(), 3);
    for head in &g.members {
        let m = member_of_k(head.k);
        assert_eq!(m.entry(), head.entry, "k{}'s body entry", head.k);
        assert_eq!(m.jsr(), head.jsr, "k{}'s jsr site", head.k);
        assert_eq!(m.ret(), head.ret, "k{}'s return site", head.k);
        assert_eq!(m.ret(), m.jsr() + 3, "k{}: rts lands on jsr + 3", head.k);
        assert_eq!(u32::from(m.idx_src()), u32::from(head.idx_src));
        assert_eq!(m.sub_pair(), head.sub_law == "pair", "k{}", head.k);
        assert_eq!(m.adv_lit().map(u32::from), head.adv_lit.map(u32::from));
        assert_eq!(
            m.off_legs(),
            head.off_src.as_deref().map(|s| match s {
                "k7" => (0xaff5, 0xb007),
                _ => (0xb04e, 0xb060),
            }),
            "k{}'s tables",
            head.k
        );
    }
    assert_eq!(
        g.members[0].branches,
        vec![0xafca],
        "k7 has one branch site"
    );
    assert_eq!(
        g.members[1].branches,
        vec![0xb021],
        "k8 has one branch site"
    );
    assert!(g.members[2].branches.is_empty(), "k17 has no branch");
    assert_eq!(
        g.members
            .iter()
            .map(|m| m.nodes)
            .collect::<Vec<_>>()
            .as_slice(),
        [27, 27, 25]
    );
    assert_eq!(
        g.plant_order.len(),
        6,
        "window, scalars, index cell, inline bytes, sub block, stack top"
    );
}

#[test]
fn the_apertures_are_named_at_their_boundaries() {
    assert_eq!(read_kind(0x0000), Kind::Ram);
    assert_eq!(
        read_kind(0x07ff),
        Kind::Ram,
        "the planted window is inclusive"
    );
    assert_eq!(read_kind(0x0800), Kind::Io, "the window ends at $07FF");
    assert_eq!(
        read_kind(0x7fff),
        Kind::Io,
        "and nothing resumes before $8000"
    );
    assert_eq!(read_kind(0x8000), Kind::Rom);
    assert_eq!(read_kind(0xffff), Kind::Rom);
    assert_eq!(WIN_N, 0x0800);
    assert_eq!(STEP_LIMIT, 140, "a runaway body is caught, not scored");
}

#[test]
fn a_cartridge_read_follows_the_window_mapping() {
    let g = grid();
    let ctx = Ctx::base(Member::K7);
    assert_eq!(
        ctx.pg,
        [4, 5, 14, 15],
        "the grid runs under a real MMC3 map"
    );
    // Window 2 and window 3 are banks 14 and 15: their bytes live at $1C000/$1E000,
    // not at the logical address. A viewport-shaped reader would not see them.
    assert_eq!(g.rom.read(0xc000, &ctx.pg), g.rom.bytes[14 * BANK]);
    assert_eq!(g.rom.read(0xe000, &ctx.pg), g.rom.bytes[15 * BANK]);
    let mut other = ctx.pg;
    other[3] = 4;
    assert_eq!(g.rom.read(0xe000, &other), g.rom.bytes[4 * BANK]);
    assert_ne!(
        g.rom.read(0xe000, &ctx.pg),
        g.rom.read(0xe000, &other),
        "the same logical address is a different bank"
    );
    // The twelve ILHI points whose sub-stream pointer sits in $FExx/$FFxx read their
    // row head out of that far bank; they are refused for the row reason, never
    // because the reader could not see the byte.
    let mut far = 0;
    for r in &g.rows {
        let ctx = decode_inp(&r.inp, &r.layer);
        let d = derived(&ctx, &g);
        if d.s_kind == Kind::Rom && d.sub.unwrap_or(0) >= 0xc000 {
            far += 1;
            assert!(r.rcode.is_none(), "{:?} was predicted", r.layer);
        }
    }
    assert_eq!(far, 12, "twelve points read the row head from banks 14/15");
}

#[test]
fn the_batch_still_refuses_every_unproven_claim() {
    for (file, text) in [
        ("src/nest.rs", include_str!("../src/nest.rs").to_string()),
        (
            "src/nest_grid.rs",
            include_str!("../src/nest_grid.rs").to_string(),
        ),
        (
            "tests/nest_grid.rs",
            include_str!("nest_grid.rs").to_string(),
        ),
    ] {
        assert!(
            text.contains("No `R-*` name appears in this file") || !file.starts_with("src/"),
            "{file} lost the disclaimer that keeps this channel out of the game rules"
        );
        let named = format!("{}:", "R-MOVE-2");
        assert!(
            !text.contains(named.as_str()),
            "{file} appears to name a rule that this batch has not established"
        );
    }
    let tick = include_str!("../src/game.rs");
    assert!(
        !tick.contains("nest::"),
        "Game::tick must not reach into this channel yet"
    );
    // This batch originally pinned "the landed motion rule stays unwired". A
    // later batch wired R-MOVE-1 into the tick pipeline as the *callee* of a
    // caller-supplied `Move`, so that claim is historical — and keeping the
    // literal green while the fact behind it flips is precisely what this guard
    // exists to catch. What still has to hold, and what is pinned now: the model
    // never *initiates* a move. No schedule, no invented dispatch — R-MOVE-2 and
    // R-MOVE-3 have no golden, and the dispatch observables (`$43,x`, `$003C,x`)
    // live in no trace contract at all (specs/gamediff v3 limitation 5).
    assert!(
        tick.contains("deliberately NOT called here on the model's own initiative"),
        "game.rs lost the note that the model never initiates a motion-kernel call"
    );
    assert!(
        !tick.contains("displacement("),
        "game.rs now derives a displacement on its own: the tick pipeline may run a          kernel it was handed, but deriving one would invent dispatch"
    );
    let g = grid();
    let refused = g
        .gates
        .iter()
        .map(|x| x.note.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        refused.contains("D=1"),
        "the golden no longer records that D=1 points are refused scoring"
    );
    assert!(
        g.cross_channel.note.contains("k8 三带 0 次") && g.cross_channel.note.contains("观测带"),
        "the cross-channel note lost its band-scope caveat: {}",
        g.cross_channel.note
    );
    assert!(
        g.multihop.note.contains("整条子流") || g.multihop.note.contains("推进尾"),
        "the multi-hop note lost its reading: {}",
        g.multihop.note
    );
}

#[test]
#[should_panic(expected = "not one of this batch's three nested-dispatch members")]
fn table_entry_zero_is_not_one_of_the_three() {
    let _ = member_of_k(0);
}

#[test]
#[should_panic(expected = "not one of this batch's three nested-dispatch members")]
fn the_arithmetic_family_is_not_folded_onto_the_nested_family() {
    let _ = member_of_k(1);
}

#[test]
#[should_panic(expected = "not one of this batch's three nested-dispatch members")]
fn an_index_outside_the_table_is_refused() {
    let _ = member_of_k(18);
}

#[test]
#[should_panic(expected = "maps to offset")]
fn a_window_mapping_outside_the_published_prg_is_refused() {
    let g = grid();
    let _ = g.rom.read(0xe000, &[4, 5, 14, 0x80]);
}

#[test]
#[should_panic(expected = "inp width")]
fn an_input_word_of_the_wrong_width_is_refused() {
    let _ = decode_inp("070024", "test");
}

#[test]
#[should_panic(expected = "unknown code column")]
fn an_unknown_code_column_is_refused() {
    let _ = code_field("nope");
}

#[test]
#[should_panic(expected = "outside the declared RAM window")]
fn a_ram_read_outside_the_planted_window_is_a_bug_not_a_value() {
    let g = grid();
    let mem = plant(&Ctx::base(Member::K7), &g.rom);
    let _ = mem.rd(u16::try_from(WIN_N).unwrap());
}

#[test]
#[should_panic(expected = "预测点写面超出")]
fn a_predicted_write_face_larger_than_the_contract_is_refused() {
    let g = grid();
    let ctx = Ctx::base(Member::K7);
    let mut out = predict(&ctx, &plant(&ctx, &g.rom), &g.rom).unwrap();
    out.face = vec![0x29, 0x2a, 0x2b, 0x2c, 0x30];
    let _ = code(&out);
}

#[test]
#[should_panic(expected = "not one of this batch's three nested-dispatch members")]
fn a_point_cannot_be_read_as_another_member() {
    let g = grid();
    let mut other: Row = rows(&g, "ADV@7")[0].clone();
    other.k = 9;
    let _ = row_member(&other);
}

#[test]
fn the_stack_top_bit_decides_whether_the_stk_columns_mean_anything() {
    let g = grid();
    let with = rows(&g, "SP@7")[0].inp.clone();
    let ctx = decode_inp(&with, "SP@7");
    assert!(ctx.flag & FLAG_STK != 0, "the stack layer sets the bit");
    assert_eq!(ctx.stk, Some([0x37, 0xae]), "two bytes at the stack top");
    assert_eq!(encode_inp(&ctx), with, "and they travel back out");
    let mut base = Ctx::base(Member::K7);
    base.stk = Some([0x37, 0xae]);
    assert_eq!(
        base.flag & FLAG_STK,
        0,
        "the base scene does not plant the stack"
    );
    assert_eq!(base.flag, FLAG_ALL, "pattern, cells, inline and sub");
    assert_eq!(Prg::new(Vec::new()).bytes.len(), 0);
}
