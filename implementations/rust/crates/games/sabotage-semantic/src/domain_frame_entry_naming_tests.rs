//! 【P233a】witnesses for the `$40xx` **frame-entry** family: the five addresses by which
//! [`crate::semantic_routines`] hands control between the ROM's boot and frame routines — the
//! entry of each routine the crate re-implements (`cold_init` `$4000`, `warm_init` `$400E`,
//! `main_loop` `$40B4`, `late_entry` `$40DD`) and the one return point that lives inside that
//! range (`$402F`, where `warm_init` resumes after the title printer).
//!
//! 【P233a】replaced **9** bare `$40xx` digits with these five rows of [`crate::ram_map`]. A name
//! the fused layer's own prose vouches for is decoration, so each row is checked against the
//! tracked listing (`sabotage_js/docs/DISASSEMBLY.md`) with the reader borrowed from
//! [`crate::domain_state_family_naming_tests`], three ways:
//!
//! * **label = constant = callee.** The listing prints a label line above each entry, and the
//!   dispatch arm pairs this constant with a callee; the witness requires the label's word, the
//!   constant's value, and the callee named on that arm to be the *same routine*. A wrong digit
//!   lands on someone else's entry and goes red on all three at once.
//! * **no invented jumps.** Every `jmp_abs` the fused layer makes into one of these entries must
//!   have a `JMP` in the listing at a matching site, and the fused layer must not model *more*
//!   jumps into an entry than the ROM has. That is the difference between naming an address and
//!   making one up.
//! * **whose name is whose.** The four entry labels are lowercase — the same words as the Rust
//!   routines — while the symbols inside those same routines (`WarmInit_NotHigh`,
//!   `MainLoop_NotDelay`, `LateEntry_UpdateGame`, `EraseAndStart_Loop`) are the disassembler's
//!   CamelCase layer. Both shapes have to be present for the doc to be allowed to say "this entry
//!   name is ours"; if the listing's typography ever changes, the guard test says so instead of
//!   every label witness quietly reading nothing.
//!
//! Why the listing rather than [`crate::SemanticMachine`]: the semantic backend fills its code
//! ranges with `$FF` (see [`crate::data`]), because the fused layer re-implements these routines
//! — code bytes read off that machine would prove nothing about `$40B4`.
//!
//! Not proven here: that the fused layer runs the same routine the listing shows at these entries
//! (the frame-boundary goldens pin that), nor that a given ride ever reaches `$4000` at all.

use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    COLD_INIT_ENTRY, LATE_ENTRY, MAIN_LOOP_ENTRY, WARM_INIT_ENTRY, WARM_TITLE_RETURN,
};
use std::path::Path;

/// The four routine entries, each a row of `(constant, address, the word the listing labels it,
/// the ROM's JMP sites into it, how many of them the fused layer models as jumps)`.
///
/// The last column is not uniform on purpose. `main_loop` reaches `late_entry` by
/// `$40B1 JMP $40DD`, but the fused `main_loop` ends in a **direct call** to its own `late_entry`
/// routine, so that ROM jump has no `jmp_abs` counterpart here and `LATE_ENTRY` carries the
/// dispatch key only. Naming an entry does not oblige the fused layer to keep the ROM's *shape* of
/// transfer, only its destination — which is exactly the kind of asymmetry a witness should state
/// rather than average away.
const ENTRIES: [(&str, u16, &str, &[u16], usize); 4] = [
    (
        "COLD_INIT_ENTRY",
        COLD_INIT_ENTRY,
        "cold_init",
        &[0x42D2],
        1,
    ),
    (
        "WARM_INIT_ENTRY",
        WARM_INIT_ENTRY,
        "warm_init",
        &[0x4204],
        1,
    ),
    (
        "MAIN_LOOP_ENTRY",
        MAIN_LOOP_ENTRY,
        "main_loop",
        &[0x41ED, 0x4201],
        2,
    ),
    ("LATE_ENTRY", LATE_ENTRY, "late_entry", &[0x40B1], 0),
];

/// The boot-and-frame window 【P233a】 names entries in: `cold_init` through the end of
/// `late_entry`.
const WINDOW: (u16, u16) = (0x4000, 0x4206);

/// Read the fused layer once; every source-level witness below works off this text.
fn fused_layer() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    std::fs::read_to_string(&path).expect("the fused layer reads")
}

