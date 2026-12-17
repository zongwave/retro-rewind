//! 【P238a】witnesses for the **callee** half of the same address debt: the two routine entries the
//! fused layer used to call by spelling the operand bytes of `JSR $addr` by hand —
//! `add_shrapnel`(`$510E`) and `increase_score`(`$5BB8`).
//!
//! ★Why this class needed its own ruler at all: the ledger counts a `0x…` literal of **three or
//! more** digits, and a split callee spells its address as `0x0E, 0x51` — two digits each. So all
//! 86 calls of this class were invisible to 【P165a】's gate, and ★naming one moves `bare` by zero.
//! [`crate::hex_ledger_tests`] now carries a second ruler that counts the class; this module answers
//! the question a ruler cannot answer — whether the word it counts is the word the machine prints.
//!
//! Four claims, each held from a different side:
//! 1. the name is the listing's own routine word, seen **three** ways (routine-table range row,
//!    lowercase label above the first instruction, `── $ADDR  name  [group] ──` section header) —
//!    【P232a】's ruler, for an entry that carries no CamelCase symbol of its own;
//! 2. ★the fused layer calls each routine **exactly as often as the ROM does** (7 and 6), read once
//!    from the listing's `JSR` rows and once from the fused layer's own uses;
//! 3. the registry's own doc cites that count and quotes the section header, so the next reader can
//!    check the claim without re-running anything;
//! 4. ★no address the registry already names may come back as its two operand bytes — the exact
//!    shape this class was — checked against every four-digit constant in the registry, which is
//!    what stops 【P238a】's work from quietly un-doing itself a dozen batches from now.
//!
//! Not proven here: that `jsr_abs` has the same bus behaviour as the spelled-out `jsr_push` — that
//! is the equivalence stream (`routine_equiv`, which the wrapper was written to pass, and which
//! stays the only witness for it); nor that a burst or a score change ever happens in a real frame
//! (the page and kill goldens pin those); nor anything about the **63** callees still spelled as
//! bytes, which now sit on the second ruler instead of outside every ruler.

use crate::domain_bomb_dispatch_naming_tests::{
    doc_of, fused_layer, fused_uses, listing_text, registry,
};
use crate::domain_flier_shot_scratch_naming_tests::words;
use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    ADD_SHRAPNEL_ENTRY, DO_DRAW_SCORE_ENTRY, DRAW_SCORE_TRAMPOLINE, INCREASE_SCORE_ENTRY,
    REDUCE_SCORE_ENTRY,
};

/// A callee the fused layer now calls by name: our constant, the address, the routine word the
/// listing uses, the routine-table row that starts at that address, how many `JSR`s the ROM itself
/// makes into it, and how many calls the fused layer makes with the name.
/// ★The two counts are **measured separately**, not derived from each other: 【P239a】's
/// `do_draw_score` is the case where they differ, because the machine also reaches it through the
/// `DrawScore:` trampoline at `$5BDC`, which this crate inlines. `tail_note` has to explain any
/// difference — an unexplained one is exactly what a silently duplicated call would look like.
struct Callee {
    name: &'static str,
    addr: u16,
    routine: &'static str,
    group: &'static str,
    table_row: &'static str,
    rom_calls: usize,
    fused_calls: usize,
    tail_note: &'static str,
}

const CALLEES: [Callee; 4] = [
    Callee {
        name: "ADD_SHRAPNEL_ENTRY",
        addr: ADD_SHRAPNEL_ENTRY,
        routine: "add_shrapnel",
        group: "shrapnel",
        table_row: "| `$510E` | `$526C` | shrapnel | `add_shrapnel` |",
        rom_calls: 7,
        fused_calls: 7,
        tail_note: "",
    },
    Callee {
        name: "INCREASE_SCORE_ENTRY",
        addr: INCREASE_SCORE_ENTRY,
        routine: "increase_score",
        group: "score",
        table_row: "| `$5BB8` | `$5BE0` | score | `increase_score` |",
        rom_calls: 6,
        fused_calls: 6,
        tail_note: "",
    },
    Callee {
        name: "REDUCE_SCORE_ENTRY",
        addr: REDUCE_SCORE_ENTRY,
        routine: "reduce_score",
        group: "score",
        table_row: "| `$5BE6` | `$5C12` | score | `reduce_score` |",
        rom_calls: 1,
        fused_calls: 1,
        tail_note: "",
    },
    Callee {
        name: "DO_DRAW_SCORE_ENTRY",
        addr: DO_DRAW_SCORE_ENTRY,
        routine: "do_draw_score",
        group: "score",
        table_row: "| `$5C12` | `$5C9D` | score | `do_draw_score` |",
        rom_calls: 4,
        fused_calls: 5,
        tail_note: "one call per `JMP $5BDC`, the `DrawScore` trampoline this crate inlines",
    },
];

