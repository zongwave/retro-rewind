//! WebAssembly bindings for the reusable Apple II core + Sabotage adapter.
//!
//! The API is deliberately small and pointer-based so the existing
//! `sabotage_js` canvas/audio shell (or any other host) can drive it without
//! copying the 48K RAM or the framebuffer through JSON:
//!
//! ```js
//! const game = new SabotageWasm(romBytes);
//! game.boot_to_title(savedHighScore);
//! const ram = new Uint8Array(wasm.memory.buffer, game.ram_ptr(), game.ram_len());
//! const fb  = new Uint8Array(wasm.memory.buffer, game.framebuffer_ptr(), 280*192*4);
//! ```
//!
//! Note: the pointers are only valid until the next call that can grow the
//! WASM memory (in practice `new`/`boot_to_title`); re-create the views after
//! those calls.

use wasm_bindgen::prelude::*;

use sabotage::{Sabotage, KEYLOOP};

#[wasm_bindgen]
pub fn version() -> String {
    "sabotage-wasm 0.1.0".to_string()
}

#[wasm_bindgen]
pub struct SabotageWasm {
    game: Sabotage,
}

#[wasm_bindgen]
impl SabotageWasm {
    /// Load the user-supplied 14,080-byte merged Sabotage image.
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<SabotageWasm, JsValue> {
        let game = Sabotage::from_rom(rom).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Self { game })
    }

    /// Run the original cold-init path to the title/first frame boundary.
    /// `high_score` is seeded just before `warm_init` (0 = leave RAM alone).
    pub fn boot_to_title(&mut self, high_score: u32) -> u32 {
        let restore = if high_score == 0 {
            None
        } else {
            Some(high_score.min(9999))
        };
        self.game.boot_to_title(restore) as u32
    }

    /// Execute exactly one 6502 instruction.
    pub fn step(&mut self) {
        self.game.step();
    }

    /// Run until the next `$40B4` / `$4044` boundary (or `max_steps`).
    pub fn run_frame(&mut self, max_steps: u32) -> u32 {
        self.game.run_frame(max_steps as u64) as u32
    }

    /// Run until at least `cycles` additional bus cycles have elapsed, then
    /// stop at the next game-loop boundary. Returns the boundary PC.
    pub fn run_cycles(&mut self, cycles: u32, max_steps: u32) -> u32 {
        let target = self.game.machine.bus.accesses + cycles as u64;
        let mut steps = 0u64;
        while self.game.machine.bus.accesses < target && steps < max_steps as u64 {
            self.game.step();
            steps += 1;
        }
        self.game
            .run_frame((max_steps as u64).saturating_sub(steps)) as u32
    }

    pub fn pc(&self) -> u32 {
        self.game.machine.cpu.pc as u32
    }

    pub fn cycles(&self) -> f64 {
        self.game.machine.bus.accesses as f64
    }

    pub fn at_keyloop(&self) -> bool {
        self.game.machine.cpu.pc == KEYLOOP
    }

    pub fn set_paddle(&mut self, index: usize, value: f64) {
        self.game.set_paddle(index, value);
    }

    pub fn set_fire(&mut self, pressed: bool) {
        self.game.set_fire(pressed);
    }

    pub fn button_down(&mut self, index: usize, pressed: bool) {
        self.game.machine.bus.button_down(index, pressed);
    }

    pub fn key_down(&mut self, ascii: u8) {
        self.game.key_down(ascii);
    }

    pub fn key_up(&mut self) {
        self.game.key_up();
    }

    /// Pointer to the 48K RAM image (`ram_len()` bytes).
    pub fn ram_ptr(&self) -> u32 {
        self.game.machine.ram().as_ptr() as u32
    }

    pub fn ram_len(&self) -> usize {
        self.game.machine.ram().len()
    }

    /// Render the current video state and return a pointer to the RGBA
    /// framebuffer (`width * height * 4` bytes).
    pub fn framebuffer_ptr(&mut self) -> u32 {
        self.game.render().as_ptr() as u32
    }

    pub fn width(&self) -> usize {
        apple2_core::video::W
    }

    pub fn height(&self) -> usize {
        apple2_core::video::H
    }

    pub fn high_score(&self) -> u32 {
        self.game.high_score()
    }

    pub fn set_high_score(&mut self, value: u32) {
        self.game.set_high_score(value);
    }

    pub fn current_score(&self) -> u32 {
        self.game.current_score()
    }

    /// Speaker toggles recorded since the last `clear_spkr_toggles()`.
    pub fn spkr_toggle_count(&self) -> usize {
        self.game.machine.bus.spkr_toggles.len()
    }

    pub fn spkr_toggle_at(&self, index: usize) -> f64 {
        self.game
            .machine
            .bus
            .spkr_toggles
            .get(index)
            .copied()
            .unwrap_or(0) as f64
    }

    pub fn clear_spkr_toggles(&mut self) {
        self.game.machine.bus.spkr_toggles.clear();
    }

    pub fn set_capture_spkr(&mut self, enabled: bool) {
        self.game.machine.bus.capture_spkr = enabled;
    }
}
