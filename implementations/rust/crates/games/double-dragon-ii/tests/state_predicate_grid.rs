//! Machine-level law of `$B394` against `dd2-state-predicate-grid/v1` and its
//! live sibling `dd2-state-predicate-live/v1`.
//!
//! No `R-*` name appears in this file, and none should be added: the six bytes
//! the routine reads have no evidenced meaning (which writer owns them, and what
//! any of them is, is the entity-identity question P5b38 left open), so what is
//! claimed here is only that [`double_dragon_ii::state_pred`] reproduces the
//! machine's verdict, its deciding comparison station and its instruction count
//! — per field over **all 256** values, and over 65,536 random points of the
//! 2^48 domain as a *sampled* conjunction. Nothing here may be quoted as a game
//! rule about which object pairs the game "wants" to compare.
//!
//! Producer and contract: `workshop/tools/state_predicate_grid.js`,
//! `specs/gamediff/README.md` (dd2-state-predicate-grid/v1).

use double_dragon_ii::state_pred::{Decider, SlotFields};
use double_dragon_ii::state_pred_grid::{
    default_state_pred_grid_path, default_state_pred_live_path, read_state_pred_grid,
    read_state_pred_live, StatePredGrid,
};

/// Golden-shape guard: the file must carry the domain and the sampling size the
/// contract declares, or every test below quietly compares less than it claims.
#[test]
fn grid_declares_the_domain_it_claims() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    assert_eq!(grid.head.contract, "dd2-state-predicate-grid/v1");
    assert_eq!(grid.head.routine, "$b394");
    assert_eq!(grid.head.routine_name, "object_state_predicate");
    assert_eq!(grid.head.rom_md5.len(), 32, "the ROM image is named");
    assert_eq!(grid.factors.len(), 6, "six factor tables");
    assert_eq!(grid.points.len(), 65_536, "sampled conjunction points");
    assert_eq!(grid.head.contexts, 8, "eight separability contexts");
    assert_eq!(
        grid.head.rands,
        grid.points.len(),
        "declared vs actual sample"
    );
    assert_eq!(grid.head.decider_field.len(), 10, "ten comparison stations");
    // The per-field reject counts are machine data; if a writer of the golden
    // ever changes the routine口径 these numbers move first.
    let rejects: Vec<usize> = grid.factors.iter().map(|f| f.reject_vals().len()).collect();
    assert_eq!(
        rejects,
        vec![128, 128, 134, 64, 2, 1],
        "per-field reject counts moved"
    );
    let passes: Vec<usize> = grid
        .factors
        .iter()
        .map(|f| (0..=255u8).filter(|&v| !f.reject[v as usize]).count())
        .collect();
    assert_eq!(passes, vec![128, 128, 122, 192, 254, 255]);
    // Every field can both pass and fail on its own: no field is a constant.
    for k in 0..StatePredGrid::FIELDS {
        assert!(
            rejects[k] > 0 && passes[k] > 0,
            "field {k} is not a factor at all"
        );
    }
}

/// The literals live in the machine's reject lists, not in this crate: read
/// them out and compare with what the disassembly says the comparisons are.
#[test]
fn machine_reject_sets_are_the_literals_in_the_disassembly() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    let f = |k: usize| grid.factors[k].reject_vals();
    assert_eq!(f(0), (0..=127u8).collect::<Vec<u8>>(), "$003c: bit 7 clear");
    assert_eq!(f(1), (128..=255u8).collect::<Vec<u8>>(), "$03f5: bit 7 set");
    assert_eq!(
        f(2),
        (0..=127u8)
            .chain([0xa7, 0xa8, 0xaa, 0xea, 0xeb, 0xec].into_iter())
            .collect::<Vec<u8>>(),
        "$0043: bit 7 clear, or A&$7F in {{$27,$28,$2A}} ∪ [$6A,$6C]"
    );
    let c0: Vec<u8> = (0..=255u8).filter(|v| v & 0xc0 == 0xc0).collect();
    assert_eq!(f(3), c0, "$004a: A&$C0 == $C0");
    assert_eq!(f(4), vec![0x7f, 0xff], "$00c7: A&$7F == $7F");
    assert_eq!(f(5), vec![0x1e], "$00bf: == $1E");
}

/// Six field-by-field sweeps, each across all 256 values: the model's verdict,
/// its deciding station and the ownership of that station must all be the
/// machine's. This is the total half of the proof.
#[test]
fn every_field_sweep_matches_the_model_point_by_point() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    let bad = grid.factor_divergences();
    assert!(
        bad.is_empty(),
        "factor tables disagree: {} cases, first: {:?}",
        bad.len(),
        bad.first()
    );
    // Independently: the model evaluated directly, value by value.
    for (k, factor) in grid.factors.iter().enumerate() {
        for val in 0..=255u8 {
            let fields = SlotFields::sweep(k, val);
            let machine = !factor.reject[val as usize];
            assert_eq!(fields.rejected(), !machine, "field {k} value {val:02x}");
        }
    }
}

