//! Who calls the motion kernel, read off the forensic line's `dd2-dist7-channel/v2`
//! (their P5b98) instead of cited from their prose. This is the leg register row
//! `D-9` named as the thing that would close it: a channel whose kernel rows carry
//! the calling station, pinned on band 0 — the one band this crate also holds
//! goldens for.
//!
//! What the rows support, and what they do not:
//!
//! * they support a **census**: every recorded kernel entry names exactly one
//!   level-zero caller, so the counts close without residue and can be split by
//!   caller class;
//! * they support the **negation** `D-9` exists to keep in view — some kernel
//!   entries are called from outside the handler body the scan routed to, so "a
//!   routed handler with a motion tail ran" cannot generate the kernel calls;
//! * they do **not** support a rule. Why a call happened is not in any field here,
//!   `R-MOVE-2`/`R-MOVE-3` stay unnamed, and nothing from this file reaches
//!   `Game::tick()`. Routine names are their roster's labels.
//!
//! Two legs exist because a **definition** was the disputed part, not the number:
//! the writes that never reach a kernel entry, and the reuse peaks. Each pins the
//! shared definition and the rival one next to it, so swapping them is a red test
//! rather than a quiet change of meaning.
//!
//! Two more legs ask the file to agree **with itself** before any of its numbers are
//! quoted: each kernel row's `d` must be the value of the write it names, and its
//! return label must sit two bytes past the `JSR` that made the frame. Those are
//! consistency checks inside one producer's output — useful because every census here
//! is read out of that output, and worthless as an outside witness.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use double_dragon_ii::kernel_callers::{
    default_rp_channel_advl4_path, default_rp_channel_fuzz_long_path,
    default_rp_channel_play1_path, read_rp_channel, RpChannel, BAND_ADVL4, BAND_FUZZ_LONG,
    BAND_PLAY1, RP_CHANNEL_SCHEMA,
};

/// The frame bound of the forensic line's published window (their `f >= 3227`).
const WINDOW_FIRST_FRAME: u64 = 3227;

/// Kernel rows per band, pinned by name so a re-record that loses rows cannot pass
/// by keeping the shape of the census.
const KERNELS: [(&str, usize); 3] = [
    (BAND_PLAY1, 1623),
    (BAND_ADVL4, 1461),
    (BAND_FUZZ_LONG, 715),
];

/// What each band's `meta` line says about itself. Pinned because "same producer" is
/// not the same statement as "same bytes": the budget is a reading of how the tape was
/// run, and `srcSha256` names the stream these rows were cut out of. A re-record moves
/// all of it together with the row counts.
const BAND_META: [(&str, &str, u64, &str, &str); 3] = [
    (
        BAND_PLAY1,
        "tape_play1",
        6_000,
        "dd2-dist7-stream/v2",
        "a88649788591cb394c164c63acbfd9b1d5278061064472c54ae6c0112d71fdfc",
    ),
    (
        BAND_ADVL4,
        "tape_advL4",
        4_200,
        "dd2-dist7-stream/v2",
        "30ed9629e2a05137808b31ac7654bf22394c166ed9e240819a9ba7afbe1e20e5",
    ),
    (
        BAND_FUZZ_LONG,
        "tape_fuzz_long",
        2_600,
        "dd2-dist7-stream/v2",
        "a3d699b9b69ccf9041679d680371f641f40c35316d9e0159b7f6c3eec7f3e857",
    ),
];

/// Kernel entries at `d == 0` per band: the rows that early-return inside the
/// kernel. They carry a caller too, which is the part a "kernel entry means a step"
/// model would have to explain away and cannot.
const ZERO_DISTANCE_KERNELS: [(&str, usize); 3] =
    [(BAND_PLAY1, 712), (BAND_ADVL4, 151), (BAND_FUZZ_LONG, 229)];

/// Band 0's census: station label to kernel entries. Summing gives 1623, which is
/// the point — a census, not a sample.
const CALLERS_PLAY1: [(&str, usize); 6] = [
    ("ret$81ed", 724),
    ("ret$823b", 612),
    ("ret$8278", 113),
    ("ret$87fe", 90),
    ("ret$9fc7", 64),
    ("ret$83e6", 20),
];

/// The same six stations inside the published window: their P5b12 §3 numbers, now
/// reachable from a pinned file instead of from their text.
const WINDOW_PLAY1: [(&str, usize); 6] = [
    ("ret$81ed", 721),
    ("ret$823b", 612),
    ("ret$8278", 113),
    ("ret$87fe", 90),
    ("ret$9fc7", 64),
    ("ret$83e6", 20),
];
/// Kernel entries inside that window on band 0 — the number this crate's own
/// `L★` readings carry, reached a third way.
const WINDOW_KERNELS_PLAY1: usize = 1620;

