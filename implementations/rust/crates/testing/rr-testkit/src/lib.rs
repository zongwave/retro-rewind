//! Shared differential-test harness for retro-rewind machine crates.
//!
//! This crate only carries *evidence formats and comparison logic*: tape
//! parsing, inject-script parsing, and snapshot-vs-golden diffing. It is
//! deliberately not a machine implementation. The oracle (the JavaScript
//! reference machine) and each Rust machine stay independent; they share the
//! fixtures and the scoreboard, never the emulator core.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use apple2_machine::machine::Snapshot;

/// Read an environment variable, falling back to `default`.
pub fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

/// One frame of controller input from a tape.
#[derive(Default, Clone, Debug)]
pub struct TapeEvent {
    pub key: Option<u8>,
    pub key_up: bool,
    pub paddle0: Option<f64>,
    pub paddle1: Option<f64>,
    pub btn0: Option<bool>,
    pub btn1: Option<bool>,
}

/// Memory writes injected at a PC or a frame boundary.
pub type Writes = Vec<(u16, u8)>;

/// Parse the `writes` array of an inject event.
pub fn parse_writes(v: &serde_json::Value) -> Writes {
    v.as_array()
        .expect("writes array")
        .iter()
        .map(|w| {
            (
                w["addr"].as_u64().expect("addr") as u16,
                w["value"].as_u64().expect("value") as u8,
            )
        })
        .collect()
}

/// Load a tape JSON into a frame-indexed map.
pub fn load_tape(path: &str) -> HashMap<u64, TapeEvent> {
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(path).expect("read tape")).expect("parse tape");
    let mut by_frame: HashMap<u64, TapeEvent> = HashMap::new();
    for e in json["events"].as_array().expect("tape events") {
        let frame = e["frame"].as_u64().expect("tape frame");
        let slot = by_frame.entry(frame).or_default();
        if let Some(k) = e.get("key").and_then(|v| v.as_u64()) {
            slot.key = Some(k as u8);
        }
        if e.get("keyUp").and_then(|v| v.as_bool()).unwrap_or(false) {
            slot.key_up = true;
        }
        if let Some(p) = e.get("paddle0").and_then(|v| v.as_f64()) {
            slot.paddle0 = Some(p);
        }
        if let Some(p) = e.get("paddle1").and_then(|v| v.as_f64()) {
            slot.paddle1 = Some(p);
        }
        if let Some(b) = e.get("btn0").and_then(|v| v.as_bool()) {
            slot.btn0 = Some(b);
        }
        if let Some(b) = e.get("btn1").and_then(|v| v.as_bool()) {
            slot.btn1 = Some(b);
        }
    }
    by_frame
}

/// Load an inject JSON into `(by_pc, by_frame)` maps.
pub fn load_inject(path: &str) -> (HashMap<u16, Writes>, HashMap<u64, Writes>) {
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(path).expect("read inject")).expect("parse inject");
    let mut by_pc = HashMap::new();
    let mut by_frame = HashMap::new();
    for e in json["events"].as_array().expect("inject events") {
        let writes = parse_writes(&e["writes"]);
        if let Some(pc) = e.get("pc").and_then(|v| v.as_u64()) {
            by_pc.insert(pc as u16, writes);
        } else {
            by_frame.insert(e["frame"].as_u64().expect("inject frame"), writes);
        }
    }
    (by_pc, by_frame)
}

/// Load a golden JSON document and return its frame array.
pub fn load_golden(path: &str) -> Vec<serde_json::Value> {
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(path).expect("read golden")).expect("parse golden");
    json["frames"].as_array().expect("frames array").clone()
}

/// Result of comparing snapshots against golden frames.
#[derive(Debug, Default)]
pub struct DiffReport {
    pub compared: usize,
    pub bad: usize,
    pub details: Vec<String>,
}

impl DiffReport {
    pub fn is_clean(&self) -> bool {
        self.bad == 0
    }
}

/// Compare one snapshot against one golden frame, returning field diffs.
pub fn diff_snapshot(got: &Snapshot, want: &serde_json::Value) -> Vec<String> {
    let mut diff = Vec::new();
    let g = |k: &str| want[k].clone();
    let num = |k: &str| g(k).as_u64().unwrap();
    if got.pc as u64 != num("pc") {
        diff.push(format!("pc got ${:04X} want ${:04X}", got.pc, num("pc")));
    }
    if got.a as u64 != num("a") {
        diff.push(format!("a got {:02X} want {:02X}", got.a, num("a")));
    }
    if got.x as u64 != num("x") {
        diff.push(format!("x got {:02X} want {:02X}", got.x, num("x")));
    }
    if got.y as u64 != num("y") {
        diff.push(format!("y got {:02X} want {:02X}", got.y, num("y")));
    }
    if got.sp as u64 != num("sp") {
        diff.push(format!("sp got {:02X} want {:02X}", got.sp, num("sp")));
    }
    if got.s as u64 != num("s") {
        diff.push(format!("s got {:02X} want {:02X}", got.s, num("s")));
    }
    if got.cycles != num("cycles") {
        diff.push(format!("cycles got {} want {}", got.cycles, num("cycles")));
    }
    if got.hires != num("hires") as u32 {
        diff.push("hires".into());
    }
    if got.text != num("text") as u32 {
        diff.push("text".into());
    }
    if got.ram != num("ram") as u32 {
        diff.push("ram".into());
    }
    if got.spkr != num("spkr") {
        diff.push("spkr".into());
    }
    let v = &want["video"];
    if got.video.text != v["text"].as_bool().unwrap() {
        diff.push("video.text".into());
    }
    if got.video.mixed != v["mixed"].as_bool().unwrap() {
        diff.push("video.mixed".into());
    }
    if got.video.hires != v["hires"].as_bool().unwrap() {
        diff.push("video.hires".into());
    }
    if got.video.page as u64 != v["page"].as_u64().unwrap() {
        diff.push("video.page".into());
    }
    diff
}

