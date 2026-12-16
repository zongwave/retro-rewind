//! Machine-independent model of the turret input ports — the keyboard scan
//! (`$416C`–`$419E`), the paddle movement detection (`$41A1`–`$41BA`) and
//! the paddle normalization (`$4212`–`$423E`) that drive the desired gun
//! angle (`$42E1`).
//!
//! The hardware side stays with the backend: the soft switches (`$C000`
//! KBD, `$C064`/`$C065` the paddle counters, `$C070` PTRIG) are polled by
//! the compatibility backend or a front end, and the domain consumes the
//! raw readings through [`GunInput`]. What the domain models is everything
//! the machine's input section does with those readings: the key strobe
//! dispatch with its `$34`/`$04` clamps, the paddle normalization, the
//! movement threshold and the paddle-number flip.
//!
//! 【P175a】the `$C000` **latch itself** moved in as [`KeyLatch`]. It is not the
//! same claim as the dispatch: the dispatch says what the frame does with a byte
//! it is handed, the latch says what the byte *is* — and until now only an
//! emulator's bus knew that, so a caller without a board had no way to say "the
//! hand pressed", only a way to report what a board had already latched.
//!
//! The machine runs this section every frame — after the flier-create gate
//! (`$415F`) and immediately before the turret rotation step (`$41CA`) —
//! and the tick places [`turret_input_step`] in exactly that position.
//!
//! The fire branch is migrated as [`fire_shell_step`]
//! (crate::updates::fire_shell_step): a strobed key that is neither `$C4`
//! (left) nor `$C6` (right) makes the machine `JSR $5DEA` (fire_shell),
//! which writes shell records, the RNG and the score. The step reports
//! the request through its return value; the tick runs the routine on
//! each request.
//!
//! The paddle fire button joins the module as [`check_button_step`] — the
//! `$423F` debounce the machine runs up to three times per frame (the
//! `$4135` group call, the `do_updates` call and the `$415C` call) — with
//! the same report pattern for its fire request — the tick runs
//! [`fire_shell_step`](crate::updates::fire_shell_step) on each. Note that
//! check_button only runs while `$42DF` is set, and nothing but a paddle
//! big move or a warm init ever writes that latch.

/// The raw input readings of one machine frame.
///
/// `keyboard` is the byte the machine reads from `$C000` (KBD): bit 7 set
/// means a key is strobed and bits 0-6 carry its ASCII code; bit 7 clear
/// is the machine's "no key" case (`BPL` at `$416F`) and the low bits are
/// ignored then, exactly like the hardware.
///
/// `paddle_count` is the value the `$C064`/`$C065` busy-wait loop leaves in
/// Y when it exits (the count the backend observes after triggering the
/// paddle through `$C070`), capped at `$FF` when the count wraps. Since
/// 【P144a】 the loop's timing is modelled too: [`read_paddle_count_in_window`]
/// turns a paddle *position*'s one-shot window into that count, and
/// [`read_paddle_value`] consumes the count the way `$4225` does.
///
/// `paddle_buttons` carries the `$C061`/`$C062` button states (bit 7 set =
/// pressed); [`check_button_step`] reads the entry the selected paddle
/// number (`$42DE`) indexes, exactly like the machine's `LDA $C061,X`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GunInput {
    /// The `$C000` byte (bit 7 = strobe).
    pub keyboard: u8,
    /// The paddle counter count (0..=$FF).
    pub paddle_count: u8,
    /// The `$C061`/`$C062` button states, indexed by paddle number.
    pub paddle_buttons: [bool; 2],
}

/// `$4225`–`$423E`: the normalization half of read_paddle (`$4212`) — turn
/// the raw paddle counter count into a gun angle.
///
/// The machine shifts the count right twice (`Y >> 2`), subtracts 8 and
/// clamps the result into `[0, $30]` (the `$74` scratch), then returns
/// `$30 - $74 + 3 + C` — the carry from the subtraction is always set (the
/// value never exceeds `$30`), so the reading is `$34 - $74`. The reading
/// therefore spans `4..=$34`, the gun-angle range, with the count extremes
/// mapping onto it: `0` → `$34`, `$FF` → `$04`.
///
/// 【P137a】compared with the board at counts that are not `0` for the first time: with
/// the ports moved on the opening restart, the byte this returns for the second call's
/// count is the byte the 6502's own shift/subtract/clamp chain left in `A` at `$40DD`
/// (counts 25, 75, 150, 225, 255 — both clamps and the dead band under `$24` counts,
/// which still reads `$34`). Before that this function had only ever been checked at a
/// count of `0`, where every clamp is invisible.
pub fn read_paddle_value(count: u8) -> u8 {
    // `$4226-$4227`: two logical shifts right.
    let shifted = count >> PADDLE_COUNT_SHIFT;
    // `$4228-$422D`: subtract 8, clamp at zero when the subtraction borrows.
    let lowered = shifted.saturating_sub(PADDLE_NORMALIZE_DROP);
    // `$422F-$4233`: clamp at $30.
    let normalized = lowered.min(PADDLE_NORMALIZE_CEILING);
    // `$4237-$423C`: $30 - normalized + 3 + carry(1).
    PADDLE_READING_TOP - normalized
}

/// `$4226-$4227`: how far [`read_paddle_value`] shifts the raw count before it normalizes it
/// (two `ASLA`-free logical right shifts, so four counts share one answer).
pub const PADDLE_COUNT_SHIFT: u32 = 2;

/// `$4228-$422D`: how much the normalization drops the shifted count. The subtraction is
/// `SBC #$08` with the carry already set, so a count below the drop saturates to `0` and the
/// reading stays at the top of the gun range.
pub const PADDLE_NORMALIZE_DROP: u8 = 8;

/// `$422F-$4233`: the ceiling the lowered count is clamped to, and therefore the lowest
/// reading the chain can produce is [`PADDLE_READING_TOP`] minus this.
pub const PADDLE_NORMALIZE_CEILING: u8 = 0x30;

