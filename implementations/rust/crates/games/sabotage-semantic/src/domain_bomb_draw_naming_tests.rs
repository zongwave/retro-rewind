//! 【P237a】witnesses for the **inside of the bomb pass**: the two places the record walk comes
//! back from a callee (`$6A12` from the sprite drawer, `$6A77` from the shrapnel burst), the point
//! where the two page-edge fix-ups rejoin (`$6A4E` = the disassembler's `UpdateBombs_NoOvfl`), and
//! the three addresses the drawer uses for its collision test (`$6AC9`/`$6ACF`/`$6AD2`, the
//! listing's `DrawBomb_CheckColl1`/`DrawBomb_CheckColl2`/`DrawBomb_CheckComm`).
//! [`crate::ram_map`] now carries six names for the **9** digit sites 【P236a】 left in the fused
//! layer, taking it from 225 to 216.
//!
//! ★The six names fall into the same two kinds 【P236a】 separated, and the witnesses keep them
//! apart: four addresses carry a CamelCase symbol of the disassembler's own above the instruction,
//! so those four constants are held to 【P235a】's strong ruler — **the constant's words and the
//! label's words must be the same set**. The two return points carry **no** label, so their names
//! claim only which call returns there; each is held to 【P232a】's ruler (a three-byte `JSR`, the
//! callee named by a section header, the landing byte being what the pass needed next) **and** to
//! the absence of a label, with 【P236a】's anti-idle guard counting how many labels the window
//! really prints so "no label here" stays a fact about the listing.
//!
//! ★One of these digits carries more than the others: the fused layer does not run the collision
//! triple as a routine, it calls its own `check_bomb_coll` and hands it which entry the machine
//! would have entered. So the digit is the only thing saying which image row a contact came from,
//! and a witness pins both uses (the tag, and the branch on the tag) rather than trusting a comment.
//!
//! Not proven here: that a bomb ever reaches the page edge or the gun in a real frame (the page and
//! kill goldens pin those), nor anything about the image-offset tables at `$6BCE`/`$6BCF`, which
//! stay bare — they are data, not addresses the code jumps to.

use crate::domain_bomb_dispatch_naming_tests::{
    doc_of, fused_layer, fused_uses, listing_text, registry,
};
use crate::domain_flier_shot_scratch_naming_tests::words;
use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    DRAW_BOMB_CHECK_COLL1, DRAW_BOMB_CHECK_COLL2, DRAW_BOMB_CHECK_COMM, UPDATE_BOMBS_DRAW_RETURN,
    UPDATE_BOMBS_NO_OVFL, UPDATE_BOMBS_SHRAPNEL_RETURN,
};

/// A labelled address: our constant and the symbol the listing prints above that instruction.
struct Symbol {
    name: &'static str,
    addr: u16,
    label: &'static str,
}

const SYMBOLS: [Symbol; 4] = [
    Symbol {
        name: "UPDATE_BOMBS_NO_OVFL",
        addr: UPDATE_BOMBS_NO_OVFL,
        label: "UpdateBombs_NoOvfl",
    },
    Symbol {
        name: "DRAW_BOMB_CHECK_COLL1",
        addr: DRAW_BOMB_CHECK_COLL1,
        label: "DrawBomb_CheckColl1",
    },
    Symbol {
        name: "DRAW_BOMB_CHECK_COLL2",
        addr: DRAW_BOMB_CHECK_COLL2,
        label: "DrawBomb_CheckColl2",
    },
    Symbol {
        name: "DRAW_BOMB_CHECK_COMM",
        addr: DRAW_BOMB_CHECK_COMM,
        label: "DrawBomb_CheckComm",
    },
];

/// The merge point's three in-edges in the ROM, and the drawer/shrapnel calls whose returns the
/// two label-less constants are.
const MERGE_EDGES: [(u16, &str); 3] = [(0x6A33, "BCC"), (0x6A3A, "JMP"), (0x6A47, "BCS")];
const DRAW_CALL: u16 = 0x6A0F;
const DRAW_BOMB: u16 = 0x6A87;
const SHRAPNEL_CALL: u16 = 0x6A74;
const ADD_BOMB_SHRAPNEL: u16 = 0x6B2F;

