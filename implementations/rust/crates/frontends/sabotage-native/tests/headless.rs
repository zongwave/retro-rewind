//! Headless capture smoke tests: the binary must run without a display server,
//! emit a valid 48 kHz mono WAV from the cycle-stamped speaker stream (machine
//! engines), and — on the pure-domain engine — play 20,000 scripted frames with
//! **no CPU, bus, or cycle count in the process at all**.
//!
//! ★【P275a】The product default flipped with the standing order "remove direct
//! hardware access": a headless run with **no engine flag** rides the domain core
//! (`headless_default_rides_the_domain_core`), and a machine now has to be asked
//! for by name (`--machine`, or a ROM path). The machine witnesses below say so
//! in their arguments.

use std::fs;
use std::process::Command;

/// ★【P212a】How often the synthesised wave crosses zero, read straight off the WAV's
/// 16-bit samples.
///
/// This replaced a check that could not fail. The old one asked whether any sample byte was
/// non-zero and called a "no" *silence*; but
/// [`apple2_render::audio::synthesize`] writes `-AMPLITUDE` while the speaker latch is low,
/// so a file with **no toggles at all** is 100% non-zero bytes (`-AMPLITUDE` sampled at
/// 48 kHz is `-32767`, not `0`) and the old assertion passed on a dead stream. What a stream
/// actually is, is *transitions* — one every time the latch is read — so this counts those.
/// A silent file scores 0; the machine engine's 30 frames and the domain engine's 600 both
/// score in the hundreds.
fn sign_flips(wav: &[u8]) -> usize {
    let mut flips = 0usize;
    let mut previous: Option<bool> = None;
    let (samples, _) = wav[44..].as_chunks::<2>();
    for pair in samples {
        let high = i16::from_le_bytes([pair[0], pair[1]]) >= 0;
        if previous == Some(!high) {
            flips += 1;
        }
        previous = Some(high);
    }
    flips
}

/// ★【P337a】Needs the semantic machine, which a default build does not link.
#[cfg(feature = "oracle")]
#[test]
fn headless_wav_capture() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let wav = dir.join(format!("sabotage-headless-{pid}.wav"));
    let high = dir.join(format!("sabotage-headless-{pid}.high"));

    let status = Command::new(exe)
        .args(["--machine", "--headless", "--frames", "30", "--wav"])
        .arg(&wav)
        .env("SABOTAGE_HIGH_SCORE", &high)
        .status()
        .expect("run sabotage-native");
    assert!(status.success(), "headless run failed: {status}");

    let bytes = fs::read(&wav).expect("read wav");
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert!(bytes.len() > 44, "wav has no sample data");
    // ★【P212a】The transition count, for the reason on `sign_flips`: the byte-level check
    // this replaces could not fail, because the synthesiser holds a negative level between
    // strobes rather than zero.
    let flips = sign_flips(&bytes);
    assert!(
        flips > 20,
        "30 headless frames on the machine engine produced {flips} zero crossings — a bus          stream with 288 strobes in it cannot be quieter than that"
    );

    let _ = fs::remove_file(&wav);
    let _ = fs::remove_file(&high);
}

/// ★【P275a】The product default itself: a headless run with **no engine flag**
/// rides the domain core. The report line has to say `engine=domain`, because
/// "the default backend is the emulator" is the sentence this batch retires.
/// Tooth: flip the default back to a machine and this goes red on the label.
#[test]
fn headless_default_rides_the_domain_core() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let high = dir.join(format!("sabotage-default-{pid}.high"));

    let out = Command::new(exe)
        .args(["--headless", "--frames", "60"])
        .env("SABOTAGE_HIGH_SCORE", &high)
        .output()
        .expect("run sabotage-native");
    assert!(
        out.status.success(),
        "default headless run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = String::from_utf8(out.stdout).expect("utf8 stdout");
    assert!(
        report.contains("engine=domain"),
        "the default core must be the domain engine: {report}"
    );

    let _ = fs::remove_file(&high);
}

