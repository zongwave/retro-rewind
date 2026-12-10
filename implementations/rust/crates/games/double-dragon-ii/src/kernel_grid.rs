//! Reader for the `dd2-kernel-grid/v1` golden.
//!
//! This channel is **not** a domain trace. `dd2-trace/v1..v3` is the
//! zero-ROM runtime's frame-by-frame projection of a played tape; this file is
//! a *machine-level routine differential*: the kernel at `$9E38` is executed on
//! the plain 6502 interpreter (a `Machine` with the full ROM image, no compiled
//! fast path, no idiom override) once per input pair over the **whole** domain
//! `(θ,d) ∈ [0,255]²`, from an injected machine state, and the coordinate
//! write-backs are read back as raw 24-bit values.
//!
//! Trust chain (stated where it can be checked, not implied): the CPU core is
//! the one `_tests/_klaus6502.js` validates opcode by opcode, and the same core
//! is what produces the dd2-trace goldens that `machine_xcheck` ties to the
//! oracle. Producer: `workshop/tools/kernel_grid.js`; contract section:
//! `specs/gamediff/README.md`.
//!
//! What the grid can prove and what it cannot: it proves the *numeric law over
//! every input pair* (and, because each point is executed from a rotating start
//! coordinate, that the law does not depend on the coordinate, the slot, the
//! entry flags, or any other zero-page byte — the producer asserts those
//! explicitly). It says nothing about when the kernel runs or who loads `d`;
//! that stays R-MOVE-2/3.

use crate::motion::{coefficients, Coord24};
use std::path::Path;

/// Which of the kernel's five return sites ran. The names are the exit
/// addresses' machine behaviour, recorded per input pair by the producer — the
/// model's quadrant claim is *checked* against this, not assumed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    /// `$9E3F` — `d == 0`, returned before touching a coordinate.
    Early,
    /// `$9ED1` — X adds, Y adds.
    AddAdd,
    /// `$9ED8` — X adds, Y subtracts.
    AddSub,
    /// `$9EDF` — X subtracts, Y subtracts.
    SubSub,
    /// `$9EE6` — X subtracts, Y adds.
    SubAdd,
}

impl Arm {
    /// `(x sign, y sign)` per arm, in exit-address order. Pinned against
    /// [`crate::motion::QUADRANT_X_SIGN`] / [`crate::motion::QUADRANT_Y_SIGN`]
    /// by a test, so the two tables cannot drift apart.
    pub const SIGNS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, -1), (-1, 1)];

    /// The arm the model expects for `θ >> 6` (only meaningful for `d > 0`).
    pub const fn of_quadrant(quadrant: usize) -> Arm {
        match quadrant {
            0 => Arm::AddAdd,
            1 => Arm::AddSub,
            2 => Arm::SubSub,
            _ => Arm::SubAdd,
        }
    }

    /// `θ >> 6` implied by this arm (`Early` has none).
    pub const fn quadrant(self) -> Option<usize> {
        match self {
            Arm::Early => None,
            Arm::AddAdd => Some(0),
            Arm::AddSub => Some(1),
            Arm::SubSub => Some(2),
            Arm::SubAdd => Some(3),
        }
    }

    /// Arm identity as recorded in the golden (`arm` nibble run).
    const fn from_nibble(c: u8) -> Option<Arm> {
        match c {
            b'e' => Some(Arm::Early),
            b'0' => Some(Arm::AddAdd),
            b'1' => Some(Arm::AddSub),
            b'2' => Some(Arm::SubSub),
            b'3' => Some(Arm::SubAdd),
            _ => None,
        }
    }
}

/// The grid's header line: how each point's start coordinate is chosen.
#[derive(Clone, Debug)]
pub struct Head {
    pub contract: String,
    pub routine: String,
    /// Which slot the sweep used (the producer proves the other six agree).
    pub slot: u8,
    pub starts: Vec<u32>,
    pub rom_md5: String,
    /// Address where the producer sampled `$1A`/`$1B` (see [`COEF_AT`]).
    pub coef_at: String,
}

/// Where the producer must have sampled the coefficient pair. The multiply loop
/// consumes `$1A`/`$1B` themselves, so a golden that recorded them at the exit
/// would carry 00/00 for every angle and prove nothing; the reader refuses one.
const COEF_AT: &str = "0x9e67";