/// Where the ROM enters each collision entry.
const COLL1_CALL: u16 = 0x6AAC;
const COLL2_CALL: u16 = 0x6ABC;
const COMM_JUMP: u16 = 0x6ACC;

/// ★**Four of the six names are the disassembler's words, word for word** — 【P235a】's ruler on a
/// label. A constant renamed away from the symbol it sits under keeps every behaviour test green
/// while severing the name from the machine, which is what this catches.
#[test]
fn the_four_labelled_addresses_are_the_symbols_the_listing_prints() {
    let l = listing();
    for sym in SYMBOLS {
        let labels = l.labels.get(&sym.addr).unwrap_or_else(|| {
            panic!(
                "{} holds ${:04X}, where the listing prints `{}` — that label is the whole reason \
                 this constant may use the word",
                sym.name, sym.addr, sym.label
            )
        });
        assert!(
            labels.iter().any(|seen| seen == sym.label),
            "{} claims ${:04X} is `{}`, but the listing labels it {:?}",
            sym.name,
            sym.addr,
            sym.label,
            labels
        );
        let mut ours = words(sym.name);
        let mut theirs = words(sym.label);
        ours.sort_unstable();
        ours.dedup();
        theirs.sort_unstable();
        theirs.dedup();
        assert_eq!(
            ours, theirs,
            "{} must be `{}` word for word — this is the ROM's name, not a role we invented",
            sym.name, sym.label
        );
    }
}

/// The merge point is worth a symbol because the machine reaches it from **three** places. ★The
/// listing must still print exactly those three, each annotated with the same word, and the fused
/// layer must model exactly one of them (the other two are ordinary branches it already runs).
#[test]
fn the_merge_point_is_entered_from_exactly_the_three_sites_the_listing_prints() {
    let l = listing();
    let fused = fused_uses();
    let mut edges: Vec<(u16, String)> = l
        .mentions
        .get(&UPDATE_BOMBS_NO_OVFL)
        .map(|rows| {
            rows.iter()
                .filter(|(_, line)| matches!(line.mnemonic.as_str(), "BCC" | "BCS" | "JMP"))
                .map(|(from, line)| (*from, line.mnemonic.clone()))
                .collect()
        })
        .unwrap_or_default();
    edges.sort_unstable();
    let mut want: Vec<(u16, String)> = MERGE_EDGES
        .iter()
        .map(|(from, mnem)| (*from, (*mnem).to_string()))
        .collect();
    want.sort_unstable();
    assert_eq!(
        edges, want,
        "the listing's branch/jump edges into ${:04X} moved — expected the three the fused layer's \
         overflow branches mirror",
        UPDATE_BOMBS_NO_OVFL
    );
    for (from, _) in MERGE_EDGES {
        let line = l.at(from, "UPDATE_BOMBS_NO_OVFL");
        assert!(
            line.note.contains("UpdateBombs_NoOvfl"),
            "the edge at ${:04X} should be annotated with the merge point's symbol: {:?}",
            from,
            line.note
        );
    }
    assert_eq!(
        fused
            .matches("jmp_abs(c, bus, UPDATE_BOMBS_NO_OVFL);")
            .count(),
        1,
        "the fused layer models only the unconditional overflow jump into the merge point, once"
    );
}

