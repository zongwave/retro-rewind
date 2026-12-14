//! P77z: the opening boundary, authored by the domain instead of handed in by
//! a booted emulator.
//!
//! Every ride in this suite so far began from a machine the test had already
//! booted: [`crate::domain_tick_frame_tests::boot_quiet_game`] parks the CPU in
//! the main loop, the test reads that state back, and the domain is *handed* it
//! through [`Game::new`]. That proves the domain carries a game correctly, but
//! it leaves the first boundary of a game outside the model — a front end that
//! wants to open a game without an Apple II in the room has nowhere to start.
//!
//! This module closes that gap by measuring what boot actually contributes:
//!
//! 1. [`the_domain_attracts_where_the_booted_machine_sits`] — the boundary the
//!    CPU rests at (`$4044`, the key loop) is `DomainSnapshot::default()` plus
//!    the restored high score, field for field, and its HIRES page has no lit
//!    byte on either side. So the domain's empty state is not a placeholder
//!    standing in for boot; it *is* the attract state, and the one value boot
//!    hands over is the battery-backed high score (`$42E6/$42E7`).
//! 2. [`the_cold_open_and_the_restart_are_the_same_transition`] — the frame that
//!    leaves the key loop for a first game is the frame that leaves a destroyed
//!    gun, so [`Game::opening`] and [`Game::restart_frame`] are one transition.
//!    The page the domain writes for it matches the machine byte for byte
//!    (228 lit bytes), including the RNG latch, which the domain reaches by
//!    running its own rules — nothing pokes it.
//! 3. [`a_ride_from_the_domains_own_opening_holds_the_page`] — steered and fired
//!    through the device ports from that self-authored first boundary, 600
//!    frames hold the whole 8 KiB page and every field.
//!
//! What this module does **not** prove: a life opened this way does not end on its
//! own inside 600 frames — with no board injected nothing destroys the gun, so the
//! end-of-life exit stays [`crate::domain_device_ride_tests`] ground (which injects
//! a bomber wave to get one).
//!
//! 【P82a】the first item of this list used to read "the attract *screen* is not
//! modelled … the text page (`$0400-$07FF`), where the score board lives, is not in
//! the domain at all". That is no longer true: `sabotage-domain` carries the text
//! page (`text.rs`), `$6D8C`'s script (`title.rs`) and prints it from
//! [`Game::attract`], and `domain_title_screen_tests` compares all 960 displayed
//! cells — plus `$78`/`$7E` — against the machine at this same boundary, with the
//! fused layer both on and off. What stays as it was: at this boundary the machine
//! has lit nothing on HIRES, so darkness is all there is to agree on there.

use crate::domain_device_ride_tests::scripted_key;
use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{diff_fields, quiet_input};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{Bcd16, DomainSnapshot, Game, LateEntryInput, OpeningInput, RestartInput};

/// The steer key the key loop accepts: `$D9` ("Y").
const STEER_KEY: u8 = 0xd9;

/// The register values the late-entry header (`$40DD`) is entered with on the
/// frame that leaves the key loop: `X` after the reload tail's walk, `A` from
/// the last paddle reading. Fixed by the code path, not by the score or the
/// seed — pin 2 checks them by failing the whole page if they are wrong.
const LATE_AT_OPENING: LateEntryInput = LateEntryInput { x: 0xff, a: 0x34 };

/// The one boundary a booted machine offers before a game exists: `boot_to_title`
/// parks the CPU in the key loop with the paddles parked and no buttons held.
fn booted_machine(high_score: u32) -> SemanticMachine {
    let mut m = SemanticMachine::new();
    assert_eq!(
        m.boot_to_title(Some(high_score)),
        KEYLOOP,
        "boot should hand us the key-loop boundary"
    );
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.button_down(0, false);
    m.button_down(1, false);
    m
}

/// The domain's own opening frame, for the same steer key and parked paddles.
fn domain_opening(high_score: Bcd16) -> Game {
    Game::opening(
        high_score,
        OpeningInput {
            restart: RestartInput {
                keyboard: STEER_KEY,
                paddle_counts: [0, 0],
            },
            late: LATE_AT_OPENING,
            frame: quiet_input(),
        },
    )
}

/// Pin 1: an empty domain *is* the boundary the booted machine sits at.
#[test]
fn the_domain_attracts_where_the_booted_machine_sits() {
    // The high score is what boot restores, so it is the one thing varied here.
    // 1_234 arrives as packed BCD: `$42E6 = $34`, `$42E7 = $12`.
    for (score, expected) in [(0u32, Bcd16::ZERO), (1_234, Bcd16::new(0x34, 0x12))] {
        let m = booted_machine(score);
        let machine = m.domain_snapshot();
        assert_eq!(
            machine.high_score, expected,
            "score {score} should reach the high-score pair as packed BCD"
        );

        let attract = Game::attract(expected);
        let diffs = diff_fields(attract.snapshot(), &machine);
        assert!(
            diffs.is_empty(),
            "score {score}: the domain's attract state should equal the machine at {KEYLOOP:#06x}, got {diffs:?}"
        );

        // Nothing but the high score separates an untouched snapshot from this
        // boundary: no field is a boot residue the domain would have to know.
        let from_default = diff_fields(&DomainSnapshot::default(), attract.snapshot());
        let names: Vec<&str> = from_default
            .iter()
            .map(|entry| entry.split(':').next().unwrap_or_default())
            .collect();
        let expected_names: Vec<&str> = if score == 0 {
            vec![]
        } else {
            vec!["high_score"]
        };
        assert_eq!(
            names, expected_names,
            "score {score}: only the restored high score may separate default from attract"
        );

        // And the page agrees: the machine has drawn nothing on HIRES yet, and
        // the domain's blank page is the same 8 KiB of zeros.
        let page = page_of(&m);
        assert_eq!(
            page.iter().filter(|byte| **byte != 0).count(),
            0,
            "score {score}: the machine's HIRES page should be dark at the key loop"
        );
        assert_eq!(
            attract.page().page(),
            page.as_slice(),
            "score {score}: the domain's blank page and the machine's page differ"
        );
    }
}