/// The address a routine-table range row **starts** with. ★Read out of the row, never handed to
/// it: a doc line can quote any row it likes, and only the row's own first cell says where the
/// table believes the routine begins.
fn row_start(row: &str) -> u16 {
    let cell = row
        .split('|')
        .nth(1)
        .unwrap_or_else(|| panic!("not a table row: {row}"))
        .trim()
        .trim_matches('`');
    let digits = cell
        .strip_prefix('$')
        .unwrap_or_else(|| panic!("the first cell of {row} does not start with $"));
    u16::from_str_radix(digits, 16).unwrap_or_else(|_| panic!("not a hex address in {row}"))
}

/// A function's body, taken from its signature to the first column-zero close brace. ★Enough for
/// a file whose helpers are written one per line, which is the shape 【P238a】's wrappers are.
fn body_of(text: &str, signature: &str) -> String {
    let at = text
        .find(signature)
        .unwrap_or_else(|| panic!("the fused layer has no {signature}"));
    let rest = &text[at..];
    let end = rest
        .find("\n}")
        .unwrap_or_else(|| panic!("{signature} never closes"));
    rest[..end + 2].to_string()
}

/// ★**The name is the listing's word, seen three ways** — plus the word ruler, weakened in exactly
/// one documented way: these entries carry no CamelCase symbol, so the only word the constant may
/// add to the listing's own is the role word `ENTRY`. A constant renamed to something else keeps
/// every behaviour test green while severing the name from the machine, which is what this catches.
#[test]
fn the_two_callees_are_the_routine_starts_the_listing_prints_three_ways() {
    let l = listing();
    let text = listing_text();
    for callee in CALLEES {
        assert_eq!(
            row_start(callee.table_row),
            callee.addr,
            "{} claims ${:04X}, but that table row starts somewhere else: {}",
            callee.name,
            callee.addr,
            callee.table_row
        );
        assert!(
            text.contains(callee.table_row),
            "{}: the routine table no longer prints that range row, so the claim that ${:04X} \
             starts `{}` is no longer in the listing: {}",
            callee.name,
            callee.addr,
            callee.routine,
            callee.table_row
        );
        assert!(
            text.contains(&format!(
                "── ${:04X}  {}  [{}] ──",
                callee.addr, callee.routine, callee.group
            )),
            "{}: expected the section header `── ${:04X}  {}  [{}] ──` above the routine this \
             entry names",
            callee.name,
            callee.addr,
            callee.routine,
            callee.group
        );
        let labels = l.labels.get(&callee.addr).unwrap_or_else(|| {
            panic!(
                "{}: the listing should label ${:04X} with the routine name `{}`, the way it \
                 labels every entry this crate names",
                callee.name, callee.addr, callee.routine
            )
        });
        assert!(
            labels.iter().any(|seen| seen == callee.routine),
            "{}: the listing labels ${:04X} {labels:?}, not `{}`",
            callee.name,
            callee.addr,
            callee.routine
        );
        assert!(
            callee.routine.bytes().all(|b| !b.is_ascii_uppercase()),
            "{}: `{}` should be the listing's lowercase routine name; an uppercase means this \
             entry now carries one of the disassembler's own symbols and the block doc above the \
             constant needs re-reading",
            callee.name,
            callee.routine
        );

        let mut ours = words(callee.name);
        let mut theirs = words(callee.routine);
        ours.sort_unstable();
        ours.dedup();
        theirs.sort_unstable();
        theirs.dedup();
        let missing: Vec<&str> = theirs
            .iter()
            .filter(|word| !ours.contains(word))
            .map(String::as_str)
            .collect();
        assert!(
            missing.is_empty(),
            "{} lost a word the listing's routine name `{}` carries: {missing:?}",
            callee.name,
            callee.routine
        );
        let extra: Vec<&str> = ours
            .iter()
            .filter(|word| !theirs.contains(word))
            .map(String::as_str)
            .collect();
        assert_eq!(
            extra,
            ["entry"],
            "{} may add the role word `entry` and nothing else to the listing's own words \
             ({:?} over {:?})",
            callee.name,
            ours,
            theirs
        );
    }
}