/// ★【P275a】The machine is opt-in **by name**: `--machine` reports
/// `engine=semantic`. Together with the witness above this pins both ends of
/// the flip — the default rides no machine, and the machine only rides when
/// asked for.
#[cfg(feature = "oracle")]
#[test]
fn headless_machine_flag_asks_for_the_machine_by_name() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let high = dir.join(format!("sabotage-machine-{pid}.high"));

    let out = Command::new(exe)
        .args(["--machine", "--headless", "--frames", "30"])
        .env("SABOTAGE_HIGH_SCORE", &high)
        .output()
        .expect("run sabotage-native --machine");
    assert!(
        out.status.success(),
        "--machine headless run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = String::from_utf8(out.stdout).expect("utf8 stdout");
    assert!(
        report.contains("engine=semantic"),
        "--machine must ride the zero-ROM semantic machine: {report}"
    );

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

/// ★【P212a】`--domain --wav` no longer records silence.
///
/// Until 【P212a】 the domain engine had no speaker stream at all: `--wav` warned that the
/// file "will be silent", and it was right. The engine now publishes each ridden frame's
/// strobe cost (`Session::frame_spkr_reads`) at that frame's **nominal** boundary, so the
/// same flag that arms a machine engine's bus tap arms this one too.
///
/// What this witness claims is deliberately narrow, and its limit is the point: a WAV from
/// `--domain` proves the engine **has** a stream and that the latch actually flips — it does
/// not prove the waveform sounds like the board, because every strobe of a frame shares one
/// boundary (the run says so on stderr). Real sub-frame timing stays a machine-engine
/// reading. ★Tooth measured: with the tally in `DomainEngine::run_frame` forced to zero this
/// witness goes red on the transition count (the file is one flat 27-second level), so what
/// it holds is the stream's existence, not its shape.
#[test]
fn headless_domain_wav_is_not_silent() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let wav = dir.join(format!("sabotage-domain-wav-{pid}.wav"));
    let high = dir.join(format!("sabotage-domain-wav-{pid}.high"));

    let out = Command::new(exe)
        .args(["--domain", "--headless", "--frames", "600", "--wav"])
        .arg(&wav)
        .env("SABOTAGE_HIGH_SCORE", &high)
        .status()
        .expect("run sabotage-native --domain --wav");
    assert!(out.success(), "domain --wav run failed: {out}");

    let bytes = fs::read(&wav).expect("read wav");
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert!(bytes.len() > 44, "the domain engine wrote no sample data");
    // Transitions, not bytes: see `sign_flips`. This is the assertion that makes the
    // witness bite — with the tally in `DomainEngine::run_frame` disabled the stream is
    // empty, the synthesiser holds one level for 27 seconds, and this counts zero.
    let flips = sign_flips(&bytes);
    assert!(
        flips > 20,
        "600 domain frames reached the synthesiser as {flips} zero crossings: the nominal \
         strobe stream is not being written, which is exactly the silence --domain used to \
         promise"
    );

    let _ = fs::remove_file(&wav);
    let _ = fs::remove_file(&high);
}

/// ★【P287a】`--audio` is the window path's live flag; a headless run records
/// sound offline. The flag must explain itself on stderr and the run must not
/// die — sound is never a crash reason, on any build, with or without the
/// `audio` feature.
/// ★【P337a】It rides the ★domain★ core, not a machine: the note it checks is the
/// headless/`--audio` note, which fires before any engine is chosen, so the claim holds on
/// every build — and this file keeps a live witness in a default graph that links no machine.
///
/// Tooth: drop the note (or make `--audio` fatal) and this goes red.
#[test]
fn headless_audio_flag_is_noted_and_not_fatal() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let high = dir.join(format!("sabotage-audio-{pid}.high"));

    let out = Command::new(exe)
        .args(["--headless", "--frames", "5", "--audio"])
        .env("SABOTAGE_HIGH_SCORE", &high)
        .output()
        .expect("run sabotage-native --audio");
    assert!(
        out.status.success(),
        "--audio headless run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--audio"),
        "the run must explain what --audio does headless: {stderr}"
    );

    let _ = fs::remove_file(&high);
}

/// ★【P337a】The other half of 【P275a】's rule in a graph that links no emulator: a machine
/// asked for by name must ★stop and name the feature★. The failure mode this pins is the
/// quiet one — a build that cannot answer `--machine` handing back the domain core and
/// printing `engine=domain` as if nothing had been refused.
///
/// Only compiled where it can be true: an `oracle` build has the machine, so there
/// `headless_machine_flag_asks_for_the_machine_by_name` is the witness instead. The pair is
/// what keeps `--machine` honest in both graphs: it either rides a machine or refuses.
#[cfg(not(feature = "oracle"))]
#[test]
fn headless_machine_ask_names_the_feature_that_is_missing() {
    let exe = env!("CARGO_BIN_EXE_sabotage-native");
    let dir = std::env::temp_dir();
    let high = dir.join(format!("sabotage-no-oracle-{}.high", std::process::id()));

    let out = Command::new(exe)
        .args(["--machine", "--headless", "--frames", "5"])
        .env("SABOTAGE_HIGH_SCORE", &high)
        .output()
        .expect("run sabotage-native --machine");
    assert!(
        !out.status.success(),
        "a build without `oracle` must refuse --machine, not substitute the domain core: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("sabotage-native/oracle"),
        "the refusal must name the feature to turn on: {stderr}"
    );

    let _ = fs::remove_file(&high);
}