/// The top of the reading [`read_paddle_value`] returns: `$30 - 0 + 3 + carry(1)` = `$34`,
/// which is the same byte as [`crate::player_policy::GUN_ANGLE_MAX`] — the paddle's top reading
/// and the fan's rightmost aimable angle are the one number, and this is where the two modules
/// meet.
pub const PADDLE_READING_TOP: u8 = 0x34;

/// The middle of the four counts that share one answer, which is the count the rides drive:
/// [`PADDLE_COUNT_SHIFT`] throws away two bits, so every answer comes from a band of four
/// adjacent counts and asking for the middle of the band is what survives a change of
/// calibration on either side.
pub const PADDLE_COUNT_BAND_MID: u16 = 2;

/// 【P162a】The inverse of [`read_paddle_value`]: a count whose normalization answers `angle`.
///
/// The chain is many-to-one by construction — [`PADDLE_COUNT_SHIFT`] discards two bits and
/// [`PADDLE_NORMALIZE_CEILING`] folds everything at or above it — so this returns a
/// **representative**, the middle count of the band
/// (`(normalized + drop) << shift + [`PADDLE_COUNT_BAND_MID`]`), and the witness below pins
/// that feeding it back through [`read_paddle_value`] returns the angle for every reachable
/// angle, which is the round trip `sabotage-semantic`'s rides have been driving since 【P152a】
/// with the arithmetic written out inline.
///
/// `None` above [`PADDLE_READING_TOP`]: no count can answer an angle past the top of the fan.
/// An ask **below** the floor is answered rather than refused, because that ask is real —
/// `explode_gun` parks the destroyed gun at `0` for its 99-frame countdown — and the clamp at
/// [`PADDLE_NORMALIZE_CEILING`] means the honest answer is the floor's own count: the reading
/// is `$04` whichever count of the folded band the hand holds.
pub fn paddle_count_for_angle(angle: u8) -> Option<u8> {
    if angle > PADDLE_READING_TOP {
        return None;
    }
    let normalized = (PADDLE_READING_TOP - angle).min(PADDLE_NORMALIZE_CEILING);
    let shifted = u16::from(normalized) + u16::from(PADDLE_NORMALIZE_DROP);
    u8::try_from((shifted << PADDLE_COUNT_SHIFT) + PADDLE_COUNT_BAND_MID).ok()
}

/// The middle of the window band that makes the poll loop stop on exactly `count`:
/// [`read_paddle_count_in_window`] divides by [`PADDLE_POLL_LOOP_ACCESS`], so the window band
/// `11c .. 11(c+1)` answers `c`, and this picks the middle of it for the same reason
/// [`PADDLE_COUNT_BAND_MID`] does.
pub const PADDLE_WINDOW_BAND_MID: u32 = 5;

/// 【P162a】The one-shot window (in bus accesses) whose poll count is exactly `count`. With
/// `apple2-machine`'s bus that window is `position × PADDLE_SCALE`, so a front end completes
/// `angle → count → window → port position` with nothing but this module and one divide.
pub fn paddle_window_for_count(count: u8) -> u32 {
    u32::from(count) * PADDLE_POLL_LOOP_ACCESS + PADDLE_WINDOW_BAND_MID
}

/// Bus accesses one pass of the game's paddle poll loop at `$4220-$4224` costs: `LDA $C064,X`
/// (4), `BPL` with the branch not taken (2), `INY` (2), `BNE` back to `$4220` (3).
///
/// This is the ROM's own shape, not a calibration: it is why the ledger's measured
/// "≈250 counts per unit of paddle travel" is exactly `2756 / 11`.
pub const PADDLE_POLL_LOOP_ACCESS: u32 = 11;

/// The count the busy-wait can never leave.
///
/// At full travel the line stays high for 2,756 accesses, which is only 250 spins, so the
/// ceiling is reached at `255 * 11 / 2756 ≈ 1.018` of full travel — a position the bus model
/// accepts (`set_paddle` is not clamped, and P137a rode 1.60). **On a real 6502 the `INY`
/// would wrap the count to 0 instead**; this saturating form is what this emulator's
/// busy-wait leaves in Y when it breaks out on overflow, and it has not been compared with
/// hardware.
pub const PADDLE_COUNT_CEILING: u8 = 0xff;

/// `$4212`–`$4224`: the **timing** half of read_paddle — turn the one-shot window into the
/// count the poll loop leaves in Y, which is what [`read_paddle_value`] consumes.
///
/// `$C070` (PTRIG) re-arms the paddle one-shots; `$C064,X` then answers with bit 7 set until
/// the timer for paddle `X` runs out while the loop at `$4220` counts the polls. The argument
/// is that timeout in **bus accesses** — `apple2-machine`'s bus holds the line high while
/// `accesses - trigger < position × PADDLE_SCALE`, with `PADDLE_SCALE = 2756` at full travel —
/// so a caller that knows where the paddle is can complete the whole chain
/// `position → window → count → angle` without a machine to read the answer from.
///
/// 【P144a】Calibrated against the board: every port position in
/// `sabotage-semantic`'s `domain_paddle_band_tests` (where the count is *measured* by stopping
/// the 6502 at `$4225`) reproduces under this one integer division, and the same batch rode a
/// twenty-frame band on derived counts alone — fused layer on, nothing read off the CPU — with
/// `diff_fields` empty and the page byte-identical on every frame. The pairs pinned in the
/// tests below are that measurement, reduced to `(window, count)`.
pub fn read_paddle_count_in_window(window_access: u32) -> u8 {
    // `$4220-$4224` spins until bit 7 clears: whole polls only, so the remainder of the
    // window is the last partial iteration the loop never charges itself for.
    let spins = window_access / PADDLE_POLL_LOOP_ACCESS;
    spins.min(u32::from(PADDLE_COUNT_CEILING)) as u8
}

