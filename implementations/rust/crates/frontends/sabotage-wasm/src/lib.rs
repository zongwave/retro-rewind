//! WebAssembly bindings for the reusable Apple II core + Sabotage backends.
//!
//! Three backends share one API:
//! * `new SabotageWasm(romBytes)` — archival core, executes the user-supplied
//!   14,080-byte image;
//! * `SabotageWasm.semantic()` — ROM-free semantic reimplementation. The
//!   generated Rust instruction stream and sparse data table are compiled
//!   into the module, so the browser never needs a ROM file;
//! * ★【P204a】`SabotageWasm.domain()` — the **domain** reimplementation. Behind this
//!   constructor there is no 6502, no bus, and no cycle count: the module carries
//!   `sabotage_domain`'s own session, which decides its entity rules, its HIRES page,
//!   and its text page frame by frame (the same engine 【P203a】opened on the desktop
//!   with `sabotage-native --domain`). Two consequences a host has to know, both
//!   because of what this backend does **not** have:
//!   * `cycles()` is a *nominal* pacing figure — one ridden frame is quoted at
//!     [`DOMAIN_FRAME_CYCLES`] so the host's cycle-based clock keeps ticking at game
//!     speed. It is not a measurement, and `step()` is a no-op: there are no
//!     instructions to step, so a host that wants sub-frame granularity must pick a
//!     machine backend;
//!   * ★【P212a】the speaker stream **counts** but does not **place**. Once
//!     [`SabotageWasm::set_capture_spkr`] is armed, [`SabotageWasm::spkr_toggle_count`]
//!     reports what each ridden frame actually cost on the board's speaker strobe — the
//!     session's own **`$C030`** budget (call A **`$4138`**, the **`$628A`** rotor delay,
//!     call B **`$4280`**), which 【P207a】pinned against a real bus strobe by strobe.
//!     What the session does not model is *where inside a frame* a strobe lands, so all
//!     of a frame's strobes carry one stamp: that frame's nominal boundary
//!     (`frames_ridden * `[`DOMAIN_FRAME_CYCLES`]). **The count is a reading; the
//!     positions are nominal, on the same clock as `cycles()`.** A host that wants real
//!     sub-frame timing picks a machine backend (same honesty note as
//!     `sabotage-native --domain --wav`).
//!
//! ★【P275a】The product stance: the **domain core is the shipped default**. The web
//! host (`web/engine.js`) rides it unless the user asks for a machine
//! (`?engine=semantic`, alias `?engine=machine`) or drops in a ROM image. What
//! licenses the default is the equality witness this crate already carries:
//! `tests/domain.rs` rides both cores frame for frame and compares their
//! framebuffers byte for byte. The machine backends stay in the API as the
//! explicit witnesses they became.
//!
//! ★【P337a】The two machine backends now sit behind the crate's `oracle` feature, which is
//! **off by default** — so in a default build the claim "the shipped core runs no emulator"
//! is a property of the ★dependency graph★ (the 6502 core, the bus and the ROM are not linked
//! into the module at all), not a promise this file keeps by choosing one constructor over
//! another. The JS API does **not** shrink: `new SabotageWasm(rom)` and
//! `SabotageWasm.semantic()` still exist and now answer with an error naming the feature to
//! build with, and [`SabotageWasm::oracle_enabled`] lets a host say up front whether this
//! module can answer a machine request at all. What stays in every build is the renderer —
//! `apple2-render`, pixels and samples only, with no CPU, bus or ROM behind it.
//!
//! The API is deliberately small and pointer-based so a canvas/audio host can
//! drive it without copying the 48K RAM or the framebuffer through JSON.

use wasm_bindgen::prelude::*;

#[cfg(feature = "oracle")]
use sabotage::Sabotage;
use sabotage_domain::front_end::{Boundary, Session, RAM_IMAGE_SIZE};
use sabotage_domain::screen::{HIRES_PAGE_BASE, HIRES_PAGE_SIZE};
use sabotage_domain::text::{TEXT_PAGE_BASE, TEXT_PAGE_SIZE};
#[cfg(feature = "oracle")]
use sabotage_semantic::SemanticMachine;

/// ★【P337a】`$4044` — the board's key-loop entry, spelled ★by this host★. It used to be
/// imported from `sabotage`, the ROM crate, which forced a ROM-free module to link a ROM
/// just to learn the address of a loop it never executes. It is a board address the host
/// states, not a reading: [`mark`] spends it to spell [`Boundary::Parked`].
const KEYLOOP: u16 = 0x4044;

