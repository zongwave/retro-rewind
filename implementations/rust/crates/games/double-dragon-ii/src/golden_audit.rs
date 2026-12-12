//! Golden-data **identity audit** — the audit chain between the JS producer's
//! manifest and CI, with **no rule extension whatsoever**.
//!
//! Every differential in this crate reads golden data that lives *outside* it,
//! under `implementations/js/games/doubledragon_js/workshop/tapes/`. CI reacts
//! when those bytes change, but nothing used to answer the two questions an
//! auditor asks: *which* file was read, and *is it the one we all agree on*.
//! This module answers both, in the Rust crate (never in the JS tree):
//!
//! * [`CHANNELS`] enumerates the golden readers by their real path helpers —
//!   [`resolve`] calls those helpers, so the inventory cannot drift away from
//!   the code that reads.
//! * `golden-manifest.sha256.txt` (see [`default_manifest_path`]) records
//!   path + sha256 + byte count + one sentence on what the data is being used
//!   to prove. `pinned` entries are read by this crate; `unconsumed` entries
//!   are files that sit in an audited directory but that no reader here opens —
//!   registered so they cannot silently join a differential, deliberately not
//!   pinned.
//! * [`audit`] is a pure function over a [`Manifest`] and a [`World`], so every
//!   failure class has its own [`Finding`] and its own test: content hash, byte
//!   count, registered-but-absent, present-but-unregistered, consumed-but-not
//!   pinned, missing claim.
//!
//! Not a rule: no `R-*` name, no phase in [`Game::tick`](crate::Game::tick), no
//! 6502 address participates in any comparison here. A pin proves **identity**
//! only — that the bytes diffed today are the bytes somebody reviewed. It is
//! not evidence that the golden is a correct recording of anything; that claim
//! belongs to the JS producer's evidence documents.
//!
//! Reproduce the manifest with `cargo run --offline -p double-dragon-ii
//! --example regen_golden_manifest -- --write` (or `--check` to only compare).
//! Tests never write it: a re-recorded golden must be re-pinned by a deliberate
//! command and named in the commit message.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

// ---------------------------------------------------------------------------
// SHA-256 (local, dependency-free: this crate adds no dependency, and the
// workspace lock file is not this crate's to touch)
// ---------------------------------------------------------------------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Streaming SHA-256, kept private to this module: it exists to re-compute a
/// golden's identity, nothing else.
struct Sha256 {
    h: [u32; 8],
    block: [u8; 64],
    buffered: usize,
    len: u64,
}

impl Sha256 {
    fn new() -> Self {
        Sha256 {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            block: [0u8; 64],
            buffered: 0,
            len: 0,
        }
    }

    fn push_block(&mut self, b: &[u8]) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
        }
        for i in 16..64 {
            let p = w[i - 15];
            let q = w[i - 2];
            let s0 = p.rotate_right(7) ^ p.rotate_right(18) ^ (p >> 3);
            let s1 = q.rotate_right(17) ^ q.rotate_right(19) ^ (q >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (acc, v) in self.h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *acc = acc.wrapping_add(v);
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.len = self.len.wrapping_add(data.len() as u64);
        if self.buffered > 0 {
            let take = std::cmp::min(64 - self.buffered, data.len());
            self.block[self.buffered..self.buffered + take].copy_from_slice(&data[..take]);
            self.buffered += take;
            data = &data[take..];
            if self.buffered == 64 {
                let block = self.block;
                self.push_block(&block);
                self.buffered = 0;
            }
        }
        while data.len() >= 64 {
            self.push_block(&data[..64]);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.block[..data.len()].copy_from_slice(data);
            self.buffered = data.len();
        }
    }

    fn finish(mut self) -> [u8; 32] {
        let bitlen = self.len.wrapping_mul(8);
        let mut pad = [0u8; 128];
        pad[0] = 0x80;
        // 0x80, then zeros, then the 64-bit length: the total has to land on a
        // block boundary, and the length field needs 8 bytes of room.
        let padlen = if self.buffered <= 55 {
            64 - self.buffered
        } else {
            128 - self.buffered
        };
        pad[padlen - 8..padlen].copy_from_slice(&bitlen.to_be_bytes());
        self.update(&pad[..padlen]);
        debug_assert_eq!(self.buffered, 0);
        let mut out = [0u8; 32];
        for (i, word) in self.h.iter().enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

/// Hex SHA-256 of an in-memory buffer.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut s = Sha256::new();
    s.update(data);
    bytes_to_hex(&s.finish())
}

/// `(hex sha256, byte count)` of a file, read in chunks.
pub fn hash_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut s = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let mut total: u64 = 0;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        s.update(&buf[..n]);
    }
    Ok((bytes_to_hex(&s.finish()), total))
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from_digit((b >> 4) as u32, 16).unwrap());
        out.push(char::from_digit((b & 0xf) as u32, 16).unwrap());
    }
    out
}

