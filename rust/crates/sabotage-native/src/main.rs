//! Native, offline Sabotage player with two backends:
//! * ROM-free semantic core (default) — generated Rust instruction stream,
//!   no ROM file needed;
//! * archival ROM core (`--rom <file>`) — executes the user-supplied image.
//!
//! The game loop is paced by the Apple II CPU clock, not by the display
//! refresh: the original `$40B4` loop takes ~47.7k cycles (about 21.4 fps at
//! 1.023 MHz). We accumulate wall-clock cycles and run whole game-loop
//! iterations whenever the machine has fallen behind, exactly like the web
//! front end. Rendering still happens at the window's 60 Hz refresh.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use apple2_native::{Display, WindowKey as Key};
use sabotage::{Sabotage, KEYLOOP};
use sabotage_semantic::SemanticMachine;

const CPU_HZ: f64 = 1_023_000.0;
const MAX_FRAME_MS: f64 = 100.0;
const MAX_LAG_CYCLES: u64 = 120_000;
const PADDLE_STEP: f64 = 0.02;
const PADDLE_MIN: f64 = 0.2;
const PADDLE_MAX: f64 = 0.9;

fn usage() -> &'static str {
    "usage: sabotage-native [--rom <Sabotage ROM>] [--scale N]\n\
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
}

impl Game {
    fn new(rom: Option<&[u8]>) -> Result<Self, Box<dyn std::error::Error>> {
        match rom {
            Some(bytes) => Ok(Game::Rom(Sabotage::from_rom(bytes)?)),
            None => Ok(Game::Semantic(SemanticMachine::new())),
        }
    }
    fn boot_to_title(&mut self, high: Option<u32>) -> u16 {
        match self {
            Game::Rom(g) => g.boot_to_title(high),
            Game::Semantic(g) => g.boot_to_title(high),
        }
    }
    fn run_frame(&mut self, max_steps: u64) -> u16 {
        match self {
            Game::Rom(g) => g.run_frame(max_steps),
            Game::Semantic(g) => g.run_frame(max_steps),
        }
    }
    fn key_down(&mut self, ascii: u8) {
        match self {
            Game::Rom(g) => g.key_down(ascii),
            Game::Semantic(g) => g.key_down(ascii),
        }
    }
    fn key_up(&mut self) {
        match self {
            Game::Rom(g) => g.key_up(),
            Game::Semantic(g) => g.key_up(),
        }
    }
    fn set_paddle(&mut self, i: usize, v: f64) {
        match self {
            Game::Rom(g) => g.set_paddle(i, v),
            Game::Semantic(g) => g.set_paddle(i, v),
        }
    }
    fn set_fire(&mut self, pressed: bool) {
        match self {
            Game::Rom(g) => g.set_fire(pressed),
            Game::Semantic(g) => g.set_fire(pressed),
        }
    }
    fn render(&mut self) -> &[u8] {
        match self {
            Game::Rom(g) => g.render(),
            Game::Semantic(g) => g.render(),
        }
    }
    fn high_score(&self) -> u32 {
        match self {
            Game::Rom(g) => g.high_score(),
            Game::Semantic(g) => g.high_score(),
        }
    }
    fn pc(&self) -> u16 {
        match self {
            Game::Rom(g) => g.machine.cpu.pc,
            Game::Semantic(g) => g.cpu.pc,
        }
    }
    fn accesses(&self) -> u64 {
        match self {
            Game::Rom(g) => g.machine.bus.accesses,
            Game::Semantic(g) => g.bus.accesses,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rom_path: Option<String> = env::var("SABOTAGE_ROM").ok();
    let mut scale = 3usize;
    let mut force_semantic = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{}", usage());
                return Ok(());
            }
            "--semantic" => force_semantic = true,
            "--rom" => rom_path = args.next(),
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
    let rom = match rom_path.as_deref() {
        Some(path) => Some(fs::read(path).map_err(|e| format!("cannot read ROM {}: {}", path, e))?),
        None => None,
    };

    let high_path = high_score_path();
    let mut game = Game::new(rom.as_deref())?;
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
            game = Game::new(rom.as_deref())?;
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
    Ok(())
}
