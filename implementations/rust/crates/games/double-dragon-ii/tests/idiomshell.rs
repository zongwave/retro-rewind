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
//! * every station this crate quotes a per-station count for carries an
//!   `entry_cell` flag that the roster re-derives — a drift is a finding;
//! * of the ten cells `tools/domain_trace.js` hooks to write the `mev`/`rd` keys
//!   of the trace goldens, **nine are entry cells** and one (`$080C7`) is not;
//! * the two per-station channels this crate reads put 13 of their roster rows
//!   (`p104`) and 6 (`p107`) on entry cells, recomputed per band from the files.
//!
//! What a pass does **not** buy: that any of those nine cells *was* re-entered.
//! Prone is not wrong-by-N, and the numbers this crate quotes stay as they are —
//! they become quotable as "at least N" only where the cell is prone.
//!
//! Producer and contract: `workshop/idiom/*` (producer-side), `specs/gamediff/README.md`.

use double_dragon_ii::bf_branch::{self, BfReadChannel, CmpBrChannel};
use double_dragon_ii::idiomshell::{
    self, audit, flag_stations, parse_entries, read_entries, registry_modules, shell_bypass_count,
    CITED_STATIONS, IDIOM_MODULES, SHELL_BYPASS_EXPECT, TRACE_HOOKS,
};
use std::collections::BTreeSet;

fn entries() -> idiomshell::Entries {
    read_entries().expect("the idiom roster must be readable; a missing module is a finding")
}

fn texts() -> (String, String, String, String) {
    (
        idiomshell::read_text(&idiomshell::default_index_path())
            .expect("idiom/index.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_shell_path())
            .expect("idiom/shell.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_machine_path())
            .expect("boards/dd2/machine.js is a registered channel"),
        idiomshell::read_text(&idiomshell::default_trace_tool_path())
            .expect("tools/domain_trace.js is a registered channel"),
    )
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
    let (index, _, _, _) = texts();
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
    let (index, shell, machine, tool) = texts();
    assert_eq!(audit(&e, &index, &shell, &machine, &tool), Vec::new());
    assert_eq!(
        shell_bypass_count(&shell),
        SHELL_BYPASS_EXPECT,
        "one occurrence per shell shape"
    );
    assert!(shell.contains(idiomshell::SHELL_MARK));
    assert!(machine.contains(idiomshell::MACHINE_INSTALL));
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
    let (_, _, _, tool) = texts();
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
