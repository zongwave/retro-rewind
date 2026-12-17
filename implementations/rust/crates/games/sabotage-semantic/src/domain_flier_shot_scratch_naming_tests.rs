//! 【P235a】witnesses for the `test_flier_shot` **scratch five** (`$6923`–`$6927`) and the
//! two call returns that close that routine (`$6912`, `$6921`). [`crate::ram_map`] now carries
//! seven names for **12** sites that used to be digits.
//!
//! These are the first rows in the registry whose name is **the ROM's own symbol**. The tracked
//! listing prints each scratch byte as a data row —
//!
//! ```text
//! $6923  00                       .byte $00 ; TestFlierShot_flier_c_pixel
//! ```
//!
//! — and repeats that symbol in the annotation of every instruction that touches it
//! (`[TestFlierShot_flier_c_pixel $6923]`). That is a stronger claim than the frame-stage rows
//! get, so the witnesses ask for it: the constant's words and the symbol's words must be the
//! **same set**, and every ROM line the row lists must still carry that expansion. A digit
//! moved one byte lands on the next scratch byte — whose symbol differs by one word — and goes
//! red twice (wrong symbol, wrong access shape).
//!
//! The two returns are the opposite kind of name: the listing prints **no** label at `$6912` or
//! `$6921`, so those two claim only which call returns there. They are held to the
//! 【P232a】 ruler — a three-byte `JSR` whose opcode byte is `$20`, whose operand bytes equal
//! the bytes baked into the fused layer's call, and whose callee is a routine the listing's own
//! section header names.
//!
//! Not proven here: that a shell ever hits a flier in a real frame (the page diffs and the
//! kill goldens pin that), nor that the scratch bytes are *only* used by this routine — the ROM
//! parks them in its own code tail, and this batch reads who stores and loads them, not who
//! else might.

use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    TEST_FLIER_SHOT_C_IDX, TEST_FLIER_SHOT_C_OFF, TEST_FLIER_SHOT_C_PIXEL, TEST_FLIER_SHOT_C_X_HI,
    TEST_FLIER_SHOT_C_Y, TEST_FLIER_SHOT_SCORE_RETURN, TEST_FLIER_SHOT_SHRAPNEL_RETURN,
};
use std::path::Path;

/// One scratch byte: the constant, its address, the symbol the listing prints on the data row,
/// the ROM lines that store/load it, and the call shapes the fused layer uses for the same.
struct Scratch {
    name: &'static str,
    addr: u16,
    symbol: &'static str,
    sites: &'static [(u16, &'static str)],
    needles: &'static [&'static str],
}

const SCRATCH: [Scratch; 5] = [
    Scratch {
        name: "TEST_FLIER_SHOT_C_PIXEL",
        addr: TEST_FLIER_SHOT_C_PIXEL,
        symbol: "TestFlierShot_flier_c_pixel",
        sites: &[(0x688A, "STA"), (0x68DF, "AND")],
        needles: &[
            "sta_abs(c, bus, TEST_FLIER_SHOT_C_PIXEL)",
            "and_abs(c, bus, TEST_FLIER_SHOT_C_PIXEL)",
        ],
    },
    Scratch {
        name: "TEST_FLIER_SHOT_C_X_HI",
        addr: TEST_FLIER_SHOT_C_X_HI,
        symbol: "TestFlierShot_flier_c_x_hi",
        sites: &[(0x688D, "STX"), (0x68A3, "LDA")],
        needles: &[
            "stx_abs(c, bus, TEST_FLIER_SHOT_C_X_HI)",
            "lda_abs(c, bus, TEST_FLIER_SHOT_C_X_HI)",
        ],
    },
    Scratch {
        name: "TEST_FLIER_SHOT_C_Y",
        addr: TEST_FLIER_SHOT_C_Y,
        symbol: "TestFlierShot_flier_c_y",
        sites: &[(0x6890, "STY"), (0x68AF, "LDA")],
        needles: &[
            "sty_abs(c, bus, TEST_FLIER_SHOT_C_Y)",
            "lda_abs(c, bus, TEST_FLIER_SHOT_C_Y)",
        ],
    },
    Scratch {
        name: "TEST_FLIER_SHOT_C_IDX",
        addr: TEST_FLIER_SHOT_C_IDX,
        symbol: "TestFlierShot_flier_c_idx",
        sites: &[(0x6895, "STX"), (0x68EC, "LDA")],
        needles: &[
            "stx_abs(c, bus, TEST_FLIER_SHOT_C_IDX)",
            "lda_abs(c, bus, TEST_FLIER_SHOT_C_IDX)",
        ],
    },
    Scratch {
        name: "TEST_FLIER_SHOT_C_OFF",
        addr: TEST_FLIER_SHOT_C_OFF,
        symbol: "TestFlierShot_flier_c_off",
        sites: &[(0x68BF, "STA"), (0x68DA, "LDY")],
        needles: &[
            "sta_abs(c, bus, TEST_FLIER_SHOT_C_OFF)",
            "ldy_abs(c, bus, TEST_FLIER_SHOT_C_OFF)",
        ],
    },
];

