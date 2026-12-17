//! Does the tape under a quoted band say what this crate says it says?
//!
//! Three legs, all of them computed from files rather than from a quoted table:
//! the producer's rows are checked against the tape bytes they name and against that
//! tape's reset list; this crate's own channels are checked against the input tape
//! they were cut from; and every external write (`pokes`) on every band is checked
//! against the cells this crate reads.
//!
//! A fourth question is quieter and was only made explicit in P5c74: the frame counts
//! those channels declare are read as **prefixes from frame `0`**. The prefix half of the
//! single-boot claim now has its own test, because a producer that started writing a real
//! `[from, from+n)` window would move every reset verdict this file makes.
//!
//! Forensic context: their P5b128 (`af5cf54a`) reported that `tape_L06`'s `mode == 6`
//! is planted by a poke at frame 2599 with no in-machine writer behind it. That is the
//! shape of claim this file exists to catch on this side of the line.

use std::collections::{BTreeMap, BTreeSet};

use double_dragon_ii::bandprovenance::{
    audit_channel_source, audit_cited_channels, audit_pokes, audit_prefix_against_tape, audit_row,
    boots_predicted, carrying_rule, cited_channel_path, cited_window, declared_window_start,
    default_hitgate_recipe_path, poke_census, prefix_claim_finding, read_input_tape,
    read_runs_rows, recipe_label_bindings, tape_path, BootFinding, CitedChannel, InputTape,
    ProvenanceFinding, Window, WindowClaim, CARRYING_CELLS, CITED_CHANNELS, TAPE_BY_BAND,
};
use double_dragon_ii::dispatch_channel::{
    default_dispatch_channel_advl4_path, default_dispatch_channel_fuzz_long_path,
    default_dispatch_channel_play1_path, read_dispatch_channel,
};
use double_dragon_ii::golden_audit::repo_root;
use double_dragon_ii::hitgate_grid::{default_hitgate_live_path, read_hitgate_live};

fn evidence(name: &str) -> std::path::PathBuf {
    repo_root().join(format!(
        "implementations/js/games/doubledragon_js/workshop/evidence/{name}"
    ))
}

fn tape(band: &str) -> double_dragon_ii::bandprovenance::InputTape {
    read_input_tape(tape_path(band))
}

fn no_findings(label: &str, findings: &[ProvenanceFinding]) {
    assert!(
        findings.is_empty(),
        "{label}: {}",
        findings
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" / ")
    );
}

/// Every row of both pinned sweep files names the tape bytes it ran on, replays no
/// further than that tape holds, and reports the boot count its tape's reset list
/// predicts for the prefix it actually covered.
///
/// ★ The boot law is **not** a test of prefix-versus-window (that is P5c69's claim,
/// carried by the producers' source lines): it would be `1 + resets in [from,
/// from+frames)` under a window reading and the two formulas agree on all eighteen
/// rows, because no row's `from` sits past a reset its tape records. The law is
/// pinned anyway - it is what makes a re-recorded band with an extra reset a red
/// test - but reading it as evidence about windows would over-read it.
#[test]
fn every_sweep_row_is_checked_against_the_tape_it_names() {
    let mut rows = Vec::new();
    for (file, expected_rows, sha_hex) in [
        ("p5b122_runs.json", 12usize, 16usize),
        ("p5b126_runs.json", 6, 8),
    ] {
        let parsed = read_runs_rows(evidence(file));
        assert_eq!(parsed.len(), expected_rows, "{file}: row count moved");
        for row in &parsed {
            assert_eq!(
                row.tape_sha.len(),
                sha_hex,
                "{file} row {}: recorded tape_sha is {} hex, not {sha_hex}",
                row.tag.clone().unwrap_or_else(|| row.band.clone()),
                row.tape_sha.len()
            );
        }
        rows.extend(parsed);
    }
    assert_eq!(rows.len(), 18, "the two files together hold 18 rows");

    let cache: BTreeMap<String, _> = TAPE_BY_BAND
        .iter()
        .map(|(band, _)| ((*band).to_string(), tape(band)))
        .collect();
    for row in &rows {
        let source = cache
            .get(&row.band)
            .unwrap_or_else(|| panic!("band {:?} is not in TAPE_BY_BAND", row.band));
        no_findings(&row.band, &audit_row(row, source));
    }

    // Non-vacuity of the boot law: it is only meaningful because some tape has a
    // reset at all, and one row's prefix ends before it while another's runs past it.
    let short = rows
        .iter()
        .find(|r| r.band == "bossinj" && r.tag.as_deref() == Some("n_bossinj"))
        .expect("the short bossinj row");
    let long = rows
        .iter()
        .find(|r| r.band == "bossinj" && r.tag.as_deref() == Some("w_bossinj"))
        .expect("the long bossinj row");
    let source = cache.get("bossinj").expect("bossinj tape");
    assert_eq!(
        source.resets,
        vec![34_214],
        "the bossinj tape's reset moved, so this pair is no longer the witness"
    );
    assert_eq!((short.boots, long.boots), (1, 2), "the pair's boots moved");
    assert_eq!(boots_predicted(source, short.from + short.frames), 1);
    assert_eq!(boots_predicted(source, long.from + long.frames), 2);
}

