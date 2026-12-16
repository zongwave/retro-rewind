//! The **physical PRG image** channel, and the only way this crate looks a ROM
//! byte up without trusting a copy of it in a comment.
//!
//! The channel is `workshop/tapes/dd2_source_domain_v1.jsonl` (contract
//! `dd2-source-domain/v1`, recorded by the JS forensic line): one `t:"head"`
//! line with the ROM's md5 and byte count, one `t:"prg"` line carrying the
//! whole 256 KiB physical PRG image as one hex run, and one `t:"site"` line per
//! decoded instruction window. The bytes are the machine's own: the head's
//! `head.prgNote` *claims* the image is address-increasing and was never erased.
//! The claim is no longer taken on faith: it is checked against the file's own
//! decoded windows by `tests/prg_mapping.rs::the_recorded_decode_bytes_are_the_bytes_
//! the_image_holds`, whose control shows what a blind probe would have looked like.
//! Given that, a 16-byte ROM table can be read at its physical offset without any
//! bank arithmetic — a table in one 8K slot sits at the same physical offset
//! whenever the machine reaches it.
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
    /// `head.prgNote` — the producer's own sentence about how this image was
    /// captured, kept as *data*. The erasure question is answered by
    /// [`PrgImage::decode_mismatches`], not by this sentence; the field exists so
    /// no one mistakes the sentence for the witness.
    pub note: String,
    /// Every `t:"site"` window the producer decoded, with the bytes it recorded
    /// there. A second, differently-produced view of the same offsets: this file's
    /// image is a capture, the decode walked bytes the way a CPU fetch does, so the
    /// two agreeing is not one measurement agreeing with itself.
    pub sites: Vec<Site>,
}

/// One decoded instruction window (`t:"site"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    /// `ph` — the physical PRG offset the window was decoded at, an index into
    /// [`PrgImage::bytes`] and not a logical address.
    pub ph: usize,
    /// `bytes` — the instruction bytes as the decode recorded them.
    pub bytes: Vec<u8>,
    /// `mn` — the mnemonic recorded with them.
    pub mn: String,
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

    /// Recorded windows whose bytes are **not** what the image holds at `ph`,
    /// as `(phys, recorded, found)`.
    ///
    /// This is the check that separates a capture from an erased view of the same
    /// machine: the `enableCompiled({erase:true})` artifact replaces proven code
    /// ranges with `$ff`, so an erased image disagrees exactly where a window was
    /// decoded. Corroborated from the other side by P5b118 (forensic line).
    #[must_use]
    pub fn decode_mismatches(&self) -> Vec<(usize, String, String)> {
        self.sites
            .iter()
            .filter_map(|site| {
                let end = site.ph + site.bytes.len();
                if end > self.bytes.len() {
                    return Some((site.ph, hex_run(&site.bytes), String::new()));
                }
                let found = &self.bytes[site.ph..end];
                (found != &site.bytes[..]).then(|| (site.ph, hex_run(&site.bytes), hex_run(found)))
            })
            .collect()
    }

    /// Phys offsets of recorded windows whose **opcode byte is `$ff`** — the
    /// artifact's signature, which is what an erased range would have produced.
    #[must_use]
    pub fn recorded_ff_opcodes(&self) -> Vec<usize> {
        self.sites
            .iter()
            .filter(|site| site.bytes.first() == Some(&0xff))
            .map(|site| site.ph)
            .collect()
    }

    /// Count of `$ff` bytes anywhere in the image, pinned so the zero-mismatch
    /// claim above cannot be read as "this image contains no `$ff`". It does; it
    /// only holds none where a window was decoded.
    #[must_use]
    pub fn ff_bytes(&self) -> usize {
        self.bytes.iter().filter(|byte| **byte == 0xff).count()
    }
}

/// Lower-case hex, for mismatch reports only.
fn hex_run(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Hex run to bytes, `None` on odd length or a non-hex character.
fn bytes_from_hex(run: &str) -> Option<Vec<u8>> {
    if run.is_empty() || !run.len().is_multiple_of(2) {
        return None;
    }
    run.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect()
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
    let mut note: Option<String> = None;
    let mut image: Option<Vec<u8>> = None;
    let mut sites: Vec<Site> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{}: bad json line: {e}", path.display()));
        match v["t"].as_str().unwrap_or_default() {
            "head" => {
                if rom_md5.is_some() {
                    open("a second head line");
                }
                rom_md5 = Some(v["romMd5"].as_str().unwrap_or_default().to_string());
                if note.is_some() {
                    open("a head line twice over");
                }
                note = Some(v["prgNote"].as_str().unwrap_or_default().to_string());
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
            "site" => {
                let ph = v["ph"].as_u64().unwrap_or_default() as usize;
                let run = v["bytes"].as_str().unwrap_or_default();
                let Some(bytes) = bytes_from_hex(run) else {
                    open(&format!(
                        "site line at phys{ph:#07x} has no usable bytes {run:?}"
                    ));
                };
                if !v["mn"].is_string() {
                    open(&format!("site line at phys{ph:#07x} has no mnemonic"));
                }
                assert!(
                    ph + bytes.len() <= PRG_PHYS_BYTES,
                    "{}: site at phys {ph:#x} runs past the {PRG_PHYS_BYTES}-byte image",
                    path.display()
                );
                sites.push(Site {
                    ph,
                    bytes,
                    mn: v["mn"].as_str().unwrap_or_default().to_string(),
                });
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
    assert!(!sites.is_empty(), "{}: no site lines", path.display());
    PrgImage {
        rom_md5,
        bytes,
        note: note.unwrap_or_default(),
        sites,
    }
}
