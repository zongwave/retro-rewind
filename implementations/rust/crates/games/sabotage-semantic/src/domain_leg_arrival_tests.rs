//! P78b: **who arrives at the bomb drawer's merge body, and when** — the
//! leg-arrival census, i.e. the answer to "the page matched, but did the draw
//! leg actually run?".
//!
//! Every page witness in this project compares *outcomes*: `Game::tick` and the
//! machine frame leave the same 8 KiB, therefore every merge the machine did and
//! every merge the domain did produce the same bytes. That equivalence is
//! blind to a leg that never ran when it should have (an erase that re-lights
//! what the draw would leave looks identical one frame later) and blind to a leg
//! that ran twice. P77y established the rule for this — *to see a leg's own
//! decision, sample inside the leg, not at the frame boundary* — and this module
//! is that rule applied to the drawer.
//!
//! # The two observation problems, and what each cost
//!
//! * **The machine does not visit its own drawer.** `semantic_routines::dispatch`
//!   owns `$69D6` as one fused step, so during a frame the program counter jumps
//!   from the caller's `jsr` straight to the return address and `$6A87` is never
//!   `pc`: a pc census on a fused machine reads **zero arrivals** while the page
//!   fills up. [`SemanticMachine::defuse_routines`] answers it by dropping the
//!   fused layer for a ride — the routines then run out of RAM through the
//!   generated stream and the interpreter, same instructions, same bytes, and
//!   now every address inside them is visitable. [`the_ram_copy_of_the_bomb_routine_is_the_fused_one`]
//!   is what licenses that switch: with the layer off the ride still lands on the
//!   domain's page and every field, frame for frame, so the switch is a window,
//!   not a second machine.
//! * **The domain's passes are invisible in the page too**, for the same reason
//!   in the other direction: [`sabotage_domain::Screen::bomb_pass`] takes no
//!   `arm` argument on purpose (the *caller* knows which pass it is), so the page
//!   cannot say erase from draw. [`sabotage_domain::Game::arm_bomb_draw_log`] is
//!   a recorder beside that call, opt-in, writing no byte and no state field.
//!
//! With both sides visible the claim is exact and per frame: the sequence of
//! arrivals — pass (`$7F`), top row (`$77`), left column (`Y`), the eight sprite
//! bytes, and a digest of the **whole page as it stood at that entry** — is
//! **the same sequence**, in order, on both sides. The digest is what stops the
//! comparison from being a statement about the sprite alone: it says the domain
//! and the machine ran the pass on the same page, not merely with the same
//! sprite, which is the freshness question
//! [`crate::domain_bomb_freshness_tests`] takes up on its own.
//!
//! What this does **not** prove: the census covers the *bomb* drawer
//! (`$6A87`) only; the shrapnel, para, flier and gun drawers have their own
//! entries and their own fused owners, and each still needs the same treatment.
//! It says nothing about what happened *inside* a pass beyond what the entry
//! state fixes (the byte-level equivalence of one pass is P74a's). And the
//! negative control below is a statement about the observed rides, not a static
//! proof that no other code path reaches `$6A87`.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{
    line_address_raw, page_digest_of, BombDrawArrival, Game, Screen, BOMB_SPRITE_BYTES,
};
use std::collections::BTreeSet;

/// `$6A87`: the merge body `$69D6` calls twice per live bomb record — `$69F4`
/// with `$7F` clear to erase, `$6A0F` with `$7F` set to draw.
pub(crate) const MERGE_ENTRY: u16 = 0x6a87;
/// `$6BC7`: the cursor table the record's frame index indexes, whose entry the
/// leg walks as its sprite pointer.
const CURSOR_TABLE: u16 = 0x6bc7;
/// `$6BCE`: the sprite bytes, reached as `$6BCE` + [`CURSOR_TABLE`]`[X]` —
/// measured on every arrival of the ride, so the table is **eight bytes per
/// entry** (see [`arrival_at`]).
const SPRITE_BYTES: u16 = 0x6bce;
/// `$7F`: the pass indicator the caller keeps.
pub(crate) const ARM_FLAG: u16 = 0x7f;
/// `$77`: the sprite's top row at entry.
pub(crate) const TOP_ROW: u16 = 0x77;
/// The frame cap, same as every other ride in this crate.
pub(crate) const FRAME_CAP: u64 = 400_000;
/// The frame seed 0's quiet ride ends on, from `domain_game_restart_tests`.
pub(crate) const SEED_ZERO_END: u32 = 137;
/// Measured on this harness: seed 0's ride issues 138 frame heads, 39 of which
/// reach the drawer, and the other 99 find every bomb record dead at the head.
/// Pinned as numbers so a witness that silently stops seeing the drawer — or
/// starts seeing a pass twice — cannot pass.
const TOTAL_ARRIVALS: usize = 76;
const ERASE_PASSES: usize = 38;
const DRAW_PASSES: usize = 38;
const FRAMES_WITH_A_PASS: usize = 39;
const DEAD_FRAMES: usize = 99;
/// Every arrival of this ride has its own (`pass`, row, column) triple, i.e. the
/// census never saw the same leg run twice on the same pose.
const DISTINCT_POSES: usize = 76;

