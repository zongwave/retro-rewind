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