/// Bus accesses the paddle one-shot holds `$C064,X` high for at **full** trimpot travel.
///
/// The forward half of the chain [`paddle_window_for_count`] only walks backwards: the bus keeps
/// bit 7 set while `accesses - trigger < position × 2756`, so a *position* — the one number a
/// mouse, a touch drag or an analog stick actually owns — becomes a window by one multiply, and
/// [`read_paddle_count_in_window`] turns that into the count the poll loop leaves in `Y`. Until
/// this constant existed the domain could walk the chain only from a count to a port (which is
/// what 【P144a】's rides used, to hand the **board** a port), so a caller with no emulator still
/// had to import the emulator's `PADDLE_SCALE` to go the other way. It is the same number
/// `apple2-machine`'s bus holds, and `domain_host_position_tests` asserts the two crates agree —
/// the domain's copy cannot drift unnoticed.
pub const PADDLE_FULL_TRAVEL_WINDOW_ACCESS: f64 = 2756.0;

/// 【P184a】The count the poll loop at `$4220` leaves in `Y` for a trimpot sitting at `position`
/// (`0.0` = fully counter-clockwise, `1.0` = full travel).
///
/// A position past full travel is legal — hosts are not clamped, and 【P137a】 rode `1.60` — and
/// saturates through [`PADDLE_COUNT_CEILING`] the way the bus's busy-wait does; a negative one
/// answers `0`. Rounding is the bus's: the window is `floor(position × 2756)` and the poll loop
/// charges whole passes only, so the low `PADDLE_POLL_LOOP_ACCESS` accesses of a window are free.
pub fn paddle_count_for_position(position: f64) -> u8 {
    let window = (position * PADDLE_FULL_TRAVEL_WINDOW_ACCESS)
        .floor()
        .max(0.0) as u32;
    read_paddle_count_in_window(window)
}

/// The two calibration readings a pair of trimpots produces: the `[u8; 2]` that
/// [`Game::restart_from_press_by_hand`] and [`Game::opening_from_press_by_hand`] ask for, indexed
/// the way a host holds them — `[port 0, port 1]`.
///
/// Which of the two the *frame* then reads is not the host's business: [`Game::tick_positions`]
/// answers that from the session's own `$42DE`, and 【P139a】 is the reason it has to be the
/// session that answers (the index alternates while the movement gate is unarmed, so a host that
/// guessed would feed the wrong port's count every other frame).
pub fn paddle_counts_for_positions(position: [f64; 2]) -> [u8; 2] {
    [
        paddle_count_for_position(position[0]),
        paddle_count_for_position(position[1]),
    ]
}

/// The state the turret input ports own: the desired angle the keyboard and
/// the paddle both drive, plus the three paddle bytes the movement
/// detection reads and writes.
///
/// `paddle_num` (`$42DE`) indexes `paddle_prev` (`$42DC`/`$42DD`) exactly
/// like the machine's `SBC $42DC,X`. The machine invariant is that `$42DE`
/// only ever holds 0 or 1 — warm init writes `$00` then increments to
/// `$01`, and the small-move flip is an `EOR #$01` — so the index is in
/// bounds for every reachable state; an out-of-range seed is a contract
/// violation and traps on the bounds check.
pub struct TurretInputWorld<'a> {
    /// `$42E1` — the desired gun angle (the turret step's target).
    pub desired_gun_angle: &'a mut u8,
    /// `$42DC`/`$42DD` — the last paddle reading per paddle, indexed by
    /// `paddle_num`.
    pub paddle_prev: &'a mut [u8; 2],
    /// `$42DE` — the selected paddle number (0 or 1).
    pub paddle_num: &'a mut u8,
    /// `$42DF` — the paddle sel flag: the "the paddle has driven the gun at
    /// least once" latch. A big move sets it; nothing clears it but a warm
    /// init; it gates the paddle-number flip and whether the fire button
    /// is live at all ([`check_button_step`]).
    pub paddle_sel_flag: &'a mut u8,
}

/// `$416C`–`$41BA`: the turret input ports — the keyboard scan and the
/// paddle movement detection the machine runs between the flier-create
/// gate and the turret rotation step of every frame.
///
/// The keyboard section runs first: a strobed `$C4` raises the desired
/// angle by six (clamped at `$34`), a strobed `$C6` lowers it by six
/// (clamped at `$04`), and any other strobed key requests a shell — the
/// request runs [`fire_shell_step`](crate::updates::fire_shell_step). The
/// arithmetic is the machine's 8-bit
/// `ADC`/`SBC` — wrapping, so a desired angle seeded outside the
/// `4..=$34` play range wraps exactly like the hardware would (unreachable
/// in normal play, pinned by the unit tests anyway).
///
/// The paddle section runs unconditionally after it: the normalized
/// reading ([`read_paddle_value`]) is compared against the selected
/// paddle's previous reading; a difference of 2..=$FE (a real move — 0, 1
/// and the backwards one-step `$FF` are the small cases) latches the
/// reading as the new previous value, drives the desired angle to it and
/// sets the sel flag. A small move flips the paddle number instead — but
/// only while the sel flag is clear.
///
/// Returns whether a strobed key requested a shell (a key that is neither
/// `$C4` nor `$C6` with bit 7 set).
pub fn turret_input_step(world: &mut TurretInputWorld<'_>, input: GunInput) -> bool {
    // `$416C-$419E`: the keyboard scan. The strobe bit is the machine's
    // `BPL` test — a byte without bit 7 is "no key", however the low bits
    // look.
    let mut fire_requested = false;
    if input.keyboard & KEY_STROBE_BIT != 0 {
        match input.keyboard {
            // `$4176-$4185`: left — +6 (the `ADC #$05` rides the carry the
            // equal `CMP #$C4` set), clamped at $34.
            0xC4 => {
                let raised = world.desired_gun_angle.wrapping_add(6);
                *world.desired_gun_angle = if raised >= 0x35 { 0x34 } else { raised };
            }
            // `$4187-$4196`: right — −6 (the `SBC #$06` rides the carry
            // the equal `CMP #$C6` set), clamped at $04 — a borrow (result
            // ≥ $80) counts as "below the floor" too.
            0xC6 => {
                let lowered = world.desired_gun_angle.wrapping_sub(6);
                // `$4190` BMI: the subtraction borrowed (result ≥ $80) —
                // the floor. `$4192-$4194` CMP #$04/BCS keeps $04..=$7F;
                // the fall-through (`$4196`) clamps the rest.
                *world.desired_gun_angle = if lowered >= 0x80 {
                    4
                } else if lowered >= 4 {
                    lowered
                } else {
                    4
                };
            }
            // `$419E`: any other key — JSR $5DEA fire_shell (the machine's
            // fire_shell is gated on $42E8 == 0 and writes shell records,
            // the RNG and the score).
            _ => fire_requested = true,
        }
    }

    // `$41A1-$41BA`: the paddle movement detection. read_paddle (`$4212`)
    // loaded X with the paddle number; the domain indexes the previous
    // readings the same way.
    let reading = read_paddle_value(input.paddle_count);
    debug_assert!(
        *world.paddle_num < 2,
        "machine invariant: $42DE only ever holds 0 or 1"
    );
    let selected = usize::from(*world.paddle_num);
    let diff = reading.wrapping_sub(world.paddle_prev[selected]);
    if (2..=0xFE).contains(&diff) {
        // `$41B1-$41BA`: a real move — latch the reading, drive the
        // desired angle to it, set the sel flag.
        world.paddle_prev[selected] = reading;
        *world.desired_gun_angle = reading;
        *world.paddle_sel_flag = 1;
    } else if *world.paddle_sel_flag == 0 {
        // `$41BD-$41C7` (SmallMove): the sel flag gates the flip — with
        // it set (the paddle has driven the gun), the paddle number stays.
        *world.paddle_num ^= 1;
    }
    fire_requested
}

