//! The forensic line's **input-byte channel** (`dd2-e0-channel/v1`, their P5b111),
//! published on three bands. It is here for one measurement and one measurement
//! only: on a byte whose writers include a read-modify-write instruction, what
//! does a row with `pre == post` mean.
//!
//! The byte is `$E0` — the port-1 joypad shift snapshot, the same byte
//! [`crate::domain::Pad`] reaches through [`crate::domain::Pad::hardware_byte`].
//! It is read here as a **counterparty**, never as an input: nothing in this
//! module feeds `Game::tick()`, no phase consumes it, and `R-PAD-1`'s own
//! statements are untouched by anything below. [`crate::golden_audit::E0_WRITE_FORM_ROWS`]
//! says what the reading costs and what it does not buy.
//!
//! Why this byte and not another: their channel records the write-form machinery
//! in its own counters. `W` counts bus writes, `Wfinal` the ones that carry a new
//! value, `Wdummy` the read-backs, and the producer books the pairing as
//! `W - Wfinal == Wdummy == R1 == R2 == rolFinal == windows × 8` — one equal
//! bus write per `rol` execution, eight executions per latch window. That is the
//! exact counter-example the angle window needs: over there every writer is a
//! store, so an equal row is an equal rewrite; over here 44% of the bus writes
//! are equal and none of them is a rewrite.
//!
//! The row stream, because its name misleads. The `flip` lines are not the writes,
//! and not even the writes that changed the byte: they are the writes that moved
//! **bit 4**. Measured on all three bands every row satisfies
//! `bit4(pre) != bit4(post)` (161/161, 669/669, 2221/2221), and the row count per
//! band equals the sum of the producer's per-station `flip4` counters. So the rows
//! are a bit-4 stream while the `sum` counters carry the byte: reading them as this
//! byte's write census would report 161 writes for a byte that took 79,831 bus
//! writes on the same tape.
//!
//! What this file is **not**:
//!   * not a schedule for the input phase. Their P5b85 reading is that the byte
//!     is refreshed on *some* frames only, and their P5b111 §3 refines that to
//!     "a frame the latch window covers"; neither is a cadence this crate may
//!     adopt, and [`crate::domain::PadLatch`]'s `pipeline_due` stays what its own
//!     docs say it is — golden-anchored machine state, not a law;
//!   * not a bit-meaning table. Bit 4 tracking the frame's tape bit 3 is their
//!     reading, with a frame-end caveat attached (53 of 6000 play1 frames do not
//!     match, 18 of them because the debounce ring cleared the bit); no key name
//!     is claimed here, and the input mapping layer that would name one is
//!     unevidenced;
//!   * not a census of writes to `$E0`. The rows are **bit-4 movers**: they omit
//!     the read-backs (booked in `Wdummy`) and every write that left bit 4 alone.
//!     [`E0Channel::flip_forms`] is a control on the classifier: it proves the
//!     classifier is not blind. It is never a denominator for anything.

use crate::angletable::{census_forms, BusWrite, FormCensus};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Schema this reader accepts, checked against `meta.schema`.
pub const E0_CHANNEL_SCHEMA: &str = "dd2-e0-channel/v1";

/// play1 — the band this crate also holds `dd2-trace` goldens for.
pub const BAND_PLAY1: &str = "tape_play1";
/// advL4 — no golden on this side.
pub const BAND_ADVL4: &str = "tape_advL4";
/// fuzz_long — no golden on this side.
pub const BAND_FUZZ_LONG: &str = "tape_fuzz_long";

/// play1.
#[must_use]
pub fn default_e0_channel_play1_path() -> PathBuf {
    channel_path("DD2_E0_CHANNEL_PLAY1", "p111_e0_channel_tape_play1.jsonl")
}

/// advL4.
#[must_use]
pub fn default_e0_channel_advl4_path() -> PathBuf {
    channel_path("DD2_E0_CHANNEL_ADVL4", "p111_e0_channel_tape_advL4.jsonl")
}

/// fuzz_long.
#[must_use]
pub fn default_e0_channel_fuzz_long_path() -> PathBuf {
    channel_path(
        "DD2_E0_CHANNEL_FUZZ_LONG",
        "p111_e0_channel_tape_fuzz_long.jsonl",
    )
}

fn channel_path(var: &str, file: &str) -> PathBuf {
    if let Ok(path) = std::env::var(var) {
        return path.into();
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../../../js/games/doubledragon_js/workshop/evidence/{file}"
    ))
}

