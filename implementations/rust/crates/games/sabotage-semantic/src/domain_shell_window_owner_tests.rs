//! P111a: **whose bytes does the bomb scan at `$6AE2` walk?** — the attribution
//! [`ScanRecord`] left open, closed by listing, by ride, and by one store.
//!
//! [`sabotage_domain::ScanRecord`] was introduced as an argument rather than a
//! second table because the two strides could not both be right: `FireShell`
//! (`$5E02 STA $42F5,X` … `$5E41 STA $42F8,X`) and `UpdateShells`
//! (`$5FA6 STA $42F6,Y` … `$5FBF STA $42F5,Y`) fill `$42F5 + 9*i`, while the scan
//! walks `$42F5 + 5*i` (`$6B11 adc #$05`, `$6B14 cpx #$28`). From slot 1 on, the
//! same base cannot describe the same record twice — so `bomb_frame_with_screen`,
//! the entry the frame actually runs, was left passing an **empty** window and
//! reporting no kills, and the whole `$81`→scan→kill→burst/score/sound chain stayed
//! outside `Game::tick()`.
//!
//! # The answer, in three pieces
//!
//! * **Listing.** Every store in the program that can reach `$42F5..=$4344` is one
//!   of twenty sites, and all of them are shell business: the fourteen `FireShell`
//!   and `UpdateShells` sites above, `init_game`'s clear `$5CF0 STA $42F4,X` (X = `$48`
//!   down to 1, i.e. `$42F5..=$433C`), the
//!   kill's own `$6B01 STA $431D,X`, and three `$42DC,X` paddle stores that cannot
//!   stretch that far. There is no second owner to find.
//! * **Ride.** [`sabotage_domain::BombScanWindow::from_shell_records`] lays the
//!   domain's own [`Shell`](sabotage_domain::Shell) records down at nine and reads
//!   them back at five. On every frame of the rides below the derived window's
//!   twenty-four read bytes equal the machine's `$42F5 + {5i, 5i+1, 5i+3}` — the
//!   frame can now fill the argument from state it already carries, which is what
//!   P74a's "a caller that knows whose bytes they are feeds them in" was waiting for.
//! * **One store.** `$431D - $42F5 == $28` is **inside** the record table, so seven
//!   of the eight bytes a kill zeroes belong to another shell record — and
//!   [`a_kill_costs_a_flying_shells_byte`] measures the store on the machine: the
//!   byte `$433B` goes to zero, `$433B == $42F5 + 70 == $42FC + 63 == shell 7's `dy.hi`, and the
//!   control (same bytes, row off by one, no kill) leaves it where it was.
//!
//! # What that makes the missing wiring worth
//!
//! A bomb that touches a lit pixel retires itself on a shell record whose stride it
//! misreads, and pays for it by switching off part of a **different** shell. The
//! rides below counted how often that is even reachable: across 8,630 frames of bot
//! play the collision helper `$6AC9` (JSR'd from `draw_bomb` at `$6AAC`) is entered
//! **502** times, but only **6** of those arrive with `$7F` set — the other 496 leave
//! at `$6AD6 BEQ $6B1C`, which this census does not attribute to a pass — and **none** of the
//! six matched a shell — the natural kill count is zero. That is the shape of the
//! hole: the missing frame integration cannot show up as a page or state residual on
//! these rides, because the branch that would expose it is a six-in-eight-thousand
//! event that then has to miss. So the cost is measured synthetically rather than
//! assumed: [`a_kill_costs_a_flying_shells_byte`]
//! runs the machine frame and the domain frame from the same RAM with the **derived**
//! window and requires the same kill, at the same offset, with the same byte zeroed,
//! and the counters beside that store prove the helper, the armed scan, and the store
//! each really ran — so the rides' zero kills is a measurement, not a dead instrument.
//!
//! # 【P113a addendum】the 496 have a name, and the frame runs the scan now
//!
//! Two of the caveats below have since closed, and the wording above is left as it was
//! written: the 496 fall-throughs are now attributed by reading the latch `$6AD4-$6AD6`
//! loads (`note_contact_phase`), and on the pinned rides they are **496 erase-pass
//! arrivals and 6 draw-pass ones** — the same split as [`Census::armed_scans`], with the
//! domain's own per-pass counts ([`sabotage_domain::BombDrawLog::contacts_erase`])
//! agreeing on every frame ([`Census::phase_mismatches`] = 0). And `clock::frame_body`
//! runs [`sabotage_domain::bomb_frame_with_screen_and_scan`] with a window derived from
//! the frame's own shell records since P112a, so the first bullet below no longer
//! holds; the kill store is applied to the records by
//! [`sabotage_domain::zero_shell_twin`] inside the frame.

