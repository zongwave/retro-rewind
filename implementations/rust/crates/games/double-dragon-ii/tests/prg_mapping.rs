//! P5c54 — what the two committed cartridge viewports do and do not say about the
//! banks behind `$C000`/`$E000`.
//!
//! Nothing in this file is a rule and no `R-*` name belongs here. It measures one
//! thing about **this crate's input**: the `$8000..$FFFF` segments in `tapes/` are
//! listed with `flat(a) = a`, which pins a physical bank per window only if the
//! listing was made through the mapping the golden also records. For the lower half
//! it was, and for the upper half it was not — and the bytes, not a formula, are what
//! says so.
//!
//! The accident class is the forensic line's own (P5b109 §2/§3): their target
//! classifier computed `bank = (phys >> 14) & 3`, which wraps banks 8..15 into 0..3,
//! and their "independent" recomputation missed it because it had copied the same
//! expression. The lesson recorded there — restated by them as "for you too" — is that
//! two implementations agreeing on a **formula** is not independence: a bank number
//! has to be checked against bytes. That is why leg ④ below exists, and why the
//! numbers pinned here are match counts rather than asserted bank names.
//!
//! ## What is measured here (two products of one producer, so: consistency, not machine truth)
//! * `tapes/dd2_advtail_grid_v1.jsonl` and `tapes/dd2_rowhandler_grid_v1.jsonl` each
//!   ship `t:"raw"` `lo=8000 hi=10000` (32,768 bytes; the two runs are byte-identical),
//!   and both record `head.consts.pg0 = "4,5,14,15"`.
//! * `tapes/dd2_source_domain_v1.jsonl` ships the 262,144-byte physical PRG image for
//!   the same ROM (`head.romMd5` equal on all three files), addressed as 8 KiB banks.
//! * Comparing the two: windows 0/1 equal banks 4/5 at 8192/8192; windows 2/3 equal
//!   banks **6/7** at 8192/8192, while the banks the recorded mapping puts there
//!   (14/15) match only 110/8192 and 107/8192.
//!
//! The three statements are not equally weighted. The golden's recorded mapping and
//! the emulator that produced the reference machine agree with each other on banks
//! 14/15 for the two fixed windows (the ROM header declares `prg16 = 8`, so the MMC3
//! reset pair is the last 16 KiB = banks 14/15, and `newMachine()` overrides only the
//! two lower slots). The committed bytes are the odd one out, and they look exactly
//! like what the producer's emitter does: `for (a = $8000; a < $10000; a++) PRG[a]`,
//! walking the raw image instead of `pgOf(pg, a)`.
//!
//! Even so this crate does not repair the golden. What lands here is the consequence
//! it is entitled to enforce on itself: a reader that indexes the viewport flat stops
//! at `$BFFF` ([`double_dragon_ii::advtail::ROM_UPPER_REFUSAL`]), because past that
//! line it answers from a bank the machine never had, and the alternative — taking
//! banks 14/15 from the published image — would make this crate the author of a
//! golden's ROM content. The gap, the exit and the measurements are
//! [`double_dragon_ii::golden_audit::ROM_VIEWPORT_ROWS`] row `V-1`.
//!
//! ## What this file does not claim
//! * not that banks 6/7 belong at `$C000`/`$E000` — only that the committed bytes are
//!   the file-order ones, and that this crate has no authority to say which bytes
//!   belong there;
//! * not that no address above `$BFFF` is reachable: leg ⑤ shows the two flat readers
//!   refuse, and the refusal was measured closed over the committed goldens by turning
//!   it into a touch-logging probe and running every test binary that does not itself aim
//!   at the line (28 binaries, 621 passed, zero touches at `$C000`+). A future tape
//!   that moves a stream pointer or a wild row pointer above `$BFFF` will stop loudly;
//! * no bank arithmetic of ours is offered as a better answer than the golden's.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::panic;
use std::path::Path;

