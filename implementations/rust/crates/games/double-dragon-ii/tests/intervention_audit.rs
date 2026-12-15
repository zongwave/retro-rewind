//! P5c31 — the pinned bit-7 intervention legs of the page-12 scan chain, read as
//! what they are: **four points on one band, one slot, one bit at a time**.
//!
//! The forensic line's P5b76 flipped `$43,x`'s bit 7 at the decision station and
//! the routing followed in both directions. That is the first L3 claim this crate
//! has ever been handed, and the temptation it creates is the whole subject of
//! this file: to write "bit 7 decides routing" as if it were a property of the
//! game. The register in
//! [`double_dragon_ii::golden_audit::INTERVENTION_LEGS`] keeps the claim at the
//! reach that earned it, and this file splits each leg in half:
//!
//! * **the input side is measured here.** [`replayed_pre_byte`] walks the `rw`
//!   channel and returns the byte the slot held going into the leg's frame. On all
//!   five legs it equals the cited byte, so the "same low seven bits, both flag
//!   values" contrast is anchored on bytes this crate re-derives. A leg that
//!   quietly moved the low seven bits — swapping the handler while claiming to flip
//!   the flag, which is exactly the mistake P5b74 §3 makes available — reddens.
//! * **the routing side is cited.** The poke lands on `ph$18084`, a station no
//!   channel in `tapes/` is hooked at: `rd` records the *page-6* site. Checking the
//!   window counts here would mean rebuilding the bracket stack, i.e. modelling the
//!   scanner, which the standing ruling refuses. The window numbers are therefore
//!   coherence-checked (direction against the flag, delta of one) and not
//!   re-derived, and one test below exists solely to keep that asymmetry visible.
//!
//! What this file does **not** prove, stated once and meant throughout:
//!
//! * that bit 7 decides anything about motion. P5b76 §9 refuses it: the gate it
//!   tested is scan routing, while the kernel's entry is decided by whether the
//!   handler body carries a motion tail (P5b57). The six secondary differences on
//!   `V_ang` are angle-writer effects with `d == 0` — nothing moved on screen.
//! * anything about bands 1/2/3 **from the register above**: no leg there has bytes
//!   this crate can replay, so those readings live in
//!   [`double_dragon_ii::golden_audit::INTERVENTION_CONTRASTS`] as citations, and
//!   section 7 of this file checks them for shape only. The split is the point: band 0
//!   legs have their input side re-derived from `rw`, and a cited byte must never be
//!   counted as a replayed one ([`tape_channel_for_band`] keeps the two registers
//!   apart, and [`no_contrast_band_has_a_channel_and_the_directory_agrees`] watches
//!   `tapes/` so that a golden landing for band 1/2/3 turns that split red instead of
//!   letting the citation quietly become a measurement). What those cited rows say,
//!   and what they refuse to say, is section 7's business; slot 1 appears only there.
//! * why the flag holds the value it does: the writers of bit 7 are P5b76's own
//!   next question, unasked here.
//! * that the golden is a faithful recording. The byte replay is a relation
//!   between channels of one file.

use double_dragon_ii::golden_audit::{
    gate_read_channel_for_tape, intervention_contrast_findings, intervention_findings,
    replayed_pre_byte, scan_gate_bit5_findings, tape_channel_for_band, tapes_dir, Bit5Poke,
    Bit5ScanSet, BodyClass, ContrastFinding, ContrastRole, InterventionContrast,
    InterventionFinding, InterventionLeg, ScanGateBit5Finding, CONTRAST_BANDS, DISPATCH_CHAINS,
    INTERVENTION_CONTRASTS, INTERVENTION_LEGS, SCAN_GATE_BIT5, SCAN_GATE_BIT5_SETS,
    SCAN_GATE_BIT5_TAPES, SCAN_GATE_FIELD_BASE,
};
use double_dragon_ii::trace::{default_trace_v6_path, read_index_channel, IndexChannel};
use std::sync::OnceLock;

/// Band 0's published window start, the same cut every band-0 reading here uses.
const BAND_FROM: u64 = 3227;

/// The v6 golden, read once for the whole suite.
fn live() -> &'static IndexChannel {
    static LIVE: OnceLock<IndexChannel> = OnceLock::new();
    LIVE.get_or_init(|| read_index_channel(default_trace_v6_path()))
}

/// The register as the crate ships it, quiet.
fn baseline_is_quiet() {
    let findings = intervention_findings(&live().rows, INTERVENTION_LEGS);
    assert!(findings.is_empty(), "baseline: {findings:?}");
}

/// Replace one leg's bytes, keeping the rest of the register.
fn with_leg_bytes(id: &str, prior: u8, written: u8) -> Vec<InterventionLeg> {
    INTERVENTION_LEGS
        .iter()
        .map(|leg| {
            if leg.id == id {
                InterventionLeg {
                    prior,
                    written,
                    ..*leg
                }
            } else {
                *leg
            }
        })
        .collect()
}

/// Drop one leg from the register.
fn without_leg(id: &str) -> Vec<InterventionLeg> {
    INTERVENTION_LEGS
        .iter()
        .filter(|leg| leg.id != id)
        .copied()
        .collect()
}

/// Move one leg's frame bucket, keeping its bytes.
fn with_leg_frame(id: &str, frame: u64) -> Vec<InterventionLeg> {
    INTERVENTION_LEGS
        .iter()
        .map(|leg| {
            if leg.id == id {
                InterventionLeg { frame, ..*leg }
            } else {
                *leg
            }
        })
        .collect()
}

