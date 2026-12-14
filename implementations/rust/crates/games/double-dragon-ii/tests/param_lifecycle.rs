//! R-PARAM-1 against the golden: what the sampled channels can and cannot witness
//! about the one-shot parameter load.
//!
//! Three claims, deliberately kept apart:
//!
//! 1. **the load values are read from five writers** (P5b51 §9). That is a statement
//!    about writers. The parameter's *sampled* frame-end range is a different fact,
//!    and it is wider: it holds `0` (the parameter being consumed/cleared) and `5`,
//!    which no evidenced block loads (open item A-7). Nothing here lets one be read
//!    as a bound on the other —
//!    [`the_load_constants_are_not_a_bound_on_the_sampled_range`] is what keeps that
//!    separation from rotting back into prose.
//! 2. **the rule cannot be formulated on the sampled state byte.** The machine's
//!    residency key is the routing index, which is in no contract field (requirement
//!    A-5), so this file uses the closest readable byte — v1 `st` — and the golden
//!    refutes it: the counterexamples are computed here, with their slots, state
//!    bytes and frames, rather than quoted from anyone. Every one of them contains a
//!    change **to zero**, which is the consumption P5b8 and P5b28 measured, not a
//!    repeated load.
//! 3. **a frame-end reader cannot count loads at all.** The cited pin table shows a
//!    site that wrote twelve times and changed the value five times.
//!
//! Scope that must not be extrapolated: the v3 golden is `tape_play1` frames
//! f3227..5599, which is P5b51's **band 0 only**. That batch's bands 1/2/3 are other
//! tapes with no golden in `tapes/`, so every number below is a band-0 reading.

use double_dragon_ii::golden_audit::{
    param_findings, ParamEvidence, ParamFinding, ParamSiteWrites, ResidencyRun, AXIS_BAND,
    AXIS_FIELD_CONTRACT, PARAM_LOAD_SITES_BAND0, PARAM_REQUIREMENTS,
};
use double_dragon_ii::param::HandlerBlock;
use double_dragon_ii::trace::{default_trace_v3_path, read_motion_trace};
use double_dragon_ii::EntityTable;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Slots counted per frame.
const SLOTS: usize = EntityTable::COUNT;

/// Slots whose parameter never changes inside the sampled band.
const SILENT_SLOTS: [usize; 4] = [1, 4, 5, 6];

/// Everything this file measures, computed once from the golden.
struct Band {
    /// Frame numbers, file order.
    frames: Vec<u64>,
    /// Frame-to-frame parameter changes per slot.
    changes: [usize; SLOTS],
    /// Frame-end values with their frame counts, ascending.
    sampled: Vec<(u8, usize)>,
    /// Values landing as the target of a change, ascending.
    targets: Vec<(u8, usize)>,
    /// Residencies of the sampled state key that hold more than one change.
    counterexamples: Vec<ResidencyRun>,
    /// Residencies sampled in total: the denominator the counterexamples are read against.
    runs: usize,
}

impl Band {
    fn total_changes(&self) -> usize {
        self.changes.iter().sum()
    }

    /// The evidence bundle the audit checks, against the cited site table.
    fn evidence<'a>(&'a self, sites: &'a [ParamSiteWrites]) -> ParamEvidence<'a> {
        ParamEvidence {
            sampled_values: &self.sampled,
            new_values: &self.targets,
            per_slot_changes: &self.changes,
            silent_slots: &SILENT_SLOTS,
            counterexamples: &self.counterexamples,
            sites,
            load_values: &HandlerBlock::LOAD_VALUES,
        }
    }
}

static BAND: OnceLock<Band> = OnceLock::new();

