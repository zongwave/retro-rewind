//! P274a: a census of the **machine-shape hardware-reading surface** of
//! `sabotage-domain` — the public types and doors through which a caller could
//! still hand the semantic core a raw device reading (a `$C000` byte, a paddle
//! counter count, a button state, a register pair).
//!
//! Why this census exists. The standing goal 「去直接硬件访问」 needs a precise
//! map of what "hardware access" still means inside this crate before any of it
//! can be quarantined or removed. 【P175a】→【P186a】 already moved the
//! *production* path onto semantic doors — a key press ([`Game::press_key`]), a
//! trimpot *position* ([`Game::tick_positions`],
//! [`Game::opening_from_press_at_positions`],
//! [`Game::restart_from_press_at_positions`]), a fire flag, and the player-policy
//! aim/trigger pair — so a front end (``sabotage-native --domain`` /
//! `SabotageWasm::domain`) never names a reading. The surface counted here is
//! therefore **witness / machine-shape** surface: it has **zero** production and
//! **zero** front-end callers (grep, P274a inventory, `/tmp/p274_hw_inventory.md`),
//! and its only callers are the differential harness in `sabotage-semantic` that
//! reproduces a machine run.
//!
//! **The measurement rule, stated so the number is reproducible.** A
//! *machine-shape type* is a public struct whose public fields carry a raw device
//! reading or bundle other machine-shape types: [`GunInput`], [`RestartInput`],
//! [`LateEntryInput`], [`OpeningInput`]. A *machine-shape door* is a public
//! function that takes one of those types, or a raw reading (`u8` count,
//! `[bool; 2]` buttons, an `x`/`a` register pair), as an **input**. Counted at
//! P274a: **4** types, **7** `Game` doors, **4** free stepping-stone functions.
//!
//! 【P276a】 moved the counted surface into the [`machine_shape`] module — the
//! four types and four free steps verbatim, the seven doors as [`MachineShape`]
//! trait methods. The count is unchanged; the door pins below now name the
//! trait path, so a door that disappears, is renamed or is retyped turns this
//! file red at build time.
//!
//! This is a **census, not yet a ratchet**: it pins the surface so a removal
//! batch has an exact before/after, and so any *new* machine-shape door has to be
//! added to this list — and argued with in the ledger — to be visible. The teeth
//! below pin the field sets by construction and the door signatures by coercion,
//! so deleting or retyping any of them turns this file red.

use crate::game::Game;
use crate::input::TurretInputWorld;
use crate::machine_shape::{GunInput, LateEntryInput, MachineShape, OpeningInput, RestartInput};
use crate::score::Bcd16;
use crate::RestartOutcome;

/// The machine-shape types (see the module doc for the rule).
const MACHINE_SHAPE_TYPES: usize = 4;
/// Raw device-reading fields across the four types: `GunInput` 3 + `RestartInput`
/// 2 + `LateEntryInput` 2 = **7**. (`OpeningInput`'s three fields bundle
/// machine-shape *types* rather than raw readings, so they are not counted here.)
const RAW_READING_FIELDS: usize = 7;
/// The machine-shape doors on [`Game`].
const MACHINE_SHAPE_GAME_DOORS: usize = 7;
/// The machine-shape free stepping-stone functions.
const MACHINE_SHAPE_FREE_STEPS: usize = 4;

/// Pin the seven [`Game`] door signatures by coercion: a deleted, renamed or
/// retyped door stops this from compiling, which is the census catching the
/// change at build time rather than at review time.
#[allow(clippy::too_many_arguments)]
fn pin_game_door_signatures(
    _opening: fn(Bcd16, OpeningInput) -> Game,
    _opening_after_keyloop: fn(Bcd16, RestartInput, GunInput) -> Game,
    _tick: fn(&mut Game, u8, [bool; 2]) -> GunInput,
    _restart_frame: fn(&mut Game, RestartInput, LateEntryInput, GunInput) -> RestartOutcome,
    _restart_after_death: fn(&mut Game, RestartInput, GunInput) -> RestartOutcome,
    _restart_from_press_by_hand: fn(&mut Game, [u8; 2], u8, [bool; 2]) -> RestartOutcome,
    _opening_from_press_by_hand: fn(Bcd16, u8, [u8; 2], u8, [bool; 2]) -> Game,
) {
}