/// Each of this crate's three dispatch bands declares the full digest of the tape it
/// was cut from, and that digest is the file on disk — not a sibling, not a later
/// re-record. This is the hop a `tape_sha` prefix cannot make (a prefix is 32 bits) and
/// the reason the input tapes are now pinned in the manifest: the zeros this crate
/// quotes about `$23`, about `M`, about slot coverage, are all zeros *on these bytes*.
#[test]
fn each_channel_declares_the_tape_it_was_really_cut_from() {
    for (band, path) in [
        ("play1", default_dispatch_channel_play1_path()),
        ("advL4", default_dispatch_channel_advl4_path()),
        ("fuzz_long", default_dispatch_channel_fuzz_long_path()),
    ] {
        let channel = read_dispatch_channel(&path);
        let shown = path.display().to_string();
        no_findings(
            band,
            &audit_channel_source(band, &channel.meta.src_sha, &tape(band)),
        );
        assert_eq!(
            channel.meta.tape,
            format!("tape_{}", if band == "play1" { "play1" } else { band }),
            "{shown}: the channel's own tape name changed"
        );
    }
}

/// The external interventions on every band, pinned frame by frame: both kinds.
///
/// Read this table as the answer to "what in these recordings did the machine not
/// write itself": three bands are clean, two poke this crate's own `$34`, `bossinj`
/// also plants `$0423` at the very frame its window starts, and `L06` plants the
/// gate's operand. `bossinj`'s `$423` and `L06`'s `$0422` are *not* cells this crate
/// reads today, which is why the leg reports nothing for them - see the test below for
/// what that non-report is and is not worth.
///
/// The second kind is the reset table below. A reset is the most external write a
/// recording can carry - whoever produced the band booted the machine from outside -
/// and this crate's boot law counts exactly those frames, so without this table
/// [`boots_predicted`] is arithmetic over an unpinned input. Three tapes carry no
/// `resets` field at all, and [`read_input_tape`] reads that absence as "no reset
/// recorded": pinning it here means that reading is a claim about these bytes, not a
/// parsing accident.
#[test]
fn every_bands_external_writes_are_pinned() {
    let empty: BTreeMap<(u16, u8), Vec<u64>> = BTreeMap::new();
    let census: BTreeMap<_, _> = TAPE_BY_BAND
        .iter()
        .map(|(band, _)| ((*band).to_string(), poke_census(&tape(band))))
        .collect();
    for clean in ["play1", "2p", "fuzz_long"] {
        assert_eq!(census[clean], empty, "{clean}: this band was clean");
    }
    assert_eq!(
        census["advL4"],
        BTreeMap::from([(
            (0x0034, 0x01),
            vec![6334, 6651, 6968, 8185, 8802, 9119, 9436, 10053, 10370, 10687, 11004, 11321]
        )]),
        "advL4's poke census moved"
    );
    assert_eq!(
        census["play_l12"],
        BTreeMap::from([(
            (0x0034, 0x01),
            vec![5800, 5820, 6472, 7737, 8387, 8407, 9058, 9120, 9346, 9366, 9386]
        )]),
        "play_l12's poke census moved"
    );
    assert_eq!(
        census["bossinj"],
        BTreeMap::from([
            ((0x0034, 0x01), vec![5800, 5820, 6472, 7737, 8387]),
            ((0x0423, 0x12), vec![23849]),
        ]),
        "bossinj's poke census moved"
    );
    assert_eq!(
        census["L06"],
        BTreeMap::from([((0x0422, 0x06), vec![2599])]),
        "L06's poke census moved: this is the write their P5b128 says stands behind \
         the band's mode == 6"
    );

    // The other kind of write from outside: resets. Pinned per band, in file order,
    // because the boot law the sweep rows are checked against counts precisely these
    // frames - and because `boots` is the one column of the producers' table that is a
    // *derived* quantity, so it is the column a stale assumption moves silently.
    let resets: BTreeMap<_, Vec<u64>> = TAPE_BY_BAND
        .iter()
        .map(|(band, _)| ((*band).to_string(), tape(band).resets.clone()))
        .collect();
    assert_eq!(
        resets,
        BTreeMap::from([
            ("play1".to_string(), Vec::new()),
            ("advL4".to_string(), Vec::new()),
            ("fuzz_long".to_string(), Vec::new()),
            ("2p".to_string(), Vec::new()),
            ("play_l12".to_string(), vec![48_584, 82_110]),
            ("L06".to_string(), vec![26_099]),
            ("bossinj".to_string(), vec![34_214]),
        ]),
        "a band's reset table moved: every boot count for that band is now stale, and          the boot law stops being a witness for the rows that straddle the moved frame"
    );

    // The frame the bossinj rows start at *is* the frame of its `$0423` write: their
    // `--mode=idle` feed starts there too, so the band's opening state is planted rather
    // than replayed. Checking that against the rows themselves (rather than that the file
    // exists) is what makes the sentence above falsifiable - a re-record that replays from
    // frame 0 leaves the pins intact and this leg red.
    let plant_frame = census["bossinj"]
        .get(&(0x0423, 0x12))
        .and_then(|frames| frames.first())
        .copied()
        .expect("bossinj plants $0423 somewhere");
    for file in ["p5b122_runs.json", "p5b126_runs.json"] {
        for row in read_runs_rows(evidence(file)) {
            if row.band == "bossinj" {
                assert_eq!(
                    row.from,
                    plant_frame,
                    "{file} row {:?} starts at frame {}, which is not the frame bossinj's \
                     tape plants $0423 ({plant_frame}): the opening state of that window is \
                     no longer the planted one",
                    row.tag.clone().unwrap_or_else(|| row.band.clone()),
                    plant_frame
                );
            }
        }
    }
}