//! # What this does not prove
//!
//! * **Not that the frame runs the scan yet.** `clock::frame_body` still calls
//!   [`sabotage_domain::bomb_frame_with_screen`]; applying the twin store to the
//!   records (`zero_shell_twin`) and moving the frame onto
//!   [`sabotage_domain::bomb_frame_with_screen_and_scan`] is the next batch, and this
//!   module is what makes its window honest.
//! * **Only the seeds and lengths below**, and no kill that natural play never
//!   reached: six armed scans with no match is an observed zero, not a proof that the
//!   match branch is dead. Most rides die before the `$4113` flip (both un-pinned
//!   print seeds did), so a short ride measures nothing here — pin the phase counter
//!   alongside the contact counter or the zero is unfalsifiable.
//! * **Not the `$4340` twin.** Slot 7's twin is the one byte past the table's last
//!   offset (71), so the derivation takes it as an argument; the rides report whether
//!   it ever moves.

use crate::domain_bomb_frame_tests::{
    machine_frame, scan_window_from_machine, Case, DomainSide, Seed, Slot, Triple, SHELL_WINDOW,
};
use crate::domain_bomb_scan_tests::{
    overlapping_pixel, page_byte, scanned_row, sprite_byte, COL, ROW, ROW_OFF, SPRITE,
};
use crate::domain_ground_band_tests::page_of;
use crate::domain_survival_bot_tests::{decide, start_a_bot_ride, BotView};
use crate::domain_tick_frame_tests::diff_fields;
use crate::domain_tick_frame_tests::tick_on_record;
use crate::MAIN;
use sabotage_domain::SHELL_SLOTS;
use sabotage_domain::{
    line_address_raw, shell_record_bytes, twin_target, zero_shell_twin, BombKill, BombScanWindow,
    Shell, ShellField, TwinTarget, BOMB_SCAN_SLOTS, SHELL_RECORD_STRIDE, SHELL_TABLE_BASE,
};
use std::cell::{Cell, RefCell};

/// The shell table's twin window: `$431D`, i.e. `$42F5 + $28`.
const TWIN_BASE: u16 = SHELL_WINDOW + 0x28;
/// `$4340`: the one twin byte past the record table (scan slot 7).
const TWIN_TAIL: u16 = 0x4340;
/// How long every census ride runs, pinned and printed alike. The bomb table only
/// gets traffic once the `$4113` wave flip writes `bomber_mode = $64` (see
/// `domain_survival_bot_tests::the_bot_rides_the_domain_into_the_bomber_phase`, where
/// that lands on frame 5,128), so a short ride cannot reach `$6AC9` at all —
/// [`Census::bomb_frames`] is what says whether a ride covered the phase or merely
/// covered frames, and a cap under the flip would make the contact counts vacuous.
/// (`$6AC9` is only JSR'd from `draw_bomb`, and a bomb only exists after the flip.)
const RIDE_CAP: u32 = 6_000;
/// The pinned rides: the same seed pair the P110a freshness census rode, now long
/// enough to reach the bomber phase. One of them crosses the `$4113` flip and hands
/// `$6AC9` real traffic; the other dies short of it, which is the honest half of the
/// census and why [`Census::bomb_frames`] is pinned next to [`Census::contacts`].
const PINNED_RIDES: [(u16, u32); 2] = [(0x33_44, RIDE_CAP), (0x55_66, RIDE_CAP)];

thread_local! {
    /// Entries into the collision helper `$6AC9`: once per merged byte whose
    /// stored value was non-zero, from either pass.
    static CONTACTS: Cell<u32> = const { Cell::new(0) };
    /// Contacts with `$7F` armed, i.e. entries into the scan proper. Reached once
    /// per contacted byte of the draw pass — the erase pass leaves with `$7F` clear.
    static ARMED_SCANS: Cell<u32> = const { Cell::new(0) };
    /// Executions of the kill store `$6B01 STA $431D,X`, with `X` (the scan offset,
    /// so `X / 5` is the slot and [`twin_target`] names the byte it zeroed).
    static KILLS: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// 【P113a】Contacts read at `$6AD6` with the latch **clear**: the erase pass of
    /// `$69D6`, which raises no `$81` and runs no scan. The 496 arrivals P111a left
    /// unattributed are claimed here.
    static CONTACTS_ERASE: Cell<u32> = const { Cell::new(0) };
    /// 【P113a】Contacts read at `$6AD6` with `$7F` set: the armed draw pass, the only
    /// arrivals that can reach `$6AE2`.
    static CONTACTS_DRAW: Cell<u32> = const { Cell::new(0) };
}

/// Hook: the collision helper `$6AC9` was entered (armed or not).
pub(crate) fn note_contact() {
    CONTACTS.with(|count| count.set(count.get() + 1));
}

/// Hook: the collision helper was entered and `$6AD4-$6AD6` then read `$7F`, which
/// is the latch that says **which pass of `$69D6` this arrival belongs to**. Counted
/// beside [`note_contact`] rather than in place of it, so the two halves have to add
/// up to the entries on their own.
pub(crate) fn note_contact_phase(armed: bool) {
    if armed {
        CONTACTS_DRAW.with(|count| count.set(count.get() + 1));
    } else {
        CONTACTS_ERASE.with(|count| count.set(count.get() + 1));
    }
}

/// Hook: `$6AD6 BEQ $6B1C` fell through, so the `$6AE2` scan ran.
pub(crate) fn note_armed_scan() {
    ARMED_SCANS.with(|count| count.set(count.get() + 1));
}

