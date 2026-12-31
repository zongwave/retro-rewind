//! Native, offline Sabotage player with three backends. ★【P275a】The standing
//! order "remove direct hardware access" landed as the product default: the
//! **domain core is the default**, and a machine is something the user asks for
//! by name.
//! * pure-domain core (**default**, no flag) — the game runs on `sabotage-domain`
//!   alone: every frame goes through the domain's own doors
//!   (`Game::tick_positions`, restart-on-press), and **no 6502, bus, or cycle
//!   count exists at runtime**. The HIRES page shown is the domain session's own
//!   [`sabotage_domain::Screen`] bytes; the title screen is its own text page.
//!   No ROM file needed. (`--domain` is kept as a compatibility no-op: it used
//!   to opt in to this core.)
//! * ROM-free semantic machine (`--machine`, alias `--semantic`) — the generated
//!   Rust instruction stream on a 6502/bus witness; an explicit ask, no ROM file;
//! * archival ROM machine (`--rom <file>`) — executes the user-supplied image;
//!   also an explicit ask.
//!
//! ★【P337a】Both machine backends sit behind the crate's `oracle` feature, which is
//! **off by default**. A default build does not link `apple2-machine`,
//! `mos6502-core`, `sabotage` or `sabotage-semantic` at all — "the default core runs no
//! emulator" is now a property of the ★dependency graph★, not a choice made at runtime.
//! What a domain-only build still needs from the Apple II side is pixels and samples,
//! and those come from `apple2-render` (framebuffer + speaker synthesizer: no CPU, no
//! bus, no ROM). Ask a machine of a build that cannot answer it and `--machine`/`--rom`
//! stop with a message naming the feature to turn on.
//!
//! The game loop is paced by the Apple II CPU clock, not by the display
//! refresh: the original `$40B4` loop takes ~47.7k cycles (about 21.4 fps at
//! 1.023 MHz). We accumulate wall-clock cycles and run whole game-loop
//! iterations whenever the core has fallen behind, exactly like the web
//! front end. Rendering still happens at the window's 60 Hz refresh.
//!
//! ★【P287a】Windowed runs can also **hear** the machine: `--audio` opens the
//! default output device and pumps the cycle-stamped `$C030` stream through
//! [`apple2_native::live`] into it — the same `synthesize` the offline `--wav`
//! uses, chunked by window instead of by whole run. The device half lives
//! behind the crate's `audio` feature (cpal is an optional dependency); a
//! build without the feature, or a machine without a device, warns once and
//! keeps playing silently. Headless runs record sound offline (`--wav`);
//! `--audio` there is a note, not an error.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Instant;

use apple2_native::live::{shared_ring, LiveSound, DEFAULT_RING_SAMPLES};
use apple2_native::{Display, WindowKey as Key};
#[cfg(feature = "oracle")]
use sabotage::Sabotage;
use sabotage_domain::front_end::{Boundary, Session, RAM_IMAGE_SIZE};
use sabotage_domain::screen::{HIRES_PAGE_BASE, HIRES_PAGE_SIZE};
use sabotage_domain::text::{TEXT_PAGE_BASE, TEXT_PAGE_SIZE};
#[cfg(feature = "oracle")]
use sabotage_semantic::SemanticMachine;

/// Pacing only: the board's game loop takes ~47.7k cycles (see the header), and a
/// domain-engine session has no bus accesses, so one ridden frame advances the
/// pacing clock by this nominal amount. It is a pacing constant, not a measurement
/// this engine makes.
const DOMAIN_FRAME_CYCLES: u64 = 47_700;

/// ★【P337a】`$4044` — the board's key-loop entry, spelled ★by this host★. It used to
/// arrive through `sabotage`, the ROM crate, which made the domain core import a ROM
/// merely to learn the address of a loop it never executes. A board address is not a
/// measurement: under the domain engine [`mark`] spends it to spell
/// [`Boundary::Parked`], and nothing reads it out of anything.
const KEYLOOP: u16 = 0x4044;

/// ★【P337a】The board's nominal CPU clock: the host's own pacing figure, used to turn
/// cycle counts into sample positions for `--wav` and into wall-clock pacing. Like
/// `KEYLOOP`, it is stated here, never read out of a machine.
const CPU_HZ: f64 = 1_023_000.0;
const MAX_FRAME_MS: f64 = 100.0;
const MAX_LAG_CYCLES: u64 = 120_000;
const PADDLE_STEP: f64 = 0.02;
const PADDLE_MIN: f64 = 0.2;
const PADDLE_MAX: f64 = 0.9;

