//! The byte that arms `ph$0826e`'s two-way choice, read off the forensic line's
//! `dd2-bf-chan/v1` (their P5b101, remote `a4c0f3b`) instead of quoted.
//!
//! Contract item `A-7` says which write put `d == 5` in the cell and stops there; the
//! note beside it said the `8` branch was **not sampled** in band 0. That note was the
//! weak half: absence of a sample says nothing about whether the branch could fire.
//! This suite upgrades it to a **domain** claim computed here — across three bands the
//! seven cells `$00BF..$00C5` all enter the recording at the boot fill `0xFF` and are
//! ever written only `0/1/2/3/30`, so `0x0f` is not a value any of them can hold at any
//! instant between two recorded writes.
//!
//! What this does **not** buy:
//! * it is not a claim that the branch is unreachable code — it is reachable, and the
//!   `8` branch may well fire on a band nobody has recorded;
//! * it is not about *who makes the station run* — `R-MOVE-2`/`R-MOVE-3` stay unnamed
//!   and nothing here reaches `Game::tick()`;
//! * by the producer's own caliber `pokes` bypass this channel, so every statement here
//!   is about baseline recordings, not about intervention runs;
//! * `255` in the domain is the fill value seen before a cell's first write, not a value
//!   the program wrote.
//!
//! The station is one row short of a "station implies constant value" story, and that
//! is the point of pinning the domain: `ph$0826e` statically writes 5 **or** 8.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::OnceLock;

use double_dragon_ii::bf_branch::{
    BfChannel, BAND_ADVL4, BAND_FUZZ_LONG, BAND_PLAY1, BF_CHANNEL_SCHEMA, BRANCH_ARM_VALUE,
    SCAN_GATE_ARMED_CELL, SCAN_GATE_ARMED_SAMPLE, SCAN_GATE_ARM_VALUE_SAMPLES,
    SCAN_GATE_C1_WRITERS, SCAN_GATE_DOMAIN_FRAMES, SCAN_GATE_FIRST_ARM_VALUE,
};

/// Identity pins: band, sha256 of the file, its byte count. Identity, not correctness —
/// `golden-manifest.sha256.txt` carries the same pin plus the claim sentence.
const FILE_ID: [(&str, &str, u64); 3] = [
    (
        BAND_PLAY1,
        "3e250d47387c8208c2348a32d9973f699919d43a60e62913260fd56a41fc0f3a",
        3_878,
    ),
    (
        BAND_ADVL4,
        "447a6976532617c9600ca8951a73c13002f501607149cb339ffaa7de78c14c1a",
        4_719,
    ),
    (
        BAND_FUZZ_LONG,
        "2805486ea3412f018f72e06eb82b5f457101fedeefb5dd3f64af81e2f46bbba9",
        4_369,
    ),
];

/// Rows and distinct stations per band, pinned by name.
const ROWS: [(&str, usize, usize); 3] = [
    (BAND_PLAY1, 12, 6),
    (BAND_ADVL4, 16, 8),
    (BAND_FUZZ_LONG, 14, 8),
];

/// ★ The whole point of the batch, per band: every byte the branch-input family can
/// hold during the recording. advL4 carries one value the other two never show, which is
/// why this is pinned band by band and not as one merged set.
const DOMAIN: [(&str, &[u8]); 3] = [
    (BAND_PLAY1, &[0, 1, 2, 30, 255]),
    (BAND_ADVL4, &[0, 1, 2, 3, 30, 255]),
    (BAND_FUZZ_LONG, &[0, 1, 2, 30, 255]),
];

/// `srcSchema` and `srcSha` per band: what stream these rows were cut out of.
const SRC: [(&str, &str, &str); 3] = [
    (
        BAND_PLAY1,
        "dd2-bf-stream/v1",
        "38bb740d7d2bb4ffb726126995d40ce8b8613454a4ce71f1e69800fab64b5f67",
    ),
    (
        BAND_ADVL4,
        "dd2-bf-stream/v1",
        "c3ba7c01209f54e41ffbaed82eeed3c5a36cbae2da1f7c3394015ff57b373c20",
    ),
    (
        BAND_FUZZ_LONG,
        "dd2-bf-stream/v1",
        "d8b75a0dffe672aca819536bba664c5eba52f7f26e0ee519ebeb60d8a9e3f0b9",
    ),
];

fn band(name: &str) -> &'static BfChannel {
    static CACHE: OnceLock<Vec<(String, BfChannel)>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        vec![
            (
                BAND_PLAY1.to_string(),
                BfChannel::load(&double_dragon_ii::bf_branch::default_bf_channel_play1_path()),
            ),
            (
                BAND_ADVL4.to_string(),
                BfChannel::load(&double_dragon_ii::bf_branch::default_bf_channel_advl4_path()),
            ),
            (
                BAND_FUZZ_LONG.to_string(),
                BfChannel::load(&double_dragon_ii::bf_branch::default_bf_channel_fuzz_long_path()),
            ),
        ]
    });
    all.iter()
        .find(|(band, _)| band == name)
        .map(|(_, channel)| channel)
        .unwrap_or_else(|| panic!("no band {name}"))
}

#[test]
fn each_band_file_is_the_one_the_manifest_pins() {
    for (name, sha, bytes_wanted) in FILE_ID {
        let path = match name {
            BAND_PLAY1 => double_dragon_ii::bf_branch::default_bf_channel_play1_path(),
            BAND_ADVL4 => double_dragon_ii::bf_branch::default_bf_channel_advl4_path(),
            _ => double_dragon_ii::bf_branch::default_bf_channel_fuzz_long_path(),
        };
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(bytes.len() as u64, bytes_wanted, "{name}: byte count");
        assert_eq!(
            double_dragon_ii::golden_audit::sha256_hex(&bytes),
            sha,
            "{name}: file identity moved"
        );
        let channel = band(name);
        assert_eq!(channel.meta.schema, BF_CHANNEL_SCHEMA, "{name}: schema");
        assert_eq!(channel.meta.src_sha.len(), 64, "{name}: src sha shape");
    }
}

#[test]
fn rows_and_stations_close_against_the_producers_own_counters() {
    for (name, rows, stations) in ROWS {
        let channel = band(name);
        assert_eq!(channel.writes.len(), rows, "{name}: row count moved");
        assert_eq!(channel.stations().len(), stations, "{name}: station count");
    }
}

/// The arm value is the only byte the station compares against, so the domain claim is
/// exactly "this byte is absent", band by band.
#[test]
fn no_cell_in_the_family_can_ever_hold_the_branch_arm_value() {
    for (name, wanted) in DOMAIN {
        let channel = band(name);
        let domain: Vec<u8> = channel.value_domain().into_iter().collect();
        assert_eq!(domain, wanted, "{name}: the domain of $00BF..$00C5 moved");
        assert!(
            !domain.contains(&BRANCH_ARM_VALUE),
            "{name}: the value that arms the 8 branch appeared in the family, so the \
             domain leg no longer holds"
        );
    }
    // The bands are not interchangeable: advL4 shows a value the others never do.
    assert_ne!(
        band(BAND_ADVL4).value_domain(),
        band(BAND_PLAY1).value_domain(),
        "if every band's domain were the same set, pinning them per band would be \
         decoration"
    );
}

/// The domain is not a histogram of writes: `0xFF` never gets written anywhere in the
/// family and still belongs to it, because that is what each cell held when the
/// recording reached it. Drop the `pre` half and this goes red while every write-side
/// count stays intact — which is exactly how a "post-only" reading would sneak in.
#[test]
fn the_domain_needs_the_pre_side_not_only_written_values() {
    let channel = band(BAND_PLAY1);
    let posts: BTreeSet<u8> = channel.writes.iter().map(|row| row.post).collect();
    assert!(
        !posts.contains(&0xff),
        "a write of the fill value would make the pre-side leg decorative"
    );
    assert!(
        channel.value_domain().contains(&0xff),
        "0xFF must be in the domain through the cell's first pre, not through a write"
    );
    assert!(
        channel.value_domain().len() > posts.len(),
        "the domain must be wider than the set of written bytes"
    );
}

/// Seven cells, all entering at the fill byte. Without this the domain would rest on
/// the assumption that the family started empty.
#[test]
fn every_cell_of_the_family_enters_the_recording_at_the_fill_value() {
    for (name, _, _) in ROWS {
        let channel = band(name);
        let first = channel.first_pre_per_cell();
        assert_eq!(first.len(), 7, "{name}: the family is $00BF..$00C5");
        for (cell, pre) in &first {
            assert_eq!(*pre, 0xff, "{name}: {cell} did not enter at the fill");
        }
        let cells: Vec<&str> = first.keys().map(String::as_str).collect();
        assert_eq!(
            cells,
            vec!["$00bf", "$00c0", "$00c1", "$00c2", "$00c3", "$00c4", "$00c5"],
            "{name}: cell set"
        );
    }
}

#[test]
fn each_band_names_its_own_source_stream() {
    for (name, schema, sha) in SRC {
        let channel = band(name);
        assert_eq!(channel.meta.src_schema, schema, "{name}: src schema");
        assert_eq!(channel.meta.src_sha, sha, "{name}: source stream changed");
    }
}

// --- refusal legs: the reader's strictness has to be observable -----------------

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "dd2-bf-branch-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Self(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The real file's meta line and first two rows: all a refusal leg needs.
fn head_lines() -> (String, String, String) {
    static HEAD: OnceLock<(String, String, String)> = OnceLock::new();
    HEAD.get_or_init(|| {
        let path = double_dragon_ii::bf_branch::default_bf_channel_play1_path();
        let text = std::fs::read_to_string(&path).expect("read channel");
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        (
            lines.next().expect("meta").to_string(),
            lines.next().expect("row").to_string(),
            lines.next().expect("second row").to_string(),
        )
    })
    .clone()
}

#[test]
#[should_panic(expected = "is not dd2-bf-chan/v1")]
fn a_channel_under_another_schema_stops_the_reader() {
    let (meta, first, second) = head_lines();
    let scratch = Scratch::new("schema");
    let path = scratch.path("wrong-schema.jsonl");
    let meta = meta.replace(BF_CHANNEL_SCHEMA, "dd2-bf-chan/v2");
    std::fs::write(&path, format!("{meta}\n{first}\n{second}\n")).expect("write fixture");
    let _ = BfChannel::load(&path);
}

#[test]
#[should_panic(expected = "meta says 12 writes")]
fn losing_a_row_below_the_published_count_stops_the_reader() {
    let (meta, first, _) = head_lines();
    let scratch = Scratch::new("count");
    let path = scratch.path("one-row.jsonl");
    std::fs::write(&path, format!("{meta}\n{first}\n")).expect("write fixture");
    let _ = BfChannel::load(&path);
}

/// The channel carries a consecutive ordinal, so a row dropped from the middle cannot
/// hide behind a matching total.
#[test]
#[should_panic(expected = "not consecutive")]
fn a_gap_in_the_row_ordinals_stops_the_reader() {
    let (meta, first, second) = head_lines();
    let scratch = Scratch::new("ordinal");
    let path = scratch.path("gap.jsonl");
    let third = second.replace("\"i\":2", "\"i\":3");
    std::fs::write(&path, format!("{meta}\n{first}\n{third}\n")).expect("write fixture");
    let _ = BfChannel::load(&path);
}

/// `cell` and `slot` must say the same thing, or a per-slot reading has no referent.
#[test]
#[should_panic(expected = "does not match slot")]
fn a_cell_label_contradicting_its_slot_stops_the_reader() {
    let (meta, first, second) = head_lines();
    let scratch = Scratch::new("cell");
    let path = scratch.path("bad-cell.jsonl");
    let first = first.replace("\"cell\":\"$00bf\"", "\"cell\":\"$00c0\"");
    std::fs::write(&path, format!("{meta}\n{first}\n{second}\n")).expect("write fixture");
    let _ = BfChannel::load(&path);
}

// ============================== the read leg ==================================
//
// Everything above answers "what can these seven cells hold". The rows below read
// the forensic line's **read** channel (their P5b104, remote `782acda`) and answer
// the half a domain claim cannot: "did a consumer ever see one of these bytes, and
// did it ever see a byte outside them".
//
// Same four limits as above, restated because the new legs invite over-reading: no
// reachability claim (`0x0f` missing from a read set is an observation over three
// recordings), no claim about who makes a consumer run, `pokes` bypass both
// channels, and `dummy` reads are addressing-mode reads that are **not** consumers.

use double_dragon_ii::bf_branch::{
    domain_containment_gaps, join_gaps, value_domain_per_cell, BfReadChannel,
    BF_READ_CHANNEL_SCHEMA, BRANCH_ARM_READ_STATION, CELL_COUNT, READ_ROLE_DATA, READ_ROLE_DUMMY,
    READ_ROLE_PTR,
};

/// Identity pins for the three read-channel files: band, sha256, bytes.
const READ_FILE_ID: [(&str, &str, u64); 3] = [
    (
        BAND_PLAY1,
        "189ec3ab9dedb0e1dd96b2faf16137741ef1b12c1aa77849865f6189a9cea33f",
        14_844,
    ),
    (
        BAND_ADVL4,
        "2aa3a1582e4d71a5c896b039d882155801e08c1f5b020b42bb3961a92c86150d",
        17_380,
    ),
    (
        BAND_FUZZ_LONG,
        "c6d039a78af7c670e57c4f0592bab6717ce3cf21d6be67aa3adfeb9b674ec739",
        15_593,
    ),
];

