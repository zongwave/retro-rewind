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

use crate::entities::{Bomb, Para, Shrapnel};
use crate::score::Bcd16;
use crate::state::{DomainSnapshot, PARA_SLOTS};

/// `$440D`: paratrooper drop probability per difficulty (`/256`).
pub const PARA_THRESHOLDS: [u8; 6] = [0x50, 0x78, 0xa0, 0xc8, 0xe6, 0xfe];
/// `$4413`: flier creation probability per difficulty (`/256`).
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
/// Wiring status (P46 contract decision): deliberately not wired into the
/// tick. The machine's hit test reads the rendered HIRES/sprite buffer (the
/// `$5EAC` screen probe), which has no domain contract, so `update_shells`
/// stays pure motion and the probe-hit leg stays a registered frame-level
/// divergence with its same-frame witnesses. These rules remain the
/// reference implementation of the machine's window arithmetic — oracle-
/// aligned at the routine level (`$6018`) — and wiring a geometric
/// approximation into the tick would substitute a different rule from the
/// machine's probe, against the oracle principle.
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
/// Wiring status: the same contract decision as `shell_hits_para` — not
/// wired into the tick (the screen probe is out of domain), oracle-aligned
/// at the routine level (`$5FCF`), with the probe-hit leg kept as a
/// registered frame-level divergence.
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
/// - `dx = para.x - shrapnel.x_column` must be 0 or 1;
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
/// Wiring status: the same P46 contract decision as `shell_hits_para` —
/// not wired into the tick. The update loop runs this routine only behind
/// the `$5460` screen probe (fragment pixels against the rendered HIRES)
/// plus the `status >= 3` large-fragment gate (`$5354`); the probe has no
/// domain contract, so the probe-hit leg stays a registered frame-level
/// divergence. The rule is the oracle-aligned reference of the routine's
/// window arithmetic, pinned at the routine level (`$5491`).
pub fn shrapnel_hits_para(
    shrapnel: &Shrapnel,
    paras: &[Para; PARA_SLOTS],
    frag_bitmap: &[u8; 10],
) -> Option<ShrapnelParaHit> {
    for (slot, para) in paras.iter().enumerate() {
        if para.status == 0 || para.old_status == 0 {
            continue;
        }
        let dx = para.x.wrapping_sub(shrapnel.x_column);
        if dx >= 2 {
            continue;
        }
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
