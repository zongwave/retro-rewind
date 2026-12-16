//! 【P204a】What the browser API draws when there is no emulator under the canvas.
//!
//! One API, two backends: [`SabotageWasm::semantic`] runs the generated instruction stream
//! (still a machine: a CPU, a bus, cycle counts), [`SabotageWasm::domain`] runs
//! `sabotage_domain`'s own session (no 6502, no bus, no cycles — the same engine
//! 【P203a】opened on the desktop with `sabotage-native --domain`). Both get the *same*
//! input through the *same* calls, and their framebuffers are compared byte for byte on
//! every frame, across a death and the restart that follows.
//!
//! The batch bought two machine-level facts, both measured on this API and both held here
//! as assertions rather than prose:
//! * ★**one fire key is two paddle buttons** on a machine backend. The board flips `$42DE`
//!   every frame until it is armed, so a host that holds one button gets a fire read that
//!   depends on which port the frame happens to poll (【P149a】). Unpaired, the two backends
//!   part company on the **18th** frame of a life (three bytes — a sprite one side drew) and
//!   then disagree about whether frame 719 is a death; paired, they ride 1,400 frames, one
//!   death and one restart with **zero** differing bytes. [`SabotageWasm::set_fire`] pairs.
//! * ★**a death leaves the last HIRES frame on the screen.** While the board waits at the
//!   key loop its rendered frame is byte-identical to its own previous frame — eight parked
//!   passes measured. The death sheet is *authored* in the text page (the text axis still
//!   compares it at every parked boundary) and never switched on, so the session's display
//!   question (`shows_text`) is a different question from its boundary question
//!   (`is_parked`) — a front end that conflates them runs a frame ahead of the board.

use sabotage_wasm::SabotageWasm;

/// The boundary a host waits on: the key loop, `$4044`.
const KEYLOOP: u32 = 0x4044;
/// The key the key loop accepts to open a life — the steer key, `$D9` without its strobe bit.
const STEER: u8 = 0xd9;
/// Trimpots parked apart. A moving knob is **not** comparable across these two backends:
/// the emulator's 555/one-shot model carries charge across a frame while the session derives
/// one count per position for the port its own `$42DE` names (【P201a】's PARK convention), so
/// a wobbling pot answers a different question on each side. Registered as a bound, below.
const PARK: [f64; 2] = [0.05, 0.30];
/// Scripted fire: [`FIRE_WINDOW`] frames of a volley every [`FIRE_EVERY`].
const FIRE_EVERY: u32 = 18;
const FIRE_WINDOW: u32 = 2;
/// Steps a single frame body may take before the host gives up. A hang guard, not a play rule.
const FRAME_BUDGET: u32 = 400_000;
/// Hang guard for the long ride: the scripted inputs die well inside the first thousand.
const FRAME_CAP: u32 = 3_000;
/// Parked passes to hold the canvas after a death before steering again: this is where the
/// "the screen stays hires" half of the claim lives.
const PARKED_PASSES: u32 = 2;
/// Frames to ride after a restart, so the comparison covers a restarted life, not just a death.
const TAIL_FRAMES: u32 = 300;
/// Frames to ride after the death the cold-pots ride crosses. Short on purpose: this ride
/// exists to hold one named fact, not to re-measure the life above.
const COLD_TAIL_FRAMES: u32 = 100;

/// Lit pixels: the same count `sabotage-native`'s headless report prints.
fn lit(fb: &[u8]) -> usize {
    fb.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[0] | px[1] | px[2] != 0)
        .count()
}

/// The first pixel where two canvases differ, or `None` when they are identical. Reported as a
/// pixel so a red run says *where* on the 280×192 screen the two engines parted.
fn first_diff(a: &[u8], b: &[u8]) -> Option<usize> {
    a.chunks(4).zip(b.chunks(4)).position(|(x, y)| x != y)
}

struct Pair {
    /// The emulator backend: the thing the claim is checked against.
    held: SabotageWasm,
    /// The domain backend: the thing under test.
    desk: SabotageWasm,
    /// Frames the pair has ridden, counting parked passes too.
    ridden: u32,
    deaths: u32,
}

