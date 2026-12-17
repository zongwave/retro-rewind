//! 【P165a】the **no-bare-address ledger** for `sabotage-semantic`'s production files.
//!
//! The standard is the user's standing order (2026-12-15): a 16-bit address in Rust code
//! gets a name whose documentation says where it came from. `sabotage-domain` has held its
//! production code at zero bare sites since 【P117a】 (`hex_budget_tests` there); this crate
//! — the one that spells ROM addresses more often than any other — had no gate, so the
//! standard was enforced by whoever remembered it. This module makes it measured.
//!
//! # The rule, stated so the number is reproducible
//!
//! A *site* is a `0x…` literal of **three or more** hex digits in a production source,
//! outside comments and outside a `#[cfg(test)]` region, and it is **allowed** only when the
//! statement introducing it begins with `const`, `pub const`, `pub(crate) const`, `static`
//! or `pub static`. Two digits (`0x80`, `0xff`) is not a site: at that size the hex is the
//! shape of one byte. Same rule as `sabotage-domain`, with one extension — this crate spells
//! its layout constants `pub(crate) const`, and leaving that form out would flag every one
//! of them as an offender, which is the fastest way to teach everyone to distrust a gate.
//!
//! **Production files** are the modules `src/lib.rs` declares *without* `#[cfg(test)]`, plus
//! `lib.rs` itself. So a witness file is out because the harness says it is a test, not
//! because of its name — and for a witness, quoting `$6B06` at the machine is the whole job.
//!
//! One production file is **excluded by rule**: `generated.rs`. Its numbers are the 6502's
//! own instruction semantics, one match arm per opcode, transcribed rather than chosen;
//! naming them would rename the ISA. The exclusion is a list that
//! [`generated_is_the_only_excluded_production_file`] keeps honest, so it cannot grow by
//! accretion, and it fails if the file it names stops being a transcription.
//!
//! # Why a budget instead of zero
//!
//! `semantic_routines` — the fused routine layer, which reproduces each ROM routine's bus
//! accesses instruction for instruction — carried **986** bare sites before 【P165a】, read
//! **674** after it, and reads **602** after 【P187a】 named twelve more state bytes, **569** after
//! 【P205a】 gave the six live fields of the flier record names, and **523** after 【P206a】
//! did the same for the bomb record
//! (score word, fire counter, bomber mode/drop counter, paddle select pair, desired gun
//! angle, sabotage side, the two coordinate tables, the helicopter counter): the 28 addresses its routines write inline most often are spelled once
//! in [`crate::ram_map`], which removed **312** sites. `lib.rs` went from **9** to **zero**
//! (the HIRES and text windows its hash walks, the main-RAM window, the size of the erase
//! mask, FNV-1a's prime), and `domain_export` handed **16** of its own literals to the
//! registry, so an address the routine layer and the RAM projection both walk is written
//! down once. ★【P211a】 did the same trick on a second family: the saboteur-walk block
//! `$5B26-$5B2C` (the horizontal-step tally, the walk-in-progress flag, the x hi/lo pair,
//! the y, the animation shape) plus the live-bomber count `$42D5` and the gun-base once-flag
//! `$6C5B` — **36** sites renamed, and eight addresses `domain_export` had been spelling a
//! second time went to the same registry, which is why the *named* total stayed at **212**
//! while the duplicated spellings disappeared. What is left sits on a **per-file budget**
//! pinned at today's number: the gate
//! fails on any *new* inline address, and lowering a number is the intended edit. A claim of
//! zero here would have meant a 674-site mechanical patch in one commit, in the one layer
//! where a wrong digit is a silently wrong emulation — the debt is named instead, and it
//! cannot grow.
//!
//! # The trap this gate nearly fell into
//!
//! The counter tracks `#[cfg(test)]` regions by brace depth. This crate declares its
//! witnesses braceless — `#[cfg(test)] mod domain_bomb_tests;` — and a naive depth machine
//! never closes that line, so **every line after the first such declaration reads as test
//! code**: the gate goes silent and green. The first draft of this file measured 576 bare
//! sites that way and the real number is 674; [`the_counter_survives_a_braceless_cfg_test`]
//! pins the case, because a gate that reads source is a gate that can silently read nothing.

use std::path::Path;