/// Compare all snapshots against the golden frames.
pub fn compare_snapshots(snaps: &[Snapshot], expected: &[serde_json::Value]) -> DiffReport {
    assert_eq!(snaps.len(), expected.len(), "frame count");
    let mut report = DiffReport {
        compared: snaps.len(),
        ..Default::default()
    };
    for (i, (got, want)) in snaps.iter().zip(expected.iter()).enumerate() {
        let diff = diff_snapshot(got, want);
        if !diff.is_empty() {
            report.bad += 1;
            if report.details.len() < 10 {
                report
                    .details
                    .push(format!("frame {} DIFF: {}", i + 1, diff.join(", ")));
            }
        }
    }
    report
}

/// Compare snapshots and print the standard summary line, then assert clean.
pub fn assert_golden(snaps: &[Snapshot], expected: &[serde_json::Value], steps: u64) {
    let report = compare_snapshots(snaps, expected);
    for line in &report.details {
        eprintln!("{line}");
    }
    eprintln!(
        "frames compared: {}  mismatched: {}  steps: {}",
        report.compared, report.bad, steps
    );
    assert_eq!(report.bad, 0, "Rust core diverged from the JS golden");
}

/// Count non-black pixels in an RGBA framebuffer.
pub fn lit_pixels(fb: &[u8]) -> usize {
    fb.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[0] | px[1] | px[2] != 0)
        .count()
}

/// True when `path` exists and is a file.
pub fn file_exists(path: &str) -> bool {
    Path::new(path).is_file()
}

/// Minimal machine surface needed by the frame-boundary golden loop.
pub trait GoldenMachine {
    fn pc(&self) -> u16;
    fn step(&mut self);
    fn key_down(&mut self, key: u8);
    fn key_up(&mut self);
    fn set_paddle(&mut self, which: usize, value: f64);
    fn button_down(&mut self, which: usize, down: bool);
    fn poke(&mut self, addr: u16, value: u8);
    fn snapshot(&self) -> Snapshot;
}

/// Run the shared frame-boundary differential loop.
///
/// `keyloop` is the title key-wait entry, `main` the per-frame game loop.
/// The first time `keyloop` is reached the start key `key` is pressed; on a
/// later visit `0xD9` (restart) is pressed until the next `main` boundary.
/// Inject-by-PC writes are applied both before and after each instruction,
/// matching the JS oracle's `cpu.onEnd` hook.
pub struct GoldenRun<'a> {
    pub limit: u64,
    pub tape: Option<&'a HashMap<u64, TapeEvent>>,
    pub inject_by_pc: &'a HashMap<u16, Writes>,
    pub inject_by_frame: &'a HashMap<u64, Writes>,
    pub keyloop: u16,
    pub main: u16,
    pub key: u8,
}

pub fn run_golden<M: GoldenMachine>(m: &mut M, run: &GoldenRun<'_>) -> (Vec<Snapshot>, u64) {
    let limit = run.limit;
    let tape = run.tape;
    let inject_by_pc = run.inject_by_pc;
    let inject_by_frame = run.inject_by_frame;
    let keyloop = run.keyloop;
    let main = run.main;
    let key = run.key;
    let mut injected = false;
    let mut restart_key = false;
    let mut frame = 0u64;
    let mut steps = 0u64;
    let mut snaps = Vec::new();

    while steps < 1_000_000_000 {
        if let Some(writes) = inject_by_pc.get(&m.pc()) {
            for &(addr, value) in writes {
                m.poke(addr, value);
            }
        }
        let pc = m.pc();
        if pc == keyloop && !injected {
            m.key_down(key);
            injected = true;
        } else if pc == keyloop && tape.is_some() && !restart_key {
            m.key_down(0xd9);
            restart_key = true;
        }
        if pc == main {
            if restart_key {
                m.key_up();
                restart_key = false;
            }
            if let Some(ev) = tape.and_then(|t| t.get(&frame)) {
                if let Some(k) = ev.key {
                    m.key_down(k);
                }
                if ev.key_up {
                    m.key_up();
                }
                if let Some(p) = ev.paddle0 {
                    m.set_paddle(0, p);
                }
                if let Some(p) = ev.paddle1 {
                    m.set_paddle(1, p);
                }
                if let Some(b) = ev.btn0 {
                    m.button_down(0, b);
                }
                if let Some(b) = ev.btn1 {
                    m.button_down(1, b);
                }
            }
            if let Some(writes) = inject_by_frame.get(&frame) {
                for &(addr, value) in writes {
                    m.poke(addr, value);
                }
            }
            if frame > 0 {
                snaps.push(m.snapshot());
            }
            frame += 1;
            if frame > limit {
                break;
            }
        }
        m.step();
        steps += 1;
        if let Some(writes) = inject_by_pc.get(&m.pc()) {
            for &(addr, value) in writes {
                m.poke(addr, value);
            }
        }
    }
    (snaps, steps)
}
