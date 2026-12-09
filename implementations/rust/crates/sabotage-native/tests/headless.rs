//! Headless capture smoke test: the binary must run without a display server
//! and emit a valid 48 kHz mono WAV from the cycle-stamped speaker stream.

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
