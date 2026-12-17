//! P5c24 — the distance parameter's lifecycle register: what is modelled, what is
//! deliberately not, and the witnesses that keep "not modelled" from silently
//! turning into a default.
//!
//! Three layers, and they do not stand in for each other:
//!
//! 1. **the register** (`PARAM_LIFECYCLE_ROWS`) lists the parameter's in-band
//!    behaviour as the forensic line pinned it, each row with the tape and frame
//!    window it was read on. The tests in that layer check the *table*, not the
//!    game: ids unique, every row says where it was read, every `Modelled` row
//!    points at a symbol that still exists, every open row names an exit another
//!    batch can act on.
//! 2. **the sources** may not close a row behind the table's back: the parameter
//!    types expose exactly the pinned methods, the crate names nothing after the
//!    decay/clear machinery the open rows describe, and `param` still holds no
//!    clock.
//! 3. **the golden** is re-measured from the v3 frame-end channel for the four
//!    transitions whose writer the write layer names — the only part of the
//!    parameter's life that channel can witness at all.
//!
//! What nothing here proves, stated once and meant throughout: that the lifecycle
//! is *modelled*, that the open rows stay unmodellable, that a frame-end transition
//! came from the handler named next to it (a shape is not an author), or anything
//! about the bands whose tapes have no golden in `tapes/`. Rows are readings, not
//! `R-*` rules; [`Game::tick`](double_dragon_ii::Game::tick) grows no phase here.
//!
//! Band discipline: the v3 golden is `tape_play1`, frames 3227..5599 — band 0. The
//! forensic batches' own windows run to f6000; where a number below matches one of
//! theirs it matched inside the overlap, and the test says so.

use double_dragon_ii::golden_audit::{
    decay_vocabulary_findings, frame_end_transition_findings, impl_method_names,
    lifecycle_findings, param_api_findings, param_clock_findings, vocabulary_identifier_hits,
    ApiFinding, ClockFinding, ClosingRef, DecayFinding, FrameEndFinding, LifecycleFinding,
    LifecycleRow, RowStatus, DECAY_CENSUS_OWN_ITEMS, PARAM_API, PARAM_FRAME_END_TRANSITIONS,
    PARAM_LIFECYCLE_ROWS,
};
use double_dragon_ii::trace::{default_trace_v3_path, read_motion_trace};
use double_dragon_ii::EntityTable;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Modules `lib.rs` declares, embedded at compile time. Kept here as its own
/// snapshot (the census has one of its own) so this file's three source witnesses
/// cannot be narrowed by editing a list somewhere else; the coverage test below
/// compares it against `lib.rs` instead of trusting it.
const SOURCE_SNAPSHOT: &[(&str, &str)] = &[
    ("advtail", include_str!("../src/advtail.rs")),
    ("advtail_grid", include_str!("../src/advtail_grid.rs")),
    ("angletable", include_str!("../src/angletable.rs")),
    ("bandprovenance", include_str!("../src/bandprovenance.rs")),
    ("bf_branch", include_str!("../src/bf_branch.rs")),
    (
        "dispatch_channel",
        include_str!("../src/dispatch_channel.rs"),
    ),
    ("distcell", include_str!("../src/distcell.rs")),
    ("domain", include_str!("../src/domain.rs")),
    ("e0_channel", include_str!("../src/e0_channel.rs")),
    ("game", include_str!("../src/game.rs")),
    ("gate", include_str!("../src/gate.rs")),
    ("gate_grid", include_str!("../src/gate_grid.rs")),
    ("golden_audit", include_str!("../src/golden_audit.rs")),
    ("hitgate", include_str!("../src/hitgate.rs")),
    ("hitgate_grid", include_str!("../src/hitgate_grid.rs")),
    ("hookzero", include_str!("../src/hookzero.rs")),
    ("idiomshell", include_str!("../src/idiomshell.rs")),
    ("kernel_callers", include_str!("../src/kernel_callers.rs")),
    ("kernel_grid", include_str!("../src/kernel_grid.rs")),
    ("mlayer", include_str!("../src/mlayer.rs")),
    ("motion", include_str!("../src/motion.rs")),
    ("nest", include_str!("../src/nest.rs")),
    ("nest_grid", include_str!("../src/nest_grid.rs")),
    ("param", include_str!("../src/param.rs")),
    ("postgate", include_str!("../src/postgate.rs")),
    ("postgate_grid", include_str!("../src/postgate_grid.rs")),
    ("predicate_grid", include_str!("../src/predicate_grid.rs")),
    ("prgimage", include_str!("../src/prgimage.rs")),
    ("record", include_str!("../src/record.rs")),
    ("record_grid", include_str!("../src/record_grid.rs")),
    ("ring16", include_str!("../src/ring16.rs")),
    ("rowhandler", include_str!("../src/rowhandler.rs")),
    ("rowhandler_grid", include_str!("../src/rowhandler_grid.rs")),
    ("rowinterp", include_str!("../src/rowinterp.rs")),
    ("rowinterp_grid", include_str!("../src/rowinterp_grid.rs")),
    ("state_pred", include_str!("../src/state_pred.rs")),
    ("state_pred_grid", include_str!("../src/state_pred_grid.rs")),
    ("trace", include_str!("../src/trace.rs")),
    ("trace_lineage", include_str!("../src/trace_lineage.rs")),
];

/// The crate root, because it decides which module is compiled at all.
const LIB_SOURCE: &str = include_str!("../src/lib.rs");

