//! Machine-level law of the enable gate `$B14B..$B20F` against the
//! `dd2-hitgate-grid/v1` golden, plus the `dd2-hitgate-live/v1` replay of the
//! real call band.
//!
//! **No `R-*` name appears in this file, and none should be added.** Which
//! record column consumes bit 0, 1 or 2 of `$04`, and which slot "the player" is
//! for the enemy-side arms, are unevidenced (P5b35 §6), so nothing pinned here
//! may be quoted as a game rule, and nothing here reaches
//! [`double_dragon_ii::Game::tick`].
//!
//! What *is* claimed, and only this:
//! * over 134,672 stratified points — the side split over all 256 `$1A`, the
//!   zero-page wrap over all 256 `$1A` against a zeroed page, `$04` over all 256
//!   in six reachable contexts, the kind table over all 2^16 `(partner, $19)`
//!   pairs, the mode byte over all 256, the epoch pair over all 2^16, the
//!   map-triple combinations on both sides, and the bypass value family — the
//!   model in [`double_dragon_ii::hitgate`] reproduces the exit byte, the return
//!   carry, the executed instruction count **and the node path**, so what is
//!   certified is the control-flow graph and not merely its outputs;
//! * the golden's own control-flow table is closed: every edge lands on a node
//!   start and the stub sits below the entry;
//! * over the 8,887 calls of the three real tapes that the model sees, replaying
//!   the recorded entry state reproduces the observed exit byte and carry, and
//!   those 8,887 plus the 124 calls inside an interrupt window are exactly the
//!   9,011 calls P5b35 counted.
//!
//! Producer and contract: `workshop/tools/hitgate_grid.js`,
//! `specs/gamediff/README.md` (dd2-hitgate-grid/v1).

use double_dragon_ii::hitgate::{
    self, invariant, ENTRY, EXIT_CLC, EXIT_SEC, PLAYER_SLOTS, SPAN_HI, SPAN_LO, STUB,
};
use double_dragon_ii::hitgate_grid::{
    contains_index, default_hitgate_grid_path, default_hitgate_live_path, judge_effective,
    page_for, plant_and_readback, point_verdict, read_hitgate_grid, read_hitgate_live, replay, Ctx,
    Effective, Grid, Layer,
};

fn grid() -> Grid {
    read_hitgate_grid(default_hitgate_grid_path())
}

fn layer<'a>(g: &'a Grid, id: &str) -> &'a Layer {
    g.layers
        .iter()
        .find(|l| l.head.id == id)
        .unwrap_or_else(|| panic!("layer {id} is missing from the golden"))
}

/// Golden-shape guard: if the file stops carrying the domain the contract
/// declares, every test below would quietly compare less than it claims to.
#[test]
fn grid_declares_the_domain_it_claims() {
    let g = grid();
    assert_eq!(g.head.contract, "dd2-hitgate-grid/v1");
    assert_eq!(g.head.batch, "P5c9");
    assert_eq!(g.head.gates_fail, 0, "producer gates failed");
    assert_eq!(g.head.gates_pass, 13, "the grid ships 13 gates");
    assert_eq!((g.head.entry, g.head.stub), (ENTRY, STUB));
    assert_eq!(g.head.span, (SPAN_LO, SPAN_HI));
    assert_eq!(g.head.exits, (EXIT_CLC, EXIT_SEC));
    assert_eq!(g.head.nodes.len(), 31, "31 decision nodes");
    assert_eq!(
        g.head.instr_starts, 96,
        "94 span instructions plus the stub"
    );
    assert_eq!(
        g.head.machine_exec, g.head.instr_starts,
        "the machine must have executed every instruction the golden lists"
    );
    assert!(
        g.cov.iter().all(|r| r.seen),
        "one instruction never executed"
    );
    let pts: usize = g.layers.iter().map(|l| l.head.n).sum();
    assert_eq!(pts, 134_672, "layer points");
    assert!(
        g.head.exec > pts,
        "head.exec also counts the reachability and hygiene probes"
    );
    let ids: Vec<&str> = g.layers.iter().map(|l| l.head.id.as_str()).collect();
    assert_eq!(
        ids,
        vec!["S", "W", "Qp", "Qpm", "Qe", "Qes", "C", "P", "M", "Tp", "Te", "H"]
    );
    assert_eq!(layer(&g, "C").head.n, 65_536, "kind layer is 256 x 256");
    assert_eq!(layer(&g, "M").head.n, 65_536, "epoch layer is 256 x 256");
    assert_eq!(layer(&g, "S").head.n, 256, "side layer sweeps $1A");
    assert_eq!(layer(&g, "W").head.n, 256, "wrap layer sweeps $1A");
    assert!(
        layer(&g, "W").head.zero_fill,
        "the wrap layer needs a zeroed page"
    );
    assert!(
        !layer(&g, "C").head.path,
        "the kind layer records verdicts only"
    );
}