/// ★【P337a】What a module built without `oracle` answers when JS asks for a machine.
#[cfg(not(feature = "oracle"))]
const ORACLE_NOT_BUILT: &str = "this wasm module was built without the `oracle` feature, so it links no 6502/bus machine — rebuild with --features sabotage-wasm/oracle";

/// Pacing only. The board's `$40B4` game loop takes ~47.7k cycles, and a domain
/// session has no bus accesses to count, so one ridden frame advances this
/// backend's clock by that nominal amount. A pacing constant, not a reading.
pub const DOMAIN_FRAME_CYCLES: u64 = 47_700;

#[wasm_bindgen]
pub fn version() -> String {
    "sabotage-wasm 0.2.0".to_string()
}

enum Backend {
    /// ★【P337a】the two machine backends exist only in an `oracle` build.
    #[cfg(feature = "oracle")]
    Rom(Sabotage),
    #[cfg(feature = "oracle")]
    Semantic(SemanticMachine),
    Domain(Box<DomainBackend>),
}

/// ★【P204a】A `sabotage_domain` session with a canvas under it and nothing else: no
/// CPU, no bus, no cycles. The door-picking (which frame opens a life, what a death
/// does, which keystroke the key loop accepts) is [`Session`]'s, shared with
/// `sabotage-native`; what is this struct's own is the flat image the shared
/// `apple2-machine` renderers read and the framebuffer derived from it.
///
/// Only two ranges of the image are ever written — the HIRES page and the text page —
/// and only one of them is read per frame, by whichever branch the session is on.
struct DomainBackend {
    desk: Session,
    /// A high score a host set before booting. `boot_to_title` also takes one as an
    /// argument; this is the remembered one, used when the host boots with `0`.
    remembered_high: Option<u32>,
    ram: Vec<u8>,
    fb: Vec<u8>,
    /// ★【P212a】One entry per speaker strobe the ridden frames cost, stamped at that
    /// frame's nominal boundary. Same shape as a machine backend's bus stream, so a host
    /// does not branch on which core it got: read with
    /// [`SabotageWasm::spkr_toggle_count`]/[`SabotageWasm::spkr_toggle_at`], drain with
    /// [`SabotageWasm::clear_spkr_toggles`], arm with [`SabotageWasm::set_capture_spkr`].
    spkr_positions: Vec<u64>,
    /// Whether the host asked for that stream. Machine backends gate their bus tap the
    /// same way; without the gate an unarmed domain stream would grow forever.
    capture_spkr: bool,
}

impl DomainBackend {
    fn new() -> Self {
        Self {
            desk: Session::new(),
            remembered_high: None,
            spkr_positions: Vec::new(),
            capture_spkr: false,
            ram: vec![0u8; RAM_IMAGE_SIZE],
            fb: vec![0u8; apple2_render::video::W * apple2_render::video::H * 4],
        }
    }

    fn boot_to_title(&mut self, high_score: u32) -> u32 {
        let high = if high_score != 0 {
            Some(high_score)
        } else {
            self.remembered_high
        };
        mark(self.desk.boot_to_title(high))
    }

    /// ★【P212a】Ride one frame, and put that frame's speaker cost on the nominal clock
    /// **only if a frame body actually ran**.
    ///
    /// The `frames()` comparison is the whole point and is not decorative:
    /// [`Session::run_frame`] answers [`Boundary::Parked`] without running a body — and
    /// leaves the session's last reported budget sitting at the previous frame's figure —
    /// so a tally keyed on the *call* would re-publish one frame's strobes once per
    /// parked pass and inflate the stream on a screen that is standing still. Positions
    /// are `frames_ridden * `[`DOMAIN_FRAME_CYCLES`], i.e. the same nominal figure
    /// [`SabotageWasm::cycles`] reports: the session models which frames sound, not where
    /// in a frame a strobe lands, so every strobe of a frame shares that frame's stamp and
    /// this backend claims nothing finer than that.
    fn ride_frame(&mut self) -> u32 {
        let before = self.desk.frames();
        let boundary = mark(self.desk.run_frame());
        let ridden = self.desk.frames();
        if self.capture_spkr && ridden > before {
            if let Some(strobes) = self.desk.frame_spkr_reads() {
                let stamp = ridden * DOMAIN_FRAME_CYCLES;
                self.spkr_positions
                    .resize(self.spkr_positions.len() + strobes, stamp);
            }
        }
        boundary
    }

