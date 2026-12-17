//! 【P228a】witnesses for the para loop's pass heads and call return points.
//!
//! 【P228a】gave the fifteen bare addresses of the para record loop names
//! ([`crate::ram_map`]). A name that only the fused layer's own prose vouches for is
//! decoration, so this module checks each one against machine-derived truth, from the two
//! sources that carry it:
//!
//! * **The machine's own bytes** for [`crate::ram_map::PARA_ROW_TABLE`]. The erased-code
//!   ranges in [`crate::data::CODE_RANGES`] stop *below* `$4D4A`, so the table is loaded as
//!   data and `peek` reads the ROM's values — the strongest form of witness, and the reason
//!   the table's address is worth more than a comment.
//! * **The tracked disassembly** (`sabotage_js/docs/DISASSEMBLY.md`, the workshop's
//!   disassembler output for the real ROM image) for addresses inside code. Reading code
//!   bytes off [`crate::SemanticMachine`] would prove nothing here: the semantic backend
//!   deliberately fills its code ranges with `$FF` (see [`crate::data`]) because the fused
//!   layer re-implements those routines instead of loading them. The disassembly is the
//!   tracked artifact that *does* carry those bytes, and it also carries the ROM's own
//!   symbol names, which is what makes "this name is not decoration" checkable.
//!
//! What each witness claims: a `*_RETURN` name is the instruction **after** a `JSR` to the
//! callee its documentation names; a pass head holds the bytes its name claims; and the
//! labels the ROM itself puts on those addresses line up with the vocabulary in the name.
//! Not proven here: that the fused layer executes the same routine (that is what the
//! frame-boundary goldens and `domain_para_landing_tests` pin) — these witnesses only tie
//! the names to addresses.

use crate::ram_map::{
    PARA_COLLATERAL_SCORE_RETURN, PARA_DRAW_BODY_RETURN, PARA_DRAW_CHUTE_RETURN, PARA_DRAW_PASS,
    PARA_ERASE_BODY_RETURN, PARA_ERASE_CHUTE_RETURN, PARA_ERASE_PASS, PARA_EXPLOSION_ARM,
    PARA_EXPLOSION_RECORD_RETURN, PARA_EXPLOSION_SCORE_RETURN, PARA_NEXT_RECORD,
    PARA_ROW_STORE_JOIN, PARA_ROW_TABLE, PARA_SPRAY_RETURN, PARA_Y, SOUND_EFFECT,
};
use crate::SemanticMachine;
use std::collections::HashMap;
use std::path::Path;

/// The five routines the para loop calls. Kept here rather than in [`crate::ram_map`]
/// because production code reaches them only through the return points above: a
/// `pub(crate) const` that only `#[cfg(test)]` code reads would fail the production build's
/// dead-code check.
const JSR_DELAY_168: u16 = 0x4bc3;
const JSR_BODY_SPRITE: u16 = 0x4bcb;
const JSR_CHUTE_SPRITE: u16 = 0x4be0;
const JSR_EXPLODE_PARA: u16 = 0x4d36;
const JSR_INCREASE_SCORE: u16 = 0x5bb8;

/// One line of `DISASSEMBLY.md`: the bytes it lists, the instruction they spell, and the
/// label (if any) written directly above the address.
#[derive(Debug, Clone)]
struct Line {
    bytes: Vec<u8>,
    mnemonic: String,
    operand: String,
    /// The `; ...` annotation the disassembler wrote for this line (callee or branch symbol).
    note: String,
    label: Option<String>,
}

fn parse_hex_pair(token: &str) -> Option<u8> {
    if token.len() != 2 {
        return None;
    }
    let mut value = 0u8;
    for byte in token.bytes() {
        let digit = (byte as char).to_digit(16)?;
        value = value * 16 + digit as u8;
    }
    Some(value)
}