/// The golden carries its own node table; this re-checks that the graph is
/// closed without taking the producer's word for it.
#[test]
fn node_table_is_a_closed_graph_over_the_span() {
    let g = grid();
    let starts: Vec<u16> = g.head.nodes.clone();
    assert!(starts.contains(&ENTRY), "the entry is a node");
    assert!(starts.contains(&STUB), "the stub is a node");
    const _: () = assert!(STUB < ENTRY, "the stub sits below the entry");
    for (i, a) in starts.iter().enumerate() {
        for t in [g.head.node_taken[i], g.head.node_next[i]]
            .into_iter()
            .flatten()
        {
            assert!(
                starts.contains(&t),
                "${a:04x} -> ${t:04x} is not a node start"
            );
        }
        match g.head.node_kinds[i].as_str() {
            "br" => assert!(
                g.head.node_taken[i].is_some() && g.head.node_next[i].is_some(),
                "branch ${a:04x} without both edges"
            ),
            "rts" => assert!(
                [STUB, EXIT_CLC, EXIT_SEC].contains(a),
                "node ${a:04x} claims to return but is not one of the three exits"
            ),
            _ => {}
        }
    }
    let in_span: usize = starts
        .iter()
        .zip(g.head.node_sizes.iter())
        .filter(|(a, _)| **a >= SPAN_LO && **a < SPAN_HI)
        .map(|(_, n)| usize::from(*n))
        .sum();
    assert_eq!(in_span, 94, "instruction counts over the span");
    assert_eq!(
        starts.iter().filter(|a| **a >= EXIT_CLC).count(),
        2,
        "two in-span RTS exits, plus the stub"
    );
}

/// The ROM category table travels inside the golden's raw window, so the model's
/// kind comparisons are re-done against bytes this test can see.
#[test]
fn category_table_header_is_the_recorded_one() {
    let g = grid();
    let cat = g.cat();
    assert_eq!(&cat[..8], &[0, 1, 2, 2, 3, 3, 3, 3]);
    let same: Vec<usize> = (0..256usize)
        .filter(|i| cat[*i] == hitgate::SAME_KIND_REFUSES)
        .collect();
    assert_eq!(
        same,
        vec![2, 3, 86, 205, 207],
        "indices >= 8 are code bytes: registered as pinned addresses, not as semantics"
    );
}

/// The core claim: every recorded point.
#[test]
fn model_matches_every_recorded_point() {
    let g = grid();
    let mut total = 0usize;
    for l in &g.layers {
        let r = replay(&g, l);
        assert_eq!(r.code_bad, 0, "verdict mismatch in {}: {:?}", r.id, r.first);
        assert_eq!(r.path_bad, 0, "path mismatch in {}: {:?}", r.id, r.first);
        total += r.n;
        assert_eq!(r.n, l.head.n);
    }
    assert_eq!(total, 134_672);
}

