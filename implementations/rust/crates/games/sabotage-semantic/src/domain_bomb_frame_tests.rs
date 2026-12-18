//! P74c: the bomb's whole frame — erase pass, draw pass, motion and detonation —
//! run once per frame against a page both sides own, [`bomb_frame_with_screen`]
//! ⇄ the machine's fused `$69D6` arm.
//!
//! P74b pinned the two passes in isolation, entered at `$69DD` one instruction at
//! a time, and left the frame recipe as a doc comment. That recipe is now a
//! function, and the function makes a claim the passes alone never had to make:
//! the machine interleaves the three phases **per slot** (`$69DD`…`$6A83` runs
//! slot 0's erase, draw, motion and detonation before slot 1's erase), while the
//! domain runs each phase over both slots in turn. Nothing but a frame-level
//! witness says those are the same machine, and this module is that witness: one
//! [`SemanticMachine::step`] at `$69D6` runs the entire routine — the two passes
//! included, since the arm issues its own `jsr $6A87` calls — and every byte it
//! can leave behind is compared, the full 8 KiB page first among them.
//!
//! The second thing this module settles is what "the caller owns the page" costs.
//! The page is **state**, not an argument: an erase pass is only a removal when
//! the page still holds what was drawn last frame, so a caller that hands over a
//! fresh page each frame makes the erase pass *light* pixels and the draw pass
//! then reports a contact that never happened (`a_scratch_page_invents_contacts_…`
//! pins exactly that trap, which is why `tick_with_screen` takes a `&mut Screen`
//! the caller keeps rather than producing one). With a page in hand the frame
//! also stops inventing the detonation input: in the `$9B`-`$AB` contact band a
//! lit pixel under the sprite detonates the bomb through `tick_with_screen` and
//! does nothing through the page-less `tick`
//! (`the_contact_band_needs_a_page_to_detonate_…`).
//!
//! # This module is also the harness
//!
//! P74d-2 (`domain_bomb_scan_tests`) drives the same frame with a live `$42F5`
//! window, so the fixture below — [`Slot`], [`Triple`], [`Case`], [`DomainSide`],
//! [`machine_frame`], [`sprite_bytes`] — is `pub(crate)`. Two things came with
//! that: [`Case::scan`] can seed a window the cases here insist is empty (none of
//! them does), and [`DomainSide`] mirrors and compares two more pieces of RAM the
//! kill tail writes — the score `$42EB`/`$42EC` and the sound pair
//! `$6CD5`/`$6CD6`. Both comparisons pass unchanged for every case here, which is
//! itself a small witness: a kill is the only way this frame reaches those bytes.
//!
//! What stays out here, as before: the leg's shell-collision scan (`$6AE2` onwards,
//! the `$42F5` window) — every case here asserts that window empty; and every
//! other screen writer the machine has (gun, shells, shrapnel, paras, fliers), so a
//! page advanced by these cases carries bombs only — and the score digits, which
//! P74e put in the domain (`Screen::score_pass`) and which the kill tail of
//! `domain_bomb_scan_tests` now draws on both sides. The domain-side
//! `clock` tests cover the same ground from the tick's side.

use crate::SemanticMachine;
use sabotage_domain::machine_shape::GunInput;
use sabotage_domain::rules::BOMB_IMAGES;
use sabotage_domain::{
    bomb_frame_with_screen, bomb_frame_with_screen_and_scan, hires_line, tick, tick_with_screen,
    Bcd16, Bomb, BombDetonationWorld, BombFrameWorld, BombScanFrame, BombScanWindow,
    BombScreenFrame, DomainSnapshot, PageFrame, ScanRecord, Screen, Shrapnel, BOMB_SCAN_SLOTS,
    BOMB_SLOTS, GUN_BASE_FIRST_COLUMN, GUN_BASE_FIRST_ROW, GUN_BASE_MASKS, GUN_BASE_ROWS,
    HIRES_PAGE_BASE, HIRES_PAGE_SIZE, SHRAPNEL_SLOTS,
};

/// The whole `$69D6-$6A86` routine as the backend exports it: one step, one
/// frame, including both sprite passes (the arm issues `jsr $6A87` itself).
pub(crate) const FRAME_ENTRY: u16 = 0x69d6;
/// Where the routine's `rts` lands: `Cpu::pull` increments `sp` before reading,
/// so with `sp = $FD` the caller frame sits at `$01FE`/`$01FF`, and `rts` returns
/// to the pulled value plus one.
pub(crate) const RETURN_STUB: u16 = 0x0300;
pub(crate) const PULLED_RETURN: u16 = RETURN_STUB - 1;

/// `$6B49 + slot`: the nine parallel two-byte-per-slot fields. Stepping by 4
/// across nine fields would write `$6B5B`/`$6B5C` — the first two `BOMB_DX`
/// entries — and silently change how far a bomb falls.
pub(crate) const OLD_STATUS: u16 = 0x6b49;
const OLD_FRAME: u16 = 0x6b4b;
const OLD_COL: u16 = 0x6b4d;
const OLD_ROW: u16 = 0x6b4f;
pub(crate) const STATUS: u16 = 0x6b51;
pub(crate) const FRAME: u16 = 0x6b53;
pub(crate) const COL: u16 = 0x6b55;
pub(crate) const ROW: u16 = 0x6b57;
const VEL: u16 = 0x6b59;
/// `$81` (video contact), `$7F` (draw-pass latch), `$6CD7` (live count),
/// `$42E8` (gun-destroy timer).
pub(crate) const VIDEO_CONTACT: u16 = 0x0081;
const DRAW_ARM: u16 = 0x007f;
pub(crate) const BOMB_COUNT: u16 = 0x6cd7;
pub(crate) const GUN_TIMER: u16 = 0x42e8;
/// The shell window the merge leg scans for a kill: empty in every case, so no
/// case can retire a bomb through the collision scan by accident.
pub(crate) const SHELL_WINDOW: u16 = 0x42f5;
const SHELL_WINDOW_LEN: u16 = 0x28;
/// The window's shape, so a seeded record can be written and read back at the
/// same offsets the leg uses: status/pixel/row at 0/1/3 of a five-byte record
/// (offset 2 is read by nobody on this leg), and the byte a kill zeroes
/// [`SCAN_TWIN`], forty bytes further on.
pub(crate) const SCAN_STRIDE: u16 = 5;
pub(crate) const SCAN_TWIN: u16 = SHELL_WINDOW + SHELL_WINDOW_LEN;
/// `$42EB`/`$42EC`: the packed-BCD score a kill adds `+$19` to. `$6CD5`/`$6CD6`:
/// the sound pair a kill parks at `6`/`0`.
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
/// The world a detonation spends: the `$5850` shrapnel block (twelve
/// parallel fields, fourteen slots, twelve bytes apart), the RNG and the scan
/// cursor it carries, and the gun timer it arms.
const SHR_XPIX8: u16 = 0x5850;
const SHR_XCOL: u16 = 0x585e;
const SHR_XVEL: u16 = 0x586c;
const SHR_Y: u16 = 0x587a;
const SHR_YVEL: u16 = 0x5888;
const SHR_STATUS: u16 = 0x5896;
const SHR_COLOR: u16 = 0x58a4;
const SHR_OLD_XPIX8: u16 = 0x58b2;
const SHR_OLD_XCOL: u16 = 0x58c0;
const SHR_OLD_Y: u16 = 0x58ce;
const SHR_OLD_STATUS: u16 = 0x58dc;
const SHR_OLD_COLOR: u16 = 0x58ea;
const SHR_FOOTPRINT: u16 = 14 * 12;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const PREV_SLOT: u16 = 0x52e5;

