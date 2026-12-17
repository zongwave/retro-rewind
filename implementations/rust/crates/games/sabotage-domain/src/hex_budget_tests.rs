//! P117a: the **no-bare-address** gate for `sabotage-domain`'s production code.
//!
//! The standard (user standing order, 2026-12-15): a 16-bit address or byte-surgery
//! mask must not be written inline in the domain. It gets a name — a `const` whose
//! documentation carries the ROM site it came from — or a function whose name says
//! which machine idiom it performs ([`crate::store_low_byte`] is that case). The
//! point is not tidiness: an inline `$5C9D` can be retyped, a named constant has to
//! be argued with, and the argument is the documentation.
//!
//! **The measurement rule, stated so the number is reproducible** — a *site* is a
//! `0x…` literal with **three or more** hex digits, found in a `src/*.rs` file of
//! this crate, **outside comments** and **outside `#[cfg(test)]` modules** (witnesses
//! quote ROM addresses at the machine; that is their job — see
//! `sabotage-semantic`'s `domain_page_writer_census_tests`), and it is **allowed**
//! only when the statement that introduces it begins with `const`, `pub const`,
//! `static` or `pub static`. A two-digit literal (`0x80`, `0xff`) is not a site: at
//! that size the hex is the shape of one byte, and naming 4,412 of them would bury
//! the semantics the standard exists to expose. Read this way, `sabotage-domain`
//! reads **32 sites with zero bare ones** after P117a, which cleared **eleven** bare
//! sites: `$5C9D` → [`crate::SCORE_GLYPH_ROM_BASE`]; three `$FF00` masks and one
//! `$00FF` mask → [`crate::store_low_byte`]/[`crate::store_high_byte`], so the idiom
//! got a name rather than four more constants; the `$0043` flier-create step →
//! [`crate::FLIER_CREATE_RNG_STEP`]; and five uses of FNV-1a's two parameters →
//! `FNV_OFFSET_BASIS`/`FNV_PRIME` in `screen.rs`, because the gate asks every wide
//! literal the same question and a number that is not an address still owes an answer.
//!
//! This is a **ratchet**: the assertion is `offenders.is_empty()`, so the only way to
//! add a new inline address is to name it and let the documentation say where it
//! comes from. The witnesses below ([`the_counter_has_teeth`]) check the counter
//! itself, because a gate that reads source is a gate that can silently read nothing.

use std::fs;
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

/// Three or more hex digits, bounded on each side by something that is not a letter
/// or a digit — so prose ("$5C9D") and a two-digit byte mask (`0x5c`) are not sites,
/// while a **digit-grouped** literal (`0x811c_9dc5`) deliberately still is: grouping
/// is a readability device, not an exemption.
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

/// What one source file contributes: the sites that sit **outside** a named
/// definition (the offenders) and the count of those inside one (the provenance
/// ledger the floor in [`no_production_file_writes_a_bare_hex_address`] guards).
#[derive(Debug, Default, PartialEq, Eq)]
struct Scan {
    bare: Vec<(usize, String)>,
    named: usize,
}

impl Scan {
    fn bare_literals(&self) -> Vec<String> {
        self.bare.iter().map(|(_, site)| site.clone()).collect()
    }
}

/// Does this (comment-free) line begin a named definition?
fn opens_named_definition(trimmed: &str) -> bool {
    ["const ", "pub const ", "static ", "pub static "]
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
}

/// Read one source the way the standard reads it.
///
/// Three rules, all of them pinned by [`the_counter_has_teeth`]:
///
/// * comments are not code, and neither is anything inside `#[cfg(test)] mod … { … }`
///   — witnesses quote ROM addresses at the machine, that is what they are for;
/// * a **statement**, not a line, is what gets named: a `pub const` whose value is a
///   wrapped array ([`crate::SCORE_ROW_BASES`]) names all of its elements, and a `;`
///   nested inside brackets (`[u8; 79]`) does not end a statement;
/// * naming is inherited down a continuation and dropped at `;`, `{` or `}`, so a
///   `const` cannot launder the function body that follows it.
fn scan(src: &str) -> Scan {
    let mut out = Scan::default();
    let mut named = false;
    let mut block_comment = false;
    let mut test_mod_depth: Option<usize> = None;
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
        if let Some(opened) = test_mod_depth {
            depth = (depth as isize + braces).max(0) as usize;
            if depth <= opened && braces < 0 {
                test_mod_depth = None;
            }
            continue;
        }
        if trimmed.starts_with("#[cfg(test)]") {
            test_mod_depth = Some(depth);
            named = false;
            continue;
        }
        let sites = find_sites(&line);
        let starts_named = opens_named_definition(trimmed);
        let here = starts_named || named;
        for site in sites {
            if here {
                out.named += 1;
            } else {
                out.bare.push((index + 1, site));
            }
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

/// The crate's own production sources: `src/*.rs` minus `*_tests.rs`.
fn production_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("the crate's own src directory is readable from a test")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "rs")
                && path
                    .file_stem()
                    .is_some_and(|stem| !stem.to_string_lossy().ends_with("_tests"))
        })
        .collect();
    files.sort();
    files
}

