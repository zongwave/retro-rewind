//! Machine-level law of the record loader `$B3D8..$B4D1` against the
//! `dd2-record-grid/v1` golden, plus a cross-product guard against the
//! independently produced `dd2-record-domain/v1` tape.
//!
//! **No `R-*` name appears in this file, and none should be added.** The loader
//! is machine-level filter-and-copy semantics: which caller reaches it, what the
//! eight record columns *mean*, and which entity a group number names are all
//! unevidenced (P5c6 §6, P5c7 §6), so nothing pinned here may be quoted as a
//! game rule, and nothing here reaches [`double_dragon_ii::Game::tick`].
//!
//! What *is* claimed, and only this:
//! * over all 16,384 `($00BF, $00C7)` pairs the reader resolves the two-level
//!   indirection to the same row pointer the machine read, wherever the
//!   committed ROM window makes that decidable at all — and the 3,328 points
//!   where it is not decidable are counted as the golden's declared blind spot,
//!   never as passes;
//! * over every decidable point plus all 209,920 stratified arithmetic points the
//!   model in [`double_dragon_ii::record`] reproduces the twelve destination
//!   cells, `$04`, and the return carry exactly;
//! * the destination cells really follow `X = $1C` (all eight values, entered
//!   the way real callers enter), including the `X = 7` address alias.
//!
//! Producer and contract: `workshop/tools/record_grid.js`,
//! `specs/gamediff/README.md` (dd2-record-grid/v1).

use double_dragon_ii::record::{alias_cell, CELLS, SENTINEL};
use double_dragon_ii::record_grid::{
    default_record_domain_path, default_record_grid_path, read_record_domain_raw, read_record_grid,
    Class, RecordGrid,
};

/// Golden-shape guard: if the file stops carrying the domain the contract
/// declares, every test below would quietly compare less than it claims to.
#[test]
fn grid_declares_the_domain_it_claims() {
    let g = read_record_grid(default_record_grid_path());
    assert_eq!(g.head.contract, "dd2-record-grid/v1");
    assert!(!g.head.sampled, "a sampled golden is not this domain");
    assert_eq!(
        g.head.gates_fail, 0,
        "producer gates: {:?}",
        g.head.gates_fail
    );
    assert_eq!(g.head.gates_pass, 19, "the producer ships 19 gates");
    assert!(
        g.head.instr_miss.is_empty(),
        "one instruction never executed"
    );
    assert_eq!(g.head.instr_starts, 136, "span decodes to 136 instructions");
    assert_eq!(g.a_points(), 16_384, "A layer sweeps 128 x 128 pairs");
    assert_eq!(g.head.cells, CELLS);
    assert_eq!(g.head.sentinel, SENTINEL);
    // Two index bytes, one X byte, one status byte, and the operand pairs.
    assert_eq!((g.head.idx_cells.bf, g.head.idx_cells.c7), (0xbf, 0xc7));
    assert_eq!(
        (g.head.idx_cells.slot_cell, g.head.idx_cells.slot_x),
        (0x1b, 0x1c)
    );
    assert_eq!(
        g.head.classes,
        g.counted_classes(),
        "the header's class tally must match what the rows actually carry"
    );
    assert_eq!(g.head.classes.unknown, 3_328, "declared blind spot moved");
    assert_eq!(g.points(), 226_664, "layer population moved");
    assert!(
        g.head.loader_note.contains("$B40C"),
        "the golden must keep saying the loader entry is artificial: {}",
        g.head.loader_note
    );
}

/// The two-level indirection, over its whole domain.
#[test]
fn two_level_indirection_matches_the_machine_over_every_pair() {
    let g = read_record_grid(default_record_grid_path());
    let (checked, bad) = g.address_law();
    assert!(bad.is_empty(), "address law divergences: {bad:?}");
    // 16,384 points minus the points whose *row pointer* cannot be read at all
    // from the committed window (that blind spot is declared, not scored).
    assert_eq!(checked, 16_384 - g.head.classes.unknown);
    assert_eq!(g.class_divergences(), Vec::<String>::new());
}