/// The state the paddle fire button debounce owns: the "the paddle has
/// driven the gun" latch that gates the routine, and the debounce counter
/// itself.
///
/// `paddle_sel_flag` (`$42DF`) is the same byte [`TurretInputWorld`]
/// writes — the turret step sets it on a big paddle move, and check_button
/// only runs while it is set; the two steps borrow it at different points
/// of the frame, never at the same one.
pub struct ButtonWorld<'a> {
    /// `$42DF` — the paddle sel flag: check_button is inert while it is
    /// clear (nothing but a big paddle move or a warm init ever writes it).
    pub paddle_sel_flag: &'a mut u8,
    /// `$42D8` — the button fire counter: a fresh press reloads `$0C`;
    /// while it is non-zero every call just decrements it (the debounce).
    pub button_fire_counter: &'a mut u8,
}

/// `$423F`–`$4260`: the paddle fire button debounce — the routine the
/// machine calls up to three times per frame (the `$4135` call inside the
/// `$4263` group, the `do_updates` call at `$427D` and the `$415C` call
/// after it).
///
/// The sequence is the machine's, byte for byte:
///
/// - `$42DF` clear → return immediately, **without touching the counter**
///   (the debounce only runs once the paddle has driven the gun).
/// - counter non-zero → decrement it (the `DEX`/`STX $42D8`) and return —
///   the debounce burn-down: at the machine's three calls per frame a
///   fresh `$0C` reload takes about four frames to empty.
/// - counter zero and the selected paddle's button (`LDA $C061,X` with
///   `X = $42DE`) not pressed (bit 7 clear, the `BPL`) → return.
/// - otherwise → request a shell (the `JSR $5DEA` fire_shell; the request
///   rides the return value and the tick runs the routine) and reload the
///   counter with `$0C`,
///   **whether or not fire_shell itself fires** (its own gate is
///   `$42E8 == 0`).
///
/// `paddle_num` is `$42DE` and `button` the `$C061`/`$C062` pair, indexed
/// exactly like the machine's `LDA $C061,X`. Returns whether the press
/// asked for a shell.
pub fn check_button_step(world: &mut ButtonWorld<'_>, paddle_num: u8, button: [bool; 2]) -> bool {
    // `$423F-$4242`: the sel flag gates everything — an inert call does
    // not burn the debounce counter.
    if *world.paddle_sel_flag == 0 {
        return false;
    }
    // `$4244-$424D`: a live counter is the debounce — burn one of its
    // ticks and return.
    if *world.button_fire_counter != 0 {
        *world.button_fire_counter = world.button_fire_counter.wrapping_sub(1);
        return false;
    }
    // `$4250-$4256`: the selected paddle's button — bit 7 clear (the
    // `BPL`) means not pressed.
    debug_assert!(
        paddle_num < 2,
        "machine invariant: $42DE only ever holds 0 or 1"
    );
    if !button[usize::from(paddle_num)] {
        return false;
    }
    // `$4258-$425D`: a fresh press — request the shell and reload the
    // debounce counter, whatever fire_shell's own gate decides.
    *world.button_fire_counter = 0x0c;
    true
}

/// The bit `$C000` carries the strobe in — and the bit `STX $C010` clears.
///
/// Named because the two halves of a `$C000` reading are two different claims:
/// this bit is "a hand pressed since the program last looked", the other seven
/// are "and this was the key". Only the first one is ever cleared.
pub const KEY_STROBE_BIT: u8 = 0x80;

/// The seven bits of a `$C000` reading that carry the key's ASCII code. No clear
/// touches them: `$C010` erases the strobe and leaves the code, which is why the
/// board answers `$20` on the frame after it answered `$A0`.
pub const KEY_CODE_BITS: u8 = 0x7f;

