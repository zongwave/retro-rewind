//! D3: pure, machine-independent rules.
//!
//! Every function here is a direct re-expression of a verified compatibility
//! routine in `sabotage-semantic`; the routine entry addresses are cited so the
//! two implementations can be diffed. Nothing in this module reads or writes
//! Apple II memory, CPU registers, bus cycles or soft switches.
//!
//! The behavioural oracle remains `sabotage-semantic`: `domain_rules_tests.rs`
//! runs the cited routines from controlled entry states and compares their
//! observable results with these functions.

use crate::entities::{Bomb, Flier, Para, Shrapnel};
use crate::score::Bcd16;
use crate::state::{DomainSnapshot, FLIER_SLOTS, PARA_SLOTS};

/// `$440D`: paratrooper drop probability per difficulty (`/256`), 6 entries for
/// difficulty 0..5. The table lives in post-boot RAM and the values come from the
/// sparse RAM image in `sabotage-semantic/src/data.rs`. This is the **one** copy:
/// both writers — the late entry in [`crate::updates`] and the restart pass in
/// [`crate::restart`] — read it from here, because two copies of a ROM table are two
/// chances to disagree with the board.
pub const PARA_THRESHOLDS: [u8; 6] = [0x50, 0x78, 0xa0, 0xc8, 0xe6, 0xfe];
/// `$4413`: flier creation probability per difficulty (`/256`), 6 entries. Same
/// single-copy rule as [`PARA_THRESHOLDS`].
pub const FLIER_THRESHOLDS: [u8; 6] = [0x40, 0x64, 0x90, 0xae, 0xd6, 0xfe];
/// `$6277`: minimum flier row per difficulty.
pub const FLIER_ROWS: [u8; 6] = [0x04, 0x12, 0x20, 0x2e, 0x3c, 0x4a];
/// `$60AE`: paratrooper body byte per row offset 0..=9.
pub const PARA_BODY_MASK: [u8; 10] = [0x1c, 0x3e, 0x7f, 0x41, 0x2a, 0x3e, 0x5d, 0x1c, 0x14, 0x22];
/// `$6BC7`: bomb sprite row offsets (row * 8).
pub const BOMB_ROW_OFFSETS: [u8; 7] = [0x00, 0x08, 0x10, 0x18, 0x20, 0x28, 0x30];
/// `$6BCE`: seven bomb sprite rows, eight bytes each.
pub const BOMB_IMAGES: [[u8; 8]; 7] = [
    [0xb8, 0x80, 0xfc, 0x80, 0xfc, 0x80, 0xb8, 0x80],
    [0xf0, 0x80, 0xf8, 0x81, 0xf8, 0x81, 0xf0, 0x80],
    [0xe0, 0x81, 0xf0, 0x83, 0xf0, 0x83, 0xe0, 0x81],
    [0xc0, 0x83, 0xe0, 0x87, 0xe0, 0x87, 0xc0, 0x83],
    [0x80, 0x87, 0xc0, 0x8f, 0xc0, 0x8f, 0x80, 0x87],
    [0x80, 0x8e, 0x80, 0x9f, 0x80, 0x9f, 0x80, 0x8e],
    [0x80, 0x9c, 0x80, 0xbe, 0x80, 0xbe, 0x80, 0x9c],
];

/// `$5646-$5650`: the shrapnel color-mask table, frozen from ROM.
///
/// [`crate::screen::Screen::shrapnel_pass`] reads it the way `$5426`/`$5429`/
/// `$542e` do: with `X = (column & 1) + color_set`, the left byte's mask lives
/// at `$5646 + X` (the listing's `colors_even`) and the right byte's at the
/// adjacent `$5647 + X` (`colors_odd`) — two "tables" that are one table's
/// neighbouring entries. The color sets the spawner actually arms are
/// `COLOR_SETS = {3, 4, 7, 8}`, so the reachable window is `[3..=10]`; the
/// three leading `$FF` entries are never indexed.
pub const SHRAPNEL_COLOR_MASKS: [u8; 11] = [
    0xff, 0xff, 0xff, 0x2a, 0x55, 0x2a, 0x55, 0xaa, 0xd5, 0xaa, 0xd5,
];

/// `$5651`: image offset within a set, indexed by the fragment's position
/// inside its HIRES byte (`old_x_pixel_x8 >> 3`, 0..=6). Exactly `10 × fine +
/// 9` — the listing's `shrapnel_offsets`, and the reason the ten-byte copy at
/// `$5417` lands **forward**: `zp[k] = image[k]` (pinned against the routine
/// itself in `domain_shrapnel_draw_tests`).
pub const SHRAPNEL_IMAGE_OFFSETS: [u8; 7] = [0x09, 0x13, 0x1d, 0x27, 0x31, 0x3b, 0x45];

/// `$5658`: the seven set base addresses (`shrapnel_addrs`), as offsets the
/// machine would see — kept verbatim so a reader can check them against the
/// listing; the domain data itself is [`SHRAPNEL_SPRITE_REGION`].
pub const SHRAPNEL_SET_BASES: [u16; 7] = [0x5666, 0x56ac, 0x56f2, 0x5738, 0x577e, 0x57c4, 0x580a];

/// `$5666..=$584F`: the shrapnel sprite region, frozen from ROM — seven sets,
/// seven sub-column images each, ten bytes per image in draw order
/// (`[row * 2]` left column, `[row * 2 + 1]` right column, five rows).
/// Set 0 is the blank (all zeros) the erase pass toggles dead fragments with.
pub const SHRAPNEL_SPRITE_REGION: [[u8; 10]; 49] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x80, 0x80, 0x80, 0x80, 0x88, 0x80, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x90, 0x80, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xa0, 0x80, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xc0, 0x80, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x81, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x82, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x84, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x88, 0x80, 0x8c, 0x80, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xb0, 0x80, 0x90, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xf0, 0x80, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xe0, 0x80, 0xc0, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x81, 0x80, 0x81, 0x80, 0x81, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x83, 0x80, 0x82, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x84, 0x80, 0x8c, 0x80, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x88, 0x80, 0xbc, 0x80, 0x98, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0x90, 0x80, 0xf8, 0x80, 0xb0, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0xa0, 0x80, 0xf0, 0x81, 0xe0, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0xc0, 0x80, 0xe0, 0x83, 0xc0, 0x81, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x81, 0xc0, 0x87, 0x80, 0x83, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x82, 0x80, 0x8f, 0x80, 0x86, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x84, 0x80, 0x9e, 0x80, 0x8c, 0x80, 0x80],
    [0x88, 0x80, 0x88, 0x80, 0x9c, 0x80, 0x9c, 0x80, 0x80, 0x80],
    [0xc0, 0x80, 0xa0, 0x80, 0xb8, 0x80, 0x9c, 0x80, 0x80, 0x80],
    [0x80, 0x80, 0xf0, 0x80, 0xf0, 0x81, 0xf0, 0x82, 0x80, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xe0, 0x80, 0xf0, 0x81, 0xc0, 0x81],
    [0x80, 0x80, 0x80, 0x87, 0xc0, 0x83, 0xc0, 0x83, 0x80, 0x81],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x8e, 0x80, 0x8e, 0xc0, 0x81],
    [0x80, 0x80, 0x80, 0x8d, 0x80, 0x8e, 0x80, 0x8c, 0x80, 0x80],
    [0xbc, 0x80, 0xbc, 0x80, 0xf8, 0x80, 0xbe, 0x80, 0x98, 0x80],
    [0xb8, 0x80, 0xf8, 0x80, 0xf8, 0x80, 0xbe, 0x80, 0x8c, 0x80],
    [0xa0, 0x80, 0xf0, 0x80, 0xf0, 0x81, 0xf0, 0x81, 0xf8, 0x81],
    [0x80, 0x80, 0xe0, 0x83, 0xe0, 0x87, 0xe0, 0x87, 0xf0, 0x87],
    [0x80, 0x83, 0xc0, 0x87, 0xe0, 0x87, 0xc0, 0x87, 0x80, 0x81],
    [0x80, 0x80, 0x80, 0x8e, 0x80, 0x9f, 0xc0, 0x8f, 0x80, 0x87],
    [0x80, 0x80, 0x80, 0x9c, 0x80, 0xbd, 0x80, 0x9f, 0x80, 0x8f],
    [0xbc, 0x80, 0xf0, 0x80, 0xf0, 0x80, 0xbe, 0x80, 0x9e, 0x80],
    [0xf8, 0x80, 0xfc, 0x80, 0xe0, 0x80, 0xe0, 0x80, 0xf0, 0x80],
    [0xf8, 0x80, 0xfc, 0x81, 0xcc, 0x81, 0xc0, 0x81, 0xc0, 0x80],
    [0xf0, 0x81, 0xf8, 0x83, 0xf8, 0x87, 0x98, 0x86, 0x90, 0x82],
    [0xc0, 0x87, 0xe0, 0x8f, 0xe0, 0x89, 0xe0, 0x81, 0xc0, 0x83],
    [0x80, 0x87, 0xc0, 0x83, 0xc0, 0x93, 0xc0, 0x9f, 0x80, 0x87],
    [0x80, 0x81, 0x80, 0xb3, 0x80, 0xbb, 0x80, 0x9f, 0x80, 0x8e],
];

