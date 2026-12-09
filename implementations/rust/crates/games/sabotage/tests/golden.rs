//! Frame-boundary differential against the JavaScript reference interpreter.
//!
//! Generate the golden with:
//!   SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
//!       --frames 2000 --out /tmp/golden.json
//! then run:
//!   SABOTAGE_ROM=/path/to/Sabotage SABOTAGE_GOLDEN=/tmp/golden.json \
//!       cargo test -p sabotage --test golden -- --nocapture

use std::collections::HashMap;

use rr_testkit::{
    assert_golden, env_or, file_exists, load_golden, load_inject, load_tape, run_golden,
    GoldenMachine, GoldenRun, TapeEvent, Writes,
};
use sabotage::{Sabotage, KEYLOOP, MAIN};

struct M(Sabotage);

impl GoldenMachine for M {
    fn pc(&self) -> u16 {
        self.0.machine.cpu.pc
    }
    fn step(&mut self) {
        self.0.step();
    }
    fn key_down(&mut self, key: u8) {
        self.0.key_down(key);
    }
    fn key_up(&mut self) {
        self.0.key_up();
    }
    fn set_paddle(&mut self, which: usize, value: f64) {
        self.0.set_paddle(which, value);
    }
    fn button_down(&mut self, which: usize, down: bool) {
        self.0.machine.bus.button_down(which, down);
    }
    fn poke(&mut self, addr: u16, value: u8) {
        self.0.machine.poke(addr, value);
    }
    fn snapshot(&self) -> apple2_machine::machine::Snapshot {
        self.0.machine.snapshot()
    }
}

#[test]
fn golden_frames() {
    let rom_path = env_or("SABOTAGE_ROM", "/tmp/sabotage_zip/Sabotage");
    let golden_path = env_or("SABOTAGE_GOLDEN", "/tmp/golden200.json");
    if !file_exists(&rom_path) || !file_exists(&golden_path) {
        eprintln!("skip: need SABOTAGE_ROM ({rom_path}) and SABOTAGE_GOLDEN ({golden_path})");
        return;
    }
    let rom = std::fs::read(&rom_path).expect("read ROM");
    let expected = load_golden(&golden_path);
    let limit = expected.len() as u64;

    let tape_path = std::env::var("SABOTAGE_TAPE").unwrap_or_default();
    let inject_path = std::env::var("SABOTAGE_INJECT").unwrap_or_default();
    let tape: Option<HashMap<u64, TapeEvent>> = if tape_path.is_empty() {
        None
    } else {
        Some(load_tape(&tape_path))
    };
    let (inject_by_pc, inject_by_frame): (HashMap<u16, Writes>, HashMap<u64, Writes>) =
        if inject_path.is_empty() {
            (HashMap::new(), HashMap::new())
        } else {
            load_inject(&inject_path)
        };

    let mut m = M(Sabotage::from_rom(&rom).expect("load ROM"));
    let run = GoldenRun {
        limit,
        tape: tape.as_ref(),
        inject_by_pc: &inject_by_pc,
        inject_by_frame: &inject_by_frame,
        keyloop: KEYLOOP,
        main: MAIN,
        key: b'Y',
    };
    let (snaps, steps) = run_golden(&mut m, &run);
    assert_golden(&snaps, &expected, steps);
}
