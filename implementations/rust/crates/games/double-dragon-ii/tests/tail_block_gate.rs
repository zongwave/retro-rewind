//! P5c87: **the tail-jump block body**, read from ROM bytes on one side and counted from their
//! published per-event samples on the other.
//!
//! The forensic line closed this block dynamically in its P5b163 (path split, port prediction,
//! table-writer accounts) and its P5b164 (who writes the gate cell). This file asks the one
//! question a tape cannot answer — *what do the bytes make impossible* — and the answer changes
//! how three of their counters should be read:
//!
//!   1. [`the_block_body_writes_its_table_before_the_gate_and_fills_the_port_from_two_registers`]
//!      walks the 32 bytes and pins five facts, four of which are reasons their numbers mean what
//!      they say: the table write cannot be behind the gate; the port byte has **two** sources
//!      (`STY`, whole `Y`, below the split; `TYA`/`AND #$0F` above it); the `BEQ` on the lower
//!      side cannot fall through; and the early return is unreachable at `X >= 4` **by
//!      construction**.
//!   2. [`the_walk_names_which_fact_broke_when_a_byte_stops_supporting_it`] is the tooth: seven
//!      byte mutations, each reddening the one fact it contradicts. Without this leg the walk
//!      would be a decoder agreeing with itself.
//!   3. [`the_gate_cells_are_reachable_only_as_indexed_forms_and_the_reader_is_unique`] is a
//!      whole-image byte-pattern census: no absolute (non-indexed) access to `$0734..$0737`
//!      exists anywhere in the image, and exactly one instruction in the image reads `$0734,X` —
//!      this block's own gate.
//!   4. [`the_three_naming_conventions_for_the_gate_run_name_the_same_four_cells`] closes the
//!      naming question they raised in P5b164 §1: three base/index conventions, all transcribed,
//!      name one four-cell run — so "the `$0734` slot" and "`$0730` slot `X+4`" are two spellings
//!      of the same bytes, and no ROM fact chooses between them.
//!   5. [`their_port_prediction_was_exercised_on_the_upper_half_only`] counts their own samples:
//!      on the upper half 27 of 29 could have contradicted "port from `Y & $0F`" (their counter
//!      stayed at zero, so that half of the wording is a reading); on the lower half **no** sample
//!      can distinguish whole `Y` from `Y & $0F`, which is why that half rests on the bytes above
//!      and not on those three bands.
//!
//! Not a rule: nothing here is an input to [`double_dragon_ii::Game::tick`], no `R-MOVE-*` is
//! named, and `R-*` `satisfied_by` fields are untouched. The block's own name
//! (`player_cmd_dispatch`) stays theirs to adjudicate; this crate only says what its bytes do.
//! No tape is replayed here, so every dynamic number is a transcription and stays theirs.

use double_dragon_ii::golden_audit::{
    gate_cell_convention_findings, prg_byte_pattern_sites, tail_block_facts, tail_block_walk,
    their_port_law_findings, GATE_CELL_CONVENTIONS, TAIL_BLOCK_GATE_BASE, TAIL_BLOCK_LEN,
    TAIL_BLOCK_PHYS, TAIL_BLOCK_STEP_OFFSETS, THEIR_PORT_LAW_ROWS,
};
use double_dragon_ii::prgimage::{default_prg_image_path, read_prg_image, PrgImage};
use std::sync::OnceLock;

/// The 32 bytes, pinned as the identity of the span the idiom names `entryPhys 0x14832`. The
/// walk below runs against the image, never against this string: the pin exists so that the image
/// moving is a red test rather than a quietly different walk.
const BLOCK_BYTES_HEX: &str = "a50199ce07e004b00abd3407d0118cf107f00698290f8df107b9ce074cf00760";