/// The load law over the addressing layer: shape is not recorded there, but the
/// twelve cells, `$04` and the carry are, for every decidable point.
#[test]
fn load_law_matches_the_machine_over_the_addressing_layer() {
    let g = read_record_grid(default_record_grid_path());
    let (checked, bad) = g.a_layer_divergences();
    assert_eq!(checked, g.head.classes.empty + g.head.classes.present);
    assert!(bad.is_empty(), "A-layer divergences: {bad:?}");
}

/// A null row pointer is not "loaded with zeros": the routine jumps to its
/// `sec/rts` without writing a single record cell.
#[test]
fn empty_records_leave_their_entry_state() {
    let g = read_record_grid(default_record_grid_path());
    assert!(g.head.classes.empty > 1000, "empty records need witnesses");
    assert_eq!(g.empty_record_divergences(), Vec::<String>::new());
}

/// The negate stage (both code legs) over all 2^16 addend pairs, and the four
/// 16-bit signed re-centring adds over addend x low byte.
#[test]
fn negation_and_relocation_match_over_their_full_products() {
    let g = read_record_grid(default_record_grid_path());
    let count = |layers: &[double_dragon_ii::record_grid::SweepLayer]| -> usize {
        layers.iter().map(|l| l.rows.len()).sum()
    };
    assert_eq!(count(&g.b), 65_536, "negate stage sweeps a x b");
    // C1 and C3 are the two full products; C2 is the high-byte sampler.
    let full: usize =
        g.c.iter()
            .filter(|l| l.kind != "C2")
            .map(|l| l.rows.len())
            .sum();
    assert_eq!(full, 2 * 65_536, "two relocation legs sweep v x low byte");
    assert_eq!(count(&g.c) - full, 2_048, "eight high-byte sweeps of 256");
    assert_eq!(g.sweep_shape_divergences(), Vec::<String>::new());
    for l in g.b.iter().chain(g.c.iter()) {
        let bad = l.divergences(g.head.row_ram);
        assert!(
            bad.is_empty(),
            "{} divergences: {} of {}",
            l.kind,
            bad.len(),
            l.rows.len()
        );
    }
}

/// The camera's high byte never disturbs the low byte: over all 256 high values
/// the low byte is constant and the high byte shifts by exactly that amount.
/// Read out of the golden's own rows, with no model involved.
#[test]
fn the_camera_high_byte_only_translates_the_result() {
    let g = read_record_grid(default_record_grid_path());
    let hi: Vec<&double_dragon_ii::record_grid::SweepLayer> =
        g.c.iter().filter(|l| l.kind == "C2").collect();
    assert_eq!(hi.len(), 8);
    for l in hi {
        assert_eq!(l.rows.len(), 256);
        let (lo0, hi0) = (l.rows[0].observed[0], l.rows[0].observed[1]);
        for r in &l.rows {
            assert_eq!(
                r.v1 as usize,
                r.observed[1].wrapping_sub(hi0) as usize,
                "{} v=({:02x},{:02x}) high byte did not shift by the sweep",
                l.tag,
                r.v0,
                r.v1
            );
            assert_eq!(
                r.observed[0], lo0,
                "{} v=({:02x},{:02x}) high byte disturbed the low byte",
                l.tag, r.v0, r.v1
            );
        }
    }
}