/// `$5402-$541F` (`GetShrapnelBitmap`): the ten-byte image a fragment leg
/// merges, for a fragment set (`status`/`old_status`) and the position inside
/// the HIRES byte (`x_pixel_x8 >> 3`).
///
/// The machine derives this through `$5658` words plus a `$5651` offset and a
/// descending copy; the frozen region is laid out so the answer is the direct
/// `[set][fine]` entry, and the machine test pins the two derivations equal
/// for all 49 (set, fine) pairs.
///
/// # Panics
///
/// Panics when `frag_set >= 7` or `x_fine >= 7`. The machine guards neither:
/// a larger set indexes the `$5658` words into the sprite region itself and
/// copies from a garbage pointer, and a larger `fine` reads past `$5657`. The
/// records keep both in range — [`crate::spawn`] only arms types `0..=6`, and
/// the `$539F`/`$53AB` wrap keeps `x_pixel_x8 < $38`.
pub fn shrapnel_bitmap(frag_set: u8, x_fine: u8) -> [u8; 10] {
    assert!(
        usize::from(frag_set) < 7,
        "fragment set {frag_set} past the seven entries of $5658"
    );
    assert!(
        usize::from(x_fine) < 7,
        "sub-column position {x_fine} past the seven entries of $5651"
    );
    SHRAPNEL_SPRITE_REGION[usize::from(frag_set) * 7 + usize::from(x_fine)]
}

/// `$4EDE`: HIRES byte column (1..=40) for a 0..=279 pixel.
pub const fn x_pixel_to_column(x_pixel: u16) -> u8 {
    (x_pixel / 7 + 1) as u8
}

/// `$4FF6`: HIRES bit mask for a 0..=279 pixel.
pub const fn x_pixel_mask(x_pixel: u16) -> u8 {
    1u8 << (x_pixel % 7)
}

/// Table lookup that mirrors the original's unclamped index: callers pass a
/// difficulty that the game keeps in `0..=5`.
pub fn table_at(table: &[u8; 6], difficulty: u8) -> u8 {
    table[difficulty as usize % 6]
}

/// `$5BB8`: 16-bit packed-BCD add, exactly the NMOS decimal `ADC` sequence.
///
/// The original stores the addend in `A`/`X`, then runs
/// `LDA $42EB; ADC $5BE4; STA $42EB; LDA $42EC; ADC $5BE5; STA $42EC`.
/// `LDA` does not touch carry, so the low-byte decimal carry propagates into
/// the high byte.
pub fn add_score(current: Bcd16, delta: Bcd16) -> Bcd16 {
    let (lo, carry) = adc_decimal(current.lo, delta.lo, false);
    let (hi, _) = adc_decimal(current.hi, delta.hi, carry);
    Bcd16::new(lo, hi)
}

/// `$5BE6`: 16-bit packed-BCD subtract, clamped to zero on borrow.
///
/// The original subtracts low then high with the carry chain and tests the
/// final carry; when it is clear (borrow) both score bytes are overwritten
/// with zero.
pub fn subtract_score_clamped(current: Bcd16, delta: Bcd16) -> Bcd16 {
    let (lo, carry) = sbc_decimal(current.lo, delta.lo, true);
    let (hi, carry) = sbc_decimal(current.hi, delta.hi, carry);
    if carry {
        Bcd16::new(lo, hi)
    } else {
        Bcd16::ZERO
    }
}

/// `$400E-$4029`: the warm-init high-score copy — the current score becomes
/// the new high score when it ties or beats the stored one.
///
/// The machine compares the raw bytes, high byte first: `LDA $42EC`/
/// `CMP $42E7` (a strictly lower high byte skips the copy, a strictly
/// higher one takes it), then `LDA $42EB`/`CMP $42E6` (only a strictly
/// lower low byte skips it; an equal one falls through to the copy). That
/// is an unsigned lexicographic tuple compare of `(hi, lo)` — **not** a
/// decimal decode: an invalid BCD nibble sorts by its raw byte, which
/// [`Bcd16::value`] would decode arithmetically differently (the `$9A` vs
/// `$A0` case the tests pin).
pub fn promote_high_score(score: Bcd16, high: Bcd16) -> Bcd16 {
    if (score.hi, score.lo) >= (high.hi, high.lo) {
        score
    } else {
        high
    }
}

/// `$441C`: paratroopers are only considered while no saboteur is on the
/// ground, no mode/delay transition is pending and the bomber phase is off.
pub fn para_drop_gate_open(snapshot: &DomainSnapshot) -> bool {
    snapshot.sabotage_side == 0 && snapshot.delay_counter == 0 && snapshot.bomber_mode == 0
}

/// `$6928`: bombs only drop during the bomber phase, outside a delay, while
/// the wave still has bombs left.
pub fn bomb_drop_gate_open(snapshot: &DomainSnapshot) -> bool {
    snapshot.bomber_mode != 0 && snapshot.delay_counter == 0 && snapshot.bomb_drop_counter != 0
}

/// `$619A`: fliers are only created while no saboteur is on the ground and no
/// mode/delay transition is pending.
pub fn flier_create_gate_open(snapshot: &DomainSnapshot) -> bool {
    snapshot.sabotage_side == 0 && snapshot.delay_counter == 0
}

/// `$41CA-$41E5`: move the turret at most four angle units toward the target.
///
/// The original computes `desired - current` as an 8-bit signed delta, clamps
/// it to `[-4, 4]` and adds it back. The signed interpretation is the
/// original's, including its wraparound for deltas outside `-128..=127`.
pub fn gun_turn_step(current: u8, desired: u8) -> u8 {
    let delta = desired.wrapping_sub(current) as i8;
    current.wrapping_add(delta.clamp(-4, 4) as u8)
}

/// `$4171-$4198`: keyboard turret adjustment.
///
/// `D` (`$C4`) adds six units clamped to 52; `F` (`$C6`) subtracts six
/// clamped to 4; any other key does not move the turret (`None`, the caller
/// fires instead).
pub fn adjust_gun_angle(desired: u8, key: u8) -> Option<u8> {
    match key {
        0xc4 => Some(desired.saturating_add(6).min(52)),
        0xc6 => Some(desired.saturating_sub(6).max(4)),
        _ => None,
    }
}

/// `$4CE6`: two paratroopers overlap when they share a column, occupy
/// different slots and their rows are within `[-4, +9]`.
///
/// `drawn` is the paratrooper currently being drawn (`$7B`/`$7D`); `other` is
/// the slot being scanned. The routine only explodes `other`, and only when
/// it is not already in free fall.
pub fn para_pair_collision(drawn: &Para, drawn_offset: u8, other: &Para, other_offset: u8) -> bool {
    if other.status | other.old_status == 0 {
        return false;
    }
    if other.x != drawn.x || other_offset == drawn_offset {
        return false;
    }
    let high = drawn.y.wrapping_add(9);
    if other.y > high {
        return false;
    }
    let low = other.y.wrapping_add(4);
    if low < drawn.y {
        return false;
    }
    other.status != 0xff
}

/// `$6018`: shell-versus-paratrooper window and body-mask test.
///
/// The routine uses the paratrooper's *previous* status and row (`$436E` /
/// `$4371`) because that is the sprite currently on screen. Free-falling
/// paratroopers (`old_status` bit 7 set) only collide from row offset 4 down.
///
/// Wiring status (the P46 decision below it is **superseded**; corrected P93a):
/// this test runs inside the tick. `Game::tick` hands the page to
/// [`update_shells_with_page_and_tails`](crate::updates::update_shells_with_page_and_tails),
/// which runs the three ordered shell tests in the machine's order (`$6018`
/// → `$5FCF` → `$688A`) against it. The reason the P46 note gave for leaving
/// the leg out — that the machine's `$5EAC` screen probe has no domain contract
/// — stopped holding when [`crate::screen::Screen`] became the page model, so
/// keeping the leg out would have been a missing rule, not a conservative choice.
/// [`update_shells_with_collisions`](crate::updates::update_shells_with_collisions)
/// survives as the **routine-level** posture, where the harness hands over the
/// probe's own answer instead of a page; that split is what keeps this rule a
/// window-arithmetic reference oracle-aligned at `$6018` rather than a geometric
/// guess.
pub fn shell_hits_para(shell_x_pixel: u16, shell_y: u8, para: &Para) -> bool {
    if para.old_status == 0 {
        return false;
    }
    if para.x != x_pixel_to_column(shell_x_pixel) {
        return false;
    }
    let dy = shell_y.wrapping_sub(para.old_y);
    if dy & 0x80 != 0 || dy >= 10 {
        return false;
    }
    if para.old_status & 0x80 != 0 && dy < 4 {
        return false;
    }
    PARA_BODY_MASK[dy as usize] & x_pixel_mask(shell_x_pixel) != 0
}

