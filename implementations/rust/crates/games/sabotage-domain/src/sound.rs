//! D4: the sound effect pair `$6CD5:$6CD6` and its per-frame player.
//!
//! `$6CD5` names the effect row currently sounding (`$FF` = idle) and `$6CD6`
//! is the step counter inside that row. The player `$6C5C-$6CCF` is a `JSR`
//! away from the main loop (`$4138`) and the key loop (`$4280`), so the pair
//! burns one step per call, and every arming site in the game is a plain
//! `[$6CD5, $6CD6]` store — see [`advance_sound`]. The pair is therefore
//! pure state plus one pure transition, and this module is that transition.
//!
//! What stays out, as elsewhere in the crate: the rotor-speaker loop itself
//! (`$6CB8-$6CB7` reads `$C030` at most nine times) and the `$76` delay byte
//! that shapes it. The loop is not state — but its **read count** is an
//! external witness for the branch taken, so [`SoundTick::tone`] is part of
//! the result even though nothing in the domain consumes the byte.
//!
//! The call is a closed transaction on the CPU as well: `$6C5C` pushes
//! flags/A/X/Y and pulls all four back at `$6CCE-$6CD3`, so it leaves no
//! register behind. `domain_sound_tests.rs` asserts that per cell, which is
//! what licenses splicing [`advance_sound`] into a frame model.

