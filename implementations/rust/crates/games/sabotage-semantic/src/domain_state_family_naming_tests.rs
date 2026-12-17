//! 【P231a】witnesses for the `$42xx` game-state family and for the four fan-out return
//! points inside `do_updates`.
//!
//! 【P231a】gave 27 bare addresses in [`crate::semantic_routines`] names
//! ([`crate::ram_map`]), and folded 18 duplicate spellings of the same bytes out of
//! [`crate::domain_export`] into that one registry. A name the fused layer's own prose
//! vouches for is decoration, so every row here is checked against the tracked disassembly
//! (`sabotage_js/docs/DISASSEMBLY.md`, the workshop's output for the real ROM image):
//!
//! * where the ROM carries a symbol, the witness requires that symbol **at the address our
//!   constant holds** — a wrong digit in the registry lands on a different symbol and goes
//!   red here;
//! * where the ROM carries **none**, the witness says so out loud and ties the name we chose
//!   to the machine fact that justifies it — which call the counter gates, with what value it
//!   is rearmed;
//! * a `*_RETURN` name must sit exactly three bytes after a `JSR` to the callee its
//!   documentation names (three = the width of `JSR absolute`).
//!
//! Why the disassembly rather than [`crate::SemanticMachine`]: the semantic backend fills its
//! code ranges with `$FF` (see [`crate::data`]) because the fused layer re-implements those
//! routines, so code bytes read off the machine would prove nothing. These are all addresses
//! inside code, or data bytes whose *meaning* lives in the code around them.
//!
//! ★【P232a】: this file also hosts the listing reader, published `pub(crate)` so that
//! [`crate::domain_frame_stage_naming_tests`] — which witnesses the `$41xx` frame-stage family
//! the same way — can share it. Two parsers of the same listing would drift apart (【P229a】's
//! rule about keeping one copy of a reading), so there is one.
//!
//! Not proven here: that the fused layer executes the same routine the listing shows — that
//! is what the frame-boundary goldens pin. These witnesses tie names to addresses, no more.

use crate::ram_map::{
    CP_CHECK_COUNTER, DROP_EVENT_COUNTER, FLIER_CREATE_COUNTER, GUN_DESTROY_TIMER,
    HELI_MODE_COUNTER, HELI_MODE_WRAP_COUNT, HIGH_SCORE_HI, HIGH_SCORE_LO, OLD_GUN_ANGLE,
    PADDLE_PREV_BASE, SET_TO_ONE, UPDATES_BUTTON_RETURN, UPDATES_FLIERS_RETURN,
    UPDATES_SHRAPNEL_RETURN, UPDATES_SOUND_RETURN,
};
use std::collections::HashMap;
use std::path::Path;

/// One instruction line of `DISASSEMBLY.md`.
#[derive(Debug, Clone)]
pub(crate) struct Line {
    /// The machine code the line lists, in order.
    pub(crate) bytes: Vec<u8>,
    pub(crate) mnemonic: String,
    pub(crate) operand: String,
    /// The `; ...` annotation the disassembler wrote (callee symbol, branch symbol, or the
    /// `[symbol $addr]` expansion of an operand).
    pub(crate) note: String,
    /// A data row (`.byte ...`), which is not an instruction.
    pub(crate) data: bool,
}

impl Line {
    /// Does this line's annotation carry the ROM symbol `symbol` expanded for `addr`?
    /// The disassembler writes operands as `[high_score $42E6]` and indexed ones as
    /// `[paddle0_prev $42DC+X]`, so the needle stops before the `+`.
    pub(crate) fn expands(&self, symbol: &str, addr: u16) -> bool {
        self.note.contains(&format!("[{symbol} ${addr:04X}"))
    }

    pub(crate) fn is(&self, mnemonic: &str, operand: &str) -> bool {
        self.mnemonic == mnemonic && self.operand == operand
    }
}

/// The tracked listing, indexed by address.
pub(crate) struct Listing {
    pub(crate) rows: HashMap<u16, Line>,
    /// Every instruction line that names this address in its operand, excluding the line
    /// *at* that address.
    pub(crate) mentions: HashMap<u16, Vec<(u16, Line)>>,
    /// ★【P232a】: the labels the listing prints **above** an instruction line, keyed by the
    /// address of that line — `LateEntry_SkipMost:` above `$4151` lands here. The ROM's own
    /// name for a stage is the strongest evidence a stage name can have, so the reader keeps
    /// them rather than throwing away every line without an address.
    pub(crate) labels: HashMap<u16, Vec<String>>,
}