/// An **integer type suffix** is a cast, not an exemption: `0x43f6u16` is the same address
/// wearing a hat. ★【P221a】 — before this, four sites in `semantic_routines` hid behind
/// `u16` (`for base in [0x43F6u16, 0x43F7, …]`), and the ledger read **355** where the source
/// held **359**. The rule was always "bounded by something that is not a letter or a digit";
/// a suffix is the one alphanumeric run that carries no information about the number.
const INT_SUFFIXES: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// Does an integer type suffix start at byte `at`, and end before another identifier char?
fn typed_suffix(line: &str, at: usize) -> bool {
    let rest = &line[at..];
    INT_SUFFIXES.iter().any(|suffix| {
        rest.starts_with(suffix)
            && rest[suffix.len()..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric())
    })
}

/// Three or more hex digits, bounded on each side by something that is not a letter or a
/// digit. Prose (`$5C9D`) and a byte mask (`0x5c`) are not sites; a digit-grouped literal
/// (`0x0100_0193`) is, because grouping is a readability device, not an exemption.
fn find_sites(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let mut j = i + 2;
            while j < bytes.len() && (bytes[j] as char).is_ascii_hexdigit() {
                j += 1;
            }
            let digits = j - (i + 2);
            let after_ok = j >= bytes.len()
                || !(bytes[j] as char).is_ascii_alphanumeric()
                || typed_suffix(line, j);
            let before_ok = i == 0 || !(bytes[i - 1] as char).is_ascii_alphanumeric();
            if digits >= 3 && after_ok && before_ok {
                out.push(line[i..j].to_string());
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// What one source contributes: the sites outside a named definition (the offenders) and
/// the count inside one (the provenance the floor in [`production_bare_addresses_stay_under_budget`]
/// guards, so meeting a budget can never be done by deleting the names).
#[derive(Debug, Default, PartialEq, Eq)]
struct Scan {
    bare: Vec<(usize, String)>,
    named: usize,
}

/// Does this (comment-free) line begin a named definition?
fn opens_named_definition(trimmed: &str) -> bool {
    [
        "const ",
        "pub const ",
        "pub(crate) const ",
        "static ",
        "pub static ",
        "pub(crate) static ",
    ]
    .iter()
    .any(|prefix| trimmed.starts_with(prefix))
}

/// Read one source the way the standard reads it.
///
/// A **statement**, not a line, gets named: naming is inherited down a continuation and
/// dropped at `;`, `{` or `}`, so a `const` cannot launder the function body after it. A
/// `#[cfg(test)]` region is skipped, and a braceless `#[cfg(test)] mod x;` closes
/// immediately instead of swallowing the file — the difference [`the_gate_reads_this_crate`]
/// relies on having.
fn scan(src: &str) -> Scan {
    let mut out = Scan::default();
    let mut named = false;
    let mut block_comment = false;
    let mut test_depth: Option<usize> = None;
    let mut pending_test = false;
    let mut depth = 0usize;
    for (index, raw) in src.lines().enumerate() {
        let mut line = String::new();
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            if block_comment {
                if c == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    block_comment = false;
                }
            } else if c == '/' && chars.peek() == Some(&'/') {
                break;
            } else if c == '/' && chars.peek() == Some(&'*') {
                chars.next();
                block_comment = true;
            } else {
                line.push(c);
            }
        }
        let trimmed = line.trim();
        let braces = line.matches('{').count() as isize - line.matches('}').count() as isize;
        if let Some(opened) = test_depth {
            depth = (depth as isize + braces).max(0) as usize;
            if depth <= opened && braces < 0 {
                test_depth = None;
            }
            continue;
        }
        if pending_test {
            pending_test = false;
            if trimmed.is_empty() {
                continue;
            }
            if !trimmed.contains('{') {
                // `#[cfg(test)] mod witness_tests;` — a declaration, not a region. The file
                // it names is decided by lib.rs, and this one keeps being production code.
                if trimmed.ends_with(';') {
                    continue;
                }
            } else {
                test_depth = Some(depth);
                depth = (depth as isize + braces).max(0) as usize;
                named = false;
                continue;
            }
        }
        if trimmed.starts_with("#[cfg(test)]") {
            pending_test = true;
            named = false;
            continue;
        }
        let sites = find_sites(&line);
        let here = opens_named_definition(trimmed) || named;
        for site in sites {
            if here {
                out.named += 1;
            } else {
                out.bare.push((index + 1, site));
            }
        }
        let mut bracket = 0i32;
        let mut ends_statement = false;
        for c in line.chars() {
            match c {
                '(' | '[' | '{' => bracket += 1,
                ')' | ']' | '}' => bracket -= 1,
                ';' if bracket <= 0 => ends_statement = true,
                _ => {}
            }
        }
        let block_edge = trimmed.ends_with('{') || trimmed.ends_with('}');
        named = here && !ends_statement && !block_edge;
        depth = (depth as isize + braces).max(0) as usize;
    }
    out
}

