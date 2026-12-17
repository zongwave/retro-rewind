//! Is the cell a quoted count came from one an idiom shell sits on?
//!
//! **No `R-*` name appears in this file, and none should be added.** Nothing here
//! reaches [`double_dragon_ii::Game::tick`]: these legs audit the *instrument*,
//! not the machine, and they add no reading of any count.
//!
//! What is claimed, and only this:
//! * the idiom layer's own roster — read from the 19 registered module files and
//!   cross-checked against the registry that decides which of them are loaded —
//!   declares 919 entry-cell declarations over 918 distinct cells, one of which
//!   (`$148DD`) is declared by two modules, every one of them at or above `$8000`;
//! * the bypass that makes an entry cell a special shape for a hook is still in
//!   `shell.js` twice, and the two lines in `machine.js` that install a shell and
//!   remember the original are still there;
//! * **the declaration is not the install**: the 19 modules' `0x…: makeShell(…)`
//!   tables are parsed separately and must equal their `entryPhys:` declarations
//!   cell for cell (919 lines over the same 918 cells), because "a second boot
//!   re-assigns this cell, so it cannot stack my wrapper" is a statement about the
//!   install line;
//! * every station this crate quotes a per-station count for carries an
//!   `entry_cell` flag that the roster re-derives — a drift is a finding;
//! * of the ten cells `tools/domain_trace.js` hooks to write the `mev`/`rd` keys
//!   of the trace goldens, **nine are entry cells** and one (`$080C7`) is not;
//! * the two per-station channels this crate reads put 13 of their roster rows
//!   (`p104`) and 6 (`p107`) on entry cells, recomputed per band from the files.
//!
//! * a second, opposite distortion exists and is now measured: `enableCompiled`
//!   takes the compiled table through `require`, so one process boots into the
//!   *same* table. A hook on an entry cell can therefore miss a passage
//!   (under-count); a hook on a plain cell that no re-boot rebuilds keeps a
//!   wrapper from an earlier boot and reads each arrival `k` times (over-count).
//!   The register's two axes derive the third, and they split 9 / 9 / 8 / 3;
//! * the pinned P5b122 sweep read the under-counting side on six bands x two
//!   windows — `bypass`/`hookonly`/`true_orph` are 0 in all twelve rows, including
//!   the three-boot band — and the pinned probe read the over-counting side as a
//!   clean `k`-fold that touches the dispatch side only, never the retire side.
//!
//! What a pass does **not** buy: that any of those nine cells *was* re-entered —
//! nor that any of the nine plain cells *was* multiplied. Both are exposures, and
//! the twelve-row zero says only that the under-count side was not observed on the
//! bands measured, by one instrument, on one entry cell.
//!
//! Producer and contract: `workshop/idiom/*` (producer-side), `specs/gamediff/README.md`.

use double_dragon_ii::bf_branch::{self, BfReadChannel, CmpBrChannel};
use double_dragon_ii::idiomshell::{
    self, audit, audit_instrument, audit_passage, audit_probe, boot_sites, flag_stations,
    parse_boot_split, parse_entries, parse_installs, parse_passage_rows, poke_feed_shapes,
    read_entries, read_text, registry_modules, reset_feed_sites, shell_bypass_count, skew,
    BootSplit, CITED_STATIONS, IDIOM_MODULES, INSTRUMENTS, SHELL_BYPASS_EXPECT, TRACE_HOOKS,
};
use std::collections::BTreeSet;

fn entries() -> idiomshell::Entries {
    read_entries().expect("the idiom roster must be readable; a missing module is a finding")
}