/// The `$C000` key latch — two facts, of which the program destroys exactly one.
/// 【P175a】
///
/// * the **code** of the last key pressed, seven bits, which nothing in the game
///   ever clears: a frame later the same key is still readable, `$20` where the
///   press read `$A0`, `$44` where it read `$C4`;
/// * the **strobe** in [`KEY_STROBE_BIT`], which the hand sets and only the
///   *program* resets — the frame body's `STX $C010` at `$4173`, reached only on
///   the branch `BPL $41A1` did not take, and the key loop's pair at
///   `$4041`/`$404B`.
///
/// Two consequences the board was made to state rather than imply
/// (`sabotage-semantic`'s `domain_device_ride_tests::one_key_press_strobes_exactly_one_frame`):
/// a press is **one frame's event, never a frame's state** — the same key held for
/// four frames offers bit 7 on one of them and buys one gun step — and **releasing
/// is not a reading**, because nothing ever distinguishes a released key from a
/// held one once the strobe is gone. That is why this type has a `press` and no
/// `release`.
///
/// It is deliberately **not** [`crate::DomainSnapshot`] state. The snapshot is what
/// the program's own RAM holds at a boundary and is compared field for field
/// against the machine; the latch lives in the bus, outside the 48 KiB, and the
/// frame that dies proves the difference (the code is still `$20` at `KEYLOOP`
/// while `restart_pending` is raised in the snapshot and cleared in the latch).
/// It lives on [`crate::Game`] instead, which is where a session's non-RAM state
/// belongs — and that placement is the whole of what P175a buys: until now only an
/// emulator's bus could say which frame the hand pressed on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyLatch {
    /// The seven-bit code of the last press, kept across every clear.
    code: u8,
    /// Bit 7: set by [`KeyLatch::press`], cleared by [`KeyLatch::clear_strobe`].
    strobed: bool,
}

impl KeyLatch {
    /// The latch a board that has never seen a key answers with: `$00`, strobe
    /// clear. Equal to [`Default::default`], named because the rides talk about a
    /// resting keyboard the way they talk about a resting paddle.
    #[must_use]
    pub const fn at_rest() -> Self {
        Self {
            code: 0,
            strobed: false,
        }
    }

    /// A hand presses `ascii`. The high bit belongs to the hardware, not to the
    /// caller, so it is masked off here and re-appears in [`KeyLatch::reading`].
    ///
    /// Pressing a key whose code is already latched **re-arms the strobe**, and
    /// that is the only way a held key keeps buying anything: a front end that
    /// wants fire every frame has to press every frame, because the board's own
    /// `$4173` clears the strobe out from under it.
    pub fn press(&mut self, ascii: u8) {
        self.code = ascii & KEY_CODE_BITS;
        self.strobed = true;
    }

    /// The byte the next `LDA $C000` reads.
    #[must_use]
    pub const fn reading(&self) -> u8 {
        if self.strobed {
            self.code | KEY_STROBE_BIT
        } else {
            self.code
        }
    }

    /// `STX $C010` — the program's clear, reached from three sites and never from
    /// the hand. Idempotent, which is what lets one call cover a frame that clears
    /// twice (the frame body at `$4173`, then warm init at `$4041`).
    pub fn clear_strobe(&mut self) {
        self.strobed = false;
    }

    /// Whether this latch still owes the program a key.
    #[must_use]
    pub const fn is_strobed(&self) -> bool {
        self.strobed
    }