/// `$6CD8-$6D77`: the ten 16-byte voice rows, one per effect number.
///
/// The machine does not address these rows directly. `$6CA6-$6CAF` computes
/// `2 * effect` with `ASL A`/`TAX`, reads a 16-bit pointer pair out of
/// `$6D78` (ten little-endian entries: `$6CD8`, `$6CE8`, …, `$6D68`), and
/// loads `row[Y]` with `LDA ($77),Y`. The ten pointers are exactly
/// `$6CD8 + 16 * e`, so row `e` of this table **is** the byte window
/// `$6CD8 + 16 * e..+16`; `domain_sound_tests.rs` pins every byte against the
/// machine's RAM, plus the pointer table itself, so the two views cannot drift
/// apart.
///
/// The rows are waveforms, not volumes: the value is the delay byte the
/// speaker loop reloads into `$76`, and `0` means "no tone this step" (the
/// loop then skips its `$C030` read entirely). Row 9 is the one that proves
/// the step index is not decorative — `row9[0] = $01` sounds while
/// `row9[2] = $00` and `row9[15] = $00` are silent, so the same effect can be
/// loud or mute depending on where the counter sits.
///
/// The bytes come from the sparse post-boot RAM image in `sabotage-semantic`'s
/// `data.rs` (the window is outside the erased code ranges, so the machine
/// really holds them).
#[rustfmt::skip]
pub const SOUND_STEP_TABLE: [[u8; 16]; 10] = [
    [0x08, 0x08, 0x08, 0x08, 0x0c, 0x0c, 0x0c, 0x04, 0x04, 0x08, 0x08, 0x08, 0x08, 0x0c, 0x0c, 0x0c],
    [0x01, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f],
    [0x08, 0x08, 0x08, 0x08, 0x00, 0x00, 0x08, 0x08, 0x08, 0x0a, 0x0a, 0x0a, 0x0c, 0x0d, 0x0e, 0x0f],
    [0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
    [0x01, 0x01, 0x04, 0x07, 0x0a, 0x01, 0x01, 0x04, 0x07, 0x0a, 0x01, 0x01, 0x04, 0x07, 0x0a, 0x0a],
    [0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x03, 0x03, 0x03, 0x03, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01],
    [0x01, 0x06, 0x0a, 0x04, 0x0f, 0x0c, 0x07, 0x0e, 0x02, 0x03, 0x08, 0x05, 0x0b, 0x0d, 0x09, 0x01],
    [0x0f, 0x0d, 0x0b, 0x09, 0x07, 0x05, 0x03, 0x01, 0x01, 0x03, 0x05, 0x07, 0x09, 0x0b, 0x0d, 0x0f],
    [0x0f, 0x0f, 0x0f, 0x0f, 0x0a, 0x0a, 0x0a, 0x0a, 0x0d, 0x0d, 0x0d, 0x0d, 0x08, 0x08, 0x08, 0x08],
    [0x01, 0x01, 0x00, 0x04, 0x04, 0x00, 0x01, 0x01, 0x01, 0x00, 0x02, 0x02, 0x00, 0x01, 0x01, 0x00],
];

/// `$6CD5` idle marker: no effect is sounding. Every rollover parks the
/// effect byte here (`$6C9D-$6C9F`), and the player treats any value `>= $80`
/// as idle (`$6C7E` `BPL`), which is why one value carries the whole idle
/// class.
pub const SOUND_IDLE: u8 = 0xff;

/// The effect [`advance_sound`] re-arms an idle pair with when the bomber
/// gate is open (`$6C88-$6C8A`, `LDA #$09 / STA $6CD5`): the bomber roar,
/// row 9 of [`SOUND_STEP_TABLE`].
pub const SOUND_BOMBER_ROAR: u8 = 9;

/// The two gate bytes the player reads but the pair itself does not carry.
///
/// Both are per-frame recomputed counters the domain already exports
/// elsewhere, so the gate is a borrow, not new state:
///
/// * [`SoundGate::mute`] is `$6CD7`, the active-bomb count that
///   [`crate::updates::update_bombs`] recounts every frame. It is written
///   `0` at `$69D8` (`$69D6 A2 00` / `8E D7 6C`, `X = 0`) and then
///   incremented once per live bomb record at `$6A12` (`EE D7 6C`); its only
///   reader in the whole image is `$6C6A`. Boot value `$00`.
/// * [`SoundGate::idle_arm`] is `$42D5`, the bomber count that
///   [`crate::updates::update_fliers`] recounts (exported as
///   `DomainSnapshot::active_bomber_count`). It is written `0` at `$628F`
///   (`$628A A2 00` / `8E D5 42`) and incremented once per flier record with
///   `status >= 6` at `$62B7` (`EE D5 42`); besides `$6C83` it is read by the
///   `$594E-$595A` alive scan (`$5954 0D D5 42`). Boot value `$00`.
///
/// Neither byte is ever *stored* as a literal zero-and-left: each has a
/// second writer that counts, so both gates open naturally — `mute != 0`
/// while a bomb is falling, `idle_arm != 0` while a bomber is on screen. The
/// pair's boot value is `$FF/$00` (idle, step 0), and the two gates start at
/// `$00`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundGate {
    /// `$6CD7`: active bomb records. Nonzero mutes every effect but `6`.
    pub mute: u8,
    /// `$42D5`: active bomber records. Nonzero re-arms an idle pair with
    /// [`SOUND_BOMBER_ROAR`] instead of leaving it silent.
    pub idle_arm: u8,
}

/// What one call of the player `$6C5C` did to the pair.
///
/// The three variants are the three ways the routine can leave `$6CD5:$6CD6`,
/// and each variant also fixes the `$C030` read count, which is how the
/// machine proves the branch to a test: the tail loop runs nine periods and
/// each period reads `$C030` **only** while `$79 != 0`, so the speaker fired
/// nine times exactly when [`SoundTick::tone`] is nonzero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundTick {
    /// The pair did not move. `tone` still has to travel with the verdict
    /// because the two freeze paths are not the same sound: the mute gate
    /// path sets `$79 = $76 = $05` (`$6C76-$6C7C`) and so reads `$C030` nine
    /// times without advancing anything, while the idle-and-unarmed path
    /// leaves `$79 = 0` (`$6C62-$6C65`) and reads it never. A fieldless
    /// `Frozen` could not tell `$C030` to expect nine reads or none.
    Frozen {
        /// The `$79` delay byte the speaker loop ran with.
        tone: u8,
    },
    /// The ordinary step: the row byte of `effect` at `step`, `inc $6CD6`,
    /// and a park to [`SOUND_IDLE`] when `step` was the last of the row.
    Stepped {
        /// The effect row the tone came from — the value `$6CD5` had when
        /// `$6C93` loaded it, which is the exit value too unless the row
        /// rolled over.
        effect: u8,
        /// The row index used, i.e. `$6CD6 & $0F` **before** the increment.
        step: u8,
        /// The voice byte, also written to `$79`/`$76`.
        tone: u8,
    },
    /// An idle pair re-armed by the bomber gate: `$6CD5 <- 9`
    /// (`$6C88-$6C8A`) and then the ordinary step runs, so the row sounded is
    /// [`SOUND_BOMBER_ROAR`]'s by construction.
    Rearmed {
        /// The row index used, as in [`SoundTick::Stepped`].
        step: u8,
        /// `SOUND_STEP_TABLE[9][step]`.
        tone: u8,
    },
}