// ---------------------------------------------------------------------------
// The inventory: which reader opens which golden
// ---------------------------------------------------------------------------

/// One golden reader in this crate: the path helper it uses, the file that
/// helper must point at, and the test crate that opens it.
#[derive(Debug)]
pub struct Channel {
    /// `<module>::<fn>` — [`resolve`] calls exactly this helper, so the
    /// inventory and the reading code cannot drift apart.
    pub helper: &'static str,
    /// File name the helper must yield. A rename on either side is a finding.
    pub file: &'static str,
    /// Where the file is opened (evidence for the auditor, not a comparison).
    pub reader: &'static str,
}

/// Every golden reader this crate has. Enumerated from the readers, not from a
/// directory listing: `dd2_nest_grid_v1` and `dd2_rowhandler_live_v1` share a
/// file across two channels, so 24 helpers cover 23 distinct files.
pub const CHANNELS: &[Channel] = &[
    Channel {
        helper: "trace::default_trace_path",
        file: "trace_play1.jsonl",
        reader: "tests/trace_golden.rs, tests/model_vs_trace.rs",
    },
    Channel {
        helper: "trace::default_trace_v2_path",
        file: "trace_play1_v2.jsonl",
        reader: "tests/trace_golden.rs, tests/model_vs_trace.rs",
    },
    Channel {
        helper: "trace::default_trace_v3_path",
        file: "trace_play1_v3.jsonl",
        reader: "tests/trace_golden.rs, tests/model_vs_trace.rs",
    },
    Channel {
        helper: "kernel_grid::default_kernel_grid_path",
        file: "dd2_kernel_grid_v1.jsonl",
        reader: "tests/machine_grid.rs",
    },
    Channel {
        helper: "predicate_grid::default_predicate_grid_path",
        file: "dd2_predicate_grid_v1.jsonl",
        reader: "tests/predicate_grid.rs",
    },
    Channel {
        helper: "predicate_grid::default_predicate_live_path",
        file: "dd2_predicate_live_v1.jsonl",
        reader: "tests/predicate_grid.rs",
    },
    Channel {
        helper: "state_pred_grid::default_state_pred_grid_path",
        file: "dd2_state_predicate_grid_v1.jsonl",
        reader: "tests/state_predicate_grid.rs",
    },
    Channel {
        helper: "state_pred_grid::default_state_pred_live_path",
        file: "dd2_state_predicate_live_v1.jsonl",
        reader: "tests/state_predicate_grid.rs",
    },
    Channel {
        helper: "gate_grid::default_gate_grid_path",
        file: "dd2_gate_grid_v1.jsonl",
        reader: "tests/gate_grid.rs",
    },
    Channel {
        helper: "gate_grid::default_gate_live_path",
        file: "dd2_gate_live_v1.jsonl",
        reader: "tests/gate_grid.rs",
    },
    Channel {
        helper: "record_grid::default_record_grid_path",
        file: "dd2_record_grid_v1.jsonl",
        reader: "tests/record_grid.rs",
    },
    Channel {
        helper: "record_grid::default_record_domain_path",
        file: "dd2_record_domain_v1.jsonl",
        reader: "tests/record_grid.rs",
    },
    Channel {
        helper: "hitgate_grid::default_hitgate_grid_path",
        file: "dd2_hitgate_grid_v1.jsonl",
        reader: "tests/hitgate_grid.rs",
    },
    Channel {
        helper: "hitgate_grid::default_hitgate_live_path",
        file: "dd2_hitgate_live_v1.jsonl",
        reader: "tests/hitgate_grid.rs",
    },
    Channel {
        helper: "postgate_grid::default_postgate_grid_path",
        file: "dd2_postgate_grid_v1.jsonl",
        reader: "tests/postgate_grid.rs",
    },
    Channel {
        helper: "postgate_grid::default_postgate_live_path",
        file: "dd2_postgate_live_v1.jsonl",
        reader: "tests/postgate_grid.rs",
    },
    Channel {
        helper: "rowinterp_grid::default_rowinterp_grid_path",
        file: "dd2_rowinterp_grid_v1.jsonl",
        reader: "tests/rowinterp_grid.rs",
    },
    Channel {
        helper: "rowinterp_grid::default_rowinterp_live_path",
        file: "dd2_rowinterp_live_v1.jsonl",
        reader: "tests/rowinterp_grid.rs",
    },
    Channel {
        helper: "advtail_grid::default_advtail_grid_path",
        file: "dd2_advtail_grid_v1.jsonl",
        reader: "tests/advtail_grid.rs",
    },
    Channel {
        helper: "advtail_grid::default_advtail_live_path",
        file: "dd2_advtail_live_v1.jsonl",
        reader: "tests/advtail_grid.rs",
    },
    Channel {
        helper: "rowhandler_grid::default_grid_path",
        file: "dd2_rowhandler_grid_v1.jsonl",
        reader: "tests/rowhandler_grid.rs",
    },
    Channel {
        helper: "rowhandler_grid::default_live_path",
        file: "dd2_rowhandler_live_v1.jsonl",
        reader: "tests/rowhandler_grid.rs",
    },
    Channel {
        helper: "nest_grid::default_grid_path",
        file: "dd2_nest_grid_v1.jsonl",
        reader: "tests/nest_grid.rs",
    },
    Channel {
        helper: "nest_grid::default_cross_path",
        file: "dd2_rowhandler_live_v1.jsonl",
        reader: "tests/nest_grid.rs",
    },
];