/// Production files: `lib.rs` plus every module `lib.rs` declares without `#[cfg(test)]`,
/// minus [`EXCLUDED`].
fn production_files() -> Vec<std::path::PathBuf> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = std::fs::read_to_string(src.join("lib.rs")).expect("lib.rs reads");
    let mut tested = false;
    let mut names: Vec<String> = vec!["lib".to_string()];
    for line in lib.lines() {
        let trimmed = line.trim();
        if trimmed == "#[cfg(test)]" {
            tested = true;
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("mod ")
            .or_else(|| trimmed.strip_prefix("pub(crate) mod "))
            .or_else(|| trimmed.strip_prefix("pub mod "))
        {
            if let Some(name) = rest.trim().strip_suffix(';') {
                if !name.contains("::") && !tested {
                    names.push(name.to_string());
                }
            }
        }
        if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with(']') {
            tested = false;
        }
    }
    let mut files: Vec<_> = names
        .into_iter()
        .filter(|name| !EXCLUDED.contains(&name.as_str()))
        .map(|name| src.join(format!("{name}.rs")))
        .collect();
    files.sort();
    files
}

/// Production files the standard does not apply to, with the reason in the ledger entry:
/// `generated` is one match arm per 6502 opcode — its wide literals are the ISA, not
/// addresses the project chose.
const EXCLUDED: [&str; 1] = ["generated"];