/// One label-less return point: the ruler of 【P232a】 — a three-byte `JSR` whose address is
/// `call_site + 3`, a callee named by a section header, and the landing byte being what the pass
/// needed next — plus the **absence** of a label.
fn pin_return_point(
    name: &str,
    addr: u16,
    call_site: u16,
    callee: u16,
    callee_word: &str,
    landing: (&str, &str),
) {
    let l = listing();
    let text = listing_text();
    let call = l.at(call_site, name);
    assert_eq!(
        call.bytes.first(),
        Some(&0x20),
        "${:04X} must be a JSR (opcode $20) for a return point to exist there: {:?}",
        call_site,
        call.bytes
    );
    assert_eq!(
        call.bytes.len(),
        3,
        "${:04X} must be three bytes for its return to be ${:04X}: {:?}",
        call_site,
        addr,
        call.bytes
    );
    assert_eq!(
        call_site + 3,
        addr,
        "{name} must be the byte right after the JSR at ${call_site:04X}"
    );
    assert!(
        call.is("JSR", &format!("${callee:04X}")),
        "${:04X} should call ${:04X} ({}), got `{} {}`",
        call_site,
        callee,
        callee_word,
        call.mnemonic,
        call.operand
    );
    assert!(
        text.contains(&format!("── ${:04X}  {}  [", callee, callee_word)),
        "the return point is defined by a call into a routine the listing names, so the section \
         header `── ${callee:04X}  {callee_word}  [bomb] ──` must exist"
    );
    let land = l.at(addr, name);
    assert!(
        land.is(landing.0, landing.1),
        "${:04X} should be `{} {}`, got `{} {}` — if the machine lands somewhere else, this name \
         points at a different pass than the one the doc claims",
        addr,
        landing.0,
        landing.1,
        land.mnemonic,
        land.operand
    );
    assert!(
        !l.labels.contains_key(&addr),
        "the listing now labels ${:04X} with {:?} — this constant's name is ours and claims only \
         which call returns here, so promote the name to the listing's word instead of leaving the \
         two apart",
        addr,
        l.labels.get(&addr)
    );
    let fused = fused_uses();
    assert_eq!(
        fused.matches(&format!("run_to(c, bus, {name});")).count(),
        1,
        "the fused pass should stop at {name} once"
    );
    assert_eq!(
        fused.matches(&format!("if c.pc != {name} {{")).count(),
        1,
        "the fused pass should also *check* {name} once — stopping and checking are two uses of \
         the same byte"
    );
}

/// `$6A12` — the **draw** pass's return from `draw_bomb`, landing on the active-bomb counter. ★It is
/// a different return point from 【P236a】's `$69F7`, which belongs to the erase pass; the two names
/// are what keeps them apart.
#[test]
fn the_draw_return_is_the_drawer_call_inside_the_draw_pass() {
    pin_return_point(
        "UPDATE_BOMBS_DRAW_RETURN",
        UPDATE_BOMBS_DRAW_RETURN,
        DRAW_CALL,
        DRAW_BOMB,
        "draw_bomb",
        ("INC", "$6CD7"),
    );
}

/// `$6A77` — the return from `add_bomb_shrapnel`, landing on the byte that arms the gun-destroy
/// timer: the burst is handed out **before** the gun starts dying.
#[test]
fn the_shrapnel_return_lands_on_the_gun_destroy_timer() {
    pin_return_point(
        "UPDATE_BOMBS_SHRAPNEL_RETURN",
        UPDATE_BOMBS_SHRAPNEL_RETURN,
        SHRAPNEL_CALL,
        ADD_BOMB_SHRAPNEL,
        "add_bomb_shrapnel",
        ("LDA", "#$FF"),
    );
}