/// The reader rebuilds each point's memory from the declared recipe; the
/// producer counted the points where plants overwrote each other. If the two
/// counts drift apart, the reader is no longer describing the same inputs —
/// even if every verdict still happens to agree.
#[test]
fn reader_rebuilds_exactly_the_alias_points() {
    let g = grid();
    for l in &g.layers {
        let r = replay(&g, l);
        assert_eq!(
            r.alias, l.head.alias,
            "layer {}: reader counted {} alias points, producer counted {}",
            r.id, r.alias, l.head.alias
        );
    }
    let w = replay(&g, layer(&g, "W"));
    assert_eq!(w.alias, 4, "$C1/$D6/$D7/$F1 land $43+X on $04/$19/$1A/$34");
}

/// A machine-level invariant of the whole channel, checked on every point rather
/// than asserted from the disassembly.
#[test]
fn carry_is_exactly_the_low_three_bits_of_the_exit_byte() {
    let g = grid();
    let mut stubs = 0usize;
    for l in &g.layers {
        let r = replay(&g, l);
        assert_eq!(r.invariant_bad, 0, "layer {}", r.id);
        assert_eq!(r.stub_wrote_a_bit, 0, "a stub exit wrote a bit in {}", r.id);
        stubs += r.stub_points;
    }
    assert!(stubs > 800, "the SEC stub must actually occur: {stubs}");
}

/// The single most surprising point of the channel, checked on its own so that a
/// regression cannot hide inside the 134k loop: for `$1A = $C1`, `$43+X` *is*
/// `$04`, so the animation byte read at `$B159` is the byte the routine stored at
/// `$B14F` — with the low three bits cleared, which is no longer a bypass value.
///
/// The claim is about **which gate decides**, not about the exit class: with the
/// planted `#$6f` the point takes the gate-1a bypass, and once the routine has
/// read its own stored byte it walks past both bypass gates and is decided by the
/// gates behind them. Both halves are compared against the machine's own recorded
/// row, so this is the machine's verdict and not the model's opinion.
#[test]
fn zero_page_alias_reads_the_stored_byte_not_the_planted_one() {
    let g = grid();
    let l = layer(&g, "W");
    let base = Ctx {
        s04: 0x20,
        s19: 5,
        s1a: 6,
        h43: 0x6f,
        p44a: 6,
        m34: 0,
        ..Default::default()
    };
    // Control: the witness lands at `$49`, so the routine really does read `#$6f`
    // and gate 1a bypasses the shared tail.
    let (plain, plain_alias) = point_verdict(&g, l, &base);
    assert!(!plain_alias, "$43+$1A must not alias anything here");
    assert!(
        !plain.visits.contains(&hitgate::N_E_SELF),
        "the planted byte must take the bypass: {:?}",
        plain.visits
    );

    // The alias point: same planted witness, but `$43+X` has become `$04`.
    let mut ctx = base;
    ctx.s1a = 0xc1;
    let (v, alias) = point_verdict(&g, l, &ctx);
    assert!(alias, "$43+$1A must alias $04 here");
    assert!(
        v.visits.contains(&hitgate::N_E_SELF),
        "the read-after-write byte #$68 is not a bypass value, so gate 2 must be reached: {:?}",
        v.visits
    );
    // Second, independent witness that the plant became the state byte: bit 3 of
    // the exit byte can only come from `#$6f` sitting at `$04`, and the control
    // point (same planted witness, no alias) leaves no bit 3 behind. Whatever low
    // bits the exit byte has were written by the stations on the path.
    assert_eq!(
        plain.s04 & 0x08,
        0,
        "control: `$04` was never the witness byte"
    );
    assert_eq!(v.s04 & 0x08, 0x08, "alias: the witness byte *is* `$04`");
    assert_eq!(
        v.s04 & 0x02,
        0x02,
        "the low bits come from the W2 station, which the path says fired"
    );
    assert!(!v.visits.contains(&hitgate::N_WB1) || v.s04 & 0x02 != 0);
    assert!(!v.visits.contains(&hitgate::N_WB0) && v.s04 & 0x01 == 0);
    assert!(invariant(&v));

    // The W layer sweeps `$1A` over 0..=255, so the machine's row for this point
    // sits at index `$1A` itself.
    for (i, want) in [(0xc1usize, v), (6usize, plain)] {
        assert_eq!(want.s04, l.codes[i].s04, "alias point {i}: exit byte");
        assert_eq!(want.exit, l.codes[i].exit, "alias point {i}: exit");
        assert_eq!(want.steps, l.codes[i].steps, "alias point {i}: steps");
    }
}