/// The per-file ceiling on bare sites, pinned at the number the last batch left behind
/// (【P165a】 set it at 986→674; 【P187a】 named twelve more state bytes and set 602;
/// 【P205a】 named the six remaining flier-record fields — every `$4348/$434A..$434E`
/// access in the fused layer now reads a name that says which byte of the record it is —
/// and set 569; 【P206a】 named the whole bomb record — its nine fields plus the two speed
/// tables and the live-bomb tally (`$6B49..$6B59`, `$6B5B`, `$6B91`, `$6CD7`) — and set 523;
/// 【P211a】 named the saboteur-walk block `$5B26-$5B2C` plus the live-bomber tally `$42D5`
/// and the gun-base once-flag `$6C5B` (and moved those eight spellings out of
/// `domain_export` into the registry) — and set 487; ★【P215a】 named the shrapnel
/// fragment record block — `SHRAPNEL_BASE` plus `SHRAPNEL_FIELD_STRIDE` and the eight
/// fields the fused layer was still spelling inline, seven of them derived as
/// `base + field * stride` instead of typed — which removed **33** sites, and set 454;
/// ★【P216a】 named the spawner's parameter block `$52E0..$52EC` — thirteen scratch cells
/// the `$510E` entry parks its six pushed arguments, its two saved registers and its four
/// loop counters in, derived as `SHRAPNEL_SPAWN_BASE + cell` and named after the
/// `sabotage_domain::ShrapnelSpawn` fields they hold, plus the `$52D0` burst-count table
/// they index — which removed **31** sites, and set 423).
/// ★【P217a】 named the rest of that data island — the eight tables the spawner reads
/// instead of computing (`$526C` fragment-class table, the five-entry per-kind mask/threshold
/// rows at `$52BC..$52D5`, `$52DC` colour set), the six table heads derived as
/// `SHRAPNEL_SPAWN_TABLE_BASE + n * SHRAPNEL_SPAWN_TABLE_STRIDE` — which removed **8** sites,
/// and set 415). What is left of the `$52xx` family is `$52EE` (the `update_shrapnel` entry the
/// dispatcher keys on) and `$525A` (a branch target *inside* `add_shrapnel` — the give-up path
/// of the free-slot scan, reached by `JMP` from `$519C`): addresses of code, which the standard
/// leaves literal, not data whose role a name could state.
/// ★【P218a】 named the whole shell-record block `$42F4..$42FD` — the pre-byte the
/// `$5CEC` clear loop starts on, the record base, and the nine fields of the 9-byte
/// record, every one derived through [`sabotage_domain::ShellField::offset`] so the
/// fused layer and the domain replay cannot keep separate spellings of the table
/// `fire_shell` fills and `update_shells` walks — which removed **31** sites,
/// and set 384). The stride-5 kill scan over this stride-9 table needed no new
/// name: the domain already spells that mismatch (`BOMB_SCAN_STRIDE`, `ScanAlias`).
/// ★【P219a】 named the score scratch span `$5BE0..$5BE5` — the shift pair the digit
/// drawer drains, its significant-digit latch, the delta pair both score callers park
/// `A`/`X` in, and the `$5BE3` byte the listing never mentions — derived as
/// `SCORE_SHIFT_LO + 1/2/4/5`, which removed **16** sites and set 368). `$5BE6` stays
/// literal with the family: it is `reduce_score`'s entry, the dispatch key — an
/// address of code, like `$52EE`/`$58F8`, not data whose role a name could state.
/// ★【P220a】 named the para record's row pair `$4370`/`$4371` — the live `y` the
/// motion ages into `old_y`, and the `old_y` the page (and the shell-versus-para
/// window) still shows — closing the record at exactly `PARA_STRIDE` bytes, which
/// removed **13** sites and set 355).
/// ★【P221a】 raised this number, and the raising is the finding: the counter used to treat
/// an **integer type suffix** as an identifier char, so `for base in [0x43F6u16, 0x43F7, …]`
/// read as three sites instead of four and the ledger read **355** where the source held
/// **359**. Fixing [`find_sites`] (see [`a_type_suffix_does_not_launder_a_site`]) made those
/// four visible in the same commit that raised the budget — **no source line moved** between
/// the two readings. This is the one place the ratchet runs "upwards": it corrects what the
/// ruler could see, not what the code had been cleaned to. ★【P222a】 named that whole
/// block — the ground columns around the centre `init_game` raises — so all four typed
/// sites and the nine counted ones left together, 359→348.
/// ★【P227a】 named the byte **just past** the ground table together with the ramps whose head
/// it is — the para-drop/flier-create pair `$440D`/`$4413` and the three bytes they drain into
/// (`$42E0` difficulty, `$42ED`/`$42EE` thresholds) — which removed **9** sites and set 334).
/// ★The naming carries a finding: both ramps are read at index 0 by the path that **opens a
/// game** (`$40AF LDX #$FF` → `$40DD INX`), and index 0 is exactly the byte a reseat scan digs
/// when the city's height law lets the walk leave its right edge. So that byte is live state
/// leaking into the next game, not slack after the table — see
/// [`crate::domain_ground_band_tests::a_reseat_scan_that_leaves_the_fresh_city_digs_the_ramp_and_falls_through_the_floor`].
/// 【P228a】 named the para record loop's **pass structure** — the two pass heads the ROM
/// labels `UpdateParas_EraseOld` / `UpdateParas_Cont`, the row-store join `UpdateParas_Comm`,
/// the `UpdateParas_NoCollateral` arm head, the `UpdateParas_Next` cell, the nine `JSR` return
/// points between them, and the `$4D4A` landing-row table (three readers of that table, not
/// two: `$4B0A`, `$4B38`, and `$59F0` where the saboteur takes his own walk row from it) —
/// which removed **30** sites and set 304).
/// ★That is a deliberate reading of 【P217a】's "addresses of code stay literal". What stays
/// literal there is a **dispatch key or a branch target**: a number whose whole job is "go to
/// that instruction". A pass head or a call's return point is a different thing — the name
/// states which pass of the entity's update this stretch of the routine is, which is the
/// vocabulary this ledger is written in, and the user's standard asks for the number to stop
/// being a number. So the line drawn here is: *a code address used as a jump destination stays
/// literal; a code address that marks a stage of the modelled routine gets named*, and each of
/// the fifteen names is tied to machine-derived truth in
/// [`crate::domain_para_pass_naming_tests`] (the ROM's own bytes at `$4D4A`, and the tracked
/// disassembly `sabotage_js/docs/DISASSEMBLY.md` for the code addresses — the backend erases
/// its code ranges to `$FF`, so those bytes are not on the machine to read).
/// ★【P231a】 named the **`$42xx` game-state family the frame body counts on** — the two event
/// counters that decide whether this frame drops or creates (`$42D6`/`$42D7`, with the
/// finding that the data listing lays each pair out as one `.byte $00,$00` row while the
/// **code** drains them with different reload values), the heli-mode pair and the wave tally it
/// drives (`$42E2`/`$42E3`), the copy-protection counter (`$42BB`), the last-paddle-reading base
/// (`$42DC`), the high-score BCD pair (`$42E6`/`$42E7`), the angle the turret sprite is painted
/// at (`$42E9`), the flag that opens the update block at all (`$4263`), and the four `JSR`
/// return points of `do_updates`' fan-out (`$427D`/`$4280`/`$4283`/`$4286`) —
/// which removed **27** sites and set 277). The same batch folded **18** duplicate spellings in
/// [`crate::domain_export`] onto that one registry, which is why the *named* total moved from
/// 236 to **230** while no provenance was lost: a fold onto a name that already exists removes a
/// spelling and adds none.
/// ★【P232a】 named the **`$41xx` frame-stage family** — every address `late_entry`'s straight-line
/// frame body hands back to: fifteen `JSR` return points plus the five addresses the ROM labels
/// itself (`$412A`/`$4151`/`$415C`/`$416C`/`$41A1`) — **17** sites under **16** new names, setting
/// 260 and leaving **zero** bare `$41xx` digits in the fused layer.
/// ★【P233a】 named the **`$40xx` frame-entry family** — the entry of each routine the crate
/// re-implements (`cold_init` `$4000`, `warm_init` `$400E`, `main_loop` `$40B4`, `late_entry`
/// `$40DD`) plus the title printer's return point inside `warm_init` (`$402F`) — **9** sites under
/// **5** names, setting 251 and leaving that family bare-free as well. ★Note what a *dispatch key*
/// now is: an entry constant used as a `match` arm is still a pattern, so naming keys costs nothing
/// and makes the arm read as `MAIN_LOOP_ENTRY => main_loop(...)`, which is the claim the witness
/// [`crate::domain_frame_entry_naming_tests`] checks three ways at once (listing label = constant =
/// callee). Lowering a number is the intended edit; raising one needs a sentence about why an
/// address could not be named in [`crate::ram_map`].
/// ★【P234a】 named the **`$C0xx` machine soft switches** — the eight latches in the I/O page
/// the fused layer touches: the speaker (`$C030`, once read and once tested, because *either*
/// access flips it), the keyboard pair (`$C000` data, `$C010` strobe), the two text latches
/// (`$C051`/`$C054`), the paddle trigger (`$C070`), and the two indexed paddle reads
/// (`$C064`/`$C061`) — **9** sites under **8** names, setting 242 and leaving the I/O page
/// bare-free. ★What a name means here is different from every RAM family above: the question
/// is not *which variable lives here* but *what the access does*, and six of the eight names
/// quote the listing's own bracket word for the latch (`[SPKR …]`/`[KBD …]`/`[KBDSTRB …]`/
/// `[TXTSET …]`/`[TXTPAGE1 …]`/`[PTRIG …]`). The two lines the listing leaves unannotated
/// (`$421C`/`$4253`) are named for their role inside `read_paddle`/`check_button` and nothing
/// more, and [`crate::domain_io_switch_naming_tests`] pins that absence of an annotation, so a
/// role name cannot quietly harden into a hardware word this disk never printed.
/// ★【P235a】 named the **`test_flier_shot` scratch five and the two returns that close that
/// routine** — `$6923`–`$6927`, five bytes the ROM parks in the tail of its own routine (the
/// listing prints each as a `.byte $00` **data row** carrying a `TestFlierShot_*` symbol, and
/// every store/load of it repeats that symbol in the annotation), plus `$6912` and `$6921`
/// where `add_shrapnel` and `increase_score` return — **12** sites under **7** names, setting
/// 230. ★These are the first rows in this registry whose name is **the ROM's own word** rather
/// than ours, so the witness [`crate::domain_flier_shot_scratch_naming_tests`] asks the strong
/// question: the constant's words and the symbol's words must be the same set. That question is
/// not decoration — while this batch was being written it caught `FPLIER` where the listing and
/// this crate both say `FLIER`, which no amount of green behaviour tests would have noticed.
/// ★【P236a】 named **the rest of the bomb routine family** — how the frame body gets into it
/// and how it closes its own loop: `TRY_DROP_BOMB_ENTRY`(`$6928`) and `UPDATE_BOMBS_ENTRY`(`$69D6`)
/// as dispatch keys, `UPDATE_BOMBS_LOOP`(`$69DD`, the disassembler's own `UpdateBombs_Loop:`) as
/// the back-edge target, and `UPDATE_BOMBS_ERASE_RETURN`(`$69F7`), where the record loop lands when
/// the erase pass calls the sprite drawer — **5** sites under **4** names, setting 225. ★Three of
/// the four are words the listing prints (two lowercase routine labels, one CamelCase symbol) and
/// the fourth is a role name with **no** label at that address, so
/// [`crate::domain_bomb_dispatch_naming_tests`] both asks for the label where a label exists and
/// pins the absence of one where it does not, with a guard that counts how many labels the window
/// really prints — otherwise “no label here” would pass for the wrong reason.
/// ★A routine that is never called is indistinguishable from one that is, which is why an entry
/// name is not done until a witness reads the ROM's own `JSR` into it.
/// ★【P237a】 named **the inside of that same pass**: `UPDATE_BOMBS_DRAW_RETURN`(`$6A12`, where the
/// draw pass comes back from `draw_bomb` and only then raises the active-bomb count) and
/// `UPDATE_BOMBS_SHRAPNEL_RETURN`(`$6A77`, back from `add_bomb_shrapnel`, before the gun-destroy
/// timer gets armed) — the two return points 【P236a】 left bare because they belong to the *other*
/// two passes; `UPDATE_BOMBS_NO_OVFL`(`$6A4E`, the disassembler's `UpdateBombs_NoOvfl:`, where the
/// left and right page-edge fix-ups rejoin); and the collision triple `DRAW_BOMB_CHECK_COLL1`
/// (`$6AC9`)/`DRAW_BOMB_CHECK_COLL2`(`$6ACF`)/`DRAW_BOMB_CHECK_COMM`(`$6AD2`), which the fused layer
/// does not run as a routine but hands to its own `check_bomb_coll` as a **which caller** tag —
/// ★the digit is the only thing saying which of the two image rows a contact came from. **9** sites
/// under **6** names, setting 216; four of the six are the listing's own symbols and two are
/// label-less return points, so [`crate::domain_bomb_draw_naming_tests`] keeps the two kinds apart
/// the way 【P236a】 did.
/// ★That is the asymmetry to remember before touching the floor below — naming always raises
/// `named`, folding always lowers it, and only `bare` ratchets upward.
const BUDGET: [(&str, usize); 6] = [
    ("cpu_ext", 0),
    ("data", 0),
    ("domain_export", 0),
    ("lib", 0),
    ("ram_map", 0),
    ("semantic_routines", 216),
];