    /// The last code latched, without the strobe — the half `$C010` never touches.
    #[must_use]
    pub const fn code(&self) -> u8 {
        self.code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 【P184a】The forward chain, pinned on the pairs every ride in `sabotage-semantic` has been
    /// parking its ports at: `position → window → count`. These are the positions
    /// 【P142a】/【P147a】 chose, and the counts are the ones the corpus quotes (`$42DC/$42DD`
    /// latches of `75`/`150`/`25`/`200`), so this is the domain reproducing a *measured* column
    /// rather than a round trip of its own arithmetic.
    #[test]
    fn trimpot_positions_answer_the_counts_the_rides_quote() {
        let cases: [(f64, u8); 6] = [
            (0.00, 0),
            (0.30, 75),
            (0.60, 150),
            (0.10, 25),
            (0.80, 200),
            (1.00, 250),
        ];
        for (position, count) in cases {
            assert_eq!(
                paddle_count_for_position(position),
                count,
                "a trimpot at {position} must answer the count the corpus quotes"
            );
            assert_eq!(
                paddle_count_for_position(position),
                read_paddle_count_in_window(
                    (position * PADDLE_FULL_TRAVEL_WINDOW_ACCESS).floor() as u32
                ),
                "the forward chain must be the same divide the window half uses"
            );
        }
    }

    /// Past full travel the bus's busy-wait keeps spinning, so the count saturates at
    /// [`PADDLE_COUNT_CEILING`] instead of wrapping the way a real 6502's `INY` would — the
    /// caveat [`PADDLE_COUNT_CEILING`] carries, now reachable from a position.
    #[test]
    fn a_trimpot_past_full_travel_saturates_rather_than_wraps() {
        assert_eq!(paddle_count_for_position(2.0), PADDLE_COUNT_CEILING);
        assert_eq!(paddle_count_for_position(1.60), PADDLE_COUNT_CEILING);
        // The doc's "≈ 1.018 of full travel" is the edge: one step below still spins 253 times,
        // one step above is already past what `INY` can hold here.
        assert_eq!(paddle_count_for_position(1.01), 253);
        assert_eq!(paddle_count_for_position(1.02), PADDLE_COUNT_CEILING);
        assert_eq!(paddle_count_for_position(-0.5), 0);
        assert_eq!(paddle_counts_for_positions([0.0, 0.60]), [0, 150]);
    }

    /// Apply the step to a board; returns the fire request.
    fn step(
        desired: &mut u8,
        prev: &mut [u8; 2],
        num: &mut u8,
        sel: &mut u8,
        input: GunInput,
    ) -> bool {
        turret_input_step(
            &mut TurretInputWorld {
                desired_gun_angle: desired,
                paddle_prev: prev,
                paddle_num: num,
                paddle_sel_flag: sel,
            },
            input,
        )
    }

    // ---- paddle_count_for_angle / paddle_window_for_count (P162a) ----

    #[test]
    fn every_aimable_angle_has_a_count_that_answers_it() {
        for angle in crate::player_policy::aimable_angles() {
            let count = paddle_count_for_angle(angle).expect("an aimable angle is answerable");
            assert_eq!(read_paddle_value(count), angle, "count for angle {angle}");
        }
        // The representative is the middle count of the four that share the answer, which is
        // the number sabotage-semantic has driven since P152a with this arithmetic inline.
        assert_eq!(paddle_count_for_angle(PADDLE_READING_TOP), Some(34));
        assert_eq!(paddle_count_for_angle(4), Some(226));
    }

    #[test]
    fn the_destroyed_guns_angle_is_answered_with_the_floors_count() {
        // `explode_gun` parks $42EA at 0 for its countdown. The $30 clamp folds that ask onto
        // the floor's ask, so the honest answer is the floor's own count and the reading is
        // $04 whichever count of the folded band the hand holds.
        let asked = paddle_count_for_angle(0).expect("the destroyed gun is a real ask");
        assert_eq!(
            read_paddle_value(asked),
            crate::player_policy::GUN_ANGLE_MIN
        );
        assert_eq!(
            asked,
            paddle_count_for_angle(crate::player_policy::GUN_ANGLE_MIN)
                .expect("the floor of the range is answerable"),
            "the destroyed gun stopped folding onto the floor"
        );
        // Above the fan there is nothing to answer.
        assert_eq!(paddle_count_for_angle(PADDLE_READING_TOP + 1), None);
    }

    #[test]
    fn every_count_lands_in_the_window_built_from_it() {
        for count in 0..=PADDLE_COUNT_CEILING {
            let window = paddle_window_for_count(count);
            assert_eq!(
                read_paddle_count_in_window(window),
                count,
                "the window for count {count} answered something else"
            );
        }
        // The whole band works, not just its middle: `11c .. 11(c+1)` all answer `c`.
        for count in [1u8, 34, 128, 226, 255] {
            let base = u32::from(count) * PADDLE_POLL_LOOP_ACCESS;
            assert_eq!(read_paddle_count_in_window(base), count);
            assert_eq!(
                read_paddle_count_in_window(base + PADDLE_POLL_LOOP_ACCESS - 1),
                count
            );
        }
    }

    // ---- read_paddle_value ----

    #[test]
    fn the_zero_count_normalizes_to_the_max_angle() {
        assert_eq!(read_paddle_value(0), 0x34);
    }

    #[test]
    fn the_count_below_eight_still_normalizes_to_the_max_angle() {
        // Y >> 2 = 7 at count 31: the subtraction borrows and the zero
        // clamp takes over.
        assert_eq!(read_paddle_value(31), 0x34);
        assert_eq!(read_paddle_value(32), 0x34);
    }

    #[test]
    fn the_mid_range_counts_step_one_for_one() {
        // count 36: 36 >> 2 = 9, 9 - 8 = 1 → $34 - 1.
        assert_eq!(read_paddle_value(36), 0x33);
        // count 200: 200 >> 2 = 50, 50 - 8 = 42 ($2A) → $34 - $2A.
        assert_eq!(read_paddle_value(200), 0x0a);
    }

    #[test]
    fn the_value_just_under_the_clamp_maps_to_five() {
        // count 220: 55 - 8 = 47 ($2F) < $31 → kept → $34 - $2F = $05.
        assert_eq!(read_paddle_value(220), 0x05);
    }

    #[test]
    fn the_upper_clamp_takes_over_at_the_threshold() {
        // count 224: 56 - 8 = 48 ($30) → the clamp keeps $30 → $04.
        assert_eq!(read_paddle_value(224), 0x04);
        // count 228: 57 - 8 = 49 ($31) → the CMP #$31 clamp → $30 → $04.
        assert_eq!(read_paddle_value(228), 0x04);
        // count $FF: 63 - 8 = 55 → clamped → $04.
        assert_eq!(read_paddle_value(0xff), 0x04);
    }

    // ---- read_paddle_count_in_window ----

    /// The twelve windows the board has actually offered across P137a-P143a, measured by
    /// stopping the 6502 at `$4225` and reading Y. Reducing those rides to `(window, count)`
    /// pairs is what 【P144a】 derives instead of measuring.
    #[test]
    fn every_window_the_board_offered_divides_into_the_count_it_left() {
        const WITNESSED: [(u32, u8); 12] = [
            (0, 0),      // port parked at 0.00
            (275, 25),   // 0.10
            (496, 45),   // 0.18
            (578, 52),   // 0.21
            (620, 56),   // 0.225
            (716, 65),   // 0.26
            (826, 75),   // 0.30 — P142a's reload tail read this one
            (1102, 100), // 0.40
            (1653, 150), // 0.60
            (2204, 200), // 0.80
            (2480, 225), // 0.90
            (4409, 255), // 1.60 — past the ceiling, see below
        ];
        for (window, count) in WITNESSED {
            assert_eq!(
                read_paddle_count_in_window(window),
                count,
                "window {window} accesses"
            );
        }
    }

    #[test]
    fn the_window_to_angle_chain_closes_without_the_machine() {
        // The point of the split: a front end that knows where the paddle is never needs a
        // CPU to find out what angle the frame will see. Window 1653 is the one P141a/P143a
        // rode as port 0.60; the angle below is the byte those bands pinned.
        assert_eq!(read_paddle_count_in_window(1653), 150);
        assert_eq!(read_paddle_value(read_paddle_count_in_window(1653)), 0x17);
        // P142a: the reload tail's second reading, window 826 -> 75 -> $2A.
        assert_eq!(read_paddle_value(read_paddle_count_in_window(826)), 0x2a);
        // P143a's over-travelled port: the count ceiling bites, the angle is the clamp.
        assert_eq!(read_paddle_count_in_window(4409), PADDLE_COUNT_CEILING);
        assert_eq!(read_paddle_count_in_window(4409 + 11), PADDLE_COUNT_CEILING);
        assert_eq!(read_paddle_value(read_paddle_count_in_window(4409)), 0x04);
        // A window shorter than one poll leaves the loop before it ever spins.
        assert_eq!(read_paddle_count_in_window(PADDLE_POLL_LOOP_ACCESS - 1), 0);
        assert_eq!(read_paddle_count_in_window(PADDLE_POLL_LOOP_ACCESS), 1);
    }

    // ---- turret_input_step: the keyboard section ----

    #[test]
    fn the_left_key_raises_the_desired_angle_by_six() {
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        // sel set: the small move below must not flip the paddle number.
        let mut sel = 1;
        let fire = step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc4,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert!(!fire);
        assert_eq!(desired, 0x26);
        assert_eq!(num, 0);
    }

    #[test]
    fn the_left_key_clamps_at_the_max_angle() {
        let mut desired = 0x30;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc4,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        // $30 + 6 = $36 ≥ $35 → the clamp.
        assert_eq!(desired, 0x34);
    }

    #[test]
    fn the_left_key_wraps_like_the_eight_bit_adc() {
        // The machine's ADC wraps — a desired angle outside the play range
        // (unreachable in normal play) wraps exactly like the hardware.
        let mut desired = 0xff;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc4,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert_eq!(desired, 0x05);
    }

    #[test]
    fn the_right_key_lowers_the_desired_angle_by_six() {
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc6,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert_eq!(desired, 0x1a);
    }

    #[test]
    fn the_right_key_clamps_at_the_min_angle() {
        // $04 - 6 borrows ($FE ≥ $80) → the floor.
        let mut desired = 0x04;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc6,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert_eq!(desired, 0x04);
        // $09 - 6 = $03 < 4 → the floor.
        desired = 0x09;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc6,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert_eq!(desired, 0x04);
    }

    #[test]
    fn a_strobed_key_that_is_neither_aim_key_requests_a_shell() {
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        let fire = step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc1,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert!(fire);
        assert_eq!(desired, 0x20);
    }

    #[test]
    fn a_byte_without_the_strobe_bit_is_no_key() {
        // 'D' without bit 7: the machine's BPL at $416F skips the whole
        // keyboard section — the low bits are ignored.
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        let fire = step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0x44,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        assert!(!fire);
        assert_eq!(desired, 0x20);
    }

    // ---- turret_input_step: the paddle section ----

    #[test]
    fn a_big_move_latches_the_reading_and_drives_the_desired_angle() {
        let mut desired = 0x20;
        let mut prev = [0x00, 0x00];
        let mut num = 0;
        let mut sel = 0;
        let fire = step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        assert!(!fire);
        // count 0 → reading $34; diff $34 - 0 = $34 → big move.
        assert_eq!(prev, [0x34, 0x00]);
        assert_eq!(desired, 0x34);
        assert_eq!(sel, 1);
        assert_eq!(num, 0);
    }

    #[test]
    fn an_unmoved_paddle_with_the_sel_flag_clear_flips_the_paddle_number() {
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 0;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        // diff 0 → SmallMove; sel clear → the flip.
        assert_eq!(num, 1);
        assert_eq!(desired, 0x20);
        assert_eq!(sel, 0);
    }

    #[test]
    fn an_unmoved_paddle_with_the_sel_flag_set_does_not_flip() {
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        assert_eq!(num, 0);
        assert_eq!(desired, 0x20);
    }

    #[test]
    fn the_one_step_moves_count_as_small() {
        // diff 1 (prev $33): SmallMove → flip.
        let mut desired = 0x20;
        let mut prev = [0x33, 0x33];
        let mut num = 0;
        let mut sel = 0;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        assert_eq!(num, 1);
        // diff $FF (prev $35, the backwards one-step): also SmallMove.
        prev = [0x35, 0x35];
        num = 0;
        sel = 0;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        assert_eq!(num, 1);
        assert_eq!(prev, [0x35, 0x35]);
    }

    #[test]
    fn the_two_step_move_is_the_first_big_move() {
        let mut desired = 0x20;
        let mut prev = [0x32, 0x32];
        let mut num = 0;
        let mut sel = 0;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        // diff 2 → big move.
        assert_eq!(prev[0], 0x34);
        assert_eq!(desired, 0x34);
        assert_eq!(sel, 1);
    }

    #[test]
    fn the_full_count_paddle_jumps_to_the_other_extreme_as_a_big_move() {
        let mut desired = 0x20;
        let mut prev = [0x34, 0x34];
        let mut num = 0;
        let mut sel = 1;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0,
                paddle_count: 0xff,
                paddle_buttons: [false, false],
            },
        );
        // count $FF → reading $04; diff $04 - $34 = $D0 → big move.
        assert_eq!(prev[0], 0x04);
        assert_eq!(desired, 0x04);
    }

    #[test]
    fn the_paddle_number_one_indexes_the_second_previous_reading() {
        let mut desired = 0x20;
        let mut prev = [0x11, 0x34];
        let mut num = 1;
        let mut sel = 0;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput::default(),
        );
        // diff $34 - prev[1] = 0 → SmallMove → flip; prev[0] untouched.
        assert_eq!(num, 0);
        assert_eq!(prev, [0x11, 0x34]);
    }

    #[test]
    fn the_paddle_section_runs_after_the_keyboard_and_overwrites_it() {
        let mut desired = 0x20;
        let mut prev = [0x00, 0x00];
        let mut num = 0;
        let mut sel = 0;
        step(
            &mut desired,
            &mut prev,
            &mut num,
            &mut sel,
            GunInput {
                keyboard: 0xc4,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        // keyboard: $20 + 6 = $26; then the paddle big move drives $34.
        assert_eq!(desired, 0x34);
        assert_eq!(prev[0], 0x34);
        assert_eq!(sel, 1);
    }

    // ---- check_button_step ----

    /// Apply the button step; returns the fire request.
    fn button_step(sel: &mut u8, counter: &mut u8, num: u8, button: [bool; 2]) -> bool {
        check_button_step(
            &mut ButtonWorld {
                paddle_sel_flag: sel,
                button_fire_counter: counter,
            },
            num,
            button,
        )
    }

    #[test]
    fn a_clear_sel_flag_makes_the_call_inert_even_with_a_press() {
        // `$423F-$4242`: the debounce never runs until the paddle has
        // driven the gun — and an inert call does not burn the counter.
        let mut sel = 0;
        let mut counter = 0x05;
        let fire = button_step(&mut sel, &mut counter, 0, [true, false]);
        assert!(!fire);
        assert_eq!(counter, 0x05);
    }

    #[test]
    fn a_live_counter_burns_one_tick_without_firing() {
        // `$4244-$424D`: counter non-zero → DEC, no fire request.
        let mut sel = 1;
        let mut counter = 0x05;
        let fire = button_step(&mut sel, &mut counter, 0, [true, false]);
        assert!(!fire);
        assert_eq!(counter, 0x04);
    }

    #[test]
    fn a_zero_counter_with_an_unpressed_button_does_nothing() {
        // `$4250-$4256`: the `BPL` on the clear bit 7 returns before the
        // reload — counter stays at zero.
        let mut sel = 1;
        let mut counter = 0;
        let fire = button_step(&mut sel, &mut counter, 0, [false, false]);
        assert!(!fire);
        assert_eq!(counter, 0);
    }

    #[test]
    fn a_fresh_press_requests_a_shell_and_reloads_the_counter() {
        // `$4258-$425D`: pressed with a zero counter → fire request and
        // the `$0C` reload.
        let mut sel = 1;
        let mut counter = 0;
        let fire = button_step(&mut sel, &mut counter, 0, [true, false]);
        assert!(fire);
        assert_eq!(counter, 0x0c);
    }

    #[test]
    fn the_paddle_number_indexes_the_button_array() {
        // `$4250-$4253`: `LDX $42DE` / `LDA $C061,X` — paddle 1 reads the
        // second entry.
        let mut sel = 1;
        let mut counter = 0;
        let fire = button_step(&mut sel, &mut counter, 1, [false, true]);
        assert!(fire);
        assert_eq!(counter, 0x0c);
    }

    #[test]
    fn a_press_on_the_other_paddles_button_does_not_fire() {
        // The index is real: paddle 0 with only paddle 1's button pressed
        // reads the clear `$C061`.
        let mut sel = 1;
        let mut counter = 0;
        let fire = button_step(&mut sel, &mut counter, 0, [false, true]);
        assert!(!fire);
        assert_eq!(counter, 0);
    }

    #[test]
    fn the_debounce_burn_down_then_lets_the_next_call_fire() {
        // The `$0C` reload empties over successive calls: one burn-down
        // from `$01` reaches zero, and the very next call fires.
        let mut sel = 1;
        let mut counter = 0x01;
        let fire = button_step(&mut sel, &mut counter, 0, [true, false]);
        assert!(!fire);
        assert_eq!(counter, 0);
        let fire = button_step(&mut sel, &mut counter, 0, [true, false]);
        assert!(fire);
        assert_eq!(counter, 0x0c);
    }
}

#[cfg(test)]
mod key_latch_tests {
    use super::{KeyLatch, KEY_CODE_BITS, KEY_STROBE_BIT};

    #[test]
    fn a_resting_keyboard_answers_zero_and_default_agrees() {
        assert_eq!(KeyLatch::at_rest().reading(), 0);
        assert_eq!(KeyLatch::default(), KeyLatch::at_rest());
        assert!(!KeyLatch::at_rest().is_strobed());
    }

    #[test]
    fn the_press_sets_the_strobe_and_the_clear_leaves_the_code() {
        let mut latch = KeyLatch::at_rest();
        // The hand offers seven bits; the board answers eight.
        latch.press(0x20);
        assert_eq!(latch.reading(), 0xa0);
        assert!(latch.is_strobed());
        latch.clear_strobe();
        assert_eq!(latch.reading(), 0x20, "only the strobe is ever cleared");
        latch.clear_strobe();
        assert_eq!(latch.reading(), 0x20, "and the clear is idempotent");
    }

    #[test]
    fn a_key_held_across_frames_offers_the_strobe_once() {
        // The board's own reading, restated without a board: press once, then let
        // four frame bodies look. `domain_device_ride_tests` pins the same four
        // bytes (`[0xc4, 0x44, 0x44, 0x44]`) against the 6502.
        let mut latch = KeyLatch::at_rest();
        latch.press(0x44);
        let seen: Vec<u8> = (0..4)
            .map(|_| {
                let byte = latch.reading();
                latch.clear_strobe();
                byte
            })
            .collect();
        assert_eq!(seen, vec![0xc4, 0x44, 0x44, 0x44]);
        assert_eq!(latch.code(), 0x44, "the code outlives every strobe");
    }

    #[test]
    fn pressing_again_re_arms_the_strobe_and_a_new_code_replaces_the_old() {
        let mut latch = KeyLatch::at_rest();
        latch.press(0x20);
        latch.clear_strobe();
        latch.press(0x44);
        assert_eq!(latch.reading(), 0xc4);
        // The high bit the caller passes is the hardware's, not the hand's.
        let mut noisy = KeyLatch::at_rest();
        noisy.press(0xa0);
        assert_eq!(noisy.reading(), 0xa0);
        assert_eq!(noisy.code(), 0x20);
        assert_eq!(KEY_STROBE_BIT | KEY_CODE_BITS, 0xff);
    }

    #[test]
    fn releasing_is_not_a_reading() {
        // There is no `release` on this type, and this is the witness: once the
        // program has cleared the strobe, a released key and a held key leave the
        // same byte, so the domain that models the second cannot tell the first.
        let mut held = KeyLatch::at_rest();
        held.press(0x20);
        held.clear_strobe();
        let mut let_go = KeyLatch::at_rest();
        let_go.press(0x20);
        let_go.clear_strobe();
        assert_eq!(held, let_go);
    }
}
