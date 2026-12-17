//! 【P232a】witnesses for the `$41xx` **frame-stage** family: the sixteen addresses the
//! per-frame game update (`late_entry`, `$40DD..$4206`) hands to [`crate::semantic_routines`]
//! as a call's return point or a jump target.
//!
//! 【P232a】replaced **17** bare `$41xx` digits in [`crate::semantic_routines`] with the sixteen
//! `LATE_*` rows of [`crate::ram_map`], so the frame body now reads as the order the world is
//! updated in instead of as sixteen numbers. A name the fused layer's own prose vouches for is
//! decoration, so each row is checked against the tracked listing
//! (`sabotage_js/docs/DISASSEMBLY.md`), with the reader borrowed from
//! [`crate::domain_state_family_naming_tests`] so the parser exists once:
//!
//! * a return point must sit **three bytes after** a `JSR` (opcode `$20`, three bytes wide)
//!   whose annotation names the callee the constant's documentation names — a wrong digit
//!   lands on someone else's return point and goes red here;
//! * a stage the ROM labels must carry **that label** on the line above its address, and a
//!   stage the ROM leaves unlabelled must carry **no** label there, which is what lets the doc
//!   say "this name is ours" out loud instead of implying it;
//! * the addresses must ascend in the order this file lists them, because the claim being made
//!   is that the names *read* as the frame's order.
//!
//! Why the listing rather than [`crate::SemanticMachine`]: the semantic backend fills its code
//! ranges with `$FF` (see [`crate::data`]), because the fused layer re-implements these
//! routines — code bytes read off that machine would prove nothing about `$4138`.
//!
//! Not proven here: that the fused layer runs the same routine the listing shows (that is what
//! the frame-boundary goldens pin), nor anything about which of these stages a given frame
//! actually reaches. These witnesses tie names to addresses, no more.

use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    LATE_CHECK_BUTTON_AGAIN_RETURN, LATE_CHECK_BUTTON_RETURN, LATE_CHECK_SABOTAGE_RETURN,
    LATE_DO_UPDATES_RETURN, LATE_DROP_PARA_RETURN, LATE_EXPLODE_GUN_RETURN,
    LATE_MAKE_SOUNDS_RETURN, LATE_NO_KEY_HIT, LATE_READ_KEYBOARD, LATE_READ_PADDLE_RETURN,
    LATE_SKIP_DRAW, LATE_SKIP_MOST, LATE_UPDATE_BOMBS_RETURN, LATE_UPDATE_GAME,
    LATE_UPDATE_PARAS_RETURN, LATE_UPDATE_SHELLS_RETURN,
};
use std::path::Path;

/// The frame body's fifteen call stages, in the order the frame runs them: `(name, return
/// point, callee address, callee symbol as the listing writes it)`.
pub(crate) const STAGES: [(&str, u16, u16, &str); 15] = [
    (
        "LATE_CHECK_SABOTAGE_RETURN",
        LATE_CHECK_SABOTAGE_RETURN,
        0x58F8,
        "check_sabotage",
    ),
    (
        "LATE_UPDATE_PARAS_RETURN",
        LATE_UPDATE_PARAS_RETURN,
        0x4ABE,
        "update_paras",
    ),
    (
        "LATE_CHECK_BUTTON_RETURN",
        LATE_CHECK_BUTTON_RETURN,
        0x423F,
        "check_button",
    ),
    (
        "LATE_MAKE_SOUNDS_RETURN",
        LATE_MAKE_SOUNDS_RETURN,
        0x6C5C,
        "make_sounds",
    ),
    (
        "LATE_UPDATE_SHELLS_RETURN",
        LATE_UPDATE_SHELLS_RETURN,
        0x5EAC,
        "update_shells",
    ),
    (
        "LATE_UPDATE_BOMBS_RETURN",
        LATE_UPDATE_BOMBS_RETURN,
        0x69D6,
        "update_bombs",
    ),
    (
        "LATE_DROP_PARA_RETURN",
        LATE_DROP_PARA_RETURN,
        0x441C,
        "try_drop_para",
    ),
    ("LATE_SKIP_MOST", LATE_SKIP_MOST, 0x6928, "try_drop_bomb"),
    (
        "LATE_DO_UPDATES_RETURN",
        LATE_DO_UPDATES_RETURN,
        0x427A,
        "do_updates",
    ),
    ("LATE_SKIP_DRAW", LATE_SKIP_DRAW, 0x4624, "redraw_gun"),
    (
        "LATE_CHECK_BUTTON_AGAIN_RETURN",
        LATE_CHECK_BUTTON_AGAIN_RETURN,
        0x423F,
        "check_button",
    ),
    (
        "LATE_READ_KEYBOARD",
        LATE_READ_KEYBOARD,
        0x619A,
        "try_create_flier",
    ),
    ("LATE_NO_KEY_HIT", LATE_NO_KEY_HIT, 0x5DEA, "fire_shell"),
    (
        "LATE_READ_PADDLE_RETURN",
        LATE_READ_PADDLE_RETURN,
        0x4212,
        "read_paddle",
    ),
    (
        "LATE_EXPLODE_GUN_RETURN",
        LATE_EXPLODE_GUN_RETURN,
        0x6C06,
        "explode_gun",
    ),
];