fn band() -> &'static Band {
    BAND.get_or_init(|| {
        let trace = read_motion_trace(default_trace_v3_path());
        let mut frames = Vec::new();
        let mut dist: Vec<[u8; SLOTS]> = Vec::new();
        let mut state: Vec<[u8; SLOTS]> = Vec::new();
        for (row, motion) in trace.rows.iter().zip(trace.motion.iter()) {
            if row.frame < AXIS_BAND.0 || row.frame > AXIS_BAND.1 {
                continue;
            }
            frames.push(row.frame);
            dist.push(motion.dist);
            state.push(std::array::from_fn(|slot| row.entities.slots[slot].state.0));
        }

        let mut changes = [0usize; SLOTS];
        let mut targets: BTreeMap<u8, usize> = BTreeMap::new();
        for index in 1..frames.len() {
            for slot in 0..SLOTS {
                if dist[index][slot] != dist[index - 1][slot] {
                    changes[slot] += 1;
                    *targets.entry(dist[index][slot]).or_default() += 1;
                }
            }
        }

        let mut sampled: BTreeMap<u8, usize> = BTreeMap::new();
        for row in &dist {
            for value in row {
                *sampled.entry(*value).or_default() += 1;
            }
        }

        // Residencies of the sampled state byte, per slot.
        let mut counterexamples = Vec::new();
        let mut runs = 0;
        for slot in 0..SLOTS {
            let mut start = 0usize;
            while start < frames.len() {
                let mut end = start;
                while end + 1 < frames.len() && state[end + 1][slot] == state[start][slot] {
                    end += 1;
                }
                runs += 1;
                let inside: Vec<(u64, u8, u8)> = ((start + 1)..=end)
                    .filter(|index| dist[*index][slot] != dist[index - 1][slot])
                    .map(|index| (frames[index], dist[index - 1][slot], dist[index][slot]))
                    .collect();
                if inside.len() > 1 {
                    counterexamples.push(ResidencyRun {
                        slot,
                        state_key: state[start][slot],
                        from: frames[start],
                        to: frames[end],
                        changes: inside,
                    });
                }
                start = end + 1;
            }
        }

        Band {
            frames,
            changes,
            sampled: sampled.into_iter().collect(),
            targets: targets.into_iter().collect(),
            counterexamples,
            runs,
        }
    })
}

/// The band this file measures is the one the readings were quoted for: 2373 frames,
/// contiguous, f3227..5599 — P5b51's band 0 and no other.
#[test]
fn the_band_holds_the_sampled_frames_the_readings_were_quoted_for() {
    let data = band();
    assert_eq!(data.frames.len(), 2373, "band 0 frame count");
    assert_eq!(data.frames[0], AXIS_BAND.0, "band starts where it says");
    assert_eq!(data.frames[data.frames.len() - 1], AXIS_BAND.1);
    assert!(
        data.frames.windows(2).all(|pair| pair[1] == pair[0] + 1),
        "a witness that silently measured fewer frames would change its own denominator"
    );
}

/// Each of the four distinct load constants really arrives as the target of a
/// change inside the band — the band can witness all five blocks — and no frame-end
/// value falls outside the range the golden was read to hold.
///
/// Proves: sample-size floors per load value (so a pin cannot pass on one frame) and
/// zero out-of-range values. Does not prove the constants are exhaustive, and is not
/// a bound claim: see the next test.
#[test]
fn every_load_value_really_arrives_as_a_change_on_the_band() {
    let data = band();
    assert!(
        data.total_changes() >= 150,
        "the band must actually exercise the parameter, not just hold it"
    );
    for d in HandlerBlock::LOAD_VALUES {
        let seen = double_dragon_ii::golden_audit::value_count(&data.targets, d);
        assert!(
            seen >= 7,
            "load value {d} lands as a change target only {seen} times: too thin to witness"
        );
    }
    let outside: Vec<u8> = data
        .sampled
        .iter()
        .map(|(value, _)| *value)
        .filter(|value| *value > 5)
        .collect();
    assert_eq!(outside, Vec::<u8>::new(), "unexpected frame-end values");
}