impl SoundTick {
    /// The `$79` delay byte the speaker loop ran with, i.e. the voice byte of
    /// the step (or the `$05` buzz the mute gate plays in place of one).
    pub const fn tone(self) -> u8 {
        match self {
            SoundTick::Frozen { tone } => tone,
            SoundTick::Stepped { tone, .. } | SoundTick::Rearmed { tone, .. } => tone,
        }
    }

    /// How many times the call reads `$C030`: one per period, **nine**
    /// periods, and none at all while the delay byte is zero.
    ///
    /// Nine, not the ten the P69 spec's listing note claims. `$6CB8` is
    /// `A2 09` (`LDX #$09`) and the loop closes on `DEX`/`BNE` (`$6CB2
    /// D0 EC`), which tests the counter *after* the decrement, so X runs
    /// `9..=1` and the body runs nine times. `domain_sound_tests.rs`
    /// measures it: an armed cell moves `bus.spkr` by nine, a silent one not
    /// at all. The pointer table at `$6D78` really does hold ten entries;
    /// only the period count is nine.
    pub const fn spkr_reads(self) -> u64 {
        if self.tone() == 0 {
            0
        } else {
            9
        }
    }

    /// Whether `$6CD5:$6CD6` came out unchanged.
    pub const fn frozen(self) -> bool {
        matches!(self, SoundTick::Frozen { .. })
    }
}

/// The voice byte for one `(effect, step)` cell of [`SOUND_STEP_TABLE`].
///
/// `step` is masked to its low nibble exactly as `$6C90` (`AND #$0F`) does,
/// so any counter byte can be handed in.
///
/// Effects `>= $0A` have no row. The machine's pointer fetch is
/// `$6D78 + 2 * (effect << 1 >> 1)` — `ASL A` at `$6CA6` shifts the effect
/// into X with no range check, so effect `$0A` reads the pointer pair at
/// `$6D8C`, one byte past the ten-entry table and the first byte of
/// `print_title`, and effect `$7F` reads it at `$6E76`. Both land in RAM this
/// model does not own (the erased code image), so the byte the machine
/// actually loads is a reconstruction artefact rather than a machine fact.
/// This function returns `0` there, which is a documented sentinel and not a
/// claim about the hardware: no writer in the game can arm such an effect —
/// the reachable values are `1`, `3`, `4`, `6`, `7`, `8`, `9` and the idle
/// marker — and effects `>= $80` never even reach the lookup, because the
/// idle leg either freezes the pair or replaces the byte with
/// [`SOUND_BOMBER_ROAR`] first. The gap is `0x0A..=0x7F`, and
/// `domain_sound_tests.rs` covers it by pinning the *pointer arithmetic*
/// against the machine rather than the byte behind it.
pub fn sound_tone(effect: u8, step: u8) -> u8 {
    SOUND_STEP_TABLE
        .get(usize::from(effect))
        .map_or(0, |row| row[usize::from(step & 0x0f)])
}