/// The five stages the ROM names itself. Four of them are also return points above, and
/// [`LATE_UPDATE_GAME`] is not — it is where the dispatcher lands, which is why it is the one
/// row here with no `JSR` behind it.
const ROM_LABELS: [(&str, u16, &str); 5] = [
    ("LATE_UPDATE_GAME", LATE_UPDATE_GAME, "LateEntry_UpdateGame"),
    ("LATE_SKIP_MOST", LATE_SKIP_MOST, "LateEntry_SkipMost"),
    ("LATE_SKIP_DRAW", LATE_SKIP_DRAW, "LateEntry_SkipDraw"),
    (
        "LATE_READ_KEYBOARD",
        LATE_READ_KEYBOARD,
        "LateEntry_ReadKeyboard",
    ),
    ("LATE_NO_KEY_HIT", LATE_NO_KEY_HIT, "LateEntry_NoKeyHit"),
];

#[test]
fn the_stage_names_read_in_the_order_the_frame_runs() {
    // The claim 【P232a】 makes is that the fan-out can be *read* off the names. That is only
    // true if this table — and the constants behind it — is in address order, which is the
    // order the straight-line body visits them in.
    assert!(
        LATE_UPDATE_GAME < STAGES[0].1,
        "the frame body enters at ${LATE_UPDATE_GAME:04X}, before its first call stage"
    );
    let mut previous = LATE_UPDATE_GAME;
    for (name, addr, ..) in STAGES {
        assert!(
            previous < addr,
            "{name} (${addr:04X}) is out of frame order after ${previous:04X}"
        );
        previous = addr;
    }
}

#[test]
fn every_stage_name_is_the_return_point_of_the_call_it_documents() {
    let l = listing();
    for (name, ret, callee, symbol) in STAGES {
        let jsr_at = ret - 3;
        let line = l.at(jsr_at, name);
        assert_eq!(
            (line.mnemonic.as_str(), line.bytes.first().copied()),
            ("JSR", Some(0x20)),
            "{name}: ${jsr:04X} should be the JSR that calls {symbol}: {line:?}",
            jsr = jsr_at
        );
        assert_eq!(
            line.bytes.len(),
            3,
            "{name}: JSR absolute is three bytes: {line:?}"
        );
        let target = u16::from_le_bytes([line.bytes[1], line.bytes[2]]);
        assert_eq!(
            target,
            callee,
            "{name} says the frame body calls ${callee:04X} ({symbol}) and returns at \
             ${ret:04X}, but ${jsr:04X} calls ${target:04X}",
            jsr = jsr_at
        );
        assert!(
            line.note.contains(symbol),
            "{name}: the annotation at ${jsr:04X} should name {symbol}: {:?}",
            line.note,
            jsr = jsr_at
        );
        assert_eq!(
            ret,
            jsr_at + 3,
            "{name} is not the return point of the JSR it documents"
        );
    }
}

#[test]
fn the_rom_labels_sit_on_the_stage_names_we_gave_them() {
    let l = listing();
    for (name, addr, label) in ROM_LABELS {
        let found = l.labels.get(&addr).unwrap_or_else(|| {
            panic!("{name}: expected the listing to print `{label}:` above ${addr:04X}")
        });
        assert!(
            found.iter().any(|seen| seen == label),
            "{name} holds ${addr:04X}, but the listing labels that address {found:?}, not {label}"
        );
    }
}