/// Side selection is `cpx #$04` on the `$1A` **the machine actually has**, over all
/// 256 swept values, bit 7 and out-of-range slot numbers included.
///
/// "The `$1A` the machine actually has" is the read-back value, not the swept one:
/// in this layer the `$43+X` witness lands on `$1A` itself once (`$1A = $D7`, where
/// the planted `h43` is `#$00`), and that point is on the player side even though
/// the swept `$1A` is `$D7`. Judging the recorded path against the swept byte would
/// call that a side-split bug; it is the same zero-page wrap the W layer exists to
/// pin down, so it is counted separately here rather than hidden.
#[test]
fn side_split_is_the_carry_of_cpx_only() {
    let g = grid();
    let l = layer(&g, "S");
    let player_idx = format!("{:02x}", g.node_index(hitgate::N_P_FWD_A));
    let points = g.points(l);
    let mut machine_player = 0usize;
    let mut swept_player = 0usize;
    let mut aliased_1a = Vec::new();
    for (i, ctx) in points.iter().enumerate() {
        let mut mem = page_for(&g, l);
        let (eff, _) = plant_and_readback(&mut mem, ctx);
        let is_player = contains_index(&l.paths[i], &player_idx);
        assert_eq!(
            is_player,
            eff.g[2] < PLAYER_SLOTS,
            "$1A planted {:02x}, read back {:02x}, but the machine took the {} side",
            ctx.s1a,
            eff.g[2],
            if is_player { "player" } else { "enemy" }
        );
        machine_player += usize::from(is_player);
        swept_player += usize::from(ctx.s1a < PLAYER_SLOTS);
        if eff.g[2] != ctx.s1a {
            aliased_1a.push(ctx.s1a);
        }
    }
    assert_eq!(swept_player, PLAYER_SLOTS as usize, "$1A = 0..3");
    assert_eq!(
        aliased_1a,
        vec![0xd7],
        "exactly one swept value lands $43+X on $1A in this layer"
    );
    assert_eq!(
        machine_player,
        swept_player + aliased_1a.len(),
        "the wrap point joins the player side, and no other point moves"
    );
}

/// The live band: the same model over the calls the real game made.
#[test]
fn live_band_replays_without_a_single_disagreement() {
    let g = grid();
    let live = read_hitgate_live(default_hitgate_live_path());
    assert_eq!(live.contract, "dd2-hitgate-live/v1");
    assert_eq!(live.rom, g.head.rom, "live and grid must share one ROM");
    assert_eq!(live.mismatch_live, 0, "exit byte disagrees with the tape");
    assert_eq!(
        live.mismatch_model, 0,
        "model disagrees with the machine replay"
    );
    assert_eq!((live.g12_pass, live.g12_fail), (1, 0));
    assert_eq!(live.calls, 8_887);
    assert_eq!(
        live.uniq,
        live.rows.len(),
        "one row per distinct call context"
    );
    let names: Vec<&str> = live.tapes.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, vec!["advl4", "p12", "2p"]);
    let int: usize = live.tapes.iter().map(|t| t.int_window).sum();
    assert_eq!(int, 124, "calls inside an interrupt window are not judged");
    assert_eq!(
        live.calls + int,
        9_011,
        "judged plus unjudged must equal the call count P5b35 recorded for these tapes"
    );
    for t in &live.tapes {
        assert_eq!(
            (t.mismatch_live, t.mismatch_model),
            (0, 0),
            "tape {}",
            t.name
        );
        assert!(t.calls > 0, "tape {} replayed nothing", t.name);
    }
}