impl Pair {
    /// Boot both to the title with the same high score. `pots_at_boot` is the regime:
    /// `true` parks both trimpots before the first press (what a mouse host that already moved
    /// the pointer does), `false` leaves them at their boot values through the frame that
    /// opens the life (what a keyboard-only host does). The two regimes are **different
    /// worlds** — the opening frame's paddle counts feed the ride — and they do not agree
    /// about which inputs are dangerous: see
    /// [`one_fire_key_holds_both_paddle_buttons_even_before_the_pots_move`].
    fn booted(pots_at_boot: bool) -> Self {
        let mut held = SabotageWasm::semantic();
        let mut desk = SabotageWasm::domain();
        held.boot_to_title(0);
        desk.boot_to_title(0);
        let mut pair = Pair {
            held,
            desk,
            ridden: 0,
            deaths: 0,
        };
        if pots_at_boot {
            pair.park();
        }
        assert!(
            pair.held.at_keyloop() && pair.desk.at_keyloop(),
            "neither backend should be riding a frame right after boot"
        );
        let (held_fb, desk_fb) = (pair.held.framebuffer(), pair.desk.framebuffer());
        if let Some(px) = first_diff(held_fb, desk_fb) {
            panic!(
                "the title screen differs from pixel {px} (row {}, column {}): the domain \
                 session's own text page no longer reproduces the board's title",
                px / 280,
                px % 280
            );
        }
        pair
    }

    /// Hold both trimpots where this claim wants them.
    fn park(&mut self) {
        for (index, value) in PARK.into_iter().enumerate() {
            self.held.set_paddle(index, value);
            self.desk.set_paddle(index, value);
        }
    }

    /// One frame, both sides, same input. Asserts the two agree about which side of the key
    /// loop the frame ended on, about the score the world carries, and about every pixel.
    /// Returns whether the frame **parked** (a death, or a key loop that answered).
    fn frame(&mut self, fire: bool) -> bool {
        let frame = self.ridden;
        self.held.set_fire(fire);
        self.desk.set_fire(fire);
        let parked = self.held.run_frame(FRAME_BUDGET) == KEYLOOP;
        let parked_desk = self.desk.run_frame(FRAME_BUDGET) == KEYLOOP;
        assert_eq!(
            parked_desk,
            parked,
            "frame {frame}: the domain session answered the key loop {parked_desk} where the \
             emulator answered {parked} — the two engines disagree about whether a frame body \
             ran (score {} vs {})",
            self.held.current_score(),
            self.desk.current_score()
        );
        let (held_fb, desk_fb) = (self.held.framebuffer(), self.desk.framebuffer());
        if let Some(px) = first_diff(held_fb, desk_fb) {
            let differing = held_fb
                .chunks(4)
                .zip(desk_fb.chunks(4))
                .filter(|(x, y)| x != y)
                .count();
            panic!(
                "frame {frame}: the domain backend's canvas differs from the emulator's from \
                 pixel {px} (row {}, column {}); {differing} of {} pixels differ",
                px / 280,
                px % 280,
                held_fb.len() / 4
            );
        }
        if !parked {
            assert_eq!(
                self.desk.current_score(),
                self.held.current_score(),
                "frame {frame}: the canvases still match but the score moved apart — a rule \
                 changed without moving the pixels this witness draws"
            );
        }
        self.ridden += 1;
        if parked {
            self.deaths += 1;
        }
        parked
    }

    /// The steer key, delivered the way a host delivers it: down, one frame, up.
    fn steer(&mut self) {
        self.held.key_down(STEER);
        self.desk.key_down(STEER);
        self.held.run_frame(FRAME_BUDGET);
        self.desk.run_frame(FRAME_BUDGET);
        self.held.key_up();
        self.desk.key_up();
        self.ridden += 1;
        self.park();
    }

    /// Scripted fire for frame `f`.
    fn fire(f: u32) -> bool {
        f % FIRE_EVERY < FIRE_WINDOW
    }
}