/// Slots the golden samples per frame.
const SLOTS: usize = EntityTable::COUNT;

/// Slots whose parameter never changes inside this window.
const SILENT_SLOTS: [usize; 4] = [1, 4, 5, 6];

/// Rows that are modelled, pinned by id. A row joining or leaving this list is a
/// deliberate act: it means some mechanism moved across the modelling line, and the
/// evidence for that belongs in the commit message, not in a silent edit here.
const MODELLED_ROWS: [&str; 3] = ["L-1", "L-2", "L-9"];

// ---------------------------------------------------------------------------
// Layer 1 — the register is a table, so it can be checked like one
// ---------------------------------------------------------------------------

fn findings(rows: &[LifecycleRow]) -> Vec<String> {
    lifecycle_findings(rows, SOURCE_SNAPSHOT, LIB_SOURCE)
        .iter()
        .map(|finding| format!("{finding:?}"))
        .collect()
}

fn kept(keep: fn(&LifecycleFinding) -> bool) -> Vec<String> {
    lifecycle_findings(PARAM_LIFECYCLE_ROWS, SOURCE_SNAPSHOT, LIB_SOURCE)
        .iter()
        .filter(|f| keep(f))
        .map(|f| format!("{f:?}"))
        .collect()
}

fn is_duplicate(f: &LifecycleFinding) -> bool {
    matches!(f, LifecycleFinding::DuplicateRowId { .. })
}
fn is_unlocated(f: &LifecycleFinding) -> bool {
    matches!(
        f,
        LifecycleFinding::RowWithoutBand { .. } | LifecycleFinding::RowWithoutCitation { .. }
    )
}
fn is_dangling(f: &LifecycleFinding) -> bool {
    matches!(f, LifecycleFinding::ModelledSymbolAbsent { .. })
}
fn is_unexitable(f: &LifecycleFinding) -> bool {
    matches!(
        f,
        LifecycleFinding::UnknownRequirement { .. }
            | LifecycleFinding::UnmodelledWithoutClosingRead { .. }
    )
}

/// Zero-mismatch over the live register, plus the sample floor that makes the zero
/// mean something: ten rows, three of them modelled, and no row reading as an empty
/// shell.
#[test]
fn the_live_register_is_silent_and_not_empty() {
    assert!(
        PARAM_LIFECYCLE_ROWS.len() >= 10,
        "the register shrank to {} rows: it is supposed to enumerate the whole \
         lifecycle the forensic line pinned, not the convenient part of it",
        PARAM_LIFECYCLE_ROWS.len()
    );
    let modelled: Vec<&str> = PARAM_LIFECYCLE_ROWS
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Modelled { .. }))
        .map(|row| row.id)
        .collect();
    assert_eq!(
        modelled, MODELLED_ROWS,
        "which rows are modelled changed: {modelled:?}"
    );
    assert!(
        findings(PARAM_LIFECYCLE_ROWS).is_empty(),
        "the live register must be silent: {:?}",
        findings(PARAM_LIFECYCLE_ROWS)
    );
}

/// Every number in a row is a reading of one tape and window, so a row that does
/// not say which is a number nobody can re-measure.
#[test]
fn every_row_says_where_and_from_whom_it_was_read() {
    assert!(
        PARAM_LIFECYCLE_ROWS
            .iter()
            .all(|row| row.band.contains("band")
                || row.band.contains("tape")
                || row.band.contains("advL3")),
        "a row quotes readings without naming the tape"
    );
    assert!(
        PARAM_LIFECYCLE_ROWS
            .iter()
            .all(|row| row.citation.contains("P5b")),
        "a row cites no evidence document"
    );
    assert!(
        kept(is_unlocated).is_empty(),
        "unlocated rows: {:?}",
        kept(is_unlocated)
    );
}

/// The `Modelled` half of the register is a claim about this crate's sources, and
/// the claim is checked: the named item is still there.
#[test]
fn every_modelled_row_names_a_symbol_that_is_still_in_the_sources() {
    assert!(
        kept(is_dangling).is_empty(),
        "a row says a behaviour is implemented and the item is gone: {:?}",
        kept(is_dangling)
    );
}

/// The open half is only honest if each row says what would close it, and says it in
/// a form someone else can act on: a requirement id this crate already hands to the
/// forensic line, or a named read.
#[test]
fn every_open_row_names_an_exit_another_batch_can_act_on() {
    let open: Vec<&LifecycleRow> = PARAM_LIFECYCLE_ROWS
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Unmodelled { .. }))
        .collect();
    assert!(
        open.len() >= 6,
        "only {} open rows: the register must still describe the parameter's life, \
         not only what this crate has implemented",
        open.len()
    );
    for row in &open {
        match row.status {
            RowStatus::Unmodelled { why_not, closes } => {
                assert!(
                    why_not.len() > 40,
                    "{} says it is unmodelled without saying why",
                    row.id
                );
                match closes {
                    ClosingRef::Requirement(id) => {
                        assert!(
                            id.starts_with('A'),
                            "{} points at a non-requirement",
                            row.id
                        );
                    }
                    ClosingRef::Reading(read) => {
                        assert!(read.len() > 20, "{}'s exit is prose, not a read", row.id);
                    }
                }
            }
            RowStatus::Modelled { .. } => unreachable!("filtered above"),
        }
    }
    assert!(
        kept(is_unexitable).is_empty(),
        "open rows with an exit that cannot be checked: {:?}",
        kept(is_unexitable)
    );
}