/// `$34` is the one cell where the two lines meet: it is what the P5b35 collector
/// carries as the hit gate's entry-context byte five ([`double_dragon_ii::hitgate::ZP_MODE`]),
/// and it is what `tape_advL4` and `tape_play_l12` poke. So the leg fires on real data,
/// on this crate's own bands, and reports what it is: a label about provenance.
///
/// The follow-up question is the one that decides whether any claim of ours is
/// affected - did the planted value ever reach a row this crate reads? It did not: the
/// live `$34` domain on the affected bands is `{00, 11}` (and `{80}` on the clean `2p`),
/// which excludes `$01`. Pinned, because a re-record can change it.
///
/// ★ `L06`'s write to `$0422` produces **no** finding, because nothing here reads that
/// cell yet. That silence is exactly as cheap to lose as it is useful: if a future rule
/// starts carrying the gate's operand, the same leg starts reporting that band - which
/// is why the range table is asserted below rather than trusted.
#[test]
fn a_planted_value_on_a_carried_cell_is_reported_and_then_counted() {
    let mut reported = BTreeMap::new();
    for (band, _) in TAPE_BY_BAND {
        let findings = audit_pokes(band, &tape(band));
        if !findings.is_empty() {
            reported.insert(*band, findings.len());
        }
    }
    assert_eq!(
        reported,
        BTreeMap::from([("advL4", 12usize), ("bossinj", 5), ("play_l12", 11)]),
        "the set of bands whose pokes land on a cell this crate reads changed"
    );

    // Containment: per live band, the $34 values this crate actually holds, against
    // the values its tape plants.
    let live = read_hitgate_live(default_hitgate_live_path());
    let mut domains: BTreeMap<&str, BTreeSet<u8>> = BTreeMap::new();
    for row in &live.rows {
        domains
            .entry(&row.tape)
            .or_default()
            .insert(row.key[5]) // ("m34", 5) - the slot plant_and_readback fills.
            ;
    }
    assert_eq!(
        domains,
        BTreeMap::from([
            ("advl4", BTreeSet::from([0x00, 0x11])),
            ("p12", BTreeSet::from([0x00, 0x11])),
            ("2p", BTreeSet::from([0x80])),
        ]),
        "the live $34 domain moved; re-read the containment claim below"
    );

    // Containment against **one** tape per live band. The labels are resolved through
    // the producer's own recipe (see `the_live_fixture_names_its_tape_through_the_producers_recipe`),
    // so `p12` is `play_l12` because the recipe line says that dump came from
    // `--tape tape_play_l12`, not because a letter said so. P5c70 asserted both
    // candidates while the label was open; the witness exists, so the claim narrows.
    for (live_band, band) in [("advl4", "advL4"), ("p12", "play_l12"), ("2p", "2p")] {
        let seen = &domains[live_band];
        assert!(!seen.is_empty(), "live band {live_band} has no rows");
        let planted: BTreeSet<u8> = poke_census(&tape(band))
            .into_iter()
            .filter(|((address, _), _)| *address == 0x0034)
            .map(|((_, value), _)| value)
            .collect();
        let overlap: Vec<u8> = seen.intersection(&planted).copied().collect();
        assert!(
            overlap.is_empty(),
            "live band {live_band} (= {band}) holds ${overlap:02x?} at $34, which that \
             tape plants from outside: the value in these rows is no longer \
             distinguishable from a poked one"
        );
    }

    // The stronger half, and the reason the check above is not an accident of where the
    // rows were cut from: **the plants sit inside the very window those rows came from.**
    // `advl4` was cut from frames [0, 11200) of a 60,000-frame tape and eleven of its
    // twelve `$34` plants fall in that stretch (only f11321 is past it); `p12` was cut
    // from [0, 13200) and all eleven of its plants fall inside. So the machine was being
    // poked all through the span this crate's live rows were sampled from, and none of
    // those rows carries the planted byte.
    let mut inside: BTreeMap<String, usize> = BTreeMap::new();
    for binding in &recipe_label_bindings(default_hitgate_recipe_path()) {
        let count = poke_census(&tape(&binding.band))
            .into_iter()
            .filter(|((address, _), _)| *address == 0x0034)
            .map(|(_, frames)| frames.iter().filter(|f| **f < binding.frames).count())
            .sum();
        inside.insert(binding.label.clone(), count);
    }
    assert_eq!(
        inside,
        BTreeMap::from([
            ("advl4".to_string(), 11usize),
            ("p12".to_string(), 11),
            ("2p".to_string(), 0),
        ]),
        "the number of $34 plants falling inside the window the live rows were cut from \
         moved: either the recipe moved or the tape did, and with it the reach of the \
         containment claim above"
    );
}

