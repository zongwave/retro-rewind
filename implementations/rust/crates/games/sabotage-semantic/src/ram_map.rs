//! The machine-address registry for `sabotage-semantic`'s production layers.
//!
//! The standard (user standing order, 2026-12-15) is that a 16-bit address in Rust
//! code gets a name whose documentation says where it comes from, instead of being
//! retyped at each use. [`crate::hex_ledger_tests`] enforces that on this crate's
//! production files; this module is where the names live.
//!
//! # Why a registry rather than a constant per module
//!
//! The fused routine layer ([`crate::semantic_routines`]) and the RAM projection
//! ([`crate::domain_export`]) walk the **same** layout: the routine layer executes the
//! ROM's own `LDA $42E4`, the projection reads `$42E4` into
//! [`sabotage_domain::DomainSnapshot::rng_state`]. Two modules spelling the same
//! address separately are two things to get wrong, and the day one of them is corrected
//! the other silently disagrees. So the literal is written **once here**, and each
//! consumer binds it under the name its own vocabulary uses
//! (`domain_export::RNG_STATE = crate::ram_map::RNG_WORD_LO`). The addresses this batch
//! registered are the ones the routine layer actually writes inline; the rest of
//! `domain_export`'s addresses fold in the same way, and until they do their literals
//! are counted by the ledger rather than hidden.
//!
//! # Two numbers that are not addresses
//!
//! [`STACK_PAGE`] is the 6502's own page-one stack, and [`HIGH_BYTE_MASK`] /
//! [`LOW_BYTE_MASK`] are byte surgery on a pointer pair — neither is a Sabotage
//! variable, and both fail the same test the gate asks of a wide literal: *what is
//! this number?* has an answer, so it gets a name.

/// `$42E4`: the power-on RNG word's low byte — the word [`crate::domain_opening_tests`]
/// parks to ride a life on another seed, and the word
/// [`sabotage_domain::DomainSnapshot::rng_state`] carries.
pub(crate) const RNG_WORD_LO: u16 = 0x42e4;
/// `$42E5`: the same word's high byte. The machine draws from the pair before it steps
/// it, which is why a seed has to be installed **before** the opening frame, not after.
pub(crate) const RNG_WORD_HI: u16 = 0x42e5;

/// `$4D5E`: the high bytes of the 192 HIRES line addresses, indexed by a record's row.
/// [`sabotage_domain::HIRES_ROWS`] is the table's length, and
/// [`sabotage_domain::hires_line`] is the same law in the domain.
pub(crate) const HIRES_ROW_HIGH_TABLE: u16 = 0x4d5e;
/// `$4E1E`: the low bytes of the same table. The two tables butt together
/// (`$4D5E + 192 == $4E1E`), which is why an over-row read is a real address rather than
/// a fault — see [`sabotage_domain::line_address_raw`].
pub(crate) const HIRES_ROW_LOW_TABLE: u16 = 0x4e1e;

/// `$42EA`: the angle the barrel has actually reached this frame, as opposed to
/// [`crate::domain_export`]'s desired angle. The one-frame lag between the two is what
/// 【P153a】's score-against-the-previous-ask accounting is measuring.
pub(crate) const CURRENT_GUN_ANGLE: u16 = 0x42ea;
/// `$42E8`: the gun-destroy timer. `$FF` means "whatever retired the bomb just armed the
/// countdown", and the frame's late entry reloads `$64` and decrements — 【P157a】 read
/// those three stores in one frame.
pub(crate) const GUN_DESTROY_TIMER: u16 = 0x42e8;
/// `$42D9`: the frame's delay counter, the byte the key loop and the frame body wind down.
pub(crate) const DELAY_COUNTER: u16 = 0x42d9;
/// `$42EF`: the wave counter, the state that decides which phase the phase table is in.
pub(crate) const WAVE_COUNTER: u16 = 0x42ef;

/// `$6CD5`: which voice row the sound player is sounding (`$80..=$FF` means idle).
/// [`sabotage_domain::advance_sound`] is the player as one transition.
pub(crate) const SOUND_EFFECT: u16 = 0x6cd5;
/// `$6CD6`: the step index inside that voice row.
pub(crate) const SOUND_STEP: u16 = 0x6cd6;