/// The planted fixtures, one per finding class: each class must fire on its own
/// problem and nothing else can fire. Without these, a green register could just
/// mean the checks do not look at anything.
#[test]
fn each_row_problem_fires_its_own_class() {
    let fixture_lib = "mod alpha;\n";
    let fixture_src = "pub fn thing() {}\n";
    let snapshot = vec![("alpha", fixture_src)];
    let row = |id: &'static str, status: RowStatus| LifecycleRow {
        id,
        behaviour: "a behaviour",
        band: "band 0 (tape_play1, f3227..5599)",
        citation: "P5b0 §0",
        status,
    };
    let good = row("L-1", RowStatus::Modelled { by: "alpha::thing" });
    assert!(
        lifecycle_findings(&[good], &snapshot, fixture_lib).is_empty(),
        "permanent self-check: a clean register over a clean fixture must be silent"
    );

    let duplicate = row(
        "L-1",
        RowStatus::Unmodelled {
            why_not: "the guard is not sampled, so nothing here can say when it runs",
            closes: ClosingRef::Requirement("A-5"),
        },
    );
    assert_eq!(
        lifecycle_findings(&[good, duplicate], &snapshot, fixture_lib)
            .iter()
            .filter(|f| is_duplicate(f))
            .count(),
        1,
        "a repeated id must be reported once"
    );

    let dangling = row(
        "L-2",
        RowStatus::Modelled {
            by: "alpha::method_nobody_wrote",
        },
    );
    let got = lifecycle_findings(&[good, dangling], &snapshot, fixture_lib);
    assert_eq!(
        got.iter().filter(|f| is_dangling(f)).count(),
        1,
        "a modelled row naming a missing item must be reported: {got:?}"
    );
    assert_eq!(
        got.iter().filter(|f| !is_dangling(f)).count(),
        0,
        "the dangling fixture must not fire any other class: {got:?}"
    );

    let unknown = row(
        "L-3",
        RowStatus::Unmodelled {
            why_not: "the index byte is in no contract field, so a table load cannot be \
                      attributed to a residency",
            closes: ClosingRef::Requirement("A-99"),
        },
    );
    let got = lifecycle_findings(&[good, unknown], &snapshot, fixture_lib);
    assert_eq!(
        got.iter().filter(|f| is_unexitable(f)).count(),
        1,
        "an exit pointing at a requirement that does not exist must be reported: {got:?}"
    );

    let mute = row(
        "L-4",
        RowStatus::Unmodelled {
            why_not: "the condition was never read, so the write has no cause here",
            closes: ClosingRef::Reading(""),
        },
    );
    let got = lifecycle_findings(&[good, mute], &snapshot, fixture_lib);
    assert_eq!(
        got.iter().filter(|f| is_unexitable(f)).count(),
        1,
        "an open row with an empty exit must be reported: {got:?}"
    );

    let unlocated = LifecycleRow {
        id: "L-5",
        behaviour: "a behaviour with numbers and no tape named",
        band: "  ",
        citation: "",
        status: RowStatus::Unmodelled {
            why_not: "no read names the entry that performs the write, so the model would \
                      have to invent one",
            closes: ClosingRef::Requirement("A-6"),
        },
    };
    let got = lifecycle_findings(&[good, unlocated], &snapshot, fixture_lib);
    assert_eq!(
        got.iter().filter(|f| is_unlocated(f)).count(),
        2,
        "an empty band and an empty citation are two findings: {got:?}"
    );
}

// ---------------------------------------------------------------------------
// Layer 2 — the sources may not close a row behind the table's back
// ---------------------------------------------------------------------------

fn api_text() -> Vec<String> {
    param_api_findings(SOURCE_SNAPSHOT)
        .iter()
        .map(|f| format!("{f:?}"))
        .collect()
}

fn decay_text() -> Vec<String> {
    decay_vocabulary_findings(SOURCE_SNAPSHOT, LIB_SOURCE)
        .iter()
        .map(|f| format!("{f:?}"))
        .collect()
}

fn clock_text() -> Vec<String> {
    param_clock_findings(SOURCE_SNAPSHOT)
        .iter()
        .map(|f| format!("{f:?}"))
        .collect()
}

/// The witnesses scan every module `lib.rs` compiles. If the list above falls
/// behind, the scan would silently narrow, so it is compared rather than trusted.
#[test]
fn the_source_witnesses_cover_the_whole_crate() {
    let names = double_dragon_ii::golden_audit::declared_modules(LIB_SOURCE);
    let mut declared: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut snapshot: Vec<&str> = SOURCE_SNAPSHOT.iter().map(|(module, _)| *module).collect();
    declared.sort_unstable();
    snapshot.sort_unstable();
    assert_eq!(
        snapshot, declared,
        "the snapshot and lib.rs disagree, so a module escaped the witnesses"
    );
    assert!(
        declared.len() >= 27,
        "the crate shrank to {} modules: the coverage claim below cannot mean anything",
        declared.len()
    );
}