#[test]
fn the_five_entries_are_five_distinct_addresses_in_boot_to_frame_order() {
    // The claim being made is that these names *read*: boot first, then the title return, then
    // the frame tick, then the frame body. That is only true in ascending order, and it is the
    // order the crate's own routine table lists them in.
    let rows = [
        ("COLD_INIT_ENTRY", COLD_INIT_ENTRY),
        ("WARM_INIT_ENTRY", WARM_INIT_ENTRY),
        ("WARM_TITLE_RETURN", WARM_TITLE_RETURN),
        ("MAIN_LOOP_ENTRY", MAIN_LOOP_ENTRY),
        ("LATE_ENTRY", LATE_ENTRY),
    ];
    let mut previous: Option<u16> = None;
    for (name, addr) in rows {
        if let Some(last) = previous {
            assert!(
                last < addr,
                "{name} (${addr:04X}) is out of order after ${last:04X}"
            );
        }
        assert!(
            WINDOW.0 <= addr && addr <= WINDOW.1,
            "{name} (${addr:04X}) is outside the boot-and-frame window \
             ${WINDOW0:04X}..=${WINDOW1:04X} this family claims",
            WINDOW0 = WINDOW.0,
            WINDOW1 = WINDOW.1
        );
        previous = Some(addr);
    }
}

/// ★The three-way witness: the label the listing prints above the address, the constant, and the
/// callee written on the dispatch arm have to be the same routine. Any one of the three drifting
/// alone — a digit in `ram_map`, a renamed Rust routine, a re-ordered arm — goes red here.
#[test]
fn the_entry_label_the_listing_prints_is_the_word_our_dispatch_arm_calls() {
    let l = listing();
    let text = fused_layer();
    for (name, addr, word, _, _) in ENTRIES {
        let labels = l.labels.get(&addr).unwrap_or_else(|| {
            panic!("{name}: expected the listing to label ${addr:04X} `{word}:`")
        });
        assert!(
            labels.iter().any(|seen| seen == word),
            "{name} holds ${addr:04X}, but the listing labels that address {labels:?}, not {word}"
        );
        assert!(
            word.bytes().all(|b| !b.is_ascii_uppercase()),
            "{name}: the entry label `{word}` is supposed to be the listing's *routine* name \
             (lowercase, same word as the Rust routine); an uppercase in it means the entry now \
             carries one of the disassembler's own symbols and the doc needs re-reading"
        );
        let arm = format!("{name} => {word}(c, bus),");
        assert!(
            text.contains(&arm),
            "{name}: the dispatch arm should read `{arm}` — the constant, then the routine the \
             listing names at that address"
        );
    }
}

/// The other side of the entry names: the ROM's `JMP`s into them, and the fused layer's. A jump
/// the listing does not show would be an invented control transfer; a missing one would mean the
/// entry constant is being used as decoration.
#[test]
fn the_rom_jumps_into_these_entries_exactly_where_the_fused_layer_jumps() {
    let l = listing();
    let text = fused_layer();
    for (name, addr, word, rom_sites, fused_sites) in ENTRIES {
        let mut rom: Vec<u16> = l
            .mentions
            .get(&addr)
            .map(|rows| {
                rows.iter()
                    .filter(|(_, line)| line.mnemonic == "JMP")
                    .map(|(from, _)| *from)
                    .collect()
            })
            .unwrap_or_default();
        rom.sort_unstable();
        assert_eq!(
            rom.as_slice(),
            rom_sites,
            "{name}: the listing's JMPs into ${addr:04X} moved"
        );
        for from in rom_sites {
            let line = l.at(*from, name);
            assert!(
                line.note.contains(word),
                "{name}: the JMP at ${from:04X} should be annotated with the routine it enters \
                 ({word}): {:?}",
                line.note
            );
        }
        let rom_hex = rom
            .iter()
            .map(|from| format!("${from:04X}"))
            .collect::<Vec<_>>()
            .join(", ");
        let modelled = text.matches(&format!("jmp_abs(c, bus, {name});")).count();
        assert_eq!(
            modelled, fused_sites,
            "{name}: the fused layer models {modelled} jumps into ${addr:04X} but the ROM jumps \
             into it from {rom_hex}. Either a transfer was invented (delete it) or the doc above \
             ENTRIES no longer says how this entry is really reached (fix the sentence, not the \
             number, unless the ROM really changed hands)",
        );
    }
}

