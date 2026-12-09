//! WebAssembly bindings for the reusable Apple II core + Sabotage backends.
//!
//! Two backends share one API:
//! * `new SabotageWasm(romBytes)` — archival core, executes the user-supplied
//!   14,080-byte image;
//! * `SabotageWasm.semantic()` — ROM-free semantic reimplementation. The
//!   generated Rust instruction stream and sparse data table are compiled
//!   into the module, so the browser never needs a ROM file.
//!
//! The API is deliberately small and pointer-based so a canvas/audio host can
//! drive it without copying the 48K RAM or the framebuffer through JSON.

use wasm_bindgen::prelude::*;

use sabotage::{Sabotage, KEYLOOP};
use sabotage_semantic::SemanticMachine;

#[wasm_bindgen]
pub fn version() -> String {
    "sabotage-wasm 0.2.0".to_string()
}

enum Backend {
    Rom(Sabotage),
    Semantic(SemanticMachine),
}

#[wasm_bindgen]
pub struct SabotageWasm {
    backend: Backend,
}

#[wasm_bindgen]
impl SabotageWasm {
    /// Load the user-supplied 14,080-byte merged Sabotage image.
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<SabotageWasm, JsValue> {
        let game = Sabotage::from_rom(rom).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Self {
            backend: Backend::Rom(game),
        })
    }

    /// ROM-free backend: the generated semantic stream is part of the module.
    pub fn semantic() -> SabotageWasm {
        Self {
            backend: Backend::Semantic(SemanticMachine::new()),
        }
    }

    /// Run to the title/first frame boundary. `high_score` is seeded just
    /// before warm init (0 = leave RAM alone).
    pub fn boot_to_title(&mut self, high_score: u32) -> u32 {
        let restore = if high_score == 0 {
            None
        } else {
            Some(high_score.min(9999))
        };
        match &mut self.backend {
            Backend::Rom(g) => g.boot_to_title(restore) as u32,
            Backend::Semantic(g) => g.boot_to_title(restore) as u32,
        }
    }

    /// Execute exactly one 6502 instruction.
    pub fn step(&mut self) {
        match &mut self.backend {
            Backend::Rom(g) => g.step(),
            Backend::Semantic(g) => g.step(),
        }
    }

    /// Run until the next `$40B4` / `$4044` boundary (or `max_steps`).
    pub fn run_frame(&mut self, max_steps: u32) -> u32 {
        match &mut self.backend {
            Backend::Rom(g) => g.run_frame(max_steps as u64) as u32,
            Backend::Semantic(g) => g.run_frame(max_steps as u64) as u32,
        }
    }

    /// Run until at least `cycles` additional bus cycles have elapsed, then
    /// stop at the next game-loop boundary. Returns the boundary PC.
    pub fn run_cycles(&mut self, cycles: u32, max_steps: u32) -> u32 {
        let target = self.cycles_u64() + cycles as u64;
        let mut steps = 0u64;
        while self.cycles_u64() < target && steps < max_steps as u64 {
            self.step();
            steps += 1;
        }
        self.run_frame(
            (max_steps as u64)
                .saturating_sub(steps)
                .min(u32::MAX as u64) as u32,
        )
    }

    pub fn pc(&self) -> u32 {
        match &self.backend {
            Backend::Rom(g) => g.machine.cpu.pc as u32,
            Backend::Semantic(g) => g.cpu.pc as u32,
        }
    }

    pub fn cycles(&self) -> f64 {
        self.cycles_u64() as f64
    }

    pub fn at_keyloop(&self) -> bool {
        self.pc() == KEYLOOP as u32
    }

    pub fn set_paddle(&mut self, index: usize, value: f64) {
        match &mut self.backend {
            Backend::Rom(g) => g.set_paddle(index, value),
            Backend::Semantic(g) => g.set_paddle(index, value),
        }
    }

    pub fn set_fire(&mut self, pressed: bool) {
        match &mut self.backend {
            Backend::Rom(g) => g.set_fire(pressed),
            Backend::Semantic(g) => g.set_fire(pressed),
        }
    }

    pub fn button_down(&mut self, index: usize, pressed: bool) {
        match &mut self.backend {
            Backend::Rom(g) => g.machine.bus.button_down(index, pressed),
            Backend::Semantic(g) => g.button_down(index, pressed),
        }
    }

    pub fn key_down(&mut self, ascii: u8) {
        match &mut self.backend {
            Backend::Rom(g) => g.key_down(ascii),
            Backend::Semantic(g) => g.key_down(ascii),
        }
    }

    pub fn key_up(&mut self) {
        match &mut self.backend {
            Backend::Rom(g) => g.key_up(),
            Backend::Semantic(g) => g.key_up(),
        }
    }

    /// Pointer to the 48K RAM image (`ram_len()` bytes).
    pub fn ram_ptr(&self) -> u32 {
        self.ram().as_ptr() as u32
    }

    pub fn ram_len(&self) -> usize {
        self.ram().len()
    }

    /// Render the current video state and return a pointer to the RGBA
    /// framebuffer (`width * height * 4` bytes).
    pub fn framebuffer_ptr(&mut self) -> u32 {
        match &mut self.backend {
            Backend::Rom(g) => g.render().as_ptr() as u32,
            Backend::Semantic(g) => g.render().as_ptr() as u32,
        }
    }

    pub fn width(&self) -> usize {
        apple2_machine::video::W
    }

    pub fn height(&self) -> usize {
        apple2_machine::video::H
    }

    pub fn high_score(&self) -> u32 {
        match &self.backend {
            Backend::Rom(g) => g.high_score(),
            Backend::Semantic(g) => g.high_score(),
        }
    }

    pub fn set_high_score(&mut self, value: u32) {
        match &mut self.backend {
            Backend::Rom(g) => g.set_high_score(value),
            Backend::Semantic(g) => g.set_high_score(value),
        }
    }

    pub fn current_score(&self) -> u32 {
        match &self.backend {
            Backend::Rom(g) => g.current_score(),
            Backend::Semantic(g) => g.current_score(),
        }
    }

    /// Speaker toggles recorded since the last `clear_spkr_toggles()`.
    pub fn spkr_toggle_count(&self) -> usize {
        self.bus().spkr_toggles.len()
    }

    pub fn spkr_toggle_at(&self, index: usize) -> f64 {
        self.bus().spkr_toggles.get(index).copied().unwrap_or(0) as f64
    }

    pub fn clear_spkr_toggles(&mut self) {
        match &mut self.backend {
            Backend::Rom(g) => g.machine.bus.spkr_toggles.clear(),
            Backend::Semantic(g) => g.bus.spkr_toggles.clear(),
        }
    }

    pub fn set_capture_spkr(&mut self, enabled: bool) {
        match &mut self.backend {
            Backend::Rom(g) => g.machine.bus.capture_spkr = enabled,
            Backend::Semantic(g) => g.bus.capture_spkr = enabled,
        }
    }
}

impl SabotageWasm {
    fn cycles_u64(&self) -> u64 {
        match &self.backend {
            Backend::Rom(g) => g.machine.bus.accesses,
            Backend::Semantic(g) => g.bus.accesses,
        }
    }

    fn ram(&self) -> &[u8] {
        match &self.backend {
            Backend::Rom(g) => g.machine.ram(),
            Backend::Semantic(g) => g.ram(),
        }
    }

    fn bus(&self) -> &apple2_machine::Apple2Bus {
        match &self.backend {
            Backend::Rom(g) => &g.machine.bus,
            Backend::Semantic(g) => &g.bus,
        }
    }
}