/// **The ratchet**: zero bare sites in the domain's production code. It went to zero
/// in P117a by naming the last six (`$5C9D` → [`crate::SCORE_GLYPH_ROM_BASE`], the
/// `$FF00`/`$00FF` masks → [`crate::store_low_byte`]/[`crate::store_high_byte`], the
/// flier-create step → [`crate::FLIER_CREATE_RNG_STEP`]), so the only way to add one
/// is to decide against that pattern out loud.
#[test]
fn no_production_file_writes_a_bare_hex_address() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = production_files(&src);
    assert!(
        files.len() > 10,
        "the gate is reading {} files, which is not this crate's src directory",
        files.len()
    );
    let mut offenders: Vec<String> = Vec::new();
    let mut named = 0usize;
    for path in &files {
        let text = fs::read_to_string(path).expect("a source file of this crate reads");
        let stem = path
            .file_stem()
            .expect("a stem")
            .to_string_lossy()
            .into_owned();
        let found = scan(&text);
        offenders.extend(
            found
                .bare
                .into_iter()
                .map(|(line, site)| format!("{stem}.rs:{line} {site}")),
        );
        named += found.named;
    }
    eprintln!(
        "p117a hex census: {} production files, {} sites, {} inside a named definition, {} bare",
        files.len(),
        named + offenders.len(),
        named,
        offenders.len()
    );
    // The floor is the other half of the ratchet: reaching zero offenders must mean
    // addresses got named, never that the named ones were deleted. Measured the same
    // way over the same files after P117a: 32 sites, every one inside a named
    // definition. Eleven sites left production code in this batch and four arrived as
    // names (the masks became two functions, not four constants), so the total moved
    // rather than merely changing columns.
    assert!(
        named >= 32,
        "only {named} hex literals sit in named definitions across {} production files: \
         the budget is being met by deleting provenance, not naming addresses",
        files.len()
    );
    assert!(
        offenders.is_empty(),
        "{} bare address/mask literal(s) in domain production code: give each one a name \
         (a const documented with the ROM site it came from, or a function naming the \
         machine idiom) instead of retyping the number: {offenders:?}",
        offenders.len()
    );
}

/// **The counter has teeth.** A gate that reads source is a gate that can silently
/// read nothing, so the rule is pinned case by case; every case below was picked
/// because getting it wrong either lets a bare address through or shouts at a legal
/// one.
#[test]
fn the_counter_has_teeth() {
    let sample = r"
pub const ROM_BASE: u16 = 0x5c9d;              // named: allowed
pub static GLYPHS: [u8; 2] = [0x12, 0x34];     // two digits: not a site at all
pub const ROW_BASES: [u16; 3] =
    [0x3350, 0x3750, 0x3b50];                  // named across a wrapped statement
const MASKS: u16 = 0xff00;
pub fn paint(word: u16) -> u16 {
    word & 0xff00                              // BARE: the mask this gate exists to name
    let _ = 0x42f7u16;                         // ★【P221a】 BARE too: a cast is not an exemption
}
pub const TYPED: u16 = 0x42f5u16;              // named, even with the suffix on the literal
mod inner {
    pub const NESTED: u16 = 0x42f5;            // named: allowed
}
#[cfg(test)]
mod witness {
    fn quotes_the_rom() -> u16 { 0x6a87 }      // out of scope: a witness quoting the machine
    fn again() { let _ = 0x6a88; }
}
// 0x1234 in a comment is not a site
pub const INLINE_TABLE: [u16; 1] = [0x42f5];   // named on one line
";
    let found = scan(sample);
    assert_eq!(
        found.bare_literals(),
        vec!["0xff00".to_string(), "0x42f7".to_string()],
        "a type suffix laundered a bare address: {found:?}"
    );
    assert_eq!(
        found.named, 8,
        "the provenance ledger miscounted: {found:?}"
    );
    assert!(
        !found
            .bare
            .iter()
            .any(|(_, s)| s == "0x6a87" || s == "0x6a88"),
        "a cfg(test) witness was counted as production code"
    );

    // The witness module's *inner* closing braces must not end the skip early, and
    // the module after it must still be read: both failures make the gate lie.
    let edges = "#[cfg(test)]\nmod w {\n    fn a() { let _ = 0x6a87; }\n    fn b() { let _ = 0x6a88; }\n}\npub const AFTER: u16 = 0x42f5;\npub fn leak() -> u16 { 0x42f6 }\n";
    let found = scan(edges);
    assert_eq!(
        found.bare_literals(),
        vec!["0x42f6".to_string()],
        "the test-module skip leaked into the witness or stopped early: {found:?}"
    );
    assert_eq!(
        found.named, 1,
        "the const after a skipped witness module was not named"
    );

    // And the gate notices a bare site on the very first line of a file, where no
    // statement is in flight yet.
    assert_eq!(
        scan("pub fn f() -> u16 { 0x1234 }").bare_literals(),
        vec!["0x1234".to_string()]
    );
}
