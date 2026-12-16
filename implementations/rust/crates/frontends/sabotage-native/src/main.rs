//! Native, offline Sabotage player with three backends:
//! * ROM-free semantic core (default) — generated Rust instruction stream,
//!   no ROM file needed;
//! * archival ROM core (`--rom <file>`) — executes the user-supplied image;
//! * pure-domain core (`--domain`) — the game runs on `sabotage-domain` alone:
//!   every frame goes through the domain's own doors (`Game::tick_positions`,
//!   restart-on-press), and **no 6502, bus, or cycle count exists at runtime**.
//!   The HIRES page shown is the domain session's own [`sabotage_domain::Screen`]
//!   bytes; the title screen is its own text page.
//!
//! The game loop is paced by the Apple II CPU clock, not by the display
//! refresh: the original `$40B4` loop takes ~47.7k cycles (about 21.4 fps at
//! 1.023 MHz). We accumulate wall-clock cycles and run whole game-loop
//! iterations whenever the machine has fallen behind, exactly like the web
//! front end. Rendering still happens at the window's 60 Hz refresh.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Instant;

use apple2_native::{Display, WindowKey as Key};
use sabotage::{Sabotage, KEYLOOP};
use sabotage_domain::{
    screen::{HIRES_PAGE_BASE, HIRES_PAGE_SIZE},
    text::{TEXT_PAGE_BASE, TEXT_PAGE_SIZE},
    Bcd16, RestartOutcome,
};
use sabotage_semantic::SemanticMachine;

/// Pacing only: the board's game loop takes ~47.7k cycles (see the header), and a
/// domain-engine session has no bus accesses, so one ridden frame advances the
/// pacing clock by this nominal amount. It is a pacing constant, not a measurement
/// this engine makes.
const DOMAIN_FRAME_CYCLES: u64 = 47_700;

/// The flat 48K memory image the shared `apple2-machine` renderers read (their
/// "full 48K image" contract): the domain engine fills only the HIRES page and
/// the text page of it, and nothing else is ever drawn from it.
const RAM_IMAGE_SIZE: usize = 0xC000;

const CPU_HZ: f64 = 1_023_000.0;
const MAX_FRAME_MS: f64 = 100.0;
const MAX_LAG_CYCLES: u64 = 120_000;
const PADDLE_STEP: f64 = 0.02;
const PADDLE_MIN: f64 = 0.2;
const PADDLE_MAX: f64 = 0.9;

fn usage() -> &'static str {
    "usage: sabotage-native [--rom <Sabotage ROM>] [--scale N]\n\
     \n\
     Headless capture:\n\
       --headless --frames N [--wav out.wav] [--domain]\n\
     \n\
     Without --rom the built-in zero-ROM semantic core is used.\n\
     The ROM is the user-supplied 14,080-byte merged Sabotage image.\n\
     Controls: D/Left and F/Right aim, Space fires, R resets, Esc quits."
}

fn high_score_path() -> PathBuf {
    if let Ok(p) = env::var("SABOTAGE_HIGH_SCORE") {
        return PathBuf::from(p);
    }
    let base = env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|_| env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("retro-rewind").join("sabotage.high-score")
}

fn load_high_score(path: &PathBuf) -> Option<u32> {
    let raw = fs::read_to_string(path).ok()?;
    let value = raw.trim().parse::<u32>().ok()?.min(9999);
    Some(value)
}

fn save_high_score(path: &PathBuf, value: u32) -> std::io::Result<()> {
    if let Some(previous) = load_high_score(path) {
        if value < previous {
            return Ok(());
        }
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, format!("{}\n", value.min(9999)))
}

enum Game {
    Rom(Sabotage),
    Semantic(SemanticMachine),
    /// Boxed: the engine carries the framebuffer, the enum stays narrow.
    Domain(Box<DomainEngine>),
}

/// ★【P203a】The pure-domain front end: a `sabotage_domain::Game` under the window
/// with no machine under it. The doors are the ones the domain built for exactly
/// this caller — [`sabotage_domain::Game::opening_from_press_at_positions`] (P184a's
/// "a front end only needs an enum branch"), `tick_positions`, and
/// `restart_from_press_at_positions` — and none of them takes a count, a window, a
/// port index, or a CPU. A dead life restarts on the **same session**, because the
/// machine restarts the program instead of reloading it: whatever survives a death
/// on the board (the RNG latch, the walk record, the high score, the sound latch)
/// survives here by there being one session, not a replacement.
struct DomainEngine {
    session: sabotage_domain::Game,
    /// true = frame bodies run on ticks; false = title or the parked key loop.
    playing: bool,
    /// false until the first steer key opens a game: that first start is a boot
    /// (attract → opening); every later start is a restart of the same session.
    opened: bool,
    high: u32,
    positions: [f64; 2],
    fire: bool,
    /// A key pressed while parked; the next `run_frame` walks the door with it,
    /// which is when the machine's key loop would have seen it.
    pending_key: Option<u8>,
    /// Game frames the session has ridden — the pacing clock's only hand.
    frames: u64,
    ram: Vec<u8>,
    fb: Vec<u8>,
}