/// Every production file is inside its budget, and the named sites have not been deleted to
/// get there.
#[test]
fn production_bare_addresses_stay_under_budget() {
    let files = production_files();
    assert!(
        files.len() >= BUDGET.len(),
        "the gate is reading {} production files, which is not this crate's module list: {} files are on the ledger",
        files.len(),
        BUDGET.len()
    );
    let mut offenders: Vec<String> = Vec::new();
    let mut named_total = 0usize;
    let mut seen: Vec<(String, usize)> = Vec::new();
    for path in &files {
        let stem = path
            .file_stem()
            .expect("a stem")
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(path).expect("a source file of this crate reads");
        let found = scan(&text);
        seen.push((stem.clone(), found.bare.len()));
        offenders.extend(
            found
                .bare
                .into_iter()
                .map(|(line, site)| format!("{stem}.rs:{line} {site}")),
        );
        named_total += found.named;
    }
    let mut reported: Vec<String> = Vec::new();
    for (stem, bare) in &seen {
        let budget = BUDGET.iter().find(|(name, _)| name == stem);
        let why = match budget {
            None => Some("not in the ledger"),
            Some((_, max)) if bare > max => Some("over budget"),
            Some((_, max)) if bare < max => Some("below budget: lower the number"),
            Some(_) => None,
        };
        if let Some(why) = why {
            reported.push(format!("{stem}: {bare} bare, {why}"));
        }
    }
    eprintln!(
        "p165a hex ledger: {} production files, {named_total} sites inside a named definition, \
         bare = {:?}",
        files.len(),
        seen.iter()
            .map(|(stem, bare)| format!("{stem}={bare}"))
            .collect::<Vec<_>>()
    );
    assert!(
        reported.is_empty(),
        "the ledger does not match the source: {reported:?}\n\
         a new inline address needs a name in ram_map (with the ROM site in its doc), and a \
         file that got cleaner should have its budget lowered in the same commit\n\
         bare sites: {offenders:?}",
    );
    // The floor is the other half of the ratchet: a budget can be met by naming addresses or
    // by deleting them. Measured the same way after 【P187a】: 210 named sites across the six
    // production files — 【P165a】's 198 (23 of them the registry it introduced) plus the 12 state
    // bytes 【P187a】 added to [`crate::ram_map`].
    //
    // ★【P231a】 reads **230**, and deliberately does not raise this floor to meet it: 18 of
    // those sites moved out of `domain_export` by *folding* duplicates onto a name the registry
    // already had, which lowers the count without losing a byte of provenance. A floor pinned at
    // the current reading would turn the next honest fold into a red gate, so the floor stays at
    // the number that means "the provenance is still there" (210) and `bare` carries the ratchet.
    assert!(
        named_total >= 210,
        "only {named_total} hex literals sit in named definitions across {} production files: \
         the budget is being met by deleting provenance, not by naming addresses",
        files.len()
    );
}