/// Absolute, non-indexed three-byte forms: everything that could name a cell without an index
/// register ([`prg_byte_pattern_sites`]'s shape set for this leg).
const ABSOLUTE_SHAPES: [u8; 13] = [
    0x2C, // bit abs
    0x0E, 0x2E, 0x4E, 0x6E, // asl / rol / lsr / ror abs
    0x8C, 0x8D, 0x8E, // sty / sta / stx abs
    0xAC, 0xAD, 0xAE, // ldy / lda / ldx abs
    0xCE, 0xEE, // dec / inc abs
];

fn rom() -> &'static PrgImage {
    static R: OnceLock<PrgImage> = OnceLock::new();
    R.get_or_init(|| read_prg_image(default_prg_image_path()))
}

/// The image bytes for the walked span.
fn block_bytes() -> [u8; TAIL_BLOCK_LEN] {
    let found = rom().window::<TAIL_BLOCK_LEN>(TAIL_BLOCK_PHYS);
    let pinned: Vec<u8> = (0..BLOCK_BYTES_HEX.len() / 2)
        .map(|i| u8::from_str_radix(&BLOCK_BYTES_HEX[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    assert_eq!(
        found.as_slice(),
        pinned.as_slice(),
        "the 32 bytes at phys${TAIL_BLOCK_PHYS:05x} are not the block this file walks: {}",
        found.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    found
}

/// Which fact a finding names, `None` for a complaint about the walk itself.
fn fact_name(finding: &double_dragon_ii::golden_audit::TailBlockFinding) -> Option<&'static str> {
    match finding {
        double_dragon_ii::golden_audit::TailBlockFinding::FactHoldsDifferently { what, .. } => {
            Some(what)
        }
        _ => None,
    }
}

/// Apply one byte mutation to the span and require the complaints it should cause, with nothing
/// else. A mutation that reddens every fact is as useless as one that reddens none: the red has
/// to name its own trouble, which is the same rule their battery states for its own cells.
fn mutate(offset: usize, byte: u8, expect_walk: Option<&str>, expect_facts: Option<&[&str]>) {
    let mut bytes = block_bytes();
    bytes[offset] = byte;
    let (steps, walk) = tail_block_walk(&bytes);
    if let Some(kind) = expect_walk {
        assert!(
            walk.iter().any(|f| format!("{f:?}").starts_with(kind)),
            "mutating +{offset:#04x} to {byte:02x} should have tripped {kind}, got {walk:?}",
        );
    }
    let Some(expected) = expect_facts else {
        // The walk itself refused, so there is no complete step list to hold facts against.
        return;
    };
    let facts = tail_block_facts(&steps);
    let found: Vec<&str> = facts.iter().filter_map(fact_name).collect();
    for want in expected {
        assert!(
            found.contains(want),
            "mutating +{offset:#04x} to {byte:02x} should have tripped {want}, got {found:?}",
        );
    }
    for got in &found {
        assert!(
            expected.contains(got),
            "mutating +{offset:#04x} to {byte:02x} tripped {got}, which this byte does not \
             support: expected only {expected:?}",
        );
    }
}

#[test]
fn the_block_body_writes_its_table_before_the_gate_and_fills_the_port_from_two_registers() {
    let bytes = block_bytes();
    let (steps, walk) = tail_block_walk(&bytes);
    assert!(
        walk.is_empty(),
        "the walk did not stay inside the block: {walk:?}"
    );
    let offsets: Vec<usize> = steps.iter().map(|s| s.offset).collect();
    assert_eq!(
        offsets, TAIL_BLOCK_STEP_OFFSETS,
        "the block's instruction boundaries moved"
    );
    let facts = tail_block_facts(&steps);
    assert!(
        facts.is_empty(),
        "a fact this file pins about the block stopped holding: {facts:?}"
    );

    // The two claims the pinning above encodes, restated as offsets so a reader does not have to
    // re-run the walk to check the sentence they are quoting.
    let table_write = steps
        .iter()
        .find(|s| s.opcode == 0x99)
        .expect("pinned above: the table write");
    let compare = steps
        .iter()
        .find(|s| s.opcode == 0xE0)
        .expect("pinned above: the split's compare");
    let gate = steps
        .iter()
        .find(|s| s.opcode == 0xBD)
        .expect("pinned above: the gate read");
    assert!(
        table_write.offset < compare.offset && compare.offset < gate.offset,
        "write +{:#04x} / compare +{:#04x} / read +{:#04x}",
        table_write.offset,
        compare.offset,
        gate.offset
    );
    assert_eq!(
        gate.operand,
        Some(i32::from(TAIL_BLOCK_GATE_BASE)),
        "the gate read's base is the cell the naming question is about"
    );
    // The port byte is the only cell this span writes besides the table, and it is written twice
    // — once from Y, once from A — never on the same path.
    let port_writes: Vec<&str> = steps
        .iter()
        .filter(|s| s.operand == Some(0x07_F1))
        .map(|s| s.op.mnemonic)
        .collect();
    assert_eq!(
        port_writes,
        ["sty", "sta"],
        "the port byte's two sources are what their §2 wording rests on"
    );
    // Nothing in the span writes the APU port itself: the store bodies are the trampoline's, and
    // they live outside these 32 bytes.
    assert!(
        steps.iter().all(|s| s.operand.unwrap_or(0) < 0x40_00),
        "a store into the $4000 region would mean the port write is inside the span after all"
    );
}

#[test]
fn the_walk_names_which_fact_broke_when_a_byte_stops_supporting_it() {
    // +15: `and #$0F` -> `and #$1F`. Same walk, different mask: only the port-source fact moves.
    mutate(0x15, 0x1F, None, Some(&["port-source-split"]));
    // +0E: `sty $07F1` -> `sta $07F1`, the exact mis-read the bytes rule out. Two facts rest on
    // this one byte — which register fills the port, and whether the beq is provably taken — and
    // both have to move, no more.
    mutate(
        0x0E,
        0x8D,
        None,
        Some(&["port-source-split", "beq-always-taken-on-the-lower-side"]),
    );
    // +0D: `bne $11` -> `bne $12`, their battery's own R2 mutation: the branch now aims into the
    // middle of the `and`, so the walk refuses the boundary and the early-return claim moves with
    // it.
    mutate(
        0x0D,
        0x12,
        Some("BranchTargetNotABoundary"),
        Some(&["rts-reachable-only-below-the-split"]),
    );
    // +05: `cpx #$04` -> `lda $01`. The split loses its compare, so both the "write sits in front
    // of a slot gate" claim and the domination argument for the early return lose their premise.
    mutate(
        0x05,
        0xA5,
        None,
        Some(&[
            "table-write-precedes-gate",
            "rts-reachable-only-below-the-split",
        ]),
    );
    // +03: the table write's operand low byte, `$07CE` -> `$07CF`: no write to the pinned cell.
    mutate(0x03, 0xCF, None, Some(&["table-write-precedes-gate"]));
    // +1D: `jmp $07F0` -> `jmp $07F1`: the exit no longer leaves through the trampoline.
    mutate(
        0x1D,
        0xF1,
        None,
        Some(&["exit-reads-the-table-cell-then-jumps"]),
    );
    // +13: `tya` -> `$ea`, an opcode outside the table: the walk itself refuses.
    mutate(0x13, 0xEA, Some("UnknownOpcode"), None);
}

#[test]
fn the_gate_cells_are_reachable_only_as_indexed_forms_and_the_reader_is_unique() {
    let image = &rom().bytes;
    for cell in 0x07_34u16..=0x07_37u16 {
        let sites = prg_byte_pattern_sites(image, &ABSOLUTE_SHAPES, cell.to_le_bytes());
        assert!(
            sites.is_empty(),
            "cell {cell:#06x} has an absolute (non-indexed) shape at {sites:?}, so the \
             census-by-operand-base this file relies on would have found a direct access after all"
        );
    }
    // One instruction in the whole image reads `$0734,X`, and it is this block's gate read.
    let readers = prg_byte_pattern_sites(image, &[0xBD], TAIL_BLOCK_GATE_BASE.to_le_bytes());
    let expected = (TAIL_BLOCK_PHYS as usize) + 0x09;
    assert_eq!(
        readers,
        vec![expected],
        "the gate read at phys${expected:05x} was supposed to be the only lda $0734,x shape"
    );
    // The writer family they published sits on base `$0730`; the bases are pinned as literal
    // counts, and the four role stations named in their W1 table have to be among them.
    let writers_0730 = prg_byte_pattern_sites(image, &[0x9D], 0x07_30u16.to_le_bytes());
    assert_eq!(
        writers_0730.len(),
        13,
        "the `sta $0730,x` shape count moved: {writers_0730:?}"
    );
    for station in [0x14_161, 0x14_50a, 0x14_6d5, 0x14_71a] {
        assert!(
            writers_0730.contains(&station),
            "their W1 role station ph${station:05x} is not a `sta $0730,x` shape in the image"
        );
    }
    // The third convention's station is unique the same way the reader is.
    assert_eq!(
        prg_byte_pattern_sites(image, &[0x9D], 0x07_1Fu16.to_le_bytes()),
        vec![0x14_180],
        "`sta $071f,x` was supposed to appear exactly once"
    );
    // And of all these shapes, only the gate read is inside the walked span: the writers are the
    // block's neighbours, not its body.
    let inside = |site: usize| {
        site >= TAIL_BLOCK_PHYS as usize && site < (TAIL_BLOCK_PHYS as usize) + TAIL_BLOCK_LEN
    };
    assert!(
        writers_0730
            .iter()
            .copied()
            .filter(|s| inside(*s))
            .eq(readers
                .iter()
                .copied()
                .filter(|s| inside(*s))
                .filter(|s| *s != expected)),
        "a writer shape appeared inside the block body"
    );
}

#[test]
fn the_three_naming_conventions_for_the_gate_run_name_the_same_four_cells() {
    let findings = gate_cell_convention_findings();
    assert!(
        findings.is_empty(),
        "the gate run is no longer one run of four cells under three spellings: {findings:?}",
    );
    let mut seen: Vec<(u16, u8, u8)> = Vec::new();
    for row in &GATE_CELL_CONVENTIONS {
        for (base, low, high) in &seen {
            assert!(
                *base != row.base || row.index_high < *low || row.index_low > *high,
                "two conventions share a base and overlap in index, so they are one convention \
                 counted twice: {row:?} vs ({base:#06x}, {low:02x}..{high:02x})",
            );
        }
        seen.push((row.base, row.index_low, row.index_high));
    }
    // What the leg cannot say: the run's *length*. Nothing here distinguishes one eight-slot
    // array whose high half the block addresses as `$0734,x` from two four-slot arrays — the
    // addressing is all the image shows, and their P5b164 §5 leaves the semantics unadjudicated
    // for the same reason.
    let cells = GATE_CELL_CONVENTIONS[0].cells();
    assert_eq!(cells.len(), 4, "the run this leg names is four cells");
}

#[test]
fn their_port_prediction_was_exercised_on_the_upper_half_only() {
    let findings = their_port_law_findings();
    assert!(
        findings.is_empty(),
        "their published context samples no longer say what this file cites them for: {findings:?}"
    );
    let upper: usize = THEIR_PORT_LAW_ROWS.iter().map(|r| r.upper).sum();
    let distinguishing: usize = THEIR_PORT_LAW_ROWS
        .iter()
        .map(|r| r.upper_distinguishing)
        .sum();
    assert_eq!(
        (upper, distinguishing),
        (29, 27),
        "these are the counts the README quotes; if they moved, the sentence moved with them"
    );
    for row in &THEIR_PORT_LAW_ROWS {
        // The transcription rule this crate applies to every borrowed number: a count is worth
        // exactly its window and boot count.
        assert!(
            row.boots >= 1,
            "{}: a band with no boot recorded is not a window claim",
            row.band
        );
        assert!(
            row.samples > 0,
            "{}: an empty sample set would make their zero a tautology, not a reading",
            row.band
        );
    }
}