/// The Rust side replays the real call band itself.
///
/// The live golden's head already reports the producer's own mismatch counters, and
/// trusting those would make this test a restatement of the producer's arithmetic.
/// So this replays every one of the 2,242 distinct entry contexts through
/// [`double_dragon_ii::hitgate`] and compares against the `out`/`c`/`steps` the
/// **tape** recorded, i.e. against what the original program actually did — plus the
/// determinism witness the row count alone cannot give: no entry context ever
/// produced two different verdicts across the 8,887 calls.
#[test]
fn rust_replays_every_distinct_live_call() {
    let g = grid();
    let live = read_hitgate_live(default_hitgate_live_path());
    let mut calls = 0usize;
    let mut player = 0usize;
    let mut carry_set = 0usize;
    for r in &live.rows {
        let v = judge_effective(&g, &Effective { g: r.key });
        assert_eq!(v.s04, r.out, "live {:?} on {}: exit byte", r.key, r.tape);
        assert_eq!(
            u8::from(v.carry),
            r.c,
            "live {:?} on {}: carry",
            r.key,
            r.tape
        );
        assert_eq!(v.steps, r.steps, "live {:?} on {}: steps", r.key, r.tape);
        assert_eq!(r.mv, r.out, "replay disagrees with the tape on {}", r.tape);
        assert_eq!(r.mc, r.c, "replay carry differs on {}", r.tape);
        assert_eq!(
            r.conflict, 0,
            "entry context {:?} is not deterministic",
            r.key
        );
        assert!(invariant(&v), "live {:?} breaks the invariant", r.key);
        calls += r.n;
        player += usize::from(r.key[2] < PLAYER_SLOTS);
        carry_set += usize::from(r.c == 1);
    }
    assert_eq!(
        calls, live.calls,
        "occurrences must add up to the call count"
    );
    assert!(player > 0 && carry_set > 0 && carry_set < live.rows.len());
    assert_eq!(
        live.rows
            .iter()
            .filter(|r| r.key[2] >= 2 * PLAYER_SLOTS)
            .count(),
        0,
        "no real call passes a slot number the seven slots cannot supply"
    );
}

// ===========================================================================
// P5c33 — P5b81's high-slot arm readings, as a citation register
//
// Nothing below replays a byte: `tapes/` carries no forced-arm golden, so these
// tests check a register of citations against its own shape. See
// [`double_dragon_ii::golden_audit::HighSlotProbe`] for what the three readings
// are and what they are not allowed to become.
// ===========================================================================

use double_dragon_ii::golden_audit::{
    highslot_probe_findings, highslot_probe_golden_name, HighSlotFinding, HighSlotProbe,
    HIGHSLOT_BANNED_WORDS, HIGHSLOT_PROBES,
};

/// One row with one field replaced, so a check can be shown to have teeth without
/// editing the shipped register.
fn probe_with(mut row: HighSlotProbe, f: impl FnOnce(&mut HighSlotProbe)) -> HighSlotProbe {
    f(&mut row);
    row
}

/// Swap one row of the shipped register for a modified copy of itself.
fn probes_with(target: usize, row: HighSlotProbe) -> Vec<HighSlotProbe> {
    HIGHSLOT_PROBES
        .iter()
        .map(|r| if r.band == target { row } else { *r })
        .collect()
}