/// Load the tracked disassembly into an address map.
///
/// The file is tracked (`git ls-files` lists it), so a missing file is a broken checkout,
/// not a reason to skip: the witnesses below are worth a red gate when they cannot run.
fn disassembly() -> HashMap<u16, Line> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/sabotage_js/docs/DISASSEMBLY.md");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{} is tracked in git and must read: {e}", path.display()));
    let mut out: HashMap<u16, Line> = HashMap::new();
    let mut pending_label: Option<String> = None;
    for raw in text.lines() {
        let trimmed = raw.trim_end();
        if trimmed.len() > 1
            && trimmed.ends_with(':')
            && !trimmed.contains(' ')
            && (trimmed.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_'))
        {
            pending_label = Some(trimmed[..trimmed.len() - 1].to_string());
            continue;
        }
        let mut fields = trimmed.split_whitespace();
        let Some(head) = fields.next() else {
            pending_label = None;
            continue;
        };
        let Some(hex) = head.strip_prefix('$') else {
            pending_label = None;
            continue;
        };
        let Ok(addr) = u16::from_str_radix(hex, 16) else {
            pending_label = None;
            continue;
        };
        let mut bytes: Vec<u8> = Vec::new();
        let mut mnemonic = String::new();
        let mut operand_parts: Vec<String> = Vec::new();
        let mut rest = false;
        let mut note = String::new();
        let mut in_note = false;
        for token in fields {
            if in_note || token.starts_with(';') {
                // The annotation is whitespace-split like everything else: `; 调用 draw_para_no_chute`
                // arrives as `;` then `调用` then the symbol, so it has to be collected, not taken.
                in_note = true;
                if let Some(tail) = token.strip_prefix(';') {
                    note.push_str(tail.trim_start());
                } else {
                    if !note.is_empty() {
                        note.push(' ');
                    }
                    note.push_str(token);
                }
                continue;
            }
            if !rest {
                if let Some(byte) = parse_hex_pair(token) {
                    bytes.push(byte);
                    continue;
                }
                rest = true;
                mnemonic = token.to_string();
                continue;
            }
            operand_parts.push(token.to_string());
        }
        out.insert(
            addr,
            Line {
                bytes,
                mnemonic,
                operand: operand_parts.join(","),
                note,
                label: pending_label.take(),
            },
        );
    }
    out
}

fn line(lines: &HashMap<u16, Line>, addr: u16) -> Line {
    lines
        .get(&addr)
        .unwrap_or_else(|| panic!("DISASSEMBLY.md has no line for ${addr:04X}"))
        .clone()
}

fn lo(addr: u16) -> u8 {
    (addr & 0xff) as u8
}

fn hi(addr: u16) -> u8 {
    (addr >> 8) as u8
}

/// The row table the domain keeps is byte-for-byte what the machine holds at `$4D4A`.
///
/// This is the machine side of the naming: `$4D4A` is **data** to the backend (the erased
/// code range `(0x4ABE, 0x4D4A)` stops below it), so these bytes come from the ROM image the
/// data table was built from, and the domain's `PARA_STOP_ROW` is checked against them
/// rather than the other way round.
#[test]
fn the_row_table_name_holds_the_machines_own_bytes() {
    assert!(
        crate::data::CODE_RANGES
            .iter()
            .all(|&(start, end)| !(start..end).contains(&PARA_ROW_TABLE)),
        "$4D4A sits inside an erased code range, so peek would read $FF and prove nothing"
    );
    let m = SemanticMachine::new();
    for (index, expected) in sabotage_domain::PARA_STOP_ROW.iter().enumerate() {
        let at = PARA_ROW_TABLE + index as u16;
        assert_eq!(
            m.peek(at),
            *expected,
            "$4D4A+{index}: the machine holds {:#04X}, sabotage_domain::PARA_STOP_ROW[{index}] says {expected:#04X}",
            m.peek(at)
        );
    }
    // The ROM's own name for the address, from the same tracked artifact as the bytes.
    assert_eq!(
        line(&disassembly(), PARA_ROW_TABLE).label.as_deref(),
        Some("para_stop_row"),
        "$4D4A is no longer the symbol the disassembly names para_stop_row"
    );
}

