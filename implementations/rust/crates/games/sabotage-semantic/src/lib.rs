//! `sabotage-semantic` — ROM-free semantic reimplementation of Sabotage.
//!
//! The original 6502 instruction stream is translated at build time into Rust
//! functions keyed by CPU address (`generated.rs`). Opcode and operand bytes
//! are literals, so the runtime never loads, fetches or executes the original
//! ROM image. The sparse post-boot RAM image and entry state come from
//! `data.rs`, which contains only non-code bytes.
//!
//! This is the long-term archival path:
//! * no ROM file is needed at runtime;
//! * the same crate powers native and WASM front ends;
//! * correctness is checked frame-by-frame against the JS reference with the
//!   code ranges masked out of the RAM hash.

mod cpu_ext;
mod data;
mod domain_export;
mod generated;
mod ram_map;
mod semantic_routines;
mod text_readout;

#[cfg(test)]
mod domain_bomb_draw_handoff_tests;
#[cfg(test)]
mod domain_bomb_draw_kill_ride_tests;
#[cfg(test)]
mod domain_bomb_drop_tests;
#[cfg(test)]
mod domain_bomb_freshness_tests;
#[cfg(test)]
mod domain_game_over_tests;
#[cfg(test)]
mod domain_shrapnel_gate_freshness_tests;
#[cfg(test)]
mod domain_shrapnel_write_log_tests;
#[cfg(test)]
mod domain_text_author_tests;
#[cfg(test)]
mod domain_text_page_tests;
#[cfg(test)]
mod domain_title_screen_tests;
#[cfg(test)]
mod hex_ledger_tests;

#[cfg(test)]
mod domain_bomb_dispatch_naming_tests;
#[cfg(test)]
mod domain_bomb_draw_naming_tests;
#[cfg(test)]
mod domain_bomb_frame_tests;
#[cfg(test)]
mod domain_bomb_page_sweep_tests;
#[cfg(test)]
mod domain_bomb_scan_tests;
#[cfg(test)]
mod domain_bomb_screen_tests;
#[cfg(test)]
mod domain_bomb_tests;
#[cfg(test)]
mod domain_button_tests;
#[cfg(test)]
mod domain_collateral_spray_tests;
#[cfg(test)]
mod domain_death_page_and_park_tests;
#[cfg(test)]
mod domain_device_ride_tests;
#[cfg(test)]
mod domain_dispatch_key_naming_tests;
#[cfg(test)]
mod domain_fire_tests;
#[cfg(test)]
mod domain_flier_art_copy_tests;
#[cfg(test)]
mod domain_flier_create_tests;
#[cfg(test)]
mod domain_flier_draw_tests;
#[cfg(test)]
mod domain_flier_law_tests;
#[cfg(test)]
mod domain_flier_shot_scratch_naming_tests;
#[cfg(test)]
mod domain_flier_tests;
#[cfg(test)]
mod domain_frame_entry_naming_tests;
#[cfg(test)]
mod domain_frame_head_tests;
#[cfg(test)]
mod domain_frame_stage_naming_tests;
#[cfg(test)]
mod domain_game_restart_tests;
#[cfg(test)]
mod domain_game_tick_tests;
#[cfg(test)]
mod domain_gate_forensics_tests;
#[cfg(test)]
mod domain_ground_band_tests;
#[cfg(test)]
mod domain_ground_deep_half_tests;
#[cfg(test)]
mod domain_gun_swing_tests;
#[cfg(test)]
mod domain_gun_timer_tests;
#[cfg(test)]
mod domain_host_position_tests;
#[cfg(test)]
mod domain_io_switch_naming_tests;
#[cfg(test)]
mod domain_jsr_callee_naming_tests;
#[cfg(test)]
mod domain_leg_arrival_tests;
#[cfg(test)]
mod domain_opening_tests;
#[cfg(test)]
mod domain_paddle_band_tests;
#[cfg(test)]
mod domain_page_long_sweep_tests;
#[cfg(test)]
mod domain_page_writer_census_tests;
#[cfg(test)]
mod domain_para_drop_tests;
#[cfg(test)]
mod domain_para_gate_freshness_tests;
#[cfg(test)]
mod domain_para_gate_tests;
#[cfg(test)]
mod domain_para_landing_tests;
#[cfg(test)]
mod domain_para_pass_naming_tests;
#[cfg(test)]
mod domain_para_tests;
#[cfg(test)]
mod domain_printout_readout_tests;
#[cfg(test)]
mod domain_restart_tests;
#[cfg(test)]
mod domain_rng_arrival_tests;
#[cfg(test)]
mod domain_rules_tests;
#[cfg(test)]
mod domain_saboteur_tests;
#[cfg(test)]
mod domain_score_denomination_tests;
#[cfg(test)]
mod domain_score_draw_tests;
#[cfg(test)]
mod domain_score_reduce_tests;
#[cfg(test)]
mod domain_screen_drawleg_tests;
#[cfg(test)]
mod domain_screen_pin_tests;
#[cfg(test)]
mod domain_screenfeed_tests;
#[cfg(test)]
mod domain_shell_chain_feed_tests;
#[cfg(test)]
mod domain_shell_chain_tests;
#[cfg(test)]
mod domain_shell_frame_tests;
#[cfg(test)]
mod domain_shell_page_tests;
#[cfg(test)]
mod domain_shell_probe_freshness_tests;
#[cfg(test)]
mod domain_shell_screenfeed_tests;
#[cfg(test)]
mod domain_shell_tails_tests;
#[cfg(test)]
mod domain_shell_tests;
#[cfg(test)]
mod domain_shell_window_owner_tests;
#[cfg(test)]
mod domain_shrapnel_chain_tests;
#[cfg(test)]
mod domain_shrapnel_draw_tests;
#[cfg(test)]
mod domain_shrapnel_page_frame_tests;
#[cfg(test)]
mod domain_side_effect_tests;
#[cfg(test)]
mod domain_standalone_replay_tests;
#[cfg(test)]
mod domain_start_key_timing_tests;
#[cfg(test)]
mod domain_state_family_naming_tests;
#[cfg(test)]
mod domain_store_stream_tests;
#[cfg(test)]
mod domain_survival_bot_tests;

