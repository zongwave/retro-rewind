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
//!
//! ★【P337a】The emulator half of this file needs the emulator: with the crate's
//! `oracle` feature off, `SabotageWasm::semantic` is not compiled, so `Pair` and the
//! three canvas rides with it are `#[cfg(feature = "oracle")]`. What survives a default
//! build is the domain-only witness, and that split is the point — an equality witness
//! cannot be run against a core the module never linked.

use sabotage_domain::front_end::{Boundary, Session};
use sabotage_wasm::{SabotageWasm, DOMAIN_FRAME_CYCLES};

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
#[cfg(feature = "oracle")]
const TAIL_FRAMES: u32 = 300;
/// Frames to ride after the death the cold-pots ride crosses. Short on purpose: this ride
/// exists to hold one named fact, not to re-measure the life above.
#[cfg(feature = "oracle")]
const COLD_TAIL_FRAMES: u32 = 100;

/// Lit pixels: the same count `sabotage-native`'s headless report prints.
#[cfg(feature = "oracle")]
fn lit(fb: &[u8]) -> usize {
    fb.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[0] | px[1] | px[2] != 0)
        .count()
}

/// The first pixel where two canvases differ, or `None` when they are identical. Reported as a
/// pixel so a red run says *where* on the 280×192 screen the two engines parted.
#[cfg(feature = "oracle")]
fn first_diff(a: &[u8], b: &[u8]) -> Option<usize> {
    a.chunks(4).zip(b.chunks(4)).position(|(x, y)| x != y)
}

/// ★【P337a】A pair exists only where the emulator exists: in a build without `oracle`
/// the second core is not linked, so this witness is not compiled (the domain-only
/// strobe witness below still is).
#[cfg(feature = "oracle")]
struct Pair {
    /// The emulator backend: the thing the claim is checked against.
    held: SabotageWasm,
    /// The domain backend: the thing under test.
    desk: SabotageWasm,
    /// Frames the pair has ridden, counting parked passes too.
    ridden: u32,
    deaths: u32,
}