/// Every `*_RETURN` name is the instruction after a `JSR` to the callee its documentation
/// names — three bytes earlier the ROM holds `20 lo hi`, and the address itself is an
/// instruction boundary.
#[test]
fn every_named_return_point_follows_the_jsr_it_claims() {
    let lines = disassembly();
    let cases: [(&str, u16, u16, &str); 11] = [
        (
            "PARA_SPRAY_RETURN",
            PARA_SPRAY_RETURN,
            JSR_BODY_SPRITE,
            "draw_para_no_chute",
        ),
        (
            "PARA_COLLATERAL_SCORE_RETURN",
            PARA_COLLATERAL_SCORE_RETURN,
            JSR_INCREASE_SCORE,
            "increase_score",
        ),
        (
            "PARA_EXPLOSION_RECORD_RETURN",
            PARA_EXPLOSION_RECORD_RETURN,
            JSR_EXPLODE_PARA,
            "explode_para",
        ),
        (
            "PARA_EXPLOSION_SCORE_RETURN",
            PARA_EXPLOSION_SCORE_RETURN,
            JSR_INCREASE_SCORE,
            "increase_score",
        ),
        (
            "PARA_ERASE_BODY_RETURN",
            PARA_ERASE_BODY_RETURN,
            JSR_BODY_SPRITE,
            "draw_para_no_chute",
        ),
        (
            "PARA_ERASE_CHUTE_RETURN",
            PARA_ERASE_CHUTE_RETURN,
            JSR_CHUTE_SPRITE,
            "L_4BE0",
        ),
        ("PARA_DRAW_PASS", PARA_DRAW_PASS, JSR_DELAY_168, "delay_168"),
        (
            "PARA_DRAW_BODY_RETURN",
            PARA_DRAW_BODY_RETURN,
            JSR_BODY_SPRITE,
            "draw_para_no_chute",
        ),
        (
            "PARA_DRAW_CHUTE_RETURN",
            PARA_DRAW_CHUTE_RETURN,
            JSR_CHUTE_SPRITE,
            "L_4BE0",
        ),
        (
            "PARA_NEXT_RECORD",
            PARA_NEXT_RECORD,
            JSR_DELAY_168,
            "delay_168",
        ),
        // $4B4E is the return point of $4B4B JSR $4D36 as well as the head of the
        // no-collateral arm, which is why the arm's name and this row are the same address.
        (
            "PARA_EXPLOSION_ARM",
            PARA_EXPLOSION_ARM,
            JSR_EXPLODE_PARA,
            "explode_para",
        ),
    ];
    for (name, ret, callee, symbol) in cases {
        let call = line(&lines, ret - 3);
        assert_eq!(
            call.mnemonic, "JSR",
            "{name}: three bytes below ${ret:04X} the ROM holds `{}`, not JSR — the name              claims a return point but the address is not one",
            call.mnemonic
        );
        assert_eq!(
            call.bytes,
            vec![0x20, lo(callee), hi(callee)],
            "{name}: the call before ${ret:04X} is {:02X} {:02X} {:02X}, not `20 {:02X} {:02X}`              into ${callee:04X}",
            call.bytes[0],
            call.bytes[1],
            call.bytes[2],
            lo(callee),
            hi(callee)
        );
        assert_eq!(
            call.operand,
            format!("${callee:04X}"),
            "{name}: the JSR before it names {}",
            call.operand
        );
        assert!(
            lines.contains_key(&ret),
            "{name}: ${ret:04X} is not an instruction boundary in the disassembly"
        );
        assert!(
            call.note.contains(symbol),
            "{name}: the disassembly calls the routine at ${callee:04X} something else \
             ({}) — the callee this name documents is not the one the ROM calls",
            call.note
        );
    }
}