/// Which tape is behind a live-fixture band label - resolved from the producer's own
/// reproduce section, not from prose.
///
/// The fixture rows carry a `tape` field that is **not a tape name**: `hitgate_grid.js`
/// sets it to the `--json` basename it was fed, minus `hg_` and `.jsonl`. So `p12` names
/// an output file, and which tape was dumped into that file is stated in exactly one
/// landed place. Two facts fall out that this crate had been unable to state before:
/// every live band is cut from a span that never reaches its tape's first reset (so the
/// hit-gate grid carries no boot-boundary caveat), and the `$34` windows are much shorter
/// than the tapes themselves (11,200 of 60,000 and 13,200 of 100,000) - which is what the
/// containment claim in the test above has to be read against.
#[test]
fn the_live_fixture_names_its_tape_through_the_producers_recipe() {
    let bindings = recipe_label_bindings(default_hitgate_recipe_path());
    let resolved: BTreeMap<&str, (&str, u64)> = bindings
        .iter()
        .map(|b| (b.label.as_str(), (b.band.as_str(), b.frames)))
        .collect();
    assert_eq!(
        resolved,
        BTreeMap::from([
            ("2p", ("2p", 11_000)),
            ("advl4", ("advL4", 11_200)),
            ("p12", ("play_l12", 13_200)),
        ]),
        "a live-fixture label is no longer bound to this tape and frame count: the \
         containment claim in the test above is now quoting a span that was never cut"
    );

    // Every label the fixture actually carries is bound, and nothing is bound that the
    // fixture does not carry - the join has no orphan on either side.
    let live = read_hitgate_live(default_hitgate_live_path());
    let live_labels: BTreeSet<&str> = live.rows.iter().map(|r| r.tape.as_str()).collect();
    assert_eq!(
        live_labels,
        BTreeSet::from(["2p", "advl4", "p12"]),
        "the live fixture's band labels moved"
    );
    for binding in &bindings {
        assert!(
            TAPE_BY_BAND.iter().any(|(name, _)| *name == binding.band),
            "the recipe names band {:?}, which this crate pins no tape for",
            binding.band
        );
        // Scope fact, free of charge: none of these windows reaches its tape's first
        // reset, so no live row straddles a boot.
        assert_eq!(
            boots_predicted(&tape(&binding.band), binding.frames),
            1,
            "band {} was replayed across a boot inside its live-window, so the hit-gate \
             grid is no longer single-boot evidence",
            binding.band
        );
    }
}

