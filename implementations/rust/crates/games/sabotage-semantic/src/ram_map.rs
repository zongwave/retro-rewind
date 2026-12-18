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
/// `$4370`: a para record's **row** — the byte the motion path mirrors into
/// [`PARA_OLD_Y`] before descending, and the row the shell/shrapnel hit tests
/// read as the sprite's live position. Domain: [`sabotage_domain::Para`]'s `y`.
pub(crate) const PARA_Y: u16 = PARA_BASE + 3;
/// `$4371`: a para record's **previous row** — the sprite the page currently
/// shows, so the erase half and the shell-versus-para window (`$6018`) read
/// *this* byte, not [`PARA_Y`] (【P93a】's correction, `rules.rs`). Domain:
/// [`sabotage_domain::Para`]'s `old_y`. Together with [`PARA_Y`] this closes
/// the record: `status..old_y` is exactly [`crate::domain_export::PARA_STRIDE`]
/// bytes with no spare.
pub(crate) const PARA_OLD_Y: u16 = PARA_BASE + 4;

/// `$4B01` — ROM label `UpdateParas_Comm`: the para record loop's **write-new-row** join,
/// `STA $4370,X` into [`PARA_Y`]. The chute arm reaches it by `JMP $4B01` and the free-fall
/// arm falls through, so both motion arms end in one store. 【P228a】
pub(crate) const PARA_ROW_STORE_JOIN: u16 = 0x4b01;
/// `$4B40`: the return point of `$4B3D JSR $4BCB` (`draw_para_no_chute`) — the one-row body
/// splash the collateral arm paints at the **pre-dig** height's row of [`PARA_ROW_TABLE`]
/// (`sabotage_domain::PARA_STOP_ROW[height - 1]`, not the dug height: 【P228a】's witnesses
/// re-check that reading on the machine).
pub(crate) const PARA_SPRAY_RETURN: u16 = 0x4b40;
/// `$4B47`: the return point of `$4B44 JSR $5BB8` (`increase_score`) — the 2 points the
/// collateral arm pays for the column it just dug.
pub(crate) const PARA_COLLATERAL_SCORE_RETURN: u16 = 0x4b47;
/// `$4B4E` — ROM label `UpdateParas_NoCollateral`: head of the para loop's
/// **record-the-explosion-and-score** arm (`LDA #$07` into [`SOUND_EFFECT`]). The three
/// column guards at `$4B25`/`$4B29`/`$4B2D` branch **into** it when the column is exempt
/// from collateral damage, so it is a merge point, not just a fall-through.
pub(crate) const PARA_EXPLOSION_ARM: u16 = 0x4b4e;
/// `$4B5D`: the return point of `$4B5A JSR $4D36` (`explode_para`) — record the burst at the
/// record's own position and retire the record.
pub(crate) const PARA_EXPLOSION_RECORD_RETURN: u16 = 0x4b5d;
/// `$4B64`: the return point of `$4B61 JSR $5BB8` (`increase_score`) — the 2 points an
/// exploding para is worth even on an exempt column.
pub(crate) const PARA_EXPLOSION_SCORE_RETURN: u16 = 0x4b64;
/// `$4B7A` — ROM label `UpdateParas_EraseOld`: head of the para loop's **erase pass**
/// (`LDA #$01` / `STA $7E`, the mode byte the two drawing helpers read as "erase"). The
/// inactive-record branch jumps here so it skips the motion and landing work entirely.
pub(crate) const PARA_ERASE_PASS: u16 = 0x4b7a;
/// `$4B8B`: the return point of `$4B88 JSR $4BCB` (`draw_para_no_chute`) — erase the one-row
/// **body** sprite.
pub(crate) const PARA_ERASE_BODY_RETURN: u16 = 0x4b8b;
/// `$4B91`: the return point of `$4B8E JSR $4BE0` (the two-row chute drawer) — erase the
/// **chute** sprite.
pub(crate) const PARA_ERASE_CHUTE_RETURN: u16 = 0x4b91;
/// `$4B97` — ROM label `UpdateParas_Cont`: head of the para loop's **draw pass**
/// (`LDA #$00` / `STA $7E`), where the arms that just resolved motion, landing or
/// retirement merge again before repainting.
pub(crate) const PARA_DRAW_PASS: u16 = 0x4b97;
/// `$4BA8`: the return point of `$4BA5 JSR $4BCB` (`draw_para_no_chute`) — draw the one-row
/// body sprite, the pass that runs the `check_fall_hit` page scan.
pub(crate) const PARA_DRAW_BODY_RETURN: u16 = 0x4ba8;
/// `$4BAE`: the return point of `$4BAB JSR $4BE0` — draw the two-row chute sprite.
pub(crate) const PARA_DRAW_CHUTE_RETURN: u16 = 0x4bae;
/// `$4BB4` — ROM label `UpdateParas_Next`: the para loop's **next record** cell, and the
/// return point of `$4BB1 JSR $4BC3` (`delay_168`, under `UpdateParas_Inactive`). Steps the
/// `$78` cursor by [`crate::domain_export::PARA_STRIDE`] and leaves once it reaches `$28`.
pub(crate) const PARA_NEXT_RECORD: u16 = 0x4bb4;
/// `$4D4A` — ROM symbol `para_stop_row`: the **landing-row table**, one row per ground
/// height, read at `$4B0A` (the landing check), `$4B38` (the collateral splash, at the
/// pre-dig height) and `$59F0` (the saboteur's own walk row, `+ 4`). Domain:
/// [`sabotage_domain::PARA_STOP_ROW`]. It sits just **outside** the erased code range
/// `(0x4ABE, 0x4D4A)`, so the machine loads its bytes as data —
/// [`crate::domain_para_pass_naming_tests`] compares them entry by entry. 【P228a】
pub(crate) const PARA_ROW_TABLE: u16 = 0x4d4a;

/// `$43E5`: the ground band's first byte — the dug columns the saboteur walks on.
pub(crate) const GROUND_BASE: u16 = 0x43e5;

/// Ground columns the two half-city sum windows are **counted** over, when the four
/// single-column tests below fail to decide: `$5924` and `$5933` both open with
/// `LDX #$0F`, so each window is counted as sixteen columns.
///
/// ★The counter start is not the add count. Both loops spend their `DEX` **before** the
/// `BNE` that tests it (`$592C`/`$593B`), so the iteration that would read `base + 0`
/// never happens: each window **adds fifteen** columns and its own base column is never
/// read. Left window = `$43E6..$43F4`; right window = `$43FB..$4409`. ★Ground column 0
/// (`$43E5` itself) is therefore never summed **and** never tested — a column the side
/// pick cannot see at all. Pinned by
/// [`crate::domain_ground_band_tests::the_side_pick_reads_the_ground_flanks_around_the_crest_it_raises`].
pub(crate) const SIDE_PICK_WINDOW_COLUMNS: usize = 16;

/// Adds each sum window actually performs — [`SIDE_PICK_WINDOW_COLUMNS`] minus the base
/// column the `DEX`-before-`BNE` idiom skips.
pub(crate) const SIDE_PICK_WINDOW_ADDS: usize = SIDE_PICK_WINDOW_COLUMNS - 1;

/// The ground column just **right of the left window** — `$43F5`, i.e.
/// `GROUND_BASE + 16`. `check_sabotage`'s **first** test (`$5908` `LDA $43F5;
/// CMP #$04; BCS`) sends the saboteur to the half the left window covers when a column
/// this tall stands there.
///
/// ★Second job: this is also the **centre column** the walker scan stops on — see
/// [`GROUND_CENTRE_LEFT_COLUMN`]. The same number appears as `CPX #$10` twice more, at
/// `$4B27` (a landing para may not dig here) and `$598F`.
pub(crate) const SIDE_PICK_INNER_LEFT: u16 = GROUND_BASE + SIDE_PICK_WINDOW_COLUMNS as u16;

/// The next ground column **away from the centre** — `$43F4`, the **last** column of
/// the left window (the sum reaches exactly this far: `GROUND_BASE + SIDE_PICK_WINDOW_ADDS`). `check_sabotage`'s **third** test (`$5916`, bar `#$03`) reads it,
/// so a shoulder one step shorter still picks the same half.
pub(crate) const SIDE_PICK_OUTER_LEFT: u16 = SIDE_PICK_INNER_LEFT - 1;

/// The four ground columns `init_game` raises to `4` before the first wave: `$5D6A`
/// `LDA #$04` then four stores at `$5D6C/$5D6F/$5D72/$5D75` — `$43F6..$43F9`.
/// ★`check_sabotage` **never reads the crest**: the height that decides a side is the
/// flank below, and a witness pins that the crest can be maxed out without moving the
/// decision.
pub(crate) const GROUND_CREST_BASE: u16 = SIDE_PICK_INNER_LEFT + 1;

/// How many columns `init_game` paints with `#$04` — four stores, four columns.
pub(crate) const GROUND_CREST_COLUMNS: usize = 4;

/// The ground column just **right of the crest** — `$43FA`. The machine reads this
/// one byte **twice over**: `check_sabotage`'s **second** test (`$590F`, bar `#$04`
/// → the other half) and the **base of the right window** sum (`$5929` `ADC $43FA,X`).
/// The left window has no such double duty — its inner column sits one past its end —
/// so the two halves are asymmetric by exactly one column, and this is where that
/// asymmetry lives.
///
/// ★Second job: the **centre column** the right half's scan stops on — see
/// [`GROUND_CENTRE_RIGHT_COLUMN`], `CPX #$15` at `$4B2B` (no digging here either) and
/// `$59AD`.
pub(crate) const SIDE_PICK_INNER_RIGHT: u16 = GROUND_CREST_BASE + GROUND_CREST_COLUMNS as u16;

/// The **twin** of the ground table — `$43BD`, i.e. `GROUND_BASE − 40` =
/// `GROUND_BASE − [sabotage_domain::GROUND_COLUMNS]`. `init_game` clears the two tables
/// side by side in one loop (`$5D5F LDX #$24` with `$5D61 STA $43E5,X` and `$5D64 STA
/// $43BD,X`), so the same column number indexes both, forty bytes apart.
///
/// ★And it is the only thing that loop does: the whole ROM holds **one** reference to
/// `$43BD` (that store) and no read of the span at its own base. The single instruction
/// whose arithmetic can reach `$43BD..$43E4` is `check_sabotage`'s `$43E4,X` — whose `X`
/// never drops below 21 【P223a】, i.e. never below `$4409`. On the evidence this table is
/// **written and never read**; the witness poisons it and shows the walker scan is
/// unaffected. Pinning that is the point of naming it — an unread table with a name stops
/// looking like a missing feature.
pub(crate) const GROUND_TWIN_BASE: u16 = GROUND_BASE - sabotage_domain::GROUND_COLUMNS as u16;

/// The highest ground column `init_game` zeroes: `LDX #$24` counting **down to 1** (the
/// `DEX` sits after the stores and `BNE` tests it, so column `0` never runs). ★The number
/// is not arbitrary: derived from 【P222a】's window arithmetic it is exactly the last
/// column the right-hand sum adds — `init` clears precisely the columns the side pick can
/// see, and leaves the ones it cannot (`0`, and `37..39`) holding whatever RAM had. Pinned
/// by
/// [`crate::domain_ground_band_tests::the_init_clear_reaches_every_summed_column_and_stops_short_of_both_bases`].
pub(crate) const GROUND_INIT_LAST_COLUMN: u16 =
    SIDE_PICK_INNER_RIGHT - GROUND_BASE + SIDE_PICK_WINDOW_ADDS as u16;

/// The ground table addressed **one column to the right of itself** — `$43E6`, i.e.
/// `GROUND_BASE + 1`.
///
/// ★Not a second table. The left half's walker scan keeps `X` on the **candidate** column
/// and reaches its **centre-ward neighbour** by moving the *base* instead of the index:
/// `$5989 SEC` with `$598A SBC $43E6,X` compares `ground[X]` against `ground[X + 1]`, and
/// `$5999 INC $43E6,X` raises **that neighbour**. The candidate itself is only ever
/// **dug**, by `$59C1 DEC $43E5,X` in the walk setup that both halves then share, so the
/// raise and the dig never land on the same column. Pinned by
/// [`crate::domain_ground_band_tests::the_walker_scan_raises_the_centreward_neighbour_and_digs_the_column_it_lands_on`].
pub(crate) const GROUND_CENTREWARD_RIGHT_BASE: u16 = GROUND_BASE + 1;

/// The ground table addressed **one column to the left of itself** — `$43E4`, i.e.
/// `GROUND_BASE - 1`. The mirror of [`GROUND_CENTREWARD_RIGHT_BASE`]: the right half's
/// scan walks columns **up** from the centre (`$599F LDX #$14` then `INX`), so its
/// centre-ward neighbour sits **below** the candidate — `$59A8 SBC $43E4,X` and the
/// matching `INC $43E4,X` at `$59B1`.
pub(crate) const GROUND_CENTREWARD_LEFT_BASE: u16 = GROUND_BASE - 1;

/// Which ground column the **left** half's scan treats as the centre: `CPX #$10` at
/// `$598F`. A candidate **at** this column means there is no shoulder left to climb, and
/// the routine loads `#$FF` into [`GUN_DESTROY_TIMER`] (`$5993`) and returns **without
/// touching the ground table at all** — a walk that reaches the centre is the sabotage
/// itself, not another step. ★The same column number is `CPX #$10` at `$4B27`, where a
/// landing para is exempted from digging. Derived from [`SIDE_PICK_INNER_LEFT`] rather
/// than copied, because those two are one and the same column.
///
/// ★【P225a】Reaching this column is a **height** condition, not a column number. The scan
/// stops only when the candidate is **no lower** than its centre-ward neighbour (`$5989 SEC` /
/// `$598A SBC $43E6,X` / `$598D BCC`), and the city `init_game` paints has a shoulder of 3
/// against a crest of 4 — so the shoulder is skipped, the empty columns past it are skipped
/// too, and the scan walks **off the low end of the table**: `X` wraps to $FF, the dig lands
/// on `$44E4` and the raise on `$44E5`, and the 40-byte table itself is not touched. Pinned by
/// [`crate::domain_ground_band_tests::the_reseat_scan_stops_on_height_not_on_air_so_the_fresh_city_lets_it_walk_off_the_table`].
pub(crate) const GROUND_CENTRE_LEFT_COLUMN: u16 = SIDE_PICK_INNER_LEFT - GROUND_BASE;

/// Which ground column the **right** half's scan treats as the centre: `CPX #$15` at
/// `$59AD`, exempted from landing digs at `$4B2B`. ★Two columns, not one: the centre is a
/// band of six (`$43F5..$43FA` — the two inner flanks plus the four crest columns between
/// them), and each half stops on **its own** edge of it, which is why the two scans start
/// at `#$11` and `#$14` — one step outside their own centre column.
///
/// ★【P225a】The same height law runs here (`$59A7 SEC` / `$59A8 SBC $43E4,X` / `$59AB BCC`),
/// and the fresh city trips it the same way: column 21's shoulder of 3 sits under the crest
/// of 4, so the scan leaves through the **far** end — it digs the byte one past the table
/// (`$440D`, read back by `$40E4 LDA $440D,X`) and raises column 39 on the way out. The wall
/// named above only exists while the shoulder is at least as tall as the crest; a shoulder
/// level with it restores the stop-at-centre exit. Same witness as
/// [`GROUND_CENTRE_LEFT_COLUMN`].
pub(crate) const GROUND_CENTRE_RIGHT_COLUMN: u16 = SIDE_PICK_INNER_RIGHT - GROUND_BASE;

/// The next ground column **away from the centre** — `$43FB`, the **second** column of
/// the right window. `check_sabotage`'s **fourth** test (`$591D`, bar `#$03`).
pub(crate) const SIDE_PICK_OUTER_RIGHT: u16 = SIDE_PICK_INNER_RIGHT + 1;

/// The ground table's own **successor** — `$440D`, i.e. `GROUND_BASE + GROUND_COLUMNS`.
///
/// ★Not a column, and ★not a spare byte. The right half's reseat scan walks columns **up**
/// from the centre, and wherever the height law lets it leave the city this is the first byte
/// it reads, decides on, digs, and re-seeds the walk from — while its `INC` lands on column 39
/// (`$440C`), still inside the table. Pinned by
/// [`crate::domain_ground_band_tests::a_reseat_scan_that_leaves_the_fresh_city_digs_the_ramp_and_falls_through_the_floor`].
/// Its other name is [`PARA_DROP_RAMP`]'s entry 0, which is what makes that dig **loud**
/// rather than silent — see that constant.
#[allow(dead_code)] // ★the escape witnesses read it; no production line does, because the
                    // domain still asserts past the table edge — P227b is what moves it into the scan.
pub(crate) const GROUND_PAST_END: u16 = GROUND_BASE + sabotage_domain::GROUND_COLUMNS as u16;

/// The byte the **left** half's reseat scan digs once `X` steps past column 0 —
/// `$43E5 + $FF` = `$44E4`, a byte of the program image itself.
///
/// `DEX` runs before the loop's `BEQ` (`$5983`/`$5987`), so a scan that reaches column 0 with
/// every column below its centre-ward neighbour steps `X` to `$FF` and reads on. Against the
/// loaded code fill (`$FF`) the `$598A SBC $43E6,X` answers *no borrow*, so the scan stops on
/// the **first** byte outside the table and spends its dig and raise there. The domain
/// declines to own program bytes: see the note in that same witness.
#[allow(dead_code)] // ★the escape witnesses read it; no production line does, because the
                    // domain still asserts past the table edge — P227b is what moves it into the scan.
pub(crate) const GROUND_WRAPPED_DIG: u16 = GROUND_BASE.wrapping_add(0xff);

/// The byte that same wrapped left-half scan **raises** — `$44E5`, one above
/// [`GROUND_WRAPPED_DIG`], and the byte the scan's own comparison reads as the neighbour.
#[allow(dead_code)] // ★the escape witnesses read it; no production line does, because the
                    // domain still asserts past the table edge — P227b is what moves it into the scan.
