//! 【P236a】witnesses for the rest of the **bomb routine family**: the two entries the frame body
//! calls (`$6928` `try_drop_bomb`, `$69D6` `update_bombs`), the label that closes the record loop
//! (`$69DD` = the disassembler's own `UpdateBombs_Loop`), and the byte the erase pass returns to
//! after calling the sprite drawer (`$69F7`). [`crate::ram_map`] now carries four names for the
//! **5** digit sites that were left in the fused layer, taking it from 230 to 225.
//!
//! ★The four names come from two different places, and the witnesses keep them apart:
//! * **the ROM labels the two entries and the loop.** The listing prints `try_drop_bomb:` above
//!   `$6928`, `update_bombs:` above `$69D6`, and `UpdateBombs_Loop:` above `$69DD`; the routine
//!   table prints the entries as range rows, and each ROM call site repeats the word in its own
//!   annotation (`$413E JSR $69D6 ; 调用 update_bombs`). So those three are held to the machine:
//!   label, table row, and annotation must all say the constant's word. For the loop, whose label
//!   is CamelCase like 【P235a】's symbols, the check is the strong one — **the constant's words
//!   and the label's words must be the same set**.
//! * **the listing prints no label at `$69F7`.** That name is ours and claims only that the erase
//!   pass's call into `draw_bomb` returns there, so it is held to 【P232a】's ruler (a three-byte
//!   `JSR`, callee named by a section header, the landing byte being what the loop parked) **and**
//!   to the absence of a label. ★The absence is pinned, not assumed: a separate witness counts how
//!   many labels the window really prints, so "no label here" cannot pass because the reader
//!   stopped keeping labels.
//!
//! Not proven here: that a bomb is ever dropped or moved in a real frame (the page and kill
//! goldens pin that), nor that `$69F7` is the only return point inside `update_bombs` — `$6A12`
//! and `$6A77` belong to the drawer and the shrapnel tail, and that `$6Axx` family is still bare.

use crate::domain_flier_shot_scratch_naming_tests::words;
use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    TRY_DROP_BOMB_ENTRY, UPDATE_BOMBS_ENTRY, UPDATE_BOMBS_ERASE_RETURN, UPDATE_BOMBS_LOOP,
};
use std::path::Path;

/// An entry the frame body calls: our constant, the address, the routine word the listing uses,
/// the ROM line that calls it, and the dispatch arm the fused layer must read exactly.
struct Entry {
    name: &'static str,
    addr: u16,
    routine: &'static str,
    table_row: &'static str,
    call_site: u16,
    arm: &'static str,
}

const ENTRIES: [Entry; 2] = [
    Entry {
        name: "TRY_DROP_BOMB_ENTRY",
        addr: TRY_DROP_BOMB_ENTRY,
        routine: "try_drop_bomb",
        table_row: "| `$6928` | `$69D6` | bomb | `try_drop_bomb` |",
        call_site: 0x414E,
        arm: "TRY_DROP_BOMB_ENTRY => try_drop_bomb(c, bus),",
    },
    Entry {
        name: "UPDATE_BOMBS_ENTRY",
        addr: UPDATE_BOMBS_ENTRY,
        routine: "update_bombs",
        table_row: UPDATE_BOMBS_ROW,
        call_site: 0x413E,
        arm: "UPDATE_BOMBS_ENTRY => update_bombs(c, bus),",
    },
];

/// The loop: 【P235a】's strong form, because the listing gives this address a symbol of its own.
const LOOP_LABEL: &str = "UpdateBombs_Loop";
const UPDATE_BOMBS_ROW: &str = "| `$69D6` | `$6A87` | bomb | `update_bombs` |";
const LOOP_ROM_JUMP: u16 = 0x6A83;

/// The erase pass's return point, and the call whose return it is.
const ERASE_CALL: u16 = 0x69F4;
const DRAW_BOMB: u16 = 0x6A87;