/// ★**Our layer calls each routine exactly as often as the machine does.** The ROM side is read
/// from the listing's own `JSR` rows (each of which must still be annotated with the routine
/// word); the fused side is counted as uses of the constant. ★Both numbers were measured before
/// this batch was written — 7 and 6 — and they are what makes the second ruler's budget more than
/// a number chosen to match whatever the source happens to say.
#[test]
fn the_fused_layer_calls_each_callee_exactly_as_often_as_the_rom_does() {
    let l = listing();
    let fused = fused_uses();
    for callee in CALLEES {
        let mut calls: Vec<u16> = l
            .mentions
            .get(&callee.addr)
            .map(|rows| {
                rows.iter()
                    .filter(|(_, line)| line.mnemonic == "JSR")
                    .map(|(from, _)| *from)
                    .collect()
            })
            .unwrap_or_default();
        calls.sort_unstable();
        assert_eq!(
            calls.len(),
            callee.rom_calls,
            "{}: the listing should print {} `JSR ${:04X}` rows; it prints {} from {calls:?}",
            callee.name,
            callee.rom_calls,
            callee.addr,
            calls.len()
        );
        for site in &calls {
            let line = l.at(*site, callee.name);
            assert!(
                line.is("JSR", &format!("${:04X}", callee.addr)),
                "{}: ${:04X} should be a JSR into this entry, got `{} {}`",
                callee.name,
                site,
                line.mnemonic,
                line.operand
            );
            assert!(
                line.note.contains(callee.routine),
                "{}: the call at ${:04X} should be annotated with the routine it enters (`{}`): \
                 {:?}",
                callee.name,
                site,
                callee.routine,
                line.note
            );
        }
        let ours = fused.matches(callee.name).count();
        assert_eq!(
            ours,
            callee.fused_calls,
            "{}: the fused layer should make {} calls with this name (the ROM makes {} `JSR`s into\
             ${:04X}{}) — it makes {ours}",
            callee.name,
            callee.fused_calls,
            callee.rom_calls,
            callee.addr,
            if callee.tail_note.is_empty() {
                String::new()
            } else {
                format!(", plus {}", callee.tail_note)
            }
        );
        if callee.fused_calls != callee.rom_calls {
            assert!(
                !callee.tail_note.is_empty(),
                "{}: this callee's fused count ({}) is not the ROM's JSR count ({}) and nothing \
                 explains the difference",
                callee.name,
                callee.fused_calls,
                callee.rom_calls
            );
        }
    }
}

/// The registry sentence a future reader actually has is the doc above the constant, so the count
/// and the section header have to live there, not only in this file.
#[test]
fn each_callees_registry_doc_cites_the_rom_call_count_it_must_match() {
    let reg = registry();
    for callee in CALLEES {
        let doc = doc_of(&reg, callee.name);
        let cited = format!("**{}** place", callee.rom_calls);
        assert!(
            doc.contains(&cited),
            "{}: the registry doc should cite the ROM's call count (`{}`); it says: {doc}",
            callee.name,
            cited
        );
        assert!(
            doc.contains(&format!(
                "── ${:04X}  {}  [{}] ──",
                callee.addr, callee.routine, callee.group
            )),
            "{}: the registry doc should quote the section header it takes the word from: {doc}",
            callee.name
        );
        assert!(
            doc.contains(&format!("${:04X}", callee.addr)),
            "{}: the registry doc should print the address itself, so the next reader can find \
             the listing line again: {doc}",
            callee.name
        );
    }
}