/// Replace one leg's window counts.
fn with_leg_windows(id: &str, before: usize, after: usize) -> Vec<InterventionLeg> {
    INTERVENTION_LEGS
        .iter()
        .map(|leg| {
            if leg.id == id {
                InterventionLeg {
                    windows_before: before,
                    windows_after: after,
                    ..*leg
                }
            } else {
                *leg
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 1. the input side, measured here
// ---------------------------------------------------------------------------

/// Every leg's cited byte at the station is the byte the `rw` channel replays for
/// that slot going into that frame — five for five, including the control. This is
/// the half of an intervention this crate can check without hooking anything new.
#[test]
fn every_legs_byte_at_the_station_is_on_the_write_channel() {
    baseline_is_quiet();
    let rows = &live().rows;
    let mut replayed = Vec::new();
    for leg in INTERVENTION_LEGS {
        let got = replayed_pre_byte(rows, leg.slot, leg.frame);
        assert_eq!(
            got,
            Some(leg.prior),
            "{} cites 0x{:02x} at frame {} but the write channel says {got:?}",
            leg.id,
            leg.prior,
            leg.frame
        );
        replayed.push((leg.id, leg.prior));
    }
    assert_eq!(replayed.len(), 5, "the register lost a leg: {replayed:?}");
}

/// The replay has teeth, and on the frame as well as on the bytes: the byte
/// `U_land` cites is the one written two frames earlier, so sliding that leg back
/// to f3758 lands it on the value written inside the bucket it now claims. The
/// leg's shape stays intact — still one bit, still paired — so the byte report
/// fires alone and names the byte the channel replays instead of swallowing the
/// difference. A leg's frame is part of its evidence, not decoration.
#[test]
fn a_leg_at_the_wrong_frame_reports_the_byte_the_channel_replays() {
    assert_eq!(replayed_pre_byte(&live().rows, 0, 3_758), Some(0x19));
    let findings = intervention_findings(&live().rows, &with_leg_frame("U_land", 3_758));
    assert_eq!(
        findings,
        vec![InterventionFinding::LegPreNotOnTheTape {
            leg: "U_land",
            cited: 0x99,
            replayed: Some(0x19),
        }],
        "the leg's frame is part of its evidence"
    );
}

/// A leg whose slot has no recorded earlier write says so instead of defaulting:
/// the golden carries no prehistory before its recorder starts, so `None` is that
/// leg's claim about a range nothing here can check.
#[test]
fn a_leg_before_any_recorded_write_reports_no_byte_rather_than_zero() {
    let rows = live().rows.clone();
    let mut leg = InterventionLeg {
        id: "before_the_recorder",
        frame: 10,
        slot: 0,
        prior: 0xff,
        written: 0x7f,
        windows_before: 1,
        windows_after: 0,
        handler: "nobody",
        inert: false,
        cites: "fixture",
    };
    let first_written = rows
        .iter()
        .find(|row| row.writes.iter().any(|w| w.slot == 0))
        .expect("the golden carries slot-0 writes")
        .frame;
    assert!(
        first_written > 1,
        "the boot writes land at f4: {first_written}"
    );
    leg.frame = first_written - 1;
    assert_eq!(replayed_pre_byte(&rows, 0, leg.frame), None);
    let findings = intervention_findings(&rows, &[leg]);
    assert!(
        findings.contains(&InterventionFinding::LegPreNotOnTheTape {
            leg: "before_the_recorder",
            cited: 0xff,
            replayed: None,
        }),
        "a missing byte must be reported as missing: {findings:?}"
    );
}

// ---------------------------------------------------------------------------
// 2. the shape P5b76 earned, and the mistake it forecloses
// ---------------------------------------------------------------------------

/// The authorized shape, and only this shape: **the same low seven bits under both
/// flag values, with the routing the other way**. Both pairs hold it — low seven
/// 25 with one window either side two frames apart, and low seven 18 with the
/// angle-handler on both legs — and each pair names one handler, so the flag moved
/// and the handler did not.
#[test]
fn each_pair_holds_one_low_seven_bits_one_handler_and_both_flag_values() {
    baseline_is_quiet();
    let active: Vec<&InterventionLeg> = INTERVENTION_LEGS.iter().filter(|l| !l.inert).collect();
    assert_eq!(active.len(), 4, "four interventions plus one control");
    for low7 in [25u8, 18u8] {
        let legs: Vec<&InterventionLeg> = active
            .iter()
            .copied()
            .filter(|l| l.prior & 0x7f == low7)
            .collect();
        assert_eq!(legs.len(), 2, "low seven {low7} needs both directions");
        let handlers: Vec<&str> = legs.iter().map(|l| l.handler).collect();
        assert_eq!(
            handlers[0], handlers[1],
            "one handler per pair: {handlers:?}"
        );
        let flags: Vec<bool> = legs.iter().map(|l| l.written & 0x80 != 0).collect();
        assert_ne!(
            flags[0], flags[1],
            "a pair that moved the flag needs both values"
        );
        for leg in &legs {
            assert_eq!(leg.slot, 0, "the reach is slot 0: {leg:?}");
            assert!(leg.frame >= BAND_FROM, "band 0's window: {leg:?}");
        }
    }
}

/// Drop one direction and the pair claim dies: what remains is a one-sided
/// observation, which is the reading P5b75 already had and not an intervention.
#[test]
fn one_direction_alone_is_not_an_intervention() {
    let findings = intervention_findings(&live().rows, &without_leg("V_land"));
    assert_eq!(
        findings,
        vec![InterventionFinding::LegPairMissing {
            low7: 25,
            present: "cleared"
        }],
        "removing the to-1 leg must cost exactly the pair it completed"
    );
}

/// The mistake the two-field byte invites: change the low seven bits and the
/// handler changes, whatever the flag does. The register refuses the shape before
/// anything is read from it, and does so for both directions of the mistake.
#[test]
fn moving_the_handler_instead_of_the_flag_reddens_in_both_directions() {
    // 0x99 -> 0x18 moves bit 7 *and* one low bit: the handler changed, which is a
    // claim about the other field of the same byte.
    let findings = intervention_findings(&live().rows, &with_leg_bytes("U_land", 0x99, 0x18));
    assert_eq!(
        findings,
        vec![InterventionFinding::LegFlipsMoreThanBit7 {
            leg: "U_land",
            xor: 0x81
        }],
        "one bit of the low seven is a different handler, not a different flag"
    );
    let findings = intervention_findings(&live().rows, &with_leg_bytes("V_ang", 0x12, 0x93));
    assert_eq!(
        findings,
        vec![InterventionFinding::LegFlipsMoreThanBit7 {
            leg: "V_ang",
            xor: 0x81
        }],
        "and the to-1 legs are checked just as hard: the delta is signed for that reason"
    );
}

/// Read the routing backwards and the coherence check fires: the flag written
/// decides which way the window count moves, by exactly one, because a poke acts on
/// one pass and is restored before the handler runs.
#[test]
fn routing_read_the_wrong_way_reddens() {
    let findings = intervention_findings(&live().rows, &with_leg_windows("U_land", 0, 1));
    assert_eq!(
        findings,
        vec![InterventionFinding::RoutingAgainstTheFlag {
            leg: "U_land",
            bit_set: false,
            before: 0,
            after: 1,
        }],
        "clearing the flag cannot open a window"
    );
    // Two windows moved is a different claim: the poke was scoped to one pass.
    let findings = intervention_findings(&live().rows, &with_leg_windows("V_ang", 0, 2));
    assert_eq!(
        findings,
        vec![InterventionFinding::RoutingAgainstTheFlag {
            leg: "V_ang",
            bit_set: true,
            before: 0,
            after: 2,
        }],
        "a delta of two is not one scan pass"
    );
}

// ---------------------------------------------------------------------------
// 3. the control leg: the only reading that the machinery has no effect of its own
// ---------------------------------------------------------------------------

/// Exactly one control leg, and it is inert in both senses: the same byte in and
/// out, and no window moved. P5b76 §4 reports the stronger form — its jsonl is
/// byte-identical to the baseline, same sha256 — which is why this leg exists at
/// all: without it every intervention reading would carry the poke's own footprint.
#[test]
fn the_control_leg_is_inert_and_unique() {
    baseline_is_quiet();
    let controls: Vec<&InterventionLeg> = INTERVENTION_LEGS.iter().filter(|l| l.inert).collect();
    assert_eq!(controls.len(), 1, "one control, not zero and not two");
    let control = controls[0];
    assert_eq!(control.prior, control.written, "inert means the same byte");
    assert_eq!(
        control.windows_before, control.windows_after,
        "inert means nothing moved"
    );
}

/// Make the control non-inert and it stops being a control.
#[test]
fn a_control_that_is_not_inert_stops_being_a_control() {
    let findings = intervention_findings(&live().rows, &with_leg_bytes("N_inert", 0x19, 0x99));
    assert_eq!(
        findings,
        vec![InterventionFinding::ControlLegNotInert { leg: "N_inert" }],
        "a control that flips the flag is an unlabelled sixth intervention"
    );
}

// ---------------------------------------------------------------------------
// 4. the asymmetry itself: what stays cited, on purpose
// ---------------------------------------------------------------------------

/// The routing half of every leg is cited, and the register says why rather than
/// hiding it: the chain the poke landed on is the one this crate has **no** channel
/// for. If a `rd`-like channel for it ever appears, `bit7_gate_findings` stops
/// allowing a cited-only row, and this test's premise has to be re-argued in front
/// of a human rather than quietly upgraded.
#[test]
fn the_poked_chain_is_the_one_this_crate_cannot_observe() {
    let c12 = DISPATCH_CHAINS
        .iter()
        .find(|c| c.key == "C12")
        .expect("the register keeps both chains");
    assert_eq!(
        c12.observed_by, None,
        "the leg register cites routing counts for a chain this crate now reads: \
         re-derive the row instead of citing it"
    );
    let c6 = DISPATCH_CHAINS
        .iter()
        .find(|c| c.key == "C6")
        .expect("the register keeps both chains");
    assert_eq!(
        c6.observed_by,
        Some("rd"),
        "rd is the page-6 station: it is not a witness for a poke at ph$18084"
    );
}

/// The register is not a rule and says so on every row: each leg names the document
/// and section it was read from, and no leg names a band this crate can check or a
/// slot outside the reach P5b76 §8 pinned.
#[test]
fn every_leg_names_its_source_and_stays_inside_the_pinned_reach() {
    assert!(
        INTERVENTION_LEGS.len() >= 5,
        "{} legs: the register is thinner than the batch that produced it",
        INTERVENTION_LEGS.len()
    );
    for leg in INTERVENTION_LEGS {
        assert!(!leg.cites.trim().is_empty(), "{} cites nothing", leg.id);
        assert!(leg.cites.contains("P5b76"), "{}: {}", leg.id, leg.cites);
        assert_eq!(leg.slot, 0, "{}: the reach is slot 0", leg.id);
        assert!(leg.frame >= BAND_FROM, "{}: outside band 0", leg.id);
        assert!(
            !leg.handler.trim().is_empty(),
            "{} names no handler",
            leg.id
        );
    }
}

// ---------------------------------------------------------------------------
// 7. the cross-band contrast register (P5c32, on P5b77's readings)
// ---------------------------------------------------------------------------
//
// Everything below is about a register this crate cannot measure: bands 1/2/3 have
// no golden in `tapes/`, so the legs are copied out of the forensic line's own pin
// file and their numbers are citations. That is precisely why the tests here check
// *shape and separation* rather than bytes, and why one of them
// ([`no_contrast_band_has_a_channel_and_the_directory_agrees`]) watches the
// directory itself: the day a `tape_long` / `tape_bot9` / `tape_advance_p1` golden
// lands, those rows stop being citations and have to move to the register whose
// bytes get replayed.

/// Does this `tapes/` file name look like a recorded golden for one of the
/// contrast bands? Kept as a function so the test can show the watchlist has teeth
/// against names it cannot wait for, instead of only asserting that today's
/// directory happens to be quiet.
fn band_golden_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".jsonl") && (n.contains("long") || n.contains("bot9") || n.contains("advance"))
}

/// Helper: the register with one row's band replaced and the original kept, so the
/// band set still covers 1/2/3 and only the separation rule can fire.
fn with_extra_contrast_on_band(band: usize, new_band: usize) -> Vec<InterventionContrast> {
    let mut out: Vec<InterventionContrast> = INTERVENTION_CONTRASTS.to_vec();
    let row = INTERVENTION_CONTRASTS
        .iter()
        .find(|row| row.band == band)
        .copied()
        .expect("the register carries a row for that band");
    out.push(InterventionContrast {
        band: new_band,
        ..row
    });
    out
}

/// Helper: the register without one band's row.
fn without_contrast_band(band: usize) -> Vec<InterventionContrast> {
    INTERVENTION_CONTRASTS
        .iter()
        .copied()
        .filter(|row| row.band != band)
        .collect()
}

/// Helper: one row's body replaced.
fn with_contrast_body(band: usize, body: BodyClass, diffs: usize) -> Vec<InterventionContrast> {
    INTERVENTION_CONTRASTS
        .iter()
        .map(|row| {
            if row.band == band {
                InterventionContrast {
                    body,
                    state_secondary_diffs: diffs,
                    ..*row
                }
            } else {
                *row
            }
        })
        .collect()
}

/// Helper: one row's control leg no longer proven.
fn without_inert_proof(band: usize) -> Vec<InterventionContrast> {
    INTERVENTION_CONTRASTS
        .iter()
        .map(|row| {
            if row.band == band {
                InterventionContrast {
                    inert_stream_identical: false,
                    ..*row
                }
            } else {
                *row
            }
        })
        .collect()
}

/// Helper: one leg's bytes replaced inside its row's register.
fn with_contrast_leg_bytes(
    band: usize,
    id: &str,
    prior: u8,
    written: u8,
) -> Vec<InterventionContrast> {
    INTERVENTION_CONTRASTS
        .iter()
        .map(|row| {
            if row.band != band {
                return *row;
            }
            let mut legs = row.legs;
            for leg in legs.iter_mut() {
                if leg.id == id {
                    leg.prior = prior;
                    leg.written = written;
                }
            }
            InterventionContrast { legs, ..*row }
        })
        .collect()
}

/// Helper: one leg's role relabelled.
fn with_contrast_leg_role(band: usize, id: &str, role: ContrastRole) -> Vec<InterventionContrast> {
    INTERVENTION_CONTRASTS
        .iter()
        .map(|row| {
            if row.band != band {
                return *row;
            }
            let mut legs = row.legs;
            for leg in legs.iter_mut() {
                if leg.id == id {
                    leg.role = role;
                }
            }
            InterventionContrast { legs, ..*row }
        })
        .collect()
}

/// The register as shipped: quiet, three bands, three legs apiece.
#[test]
fn the_cross_band_register_ships_quiet_and_covers_every_band() {
    assert!(
        intervention_contrast_findings(INTERVENTION_CONTRASTS).is_empty(),
        "baseline: {:?}",
        intervention_contrast_findings(INTERVENTION_CONTRASTS)
    );
    let mut bands: Vec<usize> = INTERVENTION_CONTRASTS.iter().map(|row| row.band).collect();
    bands.sort_unstable();
    assert_eq!(bands, CONTRAST_BANDS.to_vec(), "the register's band set");
    for row in INTERVENTION_CONTRASTS {
        assert_eq!(row.legs.len(), 3, "band {} leg count", row.band);
    }
}

/// The separation this register exists for, checked two ways: the predicate says a
/// contrast band has nothing to replay, and the directory agrees that nothing is
/// there to replay. A golden for one of these bands turns the second half red,
/// which is the intended retirement trigger for the row.
#[test]
fn no_contrast_band_has_a_channel_and_the_directory_agrees() {
    assert_eq!(tape_channel_for_band(0), Some("rw"));
    for band in CONTRAST_BANDS {
        assert_eq!(
            tape_channel_for_band(band),
            None,
            "band {} must have no channel while it sits in the contrast register",
            band
        );
    }
    let names: Vec<String> = std::fs::read_dir(tapes_dir())
        .expect("tapes dir readable")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| band_golden_name(name))
        .collect();
    assert!(
        names.is_empty(),
        "a band 1/2/3 golden has landed ({names:?}): those contrast rows are no longer \
         citations, move them into INTERVENTION_LEGS where their bytes get replayed"
    );
    // The watchlist needs teeth of its own: the names such a golden would arrive
    // under are matched, while the files that are really in that directory - band 0's
    // goldens and the recorder inputs for these same three bands - are not.
    for landed in [
        "trace_long_v6.jsonl",
        "trace_bot9_v6.jsonl",
        "tape_advance_p1_v6.jsonl",
    ] {
        assert!(band_golden_name(landed), "watchlist misses {landed}");
    }
    for live in [
        "trace_play1_v6.jsonl",
        "tape_play1.json",
        "tape_long.json",
        "tape_bot9.json",
        "tape_advance_p1.json",
    ] {
        assert!(
            !band_golden_name(live),
            "watchlist would fire on {live}, which is not a recorded band golden"
        );
    }
}

/// Both body classes have to be on the register. With only the writing body the
/// gate reads as a state effect; with only the bare one it reads as moving nothing.
/// P5b77 has both, and that is what makes "routing is not state" measured.
#[test]
fn both_body_classes_are_registered() {
    let bare = INTERVENTION_CONTRASTS
        .iter()
        .filter(|row| row.body == BodyClass::BareReturn)
        .count();
    let writer = INTERVENTION_CONTRASTS
        .iter()
        .filter(|row| matches!(row.body, BodyClass::WritesField { .. }))
        .count();
    assert!(bare >= 1 && writer >= 1, "bare {bare}, writer {writer}");
    assert!(
        intervention_contrast_findings(&with_contrast_body(
            2,
            BodyClass::BareReturn,
            INTERVENTION_CONTRASTS[1].state_secondary_diffs,
        ))
        .contains(&ContrastFinding::ContrastBodyClassMissing {
            class: "body writing a named field"
        }),
        "deleting the only writing body must be caught"
    );
}

/// The red line P5b77 §8 rule 3 draws: what the gate reaches is the angle. No
/// string in a contrast may name the distance field, because the distance has its
/// own load stations and its lifecycle is not closed (R-MOVE-2 unnamed).
#[test]
fn a_writing_body_never_names_the_distance_field() {
    for row in INTERVENTION_CONTRASTS {
        if let BodyClass::WritesField { station, field } = row.body {
            for text in [station, field, row.cites] {
                let low = text.to_ascii_lowercase();
                assert!(
                    !low.contains("0316") && !low.contains("dist"),
                    "band {} cites the distance ({:?}): the pinned chain moves the angle only",
                    row.band,
                    text
                );
            }
        }
    }
    let mut seen_writer = false;
    for row in INTERVENTION_CONTRASTS {
        if let BodyClass::WritesField { field, .. } = row.body {
            seen_writer = true;
            assert!(
                field.contains("030f"),
                "the writing body should name the angle byte, got {field}"
            );
        }
    }
    assert!(
        seen_writer,
        "at least one row must name what its window writes"
    );
}

/// Three legs per band, each role exactly once. The control leg is not optional:
/// it is the only reading saying the poke machinery moved nothing of its own.
#[test]
fn every_contrast_carries_set_clear_and_inert_exactly_once() {
    for row in INTERVENTION_CONTRASTS {
        for role in ContrastRole::ALL {
            let hits = row.legs.iter().filter(|leg| leg.role == role).count();
            assert_eq!(hits, 1, "band {} role {}", row.band, role.label());
        }
    }
    let findings =
        intervention_contrast_findings(&with_contrast_leg_role(2, "U18", ContrastRole::Set));
    assert!(
        findings.contains(&ContrastFinding::ContrastLegMissing {
            band: 2,
            role: "clear"
        }),
        "losing the clear leg must be caught: {findings:?}"
    );
}

/// Each leg moves the flag and nothing else: xor 0x80 on the active legs, xor 0 on
/// the control, and every leg's low seven bits are the row's. A leg that changed
/// the low bits changed the handler, which is a different experiment (P5b74 §3).
#[test]
fn the_leg_shape_is_the_flag_and_the_rows_low_bits() {
    for row in INTERVENTION_CONTRASTS {
        for leg in &row.legs {
            let xor = leg.prior ^ leg.written;
            let owed = if leg.role == ContrastRole::Inert {
                0
            } else {
                0x80
            };
            assert_eq!(xor, owed, "band {} leg {} xor", row.band, leg.id);
            assert_eq!(
                leg.written & 0x7f,
                row.low7,
                "band {} leg {} handler bits",
                row.band,
                leg.id
            );
            assert_eq!(leg.slot, row.slot, "band {} leg {} slot", row.band, leg.id);
        }
    }
    let findings = intervention_contrast_findings(&with_contrast_leg_bytes(2, "V18", 0x12, 0x93));
    assert_eq!(
        findings,
        vec![ContrastFinding::ContrastFlagNotTheOnlyDelta {
            band: 2,
            role: "set",
            xor: 0x81,
        }],
        "a leg moving two bits must be caught alone"
    );
}

/// Routing direction against the flag: a set owes one window more, a clear one
/// less, a control none. Cited numbers, still coherent-checked.
#[test]
fn routing_moves_the_way_the_role_owes() {
    for row in INTERVENTION_CONTRASTS {
        for leg in &row.legs {
            let delta = leg.windows_after as isize - leg.windows_before as isize;
            assert_eq!(
                delta,
                leg.role.owed_window_delta(),
                "band {} leg {}",
                row.band,
                leg.id
            );
        }
    }
}

/// The control legs are marked proven, and each sits on the same frame and slot as
/// its own set leg (P5b77 §1: same frame, same slot, same value in).
#[test]
fn control_legs_are_proven_and_share_the_set_legs_frame() {
    for row in INTERVENTION_CONTRASTS {
        assert!(row.inert_stream_identical, "band {}", row.band);
        let inert = row
            .legs
            .iter()
            .find(|leg| leg.role == ContrastRole::Inert)
            .unwrap();
        let set = row
            .legs
            .iter()
            .find(|leg| leg.role == ContrastRole::Set)
            .unwrap();
        assert_eq!(inert.frame, set.frame, "band {} control frame", row.band);
        assert_eq!(inert.slot, set.slot, "band {} control slot", row.band);
        assert_eq!(inert.prior, set.prior, "band {} control byte", row.band);
    }
    let findings = intervention_contrast_findings(&without_inert_proof(3));
    assert_eq!(
        findings,
        vec![ContrastFinding::ContrastInertNotProven { band: 3 }],
        "an unproven control must be caught alone"
    );
}

/// A bare `rts` window has nothing that could author a state difference, so bands 1
/// and 3 report zero. Band 2's six are attributed to a named station and field.
#[test]
fn bare_bodies_carry_no_state_effect_and_a_writers_effect_has_an_author() {
    for row in INTERVENTION_CONTRASTS {
        match row.body {
            BodyClass::BareReturn => assert_eq!(row.state_secondary_diffs, 0, "band {}", row.band),
            BodyClass::WritesField { station, field } => {
                assert!(
                    !station.is_empty() && !field.is_empty(),
                    "band {}",
                    row.band
                );
            }
        }
    }
    let findings = intervention_contrast_findings(&with_contrast_body(1, BodyClass::BareReturn, 6));
    assert_eq!(
        findings,
        vec![ContrastFinding::ContrastEffectWithoutAuthor { band: 1, diffs: 6 }],
        "an effect with no author must be caught alone"
    );
}

/// Wiring witness for the cross-band leg: delete one band's row and exactly the
/// coverage finding appears, nothing else. P5b77's claim is four bands agreeing, so
/// a register narrowed to two must not be quotable as that claim.
#[test]
fn dropping_a_band_reddens_the_coverage_leg_alone() {
    for band in CONTRAST_BANDS {
        let findings = intervention_contrast_findings(&without_contrast_band(band));
        if band == 2 {
            // Band 2 is also the only writing body, so dropping it costs two things;
            // the coverage leg still has to be one of them.
            assert!(
                findings.contains(&ContrastFinding::ContrastBandMissing { band: 2 }),
                "dropping band 2: {findings:?}"
            );
            continue;
        }
        assert_eq!(
            findings,
            vec![ContrastFinding::ContrastBandMissing { band }],
            "dropping band {}",
            band
        );
    }
}

/// Wiring witness for the separation leg: the same row filed for band 0 - where a
/// golden exists and its bytes are replayable - reddens only the separation check.
/// Nothing is wrong with the numbers; they are simply in the register that does not
/// check them.
#[test]
fn a_row_on_a_band_with_a_channel_reddens_the_separation_leg_alone() {
    for band in CONTRAST_BANDS {
        assert_eq!(
            intervention_contrast_findings(&with_extra_contrast_on_band(band, 0)),
            vec![ContrastFinding::ContrastBandHasAChannel { band: 0 }],
            "moving band {} to band 0",
            band
        );
    }
}

/// A leg whose role label disagrees with the byte it wrote is caught, even though
/// its xor and window delta are untouched.
#[test]
fn a_role_label_off_its_bytes_reddens() {
    let findings = intervention_contrast_findings(&with_contrast_leg_bytes(1, "U25", 0x19, 0x99));
    assert!(
        findings.contains(&ContrastFinding::ContrastRoleMismatch {
            band: 1,
            role: "clear",
            bit_set: true,
        }),
        "a clear leg writing bit 7 set must be caught: {findings:?}"
    );
}

/// The routing direction is checked, not just the flag: a leg whose window moved
/// the other way than its role owes is a leg whose numbers were transcribed wrong.
#[test]
fn a_window_count_off_the_roles_direction_reddens() {
    let mut rows = INTERVENTION_CONTRASTS.to_vec();
    let row = rows.iter_mut().find(|row| row.band == 1).unwrap();
    for leg in row.legs.iter_mut() {
        if leg.role == ContrastRole::Set {
            leg.windows_after = 0;
        }
    }
    let findings = intervention_contrast_findings(&rows);
    assert_eq!(
        findings,
        vec![ContrastFinding::ContrastRoutingAgainstTheFlag {
            band: 1,
            role: "set",
            before: 0,
            after: 0,
        }],
        "a set leg opening nothing must be caught alone"
    );
}

// ---------------------------------------------------------------------------
// Section 8 (P5c40): the bit-5 register — a citation that cannot be promoted,
// checked against itself because there is nothing here to check it against.
// ---------------------------------------------------------------------------

/// The name a golden would have to arrive under before a bit-5 row could stop
/// being a citation on the frame-golden side.
fn bit5_golden_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".jsonl") && (n.contains("fuzz_long") || n.contains("advl4"))
}

