//! The **physical PRG image** channel, and the only way this crate looks a ROM
//! byte up without trusting a copy of it in a comment.
//!
//! The channel is `workshop/tapes/dd2_source_domain_v1.jsonl` (contract
//! `dd2-source-domain/v1`, recorded by the JS forensic line): one `t:"head"`
//! line with the ROM's md5 and byte count, one `t:"prg"` line carrying the
//! whole 256 KiB physical PRG image as one hex run, and one `t:"site"` line per
//! decoded instruction window. The bytes are the machine's own: the head's
//! `prgNote` says the image is address-increasing and was never erased, so a
//! 16-byte ROM table can be read at its physical offset without any bank
//! arithmetic — a table that lives in one 8K slot is at the same physical
//! offset whenever the machine reaches it.
//!
//! Why this exists as its own module rather than a constant: every rule that
//! reads a ROM table can either *restate* the table (which is a claim about the
//! ROM written by whoever typed it) or *recompute* it from bytes the repository
//! carries. This module is the recomputation half; the rules keep their pinned
//! constant so that a ROM image moving is a red test rather than a silent
//! behaviour change, and one leg per rule compares the two.
//!
//! **Three coordinate systems name the same bytes, and two of them say `bank 7`.**
//! Quote one without naming it and the sentence reads like a disagreement where
//! there is none:
//!
//!   * the **logical CPU address** (`$8000..$FFFF`) a 6502 program executes
//!     against; what a viewport is indexed by, and what
//!     [`crate::advtail::ROM_UPPER_REFUSAL`] is a line through;
//!   * the **cartridge-file-order 8 KiB slot** index (`0..16`) of the published
//!     image, `slot = physical offset >> 13`: the counting this crate's
//!     `tests/prg_mapping.rs` and row `V-1` of
//!     [`crate::golden_audit::ROM_VIEWPORT_ROWS`] use, where the two viewport
//!     windows turn out to be slots 6 and 7;
//!   * the forensic line's **physical 16 KiB block** number, `ph >> 14` on the
//!     same 256 KiB image (their workshop's inherited name). Their `ph$XXXXX`
//!     label is the byte offset itself, and their "bank 7" is block 7 = the byte
//!     range `$1C000..$1FFFF` = file-order slots **14 and 15** - the fixed pair.
//!
//! So "their bank 7" and "our bank 7" are `$1C000..$1FFFF` and `$0E000..$0FFFF`:
//! different bytes, different windows, no shared claim. The bridge is arithmetic,
//! `block = slot >> 1`, and the reason it is written down here is that this crate
//! was told about a "bank 7 main_frame_loop" and had to check whether it touched
//! row `V-1` before repeating it. It does not.
//!
//! Not a rule: no phase, no state, nothing in [`crate::Game::tick`]. This is
//! evidence plumbing, in the same family as [`crate::golden_audit`].

use serde_json::Value;
use std::path::{Path, PathBuf};

/// Byte count the physical PRG image must have (`head.prgPhysBytes`).
pub const PRG_PHYS_BYTES: usize = 262_144;

/// Where the physical PRG image lives. Overridable so a synthetic fixture can
/// stand in; the auditor refuses to run an audit while the override is set.
pub fn default_prg_image_path() -> PathBuf {
    if let Ok(p) = std::env::var("DD2_PRG_IMAGE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_source_domain_v1.jsonl")
}

/// The image, plus the identity the producer recorded for the ROM it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrgImage {
    /// `head.romMd5` — md5 of the whole `.nes`, not of the PRG slice.
    pub rom_md5: String,
    /// The physical PRG bytes, `PRG_PHYS_BYTES` long.
    pub bytes: Vec<u8>,
}

impl PrgImage {
    /// Read `N` bytes at a **physical** PRG offset. Panics on a short image:
    /// an image that is not the recorded size means the file is not the one the
    /// manifest pins, which is an auditor finding, not a value to work around.
    #[must_use]
    pub fn window<const N: usize>(&self, phys: u32) -> [u8; N] {
        let start = phys as usize;
        let end = start + N;
        assert!(
            end <= self.bytes.len(),
            "window phys${phys:05x}..${:05x} runs past the {}-byte image",
            end,
            self.bytes.len()
        );
        let mut out = [0u8; N];
        out.copy_from_slice(&self.bytes[start..end]);
        out
    }
}

/// Read the channel. Deliberately strict: a missing head, a second image line,
/// a wrong length or a non-hex run all panic rather than returning a partial
/// image, because a partial image would still satisfy a window read that does
/// not touch the broken part.
#[must_use]
pub fn read_prg_image<P: AsRef<Path>>(path: P) -> PrgImage {
    let path = path.as_ref();
    let shown = path.display().to_string();
    let open = |what: &str| -> ! { panic!("{shown}: {what}") };
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| open(&format!("cannot read: {e}")));
    let mut rom_md5: Option<String> = None;
    let mut image: Option<Vec<u8>> = None;
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}: bad json line: {e}", path.display()));
        match v["t"].as_str().unwrap_or_default() {
            "head" => {
                if rom_md5.is_some() {
                    open("a second head line");
                }
                rom_md5 = Some(v["romMd5"].as_str().unwrap_or_default().to_string());
                let claimed = v["prgPhysBytes"].as_u64().unwrap_or_default() as usize;
                assert_eq!(
                    claimed,
                    PRG_PHYS_BYTES,
                    "{}: head claims {claimed} PRG bytes, this crate reads {PRG_PHYS_BYTES}",
                    path.display()
                );
            }
            "prg" => {
                if image.is_some() {
                    open("a second prg line");
                }
                let claimed = v["bytes"].as_u64().unwrap_or_default() as usize;
                let Some(run) = v["hex"].as_str() else {
                    open("prg line without hex");
                };
                assert_eq!(
                    run.len() / 2,
                    PRG_PHYS_BYTES,
                    "{}: prg hex run is {} bytes, not {PRG_PHYS_BYTES}",
                    path.display(),
                    run.len() / 2
                );
                assert_eq!(
                    run.len() / 2,
                    claimed,
                    "{}: prg line's own count says {claimed} bytes",
                    path.display()
                );
                let mut bytes = Vec::with_capacity(PRG_PHYS_BYTES);
                for pair in run.as_bytes().chunks(2) {
                    let text = std::str::from_utf8(pair).unwrap_or_default();
                    let Ok(value) = u8::from_str_radix(text, 16) else {
                        open(&format!("bad hex byte {text:?}"));
                    };
                    bytes.push(value);
                }
                image = Some(bytes);
            }
            _ => {}
        }
    }
    let Some(rom_md5) = rom_md5 else {
        open("no head line");
    };
    let Some(bytes) = image else {
        open("no prg line");
    };
    PrgImage { rom_md5, bytes }
}