/// A JSR return point inside the routine: our name, the return address, the ROM line with the
/// `JSR`, and the callee the listing's section header names. ★【P238a】 changed `needle` from the
/// two operand bytes of that `JSR` to the **named** call: the callee now has a constant, so the
/// string the fused layer must contain spells it — the assertion below still asks the same
/// question (this call returns here, into this named point), only the callee half is a word.
/// `callee_const` carries the name into the byte check, which now resolves the constant in the
/// registry instead of reading the bytes out of the needle.
struct ReturnPoint {
    name: &'static str,
    addr: u16,
    call_site: u16,
    callee: &'static str,
    callee_addr: u16,
    callee_const: &'static str,
    needle: &'static str,
}

const RETURNS: [ReturnPoint; 2] = [
    ReturnPoint {
        name: "TEST_FLIER_SHOT_SHRAPNEL_RETURN",
        addr: TEST_FLIER_SHOT_SHRAPNEL_RETURN,
        call_site: 0x690F,
        callee: "add_shrapnel",
        callee_addr: 0x510E,
        callee_const: "ADD_SHRAPNEL_ENTRY",
        needle: "jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, TEST_FLIER_SHOT_SHRAPNEL_RETURN)",
    },
    ReturnPoint {
        name: "TEST_FLIER_SHOT_SCORE_RETURN",
        addr: TEST_FLIER_SHOT_SCORE_RETURN,
        call_site: 0x691E,
        callee: "increase_score",
        callee_addr: 0x5BB8,
        callee_const: "INCREASE_SCORE_ENTRY",
        needle: "jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, TEST_FLIER_SHOT_SCORE_RETURN)",
    },
];

/// The routine the block belongs to, as the listing's routine table prints it.
const ROUTINE: (u16, u16, &str) = (0x688A, 0x6923, "test_flier_shot");

fn fused_layer() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    std::fs::read_to_string(&path).expect("the fused layer reads")
}

/// The fused layer without its `ram_map` import block, so a name count counts uses.
fn fused_uses() -> String {
    let text = fused_layer();
    let start = text
        .find("use crate::ram_map::{")
        .expect("the fused layer imports its registry");
    let end = text[start..]
        .find("};")
        .map(|off| start + off + 2)
        .expect("the import block closes");
    let mut out = String::new();
    out.push_str(&text[..start]);
    out.push_str(&text[end..]);
    out
}

fn registry() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ram_map.rs");
    std::fs::read_to_string(&path).expect("the registry reads")
}

/// The listing as raw text, for the claims the address-indexed reader drops: the routine
/// table's range row and the `── $510E  add_shrapnel  [shrapnel] ──` section headers.
fn listing_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/sabotage_js/docs/DISASSEMBLY.md");
    std::fs::read_to_string(&path).expect("the tracked listing reads")
}

