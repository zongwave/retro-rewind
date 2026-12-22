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
//!   pinned, pinned-but-not-read, missing claim.
//! * The **tick-axis witnesses** at the end of this module go one step further
//!   than identity: they *re-measure* the two trace goldens the differentials
//!   already read ([`AxisRows::read`], [`golden_field_keys`]) and pin what those
//!   measurements say — that no contract field is the logical tick axis, that the
//!   lane-flip input is a **necessary condition** at the segment boundaries, and
//!   that the reads the tick axis still needs are still absent
//!   ([`reconcile_axis_reads`]). Identity says the bytes were reviewed; these say
//!   what the reviewed bytes do and do not make decidable.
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

use crate::trace::{FlowKernel, LoadWrite};
use std::collections::{BTreeMap, BTreeSet};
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
/// directory listing. Two channels share one file (`dd2_nest_grid_v1` and
/// `dd2_rowhandler_live_v1`), so the helper count sits one above the number of
/// distinct files. Most of those files live in an audited directory; the rest are
/// individual files outside it, allow-listed one by one by
/// [`EXTRA_AUDITED_FILES`], which says what that costs.
///
/// No size is quoted in this comment on purpose: the set grows almost every
/// batch, a stale number reads like a fact, and `tests/golden_audit.rs` bounds it.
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
        helper: "trace::default_trace_v4_path",
        file: "trace_play1_v4.jsonl",
        reader: "tests/trace_lineage.rs",
    },
    Channel {
        helper: "trace::default_trace_v5_path",
        file: "trace_play1_v5.jsonl",
        reader: "tests/trace_lineage.rs",
    },
    Channel {
        helper: "trace::default_trace_v6_path",
        file: "trace_play1_v6.jsonl",
        reader: "tests/param_identity.rs, tests/index_channel_audit.rs",
    },
    Channel {
        helper: "dispatch_channel::default_dispatch_channel_play1_path",
        file: "p96_dispatch_channel_tape_play1.jsonl",
        reader: "tests/dispatch_channel_audit.rs",
    },
    Channel {
        helper: "dispatch_channel::default_dispatch_channel_advl4_path",
        file: "p96_dispatch_channel_tape_advL4.jsonl",
        reader: "tests/dispatch_channel_audit.rs",
    },
    Channel {
        helper: "dispatch_channel::default_dispatch_channel_fuzz_long_path",
        file: "p96_dispatch_channel_tape_fuzz_long.jsonl",
        reader: "tests/dispatch_channel_audit.rs",
    },
    Channel {
        helper: "kernel_callers::default_rp_channel_play1_path",
        file: "p98_dist7_rp_channel_tape_play1.jsonl",
        reader: "tests/kernel_caller_audit.rs",
    },
    Channel {
        helper: "kernel_callers::default_rp_channel_advl4_path",
        file: "p98_dist7_rp_channel_tape_advL4.jsonl",
        reader: "tests/kernel_caller_audit.rs",
    },
    Channel {
        helper: "kernel_callers::default_rp_channel_fuzz_long_path",
        file: "p98_dist7_rp_channel_tape_fuzz_long.jsonl",
        reader: "tests/kernel_caller_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_bf_channel_play1_path",
        file: "p101_bf_channel_tape_play1.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_bf_channel_advl4_path",
        file: "p101_bf_channel_tape_advL4.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_bf_channel_fuzz_long_path",
        file: "p101_bf_channel_tape_fuzz_long.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_bf_read_play1_path",
        file: "p104_bf_read_channel_tape_play1.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_bf_read_advl4_path",
        file: "p104_bf_read_channel_tape_advL4.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_bf_read_fuzz_long_path",
        file: "p104_bf_read_channel_tape_fuzz_long.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_c1_identity_play1_path",
        file: "p106_c1_identity_tape_play1.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_c1_identity_advl4_path",
        file: "p106_c1_identity_tape_advL4.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_c1_identity_fuzz_long_path",
        file: "p106_c1_identity_tape_fuzz_long.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_cmpbr_play1_path",
        file: "p107_cmpbr_channel_tape_play1.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_cmpbr_advl4_path",
        file: "p107_cmpbr_channel_tape_advL4.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "bf_branch::default_cmpbr_fuzz_long_path",
        file: "p107_cmpbr_channel_tape_fuzz_long.jsonl",
        reader: "tests/bf_branch_audit.rs",
    },
    Channel {
        helper: "e0_channel::default_e0_channel_play1_path",
        file: "p111_e0_channel_tape_play1.jsonl",
        reader: "tests/write_form_audit.rs",
    },
    Channel {
        helper: "e0_channel::default_e0_channel_advl4_path",
        file: "p111_e0_channel_tape_advL4.jsonl",
        reader: "tests/write_form_audit.rs",
    },
    Channel {
        helper: "e0_channel::default_e0_channel_fuzz_long_path",
        file: "p111_e0_channel_tape_fuzz_long.jsonl",
        reader: "tests/write_form_audit.rs",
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
    Channel {
        helper: "prgimage::default_prg_image_path",
        file: "dd2_source_domain_v1.jsonl",
        reader: "tests/theta_load.rs",
    },
    Channel {
        helper: "angletable::default_theta_bind_advl4_path",
        file: "p89_theta_bind_tape_advL4.jsonl",
        reader: "tests/theta_load.rs",
    },
    Channel {
        helper: "angletable::default_theta_bind_play_l12_path",
        file: "p89_theta_bind_tape_play_l12.jsonl",
        reader: "tests/theta_load.rs",
    },
    Channel {
        helper: "angletable::default_theta_bind_2p_path",
        file: "p89_theta_bind_tape_2p.jsonl",
        reader: "tests/theta_load.rs",
    },
    Channel {
        helper: "hookzero::default_pin_path",
        file: "p81_pin_witness.json",
        reader: "tests/hitgate_grid.rs",
    },
    Channel {
        helper: "hookzero::default_tool_path",
        file: "p81_hislot_intervene.js",
        reader: "tests/hitgate_grid.rs",
    },
    Channel {
        helper: "idiomshell::attract_path",
        file: "attract.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::attrstream_path",
        file: "attrstream.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::banking_path",
        file: "banking.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::camera_path",
        file: "camera.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::cmdstream_path",
        file: "cmdstream.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::conditions_path",
        file: "conditions.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::entities_path",
        file: "entities.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::hudstream_path",
        file: "hudstream.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::input_path",
        file: "input.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::interrupts_path",
        file: "interrupts.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::math_path",
        file: "math.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::ppu_path",
        file: "ppu.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::recordbuf_path",
        file: "recordbuf.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::scenemode_path",
        file: "scenemode.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::scriptcmd_path",
        file: "scriptcmd.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::sprites_path",
        file: "sprites.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::statesvc_path",
        file: "statesvc.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::tables_path",
        file: "tables.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::timing_path",
        file: "timing.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_index_path",
        file: "index.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_shell_path",
        file: "shell.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_machine_path",
        file: "machine.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_trace_tool_path",
        file: "domain_trace.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_hislot_tool_path",
        file: "p81_hislot_intervene.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_bf_stream_tool_path",
        file: "p101_bf_stream.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_p122_runs_path",
        file: "p5b122_runs.json",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_p122_probe_path",
        file: "p5b122_probe_readouts.json",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_p126_runs_path",
        file: "p5b126_runs.json",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "idiomshell::default_cpu_path",
        file: "mos6502.js",
        reader: "src/idiomshell.rs, tests/idiomshell.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_play1_path",
        file: "tape_play1.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_advl4_path",
        file: "tape_advL4.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_fuzz_long_path",
        file: "tape_fuzz_long.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_2p_path",
        file: "tape_2p.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_play_l12_path",
        file: "tape_play_l12.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_l06_path",
        file: "tape_L06.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_tape_bossinj_path",
        file: "p5b113_tape_bossinj_s3.json",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
    Channel {
        helper: "bandprovenance::default_hitgate_recipe_path",
        file: "p5c9_hitgate_grid.md",
        reader: "src/bandprovenance.rs, tests/band_provenance.rs",
    },
];

/// Prefix every path-helper override is named with.
///
/// The guard is built on this prefix, **not** on [`OVERRIDE_ENV_VARS`]: a helper
/// added without registering its variable then cannot smuggle a synthetic file
/// past an audit. P5c57 moved the guard here after measuring that the registry
/// had fallen 18 entry points behind the code (six channel families recorded their
/// path from an env var that was never listed), which is exactly the failure the
/// registry was supposed to catch.
pub const OVERRIDE_PREFIX: &str = "DD2_";

/// The path helpers an override would redirect, i.e. the ones that would let a
/// run audit a different world than the manifest describes. The audit refuses
/// to run while any of them is set.
///
/// This list is a **registry for readers**, not the mechanism: completeness is
/// enforced separately by `an_unregistered_override_cannot_walk_past_the_guard`
/// (tests/golden_audit.rs), which scans this crate's own sources and fails if a
/// `DD2_*` variable is read anywhere without appearing here, or if an entry here
/// is read nowhere.
pub const OVERRIDE_ENV_VARS: &[&str] = &[
    "DD2_TRACE",
    "DD2_TRACE_V2",
    "DD2_TRACE_V3",
    "DD2_TRACE_V4",
    "DD2_TRACE_V5",
    "DD2_TRACE_V6",
    "DD2_P126_RUNS",
    "DD2_CPU",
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
    "DD2_PRG_IMAGE",
    "DD2_THETA_BIND_ADVL4",
    "DD2_THETA_BIND_PLAY_L12",
    "DD2_THETA_BIND_2P",
    "DD2_E0_CHANNEL_PLAY1",
    "DD2_E0_CHANNEL_ADVL4",
    "DD2_E0_CHANNEL_FUZZ_LONG",
    "DD2_BF_CHANNEL_ADVL4",
    "DD2_BF_CHANNEL_FUZZ_LONG",
    "DD2_BF_CHANNEL_PLAY1",
    "DD2_BFREAD_CHANNEL_ADVL4",
    "DD2_BFREAD_CHANNEL_FUZZ_LONG",
    "DD2_BFREAD_CHANNEL_PLAY1",
    "DD2_C1IDENTITY_ADVL4",
    "DD2_C1IDENTITY_FUZZ_LONG",
    "DD2_C1IDENTITY_PLAY1",
    "DD2_CMPBR_ADVL4",
    "DD2_CMPBR_FUZZ_LONG",
    "DD2_CMPBR_PLAY1",
    "DD2_DISPATCH_CHANNEL_ADVL4",
    "DD2_DISPATCH_CHANNEL_FUZZ_LONG",
    "DD2_DISPATCH_CHANNEL_PLAY1",
    "DD2_RP_CHANNEL_ADVL4",
    "DD2_RP_CHANNEL_FUZZ_LONG",
    "DD2_RP_CHANNEL_PLAY1",
    "DD2_PIN_WITNESS",
    "DD2_P81_TOOL",
    "DD2_BF_TOOL",
    "DD2_IDIOM_DIR",
    "DD2_IDIOM_SHELL",
    "DD2_IDIOM_MACHINE",
    "DD2_DOMAIN_TRACE",
    "DD2_P122_RUNS",
    "DD2_P122_PROBE",
    "DD2_TAPE_DIR",
    "DD2_HITGATE_RECIPE",
];

/// Extensions this crate's readers open. Everything else in an audited
/// directory (`.bin` images, `.gate.txt` producer notes, subdirectories) is
/// outside this audit; a new extension means a new reader and belongs to
/// whichever batch adds it.
///
/// P5c70 added a reader for the `.json` input tapes and deliberately did **not** widen
/// this list, because widening it would put every `.json` file in `workshop/tapes/`
/// into the audit at once — a producer-boundary change. The cost of that choice is
/// measured, not assumed: the seven tapes those readers open are pinned by identity
/// while remaining invisible to directory discovery, since discovery only matches the
/// extensions below. Read [`EXTRA_AUDITED_FILES`]' P5c70 entry for the same point on
/// the one tape kept outside this directory.
pub const AUDITED_EXTENSIONS: &[&str] = &["jsonl"];

/// Call the real helper. `None` for an unknown name, which the inventory test
/// treats as a finding rather than a silent skip.
pub fn resolve(helper: &str) -> Option<PathBuf> {
    use crate::{
        advtail_grid, angletable, bandprovenance, bf_branch, dispatch_channel, e0_channel,
        gate_grid, hitgate_grid, hookzero, idiomshell, kernel_callers, kernel_grid, nest_grid,
        postgate_grid, predicate_grid, prgimage, record_grid, rowhandler_grid, rowinterp_grid,
        state_pred_grid, trace,
    };
    Some(match helper {
        "bandprovenance::default_tape_play1_path" => bandprovenance::default_tape_play1_path(),
        "bandprovenance::default_tape_advl4_path" => bandprovenance::default_tape_advl4_path(),
        "bandprovenance::default_tape_fuzz_long_path" => {
            bandprovenance::default_tape_fuzz_long_path()
        }
        "bandprovenance::default_tape_2p_path" => bandprovenance::default_tape_2p_path(),
        "bandprovenance::default_tape_play_l12_path" => {
            bandprovenance::default_tape_play_l12_path()
        }
        "bandprovenance::default_tape_l06_path" => bandprovenance::default_tape_l06_path(),
        "bandprovenance::default_tape_bossinj_path" => bandprovenance::default_tape_bossinj_path(),
        "bandprovenance::default_hitgate_recipe_path" => {
            bandprovenance::default_hitgate_recipe_path()
        }
        "trace::default_trace_path" => trace::default_trace_path(),
        "trace::default_trace_v2_path" => trace::default_trace_v2_path(),
        "trace::default_trace_v3_path" => trace::default_trace_v3_path(),
        "trace::default_trace_v4_path" => trace::default_trace_v4_path(),
        "trace::default_trace_v5_path" => trace::default_trace_v5_path(),
        "trace::default_trace_v6_path" => trace::default_trace_v6_path(),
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
        "prgimage::default_prg_image_path" => prgimage::default_prg_image_path(),
        "angletable::default_theta_bind_advl4_path" => angletable::default_theta_bind_advl4_path(),
        "angletable::default_theta_bind_play_l12_path" => {
            angletable::default_theta_bind_play_l12_path()
        }
        "angletable::default_theta_bind_2p_path" => angletable::default_theta_bind_2p_path(),
        "hookzero::default_pin_path" => hookzero::default_pin_path(),
        "hookzero::default_tool_path" => hookzero::default_tool_path(),
        "e0_channel::default_e0_channel_play1_path" => e0_channel::default_e0_channel_play1_path(),
        "e0_channel::default_e0_channel_advl4_path" => e0_channel::default_e0_channel_advl4_path(),
        "e0_channel::default_e0_channel_fuzz_long_path" => {
            e0_channel::default_e0_channel_fuzz_long_path()
        }
        "dispatch_channel::default_dispatch_channel_play1_path" => {
            dispatch_channel::default_dispatch_channel_play1_path()
        }
        "dispatch_channel::default_dispatch_channel_advl4_path" => {
            dispatch_channel::default_dispatch_channel_advl4_path()
        }
        "dispatch_channel::default_dispatch_channel_fuzz_long_path" => {
            dispatch_channel::default_dispatch_channel_fuzz_long_path()
        }
        "kernel_callers::default_rp_channel_play1_path" => {
            kernel_callers::default_rp_channel_play1_path()
        }
        "kernel_callers::default_rp_channel_advl4_path" => {
            kernel_callers::default_rp_channel_advl4_path()
        }
        "kernel_callers::default_rp_channel_fuzz_long_path" => {
            kernel_callers::default_rp_channel_fuzz_long_path()
        }
        "bf_branch::default_bf_channel_play1_path" => bf_branch::default_bf_channel_play1_path(),
        "bf_branch::default_bf_channel_advl4_path" => bf_branch::default_bf_channel_advl4_path(),
        "bf_branch::default_bf_channel_fuzz_long_path" => {
            bf_branch::default_bf_channel_fuzz_long_path()
        }
        "bf_branch::default_bf_read_play1_path" => bf_branch::default_bf_read_play1_path(),
        "bf_branch::default_bf_read_advl4_path" => bf_branch::default_bf_read_advl4_path(),
        "bf_branch::default_bf_read_fuzz_long_path" => bf_branch::default_bf_read_fuzz_long_path(),
        "bf_branch::default_c1_identity_play1_path" => bf_branch::default_c1_identity_play1_path(),
        "bf_branch::default_c1_identity_advl4_path" => bf_branch::default_c1_identity_advl4_path(),
        "bf_branch::default_c1_identity_fuzz_long_path" => {
            bf_branch::default_c1_identity_fuzz_long_path()
        }
        "bf_branch::default_cmpbr_play1_path" => bf_branch::default_cmpbr_play1_path(),
        "bf_branch::default_cmpbr_advl4_path" => bf_branch::default_cmpbr_advl4_path(),
        "bf_branch::default_cmpbr_fuzz_long_path" => bf_branch::default_cmpbr_fuzz_long_path(),
        "idiomshell::attract_path" => idiomshell::attract_path(),
        "idiomshell::attrstream_path" => idiomshell::attrstream_path(),
        "idiomshell::banking_path" => idiomshell::banking_path(),
        "idiomshell::camera_path" => idiomshell::camera_path(),
        "idiomshell::cmdstream_path" => idiomshell::cmdstream_path(),
        "idiomshell::conditions_path" => idiomshell::conditions_path(),
        "idiomshell::entities_path" => idiomshell::entities_path(),
        "idiomshell::hudstream_path" => idiomshell::hudstream_path(),
        "idiomshell::input_path" => idiomshell::input_path(),
        "idiomshell::interrupts_path" => idiomshell::interrupts_path(),
        "idiomshell::math_path" => idiomshell::math_path(),
        "idiomshell::ppu_path" => idiomshell::ppu_path(),
        "idiomshell::recordbuf_path" => idiomshell::recordbuf_path(),
        "idiomshell::scenemode_path" => idiomshell::scenemode_path(),
        "idiomshell::scriptcmd_path" => idiomshell::scriptcmd_path(),
        "idiomshell::sprites_path" => idiomshell::sprites_path(),
        "idiomshell::statesvc_path" => idiomshell::statesvc_path(),
        "idiomshell::tables_path" => idiomshell::tables_path(),
        "idiomshell::timing_path" => idiomshell::timing_path(),
        "idiomshell::default_index_path" => idiomshell::default_index_path(),
        "idiomshell::default_shell_path" => idiomshell::default_shell_path(),
        "idiomshell::default_machine_path" => idiomshell::default_machine_path(),
        "idiomshell::default_trace_tool_path" => idiomshell::default_trace_tool_path(),
        "idiomshell::default_hislot_tool_path" => idiomshell::default_hislot_tool_path(),
        "idiomshell::default_bf_stream_tool_path" => idiomshell::default_bf_stream_tool_path(),
        "idiomshell::default_p122_runs_path" => idiomshell::default_p122_runs_path(),
        "idiomshell::default_p122_probe_path" => idiomshell::default_p122_probe_path(),
        "idiomshell::default_p126_runs_path" => idiomshell::default_p126_runs_path(),
        "idiomshell::default_cpu_path" => idiomshell::default_cpu_path(),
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

/// Individual files **outside** the audited directories — or inside one, at an
/// extension [`AUDITED_EXTENSIONS`] does not look for — that readers here open
/// anyway, by repository-relative path.
///
/// This is a deliberate, and deliberately small, downgrade of the audit, so the
/// trade is written out rather than buried:
///
///   * what it keeps: the sha256, the byte count, the `#claim:` sentence, and the
///     rule that a reader whose file is not `pinned` is a finding. A whitelisted
///     file that changes byte-for-byte is still caught, and one that goes missing
///     is still caught;
///   * what it loses: a file that appears *next to* a whitelisted one is **not**
///     reported. Directory discovery (`Unregistered`) is bounded by
///     [`audited_dirs`], and widening that set is a producer-boundary change this
///     batch does not make;
///   * what stops it becoming a free parking lot: every entry must be the file a
///     `CHANNELS` reader resolves to, asserted by
///     `tests/golden_audit.rs::every_allow_listed_file_is_actually_read`.
///
/// The entries are the three bands of the forensic line's theta binding channel,
/// which its P5b86..P5b89 batches publish under `workshop/evidence/` (its
/// evidence folder) rather than `workshop/tapes/` (its golden folder). The
/// producer's choice of folder is not this crate's to change; refusing to read
/// the file at all, or quietly `include_bytes!`-ing it into a test, would both
/// put the bytes outside the audit entirely.
pub const EXTRA_AUDITED_FILES: &[&str] = &[
    "implementations/js/games/doubledragon_js/workshop/evidence/p89_theta_bind_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p89_theta_bind_tape_play_l12.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p89_theta_bind_tape_2p.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p96_dispatch_channel_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p96_dispatch_channel_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p96_dispatch_channel_tape_fuzz_long.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p98_dist7_rp_channel_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p98_dist7_rp_channel_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p98_dist7_rp_channel_tape_fuzz_long.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p101_bf_channel_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p101_bf_channel_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p101_bf_channel_tape_fuzz_long.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p104_bf_read_channel_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p104_bf_read_channel_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p104_bf_read_channel_tape_fuzz_long.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p106_c1_identity_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p106_c1_identity_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p106_c1_identity_tape_fuzz_long.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p107_cmpbr_channel_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p107_cmpbr_channel_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p107_cmpbr_channel_tape_fuzz_long.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p111_e0_channel_tape_play1.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p111_e0_channel_tape_advL4.jsonl",
    "implementations/js/games/doubledragon_js/workshop/evidence/p111_e0_channel_tape_fuzz_long.jsonl",
    // P5c61: the witness pin behind the high-slot zeros, and the instrument that
    // produced it. Both are single files rather than a band stream, and both are
    // named here because auditing a zero depends on them; the directory rule still
    // does not reach this folder, and neither file is a golden anyone re-records.
    "implementations/js/games/doubledragon_js/workshop/evidence/p81_pin_witness.json",
    "implementations/js/games/doubledragon_js/workshop/tools/p81_hislot_intervene.js",
    // P5c62: the idiom layer's own roster. `shell.js` holds the entry-cell bypass,
    // `machine.js` installs a shell on every declared entry cell, `index.js` names
    // the modules whose declarations become shells, and the 19 module files hold
    // the declarations themselves. Together they are the only way to answer "does a
    // shell sit on the cell this count came from", which is a question about the
    // instrument, not about the machine. `domain_trace.js` is here for the same
    // reason as the p81 tool above: the claim is about where its hooks sat.
    "implementations/js/games/doubledragon_js/idiom/attract.js",
    "implementations/js/games/doubledragon_js/idiom/attrstream.js",
    "implementations/js/games/doubledragon_js/idiom/banking.js",
    "implementations/js/games/doubledragon_js/idiom/camera.js",
    "implementations/js/games/doubledragon_js/idiom/cmdstream.js",
    "implementations/js/games/doubledragon_js/idiom/conditions.js",
    "implementations/js/games/doubledragon_js/idiom/entities.js",
    "implementations/js/games/doubledragon_js/idiom/hudstream.js",
    "implementations/js/games/doubledragon_js/idiom/input.js",
    "implementations/js/games/doubledragon_js/idiom/interrupts.js",
    "implementations/js/games/doubledragon_js/idiom/math.js",
    "implementations/js/games/doubledragon_js/idiom/ppu.js",
    "implementations/js/games/doubledragon_js/idiom/recordbuf.js",
    "implementations/js/games/doubledragon_js/idiom/scenemode.js",
    "implementations/js/games/doubledragon_js/idiom/scriptcmd.js",
    "implementations/js/games/doubledragon_js/idiom/sprites.js",
    "implementations/js/games/doubledragon_js/idiom/statesvc.js",
    "implementations/js/games/doubledragon_js/idiom/tables.js",
    "implementations/js/games/doubledragon_js/idiom/timing.js",
    "implementations/js/games/doubledragon_js/idiom/index.js",
    "implementations/js/games/doubledragon_js/idiom/shell.js",
    "implementations/js/games/doubledragon_js/workshop/boards/dd2/machine.js",
    "implementations/js/games/doubledragon_js/workshop/tools/domain_trace.js",
    // P5c75: the producer of the `$BF..$C5` write channel behind A-7's value-domain leg.
    // Audited because that leg's claim ("these seven cells only ever hold 0/1/2/3/30")
    // is a claim about a *recorded trajectory*, and a tool that reads a tape's
    // `[[addr,value],…]` pokes as `w.addr`/`w.value` silently replays the band without
    // any of its external writes. `tape_advL4` carries twelve of them at `$34`.
    "implementations/js/games/doubledragon_js/workshop/tools/p101_bf_stream.js",
    // P5c63: the sweep that measured "was there ever a retirement the hook did not
    // see" across six bands and two windows, and the per-boot readout that says how
    // many times each boot counted. Both are claims about the *instrument* — they are
    // the only in-band witness for "no bypass reading exists" and for the k-fold
    // stacking law — so they are audited per file, like the p81 pin above.
    "implementations/js/games/doubledragon_js/workshop/evidence/p5b122_runs.json",
    "implementations/js/games/doubledragon_js/workshop/evidence/p5b122_probe_readouts.json",
    // P5c67: the sweep that separates the two causes of a retirement the hook did
    // not see (shell re-entry vs the pc an interrupt displaced). The claim is an
    // equation over its columns, so the bytes are the claim. The CPU core is here
    // for the same reason: the second cause exists only while its interrupt
    // sequence emits neither of the two edges a retiring step emits.
    "implementations/js/games/doubledragon_js/workshop/evidence/p5b126_runs.json",
    "implementations/js/machines/cpu/mos6502/mos6502.js",
    // P5c70: the seven **input tapes** — the button/poke/reset recordings the forensic
    // line replays to produce every channel file this crate reads. They are pinned for
    // a reason upstream of every channel pin: a channel's `meta.srcSha` names a tape,
    // and the zeros this crate quotes (`$23` unobserved, `M` band-relative, slots 2..6
    // uncovered, no natural `mode == 6` in six bands) are zeros on the bytes recorded
    // here, not on the channel's own digest. Six sit inside the audited directory and
    // are listed anyway, because directory discovery filters on [`AUDITED_EXTENSIONS`]
    // and a `.json` never matches it: the entry buys the pin, and costs the same thing
    // it buys for every other entry here — a new tape appearing next to these is not
    // reported. That cost is the reason `.json` was not simply added to the extension
    // list, which would have swept every `.json` in the producer's golden folder into
    // the audit at once.
    "implementations/js/games/doubledragon_js/workshop/tapes/tape_play1.json",
    "implementations/js/games/doubledragon_js/workshop/tapes/tape_advL4.json",
    "implementations/js/games/doubledragon_js/workshop/tapes/tape_fuzz_long.json",
    "implementations/js/games/doubledragon_js/workshop/tapes/tape_2p.json",
    "implementations/js/games/doubledragon_js/workshop/tapes/tape_play_l12.json",
    "implementations/js/games/doubledragon_js/workshop/tapes/tape_L06.json",
    "implementations/js/games/doubledragon_js/workshop/evidence/p5b113_tape_bossinj_s3.json",
    // P5c71: the producer's reproduce recipe for the hit-gate live fixture. Read because
    // the fixture's `tape` field is a *filename stem*, not a tape name — see
    // `bandprovenance::recipe_label_bindings`. Costs the same as every entry here: an edit
    // to this document that keeps the three collection lines is invisible to discovery, so
    // only the pin and the parsed lines notice.
    "implementations/js/games/doubledragon_js/workshop/evidence/p5c9_hitgate_grid.md",
];

/// Whether a repository-relative path is allow-listed outside the audited
/// directories. Exact match only: a prefix or a suffix match would let a renamed
/// file inherit its neighbour's exemption.
#[must_use]
pub fn is_extra_audited(path: &str) -> bool {
    EXTRA_AUDITED_FILES.contains(&path)
}

/// The CI job that re-runs this crate, by repository-relative path. The test
/// `every_directory_this_crate_audits_triggers_the_rust_job` opens it (joined to
/// [`repo_root`]): a workflow is a **trigger list**, not golden data, so it gets
/// no [`CHANNELS`] entry and no pin — a pin would prove nothing about a workflow,
/// and what has to be checked is whether the workflow watches anything at all.
pub const CI_WORKFLOW_FILE: &str = ".github/workflows/rust.yml";

/// Repo-relative globs the workflow is *required* to watch: one `<dir>/**` per
/// directory this crate audits. Built from [`audited_dirs`] and
/// [`EXTRA_AUDITED_FILES`] — the same two registries the auditor walks — so a new
/// audited file in a new directory extends the requirement by itself and cannot
/// be watched by CI "by accident".
#[must_use]
pub fn audited_path_globs() -> BTreeSet<String> {
    let mut out: BTreeSet<String> = audited_dirs()
        .iter()
        .map(|dir| format!("{}/{}", repo_relative(dir), "**"))
        .collect();
    for file in EXTRA_AUDITED_FILES {
        let dir = Path::new(file)
            .parent()
            .unwrap_or_else(|| panic!("{file} names no directory"));
        out.insert(format!(
            "{}/{}",
            dir.to_string_lossy().replace('\\', "/"),
            "**"
        ));
    }
    out
}

/// The two `paths:` lists of a workflow's `on:` block, exactly as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CiTriggers {
    /// Patterns under `on.push.paths`.
    pub push: BTreeSet<String>,
    /// Patterns under `on.pull_request.paths`.
    pub pull_request: BTreeSet<String>,
}

impl CiTriggers {
    pub(crate) fn block_mut(&mut self, which: &str) -> &mut BTreeSet<String> {
        match which {
            "push" => &mut self.push,
            _ => &mut self.pull_request,
        }
    }

    /// Patterns of one block by name (`"push"` / `"pull_request"`).
    #[must_use]
    pub fn block(&self, which: &str) -> &BTreeSet<String> {
        match which {
            "push" => &self.push,
            _ => &self.pull_request,
        }
    }
}

/// The blocks this auditor looks at, in report order.
pub const CI_TRIGGER_BLOCKS: [&str; 2] = ["push", "pull_request"];

/// Read the trigger lists out of workflow text. Deliberately small: a `key:` line
/// at two-space indent opens a block, a `paths:` line inside it starts collecting,
/// `- "pattern"` lines are the entries, and any zero-indent line (e.g. `jobs:`)
/// ends the `on:` block. **A workflow written another way parses to two empty
/// sets**, which [`audit_ci`] then reports as every audited directory being
/// silent: an empty parse cannot pass quietly.
#[must_use]
pub fn parse_ci_triggers(text: &str) -> CiTriggers {
    let mut out = CiTriggers::default();
    let mut block: Option<&str> = None;
    let mut in_paths = false;
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') {
            block = None;
            in_paths = false;
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let body = line.trim();
        if indent <= 2 && body.ends_with(':') {
            let name = body.trim_end_matches(':');
            block = if name == "push" {
                Some("push")
            } else if name == "pull_request" {
                Some("pull_request")
            } else {
                None
            };
            in_paths = false;
            continue;
        }
        if indent <= 2 {
            block = None;
            in_paths = false;
            continue;
        }
        if body == "paths:" {
            in_paths = block.is_some();
            continue;
        }
        if in_paths {
            if let Some(item) = body.strip_prefix("- ") {
                if let Some(which) = block {
                    let glob = item.trim().trim_matches('"').to_string();
                    out.block_mut(which).insert(glob);
                }
            } else {
                in_paths = false;
            }
        }
    }
    out
}

/// Which block a pattern came from; needed because the two lists drift apart by
/// editing only one of them (the P5c15 lesson: the tape path had to be added to
/// `push` **and** `pull_request`).
pub fn ci_find_trigger(text: &str, glob: &str) -> Vec<&'static str> {
    let triggers = parse_ci_triggers(text);
    CI_TRIGGER_BLOCKS
        .iter()
        .copied()
        .filter(|which| triggers.block(which).contains(glob))
        .collect()
}

/// One way CI can stay silent about a byte this crate audits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CiFinding {
    /// An audited glob is absent from one of the two trigger lists.
    Silent {
        /// The `<dir>/**` pattern nobody watches.
        glob: String,
        /// Which block is missing it.
        block: &'static str,
    },
    /// The workflow declares no trigger at all for this crate's data.
    NoTriggers,
}

impl CiFinding {
    /// One-line description for failure messages.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            CiFinding::Silent { glob, block } => format!(
                "`{CI_WORKFLOW_FILE}` lists `{glob}` in neither the right shape nor at all:                  a change under that directory re-runs no Rust job, so a re-recorded or edited                  input moves a differential with CI green (missing from `{block}`)"
            ),
            CiFinding::NoTriggers => format!(
                "`{CI_WORKFLOW_FILE}` parsed with no `paths:` entry: the trigger scan saw no                  workflow shape it knows, which must never read as \"everything is watched\""
            ),
        }
    }
}

/// What the workflow's trigger lists say about the directories this crate audits.
#[must_use]
pub fn audit_ci(triggers: &CiTriggers, audited: &BTreeSet<String>) -> Vec<CiFinding> {
    let mut out = Vec::new();
    if triggers.push.is_empty() && triggers.pull_request.is_empty() {
        out.push(CiFinding::NoTriggers);
        return out;
    }
    for glob in audited {
        for which in CI_TRIGGER_BLOCKS {
            if !triggers.block(which).contains(glob) {
                out.push(CiFinding::Silent {
                    glob: glob.clone(),
                    block: which,
                });
            }
        }
    }
    out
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

/// Any override in this process that would redirect a reader.
#[must_use]
pub fn active_overrides() -> Vec<String> {
    overrides_in(std::env::vars_os())
}

/// The pure half of [`active_overrides`]: which keys of a given environment
/// redirect a reader. Anything carrying [`OVERRIDE_PREFIX`] counts, whether or
/// not it appears in [`OVERRIDE_ENV_VARS`] - the registry documents the surface,
/// the prefix guards it. Keys that are not valid UTF-8 cannot name a helper, so
/// they are reported too rather than dropped: an unusual key is not evidence of
/// innocence.
#[must_use]
pub fn overrides_in(
    env: impl Iterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
) -> Vec<String> {
    let mut out: Vec<String> = env
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .filter(|k| k.starts_with(OVERRIDE_PREFIX))
        .collect();
    out.sort();
    out.dedup();
    out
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
    // Allow-listed files are audited by definition, whether or not a manifest
    // happens to mention them yet: the generator has to be able to pin one on
    // its first run, and an entry that goes missing has to reach `Missing`.
    for rel in EXTRA_AUDITED_FILES {
        let absolute = normalize(&repo_root()).join(rel);
        if !candidates.iter().any(|p| repo_relative(p) == *rel) && absolute.is_file() {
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
    /// The manifest pins it, but no reader in this crate opens it any more. The
    /// header's definition of `pinned` is "a reader in this crate opens the file",
    /// and a pin that outlives its reader keeps certifying bytes nobody looks at:
    /// either the reader comes back, or the entry is re-registered `unconsumed`.
    PinnedWithoutReader { path: String },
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
            Finding::PinnedWithoutReader { path } => format!(
                "{path} is pinned but no reader in this crate opens it: a pin means \
                 'a reader opens this file', so bring the reader back or re-register it \
                 unconsumed"
            ),
            Finding::OffAuditDirectory { path } => format!(
                "{path} is outside the audited directories ({}) and outside the                  allow-list of {} single file(s)",
                audited_dirs()
                    .iter()
                    .map(|d| repo_relative(d))
                    .collect::<Vec<_>>()
                    .join(", "),
                EXTRA_AUDITED_FILES.len()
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
        if !dirs.iter().any(|d| absolute.starts_with(d)) && !is_extra_audited(&entry.path) {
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

    // The other direction, which the header promises and this used not to check: a
    // pin whose reader has been deregistered. The generator keeps such a line as long
    // as the file is on disk, so without this leg a dropped reader silently leaves a
    // live-looking identity behind.
    for entry in manifest.entries() {
        if entry.kind == Kind::Pinned && !consumed.iter().any(|path| path == &entry.path) {
            findings.push(Finding::PinnedWithoutReader {
                path: entry.path.clone(),
            });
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

// ---------------------------------------------------------------------------
// The compile-time reader census
// ---------------------------------------------------------------------------
//
// Everything above takes [`CHANNELS`] as *given*, and that is exactly the seam
// P5c16 registered as open: nothing forced a **new** golden reader to appear in
// it. A batch could add a 25th path helper aimed at a directory the scan never
// walks, or at an extension the scan never looks for, and every test in this
// crate would stay green — [`probe_world`] only sees the audited directories,
// and no test ever compared the inventory against the sources.
//
// The census closes that seam by deriving the reader set from the sources
// instead of from somebody remembering it. The test crate embeds every module
// `lib.rs` declares through `include_str!` and hands [`census`] the snapshot;
// [`census`] then
//
//   * compares the snapshot against [`declared_modules`] — a module is compiled
//     only if `lib.rs` names it, so that list is a compile-time fact, and a
//     snapshot that silently falls behind it is a finding rather than a gap —
//     and
//   * extracts every zero-argument `pub fn …() -> PathBuf` from each embedded
//     module with [`path_helpers`], requiring the reader half of the result to
//     equal `CHANNELS`.
//
// A golden reader is therefore *found*, not remembered: adding one to an
// existing module, adding a module, or naming a helper outside the
// `default_*_path` convention each fail the census before they can fail to be
// audited. The naming convention is deliberately **not** the criterion — the
// structural one (zero arguments, returns `PathBuf`) is — otherwise renaming a
// helper would be enough to dodge the audit.
//
// The comparison fails **closed** in both directions: a helper the scanner
// cannot see leaves its `CHANNELS` entry looking phantom, and a helper the
// inventory does not carry shows up unregistered. A weakness in [`path_helpers`]
// or in [`strip_comments_and_literals`] therefore surfaces as a red test, never
// as a silent hole. The scanner is not taken on trust either: it has its own
// test over a probe source with two real signatures and eight rejects — five
// hidden in comments and literals, three with the wrong shape
// (`the_helper_scanner_reads_signatures_not_prose`). That probe is not
// decoration: no file in this crate currently hides a **complete, well-formed**
// signature in a comment, so comment stripping has no witness in the live
// census (measured in P5c17 mutation M6 — disabling it reddens that probe test
// and nothing else). The probe is therefore the only witness that leg has.
//
// Verification plumbing still, **not** a rule: no `R-*` name, no phase in
// [`Game::tick`](crate::Game::tick), no new sampling and no golden touched.

/// The module that performs this audit. It owns path helpers that are *not*
/// golden readers, so it is censused against [`AUDITOR_PATH_HELPERS`] instead
/// of against `CHANNELS`.
pub const AUDITOR_MODULE: &str = "golden_audit";

/// Zero-argument `pub fn …() -> PathBuf` helpers the auditor module may host
/// without being golden readers. Growing this list is a deliberate edit: any
/// other new path helper in this crate is a reader and belongs in `CHANNELS`.
///
/// `evidence_dir` was added here in P5c82, and the distinction it rests on is worth
/// writing next to the entry: the forensic `evidence/` tree is **cited documentation**,
/// the thing a `cites:` string points at, and this module opens it only to verify a hash
/// or read a published table back. It is not an input to any differential. If an evidence
/// file ever became a differential input, the place that gets registered is `CHANNELS` and
/// the golden manifest — not this list.
///
/// `workshop_dir` was added here in P5c84 for the same reason and with the same limit: it exists
/// only so [`w4a5_dispatch_provenance_findings`] can resolve the identities a published file
/// claims for itself (the generator it names, the summarizer, the tape it replayed) and hash
/// them. Nothing in a differential reads through it, and the files it resolves are deliberately
/// **not** pinned — their tools and tapes are theirs to regenerate.
pub const AUDITOR_PATH_HELPERS: &[&str] = &[
    "crate_dir",
    "default_manifest_path",
    "evidence_dir",
    "repo_root",
    "tapes_dir",
    "workshop_dir",
];

/// One `(module, source text)` pair of the compile-time snapshot the test crate
/// builds with `include_str!`.
pub type SourceFile = (&'static str, &'static str);

/// One way the reader set derived from the sources can disagree with the
/// inventory. Each class has its own test, none stands in for another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CensusFinding {
    /// `lib.rs` declares a module the snapshot does not carry, so no reader it
    /// hosts can be seen. The usual cause is a new module added without
    /// extending the snapshot.
    ModuleNotInSnapshot {
        /// Module named in `lib.rs`.
        module: String,
    },
    /// The snapshot carries a module `lib.rs` does not declare: it is never
    /// compiled, so counting its helpers would audit code that does not exist.
    SnapshotModuleNotDeclared {
        /// Module named in the snapshot only.
        module: String,
    },
    /// A path helper in a reader module that `CHANNELS` does not register: a
    /// golden reader nobody audits.
    UnregisteredReader {
        /// `<module>::<fn>`.
        helper: String,
    },
    /// A `CHANNELS` entry with no matching helper in the sources: the inventory
    /// is auditing a reader that has been removed or renamed.
    PhantomChannel {
        /// `<module>::<fn>` as registered.
        helper: String,
    },
    /// A path helper inside the auditor module that the allow-list does not
    /// carry: either a reader in the wrong module, or a new audit helper whose
    /// allow-list entry was never written.
    UnlistedAuditorHelper {
        /// Function name inside [`AUDITOR_MODULE`].
        helper: String,
    },
    /// An [`AUDITOR_PATH_HELPERS`] entry that no longer names a helper.
    StaleAuditorHelper {
        /// Function name no longer present.
        helper: String,
    },
}

impl CensusFinding {
    /// One-line description for failure messages.
    pub fn describe(&self) -> String {
        match self {
            CensusFinding::ModuleNotInSnapshot { module } => format!(
                "module `{module}` is declared in lib.rs but missing from the source snapshot: \
                 the census cannot see any golden reader it hosts"
            ),
            CensusFinding::SnapshotModuleNotDeclared { module } => format!(
                "the source snapshot carries `{module}`, which lib.rs does not declare: it is \
                 not compiled, so its helpers are not readers"
            ),
            CensusFinding::UnregisteredReader { helper } => format!(
                "`{helper}` returns a PathBuf and is not registered in golden_audit::CHANNELS: \
                 a golden reader that no audit covers"
            ),
            CensusFinding::PhantomChannel { helper } => format!(
                "CHANNELS registers `{helper}` but no zero-argument PathBuf helper of that name \
                 exists in the sources any more"
            ),
            CensusFinding::UnlistedAuditorHelper { helper } => format!(
                "`{AUDITOR_MODULE}::{helper}` returns a PathBuf and is not in \
                 AUDITOR_PATH_HELPERS: a reader in the auditor module, or an allow-list entry \
                 that was never written"
            ),
            CensusFinding::StaleAuditorHelper { helper } => format!(
                "AUDITOR_PATH_HELPERS lists `{helper}`, which {AUDITOR_MODULE} no longer defines"
            ),
        }
    }
}

fn is_ident_byte(b: u8) -> bool {
    b == b'_' || b.is_ascii_alphanumeric()
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn ident_end(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && is_ident_byte(b[i]) {
        i += 1;
    }
    i
}

/// Length of the `#` run in a raw-string opener at `i` (where `b[i] == b'r'`),
/// or `None` if this `r` does not start one.
fn raw_string_hashes(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i + 1;
    let mut hashes = 0usize;
    while b.get(j) == Some(&b'#') {
        hashes += 1;
        j += 1;
    }
    if b.get(j) == Some(&b'"') {
        Some(hashes)
    } else {
        None
    }
}

/// Skip a string body starting at `i`, returning the index just past its
/// closing delimiter. `raw` selects the `r#"…"#` form, which has no escapes.
/// An unterminated literal runs to the end of the input, which drops the rest
/// of the file from the census — a false *negative*, and therefore a red
/// `PhantomChannel` for whatever `CHANNELS` still registers. Fail-closed.
fn skip_quoted(b: &[u8], mut i: usize, raw: bool, hashes: usize) -> usize {
    while i < b.len() {
        if !raw && b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] == b'"' {
            let mut k = i + 1;
            let mut seen = 0usize;
            while seen < hashes && b.get(k) == Some(&b'#') {
                k += 1;
                seen += 1;
            }
            if !raw || seen == hashes {
                return k;
            }
        }
        i += 1;
    }
    i
}

/// If `b[i]` opens a char literal, return the index just past its closing
/// quote; when the quote is a lifetime (`'a`, `'static`) or otherwise
/// ambiguous, return `None` so the caller leaves the byte alone.
fn skip_char_literal(b: &[u8], i: usize) -> Option<usize> {
    let mut k = i + 1;
    if b.get(k) == Some(&b'\\') {
        k += 2;
        if b.get(k - 1) == Some(&b'u') {
            while b.get(k).is_some_and(|c| *c != b'}') {
                k += 1;
            }
            k += 1;
        }
    } else {
        k += 1;
    }
    if b.get(k) == Some(&b'\'') {
        Some(k + 1)
    } else {
        None
    }
}

/// Blank out comments, string literals, and char literals so prose that
/// *describes* a signature is not mistaken for one. Block comments nest, as
/// they do in Rust.
///
/// A char literal is consumed only when it parses as one (a `\`-escape or one
/// scalar between the quotes); an ambiguous `'` is read as a lifetime and left
/// alone. The previous version left every `'` alone and justified it wrongly:
/// one `trim_matches` call holding a double-quote char literal desynchronised
/// the string scanner below, which then blanked out every `pub fn` after it. A helper going
/// missing is only a safe `PhantomChannel` when someone notices the blind
/// spot -- this one made the allow-list census red for the wrong reason, and
/// the same desync one line earlier in a reader module would have hidden a
/// real reader instead.
pub fn strip_comments_and_literals(src: &str) -> String {
    let b = src.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        let prev_ident = i > 0 && is_ident_byte(b[i - 1]);
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let mut depth = 1usize;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    i += 2;
                } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(b' ');
        } else if c == b'\'' && !prev_ident {
            match skip_char_literal(b, i) {
                Some(next) => {
                    i = next;
                    out.push(b' ');
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else if c == b'b' && !prev_ident && b.get(i + 1) == Some(&b'\'') {
            match skip_char_literal(b, i + 1) {
                Some(next) => {
                    i = next;
                    out.push(b' ');
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else if c == b'"' {
            i = skip_quoted(b, i + 1, false, 0);
            out.push(b' ');
        } else if c == b'b' && !prev_ident && b.get(i + 1) == Some(&b'"') {
            i = skip_quoted(b, i + 2, false, 0);
            out.push(b' ');
        } else if let Some(hashes) = raw_string_hashes(b, i).filter(|_| !prev_ident) {
            let open = i + 1 + hashes;
            i = skip_quoted(b, open + 1, true, hashes);
            out.push(b' ');
        } else {
            out.push(c);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Module names declared by a `lib.rs`-shaped file: every `mod <name>;`,
/// `pub` or not. A block body (`mod tests { … }`) is not a declaration.
pub fn declared_modules(lib_src: &str) -> Vec<String> {
    let code = strip_comments_and_literals(lib_src);
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 3 <= b.len() {
        let starts = &b[i..i + 3] == b"mod"
            && (i == 0 || !is_ident_byte(b[i - 1]))
            && b.get(i + 3).is_some_and(|c| c.is_ascii_whitespace());
        if starts {
            let start = skip_ws(b, i + 3);
            let end = ident_end(b, start);
            let after = skip_ws(b, end);
            if end > start && b.get(after) == Some(&b';') {
                out.push(String::from_utf8_lossy(&b[start..end]).into_owned());
                i = after + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Does the signature continue `() -> PathBuf` (bare or `std::path::PathBuf`)?
/// `i` must sit on the helper's `(`. Anything with parameters is not a reader
/// helper, and `Option<PathBuf>` / `Vec<PathBuf>` are not path helpers either.
fn returns_path_buf(b: &[u8], paren: usize) -> bool {
    if b.get(paren) != Some(&b'(') {
        return false;
    }
    let close = skip_ws(b, paren + 1);
    if b.get(close) != Some(&b')') {
        return false;
    }
    let arrow = skip_ws(b, close + 1);
    if !b[arrow..].starts_with(b"->") {
        return false;
    }
    let mut i = skip_ws(b, arrow + 2);
    loop {
        let start = i;
        i = ident_end(b, i);
        if i == start {
            return false;
        }
        let next = skip_ws(b, i);
        if b[next..].starts_with(b"::") {
            i = skip_ws(b, next + 2);
            continue;
        }
        return &b[start..i] == b"PathBuf" && b.get(i) != Some(&b'<');
    }
}

/// Every zero-argument `pub fn <name>() -> PathBuf` in one module's source, in
/// file order. This is the census's one structural criterion for "this function
/// hands out the path of a data file": the `default_*_path` naming convention is
/// not required, because a convention can be renamed away and a type cannot.
pub fn path_helpers(src: &str) -> Vec<String> {
    let code = strip_comments_and_literals(src);
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 6 <= b.len() {
        let starts = &b[i..i + 6] == b"pub fn"
            && (i == 0 || !is_ident_byte(b[i - 1]))
            && b.get(i + 6).is_some_and(|c| c.is_ascii_whitespace());
        if starts {
            let start = skip_ws(b, i + 6);
            let end = ident_end(b, start);
            if end > start {
                if returns_path_buf(b, skip_ws(b, end)) {
                    out.push(String::from_utf8_lossy(&b[start..end]).into_owned());
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Derive the reader set from the sources and compare it with the inventory.
/// An empty result is the only acceptable answer for a real snapshot; each
/// finding class has its own test in `tests/golden_audit.rs`.
pub fn census(snapshot: &[SourceFile], lib_src: &str, channels: &[Channel]) -> Vec<CensusFinding> {
    let mut findings = Vec::new();

    let names = declared_modules(lib_src);
    let declared: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    let snapped: BTreeSet<&str> = snapshot.iter().map(|(module, _)| *module).collect();
    for module in declared.difference(&snapped) {
        findings.push(CensusFinding::ModuleNotInSnapshot {
            module: (*module).to_string(),
        });
    }
    for module in snapped.difference(&declared) {
        findings.push(CensusFinding::SnapshotModuleNotDeclared {
            module: (*module).to_string(),
        });
    }

    let mut readers: BTreeSet<String> = BTreeSet::new();
    let mut auditor: BTreeSet<String> = BTreeSet::new();
    for (module, src) in snapshot {
        // Only a module `lib.rs` declares is compiled, so only one is a reader;
        // a snapshot entry lib.rs dropped is already reported above, and
        // counting its helpers as readers would be a false claim.
        if !declared.contains(module) {
            continue;
        }
        for helper in path_helpers(src) {
            if *module == AUDITOR_MODULE {
                auditor.insert(helper);
            } else {
                readers.insert(format!("{module}::{helper}"));
            }
        }
    }

    let registered: BTreeSet<&str> = channels.iter().map(|c| c.helper).collect();
    for helper in &readers {
        if !registered.contains(helper.as_str()) {
            findings.push(CensusFinding::UnregisteredReader {
                helper: helper.clone(),
            });
        }
    }
    for helper in &registered {
        if !readers.contains(*helper) {
            findings.push(CensusFinding::PhantomChannel {
                helper: (*helper).to_string(),
            });
        }
    }
    for helper in &auditor {
        if !AUDITOR_PATH_HELPERS.contains(&helper.as_str()) {
            findings.push(CensusFinding::UnlistedAuditorHelper {
                helper: helper.clone(),
            });
        }
    }
    for helper in AUDITOR_PATH_HELPERS {
        if !auditor.contains(*helper) {
            findings.push(CensusFinding::StaleAuditorHelper {
                helper: (*helper).to_string(),
            });
        }
    }
    findings
}

// ---------------------------------------------------------------------------
// The tick-axis recomputation witnesses
// ---------------------------------------------------------------------------
//
// P5c17 answered a coordination question — *can the logical tick rhythm be
// recomputed from the goldens this crate already reads?* — with a script whose
// numbers then lived in prose. Prose rots: nothing re-runs it, and a re-recorded
// golden changes nothing in it. This section makes the same measurements
// **witnesses CI runs**, reading the same goldens read-only through the very
// path helpers P5c16 pinned, so the bytes measured are bytes whose identity is
// already audited.
//
// Three conclusions, each with its own test class:
//
//   1. **Refutation** (P5c17 A2). None of the candidate proxies available in the
//      contract fields *is* the tick axis. A refutation is pinned the only way it
//      can be: the proxy's own reading (count + gap histogram) is pinned, the
//      forensic authority is pinned, and the two are required to disagree in
//      **both** quantities separately. Green here means "this proxy is
//      measurably not the axis" — never "the axis behaves like this".
//   2. **Necessary condition** (P5c17 A2-1). Inside the band, the lane-flip
//      *input* bit that v2 `pad` does carry starts exactly at the five fast/slow
//      segment boundaries P5b12 §7 tabulates. Necessary only: a frame-end
//      snapshot is not the decision-instant readout (the intervention evidence
//      reads that value at the decision point, which is requirement A-4), so a
//      bit set only briefly inside a frame would be invisible here.
//   3. **Reconciliation sentinel** (P5c17 A1). The reads the tick axis still
//      needs are absent from the contract. It is derived from the JSON keys the
//      goldens *actually carry*, so it trips when sampling lands: a key that
//      nobody registered is a finding, and a registration that leaves the
//      requirement table saying "unsampled" is a finding too.
//
// Deliberately absent: no tick model, no phase in [`Game::tick`](crate::Game::tick),
// no `R-*` name, no new sampling, no golden touched, and no 6502 address in any
// comparison — every address below is a citation in a comment, and the only
// strings the code compares are key names taken verbatim from the golden itself
// (one of which happens to be spelled like an address).
//
// Three look-alike bits stay separate throughout: the slot-motion gate bit
// (`$0730,x` bit 4 = v2 `mflg`), the lane **state** bit (`$35` bit 7 — not
// sampled, requirement A-2), and the lane **flip decision input** (`$E0` bit 4 =
// v2 `pad` byte 0 bit 4). And the two conclusions "that decision input drives the
// fast/slow flip" and "where that input comes from" are **not** merged here either;
// P5b12 §10 lists the second as unproven.

/// Number of slots every per-slot hex field of the golden covers.
pub const AXIS_SLOTS: usize = crate::EntityTable::COUNT;

/// Per-slot byte vector as the golden stores it.
pub type SlotBytes = [u8; AXIS_SLOTS];

/// Selector for one per-slot field of an [`AxisRow`], passed as a function
/// pointer so a witness has to name the field it is measuring.
pub type SlotField = fn(&AxisRow) -> SlotBytes;

/// Inclusive video-frame band the published proxy readings are quoted for: the
/// frame range P5b10 §2.2 gives for the chain entries, so the authority and the
/// proxies are counted over the same frames.
pub const AXIS_BAND: (u64, u64) = (3227, 5599);

/// Lowest frame of the open-ended band the pad-bit witness uses. P5b12 §7's
/// segment table runs to f5999, so an upper bound would silently drop the last
/// of the five segment boundaries.
pub const AXIS_OPEN_BAND_FROM: u64 = 3227;

/// The lane-flip decision input, as sampled in v2 `pad` byte 0 (hardware bit
/// order). One witness only ever asks for this bit.
pub const PAD_FLIP_BIT: u8 = 1 << 4;

/// The slot-motion gate bit of v2 `mflg`. **Not** the bit above, and **not** the
/// lane state bit: three different addresses, three different roles.
pub const MOTION_GATE_BIT: u8 = 1 << 4;

/// The scan-gate bit of v1 `occ`, i.e. bit 7 of `$003C,x`. See the P5c17 A3
/// correction: `occ` *is* that address's seven raw bytes.
pub const SCAN_GATE_BIT: u8 = 1 << 7;

/// One golden row, reduced to the fields a tick-axis reading needs. Fields the
/// v1 golden lacks are simply absent from it, which is why [`AxisRows::read`]
/// refuses a v1 file rather than zero-filling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisRow {
    /// Frame number as the producer numbered it.
    pub frame: u64,
    /// v1 `occ` — one raw byte per slot.
    pub occ: SlotBytes,
    /// v2 `mflg` — one raw byte per slot.
    pub mflg: SlotBytes,
    /// v2 `sflg` — one raw byte per slot.
    pub sflg: SlotBytes,
    /// v2 `beat` — one raw byte per slot.
    pub beat: SlotBytes,
    /// v2 `pad` byte 0: the first pad register, at frame end.
    pub pad0: u8,
    /// The four traced coordinate bytes per slot, in the order
    /// `xlo`, `xhi`, `ylo`, `yhi` — compared as a block, so "nothing moved" means
    /// the integer projection of every slot is untouched.
    pub coords: [SlotBytes; 4],
    /// v3 `mev`: `None` when the file has no such field (a v2 golden), `Some`
    /// with the frame's event stream otherwise.
    pub mev: Option<String>,
}

impl AxisRow {
    /// Field selector: v2 `mflg`.
    pub fn mflg(&self) -> SlotBytes {
        self.mflg
    }

    /// Field selector: v2 `sflg`.
    pub fn sflg(&self) -> SlotBytes {
        self.sflg
    }

    /// Field selector: v2 `beat`.
    pub fn beat(&self) -> SlotBytes {
        self.beat
    }
}

/// Golden rows, as one tick-axis witness reads them.
#[derive(Debug)]
pub struct AxisRows {
    pub rows: Vec<AxisRow>,
}

/// The union of the JSON keys a golden file carries, without decoding a row.
///
/// This is what makes the reconciliation sentinel a witness over **data** rather
/// than over somebody's memory of the contract: new sampling trips it whether or
/// not anyone updates a list. It covers every tier, including v1, which
/// [`AxisRows::read`] deliberately refuses because that tier has no flag fields.
pub fn golden_field_keys(path: &Path) -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut keys = BTreeSet::new();
    for (index, line) in text.lines().filter(|l| !l.is_empty()).enumerate() {
        let value: serde_json::Value = serde_json::from_str(line)
            .map_err(|e| format!("{} line {}: {e}", path.display(), index + 1))?;
        let object = value
            .as_object()
            .ok_or_else(|| format!("{} line {}: not a JSON object", path.display(), index + 1))?;
        keys.extend(object.keys().cloned());
    }
    Ok(keys)
}

/// Hex to bytes, rejecting rather than panicking on a corrupt field.
fn hex_to_bytes(text: &str) -> Result<Vec<u8>, String> {
    if !text.len().is_multiple_of(2) {
        return Err(format!("golden hex field {:?} has odd length", text));
    }
    (0..text.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&text[i..i + 2], 16)
                .map_err(|e| format!("golden hex field {:?} is not hex: {e}", text))
        })
        .collect()
}

fn slot_of(value: &serde_json::Value, key: &str) -> Result<SlotBytes, String> {
    let text = value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| format!("golden row has no string field {key:?}"))?;
    let bytes = hex_to_bytes(text)?;
    bytes.try_into().map_err(|short: Vec<u8>| {
        format!(
            "golden field {:?} carries {} slot bytes, expected {}",
            key,
            short.len(),
            AXIS_SLOTS
        )
    })
}

fn byte_of(value: &serde_json::Value, key: &str, index: usize) -> Result<u8, String> {
    let text = value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| format!("golden row has no string field {key:?}"))?;
    let bytes = hex_to_bytes(text)?;
    bytes
        .get(index)
        .copied()
        .ok_or_else(|| format!("golden field {:?} is shorter than {} bytes", key, index + 1))
}

impl AxisRows {
    /// Read a v2 or v3 trace golden. A malformed row is an error, not a skipped
    /// sample: a witness that silently measures fewer frames would quietly
    /// change its own denominator.
    pub fn read(path: &Path) -> Result<AxisRows, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let mut rows = Vec::new();
        for (index, line) in text.lines().filter(|l| !l.is_empty()).enumerate() {
            let value: serde_json::Value = serde_json::from_str(line)
                .map_err(|e| format!("{} line {}: {e}", path.display(), index + 1))?;
            value.as_object().ok_or_else(|| {
                format!("{} line {}: not a JSON object", path.display(), index + 1)
            })?;
            let frame = value
                .get("f")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| format!("{} line {}: no frame number", path.display(), index + 1))?;
            let mev = match value.get("mev") {
                Some(field) => Some(
                    field
                        .as_str()
                        .ok_or_else(|| {
                            format!("{} line {}: mev is not a string", path.display(), index + 1)
                        })?
                        .to_string(),
                ),
                None => None,
            };
            rows.push(AxisRow {
                frame,
                occ: slot_of(&value, "occ")?,
                mflg: slot_of(&value, "mflg")?,
                sflg: slot_of(&value, "sflg")?,
                beat: slot_of(&value, "beat")?,
                pad0: byte_of(&value, "pad", 0)?,
                coords: [
                    slot_of(&value, "xlo")?,
                    slot_of(&value, "xhi")?,
                    slot_of(&value, "ylo")?,
                    slot_of(&value, "yhi")?,
                ],
                mev,
            });
        }
        Ok(AxisRows { rows })
    }

    /// Rows inside [`AXIS_BAND`], in file order.
    pub fn band(&self) -> Vec<AxisRow> {
        self.rows
            .iter()
            .filter(|row| AXIS_BAND.0 <= row.frame && row.frame <= AXIS_BAND.1)
            .cloned()
            .collect()
    }

    /// Rows at or after [`AXIS_OPEN_BAND_FROM`], with no upper bound.
    pub fn open_band(&self) -> Vec<AxisRow> {
        self.rows
            .iter()
            .filter(|row| row.frame >= AXIS_OPEN_BAND_FROM)
            .cloned()
            .collect()
    }
}

/// Frames where **at least one** slot has `bit` set.
pub fn frames_any_slot_set(rows: &[AxisRow], field: SlotField, bit: u8) -> Vec<u64> {
    rows.iter()
        .filter(|row| field(row).iter().any(|byte| *byte & bit != 0))
        .map(|row| row.frame)
        .collect()
}

/// Frames where **every** slot has `bit` set. Deliberately a second function and
/// not a flag: on this band `any` answers 2373 and `all` answers 0, so a witness
/// that silently swapped the two would still print a plausible-looking reading.
pub fn frames_all_slots_set(rows: &[AxisRow], field: SlotField, bit: u8) -> Vec<u64> {
    rows.iter()
        .filter(|row| field(row).iter().all(|byte| *byte & bit != 0))
        .map(|row| row.frame)
        .collect()
}

/// Frames where the selected per-slot vector differs from the previous row's.
/// "Previous row" means previous row **of the slice passed in**, which is why
/// callers pass a band rather than a whole tape.
pub fn changed_frames(rows: &[AxisRow], field: SlotField) -> Vec<u64> {
    rows.windows(2)
        .filter(|pair| field(&pair[0]) != field(&pair[1]))
        .map(|pair| pair[1].frame)
        .collect()
}

/// Frames where no traced coordinate byte of any slot moved between this row and
/// the previous one.
pub fn frozen_coordinate_frames(rows: &[AxisRow]) -> Vec<u64> {
    rows.windows(2)
        .filter(|pair| pair[0].coords == pair[1].coords)
        .map(|pair| pair[1].frame)
        .collect()
}

/// Frames carrying a `mev` event stream. `kernel_only` additionally requires a
/// kernel-entry token. A file without the field at all (v2) yields no frames: the
/// witnesses pin their counts against a v3 golden, so pointing them at v2 reddens
/// them instead of measuring nothing.
pub fn mev_frames(rows: &[AxisRow], kernel_only: bool) -> Vec<u64> {
    rows.iter()
        .filter(|row| match &row.mev {
            Some(stream) => !stream.is_empty() && (!kernel_only || stream.contains('K')),
            None => false,
        })
        .map(|row| row.frame)
        .collect()
}

/// Frames where `bit` of the frame-end pad byte is set.
pub fn pad_bit_frames(rows: &[AxisRow], bit: u8) -> Vec<u64> {
    rows.iter()
        .filter(|row| row.pad0 & bit != 0)
        .map(|row| row.frame)
        .collect()
}

/// `(0->1, 1->0)` transitions of `bit` between consecutive rows. Each list names
/// the frame whose **frame-end snapshot** first shows the new value, which is
/// exactly why these edges are a necessary condition and not a decision-time
/// measurement.
pub fn pad_bit_edges(rows: &[AxisRow], bit: u8) -> (Vec<u64>, Vec<u64>) {
    let mut rising = Vec::new();
    let mut falling = Vec::new();
    for pair in rows.windows(2) {
        let was = pair[0].pad0 & bit != 0;
        let now = pair[1].pad0 & bit != 0;
        if now && !was {
            rising.push(pair[1].frame);
        } else if was && !now {
            falling.push(pair[1].frame);
        }
    }
    (rising, falling)
}

/// Runs of consecutive frames as `(start, length)` from an increasing list.
pub fn runs_of_consecutive_frames(frames: &[u64]) -> Vec<(u64, usize)> {
    let mut runs: Vec<(u64, usize)> = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let extends = index > 0 && frames[index - 1] + 1 == *frame;
        if extends {
            if let Some(last) = runs.last_mut() {
                last.1 += 1;
            }
        } else {
            runs.push((*frame, 1));
        }
    }
    runs
}

/// Per slot, `(frames with bit set, frames without it)`, in slot order.
pub fn bit_frames_by_slot(rows: &[AxisRow], field: SlotField, bit: u8) -> Vec<(usize, usize)> {
    (0..AXIS_SLOTS)
        .map(|slot| {
            let set = rows
                .iter()
                .filter(|row| field(row)[slot] & bit != 0)
                .count();
            (set, rows.len() - set)
        })
        .collect()
}

/// Which byte values one per-slot field actually took, and where one bit of it
/// ever appeared.
///
/// Deliberately a second reader next to [`bit_frames_by_slot`]: that one answers
/// "how often is this bit set", which on `$003C,x` bit 5 answers "28 samples" and
/// leaves the impression the bit is live state on this band. This one keeps the
/// two facts that make the reading honest — the **domain** the byte took, and
/// whether the set samples are the frames where the whole field reads 0xFF (the
/// value the emulated RAM starts in, which no instruction of the original program
/// wrote; the same origin P5b63 §3 names for `$0446,x`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitDomainReading {
    /// Distinct byte values the field took over the slice, ascending.
    pub values: Vec<u8>,
    /// `(frame, slot)` samples with `bit` set.
    pub set_samples: usize,
    /// Frames carrying at least one such sample, ascending.
    pub set_frames: Vec<u64>,
    /// Frames where **every** slot of the field read 0xFF.
    pub fill_frames: Vec<u64>,
    /// Samples with `bit` set inside `band`.
    pub set_in_band: usize,
}

/// Measure [`BitDomainReading`] for one bit of one field over a slice of rows.
pub fn bit_domain(
    rows: &[AxisRow],
    field: SlotField,
    bit: u8,
    band: (u64, u64),
) -> BitDomainReading {
    let mut values: BTreeSet<u8> = BTreeSet::new();
    let mut set_samples = 0usize;
    let mut set_in_band = 0usize;
    let mut set_frames = Vec::new();
    let mut fill_frames = Vec::new();
    for row in rows {
        let bytes = field(row);
        let mut hits = 0usize;
        for byte in bytes.iter() {
            values.insert(*byte);
            if *byte & bit != 0 {
                hits += 1;
            }
        }
        set_samples += hits;
        if hits > 0 {
            set_frames.push(row.frame);
            if row.frame >= band.0 && row.frame <= band.1 {
                set_in_band += hits;
            }
        }
        if bytes.iter().all(|byte| *byte == 0xff) {
            fill_frames.push(row.frame);
        }
    }
    BitDomainReading {
        values: values.into_iter().collect(),
        set_samples,
        set_frames,
        fill_frames,
        set_in_band,
    }
}

/// One frame-end change of one slot's byte: the frame whose snapshot first shows
/// the new value, what it was on the row before, what it became.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteTransition {
    /// Frame whose **frame-end snapshot** first shows `to`.
    pub frame: u64,
    /// Value on the previous row.
    pub from: u8,
    /// Value on this row.
    pub to: u8,
}

/// Every value change of one per-slot byte field, kept **per slot**, next to the
/// count of changes inside a frame band.
///
/// This is the reader [`bit_domain`] lacks. `bit_domain` answers "which values did
/// this byte ever take", and on `$003C,x` over a whole tape that answer cannot tell
/// a byte the scanner rewrites every frame apart from a byte the program writes
/// twice and then leaves alone — both answer "four values". The per-slot ledger can,
/// and it is the frame-end counterpart of the forensic line's writer ledger
/// (P5b94 §1-§3), whose statement for slot 0 is "one write, then nothing until the
/// tape ends".
///
/// The reach has to stay in one direction: a green ledger is this crate's frame-end
/// channel **agreeing** with that shape, never the writer itself. A byte written and
/// rewritten inside one frame is invisible here, exactly the caveat [`bit_domain`]
/// carries for bit 5, and the golden's writer attribution is the forensic line's,
/// not this reader's.
///
/// `band` filters the **count**, not the scan: the ledger is built over the whole
/// slice, so a change on the band's first frame is still measured against the frame
/// before the band. That is deliberate — [`changed_frames`] takes a pre-sliced
/// window, which makes its first row unauditable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByteTransitionReading {
    /// What each slot read on the first row: the value the ledger counts from.
    pub first: SlotBytes,
    /// Per slot, in slot order, the changes in frame order.
    pub changes: Vec<Vec<ByteTransition>>,
    /// Changes whose frame lies inside the band, summed over slots.
    pub in_band: usize,
}

/// Measure [`ByteTransitionReading`] for one field over rows.
pub fn byte_transitions(
    rows: &[AxisRow],
    field: SlotField,
    band: (u64, u64),
) -> ByteTransitionReading {
    let mut changes: Vec<Vec<ByteTransition>> = (0..AXIS_SLOTS).map(|_| Vec::new()).collect();
    let mut in_band = 0usize;
    for pair in rows.windows(2) {
        let before = field(&pair[0]);
        let after = field(&pair[1]);
        for slot in 0..AXIS_SLOTS {
            if before[slot] == after[slot] {
                continue;
            }
            let frame = pair[1].frame;
            changes[slot].push(ByteTransition {
                frame,
                from: before[slot],
                to: after[slot],
            });
            if frame >= band.0 && frame <= band.1 {
                in_band += 1;
            }
        }
    }
    ByteTransitionReading {
        first: rows.first().map(field).unwrap_or([0; AXIS_SLOTS]),
        changes,
        in_band,
    }
}

/// Histogram of the gaps between consecutive frames of an increasing list: the
/// quantity a candidate tick axis has to reproduce, next to its frame count.
pub fn gap_histogram(frames: &[u64]) -> BTreeMap<u64, usize> {
    let mut hist = BTreeMap::new();
    for pair in frames.windows(2) {
        *hist.entry(pair[1] - pair[0]).or_insert(0) += 1;
    }
    hist
}

/// One candidate tick axis: the two quantities the forensic authority publishes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxisReading {
    /// How many frames the candidate selects.
    pub frames: usize,
    /// Gaps between consecutive selected frames.
    pub gaps: BTreeMap<u64, usize>,
}

impl AxisReading {
    /// Summarise a frame list.
    pub fn from_frames(frames: &[u64]) -> AxisReading {
        AxisReading {
            frames: frames.len(),
            gaps: gap_histogram(frames),
        }
    }

    /// The authority: chain-entry frames, P5b10 §2.2. Cited, **not** recomputed —
    /// the field that would make it recomputable is exactly what requirement A-1
    /// asks for, and this file's whole point is that no contract field carries it.
    pub fn authority() -> AxisReading {
        AxisReading {
            frames: TICK_AXIS_AUTHORITY_FRAMES,
            gaps: TICK_AXIS_AUTHORITY_GAPS.iter().copied().collect(),
        }
    }

    /// Does the candidate select as many frames as the authority does?
    pub fn count_matches_authority(&self) -> bool {
        self.frames == TICK_AXIS_AUTHORITY_FRAMES
    }

    /// Does the candidate reproduce the authority's interval distribution?
    pub fn gaps_match_authority(&self) -> bool {
        self.gaps == Self::authority().gaps
    }
}

/// P5b10 §2.2: chain-entry frames inside f3227..5599 (`1986` further frames of
/// that band never enter the chain at all).
pub const TICK_AXIS_AUTHORITY_FRAMES: usize = 787;

/// P5b10 §2.2: gaps between consecutive entries; the two `402` gaps are the idle
/// frames at the tail of the band.
pub const TICK_AXIS_AUTHORITY_GAPS: &[(u64, usize)] = &[(1, 111), (2, 562), (3, 111), (402, 2)];

/// P5b10 §5: the same measurement reports `slot_read = 5509 = 7 x 787`. A second,
/// independent published number, so a transcription slip in the frame count shows up
/// here too.
///
/// **What the product does not say** (P5b137 §2/§4, P5b138 §2): `7 x` multiplies the
/// *ring*, not the chain — the scan side's own identity is `slot reads = 7 x ring
/// laps`, and P5b137 §2 publishes three windows where that holds with the chain
/// counter at zero. This crate keeps the multiplication because it ties two published
/// numbers to each other, not because it ties the slot scan to the tick chain; see
/// [`TICK_AXIS_RING_WITHOUT_CHAIN`].
pub const TICK_AXIS_AUTHORITY_SLOT_READS: usize = 5509;

/// P5b12 §3/§4: that batch's own tally reports `ring 787` over the same window, the
/// same number as the chain-entry count above — and a **different station**: the ring
/// counts laps of the seven-slot scan, the chain counts entries of the tick head.
///
/// Equal on that band, decouplable in general: P5b137 §2/§4 (sha `6cfd30db`) publishes
/// boot→title windows with `ring 115, chain 0`, and P5b137 §2's own rows already show
/// `ring 1292 / chain 1297` on a steady segment. So this pin is a cross-document
/// transcription check inside the authority band and nothing more; the driver reading
/// of it was never supported, and P5b138 §2 (sha `50365809`) closed the last escape
/// hatch ("a second driver of the ring") by showing both regimes enter the ring from
/// the same call site — the title segment is the tick head being absent, not the ring
/// being driven elsewhere.
pub const TICK_AXIS_AUTHORITY_RING_EVENTS: usize = 787;

// --- Station calibres for the interval readings (P5b50) ---------------------
//
// P5b50 closed the disagreement between the two published interval histograms:
// a video-frame boundary can sit **inside** one logical tick, so the sites of a
// single tick get recorded in two adjacent frames. Both published tables are
// right; they are readings taken at different observation stations. Its rule for
// this line (P5b50 §10) is mechanical and is what the rest of this block enforces:
//
//   * fix **one** station and say which one;
//   * never derive the tick axis from the jump site's raw arrival count (three of
//     those arrivals are the same tick counted twice);
//   * every interval claim carries **two qualifiers**: the station, and whether
//     re-entries were excluded.
//
// Both rows below are **citations** — this crate still cannot recompute either of
// them (P5c17's limit stands, and P5b50 §10 says so explicitly). What is pinned is
// the *relationship* between the two published readings, so that a later edit to
// either one has to move the other one and the delta with it.

/// One published tick-axis interval reading plus the two mandatory qualifiers.
#[derive(Debug, Clone, Copy)]
pub struct TickAxisCalibre {
    /// Station label, in words. No machine address belongs in the domain layer:
    /// the address is a citation, so it lives in the registry docs below.
    pub station: &'static str,
    /// Whether same-tick re-entries were excluded from the count. A reading that
    /// does not state this is unusable: the jump site's raw count is 790 and the
    /// extra three arrivals are one tick counted twice.
    pub rti_excluded: bool,
    /// How many ticks the reading selects inside the published window.
    pub frames: usize,
    /// Its published gap histogram, as `(gap, count)` in increasing gap order.
    pub gaps: &'static [(u64, usize)],
}

/// P5b49 §2 / P5b50 §2: the jump site selects 787 ticks once its three re-entries
/// are removed; its window count before removal is 790.
pub const TICK_AXIS_JUMP_FRAMES: usize = 787;

/// P5b49: that station's interval distribution over the same 787 ticks.
pub const TICK_AXIS_JUMP_GAPS: &[(u64, usize)] = &[(1, 110), (2, 564), (3, 110), (402, 2)];

/// The two published readings of the same 787 ticks, one per observation station:
/// `chain entry site` is P5b10 §2.2 (and P5b50 §0.2 corrects P5b49's attribution of
/// it: that batch's own text names the entry site, not the jump site), and
/// `dispatch jump site` is P5b49 after removing its three re-entries.
pub const TICK_AXIS_CALIBRES: &[TickAxisCalibre] = &[
    TickAxisCalibre {
        station: "chain entry site",
        rti_excluded: true,
        frames: TICK_AXIS_AUTHORITY_FRAMES,
        gaps: TICK_AXIS_AUTHORITY_GAPS,
    },
    TickAxisCalibre {
        station: "dispatch jump site",
        rti_excluded: true,
        frames: TICK_AXIS_JUMP_FRAMES,
        gaps: TICK_AXIS_JUMP_GAPS,
    },
];

/// P5b50 §0.1, with its sign: `jump site minus entry site` = `{1: -1, 2: +2, 3: -1}`.
/// Pinned **directionally** on purpose: the two batches write this difference in
/// opposite directions, and a signless pin is how the next batch loses an hour.
pub const TICK_AXIS_STATION_GAP_DELTA: &[(u64, i64)] = &[(1, -1), (2, 2), (3, -1)];

/// P5b50 §0: inside this window exactly this many ticks are cut by a frame
/// boundary. Moving those two ticks one frame reproduces one published table from
/// the other, which is why both can be right.
pub const TICK_AXIS_SPLIT_TICKS: usize = 2;

/// P5b50 §0.3: the prefix of same-arrival pairs that never advance the tick
/// counter ends at this frame and is byte-identical across all four bands, so it
/// belongs to boot/title, not to game steady state. [`AXIS_BAND`] starts above it.
pub const TICK_AXIS_BOOT_PREFIX_LAST_FRAME: u64 = 133;

/// One published window in which the **scan ring kept turning while the chain
/// station counted nothing** — P5b137 §2 (`evidence/p5b137_multiboot_paramlife.md`,
/// sha256 `6cfd30db30e3cc69552d24e9e21e0e35f7f2e576290075503b41e2b78fa8965c`),
/// with the attribution corrected by P5b138 §2 (`evidence/p5b138_ring_caller.md`,
/// sha256 `5036580919d62f489739ebf20b214017b78bba5cd191c2c76a99d2e0972703b1`): the
/// `chain`/`lap` counters measure the bank7 tick head (`$ED88`/`$EDC0`), which does
/// not run during boot→title, while the far-wrap call site that reaches the ring is
/// the **same** one the steady band uses (`ret$fc4e@ph$1fc4f`). So this is not a
/// second driver of the ring — it is one driver and an absent tick head.
///
/// Why a register instead of a sentence in a doc comment: the authority leg above
/// cross-checks `787 x 7 = 5509`, a product that reads as though it tied the
/// **chain** station to the slot scan. These rows are that reading's published
/// counterexample — 115 laps and 805 slot reads with the chain counter at zero — so
/// the product is a **scan-side identity**, and the chain/ring agreement on the
/// authority band holds only inside that band. It stays a transcription check
/// between two documents and is never a witness that one station drives the other.
///
/// Cited, not recomputed: this crate has no channel sampling either counter, and no
/// row here says anything about what a logical tick is. Windows and boot counts are
/// part of every row because a count from a multi-boot window is a different object.
#[derive(Debug, Clone, Copy)]
pub struct RingWithoutChain {
    /// Tape plus the window the row was cut to, plus the boots inside it, exactly
    /// as the source publishes all three.
    pub band: &'static str,
    /// Laps of the seven-slot scan ring observed in that window.
    pub ring_laps: usize,
    /// Slot reads in the same window: the scan side's own product.
    pub slot_reads: usize,
    /// Chain entries in the same window. **Zero is the whole point of the row.**
    pub chain_entries: usize,
    /// Document, section, and pin key the row is copied from.
    pub cites: &'static str,
    /// Whether the instrument that published this row is under a registered challenge
    /// ([`MachineStatus`], [`RING_ROW_CONTEST`]). Per row rather than per register: the
    /// day one window is re-run through a clean channel that row flips and the others
    /// do not.
    pub machine: MachineStatus,
    /// The `JSR $FC43` sites this crate takes to be the ring's driver in these windows,
    /// by logical address ([`FAR_WRAP_CALL_SITES`]).
    ///
    /// **Inferred, not measured here, and not measured in these three windows.** Their
    /// P5b143 §4 publishes the attribution for one window — a boss title segment, where
    /// the title loop's frame set and the arrivals returning to `$EFC6` are the *same set
    /// of frames* — on top of a `JSR $FC43` roster exactly three sites wide (§1). These
    /// rows' own labels say "post boot", the boot→title transition the same line
    /// describes as "tick 头不跑而 far-wrap 逐圈被调", so the title sites are the only
    /// ones in the roster that fit.
    ///
    /// What the field buys is a check, not an answer:
    /// [`TickUpstreamFinding::UnknownDriverSite`] goes red when the attribution names a
    /// site nobody has listed, and
    /// [`TickUpstreamFinding::SilentChainWithoutStructuralReason`] goes red when it names
    /// only sites that reach the tick head — the one attribution that would make a silent
    /// chain station an accident instead of a structural consequence. Neither arm
    /// re-measures anything, and neither turns their one-window attribution into a
    /// measurement of these three windows.
    pub driver_sites: &'static [&'static str],
}

impl RingWithoutChain {
    /// Does the label still carry the window **and** the boot count the source
    /// publishes with the number? A row that loses its window is a bare count again,
    /// and a bare count from a multi-boot band is a different object (P5c74's prefix
    /// lesson, applied to a row instead of a file).
    pub fn window_declared_in_band_label(&self) -> bool {
        self.band.contains("window [") && self.band.contains("boots ")
    }

    /// The half-open window the band label carries (`"[26099,27000)"`), or `None` when
    /// the label has lost it. Only here so a leg can ask whether a row's window is the
    /// **same window** some other register publishes counts for — which, as of their
    /// P5b143, none of them are: that ledger covers five other bands, so "no hook
    /// re-entry inside these rows' windows" is unpublished here rather than measured.
    #[must_use]
    pub fn window_label(&self) -> Option<&'static str> {
        const MARK: &str = "window [";
        let start = self.band.find(MARK)? + MARK.len() - 1;
        // P5c80 correction, caught by `overlaps_row` rather than by prose: this used to
        // compute `end` one byte right of the closing bracket, so the returned label
        // carried the trailing space (`"[26099,27000) "`). Nothing that only *compares*
        // labels could notice — two labels with a stray space are still unequal — but
        // every *parse* of the label failed, which silently turned the overlap
        // trip-wire into a leg that could not fire. Pinned by a leg below.
        let end = start + self.band[start..].find(')')?;
        Some(&self.band[start..=end])
    }
}

/// Whether the instrument that published a row is under challenge from the line that
/// owns it. The status is a field on the row instead of a sentence in a doc comment
/// because the challenge arrived **after** publication, and the challenged failure mode
/// is exactly what this register is made of: P5b140 §1 shows the p137 family's
/// `cpu.compiled` hooks being adopted as "the original" by the next boot's
/// `applyIdioms` (the compile table survives machines; the wrappers carry no
/// `__idioShell` marker), so inside a window that crosses a reset a station counter can
/// go **silent** — and a silent counter is precisely what `chain_entries: 0` looks like.
///
/// `Contested` does not mean "wrong": a contested row still multiplies out on the scan
/// side and its signature may reproduce across runs. It means the row is quotable only as
/// *as published by an instrument under challenge*, and that clearing it takes a re-run
/// the challenge cannot reach, cited. The reverse direction is the one that actually
/// happened here: the challenge was answered, so the rows flipped — see
/// [`RING_ROW_CONTEST`]'s record of the exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineStatus {
    /// The instrument has a registered defect and this row has not been re-run.
    Contested,
    /// Re-run through a channel the registered challenge does not reach, citing where.
    /// The citation has to name a **landed** file ([`landed_sha`]): "the warning is
    /// withdrawn" is prose, and prose has twice on 2026-12-18 disagreed with the file or
    /// commit it described. A row may not claim this while [`RING_ROW_CONTEST`] is
    /// registered — see [`station_decouple_findings`].
    Reverified(&'static str),
}

impl MachineStatus {
    /// The file sha a cleared row points at, if its citation names one at full length.
    #[must_use]
    pub fn clearing_sha(&self) -> Option<&'static str> {
        match self {
            MachineStatus::Contested => None,
            MachineStatus::Reverified(by) => landed_sha(by),
        }
    }
}

/// The sha a citation has to **name** before it counts as pointing at a landed file:
/// sixty-four hex characters after a `sha256 ` marker. Counting hex characters anywhere
/// in the string is not the same test — a path like `p5b137_paramlife_boot.js` already
/// supplies plenty of them. Two prose-vs-disk disagreements landed in one day of this
/// exchange (a batch quoting `9dd22efe…` for a file whose own checksums line says
/// `9644b113…`, and a section header naming a commit that is not on `main`), which is why
/// the shape of the citation is pinned rather than trusted.
#[must_use]
pub fn landed_sha(cites: &str) -> Option<&str> {
    let token = cites.rsplit("sha256 ").next()?.split_whitespace().next()?;
    (token.len() == 64 && token.chars().all(|c| c.is_ascii_hexdigit())).then_some(token)
}

/// A published instrument whose readings this crate quotes, under a challenge its own
/// line registered. The three text fields exist so the challenge can be **answered**:
/// the instrument says which readings are affected, the citation says who registered it
/// and against what control, and the channel says what a clean re-run must go through.
/// Without the last one "contested" is a mood rather than a to-do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstrumentContest {
    /// Instrument file plus the hook class that carries the defect.
    pub instrument: &'static str,
    /// Document, section, and full file sha that registered the challenge.
    pub cites: &'static str,
    /// Channel a re-run has to use before the challenge stops applying.
    pub channel: &'static str,
    /// Rows this crate currently carries from that instrument.
    pub affects: usize,
}

impl InstrumentContest {
    /// Does the challenge name all three things a re-run needs, and point at a real
    /// sha? Blank fields would keep the shape of a tooth while saying nothing anyone
    /// could act on.
    #[must_use]
    pub fn is_actionable(&self) -> bool {
        !self.instrument.is_empty()
            && !self.channel.is_empty()
            && self.affects > 0
            && landed_sha(self.cites).is_some()
    }
}

/// The challenge that was registered against [`TICK_AXIS_RING_WITHOUT_CHAIN`], now
/// **answered** — kept as `None` with its record so the mechanism stays visible and the
/// next challenge has a shape to copy.
///
/// Registered 2026-12-18 by the instrument's own line (P5b140 §1/§6,
/// `evidence/p5b140_c1_writer.md` sha256 `9644b113d55fa0b4a5e2199e595f8a820c682af05dfa2434a5851382329ab8cf`): the p137 family's
/// `cpu.compiled` hooks survive machines (the compile table is a shared module cache) and
/// carry no `__idioShell` marker, so the next boot's `applyIdioms` adopts the wrapper as
/// "the original" — a station counter can go silent after a reset, and a silent counter is
/// exactly what `chain_entries: 0` looks like. Their own decisive control was a `--nohook 1`
/// replay (instance-level `bus.write` / `cpu.onEnd` / `frame` / `boot` hooks only) of
/// advL2 50000f / boss 60000f / l12 100000f at 2/2/3 boots with no negative rows.
///
/// Answered the same day (P5b141, `evidence/p5b141_bootclean.md` sha256 `c55038889dacdf02a243f8ec50d4e3069e2eaad7b33c1a2c77a15095422fde05`
/// §1/§2): a repair fork that strips its own wrappers back to the pristine original before
/// each boot, published (a) a behavior-preservation witness — hooked run vs `--nohook` run
/// identical on 50000/60000/100000 frame columns, so the hook is not the measurement — and
/// (b) all three windows re-published with the **same** numbers (115 / 805 / chain 0 / enter
/// 115 / K 0) inside a run whose chain column demonstrably counts elsewhere (their health
/// window: advL2 boot1 tail ring = chain = 752, `chain x 7 == scan == 5264`). So the numbers
/// never moved; what moved was the instrument's status, which is why the register was
/// corrected in place instead of being deleted.
///
/// Two limits stated plainly. The answering instrument is the **same line's** tooling, not
/// an independent one — this crate ran no tape and holds the citation, not a re-measurement.
/// And their §5 leaves the marker fix (`__idioShell`) as an upstream to-do, so the repair is
/// in that fork's bookkeeping, not in the engine: a *different* hook tool re-running a
/// multi-boot window is back under the original challenge. Re-registering that challenge
/// means flipping these rows in the same change — [`StationDecoupleFinding::
/// RowClaimsCleanWhileInstrumentContested`] is the tooth.
pub const RING_ROW_CONTEST: Option<InstrumentContest> = None;

/// The three bands P5b137 §2 ran with one in-window reset each (`boots: 2`), **post
/// boot** — the segment their own table labels `boot 后`. Every one lands on the same
/// signature: 115 laps, 805 reads, zero chain entries — and a leftover window of
/// 901/1416/1496 frames, so the 115 is a fixed-length boot→title transition, not a
/// duration. A fourth band (bossinj) reproduces the ring/scan/route signature in
/// P5b138 §4, where that batch does not publish a chain column, so it is deliberately
/// **not** a row here.
///
/// Each row sits after a reset, so each one was inside the range of the challenge
/// [`RING_ROW_CONTEST`] records; each was re-run clean by their P5b141 fork, and each row
/// now carries the citation for that. The numbers are unchanged across the whole
/// exchange — 115 / 805 / 0 in the challenged run and in the clean re-run — which is the
/// reason the register was corrected in place rather than deleted. Its job is arithmetic,
/// not testimony: it stops a `7 x` product being read as a driver witness whatever the
/// instrument's status is.
pub const TICK_AXIS_RING_WITHOUT_CHAIN: &[RingWithoutChain] = &[
    RingWithoutChain {
        band: "tape_L06 window [26099,27000) boots 2 (post boot)",
        ring_laps: 115,
        slot_reads: 805,
        chain_entries: 0,
        cites: "P5b137 s2 row L06 (sha 6cfd30db)",
        driver_sites: &["$EFC3", "$EF8A"],
        machine: MachineStatus::Reverified(
            "P5b141 s2 clean rerun, win [25900,27400) cut to this row (boots for that run: \
             not published there), evidence/p5b141_bootclean.md sha256 c55038889dacdf02a243f8ec50d4e3069e2eaad7b33c1a2c77a15095422fde05",
        ),
    },
    RingWithoutChain {
        band: "tape_play_l12 window [48584,50000) boots 2 (post boot)",
        ring_laps: 115,
        slot_reads: 805,
        chain_entries: 0,
        cites: "P5b137 s2 row play_l12 (sha 6cfd30db)",
        driver_sites: &["$EFC3", "$EF8A"],
        machine: MachineStatus::Reverified(
            "P5b141 s2 clean rerun, full 100000f boots 3 (bootclean@f48584/f82110), \
             evidence/p5b141_bootclean.md sha256 c55038889dacdf02a243f8ec50d4e3069e2eaad7b33c1a2c77a15095422fde05",
        ),
    },
    RingWithoutChain {
        band: "tape_advL2 window [23504,26000) boots 2 (post boot)",
        ring_laps: 115,
        slot_reads: 805,
        chain_entries: 0,
        cites: "P5b137 s2 row advL2 (sha 6cfd30db)",
        driver_sites: &["$EFC3", "$EF8A"],
        machine: MachineStatus::Reverified(
            "P5b141 s2 clean rerun, full 50000f boots 2, evidence/p5b141_bootclean.md \
             sha256 c55038889dacdf02a243f8ec50d4e3069e2eaad7b33c1a2c77a15095422fde05",
        ),
    },
];

/// Index pairs in the page-12 routing table that reach **one body** (P5b137 §5: the
/// table's only `jmp` trampoline is index 59 at `ph$8ed5`, which jumps into index
/// 47's `state12_relay`). Consequence for this crate's registers: a routing index is
/// not a body identity, so [`Bit5ScanSet`]'s handle lists partition *indices*, and
/// the batch's own identity had to be corrected to `handler entries = routes + routes
/// landing on index 59` (`[G]`'s precise form). This crate ships no handler-entry
/// counter, so no published number moves; what moves is the wording — "handle" here
/// never meant "the body that ran".
///
/// The pair below is a forward trip-wire, stated honestly: no band in
/// [`SCAN_GATE_BIT5_SETS`] lists both members today, so today the check only keeps
/// the register from going silent. The day a band lists both, an alias and its
/// target may not sit on opposite sides of the kernel bipartition — they execute the
/// same body. Whether the trampoline lands exactly on the target's entry cell is the
/// batch's claim, not this crate's measurement.
pub const VECTOR_TABLE_ALIASES: &[(u8, u8)] = &[(59, 47)];

// ---------------------------------------------------------------------------
// The tick axis's upstream: who reaches the chain entry, and who pushes the
// counter (P5c79, over the forensic line's P5b143)
// ---------------------------------------------------------------------------

/// A logical CPU address label (`$EDC0`) as the number it names, or `None` when the
/// text is not such a label. Sibling of [`station_label`], which parses the same
/// line's `ph$…` **physical** labels: the two coordinate systems name the same bytes
/// and must never be compared as text, so each gets its own parser and the bridge
/// between them is stated as arithmetic ([`FarWrapCallSite::coordinate_ok`]).
#[must_use]
pub fn log_label(text: &str) -> Option<u16> {
    let digits = text.strip_prefix('$')?;
    u16::from_str_radix(digits, 16).ok()
}

/// A `JSR $FC43` call site: the only way the ROM reaches the far-wrap entry that
/// carries the seven-slot scan ring, and therefore the only way the ring has a driver.
///
/// Their P5b143 §1 publishes this roster by **two** paths that agree: a static scan of
/// the image for the three bytes `20 43 FC`, and the per-band `ret` histogram of a hook
/// at the entry (l12/play1/advL4 = `{edc3}`; boss = `{efc6, ef8d}`; fuzzL = all three).
/// This crate adds a third path over the bytes the repository itself carries
/// ([`crate::prgimage::PrgImage`], ROM md5 `b83eaf48d6047101ad604c830ba44e3a`): scan the
/// same image for the same three bytes and check the sites are these three, at these
/// offsets ([`tick_upstream_rom_findings`]). That is a recomputation over shared bytes,
/// **not** a second instrument, so it says nothing about execution — not that any site
/// ran, and not how often. Which band reached which site stays their dynamic reading.
///
/// `reaches_tick_head` is where the two title sites differ from the main-loop one, and
/// it is the structural reason a window can show a running ring next to a silent chain
/// station: their §2 puts the main-loop site on the path `head → ring → spin → tickinc →
/// modesel`, and their §4 says the title loop's site is reached "不经 head、不经 spin" —
/// one `JSR` per video frame, straight into the far wrap.
#[derive(Debug, Clone, Copy)]
pub struct FarWrapCallSite {
    /// Logical address of the `JSR` itself.
    pub jsr_log: &'static str,
    /// Logical address it returns to: the value their `ret` histogram keys on, and the
    /// only thing that tells two sites apart in a dynamic reading.
    pub ret_log: &'static str,
    /// Physical offset of the `JSR` in the 256 KiB image (their `ph$1XXXX` label is
    /// exactly that offset).
    pub jsr_phys: u32,
    /// Their name for the path this site sits on.
    pub role: &'static str,
    /// Whether this site is on a path that reaches the tick head (`$ED88`) and the
    /// `INC $04A5` row at all. Their reading of the main loop's shape, not a
    /// disassembly this crate ran.
    pub reaches_tick_head: bool,
    /// Document, section, and full sha of the file that publishes the roster.
    pub cites: &'static str,
}

impl FarWrapCallSite {
    /// `JSR abs` is three bytes, so a site's return address is its own address plus
    /// three. A roster row whose `ret` disagrees with its `jsr` is a transcription
    /// slip, and their dynamic roster is keyed on that value — a wrong `ret` label
    /// silently moves arrivals from one site's column to another's.
    #[must_use]
    pub fn spelling_ok(&self) -> bool {
        match (log_label(self.jsr_log), log_label(self.ret_log)) {
            (Some(jsr), Some(ret)) => u32::from(ret) == u32::from(jsr) + 3,
            _ => false,
        }
    }

    /// The bridge between the two coordinate systems, pinned instead of assumed. All
    /// three sites sit in the `$C000..$FFFF` half of 16 KiB block 7, where their `ph`
    /// label is the logical address plus `$10000`. Editing one column alone — the
    /// classic way a bank reading gets "corrected" onto different bytes — goes red here
    /// rather than leaving this register describing other bytes.
    #[must_use]
    pub fn coordinate_ok(&self) -> bool {
        log_label(self.jsr_log).is_some_and(|jsr| u32::from(jsr) + 0x1_0000 == self.jsr_phys)
    }
}

/// Their three sites, in their own order (§1).
pub const FAR_WRAP_CALL_SITES: [FarWrapCallSite; 3] = [
    FarWrapCallSite {
        jsr_log: "$EDC0",
        ret_log: "$EDC3",
        jsr_phys: 0x1_edc0,
        role: "main loop: the site whose lap runs head, spin, and tickinc as well",
        reaches_tick_head: true,
        cites: "P5b143 s1/s2, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    FarWrapCallSite {
        jsr_log: "$EF8A",
        ret_log: "$EF8D",
        jsr_phys: 0x1_ef8a,
        role: "title entry: one arrival, not a loop",
        reaches_tick_head: false,
        cites: "P5b143 s1/s4, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    FarWrapCallSite {
        jsr_log: "$EFC3",
        ret_log: "$EFC6",
        jsr_phys: 0x1_efc3,
        role: "title loop: one arrival per video frame, bypassing head and spin",
        reaches_tick_head: false,
        cites: "P5b143 s1/s4, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
];

/// A **bus-observed** writer of `$04A5` — the cell requirement A-1 calls "a counter,
/// not a beat source" — as their five-band roster publishes it.
///
/// Two calibres have to stay apart here, and this type is where they are kept apart in
/// code rather than in a footnote. The roster is an *execution observation*: complete
/// for the five windows it was recorded in, silent about the rest of the ROM. The ROM
/// also holds occurrences of the same opcode bytes that no band ever fired
/// ([`byte_pattern_sites`]), and those are a *byte pattern*, not a decoded site — their
/// own §7 warns that a linear disassembly of a data region produces readable garbage
/// lines (their p120b PHANTOM precedent). So the roster is not a domain and the pattern
/// list is not a roster. [`tick_upstream_rom_findings`] checks the one relation that
/// does hold in both directions — every observed `INC` writer sits on a byte-pattern
/// occurrence — and [`tick_writer_gap_sites`] hands over the gap between the two sets as
/// numbers, because a gap that quietly reaches zero means the roster's wording has to be
/// revisited, not that the ROM changed.
#[derive(Debug, Clone, Copy)]
pub struct TickCounterWriter {
    /// Logical address the write instruction **starts** at, where their §7 publishes
    /// one. `None` for the boot memset, whose entry is a loop rather than a single
    /// instruction (their roster leaves the start column blank there, and this row
    /// carries no instruction length either).
    pub start_log: Option<&'static str>,
    /// Logical address of the **following** instruction: their P5b3 convention is that a
    /// writer's station label is the PC after the write, not the address of it.
    pub tail_log: &'static str,
    /// The same station as a physical offset (their `ph` label).
    pub tail_phys: u32,
    /// Mnemonic plus operand, as their table spells it.
    pub instr: &'static str,
    /// Byte length of that instruction, which is what turns `start` and `tail` into one
    /// statement rather than two unrelated labels ([`TickCounterWriter::span_ok`]).
    pub byte_len: usize,
    /// Their attribution for the station.
    pub role: &'static str,
    /// Document, section, and full sha.
    pub cites: &'static str,
}

impl TickCounterWriter {
    /// `start + byte_len == tail`, when a start is published; a row with no start is
    /// only allowed to carry no length either, so the missing check cannot hide behind
    /// a fabricated one.
    ///
    /// The arithmetic is also the whole content of a disagreement inside their batch:
    /// their §2 skeleton labels the main-loop increment `$EDF0`, while their §7 roster —
    /// the column computed from the instruction's bytes, which is the column that has to
    /// agree with a bus station — says `$EDEF`, and only `$EDEF` plus three bytes lands
    /// on their published tail `$EDF2`. The bytes agree with the roster: `log $EDE9` is
    /// `AD A5 04` = `lda $04a5`, so the skeleton's line is not an instruction boundary.
    /// That is their p120b PHANTOM shape, and this register follows the roster.
    #[must_use]
    pub fn span_ok(&self) -> bool {
        match self.start_log {
            None => self.byte_len == 0,
            Some(start) => match (log_label(start), log_label(self.tail_log)) {
                (Some(start), Some(tail)) => {
                    u32::from(start) + self.byte_len as u32 == u32::from(tail)
                }
                _ => false,
            },
        }
    }

    /// The width the **image's own opcode byte** gives at this row's start, or `None` when the
    /// row publishes no start (the boot memset row carries no instruction, and its bytes are
    /// pinned through [`W4A5_BOOT_INDIRECT`] instead) or when the opcode is not in
    /// [`prg_instruction_width`].
    #[must_use]
    pub fn width_from_bytes(&self, image: &crate::prgimage::PrgImage) -> Option<u32> {
        let start = log_label(self.start_log?)?;
        let opcode = image.window::<1>(u32::from(start) + 0x1_0000)[0];
        prg_instruction_width(opcode)
    }

    /// The same bridge as [`FarWrapCallSite::coordinate_ok`]: every station here sits in
    /// the `$C000..$FFFF` half of 16 KiB block 7, so `tail_phys - tail_log == $10000`.
    #[must_use]
    pub fn coordinate_ok(&self) -> bool {
        log_label(self.tail_log).is_some_and(|tail| u32::from(tail) + 0x1_0000 == self.tail_phys)
    }
}

/// The three observed writers, exactly their §7 table (their NEG account: roster-outside
/// writes are zero in all five bands, which is what makes "closed" the right word for
/// those windows and for those windows only).
pub const TICK_COUNTER_WRITERS: [TickCounterWriter; 3] = [
    TickCounterWriter {
        start_log: Some("$EDEF"),
        tail_log: "$EDF2",
        tail_phys: 0x1_edf2,
        instr: "INC $04A5",
        byte_len: 3,
        role: "main-loop tickinc: two bus writes per tick, the RMW pair",
        cites: "P5b143 s7 roster row ph$1edf2 with start ph$1edef, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    TickCounterWriter {
        start_log: Some("$F434"),
        tail_log: "$F437",
        tail_phys: 0x1_f437,
        instr: "INC $04A5",
        byte_len: 3,
        role: "stage load loop $F430: pushes the counter once per VBlank while the whole scheduling family stays silent",
        cites: "P5b143 s6/s7 roster row ph$1f437 with start ph$1f434, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    TickCounterWriter {
        start_log: None,
        tail_log: "$FD7D",
        tail_phys: 0x1_fd7d,
        instr: "boot memset",
        byte_len: 0,
        role: "reset clears the counter to 0",
        cites: "P5b143 s7 roster row ph$1fd7d (start column blank there), evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
];

/// How this crate's own page-6 note spells the load-loop writer: `$F436`.
///
/// Kept as a constant because reconciling it is a check rather than a sentence. A-1's
/// note names a second `$04A5` writer that is not a fourth row in their roster, and the
/// resolution is that the label sits **inside** the load-loop instruction's span:
/// `$F434 + 3 == $F437`, three bytes, one station, one instruction (`EE A5 04`, checked
/// against the image at offset `0x1f434` by [`tick_upstream_rom_findings`]).
/// [`TickUpstreamFinding::LegacyWriterLabelOutsideSpan`] is the tooth. What is settled is
/// "not a fourth writer"; what is **not** settled is which coordinate habit produced
/// `$F436`, and the A-1 note keeps its wording about *what* the counter is.
pub const LEGACY_A1_SECOND_WRITER_LOG: &str = "$F436";

/// `JSR $FC43` as three bytes.
pub const JSR_FAR_WRAP_BYTES: [u8; 3] = [0x20, 0x43, 0xFC];

/// `INC $04A5` as three bytes.
pub const INC_04A5_BYTES: [u8; 3] = [0xEE, 0xA5, 0x04];

/// `STA $04A5` as three bytes — the other way the counter could be written, no
/// occurrence of which any band has fired.
pub const STA_04A5_BYTES: [u8; 3] = [0x8D, 0xA5, 0x04];

/// Every offset where `pattern` occurs in the physical image, overlapping occurrences
/// included. **Byte patterns, not sites**: an occurrence proves the bytes are there, not
/// that a decoder or the machine treats them as an instruction. Their §7's own caution
/// is exactly why this hands back offsets instead of stations.
#[must_use]
pub fn byte_pattern_sites(image: &crate::prgimage::PrgImage, pattern: &[u8]) -> Vec<u32> {
    assert!(!pattern.is_empty(), "an empty pattern matches everywhere");
    let bytes = &image.bytes;
    let mut hits = Vec::new();
    if bytes.len() < pattern.len() {
        return hits;
    }
    for start in 0..=bytes.len() - pattern.len() {
        if bytes[start..start + pattern.len()] == *pattern {
            hits.push(u32::try_from(start).unwrap_or(u32::MAX));
        }
    }
    hits
}

/// One band-run of their five-band tick-upstream ledger, transcribed.
///
/// Every count is theirs ([`TickUpstreamRun::cites`]); this crate ran no tape. What the
/// type buys is the arithmetic *between* columns — four identities that close on all
/// five rows with no slack and no exemption
/// ([`TickUpstreamRun::ring_residue`], [`TickUpstreamRun::arrival_residue`],
/// [`TickUpstreamRun::w4a5_residue`], [`TickUpstreamRun::head_edge_balance`], plus the
/// window/frame agreement of [`TickUpstreamRun::window_span`]) — so a paraphrase that
/// quietly changes one column has to break an identity to survive.
///
/// Two columns are labelled to block two confusions that are one step apart and both
/// cheap to make. `title_loop_frames` is their `tloop` row, **one line per frame**: a
/// frame count, never a lap count (their boss figure `114` next to a ring of `115` is a
/// category error waiting to be misread, not a discrepancy). `nmi_reentry` counts
/// **arrivals at the hook**: their §8's mechanism is an NMI landing after the `JSR` has
/// pushed its return address and before the body runs, so the RTI re-arrives and the lap
/// counts `2` at the station while the ring still counts `1`. Arrival semantics, not
/// execution semantics — which is also why `far_wrap_arrivals_total` can legitimately
/// exceed `ring_laps`, and why a station count and a lap count are different objects.
#[derive(Debug, Clone, Copy)]
pub struct TickUpstreamRun {
    /// The key their expect file uses for the band.
    pub band_key: &'static str,
    /// Tape file, taken from the `--tape` column of their own run script
    /// (`tools/p143_runs.sh`) rather than guessed from the short key. Note the boss band
    /// is the P5b113 probe tape, not one of the golden tapes.
    pub tape: &'static str,
    /// The window they cut, half-open, as their `--win` column prints it. **Their**
    /// window: none of this crate's own registers use these bounds (see the coverage
    /// trip-wire in `tests/tick_axis_audit.rs`).
    pub window: &'static str,
    /// Their `frame` row for the run: the window's own span has to agree with it.
    pub frames_published: usize,
    /// Arrivals at the main-loop tick head row.
    pub head: usize,
    /// Arrivals at the main-loop increment row.
    pub tickinc: usize,
    /// Arrivals whose return address is `$EDC3`, i.e. from the main-loop site — their
    /// `chain` column.
    pub chain_arrivals: usize,
    /// Ring laps of the far wrap in the window.
    pub ring_laps: usize,
    /// Frames in which their `tloop` station row fired (a **frame** count, see above).
    pub title_loop_frames: usize,
    /// Arrivals from the one-shot title site: their §4 publishes the boss row (f34234),
    /// and their §1 `ret` roster plus the HANDOFF 176 §1 decomposition give one for
    /// fuzzL. Zero where the roster holds only `{edc3}`.
    pub title_one_shot: usize,
    /// Arrivals re-counted by an NMI landing mid-`JSR` (arrival semantics).
    pub nmi_reentry: usize,
    /// Total `$04A5` bus writes in the window.
    pub w4a5_writes: usize,
    /// Those writes attributed to the boot memset station.
    pub w4a5_from_boot: usize,
    /// Those writes attributed to the stage load loop station.
    pub w4a5_from_load_loop: usize,
    /// Their `c2_exempt` column: edge laps with a `head` row and no `tickinc` row.
    pub edge_head_only: usize,
    /// Their `c2_exempt` column, other direction.
    pub edge_tickinc_only: usize,
    /// All far-wrap arrivals in the window, every return address folded in.
    pub far_wrap_arrivals_total: usize,
    /// Document, section, and file sha the row is copied from.
    pub cites: &'static str,
}

impl TickUpstreamRun {
    /// `ring = chain + title_loop + title_one_shot`: where the ring's laps come from.
    /// Zero on all five rows, including the mixed one (fuzzL runs boot → title →
    /// in-game, so it carries a chain column *and* a title column).
    #[must_use]
    pub fn ring_residue(&self) -> i64 {
        i64::try_from(self.ring_laps).unwrap_or(i64::MAX)
            - i64::try_from(self.chain_arrivals + self.title_loop_frames + self.title_one_shot)
                .unwrap_or(i64::MAX)
    }

    /// `arrivals = ring + reentry`: the arrival-side closure that their §8 exemption is
    /// exactly large enough to close. Zero on all five rows.
    #[must_use]
    pub fn arrival_residue(&self) -> i64 {
        i64::try_from(self.far_wrap_arrivals_total).unwrap_or(i64::MAX)
            - i64::try_from(self.ring_laps + self.nmi_reentry).unwrap_or(i64::MAX)
    }

    /// `writes = 2 x tickinc + boot + load_loop`: the RMW pair plus the two stations that
    /// push the counter without being ticks. Zero on all five rows — and on the boss row
    /// the load-loop share is 1294 of 1295 writes with `tickinc` at zero, so "increments
    /// inside a load window are not ticks" is arithmetic here rather than a wording
    /// choice.
    #[must_use]
    pub fn w4a5_residue(&self) -> i64 {
        i64::try_from(self.w4a5_writes).unwrap_or(i64::MAX)
            - i64::try_from(2 * self.tickinc + self.w4a5_from_boot + self.w4a5_from_load_loop)
                .unwrap_or(i64::MAX)
    }

    /// `head - tickinc == head_only - tickinc_only`: the two main-loop columns close once
    /// their published window-edge exemptions are folded in. Zero on all five rows; fuzzL
    /// is the one row whose edge columns are asymmetric (`1` and `0`), which is where its
    /// headline `1816 / 1815` difference lives.
    #[must_use]
    pub fn head_edge_balance(&self) -> i64 {
        let head_side = i64::try_from(self.head).unwrap_or(i64::MAX)
            - i64::try_from(self.tickinc).unwrap_or(i64::MAX);
        let edge_side = i64::try_from(self.edge_head_only).unwrap_or(i64::MAX)
            - i64::try_from(self.edge_tickinc_only).unwrap_or(i64::MAX);
        head_side - edge_side
    }

    /// Frames the `window` label spans, or `None` when the label is not a half-open
    /// `[a,b)`. A window that no longer spans the frame count their own file publishes
    /// for the run means one of the two was retyped.
    #[must_use]
    pub fn window_span(&self) -> Option<usize> {
        let inner = self.window.strip_prefix('[')?.strip_suffix(')')?;
        let (from, to) = inner.split_once(',')?;
        let from: u64 = from.trim().parse().ok()?;
        let to: u64 = to.trim().parse().ok()?;
        usize::try_from(to.checked_sub(from)?).ok()
    }
}

/// Their five rows: `tools/p143_runs.sh` for the tape/window columns,
/// `evidence/p5b143_expect.json` for the counts, and §2/§4/§6/§8 of the ledger for the
/// decompositions the share fields read.
pub const TICK_UPSTREAM_RUNS: [TickUpstreamRun; 5] = [
    TickUpstreamRun {
        band_key: "l12",
        tape: "tapes/tape_play_l12.json",
        window: "[9000,9500)",
        frames_published: 500,
        head: 70,
        tickinc: 70,
        chain_arrivals: 71,
        ring_laps: 71,
        title_loop_frames: 0,
        title_one_shot: 0,
        nmi_reentry: 0,
        w4a5_writes: 140,
        w4a5_from_boot: 0,
        w4a5_from_load_loop: 0,
        edge_head_only: 1,
        edge_tickinc_only: 1,
        far_wrap_arrivals_total: 71,
        cites: "P5b143 s2 row l12, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    TickUpstreamRun {
        band_key: "play1",
        tape: "tapes/tape_play1.json",
        window: "[3227,3827)",
        frames_published: 600,
        head: 300,
        tickinc: 300,
        chain_arrivals: 300,
        ring_laps: 300,
        title_loop_frames: 0,
        title_one_shot: 0,
        nmi_reentry: 0,
        w4a5_writes: 600,
        w4a5_from_boot: 0,
        w4a5_from_load_loop: 0,
        edge_head_only: 1,
        edge_tickinc_only: 1,
        far_wrap_arrivals_total: 300,
        cites: "P5b143 s2 row play1, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    TickUpstreamRun {
        band_key: "advL4",
        tape: "tapes/tape_advL4.json",
        window: "[9700,10100)",
        frames_published: 400,
        head: 29,
        tickinc: 29,
        chain_arrivals: 30,
        ring_laps: 30,
        title_loop_frames: 0,
        title_one_shot: 0,
        nmi_reentry: 0,
        w4a5_writes: 58,
        w4a5_from_boot: 0,
        w4a5_from_load_loop: 0,
        edge_head_only: 1,
        edge_tickinc_only: 1,
        far_wrap_arrivals_total: 30,
        cites: "P5b143 s2 row advL4, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    TickUpstreamRun {
        band_key: "fuzzL",
        tape: "tapes/tape_fuzz_long.json",
        window: "[0,4000)",
        frames_published: 4000,
        head: 1816,
        tickinc: 1815,
        chain_arrivals: 840,
        ring_laps: 955,
        title_loop_frames: 114,
        title_one_shot: 1,
        nmi_reentry: 2,
        w4a5_writes: 3633,
        w4a5_from_boot: 1,
        w4a5_from_load_loop: 2,
        edge_head_only: 1,
        edge_tickinc_only: 0,
        far_wrap_arrivals_total: 957,
        cites: "P5b143 s2/s8 row fuzzL plus HANDOFF 176 s1's decomposition 957 = 840 + 114 + 1 + 2, evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
    TickUpstreamRun {
        band_key: "boss",
        tape: "evidence/p5b113_tape_bossinj_s3.json",
        window: "[34214,35200)",
        frames_published: 986,
        head: 0,
        tickinc: 0,
        chain_arrivals: 0,
        ring_laps: 115,
        title_loop_frames: 114,
        title_one_shot: 1,
        nmi_reentry: 0,
        w4a5_writes: 1295,
        w4a5_from_boot: 1,
        w4a5_from_load_loop: 1294,
        edge_head_only: 0,
        edge_tickinc_only: 0,
        far_wrap_arrivals_total: 115,
        cites: "P5b143 s4/s6 row boss (the pure title segment after the f34214 restart), evidence/p5b143_tick_upstream.md sha256 548db89b8f68c8a7baf901ee31a1071d8ee0fe5315af75c8e15fbd1a58f7f718",
    },
];

/// What the registers above can say about each other. Empty means coherent, not proven:
/// every input is a transcription, and no arm here re-measures a tape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TickUpstreamFinding {
    /// A call site's `ret` label is not its `jsr` label plus three.
    SiteSpelling {
        jsr_log: &'static str,
        ret_log: &'static str,
    },
    /// A `ph` label and a logical label in the same row stopped naming the same byte
    /// under the bridge this crate states in prose. Covers both tables.
    SiteCoordinate { log: &'static str, phys: u32 },
    /// A register row carries no landed file sha, so "their §N says" cannot be checked.
    RowWithoutLandedCitation { row: &'static str },
    /// An identity between published columns stopped closing.
    LedgerResidue {
        band: &'static str,
        ledger: &'static str,
        residue: i64,
    },
    /// `head - tickinc` disagreed with the published edge exemptions, which are the only
    /// thing that makes the main loop's two columns agree.
    HeadEdgeBalanceBroken { band: &'static str, imbalance: i64 },
    /// A run's window label no longer spans the frame count published for it.
    WindowSpanDisagrees {
        band: &'static str,
        window: &'static str,
        frames_published: usize,
        span: Option<usize>,
    },
    /// A writer row's start and tail are not one instruction apart. Their §2 skeleton and
    /// §7 roster disagree by one byte on the main-loop station; the register follows the
    /// roster, because that is the column that has to agree with a bus station.
    WriterSpanBroken { tail_log: &'static str },
    /// This crate's A-1 note's spelling of the load-loop writer no longer falls inside
    /// that instruction's span, so "same station, different spelling" has stopped being
    /// the reconciliation.
    LegacyWriterLabelOutsideSpan { label: &'static str },
    /// A driver site named by a [`RingWithoutChain`] row is not in their call-site
    /// roster, so the row would attribute the ring to a station nobody has listed.
    UnknownDriverSite {
        band: &'static str,
        site: &'static str,
    },
    /// A row says the chain station counted nothing while naming **only** driver sites
    /// that reach the tick head, which removes the structural reason the two counters can
    /// differ and leaves the row asserting a coincidence.
    SilentChainWithoutStructuralReason {
        band: &'static str,
        site: &'static str,
    },
    /// The image does not hold the three bytes of a registered `JSR` at the physical
    /// offset the roster gives, i.e. the register is describing other bytes.
    SiteBytesDiffer {
        jsr_log: &'static str,
        jsr_phys: u32,
        found: [u8; 3],
    },
    /// The image's occurrences of `JSR $FC43` are no longer exactly the registered sites:
    /// their §1's "仅三站" recomputed from the bytes this repository carries.
    FarWrapPatternRosterDiffers { found: Vec<u32>, registered: usize },
    /// An observed writer station does not sit on an occurrence of its own opcode bytes,
    /// i.e. the roster and the image disagree about which instruction ran.
    ObservedWriterOutsideBytePatterns {
        tail_log: &'static str,
        expected_phys: u32,
    },
    /// A roster writer's declared instruction length is not the width its own opcode byte has
    /// in the image, i.e. `start + byte_len == tail` was being checked with a length nobody read
    /// off the ROM.
    CounterWriterWidthNotFromBytes {
        tail_log: &'static str,
        byte_len: usize,
        from_bytes: Option<u32>,
    },
    /// A published starvation window's run crossed a reset, so its columns are not
    /// single-boot and the cross-band identity between the two rows stops being a
    /// same-machine statement (their `resetFrames` is empty on both bands today).
    StarveRowNotSingleBoot { band: &'static str, resets: usize },
    /// A published starvation window is no longer inside a published tick-upstream window
    /// of the same tape, so the row that names the escape mechanism and the row that
    /// counts the tick axis have stopped describing one stretch of one tape.
    StarveWindowOutsideLedgerWindow {
        band: &'static str,
        window: &'static str,
    },
    /// Two published windows that their §5 states as cross-band identical disagreed on a
    /// chain-side column. Either the identity is wrong or my transcription is.
    CrossBandColumnDiffers {
        field: &'static str,
        left: usize,
        right: usize,
    },
    /// The one chain-side column their §5 **excludes** from the cross-band identity
    /// (`pB7c`) came out equal on both rows, i.e. the two rows were merged or copied
    /// rather than read. The difference is the witness here, not the agreement.
    CrossBandExpectedDifferenceMerged {
        field: &'static str,
        left: usize,
        right: usize,
    },
    /// A vector this crate pins under the NMI chain no longer points where their §1 says.
    NmiVectorTargetDiffers {
        label: &'static str,
        found: u16,
        published: u16,
    },
    /// A pinned byte run is no longer unique, or no longer at the published offset, so the
    /// dispatch table this crate leaves to them has moved out from under the register.
    NmiChainRunMoved {
        label: &'static str,
        expected_phys: u32,
        found: Vec<u32>,
    },
    /// The image no longer holds the number of call bytes their §4 roster publishes.
    NmiRosterByteCountDiffers {
        label: &'static str,
        published_sites: usize,
        found: usize,
    },
    /// A transcribed escape/arrival return address is not three bytes past an occurrence of
    /// its family's `JSR`, so "the escape returns to its own call site" would be prose
    /// without bytes under it.
    EscapeReturnOffRosterPattern {
        family: &'static str,
        ret_log: &'static str,
    },
    /// A site on the `$EC` writer roster does not sit on an occurrence of `sta $ec`, i.e.
    /// the decoded roster names an instruction the image does not have there.
    RosterSiteOffBytePattern { site: &'static str },
    /// One of my own [`RingWithoutChain`] rows now overlaps a published starvation window
    /// on the same tape, which would make the spin escape a **candidate** reason for that
    /// row's silent chain station. Empty today on purpose: the rows stay `inferred`, and
    /// this arm is the trip-wire that tells me the day that changes.
    EscapeCauseReachesRingRow {
        row: &'static str,
        starve_band: &'static str,
    },
    /// A `$04A5` census row is keyed by an address that is neither the boot station nor one
    /// instruction past a registered site. Silent key drift is the bad case here: the numbers
    /// stay plausible while moving from one station to another.
    CensusKeysUnregistered { band: &'static str },
    /// A band's census rows no longer add up to the total published for it.
    CensusSumDiffersFromTotal {
        band: &'static str,
        census_sum: usize,
        total: usize,
    },
    /// `total - boot row - sum(multiplicand x arrivals)` left the band. This is the identity
    /// that says the nine static rows plus the indirect boot write account for the tape; a
    /// residue is either a new writer, a missing station, or a transcription slip.
    CensusClosureResidue { band: &'static str, residue: i64 },
    /// A band's boot-clear row is no longer one write per boot — which is also the row that
    /// stops a multi-boot band's total from looking like a single-boot one.
    BootRowDisagreesWithBoots {
        band: &'static str,
        boot_row: usize,
        boots: usize,
    },
    /// A station's row is neither one nor two times its site's arrivals, i.e. the RMW
    /// multiplicand stopped being what makes an `INC` cost two bus writes.
    CensusMultiplicandDiffers {
        band: &'static str,
        ph_label: &'static str,
        published: usize,
        expected: usize,
    },
    /// A site whose value their walker could prove posted a different byte than it proves. The
    /// arm that keeps "the dynamic reading matches the static value" a check instead of a
    /// sentence.
    StaticValueDisagreesWithObservedPost {
        ph_label: &'static str,
        band: &'static str,
        static_value: u8,
        post: u8,
    },
    /// The countdown row's delta histogram no longer accounts for its own count, or is no longer
    /// the two equal halves that make it RMW double writes.
    CountdownSplitDiffers {
        band: &'static str,
        row: usize,
        low: usize,
        high: usize,
    },
    /// A `pinfail` row carries a key with nothing behind it: the column that separates "another
    /// bank retired at this arrival log" from "this site wrote". Their P5b154 ① settled what the
    /// column is: it sits on `cpu.onEnd` and counts **false arrivals** — a roster site's arrival
    /// log seen from a different bank — and the counting branch returns early, so these counts
    /// enter neither `siteArrivals` nor `w4a5Total`. It is an arrival-channel count, never a
    /// `$04A5` write count.
    PinFailRowWithoutCount {
        band: &'static str,
        key: &'static str,
    },
    /// Their §2 named the bands where a site fires, and the arrival columns in the same batch's
    /// expect file say something else. Both directions matter: a prose "nine bands, zero" that
    /// the file contradicts, and a prose witness list the file no longer supports.
    SiteWitnessClaimDiffers {
        ph_label: &'static str,
        claimed: &'static [&'static str],
        observed: Vec<&'static str>,
    },
    /// A plain (non-RMW) store row shows arrivals in a band but that band publishes **no** post
    /// byte for it. This is their P5b148 ②(b) class in my own instrument: `staPost` is produced
    /// under a condition (`0 < n <= 5`) on their side and read here under `if let Some`, so an
    /// emptied slot used to make the static-value-vs-observed comparison skip instead of fail.
    /// A witness that went missing has to be loud, not silent.
    PostWithoutArrivalWitness {
        ph_label: &'static str,
        band: &'static str,
    },
    /// The reverse direction of the same hole: a band publishes a post byte for a store the
    /// arrival column says never fired.
    PostWitnessWithoutArrival {
        ph_label: &'static str,
        band: &'static str,
    },
    /// The register of nine is no longer exactly the image's absolute-write class for `$04A5`.
    CensusRosterDiffersFromByteCensus { found: Vec<u32>, registered: usize },
    /// A census row does not sit on the opcode bytes its mnemonic needs.
    CensusSiteOffOpcodeBytes {
        ph_label: &'static str,
        phys: u32,
        found: [u8; 3],
    },
    /// The boot clear became visible to a direct-opcode census, or its span stopped adding up:
    /// in both cases the "the census has a blind spot, and this is it" wording is now false.
    BootIndirectCensusBlindSpotBroken { phys: u32 },
    /// A census row's opcode is not in [`prg_instruction_width`], so its station cannot be
    /// computed from bytes: the row is dropped from the station arithmetic and named here
    /// instead of being keyed at an assumed width.
    CensusStationWidthUnknown { ph_label: &'static str, opcode: u8 },
    /// The image no longer holds the two bytes this register declares for the boot clear.
    /// Until P5c85 the `bytes` field was compared only against a leg's own literal, never
    /// against the ROM from inside the finding set — and this is the one writer their decode
    /// channel cannot enumerate (indirect store), so it had no byte arm anywhere.
    BootIndirectBytesOffImage { phys: u32, found: [u8; 2] },
    /// A pinned byte run moved, disappeared, or gained a second occurrence, so the mechanism it
    /// was pinned for is no longer the one in the image.
    CensusByteRunMoved {
        label: &'static str,
        expected_phys: u32,
        found: Vec<u32>,
    },
    /// The shared `$EC`-arming preamble no longer occurs at exactly the three published offsets,
    /// so the claim that the byte class cannot separate the wait loop from the load ring needs
    /// rewriting.
    SharedPreambleSitesDiffer { found: Vec<u32> },
    /// The published alias candidate rows are no longer nineteen loads plus one store in the
    /// image. Either their scan changed what it collects, or the ROM moved; the reading this
    /// register records has to be re-derived either way.
    AliasPublishedClassDiffers { loads: usize, stores: usize },
    /// This crate's own indexed-store candidate set no longer recomputes to what is registered.
    AliasStoreSetDiffers { found: Vec<u32>, registered: usize },
    /// The whole-image alias count moved, so the window-relative wording around the alias class
    /// has to be re-checked before anything quotes "the alias candidates".
    AliasUnboundedCountDiffers { found: usize },
    /// A row of the `$EC` gap classification is no longer in the recomputed gap between the
    /// image's `sta $ec` occurrences and their eight-site roster. The classification then
    /// describes a site that the class no longer contains.
    EcGapClassRowOffGapSet {
        ph_label: &'static str,
        gap: Vec<u32>,
    },
    /// The `$E0` bit-4 wait loop's `INC $04A5` is now registered as a writer row, or some band
    /// shows it firing. Today it is attributed **and** unobserved, which is exactly what lets
    /// A-1 keep calling `$04A5` a counter rather than a beat source; either change means that
    /// sentence has to be revisited with it.
    WaitLoopRegisteredAsBeatSource { observed_bands: Vec<&'static str> },
    /// A store row whose value proof abstained lost its dynamic witness, so nothing in either
    /// leg says the bytes are executed at all.
    AbstainedValueWithoutDynamicWitness { ph_label: &'static str },
    /// Their published alias table no longer lists the eight offsets this crate registered.
    /// Either their scan moved, or their generator moved again after P5b151 — either way the
    /// sentence "their alias face and my store register are the same eight sites" needs
    /// re-deriving from the file rather than from memory.
    PublishedAliasRowsDiffers { found: Vec<u32> },
    /// One of their published rows sits at a registered offset with different geometry. The
    /// field name is in the finding because the four fields mean four different things:
    /// `mn`/`form` is a decoding change, `base`/`reach` is an arithmetic change, `inRange` is
    /// a change in **their declaration** face.
    PublishedAliasRowFieldsDiffer {
        ph_label: String,
        field: &'static str,
        published: String,
        registered: String,
    },
    /// Their whole-image alias count moved, either against this crate's constant or against
    /// this crate's own recomputation of the same rule. The number is a scan count and not a
    /// candidate ceiling, and both halves of that sentence depend on it not moving.
    PublishedAliasWideCountDiffers { found: usize },
    /// Their `bank` column is no longer `ph >> 14`, so the column is counting in some other
    /// coordinate. That is the failure that silently relabels a whole table: the numbers stay
    /// plausible and every row's address changes meaning.
    PublishedBankCoordinateDiffers {
        ph_label: String,
        published: u32,
        by_shift_14: u32,
    },
    /// The `pinfail` column summed over my nine band rows no longer equals the total their
    /// P5b154 survey publishes for that key: a band or a key has been dropped or moved between
    /// columns, and the arrival-channel readings quoted from here are stale.
    PinFailArrivalChannelTotalDiffers {
        key: &'static str,
        published: usize,
        summed: usize,
    },
    /// The attribution register carries a row for an offset this crate no longer publishes,
    /// so the classification is attached to nothing.
    AliasAttributionRowOffRegister { ph_label: String },
    /// Their checksums file no longer archives one of the two superseded shas, so the
    /// superseded twenty-row reading in [`W4A5_ALIAS_PUBLISHED_AS_LOAD`] has lost the only
    /// external witness that the offsets came from their file.
    SupersededRevisionUnarchived { which: &'static str, sha: String },
    /// The citation scanner found nothing to check. A leg that has no pins passes for the
    /// wrong reason, which is the failure this batch exists to close.
    CitedEvidencePinListEmpty,
    /// A citation names an evidence file with a hash that is not sixty-four hex digits — a
    /// prefix, which reads like a pin to a person and is not one to a machine.
    CitedEvidenceCitationTruncated {
        file: String,
        found_in: String,
        token: String,
    },
    /// One evidence file is cited under two different shas inside this crate.
    CitedEvidenceDoublePinned { file: String, shas: Vec<String> },
    /// A cited file changed under a citation that still looked valid. The citation, the
    /// sentences that quote it, and the numbers this crate carries from it all need rereading
    /// before anything quotes them again.
    CitedEvidenceMoved {
        file: String,
        cited: String,
        actual: String,
    },
    /// A cited file cannot be read at all, so its citation cannot be checked from here.
    CitedEvidenceUnresolvable { file: String },
    /// Their family file carries a schema name this crate did not read. Every field the
    /// reader wants is keyed off that name, so a v3 that renames its columns would otherwise
    /// be read as a file full of zeros — the optimistic direction of failure.
    FamilySchemaDiffers { found: String },
    /// A band this crate carries a census row for is gone from their family file, so the
    /// channel cross-check silently stopped covering that band.
    FamilyBandMissing { band: &'static str },
    /// The set of `$04A5` writer stations their family channel publishes for a band is no
    /// longer the set this crate's census row carries. Two channels of one instrument naming
    /// different writers is not a new measurement; it is one of them having moved.
    FamilyA45SiteSetDiffers {
        band: &'static str,
        published: Vec<String>,
        registered: Vec<String>,
    },
    /// A station both channels report disagrees about how many writes it made.
    FamilyA45CountDiffers {
        band: &'static str,
        ph_label: String,
        published: usize,
        registered: usize,
    },
    /// A band's `$04A5` total moved between the two channels.
    FamilyA45BandTotalDiffers {
        band: &'static str,
        published: usize,
        registered: usize,
    },
    /// A station inside their measured family span showed up as a `$04A5` writer. This is the
    /// one family arm that is a fact about the machine rather than about a file: it retires
    /// this crate's sentence that the five alias candidates were never observed writing the
    /// cell, and the alias rows' abstentions would have to be re-derived with it.
    FamilyAliasWriterObserved {
        band: &'static str,
        ph_label: String,
    },
    /// An entry-side count this crate transcribed is no longer what their file publishes.
    FamilyEntryCountDiffers {
        band: &'static str,
        key: String,
        published: usize,
        registered: usize,
    },
    /// Their per-band `famEntry` column and their own `unions.famEntry` table disagree about
    /// the same count: a band was dropped from one of the two, or one column was re-scaled
    /// and the other was not.
    FamilyEntryColumnDiffers {
        band: &'static str,
        key: String,
        published: usize,
        union: usize,
    },
    /// A band reported **more** family-head entries than it can name `JSR $BDFB` returns for,
    /// which is the direction their funnel never showed and the direction that would mean an
    /// unnamed way into the family.
    FamilyEntryFunnelResidue {
        band: &'static str,
        entry: usize,
        jsr_named: usize,
    },
    /// A band moved between "head count equals the named-return sum" and "the sum is larger".
    /// The shape is a band reading registered band by band, so a flip is a new reading rather
    /// than the same reading copied better.
    FamilyEntryEqualityPatternDiffers {
        band: &'static str,
        entry: usize,
        jsr_named: usize,
    },
    /// An archive line carries one of the superseded hashes but no longer names the file it
    /// belongs to, so the hash survives and its referent does not.
    SupersededRevisionLineUnnamed { which: &'static str, sha: String },
    /// A claim somebody withdrew has come back into the text this crate owns, usually as a
    /// paraphrase that no longer says it was ever withdrawn.
    WithdrawnClaimPresent {
        claim: &'static str,
        found_in: String,
        line: usize,
    },
    /// Their JSR-attribution file carries a schema this crate did not read, so every field name
    /// the reader uses is about something else.
    JsrAttrSchemaDiffers { found: String },
    /// One of the bands this crate's call-count register is copied from is gone from their
    /// attribution file, so those rows are no longer anyone's reading.
    JsrAttrBandMissing { band: &'static str },
    /// A count this crate transcribed from their attribution file moved.
    JsrAttrCountDiffers {
        band: &'static str,
        key: &'static str,
        published: usize,
        registered: usize,
    },
    /// Their own identity for the call count — the named `JSR $BDFB` stations sum to the
    /// adjacent-arrival count — no longer holds, so the column this crate calls "family calls"
    /// would be counting something its roster does not name.
    JsrCallCountIdentityDiffers {
        band: &'static str,
        sum_jsr_sites: usize,
        adjacent: usize,
    },
    /// Head arrivals no longer split into named-station calls plus the entries their file puts
    /// in `other`, so the head count stopped being "calls plus re-entry" and started being an
    /// unexplained total.
    JsrHeadSplitDiffers {
        band: &'static str,
        famhead: usize,
        calls: usize,
        other: usize,
    },
    /// A return-site column no longer equals its own JSR station plus the bypass column — the one
    /// identity that keeps a return-site sum from being read as a call count.
    JsrPostColumnSplitDiffers {
        band: &'static str,
        column: &'static str,
        post: usize,
        jsr_site: usize,
        bypass: usize,
    },
    /// Their bypass-gate file carries a schema this crate did not read, so the field names its
    /// reader uses are about something else.
    Gate12SchemaDiffers { found: String },
    /// A band this crate's gate rows are copied from is gone from their gate file.
    Gate12BandMissing { band: &'static str },
    /// A count this crate transcribed from their gate file moved.
    Gate12CountDiffers {
        band: &'static str,
        key: &'static str,
        published: usize,
        registered: usize,
    },
    /// A roster or value domain — who enters the fragment, which stations write the compared
    /// byte, which values that byte is seen holding — is no longer the one this crate copied.
    Gate12RosterDiffers {
        band: &'static str,
        column: &'static str,
        published: Vec<String>,
        registered: Vec<String>,
    },
    /// The gate stopped balancing: an entry that is not a sample, a sample that is neither
    /// outcome, or a histogram that does not add up to the sample count.
    Gate12OutcomeBalanceDiffers {
        band: &'static str,
        entry: usize,
        gate: usize,
        taken: usize,
        not_taken: usize,
        other: usize,
        gate_histogram: usize,
    },
    /// The accumulator disagreed with the compared cell at some sample, so inside the measured
    /// window that cell can no longer be named as the operand.
    Gate12ComparedCellUnnamed { band: &'static str, mismatch: usize },
    /// An outcome side showed a value this crate does not carry for it, which is the day the
    /// registered reading of the comparison stops being the whole story.
    Gate12OutcomeValueOutside {
        band: &'static str,
        column: &'static str,
        value: String,
    },
    /// A shape this crate keeps in the **writer-only** column appeared at the gate, merging the
    /// two domains the register exists to keep apart.
    Gate12WriterDomainAtGate { band: &'static str, value: String },
    /// The gate's outcome count and the arrival channel's count for the same quantity disagree,
    /// which leaves each column named by one channel instead of two.
    Gate12CrossChannelDiffers {
        band: &'static str,
        column: &'static str,
        gate_channel: usize,
        arrival_channel: usize,
    },
    /// Their dispatcher file (`dd2-dispatcher/v1`) stopped being the schema this crate read, so
    /// the columns below were copied out of something else.
    DispatcherSchemaDiffers { found: String },
    /// Their landing file (`dd2-dispatch-targets/v1`) stopped being the schema this crate read.
    LandingSchemaDiffers { found: String },
    /// A band this crate's dispatch register is copied from is gone from either file, so those
    /// rows are nobody's reading any more.
    DispatchBandMissing { band: &'static str },
    /// A count this crate transcribed from their two files moved.
    DispatchCountDiffers {
        band: &'static str,
        key: &'static str,
        published: usize,
        registered: usize,
    },
    /// The PRG window signature at dispatch time moved, which is the condition the counts were
    /// taken under rather than one of the counts.
    DispatchSignatureDiffers {
        band: &'static str,
        published: String,
        registered: String,
    },
    /// The set of table indices this band ever dispatched with is no longer the roster this crate
    /// copied — the reading that `pause` never selected two of the twelve.
    DispatchIndexRosterDiffers {
        band: &'static str,
        published: Vec<String>,
        registered: Vec<String>,
    },
    /// The dispatcher stopped balancing: the three successor columns no longer cover the
    /// dispatches, or one of its two histograms no longer counts them.
    DispatchLedgerDiffers {
        band: &'static str,
        dispatches: usize,
        landed_ok: usize,
        nmi: usize,
        other: usize,
        index_histogram: usize,
        landing_histogram: usize,
    },
    /// The interval ledger stopped closing: intervals do not equal the landed dispatches, closes
    /// do not equal opens, an interval is still open at the end, or more intervals were cut by a
    /// reset than that band's boots can account for.
    DispatchIntervalLedgerDiffers {
        band: &'static str,
        opened: usize,
        closed: usize,
        opened_total: usize,
        landed_ok: usize,
        closed_at_boot: usize,
        boots: usize,
        unbalanced: usize,
    },
    /// A landing's closure reasons no longer partition its intervals, so the split this crate
    /// aggregates would be a sample of the buckets rather than the whole.
    DispatchReasonSplitDiffers {
        band: &'static str,
        target: String,
        reason_total: usize,
        events: usize,
    },
    /// Their depth model gave up for a reason this crate has never registered, so the aggregate
    /// below silently stops being the whole story.
    DispatchReasonBucketUnregistered {
        band: &'static str,
        target: String,
        bucket: String,
    },
    /// A landing other than the no-op one handed control back, which is the day "of the twelve
    /// landings, one returns and eleven do not" stops being the reading.
    DispatchReturnOutsideNoopTarget {
        band: &'static str,
        target: String,
        rts: usize,
    },
    /// The no-op landing is no longer one instruction, one cell, and a one-cell set, so the single
    /// landing whose shape could be read as ownership is no longer that shape.
    DispatchNoopTargetNotNoop {
        band: &'static str,
        target: String,
        events: usize,
        single_instruction: usize,
        max_ins: usize,
        set_size: usize,
    },
    /// The `cap` bucket disagrees with the 400-instruction ceiling this crate registers, so the
    /// bucket would count intervals their model never ran out of patience on.
    DispatchCapCeilingMoved {
        band: &'static str,
        target: String,
        max_ins: usize,
        cap_bucket: usize,
    },
    /// The cell that every non-noop landing's execution set bottoms at moved, so the shape that
    /// *forbids* reading `setSize` as ownership would be a different shape.
    DispatchSetFloorMoved {
        band: &'static str,
        target: String,
        set_min: String,
    },
    /// A landing's interval count exceeded the dispatcher's count for the same target, which is
    /// the impossible direction: every intervalled dispatch is also a counted arrival.
    DispatchLandingCellInverted {
        band: &'static str,
        target: String,
        dispatched: usize,
        events: usize,
    },
    /// The per-cell deltas between the two files no longer add up to the band's preemption count,
    /// so the difference between the two counts is no longer fully explained by the NMIs.
    DispatchNmiLandingTotalDiffers {
        band: &'static str,
        delta_total: usize,
        nmi: usize,
    },
    /// The cells the deltas sit at are not the cells this crate registered, which is the same
    /// total arrived at by a different story.
    DispatchNmiLandingCellsDiffer {
        band: &'static str,
        published: Vec<String>,
        registered: Vec<String>,
    },
    /// The `Y → target` table the dispatcher publishes is no longer the map this crate copied, so
    /// the per-band joins above matched on a different map than the file reads.
    DispatchIndexMapDiffers {
        index: &'static str,
        published: String,
        registered: String,
    },
    /// An index was dispatched with but its landing opened no intervals, which leaves the two
    /// files disagreeing about that index with no preemption to account for it.
    DispatchIndexLandingMissing {
        band: &'static str,
        index: &'static str,
        target: String,
    },
    /// The selector `$00` no longer lands on the no-op target's count in both channels, so the one
    /// landing this crate can point at by selector is no longer that one.
    DispatchSelectorZeroDiffers {
        band: &'static str,
        selector_zero: usize,
        dispatched: usize,
        events: usize,
    },
    /// The closure split derived from their landing file is no longer the split this crate
    /// registers. This is the arm that catches a silently re-introduced transcription typo.
    DispatchAggregateSplitDiffers {
        derived: W4A5DispatchAggregate,
        registered: W4A5DispatchAggregate,
    },
    /// No landing carried a closure reason at all, so the aggregate above was derived from an
    /// empty sample and proves nothing about the split.
    DispatchAggregateSplitUnwitnessed { bands: usize },
    /// The landing file names a producer, summarizer, dispatcher file, or tape whose identity it
    /// states in a form this crate cannot check (empty, non-hex, or a length that is not a full
    /// sha where a full sha is what the field claims to be).
    DispatchProvenanceUnclaimable { which: String, claimed: String },
    /// The bytes the landing file says produced it are not those bytes any more.
    DispatchProvenanceMoved {
        which: String,
        claimed: String,
        actual: String,
        path: String,
    },
    /// The thing the landing file names as its producer is not on this disk, so its claim is
    /// unverifiable here rather than false.
    DispatchProvenanceUnreadable {
        which: String,
        path: String,
        error: String,
    },
}

/// Which leg of `tests/tick_axis_audit.rs` answers for an arm of [`TickUpstreamFinding`].
///
/// The match is **exhaustive on purpose**: a new arm has to be given an owner before the
/// crate compiles, so it cannot join the enum and silently belong to no leg. Each leg of
/// the three-legged tick-upstream audit judges only its own arms, which is what keeps a
/// mutation in the byte arm from being caught by a ledger reading and vice versa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickUpstreamArm {
    /// The published ledgers and rosters, read as text: transcription and coherence.
    Transcription,
    /// The ROM image itself: do the registered sites hold the bytes their mnemonic needs.
    Bytes,
    /// Attribution: which driver site answers for a row whose chain station is silent.
    Attribution,
}

impl TickUpstreamFinding {
    /// The leg that owes this arm an answer.
    #[must_use]
    pub fn arm(&self) -> TickUpstreamArm {
        match self {
            TickUpstreamFinding::SiteSpelling { .. }
            | TickUpstreamFinding::RowWithoutLandedCitation { .. }
            | TickUpstreamFinding::LedgerResidue { .. }
            | TickUpstreamFinding::HeadEdgeBalanceBroken { .. }
            | TickUpstreamFinding::WindowSpanDisagrees { .. }
            | TickUpstreamFinding::WriterSpanBroken { .. }
            | TickUpstreamFinding::LegacyWriterLabelOutsideSpan { .. }
            | TickUpstreamFinding::StarveRowNotSingleBoot { .. }
            | TickUpstreamFinding::StarveWindowOutsideLedgerWindow { .. }
            | TickUpstreamFinding::CrossBandColumnDiffers { .. }
            | TickUpstreamFinding::CrossBandExpectedDifferenceMerged { .. }
            | TickUpstreamFinding::CensusKeysUnregistered { .. }
            | TickUpstreamFinding::CensusStationWidthUnknown { .. }
            | TickUpstreamFinding::CensusSumDiffersFromTotal { .. }
            | TickUpstreamFinding::CensusClosureResidue { .. }
            | TickUpstreamFinding::BootRowDisagreesWithBoots { .. }
            | TickUpstreamFinding::CensusMultiplicandDiffers { .. }
            | TickUpstreamFinding::StaticValueDisagreesWithObservedPost { .. }
            | TickUpstreamFinding::CountdownSplitDiffers { .. }
            | TickUpstreamFinding::PinFailRowWithoutCount { .. }
            | TickUpstreamFinding::SiteWitnessClaimDiffers { .. }
            | TickUpstreamFinding::PostWithoutArrivalWitness { .. }
            | TickUpstreamFinding::PostWitnessWithoutArrival { .. }
            | TickUpstreamFinding::AliasAttributionRowOffRegister { .. }
            | TickUpstreamFinding::PinFailArrivalChannelTotalDiffers { .. }
            | TickUpstreamFinding::SupersededRevisionUnarchived { .. }
            | TickUpstreamFinding::CitedEvidencePinListEmpty
            | TickUpstreamFinding::CitedEvidenceCitationTruncated { .. }
            | TickUpstreamFinding::CitedEvidenceDoublePinned { .. }
            | TickUpstreamFinding::CitedEvidenceMoved { .. }
            | TickUpstreamFinding::CitedEvidenceUnresolvable { .. }
            | TickUpstreamFinding::FamilySchemaDiffers { .. }
            | TickUpstreamFinding::FamilyBandMissing { .. }
            | TickUpstreamFinding::FamilyA45SiteSetDiffers { .. }
            | TickUpstreamFinding::FamilyA45CountDiffers { .. }
            | TickUpstreamFinding::FamilyA45BandTotalDiffers { .. }
            | TickUpstreamFinding::FamilyAliasWriterObserved { .. }
            | TickUpstreamFinding::FamilyEntryCountDiffers { .. }
            | TickUpstreamFinding::FamilyEntryColumnDiffers { .. }
            | TickUpstreamFinding::FamilyEntryFunnelResidue { .. }
            | TickUpstreamFinding::FamilyEntryEqualityPatternDiffers { .. }
            | TickUpstreamFinding::SupersededRevisionLineUnnamed { .. }
            | TickUpstreamFinding::WithdrawnClaimPresent { .. }
            | TickUpstreamFinding::JsrAttrSchemaDiffers { .. }
            | TickUpstreamFinding::JsrAttrBandMissing { .. }
            | TickUpstreamFinding::JsrAttrCountDiffers { .. }
            | TickUpstreamFinding::JsrCallCountIdentityDiffers { .. }
            | TickUpstreamFinding::JsrHeadSplitDiffers { .. }
            | TickUpstreamFinding::JsrPostColumnSplitDiffers { .. }
            | TickUpstreamFinding::Gate12SchemaDiffers { .. }
            | TickUpstreamFinding::Gate12BandMissing { .. }
            | TickUpstreamFinding::Gate12CountDiffers { .. }
            | TickUpstreamFinding::Gate12RosterDiffers { .. }
            | TickUpstreamFinding::Gate12OutcomeBalanceDiffers { .. }
            | TickUpstreamFinding::Gate12ComparedCellUnnamed { .. }
            | TickUpstreamFinding::Gate12OutcomeValueOutside { .. }
            | TickUpstreamFinding::Gate12WriterDomainAtGate { .. }
            | TickUpstreamFinding::Gate12CrossChannelDiffers { .. }
            | TickUpstreamFinding::DispatcherSchemaDiffers { .. }
            | TickUpstreamFinding::LandingSchemaDiffers { .. }
            | TickUpstreamFinding::DispatchBandMissing { .. }
            | TickUpstreamFinding::DispatchCountDiffers { .. }
            | TickUpstreamFinding::DispatchSignatureDiffers { .. }
            | TickUpstreamFinding::DispatchIndexRosterDiffers { .. }
            | TickUpstreamFinding::DispatchLedgerDiffers { .. }
            | TickUpstreamFinding::DispatchIntervalLedgerDiffers { .. }
            | TickUpstreamFinding::DispatchReasonSplitDiffers { .. }
            | TickUpstreamFinding::DispatchReasonBucketUnregistered { .. }
            | TickUpstreamFinding::DispatchReturnOutsideNoopTarget { .. }
            | TickUpstreamFinding::DispatchNoopTargetNotNoop { .. }
            | TickUpstreamFinding::DispatchCapCeilingMoved { .. }
            | TickUpstreamFinding::DispatchSetFloorMoved { .. }
            | TickUpstreamFinding::DispatchLandingCellInverted { .. }
            | TickUpstreamFinding::DispatchNmiLandingTotalDiffers { .. }
            | TickUpstreamFinding::DispatchNmiLandingCellsDiffer { .. }
            | TickUpstreamFinding::DispatchIndexMapDiffers { .. }
            | TickUpstreamFinding::DispatchIndexLandingMissing { .. }
            | TickUpstreamFinding::DispatchSelectorZeroDiffers { .. }
            | TickUpstreamFinding::DispatchAggregateSplitDiffers { .. }
            | TickUpstreamFinding::DispatchAggregateSplitUnwitnessed { .. }
            | TickUpstreamFinding::DispatchProvenanceUnclaimable { .. }
            | TickUpstreamFinding::DispatchProvenanceMoved { .. }
            | TickUpstreamFinding::DispatchProvenanceUnreadable { .. } => {
                TickUpstreamArm::Transcription
            }
            TickUpstreamFinding::SiteCoordinate { .. }
            | TickUpstreamFinding::SiteBytesDiffer { .. }
            | TickUpstreamFinding::FarWrapPatternRosterDiffers { .. }
            | TickUpstreamFinding::ObservedWriterOutsideBytePatterns { .. }
            | TickUpstreamFinding::CounterWriterWidthNotFromBytes { .. }
            | TickUpstreamFinding::NmiVectorTargetDiffers { .. }
            | TickUpstreamFinding::NmiChainRunMoved { .. }
            | TickUpstreamFinding::NmiRosterByteCountDiffers { .. }
            | TickUpstreamFinding::EscapeReturnOffRosterPattern { .. }
            | TickUpstreamFinding::RosterSiteOffBytePattern { .. }
            | TickUpstreamFinding::CensusRosterDiffersFromByteCensus { .. }
            | TickUpstreamFinding::CensusSiteOffOpcodeBytes { .. }
            | TickUpstreamFinding::BootIndirectCensusBlindSpotBroken { .. }
            | TickUpstreamFinding::BootIndirectBytesOffImage { .. }
            | TickUpstreamFinding::CensusByteRunMoved { .. }
            | TickUpstreamFinding::SharedPreambleSitesDiffer { .. }
            | TickUpstreamFinding::AliasPublishedClassDiffers { .. }
            | TickUpstreamFinding::AliasStoreSetDiffers { .. }
            | TickUpstreamFinding::AliasUnboundedCountDiffers { .. }
            | TickUpstreamFinding::EcGapClassRowOffGapSet { .. }
            | TickUpstreamFinding::PublishedAliasRowsDiffers { .. }
            | TickUpstreamFinding::PublishedAliasRowFieldsDiffer { .. }
            | TickUpstreamFinding::PublishedAliasWideCountDiffers { .. }
            | TickUpstreamFinding::PublishedBankCoordinateDiffers { .. } => TickUpstreamArm::Bytes,
            TickUpstreamFinding::UnknownDriverSite { .. }
            | TickUpstreamFinding::SilentChainWithoutStructuralReason { .. }
            | TickUpstreamFinding::EscapeCauseReachesRingRow { .. }
            | TickUpstreamFinding::WaitLoopRegisteredAsBeatSource { .. }
            | TickUpstreamFinding::AbstainedValueWithoutDynamicWitness { .. } => {
                TickUpstreamArm::Attribution
            }
        }
    }
}

/// Coherence of the three registers above, plus the driver attribution carried on
/// [`TICK_AXIS_RING_WITHOUT_CHAIN`]. Nothing here reads the ROM; the byte-level arms are
/// in [`tick_upstream_rom_findings`], which the same leg calls.
#[must_use]
pub fn tick_upstream_findings() -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for site in FAR_WRAP_CALL_SITES {
        if !site.spelling_ok() {
            findings.push(TickUpstreamFinding::SiteSpelling {
                jsr_log: site.jsr_log,
                ret_log: site.ret_log,
            });
        }
        if !site.coordinate_ok() {
            findings.push(TickUpstreamFinding::SiteCoordinate {
                log: site.jsr_log,
                phys: site.jsr_phys,
            });
        }
        if landed_sha(site.cites).is_none() {
            findings.push(TickUpstreamFinding::RowWithoutLandedCitation { row: site.jsr_log });
        }
    }
    for writer in TICK_COUNTER_WRITERS {
        if !writer.span_ok() {
            findings.push(TickUpstreamFinding::WriterSpanBroken {
                tail_log: writer.tail_log,
            });
        }
        if !writer.coordinate_ok() {
            findings.push(TickUpstreamFinding::SiteCoordinate {
                log: writer.tail_log,
                phys: writer.tail_phys,
            });
        }
        if landed_sha(writer.cites).is_none() {
            findings.push(TickUpstreamFinding::RowWithoutLandedCitation {
                row: writer.tail_log,
            });
        }
    }
    let legacy = log_label(LEGACY_A1_SECOND_WRITER_LOG);
    let reconciled = legacy.is_some_and(|legacy| {
        TICK_COUNTER_WRITERS.iter().any(|writer| {
            match (
                log_label(writer.start_log.unwrap_or_default()),
                log_label(writer.tail_log),
            ) {
                (Some(start), Some(tail)) => {
                    writer.instr == "INC $04A5"
                        && writer.byte_len == 3
                        && u32::from(start) <= u32::from(legacy)
                        && u32::from(legacy) < u32::from(tail)
                }
                _ => false,
            }
        })
    });
    if !reconciled {
        findings.push(TickUpstreamFinding::LegacyWriterLabelOutsideSpan {
            label: LEGACY_A1_SECOND_WRITER_LOG,
        });
    }
    for run in TICK_UPSTREAM_RUNS {
        if landed_sha(run.cites).is_none() {
            findings.push(TickUpstreamFinding::RowWithoutLandedCitation { row: run.band_key });
        }
        let span = run.window_span();
        if span != Some(run.frames_published) {
            findings.push(TickUpstreamFinding::WindowSpanDisagrees {
                band: run.band_key,
                window: run.window,
                frames_published: run.frames_published,
                span,
            });
        }
        for (ledger, residue) in [
            ("ring = chain + title loop + one-shot", run.ring_residue()),
            ("arrivals = ring + reentry", run.arrival_residue()),
            (
                "writes = 2 x tickinc + boot + load loop",
                run.w4a5_residue(),
            ),
        ] {
            if residue != 0 {
                findings.push(TickUpstreamFinding::LedgerResidue {
                    band: run.band_key,
                    ledger,
                    residue,
                });
            }
        }
        let balance = run.head_edge_balance();
        if balance != 0 {
            findings.push(TickUpstreamFinding::HeadEdgeBalanceBroken {
                band: run.band_key,
                imbalance: balance,
            });
        }
    }
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        for site in row.driver_sites.iter().copied() {
            let Some(found) = FAR_WRAP_CALL_SITES
                .iter()
                .find(|known| known.jsr_log == site)
            else {
                findings.push(TickUpstreamFinding::UnknownDriverSite {
                    band: row.band,
                    site,
                });
                continue;
            };
            if row.chain_entries == 0 && found.reaches_tick_head {
                findings.push(TickUpstreamFinding::SilentChainWithoutStructuralReason {
                    band: row.band,
                    site,
                });
            }
        }
    }
    findings
}

/// The byte-level arms: the register's addresses checked against the bytes the
/// repository carries. Empty means the roster points where it says it points, and the
/// image holds no `JSR $FC43` outside it. Both classes are **static** — nothing here
/// observed an execution, and a byte pattern is not a decoded site.
#[must_use]
pub fn tick_upstream_rom_findings(image: &crate::prgimage::PrgImage) -> Vec<TickUpstreamFinding> {
    let mut findings = tick_upstream_findings();
    let jsr_sites = byte_pattern_sites(image, &JSR_FAR_WRAP_BYTES);
    let registered: Vec<u32> = FAR_WRAP_CALL_SITES
        .iter()
        .map(|site| site.jsr_phys)
        .collect();
    if jsr_sites != registered {
        findings.push(TickUpstreamFinding::FarWrapPatternRosterDiffers {
            found: jsr_sites,
            registered: registered.len(),
        });
    }
    for site in FAR_WRAP_CALL_SITES {
        let found = image.window::<3>(site.jsr_phys);
        if found != JSR_FAR_WRAP_BYTES {
            findings.push(TickUpstreamFinding::SiteBytesDiffer {
                jsr_log: site.jsr_log,
                jsr_phys: site.jsr_phys,
                found,
            });
        }
    }
    let inc_sites = byte_pattern_sites(image, &INC_04A5_BYTES);
    for writer in TICK_COUNTER_WRITERS {
        let Some(start) = log_label(writer.start_log.unwrap_or_default()) else {
            continue;
        };
        let expected_phys = u32::from(start) + 0x1_0000;
        if !inc_sites.contains(&expected_phys) {
            findings.push(TickUpstreamFinding::ObservedWriterOutsideBytePatterns {
                tail_log: writer.tail_log,
                expected_phys,
            });
        }
        let from_bytes = writer.width_from_bytes(image);
        if from_bytes != Some(writer.byte_len as u32) {
            findings.push(TickUpstreamFinding::CounterWriterWidthNotFromBytes {
                tail_log: writer.tail_log,
                byte_len: writer.byte_len,
                from_bytes,
            });
        }
    }
    findings
}

/// The gap between the ROM's byte patterns for `$04A5` writes and what five bands
/// observed: `(occurrences of `[`INC_04A5_BYTES`]` with no observed station, all
/// occurrences of `[`STA_04A5_BYTES`]`)`. Returned as two lists rather than one count
/// because the two are different classes from the roster, and neither is a domain: an
/// unobserved occurrence is the ROM saying the band never went there, not a writer the
/// roster missed.
#[must_use]
pub fn tick_writer_gap_sites(image: &crate::prgimage::PrgImage) -> (Vec<u32>, Vec<u32>) {
    let observed: Vec<u32> = TICK_COUNTER_WRITERS
        .iter()
        .filter(|writer| writer.instr == "INC $04A5")
        .filter_map(|writer| log_label(writer.start_log.unwrap_or_default()))
        .map(|start| u32::from(start) + 0x1_0000)
        .collect();
    let unobserved_inc = byte_pattern_sites(image, &INC_04A5_BYTES)
        .into_iter()
        .filter(|phys| !observed.contains(phys))
        .collect();
    (unobserved_inc, byte_pattern_sites(image, &STA_04A5_BYTES))
}

/// One **published starvation window** from their P5b145: a stretch of one tape where the
/// scheduler parks in `JSR $FCD0` (screen off, NMI armed, `bne` self-loop) and the first
/// NMI leaves through the dispatcher's fast exit — `$FF71` turns NMI off, reads `$2002`,
/// eats the three-byte NMI frame plus the saved `$EC` with `4 x pla`, restores `$EC`, and
/// the `rts` lands back on the `JSR`'s own call site. Their §2 pairs the two sides at byte
/// level (`fcdIn.ret == stk == quickRts.pulled + 1`, seven pairs per band).
///
/// Two uses, and one thing this register is explicitly not.
///
///   * It is the only place in this whole exchange where "a video frame passed and no
///     logical tick happened" has a **named mechanism** instead of an inference. The scope
///     is two windows on two tapes, and the mechanism's own wording stays theirs: an
///     escape costs a VBlank. It does not define a tick, and this crate does not let that
///     sentence travel further than the two rows below.
///   * It **scopes** my own three [`RingWithoutChain`] rows. None of their windows overlaps
///     a starve window on the same tape, so this mechanism is not available as the reason
///     those rows' chain station reads zero —
///     [`TickUpstreamFinding::EscapeCauseReachesRingRow`] is the trip-wire, empty today on
///     purpose, and the rows' `driver_sites` stay `inferred`.
///   * It is **not** a fresh audit of the window-versus-prefix question that bit their
///     p122 batch. Their own file settles it: the `typeHist.frame` row (one event per frame
///     *inside* the window) equals the window's own span on both bands, which is pinned as
///     [`StarveWindow::frame_events`] — a count that moved away from the span would mean
///     these columns are prefix counts after all.
///
/// Cited, not recomputed: the counts are transcribed from their expect file and this crate
/// ran no tape. The byte-level legs are in [`nmi_chain_rom_findings`].
#[derive(Debug, Clone, Copy)]
pub struct StarveWindow {
    /// The key their expect file uses for the band.
    pub band_key: &'static str,
    /// Tape file, as their expect file's `tape` field spells it.
    pub tape: &'static str,
    /// The window, half-open, from their `win` field.
    pub window: &'static str,
    /// Their `frames` row: the window's own span, which `window_span` has to agree with.
    pub frames_published: usize,
    /// Their `typeHist.frame`: one event per frame **inside** the window. Equal to
    /// `frames_published` on both bands, which is what makes these window counts rather
    /// than prefix counts (the P5b122 shape, checked rather than assumed).
    pub frame_events: usize,
    /// Their `runFrames`: how far the harness ran, which is **not** what the columns count.
    pub run_frames: usize,
    /// Resets inside that run (`resetFrames` length). Zero on both bands, so these two rows
    /// are single-boot: the cross-boot hook challenge of P5b140 does not reach them.
    pub resets_in_run: usize,
    /// Spin/escape pairs (`spins` length) — the row's headline figure.
    pub escapes: usize,
    /// Arrivals at the fast-exit dispatcher (`pQuick`).
    pub quick_exits: usize,
    /// `JSR $FEAC` arrivals in the window (`nmiOn`).
    pub nmi_on: usize,
    /// `JSR $FEB8` arrivals in the window (`nmiOff`).
    pub nmi_off: usize,
    /// `$EC` writes at the spin body's own self-clear station (`ph$1fcd8`, value `$00`).
    pub ec_self_clear: usize,
    /// `$EC` writes at the fast exit's restore station (`ph$1ff83`).
    pub ec_restores: usize,
    /// `$EC` writes from the two arming stations (`arm40` plus `armC0`).
    pub ec_arm_writes: usize,
    /// Every `$EC` bus write in the window (`wEc` total).
    pub ec_writes_total: usize,
    /// Their `pB7cCount`: kept per row because it is **not** cross-band equal (204/237) and
    /// their §5 excludes it from the cross-band identity for that reason.
    pub p_b7c_events: usize,
    /// Return addresses of the escapes with counts — every one is a `JSR $FCD0` call site
    /// plus three, which is what makes "the escape returns to the caller" a statement about
    /// bytes and not about intent.
    pub escape_returns: &'static [(&'static str, usize)],
    /// The **video frame of each escape**, in table order, as their P5b146 §2 pairs them
    /// (that table's single `f(l12/advL4)` column is read by row index). Transcribed because
    /// it is the only column here able to say a frame lies inside the window or outside it:
    /// the histogram above is order-free and would survive an event being moved elsewhere on
    /// the tape, this one would not. Their loader batch's scope, not a measurement of mine.
    pub escape_frames: &'static [u64],
    /// `JSR $FEAC` arrival return addresses with counts.
    pub nmi_on_returns: &'static [(&'static str, usize)],
    /// `JSR $FEB8` arrival return addresses with counts.
    pub nmi_off_returns: &'static [(&'static str, usize)],
    /// Documents, sections, and full file shas the row is copied from.
    pub cites: &'static str,
}

impl StarveWindow {
    /// The half-open bounds of `window`, or `None` when the label is not `[a,b)`.
    #[must_use]
    pub fn window_bounds(&self) -> Option<(u64, u64)> {
        let inner = self.window.strip_prefix('[')?.strip_suffix(')')?;
        let (from, to) = inner.split_once(',')?;
        Some((from.trim().parse().ok()?, to.trim().parse().ok()?))
    }

    /// Frames the `window` label spans. Same shape as [`TickUpstreamRun::window_span`] so a
    /// retyped label on either register reddens the same kind of arm.
    #[must_use]
    pub fn window_span(&self) -> Option<usize> {
        let (from, to) = self.window_bounds()?;
        usize::try_from(to.checked_sub(from)?).ok()
    }

    /// Does this window cover every frame of `other` **and** name the same tape? The one
    /// relation between these rows and [`TICK_UPSTREAM_RUNS`] that holds in both registers,
    /// and it holds on both rows: each published starvation window sits inside a published
    /// tick-upstream window of the same tape.
    #[must_use]
    pub fn contains_run(&self, other: &TickUpstreamRun) -> bool {
        let (Some((from, to)), Some((run_from, run_to))) =
            (self.window_bounds(), bounds_of(other.window))
        else {
            return false;
        };
        self.tape == other.tape && run_from <= from && to <= run_to
    }

    /// Same question against a [`RingWithoutChain`] row, whose tape is the first word of its
    /// band label and whose window is the `window_label()` slice.
    #[must_use]
    pub fn overlaps_row(&self, row: &RingWithoutChain) -> bool {
        let (Some((from, to)), Some((row_from, row_to))) = (
            self.window_bounds(),
            bounds_of(row.window_label().unwrap_or("")),
        ) else {
            return false;
        };
        row.band.split_whitespace().next() == Some(tape_key(self.tape))
            && row_from < to
            && from < row_to
    }

    /// The chain-side columns their §5 publishes as **cross-band identical**. `pB7c` is not
    /// in the list: the two rows differ there (204/237) and their own batch says so.
    #[must_use]
    pub fn cross_band_columns(&self) -> Vec<(&'static str, usize)> {
        vec![
            ("escapes", self.escapes),
            ("quick exits", self.quick_exits),
            ("NMI-ON arrivals", self.nmi_on),
            ("NMI-OFF arrivals", self.nmi_off),
            ("$EC self-clears", self.ec_self_clear),
            ("$EC restores", self.ec_restores),
            ("$EC arming writes", self.ec_arm_writes),
            ("$EC writes", self.ec_writes_total),
            ("escape return sites", return_total(self.escape_returns)),
        ]
    }

    /// `escapes = quick exits`: every spin leaves through the fast exit and nothing else.
    /// Zero on both rows.
    #[must_use]
    pub fn escape_closure(&self) -> i64 {
        i64::try_from(self.escapes).unwrap_or(i64::MAX)
            - i64::try_from(self.quick_exits).unwrap_or(i64::MAX)
    }

    /// `wEc = 2 x escapes + arming writes`: each escape clears `$EC` once in the spin body
    /// and restores it once in the fast exit, and the only other writers in these windows
    /// are the two arming stations. Zero on both rows.
    #[must_use]
    pub fn ec_write_closure(&self) -> i64 {
        i64::try_from(self.ec_writes_total).unwrap_or(i64::MAX)
            - i64::try_from(2 * self.escapes + self.ec_arm_writes).unwrap_or(i64::MAX)
    }

    /// `restores = self-clears = escapes`: the clear-and-restore pair is exactly one per
    /// escape, so a `4 x pla` that ate one frame too many cannot hide in a total. Zero on
    /// both rows, both directions.
    #[must_use]
    pub fn restore_closure(&self) -> i64 {
        i64::try_from(self.ec_restores + self.ec_self_clear).unwrap_or(i64::MAX)
            - i64::try_from(2 * self.escapes).unwrap_or(i64::MAX)
    }

    /// `frame events = window span = frames published`: the window-scoped-versus-prefix
    /// check described on [`StarveWindow::frame_events`]. Zero on both rows.
    #[must_use]
    pub fn frame_closure(&self) -> i64 {
        i64::try_from(self.frame_events + self.frames_published).unwrap_or(i64::MAX)
            - 2 * i64::try_from(self.window_span().unwrap_or(usize::MAX)).unwrap_or(i64::MAX)
    }
}

/// `(log, count)` lists appear three times on a row; this is their sum.
#[must_use]
pub fn return_total(list: &[(&'static str, usize)]) -> usize {
    list.iter().map(|(_, count)| *count).sum()
}

/// Parse a half-open `[a,b)` label. Shared by the registers above, and by the legs, so the
/// same retyping mistake cannot pass one register and fail another.
#[must_use]
pub fn bounds_of(label: &str) -> Option<(u64, u64)> {
    let inner = label.strip_prefix('[')?.strip_suffix(')')?;
    let (from, to) = inner.split_once(',')?;
    Some((from.trim().parse().ok()?, to.trim().parse().ok()?))
}

/// `tapes/tape_play_l12.json` -> `tape_play_l12`. Their registers name a tape two ways
/// (a path in the expect file, a bare word at the head of a band label), and comparing the
/// two registers' windows only means something once the tape names are the same string.
#[must_use]
pub fn tape_key(tape: &str) -> &str {
    tape.rsplit('/')
        .next()
        .unwrap_or(tape)
        .strip_suffix(".json")
        .unwrap_or(tape)
}

/// Their two published starvation windows (P5b145 §2/§3, expect file §`bands`).
pub const STARVE_WINDOWS: [StarveWindow; 2] = [
    StarveWindow {
        band_key: "l12",
        tape: "tapes/tape_play_l12.json",
        window: "[9118,9338)",
        frames_published: 220,
        frame_events: 220,
        run_frames: 9_338,
        resets_in_run: 0,
        escapes: 7,
        quick_exits: 7,
        nmi_on: 3,
        nmi_off: 9,
        ec_self_clear: 7,
        ec_restores: 7,
        ec_arm_writes: 3,
        ec_writes_total: 17,
        p_b7c_events: 204,
        escape_returns: &[("$CD29", 3), ("$CDBA", 3), ("$E217", 1)],
        escape_frames: &[9121, 9125, 9239, 9243, 9329, 9335, 9336],
        nmi_on_returns: &[("$FB31", 2), ("$EED5", 1)],
        nmi_off_returns: &[
            ("$9506", 1),
            ("$FAB3", 1),
            ("$FAC6", 2),
            ("$CD2C", 3),
            ("$FB7A", 1),
            ("$E21A", 1),
        ],
        cites: "P5b145 s2/s3 plus evidence/p5b145_expect.json bands.l12, evidence/p5b145_nmi_chain.md sha256 63a7e24d08e9742b44813e2ed53c831c488fe3767c97b885d3713144b2a744c6 and evidence/p5b145_expect.json sha256 ba016ae9a19400f64022cbc5483d0e35bdd74c1d59a8aa8fe25de3db497b844c, plus their spin-upstream batch evidence/p5b146_spin_loader.md sha256 a1d4cc3a11e1b43573ceb186d7088dc679b012bb169a226d435b140609a7f966",
    },
    StarveWindow {
        band_key: "advL4",
        tape: "tapes/tape_advL4.json",
        window: "[9784,10037)",
        frames_published: 253,
        frame_events: 253,
        run_frames: 10_037,
        resets_in_run: 0,
        escapes: 7,
        quick_exits: 7,
        nmi_on: 3,
        nmi_off: 9,
        ec_self_clear: 7,
        ec_restores: 7,
        ec_arm_writes: 3,
        ec_writes_total: 17,
        p_b7c_events: 237,
        escape_returns: &[("$CD29", 3), ("$CDBA", 3), ("$E217", 1)],
        escape_frames: &[9787, 9791, 9963, 9967, 10028, 10034, 10035],
        nmi_on_returns: &[("$FB31", 2), ("$EED5", 1)],
        nmi_off_returns: &[
            ("$9506", 1),
            ("$FAB3", 1),
            ("$FAC6", 2),
            ("$CD2C", 3),
            ("$FB7A", 1),
            ("$E21A", 1),
        ],
        cites: "P5b145 s2/s3 plus evidence/p5b145_expect.json bands.advL4, evidence/p5b145_nmi_chain.md sha256 63a7e24d08e9742b44813e2ed53c831c488fe3767c97b885d3713144b2a744c6 and evidence/p5b145_expect.json sha256 ba016ae9a19400f64022cbc5483d0e35bdd74c1d59a8aa8fe25de3db497b844c, plus their spin-upstream batch evidence/p5b146_spin_loader.md sha256 a1d4cc3a11e1b43573ceb186d7088dc679b012bb169a226d435b140609a7f966",
    },
];

/// The three byte runs the NMI chain rests on, each of which this crate requires to occur
/// **exactly once** in the image and at the offset their §1/§2 publishes.
///
/// Why uniqueness instead of a decode: their §1 carries a self-correction (they first read
/// `bvc` as "V set" and had the bit-6 columns of the dispatch table inverted), and their
/// own §7 warning about linear disassembly of data regions is the reason this crate does
/// not hand-derive branch targets. A pinned byte run cannot repeat that mistake; a leg
/// that recomputes a branch order would just be a second reader with the same weakness.
/// So this crate pins the runs and leaves the **table** to them.
///
/// `JSR $FCD0`'s own spin body run is `pha; lda $ec; pha; lda #$00; sta $ec` plus the first
/// two bytes of the `lda $e9` that follows, and the fast-exit run is the whole `$FF71..$FF84`
/// block including the `4 x pla` and the `rts`. The 9-byte head of that block is **not**
/// unique (it also occurs at `ph$1feb9`), which is why these runs are the lengths they are —
/// the shortest unique run is the claim, not a convenience.
pub const NMI_CHAIN_RUNS: [(&str, &[u8], u32); 3] = [
    (
        "dispatch prologue $FF60",
        &[
            0x24, 0xEC, 0x10, 0x08, 0x50, 0x03, 0x4C, 0x9B, 0xEB, 0x4C, 0x6E, 0xEB, 0x50, 0x03,
            0x4C, 0x50, 0xEB,
        ],
        0x1_ff60,
    ),
    (
        "spin body $FCD0",
        &[0x48, 0xA5, 0xEC, 0x48, 0xA9, 0x00, 0x85, 0xEC, 0xA5, 0xE9],
        0x1_fcd0,
    ),
    (
        "fast exit $FF71",
        &[
            0xA5, 0xE9, 0x29, 0x7F, 0x85, 0xE9, 0x8D, 0x00, 0x20, 0xAD, 0x02, 0x20, 0x68, 0x68,
            0x68, 0x68, 0x85, 0xEC, 0x68, 0x60,
        ],
        0x1_ff71,
    ),
];

/// Vectors their §1/§2/§4 names, as `(label, vector phys, target)`. The `$FFFA` one is the
/// whole chain's entry point; the other two are pinned in the same arm because a wrong
/// bridge here would put the register's offsets under the wrong code.
pub const NMI_CHAIN_VECTORS: [(&str, u32, u16); 3] = [
    ("NMI", 0x1_fffa, 0xFF60),
    ("reset", 0x1_fffc, 0xFF85),
    ("IRQ", 0x1_fffe, 0xEC34),
];

/// The NMI chain's call families, with the **site count their §4 scan publishes**. Byte
/// occurrences, again, not decoded sites: an occurrence proves the three bytes are there.
pub const NMI_CHAIN_ROSTERS: [(&str, &[u8], usize); 4] = [
    ("JSR $FEB8 (NMI off)", &[0x20, 0xB8, 0xFE], 25),
    ("JSR $FEAC (NMI on)", &[0x20, 0xAC, 0xFE], 9),
    ("JSR $FCD0 (spin)", &[0x20, 0xD0, 0xFC], 15),
    ("JSR $FCE3 (screen-off tail)", &[0x20, 0xE3, 0xFC], 4),
];

/// The `$EC` flag's writers **as their §4 decodes them**: the six arming sites plus the
/// spin body's self-clear and the fast exit's restore. Eight sites under a heading that
/// counts seven — this crate transcribes the **list**, which is what a bus station has to
/// agree with, and the count-vs-list difference is a question back to them, not a fix here.
///
/// The byte pattern `85 EC` occurs **eleven** times in the image, so the roster is a strict
/// subset of a byte class again — the same two-calibre shape as [`TICK_COUNTER_WRITERS`] and
/// [`tick_writer_gap_sites`], on the flag that gates the dispatcher rather than on the tick
/// counter. The extra occurrences are `ph$45e6`, `ph$1f427`, `ph$1ffce`: the ROM saying those
/// bands never went there, **not** writers their scan missed. (The absolute form `8D EC 00`
/// is not in this class at all.)
pub const EC_WRITER_SITES: [&str; 8] = [
    "$EED0", "$EF9B", "$F0DC", "$F1C5", "$F33C", "$FB28", "$FCD6", "$FF81",
];

/// `sta $ec` (zero page) as two bytes.
pub const STA_EC_BYTES: [u8; 2] = [0x85, 0xEC];

/// The gap between the image's `sta $ec` occurrences and their decoded roster, in physical
/// offsets, ascending. A helper rather than a count so a leg can name the addresses and a
/// reader can see the class difference in the numbers.
#[must_use]
pub fn ec_writer_gap_sites(image: &crate::prgimage::PrgImage) -> Vec<u32> {
    let roster: Vec<u32> = EC_WRITER_SITES
        .iter()
        .filter_map(|site| log_label(site).map(u32::from))
        .map(|log| log + 0x1_0000)
        .collect();
    byte_pattern_sites(image, &STA_EC_BYTES)
        .into_iter()
        .filter(|phys| !roster.contains(phys))
        .collect()
}

/// Their §1 census rule as bytes: the nine **absolute** write opcodes the census accepts
/// (their file's own `opcodeSet`). Pinned because the census's blind spot is defined *against
/// this set* rather than in prose: [`W4A5_BOOT_INDIRECT`] is a store the census cannot see,
/// and in the nine bands it is the only such store. "Complete roster" and "complete list of
/// writers" are therefore two claims, and the gap between them has an address.
pub const W4A5_ABS_WRITE_OPCODES: [u8; 9] = [0x8D, 0x8C, 0x8E, 0xEE, 0xCE, 0x0E, 0x2E, 0x4E, 0x6E];

/// Instruction width **read off the opcode byte** instead of being written as a literal.
///
/// Their P5b161 ③ told every reader that reuses their decode idiom to take operands from the
/// PRG bytes, because `ST.dec` publishes no operand field for `md=a/A/B`. The same argument
/// applies one step further here: a station is "instruction start + instruction width", and a
/// width written as `+ 3` is a second copy of an answer the opcode already gives.
///
/// Deliberately **not** derived from [`W4A5_ABS_WRITE_OPCODES`]: "the census accepts these nine
/// opcodes" and "these nine opcodes are three bytes wide" are two claims, and if their set ever
/// grows the width table has to state a width out loud rather than inherit one. Anything
/// unlisted answers `None`, which reddens a leg instead of guessing — this is not a 6502
/// decoder, it is the width table for the station keys this crate actually computes.
#[must_use]
pub const fn prg_instruction_width(opcode: u8) -> Option<u32> {
    match opcode {
        // Absolute forms: opcode plus a little-endian 16-bit operand.
        0x8D | 0x8C | 0x8E | 0xEE | 0xCE | 0x0E | 0x2E | 0x4E | 0x6E => Some(3),
        // Indirect-indexed forms, the boot clear's class (`sta ($04),Y` = `91 04`).
        0x91 | 0xB1 => Some(2),
        _ => None,
    }
}

/// Indexed store/RMW forms whose operand plus `X` or `Y` could reach `$04A5`. This is the
/// class an absolute-address census skips **by construction**, which is why the alias question
/// is asked separately here ([`W4A5_ALIAS_STORE_SITES`]).
pub const W4A5_INDEXED_STORE_OPCODES: [u8; 10] =
    [0x99, 0x9D, 0x9E, 0x9C, 0x1E, 0x3E, 0x5E, 0x7E, 0xDE, 0xFE];

/// The cell the whole census is about.
pub const W4A5_CELL: u16 = 0x04_A5;

/// One of the nine sites their absolute-write census finds for `$04A5`, keeping the three
/// code-likeness judgements (`inRange` / block / alignment seed) **apart** as their file does,
/// instead of merging them into one boolean.
///
/// The type also keeps two kinds of witness apart, which is where this batch tightened
/// something of mine. `static_value` is what their restricted symbol walker could prove from
/// the ROM alone, and `None` records an *abstention*, never a guess. The **observed** post
/// value lives on the band rows ([`W4A5BandCensus::post_of`]), and the only place the two meet
/// is [`TickUpstreamFinding::StaticValueDisagreesWithObservedPost`]: `ph$1f0d7` proves `$60`
/// statically and posts `96` in the two bands that fire it.
///
/// `ph$192c2` is the case where the witnesses do **not** close, and it is worth reading
/// slowly. Their walker abstains (`in_range = false`); the image does hold `A9 40` two bytes
/// before the `STA` — but the byte before that immediate is an `RTS` at `ph$192bf`, so the
/// immediate is *linear adjacency*, not a proven basic block, which is exactly where their
/// walk had to stop. A bus reading of `$40` agreeing with a linear-adjacency reading of `#$40`
/// is a coincidence worth recording, not a second leg under the same conclusion.
#[derive(Debug, Clone, Copy)]
pub struct W4A5CensusSite {
    /// Physical offset of the instruction's first byte in the 256 KiB image (their `ph`).
    pub phys: u32,
    /// Their own printing of that offset, so a leg can name the address it is complaining
    /// about instead of a decimal.
    pub ph_label: &'static str,
    /// The logical label the machine would show: their file computes it as `ph & $FFFF`, so
    /// the two name one byte by definition and [`W4A5CensusSite::coordinate_ok`] says so.
    pub log_label: &'static str,
    pub opcode: u8,
    pub mnemonic: &'static str,
    /// Read-modify-write rows cost **two** bus writes per execution (write-back of the old
    /// value, then the new one). That multiplicand is the whole arithmetic of
    /// [`W4A5BandCensus::closure_residue`], so it is a field rather than a footnote.
    pub rmw: bool,
    /// What their §1 table publishes as the value written, `None` where the walker abstained
    /// or where the row is an increment with no immediate.
    pub static_value: Option<u8>,
    /// How that value was obtained, in their words where they gave them.
    pub value_proof: &'static str,
    /// Their `inRange` judgement, on its own, not folded with the other two.
    pub in_range: bool,
    /// Their §2's witness claim for this row: `Some(bands)` means the prose names exactly the
    /// bands that show an arrival (`Some(&[])` is an explicit "nine bands, zero"), and `None`
    /// means the prose makes no per-band witness claim to check. Recomputed from
    /// [`W4A5_BAND_CENSUS`]'s arrival columns by
    /// [`TickUpstreamFinding::SiteWitnessClaimDiffers`] — the only reason the field exists. The
    /// arrival columns are keyed by **physical** site, which is what keeps their `pinfail`
    /// rows (another bank retiring at the same arrival log) out of the witness set.
    pub witness_claim: Option<&'static [&'static str]>,
    pub role: &'static str,
    /// File and full sha the row is transcribed from.
    pub cites: &'static str,
}

impl W4A5CensusSite {
    /// Bus writes per execution.
    #[must_use]
    pub const fn multiplicand(&self) -> usize {
        if self.rmw {
            2
        } else {
            1
        }
    }

    /// `ph & $FFFF == log`, their own coordinate rule for this file.
    #[must_use]
    pub fn coordinate_ok(&self) -> bool {
        log_label(self.log_label).is_some_and(|log| u32::from(log) == self.phys & 0xffff)
    }

    /// The station this row's writes are keyed by: the address **after** the instruction, which
    /// is their P5b3 convention and the key of [`W4A5BandCensus::census_at`]. The width comes
    /// from the row's own opcode via [`prg_instruction_width`], never from a literal, so a row
    /// this crate cannot size is an abstention a leg has to report rather than a station
    /// guessed at.
    #[must_use]
    pub const fn station_phys(&self) -> Option<u32> {
        match prg_instruction_width(self.opcode) {
            Some(width) => Some(self.phys + width),
            None => None,
        }
    }

    /// The image holds this site's own opcode in front of the `$04A5` operand, and that opcode
    /// is one of the census's nine.
    #[must_use]
    pub fn bytes_ok(&self, image: &crate::prgimage::PrgImage) -> bool {
        image.window::<3>(self.phys) == [self.opcode, 0xa5, 0x04]
            && W4A5_ABS_WRITE_OPCODES.contains(&self.opcode)
    }
}

/// The census in ascending address order: five `STA`, three `INC`, one `DEC`. Nine is the
/// **byte census** count, recomputed independently from the repository's own ROM in
/// [`w4a5_abs_write_sites`]; the writers the nine bands actually observed are a different set,
/// and the arithmetic between the two is [`W4A5BandCensus`].
pub const W4A5_CENSUS_SITES: [W4A5CensusSite; 9] = [
    W4A5CensusSite {
        phys: 0x1_8ca3,
        ph_label: "ph$18ca3",
        log_label: "$8CA3",
        opcode: 0x8d,
        mnemonic: "STA abs",
        rmw: false,
        static_value: Some(0x00),
        value_proof: "loader ph$18c9e lda #$00, only a sta $065f between",
        in_range: true,
        witness_claim: Some(&[]),
        role: "loader row: static value, no dynamic witness in nine bands",
        cites: "P5b147 s1/s2.2, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_91be,
        ph_label: "ph$191be",
        log_label: "$91BE",
        opcode: 0x8d,
        mnemonic: "STA abs",
        rmw: false,
        static_value: Some(0x00),
        value_proof: "loader ph$191ac",
        in_range: true,
        witness_claim: Some(&[]),
        role: "loader row: static value, no dynamic witness in nine bands",
        cites: "P5b147 s1/s2.2, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_91d2,
        ph_label: "ph$191d2",
        log_label: "$91D2",
        opcode: 0x8d,
        mnemonic: "STA abs",
        rmw: false,
        static_value: Some(0x00),
        value_proof: "loader ph$191d0, same block one step",
        in_range: true,
        witness_claim: Some(&[]),
        role: "loader row: static value, no dynamic witness in nine bands",
        cites: "P5b147 s1/s2.2, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_92c2,
        ph_label: "ph$192c2",
        log_label: "$92C2",
        opcode: 0x8d,
        mnemonic: "STA abs",
        rmw: false,
        static_value: None,
        value_proof: "their walker abstains (inRange=false, beyondLastBlock=$30); the image does hold lda #$40 at ph$192c0, but ph$192bf is an RTS, so that immediate is linear adjacency and not a proven basic block",
        in_range: false,
        witness_claim: Some(&["l12", "advL4", "boss"]),
        role: "live, posts $40, routine and meaning unattributed; inRange=false yet compiled and executed",
        cites: "P5b147 s1/s2.3, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_edef,
        ph_label: "ph$1edef",
        log_label: "$EDEF",
        opcode: 0xee,
        mnemonic: "INC abs",
        rmw: true,
        static_value: None,
        value_proof: "increment: no immediate, the value is the counter's own previous byte",
        in_range: true,
        witness_claim: None,
        role: "the tickinc station: the row that moves with the beat",
        cites: "P5b147 s2.5, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_f0d7,
        ph_label: "ph$1f0d7",
        log_label: "$F0D7",
        opcode: 0x8d,
        mnemonic: "STA abs",
        rmw: false,
        static_value: Some(0x60),
        value_proof: "lda #$60 at ph$1f0cf, ldy #$80, then a must-take bne (LDY non-zero clears Z), so the lda #$30 in between is statically unreachable",
        in_range: true,
        witness_claim: Some(&["play1", "l12"]),
        role: "the $F0D7 event: posts $60 in the two bands that fire it",
        cites: "P5b147 s1/s2.2, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_f0f7,
        ph_label: "ph$1f0f7",
        log_label: "$F0F7",
        opcode: 0xce,
        mnemonic: "DEC abs",
        rmw: true,
        static_value: None,
        value_proof: "decrement of the value ph$1f0d7 just wrote: the 96 steps are that $60 counting down",
        in_range: true,
        witness_claim: None,
        role: "the countdown tail of the $F0D7 event, not an independent writer",
        cites: "P5b147 s2.4, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_f349,
        ph_label: "ph$1f349",
        log_label: "$F349",
        opcode: 0xee,
        mnemonic: "INC abs",
        rmw: true,
        static_value: None,
        value_proof: "spin counter inside the $E0 bit-4 wait loop whose body starts at ph$1f345",
        in_range: true,
        witness_claim: Some(&[]),
        role: "wait-loop spin counter: attributed, and still not a beat source",
        cites: "P5b147 s2.1, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
    W4A5CensusSite {
        phys: 0x1_f434,
        ph_label: "ph$1f434",
        log_label: "$F434",
        opcode: 0xee,
        mnemonic: "INC abs",
        rmw: true,
        static_value: None,
        value_proof: "increment inside the stage load ring",
        in_range: true,
        witness_claim: None,
        role: "stage load ring: one push per VBlank while the scheduling family stays silent",
        cites: "P5b147 s2.5, evidence/p5b147_w4a5_static.json sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d",
    },
];

/// The boot clear, which is **not** in the census: `sta ($04),Y` is an indirect store, so no
/// absolute-write opcode scan can find it and its address comes from a pointer the census
/// cannot enumerate. It is nevertheless a real writer — it is the row that closes every band's
/// total, once per boot.
///
/// This is the crate's standing lesson stated as a register: a byte-pattern census answers a
/// question about *opcodes*, and "the writer list is closed" is a different question, answered
/// here by their bus leg instead. The trip-wire is
/// [`TickUpstreamFinding::BootIndirectCensusBlindSpotBroken`] — if the boot row ever shows up
/// inside a direct-opcode census, or its span stops adding up, the sentence above has become
/// false and has to be rewritten rather than left claiming a blind spot that no longer exists.
#[derive(Debug, Clone, Copy)]
pub struct W4A5BootIndirect {
    pub phys: u32,
    pub bytes: [u8; 2],
    /// The station their census keys this row by: the PC **after** the write (two bytes).
    pub station_phys: u32,
    pub cites: &'static str,
}

impl W4A5BootIndirect {
    /// Its opcode is outside the nine, which is the mechanism of the blind spot.
    #[must_use]
    pub const fn outside_direct_census(&self) -> bool {
        !contains_u8(&W4A5_ABS_WRITE_OPCODES, self.bytes[0])
    }

    /// The image itself holds the two bytes this register declares. This is a finding and not
    /// only a leg's assertion because the row is the one their decode side cannot see at all
    /// (indirect store, `md=J` excluded): no channel of theirs witnesses these bytes.
    #[must_use]
    pub fn bytes_ok(&self, image: &crate::prgimage::PrgImage) -> bool {
        image.window::<2>(self.phys) == self.bytes
    }

    /// `ph + len == station`, the same P5b3 convention as [`TickCounterWriter::span_ok`], with
    /// `len` read off the declared opcode through [`prg_instruction_width`] rather than written
    /// as a literal `2`: if this row's opcode became something this crate cannot size, the span
    /// check fails instead of quietly keeping the old station.
    #[must_use]
    pub const fn span_ok(&self) -> bool {
        match prg_instruction_width(self.bytes[0]) {
            Some(width) => self.phys + width == self.station_phys,
            None => false,
        }
    }
}

pub const W4A5_BOOT_INDIRECT: W4A5BootIndirect = W4A5BootIndirect {
    phys: 0x1_fd7b,
    bytes: [0x91, 0x04],
    station_phys: 0x1_fd7d,
    cites: "P5b147 s2.5, evidence/p5b147_w4a5_writers.md sha256 4d21793ac5720217c0305ae328b179ef1ad469c4766d54c49fac77b8103f1d27",
};

/// Byte runs this crate pins so the **mechanism** behind several of the nine rows lives in the
/// repository and not only in prose. Each must occur exactly once, at the published offset.
pub const W4A5_BYTE_RUNS: [(&str, &[u8], u32); 5] = [
    (
        "$E0 bit-4 wait loop body, which contains ph$1f349",
        &[
            0xA9, 0x00, 0x85, 0xF1, 0xEE, 0xA5, 0x04, 0x20, 0x23, 0xEE, 0xA5, 0xE0, 0x29, 0x10,
            0xF0, 0xF0,
        ],
        0x1_f345,
    ),
    (
        "$F0D7 value chain: lda #$60 / ldy #$80 / must-take bne / (lda #$30 skipped) / sta $04a5",
        &[
            0xA9, 0x60, 0xA0, 0x80, 0xD0, 0x02, 0xA9, 0x30, 0x8D, 0xA5, 0x04,
        ],
        0x1_f0cf,
    ),
    (
        "$F0F7 countdown tail: dec $04a5 / bne back to the ring head",
        &[0xCE, 0xA5, 0x04, 0xD0, 0xE9],
        0x1_f0f7,
    ),
    (
        "$92C2 neighbourhood: rts, then lda #$40 / sta $04a5 / rts",
        &[0x60, 0xA9, 0x40, 0x8D, 0xA5, 0x04, 0x60],
        0x1_92bf,
    ),
    (
        "boot clear ring: sty $04 / sta ($04),Y / dey / bne / dec $05 / inx / bne / rts",
        &[
            0x84, 0x04, 0x91, 0x04, 0x88, 0xD0, 0xFB, 0xC6, 0x05, 0xE8, 0xD0, 0xF6, 0x60,
        ],
        0x1_fd79,
    ),
];

/// `lda #$80 / sta $ec / lda #$00 / sta $f0 / jsr $feac` occurs **three** times, and the
/// placement is worth pinning because it is why the byte class cannot separate two of the nine
/// rows: two copies are byte-identical for eighteen bytes and both contain an `INC $04A5`, one
/// landing inside the `$E0` bit-4 wait loop (`ph$1f349`) and one inside the stage load ring
/// (`ph$1f434`). Only the branch **after** the increment separates them. The third copy starts
/// at `ph$1f0da`, which is the station of the `$F0D7` store: that event arms NMI on its very
/// next instruction, which is what their §2.4 needs before a countdown can run.
pub const W4A5_SHARED_PREAMBLE_BYTES: [u8; 11] = [
    0xA9, 0x80, 0x85, 0xEC, 0xA9, 0x00, 0x85, 0xF0, 0x20, 0xAC, 0xFE,
];

/// ...and its three occurrences, ascending.
pub const W4A5_SHARED_PREAMBLE_SITES: [u32; 3] = [0x1_f0da, 0x1_f33a, 0x1_f425];

/// One **indexed** store candidate: `base <= $04A5 <= base + $FF`, restricted to a window
/// because the unrestricted class is not a usable headline (the same rule gives 261 whole-image
/// candidates, so "the alias class" means nothing without its window).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W4A5AliasStoreSite {
    pub phys: u32,
    pub opcode: u8,
    pub mnemonic: &'static str,
    pub base: u16,
    /// Which index register the form uses, kept because `reach` means different things for X
    /// and Y until someone proves which one the code loads.
    pub index: &'static str,
    /// The index value that would land the write on `$04A5`.
    pub reach: u16,
}

/// The window this crate reports: `base >= $0480`, i.e. indexed stores from the page tail that
/// contains `$04A5`. Eight sites, recomputed from the image.
pub const W4A5_ALIAS_STORE_MIN_BASE: u16 = 0x04_80;

/// This crate's own candidate set, stated **with its window** so it cannot be mistaken for a
/// global list. **No dynamic leg covers these eight**: "unobserved" here means nobody hooked
/// them, which is a weaker statement than the one their bus leg supports.
pub const W4A5_ALIAS_STORE_SITES: [W4A5AliasStoreSite; 8] = [
    W4A5AliasStoreSite {
        phys: 0x0_be1e,
        opcode: 0x99,
        mnemonic: "STA $0486,Y",
        base: 0x04_86,
        index: "Y",
        reach: 0x1f,
    },
    W4A5AliasStoreSite {
        phys: 0x0_be21,
        opcode: 0x99,
        mnemonic: "STA $0487,Y",
        base: 0x04_87,
        index: "Y",
        reach: 0x1e,
    },
    W4A5AliasStoreSite {
        phys: 0x0_be26,
        opcode: 0x99,
        mnemonic: "STA $0488,Y",
        base: 0x04_88,
        index: "Y",
        reach: 0x1d,
    },
    W4A5AliasStoreSite {
        phys: 0x0_bea2,
        opcode: 0x99,
        mnemonic: "STA $0486,Y",
        base: 0x04_86,
        index: "Y",
        reach: 0x1f,
    },
    W4A5AliasStoreSite {
        phys: 0x0_beaf,
        opcode: 0x99,
        mnemonic: "STA $0486,Y",
        base: 0x04_86,
        index: "Y",
        reach: 0x1f,
    },
    W4A5AliasStoreSite {
        phys: 0x1_c4b0,
        opcode: 0x1e,
        mnemonic: "ASL $0485,X",
        base: 0x04_85,
        index: "X",
        reach: 0x20,
    },
    W4A5AliasStoreSite {
        phys: 0x2_538d,
        opcode: 0x99,
        mnemonic: "STA $04A5,Y",
        base: 0x04_a5,
        index: "Y",
        reach: 0x00,
    },
    W4A5AliasStoreSite {
        phys: 0x3_f9dd,
        opcode: 0x9e,
        mnemonic: "STX $049F,Y",
        base: 0x04_9f,
        index: "Y",
        reach: 0x06,
    },
];

/// The revision of their alias face this crate read in P5c81: **twenty** rows whose `mn` column
/// said nineteen `STA` plus one `STX`. This crate read the image at those twenty offsets and got
/// nineteen `B9 xx 04` = `LDA abs,Y` (a **load**) plus one `9E 9F 04` = `STX abs,Y`. Their P5b151
/// recomputed the same thing and fixed the generator, whose indexed-store table carried `0xb9`
/// and was missing `0x99`. The reading below still holds and is still reproducible, because it is
/// a reading of the **ROM** and not of their file: the offsets in
/// [`W4A5_ALIAS_SUPERSEDED_SITES`] are still nineteen loads plus one store in the image. What is
/// gone is the file those offsets came from, so this constant is **history** — anchored to bytes
/// by the pair [`W4A5_ALIAS_SUPERSEDED_SHA_STATIC_JSON`] /
/// [`W4A5_ALIAS_SUPERSEDED_SHA_WRITERS_MD`], which their current checksums file still archives
/// line for line, and which [`superseded_revision_findings`] keeps checking for. Their P5b155
/// added a third archive line for a third superseded revision — see
/// [`W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD`] — which is the gap this crate asked them to close.
pub const W4A5_ALIAS_PUBLISHED_AS_LOAD: usize = 19;

/// ...and the one row of that superseded revision whose mnemonic did match its opcode.
pub const W4A5_ALIAS_PUBLISHED_AS_STORE: usize = 1;

/// The twenty offsets of the superseded revision, ascending: the input to the reading above.
/// Their current file publishes eight rows instead — see [`W4A5_ALIAS_PUBLISHED_ROWS`].
pub const W4A5_ALIAS_SUPERSEDED_SITES: [u32; 20] = [
    0x0_aaec, 0x0_aaf1, 0x0_aaf6, 0x0_ac19, 0x0_ac28, 0x0_ac3b, 0x0_ac4a, 0x0_ac5b, 0x0_be15,
    0x0_be29, 0x0_be35, 0x0_be41, 0x0_be4b, 0x0_be51, 0x0_be57, 0x0_be65, 0x0_be9b, 0x0_bea8,
    0x1_b8fc, 0x3_f9dd,
];

/// Whole-image count of indexed store forms that could reach `$04A5` with **no** window
/// restriction. Pinned so nobody quotes "the alias class" without its window: the same rule
/// gives 261 across the image and 8 inside [`W4A5_ALIAS_STORE_MIN_BASE`].
pub const W4A5_ALIAS_UNBOUNDED_CANDIDATES: usize = 261;

/// `slice.contains(&value)` as a `const fn`, for the const-side check above.
#[must_use]
const fn contains_u8(slice: &[u8], value: u8) -> bool {
    let mut index = 0;
    while index < slice.len() {
        if slice[index] == value {
            return true;
        }
        index += 1;
    }
    false
}

/// Every physical offset where an **absolute** write to `$04A5` appears as bytes: their census,
/// recomputed from the repository's own ROM rather than transcribed.
#[must_use]
pub fn w4a5_abs_write_sites(image: &crate::prgimage::PrgImage) -> Vec<u32> {
    byte_pattern_sites(image, &[0xa5, 0x04])
        .into_iter()
        .filter_map(|operand| operand.checked_sub(1))
        .filter(|site| {
            W4A5_ABS_WRITE_OPCODES
                .contains(&image.bytes[usize::try_from(*site).unwrap_or(usize::MAX)])
        })
        .collect()
}

/// Indexed store forms that could reach `cell` with a base at or above `min_base`. `99`/`9E`
/// are the `Y` forms; the rest of the class are `,X`.
#[must_use]
pub fn w4a5_indexed_store_sites(
    image: &crate::prgimage::PrgImage,
    cell: u16,
    min_base: u16,
) -> Vec<W4A5AliasStoreSite> {
    let mut sites = Vec::new();
    for phys in 0..image.bytes.len().saturating_sub(2) {
        let opcode = image.bytes[phys];
        if !W4A5_INDEXED_STORE_OPCODES.contains(&opcode) {
            continue;
        }
        let base = u16::from_le_bytes([image.bytes[phys + 1], image.bytes[phys + 2]]);
        if base > cell || cell - base > 0xff || base < min_base {
            continue;
        }
        sites.push(W4A5AliasStoreSite {
            phys: u32::try_from(phys).unwrap_or(u32::MAX),
            opcode,
            mnemonic: "indexed",
            base,
            index: if matches!(opcode, 0x99 | 0x9E) {
                "Y"
            } else {
                "X"
            },
            reach: cell - base,
        });
    }
    sites
}

/// How many of the twenty published alias rows are loads / stores in the image, in that order.
#[must_use]
pub fn w4a5_published_alias_classes(image: &crate::prgimage::PrgImage) -> (usize, usize) {
    let mut loads = 0;
    let mut stores = 0;
    for phys in W4A5_ALIAS_SUPERSEDED_SITES {
        let opcode = image.window::<1>(phys)[0];
        if opcode == 0xb9 {
            loads += 1;
        } else if W4A5_INDEXED_STORE_OPCODES.contains(&opcode) {
            stores += 1;
        }
    }
    (loads, stores)
}

/// One band of their nine-band `$04A5` census, transcribed from the expect file. Every number
/// is theirs; this crate ran no tape. What the type buys is the arithmetic *between* their own
/// columns, per band and never pooled: the closure
/// ([`W4A5BandCensus::closure_residue`]), the account equality
/// ([`W4A5BandCensus::census_sum`]), the RMW multiplicand, the boot row against the boot count,
/// and the countdown row's own delta histogram against its row count.
#[derive(Debug, Clone, Copy)]
pub struct W4A5BandCensus {
    pub band_key: &'static str,
    /// Tape path, from the `tape` column of their own expect file. The boss band is the P5b113
    /// probe tape, not a golden tape.
    pub tape: &'static str,
    pub frames: usize,
    /// Their `boots` column: how many times the band reset.
    pub boots: usize,
    /// Total `$04A5` bus writes the band's census accounts for.
    pub w4a5_total: usize,
    /// `(site phys, arrivals)` ascending, sentinel `(u32::MAX, 0)`. Keyed by the **instruction**
    /// offset, which is what keeps another bank retiring at the same arrival log out of the
    /// witness columns — those are their `pinfail` rows and live separately. Their P5b154 ②
    /// settled which channel carries what: the nine roster arrival logs and the eight alias
    /// stations' post-execution logs have an **empty intersection**, so the hook channel cannot
    /// reach an alias write at all, and the alias table's "nine bands, zero" is carried by the
    /// `bus.write` census **alone** — one channel, not two.
    pub arrivals: [(u32, usize); 5],
    /// `(station phys, n)` ascending, station = PC after the write, sentinel as above.
    /// Includes the boot row, which no census of opcodes can produce.
    pub census: [(u32, usize); 6],
    /// `(site phys, observed post byte)` for the store rows that fired.
    pub sta_post: [(u32, u8); 2],
    /// The `$F0F7` countdown row's delta histogram: `(delta 0 count, delta $FF count)`. Two
    /// equal halves whose sum is the row count is the census's own statement that the row is
    /// made of RMW double-writes.
    pub dec_split: (usize, usize),
    /// `(their pinfail key, n)`: false arrivals — the roster site's arrival log retired from
    /// another bank. The key is `pinfail:<log>` where `<log>` is the roster site's **instruction
    /// start + 3** truncated to 16 bits (the `onEnd` pc), so it looks like a physical address
    /// and is not one; their survey keeps the bank behind each key separately. Kept because
    /// their own §3 records that counting these as arrivals once produced a false reading of
    /// four of the nine sites, and because [`W4A5_PINFAIL_ARRIVAL_TOTALS`] now sums them.
    pub pinfail: [(&'static str, usize); 2],
    pub cites: &'static str,
}

impl W4A5BandCensus {
    /// Arrivals published for one census site.
    #[must_use]
    pub fn arrival_at(&self, site: u32) -> usize {
        self.arrivals
            .iter()
            .find(|(phys, _)| *phys == site)
            .map_or(0, |(_, n)| *n)
    }

    /// Census `n` published for one station.
    #[must_use]
    pub fn census_at(&self, station: u32) -> usize {
        self.census
            .iter()
            .find(|(phys, _)| *phys == station)
            .map_or(0, |(_, n)| *n)
    }

    /// Observed post byte for a site, if this band published one.
    #[must_use]
    pub fn post_of(&self, site: u32) -> Option<u8> {
        self.sta_post
            .iter()
            .find(|(phys, _)| *phys == site)
            .map(|(_, value)| *value)
    }

    /// Sum of the census rows: has to equal the total, or some writer is counted twice or not
    /// at all.
    #[must_use]
    pub fn census_sum(&self) -> usize {
        self.census.iter().map(|(_, n)| n).sum()
    }

    /// `total - boot row - sum(multiplicand x arrivals)`, zero on all nine rows. The one place
    /// the static nine, the boot blind spot, and the dynamic totals meet.
    #[must_use]
    pub fn closure_residue(&self) -> i64 {
        let attributed: usize = W4A5_CENSUS_SITES
            .iter()
            .map(|site| site.multiplicand() * self.arrival_at(site.phys))
            .sum();
        i64::try_from(self.w4a5_total).unwrap_or(i64::MAX)
            - i64::try_from(self.census_at(W4A5_BOOT_INDIRECT.station_phys) + attributed)
                .unwrap_or(i64::MAX)
    }

    /// The boot row is one write per boot: `n == boots`.
    #[must_use]
    pub fn boot_row_matches_boots(&self) -> bool {
        self.census_at(W4A5_BOOT_INDIRECT.station_phys) == self.boots
    }

    /// Every census station is the boot station or sits exactly one three-byte instruction past
    /// a registered site, and every arrival key is a registered site. A key that is neither
    /// means this register and their file are keyed differently, which would silently move
    /// counts between sites.
    #[must_use]
    pub fn keys_are_registered(&self) -> bool {
        let boot = W4A5_BOOT_INDIRECT.station_phys;
        // Stations are the rows' own widths applied to their own addresses. A row this crate
        // cannot size makes the whole check fail rather than vacuous: "every key is registered"
        // must not be reachable through a station set that was never computed.
        let stations: Vec<u32> = W4A5_CENSUS_SITES
            .iter()
            .filter_map(W4A5CensusSite::station_phys)
            .collect();
        let stations_ok = stations.len() == W4A5_CENSUS_SITES.len()
            && self
                .census
                .iter()
                .filter(|(phys, _)| *phys != u32::MAX)
                .all(|(phys, _)| *phys == boot || stations.contains(phys));
        let arrivals_ok = self
            .arrivals
            .iter()
            .filter(|(phys, _)| *phys != u32::MAX)
            .all(|(phys, _)| W4A5_CENSUS_SITES.iter().any(|site| site.phys == *phys));
        stations_ok && arrivals_ok
    }

    /// Bands whose arrival column is positive for a site: a count of **bands**, never a sum of
    /// writes across bands. Pooling per-band counts is the union this crate refuses.
    #[must_use]
    pub fn bands_observing_site(site: u32) -> Vec<&'static str> {
        W4A5_BAND_CENSUS
            .iter()
            .filter(|band| band.arrival_at(site) > 0)
            .map(|band| band.band_key)
            .collect()
    }
}

/// Their nine rows, per band: **no union**. A number quoted from here carries its band and its
/// boot count, and every row here covers its whole recorded tape (`frames`), so the window is
/// the tape itself. Two rows are multi-boot, which is what their own P5b140 warning attaches a
/// citation requirement to; the difference is visible in the table rather than in a footnote.
pub const W4A5_BAND_CENSUS: [W4A5BandCensus; 9] = [
    W4A5BandCensus {
        band_key: "play1",
        tape: "tapes/tape_play1.json",
        frames: 60_000,
        boots: 1,
        w4a5_total: 59_124,
        arrivals: [
            (0x1_edef, 28190), (0x1_f0d7, 1),
            (0x1_f0f7, 96), (0x1_f434, 1275),
            (u32::MAX, 0),        ],
        census: [
            (0x1_edf2, 56380), (0x1_f0da, 1),
            (0x1_f0fa, 192), (0x1_f437, 2550),
            (0x1_fd7d, 1), (u32::MAX, 0),        ],
        sta_post: [
            (0x1_f0d7, 96), (u32::MAX, 0),        ],
        dec_split: (96, 96),
        pinfail: [
            ("pinfail:8ca6", 806), ("", 0),        ],
        cites: "P5b147 s2/s4 row play1, evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "l12",
        tape: "tapes/tape_play_l12.json",
        frames: 100_000,
        boots: 3,
        w4a5_total: 97_953,
        arrivals: [
            (0x1_92c2, 1), (0x1_edef, 42231),
            (0x1_f0d7, 1), (0x1_f0f7, 96),
            (0x1_f434, 6647),        ],
        census: [
            (0x1_92c5, 1), (0x1_edf2, 84462),
            (0x1_f0da, 1), (0x1_f0fa, 192),
            (0x1_f437, 13294), (0x1_fd7d, 3),        ],
        sta_post: [
            (0x1_92c2, 64), (0x1_f0d7, 96),        ],
        dec_split: (96, 96),
        pinfail: [
            ("pinfail:8ca6", 2834), ("", 0),        ],
        cites: "P5b147 s2/s4 row l12 (three boots: cite the boot count with the number), evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "advL4",
        tape: "tapes/tape_advL4.json",
        frames: 60_000,
        boots: 1,
        w4a5_total: 55_584,
        arrivals: [
            (0x1_92c2, 1), (0x1_edef, 26925),
            (0x1_f434, 866), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_92c5, 1), (0x1_edf2, 53850),
            (0x1_f437, 1732), (0x1_fd7d, 1),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (0x1_92c2, 64), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("pinfail:8ca6", 238), ("pinfail:91d5", 30),        ],
        cites: "P5b147 s2/s4 row advL4, evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "boss",
        tape: "evidence/p5b113_tape_bossinj_s3.json",
        frames: 60_000,
        boots: 2,
        w4a5_total: 55_195,
        arrivals: [
            (0x1_92c2, 1), (0x1_edef, 25864),
            (0x1_f434, 1732), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_92c5, 1), (0x1_edf2, 51728),
            (0x1_f437, 3464), (0x1_fd7d, 2),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (0x1_92c2, 64), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("pinfail:8ca6", 981), ("", 0),        ],
        cites: "P5b147 s2/s4 row boss (the P5b113 probe tape, two boots), evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "fuzzL",
        tape: "tapes/tape_fuzz_long.json",
        frames: 20_000,
        boots: 1,
        w4a5_total: 19_633,
        arrivals: [
            (0x1_edef, 9815), (0x1_f434, 1),
            (u32::MAX, 0), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_edf2, 19630), (0x1_f437, 2),
            (0x1_fd7d, 1), (u32::MAX, 0),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (u32::MAX, 0), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("pinfail:8ca6", 312), ("", 0),        ],
        cites: "P5b147 s2/s4 row fuzzL, evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "menu",
        tape: "tapes/tape_menu.json",
        frames: 17_000,
        boots: 1,
        w4a5_total: 17_607,
        arrivals: [
            (0x1_edef, 5237), (0x1_f434, 3566),
            (u32::MAX, 0), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_edf2, 10474), (0x1_f437, 7132),
            (0x1_fd7d, 1), (u32::MAX, 0),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (u32::MAX, 0), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("pinfail:8ca6", 294), ("", 0),        ],
        cites: "P5b147 s2/s4 row menu, evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "pause",
        tape: "tapes/tape_pause.json",
        frames: 3_600,
        boots: 1,
        w4a5_total: 2_507,
        arrivals: [
            (0x1_edef, 1137), (0x1_f434, 116),
            (u32::MAX, 0), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_edf2, 2274), (0x1_f437, 232),
            (0x1_fd7d, 1), (u32::MAX, 0),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (u32::MAX, 0), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("pinfail:8ca6", 69), ("", 0),        ],
        cites: "P5b147 s2/s4 row pause, evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "over",
        tape: "tapes/tape_gameover.json",
        frames: 20_300,
        boots: 1,
        w4a5_total: 19_807,
        arrivals: [
            (0x1_edef, 8637), (0x1_f434, 1266),
            (u32::MAX, 0), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_edf2, 17274), (0x1_f437, 2532),
            (0x1_fd7d, 1), (u32::MAX, 0),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (u32::MAX, 0), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("pinfail:8ca6", 1283), ("", 0),        ],
        cites: "P5b147 s2/s4 row over, evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
    W4A5BandCensus {
        band_key: "script",
        tape: "tapes/tape_script.json",
        frames: 3_600,
        boots: 1,
        w4a5_total: 4_333,
        arrivals: [
            (0x1_f434, 2166), (u32::MAX, 0),
            (u32::MAX, 0), (u32::MAX, 0),
            (u32::MAX, 0),        ],
        census: [
            (0x1_f437, 4332), (0x1_fd7d, 1),
            (u32::MAX, 0), (u32::MAX, 0),
            (u32::MAX, 0), (u32::MAX, 0),        ],
        sta_post: [
            (u32::MAX, 0), (u32::MAX, 0),        ],
        dec_split: (0, 0),
        pinfail: [
            ("", 0), ("", 0),        ],
        cites: "P5b147 s2/s4 row script (the load ring only: no tickinc row, so every write in this band comes from a station that is not a tick), evidence/p5b147_expect.json sha256 2e0ff10c52b0344179ca64f4fff0c0cbcc5dde11a6b79fb3d4cfc939b620d567",
    },
];

/// Their §6's classification of the three `$EC` byte-class occurrences that are **not** on the
/// eight-site decoded roster — the answer to the question this crate asked in P5c80. The
/// caveats are theirs: `ph$1f427` is a *dual-boundary candidate* whose evidence is a block
/// start in their translator's `blocks.json`, and `ph$1ffce` is a roster candidate they
/// deliberately did not merge into the eight, so the eight-row roster is unchanged.
///
/// This crate corroborated all three against the image, and separately checked the shape of the
/// `blocks.json` claim: that file is keyed by block-start physical offset and its value is the
/// opcode of each instruction in the block, and key `128039` (= `ph$1f427`) exists with value
/// `[133]` = `$85`, the first opcode of `sta $ec`. Whether "block start" means "an incoming edge
/// exists" is their translator's convention, which these bytes cannot say.
pub const EC_GAP_CLASSIFICATIONS: [(u32, &str, &str, bool); 3] = [
    (
        0x4_5e6,
        "ph$45e6",
        "data coincidence: inRange=0, no linear-decode boundary around it",
        false,
    ),
    (
        0x1_f427,
        "ph$1f427",
        "dual-boundary candidate: blocks.json carries a block start here; semantics unattributed",
        true,
    ),
    (
        0x1_ffce,
        "ph$1ffce",
        "real code: reset init txs / lda #$80 / sta $ec / lda #$c0 / sta $ed; roster candidate, deliberately not merged",
        true,
    ),
];

/// Coherence of the `$04A5` census registers: their own columns against each other, per band.
/// Nothing here reads the ROM or a tape, so an empty result is coherence and not proof.
#[must_use]
pub fn w4a5_census_findings() -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for band in W4A5_BAND_CENSUS {
        if landed_sha(band.cites).is_none() {
            findings.push(TickUpstreamFinding::RowWithoutLandedCitation { row: band.band_key });
        }
        if !band.keys_are_registered() {
            findings.push(TickUpstreamFinding::CensusKeysUnregistered {
                band: band.band_key,
            });
        }
        if band.census_sum() != band.w4a5_total {
            findings.push(TickUpstreamFinding::CensusSumDiffersFromTotal {
                band: band.band_key,
                census_sum: band.census_sum(),
                total: band.w4a5_total,
            });
        }
        let residue = band.closure_residue();
        if residue != 0 {
            findings.push(TickUpstreamFinding::CensusClosureResidue {
                band: band.band_key,
                residue,
            });
        }
        if !band.boot_row_matches_boots() {
            findings.push(TickUpstreamFinding::BootRowDisagreesWithBoots {
                band: band.band_key,
                boot_row: band.census_at(W4A5_BOOT_INDIRECT.station_phys),
                boots: band.boots,
            });
        }
        for site in W4A5_CENSUS_SITES {
            // The RMW multiplicand, row by row: an INC/DEC station is twice its arrivals, a
            // plain store once. A multiplicand that stopped holding reddens one band, not a
            // model.
            let Some(station) = site.station_phys() else {
                findings.push(TickUpstreamFinding::CensusStationWidthUnknown {
                    ph_label: site.ph_label,
                    opcode: site.opcode,
                });
                continue;
            };
            let published = band.census_at(station);
            let expected = site.multiplicand() * band.arrival_at(site.phys);
            if published != expected {
                findings.push(TickUpstreamFinding::CensusMultiplicandDiffers {
                    band: band.band_key,
                    ph_label: site.ph_label,
                    published,
                    expected,
                });
            }
            if !site.rmw && (band.arrival_at(site.phys) > 0) != band.post_of(site.phys).is_some() {
                if band.arrival_at(site.phys) > 0 {
                    findings.push(TickUpstreamFinding::PostWithoutArrivalWitness {
                        ph_label: site.ph_label,
                        band: band.band_key,
                    });
                } else {
                    findings.push(TickUpstreamFinding::PostWitnessWithoutArrival {
                        ph_label: site.ph_label,
                        band: band.band_key,
                    });
                }
            }
            if let (Some(static_value), Some(post)) = (site.static_value, band.post_of(site.phys)) {
                if static_value != post {
                    findings.push(TickUpstreamFinding::StaticValueDisagreesWithObservedPost {
                        ph_label: site.ph_label,
                        band: band.band_key,
                        static_value,
                        post,
                    });
                }
            }
        }
        // The countdown row's own delta histogram has to account for its row count and split
        // evenly; that is where "RMW double writes" stops being a phrase.
        // Unconditional on purpose (their P5b148 ②(b), found in their own C4 and copied here
        // because the same shape was in this loop): the row and the split are compared even when
        // the split is empty, so zeroing the pin against a non-zero row fails instead of
        // skipping. An empty pin is a reading, and readings get checked.
        {
            let row = band.census_at(0x1_f0fa);
            let (low, high) = band.dec_split;
            if low + high != row || (row > 0 && low != high) {
                findings.push(TickUpstreamFinding::CountdownSplitDiffers {
                    band: band.band_key,
                    row,
                    low,
                    high,
                });
            }
        }
        for (key, count) in band.pinfail {
            if !key.is_empty() && count == 0 {
                findings.push(TickUpstreamFinding::PinFailRowWithoutCount {
                    band: band.band_key,
                    key,
                });
            }
        }
    }
    // Their §2's per-site witness claims, recomputed from the arrival columns. This is the arm
    // that catches a "nine bands, zero" prose line drifting away from the file — and the reason
    // it can be checked at all is that the arrival columns are keyed by physical site, so a
    // bank-2 passing of `$8CA6` cannot register as a witness for `ph$18ca3`.
    for site in W4A5_CENSUS_SITES {
        let Some(claimed) = site.witness_claim else {
            continue;
        };
        let observed = W4A5BandCensus::bands_observing_site(site.phys);
        if observed != claimed {
            findings.push(TickUpstreamFinding::SiteWitnessClaimDiffers {
                ph_label: site.ph_label,
                claimed,
                observed,
            });
        }
    }
    // Their §2.4's cross-band statement, as an identity instead of prose: the countdown row is
    // field for field the same on the two bands that carry it. The difference that *is* real
    // between those two rows — three boots against one — is checked above, in the boot row.
    let Some(left) = W4A5_BAND_CENSUS
        .iter()
        .find(|band| band.band_key == "play1")
    else {
        return findings;
    };
    let Some(right) = W4A5_BAND_CENSUS.iter().find(|band| band.band_key == "l12") else {
        return findings;
    };
    for (field, left_value, right_value) in [
        (
            "w4a5.dec_arrivals",
            left.arrival_at(0x1_f0f7),
            right.arrival_at(0x1_f0f7),
        ),
        (
            "w4a5.dec_row",
            left.census_at(0x1_f0fa),
            right.census_at(0x1_f0fa),
        ),
        (
            "w4a5.f0d7_post",
            usize::from(left.post_of(0x1_f0d7).unwrap_or(0)),
            usize::from(right.post_of(0x1_f0d7).unwrap_or(0)),
        ),
    ] {
        if left_value != right_value {
            findings.push(TickUpstreamFinding::CrossBandColumnDiffers {
                field,
                left: left_value,
                right: right_value,
            });
        }
    }
    findings
}

/// The byte side of the `$04A5` census: the nine rows hold their own opcodes, the register is
/// exactly the image's absolute-write class, the boot writer stays invisible to that class, the
/// pinned runs have not moved, and the alias face says what this crate read.
#[must_use]
pub fn w4a5_census_rom_findings(image: &crate::prgimage::PrgImage) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    let census = w4a5_abs_write_sites(image);
    let registered: Vec<u32> = W4A5_CENSUS_SITES.iter().map(|site| site.phys).collect();
    if census != registered {
        findings.push(TickUpstreamFinding::CensusRosterDiffersFromByteCensus {
            found: census.clone(),
            registered: registered.len(),
        });
    }
    for site in W4A5_CENSUS_SITES {
        if !site.coordinate_ok() {
            findings.push(TickUpstreamFinding::SiteCoordinate {
                log: site.log_label,
                phys: site.phys,
            });
        }
        if !site.bytes_ok(image) {
            findings.push(TickUpstreamFinding::CensusSiteOffOpcodeBytes {
                ph_label: site.ph_label,
                phys: site.phys,
                found: image.window::<3>(site.phys),
            });
        }
    }
    if !W4A5_BOOT_INDIRECT.bytes_ok(image) {
        findings.push(TickUpstreamFinding::BootIndirectBytesOffImage {
            phys: W4A5_BOOT_INDIRECT.phys,
            found: image.window::<2>(W4A5_BOOT_INDIRECT.phys),
        });
    }
    if !W4A5_BOOT_INDIRECT.outside_direct_census()
        || census.contains(&W4A5_BOOT_INDIRECT.phys)
        || !W4A5_BOOT_INDIRECT.span_ok()
    {
        findings.push(TickUpstreamFinding::BootIndirectCensusBlindSpotBroken {
            phys: W4A5_BOOT_INDIRECT.phys,
        });
    }
    for (label, run, expected) in W4A5_BYTE_RUNS {
        let found = byte_pattern_sites(image, run);
        if found != [expected] {
            findings.push(TickUpstreamFinding::CensusByteRunMoved {
                label,
                expected_phys: expected,
                found,
            });
        }
    }
    let preamble = byte_pattern_sites(image, &W4A5_SHARED_PREAMBLE_BYTES);
    if preamble != W4A5_SHARED_PREAMBLE_SITES {
        findings.push(TickUpstreamFinding::SharedPreambleSitesDiffer { found: preamble });
    }
    let (loads, stores) = w4a5_published_alias_classes(image);
    if loads != W4A5_ALIAS_PUBLISHED_AS_LOAD || stores != W4A5_ALIAS_PUBLISHED_AS_STORE {
        findings.push(TickUpstreamFinding::AliasPublishedClassDiffers { loads, stores });
    }
    let mine = w4a5_indexed_store_sites(image, W4A5_CELL, W4A5_ALIAS_STORE_MIN_BASE);
    let matches_register = mine.len() == W4A5_ALIAS_STORE_SITES.len()
        && mine
            .iter()
            .zip(W4A5_ALIAS_STORE_SITES)
            .all(|(found, pinned)| {
                found.phys == pinned.phys
                    && found.opcode == pinned.opcode
                    && found.base == pinned.base
                    && found.reach == pinned.reach
                    && found.index == pinned.index
            });
    if !matches_register {
        findings.push(TickUpstreamFinding::AliasStoreSetDiffers {
            found: mine.iter().map(|site| site.phys).collect(),
            registered: W4A5_ALIAS_STORE_SITES.len(),
        });
    }
    let unbounded = w4a5_indexed_store_sites(image, W4A5_CELL, 0).len();
    if unbounded != W4A5_ALIAS_UNBOUNDED_CANDIDATES {
        findings.push(TickUpstreamFinding::AliasUnboundedCountDiffers { found: unbounded });
    }
    let gap = ec_writer_gap_sites(image);
    for (phys, label, _classification, _candidate) in EC_GAP_CLASSIFICATIONS {
        if !gap.contains(&phys) {
            findings.push(TickUpstreamFinding::EcGapClassRowOffGapSet {
                ph_label: label,
                gap: gap.clone(),
            });
        }
    }
    findings
}

/// The attribution side of this batch: what the `$E0` bit-4 wait loop's closure buys, and what
/// it does not.
#[must_use]
pub fn w4a5_attribution_findings(image: &crate::prgimage::PrgImage) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    let (unobserved_inc, _sta_sites) = tick_writer_gap_sites(image);
    let wait_loop = 0x1_f349;
    let registered_as_writer = TICK_COUNTER_WRITERS.iter().any(|writer| {
        log_label(writer.start_log.unwrap_or_default())
            .is_some_and(|start| u32::from(start) + 0x1_0000 == wait_loop)
    });
    let observed_bands = W4A5BandCensus::bands_observing_site(wait_loop);
    if registered_as_writer || !unobserved_inc.contains(&wait_loop) || !observed_bands.is_empty() {
        findings.push(TickUpstreamFinding::WaitLoopRegisteredAsBeatSource { observed_bands });
    }
    // A store row whose value proof abstained keeps its "this thing runs" claim only as long as
    // some band shows it firing. `ph$192c2` is the only such row today; if its arrival columns
    // ever empty out, the row is back to being an unread byte pattern.
    for site in W4A5_CENSUS_SITES {
        if site.static_value.is_some() || site.rmw {
            continue;
        }
        if W4A5BandCensus::bands_observing_site(site.phys).is_empty() {
            findings.push(TickUpstreamFinding::AbstainedValueWithoutDynamicWitness {
                ph_label: site.ph_label,
            });
        }
    }
    findings
}

/// Which leg owes an answer for an arm of [`TickUpstreamFinding`]? The register above adds
/// three classes of its own, and every one of them is reachable from the same three legs,
/// so nothing silently borrows another leg's red.
#[must_use]
pub fn starve_findings() -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for row in STARVE_WINDOWS {
        if landed_sha(row.cites).is_none() {
            findings.push(TickUpstreamFinding::RowWithoutLandedCitation { row: row.band_key });
        }
        let span = row.window_span();
        if span != Some(row.frames_published) || row.frame_events != row.frames_published {
            findings.push(TickUpstreamFinding::WindowSpanDisagrees {
                band: row.band_key,
                window: row.window,
                frames_published: row.frames_published,
                span,
            });
        }
        for (ledger, residue) in [
            ("escapes = quick exits", row.escape_closure()),
            ("$EC writes = 2 x escapes + arming", row.ec_write_closure()),
            (
                "$EC restores + self-clears = 2 x escapes",
                row.restore_closure(),
            ),
            ("frame events = window span", row.frame_closure()),
        ] {
            if residue != 0 {
                findings.push(TickUpstreamFinding::LedgerResidue {
                    band: row.band_key,
                    ledger,
                    residue,
                });
            }
        }
        if row.resets_in_run != 0 {
            findings.push(TickUpstreamFinding::StarveRowNotSingleBoot {
                band: row.band_key,
                resets: row.resets_in_run,
            });
        }
        if !TICK_UPSTREAM_RUNS
            .iter()
            .any(|run| row.contains_run(run) && row.window != run.window)
        {
            findings.push(TickUpstreamFinding::StarveWindowOutsideLedgerWindow {
                band: row.band_key,
                window: row.window,
            });
        }
    }
    let (left, right) = (STARVE_WINDOWS[0], STARVE_WINDOWS[1]);
    for ((name, a), (_, b)) in left
        .cross_band_columns()
        .into_iter()
        .zip(right.cross_band_columns())
    {
        if a != b {
            findings.push(TickUpstreamFinding::CrossBandColumnDiffers {
                field: name,
                left: a,
                right: b,
            });
        }
    }
    // The excluded column is checked the other way round, and with its own arm: agreement
    // here would mean the two rows were copied rather than read, so the **difference** is
    // the witness. Sharing one arm with the identity check would let a reader mistake this
    // red for "the cross-band identity broke".
    if left.p_b7c_events == right.p_b7c_events {
        findings.push(TickUpstreamFinding::CrossBandExpectedDifferenceMerged {
            field: "pB7c events (excluded from the cross-band identity)",
            left: left.p_b7c_events,
            right: right.p_b7c_events,
        });
    }
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        for starve in STARVE_WINDOWS {
            if starve.overlaps_row(row) {
                findings.push(TickUpstreamFinding::EscapeCauseReachesRingRow {
                    row: row.band,
                    starve_band: starve.band_key,
                });
            }
        }
    }
    findings
}

/// The byte arms of the same register: do the pinned runs sit where their §1/§2 says, once
/// each, and do the return addresses this crate transcribes land on `JSR` call sites?
/// Static only. Nothing here observed an execution: the pairing of an escape with a VBlank
/// is theirs, and the `ret == jsr + 3` check below is the byte-side half of it.
#[must_use]
pub fn nmi_chain_rom_findings(image: &crate::prgimage::PrgImage) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for (label, vector_phys, target) in NMI_CHAIN_VECTORS {
        let bytes = image.window::<2>(vector_phys);
        let found = u16::from_le_bytes(bytes);
        if found != target {
            findings.push(TickUpstreamFinding::NmiVectorTargetDiffers {
                label,
                found,
                published: target,
            });
        }
    }
    for (label, run, expected) in NMI_CHAIN_RUNS {
        let found = byte_pattern_sites(image, run);
        if found != vec![expected] {
            findings.push(TickUpstreamFinding::NmiChainRunMoved {
                label,
                expected_phys: expected,
                found,
            });
        }
    }
    for (label, bytes, published) in NMI_CHAIN_ROSTERS {
        let found = byte_pattern_sites(image, bytes).len();
        if found != published {
            findings.push(TickUpstreamFinding::NmiRosterByteCountDiffers {
                label,
                published_sites: published,
                found,
            });
        }
    }
    let spin_sites = byte_pattern_sites(image, &[0x20, 0xD0, 0xFC]);
    let on_sites = byte_pattern_sites(image, &[0x20, 0xAC, 0xFE]);
    let off_sites = byte_pattern_sites(image, &[0x20, 0xB8, 0xFE]);
    for row in STARVE_WINDOWS {
        for (family, list, sites) in [
            ("JSR $FCD0 (spin)", row.escape_returns, &spin_sites),
            ("JSR $FEAC (NMI on)", row.nmi_on_returns, &on_sites),
            ("JSR $FEB8 (NMI off)", row.nmi_off_returns, &off_sites),
        ] {
            for (ret_log, _) in list.iter().copied() {
                let Some(ret) = log_label(ret_log).map(u32::from) else {
                    findings.push(TickUpstreamFinding::EscapeReturnOffRosterPattern {
                        family,
                        ret_log,
                    });
                    continue;
                };
                if !sites.contains(&(ret - 3 + 0x1_0000)) {
                    findings.push(TickUpstreamFinding::EscapeReturnOffRosterPattern {
                        family,
                        ret_log,
                    });
                }
            }
        }
    }
    let ec_sites = byte_pattern_sites(image, &STA_EC_BYTES);
    for site in EC_WRITER_SITES {
        let Some(log) = log_label(site).map(u32::from) else {
            findings.push(TickUpstreamFinding::RosterSiteOffBytePattern { site });
            continue;
        };
        if !ec_sites.contains(&(log + 0x1_0000)) {
            findings.push(TickUpstreamFinding::RosterSiteOffBytePattern { site });
        }
    }
    findings
}

/// Multiset difference `a - b` of two `(gap, count)` tables, zero entries dropped.
pub fn station_gap_delta(a: &[(u64, usize)], b: &[(u64, usize)]) -> Vec<(u64, i64)> {
    let mut table: BTreeMap<u64, i64> = BTreeMap::new();
    for (gap, count) in a {
        *table.entry(*gap).or_default() += i64::try_from(*count).unwrap_or(i64::MAX);
    }
    for (gap, count) in b {
        *table.entry(*gap).or_default() -= i64::try_from(*count).unwrap_or(i64::MAX);
    }
    table.into_iter().filter(|(_, delta)| *delta != 0).collect()
}

/// The station-calibre checks: the two qualifiers present, each table internally
/// sound, the two readings about the same number of ticks, their difference equal
/// to the pinned delta, and that delta tied to the split-tick count. An empty
/// result means the published calibres still say what P5b50 fixed them to mean.
pub fn calibre_findings(
    calibres: &[TickAxisCalibre],
    expected_delta: &[(u64, i64)],
    split_ticks: usize,
) -> Vec<AxisFinding> {
    let mut findings = Vec::new();
    if calibres.len() < 2 {
        findings.push(AxisFinding::CalibreRegistryTooShort {
            entries: calibres.len(),
        });
    }
    for (index, calibre) in calibres.iter().enumerate() {
        if calibre.station.trim().is_empty() {
            findings.push(AxisFinding::CalibreUnlabelled { index });
        }
        let named: usize = calibre.gaps.iter().map(|(_, count)| count).sum();
        if named + 1 != calibre.frames {
            findings.push(AxisFinding::CalibreGapCountInconsistent {
                station: calibre.station,
                frames: calibre.frames,
                gaps_named: named,
            });
        }
    }
    let (Some(first), Some(second)) = (calibres.first(), calibres.get(1)) else {
        return findings;
    };
    if first.frames != second.frames {
        findings.push(AxisFinding::StationFrameCountsDiffer {
            first: first.frames,
            second: second.frames,
        });
    }
    if first.gaps == second.gaps {
        findings.push(AxisFinding::StationsReadIdentically {
            frames: first.frames,
        });
    }
    let found = station_gap_delta(second.gaps, first.gaps);
    let moves: i64 = found.iter().map(|(_, delta)| delta.abs()).sum();
    if found != expected_delta {
        findings.push(AxisFinding::StationGapDeltaDiffers {
            expected: expected_delta.to_vec(),
            found,
        });
    }
    // One split tick rewrites exactly two intervals, so the multiset difference
    // cannot move more than `2 x split_ticks` of them. Pinned as equality: the
    // published pair moves four, which is the whole of two ticks.
    let allowed = i64::try_from(2 * split_ticks).unwrap_or(i64::MAX);
    if moves != allowed {
        findings.push(AxisFinding::SplitTickTieBroken {
            gap_moves: moves,
            split_ticks,
        });
    }
    findings
}

/// One field of the trace contract, registered so the reconciliation can tell
/// "not sampled" apart from "not written down".
#[derive(Debug)]
pub struct ContractField {
    /// Which golden tier carries it: `v1`, `v2` or `v3`.
    pub tier: &'static str,
    /// The JSON key, verbatim as the producer spells it.
    pub key: &'static str,
    /// Which reader parses it, or `"unconsumed"`. Evidence for the auditor, not a
    /// comparison — same convention as [`Channel::reader`].
    pub read_by: &'static str,
    /// Requirement this field closes, if any. Every entry is `None` today, which
    /// is the fact the sentinel test is built to keep true.
    pub satisfies: Option<&'static str>,
}

/// Everything the three trace tiers carry. Enumerated from the golden's own keys
/// (see [`AxisRows::keys`]), and the reconciliation compares it against the file
/// in both directions, so this list cannot quietly run ahead of or behind the data.
pub const AXIS_FIELD_CONTRACT: &[ContractField] = &[
    // -- v1: the seven-slot world snapshot, present in all three tiers ----------
    ContractField {
        tier: "v1",
        key: "f",
        read_by: "trace::read_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "mode",
        read_by: "trace::read_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "occ",
        read_by: "trace::read_trace, golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "xlo",
        read_by: "trace::read_trace, golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "xhi",
        read_by: "trace::read_trace, golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "ylo",
        read_by: "trace::read_trace, golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "yhi",
        read_by: "trace::read_trace, golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v1",
        key: "st",
        read_by: "trace::read_trace",
        satisfies: None,
    },
    // -- v2: pad and flag bytes -------------------------------------------------
    ContractField {
        tier: "v2",
        key: "$420",
        read_by: "unconsumed",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "mflg",
        read_by: "golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "sflg",
        read_by: "golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "beat",
        read_by: "golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "step",
        read_by: "unconsumed",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "sacc",
        read_by: "unconsumed",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "smag",
        read_by: "unconsumed",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "pad",
        read_by: "trace::read_trace, golden_audit::AxisRows",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "pad2",
        read_by: "trace::read_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v2",
        key: "inp",
        read_by: "trace::read_trace",
        satisfies: None,
    },
    // -- v3: the motion kernel's own inputs and event stream --------------------
    ContractField {
        tier: "v3",
        key: "ang",
        read_by: "trace::read_motion_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v3",
        key: "dist",
        read_by: "trace::read_motion_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v3",
        key: "xfrac",
        read_by: "trace::read_motion_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v3",
        key: "y3",
        read_by: "trace::read_motion_trace",
        satisfies: None,
    },
    ContractField {
        tier: "v3",
        key: "mev",
        read_by: "trace::read_motion_trace, golden_audit::AxisRows",
        satisfies: None,
    },
];

/// A read the domain side would need in order to recompute something it currently
/// can only cite. `satisfied_by` is the reconciliation half: filling it in is a
/// deliberate edit, and the sentinel test requires it to agree with
/// [`AXIS_FIELD_CONTRACT`] rather than merely to look plausible.
#[derive(Debug)]
pub struct AxisRequirement {
    /// Requirement id as written in `specs/gamediff` (P5c17 A2/A3).
    pub id: &'static str,
    /// The shape of the read, with no field name — naming and the producer side
    /// belong to the forensic line.
    pub read: &'static str,
    /// The contract key that closes it, or `None` while it is still open.
    pub satisfied_by: Option<&'static str>,
}

/// The four open requests of P5c17, all of them **unsampled today**.
///
/// Retirement condition, per row and mechanically enforced by
/// [`reconcile_axis_reads`]: when a batch adds the sampling, it must add the new
/// key to [`AXIS_FIELD_CONTRACT`] (otherwise the golden starts carrying a key no
/// registration mentions, class [`AxisFinding::KeyInDataNotRegistered`]) *and*
/// set this row's `satisfied_by` to that key
/// (otherwise the two tables disagree). Half of that is a red test, not a TODO.
pub const AXIS_REQUIREMENTS: &[AxisRequirement] = &[
    AxisRequirement {
        id: "A-1",
        read: "logical tick counter, one byte per frame",
        satisfied_by: None,
    },
    AxisRequirement {
        id: "A-2",
        read: "fast/slow lane state bit, one byte per frame",
        satisfied_by: None,
    },
    AxisRequirement {
        id: "A-3",
        read: "the second AND input of the lane decision, one byte per frame",
        satisfied_by: None,
    },
    AxisRequirement {
        id: "A-4",
        read: "pad byte at the lane decision instant, event-ordered rather than per frame",
        satisfied_by: None,
    },
];

/// One way the tick-axis reconciliation or its authority can be wrong. Each class
/// has its own test in `tests/tick_axis_audit.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AxisFinding {
    /// The golden carries a key the contract table does not register: new
    /// sampling has landed without anyone writing down what it is for.
    KeyInDataNotRegistered { tier: &'static str, key: String },
    /// The contract registers a key this golden tier no longer carries.
    RegisteredKeyAbsentFromData {
        tier: &'static str,
        key: &'static str,
    },
    /// A tier the contract registers was not handed to the reconciliation, so it
    /// was silently left unchecked.
    TierWithoutData { tier: &'static str },
    /// A contract field claims to satisfy a requirement id that does not exist.
    ClaimNamesUnknownRequirement {
        key: &'static str,
        requirement: &'static str,
    },
    /// The requirement table and the contract fields disagree about what closes a
    /// requirement: one side moved, the other did not.
    RequirementRowDisagreesWithContract {
        requirement: &'static str,
        expected: Option<String>,
        found: Option<&'static str>,
    },
    /// Two contract fields both claim to close one requirement.
    RequirementClaimedByTwoFields {
        requirement: &'static str,
        first: &'static str,
        second: &'static str,
    },
    /// A requirement row names a key, but no golden tier carries it.
    RequirementNamesAbsentKey {
        requirement: &'static str,
        key: &'static str,
    },
    /// The authority's gap histogram does not account for its frame count, so at
    /// least one of the two transcribed numbers is wrong.
    AuthorityGapCountInconsistent { frames: usize, gaps_named: usize },
    /// The authority's gap table is malformed (unsorted, duplicated, or a zero
    /// count), i.e. transcribed wrongly.
    AuthorityGapTableMalformed,
    /// The authority's frame count contradicts the second published number that
    /// ties it to the slot-scan count.
    AuthoritySlotReadCountInconsistent { frames: usize, slot_reads: usize },
    /// The authority's frame count contradicts the other document's count of the
    /// same object.
    AuthorityEventCountInconsistent {
        frames: usize,
        other_document: usize,
    },
    /// The station registry no longer holds the two published readings, so the
    /// "station matters" lesson cannot be checked at all.
    CalibreRegistryTooShort {
        /// How many calibres are registered.
        entries: usize,
    },
    /// An interval reading carries no station label, which P5b50 s10 forbids.
    CalibreUnlabelled {
        /// Registry index of the offending row.
        index: usize,
    },
    /// One station's own gap table does not account for its own tick count.
    CalibreGapCountInconsistent {
        /// Which station.
        station: &'static str,
        /// Ticks it claims to select.
        frames: usize,
        /// Intervals its table names.
        gaps_named: usize,
    },
    /// The two stations no longer count the same number of ticks, which is the
    /// one thing that made "different tables, same rhythm" survivable.
    StationFrameCountsDiffer {
        /// First registry row's count.
        first: usize,
        /// Second registry row's count.
        second: usize,
    },
    /// The two stations now publish the same interval table: either a correction
    /// merged them, or the station qualifier has become decoration.
    StationsReadIdentically {
        /// The shared tick count.
        frames: usize,
    },
    /// The published difference between the two stations' tables moved.
    StationGapDeltaDiffers {
        /// Pinned delta, jump site minus entry site.
        expected: Vec<(u64, i64)>,
        /// What the registered tables say now.
        found: Vec<(u64, i64)>,
    },
    /// The interval multiset moved by an amount the split-tick count cannot
    /// explain: each tick a frame boundary cuts rewrites exactly two intervals.
    SplitTickTieBroken {
        /// Total intervals moved, counted with multiplicity.
        gap_moves: i64,
        /// Pinned number of ticks the frame boundary cuts.
        split_ticks: usize,
    },
}

impl AxisFinding {
    /// One-line description for failure messages.
    pub fn describe(&self) -> String {
        match self {
            AxisFinding::KeyInDataNotRegistered { tier, key } => format!(
                "the {tier} golden carries field {key:?}, which AXIS_FIELD_CONTRACT does not \
                 register: new sampling without a reconciliation entry"
            ),
            AxisFinding::RegisteredKeyAbsentFromData { tier, key } => format!(
                "AXIS_FIELD_CONTRACT registers {key:?} for {tier}, but no golden row of that \
                 tier carries it"
            ),
            AxisFinding::TierWithoutData { tier } => format!(
                "AXIS_FIELD_CONTRACT registers fields for {tier} but no key set was supplied \
                 for that tier, so it was not checked"
            ),
            AxisFinding::ClaimNamesUnknownRequirement { key, requirement } => format!(
                "contract field {key:?} claims to satisfy requirement {requirement}, which \
                 AXIS_REQUIREMENTS does not list"
            ),
            AxisFinding::RequirementRowDisagreesWithContract {
                requirement,
                expected,
                found,
            } => format!(
                "requirement {requirement} says satisfied_by {:?} while the contract fields say \
                 {:?}: the reconciliation table and the field registration are out of step",
                expected.clone().unwrap_or_default(),
                found.unwrap_or_default()
            ),
            AxisFinding::RequirementClaimedByTwoFields {
                requirement,
                first,
                second,
            } => format!(
                "requirement {requirement} is claimed by both {first:?} and {second:?}: one \
                 read, one owner"
            ),
            AxisFinding::RequirementNamesAbsentKey { requirement, key } => format!(
                "requirement {requirement} says it is closed by {key:?}, which no golden tier \
                 carries: a reconciliation table ahead of the sampling"
            ),
            AxisFinding::AuthorityGapCountInconsistent { frames, gaps_named } => format!(
                "the tick-axis authority names {gaps_named} gaps between consecutive entries but \
                 claims {frames} entries (a gap table accounts for count - 1)"
            ),
            AxisFinding::AuthorityGapTableMalformed => "the tick-axis authority's gap table is \
                 unsorted, duplicated, or holds a zero count: transcribed wrongly"
                .to_owned(),
            AxisFinding::AuthoritySlotReadCountInconsistent { frames, slot_reads } => format!(
                "the authority claims {frames} entry frames, which does not tie to the published \
                 slot-scan count {slot_reads} = {AXIS_SLOTS} x frames (the product ties the scan \
                 side: see TICK_AXIS_RING_WITHOUT_CHAIN)"
            ),
            AxisFinding::AuthorityEventCountInconsistent {
                frames,
                other_document,
            } => format!(
                "the authority claims {frames} entry frames while the second document counts \
                 {other_document} ring laps: two stations, transcribed apart from each other"
            ),
            AxisFinding::CalibreRegistryTooShort { entries } => format!(
                "only {entries} tick-axis station calibre(s) are registered: with fewer than two \
                 there is nothing to compare, so the station qualifier is unchecked"
            ),
            AxisFinding::CalibreUnlabelled { index } => format!(
                "tick-axis calibre #{index} carries no station label: an interval reading must \
                 name its observation station (P5b50 s10)"
            ),
            AxisFinding::CalibreGapCountInconsistent {
                station,
                frames,
                gaps_named,
            } => format!(
                "the {station} tick-axis calibre names {gaps_named} intervals but claims {frames} \
                 ticks (a gap table accounts for count - 1)"
            ),
            AxisFinding::StationFrameCountsDiffer { first, second } => format!(
                "the two tick-axis stations select {first} and {second} ticks: the published claim \
                 is that both select the same ticks and differ only in frame attribution"
            ),
            AxisFinding::StationsReadIdentically { frames } => format!(
                "both tick-axis stations now publish the same interval table over {frames} ticks: \
                 the station qualifier has become decoration, or a correction was merged wrongly"
            ),
            AxisFinding::StationGapDeltaDiffers { expected, found } => format!(
                "the published station delta is {expected:?} but the registered tables give \
                 {found:?} (jump site minus entry site): one histogram moved alone"
            ),
            AxisFinding::SplitTickTieBroken {
                gap_moves,
                split_ticks,
            } => format!(
                "the two stations' tables move {gap_moves} intervals, which {split_ticks} split \
                 tick(s) cannot account for (each cut tick rewrites exactly two)"
            ),
        }
    }
}

/// The authority's own internal consistency. All three legs are cross-checks
/// against **other published numbers**, so none of them is the tautology "this
/// constant equals itself"; none of them proves the tick rhythm either.
pub fn authority_findings() -> Vec<AxisFinding> {
    let mut findings = Vec::new();
    let named: usize = TICK_AXIS_AUTHORITY_GAPS
        .iter()
        .map(|(_, count)| count)
        .sum();
    if named + 1 != TICK_AXIS_AUTHORITY_FRAMES {
        findings.push(AxisFinding::AuthorityGapCountInconsistent {
            frames: TICK_AXIS_AUTHORITY_FRAMES,
            gaps_named: named,
        });
    }
    let malformed = TICK_AXIS_AUTHORITY_GAPS
        .iter()
        .any(|(_, count)| *count == 0)
        || TICK_AXIS_AUTHORITY_GAPS
            .windows(2)
            .any(|pair| pair[0].0 >= pair[1].0);
    if malformed {
        findings.push(AxisFinding::AuthorityGapTableMalformed);
    }
    if TICK_AXIS_AUTHORITY_FRAMES
        .checked_mul(AXIS_SLOTS)
        .map(|product| product != TICK_AXIS_AUTHORITY_SLOT_READS)
        .unwrap_or(true)
    {
        findings.push(AxisFinding::AuthoritySlotReadCountInconsistent {
            frames: TICK_AXIS_AUTHORITY_FRAMES,
            slot_reads: TICK_AXIS_AUTHORITY_SLOT_READS,
        });
    }
    if TICK_AXIS_AUTHORITY_FRAMES != TICK_AXIS_AUTHORITY_RING_EVENTS {
        findings.push(AxisFinding::AuthorityEventCountInconsistent {
            frames: TICK_AXIS_AUTHORITY_FRAMES,
            other_document: TICK_AXIS_AUTHORITY_RING_EVENTS,
        });
    }
    findings
}

/// Why the register in [`TICK_AXIS_RING_WITHOUT_CHAIN`] still has teeth after the
/// attribution moved: the rows are about which **station** counted what, and a later
/// paraphrase that turns the `7 x` product back into "the chain drives the scan" has
/// to delete or soften a row to pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StationDecoupleFinding {
    /// The scan side's own product broke: `slot_reads` is no longer
    /// `ring_laps x AXIS_SLOTS`, so the row no longer describes a scan ring at all.
    ScanProductBroken {
        band: &'static str,
        ring_laps: usize,
        slot_reads: usize,
    },
    /// A row was softened into a window where the chain counter is not zero, which
    /// removes the counterexample it exists to publish.
    CounterexampleChainNotZero {
        band: &'static str,
        chain_entries: usize,
    },
    /// The counterexample needs at least two bands: one band alone is a window
    /// artefact, and the batch publishes three.
    CounterexampleRegisterTooThin { rows: usize },
    /// One band lists an alias and its target on opposite sides of the kernel
    /// bipartition, which cannot happen while both indices run the same body.
    AliasSplitAcrossKernelBipartition {
        tape: &'static str,
        alias: u8,
        target: u8,
    },
    /// A row claims [`MachineStatus::Reverified`] while [`RING_ROW_CONTEST`] is still
    /// registered. This crate runs no tape, so a row cannot certify its own instrument
    /// by changing a word: retiring the challenge means withdrawing the challenge and
    /// flipping the rows **in the same change**, and doing only the second half is a
    /// row asserting that someone else's challenge was answered.
    RowClaimsCleanWhileInstrumentContested {
        band: &'static str,
        reverified_by: &'static str,
    },
    /// The inverse direction: rows still say [`MachineStatus::Contested`] but the
    /// challenge has been deleted from the file. A status flag with nothing behind it
    /// is decoration, and the honest way to retire a challenge is to answer it.
    ContestedRowsWithoutRegisteredChallenge { rows: usize },
    /// A row flipped to [`MachineStatus::Reverified`] and its citation names no landed
    /// file. "The warning is withdrawn" is a sentence; the withdrawal has to point at the
    /// document that says it, at full sha length, because on 2026-12-18 two prose shas in
    /// this exchange did not match the file or commit they described.
    ReverifiedRowWithoutLandedCitation {
        band: &'static str,
        reverified_by: &'static str,
    },
}

/// Coherence of the two registers above, checked against the scan-gate rows this
/// crate already cites. Nothing here is re-derived from a golden: every input is a
/// transcription, which is exactly why the arithmetic between them is worth a leg.
pub fn station_decouple_findings() -> Vec<StationDecoupleFinding> {
    let mut findings = Vec::new();
    if TICK_AXIS_RING_WITHOUT_CHAIN.len() < 2 {
        findings.push(StationDecoupleFinding::CounterexampleRegisterTooThin {
            rows: TICK_AXIS_RING_WITHOUT_CHAIN.len(),
        });
    }
    let contest = RING_ROW_CONTEST;
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        if row.slot_reads != row.ring_laps * AXIS_SLOTS {
            findings.push(StationDecoupleFinding::ScanProductBroken {
                band: row.band,
                ring_laps: row.ring_laps,
                slot_reads: row.slot_reads,
            });
        }
        if row.chain_entries != 0 {
            findings.push(StationDecoupleFinding::CounterexampleChainNotZero {
                band: row.band,
                chain_entries: row.chain_entries,
            });
        }
        match (contest, row.machine) {
            (Some(_), MachineStatus::Reverified(by)) => {
                findings.push(
                    StationDecoupleFinding::RowClaimsCleanWhileInstrumentContested {
                        band: row.band,
                        reverified_by: by,
                    },
                );
            }
            (None, MachineStatus::Contested) | (Some(_), MachineStatus::Contested) => {}
            (None, MachineStatus::Reverified(by)) => {
                if row.machine.clearing_sha().is_none() {
                    findings.push(StationDecoupleFinding::ReverifiedRowWithoutLandedCitation {
                        band: row.band,
                        reverified_by: by,
                    });
                }
            }
        }
    }
    // The missing-challenge direction is a property of the file, not of a row, so it
    // is reported once rather than once per row.
    if contest.is_none()
        && TICK_AXIS_RING_WITHOUT_CHAIN
            .iter()
            .any(|row| matches!(row.machine, MachineStatus::Contested))
    {
        findings.push(
            StationDecoupleFinding::ContestedRowsWithoutRegisteredChallenge {
                rows: TICK_AXIS_RING_WITHOUT_CHAIN.len(),
            },
        );
    }
    for set in SCAN_GATE_BIT5_SETS {
        for (alias, target) in VECTOR_TABLE_ALIASES {
            let alias_with = set.handles_with_kernel.contains(alias);
            let alias_without = set.handles_without_kernel.contains(alias);
            let target_with = set.handles_with_kernel.contains(target);
            let target_without = set.handles_without_kernel.contains(target);
            if (alias_with && target_without) || (alias_without && target_with) {
                findings.push(StationDecoupleFinding::AliasSplitAcrossKernelBipartition {
                    tape: set.tape,
                    alias: *alias,
                    target: *target,
                });
            }
        }
    }
    findings
}

/// Registration tier rank: a v3 golden carries every field registered for v1 and
/// v2 as well, so registration is **inherited** downwards. An unknown label has no
/// rank, which makes every one of its keys look unregistered — fail-closed.
pub fn tier_rank(tier: &str) -> Option<u8> {
    match tier {
        "v1" => Some(1),
        "v2" => Some(2),
        "v3" => Some(3),
        _ => None,
    }
}

/// Compare the golden's own key sets with the contract, and the contract's
/// requirement claims with the requirement table. `data` is one entry per tier,
/// usually built from [`AxisRows::keys`].
///
/// An empty result is the only acceptable answer for the live goldens. It proves
/// only that the three tables still describe the same set of fields — that the
/// tick axis's missing reads are **still** missing, and that nobody has smuggled a
/// read in without saying so. It proves nothing about whether a registered read is
/// useful, and nothing about the rhythm itself.
pub fn reconcile_axis_reads(
    data: &[(&'static str, &BTreeSet<String>)],
    contract: &[ContractField],
    requirements: &[AxisRequirement],
    calibres: &[TickAxisCalibre],
    expected_station_delta: &[(u64, i64)],
    split_ticks: usize,
) -> Vec<AxisFinding> {
    let mut findings = authority_findings();
    findings.extend(calibre_findings(
        calibres,
        expected_station_delta,
        split_ticks,
    ));

    for field in contract {
        let Some((_, keys)) = data.iter().find(|(tier, _)| *tier == field.tier) else {
            findings.push(AxisFinding::TierWithoutData { tier: field.tier });
            continue;
        };
        if !keys.contains(field.key) {
            findings.push(AxisFinding::RegisteredKeyAbsentFromData {
                tier: field.tier,
                key: field.key,
            });
        }
    }
    for (tier, keys) in data {
        let here = tier_rank(tier);
        for key in keys.iter() {
            let registered = contract.iter().any(|field| {
                field.key == key
                    && match (tier_rank(field.tier), here) {
                        (Some(registered), Some(carried)) => registered <= carried,
                        _ => false,
                    }
            });
            if !registered {
                findings.push(AxisFinding::KeyInDataNotRegistered {
                    tier,
                    key: key.clone(),
                });
            }
        }
    }

    for field in contract {
        if let Some(claimed) = field.satisfies {
            if !requirements.iter().any(|row| row.id == claimed) {
                findings.push(AxisFinding::ClaimNamesUnknownRequirement {
                    key: field.key,
                    requirement: claimed,
                });
            }
        }
    }

    for requirement in requirements {
        let claimants: Vec<&'static str> = contract
            .iter()
            .filter(|field| field.satisfies == Some(requirement.id))
            .map(|field| field.key)
            .collect();
        let found = claimants.first().copied();
        if claimants.len() > 1 {
            findings.push(AxisFinding::RequirementClaimedByTwoFields {
                requirement: requirement.id,
                first: claimants[0],
                second: claimants[1],
            });
        }
        if found != requirement.satisfied_by {
            findings.push(AxisFinding::RequirementRowDisagreesWithContract {
                requirement: requirement.id,
                expected: requirement.satisfied_by.map(str::to_string),
                found,
            });
        }
        if let Some(key) = requirement.satisfied_by {
            let present = data
                .iter()
                .any(|(_, keys)| keys.iter().any(|carried| carried == key));
            if !present {
                findings.push(AxisFinding::RequirementNamesAbsentKey {
                    requirement: requirement.id,
                    key,
                });
            }
        }
    }
    findings
}

// --- R-PARAM-1: one-shot parameter load (P5c19) -----------------------------
//
// P5b51 §9 read five handler initialisation blocks that load the motion-distance
// parameter once, and P5b52 §0.2 closed the lifecycle half: the bit that keeps a
// block from running again is the eighth bit of the slot's routing index byte, and
// **no writer was ever seen clearing that bit while keeping the index** (pure
// clears: bands 0/1/3 zero, band 2 one data coincidence). So a load is a
// transition side effect keyed on the routing index, not a frame behaviour, and
// `crate::param` models it that way.
//
// What the golden can and cannot see about that rule is the interesting part, and
// it is not what one would guess:
//
// * the frame-end `dist` channel (`$0316,x`) shows **value changes**, never writes.
//   P5b51's own pin table proves the gap: on band 0 site `ph$08681` executed 12
//   writes and changed the value 5 times. Seven writes are invisible to any
//   frame-end reader, so no frame-end channel can count loads;
// * the residency key itself is **unsampled** — `$43,x` is in no contract field
//   (requirement A-5). The closest readable byte is the v1 `st` field (`$6C,x`), a
//   different state notion. Formulating R-PARAM-1 on it is refuted by the golden:
//   `tests/param_lifecycle.rs` computes the counterexamples from the file rather
//   than quoting anyone, and each of them contains a change **to zero**, i.e. the
//   parameter being consumed/cleared mid-residency (P5b8/P5b28's lifecycle), which
//   is the mechanism the naive formulation mistook for a repeated load.
//
// So this block is mostly a **disconfirmation** witness. It keeps the separation
// between "what five writers load" and "what the parameter is seen holding"
// executable, and it turns red if a later batch tries to treat the sampled state
// byte as if it supported the rule.

/// Requirements P5c19 hands back to the forensic line (planned P5b53: a v4
/// contract that only **adds** fields; v1/v2/v3 keys stay untouched).
///
/// Same mechanical retirement as [`AXIS_REQUIREMENTS`]: a contract field must
/// claim the id *and* this row must name the key, or the reconciliation is red.
///
/// Status at landing time: P5b53 shipped that contract while this batch was in
/// flight — `tapes/trace_play1_v4.jsonl`, v3's field tree plus `rt` (frame-end
/// `$43,x` byte), `rd` (routing index as read at the dispatch site) and `we`
/// (bus writes to `$0316,x` as events). Its reading rules belong to
/// `workshop/evidence/p5b53_trace_v4_channels.md`. A-5/A-6 stay `None` here on
/// purpose: these rows describe **what readers in this crate open**, and none of
/// them opens v4 yet. Retiring a row means adding a v4 reader, a `CHANNELS`
/// entry and a manifest pin in a later batch, not editing this table.
///
/// P5b54 landed right after that: `trace_play1_v5.jsonl` adds `rw`, the writes
/// to the routing index itself, so A-5 has an observation upstream too. Same
/// answer — the rows still say `None`, and v5 was registered identity-only at
/// that point (P5c60 gave it a reader; see the P5c60 paragraph below).
///
/// P5c60 opened v4 and v5 as well, but for a different question again:
/// [`crate::trace_lineage`] compares the six band-0 tiers cell by cell and finds
/// one recorded run at increasing field depth — 6,000 rows and an identical `f`
/// column in all six, key sets nested `v1 < v2 < v3 < v4 < v5 = v6`, zero
/// differing cells for every adjacent pair except v5/v6, and there 2,940 of
/// 162,000 cells differ, all on the four event keys, vanishing when the `@n`
/// suffix is removed from 7,303 tokens. Both files have a reader and a pin now.
/// The rows still say `None`, and this time the reason is measured rather than
/// administrative: the only new thing those readers do is compare a byte against
/// another tier's copy of the same byte, which is an identity statement about the
/// recordings and not the residency payload A-5 asked for.
///
/// P5c20 opened v6 (`trace_play1_v6.jsonl`: the v5 record verbatim plus each
/// event's `@n` ordinal), so that file has a reader and a pin now — and the rows
/// still say `None`. P5c25 added a second view of the same file that **does** type
/// `rt`/`rd`/`rw` ([`crate::trace::read_index_channel`]), and they still say
/// `None`, now for a measured reason instead of an absent reader: what that view
/// establishes is that the frame-end byte is **not** the value the dispatch site
/// read — 324 of the window's 2,361 reads differ, 94 of them in the low seven
/// bits, i.e. naming a different handler (the P5c25 block below pins the counts).
/// What A-5 asked for is a residency key a rule can be reconciled against, and
/// the golden offers a frame-end projection plus a dispatch-instant read of the
/// route; neither is the byte the load block's guard branched on. A row is retired
/// by reading the payload the row asks for, not by opening a file the payload
/// happens to sit in.
pub const PARAM_REQUIREMENTS: &[AxisRequirement] = &[
    AxisRequirement {
        id: "A-5",
        read: "slot routing index, one byte per frame, low seven bits and bit 7 readable",
        satisfied_by: None,
    },
    AxisRequirement {
        id: "A-6",
        read: "parameter load writes as events (writer and written value), not a per-frame \
               boolean: a block can run more than once inside one frame",
        satisfied_by: None,
    },
    AxisRequirement {
        id: "A-7",
        read: "the writer behind the sampled parameter value that none of the five evidenced \
               blocks loads",
        satisfied_by: None,
    },
];

/// One station's cited in-band write count and value-change count.
///
/// Cited from `workshop/evidence/p5b51_pin_b0_r1.json` (`siteS` / `siteChg`),
/// which counts writes of the **arm byte** `$4a,x`; see
/// [`PARAM_LOAD_SITES_BAND0`] for the P5c29 correction that says so in as many
/// words. The
/// crate does not read that file: it lives outside the audited golden dirs, and
/// consuming it would need a reader, a channel registration and the forensic line's
/// claim. Citing the pair and pinning the **relationship** between the two numbers
/// is what belongs here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParamSiteWrites {
    /// The site, as the forensic line names it. A machine address: a citation, not
    /// a domain concept.
    pub site: &'static str,
    /// Times the station wrote its byte in-band. Which byte: see
    /// [`PARAM_LOAD_SITES_BAND0`]'s correction — the arm byte, not the distance
    /// parameter.
    pub writes: usize,
    /// Times one of those writes actually changed the value.
    pub value_changes: usize,
}

/// P5b51 band 0 (`tape_play1`, window f3227..5599 — the same tape and window as the
/// v3 golden). Bands 1/2/3 of that batch are other tapes with **no golden in
/// `tapes/`**, so nothing here can be cross-checked against them, and no band-0
/// conclusion may be quoted as if it covered them.
///
/// **What byte this is (P5c29 correction).** All seven stations are
/// `sta $4a,X` — the *arm byte* whose set/clear sites are P5b51's own subject
/// (`siteS` / `siteChg` in its pin files) — and **not** writes of the distance
/// parameter. Re-derived from the ROM with `tools/dis_span.js` over each
/// station's own addressing. The distance parameter's roster is the `we` channel
/// P5b53 §3 C1 publishes (19 stations, 879 writes, 0 off-roster), registered in
/// [`DIST_READ_ROWS`] row `D-6` and recomputed in `tests/distance_channel_state.rs`.
/// The const's name predates that distinction; renaming it would move a pinned
/// name between batches for no gain, so the correction lives here and in the
/// test's doc, and any sentence that reads these numbers as the distance
/// parameter's own is wrong.
pub const PARAM_LOAD_SITES_BAND0: &[ParamSiteWrites] = &[
    ParamSiteWrites {
        site: "ph$083c9",
        writes: 1,
        value_changes: 1,
    },
    ParamSiteWrites {
        site: "ph$08681",
        writes: 12,
        value_changes: 5,
    },
    ParamSiteWrites {
        site: "ph$08782",
        writes: 7,
        value_changes: 7,
    },
    ParamSiteWrites {
        site: "ph$087b9",
        writes: 7,
        value_changes: 7,
    },
    ParamSiteWrites {
        site: "ph$087de",
        writes: 4,
        value_changes: 4,
    },
    ParamSiteWrites {
        site: "ph$08822",
        writes: 3,
        value_changes: 3,
    },
    ParamSiteWrites {
        site: "ph$08e61",
        writes: 4,
        value_changes: 4,
    },
];

/// One residency of the sampled state key, with the parameter changes inside it.
///
/// `state_key` is the v1 `st` byte (`$6C,x`) — a **proxy** for the residency key,
/// used precisely because the routing index is unsampled (A-5). It is not the
/// machine's key, and a run holding several changes says "the sampled key cannot
/// carry this rule", not "the machine loaded twice".
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ResidencyRun {
    /// Slot the run belongs to.
    pub slot: usize,
    /// The sampled state byte held for the whole run.
    pub state_key: u8,
    /// First frame of the run.
    pub from: u64,
    /// Last frame of the run.
    pub to: u64,
    /// Parameter changes inside the run: `(frame, old, new)`.
    pub changes: Vec<(u64, u8, u8)>,
}

impl ResidencyRun {
    /// Does this run contain a change **to zero**, i.e. the parameter being
    /// consumed/cleared rather than loaded?
    pub fn holds_clear_to_zero(&self) -> bool {
        self.changes.iter().any(|&(_, _, new)| new == 0)
    }
}

/// Everything a golden reader measured about the load parameter, in the shape the
/// checks need. Assembled by the caller: this crate keeps the golden IO in
/// [`crate::trace`].
pub struct ParamEvidence<'a> {
    /// Frame-end values of the parameter seen anywhere in the band, `(value, frames)`.
    pub sampled_values: &'a [(u8, usize)],
    /// Values that appear as the **target** of a frame-to-frame change.
    pub new_values: &'a [(u8, usize)],
    /// Frame-to-frame change count per traced slot, index = slot.
    pub per_slot_changes: &'a [usize],
    /// Slots whose change count is pinned to zero on this band.
    pub silent_slots: &'a [usize],
    /// Residencies holding more than one change (the refutation's payload).
    pub counterexamples: &'a [ResidencyRun],
    /// Cited per-site write/value-change counts.
    pub sites: &'a [ParamSiteWrites],
    /// The five blocks' load constants, deduplicated and ascending.
    pub load_values: &'a [u8],
}

/// A way the parameter evidence can fail to support the load rule.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ParamFinding {
    /// No residency holds more than one change, so the refutation of the naive
    /// formulation has nothing to point at. The witness would be vacuous.
    ResidencyOnceClaimNotRefuted,
    /// A repeated change with no clear-to-zero anywhere in the run: the
    /// consumed-not-loaded explanation does not cover it, so it may be a real
    /// repeated load and the sampled key would be telling the truth after all.
    ResidencyRepeatWithoutClear {
        /// Slot of the offending run.
        slot: usize,
        /// Its sampled state key.
        state_key: u8,
        /// Its first frame.
        from: u64,
        /// How many changes it holds.
        repeats: usize,
    },
    /// A block's load constant is never seen as the target of a change on this
    /// band, so the band cannot witness that block.
    LoadValueNeverObserved {
        /// The unread value.
        d: u8,
    },
    /// The load constants do not sit **strictly inside** the sampled value range.
    /// Either a constant is unseen (the band cannot witness a block), or nothing
    /// lies outside them — in which case "the constants are a reading of five
    /// writers, not a bound on the sampled range" would be an empty distinction.
    LoadConstantsDoNotNarrowAnything {
        /// Constants never sampled in the band.
        missing: Vec<u8>,
        /// Sampled values outside the constant set.
        outside: Vec<u8>,
    },
    /// A slot pinned silent on this band now shows changes.
    SilentSlotChanged {
        /// The slot.
        slot: usize,
        /// How many changes were measured.
        changes: usize,
    },
    /// A cited site changed its value more often than it wrote: the pin table was
    /// transcribed wrongly, or the two numbers are not what they are called.
    SiteValueChangesExceedWrites {
        /// The site.
        site: &'static str,
        /// Cited writes.
        writes: usize,
        /// Cited value changes.
        value_changes: usize,
    },
    /// Every cited site wrote exactly as often as it changed the value, so the
    /// claim "a frame-end channel cannot count writes" has lost its example.
    SiteInvisibleRewritesAbsent,
}

impl ParamFinding {
    /// One-line description for failure messages.
    pub fn describe(&self) -> String {
        match self {
            ParamFinding::ResidencyOnceClaimNotRefuted => {
                "every sampled residency holds at most one parameter change: the naive \
                 formulation is not refuted on this band, so the witness has nothing to say"
                    .to_string()
            }
            ParamFinding::ResidencyRepeatWithoutClear {
                slot,
                state_key,
                from,
                repeats,
            } => format!(
                "slot {slot} state {state_key:#04x} from frame {from} holds {repeats} parameter \
                 changes with no clear to zero: not explained by consumption, so the sampled key \
                 may be a real residency key"
            ),
            ParamFinding::LoadValueNeverObserved { d } => {
                format!("a block loads {d} but no frame-to-frame change lands on {d} in this band")
            }
            ParamFinding::LoadConstantsDoNotNarrowAnything { missing, outside } => format!(
                "load constants and sampled range are not in the documented relation (unseen \
                 constants {missing:?}, sampled values outside them {outside:?}): the separation \
                 between writer readings and the value range would be empty"
            ),
            ParamFinding::SilentSlotChanged { slot, changes } => format!(
                "slot {slot} was pinned silent on this band but shows {changes} parameter changes"
            ),
            ParamFinding::SiteValueChangesExceedWrites {
                site,
                writes,
                value_changes,
            } => format!(
                "cited site {site} claims {value_changes} value changes from {writes} writes: a \
                 write cannot change the value more than once"
            ),
            ParamFinding::SiteInvisibleRewritesAbsent => {
                "no cited site writes more often than it changes the value, so nothing here shows \
                 that a frame-end channel cannot count loads"
                    .to_string()
            }
        }
    }
}

/// `count` of `value` in a `(value, count)` table.
pub fn value_count(table: &[(u8, usize)], value: u8) -> usize {
    table
        .iter()
        .find(|(seen, _)| *seen == value)
        .map_or(0, |(_, count)| *count)
}

/// One check per [`ParamFinding`] variant, so deleting one call in
/// [`param_findings`] silences exactly one class.
fn check_residency_refuted(evidence: &ParamEvidence<'_>) -> Option<ParamFinding> {
    evidence
        .counterexamples
        .is_empty()
        .then_some(ParamFinding::ResidencyOnceClaimNotRefuted)
}

fn check_clear_step_present(evidence: &ParamEvidence<'_>) -> Vec<ParamFinding> {
    evidence
        .counterexamples
        .iter()
        .filter(|run| !run.holds_clear_to_zero())
        .map(|run| ParamFinding::ResidencyRepeatWithoutClear {
            slot: run.slot,
            state_key: run.state_key,
            from: run.from,
            repeats: run.changes.len(),
        })
        .collect()
}

fn check_load_values_observed(evidence: &ParamEvidence<'_>) -> Vec<ParamFinding> {
    evidence
        .load_values
        .iter()
        .filter(|d| value_count(evidence.new_values, **d) == 0)
        .map(|d| ParamFinding::LoadValueNeverObserved { d: *d })
        .collect()
}

fn check_constants_narrow_nothing(evidence: &ParamEvidence<'_>) -> Option<ParamFinding> {
    let sampled: Vec<u8> = evidence
        .sampled_values
        .iter()
        .map(|(value, _)| *value)
        .filter(|value| !evidence.load_values.contains(value))
        .collect();
    let missing: Vec<u8> = evidence
        .load_values
        .iter()
        .copied()
        .filter(|d| value_count(evidence.sampled_values, *d) == 0)
        .collect();
    (sampled.is_empty() || !missing.is_empty()).then_some(
        ParamFinding::LoadConstantsDoNotNarrowAnything {
            missing,
            outside: sampled,
        },
    )
}

fn check_silent_slots(evidence: &ParamEvidence<'_>) -> Vec<ParamFinding> {
    evidence
        .silent_slots
        .iter()
        .filter_map(|slot| {
            let changes = *evidence.per_slot_changes.get(*slot)?;
            (changes != 0).then_some(ParamFinding::SilentSlotChanged {
                slot: *slot,
                changes,
            })
        })
        .collect()
}

fn check_site_arithmetic(evidence: &ParamEvidence<'_>) -> Vec<ParamFinding> {
    evidence
        .sites
        .iter()
        .filter(|row| row.value_changes > row.writes)
        .map(|row| ParamFinding::SiteValueChangesExceedWrites {
            site: row.site,
            writes: row.writes,
            value_changes: row.value_changes,
        })
        .collect()
}

fn check_invisible_rewrites(evidence: &ParamEvidence<'_>) -> Option<ParamFinding> {
    let any_invisible = evidence
        .sites
        .iter()
        .any(|row| row.value_changes < row.writes);
    (!any_invisible).then_some(ParamFinding::SiteInvisibleRewritesAbsent)
}

/// Every parameter check at once. Silence here is what "the parameter evidence
/// still supports R-PARAM-1 in the documented shape" means; each class is also
/// reachable alone, and [`crate::param`] is deliberately not consulted — a model
/// cannot cross-check itself.
pub fn param_findings(evidence: &ParamEvidence<'_>) -> Vec<ParamFinding> {
    let mut findings = Vec::new();
    findings.extend(check_residency_refuted(evidence));
    findings.extend(check_clear_step_present(evidence));
    findings.extend(check_load_values_observed(evidence));
    findings.extend(check_constants_narrow_nothing(evidence));
    findings.extend(check_silent_slots(evidence));
    findings.extend(check_site_arithmetic(evidence));
    findings.extend(check_invisible_rewrites(evidence));
    findings
}

// --- P5c24: the distance parameter's lifecycle register ---------------------
//
// R-PARAM-1 (`crate::param`) models **one** mechanism of the distance parameter
// (the evidence calls it `$0316,x`, the domain calls it `d`): a handler
// initialisation block loads it once per routing-index residency. The forensic
// line has since measured the rest of that parameter's life — who else writes it,
// with what, how many of those writes change nothing, and which tape each reading
// was taken on — and none of the rest is implemented here, on purpose.
//
// What this register guards against is not a missing feature. It is an **implicit
// claim**: a reader of `crate::param` who takes "the load is a transition side
// effect" for "the load is the only thing that ever happens to the parameter", or a
// later batch that reaches for a decay step because this module looked like the
// place for one. Either turns an unmodelled behaviour into a default, and a default
// carries no evidence. So every in-band behaviour the forensic line has pinned gets
// a row here — with the tape and frame window it was read on and the criterion that
// produced it — and each row says which side of the line it is on, and what would
// move it.
//
// The rows are data and [`lifecycle_findings`] keeps them honest mechanically: a
// row claiming to be modelled must name a symbol that is still in the compile-time
// snapshot, and a row that is not modelled must name what would close it — either a
// requirement row that already exists in [`AXIS_REQUIREMENTS`] /
// [`PARAM_REQUIREMENTS`], or a read no requirement row carries yet. A row whose
// exit nobody can check is prose wearing a struct.
//
// Two further witnesses keep the *sources* from quietly closing a row:
// [`param_api_findings`] pins the method surface of the types that own the
// parameter, and [`decay_vocabulary_findings`] denies the crate a method named
// after the decay/clear machinery it has no evidence for. Both are regression
// witnesses over pinned names — they catch the obvious edit, and they do not prove
// that no unmotivated model of the parameter exists under some other name. The row
// that would be closed under another name has to be edited here to say so, and
// editing this table is a deliberate act with a red test behind it.
//
// Out of scope, stated so it stays out: the angle parameter (`$030F,x`, a separate
// array with its own writer census in P5b28) and anything about **when** a handler
// runs. That is dispatch; it stays unnamed.

/// What would let an unmodelled row become a rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosingRef {
    /// A requirement row this crate already hands to the forensic line
    /// ([`AXIS_REQUIREMENTS`] or [`PARAM_REQUIREMENTS`]). The row is retired by
    /// adding a reader, not by editing this register.
    Requirement(&'static str),
    /// A read no requirement row carries yet. The string says what it is, because
    /// "it needs more evidence" is not an exit.
    Reading(&'static str),
}

/// Which side of the modelling line a row sits on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowStatus {
    /// Implemented here. `by` names the item as `module::Path::item`, and
    /// [`lifecycle_findings`] requires the named item to still be in the snapshot:
    /// deleting the implementation reddens the row instead of orphaning it.
    Modelled {
        /// The item that carries the behaviour, e.g. `param::SlotArm::enter`.
        by: &'static str,
    },
    /// Not implemented, and not because nobody got round to it.
    Unmodelled {
        /// Why no rule can be written from the evidence as it stands.
        why_not: &'static str,
        /// The read that would change that.
        closes: ClosingRef,
    },
}

/// One in-band behaviour of the distance parameter that the forensic line pinned.
#[derive(Clone, Copy, Debug)]
pub struct LifecycleRow {
    /// Register id (`L-*`). These are **not** `R-*` rule names: a row is a reading.
    pub id: &'static str,
    /// The behaviour, with its numbers.
    pub behaviour: &'static str,
    /// Tape and frame window the reading was taken on. Every number in
    /// [`Self::behaviour`] is a reading of *that* band, not a property of the game.
    pub band: &'static str,
    /// Evidence document and criterion id, e.g. `P5b53 §3 C1`.
    pub citation: &'static str,
    /// Modelled here or not.
    pub status: RowStatus,
}

/// The pinned lifecycle of the distance parameter, as read on the observed bands.
///
/// The order is the parameter's own: loads, the guard that makes a load once-only,
/// the writes that are not loads, the clears, the two halving machines, the
/// hold-quantity statement that R-PARAM-1 is entitled to make, and the RAM fill
/// that is not a rule.
pub const PARAM_LIFECYCLE_ROWS: &[LifecycleRow] = &[
    LifecycleRow {
        id: "L-1",
        behaviour: "five handler initialisation blocks load the parameter once, each with its \
                    own constant: 2, 3 (slide), 3 (knockback), 4 (entry), 1",
        band: "values read on band 0 (tape_play1, f3227..6000); the per-call guard identity that \
               makes them once-only was read on all four bands",
        citation: "P5b51 §9 (constants), P5b51 §3 C3 (guard per call, four bands), P5b53 §3 C1 \
                   (writer roster: 879 writes / 19 sites / 0 off-roster)",
        status: RowStatus::Modelled {
            by: "param::HandlerBlock::load_d",
        },
    },
    LifecycleRow {
        id: "L-2",
        behaviour: "re-arming is not a separate happening: no writer was seen clearing the \
                    initialised bit while keeping the routing index, so a new residency means a \
                    new index byte",
        band: "pure clears: bands 0/1/3 = 0 events, band 2 = 1 data coincidence with no bit \
               operator; bands 1/2/3 have no golden in `tapes/`",
        citation: "P5b52 §0.2",
        status: RowStatus::Modelled {
            by: "param::SlotArm::enter",
        },
    },
    LifecycleRow {
        id: "L-3",
        behaviour: "the main player-side load site is a table read, not a constant: the handler \
                    indexes a ROM table by an animation-frame byte and stores the result — 69 \
                    writes in the window, values 2 and 4",
        band: "band 0 (f3227..6000)",
        citation: "P5b8 §2 (69 writes, value transitions), P5b13 §2 [A] + §4 rule 2 \
                   (TABLE_Y 69/69 predicted per case), P5b38 §5 C7 (per-site 69)",
        status: RowStatus::Unmodelled {
            why_not: "the value comes from a table indexed by a byte no contract field carries, \
                      and one constant per block cannot carry a table without inventing the \
                      index; a sixth `HandlerBlock` variant holding a table would be an \
                      invented writer",
            closes: ClosingRef::Requirement("A-5"),
        },
    },
    LifecycleRow {
        id: "L-4",
        behaviour: "a timer-preset handler re-loads the parameter **inside** a residency: it \
                    writes 5 ten times (2→5 ×10) and the main load site writes those back (5→2 \
                    ×10); the same site has a second arm that loads 8, and that arm was never \
                    taken on the band it was measured on",
        band: "band 0 (tape_play1, f3227..6000); the frame-end side of the same ten loads is \
               recomputed from the v3 golden in `tests/param_gap.rs`",
        citation: "P5b8 §2 (02→05 ×10), P5b13 §4 h2 row (5→5 ×103, 2→5 ×10) and §2 (the `tya` \
                   feeder, `LDY #$05` or `LDY #$08` when the frame byte is $0F)",
        status: RowStatus::Unmodelled {
            why_not: "a second write inside one residency is not expressible in a type whose \
                      point is one load per residency, and this block's guard classification was \
                      never established; modelling it as a repeated load on the sampled state \
                      key is refuted by the golden (P5c19's counterexamples in \
                      `tests/param_lifecycle.rs`)",
            closes: ClosingRef::Requirement("A-5"),
        },
    },
    LifecycleRow {
        id: "L-5",
        behaviour: "each of the 55 non-zero segments ends on one write to zero: 28 by the halving \
                    tail, 27 by the other clearing sites (state26_gate ×7, slot_stream_arm ×6, \
                    state15_init ×5, anim6_timer ×4, anim7/8 ×3, state06_watch ×1, \
                    slot_init_tail_b ×1)",
        band: "band 0, full tape (f0..6000)",
        citation: "P5b8 §3 [B] (segment census and clearing-site distribution)",
        status: RowStatus::Unmodelled {
            why_not: "the observation exists (`we` on the v4 tier), the condition does not: which \
                      entry closes the parameter is a state-transition question, and R-MOVE-3 is \
                      not named. A clear method on `param` would be an invented writer",
            closes: ClosingRef::Requirement("A-6"),
        },
    },
    LifecycleRow {
        id: "L-6",
        behaviour: "one handler's tail halves the parameter on every dispatch: 724 executions and \
                    664 of them changing nothing over the full tape; the 60 that do change it are \
                    exactly 32 2→1 and 28 1→0",
        band: "band 0: window f3227..6000 gives 721/661/60, the full tape gives 724/664/60, and \
               the 3-write difference falls before f3227",
        citation: "P5b8 §2 (full tape), P5b13 §4 h0 row (window 661/32/28), P5b38 §5 C7 (721 \
                   per-site), P5b53 §3 C7 (chain identity over 879 writes: no missing write)",
        status: RowStatus::Unmodelled {
            why_not: "the arithmetic is a shift read out of ROM bytes — the forensic line's \
                      instrument, not a sampled observation — and the inputs the band exercises \
                      are only {0,1,2}, which cannot even separate a shift from a decrement \
                      (`tests/param_gap.rs` measures that domain); what is missing to model the \
                      behaviour at all is *when* the tail runs, which is dispatch-side",
            closes: ClosingRef::Reading(
                "the dispatch condition of that tail; no requirement row carries it yet",
            ),
        },
    },
    LifecycleRow {
        id: "L-7",
        behaviour: "a second halving machine exists, in a different instruction form (a \
                    read-modify-write shift on the parameter): 217 executions on that tape, only 4 \
                    halving a live value; on the tape this crate's golden comes from its handler is \
                    never entered at all (0 entries)",
        band: "the advL3 tape (f18000..20000) — **not** one of the four bands above, and no golden \
               for it reaches this crate; band 0 sees 0 entries",
        citation: "P5b25 §0 and §4 (cs6065's tail, 217/4 and play1 入口=0) and P5b21 §9 (two \
                   halving machines in this game)",
        status: RowStatus::Unmodelled {
            why_not: "with no golden on that tape nothing here can be compared to it, and a \
                      single 'the tail halves d' rule would generalise one tape's instrument \
                      into a game rule",
            closes: ClosingRef::Reading(
                "a golden for a tape that executes the second machine",
            ),
        },
    },
    LifecycleRow {
        id: "L-8",
        behaviour: "of the 18 writer sites seen in the window, 17 write only on the branch where \
                    the initialised bit is clear; the halving tail is the exception, writing on \
                    both branches (75 load-side, 646 keep-side)",
        band: "band 0 (f3227..6000)",
        citation: "P5b13 §4 [C2] (17/18 sites, 0 gate violations), P5b25 §2① (four `both` sites; \
                   predicting by branch alone loses 646 writes on this band)",
        status: RowStatus::Unmodelled {
            why_not: "the branch split is inside the guard, which this crate does not model; a \
                      domain rule that read 'initialised ⇒ no writes' would be off by 646 on \
                      this band alone, which is the concrete shape of the implicit claim this \
                      register exists to prevent",
            closes: ClosingRef::Requirement("A-5"),
        },
    },
    LifecycleRow {
        id: "L-9",
        behaviour: "the parameter is a hold quantity, not a per-frame recurrence: 55 non-zero \
                    segments over the full tape, 24 of them constant throughout, every other \
                    change attributable to a named writer",
        band: "band 0, full tape (f0..6000)",
        citation: "P5b8 §3 (segment lifecycle; the same batch's §4 shows d ≠ 0 does not imply \
                   motion, so the hold is not a promise of movement either)",
        status: RowStatus::Modelled {
            by: "param::ParamArm",
        },
    },
    LifecycleRow {
        id: "L-10",
        behaviour: "at frame 4 a bank-7 fill writes 0 into all seven slots (ff→00) before any \
                    handler runs",
        band: "band 0 at f4 — outside the domain window (f < 3227)",
        citation: "P5b8 §2 (the fill, excluded from the domain rules by that batch's own reading)",
        status: RowStatus::Unmodelled {
            why_not: "RAM initialisation, not game behaviour. Registered anyway so that a \
                      sampled 0 in an early frame is not read as a clear event, and so nobody \
                      seeds the model from a filled array",
            closes: ClosingRef::Reading("nothing: this row stays unmodelled by ruling, and a \
                                         batch that wants to change that says so here first"),
        },
    },
];

/// One way the register can rot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleFinding {
    /// Two rows share an id, so "row L-x is closed" stops meaning anything.
    DuplicateRowId {
        /// The id used twice.
        id: &'static str,
    },
    /// A row quotes numbers without saying which tape and window they came from.
    RowWithoutBand {
        /// The row.
        id: &'static str,
    },
    /// A row with no evidence document behind it.
    RowWithoutCitation {
        /// The row.
        id: &'static str,
    },
    /// The row claims a behaviour is implemented, and the named item is gone.
    ModelledSymbolAbsent {
        /// The row.
        id: &'static str,
        /// The path the row named.
        symbol: &'static str,
    },
    /// The row's exit points at a requirement id that does not exist.
    UnknownRequirement {
        /// The row.
        id: &'static str,
        /// The id it pointed at.
        requirement: &'static str,
    },
    /// The row is unmodelled and its exit is empty.
    UnmodelledWithoutClosingRead {
        /// The row.
        id: &'static str,
    },
}

/// Is `needle` present as an identifier in one module's code?
fn identifier_present(src: &str, needle: &str) -> bool {
    identifier_count(src, needle) > 0
}

/// Count identifier occurrences of `needle` in one module's code.
pub fn identifier_count(src: &str, needle: &str) -> usize {
    let code = strip_comments_and_literals(src);
    let bytes = code.as_bytes();
    let want = needle.as_bytes();
    if want.is_empty() {
        return 0;
    }
    let mut hits = 0usize;
    let mut i = 0usize;
    while i + want.len() <= bytes.len() {
        if &bytes[i..i + want.len()] == want
            && (i == 0 || !is_ident_byte(bytes[i - 1]))
            && !bytes.get(i + want.len()).is_some_and(|c| is_ident_byte(*c))
        {
            hits += 1;
            i += want.len();
            continue;
        }
        i += 1;
    }
    hits
}

/// Compare the register with the sources and the requirement tables. An empty
/// result is the only acceptable answer for the live register.
///
/// What it proves is narrow and worth stating: the rows still point at things that
/// exist, and every open row still names an exit that can be checked. It says
/// nothing about whether a `Modelled` row is modelled *correctly* — that is the
/// grid and golden tests' job — and nothing about the machine.
pub fn lifecycle_findings(
    rows: &[LifecycleRow],
    snapshot: &[SourceFile],
    lib_src: &str,
) -> Vec<LifecycleFinding> {
    let mut findings = Vec::new();
    let declared = declared_modules(lib_src);
    let mut open_requirements: Vec<&'static str> = AXIS_REQUIREMENTS
        .iter()
        .chain(PARAM_REQUIREMENTS.iter())
        .map(|row| row.id)
        .collect();
    open_requirements.sort_unstable();
    open_requirements.dedup();

    let mut seen: Vec<&'static str> = Vec::new();
    for row in rows {
        if seen.contains(&row.id) {
            findings.push(LifecycleFinding::DuplicateRowId { id: row.id });
        }
        seen.push(row.id);
        if row.band.trim().is_empty() {
            findings.push(LifecycleFinding::RowWithoutBand { id: row.id });
        }
        if row.citation.trim().is_empty() {
            findings.push(LifecycleFinding::RowWithoutCitation { id: row.id });
        }
        match row.status {
            RowStatus::Modelled { by } => {
                let module = by.split("::").next().unwrap_or(by);
                let item = by.rsplit("::").next().unwrap_or(by);
                let present = snapshot
                    .iter()
                    .find(|(name, _)| *name == module)
                    .filter(|(name, _)| declared.iter().any(|declared| declared == name))
                    .is_some_and(|(_, src)| identifier_present(src, item));
                if !present {
                    findings.push(LifecycleFinding::ModelledSymbolAbsent {
                        id: row.id,
                        symbol: by,
                    });
                }
            }
            RowStatus::Unmodelled { why_not: _, closes } => match closes {
                ClosingRef::Requirement(id) => {
                    if id.trim().is_empty() {
                        findings
                            .push(LifecycleFinding::UnmodelledWithoutClosingRead { id: row.id });
                    } else if !open_requirements.contains(&id) {
                        findings.push(LifecycleFinding::UnknownRequirement {
                            id: row.id,
                            requirement: id,
                        });
                    }
                }
                ClosingRef::Reading(read) => {
                    if read.trim().len() < 20 {
                        findings
                            .push(LifecycleFinding::UnmodelledWithoutClosingRead { id: row.id });
                    }
                }
            },
        }
    }
    findings
}

/// One method declared directly inside an `impl` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredMethod {
    /// The method's name.
    pub name: String,
    /// Whether its first receiver is `&mut self`.
    pub takes_mut_self: bool,
}

/// Every `fn` declared directly inside the `impl` blocks of `type_name`.
///
/// Comments and literals are stripped first, so a mention in prose is not a
/// method. Nested `fn` items sit at depth ≥ 2 and are not collected, and an `impl`
/// for a different type is not read at all.
pub fn impl_method_names(src: &str, type_name: &str) -> Vec<DeclaredMethod> {
    let code = strip_comments_and_literals(src);
    let bytes = code.as_bytes();
    let mut out = Vec::new();
    let mut at = 0usize;
    while let Some(pos) = find_word(&code, at, "impl") {
        at = pos + 4;
        let Some(open) = impl_body_brace(bytes, pos + 4, type_name) else {
            continue;
        };
        let mut depth = 0usize;
        let mut i = open;
        while i < bytes.len() {
            match bytes[i] {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {
                    if depth == 1 {
                        if let Some(end) = find_word_at(bytes, i, "fn") {
                            let start = skip_ws(bytes, end);
                            let ident = ident_end(bytes, start);
                            if ident > start {
                                let name =
                                    String::from_utf8_lossy(&bytes[start..ident]).into_owned();
                                let paren = skip_ws(bytes, ident);
                                let params_end = bytes[paren..]
                                    .iter()
                                    .position(|c| *c == b')')
                                    .map_or(bytes.len(), |p| paren + p);
                                out.push(DeclaredMethod {
                                    takes_mut_self: find_word(&code[i..params_end], 0, "mut")
                                        .is_some(),
                                    name,
                                });
                            }
                            i = ident;
                            continue;
                        }
                    }
                }
            }
            i += 1;
        }
        at = open + 1;
    }
    out
}

/// `i` sits on `impl`; return the byte index of the block's `{}` opening brace when
/// the block belongs to `type_name`.
fn impl_body_brace(bytes: &[u8], mut i: usize, type_name: &str) -> Option<usize> {
    i = skip_generics(bytes, i)?;
    loop {
        i = skip_ws(bytes, i);
        let start = i;
        i = ident_end(bytes, i);
        if i == start {
            return None;
        }
        let name = &bytes[start..i];
        let after = skip_ws(bytes, i);
        if bytes.get(after) == Some(&b':') && bytes.get(after + 1) == Some(&b':') {
            i = after + 2;
            continue;
        }
        if name == b"for" {
            i = after + 3;
            continue;
        }
        let after_type = skip_generics(bytes, after)?;
        let brace = skip_ws(bytes, after_type);
        if name == type_name.as_bytes() && bytes.get(brace) == Some(&b'{') {
            return Some(brace);
        }
        return None;
    }
}

/// Skip an optional `<…>` group; `None` when the angle brackets do not balance.
fn skip_generics(bytes: &[u8], i: usize) -> Option<usize> {
    let mut i = skip_ws(bytes, i);
    if bytes.get(i) != Some(&b'<') {
        return Some(i);
    }
    let mut depth = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'<' => depth += 1,
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            b'{' | b';' => return None,
            _ => {}
        }
        i += 1;
    }
    None
}

/// Position of `word` at or after `from`, matched on identifier boundaries.
fn find_word(haystack: &str, from: usize, word: &str) -> Option<usize> {
    let bytes = haystack.as_bytes();
    let want = word.as_bytes();
    let mut i = from;
    while i + want.len() <= bytes.len() {
        if find_word_at(bytes, i, word).is_some() {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// If `word` starts at `at` on identifier boundaries, return where it ends.
fn find_word_at(bytes: &[u8], at: usize, word: &str) -> Option<usize> {
    let want = word.as_bytes();
    if at + want.len() > bytes.len() || &bytes[at..at + want.len()] != want {
        return None;
    }
    if at > 0 && is_ident_byte(bytes[at - 1]) {
        return None;
    }
    let end = at + want.len();
    if bytes.get(end).is_some_and(|c| is_ident_byte(*c)) {
        return None;
    }
    Some(end)
}

/// The types that own the parameter, and the methods each may expose. Growing a
/// list is a deliberate edit; a new method on one of these types with no entry
/// here is a finding.
pub const PARAM_API: &[(&str, &[&str])] = &[
    ("SlotArm", &["armed", "empty", "enter", "same_residency"]),
    ("ParamArm", &["armed", "enter", "new"]),
    ("ParamLoad", &[]),
];

/// The module that owns them.
pub const PARAM_MODULE: &str = "param";

/// One way the parameter's own types can outgrow the evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiFinding {
    /// A method the pinned surface does not carry.
    MethodOutsideThePinnedSurface {
        /// The type.
        type_name: &'static str,
        /// The method.
        method: String,
    },
    /// A pinned method is gone, which means the surface — and this list — moved
    /// without anyone saying so.
    PinnedMethodMissing {
        /// The type.
        type_name: &'static str,
        /// The method.
        method: &'static str,
    },
}

/// Compare the parameter types' method surface with [`PARAM_API`].
///
/// This is the leg that answers "can a later batch add a decay or clear step to the
/// type that holds the parameter without editing a pin?": no. It is about the
/// pinned types only — see [`decay_vocabulary_findings`] for the one step wider.
pub fn param_api_findings(snapshot: &[SourceFile]) -> Vec<ApiFinding> {
    let mut findings = Vec::new();
    let Some((_, src)) = snapshot.iter().find(|(module, _)| *module == PARAM_MODULE) else {
        return vec![ApiFinding::PinnedMethodMissing {
            type_name: PARAM_MODULE,
            method: "<module>",
        }];
    };
    for (type_name, pinned) in PARAM_API {
        let declared = impl_method_names(src, type_name);
        let names: Vec<&str> = declared.iter().map(|m| m.name.as_str()).collect();
        for method in pinned.iter() {
            if !names.contains(method) {
                findings.push(ApiFinding::PinnedMethodMissing { type_name, method });
            }
        }
        for method in &declared {
            if !pinned.contains(&method.name.as_str()) {
                findings.push(ApiFinding::MethodOutsideThePinnedSurface {
                    type_name,
                    method: method.name.clone(),
                });
            }
        }
    }
    findings
}

/// Method names that would mean a decay/clear mechanism. The crate has no evidence
/// for such a mechanism (rows L-5/L-6/L-7), so it must not have a method for one.
pub const DECAY_VOCABULARY: &[&str] = &[
    "decay",
    "halve",
    "halving",
    "attenuate",
    "dampen",
    "fade",
    "shrink",
    "decrement_d",
    "clear_dist",
    "clear_distance",
];

/// One use of the decay vocabulary in code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecayFinding {
    /// A module names something after a mechanism the register says is unmodelled.
    DecayVocabularyInCode {
        /// Which module.
        module: String,
        /// Which word.
        word: &'static str,
        /// The identifier that carries it, so a report says what to go and look at.
        identifier: String,
    },
}

/// Identifiers in the audit module that are allowed to carry a decay word: the
/// census's own vocabulary list, finding type, variant and entry point. Pinned
/// item by item rather than by module, so the module that hosts the census stays
/// scanned — a `fn halve_distance` added here still fires.
pub const DECAY_CENSUS_OWN_ITEMS: &[&str] = &[
    "DECAY_CENSUS_OWN_ITEMS",
    "DECAY_VOCABULARY",
    "DecayFinding",
    "DecayVocabularyInCode",
    "decay_vocabulary_findings",
];

/// Split one identifier into the words it is built from, lower-cased: `snake_case`
/// segments and `camelCase` / `CamelCase` humps.
///
/// The decay census needs this because an exact-identifier match is evadable by
/// naming: `dampen` is caught, `dampen_slot` is not, and the second spelling is the
/// one a batch adding a decay step would most likely pick. Every word boundary a
/// Rust identifier can carry is a place the exact match would miss, so the words
/// themselves are compared.
fn identifier_words(ident: &str) -> Vec<String> {
    let mut words = Vec::new();
    for chunk in ident.split('_') {
        if chunk.is_empty() {
            continue;
        }
        let bytes = chunk.as_bytes();
        let mut start = 0usize;
        for i in 1..bytes.len() {
            let boundary = (bytes[i].is_ascii_uppercase() && !bytes[i - 1].is_ascii_uppercase())
                || (!bytes[i].is_ascii_alphanumeric() && bytes[i - 1].is_ascii_alphanumeric());
            if boundary {
                words.push(chunk[start..i].to_ascii_lowercase());
                start = i;
            }
        }
        words.push(chunk[start..].to_ascii_lowercase());
    }
    words.retain(|w| !w.is_empty() && w != "ident");
    words
}

/// The identifiers in one module's **code** whose component words include `word`.
///
/// Comments and string literals are stripped first, so the register is free to
/// discuss halving in prose. Matches whole identifiers too (`halve`), and matches
/// across a boundary the exact-identifier scan would miss (`halve_d`,
/// `dampen_slot`, `clearDistance`).
///
/// Two spellings are compared, because the vocabulary holds both single words and
/// underscored phrases: a word of the identifier equal to the whole entry
/// (`halve_d` → word `halve`), or the two equal once separators are dropped
/// (`clearDist` matches the entry `clear_dist`, `clearDistance` matches
/// `clear_distance`).
pub fn vocabulary_identifier_hits(src: &str, word: &str) -> Vec<String> {
    let code = strip_comments_and_literals(src);
    let lower = word.to_ascii_lowercase();
    let joined: String = lower.chars().filter(|c| *c != '_').collect();
    let mut hits: Vec<String> = Vec::new();
    let bytes = code.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if !(c == b'_' || c.is_ascii_alphabetic()) {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && is_ident_byte(bytes[i]) {
            i += 1;
        }
        let ident = &code[start..i];
        if DECAY_CENSUS_OWN_ITEMS.contains(&ident) {
            continue;
        }
        let ident_joined: String = ident
            .chars()
            .filter(|c| *c != '_')
            .collect::<String>()
            .to_ascii_lowercase();
        let names_it = identifier_words(ident).contains(&lower)
            || (!ident_joined.is_empty() && ident_joined == joined);
        if names_it && !hits.iter().any(|h| h == ident) {
            hits.push(ident.to_string());
        }
    }
    hits.sort();
    hits
}

/// Deny the crate's **code** a method, field or constant named after the decay or
/// clear machinery rows L-5/L-6/L-7 leave open.
///
/// Comments and literals are stripped, so the register may discuss halving in
/// prose while no code may name a function after it. The match is per **word**
/// inside an identifier, not per whole identifier: `halve` and `halve_d` and
/// `dampen_slot` all fire, because an exact-identifier census is evadable by
/// adding a suffix, which is what a batch adding such a step would do.
/// [`DECAY_CENSUS_OWN_ITEMS`] lists the census's own vocabulary items, which are
/// allowed to carry the word.
///
/// This leg catches the obvious edit one step outside [`param_api_findings`]; it is
/// a name census, so a batch that invents a mechanism and calls it something else
/// is caught by the register row it has to edit, not by this scan.
pub fn decay_vocabulary_findings(snapshot: &[SourceFile], lib_src: &str) -> Vec<DecayFinding> {
    let declared = declared_modules(lib_src);
    let mut findings = Vec::new();
    for (module, src) in snapshot {
        if !declared.iter().any(|name| name == module) {
            continue;
        }
        for word in DECAY_VOCABULARY {
            for identifier in vocabulary_identifier_hits(src, word) {
                findings.push(DecayFinding::DecayVocabularyInCode {
                    module: (*module).to_string(),
                    word,
                    identifier,
                });
            }
        }
    }
    findings
}

/// The clock vocabulary R-PARAM-1 must stay free of: the rule is stated on
/// transitions precisely because no per-frame law was ever read.
pub const CLOCK_VOCABULARY: &[&str] = &["frame", "tick", "beat", "vblank", "cycle", "lap", "clock"];

/// One clock word found in the parameter module's code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClockFinding {
    /// `param` grew a clock.
    ClockWordInParameterModule {
        /// The word.
        word: &'static str,
        /// How many times.
        times: usize,
    },
}

/// Does `param` still hold no clock?
///
/// This is the executable form of the module's own claim ("the rule is stated on
/// transitions, so the module holds no clock"). It proves that the module does not
/// name a frame/tick/beat anywhere in its code; it does not prove the rule is
/// right, and it says nothing about other modules — `Game::tick` has a clock
/// because it is the video-frame boundary, and that is a different question.
pub fn param_clock_findings(snapshot: &[SourceFile]) -> Vec<ClockFinding> {
    let mut findings = Vec::new();
    let Some((_, src)) = snapshot.iter().find(|(module, _)| *module == PARAM_MODULE) else {
        return findings;
    };
    for word in CLOCK_VOCABULARY {
        let times = identifier_count(src, word);
        if times > 0 {
            findings.push(ClockFinding::ClockWordInParameterModule { word, times });
        }
    }
    findings
}

/// One frame-end transition of the parameter that a write-layer reading already
/// explains, plus how many frames of the golden's window it is seen in.
///
/// The frame-end channel of `$0316,x` samples a *value*, so it sees value changes
/// and never writes: of the halving tail's 721 executions in the window it shows
/// the 60 that changed something and hides the 661 that did not (row L-6). The
/// 12-writes/5-changes gap in [`PARAM_LOAD_SITES_BAND0`] is the *same shape* on a
/// different byte — the arm byte — and is quoted here only as the shape, never as
/// a distance reading (P5c29 correction). The four rows below are
/// the transitions whose writer the forensic line names, so a Rust reader that
/// re-measures them is comparing two instruments over the same band — and, just as
/// importantly, is shown the gap between them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FrameEndTransition {
    /// Value held on the previous frame.
    pub from: u8,
    /// Value held on this frame.
    pub to: u8,
    /// Frame-end transitions of this shape in the window, all slots together.
    pub frames: usize,
    /// Which row's write-layer reading this is the frame-end shadow of.
    pub shadow_of: &'static str,
}

/// The named transitions, pinned from P5b8 §2 and P5b13 §4 on band 0.
pub const PARAM_FRAME_END_TRANSITIONS: &[FrameEndTransition] = &[
    FrameEndTransition {
        from: 2,
        to: 1,
        frames: 32,
        shadow_of: "L-6 — the halving tail's 2→1 writes (P5b13 §4 h0: 2→1 ×32 in the window)",
    },
    FrameEndTransition {
        from: 1,
        to: 0,
        frames: 28,
        shadow_of: "L-6 — the halving tail's 1→0 writes (P5b13 §4 h0: 1→0 ×28 in the window)",
    },
    FrameEndTransition {
        from: 2,
        to: 5,
        frames: 10,
        shadow_of: "L-4 — the timer preset's 2→5 writes (P5b8 §2 02→05 ×10, P5b13 §4 h2)",
    },
    FrameEndTransition {
        from: 5,
        to: 2,
        frames: 10,
        shadow_of: "L-4 — the main load site writing the preset back (P5b8 §2 05→02 ×10)",
    },
];

/// One way the frame-end view of the parameter stops matching the pinned readings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameEndFinding {
    /// A pinned shape occurs, but a different number of times.
    PinnedTransitionCountDiffers {
        /// Previous value.
        from: u8,
        /// New value.
        to: u8,
        /// Pinned count.
        expected: usize,
        /// Measured count.
        found: usize,
    },
    /// A pinned shape does not occur at all.
    PinnedTransitionAbsent {
        /// Previous value.
        from: u8,
        /// New value.
        to: u8,
        /// Pinned count, which the golden cannot supply.
        expected: usize,
    },
}

/// Compare measured frame-end transitions with a pinned table.
///
/// The comparison is one-way on purpose: the golden holds other transitions too
/// (`0→2`, `2→0`, …), and a transition missing from the *pin table* is not a
/// finding. What is checked is that every named writer's frame-end shadow is still
/// there with the same count — which is what breaks if a golden is re-recorded, a
/// window changes, or a later batch quietly redefines which band is being read.
/// It proves the two instruments still agree on these four shapes. It does **not**
/// prove a transition was written by the handler named in [`FrameEndTransition::shadow_of`]:
/// shape does not identify an author — `4→2` is also a halving shape and is a
/// *load* (P5b13 §4 h26), which is why it is not pinned here.
pub fn frame_end_transition_findings(
    measured: &[(u8, u8, usize)],
    pinned: &[FrameEndTransition],
) -> Vec<FrameEndFinding> {
    let mut findings = Vec::new();
    for want in pinned {
        match measured
            .iter()
            .find(|(from, to, _)| *from == want.from && *to == want.to)
        {
            None => findings.push(FrameEndFinding::PinnedTransitionAbsent {
                from: want.from,
                to: want.to,
                expected: want.frames,
            }),
            Some((_, _, found)) if *found != want.frames => {
                findings.push(FrameEndFinding::PinnedTransitionCountDiffers {
                    from: want.from,
                    to: want.to,
                    expected: want.frames,
                    found: *found,
                })
            }
            Some(_) => {}
        }
    }
    findings
}

// --- P5c25: the routing-index channels, measured rather than assumed ---------
//
// The forensic line's P5b66 delivery offered the frame-end routing-index byte
// (`rt`) as a stand-in for the value the dispatch site saw, on the strength of a
// real measurement: over its four bands, 24,397 dispatch records show `gap == 0`
// between the routine's *first* read of the byte and the read that decides the
// route, and `raw == raw7` always. That measurement is sound; what it cannot
// carry is its scope. Its two points are the two loads **inside one routine**,
// seven bytes apart — not the frame boundary. Between the deciding read and the
// end of the frame the program keeps writing the byte, and the golden this crate
// already reads shows how often:
//
// * 2,361 dispatch reads from f3227 to the end of the tape — the same cut the
//   `rd`/`rw` channels were recorded for, and numerically identical to the
//   f3227..5599 window other batches quote, because the four event keys carry
//   nothing after f5599;
// * 324 of them differ from the frame-end byte of the same slot, and 94 of those
//   differ in the **low seven bits** — the frame ends naming a different handler
//   than the one that was dispatched;
// * of the 324, 227 are "bit 7 set after the read" (the load block's own
//   initialised bit), 92 are "bit 7 gone at the frame end", 5 are an identity
//   change with the bit low on both sides. Three of the 92 keep the low seven
//   bits (`81 → 01`), and each of those three is one store of a fresh byte, which
//   is the shape P5b52 §0.2 concluded for **every** observed clearing of that bit
//   — no bit operator, only a store that does not carry it;
// * the gap is not a broken recording. All 324 have a later write of the same
//   slot in the same bucket whose post byte *is* the frame-end byte; and on the
//   324 reads that have any same-bucket counterpart, the read equals the byte at
//   its own instant — the post of the last earlier write, or the pre of the
//   bucket's first write when none precedes it — with **zero** violations. P5b56
//   states that law from 3,354 samples across four bands; this is a second
//   instrument for it running inside this crate, on the window this crate owns.
//
// Conclusion the audit enforces: `rt` is a frame-end projection, not a
// decision-time residency key. That is also why requirements A-5/A-6 stay `None`
// in [`PARAM_REQUIREMENTS`] even though both keys now exist in the file: the
// residency key R-PARAM-1 would need is the byte as the *load block's guard* saw
// it, and the gap measured here is exactly the distance between that and anything
// a frame bucket can hand over.

/// One station of the published routing-index write census.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IndexSiteCount {
    /// The site as the forensic line labels it. A machine address, and a citation
    /// only: nothing in the domain layer reads it.
    pub site: &'static str,
    /// The write form the static layer recovered for that site, e.g. `sta $43,X`.
    /// Carried because the split between the head-slot forms and the `sta $45,X`
    /// alias family is the whole content of the attribution below.
    pub form: &'static str,
    /// Writes observed at that site inside the window.
    pub writes: usize,
}

/// Band 0's routing-index write census as published by the forensic line
/// (`workshop/evidence/p5b66_pin_band0.json → siteRows`), restricted to the
/// published window (from f3227) and to the byte range the channel observes:
/// `rw` covers
/// `$0043..$0049` (P5b54), so the published table's 17 further in-band rows of
/// the `$c7` mirror family are **not** here and their absence from a
/// recomputation is not a finding.
///
/// The crate does not read that JSON — it lives outside the audited golden
/// directories, and consuming it would need a reader, a channel registration and
/// the producer's claim. What belongs here is the citation plus a recomputation
/// of the numbers against the golden, so a re-recorded tape or a re-derived
/// census shows up as a red test rather than as a plausible-looking table.
pub const INDEX_SITE_CENSUS: &[IndexSiteCount] = &[
    IndexSiteCount {
        site: "ph$0a02a",
        form: "sta $43,X",
        writes: 153,
    },
    IndexSiteCount {
        site: "ph$081d7",
        form: "sta $43,X",
        writes: 75,
    },
    IndexSiteCount {
        site: "ph$1322d",
        form: "sta $45,X",
        writes: 28,
    },
    IndexSiteCount {
        site: "ph$09fb3",
        form: "sta $43,X",
        writes: 21,
    },
    IndexSiteCount {
        site: "ph$13139",
        form: "sta $45,X",
        writes: 18,
    },
    IndexSiteCount {
        site: "ph$13217",
        form: "sta $45,X",
        writes: 17,
    },
    IndexSiteCount {
        site: "ph$12a00",
        form: "sta $45,X",
        writes: 14,
    },
    IndexSiteCount {
        site: "ph$0ae63",
        form: "inc $43,X",
        writes: 12,
    },
    IndexSiteCount {
        site: "ph$1300e",
        form: "sta $45,X",
        writes: 12,
    },
    IndexSiteCount {
        site: "ph$1816d",
        form: "sta $43,X",
        writes: 12,
    },
    IndexSiteCount {
        site: "ph$0868d",
        form: "sta $43,X",
        writes: 11,
    },
    IndexSiteCount {
        site: "ph$184af",
        form: "sty $43,X",
        writes: 11,
    },
    IndexSiteCount {
        site: "ph$0af90",
        form: "sta $43,X",
        writes: 9,
    },
    IndexSiteCount {
        site: "ph$087b3",
        form: "sta $43,X",
        writes: 7,
    },
    IndexSiteCount {
        site: "ph$0af24",
        form: "sta $43,X",
        writes: 7,
    },
    IndexSiteCount {
        site: "ph$1038a",
        form: "sta $43,X",
        writes: 7,
    },
    IndexSiteCount {
        site: "ph$13795",
        form: "sta $45,X",
        writes: 7,
    },
    IndexSiteCount {
        site: "ph$08765",
        form: "sta $43,X",
        writes: 6,
    },
    IndexSiteCount {
        site: "ph$08d99",
        form: "sta $43,X",
        writes: 5,
    },
    IndexSiteCount {
        site: "ph$10364",
        form: "sta $43,X",
        writes: 5,
    },
    IndexSiteCount {
        site: "ph$08589",
        form: "sta $43,X",
        writes: 4,
    },
    IndexSiteCount {
        site: "ph$12a4e",
        form: "sta $45,X",
        writes: 4,
    },
    IndexSiteCount {
        site: "ph$13859",
        form: "sta $45,X",
        writes: 4,
    },
    IndexSiteCount {
        site: "ph$086d1",
        form: "sta $43,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$086f4",
        form: "sta $43,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$08717",
        form: "sta $43,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$0873a",
        form: "sta $43,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$0afbb",
        form: "sta $43,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$130b2",
        form: "sta $45,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$1315e",
        form: "sta $45,X",
        writes: 3,
    },
    IndexSiteCount {
        site: "ph$1378e",
        form: "sta $45,X",
        writes: 2,
    },
    IndexSiteCount {
        site: "ph$12f4e",
        form: "sta $45,X",
        writes: 1,
    },
    IndexSiteCount {
        site: "ph$13780",
        form: "sta $45,X",
        writes: 1,
    },
    IndexSiteCount {
        site: "ph$138a3",
        form: "sta $45,X",
        writes: 1,
    },
    IndexSiteCount {
        site: "ph$181ca",
        form: "sta $43,X",
        writes: 1,
    },
];

/// How one bucket's index writes sit around one dispatch read.
///
/// Bucket-local on purpose: the ordinal line is the real order, and a bucket
/// boundary can fall inside a logical tick, so `ReadFirst` here means "no write
/// of this bucket precedes the read", not "the frame wrote nothing before it".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IndexOrder {
    /// The bucket carries no write for that slot at all.
    NoCounterpart,
    /// Every write of that slot in the bucket follows the read.
    ReadFirst,
    /// The bucket carries writes on both sides of the read.
    Split,
    /// Every write of that slot in the bucket precedes the read.
    ReadLast,
}

/// Classify one read against its same-slot bucket writes.
pub fn index_order(
    read: &crate::trace::DispatchRead,
    writes: &[crate::trace::IndexWrite],
) -> IndexOrder {
    let same: Vec<&crate::trace::IndexWrite> =
        writes.iter().filter(|w| w.slot == read.slot).collect();
    if same.is_empty() {
        return IndexOrder::NoCounterpart;
    }
    let before = same.iter().filter(|w| w.ordinal < read.ordinal).count();
    let after = same.len() - before;
    match (before, after) {
        (_, 0) => IndexOrder::ReadLast,
        (0, _) => IndexOrder::ReadFirst,
        _ => IndexOrder::Split,
    }
}

/// What the routing-index channels of one band measure.
///
/// Every field is a count over dispatch reads (or over writes, for the last two),
/// and the test pins each one. A count changing means either the golden changed
/// or this crate's window changed; both are events a human signs off.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct IndexMeasures {
    /// Frame buckets inside the window that the file carries.
    pub buckets: usize,
    /// Dispatch reads inside the window.
    pub reads: usize,
    /// Reads whose slot's frame-end byte equals the byte read.
    pub frame_end_equal: usize,
    /// Reads whose slot's frame-end byte differs from the byte read.
    pub frame_end_mismatch: usize,
    /// Of the mismatches, those whose low seven bits also differ.
    pub frame_end_mismatch_low7: usize,
    /// Mismatches where the read had bit 7 low and the frame end has it set.
    pub edge_set_after_read: usize,
    /// Mismatches where the read had bit 7 set and the frame end does not.
    pub edge_gone_after_read: usize,
    /// Mismatches with bit 7 low on both sides — an identity change only.
    pub identity_change_only: usize,
    /// Reads with at least one same-slot write in the same bucket.
    pub comparable_reads: usize,
    /// Of those, reads that do **not** equal the byte at their own instant.
    pub stale_reads: usize,
    /// Reads with no same-slot write in the bucket.
    pub order_none: usize,
    /// Reads before every same-slot write of the bucket.
    pub order_read_first: usize,
    /// Reads with same-slot writes on both sides in the bucket.
    pub order_split: usize,
    /// Reads after every same-slot write of the bucket.
    pub order_read_last: usize,
    /// Index writes inside the window.
    pub writes: usize,
    /// Distinct sites those writes come from.
    pub write_sites: usize,
    /// Reads taken with bit 7 **low**. This is the size of the population P5b75
    /// §3 needs to show that the chain these reads belong to does not gate on the
    /// bit: a chain that skipped bit-7-low reads would leave this count at zero.
    /// A partition with [`Self::reads`] minus it, so it is pinned, not derived.
    pub reads_bit7_clear: usize,
    /// How many distinct low-seven values appear in this cut under **both** bit-7
    /// values. On the observed chain this is every value the cut holds (20 of 20
    /// whole-tape, 19 of 19 in the window), which is the domain statement that
    /// pairs with P5b75 §2's number for the other chain — and it is only a domain
    /// statement: the bit means something different on the two chains, so the two
    /// counts are not comparable as behaviour.
    pub low7_seen_under_both_bit7: usize,
    /// Distinct low-seven values this cut holds: the denominator that makes
    /// [`Self::low7_seen_under_both_bit7`] a statement about *every* value rather
    /// than a bare count.
    pub low7_distinct: usize,
}

/// The buckets of a band: every frame from `from` on.
fn band_buckets(rows: &[crate::trace::IndexRow], from: u64) -> Vec<&crate::trace::IndexRow> {
    rows.iter().filter(|row| row.frame >= from).collect()
}

/// Measure the routing-index channels over one band.
pub fn index_channel_measures(rows: &[crate::trace::IndexRow], from: u64) -> IndexMeasures {
    let mut out = IndexMeasures::default();
    let mut sites = std::collections::BTreeSet::new();
    // low seven bits -> bit-7 values seen for it in this cut.
    let mut bit7_by_low7: std::collections::BTreeMap<u8, (bool, bool)> =
        std::collections::BTreeMap::new();
    for row in band_buckets(rows, from) {
        out.buckets += 1;
        out.writes += row.writes.len();
        sites.extend(row.writes.iter().map(|w| w.site.clone()));
        for read in &row.reads {
            out.reads += 1;
            let set = read.byte & 0x80 != 0;
            if !set {
                out.reads_bit7_clear += 1;
            }
            let seen = bit7_by_low7
                .entry(read.byte & 0x7f)
                .or_insert((false, false));
            if set {
                seen.1 = true;
            } else {
                seen.0 = true;
            }
            let end = row.frame_end[usize::from(read.slot)];
            if end == read.byte {
                out.frame_end_equal += 1;
            } else {
                out.frame_end_mismatch += 1;
                if (end & 0x7f) != (read.byte & 0x7f) {
                    out.frame_end_mismatch_low7 += 1;
                }
                match (read.byte & 0x80 != 0, end & 0x80 != 0) {
                    (false, true) => out.edge_set_after_read += 1,
                    (true, false) => out.edge_gone_after_read += 1,
                    (false, false) => out.identity_change_only += 1,
                    (true, true) => {}
                }
            }
            match index_order(read, &row.writes) {
                IndexOrder::NoCounterpart => out.order_none += 1,
                IndexOrder::ReadFirst => out.order_read_first += 1,
                IndexOrder::Split => out.order_split += 1,
                IndexOrder::ReadLast => out.order_read_last += 1,
            }
            let same: Vec<&crate::trace::IndexWrite> =
                row.writes.iter().filter(|w| w.slot == read.slot).collect();
            if !same.is_empty() {
                out.comparable_reads += 1;
                if value_at_read_instant(read, &same) != Some(read.byte) {
                    out.stale_reads += 1;
                }
            }
        }
    }
    out.write_sites = sites.len();
    out.low7_distinct = bit7_by_low7.len();
    out.low7_seen_under_both_bit7 = bit7_by_low7
        .values()
        .filter(|(clear, set)| *clear && *set)
        .count();
    out
}

/// The byte the read should see if it reads the index as late as its own ordinal:
/// the post of the last write before it, else the pre of the bucket's first write.
/// `None` means the bucket has no write for that slot, so nothing is claimed.
fn value_at_read_instant(
    read: &crate::trace::DispatchRead,
    same: &[&crate::trace::IndexWrite],
) -> Option<u8> {
    if same.is_empty() {
        return None;
    }
    let mut sorted = same.to_vec();
    sorted.sort_by_key(|w| w.ordinal);
    let prior = sorted.iter().rev().find(|w| w.ordinal < read.ordinal);
    Some(match prior {
        Some(write) => write.post,
        None => sorted.first()?.prior,
    })
}

/// Writes per site, measured over one band.
pub fn index_site_counts(
    rows: &[crate::trace::IndexRow],
    from: u64,
) -> std::collections::BTreeMap<String, usize> {
    let mut out: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for row in band_buckets(rows, from) {
        for write in &row.writes {
            *out.entry(write.site.clone()).or_default() += 1;
        }
    }
    out
}

/// One way the routing-index channels stop supporting what the table above says.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum IndexFinding {
    /// A frame-end byte differs from the byte that slot's dispatch read, and no
    /// later write of that slot in the bucket produced it: the gap would have no
    /// author, which is the difference between "the frame keeps changing" and
    /// "the recording is incoherent".
    FrameEndMismatchWithoutAuthor {
        /// Frame bucket.
        frame: u64,
        /// Slot.
        slot: u8,
        /// Byte as read.
        read: u8,
        /// Byte at the frame end.
        frame_end: u8,
    },
    /// A later write exists, but its post is not the frame-end byte: something
    /// else moved the byte afterwards and this channel did not see it.
    FrameEndAuthorDisagrees {
        /// Frame bucket.
        frame: u64,
        /// Slot.
        slot: u8,
        /// Byte at the frame end.
        frame_end: u8,
        /// Post byte of the bucket's last write for that slot.
        last_post: u8,
    },
    /// A dispatch read disagrees with the value its own instant should hold.
    /// P5b56's four-band zero-violation reading says this cannot happen.
    DispatchReadStale {
        /// Frame bucket.
        frame: u64,
        /// Slot.
        slot: u8,
        /// Byte as read.
        read: u8,
        /// Byte the write channel says was in force.
        expected: u8,
    },
    /// A bucket with writes on both sides of the read where no later write sets
    /// bit 7: the split shape P5b55 corrected to (write identity → dispatch reads
    /// it → set the bit) would no longer be the shape.
    SplitWithoutLateEdge {
        /// Frame bucket.
        frame: u64,
        /// Slot.
        slot: u8,
    },
    /// The band writes an index at a site the published census does not carry.
    SiteAbsentFromCensus {
        /// The site label found in the golden.
        site: String,
        /// Writes measured there.
        writes: usize,
    },
    /// A site the census carries is absent from the band, so the attribution
    /// below no longer covers what was measured.
    CensusSiteAbsentFromBand {
        /// The site label from the census.
        site: &'static str,
        /// Writes the census publishes.
        writes: usize,
    },
    /// A site appears on both sides with different counts.
    SiteWriteCountDiffers {
        /// The site.
        site: &'static str,
        /// Count the census publishes.
        published: usize,
        /// Count measured in the band.
        measured: usize,
    },
}

/// Check one band against the two laws the forensic line closed: the read holds
/// the byte in force at its own instant, and every frame-end difference has an
/// author in the write channel.
///
/// The census is checked by [`index_census_findings`], kept apart so a planted
/// mutation fires exactly one class instead of lighting up both halves at once.
///
/// Empty means the laws hold — and nothing more. An empty list is also what a
/// band with no reads produces, so the tests that call this floor the sample
/// counts themselves before trusting the silence.
pub fn index_channel_findings(rows: &[crate::trace::IndexRow], from: u64) -> Vec<IndexFinding> {
    let mut findings = Vec::new();
    for row in band_buckets(rows, from) {
        for read in &row.reads {
            let end = row.frame_end[usize::from(read.slot)];
            let same: Vec<&crate::trace::IndexWrite> =
                row.writes.iter().filter(|w| w.slot == read.slot).collect();
            if end != read.byte {
                let later: Vec<&&crate::trace::IndexWrite> =
                    same.iter().filter(|w| w.ordinal > read.ordinal).collect();
                match later.last() {
                    None => findings.push(IndexFinding::FrameEndMismatchWithoutAuthor {
                        frame: row.frame,
                        slot: read.slot,
                        read: read.byte,
                        frame_end: end,
                    }),
                    Some(last) if last.post != end => {
                        findings.push(IndexFinding::FrameEndAuthorDisagrees {
                            frame: row.frame,
                            slot: read.slot,
                            frame_end: end,
                            last_post: last.post,
                        })
                    }
                    Some(_) => {}
                }
            }
            if let Some(expected) = value_at_read_instant(read, &same) {
                if expected != read.byte {
                    findings.push(IndexFinding::DispatchReadStale {
                        frame: row.frame,
                        slot: read.slot,
                        read: read.byte,
                        expected,
                    });
                }
            }
            if index_order(read, &row.writes) == IndexOrder::Split {
                let sets_edge = same
                    .iter()
                    .any(|w| w.ordinal > read.ordinal && w.prior & 0x80 == 0 && w.post & 0x80 != 0);
                if !sets_edge {
                    findings.push(IndexFinding::SplitWithoutLateEdge {
                        frame: row.frame,
                        slot: read.slot,
                    });
                }
            }
        }
    }
    findings
}

/// Check one band's routing-index write census against a published table.
///
/// Three classes, no more and no less: a site the table does not carry (new
/// sampling joining the attribution unnoticed), a site whose count moved (a
/// re-recorded tape or a re-derived census), and a site the table names that the
/// band no longer shows (the attribution no longer covers what was measured).
/// Agreement here means the two instruments count the same 476 writes; it says
/// nothing about which handler each write installed.
pub fn index_census_findings(
    rows: &[crate::trace::IndexRow],
    from: u64,
    census: &[IndexSiteCount],
) -> Vec<IndexFinding> {
    let measured = index_site_counts(rows, from);
    let mut findings = Vec::new();
    for (site, count) in &measured {
        match census.iter().find(|row| row.site == site) {
            None => findings.push(IndexFinding::SiteAbsentFromCensus {
                site: site.clone(),
                writes: *count,
            }),
            Some(published) if published.writes != *count => {
                findings.push(IndexFinding::SiteWriteCountDiffers {
                    site: published.site,
                    published: published.writes,
                    measured: *count,
                })
            }
            Some(_) => {}
        }
    }
    for published in census {
        if !measured.contains_key(published.site) {
            findings.push(IndexFinding::CensusSiteAbsentFromBand {
                site: published.site,
                writes: published.writes,
            });
        }
    }
    findings
}

// ---------------------------------------------------------------------------
// P5c26 — who changes the routing identity, and when a change takes effect.
// ---------------------------------------------------------------------------
//
// The forensic line's P5b67 published two readings about the write stream this
// crate already reads for P5c25, and both of them bite the domain side:
//
// * **the write count is not an identity count.** On band 0's whole tape 2,301 of
//   4,867 writes (47.3%) belong to the `lda $43,X → ora #$80 / and #$7f → sta $43,X`
//   family, which the line proved over all 256 inputs to preserve the low seven
//   bits: it contributes **zero** of the 2,379 identity changes. So the question
//   this block answers is whether anything here counts a bit-7 action as a handler
//   change — and the answer is a measured zero, in both senses: the numbers
//   ([`INDEX_SITE_IDENTITY`]) and the structure
//   ([`raw_index_consumer_findings`], the raw byte reaches no domain module). That
//   is P5c23's "no shared slot" audit seen from the other side: there is not even a
//   slot.
// * **a load is not an effect, and an effect is not bounded.** Of the 227
//   identity-carrying loads in this window, 225 are read back by that slot's next
//   dispatch within three frames, one after 402, and one never at all (a load at the
//   end of the record). In-band the line counts 32 loads beyond three frames and 11
//   never read. Nothing here may therefore assume "a load takes effect this frame or
//   the next" — and, per [`RAW_INDEX_CONSUMER_MODULES`], nothing can: the timing
//   lives only in the audit layer. The readings are registered as open rows in
//   [`INDEX_LOAD_ROWS`] rather than quietly implemented.
//
// Two calibre rules govern every number below, because both caused a real
// disagreement during this batch:
//
// 1. **window vs band.** The crate measures the window (f≥3227); P5b67 publishes
//    both a band total and a window column, and its `siteRows[].edges` column is the
//    **band** count. Three sites (ph$09fb3 22/21, ph$12a00 16/14, ph$1816d 13/12)
//    read differently under the two cuts. Quote the cut with the number.
// 2. **which station gives a dispatch its frame.** P5b67 takes a route's frame at
//    the scan's first station, the golden's `rd` token is emitted at the decision
//   station, and P5b50 proved a frame boundary can sit inside one logical tick — so
//    only this crate's latency can come out one frame longer.
//    [`INDEX_LOAD_LATENCY_WINDOW`] vs [`INDEX_LOAD_LATENCY_FORENSIC`] differ by
//    exactly one sample between bucket 1 and bucket 2, localised to the `$02→$01`
//    edge (candidates f3506 slot 3 and f3602 slot 2, both `ph$13217`, whose next
//    same-slot dispatch read is recorded in a bucket that holds none for that slot).
//    Registered as an open item in the contract, not smoothed over: the closure is a
//    decision-time frame attribution from the forensic side, not a wider bucket.
// 3. **silence in a channel is not absence of the event.** Every number here counts
//    *recorded* tokens. P5b68 §1c found a mechanical way for a real event to be absent
//    from a channel — an idiom entry hook that does not arm under the compiled
//    interpreter, 76 of 1,385 roster stations — which is why a dead load below is a
//    load whose slot has **no later dispatch read recorded in this channel**, never
//    proof the slot stopped dispatching. The wording of every item below follows that.

/// One site's share of the identity changes of the window.
///
/// "Identity change" is a definition, not a claim about the game: the write's low
/// seven bits differ before and after. Low seven bits are what the dispatch uses to
/// pick a handler (P5b57/P5b66: the table offset is `2×($43,x&$7f)`), so this is the
/// finest statement the channel supports about "the handler changed" — and it
/// deliberately says nothing about bit 7, which the same line showed is a different
/// role of the same byte (P5b65 §⑦, P5c23).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IndexSiteIdentity {
    /// The site label, a citation only — see [`IndexSiteCount::site`].
    pub site: &'static str,
    /// Writes at that site inside the window whose low seven bits differ before and
    /// after. Zero for a site that only ever moves bit 7.
    pub identity_changes: usize,
}

/// Band 0's window, site by site: which writes actually install a handler, against
/// the write counts in [`INDEX_SITE_CENSUS`].
///
/// The two tables must cover the same sites — [`index_identity_census_findings`]
/// plus the set-equality test keep them from drifting apart. The column sums to 227,
/// which is the forensic line's `p5b67_pin_band0.json → edges.events` under a window
/// cut, and its `low7stable: true` set is exactly the three zero rows below.
pub const INDEX_SITE_IDENTITY: &[IndexSiteIdentity] = &[
    IndexSiteIdentity {
        site: "ph$0a02a",
        identity_changes: 0,
    },
    IndexSiteIdentity {
        site: "ph$081d7",
        identity_changes: 0,
    },
    IndexSiteIdentity {
        site: "ph$1322d",
        identity_changes: 28,
    },
    IndexSiteIdentity {
        site: "ph$09fb3",
        identity_changes: 21,
    },
    IndexSiteIdentity {
        site: "ph$13139",
        identity_changes: 18,
    },
    IndexSiteIdentity {
        site: "ph$13217",
        identity_changes: 17,
    },
    IndexSiteIdentity {
        site: "ph$12a00",
        identity_changes: 14,
    },
    IndexSiteIdentity {
        site: "ph$0ae63",
        identity_changes: 6,
    },
    IndexSiteIdentity {
        site: "ph$1300e",
        identity_changes: 5,
    },
    IndexSiteIdentity {
        site: "ph$1816d",
        identity_changes: 12,
    },
    IndexSiteIdentity {
        site: "ph$0868d",
        identity_changes: 11,
    },
    IndexSiteIdentity {
        site: "ph$184af",
        identity_changes: 11,
    },
    IndexSiteIdentity {
        site: "ph$0af90",
        identity_changes: 9,
    },
    IndexSiteIdentity {
        site: "ph$087b3",
        identity_changes: 7,
    },
    IndexSiteIdentity {
        site: "ph$0af24",
        identity_changes: 7,
    },
    IndexSiteIdentity {
        site: "ph$1038a",
        identity_changes: 7,
    },
    IndexSiteIdentity {
        site: "ph$13795",
        identity_changes: 7,
    },
    IndexSiteIdentity {
        site: "ph$08765",
        identity_changes: 6,
    },
    IndexSiteIdentity {
        site: "ph$08d99",
        identity_changes: 0,
    },
    IndexSiteIdentity {
        site: "ph$10364",
        identity_changes: 5,
    },
    IndexSiteIdentity {
        site: "ph$08589",
        identity_changes: 4,
    },
    IndexSiteIdentity {
        site: "ph$12a4e",
        identity_changes: 1,
    },
    IndexSiteIdentity {
        site: "ph$13859",
        identity_changes: 4,
    },
    IndexSiteIdentity {
        site: "ph$086d1",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$086f4",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$08717",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$0873a",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$0afbb",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$130b2",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$1315e",
        identity_changes: 3,
    },
    IndexSiteIdentity {
        site: "ph$1378e",
        identity_changes: 2,
    },
    IndexSiteIdentity {
        site: "ph$12f4e",
        identity_changes: 1,
    },
    IndexSiteIdentity {
        site: "ph$13780",
        identity_changes: 1,
    },
    IndexSiteIdentity {
        site: "ph$138a3",
        identity_changes: 1,
    },
    IndexSiteIdentity {
        site: "ph$181ca",
        identity_changes: 1,
    },
];

/// The sites that write this byte and never change its low seven bits.
///
/// Two of them are the set sites the forensic line singles out (P5b58 §③: they set
/// bit 7 and never change handler), the third shows up only under the window cut.
/// Nothing here concludes *why* they write or what bit 7 means: P5c23 registered two
/// different bit-7 families in this game and refused to merge them, and this list
/// concerns one byte of one of them.
pub const IDENTITY_NEUTRAL_INDEX_SITES: &[&str] = &["ph$081d7", "ph$08d99", "ph$0a02a"];

/// Does a write install a different handler? See
/// [`IndexSiteIdentity::identity_changes`].
///
/// This also separates an RMW read-back from a load without consulting the site's
/// form: `inc $43,X` leaves two bus writes per execution and the first is equal, so
/// it is not identity-carrying (the site's 12 writes / 6 changes are exactly that
/// pairing).
pub fn carries_identity(write: &crate::trace::IndexWrite) -> bool {
    (write.prior & 0x7f) != (write.post & 0x7f)
}

/// One identity-carrying load and what became of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LoadPair {
    /// Bucket of the load.
    pub frame: u64,
    /// Slot whose index was written.
    pub slot: u8,
    /// Site label of the load.
    pub site: String,
    /// Byte written.
    pub post: u8,
    /// Position on the shared `@n` line.
    pub ordinal: u64,
    /// That dispatch's bucket and the handler it read (low seven bits), `None` when
    /// the channel records no later dispatch read of that slot — silence of the
    /// channel, not proof the slot stopped dispatching (calibre rule 3 above).
    pub read: Option<(u64, u8)>,
    /// Frame buckets between the load and the dispatch that read it, `None` when
    /// that dispatch sits in an earlier bucket (see
    /// [`IndexLoadMeasures::backwards_pairs`]).
    pub latency: Option<u64>,
    /// How the read relates to this load.
    pub outcome: LoadOutcome,
}

/// What one slot's next dispatch did with a load.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoadOutcome {
    /// No later dispatch read of that slot is recorded in the channel for the rest of
    /// the band: a dead load. Channel silence, not absence of dispatching.
    NeverRead,
    /// The read shows this load's identity.
    Observed,
    /// The read shows something else, and a same-slot write in between produced it:
    /// the load was superseded, not ignored.
    Superseded,
    /// The read shows an identity neither this load nor any write the channel shows
    /// in between produced.
    Unexplained,
}

/// Pair every identity-carrying load of a band with that slot's next dispatch read,
/// on the `@n` line.
///
/// Pairing is deliberately **not** bucket-local: 22 kernel calls per band sit in a
/// bucket holding no dispatch read for their slot because a frame boundary cut the
/// tick (P5b55 §4, P5b50 §4), so a bucket-local search would invent misses. One
/// shared pairing serves both [`index_load_measures`] and [`index_load_findings`], so
/// the count and the law cannot drift apart.
pub fn load_pairs(rows: &[crate::trace::IndexRow], from: u64) -> Vec<LoadPair> {
    let buckets = band_buckets(rows, from);
    let mut reads_by_slot: std::collections::BTreeMap<u8, Vec<(u64, &crate::trace::DispatchRead)>> =
        std::collections::BTreeMap::new();
    let mut writes_by_slot: std::collections::BTreeMap<u8, Vec<(u64, &crate::trace::IndexWrite)>> =
        std::collections::BTreeMap::new();
    for row in &buckets {
        for read in &row.reads {
            reads_by_slot
                .entry(read.slot)
                .or_default()
                .push((row.frame, read));
        }
        for write in &row.writes {
            writes_by_slot
                .entry(write.slot)
                .or_default()
                .push((row.frame, write));
        }
    }
    let empty: Vec<(u64, &crate::trace::DispatchRead)> = Vec::new();
    let mut out = Vec::new();
    for (slot, writes) in &writes_by_slot {
        let reads = reads_by_slot.get(slot).unwrap_or(&empty);
        for (frame, write) in writes {
            if !carries_identity(write) {
                continue;
            }
            let next = reads.iter().find(|(_, read)| read.ordinal > write.ordinal);
            let Some((read_frame, next)) = next else {
                out.push(LoadPair {
                    frame: *frame,
                    slot: *slot,
                    site: write.site.clone(),
                    post: write.post,
                    ordinal: write.ordinal,
                    read: None,
                    latency: None,
                    outcome: LoadOutcome::NeverRead,
                });
                continue;
            };
            let between = writes
                .iter()
                .any(|(_, other)| other.ordinal > write.ordinal && other.ordinal < next.ordinal);
            let outcome = if (next.byte & 0x7f) == (write.post & 0x7f) {
                LoadOutcome::Observed
            } else if between {
                LoadOutcome::Superseded
            } else {
                LoadOutcome::Unexplained
            };
            out.push(LoadPair {
                frame: *frame,
                slot: *slot,
                site: write.site.clone(),
                post: write.post,
                ordinal: write.ordinal,
                read: Some((*read_frame, next.byte & 0x7f)),
                latency: (*read_frame >= *frame).then(|| *read_frame - *frame),
                outcome,
            });
        }
    }
    out
}

/// What one band's loads do: how many there are, how long a slot waited before
/// one was read, and how many no later dispatch read in the channel shows.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct IndexLoadMeasures {
    /// Every window write, identity-carrying or not.
    pub writes: usize,
    /// Writes whose low seven bits changed.
    pub identity_loads: usize,
    /// [`Self::writes`] minus [`Self::identity_loads`].
    pub neutral_writes: usize,
    /// Writes at the sites of [`IDENTITY_NEUTRAL_INDEX_SITES`].
    pub neutral_site_writes: usize,
    /// Identity changes at those sites: pinned at zero, and the point of the block.
    pub identity_at_neutral_sites: usize,
    /// Loads whose slot has no later dispatch read at all.
    pub dead_loads: Vec<DeadLoad>,
    /// Loads with a later dispatch read of that slot, keyed by frame buckets
    /// between load and read.
    pub latency: std::collections::BTreeMap<u64, usize>,
    /// Paired loads the next read shows as installed.
    pub effects_observed: usize,
    /// Paired loads the next read does not show, with a visible superseding write.
    pub effects_superseded: usize,
    /// Paired loads the next read does not show with any visible cause. Pinned at
    /// zero; see [`IdentityFinding::LoadEffectUnexplained`].
    pub effects_unexplained: usize,
    /// Paired loads whose read sits in an **earlier** bucket than the load: the
    /// ordinal line and the bucket order disagree, which would silently inflate
    /// bucket 0 of [`Self::latency`]. Pinned at zero.
    pub backwards_pairs: usize,
}

/// One load that no later dispatch read of its slot in the channel shows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DeadLoad {
    /// Bucket of the load.
    pub frame: u64,
    /// Slot whose index was written.
    pub slot: u8,
    /// Site label of the write.
    pub site: String,
    /// Byte written.
    pub post: u8,
    /// Position on the shared `@n` line.
    pub ordinal: u64,
}

/// Measure loads and their effect delay over one band.
pub fn index_load_measures(rows: &[crate::trace::IndexRow], from: u64) -> IndexLoadMeasures {
    let mut out = IndexLoadMeasures::default();
    for row in band_buckets(rows, from) {
        out.writes += row.writes.len();
        for write in &row.writes {
            if IDENTITY_NEUTRAL_INDEX_SITES
                .iter()
                .any(|site| *site == write.site)
            {
                out.neutral_site_writes += 1;
                if carries_identity(write) {
                    out.identity_at_neutral_sites += 1;
                }
            }
        }
    }
    for pair in load_pairs(rows, from) {
        match pair.outcome {
            LoadOutcome::NeverRead => out.dead_loads.push(DeadLoad {
                frame: pair.frame,
                slot: pair.slot,
                site: pair.site,
                post: pair.post,
                ordinal: pair.ordinal,
            }),
            LoadOutcome::Observed => out.effects_observed += 1,
            LoadOutcome::Superseded => out.effects_superseded += 1,
            LoadOutcome::Unexplained => out.effects_unexplained += 1,
        }
        match pair.latency {
            Some(bucket) => *out.latency.entry(bucket).or_default() += 1,
            None if !matches!(pair.outcome, LoadOutcome::NeverRead) => {
                out.backwards_pairs += 1;
            }
            None => {}
        }
    }
    out.identity_loads = out.effects_observed
        + out.effects_superseded
        + out.effects_unexplained
        + out.dead_loads.len();
    out.neutral_writes = out.writes - out.identity_loads;
    out
}

/// The window's load→effect delay as this crate measures it, with the decision
/// station's frame attribution.
pub const INDEX_LOAD_LATENCY_WINDOW: &[(u64, usize)] =
    &[(0, 11), (1, 149), (2, 61), (3, 4), (402, 1)];

/// The same window as P5b67 publishes it (`p5b67_pin_band0.json → latency`).
///
/// **A citation, not a measurement** — this crate does not read that JSON. It sits
/// here so the disagreement between the two instruments is a checked fact rather
/// than a footnote: same 227 loads, same dead load, same 225 loads landing within
/// three buckets, same 402-bucket outlier, exactly one sample one bucket apart
/// ([`latency_distance`]).
pub const INDEX_LOAD_LATENCY_FORENSIC: &[(u64, usize)] =
    &[(0, 11), (1, 150), (2, 60), (3, 4), (402, 1)];

/// Sum of absolute per-bucket differences between a measured histogram and a cited
/// one: 0 means the two instruments agree sample for sample, 2 means exactly one
/// sample moved between buckets.
pub fn latency_distance(
    measured: &std::collections::BTreeMap<u64, usize>,
    cited: &[(u64, usize)],
) -> usize {
    let mut keys: std::collections::BTreeSet<u64> = measured.keys().copied().collect();
    keys.extend(cited.iter().map(|(bucket, _)| *bucket));
    keys.iter()
        .map(|bucket| {
            let a = measured.get(bucket).copied().unwrap_or_default();
            let b = cited
                .iter()
                .find(|(other, _)| other == bucket)
                .map(|(_, count)| *count)
                .unwrap_or_default();
            a.abs_diff(b)
        })
        .sum()
}

/// Sum of a cited histogram.
pub fn latency_total(cited: &[(u64, usize)]) -> usize {
    cited.iter().map(|(_, count)| count).sum()
}

/// Buckets up to and including `limit` in a measured histogram.
pub fn latency_within(measured: &std::collections::BTreeMap<u64, usize>, limit: u64) -> usize {
    measured
        .iter()
        .filter(|(bucket, _)| **bucket <= limit)
        .map(|(_, count)| count)
        .sum()
}

// ===========================================================================
// P5c43 — the slot the dispatch read names is the slot the kernel runs for.
//
// P5b95 measured the machine side of a hop this crate has had to leave implicit:
// the motion kernel at `ph$09e38` opens with `LDY $19`, so "which entity this
// motion event acts on" is an index the machine was handed, not a slot some
// scanner happens to be visiting. Its own evidence is station-level and reaches
// L3 — the last write of `$19` before a kernel entry comes from the dispatch
// station `ph$080ad` or the stack-restore station `ph$1d136`, the dispatch→kernel
// pairing is 715/715 and 1461/1461, and poking `$19` before that `LDY` moves
// where the displacement lands. Not one of those stations has a channel here.
//
// What the v6 golden does carry is **two samples of that one register** at two
// stations: `rd` samples `$19` at the page-6 dispatch site and labels the read
// with the slot it read, and `mev`'s `K` token samples `$19` at the kernel entry
// and labels the event with the slot it read (their `workshop/tools/domain_trace.js`,
// read-only here: `wrap(0x09e38, … m[0x19])` and `hook4(0x080c7, … mm[0x19])`).
// So what [`kernel_slot_handoff`] can decide is strictly **weaker** than their §2:
// does the dispatch read *immediately* before a kernel entry name that entry's
// slot. On band 0's golden — 1623 of 1623 with 0 exceptions, 856 dispatch reads
// with no kernel behind them, and none with two.
//
// ★ The calibre limit, which has to be read before the reading is used:
//  * both slot tags sample the same register at two instants, so a value written
//    and restored **between** them is invisible here. Zero mismatches is a
//    statement about what survived the gap, not proof that nothing wrote `$19`
//    inside it — this module names no writer, which is the whole difference from
//    their station ledger.
//  * the `rd` hook drops `$19 >= 7`, so an index past the seven-slot table would
//    reach this crate as an orphan kernel, never as a wide index. An orphan count
//    of 0 therefore does **not** prove the kernel was never entered with a wide
//    index; it proves the tape's two tags never disagreed and never had nothing to
//    agree with.
//  * what the machine side later added, and the size of it: their P5b125
//    (`0e51ce3`, `workshop/evidence/p5b125_zp19_ledger.md` + `p5b125_b_*.json`)
//    counts **93 / 43 / 45 / 26** distinct writer stations for
//    `$19 / $1A / $1B / $1C` across six bands, the largest ones being machine-layer
//    loop families (`mirror_sort_oam_y`'s `dec $19`, `rot24_left_by_y`'s
//    `asl $19 / rol $1a / rol $1b`). That makes the blind spot above ordinary
//    rather than hypothetical: `$19` is multiplexed zero-page scratch, so a
//    write-and-restore between our two samples is what that cell normally does.
//    Their own entry leg is a **sample**: 400 kernel entries per band, 2400 rows,
//    every one agreeing `$19 == X` at entry — out of the 144,445 entries their own
//    probe counts over the same six windows (1.7%). Read it as "the sampled rows
//    never disagreed", never as a sweep of kernel entries. Registered as a reading
//    with its sha; no field of it reaches a rule, and none reaches `Game::tick`.
// ===========================================================================

/// The dispatch read one kernel call is attributed to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct HandoffRead {
    /// Position in the tape's ordered dispatch reads — the key of
    /// [`KernelSlotHandoff::per_window`], because "one dispatch window" means one
    /// read and everything after it up to the next.
    index: usize,
    /// Its `@n` on the shared ordinal line.
    ordinal: u64,
    /// The slot it names — the `$19` it sampled.
    slot: u8,
    /// Its frame bucket, never an execution instant.
    frame: u64,
}

/// One kernel call plus the last dispatch read strictly before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct HandoffPair {
    /// The call's `@n`.
    ordinal: u64,
    /// Its frame bucket.
    frame: u64,
    /// The slot it names — the `$19` it sampled.
    slot: u8,
    /// The last dispatch read before the call, if the tape has one at all.
    read: Option<HandoffRead>,
}

/// The tape's dispatch reads in `@n` order, plus every kernel call attributed to
/// the read that precedes it.
///
/// One pairing serves [`kernel_slot_handoff`] and [`kernel_slot_handoff_findings`],
/// so a pinned histogram and the law that fires on it cannot drift apart — the same
/// reason [`load_pairs`] exists. The cut is deliberately **whole-tape**: every
/// band-local cut in this crate would turn the three kernel calls that precede
/// [`AXIS_BAND`] into manufactured orphans, because the tape's first dispatch read
/// (ordinal 18, frame 20) is earlier than its first kernel call (ordinal 144, frame
/// 3225) but the cut would drop that read while keeping the calls near the boundary.
fn kernel_handoff(
    kernels: &[FlowKernel],
    rows: &[crate::trace::IndexRow],
) -> (Vec<HandoffRead>, Vec<HandoffPair>) {
    let mut sampled: Vec<(u64, u8, u64)> = rows
        .iter()
        .flat_map(|row| {
            row.reads
                .iter()
                .map(move |read| (read.ordinal, read.slot, row.frame))
        })
        .collect();
    sampled.sort_by_key(|(ordinal, _, _)| *ordinal);
    let reads: Vec<HandoffRead> = sampled
        .into_iter()
        .enumerate()
        .map(|(index, (ordinal, slot, frame))| HandoffRead {
            index,
            ordinal,
            slot,
            frame,
        })
        .collect();
    let ordinals: Vec<u64> = reads.iter().map(|read| read.ordinal).collect();
    let mut calls: Vec<&FlowKernel> = kernels.iter().collect();
    calls.sort_by_key(|kernel| kernel.ordinal);
    let pairs = calls
        .iter()
        .map(|kernel| {
            let index = ordinals.partition_point(|ordinal| *ordinal < kernel.ordinal);
            HandoffPair {
                ordinal: kernel.ordinal,
                frame: kernel.frame,
                slot: kernel.slot,
                read: index.checked_sub(1).map(|i| reads[i]),
            }
        })
        .collect();
    (reads, pairs)
}

/// What the dispatch→kernel handoff of the slot index does over one tape.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct KernelSlotHandoff {
    /// `rd` events on the tape. The same 2,479 band 0's index channel publishes —
    /// this reader does not re-cut it, it re-uses it against a second event key.
    pub reads: usize,
    /// Kernel calls counted. Whole-tape, so 1,623 here and 1,620 inside
    /// [`AXIS_BAND`]; the in-band count is pinned by `tests/param_identity.rs`.
    pub kernels: usize,
    /// Calls with no dispatch read before them at all. Pinned at zero, and see the
    /// calibre limit above for what a zero here cannot say.
    pub orphan_kernels: usize,
    /// Calls whose immediately preceding dispatch read names a **different** slot.
    /// Pinned at zero; that zero is this module's whole point.
    pub slot_mismatch: usize,
    /// Paired calls whose read sits in a different frame bucket than the call — the
    /// frame boundary cutting one logical tick, 22 here and the same 22 that a
    /// bucket-only pairing would report as misses ([`kernel_dispatch_pairing`]).
    pub straddle: usize,
    /// Kernel calls per dispatch read, including the reads with none. A key of 2 or
    /// more is a dispatch window this crate has to explain, which is the same
    /// "one motion solve per action" statement P5b71 measures per handler window —
    /// measured here on the dispatch axis instead.
    pub per_window: BTreeMap<usize, usize>,
    /// Calls per distance in `@n` from their dispatch read. The distance is the
    /// instrument's own interleaving, not a latency: the same `@n` line carries the
    /// `rw` and `we` writes and the `T` transform events between the two tags.
    pub gap: BTreeMap<u64, usize>,
    /// `(slot, reads, calls)` for every slot either tag names, ascending — the
    /// per-slot shape of the same pairing, so a channel that lost a slot reddens
    /// even if the totals happened to survive.
    pub per_slot: Vec<(u8, usize, usize)>,
}

/// Pair and count the handoff. See the block comment above for what the numbers
/// mean, and for the two ways a zero in here is weaker than it looks.
pub fn kernel_slot_handoff(
    kernels: &[FlowKernel],
    rows: &[crate::trace::IndexRow],
) -> KernelSlotHandoff {
    let (reads, pairs) = kernel_handoff(kernels, rows);
    let mut out = KernelSlotHandoff {
        reads: reads.len(),
        kernels: pairs.len(),
        ..KernelSlotHandoff::default()
    };
    let mut per_read = vec![0usize; reads.len()];
    let mut slot_reads: BTreeMap<u8, usize> = BTreeMap::new();
    for read in &reads {
        *slot_reads.entry(read.slot).or_default() += 1;
    }
    let mut slot_calls: BTreeMap<u8, usize> = BTreeMap::new();
    for pair in &pairs {
        *slot_calls.entry(pair.slot).or_default() += 1;
        let Some(read) = pair.read else {
            out.orphan_kernels += 1;
            continue;
        };
        if read.slot != pair.slot {
            out.slot_mismatch += 1;
        }
        if read.frame != pair.frame {
            out.straddle += 1;
        }
        *out.gap.entry(pair.ordinal - read.ordinal).or_default() += 1;
        per_read[read.index] += 1;
    }
    for count in per_read {
        *out.per_window.entry(count).or_default() += 1;
    }
    out.per_slot = slot_reads
        .keys()
        .chain(slot_calls.keys())
        .copied()
        .collect::<BTreeSet<u8>>()
        .into_iter()
        .map(|slot| {
            (
                slot,
                slot_reads.get(&slot).copied().unwrap_or_default(),
                slot_calls.get(&slot).copied().unwrap_or_default(),
            )
        })
        .collect();
    out
}

/// One way the handoff stops holding.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum KernelHandoffFinding {
    /// A kernel entry whose immediately preceding dispatch read names another slot:
    /// the index changed between the two samples, which is the read-side form of
    /// their pairing identity failing.
    SlotNotNamedByTheDispatch {
        /// The call's `@n`.
        kernel_ordinal: u64,
        /// Its frame bucket.
        kernel_frame: u64,
        /// Slot the call names.
        kernel_slot: u8,
        /// `@n` of the dispatch read before it.
        read_ordinal: u64,
        /// Slot that read names.
        read_slot: u8,
    },
    /// A kernel entry with no dispatch read before it on the shared `@n` line. On
    /// band 0's golden this class cannot be reached by reordering the file, because
    /// the tape's first read precedes its first call — the planted fixture below is
    /// what gives this class teeth.
    KernelWithoutPrecedingDispatch {
        /// The call's `@n`.
        ordinal: u64,
        /// Its frame bucket.
        frame: u64,
        /// Slot the call names.
        slot: u8,
    },
    /// One dispatch read with two or more kernel calls attributed to it.
    DispatchWindowWithTwoKernels {
        /// `@n` of that dispatch read.
        read_ordinal: u64,
        /// Slot it names.
        read_slot: u8,
        /// Calls in its window.
        kernels: usize,
    },
}

/// Find the three ways [`kernel_slot_handoff`] can be wrong, from the same pairing.
pub fn kernel_slot_handoff_findings(
    kernels: &[FlowKernel],
    rows: &[crate::trace::IndexRow],
) -> Vec<KernelHandoffFinding> {
    let (reads, pairs) = kernel_handoff(kernels, rows);
    let mut findings = Vec::new();
    let mut per_read: BTreeMap<usize, usize> = BTreeMap::new();
    for pair in &pairs {
        let Some(read) = pair.read else {
            findings.push(KernelHandoffFinding::KernelWithoutPrecedingDispatch {
                ordinal: pair.ordinal,
                frame: pair.frame,
                slot: pair.slot,
            });
            continue;
        };
        if read.slot != pair.slot {
            findings.push(KernelHandoffFinding::SlotNotNamedByTheDispatch {
                kernel_ordinal: pair.ordinal,
                kernel_frame: pair.frame,
                kernel_slot: pair.slot,
                read_ordinal: read.ordinal,
                read_slot: read.slot,
            });
        }
        *per_read.entry(read.index).or_default() += 1;
    }
    for (index, count) in per_read {
        if count > 1 {
            findings.push(KernelHandoffFinding::DispatchWindowWithTwoKernels {
                read_ordinal: reads[index].ordinal,
                read_slot: reads[index].slot,
                kernels: count,
            });
        }
    }
    findings
}

// P5c44 — the forensic line's dispatch channel lines up with this crate's kernel
// events one for one, on the one band both lines recorded.
//
// P5b96 recorded, per scan-gate read, the whole decision: gate byte, whether the
// scan let the slot through, the routing index, the handler it landed on, and the
// motion-kernel entry that came out of it. Their band `tape_play1` is this crate's
// band 0, so for the first time two independently built collectors describe the
// same kernel calls, and [`kernel_channel_join`] can line the two sequences up and
// compare them field by field: slot, entry frame, θ, d. On that band both count
// **1623** kernel entries and none of the four fields disagrees.
//
// ★ What that agreement does and does not buy. Two collectors agreeing is a
// witness against *my* pipeline (a lost or duplicated event, a slot tag read off
// the wrong token, an off-by-one frame) — it is not a second proof of the machine
// fact, because both channels are recordings of the same runtime. Read it as the
// identity check that lets the rest of this crate's kernel-side readings be
// quoted across the two lines without re-explaining them.
//
// ★ The calibre, which is the part that used to be folklore. A decision row carries
// five frame numbers, and the one that matches this crate's kernel events is
// `kf`, the kernel-entry frame (their §1). The straddle this module already
// publishes — a kernel whose dispatch read landed in an earlier frame bucket —
// counts the pair (dispatch read, kernel entry), and the `rd` hook sits on the
// indirect jump itself, so its counterpart in their file is `jf`, not `f`. The two
// numbers differ by design (22 against 35 on this band), so the join compares the
// two definitions **per kernel** rather than comparing totals: `straddle_disagree`
// is where a future re-recording would show the two definitions having drifted onto
// different stations.
//
// What this join may not be used for: no field of it enters a rule or
// `Game::tick()`; a handler name stays a label; `meta.mSet` is a band-relative
// observation set pinned as a reading; and a row whose kernel is absent says
// nothing about why the kernel did not run (their §不可交).

/// Two collectors' accounts of the same kernel calls, compared.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct KernelChannelJoin {
    /// Kernel entries in this crate's v6 golden, whole tape.
    pub ours: usize,
    /// Rows in their channel that carry a kernel, whole recording.
    pub theirs: usize,
    /// Paired kernels whose slot tags disagree.
    pub slot_mismatch: usize,
    /// Paired kernels whose frame disagrees with their kernel-entry frame.
    pub frame_mismatch: usize,
    /// Paired kernels whose θ disagrees.
    pub theta_mismatch: usize,
    /// Paired kernels whose distance disagrees.
    pub dist_mismatch: usize,
    /// Paired kernels for which this module's straddle definition and their
    /// `jf != kf` definition give the same answer.
    pub straddle_agree: usize,
    /// Paired kernels where the two definitions disagree — the number that means a
    /// station has moved under one of the two collectors.
    pub straddle_disagree: usize,
    /// This module's straddle over the same kernel set.
    pub our_straddle: usize,
    /// Their straddle counted against the gate-read frame, for contrast: this is
    /// the number their §1 quotes, and it is **not** the comparable one.
    pub their_straddle_by_gate: usize,
    /// Their straddle counted against the indirect-jump frame: the comparable one.
    pub their_straddle_by_jump: usize,
    /// Distance values at kernel entries, this crate's collector.
    pub our_dist: BTreeMap<u8, usize>,
    /// Distance values at kernel entries, their collector.
    pub their_dist: BTreeMap<u8, usize>,
    /// First field disagreement, as `(field, kernel index, ours, theirs)`.
    pub first_field_disagreement: Option<(&'static str, usize, u32, u32)>,
    /// First kernel whose two straddle definitions disagree.
    pub first_straddle_disagreement: Option<(usize, bool, bool)>,
}

/// Pair the two accounts and count. One pairing serves the pinned counters and
/// [`kernel_channel_findings`], for the same reason [`kernel_handoff`] exists.
///
/// The pairing is positional: both sides list kernel entries in execution order,
/// this crate's on the shared `@n` ordinal line and theirs on their row line. If the
/// counts differ the zip stops at the shorter side and the count finding fires —
/// the surplus is never matched by index arithmetic, which would hide where it is.
#[must_use]
pub fn kernel_channel_join(
    kernels: &[FlowKernel],
    rows: &[crate::trace::IndexRow],
    channel: &crate::dispatch_channel::DispatchChannel,
) -> KernelChannelJoin {
    let (_, pairs) = kernel_handoff(kernels, rows);
    let mut calls: Vec<&FlowKernel> = kernels.iter().collect();
    calls.sort_by_key(|kernel| kernel.ordinal);
    let theirs = channel.kernel_rows();
    let mut out = KernelChannelJoin {
        ours: pairs.len(),
        theirs: theirs.len(),
        ..KernelChannelJoin::default()
    };
    let calibre = channel.kernel_straddle();
    out.their_straddle_by_gate = calibre.by_gate;
    out.their_straddle_by_jump = calibre.by_jump;
    for (index, ((pair, call), row)) in pairs
        .iter()
        .zip(calls.iter())
        .zip(theirs.iter())
        .enumerate()
    {
        let Some(kernel_frame) = row.kernel_frame else {
            continue;
        };
        *out.our_dist.entry(call.dist).or_default() += 1;
        *out.their_dist
            .entry(row.kernel_dist.unwrap_or_default())
            .or_default() += 1;
        let checks: [(&str, u64, u64); 3] = [
            ("slot", u64::from(pair.slot), u64::from(row.slot)),
            ("frame", pair.frame, kernel_frame),
            (
                "theta",
                u64::from(call.theta),
                u64::from(row.kernel_angle.unwrap_or_default()),
            ),
        ];
        for (field, ours, their_value) in checks {
            if ours != their_value {
                if out.first_field_disagreement.is_none() {
                    out.first_field_disagreement = Some((
                        field,
                        index,
                        u32::try_from(ours).unwrap_or(u32::MAX),
                        u32::try_from(their_value).unwrap_or(u32::MAX),
                    ));
                }
                match field {
                    "slot" => out.slot_mismatch += 1,
                    "frame" => out.frame_mismatch += 1,
                    _ => out.theta_mismatch += 1,
                }
            }
        }
        let their_dist = u64::from(row.kernel_dist.unwrap_or_default());
        if u64::from(call.dist) != their_dist {
            if out.first_field_disagreement.is_none() {
                out.first_field_disagreement = Some((
                    "dist",
                    index,
                    u32::from(call.dist),
                    u32::from(row.kernel_dist.unwrap_or_default()),
                ));
            }
            out.dist_mismatch += 1;
        }
        let ours_straddle = pair.read.is_some_and(|read| read.frame != pair.frame);
        let their_straddle = row.jump_frame != Some(kernel_frame);
        if ours_straddle {
            out.our_straddle += 1;
        }
        if ours_straddle == their_straddle {
            out.straddle_agree += 1;
        } else {
            if out.first_straddle_disagreement.is_none() {
                out.first_straddle_disagreement = Some((index, ours_straddle, their_straddle));
            }
            out.straddle_disagree += 1;
        }
    }
    out
}

/// One way the two accounts stop agreeing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ChannelJoinFinding {
    /// The two collectors counted a different number of kernel entries: whatever
    /// else follows, the sequences are not two accounts of the same calls and every
    /// positional comparison above is meaningless.
    ChannelKernelCountsDiffer {
        /// This crate's count.
        ours: usize,
        /// Their count.
        theirs: usize,
    },
    /// A paired kernel carries a different value in the two accounts.
    KernelFieldDisagrees {
        /// Which field.
        field: &'static str,
        /// Position in the kernel sequence.
        index: usize,
        /// This crate's value.
        ours: u32,
        /// Their value.
        theirs: u32,
    },
    /// A kernel that this module counts as straddling a frame boundary is not the
    /// same kernel their `jf != kf` counts, or the other way round: the two
    /// definitions are no longer about the same pair of stations.
    StraddleDefinitionsDisagree {
        /// Position in the kernel sequence.
        index: usize,
        /// This module's answer.
        ours: bool,
        /// Their `jf != kf` answer.
        theirs: bool,
    },
    /// The two collectors disagree about which distances the kernel was entered
    /// with — the range statement P5c44 registered for `R-PARAM-1`, which is a
    /// statement about *readings*, not about any load constant.
    KernelDistValueSetsDiffer {
        /// Values only this crate's collector saw.
        only_ours: Vec<u8>,
        /// Values only their collector saw.
        only_theirs: Vec<u8>,
    },
}

/// Every way the two accounts differ, from the same pairing the counters came from.
#[must_use]
pub fn kernel_channel_findings(
    kernels: &[FlowKernel],
    rows: &[crate::trace::IndexRow],
    channel: &crate::dispatch_channel::DispatchChannel,
) -> Vec<ChannelJoinFinding> {
    let join = kernel_channel_join(kernels, rows, channel);
    let mut findings = Vec::new();
    if join.ours != join.theirs {
        findings.push(ChannelJoinFinding::ChannelKernelCountsDiffer {
            ours: join.ours,
            theirs: join.theirs,
        });
    }
    if let Some((field, index, ours, theirs)) = join.first_field_disagreement {
        findings.push(ChannelJoinFinding::KernelFieldDisagrees {
            field,
            index,
            ours,
            theirs,
        });
    }
    if let Some((index, ours, theirs)) = join.first_straddle_disagreement {
        findings.push(ChannelJoinFinding::StraddleDefinitionsDisagree {
            index,
            ours,
            theirs,
        });
    }
    let only_ours: Vec<u8> = join
        .our_dist
        .keys()
        .filter(|value| !join.their_dist.contains_key(value))
        .copied()
        .collect();
    let only_theirs: Vec<u8> = join
        .their_dist
        .keys()
        .filter(|value| !join.our_dist.contains_key(value))
        .copied()
        .collect();
    if !only_ours.is_empty() || !only_theirs.is_empty() {
        findings.push(ChannelJoinFinding::KernelDistValueSetsDiffer {
            only_ours,
            only_theirs,
        });
    }
    findings
}

/// One way the identity attribution or the load/effect law stops holding.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum IdentityFinding {
    /// A site's identity-change count differs from the published one. A site gaining
    /// "changes" it cannot produce — a bit-7 set site counted as a handler change —
    /// lands here, which is the whole reason this table exists.
    IdentityChangesDiffer {
        /// The site.
        site: &'static str,
        /// Count the table pins.
        published: usize,
        /// Count measured in the band.
        measured: usize,
    },
    /// The band shows identity changes at a site the identity table does not carry.
    IdentitySiteAbsentFromTable {
        /// The site label found in the golden.
        site: String,
        /// Changes measured there.
        measured: usize,
    },
    /// A site the identity table carries shows no identity change any more.
    IdentityTableSiteAbsentFromBand {
        /// The site.
        site: &'static str,
        /// Changes the table pins.
        published: usize,
    },
    /// A load installed an identity, the slot dispatched again, and no write in
    /// between produced what that dispatch read. P5b67 counts this case zero times
    /// per band (`effectBad`); P5b56's zero-violation law is the read-side form and
    /// [`index_channel_findings`] checks it bucket-locally, while this is the
    /// cross-bucket form — the read that consumes a load routinely sits in the next
    /// bucket, because a frame boundary can cut a logical tick.
    LoadEffectUnexplained {
        /// Bucket of the load.
        load_frame: u64,
        /// Site of the load.
        load_site: String,
        /// Slot whose index was written.
        slot: u8,
        /// Handler the load installed (low seven bits).
        loaded: u8,
        /// Bucket of the dispatch read.
        read_frame: u64,
        /// Handler that read showed (low seven bits).
        read: u8,
    },
}

/// Check one band's identity attribution against [`INDEX_SITE_IDENTITY`].
///
/// Kept apart from the law below for the same reason as P5c25's split: a planted
/// mutation should fire one class, not a table disagreement and a law at once. A
/// zero row cannot go missing from the band — a site whose writes vanish is already
/// reported by [`index_census_findings`] — so the third class fires only for rows
/// that pin a positive count.
pub fn index_identity_census_findings(
    rows: &[crate::trace::IndexRow],
    from: u64,
    table: &[IndexSiteIdentity],
) -> Vec<IdentityFinding> {
    let mut measured: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for row in band_buckets(rows, from) {
        for write in &row.writes {
            if carries_identity(write) {
                *measured.entry(write.site.clone()).or_default() += 1;
            }
        }
    }
    let mut findings = Vec::new();
    for (site, count) in &measured {
        match table.iter().find(|entry| entry.site == site) {
            None => findings.push(IdentityFinding::IdentitySiteAbsentFromTable {
                site: site.clone(),
                measured: *count,
            }),
            Some(published) if published.identity_changes != *count => {
                findings.push(IdentityFinding::IdentityChangesDiffer {
                    site: published.site,
                    published: published.identity_changes,
                    measured: *count,
                })
            }
            Some(_) => {}
        }
    }
    for published in table {
        if published.identity_changes > 0 && !measured.contains_key(published.site) {
            findings.push(IdentityFinding::IdentityTableSiteAbsentFromBand {
                site: published.site,
                published: published.identity_changes,
            });
        }
    }
    findings
}

/// Check the load→effect law over one band.
///
/// Empty means every load was read as installed, superseded by a write the channel
/// shows, or is in [`IndexLoadMeasures::dead_loads`] — the last being a counted
/// outcome of a tape ending, not a violation. Nothing here claims a load *must* be
/// read: that is exactly the assumption P5b67's long tail forbids.
pub fn index_load_findings(rows: &[crate::trace::IndexRow], from: u64) -> Vec<IdentityFinding> {
    load_pairs(rows, from)
        .into_iter()
        .filter(|pair| pair.outcome == LoadOutcome::Unexplained)
        .map(|pair| IdentityFinding::LoadEffectUnexplained {
            load_frame: pair.frame,
            load_site: pair.site,
            slot: pair.slot,
            loaded: pair.post & 0x7f,
            read_frame: pair.read.map(|(frame, _)| frame).unwrap_or(pair.frame),
            read: pair.read.map(|(_, byte)| byte).unwrap_or_default(),
        })
        .collect()
}

/// The names that make up the raw routing-index channel: the payload types of
/// `rt`/`rd`/`rw` and the reader that produces them.
pub const RAW_INDEX_TYPES: &[&str] = &[
    "DispatchRead",
    "IndexChannel",
    "IndexRow",
    "IndexWrite",
    "read_index_channel",
];

/// The only modules allowed to name [`RAW_INDEX_TYPES`].
///
/// `trace` decodes the tokens and `golden_audit` measures them; nothing else in the
/// crate holds one. That absence is the load-bearing half of this batch's answer to
/// P5b67: a module that cannot see a bit-7 write cannot mistake it for a handler
/// change, so "bit 7 and the low seven bits share one slot" is not merely absent
/// from the design (P5c23) — it has nowhere to appear. A future batch that wants the
/// routing index as domain state must widen this list deliberately, and P5c23's
/// retirement conditions (A-5: the guard's own byte, bit 7 and index as separate
/// fields) say what it would have to bring with it.
pub const RAW_INDEX_CONSUMER_MODULES: &[&str] = &["golden_audit", "trace"];

/// One way the structural absence above stopped being true.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RawIndexFinding {
    /// A module outside the consumer list names a raw index type: the channel is
    /// reaching somewhere that could act on it.
    NamedOutsideConsumers {
        /// The module.
        module: String,
        /// The name it names.
        name: &'static str,
    },
    /// A listed consumer no longer names any of the types: the list has become a
    /// claim rather than a measurement.
    ConsumerNamesNoRawIndex {
        /// The module.
        module: String,
    },
}

/// Measure which modules name the raw index channel. Both directions are reported: a
/// new consumer, and a listed consumer that stopped naming the types.
///
/// Comments and literals are stripped, so the register is free to discuss the
/// channel in prose. Tests are not in the snapshot and are not covered: what this
/// guards is the compiled crate.
pub fn raw_index_consumer_findings(
    snapshot: &[SourceFile],
    lib_src: &str,
    types: &[&'static str],
    consumers: &[&str],
) -> Vec<RawIndexFinding> {
    let declared = declared_modules(lib_src);
    let mut findings = Vec::new();
    for (module, src) in snapshot {
        if !declared.iter().any(|name| name == module) {
            continue;
        }
        let names_any = types.iter().any(|name| identifier_present(src, name));
        if consumers.contains(module) {
            if !names_any {
                findings.push(RawIndexFinding::ConsumerNamesNoRawIndex {
                    module: (*module).to_string(),
                });
            }
            continue;
        }
        for name in types {
            if identifier_present(src, name) {
                findings.push(RawIndexFinding::NamedOutsideConsumers {
                    module: (*module).to_string(),
                    name,
                });
            }
        }
    }
    findings
}

/// The routing index's own open rows, in the shape [`PARAM_LIFECYCLE_ROWS`] uses and
/// checked by the same [`lifecycle_findings`].
///
/// The distance parameter and the routing index are different objects, so they get
/// different registers; what the two share is the discipline that an in-band reading
/// becomes a row rather than a modelling assumption. Every row here is open on
/// purpose: P5b67 states its edge graph and its delays as co-occurrence and names no
/// cause, so a rule written from them would be invented.
pub const INDEX_LOAD_ROWS: &[LifecycleRow] = &[
    LifecycleRow {
        id: "I-1",
        behaviour: "a load and the dispatch that reads it are usually close but not bounded: 225 \
                    of 227 identity loads in the window are read within three buckets, one after \
                    402, one never; in-band the line counts 32 loads beyond three frames and 11 \
                    never read (2 tail truncations, 9 booted clears on slots that never \
                    dispatched)",
        band: "window f3227..6000 of band 0 (tape_play1); the band-wide 32/11 are P5b67's own cut \
               over the same tape, bands 1/2/3 have no golden in `tapes/`",
        citation: "P5b67 §⑤(3) + §3 (latency histogram, dead loads), P5b67_pin_band0.json \
                   (latency, edges.deadLatency)",
        status: RowStatus::Unmodelled {
            why_not:
                "a delay distribution is a co-occurrence reading with no stated cause, and no \
                      domain structure holds a load's timing to attach one to \
                      (RAW_INDEX_CONSUMER_MODULES)",
            closes: ClosingRef::Reading(
                "why a load can wait 402 buckets, and what separates the 11 loads that were never \
                 read from those that were: P5b9's routing predictor, not more counts",
            ),
        },
    },
    LifecycleRow {
        id: "I-2",
        behaviour: "the identity a load installs is what that slot's next dispatch reads unless a \
                    later same-slot write produced something else: 220 read as installed, 6 \
                    superseded by a visible write, 0 unexplained",
        band: "window f3227..6000 of band 0; the band-wide form of the same statement is P5b56's \
               four-band zero-violation reading on the dispatch value",
        citation: "P5b67 §3 (effectOk 220 / effectOver 6 / effectBad 0), P5b56 §② (C25), P5b58 §① \
                   (C34: every dispatch read is explained by that slot's previous write)",
        status: RowStatus::Unmodelled {
            why_not: "the law is about a read of the raw byte, and the raw byte reaches no domain \
                      module; keeping it a measurement is what stops it being restated as a \
                      dispatch rule, which is unnamed R-MOVE-2 territory",
            closes: ClosingRef::Requirement("A-5"),
        },
    },
    LifecycleRow {
        id: "I-3",
        behaviour: "bit 7 and the low seven bits have separate authors: 233 of 476 window writes \
                    sit at three sites that change the low seven bits zero times, and the \
                    whole-tape form of this is 2,301 self-rewrite writes contributing 0 of 2,379 \
                    identity changes",
        band: "window f3227..6000 of band 0 for 233/476/0; the 2,301/2,379 pair is the same tape \
               without the window cut, and its 256-input proof is static",
        citation: "P5b67 §④(a) + §5 D★ (all 2,301 recomputed), P5b58 §③ (the two set sites), \
                   P5b67_pin_band0.json (siteRows[].low7stable)",
        status: RowStatus::Unmodelled {
            why_not: "not a behaviour to implement but a separation to keep: nothing in the crate \
                      holds this byte (P5c23 audit, RAW_INDEX_CONSUMER_MODULES), so the witness is \
                      the pinned per-site attribution plus that structural absence",
            closes: ClosingRef::Requirement("A-5"),
        },
    },
];

// ===========================================================================
// P5c28 — what may be attributed to what: window attribution, ambient
// attribution, the dispatch station a channel actually covers, and which
// instruction-level claims in this crate were recomputed rather than copied.
// ===========================================================================
//
// P5b69 answered one question about the machine and the answer lands here: *is
// this state change inside that handler's execution?* Two dispatch chains were
// turned into closed brackets (33,319 pairs across four bands, every closure
// counter zero), and the same write events were then attributed twice — once by
// the bracket the write falls inside, once by the old ambient rule "the handler
// this slot was dispatched to most recently". The two answers differ by two to
// three decimal orders of magnitude depending on which byte the write touches
// (`WINDOW_FAMILIES` below), which is the reason this crate may not treat
// "who was dispatched last" as "who wrote this".
//
// Three consequences, each one a register with its own findings, not prose:
//
// 1. [`WINDOW_FAMILIES`] pins the census itself — population, the agreeing
//    half, and the three ways a write can fail to belong to the ambient answer —
//    and the split must be *exhaustive*: agree + mismatch == population on every
//    family and band. A quoted rate lives in a separate table so that editing
//    the quote without the numbers (or the numbers without the quote) reddens.
// 2. [`DISPATCH_CHAINS`] says which dispatching station the `rd` channel covers.
//    It covers one: page 6's `jmp ($0029)`. The `rd` counts recomputed from the
//    golden must equal page 6's bracket count on both cuts, and page 12's bridge
//    stays a **quantified** blind spot rather than an unmeasured worry.
// 3. [`ROM_CLAIMS`] is a ledger of every instruction-level citation in this
//    crate's sources. P5b69 §6 rule 19 is that an evidence document's own
//    disassembly had eight sites wrong and must be re-derived from the ROM
//    (`tools/dis_span.js`); P5b68 §8 is that two same-shaped dispatchers live in
//    different pages, so a citation without a page is not a citation. The ledger
//    makes "copied from a document" and "cited without a page" *findings*, and
//    makes a citation that has vanished from the sources a finding too.
//
// [`WRITE_CLAIMS`] is where this crate's own attribution claims are declared,
// each with the basis it rests on. The rule the findings enforce is the one
// P5b69 §5 draws: a claim whose only basis is ambient may not carry a rule, and
// the angle family may not carry a rule at all — angle writes are a global
// action, and giving one a per-slot identity is what the census measured 91% to
// 99.9% of the time to be false.
//
// What none of this proves, stated here so it is not inferred later: the census
// is the forensic line's reading of four tapes, quoted with its document; the
// bracket closure says nothing about *why* a handler ran; `rd` matching page 6's
// bracket count proves the channel's population, not that the unhooked chain
// never reaches the motion kernel (a kernel call from that chain would land in
// the same frame bucket as a page-6 read and be indistinguishable here); and the
// ROM ledger records that a recomputation was done with a named tool and range,
// it does not re-run the disassembler — where a claim is machine-executed in CI
// the row says so in `machine_shape`, and `tests/machine_grid.rs` is the place
// the kernel's constants are actually re-derived from ROM bytes.
//
// No `R-*` name is created here, no phase reaches [`crate::Game::tick`], and no
// address participates in a domain comparison: the addresses in this block are
// citations of published counts.

/// Bands the forensic window census was measured on: band 0 is `tape_play1` from
/// f3227 (the only band this crate has a golden for), bands 1..3 are the three
/// tapes P5b56/P5b69 re-ran the ordinal and window gauges on.
pub const WINDOW_BANDS: usize = 4;

/// How many tenths of a percent `num` is of `den`, rounded to one decimal.
/// `None` for an empty population: a rate over nothing is not zero percent.
pub fn rate_tenths(num: usize, den: usize) -> Option<u32> {
    if den == 0 {
        return None;
    }
    Some(((num * 2000 + den) / (2 * den)) as u32)
}

/// One address family of P5b69's window-vs-ambient census.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowFamily {
    /// Census key: `dist`, `i43` or `ang`.
    pub key: &'static str,
    /// What those bytes hold, in domain words.
    pub holds: &'static str,
    /// Write events of this family inside the band's published window: the
    /// denominator every rate below uses.
    pub window_writes: [usize; WINDOW_BANDS],
    /// Writes whose ambient answer and bracket answer name the same chain: the
    /// agreeing half of the population.
    pub ambient_agrees: [usize; WINDOW_BANDS],
    /// Ambient names a chain whose bracket was not the one in force.
    pub ambient_names_other_chain: [usize; WINDOW_BANDS],
    /// A bracket was in force, but for a different slot.
    pub window_belongs_to_other_slot: [usize; WINDOW_BANDS],
    /// No bracket of either chain was in force when the write happened.
    pub no_window_at_all: [usize; WINDOW_BANDS],
    /// Why this crate may or may not read this family's ambient attributions.
    pub consequence: &'static str,
}

impl WindowFamily {
    /// Writes the ambient column cannot stand for, on one band.
    pub fn mismatch(&self, band: usize) -> usize {
        self.ambient_names_other_chain[band]
            + self.window_belongs_to_other_slot[band]
            + self.no_window_at_all[band]
    }

    /// The rate quoted in the evidence document, as a lookup key.
    pub fn rate(&self, band: usize) -> Option<u32> {
        rate_tenths(self.mismatch(band), self.window_writes[band])
    }
}

/// The census, as published: `evidence/p5b69_handler_window.md` §4.2 and T1,
/// against the archived per-band pins `p5b69_pin_band{0..3}.json`
/// (`meta.writes.byFam`).
pub const WINDOW_FAMILIES: &[WindowFamily] = &[
    WindowFamily {
        key: "ang",
        holds: "the polar angle the motion kernel reads",
        window_writes: [675, 627, 1_114, 4_974],
        ambient_agrees: [46, 56, 88, 4],
        ambient_names_other_chain: [189, 221, 192, 2_411],
        window_belongs_to_other_slot: [0, 0, 6, 4],
        no_window_at_all: [440, 350, 828, 2_555],
        consequence: "angle loading is a global action: nine hundred and ninety-nine per mille of \
                      band 3's writes sit outside the handler they would be attributed to, so no \
                      per-handler angle rule may be written from this byte's history",
    },
    WindowFamily {
        key: "dist",
        holds: "the motion distance parameter R-PARAM-1 loads",
        window_writes: [869, 1_395, 2_758, 2_679],
        ambient_agrees: [869, 1_388, 2_749, 2_668],
        ambient_names_other_chain: [0, 0, 0, 0],
        window_belongs_to_other_slot: [0, 0, 0, 0],
        no_window_at_all: [0, 7, 9, 11],
        consequence: "the only family whose ambient reading survives the bracket restatement \
                      (0 per mille on band 0, at worst 5 per mille elsewhere, and every in-window \
                      write inside a page-6 bracket) — which is why R-PARAM-1's load rows are the \
                      crate's one rule resting on handler-scoped writes",
    },
    WindowFamily {
        key: "i43",
        holds: "the routing index byte itself",
        window_writes: [476, 1_042, 743, 2_606],
        ambient_agrees: [294, 649, 423, 1_598],
        ambient_names_other_chain: [24, 178, 25, 318],
        window_belongs_to_other_slot: [0, 0, 6, 6],
        no_window_at_all: [158, 215, 289, 684],
        consequence:
            "nearly two writes in five are not the dispatched handler's: about two thirds \
                      of the mismatches happen with no bracket in force at all (the bit-7 set \
                      sites among them), so a handler-index change may not be inferred from \
                      'that slot was dispatched to h'",
    },
];

/// The rates the evidence document quotes, kept apart from the census rows so a
/// one-sided edit reddens. Tenths of a percent, [`WINDOW_FAMILIES`] order not
/// implied — keyed by family key.
pub const WINDOW_MISMATCH_RATES: &[(&str, [u32; WINDOW_BANDS])] = &[
    ("ang", [932, 911, 921, 999]),
    ("dist", [0, 5, 3, 4]),
    ("i43", [382, 377, 431, 387]),
];

/// One way the window census register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowFinding {
    /// agree + mismatch != population: the three mismatch classes no longer
    /// account for the whole census.
    SplitNotExhaustive {
        /// Family key.
        family: &'static str,
        /// Band index.
        band: usize,
        /// Population the rate divides by.
        population: usize,
        /// What the classes account for.
        accounted: usize,
    },
    /// The quoted rate no longer follows from the numbers.
    QuotedRateDisagrees {
        /// Family key.
        family: &'static str,
        /// Band index.
        band: usize,
        /// Quoted tenths of a percent.
        quoted: u32,
        /// Recomputed tenths of a percent.
        recomputed: u32,
    },
    /// The rate table quotes a family the census does not contain.
    RateForUnknownFamily {
        /// The orphan key.
        family: &'static str,
    },
    /// A census family has no quoted rate: it cannot be cited in prose then.
    FamilyWithoutQuotedRate {
        /// The unquoted key.
        family: &'static str,
    },
    /// A band whose population is empty: any rate over it would be invented.
    BandWithoutPopulation {
        /// Family key.
        family: &'static str,
        /// Band index.
        band: usize,
    },
}

/// Check the census against its own quoted rates.
pub fn window_attribution_findings(families: &[WindowFamily]) -> Vec<WindowFinding> {
    let mut findings = Vec::new();
    for family in families {
        for band in 0..WINDOW_BANDS {
            let population = family.window_writes[band];
            if population == 0 {
                findings.push(WindowFinding::BandWithoutPopulation {
                    family: family.key,
                    band,
                });
                continue;
            }
            let accounted = family.ambient_agrees[band] + family.mismatch(band);
            if accounted != population {
                findings.push(WindowFinding::SplitNotExhaustive {
                    family: family.key,
                    band,
                    population,
                    accounted,
                });
            }
        }
        match WINDOW_MISMATCH_RATES
            .iter()
            .find(|(key, _)| *key == family.key)
        {
            None => findings.push(WindowFinding::FamilyWithoutQuotedRate { family: family.key }),
            Some((_, quoted)) => {
                for (band, quote) in quoted.iter().enumerate() {
                    if let Some(recomputed) = family.rate(band) {
                        if *quote != recomputed {
                            findings.push(WindowFinding::QuotedRateDisagrees {
                                family: family.key,
                                band,
                                quoted: *quote,
                                recomputed,
                            });
                        }
                    }
                }
            }
        }
    }
    for (key, _) in WINDOW_MISMATCH_RATES {
        if !families.iter().any(|f| f.key == *key) {
            findings.push(WindowFinding::RateForUnknownFamily { family: key });
        }
    }
    findings
}

/// How a dispatch chain's windows are classified. P5b69 §4.1 is explicit that
//  the page-12 chain has **one** machine criterion, corroborated by counting
//  identities: corroboration is not a second independent criterion, and a row
//  may not claim otherwise without naming the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainCriterion {
    /// One machine criterion, plus what corroborates the count.
    Single {
        /// The criterion.
        criterion: &'static str,
        /// Counting identities that agree with it.
        corroboration: &'static str,
    },
    /// Two independent criteria, both named.
    CrossValidated {
        /// The two criteria, and what makes them independent.
        criteria: &'static str,
    },
}

/// What bit 7 of the routing byte does **on one chain**, as measured.
///
/// This is a per-chain field on purpose. P5b75 measured the two chains apart and
/// the answer differs: on the page-12 chain a scan read reaches a handler only
/// with the bit set, on the page-6 chain reads with the bit low are routed like
/// any other. So "bit 7 is the routing bit", or "bit 7 is the validity bit", as a
/// single statement over both chains is refuted by the page-6 population, and a
/// register that let both rows carry the same role would be stating the refuted
/// thing (`bit7_gate_findings` reddens it).
///
/// The distinction is also why this crate keeps three separate readings of the one
/// bit and derives none from another: here it is a routing qualifier; in
/// [`crate::param`] bit 7 is the guard of a handler's own initialisation block
/// (P5b51); in [`crate::state_pred`] it is one station of an unrelated six-byte
/// filter (P5b37). P5b75's §边界 is explicit that the bit's meaning, and who writes
/// it, is not evidenced.
///
/// The causal level moved after this enum was first written and the two levels sit
/// in different places now, which is the distinction the [`Bit7Gate::Gates`] row
/// has to keep. P5b75 is L2 (static mechanism plus agreement over every observed
/// event). P5b76 flipped the bit at the decision station and the routing followed
/// in both directions, which is L3 — **for the reach it pinned**: band 0, the
/// page-12 chain, slot 0, four pinned points, one bit at a time, restored before
/// the handler ran. Nothing in this crate reproduces that: the poke lands on
/// `ph$18084`, a station no channel this crate reads is hooked at, so the routing
/// half of every leg is cited, and [`INTERVENTION_LEGS`] carries only the
/// input side, which the `rw` channel does let this crate check.
///
/// What the gate gates is **scan routing**, not motion: the kernel's entry is
/// decided by whether the handler's body carries a motion tail (P5b57), and P5b76
/// §9 refuses the two being read as one condition. No leg below may be quoted as
/// "bit 7 decides whether the slot moves".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bit7Gate {
    /// Bit 7 qualifies this chain's scan reads for routing.
    Gates {
        /// The static mechanism, station by station.
        mechanism: &'static str,
        /// Per-event predictions the reading covers.
        samples: usize,
        /// Exceptions among them. Non-zero would make the gate a tendency, which
        /// the register may not quietly downgrade to.
        violations: usize,
        /// How the claim was earned, spelled out rather than implied: which
        /// population is at which level, and the reach the intervention level is
        /// earned inside. A blank here is a finding — a level nobody has to fill
        /// in is a level that quietly goes stale, which is what P5c31 saw happen
        /// to prose wording the day P5b76 landed.
        level: &'static str,
    },
    /// Bit 7 does not qualify this chain's reads: the bit-low population routes
    /// anyway, which is what makes the population worth counting.
    DoesNotGate {
        /// Bit-7-low reads per band, in the order bands 0/1/2/3 are numbered.
        /// Band 0 is the one entry this crate can check against its own channel,
        /// because it is the only band with a golden in `tapes/`.
        band_clear_reads: [usize; WINDOW_BANDS],
    },
    /// Measured by nobody, so far.
    Unmeasured {
        /// What is missing.
        why: &'static str,
    },
}

impl Bit7Gate {
    /// Which of the three roles, as a label a finding can name.
    pub const fn role(&self) -> &'static str {
        match self {
            Bit7Gate::Gates { .. } => "gates routing",
            Bit7Gate::DoesNotGate { .. } => "does not gate",
            Bit7Gate::Unmeasured { .. } => "unmeasured",
        }
    }
}

/// One handler-dispatching chain of the original program, and what this crate's
/// channels can see of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchChain {
    /// Census key: `C6` or `C12`.
    pub key: &'static str,
    /// Which page the chain's code sits in. Required, never empty: two chains
    /// have the same shape and different physical instructions.
    pub page: &'static str,
    /// Where a bracket opens, as the forensic line labels the station.
    pub open_station: &'static str,
    /// Where the handler returns to.
    pub close_station: &'static str,
    /// The vector table the chain reads, page-qualified.
    pub vector_table: &'static str,
    /// Slots the table really has: past that the chain reads code bytes.
    pub slots: usize,
    /// Brackets opened over the whole tape of band 0.
    pub opens: usize,
    /// Brackets opened inside band 0's published window.
    pub opens_in_window: usize,
    /// Which of this crate's channels observes this chain, if any.
    pub observed_by: Option<&'static str>,
    /// For an unobserved chain: what its size costs this crate. Empty is a
    /// finding, because "we cannot see it" without a magnitude is a mood.
    pub blind_spot: &'static str,
    /// How a window is attributed to this chain.
    pub criterion: ChainCriterion,
    /// What bit 7 of the routing byte does on this chain, measured per chain.
    /// Two rows carrying the same role is a finding: see [`Bit7Gate`].
    pub bit7_gate: Bit7Gate,
    /// Document and section the row is read from.
    pub cites: &'static str,
}

/// The two chains, as P5b69 §2 and its pins describe them
/// (`meta.windows`: band 0 `c6` 2,479 / `winC6` 2,361, `c12` 743 / `winC12` 742).
pub const DISPATCH_CHAINS: &[DispatchChain] = &[
    DispatchChain {
        key: "C6",
        page: "page 6 (phys base $08000)",
        open_station: "ph$080c7",
        close_station: "ph$08068 (pla)",
        vector_table: "page-6 table base $80ca, 128 slots",
        slots: 128,
        opens: 2_479,
        opens_in_window: 2_361,
        observed_by: Some("rd"),
        blind_spot: "",
        criterion: ChainCriterion::Single {
            criterion: "jsr $80ad opens, the handler's rts lands on the pla that closes it",
            corroboration: "open == close == jsr count on all four bands",
        },
        bit7_gate: Bit7Gate::DoesNotGate {
            band_clear_reads: [237, 480, 1_352, 1_277],
        },
        cites: "P5b69 §2.1 + T0, p5b69_pin_band0.json meta.windows; bit-7 role from P5b75 §3",
    },
    DispatchChain {
        key: "C12",
        page: "page 12 (phys base $18000)",
        open_station: "ph$180a0 (jmpi $0029 after a hand-pushed return address)",
        close_station: "ph$180a3 (rts)",
        vector_table: "page-12 table base $80a4, 96 slots",
        slots: 96,
        opens: 743,
        opens_in_window: 742,
        observed_by: None,
        blind_spot: "742 dispatches inside band 0's published window that no channel this crate \
                     reads records: about a quarter of the dispatch activity, and the reason no \
                     'every dispatch' statement may be made from rd",
        criterion: ChainCriterion::Single {
            criterion: "sp == open.sp + 2 at the rts — one machine criterion",
            corroboration: "rts == jsr, and jsr == early-exits + opens, on all four bands, with \
                            earlyUnexplained / rtsNoCtx / alias sites all zero",
        },
        bit7_gate: Bit7Gate::Gates {
            mechanism: "lda $43,X then bpl past the table lookup: with the bit clear the \
                        routine returns without consulting the vector table",
            samples: 9_289,
            violations: 0,
            level: "L2 for the population (P5b75 §1, 9,289 events, zero exceptions); L3 inside the \
                    reach P5b76 §8 pinned — band 0, this chain, slot 0, four points, one bit, \
                    restored before the handler — and, with the tool unchanged, on bands 1/2/3 as well \
                    (P5b77 §4: six active legs, the same signed window deltas, three control legs \
                    byte-identical to their own baselines), so the intervention reach now covers four bands, \
                    ten points, slots 0 and 1. Cited rather than measured here, and now on both halves: only \
                    band 0 has a golden in `tapes/`, so bands 1/2/3 have no input to replay either, which is \
                    why those rows sit in the contrast register ([`tape_channel_for_band`]) instead of being \
                    merged with the legs that do have bytes to check. Not a statement about motion: routing a \
                    scan and entering the motion kernel are different conditions (P5b57, P5b76 §9, \
                    P5b77 §8 rule 2),",
        },
        cites: "P5b69 §2.2 + §4.1 + §6 rule 18, p5b69_pin_band0.json meta.windows; bit-7 role and \
                the 9,289-event prediction from P5b75 §1; the intervention legs from P5b76 \
                §4/§8, cited and not measured here",
    },
];

/// Blind-spot magnitude quoted in prose: an unobserved chain's brackets as a
/// share of all brackets inside band 0's published window, in tenths of a
/// percent (742 of 3,103).
pub const BLIND_SPOT_RATE_TENTHS: u32 = 239;
/// Check the per-chain bit-7 roles against each other and, for the chain this
/// crate can actually read, against the golden.
///
/// `measured_whole_tape` must be the whole-tape cut
/// (`index_channel_measures(rows, 0)`) rather than the published window: the cited
/// band-0 count is a whole-tape reading, and comparing a window cut with it would
/// register a difference that is only the cut.
///
/// A Gates row must carry all three of mechanism, sample count, and level: the
/// level leg exists because a claim whose grade is free text is the field that
/// goes stale without anyone editing a number. P5b76 turned the previous wording
/// into a falsehood the day it landed: the row said it had no intervention behind
/// it while four pinned points were already in the forensic pins, and no counter
/// moved. Dropping the level requirement reddens battery cell C10 (P5c31).
pub fn bit7_gate_findings(
    chains: &[DispatchChain],
    measured_whole_tape: &IndexMeasures,
) -> Vec<ScopeFinding> {
    let mut findings = Vec::new();
    if chains.len() == 2 && chains[0].bit7_gate.role() == chains[1].bit7_gate.role() {
        findings.push(ScopeFinding::Bit7RoleUnified {
            role: chains[0].bit7_gate.role(),
        });
    }
    for chain in chains {
        match &chain.bit7_gate {
            Bit7Gate::Gates {
                mechanism,
                samples,
                violations,
                level,
            } => {
                if mechanism.trim().is_empty() || *samples == 0 || level.trim().is_empty() {
                    findings.push(ScopeFinding::Bit7GateUnsourced { chain: chain.key });
                }
                if *violations != 0 {
                    findings.push(ScopeFinding::Bit7GateNotExceptionless {
                        chain: chain.key,
                        violations: *violations,
                    });
                }
                if let Some(observer) = chain.observed_by {
                    if !observer.trim().is_empty() {
                        findings.push(ScopeFinding::Bit7GateCitedButObservable {
                            chain: chain.key,
                            observer,
                        });
                    }
                }
            }
            Bit7Gate::DoesNotGate { band_clear_reads } => {
                // Only a chain with an observer can be checked here: the count is
                // what this crate's own channel says, not what the row believes.
                if chain.observed_by == Some("rd")
                    && band_clear_reads[0] != measured_whole_tape.reads_bit7_clear
                {
                    findings.push(ScopeFinding::Bit7ClearCountDiffers {
                        chain: chain.key,
                        cited: band_clear_reads[0],
                        measured: measured_whole_tape.reads_bit7_clear,
                    });
                }
            }
            Bit7Gate::Unmeasured { why } => {
                if why.trim().is_empty() {
                    findings.push(ScopeFinding::Bit7GateUnsourced { chain: chain.key });
                }
            }
        }
    }
    findings
}

/// One pinned intervention leg of the page-12 bit-7 gate (P5b76 §4).
///
/// Read the reach first: P5b76 §8 stops this at **band 0, this chain, slot 0, four
/// pinned points, one bit at a time, restored before the handler ran**. A leg is
/// not a law about the game and none of them was run on bands 1/2/3.
///
/// What splits into "cited" and "measured here" is the useful part of the shape.
/// The routing half — `windows_before` into `windows_after` — is cited: the poke
/// lands on `ph$18084`, a station no channel this crate reads is hooked at, and
/// rebuilding the bracket stack to check it would model the scanner, which the
/// standing ruling refuses. The **input** half is measured here: [`replayed_pre_byte`]
/// walks the `rw` channel and returns the byte the slot held going into the leg's
/// frame, and on all four legs it equals the cited `prior`. So the pair
/// "same low seven bits, both bit-7 values, routing the other way" is anchored on
/// a byte this crate re-derives, and a leg that quietly changed the handler rather
/// than the flag — the mistake P5b74 §3 makes easy — reddens
/// ([`InterventionFinding::LegFlipsMoreThanBit7`], [`InterventionFinding::LegPairMissing`]).
///
/// P5b76 §9 also refuses the stronger reading: what the bit gates is **scan
/// routing**, while entering the motion kernel is decided by whether the handler
/// body carries a motion tail (P5b57). Six secondary differences on `V_ang` are
/// angle-writer effects with `d == 0` — no coordinate moved. No leg here may be
/// quoted as "bit 7 decides whether the slot moves".
#[derive(Clone, Copy, Debug)]
pub struct InterventionLeg {
    /// Leg label as the forensic line names it (`U_land`, `V_land`, ...).
    pub id: &'static str,
    /// Frame bucket the poke landed in.
    pub frame: u64,
    /// Slot whose index byte was poked. Every leg is slot 0; the reach says so.
    pub slot: usize,
    /// Byte at the station before the write, as cited. [`replayed_pre_byte`] checks
    /// it against the `rw` channel.
    pub prior: u8,
    /// Byte written.
    pub written: u8,
    /// Handler windows the leg opened before the write.
    pub windows_before: usize,
    /// ... and after it.
    pub windows_after: usize,
    /// Handler both legs of a pair reach, as the forensic line labels it.
    pub handler: &'static str,
    /// Whether this is the control leg: same value in and out, whole stream
    /// byte-identical to the baseline.
    pub inert: bool,
    /// Document and section the leg is read from.
    pub cites: &'static str,
}

/// The five legs P5b76 ran on band 0. Four are interventions, one is the control.
pub const INTERVENTION_LEGS: &[InterventionLeg] = &[
    InterventionLeg {
        id: "U_land",
        frame: 3_760,
        slot: 0,
        prior: 0x99,
        written: 0x19,
        windows_before: 1,
        windows_after: 0,
        handler: "rts_lander_82f4",
        inert: false,
        cites: "P5b76 §4 (U_land, 窗口 1→0)",
    },
    InterventionLeg {
        id: "V_land",
        frame: 3_758,
        slot: 0,
        prior: 0x19,
        written: 0x99,
        windows_before: 0,
        windows_after: 1,
        handler: "rts_lander_82f4",
        inert: false,
        cites: "P5b76 §4 (V_land, 窗口 0→1; 同低 7 位同 handler 相邻两帧)",
    },
    InterventionLeg {
        id: "U_ang",
        frame: 3_360,
        slot: 0,
        prior: 0x92,
        written: 0x12,
        windows_before: 1,
        windows_after: 0,
        handler: "typepos_jsr_stub_8283",
        inert: false,
        cites: "P5b76 §4 (U_ang, 窗口 1→0)",
    },
    InterventionLeg {
        id: "V_ang",
        frame: 3_797,
        slot: 0,
        prior: 0x12,
        written: 0x92,
        windows_before: 0,
        windows_after: 1,
        handler: "typepos_jsr_stub_8283",
        inert: false,
        cites: "P5b76 §4/§6 (V_ang, 窗口 0→1; 六笔次生差异全 d=0)",
    },
    InterventionLeg {
        id: "N_inert",
        frame: 3_758,
        slot: 0,
        prior: 0x19,
        written: 0x19,
        windows_before: 0,
        windows_after: 0,
        handler: "rts_lander_82f4",
        inert: true,
        cites: "P5b76 §4 (N_inert: 写同值 ⇒ 全流逐字节相同，jsonl sha256 与基线同一个哈希)",
    },
];

/// The byte the slot held going into `frame`, replayed from the `rw` channel: the
/// `post` of the last write to that slot whose bucket is at or before `frame`, or
/// `None` when the channel records no earlier write for it.
///
/// This is a bucket cut, not an ordinal cut, and that is a stated limit rather
/// than a hidden one: a poke landing between two writes inside one bucket would
/// be replayed as the later byte. On the four legs above it does not bite — two
/// legs have no write in their own bucket at all, and the two that do have the
/// replayed byte equal the cited `prior` exactly.
pub fn replayed_pre_byte(rows: &[crate::trace::IndexRow], slot: usize, frame: u64) -> Option<u8> {
    let slot = slot as u8;
    let mut last: Option<u8> = None;
    for row in rows.iter().take_while(|row| row.frame <= frame) {
        for write in &row.writes {
            if write.slot == slot {
                last = Some(write.post);
            }
        }
    }
    last
}

/// One way the intervention register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterventionFinding {
    /// The cited byte at the station is not what the write channel says the slot
    /// held going into that frame. Either the leg moved, or the tape moved.
    LegPreNotOnTheTape {
        /// Leg id.
        leg: &'static str,
        /// Byte the leg cites.
        cited: u8,
        /// Byte the `rw` channel replays, or `None` when it records no earlier
        /// write for that slot — which is the leg's own claim about prehistory, and
        /// the golden does not carry the prehistory to check it.
        replayed: Option<u8>,
    },
    /// A leg that changed something other than bit 7 is not an intervention on the
    /// flag: it swapped the handler, which is the other field of the same byte and
    /// a different claim entirely (P5b74 §3).
    LegFlipsMoreThanBit7 {
        /// Leg id.
        leg: &'static str,
        /// The exclusive-or of the two bytes.
        xor: u8,
    },
    /// A leg whose routing moved the other way than the flag predicts.
    RoutingAgainstTheFlag {
        /// Leg id.
        leg: &'static str,
        /// Bit 7 of the byte written.
        bit_set: bool,
        /// Windows before and after.
        before: usize,
        /// Windows after.
        after: usize,
    },
    /// A low seven bits with only one direction of the flag registered: the shape
    /// P5b76 earned is "same low seven bits, both flag values, routing the other
    /// way", and one direction alone is the observation it replaced (P5b75), not
    /// the intervention.
    LegPairMissing {
        /// The low seven bits with only one leg.
        low7: u8,
        /// Which direction is registered.
        present: &'static str,
    },
    /// A control leg that is not inert, which would remove the only reading showing
    /// the intervention machinery has no side effect of its own.
    ControlLegNotInert {
        /// Leg id.
        leg: &'static str,
    },
}

/// Check the intervention register: its input side against the `rw` channel, and
/// its shape against itself.
pub fn intervention_findings(
    rows: &[crate::trace::IndexRow],
    legs: &[InterventionLeg],
) -> Vec<InterventionFinding> {
    let mut findings = Vec::new();
    let mut cleared: Vec<u8> = Vec::new();
    let mut set: Vec<u8> = Vec::new();
    for leg in legs {
        // The control leg is checked differently on purpose: writing the same value
        // must move nothing, so its xor is zero and its window delta is zero. The
        // byte replay still applies to it — the control cites a real byte too.
        let replayed = replayed_pre_byte(rows, leg.slot, leg.frame);
        if replayed != Some(leg.prior) {
            findings.push(InterventionFinding::LegPreNotOnTheTape {
                leg: leg.id,
                cited: leg.prior,
                replayed,
            });
        }
        if leg.inert {
            if leg.prior != leg.written || leg.windows_before != leg.windows_after {
                findings.push(InterventionFinding::ControlLegNotInert { leg: leg.id });
            }
            continue;
        }
        let xor = leg.prior ^ leg.written;
        if xor != 0x80 {
            findings.push(InterventionFinding::LegFlipsMoreThanBit7 { leg: leg.id, xor });
        }
        // The routing is the cited half, and it is still checkable for coherence:
        // the flag written decides the direction, and the window count moves by
        // exactly one, because a poke acts on one scan pass and is restored before
        // the handler runs (P5b76 §2). Signed on purpose: the two directions differ
        // only in sign, and unsigned subtraction would panic on the to-1 legs.
        let bit_set = leg.written & 0x80 != 0;
        let delta = leg.windows_after as isize - leg.windows_before as isize;
        if delta != if bit_set { 1 } else { -1 } {
            findings.push(InterventionFinding::RoutingAgainstTheFlag {
                leg: leg.id,
                bit_set,
                before: leg.windows_before,
                after: leg.windows_after,
            });
        }
        let low7 = leg.prior & 0x7f;
        if bit_set {
            set.push(low7);
        } else {
            cleared.push(low7);
        }
    }
    for low7 in &cleared {
        if !set.contains(low7) {
            findings.push(InterventionFinding::LegPairMissing {
                low7: *low7,
                present: "cleared",
            });
        }
    }
    for low7 in &set {
        if !cleared.contains(low7) {
            findings.push(InterventionFinding::LegPairMissing {
                low7: *low7,
                present: "set",
            });
        }
    }
    findings
}

/// What a handler body does inside the window that the bit-7 gate opened.
///
/// The two classes, not the count, are the point. P5b77 ran the same poke on two
/// different handlers and got two different *kinds* of outcome: on
/// `rts_lander_82f4` the routing flipped exactly as the gate predicts and the only
/// residue in the stream was the bracket pair itself, so routing happened and
/// nothing else did; on `typepos_jsr_stub_8283` the flip also reached one write of
/// the angle byte, so the next kernel entry read a different angle (P5b77 §6).
///
/// The red line that comes with this: no variant may name the distance field. What
/// the gate reaches on band 2 is `$030f,x`, the angle. The distance has its own
/// load stations (P5b70) and a lifecycle that is not closed (R-MOVE-2 unnamed), and
/// P5b77's own §13 refuses the reading "bit 7 decides the motion parameter". The
/// test suite turns that refusal into a check on the strings below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyClass {
    /// Body is a bare `rts`: flipping the flag changes which handler runs, and
    /// nothing else in the tape.
    BareReturn,
    /// Body writes one byte of a named field at a named station, so a flip can
    /// reach that field. Whether it landed on a given leg is a separate number
    /// below, never implied by this variant.
    WritesField {
        /// The station doing the write, as the forensic line labels it.
        station: &'static str,
        /// Which field it writes. Naming the distance field is a finding in the
        /// test suite, not a style preference.
        field: &'static str,
    },
}

/// Which end of a contrast a leg is, named by what the write does to the flag.
///
/// P5b77 ran three legs per band, and the third is the one implementations skip:
/// writing the byte the station already holds. That leg is what separates "the
/// flag moved the routing" from "the poke machinery moved something of its own",
/// and on all three bands its stream came back byte-identical to the baseline
/// (`inert_stream_same`, and the `leg:` pins in P5b77's checksums). A register
/// that let a band drop it would keep the claim and lose the control, so
/// [`intervention_contrast_findings`] asks for one leg of each role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContrastRole {
    /// Bit 7 written 0 -> 1: the leg that should open a handler window.
    Set,
    /// Bit 7 written 1 -> 0: the leg that should close one.
    Clear,
    /// Same byte in and out: the control leg, whose whole stream must be
    /// indistinguishable from the baseline run.
    Inert,
}

impl ContrastRole {
    /// The three roles, in the order a contrast lists them.
    pub const ALL: [ContrastRole; 3] =
        [ContrastRole::Set, ContrastRole::Clear, ContrastRole::Inert];

    /// Label a finding can name without formatting an enum.
    pub const fn label(self) -> &'static str {
        match self {
            ContrastRole::Set => "set",
            ContrastRole::Clear => "clear",
            ContrastRole::Inert => "inert",
        }
    }

    /// The window delta this role owes: a set opens one pass, a clear closes one,
    /// a control opens nothing. Signed on purpose - the two active roles differ
    /// only in sign, and unsigned subtraction would panic.
    pub const fn owed_window_delta(self) -> isize {
        match self {
            ContrastRole::Set => 1,
            ContrastRole::Clear => -1,
            ContrastRole::Inert => 0,
        }
    }
}

/// One poke of a cross-band contrast, copied out of the forensic line's leg pins.
///
/// No field here is recomputed by this crate: bands 1/2/3 have no channel in
/// `tapes/`, so there is nothing to recompute against. What the fields buy is a
/// shape a mutation cannot quietly break - see the register's own doc.
#[derive(Clone, Copy, Debug)]
pub struct ContrastLeg {
    /// Leg label as the forensic line names it (`V25`, `U18`, `N_inert`).
    pub id: &'static str,
    /// Which end of the contrast.
    pub role: ContrastRole,
    /// Frame bucket the poke landed in.
    pub frame: u64,
    /// Slot whose routing byte was poked. Not always slot 0: band 1 poked slot 1,
    /// which is the only slot-1 reach this whole line has.
    pub slot: usize,
    /// Byte held at the station before the write.
    pub prior: u8,
    /// Byte written.
    pub written: u8,
    /// Handler windows that pass opened in the baseline.
    pub windows_before: usize,
    /// ... and in the leg's own run.
    pub windows_after: usize,
}

/// One band's bit-7 contrast, held as a citation rather than a measurement.
///
/// This is the register P5b77 hands over, and the reason it is a separate one from
/// [`INTERVENTION_LEGS`]: band 0's legs have their input side re-derived here from
/// the `rw` channel ([`replayed_pre_byte`]), and bands 1/2/3 have no channel in
/// `tapes/` at all - their traces live in the forensic line's own run directories
/// (P5b56 §复算: `domain_trace.js --tape tapes/tape_long.json ... --contract v6`,
/// written to `/tmp`). Filing them together would let the cited half of a band 0
/// leg and a cited-only band 2 leg be counted as one kind of evidence, which is
/// the confusion [`tape_channel_for_band`] exists to keep apart. So a contrast with
/// a channel this crate can read is a finding, not a convenience
/// ([`ContrastFinding::ContrastBandHasAChannel`]): when a band 1/2/3 golden lands,
/// the right move is to retire that row into the measured register, not to park it
/// here and quote it as checked.
///
/// The reading worth keeping is the split P5b77 §4 point 3 makes measurable: the
/// same gate, on a handler whose body writes nothing, flips routing and leaves the
/// stream otherwise untouched (bands 1 and 3); on a handler whose body writes the
/// angle byte, the same flip moves that write and therefore the angle the next
/// kernel entry reads (band 2, both directions). Routing is one thing, state is
/// another, and this register carries both shapes so neither can be read as the
/// whole answer.
#[derive(Clone, Copy, Debug)]
pub struct InterventionContrast {
    /// Band number as the forensic line numbers them: 1 `tape_long`, 2
    /// `tape_advance_p1`, 3 `tape_bot9`. Never 0 - see the register doc.
    pub band: usize,
    /// Slot poked on that band (the `poke.slot` of its legs).
    pub slot: usize,
    /// Low seven bits of the routing byte, held fixed across the three legs. This
    /// is the whole point of a contrast: same handler, both flag values.
    pub low7: u8,
    /// Handler that low seven bits routes to on the page-12 chain, as the forensic
    /// line labels it.
    pub handler: &'static str,
    /// What the handler's body does with the window the flag opens.
    pub body: BodyClass,
    /// The three legs: one setting the flag, one clearing it, one writing the same
    /// byte it already held.
    pub legs: [ContrastLeg; 3],
    /// Stream differences outside the poked bracket pair, read off the leg whose
    /// body writes something (P5b77's `resid.after`). Band 2's six are the angle
    /// chain of P5b77 §4 point 3; bands 1 and 3 report none.
    pub state_secondary_diffs: usize,
    /// Whether the control leg's stream was compared against that band's baseline
    /// and found identical. Proven by hash there; repeated as a claim here.
    pub inert_stream_identical: bool,
    /// Document, section, and pin keys the row is copied from.
    pub cites: &'static str,
}

/// The three cross-band contrasts P5b77 ran, with its tool unchanged from P5b76.
pub const INTERVENTION_CONTRASTS: &[InterventionContrast] = &[
    InterventionContrast {
        band: 1,
        slot: 1,
        low7: 25,
        handler: "rts_lander_82f4",
        body: BodyClass::BareReturn,
        legs: [
            ContrastLeg {
                id: "V25",
                role: ContrastRole::Set,
                frame: 2_270,
                slot: 1,
                prior: 0x19,
                written: 0x99,
                windows_before: 0,
                windows_after: 1,
            },
            ContrastLeg {
                id: "U25",
                role: ContrastRole::Clear,
                frame: 2_272,
                slot: 1,
                prior: 0x99,
                written: 0x19,
                windows_before: 1,
                windows_after: 0,
            },
            ContrastLeg {
                id: "N_inert",
                role: ContrastRole::Inert,
                frame: 2_270,
                slot: 1,
                prior: 0x19,
                written: 0x19,
                windows_before: 0,
                windows_after: 0,
            },
        ],
        state_secondary_diffs: 0,
        inert_stream_identical: true,
        cites:
            "P5b77 §4 (routing flipped, zero state residue) and §6; pins 1.V25 / 1.U25 / 1.N_inert",
    },
    InterventionContrast {
        band: 2,
        slot: 0,
        low7: 18,
        handler: "typepos_jsr_stub_8283",
        body: BodyClass::WritesField {
            station: "ph$181bd",
            field: "$030f (angle)",
        },
        legs: [
            ContrastLeg {
                id: "V18",
                role: ContrastRole::Set,
                frame: 7_220,
                slot: 0,
                prior: 0x12,
                written: 0x92,
                windows_before: 0,
                windows_after: 1,
            },
            ContrastLeg {
                id: "U18",
                role: ContrastRole::Clear,
                frame: 7_222,
                slot: 0,
                prior: 0x92,
                written: 0x12,
                windows_before: 1,
                windows_after: 0,
            },
            ContrastLeg {
                id: "N_inert",
                role: ContrastRole::Inert,
                frame: 7_220,
                slot: 0,
                prior: 0x12,
                written: 0x12,
                windows_before: 0,
                windows_after: 0,
            },
        ],
        // The six are the angle chain, not the distance: P5b77 §8 rule 3 refuses
        // the reading "bit 7 decides the motion parameter", and the test suite
        // reddens any row whose field string names the distance table.
        state_secondary_diffs: 6,
        inert_stream_identical: true,
        cites: "P5b77 §4 point 3 (both directions, theta 64 to 0 at f7221 and 0 to 64 at f7223) \
                and §8 rule 3 (d plays no part in routing); pins 2.V18 / 2.U18 / 2.N_inert",
    },
    InterventionContrast {
        band: 3,
        slot: 0,
        low7: 25,
        handler: "rts_lander_82f4",
        body: BodyClass::BareReturn,
        legs: [
            ContrastLeg {
                id: "V25",
                role: ContrastRole::Set,
                frame: 3_083,
                slot: 0,
                prior: 0x19,
                written: 0x99,
                windows_before: 0,
                windows_after: 1,
            },
            ContrastLeg {
                id: "U25",
                role: ContrastRole::Clear,
                frame: 3_085,
                slot: 0,
                prior: 0x99,
                written: 0x19,
                windows_before: 1,
                windows_after: 0,
            },
            ContrastLeg {
                id: "N_inert",
                role: ContrastRole::Inert,
                frame: 3_083,
                slot: 0,
                prior: 0x19,
                written: 0x19,
                windows_before: 0,
                windows_after: 0,
            },
        ],
        state_secondary_diffs: 0,
        inert_stream_identical: true,
        cites: "P5b77 §4 (same shape as band 1, slot 0) and §6; pins 3.V25 / 3.U25 / 3.N_inert",
    },
];

/// The channel, if any, this crate can read for a band's contrast.
///
/// Band 0 is `tape_play1` and it is the only band with a golden under `tapes/`, so
/// it is the only band whose bytes this crate can replay. Bands 1/2/3 are recorded
/// by the forensic line into its own run directory and never land here, which is
/// why their rows are citations. The function returns `None` for them so the
/// register's separation is one predicate rather than prose, and
/// `tests/intervention_audit.rs` checks it against the directory itself: a
/// `tape_long` / `tape_bot9` / `tape_advance_p1` golden appearing in `tapes/` turns
/// the corresponding contrast rows red through
/// [`ContrastFinding::ContrastBandHasAChannel`], which is the intended retirement
/// trigger — move the row into [`INTERVENTION_LEGS`], where its bytes get checked.
pub fn tape_channel_for_band(band: usize) -> Option<&'static str> {
    match band {
        0 => Some("rw"),
        _ => None,
    }
}

/// One way the cross-band contrast register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContrastFinding {
    /// A contrast is filed for a band this crate has a channel for. Nothing is
    /// wrong with the band; the row is in the wrong register, where its cited
    /// numbers would be quoted as if they had been checked.
    ContrastBandHasAChannel {
        /// Band number.
        band: usize,
    },
    /// A band the forensic line ran is missing from the register. P5b77's own claim
    /// is "four bands", and the value of the cross-band set is that the same poke
    /// moved the same way on all of them: dropping one leaves the claim standing on
    /// the rows that remain.
    ContrastBandMissing {
        /// Band number that has no row.
        band: usize,
    },
    /// Only one of the two body classes is registered, which lets a one-sided
    /// reading through: with only a writing body present the gate looks like a
    /// state effect, with only a bare one it looks like it moves nothing at all.
    /// P5b77 §4 has both, which is what makes "routing is not state" a measured
    /// split rather than a preference.
    ContrastBodyClassMissing {
        /// The class with no row.
        class: &'static str,
    },
    /// A contrast is missing one of its three legs, so it is no longer set / clear
    /// / control. The control leg going is the damaging one: it is the only reading
    /// that says the poke machinery itself moved nothing.
    ContrastLegMissing {
        /// Band number.
        band: usize,
        /// Role with no leg: `set`, `clear`, or `inert`.
        role: &'static str,
    },
    /// A leg's bytes contradict its role: filed as a flag set but not writing bit 7
    /// set, filed as a control but writing a different byte, or filed as a clear
    /// and clearing nothing.
    ContrastRoleMismatch {
        /// Band number.
        band: usize,
        /// Role the leg is filed under.
        role: &'static str,
        /// Bit 7 of the byte it actually wrote.
        bit_set: bool,
    },
    /// A leg moved something besides bit 7. Same claim as
    /// [`InterventionFinding::LegFlipsMoreThanBit7`] on the other register: the low
    /// seven bits are the handler, so swapping them is a different experiment
    /// (P5b74 §3).
    ContrastFlagNotTheOnlyDelta {
        /// Band number.
        band: usize,
        /// Role of the leg.
        role: &'static str,
        /// Exclusive-or of the two bytes.
        xor: u8,
    },
    /// A leg's window count moved the wrong way, or by the wrong amount, against
    /// the flag it wrote. Cited half, still coherent-checkable — see
    /// [`InterventionFinding::RoutingAgainstTheFlag`] for the same argument.
    ContrastRoutingAgainstTheFlag {
        /// Band number.
        band: usize,
        /// Role of the leg.
        role: &'static str,
        /// Windows before.
        before: usize,
        /// ... and after.
        after: usize,
    },
    /// A bare-return body carrying state differences, or a writing body whose
    /// effect is not attributed to a named station and field. A number with no
    /// author turns "the routing flipped" into "something changed, trust us".
    ContrastEffectWithoutAuthor {
        /// Band number.
        band: usize,
        /// Differences on record.
        diffs: usize,
    },
    /// The control leg's stream is not marked as proven identical to that band's
    /// baseline, so nothing separates the intervention from its own instrumentation.
    ContrastInertNotProven {
        /// Band number.
        band: usize,
    },
}

/// The bands the contrast register must cover: P5b77's batch ran bands 1, 2, and 3
/// and its own acceptance step (`J.batch` in its witness) fails if a band produces
/// nothing. The register carries the same demand, so a row deleted here cannot
/// quietly narrow the claim the citation makes.
pub const CONTRAST_BANDS: [usize; 3] = [1, 2, 3];

/// Check the cross-band contrast register against its own shape.
///
/// No argument is a tape: there is nothing to read for these bands, and pretending
/// otherwise would be the exact thing this register separates itself from. What is
/// checked instead is that each row still says what P5b77 said — three legs, one
/// flag bit, both body classes present across the set, the control leg's
/// byte-identity claim kept, and state differences only where a station and field
/// are named as their author.
pub fn intervention_contrast_findings(contrasts: &[InterventionContrast]) -> Vec<ContrastFinding> {
    let mut findings = Vec::new();
    let mut seen_bands: Vec<usize> = Vec::new();
    let mut seen_bare = false;
    let mut seen_writer = false;
    for row in contrasts {
        // Separation first: this register is for bands with nothing to re-derive
        // against. A row for a band that has a golden belongs in the measured one.
        if tape_channel_for_band(row.band).is_some() {
            findings.push(ContrastFinding::ContrastBandHasAChannel { band: row.band });
        }
        if !seen_bands.contains(&row.band) {
            seen_bands.push(row.band);
        }
        match row.body {
            BodyClass::BareReturn => {
                seen_bare = true;
                // A bare `rts` body has nothing in the window that could author a
                // state difference, so a non-zero count here is unexplained.
                if row.state_secondary_diffs != 0 {
                    findings.push(ContrastFinding::ContrastEffectWithoutAuthor {
                        band: row.band,
                        diffs: row.state_secondary_diffs,
                    });
                }
            }
            BodyClass::WritesField { station, field } => {
                seen_writer = true;
                if station.trim().is_empty() || field.trim().is_empty() {
                    findings.push(ContrastFinding::ContrastEffectWithoutAuthor {
                        band: row.band,
                        diffs: row.state_secondary_diffs,
                    });
                }
            }
        }
        if !row.inert_stream_identical {
            findings.push(ContrastFinding::ContrastInertNotProven { band: row.band });
        }
        for role in ContrastRole::ALL {
            if !row.legs.iter().any(|leg| leg.role == role) {
                findings.push(ContrastFinding::ContrastLegMissing {
                    band: row.band,
                    role: role.label(),
                });
            }
        }
        for leg in &row.legs {
            let xor = leg.prior ^ leg.written;
            let bit_set = leg.written & 0x80 != 0;
            if leg.role == ContrastRole::Inert {
                // The control leg is inert by definition: same byte out as in, so a
                // non-zero xor says it is a different kind of leg than filed.
                if xor != 0 {
                    findings.push(ContrastFinding::ContrastFlagNotTheOnlyDelta {
                        band: row.band,
                        role: leg.role.label(),
                        xor,
                    });
                }
            } else {
                if xor != 0x80 {
                    findings.push(ContrastFinding::ContrastFlagNotTheOnlyDelta {
                        band: row.band,
                        role: leg.role.label(),
                        xor,
                    });
                }
                let expects_bit = leg.role == ContrastRole::Set;
                if bit_set != expects_bit {
                    findings.push(ContrastFinding::ContrastRoleMismatch {
                        band: row.band,
                        role: leg.role.label(),
                        bit_set,
                    });
                }
            }
            let delta = leg.windows_after as isize - leg.windows_before as isize;
            if delta != leg.role.owed_window_delta() {
                findings.push(ContrastFinding::ContrastRoutingAgainstTheFlag {
                    band: row.band,
                    role: leg.role.label(),
                    before: leg.windows_before,
                    after: leg.windows_after,
                });
            }
        }
    }
    for band in CONTRAST_BANDS {
        if !seen_bands.contains(&band) {
            findings.push(ContrastFinding::ContrastBandMissing { band });
        }
    }
    if !seen_bare {
        findings.push(ContrastFinding::ContrastBodyClassMissing {
            class: "bare-return body",
        });
    }
    if !seen_writer {
        findings.push(ContrastFinding::ContrastBodyClassMissing {
            class: "body writing a named field",
        });
    }
    findings
}

/// The bit P5b92 poked in `$003C,x`. **Not** [`SCAN_GATE_BIT`]: that one is the
/// pass condition the [`INTERVENTION_LEGS`] register is about, and it lives at the
/// `BPL` after the same load. Bit 5 is tested one instruction later, by
/// `ph$0805F and #$20`, on a byte that already carries bit 7 — two bits of one
/// byte, two different questions, and P5b92 keeps them apart by holding bit 7
/// fixed in every leg (`prior` and `written` below both carry it).
pub const SCAN_GATE_BIT5: u8 = 1 << 5;

/// First byte of the seven-byte scan-gate field, i.e. `$003C` with slot 0 in it and
/// `$0042` with slot 6. The golden's v2 `occ` field is these seven raw bytes
/// (P5c17 A3), and the forensic line's writer ledger is keyed by cell, so the only
/// honest join between the two is this offset — a citation used as arithmetic, not a
/// measured address, and no domain comparison reads it.
pub const SCAN_GATE_FIELD_BASE: u16 = 0x003c;

/// Which way a bit-5 leg moved that bit.
///
/// Named for what the leg **wrote**, never for what the gate owes: the two are
/// opposite here, and a name that smuggled the outcome into the role would make
/// the polarity finding in [`ScanGateBit5Finding::Bit5RouteAgainstTheBit`]
/// unreachable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bit5Poke {
    /// Bit 5 written 0 -> 1.
    Set,
    /// Bit 5 written 1 -> 0.
    Clear,
}

impl Bit5Poke {
    /// Both pokes, in the order a set lists them.
    pub const ALL: [Bit5Poke; 2] = [Bit5Poke::Set, Bit5Poke::Clear];

    /// Label a finding can name without formatting an enum.
    pub const fn label(self) -> &'static str {
        match self {
            Bit5Poke::Set => "set",
            Bit5Poke::Clear => "clear",
        }
    }

    /// Whether the byte the leg wrote carries bit 5.
    pub const fn bit_written(self) -> bool {
        matches!(self, Bit5Poke::Set)
    }

    /// What the same-beat route count owes.
    ///
    /// **Opposite sign to [`ContrastRole::owed_window_delta`]**, on purpose: bit 5
    /// is a veto in front of the handler table, so clearing it opens a pass
    /// (P5b92 §4 legs A/B) and setting it closes one (legs C/D). Reusing the bit-7
    /// expectation would invert all four legs, which is the mistake this register
    /// exists to make impossible.
    pub const fn owed_route_delta(self) -> isize {
        match self {
            Bit5Poke::Clear => 1,
            Bit5Poke::Set => -1,
        }
    }
}

/// One bit-5 poke, as P5b92 §4 files it.
///
/// No field is recomputed by this crate — see [`SCAN_GATE_BIT5_SETS`] for why
/// there is nothing here to recompute against.
#[derive(Clone, Copy, Debug)]
pub struct Bit5ScanLeg {
    /// The forensic line's own case letter.
    pub id: &'static str,
    /// Which way the bit moved.
    pub poke: Bit5Poke,
    /// Slot whose `$003C,x` byte was written.
    pub slot: usize,
    /// Scan beat (`tk`), counted per slot-0 gate read.
    pub tick: u64,
    /// Video frame of that beat.
    pub frame: u64,
    /// Which gate read of that slot the poke rode (1-based, `gate.readIndex`).
    pub gate_read_index: usize,
    /// Byte the CPU actually read back before the poke.
    pub prior: u8,
    /// Byte the CPU read back after it.
    pub written: u8,
    /// That beat's route count for that slot, before and after.
    pub routes_at_beat: (usize, usize),
    /// Same for motion-kernel entries on that slot.
    pub kernel_at_beat: (usize, usize),
    /// Handler the base table predicts for the route that appears or disappears,
    /// as `$43,slot & 0x7f`.
    pub predicted_handle: u8,
    /// That handle's base rate, quoted verbatim (`"h0 230/230"`), so the
    /// prediction is visibly read off base observations and not off a static
    /// `jsr $9E38` span scan — which is exactly the P5b9 lesson P5b92 §3 restates.
    pub predicted_handle_rate: &'static str,
    /// Events identical to the baseline before the poke (`C2`).
    pub prefix_events_identical: usize,
    /// Beat where the masked state fingerprint first diverges. `tick + 1` in all
    /// four cases: the single-variable claim holds for the decision beat only.
    pub first_divergent_tick: u64,
    /// `$0316,slot` on the decision beat.
    pub distance_at_beat: u8,
    /// Coordinate-transform events the leg moved. `None` means **not read**, which
    /// is different from zero: no leg in this register observed a displacement.
    pub transform_events: Option<usize>,
}

/// One band's bit-5 experiment: base structure, the handle table that predicts it,
/// the control flow, and the two pokes.
#[derive(Clone, Copy, Debug)]
pub struct Bit5ScanSet {
    /// Tape name — never a band index. This crate's band numbering (0 play1,
    /// 1 long, 2 advance_p1, 3 bot9) does not contain either tape, and reusing
    /// those small integers for `tape_fuzz_long` / `tape_advL4` would put two
    /// different numbering systems in one column.
    pub tape: &'static str,
    /// Frames the run was cut to (`--frames`).
    pub frame_budget: u64,
    /// Scan beats observed.
    pub ticks: usize,
    /// Gate reads at `ph$0805A`.
    pub gate_reads: usize,
    /// Gate reads with bit 7 set.
    pub bit7_reads: usize,
    /// Gate reads with bit 5 set.
    pub bit5_reads: usize,
    /// Passes reaching `ph$08063`.
    pub passes: usize,
    /// Routes issued.
    pub routes: usize,
    /// Motion-kernel entries.
    pub kernel_entries: usize,
    /// The only slot where bit 5 and bit 7 are set together naturally.
    pub natural_bit5_slot: usize,
    /// Handles whose routes carry a kernel entry in the same beat 100% of the time.
    pub handles_with_kernel: &'static [u8],
    /// ... and the handles that never carry one.
    pub handles_without_kernel: &'static [u8],
    /// Handles seen in both states. Zero is the whole point of the table.
    pub mixed_handles: usize,
    /// Distinct handles routed at all on this band.
    pub routed_handles: usize,
    /// Events in one control flow, whose stream was compared to its baseline.
    pub control_stream_events: usize,
    /// Whether that control flow was found identical to its baseline.
    pub control_stream_identical: bool,
    /// Whether a write of this byte was ever observed **by this crate**. False in
    /// the source, and a finding if it ever reads true here. Two reach limits stay
    /// separate: P5b92 wrote the bit itself rather than catching the original
    /// program writing it (§7 point 1), and the forensic line has since pinned the
    /// runtime writers of the whole field (P5b94 §1-§2, filed in the four fields
    /// below) — a citation from a document is still not a channel this crate can
    /// replay, which is why the flag stays false and no Rust condition may read
    /// bit 5.
    pub writer_evidenced: bool,
    /// The two stations that move bit 5 at runtime, verbatim from P5b94 §2:
    /// `ph$188aa` sets it, `ph$188b8` clears it.
    /// P5b95 §2's dispatch→kernel pairing identity for this tape, as
    /// `(paired, kernel entries)`. They publish the two identities as an ordered
    /// pair — `715/715` and `1461/1461` — **without naming the tapes**, so the
    /// attribution is made here by arithmetic: the second element has to equal this
    /// row's own [`Bit5ScanSet::kernel_entries`], which P5b92 published per tape, and
    /// a reversed assignment fires
    /// [`ScanGateBit5Finding::Bit5DispatchPairDisagrees`]. Still a citation — this
    /// crate has no channel that samples `$19`.
    pub dispatch_pair_cited: (usize, usize),
    pub writer_stations_cited: [&'static str; 2],
    /// Which cell those stations write. Cited, but not inert: it names a slot
    /// through [`SCAN_GATE_FIELD_BASE`], and the row's own
    /// [`Bit5ScanSet::natural_bit5_slot`] has to name the same slot, or
    /// [`ScanGateBit5Finding::Bit5WriterCellOffTheNaturalSlot`] fires.
    pub writer_cell_cited: u16,
    /// Host routine of both stations (P5b94 §2).
    pub writer_host_cited: &'static str,
    /// The field-wide numbers P5b94 published, quoted with its own reach caveat.
    /// Deliberately **without** a tape attribution: it publishes its two bands as an
    /// ordered pair (883 and 1309 base writes; 825 of the 883 from one idempotent
    /// station) and never says which band is which, so this crate must not guess.
    pub writer_note_cited: &'static str,
    /// The two pokes: one clearing, one setting.
    pub legs: [Bit5ScanLeg; 2],
    /// Document, section, and pin keys the row is copied from.
    pub cites: &'static str,
}

/// The two bit-5 sets P5b92 ran, filed as citations.
///
/// Why this is a third register next to [`INTERVENTION_LEGS`] and
/// [`INTERVENTION_CONTRASTS`], and not a row in either of them: both of those are
/// about **bit 7 of the page-12 routing byte**, and their legs carry `low7`, a
/// handler name, and a body class. A bit-5 leg has none of those — the handler is
/// the *answer* here (it is what appears when the veto is lifted), the byte is
/// `$003C,x`, and the gate is a different instruction. Filing it there would have
/// meant inventing a `low7` and a handler for the leg itself.
///
/// Why the numbers stay citations rather than becoming measurements: this crate
/// has no channel that samples `$003C,x` at the gate read on **any** tape
/// ([`gate_read_channel_for_tape`]), and the frame-end golden it does have covers
/// neither tape. P5c40 measured that gap instead of asserting it — see
/// [`bit_domain`], whose reading on band 0 is that bit 5 is set on 28 samples and
/// all 28 of them are the 0xFF the emulated RAM starts in, zero inside
/// [`AXIS_BAND`]. So the honest statement is not "we could not check it" but "the
/// bit the citation is about has no samples at all on the band this crate's model
/// is differentially tested against".
///
/// What the register still buys, with no tape involved: the rows have to stay
/// mutually coherent. `gate_reads == 7 * ticks`, `passes == routes`, the handle
/// lists partitioning `routed_handles` with nothing mixed, and every leg's
/// predicted handle having to appear in one of those two lists. An edit that
/// copies one number and mistypes another reddens here even though nothing is
/// re-derived from a golden.
pub const SCAN_GATE_BIT5_SETS: &[Bit5ScanSet] = &[
    Bit5ScanSet {
        tape: "tape_fuzz_long",
        frame_budget: 2_600,
        ticks: 655,
        gate_reads: 4_585,
        bit7_reads: 1_571,
        bit5_reads: 88,
        passes: 1_483,
        routes: 1_483,
        kernel_entries: 715,
        natural_bit5_slot: 6,
        handles_with_kernel: &[0, 1, 2, 8, 19, 27, 34, 53],
        handles_without_kernel: &[6, 13, 18, 20, 21, 25, 38, 45, 51, 57, 59, 75, 89],
        mixed_handles: 0,
        routed_handles: 21,
        control_stream_events: 7_438,
        control_stream_identical: true,
        writer_evidenced: false,
        dispatch_pair_cited: (715, 715),
        writer_stations_cited: ["ph$188aa", "ph$188b8"],
        writer_cell_cited: 0x0042,
        writer_host_cited: "p1_service_8897",
        writer_note_cited: concat!(
            "P5b94 §1-§2: over the whole $003C..$0042 field 26 writer stations are ",
            "active and 0 writes stay unresolved (883 and 1309 base writes, published ",
            "as a pair with no tape attribution; 825 of the 883 come from one ",
            "idempotent station). Runtime moves bits 0, 5 and 7 only, with written ",
            "values 00/01/80/81/a0. Bit 5's two stations land on the seventh byte and ",
            "nowhere else. Citation: this crate never observed a write of this byte.",
        ),
        legs: [
            Bit5ScanLeg {
                id: "A",
                poke: Bit5Poke::Clear,
                slot: 6,
                tick: 546,
                frame: 2_159,
                gate_read_index: 547,
                prior: 0xa0,
                written: 0x80,
                routes_at_beat: (0, 1),
                kernel_at_beat: (0, 1),
                predicted_handle: 0,
                predicted_handle_rate: "h0 230/230",
                prefix_events_identical: 6_404,
                first_divergent_tick: 547,
                distance_at_beat: 0,
                transform_events: None,
            },
            Bit5ScanLeg {
                id: "C",
                poke: Bit5Poke::Set,
                slot: 0,
                tick: 115,
                frame: 369,
                gate_read_index: 116,
                prior: 0x80,
                written: 0xa0,
                routes_at_beat: (1, 0),
                kernel_at_beat: (1, 0),
                predicted_handle: 0,
                predicted_handle_rate: "h0 230/230",
                prefix_events_identical: 1_036,
                first_divergent_tick: 116,
                distance_at_beat: 0,
                transform_events: None,
            },
        ],
        cites: "P5b92 §2 (C10 structure), §3 (handle table), §4 legs A and C, §5 \
                (divergence at the next beat), §6 (control flow), §7 points 1-2 \
                (writer unknown, no displacement read); pins A / C meta. Pairing \
                identity from P5b95 §2 (their first tape, 715 kernel entries).",
    },
    Bit5ScanSet {
        tape: "tape_advL4",
        frame_budget: 4_200,
        ticks: 950,
        gate_reads: 6_650,
        bit7_reads: 2_257,
        bit5_reads: 60,
        passes: 2_197,
        routes: 2_197,
        kernel_entries: 1_461,
        natural_bit5_slot: 6,
        handles_with_kernel: &[0, 1, 2, 26, 27, 30, 31, 56],
        handles_without_kernel: &[
            18, 20, 21, 22, 23, 24, 25, 38, 45, 47, 49, 51, 61, 78, 79, 80, 87, 89, 127,
        ],
        mixed_handles: 0,
        routed_handles: 27,
        control_stream_events: 11_258,
        control_stream_identical: true,
        writer_evidenced: false,
        dispatch_pair_cited: (1_461, 1_461),
        writer_stations_cited: ["ph$188aa", "ph$188b8"],
        writer_cell_cited: 0x0042,
        writer_host_cited: "p1_service_8897",
        writer_note_cited: concat!(
            "P5b94 §1-§2: over the whole $003C..$0042 field 26 writer stations are ",
            "active and 0 writes stay unresolved (883 and 1309 base writes, published ",
            "as a pair with no tape attribution; 825 of the 883 come from one ",
            "idempotent station). Runtime moves bits 0, 5 and 7 only, with written ",
            "values 00/01/80/81/a0. Bit 5's two stations land on the seventh byte and ",
            "nowhere else. Citation: this crate never observed a write of this byte.",
        ),
        legs: [
            Bit5ScanLeg {
                id: "B",
                poke: Bit5Poke::Clear,
                slot: 6,
                tick: 641,
                frame: 3_582,
                gate_read_index: 642,
                prior: 0xa0,
                written: 0x80,
                routes_at_beat: (0, 1),
                kernel_at_beat: (0, 1),
                predicted_handle: 0,
                predicted_handle_rate: "h0 166/166",
                prefix_events_identical: 7_861,
                first_divergent_tick: 642,
                distance_at_beat: 0,
                transform_events: None,
            },
            Bit5ScanLeg {
                id: "D",
                poke: Bit5Poke::Set,
                slot: 0,
                tick: 115,
                frame: 2_530,
                gate_read_index: 116,
                prior: 0x80,
                written: 0xa0,
                routes_at_beat: (1, 0),
                kernel_at_beat: (1, 0),
                predicted_handle: 0,
                predicted_handle_rate: "h0 166/166",
                prefix_events_identical: 1_036,
                first_divergent_tick: 116,
                distance_at_beat: 0,
                transform_events: None,
            },
        ],
        cites: "P5b92 §2, §3, §4 legs B and D, §5, §6, §7 points 1-2; the frame \
                budget is 4200 of the tape's 11200, so P5b89's whole-band anchors do \
                not apply to this row. Pairing identity from P5b95 §2 (their second \
                tape, 1461 kernel entries).",
    },
];

/// The tapes the bit-5 register must cover. P5b92's own acceptance step runs both,
/// and the value of the pair is that the same poke moved the same way on both.
pub const SCAN_GATE_BIT5_TAPES: [&str; 2] = ["tape_fuzz_long", "tape_advL4"];

/// The channel, if any, this crate could re-derive a bit-5 leg from.
///
/// `None` for every tape, and that is a measured statement rather than a shrug:
/// the only channel this crate has for `$003C,x` is the **frame-end** `occ` field
/// of the `dd2-trace/v*` goldens, which samples once per frame after `frame()`
/// returns. A gate read happens inside the frame, so a bit set briefly there is
/// invisible — and on the one band such a golden exists (`tape_play1`) bit 5 is set
/// on 28 samples, all of them the 0xFF reset fill of frames 0..3 and none inside
/// [`AXIS_BAND`]. Two consequences, both intended:
///
///   * a bit-5 row can never be filed for band 0 — there is nothing to poke, which
///     is why this register is keyed by tape name instead of joining
///     [`INTERVENTION_CONTRASTS`]' band numbering;
///   * if the forensic line ever lands a gate-read channel for one of these two
///     tapes, this function should start returning it, and the row moves into the
///     register whose bytes get checked.
pub fn gate_read_channel_for_tape(tape: &str) -> Option<&'static str> {
    let _ = tape;
    None
}

/// One way the bit-5 register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScanGateBit5Finding {
    /// A set is filed for a tape nobody ran the experiment on.
    Bit5UnknownTape {
        /// Tape in the row.
        tape: &'static str,
    },
    /// A tape P5b92 ran has no row. Dropping one quietly narrows the cross-tape
    /// claim the citation makes.
    Bit5TapeMissing {
        /// Tape with no row.
        tape: &'static str,
    },
    /// A set is missing one of its two pokes. With only a clear leg the bit looks
    /// like a switch that can only open things; with only a set leg, the opposite.
    Bit5PokeMissing {
        /// Tape.
        tape: &'static str,
        /// Poke with no leg.
        poke: &'static str,
    },
    /// A leg wrote a byte whose bit 5 contradicts its role.
    Bit5RoleMismatch {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Bit 5 of the byte it actually wrote.
        bit_set: bool,
    },
    /// A leg moved more than bit 5. The low seven bits of `$003C,x` and bit 7 are
    /// not the leg's business: holding them fixed is what makes the beat readable
    /// as single-variable (P5b92 §4, xor must be exactly `$20`).
    Bit5NotTheOnlyDelta {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Exclusive-or of the two bytes.
        xor: u8,
    },
    /// The beat's route count moved against the bit, or by the wrong amount.
    Bit5RouteAgainstTheBit {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Before.
        before: usize,
        /// After.
        after: usize,
    },
    /// The kernel count did not follow the route count the way the band's own
    /// handle table says it must. A handle in the 100% list owes a kernel entry
    /// with the route, a handle in the 0% list owes none, and a handle in neither
    /// list means the leg's prediction has no source at all — which is the "guess
    /// from a static span scan" move P5b92 §3 refuses.
    Bit5KernelAgainstTheTable {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Handle the row predicts.
        handle: u8,
        /// Kernel delta actually filed.
        delta: isize,
    },
    /// The published gate identity `gate_reads == 7 * ticks` no longer holds, so
    /// the row no longer describes one gate read per slot per beat.
    Bit5GateIdentityBroken {
        /// Tape.
        tape: &'static str,
        /// Gate reads filed.
        gate_reads: usize,
        /// Seven times the beats filed.
        expected: usize,
    },
    /// `ph$08063` passes and issued routes are no longer equal, which is P5b91's
    /// branch-leg identity (`ph$08063 = JSR $8065 = passes = routes`).
    Bit5PassRouteSplit {
        /// Tape.
        tape: &'static str,
        /// Passes filed.
        passes: usize,
        /// Routes filed.
        routes: usize,
    },
    /// A count that cannot be reached through the gate: more passes than reads with
    /// bit 7 set, or more kernel entries than routes issued.
    Bit5OrderingImpossible {
        /// Tape.
        tape: &'static str,
        /// The pair that is out of order, as filed.
        pair: &'static str,
    },
    /// The handle lists are not a partition of the routed handles, or something is
    /// mixed. `mixed == 0` is the reading the register exists to carry: on these
    /// two bands the beat's kernel entry is decided by the handle, not the slot.
    Bit5HandleTableNotBipartite {
        /// Tape.
        tape: &'static str,
        /// Mixed handles filed.
        mixed: usize,
        /// Handles the two lists cover.
        listed: usize,
        /// Handles the row says were routed.
        routed: usize,
    },
    /// A leg has no isolated prefix, so nothing separates the poke from the run it
    /// was taken out of.
    Bit5NoPrefixIsolation {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
    },
    /// The first divergent beat is not the beat after the decision. That is what
    /// makes "single variable" a statement about one beat, and a row that loses it
    /// would silently claim a wider isolation than P5b92 measured.
    Bit5DivergenceNotTheNextBeat {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Decision beat.
        tick: u64,
        /// Beat filed as the first divergence.
        divergent: u64,
    },
    /// A leg carries a non-zero distance and no transform reading: the case P5b92
    /// has not produced yet (all four legs are `d == 0`, so the kernel took its
    /// proven early return). A `d > 0` leg belongs here only once someone has read
    /// what it moved.
    Bit5DistanceWithoutTransform {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Distance filed.
        distance: u8,
    },
    /// The register claims the bit's writer was observed. It was not: the run wrote
    /// the bit, which is not the same evidence, and this is the field that keeps a
    /// future reader from turning bit 5 into a Rust condition.
    Bit5WriterFiledAsEvidenced {
        /// Tape.
        tape: &'static str,
    },
    /// The cited dispatch→kernel pairing identity is not `n/n` with `n` this row's
    /// own kernel-entry count. Because P5b95 publishes its two identities without
    /// naming the tapes, this join is the only thing in the crate that says which
    /// identity belongs to which tape, so it has to stay exact in both elements.
    Bit5DispatchPairDisagrees {
        /// Tape.
        tape: &'static str,
        /// Paired leg of the cited identity.
        paired: usize,
        /// Total leg of the cited identity.
        total: usize,
        /// This row's kernel entries, as P5b92 published them.
        kernel_entries: usize,
    },
    /// The cited bit-5 writer cell no longer names the slot this row says bit 5 sits
    /// on naturally. The two numbers come from different documents — the slot from
    /// P5b91/P5b92's gate reads, the cell from P5b94 §2's writer ledger — so this
    /// join is the only load-bearing thing these citations carry here, and an edit
    /// that moves either half reddens instead of quietly keeping two unrelated rows.
    Bit5WriterCellOffTheNaturalSlot {
        /// Tape.
        tape: &'static str,
        /// Cited cell.
        cell: u16,
        /// Slot the cell names, `None` if it is not part of the field at all.
        slot: Option<usize>,
        /// Slot the row says bit 5 appears on naturally.
        natural: usize,
    },
    /// The control flow's byte-identity claim was dropped, so nothing separates the
    /// poke from its own instrumentation.
    Bit5ControlNotProven {
        /// Tape.
        tape: &'static str,
    },
    /// A leg's quoted base rate names a different handle than the one the leg
    /// predicts, so the prediction is copied from somewhere else.
    Bit5RateNamesAnotherHandle {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Handle the leg predicts.
        handle: u8,
        /// Rate string on the row.
        rate: &'static str,
    },
    /// A leg's gate-read ordinal is not `tick + 1`. That equality is C10's
    /// "every slot gets one gate read per beat" read one slot at a time; a leg
    /// where it fails is either mis-transcribed or is not riding a scan-ring read.
    Bit5GateReadIndexOffBeat {
        /// Tape.
        tape: &'static str,
        /// Case letter.
        id: &'static str,
        /// Scan beat.
        tick: u64,
        /// Gate-read ordinal filed.
        gate_read_index: usize,
    },
    /// The clearing leg pokes a slot other than the one where bit 5 and bit 7 are
    /// set together naturally. Clearing a bit that was never set there would make
    /// the leg a second set leg in disguise, and the pair would stop being a
    /// contrast (P5b91/P5b92 both measure that slot as 6, on both bands).
    Bit5ClearOutsideNaturalSlot {
        /// Tape.
        tape: &'static str,
        /// Slot the leg pokes.
        slot: usize,
        /// Slot the natural samples sit on.
        natural: usize,
    },
    /// A set is filed for a tape this crate can now re-derive. Nothing is wrong
    /// with the tape; the row is in the wrong register.
    Bit5ChannelAvailable {
        /// Tape.
        tape: &'static str,
    },
}

/// Check the bit-5 register against itself.
///
/// No tape is read: there is no channel to read
/// ([`gate_read_channel_for_tape`]). What is checked is that the rows still tell
/// one coherent story — both tapes, both pokes, one bit moved, the route and kernel
/// counts moving with the bit and with the band's own handle table, the published
/// gate identities intact, the control flow kept, the writer claim kept false, and
/// no leg pretending to have seen a displacement.
pub fn scan_gate_bit5_findings(sets: &[Bit5ScanSet]) -> Vec<ScanGateBit5Finding> {
    let mut findings = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for set in sets {
        if !SCAN_GATE_BIT5_TAPES.contains(&set.tape) {
            findings.push(ScanGateBit5Finding::Bit5UnknownTape { tape: set.tape });
        }
        if !seen.contains(&set.tape) {
            seen.push(set.tape);
        }
        if gate_read_channel_for_tape(set.tape).is_some() {
            findings.push(ScanGateBit5Finding::Bit5ChannelAvailable { tape: set.tape });
        }
        // Base structure: the identities P5b91/P5b92 published as C10.
        let expected_reads = set.ticks.saturating_mul(7);
        if set.gate_reads != expected_reads {
            findings.push(ScanGateBit5Finding::Bit5GateIdentityBroken {
                tape: set.tape,
                gate_reads: set.gate_reads,
                expected: expected_reads,
            });
        }
        if set.passes != set.routes {
            findings.push(ScanGateBit5Finding::Bit5PassRouteSplit {
                tape: set.tape,
                passes: set.passes,
                routes: set.routes,
            });
        }
        if set.ticks == 0 || (set.ticks as u64) > set.frame_budget {
            findings.push(ScanGateBit5Finding::Bit5OrderingImpossible {
                tape: set.tape,
                pair: "beats > frame budget",
            });
        }
        for (pair, low, high) in [
            ("bit7_reads < passes", set.bit7_reads, set.passes),
            ("routes < kernel_entries", set.routes, set.kernel_entries),
        ] {
            if low < high {
                findings.push(ScanGateBit5Finding::Bit5OrderingImpossible {
                    tape: set.tape,
                    pair,
                });
            }
        }
        if set.bit5_reads == 0 {
            findings.push(ScanGateBit5Finding::Bit5OrderingImpossible {
                tape: set.tape,
                pair: "no natural bit-5 read",
            });
        }
        // The handle table has to stay the bipartition the legs predict from.
        let listed = set.handles_with_kernel.len() + set.handles_without_kernel.len();
        let overlaps = set
            .handles_with_kernel
            .iter()
            .any(|handle| set.handles_without_kernel.contains(handle));
        if set.mixed_handles != 0 || overlaps || listed != set.routed_handles {
            findings.push(ScanGateBit5Finding::Bit5HandleTableNotBipartite {
                tape: set.tape,
                mixed: set.mixed_handles,
                listed,
                routed: set.routed_handles,
            });
        }
        if set.writer_evidenced {
            findings.push(ScanGateBit5Finding::Bit5WriterFiledAsEvidenced { tape: set.tape });
        }
        // The two writer citations have to agree with each other. Both are the
        // forensic line's, both published independently, and the join is arithmetic
        // on the field base: `$0042 - $003C` is slot 6, which is the slot the gate
        // reads found bit 5 and bit 7 set together on. Nothing here is measured.
        let last_cell = SCAN_GATE_FIELD_BASE + AXIS_SLOTS as u16 - 1;
        let cell_slot = if set.writer_cell_cited >= SCAN_GATE_FIELD_BASE
            && set.writer_cell_cited <= last_cell
        {
            Some((set.writer_cell_cited - SCAN_GATE_FIELD_BASE) as usize)
        } else {
            None
        };
        if cell_slot != Some(set.natural_bit5_slot) {
            findings.push(ScanGateBit5Finding::Bit5WriterCellOffTheNaturalSlot {
                tape: set.tape,
                cell: set.writer_cell_cited,
                slot: cell_slot,
                natural: set.natural_bit5_slot,
            });
        }
        // The pairing identity has to land on this row's own kernel count. Nothing
        // here re-derives it — the check exists so the tape attribution cannot be
        // flipped, which is the only claim this citation carries in Rust.
        let (paired, total) = set.dispatch_pair_cited;
        if paired != total || total != set.kernel_entries {
            findings.push(ScanGateBit5Finding::Bit5DispatchPairDisagrees {
                tape: set.tape,
                paired,
                total,
                kernel_entries: set.kernel_entries,
            });
        }
        if !set.control_stream_identical || set.control_stream_events == 0 {
            findings.push(ScanGateBit5Finding::Bit5ControlNotProven { tape: set.tape });
        }
        // Legs.
        for poke in Bit5Poke::ALL {
            if !set.legs.iter().any(|leg| leg.poke == poke) {
                findings.push(ScanGateBit5Finding::Bit5PokeMissing {
                    tape: set.tape,
                    poke: poke.label(),
                });
            }
        }
        for leg in &set.legs {
            let bit_set = leg.written & SCAN_GATE_BIT5 != 0;
            if bit_set != leg.poke.bit_written() {
                findings.push(ScanGateBit5Finding::Bit5RoleMismatch {
                    tape: set.tape,
                    id: leg.id,
                    bit_set,
                });
            }
            let xor = leg.prior ^ leg.written;
            if xor != SCAN_GATE_BIT5 {
                findings.push(ScanGateBit5Finding::Bit5NotTheOnlyDelta {
                    tape: set.tape,
                    id: leg.id,
                    xor,
                });
            }
            let route_delta = leg.routes_at_beat.1 as isize - leg.routes_at_beat.0 as isize;
            if route_delta != leg.poke.owed_route_delta() {
                findings.push(ScanGateBit5Finding::Bit5RouteAgainstTheBit {
                    tape: set.tape,
                    id: leg.id,
                    before: leg.routes_at_beat.0,
                    after: leg.routes_at_beat.1,
                });
            }
            let kernel_delta = leg.kernel_at_beat.1 as isize - leg.kernel_at_beat.0 as isize;
            let owed = if set.handles_with_kernel.contains(&leg.predicted_handle) {
                Some(route_delta)
            } else if set.handles_without_kernel.contains(&leg.predicted_handle) {
                Some(0)
            } else {
                None
            };
            if owed != Some(kernel_delta) {
                findings.push(ScanGateBit5Finding::Bit5KernelAgainstTheTable {
                    tape: set.tape,
                    id: leg.id,
                    handle: leg.predicted_handle,
                    delta: kernel_delta,
                });
            }
            if leg.prefix_events_identical == 0 {
                findings.push(ScanGateBit5Finding::Bit5NoPrefixIsolation {
                    tape: set.tape,
                    id: leg.id,
                });
            }
            if leg.first_divergent_tick != leg.tick + 1 {
                findings.push(ScanGateBit5Finding::Bit5DivergenceNotTheNextBeat {
                    tape: set.tape,
                    id: leg.id,
                    tick: leg.tick,
                    divergent: leg.first_divergent_tick,
                });
            }
            if leg.distance_at_beat != 0 && leg.transform_events.is_none() {
                findings.push(ScanGateBit5Finding::Bit5DistanceWithoutTransform {
                    tape: set.tape,
                    id: leg.id,
                    distance: leg.distance_at_beat,
                });
            }
            if !leg
                .predicted_handle_rate
                .starts_with(&format!("h{} ", leg.predicted_handle))
            {
                findings.push(ScanGateBit5Finding::Bit5RateNamesAnotherHandle {
                    tape: set.tape,
                    id: leg.id,
                    handle: leg.predicted_handle,
                    rate: leg.predicted_handle_rate,
                });
            }
            if leg.gate_read_index != leg.tick as usize + 1 {
                findings.push(ScanGateBit5Finding::Bit5GateReadIndexOffBeat {
                    tape: set.tape,
                    id: leg.id,
                    tick: leg.tick,
                    gate_read_index: leg.gate_read_index,
                });
            }
            if leg.poke == Bit5Poke::Clear && leg.slot != set.natural_bit5_slot {
                findings.push(ScanGateBit5Finding::Bit5ClearOutsideNaturalSlot {
                    tape: set.tape,
                    slot: leg.slot,
                    natural: set.natural_bit5_slot,
                });
            }
        }
    }
    for tape in SCAN_GATE_BIT5_TAPES {
        if !seen.contains(&tape) {
            findings.push(ScanGateBit5Finding::Bit5TapeMissing { tape });
        }
    }
    findings
}
/// One way the dispatch scope register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeFinding {
    /// The channel said to observe a chain counts a different number of events
    /// than that chain's brackets: the population is not what the register says.
    ChannelPopulationDiffers {
        /// Chain key.
        chain: &'static str,
        /// Which cut the comparison is on.
        cut: &'static str,
        /// Brackets the register cites.
        cited: usize,
        /// Events the channel recorded.
        channel: usize,
    },
    /// A chain claims an observer but names none.
    ObserverWithoutName {
        /// Chain key.
        chain: &'static str,
    },
    /// An unobserved chain carries no magnitude for its blind spot.
    BlindSpotUnquantified {
        /// Chain key.
        chain: &'static str,
    },
    /// An unobserved chain reports zero brackets, which would erase the gap the
    /// register exists to record.
    UnobservedChainWithoutBrackets {
        /// Chain key.
        chain: &'static str,
    },
    /// Two chains opened at the same physical station, which is what the page
    /// column exists to prevent.
    StationSharedByTwoChains {
        /// The station label.
        station: &'static str,
        /// The two chain keys.
        chains: (&'static str, &'static str),
    },
    /// A chain row names no page.
    ChainWithoutPage {
        /// Chain key.
        chain: &'static str,
    },
    /// The quoted blind-spot share no longer follows from the rows.
    BlindSpotRateDisagrees {
        /// Quoted tenths of a percent.
        quoted: u32,
        /// Recomputed tenths of a percent.
        recomputed: u32,
    },
    /// A cross-validated criterion that does not name its second criterion.
    CrossValidationUnnamed {
        /// Chain key.
        chain: &'static str,
    },
    /// Both chains were registered with the same bit-7 role. P5b75 §3 measured the
    /// two apart — the chain that does not gate routes 237/480/1,352/1,277 reads
    /// with the bit low — so a shared role is the unified-bit abstraction that
    /// reading refutes, whichever of the two variants it was unified to.
    Bit7RoleUnified {
        /// The role both rows now carry.
        role: &'static str,
    },
    /// A chain registered as gating on bit 7 without a mechanism or without
    /// samples: the gate would then be prose with no reading behind it.
    Bit7GateUnsourced {
        /// Chain key.
        chain: &'static str,
    },
    /// A chain registered as gating on bit 7 with exceptions in its own samples,
    /// which makes it a tendency rather than a gate.
    Bit7GateNotExceptionless {
        /// Chain key.
        chain: &'static str,
        /// Exceptions the row itself reports.
        violations: usize,
    },
    /// A chain registered as not gating, on a channel this crate can read, whose
    /// cited bit-7-low count no longer matches what this crate measures. Either
    /// the golden moved or the cited reading was restated.
    Bit7ClearCountDiffers {
        /// Chain key.
        chain: &'static str,
        /// The cited band-0 count in the row.
        cited: usize,
        /// Bit-7-low reads recomputed from the golden over the whole tape.
        measured: usize,
    },
    /// The chain that gates on bit 7 is one this crate observes, so its gate could
    /// be measured rather than cited. Registering it as cited-only would hide a
    /// claim that has become checkable: the row must be re-derived, not kept.
    Bit7GateCitedButObservable {
        /// Chain key.
        chain: &'static str,
        /// The channel that now sees it.
        observer: &'static str,
    },
}

/// Check the chain register against the `rd` population recomputed from the
/// golden, and against itself.
pub fn dispatch_scope_findings(
    chains: &[DispatchChain],
    rd_all: usize,
    rd_window: usize,
) -> Vec<ScopeFinding> {
    let mut findings = Vec::new();
    for chain in chains {
        if chain.page.trim().is_empty() {
            findings.push(ScopeFinding::ChainWithoutPage { chain: chain.key });
        }
        match chain.observed_by {
            Some(name) if name.trim().is_empty() => {
                findings.push(ScopeFinding::ObserverWithoutName { chain: chain.key });
            }
            Some("rd") => {
                if chain.opens != rd_all {
                    findings.push(ScopeFinding::ChannelPopulationDiffers {
                        chain: chain.key,
                        cut: "whole tape",
                        cited: chain.opens,
                        channel: rd_all,
                    });
                }
                if chain.opens_in_window != rd_window {
                    findings.push(ScopeFinding::ChannelPopulationDiffers {
                        chain: chain.key,
                        cut: "published window",
                        cited: chain.opens_in_window,
                        channel: rd_window,
                    });
                }
            }
            Some(other) => {
                // An observer this function knows nothing about cannot be
                // checked here; saying so is a finding, not a silence.
                findings.push(ScopeFinding::ChannelPopulationDiffers {
                    chain: chain.key,
                    cut: other,
                    cited: chain.opens,
                    channel: 0,
                });
            }
            None => {
                if chain.blind_spot.trim().is_empty() {
                    findings.push(ScopeFinding::BlindSpotUnquantified { chain: chain.key });
                }
                if chain.opens_in_window == 0 {
                    findings
                        .push(ScopeFinding::UnobservedChainWithoutBrackets { chain: chain.key });
                }
            }
        }
        if let ChainCriterion::CrossValidated { criteria } = chain.criterion {
            if criteria.trim().is_empty() {
                findings.push(ScopeFinding::CrossValidationUnnamed { chain: chain.key });
            }
        }
    }
    for (index, first) in chains.iter().enumerate() {
        for second in &chains[index + 1..] {
            if first.open_station == second.open_station {
                findings.push(ScopeFinding::StationSharedByTwoChains {
                    station: first.open_station,
                    chains: (first.key, second.key),
                });
            }
        }
    }
    let observed = chains
        .iter()
        .filter(|c| c.observed_by.is_some())
        .map(|c| c.opens_in_window)
        .sum::<usize>();
    let unobserved = chains
        .iter()
        .filter(|c| c.observed_by.is_none())
        .map(|c| c.opens_in_window)
        .sum::<usize>();
    if let Some(recomputed) = rate_tenths(unobserved, observed + unobserved) {
        if recomputed != BLIND_SPOT_RATE_TENTHS {
            findings.push(ScopeFinding::BlindSpotRateDisagrees {
                quoted: BLIND_SPOT_RATE_TENTHS,
                recomputed,
            });
        }
    }
    findings
}

/// What a write-attribution claim in this crate rests on. The order runs from
/// strongest to weakest; the findings below act on the weakest two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimBasis {
    /// The write is inside the actor's own machine-level bracket (P5b69).
    WindowRestated,
    /// The actor's own code contains the write: a static property, not a co-occurrence.
    StaticContainment,
    /// The claim names the writing station and says nothing about who caused it.
    SiteLevel,
    /// The claim is about a value a snapshot holds, not about who wrote it.
    SnapshotIdentity,
    /// The claim is an ordering on the shared `@n` event line.
    OrdinalOrder,
    /// Two things were observed near each other. Nothing more.
    CoOccurrence,
    /// "The handler this slot was dispatched to most recently" — the attribution
    /// P5b69 measured to be wrong 38% to 99.9% of the time depending on family.
    AmbientOnly,
}

/// One attribution claim this crate makes, in code or in a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteClaim {
    /// Row id.
    pub id: &'static str,
    /// The claim.
    pub claim: &'static str,
    /// Which census family it speaks about, if any.
    pub family: Option<&'static str>,
    /// What it rests on.
    pub basis: ClaimBasis,
    /// Whether a landed rule (`R-*` or a domain type) depends on it.
    pub carries_rule: bool,
    /// Document and section.
    pub cites: &'static str,
    /// For an ambient-only claim: what would let it be restated under brackets.
    /// Required for those rows, so a refused claim cannot become a shrug.
    pub restatement_exit: &'static str,
}

/// The crate's own claims, including the two it refuses to port.
pub const WRITE_CLAIMS: &[WriteClaim] = &[
    WriteClaim {
        id: "W-1",
        claim: "five handler initialisation blocks load the distance parameter once per residency",
        family: Some("dist"),
        basis: ClaimBasis::StaticContainment,
        carries_rule: true,
        cites: "P5b51 §9 + P5b52 §0.3, and the family's bracket restatement in P5b69 T1 (dist: \
                0 per mille mismatch on band 0, every in-window write inside a page-6 bracket)",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-2",
        claim: "the guard that admits a load block reads the slot's routing index byte",
        family: Some("i43"),
        basis: ClaimBasis::StaticContainment,
        carries_rule: true,
        cites: "P5b52 §0.3 (lda $43,X / bmi at the block head, four bands, FP = FN = 0)",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-3",
        claim: "the decay tail's halving runs inside the dispatch of the index it is named for \
                (724 executions of one are 724 dispatches of the other)",
        family: Some("dist"),
        basis: ClaimBasis::WindowRestated,
        carries_rule: false,
        cites: "P5b57 (the halving is that handler's own entry section, so the two counts are two \
                ways of counting the same brackets), P5b8 §halving",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-4",
        claim: "a kernel event's angle is the value its slot's frame-end angle byte holds",
        family: Some("ang"),
        basis: ClaimBasis::SnapshotIdentity,
        carries_rule: false,
        cites: "tests/param_identity.rs (recomputed here from the tapes' own fields), P5b69 §4.2 \
                for what this says nothing about",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-5",
        claim: "two high-frequency sites write the routing index byte and change its low seven \
                bits zero times (a bit-7 action, not a handler change)",
        family: Some("i43"),
        basis: ClaimBasis::SiteLevel,
        carries_rule: false,
        cites: "P5b58 §③, P5b67 §④(a), INDEX_SITE_IDENTITY",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-6",
        claim: "the identity a load installs is the byte that slot's next dispatch read holds",
        family: Some("i43"),
        basis: ClaimBasis::OrdinalOrder,
        carries_rule: false,
        cites: "P5b56 §② (C34, four bands), P5c26 (220 / 6 / 0 on the window)",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-7",
        claim: "a load and the dispatch that reads it are usually a few buckets apart",
        family: Some("i43"),
        basis: ClaimBasis::CoOccurrence,
        carries_rule: false,
        cites: "P5b67 §③ latency table, INDEX_LOAD_ROWS I-1",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-8",
        claim: "a dispatch read is explained by that slot's previous write of the byte",
        family: Some("i43"),
        basis: ClaimBasis::OrdinalOrder,
        carries_rule: false,
        cites: "P5b58 §① (C34: four bands, 0 exceptions), P5b69 §5 (same relation, bracket side)",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-9",
        claim: "the dispatched handler wrote this slot's routing index byte",
        family: Some("i43"),
        basis: ClaimBasis::AmbientOnly,
        carries_rule: false,
        cites: "the ambient reading of P5b66/67/68, restated by P5b69 §4.2 as 38.2/37.7/43.1/38.7 \
                per cent wrong",
        restatement_exit: "P5b69's bracket census re-run with the write's station assigned: the \
                          claim is portable per row once the write is shown inside that handler's \
                          bracket; the register refuses it until then",
    },
    WriteClaim {
        id: "W-10",
        claim: "the dispatched handler wrote this slot's angle byte",
        family: Some("ang"),
        basis: ClaimBasis::AmbientOnly,
        carries_rule: false,
        cites: "the ambient reading of P5b66/67/68, restated by P5b69 §4.2 as 93.2/91.1/92.1/99.9 \
                per cent wrong",
        restatement_exit: "same as W-9, and the angle family has no write-event channel at all \
                          today, so the bracket assignment cannot even be attempted from the \
                          current fields",
    },
    WriteClaim {
        id: "W-11",
        claim: "the distance a kernel call carries is the byte its slot last had written to the \
                parameter",
        family: Some("dist"),
        basis: ClaimBasis::OrdinalOrder,
        carries_rule: false,
        cites: "P5b71 §2 (15,163 reads, 0 exceptions, four bands), \
                tests/distance_channel_state.rs (recomputed on band 0: 1620 of 1620 in the \
                window, 1623 of 1623 whole-tape, 0 untraced)",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-12",
        claim: "the window that loaded the parameter is the window whose kernel call read that \
                load",
        family: Some("dist"),
        basis: ClaimBasis::WindowRestated,
        carries_rule: false,
        cites: "P5b71 §不可交, which **refutes** it: 56 same-window repeat writes across the \
                four bands, one of which loads 4 and clears it on the next event (row D-4)",
        restatement_exit: "",
    },
    WriteClaim {
        id: "W-13",
        claim: "angle and distance are loaded by different handler families, in different \
                windows",
        family: Some("ang"),
        basis: ClaimBasis::WindowRestated,
        carries_rule: false,
        cites: "P5b71 §3 (the angle preset family's windows never reach the kernel) — a \
                grouping of stations, and the preset table's contents are unexamined, so it \
                carries no meaning and no rule",
        restatement_exit: "",
    },
];

/// One way the claim register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimFinding {
    /// A claim names a family the census does not contain, so its rate is unknown.
    UnknownFamily {
        /// Row id.
        claim: &'static str,
        /// The orphan family key.
        family: &'static str,
    },
    /// A landed rule rests on the ambient reading alone.
    RuleOnAmbientOnly {
        /// Row id.
        claim: &'static str,
    },
    /// A landed rule rests on the angle family, which the census says has no
    /// per-actor reading at all.
    RuleOnAngleFamily {
        /// Row id.
        claim: &'static str,
    },
    /// An ambient-only claim with no stated way to restate it.
    AmbientWithoutExit {
        /// Row id.
        claim: &'static str,
    },
    /// A claim with no citation: a reading nobody can go and re-check.
    ClaimWithoutCitation {
        /// Row id.
        claim: &'static str,
    },
    /// A census family no claim speaks about: the census is then decoration.
    FamilyNeverClaimed {
        /// The unused family key.
        family: &'static str,
    },
}

/// Check the claim register against the census.
pub fn write_claim_findings(claims: &[WriteClaim], families: &[WindowFamily]) -> Vec<ClaimFinding> {
    let mut findings = Vec::new();
    for claim in claims {
        if let Some(family) = claim.family {
            if !families.iter().any(|f| f.key == family) {
                findings.push(ClaimFinding::UnknownFamily {
                    claim: claim.id,
                    family,
                });
            }
            if claim.carries_rule && family == "ang" {
                findings.push(ClaimFinding::RuleOnAngleFamily { claim: claim.id });
            }
        }
        if claim.carries_rule && claim.basis == ClaimBasis::AmbientOnly {
            findings.push(ClaimFinding::RuleOnAmbientOnly { claim: claim.id });
        }
        if claim.basis == ClaimBasis::AmbientOnly && claim.restatement_exit.trim().is_empty() {
            findings.push(ClaimFinding::AmbientWithoutExit { claim: claim.id });
        }
        if claim.cites.trim().is_empty() {
            findings.push(ClaimFinding::ClaimWithoutCitation { claim: claim.id });
        }
    }
    for family in families {
        if !claims.iter().any(|c| c.family == Some(family.key)) {
            findings.push(ClaimFinding::FamilyNeverClaimed { family: family.key });
        }
    }
    findings
}

/// How much machine work stands behind an instruction-level citation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RomVerdict {
    /// Re-derived from the ROM image with a named tool over a named range.
    Recomputed {
        /// The tool, by its name in the producer's tree.
        tool: &'static str,
        /// The phys range it was run over.
        range: &'static str,
    },
    /// Copied from a document. That is a finding, not a verdict: P5b69 §6 rule 19
    /// is that its own evidence document had eight disassembly sites wrong.
    FromEvidenceDoc {
        /// Which document.
        doc: &'static str,
    },
}

/// One instruction-level citation family in this crate's sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RomClaim {
    /// The address tokens this row covers, as spelled in the sources
    /// (hex case-insensitive).
    pub tokens: &'static [&'static str],
    /// Which page the cited code lives in. Never empty: page 6 and page 12 hold
    /// dispatchers of the same shape (P5b68 §8), so a bare `$80xx` is ambiguous.
    pub page: &'static str,
    /// The physical station(s), as the forensic line labels them.
    pub station: &'static str,
    /// The machine shape as recomputed, and where CI re-derives it if it does.
    pub machine_shape: &'static str,
    /// The module whose sources must still carry at least one of the tokens.
    pub cited_in: &'static str,
    /// How it was established.
    pub verdict: RomVerdict,
}

/// Every ROM-side citation in the crate, with its page and its recomputation.
/// The scan in [`rom_claim_findings`] covers the address ranges these rows live
/// in, so a new citation has to be registered here before it can be written.
pub const ROM_CLAIMS: &[RomClaim] = &[
    RomClaim {
        tokens: &["$9E38", "$9E3F"],
        page: "page 6",
        station: "ph$09e38 / ph$09e3f",
        machine_shape: "ldy $19 / lda $0316,y / bne / rts — d == 0 returns before a coordinate \
                        moves. CI re-derives the behaviour, not the text: \
                        tests/machine_grid.rs executes the routine over all 65,536 input pairs \
                        from the golden's ROM bytes and kernel_grid records which exit site ran",
        cited_in: "motion",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09e38-0x09e90",
        },
    },
    RomClaim {
        tokens: &["$9E48", "$9E53", "$9E5D", "$9E5F", "$9E67"],
        page: "page 6",
        station: "ph$09e48..ph$09e67",
        machine_shape: "lda $9eef,X twice, the second index from lda #$40 / sec / sbc $1b (so 64, \
                        not 63), then and #$40 / bne around a three-instruction coefficient swap",
        cited_in: "motion",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09e40-0x09e67",
        },
    },
    RomClaim {
        tokens: &["$9EEF", "$9F2F"],
        page: "page 6",
        station: "ph$09eef..ph$09f2f",
        machine_shape: "the quarter-sine table: 65 bytes, the same bytes as motion::SINE_TABLE, \
                        and motion's own tests compare the table against the grid golden",
        cited_in: "motion",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09eef-0x09f30 (bytes read, not disassembled)",
        },
    },
    RomClaim {
        tokens: &["$9EE7", "$9EE8"],
        page: "page 6",
        station: "ph$09eb3..ph$09ec8",
        machine_shape: "a fresh lda $030f,Y, five lsr, and #$e, then lda $9ee7,X / lda $9ee8,X / \
                       jmpi ($0029): the arm vector is indexed by 2*(theta>>6), which is why \
                       motion's quadrant sign tables are four entries",
        cited_in: "motion",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09eb3-0x09ec9",
        },
    },
    RomClaim {
        tokens: &["$9ED1", "$9ED8", "$9EDF", "$9EE6"],
        page: "page 6",
        station: "ph$09ecb..ph$09ee6",
        machine_shape: "four two-jsr arms ending in rts: (+,+) (+,-) (-,-) (-,+). The exit site \
                       reached per input pair is recorded by the grid producer, so the quadrant \
                       claim is checked against the machine rather than read off a listing",
        cited_in: "kernel_grid",
        verdict: RomVerdict::Recomputed {
            tool: "tools/kernel_grid.js",
            range: "0x09ecb-0x09ee6 (exit site per point)",
        },
    },
    RomClaim {
        tokens: &["$9F30"],
        page: "page 6",
        station: "ph$09f30",
        machine_shape: "X add chain: $A4 += $2F, then $77 += $30, then $80 with the carry — a \
                       24-bit chain, which is why a delta is not in traced integer pixels",
        cited_in: "trace",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09f30-0x09f64",
        },
    },
    RomClaim {
        tokens: &["$9F4A"],
        page: "page 6",
        station: "ph$09f4a",
        machine_shape: "Y add chain: $89 += $2B, then $92 += $2C, then $9B with the carry",
        cited_in: "trace",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09f4a-0x09f7e",
        },
    },
    RomClaim {
        tokens: &["$9F64"],
        page: "page 6",
        station: "ph$09f64",
        machine_shape: "X subtract chain: the same three bytes through sec / sbc",
        cited_in: "motion",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09f64-0x09f7e",
        },
    },
    RomClaim {
        tokens: &["$9F7E"],
        page: "page 6",
        station: "ph$09f7e",
        machine_shape: "Y subtract chain: the same three bytes through sec / sbc",
        cited_in: "motion",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x09f7e-0x09f98",
        },
    },
    RomClaim {
        tokens: &["$80AD", "$80B0", "$80B9"],
        page: "page 6",
        station: "ph$080ad / ph$080b0 / ph$080b9",
        machine_shape: "sta $19 / tax / lda $43,X / bmi / inc $03c1,X / lda $43,X / asl A: one \
                       shift, so a vector entry is two bytes. The jsr that reaches this body is \
                       unique in the ROM as a byte pattern",
        cited_in: "tests/advtail_grid",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x080ad-0x080ca, plus --scan 20 ad 80",
        },
    },
    RomClaim {
        tokens: &["$8065"],
        page: "page 6",
        station: "ph$08058..ph$0806d (the scan ring; ph$08065 is its jsr)",
        machine_shape: "ldy #$0 / lda $003c,Y / bpl next / and #$20 / bne next / tya / pha / jsr \
                        $80ad / pla / tay / next: iny / cpy #$7 / bcc back-to-the-load: one pass \
                        issues exactly seven reads, Y never leaves 0..6, **bit 7 clear** skips the \
                        slot and **bit 5 set** skips it too — bit 7 is a permission, bit 5 a veto, \
                        which is why Bit5Poke::owed_route_delta and ContrastRole::owed_window_delta \
                        carry opposite signs; the callee is the page-6 dispatcher the $80AD row \
                        covers. Recomputed with the tool named below rather than copied out of \
                        P5b91/P5b92's prose, per P5b69 §6 rule 19",
        cited_in: "golden_audit",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x08048-0x08078",
        },
    },
    RomClaim {
        tokens: &["$80CA", "$80CB"],
        page: "page 6",
        station: "ph$080bb / ph$080c0",
        machine_shape: "lda $80ca,Y / lda $80cb,Y: the page-6 vector table, 128 entries; past \
                       that address the chain would read the routine header that follows it",
        cited_in: "tests/advtail_grid",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x080bb-0x080ca",
        },
    },
    RomClaim {
        tokens: &["$80C7"],
        page: "page 6",
        station: "ph$080c7",
        machine_shape: "jmp ($0029): the station the rd channel hooks, and the reason rd counts \
                       page 6's dispatches only (DISPATCH_CHAINS)",
        cited_in: "golden_audit",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x080ad-0x080ca",
        },
    },
    RomClaim {
        tokens: &["$8081"],
        page: "page 12",
        station: "ph$18081",
        machine_shape: "the second dispatcher, same shape as page 6's and no byte in common with \
                       it; its handler return is classified by one stack-depth criterion plus a \
                       counting identity, which is not two independent criteria (P5b69 §4.1)",
        cited_in: "golden_audit",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x18081-0x180a4",
        },
    },
    RomClaim {
        tokens: &["$80A4", "$80A5"],
        page: "page 12",
        station: "ph$18090 / ph$18095",
        machine_shape: "lda $80a4,Y / lda $80a5,Y: the page-12 vector table, 96 entries before \
                       the code that follows it — reading it 128 wide yields code bytes that \
                       look like pointers",
        cited_in: "golden_audit",
        verdict: RomVerdict::Recomputed {
            tool: "tools/dis_span.js",
            range: "0x18081-0x180a4",
        },
    },
    RomClaim {
        tokens: &["$81EC"],
        page: "page 12 (physical 0x181ec: an even 8K slot, so it sits in the `$8000` window)",
        station: "ph$181ba / ph$181bd — the read of the table and the store into the slot's \
                  angle byte",
        machine_shape: "the polar-angle table, 16 entries, **data and not code**: not injective \
                        ($40 <- {3, 11, 12, 13}, $C0 <- {7, 15}) and entry 1 is zero. CI re-derives \
                        all 16 bytes from the physical PRG image and checks the entries the bands \
                        reach against 4,419 recorded loads (tests/theta_load.rs)",
        cited_in: "golden_audit",
        verdict: RomVerdict::Recomputed {
            tool: "tools/rom_image.js",
            range: "0x181ec-0x181fb (bytes read, not disassembled; CI re-reads the same 16 bytes \
                    through prgimage::tables_from_rom)",
        },
    },
    RomClaim {
        tokens: &["$8705"],
        page: "page 12 (physical 0x18705: the same `$8000` window as $81ec)",
        station: "the load path ph$186df..ph$186e9; ph$186e9 is the only in-band writer of the \
                  slot's script-index byte",
        machine_shape: "the direction-code -> script-index table, 16 entries, four of them zero \
                        — also data. Its result is *stored* before the angle lookup runs, so \
                        the index is a state byte and not a temporary. Re-derived from the same \
                        PRG image; the bands reach entries for codes 0, 1, 2, 4, 5, 6, 8, 9, 10",
        cited_in: "golden_audit",
        verdict: RomVerdict::Recomputed {
            tool: "tools/rom_image.js",
            range: "0x18705-0x18714 (bytes read, not disassembled; the same leg reads this one \
                    too)",
        },
    },
];

/// Address prefixes the citation scan covers: the two pages whose code this crate
/// cites instructions from. Data addresses (`$030F`, `$0316`, …) are domain
/// vocabulary, not instruction citations, and stay outside the scan.
pub const ROM_SCAN_PREFIXES: &[&str] = &["$80", "$81", "$9e", "$9f"];

/// Tokens in those ranges that are not instruction citations: `$8000` is the
/// logical viewport base of the grid goldens and, in the predicate/ring tests, an
/// `i16` value that is its own negation. Both are spelled like an address and
/// mean neither.
pub const ROM_SCAN_ALLOWLIST: &[&str] = &["$8000"];

/// One way the ROM citation ledger can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RomFinding {
    /// Sources cite an address in a scanned range that has no ledger row.
    CitationWithoutRow {
        /// The token, lower-cased.
        token: String,
        /// Which module cites it.
        module: String,
    },
    /// A row's module no longer carries any of its tokens: the citation moved or
    /// was deleted, and the row is now describing nothing in that file.
    RowWithoutCitation {
        /// The row's tokens.
        tokens: &'static [&'static str],
        /// The module the row names.
        cited_in: &'static str,
    },
    /// A row names a module that is not in the snapshot it is checked against.
    RowNamesUnknownModule {
        /// The row's tokens.
        tokens: &'static [&'static str],
        /// The module the row names.
        cited_in: &'static str,
    },
    /// A token of a row is cited nowhere in the covered sources.
    TokenCitedNowhere {
        /// The token.
        token: &'static str,
    },
    /// A citation established by copying a document rather than reading the ROM.
    CitationFromDocument {
        /// The row's tokens.
        tokens: &'static [&'static str],
        /// The document it was copied from.
        doc: &'static str,
    },
    /// A citation with no page, which after P5b68 §8 is not a citation.
    CitationWithoutPage {
        /// The row's tokens.
        tokens: &'static [&'static str],
    },
    /// A "recomputed" citation that does not say what was run over what.
    RecomputationUnspecified {
        /// The row's tokens.
        tokens: &'static [&'static str],
    },
}

/// Is `bytes[i]` a hex digit?
fn is_hex(byte: u8) -> bool {
    byte.is_ascii_digit() || byte.is_ascii_hexdigit() && !byte.is_ascii_alphabetic() || {
        let lower = byte.to_ascii_lowercase();
        (b'a'..=b'f').contains(&lower)
    }
}

/// Is `bytes[i]` part of an identifier or a longer hex run?
fn is_hex_or_word(byte: u8) -> bool {
    is_hex(byte) || byte == b'_'
}

/// The `$xxxx` address tokens in one source, lower-cased, that fall inside a
/// scanned prefix and are not embedded in a longer hex run.
pub fn rom_citation_tokens(src: &str) -> Vec<String> {
    let bytes = src.as_bytes();
    let mut found: Vec<String> = Vec::new();
    for i in 0..bytes.len() {
        if bytes[i] != b'$' {
            continue;
        }
        if i >= 1 && is_hex_or_word(bytes[i - 1]) {
            continue;
        }
        let end = i + 5;
        if end > bytes.len() || !bytes[i + 1..end].iter().all(|b| is_hex(*b)) {
            continue;
        }
        if bytes.get(end).is_some_and(|b| is_hex(*b)) {
            continue;
        }
        let token = bytes[i..end]
            .iter()
            .map(|b| (b.to_ascii_lowercase() as char).to_string())
            .collect::<String>();
        if !ROM_SCAN_PREFIXES.iter().any(|p| token.starts_with(p)) {
            continue;
        }
        if !found.iter().any(|seen| seen == &token) {
            found.push(token);
        }
    }
    found.sort();
    found
}

/// Check the ledger against the sources it covers.
///
/// Both directions are checked: a citation with no row (the scan), and a row
/// whose citation has moved or vanished (the module check). `snapshot` should
/// cover every tree the crate's prose lives in — `src/` alone would let a
/// citation appear in a test comment and go unregistered.
pub fn rom_claim_findings(claims: &[RomClaim], snapshot: &[SourceFile]) -> Vec<RomFinding> {
    let mut findings = Vec::new();
    for claim in claims {
        match claim.verdict {
            RomVerdict::FromEvidenceDoc { doc } => {
                findings.push(RomFinding::CitationFromDocument {
                    tokens: claim.tokens,
                    doc,
                });
            }
            RomVerdict::Recomputed { tool, range } => {
                if tool.trim().is_empty() || range.trim().is_empty() {
                    findings.push(RomFinding::RecomputationUnspecified {
                        tokens: claim.tokens,
                    });
                }
            }
        }
        if claim.page.trim().is_empty() {
            findings.push(RomFinding::CitationWithoutPage {
                tokens: claim.tokens,
            });
        }
        match snapshot
            .iter()
            .find(|(module, _)| *module == claim.cited_in)
        {
            None => findings.push(RomFinding::RowNamesUnknownModule {
                tokens: claim.tokens,
                cited_in: claim.cited_in,
            }),
            Some((_, src)) => {
                if !claim.tokens.iter().any(|t| cites_token(src, t)) {
                    findings.push(RomFinding::RowWithoutCitation {
                        tokens: claim.tokens,
                        cited_in: claim.cited_in,
                    });
                }
            }
        }
        for token in claim.tokens {
            if !snapshot.iter().any(|(_, src)| cites_token(src, token)) {
                findings.push(RomFinding::TokenCitedNowhere { token });
            }
        }
    }
    for (module, src) in snapshot {
        for token in rom_citation_tokens(src) {
            let registered = ROM_SCAN_ALLOWLIST.iter().any(|allowed| *allowed == token)
                || claims
                    .iter()
                    .any(|claim| claim.tokens.iter().any(|t| t.eq_ignore_ascii_case(&token)));
            if !registered {
                findings.push(RomFinding::CitationWithoutRow {
                    token,
                    module: (*module).to_string(),
                });
            }
        }
    }
    findings
}

/// Does one source contain the address token, ignoring hex case? Only whole
/// tokens match: `$9E3` must not be satisfied by a `$9E38` elsewhere.
fn cites_token(src: &str, token: &str) -> bool {
    rom_citation_tokens_all(src)
        .iter()
        .any(|seen| seen.eq_ignore_ascii_case(token))
}

/// Every `$xxxx` token in a source, whatever range. [`cites_token`] needs the
/// full set because the ledger's own rows cite addresses outside the scan ranges
/// only in prose, but a row's citation check must not be range-limited.
fn rom_citation_tokens_all(src: &str) -> Vec<String> {
    let bytes = src.as_bytes();
    let mut found: Vec<String> = Vec::new();
    for i in 0..bytes.len() {
        if bytes[i] != b'$' {
            continue;
        }
        if i >= 1 && is_hex_or_word(bytes[i - 1]) {
            continue;
        }
        let mut end = i + 1;
        while end < bytes.len() && is_hex(bytes[end]) {
            end += 1;
        }
        if end == i + 1 || bytes.get(end).is_some_and(|b| *b == b'_') {
            continue;
        }
        let token = src[i..end].to_ascii_lowercase();
        if !found.contains(&token) {
            found.push(token);
        }
    }
    found
}

/// How far the page-6 dispatch channel explains the kernel calls of a tape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairingMeasure {
    /// Kernel events counted.
    pub kernels: usize,
    /// A same-slot dispatch read precedes the call inside its own frame bucket.
    pub same_bucket: usize,
    /// The nearest preceding read of that slot sits one bucket earlier: the
    /// frame boundary cut one logical tick in two (P5b50 §4, P5b55 §4).
    pub previous_bucket: usize,
    /// The nearest preceding read is further back than that.
    pub further_bucket: usize,
    /// No earlier read of that slot exists at all.
    pub without_read: usize,
}

impl PairingMeasure {
    /// Calls the channel cannot pair with a dispatch read, either because none
    /// precedes the call or because the nearest one is too far back to be
    /// believed as the same chain.
    pub fn unexplained(&self) -> usize {
        self.further_bucket + self.without_read
    }
}

/// One kernel call the dispatch channel does not explain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnexplainedKernel {
    /// Its position on the shared `@n` line.
    pub ordinal: u64,
    /// Its frame bucket.
    pub frame: u64,
    /// Its slot.
    pub slot: u8,
}

/// How far back the nearest earlier same-slot dispatch read of a kernel call is,
/// in frame buckets. `None`: the slot has no earlier read at all.
fn pair_against_reads(kernel: &crate::trace::FlowKernel, reads: &[(u64, u64)]) -> Option<i64> {
    let index = reads.partition_point(|(ordinal, _)| *ordinal < kernel.ordinal);
    let (_, frame) = index.checked_sub(1).map(|i| reads[i])?;
    Some(kernel.frame as i64 - frame as i64)
}

/// Every slot's dispatch reads, as `(ordinal, frame bucket)` ascending. Built
/// once per tape: the pairing walks 1,623 kernel calls and must not re-scan
/// 6,000 buckets for each of them.
fn reads_by_slot(
    rows: &[crate::trace::IndexRow],
) -> std::collections::BTreeMap<u8, Vec<(u64, u64)>> {
    let mut by_slot: std::collections::BTreeMap<u8, Vec<(u64, u64)>> =
        std::collections::BTreeMap::new();
    for row in rows {
        for read in &row.reads {
            by_slot
                .entry(read.slot)
                .or_default()
                .push((read.ordinal, row.frame));
        }
    }
    for reads in by_slot.values_mut() {
        reads.sort_unstable();
    }
    by_slot
}

/// Pair every kernel call with the nearest *earlier* same-slot dispatch read on
/// the shared `@n` line.
///
/// Whether a pairing exists is decided on ordinals only; frame buckets are
/// reported, never used to decide. A logical tick cut by a vblank boundary puts
/// the dispatch read in the previous bucket, and a bucket-only test would read
/// that as a kernel call with no dispatch at all (P5b50 §4 measured the cut,
/// P5b55 §4 measured how many pairs it produces).
pub fn kernel_dispatch_pairing(
    kernels: &[crate::trace::FlowKernel],
    rows: &[crate::trace::IndexRow],
) -> PairingMeasure {
    let by_slot = reads_by_slot(rows);
    let empty: Vec<(u64, u64)> = Vec::new();
    let mut measure = PairingMeasure::default();
    for kernel in kernels {
        measure.kernels += 1;
        let reads = by_slot.get(&kernel.slot).unwrap_or(&empty);
        match pair_against_reads(kernel, reads) {
            None => measure.without_read += 1,
            Some(0) => measure.same_bucket += 1,
            Some(1) => measure.previous_bucket += 1,
            Some(_) => measure.further_bucket += 1,
        }
    }
    measure
}

/// The kernel calls [`kernel_dispatch_pairing`] cannot explain, so that a witness
/// can show its emptiness rather than assert it.
pub fn unexplained_kernels(
    kernels: &[crate::trace::FlowKernel],
    rows: &[crate::trace::IndexRow],
) -> Vec<UnexplainedKernel> {
    let by_slot = reads_by_slot(rows);
    let empty: Vec<(u64, u64)> = Vec::new();
    let mut unexplained = Vec::new();
    for kernel in kernels {
        let reads = by_slot.get(&kernel.slot).unwrap_or(&empty);
        let explained =
            pair_against_reads(kernel, reads).is_some_and(|delta| (0..=1).contains(&delta));
        if !explained {
            unexplained.push(UnexplainedKernel {
                ordinal: kernel.ordinal,
                frame: kernel.frame,
                slot: kernel.slot,
            });
        }
    }
    unexplained
}

/// The module that hosts [`ROM_CLAIMS`] itself.
pub const LEDGER_MODULE: &str = "golden_audit";

/// Rows whose only citation is the ledger's own text.
///
/// Naming them is the point: a self-hosted row satisfies its own
/// [`RomFinding::RowWithoutCitation`] and [`RomFinding::TokenCitedNowhere`] checks,
/// so for those rows the ledger is a register, not a witness. The count is pinned
/// in `tests/attribution_audit.rs` so the exemption cannot quietly grow, and the
/// citation-without-a-row scan (the direction that catches a *new* unregistered
/// citation) is unaffected: it never reads the ledger's own token lists as
/// permission to cite.
pub fn ledger_self_hosted_rows(claims: &[RomClaim], snapshot: &[SourceFile]) -> Vec<&'static str> {
    let mut hosted = Vec::new();
    for claim in claims {
        if claim.cited_in != LEDGER_MODULE {
            continue;
        }
        let cited_elsewhere = snapshot.iter().any(|(module, src)| {
            *module != LEDGER_MODULE && claim.tokens.iter().any(|token| cites_token(src, token))
        });
        if !cited_elsewhere {
            hosted.push(claim.station);
        }
    }
    hosted
}

// ===========================================================================
// P5c29 — the parameter as the machine holds it: a cell whose content is the
// last write, which the kernel reads and leaves alone.
// ===========================================================================
//
// P5b71 asked what value the motion kernel is actually handed, and answered it
// write by write: across four bands every kernel read is the value that slot's
// last parameter write produced, 15,163 reads with no exception. Two things
// follow for a model, and they are the only two this batch lands.
//
// 1. The parameter is an ordinary overwritable quantity: the cell holds the last
//    write's result, and the kernel neither consumes nor adjusts it. The domain
//    layer therefore has no business keeping a parameter cell of its own, and
//    [`crate::motion`] does not: a [`crate::motion::Move`] carries its distance
//    in as a value and nothing reads it back out.
//    [`distance_cell_findings`] makes that shape a check rather than a comment.
// 2. A write is not an event the kernel owes anything to, and a read is not a
//    consumption of one: 69 writes from the table-load station sit behind 612
//    kernel reads in the window (`D-3`). "Load then move" as a paired, once-each
//    step is not what the band shows.
//
// What P5b71 hands over *cannot* be modelled, and the rows below say so in the
// register rather than in a commit message: window atomicity is refuted (56
// same-window repeat writes across four bands, one of which loads 4 and clears
// it on the next event), "the parameter changed between windows" is refuted for
// the index byte (78 same-window changes), and the one-per-window kernel
// property is a bracket-stack reading this crate is not allowed to rebuild —
// rebuilding open/close brackets would model the scanner, which the crate's
// standing ruling refuses. None of it touches who decides a handler runs:
// `R-MOVE-2`/`R-MOVE-3` stay unnamed and no phase reaches [`crate::Game::tick`].
//
// One correction belongs to this block, because the batch that needed it is the
// batch that found it: `PARAM_LOAD_SITES_BAND0` counts writes of the **arm byte**
// `$4a,x` — P5b51's own subject — not of the distance parameter. The distance
// parameter's roster is the `we` channel P5b53 §3 C1 publishes (19 stations,
// 879 writes, 0 off-roster), and that roster is what [`DIST_READ_ROWS`] and
// `tests/distance_channel_state.rs` speak about.

/// A kernel call whose parameter cannot be traced back to a hooked write.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UntracedKernel {
    /// Position on the shared `@n` line.
    pub ordinal: u64,
    /// Frame bucket the event was recorded in.
    pub frame: u64,
    /// Slot the kernel ran for.
    pub slot: usize,
    /// The distance the event carries.
    pub dist: u8,
}

/// A kernel call whose parameter is not the value its slot last had written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KernelReadMismatch {
    /// Position on the shared `@n` line.
    pub ordinal: u64,
    /// Frame bucket of the kernel event.
    pub frame: u64,
    /// Slot the kernel ran for.
    pub slot: usize,
    /// The distance the event carries.
    pub dist: u8,
    /// The station of the last prior write to that slot's parameter.
    pub writer_site: String,
    /// That write's position on the `@n` line.
    pub writer_ordinal: u64,
    /// The value that write left in the cell.
    pub written: u8,
}

/// Two kernel calls on one slot with no hooked parameter write between them.
///
/// The pair is the unit of the completeness reading: if some writer the channel
/// does not carry had touched the cell in between, `held` would be false.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KernelReadGap {
    /// The earlier call's ordinal.
    pub from: u64,
    /// The later call's ordinal.
    pub to: u64,
    /// Slot both calls ran for.
    pub slot: usize,
    /// Whether the distance the later call carries is the one the earlier call
    /// carried.
    pub held: bool,
    /// Whether the angle changed over the same stretch. This contract carries no
    /// write events for the angle — the `we` roster covers the distance family
    /// only — so this is the half of the pair that is *expected* to move, and it
    /// is what keeps the `held` count from being a tautology about a frozen tape.
    /// P5b73 measures those angle writers upstream (θ is loaded independently of
    /// `d`, is rewritten 1..5 times inside one journey, and can even jump back
    /// `A -> B -> A`), so "no write channel" is a statement about the contract's
    /// fields, not about the machine.
    pub angle_moved: bool,
}

/// A kernel call for a slot the domain model does not have.
///
/// The modelled roster is [`crate::EntityTable::COUNT`] slots, and the last-write
/// statement is licensed for exactly those: P5b72 measures kernel calls for slots
/// 7/12/56 on bands 1/2/3 (172 of them, band 2 two of them with `d == 192`) that
/// have no same-slot writer in the distance family, so for those slots there is no
/// "last write" to compare against. Recording them is the honest reading: indexing
/// a seven-entry table with them would either panic or, worse, fold them onto a
/// modelled slot and silently invent an attribution.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OutOfModelKernel {
    /// Position on the shared `@n` line.
    pub ordinal: u64,
    /// Frame bucket of the kernel event.
    pub frame: u64,
    /// Slot the kernel ran for, past the modelled roster.
    pub slot: usize,
    /// The distance the event carries.
    pub dist: u8,
}

/// One station's share of the kernel reads it accounts for.
pub type KernelWriterCensus = (String, usize);

/// What the golden's two channels say about the kernel's parameter reads.
#[derive(Clone, Debug, Default)]
pub struct KernelReadReport {
    /// Kernel calls examined.
    pub kernels: usize,
    /// Calls with no prior write to that slot at all.
    pub untraced: Vec<UntracedKernel>,
    /// Calls reading something other than the last write's result.
    pub mismatches: Vec<KernelReadMismatch>,
    /// Read-to-read gaps with no hooked write between them.
    pub gaps: Vec<KernelReadGap>,
    /// Per-station census of the writes that kernel calls actually read, most
    /// frequent first, ties broken by label.
    pub writers: Vec<KernelWriterCensus>,
    /// Kernel calls for a slot past the modelled roster, ordinal order. They are
    /// counted in [`KernelReadReport::kernels`] and excluded from every other
    /// class: see [`OutOfModelKernel`].
    pub out_of_model: Vec<OutOfModelKernel>,
    /// Writes to a slot past the modelled roster. Tracked as a count only: the
    /// census of writing stations is a seven-slot reading, and a wider roster
    /// would change what the census means rather than add a row to it.
    pub out_of_model_writes: usize,
}

impl KernelReadReport {
    /// Kernel calls that are neither untraced, mismatched, nor past the slot
    /// roster: the calls the last-write statement actually reached.
    #[must_use]
    pub fn traced(&self) -> usize {
        self.kernels - self.untraced.len() - self.mismatches.len() - self.out_of_model.len()
    }

    /// Gaps whose distance held across them.
    #[must_use]
    pub fn held_gaps(&self) -> usize {
        self.gaps.iter().filter(|g| g.held).count()
    }

    /// Gaps whose angle moved across them, the live half of the same pair.
    #[must_use]
    pub fn angle_moved_gaps(&self) -> usize {
        self.gaps.iter().filter(|g| g.angle_moved).count()
    }
}

/// Recompute what each kernel call read, from the golden's own two channels.
///
/// Per slot, events are walked in `@n` order — never by frame bucket, which
/// splits one logical chain across two buckets (P5b50, and the 22 cases P5b55
/// lists as false absences when buckets are used as the pairing key). A kernel
/// call is explained by the last write to the same slot before it; a call with
/// no such write is [`KernelReadReport::untraced`], not a silent zero.
///
/// Input order is not assumed: both slices are re-sorted by ordinal here.
pub fn kernel_distance_reads(kernels: &[FlowKernel], writes: &[LoadWrite]) -> KernelReadReport {
    let slots = crate::EntityTable::COUNT;
    let mut report = KernelReadReport {
        kernels: kernels.len(),
        ..Default::default()
    };
    let mut kernel_order: Vec<usize> = (0..kernels.len()).collect();
    kernel_order.sort_by_key(|&i| kernels[i].ordinal);

    let mut writers: Vec<KernelWriterCensus> = Vec::new();
    let mut last_write: Vec<Option<(u8, String, u64)>> = vec![None; slots];
    let mut prev_kernel: Vec<Option<(u64, u8, u8)>> = vec![None; slots];
    let mut wrote_since = vec![false; slots];
    let mut ordered: Vec<usize> = (0..writes.len()).collect();
    ordered.sort_by_key(|&i| writes[i].ordinal);
    let mut cursor = 0usize;

    for &k in &kernel_order {
        let kernel = &kernels[k];
        let slot = usize::from(kernel.slot);
        // The drain comes before the roster guard: a write happened at its place
        // on the ordinal line whether or not this call can be attributed, and a
        // later in-roster call must see the same history.
        while cursor < ordered.len() && writes[ordered[cursor]].ordinal < kernel.ordinal {
            let w = &writes[ordered[cursor]];
            let slot = usize::from(w.slot);
            if slot >= slots {
                // Past the roster: consumed so the cursor keeps moving, but it
                // feeds no slot's state.
                report.out_of_model_writes += 1;
                cursor += 1;
                continue;
            }
            last_write[slot] = Some((w.post, w.site.clone(), w.ordinal));
            wrote_since[slot] = true;
            cursor += 1;
        }
        if slot >= slots {
            report.out_of_model.push(OutOfModelKernel {
                ordinal: kernel.ordinal,
                frame: kernel.frame,
                slot,
                dist: kernel.dist,
            });
            continue;
        }
        match &last_write[slot] {
            None => report.untraced.push(UntracedKernel {
                ordinal: kernel.ordinal,
                frame: kernel.frame,
                slot,
                dist: kernel.dist,
            }),
            Some((written, site, site_ordinal)) => {
                if *written != kernel.dist {
                    report.mismatches.push(KernelReadMismatch {
                        ordinal: kernel.ordinal,
                        frame: kernel.frame,
                        slot,
                        dist: kernel.dist,
                        writer_site: site.clone(),
                        writer_ordinal: *site_ordinal,
                        written: *written,
                    });
                }
                match writers.iter_mut().find(|(name, _)| name == site) {
                    Some(row) => row.1 += 1,
                    None => writers.push((site.clone(), 1)),
                }
            }
        }
        if let Some((from, prev_theta, prev_dist)) = prev_kernel[slot] {
            // The gap is the stretch with nothing written in between: that is
            // the only interval over which the channel licenses saying the cell
            // could not have moved.
            if !wrote_since[slot] {
                report.gaps.push(KernelReadGap {
                    from,
                    to: kernel.ordinal,
                    slot,
                    held: prev_dist == kernel.dist,
                    angle_moved: prev_theta != kernel.theta,
                });
            }
        }
        prev_kernel[slot] = Some((kernel.ordinal, kernel.theta, kernel.dist));
        wrote_since[slot] = false;
    }
    writers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    report.writers = writers;
    report
}

/// Something the kernel/parameter chain does not explain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistanceReadFinding {
    /// A kernel call whose slot had never had the parameter written.
    KernelUntraced {
        /// Position on the `@n` line.
        ordinal: u64,
        /// Slot.
        slot: usize,
        /// The distance it carries.
        dist: u8,
    },
    /// A kernel call reading something other than the last write's result.
    KernelReadMismatch {
        /// Position on the `@n` line.
        ordinal: u64,
        /// Slot.
        slot: usize,
        /// The distance the call carries.
        dist: u8,
        /// The value the last write left in the cell.
        written: u8,
        /// The station that left it there.
        site: String,
    },
    /// A kernel call for a slot the seven-slot model does not have, so the
    /// last-write statement does not reach it. Not a violation of the reading:
    /// a scope breach, loud instead of silent.
    KernelOutsideModel {
        /// Position on the `@n` line.
        ordinal: u64,
        /// Slot, past [`crate::EntityTable::COUNT`].
        slot: usize,
        /// The distance it carries.
        dist: u8,
    },
    /// The distance moved between two calls with no hooked write between them:
    /// either an unhooked writer exists, or the channel dropped a write.
    DistanceMovedOverGap {
        /// The earlier call.
        from: u64,
        /// The later call.
        to: u64,
        /// Slot.
        slot: usize,
        /// Distance at the earlier call.
        before: u8,
        /// Distance at the later call.
        after: u8,
    },
}

/// The verdict over one [`KernelReadReport`].
///
/// The gap half needs the kernel events themselves, because a report records that
/// a gap exists, not the bytes at its ends. An empty result is what this crate
/// reports for the live golden; each class has its own planted fixture in
/// `tests/distance_channel_state.rs`, so removing a class from this function
/// reddens that fixture and nothing else.
///
/// **A coupling worth naming rather than hiding** — the same kind of derived
/// dependency P5c28 registered for the census rates: once every read is
/// consistent with the last write, a gap that did not hold *is* a mismatch,
/// because the cell was not written in between and so the byte the later call
/// carries differs from the same written value. `DistanceMovedOverGap` therefore
/// adds no detection power over `KernelReadMismatch`. It exists because what it
/// states is about a stretch of the execution line — no unhooked writer over it —
/// which a per-event class cannot express, and the fixture says so by expecting
/// both.
#[must_use]
pub fn distance_read_findings(
    report: &KernelReadReport,
    kernels: &[FlowKernel],
) -> Vec<DistanceReadFinding> {
    let mut findings = Vec::new();
    for kernel in &report.out_of_model {
        findings.push(DistanceReadFinding::KernelOutsideModel {
            ordinal: kernel.ordinal,
            slot: kernel.slot,
            dist: kernel.dist,
        });
    }
    for kernel in &report.untraced {
        findings.push(DistanceReadFinding::KernelUntraced {
            ordinal: kernel.ordinal,
            slot: kernel.slot,
            dist: kernel.dist,
        });
    }
    for mismatch in &report.mismatches {
        findings.push(DistanceReadFinding::KernelReadMismatch {
            ordinal: mismatch.ordinal,
            slot: mismatch.slot,
            dist: mismatch.dist,
            written: mismatch.written,
            site: mismatch.writer_site.clone(),
        });
    }
    for gap in report.gaps.iter().filter(|gap| !gap.held) {
        let at = |ordinal: u64| {
            kernels
                .iter()
                .find(|kernel| kernel.ordinal == ordinal && usize::from(kernel.slot) == gap.slot)
                .map_or(0, |kernel| kernel.dist)
        };
        findings.push(DistanceReadFinding::DistanceMovedOverGap {
            from: gap.from,
            to: gap.to,
            slot: gap.slot,
            before: at(gap.from),
            after: at(gap.to),
        });
    }
    findings
}

/// How kernel calls sit inside the recorder's frame buckets.
///
/// A bucket is a container, not an execution unit (see
/// [`crate::trace::FlowKernel::frame`]), so this is a statement about the
/// channel's population. It is registered next to [`DIST_READ_ROWS`] row `D-5`
/// precisely because it is *not* the window statement: a window can straddle two
/// buckets (P5b50), so the two counts are independent, and the weaker one must
/// never be quoted in place of the stronger one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelBucketCensus {
    /// Buckets holding at least one kernel call.
    pub buckets: usize,
    /// Highest number of calls one slot has inside one bucket.
    pub max_per_slot: usize,
    /// `(bucket, slot)` pairs holding more than one call.
    pub slot_repeats: usize,
    /// Buckets holding calls for more than one slot.
    pub multi_slot_buckets: usize,
}

/// Count kernel calls per frame bucket, and per slot inside a bucket.
#[must_use]
pub fn kernel_bucket_census(kernels: &[FlowKernel]) -> KernelBucketCensus {
    let mut per_cell: BTreeMap<(u64, usize), usize> = BTreeMap::new();
    let mut frames: BTreeSet<u64> = BTreeSet::new();
    for kernel in kernels {
        *per_cell
            .entry((kernel.frame, usize::from(kernel.slot)))
            .or_insert(0) += 1;
        frames.insert(kernel.frame);
    }
    let mut census = KernelBucketCensus {
        buckets: frames.len(),
        ..Default::default()
    };
    for count in per_cell.values() {
        census.max_per_slot = census.max_per_slot.max(*count);
        if *count > 1 {
            census.slot_repeats += 1;
        }
    }
    census.multi_slot_buckets = frames
        .iter()
        .filter(|frame| {
            per_cell
                .iter()
                .filter(|((seen, _), _)| seen == *frame)
                .count()
                > 1
        })
        .count();
    census
}

/// First and last station label of the motion kernel's published span, as the
/// page-6 ledger row records it (`ROM_CLAIMS`, re-derived from the ROM by
/// `tools/dis_span.js`). Labels are compared as numbers, never as text.
pub const KERNEL_SPAN: (&str, &str) = ("ph$09e38", "ph$09e90");

/// A station label as the number it names, or `None` when it is not a `ph$`
/// label. A machine address used to key a published count, not a domain input.
#[must_use]
pub fn station_label(label: &str) -> Option<u32> {
    let digits = label.strip_prefix("ph$")?;
    u32::from_str_radix(digits, 16).ok()
}

/// Writes whose station label falls inside [`KERNEL_SPAN`].
///
/// The motion kernel reads the distance parameter and — if the roster is what
/// the forensic line says it is — never writes it. This counts the writes that
/// would refute that, and an empty result is the reading the batch reports. It
/// is a *negative* witness with a named limit: it can only see writes the channel
/// carries, so its strength is the roster's completeness (P5b53 §3 C7's chain
/// identity), which this crate cites and does not re-derive.
#[must_use]
pub fn writes_inside_kernel_span(writes: &[LoadWrite]) -> Vec<&LoadWrite> {
    let (first, last) = KERNEL_SPAN;
    let (first, last) = (station_label(first), station_label(last));
    writes
        .iter()
        .filter(|w| match (station_label(&w.site), first, last) {
            (Some(value), Some(first), Some(last)) => value >= first && value <= last,
            _ => false,
        })
        .collect()
}

/// Domain modules that must not hold a per-slot distance cell.
pub const DISTANCE_CELL_MODULES: [&str; 2] = ["motion", "param"];

/// The one module whose job it is to *hold* the distance byte (R-DIST-1).
/// Checked by [`distance_home_findings`], which pairs with
/// [`DISTANCE_CELL_MODULES`]: that list says where the cell must not be, this one
/// says where it must be.
pub const DISTANCE_CELL_HOME: &str = "distcell";

/// How the "no parameter cell" shape can be broken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistanceCellFinding {
    /// A scanned module holds a byte array indexed by slot.
    SlotIndexedBytes {
        /// The module.
        module: String,
        /// The field or local the declaration names, best effort.
        binding: String,
    },
    /// A scanned module declares a method that reads or writes distance state.
    DistanceAccessor {
        /// The module.
        module: String,
        /// The owning type.
        type_name: String,
        /// The method.
        method: String,
    },
    /// Neither module was in the snapshot, so a silence would have been vacuous.
    EmptyScan,
}

/// Words that would name a distance accessor on one of the motion types.
const DISTANCE_WORDS: [&str; 3] = ["dist", "distance", "parameter"];

/// Types whose method surface is scanned for a distance accessor.
const DISTANCE_CELL_TYPES: [&str; 6] = [
    "MotionTable",
    "MotionCounts",
    "Step",
    "Move",
    "ParamArm",
    "SlotArm",
];

/// Check that the domain layer still models distance as an input value.
///
/// The claim is narrow and structural: nothing in [`DISTANCE_CELL_MODULES`]
/// stores one distance byte per slot, and none of the motion or parameter types
/// exposes a method that names one. Comments and string literals are stripped
/// first, so prose about the parameter is not evidence — which is also why a
/// comment mentioning the forbidden shape stays silent (a fixture for exactly
/// that silence is pinned in `tests/distance_channel_state.rs`).
///
/// It proves no behaviour: the golden leg of the same property is
/// [`kernel_distance_reads`].
#[must_use]
pub fn distance_cell_findings(snapshot: &[SourceFile]) -> Vec<DistanceCellFinding> {
    let mut findings = Vec::new();
    let mut scanned = 0usize;
    for (module, src) in snapshot {
        if !DISTANCE_CELL_MODULES.contains(module) {
            continue;
        }
        scanned += 1;
        // Comments and literals go first — prose about the parameter is not a
        // field — and whitespace goes second, so a declaration spaced any way at
        // all still matches. The scan keys on the slot-count *constant*, not on
        // its value: a hand-written `[u8; 7]` would not be caught here.
        let stripped = strip_comments_and_literals(src);
        let code: String = stripped.chars().filter(|c| !c.is_whitespace()).collect();
        for needle in ["[u8;crate::EntityTable::COUNT]", "[u8;EntityTable::COUNT]"] {
            for (pos, _) in code.match_indices(needle) {
                let binding = code[..pos]
                    .rsplit([';', '{', '}'])
                    .next()
                    .unwrap_or_default()
                    .to_string();
                findings.push(DistanceCellFinding::SlotIndexedBytes {
                    module: (*module).to_string(),
                    binding,
                });
            }
        }
        for type_name in DISTANCE_CELL_TYPES {
            for method in impl_method_names(src, type_name) {
                // Snake-case segments, matched whole: `load_d` is not a distance
                // accessor, `distance_of` is, and neither is a method that merely
                // mentions one inside a longer word.
                if method.name.split('_').any(|segment| {
                    DISTANCE_WORDS
                        .iter()
                        .any(|word| segment.eq_ignore_ascii_case(word))
                }) {
                    findings.push(DistanceCellFinding::DistanceAccessor {
                        module: (*module).to_string(),
                        type_name: (*type_name).to_string(),
                        method: method.name,
                    });
                }
            }
        }
    }
    if scanned == 0 {
        findings.push(DistanceCellFinding::EmptyScan);
    }
    findings
}

/// The modules allowed to hold a slot-indexed byte table *named after the
/// distance parameter* (P5c34 ⑧, the shape half of `R-DIST-1`).
///
/// Exactly two, for two different reasons. `distcell` is the model's **carrier**:
/// one byte per slot that only a handed-over write event changes. `trace` parses
/// the tape's own per-slot byte, which is a *reading* of the machine's cell and
/// not a second carrier — `R-MOVE-1` still takes its `d` from there as an input
/// value, which is what [`DISTANCE_CELL_MODULES`] protects. Anything else in the
/// crate that grows such a table is a finding, including in a module written
/// tomorrow: the closed world is the module list the caller hands in, and the
/// `tests/golden_audit.rs` census test is what forces a new module into it.
///
/// Like every name census this has a named limit: it keys on a binding that
/// *names* the parameter. A second table called something else would slip past
/// this scan — for `motion` and `param` the module-keyed [`distance_cell_findings`]
/// is name-agnostic, and everywhere else the backstop is the register row a batch
/// has to edit, not this scan.
pub const DISTANCE_TABLE_HOME_MODULES: [&str; 2] = ["distcell", "trace"];

/// Declaration spellings of a byte table indexed by slot: plain and
/// `Option`-wrapped, with and without the crate-qualified constant. Whitespace is
/// removed before matching, so any spacing of the declaration still hits.
const SLOT_BYTE_TABLE_NEEDLES: [&str; 6] = [
    "[u8;crate::EntityTable::COUNT]",
    "[u8;EntityTable::COUNT]",
    "[Option<u8>;crate::EntityTable::COUNT]",
    "[Option<u8>;EntityTable::COUNT]",
    "[Option<u8>;crate::SLOT_COUNT]",
    "[Option<u8>;SLOT_COUNT]",
];

/// How the "one carrier, one home" shape can be broken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistanceHomeFinding {
    /// A module outside the two homes declares a slot-indexed byte table whose
    /// binding names the parameter.
    SecondHome {
        /// The module that grew it.
        module: String,
        /// The binding the declaration names, best effort.
        binding: String,
    },
    /// The carrier is compiled but no longer holds the table, so the rule has
    /// become prose about a variable nobody declares.
    CarrierWithoutTable {
        /// The carrier module.
        module: String,
    },
    /// The carrier module was not in the snapshot, so a silence would have been
    /// vacuous.
    CarrierNotInSnapshot,
}

/// Check that the model's distance byte lives in exactly one named place.
///
/// Pairs with [`distance_cell_findings`], which keeps the *other* two modules —
/// the motion kernel and the residency rule — free of any such table so that
/// `R-MOVE-1` still treats `d` as an input value and `R-PARAM-1` still has no
/// clock. Together they are the shape half of `R-DIST-1`; the behavioural half is
/// the differential legs in `tests/model_vs_trace.rs`, which is where a decay
/// would actually be caught.
#[must_use]
pub fn distance_home_findings(snapshot: &[SourceFile]) -> Vec<DistanceHomeFinding> {
    let mut findings = Vec::new();
    let mut carrier_seen = false;
    let mut carrier_tables = 0usize;
    for (module, src) in snapshot {
        let stripped = strip_comments_and_literals(src);
        let code: String = stripped.chars().filter(|c| !c.is_whitespace()).collect();
        let mut tables = 0usize;
        for needle in SLOT_BYTE_TABLE_NEEDLES {
            for (pos, _) in code.match_indices(needle) {
                let binding = code[..pos]
                    .rsplit([';', '{', '}'])
                    .next()
                    .unwrap_or_default()
                    .to_string();
                // Whitespace is already gone, so a struct field's binding text
                // reads `pubdistance:`: drop the colon a struct field leaves
                // behind, keep the trailing identifier, and drop a `pub` prefix
                // before the per-word comparison.
                let tail: String = binding
                    .trim_end_matches(':')
                    .chars()
                    .rev()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                let name = tail.strip_prefix("pub").unwrap_or(&tail);
                let names_parameter = name.split('_').any(|segment| {
                    DISTANCE_WORDS
                        .iter()
                        .any(|word| segment.eq_ignore_ascii_case(word))
                });
                if !names_parameter {
                    continue;
                }
                tables += 1;
                if !DISTANCE_TABLE_HOME_MODULES.contains(module) {
                    findings.push(DistanceHomeFinding::SecondHome {
                        module: (*module).to_string(),
                        binding,
                    });
                }
            }
        }
        if *module == DISTANCE_CELL_HOME {
            carrier_seen = true;
            carrier_tables = tables;
        }
    }
    if !carrier_seen {
        findings.push(DistanceHomeFinding::CarrierNotInSnapshot);
    } else if carrier_tables == 0 {
        findings.push(DistanceHomeFinding::CarrierWithoutTable {
            module: DISTANCE_CELL_HOME.to_string(),
        });
    }
    findings
}

/// The parameter readings P5c29 registers, in the shape
/// [`PARAM_LIFECYCLE_ROWS`] uses and [`lifecycle_findings`] checks.
pub const DIST_READ_ROWS: &[LifecycleRow] = &[
    LifecycleRow {
        id: "D-1",
        behaviour: "every kernel call is handed the value its slot's last parameter \
                    write produced: 1620 of 1620 calls in the published window and 1623 of \
                    1623 over the whole tape, 0 calls with no prior write, 0 mismatches; \
                    the forensic line's four-band form of the same statement is 15,163 reads \
                    and 0 exceptions",
        band: "band 0 (`tape_play1`), recomputed here from `tapes/trace_play1_v6.jsonl` over \
               the `mev` and `we` channels; bands 1/2/3 have no golden in `tapes/`, so their \
               half of the reading is cited, never measured",
        citation: "P5b71 §2 (kernel reads the last write, 15163 / 0), P5b53 §3 C1 (the `we` \
                   roster this recomputation re-derives)",
        status: RowStatus::Modelled { by: "motion::Move" },
    },
    LifecycleRow {
        id: "D-2",
        behaviour: "the kernel reads the cell and leaves it alone: 0 of 879 window writes come \
                    from a station inside the kernel's published span, and across the 808 \
                    read-to-read gaps with no hooked write between them the byte never moved \
                    (808 held, 0 moved) while the angle — a byte this contract carries no write \
                    events for, though P5b73 measures its writers upstream and independently of \
                    the distance loads — moved in 14 of the same gaps",
        band: "band 0 (`tape_play1`, window f3227..5599 and its whole-tape superset)",
        citation: "P5b71 §2 (reads, does not consume), P5b53 §3 C7 (the chain identity that \
                   makes the roster's completeness somebody's reading and not this crate's), \
                   ROM_CLAIMS for the span",
        status: RowStatus::Modelled {
            by: "distcell::DistanceCells",
        },
    },
    LifecycleRow {
        id: "D-3",
        behaviour: "one write feeds many reads: the table-load station wrote the parameter 69 \
                    times in the window and is the station behind 612 kernel reads, while the \
                    halving station wrote 724 times whole-tape and backs 721; seven stations \
                    account for all 1620 reads in the window, where 18 wrote the byte",
        band: "band 0 (window f3227..5599); the same cut on the whole tape moves only the \
               halving station, 721 to 724",
        citation: "P5b71 §4 (self 41.5% / same-handler 58.1% / cross-handler 59 of 15,163), \
                   P5b13 §4 h2 row (the 69-write table load)",
        status: RowStatus::Unmodelled {
            why_not: "the pairing this would need is a station-to-handler map, and the \
                      station-side half of it is dispatch territory (unnamed R-MOVE-2); the \
                      reuse ratio has no modelled counterpart either: R-DIST-1 (P5c34) owns the \
                      byte but says nothing about which station fed it",
            closes: ClosingRef::Requirement("A-6"),
        },
    },
    LifecycleRow {
        id: "D-4",
        behaviour: "an execution window is not an atomic writer-and-consumer of the parameter: \
                    the same family written twice inside one window happens 56 times across the \
                    four bands (i43 0/48/3/30, ang 0/0/3/1, dist 1/0/1/0), including one window \
                    that loads 4 and clears it to 0 on the next event",
        band: "all four bands, cited; this crate has no bracket reader and does not re-derive \
               any of it",
        citation: "P5b71 §不可交 (the refutation of the atomic reading, with its T3a table and \
                   the f3315 example)",
        status: RowStatus::Unmodelled {
            why_not: "it refutes a shape rather than supplying one, and the shape it refutes is \
                      the one a queue-per-window model would silently assume; the register keeps \
                      it open so the assumption has to be argued against this row, not around it",
            closes: ClosingRef::Reading(
                "the same 56 rows restated station by station inside their brackets, which would \
                 say which of the two writes the kernel read instead of both being in one window",
            ),
        },
    },
    LifecycleRow {
        id: "D-5",
        behaviour: "at most one kernel call per execution window: of 15,163 windows containing a \
                    kernel, none contains two (the distribution is 0/1 with no third bucket). \
                    What this crate measures instead is weaker and independent: on band 0 no \
                    slot is solved twice inside one frame bucket (0 buckets with two, maximum 1 \
                    per slot per bucket, 581 buckets hold more than one slot's call)",
        band: "four bands for the bracket reading; band 0 for the frame-bucket reading, which \
               is a container reading about the channel and not about windows",
        citation: "P5b71 §1 (15163 windows, 0/1 distribution)",
        status: RowStatus::Unmodelled {
            why_not: "the bucket count neither implies nor is implied by the window count — a \
                      window can straddle a bucket boundary (P5b50) — so landing the bucket count \
                      as a rule would pass off the weaker statement for the stronger one, and \
                      rebuilding the brackets to land the stronger one would model the scanner",
            closes: ClosingRef::Reading(
                "a bracket-stack reader in Rust, which the standing ruling on 6502 scanners \
                 refuses until somebody rules otherwise in the contract document",
            ),
        },
    },
    LifecycleRow {
        id: "D-6",
        behaviour: "the parameter's write roster is closed on band 0: 879 writes at 19 stations \
                    whole-tape, 869 of them inside the window at 18 stations, 0 off-roster, and \
                    11 of the 18 stations never become the value a kernel reads. The \
                    cross-family variant-addressed station P5b70 flags by name writes seven \
                    times only, all at frame 4, one slot each, every one `ff -> 00`: that is \
                    row L-10's boot fill seen from the write channel, which is why it backs no \
                    kernel read",
        band: "band 0 (`tape_play1`): whole tape for the 879/19 roster, the published window \
               f3227..5599 for the 869/18 cut and for the read census",
        citation: "P5b53 §3 C1 (19 stations / 879 writes / 0 off-roster) and its §3 C7 chain \
                   identity, P5b70 §口径 (that station is a cross-family indexed site, so its \
                   family label is a first sighting, not a membership), P5b8 §2 (the frame-4 \
                   fill, seen there from the frame end and here from the write side)",
        status: RowStatus::Unmodelled {
            why_not: "a census, not a behaviour: it is registered so that the per-station \
                      numbers quoted from P5b13/P5b51 are compared against this roster and not \
                      against each other",
            closes: ClosingRef::Reading(
                "nothing closes it; its witness is the recomputation in \
                 `tests/distance_channel_state.rs`, and a future golden that moves the census is \
                 a finding for whoever reads it",
            ),
        },
    },
    LifecycleRow {
        id: "D-7",
        behaviour: "the range the last-write statement is licensed for: seven modelled slots. \
                    Inside the golden's recorded kernel range (`mev` starts at f3225) band 0 calls \
                    touch three of them (slots 0, 2, 3) and no recorded call or write falls past \
                    the roster. That silence is a statement about the recorder's range, not about \
                    the band: P5b72 measures **20 out-of-roster kernel calls on band 0 itself** \
                    (bands 1/3 20 each, band 2 112, 172 in all, band 2 two of them carrying \
                    d = 192) sitting in the prehistory the golden does not record, each with no \
                    same-slot writer in the distance family, so for those slots there is no last \
                    write to be equal to. The reader in this crate reports them \
                    (`KernelReadReport::out_of_model`) rather than indexing a seven-entry table",
        band: "band 0 (`tape_play1`): the in-roster half is recomputed here over the golden's \
               recorded range f3225..5599; the out-of-roster half is P5b72's reading over its own \
               full-flow archive, which includes the f<3225 prehistory `tapes/` does not carry \
               (bands 1/2/3 have no golden here at all), cited and never measured here",
        citation: "P5b72 §不可交 (slots 7/12/56 enter the kernel with no same-slot family writer; \
                   the reach is slots 0..6; P5b73 §口径 measures the same out-of-roster index set \
                   on the angle side, 20/20/112/20, which is why the guard here keys on the slot \
                   and not on the family), P5b74 §4 (the routing-index family is the other \
                   half of the licence: its writer slot domain stays inside 0..=6 on all four \
                   bands and its prehistory reads zero, so the bound the `rt`/`rd`/`rw`/`we` \
                   reader keeps in `trace::event_slot` has a witness of its own and is not \
                   borrowed from this row), P5b71 §2 for the in-roster statement",
        status: RowStatus::Unmodelled {
            why_not: "it bounds a statement rather than describing a behaviour, and the slots it \
                      bounds are outside the model: giving them a modelled counterpart would be \
                      inventing slots the domain model does not have and the contract does not \
                      carry. The guard exists so that landing a wider golden cannot quietly \
                      reinterpret them as seven slots",
            closes: ClosingRef::Reading(
                "a golden whose `mev` range starts before f3225 (band 0's own prehistory would \
                 already make the out-of-model class non-empty), or a golden for band 1/2/3 in \
                 `tapes/`; either turns the cited half of this row into a measurement",
            ),
        },
    },
    LifecycleRow {
        id: "D-8",
        behaviour: "the one pinned causal chain this crate has been handed runs **through the angle and not \
                    through this parameter**: flipping bit 7 of the routing byte at the page-12 decision \
                    station moves whether that scan opens a handler window, which moves whether the handler \
                    body's angle write executes, which moves the angle the next kernel entry reads. All six \
                    secondary differences P5b76 §6 attributes to `V_ang` carry d = 0, and P5b77 read \
                    the same chain in both directions on band 2 (angle 64 to 0, then 0 back to 64), so in \
                    every pinned case the flag reached the angle load and stopped there",
        band: "four bands, ten points, slots 0 and 1 — but only one of them measurable here. Band 0's \
               four points at slot 0 (P5b76 §8) have their input side re-derived from the `rw` \
               channel by `replayed_pre_byte`; bands 1/2/3 (P5b77) have no golden in `tapes/`, so even \
               their prior bytes are citations. The two kinds of reach stay in separate registers so a \
               cited byte can never be counted as a replayed one: [`INTERVENTION_LEGS`] replays, \
               [`INTERVENTION_CONTRASTS`] cites ([`tape_channel_for_band`])",
        citation: "P5b76 §4 (the legs), §6 (the six secondary differences, all d = 0), §8 (the \
                   reach, and that the level is L3 only inside it), §9 (routing a scan and entering the \
                   motion kernel are different conditions, with P5b57 for the tail that decides the kernel's \
                   entry); P5b77 §4 point 3 and §8 rules 2 and 3 (the same poke on bands 1/2/3 read in \
                   both directions on band 2, and its refusal to let the flag be read as reaching the \
                   distance)",
        status: RowStatus::Unmodelled {
            why_not: "the half of the chain that makes it causal sits on a station no channel \
                      this crate reads is hooked at, and rebuilding the bracket stack to reach it \
                      would model the scanner; landing the chain as a rule would also imply a \
                      dispatch timing, which `Game::tick()` still does not carry. What is \
                      registered is the reach and the negation: the flag reached the angle, not \
                      the distance, and `distance_cell_findings` sees no intervention effect",
            closes: ClosingRef::Reading(
                "a hook at the page-12 decision station, or P5b76's own next batch on who writes \
                 the flag; until then `tests/intervention_audit.rs` witnesses the input side and \
                 the shape, and keeps the routing side marked as cited",
            ),
        },
    },
    LifecycleRow {
        id: "D-9",
        behaviour: "the kernel's callers are **wider than the routed handlers**, so no reading of the \
                    form \"a handler holding a motion tail ran, therefore the kernel ran\" covers the \
                    calls this register is about: P5b91 §3 lists stack-return stations that sit inside no \
                    routed handler's entry routine (`triple_jsr_9fbf`, up to 905 events on one band, plus \
                    `slot_timer_clear_8397`, `slot_init_tail_b_cold_83de`, `pose7scale_a_87bf`), and the \
                    static question \"does this handler contain the motion tail\" has three mutually \
                    inconsistent answers — 29 routing indices by scanning idiom spans for `jsr $9E38`, 69 \
                    by walking linearly to the first `rts`, 7 by P5b9's dynamic reverse lookup — so neither \
                    static reading may be used to derive kernel entries. What this crate does instead is \
                    take the calls as they come: on band 0's golden every recorded entry is handed to the \
                    motion phase in stream order, and the census closes without residue — 1623 entries, 712 \
                    of them at `d == 0`, 911 steps opened and 911 closed (773 inside one frame, 138 cut by a \
                    frame boundary), 1822 write-backs = 2 x 911, `refused_write_backs == 0`, \
                    `stale_steps_closed == 0`. Nothing is filtered by caller, because the model has no \
                    caller to filter by, and nothing is added by the model, because it never moves a slot on \
                    its own initiative",
        band: "two halves that must not be merged. The station list and the three static handler-tail \
               counts are P5b91's readings over its own twelve bands, cited and never measured here. The \
               consumption census is measured here, on band 0 only: `tapes/trace_play1_v3.jsonl`, driven \
               from the anchor at row 3226 through frame 6000, by \
               `tests/model_vs_trace.rs::model_runs_the_motion_phase`. Bands 1/2/3 have no golden in \
               `tapes/`, and `stale_steps_closed == 0` says only that *this* band never gave a slot a \
               second call while a step was still open — it is not a law about callers, and the refusal \
               path it leaves unexercised is witnessed only by the synthetic unit test on one axis",
        citation: "P5b91 §3 (the out-of-handler stations, and the 29 / 69 / 7 disagreement between the \
                   three static readings), P5b9 (the dynamic 7, the only one of the three read off executed \
                   code), P5b57 (the tail that decides a kernel entry, which is why the question was asked), \
                   P5b71 §1 (one kernel at most per handler window — the converse direction, which stays a \
                   window statement and is not a licence to generate calls from windows), P5b72 §不可交 \
                   (the calls whose slot has no same-family writer at all, reported by the reader rather \
                   than indexed)",
        status: RowStatus::Unmodelled {
            why_not: "splitting the census by caller class needs a caller field the golden does not \
                      carry: a recorded kernel row holds slot, angle and distance and nothing else, so the \
                      model cannot tell a routed-handler call from a `triple_jsr_9fbf` call even if it \
                      wanted to. Inventing a handler-membership predicate to separate them would model the \
                      dispatcher — R-MOVE-2's unlanded seat — and would silently decide that the \
                      out-of-handler stations move nothing, which is the opposite of what P5b91 measured",
            closes: ClosingRef::Reading(
                "delivered as a reading and re-pinned here without crossing the line: their P5b98 \
                 channel `dd2-dist7-channel/v2` puts a level-zero calling station on every kernel row \
                 — 1623 rows on band 0, 712 of them at `d == 0` — and band 0's file is pinned in \
                 `golden-manifest.sha256.txt`, so `tests/kernel_caller_audit.rs` recomputes the census \
                 from bytes instead of citing prose: six stations closing over 1623, 1491 calls made \
                 from inside the handler the scan routed to, 132 from three stations outside it. The \
                 row stays open on purpose, because the field lives in *their* channel and not in the \
                 `dd2-trace` golden — `model_runs_the_motion_phase` still receives the same unlabelled \
                 1623 calls, so the model cannot split its own census by caller class, and no caller \
                 class may become an input to a rule while `R-MOVE-2`'s seat is empty. What would close \
                 it: the calling station on the golden's own kernel rows",
            ),
        },
    },
];

// ===========================================================================
// P5c54 — the physical mapping the committed ROM viewports are listed under
// ===========================================================================

/// What the two `$8000..$FFFF` cartridge viewports in `tapes/` do and do not say
/// about the bank behind `$C000`/`$E000`.
///
/// This is a register about **this crate's input**, kept next to the reading
/// registers because it is the same hazard the forensic line documented when it
/// retracted its p108 target roster (P5b109: `bank = (phys >> 14) & 3` wrapped banks
/// 8..15 into 0..3, in *both* of their implementations at once, because the second
/// had copied the first's formula). Their conclusion — "an independent recomputation
/// that copies the formula is not independent" — is the reason this row is measured
/// against bytes instead of being argued from a bank expression.
pub const ROM_VIEWPORT_ROWS: &[LifecycleRow] = &[
    LifecycleRow {
        id: "V-1",
        behaviour: "the two committed cartridge viewports and the reference machine disagree \
                    about their own upper half, and the disagreement is inside the goldens. Both \
                    segments (`dd2_advtail_grid_v1.jsonl`, `dd2_rowhandler_grid_v1.jsonl`, both \
                    `t:\"raw\"` `lo=8000 hi=10000`, 32,768 bytes, byte-identical to each other) are \
                    listed with `flat(a) = a`, and measured against the 262,144-byte physical PRG \
                    image this crate already reads (`dd2_source_domain_v1.jsonl` `t:\"prg\"`, same \
                    `head.romMd5`): window 0 is bank 4 at **8192/8192**, window 1 is bank 5 at \
                    **8192/8192**, window 2 is bank **6** at 8192/8192 and window 3 is bank **7** at \
                    8192/8192 — the next two banks in cartridge-file order. The mapping the same \
                    goldens record, `head.consts.pg0 = \"4,5,14,15\"`, puts banks **14/15** behind \
                    those two windows, and those banks agree with the committed bytes only \
                    **110/8192** and **107/8192** times. The recorded mapping is not the lonely \
                    claimant: the emulator the producer's reference machine is built from resets a \
                    mapper-4 board's two fixed windows to the last 16 KiB pair, and this ROM's header \
                    declares `prg16 = 8` (16 8 KiB slots), so its reset state is `[0,1,14,15]` — which \
                    is what `newMachine()` then leaves in place after overriding only slots 0/1 to \
                    4/5. So the claim and the machine agree on banks 14/15 and the bytes are the \
                    odd one out: the segment was written by iterating the raw cartridge image at the \
                    logical address instead of through the mapping the same file describes. What the \
                    crate does with that is refuse rather than adjudicate: the two readers that index \
                    the viewport flat (`advtail::Rom::read`, `rowinterp::Mem::rd_rom`) stop at \
                    `advtail::ROM_UPPER_REFUSAL` = `$C000`, joining the reader that already could not \
                    reach it (`rowhandler::Rom::read` computes `pg[win]*$2000 + (a & $1FFF) - $8000`, \
                    which lands outside a 32,768-byte viewport for any upper window). This crate does \
                    **not** substitute banks 14/15 from the published image: that would make it the \
                    author of a golden's ROM content. `tests/prg_mapping.rs` measures every count \
                    above and shows that a bank expression truncated to a narrower field — the exact \
                    P5b109 shape, which leaves banks 0..3 as fixed points and so stays green on the \
                    `$8000..$BFFF` rows where all of this code lives — would have reported 71/170/202/125 \
                    instead of 8192 four times, i.e. the accident class is visible from here",
        band: "no band and no frame window: a property of two whole `raw` segments and one whole \
               `prg` segment in `tapes/`, measured at read time by `tests/prg_mapping.rs`, not a \
               count over a replay. The reachability half has the test suite as its scope, and no \
               wider: turning the refusal into a touch-logging probe and running every test binary \
               that does not itself aim at the line (28 result blocks = the lib unit tests plus 27 \
               integration targets, the suite minus `prg_mapping` and its doc-test: 621 passed, 0 \
               failed) logged **zero** reads at `$C000` or above, which says the refusal is closed **for the committed goldens** and is not a \
               static proof that no model read can reach `$BFFF`+",
        citation: "in-repo, read-only: the two producer tools state the claim \
                   (`workshop/tools/advtail_grid.js:125-128` `PG0=[4,5,14,15]` as \"the reference \
                   machine's default mapping\", `:718` `rawNote` \"listed at flat = logical address, \
                   only holds under pg=4,5,14,15\", `:725` emitting `PRG[a]` for `a = $8000..$FFFF` \
                   where `PRG` is the raw image from byte 16; `workshop/tools/rowhandler_grid.js:64` \
                   and `:1329` likewise), and the machine those tools drive is \
                   `games/doubledragon_js/dd2-bundle.js` — mapper 4 with `meta.prg16 = 8` and \
                   `meta.md5 = b83eaf48d6047101ad604c830ba44e3a` (the same identity every golden \
                   records as `romMd5`), whose `Mmc3` constructor/reset sets the fixed pair to \
                   `((prg8k.length/2)-1)*2` = 14/15 (`:835-847`) and whose `newMachine()` in \
                   `advtail_grid.js:150` overrides only slots 0/1. The byte counts are this crate's \
                   own measurement (`tests/prg_mapping.rs`). Nothing external corroborates the row, \
                   and that is now asked and answered rather than assumed: the forensic line says its \
                   instruments read ROM bytes only through `rom_image.js`'s restored view (md5-pinned, \
                   the same identity) plus a runtime `physOf`, never through these two `raw` windows \
                   (their P5b110 reply, P5b111 §6). So the `$E000+` mention in their P5b109 §2 is a \
                   coordinate-name collision, not a shared dependency: see \
                   [`crate::prgimage`] for the three coordinate systems in play and why two of them \
                   both call something `bank 7`",
        status: RowStatus::Unmodelled {
            why_not: "this is a machine-layer fact about a golden, not a domain behaviour, and the \
                      fix is not this crate's to invent: substituting banks 14/15 under `$C000`/`$E000` \
                      would make this crate the author of a golden's ROM content and would change what \
                      every present and future read above `$BFFF` returns, on a reading of the emulator \
                      rather than on a re-emit of the segment. The other way — trusting the committed \
                      bytes — answers such a read with a bank the reference machine never had. Both are \
                      worse than stopping, and nothing in `tapes/` reads that high today",
            closes: ClosingRef::Reading(
                "a producer-side re-emit of the two upper windows through its own `pgOf` (or the `raw` \
                 segment narrowed to `$8000..$BFFF`, which is all the code these goldens carry), after \
                 which this crate re-measures the four counts and retires the refusal. A record-time \
                 readout of `mmc3.prg[0..4]` next to the segment closes the same question from the \
                 other side",
            ),
        },
    },
];

// ===========================================================================
// P5c33 — the high-slot arm of `hit_target_gate_b14b`, as P5b81 handed it over
// ===========================================================================

/// One band's forced-passage reading of the gate's high-slot arm (P5b81).
///
/// P5b81 poked one carry flag at `ph$0b155` (`cpx #$4 / bcc $0b1c4`, the routine's
/// **only** outer dispatch) so a call that would have taken the low-slot arm fell
/// through into the high-slot arm instead, and then counted where each forced
/// passage ended. Three readings survive that experiment, and all three are
/// *negatives about a branch*, which is why they are a register and not a rule:
///
/// 1. the outer dispatch has exactly two arms (`$1a < 4` low, `$1a >= 4` high) and
///    the natural field never supplies `$1a >= 4` — W0 counts **zero** baseline
///    brackets with a high `$1a` on all four bands, so everything the batch
///    observed inside the high arm was manufactured by the poke. A model that
///    treats the high arm as a path a real call takes has no sample behind it;
/// 2. on bands 0 and 3 every forced passage left through the arm's **first** gate
///    `ph$0b16c` (`($044a,X & $7f) == $19`) with the SEC exit and carry set: that
///    gate is an early-exit gate, and P5b81 §8 refuses the reading "it compares
///    enemy coordinates";
/// 3. the `bit 0` station `ph$0b1ab` was hit 0 times on every band, in the baseline
///    and across all 10,085 forced passages, so `bit 0` has no in-band witness as a
///    state an entity normally carries.
///
/// What the rows deliberately do **not** carry: the high arm's match semantics, the
/// meaning of any bit of `$0004`, what the constructed downstream would do, and the
/// window-level entry-count growth (baseline 532/604/1304/2527 against forced
/// 1136/1535/1716/5698). The last is a counting side effect of making every call
/// pass the outer branch twice, with no per-frame attribution, and P5b81 §8 lists it
/// among the things that may not be read. It stays out of the rows so it cannot be
/// quoted from them, and [`HIGHSLOT_BANNED_WORDS`] is the executable form of that.
///
/// All four bands are citations: the traces P5b81 ran live in the forensic line's
/// own run directory and no such golden exists under `tapes/` — not even for band 0,
/// whose baseline *is* on disk but whose forced arm is not. [`highslot_probe_golden_name`]
/// is the retirement watch: the day a forced-arm golden lands, these rows move to a
/// register whose bytes get replayed.
///
/// P5c61 added a witness, and it is not that golden. The rows stay citations; what
/// changed is that the three zeros no longer rest on this document alone.
/// [`crate::hookzero`] reads the forensic line's own per-station pin — now a
/// pinned file of this crate — and refuses the register on a band that shows no
/// positive count at any station inside the arm. That check exists because P5b121
/// ③ measured the alternative: in compiled mode a probe placed on an instruction
/// mid-block is never called and reports a permanent zero, and 9 of that batch's
/// own 25 hooks were dead in exactly that way. A zero and a blind probe print the
/// same number, so which one a row carries is now measured, not assumed.
#[derive(Clone, Copy, Debug)]
pub struct HighSlotProbe {
    /// Band number as the forensic line numbers them: 0 `tape_play1` from f3227,
    /// 1 `tape_long`, 2 `tape_advance_p1`, 3 `tape_bot9`.
    pub band: usize,
    /// The tape the arm was forced on.
    pub tape: &'static str,
    /// Forced passages in that band's run.
    pub forced: usize,
    /// ... of which left through `ph$0b149` (SEC, carry set) without going deeper.
    pub exits_sec: usize,
    /// ... and which fell through into the set-bit arm (band 2 is the only one).
    pub goes_deeper: usize,
    /// Hits on the `bit 1` station `ph$0b1b9`, which sits inside that arm.
    pub bit1_station_hits: usize,
    /// Hits on the `bit 0` station `ph$0b1ab`: zero on every band, baseline included.
    pub bit0_station_hits: usize,
    /// Hits on the high-arm match leg `ph$0b19d`: zero on every band, and P5b81
    /// counts "reached this far" separately, also zero.
    pub match_leg_hits: usize,
    /// Baseline brackets whose `$1a` is already `>= 4` (W0): zero on every band.
    pub natural_high_brackets: usize,
    /// The `$1a` values actually seen at the poke site, as a histogram. Summing it
    /// back to [`HighSlotProbe::forced`] is a check, not a coincidence: it is what
    /// says the field never itself selected the high arm.
    pub field_histogram: &'static [(u8, usize)],
    /// Whether one early-exit leg accounted for every forced passage on that band.
    /// Bands 0 and 3 (all through `ph$0b16c`); band 1 splits 643/892 across two legs
    /// and band 2 does not publish a split, so neither claims this.
    pub all_via_first_leg: bool,
    /// Document and section the row is copied from.
    pub cites: &'static str,
}

/// The four bands P5b81 forced, as it published them (§4's table).
pub const HIGHSLOT_PROBES: &[HighSlotProbe] = &[
    HighSlotProbe {
        band: 0,
        tape: "tape_play1 (f >= 3227)",
        forced: 1_136,
        exits_sec: 1_136,
        goes_deeper: 0,
        bit1_station_hits: 0,
        bit0_station_hits: 0,
        match_leg_hits: 0,
        natural_high_brackets: 0,
        field_histogram: &[(2, 535), (3, 601)],
        all_via_first_leg: true,
        cites: "P5b81 §4 (row 0: 1136 forced, all E149/C=1, leg1 only) and §5 W0",
    },
    HighSlotProbe {
        band: 1,
        tape: "tape_long",
        forced: 1_535,
        exits_sec: 1_535,
        goes_deeper: 0,
        bit1_station_hits: 0,
        bit0_station_hits: 0,
        match_leg_hits: 0,
        natural_high_brackets: 0,
        field_histogram: &[(2, 892), (3, 643)],
        all_via_first_leg: false,
        cites: "P5b81 §4 (row 1: leg1 643 / leg3 892, both early exits; the match with \
                the ($19,$1a) histogram is registered as a count, not a cause)",
    },
    HighSlotProbe {
        band: 2,
        tape: "tape_advance_p1",
        forced: 1_716,
        exits_sec: 1_444,
        goes_deeper: 272,
        bit1_station_hits: 7,
        bit0_station_hits: 0,
        match_leg_hits: 0,
        natural_high_brackets: 0,
        field_histogram: &[(2, 961), (3, 755)],
        all_via_first_leg: false,
        cites: "P5b81 §4 (row 2: 1444 early exits, 272 into the set-bit arm, 7 hits on \
                ph$0b1b9, bit0 still 0; the arm's further behaviour is cited as unread)",
    },
    HighSlotProbe {
        band: 3,
        tape: "tape_bot9",
        forced: 5_698,
        exits_sec: 5_698,
        goes_deeper: 0,
        bit1_station_hits: 0,
        bit0_station_hits: 0,
        match_leg_hits: 0,
        natural_high_brackets: 0,
        field_histogram: &[(2, 2907), (3, 2791)],
        all_via_first_leg: true,
        cites: "P5b81 §4 (row 3: 5698 forced, all through leg1 with the SEC exit)",
    },
];

/// The words a probe row may not carry, because each one would turn a registered
/// negative into a claim P5b81 refused to make: `means` / `so that` / `because` name
/// a semantics for the arm or for a bit of `$0004`; `player` / `enemy` name which
/// side a slot is, which P5b35 §6 already refuses; and the two window-level entry
/// counts (532 and 2527) are the counting side effect of forcing every call through
/// the outer branch, which the batch lists among what may not be read.
pub const HIGHSLOT_BANNED_WORDS: &[&str] = &[
    "means", "so that", "because", "player", "enemy", "532", "2527",
];

/// One way the high-slot probe register can be wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HighSlotFinding {
    /// A band P5b81 forced has no row. The claim "on all four bands the arm's first
    /// gate bounced everything" is a cross-band claim: dropping a row leaves it
    /// standing on the bands that remain.
    ProbeBandMissing {
        /// Band with no row.
        band: usize,
    },
    /// A row's exits do not account for its forced passages.
    ProbeAccountingGone {
        /// Band.
        band: usize,
        /// SEC exits.
        sec: usize,
        /// ... and passages that went deeper.
        deeper: usize,
        /// Forced passages they should add up to.
        forced: usize,
    },
    /// The `$1a` histogram does not sum back to the forced passages: either the
    /// field values are not the ones at the poke site, or a value `>= 4` was added,
    /// which would mean the call reached the high arm on its own and the single
    /// -variable characterisation of the poke is gone.
    ProbeFieldHistogramGone {
        /// Band.
        band: usize,
        /// Histogram sum.
        sum: usize,
        /// Forced passages.
        forced: usize,
        /// A value at or past the branch constant, if any.
        high_value: Option<u8>,
    },
    /// A baseline bracket with an already-high `$1a` is on the register. That is not
    /// a wrong number, it is a different world: the high arm would then have natural
    /// samples and reading 1 of this register stops being a licence.
    NaturalHighSampleSeen {
        /// Band.
        band: usize,
        /// How many.
        brackets: usize,
    },
    /// The `bit 0` station is reported as having executed. Reading 3 is what keeps
    /// `bit 0` out of the domain model, and it is a zero-over-10085-passage reading.
    Bit0StationExecuted {
        /// Band.
        band: usize,
        /// Hits.
        hits: usize,
    },
    /// The high arm's match leg is reported as having executed, which is the reading
    /// P5b81 §1 says it did not reach.
    MatchLegReached {
        /// Band.
        band: usize,
        /// Hits.
        hits: usize,
    },
    /// A station inside the deeper arm is counted without the deeper arm being
    /// entered: a hit with no road to it.
    DeeperStationWithoutPassage {
        /// Band.
        band: usize,
        /// Station hits.
        hits: usize,
    },
    /// A row is quoted without a document behind it.
    ProbeWithoutCitation {
        /// Band.
        band: usize,
    },
}

/// Check the high-slot probe register against its own shape. No argument is a tape:
/// there is no forced-arm golden to read, which is the whole reason this register is
/// citations.
pub fn highslot_probe_findings(probes: &[HighSlotProbe]) -> Vec<HighSlotFinding> {
    let mut findings = Vec::new();
    let mut seen: Vec<usize> = Vec::new();
    for row in probes {
        if !seen.contains(&row.band) {
            seen.push(row.band);
        }
        if row.exits_sec + row.goes_deeper != row.forced {
            findings.push(HighSlotFinding::ProbeAccountingGone {
                band: row.band,
                sec: row.exits_sec,
                deeper: row.goes_deeper,
                forced: row.forced,
            });
        }
        let sum: usize = row.field_histogram.iter().map(|(_, n)| n).sum();
        let high_value = row
            .field_histogram
            .iter()
            .map(|(value, _)| *value)
            .find(|value| *value >= 4);
        if sum != row.forced || high_value.is_some() {
            findings.push(HighSlotFinding::ProbeFieldHistogramGone {
                band: row.band,
                sum,
                forced: row.forced,
                high_value,
            });
        }
        if row.natural_high_brackets != 0 {
            findings.push(HighSlotFinding::NaturalHighSampleSeen {
                band: row.band,
                brackets: row.natural_high_brackets,
            });
        }
        if row.bit0_station_hits != 0 {
            findings.push(HighSlotFinding::Bit0StationExecuted {
                band: row.band,
                hits: row.bit0_station_hits,
            });
        }
        if row.match_leg_hits != 0 {
            findings.push(HighSlotFinding::MatchLegReached {
                band: row.band,
                hits: row.match_leg_hits,
            });
        }
        if row.bit1_station_hits > row.goes_deeper {
            findings.push(HighSlotFinding::DeeperStationWithoutPassage {
                band: row.band,
                hits: row.bit1_station_hits,
            });
        }
        if row.cites.trim().is_empty() {
            findings.push(HighSlotFinding::ProbeWithoutCitation { band: row.band });
        }
    }
    for band in 0..WINDOW_BANDS {
        if !seen.contains(&band) {
            findings.push(HighSlotFinding::ProbeBandMissing { band });
        }
    }
    findings
}

/// Does a file name in `tapes/` mean a forced-arm golden has landed?
///
/// The shipped gate goldens (`dd2_hitgate_grid_v1.jsonl`, `dd2_hitgate_live_v1.jsonl`)
/// record the gate as calls *the program itself* made, which is a different object
/// from P5b81's forced passages; the pattern must hit the latter and not the former.
/// A hit is not an error in the register, it is the retirement trigger: those rows
/// stop being citations and belong where their bytes are replayed.
pub fn highslot_probe_golden_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.ends_with(".jsonl") && (low.contains("hislot") || low.contains("forced"))
}

// ---------------------------------------------------------------------------
// The load law's shape (P5c37, R-LOAD-1)
// ---------------------------------------------------------------------------

/// The one module allowed to declare the load law's ROM tables.
///
/// The law is two lookup tables and a mask, so a second copy of either is a
/// second definition of the rule: they drift the moment one of them is edited to
/// match a new reading, and the differential would keep passing on whichever one
/// the caller happened to be using.
pub const ANGLE_LAW_HOME: &str = "angletable";

/// Name segments that mark a 16-entry byte table as belonging to the load law.
///
/// Matching is by whole snake-case segment, so `ANGLE_BASE` (a scalar address in
/// `mlayer`) is not a table and `RowhandlerTbl` is not one either: the shape test
/// has to hit as well. The named limit is the same one [`distance_home_findings`]
/// states for itself — a table given some other name slips past a name census,
/// and the backstop there is the register row a batch has to edit.
const ANGLE_LAW_WORDS: [&str; 4] = ["angle", "script", "81ec", "8705"];

/// Spellings of a 16-entry byte table, after whitespace is removed.
const ANGLE_LAW_TABLE_NEEDLES: [&str; 3] = ["[u8;TABLE_LEN]", "[u8;16usize]", "[u8;16]"];

/// Function-name segments that would mean "and here is the way back". The angle
/// table is not injective (`$40 <- {3, 11, 12, 13}`, `$C0 <- {7, 15}`), so no
/// such function may exist anywhere in this crate — and, unlike the shape
/// checks, this one scans **every** module, because an inverse is a fact about
/// the ROM, not about where somebody put it.
const ANGLE_INVERSE_WORDS: [&str; 5] = ["inverse", "invert", "reverse", "unmap", "backtrack"];

/// Function-name segments that would mean the load law grew a schedule. The law
/// answers "what does a load compute"; "when does one run" is the caller's and
/// the crate has no angle byte to schedule against.
const ANGLE_LAW_CLOCK_WORDS: [&str; 8] = [
    "tick", "frame", "decay", "advance", "step", "consume", "beat", "clear",
];

/// How the load law's shape can be broken. Each class has its own fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadLawFinding {
    /// A module outside the home declares a second copy of one of the tables.
    SecondLawTable {
        /// The module that declared it.
        module: String,
        /// The constant's name, best effort.
        binding: String,
    },
    /// The home no longer declares both tables, so the law is prose.
    HomeWithoutLawTables {
        /// The home module.
        module: String,
        /// How many tables it still declares.
        found: usize,
    },
    /// The home was not in the snapshot, so the scan would have been silent.
    HomeNotInSnapshot,
    /// Something exposes a way from an angle back to an index or nibble.
    InverseExposed {
        /// The module.
        module: String,
        /// The offending function.
        function: String,
    },
    /// The home grew a function whose name says it runs on a clock.
    LawGrewClock {
        /// The module.
        module: String,
        /// The offending function.
        function: String,
    },
}

/// Every `pub fn` name declared in one module's source, comments and literals
/// stripped.
///
/// Private functions are not scanned, and that is a stated limit, not an
/// oversight: a private helper cannot be called from outside its module, so an
/// inverse nobody can reach is a naming problem rather than an exposed surface.
///
/// Deliberately structural rather than prose, for the reason [`path_helpers`]
/// gives: a name hidden in a comment is not a function, and a function renamed
/// out of a convention is still a function.
#[must_use]
pub fn free_function_names(src: &str) -> Vec<String> {
    let code = strip_comments_and_literals(src);
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 6 <= b.len() {
        let starts = &b[i..i + 6] == b"pub fn"
            && (i == 0 || !is_ident_byte(b[i - 1]))
            && b.get(i + 6).is_some_and(|c| c.is_ascii_whitespace());
        if starts {
            let start = skip_ws(b, i + 6);
            let end = ident_end(b, start);
            if end > start {
                out.push(String::from_utf8_lossy(&b[start..end]).into_owned());
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Whether a snake-case name reads as "angle -> index", which is the direction
/// the ROM cannot answer.
///
/// The name is deliberately not `names_angle_backtrack`: the scan covers every
/// module including this one, so a detector carrying a word from its own
/// vocabulary would report itself. Naming is the cheapest part of this check to
/// break, which is why `tests/golden_audit.rs` asserts the scan is silent on the
/// real crate before it asserts anything fires.
///
/// Two shapes fire: an inverse word anywhere ([`ANGLE_INVERSE_WORDS`]), and the
/// word `angle` reached *from* or *for* something (`nibble_from_angle`,
/// `script_index_for_angle`) — that preposition reads "angle is the source", which
/// is the direction the ROM cannot answer.
///
/// Both edges of that heuristic are on the record, and `tests/theta_load.rs`
/// pins them rather than leaving them to be discovered. Missed: anything that
/// puts `angle` first — `angle_to_index`, `angle_from_theta` — because
/// `angle_for_direction_code` is a forward name with the same shape. Fired in
/// error: `index_to_angle`, which is forward; the rename it pushes towards
/// (`angle_for_index`) is the form this crate already uses, so the false positive
/// costs a rename rather than a workaround. What backs the missed class up is not
/// another regex but the table's own collisions: an inverse built in good faith
/// cannot return *one* index for `$40`, so it fails the value tests rather than
/// quietly agreeing with the law.
#[must_use]
pub fn names_angle_as_input(name: &str) -> bool {
    let segments: Vec<&str> = name.split('_').collect();
    if segments.iter().any(|s| {
        ANGLE_INVERSE_WORDS
            .iter()
            .any(|w| s.eq_ignore_ascii_case(w))
    }) {
        return true;
    }
    segments.windows(2).any(|pair| {
        let back = |word: &str| pair[0].eq_ignore_ascii_case(word);
        let angle = pair[1].eq_ignore_ascii_case("angle");
        angle && (back("for") || back("from") || back("to"))
    })
}

/// Check the load law's shape: one home, both tables there, no inverse anywhere,
/// no clock in the home.
///
/// Behaviour lives elsewhere — `tests/theta_load.rs` recomputes the law against
/// 4,419 recorded loads — so nothing here proves the tables are right; it only
/// keeps one definition of them and keeps the law a function.
#[must_use]
pub fn load_law_findings(snapshot: &[SourceFile]) -> Vec<LoadLawFinding> {
    let mut findings = Vec::new();
    let mut home_seen = false;
    let mut home_tables = 0usize;
    for (module, src) in snapshot {
        let stripped = strip_comments_and_literals(src);
        let code: String = stripped.chars().filter(|c| !c.is_whitespace()).collect();
        let mut tables = 0usize;
        for needle in ANGLE_LAW_TABLE_NEEDLES {
            for (pos, _) in code.match_indices(needle) {
                let head = code[..pos]
                    .rsplit([';', '{', '}', '('])
                    .next()
                    .unwrap_or_default();
                // Only a *constant* is a copy of the law; a struct field or a
                // local with the same shape is somebody's buffer.
                if !head.contains("const") {
                    continue;
                }
                let tail: String = head
                    .trim_end_matches(':')
                    .chars()
                    .rev()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                let name = tail
                    .strip_prefix("pubconst")
                    .or_else(|| tail.strip_prefix("const"))
                    .unwrap_or(&tail);
                if !name.split('_').any(|segment| {
                    ANGLE_LAW_WORDS
                        .iter()
                        .any(|word| segment.eq_ignore_ascii_case(word))
                }) {
                    continue;
                }
                tables += 1;
                if *module != ANGLE_LAW_HOME {
                    findings.push(LoadLawFinding::SecondLawTable {
                        module: (*module).to_string(),
                        binding: name.to_string(),
                    });
                }
            }
        }
        for function in free_function_names(src) {
            let inverted = names_angle_as_input(&function);
            let named_clock = *module == ANGLE_LAW_HOME
                && function.split('_').any(|segment| {
                    ANGLE_LAW_CLOCK_WORDS
                        .iter()
                        .any(|word| segment.eq_ignore_ascii_case(word))
                });
            if inverted {
                findings.push(LoadLawFinding::InverseExposed {
                    module: (*module).to_string(),
                    function: function.clone(),
                });
            }
            if named_clock {
                findings.push(LoadLawFinding::LawGrewClock {
                    module: (*module).to_string(),
                    function,
                });
            }
        }
        if *module == ANGLE_LAW_HOME {
            home_seen = true;
            home_tables = tables;
        }
    }
    if !home_seen {
        findings.push(LoadLawFinding::HomeNotInSnapshot);
    } else if home_tables < 2 {
        findings.push(LoadLawFinding::HomeWithoutLawTables {
            module: ANGLE_LAW_HOME.to_string(),
            found: home_tables,
        });
    }
    findings
}

/// The angle side of the parameter register, in the shape [`LifecycleRow`] uses
/// and [`lifecycle_findings`] checks.
///
/// `L-*` is the distance parameter's own numbering, so the angle rows are `N-*`
/// and no row id is reused: a register where "N-3 is closed" could mean either of
/// two things is worth nothing.
pub const ANGLE_LAW_ROWS: &[LifecycleRow] = &[
    LifecycleRow {
        id: "N-1",
        behaviour: "the polar angle a load stores is the script index run through the ROM table \
                    `$81EC`, not an arithmetic function of it: 4,419 recorded loads, 0 that the \
                    table's own values contradict",
        band: "three bands (`tape_advL4` / `tape_play_l12` / `tape_2p`), recomputed here from \
               `evidence/p89_theta_bind_*.jsonl`; indices 9..=15 occur on no band, so those \
               entries rest on the ROM image alone",
        citation: "P5b84 §装载律, P5b86 §4, P5b89 §L3; recomputed by `angletable::load_law_report`",
        status: RowStatus::Modelled {
            by: "angletable::angle_for_script_index",
        },
    },
    LifecycleRow {
        id: "N-2",
        behaviour: "the script index is itself a table read out of the direction nibble \
                    (`$8705[nib]`, nib = carrier byte & $0F): 4,419 loads, 0 index-leg \
                    mismatches, 0 nibble-leg mismatches; the mask is not a no-op — 226 of the \
                    4,419 loads ran on a byte whose high nibble was non-zero (96 with bit 7 set)",
        band: "same three bands and the same recomputation as N-1",
        citation: "P5b84 §装载律 (chain), P5b85 §② (what the carrier byte is not), \
                  P5b89 §L3; recomputed by `angletable::load_law_report`",
        status: RowStatus::Modelled {
            by: "angletable::script_index_for_nibble",
        },
    },
    LifecycleRow {
        id: "N-3",
        behaviour: "the angle a kernel call reads is the byte the most recent write to that \
                    cell left behind: 21,608 kernel entries over three bands, 0 without a prior \
                    write, 0 value mismatches, 0 chain breaks",
        band: "three bands, recomputed here by `angletable::value_leg_report`",
        citation: "P5b73 §② (published), P5b89 §值腿; recomputed in `tests/theta_load.rs`",
        status: RowStatus::Unmodelled {
            why_not: "this is the angle's twin of `R-DIST-1` and the evidence is in hand, but the \
                      bands that carry an angle write channel are not the band that carries the \
                      distance channel (`tapes/trace_play1_v6.jsonl` is play1, and the angle \
                      channel has no play1 band). A theta cell landed now could never meet the \
                      distance cell on one timeline, which is the only joint statement worth \
                      making; landing it would buy a second carrier and no pairing.",
            closes: ClosingRef::Reading(
                "an angle write channel on the same band as the `we` \
                                         distance channel, sharing one event ordinal",
            ),
        },
    },
    LifecycleRow {
        id: "N-4",
        behaviour: "which slot the load runs for, on which frame, and behind which gate: \
                    in-band it ran for slot 0 only on two bands and slots 0 and 1 on the 2p \
                    band, from one physical entry window; the station's own gates cover only \
                    two of its three call sites",
        band: "three bands; absence on the remaining slots is a band property, not a rule",
        citation: "P5b84 §装载律 (gate scope), P5b86 §3, P5b89 §禁令",
        status: RowStatus::Unmodelled {
            why_not: "timing, and naming `R-MOVE-2` without it would put a schedule in the model \
                      that no channel has ever shown; the crate does not model the scanner, the \
                      trampoline or the jump table",
            closes: ClosingRef::Requirement("A-6"),
        },
    },
    LifecycleRow {
        id: "N-5",
        behaviour: "the reading `angle == (index - 1) << 5` agrees with the ROM table on every \
                    non-zero index any band exercised (1..=8) and disagrees on 4 of the 15 \
                    non-zero entries (10, 12, 13, 14) and on index 0, where the machine \
                    never consults the table; `angle == index << 5` disagrees on 3,763 of the \
                    4,419 loads and agrees only on the 656 loads whose index is zero",
        band: "three bands; the surviving arithmetic reading is unfalsified **by band data only** \
               — the ROM image is what pins the upper half",
        citation: "recomputed here: `LoadLawReport::naive_shift_contradicted`, plus \
                   `angletable::table_findings` against `tapes/dd2_source_domain_v1.jsonl`",
        status: RowStatus::Unmodelled {
            why_not: "nothing observed reaches an index above 8, so no differential leg in this \
                      crate can tell the table from the surviving arithmetic form; the rule is \
                      stated as the table (the ROM's own form), and this row says what the \
                      bands do not prove",
            closes: ClosingRef::Reading(
                "a band whose loads use a script index above 8, or a \
                                         station-level read of `$042C,x` at the load instant",
            ),
        },
    },
];

// ---------------------------------------------------------------------------
// P5c55: the *form* of a write is what decides what an equal row means
// ---------------------------------------------------------------------------

/// One band's census of the **form** of every bus write recorded inside the angle
/// window `$030F..$0315`.
///
/// A reading, not a rule: the census counts recorded rows and classifies the
/// instruction text the producer booked with them. No station name from it crosses
/// into the model, and no phase of [`crate::Game::tick`] consumes any of it.
#[derive(Clone, Copy, Debug)]
pub struct AngleWindowWriteFormRow {
    /// Band the census ran on.
    pub tape: &'static str,
    /// Write rows recorded for this band.
    pub rows: u64,
    /// Rows whose instruction is a store (`sta`/`stx`/`sty`).
    pub store: u64,
    /// Rows whose instruction is a read-modify-write (`inc`/`dec`/shift/rotate).
    pub read_modify_write: u64,
    /// Rows the classifier could not place, kept so an unfamiliar writer shows up
    /// as a number rather than as a reassuring zero.
    pub other: u64,
    /// Rows where the byte held the same value before and after.
    pub equal_value: u64,
    /// How much of [`AngleWindowWriteFormRow::equal_value`] is the read-back half
    /// of a read-modify-write execution. Zero on every band, which is the point of
    /// the table: an equal row in this window is an equal **store**.
    pub equal_from_read_back: u64,
    /// The mnemonics seen, most frequent first.
    pub mnemonics: &'static [&'static str],
    /// What the row does not say.
    pub note: &'static str,
}

/// The angle window has one write form on three bands, so the bus-write count in
/// `tests/model_vs_trace.rs` (the L3 leg) and a changed-value count differ **only**
/// by genuine equal rewrites — not by read-backs, which this window never has.
///
/// Scope, and it is the whole reach of these numbers: three bands
/// (`tape_advL4` / `tape_play_l12` / `tape_2p`), the whole band rather than a
/// frame window, the union of the three writer families the channel distinguishes
/// (the census does not read that split, so a store-only census of the union is
/// stronger than a census of one family), and byte addresses — no slot is claimed,
/// and the forensic line's own ban on reading `cell - $030F` as a slot stands.
/// Outside these three bands a read-modify-write writer to `$030F..$0315` is not
/// excluded by anything here.
pub const ANGLE_WINDOW_WRITE_FORM_ROWS: &[AngleWindowWriteFormRow] = &[
    AngleWindowWriteFormRow {
        tape: "tape_advL4",
        rows: 3_550,
        store: 3_550,
        read_modify_write: 0,
        other: 0,
        equal_value: 2_804,
        equal_from_read_back: 0,
        mnemonics: &["sta"],
        note: "79.0% of the writes put the byte back as it was; all of them stores",
    },
    AngleWindowWriteFormRow {
        tape: "tape_play_l12",
        rows: 3_710,
        store: 3_710,
        read_modify_write: 0,
        other: 0,
        equal_value: 3_124,
        equal_from_read_back: 0,
        mnemonics: &["sta"],
        note: "84.2% equal, the highest share of the three bands, still all stores",
    },
    AngleWindowWriteFormRow {
        tape: "tape_2p",
        rows: 2_742,
        store: 2_742,
        read_modify_write: 0,
        other: 0,
        equal_value: 2_292,
        equal_from_read_back: 0,
        mnemonics: &["sta"],
        note: "83.6% equal; this band is the one whose window also holds the second \
               index family, and the census still sees one form",
    },
];

/// One band of the counterparty reading: the same question asked of a byte that
/// **does** have a read-modify-write writer, `$E0` (forensic line P5b111).
///
/// Kept as a reading of their counters, never as an input: the input phase of
/// [`crate::Game::tick`] does not read any of it, and [`crate::domain::PadLatch`]
/// keeps its own documented meaning.
#[derive(Clone, Copy, Debug)]
pub struct E0WriteFormRow {
    /// Band the reading ran on.
    pub tape: &'static str,
    /// Frame budget of the recording.
    pub frames: u64,
    /// `W`: bus writes to the byte.
    pub bus_writes: u64,
    /// `Wfinal`: bus writes carrying a value.
    pub value_carrying: u64,
    /// `Wdummy`: the read-backs, one per read-modify-write execution.
    pub read_backs: u64,
    /// `rolFinal`: executions of the loader's rotate.
    pub rotate_executions: u64,
    /// Latch windows recorded (the `win` lines, counted).
    pub windows: u64,
    /// Rows the channel wrote for this band, which are **bit-4 movers** and not
    /// the byte's write census.
    pub bit4_rows: u64,
    /// Of those rows, the ones a store wrote.
    pub bit4_rows_store: u64,
    /// Of those rows, the ones a read-modify-write execution wrote: strictly
    /// positive here, which is what makes the angle-window zero above a measurement
    /// rather than a blind classifier.
    pub bit4_rows_read_back_capable: u64,
    /// Frames where the byte differed from the previous frame at **frame end**,
    /// measured from this crate's own `dd2-trace/v2` golden. Only the band that has
    /// such a golden can answer; `None` is a missing instrument, not a zero.
    pub frame_end_visible: Option<u64>,
    /// What the row does not say.
    pub note: &'static str,
}

/// One byte, one tape, five counts that are not interchangeable. Published on
/// three bands, of which one (`tape_play1`) is also a golden band here.
///
/// The identities the tests check are the producer's own, re-derived from the
/// counters rather than quoted: `W - Wfinal == Wdummy`, and that same number again
/// as `R1`, `R2` and `rolFinal`, and `rolFinal == windows * 8` — one equal write per
/// rotate, eight rotates per window. Their sum is why a `pre == post` row has to be
/// read together with a form: 44% of this byte's bus writes are equal and **none**
/// of them is a rewrite.
pub const E0_WRITE_FORM_ROWS: &[E0WriteFormRow] = &[
    E0WriteFormRow {
        tape: "tape_play1",
        frames: 6_000,
        bus_writes: 79_831,
        value_carrying: 44_351,
        read_backs: 35_480,
        rotate_executions: 35_480,
        windows: 4_435,
        bit4_rows: 161,
        bit4_rows_store: 19,
        bit4_rows_read_back_capable: 142,
        frame_end_visible: Some(74),
        note: "the only band with a golden on this side, so it is the only band where \
               the frame-end count is measurable rather than absent: 74 frame \
               boundaries at which the byte differed from the frame before, out of \
               5,999 comparisons and 79,831 bus writes",
    },
    E0WriteFormRow {
        tape: "tape_advL4",
        frames: 4_200,
        bus_writes: 57_205,
        value_carrying: 31_781,
        read_backs: 25_424,
        rotate_executions: 25_424,
        windows: 3_178,
        bit4_rows: 669,
        bit4_rows_store: 7,
        bit4_rows_read_back_capable: 662,
        frame_end_visible: None,
        note: "no `dd2-trace` golden on this band: the frame-end column is an absent \
               instrument here, and no comparison against our own sampling is possible",
    },
    E0WriteFormRow {
        tape: "tape_fuzz_long",
        frames: 2_600,
        bus_writes: 23_455,
        value_carrying: 13_031,
        read_backs: 10_424,
        rotate_executions: 10_424,
        windows: 1_303,
        bit4_rows: 2_221,
        bit4_rows_store: 352,
        bit4_rows_read_back_capable: 1_869,
        frame_end_visible: None,
        note: "the band where the debounce ring actually works (351 of its 1,303 \
               windows moved bit 4, against 18 of 4,435 on play1): the store share of \
               the bit-4 rows is the reading that changes between bands, not the \
               read-back mechanism",
    },
];

// ─────────────────────────────────────────────────────────────────────────────────
// P5c82: the cited-evidence face. Their P5b151 **regenerated** a file this crate
// quotes, which moved the bytes under two citations that still looked valid; nothing
// in the suite noticed, because a citation used to be checked for **shape** only
// ([`landed_sha`] counts hex digits and nothing else). Everything below exists to
// make that class of event loud, and to keep my own correction from being mistaken
// for a second measurement.
// ─────────────────────────────────────────────────────────────────────────────────

/// The sha of the **superseded** revision of their static file — the twenty-row table
/// whose `mn` column this crate read in P5c81. Written as a bare hex value, never as
/// `evidence/<file> sha256 <hex>`: that spelling is what [`scan_cited_evidence`] reads
/// as a live pin, and a historical value must not become one. The pair below is the
/// proof that the reading in [`W4A5_ALIAS_PUBLISHED_AS_LOAD`] was taken from bytes
/// somebody else had, and [`superseded_revision_findings`] keeps checking that their
/// checksums file still archives both. The third value in that function's list,
/// [`W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD`], is archived in a different file — see its doc.
pub const W4A5_ALIAS_SUPERSEDED_SHA_STATIC_JSON: &str =
    "772a34512228a96064e12529cf3e9654fcb361828ad1db96fc8753f770e7be28";

/// ...and the same for the writers document that carried the twenty-row table in prose.
pub const W4A5_ALIAS_SUPERSEDED_SHA_WRITERS_MD: &str =
    "3e20274b2effe08d1a477f4adfd1dbbaa99ea294b1c4ee1baae1f2a8ef83c38e";

/// Their attribution register's own superseded revision, kept for the same reason as the two
/// above and written the same way — bare, so it never becomes a live pin.
///
/// P5c82 registered this one as the gap of the three: their P5b154 rewrote
/// `p5b152_alias_attr.md` and archived only the *tool* and the *json* pre-fix hashes, so
/// nothing on disk named this value. Their P5b155 ⑤ closed the gap on their side by adding an
/// archive line to [`W4A5_ATTR_ARCHIVE_ARTIFACT`] that names this hash and the commit whose
/// bytes it is, and [`superseded_revision_findings`] now checks that line the same way it
/// checks the other two.
///
/// The other half of the witness is mine and is **not** in any test: at the time of writing,
/// `git show 1332108:implementations/js/games/doubledragon_js/workshop/evidence/`
/// `p5b152_alias_attr.md | sha256sum` reproduces this value on this machine, which is the
/// measurement that turns "the archive line names a hash" into "the archive line names the
/// bytes this crate read". It is written down rather than executed because a test that shells
/// out to git measures the checkout's history, not the repository's content, and the two
/// differ in exactly the shallow-clone case CI uses.
pub const W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD: &str =
    "14796e64de1dbd6c3fac488046e62904361a9e6dcffc32a865c6b0fec796878c";

/// The file that archives the first two of those values. Read as text by
/// [`superseded_revision_findings`]; not itself pinned, because this crate consumes no
/// number from it beyond the historical hashes.
pub const W4A5_CHECKSUMS_ARTIFACT: &str = "evidence/p5b147_checksums.txt";

/// One row of their **current** published alias table, transcribed. This is their file,
/// not this crate's derivation. [`W4A5_ALIAS_STORE_SITES`] is the crate's own scan, and
/// the two agree because their P5b151 generator was fixed after reading this crate's
/// finding: **adoption is not independent confirmation**. The row set is registered so
/// the day they diverge is loud, not to claim two instruments measured the same thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5PublishedAliasRow {
    pub phys: u32,
    /// Their `mn` column.
    pub mnemonic: std::borrow::Cow<'static, str>,
    /// Their `form` column: `abs,Y`, or `abs,X RMW` for the read-modify-write family.
    pub form: std::borrow::Cow<'static, str>,
    pub base: u16,
    /// Their `reach` column: the index value that would land the write on `$04A5`.
    pub reach: u8,
    /// Their `inRange` column — inside a declared translator code range, which is their
    /// **declaration** face and not a statement that the bytes are code.
    pub in_range: bool,
    /// Their `bank` column: the 16 KiB block number `ph >> 14`, **not** this crate's
    /// 8 KiB file-order slot `ph >> 13`; see [`crate::prgimage`]'s coordinate note.
    pub bank: u32,
}

/// The eight rows as published by `p5b147_w4a5_static.json` at
/// `sha256 abd5e7110837db610e597ce7a3025864e922a91a2ecff5b88570da50833b425d`.
pub const W4A5_ALIAS_PUBLISHED_ROWS: [W4A5PublishedAliasRow; 8] = [
    W4A5PublishedAliasRow {
        phys: 0x0_be1e,
        mnemonic: std::borrow::Cow::Borrowed("STA"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_86,
        reach: 0x1f,
        in_range: true,
        bank: 2,
    },
    W4A5PublishedAliasRow {
        phys: 0x0_be21,
        mnemonic: std::borrow::Cow::Borrowed("STA"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_87,
        reach: 0x1e,
        in_range: true,
        bank: 2,
    },
    W4A5PublishedAliasRow {
        phys: 0x0_be26,
        mnemonic: std::borrow::Cow::Borrowed("STA"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_88,
        reach: 0x1d,
        in_range: true,
        bank: 2,
    },
    W4A5PublishedAliasRow {
        phys: 0x0_bea2,
        mnemonic: std::borrow::Cow::Borrowed("STA"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_86,
        reach: 0x1f,
        in_range: true,
        bank: 2,
    },
    W4A5PublishedAliasRow {
        phys: 0x0_beaf,
        mnemonic: std::borrow::Cow::Borrowed("STA"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_86,
        reach: 0x1f,
        in_range: true,
        bank: 2,
    },
    W4A5PublishedAliasRow {
        phys: 0x1_c4b0,
        mnemonic: std::borrow::Cow::Borrowed("ASL"),
        form: std::borrow::Cow::Borrowed("abs,X RMW"),
        base: 0x04_85,
        reach: 0x20,
        in_range: true,
        bank: 7,
    },
    W4A5PublishedAliasRow {
        phys: 0x2_538d,
        mnemonic: std::borrow::Cow::Borrowed("STA"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_a5,
        reach: 0x00,
        in_range: false,
        bank: 9,
    },
    W4A5PublishedAliasRow {
        phys: 0x3_f9dd,
        mnemonic: std::borrow::Cow::Borrowed("STX"),
        form: std::borrow::Cow::Borrowed("abs,Y"),
        base: 0x04_9f,
        reach: 0x06,
        in_range: false,
        bank: 15,
    },
];

/// Their `aliasWideCount`: the same indexed-store rule with **no** base window. Their own
/// file notes it is a scan count and not a candidate ceiling, which is the caveat
/// [`W4A5_ALIAS_UNBOUNDED_CANDIDATES`] carries for this crate's scan. That both instruments
/// report 261 is arithmetic on the same image, not a second witness.
pub const W4A5_ALIAS_PUBLISHED_WIDE_COUNT: usize = 261;

/// The block coordinate their `bank` column counts in: 16 KiB blocks, `ph >> 14`.
pub const W4A5_PUBLISHED_BANK_SHIFT: u32 = 14;

/// Their published alias table as read off disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5PublishedAliasFile {
    /// Rows in file order.
    pub rows: Vec<W4A5PublishedAliasRow>,
    /// The file's `aliasWideCount`.
    pub wide_count: usize,
}

impl W4A5PublishedAliasFile {
    /// Read `aliasCandidates` + `aliasWideCount` out of their static file. Every field the
    /// reader needs is required, so a renamed field is an error rather than a shorter
    /// table: that is the difference between "the table changed" and "the table could not
    /// be read", and only the first of those is allowed to look like a passing leg.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("{}: not JSON: {e}", path.display()))?;
        let rows_value = value
            .get("aliasCandidates")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| "no aliasCandidates array".to_string())?;
        let mut rows = Vec::with_capacity(rows_value.len());
        for row in rows_value {
            let phys = row
                .get("ph")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| "row without a numeric ph".to_string())?;
            let hex_field = |key: &str| -> Result<u16, String> {
                let raw = row
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| format!("row without string {key}"))?;
                u16::from_str_radix(raw.trim_start_matches('$'), 16)
                    .map_err(|e| format!("{key}={raw}: {e}"))
            };
            let text_field = |key: &str| -> Result<std::borrow::Cow<'static, str>, String> {
                row.get(key)
                    .and_then(serde_json::Value::as_str)
                    .map(|s| std::borrow::Cow::Owned(s.to_owned()))
                    .ok_or_else(|| format!("row without string {key}"))
            };
            rows.push(W4A5PublishedAliasRow {
                phys: u32::try_from(phys).map_err(|e| format!("ph={phys}: {e}"))?,
                mnemonic: text_field("mn")?,
                form: text_field("form")?,
                base: hex_field("base")?,
                reach: u8::try_from(hex_field("reach")?).map_err(|e| format!("reach: {e}"))?,
                in_range: row
                    .get("inRange")
                    .and_then(serde_json::Value::as_bool)
                    .ok_or_else(|| "row without inRange".to_string())?,
                bank: row
                    .get("bank")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| "row without numeric bank".to_string())?,
            });
        }
        let wide_count = value
            .get("aliasWideCount")
            .and_then(serde_json::Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .ok_or_else(|| "no numeric aliasWideCount".to_string())?;
        Ok(Self { rows, wide_count })
    }
}

/// Does their published alias face still say what this crate registered?
///
/// Four separate complaints, because they mean four different things: the **row set**
/// moved (a candidate appeared or disappeared), a row's **geometry** moved (same offset,
/// different base/reach/mnemonic/inRange — a decoding change), their **wide count** moved
/// against either their published constant or this crate's recomputation, or their `bank`
/// column stopped being `ph >> 14`, which is a coordinate change and the one failure that
/// silently re-labels every row in the table.
#[must_use]
pub fn w4a5_published_alias_findings(
    file: &W4A5PublishedAliasFile,
    recomputed_wide_count: usize,
) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    let found_phys: Vec<u32> = file.rows.iter().map(|row| row.phys).collect();
    let registered_phys: Vec<u32> = W4A5_ALIAS_STORE_SITES
        .iter()
        .map(|site| site.phys)
        .collect();
    if found_phys != registered_phys {
        findings.push(TickUpstreamFinding::PublishedAliasRowsDiffers { found: found_phys });
    }
    for found in &file.rows {
        let Some(pinned) = W4A5_ALIAS_PUBLISHED_ROWS
            .iter()
            .find(|row| row.phys == found.phys)
        else {
            continue;
        };
        let published = format!(
            "{} {} base=${:04x} reach=${:02x} inRange={}",
            found.mnemonic, found.form, found.base, found.reach, found.in_range
        );
        let registered = format!(
            "{} {} base=${:04x} reach=${:02x} inRange={}",
            pinned.mnemonic, pinned.form, pinned.base, pinned.reach, pinned.in_range
        );
        if published != registered {
            findings.push(TickUpstreamFinding::PublishedAliasRowFieldsDiffer {
                ph_label: format!("ph${:05x}", found.phys),
                field: if found.mnemonic != pinned.mnemonic {
                    "mn"
                } else if found.form != pinned.form {
                    "form"
                } else if found.base != pinned.base {
                    "base"
                } else if found.reach != pinned.reach {
                    "reach"
                } else {
                    "inRange"
                },
                published,
                registered,
            });
        }
        if found.bank != found.phys >> W4A5_PUBLISHED_BANK_SHIFT {
            findings.push(TickUpstreamFinding::PublishedBankCoordinateDiffers {
                ph_label: format!("ph${:05x}", found.phys),
                published: found.bank,
                by_shift_14: found.phys >> W4A5_PUBLISHED_BANK_SHIFT,
            });
        }
    }
    if file.wide_count != W4A5_ALIAS_PUBLISHED_WIDE_COUNT
        || recomputed_wide_count != file.wide_count
    {
        findings.push(TickUpstreamFinding::PublishedAliasWideCountDiffers {
            found: file.wide_count,
        });
    }
    findings
}

/// Their `dd2-alias-attr/v1` classification (P5b152) for rows whose **byte class** this
/// crate keeps and whose **writer eligibility** they downgraded. Registered as their
/// reading under its definition name: the byte fact (`9e 9f 04` = `STX abs,Y`) and the
/// attribution fact (outside the declared ranges, no caller anywhere in the ROM,
/// data-shaped neighbours) are different questions, and only the first is arithmetic on
/// the image. Nothing here says the bytes are not code, and nothing here says they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W4A5AliasAttributionRow {
    /// Stable identifier for failure messages.
    pub key: &'static str,
    pub phys: u32,
    /// Their classification string, translated from the table's last column
    /// (「字节巧合候选」).
    pub classification: &'static str,
    /// Document, section, and full file sha.
    pub cites: &'static str,
}

/// The two downgraded rows, `ph$2538d` and `ph$3f9dd`.
pub const W4A5_ALIAS_ATTRIBUTION_ROWS: [W4A5AliasAttributionRow; 2] = [
    W4A5AliasAttributionRow {
        key: "dd2-alias-attr/v1 ph$2538d",
        phys: 0x2_538d,
        classification: "byte-coincidence candidate",
        cites: "P5b152 s2 table as their P5b154 re-scaled it (the eight rows are byte-identical; only two field names and a value format moved), evidence/p5b152_alias_attr.md sha256 9b67401a696b3b0989aeb3b1b9b9f2906d42079a2a9f1fdb1e548602e771d6bd",
    },
    W4A5AliasAttributionRow {
        key: "dd2-alias-attr/v1 ph$3f9dd",
        phys: 0x3_f9dd,
        classification: "byte-coincidence candidate",
        cites: "P5b152 s2 table as their P5b154 re-scaled it (the eight rows are byte-identical; only two field names and a value format moved), evidence/p5b152_alias_attr.md sha256 9b67401a696b3b0989aeb3b1b9b9f2906d42079a2a9f1fdb1e548602e771d6bd",
    },
];

/// Per-key totals across the bands that report one, as their P5b154 survey publishes them.
///
/// Two instruments, deliberately kept apart: the per-band numbers in
/// [`W4A5_BAND_CENSUS`] are transcribed from their P5b147 expect file, and this file recomputes
/// the same counters from the nine run `jsonl` files. The sum therefore checks **their two
/// artefacts against each other through my transcription** — a copy that silently dropped a
/// band or a key goes red — and it is not an independent measurement of the machine.
///
/// What the same survey adds that this crate did not have: the eight bands' 6,817 retirements
/// at log `$8ca6` all resolve to bank 2's `beq ph$8cae` at `ph$08ca4`, and the 30 at `$91d5` to
/// bank 2's `sta $0325,X` at `ph$091d2`, while the roster sites that own those logs
/// (`ph$18ca3` / `ph$191d2`) have zero true arrivals in all nine bands. That is direct evidence
/// the bank-2 `$8000` window is mapped and executing — and equally direct evidence that it is
/// **not** the five bank-2 candidate stores of the alias table doing the writing.
pub const W4A5_PINFAIL_ARRIVAL_TOTALS: [(&str, usize); 2] =
    [("pinfail:8ca6", 6_817), ("pinfail:91d5", 30)];

/// Where those two totals came from.
// One line on purpose: the citation scanner reads `<path> sha256 <64 hex>` out of adjacent
// whitespace-separated tokens, so a Rust line continuation between the path and its hash would
// silently un-pin the file. Battery cell W23 puts a tooth on that through
// [`the_evidence_citations_in_this_crate_point_at_the_bytes_on_disk`].
pub const W4A5_PINFAIL_SURVEY_CITES: &str = "P5b154 rosterSites/physIdentities/totals, evidence/p5b154_pinfail_survey.json sha256 d60055eeec50466a1a40185e3aacf14a6036c806c576cccc847097977f55ed3d";

/// Sum this crate's per-band `pinfail` column per key and compare it with the totals their
/// survey publishes for the same keys.
#[must_use]
pub fn pinfail_arrival_channel_findings() -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for (key, published) in W4A5_PINFAIL_ARRIVAL_TOTALS {
        let summed: usize = W4A5_BAND_CENSUS
            .iter()
            .map(|band| {
                band.pinfail
                    .iter()
                    .filter(|(k, _)| *k == key)
                    .map(|(_, n)| *n)
                    .sum::<usize>()
            })
            .sum();
        if summed != published {
            findings.push(TickUpstreamFinding::PinFailArrivalChannelTotalDiffers {
                key,
                published,
                summed,
            });
        }
    }
    findings
}

/// Does the attribution register still describe rows this crate actually carries, and
/// does each row still carry a landed citation? A classification attached to an offset
/// nobody publishes, or attached to nothing checkable, is a sentence without a referent.
#[must_use]
pub fn w4a5_alias_attribution_findings() -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for row in W4A5_ALIAS_ATTRIBUTION_ROWS {
        if landed_sha(row.cites).is_none() {
            findings.push(TickUpstreamFinding::RowWithoutLandedCitation { row: row.key });
        }
        if !W4A5_ALIAS_STORE_SITES
            .iter()
            .any(|site| site.phys == row.phys)
        {
            findings.push(TickUpstreamFinding::AliasAttributionRowOffRegister {
                ph_label: format!("ph${:05x}", row.phys),
            });
        }
    }
    findings
}

/// Do their two archive files still name the three superseded shas? That pair is the only
/// thing tying [`W4A5_ALIAS_PUBLISHED_AS_LOAD`] to bytes anybody can still fetch — the
/// twenty-row table itself is gone from the tree. Losing the archive does not invalidate
/// the reading (the offsets are still nineteen loads plus one store in the ROM); it
/// removes the evidence that the offsets came from **their** file rather than from here.
#[must_use]
pub fn superseded_revision_findings(
    checksums_text: &str,
    attr_archive_text: &str,
) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    // The fourth field is the token that has to sit on the **same line** as the hash. Two of
    // the three archive lines spell their file in short form (`static.json`, `writers.md`),
    // which is their house style in that comment block, so demanding the full repo-relative
    // name there would be a leg about their punctuation.
    for (which, sha, text, name_token) in [
        (
            "p5b147_w4a5_static.json",
            W4A5_ALIAS_SUPERSEDED_SHA_STATIC_JSON,
            checksums_text,
            "static.json",
        ),
        (
            "p5b147_w4a5_writers.md",
            W4A5_ALIAS_SUPERSEDED_SHA_WRITERS_MD,
            checksums_text,
            "writers.md",
        ),
        (
            "p5b152_alias_attr.md",
            W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD,
            attr_archive_text,
            "p5b152_alias_attr.md",
        ),
    ] {
        if !text.contains(sha) {
            findings.push(TickUpstreamFinding::SupersededRevisionUnarchived {
                which,
                sha: sha.to_string(),
            });
            continue;
        }
        if !text
            .lines()
            .any(|line| line.contains(sha) && line.contains(name_token))
        {
            findings.push(TickUpstreamFinding::SupersededRevisionLineUnnamed {
                which,
                sha: sha.to_string(),
            });
        }
    }
    findings
}

/// One citation of the form `evidence/<file> sha256 <64 hex>` found in this crate's own
/// sources. The scanner reads the **source text** rather than a hand-maintained list, so
/// deleting a citation deletes its check — which is exactly why the leg also refuses an
/// empty set and a shrunken file list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitedEvidencePin {
    /// Repository-relative evidence path, as written in the citation.
    pub file: String,
    /// The sixty-four hex characters the citation names.
    pub sha256: String,
    /// Which source file carried it, for the failure message.
    pub found_in: String,
}

/// A citation that *tried*: an evidence path and a `sha256` marker, but the token after
/// the marker is not sixty-four hex digits. Silence here would be the whole problem again
/// — an eight-character prefix like `9dd22efe` reads exactly like a pin to a human and is
/// worth nothing to a machine, and this exchange already produced one of those.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitedEvidenceTruncated {
    pub file: String,
    pub found_in: String,
    pub token: String,
}

/// What one pass over the sources found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CitedEvidenceScan {
    pub pins: Vec<CitedEvidencePin>,
    pub truncated: Vec<CitedEvidenceTruncated>,
}

/// Punctuation a citation may sit inside in prose: backticks, quotes, commas, brackets,
/// sentence punctuation. `sha256=` — with an equals sign — is deliberately **not** a
/// marker; that spelling is how this crate writes historical values it does not pin, so
/// [`W4A5_ALIAS_SUPERSEDED_SHA_STATIC_JSON`] cannot be read back as a live one.
fn citation_token(token: &str) -> &str {
    token.trim_matches(|c: char| {
        matches!(
            c,
            '`' | '"' | '\'' | ',' | '.' | ':' | ';' | '(' | ')' | '[' | ']' | '<' | '>'
        )
    })
}

/// Scan `*.rs` under the given roots for evidence citations. Doc-comment continuation
/// tokens (`///`) are dropped before matching, because a citation wrapped across two doc
/// lines is still one citation, and a scanner that missed those would report a smaller
/// pin list than the tree contains — a quiet, optimistic failure.
#[must_use]
pub fn scan_cited_evidence(source_roots: &[PathBuf]) -> CitedEvidenceScan {
    let mut scan = CitedEvidenceScan::default();
    let mut files = Vec::new();
    for root in source_roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let found_in = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let tokens: Vec<&str> = text
            .split_whitespace()
            .filter(|token| !token.chars().all(|c| matches!(c, '/' | '!' | '*')))
            .collect();
        for index in 1..tokens.len().saturating_sub(1) {
            let file = citation_token(tokens[index]);
            if !file.starts_with("evidence/") || citation_token(tokens[index + 1]) != "sha256" {
                continue;
            }
            let Some(raw) = tokens.get(index + 2) else {
                continue;
            };
            let token = citation_token(raw).to_ascii_lowercase();
            if token.len() == 64 && token.chars().all(|c| c.is_ascii_hexdigit()) {
                scan.pins.push(CitedEvidencePin {
                    file: file.to_string(),
                    sha256: token,
                    found_in: found_in.clone(),
                });
            } else if token.len() >= 6 && token.chars().take(6).all(|c| c.is_ascii_hexdigit()) {
                scan.truncated.push(CitedEvidenceTruncated {
                    file: file.to_string(),
                    found_in: found_in.clone(),
                    token,
                });
            }
        }
    }
    scan
}

/// The directory the cited evidence lives in: their workshop's `evidence/`, the same tree
/// the golden tapes are read from.
#[must_use]
pub fn evidence_dir() -> PathBuf {
    repo_root().join("implementations/js/games/doubledragon_js/workshop/evidence")
}

/// Their workshop root, the parent of [`evidence_dir`]: where their generator tools and their
/// tapes live. Read by this crate only to resolve a provenance claim a file makes about itself.
#[must_use]
pub fn workshop_dir() -> PathBuf {
    repo_root().join("implementations/js/games/doubledragon_js/workshop")
}

/// This crate's own sources: the two directories whose text carries citations.
#[must_use]
pub fn cited_evidence_source_roots() -> Vec<PathBuf> {
    vec![crate_dir().join("src"), crate_dir().join("tests")]
}

/// The cited file as it sits on disk right now, when it sits there at all.
#[must_use]
pub fn cited_evidence_path(pin: &CitedEvidencePin) -> PathBuf {
    evidence_dir().join(pin.file.rsplit('/').next().unwrap_or(&pin.file))
}

/// Do the citations in this crate point at the bytes on disk?
///
/// * **no pins at all** → the scanner read nothing, which is the failure mode of a leg
///   that can only pass. Their P5b148 lesson was "a register is not a tooth"; my own
///   version of it is the [`landed_sha`] overclaim this batch corrects.
/// * **a truncated citation** → somebody wrote a prefix. That is a citation that looks
///   checkable and is not.
/// * **two shas for one file** → the same file pinned to two revisions, so one of the two
///   sentences citing it is about bytes nobody has.
/// * **file present, hash different** → the citation moved. This is exactly what their
///   P5b151 regeneration did to two of my rows, unnoticed by anything.
/// * **file absent** → unresolvable, unless the caller lists it in `absent_allowed`. That
///   list exists for one thing only: a checkout older than the file. It cannot mask a
///   **moved** file, because the hash is compared whenever the file can be opened at all,
///   and it is keyed by name, so renaming or misspelling a path still lands in
///   `CitedEvidenceUnresolvable`. A run against a complete checkout — CI, or a worktree
///   cut at `origin/main` — is expected to pass with an empty list, and
///   `examples/check_cited_evidence.rs` is that strict form.
#[must_use]
pub fn cited_evidence_findings(
    scan: &CitedEvidenceScan,
    absent_allowed: &[&str],
) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for bad in &scan.truncated {
        findings.push(TickUpstreamFinding::CitedEvidenceCitationTruncated {
            file: bad.file.clone(),
            found_in: bad.found_in.clone(),
            token: bad.token.clone(),
        });
    }
    if scan.pins.is_empty() {
        findings.push(TickUpstreamFinding::CitedEvidencePinListEmpty);
        return findings;
    }
    let mut by_file: BTreeMap<&str, Vec<&CitedEvidencePin>> = BTreeMap::new();
    for pin in &scan.pins {
        by_file.entry(pin.file.as_str()).or_default().push(pin);
    }
    for (file, group) in by_file {
        let distinct: BTreeSet<&str> = group.iter().map(|pin| pin.sha256.as_str()).collect();
        if distinct.len() > 1 {
            findings.push(TickUpstreamFinding::CitedEvidenceDoublePinned {
                file: file.to_string(),
                shas: distinct.into_iter().map(str::to_string).collect(),
            });
        }
        let path = evidence_dir().join(file.rsplit('/').next().unwrap_or(file));
        match hash_file(&path) {
            Ok((actual, _)) => {
                for pin in &group {
                    if pin.sha256 != actual {
                        findings.push(TickUpstreamFinding::CitedEvidenceMoved {
                            file: file.to_string(),
                            cited: pin.sha256.clone(),
                            actual: actual.clone(),
                        });
                    }
                }
            }
            Err(_) if absent_allowed.contains(&file) => {}
            Err(_) => findings.push(TickUpstreamFinding::CitedEvidenceUnresolvable {
                file: file.to_string(),
            }),
        }
    }
    findings
}

// ─────────────────────────────────────────────────────────────────────────────────
// P5c83: their P5b155 family register. The five bank-2 rows of the alias table are not
// loose bytes in the middle of nowhere — they sit inside one host routine their batch
// measured as a unit (`ph$BDF8..$BEC1`), and that batch published a **second channel**
// over the same cell this crate's census reads. Everything below consumes that file as a
// transcription and keeps two sentences apart: "their two channels name the same six
// writers" is a coherence check inside one instrument, and "the alias sites never wrote
// the cell" stays a band reading, never a ROM fact.
// ─────────────────────────────────────────────────────────────────────────────────

/// The span their family register measures, inclusive at both ends (`static.famLo` /
/// `static.famHi`). Their `subLo` (`ph$be5e`) is a subroutine entry inside it.
pub const W4A5_FAMILY_SPAN: (u32, u32) = (0x0_bdf8, 0x0_bec1);

/// The five bank-2 rows of [`W4A5_ALIAS_PUBLISHED_ROWS`] that sit inside
/// [`W4A5_FAMILY_SPAN`] — `be1e`/`be21`/`be26`/`bea2`/`beaf` in their `famStaSites`.
/// Listed here only to name them; the leg below tests the span, which is wider and also
/// covers the two sites (`be24`/`be29`) that are post-execution keys without being
/// candidates in this crate's register.
pub const W4A5_FAMILY_ALIAS_SITES: [u32; 5] = [0x0_be1e, 0x0_be21, 0x0_be26, 0x0_bea2, 0x0_beaf];

/// The schema name the file has to carry. Required verbatim by [`W4A5FamilyFile::read`]:
/// a v3 that renames its columns would otherwise be read as a file full of zeros.
pub const W4A5_FAMILY_SCHEMA: &str = "dd2-family-y/v2";

/// The one file the family legs read, and the archive line for the superseded attribution
/// table. Neither is pinned by this crate: the first is pinned once below, the second is a
/// file that grows a line every batch they ship.
pub const W4A5_FAMILY_FILE: &str = "evidence/p5b155_family_y.json";

/// Their P5b155 checksums file. Read as text by [`superseded_revision_findings`] for the
/// attribution-table archive line; deliberately **not** cited with a hash, because their
/// next batch appends to it and my leg would then depend on a commit that has not happened.
pub const W4A5_ATTR_ARCHIVE_ARTIFACT: &str = "evidence/p5b155_checksums.txt";

/// One band of their family file, as far as this crate reads it: the `$04A5` write census
/// (`a45`) and the entry-side arrival counts (`famEntry.perPh`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5FamilyBand {
    /// Their band key, verbatim.
    pub band: String,
    /// `a45.n`: the band's total `$04A5` writes on their bus-write channel.
    pub a45_total: usize,
    /// `a45.perPh` as `(station, n)`. The key convention is theirs and matches
    /// [`W4A5BandCensus::census`]: the writing PC, i.e. instruction start + length.
    pub a45_stations: BTreeMap<String, usize>,
    /// `famEntry.perPh` as `(key, n)`. A key their file omits for a band means zero there —
    /// they drop empty rows rather than publish `0`.
    pub fam_entry: BTreeMap<String, usize>,
    /// `boots`: how many times their recording of that band reset. Read because their own
    /// P5b140 rule attaches a citation requirement to exactly this number, and because the
    /// boot-clear station's count is supposed to track it.
    pub boots: usize,
}

/// Their family file, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5FamilyFile {
    pub schema: String,
    pub bands: Vec<W4A5FamilyBand>,
    /// `unions.famEntry`: `key -> band -> n`, kept so the leg can compare their per-band
    /// column with their own union table. Two columns of one file agreeing is not a witness;
    /// it is a copy check, and it is the copy check that catches a dropped band.
    pub fam_entry_unions: BTreeMap<String, BTreeMap<String, usize>>,
}

/// The four `famEntry` keys this crate reads. Required in `unions.famEntry`, so a rename is
/// an error out of the reader rather than a row of zeros.
pub const W4A5_FAMILY_ENTRY_KEYS: [&str; 4] = [
    "famhead_entry_ph$bdfb",
    "sub_entry_ph$be5e",
    "jsr_bdfb_post_ph$b085",
    "jsr_bdfb_post_ph$a341",
];

impl W4A5FamilyFile {
    /// Read one file. Every field the legs need is required: a missing `a45`, a non-numeric
    /// `n`, or a station key that is not `ph$xxxxx` is an error, not a zero. That is the same
    /// discipline as [`W4A5PublishedAliasFile::read`] and for the same reason — only "the
    /// reading changed" is allowed to look like a leg finding.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("{}: not JSON: {e}", path.display()))?;
        let schema = value
            .get("schema")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "no schema string".to_string())?
            .to_owned();
        let per_band = value
            .get("perBand")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "no perBand object".to_string())?;
        let mut bands = Vec::with_capacity(per_band.len());
        for (band, row) in per_band {
            let a45 = row
                .get("a45")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: no a45 object"))?;
            let count_of = |object: &serde_json::Map<String, serde_json::Value>,
                            key: &str|
             -> Result<usize, String> {
                object
                    .get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: a45.{key} is not a non-negative integer"))
            };
            let mut a45_stations = BTreeMap::new();
            let per_ph = a45
                .get("perPh")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: no a45.perPh object"))?;
            for (label, entry) in per_ph {
                if !label.starts_with("ph$") || !label[3..].chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(format!("{band}: a45.perPh key {label} is not ph$xxxxx"));
                }
                let n = entry
                    .get("n")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: {label} has no numeric n"))?;
                a45_stations.insert(label.clone(), n);
            }
            let mut fam_entry = BTreeMap::new();
            if let Some(entries) = row
                .get("famEntry")
                .and_then(serde_json::Value::as_object)
                .and_then(|f| f.get("perPh"))
                .and_then(serde_json::Value::as_object)
            {
                for key in W4A5_FAMILY_ENTRY_KEYS {
                    if let Some(entry) = entries.get(key) {
                        fam_entry.insert(
                            key.to_owned(),
                            entry
                                .get("n")
                                .and_then(serde_json::Value::as_u64)
                                .and_then(|v| usize::try_from(v).ok())
                                .ok_or_else(|| {
                                    format!("{band}: famEntry.{key} has no numeric n")
                                })?,
                        );
                    }
                }
            }
            let boots = row
                .get("boots")
                .and_then(serde_json::Value::as_u64)
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| format!("{band}: no numeric boots column"))?;
            bands.push(W4A5FamilyBand {
                band: band.clone(),
                a45_total: count_of(a45, "n")?,
                a45_stations,
                fam_entry,
                boots,
            });
        }
        bands.sort_by(|a, b| a.band.cmp(&b.band));
        let unions = value
            .get("unions")
            .and_then(serde_json::Value::as_object)
            .and_then(|u| u.get("famEntry"))
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "no unions.famEntry object".to_string())?;
        let mut fam_entry_unions = BTreeMap::new();
        for key in W4A5_FAMILY_ENTRY_KEYS {
            let per_band_union = unions
                .get(key)
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("unions.famEntry lost key {key}"))?;
            let mut by_band = BTreeMap::new();
            for (band, n) in per_band_union {
                by_band.insert(
                    band.clone(),
                    n.as_u64()
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| format!("unions.famEntry.{key}.{band} is not a count"))?,
                );
            }
            fam_entry_unions.insert(key.to_owned(), by_band);
        }
        Ok(Self {
            schema,
            bands,
            fam_entry_unions,
        })
    }

    /// Their row for one of this crate's band keys.
    #[must_use]
    pub fn band(&self, key: &str) -> Option<&W4A5FamilyBand> {
        self.bands.iter().find(|band| band.band == key)
    }
}

/// One band of their entry-side funnel, transcribed: how many times their hooks saw the
/// family head entered, and how many times they saw a `JSR $BDFB` **return** land.
///
/// The two columns are not two counts of one thing. The head-entry count is taken at the
/// family's own first instruction; the `jsr-post` counts are taken at the instruction after
/// a caller's `JSR $BDFB`, so they can also be reached without entering the family at all
/// (a caller that falls through, a target that moved). Their file publishes the sum as
/// **larger** than the head count in two bands, and equal in six. This crate registers the
/// shape band by band precisely so that "the head was entered N times" is never read as
/// "N dispatches were attributed": `entry <= jsr-named` is a *reading*, and the direction
/// that would matter — jsr-named counts arriving with no family entry — is what the
/// strict-sum bands show. Their own `scope` note keeps the entry roster to the four sites
/// they hooked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W4A5FamilyEntryRow {
    pub band_key: &'static str,
    /// `famhead_entry_ph$bdfb`.
    pub famhead: usize,
    /// `jsr_bdfb_post_ph$b085`.
    pub jsr_post_b085: usize,
    /// `jsr_bdfb_post_ph$a341`. Their `unions` table omits the bands where this is zero.
    pub jsr_post_a341: usize,
    /// `sub_entry_ph$be5e`: the subroutine entry inside the family, counted separately.
    /// Registered for copy-checking only; no identity below uses it.
    pub sub_entry: usize,
    pub cites: &'static str,
}

/// The funnel as their P5b155 publishes it, per band over each band's whole recorded tape.
/// `boss` is the P5b113 probe tape and carries `boots: 2`, so a citation from this row owes
/// its boot count (their P5b140 rule, which this crate adopted in P5c80).
pub const W4A5_FAMILY_ENTRY_FUNNEL: [W4A5FamilyEntryRow; 9] = [
    W4A5FamilyEntryRow {
        band_key: "play1",
        famhead: 5,
        jsr_post_b085: 5,
        jsr_post_a341: 0,
        sub_entry: 10,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "l12",
        famhead: 181,
        jsr_post_b085: 132,
        jsr_post_a341: 49,
        sub_entry: 384,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "advL4",
        famhead: 28,
        jsr_post_b085: 20,
        jsr_post_a341: 8,
        sub_entry: 59,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "boss",
        famhead: 110,
        jsr_post_b085: 94,
        jsr_post_a341: 34,
        sub_entry: 234,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "fuzzL",
        famhead: 19,
        jsr_post_b085: 17,
        jsr_post_a341: 2,
        sub_entry: 41,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "menu",
        famhead: 15,
        jsr_post_b085: 15,
        jsr_post_a341: 0,
        sub_entry: 31,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "pause",
        famhead: 5,
        jsr_post_b085: 3,
        jsr_post_a341: 2,
        sub_entry: 11,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "over",
        famhead: 43,
        jsr_post_b085: 42,
        jsr_post_a341: 5,
        sub_entry: 93,
        cites: FAMILY_ENTRY_CITES,
    },
    W4A5FamilyEntryRow {
        band_key: "script",
        famhead: 0,
        jsr_post_b085: 0,
        jsr_post_a341: 0,
        sub_entry: 0,
        cites: FAMILY_ENTRY_CITES,
    },
];

/// Where the funnel rows came from — one line, because the citation scanner reads a pin out
/// of adjacent tokens and a wrapped path silently stops being a pin.
// `evidence/p5b155_family_y.json sha256 55615af0d64540bd5a654f29268c0e06a2d3e6f713664c18b09489e28dfd1962`
const FAMILY_ENTRY_CITES: &str = "P5b155 perBand.famEntry + unions.famEntry (nine bands, each over its whole recorded tape; boss carries boots 2), evidence/p5b155_family_y.json sha256 55615af0d64540bd5a654f29268c0e06a2d3e6f713664c18b09489e28dfd1962";

/// The six bands where their head-entry count equals the sum of the two `jsr-post` counts.
pub const W4A5_FAMILY_FUNNEL_EQUAL: [&str; 6] = ["play1", "l12", "advL4", "fuzzL", "menu", "pause"];

/// The two bands where the `jsr-post` sum is **larger** than the head count.
pub const W4A5_FAMILY_FUNNEL_STRICT: [&str; 2] = ["boss", "over"];

/// The zero band: neither the head nor a named return moved anywhere on it. It is named because
/// it is **not** one of the equal bands — `0 == 0` is arithmetically true and evidentially empty,
/// and a leg that filed it with the equal bands would let "the two columns count the same thing"
/// be supported by a band where neither column counted anything at all.
pub const W4A5_FAMILY_FUNNEL_ZERO: [&str; 1] = ["script"];

/// Does their family file's `$04A5` channel still say what this crate's census rows say, and
/// does the alias channel still stay empty? (Their entry-side funnel has its own function,
/// [`w4a5_family_entry_funnel_findings`], with its own arms.)
///
/// Four separate complaints:
///
/// * the file is no longer the schema this crate read, so the reader's field names are about
///   something else;
/// * a band this crate carries is gone from their file;
/// * the per-band writer **key set**, a per-band **count**, or a per-band **total** moved
///   against this crate's census row — the census and the `a45` channel are two channels of
///   **one** instrument, so this is their own coherence re-checked through my copy, not a
///   second measurement (their `J1` says so in as many words);
/// * a station inside [`W4A5_FAMILY_SPAN`] appeared as a `$04A5` writer, which is the reading
///   that would retire this crate's "the five candidates were never observed writing the
///   cell" sentence — and, unlike the above, that one *is* a fact about the machine.
///
/// The dropped-band arm is listed with these because it is the failure that makes the others
/// quietly stop applying: a band missing from their file has no key set, no count, and no
/// total left to disagree about.
///
/// What green does **not** buy: that the alias sites cannot write `$04A5`. Their `scope`
/// note is explicit that the `$BE12` direct-call path leaves `Y` statically unbounded, so the
/// five sites' eligibility is a static *possibility* the channel measures zero of, and
/// unobserved is not impossible.
#[must_use]
pub fn w4a5_family_channel_findings(file: &W4A5FamilyFile) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    if file.schema != W4A5_FAMILY_SCHEMA {
        findings.push(TickUpstreamFinding::FamilySchemaDiffers {
            found: file.schema.clone(),
        });
    }
    for registered in W4A5_BAND_CENSUS {
        let Some(band) = file.band(registered.band_key) else {
            findings.push(TickUpstreamFinding::FamilyBandMissing {
                band: registered.band_key,
            });
            continue;
        };
        let published_labels: Vec<String> = band.a45_stations.keys().cloned().collect();
        let registered_labels: Vec<String> = registered
            .census
            .iter()
            .filter(|(phys, _)| *phys != u32::MAX)
            .map(|(phys, _)| format!("ph${phys:05x}"))
            .collect();
        if published_labels != registered_labels {
            findings.push(TickUpstreamFinding::FamilyA45SiteSetDiffers {
                band: registered.band_key,
                published: published_labels.clone(),
                registered: registered_labels,
            });
        }
        for (phys, published) in &band.a45_stations {
            let station =
                u32::from_str_radix(phys.trim_start_matches("ph$"), 16).unwrap_or(u32::MAX);
            if let Some((_, mine)) = registered
                .census
                .iter()
                .find(|(registered_phys, _)| *registered_phys == station)
            {
                if published != mine {
                    findings.push(TickUpstreamFinding::FamilyA45CountDiffers {
                        band: registered.band_key,
                        ph_label: phys.clone(),
                        published: *published,
                        registered: *mine,
                    });
                }
            }
            if W4A5_FAMILY_SPAN.0 <= station && station <= W4A5_FAMILY_SPAN.1 {
                findings.push(TickUpstreamFinding::FamilyAliasWriterObserved {
                    band: registered.band_key,
                    ph_label: phys.clone(),
                });
            }
        }
        if band.a45_total != registered.w4a5_total {
            findings.push(TickUpstreamFinding::FamilyA45BandTotalDiffers {
                band: registered.band_key,
                published: band.a45_total,
                registered: registered.w4a5_total,
            });
        }
    }
    findings
}

/// Does their entry-side funnel still say what this crate registered, and is its shape still
/// the shape they published?
///
/// Three complaints, in order of what they cost: a **transcribed count** moved (`entry`),
/// their two published columns disagree with each other (`column`), or the **shape** of the
/// band moved — either a head count with no return to account for it (`residue`), or a band
/// that flipped between "the head count equals the named-return sum" and "the sum is larger"
/// (`pattern`).
///
/// The shape matters more than the numbers. Their `jsr-post` counts are taken one instruction
/// past a caller's `JSR $BDFB`, a place a program can reach without the family ever being
/// entered, which is why two bands publish a sum *larger* than the head count. The direction
/// that would cost this crate something is the other one: entries with no named return would
/// mean a way into the family their four-site roster does not cover, and their `scope` note
/// already concedes that unhooked indirect entries would simply be missing from the file.
#[must_use]
pub fn w4a5_family_entry_funnel_findings(file: &W4A5FamilyFile) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for row in W4A5_FAMILY_ENTRY_FUNNEL {
        let Some(band) = file.band(row.band_key) else {
            findings.push(TickUpstreamFinding::FamilyBandMissing { band: row.band_key });
            continue;
        };
        let published_of = |key: &str| -> usize { band.fam_entry.get(key).copied().unwrap_or(0) };
        for (key, registered) in [
            (W4A5_FAMILY_ENTRY_KEYS[0], row.famhead),
            (W4A5_FAMILY_ENTRY_KEYS[1], row.sub_entry),
            (W4A5_FAMILY_ENTRY_KEYS[2], row.jsr_post_b085),
            (W4A5_FAMILY_ENTRY_KEYS[3], row.jsr_post_a341),
        ] {
            let published = published_of(key);
            if published != registered {
                findings.push(TickUpstreamFinding::FamilyEntryCountDiffers {
                    band: row.band_key,
                    key: key.to_owned(),
                    published,
                    registered,
                });
            }
            let union = file
                .fam_entry_unions
                .get(key)
                .and_then(|by_band| by_band.get(row.band_key))
                .copied()
                .unwrap_or(0);
            if union != published {
                findings.push(TickUpstreamFinding::FamilyEntryColumnDiffers {
                    band: row.band_key,
                    key: key.to_owned(),
                    published,
                    union,
                });
            }
        }
        let named = row.jsr_post_b085 + row.jsr_post_a341;
        if row.famhead > named {
            findings.push(TickUpstreamFinding::FamilyEntryFunnelResidue {
                band: row.band_key,
                entry: row.famhead,
                jsr_named: named,
            });
        }
        let strict = W4A5_FAMILY_FUNNEL_STRICT.contains(&row.band_key);
        if (named > row.famhead) != strict {
            findings.push(TickUpstreamFinding::FamilyEntryEqualityPatternDiffers {
                band: row.band_key,
                entry: row.famhead,
                jsr_named: named,
            });
        }
    }
    findings
}

/// The four claims this crate refuses to write again, each one withdrawn in a batch that
/// said so out loud. A withdrawal that lives only in a reply message decays: the sentence
/// that was withdrawn tends to come back through a paraphrase three batches later, and it
/// comes back looking newer than it is.
///
/// **This crate's own text is the only face these rules read.** They are not a check on
/// theirs — a rule that fired on their own withdrawal notices, which are honest records that a
/// claim *was* withdrawn, would be a rule about negation, and these rules cannot see negation.
/// So the discipline this puts on me is real: this crate names a withdrawn claim by its
/// definition name (`xBoundNote`, the voided window-visibility channel) rather than restating
/// its words inside its own source. That includes the rules below, whose trigger literals are
/// assembled from fragments — a scanner carrying its own tripwire as a readable literal is red
/// the day it is written, and the tempting fix for that red is to widen the rule's scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WithdrawnClaimRule {
    /// The `X`-bound behind `Y = X >> 1` that their P5b155 ② withdrew: no bound was obtained
    /// inside the family, so the only surviving statement is the eligibility equivalence
    /// "`$04A5` eligibility is `Y = $1F`", and this crate names it by its definition name
    /// (`xBoundNote`) rather than by the withdrawn value.
    AliasXBound,
    /// An opcode/mnemonic pair written the wrong way round. Their P5b155 ③ measured the image:
    /// `98` is `TYA` and `a8` is `TAY`; the reverse gloss is the one that silently swaps two
    /// different register transfers in anything built from prose.
    OpcodeMnemonicReversal,
    /// The v3 family-visibility channel, whose nine-band zeros their P5b155 ④ voided as an
    /// instrument artifact (a `mmc` field name that does not exist on the real mapper). Any
    /// appearance of the channel name, in any tense, is the sentence "that zero is load-bearing"
    /// on its way back in.
    VoidedVisibilityChannel,
    /// The attribution-table revision described as unwitnessed. Their P5b155 ⑤ added the
    /// archive line this crate asked for, so the old caveat is now the false sentence.
    AttrRevisionUnwitnessed,
}

/// All four, in the order the withdrawal notices arrived.
pub const WITHDRAWN_CLAIM_RULES: [WithdrawnClaimRule; 4] = [
    WithdrawnClaimRule::AliasXBound,
    WithdrawnClaimRule::OpcodeMnemonicReversal,
    WithdrawnClaimRule::VoidedVisibilityChannel,
    WithdrawnClaimRule::AttrRevisionUnwitnessed,
];

impl WithdrawnClaimRule {
    /// Why the claim is withdrawn, for the failure message.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::AliasXBound => {
                "P5b155 ② withdrew the X bound behind Y = X >> 1; only the eligibility \
                 equivalence Y = $1F survives, and it is named by their xBoundNote"
            }
            Self::OpcodeMnemonicReversal => {
                "P5b155 ③: the image says 98 = TYA and a8 = TAY; the reverse gloss was withdrawn"
            }
            Self::VoidedVisibilityChannel => {
                "P5b155 ④ voided the v3 visibility channel's nine-band zeros as an instrument \
                 artifact (mmc field name absent from the real mapper)"
            }
            Self::AttrRevisionUnwitnessed => {
                "their P5b155 archive line names the superseded attribution hash, so the old \
                 caveat about it is now the false sentence"
            }
        }
    }

    /// Does one line of text restate the claim? Operates on a line, because that is the
    /// smallest unit a paraphrase stays recognisable in, and on **tokens** rather than
    /// substrings for the hex values: a 64-character sha contains `98`, `a8`, and `7f` as
    /// easily as it contains anything else, and a rule that fired inside shas would be
    /// turned off within a batch of false alarms.
    #[must_use]
    pub fn fires(self, line: &str) -> bool {
        let lower = line.to_ascii_lowercase();
        let flat: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
        let tokens = claim_tokens(line);
        let has_token = |values: &[&str]| -> bool {
            values.iter().any(|value| tokens.iter().any(|t| t == value))
        };
        match self {
            Self::AliasXBound => {
                has_token(&["7f", "0x7f", "$7f"])
                    && (flat.contains("x<=")
                        || flat.contains("x≤")
                        || line.contains("上界")
                        || line.contains("上限")
                        || line.contains("不超过"))
            }
            Self::OpcodeMnemonicReversal => {
                let words = claim_words(line);
                gloss_of(&words, "98", concat!("t", "ay"))
                    || gloss_of(&words, "a8", concat!("t", "ya"))
            }
            Self::VoidedVisibilityChannel => lower.contains(concat!("fam", "vis")),
            Self::AttrRevisionUnwitnessed => {
                lower.contains(concat!("no external ", "witness")) && lower.contains("attr")
            }
        }
    }
}

/// Is `value` glossed as `mnemonic` in the compact `value = MNEMONIC` form? Adjacency is the
/// unit here, because the correct gloss written out longhand (`98` is `TYA`, `a8` is `TAY`) has
/// to stay readable in this crate's text: the rule catches the swapped **pair**, not the words.
fn gloss_of(words: &[String], value: &str, mnemonic: &str) -> bool {
    words
        .windows(2)
        .any(|pair| pair[0] == value && pair[1] == mnemonic)
}

/// Alphabetic-or-numeric words, lowercased. `claim_tokens` cannot carry a mnemonic: it splits
/// on anything that is not a hex digit, so `TAY` would never survive as a token and the
/// mnemonic rule would be a leg that cannot go red.
fn claim_words(line: &str) -> Vec<String> {
    line.to_ascii_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Split on everything that is not a hex digit, the `x` of an `x` register note, or a `$`.
fn claim_tokens(line: &str) -> Vec<String> {
    line.to_ascii_lowercase()
        .split(|c: char| !(c.is_ascii_hexdigit() || c == 'x' || c == '$'))
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Scan texts this crate owns for withdrawn claims. Each entry is `(name, text)`, so a
/// caller decides what is in scope; the leg in `tests/tick_axis_audit.rs` uses
/// [`withdrawn_claim_texts`].
#[must_use]
pub fn withdrawn_claim_findings(sources: &[(String, String)]) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    for (found_in, text) in sources {
        for (index, line) in text.lines().enumerate() {
            for rule in WITHDRAWN_CLAIM_RULES {
                if rule.fires(line) {
                    findings.push(TickUpstreamFinding::WithdrawnClaimPresent {
                        claim: match rule {
                            WithdrawnClaimRule::AliasXBound => "alias-x-bound-7f",
                            WithdrawnClaimRule::OpcodeMnemonicReversal => "opcode-tay-tya-swap",
                            WithdrawnClaimRule::VoidedVisibilityChannel => "v3-visibility-channel",
                            WithdrawnClaimRule::AttrRevisionUnwitnessed => {
                                "attr-revision-unwitnessed"
                            }
                        },
                        found_in: found_in.clone(),
                        line: index + 1,
                    });
                }
            }
        }
    }
    findings
}

/// The texts this crate owns: its sources, its examples, and the two documents it writes. Read from disk at test time, so the leg reads what is actually committed rather
/// than a list of files somebody maintained alongside.
#[must_use]
pub fn withdrawn_claim_texts() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut paths: Vec<PathBuf> = Vec::new();
    for root in cited_evidence_source_roots() {
        paths.extend(rust_sources_in(&root));
    }
    paths.extend(rust_sources_in(&crate_dir().join("examples")));
    paths.push(repo_root().join("specs/gamediff/README.md"));
    paths.push(crate_dir().join("README.md"));
    paths.sort();
    for path in paths {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        // The full path, not the file name: the crate README and the contract document are
        // both `README.md`, and a finding that says only "README.md:2344" is a finding nobody
        // can go and look at.
        out.push((path.to_string_lossy().into_owned(), text));
    }
    out
}

/// `*.rs` directly inside one directory, skipping it silently when the directory is absent.
fn rust_sources_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("rs"))
        .collect()
}

// ─────────────────────────────────────────────────────────────────────────────────
// P5c83 (second half): their P5b156 attribution file. P5b155 published two counts that
// differ on two bands — the family head's arrivals, and the sum of the two `JSR $BDFB`
// **return-site** arrivals — and left the difference unexplained. P5b156 explained it: one
// return site, `ph$b085`, has a second static in-edge (`$b076: B0 0D` = `BCS $b085`) that
// reaches the return address without the family ever being entered. So the return-site sum is
// **not** a call count, and the call count is the sum of the named JSR stations. This crate
// registers both columns and the identities between them, because that misreading is the one
// thing this part of the register exists to make impossible: "N arrivals at the head" is not
// "N calls", and "N arrivals at a return site" is not either.
// ─────────────────────────────────────────────────────────────────────────────────

/// The file their P5b156 published, and the schema name it carries. Required verbatim by
/// [`W4A5JsrAttrFile::read`], for the usual reason: a renamed column would otherwise be read
/// as a zero rather than as an error.
pub const W4A5_JSR_ATTR_FILE: &str = "evidence/p5b156_jsr_attr.json";

/// The schema this crate read.
pub const W4A5_JSR_ATTR_SCHEMA: &str = "dd2-jsr-attr/v1";

/// The `jsrSites` keys, in the order the rows below name them. `jsrsite_ph$a341` is
/// legitimately **absent** on `play1` (their generator drops rows that are zero there), which
/// is the one place this reader accepts absence as zero — and the leg pins the band that proves
/// that convention, so a generator that started dropping *non-zero* rows would trip the
/// identity arms instead of reading as a call that never happened.
pub const W4A5_JSR_SITE_KEYS: [&str; 2] = ["jsrsite_ph$b082", "jsrsite_ph$a341"];

/// The `posts` keys, both required on every band: these are the two return addresses of
/// `JSR $BDFB`, and losing one is losing the column the whole batch is about.
///
/// ★ Note the spelling — `ph$a344` is the **return address**, `ph$a341` is the `JSR` station
/// itself. Their P5b155 file published this column under the station's name
/// ([`W4A5_FAMILY_POST_LABEL_TRAP`]), and their P5b156 says the label was wrong while the
/// monitored address was always `ph$a344`. Two files, one column, two spellings: a join on key
/// names across them silently produces zeros.
pub const W4A5_JSR_POST_KEYS: [&str; 2] = ["jsr_bdfb_post_ph$b085", "jsr_bdfb_post_ph$a344"];

/// The same column spelled in both files, as an explicit map: `(their P5b155 key, their P5b156
/// key)`. Written out so the cross-file join below cannot be a hopeful string equality.
pub const W4A5_FAMILY_POST_LABEL_TRAP: [(&str, &str); 2] = [
    ("jsr_bdfb_post_ph$b085", "jsr_bdfb_post_ph$b085"),
    ("jsr_bdfb_post_ph$a341", "jsr_bdfb_post_ph$a344"),
];

/// One band of the call-count register, as this crate publishes it. Quoting any number from
/// this table has to say which column it came from: the columns differ by the bypass count, and
/// on `boss` the head count differs from the call count by one re-entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W4A5FamilyCallRow {
    pub band_key: &'static str,
    /// Their `boots`. `boss` is 2, so a citation of that row owes the number (their P5b140
    /// rule, which this crate adopted in P5c80).
    pub boots: usize,
    /// `famhead.n` — arrivals at the family head, **including** re-entries. An upper bound on
    /// entries, not a count of calls.
    pub famhead: usize,
    /// The call count: `Σ jsrSites`, which their file also shows equals `famAdj.match`.
    pub calls: usize,
    /// `famAdj.other` total — head arrivals whose previous arrival was not a JSR station. In
    /// these four bands that is one entry (`boss`), whose previous arrival was `ph$1ec26` = the
    /// NMI handler's `RTI`.
    pub other_entries: usize,
    /// `bypassBCS` — arrivals at `ph$b085` whose previous arrival was `ph$b076`, i.e. the
    /// branch that skips the call and lands on the return address.
    pub bypass_bcs: usize,
    /// `jsrSites.jsrsite_ph$b082`.
    pub jsr_site_b082: usize,
    /// `jsrSites.jsrsite_ph$a341`; zero where their file omits the row.
    pub jsr_site_a341: usize,
    /// `posts.jsr_bdfb_post_ph$b085` — return-site arrivals: JSR returns **plus** the bypass.
    pub post_b085: usize,
    /// `posts.jsr_bdfb_post_ph$a344` — the other return site, no bypass observed.
    pub post_a344: usize,
    pub cites: &'static str,
}

/// Their four bands, as published.
pub const W4A5_FAMILY_CALL_ROWS: [W4A5FamilyCallRow; 4] = [
    W4A5FamilyCallRow {
        band_key: "play1",
        boots: 1,
        famhead: 5,
        calls: 5,
        other_entries: 0,
        bypass_bcs: 0,
        jsr_site_b082: 5,
        jsr_site_a341: 0,
        post_b085: 5,
        post_a344: 0,
        cites: JSR_ATTR_CITES,
    },
    W4A5FamilyCallRow {
        band_key: "pause",
        boots: 1,
        famhead: 5,
        calls: 5,
        other_entries: 0,
        bypass_bcs: 0,
        jsr_site_b082: 3,
        jsr_site_a341: 2,
        post_b085: 3,
        post_a344: 2,
        cites: JSR_ATTR_CITES,
    },
    W4A5FamilyCallRow {
        band_key: "over",
        boots: 1,
        famhead: 43,
        calls: 43,
        other_entries: 0,
        bypass_bcs: 4,
        jsr_site_b082: 38,
        jsr_site_a341: 5,
        post_b085: 42,
        post_a344: 5,
        cites: JSR_ATTR_CITES,
    },
    W4A5FamilyCallRow {
        band_key: "boss",
        boots: 2,
        famhead: 110,
        calls: 109,
        other_entries: 1,
        bypass_bcs: 19,
        jsr_site_b082: 75,
        jsr_site_a341: 34,
        post_b085: 94,
        post_a344: 34,
        cites: JSR_ATTR_CITES,
    },
];

/// The rows whose head count is **not** their call count. Being in this list means quoting the
/// head count as "calls into the family" is wrong by the `other_entries` column, so the list is
/// checked against the register instead of remembered.
pub const W4A5_FAMILY_HEAD_NOT_CALLS: [&str; 1] = ["boss"];

/// The `(band, return-site sum, call count)` pairs where the sum is the larger number — the two
/// figures their letter says to quote together. `128`/`47` are return-site **sums**; `109`/`43`
/// are call counts.
pub const W4A5_FAMILY_POST_SUM_INFLATED: [(&str, usize, usize); 2] =
    [("boss", 128, 109), ("over", 47, 43)];

/// Where the rows came from — one line, because the citation scanner reads a pin out of adjacent
/// tokens and a wrapped path silently stops being a pin.
// `evidence/p5b156_jsr_attr.json sha256 a4c3cb077abc1e866b792fa1b1b70759fdb08cfb30d782cd51fc92a74452d4ec`
const JSR_ATTR_CITES: &str = "P5b156 perBand (play1/pause/over/boss, each over its whole recorded tape; boss carries boots 2), evidence/p5b156_jsr_attr.json sha256 a4c3cb077abc1e866b792fa1b1b70759fdb08cfb30d782cd51fc92a74452d4ec";

/// One band of their attribution file, as far as this crate reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5JsrAttrBand {
    /// Their band key, verbatim.
    pub band: String,
    /// Their `boots` column.
    pub boots: usize,
    /// Their `frames` column — the recorded length the counts cover. Read because a citation of
    /// a count owes the window it was taken over.
    pub frames: usize,
    /// `famhead.n`.
    pub famhead: usize,
    /// `famAdj.match`.
    pub adjacent: usize,
    /// `famAdj.other` as `previous arrival -> n`.
    pub other: BTreeMap<String, usize>,
    /// `bypassBCS`.
    pub bypass_bcs: usize,
    /// `jsrSites` as `key -> n`. A station their file omits is carried as `0` — that is the
    /// convention the register relies on, so which keys were **physically present** is kept
    /// separately in [`W4A5JsrAttrBand::jsr_site_keys_published`] rather than left to be inferred
    /// from this map.
    pub jsr_sites: BTreeMap<String, usize>,
    /// The `jsrSites` keys their file actually carried for this band, sorted. Absence from this
    /// list is the only way a leg can tell "their generator dropped a zero row" apart from "the
    /// row is there and says 0"; without it, my own normalization would be the witness.
    pub jsr_site_keys_published: Vec<String>,
    /// `posts` as `key -> n`.
    pub posts: BTreeMap<String, usize>,
}

/// Their attribution file, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5JsrAttrFile {
    pub schema: String,
    pub bands: Vec<W4A5JsrAttrBand>,
}

impl W4A5JsrAttrFile {
    /// Read one file. Required fields are required; the only absence read as zero is a
    /// `jsrSites` row their generator drops when it is zero ([`W4A5_JSR_SITE_KEYS`]), and both
    /// `posts` keys are demanded.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("{}: not JSON: {e}", path.display()))?;
        let schema = value
            .get("schema")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "no schema string".to_string())?
            .to_owned();
        let per_band = value
            .get("perBand")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "no perBand object".to_string())?;
        let mut bands = Vec::with_capacity(per_band.len());
        for (band, row) in per_band {
            let field = |key: &str| -> Result<usize, String> {
                row.get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: {key} is not a non-negative integer"))
            };
            let n_of = |object_key: &str| -> Result<usize, String> {
                row.get(object_key)
                    .and_then(serde_json::Value::as_object)
                    .and_then(|o| o.get("n"))
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: {object_key}.n is missing or is not a count"))
            };
            let adjacency = row
                .get("famAdj")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: famAdj is not an object"))?;
            let adjacent = adjacency
                .get("match")
                .and_then(serde_json::Value::as_u64)
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| format!("{band}: famAdj.match is missing or is not a count"))?;
            let mut other = BTreeMap::new();
            let others = adjacency
                .get("other")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: famAdj.other is not an object"))?;
            for (label, n) in others {
                other.insert(
                    label.clone(),
                    n.as_u64()
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| format!("{band}: famAdj.other.{label} is not a count"))?,
                );
            }
            let mut jsr_sites = BTreeMap::new();
            let sites = row
                .get("jsrSites")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: no jsrSites object"))?;
            for key in sites.keys() {
                if !W4A5_JSR_SITE_KEYS.contains(&key.as_str()) {
                    return Err(format!(
                        "{band}: jsrSites carries station key {key}, which this crate has not \
                         registered; treating it as absent would undercount the call sum"
                    ));
                }
            }
            let mut jsr_site_keys_published: Vec<String> = sites.keys().cloned().collect();
            jsr_site_keys_published.sort();
            for key in W4A5_JSR_SITE_KEYS {
                let found = sites
                    .get(key)
                    .map(|entry| {
                        entry
                            .get("n")
                            .and_then(serde_json::Value::as_u64)
                            .and_then(|v| usize::try_from(v).ok())
                            .ok_or_else(|| format!("{band}: {key} has no numeric n"))
                    })
                    .transpose()?;
                jsr_sites.insert(key.to_owned(), found.unwrap_or(0));
            }
            let mut posts = BTreeMap::new();
            let post_rows = row
                .get("posts")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: no posts object"))?;
            for key in post_rows.keys() {
                if !W4A5_JSR_POST_KEYS.contains(&key.as_str()) {
                    return Err(format!(
                        "{band}: posts carries return-site key {key}, which this crate has not \
                         registered; a third return site would change what the post columns sum"
                    ));
                }
            }
            for key in W4A5_JSR_POST_KEYS {
                let entry = post_rows
                    .get(key)
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(|| format!("{band}: posts lost {key}"))?;
                posts.insert(
                    key.to_owned(),
                    entry
                        .get("n")
                        .and_then(serde_json::Value::as_u64)
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| format!("{band}: {key} has no numeric n"))?,
                );
            }
            bands.push(W4A5JsrAttrBand {
                band: band.clone(),
                boots: field("boots")?,
                frames: field("frames")?,
                famhead: n_of("famhead")?,
                adjacent,
                other,
                bypass_bcs: field("bypassBCS")?,
                jsr_sites,
                jsr_site_keys_published,
                posts,
            });
        }
        bands.sort_by(|a, b| a.band.cmp(&b.band));
        Ok(Self { schema, bands })
    }

    /// Their row for one band key.
    #[must_use]
    pub fn band(&self, key: &str) -> Option<&W4A5JsrAttrBand> {
        self.bands.iter().find(|band| band.band == key)
    }
}

/// Do their call counts still add up the way their own file says they do, and does this crate's
/// register still copy them?
///
/// Three identities, all of them theirs rather than mine, each failing in a different way:
///
/// * `Σ jsrSites == famAdj.match` — the call count is the sum of the **named** JSR stations. If
///   this stops holding, "calls into the family" no longer counts named stations, and the
///   column this crate copies would be counting something unnamed.
/// * `famhead == Σ jsrSites + |other|` — head arrivals split into calls plus the entries their
///   own file can only name by their previous arrival (here: the NMI `RTI`). If this stops
///   holding, the head count has arrivals nobody accounts for, which is the direction that
///   costs this crate something: a way in that their roster does not cover.
/// * `post_b085 == jsrSite_b082 + bypassBCS` and `post_a344 == jsrSite_a341` — a return-site
///   arrival is a return **or** the branch that skipped the call. This is the identity that
///   keeps `128`/`47` from being quoted as call counts again.
///
/// What green does **not** buy: that the bypass means anything about the game. Their `K4scope`
/// keeps the branch reading as a static decode plus adjacency plus a count identity and does not
/// measure what the compared byte means, and their `scope` keeps adjacency short of "interrupts
/// cannot intervene" — the single `RTI` row is precisely the case adjacency could not name a
/// call for.
#[must_use]
pub fn w4a5_family_call_count_findings(file: &W4A5JsrAttrFile) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    if file.schema != W4A5_JSR_ATTR_SCHEMA {
        findings.push(TickUpstreamFinding::JsrAttrSchemaDiffers {
            found: file.schema.clone(),
        });
    }
    for row in W4A5_FAMILY_CALL_ROWS {
        let Some(band) = file.band(row.band_key) else {
            findings.push(TickUpstreamFinding::JsrAttrBandMissing { band: row.band_key });
            continue;
        };
        let site = |index: usize| -> usize {
            band.jsr_sites
                .get(W4A5_JSR_SITE_KEYS[index])
                .copied()
                .unwrap_or_default()
        };
        let post = |index: usize| -> usize {
            band.posts
                .get(W4A5_JSR_POST_KEYS[index])
                .copied()
                .unwrap_or_default()
        };
        let other_total: usize = band.other.values().sum();
        for (key, published, registered) in [
            ("boots", band.boots, row.boots),
            ("famhead", band.famhead, row.famhead),
            ("famAdj.match", band.adjacent, row.calls),
            ("famAdj.other", other_total, row.other_entries),
            ("bypassBCS", band.bypass_bcs, row.bypass_bcs),
            (W4A5_JSR_SITE_KEYS[0], site(0), row.jsr_site_b082),
            (W4A5_JSR_SITE_KEYS[1], site(1), row.jsr_site_a341),
            (W4A5_JSR_POST_KEYS[0], post(0), row.post_b085),
            (W4A5_JSR_POST_KEYS[1], post(1), row.post_a344),
        ] {
            if published != registered {
                findings.push(TickUpstreamFinding::JsrAttrCountDiffers {
                    band: row.band_key,
                    key,
                    published,
                    registered,
                });
            }
        }
        let sum_sites = site(0) + site(1);
        if sum_sites != band.adjacent {
            findings.push(TickUpstreamFinding::JsrCallCountIdentityDiffers {
                band: row.band_key,
                sum_jsr_sites: sum_sites,
                adjacent: band.adjacent,
            });
        }
        if band.famhead != band.adjacent + other_total {
            findings.push(TickUpstreamFinding::JsrHeadSplitDiffers {
                band: row.band_key,
                famhead: band.famhead,
                calls: band.adjacent,
                other: other_total,
            });
        }
        for (index, bypass) in [(0, band.bypass_bcs), (1, 0)] {
            if post(index) != site(index) + bypass {
                findings.push(TickUpstreamFinding::JsrPostColumnSplitDiffers {
                    band: row.band_key,
                    column: W4A5_JSR_POST_KEYS[index],
                    post: post(index),
                    jsr_site: site(index),
                    bypass,
                });
            }
        }
    }
    findings
}

// ─────────────────────────────────────────────────────────────────────────────────
// P5c83 (third half): their P5b157 bypass gate. P5b156 named the second in-edge of a return
// site as a branch and counted how often it was taken; P5b157 went to the branch itself,
// sampled the accumulator and the zero-page byte it compares against at the comparison's end,
// and classified the outcome. That is a **second channel** over two numbers this crate's
// call-count register copies — one counted from arrival adjacency, one from the gate's own
// outcome — and it is exactly the pair to pin, described as what it is: two channels of one
// instrument agreeing. It is not a second instrument, and neither channel says what the compared
// byte means in the game; their letter keeps that open on purpose.
// ─────────────────────────────────────────────────────────────────────────────────

/// Their gate file and the schema name it carries.
pub const W4A5_GATE12_FILE: &str = "evidence/p5b157_gate12.json";

/// The schema this crate read.
pub const W4A5_GATE12_SCHEMA: &str = "dd2-gate12/v1";

/// Accumulator values observed on the taken side, as the **union over the three bands'** taken
/// histograms (`boss` shows `03` alone, `over` shows `02` and `03`, `pause` has no taken samples
/// at all — the per-band split lives in their file). A set of **readings**, not a condition: the
/// static reading of the comparison is "take the branch when A ≥ 2", and their sampling found
/// only these values on that side. Their scope note leaves the byte's meaning unjudged, so
/// nothing here may be quoted as "the game writes 2 or 3 to mean X".
pub const W4A5_GATE12_TAKEN_A_VALUES: [&str; 2] = ["02", "03"];

/// Accumulator values observed on the not-taken side.
pub const W4A5_GATE12_NOT_TAKEN_A_VALUES: [&str; 1] = ["00"];

/// Values the **writer** census sees for the compared byte that the gate never sampled. Named for
/// the gap rather than the values: the byte moves through these shapes outside the measured
/// fragment or between two passes of the gate, so "domain at the gate" and "domain of the byte"
/// are two columns, and only the second is wider. Merging them is how a gate reading turns into a
/// statement about the game's state.
pub const W4A5_GATE12_WRITER_ONLY_VALUES: [&str; 2] = ["01", "ff"];

/// The one station every band enters the fragment from — a jump-table store, in their reading.
pub const W4A5_GATE12_ENTRY_PREV: &str = "ph$ae76";

/// One band of their gate channel, as this crate registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5Gate12Row {
    pub band_key: &'static str,
    /// Their `frames` — the window the counts cover.
    pub frames: usize,
    /// Their `boots`; `boss` is 2, so a citation of that row owes the number.
    pub boots: usize,
    /// `entry.n` — arrivals at the fragment's first instruction.
    pub entry: usize,
    /// `gate.n` — arrivals at the comparison.
    pub gate: usize,
    /// `taken.n` — the branch skipped the call.
    pub taken: usize,
    /// `not_taken.n` — the branch fell through into the call.
    pub not_taken: usize,
    /// `otherOutcome` total — an arrival whose successor was neither branch target. Zero on all
    /// three bands, which is what makes `taken + not_taken` cover the gate.
    pub other_outcome: usize,
    /// `gate.mismatch` — samples where the accumulator disagreed with the zero-page byte at the
    /// comparison. Zero is the reading that lets the compared operand be **named** as that cell
    /// inside the measured window; it says nothing about the byte outside it.
    pub accumulator_mismatch: usize,
    /// `entry.prevHist` keys — who enters the fragment. Pinned as a set, so a second in-edge is a
    /// red leg instead of a footnote.
    pub entry_prev: &'static [&'static str],
    /// `w12.perPh` keys — the writer roster for the compared byte on this band.
    pub writers: &'static [&'static str],
    /// Union of `w12.perPh[*].vals` keys: the byte's domain as the **writer** census sees it,
    /// band by band.
    pub writer_values: &'static [&'static str],
    pub cites: &'static str,
}

/// Their three bands. `pause` is their zero-bypass control and is kept in the table for that
/// reason: a channel that only ever agrees where the number is large is not agreed with.
pub const W4A5_GATE12_ROWS: [W4A5Gate12Row; 3] = [
    W4A5Gate12Row {
        band_key: "boss",
        frames: 60000,
        boots: 2,
        entry: 94,
        gate: 94,
        taken: 19,
        not_taken: 75,
        other_outcome: 0,
        accumulator_mismatch: 0,
        entry_prev: &[W4A5_GATE12_ENTRY_PREV],
        writers: &["ph$1d205", "ph$1d21f", "ph$ae00", "ph$ae1d", "ph$b485"],
        writer_values: &["00", "01", "02", "03", "64", "ff"],
        cites: GATE12_CITES,
    },
    W4A5Gate12Row {
        band_key: "over",
        frames: 20300,
        boots: 1,
        entry: 42,
        gate: 42,
        taken: 4,
        not_taken: 38,
        other_outcome: 0,
        accumulator_mismatch: 0,
        entry_prev: &[W4A5_GATE12_ENTRY_PREV],
        writers: &["ph$1d205", "ph$1d21f", "ph$ae00", "ph$ae1d", "ph$b485"],
        writer_values: &["00", "02", "03", "74", "ff"],
        cites: GATE12_CITES,
    },
    W4A5Gate12Row {
        band_key: "pause",
        frames: 3600,
        boots: 1,
        entry: 3,
        gate: 3,
        taken: 0,
        not_taken: 3,
        other_outcome: 0,
        accumulator_mismatch: 0,
        entry_prev: &[W4A5_GATE12_ENTRY_PREV],
        writers: &["ph$ae00", "ph$ae1d", "ph$b485"],
        writer_values: &["00", "02", "03", "ff"],
        cites: GATE12_CITES,
    },
];

/// Where the rows came from — one line, because the citation scanner reads a pin out of adjacent
/// tokens and a wrapped path silently stops being a pin.
// `evidence/p5b157_gate12.json sha256 6c995d99e9372105a209c689c2540bcd26049af9d14e919d52112d79a77d53c1`
const GATE12_CITES: &str = "P5b157 perBand (boss/over/pause, each over its whole recorded tape; boss carries boots 2), evidence/p5b157_gate12.json sha256 6c995d99e9372105a209c689c2540bcd26049af9d14e919d52112d79a77d53c1";

/// One band of the gate file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5Gate12Band {
    pub band: String,
    pub frames: usize,
    pub boots: usize,
    pub entry: usize,
    pub gate: usize,
    pub taken: usize,
    pub not_taken: usize,
    pub other_outcome: usize,
    pub accumulator_mismatch: usize,
    /// `gate.aHist`: the accumulator over the gate samples, `value -> n`.
    pub gate_a_hist: BTreeMap<String, usize>,
    /// `taken.aHist`.
    pub taken_a_hist: BTreeMap<String, usize>,
    /// `notTaken.aHist`.
    pub not_taken_a_hist: BTreeMap<String, usize>,
    /// `entry.prevHist` keys, sorted.
    pub entry_prev: Vec<String>,
    /// `w12.perPh` keys, sorted.
    pub writers: Vec<String>,
    /// Union of the per-station value histogram keys, sorted.
    pub writer_values: Vec<String>,
}

/// Their gate file, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5Gate12File {
    pub schema: String,
    pub bands: Vec<W4A5Gate12Band>,
}

/// A histogram of two-hex-digit keys to counts, which is what every histogram in this file is.
/// The key format is checked because **the keys are the reading**: a histogram that silently
/// starts carrying something else would be copied as if it still meant accumulator values.
fn hex_count_hist(
    object: Option<&serde_json::Map<String, serde_json::Value>>,
    band: &str,
    where_: &str,
) -> Result<BTreeMap<String, usize>, String> {
    let object = object.ok_or_else(|| format!("{band}: {where_} is not an object"))?;
    let mut out = BTreeMap::new();
    for (key, n) in object {
        if key.len() != 2 || !key.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!(
                "{band}: {where_} histogram key {key} is not two hex digits"
            ));
        }
        out.insert(
            key.clone(),
            n.as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| format!("{band}: {where_}.{key} is not a count"))?,
        );
    }
    Ok(out)
}

impl W4A5Gate12File {
    /// Read one file. Every field a leg touches is required.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("{}: not JSON: {e}", path.display()))?;
        let schema = value
            .get("schema")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "no schema string".to_string())?
            .to_owned();
        let per_band = value
            .get("perBand")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "no perBand object".to_string())?;
        let mut bands = Vec::with_capacity(per_band.len());
        for (band, row) in per_band {
            let field = |key: &str| -> Result<usize, String> {
                row.get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: {key} is not a non-negative integer"))
            };
            let object_of =
                |key: &str| -> Result<&serde_json::Map<String, serde_json::Value>, String> {
                    row.get(key)
                        .and_then(serde_json::Value::as_object)
                        .ok_or_else(|| format!("{band}: {key} is not an object"))
                };
            let inner = |object: &serde_json::Map<String, serde_json::Value>,
                         key: &str,
                         where_: &str|
             -> Result<usize, String> {
                object
                    .get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: {where_} is not a count"))
            };
            let gate = object_of("gate")?;
            let gate_a_hist = hex_count_hist(
                gate.get("aHist").and_then(serde_json::Value::as_object),
                band,
                "gate.aHist",
            )?;
            let accumulator_mismatch = gate
                .get("mismatch")
                .and_then(serde_json::Value::as_u64)
                .and_then(|v| usize::try_from(v).ok())
                .ok_or_else(|| format!("{band}: gate.mismatch is not a count"))?;
            let mut other_outcome = 0;
            for (_named_successor, n) in object_of("otherOutcome")? {
                other_outcome += n
                    .as_u64()
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("{band}: otherOutcome value is not a count"))?;
            }
            let taken = object_of("taken")?;
            let not_taken = object_of("notTaken")?;
            let entry = object_of("entry")?;
            let entry_prev: Vec<String> = entry
                .get("prevHist")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: entry.prevHist is not an object"))?
                .keys()
                .cloned()
                .collect();
            let w12 = object_of("w12")?;
            let stations = w12
                .get("perPh")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("{band}: w12.perPh is not an object"))?;
            let mut writer_values: Vec<String> = Vec::new();
            for (station, station_row) in stations {
                let vals = station_row
                    .get("vals")
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(|| format!("{band}: w12.perPh.{station}.vals is not an object"))?;
                writer_values.extend(
                    hex_count_hist(Some(vals), band, &format!("w12.perPh.{station}.vals"))?
                        .into_keys(),
                );
            }
            writer_values.sort();
            writer_values.dedup();
            bands.push(W4A5Gate12Band {
                band: band.clone(),
                frames: field("frames")?,
                boots: field("boots")?,
                entry: inner(entry, "n", "entry.n")?,
                gate: inner(gate, "n", "gate.n")?,
                taken: inner(taken, "n", "taken.n")?,
                not_taken: inner(not_taken, "n", "notTaken.n")?,
                other_outcome,
                accumulator_mismatch,
                gate_a_hist,
                taken_a_hist: hex_count_hist(
                    taken.get("aHist").and_then(serde_json::Value::as_object),
                    band,
                    "taken.aHist",
                )?,
                not_taken_a_hist: hex_count_hist(
                    not_taken
                        .get("aHist")
                        .and_then(serde_json::Value::as_object),
                    band,
                    "notTaken.aHist",
                )?,
                entry_prev,
                writers: stations.keys().cloned().collect(),
                writer_values,
            });
        }
        bands.sort_by(|a, b| a.band.cmp(&b.band));
        Ok(Self { schema, bands })
    }

    /// Their row for one band key.
    #[must_use]
    pub fn band(&self, key: &str) -> Option<&W4A5Gate12Band> {
        self.bands.iter().find(|band| band.band == key)
    }
}

/// Their gate channel against this crate's register, and against the arrival channel those
/// numbers came from.
///
/// Five complaints, cheapest first:
///
/// * a transcribed count, roster, or value domain moved;
/// * the gate stopped balancing — an entry that is not a gate sample, or a gate sample that is
///   neither outcome. Zero `otherOutcome` is what lets the two outcomes cover the gate, so the
///   day it is non-zero the sum stops being an identity;
/// * the accumulator disagreed with the compared cell, which is the reading that lets that cell
///   be **named** inside the measured window;
/// * a value appeared at the gate that this crate keeps in the writer-only column, which would
///   merge the two domains;
/// * `taken`/`notTaken` no longer equal the bypass and JSR-station counts the call-count register
///   carries — the cross-channel pin their letter offers, whose loss would leave those two
///   columns named by a single channel again.
///
/// What green does **not** buy: what the compared byte means. Their scope note leaves the byte's
/// domain outside this fragment, the jump table's other targets, and the host fragment's name all
/// unjudged. And the cross-channel agreement is **one instrument read through two channels**: it
/// retires an arithmetic slip, not a measurement.
#[must_use]
pub fn w4a5_gate12_findings(
    gate: &W4A5Gate12File,
    calls: &W4A5JsrAttrFile,
) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    if gate.schema != W4A5_GATE12_SCHEMA {
        findings.push(TickUpstreamFinding::Gate12SchemaDiffers {
            found: gate.schema.clone(),
        });
    }
    for row in W4A5_GATE12_ROWS {
        let Some(band) = gate.band(row.band_key) else {
            findings.push(TickUpstreamFinding::Gate12BandMissing { band: row.band_key });
            continue;
        };
        for (key, published, registered) in [
            ("frames", band.frames, row.frames),
            ("boots", band.boots, row.boots),
            ("entry.n", band.entry, row.entry),
            ("gate.n", band.gate, row.gate),
            ("taken.n", band.taken, row.taken),
            ("notTaken.n", band.not_taken, row.not_taken),
            ("otherOutcome", band.other_outcome, row.other_outcome),
            (
                "gate.mismatch",
                band.accumulator_mismatch,
                row.accumulator_mismatch,
            ),
        ] {
            if published != registered {
                findings.push(TickUpstreamFinding::Gate12CountDiffers {
                    band: row.band_key,
                    key,
                    published,
                    registered,
                });
            }
        }
        let published_rosters: [(&str, Vec<String>, Vec<String>); 3] = [
            (
                "entry.prevHist",
                band.entry_prev.clone(),
                row.entry_prev.iter().map(|v| (*v).to_owned()).collect(),
            ),
            (
                "w12.perPh",
                band.writers.clone(),
                row.writers.iter().map(|v| (*v).to_owned()).collect(),
            ),
            (
                "w12 values",
                band.writer_values.clone(),
                row.writer_values.iter().map(|v| (*v).to_owned()).collect(),
            ),
        ];
        for (column, published, registered) in published_rosters {
            if published != registered {
                findings.push(TickUpstreamFinding::Gate12RosterDiffers {
                    band: row.band_key,
                    column,
                    published,
                    registered,
                });
            }
        }
        if band.entry != band.gate
            || band.gate != band.taken + band.not_taken + band.other_outcome
            || band.gate_a_hist.values().sum::<usize>() != band.gate
        {
            findings.push(TickUpstreamFinding::Gate12OutcomeBalanceDiffers {
                band: row.band_key,
                entry: band.entry,
                gate: band.gate,
                taken: band.taken,
                not_taken: band.not_taken,
                other: band.other_outcome,
                gate_histogram: band.gate_a_hist.values().sum(),
            });
        }
        if band.accumulator_mismatch != 0 {
            findings.push(TickUpstreamFinding::Gate12ComparedCellUnnamed {
                band: row.band_key,
                mismatch: band.accumulator_mismatch,
            });
        }
        for (column, hist, allowed) in [
            ("taken", &band.taken_a_hist, &W4A5_GATE12_TAKEN_A_VALUES[..]),
            (
                "notTaken",
                &band.not_taken_a_hist,
                &W4A5_GATE12_NOT_TAKEN_A_VALUES[..],
            ),
        ] {
            for value in hist.keys() {
                if !allowed.contains(&value.as_str()) {
                    findings.push(TickUpstreamFinding::Gate12OutcomeValueOutside {
                        band: row.band_key,
                        column,
                        value: value.clone(),
                    });
                }
            }
        }
        // The two columns stay two columns: whatever the writers see, the gate must not have
        // sampled the shapes this crate keeps in the writer-only list.
        for value in band.gate_a_hist.keys() {
            if W4A5_GATE12_WRITER_ONLY_VALUES.contains(&value.as_str()) {
                findings.push(TickUpstreamFinding::Gate12WriterDomainAtGate {
                    band: row.band_key,
                    value: value.clone(),
                });
            }
        }
        let Some(calls) = calls.band(row.band_key) else {
            findings.push(TickUpstreamFinding::JsrAttrBandMissing { band: row.band_key });
            continue;
        };
        if band.taken != calls.bypass_bcs {
            findings.push(TickUpstreamFinding::Gate12CrossChannelDiffers {
                band: row.band_key,
                column: "taken vs p156 bypassBCS",
                gate_channel: band.taken,
                arrival_channel: calls.bypass_bcs,
            });
        }
        let site = calls
            .jsr_sites
            .get(W4A5_JSR_SITE_KEYS[0])
            .copied()
            .unwrap_or_default();
        if band.not_taken != site {
            findings.push(TickUpstreamFinding::Gate12CrossChannelDiffers {
                band: row.band_key,
                column: "notTaken vs p156 jsrSite ph$b082",
                gate_channel: band.not_taken,
                arrival_channel: site,
            });
        }
    }
    findings
}
// ─────────────────────────────────────────────────────────────────────────────────
// P5c84: their P5b158 dispatcher file and their P5b159 landing file. P5b158 counted every
// dispatch through `$AE79`'s jump table — an arrival at `ph$0ae76`, the target read out of
// `$2B/$2C`, and the arrival that followed it. P5b159 took the same landings and opened an
// interval per landing, closing it with a JSR/RTS depth model (`JSR` +1, `RTS` −1, the `RTS`
// that returns depth to zero ends the interval; re-reaching the dispatcher closes it as
// `dispatch-inside`; 400 instructions closes it as `cap`).
//
// Two files, one instrument, and **one difference between them that is not a mistake**: their
// P5b159 `claims.L1` says the per-landing counts are "逐格相等" with their P5b158 dispatcher
// column. They are not, on `boss`, in two cells — and the two cells are exactly where that band's
// two NMI preemptions sit. The dispatcher counts an arrival at the *target* even when an NMI
// vector got there first (their `pendTgt` is deliberately left pending), while P5b159 opens its
// interval only on the `ok` side. So:
//
// ```text
// dispatcherHist[target] == intervalEvents[target] + nmiLandedAt[target]
// Σ_target nmiLandedAt[target] == the band's nmi count
// ```
//
// That is the form this crate pins. It is worth pinning because it is the general shape of the
// mistake: **two counts of "the same" event that differ by exactly the preemptions**, where the
// preemption count is published somewhere else in the same file. A leg that only compared totals
// would pass on both files and still be wrong per cell.
//
// What this crate does **not** read from their landing file: `setSize`, `setMin`, `setMax`,
// `writeTotal`, `writes`, `cells`, `sigTop`, `ramTop`. Their letter ④ withdraws the ownership
// reading of those columns — an interval crosses a landing's static start by falling through, so
// the execution set is not "the cells this routine wrote". This crate reads them for two
// *shape* facts only (the no-op landing's set is one cell; the non-noop sets all bottom at the
// same cell), and quotes none of their totals.
// ─────────────────────────────────────────────────────────────────────────────────

/// Their dispatcher file: one row per dispatch through the `$AE79` jump table.
pub const W4A5_DISPATCHER_FILE: &str = "evidence/p5b158_dispatcher.json";

/// The dispatcher schema this crate read.
pub const W4A5_DISPATCHER_SCHEMA: &str = "dd2-dispatcher/v1";

/// Their landing file: one interval per landing, closed by the depth model.
pub const W4A5_DISPATCH_TARGETS_FILE: &str = "evidence/p5b159_targets.json";

/// The landing schema this crate read.
pub const W4A5_DISPATCH_TARGETS_SCHEMA: &str = "dd2-dispatch-targets/v1";

/// The table index that lands on the only target that ever hands control back.
pub const W4A5_DISPATCH_NOOP_INDEX: &str = "00";

/// Target `$ae9d`: the table's `A = 0` entry, whose first ROM byte is `RTS`.
pub const W4A5_DISPATCH_NOOP_TARGET: &str = "$ae9d";

/// The one cell in the no-op landing's execution set on all three bands. Registered as a
/// **shape** reading: a one-instruction interval whose set is one cell is the only landing whose
/// set could be read as its own code, which is exactly why the other eleven must not be.
pub const W4A5_DISPATCH_NOOP_SET_CELL: &str = "$44701";

/// The cell every non-noop landing's execution set bottoms at, on all three bands. Registered as
/// the shape that *forbids* the ownership reading: the floor is shared across eleven different
/// landings and three bands, so it belongs to the machine's path, not to a routine.
pub const W4A5_DISPATCH_SET_FLOOR: &str = "$44646";

/// Their depth model's instruction ceiling, `CAP`. Registered because two of their readings are
/// stated against it: no interval is measured past it, and the `cap` bucket is non-empty for a
/// landing exactly when that landing's longest interval reached it.
pub const W4A5_DISPATCH_DEPTH_CAP: usize = 400;

/// The `Y → target` map their dispatcher publishes for the twelve indices it observed, in `Y`
/// order. Identical on all three bands, and identical to the table bytes the ROM image holds —
/// which is what makes it a map rather than twelve coincidences.
pub const W4A5_DISPATCH_INDEX_TARGET_MAP: [(&str, &str); 12] = [
    ("00", "$ae9d"),
    ("04", "$aec0"),
    ("06", "$aeda"),
    ("08", "$af2b"),
    ("0a", "$af97"),
    ("0c", "$afb5"),
    ("0e", "$afc2"),
    ("12", "$b072"),
    ("14", "$b08a"),
    ("18", "$b0ab"),
    ("1a", "$b0be"),
    ("22", "$b10f"),
];

/// The dispatch **host** — the fragment that reads a table item into `$2B/$2C` and jumps through
/// it — pinned as bytes at a physical PRG offset. These are not copied from their file: their
/// `table.host` column carries the same thirteen bytes, and this crate's copy was read off the
/// image, which is what makes the pair two readers rather than one. The image's own index is a
/// physical offset, so `$AE66`/`$AE6C`/`$AE79` appear here as `0x0_ae66`/`0x0_ae6c`/`0x0_ae79`.
pub const W4A5_DISPATCH_HOST_PHYS: u32 = 0x0_ae6c;

/// `LDA $AE79,Y / STA $2B / LDA $AE7A,Y / STA $2C / JMP ($2B)`.
pub const W4A5_DISPATCH_HOST_BYTES: [u8; 13] = [
    0xB9, 0x79, 0xAE, 0x85, 0x2B, 0xB9, 0x7A, 0xAE, 0x85, 0x2C, 0x6C, 0x2B, 0x00,
];

/// The selector that feeds the host: `LDY #$00 / LDA ($29),Y / ASL A / TAY`. Pinned because their
/// dispatcher's `Y` histogram is only interpretable against it — `Y` is even on every dispatch,
/// and the image shows why, without waiting for anyone to say what the record byte means.
pub const W4A5_DISPATCH_SELECTOR_PHYS: u32 = 0x0_ae66;

/// `LDY #$00 / LDA ($29),Y / ASL A / TAY`.
pub const W4A5_DISPATCH_SELECTOR_BYTES: [u8; 6] = [0xA0, 0x00, 0xB1, 0x29, 0x0A, 0xA8];

/// The table's first item byte. Their file states the geometry (`base $AE79`, stride 2, little
/// endian) and this crate reads the bytes.
pub const W4A5_DISPATCH_TABLE_BASE_PHYS: u32 = 0x0_ae79;

/// The number of items their dispatcher declares reading (`$A = 0..19`, `Y = A << 1`), which is
/// two more than the twelve it ever observed.
pub const W4A5_DISPATCH_TABLE_ENTRIES: usize = 20;

/// The byte immediately **before** the table: the high operand byte of the host's closing
/// `JMP ($002B)`, not an item. Their own one-byte self-correction, and the reason a reader
/// indexing `base + Y - 1` would still return plausible addresses for every entry while telling a
/// false story about where the table starts.
pub const W4A5_DISPATCH_TABLE_PRECEDING_BYTE: u8 = 0x00;

/// The cells where their two files disagree per cell, by exactly one dispatch each. Every one of
/// them is an NMI preempting between the dispatch and the landing: the dispatcher counts the
/// landing, the interval ledger does not open. Their P5b159 `L1` sentence ("逐落点笔数与 p158
/// 派发器逐格相等") is the claim these cells are the exception to, so they are registered rather
/// than smoothed over.
pub const W4A5_DISPATCH_NMI_LANDED_CELLS: [(&str, &str); 2] =
    [("boss", "$b08a"), ("boss", "$b0ab")];

/// The closure split across the three bands, **derived** from their landing file by
/// [`w4a5_dispatch_aggregate`] rather than typed in, and registered here as the reading a leg
/// compares against. `sample` is the sum of `ok`, not of `dispN`: the preemptions open nothing.
///
/// Their code commit message for `e2db087` said `dispatch-inside(2808)`; their own HANDOFF 197 ⑩
/// corrects it to **2807**, which is what the file's cells add up to. The corrected figure is the
/// one registered, and the arithmetic (`2807 + 116 = 2923`, `2923 + 1065 = 3988`) is checked in
/// the leg, so a future transcription cannot quietly carry the typo back in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W4A5DispatchAggregate {
    /// Intervals opened: the sum of the bands' `ok`, so **not** the dispatch count.
    pub sample: usize,
    /// Intervals closed by a depth-zero `RTS`.
    pub rts: usize,
    /// Intervals closed by reaching the dispatcher again inside the interval.
    pub dispatch_inside: usize,
    /// Intervals closed by the 400-instruction ceiling.
    pub cap: usize,
}

/// The registered split. See [`W4A5DispatchAggregate`] for what each bucket is, and for the
/// withdrawn 2808.
pub const W4A5_DISPATCH_AGGREGATE: W4A5DispatchAggregate = W4A5DispatchAggregate {
    sample: 3988,
    rts: 1065,
    dispatch_inside: 2807,
    cap: 116,
};

/// One band of the two files, as this crate registers them together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5DispatchRow {
    pub band_key: &'static str,
    /// Their `frames` — the window every count below covers.
    pub frames: usize,
    /// Their `boots`; `boss` is 2, so a citation of that row owes the number.
    pub boots: usize,
    /// Dispatches through the table (their `dispN`).
    pub dispatches: usize,
    /// Dispatches whose next arrival was the table's target.
    pub landed_ok: usize,
    /// Dispatches with an NMI arrival in between. Counted, never intervalled.
    pub nmi_preempted: usize,
    /// Dispatches whose next arrival was neither. Zero on all three bands, which is what makes
    /// the three columns cover the dispatches.
    pub other_landed: usize,
    /// Intervals opened in their landing file.
    pub opened: usize,
    /// Intervals closed in their landing file.
    pub closed: usize,
    /// Intervals closed by a reset. `≤ boots − 1`: only a reset after the first can cut one.
    pub closed_at_boot: usize,
    /// Distinct targets this band landed on.
    pub landings: usize,
    /// Their `p157entryN` — dispatches aimed at `$b072`, the gate fragment's only in-edge.
    pub dispatch_b072: usize,
    /// The PRG window signature at dispatch time, published as one string.
    pub prg_signature: &'static str,
    /// The `Y` values this band dispatched with. `pause` never dispatched with `0a`/`0c`, which
    /// is a band reading, not a difference in the table.
    pub observed_indices: &'static [&'static str],
    pub cites: &'static str,
}

/// The three bands. `pause` is the smallest and the only one missing two indices, which makes it
/// the band where "the map is one map" has to be re-argued rather than copied.
pub const W4A5_DISPATCH_ROWS: [W4A5DispatchRow; 3] = [
    W4A5DispatchRow {
        band_key: "boss",
        frames: 60000,
        boots: 2,
        dispatches: 2262,
        landed_ok: 2260,
        nmi_preempted: 2,
        other_landed: 0,
        opened: 2260,
        closed: 2260,
        closed_at_boot: 0,
        landings: 12,
        dispatch_b072: 94,
        prg_signature: "4,5,14,15",
        observed_indices: &[
            "00", "04", "06", "08", "0a", "0c", "0e", "12", "14", "18", "1a", "22",
        ],
        cites: DISPATCH_CITES,
    },
    W4A5DispatchRow {
        band_key: "over",
        frames: 20300,
        boots: 1,
        dispatches: 1640,
        landed_ok: 1640,
        nmi_preempted: 0,
        other_landed: 0,
        opened: 1640,
        closed: 1640,
        closed_at_boot: 0,
        landings: 12,
        dispatch_b072: 42,
        prg_signature: "4,5,14,15",
        observed_indices: &[
            "00", "04", "06", "08", "0a", "0c", "0e", "12", "14", "18", "1a", "22",
        ],
        cites: DISPATCH_CITES,
    },
    W4A5DispatchRow {
        band_key: "pause",
        frames: 3600,
        boots: 1,
        dispatches: 88,
        landed_ok: 88,
        nmi_preempted: 0,
        other_landed: 0,
        opened: 88,
        closed: 88,
        closed_at_boot: 0,
        landings: 10,
        dispatch_b072: 3,
        prg_signature: "4,5,14,15",
        observed_indices: &["00", "04", "06", "08", "0e", "12", "14", "18", "1a", "22"],
        cites: DISPATCH_CITES,
    },
];

/// Where both files came from — one line each, because the citation scanner reads a pin out of
/// adjacent tokens and a wrapped path silently stops being a pin.
// `evidence/p5b158_dispatcher.json sha256 9f99c16364833442da7c47e33e7dd8a641ee7b4874c28453fc58be77c31915c1`
// `evidence/p5b159_targets.json sha256 3838a25a4d649460b56e795548af4b016526df7cf2e9437084d1de6da8ecb0f4`
const DISPATCH_CITES: &str = "P5b158 perBand + P5b159 perBand (boss/over/pause, each over its whole recorded tape; boss carries boots 2), evidence/p5b158_dispatcher.json sha256 9f99c16364833442da7c47e33e7dd8a641ee7b4874c28453fc58be77c31915c1 and evidence/p5b159_targets.json sha256 3838a25a4d649460b56e795548af4b016526df7cf2e9437084d1de6da8ecb0f4";

/// One landing of one band, read from their landing file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5LandingCell {
    /// Their label, `$xxxx`.
    pub target: String,
    /// Intervals opened on this landing.
    pub events: usize,
    /// Closure reasons, `name -> n`. The names are theirs.
    pub reason: BTreeMap<String, usize>,
    /// Their `unbalanced`: intervals still open at the end of the run.
    pub unbalanced: usize,
    /// Longest interval on this landing, in instructions.
    pub max_ins: usize,
    /// Intervals of exactly one instruction.
    pub single_instruction: usize,
    /// Their `setSize`, read only for the two shape facts in this module's header.
    pub set_size: usize,
    /// Their `setMin`, same.
    pub set_min: String,
    /// Their `static.firstByte`, the ROM byte their scanner read at the landing.
    pub first_byte: String,
}

/// One band, both files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5DispatchBand {
    pub band: String,
    pub frames: usize,
    pub boots: usize,
    /// Their `dispN` from the dispatcher file.
    pub dispatches: usize,
    /// Their `after.ok`.
    pub landed_ok: usize,
    /// Their `after.nmi`.
    pub nmi_preempted: usize,
    /// Their `after.other`, summed over whatever successors it names.
    pub other_landed: usize,
    /// `yHist`: dispatch counts by table index.
    pub y_hist: BTreeMap<String, usize>,
    /// `tgtHist`: landing counts by target — the dispatcher's own count of arrivals.
    pub landing_hist: BTreeMap<String, usize>,
    /// `p157entryN`.
    pub dispatch_b072: usize,
    /// The PRG window signature string.
    pub prg_signature: String,
    /// The landing file's interval ledger.
    pub opened: usize,
    pub closed: usize,
    pub closed_at_boot: usize,
    /// Landings, keyed by target.
    pub cells: Vec<W4A5LandingCell>,
}

/// Their two files, read together: the schema names, the jump table they publish, the provenance
/// the landing file carries, and the three bands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W4A5DispatchFiles {
    pub dispatcher_schema: String,
    pub targets_schema: String,
    /// The table they publish: `(Y, target)` per **declared** entry, in table order. Twenty
    /// entries; twelve are ever observed.
    pub table: Vec<(String, String)>,
    /// `provenance`: the tool, summarizer, dispatcher-file and tape identities the landing file
    /// claims for itself.
    pub provenance: BTreeMap<String, String>,
    /// `provenance.bands`: `"<band>.tape"` and `"<band>.tapeSha"` per band.
    pub tape_claims: BTreeMap<String, String>,
    pub bands: Vec<W4A5DispatchBand>,
}

impl W4A5DispatchFiles {
    /// Read both files. Every field a leg touches is required.
    ///
    /// The two files are read as **one** value on purpose: the whole point of this module is a
    /// per-cell relation between them, and a reader that returned them separately would let a
    /// caller compare two band sets that never came from the same pair of files.
    pub fn read(dispatcher: &Path, targets: &Path) -> Result<Self, String> {
        let dispatcher_value: serde_json::Value = {
            let text = std::fs::read_to_string(dispatcher)
                .map_err(|e| format!("{}: {e}", dispatcher.display()))?;
            serde_json::from_str(&text)
                .map_err(|e| format!("{}: not JSON: {e}", dispatcher.display()))?
        };
        let targets_value: serde_json::Value = {
            let text = std::fs::read_to_string(targets)
                .map_err(|e| format!("{}: {e}", targets.display()))?;
            serde_json::from_str(&text)
                .map_err(|e| format!("{}: not JSON: {e}", targets.display()))?
        };
        let read_schema = |value: &serde_json::Value, which: &str| -> Result<String, String> {
            value
                .get("schema")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| format!("{which}: no schema string"))
                .map(str::to_owned)
        };
        let dispatcher_schema = read_schema(&dispatcher_value, "dispatcher")?;
        let targets_schema = read_schema(&targets_value, "targets")?;
        let entries = dispatcher_value
            .get("table")
            .and_then(|table| table.get("readEntries"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| "dispatcher: table.readEntries is not an array".to_string())?;
        let mut table = Vec::with_capacity(entries.len());
        for entry in entries {
            let y = entry
                .get("Y")
                .and_then(serde_json::Value::as_str)
                .and_then(|y| y.strip_prefix('$'))
                .ok_or_else(|| "dispatcher: a table entry has no `$`-prefixed Y".to_string())?
                .to_ascii_lowercase();
            let target = entry
                .get("target")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| "dispatcher: a table entry has no target".to_string())?
                .to_ascii_lowercase();
            if y.len() != 2 || !y.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!("dispatcher: table Y {y} is not two hex digits"));
            }
            table.push((y, target));
        }
        let provenance = &targets_value["provenance"];
        let mut claimed = BTreeMap::new();
        for key in ["producer", "producerSha", "summarizerSha", "p158FileSha"] {
            let value = provenance
                .get(key)
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| format!("targets: provenance.{key} is not a string"))?;
            claimed.insert(key.to_owned(), value.to_owned());
        }
        let mut tape_claims = BTreeMap::new();
        let bands_claim = provenance
            .get("bands")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "targets: provenance.bands is not an object".to_string())?;
        for (band, claim) in bands_claim {
            for key in ["tape", "tapeSha"] {
                let value = claim
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| format!("targets: provenance.bands.{band}.{key} missing"))?;
                tape_claims.insert(format!("{band}.{key}"), value.to_owned());
            }
        }
        let dispatcher_bands = dispatcher_value
            .get("perBand")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "dispatcher: no perBand object".to_string())?;
        let targets_bands = targets_value
            .get("perBand")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "targets: no perBand object".to_string())?;
        let mut bands = Vec::with_capacity(dispatcher_bands.len());
        for (band, row) in dispatcher_bands {
            let count = |key: &str| -> Result<usize, String> {
                row.get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("dispatcher {band}: {key} is not a count"))
            };
            let after = row
                .get("after")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("dispatcher {band}: after is not an object"))?;
            let after_count = |key: &str| -> Result<usize, String> {
                after
                    .get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("dispatcher {band}: after.{key} is not a count"))
            };
            let mut other_landed = 0;
            for (successor, n) in after
                .get("other")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("dispatcher {band}: after.other is not an object"))?
            {
                other_landed += n
                    .as_u64()
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| {
                        format!("dispatcher {band}: after.other.{successor} is not a count")
                    })?;
            }
            let text = |key: &str| -> Result<String, String> {
                row.get(key)
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| format!("dispatcher {band}: {key} is not a string"))
                    .map(str::to_owned)
            };
            let mut cells = Vec::new();
            let targets_row = targets_bands
                .get(band)
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("targets: band {band} is missing"))?;
            let interval_count = |row: &serde_json::Map<String, serde_json::Value>,
                                  key: &str|
             -> Result<usize, String> {
                row.get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| format!("targets {band}: {key} is not a count"))
            };
            let opened = interval_count(targets_row, "opened")?;
            let closed = interval_count(targets_row, "closed")?;
            let closed_at_boot = interval_count(targets_row, "closedAtBoot")?;
            let interval_ok = interval_count(targets_row, "ok")?;
            let interval_nmi = interval_count(targets_row, "nmi")?;
            let per_target = targets_row
                .get("perTarget")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("targets {band}: perTarget is not an object"))?;
            for (target, cell) in per_target {
                let target = target.to_ascii_lowercase();
                if !target.starts_with('$')
                    || target[1..].len() != 4
                    || !target[1..].chars().all(|c| c.is_ascii_hexdigit())
                {
                    return Err(format!(
                        "targets {band}: landing {target} is not a $xxxx target label"
                    ));
                }
                let cell_count = |key: &str| -> Result<usize, String> {
                    cell.get(key)
                        .and_then(serde_json::Value::as_u64)
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or_else(|| format!("targets {band}: {target}.{key} is not a count"))
                };
                let cell_text = |key: &str| -> Result<String, String> {
                    cell.get(key)
                        .and_then(serde_json::Value::as_str)
                        .ok_or_else(|| format!("targets {band}: {target}.{key} is not a string"))
                        .map(str::to_owned)
                };
                let mut reason = BTreeMap::new();
                for (name, n) in cell
                    .get("reason")
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(|| format!("targets {band}: {target}.reason is not an object"))?
                {
                    reason.insert(
                        name.clone(),
                        n.as_u64()
                            .and_then(|v| usize::try_from(v).ok())
                            .ok_or_else(|| {
                                format!("targets {band}: {target}.reason.{name} is not a count")
                            })?,
                    );
                }
                let first_byte = cell
                    .get("static")
                    .and_then(|st| st.get("firstByte"))
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| {
                        format!("targets {band}: {target}.static.firstByte is not a string")
                    })?
                    .to_ascii_lowercase();
                cells.push(W4A5LandingCell {
                    target: target.clone(),
                    events: cell_count("events")?,
                    reason,
                    unbalanced: cell_count("unbalanced")?,
                    max_ins: cell_count("maxIns")?,
                    single_instruction: cell_count("n1")?,
                    set_size: cell_count("setSize")?,
                    set_min: cell_text("setMin")?,
                    first_byte,
                });
            }
            cells.sort_by(|a, b| a.target.cmp(&b.target));
            // The two files must be describing the same band. If their `ok`/`nmi` ever split, the
            // per-cell relation below would be comparing a dispatcher count against an interval
            // ledger of a different run, so the reader refuses rather than passing it through.
            if interval_ok != after_count("ok")? || interval_nmi != after_count("nmi")? {
                return Err(format!(
                    "band {band}: the dispatcher says ok {}/nmi {} and the landing file says \
                     ok {}/nmi {} — these are not the same run",
                    after_count("ok")?,
                    after_count("nmi")?,
                    interval_ok,
                    interval_nmi,
                ));
            }
            bands.push(W4A5DispatchBand {
                band: band.clone(),
                frames: count("frames")?,
                boots: count("boots")?,
                dispatches: count("dispN")?,
                landed_ok: after_count("ok")?,
                nmi_preempted: after_count("nmi")?,
                other_landed,
                y_hist: hex_count_hist(
                    row.get("yHist").and_then(serde_json::Value::as_object),
                    band,
                    "yHist",
                )?,
                landing_hist: {
                    let object = row
                        .get("tgtHist")
                        .and_then(serde_json::Value::as_object)
                        .ok_or_else(|| format!("dispatcher {band}: tgtHist is not an object"))?;
                    let mut out = BTreeMap::new();
                    for (target, n) in object {
                        let target = target.to_ascii_lowercase();
                        if !target.starts_with('$')
                            || target[1..].len() != 4
                            || !target[1..].chars().all(|c| c.is_ascii_hexdigit())
                        {
                            return Err(format!(
                                "dispatcher {band}: tgtHist key {target} is not a $xxxx target"
                            ));
                        }
                        let landed = n
                            .as_u64()
                            .and_then(|v| usize::try_from(v).ok())
                            .ok_or_else(|| {
                                format!("dispatcher {band}: tgtHist.{target} is not a count")
                            })?;
                        out.insert(target, landed);
                    }
                    out
                },
                dispatch_b072: count("p157entryN")?,
                prg_signature: text("sig")?,
                opened,
                closed,
                closed_at_boot,
                cells,
            });
        }
        bands.sort_by(|a, b| a.band.cmp(&b.band));
        Ok(Self {
            dispatcher_schema,
            targets_schema,
            table,
            provenance: claimed,
            tape_claims,
            bands,
        })
    }

    /// Their row for one band key.
    #[must_use]
    pub fn band(&self, key: &str) -> Option<&W4A5DispatchBand> {
        self.bands.iter().find(|band| band.band == key)
    }
}

/// The closure split derived from a read pair, band by band and in total.
#[must_use]
pub fn w4a5_dispatch_aggregate(files: &W4A5DispatchFiles) -> (W4A5DispatchAggregate, usize) {
    let mut split = W4A5DispatchAggregate {
        sample: 0,
        rts: 0,
        dispatch_inside: 0,
        cap: 0,
    };
    let mut reasons = 0;
    for band in &files.bands {
        split.sample += band.landed_ok;
        for cell in &band.cells {
            for (name, n) in &cell.reason {
                reasons += 1;
                match name.as_str() {
                    "rts" => split.rts += n,
                    "dispatch-inside" => split.dispatch_inside += n,
                    "cap" => split.cap += n,
                    _ => {}
                }
            }
        }
    }
    (split, reasons)
}

/// Their two files against this crate's register, and against each other.
///
/// Nine complaints, cheapest first:
///
/// * a schema name this crate did not read;
/// * a band gone, or a transcribed count, roster, or landing set moved;
/// * the dispatcher stopped balancing — `landed_ok + nmi + other` no longer covering the
///   dispatches, or a histogram not adding up to them;
/// * the interval ledger stopped closing (`opened != closed`, an interval left `unbalanced`, or a
///   reset-cut count above `boots − 1`);
/// * the closure reasons no longer partitioning an interval, or the three registered buckets not
///   covering them;
/// * a `rts` closure anywhere but the no-op landing, which is the reading "nothing else hands
///   control back" — and its negative space, the `cap` bucket moving without a 400-instruction
///   interval to justify it;
/// * the selector `$00` no longer landing on the no-op target's count, or the published `Y → target`
///   map no longer being the table it claims;
/// * **the per-cell NMI relation**: a cell whose dispatcher count is below its interval count
///   (impossible: every intervalled dispatch is also counted), or a total delta that is not the
///   band's preemption count, or a delta appearing at a cell this crate has not registered;
/// * the provenance the landing file claims for itself no longer being the bytes on disk.
///
/// What green does **not** buy: any of the closure reasons' *meaning*. `dispatch-inside` and
/// `cap` are reasons their depth model gives up, nothing more — their own scope note says the
/// pair "只说明收口理由，不说明该例程有无返回语义", and 116 intervals hitting a 400-instruction
/// ceiling is a statement about the instrument's patience. Nor does it buy a name for a landing,
/// for the selector byte, or for the host fragment; nor `setSize` / `writeTotal` as "what this
/// routine wrote" (their ④, withdrawn). The no-op landing's one-cell set is registered as a
/// **shape**, and it is the only landing whose shape could even be misread that way.
#[must_use]
pub fn w4a5_dispatch_findings(files: &W4A5DispatchFiles) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    if files.dispatcher_schema != W4A5_DISPATCHER_SCHEMA {
        findings.push(TickUpstreamFinding::DispatcherSchemaDiffers {
            found: files.dispatcher_schema.clone(),
        });
    }
    if files.targets_schema != W4A5_DISPATCH_TARGETS_SCHEMA {
        findings.push(TickUpstreamFinding::LandingSchemaDiffers {
            found: files.targets_schema.clone(),
        });
    }
    let table: BTreeMap<&str, &str> = files
        .table
        .iter()
        .map(|(y, target)| (y.as_str(), target.as_str()))
        .collect();
    for row in W4A5_DISPATCH_ROWS {
        let Some(band) = files.band(row.band_key) else {
            findings.push(TickUpstreamFinding::DispatchBandMissing { band: row.band_key });
            continue;
        };
        for (key, published, registered) in [
            ("frames", band.frames, row.frames),
            ("boots", band.boots, row.boots),
            ("dispN", band.dispatches, row.dispatches),
            ("after.ok", band.landed_ok, row.landed_ok),
            ("after.nmi", band.nmi_preempted, row.nmi_preempted),
            ("after.other", band.other_landed, row.other_landed),
            ("opened", band.opened, row.opened),
            ("closed", band.closed, row.closed),
            ("closedAtBoot", band.closed_at_boot, row.closed_at_boot),
            ("landings", band.cells.len(), row.landings),
            ("p157entryN", band.dispatch_b072, row.dispatch_b072),
        ] {
            if published != registered {
                findings.push(TickUpstreamFinding::DispatchCountDiffers {
                    band: row.band_key,
                    key,
                    published,
                    registered,
                });
            }
        }
        if band.prg_signature != row.prg_signature {
            findings.push(TickUpstreamFinding::DispatchSignatureDiffers {
                band: row.band_key,
                published: band.prg_signature.clone(),
                registered: row.prg_signature.to_owned(),
            });
        }
        let indices: Vec<String> = band.y_hist.keys().cloned().collect();
        let registered_indices: Vec<String> = row
            .observed_indices
            .iter()
            .map(|index| (*index).to_owned())
            .collect();
        if indices != registered_indices {
            findings.push(TickUpstreamFinding::DispatchIndexRosterDiffers {
                band: row.band_key,
                published: indices,
                registered: registered_indices,
            });
        }
        if band.landed_ok + band.nmi_preempted + band.other_landed != band.dispatches
            || band.y_hist.values().sum::<usize>() != band.dispatches
            || band.landing_hist.values().sum::<usize>() != band.dispatches
        {
            findings.push(TickUpstreamFinding::DispatchLedgerDiffers {
                band: row.band_key,
                dispatches: band.dispatches,
                landed_ok: band.landed_ok,
                nmi: band.nmi_preempted,
                other: band.other_landed,
                index_histogram: band.y_hist.values().sum(),
                landing_histogram: band.landing_hist.values().sum(),
            });
        }
        let opened_total: usize = band.cells.iter().map(|cell| cell.events).sum();
        if band.opened != band.landed_ok
            || band.closed != band.opened
            || band.closed_at_boot > band.boots.saturating_sub(1)
            || opened_total != band.opened
            || band.cells.iter().any(|cell| cell.unbalanced != 0)
        {
            findings.push(TickUpstreamFinding::DispatchIntervalLedgerDiffers {
                band: row.band_key,
                opened: band.opened,
                closed: band.closed,
                opened_total,
                landed_ok: band.landed_ok,
                closed_at_boot: band.closed_at_boot,
                boots: band.boots,
                unbalanced: band.cells.iter().map(|cell| cell.unbalanced).sum(),
            });
        }
        for cell in &band.cells {
            let reason_total: usize = cell.reason.values().sum();
            if reason_total != cell.events {
                findings.push(TickUpstreamFinding::DispatchReasonSplitDiffers {
                    band: row.band_key,
                    target: cell.target.clone(),
                    reason_total,
                    events: cell.events,
                });
            }
            for name in cell.reason.keys() {
                if !["rts", "dispatch-inside", "cap"].contains(&name.as_str()) {
                    findings.push(TickUpstreamFinding::DispatchReasonBucketUnregistered {
                        band: row.band_key,
                        target: cell.target.clone(),
                        bucket: name.clone(),
                    });
                }
            }
            let rts = cell.reason.get("rts").copied().unwrap_or_default();
            if cell.target != W4A5_DISPATCH_NOOP_TARGET && rts != 0 {
                findings.push(TickUpstreamFinding::DispatchReturnOutsideNoopTarget {
                    band: row.band_key,
                    target: cell.target.clone(),
                    rts,
                });
            }
            if cell.target == W4A5_DISPATCH_NOOP_TARGET
                && (cell.single_instruction != cell.events
                    || cell.max_ins != 1
                    || cell.set_size != 1
                    || cell.set_min != W4A5_DISPATCH_NOOP_SET_CELL)
            {
                findings.push(TickUpstreamFinding::DispatchNoopTargetNotNoop {
                    band: row.band_key,
                    target: cell.target.clone(),
                    events: cell.events,
                    single_instruction: cell.single_instruction,
                    max_ins: cell.max_ins,
                    set_size: cell.set_size,
                });
            }
            let cap_bucket = cell.reason.get("cap").copied().unwrap_or_default();
            if cell.max_ins > W4A5_DISPATCH_DEPTH_CAP
                || (cap_bucket == 0) != (cell.max_ins < W4A5_DISPATCH_DEPTH_CAP)
            {
                findings.push(TickUpstreamFinding::DispatchCapCeilingMoved {
                    band: row.band_key,
                    target: cell.target.clone(),
                    max_ins: cell.max_ins,
                    cap_bucket,
                });
            }
            if cell.target != W4A5_DISPATCH_NOOP_TARGET && cell.set_min != W4A5_DISPATCH_SET_FLOOR {
                findings.push(TickUpstreamFinding::DispatchSetFloorMoved {
                    band: row.band_key,
                    target: cell.target.clone(),
                    set_min: cell.set_min.clone(),
                });
            }
            if let Some(dispatched) = band.landing_hist.get(&cell.target) {
                if dispatched < &cell.events {
                    findings.push(TickUpstreamFinding::DispatchLandingCellInverted {
                        band: row.band_key,
                        target: cell.target.clone(),
                        dispatched: *dispatched,
                        events: cell.events,
                    });
                }
            } else {
                findings.push(TickUpstreamFinding::DispatchLandingCellInverted {
                    band: row.band_key,
                    target: cell.target.clone(),
                    dispatched: 0,
                    events: cell.events,
                });
            }
        }
        // The per-cell NMI relation, and its two failure directions.
        let mut delta_total = 0;
        let mut delta_cells: Vec<String> = Vec::new();
        for (target, dispatched) in &band.landing_hist {
            let events = band
                .cells
                .iter()
                .find(|cell| cell.target == *target)
                .map_or(0, |cell| cell.events);
            let delta = dispatched.saturating_sub(events);
            delta_total += delta;
            if delta > 0 {
                delta_cells.push(target.clone());
            }
        }
        if delta_total != band.nmi_preempted {
            findings.push(TickUpstreamFinding::DispatchNmiLandingTotalDiffers {
                band: row.band_key,
                delta_total,
                nmi: band.nmi_preempted,
            });
        }
        let registered: Vec<String> = W4A5_DISPATCH_NMI_LANDED_CELLS
            .iter()
            .filter(|(band_key, _)| *band_key == row.band_key)
            .map(|(_, target)| (*target).to_owned())
            .collect();
        if delta_cells != registered {
            findings.push(TickUpstreamFinding::DispatchNmiLandingCellsDiffer {
                band: row.band_key,
                published: delta_cells.clone(),
                registered: registered.clone(),
            });
        }
        // An index this band dispatched with must have opened intervals at its target: the
        // dispatch histogram says the index fired, so the interval ledger has to open something
        // for the landing it maps to. The map itself is compared once per file below, not per
        // band, because a table edit is not a band reading.
        for (index, target) in W4A5_DISPATCH_INDEX_TARGET_MAP {
            if band.y_hist.contains_key(index)
                && !band.cells.iter().any(|cell| cell.target == target)
            {
                findings.push(TickUpstreamFinding::DispatchIndexLandingMissing {
                    band: row.band_key,
                    index,
                    target: (*target).to_owned(),
                });
            }
        }
        let selector_zero = band
            .y_hist
            .get(W4A5_DISPATCH_NOOP_INDEX)
            .copied()
            .unwrap_or_default();
        let noop_events = band
            .cells
            .iter()
            .find(|cell| cell.target == W4A5_DISPATCH_NOOP_TARGET)
            .map_or(0, |cell| cell.events);
        let noop_dispatched = band
            .landing_hist
            .get(W4A5_DISPATCH_NOOP_TARGET)
            .copied()
            .unwrap_or_default();
        if selector_zero != noop_dispatched || noop_dispatched != noop_events {
            findings.push(TickUpstreamFinding::DispatchSelectorZeroDiffers {
                band: row.band_key,
                selector_zero,
                dispatched: noop_dispatched,
                events: noop_events,
            });
        }
    }
    // The table, once per file: the twelve entries this crate registers have to be the twelve
    // entries the dispatcher publishes, or every band loop above joined on a map that is not the
    // one the file reads.
    for (index, target) in W4A5_DISPATCH_INDEX_TARGET_MAP {
        match table.get(index) {
            None => {
                findings.push(TickUpstreamFinding::DispatchIndexMapDiffers {
                    index,
                    published: "absent".to_owned(),
                    registered: (*target).to_owned(),
                });
            }
            Some(published) => {
                if *published != target {
                    findings.push(TickUpstreamFinding::DispatchIndexMapDiffers {
                        index,
                        published: (*published).to_owned(),
                        registered: (*target).to_owned(),
                    });
                }
            }
        }
    }
    let (derived, reason_columns) = w4a5_dispatch_aggregate(files);
    if derived != W4A5_DISPATCH_AGGREGATE {
        findings.push(TickUpstreamFinding::DispatchAggregateSplitDiffers {
            derived,
            registered: W4A5_DISPATCH_AGGREGATE,
        });
    }
    if reason_columns == 0 {
        findings.push(TickUpstreamFinding::DispatchAggregateSplitUnwitnessed {
            bands: files.bands.len(),
        });
    }
    findings
}

/// The provenance the landing file claims for itself, checked against the bytes on disk.
///
/// This is deliberately **not** a pin list. Their tools and tapes are theirs to regenerate, and
/// pinning them would hang this crate's legs on their editor — the same rule this crate applies to
/// their checksum booklets. What is checked instead is that the file's own claims still resolve:
/// the generator it names, the summarizer that published it, the dispatcher file it says it is
/// pinned to, and the three tapes it says it replayed. `tapeSha` is a **16-hex prefix** in their
/// file, so it is compared as a prefix and stays a reading; a full sha in this crate's own source
/// stays the only thing that counts as a pin.
#[must_use]
pub fn w4a5_dispatch_provenance_findings(files: &W4A5DispatchFiles) -> Vec<TickUpstreamFinding> {
    let mut findings = Vec::new();
    if files.targets_schema != W4A5_DISPATCH_TARGETS_SCHEMA {
        // A schema this crate did not read has no provenance contract to keep.
        findings.push(TickUpstreamFinding::LandingSchemaDiffers {
            found: files.targets_schema.clone(),
        });
        return findings;
    }
    let workshop = workshop_dir();
    let evidence = evidence_dir();
    let mut checks: Vec<(&str, PathBuf, String, bool)> = Vec::new();
    if let Some(producer) = files.provenance.get("producer") {
        let claimed = files
            .provenance
            .get("producerSha")
            .cloned()
            .unwrap_or_default();
        checks.push(("generator", workshop.join(producer), claimed, false));
    }
    checks.push((
        "summarizer",
        workshop.join("tools/p159_summarize.js"),
        files
            .provenance
            .get("summarizerSha")
            .cloned()
            .unwrap_or_default(),
        false,
    ));
    checks.push((
        "dispatcher file it pins itself to",
        evidence.join("p5b158_dispatcher.json"),
        files
            .provenance
            .get("p158FileSha")
            .cloned()
            .unwrap_or_default(),
        false,
    ));
    let bands: BTreeSet<&str> = files
        .tape_claims
        .keys()
        .filter_map(|key| key.split('.').next())
        .collect();
    for band in bands {
        let Some(tape) = files.tape_claims.get(&format!("{band}.tape")) else {
            continue;
        };
        let claimed = files
            .tape_claims
            .get(&format!("{band}.tapeSha"))
            .cloned()
            .unwrap_or_default();
        checks.push((
            "tape",
            if tape.starts_with("tapes/") {
                workshop.join(tape)
            } else {
                evidence.join(tape.rsplit('/').next().unwrap_or(tape))
            },
            claimed,
            true,
        ));
    }
    for (which, path, claimed, allow_prefix) in checks {
        if claimed.is_empty() || !claimed.chars().all(|c| c.is_ascii_hexdigit()) {
            findings.push(TickUpstreamFinding::DispatchProvenanceUnclaimable {
                which: which.to_owned(),
                claimed,
            });
            continue;
        }
        if !allow_prefix && claimed.len() != 64 {
            findings.push(TickUpstreamFinding::DispatchProvenanceUnclaimable {
                which: which.to_owned(),
                claimed,
            });
            continue;
        }
        match hash_file(&path) {
            Ok((actual, _)) => {
                if !actual.starts_with(&claimed) {
                    findings.push(TickUpstreamFinding::DispatchProvenanceMoved {
                        which: which.to_owned(),
                        claimed,
                        actual,
                        path: path.to_string_lossy().into_owned(),
                    });
                }
            }
            Err(e) => findings.push(TickUpstreamFinding::DispatchProvenanceUnreadable {
                which: which.to_owned(),
                path: path.to_string_lossy().into_owned(),
                error: e.to_string(),
            }),
        }
    }
    findings
}
// ---------------------------------------------------------------------------------------
// The tail-jump block body: a byte walk rather than a transcription
// ---------------------------------------------------------------------------------------

/// Physical offset of the 32-byte block body the forensic line closed in its P5b163.
///
/// Their file labels it `entities.js player_cmd_dispatch entryPhys 0x14832`. This crate reads it
/// because the two claims it wants to repeat are **byte-order** claims — a table write that
/// happens before a gate is read, and a port byte whose source differs on the two sides of a
/// compare — and both are answers the bytes give without any tape at all.
pub const TAIL_BLOCK_PHYS: u32 = 0x14_832;

/// Length of the walked span, `TAIL_BLOCK_PHYS .. +0x20`. The walk has to end exactly here: a
/// width table one byte out lands somewhere else and reddens.
pub const TAIL_BLOCK_LEN: usize = 0x20;

/// The RAM cell the block's last instruction jumps through (`JMP $07F0`).
pub const TAIL_BLOCK_TRAMPOLINE: u16 = 0x07_F0;

/// The zero-page cell the block writes on every entry (`STA $07CE,Y`) and reads back before it
/// jumps out: one cell, one index register on both ends.
pub const TAIL_BLOCK_TABLE_CELL: u16 = 0x07_CE;

/// Base of the gate the lower side of the split reads (`LDA $0734,X`).
pub const TAIL_BLOCK_GATE_BASE: u16 = 0x07_34;

/// The cell the port value is written into on both sides. **Only** a byte of an operand: the
/// trampoline instruction it belongs to is installed elsewhere and its other bytes are outside
/// this span, so nothing here says which address the machine finally wrote.
pub const TAIL_BLOCK_PORT_BYTE: u16 = 0x07_F1;

/// The slot count the split compares against (`CPX #$04`).
pub const TAIL_BLOCK_SLOT_COUNT: u8 = 0x04;

/// How an opcode in this span carries its operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TailBlockOperandKind {
    /// Accumulator or implied: no operand byte.
    None,
    Immediate,
    ZeroPage,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    /// Branch: signed displacement from the byte after the instruction.
    Relative,
}

/// One row of the walk's opcode table: width, operand shape, and which flags the instruction is
/// allowed to change.
///
/// One table, three answers, on purpose. Width, operand shape and flag effects are stated in the
/// same row because the checks below depend on them agreeing: a leg that "knows" `STY` leaves
/// the flags alone while a second table says otherwise is two claims pretending to be one.
/// Anything unlisted answers `None` and reddens — this is not a 6502 decoder, it is the table
/// for the fourteen opcodes this 32-byte span really holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TailBlockOpcode {
    pub width: u32,
    pub kind: TailBlockOperandKind,
    /// Does the instruction write the carry flag? The domination argument for the `BCS` split is
    /// only as good as this column.
    pub writes_c: bool,
    /// Does the instruction write the zero flag? The same, for the `BNE`/`BEQ` pair.
    pub writes_z: bool,
    pub mnemonic: &'static str,
}

macro_rules! tail_block_row {
    ($width:expr, $kind:expr, $writes_c:expr, $writes_z:expr, $mnemonic:literal) => {
        Some(TailBlockOpcode {
            width: $width,
            kind: $kind,
            writes_c: $writes_c,
            writes_z: $writes_z,
            mnemonic: $mnemonic,
        })
    };
}

const fn tail_block_opcode(opcode: u8) -> Option<TailBlockOpcode> {
    use TailBlockOperandKind as K;
    match opcode {
        0xA5 => tail_block_row!(2, K::ZeroPage, false, true, "lda"),
        0x99 => tail_block_row!(3, K::AbsoluteY, false, false, "sta-abs-y"),
        0xE0 => tail_block_row!(2, K::Immediate, true, true, "cpx"),
        0xB0 => tail_block_row!(2, K::Relative, false, false, "bcs"),
        0xBD => tail_block_row!(3, K::AbsoluteX, false, true, "lda-abs-x"),
        0xD0 => tail_block_row!(2, K::Relative, false, false, "bne"),
        0x8C => tail_block_row!(3, K::Absolute, false, false, "sty"),
        0xF0 => tail_block_row!(2, K::Relative, false, false, "beq"),
        0x98 => tail_block_row!(1, K::None, false, true, "tya"),
        0x29 => tail_block_row!(2, K::Immediate, false, true, "and"),
        0x8D => tail_block_row!(3, K::Absolute, false, false, "sta"),
        0xB9 => tail_block_row!(3, K::AbsoluteY, false, true, "lda-abs-y"),
        0x4C => tail_block_row!(3, K::Absolute, false, false, "jmp"),
        0x60 => tail_block_row!(1, K::None, false, false, "rts"),
        _ => None,
    }
}

/// One walked instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TailBlockStep {
    /// Offset from [`TAIL_BLOCK_PHYS`].
    pub offset: usize,
    pub opcode: u8,
    pub op: TailBlockOpcode,
    /// Address for the absolute and indexed forms, byte value for an immediate, signed
    /// displacement for a branch, `None` where there is no operand.
    pub operand: Option<i32>,
}

impl TailBlockStep {
    /// Offset of the byte after this instruction.
    #[must_use]
    pub const fn next(&self) -> usize {
        self.offset + self.op.width as usize
    }

    /// For a branch, the offset it lands on; `None` for anything else.
    #[must_use]
    pub fn target(&self) -> Option<usize> {
        if self.op.kind != TailBlockOperandKind::Relative {
            return None;
        }
        Some((self.next() as i32 + self.operand?) as usize)
    }
}

/// Something wrong with the walk, or with a named fact this leg pins about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TailBlockFinding {
    /// An opcode outside the table: the span is not the one walked here.
    UnknownOpcode { offset: usize, opcode: u8 },
    /// An instruction whose bytes run past the span, so the walk cannot stay inside.
    InstructionRunsPastBlock { offset: usize, width: u32 },
    /// Widths summed to something other than the span length.
    WalkEndsInsideBlock { ended_at: usize },
    /// A branch aimed into the middle of an instruction: the walk's boundaries and the block's
    /// disagree.
    BranchTargetNotABoundary { offset: usize, target: usize },
    /// A named fact did not hold. `what` names the fact, so a red says which one moved.
    FactHoldsDifferently {
        what: &'static str,
        expected: String,
        found: String,
    },
}

/// Walk the span using [`tail_block_opcode`]'s widths, reporting every finding instead of
/// stopping at the first.
#[must_use]
pub fn tail_block_walk(bytes: &[u8]) -> (Vec<TailBlockStep>, Vec<TailBlockFinding>) {
    let mut steps = Vec::new();
    let mut findings = Vec::new();
    let mut offset = 0usize;
    while offset < TAIL_BLOCK_LEN {
        let Some(opcode) = bytes.get(offset).copied() else {
            break;
        };
        let Some(op) = tail_block_opcode(opcode) else {
            findings.push(TailBlockFinding::UnknownOpcode { offset, opcode });
            break;
        };
        let width = op.width as usize;
        if offset + width > TAIL_BLOCK_LEN {
            findings.push(TailBlockFinding::InstructionRunsPastBlock {
                offset,
                width: op.width,
            });
            break;
        }
        let operand = match op.kind {
            TailBlockOperandKind::None => None,
            TailBlockOperandKind::Immediate | TailBlockOperandKind::ZeroPage => {
                Some(i32::from(bytes[offset + 1]))
            }
            TailBlockOperandKind::Absolute
            | TailBlockOperandKind::AbsoluteX
            | TailBlockOperandKind::AbsoluteY => Some(i32::from(u16::from_le_bytes([
                bytes[offset + 1],
                bytes[offset + 2],
            ]))),
            TailBlockOperandKind::Relative => Some(i32::from(bytes[offset + 1] as i8)),
        };
        steps.push(TailBlockStep {
            offset,
            opcode,
            op,
            operand,
        });
        offset += width;
    }
    if offset != TAIL_BLOCK_LEN {
        findings.push(TailBlockFinding::WalkEndsInsideBlock { ended_at: offset });
    }
    let boundaries: Vec<usize> = steps.iter().map(|s| s.offset).collect();
    for step in &steps {
        if let Some(target) = step.target() {
            if target >= TAIL_BLOCK_LEN || !boundaries.contains(&target) {
                findings.push(TailBlockFinding::BranchTargetNotABoundary {
                    offset: step.offset,
                    target,
                });
            }
        }
    }
    (steps, findings)
}

/// Look up a walked step by offset.
#[must_use]
pub fn tail_block_step_at(steps: &[TailBlockStep], offset: usize) -> Option<&TailBlockStep> {
    steps.iter().find(|s| s.offset == offset)
}

/// The walk's expected shape, pinned: the offset of every instruction in the span. Recomputed
/// from the image and compared, never read back out of this table.
pub const TAIL_BLOCK_STEP_OFFSETS: [usize; 14] = [
    0x00, 0x02, 0x05, 0x07, 0x09, 0x0C, 0x0E, 0x11, 0x13, 0x14, 0x16, 0x19, 0x1C, 0x1F,
];

/// The facts this leg claims the bytes give, each checked without leaning on the walk's success.
///
/// Four separate claims, found one at a time, each one the reason a number on their side means
/// what it says:
///
///   * `table-write-precedes-gate` — the `STA $07CE,Y` sits before `CPX #$04`, so no branch can
///     put it behind the gate. Their §4's "not a pure dispatch" is a byte order, not an
///     interpretation.
///   * `port-source-split` — the lower side writes the port byte with `STY` (whole `Y`); the
///     upper side reaches it through `TYA`/`AND #$0F`. Their §2 wording is right, and the masked
///     half is the only half where `Y > $0F` can happen at all.
///   * `beq-always-taken-on-the-lower-side` — `LDA $0734,X` sets `Z`, `STY` is flag-neutral, so
///     arriving at the `BEQ` means `Z` is still set and the branch is taken. The `TYA` half is
///     reachable from the upper side only, which is what stops an instrument attributing an
///     `X < 4` sample to it.
///   * `rts-reachable-only-below-the-split` — the only edge into the early return is the `BNE`,
///     and the only way to the `BNE` is falling through a `BCS` whose carry came from `CPX #$04`
///     with nothing in between. "Returned early with `X >= 4`" is therefore not something these
///     bytes can do: a counter for it is an instrument self-check, never a reading about the
///     game.
///
/// Plus the exit shape, `exit-reads-the-table-cell-then-jumps`: the byte it wrote is read back
/// with the same index register, then an absolute `JMP $07F0` leaves — the block's own tail is
/// not an `RTS`.
#[must_use]
pub fn tail_block_facts(steps: &[TailBlockStep]) -> Vec<TailBlockFinding> {
    let mut findings = Vec::new();
    let mut differ = |what: &'static str, expected: String, found: String| {
        findings.push(TailBlockFinding::FactHoldsDifferently {
            what,
            expected,
            found,
        });
    };
    let label = |step: Option<&TailBlockStep>| match step {
        Some(s) => match s.operand {
            Some(value) => format!("+{:04x} {} {:04X}", s.offset, s.op.mnemonic, value),
            None => format!("+{:04x} {}", s.offset, s.op.mnemonic),
        },
        None => "absent".to_owned(),
    };
    let find = |mnemonic: &str, operand: Option<i32>| {
        steps
            .iter()
            .find(|s| s.op.mnemonic == mnemonic && s.operand == operand)
    };
    let find_op = |mnemonic: &str| steps.iter().find(|s| s.op.mnemonic == mnemonic);

    // 1. The table write is not behind the gate.
    let store = find("sta-abs-y", Some(i32::from(TAIL_BLOCK_TABLE_CELL)));
    let compare = find_op("cpx");
    match (store, compare) {
        (Some(store), Some(compare)) => {
            if store.offset >= compare.offset {
                differ(
                    "table-write-precedes-gate",
                    format!("sta ${TAIL_BLOCK_TABLE_CELL:04X},y before the cpx"),
                    format!("{} then {}", label(Some(store)), label(Some(compare))),
                );
            }
            let accesses: Vec<usize> = steps
                .iter()
                .filter(|s| s.operand == Some(i32::from(TAIL_BLOCK_TABLE_CELL)))
                .map(|s| s.offset)
                .collect();
            if accesses.len() != 2 || accesses.first() != Some(&store.offset) {
                differ(
                    "table-write-precedes-gate",
                    "the table cell is touched exactly twice, first by this write".to_owned(),
                    format!("at {accesses:?}"),
                );
            }
            if tail_block_step_at(steps, compare.next()).is_none_or(|step| step.opcode != 0xB0) {
                differ(
                    "table-write-precedes-gate",
                    "the instruction after the cpx is the bcs split".to_owned(),
                    label(tail_block_step_at(steps, compare.next())),
                );
            }
        }
        (store, compare) => differ(
            "table-write-precedes-gate",
            format!(
                "a sta ${TAIL_BLOCK_TABLE_CELL:04X},y and a cpx #${TAIL_BLOCK_SLOT_COUNT:02X}, both present"
            ),
            format!("{} / {}", label(store), label(compare)),
        ),
    }

    // 2. Two port sources, split by one compare.
    let split = find_op("bcs");
    let sty = find("sty", Some(i32::from(TAIL_BLOCK_PORT_BYTE)));
    let sta = find("sta", Some(i32::from(TAIL_BLOCK_PORT_BYTE)));
    let upper = split
        .and_then(|s| s.target())
        .and_then(|t| tail_block_step_at(steps, t));
    match (split, sty, sta, upper) {
        (Some(split), Some(sty), Some(sta), Some(upper)) => {
            if upper.opcode != 0x98 {
                differ(
                    "port-source-split",
                    "the upper side starts with tya".to_owned(),
                    label(Some(upper)),
                );
            }
            let masked = tail_block_step_at(steps, upper.next());
            if !(masked.is_some_and(|m| m.opcode == 0x29 && m.operand == Some(0x0F)))
                || masked.is_none_or(|m| m.next() != sta.offset)
            {
                differ(
                    "port-source-split",
                    format!("tya / and #$0F / sta ${TAIL_BLOCK_PORT_BYTE:04X}, in that order"),
                    format!(
                        "{} then {}",
                        label(Some(upper)),
                        label(masked.or(Some(sta)))
                    ),
                );
            }
            let on_the_way_through = split
                .target()
                .is_some_and(|t| sty.offset > split.offset && sty.offset < t);
            let past_the_branch = split.target().is_some_and(|t| sta.offset >= t);
            if !on_the_way_through || !past_the_branch {
                differ(
                    "port-source-split",
                    "the sty on the fall-through side, the sta on the taken side".to_owned(),
                    format!(
                        "{} ... {} ... {}",
                        label(Some(sty)),
                        label(Some(split)),
                        label(Some(sta))
                    ),
                );
            }
        }
        (split, sty, sta, _) => differ(
            "port-source-split",
            format!(
                "a bcs, a sty ${TAIL_BLOCK_PORT_BYTE:04X} and a sta ${TAIL_BLOCK_PORT_BYTE:04X}"
            ),
            format!("{} / {} / {}", label(split), label(sty), label(sta)),
        ),
    }

    // 3. The lower side's BEQ cannot fall through.
    let gate = find("lda-abs-x", Some(i32::from(TAIL_BLOCK_GATE_BASE)));
    let branch_out = gate.and_then(|g| tail_block_step_at(steps, g.next()));
    let always = sty.and_then(|s| tail_block_step_at(steps, s.next()));
    match (branch_out, always, sty) {
        (Some(branch_out), Some(always), Some(sty)) if branch_out.opcode == 0xD0 => {
            if always.opcode != 0xF0 {
                differ(
                    "beq-always-taken-on-the-lower-side",
                    "a beq directly after the branch out".to_owned(),
                    label(Some(always)),
                );
            }
            let between: Vec<usize> = steps
                .iter()
                .filter(|s| s.offset > branch_out.offset && s.offset < always.offset)
                .map(|s| s.offset)
                .collect();
            if between != [sty.offset] {
                differ(
                    "beq-always-taken-on-the-lower-side",
                    format!(
                        "the port store at +{:04x} is the only step between them",
                        sty.offset
                    ),
                    format!("steps at {between:?}"),
                );
            }
            if sty.op.writes_z {
                differ(
                    "beq-always-taken-on-the-lower-side",
                    "the port store has to leave the flags alone".to_owned(),
                    sty.op.mnemonic.to_owned(),
                );
            }
            if always.target() != find_op("lda-abs-y").map(|s| s.offset) {
                differ(
                    "beq-always-taken-on-the-lower-side",
                    "the beq lands on the read-back of the table cell".to_owned(),
                    format!(
                        "{} -> {}",
                        label(Some(always)),
                        label(always.target().and_then(|t| tail_block_step_at(steps, t)))
                    ),
                );
            }
        }
        (branch_out, always, sty) => differ(
            "beq-always-taken-on-the-lower-side",
            "a bne, the port store, then a beq on the lower side".to_owned(),
            format!("{} / {} / {}", label(branch_out), label(sty), label(always)),
        ),
    }

    // 4. The early return sits below the split, by construction.
    let rts = find_op("rts");
    match (branch_out, rts, split, compare, gate) {
        (Some(branch_out), Some(rts), Some(split), Some(compare), Some(gate)) => {
            if branch_out.target() != Some(rts.offset) {
                differ(
                    "rts-reachable-only-below-the-split",
                    "the bne is the only edge into the rts".to_owned(),
                    format!(
                        "{} -> {}",
                        label(Some(branch_out)),
                        label(
                            branch_out
                                .target()
                                .and_then(|t| tail_block_step_at(steps, t))
                        )
                    ),
                );
            }
            if rts.offset != TAIL_BLOCK_LEN - 1 {
                differ(
                    "rts-reachable-only-below-the-split",
                    "the rts is the last byte of the span".to_owned(),
                    label(Some(rts)),
                );
            }
            let carried: Vec<&str> = steps
                .iter()
                .filter(|s| s.offset > compare.offset && s.offset < split.offset)
                .filter(|s| s.op.writes_c)
                .map(|s| s.op.mnemonic)
                .collect();
            if !carried.is_empty() {
                differ(
                    "rts-reachable-only-below-the-split",
                    "nothing between the cpx and the bcs touches carry".to_owned(),
                    carried.join(" / "),
                );
            }
            let aimed: Vec<usize> = steps
                .iter()
                .filter_map(|s| s.target())
                .filter(|t| *t == gate.offset)
                .collect();
            if !aimed.is_empty() {
                differ(
                    "rts-reachable-only-below-the-split",
                    "nothing inside the span branches into the gate read".to_owned(),
                    format!("aimed from {aimed:?}"),
                );
            }
            if split.target().is_none_or(|t| t <= gate.offset) {
                differ(
                    "rts-reachable-only-below-the-split",
                    "the upper side jumps past the gate read, so it never sees it".to_owned(),
                    format!(
                        "{} -> {}",
                        label(Some(split)),
                        label(split.target().and_then(|t| tail_block_step_at(steps, t)))
                    ),
                );
            }
        }
        (branch_out, rts, _, _, _) => differ(
            "rts-reachable-only-below-the-split",
            "a bne, an rts, a bcs and a cpx, all present".to_owned(),
            format!("{} / {}", label(branch_out), label(rts)),
        ),
    }

    // 5. The exit reads back the byte it wrote, then leaves through the trampoline.
    let jump = find("jmp", Some(i32::from(TAIL_BLOCK_TRAMPOLINE)));
    let read_back = find("lda-abs-y", Some(i32::from(TAIL_BLOCK_TABLE_CELL)));
    match (jump, read_back) {
        (Some(jump), Some(read_back)) => {
            if read_back.next() != jump.offset {
                differ(
                    "exit-reads-the-table-cell-then-jumps",
                    "the read-back sits directly before the jump".to_owned(),
                    format!("{} then {}", label(Some(read_back)), label(Some(jump))),
                );
            }
            if steps.last().is_none_or(|last| last.opcode != 0x60) {
                differ(
                    "exit-reads-the-table-cell-then-jumps",
                    "the span ends on the rts the bne aims at".to_owned(),
                    label(steps.last().copied().as_ref()),
                );
            }
        }
        (jump, read_back) => differ(
            "exit-reads-the-table-cell-then-jumps",
            format!("jmp ${TAIL_BLOCK_TRAMPOLINE:04X} after lda ${TAIL_BLOCK_TABLE_CELL:04X},y"),
            format!("{} / {}", label(jump), label(read_back)),
        ),
    }
    findings
}

/// Byte-pattern occurrences of a three-byte instruction **shape** in the physical PRG image.
///
/// This is deliberately weaker than a decoder and is named for what it actually is: it walks
/// every offset and asks whether `opcode` and the two operand bytes match, without knowing
/// where instructions start. Three consequences have to travel with any number it produces:
///
///   * a **zero** is the useful answer. "No site matches this shape" means no byte sequence in
///     the image looks like that instruction at all, so no decoded census could find one;
///   * a **count** is not a writer set. Data can spell an instruction, and a genuine site can
///     be counted that no CPU reaches;
///   * addressing forms with no operand bytes in the instruction — `(zp),Y`, `[$addr],X`, the
///     boot clear's `sta ($04),Y` at `ph$1fd7b` ([`W4A5_CENSUS_SITES`]) — are invisible here by
///     construction. A shape census says nothing about them, in either direction.
///
/// Offsets are physical PRG offsets, the same coordinate as [`TAIL_BLOCK_PHYS`].
#[must_use]
pub fn prg_byte_pattern_sites(bytes: &[u8], opcodes: &[u8], operand: [u8; 2]) -> Vec<usize> {
    let mut sites = Vec::new();
    if bytes.len() < 3 {
        return sites;
    }
    for offset in 0..bytes.len() - 2 {
        if opcodes.contains(&bytes[offset]) && bytes[offset + 1..offset + 3] == operand {
            sites.push(offset);
        }
    }
    sites
}

/// One way of naming a run of zero-page cells: a base plus the index range observed for it.
///
/// The gate the block reads is addressed **two** ways by two different routines, and both
/// spellings were needed to see that they name the same bytes: the base comes from the ROM
/// bytes, the index range from a band. Keeping them as rows instead of collapsing them into
/// "cell `$0734`" is what keeps an instrument from counting one byte twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateCellConvention {
    /// Whose reading supplied this convention, and in their words.
    pub label: &'static str,
    /// Operand base the instruction carries.
    pub base: u16,
    /// Index values the band actually observed, inclusive.
    pub index_low: u8,
    pub index_high: u8,
}

impl GateCellConvention {
    /// The cells this convention can name.
    #[must_use]
    pub fn cells(&self) -> Vec<u16> {
        let mut out = Vec::new();
        let mut index = self.index_low;
        while index <= self.index_high {
            out.push(self.base + u16::from(index));
            index += 1;
        }
        out
    }
}

/// Three conventions in play, each one half transcribed and half recomputed: the base and the
/// uniqueness of each spelling come from the image bytes ([`prg_byte_pattern_sites`]), the index
/// ranges from their bands. The reader's `X in 00..03` is their P5b163 `gatev` rows; the two
/// writer ranges come from their P5b164 role-station `X` histograms in
/// `evidence/p5b164_gate_writers.json` sha256 6351c40d256b2dd2d94fc54e9ec0d3d9e3dcc8a6abcbbc7d732ad1d42df83b20,
/// which is where `04..07` for the role stations and `15..18` for `ph$14180` are read from —
/// those two ranges are **band readings**, not ROM bounds, so they carry their band names and
/// are never unioned across bands.
pub const GATE_CELL_CONVENTIONS: [GateCellConvention; 3] = [
    GateCellConvention {
        label: "read: lda $0734,x inside the block (their P5b163 gatev rows: x in 00..03)",
        base: 0x07_34,
        index_low: 0x00,
        index_high: 0x03,
    },
    GateCellConvention {
        label: "write: sta $0730,x at the four role stations (their P5b164 W1: x in 04..07)",
        base: 0x07_30,
        index_low: 0x04,
        index_high: 0x07,
    },
    GateCellConvention {
        label: "write: sta $071f,x at the init station ph$14180 (their P5b164 W1: x in 15..18)",
        base: 0x07_1F,
        index_low: 0x15,
        index_high: 0x18,
    },
];

/// What the conventions above do and do not say the same thing about.
#[must_use]
pub fn gate_cell_convention_findings() -> Vec<TailBlockFinding> {
    let mut findings = Vec::new();
    let mut differ = |what: &'static str, expected: String, found: String| {
        findings.push(TailBlockFinding::FactHoldsDifferently {
            what,
            expected,
            found,
        });
    };
    let mut seen: Vec<&GateCellConvention> = Vec::new();
    for row in &GATE_CELL_CONVENTIONS {
        if row.cells().is_empty() {
            differ(
                "gate-cell-conventions-name-one-run",
                "a non-empty index range".to_owned(),
                row.label.to_owned(),
            );
        }
        for other in &seen {
            let share_index = !(row.index_high < other.index_low
                || other.index_high < row.index_low
                || row.base != other.base);
            if share_index {
                differ(
                    "gate-cell-conventions-name-one-run",
                    "two conventions that differ in base, index range, or both".to_owned(),
                    format!("{} and {}", row.label, other.label),
                );
            }
        }
        seen.push(row);
    }
    let first = GATE_CELL_CONVENTIONS[0].cells();
    for row in &GATE_CELL_CONVENTIONS[1..] {
        if row.cells() != first {
            differ(
                "gate-cell-conventions-name-one-run",
                format!("{first:?}"),
                format!("{} -> {:?}", row.label, row.cells()),
            );
        }
    }
    findings
}

/// One transcribed row of their P5b163 per-event context samples: what their instrument saw at
/// the block's entry, counted here so the *strength* of their port prediction is on the record
/// next to the byte fact it tests.
///
/// The distinction the fields keep apart is the one their §2 needs: `upper_distinguishing` is
/// how many `X >= 4` samples would have separated "port from `Y & $0F`" from "port from
/// `A & $0F`", and `lower_whole_byte_possible` is how many `X < 4` samples could have separated
/// "whole `Y`" from "`Y & $0F`". A zero in the second column is not a failure — it is the reason
/// the lower half of their wording is only confirmed on the bytes, never on those bands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TheirPortLawRow {
    /// Their band key, transcribed.
    pub band: &'static str,
    /// The tape the band replayed, transcribed from `bands.<band>.tape`.
    pub tape: &'static str,
    /// `bands.<band>.boots`, transcribed. A band that crossed a reset is a different object, so
    /// the number travels with it.
    pub boots: u8,
    pub samples: usize,
    pub upper: usize,
    pub upper_distinguishing: usize,
    pub lower: usize,
    pub lower_whole_byte_possible: usize,
    /// Their `counters.predPortBad`, transcribed.
    pub pred_port_bad: u64,
}

/// Three bands, transcribed by counting `bands.*.entry[].ctx` in
/// `evidence/p5b163_gate.json` sha256 c16b6a7550a86066ae7c28ff2d667ce4bd59496be8a00ce158373f352166d7ab.
/// This crate ran no tape to produce them; it counted their published samples.
pub const THEIR_PORT_LAW_ROWS: [TheirPortLawRow; 3] = [
    TheirPortLawRow {
        band: "pause",
        tape: "tapes/tape_pause.json",
        boots: 1,
        samples: 52,
        upper: 8,
        upper_distinguishing: 7,
        lower: 44,
        lower_whole_byte_possible: 0,
        pred_port_bad: 0,
    },
    TheirPortLawRow {
        band: "over",
        tape: "tapes/tape_gameover.json",
        boots: 1,
        samples: 54,
        upper: 9,
        upper_distinguishing: 8,
        lower: 45,
        lower_whole_byte_possible: 0,
        pred_port_bad: 0,
    },
    TheirPortLawRow {
        band: "bossinj",
        tape: "evidence/p5b113_tape_bossinj_s3.json",
        boots: 2,
        samples: 54,
        upper: 12,
        upper_distinguishing: 12,
        lower: 42,
        lower_whole_byte_possible: 0,
        pred_port_bad: 0,
    },
];

/// Arithmetic over the transcribed rows, plus the two statements they entitle and the one they
/// do not.
#[must_use]
pub fn their_port_law_findings() -> Vec<TailBlockFinding> {
    let mut findings = Vec::new();
    let mut differ = |what: &'static str, expected: String, found: String| {
        findings.push(TailBlockFinding::FactHoldsDifferently {
            what,
            expected,
            found,
        });
    };
    let mut total_upper = 0usize;
    let mut total_distinguishing = 0usize;
    for row in &THEIR_PORT_LAW_ROWS {
        if row.upper + row.lower != row.samples {
            differ(
                "their-port-law-samples-split",
                format!("{} = {} + {}", row.samples, row.upper, row.lower),
                format!("{} + {} for {}", row.upper, row.lower, row.band),
            );
        }
        if row.upper_distinguishing > row.upper {
            differ(
                "their-port-law-samples-split",
                format!(
                    "distinguishing samples within the upper half ({})",
                    row.upper
                ),
                format!("{} for {}", row.upper_distinguishing, row.band),
            );
        }
        if row.lower_whole_byte_possible > row.lower {
            differ(
                "their-port-law-samples-split",
                format!(
                    "whole-byte candidates within the lower half ({})",
                    row.lower
                ),
                format!("{} for {}", row.lower_whole_byte_possible, row.band),
            );
        }
        if row.pred_port_bad != 0 {
            differ(
                "their-port-law-was-not-tautological",
                "their counter predPortBad at zero".to_owned(),
                format!("{} for {}", row.pred_port_bad, row.band),
            );
        }
        total_upper += row.upper;
        total_distinguishing += row.upper_distinguishing;
    }
    // The upper half of their wording was exercised: with a counter at zero and samples where
    // the two candidate sources disagree, "the source is Y, not A" is a reading, not a tautology.
    if total_distinguishing == 0 || total_distinguishing > total_upper {
        differ(
            "their-port-law-was-not-tautological",
            "some upper-half sample where a&$0F and y&$0F differ".to_owned(),
            format!("{total_distinguishing} of {total_upper}"),
        );
    }
    // The lower half was not: no sample there has Y > $0F, so those bands cannot tell a masked
    // write from a whole-byte write. Pinned as a zero on purpose — if a future band supplies
    // candidates, this red is the instruction to withdraw the disclaimer.
    let lower_candidates: usize = THEIR_PORT_LAW_ROWS
        .iter()
        .map(|row| row.lower_whole_byte_possible)
        .sum();
    if lower_candidates != 0 {
        differ(
            "their-port-law-lower-half-unexercised",
            "no lower-half sample can separate whole Y from Y&$0F".to_owned(),
            format!("{lower_candidates} candidates"),
        );
    }
    findings
}

// ---------------------------------------------------------------------------
// P5c88: their upstream attribution of the gate's writer stations (their P5b165) read as
// accounts, not adopted as a story.
// ---------------------------------------------------------------------------

/// Their upstream-attribution file, published in their P5b165.
pub const GATE_UPSTREAM_FILE: &str = "evidence/p5b165_gate_upstream.json";

/// The witness they asked this crate to record, in their words: **"p5b164 each station's
/// `nMain`/`X` histogram ⇄ p165 upstream-attributed event sums agree cell by cell
/// (386/4407/7130)"**, definition name `dd2-p5b165/v1-U3`, pinned through
/// `evidence/p5b165_gate_upstream_checksums.txt` (the file itself:
/// `evidence/p5b165_gate_upstream.json sha256 01daa2762d9d5fa0da663543a8aa4b45a2c41fdac5874c11ba65a6f468b57308`,
/// joined to `evidence/p5b164_gate_writers.json sha256 6351c40d256b2dd2d94fc54e9ec0d3d9e3dcc8a6abcbbc7d732ad1d42df83b20`).
/// Recorded here as **transcription plus arithmetic**: this crate opened both of their files and re-added their own columns. It ran
/// no tape, so the agreement is **two of their instruments agreeing with each other**, and this
/// crate is a reader, not a second instrument.
///
/// What the leg below does add is that the agreement is **not a total**: the same numbers also
/// hold cell by cell per station, and one station's cell is filled entirely by their own
/// `noJsrFrame` bucket. That distinction is the reason this is registered rather than waved
/// through — see [`gate_upstream_audit_findings`].
pub const GATE_UPSTREAM_WITNESS: &str = "dd2-p5b165/v1-U3";

/// The band totals their `U3` cross-check quotes, in their band order.
pub const GATE_UPSTREAM_WITNESS_TOTALS: [(&str, u64); 3] =
    [("pause", 386), ("over", 4407), ("bossinj", 7130)];

/// How their schema is spelled in the file this leg reads.
pub const GATE_UPSTREAM_SCHEMA: &str = "dd2-p5b165/v1";

/// One station's row of their upstream table, with the two counts their writers file carries
/// beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateUpstreamStationRow {
    /// Their station label, verbatim (`ph$146d8`).
    pub station: String,
    /// `Σ attr[callsite]` — events their caller probe put inside a JSR block.
    pub attributed: u64,
    /// `Σ outBlock[edge]` — events whose caller sits outside the block they attributed.
    pub out_block: u64,
    /// `noJsrFrame` — their residual bucket: main-window writes with no JSR frame to attribute.
    pub no_jsr_frame: u64,
    /// `f2f3` — their other residual bucket, kept separate rather than folded into the above.
    pub f2f3: u64,
    /// `bands.<band>.producers[station].nMain` in their writers file, if that file lists the
    /// station at all. `None` is a finding, not a zero.
    pub writer_main: Option<u64>,
    /// `Σ producers[station].xs`, the per-`X` histogram their U3 names.
    pub writer_x_sum: u64,
}

/// One band, joining the two files by band key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateUpstreamBandRow {
    /// Their band key.
    pub band: String,
    /// `bands.<band>.boots`, transcribed: a band that crossed a reset is a different object.
    pub boots: u64,
    /// `bands.<band>.evs` — their attributed-event total for the band.
    pub evs: u64,
    /// `bands.<band>.writesMain` from their writers file.
    pub writes_main: Option<u64>,
    /// The station rows, sorted by their station label.
    pub stations: Vec<GateUpstreamStationRow>,
}

/// Both of their files, read together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateUpstreamAudit {
    /// Their `schema` field.
    pub schema: String,
    /// Their `p5b164Sha` field: the writers-file hash their own file claims to be joined to.
    pub claimed_writers_sha: String,
    /// Joined bands, in the order their upstream file lists them.
    pub bands: Vec<GateUpstreamBandRow>,
}

/// The writers-file hash this crate actually holds on disk for the file it joined, so their
/// self-declared join can be checked instead of trusted. The value is the one already cited
/// above for `evidence/p5b164_gate_writers.json sha256 6351c40d256b2dd2d94fc54e9ec0d3d9e3dcc8a6abcbbc7d732ad1d42df83b20`;
/// the constant exists so the join check below compares bytes, not prose.
pub const GATE_WRITERS_FILE_SHA256: &str =
    "6351c40d256b2dd2d94fc54e9ec0d3d9e3dcc8a6abcbbc7d732ad1d42df83b20";

fn gate_u64_table(value: Option<&serde_json::Value>) -> Result<Vec<(String, u64)>, String> {
    let Some(map) = value.and_then(serde_json::Value::as_object) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::with_capacity(map.len());
    for (key, raw) in map {
        let number = raw
            .as_u64()
            .ok_or_else(|| format!("key {key} is not a count"))?;
        out.push((key.clone(), number));
    }
    out.sort();
    Ok(out)
}

impl GateUpstreamAudit {
    /// Read their upstream file and their writers file and join them by band and station.
    ///
    /// Every field used is **required**: a renamed or missing key is an error, because a leg
    /// that silently reads a shorter table reports "no disagreement" about a table it never
    /// read. `writers_path` is hashed as it is read, so a swap of that file is caught here
    /// rather than by whoever notices the bytes.
    pub fn read(upstream_path: &Path, writers_path: &Path) -> Result<Self, String> {
        let read_json = |path: &Path| -> Result<serde_json::Value, String> {
            let text =
                std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            serde_json::from_str(&text).map_err(|e| format!("{}: not JSON: {e}", path.display()))
        };
        let upstream = read_json(upstream_path)?;
        let writers = read_json(writers_path)?;
        let schema = upstream
            .get("schema")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "upstream file has no schema string".to_owned())?
            .to_owned();
        let claimed_writers_sha = upstream
            .get("p5b164Sha")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "upstream file has no p5b164Sha string".to_owned())?
            .to_owned();
        let upstream_bands = upstream
            .get("bands")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "upstream file has no bands object".to_owned())?;
        let writer_bands = writers
            .get("bands")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "writers file has no bands object".to_owned())?;
        let mut bands = Vec::new();
        for (band, band_value) in upstream_bands {
            let evs = band_value
                .get("evs")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| format!("band {band} has no numeric evs"))?;
            let boots = band_value
                .get("boots")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| format!("band {band} has no numeric boots"))?;
            let writer_band = writer_bands
                .get(band)
                .ok_or_else(|| format!("writers file has no band {band}"))?;
            let writes_main = writer_band
                .get("writesMain")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| format!("writers band {band} has no numeric writesMain"))?;
            let mut writer_stations = Vec::new();
            if let Some(rows) = writer_band
                .get("producers")
                .and_then(serde_json::Value::as_array)
            {
                for row in rows {
                    let Some(station) = row.get("station").and_then(serde_json::Value::as_str)
                    else {
                        return Err(format!(
                            "writers band {band} has a producer without a station"
                        ));
                    };
                    let main = row
                        .get("nMain")
                        .and_then(serde_json::Value::as_u64)
                        .ok_or_else(|| format!("{station} has no numeric nMain"))?;
                    let xs = gate_u64_table(row.get("xs"))?;
                    writer_stations.push((
                        station.to_owned(),
                        main,
                        xs.iter().map(|(_, count)| count).sum::<u64>(),
                    ));
                }
            }
            let station_values = band_value
                .get("sites")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| format!("band {band} has no sites object"))?;
            let mut stations = Vec::new();
            for (station, row) in station_values {
                let attributed: u64 = gate_u64_table(row.get("attr"))?
                    .iter()
                    .map(|(_, count)| count)
                    .sum();
                let out_block: u64 = gate_u64_table(row.get("outBlock"))?
                    .iter()
                    .map(|(_, count)| count)
                    .sum();
                let bucket = |key: &str| -> Result<u64, String> {
                    row.get(key)
                        .and_then(serde_json::Value::as_u64)
                        .ok_or_else(|| format!("{station} has no numeric {key}"))
                };
                let writer = writer_stations.iter().find(|(name, _, _)| name == station);
                stations.push(GateUpstreamStationRow {
                    station: station.clone(),
                    attributed,
                    out_block,
                    no_jsr_frame: bucket("noJsrFrame")?,
                    f2f3: bucket("f2f3")?,
                    writer_main: writer.map(|(_, main, _)| *main),
                    writer_x_sum: writer.map(|(_, _, sum)| *sum).unwrap_or_default(),
                });
            }
            stations.sort_by(|a, b| a.station.cmp(&b.station));
            bands.push(GateUpstreamBandRow {
                band: band.clone(),
                boots,
                evs,
                writes_main: Some(writes_main),
                stations,
            });
        }
        bands.sort_by(|a, b| a.band.cmp(&b.band));
        Ok(Self {
            schema,
            claimed_writers_sha,
            bands,
        })
    }
}

/// What can disagree between their two files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateUpstreamFinding {
    /// Their `schema` is not the spelling registered here.
    SchemaDiffers { found: String },
    /// Their file declares which writers file it was joined to and that is not the bytes this
    /// crate joined. Every number below would then be a join across two revisions.
    WritersJoinDiffers { claimed: String, on_disk: String },
    /// A band their witness names is absent from one of the two files.
    BandMissing { band: &'static str },
    /// `evs` and `writesMain` are two different instruments' counts of one thing.
    BandTotalDiffers {
        band: String,
        evs: u64,
        writes_main: Option<u64>,
    },
    /// The witness totals moved.
    WitnessTotalDiffers {
        band: &'static str,
        pinned: u64,
        found: Option<u64>,
    },
    /// A station appears in one file's table for a band and not the other's.
    StationSetDiffers {
        band: String,
        upstream_only: Vec<String>,
        writers_only: Vec<String>,
    },
    /// Their U3 cell: `attr + outBlock (+ noJsrFrame + f2f3)` against their writer `nMain`.
    StationSumDiffers {
        band: String,
        station: String,
        attributed: u64,
        out_block: u64,
        no_jsr_frame: u64,
        f2f3: u64,
        writer_main: Option<u64>,
    },
    /// Their `X` histogram does not add up to their own `nMain` for a station.
    StationHistogramDiffers {
        band: String,
        station: String,
        writer_main: u64,
        writer_x_sum: u64,
    },
}

/// Re-add their columns. Six separate complaints, so a red names its own trouble.
///
/// The reading this function exists to make impossible to lose: their `U3` is quoted as a band
/// total (`386/4407/7130`), and it also holds **cell by cell** — except that for `ph$14164` the
/// cell is filled **only** by `noJsrFrame`, i.e. by the bucket their own file defines as "a
/// main-window write with no JSR frame to attribute". So the totals are an account that balances
/// against their writers file, not evidence that every write has a named caller: the station that
/// carries most of the `over` band's count (986 of 4407) is precisely the one with no caller
/// attributed at all.
#[must_use]
pub fn gate_upstream_audit_findings(audit: &GateUpstreamAudit) -> Vec<GateUpstreamFinding> {
    let mut findings = Vec::new();
    if audit.schema != GATE_UPSTREAM_SCHEMA {
        findings.push(GateUpstreamFinding::SchemaDiffers {
            found: audit.schema.clone(),
        });
    }
    if !audit
        .claimed_writers_sha
        .eq_ignore_ascii_case(GATE_WRITERS_FILE_SHA256)
    {
        findings.push(GateUpstreamFinding::WritersJoinDiffers {
            claimed: audit.claimed_writers_sha.clone(),
            on_disk: GATE_WRITERS_FILE_SHA256.to_owned(),
        });
    }
    for (band, pinned) in GATE_UPSTREAM_WITNESS_TOTALS {
        let found = audit
            .bands
            .iter()
            .find(|row| row.band == band)
            .map(|row| row.evs);
        if found.is_none() {
            findings.push(GateUpstreamFinding::BandMissing { band });
        }
        if found != Some(pinned) {
            findings.push(GateUpstreamFinding::WitnessTotalDiffers {
                band,
                pinned,
                found,
            });
        }
    }
    for band in &audit.bands {
        if band.writes_main != Some(band.evs) {
            findings.push(GateUpstreamFinding::BandTotalDiffers {
                band: band.band.clone(),
                evs: band.evs,
                writes_main: band.writes_main,
            });
        }
        let writer_only: Vec<String> = band
            .stations
            .iter()
            .filter(|row| row.writer_main.is_none())
            .map(|row| row.station.clone())
            .collect();
        if !writer_only.is_empty() {
            findings.push(GateUpstreamFinding::StationSetDiffers {
                band: band.band.clone(),
                upstream_only: writer_only,
                writers_only: Vec::new(),
            });
        }
        for station in &band.stations {
            let Some(writer_main) = station.writer_main else {
                continue;
            };
            let sum = station
                .attributed
                .saturating_add(station.out_block)
                .saturating_add(station.no_jsr_frame)
                .saturating_add(station.f2f3);
            if sum != writer_main {
                findings.push(GateUpstreamFinding::StationSumDiffers {
                    band: band.band.clone(),
                    station: station.station.clone(),
                    attributed: station.attributed,
                    out_block: station.out_block,
                    no_jsr_frame: station.no_jsr_frame,
                    f2f3: station.f2f3,
                    writer_main: station.writer_main,
                });
            }
            if station.writer_x_sum != writer_main {
                findings.push(GateUpstreamFinding::StationHistogramDiffers {
                    band: band.band.clone(),
                    station: station.station.clone(),
                    writer_main,
                    writer_x_sum: station.writer_x_sum,
                });
            }
        }
    }
    findings
}

/// The station their witness fills entirely from `noJsrFrame`, and the band where it is biggest.
/// Pinned as data because it is the cell that decides how the witness may be worded.
pub const GATE_UPSTREAM_UNATTRIBUTED_STATION: &str = "ph$14164";

/// Which station cells the witness leans on `noJsrFrame` for, band by band.
#[must_use]
pub fn gate_upstream_unattributed_share(audit: &GateUpstreamAudit) -> Vec<(String, String, u64)> {
    let mut out = Vec::new();
    for band in &audit.bands {
        for station in &band.stations {
            if station.no_jsr_frame > 0 {
                out.push((
                    band.band.clone(),
                    station.station.clone(),
                    station.no_jsr_frame,
                ));
            }
        }
    }
    out
}