/// `$4345`: the first flier record's first byte (`old_status`). Records are
/// [`crate::domain_export::FLIER_STRIDE`] bytes apart.
pub(crate) const FLIER_BASE: u16 = 0x4345;
/// `$4346`: a flier record's `old_y` — the row its last draw painted, which is where its
/// erase pass goes looking.
pub(crate) const FLIER_OLD_Y: u16 = FLIER_BASE + 1;
/// `$4347`: a flier record's `old_x_column`.
pub(crate) const FLIER_OLD_X_COLUMN: u16 = FLIER_BASE + 2;
/// `$4349`: a flier record's live `status`, four bytes past the mirror pair the erase
/// pass reads.
pub(crate) const FLIER_STATUS: u16 = FLIER_BASE + 4;
/// `$4348`: a flier record's `old_x_pixel` — the pixel phase its last draw painted. Both draw
/// and erase read it as the shape index, and a dropped bomb takes it as its own x pixel at
/// `$69B6`. Same offset [`crate::domain_export::flier`] projects as `old_x_pixel`.
pub(crate) const FLIER_OLD_X_PIXEL: u16 = FLIER_BASE + 3;
/// `$434A`: a flier record's live `y` — the row this frame's draw paints, and the row the
/// update pass keeps as [`FLIER_OLD_Y`] for next frame's erase.
pub(crate) const FLIER_Y: u16 = FLIER_BASE + 5;
/// `$434B`: a flier record's live `x_column` — the 7-pixel column it lives in; the update pass
/// retires the record once this byte leaves the `[$2B, $FD]` band.
pub(crate) const FLIER_X_COLUMN: u16 = FLIER_BASE + 6;
/// `$434C`: a flier record's live `x_pixel` — the offset inside [`FLIER_X_COLUMN`], wrapped
/// mod 7 by the update pass and mirrored into [`FLIER_OLD_X_PIXEL`] each frame.
pub(crate) const FLIER_X_PIXEL: u16 = FLIER_BASE + 7;
/// `$434D`: a flier record's signed `x_velocity` — its sign is what the update pass and the
/// drop-lane choice read as "leftward", and it is the byte a new bomb takes as its status at
/// `$69B6`.
pub(crate) const FLIER_X_VELOCITY: u16 = FLIER_BASE + 8;
/// `$434E`: a flier record's `y_velocity`, which the update pass adds into [`FLIER_Y`] at the
/// tail of the record's turn.
pub(crate) const FLIER_Y_VELOCITY: u16 = FLIER_BASE + 9;

/// `$436D`: the first paratrooper record's `status`. Records are
/// [`crate::domain_export::PARA_STRIDE`] bytes apart.
pub(crate) const PARA_BASE: u16 = 0x436d;
/// `$436E`: a para record's `old_status`, the byte its erase leg reads.
pub(crate) const PARA_OLD_STATUS: u16 = PARA_BASE + 1;
/// `$436F`: a para record's column.
pub(crate) const PARA_X: u16 = PARA_BASE + 2;

/// `$43E5`: the ground band's first byte — the dug columns the saboteur walks on.
pub(crate) const GROUND_BASE: u16 = 0x43e5;
/// `$5B2D`: the extra-drop byte the para spawner reads to decide a second drop.
pub(crate) const PARA_EXTRA_DROP: u16 = 0x5b2d;

/// `$585E`: a shrapnel record's column, `$586C` its x velocity, `$5888` its y velocity,
/// `$5896` its status — four parallel arrays, twelve bytes apart per field, which is the
/// layout [`sabotage_domain::Screen::shrapnel_pass`] draws from.
pub(crate) const SHRAPNEL_X_COLUMN: u16 = 0x585e;
/// See [`SHRAPNEL_X_COLUMN`].
pub(crate) const SHRAPNEL_X_VELOCITY: u16 = 0x586c;
/// See [`SHRAPNEL_X_COLUMN`].
pub(crate) const SHRAPNEL_Y_VELOCITY: u16 = 0x5888;
/// See [`SHRAPNEL_X_COLUMN`].
pub(crate) const SHRAPNEL_STATUS: u16 = 0x5896;