impl DomainEngine {
    fn new() -> Self {
        Self {
            session: sabotage_domain::Game::attract(Bcd16::from_value(0)),
            playing: false,
            opened: false,
            high: 0,
            positions: [0.0, 0.0],
            fire: false,
            pending_key: None,
            frames: 0,
            ram: vec![0u8; RAM_IMAGE_SIZE],
            fb: vec![0u8; apple2_machine::video::W * apple2_machine::video::H * 4],
        }
    }

    fn boot_to_title(&mut self, high: Option<u32>) -> u16 {
        self.high = high.unwrap_or(0);
        self.session = sabotage_domain::Game::attract(Bcd16::from_value(self.high as u16));
        self.playing = false;
        self.opened = false;
        self.pending_key = None;
        // There is no PC under this engine: KEYLOOP is the marker the caller
        // waits on, and it means exactly "the key loop's door is what answers next".
        KEYLOOP
    }

    fn run_frame(&mut self) -> u16 {
        if !self.playing {
            let Some(code) = self.pending_key else {
                return KEYLOOP;
            };
            self.pending_key = None;
            if self.opened {
                self.session.press_key(code);
                if self
                    .session
                    .restart_from_press_at_positions(self.positions, self.fire)
                    != RestartOutcome::Restarted
                {
                    return KEYLOOP;
                }
            } else {
                self.session = sabotage_domain::Game::opening_from_press_at_positions(
                    Bcd16::from_value(self.high as u16),
                    code,
                    self.positions,
                    self.fire,
                );
                self.opened = true;
            }
            self.playing = true;
            self.frames += 1;
            return 0;
        }
        self.session.tick_positions(self.positions, self.fire);
        self.frames += 1;
        if self.session.snapshot().restart_pending {
            self.playing = false;
            return KEYLOOP;
        }
        0
    }

    fn key_down(&mut self, ascii: u8) {
        self.pending_key = Some(ascii);
    }

    fn set_paddle(&mut self, i: usize, v: f64) {
        if let Some(slot) = self.positions.get_mut(i) {
            *slot = v;
        }
    }

    fn set_fire(&mut self, pressed: bool) {
        self.fire = pressed;
    }

    fn render(&mut self) -> &[u8] {
        if self.playing {
            let base = usize::from(HIRES_PAGE_BASE);
            self.ram[base..base + HIRES_PAGE_SIZE].copy_from_slice(self.session.page().page());
            apple2_machine::video::render_hires(&self.ram, &mut self.fb);
        } else {
            if let Some(text) = self.session.text() {
                let base = usize::from(TEXT_PAGE_BASE);
                self.ram[base..base + TEXT_PAGE_SIZE].copy_from_slice(text.page());
            }
            apple2_machine::video::render_text(&self.ram, &mut self.fb);
        }
        &self.fb
    }
}