pub(crate) const GROUND_WRAPPED_RAISE: u16 = GROUND_BASE.wrapping_add(0x100);

/// `$440D..$4412`: the **para-drop ramp** — six loaded bytes `50 78 A0 C8 E6 FE`, drained
/// into [`PARA_DROP_THRESHOLD`] by `$40E4 LDA $440D,X`.
///
/// ★The index is the difficulty `$40DD` has just stored, and it is **zero** on the path that
/// opens a game: the block at `$40AF` runs `LDX #$FF` into that `INX`, which leaves the
/// difficulty at 0 and `X` at 0 for both ramp reads. So entry 0 — the very byte
/// [`GROUND_PAST_END`] names and the right half's off-city dig lands on — is the value the
/// **next** opened game loads as its para-drop threshold (measured: `$42ED = $50` on a game
/// opened from the title, `0` at the title screen itself). A walk that leaves the city leaks
/// into the next game instead of dying with this one.
pub(crate) const PARA_DROP_RAMP: u16 = 0x440d;

/// `$4413..$4418`: the **flier-create ramp** — [`PARA_DROP_RAMP`]'s twin one table right, six
/// loaded bytes `40 64 90 AE D6 FE`, drained into [`FLIER_CREATE_THRESHOLD`] by
/// `$40EA LDA $4413,X`. The off-city dig stops one byte short of this table.
pub(crate) const FLIER_CREATE_RAMP: u16 = 0x4413;

/// `$42E0`: the **difficulty** byte, 0..=5. `$40DD`'s `INX`/`STX` pair owns it, and the only
/// caller that raises it refuses at `CPX #$05` (`$40D9`), so the ramp index reaches 1..=5
/// there and 0 only through the open-a-game path.
pub(crate) const DIFFICULTY: u16 = 0x42e0;

/// `$42ED`: the **para-drop threshold** the frame's drop test compares against (`$5283`), at
/// the live difficulty from [`PARA_DROP_RAMP`].
pub(crate) const PARA_DROP_THRESHOLD: u16 = 0x42ed;

/// `$42EE`: the **flier-create threshold** (`$2691`'s compare), [`PARA_DROP_THRESHOLD`]'s
/// twin from [`FLIER_CREATE_RAMP`].
pub(crate) const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;

/// `$5B2D`: the extra-drop byte the para spawner reads to decide a second drop.
pub(crate) const PARA_EXTRA_DROP: u16 = 0x5b2d;

/// `$5850`: the head of the **shrapnel fragment record block** — the array base of
/// [`SHRAPNEL_X_PIXEL_X8`], field 0 of the record.
///
/// The block is **field-major**: twelve one-byte-per-slot arrays laid end to end, each
/// array sized to exactly [`sabotage_domain::SHRAPNEL_SLOTS`] fragments, so **field `k`
/// starts at `SHRAPNEL_BASE + k * SHRAPNEL_FIELD_STRIDE`** and the block's last byte is `$58F7`
/// — the byte before the `check_sabotage` entry at `$58F8`. The listing attests the
/// stride three times: `update_shrapnel`'s slot loop ends on `CPX #$0E` (`$53FA`), the
/// spawner's free-slot scan on `CPX #$0E` (`$5189`), and `init_game`'s fragment loop
/// counts down from `LDX #$0D` (`$5D1D`). That last loop is worth reading instead of
/// summarising: its twelve stores cover **eleven** arrays — it repeats `STA $585E,X` and
/// never writes the live [`SHRAPNEL_X_PIXEL_X8`] — and the fused `init_game` reproduces
/// both the duplicate store and the gap, so the twelve fields are written out one apiece
/// below rather than generated from the loop.
///
/// 【P187a】named four of these fields and left their literals as the listing spells
/// them; ★【P215a】names the other eight **off the base and stride above** — one is the base
/// itself, seven are `field * SHRAPNEL_FIELD_STRIDE` away from it — instead of typing
/// eight more addresses, and
/// [`crate::domain_shrapnel_tests::the_fragment_block_is_twelve_arrays_of_fourteen`]
/// pins all twelve spelled bases against the law, so the derived spellings cannot drift
/// from the machine's. The same twelve bases are what [`crate::domain_export`]'s
/// shrapnel projection reads and what [`sabotage_domain::Screen::shrapnel_pass`] draws
/// into.
pub(crate) const SHRAPNEL_BASE: u16 = 0x5850;

/// Fourteen fragments share one block at a time: the slot index X that both shrapnel
/// passes walk (`CPX #$0E` ends the update loop at `$53FA` and the spawner's free-slot
/// scan at `$5189`). Spelled once as [`sabotage_domain::SHRAPNEL_SLOTS`], the number the
/// domain already counts fragments with, so the stride the layout law below uses and the
/// fragment count the domain updates cannot drift apart.
pub(crate) const SHRAPNEL_SLOTS: u16 = sabotage_domain::SHRAPNEL_SLOTS as u16;

/// The distance from one field's array to the next: each array is sized exactly to
/// [`SHRAPNEL_SLOTS`] fragments, so the stride **is** the fragment count — the same
/// number, read as a slot index in one place and as a layout step here.
pub(crate) const SHRAPNEL_FIELD_STRIDE: u16 = SHRAPNEL_SLOTS;

/// Field 0 — `$5850`: the fragment's x in **eighths of a pixel**. `update_shrapnel`
/// adds [`SHRAPNEL_X_VELOCITY`] to it and moves [`SHRAPNEL_X_COLUMN`] by one on either
/// side of the `$38` (56) wrap, so the column and the eighths together are the position
/// the draw pass reads.
pub(crate) const SHRAPNEL_X_PIXEL_X8: u16 = SHRAPNEL_BASE;
/// Field 1 — `$585E`: the fragment's byte column. 【P187a】left this literal as the
/// listing spells it; the witness above checks it against
/// `SHRAPNEL_BASE + SHRAPNEL_FIELD_STRIDE`.
pub(crate) const SHRAPNEL_X_COLUMN: u16 = 0x585e;
/// Field 2 — `$586C`: the signed x velocity. A reflection negates it in place
/// (`eor #$FF` / `adc #$1`), and the `$38` wrap moves [`SHRAPNEL_X_COLUMN`] by `inc`/
/// `dec` on the sign of the carry rather than recomputing the column.
pub(crate) const SHRAPNEL_X_VELOCITY: u16 = 0x586c;
/// Field 3 — `$587A`: the fragment's row. `init_game` arms it (and its mirror) at 3;
/// the update pass adds the gravity-shifted [`SHRAPNEL_Y_VELOCITY`] and disables the
/// fragment once it reaches `$BE`.
pub(crate) const SHRAPNEL_Y: u16 = SHRAPNEL_BASE + 3 * SHRAPNEL_FIELD_STRIDE;
/// Field 4 — `$5888`: the signed y velocity. The update pass first bumps it twice
/// (`INC`/`INC` at `$53C6`/`$53C9`) to simulate gravity, then divides it by eight with
/// three `ROR`s that roll the carry in and out (`$53CF-$53D8`) so the sign survives —
/// which is what makes gravity direction-dependent instead of a constant fall: a
/// fragment still climbing falls more slowly each frame.
pub(crate) const SHRAPNEL_Y_VELOCITY: u16 = 0x5888;
/// Field 5 — `$5896`: the fragment's **chunk set** — the size class the spawner
/// installs (`STA $5896,X` at `$51A0`) and the byte the free-slot scan reads to decide
/// whether a slot is reusable (`LDA $5896,X` / `CMP #$03` at `$518D`). `0` is empty:
/// `init_game` zeroes it and every disable path in `update_shrapnel` lands on
/// `LDA #$00`/`STA $5896,X` (`$53F6`). `>= 3` is a big chunk — the only fragments the
/// para- and flier-hit tests run for (`$5351`), and the ones the below-line-150 rule
/// retires (`$53E9`). [`crate::domain_export`] projects it as `Shrapnel::status`, and
/// 【P187a】's name for it is kept here so the two spellings stay one concept.
pub(crate) const SHRAPNEL_STATUS: u16 = 0x5896;
/// Field 6 — `$58A4`: the fragment's **draw color set**, installed by the spawner from
/// the RNG-picked row at `$52E1` (`STA $58A4,X` at `$5257`). The draw pass loads it into
/// `$8F` as the index into the XOR mask pair
/// ([`sabotage_domain::rules::SHRAPNEL_COLOR_MASKS`]), so a fragment keeps its colour
/// across erase-and-redraw only because this byte is mirrored like the coordinates.
pub(crate) const SHRAPNEL_COLOR: u16 = SHRAPNEL_BASE + 6 * SHRAPNEL_FIELD_STRIDE;
/// Field 7 — `$58B2`: `old_x_pixel_x8`, the eighths the **erase** half paints over. The
/// update pass runs erase-from-old first, then copies the live field here, which is why
/// one call moves a fragment instead of leaving a trail.
pub(crate) const SHRAPNEL_OLD_X_PIXEL_X8: u16 = SHRAPNEL_BASE + 7 * SHRAPNEL_FIELD_STRIDE;
/// Field 8 — `$58C0`: `old_x_column`, the byte column the erase half reads.
pub(crate) const SHRAPNEL_OLD_X_COLUMN: u16 = SHRAPNEL_BASE + 8 * SHRAPNEL_FIELD_STRIDE;
/// Field 9 — `$58CE`: `old_y`, the row the erase half reads. Armed at 3 with
/// [`SHRAPNEL_Y`] by `init_game`.
pub(crate) const SHRAPNEL_OLD_Y: u16 = SHRAPNEL_BASE + 9 * SHRAPNEL_FIELD_STRIDE;
/// Field 10 — `$58DC`: `old_status`. Each half of `update_shrapnel` hands the sprite
/// helper its own status byte — `$52FA` loads this one for the erase half, `$5339` loads
/// [`SHRAPNEL_STATUS`] for the draw half — so a fragment the previous half already
/// retired is still erased from where it was last drawn.
pub(crate) const SHRAPNEL_OLD_STATUS: u16 = SHRAPNEL_BASE + 10 * SHRAPNEL_FIELD_STRIDE;
/// Field 11 — `$58EA`: `old_color`, the mask pair the erase half XORs with. The last
/// array in the block: `SHRAPNEL_OLD_COLOR + 13` is `$58F7`.
pub(crate) const SHRAPNEL_OLD_COLOR: u16 = SHRAPNEL_BASE + 11 * SHRAPNEL_FIELD_STRIDE;

/// `$52E0`: the head of the **shrapnel spawn parameter block** — thirteen consecutive
/// scratch cells the `add_shrapnel` spawner at `$510E` parks its arguments and its loop
/// state in, `$52E0..$52EC`.
///
/// The block is **not** an array of records: one cell per role, laid out in the order the
/// entry's `PLA` chain happens to pop them, so the layout is a *span*, not a stride. The
/// span is the fact worth naming, and [`crate::domain_shrapnel_tests`] pins it against
/// the listing spelling of each cell plus
/// the crate's own `CODE_RANGES` code map (`crate::data::CODE_RANGES`): `add_shrapnel` is code up to `$526C` and
/// `update_shrapnel` restarts at `$52EE`, so `$526D..$52ED` is a data island and the
/// block sits inside it — the spawner keeps its arguments in the gap between two routines.
///
/// The roles are not this crate's invention either: [`sabotage_domain::ShrapnelSpawn`]
/// carries the six incoming parameters under the names below, and
/// [`sabotage_domain::ShrapnelSpawnResult`] carries the two that survive the call (the
/// final RNG word and the [`SHRAPNEL_SPAWN_SCAN_CURSOR`]). Naming the cells after those
/// fields is what makes 【P153a】's differential (pure function vs the `$510E`
/// compatibility routine) readable from either end.
pub(crate) const SHRAPNEL_SPAWN_BASE: u16 = 0x52e0;

/// Cell 0 — `$52E0`: **how many more fragments get a freshly drawn colour.** The entry
/// writes `#$01`, then overwrites it with `#$FF` when `($42E5 >> 1) & 3` is zero
/// (`$5146-$5150`) — a 1-in-4 rule that says "re-roll the colour for the next 255
/// fragments instead of one". Each fragment that takes a colour decrements it, and `BEQ`
/// (`$5240`) makes zero mean "keep [`SHRAPNEL_SPAWN_COLOR`] as it stands".
pub(crate) const SHRAPNEL_SPAWN_COLOR_REROLLS: u16 = SHRAPNEL_SPAWN_BASE;
/// Cell 1 — `$52E1`: the **fragment draw colour** this spawn installs, one row of
/// [`sabotage_domain::COLOR_SETS`] picked by `(RNG_LO ^ RNG_HI) & 3` (`$524E`) and stored
/// to [`SHRAPNEL_COLOR`] for each allocated fragment (`STA $58A4,X` at `$5257`). It is
/// write-only inside the spawner — nothing reads it back — so the colour of an *older*
/// fragment survives a spawn that was told not to re-roll.
pub(crate) const SHRAPNEL_SPAWN_COLOR: u16 = SHRAPNEL_SPAWN_BASE + 1;
/// Cell 2 — `$52E2`: the **fragment kind** (`0..=4`, the caller's `A` at the `JSR`), i.e.
/// the size class. It indexes every per-kind table in the same data island
/// ([`SHRAPNEL_SPAWN_COUNT_TABLE`] and the scatter masks) and its own `CMP #$03` gates
/// two things: velocities double for `>= 3` (`$51C1`), and only such fragments are later
/// hit-tested — the same `3` the record block's [`SHRAPNEL_STATUS`] means.
pub(crate) const SHRAPNEL_SPAWN_KIND: u16 = SHRAPNEL_SPAWN_BASE + 2;
/// Cell 3 — `$52E3`: the caller's `X` parked at entry (`STX $52E3`, `$510E`) and restored
/// before the `RTS` (`LDX $52E3`, `$5265`). [`crate::domain_shrapnel_tests`] runs the
/// routine with a sentinel `X`/`Y` precisely so a spawner that clobbered them would show
/// up as a register mismatch rather than as a silent state difference.
pub(crate) const SHRAPNEL_SPAWN_ENTRY_X: u16 = SHRAPNEL_SPAWN_BASE + 3;
/// Cell 4 — `$52E4`: the caller's `Y`, parked and restored the same way (`$5111`/`$5268`).
pub(crate) const SHRAPNEL_SPAWN_ENTRY_Y: u16 = SHRAPNEL_SPAWN_BASE + 4;
/// Cell 5 — `$52E5`: the **slot-scan cursor**, the only cell that is *not* per-call
/// scratch. The scan resumes from it (`LDX $52E5`, `$5161`) and writes it back on the way
/// out (`STX $52E5`, `$5262`), so fragment allocation is fair across calls: a second
/// explosion right after the first starts looking for a free slot where the last one
/// stopped, not at slot 0. [`sabotage_domain::ShrapnelSpawnResult::last_slot`] is this
/// byte, and 【P153a】's differential pins it.
pub(crate) const SHRAPNEL_SPAWN_SCAN_CURSOR: u16 = SHRAPNEL_SPAWN_BASE + 5;
/// Cell 6 — `$52E6`: **fragments still to place in this call** — `(RNG_LO & 3) +
/// SHRAPNEL_SPAWN_COUNT_TABLE[kind]` (`$5156-$515E`), decremented once per fragment, and
/// `BEQ` (`$525D`) ends the call. So the burst size is a table entry plus up to three
/// random extras: the same kind explodes into 6..8 or 14..17 pieces, which is why the
/// ledger counts *fragments*, not *bursts* (【P153a】).
pub(crate) const SHRAPNEL_SPAWN_FRAGMENTS_LEFT: u16 = SHRAPNEL_SPAWN_BASE + 6;
/// Cell 7 — `$52E7`: the **row offset into the fragment table** — the *same* `PLA`d byte
/// as [`SHRAPNEL_SPAWN_KIND`], shifted left four times (`ASL`×4 at `$5136-$513A`). Each
/// kind owns sixteen rows of [`sabotage_domain::FRAG_TYPE_TABLE`] at `$526C`, and the
/// per-fragment low RNG half-byte picks inside that sixteen-row slice, so one pushed byte
/// means two things to the machine: which class, and where that class' colour rows begin.
pub(crate) const SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET: u16 = SHRAPNEL_SPAWN_BASE + 7;
/// Cell 8 — `$52E8`: the **low byte of the spawn column offset** — stored raw (`$512B`)
/// and added to the drawn RNG byte before the divide-by-7 loop (`$51F0`) turns the sum
/// into the fragment's `x` (`ASL`×4 → [`SHRAPNEL_X_PIXEL_X8`], `INC` per seven →
/// [`SHRAPNEL_X_COLUMN`]). So it is not a coordinate the fragments sit at; it is what the
/// scatter is added to.
pub(crate) const SHRAPNEL_SPAWN_COL_LO: u16 = SHRAPNEL_SPAWN_BASE + 8;
/// Cell 9 — `$52E9`: the **high byte of the spawn column**, stored straight into every
/// allocated fragment's [`SHRAPNEL_X_COLUMN`] (`STA $585E,X`, `$51CB`) before the scatter
/// above can carry it. This is the burst's x.
pub(crate) const SHRAPNEL_SPAWN_COL_HI: u16 = SHRAPNEL_SPAWN_BASE + 9;
/// Cell 10 — `$52EA`: the **spawn row** — stored raw (`$5127`) and added to the drawn RNG
/// byte, masked by the per-kind [`sabotage_domain::YPOS_MASK`]/`YPOS_HALF` pair, to give
/// each fragment's [`SHRAPNEL_Y`] (`STA $587A,X`, `$5226`). This is the burst's y.
pub(crate) const SHRAPNEL_SPAWN_ROW: u16 = SHRAPNEL_SPAWN_BASE + 10;
/// Cell 11 — `$52EB`: the **x velocity base**, pushed raw and stored `<< 3` (`ASL`×3 at
/// `$5120-$5123`). The routine then adds the RNG-derived, per-kind masked
/// ([`sabotage_domain::VEL_MASK`]) jitter and the possible negation, and adds *this* base
/// last (`ADC $586C,X` / `STA $586C,X`, `$5229-$5230`).
pub(crate) const SHRAPNEL_SPAWN_X_VELOCITY_BIAS: u16 = SHRAPNEL_SPAWN_BASE + 11;
/// Cell 12 — `$52EC`: the **y velocity base**, the last parameter pushed and the first
/// cell the entry pops (`$5118-$511C`, `ASL`×3 = `<< 3`), added to [`SHRAPNEL_Y_VELOCITY`] at
/// `$5233-$523A`. Because it lands on the *signed* velocity, its high bit is the machine's
/// cheapest "this burst sprays upward" knob.
pub(crate) const SHRAPNEL_SPAWN_Y_VELOCITY_BIAS: u16 = SHRAPNEL_SPAWN_BASE + 12;