/// The types that own the parameter expose exactly [`PARAM_API`], and only one of
/// those methods can mutate anything.
///
/// Proves: nobody added a clear/decay/step/reload step to `SlotArm`, `ParamArm` or
/// `ParamLoad` without editing the pin. Does not prove the pinned methods are
/// correct (that is `tests/param_grid.rs`), and says nothing about a mechanism
/// implemented on some other type — which is why the two witnesses below exist and
/// why the register row has to be edited to claim a row closed.
#[test]
fn the_parameter_types_expose_exactly_the_pinned_methods() {
    assert!(
        api_text().is_empty(),
        "the parameter's API moved without the pin moving: {:?}",
        api_text()
    );
    let param_src = SOURCE_SNAPSHOT
        .iter()
        .find(|(module, _)| *module == "param")
        .map(|(_, src)| *src)
        .expect("param is in the snapshot");
    for (type_name, pinned) in PARAM_API {
        let methods = impl_method_names(param_src, type_name);
        let names: Vec<&str> = methods.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(
            names.len(),
            pinned.len(),
            "{type_name} exposes {names:?}, the pin says {pinned:?}"
        );
        let mutable: Vec<&str> = methods
            .iter()
            .filter(|m| m.takes_mut_self)
            .map(|m| m.name.as_str())
            .collect();
        for name in &mutable {
            assert_eq!(
                *name, "enter",
                "{type_name} grew a second way to mutate state: {name}"
            );
        }
    }
}

/// The crate's code may not name anything after the machinery rows L-5/L-6/L-7
/// leave open — while its prose is free to discuss it.
#[test]
fn no_code_in_the_crate_names_a_decay_or_clear_mechanism() {
    assert!(
        decay_text().is_empty(),
        "code named after an unmodelled mechanism: {:?}",
        decay_text()
    );
}

/// That witness is not a dead letter hiding behind comment stripping.
///
/// `golden_audit.rs` discusses halving and decay at length, and the live census
/// above stays green over it. So this compares the two readings of the *same file*:
/// the vocabulary words are present in the raw source and absent from the stripped
/// code. If stripping were ever disabled — or if a decay word moved from prose into
/// an identifier — the two counts separate and one of the two assertions below
/// fires. That makes the premise executable instead of a hope about a hypothetical
/// edit, and it is the reason `no_code_in_the_crate_names_a_decay_or_clear_mechanism`
/// being green means something rather than nothing.
///
/// Does not prove the stripping is correct in general (its own unit tests do); this
/// says only that this file is a live test case for it.
#[test]
fn the_decay_census_is_exercised_by_the_register_s_own_prose() {
    let audit = SOURCE_SNAPSHOT
        .iter()
        .find(|(module, _)| *module == "golden_audit")
        .expect("the audit module is in the snapshot")
        .1;
    let stripped = double_dragon_ii::golden_audit::strip_comments_and_literals(audit);
    // The stripping is not a no-op on this file, or the contrast below would prove
    // nothing: the register's prose has to actually be shorter once removed.
    assert!(
        stripped.len() < audit.len(),
        "comment/literal stripping removed nothing from golden_audit.rs ({}/{} bytes), so \
         the raw-vs-code contrast below is vacuous",
        stripped.len(),
        audit.len()
    );

    // Present in the raw text, and absent from the same file's stripped code. The
    // two readings differ only by comment/literal stripping, which is the whole
    // premise: a word counted here and not there is a word the census survived
    // *because* it was stripped, not because there was nothing to strip.
    let prose_only: Vec<&str> = double_dragon_ii::golden_audit::DECAY_VOCABULARY
        .iter()
        .copied()
        .filter(|w| audit.contains(w) && vocabulary_identifier_hits(audit, w).is_empty())
        .collect();
    assert!(
        !prose_only.is_empty(),
        "golden_audit.rs no longer discusses any mechanism in prose only, so the stripped \
         code reading below is vacuously green: the live decay census would stay green even \
         if comment stripping were disabled"
    );

    // ...and *absent* from the same file's code. Same words, same file, opposite verdict.
    let in_code = double_dragon_ii::golden_audit::decay_vocabulary_findings(
        &[("golden_audit", audit)],
        LIB_SOURCE,
    );
    assert!(
        in_code.is_empty(),
        "the census's own module now names a mechanism in code rather than prose: {in_code:?}"
    );
}

/// The word-level match, and why it is word-level.
///
/// Proves: the census fires on a name built out of a vocabulary word — the shape a
/// real "add a decay step" edit takes (`halve_d`, `dampen_slot`, `clearDistance`) —
/// and stays silent on prose and on the census's own vocabulary items.
///
/// Does not prove the census catches a mechanism named after nothing in the
/// vocabulary (`fn trim_step`); that is the register row's job, and the row edit is
/// what this crate's contribution is.
#[test]
fn the_decay_census_reads_words_not_whole_identifiers() {
    // The exact-identifier spelling, and the three boundary shapes an exact match
    // misses: trailing snake segment, camel hump, leading segment.
    for (src, word) in [
        ("pub fn halve(&mut self) {}", "halve"),
        ("pub fn halve_d(&mut self) {}", "halve"),
        ("pub fn dampen_slot(&mut self) {}", "dampen"),
        ("pub fn clearDistance(&mut self) {}", "clear_distance"),
        ("pub fn clearDist(&mut self) {}", "clear_dist"),
        ("pub fn decrement_d(&mut self) {}", "decrement_d"),
        ("pub fn dist_halve(&mut self) {}", "halve"),
    ] {
        let hits = vocabulary_identifier_hits(src, word);
        assert!(
            !hits.is_empty(),
            "a {word}-named item written as {src:?} escaped the census: {hits:?}"
        );
    }

    // Prose is still free: the same words in a comment or a literal are not code.
    assert!(
        vocabulary_identifier_hits("// halve the decay\npub const X: u8 = 0;\n", "halve")
            .is_empty()
    );
    assert!(
        vocabulary_identifier_hits("pub const NOTE: &str = \"halve the decay\";\n", "halve")
            .is_empty()
    );

    // The exemption is the census's own vocabulary, item by item — and no wider.
    // Growing this list is how the witness would be quietly deleted, so its exact
    // contents are pinned rather than counted.
    assert_eq!(
        DECAY_CENSUS_OWN_ITEMS,
        [
            "DECAY_CENSUS_OWN_ITEMS",
            "DECAY_VOCABULARY",
            "DecayFinding",
            "DecayVocabularyInCode",
            "decay_vocabulary_findings",
        ],
        "the decay census's own exemption list changed"
    );
    for own in DECAY_CENSUS_OWN_ITEMS {
        let src = format!("pub fn {own}() {{}}\n");
        assert!(
            vocabulary_identifier_hits(&src, "decay").is_empty(),
            "the census's own item {own} should be exempt by name"
        );
    }
    // A name that only *looks* like the exemption still fires: the list is exact
    // strings, not a prefix match.
    assert!(!vocabulary_identifier_hits("pub fn decay_vocabulary_helper() {}", "decay").is_empty());
}

