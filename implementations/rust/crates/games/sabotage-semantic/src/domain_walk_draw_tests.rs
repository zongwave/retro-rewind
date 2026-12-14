//! P77n: the domain draws the walking trooper, and the drawing is the machine's.
//!
//! [`sabotage_domain::Screen::walking_para_pass`] is the domain's own copy of
//! `$5A6B..$5B25` — six rows by two adjacent page columns of raw XOR. Two
//! questions have to be answered before it can join the frame model, and the
//! tests below answer them in order:
//!
//! 1. **Is the domain's art the ROM's art?** All 84 bytes are re-read through the
//!    machine's own `$5B4A` pointer table (`$5A6B`'s addressing law), not pasted
//!    from a listing.
//! 2. **Is that pass what actually moved the ground band?** `domain_ground_band_tests`
//!    established that in the pinned frames the whole HIRES page changes only
//!    through one machine step, reached at `$58F8`, and that two `$5A6B` calls
//!    reproduce it. Those same witnesses are replayed here with **domain** code:
//!    starting from the frame's opening page, two calls to
//!    [`sabotage_domain::Screen::walking_para_pass`] at the walker's erase and draw
//!    coordinates must produce the machine's page for that frame **byte for byte
//!    over all 8 KiB** — not "a band that looks right".
//!
//! The last test is the negative control that gives the first two teeth: leaving
//! either pass out, or drawing the draw pass at the frame-entry coordinates on a
//! reseat frame, leaves a page the machine does not have.
//!
//! Not proven here: that the domain can **derive** those coordinates. On a
//! straight frame (`$5B26 | $5B2D != 0`) the machine erases at the coordinates it
//! already holds, so the erase placement is carried state; on a reseat frame the
//! cycle restart first rewrites `$5B29`/`$5B2A`/`$5B2B` and only then draws. The
//! test asserts which of the two each witness is, and leaving the reseat
//! arithmetic to the frame wiring is deliberate — that is the next slice.

use crate::domain_ground_band_tests::{all_witnesses, page_of, ride};
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::SemanticMachine;
use sabotage_domain::{
    walk_art, Screen, WALK_ART, WALK_ART_BYTES, WALK_ART_FRAMES, WALK_ART_POINTER_TABLE,
};

/// `$5A6B draw_walking_para`'s inputs, so the replay can name what it fed.
const PARWALK_X_HI: u16 = 0x5b29;
const PARWALK_X_LO: u16 = 0x5b2a;
const PARWALK_Y: u16 = 0x5b2b;

/// Read the art the way `$5A6B` does: `$5B4A + 2 * index`, then twelve bytes.
fn rom_art(m: &SemanticMachine, index: u8) -> [u8; WALK_ART_BYTES] {
    let slot = WALK_ART_POINTER_TABLE + u16::from(index) * 2;
    let lo = u16::from(m.peek(slot));
    let hi = u16::from(m.peek(slot + 1));
    let base = (hi << 8) | lo;
    let mut art = [0u8; WALK_ART_BYTES];
    art.iter_mut()
        .enumerate()
        .for_each(|(k, byte)| *byte = m.peek(base + u16::try_from(k).expect("twelve art bytes")));
    art
}

/// The domain's copy of `$5B64..$5BBB` **is** the ROM's, byte for byte, read
/// through the pointer table the drawer itself uses.
#[test]
fn the_domain_walk_art_is_the_roms_table() {
    let m = boot_quiet_game(0);
    for index in 0..WALK_ART_FRAMES as u8 {
        let pointer = u16::from(m.peek(WALK_ART_POINTER_TABLE + u16::from(index) * 2))
            | (u16::from(m.peek(WALK_ART_POINTER_TABLE + u16::from(index) * 2 + 1)) << 8);
        assert_eq!(
            pointer,
            0x5b64 + u16::from(index) * WALK_ART_BYTES as u16,
            "frame {index} is not addressed as `$5B64 + 12 * index`"
        );
        assert_eq!(
            rom_art(&m, index),
            WALK_ART[usize::from(index)],
            "frame {index} of the domain's art table differs from the ROM"
        );
    }
    assert_eq!(walk_art(WALK_ART_FRAMES as u8), None);
}