/// The range table is the whole authority of this file for "does a poke matter to us",
/// so its own shape is checked: sorted, non-overlapping (an overlapping range would
/// silently shadow a cell behind the first match), and answering for the two cells this
/// batch is actually about.
#[test]
fn the_carrying_table_cannot_shadow_a_cell() {
    for pair in CARRYING_CELLS.windows(2) {
        assert!(
            pair[0].0 <= pair[0].1 && pair[0].1 < pair[1].0,
            "ranges {:?} and {:?} are out of order or overlap",
            pair[0],
            pair[1]
        );
    }
    assert_eq!(
        carrying_rule(0x0034),
        Some("hitgate::ZP_MODE (live entry-context byte 5)"),
        "$34 stopped being carried"
    );
    assert_eq!(
        carrying_rule(0x0422),
        None,
        "$0422 is now carried: L06's planted mode becomes a finding, and that is a \
         claim about a rule, not a table edit"
    );
}

/// Everything above can only report what these files happen to contain, so the same
/// legs are shown firing on built fixtures - including the control, which is what stops
/// "fires" from meaning "runs".
#[test]
fn the_legs_fire_when_the_tape_moves_underneath_a_row() {
    let honest = || double_dragon_ii::bandprovenance::InputTape {
        digest: "ab".repeat(32),
        frame_count: 1_000,
        pokes: vec![double_dragon_ii::bandprovenance::Poke {
            frame: 10,
            writes: vec![(0x0020, 1)],
        }],
        resets: vec![500],
        softlock_at: None,
    };
    let row = || double_dragon_ii::bandprovenance::RunsRow {
        tag: Some("t".to_string()),
        band: "fixture".to_string(),
        from: 0,
        frames: 800,
        boots: 2,
        tape_sha: "abababab".to_string(),
    };

    let base = honest();
    no_findings("control", &audit_row(&row(), &base));
    no_findings("control pokes", &audit_pokes("fixture", &base));

    let mut moved = honest();
    moved.resets = vec![900];
    assert_eq!(
        audit_row(&row(), &moved),
        vec![ProvenanceFinding::BootsLawViolated {
            band: "fixture".to_string(),
            tag: Some("t".to_string()),
            prefix_end: 800,
            recorded: 2,
            predicted: 1,
        }],
        "a reset moved across the prefix boundary and the boot count went unreported"
    );

    let mut rehashed = honest();
    rehashed.digest = "ff".repeat(32);
    let findings = audit_row(&row(), &rehashed);
    assert!(
        matches!(findings[0], ProvenanceFinding::TapeDigestMismatch { .. }),
        "a re-recorded tape went unreported: {findings:?}"
    );

    let mut short = honest();
    short.frame_count = 500;
    assert!(
        matches!(
            audit_row(&row(), &short)[0],
            ProvenanceFinding::TapeTooShort { .. }
        ),
        "a row replaying past the end of its tape went unreported"
    );

    let mut planted = honest();
    planted.pokes = vec![double_dragon_ii::bandprovenance::Poke {
        frame: 42,
        writes: vec![(0x0316, 4)],
    }];
    assert_eq!(
        audit_pokes("fixture", &planted),
        vec![ProvenanceFinding::PokeOnCarriedCell {
            band: "fixture".to_string(),
            frame: 42,
            address: 0x0316,
            value: 4,
            rule: "mlayer::DISTANCE_BASE ($0316,x; R-MOVE-1's d)",
        }],
        "a poke onto the distance parameter went unreported"
    );
}

