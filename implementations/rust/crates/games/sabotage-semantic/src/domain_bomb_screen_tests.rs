//! P74b: the bomb frame routine's two sprite passes (`$69E3-$6A11`) — where the
//! `$81` flag that [`sabotage_domain::bomb_detonation_step`] has always demanded
//! as an unexplained input actually comes from.
//!
//! P74a pinned the merge leg itself: which bytes one call writes and what its
//! contact question asks. What was still missing is the **caller**, and with it
//! the answer to a question the domain had been filing as a divergence for five
//! batches: `bomb_detonation_step` takes `video_contact: [bool; BOMB_SLOTS]`, and
//! its doc said plainly that the tick supplies `[false; BOMB_SLOTS]` because
//! nothing in the domain can compute it. This module pins the leg that computes
//! it, and lands it as [`sabotage_domain::bomb_sprite_passes`]:
//!
//! - `$69DF lda #$00` / `$69E1 sta $81` clears the flag **per slot**, inside the
//!   `$6A7E`/`$6A83` loop — the two slots share one page but not one flag;
//! - a record with `old_status != 0` erases at the **`old_*` triple** with the
//!   latch `$7F` clear, so that pass can report contact yet never raises `$81`
//!   (`$6AD4 lda $7F / beq $6B1C`);
//! - `$6A01 inc $7F` arms the latch and the second call merges the **pending**
//!   triple, which `$6A03`/`$6A08`/`$6A0B` read *before* `$6A17-$6A5E` integrates
//!   the motion — so the contact that can detonate a bomb is the contact at the
//!   position it was drawn at, one frame behind the record;
//! - the answer is observable at `$6A12`, the first instruction after the draw,
//!   before `$6A15 dec $7F` and long before `$6A65 ldy $81` (which the routine
//!   only reaches once the post-motion `y` passes `$9B`);
//! - slot 0's bytes are already in the page when slot 1 merges, so a slot can
//!   raise the flag on pixels its neighbour drew (and, since both passes XOR, a
//!   slot can also erase its neighbour's work and contact that way).
//!
//! # How this is run
//!
//! The per-slot ritual is entered at **`$69DD`**, not `$69D6`: the backend owns
//! `$69D6` as the fused `update_bombs` routine, while `$69DD` is plain
//! instruction stream — and the two `jsr $6A87` calls inside it are the fused
//! `draw_bomb` arm, so one [`SemanticMachine::step`] runs a whole pass and
//! returns pc to `$69F7`/`$6A12`. The leg's own `rts` at `$6A86` needs a caller
//! frame, so every case pushes the same `jsr` stub P74a had to: `Cpu::pull`
//! increments `sp` **before** reading, so with `sp = $FD` the frame sits at
//! `$01FE`/`$01FF`.
//!
//! What stays out: the leg's shell-collision scan (`$6AE2` onwards) is P74a's and
//! is deliberately not re-pinned here — every case below runs with the `$42F5`
//! window empty, asserted rather than assumed; the shrapnel a detonation spawns
//! is P70b's; and no case claims the tick now consults a page. It does not:
//! `clock::tick` still has no screen model, so the divergence moves from "the
//! domain cannot compute this input" to "the tick does not carry a page".

use crate::SemanticMachine;
use sabotage_domain::rules::{BOMB_IMAGES, BOMB_ROW_OFFSETS};
use sabotage_domain::{
    bomb_detonation_step, bomb_sprite_passes, hires_line, update_bombs, Bomb, BombDetonationWorld,
    Screen, Shrapnel, BOMB_SLOTS, SHRAPNEL_SLOTS,
};

/// Per-slot entry: past the fused `update_bombs` arm at `$69D6`, so the ritual
/// runs one instruction at a time and its `jsr $6A87` calls run one step each.
const SLOT_ENTRY: u16 = 0x69dd;
/// `inc $6cd7` — the first instruction after the draw pass, where this slot's
/// `$81` can be read before anything else touches it.
const FLAG_READ: u16 = 0x6a12;
/// `lda $6b49,X` — the instruction right after `$69e1 sta $81`, where the
/// per-slot clear is observable.
const AFTER_CLEAR: u16 = 0x69e3;
/// Where the routine's `rts` is sent: a stub `jsr` would have produced.
const RETURN_STUB: u16 = 0x0300;
/// Value the `rts` pulls before its `pc + 1`.
const PULLED_RETURN: u16 = RETURN_STUB - 1;