impl Listing {
    /// The line at `addr`, cloned. `asked_by` names the witness so a missing line says who
    /// is missing it.
    pub(crate) fn at(&self, addr: u16, asked_by: &str) -> Line {
        self.rows
            .get(&addr)
            .unwrap_or_else(|| panic!("{asked_by}: the listing has no line at ${addr:04X}"))
            .clone()
    }
}

fn hex_pair(token: &str) -> Option<u8> {
    if token.len() != 2 {
        return None;
    }
    let mut value = 0u8;
    for byte in token.bytes() {
        value = value * 16 + u8::try_from((byte as char).to_digit(16)?).ok()?;
    }
    Some(value)
}

/// Load the tracked disassembly. A missing file is a broken checkout, not a reason to skip.
pub(crate) fn listing() -> Listing {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/sabotage_js/docs/DISASSEMBLY.md");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{} is tracked in git and must read: {e}", path.display()));
    let mut rows: HashMap<u16, Line> = HashMap::new();
    let mut labels: HashMap<u16, Vec<String>> = HashMap::new();
    let mut pending: Vec<String> = Vec::new();
    for raw in text.lines() {
        // A label line is a bare identifier followed by a colon and nothing else; it belongs
        // to the next instruction line the reader finds.
        let bare = raw.trim();
        if bare.ends_with(':') && !bare.contains(' ') && !bare.contains('$') {
            pending.push(bare.trim_end_matches(':').to_string());
            continue;
        }
        let mut fields = raw.split_whitespace();
        let Some(head) = fields.next() else { continue };
        let Some(hex) = head.strip_prefix('$') else {
            continue;
        };
        let Ok(addr) = u16::from_str_radix(hex, 16) else {
            continue;
        };
        let mut bytes: Vec<u8> = Vec::new();
        let mut mnemonic = String::new();
        let mut operand: Vec<String> = Vec::new();
        let mut note = String::new();
        let mut data = false;
        let mut in_note = false;
        for token in fields {
            if in_note || token.starts_with(';') {
                in_note = true;
                if let Some(tail) = token.strip_prefix(';') {
                    if note.is_empty() {
                        note = tail.trim_start().to_string();
                    } else {
                        note.push(' ');
                        note.push_str(tail.trim_start());
                    }
                } else {
                    if !note.is_empty() {
                        note.push(' ');
                    }
                    note.push_str(token);
                }
                continue;
            }
            if token.starts_with('.') {
                data = true;
                continue;
            }
            if mnemonic.is_empty() {
                if let Some(pair) = hex_pair(token) {
                    bytes.push(pair);
                    continue;
                }
                mnemonic = token.to_string();
                continue;
            }
            operand.push(token.to_string());
        }
        rows.insert(
            addr,
            Line {
                bytes,
                mnemonic,
                operand: operand.join(" "),
                note,
                data,
            },
        );
        if !pending.is_empty() {
            labels.insert(addr, std::mem::take(&mut pending));
        }
    }
    // Second pass: which instruction lines name which addresses in their operand.
    let mut mentions: HashMap<u16, Vec<(u16, Line)>> = HashMap::new();
    for (addr, line) in &rows {
        if line.data || line.operand.is_empty() {
            continue;
        }
        for token in line.operand.split_whitespace() {
            // `$42DC,X` names an address too, so the address is the leading hex run and the
            // index suffix is dropped; `#$0A` is a literal, not a mention.
            let Some(hex) = token.strip_prefix('$') else {
                continue;
            };
            let run: String = hex.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            let Ok(target) = u16::from_str_radix(&run, 16) else {
                continue;
            };
            if target != *addr {
                mentions
                    .entry(target)
                    .or_default()
                    .push((*addr, line.clone()));
            }
        }
    }
    Listing {
        rows,
        mentions,
        labels,
    }
}

/// Every `$42xx` byte 【P231a】 named that the ROM itself puts a symbol on, paired with it.
/// The two whose names differ from the symbol by more than case (`cp_check_ctr` →
/// `CP_CHECK_COUNTER`, `heli_mode_ctr` → `HELI_MODE_COUNTER`) are the ROM's own `_ctr`
/// shorthand written out; the pairing, not the spelling, is what the witness checks.
const ROM_SYMBOLS: [(&str, u16, &str); 8] = [
    ("SET_TO_ONE", SET_TO_ONE, "set_to_one"),
    ("CP_CHECK_COUNTER", CP_CHECK_COUNTER, "cp_check_ctr"),
    ("DROP_EVENT_COUNTER", DROP_EVENT_COUNTER, "drop_event_ctr"),
    ("HELI_MODE_COUNTER", HELI_MODE_COUNTER, "heli_mode_ctr"),
    ("HIGH_SCORE_LO", HIGH_SCORE_LO, "high_score"),
    ("GUN_DESTROY_TIMER", GUN_DESTROY_TIMER, "gun_destroy_timer"),
    ("OLD_GUN_ANGLE", OLD_GUN_ANGLE, "old_gun_angle"),
    ("PADDLE_PREV_BASE", PADDLE_PREV_BASE, "paddle0_prev"),
];

