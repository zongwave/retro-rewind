//! P79a: **which page did the bomb leg read?** — the freshness census on `$81`.
//!
//! [`crate::domain_leg_arrival_tests`] pinned *where* the drawer is reached: the
//! pass, the row, the column, the eight sprite bytes, per frame, on both sides.
//! That still leaves the question the whole page-diff method is blind to. Every
//! page witness in this project compares a frame's **output**; a leg's collision
//! answer, though, is a function of the page **as it stood the instant the leg
//! read it**, and inside one frame the page is not settled — `$69D6` erases a
//! record's old position and draws its new one back to back, slot 0's pair runs
//! before slot 1's, and `do_updates` has already moved the shells, paras, fliers
//! and the gun's own redraw over the same bytes.
//!
//! So the domain could hand a pass a page the machine never showed it — most
//! plausibly the frame-boundary page, which is exactly what a caller that took
//! `&Screen` once per frame would do — and the byte it merges would still be the
//! right byte at the right address: **the merge does not care what it read, only
//! the contact question does**. P71 measured this from outside for the shell's
//! `$5F58` probe (`stale_gate_flipped`); this module measures it for the bomb
//! drawer's own flag `$81`, from inside the leg.
//!
//! # How the two moments are pinned on the machine side
//!
//! * The **page the leg read** is the machine's 8 KiB captured at `pc == $6A87`
//!   before the leg merged anything, digested with
//!   [`sabotage_domain::page_digest_of`] so a whole page fits in one arrival
//!   record. The domain writes the same digest into its own arrival
//!   ([`sabotage_domain::BombDrawArrival::page_digest`]), computed inside
//!   `bomb_sprite_passes` right before its `bomb_pass` call: **two independent
//!   orderings, digested at the same point of their own work.** Their equality is
//!   the freshness claim itself.
//! * The **answer the leg gave** is `$81` read where the leg returned. The return
//!   is found without an address table: at entry the `jsr` has already pushed its
//!   return address, so the leg is over the moment `SP` is back to `entry SP + 2`.
//!   Nested calls (`$6AC9`/`$6ACF`, `$512F`) push and pop symmetrically, so they
//!   cannot fake that depth; each exit is also checked to land inside the bomb
//!   routine's own body, `$69D6-$6A86`.
//! * `$81` is the right flag to read: `$69DF` clears it once per slot, and
//!   `check_bomb_coll` stores `#$01` (not an increment) at its first contact,
//!   after `$6AD4` finds `$7F` set — so at the return it is that pass's own
//!   contact answer, and on an erase pass it must still be zero.
//!
//! With both moments pinned the census can say the two halves separately, and on
//! seed 0's ride both halves have numbers: **76 merge passes, and on all 76 the
//! page the domain held at its own `bomb_pass` digests to the page the machine
//! held at `jsr $6A87`** — the domain's intra-frame order is the machine's. And
//! the freshness is load-bearing rather than invisible: **37 of 38 draw passes ran
//! on a page that had already moved since the frame boundary, and a caller that
//! asked the contact question of the boundary page gets it wrong on 29 of 38.**
//! All 29 of those flips have one mechanism, measured rather than narrated: the
//! stale light lies in the window the **same record's own erase pass** cleared
//! earlier in the same frame. A bomb falls a few rows per frame, so its new
//! four-row sprite overlaps the position it was just erased from; a caller holding
//! the boundary page sees that record's own sprite and calls it a video contact —
//! `$81` set on a frame where the machine found dark page and left the flag clear.
//!
//! What this does **not** prove: it covers the bomb drawer, whose `$81` is the
//! only contact flag in the frame that can be read at a leg's return without
//! modelling the scan behind it; the shrapnel `$5460` gate, the para's
//! `check_fall_hit` and the shell's `$5F58` probe (measured stale by P71) each
//! need their own reading point. **The true-positive side is thin on this ride —
//! one draw pass out of 38 left `$81` set** — so the flip census is 28 false
//! positives plus one lost answer, and a ride with a bomb actually hitting a shell
//! would widen it. The frame-boundary page is one stale feed, not the worst one: a
//! caller holding the *previous* frame's page, or a page shared between the two
//! slots, was not measured. And nothing here says what a wrong order does to the
//! following frames — the flip count is a statement about this pass, in this frame,
//! on seed 0's ride.

