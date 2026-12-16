//! Headless capture smoke tests: the binary must run without a display server,
//! emit a valid 48 kHz mono WAV from the cycle-stamped speaker stream (machine
//! engines), and — on the pure-domain engine — play 20,000 scripted frames with
//! **no CPU, bus, or cycle count in the process at all**.

use std::fs;
use std::process::Command;

#[test]
fn headless_wav_capture() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let wav = dir.join(format!("sabotage-headless-{pid}.wav"));
    let high = dir.join(format!("sabotage-headless-{pid}.high"));

    let status = Command::new(exe)
        .args(["--headless", "--frames", "30", "--wav"])
        .arg(&wav)
        .env("SABOTAGE_HIGH_SCORE", &high)
        .status()
        .expect("run sabotage-native");
    assert!(status.success(), "headless run failed: {status}");

    let bytes = fs::read(&wav).expect("read wav");
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert!(bytes.len() > 44, "wav has no sample data");
    assert!(
        bytes[44..].iter().any(|&b| b != 0),
        "speaker stream produced silence"
    );

    let _ = fs::remove_file(&wav);
    let _ = fs::remove_file(&high);
}

/// ★【P203a】The `--domain` engine plays a whole scripted life with no machine:
/// the same sine-sweep paddle and periodic fire the semantic headless path uses,
/// twenty thousand domain frames, and the report line has to show a session that
/// lived — it scored (so entities spawned and something died to a volley), and it
/// did so **deterministically** across two identical processes booted from the
/// same empty high-score state.
#[test]
fn headless_domain_engine_plays_without_a_machine() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let high = dir.join(format!("sabotage-domain-{pid}.high"));

    let run = || {
        let _ = fs::remove_file(&high);
        let out = Command::new(exe)
            .args(["--domain", "--headless", "--frames", "20000"])
            .env("SABOTAGE_HIGH_SCORE", &high)
            .output()
            .expect("run sabotage-native --domain");
        assert!(
            out.status.success(),
            "domain headless run failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).expect("utf8 stdout")
    };

    let first = run();
    let second = run();
    let _ = fs::remove_file(&high);

    assert!(first.contains("engine=domain"), "{first}");
    let score = first
        .split_whitespace()
        .find_map(|word| word.strip_prefix("score="))
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or_else(|| panic!("no score field in the report line: {first}"));
    assert!(
        score > 0,
        "the domain engine rode 20,000 scripted frames without ever scoring: {first}"
    );
    assert_eq!(
        first, second,
        "the domain engine is not deterministic under the same scripted input"
    );
    // The headless run renders its last frame once: lit pixels are the seam
    // from the session's own Screen bytes to the framebuffer.
    let lit = first
        .split_whitespace()
        .find_map(|word| word.strip_prefix("lit="))
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_else(|| panic!("no lit field in the report line: {first}"));
    assert!(
        lit > 0,
        "the last frame of a 20,000-frame domain ride rendered nothing: {first}"
    );
    // And the title frame renders through the other branch: the session's own
    // text page, printed by Game::attract before any steer key.
    let title_lit = first
        .split_whitespace()
        .find_map(|word| word.strip_prefix("title_lit="))
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_else(|| panic!("no title_lit field in the report line: {first}"));
    assert!(
        title_lit > 0,
        "the domain title screen rendered nothing: {first}"
    );
}