#[test]
fn rom_symbols_sit_where_the_registry_says() {
    let l = listing();
    for (name, addr, symbol) in ROM_SYMBOLS {
        let mentions = l
            .mentions
            .get(&addr)
            .unwrap_or_else(|| panic!("{name} (${addr:04X}) is never named by an instruction"));
        let expanded: Vec<String> = mentions
            .iter()
            .filter(|(_, line)| line.expands(symbol, addr))
            .map(|(at, _)| format!("${at:04X}"))
            .collect();
        assert!(
            !expanded.is_empty(),
            "{name} holds {addr:#06X}, but no instruction naming ${addr:04X} expands it as \
             [{symbol} ${addr:04X}] — the registry digit and the ROM symbol have parted: {:?}",
            mentions
                .iter()
                .map(|(at, line)| format!("${at:04X} {} {}", line.mnemonic, line.note))
                .collect::<Vec<_>>()
        );
        // ★The other half: the symbol must not follow a *different* address around, which is
        // what makes this a digit check and not a grep for the word.
        let strays: Vec<String> = mentions
            .iter()
            .filter(|(_, line)| {
                line.note.contains(&format!("[{symbol} $")) && !line.expands(symbol, addr)
            })
            .map(|(at, line)| format!("${at:04X} {}", line.note))
            .collect();
        assert!(
            strays.is_empty(),
            "{name} (${addr:04X}) shares its ROM symbol with another address: {strays:?}"
        );
    }
}

/// A bracket group in an annotation is either a raw address (`[$42D7]`) or the ROM's own
/// symbol expanded for that address (`[drop_event_ctr $42D6]`). These three bytes only ever
/// appear in the first form, which is the honest statement that the names in this batch are
/// ours, not the ROM's.
fn bracket_symbols(note: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = note;
    while let Some(open) = rest.find('[') {
        let tail = &rest[open + 1..];
        let Some(close) = tail.find(']') else { break };
        let first = tail[..close].split_whitespace().next().unwrap_or("");
        if !first.is_empty() && !first.starts_with('$') {
            out.push(first.to_string());
        }
        rest = &tail[close + 1..];
    }
    out
}

#[test]
fn the_three_names_we_chose_are_not_the_roms() {
    let l = listing();
    for (name, addr) in [
        ("HIGH_SCORE_HI", HIGH_SCORE_HI),
        ("FLIER_CREATE_COUNTER", FLIER_CREATE_COUNTER),
        ("HELI_MODE_WRAP_COUNT", HELI_MODE_WRAP_COUNT),
    ] {
        let mentions = l
            .mentions
            .get(&addr)
            .unwrap_or_else(|| panic!("{name} (${addr:04X}) is never named by an instruction"));
        for (at, line) in mentions {
            assert!(
                bracket_symbols(&line.note).is_empty(),
                "{name} was named for a byte the ROM leaves unlabelled, but the annotation at \
                 ${at:04X} carries a symbol: {:?}",
                line.note
            );
        }
    }
    // ★Why a reader could have thought otherwise: the data listing lays each of these pairs
    // out as one two-byte row, so the *layout* looks like one word per counter. It is the
    // code — two reload values, one shared increment — that makes them two bytes of state,
    // and that is the reading these three names carry.
    for pair in [0x42d6u16, 0x42e2] {
        let row = l
            .rows
            .get(&pair)
            .unwrap_or_else(|| panic!("the listing has no data row at ${pair:04X}"));
        assert!(
            row.data && row.bytes.len() == 2 && !l.rows.contains_key(&(pair + 1)),
            "${pair:04X} should be a two-byte data row whose twin has no row of its own: {row:?}"
        );
    }
}