/// The other side of the honesty: eleven of the fifteen return points have **no** ROM label,
/// which is why their docs say the name is ours. If the ROM ever labels one of them, this goes
/// red and the name has to be reconsidered against the ROM's word rather than ours.
#[test]
fn the_eleven_unlabelled_stages_are_the_ones_our_docs_claim() {
    let l = listing();
    let labelled: Vec<u16> = ROM_LABELS.iter().map(|(_, addr, _)| *addr).collect();
    let mut unlabelled = 0;
    for (name, ret, ..) in STAGES {
        if labelled.contains(&ret) {
            assert!(
                l.labels.contains_key(&ret),
                "{name} (${ret:04X}) was listed as ROM-labelled, but the reader finds no label"
            );
            continue;
        }
        assert!(
            !l.labels.contains_key(&ret),
            "{name} (${ret:04X}) is documented as a name of ours, but the ROM labels it {:?}",
            l.labels.get(&ret)
        );
        unlabelled += 1;
    }
    assert_eq!(
        unlabelled, 11,
        "the split between labelled and unlabelled stages moved"
    );
}

/// ★A witness that reads nothing is worse than no witness (【P228a】's guard, 【P225a】's
/// "空转断言"): if the listing's label lines ever change shape, the reader would find no
/// labels at all and every label witness above would panic instead of being wrong. This test
/// fails **first** in that case, and says what happened.
#[test]
fn the_listing_reader_finds_the_labels_it_claims_to_read() {
    let l = listing();
    let in_frame_body: Vec<&String> = l
        .labels
        .iter()
        .filter(|(addr, _)| (LATE_UPDATE_GAME..=0x4206).contains(*addr))
        .flat_map(|(_, names)| names.iter())
        .filter(|name| name.starts_with("LateEntry_"))
        .collect();
    assert!(
        in_frame_body.len() >= 15,
        "only {} `LateEntry_*` labels parsed inside the frame body — the tracked listing \
         changed shape, so the label witnesses above are reading nothing",
        in_frame_body.len()
    );
}

/// A name nobody uses is decoration: the 17 sites this batch renamed have to be visible in the
/// fused layer **as names**. Counts are per name on purpose — a global sum would let one name
/// lose a use while another gained one. [`LATE_NO_KEY_HIT`] is the only one used twice, because
/// `$41A1` is both where the `JMP` that skips `fire_shell` lands and where `fire_shell` returns.
#[test]
fn the_fused_layer_actually_uses_these_names() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    let text = std::fs::read_to_string(&path).expect("the fused layer reads");
    let rows: [(&str, usize); 16] = [
        ("LATE_UPDATE_GAME", 1),
        ("LATE_CHECK_SABOTAGE_RETURN", 1),
        ("LATE_UPDATE_PARAS_RETURN", 1),
        ("LATE_CHECK_BUTTON_RETURN", 1),
        ("LATE_MAKE_SOUNDS_RETURN", 1),
        ("LATE_UPDATE_SHELLS_RETURN", 1),
        ("LATE_UPDATE_BOMBS_RETURN", 1),
        ("LATE_DROP_PARA_RETURN", 1),
        ("LATE_SKIP_MOST", 1),
        ("LATE_DO_UPDATES_RETURN", 1),
        ("LATE_SKIP_DRAW", 1),
        ("LATE_CHECK_BUTTON_AGAIN_RETURN", 1),
        ("LATE_READ_KEYBOARD", 1),
        ("LATE_NO_KEY_HIT", 2),
        ("LATE_READ_PADDLE_RETURN", 1),
        ("LATE_EXPLODE_GUN_RETURN", 1),
    ];
    let mut renamed = 0;
    for (name, sites) in rows {
        // One hit is the `use` list; the rest are uses in routine bodies.
        assert_eq!(
            text.matches(name).count(),
            1 + sites,
            "{name} should appear once in the import list and {sites} times in routine bodies"
        );
        renamed += sites;
    }
    assert_eq!(renamed, 17, "【P232a】renamed 17 sites, not {renamed}");

    // ★The ratchet this batch leaves behind: the `$41xx` family in the fused layer is now
    // **entirely** named, so unlike 【P231a】's `$42xx` rule (which still allows digits on a
    // dispatch key or a `c.pc =` line) this one allows none. A new bare `$41xx` here is a
    // stage that went unnamed, and [`crate::ram_map`] has a row for every one of them.
    let mut left: Vec<String> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        let mut at = 0;
        while let Some(found) = lower[at..].find("0x41") {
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
        "a $41xx digit is left in the fused layer, where every stage of the frame body now has \
         a name: {left:?}"
    );
}
