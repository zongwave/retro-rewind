//! 【P234a】witnesses for the `$C0xx` **machine soft switches** — the eight latches in the
//! I/O page that [`crate::semantic_routines`] touches, now named in [`crate::ram_map`]
//! instead of retyped at each of the **9** sites.
//!
//! This family is different from every RAM family named before it, and the witnesses are
//! shaped to match. A RAM address names a *place*; these name an *act* — every access to
//! [`crate::ram_map::SPKR_TOGGLE`] flips the speaker, every store to
//! [`crate::ram_map::KBDSTRB_CLEAR`] consumes the key. The witnesses therefore do not ask
//! @a name to agree with a variable in a data table; they ask it to agree with the
//! disassembler's own word for the latch, printed in brackets on the listing line.
//!
//! Three claims, one per test group:
//!
//! * **the word is the listing's.** Six of the eight names contain the bracket token the
//!   listing prints at each ROM site (`[SPKR 扬声器翻转]`, `[KBD 键盘数据]`,
//!   `[KBDSTRB 清键盘选通]`, `[TXTSET 文本模式]`, `[TXTPAGE1 文本页 1]`, `[PTRIG 触发桨]`). A
//!   digit moved to another latch changes the token and goes red; so does quietly renaming
//!   a constant to a hardware word the listing never printed.
//! * **the two the listing does not name stay unnamed.** `$421C LDA $C064,X` and
//!   `$4253 LDA $C061,X` carry **no** bracket annotation. Those two rows are named for
//!   their role inside `read_paddle` and `check_button` and nothing more, and this file
//!   pins the *absence* of the annotation. If the listing ever annotates them, the witness
//!   fails and the name gets upgraded deliberately — the alternative is a name that drifts
//!   away from the only document we read it from, or a manual label imported from outside
//!   this disk and laundered into evidence.
//! * **the access shape is the ROM's.** Indexed rows must be indexed in the fused layer
//!   (and the listing must load `X` from [`crate::ram_map::PADDLE_NUM`] first), a `BIT`
//!   must stay a test that discards its value, a store must stay a store.
//!
//! Not proven here: that the fused layer ever reaches each of these sites in a real frame,
//! nor that the listing's bracket word for a latch matches some external hardware manual —
//! six rows cite the listing, and the two unnamed rows cite nothing but the routine around
//! them.

use crate::domain_state_family_naming_tests::listing;
use crate::ram_map::{
    KBDSTRB_CLEAR, KBD_READ, PADDLE_BUTTON_READ_BASE, PADDLE_NUM, PADDLE_TIMER_READ_BASE,
    PTRIG_READ, SPKR_TOGGLE, TXTPAGE1_READ, TXTSET_READ,
};
use std::path::Path;

/// One soft switch: the constant's name and value, the listing's bracket word for it (if it
/// prints one), the ROM lines that touch it, and the call shapes the fused layer uses.
struct Row {
    name: &'static str,
    addr: u16,
    /// The word inside the listing's second bracket group, e.g. `SPKR`. `None` is a claim
    /// about the listing, not a gap in the table: those lines print no annotation.
    token: Option<&'static str>,
    /// Every listing line that names this latch, with the mnemonic the listing prints.
    sites: &'static [(u16, &'static str)],
    /// Where the listing loads `X` for an indexed read: `(line, address loaded)`. Only the
    /// two unannotated rows use it, because only they are indexed.
    index_load: Option<(u16, u16)>,
    /// The exact call shapes the fused layer must contain, one per touch it claims.
    needles: &'static [&'static str],
}

const ROWS: [Row; 8] = [
    Row {
        name: "SPKR_TOGGLE",
        addr: SPKR_TOGGLE,
        token: Some("SPKR"),
        sites: &[(0x6CBE, "LDA"), (0x6360, "BIT")],
        index_load: None,
        needles: &[
            "abs_read(c, bus, SPKR_TOGGLE)",
            "bit_abs(c, bus, SPKR_TOGGLE)",
        ],
    },
    Row {
        name: "KBD_READ",
        addr: KBD_READ,
        token: Some("KBD"),
        sites: &[(0x4044, "LDA"), (0x416C, "LDA")],
        index_load: None,
        needles: &["lda_abs(c, bus, KBD_READ)"],
    },
    Row {
        name: "KBDSTRB_CLEAR",
        addr: KBDSTRB_CLEAR,
        token: Some("KBDSTRB"),
        sites: &[(0x4041, "STX"), (0x404B, "STX"), (0x4173, "STX")],
        index_load: None,
        needles: &["stx_abs(c, bus, KBDSTRB_CLEAR)"],
    },
    Row {
        name: "TXTSET_READ",
        addr: TXTSET_READ,
        token: Some("TXTSET"),
        sites: &[(0x402F, "LDA")],
        index_load: None,
        needles: &["lda_abs(c, bus, TXTSET_READ)"],
    },
    Row {
        name: "TXTPAGE1_READ",
        addr: TXTPAGE1_READ,
        token: Some("TXTPAGE1"),
        sites: &[(0x4032, "LDA"), (0x4068, "LDA")],
        index_load: None,
        needles: &["lda_abs(c, bus, TXTPAGE1_READ)"],
    },
    Row {
        name: "PTRIG_READ",
        addr: PTRIG_READ,
        token: Some("PTRIG"),
        sites: &[(0x4215, "LDA")],
        index_load: None,
        needles: &["abs_read(c, bus, PTRIG_READ)"],
    },
    Row {
        name: "PADDLE_TIMER_READ_BASE",
        addr: PADDLE_TIMER_READ_BASE,
        token: None,
        sites: &[(0x421C, "LDA")],
        index_load: Some((0x4212, 0x42DE)),
        needles: &["abs_x_read(c, bus, PADDLE_TIMER_READ_BASE)"],
    },
    Row {
        name: "PADDLE_BUTTON_READ_BASE",
        addr: PADDLE_BUTTON_READ_BASE,
        token: None,
        sites: &[(0x4253, "LDA")],
        index_load: Some((0x4250, 0x42DE)),
        needles: &["abs_x_read(c, bus, PADDLE_BUTTON_READ_BASE)"],
    },
];