/// Roster shape per band: station rows, then reads split `data` / `dummy` / `ptr`,
/// then the same split counted by station.
type Roster = [(&'static str, usize, u64, u64, u64, u64, u64, u64); 3];
const ROSTER: Roster = [
    (BAND_PLAY1, 69, 35_478, 17_216, 0, 38, 31, 0),
    (BAND_ADVL4, 82, 24_404, 12_785, 0, 45, 37, 0),
    (BAND_FUZZ_LONG, 74, 20_523, 9_230, 0, 40, 34, 0),
];

/// Reads per cell, every role, index = slot. The zeros are the headline: three of
/// the seven cells are written and read by nobody.
const PER_CELL_READS: [(&str, &[u64]); 3] = [
    (BAND_PLAY1, &[23_275, 0, 18_723, 10_696, 0, 0, 0]),
    (BAND_ADVL4, &[16_475, 0, 13_104, 7_550, 0, 0, 60]),
    (BAND_FUZZ_LONG, &[14_995, 0, 9_374, 5_196, 0, 0, 188]),
];

/// Cells written but never read, per band. Band 0 is the narrowest.
const NEVER_READ: [(&str, &[u8]); 3] = [
    (BAND_PLAY1, &[1, 4, 5, 6]),
    (BAND_ADVL4, &[1, 4, 5]),
    (BAND_FUZZ_LONG, &[1, 4, 5]),
];

/// Values a consumer actually saw, per cell. advL4 is the widest band, so one
/// merged set would overstate band 0 and understate advL4.
/// Band, then the per-cell sets of values a consumer saw.
type ReadValueSets = [(&'static str, &'static [(u8, &'static [u8])]); 3];
const READ_VALUE_SETS: ReadValueSets = [
    (BAND_PLAY1, &[(0, &[0u8]), (2, &[0, 2, 30]), (3, &[2])]),
    (
        BAND_ADVL4,
        &[(0, &[0u8]), (2, &[0, 2, 3, 30]), (3, &[2, 3]), (6, &[30])],
    ),
    (
        BAND_FUZZ_LONG,
        &[(0, &[0u8]), (2, &[0, 2, 30]), (3, &[2]), (6, &[30])],
    ),
];

/// What each cell could hold, cell by cell: its own first `pre` plus its own
/// writes. The last cell shows why this is not the union — on the two longer bands
/// `$00C5` also holds 30, on band 0 it does not.
type CellDomains = [(&'static str, &'static [&'static [u8]]); 3];
const CELL_DOMAINS: CellDomains = [
    (
        BAND_PLAY1,
        &[
            &[0, 255],
            &[0, 1, 255],
            &[0, 2, 30, 255],
            &[0, 2, 255],
            &[0, 255],
            &[0, 255],
            &[0, 255],
        ],
    ),
    (
        BAND_ADVL4,
        &[
            &[0, 255],
            &[0, 1, 255],
            &[0, 2, 3, 30, 255],
            &[0, 2, 3, 255],
            &[0, 255],
            &[0, 255],
            &[0, 30, 255],
        ],
    ),
    (
        BAND_FUZZ_LONG,
        &[
            &[0, 255],
            &[0, 1, 255],
            &[0, 2, 30, 255],
            &[0, 2, 255],
            &[0, 255],
            &[0, 255],
            &[0, 30, 255],
        ],
    ),
];

/// What each cell held when the recording ended.
const FINAL_CELLS: [(&str, &[u8]); 3] = [
    (BAND_PLAY1, &[0, 1, 2, 2, 0, 0, 0]),
    (BAND_ADVL4, &[0, 1, 3, 3, 0, 0, 30]),
    (BAND_FUZZ_LONG, &[0, 1, 2, 2, 0, 0, 30]),
];

/// `ph$08265 lda $bf,X` split by role: reads, then the cells and values of its
/// consumer row, then those of its addressing-mode row. The two rows of one
/// instruction disagree about both the cell and the value.
type ArmRows = [(
    &'static str,
    u64,
    &'static [u8],
    &'static [u8],
    &'static [u8],
    &'static [u8],
); 3];
const ARM_ROWS: ArmRows = [
    (BAND_PLAY1, 10, &[2, 3], &[2], &[0], &[0]),
    (BAND_ADVL4, 18, &[2, 3], &[2], &[0], &[0]),
    (BAND_FUZZ_LONG, 4, &[2, 3], &[2], &[0], &[0]),
];

/// The read stream of each band, and the write stream its `g6` leg names.
const READ_SRC: [(&str, &str, &str); 3] = [
    (
        BAND_PLAY1,
        "1e926ee216693b2d83bfc2993d77eb7a8a5d54d9689722708dc07b8602dd54a2",
        "38bb740d7d2bb4ffb726126995d40ce8b8613454a4ce71f1e69800fab64b5f67",
    ),
    (
        BAND_ADVL4,
        "9054a20187eab38a7a9f8fe36db3f5cf991d5034eadf1df9bfd23aa2bd46fbbb",
        "c3ba7c01209f54e41ffbaed82eeed3c5a36cbae2da1f7c3394015ff57b373c20",
    ),
    (
        BAND_FUZZ_LONG,
        "4c545bfe392180963e3cdd10079a5239dbfafb07bd6f2dc33ffd5e6d438a15db",
        "d8b75a0dffe672aca819536bba664c5eba52f7f26e0ee519ebeb60d8a9e3f0b9",
    ),
];

fn read_band(name: &str) -> &'static BfReadChannel {
    static CACHE: OnceLock<Vec<(String, BfReadChannel)>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        vec![
            (
                BAND_PLAY1.to_string(),
                BfReadChannel::load(&double_dragon_ii::bf_branch::default_bf_read_play1_path()),
            ),
            (
                BAND_ADVL4.to_string(),
                BfReadChannel::load(&double_dragon_ii::bf_branch::default_bf_read_advl4_path()),
            ),
            (
                BAND_FUZZ_LONG.to_string(),
                BfReadChannel::load(&double_dragon_ii::bf_branch::default_bf_read_fuzz_long_path()),
            ),
        ]
    });
    all.iter()
        .find(|(band, _)| band == name)
        .map(|(_, channel)| channel)
        .unwrap_or_else(|| panic!("no read band {name}"))
}

#[test]
fn each_read_channel_file_is_the_one_the_manifest_pins() {
    for (name, sha, bytes_wanted) in READ_FILE_ID {
        let path = match name {
            BAND_PLAY1 => double_dragon_ii::bf_branch::default_bf_read_play1_path(),
            BAND_ADVL4 => double_dragon_ii::bf_branch::default_bf_read_advl4_path(),
            _ => double_dragon_ii::bf_branch::default_bf_read_fuzz_long_path(),
        };
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(bytes.len() as u64, bytes_wanted, "{name}: byte count");
        assert_eq!(
            double_dragon_ii::golden_audit::sha256_hex(&bytes),
            sha,
            "{name}: read channel identity moved"
        );
        let channel = read_band(name);
        assert_eq!(
            channel.meta.schema, BF_READ_CHANNEL_SCHEMA,
            "{name}: schema"
        );
        assert_eq!(channel.meta.tape, name, "{name}: band label");
        assert_eq!(
            channel.meta.window,
            ("$00bf".to_string(), "$00c5".to_string()),
            "{name}: the seven-cell claim is a claim about this window"
        );
    }
}

#[test]
fn the_roster_closes_against_its_own_role_split() {
    for (name, rows, data, dummy, ptr, data_stations, dummy_stations, ptr_stations) in ROSTER {
        let channel = read_band(name);
        assert_eq!(channel.rows.len(), rows, "{name}: roster rows moved");
        assert_eq!(
            channel.summary.station_rows, rows,
            "{name}: sum row disagrees"
        );
        assert_eq!(
            channel.summary.window_reads,
            data + dummy + ptr,
            "{name}: the three roles must account for every read"
        );
        for (role, wanted) in [
            (READ_ROLE_DATA, data),
            (READ_ROLE_DUMMY, dummy),
            (READ_ROLE_PTR, ptr),
        ] {
            assert_eq!(
                channel.summary.role_reads.get(role).copied(),
                Some(wanted),
                "{name}: {role} reads"
            );
            let counted: u64 = channel
                .rows
                .iter()
                .filter(|row| row.role == role)
                .map(|row| row.reads)
                .sum();
            assert_eq!(
                counted, wanted,
                "{name}: rows carrying {role} do not add up"
            );
        }
        for (role, wanted) in [
            (READ_ROLE_DATA, data_stations),
            (READ_ROLE_DUMMY, dummy_stations),
            (READ_ROLE_PTR, ptr_stations),
        ] {
            assert_eq!(
                channel.summary.role_station_rows.get(role).copied(),
                Some(wanted),
                "{name}: {role} stations"
            );
        }
    }
}

/// ★ The seven cells are not one variable. `$00C0`, `$00C3`, `$00C4` are written by
/// the program and read by nobody in any of the three bands, and band 0 adds a
/// fourth (`$00C5` is only ever read on the other two). So quoting the family as a
/// single state — or quoting [`BfChannel::value_domain`] as "the values in use" —
/// overstates what is consumed.
#[test]
fn three_of_the_seven_cells_are_written_but_never_read_in_every_band() {
    for (name, per_cell) in PER_CELL_READS {
        let channel = read_band(name);
        assert_eq!(
            channel.summary.per_cell_reads,
            per_cell.to_vec(),
            "{name}: per-cell reads"
        );
        let wanted = NEVER_READ
            .iter()
            .find(|(band, _)| *band == name)
            .map(|(_, slots)| slots.to_vec())
            .unwrap_or_default();
        assert_eq!(
            channel.never_read_slots(),
            wanted,
            "{name}: never-read cells"
        );
        for slot in channel.never_read_slots() {
            assert!(
                band(name)
                    .writes
                    .iter()
                    .any(|row| row.slot == slot && row.post != row.pre),
                "{name}: cell {slot} is never read but also never written, which would \\
                 make the statement vacuous"
            );
        }
    }
}

#[test]
fn consumed_values_are_read_per_cell_and_are_narrower_than_the_write_domain() {
    for (name, sets) in READ_VALUE_SETS {
        let channel = read_band(name);
        let domain = value_domain_per_cell(band(name));
        assert_eq!(domain.len(), CELL_COUNT, "{name}: one domain per cell");
        for (slot, wanted) in sets {
            let seen: Vec<u8> = channel.data_values_at(*slot).into_iter().collect();
            assert_eq!(
                seen,
                wanted.to_vec(),
                "{name}: values consumed at cell {slot}"
            );
            assert!(
                seen.len() < domain[usize::from(*slot)].len(),
                "{name}: cell {slot} consumed everything it can hold, so the consumer \\
                 leg would add nothing to the domain leg"
            );
        }
        for slot in channel.never_read_slots() {
            assert!(
                channel.data_values_at(slot).is_empty(),
                "{name}: a never-read cell reports consumed values"
            );
        }
    }
}

/// ★ The batch's claim: every value any consumer read is a value that **that cell**
/// could hold, band by band and cell by cell — no escape in three bands.
#[test]
fn every_consumed_value_is_inside_its_own_cells_write_domain() {
    for (name, _, _) in READ_FILE_ID {
        let gaps = domain_containment_gaps(band(name), read_band(name));
        assert!(
            gaps.is_empty(),
            "{name}: consumed values outside the domain: {gaps:?}"
        );
    }
}

/// The per-cell domain pinned cell by cell. Without this pin a reader that quietly
/// unioned the seven cells into one set would still satisfy every containment test
/// above, because a union is a superset: the escape list stays empty, and the claim
/// silently weakens from "that cell" to "some cell".
#[test]
fn each_cell_has_its_own_pinned_domain_and_the_union_is_the_band_domain() {
    for (name, cells) in CELL_DOMAINS {
        let domain = value_domain_per_cell(band(name));
        assert_eq!(domain.len(), CELL_COUNT, "{name}: one domain per cell");
        for (slot, wanted) in cells.iter().enumerate() {
            let got: Vec<u8> = domain[slot].iter().copied().collect();
            assert_eq!(got, wanted.to_vec(), "{name}: domain of cell {slot}");
        }
        let union: BTreeSet<u8> = domain.iter().flatten().copied().collect();
        assert_eq!(
            union,
            band(name).value_domain(),
            "{name}: the per-cell domains must add up to the pinned band domain"
        );
        let distinct: BTreeSet<&BTreeSet<u8>> = domain.iter().collect();
        assert!(
            distinct.len() > 2,
            "{name}: if all seven cells shared one domain, comparing per cell would be \
             the same claim as comparing against the union"
        );
    }
}

/// Per-cell on purpose: the same scan shifted by one cell finds escapes, so the
/// empty list above is alignment rather than a union that swallows everything.
#[test]
fn containment_is_per_cell_and_would_fail_against_the_wrong_cell() {
    let channel = read_band(BAND_PLAY1);
    let domain = value_domain_per_cell(band(BAND_PLAY1));
    let mut shifted: Vec<(u8, u8)> = Vec::new();
    for slot in 0..CELL_COUNT {
        let neighbour = (slot + 1) % domain.len();
        for value in channel.data_values_at(u8::try_from(slot).unwrap_or(u8::MAX)) {
            if !domain[neighbour].contains(&value) {
                shifted.push((u8::try_from(slot).unwrap_or(u8::MAX), value));
            }
        }
    }
    assert!(
        !shifted.is_empty(),
        "a shifted comparison that also finds nothing would mean the per-cell reading \\
         is vacuous"
    );
}

/// `0x0f` never reaches a register in any band either. Consumer-side companion to
/// [`no_cell_in_the_family_can_ever_hold_the_branch_arm_value`], with the same
/// limit: three recordings, not a proof about reachability.
#[test]
fn the_branch_arm_value_is_never_consumed_either() {
    for (name, sets) in READ_VALUE_SETS {
        let channel = read_band(name);
        for slot in 0..u8::try_from(CELL_COUNT).unwrap_or(u8::MAX) {
            assert!(
                !channel.data_values_at(slot).contains(&BRANCH_ARM_VALUE),
                "{name}: cell {slot} handed {BRANCH_ARM_VALUE:#04x} to a consumer, so \\
                 the arm could fire on this band"
            );
        }
        assert!(
            !sets.is_empty(),
            "{name}: an empty roster would fake this result"
        );
    }
}

/// Of the bytes the program actually wrote into the family, `1` is the only one no
/// consumer ever read. It goes into `$00C0`, one of the three dead cells, so this
/// says which of the seven bytes are live — never what any of them mean.
#[test]
fn one_byte_is_written_somewhere_and_consumed_nowhere() {
    let bands = [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG];
    let written: BTreeSet<u8> = bands
        .iter()
        .flat_map(|name| band(name).writes.iter().map(|row| row.post))
        .collect();
    let consumed: BTreeSet<u8> = bands
        .iter()
        .flat_map(|name| {
            let channel = read_band(name);
            (0..u8::try_from(CELL_COUNT).unwrap_or(u8::MAX))
                .flat_map(move |slot| channel.data_values_at(slot))
        })
        .collect();
    assert_eq!(
        written.difference(&consumed).copied().collect::<Vec<u8>>(),
        vec![1],
        "which written bytes go unconsumed is a reading, and it moves when a band moves"
    );
    assert!(
        !consumed.contains(&0xff),
        "the fill byte was never consumed either, so the domain's pre-side value is not \\
         a live input"
    );
}

#[test]
fn the_arm_station_keeps_its_two_roles_apart() {
    for (name, reads, data_cells, data_values, dummy_cells, dummy_values) in ARM_ROWS {
        let channel = read_band(name);
        let data = channel
            .station(BRANCH_ARM_READ_STATION, READ_ROLE_DATA)
            .unwrap_or_else(|| panic!("{name}: the arm station has no consumer row"));
        let dummy = channel
            .station(BRANCH_ARM_READ_STATION, READ_ROLE_DUMMY)
            .unwrap_or_else(|| panic!("{name}: the arm station has no addressing-mode row"));
        assert_eq!(data.reads, reads, "{name}: arm-station reads");
        assert_eq!(
            dummy.reads, reads,
            "{name}: zp,X issues one ancillary read per data read"
        );
        assert_eq!(
            data.cells.keys().copied().collect::<Vec<u8>>(),
            data_cells.to_vec(),
            "{name}: cells the branch input came from"
        );
        assert_eq!(
            dummy.cells.keys().copied().collect::<Vec<u8>>(),
            dummy_cells.to_vec(),
            "{name}: the ancillary read lands on the un-indexed operand address"
        );
        let seen: Vec<u8> = data.values.keys().copied().collect();
        assert_eq!(
            seen,
            data_values.to_vec(),
            "{name}: value the branch actually saw"
        );
        assert_eq!(
            dummy.values.keys().copied().collect::<Vec<u8>>(),
            dummy_values.to_vec(),
            "{name}: value the discarded read saw"
        );
        assert_eq!(
            data.routine, "slot_timer_preset_825c",
            "{name}: host routine"
        );
        assert!(
            data.cells != dummy.cells && data.values != dummy.values,
            "{name}: merging the two roles would report the branch input as the wrong \\
             cell and the wrong value"
        );
        assert!(
            !seen.contains(&BRANCH_ARM_VALUE),
            "{name}: the arm station saw the arming value"
        );
    }
}

#[test]
fn no_cell_is_ever_consumed_as_a_pointer_byte() {
    for (name, _, _) in READ_FILE_ID {
        let channel = read_band(name);
        assert_eq!(
            channel.summary.role_reads.get(READ_ROLE_PTR).copied(),
            Some(0),
            "{name}: pointer reads would mean these cells are address bytes"
        );
        assert_eq!(
            channel
                .summary
                .role_station_rows
                .get(READ_ROLE_PTR)
                .copied(),
            Some(0),
            "{name}: pointer stations"
        );
        assert!(
            channel.rows.iter().all(|row| row.role != READ_ROLE_PTR),
            "{name}: a ptr row appeared, so this has to become a reading rather than an \\
             absence"
        );
    }
}

#[test]
fn both_legs_agree_they_describe_the_same_recording() {
    for (name, read_src, write_src) in READ_SRC {
        let channel = read_band(name);
        assert_eq!(
            channel.meta.src_schema, "dd2-bfread-stream/v2",
            "{name}: read stream schema"
        );
        assert_eq!(
            channel.meta.src_sha, read_src,
            "{name}: read stream changed"
        );
        assert_eq!(
            channel.summary.write_channel_src_sha, write_src,
            "{name}: the read channel points at a different write stream"
        );
        let gaps = join_gaps(band(name), channel);
        assert!(gaps.is_empty(), "{name}: the two legs disagree: {gaps:?}");
        let wanted = FINAL_CELLS
            .iter()
            .find(|(band, _)| *band == name)
            .map(|(_, cells)| cells.to_vec())
            .unwrap_or_default();
        assert_eq!(channel.summary.final_cells, wanted, "{name}: final state");
        assert_eq!(channel.summary.na, 0, "{name}: unattributed reads");
        assert_eq!(
            channel.summary.window_pokes, 0,
            "{name}: bus-bypassing writes"
        );
        assert_eq!(
            channel.summary.value_line_miss, 0,
            "{name}: reads that missed the write value line"
        );
        assert_eq!(
            channel.summary.value_line_checks, channel.summary.role_reads[READ_ROLE_DATA],
            "{name}: every data read is checked against the write value line"
        );
    }
}

/// Positive control for the join. Every pinned band agrees with its own write
/// channel, which is exactly why "the two legs describe one recording" cannot be
/// witnessed by agreement alone: pair the two channels that do not belong together
/// and the reader has to say so, naming both fields. Deleting either half of
/// [`join_gaps`] stays invisible without this.
#[test]
fn pairing_two_different_bands_is_reported_as_a_broken_join() {
    let gaps = join_gaps(band(BAND_PLAY1), read_band(BAND_ADVL4));
    assert_eq!(
        gaps.len(),
        2,
        "a mismatched pair must report the stream sha and the row count: {gaps:?}"
    );
    assert!(
        gaps.iter().any(|gap| gap.contains("names write stream")),
        "the stream leg did not speak: {gaps:?}"
    );
    assert!(
        gaps.iter().any(|gap| gap.contains("write rows")),
        "the row-count leg did not speak: {gaps:?}"
    );
    for (name, _, _) in READ_FILE_ID {
        assert!(
            join_gaps(band(name), read_band(name)).is_empty(),
            "{name}: own pair rejected"
        );
    }
}

// --- read-leg refusal legs ----------------------------------------------------

/// The whole play1 read channel, for legs that need every row present so the
/// earlier consistency checks pass and the one under test is the one that panics.
fn read_channel_text() -> String {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        let path = double_dragon_ii::bf_branch::default_bf_read_play1_path();
        std::fs::read_to_string(&path).expect("read channel")
    })
    .clone()
}

/// The real meta line, the first roster row and the sum row of a read channel.
fn read_head_lines() -> (String, String, String) {
    static HEAD: OnceLock<(String, String, String)> = OnceLock::new();
    HEAD.get_or_init(|| {
        let path = double_dragon_ii::bf_branch::default_bf_read_play1_path();
        let text = std::fs::read_to_string(&path).expect("read channel");
        let lines: Vec<String> = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        (
            lines[0].clone(),
            lines[1].clone(),
            lines[lines.len() - 1].clone(),
        )
    })
    .clone()
}

/// A read channel pointed at another window would make "seven cells" a lie, so the
/// window is checked rather than assumed from the file name.
#[test]
#[should_panic(expected = "is not the 7-cell family")]
fn a_read_channel_over_another_window_stops_the_reader() {
    let (meta, first, sum) = read_head_lines();
    let scratch = Scratch::new("read-window");
    let path = scratch.path("narrow.jsonl");
    let meta = meta.replace("\"$00c5\"", "\"$00c4\"");
    std::fs::write(&path, format!("{meta}\n{first}\n{sum}\n")).expect("write fixture");
    let _ = BfReadChannel::load(&path);
}

/// The three role names are the producer's caliber. A fourth would let an
/// addressing-mode read be relabelled a consumer while every count still closed.
#[test]
#[should_panic(expected = "outside the producer's three-name caliber")]
fn a_role_outside_the_three_names_stops_the_reader() {
    let (meta, first, sum) = read_head_lines();
    let scratch = Scratch::new("read-role");
    let path = scratch.path("fourth-role.jsonl");
    let first = first.replace("\"role\":\"data\"", "\"role\":\"consumer\"");
    std::fs::write(&path, format!("{meta}\n{first}\n{sum}\n")).expect("write fixture");
    let _ = BfReadChannel::load(&path);
}

/// The roster has to add up to the sum row: a drifted station count would shrink the
/// denominator under the containment leg.
#[test]
#[should_panic(expected = "summary counts 35478 data reads")]
fn a_roster_row_disagreeing_with_the_sum_row_stops_the_reader() {
    let (meta, first, sum) = read_head_lines();
    let scratch = Scratch::new("read-sum");
    let path = scratch.path("drift.jsonl");
    let first = first.replace("\"n\":4535", "\"n\":4534");
    std::fs::write(&path, format!("{meta}\n{first}\n{sum}\n")).expect("write fixture");
    let _ = BfReadChannel::load(&path);
}

/// An unattributed window read means the roster is not the whole consumer set, so
/// containment would be measured over a subset that looks complete.
#[test]
#[should_panic(expected = "carry no station")]
fn unattributed_window_reads_stop_the_reader() {
    let scratch = Scratch::new("read-na");
    let path = scratch.path("unattributed.jsonl");
    let text = read_channel_text().replace("\"rNa\":0", "\"rNa\":3");
    std::fs::write(&path, text).expect("write fixture");
    let _ = BfReadChannel::load(&path);
}

/// Both channels describe baseline recordings only. A poke inside the window moves
/// a cell without either leg seeing it, so it stops the reader instead of becoming a
/// footnote.
#[test]
#[should_panic(expected = "bypassed the bus")]
fn writes_that_bypass_the_bus_stop_the_reader() {
    let scratch = Scratch::new("read-pokes");
    let path = scratch.path("poked.jsonl");
    let text = read_channel_text().replace("\"winPokes\":0", "\"winPokes\":2");
    std::fs::write(&path, text).expect("write fixture");
    let _ = BfReadChannel::load(&path);
}

/// An unattributed station would let a consumer hide while every count closed.
#[test]
#[should_panic(expected = "carries no routine")]
fn a_station_without_a_host_routine_stops_the_reader() {
    let (meta, first, sum) = read_head_lines();
    let scratch = Scratch::new("read-rout");
    let path = scratch.path("orphan.jsonl");
    let first = first.replace("\"rout\":\"slot_record_ptrs\"", "\"rout\":null");
    std::fs::write(&path, format!("{meta}\n{first}\n{sum}\n")).expect("write fixture");
    let _ = BfReadChannel::load(&path);
}

// ============ the wide window: what the seven-cell window cuts off ============
//
// The legs above are keyed on seven cells because that is where their producers
// pointed the window. The rows below read their P5b106 wide cut (remote
// `285c648`, `$00BF..$00CF`) and keep that distinction honest: "seven" is a window,
// not the size of the family.
//
// Restated limits, because wide-window numbers invite exactly the wrong reading:
// * nothing here says what `$00C7..` *means*. Their ruling is storage identity
//   plus two indexing views; an indexing view is not a domain, and no name follows
//   from it (`R-MOVE-2`/`R-MOVE-3` stay unnamed, `Game::tick()` untouched);
// * `$00C6` reading zero on advL4 is an observation over three recordings, not a
//   statement that no band ever reads it;
// * this file is cut from a **third** stream (`dd2-c1wide-stream/v1`), so no frame
//   or ordinal in it may be joined to either narrow channel;
// * `winPokes` is checked at load, so all of it is baseline recordings only.

use double_dragon_ii::bf_branch::{
    default_c1_identity_advl4_path, default_c1_identity_fuzz_long_path,
    default_c1_identity_play1_path, narrow_window_gaps, C1IdentityWindow, C1_IDENTITY_SCHEMA,
    CELL_BASE, FIRST_WIDE_ONLY_SLOT, WIDE_CELL_COUNT,
};

/// Identity pins for the three wide-window files: band, sha256, bytes.
const WIDE_FILE_ID: [(&str, &str, u64); 3] = [
    (
        BAND_PLAY1,
        "2187696e3a231084669ab2ba75ac67a96e0f9fff027ef3873fcb7bbfbe0c10f5",
        42_834,
    ),
    (
        BAND_ADVL4,
        "3b4b1265f694d2e2c521f103fd236e83fd45e59e5fdbf7bacab11d334455c4ee",
        55_836,
    ),
    (
        BAND_FUZZ_LONG,
        "2dcfffc567c9b1516cadc0ea9359bfd0aebfac3741cc73473fd87bda103d0dd1",
        50_198,
    ),
];

/// The ten extension cells in order (`$00C6..$00CF`): reads, then writes. advL4 is
/// the band where `$00C6` reads nothing, which is why this is pinned per band.
type ExtTally = [(&'static str, &'static [u64], &'static [u64]); 3];
const EXT_TALLY: ExtTally = [
    (
        BAND_PLAY1,
        &[170, 14_212, 0, 11_243, 10_527, 0, 0, 0, 170, 0],
        &[1, 1_698, 2, 1_952, 1_740, 2, 2, 2, 1, 2],
    ),
    (
        BAND_ADVL4,
        &[0, 13_526, 0, 7_671, 7_292, 0, 0, 120, 0, 3],
        &[1, 1_902, 2, 1_641, 1_428, 2, 2, 3, 1, 7],
    ),
    (
        BAND_FUZZ_LONG,
        &[214, 9_706, 0, 6_342, 5_783, 0, 0, 376, 214, 3],
        &[1, 1_186, 2, 1_164, 973, 2, 2, 3, 1, 6],
    ),
];

/// `$00C6` — the cell right past the narrow window: reads and writes per band. Every
/// read of it is a `data` read, so a consumer really did see this cell.
type C6Tally = [(&'static str, u64, u64); 3];
const C6_TALLY: C6Tally = [
    (BAND_PLAY1, 170, 1),
    (BAND_ADVL4, 0, 1),
    (BAND_FUZZ_LONG, 214, 1),
];

/// The X-register histogram of the `$c1,X` / `$c2,X` stations. Two keys only, in
/// every band: the family that lands on `$C1`/`$C2` never indexes further.
type FamilyX = [(&'static str, u64, u64); 3];
const FAMILY_X: FamilyX = [
    (BAND_PLAY1, 6_902, 7_020),
    (BAND_ADVL4, 4_672, 5_396),
    (BAND_FUZZ_LONG, 3_304, 3_092),
];

/// What the wide cut restates about the narrow window (its own `g4`) plus its own
/// wide totals: reads inside the window, roster rows it saw, write rows it saw,
/// wide reads, wide writes. These are the numbers [`narrow_window_gaps`] reconciles
/// against the files this crate pins — not against a remembered number.
type Reconcile = [(&'static str, u64, u64, u64, u64, u64); 3];
const RECONCILE: Reconcile = [
    (BAND_PLAY1, 52_694, 69, 12, 89_016, 5_414),
    (BAND_ADVL4, 37_189, 82, 16, 65_801, 5_005),
    (BAND_FUZZ_LONG, 29_753, 74, 14, 52_391, 3_354),
];

fn wide_band(name: &str) -> &'static C1IdentityWindow {
    static CACHE: OnceLock<Vec<(String, C1IdentityWindow)>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        vec![
            (
                BAND_PLAY1.to_string(),
                C1IdentityWindow::load(&default_c1_identity_play1_path()),
            ),
            (
                BAND_ADVL4.to_string(),
                C1IdentityWindow::load(&default_c1_identity_advl4_path()),
            ),
            (
                BAND_FUZZ_LONG.to_string(),
                C1IdentityWindow::load(&default_c1_identity_fuzz_long_path()),
            ),
        ]
    });
    all.iter()
        .find(|(band, _)| band == name)
        .map(|(_, wide)| wide)
        .unwrap_or_else(|| panic!("no wide band {name}"))
}

/// The play1 wide file's meta line, its first `ext` row and its `sum` row.
fn wide_head_lines() -> (String, String, String) {
    static HEAD: OnceLock<(String, String, String)> = OnceLock::new();
    HEAD.get_or_init(|| {
        let path = default_c1_identity_play1_path();
        let text = std::fs::read_to_string(&path).expect("wide cut");
        let lines: Vec<String> = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        let first_ext = lines
            .iter()
            .find(|line| line.contains("\"t\":\"ext\""))
            .cloned()
            .expect("an ext row");
        (lines[0].clone(), first_ext, lines[lines.len() - 1].clone())
    })
    .clone()
}

/// A whole wide file, for legs that mutate a counter in the sum row.
fn wide_text() -> String {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| {
        let path = default_c1_identity_play1_path();
        std::fs::read_to_string(&path).expect("wide cut")
    })
    .clone()
}

/// Patches one row of the real play1 wide file, keeping every other row intact so
/// the counter cross-checks pass and the leg under test is the one that panics.
fn load_patched_wide(tag: &str, find: &str, replace: &str) -> C1IdentityWindow {
    let scratch = Scratch::new(tag);
    let path = scratch.path("wide.jsonl");
    let text = wide_text();
    assert!(
        text.contains(find),
        "fixture anchor {find:?} is not in the pinned file"
    );
    std::fs::write(&path, text.replacen(find, replace, 1)).expect("write fixture");
    C1IdentityWindow::load(&path)
}

#[test]
fn each_wide_window_file_is_the_one_the_manifest_pins() {
    for (name, sha, bytes_wanted) in WIDE_FILE_ID {
        let path = match name {
            BAND_PLAY1 => default_c1_identity_play1_path(),
            BAND_ADVL4 => default_c1_identity_advl4_path(),
            _ => default_c1_identity_fuzz_long_path(),
        };
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(bytes.len() as u64, bytes_wanted, "{name}: bytes");
        assert_eq!(
            double_dragon_ii::golden_audit::sha256_hex(&bytes),
            sha,
            "{name}: wide cut identity moved"
        );
        assert_eq!(wide_band(name).schema, C1_IDENTITY_SCHEMA, "{name}: schema");
    }
}

/// The extension rows are exactly the complement of the seven-cell window: ten
/// cells, ascending, each label matching its slot. If a producer ever ships a wide
/// cut that overlaps the narrow window, a caller must not be able to sum the two.
#[test]
fn the_wide_window_starts_where_the_seven_cells_end() {
    for (name, _, _) in &EXT_TALLY {
        let wide = wide_band(name);
        assert_eq!(
            wide.ext.len() + CELL_COUNT,
            WIDE_CELL_COUNT,
            "{name}: extension plus window"
        );
        for (step, cell) in wide.ext.iter().enumerate() {
            let wanted = FIRST_WIDE_ONLY_SLOT + u8::try_from(step).unwrap_or(u8::MAX);
            assert_eq!(cell.slot, wanted, "{name}: ext slot order");
            assert_eq!(
                usize::from(cell.cell),
                usize::from(CELL_BASE) + usize::from(wanted),
                "{name}: cell label for slot {wanted}"
            );
        }
        assert_eq!(
            wide.final_cells.len(),
            WIDE_CELL_COUNT,
            "{name}: final cells"
        );
        assert!(
            wide.cell(FIRST_WIDE_ONLY_SLOT - 1).is_none(),
            "{name}: a cell inside the window must not appear as an extension row"
        );
    }
}

#[test]
fn the_extension_cells_are_counted_cell_by_cell() {
    for (name, reads, writes) in &EXT_TALLY {
        let wide = wide_band(name);
        for (step, (read, write)) in reads.iter().zip(writes.iter()).enumerate() {
            let slot = FIRST_WIDE_ONLY_SLOT + u8::try_from(step).unwrap_or(u8::MAX);
            let cell = wide
                .cell(slot)
                .unwrap_or_else(|| panic!("{name}: no extension cell at slot {slot}"));
            assert_eq!(cell.reads, *read, "{name}: slot {slot} reads");
            assert_eq!(cell.writes, *write, "{name}: slot {slot} writes");
        }
        let stated_reads: u64 = reads.iter().sum();
        let stated_writes: u64 = writes.iter().sum();
        assert_eq!(wide.ext_reads, stated_reads, "{name}: extR");
        assert_eq!(wide.ext_writes, stated_writes, "{name}: extW");
    }
}

/// ★ The reason this batch exists. `$00C6` is read — and read by a consumer, not
/// just touched by an addressing mode — on two of the three bands, while the
/// seven-cell window that every claim above is keyed on stops one cell short of it.
/// So "written but never read" from [`BfReadSummary`] is a **within-window**
/// reading and cannot be quoted as "this byte is dead".
#[test]
fn the_read_side_reaches_the_cell_past_the_window() {
    for (name, reads, writes) in &C6_TALLY {
        let wide = wide_band(name);
        let cell = wide
            .cell(FIRST_WIDE_ONLY_SLOT)
            .unwrap_or_else(|| panic!("{name}: $00C6 missing from the wide cut"));
        assert_eq!(cell.reads, *reads, "{name}: $00C6 reads");
        assert_eq!(
            cell.data_reads(),
            *reads,
            "{name}: $00C6 reads are consumer reads"
        );
        assert_eq!(cell.writes, *writes, "{name}: $00C6 writes");
        assert!(
            wide.narrow_reads > 0,
            "{name}: the seven cells inside the window are read as well"
        );
    }
}

/// Two cells, one read count, per band: their note says the same station indexes
/// several tables with the same register value, so the `$00C6` landing and the
/// `$00CE` landing move together. The counts are equal in all three bands — the
/// mechanism is theirs, the equality is recomputed here.
#[test]
fn the_cell_past_the_window_moves_with_one_cell_further_out() {
    for (name, _, _) in &C6_TALLY {
        let wide = wide_band(name);
        let c6 = wide.cell(FIRST_WIDE_ONLY_SLOT).expect("$00C6").reads;
        let ce = wide.cell(15).expect("$00CE").reads;
        assert_eq!(c6, ce, "{name}: $00C6 and $00CE read counts");
    }
}

/// Their family reading, recomputed: the `$c1,X` / `$c2,X` stations only ever run
/// with X in {0,1}. A third key would mean that family left `$C1`/`$C2`, and the
/// reader refuses that file rather than widening silently (see the refusal leg).
#[test]
fn the_index_family_never_leaves_two_cells() {
    for (name, x0, x1) in &FAMILY_X {
        let wide = wide_band(name);
        let keys: Vec<u8> = wide.family_index_reg.keys().copied().collect();
        assert_eq!(keys, vec![0, 1], "{name}: X-register keys");
        assert_eq!(wide.family_index_reg[&0], *x0, "{name}: X=0 executions");
        assert_eq!(wide.family_index_reg[&1], *x1, "{name}: X=1 executions");
    }
}

/// Reconciliation, recomputed against the files rather than against a remembered
/// number: the wide cut's own statement about the narrow window has to match the
/// narrow channels' own counts, and its wide totals have to be narrow plus
/// extension. Empty gaps in every band — and see the positive control below for
/// why that agreement alone is not the witness.
#[test]
fn the_wide_window_agrees_with_the_two_narrow_channels() {
    for (name, narrow_reads, stations, write_rows, wide_reads, wide_writes) in &RECONCILE {
        let wide = wide_band(name);
        assert_eq!(wide.narrow_reads, *narrow_reads, "{name}: rOld");
        assert_eq!(wide.narrow_station_rows, *stations, "{name}: p104Stations");
        assert_eq!(wide.narrow_write_rows, *write_rows, "{name}: p101Writes");
        assert_eq!(wide.wide_reads, *wide_reads, "{name}: rReads");
        assert_eq!(wide.wide_writes, *wide_writes, "{name}: wWrites");
        let gaps = narrow_window_gaps(wide, read_band(name), band(name));
        assert!(
            gaps.is_empty(),
            "{name}: reconciliation disagreements {gaps:?}"
        );
    }
}

/// Positive control for the leg above. All three bands reconcile with their own
/// narrow channels, so "they agree" cannot be witnessed by agreement: cross the
/// bands and the function has to say so, naming the fields.
///
/// The needle list names **one sentence per leg**, not one sentence per theme:
/// `was read` is the per-cell read leg and `ends at` is the final-value leg, so a
/// caller that dropped either of those loops reddens this test even though the
/// crossed pair still speaks about the tape and the row counts.
#[test]
fn pairing_a_wide_cut_with_another_bands_narrow_channels_is_reported() {
    let gaps = narrow_window_gaps(
        wide_band(BAND_ADVL4),
        read_band(BAND_PLAY1),
        band(BAND_PLAY1),
    );
    assert!(
        gaps.len() >= 4,
        "a crossed pair must speak about tape, reads, roster rows, write rows and the totals: {gaps:?}"
    );
    for needle in [
        "wide cut is",
        "counts",
        "roster rows",
        "write rows",
        "was read",
        "ends at",
    ] {
        assert!(
            gaps.iter().any(|gap| gap.contains(needle)),
            "{needle:?} did not speak: {gaps:?}"
        );
    }
}

// --- wide-window refusal legs -------------------------------------------------

/// A wide cut that is not `$00BF..$00CF` would make the ten extension rows mean
/// something else, so the window is checked and not inferred from the row count.
#[test]
#[should_panic(expected = "is not the 17-cell wide cut")]
fn a_wide_cut_over_another_window_stops_the_reader() {
    let (meta, ext, sum) = wide_head_lines();
    let meta = meta.replace("\"$00cf\"", "\"$00ce\"");
    let scratch = Scratch::new("wide-window");
    let path = scratch.path("narrow.jsonl");
    std::fs::write(&path, format!("{meta}\n{ext}\n{sum}\n")).expect("write fixture");
    let _ = C1IdentityWindow::load(&path);
}

/// The ten extension rows have to be the contiguous complement of the window. A
/// skipped cell would silently shrink whatever a caller sums over "outside".
#[test]
#[should_panic(expected = "not the ascending complement of the window")]
fn an_extension_row_skipping_a_cell_stops_the_reader() {
    let text = wide_text().replacen(
        "\"cell\":\"$00c9\",\"slot\":10",
        "\"cell\":\"$00ca\",\"slot\":11",
        1,
    );
    let scratch = Scratch::new("wide-slot");
    let path = scratch.path("gap.jsonl");
    std::fs::write(&path, text).expect("write fixture");
    let _ = C1IdentityWindow::load(&path);
}

/// Slot and address label have to agree, or "slot 7" stops meaning `$00C6`.
#[test]
#[should_panic(expected = "does not sit at slot")]
fn an_extension_label_disagreeing_with_its_slot_stops_the_reader() {
    let _ = load_patched_wide(
        "wide-label",
        "\"cell\":\"$00c6\",\"slot\":7",
        "\"cell\":\"$00c7\",\"slot\":7",
    );
}

/// The role split on an extension cell has to close against its read count: an
/// unlabelled read would be a consumer nobody classified.
#[test]
#[should_panic(expected = "but its")]
fn an_extension_role_split_that_does_not_close_stops_the_reader() {
    let _ = load_patched_wide(
        "wide-split",
        "\"cell\":\"$00c7\",\"slot\":8,\"r\":14212",
        "\"cell\":\"$00c7\",\"slot\":8,\"r\":14211",
    );
}

/// The wide cut checked its own reads against the wide write value line. A miss
/// means the two streams it cut are not one run, and every reconciliation leg below
/// would then be comparing a roster against a stream it does not describe.
#[test]
#[should_panic(expected = "missed the write value line")]
fn wide_window_value_line_misses_stop_the_reader() {
    let _ = load_patched_wide("wide-miss", "\"miss\":0", "\"miss\":4");
}

/// The sum row's extension totals have to match the rows: they are what every
/// "wide minus narrow" subtraction below relies on.
#[test]
#[should_panic(expected = "extension reads, ext rows carry")]
fn wide_extension_read_totals_drifting_from_the_rows_stop_the_reader() {
    let _ = load_patched_wide("wide-extr", "\"extR\":36322", "\"extR\":36321");
}

#[test]
#[should_panic(expected = "extension writes, ext rows carry")]
fn wide_extension_write_totals_drifting_from_the_rows_stop_the_reader() {
    let _ = load_patched_wide("wide-extw", "\"extW\":5402", "\"extW\":5401");
}

/// The witness pairs back the "values cross families" claim they make; a file whose
/// sum row over-counts them has lost rows on the way out.
#[test]
#[should_panic(expected = "witness pairs, file carries")]
fn a_wide_cut_losing_witness_rows_stops_the_reader() {
    let _ = load_patched_wide("wide-wit", "\"witPairs\":66", "\"witPairs\":65");
}

/// Every roster row has to say whether it read or wrote. A third direction would be
/// counted into neither column while still landing in the per-cell totals.
#[test]
#[should_panic(expected = "neither r nor w")]
fn a_roster_row_without_a_direction_stops_the_reader() {
    let _ = load_patched_wide(
        "wide-dir",
        "\"txt\":\"sta $0,X\",\"dir\":\"w\"",
        "\"txt\":\"sta $0,X\",\"dir\":\"q\"",
    );
}

/// A roster row's cell list has to account for its own count, otherwise the per-cell
/// aggregation the reconciliation uses is built on a partial row.
#[test]
#[should_panic(expected = "across its cells")]
fn a_roster_row_whose_cells_do_not_account_for_its_count_stops_the_reader() {
    let _ = load_patched_wide(
        "wide-ring",
        "\"txt\":\"sta $0,X\",\"dir\":\"w\",\"role\":null,\"n\":17",
        "\"txt\":\"sta $0,X\",\"dir\":\"w\",\"role\":null,\"n\":16",
    );
}

/// An extension cell that simply vanished would shrink every "outside the window"
/// denominator, so the ten rows are counted, not assumed.
#[test]
#[should_panic(expected = "the complement of the 7-cell window is 10")]
fn a_wide_cut_missing_an_extension_cell_stops_the_reader() {
    let text = wide_text();
    let dropped = text.replacen(
        "{\"t\":\"ext\",\"cell\":\"$00cf\",\"slot\":16,\"r\":0,\"w\":2,\"data\":0,\"dummy\":0,\"ptr\":0}\n",
        "",
        1,
    );
    assert_ne!(dropped, text, "fixture anchor for the $00CF row");
    let scratch = Scratch::new("wide-drop");
    let path = scratch.path("short.jsonl");
    std::fs::write(&path, dropped).expect("write fixture");
    let _ = C1IdentityWindow::load(&path);
}

/// Baseline only: a write that bypassed the bus moves a cell that no channel saw.
#[test]
#[should_panic(expected = "bypassed the bus inside the wide window")]
fn wide_window_pokes_stop_the_reader() {
    let _ = load_patched_wide("wide-pokes", "\"winPokes\":0", "\"winPokes\":3");
}

/// The family roster has to add up: a stated site count above the rows carried
/// means rows were dropped somewhere between producer and file.
#[test]
#[should_panic(expected = "family sites, file carries")]
fn a_wide_cut_losing_family_rows_stops_the_reader() {
    let _ = load_patched_wide("wide-fam", "\"famSites\":125", "\"famSites\":124");
}

/// The whole point of their batch is that the `$c1,X` family stays inside `$C1`/`$C2`.
/// A file where a station ran with X=2 contradicts the reading this crate cites, so
/// it stops here rather than becoming a footnote.
#[test]
#[should_panic(expected = "the two-cell domain reading is stale")]
fn a_family_index_outside_two_cells_stops_the_reader() {
    let _ = load_patched_wide("wide-x", "\"c1xs\":{\"0\":6902", "\"c1xs\":{\"2\":6902");
}

/// An unknown row kind means the producer started emitting something this reader
/// has not read, which is exactly when silent skipping becomes dangerous.
#[test]
#[should_panic(expected = "row kind fam9 is not known to this reader")]
fn an_unknown_row_kind_stops_the_reader() {
    let text = wide_text().replacen("\"t\":\"fam\"", "\"t\":\"fam9\"", 1);
    let scratch = Scratch::new("wide-kind");
    let path = scratch.path("unknown.jsonl");
    std::fs::write(&path, text).expect("write fixture");
    let _ = C1IdentityWindow::load(&path);
}

/// The two cuts also agree **cell by cell** inside the window: the wide cut's own
/// station roster counts the same reads per cell as the p104 roster does. Pinned
/// against [`PER_CELL_READS`] — the same numbers the read-leg claims are keyed on —
/// so the window boundary is the only difference between the two files.
#[test]
fn the_window_is_counted_cell_by_cell_the_same_way_in_both_cuts() {
    for (name, per_cell) in &PER_CELL_READS {
        let wide = wide_band(name);
        for (slot, reads) in per_cell.iter().enumerate() {
            assert_eq!(
                wide.reads_per_cell[slot], *reads,
                "{name}: cell slot {slot} read counts disagree between the two cuts"
            );
        }
    }
}

/// ★ Who reaches past `$00C5`. Exactly one `$bf`-indexed station does, and it is a
/// consumer read of `$00C6`: `ph$0b3cd lda $00bf,Y` with `Y==7`. advL4 has none, so
/// the crossing is pinned station by station and band by band, not asserted as a
/// property of the family in general.
#[test]
fn exactly_one_index_station_reads_past_the_window() {
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        let wide = wide_band(name);
        let stations: Vec<(&str, &str, u8)> = wide
            .index_family_beyond
            .iter()
            .map(|row| (row.station.as_str(), row.text.as_str(), row.slot))
            .collect();
        let reads: Vec<u64> = wide
            .index_family_beyond
            .iter()
            .map(|row| row.reads)
            .collect();
        if name == BAND_ADVL4 {
            assert!(
                stations.is_empty(),
                "{name}: expected no crossing station, got {stations:?}"
            );
            assert!(
                reads.is_empty(),
                "{name}: expected no crossing reads, got {reads:?}"
            );
            continue;
        }
        assert_eq!(
            stations,
            vec![("ph$0b3cd", "lda $00bf,Y", FIRST_WIDE_ONLY_SLOT)],
            "{name}: the station reading past the window moved"
        );
        assert_eq!(reads.len(), 1, "{name}: one crossing read group");
        let expected = if name == BAND_PLAY1 { 170 } else { 214 };
        assert_eq!(reads[0], expected, "{name}: reads of $00C6 by ph$0b3cd");
    }
}

/// The other half of their 勘正, recomputed: the widest *write* row in the wide
/// window is a single station covering all seventeen cells. So any phrasing about
/// "these seven cells being laid out or cleared as a block" is inside a seventeen-cell
/// row, and the seven-cell grouping is only ever a window.
#[test]
fn the_widest_write_row_covers_the_whole_wide_window() {
    for (name, _, _) in &WIDE_FILE_ID {
        let wide = wide_band(name);
        assert_eq!(
            wide.widest_write.station, "ph$1d7fb",
            "{name}: widest write row's station"
        );
        assert_eq!(
            wide.widest_write.text, "sta $0,X",
            "{name}: widest write row's instruction"
        );
        assert_eq!(
            wide.widest_write.cells, WIDE_CELL_COUNT,
            "{name}: the clear row spans the whole wide window, not the seven-cell one"
        );
    }
}

// ============ their P5b107: the decision moment, reconciled ============
//
// Their file answers a question none of the files above asks: for each load station
// inside `$BF..$C5`, was the byte it loaded still inside the window when the station's
// own `CMP` ran, and which way did the branch after that `CMP` go? It is cut from the
// read/compare/branch legs of the recording, while [`C1IdentityWindow`] is cut from a
// window roster — two instruments, so their agreement is evidence and their disagreement
// would be a bug in one of them.
//
// Restated limits, because a file about comparisons invites readings it cannot carry:
// * `taken`/`nTaken` count which way a branch went. Nothing here says what the compared
//   byte guards, and their own batch closed nothing about the branch's landing point —
//   `R-MOVE-2`/`R-MOVE-3` stay unnamed and `Game::tick()` stays unconnected;
// * every count is per band. advL4 has no outside-window load at all, so "the cutoff
//   exists" is not a property of these stations in general;
// * `f` and the stream ordinal in `frMisEv` belong to their stream, so they join nothing
//   of ours — the frame number below is checked against our own golden only to settle a
//   coverage claim, never to pair an event;
// * `sum.clsSha` is a digest of their classification table, not this file's identity.

use double_dragon_ii::bf_branch::{
    cmp_wide_gaps, C1IndexReadRow, CmpBrChannel, CMPBR_LEGAL_FLAGS, CMPBR_SCHEMA,
    CMPBR_WINDOW_CROSSING_STATION,
};

/// Identity pins for the three decision-channel files: band, sha256, bytes.
const CMPBR_FILE_ID: [(&str, &str, u64); 3] = [
    (
        BAND_PLAY1,
        "5aefb27b0349f4d513cc13194517d835eb1821c86c17beff7e4aa962cc7fdaec",
        10_560,
    ),
    (
        BAND_ADVL4,
        "8fef0a00035a56dddfa3e27401a42df87a2fad368e8bb662b4638f7c7d76fbdf",
        12_835,
    ),
    (
        BAND_FUZZ_LONG,
        "f2a6e5b64e2d2847f446876d39b13442a293b9ca56ed240b36e7f8df1e4c26bf",
        11_704,
    ),
];

/// `meta.romMd5`: the ROM image their disassembly came from. Identical on all three
/// bands, which is why a station address means the same instruction in all three files.
const CMPBR_ROM_MD5: &str = "b83eaf48d6047101ad604c830ba44e3a";

/// Band, stations, loads, then the three classes (continuing / outside the window /
/// sitting behind another station's window read), then taken / not taken.
type CmpTally = [(&'static str, usize, u64, u64, u64, u64, u64, u64); 3];
const CMPBR_TALLY: CmpTally = [
    (BAND_PLAY1, 23, 20_829, 20_659, 170, 0, 10_124, 10_705),
    (BAND_ADVL4, 28, 16_085, 16_085, 0, 0, 8_423, 7_662),
    (BAND_FUZZ_LONG, 26, 11_612, 11_398, 214, 0, 6_145, 5_467),
];

/// `meta.streamSha` (the three-leg stream) and `meta.p105srcSha` (the downstream roster
/// the station set came from). The second is re-hashed from disk below, not quoted.
const CMPBR_SRC: [(&str, &str, &str); 3] = [
    (
        BAND_PLAY1,
        "1012a04e84065d612eafef14f1b7b0ffddfa8b1c635216a2ef3b60f14d3042ac",
        "6191c7b84b54e6c80a5705a45d62a5001187389e9482f1245cd407f40dce9015",
    ),
    (
        BAND_ADVL4,
        "9ad14646126fcc8e98b031e03b2926e0d28d17944a3bef595a9f67c88a2292d5",
        "277931353141f44ae0a1207cdf933334595650c4df36fa76820cebf3ce7aa19a",
    ),
    (
        BAND_FUZZ_LONG,
        "5618029716bebd020448a14d40b8418535aaa5d98be8421a73886b4e859f67f2",
        "c8c2bb90fb164c7635d536a370841cca1a53fc0726c0a3892015da037423f4f2",
    ),
];

/// The stations both instruments list, per band. Theirs is the `CMP` station set of their
/// P5b105 roster; ours is the `$bf`-indexed read roster of the wide cut. The two sets
/// overlap by a fixed list and neither covers the other, so the reconciliation below
/// joins on this intersection and says so.
const CMPBR_COMMON: [(&str, &[&str]); 3] = [
    (
        BAND_PLAY1,
        &[
            "ph$08265", "ph$08da9", "ph$0b3cd", "ph$10248", "ph$106a3", "ph$1abb0", "ph$1e923",
        ],
    ),
    (
        BAND_ADVL4,
        &[
            "ph$08265", "ph$0879a", "ph$088c5", "ph$088d5", "ph$08a69", "ph$08aa1", "ph$08d55",
            "ph$08da9", "ph$0b3cd", "ph$10248", "ph$106a3", "ph$1abb0", "ph$1e923",
        ],
    ),
    (
        BAND_FUZZ_LONG,
        &[
            "ph$08265", "ph$0879a", "ph$08a69", "ph$08aa1", "ph$08da9", "ph$0b3cd", "ph$10248",
            "ph$106a3", "ph$1abb0", "ph$1e923",
        ],
    ),
];

/// `sum.frMisEv`: the one pairing per band whose read and compare landed on different
/// frames. Counted, never dropped, and their ordinal joins nothing of ours.
const CMPBR_FRAME_MISSES: [(&str, &str, u64, u64); 3] = [
    (BAND_PLAY1, "ph$08011", 62_205, 4720),
    (BAND_ADVL4, "ph$106a3", 65_728, 4127),
    (BAND_FUZZ_LONG, "ph$106a3", 11_757, 742),
];

/// `sum.clsSha`, a digest of their classification table. Pinned so it cannot quietly be
/// re-pointed at the file's own sha256 — which is a different number, per band.
const CMPBR_CLASS_SHA: [(&str, &str); 3] = [
    (
        BAND_PLAY1,
        "8968de2f11a4523eb90e060ae92adb0ce53934d41df12aaaf685b7d27cb834ef",
    ),
    (
        BAND_ADVL4,
        "8ee2c2df49cc482f0fa5cbd9641e893b40ccce48adf2b9c50726fdb69c92061a",
    ),
    (
        BAND_FUZZ_LONG,
        "8175a011710cf2e9d6a7b55997ae888b6147d874ac3bb5086ea4354d3343f147",
    ),
];

fn cmpbr_path(name: &str) -> PathBuf {
    match name {
        BAND_PLAY1 => double_dragon_ii::bf_branch::default_cmpbr_play1_path(),
        BAND_ADVL4 => double_dragon_ii::bf_branch::default_cmpbr_advl4_path(),
        _ => double_dragon_ii::bf_branch::default_cmpbr_fuzz_long_path(),
    }
}

fn cmp_band(name: &str) -> &'static CmpBrChannel {
    static CACHE: OnceLock<Vec<(String, CmpBrChannel)>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        vec![
            (
                BAND_PLAY1.to_string(),
                CmpBrChannel::load(&cmpbr_path(BAND_PLAY1)),
            ),
            (
                BAND_ADVL4.to_string(),
                CmpBrChannel::load(&cmpbr_path(BAND_ADVL4)),
            ),
            (
                BAND_FUZZ_LONG.to_string(),
                CmpBrChannel::load(&cmpbr_path(BAND_FUZZ_LONG)),
            ),
        ]
    });
    all.iter()
        .find(|(band, _)| band == name)
        .map(|(_, channel)| channel)
        .unwrap_or_else(|| panic!("no decision channel for {name}"))
}

/// The whole play1 decision file, for refusal legs that mutate one counter.
fn cmpbr_text() -> String {
    static TEXT: OnceLock<String> = OnceLock::new();
    TEXT.get_or_init(|| std::fs::read_to_string(cmpbr_path(BAND_PLAY1)).expect("decision channel"))
        .clone()
}

/// The play1 file's meta line, first station row and sum row.
fn cmpbr_head_lines() -> (String, String, String) {
    static HEAD: OnceLock<(String, String, String)> = OnceLock::new();
    HEAD.get_or_init(|| {
        let text = cmpbr_text();
        let lines: Vec<String> = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        let first_row = lines
            .iter()
            .find(|line| line.contains("\"t\":\"st\""))
            .cloned()
            .expect("a station row");
        (lines[0].clone(), first_row, lines[lines.len() - 1].clone())
    })
    .clone()
}

/// Patches one counter of the real play1 file so the leg under test is the one that
/// panics and every other cross-check still sees consistent data.
fn load_patched_cmpbr(tag: &str, find: &str, replace: &str) -> CmpBrChannel {
    let scratch = Scratch::new(tag);
    let path = scratch.path("cmpbr.jsonl");
    let text = cmpbr_text();
    assert!(
        text.contains(find),
        "fixture anchor {find:?} is not in the pinned file"
    );
    std::fs::write(&path, text.replacen(find, replace, 1)).expect("write fixture");
    CmpBrChannel::load(&path)
}

#[test]
fn each_decision_channel_file_is_the_one_the_manifest_pins() {
    for (name, sha, bytes_wanted) in CMPBR_FILE_ID {
        let path = cmpbr_path(name);
        let (got_sha, got_bytes) = double_dragon_ii::golden_audit::hash_file(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(got_sha, sha, "{name}: sha256 of the decision channel");
        assert_eq!(
            got_bytes, bytes_wanted,
            "{name}: bytes of the decision channel"
        );
        assert_eq!(cmp_band(name).schema, CMPBR_SCHEMA, "{name}: schema");
        assert_eq!(cmp_band(name).tape, name, "{name}: band label");
    }
}

/// One ROM image behind all three files: otherwise a shared station address would not be
/// the same instruction in each band, and the station-by-station join below would mean
/// nothing.
#[test]
fn the_decision_channels_all_come_from_one_rom_image() {
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        assert_eq!(
            cmp_band(name).rom_md5,
            CMPBR_ROM_MD5,
            "{name}: ROM image the disassembly came from"
        );
    }
}

/// Each station's loads split three ways and close on its own count, and the band totals
/// are the sum of the rows. Recomputed, not quoted.
#[test]
fn every_stations_three_classes_close_on_its_own_load_count() {
    for (name, stations, loads, continuing, outside, gap, taken, not_taken) in CMPBR_TALLY {
        let channel = cmp_band(name);
        assert_eq!(channel.stations.len(), stations, "{name}: stations");
        assert_eq!(
            usize::try_from(channel.stations_stated).expect("station count"),
            stations,
            "{name}: the file's own station count"
        );
        for row in &channel.stations {
            assert_eq!(
                row.classes().iter().sum::<u64>(),
                row.loads,
                "{name}: {} splits {:?} across its {} loads",
                row.station,
                row.classes(),
                row.loads
            );
        }
        assert_eq!(channel.loads, loads, "{name}: loads");
        assert_eq!(channel.continuing_total(), continuing, "{name}: continuing");
        assert_eq!(
            channel.out_of_window_total(),
            outside,
            "{name}: outside the window"
        );
        assert_eq!(channel.gap_total(), gap, "{name}: behind another read");
        assert_eq!(channel.taken, taken, "{name}: branch taken");
        assert_eq!(channel.not_taken, not_taken, "{name}: branch not taken");
        assert_eq!(
            channel.taken + channel.not_taken,
            channel.loads,
            "{name}: every load reaches its branch"
        );
    }
}

/// The third class is empty in all three bands — and the leg is not vacuous, because the
/// other two classes are not. "No station ever interrupted another station's read" is an
/// observation over these three recordings, not a property of the code.
#[test]
fn no_load_sits_behind_another_stations_read_of_the_window() {
    for (name, _, _, continuing, _, gap, _, _) in CMPBR_TALLY {
        let channel = cmp_band(name);
        assert_eq!(
            channel.gap_total(),
            gap,
            "{name}: the gap class is not empty"
        );
        assert!(
            continuing > 0,
            "{name}: nothing was continuing, so an empty gap class would prove nothing"
        );
        assert!(channel.loads > 0, "{name}: no loads at all");
    }
}

/// What the seven-cell window cuts off is exactly the outside class: a station's loads
/// minus its window reads is its outside-window count, station by station and per band.
#[test]
fn the_outside_class_is_exactly_what_the_window_cuts_off() {
    for (name, _, loads, continuing, outside, gap, _, _) in CMPBR_TALLY {
        let channel = cmp_band(name);
        assert_eq!(channel.loads, loads, "{name}: loads over the band");
        assert_eq!(
            channel.loads - channel.reads,
            channel.out_of_window_total() + channel.gap_total(),
            "{name}: what the window edge takes"
        );
        assert_eq!(
            channel.loads,
            continuing + outside + gap,
            "{name}: the three classes are the band's loads"
        );
        assert_eq!(
            channel.reads, continuing,
            "{name}: window reads are class one"
        );
        for row in &channel.stations {
            assert_eq!(
                row.loads - row.reads,
                row.out_of_window + row.gap,
                "{name}: {} loses {} of its {} loads to the window edge",
                row.station,
                row.loads - row.reads,
                row.loads
            );
            assert_eq!(row.reads, row.continuing, "{name}: {}", row.station);
        }
    }
}

/// ★ The one station whose load reaches past `$00C5`, named by its own row: `lda $00bf,Y`
/// at `ph$0b3cd`, compared at `ph$0b3d0`, branched on at `ph$0b3d2` against `#$1e`. On
/// advL4 the list is empty, so this is pinned band by band. Its branch fell through every
/// time in all three bands and its flag row never shows the equal flag set — recorded as
/// a count, not as a reason.
#[test]
fn one_station_loads_outside_the_window_and_only_one() {
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        let channel = cmp_band(name);
        let crossings = channel.out_of_window_stations();
        if name == BAND_ADVL4 {
            assert!(
                crossings.is_empty(),
                "{name}: expected no station loading outside the window, got {:?}",
                crossings
                    .iter()
                    .map(|row| (row.station.as_str(), row.out_of_window))
                    .collect::<Vec<_>>()
            );
        }
        for row in &crossings {
            assert_eq!(row.station, CMPBR_WINDOW_CROSSING_STATION, "{name}");
            assert_eq!(row.mnemonic, "lda", "{name}: load mnemonic");
            assert_eq!(row.mode, "B", "{name}: the mode with no operand-page read");
            assert_eq!(row.compare, "ph$0b3d0", "{name}: its CMP");
            assert_eq!(row.branch, "ph$0b3d2", "{name}: its branch");
            assert_eq!(row.branch_mnemonic, "beq", "{name}: branch mnemonic");
            assert_eq!(
                row.immediate, 30,
                "{name}: the constant it is compared with"
            );
            assert_eq!(row.compare_routine, "object_state_predicate", "{name}");
            assert_eq!(row.branch_routine, row.compare_routine, "{name}");
            assert_eq!(
                row.taken, 0,
                "{name}: this branch took the jump somewhere, which was not expected"
            );
            assert_eq!(row.not_taken, row.loads, "{name}: fell through every time");
            assert_eq!(row.flags, vec![0], "{name}: flag combinations observed");
        }
        let outside: Vec<u64> = crossings.iter().map(|row| row.out_of_window).collect();
        let wanted = match name {
            BAND_PLAY1 => vec![170],
            BAND_FUZZ_LONG => vec![214],
            _ => vec![],
        };
        assert_eq!(outside, wanted, "{name}: outside-window counts");
    }
}

/// Two instruments, one set of events: their outside-window class and the wide cut's
/// reads of `$00C6` are equal per band, and the wide cut says every one of those reads
/// carried a byte. That is what makes "170 / 0 / 214 loads left the window" quotable
/// instead of a number one script made up.
#[test]
fn their_outside_class_is_the_same_reads_as_the_wide_cuts_cell_seven() {
    for (name, _, _, _, outside, _, _, _) in CMPBR_TALLY {
        let channel = cmp_band(name);
        let wide = wide_band(name);
        let cell = wide
            .cell(FIRST_WIDE_ONLY_SLOT)
            .unwrap_or_else(|| panic!("{name}: $00C6 missing from the wide cut"));
        assert_eq!(
            channel.out_of_window_total(),
            outside,
            "{name}: their outside-window class"
        );
        assert_eq!(
            cell.reads, outside,
            "{name}: their {} outside loads against the wide cut's {} reads of $00C6",
            outside, cell.reads
        );
        assert_eq!(
            cell.data_reads(),
            cell.reads,
            "{name}: reads of $00C6 that discarded their value"
        );
        // Third ruler: the roster's own "past the window" total, which is what the
        // reconciliation joins on. It counts every cell from $00C6 on, not only $00C6,
        // so this equality says something: on these three bands the `$bf` index family
        // never indexes further than $00C6 (their Y takes {0, 2, 3, 7}). Band reading,
        // not a bound - another band with Y = 8..15 would break it and should.
        let past_the_window: u64 = wide
            .index_read_rows
            .iter()
            .map(|row| row.beyond_reads)
            .sum();
        assert_eq!(
            past_the_window, outside,
            "{name}: their {outside} outside loads against the roster's reads past $00C5"
        );
    }
}

/// The reconciliation itself, recomputed against the files on disk: three bands, empty
/// disagreement lists. The positive control below is what gives this leg teeth.
#[test]
fn the_two_instruments_split_every_common_station_the_same_way() {
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        let gaps = cmp_wide_gaps(cmp_band(name), wide_band(name));
        assert!(
            gaps.is_empty(),
            "{name}: reconciliation disagreements {gaps:?}"
        );
    }
}

/// Positive control for the leg above. Every band agrees with its own wide cut, so
/// agreement alone cannot witness the function: cross a decision channel with another
/// band's wide cut and it has to speak about the band, the per-station load counts and
/// the part outside the window.
#[test]
fn pairing_a_decision_channel_with_another_bands_wide_cut_is_reported() {
    let gaps = cmp_wide_gaps(cmp_band(BAND_FUZZ_LONG), wide_band(BAND_PLAY1));
    assert!(
        gaps.len() >= 3,
        "a crossed pair must speak about the band, the load counts and the outside class: {gaps:?}"
    );
    for needle in [
        "band identity",
        "they count",
        "effective-address reads",
        "the wide roster kept",
        "reads past $00C5",
    ] {
        assert!(
            gaps.iter().any(|gap| gap.contains(needle)),
            "{needle:?} did not speak: {gaps:?}"
        );
    }
}

/// The join is over a fixed intersection, so it is pinned: which stations both
/// instruments list, per band. A station appearing or disappearing here changes the
/// reconciliation's reach, and that must be a visible decision.
#[test]
fn the_two_instruments_share_a_fixed_set_of_stations() {
    for (name, common) in CMPBR_COMMON {
        let theirs: BTreeSet<&str> = cmp_band(name)
            .stations
            .iter()
            .map(|row| row.station.as_str())
            .collect();
        let mine: BTreeSet<&str> = wide_band(name)
            .index_read_rows
            .iter()
            .map(|row| row.station.as_str())
            .collect();
        let both: BTreeSet<&str> = theirs.intersection(&mine).copied().collect();
        let wanted: BTreeSet<&str> = common.iter().copied().collect();
        assert_eq!(both, wanted, "{name}: stations both instruments list");
        assert!(
            !theirs.is_disjoint(&mine),
            "{name}: the two rosters share nothing, so the reconciliation is vacuous"
        );
    }
}

/// ★ Why that station and not another: among the stations both instruments list, exactly
/// one issues no operand-page read, and it is exactly the one that leaves the window.
/// Two different shapes in two different files, one station.
#[test]
fn the_crossing_station_is_the_only_common_one_without_a_page_read() {
    for (name, common) in CMPBR_COMMON {
        let wide = wide_band(name);
        let no_page_read: Vec<&str> = common
            .iter()
            .filter(|station| {
                !wide
                    .index_read_rows
                    .iter()
                    .any(|row| row.station == **station && row.role == "dummy")
            })
            .copied()
            .collect();
        assert_eq!(
            no_page_read,
            vec![CMPBR_WINDOW_CROSSING_STATION],
            "{name}: stations with no discarded page read"
        );
    }
}

/// ★ The converse is false on the pinned data, so it must stay false in the code: on
/// advL4 `ph$0b3cd` has the same addressing mode, still no page read, and leaves the
/// window zero times. An addressing mode makes leaving possible; the index value decides
/// whether it happens, and this crate has no witness for that value.
#[test]
fn no_page_read_does_not_mean_the_window_was_left() {
    let channel = cmp_band(BAND_ADVL4);
    let row = channel
        .stations
        .iter()
        .find(|row| row.station == CMPBR_WINDOW_CROSSING_STATION)
        .expect("ph$0b3cd is in advL4's roster");
    assert_eq!(row.out_of_window, 0, "advL4: nothing left the window");
    assert_eq!(row.loads, 2_519, "advL4: the station still ran");
    assert_eq!(row.continuing, row.loads, "advL4: every load stayed inside");
    assert!(
        !wide_band(BAND_ADVL4)
            .index_read_rows
            .iter()
            .any(|row| row.station == CMPBR_WINDOW_CROSSING_STATION && row.role == "dummy"),
        "advL4: this station's page-read row came back, which changes the shape claim"
    );
    assert!(
        cmp_wide_gaps(channel, wide_band(BAND_ADVL4)).is_empty(),
        "advL4: the counterexample must reconcile, not be reported as a disagreement"
    );
}

/// A `CMP` writes at most `Z` and `C`, so anything outside those four combinations is
/// not a comparison row. The observed set is `{{0, 1, 3}}` in every band, and `2` (C set,
/// Z clear) never appears — an open hole, pinned so it stays open rather than becoming a
/// "CMP can also leave carry" claim nobody tested.
#[test]
fn the_flags_stay_inside_what_a_compare_can_leave() {
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        let channel = cmp_band(name);
        let observed: BTreeSet<u64> = channel
            .stations
            .iter()
            .flat_map(|row| row.flags.iter().copied())
            .collect();
        let legal: BTreeSet<u64> = CMPBR_LEGAL_FLAGS.into_iter().collect();
        assert!(
            observed.is_subset(&legal),
            "{name}: flag combinations {observed:?} are not what a CMP can leave"
        );
        assert_eq!(
            observed,
            [0, 1, 3].into_iter().collect::<BTreeSet<u64>>(),
            "{name}: observed flag combinations moved"
        );
        assert!(
            !observed.contains(&2),
            "{name}: carry-without-equal appeared, which no leg here has ever shown"
        );
        for row in &channel.stations {
            assert!(
                !row.flags.is_empty(),
                "{name}: {} has no flags",
                row.station
            );
        }
    }
}

/// Which way the branch went, closed per station and pinned per band. This is the extent
/// of what this crate says about the branch: the split adds up.
#[test]
fn the_taken_split_closes_and_is_only_a_count() {
    for (name, _, loads, _, _, _, taken, not_taken) in CMPBR_TALLY {
        let channel = cmp_band(name);
        for row in &channel.stations {
            assert_eq!(
                row.taken + row.not_taken,
                row.loads,
                "{name}: {} split its {} loads into {} and {}",
                row.station,
                row.loads,
                row.taken,
                row.not_taken
            );
        }
        assert_eq!(channel.taken, taken, "{name}: branch taken over the band");
        assert_eq!(
            channel.not_taken, not_taken,
            "{name}: branch not taken over the band"
        );
        assert_eq!(channel.paired, loads, "{name}: every load reached a branch");
        assert_eq!(channel.orphans, 0, "{name}: unpaired legs");
    }
}

/// `meta.p105srcSha` checked by re-hashing their P5b105 file on disk, not by quoting it:
/// the station set in this file is that roster's, and this crate can verify the
/// provenance leg without trusting their tool's stdout.
#[test]
fn each_channel_names_the_roster_it_was_cut_from_on_disk() {
    for (name, stream_sha, source_sha) in CMPBR_SRC {
        let channel = cmp_band(name);
        assert_eq!(channel.stream_sha, stream_sha, "{name}: stream digest");
        assert_eq!(
            channel.source_sha, source_sha,
            "{name}: stated roster digest"
        );
        let suffix = name.strip_prefix("tape_").unwrap_or(name).to_string();
        let roster = cmpbr_path(name)
            .parent()
            .expect("evidence directory")
            .join(format!("p105_bf_downstream_tape_{suffix}.jsonl"));
        let (got_sha, _) = double_dragon_ii::golden_audit::hash_file(&roster)
            .unwrap_or_else(|error| panic!("{}: {error}", roster.display()));
        assert_eq!(
            got_sha, channel.source_sha,
            "{name}: their stated p105srcSha is not the digest of the file on disk"
        );
    }
}

/// One pairing per band straddled a frame, and their file names which one. The ordinal is
/// theirs and joins nothing; the frame is checked against our own golden below.
#[test]
fn one_pairing_per_band_straddles_a_frame() {
    for (name, station, ordinal, frame) in CMPBR_FRAME_MISSES {
        let channel = cmp_band(name);
        assert_eq!(
            channel.frame_mismatches.len(),
            1,
            "{name}: {} pairings straddled a frame",
            channel.frame_mismatches.len()
        );
        let miss = &channel.frame_mismatches[0];
        assert_eq!(miss.station, station, "{name}: which station");
        assert_eq!(miss.ordinal, ordinal, "{name}: their ordinal");
        assert_eq!(miss.frame, frame, "{name}: the frame it straddled");
    }
}

/// Their ledger writes that `tapes/trace_play1_v3.jsonl` covers only `f0..f4174`, and
/// uses that to keep its own f4720 pairing out of reach of any trace comparison. Measured
/// here instead of adopted: the pinned band-0 golden is 6000 rows covering `f0..f5999`, so
/// f4720 is inside it. Nothing is paired across the two files — the point of this test is
/// that the coverage claim is false and may not be quoted.
#[test]
fn band_zero_golden_reaches_the_frame_that_straddles() {
    let rows =
        double_dragon_ii::trace::read_trace(double_dragon_ii::trace::default_trace_v3_path());
    assert_eq!(rows.len(), 6_000, "band-0 golden rows");
    assert_eq!(
        rows.first().expect("first row").frame,
        0,
        "band-0 first frame"
    );
    let last = rows.last().expect("last row").frame;
    assert_eq!(last, 5_999, "band-0 last frame, not 4174");
    let straddling = CMPBR_FRAME_MISSES
        .iter()
        .find(|(band, _, _, _)| *band == BAND_PLAY1)
        .map(|(_, _, _, frame)| *frame)
        .expect("band 0 has a frame miss");
    assert!(
        rows.iter().any(|row| row.frame == straddling),
        "band-0 golden has no frame {straddling}, so the coverage claim would need re-checking"
    );
}

/// `sum.clsSha` is a digest of their classification table. Pinned next to the file's own
/// sha256 so the two cannot be confused: if a future batch starts quoting "the p107 sha"
/// from the sum row, this is the test that says no.
#[test]
fn a_classification_digest_is_not_the_files_identity() {
    for (name, cls_sha) in CMPBR_CLASS_SHA {
        let channel = cmp_band(name);
        assert_eq!(
            channel.classification_sha, cls_sha,
            "{name}: classification digest"
        );
        let (file_sha, _) =
            double_dragon_ii::golden_audit::hash_file(&cmpbr_path(name)).expect("readable file");
        assert_ne!(
            channel.classification_sha, file_sha,
            "{name}: clsSha equals the file sha256, so the two can no longer be told apart"
        );
    }
}

// --- decision-channel refusal legs -------------------------------------------

#[test]
#[should_panic(expected = "is not dd2-cmpbr-chan/v1")]
fn a_decision_channel_under_another_schema_stops_the_reader() {
    let _ = load_patched_cmpbr(
        "cmpbr-schema",
        "\"schema\":\"dd2-cmpbr-chan/v1\"",
        "\"schema\":\"dd2-cmpbr-chan/v2\"",
    );
}

#[test]
#[should_panic(expected = "which sum to 904")]
fn a_station_row_counting_its_classes_wrong_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-classes", "\"contN\":903", "\"contN\":904");
}

#[test]
#[should_panic(expected = "the first class is the window read count")]
fn a_window_read_count_disagreeing_with_the_continuing_class_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-rd", "\"rd\":903", "\"rd\":902");
}