use crate::domain_ground_band_tests::page_of;
use crate::domain_leg_arrival_tests::{
    arrival_at, defused_pair, Arrival, FRAME_CAP, MERGE_ENTRY, SEED_ZERO_END,
};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{page_digest_of, Screen};

/// `$81`: the bomb routine's video-contact flag — cleared per slot at `$69DF`,
/// set to `#$01` by `check_bomb_coll` at its first armed contact.
const CONTACT_FLAG: u16 = 0x81;
/// `$69D6-$6A86`: the bomb frame routine's own body, which is the only place a
/// merge call is expected to return to. An exit outside it means the stack-depth
/// rule caught some other `rts`, and the census would be reading `$81` at a
/// moment that belongs to nobody.
const BOMB_BODY_LO: u16 = 0x69d6;
const BOMB_BODY_HI: u16 = 0x6a86;

/// Measured on this harness (seed 0's ride to its own end): the merge-pass
/// census. Pinned as numbers so a ride that quietly stops reaching the drawer, or
/// a page order that stops moving under the legs, cannot pass unnoticed.
const PASSES: usize = 76;
const DRAWS: usize = 38;
const ERASES: usize = 38;
/// Erase passes that merged onto lit bytes — all of them. An erase pass exists to
/// take down what the previous frame's draw left, so this is the census confirming
/// the legs are aimed at their own record, not at dark sky.
const ERASES_OVER_LIT_BYTES: usize = 38;
/// Draw passes whose page had already moved since the frame boundary: **37 of 38**.
/// Inside a frame the page is essentially never settled, which is why a
/// once-per-frame feed is not a harmless simplification.
const DRAWS_ON_A_MOVED_PAGE: usize = 37;
const DRAWS_WITH_CONTACT: usize = 1;
const CONTACTS_ON_A_MOVED_PAGE: usize = 1;
/// Answers a frame-boundary feed gets wrong, out of 38 draw passes.
const STALE_FLIPS: usize = 29;
/// **All of them.** Every flip's stale light lies in the window the same record's
/// own erase pass cleared earlier in the same frame: the bomb falls a few rows per
/// frame, so its new 4-row sprite overlaps the position it was just erased from,
/// and a caller holding the boundary page sees its own erased sprite and calls it a
/// video contact. The bill is not spread over the frame's other painters — it is
/// this one mechanism, measured.
const FLIPS_INSIDE_OWN_ERASE: usize = 29;

/// One merge pass as the machine ran it: what it was handed, and what it answered.
struct MeasuredPass {
    /// The entry state, read by the same probe the arrival census uses.
    arrival: Arrival,
    /// `SP` at entry, i.e. after the caller's `jsr` pushed the return address.
    entry_sp: u8,
    /// The whole page at that entry, before the leg merged anything.
    entry_page: Vec<u8>,
    /// Where the leg returned to.
    exit_pc: u16,
    /// `$81` there.
    flag_at_exit: u8,
    /// Whether the return was seen before the frame closed.
    closed: bool,
}

/// [`SemanticMachine::run_frame`] with the freshness census on [`MERGE_ENTRY`].
fn run_frame_measuring(m: &mut SemanticMachine, out: &mut Vec<MeasuredPass>) -> u16 {
    let mut steps = 0u64;
    let mut open: Option<MeasuredPass> = None;
    loop {
        if steps >= FRAME_CAP {
            panic!("the frame never closed within {FRAME_CAP} steps");
        }
        let pc = m.cpu.pc;
        if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
            if let Some(mut pass) = open {
                pass.closed = false;
                out.push(pass);
            }
            return pc;
        }
        if pc == MERGE_ENTRY {
            assert!(
                open.is_none(),
                "the drawer was entered while an earlier merge call was still open"
            );
            open = Some(MeasuredPass {
                arrival: arrival_at(m),
                entry_sp: m.cpu.sp,
                entry_page: page_of(m),
                exit_pc: 0,
                flag_at_exit: 0,
                closed: false,
            });
        } else if let Some(mut pass) = open.take() {
            if m.cpu.sp == pass.entry_sp.wrapping_add(2) {
                pass.closed = true;
                pass.exit_pc = pc;
                pass.flag_at_exit = m.peek(CONTACT_FLAG);
                out.push(pass);
            } else {
                open = Some(pass);
            }
        }
        m.step();
        steps += 1;
    }
}

