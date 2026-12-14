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
//! * anything about bands 1/2/3, or about slots other than slot 0: no leg exists
//!   there, and the register says so.
//! * why the flag holds the value it does: the writers of bit 7 are P5b76's own
//!   next question, unasked here.
//! * that the golden is a faithful recording. The byte replay is a relation
//!   between channels of one file.

use double_dragon_ii::golden_audit::{
    intervention_findings, replayed_pre_byte, InterventionFinding, InterventionLeg,
    DISPATCH_CHAINS, INTERVENTION_LEGS,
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