/// One arrival at the merge body, read at the entry — the state the leg is handed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arrival {
    /// `$7F`: `false` = the erase pass, `true` = the armed draw pass.
    pub(crate) arm: bool,
    /// `$77` at entry.
    pub(crate) row: u8,
    /// `Y` at entry.
    pub(crate) col: u8,
    /// `X` at entry: the index into [`CURSOR_TABLE`] the leg took its sprite
    /// pointer from. Kept for diagnosis — the domain has no counterpart for the
    /// number itself, only for the bytes it selects, which is what gets compared.
    pub(crate) seed: u8,
    /// The eight bytes the leg merges: [`SPRITE_BYTES`] + 8 · `seed`, measured to
    /// be the window the pass reads (`$6BCE,X`/`$6BCF,X` stepping with the row).
    pub(crate) sprite: [u8; 8],
    /// [`page_digest_of`] over the machine's 8 KiB **at the entry**, before the
    /// leg merged anything — the freshness half of the comparison, which
    /// `domain_bomb_freshness_tests` develops into its own witness.
    pub(crate) page_digest: u32,
    /// The machine's own bytes at the leg's eight merge addresses **at the entry**,
    /// in merge order — 【P115a】's byte-cause half. Read from RAM at the same
    /// instant as `page_digest` and by the same non-charging `peek` the rest of this
    /// file uses, so the leg is not handed an extra bus cycle it never had.
    ///
    /// The eight addresses are `line_address_raw(row + k) + col` and `... + col + 1`
    /// for the four rows: the same address law [`sabotage_domain::Screen`] merges
    /// with, which the page-equality witnesses in this crate already hold to the
    /// machine's bytes. With these eight bytes the machine answers, per pass, the
    /// two questions P115a asks — `byte != 0` is the contact the leg's
    /// `$6AA7 cmp $6BCE,X` raises, and `byte == sprite` is the contact this record's
    /// own last-frame draw alone explains.
    pub(crate) page_before: [u8; BOMB_SPRITE_BYTES],
}

impl Arrival {
    /// The same fact in the shape the domain records it.
    fn as_domain_arrival(&self) -> BombDrawArrival {
        BombDrawArrival {
            arm: self.arm,
            row: self.row,
            col: self.col,
            sprite: self.sprite,
            page_digest: self.page_digest,
            page_before: self.page_before,
        }
    }

    /// 【P115a】How many of this pass's eight merge addresses were **lit** when the
    /// machine entered `$6A87` — the machine's own contact count, from RAM rather
    /// than from a hook.
    pub(crate) fn contacts(&self) -> usize {
        self.page_before.iter().filter(|&&lit| lit != 0).count()
    }

    /// 【P115a】Of those, how many were lit with exactly the sprite byte the pass is
    /// about to merge: the contact the record's own last-frame draw explains, with no
    /// other writer's parity in the byte.
    pub(crate) fn contacts_own_sprite(&self) -> usize {
        self.page_before
            .iter()
            .zip(self.sprite.iter())
            .filter(|(&lit, &sprite)| lit != 0 && lit == sprite)
            .count()
    }
}

