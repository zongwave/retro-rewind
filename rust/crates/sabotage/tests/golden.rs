//! Frame-boundary differential against the JavaScript reference interpreter.
//!
//! Generate the golden with:
//!   SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
//!       --frames 2000 --out /tmp/golden.json
//! then run:
//!   SABOTAGE_ROM=/path/to/Sabotage SABOTAGE_GOLDEN=/tmp/golden.json \
//!       cargo test -p sabotage --test golden -- --nocapture

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use sabotage::{Sabotage, KEYLOOP, MAIN};

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

#[derive(Default, Clone)]
struct TapeEvent {
    key: Option<u8>,
    key_up: bool,
    paddle0: Option<f64>,
    paddle1: Option<f64>,
    btn0: Option<bool>,
    btn1: Option<bool>,
}

type Writes = Vec<(u16, u8)>;

fn parse_writes(v: &serde_json::Value) -> Writes {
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

fn load_tape(path: &str) -> HashMap<u64, TapeEvent> {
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

fn load_inject(path: &str) -> (HashMap<u16, Writes>, HashMap<u64, Writes>) {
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

#[test]
fn golden_frames() {
    let rom_path = env_or("SABOTAGE_ROM", "/tmp/sabotage_zip/Sabotage");
    let golden_path = env_or("SABOTAGE_GOLDEN", "/tmp/golden200.json");
    if !Path::new(&rom_path).exists() || !Path::new(&golden_path).exists() {
        eprintln!(
            "skip: need SABOTAGE_ROM ({}) and SABOTAGE_GOLDEN ({})",
            rom_path, golden_path
        );
        return;
    }
    let rom = fs::read(&rom_path).expect("read ROM");
    let golden: serde_json::Value =
        serde_json::from_slice(&fs::read(&golden_path).expect("read golden"))
            .expect("parse golden");
    let expected = golden["frames"].as_array().expect("frames array");
    let limit = expected.len() as u64;

    let mut m = Sabotage::from_rom(&rom).expect("load ROM");
    let key = b'Y';
    let tape_path = std::env::var("SABOTAGE_TAPE").unwrap_or_default();
    let inject_path = std::env::var("SABOTAGE_INJECT").unwrap_or_default();
    let tape = if tape_path.is_empty() {
        None
    } else {
        Some(load_tape(&tape_path))
    };
    let (inject_by_pc, inject_by_frame) = if inject_path.is_empty() {
        (HashMap::new(), HashMap::new())
    } else {
        load_inject(&inject_path)
    };
    let mut injected = false;
    let mut restart_key = false;
    let mut frame = 0u64;
    let mut steps = 0u64;
    let mut snaps = Vec::new();

    while steps < 1_000_000_000 {
        if let Some(writes) = inject_by_pc.get(&m.machine.cpu.pc) {
            for &(addr, value) in writes {
                m.machine.poke(addr, value);
            }
        }
        let pc = m.machine.cpu.pc;
        if pc == KEYLOOP && !injected {
            m.key_down(key);
            injected = true;
        } else if pc == KEYLOOP && tape.is_some() && !restart_key {
            m.key_down(0xd9);
            restart_key = true;
        }
        if pc == MAIN {
            if restart_key {
                m.key_up();
                restart_key = false;
            }
            if let Some(ev) = tape.as_ref().and_then(|t| t.get(&frame)) {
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
                    m.machine.bus.button_down(0, b);
                }
                if let Some(b) = ev.btn1 {
                    m.machine.bus.button_down(1, b);
                }
            }
            if let Some(writes) = inject_by_frame.get(&frame) {
                for &(addr, value) in writes {
                    m.machine.poke(addr, value);
                }
            }
            if frame > 0 {
                snaps.push(m.machine.snapshot());
            }
            frame += 1;
            if frame > limit {
                break;
            }
        }
        m.step();
        steps += 1;
        // The JS oracle wires inject-by-PC writes through `cpu.onEnd`, which
        // runs after each instruction with the post-instruction PC.
        if let Some(writes) = inject_by_pc.get(&m.machine.cpu.pc) {
            for &(addr, value) in writes {
                m.machine.poke(addr, value);
            }
        }
    }

    assert_eq!(snaps.len(), expected.len(), "frame count");
    let mut bad = 0;
    for (i, (got, want)) in snaps.iter().zip(expected.iter()).enumerate() {
        let mut diff = Vec::new();
        let g = |k: &str| want[k].clone();
        if got.pc as u64 != g("pc").as_u64().unwrap() {
            diff.push(format!(
                "pc got ${:04X} want ${:04X}",
                got.pc,
                g("pc").as_u64().unwrap()
            ));
        }
        if got.a as u64 != g("a").as_u64().unwrap() {
            diff.push(format!(
                "a got {:02X} want {:02X}",
                got.a,
                g("a").as_u64().unwrap()
            ));
        }
        if got.x as u64 != g("x").as_u64().unwrap() {
            diff.push(format!(
                "x got {:02X} want {:02X}",
                got.x,
                g("x").as_u64().unwrap()
            ));
        }
        if got.y as u64 != g("y").as_u64().unwrap() {
            diff.push(format!(
                "y got {:02X} want {:02X}",
                got.y,
                g("y").as_u64().unwrap()
            ));
        }
        if got.sp as u64 != g("sp").as_u64().unwrap() {
            diff.push(format!(
                "sp got {:02X} want {:02X}",
                got.sp,
                g("sp").as_u64().unwrap()
            ));
        }
        if got.s as u64 != g("s").as_u64().unwrap() {
            diff.push(format!(
                "s got {:02X} want {:02X}",
                got.s,
                g("s").as_u64().unwrap()
            ));
        }
        if got.cycles != g("cycles").as_u64().unwrap() {
            diff.push(format!(
                "cycles got {} want {}",
                got.cycles,
                g("cycles").as_u64().unwrap()
            ));
        }
        if got.hires != g("hires").as_u64().unwrap() as u32 {
            diff.push("hires".into());
        }
        if got.text != g("text").as_u64().unwrap() as u32 {
            diff.push("text".into());
        }
        if got.ram != g("ram").as_u64().unwrap() as u32 {
            diff.push("ram".into());
        }
        if got.spkr != g("spkr").as_u64().unwrap() {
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
        if !diff.is_empty() {
            bad += 1;
            if bad <= 10 {
                eprintln!("frame {} DIFF: {}", i + 1, diff.join(", "));
            }
        }
    }
    eprintln!(
        "frames compared: {}  mismatched: {}  steps: {}",
        snaps.len(),
        bad,
        steps
    );
    assert_eq!(bad, 0, "Rust core diverged from the JS golden");
}