/// `$52BC`: the head of the **per-kind scatter tables** — the data island the spawner
/// reads instead of computing. Six five-entry tables laid end to end at
/// [`SHRAPNEL_SPAWN_TABLE_STRIDE`] (`$52BC`, `$52C1`, `$52C6`, `$52CB`, `$52D0` and the
/// velocity mask at `$52D5`), then the colour set at `$52DC`, and the block stops at
/// `$52DF`: every byte of `$526C..=$52DF` belongs to one of the eight tables the domain
/// already owns ([`sabotage_domain::FRAG_TYPE_TABLE`] 80 + five tables of 5 +
/// [`sabotage_domain::VEL_MASK`] 7 + [`sabotage_domain::COLOR_SETS`] 4 = 116 = `$526C..=$52DF`
/// exactly), which is what
/// [`crate::domain_shrapnel_tests::the_data_island_under_52c_is_the_eight_tables_the_domain_owns`]
/// checks **by content** — the bytes the runtime loads, not the spelling here.
pub(crate) const SHRAPNEL_SPAWN_TABLE_BASE: u16 = 0x52bc;

/// How wide a per-kind table is: the spawner's contract is kind `0..=4`, and the layout
/// follows — five entries per table, tables laid end to end. Spelled from
/// [`sabotage_domain::COUNT_TAB`], the array the domain indexes the same way, so the
/// stride and the kind contract cannot drift apart.
pub(crate) const SHRAPNEL_SPAWN_TABLE_STRIDE: u16 = sabotage_domain::COUNT_TAB.len() as u16;

/// Table 0 — `$52BC`: the per-kind **y-position random mask** — `AND $52BC,Y` at `$520A`
/// cuts four bits out of the drawn RNG byte before the y-direction sign test. Spelled by
/// the domain as [`sabotage_domain::YPOS_MASK`].
pub(crate) const SHRAPNEL_SPAWN_YPOS_MASK: u16 = SHRAPNEL_SPAWN_TABLE_BASE;
/// Table 1 — `$52C1`: the per-kind **y half-width** the masked random byte is compared
/// against (`CMP $52C1,Y` at `$5211`); below it the y velocity is negated, so this byte
/// is the "how much of the burst sprays downward" knob. Domain:
/// [`sabotage_domain::YPOS_HALF`].
pub(crate) const SHRAPNEL_SPAWN_YPOS_HALF: u16 =
    SHRAPNEL_SPAWN_TABLE_BASE + SHRAPNEL_SPAWN_TABLE_STRIDE;
/// Table 2 — `$52C6`: the x-side twin of [`SHRAPNEL_SPAWN_YPOS_MASK`] (`AND $52C6,Y` at
/// `$51DB`). Domain: [`sabotage_domain::XPOS_MASK`].
pub(crate) const SHRAPNEL_SPAWN_XPOS_MASK: u16 =
    SHRAPNEL_SPAWN_TABLE_BASE + 2 * SHRAPNEL_SPAWN_TABLE_STRIDE;
/// Table 3 — `$52CB`: the x-side twin of [`SHRAPNEL_SPAWN_YPOS_HALF`] (`CMP $52CB,Y` at
/// `$51DE`) — the x-direction spread. Domain: [`sabotage_domain::XPOS_HALF`].
pub(crate) const SHRAPNEL_SPAWN_XPOS_HALF: u16 =
    SHRAPNEL_SPAWN_TABLE_BASE + 3 * SHRAPNEL_SPAWN_TABLE_STRIDE;

/// `$52D0`: the head of the **per-kind burst-count table** — indexed by
/// [`SHRAPNEL_SPAWN_KIND`], added to `RNG_LO & 3` to fill
/// [`SHRAPNEL_SPAWN_FRAGMENTS_LEFT`] (`ADC $52D0,Y` at `$515B`). Five entries, spelled as
/// [`sabotage_domain::COUNT_TAB`] by the domain and read here as the machine reads it —
/// the fifth row of the same stride-5 layout.
pub(crate) const SHRAPNEL_SPAWN_COUNT_TABLE: u16 =
    SHRAPNEL_SPAWN_TABLE_BASE + 4 * SHRAPNEL_SPAWN_TABLE_STRIDE;

/// `$52D5`: the per-kind **velocity mask** — `AND $52D5,Y` twice (`$51A7` for
/// [`SHRAPNEL_X_VELOCITY`], `$51B8` for [`SHRAPNEL_Y_VELOCITY`]) decides how wide a
/// velocity this kind's fragments get. Six entries like its neighbours is *almost* right:
/// this one is seven bytes wide, which is why the colour set below is placed by
/// [`sabotage_domain::VEL_MASK`]`::len()` rather than by
/// [`SHRAPNEL_SPAWN_TABLE_STRIDE`]. Domain: [`sabotage_domain::VEL_MASK`].
pub(crate) const SHRAPNEL_SPAWN_VELOCITY_MASK: u16 =
    SHRAPNEL_SPAWN_TABLE_BASE + 5 * SHRAPNEL_SPAWN_TABLE_STRIDE;

/// `$52DC`: the **fragment colour set** — four rows, indexed by `(RNG_LO ^ RNG_HI) & 3`
/// (`LDA $52DC,Y` at `$524E`) into [`SHRAPNEL_SPAWN_COLOR`]. The last table in the island:
/// `$52DC + 4 - 1` is `$52DF`, three bytes before the spawn block's last cell.
/// Domain: [`sabotage_domain::COLOR_SETS`].
pub(crate) const SHRAPNEL_SPAWN_COLOR_SET: u16 =
    SHRAPNEL_SPAWN_VELOCITY_MASK + sabotage_domain::VEL_MASK.len() as u16;

/// `$526C`: the **fragment-class table** — eighty rows, sixteen per kind, addressed as
/// `(RNG_LO & 0x0F) + `[`SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET`] (`LDA $526C,Y` at `$517E`).
/// What it returns is **not** a colour: the row value becomes the fragment's
/// [`SHRAPNEL_STATUS`] chunk class (`STA $5896,X` at `$51A0`) and is then re-used as the
/// index into [`SHRAPNEL_SPAWN_VELOCITY_MASK`] (`$51A3`/`$51A7`). Values run `1..=6`, which
/// is exactly the width difference noted there — the kind tables are five wide because the
/// *kind* is `0..=4`, while this one selects a *class*, and a class indexes seven rows.
/// Kind 2 and kind 4 are the kinds whose slice reaches class `>= 3`, i.e. the only ones
/// that can produce a fragment the para/flier hit tests will ever run
/// ([`SHRAPNEL_STATUS`]'s `>= 3` gate at `$5351`).
///
/// The table sits at the very start of the data island, one byte after `add_shrapnel`'s own
/// `RTS` (`$526B`), and [`crate::data::CODE_RANGES`] is what proves the boundary: the code
/// range is half-open, so `$526C` is the first byte the runtime does **not** erase. Domain:
/// [`sabotage_domain::FRAG_TYPE_TABLE`].
pub(crate) const SHRAPNEL_SPAWN_FRAGMENT_TABLE: u16 = 0x526c;

/// Head of the eight **shell records** — the 9-byte records at
/// `$42F5 + 9*i` that `fire_shell` claims and `update_shells` walks and writes back.
/// Spelled from [`sabotage_domain::SHELL_TABLE_BASE`], which the domain already owns:
/// the stride **is** [`sabotage_domain::SHELL_RECORD_STRIDE`] and every field below is
/// derived through [`sabotage_domain::ShellField::offset`], so the fused layer cannot
/// drift from the layout the domain replays. 【P216a】/【P217a】 closed the spawner's
/// data island; this closes the record table its product lives in.
pub(crate) const SHELL_TABLE_BASE: u16 = sabotage_domain::SHELL_TABLE_BASE;

/// `$42F4`: the **pre-byte** in front of the record array — the first byte stored by the
/// init/restart clear loop (`$5CEC` loads `X = #$48` and `$5CF0` stores zero down to
/// `X = 0`, which is `1 + 8 * 9` stores covering `$42F4..=$433C`: pre-byte plus exactly
/// eight records). No reader in any routine read so far touches it — 【P218a】 claims no
/// semantics beyond "head of the cleared span"; the domain's restart layer calls it the
/// `$42F4` pre-byte for the same reason.
pub(crate) const SHELL_PRE_BYTE: u16 = SHELL_TABLE_BASE - 1;

/// `+0`: the record's **status** — `fire_shell` claims a free slot with `STA $42F5,X`
/// (`$5E02`, after the `LDA $42F5,X` free-scan at `$5DF1`), `update_shells` tests it per
/// slot (`$5EB0`) and retires the shell by storing zero (`$5FBF`), and the draw pass'
/// kill scan reads it first (`$6AE2`).
pub(crate) const SHELL_ACTIVE: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::Active.offset() as u16;
/// `+1`: the shell's **page column** — the byte both `update_shells` (`$5ED7`) and the
/// kill scan (`$6AEF`) feed to `XC_TO_BYTE_TABLE`/`XC_TO_PIXEL_TABLE`, and the low half
/// of the 16-bit column accumulator (`$7D`/`$7E`) that the step adds into.
pub(crate) const SHELL_X_HI: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::XHi.offset() as u16;
/// `+2`: the column's **sub-pixel low half** (written back at `$5FAB` from the `$7E`
/// accumulator).
pub(crate) const SHELL_X_LO: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::XLo.offset() as u16;
/// `+3`: the shell's **page row** — indexed into `HIRES_ROW_HIGH_TABLE`/
/// `HIRES_ROW_LOW_TABLE` to address the pixel (`$5ECA`), compared against the row the
/// draw pass is on (`CPY $77` at `$6AEA`), and against `#$BE` for the off-screen test.
pub(crate) const SHELL_Y_HI: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::YHi.offset() as u16;
/// `+4`: the row's **sub-pixel low half** (written back at `$5FB5`).
pub(crate) const SHELL_Y_LO: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::YLo.offset() as u16;
/// `+5`/`+6`: the signed **per-step x delta** (hi/lo) that `$5F1C..` adds into
/// `(SHELL_X_HI, SHELL_X_LO)` each step; seeded at fire time from the gun-angle row
/// `$60B8 + 4 * CURRENT_GUN_ANGLE` (`$60BB` → this byte, `$60BA` → the next) and reused
/// verbatim whenever the steering flag `$60AD` reads zero.
pub(crate) const SHELL_DX_HI: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::DxHi.offset() as u16;
/// `+6`: low half of [`SHELL_DX_HI`]'s pair.
pub(crate) const SHELL_DX_LO: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::DxLo.offset() as u16;
/// `+7`/`+8`: the signed **per-step y delta** (hi/lo) that `$5F2D..` **subtracts** from
/// `(SHELL_Y_HI, SHELL_Y_LO)` — the shell rises; seeded at fire time from `$60B9`/
/// `$60B8` of the same gun-angle row.
pub(crate) const SHELL_DY_HI: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::DyHi.offset() as u16;
/// `+8`: low half of [`SHELL_DY_HI`]'s pair.
pub(crate) const SHELL_DY_LO: u16 =
    SHELL_TABLE_BASE + sabotage_domain::ShellField::DyLo.offset() as u16;

/// Head of the **score scratch span** `$5BE0..$5BE5` — the only data between the
/// score routines' own code: [`crate::data::CODE_RANGES`] is half-open and spells
/// `(0x5BB8, 0x5BE0)` and `(0x5BE6, 0x5C9C)`, so `$5BE0..=$5BE5` is exactly the
/// gap the runtime never erases. Five live cells plus one gap byte:
/// a shift pair the digit drawer drains ([`SCORE_SHIFT_LO`]/[`SCORE_SHIFT_HI`]),
/// its leading-zero latch ([`SCORE_SIGNIFICANT`]), the byte nobody writes
/// (`$5BE3`), and the delta pair both callers park `A`/`X` in
/// ([`SCORE_DELTA_LO`]/[`SCORE_DELTA_HI`]).
pub(crate) const SCORE_SHIFT_LO: u16 = 0x5be0;
/// `$5BE1`: high half of the pair the drawer at `$5C12` shifts — it copies
/// `SCORE_HI` here (`$5C1B`) alongside [`SCORE_SHIFT_LO`], then drains five bits
/// per drawn digit through the carry chain `ROL $5BE0 / ROL $5BE1 / ROL A`
/// (`$5C27..$5C42`) so the top bits index the glyph table. The domain's
/// scoreboard model walks the same pair (`screen.rs`, "the `$5BE1:$5BE0` pair").
pub(crate) const SCORE_SHIFT_HI: u16 = SCORE_SHIFT_LO + 1;
/// `$5BE2`: the drawer's **significant-digit latch** — cleared once before the
/// four-digit loop (`$5C22`), set the first time a digit is non-zero
/// (`$5C52`), and consulted to skip a still-leading zero (`$5C4D`). The units
/// digit bypasses the skip (`CPY #$14` at `$5C49`), so a score of zero still
/// draws one `0`. The domain models it as `significant` (`screen.rs`).
pub(crate) const SCORE_SIGNIFICANT: u16 = SCORE_SHIFT_HI + 1;
/// `$5BE4`: **low half of the score delta** — both score callers park their
/// argument here (`STA $5BE4` at `$5BB8`/`$5BE6`) and the arithmetic reads it
/// back as the operand of `ADC` (`$5BCC`) or `SBC` (`$5BF4`) in decimal mode.
/// The gap byte `$5BE3` between this pair and the shift pair has **zero**
/// references in the whole listing.
pub(crate) const SCORE_DELTA_LO: u16 = SCORE_SIGNIFICANT + 2;
/// `$5BE5`: high half of [`SCORE_DELTA_LO`]'s pair (`STX $5BE5` at
/// `$5BBB`/`$5BE9`, operand at `$5BD5`/`$5BFD`).
pub(crate) const SCORE_DELTA_HI: u16 = SCORE_DELTA_LO + 1;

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

// ——————————————————————————————————————————————————————————————
// 【P231a】the `$42xx` game-state family the frame body counts on, named.
//
// These are the bytes the frame body keeps between frames: the two event counters that
// decide whether this frame tries a drop or creates a flier, the heli-mode pair, the
// copy-protection counter, the last paddle reading, the high-score pair, the angle the
// turret sprite was last painted at, and the one flag that opens the update block at all.
// The fused layer was the only place still writing these digits.
//
// ★Where the ROM carries a symbol the name reuses it (dropping the ROM's `_ctr` shorthand
// for the word it abbreviates); where it carries none the name says what the counter
// *gates*, and [`crate::domain_state_family_naming_tests`] records that absence instead of
// hiding it. The witness ties every row to `sabotage_js/docs/DISASSEMBLY.md`, so a wrong
// digit here goes red there rather than becoming a silently wrong emulation.
// ——————————————————————————————————————————————————————————————

/// `$4263` — ROM symbol `set_to_one`: nonzero lets the frame body run its whole update
/// block, zero skips the shell/bomb/para updates for that frame (`$412A LDA $4263` /
/// `BEQ LateEntry_SkipMost`). The listing carries exactly one writer besides that read —
/// the `INC` at the tail of the boot-time `FillHoles` copy loop (`$1D78`) — which is why
/// the ROM calls a flag that nothing ever clears by a name that reads like an assignment.
/// Named by 【P231a】; attested by `domain_state_family_naming_tests`.
pub(crate) const SET_TO_ONE: u16 = 0x4263;

/// `$42BB` — ROM symbol `cp_check_ctr`: the copy-protection hole-check counter. `do_updates`
/// increments it once per frame at `$4286` and branches straight to `DoUpdates_Return`
/// while it is non-zero, so the hole-check loop at `DoUpdates_HolesLoop` runs on the one
/// frame in 256 where the byte wraps.
pub(crate) const CP_CHECK_COUNTER: u16 = 0x42bb;

/// `$427D`: the return point of `$427A JSR $628A` (`update_fliers`) — the first of the four
/// fan-out stages inside `do_updates`. ROM-unlabelled; named 【P231a】 the way 【P228a】 named
/// the para loop's return points, and tied to the `JSR` its name names by
/// `domain_state_family_naming_tests`.
pub(crate) const UPDATES_FLIERS_RETURN: u16 = 0x427d;
/// `$4280`: the return point of `$427D JSR $423F` (`check_button`) — the button poll sits
/// between the flier sweep and the sound player.
pub(crate) const UPDATES_BUTTON_RETURN: u16 = 0x4280;
/// `$4283`: the return point of `$4280 JSR $6C5C` (`make_sounds`) — the sound player runs
/// before the shrapnel pass, which is what the frame's speaker axis is ordered by.
pub(crate) const UPDATES_SOUND_RETURN: u16 = 0x4283;
/// `$4286`: the return point of `$4283 JSR $52EE` (`update_shrapnel`); the next instruction
/// is [`CP_CHECK_COUNTER`]'s `INC`, so this is also the last stage of the fan-out.
pub(crate) const UPDATES_SHRAPNEL_RETURN: u16 = 0x4286;

/// `$42D6` — ROM symbol `drop_event_ctr`: the drop-event countdown. `init_game` arms it with
/// `$1E`, the frame body decrements it every frame at `$4141`, and on the frame it reaches
/// zero it is rearmed with `$15` and that frame calls `try_drop_para` then `try_drop_bomb`.
/// Attested as `domain_export::DROP_EVENT_COUNTER`.
pub(crate) const DROP_EVENT_COUNTER: u16 = 0x42d6;