/// The `///` lines above a constant, flattened to one line so a phrase split across doc lines
/// still matches.
fn doc_of(text: &str, name: &str) -> String {
    let needle = format!("pub(crate) const {name}: u16 = ", name = name);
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

/// The value a registry constant resolves to, read out of `ram_map.rs` as text. ★Used by the byte
/// checks that used to grep the operand bytes inside a spelled-out call: once the call names the
/// callee, the bytes have to be compared through the constant instead.
fn const_addr(text: &str, name: &str) -> u16 {
    let needle = format!("pub(crate) const {name}: u16 = ", name = name);
    let at = text
        .find(&needle)
        .unwrap_or_else(|| panic!("the registry has no {name}"));
    let rest = &text[at + needle.len()..];
    let end = rest
        .find(';')
        .unwrap_or_else(|| panic!("{name} has no value"));
    let literal = rest[..end].trim();
    let digits = literal
        .strip_prefix("0x")
        .unwrap_or_else(|| panic!("{name} is not written as a 0x literal: {literal}"));
    u16::from_str_radix(digits, 16).unwrap_or_else(|_| panic!("{name} is not a u16 hex: {literal}"))
}

/// Split a name into words at `_`, punctuation, and each lower→upper camel boundary, then
/// lowercase. Used to compare `TEST_FLIER_SHOT_C_PIXEL` with `TestFlierShot_flier_c_pixel`.
pub(crate) fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut previous_was_lower = false;
    for ch in name.chars() {
        if !ch.is_ascii_alphanumeric() {
            if !current.is_empty() {
                out.push(current.to_lowercase());
                current.clear();
            }
            previous_was_lower = false;
            continue;
        }
        if ch.is_ascii_uppercase() && previous_was_lower && !current.is_empty() {
            out.push(current.to_lowercase());
            current.clear();
        }
        previous_was_lower = ch.is_ascii_lowercase();
        current.push(ch);
    }
    if !current.is_empty() {
        out.push(current.to_lowercase());
    }
    out
}

/// ★The name is the ROM's symbol, word for word. The symbol comes from the **data row** the
/// listing prints at that address — the byte itself, not a nearby comment — and every ROM line
/// that touches the byte must expand the same symbol for the same address.
#[test]
fn the_five_scratch_names_are_the_roms_own_symbols() {
    let l = listing();
    for row in SCRATCH.iter() {
        let data = l.at(row.addr, row.name);
        assert!(
            data.data,
            "{}: ${addr:04X} should be a data row (the scratch byte), but the listing shows a \
             real instruction there: {mn}",
            row.name,
            addr = row.addr,
            mn = data.mnemonic
        );
        assert_eq!(
            data.note,
            row.symbol,
            "{}: the scratch byte at ${addr:04X} is not that symbol any more",
            row.name,
            addr = row.addr
        );
        // The name and the symbol must agree word for word. The symbol repeats the routine
        // stem (`TestFlierShot_` then `_flier_...`), so compare sets rather than sequences.
        let mut from_symbol = words(row.symbol);
        let mut from_name = words(row.name);
        from_symbol.sort();
        from_symbol.dedup();
        from_name.sort();
        from_name.dedup();
        assert_eq!(
            from_name, from_symbol,
            "{}: the constant's words are not the ROM symbol's words ({})",
            row.name, row.symbol
        );
        for (site, mnemonic) in row.sites {
            let line = l.at(*site, row.name);
            assert_eq!(
                line.mnemonic,
                *mnemonic,
                "{}: ${site:04X} should store/load this byte with {mnemonic}",
                row.name,
                site = site
            );
            assert!(
                line.expands(row.symbol, row.addr),
                "{}: the listing line at ${site:04X} no longer expands [{symbol} ${addr:04X}]: {note}",
                row.name,
                site = site,
                symbol = row.symbol,
                addr = row.addr,
                note = line.note
            );
        }
    }
}