#[test]
#[should_panic(expected = "paired 902 of its 903 loads")]
fn a_load_without_a_paired_branch_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-pair", "\"pair\":903", "\"pair\":902");
}

#[test]
#[should_panic(expected = "took 902 and fell through 0 of its 903 loads")]
fn a_taken_split_that_does_not_close_stops_the_reader() {
    let _ = load_patched_cmpbr(
        "cmpbr-taken",
        "\"taken\":903,\"nTaken\":0",
        "\"taken\":902,\"nTaken\":0",
    );
}

#[test]
#[should_panic(expected = "so this is not a comparison row")]
fn a_flag_a_compare_cannot_leave_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-flags", "\"zc\":[0,1]", "\"zc\":[0,1,5]");
}

#[test]
#[should_panic(expected = "reports an unclosed pairing")]
fn an_unclosed_pairing_stops_the_reader() {
    let _ = load_patched_cmpbr(
        "cmpbr-orph",
        "\"orph\":0,\"unclosed\":0,\"frMis\":1",
        "\"orph\":2,\"unclosed\":0,\"frMis\":1",
    );
}

#[test]
#[should_panic(expected = "still holds pairing context")]
fn a_station_left_open_at_the_end_of_the_file_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-ctx", "\"ctxTop\":[]", "\"ctxTop\":[[1,2]]");
}