/// `$42D7`: the flier-create countdown — the byte the frame body decrements at `$415F`,
/// rearms with `$0A` (not the `$15` its neighbour uses), and on zero calls
/// `try_create_flier`. ★The ROM leaves it unlabelled, and the data listing renders
/// `$42D6:$42D7` as one `.byte $00,$00` row; the **code** treats them as two independent
/// one-byte counters with different reload values, so they get two names. Attested as
/// `domain_export::FLIER_CREATE_COUNTER`; the gating call is witnessed in
/// `domain_state_family_naming_tests`.
pub(crate) const FLIER_CREATE_COUNTER: u16 = 0x42d7;

/// `$42E2` — ROM symbol `heli_mode_ctr`: the helicopter-mode countdown, armed with 0 by
/// `init_game` and incremented once a frame; the frame body only looks further on the frame
/// where it wraps to zero. Attested as `domain_export::HELI_MODE_COUNTER`.
pub(crate) const HELI_MODE_COUNTER: u16 = 0x42e2;

/// `$42E3`: how many times [`HELI_MODE_COUNTER`] has wrapped. Only the wrap path increments
/// it (`$40F3 BNE` skips past otherwise); at `$03` the frame body clears it, arms
/// [`DELAY_COUNTER`] with `$06`, and advances [`WAVE_COUNTER`] — so the wave clock is driven
/// by this tally, which is what 【P155a】 meant by "the wave clock does not run on the boot
/// dice". ★ROM-unlabelled, and the same `.byte $00,$00` layout row as its neighbour.
pub(crate) const HELI_MODE_WRAP_COUNT: u16 = 0x42e3;

/// `$42DC`: the base of the last-reading pair, read **indexed** by [`PADDLE_NUM`]
/// (`SBC $42DC,X` at `$41A6`, `STA $42DC,X` at `$41B2`) — one byte per paddle, so the pair is
/// `$42DC`/`$42DD`. The `SBC` is the delta the paddle must clear before a new reading moves
/// the turret at all. ROM symbol `paddle0_prev`; attested as `domain_export::PADDLE_PREV`.
pub(crate) const PADDLE_PREV_BASE: u16 = 0x42dc;

/// `$42E6` — ROM symbol `high_score`: the low (units) byte of the two-byte BCD high score
/// the data listing documents as `最高分（BCD，2 字节）`. ★The literal stays in
/// [`crate::HIGH_LO`], the machine's own BCD projection, and this row only names it for the
/// routine layer, so the projection and the emulation cannot drift apart.
pub(crate) const HIGH_SCORE_LO: u16 = crate::HIGH_LO;
/// `$42E7`: the high (hundreds) byte of [`HIGH_SCORE_LO`]'s BCD pair — the ROM leaves this
/// byte unlabelled but reads and writes it beside `high_score` on every one of the four
/// sites, and the frame body compares it **first** (`$4011 CMP $42E7`). Attested as
/// [`crate::HIGH_HI`] and `domain_export::HIGH_SCORE`.
pub(crate) const HIGH_SCORE_HI: u16 = crate::HIGH_HI;

/// `$42E9` — ROM symbol `old_gun_angle`: the angle the turret sprite is currently painted
/// at, which is what `redraw_gun` erases before drawing [`CURRENT_GUN_ANGLE`] and what it
/// stores back at its tail (`$4624 LDX $42E9` / `$4699 STA $42E9`). Attested as
/// `domain_export::OLD_GUN_ANGLE`.
pub(crate) const OLD_GUN_ANGLE: u16 = 0x42e9;

// ——————————————————————————————————————————————————————————————
// 【P232a】the `$41xx` stage family of the frame body, named.
//
// `late_entry` (`$40DD..$4206`) is the per-frame game update: one straight stretch of code
// that calls the world's updaters **in order** and lets each call fall through into the next
// stage. The fifteen `JSR` return points of that stretch plus the entry the dispatcher lands
// on are the sixteen addresses below, so reading the routine top to bottom now reads as the
// frame's order: sabotage check → paras → button → sounds → shells → bombs → (one frame in
// `$15`) a para drop and a bomb drop → `do_updates` → gun redraw → button again → flier
// creation → keyboard → paddle → and, if the turret is burning, the explosion.
//
// ★Two of these carry more than one fact and the docs say so instead of picking one silently:
// `$41A1` is both `fire_shell`'s return point **and** the target of the `JMP $41A1` that skips
// the shot, and four of the five `LATE_*` names without a `_RETURN` suffix are the ROM's own
// labels sitting exactly where the previous call returns. Attested by
// [`crate::domain_frame_stage_naming_tests`]: each return point must be three bytes after a
// `JSR` to the callee its doc names, and each label name must be the label line the tracked
// listing prints above that address.
// ——————————————————————————————————————————————————————————————

/// `$412A` — ROM label `LateEntry_UpdateGame`: the stage the per-frame dispatcher lands on
/// when [`DELAY_COUNTER`] reaches zero (`$4111 BCC $412A`, and `main_loop` jumps here on the
/// same arm). Not a return point — the head of the frame body's update stretch.
pub(crate) const LATE_UPDATE_GAME: u16 = 0x412a;
/// `$4132`: return point of `$412F JSR $58F8` (`check_sabotage`) — the first stage of the
/// frame body's fan-out. ROM-unlabelled; named 【P232a】 the way 【P231a】 named `do_updates`'
/// four fan-out returns.
pub(crate) const LATE_CHECK_SABOTAGE_RETURN: u16 = 0x4132;
/// `$4135`: return point of `$4132 JSR $4ABE` (`update_paras`) — the para loop that
/// 【P228a】 named the interior of.
pub(crate) const LATE_UPDATE_PARAS_RETURN: u16 = 0x4135;
/// `$4138`: return point of `$4135 JSR $423F` (`check_button`) — the **first** of the frame
/// body's two `check_button` calls. ★This same address is the instruction `JSR $6C5C`, i.e.
/// the moment 【P174a】 used as the frame body's sound branch `call A`.
pub(crate) const LATE_CHECK_BUTTON_RETURN: u16 = 0x4138;
/// `$413B`: return point of `$4138 JSR $6C5C` (`make_sounds`) — the frame's sound drain.
pub(crate) const LATE_MAKE_SOUNDS_RETURN: u16 = 0x413b;
/// `$413E`: return point of `$413B JSR $5EAC` (`update_shells`) — the shell whose hit branch
/// 【P156a】 caught at pc `$6010`.
pub(crate) const LATE_UPDATE_SHELLS_RETURN: u16 = 0x413e;
/// `$4141`: return point of `$413E JSR $69D6` (`update_bombs`) — the stage right before the
/// frame body drains [`DROP_EVENT_COUNTER`].
pub(crate) const LATE_UPDATE_BOMBS_RETURN: u16 = 0x4141;
/// `$414E`: return point of `$414B JSR $441C` (`try_drop_para`) — inside the one-frame-in-`$15`
/// drop block, so named rather than labelled because the ROM has no label here.
pub(crate) const LATE_DROP_PARA_RETURN: u16 = 0x414e;
/// `$4151` — ROM label `LateEntry_SkipMost`: the stage the frame body arrives at when
/// [`DROP_EVENT_COUNTER`] has not run down, and also the return point of
/// `$414E JSR $6928` (`try_drop_bomb`). Both arms of `$4144 BNE $4151` and the fall-through
/// land here, which is why the ROM calls it *SkipMost*.
pub(crate) const LATE_SKIP_MOST: u16 = 0x4151;
/// `$4154`: return point of `$4151 JSR $427A` (`do_updates`) — the whole fan-out of 【P231a】's
/// four `UPDATES_*_RETURN` stages hangs off this one return.
pub(crate) const LATE_DO_UPDATES_RETURN: u16 = 0x4154;
/// `$415C` — ROM label `LateEntry_SkipDraw`: reached by `$4157 BNE $415C` while
/// [`GUN_DESTROY_TIMER`] is non-zero, and the return point of `$4159 JSR $4624`
/// (`redraw_gun`) — the turret is only repainted while it is not burning.
pub(crate) const LATE_SKIP_DRAW: u16 = 0x415c;
/// `$415F`: return point of `$415C JSR $423F` (`check_button`) — the **second** of the two
/// calls, and the instruction that drains [`FLIER_CREATE_COUNTER`].
pub(crate) const LATE_CHECK_BUTTON_AGAIN_RETURN: u16 = 0x415f;
/// `$416C` — ROM label `LateEntry_ReadKeyboard`: the stage where the frame body first touches
/// `$C000`, and the return point of `$4169 JSR $619A` (`try_create_flier`) from the
/// one-frame-in-`$0A` creation block.
pub(crate) const LATE_READ_KEYBOARD: u16 = 0x416c;
/// `$41A1` — ROM label `LateEntry_NoKeyHit`: the stage the frame body reaches when no key was
/// strobed. ★Two ways in: `$419B JMP $41A1` skips `fire_shell` after a recognised left/right
/// key, and `$419E JSR $5DEA` (`fire_shell`) returns here after an unrecognised one.
pub(crate) const LATE_NO_KEY_HIT: u16 = 0x41a1;
/// `$41A4`: return point of `$41A1 JSR $4212` (`read_paddle`) — the call whose result is
/// compared against [`PADDLE_PREV_BASE`], indexed by [`PADDLE_NUM`].
pub(crate) const LATE_READ_PADDLE_RETURN: u16 = 0x41a4;
/// `$41F7`: return point of `$41F4 JSR $6C06` (`explode_gun`) — the stage that rearms
/// [`GUN_DESTROY_TIMER`] with `$64`, which is what 【P187a】's `GUN_DESTROY_TIMER` sites count
/// down afterwards.
pub(crate) const LATE_EXPLODE_GUN_RETURN: u16 = 0x41f7;

// ——————————————————————————————————————————————————————————————
// 【P233a】the **frame-entry** family: the five `$40xx` addresses by which the fused layer hands
// control between the ROM's boot and frame routines. Four are the entry point of a routine this
// crate re-implements — `cold_init` `$4000`, `warm_init` `$400e`, `main_loop` `$40b4`,
// `late_entry` `$40dd` — and the fifth, `$402f`, is where `warm_init` resumes once the title
// printer returns.
//
// ★These four entry names are **ours**, and the listing says so in its own typography: it labels
// these addresses `cold_init:` / `warm_init:` / `main_loop:` / `late_entry:` — lowercase, the same
// words as the Rust routines that implement them — while the symbols *inside* those very routines
// are the disassembler's own `WarmInit_NotHigh` (`$402c`), `MainLoop_NotDelay` (`$40b7`),
// `LateEntry_UpdateGame` (`$412a`), `EraseAndStart_Loop` (`$42c8`). So an entry name agrees with
// the routine table, not with a ROM symbol, and
// [`crate::domain_frame_entry_naming_tests`] pins the three-way agreement it does have: the label
// line above the address, this constant, and the callee written on the dispatch arm must all be
// the same word.
// ——————————————————————————————————————————————————————————————

/// `$4000` — entry of `cold_init`: clear the score pair and fall into `warm_init`. ★The fused
/// layer reaches it two ways and both are named here: the dispatch key that selects the
/// `cold_init` routine, and the target of `$42D2 JMP $4000` at the tail of `erase_and_start`,
/// which wipes four pages and then cold-starts.
pub(crate) const COLD_INIT_ENTRY: u16 = 0x4000;
/// `$400E` — entry of `warm_init`: raise the high score if the round beat it, print the title,
/// wait for the start key. Reached as a dispatch key, and as the target of `$4204 JMP $400E` at
/// the tail of `late_entry` for the frame in which [`GUN_DESTROY_TIMER`] runs out — the turret's
/// last frame goes back to boot rather than on to the next frame.
pub(crate) const WARM_INIT_ENTRY: u16 = 0x400e;
/// `$402F`: return point of `$402C JSR $6D8C` (`print_title`) — the address `warm_init` compares
/// `pc` against to learn whether the title printer is finished. ★The listing labels `$402C`
/// `WarmInit_NotHigh`, so this address sits **inside** a block the disassembler named; the name
/// here is ours and claims only which call returns here.
pub(crate) const WARM_TITLE_RETURN: u16 = 0x402f;
/// `$40B4` — entry of `main_loop`: the frame tick, which dispatches on [`DELAY_COUNTER`] into
/// [`LATE_UPDATE_GAME`] or the frame body. ★Used three times in the fused layer: the dispatch
/// key, plus `$41ED JMP $40B4` and `$4201 JMP $40B4` — the frame body's two ways of ending a
/// frame and waiting for the next one.
pub(crate) const MAIN_LOOP_ENTRY: u16 = 0x40b4;
/// `$40DD` — entry of `late_entry`: the per-frame update whose sixteen interior stages are named
/// in the block above. The ROM gets here from `main_loop`'s difficulty ramp
/// (`$40B1 JMP $40DD`); the fused `main_loop` models that jump as a direct call, so this
/// constant carries the dispatch key only.
pub(crate) const LATE_ENTRY: u16 = 0x40dd;

// ——————————————————————————————————————————————————————————————
// 【P234a】the **machine soft switches**: the eight `$C0xx` addresses the fused layer
// touches. ★These are not RAM, which is why they sit at the end of a RAM registry rather
// than inside it. Reading one is an act, not a load: every access to `$C030` toggles the
// speaker, every store to `$C010` clears the keyboard strobe, every read of `$C070`
// restarts the paddle timers. A bare digit hides all of that, and the ledger counted nine
// of them, so each gets a name that says what the access *does*.
//
// ★Six of the eight names take their word from the listing's own bracket annotation —
// `[SPKR 扬声器翻转]` / `[KBD 键盘数据]` / `[KBDSTRB 清键盘选通]` / `[TXTSET 文本模式]` /
// `[TXTPAGE1 文本页 1]` / `[PTRIG 触发桨]` — the vocabulary the tracked disassembly already
// uses for the I/O page. The two exceptions are `$C064` and `$C061`: the listing prints
// `$421C LDA $C064,X` and `$4253 LDA $C061,X` with **no** hardware annotation at all. Those
// two rows therefore claim only what the listing shows — an indexed read whose index is
// [`PADDLE_NUM`], inside `read_paddle` and inside `check_button` — and
// [`crate::domain_io_switch_naming_tests`] pins the *absence* of the annotation, so the day
// the listing names those switches the witness goes red and the name gets upgraded rather
// than a manual label being pasted in from outside this disk.
// ——————————————————————————————————————————————————————————————

/// `$C030` — the speaker latch (listing `[SPKR 扬声器翻转]`). Every access flips it, which is
/// why the fused layer's two uses are both loops: `make_sounds` reads it once per pulse
/// (`$6CBE LDA $C030`) and `update_fliers` holds the rotor tone with a test that discards
/// the value (`$6360 BIT $C030`). Same latch, two access shapes, one name.
pub(crate) const SPKR_TOGGLE: u16 = 0xc030;
/// `$C000` — the keyboard data latch (listing `[KBD 键盘数据]`), bit 7 set meaning "a key is
/// waiting". ★Named where the fused layer actually reads it: the `LATE_READ_KEYBOARD` stage
/// of the frame body (`$416C`). The listing's other read, `$4044`, is `warm_init`'s
/// start-key wait and stays in the generated stream.
pub(crate) const KBD_READ: u16 = 0xc000;
/// `$C010` — the keyboard strobe clear (listing `[KBDSTRB 清键盘选通]`). A store consumes the
/// key so the next read of [`KBD_READ`] cannot re-fire it. The listing strobes it three
/// times (`$4041`/`$404B`/`$4173`); the fused layer models the frame body's (`$4173`).
pub(crate) const KBDSTRB_CLEAR: u16 = 0xc010;
/// `$C051` — the text-mode latch (listing `[TXTSET 文本模式]`). Read for the effect, not the
/// value: `warm_init` latches text mode right after the title printer returns
/// (`$402F LDA $C051`, the instruction after [`WARM_TITLE_RETURN`]).
pub(crate) const TXTSET_READ: u16 = 0xc051;
/// `$C054` — the text page-one latch (listing `[TXTPAGE1 文本页 1]`), read one instruction
/// after [`TXTSET_READ`] at `$4032`. ★The listing shows a second read at `$4068`, which lies
/// **outside** `warm_init` (`$400E`–`$4044`), so the fused layer models one of the two and
/// the witness records that asymmetry instead of averaging it away.
pub(crate) const TXTPAGE1_READ: u16 = 0xc054;
/// `$C070` — the paddle trigger (listing `[PTRIG 触发桨]`). `read_paddle` reads it once
/// (`$4215`) to start the one-shot timer for the paddle selected in [`PADDLE_NUM`], then
/// counts until [`PADDLE_TIMER_READ_BASE`] comes back positive.
pub(crate) const PTRIG_READ: u16 = 0xc070;
/// `$C064` indexed by [`PADDLE_NUM`] — the discharge read whose bit 7 stays set while the
/// paddle timer is counting, so the count *is* the paddle position. ★The listing line
/// `$421C LDA $C064,X` carries **no** hardware annotation, so this name claims only the
/// role the surrounding `read_paddle` lines show: read in a loop until bit 7 clears.
pub(crate) const PADDLE_TIMER_READ_BASE: u16 = 0xc064;
/// `$C061` indexed by [`PADDLE_NUM`] — the read whose bit 7 is the paddle button.
/// `check_button` reads it once (`$4253 LDA $C061,X`) and calls `fire_shell` when the bit is
/// set. ★Like [`PADDLE_TIMER_READ_BASE`], the listing line carries **no** hardware
/// annotation, so the name stops at the role the routine shows and does not import one.
pub(crate) const PADDLE_BUTTON_READ_BASE: u16 = 0xc061;