/// ★Where the five sit is evidence too: the scratch block is five consecutive bytes starting on
/// the byte where the routine's own range ends, so the ROM parks them in the tail of its own
/// code. Sorted wrong, or one byte off, this goes red before the symbol witnesses even matter.
#[test]
fn the_scratch_block_is_five_consecutive_bytes_after_the_routine() {
    let text = listing_text();
    let (start, end, routine) = ROUTINE;
    let row = format!(
        "| `${start:04X}` | `${end:04X}` | flier | `{routine}`",
        start = start,
        end = end,
        routine = routine
    );
    assert!(
        text.contains(&row),
        "the routine table should still print `{routine}` as `${start:04X}`–`${end:04X}`; \
         the scratch block is named against that range",
        start = start,
        end = end,
        routine = routine
    );
    assert_eq!(
        TEST_FLIER_SHOT_C_PIXEL,
        end,
        "the scratch block is supposed to start exactly where {routine} ends",
        routine = routine
    );
    let mut addrs: Vec<u16> = SCRATCH.iter().map(|r| r.addr).collect();
    addrs.sort_unstable();
    for (index, addr) in addrs.iter().enumerate() {
        assert_eq!(
            *addr,
            TEST_FLIER_SHOT_C_PIXEL + index as u16,
            "the five scratch bytes are consecutive (${PIX:04X} upward); ${addr:04X} is out of \
             place at index {index}",
            PIX = TEST_FLIER_SHOT_C_PIXEL,
            addr = addr
        );
    }
}

/// Each use is pinned to a call shape — save with `STX` stays `stx_abs`, the mask test stays
/// `and_abs`, the record walk's reload stays `lda_abs` even though it lives in another function.
#[test]
fn the_fused_layer_saves_and_reads_in_the_shapes_the_rom_uses() {
    let uses = fused_uses();
    let mut total = 0usize;
    for row in SCRATCH.iter() {
        total += row.needles.len();
        for needle in row.needles {
            let hits = uses.matches(needle).count();
            assert_eq!(
                hits, 1,
                "{}: expected exactly one `{needle}`, found {hits}",
                row.name
            );
        }
        let bare = uses.matches(row.name).count();
        assert_eq!(
            bare,
            row.needles.len(),
            "{}: the name appears {bare} times but the row claims {} uses",
            row.name,
            row.needles.len()
        );
    }
    for point in RETURNS.iter() {
        total += 1;
        assert_eq!(
            uses.matches(point.needle).count(),
            1,
            "{}: the fused layer should call through this constant — ★【P238a】 names the callee, \
             so the needle spells it as a name instead of as the two bytes the listing shows",
            point.name
        );
    }
    assert_eq!(
        total, 12,
        "this batch replaced twelve digits (ten scratch accesses + two JSR returns); the tables \
         now claim {total}"
    );
}