/// Hook: the scan executed `$6B01 STA $431D,X`.
pub(crate) fn note_kill(offset: u8) {
    KILLS.with(|kills| kills.borrow_mut().push(offset));
}

/// One window's readings of the four counters beside the collision helper.
#[derive(Clone, Debug, Default)]
struct Hooks {
    /// Entries into `$6AC9`, either pass.
    contacts: u32,
    /// Entries that went on to the `$6AE2` scan.
    armed: u32,
    /// Executions of the kill store, with the scan offset.
    kills: Vec<u8>,
    /// Entries that read `$7F` clear at `$6AD6`: the erase pass.
    erase: u32,
    /// Entries that read `$7F` set: the armed draw pass.
    draw: u32,
}

/// Take the counters, leaving them zero for the next window.
fn take_hooks() -> Hooks {
    Hooks {
        contacts: CONTACTS.with(|count| count.replace(0)),
        armed: ARMED_SCANS.with(|count| count.replace(0)),
        kills: KILLS.with(|kills| std::mem::take(&mut *kills.borrow_mut())),
        erase: CONTACTS_ERASE.with(|count| count.replace(0)),
        draw: CONTACTS_DRAW.with(|count| count.replace(0)),
    }
}

/// 【P116a】The one erase-pass contact of the pinned rides that a self-erase story cannot
/// explain, spelled out as the address it sits at: `seed 0x3344` frame 4,791, the pass
/// whose top row was 39 with `Y = 12`, sprite byte index 7 — three rows down and the
/// right byte of that row's pair. Same address law as the leg itself, so the
/// witness asks about the byte the leg merged, not about its own idea of one.
const MIXED_ROW: u8 = 39;
const MIXED_COLUMN: u8 = 12;
const MIXED_BYTE: usize = 7;

fn mixed_watch_addr() -> u16 {
    let rows = u8::try_from(MIXED_BYTE / 2).expect("four rows per sprite");
    let side = u8::try_from(MIXED_BYTE % 2).expect("two bytes per row");
    line_address_raw(MIXED_ROW.wrapping_add(rows))
        .wrapping_add(u16::from(MIXED_COLUMN.wrapping_add(side)))
}

/// What one ride of the census measured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Census {
    /// Frames ridden.
    frames: u32,
    /// Frames where `bomber_mode != 0`, i.e. the ride was inside the bomber phase.
    bomber_phase_frames: u32,
    /// Frames where at least one bomb slot was live: the only frames on which the
    /// collision helper can be entered at all.
    bomb_frames: u32,
    /// Merged bytes whose stored value was non-zero (either pass).
    contacts: u32,
    /// Contacts with the scan armed.
    armed_scans: u32,
    /// 【P113a】Contacts read at `$6AD6` with `$7F` clear — the erase pass, the half
    /// P111a left unattributed.
    contacts_erase: u32,
    /// 【P113a】Contacts with `$7F` set — the armed draw pass.
    contacts_draw: u32,
    /// 【P113a】Frames on which the machine's per-pass counts disagreed with the
    /// domain's own per-pass counts (`Screen::bomb_draw_log`).
    phase_mismatches: u32,
    /// 【P113a】The first disagreeing frame, `frame + 1` so that zero means "none".
    first_phase_mismatch: u32,
    /// 【P115a】The erase pass's contacts whose page byte **before** the merge
    /// equalled the sprite byte this pass merged: that byte's whole lit value was
    /// this record's own last-frame draw, with no other writer visible in it.
    erase_own: u32,
    /// 【P115a】The erase pass's contacts whose byte was lit with something else in
    /// it too — the residue a "the erase pass only ever sees its own sprite" story
    /// cannot tell.
    erase_mixed: u32,
    /// 【P115a】The armed draw pass's self-caused contacts, same law.
    draw_own: u32,
    /// 【P115a】The armed pass's contacts that shared their byte with another
    /// drawer's pixels. These are what the `$6AE2` scan is actually asked about.
    draw_mixed: u32,
    /// 【P115a】Frames where a pass's own/mixed split did not add back up to the
    /// **machine's** count of that pass's contacts (`note_contact_phase`), so the
    /// split is tied to the machine's total and not only to the domain's.
    split_mismatches: u32,
    /// 【P115a】The first frame carrying a **mixed** erase-pass contact, `frame + 1`
    /// so that zero means "none in this ride". One frame in 8,630 does, and the byte
    /// it names is the residue the self-erase story leaves over.
    erase_mixed_first_frame: u32,
    /// Executions of the kill store.
    kills: u32,
    /// 【P116a】Frames on which some **lit** page byte carried no drawer's stamp —
    /// a writer the ledger does not know. Zero is the statement "every lit byte on
    /// this page has a named painter", measured per frame rather than inventoried.
    untagged_lit_frames: u32,
    /// 【P116a】The first such frame, `frame + 1` so that zero means "none".
    first_untagged_frame: u32,
    /// Frames whose derived window disagreed with RAM somewhere in the 24 read
    /// bytes (status / pixel / row of all eight slots).
    read_mismatches: u32,
    /// Frames where a **derivable** twin (the seven inside the table) disagreed.
    twin_mismatches: u32,
    /// Frames where the shell table itself disagreed — the byte-for-byte form of
    /// the same claim, so a mismatch names the stride rather than the witness.
    table_mismatches: u32,
}