/// `$6B51`: a bomb record's live `status` — the byte every retirement path in
/// 【P156a】–【P159a】's list writes, and the one the draw pass' own shell check would
/// write at `$6B06`.
pub(crate) const BOMB_STATUS: u16 = 0x6b51;
/// `$6B49`: a bomb record's `old_status` — the mirror the erase pass reads, and the byte
/// `$6A01`'s neighbour `sta $6B49,X` writes from the live [`BOMB_STATUS`] each frame.
/// Nine one-byte-per-slot arrays make one record; [`crate::domain_export::bomb`] projects
/// the same nine offsets into `sabotage_domain::Bomb`, which is what keeps this list and
/// that struct from drifting apart.
pub(crate) const BOMB_OLD_STATUS: u16 = 0x6b49;
/// `$6B4B`: a bomb record's `old_x_lo` — the low byte of the x the erase pass draws at.
pub(crate) const BOMB_OLD_X_LO: u16 = 0x6b4b;
/// `$6B4D`: a bomb record's `old_x_hi`; the shell pass' hit test reads **this** pair,
/// which is why an overlap can be eaten before the draw pass ever scans for it (【P156a】).
pub(crate) const BOMB_OLD_X_HI: u16 = 0x6b4d;
/// `$6B4F`: a bomb record's `old_y` — the row its erase pass paints over.
pub(crate) const BOMB_OLD_Y: u16 = 0x6b4f;
/// `$6B53`: a bomb record's live `x_lo`, integrated by [`BOMB_DX_TABLE`] with a 7-pixel
/// tile wrap.
pub(crate) const BOMB_X_LO: u16 = 0x6b53;
/// `$6B55`: a bomb record's live `x_hi`, the carry side of that same wrap.
pub(crate) const BOMB_X_HI: u16 = 0x6b55;
/// `$6B57`: a bomb record's live `y`; `$9B` is the floor it is compared against
/// (`BOMB_GROUND_FLOOR` in the frame model), below which the record either hits the gun
/// or is retired.
pub(crate) const BOMB_Y: u16 = 0x6b57;
/// `$6B59`: a bomb record's `velocity_index` — a phase counter `INC`ed once per frame, and
/// the index both speed tables are read with.
pub(crate) const BOMB_VELOCITY_INDEX: u16 = 0x6b59;
/// `$6B5B`: the bomb's **horizontal speed table**, read as `$6B5B,Y` with
/// [`BOMB_VELOCITY_INDEX`] in `Y`; the domain calls it `bomb_dx`
/// ([`sabotage_domain::updates`] and `domain_bomb_tests` pin its 54 bytes).
pub(crate) const BOMB_DX_TABLE: u16 = 0x6b5b;
/// `$6B91`: the bomb's **vertical speed table**, `bomb_dy`, read the same way and sitting
/// immediately after [`BOMB_DX_TABLE`].
pub(crate) const BOMB_DY_TABLE: u16 = 0x6b91;
/// `$6CD7`: the live-bomb tally the frame's bomb pass zeroes on entry and `INC`s once per
/// record it draws — the count `domain_export` exports as `active_bomb_count`.
pub(crate) const ACTIVE_BOMB_COUNT: u16 = 0x6cd7;

/// `$4FF6`: the table mapping a drawn x coordinate to its pixel-within-byte. Paired with
/// [`crate::domain_export::XC_TO_BYTE_TABLE`].
pub(crate) const XC_TO_PIXEL_TABLE: u16 = 0x4ff6;

/// The 6502's stack page: a push writes `$0100 + sp`, so the read the fused layer models
/// at `$0100 | sp` is the machine's own dummy fetch, not a game variable.
pub(crate) const STACK_PAGE: u16 = 0x0100;
/// The high byte of a 16-bit word: `(hi & HIGH_BYTE_MASK) | (lo & LOW_BYTE_MASK)` is how
/// the routine layer rebuilds the address an indirect jump loads from its two vector
/// bytes — byte surgery on a pointer, not an address of its own.
pub(crate) const HIGH_BYTE_MASK: u16 = 0xff00;
/// The low byte of a 16-bit word. See [`HIGH_BYTE_MASK`].
pub(crate) const LOW_BYTE_MASK: u16 = 0x00ff;

// ——————————————————————————————————————————————————————————————
// 【P187a】the state bytes the fused layer touches most, named.
//
// Every name below is one this crate's witnesses and [`crate::domain_export`] have been
// using for batches; the routine layer was the last place still writing the digit. The
// docs say who attests each one, so a reader who doubts a name has a witness to read.
// ——————————————————————————————————————————————————————————————