/// ★【P287a】The device half of live audio: cpal behind the `audio` feature.
/// The ring is the only seam — the callback copies out of it and holds
/// nothing else, so the frame loop never waits on the device.
#[cfg(feature = "audio")]
mod live_audio {
    use apple2_native::live::{LiveSound, SharedRing};
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::Arc;

    /// A playing output stream. Kept alive by its owner: dropping the stream
    /// stops the sound. Never read — the stream plays itself once `play`
    /// returns.
    pub struct LiveOutput {
        #[allow(dead_code)]
        stream: cpal::Stream,
    }

    /// Open the default output device, start pulling from `ring`, and hand
    /// back the pipeline anchored at the **device's own** sample rate — the
    /// cut follows the hardware, not an assumed 48 kHz. F32 only: the ring is
    /// f32 mono and a format shim is another batch's work, not this one's.
    pub fn try_open(ring: &SharedRing, cpu_hz: f64) -> Result<(LiveSound, LiveOutput), String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "no default output device".to_string())?;
        let current = device
            .default_output_config()
            .map_err(|e| format!("default output config: {e}"))?;
        if current.sample_format() != cpal::SampleFormat::F32 {
            return Err(format!(
                "device default sample format is {:?}; the live path needs F32",
                current.sample_format()
            ));
        }
        let config = current.config();
        let channels = usize::from(config.channels);
        // Two shares of the one ring: the callback's and the pipeline's. The
        // closure moves, so both clones happen before it.
        let callback_ring = Arc::clone(ring);
        let pipeline_ring = Arc::clone(ring);
        let stream = device
            .build_output_stream(
                &config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let mut guard = callback_ring
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    guard.pull_frames(data, channels);
                },
                |err| eprintln!("sabotage live audio: {err}"),
                None,
            )
            .map_err(|e| format!("build output stream: {e}"))?;
        stream
            .play()
            .map_err(|e| format!("play output stream: {e}"))?;
        Ok((
            LiveSound::new(pipeline_ring, cpu_hz, config.sample_rate.0),
            LiveOutput { stream },
        ))
    }
}

/// The same door, closed: every caller sees the `Err` and the run continues.
#[cfg(not(feature = "audio"))]
mod live_audio {
    use apple2_native::live::{LiveSound, SharedRing};

    /// Never constructed in this build: the only door returns `Err`.
    #[allow(dead_code)]
    pub struct LiveOutput;

    pub fn try_open(_ring: &SharedRing, _cpu_hz: f64) -> Result<(LiveSound, LiveOutput), String> {
        Err(
            "this build has no live audio — rebuild with `--features audio` on a machine with an audio device"
                .to_string(),
        )
    }
}

fn usage() -> &'static str {
    "usage: sabotage-native [--rom <Sabotage ROM>] [--scale N]\n\
     \n\
     Headless capture:\n\
       --headless --frames N [--wav out.wav]\n\
     \n\
     Live audio (windowed runs):\n\
       --audio                       play the speaker live (build with --features audio;\n\
                                     a device must exist; warns and stays silent otherwise)\n\
     \n\
     The default core is the domain engine: sabotage_domain alone plays the game,\n\
     with no 6502, bus, or cycle count at runtime, and no ROM file needed.\n\
     A machine backend is an explicit witness:\n\
       --machine (alias --semantic)  zero-ROM semantic machine (oracle build)\n\
       --rom <file>                  archival ROM machine, 14,080-byte image (oracle build)\n\
       --domain                      compatibility no-op; domain is the default\n\
     \n\
     A build without --features sabotage-native/oracle links no machine backend, so\n\
     the two machine flags above stop with a note instead of running.\n\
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
    /// ★【P337a】the two machine backends exist only in an `oracle` build.
    #[cfg(feature = "oracle")]
    Rom(Sabotage),
    #[cfg(feature = "oracle")]
    Semantic(SemanticMachine),
    /// Boxed: the engine carries the framebuffer, the enum stays narrow.
    Domain(Box<DomainEngine>),
}