/// Helper: one bit-5 leg's two bytes replaced, everything else kept.
fn with_bit5_leg_bytes(tape: &str, id: &str, prior: u8, written: u8) -> Vec<Bit5ScanSet> {
    SCAN_GATE_BIT5_SETS
        .iter()
        .map(|set| {
            if set.tape != tape {
                return *set;
            }
            let mut legs = set.legs;
            for leg in legs.iter_mut() {
                if leg.id == id {
                    leg.prior = prior;
                    leg.written = written;
                }
            }
            Bit5ScanSet { legs, ..*set }
        })
        .collect()
}

/// The register as shipped: coherent, both tapes, two pokes apiece.
///
/// "Coherent" here means exactly one thing — the rows still tell one story
/// ([`scan_gate_bit5_findings`] is empty). No byte in it was re-derived from a
/// golden: see [`no_bit5_tape_has_a_gate_channel_and_the_directory_agrees`].
#[test]
fn the_bit5_register_ships_quiet_and_covers_both_tapes() {
    assert!(
        scan_gate_bit5_findings(SCAN_GATE_BIT5_SETS).is_empty(),
        "baseline: {:?}",
        scan_gate_bit5_findings(SCAN_GATE_BIT5_SETS)
    );
    let mut tapes: Vec<&str> = SCAN_GATE_BIT5_SETS.iter().map(|set| set.tape).collect();
    let mut wanted: Vec<&str> = SCAN_GATE_BIT5_TAPES.to_vec();
    tapes.sort_unstable();
    wanted.sort_unstable();
    assert_eq!(tapes, wanted, "the register's tape set");
    for set in SCAN_GATE_BIT5_SETS {
        assert_eq!(set.legs.len(), 2, "{} leg count", set.tape);
        // Both directions are on every tape, so neither polarity is the only one
        // this crate has ever recorded.
        for poke in Bit5Poke::ALL {
            assert!(
                set.legs.iter().any(|leg| leg.poke == poke),
                "{} has no {} leg",
                set.tape,
                poke.label()
            );
        }
    }
}