/// `$42EB`/`$42EC`: the current score, little-endian word — the pair the retirement paths
/// pay into (【P156a】`+$19` for a shell-tail kill) and the pair the high-score print reads.
/// Attested as `domain_export::CUR_SCORE` and `SCORE_LO`/`SCORE_HI` in the frame witnesses.
pub(crate) const SCORE_LO: u16 = 0x42eb;
/// `$42EC`: high byte of [`SCORE_LO`].
pub(crate) const SCORE_HI: u16 = 0x42ec;

/// `$42D8`: the button-polling budget the fire check burns a step from each time it is
/// polled (at most three polls a frame — 【P149a】's `10,11,12,0` cadence). Attested as
/// `domain_button_tests::BUTTON_FIRE_COUNTER` and `domain_export::BUTTON_FIRE_COUNTER`.
pub(crate) const BUTTON_FIRE_COUNTER: u16 = 0x42d8;

/// `$42DA`: which plane is currently the bomber — the byte the wave clock hands a wave to
/// a flier and the bomb-drop gate reads. Attested as `domain_bomb_drop_tests::BOMBER_MODE`
/// and `domain_export::BOMBER_MODE`.
pub(crate) const BOMBER_MODE: u16 = 0x42da;

/// `$42DB`: the drop counter — how much longer the current bomber waits before releasing.
/// Decrement paths are what 【P154a】/【P155a】 read as "the word buys doors". Attested as
/// `domain_bomb_drop_tests::BOMB_DROP_COUNTER` and `domain_export::BOMB_DROP_COUNTER`.
pub(crate) const BOMB_DROP_COUNTER: u16 = 0x42db;

/// `$42DE`: the paddle-select byte — which of the two paddles a read answers for. It
/// flips every frame until armed (【P137a】/【P139a】), and the reload tail leaves it on the
/// port [`sabotage_domain::RELOAD_TAIL_BODY_PADDLE`] names (【P134a】顺序／【P185a】量得).
/// Attested as `domain_button_tests::PADDLE_NUM` and `domain_export::PADDLE_NUM`.
pub(crate) const PADDLE_NUM: u16 = 0x42de;

/// `$42DF`: the paddle-select armed flag — set, it stops the per-frame flip and every
/// frame reads the same port (【P150a】's "hold the button down" experiment). Attested as
/// `domain_button_tests::PADDLE_SEL_FLAG` and `domain_export::PADDLE_SEL_FLAG`.
pub(crate) const PADDLE_SEL_FLAG: u16 = 0x42df;

/// `$42E1`: the angle the turret is being steered *toward*, kept beside [`CURRENT_GUN_ANGLE`]
/// (which the barrel actually draws at). The five-field restart divergence 【P185a】 measured
/// is `desired_gun_angle` 52 vs `current_gun_angle` 4. Attested as
/// `domain_export::DESIRED_GUN_ANGLE`.
pub(crate) const DESIRED_GUN_ANGLE: u16 = 0x42e1;

/// `$5B28`: the side flag — which side of the screen the sabotage logic is working for
/// this pass. Attested as `domain_export::SABOTAGE_SIDE` and the ground-band / para-drop /
/// restart witnesses; 【P151a】 used it to ask who wrote the `$FF`.
pub(crate) const SABOTAGE_SIDE: u16 = 0x5b28;

/// `$5B26`: how many horizontal steps the saboteur's walk still owes. `prep_anim` arms it
/// with 7 and [`crate::semantic_routines::update_anim`] spends one per frame; a frame with
/// this **or** `$5B2D` non-zero takes the straight erase/draw path (the shape
/// `domain_walk_draw_tests` pins). Attested as `domain_ground_band_tests::PARA_HORIZ_MVMT`,
/// `domain_restart_tests::PARA_HORIZ_MVMT`, `domain_saboteur_tests::WALK_BASE` and
/// `domain_export::PARA_HORIZ_MVMT` (projection field `SaboteurWalk::horizontal_mvmt`).
pub(crate) const PARA_HORIZ_MVMT: u16 = 0x5b26;

/// `$5B27`: the walk-in-progress flag — `sabo_comm` raises it to 1 when it decides a side
/// really is moving (after the busy scan finds nothing flying), and `check_sabotage` reads
/// it back as "the trooper is walking". `init_game` clears it. Attested as
/// `domain_export::WALK_IN_PROGRESS` (`SaboteurWalk::walk_in_progress`) and
/// `domain_saboteur_tests` (`WALK_BASE + 1`, including the death/restart witnesses).
pub(crate) const WALK_IN_PROGRESS: u16 = 0x5b27;