/// advL4's census: five stations, a different set.
const CALLERS_ADVL4: [(&str, usize); 5] = [
    ("ret$81ed", 166),
    ("ret$823b", 863),
    ("ret$8278", 332),
    ("ret$87fe", 90),
    ("ret$9fc7", 10),
];

/// fuzz_long's census: eight stations, two of which no other band shows.
const CALLERS_FUZZ: [(&str, usize); 8] = [
    ("ret$81ed", 230),
    ("ret$823b", 178),
    ("ret$8278", 170),
    ("ret$83e6", 36),
    ("ret$86ad", 25),
    ("ret$87fe", 16),
    ("ret$89db", 44),
    ("ret$8e0f", 16),
];

/// Distinct calling stations over the three bands, and per band. No band sees them
/// all, which is why a caller class has to be a reading and not a constant.
const CALLER_UNION: usize = 9;
const CALLER_STATIONS: [(&str, usize); 3] = [(BAND_PLAY1, 6), (BAND_ADVL4, 5), (BAND_FUZZ_LONG, 8)];

/// Band 0: rows whose caller routine is the routine the scan routed to, and rows
/// where it is not. The second half is `D-9` measured in this repository.
const INSIDE_ROUTED_PLAY1: usize = 1491;
const OUTSIDE_ROUTED_PLAY1: usize = 132;
/// ... broken down by `(caller routine, routed routine)`.
const OUTSIDE_PAIRS_PLAY1: [((&str, &str), usize); 3] = [
    (("triple_jsr_9fbf", "knockback_state19_8e4c"), 64),
    (("pose7scale_a_87bf", "pose7scale_b_8803"), 48),
    (("slot_init_tail_b_cold_83de", "slot_init_tail_b_83ad"), 20),
];
/// The same split on the two bands with no golden here, pinned so their rows cannot
/// be read as band 0's rows.
const OUTSIDE_ROUTED_OTHERS: [(&str, usize); 2] = [(BAND_ADVL4, 85), (BAND_FUZZ_LONG, 52)];

/// Writes that no kernel row names as its source (shared definition: a value put in
/// a distance cell and never read by a kernel entry in the recorded range).
const UNFED_WRITES: [(&str, usize); 3] = [(BAND_PLAY1, 64), (BAND_ADVL4, 60), (BAND_FUZZ_LONG, 46)];
/// The rival definition — a write never named by a kernel row that read a **non-zero**
/// distance — which is a much larger set, because the early-returning rows do read
/// their cell. Pinned so nobody can swap the two silently.
const UNFED_BY_NONZERO_READ: [(&str, usize); 3] =
    [(BAND_PLAY1, 757), (BAND_ADVL4, 211), (BAND_FUZZ_LONG, 261)];

/// The **third** reading, per band: a write after which no kernel entry touches that
/// slot again — the sentence the forensic line used for `meta.unfedWrites` in P5b99 ①.
/// Pinned because it is *not* that counter: 8/4/8 against 64/60/46. A bare triple with
/// no definition attached cannot tell these two apart, which is the whole reason each
/// of the three readings now carries its own name and its own pin.
const NO_LATER_KERNEL_CALL: [(&str, usize); 3] =
    [(BAND_PLAY1, 8), (BAND_ADVL4, 4), (BAND_FUZZ_LONG, 8)];

