//! Rule **R-LOAD-1** against the machine's own recordings: the polar angle a slot
//! loads is `$81EC[$8705[byte & $0F]]`, reached in two steps, with no inverse and
//! no arithmetic reading.
//!
//! ## Why the angle's *carrier* is not what is asserted here
//!
//! The same channel also carries the angle's twin of `R-DIST-1` — "the angle a
//! kernel call reads is the byte its cell's last write left behind" — and this
//! file recomputes that too ([`double_dragon_ii::angletable::value_leg_report`],
//! leg 8 below). It is **not** landed as a rule, and the reason is on purpose:
//! the distance carrier lives on `tapes/trace_play1_v6.jsonl`, and there is no
//! angle write channel on that band. Landing a theta cell now would produce two
//! carriers that never meet on one timeline, and the only joint statement worth
//! making about them — how `(theta, d)` pair up — would still be undecidable.
//! Register row `N-3` of [`double_dragon_ii::golden_audit::ANGLE_LAW_ROWS`] keeps
//! that open, with the read that closes it named.
//!
//! ## Three witnesses, none of which stands in for another
//!
//! * the **ROM** leg (test 1): the two tables as 32 bytes read out of the physical
//!   PRG image this repository carries. It is the only witness for angle entries
//!   9..=15 and nibble entries 3, 7, 11..=15, because no recorded load uses them;
//! * the **band** legs (tests 2-11): 4,419 recorded loads and 21,608 kernel
//!   entries across three bands, recomputed from the channel rows by code in this
//!   crate. They are the only witness that the machine actually behaves this way;
//! * the **shape** leg, in `tests/golden_audit.rs`: one home for the tables, no
//!   inverse anywhere, no clock in the home. It proves nothing about the bytes.
//!
//! ## What this file does not prove
//!
//! * **when** a load runs, for which slot, or behind which gate. In-band the load
//!   station ran for slot 0 only (two bands) and slots 0 and 1 (the 2p band) from
//!   one physical entry window; that is a band property, and the forensic line's
//!   own note that the station's gates cover only two of its three call sites is
//!   the reason no gate appears anywhere here. `R-MOVE-2`/`R-MOVE-3` stay unnamed,
//!   and nothing in this file reaches [`double_dragon_ii::Game::tick`];
//! * where the direction nibble comes from, or that the byte it is masked out of
//!   is refreshed on every frame (P5b85 measures it on some frames only);
//! * what any angle *means*. "Script index" and "angle" are the forensic line's
//!   names for two ROM tables;
//! * the `obj` leg of the same seven bytes: writes whose base is `$0311` land in
//!   this window too, and their encoding is not this law's business — which is
//!   exactly why `cell` is never decoded into a slot here;
//! * the distance byte `$0316`, which the channel excludes by construction.
//!
//! The channel files sit under `workshop/evidence/`, not `workshop/tapes/`, so
//! their identity is guarded through
//! [`double_dragon_ii::golden_audit::EXTRA_AUDITED_FILES`]; what that exemption
//! costs is written there, and `tests/golden_audit.rs` pins both halves of it.

use double_dragon_ii::angletable::{
    self, BindChannel, BindEvent, LoadOrigin, ANGLE_TABLE, BAND_2P, BAND_ADVL4, BAND_PLAY_L12,
    SCRIPT_INDEX_TABLE, TABLE_LEN,
};
use double_dragon_ii::domain::Pad;
use double_dragon_ii::golden_audit::{
    free_function_names, lifecycle_findings, LifecycleFinding, RowStatus, SourceFile,
    ANGLE_LAW_ROWS,
};
use double_dragon_ii::prgimage::{default_prg_image_path, read_prg_image, PrgImage};
use double_dragon_ii::Game;
use std::sync::OnceLock;

/// The crate root, because it decides which module is compiled at all.
const LIB_SOURCE: &str = include_str!("../src/lib.rs");

/// The sources a `Modelled` row of the angle register may point at.
const REGISTER_SNAPSHOT: &[SourceFile] = &[
    ("angletable", include_str!("../src/angletable.rs")),
    ("game", include_str!("../src/game.rs")),
];

/// The three bands plus the ROM image, read once for the whole test binary.
struct Bands {
    rom: PrgImage,
    advl4: angletable::BindChannel,
    play_l12: angletable::BindChannel,
    p2: angletable::BindChannel,
}

fn bands() -> &'static Bands {
    static BANDS: OnceLock<Bands> = OnceLock::new();
    BANDS.get_or_init(|| Bands {
        rom: read_prg_image(default_prg_image_path()),
        advl4: read_prg_image_safe(&angletable::default_theta_bind_advl4_path()),
        play_l12: read_prg_image_safe(&angletable::default_theta_bind_play_l12_path()),
        p2: read_prg_image_safe(&angletable::default_theta_bind_2p_path()),
    })
}

/// Read a binding channel, naming the file if it is missing: these three files
/// are pinned data, and "absent" is a producer-boundary change, not a skip.
fn read_prg_image_safe(path: &std::path::Path) -> angletable::BindChannel {
    assert!(
        path.is_file(),
        "{} is a pinned channel and it is not on disk",
        path.display()
    );
    angletable::read_bind_channel(path)
}