/// What the channel's `meta` line recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct E0Meta {
    /// `dd2-e0-channel/v1`.
    pub schema: String,
    /// Band name, e.g. `tape_play1`.
    pub tape: String,
    /// Frame budget the recording ran under. A different budget is a different
    /// set of readings, which is why the tests pin it.
    pub frames: u64,
    /// The tape file the events came from.
    pub from: String,
    /// ROM identity the station labels were decoded against.
    pub rom_md5: String,
    /// The producer's station roster, stringified verbatim: the loader, the
    /// merge store, the debounce ring, the dead branch, the alias clear block.
    /// Names are read, never interpreted.
    pub sites: BTreeMap<String, String>,
}

/// One write to `$E0` that **moved bit 4**.
///
/// The channel row stream is defined by bit 4, not by the byte changing: see
/// the module header calibre paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlipRow {
    /// Frame, as the recorder attributed it.
    pub frame: u64,
    /// Instruction counter at the write.
    pub ic: u64,
    /// Instruction start address of the writer.
    pub ip: String,
    /// The instruction the recorder booked there — what
    /// [`crate::angletable::write_form`] classifies.
    pub txt: String,
    /// Which of the producer's three channels the writer belongs to (`own` /
    /// `alias` / `dead`).
    pub chan: String,
    /// Byte before.
    pub pre: u8,
    /// Byte written.
    pub v: u8,
    /// The producer's own model label for this writer.
    pub model: String,
    /// `X` at the write, when the station is an indexed one.
    ///
    /// ★ Carrying this into a claim needs their P5b130 caveat: inside a compiled
    /// fast-forward block the recorder's `cpu.x` **lags**, so a `zp,X` station's `X` is a
    /// second-class reading — their own tooling attributes such stations with a
    /// `strict + ?(zX)` two-key and only trusts the second level when the pc edge makes
    /// the memory station unique. Nothing in this crate reads this field today; whoever
    /// starts must not read it as "the index this write used" on its own.
    pub x: Option<u8>,
}

impl BusWrite for FlipRow {
    fn txt(&self) -> &str {
        &self.txt
    }
    fn pre(&self) -> u8 {
        self.pre
    }
    fn post(&self) -> u8 {
        self.v
    }
}

/// One station's per-band summary line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationRow {
    /// `ip txt [chan]`, the producer's key.
    pub key: String,
    /// Writes this station made (for a read-modify-write station, executions: the
    /// equal read-back is not counted here, it is what `Wdummy` holds).
    pub fin: u64,
    /// How many of those writes moved bit 4, which is how many rows this station
    /// contributes to [`E0Channel::flips`].
    pub flip4: u64,
    /// Writes that set bits.
    pub up: u64,
    /// Writes that cleared bits.
    pub down: u64,
    /// Channel label.
    pub chan: String,
}

/// One band's whole channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct E0Channel {
    /// The `meta` line.
    pub meta: E0Meta,
    /// Latch windows recorded — the `win` lines, counted not expanded. This is
    /// the count the producer's `windows` counter has to agree with.
    pub windows: u64,
    /// Every write that moved bit 4, in recorded order.
    pub flips: Vec<FlipRow>,
    /// The station summary lines.
    pub stations: Vec<StationRow>,
    /// The producer's `sum` counters, verbatim.
    pub counters: BTreeMap<String, u64>,
    /// The producer's gate verdicts for this recording, e.g. `G2=PASS`.
    pub gates: Vec<String>,
    /// The producer's failure list, which has to stay empty for the readings
    /// below to mean anything.
    pub bad: Vec<String>,
}

impl E0Channel {
    /// One counter, `0` when the producer did not book it — a missing counter is
    /// a change of instrument, so the tests name the key they asked for.
    #[must_use]
    pub fn counter(&self, key: &str) -> u64 {
        self.counters.get(key).copied().unwrap_or_default()
    }

    /// Write-form census over the **bit-4-moving** writes. See the module header:
    /// this is a control on the classifier, not a census of the byte.
    #[must_use]
    pub fn flip_forms(&self) -> FormCensus {
        census_forms(self.flips.iter())
    }

    /// Sum of the producer's per-station `fin` counters: the writes this channel
    /// counts as carrying a value, which is the quantity `Wfinal` books.
    #[must_use]
    pub fn station_fin_total(&self) -> u64 {
        self.stations.iter().map(|s| s.fin).sum()
    }