/// `$402F` is the only entry-family address that is not a routine start: it is the return point of
/// the title printer inside `warm_init`. So it gets 【P232a】's return-point test — three bytes
/// after a `JSR` whose annotation names the callee — rather than a label test.
#[test]
fn the_title_return_is_the_return_point_of_the_title_call() {
    let l = listing();
    let jsr_at = WARM_TITLE_RETURN - 3;
    let line = l.at(jsr_at, "WARM_TITLE_RETURN");
    assert_eq!(
        (line.mnemonic.as_str(), line.bytes.first().copied()),
        ("JSR", Some(0x20)),
        "WARM_TITLE_RETURN: ${jsr_at:04X} should be the JSR that prints the title: {line:?}"
    );
    assert_eq!(
        line.bytes.len(),
        3,
        "WARM_TITLE_RETURN: JSR absolute is three bytes: {line:?}"
    );
    let target = u16::from_le_bytes([line.bytes[1], line.bytes[2]]);
    assert_eq!(
        target, 0x6D8C,
        "WARM_TITLE_RETURN says the title printer lives at $6D8C, but ${jsr_at:04X} calls ${target:04X}"
    );
    assert!(
        line.note.contains("print_title"),
        "WARM_TITLE_RETURN: the annotation at ${jsr_at:04X} should name print_title: {:?}",
        line.note
    );
    // And the fused layer must actually ask the question the ROM asks, right after the call.
    let text = fused_layer();
    let call = text
        .find("print_title(c, bus);")
        .expect("warm_init should call print_title");
    let guard = text[call..]
        .find("if c.pc != WARM_TITLE_RETURN")
        .expect("warm_init should test pc against WARM_TITLE_RETURN after the title call");
    assert!(
        guard < 200,
        "the pc guard should follow the title call immediately, not {guard} bytes later"
    );
}

/// ★A witness that reads nothing is worse than no witness (【P228a】's guard, 【P225a】's
/// 空转断言). Both label shapes have to be findable in the window: our lowercase routine names and
/// the disassembler's CamelCase branch symbols. If the listing's typography changed, this fails
/// **first** and says what happened, instead of the label witnesses above reading an empty map.
#[test]
fn the_listing_keeps_two_label_shapes_in_this_window() {
    let l = listing();
    let in_window = l
        .labels
        .iter()
        .filter(|(addr, _)| WINDOW.0 <= **addr && **addr <= WINDOW.1);
    let ours: Vec<&String> = in_window
        .clone()
        .flat_map(|(_, names)| names.iter())
        .filter(|name| name.bytes().all(|b| !b.is_ascii_uppercase()))
        .collect();
    let theirs: Vec<&String> = in_window
        .clone()
        .flat_map(|(_, names)| names.iter())
        .filter(|name| name.bytes().any(|b| b.is_ascii_uppercase()))
        .collect();
    assert!(
        ours.len() >= ENTRIES.len(),
        "only {} lowercase routine labels parsed in ${:04X}..=${:04X}: the listing's entry \
         labels moved or changed shape, so the label witness above is reading nothing",
        ours.len(),
        WINDOW.0,
        WINDOW.1
    );
    assert!(
        theirs.len() >= 8,
        "only {} CamelCase symbols parsed in ${:04X}..=${:04X}: the disassembler's own symbol \
         layer is not where it was, so this file's claim that entry names are *ours* has no \
         contrast to be read against",
        theirs.len(),
        WINDOW.0,
        WINDOW.1
    );
}

/// A name nobody uses is decoration: the 9 sites this batch renamed have to be visible in the
/// fused layer **as names**. Counts are per name on purpose — a global sum would let one name lose
/// a use while another gained one. `COLD_INIT_ENTRY` and `WARM_INIT_ENTRY` are each used twice
/// (dispatch key plus a routine tail's jump), `MAIN_LOOP_ENTRY` three times (dispatch key plus the
/// frame body's two frame-endings), and `LATE_ENTRY` once, for the reason spelled out on
/// [`ENTRIES`].
#[test]
fn the_fused_layer_actually_uses_these_names() {
    let text = fused_layer();
    let rows: [(&str, usize); 5] = [
        ("COLD_INIT_ENTRY", 2),
        ("WARM_INIT_ENTRY", 2),
        ("WARM_TITLE_RETURN", 1),
        ("MAIN_LOOP_ENTRY", 3),
        ("LATE_ENTRY", 1),
    ];
    let mut renamed = 0;
    for (name, sites) in rows {
        assert_eq!(
            text.matches(name).count(),
            1 + sites,
            "{name} should appear once in the import list and {sites} times in routine bodies"
        );
        renamed += sites;
    }
    assert_eq!(renamed, 9, "【P233a】renamed 9 sites, not {renamed}");

    // ★The ratchet this batch leaves behind, second one in two batches: the `$40xx` family is now
    // **entirely** named in the fused layer, so nothing here may write `$4000`, `$400E`, `$402F`,
    // `$40B4` or `$40DD` as digits again — a new bare one is an entry that went unnamed, and
    // [`crate::ram_map`] has a row for each.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    let mut left: Vec<String> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        let mut at = 0;
        while let Some(found) = lower[at..].find("0x40") {
            let start = at + found;
            let tail = &line[start + 4..];
            let digits: String = tail.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            if digits.len() == 2 {
                left.push(format!(
                    "{}:{n} {}",
                    path.display(),
                    &line[start..start + 6]
                ));
            }
            at = start + 6;
        }
    }
    assert!(
        left.is_empty(),
        "a $40xx digit is left in the fused layer, where every boot and frame entry now has a \
         name: {left:?}"
    );
}