/// One band's whole set of recomputations, so a test compares intent against
/// intent rather than re-walking 20,000 events five times.
#[derive(Debug)]
struct Report {
    name: &'static str,
    law: angletable::LoadLawReport,
    value: angletable::ValueLegReport,
}

fn report(band: &'static str, channel: &'static angletable::BindChannel) -> &'static Report {
    match band {
        BAND_ADVL4 => {
            static R: OnceLock<Report> = OnceLock::new();
            R.get_or_init(|| build(band, channel))
        }
        BAND_PLAY_L12 => {
            static R: OnceLock<Report> = OnceLock::new();
            R.get_or_init(|| build(band, channel))
        }
        _ => {
            static R: OnceLock<Report> = OnceLock::new();
            R.get_or_init(|| build(band, channel))
        }
    }
}

fn build(name: &'static str, channel: &angletable::BindChannel) -> Report {
    let census = channel.counts();
    assert_eq!(
        census.0 + census.1 + census.2 + census.3,
        u32::try_from(channel.events.len()).unwrap(),
        "{name}: the event census lost a kind"
    );
    Report {
        name,
        law: angletable::load_law_report(channel),
        value: angletable::value_leg_report(channel),
    }
}

fn all_bands() -> Vec<&'static Report> {
    let b = bands();
    vec![
        report(BAND_ADVL4, &b.advl4),
        report(BAND_PLAY_L12, &b.play_l12),
        report(BAND_2P, &b.p2),
    ]
}

/// The three channels in census order: advL4, play_l12, 2p. Every pinned array
/// below is indexed by that order, and `all_bands` returns reports in it.
fn band_channels() -> Vec<(&'static str, &'static BindChannel)> {
    let b = bands();
    vec![
        (BAND_ADVL4, &b.advl4),
        (BAND_PLAY_L12, &b.play_l12),
        (BAND_2P, &b.p2),
    ]
}

/// Pinned census per band: `(writes, loads, kernels, transforms)`. A change
/// here means the recording, the tape, or the ROM moved — not that the law did.
const CENSUS: [(&str, u32, u32, u32, u32); 3] = [
    (BAND_ADVL4, 3550, 1935, 4990, 8738),
    (BAND_PLAY_L12, 3710, 1454, 6808, 9478),
    (BAND_2P, 2742, 1030, 9810, 10600),
];

/// Total loads and kernel entries over the three bands, as the register rows
/// quote them (N-1/N-2 say 4,419 loads; N-3 says 21,608 kernel entries).
///
/// The figure was quoted as 4,319 in the forensic line's own prose for one batch.
/// They corrected it to a typo in HANDOFF 第一百二十三段 §⑧ (commit `2d36e28`), and
/// the artifact agrees rather than merely permitting it: each
/// `p86_load_channel_<band>.jsonl` carries `meta.counts` with `D == rows == R`
/// at 1,935 / 1,454 / 1,030 and exactly that many data rows (sha256
/// `c086616d…` / `9b75622b…` / `9aaacc2d…`), so 4,319 names nothing measurable in
/// the landed files. The sum is still derived band by band below, never typed in:
/// a re-recording moves this constant or reddens the leg, not the other way round.
const LOADS_TOTAL: u32 = 4419;
const KERNELS_TOTAL: u32 = 21608;

/// Pinned `theta_zero_no_index` / `theta_zero_entry_zero` per band: the two
/// zeroes, kept apart.
const ZERO_BUCKETS: [(u32, u32); 3] = [(0, 205), (0, 81), (656, 0)];

/// Pinned `masked_bits_set` / `masked_bit7_set` per band: how much the nibble
/// mask actually throws away.
const MASKED: [(u32, u32); 3] = [(83, 42), (136, 48), (7, 6)];

/// Pinned `naive_shift_contradicted` per band.
const SHIFT_CONTRADICTED: [u32; 3] = [1935, 1454, 374];

/// Pinned `indices_exercised` / `nibbles_exercised` per band: the rule's
/// *observed* domain, which stops at index 8.
const EXERCISED: [(u32, u32); 3] = [(8, 8), (8, 8), (3, 3)];

// ---------------------------------------------------------------------------
// 1. The ROM leg
// ---------------------------------------------------------------------------

/// The two tables in this crate are the ROM's two tables, byte for byte, and
/// the three recordings echo the same 32 bytes. Those are three independent
/// places a table can disagree: a constant edited here, an image re-baked from a
/// different ROM, a recorder echoing a table it patched.
#[test]
fn the_two_tables_are_the_roms_two_tables() {
    let b = bands();
    assert_eq!(
        angletable::table_findings(&b.rom),
        Vec::new(),
        "the pinned tables vs the physical PRG image"
    );
    let (rom_angle, rom_index) = angletable::tables_from_rom(&b.rom);
    assert_eq!(rom_angle, ANGLE_TABLE);
    assert_eq!(rom_index, SCRIPT_INDEX_TABLE);
    for (band, channel) in band_channels() {
        assert_eq!(
            channel.meta.rom_tbl_81ec, ANGLE_TABLE,
            "{band}: the recording's echo of $81EC"
        );
        assert_eq!(
            channel.meta.rom_tbl_8705, SCRIPT_INDEX_TABLE,
            "{band}: the recording's echo of $8705"
        );
        assert_eq!(channel.meta.load_ip, "ph$181bd", "{band}: load station");
        assert_eq!(channel.meta.kernel_ip, "ph$09e38", "{band}: kernel entry");
        assert_eq!(channel.meta.nslot, 7, "{band}: slots the recorder scanned");
    }
    // The tables are 16 entries each, so the masked input is the whole domain.
    assert_eq!(ANGLE_TABLE.len(), TABLE_LEN);
    assert_eq!(SCRIPT_INDEX_TABLE.len(), TABLE_LEN);
}