// ——————————————————————————————————————————————————————————————
// 【P235a】the **`test_flier_shot` scratch five** and the two returns of the calls that
// finish that routine. ★These five are the first addresses in this registry whose **name is
// the ROM's own symbol**: the tracked listing prints each as a data row —
// `$6923  .byte $00 ; TestFlierShot_flier_c_pixel` — and expands that same symbol in the
// annotation of every instruction that stores or loads it
// (`[TestFlierShot_flier_c_pixel $6923]`). So unlike the frame-stage rows, where the name is
// ours and only claims which call returns here, these five claim what the **disassembler**
// called the byte, and [`crate::domain_flier_shot_scratch_naming_tests`] requires the
// constant's words and the symbol's words to be the same set.
//
// ★Where they live is itself evidence: the routine table puts `test_flier_shot` at
// `$688A`–`$6923`, so the scratch block starts on the byte immediately after the routine ends
// — the ROM parks A/X/Y, the record index, and the mask offset in the five bytes behind its
// own tail, because the code region is writable and this routine is the only thing that runs
// there. `A`/`X`/`Y` are saved at the entry (`$688A`/`$688D`/`$6890`) because the shell test
// walks four flier records through `add_shrapnel` and `increase_score` and must hand the
// caller back what it got.
// ——————————————————————————————————————————————————————————————

/// `$6923` — the ROM's `TestFlierShot_flier_c_pixel`: the shell's own colour byte, saved at
/// the routine's entry (`$688A STA $6923`) and read back once per flier record by the sprite
/// test (`$68DF AND $6923`). ★A data row in the listing (`.byte $00`), not an instruction.
pub(crate) const TEST_FLIER_SHOT_C_PIXEL: u16 = 0x6923;
/// `$6924` — `TestFlierShot_flier_c_x_hi`: the high byte of the shell's screen address,
/// stored at `$688D STX $6924` and reloaded at `$68A3 LDA $6924` to rebuild the pointer.
pub(crate) const TEST_FLIER_SHOT_C_X_HI: u16 = 0x6924;
/// `$6925` — `TestFlierShot_flier_c_y`: the shell's screen row, stored at `$6890 STY $6925`
/// and reloaded at `$68AF LDA $6925`.
pub(crate) const TEST_FLIER_SHOT_C_Y: u16 = 0x6925;
/// `$6926` — `TestFlierShot_flier_c_idx`: **which** flier record this pass is testing.
/// Stored at the top of the record loop (`$6895 STX $6926`) and read by `next_flier`
/// (`$68EC LDA $6926`) to add one 10-byte record. ★The reason it cannot live in `X`: the
/// record walk needs `X` as a sprite offset, and the callee it calls clobbers `X`.
pub(crate) const TEST_FLIER_SHOT_C_IDX: u16 = 0x6926;
/// `$6927` — `TestFlierShot_flier_c_off`: the mask-byte offset within the flier sprite,
/// stored at `$68BF STA $6927` and reloaded at `$68DA LDY $6927` to index the mask table.
pub(crate) const TEST_FLIER_SHOT_C_OFF: u16 = 0x6927;

/// `$6912`: return point of `$690F JSR $510E` (`add_shrapnel`) — the address the shell-hit
/// path lands on once the fragments are allocated, which is where it arms the hit sound
/// (`$6914 STA $6CD5`, [`crate::domain_export`]'s sound event). ★The listing prints no label
/// here, so this name is ours and claims only which call returns here.
pub(crate) const TEST_FLIER_SHOT_SHRAPNEL_RETURN: u16 = 0x6912;
/// `$6921`: return point of `$691E JSR $5BB8` (`increase_score`) — the **last** thing the
/// shell test does: pay for the kill, then `CLC`/`RTS` back into the record walk. Same
/// drawer 【P192a】 counted as the frame's score side effect.
pub(crate) const TEST_FLIER_SHOT_SCORE_RETURN: u16 = 0x6921;

// ——————————————————————————————————————————————————————————————
// 【P236a】the rest of the **bomb routine family**: how the frame body gets into
// `try_drop_bomb` and `update_bombs`, how `update_bombs` closes its own record loop, and where
// the loop lands when the erase pass calls the sprite drawer. ★Two of these four are the ROM's
// own words and two are ours, and the witnesses [`crate::domain_bomb_dispatch_naming_tests`]
// keep those two kinds apart: `$6928`/`$69D6` are labelled by the listing with the routine's own
// lowercase name (so the constant, the label, and the Rust routine must be one word three ways),
// `$69DD` carries the disassembler's symbol `UpdateBombs_Loop:` above its instruction (so the
// constant's words must equal that symbol's words), and `$69F7` carries **no** label — that name
// only claims which call returns there, and the witness pins the absence of a label so a role
// name cannot later be read as a word the disk printed.
//
// ★Why a loop address is worth naming: the machine reaches `$69DD` two ways — falling through
// from the loop prelude and via `$6A83 JMP $69DD`, which is how a bomb record hands the loop to
// the next record after a hit ends one. The fused layer writes that second way as a literal
// jump back to the top of its own `loop`, so the digit is the *only* thing saying which loop
// that jump belongs to.
// ——————————————————————————————————————————————————————————————

/// `$6928` — entry of `try_drop_bomb`: pick a bomber lane, and if the lane is free and the drop
/// counters allow it, plant a bomb record. ★The listing labels the address `try_drop_bomb:`, the
/// routine table prints the row `| \`$6928\` | \`$69D6\` | bomb | \`try_drop_bomb\` |`, and the
/// frame body calls it from one place: `$414E JSR $6928`.
pub(crate) const TRY_DROP_BOMB_ENTRY: u16 = 0x6928;
/// `$69D6` — entry of `update_bombs`: the per-frame pass over the two bomb records — erase the
/// old sprite, mirror `status` into `old_status`, draw the live sprite, integrate velocity,
/// retire what reached the ground or the gun. ★Labelled `update_bombs:`; the frame body calls it
/// from `$413E JSR $69D6`, and its range runs to `$6A87`, where `draw_bomb` begins.
pub(crate) const UPDATE_BOMBS_ENTRY: u16 = 0x69D6;
/// `$69DD` — ★**the ROM's own `UpdateBombs_Loop:`**: top of the per-record loop, and the first
/// thing it does is park the record index in `$76` because the erase pass below walks `X` through
/// the sprite's four rows and calls `draw_bomb`, both of which destroy `X`. The machine jumps
/// back here from `$6A83 JMP $69DD` to hand the loop to the next record; the fused layer models
/// that jump as a jump to the top of its own `loop`.
pub(crate) const UPDATE_BOMBS_LOOP: u16 = 0x69DD;
/// `$69F7`: return point of `$69F4 JSR $6A87` (`draw_bomb`) **inside the erase pass** — the
/// call that redraws the sprite at its *old* coordinates, which is how the previous frame's bomb
/// gets wiped. The line the CPU lands on is `LDX $76`, which takes the record index back from
/// the byte `UpdateBombs_Loop` parked it in. ★No label here in the listing, so this name is
/// ours and claims only which call returns here.
pub(crate) const UPDATE_BOMBS_ERASE_RETURN: u16 = 0x69F7;

// ——————————————————————————————————————————————————————————————
// 【P237a】the **inside** of the bomb pass: the two places the record walk comes back
// from a callee, the point where the two horizontal wrap-around fix-ups rejoin, and the
// three addresses the sprite drawer uses for its collision test. ★Three of the six names
// are the disassembler's own symbols — `UpdateBombs_NoOvfl:` above `$6A4E`,
// `DrawBomb_CheckColl1:` above `$6AC9`, `DrawBomb_CheckColl2:` above `$6ACF`, and
// `DrawBomb_CheckComm:` above `$6AD2` — so those constants are held to 【P235a】's
// word-set ruler. ★The two return points carry **no** label, so their names claim only
// which call returns there, and (as in 【P236a】) the witnesses at
// [`crate::domain_bomb_draw_naming_tests`] pin the absence rather than assume it.
//
// ★Why the collision triple is worth naming at all: the fused layer does not execute these
// three addresses as a routine — it calls its own `check_bomb_coll` and hands it *which entry*
// the machine would have entered (`$6AC9` or `$6ACF`), because the two entries differ in one
// byte (which image-table row the drawn pixel came from) and the tail they share is where the
// shell records get walked. The digit is what says which of the two callers a behaviour
// witness is talking about.
// ——————————————————————————————————————————————————————————————

/// `$6A12`: return point of `$6A0F JSR $6A87` (`draw_bomb`) **inside the draw pass** — the call
/// that puts the bomb's sprite on the page at its *new* coordinates. The line the CPU lands on is
/// `INC $6CD7`, the active-bomb counter ([`ACTIVE_BOMB_COUNT`]), so the count is raised only after
/// the sprite really went out. ★No label here in the listing, and this is a *different* return
/// point from 【P236a】's `$69F7`: that one is the erase pass's, this one the draw pass's.
pub(crate) const UPDATE_BOMBS_DRAW_RETURN: u16 = 0x6A12;
/// `$6A4E` — ★**the ROM's own `UpdateBombs_NoOvfl:`**: where the two horizontal fix-ups rejoin
/// after a bomb crossed the page edge (`INC $6B55,X` when it wrapped right, `DEC $6B55,X` when it
/// wrapped left). The machine gets here three ways — `BCC $6A33`, `BCC`-complement `BCS $6A47`, and
/// the `JMP $6A3A` the fused layer models — and the first thing it does is store the corrected low
/// byte back into `bomb_x_lo`.
pub(crate) const UPDATE_BOMBS_NO_OVFL: u16 = 0x6A4E;
/// `$6A77`: return point of `$6A74 JSR $6B2F` (`add_bomb_shrapnel`) — the burst a bomb makes when
/// it reaches the gun. The lines it lands on are `LDA #$FF` / `STA $42E8`, arming the gun-destroy
/// timer ([`GUN_DESTROY_TIMER`]), so the timer starts *after* the shrapnel was handed out. ★No
/// label here: the listing's `UpdateBombs_HitGun:` sits four bytes earlier, above `$6A6D`.
pub(crate) const UPDATE_BOMBS_SHRAPNEL_RETURN: u16 = 0x6A77;
/// `$6AC9` — ★**the ROM's own `DrawBomb_CheckColl1:`**, called from `$6AAC JSR $6AC9` when the
/// first image row's `EOR`/`STA` left a pixel that differs from the bitmap (something was already
/// on the page there). It reloads that row's byte from `bomb_images` (`$6BCE,X`) and jumps to the
/// shared tail. The fused layer's `check_bomb_coll` takes this digit as its *which caller* tag.
pub(crate) const DRAW_BOMB_CHECK_COLL1: u16 = 0x6AC9;
/// `$6ACF` — ★**the ROM's own `DrawBomb_CheckColl2:`**, called from `$6ABC JSR $6ACF` for the
/// **second** image row: it reloads that row's byte from `bomb_images` (`$6BCF,X`, one byte above
/// the `$6BCE,X` row 【`DRAW_BOMB_CHECK_COLL1`】 reloads) and jumps to the same shared tail.
pub(crate) const DRAW_BOMB_CHECK_COLL2: u16 = 0x6ACF;
/// `$6AD2` — ★**the ROM's own `DrawBomb_CheckComm:`**, the tail both check entries jump to
/// (`$6ACC JMP $6AD2`). It parks the redrawn byte in `$7C`, leaves at once when no bomb is on the
/// page (`$7F`), sets `[$0081] ← 1` — the flag `update_bombs` reads back at `$6A65 LDY $81` to kill
/// the bomb and the gun — and only then walks the shell records for a mid-air shell at that pixel.
pub(crate) const DRAW_BOMB_CHECK_COMM: u16 = 0x6AD2;

// ——————————————————————————————————————————————————————————————
// 【P238a】the **callee** side of the same debt. The ledger counts a `0x…` literal of three
// or more digits, so a machine `JSR $addr` written as its two operand bytes —
// `jsr_push(c, bus, 0x0E, 0x51)` — was invisible to it: the same `$510E` stood named in one
// line (a return point's call) and anonymous in the next. [`crate::semantic_routines::jsr_abs`]
// closes the shape; these two entries are the callees that had the most call sites and no name
// yet. ★Both are words the listing prints three ways — a range-table row, a lowercase label
// above the first instruction, and a `── $ADDR  name  [group] ──` section header — and every
// ROM `JSR` into them repeats the word in its annotation, so
// [`crate::domain_jsr_callee_naming_tests`] holds the constant to all four and additionally
// checks that the fused layer's call count equals the ROM's `JSR` count for that routine.
// ——————————————————————————————————————————————————————————————

/// `$510E` — entry of `add_shrapnel`: allocate the fragments of one burst with velocity and
/// colour from a burst type. ★The listing labels it `add_shrapnel:`, the routine table prints the
/// row `| \`$510E\` | \`$526C\` | shrapnel | \`add_shrapnel\` |`, the section header is
/// `── $510E  add_shrapnel  [shrapnel] ──`, and the ROM calls it from **7** places — which is how
/// many `jsr_abs`/`jsr_to_abs` calls the fused layer makes with this name.
pub(crate) const ADD_SHRAPNEL_ENTRY: u16 = 0x510E;
/// `$5BB8` — entry of `increase_score`: add a BCD amount to the score and redraw the scoreboard.
/// ★Labelled `increase_score:`; table row `| \`$5BB8\` | \`$5BE0\` | score | \`increase_score\` |`,
/// section header `── $5BB8  increase_score  [score] ──`, and the ROM calls it from **6** places —
/// the same count the fused layer must reach with this name.
pub(crate) const INCREASE_SCORE_ENTRY: u16 = 0x5BB8;
/// `$5BE6` — entry of `reduce_score`: subtract a BCD amount from the score, clamp at zero, and
/// redraw before and after. ★Labelled `reduce_score:`; table row
/// `| \`$5BE6\` | \`$5C12\` | score | \`reduce_score\` |`, section header
/// `── $5BE6  reduce_score  [score] ──`, and the ROM calls it from **1** place — `$5E7F`, inside
/// `fire_shell`, which pays for the shell before it flies.
pub(crate) const REDUCE_SCORE_ENTRY: u16 = 0x5BE6;
/// `$5C12` — entry of `do_draw_score`: turn the BCD score into four digits and XOR the glyphs into
/// the HIRES scoreboard. ★Labelled `do_draw_score:`; table row
/// `| \`$5C12\` | \`$5C9D\` | score | \`do_draw_score\` |`, section header
/// `── $5C12  do_draw_score  [score] ──`, and the ROM calls it from **4** places
/// (`$5BC4`/`$5BDC`/`$5BEC`/`$5C0E`). ★The fused layer names it from **5** sites: the extra one is
/// [`DRAW_SCORE_TRAMPOLINE`], whose `JSR` the machine reaches by a `JMP` and which this crate
/// inlines — [`crate::domain_jsr_callee_naming_tests`] pins that arithmetic instead of pretending
/// the two counts are the same shape.
pub(crate) const DO_DRAW_SCORE_ENTRY: u16 = 0x5C12;
/// `$6D8C` — `print_title`. Table row `| `$6D8C` | `$7131` | text | `print_title` |`, label
/// `print_title:`, header `── $6D8C  print_title  [text] ──`. ★The whole text page is this one
/// routine's output: it clears `$0400-$07FF` and prints title/score/high-score/instructions, and
/// it is the **only** thing in the ROM that calls [`PRINT_STRING_ENTRY`] (24 times) and
/// [`PRINT_DEC16_ENTRY`] (twice) — so every word the player ever reads on the text page is drawn
/// from inside here. The ROM calls it from **1** place (`$402C`, inside `warm_init`, whose landing
/// this crate already books as [`WARM_TITLE_RETURN`]); the fused layer calls it exactly once.
/// ★【P273a】: this is the entry the death re-print reaches — the same byte 【P268a】/【P269a】 read
/// the 960 text cells *behind*, now named on the caller's side too.
pub(crate) const PRINT_TITLE_ENTRY: u16 = 0x6D8C;
/// `$7131` — `print_dec16`. Table row `| `$7131` | `$7166` | text | `print_dec16` |`, label
/// `print_dec16:`, header `── $7131  print_dec16  [text] ──`. ★Prints the 16-bit BCD pair
/// `$7C`/`$7D` as four decimal digits: it drains the two nibbles of each byte through
/// [`PRINT_DEC16_PRINT_MAYBE`] three times and tail-`JMP`s into [`OUTPUT_CHAR_ENTRY`] for the last
/// digit — ★that tail-jump is why the last digit costs no `RTS` and why the leading-zero
/// suppression survives across all four digits. The ROM calls it from **2** places (`$6E05`,
/// `$6E25`), both inside [`PRINT_TITLE_ENTRY`] (score, then high score); the fused layer calls it
/// exactly twice.
pub(crate) const PRINT_DEC16_ENTRY: u16 = 0x7131;
/// `$7155` — the listing's own `PrintDec16_PrintMaybe:` **mid-routine re-entry**: leading-zero
/// suppression plus the significant-digit latch `$7E`, five instructions that the digits of
/// [`PRINT_DEC16_ENTRY`] reach by `JSR` rather than by falling through. ★Like
/// [`DRAW_SCORE_TRAMPOLINE`] it is an entry point with a label but **no table row of its own** —
/// the routine table books `$7131`–`$7166` as one range — so it carries the listing's own CamelCase
/// symbol instead of a lowercase routine word, and it is deliberately *not* a row in
/// [`crate::domain_jsr_callee_naming_tests`] (whose word rule asks for a lowercase start-of-routine).
/// The ROM reaches it from **3** places (`$713B`/`$7142`/`$714B`, all inside `print_dec16`); the
/// fused layer calls it exactly three times. ★The listing also prints `JSR $7155` rows at
/// `$7303`–`$7313`, but those belong to `text_dup` (`$7303`–`$736B`), the row
/// `| `$7303` | `$736B` | text | `text_dup` | span | 未引用的重复文本例程副本` calls an
/// **unreferenced copy** — the machine never runs it, so it is not a fourth caller.
pub(crate) const PRINT_DEC16_PRINT_MAYBE: u16 = 0x7155;
/// `$7166` — `print_string`. Table row `| `$7166` | `$718A` | text | `print_string` |`, label
/// `print_string:`, header `── $7166  print_string  [text] ──`. ★Prints the high-bit-terminated
/// string that follows the `JSR` **in the caller's own instruction stream**: it reads the caller's
/// return address as data, which is why 【P165a】's ledger calls this byte a dispatch key rather
/// than a plain callee — the string it prints is not an argument, it is the caller's tail. The ROM
/// calls it from **24** places, ★all of them inside [`PRINT_TITLE_ENTRY`] (`$6DA9`…`$7108`, one per
/// printed label), because that routine is the only caller in the whole ROM; this crate implements
/// `print_title` as one fused routine that hands the string bytes over directly, so the fused layer
/// makes **2** calls with this name — ★the count that differs, and [`crate::domain_jsr_callee_naming_tests`]
/// pins that arithmetic instead of pretending the two shapes are the same.
pub(crate) const PRINT_STRING_ENTRY: u16 = 0x7166;
/// `$718A` — `set_text_ptr`. Table row `| `$718A` | `$719A` | text | `set_text_ptr` |`, label
/// `set_text_ptr:`, header `── $718A  set_text_ptr  [text] ──`. ★Loads the text-page row pointer
/// for `Y` from `text_line_addrs` — the byte pair 【P268a】's口径 A read-out walks with
/// `text_line_addr`, seen here from the routine side. The ROM calls it from **1** place (`$7166`,
/// the *first instruction* of [`PRINT_STRING_ENTRY`], which reaches it before its own loop starts);
/// the fused layer calls it exactly once. ★`text_dup` (`$732E`) prints a second `JSR $718A` row,
/// but that routine is the unreferenced copy and never runs.
pub(crate) const SET_TEXT_PTR_ENTRY: u16 = 0x718A;
/// `$719A` — `output_char`. Table row `| `$719A` | `$71A3` | text | `output_char` |`, label
/// `output_char:`, header `── $719A  output_char  [text] ──`. ★Stores one high-bit-set character at
/// the pointer [`SET_TEXT_PTR_ENTRY`] loaded and advances the column — the single byte-writer that
/// every character of the text page goes through, and therefore the write end of the 960 cells
/// 【P268a】 reads. The ROM calls it from **2** places (`$6FBA` inside [`PRINT_TITLE_ENTRY`], `$717D`
/// inside [`PRINT_STRING_ENTRY`]`'s loop`) and ★`JMP`s into it from one more (`$7163`,
/// [`PRINT_DEC16_ENTRY`]`'s tail — a tail-jump, so it is not a `JSR` row and is not counted above);
/// the fused layer calls it exactly twice. ★`text_dup` (`$7345`) prints a third `JSR $719A` row and
/// a third tail-`JMP`, but that routine is the unreferenced copy and never runs.
pub(crate) const OUTPUT_CHAR_ENTRY: u16 = 0x719A;
/// `$5BDC` — the listing's own `DrawScore:` **trampoline**: two instructions, `JSR $5C12` then
/// `RTS`, sitting between `increase_score`'s tail and the `score_tmp` bytes. The ROM reaches it
/// from exactly one place — `$5DE6 JMP $5BDC ; 跳转 DrawScore`, the last act of `fire_shell` — so it
/// is an entry point with a label but no `JSR` of its own. ★Naming it is what lets the fused
/// layer's `jmp_abs` say which two-instruction block it lands in.
pub(crate) const DRAW_SCORE_TRAMPOLINE: u16 = 0x5BDC;
// ——————————————————————————————————————————————————————————————
// 【P240a】the `sound` group's three entries plus the three return points inside one of them.
// ★Same shape as the two entries above (a range-table row, a lowercase label, a section header, and
// every ROM `JSR` repeating the word), and one shape this module had before: three label-less
// **return points** inside `explode_gun`. The listing labels `$6C1B` (`ExplodeGun_SkipBaseErase:`)
// but prints no label at `$6C0E`/`$6C16`/`$6C30`, so those three names are ours and claim only
// *which call returns here* — which is exactly what [`crate::domain_jsr_callee_naming_tests`]'s
// return-point ruler checks, landing byte included.
// ——————————————————————————————————————————————————————————————