/// The two addresses a routine-table range row prints, in order: where the routine starts and
/// where the next one begins. A row that stops printing two addresses is a table we no longer read.
fn range_of(row: &str) -> (u16, u16) {
    let addrs: Vec<u16> = row
        .split('|')
        .filter_map(|cell| {
            let cell = cell.trim().trim_matches('`');
            u16::from_str_radix(cell.strip_prefix('$')?, 16).ok()
        })
        .collect();
    assert_eq!(
        addrs.len(),
        2,
        "a routine-table range row should print exactly two addresses, got {addrs:?}: {row}"
    );
    (addrs[0], addrs[1])
}

pub(crate) fn fused_layer() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    std::fs::read_to_string(&path).expect("the fused layer reads")
}

/// The fused layer without its `ram_map` import block, so a name count counts uses.
pub(crate) fn fused_uses() -> String {
    let mut out = fused_layer();
    let mut groups = 0usize;
    // ★【P273a】strip **every** `ram_map` import group, not just the first. The fused layer now keeps
    // two of them (rustfmt splits a long `use` when a batch adds names to it), and the old
    // find-the-first-`{`-then-the-first-`};` version left the second group's names behind — which read
    // as a call that never happens. The case that exposed it: `PRINT_DEC16_ENTRY` is a prefix of the
    // registry's `PRINT_DEC16_PRINT_MAYBE`, so the second group's import line counted as one
    // "call" and the honest one at the `jsr_abs` fell out of the arithmetic.
    while let Some(start) = out.find("use crate::ram_map::{") {
        let Some(close) = out[start..].find("};") else {
            panic!("a ram_map import group never closes");
        };
        let end = start + close + 2;
        out = format!("{}{}", &out[..start], &out[end..]);
        groups += 1;
    }
    assert!(
        groups >= 1,
        "the fused layer imports its registry — no group stripped"
    );
    out
}

/// ★【P273a】the address ranges the routine table books as a **dead copy**: rows whose own note
/// says 未引用的重复文本例程副本 …主程序不调用 — a byte-for-byte duplicate of live code that the
/// machine never runs and that the compiled instruction set does not contain.
///
/// ★Why a witness reading the listing needs this: `DISASSEMBLY.md` prints the duplicate's
/// instructions (`$7303`–`$736B`) exactly as it prints live code, including `JSR $7155`/`$718A`/
/// `$719A` rows. Counting those as calls would claim the machine reaches a text routine from places
/// it never does, and it would make 【P273a】's `rom_calls` numbers disagree with the compiled
/// instruction set (`workshop/gen/sabotage.listing.json`), which stops at `$71A2`.
/// ★The span is read from the table rather than hard-coded, and the caller asserts it was found —
/// an empty answer must not quietly turn this filter into a no-op.
pub(crate) fn dead_copy_spans() -> Vec<(u16, u16)> {
    let text = listing_text();
    let mut out = Vec::new();
    for line in text.lines().filter(|line| line.starts_with("| `$")) {
        let mut cells = line.split('|').map(|cell| cell.trim());
        let (Some(start), Some(end), Some(note)) = (cells.nth(1), cells.next(), cells.nth(3))
        else {
            continue;
        };
        if !(note.contains("未引用") || note.contains("不调用")) {
            continue;
        }
        let parse = |cell: &str| -> Option<u16> {
            u16::from_str_radix(cell.trim().trim_matches('`').trim_start_matches('$'), 16).ok()
        };
        if let (Some(lo), Some(hi)) = (parse(start), parse(end)) {
            out.push((lo, hi));
        }
    }
    out
}