/// The path helpers an override would redirect, i.e. the ones that would let a
/// run audit a different world than the manifest describes. The audit refuses
/// to run while any of them is set.
pub const OVERRIDE_ENV_VARS: &[&str] = &[
    "DD2_TRACE",
    "DD2_TRACE_V2",
    "DD2_TRACE_V3",
    "DD2_KERNEL_GRID",
    "DD2_PREDICATE_GRID",
    "DD2_PREDICATE_LIVE",
    "DD2_STATE_PRED_GRID",
    "DD2_STATE_PRED_LIVE",
    "DD2_GATE_GRID",
    "DD2_GATE_LIVE",
    "DD2_RECORD_GRID",
    "DD2_RECORD_DOMAIN",
    "DD2_HITGATE_GRID",
    "DD2_HITGATE_LIVE",
    "DD2_POSTGATE_GRID",
    "DD2_POSTGATE_LIVE",
    "DD2_ROWINTERP_GRID",
    "DD2_ROWINTERP_LIVE",
    "DD2_ADVTAIL_GRID",
    "DD2_ADVTAIL_LIVE",
    "DD2_ROWHANDLER_GRID",
    "DD2_ROWHANDLER_LIVE",
];

/// Extensions this crate's readers open. Everything else in an audited
/// directory (`.json` input tapes, `.bin` images, `.gate.txt` producer notes,
/// subdirectories) is outside this audit; a new extension means a new reader
/// and belongs to whichever batch adds it.
pub const AUDITED_EXTENSIONS: &[&str] = &["jsonl"];