fn texts() -> (String, String, String, String, String, String) {
    (
        idiomshell::read_text(&idiomshell::default_index_path())
            .expect("idiom/index.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_shell_path())
            .expect("idiom/shell.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_machine_path())
            .expect("boards/dd2/machine.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_trace_tool_path())
            .expect("tools/domain_trace.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_hislot_tool_path())
            .expect("tools/p81_hislot_intervene.js is a registered channel"),
        read_text(&idiomshell::default_bf_stream_tool_path())
            .expect("tools/p101_bf_stream.js is a registered channel"),
    )
}

/// The register's rows, each paired with the bytes it names. Named pairing, not
/// positional: three tools of the same language with no compiler behind them.
fn handed(t: &(String, String, String, String, String, String)) -> [idiomshell::Handed<'_>; 3] {
    [
        idiomshell::Handed {
            file: idiomshell::TRACE_TOOL_FILE,
            text: &t.3,
        },
        idiomshell::Handed {
            file: idiomshell::HISLOT_TOOL_FILE,
            text: &t.4,
        },
        idiomshell::Handed {
            file: idiomshell::BF_STREAM_TOOL_FILE,
            text: &t.5,
        },
    ]
}

/// The roster is the shape the audit assumes, and the two counts that differ by
/// exactly the shared cell are stated rather than remembered.
#[test]
fn the_roster_declares_919_entries_over_918_cells_with_one_shared() {
    let e = entries();
    assert_eq!(
        e.decls, 919,
        "entryPhys declarations across the registered modules"
    );
    assert_eq!(e.distinct.len(), 918, "distinct entry cells");
    assert_eq!(
        e.by_module.values().sum::<usize>(),
        919,
        "per-module sums must add up to the declaration count, so a within-module duplicate is visible"
    );
    let shared: Vec<u32> = e.shared.keys().copied().collect();
    assert_eq!(shared, vec![0x1_48dd], "exactly one cell is declared twice");
    assert_eq!(e.shared[&0x1_48dd], vec!["math.js".to_string()]);
    assert!(
        e.distinct.iter().all(|ph| *ph >= 0x8000),
        "an entry cell below $8000 would not be in the swappable PRG window"
    );
    assert_eq!(IDIOM_MODULES.len(), 19);
}

/// The registry, not the filesystem, decides which modules become shells: a
/// module the machine loads but this crate does not read would leave holes in
/// every "no shell sits here" this crate states.
#[test]
fn the_registry_and_the_registered_module_list_are_the_same_set() {
    let (index, _, _, _, _, _) = texts();
    let reg: BTreeSet<String> = registry_modules(&index).into_iter().collect();
    assert_eq!(reg.len(), 19, "the registry names 19 modules");
    let mine: BTreeSet<String> = IDIOM_MODULES.iter().map(|s| (*s).to_string()).collect();
    assert_eq!(reg, mine, "registry and IDIOM_MODULES");
    assert!(
        !reg.contains("shell.js"),
        "the shell factory declares no routine"
    );
    assert!(!reg.contains("index.js"));
}

/// Every premise, re-read this run. An empty finding list is the whole claim.
#[test]
fn the_bypass_and_the_install_are_still_where_the_labels_say_they_are() {
    let e = entries();
    let t = texts();
    let (index, shell, machine) = (&t.0, &t.1, &t.2);
    assert_eq!(audit(&e, index, shell, machine, &handed(&t)), Vec::new());
    assert_eq!(
        shell_bypass_count(shell),
        SHELL_BYPASS_EXPECT,
        "one occurrence per shell shape"
    );
    assert!(shell.contains(idiomshell::SHELL_MARK));
    assert_eq!(
        idiomshell::install_site_lines(machine),
        1,
        "exactly one line assigns the shell, unconditionally"
    );
    assert!(machine.contains(idiomshell::MACHINE_ORIG));
}

/// A malformed declaration is refused: a set that quietly lost a cell would turn
/// "bypass-prone" into "clean", which is the direction that hurts.
#[test]
fn a_malformed_or_missing_declaration_is_an_error_not_a_smaller_set() {
    let bad = [
        "entryPhys: 8000,",
        "entryPhys: 0xzz12,",
        "entryPhys: 0x1234567,",
        "entryPhys:,",
    ];
    for text in bad {
        let err = parse_entries("m.js", text).expect_err("must refuse");
        assert!(
            matches!(err, idiomshell::ReadErr::BadLiteral { .. }),
            "{text} parsed as {err}"
        );
    }
    let empty = parse_entries("m.js", "const routines=[];").expect_err("no entries");
    assert!(matches!(empty, idiomshell::ReadErr::NoEntries(_)));
    // The good shape still parses next to the refusals, so the leg is not red
    // because the parser never accepts anything.
    assert_eq!(
        parse_entries("m.js", "{ entryPhys: 0x0b14b, }")
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        vec![0x0b14b]
    );
}

/// A declared entry cell is only special because a shell is *installed* on it:
/// `applyIdioms` assigns `M[entry] = shell` unconditionally, so the next boot in
/// the same process re-assigns the cell and discards whatever wrapper an
/// instrument had put there. The declaration and that assignment are two separate
/// texts, so both are parsed and compared cell by cell — a declaration with no
/// install line would make every "this cell is rebuilt, so my wrapper cannot
/// stack" claim in this file be about a cell nothing ever writes to.
///
/// Cross-witness (not read here, cited by content): the forensic line measured the
/// same direction on this crate's kernel cell — `p5b132_compiletable_class.json`
/// (sha256 `17334c84bbbe79d52a9b305eabba402823499491d7403737c1b30094fa95fdab`,
/// their P5b132) records `tableSharedAcrossBoots: true` and classes `misc:kern9E38`
/// as `orig`, i.e. after a second boot the cell holds the idiom shell again and not
/// their wrapper. Their `own`/`orig` tally (13/15) covers *their* stations, and six
/// of their 34 rows carry `class: null` because the physical cell repeats under
/// another tag — which is why this leg reads the two idiom texts and never their
/// tag strings.
#[test]
fn an_entry_cell_is_installed_as_well_as_declared() {
    let e = entries();
    assert_eq!(e.installs.len(), 19, "one install table per module");
    let mut installed_lines = 0usize;
    let mut union: BTreeSet<u32> = BTreeSet::new();
    for module in IDIOM_MODULES {
        let name = (*module).to_string();
        let declared = e
            .declared
            .get(&name)
            .unwrap_or_else(|| panic!("{name} declared set"));
        let installed = e
            .installs
            .get(&name)
            .unwrap_or_else(|| panic!("{name} install set"));
        assert_eq!(&declared.len(), &installed.len(), "{name}: set sizes");
        assert_eq!(
            declared, installed,
            "{name}: declaration set vs install set"
        );
        installed_lines += installed.len();
        union.extend(installed.iter().copied());
    }
    assert_eq!(installed_lines, 919, "one install line per declaration");
    assert_eq!(union, e.distinct, "the installed union is the entry set");
    // The two exposure classes this file quotes are read off the install text too,
    // not only off the declarations.
    assert!(union.contains(&0x09e38), "the kernel cell is installed");
    assert!(
        !union.contains(&0x080c7),
        "the dispatch-instant cell is installed by no module, so it is the plain one"
    );
    let t = texts();
    assert_eq!(
        audit(&e, &t.0, &t.1, &t.2, &handed(&t)),
        Vec::new(),
        "the install comparison is part of the premise audit"
    );
}

/// The install parser refuses to invent or lose a cell: a set that quietly dropped
/// one would move a cell from "a re-boot discards my wrapper here" to "nothing
/// rebuilds this cell", and that is the direction that turns an exposure into a
/// clean bill.
#[test]
fn a_shell_install_line_must_name_its_cell_as_a_key() {
    let bad = [
        "  makeShell(()=>D.gen[1], 1);",
        "0x09e38 = makeShell(()=>D.gen[0x09e38]);",
        "0x09e38: D.gen = makeShell(()=>0);",
        "0x1234567: makeShell(()=>0);",
        "$09e38: makeShell(()=>0);",
    ];
    for text in bad {
        let err = parse_installs("m.js", text).expect_err("must refuse");
        assert!(
            matches!(err, idiomshell::ReadErr::BadLiteral { .. }),
            "{text} parsed as {err}"
        );
    }
    let empty = parse_installs("m.js", "const routines = [];").expect_err("no installs");
    assert!(matches!(empty, idiomshell::ReadErr::NoEntries(_)));
    // The real shape, twice, plus whitespace around the key's colon.
    let good = "0x09e38: makeShell(()=>D.gen[0x09e38], 0x09e38, kern.spans, \"__idio_9e38\"),\n  0x080c7 :makeShell(()=>D.gen[0x080c7], 0x080c7, s.spans, \"__idio_80c7\"),";
    assert_eq!(
        parse_installs("m.js", good)
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        vec![0x080c7, 0x09e38]
    );
}

/// The register's own split, and the flag machinery demonstrated on a synthetic
/// roster so the leg cannot pass by checking an empty set.
#[test]
fn the_register_splits_into_prone_and_clean_and_flagging_has_teeth() {
    let prone: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| r.entry_cell)
        .map(|r| r.ph)
        .collect();
    let clean: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| !r.entry_cell)
        .map(|r| r.ph)
        .collect();
    assert_eq!(prone.len(), 19, "cited stations on a shell cell: {prone:?}");
    assert_eq!(
        clean.len(),
        10,
        "cited stations off a shell cell: {clean:?}"
    );
    assert_eq!(CITED_STATIONS.len(), prone.len() + clean.len());
    let mut e = entries();
    // Synthetic flip: the flagging machinery, not the real roster.
    e.distinct.insert(0x0b1ab);
    e.distinct.remove(&0x09e38);
    let flags = flag_stations(
        &e,
        ["ph$0b1ab", "0x09e38", "ph$0b14b", "not-a-cell"].into_iter(),
    );
    assert_eq!(flags.rows, 4);
    assert_eq!(flags.flagged_rows, 2, "{flags:?}");
    assert_eq!(flags.distinct(), 2);
    assert_eq!(flags.flagged[&0x0b1ab], 1);
    assert_eq!(flags.undecoded, vec!["not-a-cell".to_string()]);
    let pristine = entries();
    let real = flag_stations(&pristine, ["ph$0b1ab", "0x09e38", "ph$0b14b"].into_iter());
    assert_eq!(
        (real.flagged_rows, real.distinct()),
        (2, 2),
        "0x09e38 and 0x0b14b are prone"
    );
}

/// The control half of the register: the stations behind P5c61's three zeros are
/// not shell cells, while the kernel and the arms behind the trace goldens are.
#[test]
fn the_arm_stations_are_off_the_shell_and_the_kernel_stations_are_on_it() {
    let e = entries();
    for ph in [
        idiomshell::station_addr("ph$0b149").unwrap(),
        idiomshell::station_addr("ph$0b157").unwrap(),
        idiomshell::station_addr("ph$0b16c").unwrap(),
        idiomshell::station_addr("ph$0b19d").unwrap(),
        idiomshell::station_addr("ph$0b1a5").unwrap(),
        idiomshell::station_addr("ph$0b1ab").unwrap(),
        idiomshell::station_addr("ph$0b1b9").unwrap(),
        idiomshell::station_addr("ph$0b20f").unwrap(),
        0x080c7,
        0x181bd,
    ] {
        assert!(!e.is_entry(ph), "ph${ph:05x} unexpectedly carries a shell");
    }
    for ph in [
        0x0b14b, 0x080ad, 0x09e38, 0x09f30, 0x09f4a, 0x09f64, 0x09f7e, 0x09f49, 0x09f63, 0x09f7d,
        0x09f97,
    ] {
        assert!(e.is_entry(ph), "ph${ph:05x} unexpectedly has no shell");
    }
}

/// The goldens this crate diffs against were tapped through `cpu.compiled`, so the
/// cells the instrument chose decide whether its counts can be re-entered without
/// being seen. Nine of its ten cells are entry cells; the tenth is the dispatch
/// station `$080C7`, which no module claims.
#[test]
fn nine_of_the_ten_trace_instrument_hook_cells_carry_a_shell() {
    let e = entries();
    let (_, _, _, tool, _, _) = texts();
    let cells: BTreeSet<u32> = TRACE_HOOKS.iter().map(|h| h.cell).collect();
    assert_eq!(cells.len(), 10, "one K cell, one rd cell, four arm pairs");
    let prone: Vec<u32> = cells.iter().copied().filter(|c| e.is_entry(*c)).collect();
    assert_eq!(prone.len(), 9, "prone hook cells: {prone:?}");
    assert_eq!(cells.len() - prone.len(), 1, "the immune cell is $080C7");
    assert!(!e.is_entry(0x080c7));
    for hook in TRACE_HOOKS {
        assert!(
            tool.contains(hook.lit),
            "hook {} is no longer spelled `{}` in the pinned instrument",
            hook.event,
            hook.lit
        );
        let row = CITED_STATIONS
            .iter()
            .find(|r| r.ph == hook.cell)
            .unwrap_or_else(|| panic!("hooked cell ph${:05x} is not registered", hook.cell));
        assert_eq!(
            row.entry_cell,
            e.is_entry(hook.cell),
            "ph${:05x}",
            hook.cell
        );
    }
}

/// The two per-station channels this crate reads, split per band — the split is
/// recomputed from the files, never inherited from the batch that noticed it.
#[test]
fn the_two_per_station_channels_put_13_and_6_roster_rows_on_shells() {
    let e = entries();
    let read = [
        (bf_branch::default_bf_read_play1_path(), 69usize),
        (bf_branch::default_bf_read_advl4_path(), 82),
        (bf_branch::default_bf_read_fuzz_long_path(), 74),
    ];
    for (path, rows) in read {
        let ch = BfReadChannel::load(&path);
        let flags = flag_stations(&e, ch.rows.iter().map(|r| r.station.as_str()));
        assert_eq!(flags.rows, rows, "{}: roster rows", path.display());
        assert_eq!(flags.undecoded, Vec::<String>::new());
        assert_eq!(
            flags.flagged_rows,
            13,
            "{}: rows on a shell cell",
            path.display()
        );
        assert_eq!(
            flags.distinct(),
            8,
            "{}: distinct shell cells",
            path.display()
        );
    }
    let cmp = [
        (bf_branch::default_cmpbr_play1_path(), 23usize),
        (bf_branch::default_cmpbr_advl4_path(), 28),
        (bf_branch::default_cmpbr_fuzz_long_path(), 26),
    ];
    for (path, rows) in cmp {
        let ch = CmpBrChannel::load(&path);
        let flags = flag_stations(&e, ch.stations.iter().map(|s| s.station.as_str()));
        assert_eq!(flags.rows, rows, "{}: station rows", path.display());
        assert_eq!(
            flags.flagged_rows,
            6,
            "{}: rows on a shell cell",
            path.display()
        );
        assert_eq!(
            flags.distinct(),
            6,
            "{}: distinct shell cells",
            path.display()
        );
    }
}

/// No station may be quoted from those two channels while sitting on a shell cell
/// without a register row saying so.
#[test]
fn every_shell_cell_of_those_channels_is_named_by_the_register() {
    let e = entries();
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    for path in [
        bf_branch::default_bf_read_play1_path(),
        bf_branch::default_bf_read_advl4_path(),
        bf_branch::default_bf_read_fuzz_long_path(),
    ] {
        let ch = BfReadChannel::load(&path);
        seen.extend(
            flag_stations(&e, ch.rows.iter().map(|r| r.station.as_str()))
                .flagged
                .keys(),
        );
    }
    for path in [
        bf_branch::default_cmpbr_play1_path(),
        bf_branch::default_cmpbr_advl4_path(),
        bf_branch::default_cmpbr_fuzz_long_path(),
    ] {
        let ch = CmpBrChannel::load(&path);
        seen.extend(
            flag_stations(&e, ch.stations.iter().map(|s| s.station.as_str()))
                .flagged
                .keys(),
        );
    }
    assert_eq!(seen.len(), 8, "shell cells across both channels: {seen:?}");
    for ph in &seen {
        let row = CITED_STATIONS
            .iter()
            .find(|r| r.ph == *ph)
            .unwrap_or_else(|| panic!("ph${ph:05x} is on a shell and unregistered"));
        assert!(
            row.entry_cell,
            "ph${ph:05x} is registered as clean but is not"
        );
    }
}

/// The register's second axis: the bypass is a dispatch-layer hole, so "on a shell
/// cell" only demotes a number that was counted by wrapping `cpu.compiled`. The
/// p104/p107 rosters say of themselves that they are counted on the bus, so their
/// 13/6 shell rows stay as they are; three cells stay *unresolved* because this
/// crate never established their layer, and naming them is the claim.
#[test]
fn only_dispatch_layer_counts_on_a_shell_cell_become_lower_bounds() {
    let e = entries();
    let compiled: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| r.layer == idiomshell::Layer::CompiledHook)
        .map(|r| r.ph)
        .collect();
    let bus: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| r.layer == idiomshell::Layer::Bus)
        .map(|r| r.ph)
        .collect();
    let unverified: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| r.layer == idiomshell::Layer::Unverified)
        .map(|r| r.ph)
        .collect();
    assert_eq!(compiled.len(), 18, "dispatch-layer rows: {compiled:?}");
    assert_eq!(bus.len(), 8, "bus-layer rows: {bus:?}");
    let unverified: BTreeSet<u32> = unverified.into_iter().collect();
    assert_eq!(
        unverified,
        [0x080ad, 0x0b14b, 0x181bd].into_iter().collect()
    );
    let lower: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| r.is_lower_bound(&e))
        .map(|r| r.ph)
        .collect();
    assert_eq!(
        lower,
        vec![0x09e38, 0x09f30, 0x09f4a, 0x09f64, 0x09f7e, 0x09f49, 0x09f63, 0x09f7d, 0x09f97],
        "the nine trace-instrument cells are the only dispatch-layer counts on a shell"
    );
    let stuck: Vec<u32> = CITED_STATIONS
        .iter()
        .filter(|r| r.is_unresolved(&e))
        .map(|r| r.ph)
        .collect();
    let stuck: BTreeSet<u32> = stuck.into_iter().collect();
    assert_eq!(
        stuck,
        [0x080ad, 0x0b14b].into_iter().collect(),
        "shell cells whose layer is unestablished"
    );
    // Nothing on the bus can be demoted by this hole, however many shell cells it names.
    assert!(CITED_STATIONS
        .iter()
        .filter(|r| r.layer == idiomshell::Layer::Bus)
        .all(|r| !r.is_lower_bound(&e)));
}