/// The fused layer as text: the thing whose digits this batch removed.
fn fused_layer() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/semantic_routines.rs");
    std::fs::read_to_string(&path).expect("the fused layer reads")
}

/// The same text with the `ram_map` import block cut out, so counting a name counts **uses**
/// rather than the import line.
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

/// The registry as text, for the doc-provenance witnesses.
fn registry() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ram_map.rs");
    std::fs::read_to_string(&path).expect("the registry reads")
}

/// The `///` lines sitting directly above a constant definition.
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

/// ★Six rows: the constant's word is the listing's word, printed in brackets at every ROM
/// site the row claims. A wrong digit lands on a different latch (different token, or none),
/// and an invented name has no bracket to match.
#[test]
fn the_annotated_switches_are_named_with_the_listings_own_words() {
    let l = listing();
    let reg = registry();
    let mut annotated = 0usize;
    for row in ROWS.iter().filter(|r| r.token.is_some()) {
        annotated += 1;
        let token = row.token.expect("filtered above");
        assert!(
            row.name.contains(token),
            "{}: the constant is supposed to carry the listing's word {token}",
            row.name
        );
        let doc = doc_of(&reg, row.name);
        assert!(
            doc.contains(&format!("[{token} ", token = token)),
            "{}: the registry doc should quote the listing's bracket annotation for {token}",
            row.name
        );
        for (site, mnemonic) in row.sites {
            let line = l.at(*site, row.name);
            assert_eq!(
                line.mnemonic,
                *mnemonic,
                "{}: the listing at ${site:04X} should be a {mnemonic} of the latch",
                row.name,
                site = site
            );
            assert!(
                line.operand
                    .contains(&format!("${site:04X}", site = row.addr)),
                "{}: ${site:04X} should name this latch (${addr:04X}) in its operand, got {}",
                row.name,
                line.operand,
                site = site,
                addr = row.addr
            );
            assert!(
                line.note.contains(&format!("[{token} ", token = token)),
                "{}: the listing line at ${site:04X} no longer carries [{token} ...], so this \
                 name lost its only source: {note}",
                row.name,
                site = site,
                note = line.note
            );
        }
    }
    assert_eq!(annotated, 6, "six switches are annotated in the listing");
}

/// ★The other two rows, held to the weaker claim on purpose. The listing prints these lines
/// with one bracket group only — the operand expansion — where the annotated rows print two.
/// So the name may state the role (indexed by [`PADDLE_NUM`], read inside `read_paddle` /
/// `check_button`) and must not state a hardware word.
#[test]
fn the_two_unannotated_reads_stay_unannotated_and_stay_indexed() {
    let l = listing();
    let reg = registry();
    let uses = fused_uses();
    let annotated_words = ["SPKR", "KBD", "KBDSTRB", "TXTSET", "TXTPAGE1", "PTRIG"];
    let mut unnamed = 0usize;
    for row in ROWS.iter().filter(|r| r.token.is_none()) {
        unnamed += 1;
        let (line, index_addr) = row.index_load.expect("these two rows are indexed");
        let loader = l.at(line, row.name);
        assert_eq!(
            loader.mnemonic,
            "LDX",
            "{}: the listing should load X from ${index_addr:04X} before reading the latch \
             indexed",
            row.name,
            index_addr = index_addr
        );
        assert_eq!(
            loader.operand,
            format!("${index_addr:04X}", index_addr = index_addr),
            "{}: ${line:04X} loads X from somewhere else now, so the index is not the paddle \
             number",
            row.name,
            line = line
        );
        assert_eq!(
            index_addr, PADDLE_NUM,
            "{}: the index comes from ${index_addr:04X}, but PADDLE_NUM is {PADDLE_NUM:#06X}",
            row.name
        );
        for (site, mnemonic) in row.sites {
            let read = l.at(*site, row.name);
            assert_eq!(
                read.mnemonic,
                *mnemonic,
                "{}: ${site:04X} changed mnemonic",
                row.name,
                site = site
            );
            assert!(
                read.operand.ends_with(",X"),
                "{}: ${site:04X} is no longer an indexed read, so a single base address is the \
                 wrong model: {}",
                row.name,
                read.operand,
                site = site
            );
            assert_eq!(
                read.note.matches("[").count(),
                1,
                "{}: ${site:04X} now carries a hardware annotation ({}). This row is named by \
                 role precisely because the listing names nothing here — upgrade the name to the \
                 listing's word instead of leaving this witness red",
                row.name,
                read.note,
                site = site
            );
            for word in annotated_words {
                assert!(
                    !read.note.contains(&format!("[{word} ", word = word)),
                    "{}: ${site:04X} is annotated {word} after all",
                    row.name,
                    site = site
                );
            }
            for word in annotated_words {
                assert!(
                    !row.name.contains(word),
                    "{}: the name claims the listing's word {word}, which the listing does not \
                     print at ${site:04X}",
                    row.name,
                    site = site
                );
            }
            let doc = doc_of(&reg, row.name);
            assert!(
                doc.contains("no** hardware annotation")
                    || doc.contains("**no** hardware annotation"),
                "{}: the registry doc must say out loud that the listing leaves this line \
                 unannotated, or a reader will take the role name for a hardware name",
                row.name
            );
        }
        assert!(
            row.needles.iter().all(|n| uses.contains(n)),
            "{}: the fused layer should read this latch indexed, as the listing does",
            row.name
        );
    }
    assert_eq!(unnamed, 2, "two switches are unannotated in the listing");
}