/// One bomb record as the frame finds it: the triple it was drawn at, the triple
/// it stands at now, and the two statuses that decide which passes run.
///
/// The machine's triples are `(row, column, sprite frame)`; the domain's `Bomb`
/// keeps the same three numbers as `y`, `x_hi` and `x_lo` — the same positional
/// reading the P74a/P74b modules use, so both sides can be seeded from one case.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slot {
    old_status: u8,
    old: Triple,
    status: u8,
    pending: Triple,
    vel: u8,
}

/// `(row, column, sprite frame)` — the triple the merge leg draws a sprite from.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Triple {
    row: u8,
    col: u8,
    frame: u8,
}

impl Triple {
    pub(crate) const fn new(row: u8, col: u8, frame: u8) -> Self {
        Triple { row, col, frame }
    }
}

impl Slot {
    /// Nothing drawn last frame, nothing to move: the loop reads the status,
    /// clears `$81` and moves on (`$69E3 beq`, `$69FF beq $6A7E`).
    pub(crate) const IDLE: Slot = Slot {
        old_status: 0,
        old: Triple::new(0, 0, 0),
        status: 0,
        pending: Triple::new(0, 0, 0),
        vel: 0,
    };

    /// Just dropped: nothing to erase, one sprite to draw.
    pub(crate) const fn fresh(pending: Triple) -> Slot {
        Slot {
            old_status: 0,
            old: Triple::new(0, 0, 0),
            status: 1,
            pending,
            vel: 0,
        }
    }

    /// Just dropped and falling **left**: `$6B51` carries its sign bit, which is
    /// what `$6A20`'s re-read branches on. The fixture for the kill that reverses
    /// a bomb's last frame — see `domain_bomb_scan_tests`.
    pub(crate) const fn falling_left(pending: Triple) -> Slot {
        Slot {
            old_status: 0,
            old: Triple::new(0, 0, 0),
            status: 0x81,
            pending,
            vel: 1,
        }
    }

    /// Already falling: drawn at `old` last frame, standing at `pending` now.
    pub(crate) const fn established(old: Triple, pending: Triple) -> Slot {
        Slot {
            old_status: 1,
            old,
            status: 1,
            pending,
            vel: 1,
        }
    }

    /// Retired last frame: the erase pass still owes a sprite, the draw pass has
    /// nothing to do.
    pub(crate) const fn retiring(old: Triple) -> Slot {
        Slot {
            old_status: 1,
            old,
            status: 0,
            pending: Triple::new(0, 0, 0),
            vel: 0,
        }
    }

    fn write(self, m: &mut SemanticMachine, slot: u16) {
        m.poke(OLD_STATUS + slot, self.old_status);
        m.poke(OLD_FRAME + slot, self.old.frame);
        m.poke(OLD_COL + slot, self.old.col);
        m.poke(OLD_ROW + slot, self.old.row);
        m.poke(STATUS + slot, self.status);
        m.poke(FRAME + slot, self.pending.frame);
        m.poke(COL + slot, self.pending.col);
        m.poke(ROW + slot, self.pending.row);
        m.poke(VEL + slot, self.vel);
    }
}

/// A frame's starting point: two records, a page, and the world a detonation
/// would spend.
///
/// `Clone` so a case can be booted more than once: the kill-scan module runs the
/// same case twice on the machine — once with its window seeded, once dark — and
/// measures the page delta between the two instead of being told which bytes a
/// kill touches.
#[derive(Clone)]
pub(crate) struct Case {
    slots: [Slot; BOMB_SLOTS],
    /// `(address, value)` page bytes to light before the frame.
    lit: Vec<(u16, u8)>,
    /// Records to leave live in the `$42F5` scan window. Empty in every case
    /// above: none of them wants a kill.
    scan: Vec<Seed>,
    rng: u16,
    cursor: u8,
    gun_timer: u8,
    score: Bcd16,
    sound: [u8; 2],
}

/// One record to seed [`Case::scan`] with. A seed is written into RAM once, by
/// [`Case::boot`], and the domain's window is then mirrored back out of that same
/// RAM by [`scan_window_from_machine`], so a case cannot hand the two sides
/// different records by accident: the row the leg's row gate compares
/// against (`$42F8` against the **already stepped** `$77`, so
/// [`SpriteContact::row_after`](sabotage_domain::SpriteContact::row_after) is
/// what a kill needs), the pixel whose `$4EDE` column and `$4FF6` mask have to
/// cover the contacted byte, and the `$431D` twin a kill zeroes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seed {
    pub(crate) slot: u16,
    pub(crate) row: u8,
    pub(crate) pixel: u8,
    pub(crate) twin: u8,
}

impl Seed {
    /// A live record whose twin still needs zeroing, so a kill is observable.
    pub(crate) const fn armed(slot: u16, row: u8, pixel: u8) -> Self {
        Seed {
            slot,
            row,
            pixel,
            twin: 0xff,
        }
    }