/// `$6C5C-$6CB7`: one call of the sound player, as a transition on the pair.
///
/// The branch map, in machine order:
///
/// | test | PC | effect on the pair |
/// |---|---|---|
/// | `mute != 0` and `effect != 6` | `$6C6A`/`$6C6F-$6C7C` | none; `$79 = $76 = $05` |
/// | `effect >= $80` and `idle_arm == 0` | `$6C7E`/`$6C83` | none; `$79 = 0` |
/// | `effect >= $80` and `idle_arm != 0` | `$6C88-$6C8A` | `effect <- 9`, then step |
/// | otherwise | `$6C8D-$6CB7` | step |
///
/// The mute gate lets effect `6` through (`$6C6F-$6C74`: `CMP #$06 / BEQ`
/// `$6C8D`), because `6` is the bomb detonation the gate is muting *for*.
///
/// Two orderings in the stepping leg are load-bearing, and both are visible
/// at the RAM pair rather than only in the listing:
///
/// 1. **`inc $6CD6` (`$6C96`) runs before the rollover test (`$6C99`)**. The
///    test compares `Y`, which `$6C8D-$6C92` captured as `$6CD6 & $0F`
///    *before* that increment, and the rollover leg then stores `0` into
///    `$6CD6` a second time (`$6CA2 E8` / `$6CA3 8E D6 6C`). So a rollover
///    exits at `$6CD6 == $00`, never `$01`: had the `inc` run after the
///    store — or had the rollover leg not rewritten the byte — every
///    rollover would leave `$01` and shift the whole next row by a step. The
///    pre-increment `Y` is also the **row index**, which `$79` reports
///    directly: entering with `[$01, $0E]` sounds `row1[$0E] = $0E`, not
///    `row1[$0F] = $0F`. That is why [`advance_sound`] computes `step` from
///    the entry byte and only then increments.
/// 2. **`LDA $6CD5` (`$6C93`) reloads the effect *after* the re-arm store**,
///    so a re-armed pair sounds row 9 (the bomber roar), not the row of the
///    idle byte it replaced. The witness is the `$C030` count: entering with
///    `[$80, $02]` and an open bomber gate gives `row9[2] = $00` — nine
///    periods of silence, `spkr_reads() == 0` — where row 0 (the value the
///    idle byte's own low nibble would suggest) gives `$08` and nine reads.
///    The corollary is that the reload also precedes the rollover store, so
///    `[$80, $0F]` with an open gate exits `[$FF, 0]` — the freshly written
///    `9` is overwritten by the park — **while still sounding row 9**.
///
/// The increment wraps: `$FF -> $00`, matching `INC`'s lack of a clamp.
pub fn advance_sound(pair: &mut [u8; 2], gate: SoundGate) -> SoundTick {
    let effect = pair[0];

    // $6C6A-$6C81: the mute gate. Effect 6 is the detonation being muted for,
    // so it alone keeps its step; everything else buzzes in place.
    if gate.mute != 0 && effect != 6 {
        return SoundTick::Frozen { tone: 5 };
    }

    // $6C7E-$6C8A: the idle class. Effect >= $80 (the rollover parks $FF) is
    // sounding nothing; a bomber on screen re-arms the roar instead.
    let mut rearmed = false;
    if effect & 0x80 != 0 {
        if gate.idle_arm == 0 {
            return SoundTick::Frozen { tone: 0 };
        }
        pair[0] = SOUND_BOMBER_ROAR;
        rearmed = true;
    }

    // $6C8D-$6C96: row index from the entry counter, then the increment.
    let step = pair[1] & 0x0f;
    pair[1] = pair[1].wrapping_add(1);
    let effect = pair[0];
    let tone = sound_tone(effect, step);

    // $6C99-$6C9F: last step of the row parks the pair back to idle.
    if step == 0x0f {
        pair[0] = SOUND_IDLE;
        pair[1] = 0;
    }

    if rearmed {
        SoundTick::Rearmed { step, tone }
    } else {
        SoundTick::Stepped { effect, step, tone }
    }
}