/// The selector rules the reader implements. A golden whose header says
/// something else is a contract change, and this reader refuses to guess.
const XSTART_SEL: &str = "starts[d & 15]";
const YSTART_SEL: &str = "starts[(theta + 7) & 15]";

impl Head {
    /// X coordinate the kernel was entered with for distance `d`.
    pub fn xstart(&self, d: usize) -> Coord24 {
        Coord24(self.starts[d % self.starts.len()])
    }

    /// Y coordinate the kernel was entered with at angle `theta`.
    pub fn ystart(&self, theta: usize) -> Coord24 {
        Coord24(self.starts[(theta + 7) % self.starts.len()])
    }
}

/// One angle: the machine's raw write-back values for all 256 distances.
#[derive(Clone, Copy, Debug)]
pub struct GridRow {
    pub theta: u8,
    /// X coordinate after the routine ran (`$80:$77:$A4`), per `d`.
    pub x: [Coord24; 256],
    /// Y coordinate after the routine ran (`$9B:$92:$89`), per `d`.
    pub y: [Coord24; 256],
    /// Which return site ran, per `d`.
    pub arms: [Arm; 256],
    /// `$1A` / `$1B` as the machine held them at the producer's witness point
    /// (`$9E67`: after the `θ & $40` fold, before the shift-multiply consumed
    /// them). Angle-dependent only; `None` when no witness exists — for `d == 0`
    /// the routine returns at `$9E3F` before ever reaching that point, and the
    /// producer proves the `d > 0` columns of one angle all agree.
    pub coefficients: Option<(u8, u8)>,
}

/// The whole grid: header plus 256 rows × 256 points.
#[derive(Clone, Debug)]
pub struct KernelGrid {
    pub head: Head,
    pub rows: Vec<GridRow>,
}

impl KernelGrid {
    pub const POINTS: usize = 256 * 256;

    pub fn row(&self, theta: u8) -> &GridRow {
        &self.rows[theta as usize]
    }

    /// The machine's displacement for one input pair: the raw write-back minus
    /// the start coordinate the producer injected, read as a signed 24-bit
    /// quantity. No model arithmetic is involved.
    pub fn machine_delta(&self, theta: u8, d: u8) -> crate::MotionDelta {
        let row = self.row(theta);
        crate::MotionDelta {
            x: row.x[d as usize].delta_from(self.head.xstart(d as usize)),
            y: row.y[d as usize].delta_from(self.head.ystart(theta as usize)),
        }
    }

    pub fn arm(&self, theta: u8, d: u8) -> Arm {
        self.row(theta).arms[d as usize]
    }

    /// Number of points whose model output differs from the machine.
    pub fn model_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for row in &self.rows {
            for d in 0..=255u8 {
                let got = crate::motion::displacement(row.theta, d);
                let want = self.machine_delta(row.theta, d);
                if got != want {
                    bad.push(format!(
                        "θ={:02x} d={} model={:?} machine={:?}",
                        row.theta, d, got, want
                    ));
                }
            }
        }
        bad
    }

    /// The folded `$1A`/`$1B` pair the machine held at `$9E67`, per angle, vs the
    /// model's [`coefficients`]. Angles whose witness is missing are reported,
    /// not skipped.
    pub fn coefficient_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for row in &self.rows {
            let model = coefficients(row.theta);
            match row.coefficients {
                Some(machine) if machine == model => {}
                Some(machine) => bad.push(format!(
                    "θ={:02x} model=({:02x},{:02x}) machine=({:02x},{:02x})",
                    row.theta, model.0, model.1, machine.0, machine.1
                )),
                None => bad.push(format!("θ={:02x} 缺 $1A/$1B 证人", row.theta)),
            }
        }
        bad
    }
}

fn hex_u32(s: &str) -> u32 {
    u32::from_str_radix(s, 16).expect("golden hex field")
}

/// One byte of the golden, which writes every byte as exactly two hex digits.
/// The length check is not pedantry: the producer first emitted the `$1A`/`$1B`
/// witness as decimal, and reading "255" here as hex silently produced 0x255 →
/// `0x55` instead of failing. Anything that is not two digits is that bug again.
fn hex_byte(s: &str, what: &str) -> u8 {
    assert_eq!(
        s.len(),
        2,
        "{what} must be two hex digits in this golden, got {s:?}"
    );
    hex_u32(s) as u8
}