impl Census {
    fn absorb(&mut self, other: &Self) {
        self.frames += other.frames;
        self.bomber_phase_frames += other.bomber_phase_frames;
        self.bomb_frames += other.bomb_frames;
        self.contacts += other.contacts;
        self.armed_scans += other.armed_scans;
        self.contacts_erase += other.contacts_erase;
        self.contacts_draw += other.contacts_draw;
        self.phase_mismatches += other.phase_mismatches;
        self.erase_own += other.erase_own;
        self.erase_mixed += other.erase_mixed;
        self.draw_own += other.draw_own;
        self.draw_mixed += other.draw_mixed;
        self.split_mismatches += other.split_mismatches;
        self.erase_mixed_first_frame =
            match (self.erase_mixed_first_frame, other.erase_mixed_first_frame) {
                (0, other) => other,
                (mine, 0) => mine,
                (mine, other) => mine.min(other),
            };
        self.first_phase_mismatch = match (self.first_phase_mismatch, other.first_phase_mismatch) {
            (0, other) => other,
            (mine, 0) => mine,
            (mine, other) => mine.min(other),
        };
        self.kills += other.kills;
        self.untagged_lit_frames += other.untagged_lit_frames;
        self.first_untagged_frame = match (self.first_untagged_frame, other.first_untagged_frame) {
            (0, other) => other,
            (mine, 0) => mine,
            (mine, other) => mine.min(other),
        };
        self.read_mismatches += other.read_mismatches;
        self.twin_mismatches += other.twin_mismatches;
        self.table_mismatches += other.table_mismatches;
    }
}