/// The table a wrapper is installed into is the module cache, so it outlives the
/// Machine that installed it — and both instruments this crate quotes counts from boot
/// exactly once per process and never re-enter their own boot from a tape reset, which
/// is what keeps `k` at 1.
///
/// ★ The two witnesses are not redundant: the multi-boot tools of the forensic line
/// (`p122_eq5_window.js`, `p125_zp19_writes.js`) also construct one Machine, and their
/// `k` comes from calling `boot()` again on a `RESETS.has(f)` frame while re-installing
/// hooks inside it. A `new Machine(` count alone would call those single-boot tools,
/// which is exactly the mistake their P5b131 fingerprint exposes.
#[test]
fn the_compiled_table_is_shared_and_all_three_instruments_boot_once() {
    let t = texts();
    let (machine, trace, hislot) = (&t.2, &t.3, &t.4);
    assert!(
        machine.contains(idiomshell::COMPILED_TABLE_SHARE),
        "the compiled table must still arrive through require"
    );
    assert!(
        machine.contains(idiomshell::COMPILED_TABLE_SHARE_NOTE),
        "machine.js must still say in its own words that the table is module-cache shared"
    );
    assert_eq!(
        INSTRUMENTS.len(),
        3,
        "two hook instruments plus the producer whose channel A-7's domain leg reads"
    );
    assert_eq!(boot_sites(trace), 1, "domain_trace.js boots once");
    assert_eq!(boot_sites(hislot), 1, "p81_hislot_intervene.js boots once");
    let rows = handed(&t);
    for instrument in INSTRUMENTS {
        let text = &rows
            .iter()
            .find(|row| row.file == instrument.file)
            .unwrap_or_else(|| panic!("{} is not handed to the test", instrument.file))
            .text;
        assert_eq!(
            boot_sites(text),
            instrument.boots,
            "{}: boot site count",
            instrument.file
        );
        assert_eq!(
            reset_feed_sites(text),
            instrument.reset_feeds,
            "{}: mid-run re-boots re-stack the table",
            instrument.file
        );
        assert_eq!(
            poke_feed_shapes(text),
            instrument.poke_feeds,
            "{}: this run applied its tape's pokes in the registered shape",
            instrument.file
        );
    }
    // The same witness on the tools that do re-boot reads non-zero, which is what
    // makes it a witness rather than a constant: zero here is a claim about bytes.
    assert_eq!(reset_feed_sites("if(RESETS.has(f)){ boot(); }"), 1);
}