/// `$6C06` — entry of `explode_gun`: zero the gun angle, redraw the gun, erase the base **once**,
/// then push six shrapnel parameters and spawn the burst. ★Labelled `explode_gun:`; table row
/// `| \`$6C06\` | \`$6C31\` | sound | \`explode_gun\` |`, section header
/// `── $6C06  explode_gun  [sound] ──`, and the ROM calls it from **1** place — `$41F4`, in
/// `late_entry`.
pub(crate) const EXPLODE_GUN_ENTRY: u16 = 0x6C06;
/// `$6C31` — entry of `draw_gun_base`: XOR the static gun-base bitmap (draw it, and XOR again to
/// erase it). ★Labelled `draw_gun_base:`; table row
/// `| \`$6C31\` | \`$6C5B\` | sound | \`draw_gun_base\` |`, section header
/// `── $6C31  draw_gun_base  [sound] ──`, and the ROM calls it from **2** places — `$5DDB`
/// (`init_game`) and `$6C13` (inside `explode_gun`, behind the once-flag).
pub(crate) const DRAW_GUN_BASE_ENTRY: u16 = 0x6C31;
/// `$6C5C` — entry of `make_sounds`: advance the sound event, pick its per-event delay, and toggle
/// the speaker. ★Labelled `make_sounds:`; table row
/// `| \`$6C5C\` | \`$6CD5\` | sound | \`make_sounds\` |`, section header
/// `── $6C5C  make_sounds  [sound] ──`, and the ROM calls it from **2** places — `$4138` and
/// `$4280`, the two frame-body call sites 【P174a】 put on the sound axis.
pub(crate) const MAKE_SOUNDS_ENTRY: u16 = 0x6C5C;
/// `$6C0E` — the return of `$6C0B JSR $4624 redraw_gun`, inside `explode_gun`. ★The listing prints
/// **no label** here, so this name claims only that call; the landing byte is
/// `AD 5B 6C LDA $6C5B` — the once-flag read that decides whether the base gets erased.
pub(crate) const EXPLODE_GUN_REDRAW_RETURN: u16 = 0x6C0E;
/// `$6C16` — the return of `$6C13 JSR $6C31 draw_gun_base`, inside `explode_gun`. ★No label here
/// either (the nearest is `ExplodeGun_SkipBaseErase:` at `$6C1B`); the landing byte is
/// `A9 01 LDA #$01`, the value that arms that once-flag so a second explosion never erases again.
pub(crate) const EXPLODE_GUN_BASE_RETURN: u16 = 0x6C16;
/// `$6C30` — the return of `$6C2D JSR $510E add_shrapnel`, the last byte of `explode_gun`. ★No
/// label; the landing byte is `60 RTS` itself — ★the routine returns **through** this return point,
/// so a name here also says where the six pushed parameters end.
pub(crate) const EXPLODE_GUN_SHRAPNEL_RETURN: u16 = 0x6C30;

// ──────────────────────────────────────────────────────────────────────────────
// 【P241a】the `para` group's four callees: the paratrooper sprite routine's **two** entries, its
// busy-wait, and its death. Three of them are the usual shape (a routine-table range row, a
// lowercase label above the first instruction, a section header, and every ROM `JSR` repeating the
// word). ★The fourth is a shape this registry has not carried: a **second entry into the same
// routine**, which the listing marks only with the disassembler's synthetic `L_4BE0:` — a label
// that says nothing but "a branch target lives here". That one is named by role, and
// [`crate::domain_jsr_callee_naming_tests`]'s second-entry witness is what keeps the role honest.
// ──────────────────────────────────────────────────────────────────────────────

/// `$4BC3` — entry of `delay_168`: `LDX #$12` into a `DEX`/`INX`/`DEX`/`BNE` loop, the busy-wait the
/// ROM burns between two para records. ★Labelled `delay_168:`; table row
/// `| \`$4BC3\` | \`$4BCB\` | para | \`delay_168\` |`, section header
/// `── $4BC3  delay_168  [para] ──`, and the ROM calls it from **2** places — `$4B94` (return
/// [`PARA_DRAW_PASS`]) and `$4BB1` (return [`PARA_NEXT_RECORD`]), i.e. once per pass.
pub(crate) const DELAY_168_ENTRY: u16 = 0x4BC3;
/// `$4BCB` — the **body-only** entry of `draw_para_no_chute`: four `INX` first, then load the row/lo
/// address pair for `X`, read the page byte, `EOR #$08`, and `JMP $4C32` into `draw_para_body`.
/// ★Labelled `draw_para_no_chute:`; table row `| \`$4BCB\` | \`$4C32\` | para |
/// \`draw_para_no_chute\` |`, section header `── $4BCB  draw_para_no_chute  [para] ──`, and the ROM
/// calls it from **3** places — `$4B3D` (collateral spray, return [`PARA_SPRAY_RETURN`]), `$4B88`
/// (erase pass, return [`PARA_ERASE_BODY_RETURN`]), `$4BA5` (draw pass, return
/// [`PARA_DRAW_BODY_RETURN`]).
pub(crate) const DRAW_PARA_NO_CHUTE_ENTRY: u16 = 0x4BCB;
/// `$4BE0` — the **chute** entry, ★the second way into that same routine: it skips the four `INX`
/// (the caller already left `X` on the chute's first row) and starts its page reads one row earlier,
/// `EOR #$1C` where the body entry used `EOR #$08`. The listing prints only `L_4BE0:` here — a
/// synthetic label, not a word — so this name is ours and says only which entry it is; the crate's
/// own bracketing names agree, since the ROM's two calls into it return at [`PARA_ERASE_CHUTE_RETURN`]
/// and [`PARA_DRAW_CHUTE_RETURN`]. ★It has **no** routine-table row of its own: the table books the
/// whole routine as `$4BCB`–`$4C32`, so this address lives inside a row rather than starting one.
/// The ROM calls it from **2** places — `$4B8E` and `$4BAB`, one per pass.
pub(crate) const DRAW_PARA_CHUTE_ENTRY: u16 = 0x4BE0;
/// `$4D36` — entry of `explode_para`: turn a hit paratrooper into shrapnel and score. ★Labelled
/// `explode_para:`; table row `| \`$4D36\` | \`$4D4A\` | para | \`explode_para\` |`, section header
/// `── $4D36  explode_para  [para] ──`, and the ROM calls it from **3** places — `$4B4B` (return
/// [`PARA_EXPLOSION_ARM`]), `$4B5A` (return [`PARA_EXPLOSION_RECORD_RETURN`]), and `$4D24` inside
/// `check_fall_hit`.
pub(crate) const EXPLODE_PARA_ENTRY: u16 = 0x4D36;

// ──────────────────────────────────────────────────────────────────────────────
// 【P242a】two entries the previous batches left behind, one per ruler. [`REDRAW_GUN_ENTRY`] is the
// first **double-bare** line this ledger has cashed: its callee was spelled as two operand bytes
// *and* the call was already handing 【P240a】 a named return, so the callee half sat on the second
// ruler only. [`DRAW_PARA_BODY_ENTRY`] is the other shape: the routine's **only** way in is a `JMP`
// from inside another routine — no `JSR` anywhere in the ROM reaches it — so it can never have a
// return point, and its name has to lean on the jump row that is its whole existence.
// ──────────────────────────────────────────────────────────────────────────────

/// `$4624` — entry of `redraw_gun`: XOR-erase the gun at the angle still on the page, then draw it
/// at the new one. ★Labelled `redraw_gun:`; table row `| \`$4624\` | \`$469D\` | gun |
/// \`redraw_gun\` |`, section header `── $4624  redraw_gun  [gun] ──`, and the ROM calls it from
/// **2** places — `$4159` (in `late_entry`, return [`LATE_SKIP_DRAW`]) and `$6C0B` (inside
/// [`EXPLODE_GUN_ENTRY`], return [`EXPLODE_GUN_REDRAW_RETURN`]). ★Both of those returns were named
/// in 【P240a】, so this callee was the last double-bare line of that pair: naming it moves the
/// second ruler by two and the four-digit ruler not at all.
pub(crate) const REDRAW_GUN_ENTRY: u16 = 0x4624;
/// `$4C32` — entry of `draw_para_body`: store the XORed byte the caller just produced, then walk
/// the four body quadrants. ★Labelled `draw_para_body:`; table row
/// `| \`$4C32\` | \`$4CE6\` | para | \`draw_para_body\` |`, section header
/// `── $4C32  draw_para_body  [para] ──`. ★The ROM never `JSR`s here: its **only** way in is
/// `$4BDD JMP $4C32 ; 跳转 draw_para_body`, the tail of [`DRAW_PARA_NO_CHUTE_ENTRY`] — a tail jump,
/// so there is no return point to name and no `JSR` count to match. The fused layer mirrors that
/// jump with one `jmp_abs`, which is the shape 【P239a】 had to explain for `do_draw_score`; here it
/// is the whole of the routine's incoming traffic.
pub(crate) const DRAW_PARA_BODY_ENTRY: u16 = 0x4C32;

// ── 【P244a】the three shot tests one flying shell runs through, and the three bytes each call
// leaves behind. `update_shells` walks its record and asks the same question of every live shell:
// did it hit a paratrooper, a bomb, a flier? The machine answers with three separate `JSR`s, and
// each one lands back on a `BCC $5FBB` — the shared bail-out that disables the shell when the
// carry says "miss". ★These three call sites are the second instance of 【P240a】's shape: the
// callee bytes and the return byte were BOTH bare (`jsr_to(c, bus, 0x18, 0x60, 0x5F7D)`), so one
// call converts into two names and lowers both rulers — the callee is a listed routine with a
// label, a table row and a section header of its own, while the landing byte carries **no** label,
// which is why the two names are held to two different rulers and never merged into one.
// Note `test_flier_shot` sits in the `flier` group even though its caller is the shell loop: the
// group column is the disassembler's own filing, and the witness quotes it rather than restating
// what we think the routine belongs to.

/// `$6018` — entry of `test_para_shot`: test a flying shell against the paratrooper's sprite
/// masks and set the carry on a hit. ★Labelled `test_para_shot:`; table row
/// `| `$6018` | `$60AD` | shells | `test_para_shot` |`, section header
/// `── $6018  test_para_shot  [shells] ──`, and the ROM calls it from **1** place — `$5F7A`, the
/// first of the three questions `update_shells` asks about one shell.
pub(crate) const TEST_PARA_SHOT_ENTRY: u16 = 0x6018;
/// `$5FCF` — entry of `test_bomb_shot`: test a flying shell against the two falling bombs.
/// ★Labelled `test_bomb_shot:`; table row `| `$5FCF` | `$6018` | shells | `test_bomb_shot` |`,
/// section header `── $5FCF  test_bomb_shot  [shells] ──`, and the ROM calls it from **1** place —
/// `$5F7F`, the second question in the same pass. ★Its range ends exactly where `test_para_shot`
/// begins, which is what says these are two routines and not two stages of one.
pub(crate) const TEST_BOMB_SHOT_ENTRY: u16 = 0x5FCF;
/// `$688A` — entry of `test_flier_shot`: test a flying shell against a flier's sprite masks.
/// ★Labelled `test_flier_shot:`; table row `| `$688A` | `$6923` | flier | `test_flier_shot` |`,
/// section header `── $688A  test_flier_shot  [flier] ──`, and the ROM calls it from **1** place —
/// `$5F8E`, the third question. ★The table files this one under `flier`, not `shells`: the group
/// column is the listing's filing, and 【P233a】's three-way check quotes it as printed.
pub(crate) const TEST_FLIER_SHOT_ENTRY: u16 = 0x688A;
/// `$5F7D` — the return of `$5F7A JSR $6018 test_para_shot`, inside `update_shells`. ★The listing
/// prints **no** label here, so this name is ours and claims only which call returns here; the
/// landing byte is `90 3C BCC $5FBB ; 若 C=0 则跳转 UpdateShells_DisableShell` — a miss hands the
/// shell straight to the shared disable.
pub(crate) const UPDATE_SHELLS_TEST_PARA_RETURN: u16 = 0x5F7D;
/// `$5F82` — the return of `$5F7F JSR $5FCF test_bomb_shot`, inside `update_shells`. ★No label
/// here either; the landing byte is `90 37 BCC $5FBB ; 若 C=0 则跳转 UpdateShells_DisableShell`.
/// ★Same instruction, different displacement: what separates this name from
/// [`UPDATE_SHELLS_TEST_PARA_RETURN`] is which `JSR` reached it, which is exactly the claim the
/// witness is allowed to check.
pub(crate) const UPDATE_SHELLS_TEST_BOMB_RETURN: u16 = 0x5F82;
/// `$5F91` — the return of `$5F8E JSR $688A test_flier_shot`, inside `update_shells`. ★No label;
/// the landing byte is `90 28 BCC $5FBB ; 若 C=0 则跳转 UpdateShells_DisableShell`, the third of
/// the three bail-outs that share one target.
pub(crate) const UPDATE_SHELLS_TEST_FLIER_RETURN: u16 = 0x5F91;
// ── 【P245a】 seven more label-less return points ──────────────────────────────────────────
// ★【P244a】 proved one call can pay on two rulers at once; this family is the cheaper shape it
// left behind — the **callee already has a name**, only the landing byte is still a bare `0x…`.
// Each of the seven therefore moves `bare` by one and leaves the split ruler alone. ★None of the
// seven carries a listing label, so every name here claims only which call returns here, and each
// doc cites the `JSR`, the callee word, the byte, and the two labels the listing prints **around**
// it (the witness `the_p245a_windows_still_print_their_labels` keeps that last part honest).
/// `$5525` — the return of `$5522 JSR $5BB8 increase_score`, inside `test_shrp_hit_para`
/// (range `$5491`–`$5552`). ★No label; the listing brackets this byte between
/// `TestShrpHitPara_SkipZ` (`$551E`) and `TestShrpHitPara_Explode` (`$5527`) and prints nothing
/// here. The landing byte is `A9 00 LDA #$00 ; A ← #$00`, and the pay block the call sits in is
/// reachable only from `TestShrpHitPara_BodyShot` — the miss path jumps straight past it at
/// `$5511 JMP $5527`.
pub(crate) const TEST_SHRP_HIT_PARA_SCORE_RETURN: u16 = 0x5525;
/// `$553E` — the return of `$553B JSR $510E add_shrapnel`, in the same body-hit block of
/// `test_shrp_hit_para`. ★No label; the last word the listing prints before it is
/// `TestShrpHitPara_Explode` (`$5527`) and the next is the neighbour routine's own entry,
/// `test_shrp_hit_flier` (`$5552`). The landing byte is `A6 85 LDX $85 ; X ← [$0085]`, and the
/// three instructions after it (`$5540 LDA $5850,X` → `LSR`×3 → `$5546 STA $83`) re-arm the
/// fragment's horizontal position that [`ADD_SHRAPNEL_ENTRY]` just allocated.
pub(crate) const TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN: u16 = 0x553E;
/// `$562B` — the return of `$5628 JSR $510E add_shrapnel`, inside `test_shrp_hit_flier`
/// (range `$5552`–`$5646`). ★No label; the listing's words around it are
/// `TestShrpHitPara_Clash_560B` (`$560B`) and, past the routine's end, the colour tables at
/// `$5646`. The landing byte is `A9 05 LDA #$05 ; A ← #$05`, which is the score the flier kill
/// pays — ★and it hands straight to `$562D LDX #$00` then `$562F JSR $5BB8`, the sibling call this
/// batch names as [`TEST_SHRP_HIT_FLIER_SCORE_RETURN`].
pub(crate) const TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN: u16 = 0x562B;
/// `$5632` — the return of `$562F JSR $5BB8 increase_score`, two instructions down from
/// [`TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN`] and in the same flier-hit block. ★No label; the landing
/// byte is `A6 85 LDX $85 ; X ← [$0085]`, followed by the same `LDA $5850,X`/`LSR`×3/`STA $83`
/// re-arm the para sibling lands into. ★Two routines, one shared tail shape — which is why the
/// witness asks which `JSR` reached the byte, never what the byte is worth.
pub(crate) const TEST_SHRP_HIT_FLIER_SCORE_RETURN: u16 = 0x5632;
/// `$5E82` — the return of `$5E7F JSR $5BE6 reduce_score`, at the very end of `fire_shell`
/// (range `$5DEA`–`$5E83`). ★No label, and the landing byte is `60 RTS ; 返回` — the routine's
/// **own last instruction**, so this return does not continue into code: `$5E83` onward is
/// `.byte $8B,$A6,…` data. ★The fused layer must therefore hand control back here rather than
/// fall through, which is the one behaviour claim this name carries beyond "which call returned".
/// The block it lands in is the listing's `FireShell_SubPoint:` (`$5E7B`) — the point a shot costs.
pub(crate) const FIRE_SHELL_SCORE_RETURN: u16 = 0x5E82;
/// `$608C` — the return of `$6089 JSR $510E add_shrapnel`, inside `test_para_shot`
/// (range `$6018`–`$60AD`). ★No label; the listing prints `TestParaShot_SetSound` (`$6070`) before
/// it and `TestParaShot_HitBody1_609B` (`$609B`) after it. The landing byte is
/// `A6 82 LDX $82 ; X ← [$0082]`, and the four instructions after it (`$608E LDA $83` →
/// `$6090 CMP #$04` → `$6092 BCS $609B`) are the count check that decides whether the para dies
/// outright.
pub(crate) const TEST_PARA_SHOT_SHRAPNEL_RETURN: u16 = 0x608C;
/// `$60A9` — the return of `$60A6 JSR $5BB8 increase_score`, the last call `test_para_shot` makes.
/// ★No label; the words around it are `TestParaShot_HitBody1_609B` (`$609B`) and, one byte past
/// the routine's end, `is_steerable` (`$60AD`). The landing byte is `A6 83 LDX $83 ; X ← [$0083]`,
/// then `$60AB CLC` / `$60AC RTS` — ★the carry-cleared return that tells the shell loop "stop,
/// this shell is spent", so this byte is the last thing the score pays for.
pub(crate) const TEST_PARA_SHOT_SCORE_RETURN: u16 = 0x60A9;

