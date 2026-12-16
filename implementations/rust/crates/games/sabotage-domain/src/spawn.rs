//! Shrapnel spawn allocation (`$510E-$526B`).
//!
//! [`add_shrapnel`] is the single allocation entry every explosion funnels
//! through: a para caught in its own blast, a bomb detonating, a saboteur
//! going down. The caller passes six spawn bytes on the stack; the routine
//! allocates fragments from the 14-slot shrapnel pool, stepping the 16-bit
//! RNG LCG (`$42E4`/`$42E5`) once per fragment.
//!
//! Machine-adjudicated facts (disassembly `$510E-$526B`, the post-boot RAM
//! tables mirrored below, and the entry-level differential fixture
//! `sabotage-semantic/src/domain_shrapnel_tests.rs`):
//!
//! 1. **Stack discipline.** The eight `PLA`s at the entry consume the `JSR`
//!    return address (parked in X/Y, re-pushed before the `RTS`) plus the
//!    six parameters, pushed in the order type, col_hi, col_lo, row,
//!    x-velocity bias, y-velocity bias. The two bias bytes are stored ×8
//!    (`ASL`×3); the pure function takes the raw pushed bytes and shifts
//!    them itself.
//! 2. **The count hides a carry.** The `LSR` at `$5149` leaves
//!    `rng_hi & 1` in the carry flag and the count `ADC` at `$515B`
//!    consumes it: `count = (rng_lo & 3) + count_tab[type] + (rng_hi & 1)`.
//!    The sum is at most 18, so the first fragment's RNG step provably
//!    enters with C=0.
//! 3. **Live carry chain.** The RNG step (`lo += $7B + C`, then
//!    `hi += $CF + carry`) runs on the 6502's live carry flag. Each step
//!    is two **stores** (`$5169` then `$5171`, both `STA` - no read-modify-write
//!    folding), and between the two the word in RAM holds the new low over the
//!    *stale* high; the per-store chain is [`ShrapnelSpawnResult::steps`]. The only
//!    carry that escapes a fragment body is the carry-out of the y-velocity
//!    bias `ADC` at `$5237`; it becomes the next fragment's C. A skipped
//!    (given-up) fragment leaves C=0 from its final `CPY #$03`.
//! 4. **Slot scan.** X continues from `$52E5` (the previous call's last
//!    probed slot) across fragments and calls; each probe does `INX` then
//!    wraps to 0 at ≥14; a slot is free when `status < 3`. The probe
//!    budget is 15: when exhausted, `frag_type >= 3` overwrites the last
//!    probed slot anyway, otherwise the fragment is skipped.
//! 5. **The type-4 negate quirk.** The y-negate block computes `~yvel + 1`
//!    with the carry the preceding compare left. For types 0..=3 that
//!    carry is 0 (plain two's complement), but type 4 reaches the block
//!    through `CPY #$04`/`BEQ` at `$520D-$520F`, which leaves C=1 — so
//!    type-4 y-velocity becomes `~yvel + 2`, not `~yvel + 1`. The
//!    x-negate always runs with C=0 (its `BCC` branch), so x-velocity
//!    negation is plain.
//! 6. **Old mirrors untouched.** The routine writes only the seven new
//!    per-slot fields; the `old_*` mirrors keep their previous values (the
//!    update slice must not assume they describe the spawn frame).

use crate::entities::Shrapnel;
use crate::screen::{RngStep, RngSteps, RngWriter};
use crate::state::SHRAPNEL_SLOTS;

/// Fragment-type table `$526C` — 80 bytes: 5 spawn types × 16 RNG nibbles.
/// Indexed by `(rng_lo & $0F) + type*16` after the per-fragment RNG step.
pub const FRAG_TYPE_TABLE: [u8; 80] = [
    0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02,
    0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
    0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x03, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05, 0x05, 0x06, 0x06,
    0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02,
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x01, 0x02, 0x03, 0x04,
];