/// The third axis is not declared anywhere: it is what the register's two axes
/// already say. Nine cells can only lose a passage, nine can only gain one, eight
/// are counted where neither reaches, three are still unlabelled.
#[test]
fn the_third_axis_splits_the_register_nine_nine_eight_three() {
    let e = entries();
    let mut counts = [0usize; 4];
    for row in CITED_STATIONS {
        counts[match skew(&e, row) {
            idiomshell::Skew::ShellUndercount => 0,
            idiomshell::Skew::StackOvercount => 1,
            idiomshell::Skew::BusClean => 2,
            idiomshell::Skew::LayerUnknown => 3,
        }] += 1;
    }
    assert_eq!(
        counts,
        [9, 9, 8, 3],
        "shell-under / stack-over / bus-clean / unknown: {counts:?}"
    );
}

/// The two directions do not share a cell, and the over-counting set is exactly
/// the stations this crate quotes zeros from plus `rd`'s own cell.
#[test]
fn only_the_plain_hooked_cells_can_be_counted_twice() {
    let e = entries();
    let over: BTreeSet<u32> = CITED_STATIONS
        .iter()
        .filter(|row| skew(&e, row) == idiomshell::Skew::StackOvercount)
        .map(|row| row.ph)
        .collect();
    let expected: BTreeSet<u32> = [
        0x0b149u32, 0x0b157, 0x0b16c, 0x0b19d, 0x0b1a5, 0x0b1ab, 0x0b1b9, 0x0b20f, 0x080c7,
    ]
    .into_iter()
    .collect();
    assert_eq!(over, expected, "the stack-exposed cells");
    let under: BTreeSet<u32> = CITED_STATIONS
        .iter()
        .filter(|row| skew(&e, row) == idiomshell::Skew::ShellUndercount)
        .map(|row| row.ph)
        .collect();
    let trace_cells: BTreeSet<u32> = TRACE_HOOKS.iter().map(|hook| hook.cell).collect();
    assert_eq!(under.len(), 9, "nine hooked entry cells");
    let extra: BTreeSet<u32> = trace_cells.difference(&under).copied().collect();
    let expected_extra: BTreeSet<u32> = [0x080c7u32].into_iter().collect();
    assert_eq!(
        extra, expected_extra,
        "nine of the ten trace hook cells are shell-covered; rd's $080C7 is the plain one"
    );
    assert!(
        under.is_disjoint(&over),
        "one cell cannot be both rebuilt and stale"
    );
}