/// Call the real helper. `None` for an unknown name, which the inventory test
/// treats as a finding rather than a silent skip.
pub fn resolve(helper: &str) -> Option<PathBuf> {
    use crate::{
        advtail_grid, gate_grid, hitgate_grid, kernel_grid, nest_grid, postgate_grid,
        predicate_grid, record_grid, rowhandler_grid, rowinterp_grid, state_pred_grid, trace,
    };
    Some(match helper {
        "trace::default_trace_path" => trace::default_trace_path(),
        "trace::default_trace_v2_path" => trace::default_trace_v2_path(),
        "trace::default_trace_v3_path" => trace::default_trace_v3_path(),
        "kernel_grid::default_kernel_grid_path" => kernel_grid::default_kernel_grid_path(),
        "predicate_grid::default_predicate_grid_path" => {
            predicate_grid::default_predicate_grid_path()
        }
        "predicate_grid::default_predicate_live_path" => {
            predicate_grid::default_predicate_live_path()
        }
        "state_pred_grid::default_state_pred_grid_path" => {
            state_pred_grid::default_state_pred_grid_path()
        }
        "state_pred_grid::default_state_pred_live_path" => {
            state_pred_grid::default_state_pred_live_path()
        }
        "gate_grid::default_gate_grid_path" => gate_grid::default_gate_grid_path(),
        "gate_grid::default_gate_live_path" => gate_grid::default_gate_live_path(),
        "record_grid::default_record_grid_path" => record_grid::default_record_grid_path(),
        "record_grid::default_record_domain_path" => record_grid::default_record_domain_path(),
        "hitgate_grid::default_hitgate_grid_path" => hitgate_grid::default_hitgate_grid_path(),
        "hitgate_grid::default_hitgate_live_path" => hitgate_grid::default_hitgate_live_path(),
        "postgate_grid::default_postgate_grid_path" => postgate_grid::default_postgate_grid_path(),
        "postgate_grid::default_postgate_live_path" => postgate_grid::default_postgate_live_path(),
        "rowinterp_grid::default_rowinterp_grid_path" => {
            rowinterp_grid::default_rowinterp_grid_path()
        }
        "rowinterp_grid::default_rowinterp_live_path" => {
            rowinterp_grid::default_rowinterp_live_path()
        }
        "advtail_grid::default_advtail_grid_path" => advtail_grid::default_advtail_grid_path(),
        "advtail_grid::default_advtail_live_path" => advtail_grid::default_advtail_live_path(),
        "rowhandler_grid::default_grid_path" => rowhandler_grid::default_grid_path(),
        "rowhandler_grid::default_live_path" => rowhandler_grid::default_live_path(),
        "nest_grid::default_grid_path" => nest_grid::default_grid_path(),
        "nest_grid::default_cross_path" => nest_grid::default_cross_path(),
        _ => return None,
    })
}

/// Crate directory, from the build, never from the cwd.
pub fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Repository root = five levels above the crate directory
/// (`implementations/rust/crates/games/<this crate>`).
pub fn repo_root() -> PathBuf {
    crate_dir().join("../../../../../")
}

/// The directory the golden live in. Taken from a reader helper rather than
/// restated as a string, so a move of the tapes shows up as a finding.
pub fn tapes_dir() -> PathBuf {
    crate::trace::default_trace_path()
        .parent()
        .expect("a trace helper names a file")
        .to_path_buf()
}

/// Directories scanned for present-but-unregistered golden.
pub fn audited_dirs() -> Vec<PathBuf> {
    vec![tapes_dir()]
}

