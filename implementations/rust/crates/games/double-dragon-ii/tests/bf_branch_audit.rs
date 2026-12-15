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