/// The measurement of the under-counting side, read from the pinned sweep: in
/// twelve runs (six bands x two windows) nothing ever retired without the hook
/// firing, one of those bands boots three times, and the band the trace goldens
/// come from boots once.
#[test]
fn p122_saw_no_bypass_in_any_band_and_my_golden_band_boots_once() {
    let path = idiomshell::default_p122_runs_path();
    let text = idiomshell::read_text(&path).expect("p5b122_runs.json is a registered channel");
    let rows = parse_passage_rows(&text).expect("the sweep must parse");
    assert_eq!(
        audit_passage(&rows),
        Vec::new(),
        "bypass readings: {rows:?}"
    );
    assert_eq!(rows.len(), idiomshell::P122_ROWS_EXPECT);
    let l12 = rows
        .iter()
        .find(|row| row.tag == "w_play_l12")
        .expect("the three-boot band must be in the sweep");
    assert_eq!(l12.boots, 3, "play_l12 resets twice inside the band");
    assert_eq!(l12.head, 428, "the clean whole-band passage count");
    for tag in ["n_play1", "w_play1"] {
        let row = rows.iter().find(|row| row.tag == tag).expect(tag);
        assert_eq!(row.boots, 1, "{tag}: the golden band must boot once");
    }
}

/// The measurement of the over-counting side, read from the pinned probe: on a
/// plain cell the second boot counts every arrival twice and the third three
/// times, while the retire side of the same cell stays exactly the true count.
#[test]
fn the_stale_wrapper_multiplies_the_dispatch_side_only() {
    let path = idiomshell::default_p122_probe_path();
    let text = idiomshell::read_text(&path).expect("p5b122_probe_readouts.json is a channel");
    let splits = parse_boot_split(&text).expect("the probe must parse");
    assert_eq!(audit_probe(&splits), Vec::new(), "stacking law: {splits:?}");
    let expected: Vec<BootSplit> = vec![
        BootSplit {
            boot: 1,
            head_retire: 266,
            fine_dispatch: 266,
            fine_retire: 266,
        },
        BootSplit {
            boot: 2,
            head_retire: 119,
            fine_dispatch: 238,
            fine_retire: 119,
        },
        BootSplit {
            boot: 3,
            head_retire: 43,
            fine_dispatch: 129,
            fine_retire: 43,
        },
    ];
    assert_eq!(splits, expected, "per-boot split of the stale-wrapper cell");
    assert_eq!(
        splits.iter().map(|split| split.head_retire).sum::<u64>(),
        428,
        "the three boots sum to the clean whole-band count"
    );
}