    /// The same record with its twin already zero: the leg kills on it again
    /// (nothing re-reads `$431D`), which is how the "a hit does not retire the
    /// record" claim gets a second bite.
    pub(crate) const fn spent(slot: u16, row: u8, pixel: u8) -> Self {
        Seed {
            twin: 0,
            ..Self::armed(slot, row, pixel)
        }
    }

    /// Where this record's four modelled bytes live, and its twin.
    const fn field(self, offset: u16) -> u16 {
        SHELL_WINDOW + self.slot * SCAN_STRIDE + offset
    }

    const fn twin_addr(self) -> u16 {
        SCAN_TWIN + self.slot * SCAN_STRIDE
    }
}

impl Case {
    pub(crate) fn new(slots: [Slot; BOMB_SLOTS]) -> Self {
        Case {
            slots,
            lit: Vec::new(),
            scan: Vec::new(),
            rng: 0x1234,
            cursor: 0,
            gun_timer: 0,
            score: Bcd16::new(0x42, 0x09),
            sound: [0xaa, 0xbb],
        }
    }

    pub(crate) fn lit(mut self, bytes: Vec<(u16, u8)>) -> Self {
        self.lit = bytes;
        self
    }

    /// Leave records live in the scan window. Every slot not named here stays
    /// dark, and [`Case::boot`] asserts exactly that, so no case can be killed by
    /// a record it did not seed.
    pub(crate) fn scan(mut self, seeds: &[Seed]) -> Self {
        self.scan = seeds.to_vec();
        self
    }

    /// The same case with its scan window left dark: nothing else moves.
    ///
    /// This is the control a kill's page effects are measured against. It is not a
    /// second fixture — [`Case::boot`] asserts the whole window is dark unless a
    /// seed wrote it, so a booted case and its control differ in exactly the bytes
    /// [`Seed`] writes and in nothing else.
    #[must_use]
    pub(crate) fn boot_control(&self) -> SemanticMachine {
        Case {
            scan: Vec::new(),
            ..self.clone()
        }
        .boot()
    }

    pub(crate) fn boot(&self) -> SemanticMachine {
        let mut m = SemanticMachine::new();
        for addr in 0x2000..0x4000u16 {
            m.poke(addr, 0);
        }
        for addr in OLD_STATUS..=VEL + 1 {
            m.poke(addr, 0);
        }
        for addr in SHR_XPIX8..SHR_XPIX8 + SHR_FOOTPRINT {
            m.poke(addr, 0);
        }
        let mut seeded = [false; BOMB_SCAN_SLOTS];
        for seed in &self.scan {
            assert!(
                usize::from(seed.slot) < BOMB_SCAN_SLOTS,
                "scan slot {} is outside the eight the leg walks",
                seed.slot
            );
            seeded[usize::from(seed.slot)] = true;
            m.poke(seed.field(0), 0xff);
            m.poke(seed.field(1), seed.pixel);
            m.poke(seed.field(3), seed.row);
            m.poke(seed.twin_addr(), seed.twin);
        }
        for (slot, live) in seeded.iter().enumerate() {
            if *live {
                continue;
            }
            let slot = slot as u16;
            for offset in 0..SCAN_STRIDE {
                let addr = SHELL_WINDOW + slot * SCAN_STRIDE + offset;
                assert_eq!(
                    m.peek(addr),
                    0,
                    "shell window byte ${addr:04X}: the kill scan is not part of this \
                     frame's contract, and no record was seeded here"
                );
            }
            assert_eq!(
                m.peek(SCAN_TWIN + slot * SCAN_STRIDE),
                0,
                "the twin byte of scan slot {slot} must start dark: a zero there would \
                 hide a kill"
            );
        }
        for (addr, value) in &self.lit {
            m.poke(*addr, *value);
        }
        m.poke(RNG_LO, self.rng as u8);
        m.poke(RNG_HI, (self.rng >> 8) as u8);
        m.poke(PREV_SLOT, self.cursor);
        m.poke(GUN_TIMER, self.gun_timer);
        m.poke(SCORE_LO, self.score.lo);
        m.poke(SCORE_HI, self.score.hi);
        m.poke(SOUND_NUM, self.sound[0]);
        m.poke(SOUND_CTR, self.sound[1]);
        // Sentinels: the routine owns all three and must rewrite each of them.
        m.poke(BOMB_COUNT, 0x5a);
        m.poke(DRAW_ARM, 0x5a);
        m.poke(VIDEO_CONTACT, 0x5a);
        for (index, slot) in self.slots.iter().enumerate() {
            slot.write(&mut m, index as u16);
        }
        m
    }
}

/// The eight page bytes the sprite of `frame` covers at `(row, column)`: four
/// rows of two bytes each.
pub(crate) fn sprite_bytes(row: u8, col: u8, frame: u8) -> Vec<(u16, u8)> {
    let image = &BOMB_IMAGES[usize::from(frame)];
    (0..8)
        .map(|index| {
            let row_off = u8::try_from(index / 2).expect("four rows per sprite");
            let side = u8::try_from(index % 2).expect("two bytes per row");
            (
                hires_line(row.wrapping_add(row_off)) + u16::from(col) + u16::from(side),
                image[index],
            )
        })
        .collect()
}

/// The domain's mirror of the machine's `$42F5` window. The **ownership** of these
/// bytes stays unattributed (see [`ScanRecord`]): this reads the bytes the leg
/// reads, it does not claim to know whose records they are.
pub(crate) fn scan_window_from_machine(m: &SemanticMachine) -> BombScanWindow {
    BombScanWindow {
        slots: std::array::from_fn(|slot| {
            let i = slot as u16;
            let field = |offset: u16| m.peek(SHELL_WINDOW + i * SCAN_STRIDE + offset);
            ScanRecord {
                status: field(0),
                pixel: field(1),
                row: field(3),
                twin: m.peek(SCAN_TWIN + i * SCAN_STRIDE),
            }
        }),
    }
}