impl Game {
    fn new(rom: Option<&[u8]>, domain: bool) -> Result<Self, Box<dyn std::error::Error>> {
        if domain {
            return Ok(Game::Domain(Box::new(DomainEngine::new())));
        }
        match rom {
            Some(bytes) => Ok(Game::Rom(Sabotage::from_rom(bytes)?)),
            None => Ok(Game::Semantic(SemanticMachine::new())),
        }
    }
    fn boot_to_title(&mut self, high: Option<u32>) -> u16 {
        match self {
            Game::Rom(g) => g.boot_to_title(high),
            Game::Semantic(g) => g.boot_to_title(high),
            Game::Domain(g) => g.boot_to_title(high),
        }
    }
    fn run_frame(&mut self, max_steps: u64) -> u16 {
        match self {
            Game::Rom(g) => g.run_frame(max_steps),
            Game::Semantic(g) => g.run_frame(max_steps),
            Game::Domain(g) => g.run_frame(),
        }
    }
    fn key_down(&mut self, ascii: u8) {
        match self {
            Game::Rom(g) => g.key_down(ascii),
            Game::Semantic(g) => g.key_down(ascii),
            Game::Domain(g) => g.key_down(ascii),
        }
    }
    fn key_up(&mut self) {
        match self {
            Game::Rom(g) => g.key_up(),
            Game::Semantic(g) => g.key_up(),
            Game::Domain(_) => {}
        }
    }
    fn set_paddle(&mut self, i: usize, v: f64) {
        match self {
            Game::Rom(g) => g.set_paddle(i, v),
            Game::Semantic(g) => g.set_paddle(i, v),
            Game::Domain(g) => g.set_paddle(i, v),
        }
    }
    fn set_fire(&mut self, pressed: bool) {
        match self {
            Game::Rom(g) => g.set_fire(pressed),
            Game::Semantic(g) => g.set_fire(pressed),
            Game::Domain(g) => g.set_fire(pressed),
        }
    }
    fn render(&mut self) -> &[u8] {
        match self {
            Game::Rom(g) => g.render(),
            Game::Semantic(g) => g.render(),
            Game::Domain(g) => g.render(),
        }
    }
    fn high_score(&self) -> u32 {
        match self {
            Game::Rom(g) => g.high_score(),
            Game::Semantic(g) => g.high_score(),
            Game::Domain(g) => g.session.snapshot().high_score.value() as u32,
        }
    }
    fn current_score(&self) -> u32 {
        match self {
            Game::Rom(g) => g.current_score(),
            Game::Semantic(g) => g.current_score(),
            Game::Domain(g) => g.session.snapshot().score.value() as u32,
        }
    }
    fn set_capture_spkr(&mut self, enabled: bool) {
        match self {
            Game::Rom(g) => g.machine.bus.capture_spkr = enabled,
            Game::Semantic(g) => g.bus.capture_spkr = enabled,
            // The domain engine models which frames sound, not where inside a
            // frame the $C030 read lands; there is no cycle stream to tap, so
            // --wav stays silent on this engine (the run warns once up front).
            Game::Domain(_) => {}
        }
    }
    fn spkr_toggles(&self) -> &[u64] {
        match self {
            Game::Rom(g) => &g.machine.bus.spkr_toggles,
            Game::Semantic(g) => &g.bus.spkr_toggles,
            Game::Domain(_) => &[],
        }
    }
    fn pc(&self) -> u16 {
        match self {
            Game::Rom(g) => g.machine.cpu.pc,
            Game::Semantic(g) => g.cpu.pc,
            Game::Domain(g) => {
                if g.playing {
                    0
                } else {
                    KEYLOOP
                }
            }
        }
    }
    fn accesses(&self) -> u64 {
        match self {
            Game::Rom(g) => g.machine.bus.accesses,
            Game::Semantic(g) => g.bus.accesses,
            Game::Domain(g) => g.frames * DOMAIN_FRAME_CYCLES,
        }
    }
}

const AUDIO_HZ: u32 = 48_000;