/// Pin 2: opening a first game is the same machine transition as restarting one,
/// and the domain produces its page without being told any pixels.
#[test]
fn the_cold_open_and_the_restart_are_the_same_transition() {
    for score in [0u32, 1_234] {
        let mut m = booted_machine(score);
        let attract = m.domain_snapshot();

        // The machine's side: one accepted key in the loop, one frame.
        m.key_down(STEER_KEY);
        let pc = m.run_frame(400_000);
        m.key_up();
        assert_eq!(
            pc, MAIN,
            "score {score}: the key-loop frame should end inside the main loop"
        );
        let machine = m.domain_snapshot();
        let machine_page = page_of(&m);

        // The domain's side: the same key, from its own attract state.
        let game = domain_opening(attract.high_score);
        let diffs = diff_fields(game.snapshot(), &machine);
        assert!(
            diffs.is_empty(),
            "score {score}: the domain's opening frame should equal the machine's, got {diffs:?}"
        );

        // The page is the part that cannot be satisfied by copying a snapshot:
        // the opening frame draws the ground, the gun and the score line, and
        // the domain has to author all of it from its own tables and art.
        let lit = machine_page.iter().filter(|byte| **byte != 0).count();
        assert_eq!(
            lit, 228,
            "score {score}: the opening frame lights 228 page bytes, so this comparison is not vacuous"
        );
        let residual: Vec<(u16, u8, u8)> = machine_page
            .iter()
            .enumerate()
            .filter(|(index, byte)| game.page().page()[*index] != **byte)
            .map(|(index, byte)| (0x2000 + index as u16, game.page().page()[index], *byte))
            .collect();
        assert_eq!(
            residual,
            Vec::new(),
            "score {score}: page bytes the domain wrote differently: {residual:?}"
        );

        // The RNG latch is part of that: the frame mixes it while allocating the
        // opening board, and both sides land on the same word. The domain side is
        // never poked, so an agreement here is the domain computing the latch.
        assert_eq!(
            game.snapshot().rng_state,
            machine.rng_state,
            "score {score}: the opening frame's RNG latch should be authored, not handed over"
        );
        assert_eq!(
            game.snapshot().rng_state,
            0x291b,
            "score {score}: the opening latch is the same word whatever boot restored"
        );
    }
}

/// Pin 3: a life steered through the device ports from a boundary the domain
/// authored itself, held frame by frame for ten seconds.
#[test]
fn a_ride_from_the_domains_own_opening_holds_the_page() {
    let mut m = booted_machine(0);
    let attract = m.domain_snapshot();
    m.key_down(STEER_KEY);
    assert_eq!(m.run_frame(400_000), MAIN);
    m.key_up();
    let mut game = domain_opening(attract.high_score);
    let mut previous_page = page_of(&m);

    let mut strobes = 0u32;
    let mut fire_requests = 0u32;
    let mut allocations = 0u32;
    let mut live_max = 0usize;
    let mut angles = std::collections::BTreeSet::new();
    let mut gun_timer_frames = 0u32;
    let mut touched = 0usize;
    let mut frames = 0u32;
    for frame in 0..600u32 {
        if let Some(key) = scripted_key(frame) {
            m.key_down(key);
        }
        let input = m.device_readings();
        if input.keyboard & 0x80 != 0 {
            strobes += 1;
            if input.keyboard != 0xc4 && input.keyboard != 0xc6 {
                fire_requests += 1;
            }
        }
        let live_before = game
            .snapshot()
            .shells
            .iter()
            .filter(|shell| shell.active != 0)
            .count();
        game.tick(input);
        let snapshot = game.snapshot();
        let live = snapshot
            .shells
            .iter()
            .filter(|shell| shell.active != 0)
            .count();
        if live > live_before {
            allocations += 1;
        }
        live_max = live_max.max(live);
        angles.insert(snapshot.current_gun_angle);
        let pc = m.run_frame(400_000);
        m.key_up();
        let page = page_of(&m);
        touched += page
            .iter()
            .enumerate()
            .filter(|(index, byte)| **byte != previous_page[*index])
            .count();
        previous_page = page;
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert_eq!(pc, MAIN, "frame {frame}: the ride should stay in the main loop, and the fields should agree: {diffs:?}");
        assert!(
            diffs.is_empty(),
            "frame {frame}: fields diverged after a domain-authored opening: {diffs:?}"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain page and the machine page differ"
        );
        gun_timer_frames += u32::from(snapshot.exploding_gun_counter != 0);
        frames = frame + 1;
    }
    assert_eq!(frames, 600, "the ride should have run its full length");
    assert_eq!(
        strobes, 375,
        "frames where the keyboard latch carried a strobe"
    );
    assert_eq!(fire_requests, 75, "fire requests the space key strobed");
    assert_eq!(
        allocations, 5,
        "shells the device fire key put on the board from this opening"
    );
    assert_eq!(live_max, 2, "most shells live at once");
    assert_eq!(
        angles,
        std::collections::BTreeSet::from([4, 6, 8, 10, 12]),
        "gun angles the two steer keys visited"
    );
    assert_eq!(
        gun_timer_frames, 0,
        "with no board injected nothing destroys the gun, so this ride never reaches the restart boundary"
    );
    assert_eq!(
        touched, 49_803,
        "page bytes changed at some point in the ride, so the ride cannot pass by holding an untouched screen"
    );
}