/// `$5B29`: the high byte of the walking trooper's x. `prep_anim` stores it from `X`,
/// `got_set` carries it up when [`PARWALK_X_LO`] passes 7, and `on_right_5a49` borrows it
/// back (restoring the lo byte to 6) on the way down. Attested as
/// `domain_export::PARWALK_X_HI` (`SaboteurWalk::walk_x_hi`).
pub(crate) const PARWALK_X_HI: u16 = 0x5b29;

/// `$5B2A`: the low byte of the walking trooper's x — an eighth of a column, which is why
/// the two carry sites compare against 7. Attested as `domain_export::PARWALK_X_LO`
/// (`SaboteurWalk::walk_x_lo`); 【P177a】/【P184a】 walk witnesses read it through the
/// projection rather than the address.
pub(crate) const PARWALK_X_LO: u16 = 0x5b2a;

/// `$5B2B`: the walking trooper's y. `simple_move` derives it from the ground row under the
/// trooper plus four, and `got_set` adds the frame's vertical delta to it. Attested as
/// `domain_export::PARWALK_Y` (`SaboteurWalk::walk_y`); 【P208a】's second tooth is exactly
/// this `+4` (a `+5` goes red on the state ledger at frame 1,216).
pub(crate) const PARWALK_Y: u16 = 0x5b2b;

/// `$5B2C`: which of the four walker shapes the animation draws this frame (`0`/`1`/`2`/`3`
/// — `update_anim` dispatches on all four). `prep_anim` picks it from the height it found
/// and `got_height` rewrites it to 2 on the drop path. Attested as
/// `domain_export::SABO_ANIM_MODE` (`SaboteurWalk::anim_mode`).
pub(crate) const SABO_ANIM_MODE: u16 = 0x5b2c;

/// `$42D5`: how many bombers are alive this frame. `update_fliers` clears it and increments
/// once per bomber record it finds, `sabo_comm` treats a non-zero value as "the screen is
/// busy, do not start a walk", and the sound layer gates idle effects on it. Attested as
/// `domain_export::ACTIVE_BOMBER_COUNT`, `domain_flier_tests::BOMBER_COUNT`,
/// `domain_saboteur_tests::BOMBER_COUNT`, `domain_restart_tests::ACTIVE_BOMBER_COUNT`,
/// `domain_shell_chain_feed_tests::IDLE_ARM_GATE` and `domain_sound_tests::BOMBER_GATE`.
pub(crate) const ACTIVE_BOMBER_COUNT: u16 = 0x42d5;

/// `$6C5B`: the "gun base has been erased once already" flag. `explode_gun` draws the base
/// only while it reads zero and then raises it; restart clears it in the same pass that
/// repaints the pedestal, which is why the first explosion erases the pedestal again (see
/// [`sabotage_domain::DomainSnapshot::gun_base_drawn`]). Attested as
/// `domain_export::GUN_BASE_ONCE_FLAG`, `domain_gun_timer_tests::GUN_BASE_ONCE` and
/// `domain_restart_tests::ONCE_FLAG`.
pub(crate) const GUN_BASE_ONCE_FLAG: u16 = 0x6c5b;

/// `$4EDE`: the table turning a game x coordinate into the byte column it lands in, read
/// indexed (`LDA $4EDE,Y` / `LDY $4EDE,X`). Sister of [`XC_TO_PIXEL_TABLE`] (`$4FF6`),
/// which answers the pixel-within-byte for the same coordinate. Attested as
/// `domain_export::XC_TO_BYTE_TABLE`.
pub(crate) const XC_TO_BYTE_TABLE: u16 = 0x4ede;

/// `$6277`: the per-row table the flier's drawn rows come from — indexed by row, compared
/// against the ground band. Attested as `domain_flier_create_tests::FLIER_ROWS_TABLE` and
/// `domain_bomb_drop_tests::FLIER_ROWS_TABLE`.
pub(crate) const FLIER_ROWS_TABLE: u16 = 0x6277;

/// `$6429`: how many helicopters the current wave still owes — the counter a wave arms and
/// the create path decrements. Attested as `domain_saboteur_tests::HELI_COUNT` and
/// `domain_export::HELICOPTER_COUNT`; 【P155a】 showed dice move *this*, not the wave clock.
pub(crate) const HELI_COUNT: u16 = 0x6429;