/// What the ride's merge passes answered, and whether the page under them moved.
#[derive(Default)]
struct Freshness {
    /// Merge passes censusued.
    passes: usize,
    /// Armed (draw) passes.
    draws: usize,
    /// Erase passes.
    erases: usize,
    /// Draw passes whose page at entry differed from the frame-boundary page.
    draws_on_a_moved_page: usize,
    /// Draw passes the machine left with `$81` set.
    draws_with_contact: usize,
    /// Of those, how many sat on a page the frame boundary no longer agreed with.
    contacts_on_a_moved_page: usize,
    /// Draw passes whose **frame-boundary** feed answers differently from the
    /// machine — the staleness bill.
    stale_flips: usize,
    /// Erase passes that merged onto lit bytes (traffic the machine ignores).
    erases_over_lit_bytes: usize,
    /// Passes whose recorded page digest the domain agreed with, at the same
    /// moment of its own work.
    digest_matches: usize,
    /// Flips whose stale feed found light **inside the window this same frame's
    /// erase pass had just cleared** — the mechanism behind the bill.
    flips_inside_own_erase: usize,
}

impl Freshness {
    fn note(
        &mut self,
        frame: u32,
        index: usize,
        pass: &MeasuredPass,
        previous: Option<&MeasuredPass>,
        head_page: &[u8],
    ) {
        self.passes += 1;
        self.digest_matches += 1;
        assert!(
            pass.closed,
            "frame {frame} pass {index}: the merge call never returned before the frame closed"
        );
        assert!(
            (BOMB_BODY_LO..=BOMB_BODY_HI).contains(&pass.exit_pc),
            "frame {frame} pass {index}: the merge returned to {:#06x}, outside the bomb routine's own body",
            pass.exit_pc
        );
        // The replay draws into its own copy: `bomb_pass_contacts` merges as it
        // answers, which is why the page is captured before the leg ran.
        let mut replay = Screen::from_page(&pass.entry_page).expect("a page-sized buffer");
        let fresh_contacts =
            replay.bomb_pass_contacts(pass.arrival.row, pass.arrival.col, &pass.arrival.sprite);
        let fresh = !fresh_contacts.is_empty();
        if !pass.arrival.arm {
            self.erases += 1;
            assert_eq!(
                pass.flag_at_exit, 0,
                "frame {frame} pass {index}: the erase pass armed $81, so $81 is not the \
                 draw pass's own answer and the reading point is wrong",
            );
            self.erases_over_lit_bytes += usize::from(fresh);
            return;
        }
        self.draws += 1;
        let moved = pass.arrival.page_digest != page_digest_of(head_page);
        self.draws_on_a_moved_page += usize::from(moved);
        self.draws_with_contact += usize::from(pass.flag_at_exit != 0);
        self.contacts_on_a_moved_page += usize::from(pass.flag_at_exit != 0 && moved);
        // The same question, asked of the page a once-per-frame caller would hold.
        let mut stale_screen = Screen::from_page(head_page).expect("a page-sized buffer");
        let stale_contacts = stale_screen.bomb_pass_contacts(
            pass.arrival.row,
            pass.arrival.col,
            &pass.arrival.sprite,
        );
        let stale = !stale_contacts.is_empty();
        let flipped = stale != (pass.flag_at_exit != 0);
        self.stale_flips += usize::from(flipped);
        if flipped {
            // Did the stale feed's light sit in the window this frame's erase pass
            // of the same record had just cleared? `$69F4` merges rows
            // `old_row..old_row+3` at columns `old_col`/`old_col+1`, and a contact's
            // `row_after` is one past the row it merged.
            let inside = stale_contacts.iter().any(|contact| {
                let Some(prior) = previous else {
                    return false;
                };
                !prior.arrival.arm
                    && (u16::from(prior.arrival.row) + 1..=u16::from(prior.arrival.row) + 4)
                        .contains(&u16::from(contact.row_after))
                    && contact.column.abs_diff(prior.arrival.col) <= 1
            });
            self.flips_inside_own_erase += usize::from(inside);
        }
        assert_eq!(
            fresh,
            pass.flag_at_exit != 0,
            "frame {frame} pass {index}: replaying the pass on the page the machine captured \
             at its entry did not reproduce $81={}, so the capture point is not the read point",
            pass.flag_at_exit
        );
    }