/// Destinations follow `X = $1C`, and the `X = 7` collision with the group-base
/// store is a real address alias rather than a modelling trick.
#[test]
fn destinations_follow_x_and_the_alias_is_real() {
    let g = read_record_grid(default_record_grid_path());
    assert_eq!(g.d.len(), 360, "24 picked pairs x 8 values of X");
    let xs: Vec<u8> = (0..8).collect();
    for x in xs {
        assert!(g.d.iter().any(|r| r.x == x), "X={x} has no witness");
    }
    assert!(g.m4_bit_pairs_hold(), "$04 left the documented bit pair");
    assert_eq!(g.d_divergences(), Vec::<String>::new());
    // The alias itself: $22 + 7 == $29, and the group-base store runs before any
    // load store, so an un-loaded cell 5 keeps the group base's low byte.
    assert_eq!(alias_cell(7), Some(5));
    assert_eq!(alias_cell(6), None);
    let witnesses: Vec<_> =
        g.d.iter()
            .filter(|r| {
                r.x == 7
                    && r.shape & double_dragon_ii::record::shape::FRONT == 0
                    && r.cls != Class::Outside.digit()
                    && r.post[5] == g.group_low(r.group)
                    && r.pre[5] != g.group_low(r.group)
            })
            .collect();
    assert_eq!(witnesses.len(), 14, "alias witnesses moved");
}

/// The two sentinel paths, the sliding window when the front half is skipped,
/// the eight straight-through columns, and the entry state that survives a
/// skipped half and is then re-centred anyway.
#[test]
fn sentinels_and_entry_state_match_the_machine() {
    let g = read_record_grid(default_record_grid_path());
    assert_eq!(
        g.e.len(),
        27,
        "three sentinel sweeps + 8 columns + 16 samples"
    );
    assert_eq!(g.e.iter().map(|l| l.rows.len()).sum::<usize>(), 3_072);
    assert_eq!(g.f.len(), 4, "four entry-state cells");
    assert_eq!(g.f.iter().map(|l| l.rows.len()).sum::<usize>(), 8_192);
    // A skipped half is only interesting if the golden actually contains one.
    let front_skipped = g.e.iter().filter(|l| l.tag == "e3-shift1").count();
    assert_eq!(front_skipped, 1, "the sliding-window sweep must be present");
    assert_eq!(g.sweep_shape_divergences(), Vec::<String>::new());
    for l in g.e.iter().chain(g.f.iter()) {
        let bad = l.divergences(g.head.row_ram);
        assert!(
            bad.is_empty(),
            "{} divergences: {} of {}",
            l.tag,
            bad.len(),
            l.rows.len()
        );
    }
}

/// Cross-product guard: this tape's ROM window must be byte-identical to the
/// window the independently produced P5c6 tape commits. Two files, one truth.
#[test]
fn raw_window_matches_the_independently_recorded_domain() {
    let g = read_record_grid(default_record_grid_path());
    let other = read_record_domain_raw(default_record_domain_path());
    assert_eq!(g.raw.lo, other.lo, "window base differs");
    assert_eq!(g.raw.bytes.len(), other.bytes.len(), "window size differs");
    assert_eq!(g.raw.bytes, other.bytes, "ROM window bytes differ");
    // And the window must be big enough that "outside" is a real claim.
    assert!(g.raw.bytes.len() > 2_000, "raw window shrank");
}

/// A guard against the cheapest way for a golden to look total: a layer that
/// says it swept everything but carries one row.
#[test]
fn every_layer_sweeps_more_than_it_needs_to_pass() {
    let g: RecordGrid = read_record_grid(default_record_grid_path());
    for l in
        g.b.iter()
            .chain(g.c.iter())
            .chain(g.e.iter())
            .chain(g.f.iter())
    {
        assert!(l.rows.len() > 1, "{} carries {} rows", l.tag, l.rows.len());
        let distinct: std::collections::BTreeSet<(u8, u8)> =
            l.rows.iter().map(|r| (r.v0, r.v1)).collect();
        assert_eq!(
            distinct.len(),
            l.rows.len(),
            "{} repeats a swept pair",
            l.tag
        );
    }
    // Rows must also differ in what the machine wrote, or the sweep proves
    // nothing about the swept value.
    for l in g.b.iter().chain(g.c.iter()) {
        let distinct_out: std::collections::BTreeSet<Vec<u8>> =
            l.rows.iter().map(|r| r.observed.clone()).collect();
        assert!(
            distinct_out.len() > l.rows.len() / 4,
            "{} writes the same bytes for {} rows",
            l.tag,
            l.rows.len()
        );
    }
}