#[cfg(test)]
mod domain_field_face_tests;
#[cfg(test)]
mod domain_shrapnel_tests;
#[cfg(test)]
mod domain_shrapnel_update_tests;
#[cfg(test)]
mod domain_snapshot_tests;
#[cfg(test)]
mod domain_sound_gate_probe_tests;
#[cfg(test)]
mod domain_sound_tests;
#[cfg(test)]
mod domain_sound_wiring_tests;
#[cfg(test)]
mod domain_spkr_leg_tests;
#[cfg(test)]
mod domain_tick_frame_tests;
#[cfg(test)]
mod domain_turret_input_tests;
#[cfg(test)]
mod domain_walk_draw_tests;

#[cfg(test)]
mod flier_windows;
#[cfg(test)]
mod routine_equiv_tests;

pub use apple2_machine::machine::{fnv1a, Snapshot, FNV_SEED};
pub use apple2_machine::{Apple2Bus, Cpu, VideoState};

/// Main-loop boundary used by the differential harness.
pub const MAIN: u16 = 0x40b4;
/// Game-over / "press any key" loop.
pub const KEYLOOP: u16 = 0x4044;
/// Warm start: prints the title and compares/updates the high score.
pub const WARM_INIT: u16 = 0x400e;

/// ★【P214a】The board's own answer to the domain's `awaits_key` latch.
///
/// `$4044` is where the program sits when the gun-timer tail (`$41E8`) expires:
/// `warm_init` (`$400E`) runs *inside* the frame that dies, and the loop at
/// `$4044-$405B` then spins on `$C000` until a strobed key arrives. There is no RAM
/// byte for "a run just ended" — the ★**program counter is the byte**, so the latch
/// that used to be domain-only is now a two-sided reading and no longer needs a
/// standing exemption in the field diff.
///
/// ★The scope is measured, not assumed: [`SemanticMachine::boot_to_title`] parks in
/// the **same** loop before any game has ever started, so `$4044` by itself says "a
/// key is awaited", not "a run ended". `domain_key_loop_wait_tests` pins that
/// ambiguity on the machine; deriving this from `pc` is therefore sound at a frame
/// boundary of a session that has been in `MAIN`, which is where every field-diff
/// harness reads it.
pub fn machine_awaits_key(pc: u16) -> bool {
    pc == KEYLOOP
}

/// 4-digit BCD high score (lo, hi).
pub const HIGH_LO: u16 = 0x42e6;
pub const HIGH_HI: u16 = 0x42e7;
/// Current score (lo, hi), also BCD.
pub const CUR_LO: u16 = 0x42eb;
pub const CUR_HI: u16 = 0x42ec;