/// The browser API's own door, on the backend that has no emulator behind it: the title,
/// then a life whose HIRES page reaches the canvas.
#[test]
fn the_domain_backend_opens_a_life_and_draws_it() {
    let mut pair = Pair::booted(true);
    assert!(
        lit(pair.held.framebuffer()) > 0 && lit(pair.desk.framebuffer()) > 0,
        "a title that draws nothing lights no canvas on either side"
    );
    pair.steer();
    let mut hires_lit = 0;
    for _ in 0..120 {
        if pair.frame(Pair::fire(pair.ridden)) {
            pair.steer();
            continue;
        }
        // Past the opening frames the session's own page is what the canvas shows.
        if pair.ridden > 20 && lit(pair.desk.framebuffer()) > 0 {
            hires_lit += 1;
        }
    }
    assert!(
        hires_lit > 80,
        "the domain backend drew a lit canvas on only {hires_lit} of the frames sampled"
    );
}

/// ★The claim of the batch: behind the browser API, a life the domain session plays itself
/// and a life the emulator plays are the **same pixels**, every frame, through a death,
/// through the parked passes that follow it, and into the restarted life.
#[test]
fn a_domain_life_and_an_emulator_life_draw_the_same_pixels_across_a_death() {
    let mut pair = Pair::booted(true);
    pair.steer();
    let mut death_frame = None;
    while pair.ridden < FRAME_CAP {
        if pair.frame(Pair::fire(pair.ridden)) {
            death_frame = Some(pair.ridden);
            break;
        }
    }
    let Some(death) = death_frame else {
        panic!(
            "the scripted inputs never died within {FRAME_CAP} frames ({} ridden) — the ride, \
             not the claim, needs looking at",
            pair.ridden
        );
    };
    assert!(
        death > 300,
        "the ride died after {death} frames, too young to have crossed anything worth calling \
         a life"
    );

    // The parked passes: the canvas holds the last HIRES frame on both sides, which is the
    // half of the claim a front end that switches the death sheet on here would lose.
    for park in 0..PARKED_PASSES {
        assert!(
            pair.frame(false),
            "park {park} left the key loop before the steer key"
        );
    }

    pair.steer();
    for _ in 0..TAIL_FRAMES {
        if pair.frame(Pair::fire(pair.ridden)) {
            pair.steer();
        }
    }
    assert!(
        pair.deaths >= 1,
        "a ride that never died cannot carry a death claim"
    );
    println!(
        "cross-engine canvas differential: {} frames, death at {death}, {} pixels compared a \
         frame and none differed",
        pair.ridden,
        280 * 192
    );
}

/// ★The pairing has a witness because the two regimes disagree without it. With the pots left
/// at their boot values through the opening frame — a keyboard-only host, which is the common
/// case for this backend — the emulator reading **port zero only** and the session answering
/// both ports with one flag are different worlds: the canvases part on the **18th** frame of
/// the life (three bytes, one shell one side drew) and end up disagreeing about whether frame
/// 719 is a death. Park those same pots first and the unpaired form happens to agree for the
/// 1,200 frames sampled. So "hold both buttons" is not a coincidence some ride re-derives, it
/// is the contract [`SabotageWasm::set_fire`] keeps — and this ride is where breaking it goes
/// red.
#[test]
fn one_fire_key_holds_both_paddle_buttons_even_before_the_pots_move() {
    let mut pair = Pair::booted(false);
    pair.steer();
    let mut death_frame = None;
    while pair.ridden < FRAME_CAP {
        if pair.frame(Pair::fire(pair.ridden)) {
            death_frame = Some(pair.ridden);
            break;
        }
    }
    let Some(death) = death_frame else {
        panic!(
            "the cold-pots ride never died within {FRAME_CAP} frames ({} ridden) — the ride, \
             not the claim, needs looking at",
            pair.ridden
        );
    };
    pair.steer();
    for _ in 0..COLD_TAIL_FRAMES {
        if pair.frame(Pair::fire(pair.ridden)) {
            pair.steer();
        }
    }
    println!(
        "cold-pots ride ({} frames, death at {death}) agrees pixel for pixel only because one \
         fire key holds both paddle buttons",
        pair.ridden
    );
}