/// `$5FCF`: shell-versus-bomb window and sprite-mask test.
///
/// `old_x_lo` is the bomb's `x mod 7` and indexes the row-offset table; the
/// original computes the sprite index without clamping, so this mirrors the
/// 8-bit wrapping arithmetic.
///
/// Wiring status: wired into the tick exactly where [`shell_hits_para`] is, in
/// its ordered slot between `$6018` and `$688A` (see that rule's note for what
/// superseded the P46 decision and why); the routine-level posture with a
/// caller-resolved probe remains
/// [`update_shells_with_collisions`](crate::updates::update_shells_with_collisions).
/// The arithmetic here stays the oracle-aligned reference pinned at `$5FCF`.
pub fn shell_hits_bomb(shell_x_pixel: u16, shell_y: u8, bomb: &Bomb) -> bool {
    if bomb.old_status | bomb.status == 0 {
        return false;
    }
    let dy = shell_y.wrapping_sub(bomb.old_y);
    if dy >= 4 {
        return false;
    }
    let column = x_pixel_to_column(shell_x_pixel);
    let dcol = column.wrapping_sub(bomb.old_x_hi);
    if dcol >= 2 {
        return false;
    }
    let offset = BOMB_ROW_OFFSETS[(bomb.old_x_lo as usize) % 7];
    let index = dcol.wrapping_add(dy.wrapping_mul(2)).wrapping_add(offset);
    let row = BOMB_IMAGES[(index as usize / 8) % 7];
    row[index as usize % 8] & x_pixel_mask(shell_x_pixel) != 0
}

/// Outcome of the `$5491` shrapnel-versus-paratrooper test.
///
/// The payload is the paratrooper record (0..8) that clashed; the routine
/// stops at the first clash, so at most one slot is ever marked. The
/// variant follows the clashing `para_img` row: a chute row (`< 4`) pops
/// the chute, a body row (`>= 4`) kills the paratrooper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShrapnelParaHit {
    /// Clash with a chute row: `status <- $FF` (free fall), a type-1
    /// explosion burst, no score.
    ChutePop { slot: u8 },
    /// Clash with a body row: `status <- 0`, `increase_score(2)`, a
    /// type-0 explosion burst.
    BodyShot { slot: u8 },
}

/// `$5491`: does the current shrapnel fragment clash with a live
/// paratrooper?
///
/// The routine tests the fragment at `$85` — its `y` and `x_column` feed
/// the window arithmetic — against the eight para records in slot order.
/// `frag_bitmap` is the ten-byte `$76` window the update loop preloaded
/// with `GetShrapnelBitmap` (`$5402`): the fragment's image set selected
/// by `status` through `$5658` and the pixel-offset sub-image selected by
/// `x_pixel_x8 >> 3` through `$5651`. The bitmap is thus record-
/// determined (the color only shifts the draw mask, never the hit), and
/// the only screen dependency of the whole path is the `$5460` gate.
///
/// Window arithmetic (all 8-bit wrapping):
/// - slot gates: `status != 0` and `old_status != 0`;
/// - `dx = para.x - column` must be 0 or 1, where `column` starts at
///   `shrapnel.x_column` but becomes the **previous passing record's `dx`**
///   from the first gate pass onwards (`$87` is scratch: `$5498` seeds it,
///   `$54B5` overwrites it, nothing reloads it). This is a machine quirk, not
///   a modelling shortcut, and it is what makes the scan order-dependent;
/// - `dy = shrapnel.y - para.old_y`: a chute para (`old_status` bit 7
///   clear) windows `[0, 9] ∪ [$FC, $FF]`, a free-falling para (`old_status`
///   bit 7 set) only `[0, 9]` (negative `dy` wraps to `>= $FB` and fails
///   the unsigned compare);
/// - the clash sweep is diagonal: fragment row `xrow + k`, column `dx`
///   against `para_img` row `yrow + k` (`k = 0, 1, …` while both rows are
///   in range), first non-zero AND wins. `dy < 0` happens only in the
///   chute window `[$FC, $FF]` and resolves to `xrow = -dy`, `yrow = 0`
///   (the para below the fragment); otherwise `xrow = 0`, `yrow = dy`.
///
/// On a clash the routine writes the para (`$FF` on a chute row — no
/// score; `0` on a body row — `increase_score(2)`) and spawns the
/// explosion burst at the para's drawn position (`old_y`/`x`, a `$01`
/// y-velocity bias, type 1/0); the fragment record is never written —
/// the shrapnel survives its hit. The scan stops at the first clashing
/// slot, unlike the para-pair scan, which marks every candidate.
///
/// Wiring status (the P46 decision below it is **superseded**; corrected P93a):
/// the tick runs this test. A page-carrying frame reaches it through
/// [`update_shrapnel_with_page_and_tails`](crate::updates::update_shrapnel_with_page_and_tails),
/// behind [`crate::screen::Screen::shrapnel_gate`] — which *is* the machine's
/// `$5460` probe, now a domain contract — and behind the `status >= 3`
/// large-fragment gate (`$5354`). The probe is no longer outside the domain, so
/// the probe-hit leg is no longer a registered frame-level divergence;
/// [`update_shrapnel_with_collisions`](crate::updates::update_shrapnel_with_collisions)
/// survives as the routine-level posture with a caller-supplied gate answer. The
/// rule here stays the oracle-aligned reference of the window arithmetic, pinned
/// at `$5491`.
pub fn shrapnel_hits_para(
    shrapnel: &Shrapnel,
    paras: &[Para; PARA_SLOTS],
    frag_bitmap: &[u8; 10],
) -> Option<ShrapnelParaHit> {
    // `$5498` parks the fragment's column in `$87`, and `$54B5` overwrites that
    // same zero page with the dx of the first record that passes the column gate.
    // Nothing reloads it, so every **later** record in this call is measured
    // against that stale 0/1 instead of the fragment's column: a record that is
    // really within one column of the fragment is skipped once an earlier record
    // has already passed the gate. Pinned by the `$A5A5` frame-3479 case in the
    // tests below, which is the answer the machine gives and no per-record
    // recompute can produce.
    let mut column = shrapnel.x_column;
    for (slot, para) in paras.iter().enumerate() {
        if para.status == 0 || para.old_status == 0 {
            continue;
        }
        let dx = para.x.wrapping_sub(column);
        if dx >= 2 {
            continue;
        }
        // `$54B5 STA $87`: the register now holds dx, not the fragment column.
        column = dx;
        let dy = shrapnel.y.wrapping_sub(para.old_y);
        let (xrow, yrow) = if para.old_status & 0x80 != 0 {
            if dy >= 10 {
                continue;
            }
            (0, dy)
        } else if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        let mut frag_row = xrow;
        let mut para_row = yrow;
        while frag_row < 5 && para_row < 10 {
            let index = frag_row as usize * 2 + dx as usize;
            if frag_bitmap[index] & PARA_BODY_MASK[para_row as usize] != 0 {
                return Some(if para_row < 4 {
                    ShrapnelParaHit::ChutePop { slot: slot as u8 }
                } else {
                    ShrapnelParaHit::BodyShot { slot: slot as u8 }
                });
            }
            frag_row += 1;
            para_row += 1;
        }
    }
    None
}

/// Bytes of flier sprite the `$5552` sweep can touch.
///
/// The sub-image proper is 40 bytes (4 bytes × 10 rows), but the sweep's
/// flier byte offset starts at `10 * yrow + xdiff` and steps by 4 — the
/// routine multiplies the row by 10 where the 4-byte sprite row would need
/// 4, the disassembly's own "bug? should be 4?" — so `yrow = 9` with
/// `xdiff = 3` reads up to byte 94, past the sub-image into the following
/// ones. The window covers every byte the routine can read.
pub const FLIER_BMP_WINDOW: usize = 95;