/// Absolute path -> repository-relative path with `/` separators. Components
/// are collapsed lexically (the helpers build absolute paths from
/// `CARGO_MANIFEST_DIR`, so this is exact even for a file that is absent).
pub fn repo_relative(path: &Path) -> String {
    normalize(path)
        .strip_prefix(normalize(&repo_root()))
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"))
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Repo-relative path of every file a channel reads (duplicates kept: two
/// channels may legitimately share one file).
pub fn consumed_relative_paths() -> Vec<String> {
    let mut out: Vec<String> = CHANNELS
        .iter()
        .filter_map(|c| resolve(c.helper).map(|p| repo_relative(&p)))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Any override that would redirect a reader.
pub fn active_overrides() -> Vec<&'static str> {
    OVERRIDE_ENV_VARS
        .iter()
        .copied()
        .filter(|k| std::env::var_os(k).is_some())
        .collect()
}

// ---------------------------------------------------------------------------
// The manifest
// ---------------------------------------------------------------------------

/// Whether a registered file is read by this crate (and therefore pinned).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Read by a reader in this crate: sha256 and byte count are compared.
    Pinned,
    /// Present in an audited directory, read by nobody here: registered, not
    /// compared.
    Unconsumed,
}

/// One manifest line plus its `#claim:`/`#note:` sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    /// Repository-relative path, `/` separators.
    pub path: String,
    /// Lowercase hex sha256; empty for [`Kind::Unconsumed`].
    pub sha256: String,
    /// Byte count; `None` for [`Kind::Unconsumed`].
    pub bytes: Option<u64>,
    /// `#claim:` (pinned) or `#note:` (unconsumed): what this data proves.
    pub note: String,
}

impl Entry {
    fn line(&self) -> String {
        match self.kind {
            Kind::Pinned => format!(
                "pinned {} {} {}",
                self.sha256,
                self.bytes.expect("a pinned entry pins a byte count"),
                self.path
            ),
            Kind::Unconsumed => format!("unconsumed - - {}", self.path),
        }
    }

    fn note_line(&self) -> String {
        match self.kind {
            Kind::Pinned => format!("#claim: {}", self.note),
            Kind::Unconsumed => format!("#note: {}", self.note),
        }
    }
}

/// Pinned entries in order, then unconsumed ones — the rendering order, so a
/// regenerated file diffs cleanly.
#[derive(Debug, Clone, Default)]
pub struct Manifest {
    pub pinned: Vec<Entry>,
    pub unconsumed: Vec<Entry>,
}

impl Manifest {
    pub fn entry(&self, path: &str) -> Option<&Entry> {
        self.pinned
            .iter()
            .chain(self.unconsumed.iter())
            .find(|e| e.path == path)
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.pinned.iter().chain(self.unconsumed.iter())
    }

    /// Parse. Malformed input is an error, never a skipped line: a manifest
    /// that quietly ignores a bad line stops auditing at that line.
    pub fn parse(text: &str) -> Result<Manifest, String> {
        let mut m = Manifest::default();
        // Which entry a following `#claim:`/`#note:` belongs to, tracked by
        // kind and index: peeking at "the last entry of some list" would let a
        // note under an `unconsumed` line land on the last pinned entry.
        let mut last: Option<(Kind, usize)> = None;
        for (i, line) in text.lines().enumerate() {
            let line = line.trim_end();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('#') {
                if let Some(rest) = line
                    .strip_prefix("#claim:")
                    .or_else(|| line.strip_prefix("#note:"))
                {
                    let note = rest.trim().to_string();
                    match last {
                        Some((Kind::Pinned, at)) => m.pinned[at].note = note,
                        Some((Kind::Unconsumed, at)) => m.unconsumed[at].note = note,
                        None => return Err(format!("line {}: claim before any entry", i + 1)),
                    }
                }
                continue;
            }
            let mut it = line.split_whitespace();
            let kind = match it.next() {
                Some("pinned") => Kind::Pinned,
                Some("unconsumed") => Kind::Unconsumed,
                other => {
                    return Err(format!(
                        "line {}: unknown entry kind {other:?} (expected 'pinned' or 'unconsumed')",
                        i + 1
                    ))
                }
            };
            let sha = it
                .next()
                .ok_or_else(|| format!("line {}: missing sha256 field", i + 1))?;
            let bytes = it
                .next()
                .ok_or_else(|| format!("line {}: missing byte-count field", i + 1))?;
            let path = it
                .next()
                .ok_or_else(|| format!("line {}: missing path field", i + 1))?;
            if it.next().is_some() {
                return Err(format!("line {}: too many fields", i + 1));
            }
            let (sha, byte_count) = match kind {
                Kind::Pinned => {
                    if sha.len() != 64
                        || !sha
                            .bytes()
                            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                    {
                        return Err(format!(
                            "line {}: sha256 {sha:?} is not 64 lowercase hex",
                            i + 1
                        ));
                    }
                    let n: u64 = bytes.parse().map_err(|_| {
                        format!("line {}: byte count {bytes:?} is not a number", i + 1)
                    })?;
                    (sha.to_string(), Some(n))
                }
                Kind::Unconsumed => {
                    if sha != "-" || bytes != "-" {
                        return Err(format!(
                            "line {}: an unconsumed entry must carry '-' '-' for sha256/bytes",
                            i + 1
                        ));
                    }
                    (String::new(), None)
                }
            };
            let entry = Entry {
                kind,
                path: path.to_string(),
                sha256: sha,
                bytes: byte_count,
                note: String::new(),
            };
            if m.entry(&entry.path).is_some() {
                return Err(format!(
                    "line {}: {} is registered twice",
                    i + 1,
                    entry.path
                ));
            }
            last = Some((
                kind,
                match kind {
                    Kind::Pinned => {
                        m.pinned.push(entry);
                        m.pinned.len() - 1
                    }
                    Kind::Unconsumed => {
                        m.unconsumed.push(entry);
                        m.unconsumed.len() - 1
                    }
                },
            ));
        }
        Ok(m)
    }