use double_dragon_ii::advtail::{Rom, ROM_UPPER_REFUSAL};
use double_dragon_ii::advtail_grid::{default_advtail_grid_path, read_advtail_grid};
use double_dragon_ii::golden_audit::{
    lifecycle_findings, LifecycleFinding, LifecycleRow, RowStatus, SourceFile, ROM_VIEWPORT_ROWS,
};
use double_dragon_ii::prgimage::{
    audit_logical_alias, default_prg_image_path, read_prg_image, AliasFinding, PrgImage, Site,
    GATE_ARM_TABLES_ALIAS_PHYS, GATE_ARM_TABLES_BANK8, GATE_ARM_TABLES_PHYS, PRG_PHYS_BYTES,
};
use double_dragon_ii::rowhandler_grid::{default_grid_path, read_grid};
use double_dragon_ii::rowinterp;
use double_dragon_ii::rowinterp_grid::{default_rowinterp_grid_path, read_rowinterp_grid};

/// One PRG bank.
const BANK: usize = 0x2000;

/// `head.romMd5`, the identity all three files record for the ROM they came from.
const ROM_MD5: &str = "b83eaf48d6047101ad604c830ba44e3a";

/// The mapping both viewports claim for their four windows (`head.consts.pg0`).
const CLAIMED_PG: [u8; 4] = [4, 5, 14, 15];

/// The bank the committed bytes in each window actually are, per window index.
/// This is a *measurement of the file*, not a statement about the machine.
const MEASURED_BANK: [usize; 4] = [4, 5, 6, 7];

/// Per window, `(window logical address, bank, byte-match count against it)`.
/// The first four are the file-order identification; the last two are what the
/// claimed mapping would have to be for the listing to be a mapped view.
const MATCHES: [(u16, usize, usize); 6] = [
    (0x8000, 4, 8192),
    (0xa000, 5, 8192),
    (0xc000, 6, 8192),
    (0xe000, 7, 8192),
    (0xc000, 14, 110),
    (0xe000, 15, 107),
];

/// What the truncated bank expression reports for windows 0..3, measured on these
/// bytes. Pinned so the positive control cannot drift into a tautology.
const WRAPPED_COUNTS: [usize; 4] = [71, 170, 202, 125];

/// Segments this crate reads that stop below the refusal line, so the refusal cannot
/// be what makes them agree. `(file, lo, hi)`.
const SPANS_BELOW_REFUSAL: [(&str, u32, u32); 3] = [
    ("dd2_hitgate_grid_v1.jsonl", 0xa000, 0xc000),
    ("dd2_record_grid_v1.jsonl", 0xb4d2, 0xc000),
    ("dd2_postgate_grid_v1.jsonl", 0xad70, 0xae21),
];

const SNAPSHOT: &[SourceFile] = &[
    ("advtail", include_str!("../src/advtail.rs")),
    ("rowinterp", include_str!("../src/rowinterp.rs")),
    ("rowhandler", include_str!("../src/rowhandler.rs")),
];
const LIB_SOURCE: &str = include_str!("../src/lib.rs");

fn tape(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes")
        .join(name)
}

/// Where the published physical image holds bank `b`.
fn bank_bytes(image: &[u8], b: usize) -> &[u8] {
    &image[b * BANK..(b + 1) * BANK]
}

/// Bytes two equal-length runs agree on. The only witness used here: a bank number
/// is worth exactly as much as the count it predicts.
fn agrees(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x == y).count()
}

/// A bank number that lost everything above a 2-bit field, kept only as the thing
/// leg ④ shows to be detectable.
fn wrapped_bank(bank: usize) -> usize {
    bank & 3
}

/// Run `f` with panics silenced, reporting whether it panicked. Used to witness a
/// refusal without the panic message drowning the test output.
fn panics<R>(f: impl FnOnce() -> R + panic::UnwindSafe) -> bool {
    let prior = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let caught = panic::catch_unwind(f);
    panic::set_hook(prior);
    caught.is_err()
}

/// The two viewport segments, loaded once through the crate's own readers.
fn viewports() -> (Vec<u8>, Vec<u8>) {
    let a = read_advtail_grid(default_advtail_grid_path()).raw;
    let b = read_grid(default_grid_path()).raw;
    (a.bytes, b.bytes)
}