/// ★【P203a】The pure-domain front end: a domain session under the window with no
/// machine under it. ★【P204a】the door-picking state machine that used to live here
/// (which door the next frame goes through, what a death does to the frame loop, which
/// keystroke opens versus restarts) moved to [`sabotage_domain::front_end::Session`],
/// because the web front end needs the **same** answers and 【P162a】's lesson is that two
/// copies of a door-picking loop age apart silently. What stays here is what is genuinely
/// this front end's own: the flat image the shared renderers read, a framebuffer, and the
/// pacing clock's cycle figure.
struct DomainEngine {
    session: Session,
    /// Game frames the session has ridden — the pacing clock's only hand.
    ram: Vec<u8>,
    fb: Vec<u8>,
    /// ★【P212a】One entry per speaker strobe the ridden frames cost, stamped at that
    /// frame's **nominal** boundary (`frames_ridden * DOMAIN_FRAME_CYCLES`). Same shape as
    /// a machine engine's bus stream, so `--wav` needs no engine branch. The stamps are not
    /// bus cycles: the session models sound at frame granularity, so every strobe of a
    /// frame shares one boundary and the synthesizer hears *that* a frame sounded, not the
    /// waveform inside it.
    spkr: Vec<u64>,
    /// Gate for that stream — the same gate `--wav` pulls on the machine engines.
    capture_spkr: bool,
}

impl DomainEngine {
    fn new() -> Self {
        Self {
            session: Session::new(),
            spkr: Vec::new(),
            capture_spkr: false,
            ram: vec![0u8; RAM_IMAGE_SIZE],
            fb: vec![0u8; apple2_render::video::W * apple2_render::video::H * 4],
        }
    }

    fn boot_to_title(&mut self, high: Option<u32>) -> u16 {
        mark(self.session.boot_to_title(high))
    }

    /// ★【P212a】Ride one frame, and when a frame body actually ran, publish its speaker
    /// cost on the nominal clock.
    ///
    /// Counting on `frames()` rather than on this call's return is the load-bearing part:
    /// a parked pass runs no body and leaves `Session::frame_spkr_reads` answering with the
    /// **previous** frame's figure, so a tally keyed on the call would republish one
    /// frame's strobes for every pass the key loop answers.
    fn run_frame(&mut self) -> u16 {
        let before = self.session.frames();
        let boundary = mark(self.session.run_frame());
        let ridden = self.session.frames();
        if self.capture_spkr && ridden > before {
            if let Some(strobes) = self.session.frame_spkr_reads() {
                let stamp = ridden * DOMAIN_FRAME_CYCLES;
                self.spkr.resize(self.spkr.len() + strobes, stamp);
            }
        }
        boundary
    }

    fn key_down(&mut self, ascii: u8) {
        self.session.key_down(ascii);
    }

    fn set_paddle(&mut self, i: usize, v: f64) {
        self.session.set_paddle(i, v);
    }

    fn set_fire(&mut self, pressed: bool) {
        self.session.set_fire(pressed);
    }

    fn render(&mut self) -> &[u8] {
        if self.session.shows_text() {
            if let Some(text) = self.session.text_page() {
                let base = usize::from(TEXT_PAGE_BASE);
                self.ram[base..base + TEXT_PAGE_SIZE].copy_from_slice(text);
            }
            apple2_render::video::render_text(&self.ram, &mut self.fb);
        } else {
            let base = usize::from(HIRES_PAGE_BASE);
            self.ram[base..base + HIRES_PAGE_SIZE].copy_from_slice(self.session.hires_page());
            apple2_render::video::render_hires(&self.ram, &mut self.fb);
        }
        &self.fb
    }
}

/// There is no PC under this engine. A host that already drives a machine backend asks one
/// question of a frame boundary - did a frame body run, or is the key loop answering - so
/// [`Boundary::Parked`] becomes `$4044`, the marker such a host waits on, and nothing more.
fn mark(boundary: Boundary) -> u16 {
    match boundary {
        Boundary::Parked => KEYLOOP,
        Boundary::Frame => 0,
    }
}

impl Game {
    /// ★【P275a】The default core is the domain engine: no 6502, no bus, no cycle
    /// count at runtime. A machine backend is the user's explicit ask — a ROM image
    /// rides the archival machine, and with no image `machine` rides the zero-ROM
    /// semantic machine.
    ///
    /// ★【P337a】Those two machines exist only in an `oracle` build, and saying so is
    /// the honest answer to an ask this build cannot meet — silently handing back the
    /// domain core the user did not ask for is exactly what 【P275a】's "a machine is
    /// asked for ★by name★" rule exists to prevent.
    fn new(rom: Option<&[u8]>, machine: bool) -> Result<Self, Box<dyn std::error::Error>> {
        if !machine {
            return Ok(Game::Domain(Box::new(DomainEngine::new())));
        }
        Self::machine(rom)
    }