// ---------------------------------------------------------------------------
// 2. The three legs of the lookup, on every recorded load
// ---------------------------------------------------------------------------

/// 4,419 recorded loads, and on none of them does the machine disagree with
/// either table, the mask, or the order of the two steps.
#[test]
fn every_recorded_load_agrees_with_both_tables() {
    let mut total = 0u32;
    for (band, report) in all_bands().into_iter().enumerate() {
        let law = &report.law;
        assert_eq!(law.loads, CENSUS[band].2, "{}: loads counted", report.name);
        assert_eq!(
            law.loads,
            band_channels()[band].1.loads().count() as u32,
            "{}: the report and the rows count different loads",
            report.name
        );
        total += law.loads;
        assert_eq!(
            law.nibble_leg_mismatch, 0,
            "{}: direction_nibble(e2) disagreed with the recorded nib",
            report.name
        );
        assert_eq!(
            law.index_leg_mismatch, 0,
            "{}: $8705[nib] disagreed with the recorded $042C,x",
            report.name
        );
        assert_eq!(
            law.angle_leg_mismatch, 0,
            "{}: $81EC[index] disagreed with the angle the load stored",
            report.name
        );
    }
    assert_eq!(total, LOADS_TOTAL, "loads across the three bands");
}

// ---------------------------------------------------------------------------
// 3. The store the lookup performs
// ---------------------------------------------------------------------------

/// A load is not a query: on all three bands the very next event on the ordinal
/// line is the store into that slot's angle cell, from the load station, of
/// exactly the angle the two tables predict. The pairing is "the next event"
/// because that is what the machine did; a band where it were not would be a
/// finding here rather than something to search around.
#[test]
fn every_load_is_followed_by_the_store_it_predicts() {
    for (band, (name, channel)) in band_channels().into_iter().enumerate() {
        let law = &all_bands()[band].law;
        assert_eq!(
            law.store_not_immediate, 0,
            "{name}: a load not immediately followed by a store to its own angle cell"
        );
        assert_eq!(
            law.store_station_mismatch, 0,
            "{name}: the following store came from another station"
        );
        assert_eq!(
            law.store_value_mismatch, 0,
            "{name}: the following store left a byte other than the predicted angle"
        );
        // The same statement read off the rows, so a change in the report's
        // pairing rule cannot hide behind the report.
        let mut paired = 0u32;
        for (position, event) in channel.events.iter().enumerate() {
            let BindEvent::Load(load) = event else {
                continue;
            };
            let BindEvent::Write(store) = &channel.events[position + 1] else {
                panic!("{name}: load at s={} has no event after it", load.s);
            };
            assert_eq!(
                store.cell,
                angletable::kernel_angle_cell(load.slot),
                "{name}: load at s={} for slot {} stored to ${:04X}",
                load.s,
                load.slot,
                store.cell
            );
            assert_eq!(store.ip, channel.meta.load_ip, "{name}: store station");
            assert_eq!(
                store.post,
                angletable::angle_for_script_index(load.y).angle,
                "{name}: store value at s={}",
                store.s
            );
            paired += 1;
        }
        assert_eq!(paired, CENSUS[band].2, "{name}: loads paired with a store");
    }
}

// ---------------------------------------------------------------------------
// 3b. The load station's two legs are the same events on these bands
// ---------------------------------------------------------------------------

/// Bus writes recorded at the load station itself, per band. Equal to the load
/// row count, and equal to the `L` column the forensic line's own band map
/// (P5b90) quotes for these three bands.
const WRITES_AT_LOAD_STATION: [u32; 3] = [1935, 1454, 1030];

/// The forensic line's band map registers (§9, §12) that a station which is
/// *also* an idiom routine entry gives a station leg counting routine entries,
/// not per-execution accesses — their worked case is `ph$1d0b7`: 2,944 station
/// hits with `X` always 6 against 41,216 bus-side accesses with `X` = 0..6. A
/// count read off such a station is not per-event coverage.
///
/// This leg is how the load law shows it is not in that class rather than
/// asserting it is not: `ph$181bd` sits *inside* `typepos_table_81b7`, whose
/// shell entry is `ph$181b7`, and on all three bands the bus leg of that same
/// address holds exactly one write per load row, with nothing left over in
/// either direction. So the law's per-load claims are per-event claims.
///
/// Counted twice — through the report, and straight off the rows — because the
/// claim is about the rows, and a report that quietly redefined "a station run"
/// should not be able to certify itself.
#[test]
fn the_load_stations_bus_leg_has_one_write_per_load_row() {
    for (band, (name, channel)) in band_channels().into_iter().enumerate() {
        let law = &all_bands()[band].law;
        let station = channel.meta.load_ip.as_str();
        assert_eq!(
            law.writes_at_load_station, WRITES_AT_LOAD_STATION[band],
            "{name}: bus writes recorded at {station}"
        );
        assert_eq!(
            law.writes_at_load_station, law.loads,
            "{name}: {station}'s bus leg and its load rows count different runs"
        );
        assert_eq!(
            law.stores_without_load, 0,
            "{name}: {station} ran on the bus with no load row accounting for it"
        );
        assert_eq!(
            law.store_not_immediate, 0,
            "{name}: a load row has no store event after it"
        );
        let mut bus = 0u32;
        let mut unpaired = 0u32;
        for (position, event) in channel.events.iter().enumerate() {
            let BindEvent::Write(write) = event else {
                continue;
            };
            if write.ip != station {
                continue;
            }
            bus += 1;
            let previous = position
                .checked_sub(1)
                .and_then(|earlier| channel.events.get(earlier));
            if !matches!(previous, Some(BindEvent::Load(_))) {
                unpaired += 1;
            }
        }
        assert_eq!(
            bus, law.writes_at_load_station,
            "{name}: the rows and the report disagree about {station}'s bus leg"
        );
        assert_eq!(
            unpaired, 0,
            "{name}: {name}'s bus leg holds {unpaired} station writes no load row claims"
        );
        assert_eq!(
            bus, CENSUS[band].2,
            "{name}: the station's bus leg is not the census load count"
        );
    }
}