    fn assert_measured(&self) {
        assert_eq!(self.passes, PASSES, "merge passes");
        assert_eq!(self.draws, DRAWS, "armed draw passes");
        assert_eq!(self.erases, ERASES, "erase passes");
        assert_eq!(
            self.erases_over_lit_bytes, ERASES_OVER_LIT_BYTES,
            "erase passes that merged onto lit bytes"
        );
        assert_eq!(
            self.draws_on_a_moved_page, DRAWS_ON_A_MOVED_PAGE,
            "draw passes on a page that had moved since the frame boundary"
        );
        assert_eq!(
            self.draws_with_contact, DRAWS_WITH_CONTACT,
            "draw passes the machine left with $81 set"
        );
        assert_eq!(
            self.contacts_on_a_moved_page, CONTACTS_ON_A_MOVED_PAGE,
            "contacts the machine took on a page the frame boundary no longer agreed with"
        );
        assert_eq!(
            self.stale_flips, STALE_FLIPS,
            "answers a frame-boundary feed gets wrong"
        );
        assert_eq!(
            self.flips_inside_own_erase, FLIPS_INSIDE_OWN_ERASE,
            "of those flips, the ones inside the same frame's erase window"
        );
        assert!(
            self.stale_flips > 0,
            "the frame-boundary feed answered every pass the same way the machine did, so the \
             freshness being claimed here would be invisible in behaviour"
        );
        assert!(
            self.draws_on_a_moved_page > 0,
            "no draw pass ever read a page that had moved inside its own frame, so the \
             freshness claim would be vacuous here"
        );
        assert!(
            self.draws_with_contact > 0,
            "no draw pass ever contacted anything, so the answer being censused is all false"
        );
        assert_eq!(
            self.erases, self.erases_over_lit_bytes,
            "an erase pass is meant to find its own record lit; if that stopped being true the \
             erase-leg readings below mean nothing"
        );
    }
}

/// Ride seed 0's quiet game with the machine de-fused, censusing every merge pass.
///
/// Per pass this asserts three things and returns the census:
///
/// * the domain's own arrival carried the **same page digest** at the same point
///   of its own work (the freshness claim);
/// * the merge returned inside the bomb routine's body, so the stack-depth rule
///   read `$81` at the leg's own return;
/// * replaying the pass on the captured page reproduces the machine's `$81`
///   exactly, and an erase pass leaves `$81` clear.
fn ride() -> Freshness {
    let (mut m, mut game) = defused_pair(0);
    let mut census = Freshness::default();
    for frame in 0..=SEED_ZERO_END {
        // The frame-boundary page: what a caller that grabbed the screen once per
        // frame would be holding for every pass in the frame.
        let head_page = page_of(&m);
        game.clear_bomb_draw_log();
        game.tick(0, [false, false]);
        let mut passes = Vec::new();
        let pc = run_frame_measuring(&mut m, &mut passes);
        let log = game.bomb_draw_log();
        assert_eq!(
            log.arrivals().len(),
            passes.len(),
            "frame {frame}: the two sides disagreed about how many passes ran"
        );
        for (index, pass) in passes.iter().enumerate() {
            let logged = log.arrivals()[index];
            assert_eq!(
                logged.page_digest, pass.arrival.page_digest,
                "frame {frame} pass {index}: the page under the domain's pass was not the \
                 page under the machine's leg"
            );
            census.note(
                frame,
                index,
                pass,
                passes.get(index.saturating_sub(1)),
                &head_page,
            );
        }
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left the loop at {pc:#06x}");
            break;
        }
    }
    census
}

/// **The page the leg read is the page the domain handed its pass.**
#[test]
fn the_page_the_leg_read_is_the_page_the_domain_handed_it() {
    let census = ride();
    assert!(census.passes > 0, "the ride never reached the drawer");
    assert_eq!(
        census.digest_matches, census.passes,
        "some pass was recorded without comparing page digests"
    );
    assert_eq!(census.passes, PASSES, "merge passes");
}

/// **The freshness is load-bearing: the frame-boundary page answers differently.**
#[test]
fn a_frame_boundary_feed_would_answer_the_contact_question_wrong() {
    let census = ride();
    census.assert_measured();
}