/// The four case letters are pinned one by one, and every row keeps the three
/// citations that bound its reach: §7 (writer unknown, no displacement read), the
/// divergence at the next beat, and P5b95 §2's pairing identity joined to this row's
/// own kernel count. A row whose citation was trimmed to §4 alone would read as
/// "bit 5 decides routing".
#[test]
fn bit5_ids_and_citations_are_pinned() {
    let mut rows: Vec<(&str, Vec<&str>)> = SCAN_GATE_BIT5_SETS
        .iter()
        .map(|set| (set.tape, set.legs.iter().map(|leg| leg.id).collect()))
        .collect();
    rows.sort_unstable();
    assert_eq!(
        rows,
        vec![
            ("tape_advL4", vec!["B", "D"]),
            ("tape_fuzz_long", vec!["A", "C"]),
        ],
        "the four cases P5b92 §4 ran"
    );
    for set in SCAN_GATE_BIT5_SETS {
        assert!(
            set.cites.contains("§7"),
            "{} drops the reach caveat",
            set.tape
        );
        assert!(
            set.cites.contains("§6"),
            "{} drops the control-flow citation",
            set.tape
        );
        assert!(!set.writer_evidenced, "{} claims a writer", set.tape);
        assert!(set.control_stream_identical);
        // P5b94's writer ledger, filed as a citation: two stations, one cell, one
        // host, and a note that keeps the reach caveat in the same row as the
        // numbers. Dropping the caveat is how a citation quietly becomes a fact.
        assert_eq!(
            set.writer_stations_cited,
            ["ph$188aa", "ph$188b8"],
            "{} moves the writer stations",
            set.tape
        );
        assert_eq!(
            set.writer_host_cited, "p1_service_8897",
            "{} moves the writer host",
            set.tape
        );
        for key in ["P5b94", "883", "1309", "no tape attribution", "never"] {
            assert!(
                set.writer_note_cited.contains(key),
                "{}'s writer note drops {key:?}",
                set.tape
            );
        }
        // P5b95 §2's pairing identity, filed as a citation. It publishes two
        // identities (`715/715` and `1461/1461`) **without naming the tapes**, so
        // the only thing that attributes either one in this crate is that its total
        // equals this row's own kernel-entry count — the number P5b92 published per
        // tape. Pin the join, and pin that it is a join: the two rows have to name
        // different totals, or a reversed assignment would read as correct.
        assert_eq!(
            set.dispatch_pair_cited,
            (set.kernel_entries, set.kernel_entries),
            "{}'s pairing identity is not n/n over its own kernel count",
            set.tape
        );
        assert!(
            set.cites.contains("P5b95"),
            "{} drops the pairing citation",
            set.tape
        );
    }
    let mut totals: Vec<usize> = SCAN_GATE_BIT5_SETS
        .iter()
        .map(|set| set.dispatch_pair_cited.1)
        .collect();
    totals.sort_unstable();
    assert_eq!(
        totals,
        vec![715, 1_461],
        "the two identities P5b95 §2 published, and the only reason either can be \
         attributed to a tape"
    );
}