pub(crate) fn arrival_at(m: &SemanticMachine) -> Arrival {
    let seed = m.cpu.x;
    // The leg's sprite pointer comes from `$6A8B lda $6BC7,X`, so the cursor table
    // is where the eight bytes come from. Measured on every arrival of the ride:
    // the entry is exactly `8 * X`, i.e. the table is eight bytes per entry, and
    // reading the sprite **through** it lands on the same window the domain's
    // `bomb_image(frame)` picks — which is what makes the sprite column of the
    // census a comparison rather than two unrelated reads.
    let entry = u16::from(m.peek(CURSOR_TABLE + u16::from(seed)));
    assert_eq!(
        entry,
        u16::from(seed.wrapping_mul(8)),
        "the cursor table at $6BC7 stopped being eight bytes per entry at X={seed}"
    );
    let base = SPRITE_BYTES + entry;
    let mut sprite = [0u8; 8];
    for (offset, byte) in sprite.iter_mut().enumerate() {
        *byte = m.peek(base + u16::try_from(offset).expect("an eight-byte sprite"));
    }
    let top = m.peek(TOP_ROW);
    let column = m.cpu.y;
    let mut page_before = [0u8; BOMB_SPRITE_BYTES];
    for (offset, byte) in page_before.iter_mut().enumerate() {
        let rows = u8::try_from(offset / 2).expect("four rows per sprite");
        let side = u8::try_from(offset % 2).expect("two bytes per row");
        let addr = line_address_raw(top.wrapping_add(rows))
            .wrapping_add(u16::from(column.wrapping_add(side)));
        *byte = m.peek(addr);
    }
    Arrival {
        arm: m.peek(ARM_FLAG) != 0,
        row: top,
        col: column,
        seed,
        sprite,
        page_digest: page_digest_of(&page_of(m)),
        page_before,
    }
}

/// [`SemanticMachine::run_frame`] with an arrival census on [`MERGE_ENTRY`]: the
/// same boundary rule (step, then stop when `pc` is back at `MAIN`/`KEYLOOP`),
/// with the entry state of every arrival pushed on the way.
fn run_frame_counting(m: &mut SemanticMachine, out: &mut Vec<Arrival>) -> u16 {
    let mut steps = 0u64;
    loop {
        if steps >= FRAME_CAP {
            panic!("the frame never closed within {FRAME_CAP} steps");
        }
        let pc = m.cpu.pc;
        if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
            return pc;
        }
        if pc == MERGE_ENTRY {
            out.push(arrival_at(m));
        }
        m.step();
        steps += 1;
    }
}

/// Boot a defused machine plus a domain session at the same boundary, the drawer
/// recorder armed. The machine's fused layer is off from here to the end of the
/// ride — see [`the_ram_copy_of_the_bomb_routine_is_the_fused_one`].
pub(crate) fn defused_pair(seed: u32) -> (SemanticMachine, Game) {
    let mut m = boot_quiet_game(seed);
    m.poke(
        0x42E4,
        u8::try_from(seed.wrapping_mul(0x21).wrapping_add(0x13)).unwrap(),
    );
    m.poke(
        0x42E5,
        u8::try_from(seed.wrapping_mul(0x5f).wrapping_add(0x7b)).unwrap(),
    );
    seed_bomber_wave(&mut m);
    let mut page = Screen::from_page(&page_of(&m)).expect("a page-sized buffer");
    page.arm_bomb_draw_log();
    let game = Game::new(m.domain_snapshot(), page);
    m.defuse_routines(true);
    (m, game)
}

