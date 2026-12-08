//! Native, offline Sabotage player.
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

const CPU_HZ: f64 = 1_023_000.0;
const MAX_FRAME_MS: f64 = 100.0;
const MAX_LAG_CYCLES: u64 = 120_000;
const PADDLE_STEP: f64 = 0.02;
const PADDLE_MIN: f64 = 0.2;
const PADDLE_MAX: f64 = 0.9;

fn usage() -> &'static str {
    "usage: sabotage-native <Sabotage ROM> [--scale N]\n\
     \n\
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rom_path: Option<String> = env::var("SABOTAGE_ROM").ok();
    let mut scale = 3usize;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{}", usage());
                return Ok(());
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
    let rom_path = rom_path.ok_or_else(|| usage().to_string())?;
    let rom = fs::read(&rom_path).map_err(|e| format!("cannot read ROM {}: {}", rom_path, e))?;

    let high_path = high_score_path();
    let mut game = Sabotage::from_rom(&rom)?;
    let mut display = Display::new("Sabotage (Apple II, 1981)", scale)?;

    game.boot_to_title(load_high_score(&high_path));
    let mut waiting = game.machine.cpu.pc == KEYLOOP;
    let mut paddle = 0.5f64;
    let mut fire;
    let mut clock_cycles = game.machine.bus.accesses;
    let mut last = Instant::now();

    while display.is_open() {
        let keys = display.keys();
        let left = keys.contains(&Key::D) || keys.contains(&Key::Left);
        let right = keys.contains(&Key::F) || keys.contains(&Key::Right);
        fire = keys.contains(&Key::Space);

        if keys.contains(&Key::R) {
            game = Sabotage::from_rom(&rom)?;
            game.boot_to_title(load_high_score(&high_path));
            waiting = game.machine.cpu.pc == KEYLOOP;
            paddle = 0.5;
            fire = false;
            clock_cycles = game.machine.bus.accesses;
            last = Instant::now();
        }

        if waiting {
            if !display.keys_pressed().is_empty() {
                game.key_down(b'Y');
                game.run_frame(400_000);
                game.key_up();
                waiting = false;
                clock_cycles = game.machine.bus.accesses;
                last = Instant::now();
            }
        } else {
            let elapsed_ms = (last.elapsed().as_secs_f64() * 1000.0).min(MAX_FRAME_MS);
            last = Instant::now();
            clock_cycles += (elapsed_ms * CPU_HZ / 1000.0) as u64;
            let accesses = game.machine.bus.accesses;
            if clock_cycles > accesses + MAX_LAG_CYCLES {
                clock_cycles = accesses + MAX_LAG_CYCLES;
            }
            while game.machine.bus.accesses < clock_cycles {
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
                    clock_cycles = game.machine.bus.accesses;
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