/// Helper: one row's cited writer cell moved, everything else kept.
fn with_bit5_writer_cell(tape: &str, cell: u16) -> Vec<Bit5ScanSet> {
    SCAN_GATE_BIT5_SETS
        .iter()
        .map(|set| {
            if set.tape != tape {
                return *set;
            }
            Bit5ScanSet {
                writer_cell_cited: cell,
                ..*set
            }
        })
        .collect()
}

/// The two writer citations are published by different documents — the slot by
/// P5b91/P5b92's gate reads, the cell by P5b94 §2 — and they name the same slot:
/// `$0042 - $003C` is slot 6, the only slot where bit 5 and bit 7 appear together
/// naturally. That join is the only load-bearing thing the citation carries here, so
/// it is checked in both directions: moving the cell, and moving the slot.
///
/// Neither half is a measurement. What is proven is only that the row cannot be
/// edited into two unrelated statements about bit 5.
#[test]
fn a_bit5_writer_cell_off_the_natural_slot_reddens() {
    // The cell moved to the field's first byte: slot 0, against a row that says 6.
    let findings = scan_gate_bit5_findings(&with_bit5_writer_cell("tape_fuzz_long", 0x003c));
    assert_eq!(
        findings,
        vec![ScanGateBit5Finding::Bit5WriterCellOffTheNaturalSlot {
            tape: "tape_fuzz_long",
            cell: 0x003c,
            slot: Some(0),
            natural: 6,
        }],
        "a writer cell on the wrong slot must be caught: {findings:?}"
    );
    // The cell moved outside the seven-byte field: now it names no slot at all,
    // which is a different mistake and has to be reported as one.
    let outside = scan_gate_bit5_findings(&with_bit5_writer_cell("tape_advL4", 0x0100));
    assert_eq!(
        outside,
        vec![ScanGateBit5Finding::Bit5WriterCellOffTheNaturalSlot {
            tape: "tape_advL4",
            cell: 0x0100,
            slot: None,
            natural: 6,
        }],
        "a writer cell outside $003C..$0042 names no slot: {outside:?}"
    );
    // The other half of the join: the cell stays put, the natural slot moves.
    let mut rows = SCAN_GATE_BIT5_SETS.to_vec();
    rows.iter_mut()
        .find(|set| set.tape == "tape_advL4")
        .unwrap()
        .natural_bit5_slot = 0;
    let moved = scan_gate_bit5_findings(&rows);
    assert_eq!(
        moved,
        vec![
            ScanGateBit5Finding::Bit5WriterCellOffTheNaturalSlot {
                tape: "tape_advL4",
                cell: 0x0042,
                slot: Some(6),
                natural: 0,
            },
            // The slot has a second join already on the books — the clearing leg has
            // to poke the slot bit 5 sits on naturally — so moving it reddens twice.
            // Checked as an exact pair so a third, unexpected consequence cannot
            // hide in the noise.
            ScanGateBit5Finding::Bit5ClearOutsideNaturalSlot {
                tape: "tape_advL4",
                slot: 6,
                natural: 0,
            },
        ],
        "and moving the slot instead must be caught the same way: {moved:?}"
    );
    // The shipped register keeps the join, which is what the baseline test asserts
    // — restated here so the finding above cannot be satisfied by an empty register.
    assert!(SCAN_GATE_BIT5_SETS.iter().all(|set| {
        set.writer_cell_cited == SCAN_GATE_FIELD_BASE + set.natural_bit5_slot as u16
    }));
}