#[test]
fn the_unlabelled_counters_gate_the_calls_their_names_claim() {
    let l = listing();
    let at = |addr: u16| -> Line {
        l.rows
            .get(&addr)
            .unwrap_or_else(|| panic!("the listing has no line at ${addr:04X}"))
            .clone()
    };

    // FLIER_CREATE_COUNTER ($42D7): drained every frame, rearmed with $0A, and the frame it
    // reaches zero calls try_create_flier.
    assert!(
        at(0x415F).is("DEC", &format!("${FLIER_CREATE_COUNTER:04X}")),
        "$415F should be the frame body draining FLIER_CREATE_COUNTER: {:?}",
        at(0x415F)
    );
    assert!(
        at(0x4164).is("LDA", "#$0A"),
        "$4164 rearms it: {:?}",
        at(0x4164)
    );
    assert!(
        at(0x4166).is("STA", &format!("${FLIER_CREATE_COUNTER:04X}")),
        "$4166 should store the reload into FLIER_CREATE_COUNTER: {:?}",
        at(0x4166)
    );
    assert!(
        at(0x4169).is("JSR", "$619A") && at(0x4169).note.contains("try_create_flier"),
        "$4169 should be the gated try_create_flier: {:?}",
        at(0x4169)
    );

    // DROP_EVENT_COUNTER ($42D6): the same shape with a **different** reload ($15) and two
    // gated calls — which is why the neighbour bytes are two counters, not one word.
    assert!(
        at(0x4141).is("DEC", &format!("${DROP_EVENT_COUNTER:04X}")),
        "$4141 should be the frame body draining DROP_EVENT_COUNTER: {:?}",
        at(0x4141)
    );
    assert!(
        at(0x4146).is("LDA", "#$15"),
        "$4146 rearms it: {:?}",
        at(0x4146)
    );
    assert!(
        at(0x414B).note.contains("try_drop_para") && at(0x414E).note.contains("try_drop_bomb"),
        "$414B/$414E should be the two gated drop calls: {:?} / {:?}",
        at(0x414B),
        at(0x414E)
    );
    assert_ne!(
        0x0A, 0x15,
        "the reload values are the evidence that ${DROP_EVENT_COUNTER:04X} and \
         ${FLIER_CREATE_COUNTER:04X} are independent bytes"
    );

    // HELI_MODE_WRAP_COUNT ($42E3): only the heli-mode rollover reaches it, and $03 is the
    // value that advances the wave.
    assert!(
        at(0x40F0).is("INC", &format!("${HELI_MODE_COUNTER:04X}")),
        "$40F0 should be the per-frame HELI_MODE_COUNTER increment: {:?}",
        at(0x40F0)
    );
    assert!(
        at(0x40F5).is("INC", &format!("${HELI_MODE_WRAP_COUNT:04X}")),
        "$40F5 should be the wrap path incrementing HELI_MODE_WRAP_COUNT: {:?}",
        at(0x40F5)
    );
    assert!(
        at(0x40FB).is("CMP", "#$03"),
        "$40FB compares it: {:?}",
        at(0x40FB)
    );
    assert!(
        at(0x4101).is("STA", &format!("${HELI_MODE_WRAP_COUNT:04X}")),
        "$4101 should clear HELI_MODE_WRAP_COUNT on the third wrap: {:?}",
        at(0x4101)
    );

    // HIGH_SCORE_HI ($42E7): written and compared beside `high_score`, and compared **first**
    // — the frame body decides on the hundreds byte before it looks at the units byte.
    assert!(
        at(0x400B).is("STA", &format!("${HIGH_SCORE_HI:04X}")),
        "$400B should store the high score's hundreds byte: {:?}",
        at(0x400B)
    );
    assert!(
        at(0x4011).is("CMP", &format!("${HIGH_SCORE_HI:04X}")),
        "$4011 should compare the hundreds byte first: {:?}",
        at(0x4011)
    );
}

#[test]
fn set_to_one_has_the_one_writer_its_name_implies() {
    let l = listing();
    let mentions = l
        .mentions
        .get(&SET_TO_ONE)
        .expect("SET_TO_ONE is named by the frame body");
    let mut codes: Vec<String> = mentions
        .iter()
        .map(|(at, line)| format!("${at:04X} {} {}", line.mnemonic, line.operand))
        .collect();
    codes.sort();
    assert_eq!(
        codes,
        ["$1D78 INC $4263", "$412A LDA $4263"],
        "SET_TO_ONE (${SET_TO_ONE:#06X}) should have exactly one writer — the tail of the \
         boot-time FillHoles copy loop — and one reader, the frame body's update gate"
    );
    // The data row is where the ROM symbol itself lives, which is why the name reads like an
    // assignment: the byte is laid down as $00 and FillHoles leaves it at 1.
    let row = l.rows.get(&SET_TO_ONE).expect("a data row at SET_TO_ONE");
    assert!(row.data && row.note.contains("set_to_one"), "{row:?}");
    assert_eq!(row.bytes, vec![0x00, 0xBB, 0x42], "{row:?}");
}