// ---------------------------------------------------------------------------
// 4. The two zeroes
// ---------------------------------------------------------------------------

/// A zero angle is not one fact. The machine reaches it from a slot whose script
/// index *is* zero (656 loads, 2p only) and from an index whose table entry is
/// zero (205 + 81 loads, advL4 / play_l12 only) — and no band shows both. Any
/// "is the angle valid" test has to say which bucket it means, so the buckets are
/// separate counts, separate enum variants, and separate assertions.
#[test]
fn a_zero_angle_keeps_its_two_origins_apart() {
    for (band, report) in all_bands().into_iter().enumerate() {
        let law = &report.law;
        assert_eq!(
            (law.theta_zero_no_index, law.theta_zero_entry_zero),
            ZERO_BUCKETS[band],
            "{}: the two zeroes, pinned",
            report.name
        );
        let zero_loads = band_channels()[band]
            .1
            .loads()
            .filter(|load| load.theta == 0)
            .count() as u32;
        assert_eq!(
            zero_loads,
            law.theta_zero_no_index + law.theta_zero_entry_zero,
            "{}: a zero angle fell in neither bucket",
            report.name
        );
        // Every load in a bucket is what the bucket says it is.
        for load in band_channels()[band].1.loads() {
            let origin = angletable::angle_for_script_index(load.y).origin;
            match (load.theta, load.y, origin) {
                (0, 0, LoadOrigin::NoIndex) | (0, _, LoadOrigin::EntryZero) => {}
                (0, y, other) => panic!(
                    "{}: s={} theta 0 from index {y} reported as {other:?}",
                    report.name, load.s
                ),
                (theta, _, LoadOrigin::Scripted) => assert_ne!(theta, 0, "non-zero theta"),
                (theta, y, other) => panic!(
                    "{}: s={} theta {theta} from index {y} reported as {other:?}",
                    report.name, load.s
                ),
            }
        }
    }
    // The two answers the model gives are not the same answer.
    let no_index = angletable::angle_for_script_index(0);
    let entry_zero = angletable::angle_for_script_index(1);
    assert_eq!(no_index.angle, 0);
    assert_eq!(entry_zero.angle, 0);
    assert_ne!(
        no_index.origin, entry_zero.origin,
        "collapsing the two zeroes is the mutation this row exists to catch"
    );
    assert_eq!(no_index.origin, LoadOrigin::NoIndex);
    assert_eq!(entry_zero.origin, LoadOrigin::EntryZero);
}

// ---------------------------------------------------------------------------
// 5. The mask is not a no-op
// ---------------------------------------------------------------------------

/// 226 of the 4,419 loads ran on a byte whose high nibble was set, 96 of them on
/// a byte with bit 7 set. So "take the low nibble" is a decision the machine
/// makes, not a formality: a reading that used the whole byte, or that treated
/// bit 7 as part of the code, disagrees here.
#[test]
fn the_nibble_mask_drops_something_on_every_band() {
    let mut bits = 0u32;
    let mut bit7 = 0u32;
    for (band, report) in all_bands().into_iter().enumerate() {
        let law = &report.law;
        assert_eq!(
            (law.masked_bits_set, law.masked_bit7_set),
            MASKED[band],
            "{}: masked-away bits, pinned",
            report.name
        );
        bits += law.masked_bits_set;
        bit7 += law.masked_bit7_set;
        for load in band_channels()[band].1.loads() {
            assert_eq!(
                angletable::direction_nibble(load.e2),
                load.nib,
                "{}: s={} the mask the law states is not the mask the machine used",
                report.name,
                load.s
            );
            if load.e2 & !angletable::NIBBLE_MASK != 0 {
                assert!(load.e2 > angletable::NIBBLE_MASK);
            }
        }
    }
    assert_eq!(bits, 226, "loads whose carrier byte had a high nibble");
    assert_eq!(bit7, 96, "of those, loads with bit 7 set");
    // The mask is a nibble, so masking is total: nothing reaches the tables
    // unmasked, and the whole 8-bit input range lands inside a 16-entry table.
    let mut hit = [false; TABLE_LEN];
    for code in 0..=0xFFu8 {
        hit[usize::from(angletable::direction_nibble(code))] = true;
        hit[usize::from(angletable::script_index_for_nibble(code))] = true;
        hit[usize::from(angletable::angle_for_script_index(code).angle >> 5)] = true;
    }
    assert!(hit.iter().all(|seen| *seen), "a masked input escaped 0..15");
}