/// Why these rows stay citations, measured two ways: the predicate says no tape
/// has a gate-read channel, and the directory agrees that the only frame goldens
/// in `tapes/` belong to `tape_play1` — the band where bit 5 never leaves the
/// reset rows (`tests/tick_axis_audit.rs::occ_bit5_never_leaves_the_reset_rows`).
///
/// A golden for either tape turns the second half red. That is the intended
/// retirement trigger for the frame-golden half only: even then the frame-end
/// `occ` sample is not a gate read, so promoting a row still needs a channel
/// hooked at `ph$0805A`, which is what `gate_read_channel_for_tape` exists to say.
#[test]
fn no_bit5_tape_has_a_gate_channel_and_the_directory_agrees() {
    for tape in SCAN_GATE_BIT5_TAPES {
        assert_eq!(
            gate_read_channel_for_tape(tape),
            None,
            "{tape} must have no gate-read channel while its row is a citation"
        );
    }
    let dir = tapes_dir();
    let landed: Vec<String> = std::fs::read_dir(&dir)
        .expect("tapes dir readable")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| bit5_golden_name(name))
        .collect();
    assert!(
        landed.is_empty(),
        "a golden for a bit-5 tape has landed ({landed:?}) in {}: the row is no \
         longer beyond reach, and needs an explicit decision about the frame-end \
         versus gate-read calibre before it is quoted as checked",
        dir.display()
    );
    let goldens: Vec<String> = std::fs::read_dir(&dir)
        .expect("tapes dir readable")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with("trace_") && name.ends_with(".jsonl"))
        .collect();
    assert!(!goldens.is_empty());
    for name in &goldens {
        assert!(
            name.contains("play1"),
            "{name} is a frame golden for a band other than play1, so the reach \
             statement above needs re-measuring"
        );
    }
    // The watchlist needs its own teeth: names such a golden would arrive under
    // match, the recorder inputs for the same tapes do not.
    for hypothetical in ["trace_fuzz_long_v6.jsonl", "trace_advL4_v2.jsonl"] {
        assert!(
            bit5_golden_name(hypothetical),
            "watchlist misses {hypothetical}"
        );
    }
    for live in [
        "tape_advL4.json",
        "tape_fuzz_long.json",
        "trace_play1_v6.jsonl",
    ] {
        assert!(
            !bit5_golden_name(live),
            "watchlist would fire on {live}, which is not a new bit-5 golden"
        );
    }
}