fn write_wav(path: &str, game: &Game) -> io::Result<()> {
    let end_cycle = game.accesses();
    let samples = apple2_machine::audio::sample_count(0, end_cycle, CPU_HZ, AUDIO_HZ);
    let mut pcm = vec![0.0f32; samples];
    let mut state = false;
    apple2_machine::audio::synthesize(game.spkr_toggles(), 0, end_cycle, &mut state, &mut pcm);

    let data_len = (samples * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&AUDIO_HZ.to_le_bytes());
    out.extend_from_slice(&(AUDIO_HZ * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in pcm {
        let v = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(path, out)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rom_path: Option<String> = env::var("SABOTAGE_ROM").ok();
    let mut scale = 3usize;
    let mut force_semantic = false;
    let mut domain_engine = false;
    let mut headless = false;
    let mut frames = 600u64;
    let mut wav_path: Option<String> = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{}", usage());
                return Ok(());
            }
            "--semantic" => force_semantic = true,
            "--domain" => domain_engine = true,
            "--headless" => headless = true,
            "--rom" => rom_path = args.next(),
            "--wav" => wav_path = args.next(),
            "--frames" => {
                frames = args
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(frames);
            }
            "--scale" => {
                scale = args
                    .next()
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(scale)
                    .clamp(1, 6);
            }
            other => rom_path = Some(other.to_string()),
        }
    }
    if force_semantic {
        rom_path = None;
    }
    if domain_engine && rom_path.is_some() {
        return Err("--domain and --rom are mutually exclusive".into());
    }
    if domain_engine && wav_path.is_some() {
        eprintln!("warning: --wav records nothing on --domain (no cycle-stamped speaker stream); the file will be silent");
    }
    let rom = match rom_path.as_deref() {
        Some(path) => Some(fs::read(path).map_err(|e| format!("cannot read ROM {}: {}", path, e))?),
        None => None,
    };

    let high_path = high_score_path();
    let mut game = Game::new(rom.as_deref(), domain_engine)?;
    if wav_path.is_some() {
        game.set_capture_spkr(true);
    }

    if headless {
        game.boot_to_title(load_high_score(&high_path));
        // Count the title frame too: on the domain engine that frame is the
        // session's own text page, a different render branch from the HIRES one.
        let title_lit = game
            .render()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[0] | px[1] | px[2] != 0)
            .count();
        if game.pc() == KEYLOOP {
            game.key_down(b'Y');
            game.run_frame(400_000);
            game.key_up();
        }
        for frame in 0..frames {
            let paddle = 0.5 + 0.35 * (frame as f64 / 40.0).sin();
            game.set_paddle(0, paddle);
            game.set_fire(frame % 18 < 2);
            if game.run_frame(400_000) == KEYLOOP {
                let _ = save_high_score(&high_path, game.high_score());
                game.key_down(0xd9);
                game.run_frame(400_000);
                game.key_up();
            }
        }
        let _ = save_high_score(&high_path, game.high_score());
        if let Some(path) = wav_path.as_deref() {
            write_wav(path, &game)?;
        }
        // One render at the end of a headless run, counted: lit pixels are the
        // proof that whatever page the engine rides reaches the framebuffer. On
        // the domain engine that page is the session's own `Screen` bytes.
        let fb = game.render();
        let lit = fb
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[0] | px[1] | px[2] != 0)
            .count();
        println!(
            "headless engine={} frames={} cycles={} score={} high={} spkr={} lit={} title_lit={}",
            if domain_engine {
                "domain"
            } else if rom.is_some() {
                "rom"
            } else {
                "semantic"
            },
            frames,
            game.accesses(),
            game.current_score(),
            game.high_score(),
            game.spkr_toggles().len(),
            lit,
            title_lit
        );
        return Ok(());
    }

    let mut display = Display::new("Sabotage (Apple II, 1981)", scale)?;

    game.boot_to_title(load_high_score(&high_path));
    let mut waiting = game.pc() == KEYLOOP;
    let mut paddle = 0.5f64;
    let mut fire;
    let mut clock_cycles = game.accesses();
    let mut last = Instant::now();

    while display.is_open() {
        let keys = display.keys();
        let left = keys.contains(&Key::D) || keys.contains(&Key::Left);
        let right = keys.contains(&Key::F) || keys.contains(&Key::Right);
        fire = keys.contains(&Key::Space);

        if keys.contains(&Key::R) {
            game = Game::new(rom.as_deref(), domain_engine)?;
            game.boot_to_title(load_high_score(&high_path));
            waiting = game.pc() == KEYLOOP;
            paddle = 0.5;
            fire = false;
            clock_cycles = game.accesses();
            last = Instant::now();
        }

        if waiting {
            if !display.keys_pressed().is_empty() {
                game.key_down(b'Y');
                game.run_frame(400_000);
                game.key_up();
                waiting = false;
                clock_cycles = game.accesses();
                last = Instant::now();
            }
        } else {
            let elapsed_ms = (last.elapsed().as_secs_f64() * 1000.0).min(MAX_FRAME_MS);
            last = Instant::now();
            clock_cycles += (elapsed_ms * CPU_HZ / 1000.0) as u64;
            let accesses = game.accesses();
            if clock_cycles > accesses + MAX_LAG_CYCLES {
                clock_cycles = accesses + MAX_LAG_CYCLES;
            }
            while game.accesses() < clock_cycles {
                if left {
                    paddle = (paddle - PADDLE_STEP).max(PADDLE_MIN);
                }
                if right {
                    paddle = (paddle + PADDLE_STEP).min(PADDLE_MAX);
                }
                game.set_paddle(0, paddle);
                game.set_fire(fire);
                let pc = game.run_frame(400_000);
                if pc == KEYLOOP {
                    waiting = true;
                    let _ = save_high_score(&high_path, game.high_score());
                    clock_cycles = game.accesses();
                    break;
                }
            }
        }

        let fb = game.render();
        display.present(fb);
    }

    let _ = save_high_score(&high_path, game.high_score());
    if let Some(path) = wav_path.as_deref() {
        write_wav(path, &game)?;
    }
    Ok(())
}