    /// ★【P337a】The machine the user asked for, in a build that linked one.
    #[cfg(feature = "oracle")]
    fn machine(rom: Option<&[u8]>) -> Result<Self, Box<dyn std::error::Error>> {
        match rom {
            Some(bytes) => Ok(Game::Rom(Sabotage::from_rom(bytes)?)),
            None => Ok(Game::Semantic(SemanticMachine::new())),
        }
    }

    /// ★【P337a】The same ask in a build that did not: a named failure, never a
    /// substitution.
    #[cfg(not(feature = "oracle"))]
    fn machine(rom: Option<&[u8]>) -> Result<Self, Box<dyn std::error::Error>> {
        let _ = rom;
        Err(ORACLE_NOT_BUILT.into())
    }
    fn boot_to_title(&mut self, high: Option<u32>) -> u16 {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.boot_to_title(high),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.boot_to_title(high),
            Game::Domain(g) => g.boot_to_title(high),
        }
    }
    fn run_frame(&mut self, max_steps: u64) -> u16 {
        // ★【P337a】`max_steps` bounds ★steps★, and steps are a machine idea: in a build
        // without `oracle` only the domain arm is left, and a domain frame has none to
        // bound. Named and set down rather than renamed, because the callers and the
        // `oracle` build both still pass a real budget.
        #[cfg(not(feature = "oracle"))]
        let _ = max_steps;
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.run_frame(max_steps),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.run_frame(max_steps),
            Game::Domain(g) => g.run_frame(),
        }
    }
    fn key_down(&mut self, ascii: u8) {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.key_down(ascii),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.key_down(ascii),
            Game::Domain(g) => g.key_down(ascii),
        }
    }
    fn key_up(&mut self) {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.key_up(),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.key_up(),
            Game::Domain(_) => {}
        }
    }
    fn set_paddle(&mut self, i: usize, v: f64) {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.set_paddle(i, v),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.set_paddle(i, v),
            Game::Domain(g) => g.set_paddle(i, v),
        }
    }
    fn set_fire(&mut self, pressed: bool) {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.set_fire(pressed),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.set_fire(pressed),
            Game::Domain(g) => g.set_fire(pressed),
        }
    }
    fn render(&mut self) -> &[u8] {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.render(),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.render(),
            Game::Domain(g) => g.render(),
        }
    }
    fn high_score(&self) -> u32 {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.high_score(),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.high_score(),
            Game::Domain(g) => g.session.high_score(),
        }
    }
    fn current_score(&self) -> u32 {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.current_score(),
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.current_score(),
            Game::Domain(g) => g.session.score(),
        }
    }
    fn set_capture_spkr(&mut self, enabled: bool) {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.machine.bus.capture_spkr = enabled,
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.bus.capture_spkr = enabled,
            // ★【P212a】The domain engine has a stream to hand over — each ridden
            // frame's strobe count — but no bus to tap, so the stamps are nominal
            // frame boundaries. --wav therefore records rhythm, not timbre (the run
            // warns once up front).
            Game::Domain(g) => g.capture_spkr = enabled,
        }
    }
    fn spkr_toggles(&self) -> &[u64] {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => &g.machine.bus.spkr_toggles,
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => &g.bus.spkr_toggles,
            Game::Domain(g) => &g.spkr,
        }
    }
    fn pc(&self) -> u16 {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.machine.cpu.pc,
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.cpu.pc,
            // The same answer `mark` gives, read as a status instead of as a boundary:
            // a running life is "in the frame loop", anything else is the key loop.
            Game::Domain(g) => {
                if g.session.is_parked() {
                    KEYLOOP
                } else {
                    0
                }
            }
        }
    }
    fn accesses(&self) -> u64 {
        match self {
            #[cfg(feature = "oracle")]
            Game::Rom(g) => g.machine.bus.accesses,
            #[cfg(feature = "oracle")]
            Game::Semantic(g) => g.bus.accesses,
            Game::Domain(g) => g.session.frames() * DOMAIN_FRAME_CYCLES,
        }
    }
}

/// ★【P337a】What a build without the `oracle` feature answers when asked for a
/// machine by name.
#[cfg(not(feature = "oracle"))]
const ORACLE_NOT_BUILT: &str = "this build has no machine backend — rebuild with \
`--features sabotage-native/oracle` to get --machine/--semantic and --rom";