    fn render(&mut self) -> &[u8] {
        if self.desk.shows_text() {
            if let Some(text) = self.desk.text_page() {
                let base = usize::from(TEXT_PAGE_BASE);
                self.ram[base..base + TEXT_PAGE_SIZE].copy_from_slice(text);
            }
            apple2_render::video::render_text(&self.ram, &mut self.fb);
        } else {
            let base = usize::from(HIRES_PAGE_BASE);
            self.ram[base..base + HIRES_PAGE_SIZE].copy_from_slice(self.desk.hires_page());
            apple2_render::video::render_hires(&self.ram, &mut self.fb);
        }
        &self.fb
    }
}

/// A frame boundary, in the only currency this backend has. There is no program
/// counter under a domain session; the host's real question is whether a frame body
/// ran or the key loop answered, and `$4044` is how that answer is spelled.
fn mark(boundary: Boundary) -> u32 {
    match boundary {
        Boundary::Parked => KEYLOOP as u32,
        Boundary::Frame => 0,
    }
}

#[wasm_bindgen]
pub struct SabotageWasm {
    backend: Backend,
}

#[wasm_bindgen]
impl SabotageWasm {
    /// Load the user-supplied 14,080-byte merged Sabotage image.
    #[cfg(feature = "oracle")]
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<SabotageWasm, JsValue> {
        let game = Sabotage::from_rom(rom).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(Self {
            backend: Backend::Rom(game),
        })
    }

    /// ★【P337a】Same constructor, module built without `oracle`: the API does not
    /// disappear, it refuses — and says which feature would make it real.
    #[cfg(not(feature = "oracle"))]
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<SabotageWasm, JsValue> {
        let _ = rom;
        Err(JsValue::from_str(ORACLE_NOT_BUILT))
    }

    /// ROM-free backend: the generated semantic stream is part of the module.
    ///
    /// ★【P337a】ROM-free was never emulator-free — this backend is a 6502 and a bus — so
    /// it now answers through `Result` and only exists in an `oracle` build. A host that
    /// asks an `oracle` module gets the machine; a host that asks a default module gets an
    /// exception naming the feature, never a silent substitution.
    #[cfg(feature = "oracle")]
    pub fn semantic() -> Result<SabotageWasm, JsValue> {
        Ok(Self {
            backend: Backend::Semantic(SemanticMachine::new()),
        })
    }

    /// ★【P337a】See [`SabotageWasm::semantic`].
    #[cfg(not(feature = "oracle"))]
    pub fn semantic() -> Result<SabotageWasm, JsValue> {
        Err(JsValue::from_str(ORACLE_NOT_BUILT))
    }

    /// ★【P337a】Can ★this★ module answer a machine request (`?engine=semantic`,
    /// `?engine=machine`, or a dropped-in ROM)? `false` means the module was built without
    /// `oracle` and links no emulator at all, so a host should say so on the status line
    /// instead of letting the constructor throw. A capability probe, in the same spirit as
    /// `web/main.js` probing for `SabotageWasm.domain`.
    pub fn oracle_enabled() -> bool {
        cfg!(feature = "oracle")
    }

    /// ★【P204a】Backend with **no emulator in it**: `sabotage_domain`'s own session
    /// rides the frames. ★【P275a】The core the web host rides **by default**. Same
    /// API, same canvas contract; see the module header for what this backend cannot
    /// answer (cycles, `step`, a speaker stream).
    pub fn domain() -> SabotageWasm {
        Self {
            backend: Backend::Domain(Box::new(DomainBackend::new())),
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
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.boot_to_title(restore) as u32,
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.boot_to_title(restore) as u32,
            Backend::Domain(g) => g.boot_to_title(restore.unwrap_or(0)),
        }
    }