/// A sweep row that lost its classification block, or a probe key that lost its
/// boot prefix, is a refusal — never a shorter list to average over.
#[test]
fn a_sweep_row_without_its_classify_block_is_refused() {
    let good = r#"{"rows":[{"tag":"n_play1","band":"play1","boots":1,"L5":12,
        "classify":{"both":12,"bypass":0,"hookonly":0,"true_orph":0}}]}"#;
    assert_eq!(parse_passage_rows(good).map(|rows| rows.len()), Ok(1));
    let lost_class = r#"{"rows":[{"tag":"n_play1","band":"play1","boots":1,"L5":12}]}"#;
    assert!(parse_passage_rows(lost_class).is_err());
    let lost_head = r#"{"rows":[{"tag":"n_play1","band":"play1","boots":1,
        "classify":{"both":0,"bypass":0,"hookonly":0,"true_orph":0}}]}"#;
    assert!(
        parse_passage_rows(lost_head).is_err(),
        "a row that carries no head count must be refused, not read as zero"
    );
    let good_probe = r#"{"p122e_l12_full":{"cnt":{"1|head_retire":7,
        "1|fine_dispatch":7,"1|fine_retire":7}}}"#;
    assert!(parse_boot_split(good_probe).is_ok());
    assert!(
        parse_boot_split(r#"{"p122e_l12_full":{"cnt":{"head_retire":7}}}"#).is_err(),
        "a counter key without the boot prefix must be refused"
    );
    assert!(parse_boot_split(r#"{"other":{}}"#).is_err());
}

/// The second cause of a retirement the hook did not see, read off the pinned
/// P5b126 sweep: the difference between the two views of the same passages is
/// **fully** accounted by `bypass + preempt` on all six bands, the fake term is
/// paired one-for-one with the interrupts that landed at the entry cell's own
/// phys, and the nine interrupts whose pushed pc is logically `$8332` belong to
/// **two** cells (`ph$10332` x2, `ph$18332` x7) — so the logical total may never
/// be quoted as that cell's count.
#[test]
fn a_missed_hook_splits_into_two_causes_and_the_pinned_sweep_closes_the_equation() {
    let rows = head_side_rows();
    assert_eq!(
        idiomshell::audit_head_side(&rows),
        Vec::new(),
        "two-cause structure: {rows:?}"
    );
    assert_eq!(rows.len(), idiomshell::HEAD_SIDE_ROWS_EXPECT);
    let total: u64 = rows.iter().map(|row| row.int_at_fine).sum();
    assert_eq!(
        total,
        idiomshell::INTERRUPT_TOTAL_EXPECT,
        "the per-band list and the phys histogram in the same file each give nine"
    );
    for row in &rows {
        let raw = row.fine8 as i64 - row.fine_hook as i64;
        assert_eq!(
            raw,
            (row.bypass + row.preempt) as i64,
            "{}: the difference between the two views must be fully explained",
            row.band
        );
        assert_eq!(
            row.bypass, 0,
            "{}: no true bypass read on this band",
            row.band
        );
    }
}

/// Teeth, both directions. Folding the interrupt term into the bypass column keeps
/// the equation and still lies about which cause it measured — that is caught by
/// the pairing, not by the sum. Over-stating the causes leaves a remainder — that
/// is caught by the equation.
#[test]
fn moving_the_interrupt_term_between_the_two_cause_columns_is_refused() {
    use idiomshell::HeadSideFinding as F;
    let folded = {
        let mut rows = head_side_rows();
        let row = rows.iter_mut().find(|row| row.band == "advL4").unwrap();
        row.bypass = 1;
        row.preempt = 0;
        rows
    };
    let findings = idiomshell::audit_head_side(&folded);
    assert!(
        findings
            .iter()
            .any(|f| matches!(f, F::PreemptNotPaired { .. })),
        "a preempt hidden inside bypass keeps the sum and must fail the pairing: {findings:?}"
    );

    let overstated = {
        let mut rows = head_side_rows();
        let row = rows.iter_mut().find(|row| row.band == "advL4").unwrap();
        row.bypass = 1;
        rows
    };
    let findings = idiomshell::audit_head_side(&overstated);
    assert!(
        findings
            .iter()
            .any(|f| matches!(f, F::DifferenceNotExplained { .. })),
        "two claimed causes against one observed passage must not pass: {findings:?}"
    );
}

/// The scale the buckets are keyed on is load-bearing: re-key one band's interrupt
/// bucket by the logical name, and the attribution of that interrupt to a routine
/// silently moves to whatever the name reaches in the current bank.
#[test]
fn keying_the_interrupt_buckets_by_logical_address_is_refused() {
    use idiomshell::HeadSideFinding as F;
    let mut rows = head_side_rows();
    let row = rows.iter_mut().find(|row| row.band == "advL4").unwrap();
    let moved = row
        .int_at_fine_bank
        .remove("ph$10332")
        .expect("the entry cell's own bucket must be there");
    row.int_at_fine_bank.insert("$8332".to_string(), moved);
    let findings = idiomshell::audit_head_side(&rows);
    assert!(
        findings
            .iter()
            .any(|f| matches!(f, F::UnexpectedPhysBucket { .. })),
        "a logical key must not pass as a phys bucket: {findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|f| matches!(f, F::PhysSplitDrifted { .. })),
        "and the cell that lost its interrupt must say so: {findings:?}"
    );
}

/// A short row list is a finding, never a smaller world: dropping the six-interrupt
/// band would move the phys split as well, which is where the over-claim would land.
#[test]
fn dropping_a_band_is_refused_rather_than_read_as_a_smaller_world() {
    use idiomshell::HeadSideFinding as F;
    let mut rows = head_side_rows();
    rows.retain(|row| row.band != "play_l12");
    let findings = idiomshell::audit_head_side(&rows);
    for expected in ["HeadSideRows", "InterruptTotalDrifted", "PhysSplitDrifted"] {
        let named: Vec<String> = findings.iter().map(|f| f.to_string()).collect();
        assert!(
            findings.iter().any(|f| std::mem::discriminant(f)
                == std::mem::discriminant(&match expected {
                    "HeadSideRows" => F::HeadSideRows {
                        found: 0,
                        expected: 0
                    },
                    "InterruptTotalDrifted" => F::InterruptTotalDrifted {
                        found: 0,
                        expected: 0
                    },
                    _ => F::PhysSplitDrifted {
                        ph: String::new(),
                        found: 0,
                        expected: 0
                    },
                })),
            "{expected} must be reported for a five-row world: {named:?}"
        );
    }
}

/// The mechanism itself, read from the CPU core rather than from a summary of it:
/// the interrupt sequence pushes a return address and emits neither of the two
/// edges a retiring step emits, and `step()` hands off and returns. Poison either
/// half and the second cause stops being supported, which is the point of reading
/// the bytes instead of trusting the sentence.
#[test]
fn the_cpu_interrupt_step_retires_no_instruction() {
    use idiomshell::HeadSideFinding as F;
    let path = idiomshell::default_cpu_path();
    let text = idiomshell::read_text(&path).expect("mos6502.js is a registered channel");
    assert_eq!(
        idiomshell::audit_interrupt_step(&text),
        Vec::new(),
        "the interrupt step must retire nothing"
    );
    let poisoned = text.replace(
        "this.postInterrupt=true;",
        "this.edge(this.pc); this.postInterrupt=true;",
    );
    assert_ne!(
        poisoned, text,
        "the marker the audit poisons is no longer in the core: the leg needs a new handle"
    );
    assert!(
        idiomshell::audit_interrupt_step(&poisoned)
            .iter()
            .any(|f| matches!(f, F::InterruptStepRetires { .. })),
        "a core that emits an edge during an interrupt cannot support the second cause"
    );
    let moved = text.replace(idiomshell::INTERRUPT_STEP_RETURNS, "");
    assert_ne!(
        moved, text,
        "the hand-off line moved out from under the audit"
    );
    assert!(idiomshell::audit_interrupt_step(&moved)
        .iter()
        .any(|f| matches!(f, F::InterruptStepRetires { .. })));
}

/// Read the pinned head-side sweep once, for the mutation legs above.
fn head_side_rows() -> Vec<idiomshell::HeadSideRow> {
    let path = idiomshell::default_p126_runs_path();
    let text = idiomshell::read_text(&path).expect("p5b126_runs.json is a registered channel");
    idiomshell::parse_head_side_rows(&text).expect("the head-side sweep must parse")
}

/// The shape test on strings, so the register's meaning survives without a file.
///
/// A tape's pokes are `[[addr,value],…]`. Reading that pair as `w.addr`/`w.value`
/// yields `undefined` and the machine keeps the value it already had: no error, no
/// shorter channel, and a run that is not the band. The `Dropped` literal below is
/// transcribed from `tools/p134_w422_reset_trace.js:49`, whose author's own ledger
/// (`tools/band_survey_pad2007.js:310`) already registers this failure mode and names
/// two earlier tools as still caught in it.
#[test]
fn a_poke_pair_read_by_name_leaves_the_run_without_the_bands_writes() {
    let positional = "  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;";
    assert_eq!(
        poke_feed_shapes(positional),
        vec![idiomshell::PokeShape::Positional],
        "the shape p101_bf_stream.js:103 uses"
    );
    // The other spelling that also lands, so the classifier is not an exact-match
    // on one house style.
    assert_eq!(
        poke_feed_shapes("  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }"),
        vec![idiomshell::PokeShape::Positional],
        "the shape p81_hislot_intervene.js:522 uses"
    );
    assert_eq!(
        poke_feed_shapes(
            "  if(POKES.has(f)) for(const w of POKES.get(f)) ram[w.addr&0xffff]=w.value&0xff;"
        ),
        vec![idiomshell::PokeShape::Dropped],
        "the map is spelled POKES here, so the lookup must be found case-insensitively \
         before the shape can be called"
    );
    assert_eq!(
        poke_feed_shapes("  const pk=pokes.get(f); if(pk) applyPokes(machine, pk);"),
        vec![idiomshell::PokeShape::Unregistered],
        "a feed this register has no shape for is a finding, not a pass"
    );
    assert!(
        poke_feed_shapes("const pokes=new Map(); // never fed").is_empty(),
        "a tool that builds the map and never reads it has no feed site to classify"
    );
}

/// Spaces and a table-building line are not shapes, so a correctly fed run cannot be
/// scored as a finding because of how it is written.
///
/// Trigger for this test: the forensic line predicted that scanning its newest tool
/// (`tools/p136_paramlife_band.js`, sha256 `2fc7ea49484ea34e471fd16ba38a359545515a708668e79ce676cbbe4c128053`
/// as recorded here — the file is not in this worktree, so nothing at run time reads
/// it) would come back `Positional`, because it normalises the two spellings of a
/// write on one line and feeds positionally on another. Running the shipped
/// classifier over those bytes gave exactly one site and `Positional`, confirming the
/// prediction — and the same run showed the *conventional* spelling of a correct feed,
/// `for (const [a, v] of pk)` (the space after `for` that a formatter adds), coming
/// back `Unregistered`: a finding raised against a tool that feeds its band correctly.
/// Their tools are compact today, so nothing had gone red yet; the next tool in
/// `/tmp` style would have been the first red that was not a defect.
#[test]
fn a_poke_feed_spared_by_shape_is_not_scored_on_how_it_is_written() {
    use idiomshell::PokeShape;
    assert_eq!(
        poke_feed_shapes("  const pk = pokes.get(f); if (pk) for (const [a, v] of pk) m[a] = v;"),
        vec![PokeShape::Positional],
        "the spaced spelling of the same correct feed must score the same"
    );
    assert_eq!(
        poke_feed_shapes(
            "  const pk = pokes.get(f); if (pk) for (const kv of pk) m[ kv[0] ] = kv[1];"
        ),
        vec![PokeShape::Positional],
        "spaced indexing lands just the same"
    );
    // A table builder that reads `.addr` for writes it has already normalised is not a
    // second feed site. Transcribed from p136:29 (the builder) and p136:114 (the feed).
    let normalise_then_feed = "const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));\n  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;\n";
    assert_eq!(
        poke_feed_shapes(normalise_then_feed),
        vec![PokeShape::Positional],
        "one site, the feed: a builder that names its fields has already read the pair          by position for the array spelling the tape actually uses"
    );
    // Precedence is unchanged by whitespace: spaced *and* read by name is still the bug.
    assert_eq!(
        poke_feed_shapes("  const pk = pokes.get(f); if (pk) for (const w of pk) ram[w.addr & 0xffff] = w.value & 0xff;"),
        vec![PokeShape::Dropped],
        "the named read is checked first, spaces or not"
    );
    assert_eq!(
        poke_feed_shapes("  const pk = pokes.get(f); if (pk) { applyWrites(m, pk); }"),
        vec![PokeShape::Unregistered],
        "undecidable still means undecidable, not merely unfamiliar"
    );
}

/// The leg on disk: the producer of the `$BF..$C5` channel feeds its pokes by
/// position, and the same row goes red when only the shape changes.
///
/// ★ Why this row exists. `crate::bf_branch` turns that channel into a statement about
/// values — the seven cells only ever hold `0/1/2/3/30`, and `0x0f`, the one value the
/// branch compares against, is not among them. That is a claim about *the recorded
/// band*, and `tape_advL4` carries twelve pokes at `$34`. Poking is not a detail of
/// that band: replaying it without those writes is a different trajectory (the
/// forensic line's own `INC $0422` chain, which advances a level, only fires when the
/// `$34` write lands), so the domain would have been measured on a band nobody
/// recorded. Nothing else in this crate can see that: the channel is internally
/// consistent either way.
#[test]
fn the_bf_producer_applies_its_bands_pokes_and_says_so_in_the_registered_shape() {
    let t = texts();
    let row = INSTRUMENTS
        .iter()
        .find(|row| row.file == idiomshell::BF_STREAM_TOOL_FILE)
        .expect("the $BF producer is registered");
    let found = poke_feed_shapes(&t.5);
    assert_eq!(found, row.poke_feeds, "one feed site, taken by position");
    assert_eq!(audit_instrument(row, &t.5), Vec::new());

    // The loaded failure, on bytes this test owns rather than on the producer's exact
    // spelling: transcribed from `tools/p134_w422_reset_trace.js:49`, with the boot and
    // reset counts left exactly as registered so only the shape arm can fire.
    let named = "const m=new Machine();\n\
  const pokes=new Map();\n\
  const pk=pokes.get(frame); if(pk) for(const w of pk) ram[w.addr&0xffff]=w.value&0xff;\n";
    assert_eq!(
        audit_instrument(row, named),
        vec![idiomshell::Finding::PokeFeedShape {
            file: idiomshell::BF_STREAM_TOOL_FILE,
            found: vec![idiomshell::PokeShape::Dropped],
            expected: row.poke_feeds.to_vec(),
        }],
        "reading the pair by name must be a finding while every other count holds"
    );

    // And a feed that disappears is the same finding, with nothing left to classify:
    // such a run simply never receives the band's writes.
    let gone = named.replace("pokes.get(frame)", "pokes.at(frame)");
    assert_eq!(
        poke_feed_shapes(&gone),
        vec![],
        "the lookup is gone, so there is no site left to classify"
    );
    assert_eq!(
        audit_instrument(row, &gone),
        vec![idiomshell::Finding::PokeFeedShape {
            file: idiomshell::BF_STREAM_TOOL_FILE,
            found: vec![],
            expected: row.poke_feeds.to_vec(),
        }],
        "a producer that feeds nothing is the same finding"
    );
}