/// The `lo`/`hi` of a golden's `t:"raw"` line, accepting the three spellings the
/// goldens use (`"a000"`, `"$b4d2"`, `"ph$0ad70"`).
fn raw_span(path: &Path) -> (u32, u32) {
    let text = std::fs::read_to_string(path).expect("golden");
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v["t"].as_str() != Some("raw") {
            continue;
        };
        let parse = |t: &str| -> u32 {
            let t = t.trim();
            let t = t.strip_prefix("ph$").or(t.strip_prefix('$')).unwrap_or(t);
            u32::from_str_radix(t, 16)
                .unwrap_or_else(|e| panic!("{}: bad lo/hi {t}: {e}", path.display()))
        };
        let lo = v["lo"].as_str().unwrap_or_default();
        let hi = v["hi"].as_str().unwrap_or_default();
        return (parse(lo), parse(hi));
    }
    panic!("{}: no raw segment", path.display());
}

// ---------------------------------------------------------------------------
// ① The two viewports, and the mapping each one claims
// ---------------------------------------------------------------------------

#[test]
fn both_viewports_are_the_same_bytes_under_the_same_claimed_mapping() {
    let (a, b) = viewports();
    assert_eq!(a.len(), 2 * BANK * 2, "the viewport is $8000..$FFFF");
    assert_eq!(a, b, "the two goldens ship the same viewport bytes");
    let adv = read_advtail_grid(default_advtail_grid_path());
    let row = read_grid(default_grid_path());
    assert_eq!(adv.rom_md5, ROM_MD5, "advtail golden's ROM");
    assert_eq!(row.rom_md5, ROM_MD5, "rowhandler golden's ROM");
    assert_eq!(adv.consts.pg, CLAIMED_PG, "advtail head.consts.pg0");
    assert_eq!(row.consts.pg, CLAIMED_PG, "rowhandler head.consts.pg0");
}

// ---------------------------------------------------------------------------
// ②/③ Where the listing is a mapped view, and where it is a file slice
// ---------------------------------------------------------------------------

#[test]
fn every_window_of_both_viewports_matches_the_pinned_bank_counts() {
    let (a, b) = viewports();
    let image = read_prg_image(default_prg_image_path());
    assert_eq!(
        image.rom_md5, ROM_MD5,
        "the image and the viewport claim one ROM"
    );
    assert_eq!(
        image.bytes.len(),
        32 * BANK,
        "the published image is 32 banks of 8 KiB"
    );
    // The reference machine slices `prg16 * 2` slots out of that file
    // (`dd2-bundle.js:1689-1691`) and this ROM's header declares `prg16 = 8`, so its own
    // bank space is 0..15 and banks 16..31 exist in the file and in no window. That is
    // why the emulator's reset pair for the two fixed windows is 14/15 (`:838`), which
    // is the mapping the goldens record and the reason the committed upper half is the
    // statement that does not fit.
    assert_eq!((MEASURED_BANK[2], MEASURED_BANK[3]), (6, 7));
    for (addr, bank, want) in MATCHES {
        let win = usize::from(addr - 0x8000) / BANK;
        let seg = &a[win * BANK..(win + 1) * BANK];
        let got = agrees(seg, bank_bytes(&image.bytes, bank));
        assert_eq!(got, want, "viewport ${addr:04x} vs bank {bank} (golden 1)");
        let seg2 = &b[win * BANK..(win + 1) * BANK];
        assert_eq!(
            agrees(seg2, bank_bytes(&image.bytes, bank)),
            want,
            "${addr:04x} bank {bank} (golden 2)"
        );
    }
    // The identification is not a coin flip: for each window the pinned bank is the
    // only one that agrees with more than half the window, so "file order" is not
    // being read into the data.
    for win in 0..4 {
        let seg = &a[win * BANK..(win + 1) * BANK];
        let hits: Vec<usize> = (0..16)
            .filter(|bank| agrees(seg, bank_bytes(&image.bytes, *bank)) > BANK / 2)
            .collect();
        assert_eq!(
            hits,
            vec![MEASURED_BANK[win]],
            "window {win}'s bank must be unique"
        );
    }
}