/// The load constants are **five writers' readings, not a value range**. The band
/// samples `0` (consumption) and `5` (open item A-7), so the constant set sits
/// strictly inside the sampled set — and if that ever stopped being true, the
/// distinction would be empty and this test would say so.
#[test]
fn the_load_constants_are_not_a_bound_on_the_sampled_range() {
    let data = band();
    let sampled: Vec<u8> = data.sampled.iter().map(|(value, _)| *value).collect();
    for d in HandlerBlock::LOAD_VALUES {
        assert!(
            sampled.contains(&d),
            "constant {d} must be inside the sampled set for the subset claim to mean anything"
        );
    }
    let outside: Vec<u8> = sampled
        .iter()
        .copied()
        .filter(|value| !HandlerBlock::LOAD_VALUES.contains(value))
        .collect();
    assert_eq!(
        outside,
        vec![0, 5],
        "0 is consumption, 5 has no evidenced writer"
    );
    assert!(
        double_dragon_ii::golden_audit::value_count(&data.targets, 5) >= 5,
        "A-7 needs a real sample: 5 must keep appearing so the gap stays visible"
    );
    assert!(
        double_dragon_ii::golden_audit::value_count(&data.targets, 0) >= 20,
        "consumption must keep appearing too, or the counterexamples lose their mechanism"
    );
}

/// Four of the seven slots never touch the parameter in this band, and the three
/// that do are pinned with their counts.
#[test]
fn four_slots_never_touch_the_parameter_on_this_band() {
    let data = band();
    assert_eq!(
        data.changes,
        [38, 0, 66, 59, 0, 0, 0],
        "band-0 change counts per slot"
    );
    for slot in SILENT_SLOTS {
        assert_eq!(data.changes[slot], 0, "slot {slot} must stay silent");
    }
    assert_eq!(data.total_changes(), 163, "the band's total");
}

/// The refutation, computed here rather than quoted: **formulated on the sampled
/// state byte, "at most one load per residency" is false**, and the failures are
/// the parameter being consumed to zero inside one residency — the lifecycle P5b8
/// and P5b28 measured. Anyone who later wants the rule to be checkable on this band
/// has to close A-5 first, and this test is what tells them the shortcut does not
/// exist.
///
/// Proves: the counterexample count and its full shape (slot, sampled state byte,
/// frame range, change count), that every one of them contains a change to zero, and
/// that they were read against a real denominator. Does **not** prove the machine
/// loaded twice — its key is the routing index, which this band does not sample.
#[test]
fn the_sampled_state_key_cannot_carry_the_once_per_residency_rule() {
    let data = band();
    assert!(data.runs >= 250, "residencies sampled: {}", data.runs);
    assert_eq!(data.runs, 306, "band-0 residency denominator");
    assert!(
        !data.counterexamples.is_empty(),
        "the refutation would be vacuous without a counterexample"
    );
    let shape: Vec<(usize, u8, u64, u64, usize)> = data
        .counterexamples
        .iter()
        .map(|run| (run.slot, run.state_key, run.from, run.to, run.changes.len()))
        .collect();
    assert_eq!(
        shape,
        vec![
            (0, 0x00, 3227, 3333, 5),
            (0, 0x00, 3374, 3433, 2),
            (0, 0x01, 3434, 3495, 4),
            (0, 0x8a, 3510, 3603, 4),
            (0, 0x86, 3814, 3823, 2),
            (2, 0x00, 3227, 5599, 66),
            (3, 0x00, 3227, 5599, 59),
        ],
        "band-0 counterexamples, read from the golden by this test"
    );
    for run in &data.counterexamples {
        assert!(
            run.holds_clear_to_zero(),
            "counterexample {run:?} has no change to zero: the consumption explanation \
             would not cover it"
        );
    }
    // Two of them are a whole band inside one state byte: the strongest form.
    let whole_band = data
        .counterexamples
        .iter()
        .filter(|run| run.from == AXIS_BAND.0 && run.to == AXIS_BAND.1)
        .count();
    assert_eq!(whole_band, 2, "two slots hold one state byte all band");
}