#[test]
#[should_panic(expected = "the roster is one row per station")]
fn a_duplicated_station_row_stops_the_reader() {
    let (meta, row, sum) = cmpbr_head_lines();
    let scratch = Scratch::new("cmpbr-dup");
    let path = scratch.path("dup.jsonl");
    std::fs::write(&path, format!("{meta}\n{row}\n{row}\n{sum}\n")).expect("write fixture");
    let _ = CmpBrChannel::load(&path);
}

#[test]
#[should_panic(expected = "sum.cN says 20828")]
fn a_sum_row_drifting_from_the_station_rows_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-sum", "\"cN\":20829", "\"cN\":20828");
}

#[test]
#[should_panic(expected = "frMisEv lists 0")]
fn a_frame_mismatch_event_list_disagreeing_with_the_count_stops_the_reader() {
    let _ = load_patched_cmpbr(
        "cmpbr-frmis",
        "\"frMisEv\":[[\"ph$08011\",62205,4720]]",
        "\"frMisEv\":[]",
    );
}

#[test]
#[should_panic(expected = "row kind st9 is not known to this reader")]
fn an_unknown_decision_row_kind_stops_the_reader() {
    let _ = load_patched_cmpbr("cmpbr-kind", "\"t\":\"st\"", "\"t\":\"st9\"");
}