    /// Sum of the per-station `flip4` counters, which the tests compare against
    /// [`E0Channel::flips`]: row stream and station table must agree on how many
    /// bit-4 movers there were.
    #[must_use]
    pub fn station_flip4_total(&self) -> u64 {
        self.stations.iter().map(|s| s.flip4).sum()
    }

    /// Writes per station, in the producer's key form.
    #[must_use]
    pub fn flips_by_ip(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        for row in &self.flips {
            *out.entry(format!("{} {}", row.ip, row.txt)).or_insert(0) += 1;
        }
        out
    }
}

/// Read one band's channel. Strict, as in the other channel readers: unknown
/// `t`, a missing field, or a schema this reader does not know all panic,
/// because every number here is a pinned number.
#[must_use]
pub fn read_e0_channel<P: AsRef<std::path::Path>>(path: P) -> E0Channel {
    use serde_json::Value;
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: cannot read: {e}", path.display()));
    let mut meta: Option<E0Meta> = None;
    let mut flips = Vec::new();
    let mut stations = Vec::new();
    let mut windows = 0u64;
    let mut counters = BTreeMap::new();
    let mut gates = Vec::new();
    let mut bad = Vec::new();
    for (number, line) in text.lines().filter(|l| !l.is_empty()).enumerate() {
        let where_ = format!("{}: line {}", path.display(), number + 1);
        let v: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{where_}: {e}"));
        let kind = v["t"].as_str().unwrap_or_else(|| panic!("{where_}: no t"));
        let num = |key: &str| -> u64 {
            v.get(key)
                .and_then(Value::as_u64)
                .unwrap_or_else(|| panic!("{where_}: {key} is not an integer"))
        };
        let text_of = |key: &str| -> String {
            v.get(key)
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{where_}: {key} is not a string"))
                .to_string()
        };
        match kind {
            "meta" => {
                let schema = text_of("schema");
                assert_eq!(
                    schema, E0_CHANNEL_SCHEMA,
                    "{where_}: schema {schema} is not {E0_CHANNEL_SCHEMA}"
                );
                let mut sites = BTreeMap::new();
                if let Some(map) = v["sites"].as_object() {
                    for (k, value) in map {
                        let rendered = match value {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        };
                        sites.insert(k.clone(), rendered);
                    }
                }
                meta = Some(E0Meta {
                    schema,
                    tape: text_of("tape"),
                    frames: num("frames"),
                    from: text_of("from"),
                    rom_md5: text_of("romMd5"),
                    sites,
                });
            }
            "win" => windows += 1,
            "flip" => flips.push(FlipRow {
                frame: num("f"),
                ic: num("ic"),
                ip: text_of("ip"),
                txt: text_of("txt"),
                chan: text_of("chan"),
                pre: byte(&v["pre"], "pre", &where_),
                v: byte(&v["v"], "v", &where_),
                model: text_of("model"),
                x: v.get("x").and_then(Value::as_u64).map(|x| {
                    u8::try_from(x).unwrap_or_else(|_| panic!("{where_}: x overflows a byte"))
                }),
            }),
            "station" => stations.push(StationRow {
                key: text_of("key"),
                fin: num("fin"),
                flip4: num("flip4"),
                up: num("up"),
                down: num("down"),
                chan: text_of("chan"),
            }),
            "sum" => {
                for (k, value) in v["counters"]
                    .as_object()
                    .unwrap_or_else(|| panic!("{where_}: sum line carries no counters object"))
                {
                    counters.insert(
                        k.clone(),
                        value
                            .as_u64()
                            .unwrap_or_else(|| panic!("{where_}: counter {k} is not an integer")),
                    );
                }
                gates = v["gates"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|g| {
                                g.as_str()
                                    .unwrap_or_else(|| panic!("{where_}: gate is not a string"))
                                    .to_string()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                bad = v["bad"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|g| {
                                g.as_str()
                                    .unwrap_or_else(|| {
                                        panic!("{where_}: bad entry is not a string")
                                    })
                                    .to_string()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
            other => panic!("{where_}: unknown event kind {other:?}"),
        }
    }
    E0Channel {
        meta: meta.unwrap_or_else(|| panic!("{}: no meta line", path.display())),
        windows,
        flips,
        stations,
        counters,
        gates,
        bad,
    }
}

fn byte(value: &serde_json::Value, key: &str, where_: &str) -> u8 {
    let raw = value
        .as_u64()
        .unwrap_or_else(|| panic!("{where_}: {key} is not an integer"));
    u8::try_from(raw).unwrap_or_else(|_| panic!("{where_}: {key} overflows a byte"))
}