/// One main-RAM byte past the last address the machine can hold: the erased-code mask
/// window covers `$0000-$BFFF`, which is what [`SemanticMachine::hash`] walks and what
/// the boot's erase step in [`crate::data::CODE_RANGES`] ranges over.
const MAIN_RAM_TOP: usize = 0xc000;

/// The HIRES page's first byte, `$2000` — the window [`SemanticMachine::hash`] calls
/// `hires`. Same address [`sabotage_domain::HIRES_PAGE_BASE`] names; restated here
/// because the machine-side window is a bus range, not a domain law.
const HIRES_WINDOW: (usize, usize) = (0x2000, 0x4000);

/// The 40-column text page's window, `$0400-$07FF` — the other page the hash walks, and
/// the reason a HIRES-only comparison cannot see the scoreboard.
const TEXT_WINDOW: (usize, usize) = (0x0400, 0x0800);

/// The whole main-RAM window the hash walks, `$0000-$BFFF`, erased ranges skipped.
const MAIN_RAM_WINDOW: (usize, usize) = (0x0000, 0xc000);

/// FNV-1a's prime — the multiplier the hash folds each masked byte with. The same
/// parameter [`fnv1a`] uses inside `apple2-machine`; restated here because [`SemanticMachine::hash`]
/// needs the fold with a mask inside the loop, which the whole-slice helper cannot express.
const FNV_PRIME: u32 = 0x0100_0193;

/// A Sabotage machine running the generated semantic instruction stream.
pub struct SemanticMachine {
    pub cpu: Cpu,
    pub bus: Apple2Bus,
    fb: Vec<u8>,
    code_mask: Box<[u8; MAIN_RAM_TOP]>,
    /// Observation switch: when set, [`SemanticMachine::step`] skips the fused
    /// routine layer and runs every routine out of RAM through the generated
    /// stream and the interpreter. Same RAM, same page, same instructions — the
    /// layer is a speed-up, not a semantics — but the program counter now visits
    /// every address the fused arm used to swallow, which is what a leg-arrival
    /// census needs. Off by default; a witness that turns it on must say why.
    defused: bool,
}

impl Default for SemanticMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl SemanticMachine {
    /// Build the post-boot machine from the committed data table. Code ranges
    /// are filled with `$FF`, matching the JS compiler's erase step.
    pub fn new() -> Self {
        let mut bus = Apple2Bus::new();
        for t in data::DATA.as_chunks::<3>().0 {
            let addr = (t[0] as u16) | ((t[1] as u16) << 8);
            bus.ram[addr as usize] = t[2];
        }
        let mut code_mask = Box::new([0u8; MAIN_RAM_TOP]);
        for &(lo, hi) in data::CODE_RANGES {
            bus.ram[lo as usize..hi as usize].fill(0xff);
            code_mask[lo as usize..hi as usize].fill(1);
        }

        let mut cpu = Cpu::new();
        cpu.pc = data::ENTRY;
        cpu.sp = data::SP;
        cpu.a = data::A;
        cpu.x = data::X;
        cpu.y = data::Y;
        cpu.set_status(data::STATUS);
        cpu.crashed = false;
        bus.accesses = data::CYCLES;

        Self {
            cpu,
            bus,
            fb: vec![0u8; apple2_machine::video::W * apple2_machine::video::H * 4],
            code_mask,
            defused: false,
        }
    }

    /// Execute one instruction: generated stream first, interpreter fallback
    /// for runtime-written RAM stubs (the same dispatch shape as the JS
    /// machine's `step()`).
    #[inline]
    pub fn step(&mut self) {
        if !self.defused && semantic_routines::dispatch(&mut self.cpu, &mut self.bus) {
            return;
        }
        if !generated::dispatch(&mut self.cpu, &mut self.bus) {
            self.cpu.step(&mut self.bus);
        }
    }

    /// Run the machine with (`true`) or without (`false`) the fused routine
    /// layer, and report the previous setting. See the `defused` field.
    pub fn defuse_routines(&mut self, on: bool) -> bool {
        std::mem::replace(&mut self.defused, on)
    }

    /// Step until `pred(pc)` is true; returns the instruction count.
    pub fn run_until<F: Fn(u16) -> bool>(&mut self, pred: F, max_steps: u64) -> Result<u64, u64> {
        let mut n = 0u64;
        while n < max_steps {
            if pred(self.cpu.pc) {
                return Ok(n);
            }
            self.step();
            n += 1;
        }
        Err(n)
    }