/// The live snapshot's decay hits are all in the audit module's own vocabulary —
/// nothing else in the crate carries one of these words in its name.
#[test]
fn no_other_module_names_a_decay_mechanism() {
    let offenders: Vec<String> = SOURCE_SNAPSHOT
        .iter()
        .filter(|(module, _)| *module != "golden_audit")
        .flat_map(|(module, src)| {
            double_dragon_ii::golden_audit::DECAY_VOCABULARY
                .iter()
                .flat_map(move |w| {
                    vocabulary_identifier_hits(src, w)
                        .into_iter()
                        .map(move |i| format!("{module}:{i}"))
                })
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "a module outside the audit register names a decay mechanism: {offenders:?}"
    );
}

/// R-PARAM-1 states its rule on transitions precisely because no per-frame law was
/// ever read. That claim is executable, so it must not rot into a comment.
#[test]
fn r_param_1_still_holds_no_clock() {
    assert!(
        clock_text().is_empty(),
        "the parameter module grew a clock: {:?}",
        clock_text()
    );
}

/// The parameter module as it would look with nothing extra: four methods on
/// `SlotArm`, three on `ParamArm`, none on `ParamLoad`. Every fixture below is this
/// text edited in exactly one place, so each planted problem is a one-line difference
/// from a fixture that must stay silent.
const CLEAN_PARAM: &str = "\
pub struct SlotArm(Option<u8>);
impl SlotArm {
    pub const fn empty() -> Self { SlotArm(None) }
    pub fn armed(&self) -> Option<u8> { self.0 }
    pub fn same_residency(before: Option<u8>, after: u8) -> bool { before == Some(after) }
    pub fn enter(&mut self, block: u8) -> Option<u8> {
        if Self::same_residency(self.0, block) { return None; }
        self.0 = Some(block);
        Some(block)
    }
}
pub struct ParamArm;
impl ParamArm {
    pub fn new() -> Self { ParamArm }
    pub fn enter(&mut self, slot: usize, block: u8) -> Option<u8> { let _ = (slot, block); None }
    pub fn armed(&self, slot: usize) -> Option<u8> { let _ = slot; None }
}
pub struct ParamLoad;
";

/// …with the decay step row L-6 leaves open.
const HALVED_PARAM: &str = "\
pub struct SlotArm(Option<u8>);
impl SlotArm {
    pub const fn empty() -> Self { SlotArm(None) }
    pub fn armed(&self) -> Option<u8> { self.0 }
    pub fn halve(&mut self) { if let Some(d) = self.0 { self.0 = Some(d / 2); } }
    pub fn same_residency(before: Option<u8>, after: u8) -> bool { before == Some(after) }
    pub fn enter(&mut self, block: u8) -> Option<u8> {
        if Self::same_residency(self.0, block) { return None; }
        self.0 = Some(block);
        Some(block)
    }
}
";

/// …with a pinned method deleted (the other half of an exact-surface pin).
const SHRUNK_PARAM: &str = "\
pub struct SlotArm(Option<u8>);
impl SlotArm {
    pub const fn empty() -> Self { SlotArm(None) }
    pub fn armed(&self) -> Option<u8> { self.0 }
    pub fn same_residency(before: Option<u8>, after: u8) -> bool { before == Some(after) }
    pub fn enter(&mut self, block: u8) -> Option<u8> {
        if Self::same_residency(self.0, block) { return None; }
        self.0 = Some(block);
        Some(block)
    }
}
pub struct ParamArm;
impl ParamArm {
    pub fn enter(&mut self, slot: usize, block: u8) -> Option<u8> { let _ = (slot, block); None }
    pub fn armed(&self, slot: usize) -> Option<u8> { let _ = slot; None }
}
pub struct ParamLoad;
";

/// …with a clock word in code rather than in a comment.
const CLOCKED_PARAM: &str = "pub fn beat(&self) -> u8 { 0 }\npub struct SlotArm(Option<u8>);\n";

/// The decay vocabulary used in prose only — a comment and a string literal.
const PROSE_MODULE: &str = "\
// a decay/halving/decrement_d of the parameter is not modelled
pub const NOTE: &str = \"attenuate the halving, then fade\";
";

/// The same vocabulary in code.
const CODE_MODULE: &str = "pub fn dampen(&mut self, d: u8) -> u8 { d / 2 }\n";

/// The live snapshot with `param` replaced by a fixture, so a planted problem is
/// measured against everything else the crate really contains.
fn snapshot_with_param(text: &'static str) -> Vec<(&'static str, &'static str)> {
    SOURCE_SNAPSHOT
        .iter()
        .map(|(module, src)| {
            if *module == "param" {
                (*module, text)
            } else {
                (*module, *src)
            }
        })
        .collect()
}

/// Layer 2's fixtures. Each witness must fire on its own planted problem and on
/// nothing else, and the clean fixture must be silent — that last part is the
/// permanent empty-mutation self-check: a leg that fires on nothing at all would
/// also pass the mutations it exists to catch.
#[test]
fn the_source_witnesses_fire_on_planted_problems_only() {
    assert_eq!(
        impl_method_names(CLEAN_PARAM, "SlotArm").len(),
        4,
        "the method scanner does not see the fixture's four methods, so the API leg is blind"
    );
    let halved = impl_method_names(HALVED_PARAM, "SlotArm");
    assert!(
        halved.iter().any(|m| m.name == "halve" && m.takes_mut_self),
        "the scanner cannot see a planted decay method: {halved:?}"
    );

    let grew: Vec<String> = param_api_findings(&snapshot_with_param(HALVED_PARAM))
        .iter()
        .filter(|f| matches!(f, ApiFinding::MethodOutsideThePinnedSurface { .. }))
        .map(|f| format!("{f:?}"))
        .collect();
    assert_eq!(
        grew.len(),
        1,
        "a planted `halve` on SlotArm must trip exactly the API leg: {grew:?}"
    );

    let vanished: Vec<String> = param_api_findings(&snapshot_with_param(SHRUNK_PARAM))
        .iter()
        .filter(|f| matches!(f, ApiFinding::PinnedMethodMissing { .. }))
        .map(|f| format!("{f:?}"))
        .collect();
    assert_eq!(
        vanished.len(),
        1,
        "deleting a pinned method must be reported, not merely tolerated: {vanished:?}"
    );

    // Decay vocabulary: silent on prose, loud in code.
    let fixture = [
        ("param", CLEAN_PARAM),
        ("prose", PROSE_MODULE),
        ("code", CODE_MODULE),
    ];
    let as_lib = "mod param;\nmod prose;\nmod code;\n";
    let hits = decay_vocabulary_findings(&fixture, as_lib);
    assert!(
        !hits.iter().any(
            |f| matches!(f, DecayFinding::DecayVocabularyInCode { module, .. } if module == "prose")
        ),
        "a comment or a string literal is not code: {hits:?}"
    );
    assert_eq!(
        hits.iter()
            .filter(|f| matches!(f, DecayFinding::DecayVocabularyInCode { module, .. } if module == "code"))
            .count(),
        1,
        "a method named after a decay must be reported: {hits:?}"
    );

    // Clock: silent on the clean fixture, loud once a clock word reaches the code.
    assert!(
        param_clock_findings(&[("param", CLEAN_PARAM)]).is_empty(),
        "permanent self-check: the clean parameter fixture must be silent"
    );
    let clocked = param_clock_findings(&[("param", CLOCKED_PARAM)]);
    assert_eq!(
        clocked.len(),
        1,
        "a clock word in `param` must be reported: {clocked:?}"
    );
    assert!(matches!(
        clocked[0],
        ClockFinding::ClockWordInParameterModule {
            word: "beat",
            times: 1
        }
    ));
}

// ---------------------------------------------------------------------------
// Layer 3 — what the golden can witness about the parameter's life
// ---------------------------------------------------------------------------

/// What the v3 frame-end channel says about the parameter inside the band.
struct Band {
    /// Frames sampled.
    frames: usize,
    /// `(from, to, frames)`, ascending, all slots together.
    transitions: Vec<(u8, u8, usize)>,
    /// Frame-end changes to zero per slot.
    clears: [usize; SLOTS],
    /// Changes **into** the value 5: `(frame, slot, previous)`.
    into_five: Vec<(u64, usize, u8)>,
    /// Changes **out of** the value 5: `(frame, slot, next)`.
    out_of_five: Vec<(u64, usize, u8)>,
}

impl Band {
    /// How many frames show this exact transition.
    fn count(&self, from: u8, to: u8) -> usize {
        self.transitions
            .iter()
            .find(|(a, b, _)| *a == from && *b == to)
            .map_or(0, |(_, _, n)| *n)
    }

    /// Frame-end changes that *look* like a halving (`to == from / 2`).
    fn halving_shaped(&self) -> Vec<(u8, u8, usize)> {
        self.transitions
            .iter()
            .filter(|(from, to, _)| *from > 0 && *to == *from / 2)
            .copied()
            .collect()
    }

    /// Every frame-to-frame change in the window.
    fn total_changes(&self) -> usize {
        self.transitions.iter().map(|(_, _, n)| n).sum()
    }
}

static BAND: OnceLock<Band> = OnceLock::new();

fn band() -> &'static Band {
    BAND.get_or_init(|| {
        let trace = read_motion_trace(default_trace_v3_path());
        let mut seen: BTreeMap<(u8, u8), usize> = BTreeMap::new();
        let mut clears = [0usize; SLOTS];
        let mut into_five = Vec::new();
        let mut out_of_five = Vec::new();
        let mut frames = 0usize;
        let mut previous: Option<[u8; SLOTS]> = None;
        for (row, motion) in trace.rows.iter().zip(trace.motion.iter()) {
            if row.frame < double_dragon_ii::golden_audit::AXIS_BAND.0
                || row.frame > double_dragon_ii::golden_audit::AXIS_BAND.1
            {
                continue;
            }
            frames += 1;
            if let Some(before) = previous {
                for slot in 0..SLOTS {
                    let (from, to) = (before[slot], motion.dist[slot]);
                    if from == to {
                        continue;
                    }
                    *seen.entry((from, to)).or_insert(0) += 1;
                    if to == 0 {
                        clears[slot] += 1;
                    }
                    if to == 5 && from != 5 {
                        into_five.push((row.frame, slot, from));
                    }
                    if from == 5 && to != 5 {
                        out_of_five.push((row.frame, slot, to));
                    }
                }
            }
            previous = Some(motion.dist);
        }
        Band {
            frames,
            transitions: seen
                .into_iter()
                .map(|((from, to), n)| (from, to, n))
                .collect(),
            clears,
            into_five,
            out_of_five,
        }
    })
}

