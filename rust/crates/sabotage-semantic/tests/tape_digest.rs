//! Self-contained deterministic regression: regenerate the same LCG input
//! tape used by the JS harness (`workshop/tools/tape.js`) in Rust, replay it
//! through the zero-ROM semantic core, and compare a rolling snapshot digest.
//!
//! This test needs no ROM image, no Node and no golden JSON, so CI always
//! exercises 2,000 real gameplay frames. The digest was produced by the
//! semantic core after the full 20,000-frame masked golden run against the JS
//! reference reported 0 mismatches.

use std::collections::HashMap;

use sabotage_semantic::{SemanticMachine, KEYLOOP, MAIN};

const FRAMES: u64 = 2_000;
const SEED: u32 = 987_654;
/// FNV-1a over the first 2,000 snapshots. The same digest computed from the
/// JS reference golden (`--frames 20000 --mask-code`, seed 987654) is
/// `0x41BE3EC1`, so this test is a Node-free/ROM-free cross-check.
const EXPECTED_DIGEST: u32 = 0x41BE_3EC1;
const EXPECTED_FRAMES: u64 = 2_000;

#[derive(Default, Clone)]
struct TapeEvent {
    key: Option<u8>,
    key_up: bool,
    paddle0: Option<f64>,
    paddle1: Option<f64>,
    btn0: Option<bool>,
    btn1: Option<bool>,
}

struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.0) / 4_294_967_296.0
    }
}

fn make_tape(frames: u64, seed: u32) -> HashMap<u64, TapeEvent> {
    let mut rnd = Lcg(seed);
    let mut by_frame: HashMap<u64, TapeEvent> = HashMap::new();
    for f in 0..frames {
        let mut ev = TapeEvent::default();
        if f % 7 == 0 {
            let r = rnd.next();
            if r < 0.34 {
                ev.key = Some(0x44);
            } else if r < 0.68 {
                ev.key = Some(0x46);
            } else if r < 0.86 {
                ev.key = Some(0x20);
            }
            if ev.key.is_some() {
                by_frame.entry(f + 1).or_default().key_up = true;
            }
        }
        if f % 23 == 0 {
            ev.paddle0 = Some(rnd.next());
            ev.paddle1 = Some(rnd.next());
        }
        if f % 31 == 0 {
            ev.btn0 = Some(rnd.next() < 0.5);
        }
        if f % 37 == 0 {
            ev.btn1 = Some(rnd.next() < 0.5);
        }
        if ev.key.is_some() || ev.paddle0.is_some() || ev.btn0.is_some() || ev.btn1.is_some() {
            by_frame.insert(f, ev);
        }
    }
    by_frame
}

fn apply(m: &mut SemanticMachine, ev: &TapeEvent) {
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

fn digest(m: &SemanticMachine, bytes: &mut Vec<u8>) {
    let s = m.snapshot();
    bytes.extend_from_slice(&s.pc.to_le_bytes());
    bytes.extend_from_slice(&[s.a, s.x, s.y, s.sp, s.s]);
    bytes.extend_from_slice(&s.cycles.to_le_bytes());
    bytes.extend_from_slice(&s.hires.to_le_bytes());
    bytes.extend_from_slice(&s.text.to_le_bytes());
    bytes.extend_from_slice(&s.ram.to_le_bytes());
    bytes.extend_from_slice(&s.spkr.to_le_bytes());
    bytes.extend_from_slice(&[
        s.video.text as u8,
        s.video.mixed as u8,
        s.video.hires as u8,
        s.video.page,
    ]);
}

#[test]
fn deterministic_tape_digest() {
    let tape = make_tape(FRAMES, SEED);
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);

    let mut injected = false;
    let mut restart_key = false;
    let mut frame = 0u64;
    let mut bytes = Vec::new();
    let mut steps = 0u64;
    while steps < 500_000_000 {
        let pc = m.cpu.pc;
        if pc == KEYLOOP && !injected {
            m.key_down(b'Y');
            injected = true;
        } else if pc == KEYLOOP && !restart_key {
            m.key_down(0xd9);
            restart_key = true;
        }
        if pc == MAIN {
            if restart_key {
                m.key_up();
                restart_key = false;
            }
            if let Some(ev) = tape.get(&frame) {
                apply(&mut m, ev);
            }
            if frame > 0 {
                digest(&m, &mut bytes);
            }
            frame += 1;
            if frame > FRAMES {
                break;
            }
        }
        m.step();
        steps += 1;
    }

    let got = sabotage_semantic::fnv1a(&bytes, sabotage_semantic::FNV_SEED);
    println!(
        "tape frames={} steps={} digest=${:08X}",
        frame.saturating_sub(1),
        steps,
        got
    );
    assert_eq!(frame.saturating_sub(1), EXPECTED_FRAMES, "frame count");
    assert_eq!(got, EXPECTED_DIGEST, "snapshot digest");
}