/// One call of the merge leg, as `$69F4`/`$6A0F` issue it.
const MERGE_ENTRY: u16 = 0x6a87;

/// `$6B49 + slot`: the nine parallel one-byte-per-slot fields.
const OLD_STATUS: u16 = 0x6b49;
const OLD_FRAME: u16 = 0x6b4b;
const OLD_COL: u16 = 0x6b4d;
const OLD_ROW: u16 = 0x6b4f;
const STATUS: u16 = 0x6b51;
const FRAME: u16 = 0x6b53;
const COL: u16 = 0x6b55;
const ROW: u16 = 0x6b57;
const VEL: u16 = 0x6b59;
/// The 7-entry sprite cursor table and the sprite bytes it indexes.
const CURSOR_TABLE: u16 = 0x6bc7;
const SPRITE_BYTES: u16 = 0x6bce;
/// `$81` and the frame's draw-pass latch.
const VIDEO_CONTACT: u16 = 0x0081;
const DRAW_ARM: u16 = 0x007f;
/// `$6CD7`: active records counted this frame.
const BOMB_COUNT: u16 = 0x6cd7;
/// `$42E8`: the gun-destroy timer a detonation arms.
const GUN_TIMER: u16 = 0x42e8;
/// The shell window the merge leg scans for a kill. Every case runs with it
/// empty so no case can retire a bomb through the collision scan by accident.
const SHELL_WINDOW: u16 = 0x42f5;
const SHELL_WINDOW_LEN: u16 = 0x28;

/// A page with the listed `(address, value)` bytes lit and everything else dark.
fn page_with(lit: &[(u16, u8)]) -> Screen {
    let mut raw = vec![0u8; sabotage_domain::HIRES_PAGE_SIZE];
    for (addr, value) in lit {
        raw[usize::from(*addr) - usize::from(sabotage_domain::HIRES_PAGE_BASE)] = *value;
    }
    Screen::from_page(&raw).expect("a page-sized buffer")
}

/// A machine whose page is dark, whose slot records are all inactive, and whose
/// shell window is empty (the assumption every case below leans on).
fn boot() -> SemanticMachine {
    let mut m = SemanticMachine::new();
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    // The nine fields are two bytes wide, so the record block is exactly
    // `$6B49..=$6B5A`. Zeroing it with a per-field stride-4 loop — the obvious
    // reading of "nine parallel arrays" — writes `$6B5B/$6B5C` as a side effect
    // and silently blanks the first two entries of `bomb_dx`, which changes how
    // far a bomb moves in the very next step. It cost a debugging pass here.
    for addr in OLD_STATUS..=VEL + 1 {
        m.poke(addr, 0);
    }
    m.poke(GUN_TIMER, 0);
    m.poke(BOMB_COUNT, 0);
    for offset in 0..SHELL_WINDOW_LEN {
        assert_eq!(
            m.peek(SHELL_WINDOW + offset),
            0,
            "shell window byte {offset}"
        );
    }
    m
}

/// The page byte a sprite's `row_off`/`side` lands on.
fn byte_at(row: u8, col: u8, row_off: u8, side: u8) -> u16 {
    hires_line(row + row_off) + u16::from(col) + u16::from(side)
}

/// Light one page byte on the machine side, mirroring [`page_with`].
fn light(m: &mut SemanticMachine, addr: u16, value: u8) {
    m.poke(addr, value);
}