/// The frame's own claim, frame by frame: the window it **would** scan is the one
/// its shells already contain.
///
/// Both sides are read at the frame boundary, after `Game::tick` and after the
/// machine's frame, so a disagreement can only be the domain modelling a shell byte
/// the machine has not got (or losing one). The page and the rest of the state are
/// held byte-equal on the way, the way every ride in this crate holds them.
/// Ride one seed and census it. `notes` collects the **mixed** erase-pass contacts as
/// byte-level sentences (【P115a】), so the pinned witness can name the residue instead
/// of only counting it; `owners` names **who lit that byte** (【P116a】) from the
/// domain's own last-writer ledger, read when the frame opened rather than after the
/// erase stamped it. A caller that does not care passes a scratch `Vec`.
fn ride(seed: u16, cap: u32, notes: &mut Vec<String>, owners: &mut Vec<String>) -> Census {
    let (mut m, mut game, mut latch, mut history, _state) = start_a_bot_ride(seed);
    let watch = mixed_watch_addr();
    let mut census = Census::default();
    // The domain's own per-pass contact counts: recorded only while armed, and it
    // changes no byte of the page or the state.
    game.arm_bomb_draw_log();
    take_hooks();

    for frame in 0..cap {
        let snap = game.snapshot();
        census.bomber_phase_frames += u32::from(snap.bomber_mode != 0);
        census.bomb_frames += u32::from(snap.bombs.iter().any(|bomb| bomb.status != 0));
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "seed {seed:#06x} frame {frame}: the two readers disagree about what the policy \
             is allowed to see"
        );
        if let Some(key) = decide(&domain_view, &mut history, latch.frame) {
            m.key_down(key);
            latch.issue(key);
        }
        let input = latch.input();
        // 【P116a】Whoever held this byte lit when the frame opened is the drawer the
        // erase pass is about to cancel. Read before `tick`, because the frame's own
        // erase stamps the byte with its own name and the answer would be lost.
        let opened_byte = game.page().byte_at(watch);
        let opened_owner = game.page().last_writer_at(watch);
        game.clear_bomb_draw_log();
        tick_on_record(&mut game, input);
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        census.frames = frame + 1;
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {seed:#06x} frame {frame}: the Game-driven page left the machine's"
        );

        // 【P116a】The page's own accounting for the frame that just ran: a lit byte
        // with no drawer's stamp is a writer the ledger never met, and `begin_frame`
        // makes sure such a leg is reported rather than wearing its neighbour's name.
        let untagged = game.page().untagged_lit();
        if untagged > 0 {
            census.untagged_lit_frames += 1;
            if census.first_untagged_frame == 0 {
                census.first_untagged_frame = frame + 1;
            }
        }

        let derived =
            BombScanWindow::from_shell_records(&game.snapshot().shells, m.peek(TWIN_TAIL));
        let machine = scan_window_from_machine(&m);
        for (slot, (mine, theirs)) in derived.slots.iter().zip(machine.slots.iter()).enumerate() {
            let (mine, theirs) = (*mine, *theirs);
            if (mine.status, mine.pixel, mine.row) != (theirs.status, theirs.pixel, theirs.row) {
                census.read_mismatches += 1;
            }
            // Slot 7's twin is the byte the derivation is handed, so only the seven
            // inside the table are this witness's own claim.
            if slot + 1 < BOMB_SCAN_SLOTS && mine.twin != theirs.twin {
                census.twin_mismatches += 1;
            }
        }
        let table = table_of(&game.snapshot().shells);
        for (offset, byte) in table.iter().enumerate() {
            if *byte != m.peek(SHELL_TABLE_BASE + offset as u16) {
                census.table_mismatches += 1;
                break;
            }
        }

        let hooks = take_hooks();
        census.contacts += hooks.contacts;
        census.armed_scans += hooks.armed;
        census.contacts_erase += hooks.erase;
        census.contacts_draw += hooks.draw;
        census.kills += u32::try_from(hooks.kills.len()).expect("a ride cannot overflow");
        // 【P113a】The question P111a left open — which pass did the 496 fall-throughs
        // belong to — answered twice over on the same frame: the machine's answer is
        // the latch `$6AD4-$6AD6` loads, the domain's answer is the gate that chose the
        // pass (`old_status != 0` for the erase pass, `status != 0` for the armed one).
        // Neither reads the other, so an agreement is a fact about the program.
        let log = game.bomb_draw_log();
        if (log.contacts_erase(), log.contacts_draw()) != (hooks.erase, hooks.draw) {
            census.phase_mismatches += 1;
            if census.first_phase_mismatch == 0 {
                census.first_phase_mismatch = frame + 1;
            }
        }
        // 【P115a】The byte cause of the contacts P113a attributed to a pass. The
        // split is the domain's own (`SpriteContacts::own_sprite`, read at merge
        // time), but it is closed against the **machine's** count of that pass, so a
        // lost or invented contact shows up here rather than hiding inside the split.
        census.erase_own += log.contacts_erase_own();
        census.erase_mixed += log.contacts_erase_mixed();
        census.draw_own += log.contacts_draw_own();
        census.draw_mixed += log.contacts_draw_mixed();
        if log.contacts_erase_own() + log.contacts_erase_mixed() != hooks.erase
            || log.contacts_draw_own() + log.contacts_draw_mixed() != hooks.draw
        {
            census.split_mismatches += 1;
        }
        // 【P115a】Name the residue instead of counting it: the arrivals still carry
        // the eight page bytes each pass merged into, so the one erase contact that a
        // self-erase story cannot explain is reported as a byte, not as a total.
        if log.contacts_erase_mixed() > 0 && census.erase_mixed_first_frame == 0 {
            census.erase_mixed_first_frame = frame + 1;
            for arrival in log.arrivals().iter().filter(|arrival| !arrival.arm) {
                for (index, (&lit, &sprite)) in arrival
                    .page_before
                    .iter()
                    .zip(arrival.sprite.iter())
                    .enumerate()
                {
                    if lit != 0 && lit != sprite {
                        notes.push(format!(
                            "seed {seed:#06x} frame {frame} erase row {}/col {} byte {index} \
                             ({} row down, {} side): page held {lit:#04x}, sprite was {sprite:#04x}, \
                             residual {:#04x}",
                            arrival.row,
                            arrival.col,
                            index / 2,
                            if index % 2 == 0 { "left" } else { "right" },
                            lit ^ sprite,
                        ));
                    }
                }
            }
        }
        // 【P116a】Ask the page **who** lit the byte this erase is cancelling. The
        // ledger answers at merge time (`mixed.owner`, read before the merge stamped
        // its own name); the same address is also read when the frame opens
        // (`opened_owner`). If the two names differ, the residue was painted
        // **inside this frame**, by a leg running ahead of the bomb's.
        if let Some(mixed) = log.mixed_erase() {
            if owners.is_empty() {
                let watch_row = MIXED_ROW + u8::try_from(MIXED_BYTE / 2).expect("four rows");
                let watch_col = MIXED_COLUMN + u8::try_from(MIXED_BYTE % 2).expect("two bytes");
                owners.push(format!(
                    "seed {seed:#06x} frame {frame} erase merged {:#04x} into row {watch_row}/col \
                     {watch_col} (record row {MIXED_ROW}/col {MIXED_COLUMN} byte {MIXED_BYTE}, \
                     contact row {}): the page held {:#04x} there, lit by {}, residual {:#04x}; \
                     at frame open the same byte held {opened_byte:#04x}, lit by {}",
                    mixed.sprite_byte,
                    mixed.row_after,
                    mixed.lit_before,
                    mixed.owner.name(),
                    mixed.lit_before ^ mixed.sprite_byte,
                    opened_owner.name(),
                ));
            }
        }
        if pc != MAIN {
            break;
        }
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty() || diffs == vec!["restart_pending: domain=true machine=false"],
            "seed {seed:#06x} frame {frame}: the state family opened: {diffs:?}"
        );
    }
    census
}