/// One `(marker, slot, peak)` row: the marker keeps a const array readable where a
/// nested tuple type would not.
type SlotPeak = (&'static str, u8, usize);

/// Reuse peaks per slot, counted as *kernel entries naming the same write* (the
/// definition shared with the forensic line, who published band 0 as 20/32/37).
const REUSE_PEAK: [(&str, &[SlotPeak]); 3] = [
    (
        BAND_PLAY1,
        &[("slot", 0, 20), ("slot", 2, 32), ("slot", 3, 37)],
    ),
    (
        BAND_ADVL4,
        &[("slot", 0, 87), ("slot", 2, 80), ("slot", 3, 107)],
    ),
    (
        BAND_FUZZ_LONG,
        &[("slot", 0, 21), ("slot", 2, 32), ("slot", 3, 100)],
    ),
];
/// The narrower rival: longest run of **consecutive** kernel rows sharing one write.
const REUSE_RUN_PEAK: [(&str, &[SlotPeak]); 3] = [
    (
        BAND_PLAY1,
        &[("slot", 0, 10), ("slot", 2, 21), ("slot", 3, 10)],
    ),
    (
        BAND_ADVL4,
        &[("slot", 0, 70), ("slot", 2, 7), ("slot", 3, 9)],
    ),
    (
        BAND_FUZZ_LONG,
        &[("slot", 0, 18), ("slot", 2, 8), ("slot", 3, 7)],
    ),
];

fn channel(which: &str) -> &'static RpChannel {
    static PLAY1: OnceLock<RpChannel> = OnceLock::new();
    static ADVL4: OnceLock<RpChannel> = OnceLock::new();
    static FUZZ: OnceLock<RpChannel> = OnceLock::new();
    match which {
        BAND_PLAY1 => PLAY1.get_or_init(|| read_rp_channel(default_rp_channel_play1_path())),
        BAND_ADVL4 => ADVL4.get_or_init(|| read_rp_channel(default_rp_channel_advl4_path())),
        BAND_FUZZ_LONG => FUZZ.get_or_init(|| read_rp_channel(default_rp_channel_fuzz_long_path())),
        other => panic!("no channel registered for band {other}"),
    }
}

fn map(entries: &[(&str, usize)]) -> BTreeMap<String, usize> {
    entries
        .iter()
        .map(|(name, count)| ((*name).to_string(), *count))
        .collect()
}

fn peak_map(entries: &[SlotPeak]) -> BTreeMap<u8, usize> {
    entries.iter().map(|(_, slot, n)| (*slot, *n)).collect()
}

fn peak_rows<'a>(band: &str, table: &'a [(&str, &[SlotPeak])]) -> &'a [SlotPeak] {
    table
        .iter()
        .find(|(name, _)| *name == band)
        .map(|(_, rows)| *rows)
        .unwrap()
}

fn band_of(which: &str) -> &RpChannel {
    channel(which)
}

/// Every kernel row carries one level-zero caller, including the rows that early
/// return at `d == 0`. Without this leg the census below could be a sample of the
/// calls that looked interesting.
#[test]
fn every_kernel_row_names_its_caller_including_the_zero_distance_ones() {
    for (band, expected) in KERNELS {
        let channel = band_of(band);
        assert_eq!(channel.meta.schema, RP_CHANNEL_SCHEMA, "{band}: schema");
        assert_eq!(channel.kernels.len(), expected, "{band}: kernel rows");
        let zero = channel.kernels.iter().filter(|row| row.dist == 0).count();
        let zero_with_caller = channel
            .kernels
            .iter()
            .filter(|row| row.dist == 0 && !row.return_site.is_empty())
            .count();
        let wanted = ZERO_DISTANCE_KERNELS
            .iter()
            .find(|(name, _)| *name == band)
            .map(|(_, count)| *count)
            .unwrap();
        assert_eq!(zero, wanted, "{band}: kernel entries at d == 0");
        assert_eq!(
            zero_with_caller, zero,
            "{band}: a zero-distance entry was recorded without a caller"
        );
        let census = channel.caller_census();
        assert_eq!(
            census.values().sum::<usize>(),
            channel.kernels.len(),
            "{band}: the caller census does not close over the rows"
        );
    }
}

/// Band 0's census, station by station, and the same census inside the published
/// window — the latter reproducing the six numbers the forensic line published for
/// that window, from a different instrument.
#[test]
fn band_zero_census_is_exact_and_the_published_window_recomputes() {
    let channel = band_of(BAND_PLAY1);
    assert_eq!(
        channel.caller_census(),
        map(&CALLERS_PLAY1),
        "band 0: caller census differs from the pinned stations"
    );
    let window = channel.window_census(WINDOW_FIRST_FRAME);
    assert_eq!(
        window.values().sum::<usize>(),
        WINDOW_KERNELS_PLAY1,
        "band 0: kernel entries at or after the window bound"
    );
    assert_eq!(
        window,
        map(&WINDOW_PLAY1),
        "band 0: the window census no longer reproduces the published six numbers"
    );
}

/// The window bound belongs to band 0: run the same filter on `tape_fuzz_long` and
/// the census is **empty**, which is what a quietly band-independent window constant
/// looks like in a test that still passes.
#[test]
fn the_window_bound_is_a_band_reading_not_a_constant() {
    assert_eq!(
        band_of(BAND_FUZZ_LONG)
            .window_census(WINDOW_FIRST_FRAME)
            .values()
            .sum::<usize>(),
        0,
        "fuzz_long: this band's frames are below band 0's window bound, so a census \
         that filters by it must come back empty"
    );
    assert_eq!(
        band_of(BAND_ADVL4)
            .window_census(WINDOW_FIRST_FRAME)
            .values()
            .sum::<usize>(),
        707,
        "advL4: the same filter keeps a different number of rows"
    );
}