/// The five addresses the names call a **pass head** or a **join** hold the bytes the
/// documentation claims, and the ROM's own labels say the same thing in its vocabulary.
#[test]
fn the_pass_heads_hold_the_bytes_and_labels_their_names_claim() {
    let lines = disassembly();
    // $4B01 UpdateParas_Comm: the store that both motion arms merge into, and its operand
    // is the record's live row — the same byte PARA_Y names.
    let join = line(&lines, PARA_ROW_STORE_JOIN);
    assert_eq!(
        join.bytes,
        vec![0x9d, lo(PARA_Y), hi(PARA_Y)],
        "$4B01 no longer stores into PARA_Y (${PARA_Y:04X})"
    );
    assert_eq!(join.mnemonic, "STA");
    assert_eq!(join.label.as_deref(), Some("UpdateParas_Comm"));

    // $4B7A UpdateParas_EraseOld: LDA #$01 / STA $7E — the erase mode byte.
    let erase = line(&lines, PARA_ERASE_PASS);
    assert_eq!(erase.bytes, vec![0xa9, 0x01]);
    assert_eq!(erase.mnemonic, "LDA");
    assert_eq!(erase.operand, "#$01");
    assert_eq!(erase.label.as_deref(), Some("UpdateParas_EraseOld"));
    assert_eq!(
        line(&lines, PARA_ERASE_PASS + 2).bytes,
        vec![0x85, 0x7e],
        "$4B7C no longer stores the mode byte into $7E"
    );

    // $4B97 UpdateParas_Cont: LDA #$00 / STA $7E — the draw mode byte, and the pass head
    // that $4B94's delay call returns to.
    let draw = line(&lines, PARA_DRAW_PASS);
    assert_eq!(draw.bytes, vec![0xa9, 0x00]);
    assert_eq!(draw.mnemonic, "LDA");
    assert_eq!(draw.operand, "#$00");
    assert_eq!(draw.label.as_deref(), Some("UpdateParas_Cont"));
    assert_eq!(
        line(&lines, PARA_DRAW_PASS + 2).bytes,
        vec![0x85, 0x7e],
        "$4B99 no longer stores the mode byte into $7E"
    );

    // $4B4E UpdateParas_NoCollateral: the arm opens by arming sound effect 7.
    let arm = line(&lines, PARA_EXPLOSION_ARM);
    assert_eq!(arm.bytes, vec![0xa9, 0x07]);
    assert_eq!(arm.label.as_deref(), Some("UpdateParas_NoCollateral"));
    assert_eq!(
        line(&lines, PARA_EXPLOSION_ARM + 2).bytes,
        vec![0x8d, lo(SOUND_EFFECT), hi(SOUND_EFFECT)],
        "$4B50 no longer stores into SOUND_EFFECT (${SOUND_EFFECT:04X})"
    );

    // $4BB4 UpdateParas_Next: LDA $78, the loop cursor.
    let next = line(&lines, PARA_NEXT_RECORD);
    assert_eq!(next.bytes, vec![0xa5, 0x78]);
    assert_eq!(next.mnemonic, "LDA");
    assert_eq!(next.label.as_deref(), Some("UpdateParas_Next"));
}

/// A guard for the guard: the parser has to see the lines the witnesses rely on, so a
/// reformat of the disassembly cannot quietly turn these witnesses into no-ops.
#[test]
fn the_parser_actually_reads_the_para_loop() {
    let lines = disassembly();
    for addr in [0x4abeu16, 0x4b01, 0x4b7a, 0x4bb4, 0x4d4a] {
        assert!(lines.contains_key(&addr), "${addr:04X} did not parse");
    }
    assert_eq!(
        line(&lines, 0x4abe).bytes,
        vec![0xa2, 0x00],
        "the para loop's entry sanity line moved"
    );
    assert_eq!(line(&lines, 0x4abe).mnemonic, "LDX");
    assert_eq!(
        line(&lines, 0x4ac2).label.as_deref(),
        Some("UpdateParas_ParaLoop"),
        "$4AC2 is where the disassembly puts the loop-head label"
    );
    assert_eq!(line(&lines, 0x4d4a).bytes.len(), 8);
    assert_eq!(line(&lines, 0x4d52).bytes.len(), 8);
}