#[test]
#[should_panic(expected = "a station row follows the sum row")]
fn a_decision_station_row_after_the_sum_row_stops_the_reader() {
    let (meta, row, sum) = cmpbr_head_lines();
    let scratch = Scratch::new("cmpbr-order");
    let path = scratch.path("order.jsonl");
    std::fs::write(&path, format!("{meta}\n{sum}\n{row}\n")).expect("write fixture");
    let _ = CmpBrChannel::load(&path);
}

/// Teeth for the leg that says only a consumed byte can leave the window: move the
/// outside-window reads onto a discarded page-read row and the function has to say so.
/// Synthetic on purpose — the real bands never do this, which is the claim, not an
/// accident of sampling.
#[test]
fn reads_outside_the_window_in_a_discarded_role_are_reported() {
    let mut wide = wide_band(BAND_PLAY1).clone();
    let mut moved = 0;
    for row in &mut wide.index_read_rows {
        if row.station == CMPBR_WINDOW_CROSSING_STATION && row.role == "data" {
            moved = row.beyond_reads;
            row.beyond_reads = 0;
        }
    }
    assert!(moved > 0, "band 0 must have outside-window reads to move");
    wide.index_read_rows.push(C1IndexReadRow {
        station: CMPBR_WINDOW_CROSSING_STATION.to_string(),
        role: "dummy".to_string(),
        events: moved,
        beyond_reads: moved,
    });
    let gaps = cmp_wide_gaps(cmp_band(BAND_PLAY1), &wide);
    assert!(
        gaps.iter()
            .any(|gap| gap.contains("only a consumed value can leave the window")),
        "a discarded row holding the outside reads was not reported: {gaps:?}"
    );
}