/// ★**The anti-regression tooth.** Every address the registry names used to be reachable as two
/// operand bytes, and 【P238a】 plus 【P239a】 converted 23 of the 86 this ruler found — so the
/// shape is still alive in
/// this file and a future edit can reach back for it. Nothing in the fused layer may spell a
/// **named** address little-endian as a byte pair, which is what the second ruler reports and
/// what `SPLIT_BUDGET` can only count, never name-check.
#[test]
fn a_named_address_never_comes_back_as_two_operand_bytes() {
    let reg = registry();
    let fused = fused_layer();
    const PREFIX: &str = "pub(crate) const ";
    const MIDDLE: &str = ": u16 = 0x";
    let mut scanned = 0usize;
    let mut offenders: Vec<String> = Vec::new();
    for raw in reg.lines() {
        let Some(head) = raw.trim().strip_prefix(PREFIX) else {
            continue;
        };
        let Some(at) = head.find(MIDDLE) else {
            continue;
        };
        let tail = &head[at + MIDDLE.len()..];
        let Some(hex) = tail.get(..4) else { continue };
        let Ok(value) = u16::from_str_radix(hex, 16) else {
            continue;
        };
        // Four digits and nothing else: a byte mask (`0x5c`) or a wide literal is not an address.
        if !tail[4..].starts_with(';') {
            continue;
        }
        scanned += 1;
        let (lo, hi) = (value as u8, (value >> 8) as u8);
        for pair in [
            format!("0x{lo:02X}, 0x{hi:02X}"),
            format!("0x{lo:02x}, 0x{hi:02x}"),
        ] {
            if fused.contains(&pair) {
                offenders.push(format!(
                    "{} (${value:04X}) is spelled {pair} again",
                    &head[..at]
                ));
            }
        }
    }
    // ★Anti-idle: the scan has to be looking at the registry, not at an empty iterator.
    assert!(
        scanned >= 130,
        "this witness read only {scanned} four-digit constants out of ram_map — the registry's \
         shape changed and the tooth above has gone blind"
    );
    assert!(
        offenders.is_empty(),
        "\u{2605}these addresses already have a name and are still spelled as operand bytes: \
         {offenders:?}\nname the callee and call it through jsr_abs instead"
    );
}

/// ★Both wrappers exist exactly once, and every call shape in this crate funnels through the one
/// `jsr_push` / `jsr_to` pair — a wrapper that grew its own inline push or its own `run_to` would
/// duplicate the bus sequence and the equivalence stream would stop covering the named half.
#[test]
fn the_two_wrappers_are_defined_once_and_share_one_bus_path() {
    let fused = fused_layer();
    for signature in ["fn jsr_abs<", "fn jsr_to_abs<"] {
        assert_eq!(
            fused.matches(signature).count(),
            1,
            "{signature} should be defined exactly once in the fused layer"
        );
    }
    let abs = body_of(&fused, "fn jsr_abs<");
    assert!(
        abs.contains("jsr_push(c, bus, addr as u8, (addr >> 8) as u8)"),
        "jsr_abs must push the address little-endian through jsr_push, which is the sequence the \
         equivalence stream measured: {abs}"
    );
    // ★【P238a】's own tooth T7 is why this asserts delegation instead of a body: a wrapper that
    // re-implemented push-run-compare here could drop the `run_to` and stay green, because the
    // equivalence stream enters through the callee rather than through this tail.
    let to_abs = body_of(&fused, "fn jsr_to_abs<");
    assert!(
        to_abs.contains("jsr_to(c, bus, addr as u8, (addr >> 8) as u8, ret)"),
        "jsr_to_abs must delegate to the jsr_to the stream already covers, spelling its address \
         little-endian, rather than copy the push-run-compare: {to_abs}"
    );
    assert!(
        !to_abs.contains("run_to("),
        "jsr_to_abs repeating run_to would re-create the copy 【P238a】 T7 proved unchecked: {to_abs}"
    );
}