/// ★【P243a】: `fused_uses()` with the **dispatch arms** taken out. An arm reads
/// `ADD_SHRAPNEL_ENTRY => add_shrapnel(c, bus),` and states "pc equals this entry" — the same
/// address, but it is not a call the ROM made, so a witness that compares our call count with the
/// listing's `JSR` rows must not count it. Before this batch there was nothing to exclude; now
/// twelve keys travel as names, and every one of them would otherwise look like an extra call.
pub(crate) fn fused_calls() -> String {
    fused_uses()
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !(trimmed.contains(" => ") && trimmed.ends_with("(c, bus),"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn registry() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ram_map.rs");
    std::fs::read_to_string(&path).expect("the registry reads")
}

/// The listing as raw text, for the claims the address-indexed reader drops: the routine table's
/// range rows and the `── $6A87  draw_bomb  [bomb] ──` section headers.
pub(crate) fn listing_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/sabotage_js/docs/DISASSEMBLY.md");
    std::fs::read_to_string(&path).expect("the tracked listing reads")
}

/// The `///` lines above a constant, flattened to one line so a phrase split across doc lines
/// still matches.
pub(crate) fn doc_of(text: &str, name: &str) -> String {
    let needle = format!("pub(crate) const {name}: u16 = ");
    let mut lines: Vec<&str> = Vec::new();
    let at = text
        .find(&needle)
        .unwrap_or_else(|| panic!("the registry has no {name}"));
    for line in text[..at].lines().rev() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("///") {
            lines.push(trimmed);
        } else {
            break;
        }
    }
    assert!(!lines.is_empty(), "{name} is defined without a doc line");
    lines
        .iter()
        .rev()
        .map(|line| line.trim_start_matches("///").trim_start())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The two entries are routine starts, and the listing says so twice over: a range row in the
/// routine table and a lowercase label above the first instruction. ★The dispatch arm must then
/// use **that** word as the routine it calls — a constant renamed away from the listing would keep
/// every behaviour test green while quietly severing the name from the machine.
#[test]
fn the_two_entries_are_the_routine_starts_the_table_prints() {
    let l = listing();
    let text = listing_text();
    let fused = fused_uses();
    for entry in ENTRIES {
        assert!(
            text.contains(entry.table_row),
            "{}: the routine table no longer prints that range row, so the claim that ${:04X} \
             starts the routine `{}` is no longer in the listing: {}",
            entry.name,
            entry.addr,
            entry.routine,
            entry.table_row
        );
        assert!(
            text.contains(&format!("── ${:04X}  {}  [", entry.addr, entry.routine)),
            "{}: expected a `── ${:04X}  {}  [bomb] ──` section header for the routine this entry \
             names",
            entry.name,
            entry.addr,
            entry.routine
        );
        let labels = l.labels.get(&entry.addr).unwrap_or_else(|| {
            panic!(
                "{}: the listing should label ${:04X} with the routine name `{}`, the way it \
                 labels every other entry this crate names",
                entry.name, entry.addr, entry.routine
            )
        });
        assert!(
            labels.iter().any(|seen| seen == entry.routine),
            "{}: the listing labels ${:04X} {labels:?}, not `{}`",
            entry.name,
            entry.addr,
            entry.routine
        );
        assert!(
            entry.routine.bytes().all(|b| !b.is_ascii_uppercase()),
            "{}: `{}` should be the listing's routine name (lowercase); an uppercase in it means \
             this entry now carries one of the disassembler's own symbols and the block doc needs \
             re-reading",
            entry.name,
            entry.routine
        );
        assert_eq!(
            fused.matches(entry.arm).count(),
            1,
            "{}: the dispatch arm should read exactly one `{}`",
            entry.name,
            entry.arm
        );
    }
}

/// The other side of the two entry names: the ROM's own `JSR` into them, and the registry sentence
/// that cites it. ★Each entry constant is used **once** in the fused layer (as a dispatch key), so
/// without this the names could not tell a routine the frame calls from one nothing reaches.
#[test]
fn the_rom_calls_each_entry_from_exactly_the_site_the_doc_cites() {
    let l = listing();
    let reg = registry();
    for entry in ENTRIES {
        let mut calls: Vec<u16> = l
            .mentions
            .get(&entry.addr)
            .map(|rows| {
                rows.iter()
                    .filter(|(_, line)| line.mnemonic == "JSR")
                    .map(|(from, _)| *from)
                    .collect()
            })
            .unwrap_or_default();
        calls.sort_unstable();
        assert_eq!(
            calls.as_slice(),
            [entry.call_site].as_slice(),
            "{}: the listing's JSRs into ${:04X} moved — expected exactly ${:04X}",
            entry.name,
            entry.addr,
            entry.call_site
        );
        let line = l.at(entry.call_site, entry.name);
        assert!(
            line.is("JSR", &format!("${:04X}", entry.addr)),
            "{}: ${:04X} should be a JSR into this entry, got `{} {}` ({:?} is not the opcode \
             byte $20)",
            entry.name,
            entry.call_site,
            line.mnemonic,
            line.operand,
            line.bytes
        );
        assert!(
            line.note.contains(entry.routine),
            "{}: the call at ${:04X} should be annotated with the routine it enters (`{}`): {:?}",
            entry.name,
            entry.call_site,
            entry.routine,
            line.note
        );
        let doc = doc_of(&reg, entry.name);
        let cited = format!("${:04X}", entry.call_site);
        assert!(
            doc.contains(&cited),
            "{}: the registry doc must cite the ROM call site (`{}`) it claims — the address is \
             how the next reader finds the line again",
            entry.name,
            cited
        );
    }
}

/// ★**The loop name is the disassembler's own symbol, word for word** — 【P235a】's ruler, now on a
/// label instead of a data row. `UPDATE_BOMBS_LOOP` splits to `update`/`bombs`/`loop`, the listing
/// prints `UpdateBombs_Loop:` above `$69DD`, and the machine jumps back there from `$6A83`, whose
/// annotation repeats the same symbol.
#[test]
fn the_loop_constant_is_the_word_the_listing_prints() {
    let l = listing();
    let fused = fused_uses();
    let labels = l.labels.get(&UPDATE_BOMBS_LOOP).unwrap_or_else(|| {
        panic!(
            "UPDATE_BOMBS_LOOP holds $69DD, where the listing prints `{LOOP_LABEL}:` — that label \
             is the whole reason this constant may use the word"
        )
    });
    assert!(
        labels.iter().any(|seen| seen == LOOP_LABEL),
        "UPDATE_BOMBS_LOOP claims $69DD is `{LOOP_LABEL}`, but the listing labels it {labels:?}"
    );
    let mut ours = words("UPDATE_BOMBS_LOOP");
    let mut theirs = words(LOOP_LABEL);
    ours.sort_unstable();
    ours.dedup();
    theirs.sort_unstable();
    theirs.dedup();
    assert_eq!(
        ours, theirs,
        "UPDATE_BOMBS_LOOP must be `{LOOP_LABEL}` word for word — this is the ROM's name, not a \
         role we invented"
    );
    // ★Containment is held against the table, not against another one of our own constants: the
    // routine row says where `update_bombs` ends, and the loop must sit inside that range.
    let row = UPDATE_BOMBS_ROW;
    assert_eq!(
        listing_text().matches(row).count(),
        1,
        "the routine table should print update_bombs' range row exactly once: {row}"
    );
    let (start, end) = range_of(row);
    assert!(
        start <= UPDATE_BOMBS_LOOP && UPDATE_BOMBS_LOOP < end,
        "UPDATE_BOMBS_LOOP (${:04X}) should sit inside update_bombs, whose range row is {row}",
        UPDATE_BOMBS_LOOP
    );
    let jump = l.at(LOOP_ROM_JUMP, "UPDATE_BOMBS_LOOP");
    assert!(
        jump.is("JMP", "$69DD"),
        "${LOOP_ROM_JUMP:04X} should be the ROM's `JMP $69DD` back to the loop, got `{} {}` — if \
         the ROM no longer hands the loop to the next record this way, the sentence above the four \
         constants is wrong",
        jump.mnemonic,
        jump.operand
    );
    assert!(
        jump.note.contains(LOOP_LABEL),
        "the JMP at ${LOOP_ROM_JUMP:04X} should be annotated with `{LOOP_LABEL}`: {:?}",
        jump.note
    );
    assert_eq!(
        fused.matches("jmp_abs(c, bus, UPDATE_BOMBS_LOOP);").count(),
        1,
        "the fused layer should model that back-edge exactly once"
    );
}

/// The fourth name is the weak kind: **no label at `$69F7`**. So it is held to the ruler and to
/// what the CPU lands on. ★The landing byte is what makes this *the erase pass's* return rather
/// than the draw pass's: `UpdateBombs_Loop` parked the record index in `$76` precisely because the
/// drawer destroys `X`, and the first byte after the call takes it back.
#[test]
fn the_erase_return_is_the_drawer_call_inside_the_erase_pass() {
    let l = listing();
    let text = listing_text();
    let fused = fused_uses();
    let call = l.at(ERASE_CALL, "UPDATE_BOMBS_ERASE_RETURN");
    assert_eq!(
        call.bytes.first(),
        Some(&0x20),
        "${ERASE_CALL:04X} must be a JSR (opcode $20) for a return point to exist there: {:?}@",
        call.bytes
    );
    assert_eq!(
        call.bytes.len(),
        3,
        "${ERASE_CALL:04X} must be three bytes for its return to be ${:04X}: {:?}",
        ERASE_CALL + 3,
        call.bytes
    );
    assert_eq!(
        ERASE_CALL + 3,
        UPDATE_BOMBS_ERASE_RETURN,
        "UPDATE_BOMBS_ERASE_RETURN must be the byte right after the JSR at ${ERASE_CALL:04X}"
    );
    assert!(
        call.is("JSR", &format!("${DRAW_BOMB:04X}")),
        "${ERASE_CALL:04X} should call ${DRAW_BOMB:04X} (draw_bomb), got `{} {}`",
        call.mnemonic,
        call.operand
    );
    assert!(
        text.contains(&format!("── ${DRAW_BOMB:04X}  draw_bomb  [")),
        "the erase pass returns from a call to a routine the listing names, so the section header \
         `── ${DRAW_BOMB:04X}  draw_bomb  [bomb] ──` must exist"
    );
    let land = l.at(UPDATE_BOMBS_ERASE_RETURN, "UPDATE_BOMBS_ERASE_RETURN");
    assert!(
        land.is("LDX", "$76"),
        "${:04X} should be `LDX $76` — the record index `UpdateBombs_Loop` parked, taken back \
         after the drawer clobbered X — got `{} {}`",
        UPDATE_BOMBS_ERASE_RETURN,
        land.mnemonic,
        land.operand
    );
    assert!(
        !l.labels.contains_key(&UPDATE_BOMBS_ERASE_RETURN),
        "the listing now labels ${:04X} with {:?} — this constant's name is ours and claims only \
         which call returns here, so promote the name to the listing's word instead of leaving the \
         two apart",
        UPDATE_BOMBS_ERASE_RETURN,
        l.labels.get(&UPDATE_BOMBS_ERASE_RETURN)
    );
    assert_eq!(
        fused
            .matches("run_to(c, bus, UPDATE_BOMBS_ERASE_RETURN);")
            .count(),
        1,
        "the fused erase pass should stop at the return point once"
    );
    assert_eq!(
        fused
            .matches("if c.pc != UPDATE_BOMBS_ERASE_RETURN {")
            .count(),
        1,
        "the fused erase pass should also *check* that address once — stopping and checking are \
         two uses of the same byte"
    );
}

/// ★**Five digit sites, four names, nothing of this family left bare.** The ledger counts the whole
/// file; this counts this family, and the total is pinned so a site cannot be named by deleting a
/// claim about the others.
#[test]
fn the_family_leaves_no_bare_digits_and_uses_every_name() {
    let fused = fused_uses();
    let mut leftover: Vec<String> = Vec::new();
    let mut at = 0usize;
    while let Some(off) = fused[at..].find("0x") {
        let start = at + off + 2;
        at = start;
        let tail = &fused[start..];
        let head: Vec<char> = tail.chars().take(4).collect();
        if head.len() == 4
            && head[0].eq_ignore_ascii_case(&'6')
            && head[1].eq_ignore_ascii_case(&'9')
            && head[2].is_ascii_hexdigit()
            && head[3].is_ascii_hexdigit()
        {
            leftover.push(format!("0x{}", &tail[..4]));
        }
    }
    assert!(
        leftover.is_empty(),
        "this family was supposed to close; these digits are still spelled as numbers: {leftover:?}"
    );
    let sites = fused.matches("TRY_DROP_BOMB_ENTRY").count()
        + fused.matches("UPDATE_BOMBS_ENTRY").count()
        + fused.matches("UPDATE_BOMBS_LOOP").count()
        + fused.matches("UPDATE_BOMBS_ERASE_RETURN").count();
    // ★【P238a】 turned two more uses of this family from operand bytes into names: the frame's
    // `JSR $6928` and `JSR $69D6` now read `jsr_to_abs(c, bus, TRY_DROP_BOMB_ENTRY, …)` and the
    // same for `UPDATE_BOMBS_ENTRY`. ★Nothing about the behaviour moved — the two sites were the
    // invisible class (two hex digits each), which is exactly what the new `SPLIT_BUDGET` counts.
    assert_eq!(
        sites, 7,
        "four names should carry seven uses (two dispatch keys, one back-edge, one return point \
         used by both the stop and the check, and the 【P238a】 JSR pair into the two entry \
         points) — got {sites}"
    );
}

/// ★The anti-vacuous half of the no-label claim. 【P236a】 asserts the listing prints **no** label
/// at `$69F7`; a reader that had stopped collecting labels would pass that for the wrong reason.
/// So: the window really does print its labels, and two of the four addresses here really carry
/// one.
#[test]
fn the_listing_still_prints_this_many_labels_in_the_window() {
    let l = listing();
    let labels: Vec<&String> = l
        .labels
        .iter()
        .filter(|(addr, _)| **addr >= UPDATE_BOMBS_ENTRY && **addr <= 0x6A86)
        .flat_map(|(_, names)| names.iter())
        .filter(|name| name.starts_with("UpdateBombs"))
        .collect();
    assert!(
        labels.len() >= 5,
        "expected the listing to keep printing its UpdateBombs_* labels inside update_bombs \
         ($69D6–$6A86); it printed {} — if the listing format changed, the no-label claim at $69F7 \
         has to be re-read rather than trusted",
        labels.len()
    );
    let named = [UPDATE_BOMBS_ENTRY, UPDATE_BOMBS_LOOP]
        .iter()
        .filter(|addr| l.labels.contains_key(*addr))
        .count();
    assert_eq!(
        named, 2,
        "$69D6 and $69DD should both be labelled — that is what makes the third claim (no label at \
         $69F7) a fact about the listing rather than about this reader"
    );
}

/// Every ROM site each row claims, cited in the registry itself rather than only in this file.
#[test]
fn each_registry_row_documents_the_rom_sites_it_lists() {
    let reg = registry();
    for entry in ENTRIES {
        let doc = doc_of(&reg, entry.name);
        assert!(
            doc.contains(&format!("${:04X}", entry.addr)),
            "{}: its own address must appear in its doc line",
            entry.name
        );
        assert!(
            doc.contains(entry.routine),
            "{}: the doc must name the routine the listing uses (`{}`)",
            entry.name,
            entry.routine
        );
    }
    let loop_doc = doc_of(&reg, "UPDATE_BOMBS_LOOP");
    assert!(
        loop_doc.contains(LOOP_LABEL),
        "UPDATE_BOMBS_LOOP takes its word from `{LOOP_LABEL}`, so the doc must print that symbol"
    );
    assert!(
        loop_doc.contains(&format!("${LOOP_ROM_JUMP:04X}")),
        "UPDATE_BOMBS_LOOP should cite the ROM jump that re-enters the loop (${LOOP_ROM_JUMP:04X})"
    );
    let ret_doc = doc_of(&reg, "UPDATE_BOMBS_ERASE_RETURN");
    for cite in [format!("${ERASE_CALL:04X}"), "$69F7".into(), "$6A87".into()] {
        assert!(
            ret_doc.contains(&cite),
            "UPDATE_BOMBS_ERASE_RETURN should cite `{cite}` (the call, the landing byte, and the \
             callee) so the claim can be re-checked without this file"
        );
    }
    // Case-folded: the claim is about what the sentence says, not about how it starts.
    let ret_doc = ret_doc.to_lowercase();
    assert!(
        ret_doc.contains("draw_bomb") && ret_doc.contains("no label"),
        "UPDATE_BOMBS_ERASE_RETURN should say the callee is `draw_bomb` **and** that the listing \
         prints no label here, or the next reader cannot tell whose name this is"
    );
}