/// `$52BC`: per-spawn-type y-offset mask (indexed by type, not frag_type).
pub const YPOS_MASK: [u8; 5] = [0x07, 0x03, 0x07, 0x03, 0x07];
/// `$52C1`: per-spawn-type y half threshold (negate below it).
pub const YPOS_HALF: [u8; 5] = [0x04, 0x02, 0x04, 0x02, 0x04];
/// `$52C6`: per-spawn-type x-offset mask.
pub const XPOS_MASK: [u8; 5] = [0x07, 0x07, 0x0F, 0x03, 0x07];
/// `$52CB`: per-spawn-type x half threshold (negate below it).
pub const XPOS_HALF: [u8; 5] = [0x04, 0x04, 0x08, 0x02, 0x04];
/// `$52D0`: base fragment count per spawn type.
pub const COUNT_TAB: [u8; 5] = [0x06, 0x03, 0x0B, 0x0E, 0x0E];
/// `$52D5`: velocity mask, indexed by fragment type (1..=6).
pub const VEL_MASK: [u8; 7] = [0x00, 0x0F, 0x0F, 0x07, 0x07, 0x07, 0x07];
/// `$52DC`: color sets, indexed by `(rng_lo ^ rng_hi) & 3`.
pub const COLOR_SETS: [u8; 4] = [0x07, 0x03, 0x08, 0x04];

/// The six spawn bytes the caller pushes (the pure function's parameter
/// record; see the module doc for the stack discipline).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShrapnelSpawn {
    /// `$52E2`: spawn type (the caller's A at the `JSR`); contract 0..=4.
    pub kind: u8,
    /// `$52EA`: row the fragments scatter around.
    pub row: u8,
    /// `$52E8`: low byte of the column offset.
    pub col_lo: u8,
    /// `$52E9`: high byte of the column (the starting x column).
    pub col_hi: u8,
    /// Raw x-velocity bias byte (the routine stores it ×8 into `$52EB`).
    pub x_velocity_bias_raw: u8,
    /// Raw y-velocity bias byte (the routine stores it ×8 into `$52EC`).
    pub y_velocity_bias_raw: u8,
}

/// The observable result of one `add_shrapnel` call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShrapnelSpawnResult {
    /// Final RNG state, `$42E5:$42E4` (hi:lo) — the same encoding as
    /// `DomainSnapshot::rng_state`.
    pub rng: u16,
    /// Final slot-scan position (`$52E5`), the next call's scan start.
    pub last_slot: u8,
    /// 【P198a】Every RNG store this call made, in the order it made them - two per
    /// fragment, `$5169` low then `$5171` high, each carrying the word as that store
    /// left it. A pure function cannot date its own draws: it has no page, so it
    /// hands the chain to its caller, which either holds the page and places it with
    /// [`crate::screen::Screen::note_rng_steps`] (the gun-explode call) or names the
    /// gap it cannot close. At most thirty-six entries ([`RngSteps`] doc).
    pub steps: RngSteps,
}