// ---------------------------------------------------------------------------
// 6. One way, structurally
// ---------------------------------------------------------------------------

/// `$81EC` is not a code: `$40` answers to indices 3, 11, 12 and 13, `$C0` to 7
/// and 15, and `$00` to five of the sixteen. "Which index produced this angle"
/// therefore has no answer, and this crate offers none — not as a convention but
/// as a checked property: the collisions are pinned, and the word-shape of every
/// public function in the law's two homes is checked for anything that would
/// point backwards.
#[test]
fn the_angle_table_has_no_inverse_and_the_crate_offers_none() {
    let preimages = |angle: u8| -> Vec<usize> {
        (0..TABLE_LEN)
            .filter(|i| ANGLE_TABLE[*i] == angle)
            .collect()
    };
    assert_eq!(preimages(0x40), vec![3, 11, 12, 13]);
    assert_eq!(preimages(0xC0), vec![7, 15]);
    assert_eq!(preimages(0x00), vec![0, 1, 9, 10, 14]);
    assert_eq!(preimages(0x20), vec![2]);
    let unique: usize = (0..TABLE_LEN)
        .filter(|i| preimages(ANGLE_TABLE[*i]).len() == 1)
        .count();
    assert_eq!(unique, 5, "indices whose angle names them uniquely");

    // Word shape: anything that reads as "angle -> something" is a finding, and
    // every name the law actually uses is not one.
    for name in [
        "script_index_for_angle",
        "nibble_from_angle",
        "index_from_angle",
        "inverse_angle_table",
        "unmap_angle",
        "reverse_the_angle_table",
        "angle_backtrack",
    ] {
        assert!(
            double_dragon_ii::golden_audit::names_angle_as_input(name),
            "{name} should read as a backwards step"
        );
    }
    // The last three are not all the same kind of non-finding, and they are
    // listed rather than left out. `angle_from_theta` / `angle_to_nibble` are the
    // checker's blind spot: a backwards step named with `angle` first cannot be
    // told apart from `angle_for_direction_code`, which is forward.
    // `angle_to_index` is the same miss in its most likely spelling.
    for name in [
        "angle_for_script_index",
        "angle_for_direction_code",
        "script_index_for_nibble",
        "direction_nibble",
        "tables_from_rom",
        "kernel_angle_cell",
        "load_law_report",
        "angle_from_theta",
        "angle_to_nibble",
        "angle_to_index",
    ] {
        assert!(
            !double_dragon_ii::golden_audit::names_angle_as_input(name),
            "{name} is a forward step"
        );
    }
    // One accepted false positive, kept visible: the checker reads any `angle`
    // reached "to" as backwards, so a forward name spelled that way would fire.
    // The crate's own spelling for that direction is `angle_for_...`.
    assert!(
        double_dragon_ii::golden_audit::names_angle_as_input("index_to_angle"),
        "the checker's forward false positive changed shape"
    );
    // And on the real thing: no compiled public function in either home points
    // backwards. This is the same shape the auditor checks; here it is checked
    // against the sources this test embeds, so renaming something into a
    // backwards step fails in the suite that uses the law.
    for (module, src) in REGISTER_SNAPSHOT {
        for name in free_function_names(src) {
            assert!(
                !double_dragon_ii::golden_audit::names_angle_as_input(&name),
                "{module} exposes {name}, which reads as an inverse of the angle table"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 7. What the bands do NOT prove about arithmetic
// ---------------------------------------------------------------------------

/// `angle == index << 5` is contradicted by 3,763 of the 4,419 loads; it survives
/// only on the 656 loads with index 0, where no lookup runs at all.
///
/// The honest half is the other direction. `angle == (index - 1) << 5` agrees
/// with the ROM on every load with a non-zero index, and it disagrees with the
/// ROM only on index 0 (where no lookup runs) and on indices 10, 12, 13 and 14,
/// none of which any band reaches.
/// So the bands pin the table's values and not its non-arithmetic: what separates
/// the law from that surviving arithmetic form is the ROM image and nothing else.
/// Register row `N-5` keeps this open instead of claiming it away.
#[test]
fn the_arithmetic_reading_that_survives_the_bands_stops_where_the_bands_do() {
    let mut naive_contradicted = 0u32;
    let mut indexed_loads = 0u32;
    for (band, report) in all_bands().into_iter().enumerate() {
        let law = &report.law;
        assert_eq!(
            law.naive_shift_contradicted, SHIFT_CONTRADICTED[band],
            "{}: loads the `index << 5` reading contradicts",
            report.name
        );
        naive_contradicted += law.naive_shift_contradicted;
        assert_eq!(
            law.loads - law.naive_shift_contradicted,
            law.theta_zero_no_index,
            "{}: the only loads `index << 5` survives are the no-index ones",
            report.name
        );
        let (indices, nibbles) = EXERCISED[band];
        assert_eq!(
            (law.indices_exercised, law.nibbles_exercised),
            (indices, nibbles),
            "{}: exercised domain, pinned",
            report.name
        );
        for load in band_channels()[band].1.loads() {
            if load.y == 0 {
                continue;
            }
            indexed_loads += 1;
            assert_eq!(
                load.theta,
                (load.y - 1).wrapping_mul(32),
                "{}: s={} index {} broke the surviving arithmetic reading",
                report.name,
                load.s,
                load.y
            );
        }
    }
    assert_eq!(
        naive_contradicted, 3763,
        "`index << 5` contradictions, three bands"
    );
    assert_eq!(indexed_loads, 3763, "loads with a non-zero index");

    // The surviving form, checked against the ROM over the full table: the
    // disagreement set, pinned, and the exercised domain strictly inside the
    // agreement set except for index 0.
    let disagrees: Vec<usize> = (0..TABLE_LEN)
        .filter(|i| ANGLE_TABLE[*i] != ((*i as u8).wrapping_sub(1)).wrapping_mul(32))
        .collect();
    assert_eq!(disagrees, vec![0, 10, 12, 13, 14]);
    let exercised: std::collections::BTreeSet<usize> = band_channels()
        .iter()
        .flat_map(|(_, channel)| channel.loads())
        .map(|load| usize::from(load.y & angletable::NIBBLE_MASK))
        .collect();
    let exercised: Vec<usize> = exercised.into_iter().collect();
    assert_eq!(exercised, vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
    let reached: Vec<usize> = exercised
        .iter()
        .filter(|index| disagrees.contains(index))
        .copied()
        .collect();
    assert_eq!(
        reached,
        vec![0],
        "index 0 is the only exercised entry the surviving form gets wrong"
    );
}

/// The arithmetic form the bands cannot kill, spelled out as its own law.
///
/// A second candidate load law — `theta == (index - 1) << 5` — agrees with the
/// table on **every** load any band recorded with a non-zero index, so no
/// differential leg in this crate can tell the two apart. Only the ROM can: the
/// two laws disagree at indices 0, 10, 12, 13 and 14, and of those only index 0
/// was ever observed (656 loads, where the machine stores zero without looking
/// anything up). Pinning this is the honest half of register row `N-5`: the
/// bands bought the table's values, and the upper half is the ROM's alone.
#[test]
fn the_decremented_shift_reading_is_a_rival_only_the_rom_can_kill() {
    let rival = |index: u8| (index.wrapping_sub(1)).wrapping_shl(5);
    // Where the rival is indistinguishable from the law: every exercised
    // non-zero index, and every recorded load that has an index at all.
    for index in 1..=8u8 {
        assert_eq!(
            angletable::angle_for_script_index(index).angle,
            rival(index),
            "index {index}: the rival moved out of agreement"
        );
    }
    let mut indistinguishable = 0u32;
    let mut differ = Vec::new();
    for (_, channel) in band_channels() {
        for load in channel.loads() {
            if angletable::angle_for_script_index(load.y).angle == rival(load.y) {
                indistinguishable += 1;
            } else {
                differ.push((load.y, load.theta, rival(load.y)));
            }
        }
    }
    assert_eq!(
        indistinguishable,
        LOADS_TOTAL - 656,
        "the rival is no longer a band-level rival"
    );
    assert_eq!(differ.len(), 656, "loads where the rival disagrees, pinned");
    assert!(
        differ.iter().all(|entry| entry.0 == 0 && entry.1 == 0),
        "the rival disagrees somewhere other than the no-index loads"
    );
    // Where the ROM kills it.
    let killed: Vec<usize> = (0..TABLE_LEN)
        .filter(|index| ANGLE_TABLE[*index] != rival(u8::try_from(*index).unwrap()))
        .collect();
    assert_eq!(killed, vec![0, 10, 12, 13, 14]);
    assert_eq!(
        TABLE_LEN - killed.len(),
        11,
        "the rival's agreement set, pinned by the ROM"
    );
}

// ---------------------------------------------------------------------------
// 8. The carrier, recomputed and deliberately not landed
// ---------------------------------------------------------------------------

/// Every kernel entry reads the byte the most recent write to its cell left
/// behind: 21,608 entries over three bands, none without a prior write, none
/// disagreeing, and no break in the write chain either.
///
/// This is the angle's twin of `R-DIST-1` and it is **not** a rule yet. Row `N-3`
/// of `ANGLE_LAW_ROWS` says why — the angle bands are not the band the distance
/// channel lives on, so a theta cell landed today could never meet the distance
/// cell on one timeline, which is the only joint claim worth having.
#[test]
fn the_angle_a_kernel_reads_is_its_cells_last_write() {
    let mut kernels = 0u32;
    for (band, report) in all_bands().into_iter().enumerate() {
        let value = &report.value;
        assert_eq!(
            value.kernels, CENSUS[band].3,
            "{}: kernel entries counted",
            report.name
        );
        assert_eq!(
            value.writes, CENSUS[band].1,
            "{}: window writes",
            report.name
        );
        kernels += value.kernels;
        assert_eq!(
            value.chain_breaks, 0,
            "{}: a write whose pre is not what its cell's last write left",
            report.name
        );
        assert_eq!(
            value.kernels_without_prior_write, 0,
            "{}: a kernel entry with no prior write to its cell",
            report.name
        );
        assert_eq!(
            value.value_mismatches, 0,
            "{}: the angle the kernel read is not its cell's last post",
            report.name
        );
        assert_eq!(
            value.kernels_off_window, 0,
            "{}: a kernel entry for a slot the recorder did not scan",
            report.name
        );
    }
    assert_eq!(kernels, KERNELS_TOTAL, "kernel entries across three bands");
}

// ---------------------------------------------------------------------------
// 9. Distance is only a zero-or-not fact here
// ---------------------------------------------------------------------------

/// `d == 0` produced no transform at all and `d > 0` produced exactly two, on
/// 21,608 kernel entries. That is the whole of what this channel licenses about
/// distance: the *number* `d` is read by no judgement on either side, which is
/// why the model's distance byte is fed by the distance channel and not this one.
#[test]
fn zero_distance_never_moves_and_positive_distance_moves_twice() {
    for report in all_bands() {
        let value = &report.value;
        assert_eq!(
            value.zero_distance_with_transform, 0,
            "{}: a d == 0 kernel followed by a transform",
            report.name
        );
        assert_eq!(
            value.positive_distance_not_two_transforms, 0,
            "{}: a d > 0 kernel not followed by exactly two transforms",
            report.name
        );
        assert_eq!(
            value.orphan_transforms, 0,
            "{}: a transform with no kernel entry before it",
            report.name
        );
    }
    // And the field really does vary: both branches have population, or the two
    // zeros above would be vacuous.
    let mut zeros = 0u32;
    let mut positives = 0u32;
    for (_, channel) in band_channels() {
        for kernel in channel.kernels() {
            if kernel.d == 0 {
                zeros += 1;
            } else {
                positives += 1;
            }
        }
    }
    assert!(
        zeros > 0 && positives > 0,
        "zeros {zeros}, positives {positives}"
    );
    assert_eq!(zeros + positives, KERNELS_TOTAL);
}

// ---------------------------------------------------------------------------
// 10. Attribution is much narrower than the kernel's own footprint
// ---------------------------------------------------------------------------

/// Which slot the kernel ran for, and how often its angle cell's last write came
/// from the load station. Both are pinned because the second is *not* a narrower
/// version of the first: 4,990 advL4 kernel entries, 1,954 whose angle came from
/// the load station; the rest came from writers this channel names but does not
/// explain.
///
/// One honest disagreement with the forensic line's own summary. Its note reads
/// "kernel entries attributable to the load station land on slot 0 only", and
/// that is what the two single-player bands show; on the 2p band this
/// recomputation attributes 800 entries to slot 0 **and 602 to slot 1**, and the
/// total (1,402) equals its published figure. The load station demonstrably ran
/// for slot 1 there, so the claim is stated per band, not as a property of the
/// station.
#[test]
fn the_load_station_explains_fewer_kernels_than_the_kernel_runs() {
    let expected_kernels: [(&str, &[(usize, u32)]); 3] = [
        (BAND_ADVL4, &[(0, 1999), (2, 1245), (3, 1719), (4, 27)]),
        (
            BAND_PLAY_L12,
            &[(0, 1704), (2, 2428), (3, 1902), (4, 332), (5, 388), (6, 54)],
        ),
        (BAND_2P, &[(0, 1941), (1, 1985), (2, 2932), (3, 2952)]),
    ];
    let expected_attributed: [(&str, &[(usize, u32)]); 3] = [
        (BAND_ADVL4, &[(0, 1954)]),
        (BAND_PLAY_L12, &[(0, 1560)]),
        (BAND_2P, &[(0, 800), (1, 602)]),
    ];
    for (band, report) in all_bands().into_iter().enumerate() {
        let (name, kernels) = expected_kernels[band];
        assert_eq!(report.name, name);
        let got: Vec<(usize, u32)> = report.value.kernels_by_slot.clone();
        assert_eq!(got, kernels.to_vec(), "{name}: kernel entries per slot");
        let (aname, attributed) = expected_attributed[band];
        let got: Vec<(usize, u32)> = report.value.kernels_from_load_station_by_slot.clone();
        assert_eq!(
            got,
            attributed.to_vec(),
            "{aname}: kernel entries per attributed slot"
        );

        // Narrower, strictly.
        let total: u32 = kernels.iter().map(|(_, count)| count).sum();
        let explained: u32 = attributed.iter().map(|(_, count)| count).sum();
        assert!(
            explained < total,
            "{aname}: {explained} attributed of {total} kernel entries"
        );
        // Attributed slots are a subset of the slots the load station ran for —
        // read off the rows, so this does not depend on the report's bookkeeping.
        let ran_for: std::collections::BTreeSet<usize> = band_channels()[band]
            .1
            .loads()
            .map(|load| load.slot)
            .collect();
        for (slot, _) in attributed {
            assert!(
                ran_for.contains(slot),
                "{aname}: slot {slot} attributed to the load station, which never ran for it"
            );
        }
        // And the kernel runs for slots the load station never ran for at all.
        assert!(
            kernels.iter().any(|(slot, _)| !ran_for.contains(slot)),
            "{aname}: every kernel slot was also a load slot, so the narrowness claim is vacuous"
        );
    }
}

// ---------------------------------------------------------------------------
// 11. The channel's own shape
// ---------------------------------------------------------------------------

/// Twelve census numbers, three frame spans, and the identity strings. None of
/// them is a claim about the law; they are the reason a later reader can tell
/// "the tape changed" from "the law broke". The reader that produced them is
/// strict on schema, ordinal density, and unknown event kinds, so a producer
/// change arrives here as a panic naming the line, not as a silent skip.
#[test]
fn the_channel_shape_is_pinned_so_a_producer_change_is_visible() {
    let frames: [(&str, u32); 3] = [
        (BAND_ADVL4, 11200),
        (BAND_PLAY_L12, 13200),
        (BAND_2P, 11000),
    ];
    let mut total_events = 0usize;
    for (band, (name, channel)) in band_channels().into_iter().enumerate() {
        let (w, l, k, t) = channel.counts();
        assert_eq!((name, w, l, k, t), CENSUS[band], "{name}: census");
        assert_eq!(channel.meta.tape, name, "{name}: the file names its band");
        assert_eq!(channel.meta.schema, angletable::BIND_SCHEMA);
        assert_eq!(channel.meta.frames, frames[band].1, "{name}: frames");
        assert_eq!(
            w + l + k + t,
            u32::try_from(channel.events.len()).unwrap(),
            "{name}: an event kind the reader did not count"
        );
        total_events += channel.events.len();
        // The ordinal line is dense and starts at zero: the reader enforces it,
        // and this says the enforcement ran.
        assert_eq!(channel.events.first().map(event_ordinal), Some(0));
        assert_eq!(
            channel.events.last().map(event_ordinal),
            Some(u64::try_from(channel.events.len()).unwrap() - 1),
            "{name}: the ordinal line is not dense"
        );
    }
    assert_eq!(
        total_events,
        CENSUS
            .iter()
            .map(|(_, w, l, k, t)| usize::try_from(w + l + k + t).unwrap())
            .sum::<usize>(),
        "events across the three bands"
    );
}

/// The ordinal of any event kind, for the density check above.
fn event_ordinal(event: &BindEvent) -> u64 {
    match event {
        BindEvent::Write(row) => row.s,
        BindEvent::Load(row) => row.s,
        BindEvent::Kernel(row) => row.s,
        BindEvent::Transform(row) => row.s,
    }
}

// ---------------------------------------------------------------------------
// 12. One door, and it is stateless
// ---------------------------------------------------------------------------

/// The law is the domain's answer, not a table a caller keeps next to the model:
/// [`double_dragon_ii::Game::angle_for_direction_code`] agrees with the module
/// for all 256 input bytes, and nothing that happens to the model changes what it
/// answers, because the model stores no angle. That is the difference between
/// landing this rule and landing a schedule — the answer is a query, `tick` never
/// calls it, and `R-MOVE-2`/`R-MOVE-3` stay unnamed.
#[test]
fn the_domain_answers_the_law_and_its_answer_does_not_age() {
    let mut game = Game::default();
    let answer = |game: &Game| -> Vec<LoadOrigin> {
        (0..=0xFFu8)
            .map(|code| game.angle_for_direction_code(code).origin)
            .collect()
    };
    let mut bytes = Vec::new();
    for code in 0..=0xFFu8 {
        let via_game = game.angle_for_direction_code(code);
        let via_module = angletable::angle_for_direction_code(code);
        assert_eq!(via_game, via_module, "code {code:02X}");
        assert_eq!(
            via_game.angle,
            angletable::angle_for_script_index(angletable::script_index_for_nibble(
                angletable::direction_nibble(code)
            ))
            .angle,
            "code {code:02X}: the composition is not the two steps"
        );
        bytes.push(via_game.angle);
    }
    let before = answer(&game);
    for frame in 0..7u8 {
        game.tick(Pad(frame.wrapping_mul(37)));
    }
    assert_eq!(answer(&game), before, "the answer aged with the model");
    for code in 0..=0xFFu8 {
        assert_eq!(
            game.angle_for_direction_code(code).angle,
            bytes[usize::from(code)]
        );
    }
    // Only the low nibble is an input.
    for code in 0..=0x0Fu8 {
        for high in 0..16u8 {
            let byte = code | (high << 4);
            assert_eq!(
                game.angle_for_direction_code(byte),
                game.angle_for_direction_code(code),
                "byte {byte:02X} answered differently from its own nibble {code:02X}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 13. The register
// ---------------------------------------------------------------------------

/// The angle's rows say what is modelled, what is not, and what reading would
/// close each gap — and nothing in them points at a module that does not exist or
/// a function that was never written.
#[test]
fn the_angle_register_is_silent_and_says_which_rows_are_open() {
    assert_eq!(ANGLE_LAW_ROWS.len(), 5, "rows N-1 through N-5");
    assert_eq!(
        lifecycle_findings(ANGLE_LAW_ROWS, REGISTER_SNAPSHOT, LIB_SOURCE),
        Vec::<LifecycleFinding>::new(),
        "the angle register's own findings"
    );
    let modelled: Vec<&str> = ANGLE_LAW_ROWS
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Modelled { .. }))
        .map(|row| row.id)
        .collect();
    assert_eq!(modelled, vec!["N-1", "N-2"]);
    let mut gaps = 0usize;
    for row in ANGLE_LAW_ROWS {
        if let RowStatus::Unmodelled { why_not, .. } = row.status {
            gaps += 1;
            assert!(
                !why_not.trim().is_empty(),
                "{}: an open gap with no stated reason",
                row.id
            );
        }
    }
    assert_eq!(
        gaps, 3,
        "N-3 the carrier, N-4 the timing, N-5 the arithmetic range"
    );
}