/// A frame-end reader cannot count writes, and the cited pin table is the witness:
/// writes are never fewer than value changes, and one station is strictly above.
///
/// Proves the cited table is arithmetically coherent and keeps at least one
/// station where writes outnumber changes (here twelve against five, so seven
/// writes are invisible to any value-sampling reader). The shape is what this leg
/// tests, and it is the shape the distance parameter has too (`P5b53`: 869
/// in-window writes compress into 166 frame-end-visible changes) — but the seven
/// stations themselves write the **arm byte** `$4a,x`, not the parameter
/// (`PARAM_LOAD_SITES_BAND0`'s P5c29 correction), so no distance number is taken
/// from this table. Does not prove the table is right — it is a citation from the
/// forensic line's pin file, which this crate deliberately does not read.
#[test]
fn a_frame_end_reader_cannot_count_loads() {
    let sites = PARAM_LOAD_SITES_BAND0;
    assert!(sites.len() >= 7, "P5b51 band 0 lists seven writing sites");
    let writes: usize = sites.iter().map(|row| row.writes).sum();
    let changed: usize = sites.iter().map(|row| row.value_changes).sum();
    assert_eq!((writes, changed), (38, 31), "band-0 cited totals");
    for row in sites {
        assert!(
            row.value_changes <= row.writes,
            "{}: {} value changes from {} writes",
            row.site,
            row.value_changes,
            row.writes
        );
    }
    let invisible: Vec<&ParamSiteWrites> = sites
        .iter()
        .filter(|row| row.value_changes < row.writes)
        .collect();
    assert_eq!(invisible.len(), 1, "one site rewrites without changing");
    assert_eq!(invisible[0].site, "ph$08681");
    assert_eq!(
        invisible[0].writes - invisible[0].value_changes,
        7,
        "seven writes no frame-end channel can see"
    );
}

/// A trap worth nailing down: the cited total of writes on band 0 is 38, and slot 0's
/// frame-end change count is also 38. **That is arithmetic coincidence, not a match**
/// — one counts writes at seven cited sites across the window, the other counts value
/// changes at one slot. Anyone tempted to "cross-check" them would be scoring a
/// self-referential point.
#[test]
fn the_thirty_eight_coincidence_is_not_a_match() {
    let writes: usize = PARAM_LOAD_SITES_BAND0.iter().map(|row| row.writes).sum();
    let data = band();
    assert_eq!(writes, 38);
    assert_eq!(data.changes[0], 38);
    assert_ne!(
        writes,
        data.total_changes(),
        "the two 38s are different objects: the totals disagree, so no match is being claimed"
    );
    assert_eq!(data.total_changes(), 163);
}

/// Silence here is what "the parameter evidence still supports R-PARAM-1 in the
/// documented shape" means, end to end on live golden.
#[test]
fn the_live_parameter_evidence_is_silent_in_the_audit() {
    let data = band();
    let findings = param_findings(&data.evidence(PARAM_LOAD_SITES_BAND0));
    let texts: Vec<String> = findings.iter().map(ParamFinding::describe).collect();
    assert_eq!(findings, Vec::<ParamFinding>::new(), "{texts:#?}");
}

/// The wiring leg: the aggregate really consults the residency checks, so a repeat
/// with no clear step comes out of it rather than being swallowed.
#[test]
fn the_param_audit_reports_a_planted_residency_problem() {
    let data = band();
    let mut planted = data.counterexamples.clone();
    assert!(!planted.is_empty(), "the plant needs a residency to spoil");
    planted[0].changes = vec![(3300, 1, 2), (3301, 2, 3)]; // two changes, never zero
    let evidence = ParamEvidence {
        counterexamples: &planted,
        ..data.evidence(PARAM_LOAD_SITES_BAND0)
    };
    let findings = param_findings(&evidence);
    assert_eq!(
        findings,
        vec![ParamFinding::ResidencyRepeatWithoutClear {
            slot: planted[0].slot,
            state_key: planted[0].state_key,
            from: planted[0].from,
            repeats: 2,
        }],
        "the planted repeat must be the only finding"
    );
}

// ---------------------------------------------------------------------------
// The audit's own teeth: one class at a time, on synthetic evidence, so no
// published number has to be spoiled to prove a check has any.
// ---------------------------------------------------------------------------