#[test]
fn the_listing_is_mapped_only_below_c000() {
    let (a, _) = viewports();
    let image = read_prg_image(default_prg_image_path());
    for (win, claimed) in CLAIMED_PG.iter().enumerate() {
        let addr = 0x8000 + win * BANK;
        let seg = &a[win * BANK..(win + 1) * BANK];
        let got = agrees(seg, bank_bytes(&image.bytes, usize::from(*claimed)));
        if addr < usize::from(ROM_UPPER_REFUSAL) {
            assert_eq!(
                got, BANK,
                "window ${addr:04x} is the claimed bank {claimed} whole"
            );
        } else {
            assert!(
                got < 200,
                "window ${addr:04x} is not the claimed bank {claimed} ({got}/{BANK})"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// ④ Positive control: the accident class this register is about is detectable
// ---------------------------------------------------------------------------

/// A bank number truncated into a narrower field is not caught by comparing it with
/// another bank number — it is caught the moment it has to predict a byte. Mutating
/// the classifier's bank expression in the forensic line left **both** of their
/// implementations green for exactly this reason: the second had copied the first's
/// expression, so the recomputation was independent in code and identical in
/// arithmetic (P5b109 §3, where the missing tooth was only restored by injecting the
/// old expression and demanding it reproduce the old table). This leg is that shape,
/// and the four numbers it expects are the counts the truncated expression really
/// produces on these bytes: 71 / 170 / 202 / 125 where the truth is 8192 each.
#[test]
fn a_wrapped_bank_index_moves_every_number_pinned_above() {
    let (a, _) = viewports();
    let image = read_prg_image(default_prg_image_path());
    for (addr, bank, want) in MATCHES {
        let win = usize::from(addr - 0x8000) / BANK;
        let seg = &a[win * BANK..(win + 1) * BANK];
        let wrapped = wrapped_bank(bank);
        let got = agrees(seg, bank_bytes(&image.bytes, wrapped));
        assert_ne!(
            got, want,
            "bank {bank} selected as {wrapped} happened to predict the same count at ${addr:04x}: \
             this leg has stopped being able to see the truncation"
        );
        if bank == MEASURED_BANK[win] {
            assert_eq!(
                got, WRAPPED_COUNTS[win],
                "window {win}: the truncated classifier's own number, pinned"
            );
        }
    }
    // What makes this bug class survive a reviewer: the first four banks are fixed
    // points, so every row of a classifier that happens to land in `$8000..$BFFF`
    // (which is where these goldens' code lives) stays correct while the rest is not.
    assert_eq!(
        (0..4).map(wrapped_bank).collect::<Vec<_>>(),
        vec![0, 1, 2, 3],
        "banks 0..3 are the truncation's fixed points"
    );
    assert_eq!(
        [4, 5, 6, 7, 14, 15].map(wrapped_bank).to_vec(),
        vec![0, 1, 2, 3, 2, 3],
        "the banks these windows actually are / claim to be, truncated"
    );
}

// ---------------------------------------------------------------------------
// ⑤ The refusal, witnessed from both sides
// ---------------------------------------------------------------------------

#[test]
fn the_flat_viewport_reader_refuses_the_upper_half() {
    let (a, _) = viewports();
    let rom = Rom::new(a);
    let empty: BTreeMap<u16, u8> = BTreeMap::new();
    let last_ok = ROM_UPPER_REFUSAL - 1;
    assert!(
        !panics(panic::AssertUnwindSafe(|| rom.read(last_ok, &empty))),
        "the byte below the refusal line must still be readable"
    );
    assert!(
        panics(panic::AssertUnwindSafe(
            || rom.read(ROM_UPPER_REFUSAL, &empty)
        )),
        "a read at the refusal line must stop rather than return a file-order byte"
    );
    // The overlay is consulted first, so a planted table entry is unaffected by the
    // refusal: that is what keeps the `H-OVL` layer working.
    let mut ov = BTreeMap::new();
    ov.insert(ROM_UPPER_REFUSAL, 0x60);
    assert_eq!(rom.read(ROM_UPPER_REFUSAL, &ov), 0x60);
}

#[test]
fn the_rowinterp_viewport_reader_refuses_the_upper_half() {
    let grid = read_rowinterp_grid(default_rowinterp_grid_path());
    let ctx = grid.ctx(&grid.layers[0], 0);
    let mem = rowinterp::plant(&ctx, grid.viewport());
    let addr = ROM_UPPER_REFUSAL;
    assert!(
        !panics(panic::AssertUnwindSafe(|| mem.rd_rom(0xbb31))),
        "$BB31 is the far end of the row-pointer table this channel reads"
    );
    assert!(
        panics(panic::AssertUnwindSafe(|| mem.rd_rom(addr))),
        "a wild row pointer above $BFFF must stop rather than read file order"
    );
    // The two overlay regions the channel restores are both inside $8000..$BFFF, so
    // the refusal cannot be what makes them work.
    assert!(rowinterp::PTAB + (rowinterp::OVERLAY_N as u16) < ROM_UPPER_REFUSAL);
    assert!(rowinterp::TBL + (rowinterp::OVERLAY_N as u16) < ROM_UPPER_REFUSAL);
}

#[test]
fn no_other_committed_segment_reaches_the_refusal_line() {
    for (name, lo, hi) in SPANS_BELOW_REFUSAL {
        let (got_lo, got_hi) = raw_span(&tape(name));
        assert_eq!((got_lo, got_hi), (lo, hi), "{name}: raw span moved");
        assert!(
            got_hi <= u32::from(ROM_UPPER_REFUSAL),
            "{name}: ${got_lo:x}..${got_hi:x} now reaches the upper half, so its flat \
             indexing stopped being safe by range"
        );
    }
    // The three segments that do span above $BFFF are the three this file pins; if a
    // fourth golden starts shipping an upper half, this leg is where it gets noticed.
    let (a, _) = viewports();
    assert_eq!(a.len(), 0x8000);
    for name in [
        "dd2_advtail_grid_v1.jsonl",
        "dd2_rowhandler_grid_v1.jsonl",
        "dd2_rowinterp_grid_v1.jsonl",
    ] {
        let (lo, hi) = raw_span(&tape(name));
        assert_eq!((lo, hi), (0x8000, 0x1_0000), "{name}: spanning golden");
    }
}

// ---------------------------------------------------------------------------
// The register
// ---------------------------------------------------------------------------

fn lifecycle(rows: &[LifecycleRow]) -> Vec<LifecycleFinding> {
    lifecycle_findings(rows, SNAPSHOT, LIB_SOURCE)
}

#[test]
fn the_viewport_register_is_pinned_by_id_and_silent() {
    let ids: Vec<&str> = ROM_VIEWPORT_ROWS.iter().map(|row| row.id).collect();
    assert_eq!(
        ids,
        vec!["V-1"],
        "the viewport register's rows, pinned by id: the open gap may not be dropped"
    );
    assert_eq!(lifecycle(ROM_VIEWPORT_ROWS), Vec::new());
    for row in ROM_VIEWPORT_ROWS {
        assert!(
            matches!(row.status, RowStatus::Unmodelled { .. }),
            "{}: this gap is not modelled, and may not be closed by editing a status",
            row.id
        );
    }
}

/// The register's rows are checked against the crate's own sources, so a row that
/// starts claiming an implementation that is not there reddens.
#[test]
fn a_viewport_row_claiming_an_item_that_is_not_there_fires() {
    let rows = [LifecycleRow {
        id: "V-x",
        behaviour: "a reading attributed to an item this crate does not have",
        band: "no band",
        citation: "P5b109 §2",
        status: RowStatus::Modelled {
            by: "advtail::NotAViewportItem",
        },
    }];
    assert_eq!(
        lifecycle(&rows),
        vec![LifecycleFinding::ModelledSymbolAbsent {
            id: "V-x",
            symbol: "advtail::NotAViewportItem",
        }]
    );
}

/// The refusal is a named constant, so the battery can move it and this leg proves
/// the move is visible: with the line pushed above the viewport, the refusal stops
/// happening and the leg above goes red.
#[test]
fn the_refusal_line_is_where_the_register_says_it_is() {
    assert_eq!(ROM_UPPER_REFUSAL, 0xc000, "the refusal line, pinned");
}

// ---------------------------------------------------------------------------
// ⑦ A capture cannot certify its own provenance
// ---------------------------------------------------------------------------

/// How this image was captured used to be a *sentence*: the head's `prgNote` says
/// the run was never erased, and this crate's doc repeated it. A sentence is not a
/// witness, and the failure mode is specific — `enableCompiled(...,{erase:true})`
/// replaces proven code ranges with `$ff`, and the forensic line measured the
/// damage as 60 of 756 probed cells disagreeing with the CPU's own read, every one
/// of them inside such a range (P5b118, `1ff9bef`).
///
/// So the claim is checked against the second view the same file ships: each
/// `t:"site"` line records a window the producer *decoded*, with the bytes it read
/// at that physical offset. A capture and a decode walk bytes differently; if they
/// agree at every recorded window, the image is not an erased view of the machine.
#[test]
fn the_recorded_decode_bytes_are_the_bytes_the_image_holds() {
    let image = read_prg_image(default_prg_image_path());

    // Every recorded window matches the image at its own offset, out of every
    // recorded window. This is the whole claim.
    assert_eq!(image.sites.len(), 739, "the producer's window count moved");
    assert_eq!(
        image.decode_mismatches(),
        Vec::<(usize, String, String)>::new(),
        "a decoded window does not match the bytes this crate's replays fetch"
    );

    // The artifact's signature, asked about directly rather than inferred.
    assert_eq!(
        image.recorded_ff_opcodes(),
        Vec::<usize>::new(),
        "an opcode byte reads $ff where a window was decoded: this image is an erased view"
    );

    // Non-vacuity. The image is full of $ff — that is what unused PRG looks like —
    // so "no mismatch" is only meaningful because it is asked at decoded offsets.
    assert_eq!(
        image.ff_bytes(),
        13_164,
        "the image's $ff population changed, so the claim above needs re-reading"
    );

    // Scope of the witness: 739 store/RMW windows, not "all code". Quoting this leg
    // as coverage of the whole cartridge would over-read it.
    let families: BTreeSet<&str> = image.sites.iter().map(|s| s.mn.as_str()).collect();
    assert_eq!(
        families,
        ["asl", "dec", "inc", "lsr", "rol", "ror", "sta", "stx", "sty"]
            .into_iter()
            .collect::<BTreeSet<&str>>(),
        "the decoded family changed"
    );

    // The sentence stays, but as data with a name, not as the reason.
    assert!(
        image.note.contains("erase"),
        "head.prgNote stopped saying what the capture claims: {:?}",
        image.note
    );
}

/// The leg above can only report what the file holds, and this file holds no
/// artifact — so on its own it cannot tell "the image is clean" from "the probe is
/// blind". This control builds both machines on purpose, which is also the only way
/// to show the `$ff` question is being asked at all.
#[test]
fn the_probe_reports_the_erasure_it_claims_to_detect() {
    let mut clean = vec![0x00u8; PRG_PHYS_BYTES];
    for (offset, byte) in [(0x100usize, 0x9cu8), (0x101, 0xbf), (0x200, 0x6c)] {
        clean[offset] = byte;
    }
    let code = vec![
        Site {
            ph: 0x100,
            bytes: vec![0x9c, 0xbf],
            mn: "stx".to_string(),
        },
        Site {
            ph: 0x200,
            bytes: vec![0x6c],
            mn: "jmp".to_string(),
        },
    ];
    let image = |bytes: Vec<u8>, sites: Vec<Site>| PrgImage {
        rom_md5: "fixture".to_string(),
        bytes,
        note: "fixture".to_string(),
        sites,
    };

    // A clean image, decoded honestly: nothing to report.
    let good = image(clean.clone(), code.clone());
    assert!(good.decode_mismatches().is_empty());
    assert!(good.recorded_ff_opcodes().is_empty());

    // The same offsets seen through an erased capture: the decode still remembers
    // `9c bf`, the image now answers `ff ff`.
    let mut erased = clean.clone();
    erased[0x100] = 0xff;
    erased[0x101] = 0xff;
    let bad = image(erased.clone(), code.clone());
    assert_eq!(
        bad.decode_mismatches(),
        vec![(0x100, "9cbf".to_string(), "ffff".to_string())],
        "the probe missed the erasure it exists to find"
    );

    // The limit of the probe, drawn on purpose. Had the *decode* walked the erased
    // view too, it would have recorded `ff ff` as well and the two views would
    // agree while both were wrong. `$ff` sitting where a window was decoded is what
    // answers that, and it is why the real leg asks both questions, not one.
    let both_erased = image(
        erased,
        vec![Site {
            ph: 0x100,
            bytes: vec![0xff, 0xff],
            mn: "stx".to_string(),
        }],
    );
    assert!(
        both_erased.decode_mismatches().is_empty(),
        "agreement alone was supposed to be enough, and it is not"
    );
    assert_eq!(
        both_erased.recorded_ff_opcodes(),
        vec![0x100],
        "the self-agreeing pair went unreported"
    );
    assert_eq!(both_erased.ff_bytes(), 2, "the $ff census is not counting");
}

// ---------------------------------------------------------------------------
// P5c69: one logical name, two windows, eight bytes
// ---------------------------------------------------------------------------

/// `mode_gate_8507` reads its arm tables through the logical name `$8558`. That
/// name reaches two different sets of bytes depending on which 16 KiB block the
/// `$8000` window is mapped to at the moment of the read, so "look the bytes up by
/// name" is not a slightly worse way to do it - it is a way that returns the wrong
/// eight bytes without noticing. This leg asserts the difference exists rather
/// than trusting prose about coordinate systems, and pins the arm tables
/// themselves so a ROM moving is a red test and not a silent behaviour change.
#[test]
fn one_logical_name_reaches_two_different_sets_of_arm_bytes() {
    let image = read_prg_image(default_prg_image_path());

    // The gate's arm tables, at the offset the machine actually fetches them from.
    assert_eq!(
        image.window::<8>(GATE_ARM_TABLES_PHYS),
        GATE_ARM_TABLES_BANK8,
        "the arm tables moved, so every rule that restates them is quoting another ROM"
    );

    // The other window for the same name: some other routine's bytes, and not
    // remotely table-shaped once you know what the gate does with them.
    assert_eq!(
        image.window::<8>(GATE_ARM_TABLES_ALIAS_PHYS),
        [0xa8, 0xb9, 0x99, 0x85, 0x85, 0x29, 0xb5, 0x63],
        "the alias window changed"
    );

    // The claim, as an empty list of findings.
    assert_eq!(
        audit_logical_alias(&image),
        Vec::<AliasFinding>::new(),
        "the alias witness no longer holds, so re-read every sentence keyed by phys"
    );
}

/// The leg above is only worth what its mutations are worth, and this one needs
/// two: a ROM whose arm table moved, and - the interesting failure - a ROM where
/// the two windows quietly became the same bytes, which would make every
/// logical-name mixup undetectable by construction. The clean copy in the middle is
/// what stops either mutation from passing for "the audit always fires".
#[test]
fn the_alias_audit_fires_on_both_kinds_of_image_move() {
    let clean = read_prg_image(default_prg_image_path());
    assert!(
        audit_logical_alias(&clean).is_empty(),
        "fixture is not clean"
    );

    // Move one byte of the arm table. The pinned constants elsewhere in this crate
    // restate those bytes, so this is the shape of "the ROM moved".
    let mut drifted = clean.clone();
    drifted.bytes[GATE_ARM_TABLES_PHYS as usize] ^= 0x01;
    let found = [0x06, 0x06, 0x07, 0x0e, 0x0f, 0x0f, 0x0d, 0x14];
    assert_eq!(
        audit_logical_alias(&drifted),
        vec![AliasFinding::GateArmsDrifted { found }],
        "a one-byte arm-table move went unreported"
    );

    // Make the two windows identical without touching the arm table. Nothing the
    // crate pins is wrong any more, and yet the instrument that catches a
    // logical-name read is now blind - which is the finding.
    let mut merged = clean.clone();
    let arms = clean.window::<8>(GATE_ARM_TABLES_PHYS);
    merged.bytes[GATE_ARM_TABLES_ALIAS_PHYS as usize..][..8].copy_from_slice(&arms);
    assert_eq!(
        audit_logical_alias(&merged),
        vec![AliasFinding::WindowsAgree {
            phys_a: GATE_ARM_TABLES_PHYS,
            phys_b: GATE_ARM_TABLES_ALIAS_PHYS,
        }],
        "the disarmed alias went unreported"
    );
    assert!(
        !audit_logical_alias(&merged)
            .iter()
            .any(|f| matches!(f, AliasFinding::GateArmsDrifted { .. })),
        "the second mutation was caught by the wrong leg, so the two are not separable"
    );

    // Copying bytes without changing any of them is the control: it must stay
    // silent, or "fires" here would just mean "runs".
    let copied = {
        let mut img = clean.clone();
        let other: [u8; 8] = clean.window(GATE_ARM_TABLES_ALIAS_PHYS);
        img.bytes[GATE_ARM_TABLES_ALIAS_PHYS as usize..][..8].copy_from_slice(&other);
        img
    };
    assert!(
        audit_logical_alias(&copied).is_empty(),
        "a no-op copy was reported, so the audit does not measure anything"
    );
}