// ── 【P246a】 the shrapnel family: three entries the listing names, four label-less landings ──
// ★The other half of 【P244a】's split — calls whose **callee already carries the listing's own word**
// (label + routine-table row + section header), so one call pays on both rulers at once: the operand
// bytes leave the split ruler, the landing byte leaves the four-digit one. ★Three of these addresses
// also sit on a bare dispatch arm, which is 【P243a】's finding again — one constant, two bare sites —
// so `bare` moves seven here (4 landings + 3 arms) while `split` moves four.
/// `$5420` — `draw_shrap_frag`. Table row `| `$5420` | `$5491` | shrapnel | `draw_shrap_frag` |`,
/// label `draw_shrap_frag:`, header `── $5420  draw_shrap_frag  [shrapnel] ──`. ★XOR-draws one
/// fragment at the row/colour the caller left in `$83`/`$86`/`$8F`; the same routine **erases** when
/// the caller loads the `*_old_*` mirrors instead, which is why both passes of `update_shrapnel`
/// reach it. The ROM calls it from **2** places (`$5310`, `$5370`) and the fused layer now calls it
/// exactly twice.
pub(crate) const DRAW_SHRAP_FRAG_ENTRY: u16 = 0x5420;
/// `$5491` — `test_shrp_hit_para`. Table row `| `$5491` | `$5552` | shrapnel | `test_shrp_hit_para` |`,
/// label `test_shrp_hit_para:`, header `── $5491  test_shrp_hit_para  [shrapnel] ──`. ★Asks whether
/// the fragment in `$83`/`$86` overlaps a parachute, carrying the miss. The ROM reaches it from
/// **1** place (`$5358`, inside `update_shrapnel`); the fused layer calls it once.
pub(crate) const TEST_SHRP_HIT_PARA_ENTRY: u16 = 0x5491;
/// `$5552` — `test_shrp_hit_flier`. Table row `| `$5552` | `$5646` | shrapnel | `test_shrp_hit_flier` |`,
/// label `test_shrp_hit_flier:`, header `── $5552  test_shrp_hit_flier  [shrapnel] ──`. ★The flier
/// twin of [`TEST_SHRP_HIT_PARA_ENTRY`], same carry-on-miss contract, reached from **1** place
/// (`$535D`, two instructions after the para probe); the fused layer calls it once.
pub(crate) const TEST_SHRP_HIT_FLIER_ENTRY: u16 = 0x5552;
/// `$5313` — the return of `$5310 JSR $5420 draw_shrap_frag`, in `update_shrapnel`'s **first** pass
/// (range `$52EE`–`$5401`, whose loop `UpdateShrapnel_Loop_52F2` loads the `*_old_*` mirrors ⇒ the
/// XOR-erase pass). ★No label; the listing brackets the byte between `UpdateShrapnel_Loop_52F2`
/// (`$52F2`) and `UpdateShrapnel_Loop_531D` (`$531D`). The landing byte is
/// `E6 85 INC $85 ; [$0085] ← [$0085]+1` — ★the erase pass moves to the next fragment here, not at
/// the loop tail.
pub(crate) const UPDATE_SHRAPNEL_ERASE_FRAG_RETURN: u16 = 0x5313;
/// `$5373` — the return of `$5370 JSR $5420 draw_shrap_frag`, in `update_shrapnel`'s second pass at
/// the listing's `UpdateShrapnel_NoColl:` (`$5362`). ★No label; the words around it are
/// `UpdateShrapnel_NoColl` (`$5362`) and, further on, `UpdateShrapnel_NotNeg` (`$53A7`). The landing
/// byte is `A6 85 LDX $85 ; X ← [$0085]`, and the four instructions after it commit the new state
/// into the `*_old_*` mirrors — ★the draw the frame keeps, where [`UPDATE_SHRAPNEL_ERASE_FRAG_RETURN`]
/// is the draw that undid the previous one.
pub(crate) const UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN: u16 = 0x5373;
/// `$535B` — the return of `$5358 JSR $5491 test_shrp_hit_para`, inside the collision probe of
/// `update_shrapnel`. ★No label; `UpdateShrapnel_Loop_531D` (`$531D`) is printed before it and
/// `UpdateShrapnel_NoColl` (`$5362`) after. The landing byte is `90 05 BCC $5362` — ★a miss skips
/// the flier probe and the commit together.
pub(crate) const UPDATE_SHRAPNEL_TEST_PARA_RETURN: u16 = 0x535B;
/// `$5360` — the return of `$535D JSR $5552 test_shrp_hit_flier`, five bytes from
/// [`UPDATE_SHRAPNEL_TEST_PARA_RETURN`] in the same window. ★No label. The landing byte is
/// `90 00 BCC $5362` — ★a two-byte `BCC` whose displacement is `$00`, so it branches onto the
/// instruction right after itself: the ROM carries the branch, but it cannot skip anything, which is
/// why the fused layer keeps the call and lets its result go nowhere.
pub(crate) const UPDATE_SHRAPNEL_TEST_FLIER_RETURN: u16 = 0x5360;

// ── 【P247a】 two entries whose bare copies also sat on a dispatch arm, plus their label-less landings ──
// ★Same shape as 【P246a】, one family later: each of these two addresses was written bare in **two**
// production places (the operand bytes of a `jsr_to` and a `match c.pc` arm), and each call left a
// fourth-digit landing byte behind. ★Naming one entry therefore moves `bare` twice and `split` once.
/// `$6368` — `erase_draw_flier`. Table row `| `$6368` | `$6418` | flier | `erase_draw_flier` |`,
/// label `erase_draw_flier:`, header `── $6368  erase_draw_flier  [flier] ──`. ★XOR-erases the flier
/// bitmap the caller left behind and draws the new one through the same zero-page pair (`$76`/`$7B`),
/// which is why `update_fliers` reaches it once per flier per frame. The ROM calls it from **1** place
/// (`$6301`); the fused layer calls it once. ★Its own tail `$6414 JMP $636A` re-enters this routine's
/// **second** instruction (`EraseDrawFlier_DrawLoop`) — a loop back edge inside the routine, not a
/// second caller, which is why the fused layer's `jmp_abs` to `$636A` does not count here.
pub(crate) const ERASE_DRAW_FLIER_ENTRY: u16 = 0x6368;
/// `$6B1D` — `bomb_shot_fx`. Table row `| `$6B1D` | `$6B2F` | bomb | `bomb_shot_fx` |`, label
/// `bomb_shot_fx:`, header `── $6B1D  bomb_shot_fx  [bomb] ──`. ★The bomb's own death: `JSR $6B2F
/// add_bomb_shrapnel`, sound event `$06`, then `$6B2C JMP $5BB8` — ★a tail jump into `increase_score`,
/// so this routine never runs its own `RTS`; whoever called it comes back through `increase_score`.
/// The ROM calls it from **2** places (`$6013` in `test_bomb_shot`, `$6B09` in `draw_bomb`'s shell
/// scan); the fused layer calls it exactly twice.
pub(crate) const BOMB_SHOT_FX_ENTRY: u16 = 0x6B1D;
/// `$6304` — the return of `$6301 JSR $6368 erase_draw_flier`, inside `update_fliers`' flier loop
/// (range `$628A`–`$6368`). ★No label; `UpdateFliers_NoInc_62E7` (`$62E7`) is printed before it and
/// `UpdateFliers_Leftward` (`$631B`) after. The landing byte is `A6 7D LDX $7D ; X ← [$007D]` — ★the
/// loop reloads the slot index at the very byte the call returns to, so the erase-and-draw cannot be
/// hoisted out of its position without moving that reload.
pub(crate) const UPDATE_FLIERS_ERASE_DRAW_RETURN: u16 = 0x6304;
/// `$6B0C` — the return of `$6B09 JSR $6B1D bomb_shot_fx`, inside the shell-collision scan
/// `check_bomb_coll` (`$6AC9`–`$6B1C`) that `draw_bomb` runs per merged bitmap byte. ★No label;
/// `DrawBomb_Loop_6AE2` (`$6AE2`) is printed before it and `DrawBomb_NextShell` (`$6B0F`) after. The
/// landing byte is `4C 18 6B JMP $6B18 ; 跳转 DrawBomb_Bail` — ★a bomb killed by a shell leaves the
/// four-line scan through the bail, **not** through the next-shell edge, which is why the fused layer
/// bails out of its loop on this byte instead of continuing.
pub(crate) const DRAW_BOMB_BOMB_FX_RETURN: u16 = 0x6B0C;

// ── 【P248a】 two entries the routine table never booked, plus the five landings they left ──
// ★Both addresses live **inside** somebody else's booked range and carry nothing but the
// disassembler's synthetic label, so 【P233a】's word ruler cannot run here: `L_5402:`/`L_5460:` say
// only "a branch target lives here". They are named by role, after 【P241a】 — and the role words are
// not even ours: this crate has called them `GetShrapnelBitmap` (`rules.rs`/`updates.rs`) and "the
// `$5460` gate" (`game.rs`'s `Screen::gate_probe`) since the screen-fed differentials. ★Five calls,
// five label-less landings, and for once **no** dispatch arm: neither address is a pc the machine ever
// sat on at a frame boundary, so this batch moves the split ruler five times and the four-digit ruler
// five times, and leaves the key count alone.

/// `$5402` — `GetShrapnelBitmap`. ★A shared helper the routine table never booked: its own bytes
/// `$5402`–`$541F` sit **inside** `update_shrapnel`'s row
/// `| `$52EE` | `$5420` | shrapnel | `update_shrapnel` |`, and the listing prints only the synthetic
/// `L_5402:` here — ★while the byte right before it, `$5401 60 RTS`, is that routine's own labelled
/// `UpdateShrapnel_Return`. One byte apart, and the difference is the whole claim: `$5401` is where
/// `update_shrapnel` ends, `$5402` is a helper that lives in its shadow.
/// ★It is not a second way into its caller's routine (【P241a】's shape) but a helper that takes its
/// **arguments in zero page**: its first instruction is `A5 86 LDA $86`, and every one of its four
/// callers stores that byte **two** bytes before its `JSR` (`$52FD`/`$533C`/`$554B`/`$563F`), each after
/// putting the fragment's column into `$83`. It indexes the status pair `shrapnel_addrs $5658,X` into
/// `($80,$81)`, takes the fine offset from `shrapnel_offsets $5651,X`, and copies **10 bytes** down
/// into the sprite buffer `$76..$7F` — ★the very buffer `draw_shrap_frag` reads at `$5447 LDA $76,X`.
/// The ROM calls it from **4** places, and ★those four sit in **three different routines** — `$52FF`
/// (erase pass, `shrp_old_status`) and `$533E` (draw pass, `shrp_status`) in `update_shrapnel`,
/// `$554D` in `test_shrp_hit_para`, `$5641` in `test_shrp_hit_flier` — the last two on their **hit
/// tails**, right after the burst and the score have been paid, staging the fragment's next-frame
/// image. ★Four `JSR` rows, no table row, no label of its own: the same three readings that would
/// name a routine all come back empty here, which is why the name says only what the byte does.
pub(crate) const GET_SHRAPNEL_BITMAP_ENTRY: u16 = 0x5402;
/// `$5460` — ★the **gate** entry of `draw_shrap_frag`: the second way into the routine the table
/// books as `| `$5420` | `$5491` | shrapnel | `draw_shrap_frag` |`, marked by the listing only with
/// the synthetic `L_5460:`. ★Same walk, different question: both entries carry `X` into `$84`, walk
/// ten bytes over the same `hires_addr_hi $4D5E,X`/`hires_addr_lo $4E1E,X` row pair and stop at
/// `CPX #$0A`; the drawing entry masks with the parity colours and **writes** the page back
/// (`AND $8D`/`EOR ($80),Y`/`STA ($80),Y`), while this one only **asks**
/// (`AND #$7F`/`AND ($80),Y`/`BNE $548F`) and answers **in the carry** — walking off the end leaves C
/// set (the `CPX #$0A` that breaks the loop), while a hit of ink runs `$548F CLC` before its `RTS`.
/// ★That carry is exactly what its caller reads: the landing `$534D` is `B0 13 BCS $5362`, so "the
/// gate is shut" means "skip the collision tail". The ROM calls it from **1** place — `$534A`, inside
/// `update_shrapnel`'s own second pass — and this crate's own oldest word for it is
/// `Screen::gate_probe`, the `$5460` gate.
pub(crate) const SHRAP_FRAG_GATE_ENTRY: u16 = 0x5460;

