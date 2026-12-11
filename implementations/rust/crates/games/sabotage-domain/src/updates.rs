//! D4: fixed-step entity updates (in progress).
//!
//! Each function here re-expresses the per-frame entity update of one
//! compatibility routine as a pure state transition over the domain records.
//! Rendering side effects (HIRES XOR draws, the rotor-speaker loop) stay out
//! of the domain model by design; the cited routine entry lets
//! `sabotage-semantic` diff the entity-state result of the same frame.

use crate::entities::{Bomb, Flier, Para, Shell, Shrapnel};
use crate::rules::add_score;
use crate::score::{Bcd16, Fixed8x8};
use crate::spawn::{add_shrapnel, ShrapnelSpawn};
use crate::state::{
    SaboteurWalk, BOMB_SLOTS, FLIER_SLOTS, GROUND_COLUMNS, PARA_SLOTS, SHELL_SLOTS, SHRAPNEL_SLOTS,
};

/// Counters `$628A` recomputes from scratch at the start of every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlierFrame {
    /// `$6429`: active records with status `1..=5` (helicopters). Internal to
    /// the compatibility backend (rotor-sound delay); not exported.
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
    /// still counted). Not exported by `DomainSnapshot`; the tick drops it.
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
/// part of this slice: the video-contact flag (`$81`) has no domain contract
/// yet and the shrapnel tail belongs to the shrapnel slice. Fixtures keep the
/// records below the detonation floor until that slice lands.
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
        bomb.old_status = bomb.status;
        if bomb.status == 0 {
            continue;
        }
        frame.active_count = frame.active_count.wrapping_add(1);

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
    }
    frame
}

/// `$4D4A`: the landing row for each ground height 0..=15 — ground 0 stops
/// at `$B4` (180), five rows per height unit down to ground 11 (`$7D`), then
/// `$01/$02/$04/$08`. Heights of 16 and above are outside the contract: the
/// machine would read past the table into the `$4D5A` tail, which is not
/// modelled.
pub const PARA_STOP_ROW: [u8; 16] = [
    0xb4, 0xaf, 0xaa, 0xa5, 0xa0, 0x9b, 0x96, 0x91, 0x8c, 0x87, 0x82, 0x7d, 0x01, 0x02, 0x04, 0x08,
];

/// The state the `$4ABE` landing branch touches beyond the para records.
///
/// These are the shared resources a landing consumes: the ground table
/// (SafeLanding raises it, collateral lowers it), the shrapnel pool with its
/// RNG and cursor state (`explode_para` → [`add_shrapnel`]), and the BCD
/// score (`increase_score`). The sound events (`$6CD5`/`$6CD6`) and the draw
/// latch (`$79`) stay outside the domain contract, like the rotor counters.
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
///    The landing then branches on the latched pre-motion status (`$79`):
///    - chute (`>= 0`): SafeLanding — raise `ground[column]` by one. No
///      shrapnel, no score.
///    - free fall (`< 0`): when `ground[column]` is nonzero and the column
///      is not 16 or 21, the collateral branch runs first: lower the ground,
///      `increase_score(2, 0)`, then one `explode_para` burst. The
///      NoCollateral branch always runs afterwards (collateral falls
///      through): one more `explode_para` burst, then `increase_score(2, 0)`.
///      A free-falling para therefore spawns two bursts and adds 4 points on
///      a damaged column, one burst and 2 points on an undamaged column or
///      on either protected column.
///
/// `explode_para` (`$4D36`) is a type-0 spawn at the para's own (column,
/// row) with zero velocity biases; `increase_score` (`$5BB8`) XOR-ed the
/// delta's low byte into the RNG low byte before the decimal add, so the two
/// interleave with the bursts' RNG chains and the order above is observable.
///
/// The para-para collision rule lives in the erase draw's
/// `check_fall_hit` probe (same column, `y` window `[y-4, y+9]`, the updating
/// record excluded, hit marks `$FF` and spawns shrapnel); it is registered
/// here as pending evidence and kept out of fixtures by distinct columns.
///
/// Note: the JS idiom comment "five para records" is stale — the loop bound
/// `$28` with stride 5 walks eight records, matching `PARA_SLOTS`.
pub fn update_paras(paras: &mut [Para; PARA_SLOTS], world: &mut ParaWorld) {
    for para in paras.iter_mut() {
        para.old_y = para.y;
        let pre_status = para.status;
        para.old_status = pre_status;
        if pre_status == 0 {
            continue;
        }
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
        assert!(
            column < GROUND_COLUMNS,
            "para column {column} out of the ground table"
        );
        let ground_height = world.ground[column];
        assert!(
            ground_height < PARA_STOP_ROW.len() as u8,
            "ground height {ground_height} exceeds the stop-row table"
        );
        let stop_row = PARA_STOP_ROW[ground_height as usize];
        if stop_row >= para.y {
            continue;
        }

        // $4B12: clear the record. The stop row only goes into the zero-page
        // draw latch ($7D, rendering domain); the record keeps the
        // post-motion y and the next frame reads it as inactive.
        para.status = 0;
        para.old_status = 0;
        if (pre_status as i8) >= 0 {
            // $4B6B SafeLanding: the ground column rises by one.
            world.ground[column] = ground_height.wrapping_add(1);
            continue;
        }
        if ground_height != 0 && para.x != 16 && para.x != 21 {
            // $4B2F collateral: the ground falls by one, then score and the
            // first burst (the order is observable through the RNG).
            world.ground[column] = ground_height.wrapping_sub(1);
            increase_para_score(world);
            spawn_para_shrapnel(world, para);
        }
        // $4B4E NoCollateral (also the collateral fall-through): one more
        // burst, then the second score add.
        spawn_para_shrapnel(world, para);
        increase_para_score(world);
    }
}