/// The machine's page, for a byte-for-byte comparison with a [`Screen`].
fn machine_page(m: &SemanticMachine) -> Vec<u8> {
    (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect()
}

fn pages_agree(m: &SemanticMachine, domain: &Screen, context: &str) {
    let machine = machine_page(m);
    assert_eq!(machine.len(), domain.page().len());
    for (index, (mine, theirs)) in machine.iter().zip(domain.page()).enumerate() {
        assert_eq!(
            mine,
            theirs,
            "{context}: page offset ${index:04X} (address ${:04X})",
            index + 0x2000
        );
    }
}

/// A slot record as the frame routine finds it: an `old` triple, a `pending`
/// triple, and the two statuses that decide which of the two passes run.
#[derive(Clone, Copy, Debug)]
struct Slot {
    old_status: u8,
    old: Triple,
    status: u8,
    pending: Triple,
    vel: u8,
}

/// `(row, column, frame)` — the triple the leg merges a sprite from.
#[derive(Clone, Copy, Debug)]
struct Triple {
    row: u8,
    col: u8,
    frame: u8,
}

impl Triple {
    const fn new(row: u8, col: u8, frame: u8) -> Self {
        Self { row, col, frame }
    }
}

impl Slot {
    /// A record dropped this frame: nothing to erase, drawn from `pending`.
    const fn fresh(pending: Triple) -> Self {
        Self {
            old_status: 0,
            old: Triple::new(0, 1, 0),
            status: 1,
            pending,
            vel: 0,
        }
    }

    /// A record that was already on screen at `old` last frame.
    const fn live(old: Triple, pending: Triple) -> Self {
        Self {
            old_status: 1,
            old,
            status: 1,
            pending,
            vel: 0,
        }
    }

    /// An idle slot: the routine clears its `old_status` and draws nothing.
    const fn idle() -> Self {
        Self {
            old_status: 0,
            old: Triple::new(0, 1, 0),
            status: 0,
            pending: Triple::new(0, 1, 0),
            vel: 0,
        }
    }

    fn record(self) -> Bomb {
        Bomb {
            old_status: self.old_status,
            old_x_lo: self.old.frame,
            old_x_hi: self.old.col,
            old_y: self.old.row,
            status: self.status,
            x_lo: self.pending.frame,
            x_hi: self.pending.col,
            y: self.pending.row,
            velocity_index: self.vel,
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

/// Set up the frame prologue (`$69D8`/`$69DB` leave `X = $7F = $6CD7 = 0`) plus
/// the caller frame, and enter the loop at `$69DD`.
fn enter_slots(m: &mut SemanticMachine, slots: &[Slot]) {
    for (index, slot) in slots.iter().enumerate() {
        slot.write(m, index as u16);
    }
    m.poke(DRAW_ARM, 0);
    m.poke(VIDEO_CONTACT, 0);
    m.poke(BOMB_COUNT, 0);
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.x = 0;
    m.cpu.pc = SLOT_ENTRY;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
}

/// What one run of the loop revealed per slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SlotObservation {
    /// `$81` at `$6A12`; `None` when the slot never reached it, which is the
    /// machine's own way of saying "this record was not drawn" (`$69FF beq`).
    flag: Option<bool>,
}

/// The frame routine's per-slot loop, from [`SLOT_ENTRY`] to its `rts`.
///
/// Also records `$81` at every arrival at [`AFTER_CLEAR`], which is where the
/// per-slot clear is observable: a non-zero reading would mean the flag is
/// frame-wide rather than slot-wide.
fn run_slots(m: &mut SemanticMachine) -> ([SlotObservation; BOMB_SLOTS], Vec<u8>) {
    let mut flags = [SlotObservation { flag: None }; BOMB_SLOTS];
    let mut at_clear = Vec::new();
    let mut steps = 0u32;
    while m.cpu.pc != RETURN_STUB {
        if m.cpu.pc == FLAG_READ {
            let slot = usize::from(m.peek(0x0076));
            assert!(slot < BOMB_SLOTS, "$76 left the slot range: {slot}");
            assert!(
                flags[slot].flag.is_none(),
                "slot {slot} reached $6A12 twice in one frame"
            );
            flags[slot] = SlotObservation {
                flag: Some(m.peek(VIDEO_CONTACT) != 0),
            };
        }
        if m.cpu.pc == AFTER_CLEAR {
            at_clear.push(m.peek(VIDEO_CONTACT));
        }
        m.step();
        steps += 1;
        assert!(
            steps < 4000,
            "the loop never returned; pc ${:04X}",
            m.cpu.pc
        );
    }
    (flags, at_clear)
}

/// A detonation world over fresh domain state, for the cases that run the tail.
fn detonation_world<'a>(
    shrapnel: &'a mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: &'a mut u16,
    cursor: &'a mut u8,
    gun: &'a mut u8,
) -> BombDetonationWorld<'a> {
    BombDetonationWorld {
        shrapnel,
        rng,
        shrapnel_cursor: cursor,
        exploding_gun_counter: gun,
    }
}

/// The domain half of one frame: the passes, then the motion, then the tail —
/// the order the machine runs them in.
fn domain_frame(
    page: &mut Screen,
    bombs: &mut [Bomb; BOMB_SLOTS],
    world: &mut BombDetonationWorld<'_>,
) -> [bool; BOMB_SLOTS] {
    let flags = bomb_sprite_passes(page, bombs);
    update_bombs(bombs);
    // 【P199c】The page goes down to the tail as the frame's own: a detonation here
    // dates its burst chain on the same axis the two sprite passes just wrote.
    bomb_detonation_step(bombs, world, flags, Some(&mut *page));
    flags
}

#[test]
fn the_domains_sprite_table_is_the_machines_seven_frames() {
    let m = boot();
    for (frame, image) in BOMB_IMAGES.iter().enumerate() {
        // `$6BC7,X` turns the frame into a byte offset, `$6BCE,X` reads it.
        let cursor = m.peek(CURSOR_TABLE + frame as u16);
        assert_eq!(
            cursor, BOMB_ROW_OFFSETS[frame],
            "frame {frame}'s cursor into the sprite"
        );
        assert_eq!(
            usize::from(cursor),
            frame * BOMB_IMAGES[frame].len(),
            "frame {frame}: the cursor is a byte offset into eight-byte frames"
        );
        let machine: Vec<u8> = (0..8u16)
            .map(|offset| m.peek(SPRITE_BYTES + u16::from(cursor) + offset))
            .collect();
        assert_eq!(machine, image.to_vec(), "frame {frame}'s sprite bytes");
    }
    // The cursor table is exactly as long as the domain's table: an eighth
    // entry would be sprite data, which is how a frame index past 6 reads
    // garbage rather than an error.
    // Why the domain panics instead of guessing: the cursor table runs out
    // exactly where the sprite starts, so a frame index of 7 does not read a
    // missing entry — it reads the first sprite bytes as a cursor.
    assert_eq!(
        CURSOR_TABLE + u16::try_from(BOMB_IMAGES.len()).expect("seven frames"),
        SPRITE_BYTES,
        "the cursor table ends where the sprite data begins"
    );
    assert_ne!(m.peek(SPRITE_BYTES), 0, "and that byte is a usable cursor");
}

#[test]
fn each_frame_merges_the_same_bytes_and_asks_the_same_question() {
    for (frame, image) in BOMB_IMAGES.iter().enumerate() {
        for preset in [
            ("dark", Vec::new()),
            ("left byte of row 0", vec![(0usize, 0xffu8)]),
            ("right byte of row 2", vec![(2 * 2 + 1, 0x01)]),
            (
                "two bytes of the last row",
                vec![(3 * 2, 0x80), (3 * 2 + 1, 0x40)],
            ),
        ] {
            let (label, lit) = preset;
            let (row, col) = (40 + frame as u8 * 8, 6 + frame as u8);
            let mut m = boot();
            for (offset, value) in &lit {
                light(
                    &mut m,
                    byte_at(row, col, (*offset / 2) as u8, (*offset % 2) as u8),
                    *value,
                );
            }
            let mut raw = vec![0u8; sabotage_domain::HIRES_PAGE_SIZE];
            for (offset, value) in &lit {
                let addr = usize::from(byte_at(row, col, (*offset / 2) as u8, (*offset % 2) as u8))
                    - usize::from(sabotage_domain::HIRES_PAGE_BASE);
                raw[addr] = *value;
            }
            let mut domain = Screen::from_page(&raw).expect("a page-sized buffer");

            m.poke(0x0077, row);
            m.poke(DRAW_ARM, 1);
            m.poke(VIDEO_CONTACT, 0);
            m.cpu.crashed = false;
            m.cpu.pc = MERGE_ENTRY;
            m.cpu.x = frame as u8;
            m.cpu.y = col;
            m.cpu.sp = 0xfd;
            m.poke(0x01fe, PULLED_RETURN as u8);
            m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
            m.step();
            assert_eq!(m.cpu.pc, RETURN_STUB, "the fused leg returns to its stub");

            let contact = domain.bomb_pass(row, col, image);
            pages_agree(&m, &domain, &format!("frame {frame} {label}"));
            assert_eq!(
                m.peek(VIDEO_CONTACT) != 0,
                contact,
                "frame {frame} {label}: the leg's $81 and the domain's answer"
            );
        }
    }
}

#[test]
fn the_erase_pass_writes_the_same_page_and_cannot_raise_the_flag() {
    // The same leg with `$7F` clear: the bytes move identically, the contact
    // question is still asked and answered, and `$81` still stays down.
    let (row, col, frame) = (52u8, 12u8, 3u8);
    let mut m = boot();
    light(&mut m, byte_at(row, col, 1, 0), 0x02);
    let mut domain = page_with(&[(byte_at(row, col, 1, 0), 0x02)]);

    m.poke(0x0077, row);
    m.poke(DRAW_ARM, 0);
    m.poke(VIDEO_CONTACT, 0);
    m.cpu.crashed = false;
    m.cpu.pc = MERGE_ENTRY;
    m.cpu.x = frame;
    m.cpu.y = col;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
    m.step();

    let contact = domain.bomb_pass(row, col, &BOMB_IMAGES[usize::from(frame)]);
    assert!(contact, "a lit byte under the sprite is still contact");
    assert_eq!(
        m.peek(VIDEO_CONTACT),
        0,
        "$6ad4 lda $7f / beq $6b1c is what keeps the erase pass from raising it"
    );
    pages_agree(&m, &domain, "erase pass");
}

#[test]
fn the_old_status_by_status_matrix_decides_which_triples_move() {
    let old = Triple::new(40, 8, 1);
    let pending = Triple::new(70, 22, 3);
    for old_status in [0u8, 1] {
        for status in [0u8, 1] {
            let slot = Slot {
                old_status,
                old,
                status,
                pending,
                vel: 0,
            };
            let mut m = boot();
            enter_slots(&mut m, &[slot, Slot::idle()]);
            let (flags, _) = run_slots(&mut m);

            let mut domain = Screen::new();
            let bombs = [slot.record(), Slot::idle().record()];
            let domain_flags = bomb_sprite_passes(&mut domain, &bombs);

            assert_eq!(
                domain_flags,
                flags.map(|observation| observation.flag.unwrap_or(false)),
                "old_status {old_status} / status {status}: which slots report contact"
            );
            for (index, observation) in flags.iter().enumerate() {
                assert_eq!(
                    observation.flag.is_some(),
                    if index == 0 { status != 0 } else { false },
                    "old_status {old_status} / status {status}: slot {index} should {}reach $6A12",
                    if observation.flag.is_some() {
                        ""
                    } else {
                        "not "
                    }
                );
            }
            pages_agree(
                &m,
                &domain,
                &format!("old_status {old_status} / status {status}"),
            );
            // The frame's active count is the same counter the routine keeps.
            assert_eq!(
                m.peek(BOMB_COUNT),
                u8::from(status != 0),
                "old_status {old_status} / status {status}: $6CD7"
            );
        }
    }
}

#[test]
fn the_flag_is_cleared_for_every_slot_not_once_per_frame() {
    // Slot 0 contacts; slot 1 does not. If `$81` were frame-wide, slot 1 would
    // inherit it and the two slots would detonate together.
    let slot_zero = Slot::live(Triple::new(28, 4, 6), Triple::new(150, 20, 0));
    let slot_one = Slot::live(Triple::new(32, 4, 5), Triple::new(150, 30, 0));
    let mut m = boot();
    enter_slots(&mut m, &[slot_zero, slot_one]);
    light(&mut m, byte_at(150, 20, 2, 1), 0x01);
    let mut domain = page_with(&[(byte_at(150, 20, 2, 1), 0x01)]);

    let (flags, at_clear) = run_slots(&mut m);
    assert_eq!(
        flags,
        [
            SlotObservation { flag: Some(true) },
            SlotObservation { flag: Some(false) },
        ],
        "the slot that touched a lit pixel holds the flag, and only it"
    );
    assert_eq!(at_clear.len(), BOMB_SLOTS, "one clear per slot");
    assert!(
        at_clear.iter().all(|value| *value == 0),
        "$69e1 sta $81 runs before every slot's passes: {at_clear:?}"
    );

    let mut bombs = [slot_zero.record(), slot_one.record()];
    let domain_flags = bomb_sprite_passes(&mut domain, &bombs);
    assert_eq!(
        domain_flags,
        [flags[0].flag.unwrap(), flags[1].flag.unwrap()],
        "the domain's per-slot answer matches the machine's"
    );
    // The flag is raised before the motion write-back, and the page the tail
    // will be read against is the one the passes left: `$6A17-$6A5E` moves the
    // record without touching a byte of the page.
    update_bombs(&mut bombs);
    pages_agree(&m, &domain, "after the motion write-back");
}

#[test]
fn a_slot_can_raise_the_flag_on_pixels_its_neighbour_drew() {
    // Both slots pending at the same triple, the page dark. Slot 0 merges the
    // sprite into a dark page (no contact); slot 1 merges the same sprite over
    // it and contacts, because the page it reads is its neighbour's output.
    let shared = Triple::new(120, 12, 0);
    let both = [
        Slot::live(Triple::new(28, 4, 5), shared),
        Slot::live(Triple::new(32, 6, 6), shared),
    ];
    let only_one = [Slot::live(Triple::new(28, 4, 5), shared), Slot::idle()];

    for (label, slots, expected) in [
        ("both slots at one triple", both, [false, true]),
        ("the other slot idle", only_one, [false, false]),
    ] {
        let mut m = boot();
        enter_slots(&mut m, &slots);
        let (flags, _) = run_slots(&mut m);

        let mut domain = Screen::new();
        let bombs = [slots[0].record(), slots[1].record()];
        let domain_flags = bomb_sprite_passes(&mut domain, &bombs);
        assert_eq!(
            flags.map(|observation| observation.flag.unwrap_or(false)),
            expected,
            "{label}: the machine's flags"
        );
        assert_eq!(domain_flags, expected, "{label}: the domain's flags");
        pages_agree(&m, &domain, label);
    }
}

#[test]
fn the_flag_comes_from_the_pre_motion_triple() {
    // The sprite's top row is exclusive to the pre-motion draw and its fifth
    // row (`row + 4`, reached by the *next* frame's draw) is exclusive to the
    // post-motion one, so one byte distinguishes the two positions.
    for (label, light_row, expect_flag, expect_detonate) in [
        ("lit under the pending row", 160u8, true, true),
        ("lit only where motion will draw", 164u8, false, false),
    ] {
        let slot = Slot::fresh(Triple::new(160, 18, 0));
        let mut m = boot();
        enter_slots(&mut m, &[slot, Slot::idle()]);
        light(&mut m, byte_at(light_row, 18, 0, 0), 0x02);
        let (flags, _) = run_slots(&mut m);
        assert_eq!(flags[0].flag, Some(expect_flag), "{label}: $81 at $6A12");
        assert_eq!(m.peek(STATUS) == 0, expect_detonate, "{label}: status");
        assert_eq!(
            m.peek(GUN_TIMER) == 0xff,
            expect_detonate,
            "{label}: $42E8 armed by the tail"
        );

        // The domain, fed only its own flag.
        let mut domain = page_with(&[(byte_at(light_row, 18, 0, 0), 0x02)]);
        let mut bombs = [slot.record(), Slot::idle().record()];
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0u16;
        let mut cursor = 0u8;
        let mut gun = 0u8;
        let mut world = detonation_world(&mut shrapnel, &mut rng, &mut cursor, &mut gun);
        let flags = domain_frame(&mut domain, &mut bombs, &mut world);
        assert_eq!(flags[0], expect_flag, "{label}: the domain's flag");
        assert_eq!(
            bombs[0].status == 0,
            expect_detonate,
            "{label}: domain status"
        );
        assert_eq!(gun == 0xff, expect_detonate, "{label}: domain $42E8");
        pages_agree(&m, &domain, label);
    }
}

#[test]
fn the_sweep_of_rows_detonates_identically_on_the_domains_own_flag() {
    // Rows around both floors, each on a dark page and on a page the sprite
    // touches. The domain is never told whether the machine detonated: it is
    // handed the page and computes the flag itself.
    for row in 150u8..=178 {
        for lit in [false, true] {
            let slot = Slot::fresh(Triple::new(row, 10, 0));
            let mut m = boot();
            enter_slots(&mut m, &[slot, Slot::idle()]);
            let mut lit_bytes = Vec::new();
            if lit {
                let addr = byte_at(row, 10, 1, 1);
                light(&mut m, addr, 0x04);
                lit_bytes.push((addr, 0x04u8));
            }
            let detonated_machine = {
                let (flags, _) = run_slots(&mut m);
                assert_eq!(
                    flags[0].flag,
                    Some(lit),
                    "row {row} lit {lit}: the flag the machine raised"
                );
                m.peek(STATUS) == 0
            };
            assert_eq!(
                m.peek(GUN_TIMER) == 0xff,
                detonated_machine,
                "row {row} lit {lit}: $42E8 tracks the retirement"
            );

            let mut domain = page_with(&lit_bytes);
            let mut bombs = [slot.record(), Slot::idle().record()];
            let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
            let mut rng = 0u16;
            let mut cursor = 0u8;
            let mut gun = 0u8;
            let mut world = detonation_world(&mut shrapnel, &mut rng, &mut cursor, &mut gun);
            let flags = domain_frame(&mut domain, &mut bombs, &mut world);
            assert!(
                flags[0] == lit && !flags[1],
                "row {row} lit {lit}: domain flags {flags:?}"
            );
            assert_eq!(
                bombs[0].status == 0,
                detonated_machine,
                "row {row} lit {lit}: the tail's decision on the domain's own flag"
            );
            assert_eq!(gun == 0xff, detonated_machine, "row {row} lit {lit}: $42E8");
            pages_agree(&m, &domain, &format!("row {row} lit {lit}"));

            // The records themselves: same motion, same retirement, same
            // mirrors, so the flag cannot have been paid for with state drift.
            for (field, mine) in [
                (OLD_STATUS, bombs[0].old_status),
                (OLD_FRAME, bombs[0].old_x_lo),
                (OLD_COL, bombs[0].old_x_hi),
                (OLD_ROW, bombs[0].old_y),
                (STATUS, bombs[0].status),
                (FRAME, bombs[0].x_lo),
                (COL, bombs[0].x_hi),
                (ROW, bombs[0].y),
                (VEL, bombs[0].velocity_index),
            ] {
                assert_eq!(
                    m.peek(field),
                    mine,
                    "row {row} lit {lit}: ${field:04X} vs the domain record"
                );
            }
        }
    }
}

#[test]
fn a_frame_leaves_no_ghost_of_the_sprite_it_erased() {
    // A page that holds exactly the old sprite. The ritual must take those bytes
    // back out and leave only the new sprite's eight bytes lit.
    let old = Triple::new(60, 9, 5);
    let pending = Triple::new(72, 25, 2);
    let slot = Slot::live(old, pending);
    let mut m = boot();
    enter_slots(&mut m, &[slot, Slot::idle()]);
    for (row_off, pair) in BOMB_IMAGES[usize::from(old.frame)]
        .iter()
        .copied()
        .enumerate()
    {
        let addr = byte_at(old.row, old.col, row_off as u8 / 2, row_off as u8 % 2);
        light(&mut m, addr, pair);
    }
    let mut raw = vec![0u8; sabotage_domain::HIRES_PAGE_SIZE];
    for (row_off, pair) in BOMB_IMAGES[usize::from(old.frame)]
        .iter()
        .copied()
        .enumerate()
    {
        let addr = usize::from(byte_at(
            old.row,
            old.col,
            row_off as u8 / 2,
            row_off as u8 % 2,
        )) - usize::from(sabotage_domain::HIRES_PAGE_BASE);
        raw[addr] = pair;
    }
    let mut domain = Screen::from_page(&raw).expect("a page-sized buffer");

    let (flags, _) = run_slots(&mut m);
    let bombs = [slot.record(), Slot::idle().record()];
    let domain_flags = bomb_sprite_passes(&mut domain, &bombs);
    assert_eq!(
        flags.map(|observation| observation.flag.unwrap_or(false)),
        domain_flags,
        "erase-then-draw flags"
    );
    pages_agree(&m, &domain, "erase then draw");
    // Stated directly, in case both sides drift together: the erased rows are
    // dark again, and only the new sprite's rows hold bytes.
    for row_off in 0..4u8 {
        for side in 0..2u8 {
            assert_eq!(
                m.peek(byte_at(old.row, old.col, row_off, side)),
                0,
                "the old sprite left a ghost at row +{row_off} byte {side}"
            );
        }
    }
}

#[test]
#[should_panic(expected = "runs off the 192-row line table")]
fn a_sprite_hanging_off_the_line_table_is_outside_the_contract() {
    Screen::new().bomb_pass(190, 10, &BOMB_IMAGES[0]);
}

#[test]
#[should_panic(expected = "outside the 7-frame cursor table")]
fn an_eighth_frame_index_is_outside_the_contract() {
    let mut page = Screen::new();
    let bomb = Bomb {
        old_status: 0,
        old_x_lo: 0,
        old_x_hi: 1,
        old_y: 0,
        status: 1,
        x_lo: BOMB_IMAGES.len() as u8,
        x_hi: 10,
        y: 40,
        velocity_index: 0,
    };
    bomb_sprite_passes(&mut page, &[bomb, Bomb::default()]);
}

#[test]
fn a_column_at_255_wraps_into_its_own_line() {
    // P94a: does the merge leg's column byte wrap in-line the way the flier
    // family's does, or does it step 16 bits? The leg computes its page address
    // as `($7D),Y` with `Y` a byte register stepped by `$6AAF iny`, so a left
    // column of 255 puts the right byte back at column 0 of the same line — and
    // this is reachable in play, because a bomber retires at column 255 and
    // drops its bomb there. Pin both columns next to the edge.
    for (row, col, frame) in [
        (40u8, 255u8, 0u8),
        (46, 255, 3),
        (100, 255, 6),
        (46, 254, 1),
        (100, 254, 5),
        (150, 255, 2),
    ] {
        let image = &BOMB_IMAGES[usize::from(frame)];
        let mut m = boot();
        m.poke(0x0077, row);
        m.poke(DRAW_ARM, 1);
        m.poke(VIDEO_CONTACT, 0);
        m.cpu.crashed = false;
        m.cpu.pc = MERGE_ENTRY;
        m.cpu.x = frame;
        m.cpu.y = col;
        m.cpu.sp = 0xfd;
        m.poke(0x01fe, PULLED_RETURN as u8);
        m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
        m.step();
        assert_eq!(
            m.cpu.pc, RETURN_STUB,
            "row {row} column {col} frame {frame}: the leg never returned"
        );

        let mut domain = Screen::new();
        let contact = domain.bomb_pass(row, col, image);
        assert_eq!(
            m.peek(VIDEO_CONTACT) != 0,
            contact,
            "row {row} column {col} frame {frame}: the leg's $81 vs the domain's answer"
        );
        pages_agree(
            &m,
            &domain,
            &format!("row {row} column {col} frame {frame}"),
        );
    }
}

#[test]
fn the_contact_question_reads_the_wrapped_byte_too() {
    // The write side is only half the law: `eor ($7D),Y` reads through the same
    // wrapped `Y`, so the contact question is asked about column 0 of the line,
    // not about `line + 256`. Both readings are pinned here, because the two
    // models differ in *which* page byte they even look at.
    for (row, frame, lit_wrapped, expect) in [
        (40u8, 0u8, true, true),
        (40, 0, false, false),
        (100, 3, true, true),
        (100, 3, false, false),
    ] {
        let image = &BOMB_IMAGES[usize::from(frame)];
        // The address the *16-bit* model would have used, and the one the byte
        // register actually produces.
        let wrapped = sabotage_domain::hires_line(row);
        let unwrapped = wrapped + 256;
        let lit = if lit_wrapped { wrapped } else { unwrapped };
        let mut m = boot();
        light(&mut m, lit, 0x11);
        let mut domain = page_with(&[(lit, 0x11)]);
        m.poke(0x0077, row);
        m.poke(DRAW_ARM, 1);
        m.poke(VIDEO_CONTACT, 0);
        m.cpu.crashed = false;
        m.cpu.pc = MERGE_ENTRY;
        m.cpu.x = frame;
        m.cpu.y = 255;
        m.cpu.sp = 0xfd;
        m.poke(0x01fe, PULLED_RETURN as u8);
        m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
        m.step();

        let contact = domain.bomb_pass(row, 255, image);
        assert_eq!(
            m.peek(VIDEO_CONTACT) != 0,
            expect,
            "row {row} frame {frame} lit at ${lit:04X}: what the leg raised"
        );
        assert_eq!(
            contact, expect,
            "row {row} frame {frame} lit at ${lit:04X}: the domain read the same byte"
        );
        pages_agree(
            &m,
            &domain,
            &format!("row {row} frame {frame} lit at ${lit:04X}"),
        );
    }
}