/// `$510E-$526B`: allocate shrapnel fragments of `spawn.kind` around
/// (col_hi, col_lo, row) into the 14-slot pool.
///
/// `rng` is the `$42E5:$42E4` state (hi:lo) and `prev_slot` the `$52E5`
/// scan cursor; both come back through [`ShrapnelSpawnResult`]. Only the
/// seven new per-slot fields are written — the `old_*` mirrors keep their
/// values (machine fact 6).
pub fn add_shrapnel(
    slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    prev_slot: u8,
    spawn: &ShrapnelSpawn,
) -> ShrapnelSpawnResult {
    let kind = spawn.kind as usize;
    // Contract: callers pass types 0..=4; COUNT_TAB has five entries and an
    // out-of-range kind panics on the table index rather than silently
    // reading RAM (same discipline as the bomb velocity index).
    debug_assert!(spawn.kind <= 4, "shrapnel spawn kind out of table");

    let mut rng_lo = (rng & 0xFF) as u8;
    let mut rng_hi = (rng >> 8) as u8;

    // $5146: color mode — (rng_hi >> 1) & 3 selects one-color ($01) or
    // per-fragment color ($FF).
    let mut color_mode: u8 = if (rng_hi >> 1) & 3 != 0 { 1 } else { 0xFF };
    let mut color_tmp = 0u8;

    // $5153: fragment count. The +(rng_hi & 1) is the carry the LSR at
    // $5149 left in the flag (machine fact 2); the sum never exceeds 18,
    // so the first fragment enters the RNG step with C=0.
    let mut remaining = (rng_lo & 3) + COUNT_TAB[kind] + (rng_hi & 1);

    let mut slot_cursor = prev_slot;
    // C for the next fragment's RNG step (machine fact 3).
    let mut carry = false;
    // 【P198a】the per-store chain handed back through the result; `detail` is the
    // store ordinal within this call (machine facts 2 and 3 cap it at 36).
    let mut steps = RngSteps::EMPTY;
    let mut store_ordinal = 0u8;

    loop {
        // $5164: RNG step on the live carry chain. The high byte the low store
        // lands over is still the *previous* iteration's.
        let stale_hi = rng_hi;
        let sum_lo = rng_lo as u16 + 0x7B + carry as u16;
        rng_lo = sum_lo as u8;
        // $5169: STA $42E4.
        steps.push(RngStep {
            writer: RngWriter::ShrapnelBurst,
            detail: store_ordinal,
            rng_after: (u16::from(stale_hi) << 8) | u16::from(rng_lo),
        });
        store_ordinal += 1;
        let sum_hi = rng_hi as u16 + 0xCF + (sum_lo > 0xFF) as u16;
        rng_hi = sum_hi as u8;
        // $5171: STA $42E5.
        steps.push(RngStep {
            writer: RngWriter::ShrapnelBurst,
            detail: store_ordinal,
            rng_after: (u16::from(rng_hi) << 8) | u16::from(rng_lo),
        });
        store_ordinal += 1;

        // $5174: fragment type from the post-step RNG nibble.
        let index = (rng_lo & 0x0F) as usize + kind * 16;
        let frag_type = FRAG_TYPE_TABLE[index];

        // $5182: 15-probe slot scan (machine fact 4).
        let mut budget = 0x0Fu8;
        let mut used_slot: Option<usize> = None;
        loop {
            slot_cursor = slot_cursor.wrapping_add(1);
            if slot_cursor >= SHRAPNEL_SLOTS as u8 {
                slot_cursor = 0;
            }
            if slots[slot_cursor as usize].status < 3 {
                used_slot = Some(slot_cursor as usize);
                break;
            }
            budget = budget.wrapping_sub(1);
            if budget == 0 {
                if frag_type >= 3 {
                    used_slot = Some(slot_cursor as usize);
                }
                break;
            }
        }

        if let Some(slot) = used_slot {
            // $519F: claim the slot with the fragment type.
            slots[slot].status = frag_type;

            // $51A4: x-velocity from the RNG high byte.
            let mut x_velocity = rng_hi & VEL_MASK[frag_type as usize];
            // $51AD: y-velocity — the ROL's result is discarded by the LDA
            // that follows; only its carry-out (rng_hi bit 7, independent
            // of the path flag) seeds the first ROR. Four chained RORs run
            // through rng_lo.
            let mut rotated = rng_lo;
            let mut rot_carry = rng_hi >> 7;
            for _ in 0..4 {
                let next_carry = rotated & 1;
                rotated = (rot_carry << 7) | (rotated >> 1);
                rot_carry = next_carry;
            }
            let mut y_velocity = rotated & VEL_MASK[frag_type as usize];

            // $51BE: spawn types >= 3 double both velocities.
            if spawn.kind >= 3 {
                y_velocity = y_velocity.wrapping_mul(2);
                x_velocity = x_velocity.wrapping_mul(2);
            }

            // $51CB: x column/offset from the post-step RNG mix.
            let mix = rng_lo ^ rng_hi;
            let x_off = mix & XPOS_MASK[kind];
            if x_off < XPOS_HALF[kind] {
                // $51E3: negate x-velocity (C=0 from the CMP — plain).
                x_velocity = x_velocity.wrapping_neg();
            }
            let x_total = x_off.wrapping_add(spawn.col_lo);
            slots[slot].x_column = spawn.col_hi.wrapping_add(x_total / 7);
            slots[slot].x_pixel_x8 = (x_total % 7) * 8;

            // $5205: y offset; type 4 always negates y-velocity — with the
            // CPY #$04 carry still set, so ~yvel + 2 (machine fact 5).
            let y_off = (mix >> 4) & YPOS_MASK[kind];
            slots[slot].y = y_off.wrapping_add(spawn.row);
            if spawn.kind == 4 {
                y_velocity = (!y_velocity).wrapping_add(2);
            } else if y_off < YPOS_HALF[kind] {
                y_velocity = y_velocity.wrapping_neg();
            }

            // $5229: biases. The y-bias ADC's carry-out is the only carry
            // that escapes the body (machine fact 3).
            x_velocity = x_velocity.wrapping_add(spawn.x_velocity_bias_raw.wrapping_mul(8));
            let (y_with_bias, bias_carry) =
                y_velocity.overflowing_add(spawn.y_velocity_bias_raw.wrapping_mul(8));
            y_velocity = y_with_bias;
            carry = bias_carry;
            slots[slot].x_velocity = x_velocity;
            slots[slot].y_velocity = y_velocity;

            // $523D: color cycling — $01 mode keeps one color, $FF mode
            // recomputes while the counter is nonzero.
            if color_mode != 0 {
                color_mode = color_mode.wrapping_sub(1);
                color_tmp = COLOR_SETS[((rng_lo ^ rng_hi) & 3) as usize];
            }
            slots[slot].color = color_tmp;
        } else {
            // Give-up path: the CPY #$03 at $5198 left C=0 (frag_type < 3).
            carry = false;
        }

        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }

    ShrapnelSpawnResult {
        rng: u16::from(rng_lo) | (u16::from(rng_hi) << 8),
        last_slot: slot_cursor,
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn(kind: u8) -> ShrapnelSpawn {
        ShrapnelSpawn {
            kind,
            ..ShrapnelSpawn::default()
        }
    }

    fn full_board(slots: &mut [Shrapnel; SHRAPNEL_SLOTS]) {
        for slot in slots.iter_mut() {
            *slot = Shrapnel {
                status: 3,
                ..Shrapnel::default()
            };
        }
    }

    #[test]
    fn the_count_carries_the_lsr_bit() {
        // count = (rng_lo & 3) + count_tab[0] + (rng_hi & 1): the hi-byte
        // parity bit adds one fragment even though rng_lo & 3 is 0.
        let mut even = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let result = add_shrapnel(&mut even, 0x0000, 0, &spawn(0));
        assert_eq!(result.last_slot, 6);
        assert_eq!(even.iter().filter(|s| s.status != 0).count(), 6);

        let mut odd = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let result = add_shrapnel(&mut odd, 0x0100, 0, &spawn(0));
        assert_eq!(result.last_slot, 7);
        assert_eq!(odd.iter().filter(|s| s.status != 0).count(), 7);
    }

    #[test]
    fn the_scan_wraps_at_fourteen() {
        // prev_slot 13: the first probe wraps to slot 0, then 1, 2.
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let result = add_shrapnel(&mut slots, 0x0000, 13, &spawn(0));
        // Six fragments claim slots 0..=5 (the wrap makes 13 behave like
        // "one before 0"); the cursor ends on the last claimed slot.
        assert_eq!(result.last_slot, 5);
        for (slot, shrapnel) in slots.iter().enumerate().take(6) {
            assert_ne!(shrapnel.status, 0, "slot {slot} not claimed");
        }
        assert_eq!(slots[6].status, 0);
    }

    #[test]
    fn a_full_board_skips_small_fragments() {
        // Type 0 fragments are always frag_type 1 or 2 (< 3): every probe
        // budget exhausts and nothing is overwritten.
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        full_board(&mut slots);
        let before = slots;
        let result = add_shrapnel(&mut slots, 0x0000, 0, &spawn(0));
        assert_eq!(slots, before, "a full board must not change");
        // Six fragments, each leaving the cursor one slot further.
        assert_eq!(result.last_slot, 6);
    }

    #[test]
    fn a_full_board_overwrites_with_large_fragments() {
        // Type 4, rng 0: the first fragment's frag_type is 6 (>= 3), so the
        // exhausted scan overwrites the slot before the cursor start.
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        full_board(&mut slots);
        let result = add_shrapnel(&mut slots, 0x0000, 0, &spawn(4));
        assert_eq!(slots[1].status, 6, "first overwrite lands on slot 1");
        assert_eq!(result.last_slot, 0);
        for slot in slots.iter() {
            assert!(slot.status >= 3, "nothing may become free");
        }
    }

    #[test]
    fn type_four_negates_y_velocity_with_the_plus_two_quirk() {
        // Hand-computed golden: rng 0, empty board, type 4, prev 0.
        // Fragment 1: lo'=$7B hi'=$CF, nibble $B → frag_type 6; slot 1 is
        // the first free probe. xvel = $CF & $07 = $07 → ×2 = $0E. The
        // ROL/ROR chain gives yvel $07 → ×2 = $0E; the mix $B4 has x_off
        // $04 (not below the $04 half → no x negate), y_off $03. Type 4
        // always negates yvel — with the CPY #$04 carry set: ~$0E + 2 =
        // $F3 (the non-quirk value would be $F2). Color mode is $FF
        // ((rng_hi >> 1) & 3 == 0), color = COLOR_SETS[$B4 & 3] = $07.
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        add_shrapnel(&mut slots, 0x0000, 0, &spawn(4));
        let first = &slots[1];
        assert_eq!(first.status, 6);
        assert_eq!(first.x_velocity, 0x0E);
        assert_eq!(first.y_velocity, 0xF3, "type-4 quirk: ~$0E + 2");
        assert_eq!(first.x_column, 0);
        assert_eq!(first.x_pixel_x8, 0x20);
        assert_eq!(first.y, 3);
        assert_eq!(first.color, 0x07);
        // Fourteen fragments on an empty board claim every slot exactly
        // once — no fragment revisits slot 1.
        assert!(slots.iter().all(|s| s.status != 0));
    }

    #[test]
    fn the_color_mode_follows_rng_hi() {
        // (rng_hi >> 1) & 3 != 0 → one color for the whole burst.
        let mut single = [Shrapnel::default(); SHRAPNEL_SLOTS];
        add_shrapnel(&mut single, 0x0200, 0, &spawn(0));
        let colors: Vec<u8> = single
            .iter()
            .filter(|s| s.status != 0)
            .map(|s| s.color)
            .collect();
        assert_eq!(colors.len(), 6);
        assert!(colors.windows(2).all(|pair| pair[0] == pair[1]));

        // (rng_hi >> 1) & 3 == 0 → per-fragment colors. rng $0000 steps
        // $0000→$CF7B→$9EF6→$6E71; the mixes $B4, $68, $1F pick
        // COLOR_SETS $07, $07, $04 for slots 1..=3.
        let mut varied = [Shrapnel::default(); SHRAPNEL_SLOTS];
        add_shrapnel(&mut varied, 0x0000, 0, &spawn(0));
        assert_eq!(varied[1].color, 0x07);
        assert_eq!(varied[2].color, 0x07);
        assert_eq!(varied[3].color, 0x04);
    }

    #[test]
    fn the_y_bias_carry_feeds_the_next_rng_step() {
        // Fragment 1 of rng $0000/type 0 ends with yvel $F9 (negated $07);
        // a raw bias of 31 stores $F8, so $F9 + $F8 = $1F1 carries into
        // fragment 2's RNG step. The no-bias run must differ.
        let mut carried = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let with_carry = add_shrapnel(
            &mut carried,
            0x0000,
            0,
            &ShrapnelSpawn {
                kind: 0,
                y_velocity_bias_raw: 31,
                ..ShrapnelSpawn::default()
            },
        );
        let mut plain = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let without = add_shrapnel(&mut plain, 0x0000, 0, &spawn(0));
        assert_ne!(
            with_carry.rng, without.rng,
            "the bias carry must shift the LCG"
        );
    }

    #[test]
    fn the_old_mirrors_are_untouched() {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        for (index, slot) in slots.iter_mut().enumerate() {
            *slot = Shrapnel {
                old_x_pixel_x8: 0xA5,
                old_x_column: 0x5A,
                old_y: 0xA5,
                old_status: 0x5A,
                old_color: 0xA5,
                ..Shrapnel::default()
            };
            // Keep the board allocatable despite the mirror pattern.
            slot.status = if index == 3 { 3 } else { 0 };
        }
        let mirrors: Vec<_> = slots
            .iter()
            .map(|s| {
                (
                    s.old_x_pixel_x8,
                    s.old_x_column,
                    s.old_y,
                    s.old_status,
                    s.old_color,
                )
            })
            .collect();
        add_shrapnel(&mut slots, 0x0000, 0, &spawn(0));
        let after: Vec<_> = slots
            .iter()
            .map(|s| {
                (
                    s.old_x_pixel_x8,
                    s.old_x_column,
                    s.old_y,
                    s.old_status,
                    s.old_color,
                )
            })
            .collect();
        assert_eq!(mirrors, after, "old_* mirrors must survive the spawn");
    }

    /// 【P198a】The burst's store chain, no-machine teeth in 【P197a】's shape: two
    /// stores per fragment; the `$5169` store lands with the **stale** high byte; a
    /// hand-computed `+$CF7B` chain reproduces every `rng_after`; the ordinals run
    /// 0,1,2,...; and the chain ends on the very word the result returns.
    #[test]
    fn the_burst_chain_is_two_stores_per_draw() {
        // rng $0000 / kind 0 / no biases: six fragments, and with the y-bias at
        // zero no fragment-body carry escapes, so the chain is a plain 16-bit
        // +$CF7B per fragment - the hand oracle below would red on any stray C.
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let result = add_shrapnel(&mut slots, 0x0000, 0, &spawn(0));
        let chain = result.steps.steps();
        assert_eq!(chain.len(), 12, "two stores times six fragments");
        assert_eq!(result.steps.overflow(), 0);
        assert_eq!(
            chain.iter().map(|step| step.detail).collect::<Vec<_>>(),
            (0..12u8).collect::<Vec<_>>(),
            "detail is the store ordinal within the call"
        );
        let mut word = 0x0000u16;
        for pair in chain.chunks(2) {
            let stale = word;
            word = word.wrapping_add(0xCF7B);
            assert_eq!(
                pair[0].rng_after,
                (stale & 0xFF00) | (word & 0x00FF),
                "$5169 stores the new low over the stale high"
            );
            assert_eq!(pair[1].rng_after, word, "$5171 completes the step");
        }
        assert_eq!(result.rng, word, "the chain ends on the returned word");
    }

    /// 【P198a】The step count follows the RNG, not the board: fragments is
    /// `(rng_lo & 3) + COUNT_TAB[kind] + (rng_hi & 1)`, twice as many stores, and a
    /// board that allocates nothing still burns every draw.
    #[test]
    fn the_burst_step_count_follows_the_rng() {
        let cases = [
            (0x0000u16, 0u8, 6u8), // 0 + COUNT_TAB[0] + 0
            (0x0100, 0, 7),        // the LSR parity bit adds a fragment
            (0x0003, 0, 9),        // rng_lo & 3 adds three
            (0x0103, 4, 18),       // the named ceiling: 3 + 14 + 1
        ];
        for (rng, kind, fragments) in cases {
            let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
            let result = add_shrapnel(&mut slots, rng, 0, &spawn(kind));
            assert_eq!(
                result.steps.steps().len(),
                usize::from(fragments) * 2,
                "rng {rng:#06X} kind {kind} scheduled {fragments} fragments"
            );
            assert_eq!(result.steps.overflow(), 0, "rng {rng:#06X} kind {kind}");
        }
        let mut board = [Shrapnel::default(); SHRAPNEL_SLOTS];
        full_board(&mut board);
        let result = add_shrapnel(&mut board, 0x0000, 0, &spawn(0));
        assert_eq!(
            result.steps.steps().len(),
            12,
            "a fully skipped burst still took every draw"
        );
        assert_eq!(result.steps.steps()[11].rng_after, result.rng);
    }
}