/// The four transitions whose **writer** the write layer names, re-measured here
/// from the v3 golden by this crate's own reader.
///
/// Proves: on this band the frame-end channel and the write census still report the
/// same counts for these shapes — including the 32 + 28 value-changing halvings,
/// which means none of them was hidden by frame-end aliasing. Does not prove a
/// transition was written by the handler named beside it, and does not make the
/// parameter's life modelled: 661 of the tail's writes in the window change nothing
/// and no frame-end reader can ever see one (row L-6).
#[test]
fn the_frame_end_view_still_shows_the_named_writers() {
    let band = band();
    assert!(
        band.frames >= 2_000 && band.total_changes() >= 100,
        "the sample shrank to {} frames / {} changes: the pin below could not fail",
        band.frames,
        band.total_changes()
    );
    let measured: Vec<(u8, u8, usize)> = band
        .transitions
        .iter()
        .map(|(from, to, n)| (*from, *to, *n))
        .collect();
    let findings: Vec<FrameEndFinding> =
        frame_end_transition_findings(&measured, PARAM_FRAME_END_TRANSITIONS);
    assert!(
        findings.is_empty(),
        "the frame-end channel and the cited write census disagree: {findings:?}"
    );
    assert_eq!(
        PARAM_FRAME_END_TRANSITIONS.len(),
        4,
        "the pinned set shrank; a two-row pin is not a cross-instrument check"
    );
}