    /// Execute exactly one 6502 instruction.
    ///
    /// A **no-op** on the domain backend: that engine has no instructions, and a
    /// host that loops on `step()` wants a machine backend. Deliberately not an
    /// error — `run_frame` is the call both backends answer.
    pub fn step(&mut self) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.step(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.step(),
            Backend::Domain(_) => {}
        }
    }

    /// Run until the next `$40B4` / `$4044` boundary (or `max_steps`).
    ///
    /// On the domain backend `max_steps` bounds nothing (there are no steps) and the
    /// boundary is exactly one frame — or the door that answers while the session is
    /// parked, which is when the host's keystroke lands.
    pub fn run_frame(&mut self, max_steps: u32) -> u32 {
        // ★【P337a】`max_steps` bounds ★steps★, and steps are a machine idea: in a build
        // without `oracle` only the domain arm is left, and a domain frame has none to
        // bound. Named and set down rather than renamed, because the callers and the
        // `oracle` build both still pass a real budget.
        #[cfg(not(feature = "oracle"))]
        let _ = max_steps;
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.run_frame(max_steps as u64) as u32,
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.run_frame(max_steps as u64) as u32,
            Backend::Domain(g) => g.ride_frame(),
        }
    }

    /// Run until at least `cycles` additional bus cycles have elapsed, then
    /// stop at the next game-loop boundary. Returns the boundary PC.
    #[cfg(feature = "oracle")]
    pub fn run_cycles(&mut self, cycles: u32, max_steps: u32) -> u32 {
        if let Backend::Domain(g) = &mut self.backend {
            // Nominal pacing: the host asked for wall-clock-equivalent time, and one
            // ridden frame is the smallest amount of it this backend can spend.
            let _ = (cycles, max_steps);
            let _ = g;
            return self.run_frame(max_steps);
        }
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

    /// ★【P337a】A module with no machine has exactly one backend, and one ridden frame is
    /// the smallest amount of nominal time it can spend — which is what the branch above
    /// answers, so this build answers it always. Split rather than `if`-gated: with one
    /// variant left, that `if let` would be an irrefutable pattern.
    #[cfg(not(feature = "oracle"))]
    pub fn run_cycles(&mut self, cycles: u32, max_steps: u32) -> u32 {
        let _ = cycles;
        self.run_frame(max_steps)
    }

    /// The boundary PC a host waits on. Under the domain backend there is no
    /// program counter, so this answers the host's actual question: `$4044` while the
    /// session is at the title or parked after a death, `0` while frame bodies run.
    pub fn pc(&self) -> u32 {
        match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.cpu.pc as u32,
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.cpu.pc as u32,
            Backend::Domain(g) => {
                if g.desk.is_parked() {
                    KEYLOOP as u32
                } else {
                    0
                }
            }
        }
    }

    pub fn cycles(&self) -> f64 {
        self.cycles_u64() as f64
    }

    pub fn at_keyloop(&self) -> bool {
        self.pc() == KEYLOOP as u32
    }

    /// Where the host holds trimpot `index`. The domain backend takes the **position**
    /// itself and derives the paddle count inside the session, from the port its own
    /// `$42DE` names for the frame (【P184a】) — it is the only backend of the three
    /// that never needs this emulator's one-count-per-position model.
    pub fn set_paddle(&mut self, index: usize, value: f64) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.set_paddle(index, value),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.set_paddle(index, value),
            Backend::Domain(g) => g.desk.set_paddle(index, value),
        }
    }

    /// The fire key. ★【P204a】On a **machine** backend one key is **both** paddle
    /// buttons, and this is the one place allowed to say so: the board flips `$42DE`
    /// every frame until it is armed, so a host that holds a single button gets a fire
    /// read that depends on which port the frame happens to poll (【P149a】 — the
    /// witnesses have always pressed both indices together for exactly this reason).
    /// Measured on this API: driving the emulator with port zero only and the domain
    /// session with one flag for both ports diverges on the **18th** frame of the life
    /// (three framebuffer bytes, a sprite one backend drew) and ends with the two sides
    /// disagreeing about whether frame 719 is a death; holding both indices on both
    /// sides rides 1,400 frames, one death and one restart with **zero** differing
    /// framebuffer bytes. The domain needs no pairing — its frame door answers both
    /// ports with the one flag a held button is.
    pub fn set_fire(&mut self, pressed: bool) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => {
                g.machine.bus.button_down(0, pressed);
                g.machine.bus.button_down(1, pressed);
            }
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => {
                g.button_down(0, pressed);
                g.button_down(1, pressed);
            }
            Backend::Domain(g) => g.desk.set_fire(pressed),
        }
    }

    /// A single paddle button, for a host that really has two. A keyboard host should
    /// use [`SabotageWasm::set_fire`], which pairs the indices on a machine backend
    /// (see the note there). The domain's frame door takes **one** fire flag and answers
    /// both ports with it, which is what its own button poll does when a host holds a
    /// button (【P149a】: at most three polls a frame, all reading the same flag), so
    /// on this backend `index` selects nothing.
    pub fn button_down(&mut self, index: usize, pressed: bool) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.bus.button_down(index, pressed),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.button_down(index, pressed),
            Backend::Domain(g) => {
                let _ = index;
                g.desk.set_fire(pressed);
            }
        }
    }

    pub fn key_down(&mut self, ascii: u8) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.key_down(ascii),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.key_down(ascii),
            Backend::Domain(g) => g.desk.key_down(ascii),
        }
    }

    pub fn key_up(&mut self) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.key_up(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.key_up(),
            // Nothing to release: the domain's latch is a **strobe** (【P181a】), spent
            // by the frame body that reads it, not by a release.
            Backend::Domain(_) => {}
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
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.render().as_ptr() as u32,
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.render().as_ptr() as u32,
            Backend::Domain(g) => g.render().as_ptr() as u32,
        }
    }

    pub fn width(&self) -> usize {
        apple2_render::video::W
    }

    pub fn height(&self) -> usize {
        apple2_render::video::H
    }

    pub fn high_score(&self) -> u32 {
        match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.high_score(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.high_score(),
            Backend::Domain(g) => g.desk.high_score(),
        }
    }

    pub fn set_high_score(&mut self, value: u32) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.set_high_score(value),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.set_high_score(value),
            // Under the domain backend the high score is **session** state that a
            // restart carries, so a host seeding it from storage says so before
            // booting: remember it, and `boot_to_title` starts the title with it.
            Backend::Domain(g) => g.remembered_high = Some(value.min(9999)),
        }
    }

    pub fn current_score(&self) -> u32 {
        match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.current_score(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.current_score(),
            Backend::Domain(g) => g.desk.score(),
        }
    }

    /// Speaker strobes recorded since the last [`SabotageWasm::clear_spkr_toggles`].
    ///
    /// Machine backends: the strobes their bus actually tapped. ★【P212a】Domain backend:
    /// the strobes each ridden frame cost, once [`SabotageWasm::set_capture_spkr`] has
    /// been armed. The number is comparable across cores; what is **not** comparable is
    /// [`SabotageWasm::spkr_toggle_at`], which the domain answers on its nominal clock.
    pub fn spkr_toggle_count(&self) -> usize {
        match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.bus.spkr_toggles.len(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.bus.spkr_toggles.len(),
            Backend::Domain(g) => g.spkr_positions.len(),
        }
    }

    /// Cycle stamp of strobe `index`.
    ///
    /// On a machine backend this is a bus cycle. ★【P212a】On the domain backend it is a
    /// **nominal** boundary — `frames_ridden * `[`DOMAIN_FRAME_CYCLES`] — because the
    /// session has no bus to tap and models sound at frame granularity: every strobe of a
    /// frame shares its boundary, so a host hears *that the frame sounded*, not the
    /// waveform inside it.
    pub fn spkr_toggle_at(&self, index: usize) -> f64 {
        let cycle = match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.bus.spkr_toggles.get(index).copied(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.bus.spkr_toggles.get(index).copied(),
            Backend::Domain(g) => g.spkr_positions.get(index).copied(),
        };
        cycle.unwrap_or(0) as f64
    }

    /// Drain the stream. The domain backend drains too — 【P212a】it used to be a no-op
    /// because there was nothing to drain, and a host that drains every pump would have
    /// grown the stream forever.
    pub fn clear_spkr_toggles(&mut self) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.bus.spkr_toggles.clear(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.bus.spkr_toggles.clear(),
            Backend::Domain(g) => g.spkr_positions.clear(),
        }
    }

    /// Ask for the speaker stream.
    ///
    /// Machine backends gate their bus tap on this flag. ★【P212a】The domain backend
    /// honours the same gate — unarmed it stays empty rather than growing without bound —
    /// but unlike them it has something to hand over as soon as it is armed. What no
    /// amount of arming buys on the domain backend is sub-frame timing; see
    /// [`SabotageWasm::spkr_toggle_at`].
    pub fn set_capture_spkr(&mut self, enabled: bool) {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.bus.capture_spkr = enabled,
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.bus.capture_spkr = enabled,
            Backend::Domain(g) => g.capture_spkr = enabled,
        }
    }
}

impl SabotageWasm {
    /// The framebuffer as bytes. A JS host reads the canvas through
    /// [`SabotageWasm::framebuffer_ptr`]; this exists so the same pixels can be
    /// compared against another backend in a test, where no pointer is meaningful.
    pub fn framebuffer(&mut self) -> &[u8] {
        match &mut self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.render(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.render(),
            Backend::Domain(g) => g.render(),
        }
    }

    fn cycles_u64(&self) -> u64 {
        match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.bus.accesses,
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.bus.accesses,
            Backend::Domain(g) => g.desk.frames() * DOMAIN_FRAME_CYCLES,
        }
    }

    /// The 48K image a host may read. Under the domain backend only the HIRES page
    /// and the text page are ever written; nothing else in the image means anything,
    /// which is why `ram_len()` reports the renderers' canvas size rather than a
    /// pretend machine's 64K.
    fn ram(&self) -> &[u8] {
        match &self.backend {
            #[cfg(feature = "oracle")]
            Backend::Rom(g) => g.machine.ram(),
            #[cfg(feature = "oracle")]
            Backend::Semantic(g) => g.ram(),
            Backend::Domain(g) => &g.ram,
        }
    }
}