/// `D-9` in one assertion: on band 0, 132 of the 1623 kernel entries were called
/// from a routine that is **not** the handler the scan routed to. So a model that
/// generates kernel calls from "a routed handler holding a motion tail ran" is
/// short by those rows, and no reading of "does this handler contain the tail"
/// closes the gap (their three static readings answer 29 / 69 / 7).
#[test]
fn some_kernel_entries_are_called_from_outside_the_handler_they_were_routed_to() {
    let channel = band_of(BAND_PLAY1);
    let (inside, outside) = channel.caller_inside_routed_handler();
    assert_eq!(inside, INSIDE_ROUTED_PLAY1, "band 0: in-handler calls");
    assert_eq!(
        outside, OUTSIDE_ROUTED_PLAY1,
        "band 0: out-of-handler calls — this is the half the wider-caller row is about"
    );
    let pairs = channel.outside_handler_pairs();
    let want: BTreeMap<(String, String), usize> = OUTSIDE_PAIRS_PLAY1
        .iter()
        .map(|((caller, routed), count)| (((*caller).to_string(), (*routed).to_string()), *count))
        .collect();
    assert_eq!(pairs, want, "band 0: the out-of-handler rows moved");
    for (band, expected) in OUTSIDE_ROUTED_OTHERS {
        let (_, outside) = band_of(band).caller_inside_routed_handler();
        assert_eq!(outside, expected, "{band}: out-of-handler calls");
    }
}

/// No band saw the whole caller set: 6 / 5 / 8 stations, union 9. Pinned as a set
/// size per band plus the union, so neither a shrunken band nor a merged one passes.
#[test]
fn no_band_sees_every_calling_station() {
    let mut union: BTreeSet<String> = BTreeSet::new();
    for (band, expected) in CALLER_STATIONS {
        let stations = band_of(band).caller_stations();
        assert_eq!(
            stations.len(),
            expected,
            "{band}: distinct calling stations"
        );
        union.extend(stations);
    }
    // The sets, not just their sizes: a band whose rows moved to a different
    // station could otherwise keep both its width and its union.
    assert_eq!(
        band_of(BAND_ADVL4).caller_census(),
        map(&CALLERS_ADVL4),
        "advL4: caller census differs from the pinned stations"
    );
    assert_eq!(
        band_of(BAND_FUZZ_LONG).caller_census(),
        map(&CALLERS_FUZZ),
        "fuzz_long: caller census differs from the pinned stations"
    );
    assert_eq!(
        union.len(),
        CALLER_UNION,
        "the three bands' caller sets no longer union to nine stations"
    );
    assert!(
        union.len()
            > CALLER_STATIONS
                .iter()
                .map(|(_, count)| *count)
                .max()
                .unwrap(),
        "the union must be wider than the widest band, or a single band is being \
         read as if it were the set"
    );
}

/// Writes that never reach a kernel entry, per band, recomputed independently of the
/// producer's own counter — and the rival definition pinned next to them so a swap
/// of meaning is a failure rather than a silent re-reading.
#[test]
fn writes_that_never_reach_a_kernel_are_a_band_reading_with_a_named_rival() {
    for (band, expected) in UNFED_WRITES {
        let channel = band_of(band);
        assert_eq!(
            channel.unfed_writes(),
            expected,
            "{band}: writes that no kernel row names"
        );
        assert_eq!(
            usize::try_from(channel.meta.counts["unfedWrites"]).unwrap(),
            expected,
            "{band}: this reader's count no longer agrees with the producer's counter"
        );
        let used_non_zero: BTreeSet<u64> = channel
            .kernels
            .iter()
            .filter(|row| row.dist > 0)
            .map(|row| row.source_write)
            .collect();
        let rival = channel
            .writes
            .iter()
            .filter(|row| !used_non_zero.contains(&row.ordinal))
            .count();
        let rival_wanted = UNFED_BY_NONZERO_READ
            .iter()
            .find(|(name, _)| *name == band)
            .map(|(_, count)| *count)
            .unwrap();
        assert_eq!(rival, rival_wanted, "{band}: the rival definition moved");
        assert!(
            rival > expected,
            "{band}: the two definitions cannot coincide while early-returning \
             kernel rows still read their cell"
        );
    }
}