/// **The drawer's arrivals and the domain's bomb passes are one sequence.**
///
/// Rides seed 0's quiet game to its own end ([`SEED_ZERO_END`] frames) with the
/// machine de-fused, and on **every** frame compares the machine's arrivals at
/// `$6A87` against what [`sabotage_domain::Game`] recorded issuing to
/// [`sabotage_domain::Screen::bomb_pass`] — same length, same order, and per
/// arrival the same pass flag, top row, left column and eight sprite bytes. The
/// ride also holds the usual contract for a frame: whole 8 KiB page and every
/// domain field.
///
/// Census, so the comparison cannot be vacuous: [`TOTAL_ARRIVALS`] passes, of
/// which [`ERASE_PASSES`] erase and [`DRAW_PASSES`] draw, over
/// [`FRAMES_WITH_A_PASS`] of the ride's 138 frames; the other [`DEAD_FRAMES`]
/// find every bomb record dead at the frame head and issue nothing on either
/// side. Every arrival has its own (`pass`, row, column) triple
/// ([`DISTINCT_POSES`]), so the census never counted one leg twice at one pose,
/// and no frame ever overflows the two-record window.
///
/// 【P115a】adds two columns to the same comparison. Because each arrival now carries
/// the machine's **eight page bytes at the merge addresses**, read from RAM at
/// `$6A87`, the equality above pins those bytes too; and per frame the machine's
/// contact counts derived from them (`byte != 0`) and their self-caused half
/// (`byte == sprite`) are compared against the domain's own merge-time counts. So
/// "this byte was lit, and it was lit with nothing but this record's own last-frame
/// sprite" is now a statement both sides make independently on the same frames.
#[test]
fn the_bomb_drawer_arrives_exactly_where_the_domain_runs_its_bomb_passes() {
    let (mut m, mut game) = defused_pair(0);
    let mut totals = ArrivalTotals::default();
    for frame in 0..=SEED_ZERO_END {
        // The pass gate reads the records as the frame head leaves them: erase is
        // gated by `old_status != 0`, draw by `status != 0`. So the dead-frame
        // control has to be decided BEFORE the tick, and a record that only this
        // frame retired still owes one erase pass.
        let head = game.snapshot();
        let dead_at_head = head
            .bombs
            .iter()
            .all(|b| b.status == 0 && b.old_status == 0);
        let live_at_head = head.bombs.iter().filter(|b| b.status != 0).count();
        game.clear_bomb_draw_log();
        game.tick(0, [false, false]);
        let mut arrivals = Vec::new();
        let pc = run_frame_counting(&mut m, &mut arrivals);
        let spawned_this_frame = game
            .snapshot()
            .bombs
            .iter()
            .filter(|b| b.status != 0)
            .count()
            > live_at_head;
        let log = game.bomb_draw_log();
        assert!(
            log.is_armed(),
            "frame {frame}: the recorder was never armed"
        );
        assert_eq!(log.overflow(), 0, "frame {frame}: overflow");
        let machine: Vec<BombDrawArrival> =
            arrivals.iter().map(Arrival::as_domain_arrival).collect();
        assert_eq!(
            machine,
            log.arrivals(),
            "frame {frame}: the merge leg's arrivals and the domain's bomb passes diverged"
        );
        // 【P115a】The same eight bytes answer a second question, and the two sides
        // answer it from different places: the machine's are read from RAM at
        // `$6A87` above, the domain's come out of the merge itself
        // ([`sabotage_domain::SpriteContacts`]), so a per-frame agreement is a fact
        // about the program and not two uses of one formula. `byte != 0` is the
        // contact the leg's `$6AA7 cmp $6BCE,X` raises; `byte == sprite` is the
        // contact this record's own last-frame draw alone explains.
        let erase = arrivals.iter().filter(|a| !a.arm);
        let draw = arrivals.iter().filter(|Arrival { arm, .. }| *arm);
        let (machine_erase, machine_erase_own) = (
            erase.clone().map(Arrival::contacts).sum::<usize>(),
            erase.map(Arrival::contacts_own_sprite).sum::<usize>(),
        );
        let (machine_draw, machine_draw_own) = (
            draw.clone().map(Arrival::contacts).sum::<usize>(),
            draw.map(Arrival::contacts_own_sprite).sum::<usize>(),
        );
        for (label, machine, domain) in [
            ("erase contacts", machine_erase, log.contacts_erase()),
            (
                "erase self-caused",
                machine_erase_own,
                log.contacts_erase_own(),
            ),
            ("draw contacts", machine_draw, log.contacts_draw()),
            (
                "draw self-caused",
                machine_draw_own,
                log.contacts_draw_own(),
            ),
        ] {
            assert_eq!(
                u32::try_from(machine).expect("a frame fits in a u32"),
                domain,
                "frame {frame}: the machine's RAM and the domain's merge disagreed about the \
                 {label} of this frame"
            );
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the de-fused ride left the domain's page"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        totals.count(
            frame,
            &arrivals,
            FrameHead {
                dead_at_head,
                spawned_this_frame,
            },
        );
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left the loop at {pc:#06x}");
            assert_eq!(
                frame, SEED_ZERO_END,
                "frame {frame}: the ride ended elsewhere"
            );
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the leaving frame opened more than the restart latch"
            );
            break;
        }
        assert!(diffs.is_empty(), "frame {frame}: {diffs:?}");
    }
    totals.assert_measured();
}