/// The shipped register is internally consistent and carries the three negatives it
/// exists to carry: nothing natural reaches the high arm, the `bit 0` station never
/// runs, the match leg is never reached.
#[test]
fn the_probe_register_is_consistent_and_keeps_its_three_negatives() {
    assert_eq!(
        highslot_probe_findings(HIGHSLOT_PROBES),
        Vec::new(),
        "every row accounts for its own passages"
    );
    assert_eq!(HIGHSLOT_PROBES.len(), 4, "P5b81 forced four bands");
    for row in HIGHSLOT_PROBES {
        assert_eq!(row.bit0_station_hits, 0, "band {}", row.band);
        assert_eq!(row.match_leg_hits, 0, "band {}", row.band);
        assert_eq!(row.natural_high_brackets, 0, "band {}", row.band);
        assert!(row.forced > 0, "band {}", row.band);
        if row.all_via_first_leg {
            assert_eq!(
                row.goes_deeper, 0,
                "band {} claims one leg took everything yet went deeper",
                row.band
            );
            assert_eq!(row.bit1_station_hits, 0, "band {}", row.band);
        }
    }
    // 10,085 is P5b81 §4's own total: the register sums to it, so a row cannot be
    // quietly rewritten to a narrower run.
    assert_eq!(
        HIGHSLOT_PROBES.iter().map(|r| r.forced).sum::<usize>(),
        10_085
    );
}

/// Reading 1 is the licence for not modelling the high arm: no baseline call ever
/// supplied `$1a >= 4`. A row that reports one is not a typo to be averaged away —
/// it says the arm has natural samples, so exactly this leg reddens.
#[test]
fn a_natural_high_sample_reddens_the_licence_leg_alone() {
    let got = highslot_probe_findings(&probes_with(
        0,
        probe_with(HIGHSLOT_PROBES[0], |r| r.natural_high_brackets = 1),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::NaturalHighSampleSeen {
            band: 0,
            brackets: 1
        }]
    );
}

/// Reading 3: the `bit 0` station is a zero over 10,085 forced passages and the
/// baseline alike. A single hit on the register kills that reading, and nothing else.
#[test]
fn bit_zero_never_ran_and_a_hit_reddens_that_leg_alone() {
    for row in HIGHSLOT_PROBES {
        assert_eq!(row.bit0_station_hits, 0, "band {}", row.band);
    }
    let got = highslot_probe_findings(&probes_with(
        3,
        probe_with(HIGHSLOT_PROBES[3], |r| r.bit0_station_hits = 1),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::Bit0StationExecuted { band: 3, hits: 1 }]
    );
    let got = highslot_probe_findings(&probes_with(
        2,
        probe_with(HIGHSLOT_PROBES[2], |r| r.match_leg_hits = 4),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::MatchLegReached { band: 2, hits: 4 }],
        "the match leg is a reading of its own, not a bit 0 count"
    );
}

/// The claim is cross-band ("on all four bands the arm's first gate bounced
/// everything"), so deleting a row must not be able to narrow it silently.
#[test]
fn dropping_a_probe_band_reddens_the_coverage_leg_alone() {
    let kept: Vec<HighSlotProbe> = HIGHSLOT_PROBES
        .iter()
        .filter(|r| r.band != 2)
        .copied()
        .collect();
    assert_eq!(
        highslot_probe_findings(&kept),
        vec![HighSlotFinding::ProbeBandMissing { band: 2 }]
    );
}

/// The poke never let the field itself pick the high arm: every histogram sums back
/// to the forced passages, and no value reaches the `#$4` branch constant. Both halves
/// need teeth, because the sum alone would let a `$04` value in through a matching
/// subtraction.
#[test]
fn the_probe_field_never_itself_selects_the_high_arm() {
    for row in HIGHSLOT_PROBES {
        let sum: usize = row.field_histogram.iter().map(|(_, n)| n).sum();
        assert_eq!(sum, row.forced, "band {}", row.band);
        assert!(
            row.field_histogram.iter().all(|(v, _)| *v < 4),
            "band {}",
            row.band
        );
    }
    // Same total, one value past the branch: only the high-value half fires.
    let got = highslot_probe_findings(&probes_with(
        1,
        probe_with(HIGHSLOT_PROBES[1], |r| {
            r.field_histogram = &[(2, 1534), (4, 1)]
        }),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::ProbeFieldHistogramGone {
            band: 1,
            sum: 1535,
            forced: 1535,
            high_value: Some(4),
        }]
    );
    // Same values, one passage lost: only the sum half fires.
    let got = highslot_probe_findings(&probes_with(
        1,
        probe_with(HIGHSLOT_PROBES[1], |r| {
            r.field_histogram = &[(2, 892), (3, 642)]
        }),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::ProbeFieldHistogramGone {
            band: 1,
            sum: 1534,
            forced: 1535,
            high_value: None,
        }]
    );
}