/// The prose reading of "unfed" — no later kernel entry on the same slot — measured as
/// its own quantity. It is strictly smaller than both pinned readings on every band,
/// so nobody can quote 8/4/8 as `unfedWrites` or quote 64/60/46 for that sentence. The
/// frame口径 is also shown not to matter here, so it cannot be blamed later.
#[test]
fn no_later_kernel_entry_is_a_third_reading_not_a_renaming_of_unfed() {
    for (band, expected) in NO_LATER_KERNEL_CALL {
        let channel = band_of(band);
        let by_frame = channel.writes_with_no_later_kernel_call(|row| row.frame);
        assert_eq!(
            by_frame, expected,
            "{band}: writes with no later kernel entry on their slot"
        );
        let by_kernel_frame = channel.writes_with_no_later_kernel_call(|row| row.kernel_frame);
        assert_eq!(
            by_kernel_frame, by_frame,
            "{band}: this reading changed with the frame口径, so the count is not \
             the quantity it claims to be"
        );
        let named = UNFED_WRITES
            .iter()
            .find(|(name, _)| *name == band)
            .map(|(_, count)| *count)
            .unwrap();
        assert!(
            by_frame < named,
            "{band}: a slot is entered again long after almost every write, so this \
             reading must stay below 'no kernel row names it'"
        );
        let unfed_producer = usize::try_from(channel.meta.counts["unfedWrites"]).unwrap();
        assert_ne!(
            by_frame, unfed_producer,
            "{band}: the prose reading now equals the producer counter, which is the \
             one thing P5b99 ① asserted about it — if they ever agree by coincidence, \
             that has to be a deliberate re-reading, not an accident"
        );
    }
}

/// Reuse peaks, per **write** (shared definition), with the per-consecutive-run
/// rival pinned beside it. The rival is strictly smaller on every occupied slot of
/// every band, which is the difference in writing: a load is reused across the
/// whole journey, not across one unbroken run of entries.
#[test]
fn reuse_peaks_are_counted_per_write_and_not_per_consecutive_run() {
    for (band, expected) in REUSE_PEAK {
        let channel = band_of(band);
        assert_eq!(
            channel.reuse_peak_per_slot(),
            peak_map(expected),
            "{band}: per-write reuse peaks"
        );
        let runs = channel.reuse_run_peak_per_slot();
        assert_eq!(
            runs,
            peak_map(peak_rows(band, &REUSE_RUN_PEAK)),
            "{band}: per-run peaks"
        );
        for (slot, peak) in channel.reuse_peak_per_slot() {
            assert!(
                runs[&slot] < peak,
                "{band} slot {slot}: the run definition reached the per-write peak, so \
                 one journey is being read as one run"
            );
        }
    }
}

/// The producer pairs every kernel row to the write its distance came from. Checked
/// from both ends of the same pinned file: the value (`post == d`), the slot, the
/// station, the ordering of the two rows on the merged line, and the page-offset half
/// of their `JSR … = ret − 2` calibre. Zero findings over 3,799 rows on three bands.
///
/// Read the scope note on `RpChannel::pairing_findings` before quoting this: it is
/// one producer's output agreeing with itself, not a second instrument, and the
/// ordinals it orders are **sparse by design** because the rows were cut out of a
/// merged event line.
#[test]
fn every_kernel_row_pairs_with_the_write_it_names() {
    for (band, expected) in KERNELS {
        let channel = band_of(band);
        assert_eq!(channel.kernels.len(), expected, "{band}: kernel rows");
        let findings = channel.pairing_findings();
        assert!(
            findings.is_empty(),
            "{band}: {} of {} kernel rows do not close against the write they name: {:?}",
            findings.len(),
            expected,
            &findings[..findings.len().min(5)]
        );
    }
}

/// Each band states its own frame budget and the stream its rows were cut from. Both
/// are readings of how the tape was run, not properties of this crate.
#[test]
fn each_band_states_its_own_budget_and_source_stream() {
    for (band, tape, budget, stream, stream_sha) in BAND_META {
        let meta = &band_of(band).meta;
        assert_eq!(meta.tape, tape, "{band}: the meta names another tape");
        assert_eq!(meta.budget, budget, "{band}: their frame budget");
        assert_eq!(
            meta.src_schema, stream,
            "{band}: rows are cut from this stream"
        );
        assert_eq!(
            meta.src_sha, stream_sha,
            "{band}: the stream these rows were cut from is not the pinned one"
        );
    }
}