/// The pinned witnesses, drawn by the domain: opening page + two domain passes
/// == the machine's page for the whole frame, over the full 8 KiB.
#[test]
fn the_domain_draws_the_walker_where_the_machine_drew_it() {
    for w in all_witnesses() {
        let tag = format!("seed {} frame {}", w.seed, w.frame);
        let (mut m, _snap, _page) = ride(w.seed, w.frame);
        let start = page_of(&m);
        let mut screen = Screen::from_page(&start).expect("a page-sized buffer");

        for (which, placement) in [("erase", w.erase), ("draw", w.draw)] {
            let art = walk_art(placement.2).unwrap_or_else(|| {
                panic!("{tag}: animation index {} is off the table", placement.2)
            });
            assert_eq!(
                screen.walking_para_pass(placement.1, placement.0, art),
                WALK_ART_BYTES,
                "{tag}: the {which} pass should reach the page in full"
            );
        }

        assert_eq!(
            crate::MAIN,
            m.run_frame(400_000),
            "{tag}: the machine did not finish the frame"
        );
        assert_eq!(
            screen.page(),
            page_of(&m).as_slice(),
            "{tag}: two domain walking_para_pass calls did not reproduce the frame's page"
        );

        // Where the walker stands once the frame is over is exactly where the
        // draw pass painted — the coordinates are carried state, not a reading
        // of this one frame.
        assert_eq!(
            (
                m.peek(PARWALK_X_HI),
                m.peek(PARWALK_Y),
                m.peek(PARWALK_X_LO)
            ),
            w.draw,
            "{tag}: the drawer's coordinates are not what the frame ended with"
        );
    }
}

/// A straight frame (`$5B26 | $5B2D != 0`) erases at the coordinates it holds at
/// frame entry, so the erase placement is not a mystery to model: it **is** the
/// walker's own state.
#[test]
fn a_straight_frame_erases_at_the_coordinates_it_already_holds() {
    for w in all_witnesses().into_iter().filter(|w| w.mover != 0) {
        let tag = format!("seed {} frame {}", w.seed, w.frame);
        let (m, _snap, _page) = ride(w.seed, w.frame);
        assert_eq!(
            w.erase, w.entry,
            "{tag}: mover {} should have taken the straight path",
            w.mover
        );
        assert_eq!(
            (
                m.peek(PARWALK_X_HI),
                m.peek(PARWALK_Y),
                m.peek(PARWALK_X_LO)
            ),
            w.entry,
            "{tag}: the machine's walker is elsewhere at frame entry"
        );
    }
}

/// The negative control. Each witness's page must move if a pass is dropped or
/// the draw is painted at the wrong coordinates — otherwise the byte-for-byte
/// equality above would be satisfied by a page that never changes.
#[test]
fn dropping_a_pass_or_misplacing_the_draw_leaves_a_page_the_machine_never_had() {
    for w in all_witnesses() {
        let tag = format!("seed {} frame {}", w.seed, w.frame);
        let (mut m, _snap, _page) = ride(w.seed, w.frame);
        let start = page_of(&m);
        let mut only_erase = Screen::from_page(&start).expect("a page-sized buffer");
        let art_erase = walk_art(w.erase.2).expect("a pinned animation index");
        only_erase.walking_para_pass(w.erase.1, w.erase.0, art_erase);

        let mut misdrawn = Screen::from_page(&start).expect("a page-sized buffer");
        misdrawn.walking_para_pass(w.erase.1, w.erase.0, art_erase);
        let art_entry = walk_art(w.entry.2).expect("a pinned animation index");
        misdrawn.walking_para_pass(w.entry.1, w.entry.0, art_entry);

        assert_eq!(
            crate::MAIN,
            m.run_frame(400_000),
            "{tag}: the machine did not finish the frame"
        );
        let machine = page_of(&m);
        assert_ne!(
            only_erase.page(),
            machine.as_slice(),
            "{tag}: the erase pass alone already matched — the frame moved nothing"
        );
        if w.entry != w.draw {
            assert_ne!(
                misdrawn.page(),
                machine.as_slice(),
                "{tag}: drawing at the entry coordinates also matched"
            );
        }
    }
}