/// The window as the leg left it, byte for byte. Only two bytes can move: the
/// twin a kill zeroes, and nothing else — notably **not** the record's status,
/// which is why a later byte can match the same record again.
pub(crate) fn assert_window_matches(window: &BombScanWindow, m: &SemanticMachine, context: &str) {
    for (slot, record) in window.slots.iter().enumerate() {
        let i = slot as u16;
        let theirs = ScanRecord {
            status: m.peek(SHELL_WINDOW + i * SCAN_STRIDE),
            pixel: m.peek(SHELL_WINDOW + i * SCAN_STRIDE + 1),
            row: m.peek(SHELL_WINDOW + i * SCAN_STRIDE + 3),
            twin: m.peek(SCAN_TWIN + i * SCAN_STRIDE),
        };
        assert_eq!(record, &theirs, "{context}: scan slot {slot} record");
    }
}

/// The machine's shrapnel block as domain records.
fn machine_shrapnel(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| {
        let i = slot as u16;
        Shrapnel {
            x_pixel_x8: m.peek(SHR_XPIX8 + i),
            x_column: m.peek(SHR_XCOL + i),
            x_velocity: m.peek(SHR_XVEL + i),
            y: m.peek(SHR_Y + i),
            y_velocity: m.peek(SHR_YVEL + i),
            status: m.peek(SHR_STATUS + i),
            color: m.peek(SHR_COLOR + i),
            old_x_pixel_x8: m.peek(SHR_OLD_XPIX8 + i),
            old_x_column: m.peek(SHR_OLD_XCOL + i),
            old_y: m.peek(SHR_OLD_Y + i),
            old_status: m.peek(SHR_OLD_STATUS + i),
            old_color: m.peek(SHR_OLD_COLOR + i),
        }
    })
}

/// Run the machine's frame routine once and check it came back the way it should.
pub(crate) fn machine_frame(m: &mut SemanticMachine) {
    m.cpu.pc = FRAME_ENTRY;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.step();
    assert_eq!(
        m.cpu.pc, RETURN_STUB,
        "the routine did not return to its stub"
    );
    assert!(!m.cpu.crashed, "the routine crashed");
    assert!(!m.cpu.reset_pending, "the routine asked for a reset");
}

/// The domain's side of a frame, mirrored out of the machine's RAM.
pub(crate) struct DomainSide {
    page: Screen,
    bombs: [Bomb; BOMB_SLOTS],
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    cursor: u8,
    gun_timer: u8,
    score: Bcd16,
    sound: [u8; 2],
}