/// Frame-end values of a small synthetic band that supports the documented shape.
const SYNTH_SAMPLED: &[(u8, usize)] = &[(0, 40), (1, 4), (2, 6), (3, 3), (4, 2)];
/// Change targets of the same synthetic band.
const SYNTH_TARGETS: &[(u8, usize)] = &[(0, 5), (1, 4), (2, 6), (3, 3), (4, 2)];
/// Synthetic change counts for three slots, the second silent.
const SYNTH_CHANGES: &[usize] = &[3, 0, 2];
/// The synthetic silent slot.
const SYNTH_SILENT: &[usize] = &[1];
/// Synthetic cited sites: one rewrites without changing, one does not.
const SYNTH_SITES: &[ParamSiteWrites] = &[
    ParamSiteWrites {
        site: "synth-a",
        writes: 3,
        value_changes: 1,
    },
    ParamSiteWrites {
        site: "synth-b",
        writes: 1,
        value_changes: 1,
    },
];

/// A synthetic residency holding two changes, one of them a clear: the shape the
/// refutation expects to see.
fn synth_run() -> Vec<ResidencyRun> {
    vec![ResidencyRun {
        slot: 0,
        state_key: 9,
        from: 10,
        to: 20,
        changes: vec![(11, 2, 0), (12, 0, 2)],
    }]
}