/// The nine touches, each pinned to a call shape and counted exactly once. This is the
/// difference between @a name that is used and a name that is decoration: the count is the
/// number of digits this batch removed.
#[test]
fn the_fused_layer_touches_each_switch_exactly_where_it_claims() {
    let uses = fused_uses();
    let mut total = 0usize;
    for row in ROWS.iter() {
        total += row.needles.len();
        for needle in row.needles {
            let hits = uses.matches(needle).count();
            assert_eq!(
                hits, 1,
                "{}: expected exactly one `{needle}` in the fused layer, found {hits}",
                row.name
            );
        }
        let bare = uses.matches(row.name).count();
        assert_eq!(
            bare,
            row.needles.len(),
            "{}: the name appears {bare} times but the row claims {} uses — a mention outside \
             a call shape means the count of removed digits no longer matches this table",
            row.name,
            row.needles.len()
        );
    }
    assert_eq!(
        total, 9,
        "this batch replaced nine soft-switch digits; the table now claims {total}"
    );
}

/// The ledger entry only holds if the page is actually clean: no four-digit `$C0xx` literal
/// may survive in the fused layer, listed or not.
#[test]
fn no_soft_switch_digit_is_left_in_the_fused_layer() {
    let text = fused_layer();
    let mut left: Vec<String> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        for i in 0..chars.len().saturating_sub(5) {
            let head: String = chars[i..i + 6].iter().collect();
            if (head.starts_with("0xC0") || head.starts_with("0xc0"))
                && chars[i + 4].is_ascii_hexdigit()
                && chars[i + 5].is_ascii_hexdigit()
            {
                left.push(format!("{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(
        left.is_empty(),
        "the fused layer still spells soft switches by hand: {left:?}"
    );
}

/// Eight distinct latches, all inside the I/O page, and the two indexed bases three bytes
/// apart — the arithmetic the ROM's two `LDA ...,X` lines depend on.
#[test]
fn the_eight_rows_are_eight_distinct_latches_in_the_io_page() {
    let mut seen: Vec<u16> = Vec::new();
    for row in ROWS.iter() {
        assert!(
            (0xC000..=0xC0FF).contains(&row.addr),
            "{}: ${:04X} is not in the I/O page",
            row.name,
            row.addr
        );
        assert!(
            !seen.contains(&row.addr),
            "{}: ${:04X} is listed twice",
            row.name,
            row.addr
        );
        seen.push(row.addr);
    }
    assert_eq!(seen.len(), 8);
    assert_eq!(
        PADDLE_BUTTON_READ_BASE + 3,
        PADDLE_TIMER_READ_BASE,
        "the two indexed reads are three bytes apart in the listing (${PADDLE_BUTTON_READ_BASE:#06X} \
         and ${PADDLE_TIMER_READ_BASE:#06X}); if that stops being true the two rows were swapped"
    );
}

/// Provenance travels with the name: every ROM site a row claims has to appear in that
/// constant's own doc line, so a future reader can re-derive it without this test file.
#[test]
fn each_registry_row_documents_the_rom_sites_it_lists() {
    let reg = registry();
    for row in ROWS.iter() {
        let doc = doc_of(&reg, row.name);
        for (site, _) in row.sites {
            assert!(
                doc.contains(&format!("${site:04X}", site = site)),
                "{}: the registry doc should cite ${site:04X}, the listing line that touches \
                 this latch",
                row.name
            );
        }
    }
}
