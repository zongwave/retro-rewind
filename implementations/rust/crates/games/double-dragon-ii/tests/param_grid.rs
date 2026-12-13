//! R-PARAM-1 model grid: the one-shot parameter load, exhaustively.
//!
//! Scope, stated where it cannot be missed: everything here is the **model's own
//! consistency**. It quantifies over `HandlerBlock`, which is the crate's name for
//! the five blocks P5b51 §9 read, and it checks that the at-most-once property
//! holds by construction and that the residency key behaves as the rule says.
//!
//! It does **not** prove anything about the machine. The machine-side life of the
//! parameter is witnessed against the golden in `tests/param_lifecycle.rs`, and the
//! numeric routing index each block uses is still unsampled (requirement A-5), so
//! nothing here could be compared to a read of the original program.

use double_dragon_ii::golden_audit::AXIS_BAND;
use double_dragon_ii::param::{HandlerBlock, ParamArm, ParamLoad, SlotArm};
use double_dragon_ii::EntityTable;

/// The five blocks, in order.
const BLOCKS: [HandlerBlock; 5] = HandlerBlock::ALL;

/// Sequences of block entries, exhaustively, up to `depth`.
fn sequences(depth: usize) -> Vec<Vec<HandlerBlock>> {
    let mut level = vec![Vec::new()];
    for _ in 0..depth {
        let mut next = Vec::new();
        for prefix in &level {
            for block in BLOCKS {
                let mut grown = prefix.clone();
                grown.push(block);
                next.push(grown);
            }
        }
        level = next;
    }
    level
}

/// Grants produced by feeding one sequence to a single slot.
fn grants(sequence: &[HandlerBlock]) -> Vec<u8> {
    let mut arm = SlotArm::empty();
    sequence
        .iter()
        .filter_map(|block| arm.enter(*block))
        .collect()
}

/// P5b51 §9 read five blocks and their constants. Pinned as read, with a floor on
/// the roster and a zero-mismatch check per block.
///
/// Proves the crate's table equals the five in-band readings. Does not prove the
/// readings are right, and does not make the set closed: see
/// `the_load_constants_are_not_a_range_constraint` in `param_lifecycle.rs`.
#[test]
fn each_block_loads_the_constant_p5b51_read() {
    assert_eq!(BLOCKS.len(), 5, "P5b51 §9 names five blocks");
    let read = [
        (HandlerBlock::Pose7ScaleA, 2u8),
        (HandlerBlock::Pose7ScaleB, 3),
        (HandlerBlock::Knockback, 3),
        (HandlerBlock::SlotInitTailB, 4),
        (HandlerBlock::State72Table, 1),
    ];
    for (block, want) in read {
        assert!(BLOCKS.contains(&block), "{block:?} missing from the roster");
        assert_eq!(block.load_d(), want, "{block:?} load constant");
    }
    assert_eq!(
        HandlerBlock::LOAD_VALUES,
        [1, 2, 3, 4],
        "five writers, four distinct values: 3 is loaded twice"
    );
}

/// The rule's own words: a block loads once, and staying in it loads nothing more.
#[test]
fn a_block_loads_once_and_staying_in_it_loads_nothing() {
    for block in BLOCKS {
        let mut arm = SlotArm::empty();
        assert_eq!(arm.armed(), None, "{block:?} starts unarmed");
        assert_eq!(
            arm.enter(block),
            Some(block.load_d()),
            "{block:?} first entry must grant its load"
        );
        for step in 1..20 {
            assert_eq!(
                arm.enter(block),
                None,
                "{block:?} entry {step} inside its own residency must grant nothing"
            );
        }
        assert_eq!(arm.armed(), Some(block), "{block:?} stays armed");
    }
}

/// Residency is the routing index, and the only key the model has. Exhaustive over
/// the 5x5 transition matrix: a grant exactly when the block changes.
#[test]
fn the_residency_key_is_the_routing_index_itself() {
    let mut granted = 0;
    let mut refused = 0;
    for from in BLOCKS {
        for to in BLOCKS {
            let mut arm = SlotArm::empty();
            assert!(arm.enter(from).is_some(), "cold entry must grant");
            let again = arm.enter(to);
            if from == to {
                assert_eq!(again, None, "{from:?} then {to:?} is one residency");
                refused += 1;
            } else {
                assert_eq!(
                    again,
                    Some(to.load_d()),
                    "{from:?} then {to:?} is a new routing index"
                );
                granted += 1;
            }
            assert_eq!(
                SlotArm::same_residency(Some(from), to),
                from == to,
                "the stated residency test must agree with the grants"
            );
        }
    }
    assert_eq!(
        (granted, refused),
        (20, 5),
        "the 5x5 matrix must split 20/5"
    );
}