    pub fn load(path: &Path) -> Result<Manifest, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Manifest::parse(&text)
    }

    /// Deterministic rendering: sorted, so two runs over the same data produce
    /// the same bytes and a manifest edit is reviewable as a diff.
    pub fn render(&self) -> String {
        let mut out = String::from(HEADER);
        let mut pinned = self.pinned.clone();
        pinned.sort_by(|a, b| a.path.cmp(&b.path));
        let mut uncons = self.unconsumed.clone();
        uncons.sort_by(|a, b| a.path.cmp(&b.path));
        for group in [pinned, uncons] {
            for e in group {
                out.push_str(&e.line());
                out.push('\n');
                out.push_str(&e.note_line());
                out.push('\n');
            }
        }
        out
    }
}

/// Header of a generated manifest: how to regenerate, how it is checked, and
/// what a pin does *not* mean.
pub const HEADER: &str = "\
# dd2 golden data manifest — the identity of every byte the Rust domain
# differential reads.
#
# Regenerate:  cargo run --offline -p double-dragon-ii --example regen_golden_manifest -- --write
# Compare:     cargo run --offline -p double-dragon-ii --example regen_golden_manifest -- --check
# Audited by:  cargo test -p double-dragon-ii --offline --test golden_audit
#
# Layout, one file at a time:
#   pinned      <sha256> <bytes> <repo-relative-path>
#   unconsumed  -        -      <repo-relative-path>
# followed by '#claim: <one sentence>' for pinned, '#note: <one sentence>' for
# unconsumed. A claim is written by hand: the generator copies an existing one
# and never invents a new one (a new path comes out as TODO-CLAIM and fails).
#
# pinned = a reader in this crate opens the file (golden_audit::CHANNELS) and
# the sha256/byte pair below is re-computed by tests/golden_audit.rs.
# unconsumed = the file sits in an audited directory but no reader here opens
# it; registered so it cannot join a differential unnoticed, not pinned.
#
# A pin proves IDENTITY, not correctness: it says the bytes diffed today are
# the bytes somebody reviewed. Whether the recording is a faithful account of
# the original program is a claim of the JS producer's evidence documents.
#
# Re-recording a golden is a deliberate act: re-run the generator with --write,
# rewrite the affected claim, and name the golden in the commit message.
# No test ever rewrites this file.
";

/// Where the manifest lives — on the Rust side, never in the JS tree.
pub fn default_manifest_path() -> PathBuf {
    crate_dir().join("golden-manifest.sha256.txt")
}

// ---------------------------------------------------------------------------
// The world the manifest is compared against
// ---------------------------------------------------------------------------

/// What is actually on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub bytes: u64,
    pub sha256: String,
}