/// The sampled half: over 65,536 random 48-bit points the conjunctive law
/// ("any field rejects → carry set") and the short-circuit order ("the station
/// that answered belongs to the first rejecting field") both hold.
#[test]
fn conjunction_and_order_hold_on_the_sampled_domain() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    let bad = grid.point_divergences();
    assert!(
        bad.is_empty(),
        "sampled points disagree: {} cases, first: {:?}",
        bad.len(),
        bad.first()
    );
    // Coverage, not judgement: every one of the six stages must actually be the
    // first to answer somewhere in the sample, or the test above proves less
    // than it looks to.
    let census = grid.first_reject_census();
    assert_eq!(
        census,
        [32_666, 16_466, 8_652, 1_954, 43, 23],
        "first-reject census moved"
    );
    assert!(census.iter().all(|&c| c > 0), "a stage was never first");
    assert_eq!(
        census.iter().sum::<usize>(),
        59_804,
        "rejected sample points"
    );
}

/// The order must be readable out of the golden alone: field `k`'s stations all
/// sit below field `k+1`'s in memory, and only the last field may share the
/// station an accepted point ends at.
#[test]
fn short_circuit_order_is_layered_and_matches_the_disassembly() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    assert_eq!(
        grid.layering_violations(),
        0,
        "stations not strictly layered"
    );
    let want: Vec<Vec<u16>> = vec![
        vec![0xb399],
        vec![0xb39e],
        vec![0xb3a3, 0xb3a9, 0xb3ad, 0xb3b1, 0xb3b9],
        vec![0xb3c2],
        vec![0xb3cb],
        vec![0xb3d2],
    ];
    assert_eq!(grid.stations_by_field(), want, "station sets moved");
    // The header's station→field map must agree with this crate's own notion,
    // so neither side gets to define the order alone.
    for (off, field) in &grid.head.decider_field {
        let d = Decider::from_offset(*off).unwrap_or_else(|| panic!("unknown station {off:02x}"));
        assert_eq!(d.field(), *field, "station $ {:04x} ownership", d.addr());
    }
    // The accepted point ends at the same station field 5 rejects at, so the
    // station alone never decides the answer — the carry does.
    assert_eq!(grid.head.pass_decider, 0x3e, "station $B3D2");
    assert_eq!(
        Decider::from_offset(grid.head.pass_decider).map(Decider::addr),
        Some(0xb3d2)
    );
    for f in &grid.factors {
        assert_eq!(f.accept_station(), grid.head.pass_decider);
    }
}

/// The golden carries two clocks. The second one (instruction count) must agree
/// with the static model published in the header, including the two extra steps
/// the long route through field 2 costs — with witnesses, so `+2` is not a rule
/// nothing ever exercised.
#[test]
fn step_channel_agrees_with_the_static_depth_model() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    assert_eq!(
        grid.depth_channel_mismatches(),
        0,
        "the two recorded channels disagree with the header model"
    );
    let w = grid.route_long_witnesses();
    assert!(w > 1_000, "long-route tail witnesses = {w}, +2 is untested");
    // And the two routes really are different depths on the accepting value.
    let base = grid
        .head
        .depth_short
        .iter()
        .find(|(o, _)| *o == grid.head.pass_decider)
        .map(|(_, d)| *d)
        .expect("pass station has a depth");
    assert_eq!(base, grid.head.pass_depth_short);
    assert_eq!(grid.head.route_long_add, 2);
    assert_eq!(
        SlotFields::accepting_context().decision(),
        double_dragon_ii::Decision::Accepted
    );
}

/// Polarity. The machine returns `C = 0` for accepted; the JS idiom header
/// comment says the reverse, and the golden sides with the machine. Pinned here
/// so nobody "fixes" the model by following the comment.
#[test]
fn accepted_is_carry_clear_not_the_idiom_header_comment() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    assert!(
        grid.head.polarity.contains("C=0 放行"),
        "golden polarity: {}",
        grid.head.polarity
    );
    let ctx = SlotFields::from_bytes(grid.head.pass_ctx.bytes());
    assert!(!ctx.rejected(), "the accepting context must be accepted");
    for (k, f) in grid.factors.iter().enumerate() {
        let rejected_by_machine = f.reject_vals()[0];
        assert!(
            SlotFields::sweep(k, rejected_by_machine).rejected(),
            "field {k}: the machine's reject value must read as rejected"
        );
    }
    // `rejected() == true` means the SEC exit; the golden's `1` digits are the
    // same fact, so a flipped polarity would fail everywhere at once.
    assert!(grid.head.polarity != "C=1 放行 / C=0 拦下");
}

/// Real calls, recorded on the authentic layer while playing four tapes: the
/// deduplicated set, its census, and the tables must all agree with the model.
#[test]
fn live_calls_match_the_tables_and_the_census() {
    let grid = read_state_pred_grid(default_state_pred_grid_path());
    let live = read_state_pred_live(default_state_pred_live_path());
    let bad = live.divergences(&grid);
    assert!(bad.is_empty(), "live band disagrees: {bad:?}");
    assert_eq!(
        live.records.len(),
        310,
        "distinct six-field vectors in play"
    );
    assert_eq!(live.tapes.len(), 4, "four tapes");
    assert_eq!(live.count_by_tape(), 101_334, "real calls");
    assert_eq!(live.rejected_by_tape(), 88_841, "of which rejected");
    assert_eq!(live.rom_md5, grid.head.rom_md5, "same ROM image");
    assert!(
        live.records.iter().filter(|r| r.rejected).count() > 1,
        "the live band must contain both verdicts"
    );
    assert!(live.records.iter().any(|r| !r.rejected));
}
