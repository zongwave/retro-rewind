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
//! What stays out, as before: the leg's shell-collision scan (`$6AE2` onwards,
//! the `$42F5` window) — every case here asserts that window empty; and every
//! other screen writer the machine has (gun, shells, shrapnel, paras, fliers,
//! score), so a page advanced by the domain carries bombs only. The domain-side
//! `clock` tests cover the same ground from the tick's side.

use crate::SemanticMachine;
use sabotage_domain::rules::BOMB_IMAGES;
use sabotage_domain::{
    bomb_frame_with_screen, hires_line, tick, tick_with_screen, Bomb, BombDetonationWorld,
    BombScreenFrame, DomainSnapshot, GunInput, Screen, Shrapnel, BOMB_SLOTS, HIRES_PAGE_SIZE,
    SHRAPNEL_SLOTS,
};

/// The whole `$69D6-$6A86` routine as the backend exports it: one step, one
/// frame, including both sprite passes (the arm issues `jsr $6A87` itself).
const FRAME_ENTRY: u16 = 0x69d6;
/// Where the routine's `rts` lands: `Cpu::pull` increments `sp` before reading,
/// so with `sp = $FD` the caller frame sits at `$01FE`/`$01FF`, and `rts` returns
/// to the pulled value plus one.
const RETURN_STUB: u16 = 0x0300;
const PULLED_RETURN: u16 = RETURN_STUB - 1;

/// `$6B49 + slot`: the nine parallel two-byte-per-slot fields. Stepping by 4
/// across nine fields would write `$6B5B`/`$6B5C` — the first two `BOMB_DX`
/// entries — and silently change how far a bomb falls.
const OLD_STATUS: u16 = 0x6b49;
const OLD_FRAME: u16 = 0x6b4b;
const OLD_COL: u16 = 0x6b4d;
const OLD_ROW: u16 = 0x6b4f;
const STATUS: u16 = 0x6b51;
const FRAME: u16 = 0x6b53;
const COL: u16 = 0x6b55;
const ROW: u16 = 0x6b57;
const VEL: u16 = 0x6b59;
/// `$81` (video contact), `$7F` (draw-pass latch), `$6CD7` (live count),
/// `$42E8` (gun-destroy timer).
const VIDEO_CONTACT: u16 = 0x0081;
const DRAW_ARM: u16 = 0x007f;
const BOMB_COUNT: u16 = 0x6cd7;
const GUN_TIMER: u16 = 0x42e8;
/// The shell window the merge leg scans for a kill: empty in every case, so no
/// case can retire a bomb through the collision scan by accident.
const SHELL_WINDOW: u16 = 0x42f5;
const SHELL_WINDOW_LEN: u16 = 0x28;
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
struct Slot {
    old_status: u8,
    old: Triple,
    status: u8,
    pending: Triple,
    vel: u8,
}

/// `(row, column, sprite frame)` — the triple the merge leg draws a sprite from.
#[derive(Clone, Copy, Debug)]
struct Triple {
    row: u8,
    col: u8,
    frame: u8,
}

impl Triple {
    const fn new(row: u8, col: u8, frame: u8) -> Self {
        Triple { row, col, frame }
    }
}

impl Slot {
    /// Nothing drawn last frame, nothing to move: the loop reads the status,
    /// clears `$81` and moves on (`$69E3 beq`, `$69FF beq $6A7E`).
    const IDLE: Slot = Slot {
        old_status: 0,
        old: Triple::new(0, 0, 0),
        status: 0,
        pending: Triple::new(0, 0, 0),
        vel: 0,
    };

    /// Just dropped: nothing to erase, one sprite to draw.
    const fn fresh(pending: Triple) -> Slot {
        Slot {
            old_status: 0,
            old: Triple::new(0, 0, 0),
            status: 1,
            pending,
            vel: 0,
        }
    }