/// ★【P236a】's anti-idle guard, re-armed: this window is full of the disassembler's labels, so the
/// two "no label" assertions above are facts about two addresses, not about a reader that stopped
/// collecting labels.
#[test]
fn the_window_still_prints_the_labels_this_batch_did_not_use() {
    let l = listing();
    let mine: Vec<&str> = SYMBOLS.iter().map(|s| s.label).collect();
    let neighbours = [
        "UpdateBombs_ToLeft",
        "UpdateBombs_HitGun",
        "UpdateBombs_Next",
        "UpdateBombs_Return",
        "DrawBomb_NoColl1",
        "DrawBomb_NoColl2",
        "DrawBomb_Loop_6AE2",
    ];
    let kept = l
        .labels
        .iter()
        .filter(|(addr, _)| **addr >= DRAW_CALL && **addr <= 0x6B1C)
        .filter(|(_, labels)| {
            labels
                .iter()
                .any(|label| label.starts_with("UpdateBombs_") || label.starts_with("DrawBomb_"))
        })
        .count();
    assert!(
        kept >= neighbours.len() + mine.len(),
        "expected the listing to keep printing at least {} UpdateBombs_*/DrawBomb_* labels inside \
         the draw-and-collide window, found {kept} — if the reader dropped labels, every \
         \"no label\" claim in this module passes for the wrong reason",
        neighbours.len() + mine.len()
    );
    for label in neighbours {
        let found = l.labels.values().flatten().any(|seen| seen == label);
        assert!(
            found,
            "the listing no longer prints `{label}`, which the doc above the constants cites as a \
             neighbour — re-read the window before trusting a label-less name"
        );
    }
}

/// ★The collision digit is a **tag**, not a call: the fused layer runs its own `check_bomb_coll`
/// and hands it which ROM entry the machine would have entered. Pin every use of each name, and pin
/// that the family leaves no bare four-digit `$6Axx` behind. ★【P238a】 re-based the counts here
/// (COLL1 2→3, COLL2 1→2): the page-edge fix-up used to `JSR` into these entries through two
/// operand bytes, which this ruler could not see as the entry's name, and now spells the same call
/// as the constant. The tag story is unchanged — each entry is still handed to `check_bomb_coll`
/// exactly once.
#[test]
fn the_collision_entries_are_used_as_tags_not_as_calls() {
    let fused = fused_uses();
    for (name, sites, uses_note) in [
        (
            "DRAW_BOMB_CHECK_COLL1",
            3,
            "once as the tag handed to check_bomb_coll, once as the branch on that tag, and once \
             as the JSR into the entry from the page-edge fix-up on the first row",
        ),
        (
            "DRAW_BOMB_CHECK_COLL2",
            2,
            "once as the tag handed to check_bomb_coll and once as the JSR into the entry from the \
             fix-up on the second row",
        ),
        ("DRAW_BOMB_CHECK_COMM", 1, "as the entry the fix-up jumps to"),
    ] {
        assert_eq!(
            fused.matches(name).count(),
            sites,
            "the fused layer should use {name} exactly {sites} time(s): {uses_note}"
        );
    }
    assert_eq!(
        fused
            .matches("check_bomb_coll(c, bus, DRAW_BOMB_CHECK_COLL1)")
            .count(),
        1,
        "row one of the bitmap should hand the drawer's first collision entry as its tag"
    );
    assert_eq!(
        fused
            .matches("check_bomb_coll(c, bus, DRAW_BOMB_CHECK_COLL2)")
            .count(),
        1,
        "row two of the bitmap should hand the drawer's second collision entry as its tag"
    );
    assert_eq!(
        fused.matches("if entry == DRAW_BOMB_CHECK_COLL1 {").count(),
        1,
        "the branch that picks which image row the contact came from should read the tag once"
    );
    assert_eq!(
        fused
            .matches("jmp_abs(c, bus, DRAW_BOMB_CHECK_COMM);")
            .count(),
        1,
        "both entries fall into one shared tail; the fused layer models that once"
    );
    let text = fused_layer();
    let mut bare: Vec<String> = Vec::new();
    let mut at = 0;
    while let Some(off) = text[at..].find("0x6A") {
        let from = at + off;
        let tail: String = text[from + 4..].chars().take(2).collect();
        if tail.chars().all(|ch| ch.is_ascii_hexdigit()) && tail.len() == 2 {
            bare.push(format!("0x6A{}", tail.to_uppercase()));
        }
        at = from + 2;
    }
    assert!(
        bare.is_empty(),
        "the $6Axx family should be fully named now, but these bare digits are left: {bare:?}",
    );
}

