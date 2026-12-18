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
//! while the duplicated spellings disappeared. ★【P273a】 named the **text-printing family** —
//! `print_title`(`$6D8C`)/`print_dec16`(`$7131`)/`print_string`(`$7166`)/`set_text_ptr`(`$718A`)/
//! `output_char`(`$719A`) plus the listing's own `PrintDec16_PrintMaybe:`(`$7155`) — six entries
//! whose names the listing prints, which took **6** four-digit sites out of `semantic_routines`
//! (five dispatch keys and `print_dec16`'s tail-`JMP`) and set this ruler at **156**. ★Naming *this*
//! family is not about the number: it is that the write end of the text page — the byte every
//! character the player reads passes through — is now named on the caller's side too, next to the
//! 960 cells 【P268a】's口径 A reads out on the other side. What is left sits on a **per-file budget**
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

/// 【P238a】the **second ruler**. A callee that arrives split into two byte arguments —
/// `jsr_push(c, bus, 0x0E, 0x51)` — spells its address with **two** hex digits, and
/// [`find_sites`] reports three or more. ★So the ledger was blind to exactly the class of
/// sites this batch converts: naming [`crate::ram_map::ADD_SHRAPNEL_ENTRY`] deletes two
/// two-digit literals and adds one identifier, which moves `bare` by **zero**. Without a
/// second ruler the gate would watch that class grow forever and call it green.
///
/// Reports the callee as `$HILO`, the shape the ROM listing itself prints. A call that
/// already names its routine reports nothing — the name is what the ROM asks for, so no
/// address is left to read. `jsr_to`'s **fifth** argument (the return point) is a
/// four-digit literal and therefore stays in `bare`: ★the two rulers do not swallow each
/// other, which [`the_split_ruler_reads_split_callees_only`] pins.
fn find_split_callees(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0usize;
    loop {
        // Earliest needle wins, so the sites come back in column order like `bare` does.
        let mut best: Option<(usize, usize)> = None;
        for needle in ["jsr_push(", "jsr_to("] {
            if let Some(at) = line[from..].find(needle) {
                let found = from + at;
                if best.is_none_or(|(prev, _)| found < prev) {
                    best = Some((found, needle.len()));
                }
            }
        }
        let Some((at, len)) = best else { break };
        // ★The paren belongs to the needle: `jsr_to(` cannot match `jsr_to_abs(`.
        let open = at + len - 1;
        from = open + 1;
        let Some(args) = split_arguments(&line[open + 1..]) else {
            continue;
        };
        if args.len() < 4 {
            continue;
        }
        let (Some(lo), Some(hi)) = (byte_literal(args[2]), byte_literal(args[3])) else {
            continue;
        };
        out.push(format!("${:04X}", (u16::from(hi) << 8) | u16::from(lo)));
    }
    out
}

/// The arguments of a call whose opening paren was just consumed, split on **top-level**
/// commas. `None` when the paren does not close on this line: the ledger reads lines, and a
/// call wrapped across lines is something neither ruler resolves.
fn split_arguments(after_open: &str) -> Option<Vec<&str>> {
    let mut args: Vec<&str> = Vec::new();
    let mut depth = 1i32;
    let mut start = 0usize;
    for (at, c) in after_open.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    args.push(&after_open[start..at]);
                    return Some(args);
                }
            }
            ',' if depth == 1 => {
                args.push(&after_open[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    None
}

/// `0x0E` and nothing else: `0x` plus **exactly two** hex digits, no suffix, no expression.
/// ★Two digits is the whole point — three or more already belongs to [`find_sites`].
fn byte_literal(arg: &str) -> Option<u8> {
    let trimmed = arg.trim();
    let body = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))?;
    if body.len() != 2 || !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u8::from_str_radix(body, 16).ok()
}