/// The record table as the domain holds it: `$42F5 + 9*i`, the bytes both writers
/// leave. Kept here rather than in the domain so the witness says plainly which
/// bytes it compares.
fn table_of(shells: &[Shell; SHELL_SLOTS]) -> Vec<u8> {
    shells
        .iter()
        .flat_map(|shell| shell_record_bytes(shell).to_vec())
        .collect()
}

/// The pinned ride census: the two rides in [`PINNED_RIDES`]. The equality
/// counters are the witness; the three counts are an **observed zero** — natural play
/// on these seeds never reaches `$6AC9`, which is recorded, not
/// explained, and not proof that the branch is dead.
const PINNED_CENSUS: Census = Census {
    frames: 8_630,
    bomber_phase_frames: 408,
    bomb_frames: 63,
    contacts: 502,
    armed_scans: 6,
    contacts_erase: 496,
    contacts_draw: 6,
    phase_mismatches: 0,
    first_phase_mismatch: 0,
    erase_own: 495,
    erase_mixed: 1,
    draw_own: 1,
    draw_mixed: 5,
    split_mismatches: 0,
    erase_mixed_first_frame: 4_792,
    untagged_lit_frames: 0,
    first_untagged_frame: 0,
    kills: 0,
    read_mismatches: 0,
    twin_mismatches: 0,
    table_mismatches: 0,
};

/// 【P115a】Every **mixed** erase-pass contact of the pinned rides, as the ride
/// reported it. Exactly one in 8,630 frames: seed `0x3344` frame 4,791, an erase pass
/// at `$77 = 39`/`Y = 12`, sprite byte index 7 (third row down, right of the pair).
/// The page held `$a3` there while that record's own sprite byte is `$83`, so the
/// byte's lit value was not only this record's last-frame draw — the residual `$20`
/// belongs to somebody else's pixels in the same byte column. Who is this batch's open
/// end; the byte, the frame and the pose are not.
/// 【P116a】Who the domain's own ledger says lit that byte. Same contact as
/// [`ERASE_MIXED_NOTES`], a different question: P115a pinned the **residue** (`$20` over
/// the record's own `$83`); this names the drawer whose pixels put it there. The name is
/// read at the merge (`SpriteContact::owner_before`), with the frame-open reading kept
/// beside it as the control, and the two differ: the byte held `$83` held by
/// `bomb-draw` when frame 4791 opened, and `$a3` held by `shell-pixel` when the erase
/// merged. So the `$20` was painted **inside that frame**, ahead of the bomb's passes —
/// `clock::frame_body` runs the shell frame (and with it `shell_pixel_pass`, via
/// `FrameFeed::paint`) before `bomb_frame_with_screen_and_scan`. The one mixed erase
/// contact in 8,630 frames is the bomb's erase cancelling a live shell's pixel: the same
/// class of byte the `$6AE2` kill scan then tests.
const MIXED_BYTE_OWNERS: [&str; 1] = [
    "seed 0x3344 frame 4791 erase merged 0x83 into row 42/col 13 (record row 39/col 12 \
     byte 7, contact row 43): the page held 0xa3 there, lit by shell-pixel, residual 0x20; \
     at frame open the same byte held 0x83, lit by bomb-draw",
];

const ERASE_MIXED_NOTES: [&str; 1] = [
    "seed 0x3344 frame 4791 erase row 39/col 12 byte 7 (3 row down, right side): \
     page held 0xa3, sprite was 0x83, residual 0x20",
];