/// ★Which ROM line enters each collision entry, and the symbol repeated in that line's own
/// annotation — the two check entries are each entered by one `JSR` from the drawing loop, and the
/// shared tail only by the `JMP` at the end of the first one. ★Without this the tag could name an
/// address the ROM never enters, and the fused layer would still be green.
#[test]
fn the_rom_enters_each_collision_entry_from_exactly_one_site() {
    let l = listing();
    for (callee, call_site, label) in [
        (DRAW_BOMB_CHECK_COLL1, COLL1_CALL, "DrawBomb_CheckColl1"),
        (DRAW_BOMB_CHECK_COLL2, COLL2_CALL, "DrawBomb_CheckColl2"),
    ] {
        let mut callers: Vec<u16> = l
            .mentions
            .get(&callee)
            .map(|rows| {
                rows.iter()
                    .filter(|(_, line)| line.mnemonic == "JSR")
                    .map(|(from, _)| *from)
                    .collect()
            })
            .unwrap_or_default();
        callers.sort_unstable();
        assert_eq!(
            callers,
            [call_site],
            "the listing's JSRs into ${callee:04X} moved — expected exactly ${call_site:04X}"
        );
        let line = l.at(call_site, label);
        assert!(
            line.is("JSR", &format!("${callee:04X}")),
            "${:04X} should be the JSR into ${:04X}, got `{} {}`",
            call_site,
            callee,
            line.mnemonic,
            line.operand
        );
        assert!(
            line.note.contains(label),
            "the call at ${:04X} should be annotated with the entry it enters (`{label}`): {:?}",
            call_site,
            line.note
        );
    }
    let jump = l.at(COMM_JUMP, "DrawBomb_CheckComm");
    assert!(
        jump.is("JMP", &format!("${DRAW_BOMB_CHECK_COMM:04X}")),
        "${:04X} should be the JMP into the shared tail, got `{} {}` — the fused layer models that \
         jump, so if the ROM no longer takes this route the tag branch is describing a different \
         machine",
        COMM_JUMP,
        jump.mnemonic,
        jump.operand
    );
    assert!(
        jump.note.contains("DrawBomb_CheckComm"),
        "the JMP at ${:04X} should be annotated with the tail's symbol: {:?}",
        COMM_JUMP,
        jump.note
    );
}

/// Each registry line must cite the ROM sites it claims — the call for a return point, the edge for
/// the merge point, the caller for each collision entry — because the address is how the next
/// reader finds the listing line again.
#[test]
fn each_registry_row_documents_the_rom_sites_it_lists() {
    let reg = registry();
    let cases: [(&str, &[&str]); 6] = [
        (
            "UPDATE_BOMBS_DRAW_RETURN",
            &["$6A0F", "draw_bomb", "INC $6CD7"],
        ),
        (
            "UPDATE_BOMBS_NO_OVFL",
            &["$6A3A", "UpdateBombs_NoOvfl", "$6B55"],
        ),
        (
            "UPDATE_BOMBS_SHRAPNEL_RETURN",
            &["$6A74", "add_bomb_shrapnel", "$42E8"],
        ),
        (
            "DRAW_BOMB_CHECK_COLL1",
            &["$6AAC", "DrawBomb_CheckColl1", "$6BCE"],
        ),
        (
            "DRAW_BOMB_CHECK_COLL2",
            &["$6ABC", "DrawBomb_CheckColl2", "$6BCF"],
        ),
        (
            "DRAW_BOMB_CHECK_COMM",
            &["$6ACC", "DrawBomb_CheckComm", "$0081"],
        ),
    ];
    for (name, cites) in cases {
        let doc = doc_of(&reg, name).to_lowercase();
        for cite in cites {
            assert!(
                doc.contains(&cite.to_lowercase()),
                "{name}: the registry doc must cite `{cite}` — it is how the next reader finds the \
                 ROM line this name came from"
            );
        }
    }
}
