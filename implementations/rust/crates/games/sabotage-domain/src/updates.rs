//! D4: fixed-step entity updates (in progress).
//!
//! Each function here re-expresses the per-frame entity update of one
//! compatibility routine as a pure state transition over the domain records.
//! Rendering side effects (HIRES XOR draws, the rotor-speaker loop) stay out
//! of the domain model by design; the cited routine entry lets
//! `sabotage-semantic` diff the entity-state result of the same frame.

use crate::entities::{Bomb, Flier, Para, Shell, Shrapnel};
use crate::rules::{
    add_score, para_pair_collision, shell_hits_bomb, shell_hits_flier, shell_hits_para,
    shrapnel_bitmap, shrapnel_hits_flier, shrapnel_hits_para, subtract_score_clamped, table_at,
    x_pixel_mask, x_pixel_to_column, ShrapnelParaHit, BOMB_IMAGES, FLIER_BMP_WINDOW,
    FLIER_SUB_IMAGE, FLIER_THRESHOLDS, PARA_THRESHOLDS,
};
use crate::score::{Bcd16, Fixed8x8};
use crate::screen::{
    PageWriter, RngStep, RngSteps, RngWriter, Screen, SpriteContact, SpriteContacts,
};
use crate::spawn::{add_shrapnel, ShrapnelSpawn, COUNT_TAB};
use crate::state::{
    store_high_byte, store_low_byte, SaboteurWalk, BOMB_SLOTS, FLIER_SLOTS, GROUND_COLUMNS,
    PARA_SLOTS, SHELL_SLOTS, SHRAPNEL_SLOTS,
};

/// Counters `$628A` recomputes from scratch at the start of every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlierFrame {
    /// `$6429`: active records with status `1..=5` (helicopters), raw count.
    /// The machine's RAM word is this count scaled ×4 by the routine's tail
    /// (the rotor-sound delay); the tick applies the scale on write-back.
    pub helicopter_count: u8,
    /// `$42D5`: active records with status `>= 6` (bombers). Exported as
    /// `DomainSnapshot::active_bomber_count`.
    pub bomber_count: u8,
}

/// `$628A-$6367`: advance the four flier records by one frame.
///
/// Per slot, in the original order:
/// 1. `old_status <- status`;
/// 2. recount — the routine zeroes `$6429`/`$42D5` before the loop, so the
///    counts always describe the records as they are at frame start (a record
///    retired by this frame's motion is still counted);
/// 3. mirror the pre-motion position into `old_x_pixel`, `old_y` and
///    `old_x_column` (the sprite erase needs them);
/// 4. integrate `x_pixel` with `x_velocity` through the original's single-tile
///    7-pixel wrap: a rightward move wraps when the wrapped sum is `>= 7`
///    (`x_column++`), a leftward move when the ADC result has bit 7 set
///    (`x_column--`). Velocities whose magnitude reaches 7 can leave
///    `x_pixel` outside `0..=6`; the original does not clamp, and neither
///    does this mirror;
/// 5. retire: `status` clears when the post-motion column lies in `43..=252`
///    (off the right edge, or wrapped around past the left edge); columns
///    `>= 253` survive;
/// 6. integrate `y` with `y_velocity` — also for records retired this frame.
pub fn update_fliers(fliers: &mut [Flier; FLIER_SLOTS]) -> FlierFrame {
    let mut frame = FlierFrame::default();
    for flier in fliers.iter_mut() {
        flier.old_status = flier.status;

        if flier.status != 0 {
            if flier.status >= 6 {
                frame.bomber_count = frame.bomber_count.wrapping_add(1);
            } else {
                frame.helicopter_count = frame.helicopter_count.wrapping_add(1);
            }
        }

        flier.old_x_pixel = flier.x_pixel;
        flier.old_y = flier.y;
        flier.old_x_column = flier.x_column;

        let sum = flier.x_pixel.wrapping_add(flier.x_velocity);
        let (x_pixel, x_column) = if flier.x_velocity & 0x80 != 0 {
            if sum & 0x80 != 0 {
                (sum.wrapping_add(7), flier.x_column.wrapping_sub(1))
            } else {
                (sum, flier.x_column)
            }
        } else if sum >= 7 {
            (sum.wrapping_sub(7), flier.x_column.wrapping_add(1))
        } else {
            (sum, flier.x_column)
        };
        flier.x_pixel = x_pixel;
        flier.x_column = x_column;

        if (43..=252).contains(&x_column) {
            flier.status = 0;
        }

        flier.y = flier.y.wrapping_add(flier.y_velocity);
    }
    frame
}

/// Number of entries in the machine-adjudicated bomb velocity tables.
///
/// `sabotage_js/docs/DISASSEMBLY.md` lists `bomb_dx` (`$6B5B`) and `bomb_dy`
/// (`$6B91`) as two back-to-back 54-byte blocks ending exactly at `$6B90` and
/// `$6BC6` (just before `bomb_offsets` at `$6BC7`); the sparse post-boot RAM
/// image in `sabotage-semantic`'s `data.rs` carries the same bytes. The older
/// "16 bytes" note in `LAYOUT.md` was stale and has been corrected.
pub const BOMB_VELOCITY_STEPS: usize = 54;

/// `$6B5B`: horizontal speed component applied to an active bomb, indexed by
/// [`Bomb::velocity_index`]. Values stay in `0..=3`; the profile decays
/// towards zero (a drag-like ramp adjudicated from the post-boot RAM image).
pub const BOMB_DX: [u8; BOMB_VELOCITY_STEPS] = [
    0x03, 0x02, 0x03, 0x03, 0x03, 0x03, 0x02, 0x03, 0x02, 0x03, 0x02, 0x02, 0x03, 0x02, 0x02, 0x02,
    0x02, 0x02, 0x02, 0x02, 0x01, 0x02, 0x02, 0x01, 0x02, 0x01, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02,
    0x01, 0x00, 0x01, 0x01, 0x01, 0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// `$6B91`: vertical speed component applied to an active bomb, indexed by
/// [`Bomb::velocity_index`]. Values stay in `1..=5`; the profile ramps
/// upwards (a gravity-like ramp). Every entry is `>= 1`, which is what keeps
/// the [`update_bombs`] index contract reachable (see there).
pub const BOMB_DY: [u8; BOMB_VELOCITY_STEPS] = [
    0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x01, 0x02, 0x02, 0x01, 0x02, 0x02, 0x02, 0x02, 0x03, 0x02,
    0x02, 0x03, 0x02, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x04, 0x03, 0x04, 0x03, 0x04,
    0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x05, 0x04, 0x05, 0x05, 0x04, 0x05, 0x05, 0x05, 0x05,
    0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
];

/// Counters `$69D6` recomputes from scratch at the start of every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombFrame {
    /// `$6CD7`: bomb records with a nonzero status at frame start (counted
    /// before the motion/detonation checks, so a bomb retiring this frame is
    /// still counted). The tick publishes it as `DomainSnapshot::active_bomb_count`;
    /// the player `$6C5C` mutes on it.
    pub active_count: u8,
}

/// `$69D6-$6A86`: advance the two bomb records by one frame (motion slice).
///
/// Per slot, in the original order:
/// 1. `old_status <- status`;
/// 2. a record with `status == 0` stops here — unlike the flier records, an
///    inactive bomb is neither mirrored nor integrated;
/// 3. count the record (`$6CD7`);
/// 4. mirror `x_hi`, then `x_lo` (the sprite erase needs them);
/// 5. integrate `x_lo` with `BOMB_DX[velocity_index]`, direction from the
///    sign bit of `status` (`bmi`): a rightward move wraps when the sum is
///    `>= 7` (`x_hi++`), a leftward move when the subtraction borrows
///    (`x_hi--`). As with the fliers, pixels outside `0..=6` are not clamped
///    and a move larger than one tile wraps only once, exactly like the
///    original's single `sbc #$07` / `adc #$07`;
/// 6. `velocity_index += 1` (u8 wrap);
/// 7. mirror `old_y`, then integrate `y` with `BOMB_DY[velocity_index]`.
///
/// Step 7 uses the **same, pre-increment** index as step 5: the original
/// latches `vel_idx` into `Y` at `$6A19`, increments the RAM byte at `$6A51`,
/// and reads `bomb_dy,Y` at `$6A5B` without reloading `Y` — the machine
/// adjudication both the JS idiom layer and the semantic trace agree on. The
/// stored index only takes effect on the next frame.
///
/// Detonation (`y >= $9B` with a video-contact flag or `y >= $AC`, the
/// shrapnel tail and the `$42E8` gun-explosion timer) is deliberately **not**
/// part of this slice: it lands as [`bomb_detonation_step`], the pass the
/// tick runs right after this one. The video-contact leg (`$81`) has no
/// domain contract for detection, so it enters as a per-slot input the
/// rendering-owning caller supplies (see [`bomb_detonation_step`]);
/// fixtures that only exercise this motion slice keep the records below the
/// detonation floor.
///
/// # Index contract
///
/// `velocity_index` must be `< BOMB_VELOCITY_STEPS`; out-of-range indices
/// panic rather than silently diverge from the machine. The state is
/// unreachable through the game's own lifecycle: every `BOMB_DY` entry is
/// `>= 1`, so `y` strictly increases while a bomb is active; from the lowest
/// drop row the accumulated ramp reaches the `$AC` (172) detonation floor no
/// later than the 54th active frame, and a detonation clears `status` before
/// the next frame can integrate again. Every lookup therefore uses an index
/// of at most 53 — entry 53 itself is only ever read on the detonation frame,
/// which the motion slice does not model.
pub fn update_bombs(bombs: &mut [Bomb; BOMB_SLOTS]) -> BombFrame {
    let mut frame = BombFrame::default();
    for bomb in bombs.iter_mut() {
        let gate = bomb.status;
        if integrate_bomb(bomb, gate) {
            frame.active_count = frame.active_count.wrapping_add(1);
        }
    }
    frame
}

/// One slot of [`update_bombs`], gated by the status the routine read **before**
/// its draw pass.
///
/// `gate` is a parameter because the machine reads the bomb's status twice per
/// slot and the two reads can disagree: `$69FF lda $6B51` / `beq $6A7E` decides
/// whether the slot draws, counts in `$6CD7`, mirrors and integrates at all,
/// while `$6A20 lda $6B51` / `bmi` is re-read after the draw and supplies only
/// the direction. A draw pass that killed a record retires the bomb between the
/// two reads (`$6B05 sta $6B51,X`), so the slot still counts, still mirrors
/// `old_status` with the pre-kill value, still integrates — and integrates to
/// the **right**, because the re-read status is `$00` and bit 7 is clear. Every
/// caller except [`bomb_frame_with_screen_and_scan`] passes the record's own
/// status, which makes the two reads agree exactly as they did before.
///
/// Returns whether the slot was counted in `$6CD7`.
fn integrate_bomb(bomb: &mut Bomb, gate: u8) -> bool {
    bomb.old_status = gate;
    if gate == 0 {
        return false;
    }

    bomb.old_x_hi = bomb.x_hi;
    bomb.old_x_lo = bomb.x_lo;

    let index = bomb.velocity_index as usize;
    debug_assert!(index < BOMB_VELOCITY_STEPS, "velocity_index out of table");
    let (x_lo, x_hi) = if bomb.is_left() {
        let difference = bomb.x_lo.wrapping_sub(BOMB_DX[index]);
        if difference > bomb.x_lo {
            // The SBC borrowed: wrap into the previous tile.
            (difference.wrapping_add(7), bomb.x_hi.wrapping_sub(1))
        } else {
            (difference, bomb.x_hi)
        }
    } else {
        let sum = bomb.x_lo.wrapping_add(BOMB_DX[index]);
        if sum >= 7 {
            // The CMP #$07 saw an overflow of the current tile.
            (sum.wrapping_sub(7), bomb.x_hi.wrapping_add(1))
        } else {
            (sum, bomb.x_hi)
        }
    };
    bomb.x_lo = x_lo;
    bomb.x_hi = x_hi;

    bomb.velocity_index = bomb.velocity_index.wrapping_add(1);
    bomb.old_y = bomb.y;
    bomb.y = bomb.y.wrapping_add(BOMB_DY[index]);
    true
}

/// `$AC` (172) — the gun floor: a bomb whose post-motion `y` reaches this
/// row detonates even without video contact (the `$6A69 CMP #$AC` leg of
/// the `$69D6` tail). The companion `$9B` (155) leg fires on the `$81`
/// video-contact flag instead; that flag is a HIRES rendering artifact with
/// no domain contract yet, so the contact leg stays unmodelled (see
/// [`bomb_detonation_step`]).
pub const BOMB_GUN_FLOOR: u8 = 0xac;

/// `$9B` (155) — the contact-check floor: the row from which the `$69D6`
/// detonation check reads the `$81` video-contact flag (`$6A61 CMP #$9B` /
/// BCC). Below this row the flag is never read; at or above it the bomb
/// detonates on contact or on reaching [`BOMB_GUN_FLOOR`].
pub const BOMB_CONTACT_FLOOR: u8 = 0x9b;

/// The state the bomb detonation tail touches beyond the bomb records: the
/// shrapnel pool the debris burst writes, its RNG and scan cursor, and the
/// gun-destroy timer the tail arms.
pub struct BombDetonationWorld<'a> {
    /// The `$5850` records (twelve parallel fields, fourteen slots).
    pub shrapnel: &'a mut [Shrapnel; SHRAPNEL_SLOTS],
    /// `$42E4`/`$42E5` (hi:lo): the RNG the burst spends.
    pub rng: &'a mut u16,
    /// `$52E5`: shrapnel slot-scan cursor, carried across calls.
    pub shrapnel_cursor: &'a mut u8,
    /// `$42E8` — the gun-destroy timer: the tail stores `$FF` into it, and
    /// the gun-timer tail (`$41E8`) later in the same frame consumes the
    /// `$FF` edge as its explode trigger (the machine's `$52EE`/`$41E8` run
    /// after `$69D6`).
    pub exploding_gun_counter: &'a mut u8,
}

/// `$6A61-$6A7C`: the bomb detonation tail — the check `$69D6` runs per
/// slot right after the bomb's `y` integration, migrated as a pass over the
/// records that follows [`update_bombs`]. The slots are independent: the
/// tail reads only the record's own post-motion state, and the only shared
/// state it writes — the RNG, the scan cursor and `$42E8` — the next slot's
/// motion never reads, so the post-loop pass observes the same machine
/// sequence (slot 0's burst spends the RNG before slot 1's).
///
/// The machine's full condition is `y >= $9B` and (`$81 != 0` or
/// `y >= $AC`): a bomb detonates on video contact at `$9B` (155) or on
/// reaching the gun floor at `$AC` (172). The `$81` flag is set by
/// `draw_bomb`'s HIRES XOR of the sprite against lit pixels — pixel state
/// is rendering domain, so **contact detection stays out of the contract**
/// and the flag arrives as a per-slot input: the rendering-owning caller
/// reports whether the bomb's active sprite draw touched a lit pixel at the
/// bomb's pre-motion position this frame (the erase draw runs with the flag
/// latch `$7F` clear and never sets `$81`; only the active draw does).
/// P74b gives that input a source inside the domain: [`bomb_sprite_passes`]
/// computes it from the page the caller owns. P74c closes the loop:
/// [`bomb_frame_with_screen`] runs the passes, this tail and the motion the way
/// the machine orders them, and [`tick_with_screen`](crate::clock::tick_with_screen)
/// carries a page through the frame, so a caller that owns the HiRES page has no
/// divergence left to register — the flag is computed, not supplied. The
/// page-less [`tick`](crate::clock::tick) keeps supplying `[false; BOMB_SLOTS]`
/// and keeps that divergence on its own entry: a caller with no page has no way
/// to know what the bomb drew against.
///
/// A detonating record (`$6A6D-$6A7C`):
///
/// 1. `status` clears — the `old_*` mirrors and the post-motion position
///    keep the values the motion slice left;
/// 2. `add_bomb_shrapnel` (`$6B2F`) spawns a type-3 burst at the bomb's own
///    position: the six stack bytes are kind `3`, `x_hi`, `x_lo + 3` (u8
///    wrap), `y` and two zero velocity biases;
/// 3. `$42E8` (the gun-destroy timer) loads `$FF` — the gun-timer tail
///    later in the same frame reads the `$FF` edge and runs `explode_gun`.
///
/// A record killed by the draw pass (`$6B05 sta $6B51,X`) reaches this tail
/// through the same gate as one that survived: the gate is the status read
/// **before** the draw, so a mid-draw kill detonates on the same floors, with
/// the contact flag the kill itself raised. See
/// [`bomb_frame_with_screen_and_scan`].
///
/// Out of this function: the kill path's own tail (the `$6B1D` `bomb_shot_fx`
/// — shrapnel, the `6/0` pair and the `+$19`), which only
/// [`bomb_frame_with_screen_and_scan`] runs, and the contact detection behind
/// the `video_contact` input.
pub fn bomb_detonation_step(
    bombs: &mut [Bomb; BOMB_SLOTS],
    world: &mut BombDetonationWorld<'_>,
    video_contact: [bool; BOMB_SLOTS],
    mut page: Option<&mut Screen>,
) {
    for (slot, bomb) in bombs.iter_mut().enumerate() {
        let gate = bomb.status;
        // 【P199c】`Option`, not `&mut`: each slot's burst dates its own chain and
        // hands the page back, so a caller with a page passes one down and a
        // pageless caller (the motion-only tick) still gets the honest gap.
        detonate_bomb_slot(bomb, world, video_contact[slot], gate, page.as_deref_mut());
    }
}

/// One slot of [`bomb_detonation_step`], gated by the status the routine read
/// before its draw pass (see [`integrate_bomb`] for why that is a second
/// reading of the byte).
fn detonate_bomb_slot(
    bomb: &mut Bomb,
    world: &mut BombDetonationWorld<'_>,
    video_contact: bool,
    gate: u8,
    page: Option<&mut Screen>,
) {
    // `$69FF` keeps an inactive record out of the tail, and the
    // `$6A61 CMP #$9B` + BCC never reads the flag below the floor.
    if gate == 0 || bomb.y < BOMB_CONTACT_FLOOR {
        return;
    }
    // `$6A65-$6A6B`: the flag leg (`LDY $81` / BNE) and the positional
    // leg (`CMP #$AC` / BCC).
    if !video_contact && bomb.y < BOMB_GUN_FLOOR {
        return;
    }
    // `$6A6D-$6A6F`: retire the record; the mirrors keep the motion
    // values.
    bomb.status = 0;
    // `$6B2F add_bomb_shrapnel`: type 3 at (x_hi, x_lo + 3, y) with
    // zero velocity biases.
    let spawn = ShrapnelSpawn {
        kind: 3,
        row: bomb.y,
        col_lo: bomb.x_lo.wrapping_add(3),
        col_hi: bomb.x_hi,
        ..ShrapnelSpawn::default()
    };
    let result = add_shrapnel(world.shrapnel, *world.rng, *world.shrapnel_cursor, &spawn);
    *world.rng = result.rng;
    *world.shrapnel_cursor = result.last_slot;
    // 【P199c】【P198a】left this chain unplaced because the routine had no page in
    // hand. The caller now threads one down, so the burst dates itself at the
    // machine's moment - after the record retires, before the gun-destroy timer
    // arms - and a caller that still has no page leaves the named gap.
    if let Some(page) = page {
        page.note_rng_steps(result.steps);
    }
    // `$6A77-$6A79`: arm the gun-destroy timer.
    *world.exploding_gun_counter = 0xff;
}

/// The sprite the machine merges for a bomb's frame index: `$6A8B lda
/// `$6BC7,X` turns the index into a row offset and `$6AA3 lda $6BCE,X` reads
/// eight bytes from there, which the domain already keeps as
/// [`BOMB_IMAGES`](crate::rules::BOMB_IMAGES) — this function adds no second
/// copy of the table.
///
/// # Panics
///
/// Panics on a frame index past 6. The machine would read past the 7-entry
/// cursor table into the sprite data itself, but no in-contract record can
/// produce one: [`update_bombs`] wraps the frame mod 7 with a single `sbc
/// #$07`/`adc #$07` and every `BOMB_DX` entry is `<= 3`, so a frame that starts
/// in `0..=6` stays there.
fn bomb_image(frame: u8) -> &'static [u8; 8] {
    assert!(
        usize::from(frame) < BOMB_IMAGES.len(),
        "bomb frame {frame} is outside the 7-frame cursor table at $6BC7"
    );
    &BOMB_IMAGES[usize::from(frame)]
}

/// `$69E3-$6A11`: the two sprite passes the bomb frame routine runs per slot, as
/// a page mutation plus the `$81` flag the draw pass leaves behind.
///
/// Per slot, in the machine's order:
///
/// 1. `$69DF lda #$00` / `$69E1 sta $81` — the flag is **per slot**, not per
///    frame, even though the two slots share one page;
/// 2. `$69E3 lda $6B49,X` / `bne` — a record with `old_status != 0` erases
///    itself at the **`old_*` triple** (`$69E8`/`$69ED`/`$69F0` load row, column
///    and frame, `$69F4` calls the leg; the latch `$7F` is clear for this pass, so
///    it can report contact but never raises the flag);
/// 3. `$69F9`/`$69FC` mirror `status` into `old_status` — [`update_bombs`]
///    performs the same mirror as its first step, so this pass leaves the records
///    untouched;
/// 4. `$69FF beq $6A7E` — an inactive record is not drawn at all;
/// 5. `$6A01 inc $7F` arms the latch and the leg runs on the **pending triple**
///    (`$6A03`/`$6A08`/`$6A0B`, read *before* `$6A17-$6A5E` integrates the
///    motion): the bomb on screen is always one frame behind the record, and the
///    contact that can detonate it is the contact at that older position. This
///    pass's answer becomes the slot's flag.
///
/// Slot order matters and is the machine's: `$6A7E inx` / `$6A83 jmp $69DD` runs
/// slot 0 first, and slot 0's bytes are already in the page when slot 1's sprite
/// is merged, so a slot can raise the flag on pixels its neighbour drew.
///
/// # The frame recipe
///
/// ```text
/// let flags = bomb_sprite_passes(&mut page, &bombs);   // $69E3-$6A11
/// update_bombs(&mut bombs);                            // $6A17-$6A5E
/// bomb_detonation_step(&mut bombs, &mut world, flags, page); // $6A61-$6A7C
/// ```
///
/// The order is the machine's, not a style choice: the passes read the pre-motion
/// triple while the detonation check reads the post-motion `y`, so calling this
/// after [`update_bombs`] would draw and test the wrong row.
///
/// This is the input [`bomb_detonation_step`] has always asked for by name, and
/// [`bomb_frame_with_screen`] is the frame-sized call that runs it together with
/// the motion and the tail. What it does not model is the leg's kill scan
/// (`$6AE2` onwards, the `$42F5` window that can retire a bomb mid-draw): this
/// entry takes no window and so can never retire one, which is exactly the
/// empty-window behaviour [`bomb_frame_with_screen_and_scan`] reduces to.
///
/// # Panics
///
/// Panics when a triple falls outside [`Screen::bomb_pass`]'s contract (a row
/// whose sprite leaves the line table, or a frame index past 6). Records the game
/// can reach stay inside it: a live bomb detonates at `y >= $AC` long before its
/// sprite can leave the table.
pub fn bomb_sprite_passes(page: &mut Screen, bombs: &[Bomb; BOMB_SLOTS]) -> [bool; BOMB_SLOTS] {
    let mut flags = [false; BOMB_SLOTS];
    for (slot, bomb) in bombs.iter().enumerate() {
        // `$69E3`/`$69F4`: erase where the record was drawn last frame.
        if bomb.old_status != 0 {
            let image = bomb_image(bomb.old_x_lo);
            page.set_writer(PageWriter::BombErase);
            page.record_bomb_draw(false, bomb.old_y, bomb.old_x_hi, image);
            let contacts = page.bomb_pass_contacts(bomb.old_y, bomb.old_x_hi, image);
            page.record_bomb_contacts(false, &contacts);
        }
        // `$69FF`/`$6A0F`: draw where the record stands now, armed.
        if bomb.status != 0 {
            let image = bomb_image(bomb.x_lo);
            page.set_writer(PageWriter::BombDraw);
            page.record_bomb_draw(true, bomb.y, bomb.x_hi, image);
            let contacts = page.bomb_pass_contacts(bomb.y, bomb.x_hi, image);
            page.record_bomb_contacts(true, &contacts);
            flags[slot] = !contacts.is_empty();
        }
    }
    flags
}

/// What one page-carrying bomb frame leaves behind: the exported live count and
/// the contact answer the draw pass computed for each slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombScreenFrame {
    /// `$6CD7`: records live at frame start, exactly as [`update_bombs`] counts
    /// them — a record retiring in this same frame is still counted, because
    /// the machine's `inc $6CD7` sits at `$6A12`, right after the draw and long
    /// before the detonation check.
    pub active_count: u8,
    /// `$81` per slot: the merge leg's answer at `$6A12` for that slot's
    /// **pending** (pre-motion) triple, i.e. the input
    /// [`bomb_detonation_step`] used to demand from its caller. A slot with
    /// `status == 0` is never drawn (`$69FF beq $6A7E`) and stays `false`.
    pub video_contact: [bool; BOMB_SLOTS],
}

/// `$69D6-$6A86` in full — the two sprite passes, the motion and the detonation
/// tail — as one call over a page the caller owns.
///
/// This is the routine the machine runs once per frame between the shrapnel walk
/// and the drop gate, and it is the shape the domain needed to answer a question
/// [`bomb_sprite_passes`] could only pose: whose page, and when. The caller hands
/// in the page it owns (the machine's `$2000..=$3FFF`, or a front end's frame
/// buffer), and this function advances the page and the records together, so
/// `video_contact` stops being an input the caller has to invent. With a page in
/// hand there is nothing left to supply by hand:
///
/// ```text
/// let frame = bomb_frame_with_screen(&mut page, &mut bombs, &mut world);
/// ```
///
/// # Why the domain splits what the machine interleaves
///
/// The machine runs all three phases **inside one slot loop** (`$69DD`…`$6A83`):
/// slot 0's erase, draw, motion and detonation, then slot 1's. The domain runs
/// each phase over both slots instead — [`bomb_sprite_passes`] for both, then
/// [`update_bombs`] for both, then [`bomb_detonation_step`] for both — because
/// each phase is already a tested unit and the three units are what the
/// `clock` tick can schedule against the other subsystems. The split is only
/// sound because of three facts, each of which `sabotage-semantic`'s
/// `domain_bomb_frame_tests` pins against the machine frame by frame:
///
/// 1. **a slot's motion reads and writes only its own record** (`$6A17-$6A5E`
///    addresses every byte as `abs,X` with `X` the slot), so hoisting slot 1's
///    passes above slot 0's motion cannot change what slot 1's passes read;
/// 2. **the page is only ever touched by the passes**, and the passes still run
///    in slot order within their phase: slot 1's erase still lands on bytes
///    slot 0 just drew, which is the neighbour effect P74b pinned. A slot's
///    detonation — which the machine runs before the next slot's passes —
///    touches the records, the shrapnel pool, the RNG, the scan cursor and
///    `$42E8`, never the page;
/// 3. **the shared-state order stays slot-major**: the machine's slot-0 burst
///    spends the RNG and the cursor before slot 1's check runs, and so does the
///    domain's pass; `$42E8` is a plain store, so the last detonating slot wins
///    in both.
///
/// The one per-slot resource the split has to carry explicitly is `$81`: the
/// machine clears it at the top of each iteration (`$69DF`/`$69E1`), so slot 0's
/// answer must survive slot 1's clear. That is what
/// [`bomb_sprite_passes`]'s returned array is for, and why the flags are per
/// slot rather than one flag per frame.
///
/// # What this still does not model
///
/// The leg's shell-collision scan (`$6AE2` onwards, the `$42F5` window whose hit
/// retires a bomb mid-draw through the `$6B1D` `bomb_shot_fx` tail) is P74a's
/// evidence and stays out of this call: it reads the shell window and would
/// retire a record inside the draw, which is a separate slice. Every witness
/// therefore runs with the shell window empty, asserted rather than assumed.
///
/// # Panics
///
/// Panics as [`bomb_sprite_passes`] and [`update_bombs`] do — a triple outside
/// [`Screen::bomb_pass`]'s contract, or a `velocity_index` at or past
/// [`BOMB_VELOCITY_STEPS`].
pub fn bomb_frame_with_screen(
    page: &mut Screen,
    bombs: &mut [Bomb; BOMB_SLOTS],
    world: &mut BombDetonationWorld<'_>,
) -> BombScreenFrame {
    // `$69E3-$6A11`, on the pre-motion triples.
    let video_contact = bomb_sprite_passes(page, bombs);
    // `$6A17-$6A5E`.
    let frame = update_bombs(bombs);
    // `$6A61-$6A7C`, with the flags this frame's draw produced. The page goes down
    // with them: a detonation inside this frame runs its burst through the same
    // page whose passes just ran, so the chain lands after those stores.
    bomb_detonation_step(bombs, world, video_contact, Some(page));
    BombScreenFrame {
        active_count: frame.active_count,
        video_contact,
    }
}

/// The window the bomb leg scans to retire a bomb: `$42F5 + 5*i`, eight slots —
/// `$6B11 adc #$05` steps five bytes, `$6B14 cpx #$28` stops after the eighth.
pub const BOMB_SCAN_SLOTS: usize = 8;

/// One record of that window, as the leg reads it.
///
/// # Attribution stays open, and that is why this type exists
///
/// The byte at the window's base is also the byte the domain's shell records
/// start at — but a shell is nine bytes wide ([`crate::entities::Shell`],
/// documented as `$42F5 + 9*i`), while this leg walks the same base at stride
/// five, so from slot 1 on the two tables cannot both describe the bytes at
/// `$42F6`/`$42F8`. P74a pinned the scan's **shape** against the machine and
/// named no owner; this type keeps that promise instead of inventing one. It is
/// the leg's argument, not a second copy of the shell records: a caller that
/// knows whose bytes they are feeds them in, and a caller that does not runs the
/// frame with an empty window — which is exactly what
/// [`bomb_frame_with_screen`] does, and why it keeps returning no kills.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanRecord {
    /// `$42F5 + 5*i`: zero skips the slot before any other byte is read
    /// (`$6AE2 ldy $42F5,X` / `$6AE5 beq $6B0F`).
    pub status: u8,
    /// `$42F6 + 5*i`: the record's pixel, resolved by the same two tables the
    /// shell probe uses — `$6AEE lda $4EDE,Y` / `$6AF3 cmp $7B` for the column,
    /// `$6AF8 lda $4FF6,Y` / `$6AFB and $7C` for the bit.
    pub pixel: u8,
    /// `$42F8 + 5*i`: the record's row, compared against the leg's **already
    /// stepped** `$77` (`$6AEA cpy $77`), so it has to equal the row below the
    /// byte that contacted — what [`SpriteContact::row_after`] carries.
    pub row: u8,
    /// `$431D + 5*i`: the byte a kill zeroes (`$6B01 sta $431D,X`) and that
    /// nothing else in this frame reads. `$431D` is `$42F5 + $28`, so the twin
    /// window has the same eight-slot, five-byte shape forty bytes on; its owner
    /// is as unattributed as the scan window's.
    pub twin: u8,
}

/// The window the draw pass scans, in the order the leg walks it (slot 0 first).
///
/// [`Default::default`] is the empty window: every slot skips, the leg raises
/// `$81` and retires nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombScanWindow {
    /// The eight records.
    pub slots: [ScanRecord; BOMB_SCAN_SLOTS],
}

/// The record stride the two shell writers use: `$42F5 + 9*i`.
///
/// `FireShell` writes all nine bytes of a slot (`$5E02 STA $42F5,X` through
/// `$5E41 STA $42F8,X`) and `UpdateShells` writes five of them
/// (`$5FA6 STA $42F6,Y` through `$5FBF STA $42F5,Y`), both with the index
/// already scaled by nine. The nine bytes are [`Shell`]'s own field order —
/// status, `x.hi`, `x.lo`, `y.hi`, `y.lo`, `dx.hi`, `dx.lo`, `dy.hi`, `dy.lo` —
/// which is what lets [`shell_table_bytes`] lay a modelled record down without
/// copying it from RAM.
pub const SHELL_RECORD_STRIDE: usize = 9;

/// How far the kill scan's twin window sits from the record base:
/// `$431D - $42F5 == $28`. Forty is not outside the shell table — eight records
/// of nine bytes reach offset 71 — so the byte a kill zeroes with
/// `$6B01 STA $431D,X` **is a shell record's byte**. See [`twin_target`].
pub const BOMB_SCAN_TWIN_OFFSET: usize = 0x28;

/// The stride the kill scan walks: `$6B11 adc #$05`, stopped by
/// `$6B14 cpx #$28`, so the eight reads land on offsets `0,5,…,35`.
pub const BOMB_SCAN_STRIDE: usize = 5;

/// Which byte of a shell record a scan offset names, for the stride table's
/// field order (see [`SHELL_RECORD_STRIDE`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellField {
    /// `+0` — `$42F5 + 9*i`, the status the scan's first gate reads.
    Active,
    /// `+1` — `x.hi`, the pixel the scan feeds `$4EDE`/`$4FF6`.
    XHi,
    /// `+2` — `x.lo`.
    XLo,
    /// `+3` — `y.hi`, the row the scan compares against `$77`.
    YHi,
    /// `+4` — `y.lo`.
    YLo,
    /// `+5` — `dx.hi`.
    DxHi,
    /// `+6` — `dx.lo`.
    DxLo,
    /// `+7` — `dy.hi`.
    DyHi,
    /// `+8` — `dy.lo`.
    DyLo,
}

impl ShellField {
    /// The byte's offset inside one record.
    #[must_use]
    pub const fn offset(self) -> usize {
        match self {
            Self::Active => 0,
            Self::XHi => 1,
            Self::XLo => 2,
            Self::YHi => 3,
            Self::YLo => 4,
            Self::DxHi => 5,
            Self::DxLo => 6,
            Self::DyHi => 7,
            Self::DyLo => 8,
        }
    }
}

/// Where one scan offset actually lands: a slot and field of the shell table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanAlias {
    /// Which shell record the byte belongs to.
    pub slot: usize,
    /// Which byte of that record.
    pub field: ShellField,
}

/// The shell record and field a scan offset names: `slot = offset / 9`,
/// `field = offset % 9`.
///
/// # Why the scan's window is a **view**, not a second table
///
/// The scan `$6AE2` walks five bytes at a time over a table its authors fill nine bytes at
/// a time, so only offset `0` — scan slot `0`'s status — names a status byte. The
/// other seven slots straddle: slot `1` reads one shell's `dx.hi`/`dx.lo`/`dy.lo`
/// as if they were status/pixel/row, slot `2` reads the next shell's `x.hi` as a
/// status and its `y.lo` as a row, and so on (`5 * i % 9` cycles through every
/// field). The window's bytes therefore have exactly one owner — the shell
/// records — and a [`ScanRecord`] is what the same bytes look like to a reader
/// with the wrong stride. `sabotage-semantic`'s `domain_shell_window_owner_tests`
/// pins this against the machine, listing by listing and riding by riding; before
/// it, [`ScanRecord`] was an argument no caller could honestly fill.
#[must_use]
pub const fn scan_alias(offset: usize) -> ScanAlias {
    ScanAlias {
        slot: offset / SHELL_RECORD_STRIDE,
        field: match offset % SHELL_RECORD_STRIDE {
            0 => ShellField::Active,
            1 => ShellField::XHi,
            2 => ShellField::XLo,
            3 => ShellField::YHi,
            4 => ShellField::YLo,
            5 => ShellField::DxHi,
            6 => ShellField::DxLo,
            7 => ShellField::DyHi,
            _ => ShellField::DyLo,
        },
    }
}

/// The three offsets scan slot `i` reads: status, pixel, row (`+0`, `+1`, `+3`).
///
/// All three stay inside the shell table for every slot the scan walks — the
/// largest is slot `7`'s row at offset `3 * 5 + 3 == 38`, and the table reaches
/// offset `71`. The twins are the part that does not fit; see [`twin_target`].
#[must_use]
pub const fn scan_slot_aliases(scan_slot: usize) -> [ScanAlias; 3] {
    let base = scan_slot * BOMB_SCAN_STRIDE;
    [scan_alias(base), scan_alias(base + 1), scan_alias(base + 3)]
}

/// Where a kill's twin store goes: `$431D + 5*i`, i.e. record-base offset
/// [`BOMB_SCAN_TWIN_OFFSET`] + `5*i`.
///
/// For slots `0..=6` that is a live byte of another shell record — slot `0`'s
/// twin is shell `4`'s `y.lo`, slot `6`'s is shell `7`'s `x.hi` — so the machine's
/// `$6B01` retires a bomb by **zeroing a field of a shell that is still flying**.
/// Only slot `7`'s twin (offset `40 + 35 == 75`) falls past the table's last
/// byte (offset `71`), at `$4340`, and that byte belongs to no record: it is the
/// one twin a caller has to carry.
#[must_use]
pub const fn twin_target(scan_slot: usize) -> TwinTarget {
    let offset = BOMB_SCAN_TWIN_OFFSET + scan_slot * BOMB_SCAN_STRIDE;
    let last = SHELL_RECORD_STRIDE * crate::state::SHELL_SLOTS;
    if offset < last {
        let alias = scan_alias(offset);
        TwinTarget::Shell {
            slot: alias.slot,
            field: alias.field,
        }
    } else {
        TwinTarget::Outside {
            address: crate::state::SHELL_TABLE_BASE + offset as u16,
        }
    }
}

/// Where [`twin_target`] says the byte is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwinTarget {
    /// A field of a live shell record, `Shell { slot: 4, field: YLo }` for scan
    /// slot `0`.
    Shell {
        /// Which record.
        slot: usize,
        /// Which byte of it.
        field: ShellField,
    },
    /// The one byte outside the table (`$4340` for scan slot `7`).
    Outside {
        /// Its address, so a caller that mirrors RAM can name it.
        address: u16,
    },
}

/// The nine bytes of one record, in the order the two writers leave them.
#[must_use]
pub const fn shell_record_bytes(shell: &Shell) -> [u8; SHELL_RECORD_STRIDE] {
    [
        shell.active,
        shell.x.hi,
        shell.x.lo,
        shell.y.hi,
        shell.y.lo,
        shell.dx.hi,
        shell.dx.lo,
        shell.dy.hi,
        shell.dy.lo,
    ]
}

/// The whole table as the board holds it: `$42F5..=$433C`, offset `9*i + field`.
#[must_use]
pub fn shell_table_bytes(
    shells: &[Shell; crate::state::SHELL_SLOTS],
) -> [u8; SHELL_RECORD_STRIDE * crate::state::SHELL_SLOTS] {
    let mut bytes = [0u8; SHELL_RECORD_STRIDE * crate::state::SHELL_SLOTS];
    let mut slot = 0;
    while slot < crate::state::SHELL_SLOTS {
        let record = shell_record_bytes(&shells[slot]);
        let mut field = 0;
        while field < SHELL_RECORD_STRIDE {
            bytes[slot * SHELL_RECORD_STRIDE + field] = record[field];
            field += 1;
        }
        slot += 1;
    }
    bytes
}

impl BombScanWindow {
    /// The window `$6AE2` sees, read out of the shell records the caller already
    /// carries — the stride-5 view of [`shell_table_bytes`], plus the one twin
    /// byte that lives past the table.
    ///
    /// This is the answer to the question [`ScanRecord`]'s docs left open: the
    /// window has no owner of its own, so a frame does not have to invent one.
    /// `tail` supplies the byte at `$4340` (scan slot `7`'s twin), which is the
    /// only twin not already inside the shell table; a caller that has no reason
    /// to track it passes what RAM holds there.
    #[must_use]
    pub fn from_shell_records(shells: &[Shell; crate::state::SHELL_SLOTS], tail: u8) -> Self {
        let bytes = shell_table_bytes(shells);
        Self {
            slots: std::array::from_fn(|slot| {
                let base = slot * BOMB_SCAN_STRIDE;
                let twin = BOMB_SCAN_TWIN_OFFSET + base;
                ScanRecord {
                    status: bytes[base],
                    pixel: bytes[base + 1],
                    row: bytes[base + 3],
                    twin: if twin < bytes.len() {
                        bytes[twin]
                    } else {
                        tail
                    },
                }
            }),
        }
    }
}

/// Apply one kill's `$6B01 STA $431D,X` to the records, and say what it cost.
///
/// The machine's store has no branch in it: whichever shell field the offset
/// names becomes zero, and for seven of the eight slots that field is
/// `y.lo`/`x.lo`/`dx`/`dy` of a record that is still flying. Returns the target so
/// a caller can report it — and so the frame can refuse to pretend a kill is
/// free. The outside byte goes through `tail`, which is the caller's mirror of
/// `$4340`.
pub fn zero_shell_twin(
    shells: &mut [Shell; crate::state::SHELL_SLOTS],
    tail: &mut u8,
    scan_slot: usize,
) -> TwinTarget {
    let target = twin_target(scan_slot);
    if let TwinTarget::Shell { slot, field } = target {
        let store = match field {
            ShellField::Active => &mut shells[slot].active,
            ShellField::XHi => &mut shells[slot].x.hi,
            ShellField::XLo => &mut shells[slot].x.lo,
            ShellField::YHi => &mut shells[slot].y.hi,
            ShellField::YLo => &mut shells[slot].y.lo,
            ShellField::DxHi => &mut shells[slot].dx.hi,
            ShellField::DxLo => &mut shells[slot].dx.lo,
            ShellField::DyHi => &mut shells[slot].dy.hi,
            ShellField::DyLo => &mut shells[slot].dy.lo,
        };
        *store = 0;
    } else {
        *tail = 0;
    }
    target
}

/// `$6AE2-$6B0F`: one contacted byte's walk over the window.
///
/// Four gates, in the machine's order, and each is its own reason a contact is
/// not a kill: the record's status, then its row against `$77`, then its column
/// against the contacted page byte, then its pixel mask against the **sprite**
/// byte. The last gate is why a right-column contact carrying only the colour
/// bit (`$80`) raises `$81` and never kills: `$4FF6` only ever holds bits `0..=6`.
///
/// A hit zeroes the record's twin byte and reports the slot. It deliberately
/// does **not** retire the record — the machine zeroes `$431D,X`, not
/// `$42F5,X` — so a later byte of the same sprite can match the same record
/// again, and the caller sees both.
fn scan_for_kill(window: &mut BombScanWindow, contact: &SpriteContact) -> Option<usize> {
    for (slot, record) in window.slots.iter_mut().enumerate() {
        if record.status == 0 {
            continue;
        }
        if record.row != contact.row_after {
            continue;
        }
        if x_pixel_to_column(u16::from(record.pixel)) != contact.column {
            continue;
        }
        if x_pixel_mask(u16::from(record.pixel)) & contact.sprite_byte == 0 {
            continue;
        }
        record.twin = 0;
        return Some(slot);
    }
    None
}

/// The resources a bomb frame touches once the kill path is wired in: everything
/// [`BombDetonationWorld`] carries, plus the two the `$6B1D` tail adds.
pub struct BombFrameWorld<'a> {
    /// The `$5850` records (twelve parallel fields, fourteen slots).
    pub shrapnel: &'a mut [Shrapnel; SHRAPNEL_SLOTS],
    /// `$42E4`/`$42E5` (hi:lo): the RNG the burst and the score add both spend.
    pub rng: &'a mut u16,
    /// `$52E5`: shrapnel slot-scan cursor, carried across calls.
    pub shrapnel_cursor: &'a mut u8,
    /// `$42E8` — the gun-destroy timer the detonation tail arms with `$FF`.
    pub exploding_gun_counter: &'a mut u8,
    /// `$42EB`/`$42EC`: a kill pays `+$19` (`$6B25 lda #$19` then `$5BB8`),
    /// which is a packed-BCD add and a second RNG writer.
    pub score: &'a mut Bcd16,
    /// `[$6CD5, $6CD6]`: a kill parks the bomb effect at its first step
    /// (`$6B22`/`$6B29` write `6`/`0`).
    pub sound: &'a mut [u8; 2],
}

/// One bomb the draw pass retired, with the record it retired on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombKill {
    /// Which bomb slot the leg was drawing (`$76` at `$6B03 ldx $76`).
    pub bomb_slot: usize,
    /// Which record of [`BombScanWindow`] matched (`$6B11`'s `X / 5`).
    pub scan_slot: usize,
}

/// A frame cannot kill more times than it merges bytes: two slots, eight bytes
/// each. Only the armed pass scans, and only a contact can kill.
pub const BOMB_KILLS_PER_FRAME: usize = 2 * crate::screen::BOMB_SPRITE_BYTES;

/// What a scan-carrying bomb frame leaves behind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombScanFrame {
    /// `$6CD7`. Note that a bomb killed by this frame **is** counted: the gate
    /// at `$69FF` passed before the draw, and `inc $6CD7` at `$6A12` never
    /// re-reads the status. See `integrate_bomb`.
    pub active_count: u8,
    /// `$81` per slot. A kill always raises it, because `$6AD8 sta $81` runs
    /// before the scan, not after it.
    pub video_contact: [bool; BOMB_SLOTS],
    /// The kills, in the order the leg made them; only the first
    /// [`Self::kill_count`] entries are real.
    pub kills: [BombKill; BOMB_KILLS_PER_FRAME],
    /// How many kills this frame made.
    pub kill_count: usize,
}

impl BombScanFrame {
    /// The kills, in machine order.
    pub fn killed(&self) -> &[BombKill] {
        &self.kills[..self.kill_count]
    }
}

/// `$6B09 jsr $6B1D` with its `$6B20` tail: the bomb's own death tail, reached
/// from the draw leg rather than from the `$5EAC` probe.
///
/// The three writes and their order are the probe's bomb branch's
/// ([`ShellTailKind::Bomb`]): the type-3 burst first — at the record's **live**,
/// pre-motion triple, since the motion has not run yet this frame — then the
/// `6/0` sound pair, then the packed-BCD `+$19`.
///
/// The `+$19` goes through [`increase_score_with_screen`], so a kill is also a
/// screen writer: it takes the old score digits off rows 180-186 and puts the new
/// ones on. That is the writer P74e found behind a kill's "extra" page bytes, and it
/// belongs to the tail rather than to the draw leg because `$6B25`'s `lda #$19` and
/// its `jsr $5BB8` sit here, between the burst and the `rts`.
fn bomb_shot_tail(page: &mut Screen, bomb: &Bomb, world: &mut BombFrameWorld<'_>) {
    let spawn = ShrapnelSpawn {
        kind: ShellTailKind::Bomb.frag_kind(),
        row: bomb.y,
        col_lo: bomb.x_lo.wrapping_add(3),
        col_hi: bomb.x_hi,
        ..ShrapnelSpawn::default()
    };
    let result = add_shrapnel(world.shrapnel, *world.rng, *world.shrapnel_cursor, &spawn);
    *world.rng = result.rng;
    *world.shrapnel_cursor = result.last_slot;
    // 【P199c】The chain is dated here - after the sound byte's position and
    // **ahead** of the `+$19` `increase_score_with_screen` below, which is `$6B20`'s
    // own order (`JSR $510E` then `lda #$19` / `jsr $5BB8`).
    //
    // 【P199e】closed the gap this note left open. The firing ride still never buys
    // it (its player shoots no bomb down in 5,128 frames), but the routine-level
    // census does: `domain_bomb_scan_tests::a_killed_bombs_burst_is_dated_before_the_score_it_precedes`
    // runs this `$69D6` frame with the fused layer off and compares every store at
    // `$5169`/`$5171`/`$5BC1` - writer, byte, and how many HIRES stores the frame had
    // taken when it landed - plus the pass's whole store stream. Removing this line
    // reddens it ("the machine stored 29 writes at the kill tail's sites while the
    // session placed 1").
    page.note_rng_steps(result.steps);
    *world.sound = ShellTailKind::Bomb.sound();
    increase_score_with_screen(
        page,
        world.rng,
        world.score,
        ShellTailKind::Bomb.score_delta(),
    );
}

/// `$69D6-$6A86` with the leg's kill scan wired in — the frame
/// [`bomb_frame_with_screen`] runs, plus the record window each armed byte
/// scans, and everything a kill costs.
///
/// A kill lands in the middle of the draw, and the routine does not restart its
/// slot after one, so four things follow that no per-pass module could see:
///
/// 1. the bomb still counts in `$6CD7` (`inc $6CD7` at `$6A12` follows the
///    `jsr`, and the gate passed before the kill);
/// 2. `old_status` keeps the **pre-kill** status, because `$69FF`'s
///    `lda $6B51`/`sta $6B49` copies it before the draw — so next frame's erase
///    pass still owes this bomb a sprite, and erases it at the position this
///    frame's motion is about to leave it at;
/// 3. the motion still runs, and takes its direction from the **re-read** status
///    at `$6A20`, which a kill has just zeroed: a left-falling bomb killed
///    mid-draw spends its last frame moving **right** (see `integrate_bomb`);
/// 4. the detonation check still runs on the killed record, and a kill always
///    raises `$81` — so a bomb killed at or below `$9B` detonates again in the
///    same frame: a second type-3 burst (the detonation tail pays no score and
///    writes no sound) and `$42E8` set to `$FF`.
///
/// Unlike [`bomb_frame_with_screen`], this entry runs the machine's per-slot
/// interleaving directly — a slot's passes, motion and detonation before the
/// next slot's — because a kill puts a burst into the middle of the passes, and
/// then the shared RNG, score, sound pair and scan cursor are no longer written
/// in a phase order the phase split could reorder for free. Slot 0's detonation
/// burst really does spend the RNG before slot 1's kill burst, and only this
/// order says so. With nothing live in the window the two entries agree byte for
/// byte, which `sabotage-semantic`'s `domain_bomb_scan_tests` pins.
///
/// What stays out: who owns the window's bytes (see [`ScanRecord`]); whether
/// anything outside this routine reads or writes them; the erase pass's
/// contacts, which reach the leg but leave at its `$6B1C` `rts` without raising
/// `$81` or scanning, since `$7F` is clear; and the frame's other screen
/// writers, so the page this advances carries bombs only.
pub fn bomb_frame_with_screen_and_scan(
    page: &mut Screen,
    bombs: &mut [Bomb; BOMB_SLOTS],
    window: &mut BombScanWindow,
    world: &mut BombFrameWorld<'_>,
) -> BombScanFrame {
    let mut frame = BombScanFrame::default();
    for slot in 0..BOMB_SLOTS {
        let bomb = &mut bombs[slot];
        // `$69E3-$69F7`: the erase pass runs with `$7F` clear, so its contacts
        // are page business only — no flag, no scan. The arrival recorder is fed
        // here too, not only in [`bomb_sprite_passes`]: since 【P112a】 the frame
        // runs *this* entry, so a recorder that only the phase-split path feeds
        // would silently report an empty frame.
        if bomb.old_status != 0 {
            let image = bomb_image(bomb.old_x_lo);
            page.set_writer(PageWriter::BombErase);
            page.record_bomb_draw(false, bomb.old_y, bomb.old_x_hi, image);
            let contacts = page.bomb_pass_contacts(bomb.old_y, bomb.old_x_hi, image);
            // The erase pass keeps no answer: with `$7F` clear the machine raises no
            // `$81` and runs no scan, so these contacts only ever reach the page. They
            // are counted for 【P113a】's pass attribution and thrown away otherwise.
            page.record_bomb_contacts(false, &contacts);
        }
        // `$69FF`: the gate, read once, and kept: the kill below rewrites the
        // record's status and this frame still owes the slot its count, mirrors
        // and check.
        let gate = bomb.status;
        let mut contact = false;
        if gate != 0 {
            // `$6A01 inc $7F` arms this pass; the leg's answer is per byte.
            let image = bomb_image(bomb.x_lo);
            page.set_writer(PageWriter::BombDraw);
            page.record_bomb_draw(true, bomb.y, bomb.x_hi, image);
            // ★【P199e】one byte at a time, because `$6A90` is one byte at a time:
            // `$6AA5 sta ($7D),Y` merges a byte, `$6AA7 cmp`/`$6AAA beq` asks about
            // **that** byte and `$6AAC jsr $6AC9` scans it — so a kill's whole tail
            // (`jsr $6B1D` → shrapnel's RNG, the sound pair, `jmp $5BB8` → the score's
            // 42 digit stores) lands **inside** the merge loop, before `$6AAF iny`
            // moves on. Running [`Screen::bomb_pass_contacts`] to completion first and
            // the scan afterwards put the burst behind all eight stores; the board's
            // store census says it took one. The page the tail repaints is therefore
            // the page the *next* byte of this sprite merges into, which is the reading
            // [`Screen::bomb_pass_byte`] exists to give.
            for (row_off, pair) in image.as_chunks::<2>().0.iter().enumerate() {
                let row_off = u8::try_from(row_off).expect("four rows per frame");
                for (side, &byte) in pair.iter().enumerate() {
                    let side = u8::try_from(side).expect("two bytes per row");
                    let Some(hit) = page.bomb_pass_byte(bomb.y, bomb.x_hi, row_off, side, byte)
                    else {
                        continue;
                    };
                    contact = true;
                    page.record_bomb_contacts(true, &SpriteContacts::one(hit));
                    let Some(scan_slot) = scan_for_kill(window, &hit) else {
                        continue;
                    };
                    // `$6B03 ldx $76` / `$6B06 sta $6B51,X`.
                    bomb.status = 0;
                    debug_assert!(
                        frame.kill_count < BOMB_KILLS_PER_FRAME,
                        "more kills than bytes"
                    );
                    frame.kills[frame.kill_count] = BombKill {
                        bomb_slot: slot,
                        scan_slot,
                    };
                    frame.kill_count += 1;
                    bomb_shot_tail(page, bomb, world);
                }
            }
        }
        frame.video_contact[slot] = contact;

        if integrate_bomb(&mut bombs[slot], gate) {
            frame.active_count = frame.active_count.wrapping_add(1);
        }

        let mut detonation = BombDetonationWorld {
            shrapnel: &mut *world.shrapnel,
            rng: &mut *world.rng,
            shrapnel_cursor: &mut *world.shrapnel_cursor,
            exploding_gun_counter: &mut *world.exploding_gun_counter,
        };
        // 【P199c】`&mut *page` reborrow, not a move: the next slot's two passes
        // still need the page after this slot's burst dated itself.
        detonate_bomb_slot(
            &mut bombs[slot],
            &mut detonation,
            contact,
            gate,
            Some(&mut *page),
        );
    }
    frame
}

/// `$4D4A`: the landing row for each ground height 0..=15 — ground 0 stops
/// at `$B4` (180), five rows per height unit down to ground 11 (`$7D`), then
/// `$01/$02/$04/$08`. Heights of 16 and above are outside the contract: the
/// machine would read past the table into the `$4D5A` tail, which is not
/// modelled — 【P230a】 recorded **what** it would read, so the gap is a measurement rather
/// than a mystery: the four bytes at `$4D5A` are `$10,$20,$40,$80` (heights 16..=19 would
/// stop a para at rows 16/32/64/128, i.e. near the top of the screen), and from `$4D5E` the
/// table is followed by `hires_addr_hi`, the HIRES row-address high-byte table, so height
/// 20 upward would read `$20,$24,$28,$2C,…` as stop rows. How far a legal game comes from
/// that: **height 4**, the crown `init_game` paints, measured frame by frame across both the
/// longest machine-verified game (5,128 frames,
/// `the_board_ride_holds_through_the_whole_game`) and this crate's 6,000-frame board-free
/// ride (`six_board_free_lives_print_the_score_they_died_with`).
pub const PARA_STOP_ROW: [u8; 16] = [
    0xb4, 0xaf, 0xaa, 0xa5, 0xa0, 0x9b, 0x96, 0x91, 0x8c, 0x87, 0x82, 0x7d, 0x01, 0x02, 0x04, 0x08,
];

/// `$4B38`: the row the collateral branch merges its own body sprite at, given
/// the ground height the record **found** (`$4B22`'s load, before the dig).
///
/// `DEC $43E5,X` at `$4B2F` is a read-modify-write on RAM: it lowers the ground
/// column and leaves `A` holding what `$4B22` loaded, so `TAY`/`DEY` step off
/// the **pre-dig** height and `LDX $4D4A,Y` reads the stop-row table with
/// `height - 1` as a **byte** index — one table entry *shallower* than the dug
/// height the branch stores back. Machine witness: seed `$291B`, frame 4371,
/// column 34 at height 2 — `$4B38` leaves `X = $4D4A+1 = $AF` (175), so the body
/// rows are 179-184. Reading `A` as the dug height instead (the earlier wording
/// of this note) double-counts the step and puts the sprite one table entry —
/// five pixel rows — too low, which is what broke the seed `$291B` board ride at
/// that frame; the routine witness
/// `the_collateral_spray_row_uses_the_pre_dig_height` (in `sabotage-semantic`'s
/// `domain_para_landing_tests.rs`) pins the reading on the machine.
///
/// The index cannot run off the table: `$4B25` turns a zero-height column away
/// before the dig, and the `$4B04` landing check declines heights at or past
/// the 16 entries before this branch can run (【P289b】turned the bound it used
/// to assert into a named decline), so `height - 1` is always `0..=14`. The
/// panic below is now a contract guard the landing decline enforces upstream,
/// not a reachable exit.
fn para_collateral_spray_row(height_found: u8) -> u8 {
    let index = usize::from(height_found.wrapping_sub(1));
    PARA_STOP_ROW.get(index).copied().unwrap_or_else(|| {
        panic!("ground height {height_found} indexes $4D4A+{index} past the table")
    })
}

/// 【P289b】A para record whose `$4B04` landing read ran off the tables the
/// domain owns, and the pass it belongs to declined to resolve.
///
/// The machine answers an out-of-table read with whatever bytes follow the
/// table — it never stops — but those bytes are not state the domain owns, so
/// the frame is **reported, never carried** (the P227b rule): the record keeps
/// the mirror and the motion the machine ran **before** its out-of-table read,
/// the landing resolution and the sprite legs are refused, and every later
/// slot freezes at the state the frame found it in. A pre-scan cannot decide
/// this in advance: the landing reads happen mid-pass and the raises and digs
/// of the slots before the debt change what a later slot's read sees.
///
/// `Game` keeps the last one for the frame (`Game::para_landing_debt`, the
/// same shape as `Game::reseat_report`) and `sabotage-semantic`'s rides assert
/// every frame keeps seeing `None`, so a decline cannot slip into a long-run
/// diff unannounced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParaLandingDebt {
    /// The slot the pass stopped on, in the eight-record table.
    pub slot: u8,
    /// Which of the landing check's two reads ran off its table, and the
    /// column/height the machine's read would have used.
    pub kind: ParaLandingDebtKind,
}

/// The two reads the `$4B04` landing check makes, and where each runs off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParaLandingDebtKind {
    /// `$43E5,X` with `X` at or past column 40: the machine reads the bytes
    /// that follow the ground table — `$440D` is the difficulty ramp the
    /// reseat scan's right half digs (P227b measured), and past it the
    /// program's own code (`$44E4`/`$44E5`). None of it is ground.
    ColumnOutsideTable { column: u8 },
    /// `LDX $4D4A,Y` with `Y = height` at or past the 16 entries: the machine
    /// reads `$4D5A`'s `$10/$20/$40/$80` and then the hires line-address table
    /// (P230a measured). The domain owns none of those bytes.
    HeightOutsideTable { column: u8, height: u8 },
}

/// The state the `$4ABE` landing branch touches beyond the para records.
///
/// These are the shared resources a landing consumes: the ground table
/// (SafeLanding raises it, collateral lowers it), the shrapnel pool with its
/// RNG and cursor state (`explode_para` → [`add_shrapnel`]), the BCD score
/// (`increase_score`) and the sound pair `$6CD5`/`$6CD6`. Only the draw latch
/// (`$79`) stays outside the domain contract, like the rotor counters.
pub struct ParaWorld<'a> {
    /// `$43E5`: ground height per column; contract 0..=15.
    pub ground: &'a mut [u8; GROUND_COLUMNS],
    /// The fourteen shrapnel slots fragments land in.
    pub shrapnel: &'a mut [Shrapnel; SHRAPNEL_SLOTS],
    /// `$42EB`/`$42EC`: decimal add, wrapping like the machine's BCD ADC.
    pub score: &'a mut Bcd16,
    /// `$42E4`/`$42E5` (hi:lo): stepped per spawned fragment, and XOR-ed with
    /// the score delta's low byte by `increase_score`.
    pub rng: &'a mut u16,
    /// `$52E5`: shrapnel slot-scan cursor, carried across calls.
    pub shrapnel_cursor: &'a mut u8,
    /// `[$6CD5, $6CD6]` — the sound pair, borrowed the way the shell tails
    /// borrow theirs (`ShellTails::sound`). Both landing legs write it and
    /// they write **different** effect bytes, so the effect byte alone names
    /// the leg: free fall stores `7` (`$4B50`/`$4B57`), the open-chute safe
    /// landing stores `0` (`$4B6D`/`$4B70`), each with the step byte rewound
    /// to `0`. A record that never reaches its stop row (`$4B10` `BCS`)
    /// leaves the pair alone — the quiet-frame witness.
    ///
    /// Both stores are plain `STA` pairs: they burn no RNG and touch no
    /// score, so the only writer they can be seen racing is another landing.
    /// The legs run in slot order, so when two records land in one frame the
    /// later slot's effect byte is what survives the routine; and the pair
    /// then carries into the frame's later readers — `fire_shell` tests it at
    /// `$5E69` and declines to arm over a `7` a paratrooper just wrote.
    pub sound: &'a mut [u8; 2],
}

/// `$4ABE-$4BC2`: advance the eight para records by one frame (motion +
/// landing).
///
/// Per slot, in the original order:
/// 1. mirror `old_y <- y` and `old_status <- status` — both unconditionally,
///    even for inactive records (the erase draw needs them);
/// 2. a record with `status == 0` stops here (the routine jumps straight to
///    the erase/draw block, which is rendering only);
/// 3. an open chute (`status > 0`) descends one row;
/// 4. free fall or pre-chute countdown (`status < 0`) drops three rows, and
///    the countdown byte decays by one unless it is `$FF` (free fall without
///    a chute). The decay is plain u8 subtraction: a countdown of `$80`
///    decays to `$7F`, which the sign bit reads as an open chute from the
///    next frame on — the machine-adjudicated flip, reproduced here;
/// 5. store the integrated `y`;
/// 6. the landing check against `PARA_STOP_ROW[ground[column]]`: a record
///    lands only when the stop row sits **strictly below** `y` (the `$4B0D`
///    CMP + BCS skips on stop row >= y). Landing clears `status`/
///    `old_status`; the stop row itself only goes into the zero-page draw
///    latch `$7D` (rendering domain), so the record's `y` keeps its
///    post-motion value and the next frame reads the record as inactive.
///    The landing then branches on the latched pre-motion status (`$79`),
///    and the two legs are told apart by what they store into `world.sound`:
///    - chute (`>= 0`): SafeLanding — `[$6CD5, $6CD6] <- [0, 0]` at
///      `$4B6D`/`$4B70`, **before** `inc $43E5,X` raises `ground[column]`
///      (`$4B73`). No shrapnel, no score.
///    - free fall (`< 0`): when `ground[column]` is nonzero and the column
///      is not 16 or 21, the collateral branch runs first: lower the ground,
///      `increase_score(2, 0)`, then one `explode_para` burst. The
///      NoCollateral branch always runs afterwards (collateral falls
///      through): it stores `[$6CD5, $6CD6] <- [7, 0]` at `$4B50`/`$4B57`,
///      then runs one more `explode_para` burst, then `increase_score(2, 0)`.
///      A free-falling para therefore spawns two bursts and adds 4 points on
///      a damaged column, one burst and 2 points on an undamaged column or
///      on either protected column — and the damaged column's full order is
///      `dec ground` / `+2` / burst / **sound 7** / burst / `+2`, the sound
///      pair sitting between the two bursts.
/// 7. the draw leg's `check_fall_hit` scan (`$4CE6`) then runs — for every
///    record that was active at the loop head, including one that landed
///    this frame (its draw runs at the stop row) — before the next record's
///    motion block; see the collision paragraph below.
///
///
/// `explode_para` (`$4D36`) is a type-0 spawn at the para's own (column,
/// row) with zero velocity biases; `increase_score` (`$5BB8`) XOR-ed the
/// delta's low byte into the RNG low byte before the decimal add, so the two
/// interleave with the bursts' RNG chains and the order above is observable.
///
/// The para-para collision rule lives in the para draw's `check_fall_hit`
/// probe (`$4CE6-$4D36`), wired into the draw leg of every record that was
/// active at the loop head: after the record's motion/landing block, the
/// scan walks the eight records in slot order (the drawer's own slot
/// excluded through `$78`) and marks every candidate that (1) still carries
/// a status byte (`status | old_status != 0`), (2) shares the drawer's
/// column, (3) sits in the row window — the two unsigned checks
/// `(draw_row+9) >= cand_y` and `(cand_y+4) >= draw_row`, both mod 256,
/// the `$4D02`/`$4D0C` `ADC`+`CMP`+`BCC` pair — and (4) is not yet `$FF`.
/// A mark writes `status = $FF` (the `old_status` mirror keeps its value)
/// and fires one `explode_para` burst at the candidate's current record
/// position with type 1 (`$4D22`'s `LDA #$01`, unlike the landing path's
/// `$00`); no score. The scan does not stop at the first hit — every
/// candidate in the window is marked in slot order before the next
/// record's motion block runs, and the marks interleave with it through
/// the shared RNG. `draw_row` is the `$7D` latch the draw leg reads: the
/// record's pre-motion y, clamped to the stop row when it lands this frame
/// (`$4B12`).
///
/// The gate belongs to the screen, and a page-carrying frame asks the screen.
///
///
/// P77m closed the residual this paragraph used to record. The probe is not a
/// per-record question but a per-**store** one: `$4C8E` asks `jsr $4CE6` only
/// before a store whose target byte is already lit, and only for the drawer's
/// four tail bytes ([`crate::PARA_PROBE_STORES`]).
/// [`Screen::para_sprite_pass_probed`] performs the merge and hands those four
/// readings back, and the scan below runs only when at least one of them was
/// open. Running the scan once rather than up to four times is not an
/// approximation: one pass marks every window candidate in slot order, and a
/// marked record holds `$FF`, which `$4D16`/`$4D1B` skip — so a second call in
/// the same pass marks nobody and spawns no burst.
///
/// [`update_paras`] keeps the window-only reading because it has no page to
/// ask, and that reading **over-marks** precisely where the window is
/// satisfied while all four tail bytes are dark. Only tests and a frame built
/// without a page take that path; every `tick_with_screen` frame asks.
///
/// Before this the gate was open in every state anyone had reached: the
/// 58-observation probe sweep found it open throughout, and the P58 long-band
/// sweep (eight seeds × 450 frames of the para wave) froze the closest
/// same-column gap at 21 rows — the drop gate's 21-frame cadence plus the
/// row-0 countdown's 12-row catch-up hold every pair above the window — so
/// natural play never pressed it and only the direct poke could.
/// `sabotage-semantic`'s `domain_para_gate_tests` now pokes the page itself:
/// a lit tail row marks the window, the same fixture lit only over the six
/// head rows or only over the erase band marks nobody, and the machine agrees
/// with the domain on records, shared world and the whole 8 KiB page.
///
/// The screen-gated shrapnel-para test (`$5491`) shares the `$FF` chute-loss
/// signature and is still unwired — not for a missing page (the frame has one
/// since P77l) but because the shrapnel leg that would ask the question is
/// not wired to the para records yet; its window arithmetic is the
/// routine-level reference [`shrapnel_hits_para`]. Its flier sibling
/// (`$5552`, run only on a para miss behind the same probe chain) is unwired
/// for the same breadth reason; its window arithmetic is
/// [`shrapnel_hits_flier`].
///
/// Note: the JS idiom comment "five para records" is stale — the loop bound
/// `$28` with stride 5 walks eight records, matching `PARA_SLOTS`.
///
/// # Panics
///
/// The `$4B04` landing check itself no longer panics: 【P289b】turned both of
/// its out-of-table reads into the named decline the return value carries
/// ([`ParaLandingDebt`]). The remaining panic surface is the sub-routine
/// contract guards — [`para_collateral_spray_row`]'s table read, whose
/// precondition (height `1..=15`) the landing decline now enforces upstream —
/// and the score and shrapnel routines' own bounds.
pub fn update_paras(
    paras: &mut [Para; PARA_SLOTS],
    world: &mut ParaWorld,
) -> Option<ParaLandingDebt> {
    update_paras_inner(paras, world, None)
}

/// `$4ABE` with the **page in hand**, so the two sprite legs run at the
/// machine's own two moments: the erase at `$4B7A` (before the draw, reading
/// `old_status`/`old_ypos`) and the draw at `$4B97` (reading the frame-head
/// status latch `$79` and the `$7D` row latch, which the landing branch clamps to
/// the stop row).
///
/// This is the entry a page-carrying frame calls; [`update_paras`] is the same
/// walk with the legs silent, and both branches — the record that landed this
/// frame and the record that died last frame (`$4AE8`, motion skipped) — still
/// run them, because the machine's erase leg does not care whether the record
/// moved. Nothing in the state half reads the page, so the two entries produce
/// identical records byte for byte: what differs is only the page.
///
/// # Panics
///
/// As [`update_paras`].
pub fn update_paras_with_page(
    paras: &mut [Para; PARA_SLOTS],
    world: &mut ParaWorld,
    page: &mut Screen,
) -> Option<ParaLandingDebt> {
    update_paras_inner(paras, world, Some(page))
}

fn update_paras_inner(
    paras: &mut [Para; PARA_SLOTS],
    world: &mut ParaWorld,
    mut page: Option<&mut Screen>,
) -> Option<ParaLandingDebt> {
    for index in 0..PARA_SLOTS {
        // $4AC2-$4BC2: mirror the record, advance it one frame and resolve
        // a landing. The block yields what the two sprite legs consume:
        //   * `erase_status`/`erase_row` — `$7A`/`$7C`, latched from the
        //     *previous* frame's record at `$4AC4`/`$4AD3`, so both have to be
        //     read before the two mirror stores below overwrite them;
        //   * `draw_status`/`draw_row` — `$79`/`$7D`. These are **not** simply
        //     the pre-motion record: the landing branch overwrites the status
        //     latch (`$4B66` stores `$00`, `$4B78` stores `$FF`) and clamps the
        //     row latch to the stop row (`$4B12`), so a record that landed paints
        //     something else than the record that is still falling;
        //   * `collateral` — the one extra body sprite the collateral branch
        //     paints for itself at `$4B3D`, which no leg ever erases.
        let (draw_status, draw_row, erase_status, erase_row, collateral) = {
            let para = &mut paras[index];
            // The erase leg reads `$7A`/`$7C`, both latched from the *previous*
            // frame's record at `$4AC4`/`$4AD3`, so the leg's byte and row have to
            // be read before the two mirror stores below overwrite them.
            let erase_status = para.old_status;
            let erase_row = para.old_y;
            para.old_y = para.y;
            let pre_status = para.status;
            para.old_status = pre_status;
            if pre_status == 0 {
                // $4AE8: inactive records jump straight to the erase/draw
                // legs, which render only — the draw leg's Inactive branch
                // ($4BB1) skips the body JSR, so no scan runs for them. The
                // erase still runs: a record that died last frame is erased by
                // its old_status, and nothing draws it again.
                if let Some(page) = &mut page {
                    page.para_sprite_pass(erase_status, erase_row, para.x);
                }
                continue;
            }
            // $4AD1: the $7D latch takes the record's pre-motion y; the
            // motion below writes the record but leaves $7D alone, and the
            // landing branch clamps it to the stop row ($4B12).
            let pre_motion_y = para.y;
            if para.is_chute() {
                para.y = para.y.wrapping_add(1);
            } else {
                if para.is_countdown() {
                    para.status = para.status.wrapping_sub(1);
                }
                para.y = para.y.wrapping_add(3);
            }

            // $4B04: landing check against the ground column's stop row.
            let column = para.x as usize;
            // 【P289b】Both reads the machine makes here can run off tables the
            // domain owns, and the machine answers with whatever bytes follow
            // them: `$43E5,X` past column 39 reads the difficulty ramp and the
            // program's own code (P227b measured `$440D`/`$44E4`/`$44E5`), and
            // `LDX $4D4A,Y` at a height of 16 or more reads `$4D5A`'s
            // `$10/$20/$40/$80` and the hires line-address table (P230a
            // measured). A record whose read leaves either table is declined,
            // not panicked: the mirror and the motion above ran before the read
            // and stay (the P227b rule — the report keeps the writes it can
            // own), the landing resolution and the sprite legs below are
            // refused, and every later slot freezes at the state the frame
            // found it in, because from the machine's out-of-table read onward
            // the machine's world is bytes the domain does not own. A pre-scan
            // cannot decide this in advance: the landing reads happen mid-pass
            // and the raises and digs of the slots before the debt change what
            // a later slot's read sees.
            if column >= GROUND_COLUMNS {
                return Some(ParaLandingDebt {
                    slot: index as u8,
                    kind: ParaLandingDebtKind::ColumnOutsideTable { column: para.x },
                });
            }
            let ground_height = world.ground[column];
            if ground_height >= PARA_STOP_ROW.len() as u8 {
                return Some(ParaLandingDebt {
                    slot: index as u8,
                    kind: ParaLandingDebtKind::HeightOutsideTable {
                        column: para.x,
                        height: ground_height,
                    },
                });
            }
            let stop_row = PARA_STOP_ROW[ground_height as usize];
            if stop_row >= para.y {
                // $4B0D: the record keeps flying; $79/$7D keep the pre-motion
                // status and the pre-motion y, and no extra sprite runs.
                (pre_status, pre_motion_y, erase_status, erase_row, None)
            } else {
                // $4B12: clear the record. The stop row only goes into the
                // zero-page draw latch ($7D, rendering domain); the record
                // keeps the post-motion y and the next frame reads it as
                // inactive.
                para.status = 0;
                para.old_status = 0;
                if (pre_status as i8) >= 0 {
                    // $4B6B-$4B78 SafeLanding: silence the pair first
                    // ($4B6D/$4B70 store 0/0) and only then raise the ground
                    // column ($4B73). Effect 0 is this leg's signature — the
                    // free-fall leg below stores 7 — so a frame in which both
                    // legs ran reports the later slot's leg through the pair.
                    *world.sound = [0, 0];
                    world.ground[column] = ground_height.wrapping_add(1);
                    // $4B76-$4B78: the draw latch becomes `$FF`, so the record
                    // that landed **under an open chute** paints the no-chute
                    // body at the stop row, not the ten-row chute it fell with.
                    // (The `$4BCB` body tail is identical to the `$4BE0` chute
                    // tail, so the two readings differ on five head rows plus
                    // the head byte — which is how an unmodelled latch shows up
                    // in a page diff.)
                    (0xff, stop_row, erase_status, erase_row, None)
                } else {
                    let mut collateral = None;
                    if ground_height != 0 && para.x != 16 && para.x != 21 {
                        // $4B2F-$4B3D collateral: the ground falls by one, the
                        // branch merges one body sprite of its own ($7E is `$1`, so
                        // that store runs no collision check), then score and the
                        // first burst (the order is observable through the RNG).
                        // The sprite row comes off the height the record *found*,
                        // not the dug height: `DEC` leaves `A` untouched, so
                        // `$4B32`/`$4B33` step from `ground_height`.
                        let dug = ground_height.wrapping_sub(1);
                        world.ground[column] = dug;
                        collateral = Some(para_collateral_spray_row(ground_height));
                        increase_para_score_with_page(&mut page, world);
                        spawn_para_shrapnel(&mut page, world, para, 0);
                    }
                    // $4B4E-$4B57: effect 7, at the machine's moment — after
                    // the collateral burst ($4B4B), before its own burst
                    // ($4B5A). The store burns no RNG, so the place between
                    // the two bursts is machine order rather than an
                    // RNG-visible difference; what a board can see is the 7.
                    *world.sound = [7, 0];
                    // $4B4E NoCollateral (also the collateral fall-through):
                    // one more burst, then the second score add.
                    spawn_para_shrapnel(&mut page, world, para, 0);
                    increase_para_score_with_page(&mut page, world);
                    // $4B66-$4B68: the free-fall landing stores `$00` into the draw
                    // latch, so the draw leg takes the `$4BB1` delay branch — no
                    // sprite, and therefore no check_fall_hit scan either. The
                    // record's last pixels are the erase leg's alone.
                    (0x00, stop_row, erase_status, erase_row, collateral)
                }
            }
        };

        // $4B3D, $4B7A, $4B97 in that order: the collateral spray first (it
        // belongs to the landing branch, ahead of the erase), then erase where
        // the sprite was, then draw where it is — all three ahead of the scan,
        // because the machine runs `check_fall_hit` inside the draw leg's own
        // stores, so a mark made here can only affect a *later* slot's legs
        // (each slot latches its own `$79`/`$7A` at its loop head). A `0` status
        // is the machine's own "no drawer, delay instead" reading, so the two
        // legs need no extra branch.
        let mut gate_open = true;
        if let Some(page) = &mut page {
            if let Some(row) = collateral {
                // $4B3D runs with $7E set, so this one is an erase-kind merge:
                // the report is read for nothing, and no scan follows it.
                page.para_sprite_pass(0xff, row, paras[index].x);
            }
            page.para_sprite_pass(erase_status, erase_row, paras[index].x);
            gate_open = page
                .para_sprite_pass_probed(draw_status, draw_row, paras[index].x)
                .any_gate_open();
        }

        if draw_status == 0 {
            // $4BB1: the draw leg ran `delay_168` instead of a drawer, so the
            // scan that lives inside the drawer's stores never ran. Only the
            // `$4AE8` early-continue record and a free-fall landing get here.
            continue;
        }

        if !gate_open {
            // $4C9A/$4CB0/$4CC6/$4CDA: every one of this drawer's four gated
            // stores landed on a dark byte, so `check_fall_hit` never ran this
            // frame. The window may well have been satisfied — the screen owns
            // the question, and with a page in hand it outvotes the window.
            // Without a page `gate_open` stays `true`, the documented
            // window-only fallback of [`update_paras`].
            continue;
        }

        // $4C9C: the draw leg's check_fall_hit scan ($4CE6). Slot order,
        // the drawer's own record excluded; the machine's loop does not
        // stop at the first hit — every candidate in the window is marked
        // before the next record's motion block runs. The window rule is
        // the routine-level reference `rules::para_pair_collision`; the
        // drawn view carries the `$7D` latch (pre-motion y / stop row) in
        // place of the record's post-motion y — the rule reads the drawn
        // view's column and row only.
        let drawn = Para {
            x: paras[index].x,
            y: draw_row,
            ..Para::default()
        };
        for (cand_index, cand) in paras.iter_mut().enumerate() {
            if !para_pair_collision(&drawn, index as u8, cand, cand_index as u8) {
                continue;
            }
            // $4D1D: mark (the old_status mirror keeps its value) and
            // explode_para with type 1 ($4D22) at the candidate's current
            // record values — no score.
            cand.status = 0xff;
            spawn_para_shrapnel(&mut page, world, cand, 1);
        }
    }
    None
}

/// `$5BB8`: `IncreaseScore` — XOR the delta's low byte into the RNG low
/// byte, then add the delta to the packed-BCD pair.
///
/// The XOR at `$5BBE` (`eor $42E4` / `sta $42E4`) runs **ahead** of the
/// decimal add, on the delta's low byte only (the high byte stored at
/// `$5BE5` never reaches the RNG), so the score add is a second RNG writer
/// beside `AddShrapnel`. Where a hit tail runs it relative to its burst is
/// observable: the para leg scores *before* the burst (`$551E`/`$5522`
/// precede the `$553B` `JSR`), the flier leg *after* it (`$562F` follows the
/// `$5628` `JSR`). The `$5C12` calls draw the score digits into HIRES and
/// touch no RNG byte.
fn increase_score(rng: &mut u16, score: &mut Bcd16, delta: u8) {
    score_xor_rng(rng, delta);
    score_add_bcd(score, delta);
}

/// `$5BBE`/`$5BC1`: the score delta's low byte XOR-ed into the RNG low byte.
fn score_xor_rng(rng: &mut u16, delta: u8) {
    *rng = store_low_byte(*rng, *rng as u8 ^ delta);
}

/// `$5BC7-$5BDB`: `SED` / `CLC` / two `ADC` — the packed-BCD add itself.
fn score_add_bcd(score: &mut Bcd16, delta: u8) {
    *score = add_score(*score, Bcd16::new(delta, 0));
}

/// `$5BB8` with the page in the caller's hands: the same XOR and the same decimal
/// add, with the routine's two `JSR $5C12` calls around the add.
///
/// The order is the routine's and it is not interchangeable: the RNG XOR runs
/// first (`$5BBE`), then `$5BC4` draws the **old** value — an XOR, so on a page
/// that holds the digits that is the erase — then the decimal add, then `$5BDC`
/// draws the new one. Both draws touch only HIRES, which is why a caller that owns
/// no page can use [`increase_score`] and get an identical RNG, score and cycle
/// count: only the page differs, and it differs by exactly the digits of the two
/// values (see `sabotage-semantic`'s `domain_bomb_scan_tests`, where the 13 bytes a
/// kill leaves on the page are these two passes and nothing else).
///
/// 【P192a】the page-carrying path also **places** this visit on the frame's
/// side-effect axis ([`Screen::note_score_arrival`], read back through
/// [`Screen::score_arrivals`]); the page-less fold above has no recorder to place it
/// in, which is exactly why the unified frame view reports the score drawer for
/// page-carrying frames — the rides that check it are the rides that own a page.
fn increase_score_with_screen(page: &mut Screen, rng: &mut u16, score: &mut Bcd16, delta: u8) {
    score_xor_rng(rng, delta);
    // 【P195a】placed at the XOR itself, ahead of the erase pass below, because that
    // is where `$5BBE` sits: a position taken after the digits would count stores the
    // RNG byte did not precede.
    page.note_rng_draw(RngWriter::IncreaseScoreXor, delta, *rng);
    page.score_pass(*score);
    score_add_bcd(score, delta);
    // 【P192a】placed after the add and before the redraw pass it precedes, so the
    // record's position counts the erase pass and every earlier store, not this
    // pass's own digits.
    page.note_score_arrival(delta, *score);
    page.score_pass(*score);
}

/// `$5BB8` with the fixed +2 delta the para landings use.
fn increase_para_score(world: &mut ParaWorld) {
    increase_score(world.rng, world.score, 2);
}

/// The para landing legs' `$5BB8` calls (`$4B44` collateral, `$4B61` landing),
/// with the page in the frame when the frame has one.
///
/// The two `JSR $5C12` calls at `$5BC4`/`$5BDC` are **inside** `IncreaseScore`,
/// not in the callers: every call site redraws the scoreboard, the para landings
/// included. A page-blind `+2` therefore prints nothing, which is a page-only
/// divergence — the score, the RNG XOR and the cycle count all stay right, so no
/// field diff can see it. `sabotage-semantic`'s board ride caught it on the
/// first free-fall landing (units column, glyph rows 182-186: the board showed
/// the new digit while the domain still showed the old one).
fn increase_para_score_with_page(page: &mut Option<&mut Screen>, world: &mut ParaWorld) {
    match page {
        Some(page) => increase_score_with_screen(page, world.rng, world.score, 2),
        None => increase_para_score(world),
    }
}

/// `$5E5B-$5E67`: the muzzle flash — **one** pixel of HIRES, XORed at the line the
/// muzzle y selects, in the column and at the bit the muzzle x selects.
///
/// The machine arrives here with the pointer already resolved: `$5E45`/`$5E50` read
/// `hires_addr_hi`/`hires_addr_lo` at the muzzle's y-hi into `$77:$76` (and the
/// three RNG mixes ride on those very reads, which is why the mixes and this draw
/// belong to the same leg). Then `$5E5B LDA $42F6,X` reloads the x-hi, `$5E5E TAX`
/// makes it the index, `$5E5F LDY $4EDE,X` gives the byte offset, `$5E62 LDA $4FF6,X`
/// the bit mask, and `$5E65`/`$5E67` are a plain read-modify-write XOR of that one
/// byte. Nothing downstream reads the result — the flags this leaves are dead by
/// `$5E69` — so the draw has no page-visible consequence beyond the pixel itself.
///
/// The address comes from [`Screen::pixel_addr`], i.e. the same row table the bomb
/// and scoreboard passes already use, so there is no second copy of the geometry;
/// `sabotage-semantic`'s `domain_screen_pin_tests` pins the machine's
/// `$4D5E`/`$4E1E` pair against [`hires_line`](crate::hires_line) for every row, which
/// is what makes
/// that reuse a measured fact rather than a guess.
///
/// Returns what [`Screen::xor_draw`] reports — whether the pixel was lit **before**
/// the draw. Nothing here consumes it; a caller that wants the contact question
/// (a shell lighting a bunker pixel, say) asks the same primitive.
///
/// **The flash has no eraser.** No routine in the machine takes that pixel back off,
/// so it stays on the page through every frame that follows until the next shot from
/// the same angle XORs the same byte and cancels it. A caller that keeps a page
/// across frames therefore has to keep the flashes too — there is no "clear the
/// effects" pass to call. Measured over a twelve-frame run in
/// `sabotage-semantic`'s `domain_fire_tests::the_muzzle_pixel_survives_every_frame_until_the_next_shot_cancels_it`,
/// which also pins that a frame which fires nothing writes no page byte at all.
///
/// # Panics
///
/// Panics through [`Screen::pixel_addr`] / [`Screen::xor_draw`] on an x outside the
/// x tables or a row outside the line table. The muzzle tables the game indexes with
/// a `4..=52` gun angle stay inside both.
pub fn muzzle_flash_pass(page: &mut Screen, muzzle_x_hi: u8, muzzle_y_hi: u8) -> bool {
    page.set_writer(PageWriter::MuzzleFlash);
    let x = u16::from(muzzle_x_hi);
    page.xor_draw(Screen::pixel_addr(muzzle_y_hi, x), &[x_pixel_mask(x)])
}

/// `$5BE6-$5C11`: `ReduceScore` with the page in the caller's hands — the BCD
/// subtraction with the borrow clamp, and the routine's two `JSR $5C12` calls
/// around it.
///
/// The machine's order: `$5BE6`/`$5BE9` park the subtrahend (A into `$5BE4`, X
/// into `$5BE5`), `$5BEC` draws the **old** value off the page, `SED` + two `SBC`
/// (`$5BF0-$5C00`) do the decimal subtraction, `CLD`, then `$5C04 BCS` either
/// keeps the result or — on a borrow — `$5C06-$5C0D` stores `$00/$00`, and
/// `$5C0E` draws **whatever the pair holds now**. So the clamp is visible on the
/// page: a score below the subtrahend draws a zero scoreboard, not the negative
/// intermediate. That is why this entry redraws from `*score` *after* the clamp
/// rather than from a separate "result" value.
///
/// [`subtract_score_clamped`] is the same arithmetic the no-page callers use, so
/// a caller owning no page and a caller owning one cannot disagree: the pair, the
/// RNG and every other byte match, and the page differs by exactly the digits of
/// the two drawn values.
///
/// # Panics
///
/// Panics through [`Screen::score_pass`] on a non-decimal nibble, on either side
/// of the subtraction — including the intermediate one, which is what the machine
/// would happily have drawn.
pub fn reduce_score_with_screen(page: &mut Screen, score: &mut Bcd16, delta: Bcd16) {
    page.score_pass(*score);
    *score = subtract_score_clamped(*score, delta);
    page.score_pass(*score);
}

/// `$4D36` explode_para: a shrapnel burst of type `kind` at the para's own
/// position with zero velocity biases. The landing path passes 0
/// (`$4B49`/`$4B55`); the `check_fall_hit` mark passes 1 (`$4D22`).
fn spawn_para_shrapnel(
    page: &mut Option<&mut Screen>,
    world: &mut ParaWorld,
    para: &Para,
    kind: u8,
) {
    let spawn = ShrapnelSpawn {
        kind,
        row: para.y,
        col_hi: para.x,
        ..ShrapnelSpawn::default()
    };
    let result = add_shrapnel(world.shrapnel, *world.rng, *world.shrapnel_cursor, &spawn);
    *world.rng = result.rng;
    *world.shrapnel_cursor = result.last_slot;
    // 【P199c】The chain goes on the axis through the same `Option` the score add
    // beside it uses ([`increase_para_score_with_page`]): the landing leg runs with
    // the page for both of its routines or for neither, and the pair keeps the
    // machine's order (`$4B4B` burst, `$4B5A` burst, score adds between them).
    if let Some(page) = page.as_mut() {
        page.note_rng_steps(result.steps);
    }
}

/// `$60B8`: the per-gun-angle shell velocity table, 53 entries of four
/// interleaved bytes `[dy_lo, dy_hi, dx_lo, dx_hi]` (`$60B8..$618B`), each
/// pair an 8.8 fixed-point pixel-per-step component. The profile is a unit
/// circle fan — `dy ≈ 256·sin`, `dx ≈ 256·cos` over the angle
/// sweep: entry 0 is all zeros, angle 1 flies straight along +x (`dx=256`),
/// angle 28 straight up (`dy=256`), angle 52 back down to the other side
/// (`dx=-252`). The tracking writers steer `4..=52`; the zero entry rides
/// the post-explode window, where the machine reads it and a steered shell
/// freezes mid-flight (see [`update_shells`]). The bytes come from the
/// sparse post-boot RAM image in `sabotage-semantic`'s `data.rs`, and
/// `domain_shell_tests.rs` pins them against the boot RAM.
pub const SHELL_DELTA_TABLE: [u8; 212] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x0f, 0x00, 0x00, 0x01, 0x1e, 0x00, 0xfe, 0x00,
    0x2c, 0x00, 0xfc, 0x00, 0x3b, 0x00, 0xf9, 0x00, 0x49, 0x00, 0xf5, 0x00, 0x58, 0x00, 0xf1, 0x00,
    0x65, 0x00, 0xeb, 0x00, 0x73, 0x00, 0xe5, 0x00, 0x80, 0x00, 0xde, 0x00, 0x8d, 0x00, 0xd6, 0x00,
    0x99, 0x00, 0xcd, 0x00, 0xa5, 0x00, 0xc4, 0x00, 0xb0, 0x00, 0xba, 0x00, 0xba, 0x00, 0xb0, 0x00,
    0xc4, 0x00, 0xa5, 0x00, 0xcd, 0x00, 0x99, 0x00, 0xd6, 0x00, 0x8d, 0x00, 0xde, 0x00, 0x80, 0x00,
    0xe5, 0x00, 0x73, 0x00, 0xeb, 0x00, 0x65, 0x00, 0xf1, 0x00, 0x58, 0x00, 0xf5, 0x00, 0x49, 0x00,
    0xf9, 0x00, 0x3b, 0x00, 0xfc, 0x00, 0x2c, 0x00, 0xfe, 0x00, 0x1e, 0x00, 0x00, 0x01, 0x0f, 0x00,
    0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0xf1, 0xff, 0xfe, 0x00, 0xe2, 0xff, 0xfc, 0x00, 0xd4, 0xff,
    0xf9, 0x00, 0xc5, 0xff, 0xf5, 0x00, 0xb7, 0xff, 0xf1, 0x00, 0xa8, 0xff, 0xeb, 0x00, 0x9b, 0xff,
    0xe5, 0x00, 0x8d, 0xff, 0xde, 0x00, 0x80, 0xff, 0xd6, 0x00, 0x73, 0xff, 0xcd, 0x00, 0x67, 0xff,
    0xc4, 0x00, 0x5c, 0xff, 0xba, 0x00, 0x50, 0xff, 0xb0, 0x00, 0x46, 0xff, 0xa5, 0x00, 0x3c, 0xff,
    0x99, 0x00, 0x33, 0xff, 0x8d, 0x00, 0x2a, 0xff, 0x80, 0x00, 0x22, 0xff, 0x73, 0x00, 0x1b, 0xff,
    0x65, 0x00, 0x15, 0xff, 0x58, 0x00, 0x0f, 0xff, 0x49, 0x00, 0x0b, 0xff, 0x3b, 0x00, 0x07, 0xff,
    0x2c, 0x00, 0x04, 0xff,
];

/// `$469D`: the per-gun-angle muzzle index table, 53 entries for the angle
/// range `0..=52` — the game only ever indexes `4..=52`, the same contract
/// as [`SHELL_DELTA_TABLE`]. Entry `a` picks the muzzle column/row pair
/// (`$5E83`/`$5E84` below) the shell wakes with; entries 1 and 2 are zero
/// in the boot image and unused. The bytes come from the sparse post-boot
/// RAM image in `sabotage-semantic`'s `data.rs`, and `domain_fire_tests.rs`
/// pins them against the boot RAM.
pub const SHELL_MUZZLE_ANGLE_TABLE: [u8; 53] = [
    0x26, 0x00, 0x00, 0x02, 0x02, 0x02, 0x04, 0x04, 0x04, 0x06, 0x06, 0x06, 0x08, 0x08, 0x08, 0x0a,
    0x0a, 0x0a, 0x0c, 0x0c, 0x0c, 0x0e, 0x0e, 0x0e, 0x10, 0x10, 0x10, 0x12, 0x12, 0x12, 0x14, 0x14,
    0x14, 0x16, 0x16, 0x16, 0x18, 0x18, 0x18, 0x1a, 0x1a, 0x1a, 0x1c, 0x1c, 0x1c, 0x1e, 0x1e, 0x1e,
    0x20, 0x20, 0x20, 0x22, 0x22,
];

/// `$5E83`: the muzzle x-hi table, indexed by [`SHELL_MUZZLE_ANGLE_TABLE`].
/// The reachable indices are the even values `2..=34`; the array spans
/// `0..=34` so the index is direct. The value is the shell record's x-hi
/// byte (lo is zero) and feeds the first RNG mix.
pub const SHELL_MUZZLE_X_TABLE: [u8; 35] = [
    0x8b, 0xa6, 0x8b, 0xa4, 0x8b, 0xa2, 0x8a, 0xa1, 0x8a, 0x9f, 0x89, 0x9e, 0x86, 0x9d, 0x85, 0x9d,
    0x83, 0x9c, 0x7f, 0x9c, 0x7d, 0x9c, 0x79, 0x9c, 0x75, 0x9c, 0x74, 0x9d, 0x73, 0x9e, 0x71, 0x9f,
    0x70, 0xa0, 0x70,
];

/// `$5E84`: the muzzle y-hi table, indexed exactly like
/// [`SHELL_MUZZLE_X_TABLE`] — the two tables overlap by one byte in ROM
/// (`$5E84[z] = $5E83[z + 1]`). The value is the shell record's y-hi byte
/// and also indexes [`SHELL_MUZZLE_SCREEN_HI_TABLE`]/
/// [`SHELL_MUZZLE_SCREEN_LO_TABLE`].
pub const SHELL_MUZZLE_Y_TABLE: [u8; 35] = [
    0xa6, 0x8b, 0xa4, 0x8b, 0xa2, 0x8a, 0xa1, 0x8a, 0x9f, 0x89, 0x9e, 0x86, 0x9d, 0x85, 0x9d, 0x83,
    0x9c, 0x7f, 0x9c, 0x7d, 0x9c, 0x79, 0x9c, 0x75, 0x9c, 0x74, 0x9d, 0x73, 0x9e, 0x71, 0x9f, 0x70,
    0xa0, 0x70, 0xa4,
];

/// `$4D5E`: the HIRES screen-page hi byte per muzzle screen index. The
/// machine builds the muzzle-flash screen pointer from this pair and XORs
/// the flash pixel at it — the screen write stays out of the domain, but
/// the hi byte also feeds the second RNG mix (`$5E4A`), whose remainder is
/// observable. Reachable indices are `156..=162` and `164`; the array
/// spans `0..=164`.
pub const SHELL_MUZZLE_SCREEN_HI_TABLE: [u8; 165] = [
    0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c,
    0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d, 0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d,
    0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e, 0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e,
    0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f, 0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f,
    0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c,
    0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d, 0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d,
    0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e, 0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e,
    0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f, 0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f,
    0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c,
    0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d, 0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d,
    0x22, 0x26, 0x2a, 0x2e, 0x32,
];

/// `$4E1E`: the HIRES screen-page lo byte, indexed like
/// [`SHELL_MUZZLE_SCREEN_HI_TABLE`]; the lo byte feeds the third RNG mix
/// (`$5E55`), which rides the first mix's result.
pub const SHELL_MUZZLE_SCREEN_LO_TABLE: [u8; 165] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0,
    0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0,
    0x50, 0x50, 0x50, 0x50, 0x50,
];

/// `$5EE4-$5F1A` + `$5F32-$5F3B`: the velocity/budget latch both shell
/// slices share — the steered table read at `gun_angle * 4` with the
/// 8-step budget, or the record's stored vector with 12 steps.
fn shell_motion_latch(shell: &Shell, steerable: u8, gun_angle: u8) -> (Fixed8x8, Fixed8x8, u8) {
    if steerable != 0 {
        let index = gun_angle as usize * 4;
        (
            Fixed8x8::new(SHELL_DELTA_TABLE[index + 3], SHELL_DELTA_TABLE[index + 2]),
            Fixed8x8::new(SHELL_DELTA_TABLE[index + 1], SHELL_DELTA_TABLE[index]),
            8,
        )
    } else {
        (shell.dx, shell.dy, 12)
    }
}

/// `$5EAC-$5FCE`: advance the eight shell records by one frame (motion slice).
///
/// Per slot, in the original order:
/// 1. a record with `status == 0` stops here — the original burns a per-slot
///    busy-wait delay (`$5EB5-$5EC7`, timing only, the record never moves);
/// 2. XOR-erase the pixel at the record position (`$5ECA-$5EE2`) — rendering,
///    outside the domain model;
/// 3. latch the velocity (`$5EE4-$5F1A`): `steerable == 0` reads the record's
///    stored `dx`/`dy` — the vector `fire_shell` latched at launch;
///    `steerable != 0` reads [`SHELL_DELTA_TABLE`] at `gun_angle * 4`, so the
///    shell flies the live gun angle instead of its stored vector;
/// 4. latch the step budget (`$5F32-$5F3B`): `(steerable ^ 1) << 2 + 8`, i.e.
///    12 steps for a stored vector and 8 for the steered table velocity;
/// 5. per step: `x += dx` as a wrapping 16-bit add (the lo carry enters hi)
///    and retire the shell when the new `x_hi == 0` (`$5F4A` BEQ — the
///    position wrapped below one pixel); then `y -= dy` as a wrapping 16-bit
///    subtract (the lo borrow leaves hi) and retire when the new `y_hi >= $BE`
///    (`$5F59` CMP + BCS — the shell left the top of the playfield); then
///    probe the screen content at the new pixel (`$5F5D-$5F95`): a nonzero
///    pixel runs the para/bomb/flier parity tests, any of which may retire
///    the shell on a hit. The probe reads HIRES, which has no domain
///    contract; the fixtures keep the screen empty, so the probe always
///    misses and this slice stays pure motion — collision retirement lives
///    in [`update_shells_with_collisions`], the frame-level composition of
///    `shell_hits_para` / `shell_hits_bomb` / `shell_hits_flier` behind the
///    caller-resolved probe.
/// 6. budget exhausted (`$5F97-$5FB8`): XOR-draw the final pixel (rendering)
///    and write the post-motion `x`/`y` back into the record;
/// 7. retired (`$5FBB-$5FBF`): `status <- 0` only — the write-back at
///    `$5FA2` is skipped, so a retired record keeps its pre-motion position.
///
/// # Contracts
///
/// `steerable` mirrors `$60AD`, written only by warm init (`$404E` stores 0,
/// `$4059` increments), so it must be `0..=1`. `gun_angle` mirrors `$42EA`:
/// every writer clamps into `4..=52` — init_game stores 52 (`$5D4C`), warm
/// init stores 4 (`$4077`), the keyboard nudges clamp (`$417D`/`$418E`),
/// `read_paddle` normalizes into the range (`$4237-$423C`), and the tracking
/// step clamps without overshoot (`$41CA-$41E5`) — with one exception the
/// tracking writers do not own: `explode_gun` stores zero (`$6C06-$6C08`) on
/// the `$FF` edge. 【P291】The zero lives exactly one frame, not the whole
/// countdown: the edge reloads the timer in the same stroke (`$41F7-$41F9`,
/// `$64` then DEC lands on `$63`), and the tracking step runs every frame,
/// gate-free (`$41CA`, after `do_updates`), so `gun_turn_step` lifts the
/// angle back to 4 on the next frame — `gun_turn_step(0, desired)` for any
/// desired in 4..=52 clamps the delta to +4. The frozen index-zero read of
/// [`SHELL_DELTA_TABLE`] therefore happens exactly once — the first window
/// frame's `do_updates`, before the tracking step — the entry is all zeros,
/// so a steered shell freezes for that one frame — and the contract here is
/// `0..=52` because zero is legitimately reachable for exactly that frame.
/// The P53 seed sweep diffs `current_gun_angle` against the real ROM on every
/// frame of the post-explode countdown (`domain_tick_frame_tests`), which is
/// what pins the bounce. Out-of-contract inputs panic rather than silently
/// diverge from the machine.
pub fn update_shells(shells: &mut [Shell; SHELL_SLOTS], steerable: u8, gun_angle: u8) {
    assert!(
        steerable <= 1,
        "is_steerable flag {steerable} outside the 0..=1 contract"
    );
    if steerable != 0 {
        assert!(
            (0..=52).contains(&gun_angle),
            "gun angle {gun_angle} outside the 0..=52 contract"
        );
    }
    for shell in shells.iter_mut() {
        if !shell.is_active() {
            continue;
        }
        let (dx, dy, steps) = shell_motion_latch(shell, steerable, gun_angle);
        // The machine integrates through the zero-page latches ($7D-$80);
        // the record only sees the write-back at $5FA2 when the shell
        // survives the budget.
        let mut x = shell.x.raw();
        let mut y = shell.y.raw();
        let mut retired = false;
        for _ in 0..steps {
            x = x.wrapping_add(dx.raw());
            if (x >> 8) as u8 == 0 {
                retired = true;
                break;
            }
            y = y.wrapping_sub(dy.raw());
            if (y >> 8) as u8 >= 0xbe {
                retired = true;
                break;
            }
        }
        if retired {
            shell.active = 0;
        } else {
            shell.x = Fixed8x8::from_raw(x);
            shell.y = Fixed8x8::from_raw(y);
        }
    }
}

/// The state the `$5EAC` collision leg touches beyond the shell records.
///
/// The three record families are the parity tests' *targets*: a hit writes
/// the clashing record's `status` field (the score/sound/burst/RNG tails
/// stay out of the domain — see [`update_shells_with_collisions`]). The
/// flier sprite windows are caller-resolved parameters: resolve each slot
/// through `flier_addrs` (`$641F`) × `flier_bmp_off` (`$6418`) exactly as
/// `$68C2-$68D8` does, before the run — the same window contract as
/// [shell_hits_flier].
pub struct ShellCollisionWorld<'a> {
    /// The `$436D` records (stride `$05`, eight slots).
    pub paras: &'a mut [Para; PARA_SLOTS],
    /// The `$6B49` parallel arrays (two slots).
    pub bombs: &'a mut [Bomb; BOMB_SLOTS],
    /// The `$4345` records (stride `$0A`, four slots).
    pub fliers: &'a mut [Flier; FLIER_SLOTS],
    /// The resolved `$688A` sprite windows, one per flier slot.
    pub flier_bitmaps: &'a [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS],
}

/// `$5EAC-$5FCE`: advance the eight shell records by one frame including
/// the screen-probe collision leg — the full-frame composition of the
/// motion slice and the three shell-side parity rules.
///
/// The motion is identical to [`update_shells`] (velocity/budget latch,
/// wrapping integration, the two retirement boundaries). What the
/// zero-screen motion fixture cannot reach is added here: per step, after
/// the two boundary checks, the routine probes the HIRES bit at the
/// shell's new position (`$5F5D-$5F72`: the `hires_addr[y_hi]` line, byte
/// `xc_to_byte[x_hi]`, AND `xc_to_pixel[x_hi]`). A nonzero probe runs the
/// three parity tests in the caller's order —
/// [shell_hits_para] over the eight slots, then [shell_hits_bomb] over
/// the two, then [shell_hits_flier] over
/// the four; the first hit retires the shell (`$5FBB`: `active <- 0`, the
/// `$5FA2` write-back is skipped — the record keeps its pre-motion
/// position) and the `bcc @DisableShell` skips the remaining tests.
///
/// A hit writes the target record exactly as the test routine does:
///
/// - para (`$608C-$60A0`): the row offset `shell_y - old_y` decides — a
///   chute-row hit (`< 4`) strips the chute (`status <- $FF`, the para
///   survives as free fall), a body-row hit kills the record
///   (`status <- 0`). The `old_*` mirrors and the position stay;
/// - bomb (`$600E-$6010`): `status <- 0` — `old_status` stays (the
///   `$5FD1` gate ORs both fields, so the slot stays testable until the
///   next frame's motion re-latches the mirror);
/// - flier (`$68E4-$68E6`): `status <- 0` — `old_status` stays.
///
/// A probe hit with no target in any window is harmless (`$5F93`
/// `@NoColl`: the budget decrements and the loop continues), and the
/// boundary checks run before the probe at every step, so a shell that
/// crosses `x_hi == 0` or `y_hi >= $BE` retires by boundary without
/// touching any target — even on a lit pixel.
///
/// # Contracts
///
/// `steerable` and `gun_angle` carry the same contract as
/// [`update_shells`] (the same asserts, same panic messages). `probe` is
/// the routine's only screen dependency, resolved by the caller: it
/// reports whether the HIRES bit at the shell's post-motion screen
/// position (`x_hi`, `y_hi`) is lit — the `$5F70` AND result nonzero.
/// The caller resolves it from the live screen exactly as the routine
/// does; the tick has no screen model and stays on the motion-only
/// [`update_shells`], so the probe-hit leg remains a registered
/// frame-level divergence — the same posture as
/// [`bomb_detonation_step`]'s `video_contact` input.
///
/// The hit tails' out-of-record writes (`AddShrapnel`, `IncreaseScore`,
/// the `$6CD5`/`$6CD6` pair and the RNG/cursor they move) stay out of this
/// entry point — pass [`ShellTails`] to [`update_shells_with_tails`] for the
/// frame that models them. The per-slot XOR erase (`$5ECA`) and the final XOR
/// draw (`$5F9B`) stay out of both — a [`FrameFeed::Resolver`] feed paints
/// nothing. [`update_shells_with_page`] is the entry that runs them.
pub fn update_shells_with_collisions(
    shells: &mut [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    world: &mut ShellCollisionWorld<'_>,
    probe: impl Fn(u8, u8) -> bool,
) {
    let mut probe = probe;
    shell_frame(
        shells,
        steerable,
        gun_angle,
        world,
        None,
        FrameFeed::Resolver(&mut probe),
    );
}

/// [`update_shells_with_collisions`] with the screen carried as **domain
/// state** instead of a caller-resolved answer: the caller hands over the page
/// ([`Screen`]) and the routine reads it through the machine's own address law
/// (`$4D5E/$4E1E` line table + `$4EDE` column + `$4FF6` nose bit, all inside
/// [`Screen::probe_pixel`]).
///
/// This is the self-sufficient-direction step P71/P72 kept deferring: the
/// caller no longer states *which byte* the probe reads. Pinned in
/// `sabotage-semantic` two ways — `domain_shell_screenfeed_tests` checks the
/// address law and the masked byte against the live bus on **every** `$5F70`
/// call of the eight-seed natural-play sweep (all 662,891 of them since P73a,
/// none tallied away), and `domain_shell_chain_tests`
/// runs its chain fixtures through this entry and through the closure entry and
/// requires the same records out.
///
/// # Page freshness
///
/// The page must be the page **at the probe**. The fixtures keep it honest by
/// not drawing during the routine; a real frame's per-step erase (`$5ECA`) and
/// draw (`$5F9B`) legs mutate the page between steps, so an entry-time snapshot
/// goes stale inside the frame. How stale is measured by the frame-level feed
/// tests, not assumed here — see the evaluation doc's P72b entry. This variant
/// cannot do better: it takes the page immutably, so it *has* no pixels to
/// repaint. [`update_shells_with_page`] is the variant without the caveat — the
/// page there is the page at the probe by construction, because the two passes
/// write the same bytes the probe reads.
///
/// # Panics
///
/// Panics when a step probes a row at or above [`HIRES_ROWS`](crate::HIRES_ROWS):
/// past the table the machine's `$4D5E/$4E1E` pair indexes into the `$4EDE`
/// column table and reads a line nothing intends, and the domain refuses to guess
/// which line that was meant to be.
///
/// P73a made that unreachable for in-contract input: the pair has **192** entries,
/// not the 160 P72a published, and the routine retires the shell at `y_hi >= $BE`
/// (190) first. So every row natural play can probe is a table row — all 662,891
/// calls of the eight-seed sweep are covered by the address-law check with
/// nothing left over (`domain_shell_screenfeed_tests`), which is what makes the
/// page entry a candidate to carry the tick instead of the closure entry.
pub fn update_shells_with_screen(
    shells: &mut [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    world: &mut ShellCollisionWorld<'_>,
    screen: &Screen,
) {
    update_shells_with_collisions(shells, steerable, gun_angle, world, screen.as_probe());
}

/// [`update_shells_with_collisions`] with the HIRES page as **domain state the
/// routine itself paints** — P77, the first drawer that runs on every frame a
/// shell is in flight.
///
/// Same motion, same probe gate, same ordered parity legs, plus the two legs
/// every other entry left out: [`shell_pixel_pass`] at the record's entry pixel
/// before the step loop (`$5ECA`) and at the exit pixel after the budget runs out
/// (`$5F9B`). Because the page is the one thing both the passes and the probe
/// touch, the freshness question P71 had to measure from outside has no place to
/// live here: the probe at step *k* reads the page the entry erase and the
/// earlier slots' exit draws already changed, exactly as `and ($76),Y` does.
///
/// # What this buys, and what it does not
///
/// Pinned in `sabotage-semantic`'s `domain_shell_page_tests` against the machine
/// at `$5EAC`: every page byte a frame toggles, on a page the domain started from
/// the machine's own bytes.
///
/// Out, unchanged from [`update_shells_with_collisions`]: the hit tails — pair
/// them with the page through [`update_shells_with_page_and_tails`], which is
/// what the frame model runs — and every other drawer. A frame whose page is
/// fully accounted for by this entry is a frame with shells and nothing else
/// drawing.
///
/// # Panics
///
/// As [`update_shells_with_screen`] on a row past the line table, and as
/// [`update_shells`] on `steerable`/`gun_angle` outside their contracts. The
/// entry erase runs on the record's stored position *before* the boundary checks,
/// so a record with `y_hi >= $BE` panics here the same way it would make the
/// machine XOR a byte off the end of the row table's intended range; no natural
/// launch leaves such a record (`fire_shell` stores the muzzle, and the previous
/// frame's retirement clears the slot).
pub fn update_shells_with_page(
    shells: &mut [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    world: &mut ShellCollisionWorld<'_>,
    page: &mut Screen,
) {
    shell_frame(
        shells,
        steerable,
        gun_angle,
        world,
        None,
        FrameFeed::Page(page),
    );
}

/// [`update_shells_with_page`] and [`update_shells_with_tails`] together — the
/// entry the **frame model** runs once it owns the page (P77b).
///
/// This is the machine's `$5EAC` whole: motion, the two boundary retirements,
/// the per-step HIRES probe, the ordered parity tests, the hit tails'
/// out-of-record writes *and* the two one-pixel passes. `shell_frame` already
/// took the tails and the feed as independent parameters, so nothing about the
/// routine asks for one at the expense of the other; the two earlier entries
/// each left one half out only because their callers had nothing to hand over.
///
/// Pairing them matters for the state, not just the picture: a probe hit that
/// runs no tail retires the shell but leaves the para wearing its chute and the
/// bomb alive, so a page-carrying frame without tails would retire shells the
/// machine's records still show flying (and vice versa the score/sound/RNG/cursor
/// trail the tails drag). `clock::frame_body` runs this entry whenever it owns a
/// page, and the frame diff in `sabotage-semantic`'s `domain_shell_frame_tests`
/// is what pins that the pairing is the machine's.
///
/// # Panics
///
/// The union of [`update_shells_with_page`] and [`update_shells_with_tails`].
pub fn update_shells_with_page_and_tails(
    shells: &mut [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    world: &mut ShellCollisionWorld<'_>,
    tails: &mut ShellTails<'_>,
    page: &mut Screen,
) {
    shell_frame(
        shells,
        steerable,
        gun_angle,
        world,
        Some(tails),
        FrameFeed::Page(page),
    );
}

/// Which family a shell hit tail served, in the machine's test order
/// (`$5F7A` para → `$5F82` bomb → `$5F91` flier, first hit wins).
///
/// The variant carries the three numbers the tail is built from — its
/// `AddShrapnel` kind byte, its `[$6CD5, $6CD6]` sound pair and its BCD
/// score delta — because the machine derives all three from the same branch
/// and no two of them share a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellTailKind {
    /// `$6018` hit with row offset `dy < 4`: the chute is stripped
    /// (`status <- $FF`, the para survives as free fall), sound `3/0`,
    /// a type-1 burst, **no score** (`$606A`/`$6070`/`$6089`/`$6096`).
    ParaChute,
    /// `$6018` hit with `dy >= 4`: the para dies (`status <- 0`, written
    /// **unconditionally**), sound `4/0`, a type-0 burst, `+2`
    /// (`$606E`/`$6070`/`$6089`/`$609D`/`$60A6`).
    ParaBody,
    /// `$5FCF` hit: the bomb dies (`status <- 0`), a type-3 burst at the
    /// bomb's **live** position, sound `6/0`, `+$19`
    /// (`$6010` → `$6B1D`/`$6B2F`/`$6B22`/`$6B2C`).
    Bomb,
    /// `$688A` hit: the flier dies (`status <- 0`), a type-2 burst at the
    /// flier's **`old_*` mirror** with its velocity bytes as the biases,
    /// sound `8/0`, `+5` (`$68E6`/`$690F`/`$6914`/`$691E`).
    Flier,
}

impl ShellTailKind {
    /// The `AddShrapnel` type byte this tail pushes (`$52E2`).
    pub const fn frag_kind(self) -> u8 {
        match self {
            ShellTailKind::ParaChute => 1,
            ShellTailKind::ParaBody => 0,
            ShellTailKind::Bomb => 3,
            ShellTailKind::Flier => 2,
        }
    }

    /// The `[$6CD5, $6CD6]` pair this tail writes. The counter byte is `$00`
    /// in all four branches (`$6075`/`$6B29`/`$691B`); the shrapnel-side
    /// tails (`$5491`/`$5552`) never touch this pair at all, which is why
    /// [`ShrapnelTails`] has no sound field and this one does.
    pub const fn sound(self) -> [u8; 2] {
        let effect = match self {
            ShellTailKind::ParaChute => 3,
            ShellTailKind::ParaBody => 4,
            ShellTailKind::Bomb => 6,
            ShellTailKind::Flier => 8,
        };
        [effect, 0]
    }

    /// The raw delta byte this tail hands `IncreaseScore` (`$5BB8`), which
    /// adds it as **packed BCD** under `sed` — `$19` is nineteen points, not
    /// twenty-five. The chute strip is the only shell tail with no delta.
    pub const fn score_delta(self) -> u8 {
        match self {
            ShellTailKind::ParaChute => 0,
            ShellTailKind::ParaBody => 2,
            ShellTailKind::Bomb => 0x19,
            ShellTailKind::Flier => 5,
        }
    }
}

/// One hit tail the frame ran, in run order.
///
/// The tails share the RNG, the score, the sound pair and the `$52E5` cursor,
/// so per-caller equality needs the *sequence*, not just the totals: two
/// frames can place the same number of fragments and still disagree about
/// which shell scored first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShellTailEvent {
    /// The shell slot (`$42F5 + 9 * i`) whose probe hit produced this tail.
    pub shell_slot: u8,
    /// Which family was hit.
    pub kind: ShellTailKind,
    /// The target's own slot: para `0..8`, bomb `0..2`, flier `0..4`.
    pub target_slot: u8,
}

/// What one `$5EAC` frame's hit tails did, counted as they ran.
///
/// Unlike [`ShrapnelTailReport`] there is no "ahead of / behind the loop"
/// split: the shell loop walks shell slots, and the fragments it spawns land
/// in the *shrapnel* pool, which this routine does not walk. Whether a
/// fragment is seen this frame is decided by the `$52EE` frame's order in the
/// caller, not here (open item: same-frame `$52EE`-after-`$5EAC` scheduling).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShellTailReport {
    /// Hit tails that ran — one burst each.
    pub hit_tails: u16,
    /// ... split by family, so a model that hits the wrong family cannot hide.
    pub para_chute: u16,
    pub para_body: u16,
    pub bomb: u16,
    pub flier: u16,
    /// RNG advances `AddShrapnel` burned across this frame's bursts — one
    /// `$5164` step per *scheduled* fragment, the schedule
    /// `(rng_lo & $03) + COUNT_TAB[kind] + (rng_hi & $01)` fixed by each call's
    /// entry RNG. Same accounting as [`ShrapnelTailReport::frag_attempts`].
    pub frag_attempts: u16,
    /// Pool slots the bursts claimed — **one count per write**, so two
    /// bursts that land on the same slot count twice (the second overwrites
    /// the first). The machine's own entry-vs-exit pool diff cannot see that
    /// case; [`ShellTailReport::frags_distinct`] is the counter it can.
    pub frags: u16,
    /// Bit `s` set once any burst has written slot `s`.
    pub frags_slot_bits: u16,
    /// ... of which landed on a record that was still live (`status != 0`).
    pub frags_overwritten: u16,
    /// The tails in run order, at most one per shell slot.
    pub events: [Option<ShellTailEvent>; SHELL_SLOTS],
    /// How many `events` entries are filled.
    pub event_count: usize,
}

/// The out-of-record writers the `$5EAC` hit tails reach: the shrapnel pool,
/// the RNG, the score, the sound pair and the `AddShrapnel` scan cursor.
///
/// This is the shell-side twin of [`ShrapnelTails`], with two differences the
/// ROM forces (see the `$52EE`/`$5EAC` contrast table in
/// `docs/sabotage-domain-evaluation.md`):
///
/// - the sound pair `$6CD5`/`$6CD6` **is** in the shell tails and **is not**
///   in the shrapnel tails — the shrapnel hit legs never write it, every shell
///   hit tail does. The pair is global machine state, not shell property: the
///   para landing legs (`ParaWorld::sound`, `7/0` and `0/0`) and the fire tail
///   (`FireWorld::sound`, `1/0` conditionally) write the same two bytes;
/// - the tail order differs per family, and the two families disagree for the
///   *same* family: the shrapnel para tail writes status and score **before**
///   its burst (`$550C`/`$5522` precede `$553B`), the shell para tail runs
///   sound → burst → status → score (`$6070`/`$6089`/`$609D`/`$60A6`). Since
///   `IncreaseScore` XORs the delta into `rng_lo` (`$5BBE`), the order is
///   directly observable in the next burst's fragment geometry — so the two
///   families cannot share one tail helper.
pub struct ShellTails<'a> {
    /// The `$5850` pool the bursts scatter into (fourteen slots).
    pub shrapnel: &'a mut [Shrapnel; SHRAPNEL_SLOTS],
    /// `$42E4`/`$42E5` — the RNG both `AddShrapnel` and `IncreaseScore` move.
    pub rng: &'a mut u16,
    /// `$42EB`/`$42EC` — the score pair `IncreaseScore` adds to.
    pub score: &'a mut Bcd16,
    /// `[$6CD5, $6CD6]` — the sound effect/counter pair. Last tail wins;
    /// a frame with no tail leaves it untouched, which the fixtures use as a
    /// witness that a quiet frame really was quiet.
    pub sound: &'a mut [u8; 2],
    /// `$52E5` — the `AddShrapnel` scan cursor, carried in from the caller
    /// (out-of-`$5EAC` spawn callers, and the `$52EE` tails, move it too).
    pub shrapnel_cursor: &'a mut u8,
    /// What the tails did. The frame accumulates into it and never clears it.
    pub report: ShellTailReport,
}

impl ShellTailReport {
    /// How many different pool slots this frame's bursts touched. This is the
    /// counter a machine-side pool diff can reproduce even when two bursts
    /// landed on the same slot, so it is the one the fixtures reconcile
    /// against the board.
    pub fn frags_distinct(&self) -> u16 {
        u16::try_from(self.frags_slot_bits.count_ones()).unwrap_or(u16::MAX)
    }
}

impl<'a> ShellTails<'a> {
    /// `$510E`: one hit tail's burst, run at the machine's moment with the
    /// machine's own parameter record. Counts the scheduled fragment steps
    /// from the **entry** RNG (the schedule is read before the call burns it)
    /// and tallies the slots the call claimed. 【P199c】returns the call's own RNG
    /// chain so the caller can date it on the frame's write axis.
    fn burst(&mut self, spawn: &ShrapnelSpawn) -> RngSteps {
        let before = *self.shrapnel;
        let rng_entry = *self.rng;
        self.report.frag_attempts +=
            (rng_entry & 3) + u16::from(COUNT_TAB[spawn.kind as usize]) + ((rng_entry >> 8) & 1);
        let result = add_shrapnel(self.shrapnel, *self.rng, *self.shrapnel_cursor, spawn);
        *self.rng = result.rng;
        *self.shrapnel_cursor = result.last_slot;
        // 【P199c】The chain leaves with the return value: these tails never hold the
        // page, but their caller runs inside [`shell_frame`] next to a
        // [`FrameFeed`], which dates it at the machine's moment.
        self.report.hit_tails += 1;
        for (slot, (was, now)) in before.iter().zip(self.shrapnel.iter()).enumerate() {
            if shrapnel_spawn_fields_match(was, now) {
                continue;
            }
            self.report.frags += 1;
            self.report.frags_slot_bits |= 1 << slot;
            if was.status != 0 {
                self.report.frags_overwritten += 1;
            }
        }
        result.steps
    }

    /// `$6CD5`/`$6CD6` plus the per-family counters and the event record, run
    /// at the point in the tail where the machine writes the sound byte.
    fn note(&mut self, shell_slot: usize, kind: ShellTailKind, target_slot: usize) {
        self.sound.copy_from_slice(&kind.sound());
        match kind {
            ShellTailKind::ParaChute => self.report.para_chute += 1,
            ShellTailKind::ParaBody => self.report.para_body += 1,
            ShellTailKind::Bomb => self.report.bomb += 1,
            ShellTailKind::Flier => self.report.flier += 1,
        }
        assert!(
            self.report.event_count < SHELL_SLOTS,
            "more hit tails than shell slots in one $5EAC frame"
        );
        self.report.events[self.report.event_count] = Some(ShellTailEvent {
            shell_slot: shell_slot as u8,
            kind,
            target_slot: target_slot as u8,
        });
        self.report.event_count += 1;
    }
}

/// `$60A2`/`$6B2C`/`$691E`: the tail's `IncreaseScore`, run at its own slot of
/// the tail's order (the chute strip has no delta and never reaches here).
///
/// P77b: with the page in the frame ([`FrameFeed::Page`]) the routine's two
/// `JSR $5C12` calls run as well — draw the **old** value (the erase on a page
/// that holds the digits), add, draw the new one — through
/// [`increase_score_with_screen`]. The frame owns the page and the tails own the
/// arithmetic, so the page handle meets the score/RNG handles at exactly this
/// point, which is also the machine's (`$5BC4` sits between the sound write and
/// the `ADC`s, `$5BDC` after them). A [`FrameFeed::Resolver`] feed keeps the
/// page-less [`increase_score`]: same RNG trail, same BCD result, no digits to
/// repaint — the two differ in the page and in nothing else, which
/// `domain_shell_tails_tests` already pins for the arithmetic.
fn tail_score(feed: &mut FrameFeed<'_>, tails: &mut ShellTails<'_>, kind: ShellTailKind) {
    let delta = kind.score_delta();
    if delta == 0 {
        return;
    }
    match feed {
        FrameFeed::Page(page) => increase_score_with_screen(page, tails.rng, tails.score, delta),
        FrameFeed::Resolver(_) => increase_score(tails.rng, tails.score, delta),
    }
}

/// `$5ECA-$5ED0` and `$5F9B-$5FA0`: the shell leg's **one-pixel** HIRES pass.
///
/// Both legs are the same three instructions, differing only in where the index
/// comes from. `@EraseShell` takes the x-hi from the record (`$5EB6 LDX $42F6,Y`)
/// and the row from `shell_y_hi` (`$5EB9-$5EC4` resolves `hires_addr[y_hi]` into
/// `$77:$76`); the budget-exhausted draw takes the x-hi from `$7D` and the row
/// from the latch, which is why it lands on the *final* pixel. Both then run
/// `LDY $4EDE,X` / `LDA $4FF6,X` / `EOR ($76),Y` / `STA ($76),Y` — one byte, one
/// bit, the same address law as [`Screen::pixel_addr`] and the same merge as
/// [`Screen::xor_draw`] with a one-byte sprite that [`muzzle_flash_pass`] uses.
///
/// Two consequences of the merge being an XOR, both measured rather than assumed:
///
/// - **an "erase" on a dark page lights a pixel.** The machine's own P64 fixtures
///   note it (fixture witness ④), and it is why the entry pass is not optional
///   bookkeeping: skip it and the page differs from the machine's by exactly the
///   entry pixels of the live slots.
/// - **a shell that does not move a whole pixel draws back over its own erase.**
///   When the per-step delta's integer bytes are zero on both axes the last
///   probe, the erase and the draw are all the same cell, and the page ends the
///   frame as it started — the frame is *silent* on the page without the page
///   being untouched by the routine.
///
/// # Panics
///
/// Through [`Screen::pixel_addr`] / [`Screen::xor_draw`] on an x outside the x
/// tables or a row outside the line table. The exit draw is safe by construction
/// (the step loop retires at `x_hi == 0` and `y_hi >= $BE` first); the entry erase
/// runs on whatever the record holds, and [`update_shells_with_page`] documents
/// what that means for an out-of-contract record.
pub fn shell_pixel_pass(page: &mut Screen, x_hi: u8, y_hi: u8) -> bool {
    page.set_writer(PageWriter::ShellPixel);
    let x = u16::from(x_hi);
    page.xor_draw(Screen::pixel_addr(y_hi, x), &[x_pixel_mask(x)])
}

/// Where one `$5EAC` frame gets its probe answers — and whether it paints.
///
/// The two variants are the two postures this routine has had since P68:
///
/// - [`FrameFeed::Resolver`] states the answer from outside. The page, if the
///   caller has one, is not in the domain's hands, so the two [`shell_pixel_pass`]
///   legs do not run and the caller's answers are its own. Feeding an entry-time
///   page snapshot through this variant is precisely the stale feed P71 measured
///   (`stale_gate_flipped`), which is why that feed stays on this variant.
/// - [`FrameFeed::Page`] puts the page in the routine. The probe reads it through
///   [`Screen::probe_pixel`] and the passes write it through
///   [`shell_pixel_pass`], so the byte step *k* consumes already carries the
///   current slot's entry erase and the earlier slots' exit draws. There is no
///   second copy to go stale.
pub enum FrameFeed<'a> {
    /// Caller-resolved probe answers; no page, so no pixel passes.
    Resolver(&'a mut dyn FnMut(u8, u8) -> bool),
    /// The live page: probes read it, `$5ECA`/`$5F9B` write it.
    Page(&'a mut Screen),
}

impl FrameFeed<'_> {
    /// `$5F70 and ($76),Y`, on whatever this feed answers from.
    ///
    /// The [`FrameFeed::Page`] arm goes through [`Screen::shell_probe_pixel`], not
    /// [`Screen::probe_pixel`]: a witness watching a ride needs the reading stream
    /// this routine actually produced, in this order, and the only place that is
    /// certain of all three is the page itself. Unarmed, that entry is
    /// `probe_pixel` with one branch added.
    fn lit(&mut self, x_hi: u8, y_hi: u8) -> bool {
        match self {
            Self::Resolver(resolve) => resolve(x_hi, y_hi),
            Self::Page(page) => page.shell_probe_pixel(y_hi, u16::from(x_hi)),
        }
    }

    /// The one-byte XOR at `(x_hi, y_hi)`; a no-op while the page is outside.
    fn paint(&mut self, x_hi: u8, y_hi: u8) {
        if let Self::Page(page) = self {
            shell_pixel_pass(page, x_hi, y_hi);
        }
    }

    /// 【P199c】Date one hit tail's own RNG chain on the frame's write axis; a no-op
    /// while the page is outside, which is the honest gap rather than a position of
    /// zero - the same rule [`ShrapnelFrameFeed::note_rng_step`] states for the
    /// shrapnel side. Called at the `JSR $510E` moment, so the burst's stores sit
    /// where the machine put them: after the probe paints that stepped on, before
    /// the sound byte and the score add the same tail writes.
    fn note_rng_steps(&mut self, steps: RngSteps) {
        if let Self::Page(page) = self {
            page.note_rng_steps(steps);
        }
    }
}

/// `$5EAC-$5FCE`: the eight-slot shell frame — motion, the two boundary
/// retirements, the probe gate, the ordered parity legs and (optionally) the
/// hit tails — shared by [`update_shells_with_collisions`] and
/// [`update_shells_with_tails`].
///
/// The legs read the **live** records: a para the tails stripped to `$FF`
/// this frame is still testable by a later shell (`$6018` gates on
/// `old_status`, which nothing here writes), and a bomb or flier the tails
/// cleared stays testable for the rest of the frame too, because the
/// `$5FD1` bomb gate ORs `status` with the untouched `old_status` mirror —
/// the machine's own "kill is not visible until the next frame's mirror
/// re-latch", which the fixtures pin.
fn shell_frame(
    shells: &mut [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    world: &mut ShellCollisionWorld<'_>,
    mut tails: Option<&mut ShellTails<'_>>,
    mut feed: FrameFeed<'_>,
) {
    // 【P291】Contract guard — unreachable from machine-shaped states: these
    // two asserts are the effective guards of the four public `_with_*`
    // entries (the pageless [`update_shells`] repeats them at its own head),
    // and the induction there applies unchanged — `gun_angle` is the
    // snapshot's `$42EA`, which write-site induction keeps within 0..=52
    // (zero being reachable only as the single frozen frame documented at
    // [`update_shells`]), and `steerable` is `$60AD`, written only to 0 or 1
    // by the restart keys (`$404E`/`$4059`). Only a hand-crafted state can
    // present anything else.
    assert!(
        steerable <= 1,
        "is_steerable flag {steerable} outside the 0..=1 contract"
    );
    if steerable != 0 {
        assert!(
            (0..=52).contains(&gun_angle),
            "gun angle {gun_angle} outside the 0..=52 contract"
        );
    }
    for (shell_slot, shell) in shells.iter_mut().enumerate() {
        if !shell.is_active() {
            continue;
        }
        let (dx, dy, steps) = shell_motion_latch(shell, steerable, gun_angle);
        // `$5ECA-$5ED0` `@EraseShell`, **before** the step loop: the pixel at the
        // record's pre-motion position goes through [`shell_pixel_pass`]. It runs for
        // every active slot, so a shell that retires on its very first step has
        // already toggled that byte — and the retirement never takes it back, because
        // `$5FBB` writes only the record.
        feed.paint(shell.x.hi, shell.y.hi);
        // The machine integrates through the zero-page latches ($7D-$80);
        // the record only sees the write-back at $5FA2 when the shell
        // survives the budget.
        let mut x = shell.x.raw();
        let mut y = shell.y.raw();
        let mut retired = false;
        for _ in 0..steps {
            x = x.wrapping_add(dx.raw());
            let x_hi = (x >> 8) as u8;
            if x_hi == 0 {
                // `$5F4A` BEQ: the position wrapped below one pixel.
                retired = true;
                break;
            }
            y = y.wrapping_sub(dy.raw());
            let y_hi = (y >> 8) as u8;
            if y_hi >= 0xbe {
                // `$5F59` CMP + BCS: the shell left the top of the field.
                retired = true;
                break;
            }
            if !feed.lit(x_hi, y_hi) {
                // `$5F72` BEQ @NoColl: the pixel is dark, the parity leg
                // never runs.
                continue;
            }
            // `$5F7A`-`$5F91`: the caller's ordered parity tests. The first
            // hit retires the shell ($5FBB) and the bcc skips the remaining
            // routines, so at most one tail runs per step.
            let mut hit = false;
            let mut para_hit = None;
            for (slot, para) in world.paras.iter_mut().enumerate() {
                if shell_hits_para(x_hi as u16, y_hi, para) {
                    para_hit = Some((slot, *para));
                    break;
                }
            }
            if let Some((slot, para)) = para_hit {
                // `$605B-$6061`: the row offset picks the flag, and the flag
                // *is* the burst's kind byte — chute rows (dy < 4) spawn a
                // type-1 burst, body rows a type-0 one.
                let chute = y_hi.wrapping_sub(para.old_y) < 4;
                let kind = if chute {
                    ShellTailKind::ParaChute
                } else {
                    ShellTailKind::ParaBody
                };
                if let Some(t) = tails.as_mut() {
                    // $6070: sound first ...
                    t.sound.copy_from_slice(&kind.sound());
                    // ... $6089: the burst at the para's drawn position
                    // (x / old_y) with the $02 y-velocity bias ...
                    let steps = t.burst(&ShrapnelSpawn {
                        kind: kind.frag_kind(),
                        row: para.old_y,
                        col_hi: para.x,
                        y_velocity_bias_raw: 0x02,
                        ..ShrapnelSpawn::default()
                    });
                    // 【P199c】`$6089` - the burst's own stores, dated before the
                    // status write and the score add that follow it.
                    feed.note_rng_steps(steps);
                }
                // $6096/$609D: status after the burst, written
                // unconditionally (the shrapnel-side para leg's $5517
                // conditional clear is a different routine).
                world.paras[slot].status = if chute { 0xff } else { 0 };
                if let Some(t) = tails.as_mut() {
                    // $60A6: score last, and only for a body row.
                    tail_score(&mut feed, t, kind);
                    t.note(shell_slot, kind, slot);
                }
                hit = true;
            }
            if !hit {
                let mut bomb_hit = None;
                for (slot, bomb) in world.bombs.iter_mut().enumerate() {
                    if shell_hits_bomb(x_hi as u16, y_hi, bomb) {
                        bomb_hit = Some((slot, *bomb));
                        break;
                    }
                }
                if let Some((slot, bomb)) = bomb_hit {
                    // $6010: status clears first — the mirror stays, so the
                    // slot remains testable (see the frame doc).
                    world.bombs[slot].status = 0;
                    if let Some(t) = tails.as_mut() {
                        // $6B2F inside BombShotFx: the burst runs before the
                        // sound write, and it reads the bomb's **live**
                        // x_lo/x_hi/y — while the hit test above used
                        // old_x_hi/old_y. Two coordinate sources, one frame.
                        let steps = t.burst(&ShrapnelSpawn {
                            kind: ShellTailKind::Bomb.frag_kind(),
                            row: bomb.y,
                            col_hi: bomb.x_hi,
                            col_lo: bomb.x_lo.wrapping_add(3),
                            ..ShrapnelSpawn::default()
                        });
                        // 【P199c】`$6B2F` inside BombShotFx: burst first, sound and
                        // the `+$19` after - so the chain lands ahead of both.
                        feed.note_rng_steps(steps);
                        // $6B22/$6B29, then the $6B2C tail call into
                        // IncreaseScore(#$19) inside the same routine — a
                        // BCD add, so nineteen points.
                        t.sound.copy_from_slice(&ShellTailKind::Bomb.sound());
                        tail_score(&mut feed, t, ShellTailKind::Bomb);
                        t.note(shell_slot, ShellTailKind::Bomb, slot);
                    }
                    hit = true;
                }
            }
            if !hit {
                let flier_hit =
                    shell_hits_flier(x_hi as u16, y_hi, world.fliers, world.flier_bitmaps);
                if let Some(slot) = flier_hit {
                    // $68E6: status clears first, mirror stays.
                    world.fliers[slot as usize].status = 0;
                    if let Some(t) = tails.as_mut() {
                        let flier = world.fliers[slot as usize];
                        // $690F: geometry from the old_* mirror, with the
                        // velocity bytes used raw as the bias bytes ($510E
                        // does the x8 itself).
                        let steps = t.burst(&ShrapnelSpawn {
                            kind: ShellTailKind::Flier.frag_kind(),
                            row: flier.old_y,
                            col_hi: flier.old_x_column,
                            col_lo: flier.old_x_pixel,
                            x_velocity_bias_raw: flier.x_velocity,
                            y_velocity_bias_raw: flier.y_velocity,
                        });
                        // 【P199c】`$690F`: burst before `$691E`'s score.
                        feed.note_rng_steps(steps);
                        // $6914/$691B, then $691E IncreaseScore(+5).
                        t.sound.copy_from_slice(&ShellTailKind::Flier.sound());
                        tail_score(&mut feed, t, ShellTailKind::Flier);
                        t.note(shell_slot, ShellTailKind::Flier, slot as usize);
                    }
                    hit = true;
                }
            }
            if hit {
                retired = true;
                break;
            }
            // A probe hit with no clash falls through to `$5F93` @NoColl:
            // the budget decrements and the loop continues.
        }
        if retired {
            shell.active = 0;
        } else {
            // `$5F9B-$5FA0`: the budget ran out, so the exit pixel goes through
            // the same one-byte XOR pass, at the position the `$5FA2` write-back is
            // about to store. A retired shell never gets here (`$5FBB` writes only
            // the record), and the draw uses the *final* latches, not the entry ones.
            feed.paint((x >> 8) as u8, (y >> 8) as u8);
            shell.x = Fixed8x8::from_raw(x);
            shell.y = Fixed8x8::from_raw(y);
        }
    }
}

/// `$5EAC-$5FCE` with the hit tails' out-of-record writes modelled: the same
/// frame as [`update_shells_with_collisions`] *plus* the `AddShrapnel`
/// bursts, the `IncreaseScore` adds, the `$6CD5`/`$6CD6` sound pair, the RNG
/// they burn and the `$52E5` cursor they drag, all tallied into
/// [`ShellTails::report`].
///
/// The three tails run the machine's own order per family, which is *not* one
/// order for all three (the whole point of passing tails at all):
///
/// | tail | order |
/// |---|---|
/// | para chute `$6059` | sound `3/0` → burst(kind 1, `y_bias=$02`) → `status <- $FF` → *(no score)* |
/// | para body `$6059` | sound `4/0` → burst(kind 0, `y_bias=$02`) → `status <- 0` → `+2` |
/// | bomb `$6B1D` | `status <- 0` → burst(kind 3, **live** `x_lo+$03`/`x_hi`/`y`) → sound `6/0` → `+$19` (19 BCD) |
/// | flier `$68F8` | `status <- 0` → burst(kind 2, **`old_*`** geometry, velocity bytes as biases) → sound `8/0` → `+5` |
///
/// The order is observable rather than cosmetic: `IncreaseScore` XORs its
/// delta's low byte into `rng_lo` (`$5BBE`) before the decimal add, so a tail
/// that scored before its burst would feed a different RNG into
/// `AddShrapnel` and place different fragments. The para chute is the one
/// tail with no score at all, so its burst sees the untouched RNG.
///
/// # Contracts
///
/// `steerable`/`gun_angle`/`probe` carry the same contract as
/// [`update_shells_with_collisions`]. `tails.shrapnel_cursor` must carry the
/// `$52E5` value the caller found on entry: out-of-`$5EAC` spawn callers
/// (`$5DEA`'s muzzle burst is not one, but the `$52EE` tails and the
/// para/flier explosion spawns are) move it between frames. `world
/// .flier_bitmaps` must be resolved through `flier_addrs` × `flier_bmp_off`
/// before the run, exactly as `$68C2-$68D8` does.
///
/// Out of the domain of *this* entry: the two XOR pixel passes — feed a page
/// too and [`update_shells_with_page_and_tails`] runs them in the same call —
/// the `$5C12` score-digit redraws that `IncreaseScore` performs into the seven
/// text pages (screen-feed domain — see `domain_screenfeed_tests.rs`), and
/// the `$5DEA` launch routine's own three-way RNG mix and `-1` score (a
/// different routine, called by the fire branch, not by `$5EAC`). The page-less
/// tick keeps [`update_shells`]' motion-only slice; with a page it runs
/// [`update_shells_with_page_and_tails`] (P77b).
pub fn update_shells_with_tails(
    shells: &mut [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    world: &mut ShellCollisionWorld<'_>,
    tails: &mut ShellTails<'_>,
    mut probe: impl FnMut(u8, u8) -> bool,
) {
    shell_frame(
        shells,
        steerable,
        gun_angle,
        world,
        Some(tails),
        FrameFeed::Resolver(&mut probe),
    );
}
/// The state `fire_shell` touches: the shell records, the launch angle and
/// the gun-destroy gate (read), the RNG and the score (written).
///
/// `gun_angle` is passed by value — the routine only reads `$42EA` — and
/// `exploding_gun_counter` mirrors `$42E8`, whose nonzero value gates the
/// routine off.
pub struct FireWorld<'a> {
    /// The `$42F5` records (stride `$09`, eight slots).
    pub shells: &'a mut [Shell; SHELL_SLOTS],
    /// `$42EA` — the current gun angle (contract `4..=52`).
    pub gun_angle: u8,
    /// `$42E8` — the gun-destroy timer: nonzero gates the routine off.
    pub exploding_gun_counter: u8,
    /// `$42E4`/`$42E5` — the RNG word, low byte `$42E4` in the low half.
    pub rng: &'a mut u16,
    /// `$42EB`/`$42EC` — the BCD score.
    pub score: &'a mut Bcd16,
    /// The HIRES page, when the caller owns one. Two of this routine's legs draw
    /// on it: `$5E5B-$5E67` XORs the one-pixel muzzle flash ([`muzzle_flash_pass`])
    /// once the screen pointer has been resolved, and `$5E7B`'s `JSR $5BE6` draws
    /// the scoreboard on both sides of its subtraction
    /// ([`reduce_score_with_screen`]). A caller that holds no page gets the
    /// identical records, RNG, score pair and sound pair with no page work, which
    /// `a_page_changes_no_fire_state_at_all` pins across the angle range.
    pub screen: Option<&'a mut Screen>,
    /// `[$6CD5, $6CD6]` — the sound pair, **read** at `$5E69` before it may
    /// be armed: the tail stores `1/0` only over an idle pair (`BMI` at
    /// `$5E6C`, i.e. any value `>= $80` — the same class `$6C7E` treats as
    /// idle) or over effect `1` already sounding (`$5E6E` `CMP #$01`). Every
    /// other sounding effect survives the shot: firing may not interrupt it.
    /// Borrowed the way `ParaWorld::sound` borrows the same pair.
    pub sound: &'a mut [u8; 2],
}

/// `$5DEA-$5E82`: allocate a shell at the muzzle — the routine the
/// keyboard fire branch (`$419E`) and the paddle fire button (check_button
/// 's `JSR $4258`) call.
///
/// The sequence is the machine's:
///
/// - `$5DEA-$5DED`: the gun-destroy timer gates the routine — `$42E8`
///   nonzero (the gun is exploding) returns without writing anything.
/// - `$5DEF-$5DFD`: the find loop walks the eight records at stride `$09`
///   and takes the first with `status == 0`; no free slot returns without
///   writing anything (the `$0C` reload a calling check_button performs
///   happens whatever this decides).
/// - `$5E00-$5E0A`: the record wakes — `status <- 1`, both lo bytes `0`.
/// - `$5E0D-$5E28`: the velocity latches from [`SHELL_DELTA_TABLE`] at
///   `gun_angle * 4` — the same steered read `update_shells` performs.
/// - `$5E2B-$5E41`: the muzzle position — [`SHELL_MUZZLE_ANGLE_TABLE`] at
///   the angle picks the `$5E83`/`$5E84` entry for the x-hi/y-hi bytes.
/// - `$5E38`/`$5E4A`/`$5E55`: the three RNG mixes the machine performs on
///   the way to the screen pointer — low `^=` muzzle x-hi, high `^=` screen hi,
///   low `^=` screen lo (the second low mix rides the first mix's result). The
///   pointer those reads build is the muzzle line, so a caller that owns a page
///   also gets the draw at `$5E5B-$5E67` (see [`muzzle_flash_pass`]) **and** the
///   【P199b】 three [`RngWriter::MuzzleMix`] arrivals the mixes stamp ahead of it;
///   the mixes are what a pageless caller can still observe.
/// - `$5E69-$5E78`: the sound tail — `world.sound <- [1, 0]`, but only when
///   `$6CD5` is negative (the idle class) or already `1`; any other sounding
///   effect is left as it stands, because a shot must not interrupt an
///   effect mid-flight. The read is the routine's own entry into the pair,
///   so a frame whose earlier writers (a para landing at `$4B50`, a shell
///   tail at `$6070`) left something sounding really does swallow the shot's
///   sound. Both early returns above sit ahead of it, so a request that
///   launched nothing arms nothing.
/// - `$5E7B-$5E7F`: `JSR $5BE6` reduce_score with `A = 1`, `X = 0` — the
///   score loses one BCD unit, clamped at zero
///   ([`subtract_score_clamped`](crate::rules::subtract_score_clamped)), drawn on
///   both sides of the subtraction through [`reduce_score_with_screen`] when
///   `world.screen` is `Some`; a frame that owns no page leaves the redraw out.
///
/// Returns whether a shell was allocated.
///
/// # Contracts
///
/// `gun_angle` mirrors `$42EA`: the tracking writers clamp into `4..=52`
/// (see [`update_shells`]), and the entry gate keeps the post-explode zero
/// window (where the timer is nonzero) out of this routine — so the angle
/// here is always `4..=52`; an out-of-contract angle panics rather than
/// silently indexing outside [`SHELL_MUZZLE_ANGLE_TABLE`].
pub fn fire_shell_step(world: &mut FireWorld<'_>) -> bool {
    // `$5DEA-$5DED`: the gun-destroy timer gates the routine.
    if world.exploding_gun_counter != 0 {
        return false;
    }
    // `$5DEF-$5DFD`: the first free record — the machine walks X in steps
    // of nine up to `$48`, the same eight records in the same order.
    let Some(slot) = world.shells.iter().position(|shell| !shell.is_active()) else {
        return false;
    };
    // `$5E0D-$5E12`: the velocity index — the current gun angle doubled
    // twice (×4).
    // 【P291】Contract guard — unreachable from machine-shaped states: the
    // gate above admits the routine only while `$42E8` is zero, and `$42EA`
    // is zero only at the `$FF` explode edge and the window frame that
    // follows it, where the timer stands at `$63` — the gate returns long
    // before the index. `explode_gun` is the sole writer of zero
    // (`$6C06-$6C08`), reloading the timer in the same stroke
    // (`$41F7-$41F9`); the gate-free tracking step (`$41CA`, every frame,
    // after `do_updates`) lifts the zero back to 4 on the next frame, so
    // every frame that reaches this assert carries a `$42EA` in 4..=52. The
    // P53 seed sweep diffs the angle against the real ROM on every countdown
    // frame (`domain_tick_frame_tests`), which pins the bounce. Only a
    // hand-crafted state reaches the panic below.
    assert!(
        (4..=52).contains(&world.gun_angle),
        "gun angle {} outside the 4..=52 contract",
        world.gun_angle
    );
    let index = world.gun_angle as usize * 4;
    // `$5E2B-$5E31`: the muzzle entry the position tables index.
    let muzzle = SHELL_MUZZLE_ANGLE_TABLE[world.gun_angle as usize] as usize;
    let x_hi = SHELL_MUZZLE_X_TABLE[muzzle];
    let y_hi = SHELL_MUZZLE_Y_TABLE[muzzle];
    // `$5E00-$5E28`: wake the record and latch the launch state.
    let shell = &mut world.shells[slot];
    shell.active = 1;
    shell.x = Fixed8x8::new(x_hi, 0);
    shell.y = Fixed8x8::new(y_hi, 0);
    shell.dx = Fixed8x8::new(SHELL_DELTA_TABLE[index + 3], SHELL_DELTA_TABLE[index + 2]);
    shell.dy = Fixed8x8::new(SHELL_DELTA_TABLE[index + 1], SHELL_DELTA_TABLE[index]);
    // `$5E38`/`$5E4A`/`$5E55`: the three RNG mixes — low byte `$42E4`,
    // high byte `$42E5`, the state word in the snapshot's byte order. Each mix is
    // followed immediately by its own `STA`, so 【P199b】 stamps each mix's word the
    // moment it exists: a page-carrying launch reads back three consecutive
    // [`RngWriter::MuzzleMix`] arrivals (detail 0/1/2) with zero page stores behind
    // them — the flash is this leg's first write, so a mix placed after any store
    // would claim a position the machine's `STA` never occupied.
    *world.rng ^= x_hi as u16;
    if let Some(page) = world.screen.as_deref_mut() {
        page.note_rng_draw(RngWriter::MuzzleMix, 0, *world.rng);
    }
    *world.rng ^= (SHELL_MUZZLE_SCREEN_HI_TABLE[y_hi as usize] as u16) << 8;
    if let Some(page) = world.screen.as_deref_mut() {
        page.note_rng_draw(RngWriter::MuzzleMix, 1, *world.rng);
    }
    *world.rng ^= SHELL_MUZZLE_SCREEN_LO_TABLE[y_hi as usize] as u16;
    if let Some(page) = world.screen.as_deref_mut() {
        page.note_rng_draw(RngWriter::MuzzleMix, 2, *world.rng);
    }
    // `$5E5B-$5E67`: the muzzle flash. `$5E45`/`$5E50` above already resolved the
    // screen pointer to the muzzle's line, so a caller that owns the page gets the
    // one-pixel XOR the machine writes next; a pageless caller does not, and loses
    // nothing else.
    if let Some(page) = world.screen.as_deref_mut() {
        muzzle_flash_pass(page, x_hi, y_hi);
    }
    // `$5E69-$5E78`: the fire tail. `LDA $6CD5` / `BMI $5E72` / `CMP #$01` /
    // `BNE $5E7B`: idle (any value >= $80) or effect 1 already running
    // re-arms at step 0; anything else sounding keeps the pair. Sits after
    // the three RNG mixes and ahead of reduce_score, and neither store burns
    // the RNG, so the pair is the only thing this can be seen moving.
    if world.sound[0] & 0x80 != 0 || world.sound[0] == 1 {
        *world.sound = [1, 0];
    }
    // `$5E7B-$5E7F`: reduce_score(1, 0) — clamped at zero, with `$5BEC`/`$5C0E`
    // drawing the scoreboard on both sides of the subtraction when the caller
    // owns the page. Destructured so the page and the score pair can be borrowed
    // at once; the arithmetic is the same either way.
    let FireWorld { screen, score, .. } = world;
    match screen {
        Some(page) => reduce_score_with_screen(page, score, Bcd16::new(1, 0)),
        None => **score = subtract_score_clamped(**score, Bcd16::new(1, 0)),
    }
    true
}

/// What the gun-timer tail decided this frame: the machine either continues
/// the main loop or leaves it for the warm restart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunTimerOutcome {
    /// The timer stayed live (or was zero — the tail jumped straight back).
    /// The machine `JMP`s to `MAIN`.
    Continued,
    /// The DEC hit zero — the machine `JMP`s to `warm_init` (`$400E`). The
    /// tick has nowhere to jump, so the caller mirrors warm init's first
    /// deterministic action (the high-score copy) and raises the snapshot's
    /// restart flag (see
    /// [`DomainSnapshot::awaits_key`](crate::state::DomainSnapshot::awaits_key)).
    Restart,
}

/// The state the gun-timer tail (`$41E8-$4204`) touches: the timer itself,
/// the gun angle `explode_gun` zeroes, the shrapnel board the explosion
/// spawn writes and the RNG/scan cursor the spawn spends.
pub struct GunTimerWorld<'a> {
    /// `$42E8` — the gun-destroy timer: read every frame, reloaded `$64` on
    /// the explode edge, DEC'd otherwise.
    pub exploding_gun_counter: &'a mut u8,
    /// The HIRES page, when the caller owns one (P77c). The explode edge's
    /// `JSR $4624` is the one gun redraw the frame runs while the `$4157` gate is
    /// closed, and it is a *pure erase*: the new angle is zero and angle zero's
    /// sprite window is `gun_erase`, so the page loses the old barrel and gains
    /// nothing. A caller holding no page gets the same records, RNG, cursor and
    /// timer with no page work.
    pub screen: Option<&'a mut Screen>,
    /// `$42EA` — the current gun angle; `explode_gun` stores zero into it.
    /// The zero breaks the `4..=52` contract the other writers keep — that
    /// is the machine's behavior: `fire_shell_step`'s entry gate
    /// (`$42E8 != 0`) returns before its angle assertion, and
    /// [`gun_turn_step`](crate::rules::gun_turn_step) is pure wrapping
    /// arithmetic, so turning from zero is safe (0 → at most +4 a frame).
    pub current_gun_angle: &'a mut u8,
    /// `$42E9` — the old gun angle. The explode edge's `redraw_gun` call
    /// (`$6C0B`) ends with `LDA $42EA; STA $42E9`: with the angle just
    /// zeroed, the latch always lands on zero (when it was already zero
    /// the redraw's `BEQ` skips the latch and the value stays zero). With a
    /// page in hand the redraw's screen XOR runs too — a pure erase, since
    /// angle zero's window is `gun_erase`.
    pub old_gun_angle: &'a mut u8,
    /// The `$5850` records (twelve parallel fields, fourteen slots).
    pub shrapnel: &'a mut [Shrapnel; SHRAPNEL_SLOTS],
    /// `$52E5` — the shrapnel slot-scan cursor.
    pub shrapnel_cursor: &'a mut u8,
    /// `$42E4`/`$42E5` — the RNG word, low byte `$42E4` in the low half.
    pub rng: &'a mut u16,
    /// RAM `$6C5B` — `explode_gun`'s once flag for the gun pedestal. Owned by
    /// the caller (it is game state, surviving across frames) and read/written
    /// exactly where the machine does: tested at `$6C0E`, stored at `$6C18`.
    pub gun_base_drawn: &'a mut bool,
}

/// `$41E8-$4204`: the gun-timer tail — the last bytes of the machine frame.
///
/// The sequence is the machine's:
///
/// - `$41E8-$41ED`: `LDA $42E8`/`BNE` — a zero timer jumps straight back to
///   `MAIN`; nothing is written, not even the DEC.
/// - `$41F0-$41F9`: `CMP #$FF` — the `$FF` edge runs `explode_gun` (`$6C06`)
///   once and reloads the timer with `$64`.
/// - `$41FC-$4204`: `DEC $42E8`; a zero result leaves for `warm_init`
///   (`$400E`) instead of back to `MAIN` — the [`GunTimerOutcome::Restart`]
///   the tick turns into the high-score copy plus the restart flag.
///
/// `explode_gun` (`$6C06-$6C30`) writes, inside the domain:
///
/// - `$6C06-$6C08`: `LDX #$00`/`STX $42EA` — the gun angle goes to zero
///   (the contract note lives on [`GunTimerWorld::current_gun_angle`]).
/// - `$6C0B`: the `redraw_gun` JSR latches the old angle — its tail is
///   `LDA $42EA; STA $42E9`, and with the angle just zeroed the latch
///   ([`GunTimerWorld::old_gun_angle`]) lands on zero. The screen XOR it
///   performs stays out of the domain.
/// - `$6C1B-$6C30`: six `PHA`s spawn the burst through `add_shrapnel`
///   (`$510E`) — the push order (bottom → top) is `$04,$12,$02,$A4,$00,$FC`
///   and the callee's eight-`PLA` discipline pops the `JSR` return address
///   plus the six parameters (the `spawn` module doc pins the convention;
///   the stack balances because `$513D`/`$5140` re-push the address bytes).
///   The spawn map: kind=`$04`, row=`$A4`, col_lo=`$02`, col_hi=`$12`,
///   x/y velocity bias raw = `$00`/`$FC`.
///
/// - `$6C0E-$6C18`: the `$6C5B` once flag gates `draw_gun_base` (`$6C31`),
///   the pedestal's 6-row × 3-column XOR with `[AA,D5,80]`. First explode
///   since init: the flag is zero, so the pedestal XOR runs (when the caller
///   owns a page) and the flag becomes one. Every later explode skips it.
///   Because restart both clears the flag (`$5D5A`) and draws the pedestal
///   ungated (`$5DDB`), that *first* explode is a second XOR over the
///   pedestal init already painted — it removes it. See
///   [`Screen::gun_base_pass`](crate::Screen::gun_base_pass).
///
/// Out of the domain here: the six `PHA` spawn parameters' effect on the
/// machine's stack, and the `$5DDB` call's own pedestal paint, which belongs
/// to the init path ([`crate::machine_shape::restart_step`]) rather than to this tail.
pub fn gun_timer_step(world: &mut GunTimerWorld<'_>) -> GunTimerOutcome {
    // `$41E8-$41ED`: a zero timer returns without writing anything — the
    // DEC itself is skipped.
    if *world.exploding_gun_counter == 0 {
        return GunTimerOutcome::Continued;
    }
    // `$41F0-$41F9`: the `$FF` edge — explode once, reload the timer.
    if *world.exploding_gun_counter == 0xff {
        // `$6C06-$6C08`: the gun angle goes to zero.
        *world.current_gun_angle = 0;
        // `$6C0B`: the explode edge's redraw_gun. With a page the routine
        // erases the barrel the gun was standing in (`gun_swing_pass`
        // old→zero, and zero's window is `gun_erase`, so nothing is drawn
        // back); its tail `LDA $42EA; STA $42E9` then latches the old angle
        // onto the zeroed value (the `BEQ` skip when it was already zero
        // leaves zero in place, and stores nothing on the page either).
        if let Some(page) = world.screen.as_deref_mut() {
            page.gun_swing_pass(*world.old_gun_angle, 0);
        }
        *world.old_gun_angle = 0;
        // `$6C0E-$6C18`: the pedestal, once. The gate is *only* this flag —
        // inside `draw_gun_base` the 6×3 XOR is unconditional — and the flag is
        // a RAM byte, so it flips whether or not the caller owns a page. A
        // pageless caller therefore still owes `$6C5B`, and must not model the
        // draw as "whenever there is a page".
        if !*world.gun_base_drawn {
            if let Some(page) = world.screen.as_deref_mut() {
                page.gun_base_pass();
            }
            *world.gun_base_drawn = true;
        }
        // `$6C1B-$6C30`: the burst — the six bytes explode_gun pushes.
        let spawn = ShrapnelSpawn {
            kind: 0x04,
            row: 0xa4,
            col_lo: 0x02,
            col_hi: 0x12,
            x_velocity_bias_raw: 0x00,
            y_velocity_bias_raw: 0xfc,
        };
        let result = add_shrapnel(world.shrapnel, *world.rng, *world.shrapnel_cursor, &spawn);
        *world.rng = result.rng;
        *world.shrapnel_cursor = result.last_slot;
        // 【P198a】The burst's stores land on the frame's write axis right here. The
        // machine's own order inside the explode edge - `$6C0B` redraw_gun, `$6C0E`
        // pedestal, `$6C1B` the burst `JSR $510E` - puts both page passes above
        // *before* `$5169`'s first store, so dating the whole chain at this instant is
        // machine order, not a rounding. Without a page the chain stays unplaced: the
        // honest gap, not a position of zero.
        if let Some(page) = world.screen.as_deref_mut() {
            page.note_rng_steps(result.steps);
        }
        // `$41F7-$41F9`: reload the timer with `$64`.
        *world.exploding_gun_counter = 0x64;
    }
    // `$41FC-$4204`: DEC — a zero result leaves the frame for warm init.
    *world.exploding_gun_counter = world.exploding_gun_counter.wrapping_sub(1);
    if *world.exploding_gun_counter == 0 {
        GunTimerOutcome::Restart
    } else {
        GunTimerOutcome::Continued
    }
}

#[cfg(test)]
mod flier_create_tests {
    use super::*;

    /// Runs `update_flier_create` once over the given state and returns the
    /// diffed board (fliers, rng).
    fn run_create(
        fliers: [Flier; FLIER_SLOTS],
        rng: u16,
        bomber_mode: u8,
        wave_counter: u8,
        threshold: u8,
    ) -> ([Flier; FLIER_SLOTS], u16) {
        let mut fliers = fliers;
        let mut rng = rng;
        update_flier_create(
            &mut fliers,
            &mut rng,
            0,
            0,
            bomber_mode,
            wave_counter,
            threshold,
        );
        (fliers, rng)
    }

    /// A live flier record — the fields the lane scan reads.
    fn live_flier(status: u8, y: u8) -> Flier {
        Flier {
            old_status: status,
            status,
            y,
            ..Flier::default()
        }
    }

    #[test]
    fn an_active_sabotage_side_stops_the_gate() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let mut rng = 0x0000;
        update_flier_create(&mut fliers, &mut rng, 1, 0, 0, 0, 0xFF);
        assert_eq!(fliers, [Flier::default(); FLIER_SLOTS]);
        assert_eq!(rng, 0x0000);
    }

    #[test]
    fn a_pending_delay_stops_the_gate() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let mut rng = 0x0000;
        update_flier_create(&mut fliers, &mut rng, 0, 1, 0, 0, 0xFF);
        assert_eq!(fliers, [Flier::default(); FLIER_SLOTS]);
        assert_eq!(rng, 0x0000);
    }

    #[test]
    fn an_above_threshold_draw_backs_off_but_still_spends_the_rng() {
        // lo $10 + $43 = $53 ≥ $20 — the gate backs off, but the step stays.
        let (fliers, rng) = run_create([Flier::default(); FLIER_SLOTS], 0x0010, 0, 0, 0x20);
        assert_eq!(rng, 0x0053);
        assert_eq!(fliers, [Flier::default(); FLIER_SLOTS]);
    }

    #[test]
    fn a_low_byte_carry_increments_the_high_byte() {
        // lo $F0 + $43 wraps to $33 and carries into hi $10 → $11; the
        // draw $33 < $FF spawns a leftward helicopter on row 0.
        let (fliers, rng) = run_create([Flier::default(); FLIER_SLOTS], 0x10F0, 0, 0, 0xFF);
        assert_eq!(rng, 0x1133);
        assert_eq!(
            fliers[0],
            Flier {
                y: FLIER_ROWS[0],
                x_column: 0x26,
                x_velocity: 0xFD,
                status: 4,
                ..Flier::default()
            }
        );
    }

    #[test]
    fn a_full_table_ends_the_gate() {
        let fliers = [
            live_flier(2, 0x04),
            live_flier(2, 0x12),
            live_flier(2, 0x20),
            live_flier(2, 0x2E),
        ];
        let (after, rng) = run_create(fliers, 0x0000, 0, 0, 0xFF);
        assert_eq!(after, fliers);
        assert_eq!(rng, 0x0043);
    }

    #[test]
    fn the_first_free_slot_wins_in_slot_order() {
        // Slots 0 and 1 are occupied — unlike the bomb gate, the spawn
        // takes the first free record in slot order: slot 2. Both sit off
        // the spawn row, so the lane scan ignores them.
        let fliers = [
            live_flier(2, 0x12),
            live_flier(4, 0x20),
            Flier::default(),
            Flier::default(),
        ];
        let (after, _) = run_create(fliers, 0x0000, 0, 0, 0xFF);
        assert_eq!(after[0], fliers[0]);
        assert_eq!(after[1], fliers[1]);
        assert_eq!(
            after[2],
            Flier {
                y: FLIER_ROWS[0],
                x_column: 0x26,
                x_velocity: 0xFD,
                status: 4,
                ..Flier::default()
            }
        );
        assert_eq!(after[3], Flier::default());
    }

    #[test]
    fn a_rightward_draw_spawns_a_rightward_helicopter() {
        // lo $01 + $43 = $44 — bit 0 clear flies right.
        let (fliers, rng) = run_create([Flier::default(); FLIER_SLOTS], 0x0001, 0, 0, 0xFF);
        assert_eq!(rng, 0x0044);
        assert_eq!(
            fliers[0],
            Flier {
                y: FLIER_ROWS[0],
                x_column: 0xFE,
                x_velocity: 3,
                status: 2,
                ..Flier::default()
            }
        );
    }

    #[test]
    fn a_leftward_draw_spawns_a_leftward_helicopter() {
        // lo $00 + $43 = $43 — bit 0 set flies left.
        let (fliers, _) = run_create([Flier::default(); FLIER_SLOTS], 0x0000, 0, 0, 0xFF);
        assert_eq!(
            fliers[0],
            Flier {
                y: FLIER_ROWS[0],
                x_column: 0x26,
                x_velocity: 0xFD,
                status: 4,
                ..Flier::default()
            }
        );
    }

    #[test]
    fn the_comm_flag_upgrades_the_spawn_to_a_bomber() {
        let (right, _) = run_create([Flier::default(); FLIER_SLOTS], 0x0001, 1, 0, 0xFF);
        assert_eq!(right[0].status, 6);
        let (left, _) = run_create([Flier::default(); FLIER_SLOTS], 0x0000, 1, 0, 0xFF);
        assert_eq!(left[0].status, 8);
    }

    #[test]
    fn the_spawn_leaves_the_old_records_stale() {
        // A free record (old_status | status == 0) can still carry stale
        // mirror bytes — the spawn never writes them.
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = Flier {
            old_y: 0x66,
            old_x_column: 0x55,
            old_x_pixel: 0x44,
            ..Flier::default()
        };
        let (after, _) = run_create(fliers, 0x0000, 0, 0, 0xFF);
        assert_eq!(after[0].old_y, 0x66);
        assert_eq!(after[0].old_x_column, 0x55);
        assert_eq!(after[0].old_x_pixel, 0x44);
        assert_eq!(after[0].status, 4);
    }

    #[test]
    fn a_matching_type_neighbour_never_blocks() {
        // The rightward draw (dir 0) meets a helicopter (type 0) on the
        // spawn row — a matching type never blocks; the spawn takes slot 1.
        let fliers = [
            live_flier(2, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (after, _) = run_create(fliers, 0x0001, 0, 0, 0xFF);
        assert_eq!(after[0], fliers[0]);
        assert_eq!(after[1].status, 2);
        assert_eq!(after[1].y, FLIER_ROWS[0]);
    }

    #[test]
    fn an_opposite_type_neighbour_moves_the_spawn_to_the_next_lane() {
        // wave 2, hi $00 → lane 0; the plane (type 1) on row 0 rejects the
        // rightward draw (dir 0) — the spawn retries lane 1 and rows[1].
        let fliers = [
            live_flier(4, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (after, _) = run_create(fliers, 0x0001, 0, 2, 0xFF);
        assert_eq!(after[1].status, 2);
        assert_eq!(after[1].y, FLIER_ROWS[1]);
    }

    #[test]
    fn a_dead_record_never_blocks_the_lane() {
        // A retired record (status 0, stale mirror) on the spawn row is
        // skipped by the lane scan; the free slot 1 still spawns.
        let fliers = [
            Flier {
                old_status: 2,
                y: FLIER_ROWS[0],
                ..Flier::default()
            },
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (after, _) = run_create(fliers, 0x0000, 0, 0, 0xFF);
        assert_eq!(after[0].old_status, 2);
        assert_eq!(after[1].status, 4);
        assert_eq!(after[1].y, FLIER_ROWS[0]);
    }

    #[test]
    fn the_same_row_band_covers_both_wrapping_boundaries() {
        // d = rows[0] − y: the same-row band is `[0, $0B)` ∪ `[$F5, $100)`.
        // With wave 1 the one retry exhausts the budget, so a blocked lane
        // gives up while a clear lane spawns on row 0.
        for (y, blocks) in [(0xFA, true), (0xF9, false), (0x10, false), (0x0F, true)] {
            let fliers = [
                live_flier(4, y),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let (after, _) = run_create(fliers, 0x0001, 0, 1, 0xFF);
            if blocks {
                assert_eq!(after[1], Flier::default(), "y={y:#04X} must block the lane");
            } else {
                assert_eq!(after[1].y, FLIER_ROWS[0], "y={y:#04X} must clear");
            }
        }
    }

    #[test]
    fn an_exhausted_retry_budget_gives_up() {
        // wave 1, hi $10 → lane 0; the plane on row 0 rejects the rightward
        // draw — the one retry moves to lane 1, the budget hits zero and
        // the gate gives up without spawning.
        let fliers = [
            live_flier(4, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (after, rng) = run_create(fliers, 0x1001, 0, 1, 0xFF);
        assert_eq!(rng, 0x1044);
        assert_eq!(after, fliers);
    }

    #[test]
    fn a_zero_wave_wraps_the_retry_budget_to_255() {
        // The machine's quirk: wave 0 loads budget $00, so the first DEC
        // wraps to $FF — the lane-0 block retries 255 times before the
        // wrapped budget hits zero and the gate gives up. (Output-identical
        // to an immediate give-up, but the loop must terminate.)
        let fliers = [
            live_flier(4, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (after, _) = run_create(fliers, 0x0001, 0, 0, 0xFF);
        assert_eq!(after, fliers);
    }

    #[test]
    fn the_next_lane_wrap_restarts_at_lane_zero() {
        // wave 2, hi $29 → lane 2; the plane on row 2 rejects the draw —
        // lane 3 wraps to 0, and the clear lane 0 spawns there.
        let fliers = [
            live_flier(4, FLIER_ROWS[2]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (after, _) = run_create(fliers, 0x2901, 0, 2, 0xFF);
        assert_eq!(after[0], fliers[0]);
        assert_eq!(after[1].status, 2);
        assert_eq!(after[1].y, FLIER_ROWS[0]);
    }

    #[test]
    fn the_lane_hash_stays_inside_the_row_table() {
        // The hash's range property: for every RNG high byte and every
        // wave counter the lane lands in `0..=wave_counter` — the row-table
        // canary can never fire on contract input.
        for wave in 0..=5u8 {
            for hi in 0..=0xFFu16 {
                let (fliers, _) = run_create(
                    [Flier::default(); FLIER_SLOTS],
                    (hi << 8) | 0x01,
                    0,
                    wave,
                    0xFF,
                );
                let lane = FLIER_ROWS
                    .iter()
                    .position(|&row| row == fliers[0].y)
                    .expect("spawn inside the row table");
                assert!(
                    (lane as u8) <= wave,
                    "lane {lane} escaped wave {wave} at hi {hi:#04X}"
                );
            }
        }
    }

    /// 【P197a】The `+$43` step is one store or two: `$61A9` always lands, `$61AE` only
    /// when the low byte's addition carried. That asymmetry is why a bus census counts
    /// this site's low store twice as often as its high one, so the log has to inherit it.
    #[test]
    fn the_create_step_logs_two_stores_only_when_the_low_byte_carries() {
        // `$D0 + $43 = $13` with the carry set: both stores land.
        let (steps, rng) = run_create_logged([Flier::default(); FLIER_SLOTS], 0x00D0);
        assert_eq!(rng, 0x0113, "the step itself is not in question here");
        assert_eq!(steps.overflow(), 0);
        let logged = steps.steps();
        assert_eq!(logged.len(), 2, "a carried step is two machine stores");
        assert_eq!(logged[0].detail, 0, "the low byte stores first");
        assert_eq!(
            logged[0].rng_after, 0x0013,
            "the low store leaves the high byte"
        );
        assert_eq!(logged[1].detail, 1);
        assert_eq!(
            logged[1].rng_after, rng,
            "the high store is the routine's last"
        );

        // `$0C + $43 = $4F` without a carry: only the low store lands.
        let (steps, rng) = run_create_logged([Flier::default(); FLIER_SLOTS], 0x070C);
        let logged = steps.steps();
        assert_eq!(
            logged.len(),
            1,
            "a step without a carry is one machine store"
        );
        assert_eq!(logged[0].detail, 0);
        assert_eq!(logged[0].rng_after, rng);
    }

    /// Runs the gate to its first exit (threshold `$00`: the draw happens, the spawn does
    /// not) and hands back the step log instead of the board.
    fn run_create_logged(fliers: [Flier; FLIER_SLOTS], rng: u16) -> (RngSteps, u16) {
        let mut fliers = fliers;
        let mut rng = rng;
        let steps = update_flier_create(&mut fliers, &mut rng, 0, 0, 0, 0, 0x00);
        assert_eq!(fliers, [Flier::default(); FLIER_SLOTS]);
        (steps, rng)
    }

    /// 【P197a】The guard runs before the draw: `$619A`'s `ORA $42D9`/`BEQ` returns
    /// without touching the word, so a gated frame logs nothing at all.
    #[test]
    fn a_gated_create_logs_nothing() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let mut rng = 0x2BADu16;
        let steps = update_flier_create(&mut fliers, &mut rng, 0, 1, 0, 0, 0xFF);
        assert_eq!(steps.steps().len(), 0, "the guard precedes the draw");
        assert_eq!(rng, 0x2BAD, "and the word with it");
    }
}

/// The four y-move tables of the saboteur walk (`$5B2E`/`$5B35`/`$5B43`/
/// `$5B3C` — note the machine lays them out in the order 0, 1, 3, 2). Each is
/// seven signed row steps, indexed by the horizontal countdown's old value
/// minus one: the first step of a column uses index 6, the last index 0.
///
/// The machine reaches the tables one byte before their nominal start
/// (`lda $5B2D,Y` for mode 0, `$5B34,Y` for mode 1, `$5B3B,Y` for mode 3,
/// `$5B42,Y` for mode 2 — `$5B2D` is `para_extra_drop`, which doubles as the
/// mode-0 table base minus one). The domain keeps the tables distinct from
/// the walk state; the fixtures pin all four tables against the boot RAM.
pub const PARA_YMOVE_0: [i8; 7] = [1, 1, 0, -1, -2, -2, -2];
pub const PARA_YMOVE_1: [i8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const PARA_YMOVE_2: [i8; 7] = [2, 2, 2, 1, 0, -1, -1];
pub const PARA_YMOVE_3: [i8; 7] = [2, 2, 1, 0, -1, -2, -2];

/// `$58F8-$5A6A`: detect a breached ground column and advance the saboteur
/// walk by one frame.
///
/// The routine is a cyclic state machine over [`SaboteurWalk`] plus the
/// ground table, and runs exactly one phase per call (the compatibility
/// backend JSRs it once per frame, first in the main-loop group — before
/// `update_paras` and the flier recount, so the detection sees the ground and
/// the para/flier counters as the previous frame left them):
///
/// 1. guard (`$58F8-$58FD`): `exploding_gun_counter != 0` returns immediately;
/// 2. detection (`$58FE-$5940`, only while `walk_in_progress == 0`): `$5B28`
///    resets to 0, then a breach is looked for in this order — column 16
///    (`$43F5`) >= 4 picks side 1, column 21 (`$43FA`) >= 4 picks side 2,
///    column 15 (`$43F4`) >= 3 picks side 1, column 22 (`$43FB`) >= 3 picks
///    side 2, the 15-byte sum of columns 22..=36 >= 4 picks side 2, the
///    15-byte sum of columns 1..=15 >= 4 picks side 1. Both sums skip their
///    boundary column (21 and 0) — the X=15..1 loops add fifteen bytes, not
///    sixteen. A detected breach writes `$5B28` **before** the busy scan;
/// 3. busy scan (`$5949-$5963`, SaboComm): any live para (`status |
///    old_status` of the eight `$436D`-stride records) or a nonzero
///    `active_bomber_count`/`helicopter_count` (OR-ed into the accumulator
///    every iteration) defers the walk with RTS — `$5B28` keeps the detected
///    side while `walk_in_progress` stays 0;
/// 4. arming (`$5965-$5971`): `walk_in_progress <- 1`, `horizontal_mvmt <- 0`,
///    `extra_drop <- 0`, then straight through into the walk phase — the
///    arming frame runs a full column cycle;
/// 5. column cycle (`$5972-$59F6`): while `extra_drop | horizontal_mvmt` is
///    nonzero the frame only steps the walker (the update step below); at
///    zero the cycle restarts — a scan walks the columns towards the gun
///    boundary (left: X=16 down, stop at the first nonzero column whose height
///    is >= the column to its right; right: X=21 up, mirror against the
///    column to the left). Stopping at the boundary column (16 / 21) explodes
///    the gun (`$42E8 <- $FF`) instead of walking; otherwise the neighbour
///    column towards the gun is raised (`INC`), the scanned column is dug
///    (`DEC`) and the walk is re-seeded: `walk_x_hi <- X`, `walk_x_lo <- 0`,
///    `horizontal_mvmt <- 7`, the y-move mode latches from the pre-dig height
///    difference against the neighbour (see [`SaboteurWalk::anim_mode`]), and
///    `walk_y <- PARA_STOP_ROW[dug ground] + 4`;
/// 6. the frame then falls through into the walk step (the machine's
///    SimpleMove falls into UpdateAnim in the same frame).
///
/// The two `draw_walking_para` JSRs (`$59F9`/`$5A67`) XOR the sprite at the
/// old and new position — rendering, outside the domain model.
///
/// # Contracts
///
/// - `ground` stays in `0..=15` (P22 discipline); a scan that finds no stop
///   column inside its span walks X past the table — the machine keeps
///   reading `$43E5+X` for X=$FF.. (left) or X=$40.. (right), which lands in
///   the threshold tables and code bytes, not in ground. 【P227b】That frame is
///   **declined, not panicked**: the routine keeps its hands off the walk (no
///   re-seed, no dig, no mode, no stop row), draws nothing, still performs the
///   one write that lands inside the table, and returns
///   [`CityEdgeEscape`] so the caller can say which way the scan left. A
///   faithful model is not on offer — the machine's next move reads bytes
///   outside every table the domain owns, and P227a's
///   `a_reseat_scan_that_leaves_the_fresh_city_digs_the_ramp_and_falls_through_the_floor`
///   measured what that read does to the program's own bytes — so the domain
///   names the divergence instead of either crashing on it or inventing it.
///   How often it happens is measured too: a 12,144-frame ride never reached
///   the edge (`the_whole_game_keeps_every_reseat_scan_inside_the_city`), and
///   `sabotage-semantic`'s `bot_ride_frame` refuses a declined frame on every
///   frame of every ride.
/// - 【P289a】The dug column's stop-row read has its own boundary, and the
///   same rule answers it: a scan that claims a column **inside** the city is
///   fine, but the dig's height must still index the 16-entry table at
///   `$4D4A`. A dug height of 16 or more reads the bytes that follow the
///   table — P230a measured `$4D5A`'s `$10/$20/$40/$80`, then the hires
///   line-address table — which is outside every table the domain owns. That
///   frame is **declined, not panicked** too: the two ground writes (the
///   neighbour raise and the dig) stay, because they land inside the board
///   and the machine makes them before the stop-row read; the walk is not
///   re-seated, nothing draws, and the frame reports a [`StopRowDebt`].
/// - `exploding_gun_counter` is written `$FF` by the explode branch and read
///   nowhere else in the domain yet (the gun-explosion subsystem that
///   consumes it is a later slice).
///
/// The return value is the 【P289a】[`ReseatReport`] of this frame's reseat
/// cycle, `None` for every frame whose scan stayed inside the city and whose
/// dug column stayed inside the stop-row table. It is the only voice that
/// divergence has, so a caller that drops it drops the report: `Game` keeps
/// the last one per frame (`Game::reseat_report`), and every ride in
/// `sabotage-semantic` asserts it stays `None`.
pub fn check_sabotage(
    side: &mut u8,
    walk: &mut SaboteurWalk,
    ground: &mut [u8; GROUND_COLUMNS],
    paras: &[Para; PARA_SLOTS],
    active_bomber_count: u8,
    helicopter_count: u8,
    exploding_gun_counter: &mut u8,
) -> Option<ReseatReport> {
    check_sabotage_inner(
        side,
        walk,
        ground,
        paras,
        active_bomber_count,
        helicopter_count,
        exploding_gun_counter,
        None,
    )
}

/// [`check_sabotage`] with the HiRES page: the same state machine, and the two
/// `draw_walking_para` passes it makes on that page.
///
/// Nothing about the walk's *state* changes — the page is a write-only
/// consequence of it. What changes is what the caller can compare against the
/// machine: with a page the walker becomes a **drawer** like the bomb, shell,
/// shrapnel, para and flier families, and the ground band stops being a page the
/// domain leaves untouched. `sabotage-semantic`'s `domain_walk_frame_tests` pins
/// the whole 8 KiB against the machine frame by frame.
#[allow(clippy::too_many_arguments)]
pub fn check_sabotage_with_screen(
    side: &mut u8,
    walk: &mut SaboteurWalk,
    ground: &mut [u8; GROUND_COLUMNS],
    paras: &[Para; PARA_SLOTS],
    active_bomber_count: u8,
    helicopter_count: u8,
    exploding_gun_counter: &mut u8,
    page: &mut Screen,
) -> Option<ReseatReport> {
    check_sabotage_inner(
        side,
        walk,
        ground,
        paras,
        active_bomber_count,
        helicopter_count,
        exploding_gun_counter,
        Some(page),
    )
}

#[allow(clippy::too_many_arguments)]
fn check_sabotage_inner(
    side: &mut u8,
    walk: &mut SaboteurWalk,
    ground: &mut [u8; GROUND_COLUMNS],
    paras: &[Para; PARA_SLOTS],
    active_bomber_count: u8,
    helicopter_count: u8,
    exploding_gun_counter: &mut u8,
    page: Option<&mut Screen>,
) -> Option<ReseatReport> {
    if *exploding_gun_counter != 0 {
        return None;
    }
    if walk.walk_in_progress == 0
        && !sabo_detect(
            side,
            walk,
            ground,
            paras,
            active_bomber_count,
            helicopter_count,
        )
    {
        return None;
    }
    // SaboAnim ($5972): mid-walk frames only step; the cycle restarts when
    // both the horizontal countdown and the extra drop reach zero.
    let mid_walk = walk.extra_drop | walk.horizontal_mvmt != 0;
    if !mid_walk {
        match sabo_cycle_reseat(*side, walk, ground, exploding_gun_counter) {
            // ExplodeGun ($5993/$5998): `RTS` straight out of the routine — the
            // frame draws **nothing**, because both JSRs sit below it.
            SaboCycle::ExplodeGun => return None,
            // 【P227b】The scan left the city. The machine draws on this frame —
            // P227a read both halves reaching the drawers with `$42E8` still
            // `0` — and the domain refuses to, because the coordinates it would
            // draw at are a column outside the board. Nothing is drawn and the
            // caller is told, which is the whole difference between a decline
            // and a silent divergence.
            SaboCycle::LeftCity(escape) => return Some(ReseatReport::CityEdge(escape)),
            // 【P289a】The scan claimed a column inside the city, but the dig
            // left a height the stop-row table cannot answer. The same rule as
            // the LeftCity decline above: nothing draws and the caller is told.
            SaboCycle::StopRowDebt(debt) => return Some(ReseatReport::StopRowDebt(debt)),
            SaboCycle::Reseat => {}
        }
    }
    // UpdateAnim ($59F9): the erase pass, at the coordinates held at this
    // moment — which on a cycle-restart frame are the ones PrepAnim/SimpleMove
    // just wrote, not the ones the frame arrived with.
    let mut page = page;
    walker_draw_pass(&mut page, walk);
    saboteur_update_anim(*side, walk);
    // CheckSabotage_DoDraw ($5A67): the draw pass at the new coordinates.
    walker_draw_pass(&mut page, walk);
    None
}

/// One `JSR $5A6B` at the walker's current coordinates: `$5B2B` is the top row,
/// `$5B29` the left page column, and `$5B2A` the animation index into
/// [`crate::screen::WALK_ART`].
///
/// `$5B2A` is a page column's **seventh** as well as the art index: the step's
/// own wrap law keeps it in `0..=6` and advances `$5B29` once per full cycle, so
/// the index cannot leave the table while the state machine is obeyed. A value
/// outside it means that law broke somewhere upstream, and the machine's answer
/// (draw the frame drawn last time, from the routine's own scratch copy at
/// `$5B58`) is not something the domain reproduces silently.
fn walker_draw_pass(page: &mut Option<&mut Screen>, walk: &SaboteurWalk) {
    let Some(screen) = page.as_deref_mut() else {
        return;
    };
    // 【P290】Contract guard — unreachable from machine-shaped states. `walk_x_lo`
    // has exactly three production writers: the re-seed (`= 0`, PrepAnim), the
    // right step (`wrapping_add(1)` whose carry re-zeros it at 7), and the left
    // step (`wrapping_sub(1)` whose borrow re-seeds it at 6); `SaboteurWalk`
    // derives `Default`, so the byte starts at 0. Every machine-shaped state
    // therefore carries 0..=6 into this pass — the seven-frame law the two
    // full-column witnesses pin — and only a hand-crafted state reaches the
    // panic below.
    let art = crate::screen::walk_art(walk.walk_x_lo).unwrap_or_else(|| {
        panic!(
            "walk animation index {:02X} left the seven-frame table",
            walk.walk_x_lo
        )
    });
    screen.walking_para_pass(walk.walk_y, walk.walk_x_hi, art);
}

/// `$58FE-$5971`: the detection + arming half. Returns true when the walk
/// armed (the caller falls through into the walk phase); false covers "no
/// breach" and "breach but the sky is busy" alike.
fn sabo_detect(
    side: &mut u8,
    walk: &mut SaboteurWalk,
    ground: &[u8; GROUND_COLUMNS],
    paras: &[Para; PARA_SLOTS],
    active_bomber_count: u8,
    helicopter_count: u8,
) -> bool {
    *side = 0;
    let detected = if ground[16] >= 4 {
        1
    } else if ground[21] >= 4 {
        2
    } else if ground[15] >= 3 {
        1
    } else if ground[22] >= 3 {
        2
    } else {
        // The right sum adds columns 22..=36 (X=15..1 against $43FA skips
        // column 21); the left sum adds columns 1..=15 (skipping column 0).
        let right_sum = (22..=36).fold(0u8, |acc, column| acc.wrapping_add(ground[column]));
        if right_sum >= 4 {
            2
        } else {
            let left_sum = (1..=15).fold(0u8, |acc, column| acc.wrapping_add(ground[column]));
            if left_sum >= 4 {
                1
            } else {
                0
            }
        }
    };
    if detected == 0 {
        return false;
    }
    *side = detected;
    // SaboComm ($5949): the para/flier OR runs inside the slot loop, but
    // every iteration ORs the same two counters, so hoisting them out keeps
    // the semantics and drops eight redundant ORs.
    let fliers_live = active_bomber_count | helicopter_count;
    for para in paras {
        if para.status | para.old_status | fliers_live != 0 {
            return false;
        }
    }
    walk.walk_in_progress = 1;
    walk.horizontal_mvmt = 0;
    walk.extra_drop = 0;
    true
}

/// `$597A-$59F6`: the cycle-start half — scan towards the gun, raise the
/// neighbour column, dig the scanned column, and re-seed the walk (including
/// `walk_y` from the dug column's stop row at SimpleMove).
///
/// Returns which of the three exits the routine took; only [`SaboCycle::Reseat`]
/// owes the caller a step and two draw passes. `ExplodeGun` sets the gun timer
/// and returns **before** either `draw_walking_para` JSR, and 【P227b】's
/// `LeftCity` declines for the same reason — the walker it would have drawn is
/// standing on a column that does not exist — and 【P289a】's `StopRowDebt`
/// declines because the stop-row read the re-seed needs answers with bytes no
/// table the domain owns answers. The caller does the step
/// (`saboteur_update_anim`) after its own erase pass, because the machine falls
/// through SimpleMove into UpdateAnim in one flow.
fn sabo_cycle_reseat(
    side: u8,
    walk: &mut SaboteurWalk,
    ground: &mut [u8; GROUND_COLUMNS],
    exploding_gun_counter: &mut u8,
) -> SaboCycle {
    let (column, diff) = match if side == 1 {
        sabo_scan_left(ground)
    } else {
        sabo_scan_right(ground)
    } {
        SaboScan::Claimed { column, diff } => (column, diff),
        SaboScan::LeftTheCity { raw_column } => {
            // Of that frame's two writes exactly one lands inside the board: the
            // raise goes to the neighbour of the stopping column, which for the
            // right half is column 39 (P227a measured `ground[39]` rise while
            // `$440D` was dug) and for the left half is `$44E5` — a byte of the
            // program itself, which no table the domain owns contains. So the
            // right half keeps its raise and the left half touches nothing.
            // What is refused is the rest: no dig, no re-seed (seeding the walk
            // to raw column 40 or `$FF` only moves the problem into
            // `walker_draw_pass`, which would index the page with it), no mode,
            // no stop row.
            if side == 2 {
                let last = GROUND_COLUMNS - 1;
                ground[last] = ground[last].wrapping_add(1);
                return SaboCycle::LeftCity(CityEdgeEscape::Right { raw_column });
            }
            return SaboCycle::LeftCity(CityEdgeEscape::Left { raw_column });
        }
    };
    let column = column as usize;
    if (side == 1 && column == 16) || (side == 2 && column == 21) {
        // ExplodeGun ($5993): the walker reached the gun boundary.
        *exploding_gun_counter = 0xff;
        return SaboCycle::ExplodeGun;
    }
    // NeedMove ($5999/$59B1): raise the neighbour column towards the gun.
    // The scan's A holds the pre-INC difference, so `diff` above already
    // reflects the pre-INC ground; the INC only changes the stored column.
    let neighbour = if side == 1 { column + 1 } else { column - 1 };
    ground[neighbour] = ground[neighbour].wrapping_add(1);
    // PrepAnim ($59B4) digs the column it stands on. Both ground writes land
    // inside the board and the machine makes them before it reads the stop
    // row, so a decline keeps them — the P227b rule: the report keeps the
    // writes it can own.
    let dug = ground[column].wrapping_sub(1);
    ground[column] = dug;
    // SimpleMove ($59EC) would hang the walker four pixels above the stop row
    // of the dug column — the machine's `LDX $4D4A,Y` with `Y = dug`. A dug
    // height of 16 or more reads the bytes that follow the table (P230a
    // measured `$4D5A`'s `$10/$20/$40/$80`, then the hires line-address
    // table), which is outside every table the domain owns. 【P289a】That
    // frame is declined, not panicked: the walk keeps the state the frame
    // found it in, and the report names the column and the height.
    if dug >= PARA_STOP_ROW.len() as u8 {
        return SaboCycle::StopRowDebt(StopRowDebt {
            column: column as u8,
            dug,
        });
    }
    // PrepAnim ($59B4): re-seed the walk. The machine's order runs the
    // re-seed before the dig; the two write disjoint state, so the order
    // between them is unobservable, and the decline above needs the dig's
    // height before it touches the walk.
    walk.walk_x_lo = 0;
    walk.horizontal_mvmt = 7;
    walk.walk_x_hi = column as u8;
    // The mode latches from the pre-dig difference. The BEQ after the DEC
    // tests the dug column becoming zero (ground was 1), **not** the
    // difference: a diff of 1 with ground > 1 becomes mode 3, but a diff of
    // 1 on a one-high column keeps mode 1 (the all-zero table).
    let mut mode = diff;
    if dug != 0 && diff == 1 {
        mode = 3;
    }
    let below_two = diff.wrapping_sub(2);
    if below_two & 0x80 == 0 {
        // (diff - 2) * 5 — the machine's ASL/ASL/ADC-self-add, mod 256.
        walk.extra_drop = below_two.wrapping_mul(5);
        mode = 2;
    }
    walk.anim_mode = mode;
    walk.walk_y = PARA_STOP_ROW[dug as usize].wrapping_add(4);
    // UpdateAnim ($59F9) falls through from SimpleMove in the same frame: the
    // caller draws, steps and draws again.
    SaboCycle::Reseat
}

/// What one reseat scan (`$5981`/`$599F`) handed back.
///
/// The two exits the machine has always had — a column it claimed, or the gun
/// boundary (which the caller reads off the column, not off this type) — plus
/// 【P227b】's third: the count ran off the end of the 40-column table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaboScan {
    /// The scan stopped on a column of the city: the column and the pre-dig
    /// height difference its `SBC` left in `A`.
    Claimed { column: u8, diff: u8 },
    /// The scan never stopped inside the city. `raw_column` is the first index
    /// **outside** the table that the count reached — `40` to the right, `$FF`
    /// to the left. It is a coordinate, not a law: the machine keeps testing
    /// bytes past that point and stops wherever the same two gates happen to
    /// pass, which for the fixture P227a measured was that very byte. The
    /// domain reads nothing outside the table, so it refuses to name a stopping
    /// column and stops counting at the edge instead.
    LeftTheCity { raw_column: u8 },
}

/// 【P227b】A frame the reseat scan refused to seat a walker on.
///
/// Reported, never carried: this is not board state, it is the routine saying
/// "my contract ran out here". `Game` keeps the last one for the frame
/// (`Game::reseat_report`, the same shape as `Game::frame_sound`) and
/// `sabotage-semantic`'s `bot_ride_frame` asserts every ride keeps seeing
/// `None`, so a decline cannot slip into a long-run diff unannounced.
///
/// The two halves do **not** close the same way, which is why the side is part
/// of the type rather than a field to ignore: the right half's second write is
/// `$440D`, a difficulty-ramp byte that the very next game reads back
/// (`$40AF`/`$40DD` load entry 0), and the left half's are `$44E4`/`$44E5`,
/// bytes of the program's own code. Neither is ground, and the domain does not
/// own either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CityEdgeEscape {
    /// `$5981-$5991` counted below column 0; `raw_column` is where it left the
    /// table (the machine's `X` wraps to `$FF`).
    Left { raw_column: u8 },
    /// `$599F-$59B1` counted past column 39; `raw_column` is `40`.
    Right { raw_column: u8 },
}

/// 【P289a】A dug column whose height ran off the 16-entry stop-row table.
///
/// The machine answers the out-of-table read with the bytes that follow
/// `$4D4A` — P230a measured `$4D5A`'s `$10/$20/$40/$80`, then the hires
/// line-address table — and reseeds the walker from them. The domain owns
/// none of those bytes, so it declines the re-seed instead of inventing one
/// (the P227b rule): the report says which column was dug and to what
/// height, and the walk keeps the state the frame found it in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StopRowDebt {
    /// The column the scan claimed and this frame dug.
    pub column: u8,
    /// The height the dig left there — the `Y` the machine's `LDX $4D4A,Y`
    /// would have used, at or past the table's 16 entries.
    pub dug: u8,
}

/// 【P289a】What the reseat cycle reports back for a frame it declines.
///
/// One frame carries at most one report: the cycle exits down exactly one
/// path per frame. `Game` keeps the last one (`Game::reseat_report`) and
/// every ride in `sabotage-semantic` asserts it stays `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReseatReport {
    /// 【P227b】The scan left the 40-column ground table.
    CityEdge(CityEdgeEscape),
    /// 【P289a】The scan claimed a column, the frame dug it, and the dug
    /// height left the stop-row table.
    StopRowDebt(StopRowDebt),
}

/// The four exits of [`sabo_cycle_reseat`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaboCycle {
    /// The walk was re-seated: the caller owes the step and both draw passes.
    Reseat,
    /// `ExplodeGun` (`$5993`): the gun timer is armed and nothing draws.
    ExplodeGun,
    /// 【P227b】The scan left the city: nothing draws, and the frame is reported.
    LeftCity(CityEdgeEscape),
    /// 【P289a】The dug height left the stop-row table: the in-table writes
    /// stand, the walk keeps the state the frame found it in, nothing draws,
    /// and the frame is reported.
    StopRowDebt(StopRowDebt),
}

/// `$5981-$5991` (left) and `$599F-$59B1` (right): scan the columns towards
/// the gun for the first column the walker may claim. Returns the stopping
/// column plus its pre-dig height difference against the neighbour column —
/// the difference the scan's SBC left in A and the walk setup consumes — or
/// [`SaboScan::LeftTheCity`] when the count leaves the table (the 【P227b】
/// design note sits in `check_sabotage`'s contracts).
///
/// Left: X counts 16 down, the column stops when nonzero and `ground[X] >=
/// ground[X+1]` (the SBC borrows only when the column is strictly lower than
/// its right neighbour). Right mirrors against the left neighbour.
///
/// The `SEC`/`SBC`/`BCC` stop law is a **height** comparison, so a borrow keeps
/// the count running: P225a read the machine doing exactly that on a city
/// `init_game` paints legitimately. Nothing here clamps or asserts it away.
fn sabo_scan_left(ground: &[u8; GROUND_COLUMNS]) -> SaboScan {
    let mut column: i32 = 17;
    loop {
        column -= 1;
        if column < 0 {
            return SaboScan::LeftTheCity {
                raw_column: column as u8,
            };
        }
        let column = column as usize;
        let height = ground[column];
        if height == 0 {
            continue;
        }
        let neighbour = ground[column + 1];
        if height < neighbour {
            continue;
        }
        return SaboScan::Claimed {
            column: column as u8,
            diff: height.wrapping_sub(neighbour),
        };
    }
}

fn sabo_scan_right(ground: &[u8; GROUND_COLUMNS]) -> SaboScan {
    let mut column: i32 = 20;
    loop {
        column += 1;
        if column >= GROUND_COLUMNS as i32 {
            return SaboScan::LeftTheCity {
                raw_column: column as u8,
            };
        }
        let column = column as usize;
        let height = ground[column];
        if height == 0 {
            continue;
        }
        let neighbour = ground[column - 1];
        if height < neighbour {
            continue;
        }
        return SaboScan::Claimed {
            column: column as u8,
            diff: height.wrapping_sub(neighbour),
        };
    }
}

/// `$59F9-$5A6A`: one walk step. Erases the sprite at the old position (the
/// first `draw_walking_para` JSR — rendering), steps, and draws again (the
/// second JSR). With `horizontal_mvmt == 0` and a nonzero `extra_drop` the
/// frame instead runs MoveDown (`$5A59-$5A66`): up to two whole rows of
/// drop, consuming one `extra_drop` per row, with no horizontal motion.
fn saboteur_update_anim(side: u8, walk: &mut SaboteurWalk) {
    let countdown = walk.horizontal_mvmt;
    if countdown == 0 {
        // MoveDown: the DEC + BEQ pair drops one row when the counter hits
        // zero after the first decrement, two rows otherwise.
        walk.walk_y = walk.walk_y.wrapping_add(1);
        walk.extra_drop = walk.extra_drop.wrapping_sub(1);
        if walk.extra_drop != 0 {
            walk.walk_y = walk.walk_y.wrapping_add(1);
            walk.extra_drop = walk.extra_drop.wrapping_sub(1);
        }
        return;
    }
    walk.horizontal_mvmt = countdown.wrapping_sub(1);
    // The y-move tables are indexed by the countdown's old value minus one
    // (Y = old countdown, tables read from base-minus-one). An out-of-range
    // countdown would index past the seven-byte tables — the machine would
    // read the neighbouring table; the domain panics instead.
    // 【P290】Contract guard — unreachable from machine-shaped states. The
    // countdown is `horizontal_mvmt`, and its production writers are exactly
    // three: 0 (the detector arm), 7 (the re-seed), and the decrement one line
    // above. The `countdown == 0` arm returns before this point, so the index
    // is only ever built from countdowns 1..=7 — 0..=6, inside all four tables.
    // The bounds-checked index below therefore refuses only a hand-crafted
    // countdown, never a state a machine-shaped frame can arrive in.
    let index = (countdown - 1) as usize;
    let delta = match walk.anim_mode {
        0 => PARA_YMOVE_0[index],
        1 => PARA_YMOVE_1[index],
        3 => PARA_YMOVE_3[index],
        _ => PARA_YMOVE_2[index],
    };
    walk.walk_y = walk.walk_y.wrapping_add(delta as u8);
    if side == 1 {
        walk.walk_x_lo = walk.walk_x_lo.wrapping_add(1);
        if walk.walk_x_lo == 7 {
            walk.walk_x_hi = walk.walk_x_hi.wrapping_add(1);
            walk.walk_x_lo = 0;
        }
    } else {
        // BPL tests the DEC result's sign bit: the borrow path fires for any
        // result >= $80 (in the walk's lifecycle, x_lo was 0).
        walk.walk_x_lo = walk.walk_x_lo.wrapping_sub(1);
        if walk.walk_x_lo & 0x80 != 0 {
            walk.walk_x_hi = walk.walk_x_hi.wrapping_sub(1);
            walk.walk_x_lo = 6;
        }
    }
}

/// `$52EE-$5401`: the per-slot RNG increment of the shrapnel update —
/// `lo += $CB + C`, then `hi += $39 + carry`. The update loop steps this
/// once per fragment every frame, independent of status; slot 0 of the frame
/// enters with C=1 (see [`update_shrapnel`]), the other thirteen with C=0.
pub const SHRAPNEL_RNG_STEP: u16 = 0x39CB;

/// `$61A3`: the addend `UpdateFlierCreate` adds to the RNG before its spawn draw
/// (`ADC #$43` on the low byte, so the carry rides into the high byte). The shrapnel
/// pool's own step is [`SHRAPNEL_RNG_STEP`]; this is the flier-create one, a different
/// number doing the same job in a different routine — which is the whole reason both
/// carry names instead of appearing where they are used.
pub const FLIER_CREATE_RNG_STEP: u16 = 0x0043;

/// `$539F`/`$53AB`: the x-pixel wrap threshold — `x_pixel_x8` counts seven
/// sub-columns of eight pixels, so a sum at or past `$38` wraps into the next
/// column.
const SHRAPNEL_X_WRAP: u8 = 0x38;
/// `$53BA`: columns at or past `$26` are off the right edge.
const SHRAPNEL_MAX_COLUMN: u8 = 0x26;
/// `$53C1`: the random-fizzle mask — a fragment dies when the updated RNG
/// low byte has all five low bits clear.
const SHRAPNEL_FIZZLE_MASK: u8 = 0x1F;
/// `$53C6`/`$53C9`: the two increments of the per-frame gravity.
const SHRAPNEL_GRAVITY: u8 = 2;
/// `$53E0`: the bottom edge — rows at or past `$BE` are off the screen.
const SHRAPNEL_BOTTOM_ROW: u8 = 0xBE;
/// `$53F0`: the ground line — heavy fragments (`status >= 3`) die here while
/// the gun is intact.
const SHRAPNEL_GROUND_ROW: u8 = 0x96;

/// `$53CF-$53D8`: `value >> 3` with the sign bit replicated — the machine's
/// ROR×3 chain with the PHP/PLP carry restore, seeded by the SEC/BMI/CLC pair
/// before it. Floor division by eight, not the truncating Rust shift: `$FE`
/// shifts to `$FF` (-1), not 31.
fn sign_fill_shift3(value: u8) -> u8 {
    let shifted = value >> 3;
    if value & 0x80 != 0 {
        0xE0 | shifted
    } else {
        shifted
    }
}

/// `$52EE-$5401`: advance the fourteen shrapnel fragments by one frame
/// (motion slice).
///
/// The routine runs two passes: pass 1 XOR-erases the old frame from the
/// `old_*` mirrors (rendering, outside the domain model); pass 2 steps the
/// RNG once per slot, probes collisions, redraws, syncs the mirrors, then
/// integrates the motion and retires fragments that left the playfield. This
/// slice models pass 2's state transitions:
///
/// 1. **RNG step** (`$531F-$532C`): `lo += $CB + C`, then `hi += $39 +
///    carry`, on the 6502's live carry flag. The carry chain is adjudicated:
///    pass 1's exit `CPX #$0E` (X=14) leaves C=1, so slot 0 steps by
///    [`SHRAPNEL_RNG_STEP`] plus one; every loop-back runs `CPX #$0E` with
///    X<14, leaving C=0, so slots 1..13 step by the bare constant. The step
///    runs for all fourteen slots regardless of status — the fizzle test
///    below consumes the updated low byte.
/// 2. **Mirror sync** (`$5373-$5390`): `old_* <- current` for every slot,
///    inactive ones included, before the motion — the mirrors describe the
///    position this frame's draw painted (pass 1 erases them next frame). The
///    screen probe and the para/flier hit tests (`$5460`/`$5491`/`$5552`) run
///    between the RNG step and the sync, but they read the sprite buffer,
///    HIRES and sprite masks (rendering-domain artifacts) and never write the
///    fragment record, so the motion result is independent of them and they
///    stay out of the domain model (the collision rules land in `rules.rs`,
///    the way the shell parity tests did; `$5491` is
///    [`shrapnel_hits_para`], and `$5552`
///    is [`shrapnel_hits_flier`]).
/// 3. **Inactive skip** (`$5393`): `status == 0` skips the motion; the mirrors
///    stay synced.
/// 4. **x integration** (`$5395-$53B0`): `sum = x_pixel_x8 + x_velocity`; a
///    sum with bit 7 set wraps by adding [`SHRAPNEL_X_WRAP`] and decrementing
///    `x_column`, a sum at or past the wrap threshold wraps by subtracting it
///    and incrementing `x_column`, otherwise the sum is stored as-is. A
///    healthy fragment keeps `x_pixel_x8` in `0..=0x37`.
/// 5. **Column retirement** (`$53B3-$53BC`): the fragment dies when
///    `x_column` is 0 or at or past [`SHRAPNEL_MAX_COLUMN`] (the machine's
///    BMI/BEQ/CMP triple — the BMI case is subsumed by the unsigned compare).
///    The check runs before the y motion: a retired fragment gets no gravity
///    that frame.
/// 6. **Random fizzle** (`$53BE-$53C3`): the updated RNG low byte ANDed with
///    [`SHRAPNEL_FIZZLE_MASK`] being zero kills the fragment — a one-in-32
///    per-frame random lifetime, also before the y motion.
/// 7. **Gravity + y integration** (`$53C5-$53DD`): `y_velocity += 2`, then
///    `y += y_velocity >> 3` through [`sign_fill_shift3`] (floor, not
///    truncate).
/// 8. **Retirement** (`$53E0-$53F2`): `y >= $BE` kills unconditionally;
///    otherwise the ground-line check applies only while
///    `exploding_gun_counter == 0`: a fragment with `status >= 3` at
///    `y >= $96` dies. The gun timer (`$42E8`) is written by the saboteur's
///    ExplodeGun (`$5993`) and, in a later slice, the bomb tail.
///
/// A retired fragment (`Disable`, `$53F4`) only clears `status` — position,
/// `$52F2-$5319`: the whole-field erase pass — every frame starts by taking
/// all fourteen slots off the page through their `old_*` mirrors, before any
/// motion, collision or draw. The pass is deliberately unconditional ("We do
/// this even when the fragment is blank, to maintain constant frame rate"):
/// slot 0's image is blank, so its leg merges ten zero bytes and touches
/// nothing, but a DEAD record whose `old_status` still holds a bitmap is
/// erased here — that mirror is the only place a retired fragment's last
/// pixels can come from.
///
/// Each leg's mask uses the **mirror's** parity and color (`old_x_column & 1`,
/// `old_color`), not the live record's: `$5304`/`$5307`/`$530c` read only the
/// `$58B2/$58C0/$58CE/$58DC/$58EA` block.
///
/// Returns the per-slot [`crate::screen::Screen::shrapnel_pass`] attribution.
pub fn shrapnel_erase_pass(
    page: &mut Screen,
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
) -> [bool; SHRAPNEL_SLOTS] {
    std::array::from_fn(|index| {
        let slot = &slots[index];
        let bits = shrapnel_bitmap(slot.old_status, slot.old_x_pixel_x8 >> 3);
        page.shrapnel_pass(slot.old_y, slot.old_x_column, &bits, slot.old_color)
    })
}

/// `$5362-$5370`: one slot's draw leg, at the **live** record's pre-motion
/// position.
///
/// Position is the frame-start `y`/`x_column` — `$5364`/`$536c` read them
/// before the `$5395` physics — and every path through the collision leg
/// arrives here (`$5360 bcc`, `$534d bcs` and the para/flier tails all land on
/// `$5362`), so a fragment that hit a para this frame is still drawn. This is
/// the leg P77e's mid-frame probe found stacking under the gun's own redraw.
/// 【P79a 勘正】本段原写"P77g 之后域只暴露这条腿与机器对拍，中间什么都没有"——
/// 那在 P77g 之前是对的，此后一直是错的：带页面的帧走
/// [`update_shrapnel_with_page_and_tails`]，而 `clock::update_game_with_screen`
/// 每帧就是调它（`clock.rs` 的 `$52EE` 段），次序＝`$52F2` 擦遍 → 逐槽
/// `$5402` 重载 → `$5460` 门（读的就是前面各槽已经画上去的那一页）→ para/flier
/// 命中腿与它们的尾（burst、带 `$5C12` 数字遍的加分）→ 本画腿 → 物理。
/// 也就是说这条腿**已经在领域帧循环里**，并且参与整帧差分；不在帧循环里的只是
/// 无页面的 `update_shrapnel` 运动切片（那是登记过的分歧，不是缺陷）。
///
/// [`crate::screen::Screen::shrapnel_pass`]: the touched attribution.
pub fn shrapnel_draw_leg(page: &mut Screen, slot: &Shrapnel) -> bool {
    let bits = shrapnel_bitmap(slot.status, slot.x_pixel_x8 >> 3);
    page.shrapnel_pass(slot.y, slot.x_column, &bits, slot.color)
}

/// velocities, color and mirrors keep their values.
pub fn update_shrapnel(
    slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: &mut u16,
    exploding_gun_counter: u8,
) {
    for (index, slot) in slots.iter_mut().enumerate() {
        // Slot 0 enters the carry chain with C=1 (pass 1's exit compare);
        // every other slot with C=0.
        let step = if index == 0 {
            SHRAPNEL_RNG_STEP.wrapping_add(1)
        } else {
            SHRAPNEL_RNG_STEP
        };
        *rng = rng.wrapping_add(step);
        shrapnel_motion_slot(slot, rng, exploding_gun_counter);
    }
}

/// The mirror sync + motion half of one `$52EE` slot — everything after
/// the collision leg. Shared by [`update_shrapnel`] and
/// [`update_shrapnel_with_collisions`].
fn shrapnel_motion_slot(slot: &mut Shrapnel, rng: &mut u16, exploding_gun_counter: u8) {
    // Mirror sync — unconditional, before the motion.
    slot.old_x_pixel_x8 = slot.x_pixel_x8;
    slot.old_x_column = slot.x_column;
    slot.old_y = slot.y;
    slot.old_status = slot.status;
    slot.old_color = slot.color;

    if slot.status == 0 {
        return;
    }

    // x integration with the $38 wrap and the column carry/borrow.
    let sum = slot.x_pixel_x8.wrapping_add(slot.x_velocity);
    if sum & 0x80 != 0 {
        slot.x_pixel_x8 = sum.wrapping_add(SHRAPNEL_X_WRAP);
        slot.x_column = slot.x_column.wrapping_sub(1);
    } else if sum >= SHRAPNEL_X_WRAP {
        slot.x_pixel_x8 = sum.wrapping_sub(SHRAPNEL_X_WRAP);
        slot.x_column = slot.x_column.wrapping_add(1);
    } else {
        slot.x_pixel_x8 = sum;
    }

    // Column retirement — before the y motion, no gravity for the dead.
    if slot.x_column == 0 || slot.x_column >= SHRAPNEL_MAX_COLUMN {
        slot.status = 0;
        return;
    }
    // Random fizzle — also before the y motion.
    if (*rng as u8) & SHRAPNEL_FIZZLE_MASK == 0 {
        slot.status = 0;
        return;
    }

    // Gravity, then the sign-preserving row step.
    slot.y_velocity = slot.y_velocity.wrapping_add(SHRAPNEL_GRAVITY);
    slot.y = slot.y.wrapping_add(sign_fill_shift3(slot.y_velocity));

    // Bottom edge, then the ground line (gated on the gun timer).
    if slot.y >= SHRAPNEL_BOTTOM_ROW
        || (exploding_gun_counter == 0 && slot.status >= 3 && slot.y >= SHRAPNEL_GROUND_ROW)
    {
        slot.status = 0;
    }
}

/// Shared state the `$52EE` collision leg consumes: the two target
/// families, the caller-resolved fragment bitmaps and the caller-resolved
/// flier sprite windows.
///
/// A hit writes the target record exactly as the test routine does:
///
/// - para (`$5504-$5527`): the clashing `para_img` row decides — a chute
///   row (`< 4`) strips the chute (`status <- $FF`, the para survives as
///   free fall), a body row kills the record (`status <- 0`). The `old_*`
///   mirrors and the position stay;
/// - flier (`$560B-$560F`): `status <- 0` — `old_status` stays (the
///   `$5562` gate reads `old_status`, so the slot stays testable until the
///   next frame's motion re-latches the mirror).
///
/// The fragment record itself is never written by the leg — a hit does not
/// retire the shrapnel (`$5491`/`$5552` only read it), so the motion slice
/// runs on unchanged.
pub struct ShrapnelCollisionWorld<'a> {
    /// The `$436D` records (stride `$05`, eight slots).
    pub paras: &'a mut [Para; PARA_SLOTS],
    /// The `$4345` records (stride `$0A`, four slots).
    pub fliers: &'a mut [Flier; FLIER_SLOTS],
    /// The `$76` fragment windows, one per shrapnel slot — resolved by the
    /// caller through `shrapnel_addrs` (`$5658`, indexed by the fragment
    /// status) × `shrapnel_offsets` (`$5651`, indexed by `x_pixel_x8 >> 3`)
    /// exactly as `GetShrapnelBitmap` (`$5402`) does, before the run.
    pub frag_bitmaps: &'a [[u8; 10]; SHRAPNEL_SLOTS],
    /// The resolved `$5552` sprite windows, one per flier slot — resolved
    /// through `flier_addrs` (`$641F`) × `flier_bmp_off` (`$6418`) exactly
    /// as `$55B2-$55CF` does, before the run.
    pub flier_bitmaps: &'a [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
}

/// `$52EE-$5401`: advance the fourteen shrapnel records by one frame
/// including the screen-gate collision leg — the full-frame composition of
/// the motion slice and the two shrapnel-side parity rules.
///
/// The motion is identical to [`update_shrapnel`] (the per-slot RNG step
/// with the slot-0 carry, the unconditional mirror sync, the `$38` x wrap
/// with the column carry/borrow, the column retirement, the random fizzle,
/// the `+2` gravity with the sign-preserving `>> 3` row step, and the
/// retirement boundaries). What the zero-screen motion fixture cannot
/// reach is added here: per slot, at the *pre-motion* position, the
/// routine tests the fragment against the screen and the two target
/// families — the `$5460` gate (the fragment bitmap AND `$7F` against the
/// HIRES bytes of the 2×5 block at (`y`, `x_column`)), then the `$5354`
/// compare skips the parity rules for small fragments (`status < 3`), then
/// the ordered tests [`shrapnel_hits_para`] over the eight slots and
/// [`shrapnel_hits_flier`] over the four — the first hit stops the leg
/// (`$535B`/`$5360` bcc), and the fragment itself is never retired by a
/// hit.
///
/// # Contracts
///
/// `rng` and `exploding_gun_counter` carry the same contract as
/// [`update_shrapnel`]. `probe` is the routine's only screen dependency,
/// resolved by the caller: it reports whether the `$5460` gate opens for
/// the fragment bitmap at the slot's pre-motion screen position — the OR
/// over the ten block bytes of `bitmap[k] & $7F` AND the HIRES byte at
/// (`y + k / 2`, `x_column + k % 2`), nonzero. The caller resolves it from
/// the live screen exactly as the routine does; the tick has no screen
/// model and stays on the motion-only [`update_shrapnel`], so the
/// gate-hit leg remains a registered frame-level divergence — the same
/// posture as [`update_shells_with_collisions`]'s probe.
///
/// Out of the domain, as in [`update_shells_with_collisions`]: the pass-1
/// XOR erase (`$52F2`), the `$5370` XOR draw, and the hit tails' burst /
/// score / RNG writes (`AddShrapnel`, `IncreaseScore`) — the routine-level
/// parity tests pin those as machine witnesses, and
/// [`update_shrapnel_with_tails`] is the variant that models the latter two. The shrapnel family plays
/// **no sound event** on a hit (unlike the shell family's `$6CD5`/`$6CD6`
/// writes) — the sound pair stays untouched.
pub fn update_shrapnel_with_collisions(
    slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: &mut u16,
    exploding_gun_counter: u8,
    world: &mut ShrapnelCollisionWorld<'_>,
    mut probe: impl FnMut(&[u8; 10], u8, u8) -> bool,
) {
    let ShrapnelCollisionWorld {
        paras,
        fliers,
        frag_bitmaps,
        flier_bitmaps,
    } = world;
    shrapnel_frame(
        slots,
        rng,
        exploding_gun_counter,
        paras,
        fliers,
        None,
        ShrapnelFrameFeed::Resolver {
            board: frag_bitmaps,
            flier_windows: flier_bitmaps,
            probe: &mut probe,
        },
    );
}

/// Out-of-target state the two `$52EE` hit tails write, threaded through one
/// frame: the packed-BCD score pair `$42EB/$42EC` and the AddShrapnel
/// slot-scan cursor `$52E5`.
///
/// Pass one to [`update_shrapnel_with_tails`], which runs the same frame as
/// [`update_shrapnel_with_collisions`] *plus* the tails' own writes and
/// counts what they did into [`ShrapnelTails::report`].
pub struct ShrapnelTails<'a> {
    /// `$42EB/$42EC`: the score pair `IncreaseScore` (`$5BB8`) adds to.
    pub score: &'a mut Bcd16,
    /// `$52E5`: the AddShrapnel scan cursor — the previous call's last probed
    /// slot, which the tails carry into the next burst (and which
    /// out-of-`$52EE` spawn callers also move, so it arrives from the caller).
    pub shrapnel_cursor: &'a mut u8,
    /// What the tails did. The frame accumulates into it and never clears it.
    pub report: ShrapnelTailReport,
}

/// What the hit tails of one `$52EE` frame wrote, counted as they ran.
///
/// The three position classes are relative to the **hitting slot**: `$52EE`
/// walks its slots ascending, so a fragment placed in a higher slot is
/// erased, drawn, mirrored and moved by that slot's own pass *in this same
/// frame*, one placed in the hitting slot itself lands between that slot's
/// `$5460` gate and its `$5373` mirror, and one placed in a lower slot waits
/// for the next frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShrapnelTailReport {
    /// Hit tails that ran — one `AddShrapnel` call each.
    pub hit_tails: u16,
    /// RNG advances AddShrapnel burned — one `$5164` step per *scheduled*
    /// fragment, and the schedule `(rng_lo & $03) + COUNT_TAB[kind] +
    /// (rng_hi & $01)` is fixed by the call's entry RNG: the fragment loop
    /// always runs it to zero, so an iteration whose 15-probe scan gives up
    /// still burns its step. P65b measured the sweep total (**129**)
    /// backwards from the frame's RNG excess; the tail model predicts it
    /// forward, and the excess alone could not see how many of those scans
    /// placed nothing — the report says (129 scheduled, 117 placed).
    pub frag_attempts: u16,
    /// Slots AddShrapnel claimed across all of those calls.
    pub frags: u16,
    /// ... of which landed in a slot the frame loop had not reached yet.
    pub frags_ahead: u16,
    /// ... of which landed in the hitting slot itself.
    pub frags_self: u16,
    /// ... of which landed in a slot the loop had already passed.
    pub frags_behind: u16,
    /// ... of which landed on a record that was still live (`status != 0`).
    pub frags_overwritten: u16,
}

/// The seven per-slot fields `AddShrapnel` (`$510E`) is the only writer of —
/// the `old_*` mirrors stay out, so a re-allocated slot is detectable from
/// these alone.
fn shrapnel_spawn_fields_match(a: &Shrapnel, b: &Shrapnel) -> bool {
    a.x_pixel_x8 == b.x_pixel_x8
        && a.x_column == b.x_column
        && a.x_velocity == b.x_velocity
        && a.y == b.y
        && a.y_velocity == b.y_velocity
        && a.status == b.status
        && a.color == b.color
}

impl<'a> ShrapnelTails<'a> {
    /// `$5527`-`$553B` / `$5612`-`$5628`: one hit tail's burst, run at the
    /// machine's moment — after the target write, between the hitting slot's
    /// collision leg and its `$5373` mirror.
    fn burst(
        &mut self,
        slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
        rng: &mut u16,
        hitting: usize,
        spawn: &ShrapnelSpawn,
    ) -> RngSteps {
        let before = *slots;
        // The schedule is read from the entry RNG, before the call burns it.
        let rng_entry = *rng;
        self.report.frag_attempts +=
            (rng_entry & 3) + u16::from(COUNT_TAB[spawn.kind as usize]) + ((rng_entry >> 8) & 1);
        let result = add_shrapnel(slots, *rng, *self.shrapnel_cursor, spawn);
        *rng = result.rng;
        *self.shrapnel_cursor = result.last_slot;
        // 【P199c】Like [`ShellTails::burst`], the chain leaves with the return value
        // and the caller dates it through the feed it already holds.
        self.report.hit_tails += 1;
        for (slot, (was, now)) in before.iter().zip(slots.iter()).enumerate() {
            if shrapnel_spawn_fields_match(was, now) {
                continue;
            }
            self.report.frags += 1;
            if was.status != 0 {
                self.report.frags_overwritten += 1;
            }
            match slot.cmp(&hitting) {
                std::cmp::Ordering::Less => self.report.frags_behind += 1,
                std::cmp::Ordering::Equal => self.report.frags_self += 1,
                std::cmp::Ordering::Greater => self.report.frags_ahead += 1,
            }
        }
        result.steps
    }
}

/// Where one `$52EE` frame gets its `$5460` gate answers — and whether it paints.
///
/// The shrapnel twin of [`FrameFeed`], with the same two postures and the same
/// reason for splitting them:
///
/// - [`ShrapnelFrameFeed::Resolver`] states the gate answer **and** the `$76`
///   fragment windows from outside. That is the posture of the routine-level
///   differential harness, which captures what the machine's own `$5402` loaded
///   and what its own `$5460` read; with no page in the frame the two
///   [`crate::screen::Screen::shrapnel_pass`] legs do not run.
/// - [`ShrapnelFrameFeed::Page`] puts the page in the routine. The gate reads it
///   through [`crate::screen::Screen::shrapnel_gate`], the draw leg merges into
///   it, and the frame-start erase pass has already run (see
///   [`update_shrapnel_with_page_and_tails`], the only caller that gets that
///   order right). Nothing is captured, so nothing can go stale: slot *i*'s gate
///   sees slot *i-1*'s draw.
enum ShrapnelFrameFeed<'a> {
    /// Caller-resolved `$5460` answers, `$76` windows and flier sprite windows;
    /// no page, so no legs.
    Resolver {
        /// The per-slot `$76` windows **at each slot's own gate**.
        board: &'a [[u8; 10]; SHRAPNEL_SLOTS],
        /// The `$5552` windows **as the board loaded them**, per flier slot: the
        /// harness captures what the machine's own `$55B4`/`$55C2` pointer
        /// walked, because asking it a *captured* question is the point.
        flier_windows: &'a [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
        probe: &'a mut dyn FnMut(&[u8; 10], u8, u8) -> bool,
    },
    /// The live page: the gate reads it, both legs write it.
    Page(&'a mut Screen),
}

impl ShrapnelFrameFeed<'_> {
    /// `$5460`, on whatever this feed answers from.
    fn gate(&mut self, bits: &[u8; 10], row: u8, col: u8) -> bool {
        match self {
            Self::Resolver { probe, .. } => probe(bits, row, col),
            Self::Page(page) => page.shrapnel_gate(row, col, bits),
        }
    }

    /// 【P195a】Place this slot's RNG step on the frame's write axis; a no-op while
    /// the page is outside, which is the honest answer rather than a position of
    /// zero - the same rule [`crate::clock`]'s `note_sound_burst` states for a burst
    /// in a frame with no page.
    fn note_rng_step(&mut self, slot: usize, rng_after: u16) {
        if let Self::Page(page) = self {
            page.note_rng_draw(RngWriter::ShrapnelSlot, slot as u8, rng_after);
        }
    }

    /// 【P199c】Place a hit tail's whole burst chain, in the order `$510E` made its
    /// stores, on the frame's write axis - the chain form of [`Self::note_rng_step`],
    /// with the same no-page rule.
    fn note_rng_steps(&mut self, steps: RngSteps) {
        if let Self::Page(page) = self {
            page.note_rng_steps(steps);
        }
    }

    /// `$5362-$5370`: the live record's draw leg; a no-op while the page is
    /// outside. Runs on **every** path through the collision leg, which is why
    /// the caller hands over the slot rather than a "did it hit" flag.
    fn draw(&mut self, slot: &Shrapnel) {
        if let Self::Page(page) = self {
            shrapnel_draw_leg(page, slot);
        }
    }

    /// `$55B2-$55CB`: the sprite windows the `$5552` flier test reads.
    ///
    /// The two postures resolve the pointer differently **on purpose**, and the
    /// difference is the machine's own.
    ///
    /// - `Resolver`: the caller hands over the windows it captured from the
    ///   board's own pointer traffic at the slot's own test. That is the
    ///   routine-level harness, which must be able to ask the sweep a question
    ///   the board itself answered.
    /// - `Page`: resolve from the **live** records, here, now. `$55B4` indexes
    ///   `flier_addrs` with `$4345` and `$55C2` indexes `flier_bmp_off` with
    ///   `$4348` — the `old_*` mirror — and `$52EE` runs **after** `$628A`
    ///   re-mirrored it this frame ([`update_fliers`] copies `status`/`x_pixel`
    ///   into the mirrors before moving them). A supply resolved at the frame
    ///   entry therefore names **last frame's** sub-image, and `old_x_pixel`
    ///   steps almost every frame, so the test would read the art of the wrong
    ///   pose. The frame-entry supply stays correct for the shell's `$68C2`
    ///   test only because `$5ECA` runs before `$628A`.
    fn flier_windows(
        &self,
        fliers: &[Flier; FLIER_SLOTS],
    ) -> [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS] {
        match self {
            Self::Resolver { flier_windows, .. } => **flier_windows,
            Self::Page(_) => crate::flier_art::flier_bitmaps(fliers),
        }
    }

    /// `$5BB8`: the tail's score, redrawing the scoreboard digits when the page
    /// is in the frame (the same `IncreaseScore` fact [`tail_score`] records for
    /// the shell family — `$5BC4` draws the old value, `$5BDC` the new one).
    fn score(&mut self, rng: &mut u16, score: &mut Bcd16, delta: u8) {
        match self {
            Self::Page(page) => increase_score_with_screen(page, rng, score, delta),
            Self::Resolver { .. } => increase_score(rng, score, delta),
        }
    }
}

/// `$52EE`-`$5401`: the fourteen-slot frame — per-slot RNG step, collision
/// leg, draw leg and motion — shared by [`update_shrapnel_with_collisions`],
/// [`update_shrapnel_with_tails`] and [`update_shrapnel_with_page_and_tails`].
///
/// The collision leg reads the **live** record: a burst that landed in a slot
/// the loop has not reached yet is gated, tested, drawn, mirrored and moved by
/// that slot's own pass, exactly as the machine does, because the frame walks
/// `slots` in place.
#[allow(clippy::too_many_arguments)]
fn shrapnel_frame(
    slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: &mut u16,
    exploding_gun_counter: u8,
    paras: &mut [Para; PARA_SLOTS],
    fliers: &mut [Flier; FLIER_SLOTS],
    mut tails: Option<&mut ShrapnelTails<'_>>,
    mut feed: ShrapnelFrameFeed<'_>,
) {
    for index in 0..SHRAPNEL_SLOTS {
        // Slot 0 enters the carry chain with C=1 (pass 1's exit compare);
        // every other slot with C=0.
        let step = if index == 0 {
            SHRAPNEL_RNG_STEP.wrapping_add(1)
        } else {
            SHRAPNEL_RNG_STEP
        };
        *rng = rng.wrapping_add(step);
        // 【P195a】Place this slot's step on the frame's write axis before anything
        // else in the slot runs: the machine's two `sta`s sit right here, ahead of
        // the `$5402` window reload, the `$5460` gate and both sprite legs.
        feed.note_rng_step(index, *rng);

        // `$5402 GetShrapnelBitmap`: the window this slot's gate and draw use.
        // With the page in the frame the domain reloads it from the **live**
        // record — which is what makes a burst the tails dropped in this slot
        // earlier in the frame visible to this slot's own pass. The resolver
        // feed carries the caller's bytes for exactly that slot.
        let bits = match &feed {
            ShrapnelFrameFeed::Resolver { board, .. } => board[index],
            ShrapnelFrameFeed::Page(_) => {
                shrapnel_bitmap(slots[index].status, slots[index].x_pixel_x8 >> 3)
            }
        };

        // `$534A`-`$5360`: the collision leg runs at the pre-motion
        // position, before the `$5373` old_* mirror. The `$5354` compare
        // skips the parity rules for small fragments.
        if slots[index].status >= 3 && feed.gate(&bits, slots[index].y, slots[index].x_column) {
            if let Some(hit) = shrapnel_hits_para(&slots[index], paras, &bits) {
                match hit {
                    // `$5504-$5511`: a chute-row hit strips the chute —
                    // status $FF, the para survives as free fall. The write
                    // is unconditional, so a para already in free fall is
                    // written with the byte it already holds.
                    ShrapnelParaHit::ChutePop { slot } => {
                        paras[slot as usize].status = 0xff;
                        if let Some(tails) = tails.as_mut() {
                            // `$5527-$553B`: burst type 1 at the para's drawn
                            // position (old_y / x), col_lo 0, x bias 0,
                            // y bias 1 — and no score.
                            let para = paras[slot as usize];
                            let steps = tails.burst(
                                slots,
                                rng,
                                index,
                                &ShrapnelSpawn {
                                    kind: 1,
                                    row: para.old_y,
                                    col_hi: para.x,
                                    y_velocity_bias_raw: 1,
                                    ..ShrapnelSpawn::default()
                                },
                            );
                            // 【P199c】`$5527-$553B`: the burst is the chute-pop's
                            // only RNG spend, and it precedes the next slot's legs.
                            // 【P200a】dated this placement on the board: the strip
                            // frame's whole store stream, burst block sharing the
                            // hitting slot's step position - store-removal and a
                            // after-the-draw-leg deferral each redden that witness.
                            // Still no RIDDEN witness: no fragment pops a chute on
                            // the firing ride, so unlike its body-shot and flier
                            // siblings below, this line's date comes from a routine,
                            // not from a ridden frame.
                            feed.note_rng_steps(steps);
                        }
                    }
                    // `$5514-$5527`: a body-row hit kills the record — and
                    // scores whether or not the byte was still there to
                    // clear (`$5517 beq` skips only the write).
                    ShrapnelParaHit::BodyShot { slot } => {
                        if paras[slot as usize].status != 0 {
                            paras[slot as usize].status = 0;
                        }
                        if let Some(tails) = tails.as_mut() {
                            feed.score(rng, tails.score, 2);
                            let para = paras[slot as usize];
                            let steps = tails.burst(
                                slots,
                                rng,
                                index,
                                &ShrapnelSpawn {
                                    kind: 0,
                                    row: para.old_y,
                                    col_hi: para.x,
                                    y_velocity_bias_raw: 1,
                                    ..ShrapnelSpawn::default()
                                },
                            );
                            // 【P199c】The body-shot's burst follows the `feed.score`
                            // above it, which is the machine's order at
                            // `$551F`/`$5527` - so the chain is dated after that XOR.
                            feed.note_rng_steps(steps);
                        }
                    }
                }
            } else if let Some(flier_slot) =
                shrapnel_hits_flier(&slots[index], fliers, &bits, &feed.flier_windows(fliers))
            {
                // `$560B-$560F`: the flier retires; old_status stays.
                let flier = fliers[flier_slot as usize];
                fliers[flier_slot as usize].status = 0;
                if let Some(tails) = tails.as_mut() {
                    // `$5612-$5628`: burst type 2 at the flier's drawn
                    // position, carrying the flier's own x_velocity as the
                    // x bias and 0 as the y bias; `$562B-$562F` then scores 5
                    // — the opposite order to the para leg, and observable
                    // through the RNG.
                    let steps = tails.burst(
                        slots,
                        rng,
                        index,
                        &ShrapnelSpawn {
                            kind: 2,
                            row: flier.old_y,
                            col_hi: flier.old_x_column,
                            col_lo: flier.old_x_pixel,
                            x_velocity_bias_raw: flier.x_velocity,
                            ..ShrapnelSpawn::default()
                        },
                    );
                    // 【P199c】`$5612-$5628` before `$562B`'s five points: the
                    // opposite order to the para leg, and now visible as such.
                    feed.note_rng_steps(steps);
                    feed.score(rng, tails.score, 5);
                }
            }
        }

        // `$5362-$5370`: the draw leg, after the tails and before the mirror
        // sync, on every path — including the one where a tail just rewrote
        // this very slot.
        feed.draw(&slots[index]);

        shrapnel_motion_slot(&mut slots[index], rng, exploding_gun_counter);
    }
}

/// `$52EE`-`$5401`: the full frame, **including** the two hit tails' own state
/// writes — the burst `AddShrapnel` (`$510E`) allocates and the score
/// `IncreaseScore` (`$5BB8`) adds.
///
/// This is [`update_shrapnel_with_collisions`] with the out-of-target
/// writers brought back in, which is what makes a burst frame predictable
/// instead of tolerable:
///
/// - **The burst burns RNG before it picks a slot.** `$5164`/`$5167`/`$516F`
///   advance `$42E4:$42E5` by `$CF7B` once per fragment with the live carry,
///   ahead of the `$5186` scan, so even a fragment whose scan gives up moves
///   the RNG. Everything downstream in the same frame — above all the
///   `$53BE` one-in-32 self-check — then reads the advanced state, which is
///   why the motion slice cannot run on the frame's own 14 steps alone;
/// - **The burst lands in slots the frame has not visited yet.** The scan
///   starts at `$52E5 + 1`, not at the hitting slot, so fragments usually
///   spread into higher slots, and those slots' passes erase, draw, mirror,
///   gate, test and move the new body in this same frame (or leave it for the
///   next one when the scan wrapped past the loop head);
/// - **`IncreaseScore` is a second RNG writer**, and the para leg runs it
///   before its burst while the flier leg runs it after (see
///   `$5BB8`), so the order is part of the contract;
/// - **A hit tail fires on a target that is already marked.** The chute leg
///   writes `$FF` unconditionally, so hitting a para that is already in free
///   fall rewrites the byte it replaced — a hit that leaves no trace on the
///   para board while still bursting; the body leg skips its write on `$00`
///   and still scores.
///
/// # Contracts
///
/// Same as [`update_shrapnel_with_collisions`], with two additions. Because a
/// burst can rewrite a slot *before* that slot's own pass, the machine's
/// `$5402` reload of the `$76` fragment window happens on the new body, so
/// `world.frag_bitmaps` must be resolved per slot **at that slot's gate**, not
/// from the entry board; a caller that can observe the routine (the
/// screen-fed differential harness) supplies what `GetShrapnelBitmap` really
/// loaded. `tails.shrapnel_cursor` must carry the `$52E5` value the routine
/// found on entry, which out-of-`$52EE` spawn callers may have moved since the
/// previous frame.
///
/// Still out of the domain: the pass-1 XOR erase, the `$5362` draws and the
/// hit tails' `$5C12` score-digit redraws — all rendering, and all reasons the
/// probe stays a caller-resolved closure. The tick keeps
/// [`update_shrapnel`]'s motion-only slice (P46 contract).
pub fn update_shrapnel_with_tails(
    slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: &mut u16,
    exploding_gun_counter: u8,
    world: &mut ShrapnelCollisionWorld<'_>,
    tails: &mut ShrapnelTails<'_>,
    mut probe: impl FnMut(&[u8; 10], u8, u8) -> bool,
) {
    let ShrapnelCollisionWorld {
        paras,
        fliers,
        frag_bitmaps,
        flier_bitmaps,
    } = world;
    shrapnel_frame(
        slots,
        rng,
        exploding_gun_counter,
        paras,
        fliers,
        Some(tails),
        ShrapnelFrameFeed::Resolver {
            board: frag_bitmaps,
            flier_windows: flier_bitmaps,
            probe: &mut probe,
        },
    );
}

/// The page-carrying `$52EE` frame's world view: the two target families.
///
/// Deliberately **narrower** than [`ShrapnelCollisionWorld`], twice over, and
/// both times for the same reason — a page-carrying frame already asks these
/// questions itself, so a board passed in from outside would be a second,
/// staler answer (P71's `stale_gate_flipped` in window form):
///
/// - no `frag_bitmaps`: `$5402` reloads every slot's `$76` window from the
///   **live** record, which is what lets a burst ahead of the loop be drawn
///   this frame;
/// - no `flier_bitmaps`: `$55B4`/`$55C2` build the `$5552` sprite pointer from
///   `$4345`/`$4348`, the `old_*` mirror, and `$52EE` runs **after** `$628A`
///   re-mirrored it this frame — so the windows the flier test reads must be
///   resolved from the live records at the test's own moment
///   ([`ShrapnelFrameFeed::flier_windows`], which uses
///   [`crate::flier_art::flier_bitmaps`]). Resolving them at the frame entry
///   hands the test **last frame's** sub-image: `update_fliers` copies
///   `status`/`x_pixel` into the mirrors before moving them, and `old_x_pixel`
///   steps nearly every frame, so the art read belongs to a pose the flier no
///   longer holds. The frame-entry supply in [`crate::clock::PageFrame`] stays
///   correct for the shell's `$68C2` test only because `$5ECA` runs before
///   `$628A`.
pub struct ShrapnelPageWorld<'a> {
    /// The `$436D` records (stride `$05`, eight slots).
    pub paras: &'a mut [Para; PARA_SLOTS],
    /// The `$4345` records (stride `$0A`, four slots).
    pub fliers: &'a mut [Flier; FLIER_SLOTS],
}

/// `$52EE`-`$5401` **with the page in the frame**: P77f's two proven legs hung
/// in the machine's order, so a shrapnel frame now *paints* instead of only
/// moving records.
///
/// The order is the machine's, and each edge of it is load-bearing:
///
/// 1. **`$52F2-$5351` first, all fourteen slots, before anything else.**
///    [`shrapnel_erase_pass`] takes every record off the page through its
///    `old_*` mirror; the pass is unconditional, and a retired record's mirror
///    is the only place its last pixels can come from.
/// 2. **Then per slot, ascending:** the RNG step → `$5402` reload from the
///    *live* record → the [`crate::screen::Screen::shrapnel_gate`] test →
///    the para/flier parity legs and their tails (burst, score — which now
///    redraws its own digits, `ShrapnelFrameFeed::score`) →
///    `$5362` draw of the live record → the `$5373` mirror → the physics.
///    Slot *i*'s gate therefore reads a page that already carries slot
///    *i−1*'s draw: there is no captured snapshot to go stale, which is the
///    whole difference from [`update_shrapnel_with_tails`]'s fed probe.
/// 3. **A burst that lands in a slot the loop has not reached is drawn this
///    frame**, by that slot's own pass, because step 2 re-derives the window and
///    the position from the record the tail just wrote.
///
/// # Contracts
///
/// Same record/RNG/cursor contracts as [`update_shrapnel_with_tails`], plus the
/// [`ShrapnelPageWorld`] window contract.
///
/// The return value is [`shrapnel_erase_pass`]'s per-slot attribution, kept for
/// page-drift attribution (P77e's band accounting); the draws themselves are
/// attributable from the page diff.
pub fn update_shrapnel_with_page_and_tails(
    slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
    rng: &mut u16,
    exploding_gun_counter: u8,
    world: &mut ShrapnelPageWorld<'_>,
    tails: &mut ShrapnelTails<'_>,
    page: &mut Screen,
) -> [bool; SHRAPNEL_SLOTS] {
    let erased = shrapnel_erase_pass(page, slots);
    let ShrapnelPageWorld { paras, fliers } = world;
    shrapnel_frame(
        slots,
        rng,
        exploding_gun_counter,
        paras,
        fliers,
        Some(tails),
        ShrapnelFrameFeed::Page(page),
    );
    erased
}

/// `$6277`: the flier row table indexed by the wave counter — every entry
/// sits on the 14-pixel row grid (`$04 + 14 × n`). Only indices `0..=5` are
/// reachable: the main loop wraps the wave counter at `$06`.
pub const FLIER_ROWS: [u8; 8] = [0x04, 0x12, 0x20, 0x2E, 0x3C, 0x4A, 0x58, 0x66];
/// `$4614`: left edge of the per-row drop window.
pub const LANE_WINDOW_LO: [u8; 8] = [0x05, 0x05, 0x07, 0x09, 0x0B, 0x0D, 0x0F, 0x11];
/// `$461C`: right edge of the per-row drop window.
pub const LANE_WINDOW_HI: [u8; 8] = [0x22, 0x22, 0x20, 0x1E, 0x1C, 0x1A, 0x18, 0x16];
/// `$460C`: the parachute fall distance — the status byte a newly dropped
/// para starts with.
pub const PARA_FALL_DIST: [u8; 8] = [0x85, 0x89, 0x8E, 0x93, 0x97, 0x9C, 0xA1, 0xA5];

/// Shared state the paratrooper drop gate (`$441C` + `$454D`) consumes.
pub struct ParaDropWorld<'a> {
    pub paras: &'a mut [Para; PARA_SLOTS],
    pub rng: &'a mut u16,
    pub ground: &'a [u8; GROUND_COLUMNS],
    pub wave_counter: u8,
    pub para_drop_threshold: u8,
}

/// One flier's projected drop plan (`$45C9` dir / `$45CD` left / `$45D1`
/// right / `$45D5` row / `$45D9` col). Dead flier slots keep the `$FF` row
/// sentinel the routine pre-fills, so the selection scan skips them.
#[derive(Clone, Copy)]
struct FlierDropRecord {
    dir: u8,
    left: u8,
    right: u8,
    row: u8,
    col: u8,
}

/// `$52EE`-frame sibling `$441C`: decide whether to drop a paratrooper this
/// frame, and if so where — the drop-event half of the `$42D6` gate.
///
/// The routine runs in four phases:
///
/// 1. **Guard** (`$441C`): an active sabotage side, a non-zero delay counter
///    or bomber mode stops the gate.
/// 2. **Lane census** (`$4428`): every live para (`status | old_status`)
///    marks its ground column (`$45A1`); the census feeds the ground-cap
///    check in the allocation tail.
/// 3. **Flier scan** (`$4455`): each live flier (old_status ≠ 0) projects a
///    drop plan — the direction bit (old_status bit 1), the span `[left,
///    right]` around its column (rightward fliers shift two lanes left, the
///    span clamps at zero, the right edge caps at `$27`), the row index
///    (subtract `$0E` from `flier_rows[wave] − old_y` until the accumulator
///    wraps to zero — the 14-pixel grid keeps the difference even), and the
///    drop column (old x column + 1 rightward, + 2 leftward).
/// 4. **Selection** (`$44C2`): the RNG low byte modulo 4 picks the starting
///    slot; the loop visits all four slots in order, rotating the RNG high
///    byte twice per slot (the first rotate pair enters with C=1 — the
///    mod-4 loop's final `ADC #$04` always carries; later pairs inherit
///    `C = (previous slot == 3)` from the `CPX #$04`). A slot passes when
///    its row is under 8, its column sits inside the row's window
///    (`$4614`/`$461C`), and no other flier's shifted span covers it — the
///    rightward span shifts right by twice the row gap, the leftward span
///    left. A passing slot runs [`drop_para`], and the loop continues, so
///    one gate frame can drop several paras.
///
/// The machine's carry flag rides the whole selection: whatever the last
/// candidate check leaves in it is what `drop_para` adds into the RNG low
/// byte (`ADC #$57`). The scan below mirrors that carry explicitly.
///
/// 【P197a】Returns the RNG stores this routine made inside itself (`$44D8` per
/// selection round, `$4552` per gate it reached) so the caller that holds the page
/// can date them; the routine draws no page and must not be handed one.
/// The caller passes them to [`crate::screen::Screen::note_rng_steps`].
pub fn update_para_drop(
    fliers: &[Flier; FLIER_SLOTS],
    sabotage_side: u8,
    delay_counter: u8,
    bomber_mode: u8,
    world: &mut ParaDropWorld,
) -> RngSteps {
    if sabotage_side | delay_counter | bomber_mode != 0 {
        return RngSteps::EMPTY;
    }

    let mut lane_counts = [0u8; GROUND_COLUMNS];
    for para in world.paras.iter() {
        if para.status | para.old_status != 0 {
            let column = para.x as usize;
            // 【P289c】Contract guard — unreachable from machine-shaped states.
            // `para.x` has a single writer, `drop_para` (`para.x = col;`), and the
            // selection window caps that column at `LANE_WINDOW_HI`'s largest entry
            // (`$22` = 34, under 40); the fall never rewrites `x`. So every live
            // para's column is already inside the ground table — by induction from
            // the window cap, the census cannot read past the 40 columns.
            assert!(
                column < GROUND_COLUMNS,
                "para x outside the 40-column contract"
            );
            lane_counts[column] = lane_counts[column].wrapping_add(1);
        }
    }

    // 【P289c】Contract guard — unreachable from machine-shaped states. The wave
    // counter's lifecycle (the `$40FF` group) increments once per third frame and
    // flips 6 to 1 at `$4111`/`$4113`; its only other stores are the init/bomber
    // reset (to 0) and the flip target (to 1). The frame head therefore always
    // leaves it in `0..=5` and never observes 6 — `FLIER_ROWS`'s live window is
    // exactly those six entries.
    assert!(
        world.wave_counter <= 5,
        "wave counter outside the 0..=5 contract"
    );
    let row_base = FLIER_ROWS[world.wave_counter as usize];
    let mut records = [FlierDropRecord {
        dir: 0,
        left: 0,
        right: 0,
        row: 0xFF,
        col: 0,
    }; FLIER_SLOTS];
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 {
            continue;
        }
        let direction = (flier.old_status >> 1) & 1;
        let mut span_left = flier.old_x_column;
        if direction != 0 {
            span_left = span_left.wrapping_sub(2);
        }
        // CPY #$00 / BPL: the span's signed byte clamps at zero.
        if span_left & 0x80 != 0 {
            span_left = 0;
        }
        let span_right = span_left.wrapping_add(5).min(0x27);

        let difference = row_base.wrapping_sub(flier.old_y);
        // 【P289c】Contract guard — unreachable from machine-shaped states. A
        // flier's `y` is seeded from `FLIER_ROWS[lane]` (`$6223`, every entry
        // even) and its `y_velocity` is zeroed at the same spawn (the only
        // write), so the per-frame `y += y_velocity` keeps `y` on the even grid
        // and the `old_y` mirror copies that even `y`. `row_base` is
        // `FLIER_ROWS[wave]`, also even, so this difference is even and the
        // `$4491` loop — which subtracts `0x0E` (even) per round — terminates.
        // An odd difference would spin the machine's loop forever; the domain
        // refuses to imitate that.
        assert!(
            difference % 2 == 0,
            "flier y off the 14-pixel row grid — the `$4491` loop would spin"
        );
        let mut row = 0u8;
        let mut accumulator = difference;
        while accumulator != 0 {
            row = row.wrapping_add(1);
            accumulator = accumulator.wrapping_sub(0x0E);
        }

        records[slot] = FlierDropRecord {
            dir: direction,
            left: span_left,
            right: span_right,
            row,
            col: flier
                .old_x_column
                .wrapping_add(if direction != 0 { direction } else { 2 }),
        };
    }

    // 【P197a】The selection's own RNG stores, in machine order, for the frame
    // model to date: this routine draws no page, so the page it would have drawn
    // is not what places them - the caller holding the page is.
    let mut steps = RngSteps::EMPTY;

    // `$44C2`: the RNG low byte modulo 4 picks the starting slot.
    let low_byte = *world.rng as u8;
    let mut slot = (low_byte & 0x1F) % 4;
    let mut carry = false;
    for pass in 0..4u8 {
        // `$44D1`: LDA/PHA/ROL/PLA/ROL — the PLA restores the original high
        // byte, so the first rotate's result is discarded and the pair
        // degenerates to a single rotate whose carry-in is the high byte's
        // own bit 7. The selection carry never enters here; it only rides
        // into `drop_para`'s `ADC #$57`.
        let high = (*world.rng >> 8) & 0xFF;
        let rotated = ((high << 1) | (high >> 7)) & 0xFF;
        // The mask above is what makes this narrowing lossless: `rotated` is a byte.
        let rotated = rotated as u8;
        *world.rng = store_high_byte(*world.rng, rotated);
        // 【P197a】`$44D8 STA $42E5` - the round's store, dated by the caller.
        steps.push(RngStep {
            writer: RngWriter::FlierDropRotate,
            detail: pass,
            rng_after: *world.rng,
        });

        let record = records[slot as usize];
        let row = record.row;
        let col = record.col;
        if row < 8 && col >= LANE_WINDOW_LO[row as usize] && col <= LANE_WINDOW_HI[row as usize] {
            let mut blocked = false;
            for candidate in (0..FLIER_SLOTS).rev() {
                let other = records[candidate];
                // SEC; SBC — the gap, and the borrow when it underflows.
                let diff = row.wrapping_sub(other.row);
                carry = row >= other.row;
                if diff == 0 || !carry {
                    continue;
                }
                // `$4501`: ASL — the doubled gap. The carry it leaves is
                // discarded by the CLC/SEC that follows, so it never reaches
                // drop_para.
                let double = diff.wrapping_mul(2);
                if other.dir != 0 {
                    // `$4509`: CLC; ADC right — the rightward span shifts
                    // right by the doubled gap; the CMP that follows is what
                    // leaves the carry.
                    let edge = double.wrapping_add(other.right);
                    carry = edge >= col; // CMP $7B
                    if edge < col {
                        continue; // BCC $4539
                    }
                    // `$4511`: CLC; ADC left — the span's inner edge.
                    let inner = double.wrapping_add(other.left);
                    carry = inner >= col; // CMP $7B
                    if inner <= col {
                        blocked = true; // BEQ / BCC $453F
                        break;
                    }
                } else {
                    // Leftward: the span shifts left by the doubled gap.
                    let edge = other.right.wrapping_sub(double);
                    carry = other.right >= double; // SEC; SBC
                    if edge & 0x80 != 0 {
                        continue; // BMI
                    }
                    carry = edge >= col; // CMP
                    if edge < col {
                        continue; // BCC
                    }
                    let inner = other.left.wrapping_sub(double);
                    carry = other.left >= double; // SEC; SBC
                    if inner & 0x80 != 0 {
                        continue; // BMI
                    }
                    carry = inner >= col; // CMP
                    if inner <= col {
                        blocked = true; // BEQ / BCC
                        break;
                    }
                }
            }
            if !blocked {
                // `$453C`: the allocation tail runs, then the selection loop
                // continues with the next slot.
                drop_para(
                    record.col,
                    record.row,
                    carry,
                    fliers[slot as usize].old_y,
                    &mut lane_counts,
                    slot,
                    &mut steps,
                    world,
                );
            }
        }

        // `$453F`: advance the slot (the CPX #$04 carry is discarded by the
        // next rotate's PLA, so it never feeds anything).
        slot = if slot == 3 { 0 } else { slot + 1 };
    }
    steps
}

/// `$454D`: the drop allocation — step the RNG low byte with the live scan
/// carry, gate on the XOR threshold, then place a para under its flier if a
/// free slot and ground remain.
#[allow(clippy::too_many_arguments)]
fn drop_para(
    col: u8,
    row: u8,
    carry: bool,
    flier_old_y: u8,
    lane_counts: &mut [u8; GROUND_COLUMNS],
    // 【P197a】Which flier slot's plan this is (the selection loop's `slot`), as
    // [`RngArrival::detail`] for [`RngWriter::ParaDropGate`].
    slot: u8,
    // 【P197a】This gate's own RNG store lands here, for the caller to date.
    steps: &mut RngSteps,
    world: &mut ParaDropWorld,
) {
    let low = (*world.rng as u8)
        .wrapping_add(0x57)
        .wrapping_add(carry as u8);
    *world.rng = store_low_byte(*world.rng, low);
    // 【P197a】`$4552 STA $42E4`: the gate's own store, taken before the threshold
    // compare - the machine spends the draw whether or not the drop lands.
    steps.push(RngStep {
        writer: RngWriter::ParaDropGate,
        detail: slot,
        rng_after: *world.rng,
    });
    let high = ((*world.rng >> 8) & 0xFF) as u8;
    if low ^ high >= world.para_drop_threshold {
        return;
    }
    let Some(index) = world
        .paras
        .iter()
        .position(|para| para.status | para.old_status == 0)
    else {
        return;
    };
    let column = col as usize;
    // 【P289c】Contract guard — unreachable from machine-shaped states. The only
    // caller is the selection loop's `$453C` tail, reached solely after the
    // window test `col >= LANE_WINDOW_LO[row] and col <= LANE_WINDOW_HI[row]`
    // (`$4614`/`$461C`); `LANE_WINDOW_HI`'s largest entry is `$22` = 34, so the
    // column is already inside the 40-column ground by the time the allocation
    // tail runs. (This cap is also what makes the lane census's guard
    // unreachable.)
    assert!(
        column < GROUND_COLUMNS,
        "drop column outside the 40-column contract"
    );
    if world.ground[column].wrapping_add(lane_counts[column]) >= 4 {
        return;
    }
    let para = &mut world.paras[index];
    para.x = col;
    lane_counts[column] = lane_counts[column].wrapping_add(1);
    para.status = PARA_FALL_DIST[row as usize];
    // `$4597`: the new para hangs ten pixels under its flier.
    para.y = flier_old_y.wrapping_add(0x0A);
}

/// `$6928`: the bomb half of the `$42D6` drop-event gate — seed one bomb
/// record from a flier that crosses its drop lane, if a free record exists.
///
/// The routine runs in four phases:
///
/// 1. **Guard** (`$6928`): bomber mode (`$42DA`) must be live, the start
///    delay (`$42D9`) must be cleared and the main loop's bomb-drop counter
///    (`$42DB`, reloaded with `(difficulty + 1) * 4`) must be nonzero. The
///    gate only consumes the counter; the reload belongs to the main loop.
/// 2. **Slot scan** (`$6938`): the two bomb records are probed slot 1 first
///    (`status | old_status`), then slot 0; a full table ends the gate.
/// 3. **Flier scan** (`$6949`): each live flier (old_status ≠ 0) projects a
///    drop point — a leftward flier (x_velocity bit 7) must sit in columns
///    `$1C..=$1F` and drops at column - 1, a rightward flier must sit in
///    columns `4..=7` and drops at column + 3 (the `ADC #$03` enters with
///    the `CMP #$08` carry, which is clear for every column in range). Any
///    other column rejects the flier and the scan moves on.
/// 4. **Drop window** (`$696F`): the point is written into the bomb's `x_hi`
///    *before* the lane check runs, so a rejected candidate leaves the
///    stale byte behind. The check itself only fires for a flier on the top
///    row (`old_y = flier_rows[0]`): other fliers on that same row are
///    skipped (`BEQ`), and any remaining flier whose old column falls in
///    `[point - 5, point + 8)` blocks the lane — its own `old_status` is
///    never consulted, so a retired flier's stale mirror still blocks. A
///    blocked (or rejected) candidate advances to the next flier; the first
///    flier that passes commits the bomb — status ← x_velocity, x_lo ←
///    old_x_pixel, y ← old_y + `$0B`, velocity_index ← 0 — decrements
///    `$42DB` and returns, so one gate frame drops at most one bomb.
pub fn update_bomb_drop(
    fliers: &[Flier; FLIER_SLOTS],
    bomber_mode: u8,
    delay_counter: u8,
    bombs: &mut [Bomb; BOMB_SLOTS],
    bomb_drop_counter: &mut u8,
) {
    if bomber_mode == 0 || delay_counter != 0 || *bomb_drop_counter == 0 {
        return;
    }

    // `$6938`: probe slot 1 first, then slot 0; a full table ends the gate.
    let Some((slot, _)) = bombs
        .iter()
        .enumerate()
        .rev()
        .find(|(_, bomb)| bomb.status | bomb.old_status == 0)
    else {
        return;
    };

    for (index, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 {
            continue;
        }
        // `$694E`: the drop point — west of a leftward flier, east of a
        // rightward one; any other column rejects the flier.
        let point = if flier.x_velocity & 0x80 != 0 {
            if !(0x1C..0x20).contains(&flier.old_x_column) {
                continue;
            }
            flier.old_x_column.wrapping_sub(1)
        } else {
            if !(4..8).contains(&flier.old_x_column) {
                continue;
            }
            flier.old_x_column.wrapping_add(3)
        };

        // `$696F`: the point lands in the bomb's `x_hi` before the lane
        // check — a rejected candidate leaves the stale byte behind — and
        // the window spans `[point - 5, point + 8)`.
        bombs[slot].x_hi = point;
        let window_lo = point.wrapping_add(8).wrapping_sub(0x0D);
        let window_hi = point.wrapping_add(8);

        // `$6986`: the lane check only runs for a top-row flier; other
        // fliers on that row are skipped, and their `old_status` is never
        // consulted — a retired flier's stale mirror still blocks.
        if flier.old_y == FLIER_ROWS[0] {
            let blocked = fliers.iter().enumerate().any(|(other_index, other)| {
                other_index != index
                    && other.old_y != FLIER_ROWS[0]
                    && (window_lo..window_hi).contains(&other.old_x_column)
            });
            if blocked {
                continue;
            }
        }

        // `$69B6`: commit the record and leave — at most one bomb per gate.
        let bomb = &mut bombs[slot];
        bomb.status = flier.x_velocity;
        bomb.x_lo = flier.old_x_pixel;
        bomb.y = flier.old_y.wrapping_add(0x0B);
        bomb.velocity_index = 0;
        *bomb_drop_counter = bomb_drop_counter.wrapping_sub(1);
        return;
    }
}

/// `$6281`: the flier type table indexed by the status byte — the lane
/// scan's same-row check compares it against the new flier's direction
/// bit. The machine reads `$6281 + status`, so the nine entries start at
/// `$6281` itself: the helicopters (statuses 2/6) map to 0 and the planes
/// (statuses 4/8) to 1.
pub const FLIER_TYPE_TABLE: [u8; 9] = [0x01, 0x01, 0x00, 0x01, 0x01, 0x01, 0x00, 0x01, 0x01];

/// `$619A`: the flier-create gate — seed one flier record from the RNG draw
/// when the `$42D7` frame counter hits zero.
///
/// The routine runs in six phases:
///
/// 1. **Guard** (`$619A`): an active sabotage side or a pending mode
///    transition (`$5B28 | $42D9`) stops the gate before the RNG steps.
/// 2. **RNG** (`$61A3`): the low byte steps by `$43` — this gate's own LCG
///    constant — and the carry increments the high byte. The new low byte
///    is the spawn draw: at or above `flier_create_threshold` (`$42EE`)
///    the gate backs off, but the RNG step already happened.
/// 3. **Slot scan** (`$61B6`): the first free flier record wins, scanned
///    in slot order (unlike the bomb gate, which probes slot 1 first);
///    a full table ends the gate.
/// 4. **Lane hash** (`$61CC`): eight rounds of rotate-and-greedily-subtract
///    map the (possibly incremented) RNG high byte onto a lane index in
///    `0..=wave_counter` — the wave counter seeds the rotator, and each
///    round subtracts the rotated bits only while the accumulator stays
///    non-negative (the greedy `BCS`/`TYA` pair). The chain enters with
///    carry clear — the `CMP $42EE` fall-through — and every round's
///    no-borrow carry feeds the next rotate.
/// 5. **Direction** (`$61EB`): the new RNG low byte's bit 0 — clear flies
///    right (status base 2), set flies left (status base 4). The wave
///    counter also loads the retry budget once.
/// 6. **Lane scan** (`$61F7`): each live record (status ≠ 0) on the same
///    row — the u8 row difference lands in `[0, $0B)` or `[$F5, $100)` —
///    compares its type-table byte against the direction: a matching type
///    never blocks, an opposite type moves the spawn to the next lane
///    (`lane + 1`, wrapping to zero above the wave counter) and spends one
///    retry; an exhausted budget gives up. A zero wave counter wraps the
///    budget to 255 retries. When the scan clears, the record spawns:
///    y ← `flier_rows[lane]`, the direction's x column/velocity, the
///    status plus four in bomber mode, and zeroed velocities/pixel — the
///    old_* mirror keeps its stale bytes (the machine never writes them).
pub fn update_flier_create(
    fliers: &mut [Flier; FLIER_SLOTS],
    rng: &mut u16,
    sabotage_side: u8,
    delay_counter: u8,
    bomber_mode: u8,
    wave_counter: u8,
    flier_create_threshold: u8,
) -> RngSteps {
    if sabotage_side | delay_counter != 0 {
        return RngSteps::EMPTY;
    }

    // 【P197a】The two stores of this one step (the low byte always, the high byte
    // only on a carry), for the frame model to date.
    let mut steps = RngSteps::EMPTY;

    // `$61A3`: the `$43` step — the carry rides into the high byte.
    let before = *rng;
    let (low_byte, carried) = (before as u8).overflowing_add(FLIER_CREATE_RNG_STEP as u8);
    *rng = rng.wrapping_add(FLIER_CREATE_RNG_STEP);
    // 【P197a】`$61A9 STA $42E4` lands whatever the carry does next.
    steps.push(RngStep {
        writer: RngWriter::FlierCreateStep,
        detail: 0,
        rng_after: store_low_byte(before, low_byte),
    });
    if carried {
        // 【P197a】`$61AE INC $42E5`: the machine's second store, and the reason a
        // census counts this site half as often as the low one.
        steps.push(RngStep {
            writer: RngWriter::FlierCreateStep,
            detail: 1,
            rng_after: *rng,
        });
    }
    let rng_lo = (*rng & 0xFF) as u8;
    // `$61B1`: the spawn draw — at or above the threshold the gate backs
    // off, but the RNG step already happened.
    if rng_lo >= flier_create_threshold {
        return steps;
    }

    // `$61B6`: the first free record wins, in slot order.
    let Some((slot, _)) = fliers
        .iter()
        .enumerate()
        .find(|(_, flier)| flier.old_status | flier.status == 0)
    else {
        return steps;
    };

    // `$61CC`: the lane hash — eight rounds of rotating the wave counter
    // and greedily subtracting its bits from the RNG high byte. The chain
    // enters with carry clear (the `CMP $42EE` fall-through) and each
    // round's no-borrow carry feeds the next rotate.
    // 【P289c】Contract guard — unreachable from machine-shaped states. Same wave
    // lifecycle as the drop gate's census: the frame head increments once per
    // third frame and flips 6 to 1 (`$4111`/`$4113`), with only the init/bomber
    // reset (to 0) and the flip target (to 1) as other stores, so the counter is
    // always in `0..=5` here. Both the rotator and the retry budget read it.
    assert!(wave_counter <= 5, "wave counter outside the 0..=5 contract");
    let mut rotated_wave = wave_counter.wrapping_add(1);
    let mut rotated_zero = 0u8;
    let mut accumulator = (*rng >> 8) as u8;
    let mut carry = false;
    for _ in 0..8 {
        let shifted_in = rotated_wave & 1;
        rotated_wave = (u8::from(carry) << 7) | (rotated_wave >> 1);
        rotated_zero = (shifted_in << 7) | (rotated_zero >> 1);
        // SEC/SBC: subtract only while the accumulator stays non-negative
        // (the greedy `BCS`/`TYA` pair); the no-borrow carry rotates next.
        if accumulator >= rotated_zero {
            accumulator = accumulator.wrapping_sub(rotated_zero);
            carry = true;
        } else {
            carry = false;
        }
    }
    assert!(
        (accumulator as usize) < FLIER_ROWS.len(),
        "lane hash escaped the row table"
    );
    let mut lane = accumulator;

    // `$61EB`: the direction bit — clear flies right, set flies left.
    let direction = rng_lo & 1;
    // `$61F2`: the retry budget — the wave counter, loaded once. A zero
    // wave wraps the `DEC` to 255 retries (the machine's quirk).
    let mut budget = wave_counter;

    // `$61F7`: the lane scan — live records on the spawn row compare their
    // type against the direction; an opposite type moves the lane and
    // spends one retry, a dead record or a different row never blocks.
    loop {
        let mut next_lane = false;
        for flier in fliers.iter() {
            if flier.status == 0 {
                continue;
            }
            // `$6200`: the u8 row difference against the lane's row — the
            // wrap puts "same row" at `[0, $0B)` and `[$F5, $100)`.
            let difference = FLIER_ROWS[lane as usize].wrapping_sub(flier.y);
            if (0x0B..0xF5).contains(&difference) {
                continue;
            }
            // `$620F`: a same-row neighbour of the opposite type moves the
            // spawn to the next lane; a matching type never blocks.
            assert!(
                (flier.status as usize) < FLIER_TYPE_TABLE.len(),
                "flier status outside the type-table window"
            );
            if FLIER_TYPE_TABLE[flier.status as usize] != direction {
                next_lane = true;
                break;
            }
        }
        if !next_lane {
            // `$6223`: the record spawns — the old_* mirror keeps its
            // stale bytes; the machine never writes them here.
            let flier = &mut fliers[slot];
            flier.y = FLIER_ROWS[lane as usize];
            let mut status: u8 = if direction == 0 {
                flier.x_column = 0xFE;
                flier.x_velocity = 0x03;
                2
            } else {
                flier.x_column = 0x26;
                flier.x_velocity = 0xFD;
                4
            };
            // `$624C`: the comm flag upgrades the helicopter to a bomber.
            if bomber_mode != 0 {
                status = status.wrapping_add(4);
            }
            flier.status = status;
            flier.y_velocity = 0;
            flier.x_pixel = 0;
            return steps;
        }
        // `$6260`: wrap the lane above the wave counter, spend one retry
        // and rescan; an exhausted budget gives up.
        lane = lane.wrapping_add(1);
        if lane > wave_counter {
            lane = 0;
        }
        budget = budget.wrapping_sub(1);
        if budget == 0 {
            return steps;
        }
    }
}

/// The scalar state the frame head (`$40B4`–`$4127`) owns.
///
/// Every field is a machine byte the head reads or writes; the entity
/// records stay outside this step. `heli_mode_counter` packs the machine's
/// two mode counters the way the snapshot export reads them — the low byte
/// is `$42E2` (incremented every frame) and the high byte is `$42E3` (the
/// every-third-frame sub-counter) — and the step wraps each byte at eight
/// bits, exactly like the machine's `INC`.
pub struct FrameHeadWorld<'a> {
    pub delay_counter: &'a mut u8,
    pub bomber_mode: &'a mut u8,
    pub bomb_drop_counter: &'a mut u8,
    pub difficulty: &'a mut u8,
    pub heli_mode_counter: &'a mut u16,
    pub para_drop_threshold: &'a mut u8,
    pub flier_create_threshold: &'a mut u8,
    pub wave_counter: &'a mut u8,
}

/// `$40B4`–`$4127`: the frame-head state machine the machine runs before
/// the `$412F` group of every frame.
///
/// The frame opens at `$40B4` (`MAIN`, the differential harness's frame
/// boundary) and runs six stages before the update group:
///
/// 1. **Delay gate** (`$40B4`): a nonzero `$42D9` decrements and the frame
///    jumps straight to the update group — nothing else in the head runs.
/// 2. **Bomber gate** (`$40BF`): `$42DA` == 0 falls through to the mode
///    counters; otherwise a nonzero `$42DB` (the bomber wave's drop
///    budget) also skips ahead, and only an empty budget reaches the
///    reset.
/// 3. **Bomber reset** (`$40C9`): delay ← `$64`, wave ← 0, bomber ← 0 —
///    all from the same `A = $00` the late entry stores into `$42DB`. A
///    difficulty of 5 skips the increment (and with it the mode counters).
/// 4. **Late entry** (`$40DD`): difficulty ← difficulty + 1,
///    bomb_drop_counter ← `$00` (the main-loop path's `A` is the reset's
///    `LDA #$00` — the warm-init entry into `$40DD` is the one path that
///    carries a paddle reading instead), the two drop thresholds ← their
///    tables at the *new* difficulty, then fall-through into the mode
///    counters.
/// 5. **Mode counters** (`$40F0`): `$42E2` increments every frame; its
///    `$FF` wrap increments `$42E3`, and every third sub-count resets it,
///    loads delay ← 6 and advances the wave counter.
/// 6. **Wave flip** (`$4113`): a wave counter reaching 6 wraps to 1,
///    reloads delay ← `$64`, re-arms bomber ← `$64` and the bomber wave's
///    drop budget ← (difficulty + 1) * 4 — difficulty is read, never
///    written here (only the reset path at `$40DD` increments it).
///
/// The gun-timer tail (`$41E8`) stays outside this step: the domain tick
/// ends at the turret rotation, and the explode/warm-init tail lands as
/// its own slice.
pub fn frame_head_step(world: &mut FrameHeadWorld) {
    // `$40B4`: the delay gate — DEC `$42D9`, then straight to `$412A`.
    if *world.delay_counter != 0 {
        *world.delay_counter = world.delay_counter.wrapping_sub(1);
        return;
    }

    // `$40BF`: the bomber gate.
    if *world.bomber_mode != 0 {
        if *world.bomb_drop_counter != 0 {
            // `$40C7`: the bomber wave still holds drop budget — skip the
            // reset and the mode counters alike.
            return;
        }

        // `$40C9`: the bomber reset — delay ← `$64`, wave ← 0, bomber ← 0.
        *world.delay_counter = 0x64;
        *world.wave_counter = 0;
        *world.bomber_mode = 0;

        // `$40D9`: difficulty 5 skips the increment — and the mode
        // counters with it.
        if *world.difficulty == 5 {
            return;
        }

        // `$40DD`: the late entry — difficulty ← X + 1, bomb_drop_counter
        // ← A = `$00`, thresholds ← their tables at the new difficulty.
        let difficulty = world.difficulty.wrapping_add(1);
        *world.difficulty = difficulty;
        *world.bomb_drop_counter = 0;
        *world.para_drop_threshold = table_at(&PARA_THRESHOLDS, difficulty);
        *world.flier_create_threshold = table_at(&FLIER_THRESHOLDS, difficulty);
    }

    // `$40F0`: the mode counters — `$42E2` (the packed low byte)
    // increments; its `$FF` wrap increments `$42E3` (the high byte).
    let packed = *world.heli_mode_counter;
    let low = (packed & 0xff) as u8;
    let high = (packed >> 8) as u8;
    let low_next = low.wrapping_add(1);
    if low_next != 0 {
        // `$40F3`: no wrap — the frame goes on.
        *world.heli_mode_counter = low_next as u16 | (high as u16) << 8;
        return;
    }
    let high_next = high.wrapping_add(1);
    if high_next < 3 {
        // `$40FD`: fewer than three frames into the third — the sub-count
        // keeps climbing next frame.
        *world.heli_mode_counter = (high_next as u16) << 8;
        return;
    }
    // `$40FF`: every third frame — sub-count ← 0, delay ← 6, wave++.
    *world.heli_mode_counter = 0;
    *world.delay_counter = 6;
    let wave = world.wave_counter.wrapping_add(1);
    *world.wave_counter = wave;
    if wave < 6 {
        // `$4111`: the wave counter still has room.
        return;
    }
    // `$4113`: the wave flip — wave ← 1, delay ← `$64`, bomber ← `$64`,
    // drop budget ← (difficulty + 1) * 4. Difficulty is read, not written.
    *world.wave_counter = 1;
    *world.delay_counter = 0x64;
    *world.bomber_mode = 0x64;
    *world.bomb_drop_counter = world.difficulty.wrapping_add(1).wrapping_mul(4);
}

#[cfg(test)]
mod frame_head_tests {
    use super::*;

    /// A standalone frame-head state: the eight machine bytes plus the
    /// packed mode counters, stepped through the pure function.
    struct State {
        delay_counter: u8,
        bomber_mode: u8,
        bomb_drop_counter: u8,
        difficulty: u8,
        heli_mode_counter: u16,
        para_drop_threshold: u8,
        flier_create_threshold: u8,
        wave_counter: u8,
    }

    impl State {
        fn new() -> Self {
            Self {
                delay_counter: 0,
                bomber_mode: 0,
                bomb_drop_counter: 0,
                difficulty: 0,
                heli_mode_counter: 0,
                para_drop_threshold: 0,
                flier_create_threshold: 0,
                wave_counter: 0,
            }
        }

        fn step(&mut self) {
            frame_head_step(&mut FrameHeadWorld {
                delay_counter: &mut self.delay_counter,
                bomber_mode: &mut self.bomber_mode,
                bomb_drop_counter: &mut self.bomb_drop_counter,
                difficulty: &mut self.difficulty,
                heli_mode_counter: &mut self.heli_mode_counter,
                para_drop_threshold: &mut self.para_drop_threshold,
                flier_create_threshold: &mut self.flier_create_threshold,
                wave_counter: &mut self.wave_counter,
            });
        }
    }

    #[test]
    fn the_delay_gate_decrements_and_skips_the_rest_of_the_head() {
        let mut state = State::new();
        state.delay_counter = 5;
        state.step();
        assert_eq!(state.delay_counter, 4);
        assert_eq!(state.heli_mode_counter, 0);
        assert_eq!(state.bomber_mode, 0);
        assert_eq!(state.wave_counter, 0);
    }

    #[test]
    fn a_bomber_wave_with_budget_skips_everything() {
        let mut state = State::new();
        state.bomber_mode = 1;
        state.bomb_drop_counter = 4;
        state.difficulty = 2;
        state.step();
        assert_eq!(state.delay_counter, 0);
        assert_eq!(state.bomber_mode, 1);
        assert_eq!(state.bomb_drop_counter, 4);
        assert_eq!(state.difficulty, 2);
        assert_eq!(state.heli_mode_counter, 0);
        assert_eq!(state.wave_counter, 0);
    }

    #[test]
    fn the_bomber_reset_at_maximum_difficulty_stops_at_the_reset() {
        let mut state = State::new();
        state.bomber_mode = 1;
        state.difficulty = 5;
        state.wave_counter = 3;
        state.para_drop_threshold = 0x11;
        state.flier_create_threshold = 0x22;
        state.step();
        // The reset writes; the increment and the mode counters skip.
        assert_eq!(state.delay_counter, 0x64);
        assert_eq!(state.wave_counter, 0);
        assert_eq!(state.bomber_mode, 0);
        assert_eq!(state.difficulty, 5);
        assert_eq!(state.bomb_drop_counter, 0);
        assert_eq!(state.para_drop_threshold, 0x11);
        assert_eq!(state.flier_create_threshold, 0x22);
        assert_eq!(state.heli_mode_counter, 0);
    }

    #[test]
    fn the_bomber_reset_increments_difficulty_and_loads_the_thresholds() {
        let mut state = State::new();
        state.bomber_mode = 1;
        state.difficulty = 2;
        state.wave_counter = 3;
        state.step();
        // The reset + the late entry, then one mode-counter increment.
        assert_eq!(state.delay_counter, 0x64);
        assert_eq!(state.wave_counter, 0);
        assert_eq!(state.bomber_mode, 0);
        assert_eq!(state.difficulty, 3);
        assert_eq!(state.bomb_drop_counter, 0);
        assert_eq!(state.para_drop_threshold, table_at(&PARA_THRESHOLDS, 3));
        assert_eq!(state.flier_create_threshold, table_at(&FLIER_THRESHOLDS, 3));
        assert_eq!(state.heli_mode_counter, 1);
    }

    #[test]
    fn the_mode_counter_wrap_below_three_stops_at_the_sub_count() {
        let mut state = State::new();
        state.heli_mode_counter = 0x00ff;
        state.wave_counter = 1;
        state.step();
        // `$42E2` wraps to `$00`, `$42E3` climbs to 1 — below three, so
        // delay and wave stay put.
        assert_eq!(state.heli_mode_counter, 0x0100);
        assert_eq!(state.delay_counter, 0);
        assert_eq!(state.wave_counter, 1);
    }

    #[test]
    fn the_mode_counter_wrap_at_three_loads_delay_and_advances_the_wave() {
        let mut state = State::new();
        state.heli_mode_counter = 0x02ff;
        state.wave_counter = 1;
        state.step();
        // `$42E3` reaches 3: reset to `$00`, delay ← 6, wave 1 → 2.
        assert_eq!(state.heli_mode_counter, 0);
        assert_eq!(state.delay_counter, 6);
        assert_eq!(state.wave_counter, 2);
    }

    #[test]
    fn the_high_mode_byte_wraps_independently() {
        let mut state = State::new();
        state.heli_mode_counter = 0xffff;
        state.step();
        // Both bytes wrap: `$42E3` $FF → $00 is below three, so only the
        // counters store — delay and wave stay put.
        assert_eq!(state.heli_mode_counter, 0);
        assert_eq!(state.delay_counter, 0);
        assert_eq!(state.wave_counter, 0);
    }

    #[test]
    fn the_wave_flip_rearms_the_bomber_wave_without_touching_difficulty() {
        let mut state = State::new();
        state.heli_mode_counter = 0x02ff;
        state.wave_counter = 5;
        state.difficulty = 3;
        state.step();
        // The flip: wave ← 1, delay ← `$64`, bomber ← `$64`, drop budget
        // ← (3 + 1) * 4 — and difficulty stays 3.
        assert_eq!(state.heli_mode_counter, 0);
        assert_eq!(state.wave_counter, 1);
        assert_eq!(state.delay_counter, 0x64);
        assert_eq!(state.bomber_mode, 0x64);
        assert_eq!(state.bomb_drop_counter, 16);
        assert_eq!(state.difficulty, 3);
    }

    /// 【P289c】The wave lifecycle the drop gate's `0..=5` guard relies on: the
    /// counter increments on every third frame, but the frame head flips 6 to 1
    /// in the same step, so no caller ever observes 6. Below the flip the counter
    /// just climbs.
    #[test]
    fn the_wave_counter_flips_at_six_and_never_observes_it() {
        // Wave 5 into the third-frame wrap: the flip fires, wave goes to 1 (never 6).
        let mut state = State::new();
        state.heli_mode_counter = 0x02ff;
        state.wave_counter = 5;
        state.step();
        assert_eq!(state.wave_counter, 1);

        // Wave 4 into the same wrap: room is left, so the counter just advances.
        let mut state = State::new();
        state.heli_mode_counter = 0x02ff;
        state.wave_counter = 4;
        state.step();
        assert_eq!(state.wave_counter, 5);
    }

    #[test]
    fn a_reset_and_a_mode_wrap_can_land_in_the_same_frame() {
        let mut state = State::new();
        state.bomber_mode = 1;
        state.difficulty = 0;
        state.heli_mode_counter = 0x02ff;
        state.wave_counter = 5;
        state.step();
        // Reset (wave ← 0, difficulty ← 1, thresholds ← table[1]) then the
        // wrap: sub-count → 3, delay ← 6, wave 0 → 1 — no flip (the reset
        // zeroed the wave counter first).
        assert_eq!(state.difficulty, 1);
        assert_eq!(state.para_drop_threshold, table_at(&PARA_THRESHOLDS, 1));
        assert_eq!(state.flier_create_threshold, table_at(&FLIER_THRESHOLDS, 1));
        assert_eq!(state.heli_mode_counter, 0);
        assert_eq!(state.delay_counter, 6);
        assert_eq!(state.wave_counter, 1);
        assert_eq!(state.bomber_mode, 0);
        assert_eq!(state.bomb_drop_counter, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::INCREASE_SCORE_ADDR;

    /// 【P192a】`$5BB8` leaves an arrival on the frame's side-effect axis, placed
    /// after the erase pass and holding the post-add score.
    #[test]
    fn a_score_store_arrives_with_its_delta_after_the_erase_pass() {
        let mut page = Screen::new();
        page.arm_page_change_log();
        let mut rng = 0x1234u16;
        let mut score = Bcd16::ZERO;
        increase_score_with_screen(&mut page, &mut rng, &mut score, 2);
        assert_eq!(
            score.value(),
            2,
            "the decimal add is unchanged by the recorder"
        );
        let arrivals = page.score_arrivals();
        assert_eq!(arrivals.overflow(), 0, "one store, no overflow");
        assert_eq!(arrivals.arrivals().len(), 1);
        let arrival = arrivals.arrivals()[0];
        assert_eq!(
            (arrival.addr, arrival.delta, arrival.score),
            (INCREASE_SCORE_ADDR, 2, score),
            "the arrival says who paid what and what the scoreboard holds after"
        );
        let writes = page.page_changes();
        assert!(
            (arrival.position as usize) <= writes.len() && !writes.is_empty(),
            "the store placed itself inside the frame's write stream: {writes:?}"
        );
        assert_eq!(
            writes.len(),
            writes
                .iter()
                .filter(|change| change.writer == PageWriter::Score)
                .count(),
            "the digits on the record are the scoreboard's own passes"
        );
        assert!(
            writes.len()
                > writes
                    .iter()
                    .map(|change| change.addr)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
            "both passes (erase, redraw) ran on the record: the writes outnumber the bytes net changed"
        );
        assert_eq!(
            rng,
            store_low_byte(0x1234, 0x34 ^ 2),
            "the XOR still runs ahead of the add, unmoved by the recorder"
        );
    }

    /// 【P195a】The score's RNG XOR is placed on the axis, ahead of the scoreboard's
    /// erase pass: its `stores_before` counts what the frame had already stored, and
    /// **not** the digits the same `IncreaseScore` call goes on to write.
    #[test]
    fn the_score_rng_xor_is_placed_ahead_of_the_digits_it_precedes() {
        let mut page = Screen::new();
        page.arm_page_change_log();
        page.anchor_net();
        let mut rng = 0x1234u16;
        let mut score = Bcd16::ZERO;
        increase_score_with_screen(&mut page, &mut rng, &mut score, 2);
        let arrivals = page.rng_arrivals();
        assert_eq!(arrivals.arrivals().len(), 1);
        assert_eq!(arrivals.overflow(), 0);
        let arrival = arrivals.arrivals()[0];
        assert_eq!(arrival.writer, RngWriter::IncreaseScoreXor);
        assert_eq!(arrival.detail, 2, "the record carries the delta it XOR-ed");
        assert_eq!(
            arrival.rng_after,
            store_low_byte(0x1234, 0x34 ^ 2),
            "the placed value is the word after the XOR, not after anything later"
        );
        assert_eq!(
            (arrival.position, arrival.stores_before),
            (0, 0),
            "the XOR precedes this call's own two digit passes, so nothing is behind it yet"
        );
        assert!(
            page.frame_store_count() > 0,
            "the two digit passes stored, so a later arrival in the same frame cannot read zero"
        );
    }

    /// 【P195a】The shared switch again, from the other side: with the page-change log
    /// unarmed the RNG window stays empty, because a window of positions that all read
    /// zero would claim an order the recorder never saw.
    #[test]
    fn rng_arrivals_share_the_page_change_switch() {
        let mut page = Screen::new();
        let mut rng = 0x0000u16;
        let mut score = Bcd16::ZERO;
        increase_score_with_screen(&mut page, &mut rng, &mut score, 2);
        assert!(page.rng_arrivals().arrivals().is_empty());
        assert_eq!(page.rng_arrivals().overflow(), 0);
        page.arm_page_change_log();
        increase_score_with_screen(&mut page, &mut rng, &mut score, 2);
        assert_eq!(
            page.rng_arrivals().arrivals().len(),
            1,
            "one arm, one frame body's worth of calls, one arrival"
        );
    }

    /// 【P195a】The shrapnel leg's own shape, with no machine in the room: one arrival
    /// per slot, in the machine's slot order, carrying the word **after** that slot's
    /// step, and placed behind the frame-start erase pass rather than at position zero.
    /// The ridden life (【P195a】`domain_rng_arrival_tests`) checks the same shape against
    /// the board store for store; this witness is what keeps the shape provable when the
    /// board is not.
    #[test]
    fn the_shrapnel_frame_places_one_rng_arrival_per_slot() {
        let mut page = Screen::new();
        page.arm_page_change_log();
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        // One live fragment. The census fact this test exists to protect is that the
        // step runs on **every** slot regardless of what is alive, so the placement
        // count must not depend on this choice — and one fragment is enough to make the
        // frame's store stream non-empty, which the placement assertion below needs.
        slots[3] = Shrapnel {
            status: 3,
            x_column: 0x10,
            y: 0x40,
            color: 0x07,
            ..Shrapnel::default()
        };
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let mut rng = 0x1234u16;
        let mut score = Bcd16::ZERO;
        let mut cursor = 0u8;
        let mut world = ShrapnelPageWorld {
            paras: &mut paras,
            fliers: &mut fliers,
        };
        let mut tails = ShrapnelTails {
            score: &mut score,
            shrapnel_cursor: &mut cursor,
            report: ShrapnelTailReport::default(),
        };
        update_shrapnel_with_page_and_tails(
            &mut slots, &mut rng, 0, &mut world, &mut tails, &mut page,
        );
        let arrivals = page.rng_arrivals();
        assert_eq!(arrivals.overflow(), 0, "one frame outgrew the RNG window");
        assert_eq!(
            arrivals.arrivals().len(),
            SHRAPNEL_SLOTS,
            "a page-carrying shrapnel frame placed {} arrivals, not one per slot",
            arrivals.arrivals().len()
        );
        let words: Vec<u16> = arrivals.arrivals().iter().map(|a| a.rng_after).collect();
        // Measured, then pinned: slot 0 walks the carry (`SHRAPNEL_RNG_STEP + 1`) and
        // every other slot the plain step, so the window's own sequence is the frame's
        // RNG law read back one draw at a time — not the last value stamped fourteen
        // times, which is exactly what a field-level check would have let through.
        assert_eq!(
            words,
            vec![
                0x4C00, 0x85CB, 0xBF96, 0xF961, 0x332C, 0x6CF7, 0xA6C2, 0xE08D, 0x1A58, 0x5423,
                0x8DEE, 0xC7B9, 0x0184, 0x3B4F
            ],
            "the shrapnel frame's RNG draws left the step law"
        );
        for (slot, arrival) in arrivals.arrivals().iter().enumerate() {
            assert_eq!(
                arrival.writer,
                RngWriter::ShrapnelSlot,
                "arrival {slot} names a different writer"
            );
            assert_eq!(
                usize::from(arrival.detail),
                slot,
                "arrival {slot} names slot {}",
                arrival.detail
            );
            assert!(
                arrival.stores_before <= page.frame_store_count(),
                "arrival {slot} was placed after {} stores in a frame that made {}",
                arrival.stores_before,
                page.frame_store_count()
            );
        }
        // The window's tail is the frame's word: the per-draw stream sits under the
        // boundary net, it does not replace it.
        assert_eq!(
            arrivals.arrivals().last().map(|a| a.rng_after),
            Some(rng),
            "the last placement is not the word the frame ended on"
        );
        // This fixture's frame paints nothing (one fragment, a blank page, no gate hit),
        // so it places nothing on the store axis: **placement** is the ridden life's
        // claim, where the board answers it store for store. Registered rather than
        // dressed up — a fixture that cannot see the axis does not vouch for it.
        assert_eq!(page.frame_store_count(), 0, "the fixture started storing");
    }

    /// 【P192a】The shared switch: unarmed, nothing is recorded anywhere — and the
    /// arm switch is deliberately the page-change one, because arrivals whose
    /// positions all read zero would fake a frame where every payment lands first.
    #[test]
    fn score_arrivals_share_the_page_change_switch() {
        let mut page = Screen::new();
        let mut rng = 0x0000u16;
        let mut score = Bcd16::ZERO;
        increase_score_with_screen(&mut page, &mut rng, &mut score, 2);
        assert!(page.page_changes().is_empty());
        assert_eq!(page.score_arrivals().arrivals().len(), 0);
        page.arm_page_change_log();
        increase_score_with_screen(&mut page, &mut rng, &mut score, 2);
        assert_eq!(page.score_arrivals().arrivals().len(), 1);
        assert!(!page.page_changes().is_empty());
    }

    fn flier(
        status: u8,
        old_status: u8,
        y: u8,
        x_column: u8,
        x_pixel: u8,
        x_velocity: u8,
        y_velocity: u8,
    ) -> Flier {
        Flier {
            old_status,
            old_y: 0,
            old_x_column: 0,
            old_x_pixel: 0,
            status,
            y,
            x_column,
            x_pixel,
            x_velocity,
            y_velocity,
        }
    }

    #[test]
    fn inactive_records_are_mirrored_but_not_counted() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(0, 0, 30, 10, 3, 0, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame, FlierFrame::default());
        assert_eq!(fliers[0].old_status, 0);
        assert_eq!(fliers[0].x_column, 10);
        assert_eq!(fliers[0].x_pixel, 3);
        assert_eq!(fliers[0].y, 30);
    }

    #[test]
    fn rightward_move_wraps_one_tile() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 2, 30, 10, 6, 1, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame.helicopter_count, 1);
        assert_eq!(fliers[0].x_column, 11);
        assert_eq!(fliers[0].x_pixel, 0);
        assert_eq!(fliers[0].old_x_column, 10);
        assert_eq!(fliers[0].old_x_pixel, 6);
        assert_eq!(fliers[0].old_status, 2);
    }

    #[test]
    fn leftward_move_wraps_one_tile() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 4, 30, 10, 0, 0xff, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 9);
        assert_eq!(fliers[0].x_pixel, 6);
    }

    #[test]
    fn leftward_move_without_borrow_keeps_the_column() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 4, 30, 10, 5, 0xfd, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 10);
        assert_eq!(fliers[0].x_pixel, 2);
    }

    #[test]
    fn bomber_and_helicopter_counts_are_separate() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(6, 0, 20, 5, 1, 1, 0);
        fliers[1] = flier(8, 0, 20, 5, 1, 0xff, 0);
        fliers[2] = flier(2, 0, 20, 5, 1, 1, 0);
        fliers[3] = flier(5, 0, 20, 5, 1, 1, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame.bomber_count, 2);
        assert_eq!(frame.helicopter_count, 2);
    }

    #[test]
    fn retiring_records_are_still_counted() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(6, 0, 20, 42, 6, 1, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame.bomber_count, 1);
        assert_eq!(fliers[0].status, 0);
        assert_eq!(fliers[0].x_column, 43);
    }

    #[test]
    fn retirement_window_is_43_to_252() {
        for (column, alive) in [
            (42u8, true),
            (43, false),
            (252, false),
            (253, true),
            (255, true),
            (0, true),
        ] {
            let mut fliers = [Flier::default(); FLIER_SLOTS];
            fliers[0] = flier(2, 0, 20, column, 0, 0, 0);
            update_fliers(&mut fliers);
            assert_eq!(
                fliers[0].status != 0,
                alive,
                "column {column} (velocity 0 cannot move it)"
            );
        }
    }

    #[test]
    fn leftward_wrap_past_column_zero_retires_after_one_lap() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0, 20, 0, 0, 0xff, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 255);
        assert_eq!(fliers[0].x_pixel, 6);
        assert_ne!(fliers[0].status, 0);
        for _ in 0..212 {
            update_fliers(&mut fliers);
        }
        assert_eq!(fliers[0].status, 0);
    }

    #[test]
    fn large_velocity_reproduces_the_unclamped_wrap() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 0, 20, 10, 6, 8, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 11);
        assert_eq!(fliers[0].x_pixel, 7);

        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0, 20, 10, 0, 0x80, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 9);
        assert_eq!(fliers[0].x_pixel, 0x87);
    }

    #[test]
    fn vertical_integration_is_unconditional() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 0, 250, 10, 0, 0, 3);
        fliers[1] = flier(0, 0, 250, 10, 0, 0, 3);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].y, 253);
        assert_eq!(fliers[0].old_y, 250);
        assert_eq!(fliers[1].y, 253);
    }

    #[test]
    fn multi_frame_sequence_mirrors_the_old_fields() {
        let mut domain = [Flier::default(); FLIER_SLOTS];
        domain[0] = flier(2, 2, 40, 20, 5, 1, 0xff);
        // One pixel per frame: the incremental single-tile wrap must equal
        // the true position `start + n` divided into column/pixel.
        let start = 20u16 * 7 + 5;
        for step in 0..5u16 {
            update_fliers(&mut domain);
            let moved = start + step + 1;
            let f = &domain[0];
            assert_eq!(f.old_status, 2);
            assert_eq!(f.x_column, u8::try_from(moved / 7).unwrap());
            assert_eq!(f.x_pixel, u8::try_from(moved % 7).unwrap());
            assert_eq!(u16::from(f.y), 40 - step - 1);
        }
    }

    fn bomb(status: u8, y: u8, column: u8, pixel: u8, vel_idx: u8) -> Bomb {
        Bomb {
            old_status: 0,
            old_x_lo: 0,
            old_x_hi: 0,
            old_y: 0,
            status,
            x_lo: pixel,
            x_hi: column,
            y,
            velocity_index: vel_idx,
        }
    }

    #[test]
    fn inactive_bombs_are_neither_mirrored_nor_integrated() {
        // The structural difference from the fliers: a zero status stops the
        // record after the `old_status` copy.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = Bomb {
            old_status: 5,
            old_x_lo: 1,
            old_x_hi: 2,
            old_y: 3,
            status: 0,
            x_lo: 4,
            x_hi: 5,
            y: 6,
            velocity_index: 7,
        };
        let frame = update_bombs(&mut bombs);
        assert_eq!(frame, BombFrame::default());
        assert_eq!(bombs[0].old_status, 0);
        assert_eq!(
            (bombs[0].old_x_lo, bombs[0].old_x_hi, bombs[0].old_y),
            (1, 2, 3)
        );
        assert_eq!(
            (
                bombs[0].x_lo,
                bombs[0].x_hi,
                bombs[0].y,
                bombs[0].velocity_index
            ),
            (4, 5, 6, 7)
        );
    }

    #[test]
    fn rightward_bomb_wraps_one_tile_and_steps_the_index() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 100, 10, 6, 0);
        let frame = update_bombs(&mut bombs);
        assert_eq!(frame.active_count, 1);
        assert_eq!(bombs[0].x_lo, 2);
        assert_eq!(bombs[0].x_hi, 11);
        assert_eq!(bombs[0].velocity_index, 1);
        assert_eq!(bombs[0].y, 101);
        assert_eq!(bombs[0].old_y, 100);
        assert_eq!(bombs[0].old_status, 1);
        assert_eq!((bombs[0].old_x_lo, bombs[0].old_x_hi), (6, 10));
    }

    #[test]
    fn leftward_bomb_borrows_into_the_previous_tile() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(0xff, 100, 10, 0, 0);
        update_bombs(&mut bombs);
        assert_eq!(bombs[0].x_lo, 4);
        assert_eq!(bombs[0].x_hi, 9);
    }

    #[test]
    fn the_dy_step_uses_the_pre_increment_index() {
        // The original latches `vel_idx` into Y before the increment and reads
        // `bomb_dy,Y` without reloading it: this frame uses entry 5 (dx=3,
        // dy=2) and stores index 6.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 50, 10, 0, 5);
        update_bombs(&mut bombs);
        assert_eq!(bombs[0].x_lo, 3);
        assert_eq!(bombs[0].y, 52);
        assert_eq!(bombs[0].velocity_index, 6);
    }

    #[test]
    fn both_active_bombs_are_counted() {
        let mut bombs = [bomb(1, 100, 10, 0, 0), bomb(0x80, 120, 20, 3, 2)];
        let frame = update_bombs(&mut bombs);
        assert_eq!(frame.active_count, 2);
        // Left flight, x_lo == dx: the SBC does not borrow, the column stays.
        assert_eq!(bombs[1].x_lo, 0);
        assert_eq!(bombs[1].x_hi, 20);
        assert_eq!(bombs[1].y, 121);
    }

    fn para(status: u8, column: u8, y: u8) -> Para {
        Para {
            status,
            old_status: 0,
            x: column,
            y,
            old_y: 0,
        }
    }

    struct ParaLandingWorld {
        ground: [u8; GROUND_COLUMNS],
        shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        score: Bcd16,
        rng: u16,
        cursor: u8,
        /// `$6CD5`/`$6CD6`, seeded with a value neither leg writes so a
        /// store is visible as a store rather than as a coincidence.
        sound: [u8; 2],
    }

    impl ParaLandingWorld {
        fn new() -> Self {
            Self {
                ground: [0; GROUND_COLUMNS],
                shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
                score: Bcd16::new(0x34, 0x12),
                rng: 0x1234,
                cursor: 0,
                sound: [0x5a, 0x5a],
            }
        }

        fn para_world(&mut self) -> ParaWorld<'_> {
            ParaWorld {
                ground: &mut self.ground,
                shrapnel: &mut self.shrapnel,
                score: &mut self.score,
                rng: &mut self.rng,
                shrapnel_cursor: &mut self.cursor,
                sound: &mut self.sound,
            }
        }
    }

    #[test]
    fn a_chute_landing_clears_the_record_without_clamping_y() {
        // $4B12 only clears status/old_status: the stop row reaches the
        // zero-page draw latch ($7D), so the record keeps its post-motion y.
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(3, 5, 180);
        let mut world = ParaLandingWorld::new();
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(
            paras[0],
            Para {
                status: 0,
                old_status: 0,
                x: 5,
                y: 181,
                old_y: 180,
            }
        );
        assert_eq!(world.ground[5], 1);
        assert_eq!(world.score, Bcd16::new(0x34, 0x12));
        assert!(world.shrapnel.iter().all(|s| s.status == 0));
    }

    #[test]
    fn the_stop_row_equality_does_not_land() {
        // The chute reaches exactly the stop row (180 == $B4); the $4B0D
        // CMP + BCS skips, so the record stays active one frame longer.
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(3, 5, 179);
        let mut world = ParaLandingWorld::new();
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(paras[0].y, 180);
        assert_eq!(paras[0].status, 3);
        assert_eq!(world.ground[5], 0);
    }

    #[test]
    fn a_height_debt_freezes_the_pass_after_the_debt_slots_motion() {
        // 【P289b】The machine's `$4B04` reads ground[9] = 17 and answers with
        // the bytes after `$4D4A` (P230a measured `$4D5A`'s `$10/$20/$40/$80`,
        // then the hires line-address table). The domain declines: slot 0's
        // honest SafeLanding keeps every write it made, slot 4 keeps the mirror
        // and the motion the machine ran before its out-of-table read, and the
        // slots after it freeze at the state the frame found them in — from the
        // machine's garbage read onward the machine's world is bytes the domain
        // does not own.
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(3, 5, 180); // chute over column 5 (ground 0): lands.
        paras[4] = para(3, 9, 5); // chute over column 9 (ground 17): debt.
        paras[5] = para(2, 12, 100); // active when the pass freezes.
        let frozen_fifth = paras[5];
        let mut world = ParaLandingWorld::new();
        world.ground[9] = 17;
        let debt = update_paras(&mut paras, &mut world.para_world());
        assert_eq!(
            debt,
            Some(ParaLandingDebt {
                slot: 4,
                kind: ParaLandingDebtKind::HeightOutsideTable {
                    column: 9,
                    height: 17
                }
            })
        );
        // Slot 0: the honest SafeLanding keeps everything the machine wrote.
        assert_eq!(
            paras[0],
            Para {
                status: 0,
                old_status: 0,
                x: 5,
                y: 181,
                old_y: 180
            }
        );
        assert_eq!(world.ground[5], 1);
        assert_eq!(world.sound, [0, 0]);
        // Slot 4: the mirror and the motion ran before the read and stay; the
        // resolution and the legs are refused.
        assert_eq!(
            paras[4],
            Para {
                status: 3,
                old_status: 3,
                x: 9,
                y: 6,
                old_y: 5
            }
        );
        assert_eq!(world.ground[9], 17, "the declined read raises nothing");
        // The slots after the debt: frozen at the frame head.
        assert_eq!(paras[5], frozen_fifth);
        // A SafeLanding pays no score and spawns no shrapnel, so the decline
        // leaves both exactly as the frame found them.
        assert_eq!(world.score, Bcd16::new(0x34, 0x12));
        assert!(world.shrapnel.iter().all(|s| s.status == 0));
    }

    #[test]
    fn a_height_fifteen_lands_and_the_next_read_of_sixteen_declines() {
        // The bound is 16, on both sides: a column at height 15 still answers
        // (the read is in-table; the SafeLanding raise to 16 is a write, not a
        // read), and the next frame's read of 16 is the first declined one.
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(3, 5, 180);
        let mut world = ParaLandingWorld::new();
        world.ground[5] = 15;
        let debt = update_paras(&mut paras, &mut world.para_world());
        assert_eq!(debt, None, "height 15 is the last in-table read");
        assert_eq!(
            world.ground[5], 16,
            "the SafeLanding raise is a write, not a read"
        );
        assert_eq!(paras[0].status, 0);
        // Frame two: a chute over the column the last SafeLanding raised.
        paras[1] = para(3, 5, 20);
        let debt = update_paras(&mut paras, &mut world.para_world());
        assert_eq!(
            debt,
            Some(ParaLandingDebt {
                slot: 1,
                kind: ParaLandingDebtKind::HeightOutsideTable {
                    column: 5,
                    height: 16
                }
            })
        );
        assert_eq!(
            paras[1],
            Para {
                status: 3,
                old_status: 3,
                x: 5,
                y: 21,
                old_y: 20
            }
        );
        assert_eq!(world.ground[5], 16, "the declined frame raises nothing");
    }

    #[test]
    fn a_column_debt_hands_the_page_to_no_one() {
        // `$43E5,X` with X = 47 reads the bytes after the ground table —
        // `$440D` is the difficulty ramp the reseat scan's right half digs
        // (P227b measured), and past it the program's own code (`$44E4`/
        // `$44E5`). The domain declines: the record keeps the mirror and the
        // motion the machine ran before the read, and the page stays byte for
        // byte what it arrived as — the decline draws nothing, and no later
        // slot's legs run either.
        let mut page = Screen::new();
        let before = *page.page();
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(3, 47, 100); // chute past the 40-column board.
        paras[1] = para(2, 12, 100); // active when the pass freezes.
        let frozen_second = paras[1];
        let mut world = ParaLandingWorld::new();
        let debt = update_paras_with_page(&mut paras, &mut world.para_world(), &mut page);
        assert_eq!(
            debt,
            Some(ParaLandingDebt {
                slot: 0,
                kind: ParaLandingDebtKind::ColumnOutsideTable { column: 47 }
            })
        );
        assert_eq!(
            paras[0],
            Para {
                status: 3,
                old_status: 3,
                x: 47,
                y: 101,
                old_y: 100
            }
        );
        assert_eq!(*page.page(), before, "the decline drew nothing");
        assert_eq!(paras[1], frozen_second, "and no later slot's legs ran");
        assert_eq!(world.ground, [0; GROUND_COLUMNS], "the read raised nothing");
    }

    #[test]
    fn a_free_fall_on_damaged_ground_bursts_twice_and_scores_four() {
        // Ground 3 at column 9 (stop row $A5 = 165): post-motion y is 166,
        // the collateral chain runs (ground down, score, burst, then the
        // NoCollateral fall-through: burst, score).
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0xfe, 9, 163);
        let mut world = ParaLandingWorld::new();
        world.ground[9] = 3;
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(paras[0].status, 0);
        assert_eq!(paras[0].y, 166);
        assert_eq!(world.ground[9], 2);
        assert_eq!(world.score.value(), 1238);
        let spawned = world.shrapnel.iter().filter(|s| s.status != 0).count();
        assert!(spawned >= 6, "both bursts must claim slots, got {spawned}");
    }

    #[test]
    fn a_free_fall_on_undamaged_ground_bursts_once() {
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0xff, 7, 178);
        let mut world = ParaLandingWorld::new();
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(world.ground[7], 0);
        assert_eq!(world.score.value(), 1236);
        assert!(world.shrapnel.iter().any(|s| s.status != 0));
    }

    #[test]
    fn the_protected_columns_take_no_collateral() {
        for column in [16u8, 21] {
            let mut paras = [Para::default(); PARA_SLOTS];
            paras[0] = para(0xff, column, 178);
            let mut world = ParaLandingWorld::new();
            world.ground[column as usize] = 2;
            update_paras(&mut paras, &mut world.para_world());
            assert_eq!(world.ground[column as usize], 2);
            assert_eq!(world.score.value(), 1236);
        }
    }

    /// The two landing legs write **different** effect bytes into `$6CD5`, so
    /// the pair names the leg on its own — the strongest thing the wiring
    /// buys, because before this the legs differed only by `ground +/- 1` and
    /// a burst count that the pair cannot see.
    #[test]
    fn each_landing_leg_has_its_own_sound_effect() {
        // Safe leg ($4B6D/$4B70): an open chute stores 0/0.
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 5, 180);
        let mut safe = ParaLandingWorld::new();
        update_paras(&mut paras, &mut safe.para_world());
        assert_eq!(safe.sound, [0, 0], "$4B6D stores A=0 into $6CD5");
        assert_eq!(
            safe.ground[5], 1,
            "and the safe leg still raises the ground"
        );

        // Free-fall leg ($4B50/$4B57): 7/0, damaged column or not, and the
        // exempt columns 16/21 arm it as well ($4B27/$4B2B only skip the
        // collateral burst, they do not skip the merge block).
        for (slot, column) in [(1usize, 7u8), (2, 16), (3, 21)] {
            let mut paras = [Para::default(); PARA_SLOTS];
            paras[slot] = para(0xff, column, 178);
            let mut world = ParaLandingWorld::new();
            update_paras(&mut paras, &mut world.para_world());
            assert_eq!(
                world.sound,
                [7, 0],
                "free fall in column {column} arms effect 7"
            );
        }
    }

    /// A record that never reaches its stop row leaves the pair alone: the
    /// `$4B10` `BCS` leaves the routine through the draw leg, which writes
    /// nothing to `$6CD5`/`$6CD6`. Without this the pair could be credited to
    /// a frame in which no para landed at all.
    #[test]
    fn a_quiet_para_frame_writes_no_sound() {
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0xff, 9, 50);
        let mut world = ParaLandingWorld::new();
        let (rng, score) = (world.rng, world.score);
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(world.sound, [0x5a, 0x5a], "no landing, no store");
        assert_eq!(world.ground[9], 0);
        assert_eq!(
            (world.rng, world.score),
            (rng, score),
            "and nothing else moved"
        );
    }

    /// Both legs in one frame: the legs run in slot order, so the later slot
    /// wins the pair. This is what makes the ordering visible from the pair
    /// alone, and it is why `advance_sound`'s step byte cannot be assumed to
    /// survive a para frame.
    #[test]
    fn the_later_slot_landing_wins_the_sound_pair() {
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0xff, 6, 178); // slot 0: free fall -> 7/0
        paras[1] = para(1, 7, 180); // slot 1: chute -> 0/0, later
        let mut world = ParaLandingWorld::new();
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(world.sound, [0, 0], "slot 1's safe leg landed last");

        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 6, 180); // slot 0: chute first ...
        paras[1] = para(0xff, 7, 178); // ... slot 1: free fall overwrites it
        let mut world = ParaLandingWorld::new();
        update_paras(&mut paras, &mut world.para_world());
        assert_eq!(world.sound, [7, 0], "slot 1's free-fall leg landed last");
    }
}

#[cfg(test)]
mod bomb_detonation_tests {
    use super::*;

    fn bomb(status: u8, y: u8, column: u8, pixel: u8, vel_idx: u8) -> Bomb {
        Bomb {
            old_status: 0,
            old_x_lo: 0xa5,
            old_x_hi: 0xa5,
            old_y: 0xa5,
            status,
            x_lo: pixel,
            x_hi: column,
            y,
            velocity_index: vel_idx,
        }
    }

    struct DetonationWorld {
        shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        rng: u16,
        cursor: u8,
        gun_timer: u8,
    }

    impl DetonationWorld {
        fn new() -> Self {
            Self {
                shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
                rng: 0x1234,
                cursor: 0,
                gun_timer: 0,
            }
        }

        fn world(&mut self) -> BombDetonationWorld<'_> {
            BombDetonationWorld {
                shrapnel: &mut self.shrapnel,
                rng: &mut self.rng,
                shrapnel_cursor: &mut self.cursor,
                exploding_gun_counter: &mut self.gun_timer,
            }
        }
    }

    /// One type-3 burst — the parameter record the machine's
    /// `add_bomb_shrapnel` pushes — applied to the expected board. The
    /// bytes are literals at the call sites, so a wiring mistake in the
    /// tail (wrong kind, missing `+3`, a pre-motion row) diverges the board.
    fn burst(
        board: &mut [Shrapnel; SHRAPNEL_SLOTS],
        rng: &mut u16,
        cursor: &mut u8,
        col_hi: u8,
        col_lo: u8,
        row: u8,
    ) {
        let spawn = ShrapnelSpawn {
            kind: 3,
            row,
            col_lo,
            col_hi,
            x_velocity_bias_raw: 0,
            y_velocity_bias_raw: 0,
        };
        let result = add_shrapnel(board, *rng, *cursor, &spawn);
        *rng = result.rng;
        *cursor = result.last_slot;
    }

    #[test]
    fn a_bomb_at_the_gun_floor_detonates() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 0xac, 25, 4, 7);
        let mut world = DetonationWorld::new();
        bomb_detonation_step(&mut bombs, &mut world.world(), [false; BOMB_SLOTS], None);
        // `$6A6D`: the record retires; the mirrors and the post-motion
        // position keep the values the motion slice left.
        assert_eq!(
            bombs[0],
            Bomb {
                old_status: 0,
                old_x_lo: 0xa5,
                old_x_hi: 0xa5,
                old_y: 0xa5,
                status: 0,
                x_lo: 4,
                x_hi: 25,
                y: 0xac,
                velocity_index: 7,
            }
        );
        // `$6A77`: the gun-destroy timer arms.
        assert_eq!(world.gun_timer, 0xff);
        // The type-3 burst at (25, 4 + 3, $AC) — literal bytes.
        let mut board = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0x1234;
        let mut cursor = 0;
        burst(&mut board, &mut rng, &mut cursor, 25, 7, 0xac);
        assert_eq!(world.shrapnel, board);
        assert_eq!(world.rng, rng);
        assert_eq!(world.cursor, cursor);
        assert!(world.shrapnel.iter().any(|slot| slot.status != 0));
    }

    #[test]
    fn a_bomb_short_of_the_gun_floor_stays_active() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 0xab, 25, 4, 7);
        let mut world = DetonationWorld::new();
        bomb_detonation_step(&mut bombs, &mut world.world(), [false; BOMB_SLOTS], None);
        assert_eq!(bombs[0], bomb(1, 0xab, 25, 4, 7));
        assert_eq!(world.gun_timer, 0);
        assert_eq!(world.rng, 0x1234);
        assert_eq!(world.cursor, 0);
        assert!(world
            .shrapnel
            .iter()
            .all(|slot| *slot == Shrapnel::default()));
    }

    #[test]
    fn the_contact_band_stays_active_without_video_contact() {
        // `$9B..=$AB` with the `$81` flag clear: the tail keeps these
        // records — the tick's registered divergence, since the tick has no
        // screen model (see [`bomb_detonation_step`]).
        for y in [0x9bu8, 0xa5, 0xab] {
            let mut bombs = [Bomb::default(); BOMB_SLOTS];
            bombs[0] = bomb(1, y, 25, 4, 7);
            let mut world = DetonationWorld::new();
            bomb_detonation_step(&mut bombs, &mut world.world(), [false; BOMB_SLOTS], None);
            assert_eq!(bombs[0].status, 1, "y={y:#04x}");
            assert_eq!(world.gun_timer, 0, "y={y:#04x}");
        }
    }

    #[test]
    fn video_contact_in_the_band_detonates() {
        // `$6A65-$6A6B`: with the `$81` flag set, the contact band
        // detonates before the positional leg is ever consulted.
        for y in [0x9bu8, 0xa0, 0xab] {
            let mut bombs = [Bomb::default(); BOMB_SLOTS];
            bombs[0] = bomb(1, y, 25, 4, 7);
            let mut world = DetonationWorld::new();
            bomb_detonation_step(&mut bombs, &mut world.world(), [true, false], None);
            assert_eq!(bombs[0].status, 0, "y={y:#04x}");
            assert_eq!(world.gun_timer, 0xff, "y={y:#04x}");
            let mut board = [Shrapnel::default(); SHRAPNEL_SLOTS];
            let mut rng = 0x1234;
            let mut cursor = 0;
            burst(&mut board, &mut rng, &mut cursor, 25, 7, y);
            assert_eq!(world.shrapnel, board, "y={y:#04x}");
            assert_eq!(world.rng, rng, "y={y:#04x}");
            assert_eq!(world.cursor, cursor, "y={y:#04x}");
        }
    }

    #[test]
    fn the_contact_floor_gates_the_flag() {
        // `$6A61 CMP #$9B` / BCC: below the contact floor the flag is never
        // read; at the floor it is.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 0x9a, 25, 4, 7);
        let mut world = DetonationWorld::new();
        bomb_detonation_step(&mut bombs, &mut world.world(), [true, false], None);
        assert_eq!(bombs[0].status, 1);
        assert_eq!(world.gun_timer, 0);

        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 0x9b, 25, 4, 7);
        let mut world = DetonationWorld::new();
        bomb_detonation_step(&mut bombs, &mut world.world(), [true, false], None);
        assert_eq!(bombs[0].status, 0);
        assert_eq!(world.gun_timer, 0xff);
    }

    #[test]
    fn the_video_contact_flag_is_per_slot() {
        // The flag belongs to the slot: with only slot 1's flag set, slot
        // 0's record stays active and only slot 1 bursts.
        let mut bombs = [bomb(1, 0xa0, 25, 4, 7), bomb(1, 0xa0, 30, 8, 3)];
        let mut world = DetonationWorld::new();
        bomb_detonation_step(&mut bombs, &mut world.world(), [false, true], None);
        assert_eq!(bombs[0].status, 1);
        assert_eq!(bombs[1].status, 0);
        assert_eq!(world.gun_timer, 0xff);
        let mut board = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0x1234;
        let mut cursor = 0;
        burst(&mut board, &mut rng, &mut cursor, 30, 11, 0xa0);
        assert_eq!(world.shrapnel, board);
        assert_eq!(world.rng, rng);
        assert_eq!(world.cursor, cursor);
    }

    #[test]
    fn an_inactive_bomb_is_skipped_even_above_the_floor() {
        // `$69FF`: a record that was inactive at frame start never reaches
        // the detonation check.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(0, 0xff, 25, 4, 7);
        let mut world = DetonationWorld::new();
        // Even with the flag set: the status gate runs first.
        bomb_detonation_step(&mut bombs, &mut world.world(), [true, false], None);
        assert_eq!(bombs[0], bomb(0, 0xff, 25, 4, 7));
        assert_eq!(world.gun_timer, 0);
        assert_eq!(world.rng, 0x1234);
    }

    #[test]
    fn a_wrapped_y_below_the_floor_does_not_detonate() {
        // The CMP compares the wrapped u8: a record whose y integral wrapped
        // past `$FF` lands below the floor and stays active.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 0x00, 25, 4, 7);
        let mut world = DetonationWorld::new();
        // Below the contact floor the flag is never read, so `[true, _]`
        // cannot resurrect it either.
        bomb_detonation_step(&mut bombs, &mut world.world(), [true, false], None);
        assert_eq!(bombs[0].status, 1);
        assert_eq!(world.gun_timer, 0);
    }

    #[test]
    fn both_bombs_detonate_in_slot_order() {
        let mut bombs = [bomb(1, 0xac, 10, 2, 0), bomb(0xff, 0xad, 30, 5, 3)];
        let mut world = DetonationWorld::new();
        bomb_detonation_step(&mut bombs, &mut world.world(), [false; BOMB_SLOTS], None);
        assert_eq!(bombs[0].status, 0);
        assert_eq!(bombs[1].status, 0);
        assert_eq!(world.gun_timer, 0xff);
        // Slot order is observable through the RNG chain: the first burst
        // spends `$42E4`/`$42E5`, the second continues where it left.
        let mut board = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0x1234;
        let mut cursor = 0;
        burst(&mut board, &mut rng, &mut cursor, 10, 5, 0xac);
        burst(&mut board, &mut rng, &mut cursor, 30, 8, 0xad);
        assert_eq!(world.shrapnel, board);
        assert_eq!(world.rng, rng);
        assert_eq!(world.cursor, cursor);
    }
}

#[cfg(test)]
mod fire_shell_tests {
    use super::*;

    /// Runs `fire_shell_step` once over the given state and returns whether
    /// a shell was allocated.
    fn fire_with_sound(
        shells: &mut [Shell; SHELL_SLOTS],
        gun_angle: u8,
        exploding_gun_counter: u8,
        rng: &mut u16,
        score: &mut Bcd16,
        sound: &mut [u8; 2],
    ) -> bool {
        let mut world = FireWorld {
            shells,
            gun_angle,
            exploding_gun_counter,
            rng,
            score,
            screen: None,
            sound,
        };
        fire_shell_step(&mut world)
    }

    /// The other tests do not care about the tail, so they fire over an idle
    /// pair — the branch that always arms.
    fn fire(
        shells: &mut [Shell; SHELL_SLOTS],
        gun_angle: u8,
        exploding_gun_counter: u8,
        rng: &mut u16,
        score: &mut Bcd16,
    ) -> bool {
        let mut sound = [0xff, 0x00];
        fire_with_sound(
            shells,
            gun_angle,
            exploding_gun_counter,
            rng,
            score,
            &mut sound,
        )
    }

    /// `$5E69-$5E78`: the tail reads `$6CD5` first and only re-arms over the
    /// idle class (`BMI`, i.e. `>= $80`) or over effect `1` already sounding.
    /// Every other effect survives a shot — firing may not interrupt it.
    #[test]
    fn the_fire_tail_arms_only_idle_or_effect_one() {
        for (entry, armed) in [
            ([0xff, 0x0c], true),  // parked idle
            ([0x80, 0x00], true),  // the whole >= $80 class reads as negative
            ([0x01, 0x07], true),  // effect 1 restarts at step 0
            ([0x00, 0x07], false), // silence is not idle: nothing to re-arm
            ([0x07, 0x02], false), // a para's free-fall crash keeps its sound
            ([0x06, 0x0f], false), // a bomb detonation mid-row keeps its sound
            ([0x08, 0x01], false), // a downed flier keeps its sound
        ] {
            let mut shells = [Shell::default(); SHELL_SLOTS];
            let mut rng = 0x4a4a;
            let mut score = Bcd16::new(0x34, 0x12);
            let mut sound = entry;
            let fired = fire_with_sound(&mut shells, 0x20, 0, &mut rng, &mut score, &mut sound);
            assert!(fired, "the shot itself must still launch");
            assert_eq!(
                sound,
                if armed { [1, 0] } else { entry },
                "entry {entry:02x?}: arm branch"
            );
        }
    }

    /// `$5BEC`/`$5C0E`: the reduce draws on **both** sides of the subtraction, so a
    /// page that held the old digits ends holding the new ones — not their XOR, and
    /// not the old ones still lit.
    #[test]
    fn a_reduction_swaps_the_scoreboard_digits_for_the_new_ones() {
        let score = Bcd16::new(0x34, 0x12);
        let mut page = Screen::new();
        page.score_pass(score);
        let mut pair = score;
        reduce_score_with_screen(&mut page, &mut pair, Bcd16::new(1, 0));
        assert_eq!(pair, Bcd16::new(0x33, 0x12), "a shot costs one BCD unit");
        let mut expected = Screen::new();
        expected.score_pass(pair);
        assert_eq!(
            page.page(),
            expected.page(),
            "the page ends as the new digits, with the old ones erased"
        );
    }

    /// `$5C04 BCS` / `$5C06-$5C0D`: the clamp lands **before** the second draw, so a
    /// borrowed reduce draws a zero scoreboard rather than the negative intermediate.
    #[test]
    fn a_borrowed_reduction_draws_the_clamped_zero() {
        let score = Bcd16::new(0x34, 0x12);
        let mut page = Screen::new();
        page.score_pass(score);
        let mut pair = score;
        reduce_score_with_screen(&mut page, &mut pair, Bcd16::new(0x99, 0x99));
        assert_eq!(pair, Bcd16::ZERO, "the pair clamps");
        let mut expected = Screen::new();
        expected.score_pass(Bcd16::ZERO);
        assert_eq!(
            page.page(),
            expected.page(),
            "a clamped score draws its zero, units column only"
        );
    }

    /// The page is the only thing this entry adds: the pair it leaves is exactly
    /// what the pageless callers compute, so `fire_shell_step` with `screen: None`
    /// and with `screen: Some(..)` cannot drift apart.
    #[test]
    fn the_paged_and_pageless_reductions_agree_on_the_pair() {
        let scores = [
            Bcd16::ZERO,
            Bcd16::new(1, 0),
            Bcd16::new(0x34, 0x12),
            Bcd16::new(0x99, 0x99),
        ];
        let deltas = [Bcd16::ZERO, Bcd16::new(1, 0), Bcd16::new(0x99, 0x99)];
        for score in scores {
            for delta in deltas {
                let mut page = Screen::new();
                let mut paged = score;
                reduce_score_with_screen(&mut page, &mut paged, delta);
                assert_eq!(
                    paged,
                    subtract_score_clamped(score, delta),
                    "${:02X}${:02X} minus ${:02X}${:02X}",
                    score.hi,
                    score.lo,
                    delta.hi,
                    delta.lo
                );
            }
        }
    }

    /// Both early returns sit ahead of the tail (`$5DEA` timer gate, `$5DFD`
    /// no free slot), so a request that launched nothing arms nothing.
    #[test]
    fn a_refused_shot_arms_no_sound() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0;
        let mut score = Bcd16::new(0x34, 0x12);
        let mut sound = [0xff, 0x00];
        assert!(!fire_with_sound(
            &mut shells,
            0x20,
            0x64,
            &mut rng,
            &mut score,
            &mut sound
        ));
        assert_eq!(sound, [0xff, 0x00], "exploding gun: the pair is untouched");

        for shell in shells.iter_mut() {
            shell.active = 1;
        }
        assert!(!fire_with_sound(
            &mut shells,
            0x20,
            0,
            &mut rng,
            &mut score,
            &mut sound
        ));
        assert_eq!(sound, [0xff, 0x00], "no free slot: the pair is untouched");
        assert_eq!(score, Bcd16::new(0x34, 0x12), "... and so is the score");
    }

    #[test]
    fn the_gun_destroy_timer_gates_the_routine() {
        // `$5DEA`: a nonzero `$42E8` returns before any write.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = Shell {
            active: 1,
            ..Shell::default()
        };
        let before = shells;
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(!fire(&mut shells, 0x20, 1, &mut rng, &mut score));
        assert_eq!(shells, before);
        assert_eq!(rng, 0xabcd);
        assert_eq!(score, Bcd16::new(0x34, 0x12));
    }

    /// 【P291】The exact machine-shaped zero-window state — the timer standing
    /// at the reload's post-DEC value `$63` while the gun angle sits at the
    /// explode edge's zero — never reaches the velocity index: the gate
    /// returns first, so the `4..=52` assert below it cannot fire. Remove or
    /// invert the gate and this panics instead of returning false.
    #[test]
    fn the_zero_window_state_never_reaches_the_velocity_index() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(!fire(&mut shells, 0x00, 0x63, &mut rng, &mut score));
        assert_eq!(shells, [Shell::default(); SHELL_SLOTS]);
        assert_eq!(rng, 0xabcd);
        assert_eq!(score, Bcd16::new(0x34, 0x12));
    }

    #[test]
    fn a_full_board_returns_without_writing() {
        // `$5DEF-$5DFD`: no free record — the routine returns without the
        // tail, so the RNG and the score stay untouched.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        for shell in &mut shells {
            *shell = Shell {
                active: 1,
                ..Shell::default()
            };
        }
        let before = shells;
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(!fire(&mut shells, 0x20, 0, &mut rng, &mut score));
        assert_eq!(shells, before);
        assert_eq!(rng, 0xabcd);
        assert_eq!(score, Bcd16::new(0x34, 0x12));
    }

    #[test]
    fn the_first_fire_wakes_the_first_free_slot() {
        // Angle `$20` (muzzle `$14`): x=($7d,$00), y=($9c,$00), the velocity
        // latches from `$60B8[$20*4]`. The garbage lo bytes prove the wake
        // zeroes them.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = Shell {
            active: 0,
            x: Fixed8x8::new(0x11, 0x22),
            y: Fixed8x8::new(0x33, 0x44),
            dx: Fixed8x8::new(0x55, 0x66),
            dy: Fixed8x8::new(0x77, 0x88),
        };
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(fire(&mut shells, 0x20, 0, &mut rng, &mut score));
        assert_eq!(
            shells[0],
            Shell {
                active: 1,
                x: Fixed8x8::new(0x7d, 0x00),
                y: Fixed8x8::new(0x9c, 0x00),
                dx: Fixed8x8::new(0xff, 0xc5),
                dy: Fixed8x8::new(0x00, 0xf9),
            }
        );
        for shell in &shells[1..] {
            assert_eq!(*shell, Shell::default());
        }
        // The three mixes: `$42E4` ^= $7d, `$42E5` ^= $31, then `$42E4`
        // ^= $d0 — 0xABCD rides to 0x9A60.
        assert_eq!(rng, 0x9a60);
        assert_eq!(score, Bcd16::new(0x33, 0x12));
    }

    #[test]
    fn an_occupied_slot_pushes_the_shell_to_the_next_free_one() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = Shell {
            active: 1,
            ..Shell::default()
        };
        let mut rng = 0;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(fire(&mut shells, 0x20, 0, &mut rng, &mut score));
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[1].active, 1);
        assert_eq!(shells[1].x, Fixed8x8::new(0x7d, 0x00));
        assert_eq!(shells[2], Shell::default());
    }

    #[test]
    fn the_score_loses_one_and_clamps_at_zero() {
        // `$5E7B`: `JSR $5BE6` with A=1 — reduce_score(1, 0), clamped.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(fire(&mut shells, 0x20, 0, &mut rng, &mut score));
        assert_eq!(score, Bcd16::new(0x33, 0x12));
        score = Bcd16::ZERO;
        assert!(fire(&mut shells, 0x20, 0, &mut rng, &mut score));
        assert_eq!(score, Bcd16::ZERO);
    }

    #[test]
    fn the_low_angle_boundary_matches_the_tables() {
        // Angle `$04` (muzzle `$02`) — the first contract angle.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(fire(&mut shells, 0x04, 0, &mut rng, &mut score));
        assert_eq!(shells[0].x, Fixed8x8::new(0x8b, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0xa4, 0x00));
        assert_eq!(shells[0].dx, Fixed8x8::new(0x00, 0xfc));
        assert_eq!(shells[0].dy, Fixed8x8::new(0x00, 0x2c));
        assert_eq!(rng, 0x9916);
    }

    #[test]
    fn the_high_angle_boundary_matches_the_tables() {
        // Angle `$34` (muzzle `$22`) — the last contract angle.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        assert!(fire(&mut shells, 0x34, 0, &mut rng, &mut score));
        assert_eq!(shells[0].x, Fixed8x8::new(0x70, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0xa4, 0x00));
        assert_eq!(shells[0].dx, Fixed8x8::new(0xff, 0x04));
        assert_eq!(shells[0].dy, Fixed8x8::new(0x00, 0x2c));
        assert_eq!(rng, 0x99ed);
    }

    #[test]
    fn the_velocity_latches_track_the_delta_table() {
        // The record's dx/dy are the same steered `$60B8[angle*4]` reads
        // update_shells uses, at angles away from the boundaries.
        for (angle, dx, dy) in [
            (10u8, Fixed8x8::new(0x00, 0xde), Fixed8x8::new(0x00, 0x80)),
            (45u8, Fixed8x8::new(0xff, 0x2a), Fixed8x8::new(0x00, 0x8d)),
        ] {
            let mut shells = [Shell::default(); SHELL_SLOTS];
            let mut rng = 0;
            let mut score = Bcd16::ZERO;
            assert!(fire(&mut shells, angle, 0, &mut rng, &mut score));
            assert_eq!(shells[0].dx, dx);
            assert_eq!(shells[0].dy, dy);
        }
    }

    #[test]
    #[should_panic(expected = "outside the 4..=52 contract")]
    fn an_angle_below_the_contract_panics() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0;
        let mut score = Bcd16::ZERO;
        fire(&mut shells, 0x00, 0, &mut rng, &mut score);
    }

    #[test]
    #[should_panic(expected = "outside the 4..=52 contract")]
    fn an_angle_above_the_contract_panics() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0;
        let mut score = Bcd16::ZERO;
        fire(&mut shells, 53, 0, &mut rng, &mut score);
    }

    /// Runs `fire_shell_step` once over a page the caller owns. Everything else
    /// is the shape the pageless `fire` helper uses.
    fn fire_paged(
        shells: &mut [Shell; SHELL_SLOTS],
        gun_angle: u8,
        rng: &mut u16,
        score: &mut Bcd16,
        page: &mut Screen,
    ) -> bool {
        let mut sound = [0xff, 0x00];
        fire_paged_with_sound(shells, gun_angle, rng, score, page, &mut sound)
    }

    fn fire_paged_with_sound(
        shells: &mut [Shell; SHELL_SLOTS],
        gun_angle: u8,
        rng: &mut u16,
        score: &mut Bcd16,
        page: &mut Screen,
        sound: &mut [u8; 2],
    ) -> bool {
        let mut world = FireWorld {
            shells,
            gun_angle,
            exploding_gun_counter: 0,
            rng,
            score,
            screen: Some(page),
            sound,
        };
        fire_shell_step(&mut world)
    }

    /// The scoreboard alone, drawn through the same entry the shot's own
    /// `JSR $5BE6` uses — both the page a shot starts from (the old value, which
    /// `$5BEC` erases) and the baseline the muzzle pixel has to sit on top of
    /// (the new value, which `$5C0E` draws).
    fn digits_only(score: Bcd16) -> Screen {
        let mut page = Screen::new();
        page.score_pass(score);
        page
    }

    /// The page bytes a run left different from `base`, as page offsets.
    fn page_delta(page: &Screen, base: &Screen) -> Vec<usize> {
        page.page()
            .iter()
            .zip(base.page())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(offset, _)| offset)
            .collect()
    }

    /// 【P199b】: a paged launch stamps its three muzzle mixes on the frame axis -
    /// three consecutive `MuzzleMix` arrivals, detail 0/1/2, each carrying the word
    /// its own `STA` left behind (low, high, low), sitting behind **zero** page
    /// stores because the flash byte is the leg's first page write. The pageless
    /// fold stamps nothing: the stamp is only reachable where the page is.
    #[test]
    fn a_paged_launch_stamps_the_three_muzzle_mixes() {
        let angle = 0x20u8;
        let muzzle = usize::from(SHELL_MUZZLE_ANGLE_TABLE[usize::from(angle)]);
        let x_hi = u16::from(SHELL_MUZZLE_X_TABLE[muzzle]);
        let y_hi = SHELL_MUZZLE_Y_TABLE[muzzle];
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        let mut page = digits_only(score);
        page.arm_page_change_log();
        // Open the frame window with the same close-anchor-begin door the real frame
        // body uses, or the zero asserted below is a tautology: the store counter
        // only ticks inside an anchored window. (The mutation run caught exactly
        // this - a stamp moved past the flash kept this witness green while the
        // ride went red.)
        page.close_net_window();
        page.anchor_net();
        page.begin_frame();
        assert!(fire_paged(
            &mut shells,
            angle,
            &mut rng,
            &mut score,
            &mut page
        ));
        let window = page.rng_arrivals();
        let mixes: Vec<_> = window
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::MuzzleMix)
            .collect();
        assert_eq!(mixes.len(), 3, "one launch runs exactly three mixes");
        let mut word = 0xabcdu16;
        for (detail, mixed) in mixes.iter().enumerate() {
            word ^= match detail {
                0 => x_hi,
                1 => u16::from(SHELL_MUZZLE_SCREEN_HI_TABLE[y_hi as usize]) << 8,
                _ => u16::from(SHELL_MUZZLE_SCREEN_LO_TABLE[y_hi as usize]),
            };
            assert_eq!(u8::try_from(detail).unwrap(), mixed.detail);
            assert_eq!(word, mixed.rng_after, "mix {detail} stamped the wrong word");
            assert_eq!(
                mixed.stores_before, 0,
                "mix {detail} was placed after {} page stores; the flash is this leg's \
                 first write",
                mixed.stores_before
            );
        }
        assert_eq!(rng, word, "the chain ends at the routine's exit word");
        // No other writer's stamp may slip between the three: the leg runs the
        // mixes as one batch, so the whole frame window is these three records.
        let stream: Vec<_> = window.arrivals().iter().map(|a| a.writer).collect();
        assert_eq!(
            stream,
            vec![
                RngWriter::MuzzleMix,
                RngWriter::MuzzleMix,
                RngWriter::MuzzleMix
            ],
            "another writer's stamp slipped between the muzzle mixes"
        );
    }

    /// `$5E5B-$5E67`: the muzzle flash is **one** byte and **one** bit — `LDY
    /// $4EDE,X` / `LDA $4FF6,X` / `EOR ($76),Y` / `STA ($76),Y`. Everything the
    /// shot touched on the page besides that byte has to be the scoreboard the
    /// same routine drew at `$5BEC`/`$5C0E`, so the delta over a digits-only page
    /// is exactly one offset, and the value there is the digit byte with the
    /// muzzle's own bit flipped.
    #[test]
    fn the_muzzle_flash_lights_exactly_one_pixel() {
        let angle = 0x20u8;
        let muzzle = usize::from(SHELL_MUZZLE_ANGLE_TABLE[usize::from(angle)]);
        let x_hi = u16::from(SHELL_MUZZLE_X_TABLE[muzzle]);
        let y_hi = SHELL_MUZZLE_Y_TABLE[muzzle];
        let mut shells = [Shell::default(); SHELL_SLOTS];
        let mut rng = 0xabcd;
        let mut score = Bcd16::new(0x34, 0x12);
        // The machine's starting point: the scoreboard the old value left on the
        // page, so `$5BEC`'s first pass is a real erase and not a second draw.
        let mut page = digits_only(score);
        assert!(fire_paged(
            &mut shells,
            angle,
            &mut rng,
            &mut score,
            &mut page
        ));
        let addr = Screen::pixel_addr(y_hi, x_hi);
        let mask = x_pixel_mask(x_hi);
        let base = digits_only(score);
        assert_eq!(
            page_delta(&page, &base),
            vec![usize::from(
                addr.wrapping_sub(crate::screen::HIRES_PAGE_BASE)
            )],
            "angle {angle:#04x}: the muzzle line/column is the only page byte the flash can reach"
        );
        assert_eq!(
            page.byte_at(addr),
            base.byte_at(addr) ^ mask,
            "the flash XORs the muzzle bit into whatever the scoreboard drew there"
        );
        assert!(
            page.probe_pixel(y_hi, x_hi),
            "and the pixel reads lit afterwards"
        );
    }

    /// The flash shares the drawer's merge, so it is a parity draw: the same
    /// muzzle twice returns the page to what it was, and the contact answer the
    /// primitive returns flips in step (`false` on a dark page, `true` the second
    /// time because the page was lit under the pixel before the draw).
    #[test]
    fn the_muzzle_flash_is_a_parity_draw() {
        let angle = 0x20u8;
        let muzzle = usize::from(SHELL_MUZZLE_ANGLE_TABLE[usize::from(angle)]);
        let x_hi = SHELL_MUZZLE_X_TABLE[muzzle];
        let y_hi = SHELL_MUZZLE_Y_TABLE[muzzle];
        let mut page = Screen::new();
        assert!(
            !muzzle_flash_pass(&mut page, x_hi, y_hi),
            "a dark muzzle pixel reports no contact before the draw"
        );
        assert!(
            muzzle_flash_pass(&mut page, x_hi, y_hi),
            "the same muzzle a second time is drawing onto a lit pixel"
        );
        assert_eq!(
            page.page(),
            Screen::new().page(),
            "XORed twice, the page is exactly what it was"
        );
    }

    /// The page is the only thing `screen` adds: over the whole contract angle
    /// range, the records, the RNG word, the score pair and the sound pair a
    /// paged run leaves are byte-identical to a pageless one, and the page itself
    /// carries the digits plus exactly the muzzle byte. That is what lets the
    /// frame model hand a page to `fire_shell_step` without any state consequence.
    #[test]
    fn a_page_changes_no_fire_state_at_all() {
        for angle in [4u8, 10, 0x20, 0x2c, 52] {
            let muzzle = usize::from(SHELL_MUZZLE_ANGLE_TABLE[usize::from(angle)]);
            let x_hi = u16::from(SHELL_MUZZLE_X_TABLE[muzzle]);
            let y_hi = SHELL_MUZZLE_Y_TABLE[muzzle];
            let mut bare_shells = [Shell::default(); SHELL_SLOTS];
            let mut bare_rng = 0x9a7c;
            let mut bare_score = Bcd16::new(0x34, 0x12);
            let mut bare_sound = [0xff, 0x00];
            let bare = fire_with_sound(
                &mut bare_shells,
                angle,
                0,
                &mut bare_rng,
                &mut bare_score,
                &mut bare_sound,
            );
            let mut paged_shells = [Shell::default(); SHELL_SLOTS];
            let mut paged_rng = 0x9a7c;
            let mut paged_score = Bcd16::new(0x34, 0x12);
            let mut paged_sound = [0xff, 0x00];
            let mut page = digits_only(paged_score);
            let paged = fire_paged_with_sound(
                &mut paged_shells,
                angle,
                &mut paged_rng,
                &mut paged_score,
                &mut page,
                &mut paged_sound,
            );
            assert_eq!(bare, paged, "angle {angle:#04x}: fired flag");
            assert_eq!(bare_shells, paged_shells, "angle {angle:#04x}: records");
            assert_eq!(bare_rng, paged_rng, "angle {angle:#04x}: RNG word");
            assert_eq!(bare_score, paged_score, "angle {angle:#04x}: score pair");
            assert_eq!(bare_sound, paged_sound, "angle {angle:#04x}: sound pair");
            let base = digits_only(paged_score);
            assert_eq!(
                page_delta(&page, &base),
                vec![usize::from(
                    Screen::pixel_addr(y_hi, x_hi).wrapping_sub(crate::screen::HIRES_PAGE_BASE)
                )],
                "angle {angle:#04x}: page footprint"
            );
        }
    }
}

#[cfg(test)]
mod gun_timer_tests {
    use super::*;

    /// Runs `gun_timer_step` once over the given state, holding the page.
    ///
    /// One argument per [`GunTimerWorld`] field, which is why the count is high:
    /// folding them into a fixture struct would hide exactly the field the cases
    /// below are about (`gun_base_drawn`).
    #[allow(clippy::too_many_arguments)]
    fn step_flag(
        gun_base_drawn: &mut bool,
        counter: &mut u8,
        angle: &mut u8,
        old: &mut u8,
        shrapnel: &mut [Shrapnel; SHRAPNEL_SLOTS],
        cursor: &mut u8,
        rng: &mut u16,
        screen: Option<&mut Screen>,
    ) -> GunTimerOutcome {
        gun_timer_step(&mut GunTimerWorld {
            exploding_gun_counter: counter,
            current_gun_angle: angle,
            old_gun_angle: old,
            screen,
            shrapnel,
            shrapnel_cursor: cursor,
            rng,
            gun_base_drawn,
        })
    }

    /// The pageless shape these cases ask about. `$6C5B` is RAM the tail writes
    /// even with no page, so the flag lives in a byte the caller throws away —
    /// not in a claim that the store did not happen. Cases that care about the
    /// pedestal or about two explosions in one run go through [`step_flag`].
    fn step(
        counter: &mut u8,
        angle: &mut u8,
        old: &mut u8,
        shrapnel: &mut [Shrapnel; SHRAPNEL_SLOTS],
        cursor: &mut u8,
        rng: &mut u16,
    ) -> GunTimerOutcome {
        let mut gun_base_drawn = false;
        step_flag(
            &mut gun_base_drawn,
            counter,
            angle,
            old,
            shrapnel,
            cursor,
            rng,
            None,
        )
    }

    #[test]
    fn a_zero_timer_jumps_back_without_writing() {
        // `$41E8-$41ED`: the BNE not taken — JMP MAIN, no DEC, no spawn.
        let mut counter = 0;
        let mut angle = 0x20;
        let mut old = 0x20;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut cursor = 5;
        let mut rng = 0xabcd;
        assert_eq!(
            step(
                &mut counter,
                &mut angle,
                &mut old,
                &mut shrapnel,
                &mut cursor,
                &mut rng
            ),
            GunTimerOutcome::Continued
        );
        assert_eq!(counter, 0);
        assert_eq!(angle, 0x20);
        assert_eq!(old, 0x20);
        assert_eq!(shrapnel, [Shrapnel::default(); SHRAPNEL_SLOTS]);
        assert_eq!(cursor, 5);
        assert_eq!(rng, 0xabcd);
    }

    #[test]
    fn a_live_timer_steps_down() {
        // `$41FC`: the plain DEC — no explode edge, no other write.
        let mut counter = 0x05;
        let mut angle = 0x20;
        let mut old = 0x20;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut cursor = 5;
        let mut rng = 0xabcd;
        assert_eq!(
            step(
                &mut counter,
                &mut angle,
                &mut old,
                &mut shrapnel,
                &mut cursor,
                &mut rng
            ),
            GunTimerOutcome::Continued
        );
        assert_eq!(counter, 0x04);
        assert_eq!(angle, 0x20);
        assert_eq!(old, 0x20);
        assert_eq!(shrapnel, [Shrapnel::default(); SHRAPNEL_SLOTS]);
        assert_eq!(cursor, 5);
        assert_eq!(rng, 0xabcd);
    }

    #[test]
    fn the_reloaded_timer_decays_like_any_other_value() {
        // `$64` → `$63`: the frame after the reload steps down like any
        // other — the `$FF` edge is the only one that explodes.
        let mut counter = 0x64;
        let mut angle = 0x20;
        let mut old = 0x20;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut cursor = 0;
        let mut rng = 0xabcd;
        assert_eq!(
            step(
                &mut counter,
                &mut angle,
                &mut old,
                &mut shrapnel,
                &mut cursor,
                &mut rng
            ),
            GunTimerOutcome::Continued
        );
        assert_eq!(counter, 0x63);
        assert_eq!(old, 0x20);
    }

    #[test]
    fn the_ff_edge_explodes_once_and_reloads() {
        // `$41F0` CMP #$FF: the angle goes to zero, the burst spawns, the
        // timer reloads `$64` — then the DEC lands on `$63`, so the frame
        // continues.
        let mut counter = 0xff;
        let mut angle = 0x20;
        let mut old = 0x20;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut cursor = 0;
        let mut rng = 0xabcd;
        assert_eq!(
            step(
                &mut counter,
                &mut angle,
                &mut old,
                &mut shrapnel,
                &mut cursor,
                &mut rng
            ),
            GunTimerOutcome::Continued
        );
        assert_eq!(angle, 0);
        // `$6C0B`: the explode edge's redraw_gun latch lands on zero.
        assert_eq!(old, 0);
        assert_eq!(counter, 0x63);
        assert!(shrapnel.iter().any(|fragment| fragment.status != 0));
        assert_ne!(rng, 0xabcd);
    }

    #[test]
    fn the_explosion_spawn_matches_a_direct_add_shrapnel_call() {
        // Pins the spawn map: the machine's six pushed bytes are
        // kind `$04`, row `$A4`, col_lo `$02`, col_hi `$12`, velocity bias
        // `$00`/`$FC` — a direct call with those bytes must land the same
        // board, cursor and RNG.
        let spawn = ShrapnelSpawn {
            kind: 0x04,
            row: 0xa4,
            col_lo: 0x02,
            col_hi: 0x12,
            x_velocity_bias_raw: 0x00,
            y_velocity_bias_raw: 0xfc,
        };
        let mut expected = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let result = add_shrapnel(&mut expected, 0xabcd, 0, &spawn);

        let mut counter = 0xff;
        let mut angle = 0x20;
        let mut old = 0x20;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut cursor = 0;
        let mut rng = 0xabcd;
        step(
            &mut counter,
            &mut angle,
            &mut old,
            &mut shrapnel,
            &mut cursor,
            &mut rng,
        );

        assert_eq!(shrapnel, expected);
        assert_eq!(cursor, result.last_slot);
        assert_eq!(rng, result.rng);
        assert_eq!(old, 0);
    }

    #[test]
    fn the_last_tick_returns_restart() {
        // `$01`: not the explode edge — the DEC hits zero and the machine
        // would leave for warm init. The angle, the board and the RNG stay.
        let mut counter = 1;
        let mut angle = 0x20;
        let mut old = 0x20;
        let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut cursor = 3;
        let mut rng = 0xabcd;
        assert_eq!(
            step(
                &mut counter,
                &mut angle,
                &mut old,
                &mut shrapnel,
                &mut cursor,
                &mut rng
            ),
            GunTimerOutcome::Restart
        );
        assert_eq!(counter, 0);
        assert_eq!(angle, 0x20);
        // No explode edge — the latch does not run, the old angle stays.
        assert_eq!(old, 0x20);
        assert_eq!(shrapnel, [Shrapnel::default(); SHRAPNEL_SLOTS]);
        assert_eq!(cursor, 3);
        assert_eq!(rng, 0xabcd);
    }
}

#[cfg(test)]
mod shell_tests {
    use super::*;

    fn shell(active: u8, x: (u8, u8), y: (u8, u8), dx: (u8, u8), dy: (u8, u8)) -> Shell {
        Shell {
            active,
            x: Fixed8x8::new(x.0, x.1),
            y: Fixed8x8::new(y.0, y.1),
            dx: Fixed8x8::new(dx.0, dx.1),
            dy: Fixed8x8::new(dy.0, dy.1),
        }
    }

    #[test]
    fn inactive_shells_are_left_alone() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(0, (0x10, 0x80), (0x30, 0x40), (0x00, 0xfe), (0x00, 0x02));
        let before = shells;
        update_shells(&mut shells, 0, 28);
        assert_eq!(shells, before);
    }

    #[test]
    fn a_stored_vector_runs_the_twelve_step_budget() {
        // dx=2/step, dy=1/step from (0x1000, 0x3000): twelve steps end at
        // (0x1018, 0x2FF4) — the y_lo subtraction borrows out of y_hi.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x02), (0x00, 0x01));
        update_shells(&mut shells, 0, 4);
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x18));
        assert_eq!(shells[0].y, Fixed8x8::new(0x2f, 0xf4));
    }

    #[test]
    fn the_lo_carry_enters_the_high_byte() {
        // Twelve steps of dx=255 from (0x1080, 0x3000): 0x1080 + 0xBF4.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x80), (0x30, 0x00), (0x00, 0xff), (0x00, 0x00));
        update_shells(&mut shells, 0, 4);
        assert_eq!(shells[0].x, Fixed8x8::new(0x1c, 0x74));
        assert_eq!(shells[0].y, Fixed8x8::new(0x30, 0x00));
    }

    #[test]
    fn wrapping_x_below_one_pixel_retires_the_shell() {
        // x = 0xFF40 + 0x0100 wraps to 0x0040: the new x_hi is zero, so the
        // shell retires and the record keeps its pre-motion position.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0xff, 0x40), (0x30, 0x00), (0x01, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 0, 4);
        assert_eq!(shells[0].active, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0xff, 0x40));
        assert_eq!(shells[0].y, Fixed8x8::new(0x30, 0x00));
    }

    #[test]
    fn leaving_the_top_of_the_field_retires_the_shell() {
        // y = 0 minus dy 1 wraps to 0xFFFF: the new y_hi ($FF) is >= $BE,
        // so the shell retires on the first step with its record untouched.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x00, 0x00), (0x00, 0x00), (0x00, 0x01));
        update_shells(&mut shells, 0, 4);
        assert_eq!(shells[0].active, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x00, 0x00));
    }

    #[test]
    fn the_zero_vector_survives_the_whole_budget() {
        // dx=dy=0 never trips either retirement test, so the shell runs all
        // twelve steps and the write-back leaves the record unchanged.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 0, 4);
        assert_eq!(
            shells[0],
            shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00))
        );
    }

    #[test]
    fn the_y_boundary_is_exclusive_at_be() {
        // y_hi $BD survives the full budget; y_hi $BE retires on step one.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0xbd, 0x00), (0x00, 0x00), (0x00, 0x00));
        shells[1] = shell(1, (0x10, 0x00), (0xbe, 0x00), (0x00, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 0, 4);
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[0].y, Fixed8x8::new(0xbd, 0x00));
        assert_eq!(shells[1].active, 0);
        assert_eq!(shells[1].y, Fixed8x8::new(0xbe, 0x00));
    }

    #[test]
    fn the_steered_velocity_ignores_the_stored_vector() {
        // Angle 28 is straight up (dy=256, dx=0): eight steps take y from
        // 0x3000 to 0x2800 and leave x alone, even though the record stores
        // a rightward vector.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x01, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 1, 28);
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x28, 0x00));
        assert_eq!(shells[0].dx, Fixed8x8::new(0x01, 0x00));
    }

    #[test]
    fn the_steered_fan_moves_diagonally() {
        // Angle 4: dy=44, dx=252 per step; eight steps add 0x7E0 to x and
        // subtract 0x160 from y.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 1, 4);
        assert_eq!(shells[0].x, Fixed8x8::new(0x17, 0xe0));
        assert_eq!(shells[0].y, Fixed8x8::new(0x2e, 0xa0));
    }

    #[test]
    fn two_shells_advance_independently() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x02), (0x00, 0x01));
        shells[SHELL_SLOTS - 1] = shell(1, (0x20, 0x00), (0x40, 0x00), (0x00, 0x01), (0x00, 0x00));
        update_shells(&mut shells, 0, 4);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x18));
        assert_eq!(shells[0].y, Fixed8x8::new(0x2f, 0xf4));
        assert_eq!(shells[SHELL_SLOTS - 1].x, Fixed8x8::new(0x20, 0x0c));
        assert_eq!(shells[SHELL_SLOTS - 1].y, Fixed8x8::new(0x40, 0x00));
        for (slot, shell) in shells.iter().enumerate().skip(1).take(SHELL_SLOTS - 2) {
            assert_eq!(*shell, Shell::default(), "slot {slot} untouched");
        }
    }

    #[test]
    #[should_panic(expected = "outside the 0..=52 contract")]
    fn a_gun_angle_outside_the_contract_panics() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 1, 53);
    }

    #[test]
    fn a_zero_angle_freezes_a_steerable_shell() {
        // 【P291】The first post-explode frame: explode_gun zeroed the angle
        // on the previous frame's `$FF` edge, and this frame's `do_updates`
        // reads the all-zero table entry 0 before the gate-free tracking step
        // lifts the angle back — the steered shell keeps its position for
        // that one frame without moving, and stays active. The angle is zero
        // for exactly this frame, not the whole countdown
        // (`the_zero_window_after_an_explosion_is_a_single_frame` pins it).
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x02), (0x00, 0x01));
        update_shells(&mut shells, 1, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x30, 0x00));
        assert_eq!(shells[0].active, 1);
    }

    #[test]
    #[should_panic(expected = "outside the 0..=1 contract")]
    fn a_steerable_flag_outside_the_contract_panics() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 2, 28);
    }
}

#[cfg(test)]
mod shell_collision_tests {
    use super::*;

    fn shell(active: u8, x: (u8, u8), y: (u8, u8), dx: (u8, u8), dy: (u8, u8)) -> Shell {
        Shell {
            active,
            x: Fixed8x8::new(x.0, x.1),
            y: Fixed8x8::new(y.0, y.1),
            dx: Fixed8x8::new(dx.0, dx.1),
            dy: Fixed8x8::new(dy.0, dy.1),
        }
    }

    fn para(old_status: u8, x: u8, old_y: u8) -> Para {
        Para {
            status: old_status,
            old_status,
            x,
            y: old_y,
            old_y,
        }
    }

    fn bomb(old_status: u8, old_x_lo: u8, old_x_hi: u8, old_y: u8) -> Bomb {
        Bomb {
            old_status,
            old_x_lo,
            old_x_hi,
            old_y,
            status: old_status,
            x_lo: old_x_lo,
            x_hi: old_x_hi,
            y: old_y,
            ..Bomb::default()
        }
    }

    fn flier(old_status: u8, old_y: u8, old_x_column: u8, status: u8) -> Flier {
        Flier {
            old_status,
            old_y,
            old_x_column,
            old_x_pixel: old_x_column % 7,
            status,
            ..Flier::default()
        }
    }

    /// The rising shell every case starts from: slot 0 at (0x10, 0x30)
    /// with the stored vector dx=0 / dy=$0100 (one row per step) — step k
    /// ends at x_hi 16, y_hi 0x30 - k. The screen column is 3 and the
    /// pixel mask bit 4 (`xc_to_byte[16]` = 3, `xc_to_pixel[16]` = 4).
    fn rising_shell() -> Shell {
        shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x01, 0x00))
    }

    /// Slot 0 carries the shell, the other seven stay empty.
    fn slot0(sh: Shell) -> [Shell; SHELL_SLOTS] {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = sh;
        shells
    }

    #[allow(clippy::too_many_arguments)]
    fn run_case(
        shells: &mut [Shell; SHELL_SLOTS],
        steerable: u8,
        gun_angle: u8,
        paras: &mut [Para; PARA_SLOTS],
        bombs: &mut [Bomb; BOMB_SLOTS],
        fliers: &mut [Flier; FLIER_SLOTS],
        bitmaps: &[[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS],
        probe: impl Fn(u8, u8) -> bool,
    ) {
        update_shells_with_collisions(
            shells,
            steerable,
            gun_angle,
            &mut ShellCollisionWorld {
                paras,
                bombs,
                fliers,
                flier_bitmaps: bitmaps,
            },
            probe,
        );
    }

    /// The para/bomb/flier trio that all clash at step 4 (y $2c): the para
    /// at column 3, old_y $2a (dy 2 — chute row), the bomb at column 3,
    /// old_y $2b (dy 1 — sprite row 2 clashes with mask bit 4), the flier
    /// at column 3 (xdiff 0), old_y $2a (dy 2 — window offset 8). The
    /// columns are HIRES byte columns (`xc_to_byte[16]` = 3), the unit the
    /// `$68A6` subtraction works in.
    fn trio_at_step_four() -> ([Para; PARA_SLOTS], [Bomb; BOMB_SLOTS], [Flier; FLIER_SLOTS]) {
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x2a);
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 0, 3, 0x2b);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x2a, 3, 4);
        (paras, bombs, fliers)
    }

    fn hot_bitmaps() -> [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS] {
        [[4u8; FLIER_SUB_IMAGE]; FLIER_SLOTS]
    }

    fn dark_bitmaps() -> [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS] {
        [[0u8; FLIER_SUB_IMAGE]; FLIER_SLOTS]
    }

    /// 【P291】`shell_frame` carries the contract guards of the four public
    /// `_with_*` entries — the pageless [`update_shells`] repeats them at its
    /// own head. A hand-crafted angle above the table panics here even though
    /// the machine-shaped state space cannot present one (the write-site
    /// induction lives at the assert); the witness pins the entry's guard.
    #[test]
    #[should_panic(expected = "outside the 0..=52 contract")]
    fn the_collision_entry_refuses_an_out_of_contract_gun_angle() {
        let mut shells = slot0(Shell {
            active: 1,
            ..Shell::default()
        });
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        update_shells_with_collisions(
            &mut shells,
            1,
            53,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &dark_bitmaps(),
            },
            |_x, _y| false,
        );
    }

    #[test]
    fn a_dark_probe_reduces_to_the_motion_slice() {
        // The anti-drift invariant: with the probe never lit, the full
        // composition must equal the motion slice even with every target
        // armed inside a window.
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = rising_shell();
        shells[3] = shell(1, (0x20, 0x00), (0x40, 0x00), (0x00, 0x01), (0x00, 0x00));
        let mut motion = shells;
        update_shells(&mut motion, 0, 0);
        let (mut paras, mut bombs, mut fliers) = trio_at_step_four();
        let mut collision = shells;
        run_case(
            &mut collision,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &hot_bitmaps(),
            |_, _| false,
        );
        assert_eq!(collision, motion);
        assert_eq!(paras[0].status, 1);
        assert_eq!(bombs[0].status, 1);
        assert_eq!(fliers[0].status, 4);
    }

    #[test]
    fn a_lit_probe_without_a_target_passes_through() {
        // The probe runs and misses at step 4: the budget continues and
        // the record takes the final position.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x24, 0x00));
    }

    #[test]
    fn a_lit_probe_with_all_three_targets_retires_the_para_first() {
        // `$5F7A`-`$5F91` order: the para clashes first (chute row, dy 2),
        // the shell retires at the pre-motion position and the bomb/flier
        // tests never run.
        let mut shells = slot0(rising_shell());
        let (mut paras, mut bombs, mut fliers) = trio_at_step_four();
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &hot_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x30, 0x00));
        assert_eq!(paras[0].status, 0xff);
        assert_eq!(paras[0].old_status, 1);
        assert_eq!(bombs[0].status, 1);
        assert_eq!(fliers[0].status, 4);
    }

    /// P72b: the same fixture through the **page** entry. The closure form asks
    /// the caller "is this pixel lit?"; [`update_shells_with_screen`] asks only
    /// "which page?" — so this test's whole job is that the page answers the
    /// first question the way the machine does, including which argument is x.
    /// The witness is equality with the closure form on the same records, which
    /// the chain tests then pin against the real 6502 run.
    #[test]
    fn the_page_entry_reproduces_the_resolved_probe() {
        // Light pixel (row $2c, x 16) the only way the domain knows: the
        // drawer's XOR merge at the address the domain computes itself.
        let mut screen = Screen::new();
        let addr = Screen::pixel_addr(0x2c, 16);
        let mask = crate::rules::x_pixel_mask(16);
        assert!(
            !screen.xor_draw(addr, &[mask]),
            "a dark page under a sprite is not contact"
        );
        assert!(screen.probe_pixel(0x2c, 16), "the merge lit the pixel");

        // Page entry.
        let mut shells = slot0(rising_shell());
        let (mut paras, mut bombs, mut fliers) = trio_at_step_four();
        let bitmaps = hot_bitmaps();
        update_shells_with_screen(
            &mut shells,
            0,
            0,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &bitmaps,
            },
            &screen,
        );
        assert_eq!(shells[0].active, 0, "the page alone opened the gate");
        assert_eq!(
            shells[0].y,
            Fixed8x8::new(0x30, 0x00),
            "retired where it was"
        );
        assert_eq!(paras[0].status, 0xff, "chute stripped, para survives");
        assert_eq!(bombs[0].status, 1, "the bomb leg never ran");
        assert_eq!(fliers[0].status, 4, "the flier leg never ran");

        // Closure entry on identical records: same answer out.
        let mut expected_shells = slot0(rising_shell());
        let (mut exp_paras, mut exp_bombs, mut exp_fliers) = trio_at_step_four();
        run_case(
            &mut expected_shells,
            0,
            0,
            &mut exp_paras,
            &mut exp_bombs,
            &mut exp_fliers,
            &bitmaps,
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(
            shells, expected_shells,
            "page entry == resolved probe entry"
        );
        assert_eq!(paras, exp_paras, "para records agree");
        assert_eq!(bombs, exp_bombs, "bomb records agree");
        assert_eq!(fliers, exp_fliers, "flier records agree");
    }

    #[test]
    fn a_para_column_gate_miss_falls_through_to_the_bomb() {
        // The para sits in column 5, the shell flies column 3: the `$6026`
        // column gate misses, the bomb clashes, the flier stays behind.
        let mut shells = slot0(rising_shell());
        let (mut paras, mut bombs, mut fliers) = trio_at_step_four();
        paras[0].x = 5;
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &hot_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(paras[0].status, 1);
        assert_eq!(bombs[0].status, 0);
        assert_eq!(fliers[0].status, 4);
    }

    #[test]
    fn a_bomb_gate_miss_falls_through_to_the_first_flier_slot() {
        // Both gated families stay untouched; the flier scan stops at its
        // first hit slot — slot 1 keeps its status.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x2a, 3, 4);
        fliers[1] = flier(4, 0x2a, 3, 4);
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &hot_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(fliers[0].status, 0);
        assert_eq!(fliers[1].status, 4);
    }

    #[test]
    fn the_chute_row_strips_the_chute_and_the_body_row_kills() {
        // Chute row (dy 2): `$6094` writes $FF — free fall, no chute.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x2a);
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(paras[0].status, 0xff);

        // Body row (dy 5, $3e & bit 4): `$609b` kills the record.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x27);
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(paras[0].status, 0);
    }

    #[test]
    fn a_free_falling_para_is_not_hit_on_the_chute_rows() {
        // old_status $FF (free fall): the routine requires dy >= 4, so a
        // shell two rows below the para's top passes the gate and the
        // shell flies on.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0xff, 3, 0x2a);
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && y == 0x2c,
        );
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[0].y, Fixed8x8::new(0x24, 0x00));
        assert_eq!(paras[0].status, 0xff);
    }

    #[test]
    fn the_eight_step_budget_never_reaches_a_late_probe() {
        // Steered angle 28 flies straight up at $0100/step: eight steps end
        // at y $28, one row short of the lit pixel at $27 (step 9's row).
        // The para behind it stays untouched and the shell writes back.
        let mut shells = slot0(shell(
            1,
            (0x10, 0x00),
            (0x30, 0x00),
            (0x00, 0x00),
            (0x00, 0x00),
        ));
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x25);
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut shells,
            1,
            28,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && y == 0x27,
        );
        assert_eq!(shells[0].active, 1);
        assert_eq!(shells[0].y, Fixed8x8::new(0x28, 0x00));
        assert_eq!(paras[0].status, 1);

        // The stored budget (12 steps) reaches row $27: the para (dy 2)
        // strips and the shell retires at step 9.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x25);
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && y == 0x27,
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x30, 0x00));
        assert_eq!(paras[0].status, 0xff);
    }

    #[test]
    fn the_window_is_re_evaluated_at_every_lit_step() {
        // Lit at steps 4 and 8: at step 4 the para's dy is 12 (outside the
        // window), at step 8 it is 8 — a body row ($14 & bit 4) — and the
        // shell retires there.
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x20);
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut shells,
            0,
            0,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &dark_bitmaps(),
            |x, y| x == 16 && (y == 0x2c || y == 0x28),
        );
        assert_eq!(shells[0].active, 0);
        assert_eq!(shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(shells[0].y, Fixed8x8::new(0x30, 0x00));
        assert_eq!(paras[0].status, 0);
    }

    /// The page bytes a frame changed, as offsets into the page.
    fn paint_offsets(page: &Screen, base: &Screen) -> Vec<usize> {
        let mut out: Vec<usize> = page
            .page()
            .iter()
            .zip(base.page())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(offset, _)| offset)
            .collect();
        out.sort_unstable();
        out
    }

    fn page_offsets(addr: u16) -> usize {
        usize::from(addr.wrapping_sub(crate::screen::HIRES_PAGE_BASE))
    }

    #[allow(clippy::too_many_arguments)]
    fn run_page_case(
        shells: &mut [Shell; SHELL_SLOTS],
        steerable: u8,
        gun_angle: u8,
        paras: &mut [Para; PARA_SLOTS],
        bombs: &mut [Bomb; BOMB_SLOTS],
        fliers: &mut [Flier; FLIER_SLOTS],
        bitmaps: &[[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS],
        page: &mut Screen,
    ) {
        update_shells_with_page(
            shells,
            steerable,
            gun_angle,
            &mut ShellCollisionWorld {
                paras,
                bombs,
                fliers,
                flier_bitmaps: bitmaps,
            },
            page,
        );
    }

    /// `$5ECA`/`$5F9B` on their own: one byte, one bit — `LDY $4EDE,X` /
    /// `LDA $4FF6,X` / `EOR ($76),Y` / `STA ($76),Y`, the same merge as the
    /// muzzle flash because it is the same four instructions.
    #[test]
    fn the_shell_pixel_pass_toggles_exactly_one_pixel() {
        let mut page = Screen::new();
        // One pixel per HIRES byte, so Screen::xor_draw's whole-byte contact
        // answer means the pixel this pass is drawing and nothing else.
        for (x_hi, y_hi) in [(0x10u8, 0x30u8), (0x10, 0x31), (0x06, 0x2f), (0x40, 0x04)] {
            let base = Screen::from_page(page.page()).expect("a page copies into a page");
            let was_lit = shell_pixel_pass(&mut page, x_hi, y_hi);
            let addr = Screen::pixel_addr(y_hi, u16::from(x_hi));
            assert!(
                !was_lit,
                "(${y_hi:02X},{x_hi:02X}): the pass reported a lit page"
            );
            assert_eq!(
                paint_offsets(&page, &base),
                vec![page_offsets(addr)],
                "(${y_hi:02X},{x_hi:02X}): the pass reached past its own byte"
            );
            assert_eq!(
                page.byte_at(addr),
                x_pixel_mask(u16::from(x_hi)),
                "(${y_hi:02X},{x_hi:02X}): not the bit the x table gives that pixel"
            );
        }
    }

    /// The erase is an XOR, so on a dark page it **lights** the entry pixel — and
    /// a shell retired on its first step never gets the `$5F9B` draw that would
    /// have paired with it. `$5FBB` writes the record only, so the pixel stays.
    #[test]
    fn a_retired_shell_still_leaves_its_entry_pixel_toggled() {
        // The boundary is checked after the step, so a stored dy of zero is what
        // holds the record at $BE long enough to retire there.
        let mut shells = slot0(shell(1, (0x10, 0x00), (0xbe, 0x00), (0, 0), (0, 0)));
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let bitmaps = dark_bitmaps();
        let mut page = Screen::new();
        run_page_case(
            &mut shells,
            0,
            4,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &bitmaps,
            &mut page,
        );
        assert_eq!(shells[0].active, 0, "y_hi $BE retires on the first step");
        assert_eq!(
            paint_offsets(&page, &Screen::new()),
            vec![page_offsets(Screen::pixel_addr(0xbe, 0x10))],
            "the entry pass ran; the exit pass is past the break"
        );
    }

    /// A survivor's frame is **two** XORs and nothing else. The probe only reads,
    /// so with an empty board the whole page consequence of `$5EAC` is the entry
    /// pixel and the exit pixel — and the exit pixel is the latch position the
    /// `$5FA2` write-back stores, not the last cell the loop probed.
    #[test]
    fn a_surviving_shell_frame_paints_its_entry_and_exit_pixels_only() {
        let mut shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let bitmaps = dark_bitmaps();
        let mut page = Screen::new();
        run_page_case(
            &mut shells,
            0,
            4,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &bitmaps,
            &mut page,
        );
        assert_eq!(shells[0].y, Fixed8x8::new(0x24, 0x00), "twelve rows up");
        assert_eq!(
            paint_offsets(&page, &Screen::new()),
            {
                let mut want = vec![
                    page_offsets(Screen::pixel_addr(0x30, 0x10)),
                    page_offsets(Screen::pixel_addr(0x24, 0x10)),
                ];
                want.sort_unstable();
                want
            },
            "one entry pixel, one exit pixel, nothing else"
        );
    }

    /// P77's reason for existing. A shell whose vector moves it no whole pixel
    /// never leaves its own byte: `$5ECA` toggles the very cell every step then
    /// probes, so on a dark page the **erase is what opens the gate**. Feed the
    /// same frame an entry-time page from outside and the gate never opens — the
    /// two feeds disagree about whether the para keeps its chute, which is the
    /// staleness P71 measured, now with a witness inside the domain.
    #[test]
    fn the_probe_reads_the_pixel_the_entry_erase_just_painted() {
        let mut shells = slot0(shell(1, (0x10, 0x00), (0x2c, 0x00), (0, 0), (0, 0)));
        let mut paras = [para(1, 3, 0x2a); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        let bitmaps = dark_bitmaps();
        let mut page = Screen::new();
        run_page_case(
            &mut shells,
            0,
            4,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &bitmaps,
            &mut page,
        );
        assert_eq!(
            shells[0].active, 0,
            "the gate opened on the shell's own erase"
        );
        assert_eq!(paras[0].status, 0xff, "dy 2 is a chute row");
        assert_eq!(
            paint_offsets(&page, &Screen::new()),
            vec![page_offsets(Screen::pixel_addr(0x2c, 0x10))],
            "the page ends holding the pixel the erase made, because the gate it \
             opened retired the shell before any draw could pair with it"
        );

        // The same frame, fed the page as it was when the routine began.
        let mut shells = slot0(shell(1, (0x10, 0x00), (0x2c, 0x00), (0, 0), (0, 0)));
        let mut paras = [para(1, 3, 0x2a); PARA_SLOTS];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        update_shells_with_screen(
            &mut shells,
            0,
            4,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &bitmaps,
            },
            &Screen::new(),
        );
        assert_eq!(
            shells[0].active, 1,
            "a snapshot cannot see the routine's own paint"
        );
        assert_eq!(paras[0].status, 1, "and the para keeps its chute");
    }

    /// The shared fixture's shape, named because the tuple itself is a mouthful.
    type PairedKillSetup = (
        [Shell; SHELL_SLOTS],
        [Para; PARA_SLOTS],
        [Bomb; BOMB_SLOTS],
        [Flier; FLIER_SLOTS],
        [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS],
        Screen,
    );

    /// The fixture the two pairing tests share: a shell rising one row per step
    /// from `(0x10, 0x30)`, a para whose **body** row 8 sits under the pixel step
    /// 8 probes, and a page whose only lit pixel is that probed one. The run adds
    /// the shell's own entry-erase pixel at `(0x10, 0x30)`, which no later step
    /// revisits — the shell only moves up — so which cell opens the gate is never
    /// in doubt.
    fn paired_kill_setup() -> PairedKillSetup {
        let shells = slot0(rising_shell());
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 3, 0x20);
        let bombs = [Bomb::default(); BOMB_SLOTS];
        let fliers = [Flier::default(); FLIER_SLOTS];
        let bitmaps = dark_bitmaps();
        let mut page = Screen::new();
        shell_pixel_pass(&mut page, 0x10, 0x28);
        (shells, paras, bombs, fliers, bitmaps, page)
    }

    /// P77b's first half: a page alone is not the machine's frame. The same
    /// fixture through [`update_shells_with_page`] — the P77a entry, tails left
    /// out — retires the shell and leaves the para alive, the score untouched,
    /// the sound pair idle and the pool empty: a frame that sees the contact,
    /// acts on it in the shell record only, and forgets the rest. Pairing the
    /// tails with the page, which is what `clock::frame_body` now runs, closes
    /// every one of those in the same call.
    #[test]
    fn the_frame_with_a_page_and_tails_runs_the_kill_the_page_only_entry_leaves_out() {
        let (mut shells, mut paras, mut bombs, mut fliers, bitmaps, mut page) = paired_kill_setup();
        let mut pool = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0xabcd_u16;
        let mut score = Bcd16::new(0x34, 0x12);
        let mut sound = [0xff_u8, 0x00];
        let mut cursor = 0_u8;
        run_page_case(
            &mut shells,
            0,
            4,
            &mut paras,
            &mut bombs,
            &mut fliers,
            &bitmaps,
            &mut page,
        );
        assert_eq!(shells[0].active, 0, "the probe retired the shell");
        assert_eq!(
            paras[0].status, 0,
            "the parity leg writes the target record itself, tails or not"
        );
        // What it leaves out is the tail's out-of-record work, checked against
        // the paired run below: no burst in the pool, no sound pair, no score,
        // and — the part the page shows — no digit redraw.
        assert_eq!(sound, [0xff, 0x00], "no tail wrote the pair");
        assert_eq!(score, Bcd16::new(0x34, 0x12), "no tail scored");
        assert!(pool.iter().all(|f| f.status == 0), "no burst");

        let (mut shells, mut paras, mut bombs, mut fliers, bitmaps, mut page) = paired_kill_setup();
        let mut tails = ShellTails {
            shrapnel: &mut pool,
            rng: &mut rng,
            score: &mut score,
            sound: &mut sound,
            shrapnel_cursor: &mut cursor,
            report: ShellTailReport::default(),
        };
        update_shells_with_page_and_tails(
            &mut shells,
            0,
            4,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &bitmaps,
            },
            &mut tails,
            &mut page,
        );
        let events = tails.report.event_count;
        assert_eq!(shells[0].active, 0);
        assert_eq!(paras[0].status, 0, "the body row killed the para");
        assert_eq!(sound, [4, 0], "the body tail's pair");
        assert_eq!(score, Bcd16::new(0x36, 0x12), "the pair gained two");
        assert_ne!(rng, 0xabcd, "IncreaseScore XORed the delta into rng_lo");
        assert!(
            pool.iter().any(|f| f.status != 0),
            "the tail's burst reached the pool"
        );
        assert_eq!(events, 1);
    }

    /// P77b's second half, and the part no earlier entry could show:
    /// `IncreaseScore` is not pure arithmetic. `$5BC4` draws the **old** value and
    /// `$5BDC` the new one, so a scoring tail whose frame holds the page redraws
    /// the scoreboard digits at the tail's own moment. The resolver-feed run of the
    /// same fixture reproduces the state byte for byte — records, para, pool, RNG,
    /// score, sound, cursor — and leaves the page carrying no digits at all.
    #[test]
    fn a_scoring_tail_redraws_the_digits_only_when_the_frame_holds_the_page() {
        let (mut shells, mut paras, mut bombs, mut fliers, bitmaps, mut page) = paired_kill_setup();
        let base = Screen::from_page(page.page()).expect("a page copy");
        let mut pool = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0xabcd_u16;
        let mut score = Bcd16::new(0x34, 0x12);
        let mut sound = [0xff_u8, 0x00];
        let mut cursor = 0_u8;
        let mut tails = ShellTails {
            shrapnel: &mut pool,
            rng: &mut rng,
            score: &mut score,
            sound: &mut sound,
            shrapnel_cursor: &mut cursor,
            report: ShellTailReport::default(),
        };
        update_shells_with_page_and_tails(
            &mut shells,
            0,
            4,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &bitmaps,
            },
            &mut tails,
            &mut page,
        );
        let scored = score;
        assert_ne!(scored, Bcd16::new(0x34, 0x12), "the tail scored");

        // The two `JSR $5C12` calls are XORs, so their net on the page is the set
        // of bytes where the two renderings differ — counted out of the glyph
        // table here rather than remembered from a run.
        let mut drawn_old = Screen::new();
        drawn_old.score_pass(Bcd16::new(0x34, 0x12));
        let mut drawn_new = Screen::new();
        drawn_new.score_pass(scored);
        let digit_bytes: Vec<usize> = (0..drawn_old.page().len())
            .filter(|i| drawn_old.page()[*i] != drawn_new.page()[*i])
            .collect();
        assert!(
            digit_bytes.len() > 1,
            "digits 2 and 4 cannot be the same glyph"
        );

        let mut expect = vec![page_offsets(Screen::pixel_addr(0x30, 0x10))];
        expect.extend(digit_bytes);
        expect.sort_unstable();
        expect.dedup();
        assert_eq!(
            paint_offsets(&page, &base),
            expect,
            "the page gains the shell's own erase and the redrawn digits, nothing else"
        );

        // The same frame through the resolver feed: same contact (the erase pixel
        // at (0x10, 0x30) is above the fixture pixel and never probed, so one
        // lit cell is the whole gate for both feeds), same state, no digits.
        let (mut shells, mut paras, mut bombs, mut fliers, bitmaps, page) = paired_kill_setup();
        let mut pool2 = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng2 = 0xabcd_u16;
        let mut score2 = Bcd16::new(0x34, 0x12);
        let mut sound2 = [0xff_u8, 0x00];
        let mut cursor2 = 0_u8;
        let mut tails2 = ShellTails {
            shrapnel: &mut pool2,
            rng: &mut rng2,
            score: &mut score2,
            sound: &mut sound2,
            shrapnel_cursor: &mut cursor2,
            report: ShellTailReport::default(),
        };
        update_shells_with_tails(
            &mut shells,
            0,
            4,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &bitmaps,
            },
            &mut tails2,
            |x_hi, y_hi| x_hi == 0x10 && y_hi == 0x28,
        );
        assert_eq!(paras[0].status, 0, "the resolver run killed too");
        assert_eq!(score2, scored, "same arithmetic");
        assert_eq!(rng2, rng);
        assert_eq!(sound2, sound);
        assert_eq!(cursor2, cursor);
        assert_eq!(pool2, pool);
        assert_eq!(
            paint_offsets(&page, &base),
            Vec::<usize>::new(),
            "a frame that holds no page paints no digits — the state matches and \
             the picture does not"
        );
    }
}

#[cfg(test)]
mod shrapnel_collision_tests {
    use super::*;

    /// The resting fragment: fixed pixel and column, zero velocities — the
    /// motion slice only advances the mirrors and gravity, so the probe-time
    /// position is the constructed position.
    fn frag(status: u8, xcol: u8, y: u8) -> Shrapnel {
        Shrapnel {
            x_pixel_x8: 0x10,
            x_column: xcol,
            x_velocity: 0,
            y,
            y_velocity: 0,
            status,
            color: 0x07,
            ..Shrapnel::default()
        }
    }

    fn para(old_status: u8, x: u8, old_y: u8) -> Para {
        Para {
            status: old_status,
            old_status,
            x,
            y: old_y,
            old_y,
        }
    }

    fn flier(old_status: u8, old_y: u8, old_x_column: u8, status: u8) -> Flier {
        Flier {
            old_status,
            old_y,
            old_x_column,
            old_x_pixel: old_x_column % 7,
            status,
            ..Flier::default()
        }
    }

    /// The hot fragment bitmap: every byte $7F, so any tested mask row
    /// clashes (the machine's bitmap is record-determined; the tests pick
    /// the value).
    fn hot_frag_bitmaps() -> [[u8; 10]; SHRAPNEL_SLOTS] {
        [[0x7f; 10]; SHRAPNEL_SLOTS]
    }

    fn hot_flier_windows() -> [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS] {
        [[0x7f; FLIER_BMP_WINDOW]; FLIER_SLOTS]
    }

    fn dark_flier_windows() -> [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS] {
        [[0; FLIER_BMP_WINDOW]; FLIER_SLOTS]
    }

    /// Slot 0 carries the fragment, the other thirteen stay inactive.
    fn slot0(sh: Shrapnel) -> [Shrapnel; SHRAPNEL_SLOTS] {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[0] = sh;
        slots
    }

    #[allow(clippy::too_many_arguments)]
    fn run_case(
        slots: &mut [Shrapnel; SHRAPNEL_SLOTS],
        rng: &mut u16,
        gun_counter: u8,
        paras: &mut [Para; PARA_SLOTS],
        fliers: &mut [Flier; FLIER_SLOTS],
        frag_bitmaps: &[[u8; 10]; SHRAPNEL_SLOTS],
        flier_bitmaps: &[[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
        probe: impl Fn(&[u8; 10], u8, u8) -> bool,
    ) {
        update_shrapnel_with_collisions(
            slots,
            rng,
            gun_counter,
            &mut ShrapnelCollisionWorld {
                paras,
                fliers,
                frag_bitmaps,
                flier_bitmaps,
            },
            probe,
        );
    }

    #[test]
    fn a_dark_gate_reduces_to_the_motion_slice() {
        // The anti-drift invariant: with the gate never lit, the full
        // composition must equal the motion slice even with every target
        // armed inside a window — slots and RNG alike.
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[0] = frag(3, 0x10, 0x40);
        slots[1] = frag(4, 0x12, 0x42);
        let mut motion = slots;
        let mut rng_motion = 0x0000u16;
        update_shrapnel(&mut motion, &mut rng_motion, 0);

        let mut collision = slots;
        let mut rng_collision = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x40);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut collision,
            &mut rng_collision,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| false,
        );
        assert_eq!(collision, motion);
        assert_eq!(rng_collision, rng_motion);
        assert_eq!(paras[0].status, 1);
        assert_eq!(fliers[0].status, 4);
    }

    #[test]
    fn an_open_gate_without_targets_passes_through() {
        // The gate opens over an empty board: the rules run and miss, and
        // the fragment takes the motion the motion-only slice gives it.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(slots[0].status, 3);
        assert_eq!(slots[0].x_pixel_x8, 0x10);
        assert_eq!(slots[0].x_column, 0x10);
        assert_eq!(slots[0].y, 0x40);
        assert_eq!(slots[0].y_velocity, 2);
        assert_eq!(slots[0].old_status, 3);
        assert!(paras.iter().all(|p| *p == Para::default()));
        assert!(fliers.iter().all(|f| *f == Flier::default()));
    }

    #[test]
    fn an_open_gate_with_para_and_flier_armed_retires_the_para_first() {
        // The `$5491`-then-`$5552` order: the chute para at (column $10,
        // row $40) clashes first (dx 0, dy 0 — chute row 0) and the flier
        // behind it is never tested.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x40);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 0xff);
        assert_eq!(paras[0].old_status, 1);
        assert_eq!(fliers[0].status, 4);
        // The hit does not retire the fragment — it takes the motion.
        assert_eq!(slots[0].status, 3);
        assert_eq!(slots[0].old_status, 3);
    }

    #[test]
    fn a_para_column_gate_miss_falls_through_to_the_flier() {
        // The para sits at column $12, the fragment at column $10: the
        // `$5491` dx gate misses and the flier clashes instead.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x12, 0x40);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 1);
        assert_eq!(fliers[0].status, 0);
        assert_eq!(fliers[0].old_status, 4);
        assert_eq!(slots[0].status, 3);
    }

    #[test]
    fn the_chute_row_strips_the_chute_and_the_body_row_kills() {
        // Chute row (dy 0, para row 0): `$5504` writes $FF — free fall,
        // the para survives without its chute.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x40);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &dark_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 0xff);

        // Body row (dy 5, para row 5 — mask $3e): `$5514` kills the
        // record and keeps the mirror.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x3b);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &dark_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 0);
        assert_eq!(paras[0].old_status, 1);
    }

    #[test]
    fn a_free_falling_para_below_is_not_hit_on_the_chute_rows() {
        // The free-falling record's window is only [0, 9]: a fragment four
        // rows below (dy $FC) is the chute's "para below the fragment"
        // case, but the unsigned compare skips it for a free fall — the
        // flier behind gets tested and clashes.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(0xff, 0x10, 0x44);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 0xff);
        assert_eq!(fliers[0].status, 0);

        // Contrast: the same geometry with a chute para (old_status $01,
        // bit 7 clear) clashes on the extra [$FC, $FF] window — chute row
        // (fragment row 4 against para row 0) — and the flier is not
        // tested.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x44);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 0xff);
        assert_eq!(fliers[0].status, 4);
    }

    #[test]
    fn the_small_fragment_gate_skips_the_parity_rules() {
        // `$5354`: status 2 is a small fragment — the gate opens but the
        // compare skips both rules; the record only takes the motion.
        let mut slots = slot0(frag(2, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x40);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(paras[0].status, 1);
        assert_eq!(fliers[0].status, 4);
        assert_eq!(slots[0].status, 2);
        assert_eq!(slots[0].y_velocity, 2);
        assert_eq!(slots[0].old_status, 2);
    }

    #[test]
    fn the_flier_scan_stops_at_the_first_hit_slot() {
        // Both fliers sit inside the same window; the scan stops at slot
        // 0 and slot 1 is never tested.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0x40, 0x10, 4);
        fliers[1] = flier(4, 0x40, 0x10, 4);
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &hot_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(fliers[0].status, 0);
        assert_eq!(fliers[0].old_status, 4);
        assert_eq!(fliers[1].status, 4);
    }

    #[test]
    fn a_hit_never_retires_the_fragment() {
        // `$5491`/`$5552` never write the fragment record: the chute pops
        // and the fragment carries on through the motion — mirror latched
        // before the motion, gravity applied after the hit.
        let mut slots = slot0(frag(3, 0x10, 0x40));
        let mut rng = 0x0000u16;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x10, 0x40);
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        run_case(
            &mut slots,
            &mut rng,
            0,
            &mut paras,
            &mut fliers,
            &hot_frag_bitmaps(),
            &dark_flier_windows(),
            |_, _, _| true,
        );
        assert_eq!(slots[0].status, 3);
        assert_eq!(slots[0].x_pixel_x8, 0x10);
        assert_eq!(slots[0].x_column, 0x10);
        assert_eq!(slots[0].y, 0x40);
        assert_eq!(slots[0].y_velocity, 2);
        assert_eq!(slots[0].old_x_pixel_x8, 0x10);
        assert_eq!(slots[0].old_y, 0x40);
        assert_eq!(slots[0].old_status, 3);
        assert_eq!(paras[0].status, 0xff);
    }
}

#[cfg(test)]
mod saboteur_tests {
    use super::*;

    /// Runs `check_sabotage` once over a copy of the inputs and returns the
    /// diffed board (side, walk, ground, gun timer).
    fn sabo_once(
        side: u8,
        walk: &SaboteurWalk,
        ground: &[u8; GROUND_COLUMNS],
        paras: &[Para; PARA_SLOTS],
        active_bomber_count: u8,
        helicopter_count: u8,
        gun: u8,
    ) -> (u8, SaboteurWalk, [u8; GROUND_COLUMNS], u8) {
        let mut side = side;
        let mut walk = *walk;
        let mut ground = *ground;
        let mut gun = gun;
        check_sabotage(
            &mut side,
            &mut walk,
            &mut ground,
            paras,
            active_bomber_count,
            helicopter_count,
            &mut gun,
        );
        (side, walk, ground, gun)
    }

    fn armed() -> SaboteurWalk {
        SaboteurWalk {
            walk_in_progress: 1,
            ..SaboteurWalk::default()
        }
    }

    #[test]
    fn the_left_single_check_arms_and_walks_the_first_cycle() {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[15] = 5;
        let (side, walk, ground, gun) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(side, 1);
        assert_eq!(walk.walk_in_progress, 1);
        assert_eq!(walk.walk_x_hi, 15);
        assert_eq!(walk.walk_x_lo, 1);
        assert_eq!(walk.horizontal_mvmt, 6);
        assert_eq!(walk.anim_mode, 2);
        assert_eq!(walk.extra_drop, 15);
        // stop_row[4] + 4 = $A4, minus YMOVE_2[6] ($FF = -1).
        assert_eq!(walk.walk_y, 0xa3);
        assert_eq!(ground[15], 4);
        assert_eq!(ground[16], 1);
        assert_eq!(gun, 0);
    }

    #[test]
    fn the_right_sum_arms_the_mirror_cycle() {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[30] = 4;
        let (side, walk, ground, _gun) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(side, 2);
        assert_eq!(walk.walk_x_hi, 29);
        assert_eq!(walk.walk_x_lo, 6);
        assert_eq!(walk.horizontal_mvmt, 6);
        assert_eq!(walk.anim_mode, 2);
        assert_eq!(walk.extra_drop, 10);
        // stop_row[3] + 4 = $A9, minus YMOVE_2[6].
        assert_eq!(walk.walk_y, 0xa8);
        assert_eq!(ground[29], 1);
        assert_eq!(ground[30], 3);
    }

    #[test]
    fn the_boundary_scan_explodes_the_gun() {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[16] = 5;
        let (side, walk, ground, gun) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        // The walk arms, then the scan stops at the boundary: the gun
        // explodes and the armed walk stays frozen behind the guard.
        assert_eq!(side, 1);
        assert_eq!(walk.walk_in_progress, 1);
        assert_eq!(walk.horizontal_mvmt, 0);
        assert_eq!(walk.extra_drop, 0);
        assert_eq!(ground[16], 5);
        assert_eq!(gun, 0xff);
    }

    #[test]
    fn a_live_para_defers_the_walk_but_keeps_the_side() {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[16] = 4;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[2].old_status = 1;
        let (side, walk, ground, gun) =
            sabo_once(0, &SaboteurWalk::default(), &ground, &paras, 0, 0, 0);
        assert_eq!(side, 1);
        assert_eq!(walk.walk_in_progress, 0);
        assert_eq!(ground[16], 4);
        assert_eq!(gun, 0);
    }

    #[test]
    fn the_bomber_and_helicopter_counts_defer_the_walk() {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[15] = 3;
        let (side, walk, _, _) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            1,
            0,
            0,
        );
        assert_eq!((side, walk.walk_in_progress), (1, 0));
        let (side, walk, _, _) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            0,
            2,
            0,
        );
        assert_eq!((side, walk.walk_in_progress), (1, 0));
    }

    #[test]
    fn mode_one_latches_when_the_dug_column_would_vanish() {
        // diff 1 on a one-high column: the DEC flag (not the diff) drives the
        // BEQ, so the mode stays 1 and the all-zero table holds the row.
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[14] = 3;
        ground[15] = 1;
        let (_side, walk, ground, _) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(walk.anim_mode, 1);
        assert_eq!(walk.extra_drop, 0);
        assert_eq!(walk.walk_y, 0xb8);
        assert_eq!(walk.horizontal_mvmt, 6);
        assert_eq!(ground[15], 0);
        assert_eq!(ground[16], 1);
    }

    #[test]
    fn mode_three_latches_for_a_one_high_cliff() {
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[13] = 1;
        ground[14] = 1;
        ground[15] = 2;
        ground[16] = 1;
        ground[17] = 2;
        let (_side, walk, ground, _) = sabo_once(
            0,
            &SaboteurWalk::default(),
            &ground,
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(walk.anim_mode, 3);
        assert_eq!(walk.extra_drop, 0);
        // stop_row[1] + 4 = $B3, minus YMOVE_3[6] ($FE = -2).
        assert_eq!(walk.walk_y, 0xb1);
        assert_eq!(ground[15], 1);
        assert_eq!(ground[16], 2);
        assert_eq!(ground[17], 2);
    }

    #[test]
    fn move_down_drops_two_rows_and_consumes_two() {
        let mut walk = armed();
        walk.extra_drop = 5;
        walk.walk_y = 0x40;
        let (_, walk, _, _) = sabo_once(
            1,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(walk.walk_y, 0x42);
        assert_eq!(walk.extra_drop, 3);
        assert_eq!(walk.horizontal_mvmt, 0);
    }

    #[test]
    fn the_horizontal_steps_carry_and_borrow_the_lo_byte() {
        // Side 1: x_lo 6 → 7 carries into x_hi; YMOVE_0[0] = +1.
        let mut walk = armed();
        walk.horizontal_mvmt = 1;
        walk.walk_x_hi = 10;
        walk.walk_x_lo = 6;
        walk.walk_y = 0x40;
        walk.anim_mode = 0;
        let (_, walk, _, _) = sabo_once(
            1,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!((walk.walk_x_hi, walk.walk_x_lo), (11, 0));
        assert_eq!(walk.horizontal_mvmt, 0);
        assert_eq!(walk.walk_y, 0x41);

        // Side 2: x_lo 0 → $FF borrows into x_hi (x_lo←6); YMOVE_3[0] = +2.
        let mut walk = armed();
        walk.horizontal_mvmt = 1;
        walk.walk_x_hi = 10;
        walk.walk_x_lo = 0;
        walk.walk_y = 0x40;
        walk.anim_mode = 3;
        let (_, walk, _, _) = sabo_once(
            2,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!((walk.walk_x_hi, walk.walk_x_lo), (9, 6));
        assert_eq!(walk.walk_y, 0x42);
    }

    #[test]
    fn the_right_column_cycle_keeps_every_art_index_inside_the_table() {
        // 【P290】Full-column witness for the art-table law: from x_lo 0 with
        // the countdown seeded at 7, the right side takes steps 1..6 and the
        // seventh carries — x_hi advances once, x_lo re-zeros, and the column
        // ends spent. Every art index a draw pass would read on the way is
        // 0..=6 (that induction is what the seven-frame guard stands on), and
        // the y trail pins the countdown spending table indices 6..0 in order.
        let mut walk = armed();
        walk.horizontal_mvmt = 7;
        walk.walk_x_hi = 10;
        walk.walk_x_lo = 0;
        walk.walk_y = 0x40;
        walk.anim_mode = 0;
        for step in 1..=7u8 {
            let (side, walked, _, _) = sabo_once(
                1,
                &walk,
                &[0u8; GROUND_COLUMNS],
                &[Para::default(); PARA_SLOTS],
                0,
                0,
                0,
            );
            assert_eq!(side, 1);
            assert!(
                walked.walk_x_lo <= 6,
                "step {step} put the art index at {}",
                walked.walk_x_lo
            );
            walk = walked;
        }
        assert_eq!((walk.walk_x_hi, walk.walk_x_lo), (11, 0));
        assert_eq!(walk.horizontal_mvmt, 0, "the column ends spent");
        // 0x40 -2 -2 -2 -1 +0 +1 +1: YMOVE_0 read at indices 6..0.
        assert_eq!(walk.walk_y, 0x3b);
    }

    #[test]
    fn the_left_column_cycle_keeps_every_art_index_inside_the_table() {
        // The mirror law: the left side borrows at 0 — the first step runs
        // x_lo through $FF, takes x_hi's borrow, and re-seeds x_lo at 6; the
        // column then counts down 5..0. Same induction as the right side:
        // every art index a full column reads is inside 0..=6.
        let mut walk = armed();
        walk.horizontal_mvmt = 7;
        walk.walk_x_hi = 10;
        walk.walk_x_lo = 0;
        walk.walk_y = 0x40;
        walk.anim_mode = 3;
        for step in 1..=7u8 {
            let (side, walked, _, _) = sabo_once(
                2,
                &walk,
                &[0u8; GROUND_COLUMNS],
                &[Para::default(); PARA_SLOTS],
                0,
                0,
                0,
            );
            assert_eq!(side, 2);
            assert!(
                walked.walk_x_lo <= 6,
                "step {step} put the art index at {}",
                walked.walk_x_lo
            );
            walk = walked;
        }
        assert_eq!((walk.walk_x_hi, walk.walk_x_lo), (9, 0));
        assert_eq!(walk.horizontal_mvmt, 0, "the column ends spent");
        // YMOVE_3 sums to zero: the trail ends where it started.
        assert_eq!(walk.walk_y, 0x40);
    }

    #[test]
    #[should_panic(expected = "left the seven-frame table")]
    fn an_art_index_past_the_seventh_frame_is_refused_rather_than_silently_drawn() {
        // 【P290】Boundary witness for the same guard: only a hand-crafted state
        // carries x_lo = 7 into a draw pass — the write-site induction rules
        // that out for machine-shaped states — and the domain refuses rather
        // than merging the machine's own answer (the scratch copy at `$5B58`,
        // the frame drawn last time) as if it were one of the seven frames.
        let mut side = 1u8;
        let mut walk = armed();
        walk.walk_x_lo = 7;
        walk.horizontal_mvmt = 1;
        walk.anim_mode = 0;
        let mut ground = [0u8; GROUND_COLUMNS];
        let mut gun = 0u8;
        let paras = [Para::default(); PARA_SLOTS];
        let mut page = Screen::new();
        let _ = check_sabotage_with_screen(
            &mut side,
            &mut walk,
            &mut ground,
            &paras,
            0,
            0,
            &mut gun,
            &mut page,
        );
    }

    /// Runs `check_sabotage` once and keeps the 【P227b】 edge report as a fifth
    /// output, for the witnesses that are about that report rather than about the
    /// board.
    #[allow(clippy::too_many_arguments)]
    fn sabo_once_reported(
        side: u8,
        walk: &SaboteurWalk,
        ground: &[u8; GROUND_COLUMNS],
        paras: &[Para; PARA_SLOTS],
        active_bomber_count: u8,
        helicopter_count: u8,
        gun: u8,
    ) -> (
        u8,
        SaboteurWalk,
        [u8; GROUND_COLUMNS],
        u8,
        Option<ReseatReport>,
    ) {
        let mut side = side;
        let mut walk = *walk;
        let mut ground = *ground;
        let mut gun = gun;
        let escape = check_sabotage(
            &mut side,
            &mut walk,
            &mut ground,
            paras,
            active_bomber_count,
            helicopter_count,
            &mut gun,
        );
        (side, walk, ground, gun, escape)
    }

    #[test]
    fn a_left_scan_without_a_stop_column_declines_and_reports() {
        // Armed on flat ground: the machine keeps reading $43E5+X for X=$FF.. and
        // lands on its own program bytes — P227a measured $44E4 go FF->FE and
        // $44E5 go FF->00 while the 40-column table stayed whole. The domain
        // cannot read those bytes and does not pretend to: it touches nothing,
        // leaves the walker exactly where the frame found it, and says which way
        // the scan left. (This test replaced a `should_panic`, which was the old
        // contract; P225a had already shown the machine reaches this state on a
        // board `init_game` paints legitimately, so panicking was a crash the
        // product could be handed, not a shield.)
        let walk = armed();
        let (side, walked, ground, gun, escape) = sabo_once_reported(
            1,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(
            escape,
            Some(ReseatReport::CityEdge(CityEdgeEscape::Left {
                raw_column: 0xff
            }))
        );
        assert_eq!(ground, [0u8; GROUND_COLUMNS], "the decline writes nothing");
        assert_eq!(walked, walk, "the decline leaves the walk unseated");
        assert_eq!(side, 1, "an armed walk never re-runs the detector");
        assert_eq!(gun, 0, "a decline is not the ExplodeGun exit");
    }

    #[test]
    fn a_right_scan_without_a_stop_column_raises_the_last_column_and_reports() {
        // Of that frame's two writes the raise is the one that still lands inside
        // the board: P227a measured column 39 rise while $440D — the difficulty
        // ramp's entry 0, which the next game loads back — was dug. The decline
        // keeps the write it can own and refuses the one it cannot.
        let walk = armed();
        let (side, walked, ground, gun, escape) = sabo_once_reported(
            2,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
        assert_eq!(
            escape,
            Some(ReseatReport::CityEdge(CityEdgeEscape::Right {
                raw_column: 40
            }))
        );
        let mut expected = [0u8; GROUND_COLUMNS];
        expected[GROUND_COLUMNS - 1] = 1;
        assert_eq!(ground, expected, "only the in-table raise is the model's");
        assert_eq!(walked, walk, "the decline leaves the walk unseated");
        assert_eq!(side, 2);
        assert_eq!(gun, 0);
    }

    #[test]
    fn a_declined_frame_hands_the_page_to_no_one() {
        // The machine draws on this frame — P227a read both halves reaching the
        // drawers with `$42E8` still 0 — and the domain refuses, because the
        // position it would draw at is a column outside the board. Refusing has to
        // mean the page is byte for byte what it arrived as: an erase pass at the
        // stale position would punch a hole the board never punched, which is the
        // one thing a decline must not turn into.
        let mut page = Screen::new();
        let before = *page.page();
        let mut side = 2u8;
        let mut walk = armed();
        let mut ground = [0u8; GROUND_COLUMNS];
        let mut gun = 0u8;
        let paras = [Para::default(); PARA_SLOTS];
        let escape = check_sabotage_with_screen(
            &mut side,
            &mut walk,
            &mut ground,
            &paras,
            0,
            0,
            &mut gun,
            &mut page,
        );
        assert_eq!(
            escape,
            Some(ReseatReport::CityEdge(CityEdgeEscape::Right {
                raw_column: 40
            }))
        );
        assert_eq!(*page.page(), before, "the decline drew nothing");
        assert_eq!(walk, armed(), "and it stepped nothing");
    }

    #[test]
    fn a_dug_column_above_the_stop_row_contract_declines_and_reports() {
        // Ground 17 at column 15 (armed walk): the scan stops there, the dig
        // leaves 16, and the stop-row lookup has no entry — P230a measured
        // what the machine reads instead ($4D5A's $10/$20/$40/$80, then the
        // hires line-address table), and P227b's rule decides the domain's
        // answer: keep the two ground writes the machine really made, refuse
        // the re-seed the table cannot answer, and say so. (This test replaced
        // a `should_panic`; a contract the product can be handed must report,
        // not crash.)
        let walk = armed();
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[15] = 17;
        let (side, walked, dug_ground, gun, report) =
            sabo_once_reported(1, &walk, &ground, &[Para::default(); PARA_SLOTS], 0, 0, 0);
        assert_eq!(
            report,
            Some(ReseatReport::StopRowDebt(StopRowDebt {
                column: 15,
                dug: 16
            }))
        );
        let mut expected = [0u8; GROUND_COLUMNS];
        expected[15] = 16; // the dig, kept
        expected[16] = 1; // the neighbour raise, kept
        assert_eq!(dug_ground, expected, "the in-table writes stay");
        assert_eq!(walked, walk, "the decline leaves the walk unseated");
        assert_eq!(side, 1, "an armed walk never re-runs the detector");
        assert_eq!(gun, 0, "a decline is not the ExplodeGun exit");
    }

    #[test]
    fn a_dug_column_at_the_last_table_entry_still_reseats() {
        // The boundary the decline above draws: a dug height of 15 is the
        // table's last entry, and the frame must re-seed and step exactly as
        // it did before P289a. Ground 16 at column 15: the scan claims it,
        // the dig leaves 15, and walk_y hangs four pixels above
        // PARA_STOP_ROW[15]; the caller's step then moves it by
        // PARA_YMOVE_2[6] (diff 16 latches mode 2, extra_drop 70).
        let walk = armed();
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[15] = 16;
        let (side, walked, dug_ground, gun, report) =
            sabo_once_reported(1, &walk, &ground, &[Para::default(); PARA_SLOTS], 0, 0, 0);
        assert_eq!(report, None, "the last entry answers the read");
        let mut expected = [0u8; GROUND_COLUMNS];
        expected[15] = 15; // the dig
        expected[16] = 1; // the neighbour raise
        assert_eq!(dug_ground, expected);
        assert_eq!(
            walked.walk_y,
            PARA_STOP_ROW[15]
                .wrapping_add(4)
                .wrapping_add(PARA_YMOVE_2[6] as u8)
        );
        assert_eq!(walked.walk_x_hi, 15);
        assert_eq!(walked.walk_x_lo, 1);
        assert_eq!(walked.horizontal_mvmt, 6);
        assert_eq!(walked.anim_mode, 2);
        assert_eq!(walked.extra_drop, 70);
        assert_eq!(side, 1);
        assert_eq!(gun, 0);
    }

    #[test]
    fn a_stop_row_debt_frame_hands_the_page_to_no_one() {
        // Same page rule as P227b's city-edge decline: the machine draws on
        // this frame, and the domain refuses to draw at a row it cannot
        // answer — the page stays byte for byte what it arrived as.
        let mut page = Screen::new();
        let before = *page.page();
        let mut side = 1u8;
        let mut walk = armed();
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[15] = 17;
        let mut gun = 0u8;
        let paras = [Para::default(); PARA_SLOTS];
        let report = check_sabotage_with_screen(
            &mut side,
            &mut walk,
            &mut ground,
            &paras,
            0,
            0,
            &mut gun,
            &mut page,
        );
        assert_eq!(
            report,
            Some(ReseatReport::StopRowDebt(StopRowDebt {
                column: 15,
                dug: 16
            }))
        );
        assert_eq!(*page.page(), before, "the decline drew nothing");
        assert_eq!(walk, armed(), "and it stepped nothing");
    }
}

#[cfg(test)]
mod shrapnel_motion_tests {
    use super::*;

    fn shr(status: u8, xpix: u8, xcol: u8, xvel: u8, y: u8, yvel: u8, color: u8) -> Shrapnel {
        Shrapnel {
            x_pixel_x8: xpix,
            x_column: xcol,
            x_velocity: xvel,
            y,
            y_velocity: yvel,
            status,
            color,
            ..Shrapnel::default()
        }
    }

    /// One active fragment in slot 0, everything else inactive. `rng_lo`
    /// picks the frame's RNG start (the lo byte drives the fizzle test).
    fn one_live(
        status: u8,
        xpix: u8,
        xcol: u8,
        xvel: u8,
        y: u8,
        yvel: u8,
        rng_lo: u8,
    ) -> ([Shrapnel; SHRAPNEL_SLOTS], u16) {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[0] = shr(status, xpix, xcol, xvel, y, yvel, 0x07);
        (slots, rng_lo as u16)
    }

    #[test]
    fn the_sign_fill_shift_is_floor_division() {
        assert_eq!(sign_fill_shift3(0x00), 0);
        assert_eq!(sign_fill_shift3(0x07), 0);
        assert_eq!(sign_fill_shift3(0x08), 1);
        assert_eq!(sign_fill_shift3(0x22), 4);
        assert_eq!(sign_fill_shift3(0x7F), 0x0F);
        assert_eq!(sign_fill_shift3(0x80), 0xF0);
        assert_eq!(sign_fill_shift3(0xFE), 0xFF);
        assert_eq!(sign_fill_shift3(0xFF), 0xFF);
    }

    #[test]
    fn the_rng_chain_gives_slot_zero_the_extra_carry() {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        let mut rng = 0x0000u16;
        update_shrapnel(&mut slots, &mut rng, 0);
        // Independent byte-wise replay of the live carry chain: slot 0
        // enters with C=1, every later slot with C=0.
        let mut lo = 0u8;
        let mut hi = 0u8;
        for index in 0..SHRAPNEL_SLOTS {
            let entry_carry = if index == 0 { 1 } else { 0 };
            let wide = lo as u16 + 0xCB + entry_carry;
            let carry = wide >> 8;
            lo = wide as u8;
            hi = hi.wrapping_add(0x39).wrapping_add(carry as u8);
        }
        assert_eq!(rng, ((hi as u16) << 8) | lo as u16);
        // Hand-checked endpoints: slot 0 is 0x0000 + 0x39CC = 0x39CC, slot 1
        // lands on 0x7397 ($CC + $CB = $197 carries into the hi byte), and
        // the fourteen-step chain finishes on 0x291B.
        assert_eq!(rng, 0x291B);
    }

    #[test]
    fn the_fizzle_kills_after_the_x_motion_but_before_gravity() {
        // Slot 0 with lo=$14: $14 + $CC = $E0, and $E0 & $1F == 0 — the
        // frame's first fizzle. The machine checks the fizzle after the x
        // integration and before the gravity block, so the fragment finishes
        // its horizontal step and dies without any vertical motion.
        let (mut slots, mut rng) = one_live(1, 0x10, 0x10, 0x05, 0x50, 0x00, 0x14);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].status, 0);
        assert_eq!(slots[0].x_pixel_x8, 0x15);
        assert_eq!(slots[0].x_column, 0x10);
        assert_eq!(slots[0].y, 0x50);
        assert_eq!(slots[0].y_velocity, 0x00);
        assert_eq!(slots[0].old_x_pixel_x8, 0x10);
        assert_eq!(slots[0].old_status, 0x01);
    }

    #[test]
    fn the_rng_step_survives_without_a_fizzle() {
        // Same seed family, lo=$00: no slot fizzles (every updated low byte
        // keeps a set bit in $1F), so the fragment moves normally.
        let (mut slots, mut rng) = one_live(1, 0x30, 0x10, 0x10, 0x40, 0x00, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].status, 1);
        assert_eq!(slots[0].x_pixel_x8, 0x08);
        assert_eq!(slots[0].x_column, 0x11);
    }

    #[test]
    fn x_motion_borrows_a_column_below_zero() {
        let (mut slots, mut rng) = one_live(1, 0x00, 0x10, 0xFF, 0x40, 0x00, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].x_pixel_x8, 0x37);
        assert_eq!(slots[0].x_column, 0x0F);
    }

    #[test]
    fn the_exact_full_wrap_needs_no_borrow() {
        // $02 + $FE = $100: the sum is $00 with bit 7 clear — stored as-is,
        // no column change (the ADC carry dies at the BPL).
        let (mut slots, mut rng) = one_live(1, 0x02, 0x10, 0xFE, 0x40, 0x00, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].x_pixel_x8, 0x00);
        assert_eq!(slots[0].x_column, 0x10);
    }

    #[test]
    fn the_low_column_edge_retires_before_gravity() {
        // Sum $90 borrows the column to 0: the fragment dies, and the y
        // motion (gravity included) never runs.
        let (mut slots, mut rng) = one_live(1, 0x30, 0x01, 0x60, 0x40, 0x08, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].status, 0);
        assert_eq!(slots[0].x_pixel_x8, 0xC8);
        assert_eq!(slots[0].x_column, 0x00);
        assert_eq!(slots[0].y, 0x40);
        assert_eq!(slots[0].y_velocity, 0x08);
    }

    #[test]
    fn the_high_column_edge_retires() {
        let (mut slots, mut rng) = one_live(1, 0x30, 0x25, 0x10, 0x40, 0x00, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].status, 0);
        assert_eq!(slots[0].x_column, 0x26);
    }

    #[test]
    fn gravity_steps_y_with_the_sign_fill() {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[1] = shr(1, 0x10, 0x10, 0x01, 0x40, 0x20, 0x03);
        slots[2] = shr(1, 0x10, 0x10, 0x01, 0x50, 0xFC, 0x05);
        let mut rng = 0x0000u16;
        update_shrapnel(&mut slots, &mut rng, 0);
        // yvel $20 -> $22, shift 4: y $40 -> $44.
        assert_eq!(slots[1].y_velocity, 0x22);
        assert_eq!(slots[1].y, 0x44);
        // yvel $FC -> $FE, sign-filled shift $FF: y $50 -> $4F.
        assert_eq!(slots[2].y_velocity, 0xFE);
        assert_eq!(slots[2].y, 0x4F);
    }

    #[test]
    fn the_bottom_edge_retires_any_status() {
        let (mut slots, mut rng) = one_live(1, 0x10, 0x10, 0x01, 0xBD, 0x10, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        // yvel $12, shift 2: y $BD -> $BF >= $BE.
        assert_eq!(slots[0].y, 0xBF);
        assert_eq!(slots[0].status, 0);
    }

    #[test]
    fn the_ground_line_needs_heavy_status_and_an_intact_gun() {
        // (a) heavy fragment, intact gun: dies at y >= $96.
        let (mut slots, mut rng) = one_live(3, 0x10, 0x10, 0x01, 0x94, 0x10, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].y, 0x96);
        assert_eq!(slots[0].status, 0);
        // (b) the same fragment with the gun exploding: survives.
        let (mut slots, mut rng) = one_live(3, 0x10, 0x10, 0x01, 0x94, 0x10, 0x00);
        update_shrapnel(&mut slots, &mut rng, 1);
        assert_eq!(slots[0].y, 0x96);
        assert_eq!(slots[0].status, 3);
        // (c) a light fragment at the same row: survives.
        let (mut slots, mut rng) = one_live(2, 0x10, 0x10, 0x01, 0x94, 0x10, 0x00);
        update_shrapnel(&mut slots, &mut rng, 0);
        assert_eq!(slots[0].y, 0x96);
        assert_eq!(slots[0].status, 2);
    }

    #[test]
    fn the_mirror_sync_precedes_the_motion() {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[0] = Shrapnel {
            x_pixel_x8: 0x10,
            x_column: 0x10,
            x_velocity: 0x05,
            y: 0x50,
            y_velocity: 0x00,
            status: 1,
            color: 0x07,
            old_x_pixel_x8: 0xA5,
            old_x_column: 0x5A,
            old_y: 0xC3,
            old_status: 0x02,
            old_color: 0x9E,
        };
        let mut rng = 0x0000u16;
        update_shrapnel(&mut slots, &mut rng, 0);
        let slot = &slots[0];
        assert_eq!(slot.old_x_pixel_x8, 0x10);
        assert_eq!(slot.old_x_column, 0x10);
        assert_eq!(slot.old_y, 0x50);
        assert_eq!(slot.old_status, 0x01);
        assert_eq!(slot.old_color, 0x07);
        assert_eq!(slot.x_pixel_x8, 0x15);
        assert_eq!(slot.y_velocity, 0x02);
        assert_eq!(slot.y, 0x50);
    }

    #[test]
    fn inactive_slots_sync_their_mirrors_and_stay_put() {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[3] = Shrapnel {
            x_pixel_x8: 0x21,
            x_column: 0x09,
            x_velocity: 0x77,
            y: 0x33,
            y_velocity: 0x55,
            status: 0,
            color: 0x08,
            ..Shrapnel::default()
        };
        let mut rng = 0x1234u16;
        update_shrapnel(&mut slots, &mut rng, 0);
        let slot = &slots[3];
        assert_eq!(slot.status, 0);
        assert_eq!(slot.x_pixel_x8, 0x21);
        assert_eq!(slot.x_column, 0x09);
        assert_eq!(slot.y, 0x33);
        assert_eq!(slot.y_velocity, 0x55);
        assert_eq!(slot.old_x_pixel_x8, 0x21);
        assert_eq!(slot.old_x_column, 0x09);
        assert_eq!(slot.old_y, 0x33);
        assert_eq!(slot.old_status, 0);
        assert_eq!(slot.old_color, 0x08);
    }
}

#[cfg(test)]
mod para_drop_tests {
    use super::*;

    /// Runs `update_para_drop` once over fresh state and returns the diffed
    /// board (paras, RNG).
    fn run_drop(
        fliers: &[Flier; FLIER_SLOTS],
        rng: u16,
        threshold: u8,
        wave: u8,
    ) -> ([Para; PARA_SLOTS], u16) {
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut rng = rng;
        let ground = [0u8; GROUND_COLUMNS];
        update_para_drop(
            fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: wave,
                para_drop_threshold: threshold,
            },
        );
        (paras, rng)
    }

    /// Same, but with the guard flags exposed.
    fn run_drop_guarded(
        fliers: &[Flier; FLIER_SLOTS],
        sabotage_side: u8,
        delay_counter: u8,
        bomber_mode: u8,
    ) -> ([Para; PARA_SLOTS], u16) {
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut rng = 0x1234u16;
        let ground = [0u8; GROUND_COLUMNS];
        update_para_drop(
            fliers,
            sabotage_side,
            delay_counter,
            bomber_mode,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xff,
            },
        );
        (paras, rng)
    }

    /// A live flier with the three fields the drop plan reads.
    fn drop_flier(old_status: u8, old_y: u8, old_x_column: u8) -> Flier {
        Flier {
            old_status,
            old_y,
            old_x_column,
            ..Flier::default()
        }
    }

    #[test]
    fn a_saboteur_on_the_ground_stops_the_gate() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop_guarded(&fliers, 1, 0, 0);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
        assert_eq!(rng, 0x1234);
    }

    #[test]
    fn a_pending_delay_stops_the_gate() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop_guarded(&fliers, 0, 1, 0);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
        assert_eq!(rng, 0x1234);
    }

    #[test]
    fn the_bomber_mode_stops_the_gate() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop_guarded(&fliers, 0, 0, 1);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
        assert_eq!(rng, 0x1234);
    }

    #[test]
    fn a_row_zero_flier_drops_under_itself() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop(&fliers, 0x0000, 0xff, 0);
        // Rightward: col = 10 + 1, row 0, and the self-scan leaves C set so
        // the allocation steps the RNG low byte by `$57 + 1`.
        assert_eq!(paras[0].x, 11);
        assert_eq!(paras[0].status, 0x85);
        assert_eq!(paras[0].y, 0x0e);
        assert_eq!(paras[0].old_status, 0);
        assert_eq!(paras[1], Para::default());
        assert_eq!(rng, 0x0058);
    }

    #[test]
    fn the_live_scan_carry_steps_the_rng_low_byte() {
        // The selected slot (2, row 0) is scanned last against slot 0, which
        // sits one row higher: the gap underflows, so the scan leaves C clear
        // and the allocation steps the RNG by `$57` alone.
        let fliers = [
            drop_flier(2, 0x04, 34),
            Flier::default(),
            drop_flier(2, 0x12, 10),
            Flier::default(),
        ];
        let (paras, rng) = run_drop(&fliers, 0x0002, 0xff, 1);
        assert_eq!(paras[0].x, 11);
        assert_eq!(paras[0].status, 0x85);
        assert_eq!(paras[0].y, 0x1c);
        assert_eq!(rng, 0x0059);
    }

    #[test]
    #[should_panic(expected = "14-pixel row grid")]
    fn an_odd_row_gap_panics_the_grid_canary() {
        // `$04 - $05` wraps to `$FF` — odd, so the `$4491` loop would spin
        // forever on the machine; the domain refuses to imitate that.
        let fliers = [
            drop_flier(2, 0x05, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let _ = run_drop(&fliers, 0x0000, 0xff, 0);
    }

    #[test]
    fn the_wave_counter_picks_the_row_table() {
        // Wave 1: old_y `$12` is row 0 (fall distance `$85`), old_y `$04` is
        // row 1 (fall distance `$89`).
        let fliers = [
            drop_flier(2, 0x12, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, _) = run_drop(&fliers, 0x0000, 0xff, 1);
        assert_eq!(paras[0].status, 0x85);

        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, _) = run_drop(&fliers, 0x0000, 0xff, 1);
        assert_eq!(paras[0].status, 0x89);
    }

    #[test]
    fn the_direction_bit_moves_the_drop_column() {
        // old_status bit 1: 2 (fly right) → col = x + 1; 4 (fly left) →
        // col = x + 2.
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, _) = run_drop(&fliers, 0x0000, 0xff, 0);
        assert_eq!(paras[0].x, 11);

        let fliers = [
            drop_flier(4, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, _) = run_drop(&fliers, 0x0000, 0xff, 0);
        assert_eq!(paras[0].x, 12);
    }

    #[test]
    fn the_row_window_bounds_the_drop_column() {
        // Row 0's window is `$05..=$22`: cols 4 and 35 fall outside, 5 and 34
        // inside (the flier sits one column left of its drop point).
        for (old_x, drops) in [(3u8, false), (4, true), (33, true), (34, false)] {
            let fliers = [
                drop_flier(2, 0x04, old_x),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let (paras, _) = run_drop(&fliers, 0x0000, 0xff, 0);
            assert_eq!(paras[0] != Para::default(), drops, "col {}", old_x + 1);
        }
    }

    #[test]
    fn a_rightward_flier_blocks_the_row_below() {
        // Wave 1: the blocker sits on row 0 (old_y `$12`), the candidate on
        // row 1 (old_y `$04`). The blocker's rightward span `[8, 13]` shifts
        // right by the doubled row gap (2) to `[10, 15]`, which covers the
        // candidate's col 10 — the candidate is skipped, the blocker drops.
        let fliers = [
            drop_flier(2, 0x12, 10),
            drop_flier(2, 0x04, 9),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop(&fliers, 0x0000, 0xff, 1);
        assert_eq!(paras[0].x, 11);
        assert_eq!(paras[1], Para::default());
        assert_eq!(rng, 0x0058);
    }

    #[test]
    fn a_leftward_flier_blocks_the_row_below() {
        // The blocker flies left (old_status 4): its span `[12, 17]` shifts
        // LEFT by the doubled row gap to `[10, 15]`, covering the candidate's
        // col 10.
        let fliers = [
            drop_flier(4, 0x12, 12),
            drop_flier(4, 0x04, 8),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, _) = run_drop(&fliers, 0x0000, 0xff, 1);
        assert_eq!(paras[0].x, 14);
        assert_eq!(paras[1], Para::default());
    }

    #[test]
    fn the_rightward_span_clamps_at_zero() {
        // A rightward flier at column 1 would project span_left = `$FF`; the
        // machine's CPY/BPL clamp forces it to 0, so the blocker's shifted
        // span is `[2, 7]` — which covers the row-1 candidate's col 7. (The
        // blocker's own col 2 is outside row 0's window, so it never drops.)
        let fliers = [
            drop_flier(2, 0x12, 1),
            drop_flier(2, 0x04, 6),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop(&fliers, 0x0000, 0xff, 1);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
        assert_eq!(rng, 0x0000);
    }

    #[test]
    fn the_xor_threshold_can_veto_the_drop() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        // Threshold 0: any XOR clears it, so nothing allocates — but the RNG
        // still stepped once.
        let (paras, rng) = run_drop(&fliers, 0x0000, 0x00, 0);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
        assert_eq!(rng, 0x0058);
    }

    #[test]
    fn a_full_para_pool_vetoes_the_allocation() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut paras = [Para {
            status: 1,
            ..Para::default()
        }; PARA_SLOTS];
        let mut rng = 0x0000u16;
        let ground = [0u8; GROUND_COLUMNS];
        update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xff,
            },
        );
        // No free slot: the RNG still stepped once (low `$00 + $57 + 1`).
        assert_eq!(rng, 0x0058);
        assert!(paras.iter().all(|para| para.status == 1));
    }

    #[test]
    fn the_ground_cap_vetoes_the_allocation() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[11] = 4;
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut rng = 0x0000u16;
        update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xff,
            },
        );
        // `$43E5[11] + lane count = 4 + 0 ≥ 4`: no allocation, RNG stepped.
        assert_eq!(rng, 0x0058);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
    }

    #[test]
    fn the_lane_census_counts_live_paras_toward_the_cap() {
        let fliers = [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[11] = 3;
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = Para {
            status: 1,
            x: 11,
            ..Para::default()
        };
        let mut rng = 0x0000u16;
        update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xff,
            },
        );
        // The census charges the live para's column: 3 + 1 = 4 vetoes.
        assert_eq!(rng, 0x0058);
        assert_eq!(paras[1], Para::default());
    }

    #[test]
    fn one_gate_frame_can_drop_several_paras() {
        // Two rightward fliers on the same row: the same-row gap skips the
        // blocking scan, so both slots drop in one frame.
        let fliers = [
            drop_flier(2, 0x04, 10),
            drop_flier(2, 0x04, 20),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, rng) = run_drop(&fliers, 0x0000, 0xff, 0);
        assert_eq!(paras[0].x, 11);
        assert_eq!(paras[1].x, 21);
        // Slot 0 drops first (low `$00 + $57 + 1 = $58`), then slot 1
        // (low `$58 + $57 + 1 = $B0`).
        assert_eq!(rng, 0x00b0);
    }

    #[test]
    fn the_selection_rotates_the_rng_high_byte_four_times() {
        // No live flier: the selection loop still runs its four rotate
        // pairs. `$12 → $24 → $48 → $90 → $21` — each pair is a single
        // rotate whose carry-in is the byte's own bit 7 (the PLA discards
        // the first rotate's result).
        let fliers = [Flier::default(); FLIER_SLOTS];
        let (paras, rng) = run_drop(&fliers, 0x1234, 0xff, 0);
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
        assert_eq!(rng, 0x2134);
    }

    #[test]
    #[should_panic(expected = "wave counter outside the 0..=5 contract")]
    fn a_wave_counter_above_five_panics() {
        let fliers = [Flier::default(); FLIER_SLOTS];
        let _ = run_drop(&fliers, 0x0000, 0xff, 6);
    }

    #[test]
    #[should_panic(expected = "para x outside the 40-column contract")]
    fn a_para_column_above_thirty_nine_panics() {
        let fliers = [Flier::default(); FLIER_SLOTS];
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = Para {
            status: 1,
            x: 40,
            ..Para::default()
        };
        let mut rng = 0u16;
        let ground = [0u8; GROUND_COLUMNS];
        update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xff,
            },
        );
    }

    /// 【P197a】The selection loop's own RNG stores: one rotation per round plus a gate
    /// store after every rotation whose slot was accepted. Four fliers whose plans all
    /// land inside row 0's window make that eight steps - exactly [`RNG_STEPS_CAPACITY`],
    /// so this also witnesses that the log holds a full round without dropping one.
    #[test]
    fn the_selection_logs_four_rotations_and_the_gates_they_reach() {
        let fliers = [
            drop_flier(2, FLIER_ROWS[0], 0x10),
            drop_flier(2, FLIER_ROWS[0], 0x10),
            drop_flier(2, FLIER_ROWS[0], 0x10),
            drop_flier(2, FLIER_ROWS[0], 0x10),
        ];
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut rng = 0x3C5Au16;
        let ground = [0u8; GROUND_COLUMNS];
        let log = update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xFF,
            },
        );
        assert_eq!(
            log.overflow(),
            0,
            "a full selection round overflowed the step log"
        );
        let steps = log.steps();
        assert_eq!(
            steps.len(),
            8,
            "four accepted rounds should log a rotation and a gate each - the widest
             non-burst caller, and the ceiling 【P197a】 sized the log for; 【P198a】 grew              the capacity past it for the burst's 36, which is why the 8 is spelled here              and not read from the capacity"
        );
        // The machine's order: the rotation of a round, then the gate that round reaches.
        for (index, step) in steps.iter().enumerate() {
            let want = if index % 2 == 0 {
                RngWriter::FlierDropRotate
            } else {
                RngWriter::ParaDropGate
            };
            assert_eq!(step.writer, want, "step {index} is out of machine order");
        }
        // The rotations name their own round, in order.
        let rounds: Vec<u8> = steps.iter().step_by(2).map(|step| step.detail).collect();
        assert_eq!(
            rounds,
            vec![0, 1, 2, 3],
            "the rotations lost their round numbers"
        );
        // Every step moves exactly the byte its own site stores, so no step can be a
        // whole-word rewrite pretending to be a store.
        let mut previous = 0x3C5Au16;
        for step in steps {
            let low_moved = (step.rng_after & 0xFF) != (previous & 0xFF);
            let high_moved = (step.rng_after >> 8) != (previous >> 8);
            match step.writer {
                RngWriter::FlierDropRotate => assert!(
                    high_moved && !low_moved,
                    "rotation {:04X} -> {:04X} did not move only the high byte",
                    previous,
                    step.rng_after
                ),
                RngWriter::ParaDropGate => assert!(
                    low_moved && !high_moved,
                    "gate {:04X} -> {:04X} did not move only the low byte",
                    previous,
                    step.rng_after
                ),
                other => panic!("the selection logged a {other:?} step"),
            }
            previous = step.rng_after;
        }
        // The last store is the word the routine hands back.
        assert_eq!(steps.last().expect("logged steps").rng_after, rng);
    }

    /// 【P197a】A gate the threshold rejects is still a gate: the machine stores the word
    /// before it compares, so the log carries the step and the para does not appear.
    #[test]
    fn a_rejected_gate_is_still_logged() {
        let fliers = [
            drop_flier(2, FLIER_ROWS[0], 0x10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut rng = 0x0101u16;
        let ground = [0u8; GROUND_COLUMNS];
        let log = update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                // Every gate backs off: `low ^ high >= 0` is always true.
                para_drop_threshold: 0x00,
            },
        );
        let steps: Vec<_> = log
            .steps()
            .iter()
            .filter(|step| step.writer == RngWriter::ParaDropGate)
            .collect();
        assert_eq!(
            steps.len(),
            1,
            "the accepted round should still log its gate"
        );
        assert_eq!(
            steps[0].rng_after, rng,
            "the round ended on its gate store, so the log's last word is the routine's"
        );
        assert_eq!(
            paras,
            [Para::default(); PARA_SLOTS],
            "a threshold of zero drops nothing"
        );
    }

    /// 【P289c】The window cap is what keeps the allocation tail's column guard
    /// unreachable: a rightward flier at column 39 projects a drop column of 40,
    /// one past row 0's `$22` window edge. The selection loop still spends its
    /// four rotation stores, but `drop_para` never runs - so no `ParaDropGate`
    /// store is logged and no para appears.
    #[test]
    fn a_column_past_the_window_never_reaches_the_allocation_tail() {
        let fliers = [
            drop_flier(2, FLIER_ROWS[0], 39),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut paras = [Para::default(); PARA_SLOTS];
        let mut rng = 0x1234u16;
        let ground = [0u8; GROUND_COLUMNS];
        let log = update_para_drop(
            &fliers,
            0,
            0,
            0,
            &mut ParaDropWorld {
                paras: &mut paras,
                rng: &mut rng,
                ground: &ground,
                wave_counter: 0,
                para_drop_threshold: 0xFF,
            },
        );
        assert_eq!(log.overflow(), 0);
        let steps = log.steps();
        assert_eq!(
            steps.len(),
            4,
            "the selection should still spend its four rotations"
        );
        assert!(
            steps
                .iter()
                .all(|step| step.writer == RngWriter::FlierDropRotate),
            "a column past the window should log rotations only, never an allocation gate"
        );
        assert_eq!(paras, [Para::default(); PARA_SLOTS]);
    }

    /// 【P289c】The parity law's positive edge: a two-row-even difference (28 =
    /// two `$0E`) walks the `$4491` loop to zero and lands a para two rows below
    /// its flier. The flier's `old_y` is hand-set off the spawn table, but the
    /// difference is even - the property the guard actually checks.
    #[test]
    fn an_even_row_difference_terminates_the_loop_and_spawns_inside_the_board() {
        // Leftward flier (old_status 4): drop column = 20 + 2 = 22. old_y `$E8`
        // against row base `$04` (wave 0) gives a difference of `$1C` = 28, row 2.
        let fliers = [
            drop_flier(4, 0xE8, 20),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (paras, _) = run_drop(&fliers, 0x1234, 0xff, 0);
        assert_eq!(
            paras[0],
            Para {
                status: PARA_FALL_DIST[2],
                old_status: 0,
                x: 22,
                y: 0xF2,
                old_y: 0,
            },
            "a two-row-even difference should spawn a para two rows below its flier"
        );
        assert!(
            paras[1..].iter().all(|para| *para == Para::default()),
            "only the first para slot should be occupied"
        );
    }

    /// 【P289c】The parity law's negative edge, as a named witness for the guard:
    /// a hand-crafted odd difference (row base `$04` minus `old_y` `$03`) is
    /// refused before the `$4491` loop can spin. WARNING: never run this under a
    /// parity-inverting fang - the inverted guard would let the odd difference
    /// through and the loop would spin forever.
    #[test]
    #[should_panic(expected = "flier y off the 14-pixel row grid")]
    fn the_parity_guard_names_the_row_grid_instead_of_spinning() {
        let fliers = [
            drop_flier(2, 0x03, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let _ = run_drop(&fliers, 0x0000, 0xff, 0);
    }
}

#[cfg(test)]
mod bomb_drop_tests {
    use super::*;

    /// Runs `update_bomb_drop` once over fresh state and returns the diffed
    /// board (bombs, counter).
    fn run_bomb_drop(
        fliers: &[Flier; FLIER_SLOTS],
        bomber_mode: u8,
        delay_counter: u8,
        bomb_drop_counter: u8,
    ) -> ([Bomb; BOMB_SLOTS], u8) {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        let mut counter = bomb_drop_counter;
        update_bomb_drop(fliers, bomber_mode, delay_counter, &mut bombs, &mut counter);
        (bombs, counter)
    }

    /// A flier with the five fields the drop scan reads.
    fn bomb_flier(
        old_status: u8,
        old_y: u8,
        old_x_column: u8,
        old_x_pixel: u8,
        x_velocity: u8,
    ) -> Flier {
        Flier {
            old_status,
            old_y,
            old_x_column,
            old_x_pixel,
            x_velocity,
            ..Flier::default()
        }
    }

    /// A live rightward flier below the top row: column 5, pixel `$20`,
    /// velocity 3 — drop point 8, window `[3, 16)`, and no lane check below
    /// the top row.
    fn lower_right_flier() -> Flier {
        bomb_flier(2, 0x12, 5, 0x20, 3)
    }

    #[test]
    fn a_quiet_bomber_mode_stops_the_gate() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 0, 0, 4);
        assert_eq!(bombs, [Bomb::default(); BOMB_SLOTS]);
        assert_eq!(counter, 4);
    }

    #[test]
    fn a_pending_delay_stops_the_gate() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 1, 4);
        assert_eq!(bombs, [Bomb::default(); BOMB_SLOTS]);
        assert_eq!(counter, 4);
    }

    #[test]
    fn a_zero_drop_counter_stops_the_gate() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 0);
        assert_eq!(bombs, [Bomb::default(); BOMB_SLOTS]);
        assert_eq!(counter, 0);
    }

    #[test]
    fn two_occupied_bomb_records_stop_the_scan() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0].status = 1;
        bombs[1].old_status = 2;
        let mut counter = 4;
        update_bomb_drop(&fliers, 1, 0, &mut bombs, &mut counter);
        assert_eq!(
            bombs,
            [
                Bomb {
                    status: 1,
                    ..Bomb::default()
                },
                Bomb {
                    old_status: 2,
                    ..Bomb::default()
                },
            ]
        );
        assert_eq!(counter, 4);
    }

    #[test]
    fn the_first_free_record_is_slot_one() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // Both records are free: the scan takes slot 1 and leaves slot 0.
        assert_ne!(bombs[1], Bomb::default());
        assert_eq!(bombs[0], Bomb::default());
        assert_eq!(counter, 3);
    }

    #[test]
    fn the_slot_zero_fallback_takes_the_last_record() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[1].status = 1;
        let mut counter = 4;
        update_bomb_drop(&fliers, 1, 0, &mut bombs, &mut counter);
        assert_eq!(
            bombs[0],
            Bomb {
                status: 3,
                x_lo: 0x20,
                x_hi: 8,
                y: 0x1D,
                velocity_index: 0,
                ..Bomb::default()
            }
        );
        assert_eq!(
            bombs[1],
            Bomb {
                status: 1,
                ..Bomb::default()
            }
        );
        assert_eq!(counter, 3);
    }

    #[test]
    fn a_rightward_flier_drops_a_bomb() {
        let fliers = [
            lower_right_flier(),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        assert_eq!(
            bombs[1],
            Bomb {
                status: 3,
                x_lo: 0x20,
                x_hi: 8,
                y: 0x1D,
                velocity_index: 0,
                ..Bomb::default()
            }
        );
        assert_eq!(bombs[0], Bomb::default());
        assert_eq!(counter, 3);
    }

    #[test]
    fn a_leftward_flier_drops_one_column_west() {
        let fliers = [
            bomb_flier(8, 0x12, 0x1D, 0x20, 0x83),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        assert_eq!(
            bombs[1],
            Bomb {
                status: 0x83,
                x_lo: 0x20,
                x_hi: 0x1C,
                y: 0x1D,
                velocity_index: 0,
                ..Bomb::default()
            }
        );
        assert_eq!(counter, 3);
    }

    #[test]
    fn the_right_window_rejects_columns_outside_four_to_seven() {
        for column in [3, 8] {
            let fliers = [
                bomb_flier(2, 0x12, column, 0x20, 3),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
            assert_eq!(bombs, [Bomb::default(); BOMB_SLOTS], "column {column}");
            assert_eq!(counter, 4, "column {column}");
        }
    }

    #[test]
    fn the_left_window_rejects_columns_outside_one_c_to_one_f() {
        for column in [0x1B, 0x20] {
            let fliers = [
                bomb_flier(8, 0x12, column, 0x20, 0x83),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
            assert_eq!(bombs, [Bomb::default(); BOMB_SLOTS], "column {column:#04X}");
            assert_eq!(counter, 4, "column {column:#04X}");
        }
    }

    #[test]
    fn a_dead_flier_is_not_a_candidate() {
        let fliers = [
            bomb_flier(0, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        assert_eq!(bombs, [Bomb::default(); BOMB_SLOTS]);
        assert_eq!(counter, 4);
    }

    #[test]
    fn a_top_row_candidate_checks_the_other_fliers() {
        let fliers = [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x12, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // The lower flier's column 10 sits inside the `[2, 15)` window and
        // blocks the drop — but the point pre-write already landed, so the
        // stale byte stays in the bomb record.
        assert_eq!(
            bombs,
            [
                Bomb::default(),
                Bomb {
                    x_hi: 7,
                    ..Bomb::default()
                },
            ]
        );
        assert_eq!(counter, 4);
    }

    #[test]
    fn a_top_row_neighbour_never_blocks_the_lane() {
        let fliers = [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x04, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // The second flier shares the top row: the machine's `BEQ` skips
        // it, so even though its column sits inside the `[2, 15)` window it
        // never blocks.
        assert_eq!(
            bombs[1],
            Bomb {
                status: 3,
                x_hi: 7,
                y: 0x0F,
                velocity_index: 0,
                ..Bomb::default()
            }
        );
        assert_eq!(counter, 3);
    }

    #[test]
    fn a_lower_row_candidate_drops_without_the_lane_check() {
        let fliers = [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            bomb_flier(2, 0x12, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // Neither flier is on the top row, so the window `[3, 16)` is never
        // consulted and slot 0 drops straight through.
        assert_eq!(bombs[1].status, 3);
        assert_eq!(bombs[1].x_hi, 8);
        assert_eq!(counter, 3);
    }

    #[test]
    fn the_window_is_half_open_at_both_ends() {
        for (other_x, drops) in [(1, true), (2, false), (14, false), (15, true)] {
            let fliers = [
                bomb_flier(2, 0x04, 4, 0, 3),
                bomb_flier(2, 0x12, other_x, 0, 0),
                Flier::default(),
                Flier::default(),
            ];
            let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
            if drops {
                assert_eq!(bombs[1].status, 3, "other column {other_x}");
                assert_eq!(counter, 3, "other column {other_x}");
            } else {
                assert_eq!(
                    bombs,
                    [
                        Bomb::default(),
                        Bomb {
                            x_hi: 7,
                            ..Bomb::default()
                        },
                    ],
                    "other column {other_x}"
                );
                assert_eq!(counter, 4, "other column {other_x}");
            }
        }
    }

    #[test]
    fn the_first_qualifying_flier_wins() {
        let fliers = [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            bomb_flier(2, 0x12, 6, 0, 4),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // Slot 0 commits first and the routine returns: the bomb carries
        // slot 0's velocity, not slot 1's.
        assert_eq!(bombs[1].status, 3);
        assert_eq!(counter, 3);
    }

    #[test]
    fn a_collision_hands_the_lane_to_the_next_flier() {
        let fliers = [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x12, 7, 0, 4),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // Slot 0 (top row, point 7) is blocked by slot 1's column; slot 1
        // sits below the top row, skips the lane check and commits with
        // point 10.
        assert_eq!(
            bombs[1],
            Bomb {
                status: 4,
                x_hi: 10,
                y: 0x1D,
                velocity_index: 0,
                ..Bomb::default()
            }
        );
        assert_eq!(counter, 3);
    }

    #[test]
    fn a_rejected_candidate_leaves_its_point_behind() {
        let fliers = [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x04, 5, 0, 3),
            bomb_flier(2, 0x12, 10, 0, 0),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // The lower flier's column 10 blocks both top-row windows (`[2,
        // 15)` and `[3, 16)`), and its own column (10) sits outside the
        // right window, so nothing drops — but the last pre-write (point 8)
        // stays behind.
        assert_eq!(
            bombs,
            [
                Bomb::default(),
                Bomb {
                    x_hi: 8,
                    ..Bomb::default()
                },
            ]
        );
        assert_eq!(counter, 4);
    }

    #[test]
    fn a_retired_fliers_stale_mirror_still_blocks() {
        let fliers = [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(0, 0x12, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ];
        let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
        // The lane check never consults `old_status`: slot 1 is retired,
        // but its stale mirror still sits inside the `[2, 15)` window.
        assert_eq!(
            bombs,
            [
                Bomb::default(),
                Bomb {
                    x_hi: 7,
                    ..Bomb::default()
                },
            ]
        );
        assert_eq!(counter, 4);
    }

    #[test]
    fn a_leftward_top_row_flier_checks_the_upper_window() {
        for (other_x, drops) in [(30, false), (36, true)] {
            let fliers = [
                bomb_flier(8, 0x04, 0x1D, 0, 0x83),
                bomb_flier(2, 0x12, other_x, 0, 0),
                Flier::default(),
                Flier::default(),
            ];
            let (bombs, counter) = run_bomb_drop(&fliers, 1, 0, 4);
            // Point 28: window `[23, 36)`.
            if drops {
                assert_eq!(bombs[1].status, 0x83, "other column {other_x}");
                assert_eq!(bombs[1].x_hi, 0x1C, "other column {other_x}");
                assert_eq!(counter, 3, "other column {other_x}");
            } else {
                assert_eq!(
                    bombs,
                    [
                        Bomb::default(),
                        Bomb {
                            x_hi: 0x1C,
                            ..Bomb::default()
                        },
                    ],
                    "other column {other_x}"
                );
                assert_eq!(counter, 4, "other column {other_x}");
            }
        }
    }
}

/// P74d: the draw leg's kill scan, wired into the bomb frame.
///
/// The machine-side witnesses for the same entry live in `sabotage-semantic`'s
/// `domain_bomb_scan_tests`; these are the unit-level shape: which byte of the
/// sprite a record has to line up with, what a kill costs, and what a frame with
/// an empty window is required *not* to change.
#[cfg(test)]
mod bomb_scan_frame_tests {
    use super::*;
    use crate::screen::hires_line;

    /// A falling record: nothing drawn last frame, the sprite `frame` at
    /// `(row, column)`, and the first velocity step.
    fn falling(status: u8, row: u8, column: u8, frame: u8) -> Bomb {
        Bomb {
            old_status: 0,
            old_x_lo: 0,
            old_x_hi: 0,
            old_y: 0,
            status,
            x_lo: frame,
            x_hi: column,
            y: row,
            velocity_index: 0,
        }
    }

    /// The record's pixel field for `column`, at the lowest bit below the colour
    /// bit that `sprite_byte` carries — the only bits `$4FF6` can ever hold.
    fn pixel_for(column: u8, sprite_byte: u8) -> u8 {
        let bit = (0..7u16)
            .find(|bit| sprite_byte & (1 << bit) != 0)
            .expect("a pixel bit below the colour bit");
        let pixel = (u16::from(column) - 1) * 7 + bit;
        assert_eq!(x_pixel_to_column(pixel), column, "$4EDE resolves it back");
        assert_ne!(
            x_pixel_mask(pixel) & sprite_byte,
            0,
            "$4FF6 has to overlap the sprite byte"
        );
        u8::try_from(pixel).expect("the pixel field is a byte")
    }

    /// One frame's state, with everything the kill tail can reach present and
    /// zeroed, so any movement is a reading.
    struct Fixture {
        page: Screen,
        bombs: [Bomb; BOMB_SLOTS],
        window: BombScanWindow,
        shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        rng: u16,
        cursor: u8,
        gun_timer: u8,
        score: Bcd16,
        sound: [u8; 2],
    }

    impl Fixture {
        fn new(bombs: [Bomb; BOMB_SLOTS]) -> Self {
            Fixture {
                page: Screen::new(),
                bombs,
                window: BombScanWindow::default(),
                shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
                rng: 0x1234,
                cursor: 0,
                gun_timer: 0,
                score: Bcd16::ZERO,
                // A value no tail writes, so a quiet frame stays visibly quiet.
                sound: [0xee, 0xee],
            }
        }

        /// Light one page byte. Any non-zero byte is a contact for the leg,
        /// because the compare is against the merged result.
        fn light(&mut self, addr: u16, value: u8) {
            self.page.xor_draw(addr, &[value]);
        }

        /// Arm one record of the scan window: live, at `row`, pixel `pixel`, with
        /// its twin byte armed so a kill is observable.
        fn arm_record(&mut self, slot: usize, row: u8, pixel: u8) {
            self.window.slots[slot] = ScanRecord {
                status: 0xff,
                pixel,
                row,
                twin: 0xff,
            };
        }

        /// [`bomb_frame_with_screen_and_scan`] over the borrowed fixture.
        fn scan_frame(&mut self) -> BombScanFrame {
            let Self {
                page,
                bombs,
                window,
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

        /// [`bomb_frame_with_screen`] over the same state, for the equivalence
        /// case. The score and sound pair are outside that entry's world, so they
        /// keep their sentinels either way.
        fn page_only_frame(&mut self) -> BombScreenFrame {
            let Self {
                page,
                bombs,
                shrapnel,
                rng,
                cursor,
                gun_timer,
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

        /// A second fixture over the same starting state, for running both frame
        /// entries on one input.
        fn fork(&self) -> Fixture {
            Fixture {
                page: Screen::from_page(self.page.page()).expect("a page-sized buffer"),
                bombs: self.bombs,
                window: self.window,
                shrapnel: self.shrapnel,
                rng: self.rng,
                cursor: self.cursor,
                gun_timer: self.gun_timer,
                score: self.score,
                sound: self.sound,
            }
        }

        /// How many pool slots hold something.
        fn frags(&self) -> usize {
            self.shrapnel.iter().filter(|s| s.status != 0).count()
        }
    }

    /// The sprite frame the cases draw: its left bytes carry pixel bits and its
    /// right bytes are `$80`, colour only.
    const FRAME: u8 = 0;
    /// Row 0's left sprite byte of [`FRAME`].
    const LEFT_BYTE: u8 = 0xb8;

    #[test]
    fn a_kill_retires_the_bomb_and_pays_the_tail_once() {
        let mut f = Fixture::new([falling(1, 40, 10, FRAME), Bomb::default()]);
        // Row 0's left byte lands on a lit page byte: one contact, and the leg's
        // `$77` has already stepped, so the record it can kill sits on row 41.
        f.light(hires_line(40) + 10, 0x01);
        f.arm_record(3, 41, pixel_for(10, LEFT_BYTE));
        let frame = f.scan_frame();

        assert_eq!(
            frame.killed(),
            &[BombKill {
                bomb_slot: 0,
                scan_slot: 3
            }],
            "one contact, one matching record"
        );
        assert!(frame.video_contact[0], "$6AD8 raises $81 before scanning");
        assert_eq!(f.bombs[0].status, 0, "$6B06 retires the bomb mid-draw");
        assert_eq!(f.window.slots[3].twin, 0, "$6B01 zeroes the twin byte");
        assert_eq!(
            f.window.slots[3].status, 0xff,
            "and not the record's own status: a later byte can kill on it again"
        );
        assert_eq!(f.sound, [6, 0], "$6B22/$6B29, from the leg");
        assert_eq!(f.score, Bcd16::new(0x19, 0x00), "$6B25's +$19, packed BCD");
        assert_eq!(
            frame.active_count, 1,
            "$6A12 counts a bomb the draw just killed"
        );
        assert_eq!(f.gun_timer, 0, "the kill tail does not arm the gun timer");
        assert!(f.frags() > 0, "$6B2F's type-3 burst");
        assert_eq!(f.bombs[0].y, 41, "the motion still ran after the kill");
    }

    #[test]
    fn a_killed_bomb_counts_keeps_its_erase_and_falls_the_other_way() {
        // A left-falling record. A kill zeroes the status the motion re-reads at
        // $6A20, whose bit 7 is the direction, so this bomb's last frame moves
        // right — and it is still counted, still mirrored, and still checked
        // against the detonation floors.
        let mut f = Fixture::new([falling(0x81, 0x9a, 10, FRAME), Bomb::default()]);
        f.light(hires_line(0x9a) + 10, 0x01);
        f.arm_record(0, 0x9b, pixel_for(10, LEFT_BYTE));
        let frame = f.scan_frame();

        assert_eq!(frame.kill_count, 1);
        assert_eq!(frame.active_count, 1, "$6A12 never re-reads the status");
        assert_eq!(
            f.bombs[0].old_status, 0x81,
            "$69FF copies the status into the mirror before the draw, so next frame's \
             erase pass still owes this bomb a sprite"
        );
        assert_eq!(f.bombs[0].status, 0);
        assert_eq!(
            (f.bombs[0].x_lo, f.bombs[0].x_hi),
            (3, 10),
            "x_lo 0 + BOMB_DX[0] 3 = 3 stays in the tile: the killed bomb moved **right**. \
             Falling left it would have borrowed to (4, 9)."
        );
        assert_eq!(f.bombs[0].y, 0x9b);
        assert_eq!(
            f.gun_timer, 0xff,
            "the detonation check runs on the killed record too, and a kill always \
             raises $81"
        );
        assert_eq!(
            f.sound,
            [6, 0],
            "the detonation tail writes no sound of its own"
        );
        assert_eq!(f.score, Bcd16::new(0x19, 0x00), "nor any score");
    }

    #[test]
    fn the_record_has_to_sit_on_the_row_below_the_byte_that_contacted() {
        let seed = |row: u8| {
            let mut f = Fixture::new([falling(1, 40, 10, FRAME), Bomb::default()]);
            f.light(hires_line(40) + 10, 0x01);
            f.arm_record(0, row, pixel_for(10, LEFT_BYTE));
            f
        };

        let mut on_row = seed(40);
        let frame = on_row.scan_frame();
        assert_eq!(frame.kill_count, 0, "$6AEA compares the stepped $77");
        assert_eq!(on_row.bombs[0].status, 1, "a miss retires nothing");
        assert_eq!(on_row.window.slots[0].twin, 0xff, "and zeroes nothing");
        assert!(frame.video_contact[0], "the contact still raises $81");
        assert_eq!(on_row.sound, [0xee, 0xee], "and pays nothing");

        let mut below = seed(41);
        assert_eq!(below.scan_frame().kill_count, 1);
        assert_eq!(below.bombs[0].status, 0);
    }

    #[test]
    fn a_column_only_the_colour_bit_reaches_contacts_without_killing() {
        // $4FF6 only ever holds bits 0..=6, and this sprite's right column is $80
        // for every row: the right byte can light the flag and nothing else.
        let mut f = Fixture::new([falling(1, 40, 10, FRAME), Bomb::default()]);
        f.light(hires_line(40) + 11, 0x01);
        for slot in 0..BOMB_SCAN_SLOTS {
            f.arm_record(slot, 41, pixel_for(11, 0x7f));
        }
        let frame = f.scan_frame();

        assert_eq!(
            frame.kill_count, 0,
            "$6AFB and $7C leaves $80 & any mask empty"
        );
        assert!(
            frame.video_contact[0],
            "$6AA7 compares the whole byte, bit 7 included"
        );
        assert_eq!(f.bombs[0].status, 1);
        assert!(
            f.window.slots.iter().all(|r| r.twin == 0xff),
            "no record was touched"
        );
    }

    #[test]
    fn an_empty_window_makes_the_scan_entry_the_page_only_entry() {
        // Two records, so both passes run: slot 0 erases what last frame drew and
        // draws again, slot 1 only erases.
        let mut f = Fixture::new([
            Bomb {
                old_status: 1,
                old_x_lo: 2,
                old_x_hi: 12,
                old_y: 60,
                status: 1,
                x_lo: 2,
                x_hi: 12,
                y: 60,
                velocity_index: 0,
            },
            Bomb {
                old_status: 1,
                old_x_lo: 1,
                old_x_hi: 20,
                old_y: 70,
                status: 0,
                x_lo: 0,
                x_hi: 0,
                y: 0,
                velocity_index: 0,
            },
        ]);
        f.light(hires_line(60) + 12, 0x01);
        let mut page_only = f.fork();
        let expected = page_only.page_only_frame();
        let mut scanned = f.fork();
        let mine = scanned.scan_frame();

        assert_eq!(mine.kill_count, 0, "nothing live in the window to kill");
        assert_eq!(mine.active_count, expected.active_count);
        assert_eq!(mine.video_contact, expected.video_contact);
        assert_eq!(scanned.bombs, page_only.bombs, "both records");
        assert_eq!(
            scanned.page.page(),
            page_only.page.page(),
            "the whole page: the interleaved order writes the same bytes"
        );
        assert_eq!(scanned.shrapnel, page_only.shrapnel);
        assert_eq!(scanned.rng, page_only.rng, "the same draws in both orders");
        assert_eq!(scanned.cursor, page_only.cursor);
        assert_eq!(scanned.gun_timer, page_only.gun_timer);
        assert!(
            expected.video_contact[0],
            "the lit byte has to be a contact, or this compared two no-op frames"
        );
    }
}
/// The recorder [`Screen::arm_bomb_draw_log`] switches on beside
/// [`bomb_sprite_passes`]: what it must witness, and what it must never touch.
#[cfg(test)]
mod bomb_draw_log_tests {
    use super::*;

    /// A record that moved since the frame head: old triple and live triple
    /// differ in all three places (and use different animation frames, since the
    /// record's low x is also the index into the 7-frame cursor table), so the
    /// erase and the draw cannot be confused with each other.
    fn moved(old_y: u8, old_col: u8, y: u8, col: u8) -> Bomb {
        Bomb {
            old_status: 1,
            old_x_lo: 5,
            old_x_hi: old_col,
            old_y,
            status: 2,
            x_lo: 2,
            x_hi: col,
            y,
            velocity_index: 0,
        }
    }

    /// The recorder is a witness, not a writer: the page it leaves is
    /// byte-identical armed or unarmed, every answer it returns is the same, and
    /// what it records is the order the machine issues — per record the
    /// `$69E3`/`$69F4` erase of where the record *was*, then the `$69FF`/`$6A0F`
    /// draw of where it *is*, slot 0 before slot 1.
    #[test]
    fn the_bomb_recorder_sees_the_issue_order_and_writes_no_byte() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = moved(50, 20, 56, 22);
        bombs[1] = Bomb {
            status: 3,
            x_lo: 3,
            x_hi: 24,
            y: 60,
            ..Bomb::default()
        };

        let mut plain = Screen::new();
        let plain_flags = bomb_sprite_passes(&mut plain, &bombs);
        let mut armed = Screen::new();
        armed.arm_bomb_draw_log();
        let armed_flags = bomb_sprite_passes(&mut armed, &bombs);

        assert_eq!(plain_flags, armed_flags, "the recorder changes no answer");
        assert_eq!(armed.page(), plain.page(), "the recorder writes no byte");
        assert!(
            plain.bomb_draw_log().arrivals().is_empty(),
            "an unarmed screen records nothing at all"
        );

        let log = armed.bomb_draw_log();
        assert_eq!(
            log.overflow(),
            0,
            "both slots' full pair of passes must fit the fixed window"
        );
        let seen: Vec<(bool, u8, u8)> = log
            .arrivals()
            .iter()
            .map(|a| (a.arm, a.row, a.col))
            .collect();
        assert_eq!(
            seen,
            vec![(false, 50, 20), (true, 56, 22), (true, 60, 24)],
            "erase-then-draw per record, slot order, and a record with no old_status \
             draws without erasing"
        );
        assert_eq!(
            log.arrivals()[0].sprite,
            *bomb_image(bombs[0].old_x_lo),
            "the erase arrival carries the sprite the erase merged, which comes from \
             the old x, not the live one"
        );
        assert_eq!(
            log.arrivals()[1].sprite,
            *bomb_image(bombs[0].x_lo),
            "the draw arrival carries the live sprite"
        );
        // The window is a per-frame statement, not a growing one.
        armed.clear_bomb_draw_log();
        assert!(armed.bomb_draw_log().arrivals().is_empty());
    }

    /// The digest each arrival carries is the page **as it stood before that
    /// pass merged**, not the frame's page and not the page the pass leaves: the
    /// first arrival of a frame on a dark page carries the dark page's digest,
    /// and every later arrival carries one that only the earlier passes could
    /// have produced. That is what lets `sabotage-semantic` compare the domain's
    /// page moment against the machine's capture at `jsr $6A87`.
    #[test]
    fn each_arrival_carries_the_page_its_own_pass_read() {
        let dark = Screen::new().page_digest();
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = moved(50, 20, 56, 22);
        bombs[1] = Bomb {
            status: 3,
            x_lo: 3,
            x_hi: 24,
            y: 60,
            ..Bomb::default()
        };
        let mut armed = Screen::new();
        armed.arm_bomb_draw_log();
        bomb_sprite_passes(&mut armed, &bombs);
        let log = armed.bomb_draw_log();
        assert_eq!(
            log.arrivals().len(),
            3,
            "the census above pinned this shape"
        );
        let seen: Vec<u32> = log.arrivals().iter().map(|a| a.page_digest).collect();
        assert_eq!(
            seen[0], dark,
            "the first pass of a frame read an untouched page"
        );
        assert_ne!(
            seen[1], dark,
            "the erase pass merged something, so the next pass \
             must not claim the untouched page"
        );
        assert_ne!(
            seen[1], seen[2],
            "slot 0's draw pass moved the page again, and slot 1's \
             pass read that"
        );
        assert_ne!(
            seen[2],
            armed.page_digest(),
            "the digest is taken before the merge, so it cannot be the page this pass leaves"
        );
    }
}

/// P111a: the stride law the kill scan and the two shell writers disagree about,
/// and what that costs a kill.
#[cfg(test)]
mod shell_window_owner_tests {
    use super::{
        scan_alias, scan_slot_aliases, shell_record_bytes, shell_table_bytes, twin_target,
        zero_shell_twin, ScanAlias, ShellField, TwinTarget, BOMB_SCAN_STRIDE,
        BOMB_SCAN_TWIN_OFFSET, SHELL_RECORD_STRIDE,
    };
    use crate::entities::Shell;
    use crate::score::Fixed8x8;
    use crate::state::SHELL_SLOTS;

    fn record(fill: u8) -> Shell {
        Shell {
            active: fill,
            x: Fixed8x8::new(fill.wrapping_add(1), fill.wrapping_add(2)),
            y: Fixed8x8::new(fill.wrapping_add(3), fill.wrapping_add(4)),
            dx: Fixed8x8::new(fill.wrapping_add(5), fill.wrapping_add(6)),
            dy: Fixed8x8::new(fill.wrapping_add(7), fill.wrapping_add(8)),
        }
    }

    const fn alias(slot: usize, field: ShellField) -> ScanAlias {
        ScanAlias { slot, field }
    }

    /// Every scan slot's three reads, named. This is the whole attribution in one
    /// table: the scan walks `$42F5 + 5*i` over a table its authors fill nine bytes
    /// at a time, so **only slot 0 reads a record** — the other seven read motion
    /// deltas and a neighbour's position as if they were status, pixel and row.
    #[test]
    fn seven_of_the_eight_scan_slots_read_a_straddle_not_a_record() {
        use ShellField::{Active, DxHi, DxLo, DyHi, DyLo, XHi, XLo, YHi, YLo};
        let expected: [[ScanAlias; 3]; 8] = [
            [alias(0, Active), alias(0, XHi), alias(0, YHi)],
            [alias(0, DxHi), alias(0, DxLo), alias(0, DyLo)],
            [alias(1, XHi), alias(1, XLo), alias(1, YLo)],
            [alias(1, DxLo), alias(1, DyHi), alias(2, Active)],
            [alias(2, XLo), alias(2, YHi), alias(2, DxHi)],
            [alias(2, DyHi), alias(2, DyLo), alias(3, XHi)],
            [alias(3, YHi), alias(3, YLo), alias(3, DxLo)],
            [alias(3, DyLo), alias(4, Active), alias(4, XLo)],
        ];
        for (slot, want) in expected.iter().enumerate() {
            assert_eq!(scan_slot_aliases(slot), *want, "scan slot {slot}");
        }
        // Two consequences the frame has to live with, straight off the table.
        let coherent = expected
            .iter()
            .filter(|triple| **triple == [alias(0, Active), alias(0, XHi), alias(0, YHi)])
            .count();
        assert_eq!(coherent, 1, "only offset 0 names a status byte");
        // The walk reaches offset 3*5+3 == 38 at most, so it never sees past
        // shell record 4 — five of the board's eight shells can be killed at all.
        let highest = (0..8)
            .flat_map(|slot| scan_slot_aliases(slot).map(|a| a.slot))
            .max()
            .expect("eight slots");
        assert_eq!(highest, 38 / SHELL_RECORD_STRIDE);
        assert_eq!(
            7 * BOMB_SCAN_STRIDE + 3,
            38,
            "the walk's last read; the table itself reaches {}",
            SHELL_RECORD_STRIDE * SHELL_SLOTS - 1
        );
    }

    /// The twin window `$431D + 5*i` is `$42F5 + 40 + 5*i`: seven of the eight
    /// bytes a kill may zero belong to a shell record that is still flying, and
    /// one of those seven is a record's **status** byte.
    #[test]
    fn a_kills_twin_is_another_shells_byte_seven_times_in_eight() {
        use ShellField::{Active, DxHi, DxLo, DyHi, XHi, XLo, YLo};
        let expected: [TwinTarget; 8] = [
            TwinTarget::Shell {
                slot: 4,
                field: YLo,
            },
            TwinTarget::Shell {
                slot: 5,
                field: Active,
            },
            TwinTarget::Shell {
                slot: 5,
                field: DxHi,
            },
            TwinTarget::Shell {
                slot: 6,
                field: XHi,
            },
            TwinTarget::Shell {
                slot: 6,
                field: DxLo,
            },
            TwinTarget::Shell {
                slot: 7,
                field: XLo,
            },
            TwinTarget::Shell {
                slot: 7,
                field: DyHi,
            },
            TwinTarget::Outside { address: 0x4340 },
        ];
        for (slot, want) in expected.iter().enumerate() {
            assert_eq!(twin_target(slot), *want, "scan slot {slot}");
            assert_eq!(
                BOMB_SCAN_TWIN_OFFSET + slot * BOMB_SCAN_STRIDE,
                match twin_target(slot) {
                    TwinTarget::Shell { slot, field } =>
                        SHELL_RECORD_STRIDE * slot + field.offset(),
                    TwinTarget::Outside { address } => usize::from(address - 0x42f5),
                },
                "the twin's offset must be the address arithmetic and the table's, same number"
            );
        }
    }

    /// And the store has no branch in it: whatever byte the offset names becomes
    /// zero, so a kill really does switch a flying shell off (slot 1's twin) or
    /// erase a sub-pixel of its position (slot 0's, slot 6's).
    #[test]
    fn zeroing_a_twin_writes_the_shell_record_the_table_names() {
        let base: [_; SHELL_SLOTS] = std::array::from_fn(|slot| record(0x10 * slot as u8 + 1));
        for slot in 0..8 {
            let mut shells = base;
            let mut tail = 0xff;
            let target = zero_shell_twin(&mut shells, &mut tail, slot);
            assert_eq!(target, twin_target(slot));
            match target {
                TwinTarget::Shell { slot: s, field } => {
                    let bytes = shell_record_bytes(&shells[s]);
                    assert_eq!(bytes[field.offset()], 0, "{target:?} did not zero");
                    for (other, before) in base.iter().enumerate() {
                        if other == s {
                            let changed = (0..SHELL_RECORD_STRIDE)
                                .filter(|f| {
                                    shell_record_bytes(&shells[s])[*f]
                                        != shell_record_bytes(before)[*f]
                                })
                                .collect::<Vec<_>>();
                            assert_eq!(changed, vec![field.offset()], "{target:?} wrote more");
                        } else {
                            assert_eq!(&shells[other], before, "{target:?} strayed");
                        }
                    }
                }
                TwinTarget::Outside { .. } => {
                    assert_eq!(tail, 0, "{target:?} left the outside byte");
                    assert_eq!(shells, base, "{target:?} wrote into the table");
                }
            }
        }
    }

    /// The derivation the frame needs: laying the modelled records down at nine
    /// and reading them back at five reproduces the window byte for byte, and the
    /// only byte that cannot come from the table is slot 7's twin.
    #[test]
    fn the_window_is_the_record_table_read_at_stride_five() {
        let shells: [Shell; SHELL_SLOTS] =
            std::array::from_fn(|slot| record(0x0f * slot as u8 + 0x07));
        let bytes = shell_table_bytes(&shells);
        assert_eq!(bytes.len(), SHELL_RECORD_STRIDE * SHELL_SLOTS);
        for (slot, want) in shells.iter().enumerate() {
            assert_eq!(&bytes[slot * 9..slot * 9 + 9], shell_record_bytes(want));
        }
        let window = super::BombScanWindow::from_shell_records(&shells, 0xa5);
        for (slot, seen) in window.slots.iter().enumerate() {
            let base = slot * BOMB_SCAN_STRIDE;
            assert_eq!(seen.status, bytes[base]);
            assert_eq!(seen.pixel, bytes[base + 1]);
            assert_eq!(seen.row, bytes[base + 3]);
            let twin = BOMB_SCAN_TWIN_OFFSET + base;
            assert_eq!(
                seen.twin,
                if twin < bytes.len() {
                    bytes[twin]
                } else {
                    0xa5
                }
            );
        }
        // Slot 0 alone reads a live record's own triple; check it reads record 0's
        // status, x.hi and y.hi rather than anything the alias table would deny.
        assert_eq!(scan_alias(0), alias(0, ShellField::Active));
        assert_eq!(window.slots[0].status, shells[0].active);
        assert_eq!(window.slots[0].pixel, shells[0].x.hi);
        assert_eq!(window.slots[0].row, shells[0].y.hi);
    }
}