/// Teeth for the leg about what leaving costs: give the crossing station a page-read row
/// while it still shows outside-window loads. Real stations either have one shape or the
/// other, so this shape exists only here.
#[test]
fn a_station_that_both_reads_the_page_and_leaves_the_window_is_reported() {
    let mut wide = wide_band(BAND_PLAY1).clone();
    wide.index_read_rows.push(C1IndexReadRow {
        station: CMPBR_WINDOW_CROSSING_STATION.to_string(),
        role: "dummy".to_string(),
        events: 12,
        beyond_reads: 0,
    });
    let gaps = cmp_wide_gaps(cmp_band(BAND_PLAY1), &wide);
    assert!(
        gaps.iter()
            .any(|gap| gap.contains("no longer covers this station")),
        "a station with a page read and outside-window loads was not reported: {gaps:?}"
    );
}

/// Teeth for the station-set leg: clear the wide cut's outside-window reads and it stops
/// naming any crossing station, so the two instruments no longer agree on *which*
/// stations leave the window — reported as a set disagreement, not just as a count.
#[test]
fn a_wide_cut_that_names_no_crossing_station_is_reported() {
    let mut wide = wide_band(BAND_PLAY1).clone();
    let mut cleared = 0;
    for row in &mut wide.index_read_rows {
        cleared += row.beyond_reads;
        row.beyond_reads = 0;
    }
    assert!(
        cleared > 0,
        "band 0 must have outside-window reads to clear"
    );
    let gaps = cmp_wide_gaps(cmp_band(BAND_PLAY1), &wide);
    assert!(
        gaps.iter().any(|gap| gap.contains("crossing stations")),
        "the two instruments disagreed about which stations leave the window and did not say so: {gaps:?}"
    );
}