/// `$5302` — the return of `$52FF JSR $5402 GetShrapnelBitmap`, in `update_shrapnel`'s **erase** pass:
/// the caller has just put `shrp_old_status` into `$86`, so the bitmap staged here is the one the
/// fragment is wearing **now**, which is what an XOR erase needs. ★No label; `UpdateShrapnel_Loop_52F2`
/// (`$52F2`) is printed before it and `UpdateShrapnel_Loop_531D` (`$531D`) after. The landing byte is
/// `A6 85 LDX $85 ; X ← [$0085]` — ★the pass reloads the slot index at the byte it returns to, the
/// same byte its twin below returns to, which is why the ruler asks for the call site, not for a
/// unique landing.
pub(crate) const UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN: u16 = 0x5302;
/// `$5341` — the return of `$533E JSR $5402 GetShrapnelBitmap`, in `update_shrapnel`'s **draw** pass
/// (`shrp_status` went into `$86` three bytes earlier). ★Same landing instruction as
/// [`UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN`] (`A6 85 LDX $85`) and no label of its own; the two are told
/// apart only by which `JSR` reached them — ★that is the whole reason this ruler keys on the call site.
/// The pass reads `shrp_xhi $585E,X` from here, where the erase pass reads `shrp_old_xhi $58C0,X`.
pub(crate) const UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN: u16 = 0x5341;
/// `$534D` — the return of `$534A JSR $5460` (`SHRAP_FRAG_GATE_ENTRY`, the gate entry of
/// `draw_shrap_frag`), in `update_shrapnel`'s draw pass. ★The only landing byte in this registry whose
/// **value is the answer**: `B0 13 BCS $5362` reads the carry the gate left behind, so the name claims
/// the call *and* says where the gate's answer is consumed — C set (no ink) jumps to
/// `UpdateShrapnel_NoColl` (`$5362`). No label; `UpdateShrapnel_Loop_531D` (`$531D`) is printed before
/// it and `UpdateShrapnel_NoColl` (`$5362`) after.
pub(crate) const UPDATE_SHRAPNEL_GATE_RETURN: u16 = 0x534D;
/// `$5550` — the return of `$554D JSR $5402 GetShrapnelBitmap`, on `test_shrp_hit_para`'s **hit tail**
/// (the burst `$553B JSR $510E` has been paid and the live status/column re-staged). The landing byte
/// is `18 CLC` and the byte after it is `60 RTS` — ★the tail stages the fragment's next-frame image and
/// then returns to `update_shrapnel` with **carry clear**, which is how the caller learns the hit was
/// consumed. ★No label; `TestShrpHitPara_Explode` (`$5527`) is printed before it and the neighbour
/// routine's own entry `test_shrp_hit_flier` (`$5552`) immediately after — one byte separates this
/// return from the next routine starting, which is why the ruler wants the call site.
pub(crate) const TEST_SHRP_HIT_PARA_BITMAP_RETURN: u16 = 0x5550;
/// `$5644` — the return of `$5641 JSR $5402 GetShrapnelBitmap`, on `test_shrp_hit_flier`'s **hit tail**
/// (score paid at `$562F JSR $5BB8 increase_score`, then the live status/column re-staged). ★Its last
/// three bytes are the same `18 CLC` / `60 RTS` tail as [`TEST_SHRP_HIT_PARA_BITMAP_RETURN`], one
/// routine over: the two shrapnel hit tests answer their caller the same way. ★No label; the last word
/// the listing prints before it is `TestShrpHitPara_Clash_560B` (`$560B`) — the disassembler keeps the
/// `TestShrpHitPara_*` prefix clean through this routine's tail, so a reader hunting `TestShrpHitFlier_*`
/// finds nothing here — and the data table `colors_even` (`$5646`) begins where this row ends.
pub(crate) const TEST_SHRP_HIT_FLIER_BITMAP_RETURN: u16 = 0x5644;

// ── 【P249a】 four entries that were bare in **two** productions each, plus two walking landings ──
// ★The widest shape this ledger has found: all four addresses sat on a `match c.pc` arm **and** in
// the operand bytes of a hand-spelled call, so one name takes one site off the four-digit ruler
// twice over — ★and for the first time every address in a batch is a dispatch key, which is why the
// key count moves by four here where 【P248a】's moved it not at all. The two landings belong to
// `draw_walking_para`, whose second call comes from the **last** byte of the routine before it: the
// landing is that routine's own `RTS`, so a reader hunting a label finds `CheckSabotage_DoDraw`
// three bytes earlier, at the call.
/// `$423F` — `check_button`. Table row `| `$423F` | `$4261` | input | `check_button` |`, label
/// `check_button:`, header `── $423F  check_button  [input] ──`. ★Debounces the fire button: a new
/// press under `$4251 STA $BF5B` (key-hit select) routes to `FireShell`, an already-held button does
/// not fire twice. The ROM calls it from **3** places, and the fused layer calls it exactly three
/// times — ★in two different shapes, because two of the three calls already had their landing named
/// (`LATE_CHECK_BUTTON_RETURN`/`LATE_CHECK_BUTTON_AGAIN_RETURN` from `late_entry`, which runs it a
/// second time at the end of the frame) while the `do_updates` call still ran its continuation by
/// hand against [`UPDATES_BUTTON_RETURN`]. ★Its `JSR $4135`/`JSR $415C` rows also sit inside
/// `late_entry`'s own range, so this entry is a callee, not a second way into anything.
pub(crate) const CHECK_BUTTON_ENTRY: u16 = 0x423F;
/// `$5A6B` — `draw_walking_para`. Table row `| `$5A6B` | `$5B26` | sabotage | `draw_walking_para` |`,
/// label `draw_walking_para:`, header `── $5A6B  draw_walking_para  [sabotage] ──`. ★XOR-draws the
/// saboteur's walking frames from the row/lo pair the caller parks in `parwalk_x_lo $5B28`/
/// `parwalk_x_hi $5B29` at the y in `parwalk_y $5B2B`; ★it books the range up to `$5B26`, so it ends
/// exactly where the saboteur-walk state block 【P211a】 named begins — the routine and its state are
/// adjacent bytes. The ROM calls it from **2** places (`$59F9`, `$5A67`), ★both inside
/// `check_sabotage` (`$58F8`–`$5A6B`): the walk pass and the draw pass, which is the same erase/draw
/// pair every other sprite routine in this game is reached by; the fused layer calls it twice.
pub(crate) const DRAW_WALKING_PARA_ENTRY: u16 = 0x5A6B;
/// `$6A87` — `draw_bomb`. Table row `| `$6A87` | `$6B1D` | bomb | `draw_bomb` |`, label
/// `draw_bomb:`, header `── $6A87  draw_bomb  [bomb] ──`. ★XOR-draws one bomb through the merged
/// bitmap buffer `$6A78`–`$6A86` and runs the four-line shell-collision scan over the same bytes —
/// ★the reason 【P237a】/【P247a】 kept finding this routine on both sides of a hit: the draw is where
/// a bomb dies, and its scan calls [`BOMB_SHOT_FX_ENTRY`] at `$6B09`. The ROM calls it from **2**
/// places (`$69F4`, `$6A0F`), ★both inside `update_bombs` — the erase pass and the draw pass, each
/// parking the record index in `$76` first because this routine destroys `X`; the fused layer calls
/// it exactly twice.
pub(crate) const DRAW_BOMB_ENTRY: u16 = 0x6A87;
/// `$6B2F` — `add_bomb_shrapnel`. Table row `| `$6B2F` | `$6B49` | bomb | `add_bomb_shrapnel` |`,
/// label `add_bomb_shrapnel:`, header `── $6B2F  add_bomb_shrapnel  [bomb] ──`. ★Stages a fragment
/// of type 3 at the bomb's own position (`parwalk`-style push: type, x hi, x lo+3, y, two zero
/// bytes) and tail-jumps into [`ADD_SHRAPNEL_ENTRY`] at `$510E` — ★so the bomb's debris enters the
/// same six-slot fragment table the gun's explosions use. The ROM calls it from **2** places
/// (`$6A74`, `$6B1D`): the impact tail inside `update_bombs`, and [`BOMB_SHOT_FX_ENTRY`]'s own first
/// instruction — ★this entry is the *callee* of the routine 【P247a】 named, which closes the
/// bomb-death family: shot-down and ground-hit both spawn debris through this one byte.
pub(crate) const ADD_BOMB_SHRAPNEL_ENTRY: u16 = 0x6B2F;

/// `$59FC` — the return of `$59F9 JSR $5A6B draw_walking_para`, at the listing's own
/// `CheckSabotage_UpdateAnim:` (`$59F9`). ★No label; the words around it are `CheckSabotage_SimpleMove`
/// (`$59EC`) and, past this routine's `$5A59` branch target, `CheckSabotage_DoDraw` (`$5A67`). The
/// landing byte is `AC 26 5B LDY $5B26 ; Y ← [para_horiz_mvmt $5B26]` — ★the walk reads its
/// horizontal-step tally at the byte the draw returns to, and `$59FF BEQ $5A59` sends a zero tally to
/// `CheckSabotage_MoveDown`, so the walk's *vertical* fallback is chosen off the draw's return.
pub(crate) const CHECK_SABOTAGE_ANIM_WALK_RETURN: u16 = 0x59FC;
/// `$5A6A` — the return of `$5A67 JSR $5A6B draw_walking_para`, at `CheckSabotage_DoDraw:` (`$5A67`).
/// ★The landing byte is `60 RTS` — ★this is `check_sabotage`'s own closing `RTS`, so the routine's
/// last act is a call into the next routine in the table and its caller's return address is spent
/// inside `draw_walking_para`. ★No label at the landing itself: the disassembler prints
/// `CheckSabotage_DoDraw` above the `JSR` three bytes earlier, which is the whole reason the ruler
/// here keys on the call site and not on the landing byte — [`CHECK_SABOTAGE_ANIM_WALK_RETURN`] and
/// this byte are five bytes apart in the same routine and are told apart only by which `JSR` reached
/// them.
pub(crate) const CHECK_SABOTAGE_DRAW_WALK_RETURN: u16 = 0x5A6A;

// ── 【P279a】 the naming-debt close 【P273a】's queue ① booked: the last **thirteen** split-byte
// callees and the last **fifteen** four-digit dispatch keys. ★Every word below is the listing's
// own — a label line above the address, a routine-table row starting at it, a section header
// quoting both — and ★this is the batch that takes the split ruler to **0** and leaves the
// dispatch table with no arm spelled in four digits (50 arms read three ways: the 44 named here
// and before, the 6 of 【P243a】's oldest batch, and 0 bare).
/// `$4207` — `delay_41k`. Table row `| `$4207` | `$4212` | input | `delay_41k` |`, label
/// `delay_41k:`, header `── $4207  delay_41k  [input] ──`. ★Busy-wait loop used by paddle/button
/// timing. The ROM calls it from **2** places (`$40A3`, `$40AC`), both inside `warm_init_key_loop`
/// (`$4044`-…), which this crate does **not** re-implement — the generated stream's `JSR`s land pc
/// on this dispatch key instead, so the fused layer names it but never calls it: ★a dispatch-only
/// entry, and why 【P279a】's callee table stops short of it.
pub(crate) const DELAY_41K_ENTRY: u16 = 0x4207;
/// `$4212` — `read_paddle`. Table row `| `$4212` | `$423F` | input | `read_paddle` |`, label
/// `read_paddle:`, header `── $4212  read_paddle  [input] ──`. ★Reads the selected paddle and
/// normalizes it to gun angle 4..$34. The ROM calls it from **3** places (`$409A`, `$40A6` inside
/// `warm_init_key_loop`, and `$41A1` inside `late_entry`); ★the fused layer calls it once — from
/// `late_entry` — because `warm_init_key_loop` is not re-implemented and those two `JSR`s land pc
/// on this dispatch key instead.
pub(crate) const READ_PADDLE_ENTRY: u16 = 0x4212;
/// `$4266` — `self_destruct`. Table row `| `$4266` | `$427A` | protection | `self_destruct` |
/// `span` row: the copy-protection failure path overwrites the program with `$00` and loops.
/// Label `self_destruct:`, header `── $4266  self_destruct  [protection] ──`. The ROM calls it
/// from **1** place (`$42A2`, inside `do_updates`' every-256th-frame hole check); the fused layer
/// calls it exactly once, on `do_updates`' failure branch. ★No dispatch arm carries it: the span
/// row books a `JSR`-only entry, so it sits in the callee table and not in the key table.
pub(crate) const SELF_DESTRUCT_ENTRY: u16 = 0x4266;
/// `$427A` — `do_updates`. Table row `| `$427A` | `$42BB` | input | `do_updates` |`, label
/// `do_updates:`, header `── $427A  do_updates  [input] ──`. ★Per-frame update fan-out plus the
/// copy-protection hole check every 256th frame. The ROM calls it from **1** place (`$4151`,
/// inside `late_entry`); the fused layer calls it exactly once, from `late_entry`.
pub(crate) const DO_UPDATES_ENTRY: u16 = 0x427A;
/// `$42BC` — `erase_and_start`. Table row `| `$42BC` | `$42D5` | init | `erase_and_start` |`
/// (the table books it a second time as a `boot`/`span` row), label `erase_and_start:`, header
/// `── $42BC  erase_and_start  [boot] ──`. ★Startup stub: clears `$1D00`-`$1FFF`, then jumps to
/// `cold_init` at `$4000`. ★Reached by the boot `JMP $42BC` at `$1DB2` and by **no** `JSR` row at
/// all — a dispatch-only entry with zero ROM call rows, and why it sits in the key table and not
/// in the callee table.
pub(crate) const ERASE_AND_START_ENTRY: u16 = 0x42BC;
/// `$441C` — `try_drop_para`. Table row `| `$441C` | `$454D` | para | `try_drop_para` |`, label
/// `try_drop_para:`, header `── $441C  try_drop_para  [para] ──`. ★Scans fliers/lanes and decides
/// whether to spawn a paratrooper this frame. The ROM calls it from **1** place (`$414B`, inside
/// `late_entry`); the fused layer calls it exactly once, from `late_entry`.
pub(crate) const TRY_DROP_PARA_ENTRY: u16 = 0x441C;
/// `$454D` — `drop_para`. Table row `| `$454D` | `$4571` | para | `drop_para` |`, label
/// `drop_para:`, header `── $454D  drop_para  [para] ──`. ★Allocates a para slot at the chosen
/// ground column. The ROM calls it from **1** place (`$453C`, the tail of `try_drop_para`); the
/// fused layer calls it exactly once, from `try_drop_slot`.
pub(crate) const DROP_PARA_ENTRY: u16 = 0x454D;
/// `$4ABE` — `update_paras`. Table row `| `$4ABE` | `$4BC3` | para | `update_paras` |`, label
/// `update_paras:`, header `── $4ABE  update_paras  [para] ──`. ★Advances parachutes, handles
/// landing/collateral, erases old sprites. The ROM calls it from **1** place (`$4132`, inside
/// `late_entry`); the fused layer calls it exactly once, from `late_entry`.
pub(crate) const UPDATE_PARAS_ENTRY: u16 = 0x4ABE;
/// `$4CE6` — `check_fall_hit`. Table row `| `$4CE6` | `$4D36` | para | `check_fall_hit` |`, label
/// `check_fall_hit:`, header `── $4CE6  check_fall_hit  [para] ──`. ★Collision test for a falling
/// para against the gun/ground. The ROM calls it from **4** places (`$4C9C`, `$4CB2`, `$4CC8`,
/// `$4CDE` — the four unrolled quadrant gates of `draw_para_body`); ★the fused layer spells the
/// call once, inside the four-iteration loop of `draw_para_body_check`, whose `RET` table
/// `[0x4C9F, 0x4CB5, 0x4CCB, 0x4CE1]` is the four `DrawParaBody_NoColl` landings.
pub(crate) const CHECK_FALL_HIT_ENTRY: u16 = 0x4CE6;
/// `$52EE` — `update_shrapnel`. Table row `| `$52EE` | `$5420` | shrapnel | `update_shrapnel` |`,
/// label `update_shrapnel:`, header `── $52EE  update_shrapnel  [shrapnel] ──`. ★Moves/erases
/// shrapnel, tests ground and entity collisions. The ROM calls it from **1** place (`$4283`,
/// inside `do_updates`); the fused layer calls it exactly once, from `do_updates`.
pub(crate) const UPDATE_SHRAPNEL_ENTRY: u16 = 0x52EE;
/// `$58F8` — `check_sabotage`. Table row `| `$58F8` | `$5A6B` | sabotage | `check_sabotage` |`,
/// label `check_sabotage:`, header `── $58F8  check_sabotage  [sabotage] ──`. ★Detects breached
/// ground and walks a saboteur toward the gun. The ROM calls it from **1** place (`$412F`, inside
/// `late_entry`); the fused layer calls it exactly once, from `late_entry`.
pub(crate) const CHECK_SABOTAGE_ENTRY: u16 = 0x58F8;
/// `$5CEC` — `init_game`. Table row `| `$5CEC` | `$5DE9` | init | `init_game` |`, label
/// `init_game:`, header `── $5CEC  init_game  [init] ──`. ★Clears entities, ground, playfield and
/// draws the initial score. The ROM calls it from **1** place (`$405C`, inside
/// `warm_init_key_loop`); ★that loop is not re-implemented, so the fused layer never calls it —
/// the generated stream's `JSR` lands pc on this dispatch key. Dispatch-only, like
/// [`DELAY_41K_ENTRY`].
pub(crate) const INIT_GAME_ENTRY: u16 = 0x5CEC;
/// `$5DEA` — `fire_shell`. Table row `| `$5DEA` | `$5E83` | shells | `fire_shell` |`, label
/// `fire_shell:`, header `── $5DEA  fire_shell  [shells] ──`. ★Allocates a shell, sets velocity
/// from gun angle, draws muzzle. The ROM calls it from **2** places (`$419E`, inside `late_entry`,
/// and `$4258`, inside `check_button`); the fused layer calls it exactly twice — once from
/// `late_entry`, and once from `check_button`, ★whose copy 【P279a】 lifted out of a hand-inlined
/// bus sequence into the same named call the machine's own rows ask for.
pub(crate) const FIRE_SHELL_ENTRY: u16 = 0x5DEA;
/// `$5EAC` — `update_shells`. Table row `| `$5EAC` | `$5FCF` | shells | `update_shells` |`, label
/// `update_shells:`, header `── $5EAC  update_shells  [shells] ──`. ★Moves shells, tests
/// para/bomb/flier collisions, erases old pixels. The ROM calls it from **1** place (`$413B`,
/// inside `late_entry`); the fused layer calls it exactly once, from `late_entry`.
pub(crate) const UPDATE_SHELLS_ENTRY: u16 = 0x5EAC;
/// `$619A` — `try_create_flier`. Table row `| `$619A` | `$6277` | flier | `try_create_flier` |`,
/// label `try_create_flier:`, header `── $619A  try_create_flier  [flier] ──`. ★Spawns a
/// helicopter/bomber in a free flier slot. The ROM calls it from **1** place (`$4169`, inside
/// `late_entry`); the fused layer calls it exactly once, from `late_entry`.
pub(crate) const TRY_CREATE_FLIER_ENTRY: u16 = 0x619A;
/// `$628A` — `update_fliers`. Table row `| `$628A` | `$6368` | flier | `update_fliers` |`, label
/// `update_fliers:`, header `── $628A  update_fliers  [flier] ──`. ★Moves fliers, updates bomber
/// counters, emits heli sound. The ROM calls it from **1** place (`$427A`, the first instruction
/// of `do_updates`); the fused layer calls it exactly once, from `do_updates`.
pub(crate) const UPDATE_FLIERS_ENTRY: u16 = 0x628A;