    /// Run from the cold-start entry to the title/first frame boundary.
    /// `restore_high_score` is seeded just before `WARM_INIT`.
    pub fn boot_to_title(&mut self, restore_high_score: Option<u32>) -> u16 {
        let _ = self.run_until(|pc| pc == WARM_INIT, 400_000);
        if self.cpu.pc == WARM_INIT {
            if let Some(v) = restore_high_score {
                self.set_high_score(v);
            }
        }
        self.run_frame(400_000)
    }

    /// Run until the next frame boundary (`MAIN` or `KEYLOOP`).
    ///
    /// At least one instruction is executed, matching the JS reference
    /// `runFrame()`: the boundary PC is where the loop starts, so returning
    /// immediately when called on a boundary would never consume a pending
    /// key at `KEYLOOP`.
    pub fn run_frame(&mut self, max_steps: u64) -> u16 {
        let mut n = 0u64;
        loop {
            if n >= max_steps {
                return self.cpu.pc;
            }
            self.step();
            n += 1;
            let pc = self.cpu.pc;
            if pc == MAIN || pc == KEYLOOP {
                return pc;
            }
        }
    }

    /// FNV-1a over a RAM window with the erased code ranges skipped.
    pub fn hash(&self, lo: usize, hi: usize) -> u32 {
        let mut h = FNV_SEED;
        for a in lo..hi {
            if self.code_mask[a] == 0 {
                h ^= self.bus.ram[a] as u32;
                h = h.wrapping_mul(FNV_PRIME);
            }
        }
        h
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            pc: self.cpu.pc,
            a: self.cpu.a,
            x: self.cpu.x,
            y: self.cpu.y,
            sp: self.cpu.sp,
            s: self.cpu.status() & !0x10,
            cycles: self.bus.accesses,
            hires: self.hash(HIRES_WINDOW.0, HIRES_WINDOW.1),
            text: self.hash(TEXT_WINDOW.0, TEXT_WINDOW.1),
            ram: self.hash(MAIN_RAM_WINDOW.0, MAIN_RAM_WINDOW.1),
            spkr: self.bus.spkr,
            video: self.bus.video,
        }
    }

    // ---- input -----------------------------------------------------------
    pub fn key_down(&mut self, ascii: u8) {
        self.bus.key_down(ascii);
    }
    pub fn key_up(&mut self) {
        self.bus.key_up();
    }

    /// The `$C000` byte the board's keyboard latch answers with right now: the seven-bit
    /// code of the last key, plus bit 7 while the program has not read the strobe away.
    ///
    /// ★【P178a】This is deliberately **not** part of [`SemanticMachine::device_readings`].
    /// The two halves of that call have different resolutions: a key press belongs to a
    /// **frame**, so it can be compared at any boundary, while a paddle count belongs to a
    /// `read_paddle` **call** and one frame can make two of them against two ports (【P137a】)
    /// — which is exactly what that call's `debug_assert` refuses to paper over. A ride whose
    /// port has moved therefore has no single "the frame's count" to name, and a keyboard
    /// witness should not have to invent one to get the byte.
    #[must_use]
    pub fn key_latch_byte(&self) -> u8 {
        self.bus.key
    }
    pub fn set_paddle(&mut self, i: usize, v: f64) {
        self.bus.set_paddle(i, v);
    }
    pub fn button_down(&mut self, i: usize, state: bool) {
        self.bus.button_down(i, state);
    }
    pub fn set_fire(&mut self, pressed: bool) {
        self.bus.button_down(0, pressed);
    }

    /// The raw device readings of the coming frame, read out of the device
    /// rather than written down as a constant.
    ///
    /// `keyboard` is the byte `LDA $C000` will see, read from the same latch the
    /// bus answers `$C000` from: a front end that presses a key between two
    /// frames and a game that clears the latch with `$C010` inside a frame both
    /// show up in this byte, so a caller driving both sides hands each of them
    /// the same reading without knowing which of the two consumed it. Reading it
    /// is free of side effects and costs no cycles, which is what makes it safe
    /// to call between frames.
    ///
    /// `paddle_buttons` is the `$C061`/`$C062` state for the same reason.
    ///
    /// `paddle_count` is the one reading that is genuinely a *timing* reading —
    /// on real hardware `$C064` holds bit 7 high for a time set by the paddle's
    /// potentiometer, and the value the game's busy-wait leaves in `Y` is a
    /// cycle count, not a register. The bus models exactly that (`$C064` is high
    /// while `accesses - trigger < paddle * PADDLE_SCALE`), so a parked paddle at
    /// `0.0` exits the loop on its first read and the count is `0` — derived, not
    /// assumed.
    ///
    /// 【P137a】what this paragraph used to say about a paddle *away* from rest was
    /// wrong. The timing model is in the bus and a moved port does drive the game's own
    /// counter: `domain_paddle_band_tests` rides the opening restart with a port off
    /// rest and reads the count the busy-wait leaves at `$4225` — about 250 counts per
    /// unit of port travel, i.e. the window `$C070` opens divided by the loop's cost per
    /// iteration. What still stops this function from naming a moved count is a shape
    /// problem, not a missing model: a count belongs to a *call*, and one frame can make
    /// two of them against two different ports (`$42DE` walks 0 then 1 on the restart
    /// tail), while [`sabotage_domain::machine_shape::GunInput::paddle_count`] carries one number per
    /// frame. The assert stays, for that reason instead of the old one.
    pub fn device_readings(&self) -> sabotage_domain::machine_shape::GunInput {
        debug_assert!(
            self.bus.paddle[0] == 0.0 && self.bus.paddle[1] == 0.0,
            "device_readings names one count per frame, but a moved port's count belongs \
             to a read_paddle call, and a frame can make two of them against two ports \
             (P137a measured $42DE walking 0 then 1 on the restart tail)"
        );
        sabotage_domain::machine_shape::GunInput {
            keyboard: self.bus.key,
            paddle_count: 0,
            paddle_buttons: [self.bus.button[0], self.bus.button[1]],
        }
    }

    // ---- memory / video --------------------------------------------------
    pub fn peek(&self, addr: u16) -> u8 {
        self.bus.peek(addr)
    }
    pub fn poke(&mut self, addr: u16, val: u8) {
        self.bus.poke(addr, val);
    }
    pub fn ram(&self) -> &[u8] {
        &self.bus.ram[..]
    }
    pub fn render(&mut self) -> &[u8] {
        apple2_machine::video::render(&self.bus.ram[..], self.bus.video, &mut self.fb);
        &self.fb
    }

    // ---- score -----------------------------------------------------------
    pub fn high_score(&self) -> u32 {
        read_bcd(self.peek(HIGH_HI)) as u32 * 100 + read_bcd(self.peek(HIGH_LO)) as u32
    }
    /// Write the high score BCD pair without touching the game's score logic.
    pub fn set_high_score(&mut self, score: u32) {
        let score = score % 10000;
        self.poke(HIGH_HI, to_bcd((score / 100) as u8));
        self.poke(HIGH_LO, to_bcd((score % 100) as u8));
    }
    pub fn current_score(&self) -> u32 {
        read_bcd(self.peek(CUR_HI)) as u32 * 100 + read_bcd(self.peek(CUR_LO)) as u32
    }

    /// Read-only projection into the machine-independent domain model.
    ///
    /// This does not alter execution, bus state, or timing. ★【P214a】Exactly one
    /// field is not a RAM read: `awaits_key` comes from
    /// [`machine_awaits_key`], i.e. from the program counter at the moment of
    /// the call — the frame-boundary observation the domain's latch models. Every
    /// other field still comes out of `domain_export::snapshot`, which reads RAM
    /// only. The address map is documented in
    /// `implementations/js/games/sabotage_js/docs/LAYOUT.md`.
    pub fn domain_snapshot(&self) -> sabotage_domain::DomainSnapshot {
        let mut snapshot = domain_export::snapshot(&self.bus);
        snapshot.awaits_key = machine_awaits_key(self.cpu.pc);
        snapshot
    }

    /// Convenience wrapper around [`Self::domain_snapshot`].
    pub fn domain_state(&self) -> sabotage_domain::GameState {
        sabotage_domain::GameState::from_snapshot(self.domain_snapshot())
    }
}

#[inline]
fn read_bcd(v: u8) -> u8 {
    (v >> 4) * 10 + (v & 0x0f)
}

#[inline]
fn to_bcd(v: u8) -> u8 {
    ((v / 10) << 4) | (v % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_table_loads() {
        let m = SemanticMachine::new();
        assert_eq!(m.cpu.pc, data::ENTRY);
        assert_eq!(m.bus.accesses, data::CYCLES);
        assert_eq!(m.code_mask[0x4000], 1);
        assert_eq!(m.bus.ram[0x4000], 0xff);
    }

    #[test]
    fn bcd_roundtrip() {
        for v in 0..100u8 {
            assert_eq!(read_bcd(to_bcd(v)), v);
        }
    }
}

#[cfg(test)]
mod domain_front_door_d4_d5_tests;