/// Every channel file this crate quotes counts from was cut from a tape that does not
/// reset inside the frames it covered, so neither direction of the compiled-table
/// distortion can reach those counts: no second boot means no stale wrapper left
/// counting each arrival twice, and no fresh shell installed over a hook this crate's
/// numbers were taken through.
///
/// Forensic context: their P5b131 reported the fingerprint of the first direction
/// (`+14243` on `L06`, `+115` on `bossinj`, `+26556` on `play_l12`, `+0` on the bands
/// that never reset) and asked which cited readings sit in that range. None do, and
/// the reason is read out of the files: the window from the channel's own `meta`, the
/// reset list from the tape's.
#[test]
fn every_cited_channel_count_lives_inside_one_boot() {
    let findings = audit_cited_channels();
    assert!(
        findings.is_empty(),
        "quoted channel counts straddle a boot: {}",
        findings
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" / ")
    );

    // The registry's own shape: unique files, registered bands, and a window for
    // everything except the rosters, which are admitted on the tape side instead.
    let files: BTreeSet<&str> = CITED_CHANNELS.iter().map(|c| c.file).collect();
    assert_eq!(files.len(), CITED_CHANNELS.len(), "duplicate registry row");
    for cited in CITED_CHANNELS {
        assert!(
            TAPE_BY_BAND.iter().any(|(name, _)| *name == cited.band),
            "{}: band {:?} unregistered",
            cited.file,
            cited.band
        );
    }
    assert_eq!(
        CITED_CHANNELS
            .iter()
            .filter(|c| c.window == Window::FrameRows)
            .count(),
        6,
        "the six frame-row trace goldens are the only row-counted channels"
    );
    assert_eq!(
        CITED_CHANNELS
            .iter()
            .filter(|c| c.window == Window::NotNeeded)
            .count(),
        3,
        "three station rosters, one per reset-free band"
    );

    // Which rows the leg is actually deciding rather than waving through: only a band
    // with a reset can fail, so the set of such rows is the leg's whole subject.
    let resetful: Vec<&str> = CITED_CHANNELS
        .iter()
        .filter(|c| !tape(c.band).resets.is_empty())
        .map(|c| c.file)
        .collect();
    assert_eq!(
        resetful,
        vec!["p89_theta_bind_tape_play_l12.jsonl"],
        "the deciding row set moved: {resetful:?}"
    );
    for band in ["play1", "advL4", "fuzz_long", "2p"] {
        assert!(
            tape(band).resets.is_empty(),
            "band {band} gained a reset, which moves the reset-free half of this leg onto windows"
        );
    }
}