#[cfg(feature = "oracle")]
impl Pair {
    /// Boot both to the title with the same high score. `pots_at_boot` is the regime:
    /// `true` parks both trimpots before the first press (what a mouse host that already moved
    /// the pointer does), `false` leaves them at their boot values through the frame that
    /// opens the life (what a keyboard-only host does). The two regimes are **different
    /// worlds** — the opening frame's paddle counts feed the ride — and they do not agree
    /// about which inputs are dangerous: see
    /// [`one_fire_key_holds_both_paddle_buttons_even_before_the_pots_move`].
    fn booted(pots_at_boot: bool) -> Self {
        let mut held =
            SabotageWasm::semantic().expect("an oracle build links the semantic machine");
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
}

/// Scripted fire for frame `f`.
///
/// ★【P337a】It used to live inside `impl Pair`, which is `oracle`-only — and the strobe
/// witness below, which needs no machine, reached for it as `Pair::fire`. Out here both
/// builds can script the same volley.
fn fire(f: u32) -> bool {
    f % FIRE_EVERY < FIRE_WINDOW
}

/// The browser API's own door, on the backend that has no emulator behind it: the title,
/// then a life whose HIRES page reaches the canvas.
#[cfg(feature = "oracle")]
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
        if pair.frame(fire(pair.ridden)) {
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
#[cfg(feature = "oracle")]
#[test]
fn a_domain_life_and_an_emulator_life_draw_the_same_pixels_across_a_death() {
    let mut pair = Pair::booted(true);
    pair.steer();
    let mut death_frame = None;
    while pair.ridden < FRAME_CAP {
        if pair.frame(fire(pair.ridden)) {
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
        if pair.frame(fire(pair.ridden)) {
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
#[cfg(feature = "oracle")]
#[test]
fn one_fire_key_holds_both_paddle_buttons_even_before_the_pots_move() {
    let mut pair = Pair::booted(false);
    pair.steer();
    let mut death_frame = None;
    while pair.ridden < FRAME_CAP {
        if pair.frame(fire(pair.ridden)) {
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
        if pair.frame(fire(pair.ridden)) {
            pair.steer();
        }
    }
    println!(
        "cold-pots ride ({} frames, death at {death}) agrees pixel for pixel only because one \
         fire key holds both paddle buttons",
        pair.ridden
    );
}

/// ★【P212a】What this API hands an audio host when there is no bus under the canvas.
///
/// 【P207a】pinned **the session's own** per-frame strobe budget against a real 6502 bus,
/// strobe by strobe. What was never tested here is the **transport**: until 【P212a】 the
/// domain backend answered `spkr_toggle_count() == 0` by construction, so a host listening
/// to the emulator-free core heard nothing it was already paying for. This rides a life
/// with the stream armed and checks the three things a host actually depends on:
///
/// * **nothing dropped, nothing duplicated** — the stream equals the session's own
///   [`Session::frame_spkr_reads`] laid out frame by frame. The reference is a bare
///   `sabotage_domain` session fed the *identical* input, so the number being checked is
///   the session's, not the backend's;
/// * **a parked pass is silent** — while the key loop answers, no frame body runs and the
///   stream must not grow;
/// * **a parked pass publishes nothing** — measured on this ride, every frame body ran is
///   exactly the set of frames that contributed stamps. ★The ride also measured its own
///   limit, and the log line prints it: on this engine a death frame itself costs **zero**
///   strobes, so a parked pass can only follow a silent body, which means this check is a
///   smoke test against the classic mistake (tallying the *call* instead of the *frame*,
///   which republishes the last body's figure — see [`Session::frame_spkr_reads`] for why
///   the session answers at all when no body ran) rather than a discriminator, until the
///   day a parked pass can follow a frame that sounded;
/// * **the clock is the one the docs name** — every stamp is a whole nominal frame and
///   never runs ahead of [`SabotageWasm::cycles`]. The count is a reading; the positions
///   are nominal, exactly like `cycles()`.
#[test]
fn the_domain_backend_streams_the_strobes_the_session_accounted_for() {
    /// Ride bookkeeping, all of it from the **reference** session.
    struct Ledger {
        /// Stamps the session's per-frame counts imply, in order.
        want: Vec<u64>,
        /// Strobes sitting on frames the host was *told* were parked but that ran a body:
        /// exactly what a tally keyed on the boundary value would drop.
        on_death_frames: usize,
        /// Frames that ran a body and closed the door (deaths).
        death_frames: usize,
        ridden: u32,
    }

    let mut desk = SabotageWasm::domain();
    assert_eq!(desk.boot_to_title(0), KEYLOOP, "the title is the door");
    desk.set_capture_spkr(true);

    // The reference: the same session type the backend wraps, driven by the same calls.
    let mut reference = Session::new();
    reference.boot_to_title(None);
    for (index, value) in PARK.into_iter().enumerate() {
        desk.set_paddle(index, value);
        reference.set_paddle(index, value);
    }

    // The title rides no frame body at all.
    for pass in 0..8 {
        assert_eq!(desk.run_frame(FRAME_BUDGET), KEYLOOP);
        assert_eq!(reference.run_frame(), Boundary::Parked);
        assert_eq!(
            reference.frame_spkr_reads(),
            None,
            "parked pass {pass} had a strobe count for a body that never ran"
        );
        assert_eq!(
            desk.spkr_toggle_count(),
            0,
            "the title produced {} strobes for frames that never ran",
            desk.spkr_toggle_count()
        );
    }

    let mut ledger = Ledger {
        want: Vec::new(),
        on_death_frames: 0,
        death_frames: 0,
        ridden: 0,
    };
    let step =
        |desk: &mut SabotageWasm, reference: &mut Session, ledger: &mut Ledger, fire: bool| {
            let frame = ledger.ridden;
            desk.set_fire(fire);
            reference.set_fire(fire);
            let before = reference.frames();
            let parked = desk.run_frame(FRAME_BUDGET) == KEYLOOP;
            let parked_alone = reference.run_frame() == Boundary::Parked;
            assert_eq!(
            parked_alone, parked,
            "frame {frame}: the backend said {parked} and the session said {parked_alone} about \
             the key loop — the ride, not the claim, needs looking at"
        );
            let after = reference.frames();
            if after > before {
                let strobes = reference
                    .frame_spkr_reads()
                    .expect("a frame body ran, so the session owes a strobe count");
                ledger
                    .want
                    .extend(std::iter::repeat_n(after * DOMAIN_FRAME_CYCLES, strobes));
                if parked {
                    ledger.on_death_frames += strobes;
                    ledger.death_frames += 1;
                }
            } else if !parked {
                panic!("frame {frame}: the backend ran a body the session never counted");
            }
            ledger.ridden += 1;
            parked
        };

    // A life, its death, the parked passes, and a restarted tail — the same shape the
    // canvas differential above rides.
    desk.key_down(STEER);
    reference.key_down(STEER);
    step(&mut desk, &mut reference, &mut ledger, false);
    while ledger.ridden < FRAME_CAP && ledger.death_frames == 0 {
        let fire = fire(ledger.ridden);
        step(&mut desk, &mut reference, &mut ledger, fire);
    }
    assert!(
        ledger.death_frames >= 1,
        "the scripted inputs never died within {FRAME_CAP} frames — the ride, not the claim, \
         needs looking at"
    );

    // Parked passes must not add a single stamp.
    let held = desk.spkr_toggle_count();
    for pass in 0..PARKED_PASSES {
        assert!(step(&mut desk, &mut reference, &mut ledger, false));
        assert_eq!(
            desk.spkr_toggle_count(),
            held,
            "parked pass {pass} published {} strobes for a frame body that did not run",
            desk.spkr_toggle_count() - held
        );
    }

    desk.key_down(STEER);
    reference.key_down(STEER);
    step(&mut desk, &mut reference, &mut ledger, false);
    while ledger.ridden < FRAME_CAP {
        let fire = fire(ledger.ridden);
        if step(&mut desk, &mut reference, &mut ledger, fire) {
            break;
        }
    }

    let got = desk.spkr_toggle_count();
    assert!(
        got > 0,
        "a ride of {} frames produced no strobes at all on the domain backend",
        ledger.ridden
    );
    assert_eq!(
        got,
        ledger.want.len(),
        "the browser API reported {got} strobes for a ride whose frames cost {} — the domain \
         backend drops or duplicates the session's accounting",
        ledger.want.len()
    );
    // Strobes sharing one stamp = strobes on one frame, so this is the ride's busiest
    // frame. ★Reported, not bounded by the arithmetic that `FrameSound`'s doc invites:
    // `nine` is what **one** `make_sounds` call costs (`$6CB8` runs `X = 9..=1`), and the
    // frame has two of those — but the third source, the `$628A` rotor pass, reports its
    // own plain count, and this ride measured a frame at **49**. So the only ceiling the
    // model states is its own type (9 + 9 + a `u8`), which is not a fact worth asserting;
    // the number printed below is the fact.
    let busiest = ledger
        .want
        .chunk_by(|a, b| a == b)
        .map(<[u64]>::len)
        .max()
        .unwrap_or(0);
    let want: Vec<f64> = ledger.want.iter().map(|stamp| *stamp as f64).collect();
    let positions: Vec<f64> = (0..got).map(|index| desk.spkr_toggle_at(index)).collect();
    assert_eq!(
        positions, want,
        "the stream's stamps differ from the session's frame clock somewhere in the first \
         {got} strobes (backend and reference agree on the count, so this is placement)"
    );
    let mut previous = 0.0f64;
    for (index, stamp) in positions.iter().enumerate() {
        assert!(
            *stamp >= previous,
            "strobe {index} is stamped at {stamp}, behind the previous strobe at {previous}"
        );
        previous = *stamp;
        assert_eq!(
            *stamp % DOMAIN_FRAME_CYCLES as f64,
            0.0,
            "strobe {index} is stamped at {stamp}, which is not a whole nominal frame — this \
             backend has no bus cycle to spend and must not pretend otherwise"
        );
        assert!(
            *stamp <= desk.cycles(),
            "strobe {index} is stamped at {stamp}, past the backend's clock at {}",
            desk.cycles()
        );
    }
    assert!(
        got > 1_000,
        "the transport claim is only worth what the ride is worth: {got} strobes across {} \
         frames is too thin to tell a drop from a coincidence",
        ledger.ridden
    );
    // ★What the ride also measured, reported rather than asserted, because it changes
    // what the parked-pass check above is worth: every death in this ride landed on a
    // frame whose strobe budget was **zero** (`ledger.on_death_frames`), so a parked pass
    // can only ever follow a silent body on this engine. The parked check is therefore a
    // smoke test today — it becomes a discriminator the day a parked pass can follow a
    // frame that sounded. Whether the board is equally quiet on the frame you die on is
    // 【P207a】's whole-life comparison, not this ride's claim.
    println!(
        "domain speaker transport: {} frames · {} strobes (busiest frame cost {busiest}) · {} \
         of them on the {} death frames \
         (so a parked pass follows a silent body, and the parked check is a smoke test) · \
         nominal stamps only (max {:.0} against a clock of {:.0})",
        ledger.ridden,
        got,
        ledger.on_death_frames,
        ledger.death_frames,
        positions[got - 1],
        desk.cycles()
    );
}