/// Over **every** entry sequence up to length four, the number of grants is exactly
/// one plus the number of index changes. This is the at-most-once property in its
/// quantified form, and it is the leg that would catch a re-arm path.
#[test]
fn every_entry_sequence_grants_once_per_index_change() {
    let mut sequences_checked = 0;
    let mut grants_checked = 0;
    for depth in 1..=4 {
        for sequence in sequences(depth) {
            let want = 1 + sequence
                .windows(2)
                .filter(|pair| pair[0] != pair[1])
                .count();
            let got = grants(&sequence);
            assert_eq!(got.len(), want, "sequence {sequence:?}");
            let want_values: Vec<u8> = std::iter::once(sequence[0])
                .chain(
                    sequence
                        .windows(2)
                        .filter(|pair| pair[0] != pair[1])
                        .map(|pair| pair[1]),
                )
                .map(HandlerBlock::load_d)
                .collect();
            assert_eq!(got, want_values, "sequence {sequence:?} values");
            sequences_checked += 1;
            grants_checked += got.len();
        }
    }
    // 5 + 25 + 125 + 625 sequences: the grid really enumerated them.
    assert_eq!(sequences_checked, 780, "enumeration must be exhaustive");
    assert!(grants_checked > 700, "and it must not have been empty");
}

/// A slot stays armed until a **different** block arrives: across the same
/// exhaustive sequences the arm never returns to unarmed, so there is no re-arm
/// path in the model. (The complementary claim — that the machine has no writer
/// clearing bit 7 either — is P5b52 §0.2's, and no test here can reach it.)
#[test]
fn the_arm_is_never_reset_to_unarmed() {
    for depth in 1..=3 {
        for sequence in sequences(depth) {
            let mut arm = SlotArm::empty();
            for block in &sequence {
                arm.enter(*block);
            }
            assert_eq!(
                arm.armed(),
                sequence.last().copied(),
                "after {sequence:?} the arm must still name the last block"
            );
            assert!(arm.armed().is_some(), "nothing in a sequence unarms a slot");
        }
    }
}

/// Sixty frames inside one residency load once; so does a whole band's worth. The
/// model has no clock, and this pins the consequence that matters: passing time
/// without a routing-index change grants nothing.
#[test]
fn staying_in_one_block_for_a_whole_band_loads_once() {
    let frames = usize::try_from(AXIS_BAND.1 - AXIS_BAND.0 + 1).expect("small band");
    assert!(frames > 2000, "the sampled band is thousands of frames");
    for block in BLOCKS {
        let mut arm = SlotArm::empty();
        let mut granted = 0;
        for _ in 0..frames {
            if arm.enter(block).is_some() {
                granted += 1;
            }
        }
        assert_eq!(
            granted, 1,
            "{block:?} over {frames} entries: one load, not one per frame"
        );
    }
}

/// Slots are armed separately: interleaving two slots reproduces each slot's
/// standalone behaviour, for every pair of slots and every pair of blocks.
#[test]
fn seven_slots_never_share_an_arm() {
    assert_eq!(EntityTable::COUNT, 7, "the traced table has seven slots");
    for first in 0..EntityTable::COUNT {
        for second in 0..EntityTable::COUNT {
            if first == second {
                continue;
            }
            for block in BLOCKS {
                let mut table = ParamArm::new();
                // Interleave: the second slot's traffic must not disturb the first.
                let a = table.enter(first, block);
                let b = table.enter(second, block);
                let c = table.enter(first, block);
                let d = table.enter(second, block);
                assert_eq!(
                    a,
                    Some(ParamLoad {
                        slot: first,
                        block,
                        d: block.load_d()
                    }),
                    "cold slot {first}"
                );
                assert_eq!(
                    b,
                    Some(ParamLoad {
                        slot: second,
                        block,
                        d: block.load_d()
                    }),
                    "cold slot {second}"
                );
                assert_eq!(c, None, "slot {first} is still in its residency");
                assert_eq!(d, None, "slot {second} is still in its residency");
                assert_eq!(table.armed(first), Some(block));
                assert_eq!(table.armed(second), Some(block));
            }
        }
    }
}

/// An empty table grants nothing and arms nothing: the cold arm is not a hidden
/// load, and every test above starts from it.
#[test]
fn a_fresh_table_arms_nothing() {
    let table = ParamArm::new();
    for slot in 0..EntityTable::COUNT {
        assert_eq!(table.armed(slot), None, "slot {slot} starts unarmed");
    }
    for block in BLOCKS {
        assert!(
            block.load_d() > 0,
            "a block that loads zero would make the grant indistinguishable from silence"
        );
    }
    // The Some/None split the whole grid rests on must be real, not a tautology:
    // the same block refused and a different block granted on identical state.
    let mut stayed = SlotArm::empty();
    stayed.enter(HandlerBlock::Knockback);
    assert_eq!(stayed.enter(HandlerBlock::Knockback), None);
    let mut moved = SlotArm::empty();
    moved.enter(HandlerBlock::Knockback);
    assert_eq!(moved.enter(HandlerBlock::Pose7ScaleB), Some(3));
}