/// **The witness**: the scan window is derivable, and the kill branch is not part of
/// natural play on these rides.
#[test]
fn the_kill_window_is_the_shells_the_frame_already_carries() {
    let mut total = Census::default();
    let mut mixed_notes: Vec<String> = Vec::new();
    let mut mixed_owners: Vec<String> = Vec::new();
    for (seed, cap) in PINNED_RIDES {
        let one = ride(seed, cap, &mut mixed_notes, &mut mixed_owners);
        assert_eq!(
            one.read_mismatches, 0,
            "seed {seed:#06x}: the derived window's status/pixel/row disagreed with RAM"
        );
        assert_eq!(
            one.twin_mismatches, 0,
            "seed {seed:#06x}: a twin byte inside the record table disagreed with RAM, so a \
             store touched a shell byte the domain did not apply"
        );
        assert_eq!(
            one.table_mismatches, 0,
            "seed {seed:#06x}: the shell table itself left the machine, so the mismatch is not \
             about strides at all"
        );
        total.absorb(&one);
    }
    // Every count is pinned too, not only the mismatches, so the reachability hole is
    // stated instead of hidden: these rides never once enter the collision helper.
    // The derivation witness above still runs on all 600 frames — it reads RAM at the
    // frame boundary and does not need the branch — while the cost of the branch,
    // which play does not pay here, is paid on purpose in
    // [`a_kill_costs_a_flying_shells_byte`] below.
    // Teeth first: the pin only means something if a bomb actually flew and the
    // helper actually saw it.
    assert!(
        total.bomb_frames > 0,
        "no live bomb in {} frames: the rides never reached the bomber phase, so `$6AC9`          could not have been exercised",
        total.frames
    );
    assert!(
        total.contacts > 0,
        "{} frames with live bombs and the collision helper never entered: the instrument          is dead",
        total.bomb_frames
    );
    assert!(
        total.armed_scans > 0,
        "{} contacts never once arrived with `$7F` armed, so the scan itself was not measured",
        total.contacts
    );
    // 【P113a】The two halves of the entry count are the pass attribution, and they
    // close on it three ways: they add up to the entries, the armed half equals the
    // armed scans, and the domain's own per-pass counts never disagreed.
    assert_eq!(
        total.contacts_erase + total.contacts_draw,
        total.contacts,
        "the pass census lost or invented entries: {} erase + {} draw against {} entries",
        total.contacts_erase,
        total.contacts_draw,
        total.contacts
    );
    assert_eq!(
        total.contacts_draw, total.armed_scans,
        "the draw pass counted {} contacts but the scan ran {} times, so the latch does \
         not separate the two passes the way `$6AD6 BEQ $6B1C` says it does",
        total.contacts_draw, total.armed_scans
    );
    assert_eq!(
        total.phase_mismatches, 0,
        "the two sides disagreed about the pass on {} frames, starting at frame {}",
        total.phase_mismatches, total.first_phase_mismatch
    );
    assert!(
        total.contacts_erase > 0,
        "no contact was ever attributed to the erase pass: the latch was read set every          time, so the 496 fall-throughs are still unexplained",
    );
    // 【P115a】The two halves of each pass's contacts close on that pass's own total,
    // and the erase pass is asked to explain itself: 496 contacts is not one story
    // until the split says how many of them were this record's own last-frame sprite.
    assert_eq!(
        total.split_mismatches, 0,
        "the own/mixed split stopped adding up to the machine's per-pass contact counts"
    );
    assert_eq!(
        total.erase_own + total.erase_mixed,
        total.contacts_erase,
        "the erase pass's split ({}/{}) lost or invented contacts against its {} entries",
        total.erase_own,
        total.erase_mixed,
        total.contacts_erase
    );
    assert_eq!(
        total.draw_own + total.draw_mixed,
        total.contacts_draw,
        "the draw pass's split ({}/{}) lost or invented contacts against its {} entries",
        total.draw_own,
        total.draw_mixed,
        total.contacts_draw
    );
    assert!(
        total.erase_mixed > 0,
        "every erase-pass contact was self-caused: then the mixed-residue question has          nothing to explain and the pinned split is vacuous"
    );
    eprintln!(
        "p115a split: erase {} own / {} mixed, draw {} own / {} mixed",
        total.erase_own, total.erase_mixed, total.draw_own, total.draw_mixed
    );
    // 【P115a】The residue, byte for byte: one erase contact in 8,630 frames was not
    // this record's own sprite. `page ^ sprite = $20` is another drawer's pixel
    // sharing the same 7-pixel byte column, three rows below that record's top row and
    // on the right of its pair. Which drawer is this split's open end, not this pin's
    // claim; the byte, the frame and the pose are.
    assert_eq!(
        mixed_notes, ERASE_MIXED_NOTES,
        "the mixed erase contact moved: {mixed_notes:?}"
    );
    // 【P116a】The page's own accounting: every lit byte of both rides carries a
    // drawer's stamp on every frame boundary. This is the completeness half — without
    // it the owner answer below could be silence from a ledger that never saw the
    // writer, rather than a name.
    assert_eq!(
        total.untagged_lit_frames, 0,
        "{} frames carried a lit byte no drawer claimed (first at frame {}), so the ledger's \
         \"every writer declares itself\" is not yet true",
        total.untagged_lit_frames, total.first_untagged_frame
    );
    // 【P116a】The question P115a left open — who lit the byte the one mixed erase
    // contact cancelled — answered from the domain's own last-writer ledger at the merge,
    // with the frame-open reading as the control. Non-vacuous by the same 1-in-8,630
    // contact that pins the residue, and by the stamp being a name rather than
    // `untagged`. The answer is a *same-frame* author: `shell-pixel` painted the `$20`
    // between this frame's start and the bomb's erase.
    assert_eq!(
        mixed_owners, MIXED_BYTE_OWNERS,
        "the drawer that held the mixed byte moved: {mixed_owners:?}"
    );
    assert_eq!(total, PINNED_CENSUS, "the ride census moved: {total:?}");
}