/// Read the grid golden. Anything malformed is a corrupt golden: panic.
pub fn read_kernel_grid<P: AsRef<Path>>(path: P) -> KernelGrid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("kernel grid golden {} missing: {e}", path.display()));
    let mut head: Option<Head> = None;
    let mut rows: Vec<GridRow> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["rec"].as_str().expect("every line carries rec") {
            "head" => {
                let sel_x = v["xstartSel"].as_str().expect("head.xstartSel");
                let sel_y = v["ystartSel"].as_str().expect("head.ystartSel");
                assert_eq!(sel_x, XSTART_SEL, "golden changed X start selection");
                assert_eq!(sel_y, YSTART_SEL, "golden changed Y start selection");
                let starts: Vec<u32> = v["starts"]
                    .as_array()
                    .expect("head.starts")
                    .iter()
                    .map(|n| n.as_u64().expect("start value") as u32)
                    .collect();
                assert_eq!(starts.len(), 16, "start table is 16 patterns");
                assert!(
                    starts.iter().all(|s| *s <= 0x00ff_ffff),
                    "start values must fit 24 bits"
                );
                head = Some(Head {
                    contract: v["contract"].as_str().expect("head.contract").to_owned(),
                    routine: v["routine"].as_str().expect("head.routine").to_owned(),
                    slot: v["slot"].as_u64().expect("head.slot") as u8,
                    starts,
                    rom_md5: v["romMd5"].as_str().expect("head.romMd5").to_owned(),
                    coef_at: v["coefAt"].as_str().expect("head.coefAt").to_owned(),
                });
                assert_eq!(
                    head.as_ref().unwrap().coef_at,
                    COEF_AT,
                    "coefficient witness must be taken at {COEF_AT}, where the fold \
                     is finished and the multiply has not consumed the operands"
                );
            }
            "grid" => {
                assert!(head.is_some(), "head line must come first");
                let theta = hex_byte(v["th"].as_str().expect("grid.th"), "grid.th");
                let read24 = |run: &str, k: usize| -> Coord24 {
                    let b = run.as_bytes();
                    assert_eq!(b.len(), 256 * 6, "coordinate run is 256 × 3 bytes");
                    let o = k * 6;
                    Coord24::from_trace_bytes(
                        hex_u32(std::str::from_utf8(&b[o..o + 2]).unwrap()) as u8,
                        hex_u32(std::str::from_utf8(&b[o + 2..o + 4]).unwrap()) as u8,
                        hex_u32(std::str::from_utf8(&b[o + 4..o + 6]).unwrap()) as u8,
                    )
                };
                let xr = v["x"].as_str().expect("grid.x");
                let yr = v["y"].as_str().expect("grid.y");
                let armr = v["arm"].as_str().expect("grid.arm");
                assert_eq!(armr.len(), 256, "arm run is one nibble per distance");
                let arms: Vec<Arm> = armr
                    .bytes()
                    .map(|c| Arm::from_nibble(c).expect("arm nibble is e/0/1/2/3"))
                    .collect();
                let coef = match (v["a1a"].as_str(), v["a1b"].as_str()) {
                    (Some(a), Some(b)) if !a.is_empty() => {
                        Some((hex_byte(a, "grid.a1a"), hex_byte(b, "grid.a1b")))
                    }
                    _ => None,
                };
                assert_eq!(
                    theta as usize,
                    rows.len(),
                    "grid rows must arrive in θ order without gaps"
                );
                rows.push(GridRow {
                    theta,
                    x: std::array::from_fn(|k| read24(xr, k)),
                    y: std::array::from_fn(|k| read24(yr, k)),
                    arms: arms.try_into().unwrap(),
                    coefficients: coef,
                });
            }
            other => panic!("unknown golden record {other:?}"),
        }
    }
    let head = head.expect("golden carries a head line");
    assert_eq!(head.contract, "dd2-kernel-grid/v1", "unexpected contract");
    assert_eq!(rows.len(), 256, "golden covers every θ");
    KernelGrid { head, rows }
}

/// Locate the grid golden (env override `DD2_KERNEL_GRID`, else repo-relative).
pub fn default_kernel_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_KERNEL_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_kernel_grid_v1.jsonl")
}