/// The set of audited files present, keyed by repository-relative path. Built
/// by [`probe_world`] from the filesystem, or by hand in the synthetic tests —
/// which is why [`audit`] takes it as data.
#[derive(Debug, Clone, Default)]
pub struct World {
    pub files: BTreeMap<String, Facts>,
}

impl World {
    /// Present-and-correct is the common case in synthetic tests.
    pub fn with_file(mut self, path: &str, sha256: &str, bytes: u64) -> Self {
        self.files.insert(
            path.to_string(),
            Facts {
                bytes,
                sha256: sha256.to_string(),
            },
        );
        self
    }
}

/// Read the real filesystem: hash every audited file in the audited
/// directories, plus anything the manifest registers elsewhere.
pub fn probe_world(manifest: &Manifest) -> Result<World, String> {
    let mut world = World::default();
    let mut candidates: Vec<PathBuf> = Vec::new();
    for dir in audited_dirs() {
        let read =
            std::fs::read_dir(&dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
        for item in read {
            let item = item.map_err(|e| format!("listing {}: {e}", dir.display()))?;
            let path = item.path();
            let is_file = item
                .file_type()
                .map_err(|e| format!("{}: {e}", path.display()))?
                .is_file();
            if !is_file {
                continue;
            }
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_string();
            if AUDITED_EXTENSIONS.contains(&extension.as_str()) {
                candidates.push(path);
            }
        }
    }
    for entry in manifest.entries() {
        let absolute = normalize(&repo_root()).join(&entry.path);
        if !candidates.iter().any(|p| repo_relative(p) == entry.path) && absolute.is_file() {
            candidates.push(absolute);
        }
    }
    for path in candidates {
        let (sha256, bytes) =
            hash_file(&path).map_err(|e| format!("cannot hash {}: {e}", path.display()))?;
        world
            .files
            .insert(repo_relative(&path), Facts { bytes, sha256 });
    }
    Ok(world)
}

// ---------------------------------------------------------------------------
// The audit
// ---------------------------------------------------------------------------

/// One way the data and its identity record can disagree. Each class has its
/// own test, so no single assertion can cover for another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// The bytes changed: recorded sha256 != computed sha256.
    HashMismatch {
        path: String,
        want: String,
        got: String,
    },
    /// The length changed: recorded byte count != actual byte count.
    SizeMismatch { path: String, want: u64, got: u64 },
    /// Registered in the manifest, absent from disk.
    Missing { path: String },
    /// On disk with an audited extension, absent from the manifest.
    Unregistered { path: String },
    /// A reader in this crate opens it, but it is not `pinned`.
    NotPinned { path: String, helper: &'static str },
    /// A pinned entry does not say what the data proves.
    MissingClaim { path: String },
    /// A path no longer sits in an audited directory: the directory set has to
    /// grow before this file can be audited again.
    OffAuditDirectory { path: String },
    /// A channel helper no longer points at the file the inventory names.
    HelperDrift {
        helper: &'static str,
        expected: String,
        got: String,
    },
}

impl Finding {
    /// Message used in every audit assertion failure.
    pub fn describe(&self) -> String {
        match self {
            Finding::HashMismatch { path, want, got } => {
                format!("content changed: {path} is {got}, manifest says {want}")
            }
            Finding::SizeMismatch { path, want, got } => {
                format!("size changed: {path} is {got} bytes, manifest says {want}")
            }
            Finding::Missing { path } => {
                format!("registered but absent: {path} is in the manifest and not on disk")
            }
            Finding::Unregistered { path } => {
                format!("unregistered data: {path} is on disk and not in the manifest")
            }
            Finding::NotPinned { path, helper } => {
                format!("{path} is read by {helper} but is not pinned in the manifest")
            }
            Finding::MissingClaim { path } => {
                format!("{path} is pinned without a claim: write the one sentence saying what it proves")
            }
            Finding::OffAuditDirectory { path } => format!(
                "{path} is outside the audited directories ({})",
                audited_dirs()
                    .iter()
                    .map(|d| repo_relative(d))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Finding::HelperDrift {
                helper,
                expected,
                got,
            } => format!("{helper} now yields {got}, the inventory names {expected}"),
        }
    }
}

/// Compare a manifest against a world. Every *data* fact is passed in, so the
/// synthetic tests inject worlds no filesystem has to produce. The one part
/// that is not injected is the inventory check: it calls the real reader
/// helpers — environment included, which is exactly the point, and exactly why
/// [`audit_live`] refuses to run while any override is set.
///
/// `consumed` is the repo-relative set of files the crate's readers open; the
/// real caller passes [`consumed_relative_paths`].
pub fn audit(manifest: &Manifest, world: &World, consumed: &[String]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let dirs: Vec<PathBuf> = audited_dirs().iter().map(|d| normalize(d)).collect();

    // Inventory vs code: a helper that started pointing somewhere else must not
    // be silently audited under the old file's identity.
    for channel in CHANNELS {
        let got = match resolve(channel.helper) {
            None => {
                findings.push(Finding::HelperDrift {
                    helper: channel.helper,
                    expected: channel.file.to_string(),
                    got: "<helper not found>".to_string(),
                });
                continue;
            }
            Some(p) => p,
        };
        let got_name = got
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default();
        if got_name != channel.file {
            findings.push(Finding::HelperDrift {
                helper: channel.helper,
                expected: channel.file.to_string(),
                got: got_name,
            });
        }
    }

    for entry in manifest.entries() {
        let absolute = normalize(&repo_root()).join(&entry.path);
        if !dirs.iter().any(|d| absolute.starts_with(d)) {
            findings.push(Finding::OffAuditDirectory {
                path: entry.path.clone(),
            });
        }
        let Some(facts) = world.files.get(&entry.path) else {
            findings.push(Finding::Missing {
                path: entry.path.clone(),
            });
            continue;
        };
        if entry.kind == Kind::Pinned {
            if let Some(want) = entry.bytes {
                if want != facts.bytes {
                    findings.push(Finding::SizeMismatch {
                        path: entry.path.clone(),
                        want,
                        got: facts.bytes,
                    });
                }
            }
            if entry.sha256 != facts.sha256 {
                findings.push(Finding::HashMismatch {
                    path: entry.path.clone(),
                    want: entry.sha256.clone(),
                    got: facts.sha256.clone(),
                });
            }
            let claim = entry.note.trim();
            if claim.is_empty() || claim.contains("TODO-CLAIM") {
                findings.push(Finding::MissingClaim {
                    path: entry.path.clone(),
                });
            }
        }
    }

    for path in world.files.keys() {
        if manifest.entry(path).is_none() {
            findings.push(Finding::Unregistered { path: path.clone() });
        }
    }

    for path in consumed {
        match manifest.entry(path) {
            None => findings.push(Finding::NotPinned {
                path: path.clone(),
                helper: helper_for(path).unwrap_or("<unknown>"),
            }),
            Some(e) if e.kind != Kind::Pinned => findings.push(Finding::NotPinned {
                path: path.clone(),
                helper: helper_for(path).unwrap_or("<unknown>"),
            }),
            Some(_) => {}
        }
    }

    findings
}

/// The channel(s) that read a file, for failure messages.
pub fn helper_for(path: &str) -> Option<&'static str> {
    let name = Path::new(path)
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_default();
    CHANNELS.iter().find(|c| c.file == name).map(|c| c.helper)
}

/// The real audit: manifest on disk against the filesystem, refusing to run on
/// an overridden world.
pub fn audit_live() -> Vec<String> {
    let overrides = active_overrides();
    if !overrides.is_empty() {
        return vec![format!(
            "refusing to audit a redirected world: {} point(s) the reader helpers somewhere else",
            overrides.join(", ")
        )];
    }
    let manifest = match Manifest::load(&default_manifest_path()) {
        Ok(m) => m,
        Err(e) => return vec![e],
    };
    match probe_world(&manifest) {
        Ok(world) => audit(&manifest, &world, &consumed_relative_paths())
            .iter()
            .map(Finding::describe)
            .collect(),
        Err(e) => vec![e],
    }
}