/// Teeth for the join leg itself: rename the wide cut's row for the crossing station, so
/// the station they count outside the window has nothing to join to in this crate's
/// roster. Silence here would mean the reconciliation only ever checks stations that
/// already agree.
#[test]
fn a_station_the_wide_roster_does_not_list_is_reported() {
    let mut wide = wide_band(BAND_PLAY1).clone();
    let mut renamed = false;
    for row in &mut wide.index_read_rows {
        if row.station == CMPBR_WINDOW_CROSSING_STATION {
            row.station = "ph$0b000".to_string();
            renamed = true;
        }
    }
    assert!(
        renamed,
        "band 0's wide roster must list the crossing station"
    );
    let gaps = cmp_wide_gaps(cmp_band(BAND_PLAY1), &wide);
    assert!(
        gaps.iter()
            .any(|gap| gap.contains("crossing stations") && gap.contains("only the roster")),
        "a station present in only one instrument was not named: {gaps:?}"
    );
}

/// Teeth for the join itself: leave the crossing station in the wide roster with only a
/// discarded page-read row, so the station they count outside the window has no
/// effective-address row to join to. Without this leg the reconciliation would quietly
/// check one station fewer whenever a producer changed how it labels a read.
#[test]
fn a_station_with_only_a_discarded_row_in_the_wide_roster_is_reported() {
    let mut wide = wide_band(BAND_PLAY1).clone();
    let mut retagged = 0;
    for row in &mut wide.index_read_rows {
        if row.station == CMPBR_WINDOW_CROSSING_STATION && row.role == "data" {
            row.role = "dummy".to_string();
            retagged += 1;
        }
    }
    assert_eq!(
        retagged, 1,
        "band 0's wide roster must have one consumed row here"
    );
    let gaps = cmp_wide_gaps(cmp_band(BAND_PLAY1), &wide);
    assert!(
        gaps.iter().any(|gap| gap.contains("nothing to join to")),
        "a station left with only a discarded row was not reported: {gaps:?}"
    );
}