/// `$5BB8` with the fixed +2 delta the para landings use: XOR the delta's
/// low byte into the RNG low byte, then the BCD add (wrapping, like the
/// machine's decimal ADC).
fn increase_para_score(world: &mut ParaWorld) {
    let rng = *world.rng;
    *world.rng = (rng & 0xff00) | u16::from(rng as u8 ^ 2);
    *world.score = add_score(*world.score, Bcd16::new(2, 0));
}

/// `$4D36` explode_para: a type-0 shrapnel burst at the para's own position.
fn spawn_para_shrapnel(world: &mut ParaWorld, para: &Para) {
    let spawn = ShrapnelSpawn {
        kind: 0,
        row: para.y,
        col_hi: para.x,
        ..ShrapnelSpawn::default()
    };
    let result = add_shrapnel(world.shrapnel, *world.rng, *world.shrapnel_cursor, &spawn);
    *world.rng = result.rng;
    *world.shrapnel_cursor = result.last_slot;
}

/// `$60B8`: the per-gun-angle shell velocity table, 53 entries of four
/// interleaved bytes `[dy_lo, dy_hi, dx_lo, dx_hi]` (`$60B8..$618B`), each
/// pair an 8.8 fixed-point pixel-per-step component. The profile is a unit
/// circle fan — `dy ≈ 256·sin`, `dx ≈ 256·cos` over the angle
/// sweep: entry 0 is all zeros, angle 1 flies straight along +x (`dx=256`),
/// angle 28 straight up (`dy=256`), angle 52 back down to the other side
/// (`dx=-252`). The game only ever indexes `4..=52` (see [`update_shells`]);
/// the bytes come from the sparse post-boot RAM image in `sabotage-semantic`'s
/// `data.rs`, and `domain_shell_tests.rs` pins them against the boot RAM.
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
///    in `shell_hits_para` / `shell_hits_bomb`.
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
/// step clamps without overshoot (`$41CA-$41E5`) — so the steered lookup
/// stays inside [`SHELL_DELTA_TABLE`]. Out-of-contract inputs panic rather
/// than silently diverge from the machine.
pub fn update_shells(shells: &mut [Shell; SHELL_SLOTS], steerable: u8, gun_angle: u8) {
    assert!(
        steerable <= 1,
        "is_steerable flag {steerable} outside the 0..=1 contract"
    );
    if steerable != 0 {
        assert!(
            (4..=52).contains(&gun_angle),
            "gun angle {gun_angle} outside the 4..=52 contract"
        );
    }
    for shell in shells.iter_mut() {
        if !shell.is_active() {
            continue;
        }
        let (dx, dy, steps) = if steerable != 0 {
            let index = gun_angle as usize * 4;
            (
                Fixed8x8::new(SHELL_DELTA_TABLE[index + 3], SHELL_DELTA_TABLE[index + 2]),
                Fixed8x8::new(SHELL_DELTA_TABLE[index + 1], SHELL_DELTA_TABLE[index]),
                8,
            )
        } else {
            (shell.dx, shell.dy, 12)
        };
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
///   the threshold tables and code bytes, not in ground. That state is
///   treated as outside the contract: the domain panics instead of silently
///   diverging, and the reachability question stays registered in the
///   sabotage-js HANDOFF.
/// - `exploding_gun_counter` is written `$FF` by the explode branch and read
///   nowhere else in the domain yet (the gun-explosion subsystem that
///   consumes it is a later slice).
pub fn check_sabotage(
    side: &mut u8,
    walk: &mut SaboteurWalk,
    ground: &mut [u8; GROUND_COLUMNS],
    paras: &[Para; PARA_SLOTS],
    active_bomber_count: u8,
    helicopter_count: u8,
    exploding_gun_counter: &mut u8,
) {
    if *exploding_gun_counter != 0 {
        return;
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
        return;
    }
    // SaboAnim ($5972): mid-walk frames only step; the cycle restarts when
    // both the horizontal countdown and the extra drop reach zero.
    if walk.extra_drop | walk.horizontal_mvmt != 0 {
        saboteur_update_anim(*side, walk);
        return;
    }
    sabo_cycle_start(*side, walk, ground, exploding_gun_counter);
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
/// neighbour column, dig the scanned column, re-seed the walk, then step it
/// (the machine falls through SimpleMove into UpdateAnim in the same frame).
fn sabo_cycle_start(
    side: u8,
    walk: &mut SaboteurWalk,
    ground: &mut [u8; GROUND_COLUMNS],
    exploding_gun_counter: &mut u8,
) {
    let (column, diff) = if side == 1 {
        sabo_scan_left(ground)
    } else {
        sabo_scan_right(ground)
    };
    let column = column as usize;
    if (side == 1 && column == 16) || (side == 2 && column == 21) {
        // ExplodeGun ($5993): the walker reached the gun boundary.
        *exploding_gun_counter = 0xff;
        return;
    }
    // NeedMove ($5999/$59B1): raise the neighbour column towards the gun.
    // The scan's A holds the pre-INC difference, so `diff` above already
    // reflects the pre-INC ground; the INC only changes the stored column.
    let neighbour = if side == 1 { column + 1 } else { column - 1 };
    ground[neighbour] = ground[neighbour].wrapping_add(1);
    // PrepAnim ($59B4): re-seed the walk, then dig the column it stands on.
    walk.walk_x_lo = 0;
    walk.horizontal_mvmt = 7;
    walk.walk_x_hi = column as u8;
    let dug = ground[column].wrapping_sub(1);
    ground[column] = dug;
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
    // SimpleMove ($59EC): the walker's row hangs four pixels above the stop
    // row of the dug column.
    assert!(
        dug < PARA_STOP_ROW.len() as u8,
        "dug ground height {dug} outside the 0..=15 contract"
    );
    walk.walk_y = PARA_STOP_ROW[dug as usize].wrapping_add(4);
    // UpdateAnim falls through from SimpleMove in the same frame.
    saboteur_update_anim(side, walk);
}

/// `$5981-$5991` (left) and `$599F-$59B1` (right): scan the columns towards
/// the gun for the first column the walker may claim. Returns the stopping
/// column plus its pre-dig height difference against the neighbour column —
/// the difference the scan's SBC left in A and the walk setup consumes.
///
/// Left: X counts 16 down, the column stops when nonzero and `ground[X] >=
/// ground[X+1]` (the SBC borrows only when the column is strictly lower than
/// its right neighbour). Right mirrors against the left neighbour.
fn sabo_scan_left(ground: &[u8; GROUND_COLUMNS]) -> (u8, u8) {
    let mut column: i32 = 17;
    loop {
        column -= 1;
        assert!(
            column >= 0,
            "saboteur left scan wrapped past column 0 — outside the contract (the machine reads $44E4 onward)"
        );
        let column = column as usize;
        let height = ground[column];
        if height == 0 {
            continue;
        }
        let neighbour = ground[column + 1];
        if height < neighbour {
            continue;
        }
        return (column as u8, height.wrapping_sub(neighbour));
    }
}

fn sabo_scan_right(ground: &[u8; GROUND_COLUMNS]) -> (u8, u8) {
    let mut column: i32 = 20;
    loop {
        column += 1;
        assert!(
            column <= 39,
            "saboteur right scan wrapped past column 39 — outside the contract (the machine reads $440D onward)"
        );
        let column = column as usize;
        let height = ground[column];
        if height == 0 {
            continue;
        }
        let neighbour = ground[column - 1];
        if height < neighbour {
            continue;
        }
        return (column as u8, height.wrapping_sub(neighbour));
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

#[cfg(test)]
mod tests {
    use super::*;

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
    }

    impl ParaLandingWorld {
        fn new() -> Self {
            Self {
                ground: [0; GROUND_COLUMNS],
                shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
                score: Bcd16::new(0x34, 0x12),
                rng: 0x1234,
                cursor: 0,
            }
        }

        fn para_world(&mut self) -> ParaWorld<'_> {
            ParaWorld {
                ground: &mut self.ground,
                shrapnel: &mut self.shrapnel,
                score: &mut self.score,
                rng: &mut self.rng,
                shrapnel_cursor: &mut self.cursor,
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
    #[should_panic(expected = "outside the 4..=52 contract")]
    fn a_gun_angle_outside_the_contract_panics() {
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00));
        update_shells(&mut shells, 1, 3);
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
    #[should_panic(expected = "left scan wrapped past column 0")]
    fn a_left_scan_without_a_stop_column_panics() {
        // Armed on flat ground: the machine would keep reading $43E5+X for
        // X=$FF.. — outside the contract, the domain panics instead.
        let walk = armed();
        sabo_once(
            1,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
    }

    #[test]
    #[should_panic(expected = "right scan wrapped past column 39")]
    fn a_right_scan_without_a_stop_column_panics() {
        let walk = armed();
        sabo_once(
            2,
            &walk,
            &[0u8; GROUND_COLUMNS],
            &[Para::default(); PARA_SLOTS],
            0,
            0,
            0,
        );
    }

    #[test]
    #[should_panic(expected = "outside the 0..=15 contract")]
    fn a_dug_column_above_the_stop_row_contract_panics() {
        // ground 17 at column 15 (armed walk): the scan stops there, the dig
        // leaves 16, and the stop-row lookup has no entry — contract break.
        let mut ground = [0u8; GROUND_COLUMNS];
        ground[15] = 17;
        let walk = armed();
        sabo_once(1, &walk, &ground, &[Para::default(); PARA_SLOTS], 0, 0, 0);
    }
}