/// The four fan-out stages of `do_updates`: each name must be the instruction **after** a
/// three-byte `JSR` to the callee its documentation names.
#[test]
fn the_four_update_returns_follow_a_jsr_to_the_callee_named() {
    let l = listing();
    for (name, ret, callee, symbol) in [
        (
            "UPDATES_FLIERS_RETURN",
            UPDATES_FLIERS_RETURN,
            0x628A,
            "update_fliers",
        ),
        (
            "UPDATES_BUTTON_RETURN",
            UPDATES_BUTTON_RETURN,
            0x423F,
            "check_button",
        ),
        (
            "UPDATES_SOUND_RETURN",
            UPDATES_SOUND_RETURN,
            0x6C5C,
            "make_sounds",
        ),
        (
            "UPDATES_SHRAPNEL_RETURN",
            UPDATES_SHRAPNEL_RETURN,
            0x52EE,
            "update_shrapnel",
        ),
    ] {
        let jsr_at = ret - 3;
        let line = l.rows.get(&jsr_at).unwrap_or_else(|| {
            panic!(
                "{name}: the listing has no line at ${jsr:04X}",
                jsr = jsr_at
            )
        });
        assert_eq!(
            (line.mnemonic.as_str(), line.bytes.first().copied()),
            ("JSR", Some(0x20)),
            "{name}: ${jsr:04X} should be a JSR (opcode $20)",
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
            "{name} says the frame body calls ${callee:04X} ({symbol}), but ${jsr:04X} calls \
             ${target:04X}",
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
fn the_machine_projection_and_the_registry_agree_on_the_high_score_pair() {
    // The literal lives in the machine's own BCD projection (it is what `peek`/`poke` of the
    // high score walks); the registry only borrows it for the routine layer. If the two ever
    // spelled the pair separately, a restart could print a score the emulation never kept.
    assert_eq!(HIGH_SCORE_LO, crate::HIGH_LO);
    assert_eq!(HIGH_SCORE_HI, crate::HIGH_HI);
    assert_eq!(HIGH_SCORE_HI, HIGH_SCORE_LO + 1);
}

/// A name nobody uses is decoration: the sites this batch renamed have to be visible in the
/// fused layer **as names**. The expected counts are per name on purpose — a global sum would
/// let one name lose a use while another gained one.
///
/// The last column is the uses that predate 【P231a】: [`GUN_DESTROY_TIMER`] was named by
/// 【P187a】, which named the byte and left nine of its sites behind; this batch added the
/// tenth — the store in `init_game`'s clear list.
#[test]
fn the_fused_layer_actually_uses_these_names() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    let text = std::fs::read_to_string(&path).expect("the fused layer reads");
    let rows: [(&str, usize, usize); 15] = [
        ("SET_TO_ONE", 1, 0),
        ("CP_CHECK_COUNTER", 1, 0),
        ("DROP_EVENT_COUNTER", 2, 0),
        ("FLIER_CREATE_COUNTER", 2, 0),
        ("HELI_MODE_COUNTER", 1, 0),
        ("HELI_MODE_WRAP_COUNT", 3, 0),
        ("HIGH_SCORE_LO", 4, 0),
        ("HIGH_SCORE_HI", 4, 0),
        ("OLD_GUN_ANGLE", 2, 0),
        ("PADDLE_PREV_BASE", 2, 0),
        ("UPDATES_FLIERS_RETURN", 1, 0),
        ("UPDATES_BUTTON_RETURN", 1, 0),
        ("UPDATES_SOUND_RETURN", 1, 0),
        ("UPDATES_SHRAPNEL_RETURN", 1, 0),
        ("GUN_DESTROY_TIMER", 1, 9),
    ];
    let mut renamed = 0;
    for (name, sites, pre) in rows {
        // One hit is the `use` list; the rest are uses in routine bodies.
        assert_eq!(
            text.matches(name).count(),
            1 + sites + pre,
            "{name} should appear once in the import list and {sites}+{pre} times in routine \
             bodies"
        );
        renamed += sites;
    }
    assert_eq!(renamed, 27, "【P231a】renamed 27 sites, not {renamed}");

    let mut left: Vec<String> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        let mut at = 0;
        while let Some(found) = lower[at..].find("0x42") {
            let start = at + found;
            let tail = &line[start + 4..];
            let digits: String = tail.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            if digits.len() == 2 {
                let whole = &line[start..start + 6];
                let jump = line.contains("=> ") || line.contains("c.pc =");
                if !jump {
                    left.push(format!("{}:{n} {whole}", path.display()));
                }
            }
            at = start + 6;
        }
    }
    assert!(
        left.is_empty(),
        "a $42xx digit is left in the fused layer where the ledger's rule wants a name: {left:?}"
    );
}