const AUDIO_HZ: u32 = 48_000;

fn write_wav(path: &str, game: &Game) -> io::Result<()> {
    let end_cycle = game.accesses();
    let samples = apple2_render::audio::sample_count(0, end_cycle, CPU_HZ, AUDIO_HZ);
    let mut pcm = vec![0.0f32; samples];
    let mut state = false;
    apple2_render::audio::synthesize(game.spkr_toggles(), 0, end_cycle, &mut state, &mut pcm);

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
    let mut machine_witness = false;
    let mut domain_flag = false;
    let mut headless = false;
    let mut frames = 600u64;
    let mut wav_path: Option<String> = None;
    let mut audio_requested = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{}", usage());
                return Ok(());
            }
            "--semantic" | "--machine" => machine_witness = true,
            "--domain" => domain_flag = true,
            "--headless" => headless = true,
            "--rom" => rom_path = args.next(),
            "--wav" => wav_path = args.next(),
            "--audio" => audio_requested = true,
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
    if machine_witness {
        rom_path = None;
    }
    if domain_flag && rom_path.is_some() {
        return Err("--domain and --rom are mutually exclusive".into());
    }
    if domain_flag {
        eprintln!("note: --domain is kept for compatibility — the domain core has been the default since 【P275a】");
    }
    // ★【P275a】The default flipped: no flag means the domain core. A machine rides
    // only when the user names one — `--machine`/`--semantic`, or a ROM path.
    let machine = machine_witness || rom_path.is_some();
    if audio_requested && headless {
        eprintln!(
            "note: --audio is the live window path; a headless run records sound offline — use --wav instead"
        );
    }
    if !machine && wav_path.is_some() {
        eprintln!(
            "warning: --wav on the domain core places every strobe of a frame at that frame's nominal boundary ({} cycles): the count is the session's reading, the timing is not the board's",
            DOMAIN_FRAME_CYCLES
        );
    }
    let rom = match rom_path.as_deref() {
        Some(path) => Some(fs::read(path).map_err(|e| format!("cannot read ROM {}: {}", path, e))?),
        None => None,
    };

    let high_path = high_score_path();
    let mut game = Game::new(rom.as_deref(), machine)?;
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
            if !machine {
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

    // ★【P287a】Live audio: open the device, arm capture, and anchor the
    // pipeline at the post-boot cycle — the title screen's own sound stays
    // offline (--wav owns the whole-run record). A failure here is a warning,
    // not a dead game: the run continues silently.
    let ring = shared_ring(DEFAULT_RING_SAMPLES);
    let mut live: Option<LiveSound> = None;
    // The stream's owner, kept for the whole loop: dropping the cpal stream
    // stops the sound. The `_` name says "intentionally unread" to the lints
    // while the binding itself lives to scope end — unlike a bare `_`, which
    // would drop the stream the moment it was assigned.
    let mut _live_output: Option<live_audio::LiveOutput> = None;
    if audio_requested {
        match live_audio::try_open(&ring, CPU_HZ) {
            Ok((sound, output)) => {
                game.set_capture_spkr(true);
                if !machine {
                    eprintln!(
                        "warning: --audio on the domain core places every strobe of a frame at that frame's nominal boundary ({} cycles): the rhythm is the session's reading, the timing is not the board's",
                        DOMAIN_FRAME_CYCLES
                    );
                }
                live = Some(sound);
                _live_output = Some(output);
            }
            Err(e) => eprintln!("warning: live audio unavailable: {e} — continuing silently"),
        }
    }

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
            game = Game::new(rom.as_deref(), machine)?;
            game.boot_to_title(load_high_score(&high_path));
            waiting = game.pc() == KEYLOOP;
            paddle = 0.5;
            fire = false;
            clock_cycles = game.accesses();
            last = Instant::now();
            // ★【P287a】A fresh Game carries a fresh bus with capture off —
            // re-arm it, and re-anchor the pipeline at the new life's cycle
            // (its title sound stays offline, exactly like the first start).
            if wav_path.is_some() || live.is_some() {
                game.set_capture_spkr(true);
            }
            if let Some(live) = live.as_mut() {
                live.reset(game.accesses());
            }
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

        // ★【P287a】One pump per window iteration: the bus stream's new
        // toggles become PCM chunks on the ring the callback drains.
        if let Some(live) = live.as_mut() {
            live.pump(game.spkr_toggles(), game.accesses());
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