/// The exclusion list points at real production files, and only at them.
#[test]
fn generated_is_the_only_excluded_production_file() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for name in EXCLUDED {
        assert!(
            src.join(format!("{name}.rs")).is_file(),
            "the exclusion list names {name}.rs, which is not a source file: the exclusion is \
             pointing at nothing and hiding a file that was renamed"
        );
    }
    let files = production_files();
    assert!(
        !files
            .iter()
            .any(|p| p.file_stem().is_some_and(|s| s == "generated")),
        "generated.rs is both excluded and read — the exclusion does nothing"
    );
    // Its size is the reason the exclusion matters: an order of magnitude more literals than
    // everything else in the crate put together. If it ever shrinks to a hand-written file,
    // the exclusion has to be argued away rather than quietly kept.
    let text = std::fs::read_to_string(src.join("generated.rs")).expect("generated.rs reads");
    assert!(
        scan(&text).bare.len() > 3_000,
        "generated.rs reads smaller than the transcription this exclusion is about"
    );
}

/// The counter itself, including the case that would have silenced the whole gate.
#[test]
fn the_counter_survives_a_braceless_cfg_test() {
    // A bare site is a bare site.
    assert_eq!(scan("let v = lda_abs(c, bus, 0x42E4);").bare.len(), 1);
    // Naming it, in any of this crate's spellings, is what the standard asks for.
    assert_eq!(scan("pub(crate) const RNG: u16 = 0x42e4;").bare.len(), 0);
    assert_eq!(scan("const RNG: u16 = 0x42e4;").bare.len(), 0);
    // A comment is not code, and neither is a byte-shaped literal.
    assert_eq!(scan("// see $42E4 / 0x42e4 in the listing").bare.len(), 0);
    assert_eq!(scan("let mask: u8 = 0xff;").bare.len(), 0);
    // A `const` does not launder the body that follows it.
    let s = scan("const BASE: u16 = 0x4345;\nfn f() { lda(bus, 0x4346); }");
    assert_eq!((s.bare.len(), s.named), (1, 1));
    // An inline test module is skipped…
    let s = scan("#[cfg(test)]\nmod tests {\n    const X: u16 = 0x4d5e;\n    fn t() { go(0x4e1e); }\n}\nfn p() { go(0x6b51); }");
    assert_eq!(s.bare, vec![(6, "0x6b51".to_string())]);
    // …and a **braceless** declaration does not swallow the rest of the file.
    let s = scan("#[cfg(test)]\nmod witness_tests;\nfn p() { go(0x6b51); }");
    assert_eq!(
        s.bare,
        vec![(3, "0x6b51".to_string())],
        "a braceless #[cfg(test)] mod declaration silenced the rest of the file"
    );
}