/// The window cannot tell a shift from a decrement, and cannot even tell a halving
/// from a load by shape.
///
/// Both halves matter for row L-6: the first is why the arithmetic cannot be
/// recovered from these readings at all, the second is why a frame-end count cannot
/// be attributed. The 4→2 change in the window is halving-shaped and is a *load*
/// (P5b13 §4 h26), so shape-based attribution is off by one here and would be off by
/// whatever the next band brings.
#[test]
fn the_band_cannot_identify_the_halving_nor_its_author() {
    let band = band();
    let halving_inputs: Vec<u8> = PARAM_FRAME_END_TRANSITIONS
        .iter()
        .filter(|row| (row.from, row.to) == (2, 1) || (row.from, row.to) == (1, 0))
        .map(|row| row.from)
        .chain(std::iter::once(0))
        .collect();
    for input in &halving_inputs {
        assert_eq!(
            input / 2,
            input.saturating_sub(1),
            "a shift and a decrement disagree on {input}, so row L-6's arithmetic would \
             be identifiable from this band and the register has to say so"
        );
    }
    assert_eq!(
        halving_inputs.iter().max(),
        Some(&2),
        "the halving is exercised up to {} here; the first input that separates a shift \
         from a decrement is 3",
        halving_inputs.iter().max().unwrap_or(&0)
    );
    // The first input that separates the two laws is computed, not quoted: a literal
    // there would be an assertion nothing can falsify.
    let max_input = *halving_inputs
        .iter()
        .max()
        .expect("the pinned halving shapes name their own inputs");
    let separating = (0u8..=255).find(|input| *input / 2 != input.saturating_sub(1));
    assert_eq!(
        separating,
        Some(max_input + 1),
        "the exercised inputs stop at {max_input}, so the first input separating a shift \
         from a decrement should be the next one"
    );

    assert_eq!(
        band.count(4, 2),
        1,
        "the shape-vs-author counterexample changed: a frame-end reader that counted \
         halvings by shape would now be wrong by a different amount"
    );
    let shaped: usize = band.halving_shaped().iter().map(|(_, _, n)| n).sum();
    // 71 shapes look like a halving; 60 of them are the tail's. The extra 11 are a
    // load (4→2 ×1) and the preset write-backs (5→2 ×10, since 5 / 2 is 2).
    assert_eq!(
        shaped,
        band.count(2, 1) + band.count(1, 0) + band.count(4, 2) + band.count(5, 2),
        "shape-based counting now sees a different set of transitions: {:?}",
        band.halving_shaped()
    );
    assert_eq!(
        shaped - (band.count(2, 1) + band.count(1, 0)),
        11,
        "counting halvings by shape overcounts the tail by {}, which is the whole point of \
         leaving row L-6's attribution to the write layer: {:?}",
        shaped - (band.count(2, 1) + band.count(1, 0)),
        band.halving_shaped()
    );
}