/// **The store, measured.** A kill on scan slot 6 zeroes `$433B`; `$433B` is
/// `$42F5 + 70` == `$42FC + 63`, which is shell record 7's `dy.hi` — a record neither the bomb nor
/// the scan ever consulted, and one the shell routine leaves alone because its own
/// status byte is zero. The control seeds the same bytes and misses by one row.
#[test]
fn a_kill_costs_a_flying_shells_byte() {
    const SLOT: u16 = 6;
    let twin = TWIN_BASE + SLOT * 5;
    assert_eq!(twin, 0x433b);
    assert_eq!(
        usize::from(twin - SHELL_TABLE_BASE),
        SHELL_RECORD_STRIDE * 7 + ShellField::DyHi.offset(),
        "$433B must be record 7's dy.hi for this case to mean what it says"
    );
    assert_eq!(
        twin_target(usize::from(SLOT)),
        TwinTarget::Shell {
            slot: 7,
            field: ShellField::DyHi
        },
        "the domain's own stride table must name the same byte the machine is about to zero"
    );

    let byte = sprite_byte(SPRITE, ROW_OFF, 0);
    let pixel = overlapping_pixel(COL, byte).expect("the left byte carries a pixel bit");
    let row = scanned_row(ROW, ROW_OFF);
    let armed_case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(SLOT, row, pixel)]);
    // The control differs in one seeded byte: a record one row off, which contacts
    // and raises `$81` without matching, so the scan runs and the store does not.
    let control_case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(SLOT, row.wrapping_add(1), pixel)]);

    let mut armed = armed_case.boot();
    assert_eq!(armed.peek(twin), 0xff, "the case seeds its own twin");
    assert_eq!(
        armed.peek(SHELL_TABLE_BASE + 9 * 7),
        0,
        "record 7 is inactive, so the shell routine leaves the byte this store is about to hit"
    );
    let shells_before = armed.domain_snapshot().shells;
    let window = BombScanWindow::from_shell_records(&shells_before, armed.peek(TWIN_TAIL));
    assert_eq!(
        window,
        scan_window_from_machine(&armed),
        "the derivation must hand the scan exactly the records RAM holds"
    );
    let mut domain = DomainSide::from_machine(&armed);
    let mut domain_window = window;
    let frame = domain.frame_with_scan(&mut domain_window);
    assert_eq!(
        frame.killed(),
        &[BombKill {
            bomb_slot: 0,
            scan_slot: usize::from(SLOT)
        }][..],
        "the derived window did not produce the kill the seeded bytes describe"
    );
    take_hooks();
    machine_frame(&mut armed);
    let hooks = take_hooks();
    let (contacts, armed_scans, kills) = (hooks.contacts, hooks.armed, hooks.kills);
    assert_eq!(
        armed.peek(twin),
        0,
        "$6B01 STA $431D,X did not reach record 7's dy.hi"
    );
    assert_eq!(
        domain_window.slots[usize::from(SLOT)].twin,
        0,
        "the scan zeroes its own copy of the window too"
    );
    // Teeth: the three counters beside that store are the only reason the rides' zeros
    // mean anything, so prove on this frame that they can count.
    assert!(
        contacts >= 1,
        "the frame reached the collision helper {contacts} times: the instrument is dead"
    );
    assert!(
        armed_scans >= 1,
        "the helper ran {contacts} times but never with `$7F` armed, so the scan never ran"
    );
    // The phase hook has to be able to say "draw", or the ride's 496-to-6 split is
    // just a constant. This frame has one record, live, drawn once: every arrival is
    // an armed one, so the erase half must stay empty.
    assert_eq!(
        (hooks.erase, hooks.draw),
        (0, contacts),
        "the latch read clear for {} of this frame's contacts, so the phase hook counts          an erase pass that this frame never ran",
        hooks.erase
    );
    assert_eq!(
        kills,
        vec![u8::try_from(SLOT * 5).expect("scan slot 6 sits at offset 30")],
        "the kill store ran with another X, so the stride table below is not what the store used"
    );

    let mut mut_shells = shells_before;
    let mut tail = 0xff;
    assert_eq!(
        zero_shell_twin(&mut mut_shells, &mut tail, usize::from(SLOT)),
        twin_target(usize::from(SLOT))
    );
    assert_eq!(
        shell_record_bytes(&mut_shells[7])[ShellField::DyHi.offset()],
        armed.peek(twin),
        "the domain's own store must leave the byte the machine left"
    );

    let mut control = control_case.boot();
    take_hooks();
    machine_frame(&mut control);
    let control_hooks = take_hooks();
    let (control_contacts, control_armed, control_kills) = (
        control_hooks.contacts,
        control_hooks.armed,
        control_hooks.kills,
    );
    assert!(
        control_contacts >= 1 && control_armed >= 1,
        "the control never reached the armed scan (contacts {control_contacts}, armed          {control_armed}), so it proves nothing about the kill branch"
    );
    assert!(
        control_kills.is_empty(),
        "the control executed the kill store at {control_kills:?}, so it is not a control"
    );
    assert_eq!(
        control.peek(twin),
        0xff,
        "the control reached the same byte without a kill, so the control is not a control"
    );
    assert_eq!(
        control.peek(twin),
        armed.peek(twin) ^ 0xff,
        "the two runs differ in this byte by the kill and nothing else"
    );
}

/// The census, printed on more seeds than the pinned pair: how far natural play gets
/// the scan, and where a kill would have landed had one fired. Ignored so the gate
/// does not pay for it; the numbers go in the prose, not the gate.
#[test]
#[ignore = "P111a print: run with --nocapture for the per-seed line"]
fn p111a_census_print() {
    for seed in [0x33_44u16, 0x55_66, 0x77_88] {
        let one = ride(seed, RIDE_CAP, &mut Vec::new(), &mut Vec::new());
        println!("seed {seed:#06x} {one:?}");
    }
}