/// ★【P221a】: a **cast is not an exemption**. This is the witness that would have caught the
/// blind spot — four sites in `semantic_routines` were spelled `0x43F6u16`, and the counter read
/// the `u16` as an identifier char, so it skipped them the way it skips prose.
#[test]
fn a_type_suffix_does_not_launder_a_site() {
    // The exact shape that hid, in the file that hid it: an array head typed by suffix.
    let s = scan("for base in [0x43F6u16, 0x43F7, 0x43F8, 0x43F9] {");
    assert_eq!(s.bare.len(), 4, "a typed suffix laundered a site: {s:?}");
    // Every spelling of the exemption that does not exist.
    for suffix in [
        "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize",
    ] {
        let line = format!("lda_abs(c, bus, 0x43e5{suffix});");
        assert_eq!(
            scan(&line).bare,
            vec![(1, "0x43e5".to_string())],
            "suffix `{suffix}` silenced a bare address: {line}"
        );
    }
    // Naming it still works with a suffix on the literal: the fix must not turn `ram_map`
    // into an offender.
    let s = scan("pub(crate) const GROUND: u16 = 0x43e5u16;");
    assert_eq!(
        (s.bare.len(), s.named),
        (0, 1),
        "a named typed literal read as bare: {s:?}"
    );
    // The fix stops short of two rules that are load-bearing the other way.
    //   * two digits is still one byte, suffix or not;
    //   * an alphanumeric run that is **not** a known suffix is still the boundary the rule
    //     was written around — the counter must not invent a site out of a typo.
    assert_eq!(
        scan("let mask: u16 = 0xffu16;").bare.len(),
        0,
        "the byte rule moved"
    );
    assert_eq!(
        scan("let x = 0x43e5qq;").bare.len(),
        0,
        "anything alphanumeric that is not a type suffix must still end the site"
    );
    // And the site is reported **without** the hat, so budgets and offender lists keep
    // comparing like for like.
    assert_eq!(scan("go(0x43E5u16);").bare, vec![(1, "0x43E5".to_string())]);
}