#[test]
fn the_machine_shape_data_surface_is_exactly_four_types() {
    // Pin the field sets by exact construction: adding, removing or renaming any
    // public field stops these literals from compiling.
    let gun = GunInput {
        keyboard: 0,
        paddle_count: 0,
        paddle_buttons: [false, false],
    };
    let restart = RestartInput {
        keyboard: 0,
        paddle_counts: [0, 0],
    };
    let late = LateEntryInput { x: 0, a: 0 };
    let opening = OpeningInput {
        restart,
        late,
        frame: gun,
    };

    assert_eq!(
        MACHINE_SHAPE_TYPES, 4,
        "GunInput/RestartInput/LateEntryInput/OpeningInput"
    );
    assert_eq!(RAW_READING_FIELDS, 7, "3 + 2 + 2 raw reading fields");
    // Touch every field so the literals are not dead and the census reads them.
    assert_eq!(
        (
            opening.frame.keyboard,
            opening.frame.paddle_count,
            opening.frame.paddle_buttons,
            opening.restart.keyboard,
            opening.restart.paddle_counts,
            opening.late.x,
            opening.late.a,
        ),
        (0, 0, [false, false], 0, [0, 0], 0, 0),
        "the seven raw reading fields, in type order",
    );
}

#[test]
fn the_machine_shape_doors_are_exactly_this_list() {
    pin_game_door_signatures(
        <Game as MachineShape>::opening,
        <Game as MachineShape>::opening_after_keyloop,
        <Game as MachineShape>::tick,
        <Game as MachineShape>::restart_frame,
        <Game as MachineShape>::restart_after_death,
        <Game as MachineShape>::restart_from_press_by_hand,
        <Game as MachineShape>::opening_from_press_by_hand,
    );

    // The four free stepping stones resolve; a deleted one stops this compiling.
    // (Their signatures are pinned where the harness uses them; here existence is
    // the claim, and `TurretInputWorld`'s lifetime keeps the coercion out.)
    let _free_steps = (
        crate::machine_shape::turret_input_step,
        crate::machine_shape::restart_step,
        crate::machine_shape::restart_step_with_page,
        crate::machine_shape::late_entry_step,
    );
    let _: fn(&mut TurretInputWorld<'_>, GunInput) -> bool =
        crate::machine_shape::turret_input_step;

    assert_eq!(MACHINE_SHAPE_GAME_DOORS, 7, "opening/opening_after_keyloop/tick/restart_frame/restart_after_death/restart_from_press_by_hand/opening_from_press_by_hand");
    assert_eq!(
        MACHINE_SHAPE_FREE_STEPS, 4,
        "turret_input_step/restart_step/restart_step_with_page/late_entry_step"
    );
}

#[test]
fn the_production_path_needs_no_machine_shape_door() {
    // The census's premise, witnessed: a whole opening → ride → death → restart
    // cycle runs through the semantic doors alone. This is the same claim
    // `lifecycle_tests::six_board_free_lives_print_the_score_they_died_with` makes
    // over 6,000 frames; here it is stated at the input boundary, on one life, so
    // the census's "zero production callers" has a runnable anchor.
    let mut game = Game::attract(crate::score::Bcd16::ZERO);
    // The key loop accepts the steer key (`$D9`, the 'Y' steer); an aim key would
    // leave the session parked. Named here by its machine value, as front_end's
    // `STEER` is.
    game.press_key(0xd9);
    assert_eq!(
        game.restart_from_press_at_positions([0.0, 0.0], false),
        RestartOutcome::Restarted,
        "the restart door a front end actually calls",
    );
    for _ in 0..8 {
        game.tick_positions([0.0, 0.0], false);
    }
    // Every door above ran on semantic input; no GunInput/RestartInput was ever
    // handed to the session by a caller.
}