/// Row L-4's value — the one the five blocks never load — arrives and leaves ten
/// times each inside the band, always as 2↔5 and only on the two enemy slots.
#[test]
fn the_unloaded_five_arrives_and_leaves_ten_times_each() {
    let band = band();
    assert_eq!(
        band.count(2, 5),
        10,
        "the 2→5 re-load count moved; row L-4 cites ten"
    );
    assert_eq!(band.count(5, 2), 10, "the 5→2 write-back count moved");
    assert_eq!(band.into_five.len(), 10, "every arrival at 5 is a 2→5");
    assert!(
        band.into_five.iter().all(|(_, _, from)| *from == 2),
        "a change into 5 arrived from something other than 2: {:?}",
        band.into_five
    );
    assert!(
        band.into_five
            .iter()
            .all(|(_, slot, _)| *slot == 2 || *slot == 3),
        "the preset ran on a slot the cited census does not name: {:?}",
        band.into_five
    );
    assert_eq!(band.out_of_five.len(), 10);
    assert!(
        band.out_of_five.iter().all(|(_, _, to)| *to == 2),
        "5 left to something other than 2: {:?}",
        band.out_of_five
    );
}

/// The open rows are not empty shells: the window the domain tests read is full of
/// events this crate cannot produce. These are floors, and the exact counts are this
/// file's measurement rather than a cited reading — the citation is for the shape.
#[test]
fn the_open_rows_describe_many_events_the_model_cannot_produce() {
    let band = band();
    let clears: usize = band.clears.iter().sum();
    assert!(
        clears >= 40,
        "only {clears} frame-end changes land on 0 in {} frames: row L-5 would be \
         describing an empty set",
        band.frames
    );
    for slot in SILENT_SLOTS {
        assert_eq!(
            band.clears[slot], 0,
            "slot {slot} started moving the parameter: the band this register describes \
             is no longer the band the tests were written against"
        );
    }
    assert_eq!(
        band.count(2, 1) + band.count(1, 0),
        60,
        "the value-changing halvings in this window are no longer 60, which is the number \
         row L-6 leaves unmodelled on the strength of"
    );
}

/// A pin table nobody can break is decoration: a wrong count must be reported, and
/// the correct one must not.
#[test]
fn the_frame_end_pin_has_teeth() {
    let measured = [(2u8, 1u8, 32usize), (1, 0, 28), (2, 5, 10), (5, 2, 10)];
    assert!(
        frame_end_transition_findings(&measured, PARAM_FRAME_END_TRANSITIONS).is_empty(),
        "permanent self-check: the fixture must reproduce the live shape"
    );
    let wrong = [(2u8, 1u8, 31usize), (1, 0, 28), (2, 5, 10), (5, 2, 10)];
    let findings: Vec<FrameEndFinding> =
        frame_end_transition_findings(&wrong, PARAM_FRAME_END_TRANSITIONS);
    assert!(
        findings.iter().any(|f| matches!(
            f,
            FrameEndFinding::PinnedTransitionCountDiffers { found: 31, .. }
        )),
        "an off-by-one halving count must be reported: {findings:?}"
    );
    let missing = [(2u8, 1u8, 32usize), (2, 5, 10), (5, 2, 10)];
    let findings: Vec<FrameEndFinding> =
        frame_end_transition_findings(&missing, PARAM_FRAME_END_TRANSITIONS);
    assert_eq!(
        findings.len(),
        1,
        "an absent shape must be reported once: {findings:?}"
    );
    assert!(matches!(
        findings[0],
        FrameEndFinding::PinnedTransitionAbsent { from: 1, to: 0, .. }
    ));

    // And the pin table is consistent with the register it is quoted beside. Two
    // halves can fail here: a pin renamed onto a row the register does not carry, and
    // a pin attached to a row that has since been *modelled* — at which point the
    // frame-end shape stops being the witness of a gap and is just a restatement of
    // the rule, which is the thing this test exists to keep honest.
    //
    // Two pins shadowing the SAME row is expected and is not a failure: one halving
    // machine leaves two frame-end shapes (2→1 and 1→0), and one timer preset leaves
    // a give-and-take pair (2→5 and 5→2). What must hold instead is that the set of
    // shadowed rows is exactly {L-4, L-6}, each carried by at least one pin — so a
    // pin quietly repointed at some unrelated row still reddens here.
    let shadowed: Vec<(&str, &str)> = PARAM_FRAME_END_TRANSITIONS
        .iter()
        .map(|pin| {
            (
                pin.shadow_of.split_whitespace().next().unwrap_or_default(),
                pin.shadow_of,
            )
        })
        .collect();
    for (row_id, text) in &shadowed {
        let row = PARAM_LIFECYCLE_ROWS
            .iter()
            .find(|row| row.id == *row_id)
            .unwrap_or_else(|| {
                panic!(
                    "pin \"{}\" shadows row {row_id}, which the register does not carry",
                    text
                )
            });
        assert!(
            matches!(row.status, RowStatus::Unmodelled { .. }),
            "pin \"{}\" shadows {row_id}, but that row is now modelled: the frame-end \
             shape is no longer the witness of a gap, so this pin has to go",
            text
        );
    }
    let mut rows: Vec<&str> = shadowed.iter().map(|(id, _)| *id).collect();
    rows.sort_unstable();
    rows.dedup();
    assert_eq!(
        rows,
        vec!["L-4", "L-6"],
        "the frame-end pins must shadow exactly the two rows that leave a frame-end \
         trace, each at least once: {rows:?}"
    );
}