/// The gate reads the file list the way the crate is actually built.
#[test]
fn the_gate_reads_this_crate() {
    let files = production_files();
    let stems: Vec<String> = files
        .iter()
        .map(|p| {
            p.file_stem()
                .expect("a stem")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    for expected in ["lib", "ram_map", "semantic_routines", "domain_export"] {
        assert!(
            stems.iter().any(|s| s == expected),
            "{expected}.rs is production code and the gate is not reading it: {stems:?}"
        );
    }
    assert!(
        !stems.iter().any(|s| s.ends_with("_tests")),
        "a witness file reached the production list: {stems:?}"
    );
    // And it reads them as *code*: a crate with 5 production files' worth of statements
    // cannot come back with zero sites in named definitions.
    let named: usize = files
        .iter()
        .map(|p| scan(&std::fs::read_to_string(p).expect("a source reads")).named)
        .sum();
    assert!(
        named > 100,
        "the scan found {named} named sites: it is reading nothing"
    );
}

/// One address, one name. The registry is the single place a machine address is spelled, so
/// two entries with the same value would mean the drift the registry exists to prevent.
#[test]
fn the_registry_spells_no_address_twice() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("ram_map.rs");
    let text = std::fs::read_to_string(path).expect("ram_map.rs reads");
    let mut seen: Vec<(String, u32)> = Vec::new();
    for raw in text.lines() {
        let trimmed = raw.trim();
        let Some(rest) = trimmed.strip_prefix("pub(crate) const ") else {
            continue;
        };
        // Only the literal spellings are comparable; `FLIER_OLD_Y: u16 = FLIER_BASE + 1` is a
        // deliberate restatement of a layout offset, and its value is checked by the compiler.
        let Some((name_part, after_eq)) = rest.split_once('=') else {
            continue;
        };
        let value = after_eq.trim().trim_end_matches(';');
        if !value.starts_with("0x") {
            continue;
        }
        let _ = name_part;
        let name = rest.split(':').next().expect("a name").to_string();
        seen.push((
            name,
            u32::from_str_radix(&value[2..].replace('_', ""), 16).expect("hex"),
        ));
    }
    assert!(
        seen.len() > 15,
        "the registry reads as {} entries",
        seen.len()
    );
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            assert_ne!(
                seen[i].1, seen[j].1,
                "{} and {} spell the same machine address: fold them into one name",
                seen[i].0, seen[j].0
            );
        }
    }
}