fn synth(sites: &'static [ParamSiteWrites]) -> ParamEvidence<'static> {
    ParamEvidence {
        sampled_values: SYNTH_SAMPLED,
        new_values: SYNTH_TARGETS,
        per_slot_changes: SYNTH_CHANGES,
        silent_slots: SYNTH_SILENT,
        counterexamples: &[],
        sites,
        load_values: &HandlerBlock::LOAD_VALUES,
    }
}

/// A synthetic bundle carrying `counterexamples` (a `Vec` cannot be borrowed from a
/// temporary inside a struct literal, so the caller holds it).
fn synth_with(counterexamples: &'static [ResidencyRun]) -> ParamEvidence<'static> {
    ParamEvidence {
        counterexamples,
        ..synth(SYNTH_SITES)
    }
}

/// The permanent vacuity self-check: the clean synthetic bundle is silent, the live
/// one is silent too, and the two are **not** measuring the same thing — otherwise
/// "the aggregate is silent" would be the only thing any of these tests ever say.
#[test]
fn the_clean_synthetic_parameter_evidence_is_silent() {
    let runs = synth_run();
    let clean = synth_with(Box::leak(runs.into_boxed_slice()));
    assert_eq!(
        param_findings(&clean),
        Vec::<ParamFinding>::new(),
        "the clean synthetic bundle must be silent"
    );
    let data = band();
    assert_ne!(
        data.total_changes(),
        SYNTH_CHANGES.iter().sum::<usize>(),
        "the synthetic numbers must not be the live ones wearing a different hat"
    );
    assert_ne!(data.sampled, SYNTH_SAMPLED.to_vec());
}

#[test]
fn an_unrefuted_residency_claim_fires_the_vacuity_class() {
    let findings = param_findings(&synth(SYNTH_SITES));
    assert_eq!(findings, vec![ParamFinding::ResidencyOnceClaimNotRefuted]);
}

#[test]
fn a_repeat_without_a_clear_step_fires_the_mechanism_class() {
    let runs: &'static [ResidencyRun] = Box::leak(
        vec![ResidencyRun {
            slot: 2,
            state_key: 7,
            from: 30,
            to: 40,
            changes: vec![(31, 1, 2), (32, 2, 3)],
        }]
        .into_boxed_slice(),
    );
    let findings = param_findings(&synth_with(runs));
    assert_eq!(
        findings,
        vec![ParamFinding::ResidencyRepeatWithoutClear {
            slot: 2,
            state_key: 7,
            from: 30,
            repeats: 2,
        }]
    );
}

#[test]
fn an_unobserved_load_value_fires_the_witness_class() {
    let targets: &'static [(u8, usize)] =
        Box::leak(vec![(0, 5), (1, 4), (2, 6), (4, 2)].into_boxed_slice());
    let runs = synth_run();
    let evidence = ParamEvidence {
        new_values: targets,
        counterexamples: Box::leak(runs.into_boxed_slice()),
        ..synth(SYNTH_SITES)
    };
    assert_eq!(
        param_findings(&evidence),
        vec![ParamFinding::LoadValueNeverObserved { d: 3 }]
    );
}

#[test]
fn collapsing_the_value_range_fires_the_separation_class() {
    let runs = synth_run();
    let runs: &'static [ResidencyRun] = Box::leak(runs.into_boxed_slice());
    // Branch one: a constant the band never samples.
    let missing: &'static [(u8, usize)] =
        Box::leak(vec![(0, 40), (1, 4), (2, 6), (4, 2)].into_boxed_slice());
    let findings = param_findings(&ParamEvidence {
        sampled_values: missing,
        counterexamples: runs,
        ..synth(SYNTH_SITES)
    });
    assert_eq!(
        findings,
        vec![ParamFinding::LoadConstantsDoNotNarrowAnything {
            missing: vec![3],
            outside: vec![0],
        }]
    );
    // Branch two: nothing outside the constants, so the distinction is empty.
    let closed: &'static [(u8, usize)] =
        Box::leak(vec![(1, 4), (2, 6), (3, 3), (4, 2)].into_boxed_slice());
    let findings = param_findings(&ParamEvidence {
        sampled_values: closed,
        counterexamples: runs,
        ..synth(SYNTH_SITES)
    });
    assert_eq!(
        findings,
        vec![ParamFinding::LoadConstantsDoNotNarrowAnything {
            missing: Vec::<u8>::new(),
            outside: Vec::<u8>::new(),
        }]
    );
}

#[test]
fn a_slot_that_stopped_being_silent_fires_the_attribution_class() {
    let changes: &'static [usize] = Box::leak(vec![3, 4, 2].into_boxed_slice());
    let runs = synth_run();
    let findings = param_findings(&ParamEvidence {
        per_slot_changes: changes,
        counterexamples: Box::leak(runs.into_boxed_slice()),
        ..synth(SYNTH_SITES)
    });
    assert_eq!(
        findings,
        vec![ParamFinding::SilentSlotChanged {
            slot: 1,
            changes: 4
        }]
    );
}

#[test]
fn an_impossible_site_row_fires_the_arithmetic_class() {
    let sites: &'static [ParamSiteWrites] = Box::leak(
        PARAM_LOAD_SITES_BAND0
            .iter()
            .chain(std::iter::once(&ParamSiteWrites {
                site: "synth-bad",
                writes: 1,
                value_changes: 3,
            }))
            .copied()
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let runs = synth_run();
    let findings = param_findings(&ParamEvidence {
        sites,
        counterexamples: Box::leak(runs.into_boxed_slice()),
        ..synth(SYNTH_SITES)
    });
    assert_eq!(
        findings,
        vec![ParamFinding::SiteValueChangesExceedWrites {
            site: "synth-bad",
            writes: 1,
            value_changes: 3,
        }]
    );
}

#[test]
fn a_table_without_invisible_rewrites_fires_the_observability_class() {
    let sites: &'static [ParamSiteWrites] = Box::leak(
        vec![
            ParamSiteWrites {
                site: "synth-a",
                writes: 2,
                value_changes: 2,
            },
            ParamSiteWrites {
                site: "synth-b",
                writes: 1,
                value_changes: 1,
            },
        ]
        .into_boxed_slice(),
    );
    let runs = synth_run();
    let findings = param_findings(&ParamEvidence {
        sites,
        counterexamples: Box::leak(runs.into_boxed_slice()),
        ..synth(SYNTH_SITES)
    });
    assert_eq!(findings, vec![ParamFinding::SiteInvisibleRewritesAbsent]);
}