/// `$5552`: does the current shrapnel fragment clash with a live flier?
///
/// The routine is [`shrapnel_hits_para`]'s sibling: the update loop runs it
/// only behind the `$5460` screen-probe clash, the `status >= 3`
/// large-fragment gate (`$5354`), and a para miss (the para hit's
/// carry-clear exit skips this test). The fragment record is never written
/// on a clash either — the fragment survives its hit — and the caller draws
/// it on both outcomes (the `$5360` branch is vestigial, "for no reason").
///
/// Window arithmetic (all 8-bit wrapping):
/// - slot gates: `old_status != 0` and `status != 0` (the routine reads
///   `old_status` first, then `status`);
/// - `xdiff = shrapnel.x_column - flier.old_x_column` must be in `[-1, 3]`
///   (unsigned `< 4`, or `$FF` for -1);
/// - `dy = shrapnel.y - flier.old_y` windows `[0, 9] ∪ [$FC, $FF]` — one
///   window, unlike the para's chute/free-fall pair;
/// - the clash setup mirrors the para's below case: `dy < 0` (only
///   `[$FC, $FF]`) puts the fragment start row at `-dy` against flier row
///   0; otherwise the fragment starts at row 0 against flier row `dy`.
///
/// The sweep differs from the para's clean diagonal: the flier byte offset
/// starts at `10 * yrow + xdiff` — the ×10-stride quirk above — and steps
/// by 4, so `yrow >= 4` reads past the 40-byte sub-image (hence
/// [`FLIER_BMP_WINDOW`]). Two tests run per step: the first pairs fragment
/// column 0 with offset `+4k`, the second column 1 with `+4k+1`; the first
/// is skipped entirely when the initial offset is negative, the second when
/// it is 3 ("right edge") — both branch on the loop-invariant offset, not
/// on the live Y register. The first non-zero AND wins, and the scan stops
/// at the first clashing flier.
///
/// **The `$87` family stops here (P95e).** `$5491` reuses its subtrahend across
/// records and can be poisoned by an earlier one; `$5552` cannot. It parks the
/// fragment's row and column in `$84`/`$87` **once**, at `$5557`/`$555C`, before
/// the flier loop, and the loop only ever *reads* `$87` (`$5570 SBC $4347,X`);
/// every per-record scratch (`$88`/`$82`/`$8B`/`$8C`/`$89`/`$8A`) is written
/// before its first read inside the same record. The clash tail cannot leak
/// either, because `$5645` returns from the routine: the `JSR $510E` burst at
/// `$5628` never sees a later record. What the burst *does* cost is the pair the
/// tail reloads before returning — `$5632 LDX $85`, `$563A`/`$5641` rebuild
/// `$83`/`$86` from the **live** fragment record and re-run `$5402` — because
/// `add_shrapnel` walks slots through X. `$85` itself has no writer inside
/// `$52EE` (its only stores are `$52F0`, `$5313 INC`, `$531D`, `$5F74`, `$636C`,
/// and none of those run inside the pass), which is why the frame may walk slots
/// as a plain loop. Pinned by the rules test
/// `the_flier_test_measures_every_record_against_the_fragment_s_own_column`.
///
/// The flier bitmap is record-determined: `flier_addrs` (`$641F`, indexed
/// by `old_status` — 2 heli right, 4 heli left, 6 bomber right, 8 bomber
/// left) plus `flier_bmp_off` (`$6418`, indexed by `old_x_pixel` 0..=6 —
/// the seven sub-images at stride 40). Each slot's window is resolved by
/// the caller and passed in; the routine reads it through. On a clash the
/// machine retires the flier (`status <- 0`), scores +5, and spawns a
/// type-2 burst at the flier's drawn position (`old_y`/`old_x`, the
/// flier's `x_velocity`, zero vertical velocity); the return is the
/// clashing flier record (0..4).
///
/// Wiring status (superseded; corrected P93a): the tick runs this test behind
/// [`crate::screen::Screen::shrapnel_gate`] in the same page-carrying pass as
/// [`shrapnel_hits_para`], and
/// [`update_shrapnel_with_collisions`](crate::updates::update_shrapnel_with_collisions)
/// remains the routine-level posture with a caller-resolved probe.
///
/// **The moment law (P93a).** Both `$55B4` and `$55C2` build the sprite pointer
/// from the **mirror** pair `old_status`/`old_x_pixel`, and `update_fliers`
/// re-mirrors that pair mid-frame — before `$52EE` runs. A caller that resolves
/// the four windows once at frame entry therefore hands this test a sprite that is
/// one frame stale (`old_x_pixel` steps nearly every frame), and the kill simply
/// does not happen for reasons nothing in the frame can see.
/// the flier-window step of the shrapnel feed (updates.rs) resolves them at the
/// moment the test asks, which is what the board's own pointer walk reads; on a bot-driven
/// board ride that single moment was worth 982 frames of agreement (the first
/// divergence moved from frame 2130 to frame 3112, and from a field-and-page break
/// to a page-only one). The shell-side sibling `$688A` needs **no** such care:
/// `$5ECA` runs ahead of `$628A`, so there the frame-entry windows already are what
/// the machine reads.
pub fn shrapnel_hits_flier(
    shrapnel: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    frag_bitmap: &[u8; 10],
    flier_bitmaps: &[[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
) -> Option<u8> {
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = shrapnel.x_column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 && xdiff != 0xff {
            continue;
        }
        let dy = shrapnel.y.wrapping_sub(flier.old_y);
        let (xrow, yrow) = if dy >= 0xfc {
            (dy.wrapping_neg(), 0)
        } else if dy >= 10 {
            continue;
        } else {
            (0, dy)
        };
        // `10 * yrow + xdiff` — the machine's row stride, signed: -1 only
        // for yrow 0 with xdiff -1.
        let offset = i16::from(yrow) * 10 + i16::from(xdiff as i8);
        let window = &flier_bitmaps[slot];
        // Fragment byte under test: even at the first test, odd at the
        // second (the fragment row is two bytes wide).
        let mut frag_byte = xrow as usize * 2;
        let mut step = 0i16;
        loop {
            // First test — skipped when the initial offset is negative.
            if offset >= 0 {
                let index = (offset + 4 * step) as usize;
                if frag_bitmap[frag_byte] & 0x7f & window[index] != 0 {
                    return Some(slot as u8);
                }
            }
            frag_byte += 1;
            // Second test — skipped at the "right edge" (offset 3).
            if offset != 3 {
                let index = (offset + 4 * step + 1) as usize;
                if frag_bitmap[frag_byte] & 0x7f & window[index] != 0 {
                    return Some(slot as u8);
                }
            }
            frag_byte += 1;
            // Row advance: flier offset +4, fragment byte +2; the sweep
            // ends when the flier offset walks past 40 or the fragment
            // past its 10 bytes.
            let next_offset = offset + 4 * (step + 1);
            if next_offset >= 40 || frag_byte >= 10 {
                break;
            }
            step += 1;
        }
    }
    None
}

/// Bytes of the flier sub-image the `$688A` shell test can touch.
///
/// The sub-image is 4 bytes × 10 rows, and the shell test's offset
/// `dy * 4 + xdiff` (`dy` in `0..=9`, `xdiff` in `0..=3`) always lands
/// inside the selected sub-image — unlike the `$5552` fragment sweep, the
/// shell test never reads past the 40 bytes.
pub const FLIER_SUB_IMAGE: usize = 40;

/// `$688A`: does the shell's pixel hit a live flier?
///
/// The routine is the shell-side sibling of [`shrapnel_hits_flier`]: the
/// `$5EAC` shell update runs it behind the `$5F70` screen-probe clash and
/// after the para (`$6018`) and bomb (`$5FCF`) tests have each missed —
/// each of their carry-clear hits skips this test. Unlike the fragment
/// sweep it is a single AND per slot — no diagonal walk, no second test
/// column — and the scan stops at the first flier it hits.
///
/// Window arithmetic (all 8-bit wrapping):
/// - slot gates: `old_status != 0` and `status != 0` (the routine reads
///   `old_status` first, then `status`);
/// - `xdiff = shell column - flier.old_x_column` must be in `[0, 3]` —
///   strictly, the `$FF` (-1) acceptance the `$5552` window has is absent;
/// - `dy = shell row - flier.old_y` must be in `[0, 9]` — no window below
///   the flier's top row either, so a shell above the flier never clashes;
/// - the clash byte is `dy * 4 + xdiff` — the ×4 stride is the correct one
///   the `$5552` sweep gets wrong, so the offset always stays inside the
///   40-byte sub-image (hence [`FLIER_SUB_IMAGE`]).
///
/// The entry contract differs from the shell family's other rules: the
/// caller (`$5F84`-`$5F8E`) pre-converts the shell pixel through
/// `xc_to_pixel` (`$4FF6`, the mask) and `xc_to_byte` (`$4EDE`, the
/// column) and passes both in registers, with the row in Y. This rule
/// takes the pixel and computes both — the two agree over the whole
/// `xposn_hi` domain (pinned by the semantic-side constant test).
///
/// The flier bitmap is record-determined exactly as in `$5552`:
/// `flier_addrs` (`$641F`, indexed by `old_status` — 2 heli right, 4 heli
/// left, 6 bomber right, 8 bomber left) plus `flier_bmp_off` (`$6418`,
/// indexed by `old_x_pixel` 0..=6 — the seven sub-images at stride 40),
/// the low-byte add carrying into the high byte. Each slot's window is
/// resolved by the caller and passed in; the routine reads it through. On
/// a clash the machine retires the flier (`status <- 0`), scores +5, plays
/// sound event 8 (`$6CD5`/`$6CD6` — the witness the `$5552` tail lacks),
/// and spawns a type-2 burst at the flier's drawn position (`old_y`/`old_x`,
/// the flier's `x_velocity` and `y_velocity` — the `$5552` burst zeroes the
/// vertical velocity instead); the return is the clashing flier record
/// (0..4). The caller retires the shell on the carry-clear return
/// (`$5F91` BCC → `@DisableShell`) — the routine never writes the shell
/// record.
///
/// Wiring status: wired into the tick with its two shell siblings (see
/// [`shell_hits_para`] for what superseded the P46/P60/P61 decision), last of the
/// three ordered tests; the routine-level posture with a caller-resolved probe
/// remains
/// [`update_shells_with_collisions`](crate::updates::update_shells_with_collisions).
/// Unlike its shrapnel sibling `$5552` this test is safe to answer from
/// **frame-entry** sprite windows, because `$5ECA` runs before `$628A` re-mirrors
/// `old_status`/`old_x_pixel`; the rule is the oracle-aligned reference of the
/// window arithmetic, pinned at `$688A`.
pub fn shell_hits_flier(
    shell_x_pixel: u16,
    shell_y: u8,
    fliers: &[Flier; FLIER_SLOTS],
    flier_bitmaps: &[[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS],
) -> Option<u8> {
    let mask = x_pixel_mask(shell_x_pixel);
    let column = x_pixel_to_column(shell_x_pixel);
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let xdiff = column.wrapping_sub(flier.old_x_column);
        if xdiff >= 4 {
            continue;
        }
        let dy = shell_y.wrapping_sub(flier.old_y);
        if dy >= 10 {
            continue;
        }
        let offset = dy as usize * 4 + xdiff as usize;
        if flier_bitmaps[slot][offset] & mask != 0 {
            return Some(slot as u8);
        }
    }
    None
}

/// NMOS 6502 decimal `ADC`, matching `mos6502-core` bit for bit (including
/// invalid BCD nibbles, which stay observable in corrupt snapshots).
fn adc_decimal(a: u8, b: u8, carry: bool) -> (u8, bool) {
    let mut lo = i32::from(a & 0x0f) + i32::from(b & 0x0f) + i32::from(carry);
    let mut hi = i32::from(a >> 4) + i32::from(b >> 4);
    if lo > 9 {
        hi += 1;
        lo += 6;
    }
    if hi > 9 {
        hi += 6;
    }
    let carry_out = hi > 0x0f;
    ((((hi << 4) | (lo & 0x0f)) & 0xff) as u8, carry_out)
}

/// NMOS 6502 decimal `SBC`, matching `mos6502-core` bit for bit.
fn sbc_decimal(a: u8, b: u8, carry: bool) -> (u8, bool) {
    let mut lo = i32::from(a & 0x0f) - i32::from(b & 0x0f) - i32::from(!carry);
    let mut hi = i32::from(a >> 4) - i32::from(b >> 4);
    if lo < 0 {
        lo += 10;
        hi -= 1;
    }
    let carry_out = if hi < 0 {
        hi += 10;
        false
    } else {
        true
    };
    ((((hi << 4) | lo) & 0xff) as u8, carry_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn para(status: u8, old_status: u8, x: u8, y: u8, old_y: u8) -> Para {
        Para {
            status,
            old_status,
            x,
            y,
            old_y,
        }
    }

    fn bomb(old_status: u8, old_x_lo: u8, old_x_hi: u8, old_y: u8, status: u8) -> Bomb {
        Bomb {
            old_status,
            old_x_lo,
            old_x_hi,
            old_y,
            status,
            ..Bomb::default()
        }
    }

    fn shrapnel(x_column: u8, y: u8) -> Shrapnel {
        Shrapnel {
            x_column,
            y,
            status: 3,
            ..Shrapnel::default()
        }
    }

    fn para_slot(para: Para) -> [Para; PARA_SLOTS] {
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para;
        paras
    }

    fn flier(old_status: u8, old_y: u8, old_x_column: u8, old_x_pixel: u8, status: u8) -> Flier {
        Flier {
            old_status,
            old_y,
            old_x_column,
            old_x_pixel,
            status,
            x_velocity: 1,
            ..Flier::default()
        }
    }

    fn flier_slots(flier: Flier) -> [Flier; FLIER_SLOTS] {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier;
        fliers
    }

    #[test]
    fn bcd_score_adds_like_the_original() {
        let cases = [
            (0, 0, 0),
            (1, 9, 10),
            (56, 1234, 1290),
            (9999, 1, 0),
            (9950, 60, 10),
            (1234, 8765, 9999),
        ];
        for (cur, delta, want) in cases {
            let got = add_score(Bcd16::from_value(cur), Bcd16::from_value(delta));
            assert_eq!(got.value(), want, "{cur} + {delta}");
            assert!(got.is_valid());
        }
    }

    #[test]
    fn bcd_score_subtracts_and_clamps() {
        let cases = [
            (100, 40, 60),
            (1000, 999, 1),
            (5, 10, 0),
            (0, 0, 0),
            (9999, 1, 9998),
            (100, 100, 0),
        ];
        for (cur, delta, want) in cases {
            let got = subtract_score_clamped(Bcd16::from_value(cur), Bcd16::from_value(delta));
            assert_eq!(got.value(), want, "{cur} - {delta}");
            assert!(got.is_valid());
        }
    }

    #[test]
    fn drop_gates_follow_the_mode_flags() {
        let mut s = DomainSnapshot::default();
        assert!(para_drop_gate_open(&s));
        assert!(flier_create_gate_open(&s));
        assert!(!bomb_drop_gate_open(&s));

        s.sabotage_side = 1;
        assert!(!para_drop_gate_open(&s));
        assert!(!flier_create_gate_open(&s));

        s.sabotage_side = 0;
        s.delay_counter = 3;
        assert!(!para_drop_gate_open(&s));
        assert!(!flier_create_gate_open(&s));

        s.delay_counter = 0;
        s.bomber_mode = 1;
        assert!(!para_drop_gate_open(&s));
        assert!(flier_create_gate_open(&s));
        assert!(!bomb_drop_gate_open(&s));

        s.bomb_drop_counter = 4;
        assert!(bomb_drop_gate_open(&s));
    }

    #[test]
    fn gun_turn_is_limited_to_four_units() {
        assert_eq!(gun_turn_step(10, 10), 10);
        assert_eq!(gun_turn_step(10, 20), 14);
        assert_eq!(gun_turn_step(10, 3), 6);
        assert_eq!(gun_turn_step(50, 4), 46);
        assert_eq!(gun_turn_step(0, 0x7f), 4);
        assert_eq!(gun_turn_step(0, 0x80), 0xfc);
        assert_eq!(gun_turn_step(5, 0xfa), 1);
        for current in 0..=255u8 {
            for desired in 0..=255u8 {
                let next = gun_turn_step(current, desired);
                let step = i16::from(next) - i16::from(current);
                assert!((-4..=4).contains(&(step as i8)), "{current}->{desired}");
            }
        }
    }

    #[test]
    fn keyboard_adjustment_clamps_to_the_playable_arc() {
        assert_eq!(adjust_gun_angle(40, 0xc4), Some(46));
        assert_eq!(adjust_gun_angle(48, 0xc4), Some(52));
        assert_eq!(adjust_gun_angle(52, 0xc4), Some(52));
        assert_eq!(adjust_gun_angle(40, 0xc6), Some(34));
        assert_eq!(adjust_gun_angle(6, 0xc6), Some(4));
        assert_eq!(adjust_gun_angle(4, 0xc6), Some(4));
        assert_eq!(adjust_gun_angle(28, b' ' | 0x80), None);
    }

    #[test]
    fn para_pair_needs_same_column_and_overlapping_rows() {
        let drawn = para(1, 1, 10, 100, 100);
        assert!(para_pair_collision(&drawn, 0, &para(1, 1, 10, 109, 109), 5));
        assert!(para_pair_collision(&drawn, 0, &para(1, 1, 10, 96, 96), 5));
        assert!(!para_pair_collision(
            &drawn,
            0,
            &para(1, 1, 10, 110, 110),
            5
        ));
        assert!(!para_pair_collision(&drawn, 0, &para(1, 1, 10, 95, 95), 5));
        assert!(!para_pair_collision(
            &drawn,
            0,
            &para(1, 1, 11, 100, 100),
            5
        ));
        assert!(!para_pair_collision(&drawn, 0, &drawn, 0));
        assert!(!para_pair_collision(
            &drawn,
            0,
            &para(0xff, 0xff, 10, 100, 100),
            5
        ));
    }

    #[test]
    fn shell_para_window_uses_old_row_and_body_mask() {
        // Column 2 holds pixels 7..13 (masks 0x01..0x40).
        let p = para(1, 1, 2, 50, 50);
        // Row 0 mask is 0x1c (bits 2..4): pixels 9, 10, 11 hit.
        assert!(!shell_hits_para(7, 50, &p));
        assert!(!shell_hits_para(8, 50, &p));
        assert!(shell_hits_para(9, 50, &p));
        assert!(shell_hits_para(10, 50, &p));
        assert!(shell_hits_para(11, 50, &p));
        assert!(!shell_hits_para(12, 50, &p));
        // Row window is [-4, +9] rows around the old row.
        assert!(shell_hits_para(8, 59, &p));
        assert!(!shell_hits_para(8, 60, &p));
        assert!(!shell_hits_para(8, 49, &p));
        assert!(!shell_hits_para(15, 50, &p));
        // Free fall only collides from offset 4; row 4 mask is 0x2a.
        let f = para(0xff, 0xff, 2, 50, 50);
        assert!(!shell_hits_para(8, 50, &f));
        assert!(!shell_hits_para(8, 53, &f));
        assert!(shell_hits_para(8, 54, &f));
    }

    #[test]
    fn shell_bomb_window_uses_sprite_rows() {
        // Bomb row 0 is b8 80 fc 80 fc 80 b8 80 (bits 3..5 set).
        let b = bomb(1, 0, 2, 50, 1);
        assert!(shell_hits_bomb(10, 50, &b));
        assert!(shell_hits_bomb(11, 50, &b));
        assert!(shell_hits_bomb(12, 50, &b));
        assert!(!shell_hits_bomb(9, 50, &b));
        assert!(!shell_hits_bomb(13, 50, &b));
        // Row window is [0, 3] relative to the old row.
        assert!(shell_hits_bomb(10, 53, &b));
        assert!(!shell_hits_bomb(10, 54, &b));
        assert!(!shell_hits_bomb(10, 49, &b));
        // dy=1 selects row 2 (fc): pixel 9 (mask 0x04) hits.
        assert!(shell_hits_bomb(9, 51, &b));
        // Only two adjacent columns are considered.
        assert!(!shell_hits_bomb(17, 50, &b));
        assert!(!shell_hits_bomb(21, 50, &b));
        assert!(!shell_hits_bomb(10, 50, &bomb(0, 0, 2, 50, 0)));
    }

    #[test]
    fn shrapnel_para_sweep_is_diagonal_and_column_selected() {
        // Chute para at column 2, old row 50; fragment column 2, row 50
        // → dx = 0, dy = 0: fragment row k meets para_img row k.
        let paras = para_slot(para(1, 1, 2, 50, 50));
        let shrp = shrapnel(2, 50);
        // A zero bitmap never clashes.
        assert_eq!(shrapnel_hits_para(&shrp, &paras, &[0; 10]), None);
        // Row 0, column 0, bit 2 matches para_img row 0 ($1c): chute pop.
        let mut bitmap = [0; 10];
        bitmap[0] = 0x04;
        assert_eq!(
            shrapnel_hits_para(&shrp, &paras, &bitmap),
            Some(ShrapnelParaHit::ChutePop { slot: 0 })
        );
        // dx = 1 selects the odd bitmap byte (fragment row 0, column 1);
        // with dx = 0 the even byte must stay clean for a miss.
        bitmap[0] = 0;
        bitmap[1] = 0x04;
        let shifted = para_slot(para(1, 1, 3, 50, 50));
        assert_eq!(
            shrapnel_hits_para(&shrp, &shifted, &bitmap),
            Some(ShrapnelParaHit::ChutePop { slot: 0 })
        );
        assert_eq!(shrapnel_hits_para(&shrp, &paras, &bitmap), None);
        // Fragment row 4 (para_img row 4 = $2a) is a body shot.
        bitmap[8] = 0x2a;
        assert_eq!(
            shrapnel_hits_para(&shrp, &paras, &bitmap),
            Some(ShrapnelParaHit::BodyShot { slot: 0 })
        );
        // First clashing row wins: rows 2 and 4 → the chute row 2 pops.
        bitmap[8] = 0;
        bitmap[4] = 0x2a;
        bitmap[0] = 0x04;
        assert_eq!(
            shrapnel_hits_para(&shrp, &paras, &bitmap),
            Some(ShrapnelParaHit::ChutePop { slot: 0 })
        );
    }

    #[test]
    fn shrapnel_para_windows_match_the_machine_branches() {
        let paras = para_slot(para(1, 1, 2, 50, 50));
        let shrp = shrapnel(2, 50);
        // dx gate: 0 and 1 pass, 2 and the wrap of -1 skip.
        let mut dx_bitmap = [0; 10];
        dx_bitmap[1] = 0x1c;
        assert!(shrapnel_hits_para(&shrp, &para_slot(para(1, 1, 3, 50, 50)), &dx_bitmap).is_some());
        assert_eq!(
            shrapnel_hits_para(&shrp, &para_slot(para(1, 1, 2, 50, 50)), &dx_bitmap),
            None
        );
        assert_eq!(
            shrapnel_hits_para(&shrp, &para_slot(para(1, 1, 4, 50, 50)), &dx_bitmap),
            None
        );
        assert_eq!(
            shrapnel_hits_para(&shrp, &para_slot(para(1, 1, 1, 50, 50)), &dx_bitmap),
            None
        );
        // Chute window [0, 9] ∪ [$FC, $FF]: dy = 9 checks para row 9
        // ($22) only; dy = 10 and dy = $FB skip.
        let below = shrapnel(2, 59);
        let mut bitmap = [0; 10];
        bitmap[0] = 0x1c;
        assert_eq!(shrapnel_hits_para(&below, &paras, &bitmap), None);
        bitmap[0] = 0x22;
        assert_eq!(
            shrapnel_hits_para(&below, &paras, &bitmap),
            Some(ShrapnelParaHit::BodyShot { slot: 0 })
        );
        assert_eq!(shrapnel_hits_para(&shrapnel(2, 60), &paras, &bitmap), None);
        // Para below the fragment (dy = $FF): fragment row 1 meets para
        // row 0; dy = $FB (-5) is outside the chute window.
        let mut bitmap2 = [0; 10];
        bitmap2[2] = 0x1c;
        assert_eq!(
            shrapnel_hits_para(&shrapnel(2, 49), &paras, &bitmap2),
            Some(ShrapnelParaHit::ChutePop { slot: 0 })
        );
        assert_eq!(shrapnel_hits_para(&shrapnel(2, 45), &paras, &bitmap2), None);
        // Free fall (old_status bit 7): only the [0, 9] window; negative
        // dy skips. A clash still classifies by the para row.
        let free = para_slot(para(0xff, 0xff, 2, 50, 50));
        assert_eq!(shrapnel_hits_para(&shrapnel(2, 49), &free, &bitmap2), None);
        bitmap2[0] = 0x1c;
        assert_eq!(
            shrapnel_hits_para(&shrapnel(2, 50), &free, &bitmap2),
            Some(ShrapnelParaHit::ChutePop { slot: 0 })
        );
        bitmap2[0] = 0x22;
        assert_eq!(
            shrapnel_hits_para(&shrapnel(2, 59), &free, &bitmap2),
            Some(ShrapnelParaHit::BodyShot { slot: 0 })
        );
        // Slot gates: status 0 or old_status 0 skip the slot.
        let mut bitmap = [0; 10];
        bitmap[0] = 0x1c;
        assert_eq!(
            shrapnel_hits_para(&shrp, &para_slot(para(0, 1, 2, 50, 50)), &bitmap),
            None
        );
        assert_eq!(
            shrapnel_hits_para(&shrp, &para_slot(para(1, 0, 2, 50, 50)), &bitmap),
            None
        );
    }

    #[test]
    fn shrapnel_para_scan_stops_at_the_first_clashing_slot() {
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 1, 2, 50, 50);
        paras[1] = para(1, 1, 2, 50, 50);
        let shrp = shrapnel(2, 50);
        let mut bitmap = [0; 10];
        bitmap[0] = 0x1c;
        assert_eq!(
            shrapnel_hits_para(&shrp, &paras, &bitmap),
            Some(ShrapnelParaHit::ChutePop { slot: 0 })
        );
        // Slot 0 out of the x window → the scan reaches slot 1.
        paras[0] = para(1, 1, 4, 50, 50);
        assert_eq!(
            shrapnel_hits_para(&shrp, &paras, &bitmap),
            Some(ShrapnelParaHit::ChutePop { slot: 1 })
        );
    }

    #[test]
    fn a_para_that_passes_the_column_gate_steals_the_column_from_the_records_behind_it() {
        // Machine evidence: word `$A5A5`, frame 3479, the `$52EE` update pass at
        // cursor `$52E5 = $04`. The fragment in slot 13's burst sits at column
        // `$07`, row `$3d`; the para table at that instant read
        // `$436D..$4371` = status, old_status, x, y, old_y.
        //
        // 证了什么: `$5498` parks the fragment column in `$87`, and `$54B5`
        // re-parks the *dx of the first record that passed the `CMP #$02` gate*
        // there. Para 0 passes the gate with dx = 0 and only then fails the dy
        // window, but the store has already happened, so para 2 -- one column
        // away from the fragment, with a real clash in its window -- is measured
        // against the stale 0 and skipped. The machine answers **no hit** here.
        // 没证什么: not the burst's slot allocation or the fragment bitmap (the
        // window bytes below are the machine's own `$76..$7F` read, byte for
        // byte); not the `$5552` flier sibling, which may share this quirk and
        // has not been measured.
        let bits = [0x80, 0x80, 0x80, 0x8d, 0x80, 0x8e, 0x80, 0x8c, 0x80, 0x80];
        let frag = Shrapnel {
            status: 4,
            x_pixel_x8: 0x33,
            ..shrapnel(0x07, 0x3d)
        };
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0x7f, 0x7f, 0x07, 0x8e, 0x8d);
        paras[1] = para(0x7f, 0x7f, 0x18, 0x79, 0x78);
        paras[2] = para(0x87, 0x88, 0x08, 0x3f, 0x3c);
        paras[3] = para(0x7f, 0x7f, 0x19, 0x64, 0x63);
        // Arm A: the machine's answer for this exact frame.
        assert_eq!(shrapnel_hits_para(&frag, &paras, &bits), None);
        // Arm B: retire para 0 and the *same* para 2 clashes -- chute row 2,
        // `bits[3] = $8d & $60AE+2 = $7f = $0d`. So the mechanism is the stale
        // register, not "this fragment never hits".
        paras[0] = Para::default();
        assert_eq!(
            shrapnel_hits_para(&frag, &paras, &bits),
            Some(ShrapnelParaHit::ChutePop { slot: 2 })
        );
        // Arm C: the old_status gate at `$54AC` sits *before* the store, so a
        // para that dies there leaves the fragment column intact for the rest.
        paras[0] = para(0x7f, 0x00, 0x07, 0x8e, 0x8d);
        assert_eq!(
            shrapnel_hits_para(&frag, &paras, &bits),
            Some(ShrapnelParaHit::ChutePop { slot: 2 })
        );
    }

    #[test]
    fn flier_sweep_follows_the_machine_window() {
        // Flier at column 2, old row 50; fragment column 2, row 50 →
        // xdiff = 0, dy = 0: offset 0, fragment row 0 against window bytes
        // 0 and 1.
        let fliers = flier_slots(flier(2, 50, 2, 0, 1));
        let shrp = shrapnel(2, 50);
        let window = [0u8; FLIER_BMP_WINDOW];
        // A zero window never clashes.
        assert_eq!(
            shrapnel_hits_flier(&shrp, &fliers, &[0; 10], &[window; FLIER_SLOTS]),
            None
        );
        // First test: fragment column 0 against window byte 0.
        let mut bitmap = [0; 10];
        bitmap[0] = 0x04;
        let mut win_first = window;
        win_first[0] = 0x04;
        assert_eq!(
            shrapnel_hits_flier(&shrp, &fliers, &bitmap, &[win_first; FLIER_SLOTS]),
            Some(0)
        );
        // Second test: fragment column 1 against window byte 1; with the
        // first test column clean, only the second test can clash.
        bitmap[0] = 0;
        bitmap[1] = 0x04;
        let mut win_second = window;
        win_second[1] = 0x04;
        assert_eq!(
            shrapnel_hits_flier(&shrp, &fliers, &bitmap, &[win_second; FLIER_SLOTS]),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(&shrp, &fliers, &bitmap, &[win_first; FLIER_SLOTS]),
            None
        );
        // The ×10 stride: dy = 1 starts at window byte 10 and steps by 4 —
        // bytes 10/11, 14/15, 18/19, …; byte 12 is never read, and a model
        // stepping by 2 would clash there instead of missing.
        let below = shrapnel(2, 51);
        let mut bitmap = [0; 10];
        bitmap[2] = 0x7f;
        let mut win_stride = window;
        win_stride[12] = 0x7f;
        assert_eq!(
            shrapnel_hits_flier(&below, &fliers, &bitmap, &[win_stride; FLIER_SLOTS]),
            None
        );
        // Window byte 14 is the second step's first test (fragment row 1,
        // column 0) — the clash the stride produces.
        win_stride[12] = 0;
        win_stride[14] = 0x7f;
        assert_eq!(
            shrapnel_hits_flier(&below, &fliers, &bitmap, &[win_stride; FLIER_SLOTS]),
            Some(0)
        );
        // Offset 3 ("right edge"): the second test is skipped every step —
        // forcing window byte 4 (the second test column) must miss, while
        // byte 3 (the first test) hits.
        let shifted = shrapnel(5, 50);
        let mut win_edge = window;
        win_edge[4] = 0x7f;
        bitmap = [0; 10];
        bitmap[1] = 0x7f;
        assert_eq!(
            shrapnel_hits_flier(&shifted, &fliers, &bitmap, &[win_edge; FLIER_SLOTS]),
            None
        );
        win_edge[3] = 0x7f;
        bitmap[0] = 0x7f;
        assert_eq!(
            shrapnel_hits_flier(&shifted, &fliers, &bitmap, &[win_edge; FLIER_SLOTS]),
            Some(0)
        );
        // Flier below (dy = $FF): fragment row 1 meets flier row 0. With
        // xdiff = -1 the initial offset is -1: the first test is skipped
        // and the second walks window bytes 0, 4, 8, … against fragment
        // bytes 3, 5, 7, …
        let mut win_below = window;
        win_below[0] = 0x7f;
        let mut bitmap = [0; 10];
        bitmap[3] = 0x7f;
        assert_eq!(
            shrapnel_hits_flier(
                &shrapnel(1, 49),
                &fliers,
                &bitmap,
                &[win_below; FLIER_SLOTS]
            ),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(
                &shrapnel(2, 49),
                &fliers,
                &bitmap,
                &[win_below; FLIER_SLOTS]
            ),
            None
        );
    }

    #[test]
    fn flier_window_gate_is_minus_one_to_three() {
        let fliers = flier_slots(flier(2, 50, 2, 0, 1));
        // A full window plus both fragment columns: every accepted xdiff
        // reaches the sweep and clashes; only the gate rejects.
        let win = [0x7f; FLIER_BMP_WINDOW];
        let mut bitmap = [0; 10];
        bitmap[0] = 0x7f;
        bitmap[1] = 0x7f;
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(2, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(1, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(3, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(4, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(5, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(0)
        );
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(6, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            None
        );
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(0x22, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            None
        );
    }

    #[test]
    fn flier_slot_gates_and_scan_order() {
        let win = [0x7f; FLIER_BMP_WINDOW];
        let mut bitmap = [0; 10];
        bitmap[0] = 0x7f;
        // old_status 0 or status 0 skips the slot even with a full window.
        assert_eq!(
            shrapnel_hits_flier(
                &shrapnel(2, 50),
                &flier_slots(flier(0, 50, 2, 0, 1)),
                &bitmap,
                &[win; FLIER_SLOTS]
            ),
            None
        );
        assert_eq!(
            shrapnel_hits_flier(
                &shrapnel(2, 50),
                &flier_slots(flier(2, 50, 2, 0, 0)),
                &bitmap,
                &[win; FLIER_SLOTS]
            ),
            None
        );
        // First clashing flier wins; an earlier out-of-window flier lets
        // the scan reach the later slot.
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 50, 4, 0, 1);
        fliers[1] = flier(2, 50, 2, 0, 1);
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(2, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(1)
        );
        fliers[0] = flier(2, 50, 2, 0, 1);
        assert_eq!(
            shrapnel_hits_flier(&shrapnel(2, 50), &fliers, &bitmap, &[win; FLIER_SLOTS]),
            Some(0)
        );
    }

    #[test]
    fn the_flier_test_measures_every_record_against_the_fragment_s_own_column() {
        // The witness against generalising P95d's `$5491` fix to its sibling.
        //
        // 证了什么: an earlier flier that passes the x gate does **not** move the
        // column the later records are measured against — `$87` is stored once at
        // `$555C`, before the loop, and nothing in the loop rewrites it. Under the
        // `$5491` behaviour both arms below would answer `None`, because the first
        // record parks `1` and `$5575 CMP #$04` then rejects the second.
        // 没证什么: not the shell's `$68C2` sibling (different pointer traffic, and
        // its own art moment is pinned elsewhere), and not the caller's slot walk —
        // see the routine's doc for why `$85` survives a burst.
        let mut bits = [0u8; 10];
        bits[0] = 0x1c;
        let frag = shrapnel(5, 60);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        // Slot 0 passes the x gate (dx = 1) and only then dies in the y window
        // (dy = 11): the machine's `$5580 STA $8B` runs, `$87` does not.
        fliers[0] = flier(2, 49, 4, 0, 2);
        // Slot 1 sits one column closer: dx = 0 and dy = 0 pair fragment byte 0
        // with window byte 0.
        fliers[1] = flier(2, 60, 5, 0, 2);
        let mut windows = [[0u8; FLIER_BMP_WINDOW]; FLIER_SLOTS];
        windows[1][0] = 0x1c;
        assert_eq!(
            shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            Some(1)
        );
        // Arm B: slot 0 now passes both gates and fails only because its sprite
        // window is dark — the sweep runs and finds nothing, and slot 1 is still
        // measured against the fragment's own column.
        fliers[0] = flier(2, 60, 4, 0, 2);
        assert_eq!(
            shrapnel_hits_flier(&frag, &fliers, &bits, &windows),
            Some(1)
        );
    }

    #[test]
    fn flier_shot_windows_are_zero_based() {
        // Flier at column 2, old row 50; shell pixel 7 → column 2, mask $01.
        let fliers = flier_slots(flier(2, 50, 2, 0, 1));
        let windows = [[0xffu8; FLIER_SUB_IMAGE]; FLIER_SLOTS];
        // xdiff 0..=3 all pass the x gate; 4 and the $FF wrap fail — no
        // -1 special case, unlike the $5552 window.
        assert_eq!(shell_hits_flier(7, 50, &fliers, &windows), Some(0));
        assert_eq!(shell_hits_flier(14, 50, &fliers, &windows), Some(0));
        assert_eq!(shell_hits_flier(21, 50, &fliers, &windows), Some(0));
        assert_eq!(shell_hits_flier(28, 50, &fliers, &windows), Some(0));
        assert_eq!(shell_hits_flier(35, 50, &fliers, &windows), None);
        assert_eq!(shell_hits_flier(1, 50, &fliers, &windows), None);
        // dy 0..=9 pass; 10 and the negative wraps fail — no window below
        // the flier's top row, unlike the $5552 [$FC, $FF] branch.
        for dy in 0..=9u8 {
            assert_eq!(
                shell_hits_flier(7, 50 + dy, &fliers, &windows),
                Some(0),
                "dy={dy}"
            );
        }
        assert_eq!(shell_hits_flier(7, 60, &fliers, &windows), None);
        assert_eq!(shell_hits_flier(7, 49, &fliers, &windows), None);
        assert_eq!(shell_hits_flier(7, 46, &fliers, &windows), None);
    }

    #[test]
    fn flier_shot_offset_uses_the_stride_four() {
        // dy = 1, xdiff = 0 → offset 4 — not 10, the stride bug $5552 has.
        let fliers = flier_slots(flier(2, 50, 2, 0, 1));
        let mut win = [0u8; FLIER_SUB_IMAGE];
        win[4] = 0x01;
        assert_eq!(
            shell_hits_flier(7, 51, &fliers, &[win; FLIER_SLOTS]),
            Some(0)
        );
        win[4] = 0;
        win[10] = 0x01;
        assert_eq!(shell_hits_flier(7, 51, &fliers, &[win; FLIER_SLOTS]), None);
        // The AND is a single bitwise test: the shell's mask bit ($01 at
        // pixel 7) against the clash byte — a byte missing the bit misses
        // even when non-zero.
        win[10] = 0;
        win[4] = 0x02;
        assert_eq!(shell_hits_flier(7, 51, &fliers, &[win; FLIER_SLOTS]), None);
        // Pixel 8 (column 2, mask $02) clashes with the same byte.
        assert_eq!(
            shell_hits_flier(8, 51, &fliers, &[win; FLIER_SLOTS]),
            Some(0)
        );
        // xdiff enters the offset: dy = 0, xdiff = 1 (pixel 14 → column 3)
        // reads offset 1, not 4.
        win[4] = 0;
        win[1] = 0x01;
        assert_eq!(
            shell_hits_flier(14, 50, &fliers, &[win; FLIER_SLOTS]),
            Some(0)
        );
        win[1] = 0;
        win[4] = 0x01;
        assert_eq!(shell_hits_flier(14, 50, &fliers, &[win; FLIER_SLOTS]), None);
    }

    #[test]
    fn flier_shot_scan_stops_at_first_hit() {
        // Slot gates: an inactive slot never clashes, even with a full
        // window (old_status read first, then status — the same pair as
        // $5552).
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(0, 50, 2, 0, 1);
        fliers[1] = flier(2, 50, 2, 0, 0);
        let windows = [[0xffu8; FLIER_SUB_IMAGE]; FLIER_SLOTS];
        assert_eq!(shell_hits_flier(7, 50, &fliers, &windows), None);
        // First hit wins when both slots clash.
        fliers[0] = flier(2, 50, 2, 0, 1);
        fliers[1] = flier(4, 50, 2, 0, 1);
        assert_eq!(shell_hits_flier(7, 50, &fliers, &windows), Some(0));
        // The scan continues past a non-clashing slot: slot 0's window is
        // clean, slot 1's clash byte hits the mask.
        let mut windows = [[0u8; FLIER_SUB_IMAGE]; FLIER_SLOTS];
        windows[1][0] = 0x01;
        assert_eq!(shell_hits_flier(7, 50, &fliers, &windows), Some(1));
    }

    #[test]
    fn pixel_helpers_match_the_tables() {
        assert_eq!(x_pixel_to_column(0), 1);
        assert_eq!(x_pixel_to_column(6), 1);
        assert_eq!(x_pixel_to_column(7), 2);
        assert_eq!(x_pixel_to_column(279), 40);
        assert_eq!(x_pixel_mask(0), 1);
        assert_eq!(x_pixel_mask(6), 0x40);
        assert_eq!(x_pixel_mask(7), 1);
        assert_eq!(x_pixel_mask(279), 0x40);
    }

    #[test]
    fn difficulty_tables_are_indexed_by_difficulty() {
        assert_eq!(table_at(&PARA_THRESHOLDS, 0), 0x50);
        assert_eq!(table_at(&PARA_THRESHOLDS, 5), 0xfe);
        assert_eq!(table_at(&FLIER_THRESHOLDS, 3), 0xae);
        assert_eq!(table_at(&FLIER_ROWS, 5), 0x4a);
    }

    #[test]
    fn promote_high_score_copies_a_beating_or_tying_score() {
        // A higher score replaces the stored high.
        assert_eq!(
            promote_high_score(Bcd16::new(0x34, 0x12), Bcd16::new(0x00, 0x00)),
            Bcd16::new(0x34, 0x12)
        );
        // A lower one leaves it alone.
        assert_eq!(
            promote_high_score(Bcd16::new(0x12, 0x00), Bcd16::new(0x99, 0x09)),
            Bcd16::new(0x99, 0x09)
        );
        // A tie falls through to the copy (the second CMP's equal case).
        assert_eq!(
            promote_high_score(Bcd16::new(0x05, 0x01), Bcd16::new(0x05, 0x01)),
            Bcd16::new(0x05, 0x01)
        );
        // The high byte decides first: `$00FF` loses to `$0100` even though
        // the decimal decode of `$00FF` (165) exceeds `$0100` (100) — the
        // byte compare is the machine's, not the decode's.
        assert_eq!(
            promote_high_score(Bcd16::new(0xff, 0x00), Bcd16::new(0x00, 0x01)),
            Bcd16::new(0x00, 0x01)
        );
    }

    #[test]
    fn promote_high_score_compares_bytes_not_decimal_values() {
        // Invalid BCD: the machine's CMP orders raw bytes, and the decode
        // of `$9A` (100) equals the decode of `$A0` (100) — value() cannot
        // tell the pair apart, the byte compare keeps the higher byte.
        assert_eq!(
            promote_high_score(Bcd16::new(0x9a, 0x00), Bcd16::new(0xa0, 0x00)),
            Bcd16::new(0xa0, 0x00)
        );
        assert_eq!(
            Bcd16::new(0x9a, 0x00).value(),
            Bcd16::new(0xa0, 0x00).value()
        );
        // The low byte breaks a high-byte tie the same raw way.
        assert_eq!(
            promote_high_score(Bcd16::new(0x0a, 0x00), Bcd16::new(0x99, 0x00)),
            Bcd16::new(0x99, 0x00)
        );
    }
}