    /// Already falling: drawn at `old` last frame, standing at `pending` now.
    const fn established(old: Triple, pending: Triple) -> Slot {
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
    const fn retiring(old: Triple) -> Slot {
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
struct Case {
    slots: [Slot; BOMB_SLOTS],
    /// `(address, value)` page bytes to light before the frame.
    lit: Vec<(u16, u8)>,
    rng: u16,
    cursor: u8,
    gun_timer: u8,
}

impl Case {
    fn new(slots: [Slot; BOMB_SLOTS]) -> Self {
        Case {
            slots,
            lit: Vec::new(),
            rng: 0x1234,
            cursor: 0,
            gun_timer: 0,
        }
    }

    fn lit(mut self, bytes: Vec<(u16, u8)>) -> Self {
        self.lit = bytes;
        self
    }

    fn boot(self) -> SemanticMachine {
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
        for offset in 0..SHELL_WINDOW_LEN {
            assert_eq!(
                m.peek(SHELL_WINDOW + offset),
                0,
                "shell window byte {offset}: the kill scan is not part of this frame's contract"
            );
        }
        for (addr, value) in &self.lit {
            m.poke(*addr, *value);
        }
        m.poke(RNG_LO, self.rng as u8);
        m.poke(RNG_HI, (self.rng >> 8) as u8);
        m.poke(PREV_SLOT, self.cursor);
        m.poke(GUN_TIMER, self.gun_timer);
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
fn sprite_bytes(row: u8, col: u8, frame: u8) -> Vec<(u16, u8)> {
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
fn machine_frame(m: &mut SemanticMachine) {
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
struct DomainSide {
    page: Screen,
    bombs: [Bomb; BOMB_SLOTS],
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    cursor: u8,
    gun_timer: u8,
}

impl DomainSide {
    fn from_machine(m: &SemanticMachine) -> Self {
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
        }
    }

    /// One domain frame — [`bomb_frame_with_screen`] over borrowed state.
    fn frame(&mut self) -> BombScreenFrame {
        let Self {
            page,
            bombs,
            shrapnel,
            rng,
            cursor,
            gun_timer,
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
    fn assert_matches(&self, m: &SemanticMachine, context: &str) {
        let machine_page: Vec<u8> = (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect();
        assert_eq!(machine_page.len(), HIRES_PAGE_SIZE);
        for (index, (theirs, mine)) in machine_page.iter().zip(self.page.page()).enumerate() {
            assert_eq!(
                mine,
                theirs,
                "{context}: page offset ${index:04X} (address ${:04X})",
                index + 0x2000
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
            self.shrapnel.as_slice(),
            machine_shrapnel(m).as_slice(),
            "{context}: the shrapnel block"
        );
    }

    /// `$6CD7` and `$7F` as the frame left them, both of which the domain
    /// reproduces without a page: the count is the tick's `active_bomb_count`,
    /// and the latch must be back to rest.
    fn assert_count_and_latch(&self, m: &SemanticMachine, frame: BombScreenFrame, context: &str) {
        assert_eq!(
            u16::from(frame.active_count),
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
        domain.assert_count_and_latch(&m, frame, context);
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
    tick_with_screen(&mut snapshot, &mut page, GunInput::default());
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
    let mut snapshot = DomainSnapshot::default();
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
        tick_with_screen(&mut snapshot, &mut page, GunInput::default());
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
        // There is only one bomb, so anything lit outside this sprite is a ghost.
        let actual: Vec<(usize, u8)> = page
            .page()
            .iter()
            .enumerate()
            .filter_map(|(index, byte)| (*byte != 0).then_some((index, *byte)))
            .collect();
        assert_eq!(
            actual.len(),
            expected.len(),
            "frame {frames}: the page carries {} bytes, the sprite is {}",
            actual.len(),
            expected.len()
        );
        for (index, value) in expected {
            assert_eq!(page.page()[index], value, "frame {frames}: sprite byte");
        }
    }
    // The detonation frame retired the record; one more frame runs its erase.
    tick_with_screen(&mut snapshot, &mut page, GunInput::default());
    assert!(
        page.page().iter().all(|byte| *byte == 0),
        "a retired bomb left its sprite on the page"
    );
}