impl DomainSide {
    pub(crate) fn from_machine(m: &SemanticMachine) -> Self {
        DomainSide {
            page: Screen::from_page(
                &(0x2000..0x4000u16)
                    .map(|addr| m.peek(addr))
                    .collect::<Vec<_>>(),
            )
            .expect("a page-sized buffer"),
            bombs: std::array::from_fn(|slot| {
                let i = slot as u16;
                Bomb {
                    old_status: m.peek(OLD_STATUS + i),
                    old_x_lo: m.peek(OLD_FRAME + i),
                    old_x_hi: m.peek(OLD_COL + i),
                    old_y: m.peek(OLD_ROW + i),
                    status: m.peek(STATUS + i),
                    x_lo: m.peek(FRAME + i),
                    x_hi: m.peek(COL + i),
                    y: m.peek(ROW + i),
                    velocity_index: m.peek(VEL + i),
                }
            }),
            shrapnel: machine_shrapnel(m),
            rng: ((m.peek(RNG_HI) as u16) << 8) | u16::from(m.peek(RNG_LO)),
            cursor: m.peek(PREV_SLOT),
            gun_timer: m.peek(GUN_TIMER),
            score: Bcd16::new(m.peek(SCORE_LO), m.peek(SCORE_HI)),
            sound: [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
        }
    }

    /// 【P199e】Arm this side's page log **and open the frame's net window**, so the frame
    /// about to run can be asked where in its own write stream each RNG store landed.
    /// Paired with [`Self::rng_arrivals`], the two turn a routine-level fixture into a
    /// witness on the frame's axis, which until now only the whole-life rides could give.
    ///
    /// ★The two calls are one door on purpose. [`Screen::arm_page_change_log`] alone
    /// leaves [`Screen::frame_started`] false, and `note_byte_stored` returns on that
    /// gate — so an armed-but-unanchored session counts zero stores and every
    /// [`RngArrival::stores_before`](sabotage_domain::RngArrival) comes back `$0000`,
    /// which is exactly the reading that would lie about the frame's order. The door
    /// below is the close-anchor-begin shape [`crate::game::Game::tick_on`] lays.
    pub(crate) fn arm_page_log(&mut self) {
        self.page.arm_page_change_log();
        self.page.close_net_window();
        self.page.anchor_net();
        self.page.begin_frame();
    }

    /// 【P199e】How many HIRES stores this side's frame window has taken — the same
    /// currency [`sabotage_domain::Screen::frame_store_count`] and the machine's
    /// store census speak, so the far side of the chain can be compared as a total.
    pub(crate) fn page_store_count(&self) -> u64 {
        self.page.frame_store_count()
    }

    /// 【P199e】This side's frame store stream (page offsets, store order).
    pub(crate) fn page_store_stream(&self) -> &[u16] {
        self.page.frame_store_stream()
    }

    /// 【P199e】The arrivals this side's frame placed, in the order it placed them.
    pub(crate) fn rng_arrivals(&self) -> sabotage_domain::RngArrivals {
        self.page.rng_arrivals()
    }

    /// The kill-carrying frame: [`bomb_frame_with_screen_and_scan`] over the same
    /// borrowed state, plus the window the caller owns (mirrored out of `$42F5`
    /// with [`scan_window_from_machine`]).
    pub(crate) fn frame_with_scan(&mut self, window: &mut BombScanWindow) -> BombScanFrame {
        let Self {
            page,
            bombs,
            shrapnel,
            rng,
            cursor,
            gun_timer,
            score,
            sound,
        } = self;
        bomb_frame_with_screen_and_scan(
            page,
            bombs,
            window,
            &mut BombFrameWorld {
                shrapnel,
                rng,
                shrapnel_cursor: cursor,
                exploding_gun_counter: gun_timer,
                score,
                sound,
            },
        )
    }

    /// One domain frame — [`bomb_frame_with_screen`] over borrowed state.
    pub(crate) fn frame(&mut self) -> BombScreenFrame {
        let Self {
            page,
            bombs,
            shrapnel,
            rng,
            cursor,
            gun_timer,
            // No kill, so nothing reaches the score or the sound pair: that is the
            // plain entry's whole difference from the scanning one.
            ..
        } = self;
        bomb_frame_with_screen(
            page,
            bombs,
            &mut BombDetonationWorld {
                shrapnel,
                rng,
                shrapnel_cursor: cursor,
                exploding_gun_counter: gun_timer,
            },
        )
    }

    /// Every byte the machine's frame can leave behind, compared.
    pub(crate) fn assert_matches(&self, m: &SemanticMachine, context: &str) {
        self.assert_matches_beyond(m, &[], context);
    }

    /// The same comparison with `writer_debris` excused from the **page** only.
    ///
    /// The hatch for a writer the domain does not own yet, and — since P74e — the
    /// only way to hold it open is to name the addresses, which the caller must
    /// measure on the machine rather than list by hand (P74d-2 used it for the 13
    /// bytes a kill leaves; P74e identified that writer as the scoreboard and
    /// [`Self::assert_matches`] took its place in every kill case). Nothing else is
    /// ever excused: the two bomb records, the shrapnel block, the RNG, the scan
    /// cursor, `$42E8`, the score and the sound pair are compared in full, and an
    /// empty `writer_debris` makes this [`Self::assert_matches`].
    ///
    /// If a future case reaches for this, the first question is whether the writer is
    /// really unmodelled: P74d-2 reached for it on a guess about the shrapnel pass and
    /// the guess was wrong.
    pub(crate) fn assert_matches_beyond(
        &self,
        m: &SemanticMachine,
        writer_debris: &[u16],
        context: &str,
    ) {
        let machine_page: Vec<u8> = (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect();
        assert_eq!(machine_page.len(), HIRES_PAGE_SIZE);
        for (index, (theirs, mine)) in machine_page.iter().zip(self.page.page()).enumerate() {
            let addr = u16::try_from(index + 0x2000).expect("the page lives below $4000");
            if mine == theirs || writer_debris.contains(&addr) {
                continue;
            }
            panic!(
                "{context}: page offset ${index:04X} (address ${addr:04X}): the domain left                  ${mine:02X}, the machine has ${theirs:02X}, and ${addr:04X} is not in the                  delta the machine attributes to that writer"
            );
        }
        for (slot, bomb) in self.bombs.iter().enumerate() {
            let i = slot as u16;
            let machine = Bomb {
                old_status: m.peek(OLD_STATUS + i),
                old_x_lo: m.peek(OLD_FRAME + i),
                old_x_hi: m.peek(OLD_COL + i),
                old_y: m.peek(OLD_ROW + i),
                status: m.peek(STATUS + i),
                x_lo: m.peek(FRAME + i),
                x_hi: m.peek(COL + i),
                y: m.peek(ROW + i),
                velocity_index: m.peek(VEL + i),
            };
            assert_eq!(bomb, &machine, "{context}: slot {slot} record");
        }
        assert_eq!(
            self.shrapnel.as_slice(),
            machine_shrapnel(m).as_slice(),
            "{context}: the shrapnel block"
        );
        assert_eq!(
            self.rng,
            ((m.peek(RNG_HI) as u16) << 8) | u16::from(m.peek(RNG_LO)),
            "{context}: the burst's RNG"
        );
        assert_eq!(
            self.cursor,
            m.peek(PREV_SLOT),
            "{context}: the shrapnel scan cursor"
        );
        assert_eq!(
            self.gun_timer,
            m.peek(GUN_TIMER),
            "{context}: the gun-destroy timer"
        );
        assert_eq!(
            (self.score.lo, self.score.hi),
            (m.peek(SCORE_LO), m.peek(SCORE_HI)),
            "{context}: the score the kill tail adds +$19 to"
        );
        assert_eq!(
            self.sound,
            [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
            "{context}: the sound pair the kill tail parks"
        );
        assert_eq!(
            self.shrapnel.as_slice(),
            machine_shrapnel(m).as_slice(),
            "{context}: the shrapnel block"
        );
    }

    /// Two domain sides that must agree — the witness that handing the frame a
    /// window it never hits changes nothing.
    pub(crate) fn assert_domain_sides_match(a: &DomainSide, b: &DomainSide, context: &str) {
        assert_eq!(
            a.page.page(),
            b.page.page(),
            "{context}: the two domain frames left different pages"
        );
        assert_eq!(a.bombs, b.bombs, "{context}: the bomb records");
        assert_eq!(a.shrapnel, b.shrapnel, "{context}: the shrapnel block");
        assert_eq!(a.rng, b.rng, "{context}: the RNG");
        assert_eq!(a.cursor, b.cursor, "{context}: the shrapnel scan cursor");
        assert_eq!(a.gun_timer, b.gun_timer, "{context}: $42E8");
        assert_eq!(a.score, b.score, "{context}: the score");
        assert_eq!(a.sound, b.sound, "{context}: the sound pair");
    }

    /// `$6CD7` and `$7F` as the frame left them, both of which the domain
    /// reproduces without a page: the count is the tick's `active_bomb_count`,
    /// and the latch must be back to rest.
    pub(crate) fn assert_count_and_latch(
        &self,
        m: &SemanticMachine,
        active_count: u8,
        context: &str,
    ) {
        assert_eq!(
            u16::from(active_count),
            u16::from(m.peek(BOMB_COUNT)),
            "{context}: $6CD7"
        );
        assert_eq!(
            m.peek(DRAW_ARM),
            0,
            "{context}: $7F never came back to rest"
        );
    }
}

#[test]
fn one_machine_frame_is_the_domains_page_carrying_bomb_frame() {
    // Six shapes of one frame, each chosen against a claim of the split:
    let cases: Vec<(&str, Case)> = vec![
        ("both slots idle", Case::new([Slot::IDLE, Slot::IDLE])),
        (
            "one fresh record draws",
            Case::new([Slot::fresh(Triple::new(100, 20, 2)), Slot::IDLE]),
        ),
        (
            "both live, neighbours: slot 1 erases and draws on slot 0's columns",
            Case::new([
                Slot::established(Triple::new(99, 20, 1), Triple::new(100, 20, 2)),
                Slot::established(Triple::new(99, 21, 3), Triple::new(100, 21, 4)),
            ]),
        ),
        (
            "a retired record's owed erase, and a live neighbour drawing over it",
            Case::new([
                Slot::retiring(Triple::new(120, 20, 1)),
                Slot::fresh(Triple::new(120, 20, 2)),
            ])
            .lit(sprite_bytes(120, 20, 1)),
        ),
        (
            "contact band: a lit pixel under the pre-motion sprite detonates",
            Case::new([Slot::fresh(Triple::new(0x9c, 20, 2)), Slot::IDLE])
                .lit(vec![(hires_line(0x9d) + 21, 0x11)]),
        ),
        (
            "gun floor: the positional leg detonates with a dark page",
            Case::new([Slot::fresh(Triple::new(0xab, 20, 2)), Slot::IDLE]),
        ),
    ];
    for (context, case) in cases {
        let mut m = case.boot();
        let mut domain = DomainSide::from_machine(&m);
        let frame = domain.frame();
        machine_frame(&mut m);
        domain.assert_matches(&m, context);
        domain.assert_count_and_latch(&m, frame.active_count, context);
        // `$81` at frame end is the last slot's own answer: the loop clears the
        // byte at the top of every iteration (`$69DF`/`$69E1`), so the only flag
        // that can survive the frame is the one the final slot's draw raised. That
        // single RAM byte is the machine's half of the domain's per-slot array,
        // and the cases where slot 1 sits idle while slot 0 contacts are what
        // prove the flag is slot-scoped rather than frame-wide.
        assert_eq!(
            m.peek(VIDEO_CONTACT) != 0,
            frame.video_contact[BOMB_SLOTS - 1],
            "{context}: $81 at frame end must be the last slot's flag"
        );
    }
}

#[test]
fn four_frames_keep_the_two_pages_identical_as_the_bomb_falls() {
    // The page as evolving state: the same page object through four frames on
    // both sides, so each frame's erase pass reads what the previous frame's draw
    // pass left. This is what no single-frame test can show — a domain that drew
    // the right bytes once could still lose them, or leave a ghost.
    let mut m = Case::new([
        Slot::fresh(Triple::new(60, 30, 0)),
        Slot::retiring(Triple::new(61, 31, 6)),
    ])
    .lit(sprite_bytes(61, 31, 6))
    .boot();
    let mut domain = DomainSide::from_machine(&m);
    for frame_index in 1..=4 {
        let context = format!("frame {frame_index}");
        domain.frame();
        machine_frame(&mut m);
        domain.assert_matches(&m, &context);
    }
    // Both sides still see the second slot's owed sprite gone and the falling
    // bomb's sprite present: the page is not dark, and not smeared.
    assert!(domain.page.page().iter().any(|byte| *byte != 0));
}

#[test]
fn the_contact_band_needs_a_page_to_detonate() {
    // The same snapshot twice: through the page-less tick the bomb falls past the
    // contact band untouched; through tick_with_screen a lit pixel under its
    // sprite detonates it. That difference is the divergence the page entry
    // closes, and it is the reason the flag stopped being an input.
    let mut snapshot = DomainSnapshot::default();
    snapshot.bombs[0] = Bomb {
        status: 1,
        x_hi: 20,
        x_lo: 2,
        y: 0x9c,
        ..Bomb::default()
    };
    let mut pageless = snapshot.clone();
    tick(&mut pageless, GunInput::default());
    assert_eq!(
        pageless.bombs[0].status, 1,
        "the page-less tick detonated on nothing"
    );
    assert_eq!(
        pageless.exploding_gun_counter, 0,
        "the page-less tick armed the gun timer"
    );
    assert!(
        pageless.shrapnel.iter().all(|bit| bit.status == 0),
        "the page-less tick spawned debris"
    );

    let mut page = Screen::new();
    for (addr, _) in sprite_bytes(0x9c, 20, 2) {
        // A shell pixel in the middle of where the bomb is about to be drawn.
        page_xor(&mut page, addr);
    }
    tick_with_screen(
        &mut snapshot,
        &mut PageFrame::no_fliers(&mut page),
        GunInput::default(),
    );
    assert_eq!(
        snapshot.bombs[0].status, 0,
        "a bomb drawn over lit pixels did not detonate"
    );
    // The tail arms `$42E8` with `$FF` and the same frame's gun-timer tail is the
    // reader: `$FF` is the explode edge, so the gun blows, the timer reloads `$64`
    // and the trailing DEC leaves `$63`. Seeing `$63` rather than `$FF` is the
    // frame model doing what the machine does — the flag is not just computed, it
    // is consumed inside the same frame.
    assert_eq!(
        snapshot.exploding_gun_counter, 0x63,
        "the detonation's $FF edge did not run the frame's gun-timer tail"
    );
    assert!(
        snapshot.shrapnel.iter().any(|bit| bit.status != 0),
        "the detonation spawned no debris"
    );
}

/// Light one page byte through the page's own merge, so the test never pokes
/// `Screen` internals.
fn page_xor(page: &mut Screen, addr: u16) {
    page.xor_draw(addr, &[0x11]);
}

#[test]
fn a_scratch_page_invents_contacts_a_persisted_page_does_not() {
    // Frame two of the same fall, run two ways. Held across frames, the page lets
    // the erase pass remove last frame's sprite and the draw pass finds dark
    // pixels; rebuilt dark each frame, the erase pass *writes* that sprite onto
    // dark pixels and the draw pass then reports contact on the overlap.
    let fresh_at = |row: u8, frame: u8| Bomb {
        status: 1,
        old_status: 0,
        x_hi: 20,
        x_lo: frame,
        y: row,
        ..Bomb::default()
    };
    let fallen_to = |row: u8, frame: u8| Bomb {
        old_status: 1,
        old_x_hi: 20,
        old_x_lo: frame - 1,
        old_y: row - 1,
        ..fresh_at(row, frame)
    };
    let mut held = Screen::new();
    let dropped = fresh_at(80, 2);
    let first = {
        let mut world = BombDetonationWorld {
            shrapnel: &mut [Shrapnel::default(); SHRAPNEL_SLOTS],
            rng: &mut 0u16,
            shrapnel_cursor: &mut 0u8,
            exploding_gun_counter: &mut 0u8,
        };
        bomb_frame_with_screen(&mut held, &mut [dropped, Bomb::default()], &mut world)
    };
    assert_eq!(
        first.video_contact,
        [false, false],
        "a fresh bomb drawn on a dark page contacted"
    );
    let record = fallen_to(81, 3);
    let second = {
        let mut world = BombDetonationWorld {
            shrapnel: &mut [Shrapnel::default(); SHRAPNEL_SLOTS],
            rng: &mut 0u16,
            shrapnel_cursor: &mut 0u8,
            exploding_gun_counter: &mut 0u8,
        };
        bomb_frame_with_screen(&mut held, &mut [record, Bomb::default()], &mut world)
    };
    assert_eq!(
        second.video_contact,
        [false, false],
        "the persisted page reported a contact the machine cannot see"
    );

    let mut scratch = Screen::new();
    let invented = {
        let mut world = BombDetonationWorld {
            shrapnel: &mut [Shrapnel::default(); SHRAPNEL_SLOTS],
            rng: &mut 0u16,
            shrapnel_cursor: &mut 0u8,
            exploding_gun_counter: &mut 0u8,
        };
        bomb_frame_with_screen(&mut scratch, &mut [record, Bomb::default()], &mut world)
    };
    assert_eq!(
        invented.video_contact,
        [true, false],
        "a scratch page was expected to invent a contact — if this now reads false the \
         trap has moved, and the page-as-state claim needs a new witness"
    );
}

#[test]
fn a_fall_through_the_tick_leaves_the_page_exactly_as_it_found_it() {
    // The page-carrying tick end to end: nothing but the bomb changes the page,
    // each frame shows the sprite at the row the record stands at, and after the
    // detonation the owed erase takes it away again — no ghost, no smear.
    //
    // The paddle seed is part of that claim, not decoration: with the all-zero
    // default the `$41A1` move detection treats the very first reading (`$34` for a
    // `paddle_count` of `0`) as a real move, so the turret turns from angle `0` and
    // the `redraw_gun` (`$4624`) the frame now runs paints the barrel's 48 bytes
    // beside the bomb (56 lit bytes from frame 2 on, which is what this assertion
    // caught when P77c wired the pass in). Reading its own previous value and the
    // sel flag set is the same neutral paddle state the `clock` gun tests seed.
    let mut snapshot = DomainSnapshot {
        paddle_prev: [0x34, 0x34],
        paddle_sel_flag: 1,
        ..DomainSnapshot::default()
    };
    snapshot.bombs[0] = Bomb {
        status: 1,
        x_hi: 20,
        x_lo: 0,
        y: 150,
        ..Bomb::default()
    };
    let mut page = Screen::new();
    let mut frames = 0;
    while snapshot.bombs[0].status != 0 {
        frames += 1;
        assert!(frames < 80, "the bomb never reached the gun floor");
        tick_with_screen(
            &mut snapshot,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        // The sprite the draw pass just merged sits at the pre-motion triple,
        // which is the record's own `old_*` mirror once the motion step has run
        // (`update_bombs` mirrors `x_hi`, `x_lo` and `y` before integrating).
        let bomb = snapshot.bombs[0];
        assert_ne!(
            bomb.old_status, 0,
            "frame {frames}: a live record at frame start must have mirrored its status"
        );
        let drawn = Triple::new(bomb.old_y, bomb.old_x_hi, bomb.old_x_lo);
        let expected: Vec<(usize, u8)> = sprite_bytes(drawn.row, drawn.col, drawn.frame)
            .into_iter()
            .map(|(addr, value)| (usize::from(addr) - 0x2000, value))
            .collect();
        // There is only one bomb, so anything lit outside this sprite is a ghost —
        // with one legitimate exception, which P77g created. The `$52EE` legs now
        // run inside the frame, so on the frame the tail places its fragments the
        // page carries them too, in that same frame. The exception is stated as a
        // geometry, not as a free list: a byte is forgiven only where a live
        // fragment's own 5x2 frame can reach, with the row addresses taken
        // through the machine's unclamped law (`$5439`/`$543E` index the line
        // tables with a row byte that is never checked, and the rows whose
        // address leaves `$2000-$3FFF` merge nowhere the page can see).
        let actual: Vec<(usize, u8)> = page
            .page()
            .iter()
            .enumerate()
            .filter_map(|(index, byte)| (*byte != 0).then_some((index, *byte)))
            .collect();
        let sprite_window: std::collections::BTreeSet<usize> =
            expected.iter().map(|(index, _)| *index).collect();
        let mut fragment_window: std::collections::BTreeSet<usize> =
            std::collections::BTreeSet::new();
        for slot in &snapshot.shrapnel {
            // Both legs, because both run in the frame: the live record draws at
            // `(y, x_column)` and whatever the slot's `old_*` mirror holds gets
            // erased at `(old_y, old_x_column)` — which is where the three bytes
            // this fixture first tripped on actually sit.
            for (status, row, col) in [
                (slot.status, slot.y, slot.x_column),
                (slot.old_status, slot.old_y, slot.old_x_column),
            ] {
                if status == 0 {
                    continue;
                }
                for row_off in 0..5u8 {
                    let line = sabotage_domain::line_address_raw(row.wrapping_add(row_off));
                    for side in 0..2u16 {
                        let addr = line.wrapping_add(u16::from(col) + side);
                        if sabotage_domain::is_hires_address(addr) {
                            fragment_window
                                .insert(usize::from(addr) - usize::from(HIRES_PAGE_BASE));
                        }
                    }
                }
            }
        }
        for (index, byte) in &actual {
            assert!(
                sprite_window.contains(index) || fragment_window.contains(index),
                "frame {frames}: byte ${index:04X} = {byte:#04X} is neither the bomb's sprite nor                  inside a live fragment's frame",
            );
        }
        for (index, value) in expected {
            assert_eq!(page.page()[index], value, "frame {frames}: sprite byte");
        }
    }
    // The detonation frame retired the bomb, and the fragments its tail placed are
    // alive on the page. Run until the field is empty — a retired record is one
    // whose `status` *and* `old_status` are both clear, which is the domain's own
    // statement that its erase debt is paid — and then two frames more, so a debt
    // that is never collected cannot hide behind the loop condition.
    //
    // From P77g this frame is no longer only the bomb's: a fragment that smears or
    // ghosts also fails here, because the page is asked to be dark with the whole
    // fragment family having lived and died on it.
    let mut settle = 0;
    while settle < 240
        && snapshot
            .shrapnel
            .iter()
            .any(|slot| slot.status | slot.old_status != 0)
    {
        tick_with_screen(
            &mut snapshot,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
        settle += 1;
    }
    assert!(settle < 240, "the fragment family never settled");
    for _ in 0..2 {
        tick_with_screen(
            &mut snapshot,
            &mut PageFrame::no_fliers(&mut page),
            GunInput::default(),
        );
    }
    let residue: Vec<(usize, u8)> = page
        .page()
        .iter()
        .enumerate()
        .filter_map(|(index, byte)| (*byte != 0).then_some((index, *byte)))
        .collect();
    // P77h changes what "dark" means at the end of this fixture. The explode edge
    // paints the turret pedestal (`$6C0E` finds `$6C5B` clear on a fresh board, so
    // `draw_gun_base $6C31` runs), and nothing in this scenario ever draws it a
    // second time — so the pedestal is expected to **stand**: its 18 bytes, the
    // masks in store order, on rows 169-174 columns 18-20 and nowhere else. Every
    // other byte still has to have been erased by the record that drew it.
    let mut pedestal: Vec<(usize, u8)> = Vec::new();
    for row in 0..GUN_BASE_ROWS {
        for (column, &mask) in GUN_BASE_MASKS.iter().enumerate() {
            let addr = hires_line(GUN_BASE_FIRST_ROW + row as u8)
                + u16::from(GUN_BASE_FIRST_COLUMN + column as u8);
            pedestal.push((usize::from(addr) - usize::from(HIRES_PAGE_BASE), mask));
        }
    }
    assert_eq!(
        residue, pedestal,
        "a retired bomb or fragment left its sprite on the page (the pedestal is the          only residue this fixture may end with)"
    );
}

/// P74f: a **detonation** retires a record the way a kill does — the sprite it merged
/// this frame is owed to the next frame's erase pass, and the debt is paid once.
///
/// No scan window and no score here, so this separates the lifecycle from the kill
/// path: owing an erase is what leaving the stage costs, however you leave it. Three
/// frames of one page object per side, with the fragment block, `$42E8`, the RNG and
/// the whole 8 KiB page compared every frame and nothing excused.
///
/// The fixture pre-lights both footprints with the sprite's own bytes, because that is
/// the cheapest way to give the draw pass a contact (the detonation needs one, per
/// [`the_contact_band_needs_a_page_to_detonate`]) — and pre-lighting means each merge
/// **cancels** what was there. So the page this fall leaves is dark, and frame 2's
/// erase pass, being XOR, writes the owed sprite back. Both sides agree byte for byte
/// either way; what is asserted is which addresses move in which frame.
#[test]
fn a_detonated_bomb_owes_next_frames_erase_and_pays_it_once() {
    // Standing one row above the drawn row, whose pixels the draw pass will hit.
    const STANDING: Triple = Triple::new(0x9b, 20, 0);
    const DETONATING: Triple = Triple::new(0x9c, 20, 0);
    let standing_bytes = sprite_bytes(STANDING.row, STANDING.col, STANDING.frame);
    let drawn_bytes = sprite_bytes(DETONATING.row, DETONATING.col, DETONATING.frame);
    let mut lit = standing_bytes.clone();
    lit.extend(drawn_bytes.clone());
    let mut m = Case::new([Slot::established(STANDING, DETONATING), Slot::IDLE])
        .lit(lit)
        .boot();
    let mut domain = DomainSide::from_machine(&m);
    let page_of =
        |m: &SemanticMachine| -> Vec<u8> { (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect() };
    let moved = |before: &[u8], m: &SemanticMachine| -> Vec<u16> {
        (0x2000..0x4000u16)
            .filter(|addr| m.peek(*addr) != before[usize::from(*addr - 0x2000)])
            .collect()
    };
    let addresses = |bytes: &[(u16, u8)]| -> Vec<u16> {
        let mut addrs: Vec<u16> = bytes.iter().map(|(addr, _)| *addr).collect();
        addrs.sort_unstable();
        addrs
    };
    // Frame 1 — erase what stood, merge over the lit pixels (the contact), move,
    // detonate.
    let first = domain.frame();
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 1 (the detonation)");
    assert_eq!(
        first.active_count, 1,
        "the frame counts the bomb it started with"
    );
    assert_eq!(m.peek(STATUS), 0, "a bomb drawn over lit pixels detonates");
    assert_ne!(
        m.peek(GUN_TIMER),
        0,
        "and the tail armed the gun-destroy timer"
    );
    // No address set for this frame: the two footprints overlap by three rows, so at
    // an address the erase pass clears and the draw pass re-lights to the same byte
    // the frame is a net zero. Which bytes those are is byte-by-byte arithmetic the
    // whole-page compare above already checks; the sets worth naming are the two
    // frames below, where the page work is one sprite and then nothing.
    // The motion step mirrored the drawn position, so this read is the address the
    // next frame's erase pass will walk.
    let owed = sprite_bytes(m.peek(OLD_ROW), m.peek(OLD_COL), m.peek(OLD_FRAME));
    assert_eq!(
        owed, drawn_bytes,
        "the debt is the sprite this frame merged"
    );
    let before = page_of(&m);

    // Frame 2 — the debt comes due, and it is the frame's only page work.
    let second = domain.frame();
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 2 (the owed erase)");
    assert_eq!(
        second.active_count, 0,
        "a retired record is not counted twice"
    );
    assert_eq!(
        moved(&before, &m),
        addresses(&owed),
        "frame 2 moved exactly the owed sprite"
    );

    // Frame 3 — settled: a record still sitting in RAM owes nothing further.
    let before = page_of(&m);
    domain.frame();
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 3 (the debt is settled)");
    assert!(
        moved(&before, &m).is_empty(),
        "the erase pass paid the same debt a second time"
    );
    // Frame 4 — and it stays settled. What the bytes actually *hold* is not asserted:
    // the two footprints overlap by three rows, so a byte can be merged twice, erased
    // twice and land anywhere; the whole-page compare pins that on both sides, and
    // what this test is about is which frame moves which address.
    let before = page_of(&m);
    domain.frame();
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 4 (still settled)");
    assert!(
        moved(&before, &m).is_empty(),
        "a record four frames dead still touches the page"
    );
}