/// What one source contributes: the sites outside a named definition (the offenders) and
/// the count inside one (the provenance the floor in [`production_bare_addresses_stay_under_budget`]
/// guards, so meeting a budget can never be done by deleting the names).
#[derive(Debug, Default, PartialEq, Eq)]
struct Scan {
    bare: Vec<(usize, String)>,
    /// 【P238a】 callees still spelled as two byte arguments, read by
    /// [`find_split_callees`] because [`find_sites`] cannot see two hex digits.
    split: Vec<(usize, String)>,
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
        for callee in find_split_callees(&line) {
            out.split.push((index + 1, callee));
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
/// ★**【P240a】 moved it again, by three: 215 → 212.** Same shape as 【P239a】, bigger: the three
/// four-digit sites were the `ret` arguments of `explode_gun`'s three internal calls
/// (`$6C0E`/`$6C16`/`$6C30`), and 【P232a】's ruler already says how to hold a label-less return
/// point — JSR / opcode `$20` / three bytes / `addr == call_site + 3` / the landing byte verbatim /
/// **no** label there — so naming them removes bare addresses without inventing a machine word.
/// ★**【P239a】 moved the floor by one: 216 → 215.** Not a fold and not a rename of a callee —
/// `jmp_abs(c, bus, 0x5BDC)` was the one four-digit site in this class that had a listing symbol
/// of its own (`DrawScore:`), so naming it removes a bare address instead of moving one into the
/// other ruler. ★Every other conversion in this family moves `bare` by zero, which is the point of
/// 【P238a】's note below.
/// ★【P238a】 did not move this floor either, and for a sharper reason than 【P231a】's fold:
/// it converted **17** calls from `jsr_push(c, bus, 0x0E, 0x51)` to
/// `jsr_abs(c, bus, ADD_SHRAPNEL_ENTRY)`, and ★every one of those sites was already invisible
/// to the counter above — two hex digits is below `find_sites`' three-digit floor. That is
/// why [`SPLIT_BUDGET`] exists, and why a batch that only ever reads `bare` cannot claim to
/// have emptied this class.
/// ★That is the asymmetry to remember before touching the floor below — naming always raises
/// `named`, folding always lowers it, and only `bare` ratchets upward.
/// ★**【P243a】 moved the floor by twelve — the largest single drop since this ledger began:
/// 211 → 199.** Nothing new was named: ★all twelve of these addresses already had a constant in
/// [`crate::ram_map`], and the only bare copy left was the **dispatch key** itself — the arm
/// `0x4c32 => draw_para_body(c, bus),`. 【P233a】's reading is the one that licenses this: a
/// dispatch key says exactly "pc equals this routine's entry", which is the same fact the
/// constant states, so writing the arm as `DRAW_PARA_BODY_ENTRY => …` spends no new name and
/// invents no new claim. ★Note what this does **not** touch: `named` stays where it was, because
/// that reading counts only the addresses sitting on a `const`/`static` line itself — the ledger's
/// one sanctioned place for a literal — and a `match` arm never sat there. So a dispatch key has
/// always been a `bare` site, which is exactly why nobody noticed twelve of them for twelve
/// batches: they were inside a modelled function, where 【P238a】's note taught us to look for
/// callees and no one thought to look for **keys**. Only `bare` moves, by one per key, and
/// [`crate::domain_dispatch_key_naming_tests`] now holds each of the twelve arms to the listing
/// label and the routine-table row above the address it names.
/// ★**【P244a】 took six more off this floor (211→…→193) and three off 【P238a】's ruler at the
/// same time (46 → 43), the first double conversion since 【P240a】.** The three sites were
/// `jsr_to(c, bus, 0x18, 0x60, 0x5F7D)` and its two siblings: the callee was spelled as operand
/// bytes and the return as a four-digit literal, so one call became two names — a *listed* entry
/// (`test_para_shot`/`test_bomb_shot`/`test_flier_shot`, each with label + table row + section
/// header) plus a **label-less** landing byte, held to two different rulers. ★Three of the entry
/// names were also still bare dispatch keys, which is why the same batch removes 3 + 3 = 6 bare
/// sites: 【P243a】's finding that a key is a `bare` site is what makes a freshly named entry lower
/// `bare` twice, once in the arm and once nowhere else.
/// ★**【P245a】 took seven more (193 → 186) without touching 【P238a】's ruler at all (43 stays).**
/// These are the **cheap half** of the shape 【P244a】 introduced: seven calls whose callee was
/// already named — `jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, 0x5525)` and six siblings — so the
/// only bare literal left was the **return point** itself. ★One name per site, one site per ruler:
/// the callee half of those calls already crossed over in an earlier batch, which is why this
/// family lowers `bare` by exactly one each and cannot move `split` even if asked. ★All seven
/// landing bytes are places the listing prints **no** label, so each name claims only which call
/// returns here (【P236a】's 口径), and 【P245a】's new witness holds every one of them to the
/// three-byte `JSR` at `ret − 3`, the opcode `$20`, the landing instruction, and the two labels the
/// listing prints around it.
/// ★**【P246a】 took seven more (186 → 179)**: four label-less landing bytes of the shrapnel family
/// plus the three dispatch arms of those same addresses — ★the cheapest shape on this ruler, because
/// the listing already prints the word (`draw_shrap_frag`/`test_shrp_hit_para`/`test_shrp_hit_flier`
/// each carry label + routine-table row + section header, so 【P233a】's three-way check ran for free).
/// ★**【P247a】 took four more (179 → 175)**: the two entries of 【P246a】's shape that were bare in
/// **two production places at once** — `erase_draw_flier`(`$6368`) and `bomb_shot_fx`(`$6B1D`) each
/// sat on a `match c.pc` arm as four digits *and* in the operand bytes of a hand-spelled call. ★So
/// this ruler moved four times for two names: two dispatch arms plus two label-less landing bytes
/// (`$6304`/`$6B0C`); the operand bytes themselves belong to the split ruler below, which is why
/// 4 and not 6.
/// ★**【P248a】 took five more (175 → 170)**, all five of them label-less landing bytes, and ★this is
/// the first batch where the address being named never opened a routine-table row: `$5402`
/// (`GetShrapnelBitmap`) and `$5460` (the `draw_shrap_frag` gate) are booked **inside** someone
/// else's range, so the callee book `CALLEES` gains **no** entry even though both rulers move five
/// places — the word ruler cannot run there, and 【P241a】's role witnesses run instead. ★Neither
/// address is a pc the machine sits on at a frame boundary either, so unlike 【P246a】/【P247a】 this
/// batch moves **no** dispatch arm: five names, five steps on this ruler, five on the one below.
/// ★**【P249a】 took eight more (170 → 162)** — ★the largest drop since 【P243a】's twelve, and it comes
/// from a shape that had never been seen whole: ★all four addresses named here were a `match c.pc`
/// arm **and** the operand bytes of a hand-spelled call, so four names removed four arms (this
/// ruler) and four callee spellings (the ruler below) at once. The other half is the two landing
/// bytes, and ★each of those counted **twice** on this ruler because the fused layer spells the
/// same byte in two statements — the `run_to` that stops there and the `if c.pc != …` that checks
/// it — so folding both into a named `jsr_to_abs` took four sites off this ruler for two names.
/// ★That is why this batch moves `bare` by eight while `named` moves by six: a landing byte carried
/// two bare spellings, not one, and 【P237a】's family note ("stopping and checking are two uses of
/// the same byte") is the precedent for counting them both.
const BUDGET: [(&str, usize); 7] = [
    ("cpu_ext", 0),
    ("data", 0),
    ("domain_export", 0),
    ("lib", 0),
    ("ram_map", 0),
    // 【P273a】文本画手一族（$6D8C/$7131/$7166/$718A/$719A＋$7155 中继）具名后：162 → 156。
    // 【P279a】命名债收尾：最后 15 枚四位派发键具名后 156 → 141（拆字节那 13 处走两位数字，
    // 本尺从一开始就看不见它们，见 [`SPLIT_BUDGET`]）。
    ("semantic_routines", 141),
    // 【P268a】口径 A 的读数层：它一开始就是零裸点——标签的行/列从领域的 `$6D8C`
    // 脚本表现查，行基址走 `text_line_addr`，所以这里根本没有地址可抄。
    ("text_readout", 0),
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

/// 【P238a】the second ruler's budget: callees still spelled as **two byte arguments**.
///
/// ★Same *equality* semantics as [`BUDGET`], for the same reason: over the number means a new
/// split callee appeared, under it means a conversion happened without the number being
/// lowered in the same commit. The two halves are the ratchet — and on this ruler they are the
/// *only* halves, because converting a callee moves `bare` by zero.
///
/// Reading at the start of 【P238a】: `semantic_routines` held **86** split callees; the 17
/// calls that now go through [`crate::semantic_routines::jsr_abs`] left **69**.
/// ★【P239a】 took the score family next — `jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY)` ×5 and
/// `jsr_to_abs(c, bus, REDUCE_SCORE_ENTRY, …)` ×1 left **63**, and 【P240a】's `sound` group —
/// `DRAW_GUN_BASE_ENTRY` ×2, `MAKE_SOUNDS_ENTRY` ×2, `EXPLODE_GUN_ENTRY` ×1 — leaves **58**. ★Each
/// batch's own count is measured against the ROM's `JSR` rows for that routine, never against
/// whatever the source happens to say. The two callees are
/// the last two entries of the `score` group, so the ROM's three score routines
/// (`increase_score`/`reduce_score`/`do_draw_score`) are now all called by name.
/// ★**【P246a】 took the four lines 【P244a】 left *double*-bare whose callee already had a listing
/// word (43 → 39).** One `jsr_to(c, bus, 0x20, 0x54, 0x5313)` line carried **two** debts — callee as
/// `0x20, 0x54` (this ruler) and landing as `0x5313` (the four-digit one) — and three of those four
/// addresses were **also** bare dispatch arms, so five names moved this ruler four times and the
/// other ruler seven. ★The two rulers move together only for that one shape: 【P245a】 proved the case
/// where only the four-digit ruler moves.
/// ★**【P247a】 took three more (39 → 36)**, and this is the one batch where a single routine can
/// cost this ruler **twice**: `bomb_shot_fx` was spelled as operand bytes in *two* places (the call
/// in `test_bomb_shot` and the call inside the `draw_bomb` shell scan, matching the ROM's two
/// `JSR $6B1D` rows exactly), while `erase_draw_flier` was spelled once. ★One name per routine, one
/// call per ROM `JSR` row — the equality the callee witness checks, and the reason a count of 2 here
/// is not a duplicate but the machine's own two calls.
/// ★**【P248a】 took five more (36 → 31)**: four hand-spelled `JSR $5402` rows (two in
/// `update_shrapnel`'s erase and draw passes, one on each shrapnel hit tail — ★the same entry
/// spelled four times because four routines ask it) plus the one `JSR $5460` gate call. ★For the
/// first time the callee behind them is an address the routine table never booked, so this ruler
/// drops five while [`CALLEES`](crate::domain_jsr_callee_naming_tests) stays exactly as long as it
/// was: a lower number here is not always a new entry there, and the five role witnesses are what
/// say why.
/// ★**【P273a】 took the whole text-printing family (22 → 13)** — 11 sites in one batch, the widest
/// move on this ruler since 【P249a】: `JSR $6D8C`×1 (the death re-print's own callee) /
/// `JSR $7131`×2 / `JSR $7155`×3 / `JSR $7166`×2 / `JSR $718A`×1 / `JSR $719A`×2. ★Five of the six
/// counts equal the ROM's own `JSR` row count for that routine read from the listing; the exception
/// is `print_string`, where the ROM prints **24** rows because `print_title` is its only caller and
/// this crate implements `print_title` as one fused routine — [`crate::domain_jsr_callee_naming_tests`]
/// pins that arithmetic rather than hiding it. ★`text_dup` (`$7303`–`$736B`) prints further
/// `JSR $7155`/`$718A`/`$719A` rows and none of them counts: the routine table itself books that span
/// as 未引用的重复文本例程副本, and [`crate::domain_page_writer_census_tests`] carries it as a
/// drawer that has never run on any ride.
/// ★**【P249a】 took nine more (31 → 22)**: `JSR $423F` ×3 (the widest callee on this ruler since
/// 【P248a】's `$5402` ×4 — the fire-button debounce is reached from `late_entry` twice and from
/// `do_updates` once) and `$5A6B` ×2, `$6A87` ×2, `$6B2F` ×2. ★For the first time every one of these
/// nine also sat on a dispatch arm, so 【P243a】's "a key is a `bare` site" and 【P238a】's split
/// ruler moved on the same four addresses — 9 here, 8 there, 6 new names.
const SPLIT_BUDGET: [(&str, usize); 7] = [
    ("cpu_ext", 0),
    ("data", 0),
    ("domain_export", 0),
    ("lib", 0),
    ("ram_map", 0),
    // 【P273a】文本打印一族 11 处全部走具名 jsr_abs：22 → 13。剩下的 13 处是帧首派发与
    // do_updates 扇出那一批（P274a 排队①）。
    // 【P279a】命名债收尾：那 13 处全部走具名 jsr_abs／jsr_to_abs；check_button 里一处手内联的
    // fire_shell 总线序列也 lift 成同一枚具名调用：13 → 0，本尺到底。
    ("semantic_routines", 0),
    // 【P268a】同上：读数层不发起任何带地址的调用。
    ("text_readout", 0),
];

/// Every production file is inside its split-callee budget.
#[test]
fn production_split_callees_stay_under_budget() {
    let files = production_files();
    assert!(
        files.len() >= SPLIT_BUDGET.len(),
        "the second ruler is reading {} production files, which is not this crate's module \
         list: {} files are on the ledger",
        files.len(),
        SPLIT_BUDGET.len()
    );
    let mut offenders: Vec<String> = Vec::new();
    let mut seen: Vec<(String, usize)> = Vec::new();
    for path in &files {
        let stem = path
            .file_stem()
            .expect("a stem")
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(path).expect("a source file of this crate reads");
        let found = scan(&text);
        seen.push((stem.clone(), found.split.len()));
        offenders.extend(
            found
                .split
                .into_iter()
                .map(|(line, callee)| format!("{stem}.rs:{line} -> {callee}")),
        );
    }
    let mut reported: Vec<String> = Vec::new();
    for (stem, split) in &seen {
        let budget = SPLIT_BUDGET.iter().find(|(name, _)| name == stem);
        let why = match budget {
            None => Some("not in the ledger"),
            Some((_, max)) if split > max => Some("over budget"),
            Some((_, max)) if split < max => Some("below budget: lower the number"),
            Some(_) => None,
        };
        if let Some(why) = why {
            reported.push(format!("{stem}: {split} split callees, {why}"));
        }
    }
    eprintln!(
        "p238a split ledger: {} production files, callees = {:?}",
        files.len(),
        seen.iter()
            .map(|(stem, split)| format!("{stem}={split}"))
            .collect::<Vec<_>>()
    );
    assert!(
        reported.is_empty(),
        "the split ledger does not match the source: {reported:?}\n\
         a callee spelled as two byte arguments needs a name in ram_map and a `jsr_abs` call, \
         and a file that got cleaner should have its budget lowered in the same commit\n\
         split callees: {offenders:?}",
    );
}

/// ★The second ruler reads what it claims to read, and nothing else. Written in this file
/// rather than in a witness module because `scan` lives here, and a ruler nobody can call
/// cannot be tested — the same reason 【P165a】 put its own gate here.
#[test]
fn the_split_ruler_reads_split_callees_only() {
    let split_only = scan("jsr_push(c, bus, 0x0E, 0x51);\n");
    assert_eq!(
        split_only.split,
        vec![(1, "$510E".to_string())],
        "a lo/hi pair must come back as the address the ROM listing prints"
    );
    assert!(
        split_only.bare.is_empty(),
        "★and the first ruler must still be blind to it: {got:?}",
        got = split_only.bare
    );

    // Two rulers, no swallowing: the callee lands here, the return point stays in `bare`.
    let both = scan("let back = jsr_to(c, bus, 0x2F, 0x6B, 0x6A77);\n");
    assert_eq!(both.split, vec![(1, "$6B2F".to_string())]);
    assert_eq!(
        both.bare
            .iter()
            .map(|(_, site)| site.as_str())
            .collect::<Vec<_>>(),
        vec!["0x6A77"],
        "jsr_to's fifth argument is a return point, not a callee"
    );

    // A named call leaves nothing for either ruler to read.
    let named = scan("jsr_abs(c, bus, ADD_SHRAPNEL_ENTRY);\n");
    assert!(
        named.split.is_empty() && named.bare.is_empty(),
        "the conversion this batch is making must actually lower the count: {named:?}"
    );

    // `jsr_to_abs` is not `jsr_to`; only its return point is a site.
    let abs = scan("jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, 0x6C30);\n");
    assert!(
        abs.split.is_empty(),
        "the needle carries a paren, so a named jsr_to_abs cannot read as a callee: {abs:?}"
    );
    assert_eq!(
        abs.bare.len(),
        1,
        "its return point stays on the first ruler"
    );

    // A byte mask is not a callee, and neither is a parameter list.
    for line in [
        "let mask: u16 = 0xff;\n",
        "fn jsr_push(c: &mut C, bus: &mut B, lo: u8, hi: u8) {}\n",
    ] {
        let read = scan(line);
        assert!(
            read.split.is_empty() && read.bare.is_empty(),
            "{line:?} is not a callee: {read:?}"
        );
    }
}