/// ★The two returns on the 【P232a】 ruler: a three-byte `JSR`, opcode `$20`, the callee named by the
/// listing's own section header, a fused call that names that callee, the named constant resolving
/// to the operand bytes the listing shows, and the return exactly three bytes past the call.
#[test]
fn the_two_returns_are_three_byte_jsr_targets_of_named_routines() {
    let l = listing();
    let text = listing_text();
    let uses = fused_uses();
    let reg = registry();
    for point in RETURNS.iter() {
        let call = l.at(point.call_site, point.name);
        assert_eq!(
            call.mnemonic,
            "JSR",
            "{}: ${site:04X} is not a JSR, so nothing returns to ${addr:04X}",
            point.name,
            site = point.call_site,
            addr = point.addr
        );
        assert_eq!(
            call.bytes.len(),
            3,
            "{}: a JSR is three bytes; a wider instruction there moves the return point",
            point.name
        );
        assert_eq!(call.bytes[0], 0x20, "{}: opcode should be $20", point.name);
        assert_eq!(
            call.note,
            format!("调用 {callee}", callee = point.callee),
            "{}: the callee at ${site:04X} is not {callee} any more: {note}",
            point.name,
            site = point.call_site,
            callee = point.callee,
            note = call.note
        );
        assert_eq!(
            point.addr,
            point.call_site + 3,
            "{}: the return point of a three-byte JSR is the address + 3",
            point.name
        );
        // The bytes inside the fused call must be the callee the listing points at. ★【P238a】
        // spelled that callee as a constant, so its two operand bytes are no longer text inside the
        // needle: the needle names the constant, and the constant has to resolve to those bytes.
        let lo = format!("0x{lo:02X}", lo = call.bytes[1]);
        let hi = format!("0x{hi:02X}", hi = call.bytes[2]);
        assert!(
            point.needle.contains(point.callee_const),
            "{}: the fused call should name its callee {callee_const}, not spell it out again: \
             {needle}",
            point.name,
            callee_const = point.callee_const,
            needle = point.needle
        );
        assert_eq!(
            const_addr(&reg, point.callee_const),
            (call.bytes[2] as u16) * 256 + call.bytes[1] as u16,
            "{}: {callee_const} no longer resolves to the operand bytes {lo}/{hi} the listing \
             shows at ${site:04X}",
            point.name,
            callee_const = point.callee_const,
            lo = lo,
            hi = hi,
            site = point.call_site
        );
        assert_eq!(
            (call.bytes[2] as u16) * 256 + call.bytes[1] as u16,
            point.callee_addr,
            "{}: the operand of the JSR is not ${callee_addr:04X}",
            point.name,
            callee_addr = point.callee_addr
        );
        let header = format!(
            "── ${callee_addr:04X}  {callee}  [",
            callee_addr = point.callee_addr,
            callee = point.callee
        );
        assert!(
            text.contains(&header),
            "the listing should still open {callee} with a section header (`{header}…`), which \
             is where this return point learns the callee's name",
            callee = point.callee,
            header = header
        );
        assert!(
            uses.contains(point.needle),
            "{}: the fused layer should return to this constant",
            point.name
        );
    }
}

/// A guard against the witnesses reading an empty table: the listing must still print five data
/// rows in this window carrying a `TestFlierShot_` symbol.
#[test]
fn the_listing_still_prints_this_many_scratch_symbols() {
    let l = listing();
    let found: Vec<u16> = SCRATCH
        .iter()
        .filter(|row| {
            l.rows
                .get(&row.addr)
                .is_some_and(|line| line.data && line.note.starts_with("TestFlierShot_"))
        })
        .map(|row| row.addr)
        .collect();
    assert_eq!(
        found.len(),
        SCRATCH.len(),
        "only {n} of the five scratch rows still parse as TestFlierShot_* data rows",
        n = found.len()
    );
}

/// Provenance travels with the name: each constant's own doc has to cite the ROM lines the row
/// claims — the stores and loads for a scratch byte, the `JSR` for a return point.
#[test]
fn each_registry_row_documents_the_rom_sites_it_lists() {
    let reg = registry();
    for row in SCRATCH.iter() {
        let doc = doc_of(&reg, row.name);
        assert!(
            doc.contains(&format!("${addr:04X}", addr = row.addr)),
            "{}: the doc should name the byte itself",
            row.name
        );
        assert!(
            doc.contains(row.symbol),
            "{}: the doc should quote the ROM symbol verbatim",
            row.name
        );
        for (site, _) in row.sites {
            assert!(
                doc.contains(&format!("${site:04X}", site = site)),
                "{}: the doc should cite ${site:04X}, the ROM line that touches this byte",
                row.name,
                site = site
            );
        }
    }
    for point in RETURNS.iter() {
        let doc = doc_of(&reg, point.name);
        assert!(
            doc.contains(&format!("${site:04X}", site = point.call_site)),
            "{}: the doc should cite the JSR at ${site:04X}",
            point.name,
            site = point.call_site
        );
        assert!(
            doc.contains(point.callee),
            "{}: the doc should name the callee {callee}, since that is the only thing this name \
             claims",
            point.name,
            callee = point.callee
        );
    }
}