/// The band-level orphan counter is checked on its own: the per-station rows are clean in
/// these files, so a sum row claiming orphan pairings is a different failure than a row
/// claiming one, and it has to stop the reader by itself.
#[test]
#[should_panic(expected = "pairings have no partner")]
fn a_sum_row_reporting_orphan_pairings_stops_the_reader() {
    let _ = load_patched_cmpbr(
        "cmpbr-sumorph",
        "\"orph\":0,\"clsSha\"",
        "\"orph\":3,\"clsSha\"",
    );
}

/// Two classes, one byte, two stations. Their probe **counted** laps: 1167 of 1167
/// scan-ring entries fell through `cmp #$11` at `stage_gate_e8bit_800e` without matching
/// it (P5b139 §1, sha `3c13b357…`). This channel asks the other question, computed here
/// from `dd2-bf-chan/v1` rather than quoted: is `0x11` a value `$00C1` could hold at all
/// between recorded writes? On all three bands the answer is no.
///
/// Proves: `0x11` is absent from `$00C1`'s **per-cell** domain band by band (and from the
/// family union, so the per-cell statement is not an artefact of narrowing), and the one
/// value their probe sampled on a band we also read — `$02` on play1, `300/300` — lies
/// **inside** that same domain, which is what keeps the two readings about one byte
/// instead of past each other.
///
/// Now also checks the two things that make the sentence above the only sentence
/// available: the **window** it is scoped by (`meta.framesRun`, pinned in
/// [`SCAN_GATE_DOMAIN_FRAMES`], so a longer re-record cannot widen the domain while the
/// wording stays), and the **writer roster** the value can come from
/// ([`SCAN_GATE_C1_WRITERS`], which their bus-level probe closed to four stations). Two
/// of those four are `LDY #$0B` / `LDA ($2B),Y` / `STA $c1,X`, i.e. they copy a script
/// record byte — which is exactly why a fourth band can hold `0x11` while these three do
/// not: the byte comes out of a record, and the records differ. Their positive sample
/// ([`SCAN_GATE_ARM_VALUE_SAMPLES`]) is registered with its band and frame. The l12 one is
/// on a band we do not read; the advL4 one (frame 9762, their P5b142 §4) is on a band we
/// **do** read — and the leg asserts its frame is outside our pinned 4200-frame prefix, so
/// the two readings stay a window difference rather than an instrument disagreement.
///
/// Does **not** prove `$00C1` can never hold `0x11` — it has been observed on `tape_play_l12`
/// (P5b140 §4) **and** on `tape_advL4` at frame 9762 (P5b142 §4, outside the 4200 frames this
/// channel holds), so "never" is off the table independent of this leg; the three windows
/// here only say it did not happen between the writes these files hold. `pokes` bypass this channel, and the fill byte `255` is
/// in the domain without ever being written. Does not prove the gate is dead code — their
/// §2 calls the all-match branch **unobserved**, not impossible, and the four-station
/// roster does not explain what selects a record carrying `$11`. Says nothing about who
/// drives the ring. `R-MOVE-2`/`R-MOVE-3` stay unnamed and `Game::tick()` gains nothing.
#[test]
fn the_scan_gate_finds_nothing_to_match_in_the_cell_it_reads() {
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        let channel = band(name);
        let domain = value_domain_per_cell(channel);
        let cell: Vec<u8> = domain[SCAN_GATE_ARMED_CELL].iter().copied().collect();
        assert!(
            !cell.contains(&SCAN_GATE_FIRST_ARM_VALUE),
            "{name}: $00C1 held {:#04x} (domain {cell:02x?}), so the gate's first condition \
             could have matched and their fall-through count needs a re-read",
            SCAN_GATE_FIRST_ARM_VALUE
        );
        assert!(
            !channel.value_domain().contains(&SCAN_GATE_FIRST_ARM_VALUE),
            "{name}: the seven-cell union gained {:#04x} while the per-cell domain did not: \
             one of the two readings is mis-slotted",
            SCAN_GATE_FIRST_ARM_VALUE
        );
    }
    // Window, not vibes: the domain claim is scoped by how far the file ran, and that
    // number is the file's own `meta.framesRun`. A re-record that runs further lands
    // here before it can land on the sha pin, because the sentence "absent from the
    // domain" is only ever true of a prefix.
    for (name, frames) in SCAN_GATE_DOMAIN_FRAMES {
        let channel = band(name);
        assert_eq!(
            channel.meta.frames_run, frames,
            "{name}: the channel now replays {} frames, not {frames}: this leg's domain claim \
             is a statement about a window, so widening it is a decision, not a side effect of \
             re-recording",
            channel.meta.frames_run,
        );
    }
    // Writer roster: `na = 0` in these files, so every row carries a station, and none
    // of them may be outside the set their bus-level probe closed. A new label is a new
    // source of values for this cell and has to be read, not absorbed.
    for name in [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG] {
        let seen: BTreeSet<&str> = band(name)
            .writes
            .iter()
            .filter(|row| row.slot as usize == SCAN_GATE_ARMED_CELL)
            .map(|row| row.station.as_str())
            .collect();
        for station in &seen {
            assert!(
                SCAN_GATE_C1_WRITERS.contains(station),
                "{name}: $00C1 row from {station}, outside the closed writer roster \
                 {SCAN_GATE_C1_WRITERS:?} — a new source of values for this cell",
            );
        }
        assert!(
            !seen.is_empty(),
            "{name}: no row for $00C1 at all, so the roster check above is vacuous",
        );
    }
    let (sampled_band, sampled_value) = SCAN_GATE_ARMED_SAMPLE;
    let domain = value_domain_per_cell(band(sampled_band));
    assert!(
        domain[SCAN_GATE_ARMED_CELL].contains(&sampled_value),
        "their ring-entry sample {sampled_value:#04x} on {sampled_band} fell outside our \
         domain: these two channels are no longer describing the same cell",
    );
    // Per-cell is not decoration. The family's slot is `cell − $00BF`, so $00C1 is slot 2:
    // its domain is narrower than the union, it differs from its nearest twin $00C2 (slot 3,
    // which shares {0, 2, 255} on this band), and from a sibling that never leaves {0, 255}
    // ($00C4, slot 5). All three comparisons are per-cell statements, not a union reading.
    let play1 = value_domain_per_cell(band(BAND_PLAY1));
    assert!(
        play1[SCAN_GATE_ARMED_CELL].len() < band(BAND_PLAY1).value_domain().len(),
        "play1's $00C1 domain equals the family union: per-cell attribution has gone flat"
    );
    assert!(
        play1[SCAN_GATE_ARMED_CELL] != play1[3],
        "$00C1 and $00C2 report the same domain: the per-cell split collapsed"
    );
    assert!(
        play1[SCAN_GATE_ARMED_CELL] != play1[5],
        "$00C1 and $00C4 report the same domain: the per-cell split collapsed"
    );
    // Their positive samples: one band we do not read, one band we **do** read but only as
    // a prefix that stops before their frame. Each entry is checked against the window
    // register, so "different window" and "different instrument" cannot be confused, and so
    // that the two registers cannot disagree about which bands this crate reads.
    let read_here = |band_name: &str| {
        SCAN_GATE_DOMAIN_FRAMES
            .iter()
            .any(|(name, _)| *name == band_name)
    };
    let inside = SCAN_GATE_ARM_VALUE_SAMPLES
        .iter()
        .filter(|(band_name, ..)| read_here(band_name))
        .count();
    assert!(
        inside >= 1 && inside < SCAN_GATE_ARM_VALUE_SAMPLES.len(),
        "the sample register has {inside} of {} entries on bands this crate reads: at least \
         one of each kind is what makes the two checks below mean something",
        SCAN_GATE_ARM_VALUE_SAMPLES.len(),
    );
    for (foreign_band, foreign_frame, their_label, our_label) in SCAN_GATE_ARM_VALUE_SAMPLES {
        match SCAN_GATE_DOMAIN_FRAMES
            .iter()
            .find(|(name, _)| *name == foreign_band)
        {
            // A band we read: the sample must sit **outside** our pinned prefix, otherwise
            // "absent from the domain" and "written at frame N" talk about the same rows.
            Some((name, window)) => assert!(
                foreign_frame >= *window,
                "{foreign_band}: their `$11` sample is at frame {foreign_frame}, inside the \
                 {name} prefix this crate reads ({window} frames) — `absent from the domain` \
                 is then false, not merely window-scoped. Either re-cut the window or \
                 re-derive the domain sentence; do not leave both sentences as they are.",
            ),
            // A band we do not read: it must be absent from **both** registers, or a band
            // quietly entered the read set without a window pin.
            None => assert!(
                ![BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG].contains(&foreign_band),
                "{foreign_band} is read by this crate but missing from \
                 SCAN_GATE_DOMAIN_FRAMES: the window register and the band register disagree \
                 about what we read, so no window-scoped sentence here is pinned",
            ),
        }
        assert!(
            SCAN_GATE_C1_WRITERS.contains(&our_label),
            "their sample station {their_label} maps to {our_label}, which is not in the \
             writer roster {SCAN_GATE_C1_WRITERS:?}: the sample would need a fifth writer",
        );
        // The label mapping is not taken on faith: a row we hold must name the station the
        // sample is attributed to, and it must be the same store instruction.
        let mapped = [BAND_PLAY1, BAND_ADVL4, BAND_FUZZ_LONG]
            .iter()
            .flat_map(|name| band(name).writes.iter())
            .filter(|row| row.slot as usize == SCAN_GATE_ARMED_CELL && row.station == *our_label)
            .inspect(|row| {
                assert_eq!(
                    row.text, "sta $c1,X",
                    "the station their sample is attributed to carries a different \
                     instruction here: their probe and this channel are not naming one store",
                );
            })
            .count();
        assert!(
            mapped > 0,
            "no row on our three bands carries station {our_label}, so their sample station \
             {their_label} is not the instruction this channel's roster member {our_label} \
             labels after all",
        );
    }
}