/// What the four legs do and do not say, stated as data: bit 7 is held fixed
/// (the xor is bit 5 alone), every leg's decision beat has `d == 0`, and no leg
/// carries a transform reading. That is the whole reason this register is not a
/// rule: the flip moves a route and a kernel **entry**, and the entry takes R-MOVE-1's
/// proven early return, so nothing on screen moved.
#[test]
fn bit5_legs_move_bit5_alone_and_claim_no_displacement() {
    for set in SCAN_GATE_BIT5_SETS {
        for leg in &set.legs {
            assert_eq!(
                leg.prior ^ leg.written,
                SCAN_GATE_BIT5,
                "leg {} moved more than bit 5",
                leg.id
            );
            assert_eq!(
                leg.prior & 0x80,
                leg.written & 0x80,
                "leg {} moved bit 7, which is the other register's bit",
                leg.id
            );
            assert_eq!(leg.distance_at_beat, 0, "leg {} has d > 0", leg.id);
            assert!(
                leg.transform_events.is_none(),
                "leg {} claims a transform reading: this register has never read \
                 what a flipped beat moved, so a leg that did belongs somewhere else",
                leg.id
            );
            assert_eq!(leg.first_divergent_tick, leg.tick + 1);
        }
    }
}

/// A leg that wrote back the byte it found is caught twice over: the poke moved
/// nothing, so its xor is not bit 5 alone, and its role label no longer matches the
/// byte it wrote.
#[test]
fn a_bit5_leg_moving_more_than_the_bit_reddens() {
    let findings = scan_gate_bit5_findings(&with_bit5_leg_bytes("tape_fuzz_long", "A", 0xa0, 0xa0));
    assert!(
        findings.contains(&ScanGateBit5Finding::Bit5NotTheOnlyDelta {
            tape: "tape_fuzz_long",
            id: "A",
            xor: 0,
        }),
        "a leg that moved no bit at all must be caught: {findings:?}"
    );
    assert!(
        findings.contains(&ScanGateBit5Finding::Bit5RoleMismatch {
            tape: "tape_fuzz_long",
            id: "A",
            bit_set: true,
        }),
        "and a clear leg still carrying bit 5 must be caught with it: {findings:?}"
    );
    // The xor half on its own: a leg that clears bit 5 *and* bit 7 keeps a correct
    // role label, so only the xor rule stands between it and a quiet row.
    let both = scan_gate_bit5_findings(&with_bit5_leg_bytes("tape_fuzz_long", "A", 0xa0, 0x00));
    assert_eq!(
        both,
        vec![ScanGateBit5Finding::Bit5NotTheOnlyDelta {
            tape: "tape_fuzz_long",
            id: "A",
            xor: 0xa0,
        }],
        "bit 7 moved as well, and nothing else on the row disagrees: {both:?}"
    );
}