/// The claim "this count was taken inside one boot" only means anything if the frames
/// it covers really began at frame `0`. Every channel in the registry is a prefix today,
/// and that used to be an assumption the walk never looked at; now it is read back out of
/// the files. Two shapes are refused: a `meta` line that names a start frame, and a row
/// stream whose first row is not frame `0`.
///
/// Forensic context, both from their side: their P5b127 caught their own instrument doing
/// the mirror mistake (`tools/p126_head_side_attrib.js:145` counted from frame `0` while
/// `--from` claimed otherwise, so their "window" column was a prefix band) and their
/// P5b133 registered 59 files whose window cannot be read at all. Neither is a problem in
/// the files this crate quotes — `from` appears there only as the *name of another
/// channel* — which is exactly why the exemption is pinned rather than unnoticed.
#[test]
fn a_channel_that_declares_where_its_rows_start_is_refused_as_a_prefix() {
    let meta = |text: &str| -> serde_json::Value {
        serde_json::from_str(text).unwrap_or_else(|e| panic!("bad fixture: {e}"))
    };
    assert_eq!(
        declared_window_start(&meta(r#"{"tape":"tape_play1","budget":6000}"#)),
        None,
        "the shape every cited channel has today must read as no start declared"
    );
    assert_eq!(
        declared_window_start(&meta(
            r#"{"tape":"tape_play_l12","frames":33526,"from":48584}"#
        )),
        Some(("from", 48_584)),
        "the key their own runner uses for a true window must be caught"
    );
    assert_eq!(
        declared_window_start(&meta(r#"{"frames":6000,"start":0}"#)),
        Some(("start", 0)),
        "an explicit prefix is still a prefix"
    );
    assert_eq!(
        declared_window_start(&meta(r#"{"frames":6000,"from":"A.tape_play1.jsonl"}"#)),
        None,
        "a `from` holding a file name is provenance, not an offset"
    );
    assert_eq!(
        declared_window_start(&meta(
            r#"{"srcFrames":6000,"skipFrames":2600,"from":"x.jsonl"}"#
        )),
        Some(("skipFrames", 2_600)),
        "a start spelled another registered way must not slip through"
    );

    let cited = CitedChannel {
        file: "synthetic.jsonl",
        band: "play1",
        window: Window::Meta("frames"),
        under_tapes: false,
    };
    assert_eq!(
        prefix_claim_finding(
            &cited,
            &WindowClaim {
                prefix_end: 33_526,
                start: Some(("from", 48_584)),
            }
        ),
        Some(BootFinding::WindowNotAPrefix {
            file: "synthetic.jsonl".to_string(),
            key: "from",
            start: 48_584,
            declared: 33_526,
        }),
        "a window handed to the leg as a prefix must be refused"
    );
    assert_eq!(
        prefix_claim_finding(
            &cited,
            &WindowClaim {
                prefix_end: 6000,
                start: None
            }
        ),
        None,
        "a silent meta line stays a prefix"
    );
    assert_eq!(
        prefix_claim_finding(
            &cited,
            &WindowClaim {
                prefix_end: 6000,
                start: Some(("start", 0))
            }
        ),
        None,
        "declaring frame zero out loud says prefix"
    );

    // The live side: nothing in the registry declares a start, and the three files that
    // do carry the key carry it as a name.
    let mut started = Vec::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    for entry in CITED_CHANNELS {
        let claim = cited_window(entry).unwrap_or_else(|reason| panic!("{reason}"));
        if let Some(claim) = claim {
            if let Some((key, start)) = claim.start.filter(|(_, start)| *start != 0) {
                started.push(format!("{}:{key}@{start}", entry.file));
            }
        }
        if entry.under_tapes {
            continue;
        }
        let text = std::fs::read_to_string(cited_channel_path(entry))
            .unwrap_or_else(|e| panic!("{}: {e}", entry.file));
        let line = text.lines().next().unwrap_or_default();
        let meta: serde_json::Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("{}: {e}", entry.file));
        if let Some(value) = meta.get("from") {
            named.insert(format!("{} = {}", entry.file, value));
        }
    }
    assert!(
        started.is_empty(),
        "a quoted channel started declaring a start frame: {started:?}"
    );
    let expected: BTreeSet<String> = ["advL4", "fuzz_long", "play1"]
        .iter()
        .map(|band| format!("p111_e0_channel_tape_{band}.jsonl = \"A.tape_{band}.jsonl\""))
        .collect();
    assert_eq!(
        named, expected,
        "the non-integer `from` exemption list moved; a numeric one must now be refused"
    );

    // And the row-stream shape is checked too: the six trace goldens start at frame 0,
    // which is what makes "last row's f plus one" a prefix end at all.
    for entry in CITED_CHANNELS
        .iter()
        .filter(|e| e.window == Window::FrameRows)
    {
        let claim = cited_window(entry).expect("a trace golden must parse");
        assert_eq!(
            claim.map(|claim| claim.start),
            Some(Some(("f", 0))),
            "{}: the first row is no longer frame 0",
            entry.file
        );
    }
}

/// Each condition the leg can refuse on, aimed at a tape built in place. Without these
/// the single-boot claim would be a walk that prints nothing whatever the bytes say.
#[test]
fn the_boot_leg_refuses_each_of_its_four_conditions() {
    let at = |resets: Vec<u64>, frames: usize, end: Option<u64>| {
        let tape = InputTape {
            digest: "0".repeat(64),
            frame_count: frames,
            pokes: Vec::new(),
            resets,
            softlock_at: None,
        };
        audit_prefix_against_tape("synthetic.jsonl", "play1", end, &tape)
    };

    // A reset inside the window is the distortion's precondition.
    let inside = at(vec![3000, 9000], 60_000, Some(6000));
    assert_eq!(
        inside,
        vec![BootFinding::ResetInsideWindow {
            file: "synthetic.jsonl".to_string(),
            band: "play1".to_string(),
            prefix_end: 6000,
            reset_frame: 3000,
        }],
        "a reset inside the window must be refused: {inside:?}"
    );

    // The same reset beyond the window is nothing at all: the leg is about straddling,
    // not about tape length.
    assert!(
        at(vec![9000], 60_000, Some(6000)).is_empty(),
        "a reset past the end of the window is not a finding"
    );

    // A roster on a band that does reset cannot be waved through.
    let unknowable = at(vec![26099], 60_000, None);
    assert_eq!(
        unknowable,
        vec![BootFinding::WindowUnknowable {
            file: "synthetic.jsonl".to_string(),
            band: "play1".to_string(),
            first_reset: 26099,
        }],
        "no window plus a resetting band is a refusal, not a pass: {unknowable:?}"
    );

    // A window longer than the tape is refused even when nothing resets.
    let beyond = at(vec![], 60_000, Some(60_001));
    assert_eq!(
        beyond,
        vec![BootFinding::WindowBeyondTape {
            file: "synthetic.jsonl".to_string(),
            band: "play1".to_string(),
            prefix_end: 60_001,
            frame_count: 60_000,
        }],
        "a window past the tape's end must be refused: {beyond:?}"
    );

    // The live case for the only deciding row: play_l12 resets twice, both past the
    // 13,200 frames that channel covered.
    let l12 = tape("play_l12");
    assert_eq!(l12.resets, vec![48584, 82110], "play_l12 reset list moved");
    assert!(
        audit_prefix_against_tape(
            "p89_theta_bind_tape_play_l12.jsonl",
            "play_l12",
            Some(13200),
            &l12
        )
        .is_empty(),
        "the deciding row's own numbers stopped passing"
    );
}