/// ★**The arithmetic behind the one callee whose two counts differ.** `do_draw_score` is entered
/// by four ROM `JSR`s, yet the fused layer names it five times. The extra entry is not a fifth
/// `JSR`: it is the listing's own `DrawScore:` **trampoline** at `$5BDC` — `JSR $5C12` then `RTS`,
/// reached from exactly one place (`$5DE6`, the tail of `fire_shell`) by a `JMP`. This crate inlines
/// that block, so the fifth call is *this crate's* JSR, and this test is what stops the difference
/// from being read as a discrepancy in the ROM.
#[test]
fn the_draw_score_trampoline_explains_the_fifth_call() {
    let l = listing();
    let fused = fused_layer();
    let labels = l.labels.get(&DRAW_SCORE_TRAMPOLINE).unwrap_or_else(|| {
        panic!(
            "DRAW_SCORE_TRAMPOLINE exists because the listing labels ${:04X}; it no longer prints a \
             label there, so the name has lost the only word it was taken from",
            DRAW_SCORE_TRAMPOLINE
        )
    });
    assert!(
        labels.iter().any(|seen| seen == "DrawScore"),
        "the listing labels ${:04X} {labels:?}, not `DrawScore`",
        DRAW_SCORE_TRAMPOLINE
    );

    // The word ruler, with the one role word this shape needs. ★Not the equality ruler of
    // 【P235a】: the trampoline's own word is ours, because the block has no JSR of its own to name.
    let mut ours = words("DRAW_SCORE_TRAMPOLINE");
    let mut theirs = words("DrawScore");
    ours.sort_unstable();
    ours.dedup();
    theirs.sort_unstable();
    theirs.dedup();
    let extra: Vec<&str> = ours
        .iter()
        .filter(|word| !theirs.contains(word))
        .map(String::as_str)
        .collect();
    assert_eq!(
        extra,
        ["trampoline"],
        "DRAW_SCORE_TRAMPOLINE may add the role word `trampoline` to the listing's own words \
         ({ours:?} over {theirs:?}) and nothing else",
    );
    let missing: Vec<&str> = theirs
        .iter()
        .filter(|word| !ours.contains(word))
        .map(String::as_str)
        .collect();
    assert!(
        missing.is_empty(),
        "DRAW_SCORE_TRAMPOLINE lost a word the listing's label carries: {missing:?}"
    );

    // The ROM reaches it exactly once, by JMP, and the row's own note names the block.
    let mut jumps: Vec<u16> = l
        .mentions
        .get(&DRAW_SCORE_TRAMPOLINE)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| line.mnemonic == "JMP")
                .map(|(from, _)| *from)
                .collect()
        })
        .unwrap_or_default();
    jumps.sort_unstable();
    assert_eq!(
        jumps,
        vec![0x5DE6],
        "the listing should print exactly one `JMP ${:04X}`, at $5DE6",
        DRAW_SCORE_TRAMPOLINE
    );
    let row = l.at(0x5DE6, "the DrawScore trampoline's only in-edge");
    assert!(
        row.is("JMP", &format!("${:04X}", DRAW_SCORE_TRAMPOLINE)),
        "$5DE6 should be the JMP into the trampoline, got `{} {}`",
        row.mnemonic,
        row.operand
    );
    assert!(
        row.note.contains("DrawScore"),
        "the JMP at $5DE6 should be annotated with the label it enters: {:?}",
        row.note
    );

    // The fused layer's inlining: one named JMP, and immediately the block that label stands for.
    let needle = "jmp_abs(c, bus, DRAW_SCORE_TRAMPOLINE);";
    assert_eq!(
        fused.matches(needle).count(),
        1,
        "the fused layer should reach the trampoline exactly once, the way $5DE6 does"
    );
    let at = fused.find(needle).expect("the named jump");
    let after: Vec<&str> = fused[at + needle.len()..]
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .take(3)
        .collect();
    assert_eq!(
        after,
        [
            "jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);",
            "do_draw_score(c, bus);",
            "do_rts(c, bus, 0x60, 0x00);"
        ],
        "the trampoline is two instructions and a return: naming the jump means nothing unless the \
         block it lands in is the named callee's call and the RTS that hands back to it"
    );
}