/// The handle a leg predicts has to come from that band's base table. P5b92 §3 is
/// explicit that the prediction is read off base observations rather than off a
/// static `jsr $9E38` span scan (the P5b9 lesson), so a leg predicting a handle the
/// table does not list has no source — and a kernel count that disagrees with the
/// table's class is caught on its own.
#[test]
fn a_bit5_prediction_without_a_base_table_reddens() {
    let mut rows = SCAN_GATE_BIT5_SETS.to_vec();
    let row = rows
        .iter_mut()
        .find(|set| set.tape == "tape_fuzz_long")
        .unwrap();
    for leg in row.legs.iter_mut() {
        leg.predicted_handle = 42;
        leg.predicted_handle_rate = "h42 3/3";
    }
    let findings = scan_gate_bit5_findings(&rows);
    assert_eq!(
        findings.len(),
        2,
        "both legs of that tape only: {findings:?}"
    );
    for (id, delta) in [("A", 1isize), ("C", -1isize)] {
        assert!(
            findings.contains(&ScanGateBit5Finding::Bit5KernelAgainstTheTable {
                tape: "tape_fuzz_long",
                id,
                handle: 42,
                delta,
            }),
            "leg {id} predicting an unlisted handle must be caught: {findings:?}"
        );
    }
}

/// The polarity is the reading, so it is checked as a reading: bit 5 is a veto,
/// and its two legs move the pass the opposite way round from a bit-7 leg. A
/// future edit that "simplifies" the two registers into one expectation inverts
/// all four legs, which is the single most expensive mistake available here.
#[test]
fn bit5_moves_the_pass_opposite_to_bit7() {
    assert_eq!(Bit5Poke::Clear.owed_route_delta(), 1);
    assert_eq!(Bit5Poke::Set.owed_route_delta(), -1);
    assert_eq!(ContrastRole::Set.owed_window_delta(), 1);
    assert_eq!(ContrastRole::Clear.owed_window_delta(), -1);
    for set in SCAN_GATE_BIT5_SETS {
        for leg in &set.legs {
            let delta = leg.kernel_at_beat.1 as isize - leg.kernel_at_beat.0 as isize;
            assert_eq!(
                delta,
                leg.poke.owed_route_delta(),
                "leg {} must move route and kernel together",
                leg.id
            );
        }
    }
}

/// Helper: one row's cited pairing identity moved, everything else kept.
fn with_bit5_dispatch_pair(tape: &str, pair: (usize, usize)) -> Vec<Bit5ScanSet> {
    SCAN_GATE_BIT5_SETS
        .iter()
        .map(|set| {
            if set.tape != tape {
                return *set;
            }
            Bit5ScanSet {
                dispatch_pair_cited: pair,
                ..*set
            }
        })
        .collect()
}

/// The join that attributes P5b95's unlabeled pairing identities to tapes has teeth
/// in both directions: an identity whose two elements differ, and one whose total is
/// the other tape's kernel count, each fire the class alone. The second is the
/// reversed assignment — the mistake that would happen if somebody lined the pair up
/// in the order they read it instead of by kernel count.
#[test]
fn a_bit5_pairing_that_ignores_the_kernel_count_reddens() {
    let rows = with_bit5_dispatch_pair("tape_fuzz_long", (715, 716));
    assert_eq!(
        scan_gate_bit5_findings(&rows),
        vec![ScanGateBit5Finding::Bit5DispatchPairDisagrees {
            tape: "tape_fuzz_long",
            paired: 715,
            total: 716,
            kernel_entries: 715,
        }],
        "an identity that is not n/n has to say so by itself"
    );
    let rows = with_bit5_dispatch_pair("tape_fuzz_long", (1_461, 1_461));
    assert_eq!(
        scan_gate_bit5_findings(&rows),
        vec![ScanGateBit5Finding::Bit5DispatchPairDisagrees {
            tape: "tape_fuzz_long",
            paired: 1_461,
            total: 1_461,
            kernel_entries: 715,
        }],
        "the other tape's identity filed here"
    );
    // Both rows swapped at once: a reversal has to redden twice, not cancel out.
    let rows: Vec<Bit5ScanSet> = SCAN_GATE_BIT5_SETS
        .iter()
        .map(|set| {
            let pair = if set.tape == "tape_fuzz_long" {
                (1_461, 1_461)
            } else {
                (715, 715)
            };
            Bit5ScanSet {
                dispatch_pair_cited: pair,
                ..*set
            }
        })
        .collect();
    let findings = scan_gate_bit5_findings(&rows);
    assert_eq!(findings.len(), 2, "one per row: {:?}", findings);
    assert!(findings
        .iter()
        .all(|f| matches!(f, ScanGateBit5Finding::Bit5DispatchPairDisagrees { .. })));
}