/// Passages have to go somewhere, and a station inside the deeper arm needs a passage
/// to be standing in. Both are accounting legs, and each has its own class so a fix
/// to one cannot mask the other.
#[test]
fn the_accounting_and_deeper_station_legs_fire_apart() {
    let got = highslot_probe_findings(&probes_with(
        3,
        probe_with(HIGHSLOT_PROBES[3], |r| r.exits_sec = 5_697),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::ProbeAccountingGone {
            band: 3,
            sec: 5_697,
            deeper: 0,
            forced: 5_698
        }]
    );
    let got = highslot_probe_findings(&probes_with(
        0,
        probe_with(HIGHSLOT_PROBES[0], |r| r.bit1_station_hits = 3),
    ));
    assert_eq!(
        got,
        vec![HighSlotFinding::DeeperStationWithoutPassage { band: 0, hits: 3 }],
        "band 0 never entered the deeper arm, so it can hold no station hit"
    );
}

/// The words the register may not carry, checked over every string it holds. This is
/// the executable form of P5b81 §8: the arm's match semantics, whose side a slot is,
/// and the entry-count side effect of the poke are not readings.
#[test]
fn no_probe_row_carries_a_banned_word() {
    for row in HIGHSLOT_PROBES {
        for text in [row.tape, row.cites] {
            let low = text.to_ascii_lowercase();
            for word in HIGHSLOT_BANNED_WORDS {
                assert!(
                    !low.contains(&word.to_ascii_lowercase()),
                    "band {} carries {word:?} in {text:?}: P5b81 lists it as unread",
                    row.band,
                );
            }
        }
    }
    // The check itself has teeth: a row rewritten into a semantics sentence trips it.
    let bad = probe_with(HIGHSLOT_PROBES[0], |r| {
        r.cites = "P5b81 §4; the arm means the enemy side is locked"
    });
    let hits: Vec<&str> = HIGHSLOT_BANNED_WORDS
        .iter()
        .filter(|w| bad.cites.to_ascii_lowercase().contains(&w.to_lowercase()))
        .copied()
        .collect();
    assert_eq!(
        hits,
        vec!["means", "enemy"],
        "the banned list matched: {hits:?}"
    );
}

/// A row with no document behind it is a number with no author.
#[test]
fn a_probe_without_a_document_reddens() {
    let got = highslot_probe_findings(&probes_with(
        1,
        probe_with(HIGHSLOT_PROBES[1], |r| r.cites = "   "),
    ));
    assert_eq!(got, vec![HighSlotFinding::ProbeWithoutCitation { band: 1 }]);
}

/// The retirement watch: it must fire on the forced-arm goldens that do not exist yet
/// and must not fire on the gate goldens that do.
#[test]
fn the_retirement_watch_hits_forced_arms_and_misses_the_shipped_goldens() {
    for landed in [
        "hitgate_hislot_band2_v1.jsonl",
        "hitgate_forced_arm_v1.jsonl",
    ] {
        assert!(highslot_probe_golden_name(landed), "watch misses {landed}");
    }
    for shipped in [
        "dd2_hitgate_grid_v1.jsonl",
        "dd2_hitgate_live_v1.jsonl",
        "trace_play1_v6.jsonl",
        "dd2_rowhandler_live_v1.jsonl",
    ] {
        assert!(
            !highslot_probe_golden_name(shipped),
            "watch fires on {shipped}, which records the gate as the program ran it"
        );
    }
    let names: Vec<String> = std::fs::read_dir(default_hitgate_grid_path().parent().unwrap())
        .expect("tapes dir readable")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| highslot_probe_golden_name(name))
        .collect();
    assert!(
        names.is_empty(),
        "a forced-arm golden has landed ({names:?}): these rows stop being citations"
    );
}