/// `$634F`-`$6367`: the rotor delay the `$628A` flier pass ends with - the
/// **third** reader of `$C030`, and the one the player's [`SoundTick`] cannot
/// see.
///
/// The routine's tail, read off the machine:
///
/// ```text
/// $634f  ad 29 64   lda $6429
/// $6352  0a         asl a
/// $6353  0a         asl a
/// $6354  8d 29 64   sta $6429
/// $6357  f0 0e      beq $6367    <- a sky with no helicopter leaves here
/// $6359  a9 23      lda #$23
/// $635b  38         sec
/// $635c  ed 29 64   sbc $6429    Y = $23 - scaled word (wrapping)
/// $635f  a8         tay
/// $6360  2c 30 c0   bit $C030    <- one speaker strobe
/// $6363  ea         nop
/// $6364  88         dey
/// $6365  d0 f9      bne $6360
/// $6367  60         rts
/// ```
///
/// `word` is `$6429` **after** the `ASL`/`ASL` write-back, which is exactly what
/// [`DomainSnapshot::helicopter_count`](crate::state::DomainSnapshot::helicopter_count)
/// projects, so the caller hands in snapshot state and needs no second copy of
/// the scale. Zero is the one value the subtraction never reaches: `BEQ $6367`
/// exits before the `LDA #$23`, so an empty sky is silent rather than `$23`
/// strobes long.
///
/// The wrap is arithmetic, not a guard. Four flier records make the reachable
/// words `0, 4, 8, $0c, $10`, all under `$23`; but `$6429` is a plain RAM byte
/// and a word of `$24` really would run `$ff` strobes, so the model reports the
/// machine's own wrap instead of clamping it away.
///
/// Unlike the player's loop this one has no delay byte and no row table: it is a
/// fixed-length busy-wait whose length *is* the volume. That is why the speaker
/// axis carries a **count** here where the player contributes a
/// [`SoundTick::spkr_reads`] of its own.
#[must_use]
pub const fn rotor_strobes(rotor_word: u8) -> u8 {
    if rotor_word == 0 {
        0
    } else {
        0x23u8.wrapping_sub(rotor_word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(pair: &mut [u8; 2], mute: u8, idle_arm: u8) -> SoundTick {
        advance_sound(pair, SoundGate { mute, idle_arm })
    }

    #[test]
    fn the_rotor_delay_counts_strobes_from_the_scaled_word() {
        // A sky with no helicopter: BEQ $6367 leaves before the LDA #$23, so the
        // subtraction never runs and the speaker is not touched at all.
        assert_eq!(
            rotor_strobes(0),
            0,
            "silence is a branch, not a zero-length loop"
        );
        // One live record arms the word at 1 * 4; $23 - 4 = $1f.
        assert_eq!(rotor_strobes(4), 0x1f);
        // Four live records: word $10, $23 - $10 = $13 - shorter than one
        // helicopter, because the word is a *delay*, not a volume.
        assert_eq!(rotor_strobes(0x10), 0x13);
        // The word is RAM, so past $23 the subtraction wraps and the loop runs
        // most of a frame. Reported, not clamped.
        assert_eq!(rotor_strobes(0x24), 0xff);
        // Exactly $23 arms the loop zero times without taking the branch.
        assert_eq!(rotor_strobes(0x23), 0);
    }

    #[test]
    fn the_mute_gate_freezes_everything_but_the_detonation() {
        let mut pair = [5, 0x03];
        assert_eq!(
            tick(&mut pair, 0xff, 0),
            SoundTick::Frozen { tone: 5 },
            "the mute buzz is loud but moves nothing"
        );
        assert_eq!(pair, [5, 3]);
        assert_eq!(tick(&mut pair, 0xff, 0).spkr_reads(), 9);

        let mut pair = [6, 0x03];
        assert_eq!(
            tick(&mut pair, 0xff, 0),
            SoundTick::Stepped {
                effect: 6,
                step: 3,
                tone: 0x04
            },
            "effect 6 is the detonation the gate is muting for"
        );
        assert_eq!(pair, [6, 4]);
    }

    #[test]
    fn an_idle_pair_is_silent_until_a_bomber_arms_it() {
        for idle in [SOUND_IDLE, 0x80] {
            let mut pair = [idle, 0];
            assert_eq!(tick(&mut pair, 0, 0), SoundTick::Frozen { tone: 0 });
            assert_eq!(pair, [idle, 0], "the idle byte is never rewritten");
            assert_eq!(tick(&mut pair, 0, 0).spkr_reads(), 0);
        }
    }

    #[test]
    fn the_bomber_gate_rearms_with_row_nine() {
        let mut pair = [0x80, 2];
        assert_eq!(
            tick(&mut pair, 0, 1),
            SoundTick::Rearmed { step: 2, tone: 0 }
        );
        assert_eq!(pair, [9, 3]);
        assert_eq!(
            tick(&mut [0x80, 2], 0, 1).spkr_reads(),
            0,
            "row 9 step 2 is a rest; row 0 step 2 would have read $C030 nine times"
        );
    }

    #[test]
    fn a_rearm_that_lands_on_the_last_step_parks_but_still_sounds_row_9() {
        let mut pair = [0x80, 0x0f];
        assert_eq!(
            tick(&mut pair, 0, 1),
            SoundTick::Rearmed {
                step: 0x0f,
                tone: 0
            },
            "the park overwrites the 9 in RAM but not the row the tone came from"
        );
        assert_eq!(pair, [SOUND_IDLE, 0]);
    }

    #[test]
    fn a_rollover_exits_at_zero_not_one() {
        let mut pair = [1, 0x0f];
        assert_eq!(
            tick(&mut pair, 0, 0),
            SoundTick::Stepped {
                effect: 1,
                step: 0x0f,
                tone: 0x0f
            }
        );
        assert_eq!(
            pair,
            [SOUND_IDLE, 0],
            "inc runs before the park, so the counter cannot come out $01"
        );
    }

    #[test]
    fn the_rollover_test_reads_the_entry_nibble() {
        for counter in [0x0f, 0x1f, 0xff] {
            let mut pair = [8, counter];
            tick(&mut pair, 0, 0);
            assert_eq!(pair, [SOUND_IDLE, 0], "counter {counter:#04x}");
        }
        let mut pair = [8, 0x10];
        tick(&mut pair, 0, 0);
        assert_eq!(pair, [8, 0x11], "a full row has gone, but not two");
    }

    #[test]
    fn the_row_index_is_the_entry_nibble() {
        let mut pair = [1, 0x0e];
        assert_eq!(
            tick(&mut pair, 0, 0),
            SoundTick::Stepped {
                effect: 1,
                step: 0x0e,
                tone: 0x0e
            },
            "$79 reports the row index directly: entry $0E sounds $0E, not $0F"
        );
        assert_eq!(pair, [1, 0x0f]);
    }

    #[test]
    fn the_effect_byte_survives_until_the_row_rolls() {
        let mut pair = [7, 0];
        for step in 0..15u8 {
            let tone = sound_tone(7, step);
            assert_eq!(
                tick(&mut pair, 0, 0),
                SoundTick::Stepped {
                    effect: 7,
                    step,
                    tone
                }
            );
        }
        assert_eq!(pair, [7, 0x0f]);
        assert_eq!(tick(&mut pair, 0, 0).spkr_reads(), 9);
        assert_eq!(pair, [SOUND_IDLE, 0], "one row per 16 calls, then idle");
    }

    #[test]
    fn sound_tone_masks_the_step_and_sentinels_the_gaps() {
        assert_eq!(sound_tone(1, 0x1e), SOUND_STEP_TABLE[1][0x0e]);
        assert_eq!(sound_tone(9, 0), 1);
        for effect in [10, 0x7f, SOUND_IDLE] {
            assert_eq!(sound_tone(effect, 0), 0, "effect {effect:#04x} has no row");
        }
    }

    #[test]
    fn the_boot_state_is_an_idle_pair_behind_closed_gates() {
        let mut pair = [SOUND_IDLE, 0];
        let gate = SoundGate::default();
        assert_eq!(
            gate,
            SoundGate {
                mute: 0,
                idle_arm: 0
            }
        );
        for _ in 0..64 {
            assert_eq!(
                advance_sound(&mut pair, gate),
                SoundTick::Frozen { tone: 0 }
            );
        }
        assert_eq!(
            pair,
            [SOUND_IDLE, 0],
            "nothing moves until something is armed"
        );
    }
}