/// Every class at once: if someone removes a whole check, or gutts the dispatcher,
/// this is the leg that survives to say so — the per-class tests above would each
/// also go red, but this one proves the aggregate still reports **all** of them.
#[test]
fn the_param_audit_reports_every_planted_problem_at_once() {
    let runs: &'static [ResidencyRun] = Box::leak(
        vec![ResidencyRun {
            slot: 2,
            state_key: 7,
            from: 30,
            to: 40,
            changes: vec![(31, 1, 2), (32, 2, 3)],
        }]
        .into_boxed_slice(),
    );
    let sites: &'static [ParamSiteWrites] = Box::leak(
        vec![ParamSiteWrites {
            site: "synth-a",
            writes: 1,
            value_changes: 2,
        }]
        .into_boxed_slice(),
    );
    let sampled: &'static [(u8, usize)] =
        Box::leak(vec![(1, 4), (2, 6), (3, 3), (4, 2)].into_boxed_slice());
    let targets: &'static [(u8, usize)] =
        Box::leak(vec![(1, 4), (2, 6), (4, 2)].into_boxed_slice());
    let changes: &'static [usize] = Box::leak(vec![3, 4, 2].into_boxed_slice());
    let evidence = ParamEvidence {
        sampled_values: sampled,
        new_values: targets,
        per_slot_changes: changes,
        silent_slots: SYNTH_SILENT,
        counterexamples: runs,
        sites,
        load_values: &HandlerBlock::LOAD_VALUES,
    };
    let findings = param_findings(&evidence);
    for want in [
        ParamFinding::ResidencyRepeatWithoutClear {
            slot: 2,
            state_key: 7,
            from: 30,
            repeats: 2,
        },
        ParamFinding::LoadValueNeverObserved { d: 3 },
        ParamFinding::LoadConstantsDoNotNarrowAnything {
            missing: Vec::<u8>::new(),
            outside: Vec::<u8>::new(),
        },
        ParamFinding::SilentSlotChanged {
            slot: 1,
            changes: 4,
        },
        ParamFinding::SiteValueChangesExceedWrites {
            site: "synth-a",
            writes: 1,
            value_changes: 2,
        },
        ParamFinding::SiteInvisibleRewritesAbsent,
    ] {
        assert!(findings.contains(&want), "missing {:?}", want.describe());
    }
    assert_eq!(findings.len(), 6, "six planted problems, six findings");
}

// ---------------------------------------------------------------------------
// The three requirements P5c19 hands back (planned P5b53 = a v4 contract that only
// adds fields). Unsatisfied today, and mechanically so.
// ---------------------------------------------------------------------------

/// A-5/A-6/A-7 stay open, no contract field claims to close them, and the live
/// reconciliation is silent on both requirement tables.
#[test]
fn the_parameter_load_requirements_are_still_unsampled() {
    let ids: Vec<&str> = PARAM_REQUIREMENTS.iter().map(|row| row.id).collect();
    assert_eq!(ids, vec!["A-5", "A-6", "A-7"], "P5c19's three requests");
    assert!(
        PARAM_REQUIREMENTS
            .iter()
            .all(|row| row.satisfied_by.is_none()),
        "one of them is closed: this test's premise is gone, and the golden reader \
         should now be doing a real event-level diff instead"
    );
    assert!(
        AXIS_FIELD_CONTRACT
            .iter()
            .all(|field| match field.satisfies {
                Some(id) => !ids.contains(&id),
                None => true,
            }),
        "a contract field claims to close a load requirement while the row is still open"
    );
}

/// The mechanical retirement leg for the new rows: a field may not claim A-5 on its
/// own. Half of the retirement is a red test, not a comment.
#[test]
fn a_contract_field_cannot_claim_a_load_requirement_alone() {
    let spoiled: Vec<double_dragon_ii::golden_audit::ContractField> = AXIS_FIELD_CONTRACT
        .iter()
        .map(|field| double_dragon_ii::golden_audit::ContractField {
            satisfies: if field.key == "dist" {
                Some("A-5")
            } else {
                field.satisfies
            },
            ..*field
        })
        .collect();
    // The other findings this call produces (the tiers it deliberately does not
    // hand over, the empty calibre block) are not what this test is about.
    let findings = double_dragon_ii::golden_audit::reconcile_axis_reads(
        &[(
            "v1",
            &double_dragon_ii::golden_audit::golden_field_keys(
                &double_dragon_ii::trace::default_trace_path(),
            )
            .expect("the v1 golden is readable"),
        )],
        &spoiled,
        PARAM_REQUIREMENTS,
        &[],
        &[],
        0,
    );
    let texts: Vec<String> = findings
        .iter()
        .map(|finding| format!("{finding:?}"))
        .collect();
    assert!(
        findings
            .iter()
            .any(|finding| format!("{finding:?}").contains("RequirementRowDisagreesWithContract")),
        "a field claiming A-5 against an open row must be reported: {texts:?}"
    );
}