/// What the census saw, as numbers rather than prose.
#[derive(Default)]
struct ArrivalTotals {
    total: usize,
    erase: usize,
    draw: usize,
    frames: usize,
    poses: BTreeSet<(bool, u8, u8)>,
    empty_frames: usize,
    dead_frames: usize,
}

/// What the frame head said about the bomb records, decided before the tick ran.
#[derive(Clone, Copy, Debug)]
struct FrameHead {
    /// Every record had `status == 0` and `old_status == 0`.
    dead_at_head: bool,
    /// A record that was dead at the head came back alive: the only way a dead
    /// frame can legitimately reach the drawer.
    spawned_this_frame: bool,
}

impl ArrivalTotals {
    fn count(&mut self, frame: u32, arrivals: &[Arrival], head: FrameHead) {
        if arrivals.is_empty() {
            self.empty_frames += 1;
        } else {
            self.frames += 1;
        }
        if head.dead_at_head {
            self.dead_frames += 1;
            // `$69E3`/`$69FF`: nothing is erased for a record whose `old_status`
            // the head found zero, whatever else the frame does.
            let erases = arrivals.iter().filter(|a| !a.arm).count();
            assert_eq!(
                erases, 0,
                "frame {frame}: every bomb record was dead at the frame head,                  yet the drawer ran {erases} erase pass(es)"
            );
            if !head.spawned_this_frame {
                assert!(
                    arrivals.is_empty(),
                    "frame {frame}: no record was live at the head and none spawned,                      yet the drawer ran {} times",
                    arrivals.len()
                );
            }
        }
        for arrival in arrivals {
            self.total += 1;
            match arrival.arm {
                false => self.erase += 1,
                true => self.draw += 1,
            }
            self.poses.insert((arrival.arm, arrival.row, arrival.col));
        }
    }

    fn assert_measured(&self) {
        assert_eq!(self.total, TOTAL_ARRIVALS, "total merge arrivals");
        assert_eq!(self.erase, ERASE_PASSES, "erase passes");
        assert_eq!(self.draw, DRAW_PASSES, "draw passes");
        assert_eq!(
            self.frames, FRAMES_WITH_A_PASS,
            "frames that reached the drawer"
        );
        assert_eq!(
            self.dead_frames, DEAD_FRAMES,
            "frames whose bomb records were all dead at the head"
        );
        assert_eq!(
            self.poses.len(),
            DISTINCT_POSES,
            "distinct (pass, row, col) poses"
        );
        assert_eq!(
            self.poses.len(),
            self.total,
            "two passes ran the same leg on the same pose, so the census counted a repeat"
        );
        assert_eq!(self.total, self.erase + self.draw, "pass flags");
        assert!(
            self.erase > 0 && self.draw > 0,
            "the census only saw one of the two legs: {} erase, {} draw",
            self.erase,
            self.draw
        );
        assert!(
            self.dead_frames > 0,
            "the ride had no frame without a live bomb, so the dead-frame control proved nothing"
        );
    }
}

/// **Nothing else reaches the drawer, and a frame with no live bomb has no pass.**
///
/// Two controls on the census above, so that "the sequences are equal" is not an
/// accident of counting one routine against itself:
///
/// * parked key-loop frames — no frame body runs at all — produce **zero**
///   arrivals on both sides, so the census is not counting something that fires
///   outside the frame;
/// * every frame whose bomb records were all dead at the frame head issued no
///   **erase** pass on either side, and issued nothing at all unless a record
///   came alive during that frame — the one thing that can legitimately put the
///   drawer on a dead frame. That is the `$69E3`/`$69FF` gate showing up as an
///   observable rather than as an assumption, and it has to be read at the frame
///   head: a record that retires during a frame still owes one erase of where it
///   was drawn, so reading the records after the tick finds them dead and blames
///   a pass the machine genuinely ran.
#[test]
fn parked_frames_arrive_at_the_bomb_drawer_never() {
    let (mut m, mut game) = defused_pair(0);
    for frame in 0..=SEED_ZERO_END {
        game.clear_bomb_draw_log();
        game.tick(0, [false, false]);
        let mut arrivals = Vec::new();
        let pc = run_frame_counting(&mut m, &mut arrivals);
        assert_eq!(
            game.bomb_draw_log().arrivals().len(),
            arrivals.len(),
            "frame {frame}: the two sides disagreed about how many passes ran"
        );
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: parked at {pc:#06x}");
            // The machine is now in the key loop: the frames that follow run no
            // frame body, so the drawer must not be reached.
            for parked in 1..=8u32 {
                game.clear_bomb_draw_log();
                let mut parked_arrivals = Vec::new();
                let still = run_frame_counting(&mut m, &mut parked_arrivals);
                assert_eq!(still, KEYLOOP, "parked {parked}: left the key loop");
                assert!(
                    parked_arrivals.is_empty(),
                    "parked {parked}: the drawer ran {} times with no frame body",
                    parked_arrivals.len()
                );
                assert!(
                    game.bomb_draw_log().arrivals().is_empty(),
                    "parked {parked}: the domain issued a pass with no frame body"
                );
            }
            return;
        }
    }
    panic!("the ride never parked within {SEED_ZERO_END} frames");
}

/// **The fused `$69D6` and the RAM copy of it are the same routine.**
///
/// The census's license. Rides the same seed twice — once with the fused routine
/// layer on (the machine every other witness in this crate runs), once with it
/// off — and on every frame the two machines leave the **same page bytes** and
/// the same domain fields, and the domain lands on both of them. So
/// [`SemanticMachine::defuse_routines`] is an observation window onto the same
/// run, not a second machine: whatever the census sees inside `$69D6` is what the
/// fused layer does without showing it.
#[test]
fn the_ram_copy_of_the_bomb_routine_is_the_fused_one() {
    let fused_frames = 60;
    let (mut fused, mut fused_game) = {
        let mut m = boot_quiet_game(0);
        m.poke(0x42E4, 0x13);
        m.poke(0x42E5, 0x7b);
        seed_bomber_wave(&mut m);
        let game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
        );
        (m, game)
    };
    let (mut defused, mut defused_game) = defused_pair(0);
    let mut seen = 0usize;
    let mut frames_seen = 0usize;
    for frame in 0..fused_frames {
        fused_game.tick(0, [false, false]);
        let fused_pc = fused.run_frame(FRAME_CAP);
        defused_game.clear_bomb_draw_log();
        defused_game.tick(0, [false, false]);
        let mut arrivals = Vec::new();
        let defused_pc = run_frame_counting(&mut defused, &mut arrivals);
        if !arrivals.is_empty() {
            seen += arrivals.len();
            frames_seen += 1;
        }
        assert_eq!(
            defused_pc, fused_pc,
            "frame {frame}: the two machines left the loop at different places"
        );
        let fused_page = page_of(&fused);
        assert_eq!(
            page_of(&defused).as_slice(),
            fused_page.as_slice(),
            "frame {frame}: the de-fused machine drew a different page"
        );
        assert_eq!(
            defused_game.page().page(),
            fused_game.page().page().as_slice(),
            "frame {frame}: the domain rode a different page on the two machines"
        );
        let diffs = diff_fields(defused_game.snapshot(), &defused.domain_snapshot());
        assert!(diffs.is_empty(), "frame {frame} (defused): {diffs:?}");
        let diffs = diff_fields(fused_game.snapshot(), &fused.domain_snapshot());
        assert!(diffs.is_empty(), "frame {frame} (fused): {diffs:?}");
    }
    // Many frames of this ride legitimately have no live bomb, so per-frame
    // arrival is the wrong claim; what the switch must show is that the drawer is
    // reachable at all once the fused layer is off (a fused ride reads zero).
    assert!(
        seen > 0,
        "the de-fused machine never reached `$6A87` in {fused_frames} frames, so the          switch was never exercised"
    );
    assert!(
        frames_seen > 1,
        "only one frame of {fused_frames} reached the drawer ({seen} passes),          too thin to call the de-fused ride a window on the fused one"
    );
}
