//! 【P336】the **front-end door** as the object of a differential, plus the two
//! ledgers issue #1's 「Rust Domain 脱离硬件模拟器的状态与收尾计划（2027-01-01）」
//! asks for before anyone may say 「运行时完全脱离硬件模拟器」.
//!
//! That comment splits the remaining distance in two and this module answers one
//! half of each:
//!
//! * **D4 §2.2「统一帧推进入口」** — does the door a shipped front end really
//!   walk go down into the *full-frame* core?
//!   [`no_page_less_frame_tick_has_a_production_caller`]
//!   counts, inside the text a release build compiles, who calls each frame entry
//!   — both shipped front ends turn up with `run_frame` only and the page-less
//!   doors with zero callers — and
//!   [`the_front_door_rides_a_whole_life_against_the_board_and_parks_restarts_and_rides_again`]
//!   rides [`sabotage_domain::front_end::Session`] — the very struct
//!   `sabotage-native`'s `DomainEngine` and `sabotage-wasm`'s `SabotageGame`
//!   own — against the oracle, frame by frame, through a death, three parked
//!   passes, a restart and a second life that dies on its own.
//! * **D4 §2.3「碰撞·得分·声音与事件顺序」** — both rides hold the frame's `$C030`
//!   delta against [`sabotage_domain::front_end::Session::frame_spkr_reads`] on
//!   *every* frame, and both compare `score`/`high_score` every frame through
//!   [`crate::domain_tick_frame_tests::diff_fields`]. Where that is thin is said in
//!   the witness that measures it: the shooting policy never scores, so the score
//!   axis is *compared* but never exercised with a non-zero value here.
//! * **D5「依赖图核验 / 无 ROM 干净运行」** — two witnesses, because 【P337a】 moved
//!   the item instead of describing it:
//!   [`the_dependency_ledger_keeps_the_domain_pure_and_names_the_rom_oracle`]
//!   reads the five `Cargo.toml` files and freezes 20 rows — `sabotage-domain`'s
//!   [`std`] still carries no dependency at all (the mechanical form of
//!   「架构层脱离」), and the ROM/oracle crates are now marked `optional = true` on
//!   both front ends; and
//!   [`the_default_front_end_graph_reaches_the_game_without_a_machine`] walks those
//!   files ★the way cargo walks them for a default build★ — non-optional `[dependencies]`
//!   plus whatever `default` features turn on, following `path = "..."` from crate to
//!   crate — and finds no `apple2-machine`, no `mos6502-core`, no `sabotage` and no
//!   `sabotage-semantic` anywhere the default build can reach, while the same walk
//!   ★with★ `oracle` switched on finds all four. That second half is the walker's own
//!   control: a graph walk that reaches nothing would pass the first half for free.
//!   ★Not claimed★: the release artifacts' symbol tables (see that witness's own list
//!   of what stays unverified).
//! * **D4 §5.1「先盘点双后端到底覆盖了什么」** —
//!   [`the_double_backend_battery_census_lists_what_the_differential_compares`]
//!   counts the battery itself: which files compare the 8K page, which compare
//!   fields only, which ever reach a death, a restart or a long ride.
//!
//! # Why a census of *source text* is the right instrument for §2.2
//!
//! 「是否仍有 page-less/简化 tick 路径被误用于正式运行」is a question about call
//! graphs, and the honest tool for a call graph here is the compiler — but the
//! compiler answers 「does this build」, not 「who calls it」. So the witness reads
//! the same files the compiler reads, and reads them the way a **release** build
//! sees them: [`p336_release_text`] blanks comments, string and char literals and
//! every `#[cfg(test)]` item. That last part is the whole point — the page-less
//! [`sabotage_domain::clock::tick`] has ~50 callers and every one of them is
//! inside a test module or a `#[cfg(test)]` probe hook, and a census that did not
//! remove those would report a load-bearing path that does not exist in any
//! shipped binary. The same function removes the `#[cfg(test)] mod x_tests;`
//! declarations, which is how the census learns *which files* are test-only
//! instead of trusting a file-name suffix.
//!
//! # What this deliberately does not claim
//!
//! * It is **not** a Native-vs-WASM run. `sabotage-wasm` needs a browser or a
//!   node+WASM runtime; neither is in this environment, so front-end consistency
//!   is proven here at the level both front ends share — one `Session`, one
//!   `run_frame` door — and the WASM *binary* stays a registered blind spot
//!   (see the D5 witness and `p336_probe_the_shipped_dependency_trees`).
//! * It is **not** a claim that the oracle is out of the shipped dependency
//!   graph. It is not: both front ends still carry `apple2-machine`,
//!   `sabotage` and `sabotage-semantic` as non-optional dependencies, and the D5
//!   ledger witnesses exactly that rather than explaining it away.
//! * Frame hashes and page comparisons are compared against the **oracle**, which
//!   is itself a re-implementation; the ROM goldens that back the oracle are the
//!   subject of the earlier batches, not of this one.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine;
use crate::domain_tick_frame_tests::diff_fields;
use crate::{KEYLOOP, MAIN};
use sabotage_domain::front_end::{Boundary, Session};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The crates the D5 question is about: one domain, two front ends, and the two
/// crates that are the oracle (`sabotage-semantic`) and the ROM adapter
/// (`sabotage`).
const P336_CRATES: [&str; 5] = [
    "games/sabotage-domain",
    "games/sabotage-semantic",
    "games/sabotage",
    "frontends/sabotage-native",
    "frontends/sabotage-wasm",
];

/// The frame-advancing entry points the census counts, in the order the witness
/// prints them. `tick` is the page-less one issue #1 asks about;
/// `tick_with_screen` is the full-frame one; the rest are the doors a front end
/// or a harness can stand in front of them.
const P336_FRAME_ENTRIES: [&str; 8] = [
    "tick",
    "tick_with_screen",
    "tick_on",
    "tick_positions",
    "tick_with_policy",
    "run_frame",
    "restart_from_press_at_positions",
    "update_game",
];

/// The steer key the key loop accepts, and the code its `AND #$7F` leaves behind
/// (same pair `domain_host_position_tests` rides).
const P336_STEER_KEY: u8 = 0xd9;
/// Both knobs parked apart, so the frame door and the reload tail have two
/// different answers to choose between.
const P336_PARK: [f64; 2] = [0.05, 0.30];
/// The two knob plans the ride walks, the same four steps
/// `domain_host_position_tests::a_whole_life_rides_on_positions_alone` walks (re-typed
/// here rather than imported: that file keeps them as consts **inside** its witness).
/// They are deliberately different from each other, so the port a frame reads is a
/// load-bearing choice and not a coincidence.
const P336_PORT0_PLAN: [f64; 4] = [0.05, 0.45, 0.85, 0.25];
/// The plan for trimpot 1 — see [`P336_PORT0_PLAN`].
const P336_PORT1_PLAN: [f64; 4] = [0.30, 0.60, 0.60, 0.10];

// ───────────────────────────── instruments ─────────────────────────────

/// The directory holding every crate: this one lives at
/// `crates/games/sabotage-semantic`.
fn p336_crates_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("sabotage-semantic lives two levels below crates/")
        .to_path_buf()
}

/// Every `.rs` under `src/` of `crate_dir`, sorted.
fn p336_sources(crate_dir: &str) -> Vec<PathBuf> {
    let mut stack = vec![p336_crates_root().join(crate_dir).join("src")];
    let mut out = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Reads a file as UTF-8, failing with the path rather than a bare panic.
fn p336_read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// What [`p336_release_text`] is currently doing with the characters it reads.
#[derive(Clone, Copy, PartialEq, Eq)]
enum P336Skip {
    /// Emit verbatim.
    No,
    /// Inside a `#[cfg(test)]` item that ends at the next `;` (a `mod x_tests;`
    /// declaration, a `use`, or a `#[cfg(test)] call();` probe hook).
    UntilSemi,
    /// Inside a `#[cfg(test)]` item whose body opened at brace depth `usize`.
    Brace(usize),
}

/// The text a **release** build compiles: comments, string and char literals
/// blanked, every `#[cfg(test)]` item blanked. Newlines survive, so the line
/// numbers of the result are the line numbers of the file.
///
/// Deliberately small: it knows Rust's comment nesting, raw strings, escaped
/// strings, the two common char-literal shapes, and nothing else. It is *not* a
/// parser, and the witnesses only ask it questions whose answer a missed construct
/// would change in the **strict** direction (text left in makes a count go up).
fn p336_release_text(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut skip = P336Skip::No;
    let attr: Vec<char> = "#[cfg(test)]".chars().collect();
    while i < n {
        let ch = chars[i];
        if ch == '/' && chars.get(i + 1) == Some(&'/') {
            while i < n && chars[i] != '\n' {
                p336_push_blanked(&mut out, chars[i]);
                i += 1;
            }
            continue;
        }
        if ch == '/' && chars.get(i + 1) == Some(&'*') {
            let mut level = 1usize;
            p336_push_blanked(&mut out, ch);
            p336_push_blanked(&mut out, chars[i + 1]);
            i += 2;
            while i < n && level > 0 {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    level += 1;
                    p336_push_blanked(&mut out, '/');
                    p336_push_blanked(&mut out, '*');
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    level -= 1;
                    p336_push_blanked(&mut out, '*');
                    p336_push_blanked(&mut out, '/');
                    i += 2;
                } else {
                    p336_push_blanked(&mut out, chars[i]);
                    i += 1;
                }
            }
            continue;
        }
        let ident_char = |c: char| c.is_alphanumeric() || c == '_';
        let prev_ident = i > 0 && ident_char(chars[i - 1]);
        if ch == 'r' && !prev_ident {
            // r"..." / r#"..."#: blank through the matching quote+hashes.
            let mut j = i + 1;
            let mut hashes = 0usize;
            while chars.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if chars.get(j) == Some(&'"') {
                let closer: String = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', hashes))
                    .collect();
                let tail: String = chars[j + 1..].iter().collect();
                let consumed = match tail.find(&closer) {
                    Some(at) => (j + 1 - i) + at + closer.chars().count(),
                    None => n - i,
                };
                for _ in 0..consumed {
                    p336_push(&mut out, skip, ' ');
                }
                i += consumed;
                continue;
            }
        }
        if ch == '\''
            && ((chars.get(i + 2) == Some(&'\''))
                || (chars.get(i + 1) == Some(&'\\') && chars.get(i + 3) == Some(&'\'')))
        {
            let len = if chars.get(i + 1) == Some(&'\\') {
                4
            } else {
                3
            };
            for _ in 0..len {
                p336_push(&mut out, skip, ' ');
            }
            i += len;
            continue;
        }
        if ch == '"' {
            p336_push(&mut out, skip, ch);
            i += 1;
            while i < n {
                if chars[i] == '\\' {
                    p336_push(&mut out, skip, chars[i]);
                    p336_push(&mut out, skip, chars.get(i + 1).copied().unwrap_or(' '));
                    i += 2;
                    continue;
                }
                p336_push(&mut out, skip, chars[i]);
                i += 1;
                if chars.get(i - 1) == Some(&'"') {
                    break;
                }
            }
            continue;
        }
        if skip == P336Skip::No && i + attr.len() <= n && chars[i..i + attr.len()] == attr[..] {
            for _ in 0..attr.len() {
                out.push(' ');
            }
            i += attr.len();
            skip = P336Skip::UntilSemi;
            continue;
        }
        if ch == '{' {
            depth += 1;
            if skip == P336Skip::UntilSemi {
                skip = P336Skip::Brace(depth);
            }
            p336_push(&mut out, skip, ch);
            i += 1;
            continue;
        }
        if ch == '}' {
            if skip == P336Skip::Brace(depth) {
                skip = P336Skip::No;
            }
            depth = depth.saturating_sub(1);
            p336_push(&mut out, skip, ch);
            i += 1;
            continue;
        }
        if ch == ';' {
            if skip == P336Skip::UntilSemi {
                skip = P336Skip::No;
            }
            p336_push(&mut out, skip, ch);
            i += 1;
            continue;
        }
        p336_push(&mut out, skip, ch);
        i += 1;
    }
    out
}

/// Emit one character, blanked if the reader is inside a skipped region.
fn p336_push(out: &mut String, skip: P336Skip, ch: char) {
    if skip == P336Skip::No {
        out.push(ch);
    } else {
        out.push(if ch == '\n' { '\n' } else { ' ' });
    }
}

/// Emit one character of a **comment**: always blanked. ★Found the hard way★ — the
/// first version of this instrument fed comments through [`p336_push`], which only
/// blanks inside a skipped region, so the census read `tick(GunInput)` inside a
/// doc-comment as a call site of the page-less door. The failure mode is now pinned
/// by a fang, and the census line it produced is in the frozen ledger as a
/// comment-only row of the file it came from.
fn p336_push_blanked(out: &mut String, ch: char) {
    out.push(if ch == '\n' { '\n' } else { ' ' });
}

/// True for the characters that glue an identifier together.
fn p336_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// One whole-word hit of `name` in `text`.
fn p336_word_at(chars: &[char], i: usize, name: &[char]) -> bool {
    chars[i] == name[0]
        && i + name.len() <= chars.len()
        && chars[i..i + name.len()] == name[..]
        && (i == 0 || !p336_ident_char(chars[i - 1]))
        && !chars
            .get(i + name.len())
            .is_some_and(|c| p336_ident_char(*c))
}

/// The line numbers (1-based) of every `name (` whose word is **not** preceded by
/// `fn` — i.e. call sites, definitions excluded. Paths count (`clock::tick(` is a
/// call site of `tick`), and the text is expected to be [`p336_release_text`].
fn p336_call_lines(text: &str, name: &str) -> Vec<usize> {
    let chars: Vec<char> = text.chars().collect();
    let word: Vec<char> = name.chars().collect();
    let mut lines = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if p336_word_at(&chars, i, &word) {
            let after = chars[i + word.len()..]
                .iter()
                .find(|c| !c.is_whitespace())
                .copied();
            let mut back = i;
            while back > 0 && chars[back - 1].is_whitespace() {
                back -= 1;
            }
            // ★Found the hard way★: `back` already stepped back over the whitespace,
            // so the `fn` keyword sits at `back - 2`/`back - 1` — the first version
            // read one character further and counted every definition as a call of
            // itself, which is how `clock.rs` came to report a caller of the
            // page-less `tick` that does not exist.
            let before_is_fn = back >= 2 && chars[back - 2] == 'f' && chars[back - 1] == 'n';
            if after == Some('(') && !before_is_fn {
                lines.push(line);
            }
            i += word.len();
            continue;
        }
        i += 1;
    }
    lines
}

/// Where a call site stands: through a receiver, through a qualified path, or
/// bare. This is the mechanical half of 【P336】's answer to issue #1 §2.2 — the
/// page-less [`sabotage_domain::clock::tick`] is a **free** function, so outside
/// its own module it can only ever appear as `Free` or as a `Qualified` path
/// ending in it. Every `Method` hit is a different function that happens to share
/// the name (`Game::tick`, i.e. the full-frame door of `MachineShape`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum P336CallShape {
    /// `recv.name(`
    Method,
    /// `a::b::name(` — the path segments before the name, joined.
    Qualified(String),
    /// `name(` with nothing in front of it.
    Free,
}

impl P336CallShape {
    /// The ledger spelling the witness freezes.
    fn label(&self) -> String {
        match self {
            P336CallShape::Method => "method".to_string(),
            P336CallShape::Free => "free".to_string(),
            P336CallShape::Qualified(path) => format!("qualified({path})"),
        }
    }
}

/// The call sites of `name` as `(line, shape)`, shapes resolved by looking at what
/// stands in front of the word in `text` (expected to be [`p336_release_text`]).
fn p336_call_sites(text: &str, name: &str) -> Vec<(usize, P336CallShape)> {
    p336_call_lines(text, name)
        .into_iter()
        .map(|line| (line, p336_shape_at(text, line, name)))
        .collect()
}

/// The shape of the call of `name` that starts on `line` of `text`.
fn p336_shape_at(text: &str, line: usize, name: &str) -> P336CallShape {
    let raw: Vec<char> = text
        .lines()
        .nth(line - 1)
        .unwrap_or_default()
        .chars()
        .collect();
    let word: Vec<char> = name.chars().collect();
    let mut at = None;
    for i in 0..raw.len() {
        if p336_word_at(&raw, i, &word)
            && raw[i + word.len()..].iter().find(|c| !c.is_whitespace()) == Some(&'(')
        {
            at = Some(i);
            break;
        }
    }
    let Some(mut j) = at else {
        return P336CallShape::Free;
    };
    while j > 0 && raw[j - 1].is_whitespace() {
        j -= 1;
    }
    if j == 0 {
        return P336CallShape::Free;
    }
    if raw[j - 1] == '.' {
        return P336CallShape::Method;
    }
    if raw[j - 1] == ':' && j >= 2 && raw[j - 2] == ':' {
        let mut k = j - 2;
        while k > 0 && raw[k - 1].is_whitespace() {
            k -= 1;
        }
        let mut segments = Vec::new();
        loop {
            let mut start = k;
            while start > 0 && p336_ident_char(raw[start - 1]) {
                start -= 1;
            }
            if start == k {
                break;
            }
            let seg: String = raw[start..k].iter().collect();
            segments.push(seg);
            let mut m = start;
            while m > 0 && raw[m - 1].is_whitespace() {
                m -= 1;
            }
            if m >= 2 && raw[m - 1] == ':' && raw[m - 2] == ':' {
                k = m - 2;
                while k > 0 && raw[k - 1].is_whitespace() {
                    k -= 1;
                }
                continue;
            }
            break;
        }
        segments.reverse();
        return P336CallShape::Qualified(segments.join("::"));
    }
    P336CallShape::Free
}

/// The trimmed line of `text` a 1-based line number points at.
fn p336_line_of(text: &str, line: usize) -> String {
    text.lines()
        .nth(line.saturating_sub(1))
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// The line numbers of `fn name (` **definitions** in release text.
fn p336_def_lines(text: &str, name: &str) -> Vec<usize> {
    let chars: Vec<char> = text.chars().collect();
    let word: Vec<char> = name.chars().collect();
    let mut lines = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if p336_word_at(&chars, i, &word) {
            let mut back = i;
            while back > 0 && chars[back - 1].is_whitespace() {
                back -= 1;
            }
            if back >= 2 && chars[back - 2] == 'f' && chars[back - 1] == 'n' {
                lines.push(line);
            }
            i += word.len();
            continue;
        }
        i += 1;
    }
    lines
}

/// The `mod x;` declarations that survive in release text of a crate's entry
/// files, i.e. the submodules a **release** build compiles. A `.rs` file whose
/// stem is missing from this set is test-only, and the census excludes it.
fn p336_release_mods(crate_dir: &str) -> BTreeSet<String> {
    let root = p336_crates_root().join(crate_dir).join("src");
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut queue = vec![root.join("lib.rs"), root.join("main.rs")];
    while let Some(entry) = queue.pop() {
        if !entry.is_file() {
            continue;
        }
        let text = p336_release_text(&p336_read(&entry));
        for raw in text.lines() {
            let head = raw.trim();
            let head = head.strip_prefix("pub ").unwrap_or(head);
            let head = head
                .strip_prefix("pub(crate) ")
                .or_else(|| head.strip_prefix("pub(super) "))
                .unwrap_or(head);
            let Some(rest) = head.strip_prefix("mod ") else {
                continue;
            };
            let Some(name) = rest.trim_end().strip_suffix(';') else {
                continue;
            };
            let name = name.trim().to_string();
            if name.is_empty() || name.contains(' ') || !seen.insert(name.clone()) {
                continue;
            }
            let dir = entry.parent().expect("a module lives in a directory");
            let direct = dir.join(format!("{name}.rs"));
            let nested = dir.join(&name).join("mod.rs");
            if direct.is_file() {
                queue.push(direct);
            } else if nested.is_file() {
                queue.push(nested);
            }
        }
    }
    seen
}

/// Release text per production file of a crate, keyed by the path relative to
/// `crates/` (so a frozen row names the file the same way `Cargo.toml` does).
fn p336_release_files(crate_dir: &str) -> BTreeMap<String, String> {
    let mut mods = p336_release_mods(crate_dir);
    mods.insert("lib".to_string());
    mods.insert("main".to_string());
    let root = p336_crates_root().join(crate_dir);
    let mut out = BTreeMap::new();
    for path in p336_sources(crate_dir) {
        let stem = path
            .file_stem()
            .expect("a source file has a stem")
            .to_string_lossy()
            .to_string();
        if !mods.contains(&stem) {
            continue;
        }
        let rel = path
            .strip_prefix(&root)
            .unwrap_or_else(|_| panic!("{} under {}", path.display(), root.display()))
            .to_path_buf();
        out.insert(
            format!("{crate_dir}/{}", rel.to_string_lossy().replace('\\', "/")),
            p336_release_text(&p336_read(&path)),
        );
    }
    out
}

/// FNV-1a over page bytes: a stable 64-bit name for one framebuffer.
fn p336_page_hash(page: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in page {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The `(position, count)` pair both knob plans answer on a given frame, taken
/// from [`domain_host_position_tests`] so a plan cannot drift apart from the
/// witness that already pins it.
fn p336_plan(frame: usize) -> ([f64; 2], [u8; 2]) {
    let step = (frame / 3) % P336_PORT0_PLAN.len();
    (
        [P336_PORT0_PLAN[step], P336_PORT1_PLAN[step]],
        [
            sabotage_domain::paddle_count_for_position(P336_PORT0_PLAN[step]),
            sabotage_domain::paddle_count_for_position(P336_PORT1_PLAN[step]),
        ],
    )
}

// ─────────────────────────── probes (ignored) ───────────────────────────

/// ★现读①★ what the release build actually calls. Prints one line per
/// (file, entry point) with a non-zero count, plus the test-only files the
/// census excluded.
#[test]
#[ignore]
fn p336_probe_the_release_call_sites_of_every_frame_entry() {
    for krate in P336_CRATES {
        let files = p336_release_files(krate);
        let all = p336_sources(krate);
        let skipped = all.len() - files.len();
        println!(
            "## {krate}: {} release files, {skipped} test-only files",
            files.len()
        );
        for name in P336_FRAME_ENTRIES {
            for (rel, text) in &files {
                let calls = p336_call_lines(text, name);
                let defs = p336_def_lines(text, name);
                if calls.is_empty() && defs.is_empty() {
                    continue;
                }
                let sites = p336_call_sites(text, name);
                println!("   {name}: {rel} calls={} defs={defs:?}", calls.len(),);
                for (line, shape) in &sites {
                    println!(
                        "      L{line} <{}> {}",
                        shape.label(),
                        p336_line_of(text, *line)
                    );
                }
            }
        }
    }
}

/// ★现读②★ the shipped dependency graph, straight off the `Cargo.toml` files.
#[test]
#[ignore]
fn p336_probe_the_shipped_dependency_trees() {
    for krate in P336_CRATES {
        let toml = p336_read(&p336_crates_root().join(krate).join("Cargo.toml"));
        println!("## {krate}");
        for (section, dep, optional) in p336_dependency_rows(&toml) {
            println!("   [{section}] {dep} optional={optional}");
        }
    }
}

/// ★现读③★ the front-door lifecycle against the oracle: where the life ends, how
/// many boundaries/page/latch checks the ride walks, and what the two lives'
/// framebuffers hash to.
#[test]
#[ignore]
fn p336_probe_the_front_door_lifecycle() {
    let ride = p336_ride_front_door(4_000, 4_000);
    println!(
        "life1 frames={} death_frame={} parked_passes={} restart={} life2_frames={} \
         boundaries={} page_checks={} clock_checks={} diffs={}",
        ride.life1_frames,
        ride.death_frame,
        ride.parked_passes,
        ride.restart_frames,
        ride.life2_frames,
        ride.boundaries,
        ride.page_checks,
        ride.clock_checks,
        ride.field_diffs,
    );
    println!(
        "hashes: title={:#018x} open={:#018x} life1_mid={:#018x} death={:#018x} \
         parked={:#018x} restart={:#018x} life2_end={:#018x}",
        ride.title_hash,
        ride.open_hash,
        ride.life1_mid_hash,
        ride.death_hash,
        ride.parked_hash,
        ride.restart_hash,
        ride.life2_end_hash,
    );
    println!(
        "scores: life1_death={} life2_end={} high={} spkr_frames={} fire_presses={} spkr_checks={}",
        ride.death_score,
        ride.life2_score,
        ride.high_score,
        ride.sounding_frames,
        ride.fire_frames,
        ride.spkr_checks,
    );
}

/// ★现读④★ the battery itself: how many test/ignored probes per file, and which
/// files compare a framebuffer at all.
#[test]
#[ignore]
fn p336_probe_the_double_backend_battery() {
    let (rows, totals) = p336_battery_rows();
    for row in &rows {
        println!(
            "   {} tests={} ignored={} page={} snap={} death={} restart={}",
            row.file, row.tests, row.ignored, row.page, row.snapshot, row.death, row.restart,
        );
    }
    println!(
        "## totals files={} tests={} ignored={} page={} snap={} death={} restart={} page_death_restart={}",
        totals.files,
        totals.tests,
        totals.ignored,
        totals.page,
        totals.snapshot,
        totals.death,
        totals.restart,
        totals.page_death_restart,
    );
}

// ─────────────────────── battery-census instrument ───────────────────────

/// One file of the `sabotage-semantic` battery.
#[derive(Debug)]
struct P336BatteryRow {
    /// File stem, no directory.
    file: String,
    tests: usize,
    ignored: usize,
    /// Compares a framebuffer / page / framebuffer-derived bytes.
    page: bool,
    /// Compares a [`sabotage_domain::DomainSnapshot`] (state fields).
    snapshot: bool,
    death: bool,
    restart: bool,
}

/// The whole census: one row per battery file, plus the column totals.
fn p336_battery_rows() -> (Vec<P336BatteryRow>, P336BatteryTotals) {
    let mut rows = Vec::new();
    for path in p336_sources("games/sabotage-semantic") {
        let stem = path
            .file_stem()
            .expect("a source file has a stem")
            .to_string_lossy()
            .to_string();
        if !stem.starts_with("domain_") || !stem.ends_with("_tests") {
            continue;
        }
        let text = p336_read(&path);
        rows.push(P336BatteryRow {
            tests: text.matches("#[test]").count(),
            ignored: text.matches("#[ignore]").count(),
            page: text.contains("hires_page")
                || text.contains("page_of(")
                || text.contains(".page().page()")
                || text.contains("framebuffer"),
            snapshot: text.contains("snapshot()"),
            death: text.contains("awaits_key") || text.contains("KEYLOOP"),
            restart: text.contains("restart"),
            file: stem,
        });
    }
    rows.sort_by(|a, b| a.file.cmp(&b.file));
    let totals = P336BatteryTotals {
        files: rows.len(),
        tests: rows.iter().map(|r| r.tests).sum(),
        ignored: rows.iter().map(|r| r.ignored).sum(),
        page: rows.iter().filter(|r| r.page).count(),
        snapshot: rows.iter().filter(|r| r.snapshot).count(),
        death: rows.iter().filter(|r| r.death).count(),
        restart: rows.iter().filter(|r| r.restart).count(),
        page_death_restart: rows
            .iter()
            .filter(|r| r.page && r.death && r.restart)
            .count(),
    };
    (rows, totals)
}

/// Column totals of [`p336_battery_rows`].
struct P336BatteryTotals {
    files: usize,
    tests: usize,
    ignored: usize,
    page: usize,
    snapshot: usize,
    death: usize,
    restart: usize,
    page_death_restart: usize,
}

/// What one `[dependencies]`-shaped table of a `Cargo.toml` asked for.
fn p336_dependency_rows(toml: &str) -> Vec<(String, String, bool)> {
    let mut rows = Vec::new();
    let mut section = String::new();
    for raw in toml.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        if !section.ends_with("dependencies") {
            continue;
        }
        let Some((name, _)) = line.split_once('=') else {
            continue;
        };
        rows.push((
            section.clone(),
            name.trim().trim_matches('"').to_string(),
            line.contains("optional = true"),
        ));
    }
    rows
}

// ─────────────── the dependency-graph walk (【P337a】instrument) ───────────────

/// One `[dependencies]` row of one `Cargo.toml`, with the one thing the row-shaped
/// reader above drops: whether the row points at ★another crate of this workspace★
/// (`path`), which is what makes the graph walkable at all.
#[derive(Clone, Debug)]
struct P337Dep {
    name: String,
    /// `crates/`-relative, normalised; `None` for a crates.io dependency.
    path: Option<String>,
    optional: bool,
}

/// What a dependency is turned on by.
#[derive(Clone, Debug)]
struct P337Manifest {
    deps: Vec<P337Dep>,
    /// `[features]` entries only — the ones that could switch an optional row on.
    features: Vec<(String, Vec<String>)>,
}

/// Read one `Cargo.toml` well enough to walk it. Deliberately a line reader rather
/// than a TOML parser: the same reason [`p336_dependency_rows`] is one — a witness
/// that pulls in a parser brings in its version policy, and this file already
/// carries enough surface to keep honest.
fn p337_manifest(crate_dir: &str) -> P337Manifest {
    let toml = p336_read(&p336_crates_root().join(crate_dir).join("Cargo.toml"));
    let mut deps = Vec::new();
    let mut features = Vec::new();
    let mut section = String::new();
    for raw in toml.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').to_string();
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let name = name.trim().trim_matches('"').to_string();
        let value = value.trim();
        if section == "features" {
            let mut turned_on = Vec::new();
            for item in value.trim_matches(|c| c == '[' || c == ']').split(',') {
                let item = item.trim().trim_matches('"').to_string();
                if item.is_empty() {
                    continue;
                }
                // An explicit stop, not a silent skip: `x/y` and `x?/y` would need the
                // dependency's own manifest to resolve, and this workspace does not use
                // them. If one appears, the walker must grow before the witness shrinks.
                assert!(
                    !item.contains('/'),
                    "unhandled feature syntax {item:?} in {crate_dir}: the walker would read it \
                     as a bare feature name and could understate what a default build links"
                );
                turned_on.push(item);
            }
            features.push((name, turned_on));
        } else if section.ends_with("dependencies") && !section.ends_with("dev-dependencies") {
            // ★`dev-dependencies` deliberately excluded★ (the suffix test above catches it
            // too, which is why the check comes first): cargo never links a dependency's
            // dev-deps, so `rr-testkit` is not in anyone's shipped graph. Counting it would
            // not merely pad the frozen sets below — it would put a test harness inside a
            // witness whose whole job is 「what the binary links」.
            let path = value
                .split_once("path = \"")
                .map(|(_, rest)| rest.split('"').next().unwrap_or_default().to_string())
                .filter(|path| !path.is_empty())
                .map(|path| p337_normalise(crate_dir, &path));
            deps.push(P337Dep {
                optional: value.contains("optional = true"),
                name,
                path,
            });
        }
    }
    P337Manifest { deps, features }
}

/// `a/../b` resolved by hand: cargo paths are relative to the manifest that spells
/// them, and `Path::parent` on a non-existent path would silently drop a component.
fn p337_normalise(from: &str, relative: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    for component in relative.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

/// Which features a build of `crate_dir` has on: its `default` (cargo's own default:
/// a crate with no `default` key has none), plus `extra` — the caller's
/// `--features`. Then the transitive closure, since a feature can list a feature.
fn p337_enabled_features(crate_dir: &str, extra: &[&str]) -> Vec<String> {
    let manifest = p337_manifest(crate_dir);
    let mut enabled: Vec<String> = vec!["default".to_string()];
    enabled.extend(extra.iter().map(|feature| feature.to_string()));
    let mut seen = enabled.clone();
    while let Some(feature) = enabled.pop() {
        if let Some((_, turned_on)) = manifest.features.iter().find(|(name, _)| *name == feature) {
            for next in turned_on {
                if !seen.iter().any(|known| known == next) {
                    seen.push(next.clone());
                    enabled.push(next.clone());
                }
            }
        }
    }
    seen
}

/// ★The question 【D5】 asks, answered by walking★: which crates of this workspace can a
/// build of `front_end` with `extra` features switched on reach, following `path`
/// dependencies through the rows cargo would actually link?
///
/// A row counts when it is non-optional, or when an enabled feature names it (`dep:x`,
/// or the legacy bare `x`). Optional rows cargo never selects are ★not★ followed, which
/// is the entire content of "the default build does not link a machine".
fn p337_reachable(front_end: &str, extra: &[&str]) -> Vec<String> {
    let enabled = p337_enabled_features(front_end, extra);
    let manifest = p337_manifest(front_end);
    let mut reached = Vec::new();
    let mut queue: Vec<String> = Vec::new();
    for dep in &manifest.deps {
        let selected = !dep.optional
            || enabled
                .iter()
                .any(|feature| feature == &dep.name || feature == &format!("dep:{}", dep.name));
        if !selected {
            continue;
        }
        if let Some(path) = &dep.path {
            if !reached.iter().any(|seen| seen == path) && path != front_end {
                reached.push(path.clone());
                queue.push(path.clone());
            }
        }
    }
    // One hop of the same rule everywhere else in the graph: a shell crate is exactly
    // where a machine dependency could creep back in without either front end naming it.
    while let Some(krate) = queue.pop() {
        for dep in p337_manifest(&krate).deps {
            if dep.optional {
                continue;
            }
            let Some(path) = dep.path else { continue };
            if !reached.iter().any(|seen| seen == &path) && path != front_end {
                reached.push(path.clone());
                queue.push(path);
            }
        }
    }
    reached.sort();
    reached
}

/// ★The same walk with `oracle`★ — the walker's own control. A reachability set that came
/// back empty because the walker never left the front end would satisfy every
/// "machine crate absent" assertion in this file for free; this one cannot.
fn p337_reachable_with_oracle(front_end: &str) -> Vec<String> {
    p337_reachable(front_end, &["oracle"])
}

// ─────────────────────── the front-door ride (instrument) ───────────────────────

/// Everything 【P336】's front-door ride measures, so the witness can pin numbers
/// the probe printed rather than numbers it invented.
#[derive(Default)]
struct P336Ride {
    /// Frames of the first life, counting the opening one.
    life1_frames: usize,
    /// The zero-based frame index the first life died on.
    death_frame: usize,
    /// Parked passes walked between the death and the restart press.
    parked_passes: usize,
    /// Boundaries the restart door answered with a frame body.
    restart_frames: usize,
    /// Frames of the second life up to the end of the ride.
    life2_frames: usize,
    /// Boundaries where both sides were compared at all.
    boundaries: usize,
    /// Framebuffer comparisons.
    page_checks: usize,
    /// Boundaries where the session's own frame clock was held against the number of
    /// frame bodies the board ran.
    clock_checks: usize,
    /// Field differences the two snapshots ever reported (must stay 0).
    field_diffs: usize,
    title_hash: u64,
    open_hash: u64,
    life1_mid_hash: u64,
    death_hash: u64,
    parked_hash: u64,
    restart_hash: u64,
    life2_end_hash: u64,
    death_score: u32,
    life2_score: u32,
    high_score: u32,
    sounding_frames: usize,
    fire_frames: usize,
    /// `$C030` comparisons: the board's own strobe delta across the body it just
    /// ran, held against [`Session::frame_spkr_reads`]. The sound axis of issue
    /// #1 §2.3, checked on **every** frame rather than sampled.
    spkr_checks: usize,
}

/// Drive [`Session`] and [`SemanticMachine`] from one knob plan and compare every
/// boundary: the title, the opening frame, the whole first life, the parked
/// passes, the restart frame and a second life of `life2_cap` frames (or to its
/// own death, whichever comes first).
///
/// The door on the domain side is only ever [`Session::run_frame`],
/// [`Session::key_down`], [`Session::set_paddle`] and [`Session::set_fire`] — the
/// four calls a front end has. Nothing here touches `Game` directly, which is the
/// point: it is the door `sabotage-native` and `sabotage-wasm` own.
fn p336_ride_front_door(life2_cap: usize, second_death_limit: usize) -> P336Ride {
    let mut m = booted_machine(0);
    m.set_paddle(0, P336_PARK[0]);
    m.set_paddle(1, P336_PARK[1]);
    m.key_down(P336_STEER_KEY);
    assert!(
        m.run_until(|pc| pc == 0x40DD, 100_000).is_ok(),
        "the steer key never reached the late-entry header"
    );

    let mut desk = Session::new();
    assert_eq!(desk.boot_to_title(Some(0)), Boundary::Parked);
    desk.set_paddle(0, P336_PARK[0]);
    desk.set_paddle(1, P336_PARK[1]);
    assert!(
        desk.shows_text(),
        "the title should be what a front end draws"
    );
    desk.key_down(P336_STEER_KEY);
    assert_eq!(
        desk.run_frame(),
        Boundary::Frame,
        "the steer key never opened a life through the front door"
    );

    let mut ride = P336Ride::default();
    let mut bodies = 1usize;
    ride.title_hash = p336_page_hash(desk.text_page().expect("the title authors a text page"));
    // The board's opening frame body is the same boundary the door just ran: the tail
    // ended at the late-entry latch, and one `run_frame` runs the body. Both knob plans
    // start on their first step here, with the trigger up.
    let (open_position, _open_counts) = p336_plan(0);
    m.set_paddle(0, open_position[0]);
    m.set_paddle(1, open_position[1]);
    m.button_down(0, false);
    m.button_down(1, false);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the board's opening frame body never completed"
    );
    ride.boundaries += 1;
    ride.page_checks += 1;
    assert_eq!(
        desk.hires_page().as_slice(),
        page_of(&m).as_slice(),
        "the opening frame's framebuffer is not the board's"
    );
    let open_diffs = diff_fields(desk.snapshot(), &m.domain_snapshot());
    ride.field_diffs += open_diffs.len();
    assert!(
        open_diffs.is_empty(),
        "the opening frame split the two backends on {open_diffs:?}"
    );
    ride.open_hash = p336_page_hash(desk.hires_page().as_slice());
    assert_eq!(
        desk.frames() as usize,
        bodies,
        "the opening frame did not count as the one body it is"
    );

    let mut frame = 0usize;
    loop {
        frame += 1;
        let (position, _counts) = p336_plan(frame);
        let fire = frame % 4 == 3;
        if fire {
            ride.fire_frames += 1;
        }
        m.set_paddle(0, position[0]);
        m.set_paddle(1, position[1]);
        m.button_down(0, fire);
        m.button_down(1, fire);
        desk.set_paddle(0, position[0]);
        desk.set_paddle(1, position[1]);
        desk.set_fire(fire);
        let spkr_before = m.bus.spkr;
        let boundary = m.run_frame(400_000);
        assert!(
            boundary == MAIN || boundary == KEYLOOP,
            "frame {frame}: the board left the frame loop at {boundary:#06x}"
        );
        assert_eq!(
            desk.run_frame(),
            if boundary == KEYLOOP {
                Boundary::Parked
            } else {
                Boundary::Frame
            },
            "frame {frame}: the front door answered a different boundary than the board"
        );
        assert_eq!(
            desk.snapshot().awaits_key,
            boundary == KEYLOOP,
            "frame {frame}: the front door and the board disagree about the life having ended"
        );
        ride.boundaries += 1;
        ride.page_checks += 1;
        assert_eq!(
            desk.hires_page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the front door's framebuffer is not the board's"
        );
        let diffs = diff_fields(desk.snapshot(), &m.domain_snapshot());
        ride.field_diffs += diffs.len();
        assert!(
            diffs.is_empty(),
            "frame {frame}: the two backends split on {diffs:?}"
        );
        bodies += 1;
        ride.clock_checks += 1;
        assert_eq!(
            desk.frames() as usize,
            bodies,
            "frame {frame}: the pacing clock a front end reads stopped counting frame bodies"
        );
        let board_reads = m.bus.spkr - spkr_before;
        ride.spkr_checks += 1;
        assert_eq!(
            desk.frame_spkr_reads(),
            usize::try_from(board_reads).ok(),
            "frame {frame}: the door's speaker figure is not the frame the board strobed"
        );
        if board_reads > 0 {
            ride.sounding_frames += 1;
        }
        if boundary == KEYLOOP {
            ride.death_frame = frame;
            ride.death_hash = p336_page_hash(desk.hires_page().as_slice());
            ride.death_score = desk.score();
            ride.high_score = desk.high_score();
            break;
        }
        if frame == 500 {
            ride.life1_mid_hash = p336_page_hash(desk.hires_page().as_slice());
        }
        assert!(frame < 4_000, "no death inside 4,000 two-knob frames");
    }
    ride.life1_frames = frame + 1;

    // parked passes: no key, so neither side runs a body and the page stands still
    let parked_figure = desk.frame_spkr_reads();
    for park in 1..=3u32 {
        assert_eq!(
            m.run_frame(400_000),
            KEYLOOP,
            "parked pass {park} left the key loop"
        );
        assert_eq!(
            desk.run_frame(),
            Boundary::Parked,
            "parked pass {park} ran a body through the front door"
        );
        ride.boundaries += 1;
        ride.page_checks += 1;
        assert_eq!(
            desk.hires_page().as_slice(),
            page_of(&m).as_slice(),
            "parked pass {park}: the parked framebuffer drifted"
        );
        ride.clock_checks += 1;
        assert_eq!(
            desk.frames() as usize,
            bodies,
            "parked pass {park}: a parked pass ran a body the board did not run"
        );
        assert_eq!(
            desk.frame_spkr_reads(),
            parked_figure,
            "parked pass {park}: a parked pass changed the figure of the last body"
        );
        ride.parked_passes += 1;
    }
    ride.parked_hash = p336_page_hash(desk.hires_page().as_slice());

    // the restart press: the board runs its reload tail, the door swallows it.
    // The trigger comes up first on both sides, which is the shape 【P185a】's ride
    // used: the restart door is handed `fire = false`.
    m.button_down(0, false);
    m.button_down(1, false);
    desk.set_fire(false);
    m.key_down(P336_STEER_KEY);
    m.step();
    assert!(
        m.run_until(|pc| pc == 0x40DD, 200_000).is_ok(),
        "the reload tail never reached its latch"
    );
    assert!(
        m.run_until(|pc| pc == MAIN, 200_000).is_ok(),
        "the restart frame body never began"
    );
    m.key_up();
    desk.key_down(P336_STEER_KEY);
    assert_eq!(
        desk.run_frame(),
        Boundary::Frame,
        "the second steer key never restarted the session"
    );
    ride.boundaries += 1;
    ride.page_checks += 1;
    assert_eq!(
        desk.hires_page().as_slice(),
        page_of(&m).as_slice(),
        "the restart frame's framebuffer is not the board's"
    );
    bodies += 1;
    ride.clock_checks += 1;
    assert_eq!(
        desk.frames() as usize,
        bodies,
        "the restart frame did not count as the one body the board ran"
    );
    ride.restart_hash = p336_page_hash(desk.hires_page().as_slice());
    ride.restart_frames = 1;

    // the second life, on the same plan and the same door
    let mut second = 0usize;
    loop {
        frame += 1;
        second += 1;
        let (position, _counts) = p336_plan(frame);
        let fire = frame % 4 == 3;
        if fire {
            ride.fire_frames += 1;
        }
        m.set_paddle(0, position[0]);
        m.set_paddle(1, position[1]);
        m.button_down(0, fire);
        m.button_down(1, fire);
        desk.set_paddle(0, position[0]);
        desk.set_paddle(1, position[1]);
        desk.set_fire(fire);
        let boundary = m.run_frame(400_000);
        assert_eq!(
            desk.run_frame(),
            if boundary == KEYLOOP {
                Boundary::Parked
            } else {
                Boundary::Frame
            },
            "second-life frame {second}: the front door answered a different boundary than the board"
        );
        ride.boundaries += 1;
        ride.page_checks += 1;
        assert_eq!(
            desk.hires_page().as_slice(),
            page_of(&m).as_slice(),
            "second-life frame {second}: the front door's framebuffer is not the board's"
        );
        let diffs = diff_fields(desk.snapshot(), &m.domain_snapshot());
        ride.field_diffs += diffs.len();
        assert!(
            diffs.is_empty(),
            "second-life frame {second}: the two backends split on {diffs:?}"
        );
        bodies += 1;
        ride.clock_checks += 1;
        assert_eq!(
            desk.frames() as usize,
            bodies,
            "second-life frame {second}: the pacing clock stopped counting frame bodies"
        );
        if boundary == KEYLOOP || second >= life2_cap {
            ride.life2_end_hash = p336_page_hash(desk.hires_page().as_slice());
            ride.life2_score = desk.score();
            break;
        }
        assert!(
            second < second_death_limit,
            "the second life was asked to run {second_death_limit} frames without end"
        );
    }
    ride.life2_frames = second;
    ride
}

// ─────────────────── the policy-driven front-door ride ───────────────────

/// What 【P336】's policy ride measures: the lifecycle a **shooting** host walks,
/// which the knob-plan ride cannot reach because it never kills anything.
#[derive(Default)]
struct P336PolicyRide {
    /// `(death frame, score at death, high score after the death)` per life.
    lives: Vec<(usize, u32, u32)>,
    /// Frame bodies both sides ran.
    bodies: usize,
    /// Framebuffer comparisons.
    page_checks: usize,
    /// Boundaries where the two snapshots were held against each other.
    field_checks: usize,
    /// Field differences ever reported (must stay 0).
    field_diffs: usize,
    /// Frames the policy issued a key on.
    presses: usize,
    /// Frames that cost at least one speaker strobe.
    sounding_frames: usize,
    /// `$C030` comparisons — see [`P336Ride::spkr_checks`].
    spkr_checks: usize,
    /// Frames on which the session had a live shell of ours in the air.
    armed_frames: usize,
    /// Score the ride finished on.
    final_score: u32,
    /// High score the session finished with.
    final_high: u32,
    /// Page hash of the last boundary walked.
    end_hash: u64,
}

/// Drive [`Session`] and [`SemanticMachine`] from the **shipped cadence** —
/// [`sabotage_domain::next_volley_key`] as wrapped by the survival bot's
/// [`decide`](crate::domain_survival_bot_tests::decide) — and compare every
/// boundary for `lives` lives or `frame_cap` bodies, whichever ends first.
///
/// The knobs sit still at [`P336_PARK`] for the whole ride: every stimulus this
/// host sends is a keystroke, so what is under test is the trigger/steer channel
/// (the one that produces shells, hits, scores and deaths) rather than the
/// trimpot channel 【P184a】/【P185a】 rode.
fn p336_ride_front_door_with_policy(lives: usize, frame_cap: usize) -> P336PolicyRide {
    use crate::domain_survival_bot_tests::{decide, BotHistory, BotView};

    let mut m = booted_machine(0);
    m.set_paddle(0, P336_PARK[0]);
    m.set_paddle(1, P336_PARK[1]);
    m.button_down(0, false);
    m.button_down(1, false);
    m.key_down(P336_STEER_KEY);
    assert!(
        m.run_until(|pc| pc == 0x40DD, 100_000).is_ok(),
        "the steer key never reached the late-entry header"
    );

    let mut desk = Session::new();
    assert_eq!(desk.boot_to_title(Some(0)), Boundary::Parked);
    desk.set_paddle(0, P336_PARK[0]);
    desk.set_paddle(1, P336_PARK[1]);
    desk.set_fire(false);
    desk.key_down(P336_STEER_KEY);
    assert_eq!(
        desk.run_frame(),
        Boundary::Frame,
        "the steer key never opened a life through the front door"
    );
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the board's opening frame body never completed"
    );

    let mut ride = P336PolicyRide::default();
    let mut history = BotHistory::default();
    let mut frame = 1usize;
    ride.bodies = 1;

    loop {
        // One reader decides; both sides are then required to have seen the same
        // world, which is what makes the decision fair to compare.
        let domain_view = BotView::from_snapshot(desk.snapshot());
        let board_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, board_view,
            "frame {frame}: the two backends showed the policy different worlds"
        );
        let issued = decide(&domain_view, &mut history, frame as u32);
        if let Some(key) = issued {
            m.key_down(key);
            desk.key_down(key);
            ride.presses += 1;
        }
        let spkr_before = m.bus.spkr;
        let boundary = m.run_frame(400_000);
        assert_eq!(
            desk.run_frame(),
            if boundary == KEYLOOP {
                Boundary::Parked
            } else {
                Boundary::Frame
            },
            "frame {frame}: the front door answered a different boundary than the board"
        );
        assert!(
            boundary == MAIN || boundary == KEYLOOP,
            "frame {frame}: the board left the frame loop at {boundary:#06x}"
        );
        let board_reads = m.bus.spkr - spkr_before;
        ride.spkr_checks += 1;
        assert_eq!(
            desk.frame_spkr_reads(),
            usize::try_from(board_reads).ok(),
            "frame {frame}: the door's speaker figure is not the frame the board strobed"
        );
        ride.bodies += 1;
        ride.field_checks += 1;
        ride.page_checks += 1;
        assert_eq!(
            desk.hires_page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the policy ride's framebuffer is not the board's"
        );
        let diffs = diff_fields(desk.snapshot(), &m.domain_snapshot());
        ride.field_diffs += diffs.len();
        assert!(
            diffs.is_empty(),
            "frame {frame}: the policy made the two backends split on {diffs:?}"
        );
        assert_eq!(
            desk.frames() as usize,
            ride.bodies,
            "frame {frame}: the pacing clock stopped counting frame bodies"
        );
        if board_reads > 0 {
            ride.sounding_frames += 1;
        }
        if desk.snapshot().shells.iter().any(|shell| shell.is_active()) {
            ride.armed_frames += 1;
        }
        if boundary == KEYLOOP {
            ride.lives.push((frame, desk.score(), desk.high_score()));
            if ride.lives.len() >= lives || frame >= frame_cap {
                ride.final_score = desk.score();
                ride.final_high = desk.high_score();
                ride.end_hash = p336_page_hash(desk.hires_page().as_slice());
                break;
            }
            // one parked pass, then the same steer key opens the next life
            assert_eq!(m.run_frame(400_000), KEYLOOP, "a parked pass left the loop");
            assert_eq!(
                desk.run_frame(),
                Boundary::Parked,
                "a parked pass ran a body through the front door"
            );
            ride.page_checks += 1;
            assert_eq!(
                desk.hires_page().as_slice(),
                page_of(&m).as_slice(),
                "the parked framebuffer drifted between two lives"
            );
            m.key_down(P336_STEER_KEY);
            m.step();
            assert!(
                m.run_until(|pc| pc == 0x40DD, 200_000).is_ok(),
                "the reload tail never reached its latch after death {}",
                ride.lives.len()
            );
            assert!(
                m.run_until(|pc| pc == MAIN, 200_000).is_ok(),
                "the restart frame body never began after death {}",
                ride.lives.len()
            );
            m.key_up();
            desk.key_down(P336_STEER_KEY);
            assert_eq!(
                desk.run_frame(),
                Boundary::Frame,
                "the steer key after death {} never restarted the session",
                ride.lives.len()
            );
            ride.bodies += 1;
            ride.page_checks += 1;
            assert_eq!(
                desk.hires_page().as_slice(),
                page_of(&m).as_slice(),
                "the restart frame's framebuffer is not the board's"
            );
            assert_eq!(
                desk.frames() as usize,
                ride.bodies,
                "the restart frame did not count as the one body the board ran"
            );
        }
        frame += 1;
        assert!(
            frame < frame_cap,
            "the policy ride ran {frame_cap} bodies on"
        );
    }
    ride
}

/// ★现读⑤★ the shooting host: how long each life lasts, what it scores, and how
/// much of the ride involved a live shell, a sound, a death.
#[test]
#[ignore]
fn p336_probe_the_policy_front_door() {
    let ride = p336_ride_front_door_with_policy(3, 40_000);
    println!(
        "bodies={} lives={:?} presses={} sounding={} armed={} final_score={} final_high={} end_hash={:#018x}",
        ride.bodies,
        ride.lives,
        ride.presses,
        ride.sounding_frames,
        ride.armed_frames,
        ride.final_score,
        ride.final_high,
        ride.end_hash,
    );
    println!(
        "page_checks={} field_checks={} spkr_checks={} diffs={}",
        ride.page_checks, ride.field_checks, ride.spkr_checks, ride.field_diffs,
    );
}

// ───────────────────────────── witnesses ─────────────────────────────

/// ★冻表★ every release call site of every frame-advancing entry point in the five
/// sabotage crates, as `(file, entry, shape, count)`. Produced by the same census
/// [`p336_probe_the_release_call_sites_of_every_frame_entry`] prints, over
/// [`p336_release_files`] — so the rows are what a release build compiles, not what
/// a `#[cfg(test)]` build happens to reach.
const P336_RELEASE_CALL_ROWS: [(&str, &str, &str, usize); 10] = [
    (
        "frontends/sabotage-native/src/main.rs",
        "run_frame",
        "method",
        9,
    ),
    (
        "frontends/sabotage-wasm/src/lib.rs",
        "run_frame",
        "method",
        6,
    ),
    (
        "games/sabotage-domain/src/front_end.rs",
        "restart_from_press_at_positions",
        "method",
        2,
    ),
    (
        "games/sabotage-domain/src/front_end.rs",
        "tick_positions",
        "method",
        1,
    ),
    ("games/sabotage-domain/src/game.rs", "tick", "method", 1),
    (
        "games/sabotage-domain/src/game.rs",
        "tick_with_screen",
        "free",
        1,
    ),
    (
        "games/sabotage-domain/src/machine_shape.rs",
        "tick_on",
        "method",
        1,
    ),
    (
        "games/sabotage-domain/src/player_policy.rs",
        "tick",
        "method",
        1,
    ),
    (
        "games/sabotage-semantic/src/lib.rs",
        "run_frame",
        "method",
        1,
    ),
    ("games/sabotage/src/lib.rs", "run_frame", "method", 1),
];

/// The frame doors a shipped front end must **not** reach: everything below
/// [`Session::run_frame`], plus the two page-less cores.
const P336_DOORS_BELOW_THE_FRONT_DOOR: [&str; 7] = [
    "tick",
    "tick_on",
    "tick_positions",
    "tick_with_screen",
    "tick_with_policy",
    "update_game",
    "restart_from_press_at_positions",
];

/// The release call sites of [`P336_FRAME_ENTRIES`] across [`P336_CRATES`], as
/// sorted `(file, entry, shape-label)` rows with their counts merged.
fn p336_release_call_rows() -> Vec<((String, String, String), usize)> {
    let mut rows: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for krate in P336_CRATES {
        for (rel, text) in p336_release_files(krate) {
            for name in P336_FRAME_ENTRIES {
                for (_, shape) in p336_call_sites(&text, name) {
                    *rows
                        .entry((rel.clone(), name.to_string(), shape.label()))
                        .or_insert(0) += 1;
                }
            }
        }
    }
    rows.into_iter().collect()
}

/// 【P336·证人③】**issue #1 「Rust Domain 脱离硬件模拟器」§2.2 的正面交账**：正式
/// 运行走的确实是★完整帧推进入口★，page-less 的 `clock::tick` 在 release 编译单元里
/// ★一枚 caller 都没有★——而且这不是"把那枚函数删了所以没人调"的空转：定义仍在
/// release 文本里（它还是 `pub`，给 `clock.rs` 自己的 `#[cfg(test)]` 单测用），
/// 所以"0 caller"是一句可以被证伪的话。
///
/// 三条各自独立：
///
/// * [`P336_RELEASE_CALL_ROWS`] 逐字节相同 ⇒ 帧推进的调用图没有长出新枝。表里只有
///   `tick`/`tick_with_screen`/`tick_on`/`tick_positions` 这几枚★有屏幕模型★的门，
///   和两枚前端各自的 `run_frame`；
/// * page-less 的 `clock::tick`（定义在 `clock.rs`）与 `clock::update_game` 在全部
///   五枚 crate 的 release 文本里★调用 0★，且表里 `tick` 的每一枚调用都是
///   `method`（`self.tick(...)`＝`MachineShape` 那枚全帧门，同名不同物）；
/// * 两枚前端（`main.rs`/`sabotage-wasm` 的 `lib.rs`）对 [`P336_DOORS_BELOW_THE_FRONT_DOOR`]
///   ★一枚都不碰★，只调 `run_frame`（native 9 枚、wasm 6 枚，含各自的
///   `Game::Rom`/`Game::Semantic` 分支）。
///
/// ★【P337a】wasm 那 6 枚的读法（口径要说清，不然这格会被当成"调用图长了一枝"）★：
/// 普查读的是★文件★而不是某一份 feature 配置（`p336_release_text` 只剥 `#[cfg(test)]`，
/// 不剥 `#[cfg(feature = ...)]`）。【P337a】把 `run_cycles` 拆成 oracle／非 oracle 两枚之后，
/// 里面那句 `self.run_frame(max_steps)` 在两档各存在一次，于是★文本里★是 6、
/// ★每一档实际编译进去的★仍是 5。这条证人真正钉的两句在两档都成立：两枚前端只走
/// `run_frame`；page-less 的门在两边都★一枚调用★都没有。
///
/// ★仪器自身的两条教训也钉在这里★：首版把注释喂给了普查（于是把 doc 里的
/// `tick(GunInput)` 读成调用点），又把 `pub fn tick(` 的定义行读成它自己的调用点
/// （于是 `clock.rs` 凭空多出一枚 caller）。两处都在
/// [`p336_release_text`]/[`p336_call_lines`] 里修掉，并各配一枚牙
/// 反证（逐枚清单见 HANDOFF 的 P336 块）。
#[test]
fn no_page_less_frame_tick_has_a_production_caller() {
    let rows = p336_release_call_rows();
    let flat: Vec<(&str, &str, &str, usize)> = rows
        .iter()
        .map(|((file, entry, shape), count)| {
            (file.as_str(), entry.as_str(), shape.as_str(), *count)
        })
        .collect();
    assert_eq!(
        flat,
        P336_RELEASE_CALL_ROWS.to_vec(),
        "the release frame-advance call graph changed shape: {flat:?}"
    );

    let clock = p336_release_text(&p336_read(
        &p336_crates_root()
            .join("games/sabotage-domain")
            .join("src/clock.rs"),
    ));
    let page_less = ["tick", "update_game"];
    for name in page_less {
        assert!(
            !p336_def_lines(&clock, name).is_empty(),
            "{name} stopped existing in release text — the 0-caller claim below would be vacuous"
        );
        let here = p336_call_sites(&clock, name);
        assert!(
            here.is_empty(),
            "the page-less {name} grew a caller inside its own module: {here:?}"
        );
    }
    for (file, entry, shape, _) in P336_RELEASE_CALL_ROWS {
        if entry == "tick" {
            assert_eq!(
                shape, "method",
                "{file} calls the page-less free `tick`, not the full-frame door"
            );
        }
    }

    for front_end in [
        "frontends/sabotage-native/src/main.rs",
        "frontends/sabotage-wasm/src/lib.rs",
    ] {
        let text = p336_release_text(&p336_read(&p336_crates_root().join(front_end)));
        for door in P336_DOORS_BELOW_THE_FRONT_DOOR {
            let sites = p336_call_sites(&text, door);
            assert!(
                sites.is_empty(),
                "{front_end} reaches the door below Session::run_frame: {door} at {sites:?}"
            );
        }
        assert!(
            !p336_call_sites(&text, "run_frame").is_empty(),
            "{front_end} stopped advancing frames through run_frame at all"
        );
    }

    let door = p336_release_text(&p336_read(
        &p336_crates_root()
            .join("games/sabotage-domain")
            .join("src/front_end.rs"),
    ));
    assert!(
        !p336_def_lines(&door, "run_frame").is_empty(),
        "Session lost its run_frame, which is the door both front ends walk"
    );
    for name in page_less {
        assert!(
            p336_call_sites(&door, name).is_empty(),
            "the front-end door itself calls the page-less {name}"
        );
    }
}

/// ★冻表★ the shipped dependency graph of the five sabotage crates, read off their
/// `Cargo.toml` files: `(crate, section, dependency, optional)`.
///
/// ★【P337a】20 行（旧账 18 行）★，两处变动都是【D5】落地本身的形状：
/// * 两枚前端各多一枚 `apple2-render`（显示/发声设施，零 CPU 零总线零 ROM）；
/// * `apple2-machine` / `sabotage` / `sabotage-semantic` 在两枚前端从 `false` 翻成
///   ★`true`★（`optional`）——这一列就是【D5】从"未完成"变成"完成"的那一格。
const P336_DEPENDENCY_ROWS: [(&str, &str, &str, bool); 20] = [
    (
        "frontends/sabotage-native",
        "dependencies",
        "apple2-machine",
        true,
    ),
    (
        "frontends/sabotage-native",
        "dependencies",
        "apple2-native",
        false,
    ),
    (
        "frontends/sabotage-native",
        "dependencies",
        "apple2-render",
        false,
    ),
    ("frontends/sabotage-native", "dependencies", "cpal", true),
    (
        "frontends/sabotage-native",
        "dependencies",
        "sabotage",
        true,
    ),
    (
        "frontends/sabotage-native",
        "dependencies",
        "sabotage-domain",
        false,
    ),
    (
        "frontends/sabotage-native",
        "dependencies",
        "sabotage-semantic",
        true,
    ),
    (
        "frontends/sabotage-wasm",
        "dependencies",
        "apple2-machine",
        true,
    ),
    (
        "frontends/sabotage-wasm",
        "dependencies",
        "apple2-render",
        false,
    ),
    ("frontends/sabotage-wasm", "dependencies", "sabotage", true),
    (
        "frontends/sabotage-wasm",
        "dependencies",
        "sabotage-domain",
        false,
    ),
    (
        "frontends/sabotage-wasm",
        "dependencies",
        "sabotage-semantic",
        true,
    ),
    (
        "frontends/sabotage-wasm",
        "dependencies",
        "wasm-bindgen",
        false,
    ),
    ("games/sabotage", "dependencies", "apple2-machine", false),
    ("games/sabotage", "dev-dependencies", "rr-testkit", false),
    ("games/sabotage", "dev-dependencies", "serde_json", false),
    (
        "games/sabotage-semantic",
        "dependencies",
        "apple2-machine",
        false,
    ),
    (
        "games/sabotage-semantic",
        "dependencies",
        "sabotage-domain",
        false,
    ),
    (
        "games/sabotage-semantic",
        "dev-dependencies",
        "rr-testkit",
        false,
    ),
    (
        "games/sabotage-semantic",
        "dev-dependencies",
        "serde_json",
        false,
    ),
];

/// The two crates whose default feature set still pulls a ROM and a 6502 core into
/// the shipped binary — the item issue #1 §5 leaves open as 【D5】.
const P336_ROM_ORACLE_FRONT_ENDS: [&str; 2] =
    ["frontends/sabotage-native", "frontends/sabotage-wasm"];

/// 【P336·证人④】**D5 的依赖账**，按 reviewer 要求的口径「先说清每个依赖属于游戏执行、
/// 验证 oracle、还是纯显示设施」逐行照登，★不洗白★：
///
/// * `sabotage-domain` 的 `[dependencies]` ★是空的★（表里一枚行都没有）⇒ 游戏执行本体
///   已经不依赖任何 crate，这台 witness 是那句「架构层脱离」唯一的机械凭据；
/// * ★【P337a】改的是这一格★：`apple2-machine`（ROM＋6502 核）、`sabotage`（ROM 适配层）
///   与 `sabotage-semantic`（oracle）在两枚前端都★已经★是 `optional = true`，且都不在
///   `default` 里 ⇒ 「运行时不启模拟器」不再只是"默认后端的选择"，而是★依赖图的性质★。
///   这条 witness 因此翻了一个方向：它现在钉的是★"三枚全在、三枚全 optional"★，
///   少一枚、或者哪一枚被改回必带，都立刻红（`false` 那一格就是旧账的形状）；
/// * 显示/发声设施的归属也照登：两枚前端各带一枚 `apple2-render`，`apple2-native`
///   （窗口/输入壳）在【P337a】之后也只依赖它——见
///   [`the_default_front_end_graph_reaches_the_game_without_a_machine`] 那条走图的 witness；
/// * optional 的 `cpal`（声音设施）照登，以便 §5 说的"先盘点"有一张可对表的底账。
///
/// ★本条只读 `Cargo.toml`★，所以它能证明的是"默认构建不链"，不是"产物里没有"。
/// 后者见同名的走图 witness 与 HANDOFF 里 release 符号表那一格（仍未验的部分照登在那里）。
#[test]
fn the_dependency_ledger_keeps_the_domain_pure_and_names_the_rom_oracle() {
    let mut owned: Vec<(String, String, String, bool)> = Vec::new();
    for krate in P336_CRATES {
        let toml = p336_read(&p336_crates_root().join(krate).join("Cargo.toml"));
        for (section, dep, optional) in p336_dependency_rows(&toml) {
            owned.push((krate.to_string(), section, dep, optional));
        }
    }
    owned.sort();
    let rows: Vec<(&str, &str, &str, bool)> = owned
        .iter()
        .map(|(krate, section, dep, optional)| {
            (krate.as_str(), section.as_str(), dep.as_str(), *optional)
        })
        .collect();
    assert_eq!(
        rows,
        P336_DEPENDENCY_ROWS.to_vec(),
        "the shipped dependency graph changed: {rows:?}"
    );

    let domain_toml = p336_read(
        &p336_crates_root()
            .join("games/sabotage-domain")
            .join("Cargo.toml"),
    );
    let domain_deps: Vec<(String, String, bool)> = p336_dependency_rows(&domain_toml)
        .into_iter()
        .filter(|(section, _, _)| section == "dependencies")
        .collect();
    assert!(
        domain_deps.is_empty(),
        "sabotage-domain grew a runtime dependency: {domain_deps:?} — the crate that is supposed to \
         need nothing but std is the one place 「脱离硬件模拟器」is a fact, so this is not cosmetic"
    );

    for front_end in P336_ROM_ORACLE_FRONT_ENDS {
        let toml = p336_read(&p336_crates_root().join(front_end).join("Cargo.toml"));
        let rows: Vec<(String, bool)> = p336_dependency_rows(&toml)
            .into_iter()
            .filter(|(section, _, _)| section == "dependencies")
            .map(|(_, dep, optional)| (dep, optional))
            .filter(|(dep, _)| {
                matches!(
                    dep.as_str(),
                    "apple2-machine" | "sabotage" | "sabotage-semantic"
                )
            })
            .collect();
        let mut names: Vec<&str> = rows.iter().map(|(dep, _)| dep.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["apple2-machine", "sabotage", "sabotage-semantic"],
            "{front_end}'s oracle set moved — either the machine backends left the crate for good \
             (then say so here and in the ledger, and the `--machine` witnesses go with them) or \
             one of them was added"
        );
        let hard: Vec<&str> = rows
            .iter()
            .filter(|(_, optional)| !*optional)
            .map(|(dep, _)| dep.as_str())
            .collect();
        assert!(
            hard.is_empty(),
            "{front_end} links {hard:?} into its ★default★ graph again — 【D5】 was 「默认不启模拟器」, \
             and the frozen table above would already be red; this is the same fact read as a rule \
             rather than as a row"
        );
    }
}

/// The crates that mean "an emulator is in the process": the 6502 core, the Apple II
/// bus it runs on, the ROM image, and the generated instruction stream that still needs
/// both of the first two.
const P337_MACHINE_CRATES: [&str; 4] = [
    "games/sabotage",
    "games/sabotage-semantic",
    "machine/apple2-machine",
    "machine/mos6502-core",
];

/// The display/sound facilities — everything 【D5】 is ★allowed★ to keep, because a
/// framebuffer and a speaker synthesiser contain no machine to run.
const P337_FACILITY_CRATES: [&str; 2] = ["frontends/apple2-native", "machine/apple2-render"];

/// 【P337·证人④b】**D5 的「依赖图核验」本体**：★走依赖图★，而不是读三枚 `optional`
/// 标记。口径（reviewer 原话的机械形）：「Native/WASM 的默认 Domain backend，运行时
/// 不启动 `apple2-machine`／`mos6502-core`／ROM」——本批把这句话从"默认选了哪个后端"
/// 变成"依赖图能不能走到"，于是它可以被这样钉：
///
/// * ★默认图里 4 枚机器件一枚都到不了★，两枚前端各自可达 3 枚（native：`apple2-native`
///   ＋`apple2-render`＋`sabotage-domain`；wasm：`apple2-render`＋`sabotage-domain`＋
///   外部件不入账），且 `sabotage-domain` 仍在里面（游戏本体可达，"没走到"不是"什么都没链"）；
/// * ★设施件到得了★：`machine/apple2-render` 在默认图里，`apple2-native` 只到 render
///   不到 machine——这条正是走图比读标记强的地方，壳层若偷偷回链 `apple2-machine`，
///   读三枚标记的 witness 一声不响，走图的会红；
/// * ★对照★：同一条走图把 `oracle` 打开，4 枚机器件★全部★到得了。没有这半条，
///   "默认图里没有"可以只因为走图函数压根没走。
///
/// ★本证人只读 `Cargo.toml`★：它钉的是"默认构建不链"。产物层（release 符号表、
/// wasm 二进制里没有 6502 的机器码）见 [`P337_MACHINE_CRATES`] 上方两本台账与
/// HANDOFF 的 P337 块，仍未验的照登不并入完成。
#[test]
fn the_default_front_end_graph_walks_no_machine_but_the_oracle_graph_walks_all_four() {
    for front_end in P336_ROM_ORACLE_FRONT_ENDS {
        let default = p337_reachable(front_end, &[]);
        for machine in P337_MACHINE_CRATES {
            assert!(
                !default.iter().any(|seen| seen == machine),
                "{front_end}'s ★default★ graph reaches {machine}: 【D5】's 「运行时不启模拟器」is a claim \
                 about the linked graph again, not about which engine a flag picks. Reachable set: \
                 {default:?}"
            );
        }
        assert!(
            default.iter().any(|seen| seen == "games/sabotage-domain"),
            "{front_end} no longer reaches the game itself — the walk found nothing, so the \
             「machine absent」assertions above proved nothing: {default:?}"
        );
        assert!(
            default
                .iter()
                .any(|seen| seen == "machine/apple2-render"),
            "{front_end} lost the renderer it still calls (`apple2_render::video`/`audio`): {default:?}"
        );

        let oracle = p337_reachable_with_oracle(front_end);
        for machine in P337_MACHINE_CRATES {
            assert!(
                oracle.iter().any(|seen| seen == machine),
                "the walk no longer reaches {machine} even ★with★ `oracle` on — the control leg is \
                 what tells an empty default set apart from a blind walker: {oracle:?}"
            );
        }

        if front_end == "frontends/sabotage-native" {
            assert_eq!(
                default,
                [
                    "frontends/apple2-native",
                    "games/sabotage-domain",
                    "machine/apple2-render"
                ],
                "the native front end's default graph changed shape"
            );
            assert_eq!(
                oracle.len(),
                7,
                "the oracle graph grew past the machine set this ledger describes"
            );
        } else {
            assert_eq!(
                default,
                ["games/sabotage-domain", "machine/apple2-render"],
                "the wasm front end's default graph changed shape — its module must ship no \
                 emulator, so anything new here is a decision, not a detail"
            );
            assert_eq!(oracle.len(), 6, "the wasm oracle graph grew");
        }
    }
    for facility in P337_FACILITY_CRATES {
        let reached = p337_reachable(facility, &[]);
        for machine in P337_MACHINE_CRATES {
            assert!(
                !reached.iter().any(|seen| seen == machine),
                "{facility} is a ★facility★ (pixels and samples, no machine); reaching {machine} \
                 means the display layer became the back door for 【D5】: {reached:?}"
            );
        }
    }
}

/// 【P336·证人⑤】**D4 §5.1「先盘点双后端到底覆盖了什么」**：把差分电池本身数一遍，
/// 并把★盲区★写进断言，免得这张表被读成"什么都有人比过"。
///
/// 口径（★与旧账不同，故全部重测★）：只看 `sabotage-semantic` 里 `domain_*_tests.rs`
/// 这 ★94★ 个文件（含本批新文件，故 1016 已含本批的证人与 38 枚挂起探针）。
/// ★【P337a】995 ⇒ 996／【P339】996 ⇒ 998／【P367a】件数 ★90 ⇒ 91★ 且 998 ⇒ ★1003★／
/// 【P368a】件数仍是 ★91★、挂起探针仍是 ★37★、六个列总数一字未动，只有枚数 ★1003 ⇒ 1004★★：
/// 【P368a】不是新件，只是往【P367a】那件里再添一枚证人（"瞄闸是另一本账"），所以★自指又断了半条★＝
/// "件数不变"这一条仍然成立，"枚数不变"这一条不成立，照登不藏：
/// 【P337a】多出证人④b（依赖图走查），【P339】多出证人⑥⑦（CI 步骤的工作目录账与它的对照）——
/// 那两批"件数仍是 90、挂起探针仍是 37、下面四列一个都没动"这条自指本身就是"只加了证人、
/// 没动差分"的证据。★【P367a】起这条自指断了，照登★＝本批是一次★真的新件★
/// ＝`domain_score_denomination_tests.rs`（★面额账★，落账那天 5 枚证人），它的行现读
/// `tests=5 ignored=0 page=false snap=true death=true restart=false` ⇒ 只有 `snap` ★37 ⇒ 38★
/// 与 `death` ★35 ⇒ 36★ 两列各 +1，`page`／`restart`／`page_death_restart` 一字未动＝
/// ★【P368a】本件行现读升到 `tests=6 ignored=0 page=false snap=true death=true
/// restart=false`★＝同一把尺子重跑现采，四个布尔列一字未动；本批没新件、没动差分口径，
/// 只是往同一件里多钉一枚证人（差账名册与同账名册）。
/// ★【P369a】起那条"件数不变"的自指又断了★＝本批是一次★真的新件★
/// ＝`domain_death_page_and_park_tests.rs`（★死亡帧的画面账＋停板喂时钟的不动点账★，落账那天
/// ★4★ 枚证人），它的行现读 `tests=4 ignored=0 page=true snap=true death=true restart=false`
/// ⇒ 件数 ★91 ⇒ 92★、枚数 ★1004 ⇒ 1008★、`page` ★26 ⇒ 27★／`snap` ★38 ⇒ 39★／`death` ★36 ⇒ 37★
/// 三列各 +1，而 `restart` ★35★、`page_death_restart` ★17★、挂起探针 ★37★ 一字未动＝本批那四枚
/// 证人★没有一枚★跑重开，也没有一枚动差分口径。
/// ★【P370a】起"件数不变"的自指第三次断开★＝本批是一次★真的新件★
/// ＝`domain_start_key_timing_tests.rs`（★开局那一按的时刻★），它的行现读
/// `tests=4 ignored=0 page=true snap=false death=true restart=false` ⇒ 件数 ★92 ⇒ 93★、
/// 枚数 ★1008 ⇒ 1012★、`page` ★27 ⇒ 28★／`death` ★37 ⇒ 38★ 两列各 +1，而
/// `snap` ★39★／`restart` ★35★／`page_death_restart` ★17★／挂起探针 ★37★ 一字未动＝
/// 本批那四枚证人★没有一枚★比对状态、也没有一枚跑重开（它们只换按键到达的时刻）。
/// ★同批把 `death` 那枚断言的文案改成如实描述★＝本列的判据是文本出现 `awaits_key` 或
/// `KEYLOOP`，而停在按键圈＝★还没死、在等键★，旧文案"files that reach a death"把这一列
/// 说窄了；★这只改文案，判据与枚数一字未动★（列的★定义★仍在上文那几行，没有在这里改）。
/// ★【P371a】起"件数不变"的自指第四次断开★＝本批是一次★真的新件★
/// ＝`domain_bomb_draw_handoff_tests.rs`（★绘制遍的弹壳检查到底会不会自己交人★＝issue #1 §4
/// 验收项⑥的搜索批＋三枚证人），它的行现读
/// `tests=4 ignored=1 page=true snap=true death=true restart=false` ⇒ 件数 ★93 ⇒ 94★、
/// 枚数 ★1012 ⇒ 1016★、挂起探针 ★37 ⇒ 38★（★本批第一次把一枚★搜索探针★计入挂起册★）、
/// `page` ★28 ⇒ 29★／`snap` ★39 ⇒ 40★／`death` ★38 ⇒ 39★ 三列各 +1，而
/// `restart` ★35★／`page_death_restart` ★17★ 一字未动＝本批那三枚证人★没有一枚★跑重开，
/// 也没有一枚动差分口径（它们比的是同一条腿的两趟骑法，不是新的差分面）。
/// 列的定义是★字面串★口径而不是语义口径：`page` ＝文本出现 `hires_page`/`page_of(`/
/// `.page().page()`/`framebuffer`；`snap` ＝出现 `snapshot()`；`death` ＝出现
/// `awaits_key` 或 `KEYLOOP`；`restart` ＝出现 `restart`。
///
/// ★这条口径的两处自指，照登不藏★：①数的是★原始文本★而不是 [`p336_release_text`]，
/// 所以说明文字里一旦写出那两枚属性标记也会被算进账——本文件的 doc 因此刻意回避
/// 它们的写法；②[`p336_battery_rows`] 自己的源码里就带着被数的这两枚标记，于是
/// 995 与 37 里各有★一枚★出自仪器自身。要换口径就连旧账一起换，别在这里悄悄改定义。
///
/// ★由此看清的两个盲区★：只有 29/94 个文件比过 framebuffer，比过状态 40 个，
/// 二者＋死亡＋重开★同时★具备的只有 17 个；★0★ 个文件跑过真正的 WASM 产物（本环境
/// 没有浏览器/node-wasm 运行时），所以 §2.6「Native 与 WASM 一致」在本批只到
/// 「两枚前端共用同一枚 `Session::run_frame`」这一层（见证人③与模块 doc）。
#[test]
fn the_double_backend_battery_census_lists_what_the_differential_compares() {
    let (rows, totals) = p336_battery_rows();
    assert_eq!(rows.len(), totals.files);
    assert_eq!(totals.files, 94, "the battery gained or lost a file");
    assert_eq!(totals.tests, 1016, "the battery's test count moved");
    assert_eq!(
        totals.ignored, 38,
        "the battery's ignored-probe count moved"
    );
    assert_eq!(totals.page, 29, "files that compare a framebuffer");
    assert_eq!(totals.snapshot, 40, "files that compare a DomainSnapshot");
    assert_eq!(
        totals.death, 39,
        "files that reach a death or wait in the key loop"
    );
    assert_eq!(totals.restart, 35, "files that reach a restart");
    assert_eq!(
        totals.page_death_restart, 17,
        "files that compare a framebuffer AND reach a death AND a restart"
    );
    let this = rows
        .iter()
        .find(|row| row.file == "domain_front_door_d4_d5_tests")
        .expect("this module is part of the battery it counts");
    assert!(
        this.page && this.snapshot && this.death && this.restart,
        "this module stopped being the file that compares everything at once: {this:?}"
    );
    assert!(
        !rows.iter().any(|row| row.file.contains("wasm")),
        "the census claims to cover a WASM run it cannot make; if a WASM runtime arrived, this \
         witness and issue #1 §2.6 both need rewriting, not just a new number here"
    );
    assert!(
        totals.page < totals.files,
        "the blind spot this witness exists to name has been closed by accident rather than by \
         a plan: every battery file now compares a framebuffer"
    );
}

/// 【P336·证人①】★D4 §2.1/§2.2/§2.4★：★正式那道门★（`Session`＝两枚前端各自持有的
/// 那个结构体）与 oracle 逐帧对账，走完★开局→一整局→死亡→停板三趟→重开→第二局★，
/// 全程比 ★framebuffer + 全字段快照 + 帧时钟 + `$C030` 声流量★。
///
/// ★实测读数（全部现读后冻）★：第一局 ★1050★ 帧死亡（与
/// `domain_host_position_tests::a_whole_life_rides_on_positions_alone` 的 `DEATH_FRAME`
/// 对上）；比较 ★2034★ 个边界、★2034★ 次 framebuffer、★2033★ 次帧时钟、
/// ★1050★ 次 `$C030`，字段差 ★0★；停板三趟既不跑 body 也不改声流量；第二局
/// ★979★ 帧★自己死掉★（不需要人为掐表）。
///
/// ★两条"观测不是律"的读法★，写在这里免得被读成结论：
/// * `open == restart`（两块开局板面同哈希）＝同一份开局状态的★重复★，
///   不证明重开与开局同码；
/// * `death == parked`（停板期间板面静止）＝ key loop 不跑 body 的★直接★后果，
///   也正是 §2.4 要的「帧间停板后最终板面」的形状——★但它是在★门★这一侧读到的，
///   真机 `$5242 DEC` 那档欠账仍挂着（见 HANDOFF 的 ROM 线）。
///
/// 本局的分数★全 0★（旋钮计划只躲不打），得分通道由证人②与 P87a 的记分 witness 承担。
#[test]
fn the_front_door_rides_a_whole_life_against_the_board_and_parks_restarts_and_rides_again() {
    let ride = p336_ride_front_door(4_000, 4_000);
    assert_eq!(
        ride.death_frame, 1050,
        "the first life no longer dies where it did"
    );
    assert_eq!(ride.life1_frames, 1051);
    assert_eq!(ride.parked_passes, 3);
    assert_eq!(ride.restart_frames, 1);
    assert_eq!(
        ride.life2_frames, 979,
        "the second life no longer ends on its own"
    );
    assert_eq!(ride.boundaries, 2034);
    assert_eq!(ride.page_checks, 2034);
    assert_eq!(ride.clock_checks, 2033);
    assert_eq!(ride.spkr_checks, 1050);
    assert_eq!(ride.field_diffs, 0, "the front door and the oracle split");
    assert_eq!(ride.sounding_frames, 933);
    assert_eq!(ride.fire_frames, 507);
    assert_eq!(
        (ride.death_score, ride.life2_score, ride.high_score),
        (0, 0, 0)
    );

    let seen: [(&str, u64); 7] = [
        ("title", ride.title_hash),
        ("open", ride.open_hash),
        ("life1_mid", ride.life1_mid_hash),
        ("death", ride.death_hash),
        ("parked", ride.parked_hash),
        ("restart", ride.restart_hash),
        ("life2_end", ride.life2_end_hash),
    ];
    let pinned: [(&str, u64); 7] = [
        ("title", 0x6176_f63e_259d_7fb6),
        ("open", 0xc1c2_6b2c_b606_1129),
        ("life1_mid", 0x8a11_176e_c7db_dfdd),
        ("death", 0x63a2_7b7a_98e0_a0c8),
        ("parked", 0x63a2_7b7a_98e0_a0c8),
        ("restart", 0xc1c2_6b2c_b606_1129),
        ("life2_end", 0x9e1e_b25e_38bd_10bf),
    ];
    for ((label, got), (want_label, want)) in seen.into_iter().zip(pinned) {
        assert_eq!(label, want_label);
        assert_eq!(
            got, want,
            "the {label} framebuffer is no longer the pinned page hash"
        );
    }
    assert_eq!(
        ride.death_hash, ride.parked_hash,
        "a parked pass redrew the frame — the key loop is running a body again"
    );
    assert_eq!(
        ride.open_hash, ride.restart_hash,
        "the restart frame no longer draws what the opening frame draws"
    );
}

/// 【P336·证人②】★D4 §2.3/§2.4★：★会开火的那族★（键盘政策＝`next_volley_key` 的
/// 出厂节奏，旋钮恒停）骑同一道门，走★三局到底★：死亡、停板、重开各三次。
///
/// ★实测读数（现读后冻）★：★11,322★ 个帧 body、三局死亡帧
/// ★3198 / 6724 / 11319★、按键 ★11,022★ 次、有声帧 ★10,500★、★天上挂着自家炮弹★
/// 的帧 ★11,082★、framebuffer 比对 ★11,323★ 次、全字段比对 ★11,319★ 次、
/// `$C030` 对账 ★11,319★ 次、字段差 ★0★、收束板面哈希 `0xdc065a005b130e3b`。
///
/// ★这条证人真正的分量★在★声与事件顺序★那一列：`$C030` 的★每帧★增量都要和门自己
/// 报出的 `frame_spkr_reads` 相等，而停板趟不许改动上一枚 body 的数字（证人①里那条）。
/// ★照登的弱处★：这族★三局的分数都是 0★——生存型政策只躲不打，所以 §2.3 的
/// 「得分」在这份样本里只被★比对★（每帧 `score`/`high_score` 都进 `diff_fields`），
/// ★没有被非零值覆盖★；记分账本身仍由 P87a 起的 witness 承担。
#[test]
fn the_shooting_host_rides_three_lives_through_the_front_door() {
    let ride = p336_ride_front_door_with_policy(3, 40_000);
    assert_eq!(ride.bodies, 11_322);
    assert_eq!(
        ride.lives,
        vec![(3198, 0, 0), (6724, 0, 0), (11319, 0, 0)],
        "the shooting host no longer dies on the pinned frames"
    );
    assert_eq!(ride.presses, 11_022);
    assert_eq!(ride.sounding_frames, 10_500);
    assert_eq!(ride.armed_frames, 11_082);
    assert_eq!((ride.final_score, ride.final_high), (0, 0));
    assert_eq!(ride.end_hash, 0xdc06_5a00_5b13_0e3b);
    assert_eq!(ride.page_checks, 11_323);
    assert_eq!(ride.field_checks, 11_319);
    assert_eq!(ride.spkr_checks, 11_319);
    assert_eq!(
        ride.field_diffs, 0,
        "the policy made the two backends split"
    );
    assert_eq!(
        ride.lives.len(),
        3,
        "the ride no longer reaches three deaths"
    );
}

// ─────────────────────── 【P339】CI 步的★工作目录★账 ───────────────────────
//
// 【P338】把实机工装挂上 CI 的那三步（`Install pinned wasm-bindgen CLI` 与两枚
// `Web host witness`）在本地过不了"能不能跑"这一关：本工作区是 aarch64，CI 取的那枚
// `x86_64-unknown-linux-musl` 预编译包在这里根本执行不了（`可执行文件格式错误`）。于是
// 那三步只验到"URL／解包名／版本串形状"就发了出去，`bf935085` 的 CI 当场红在
// `grep … implementations/rust/Cargo.lock`＝rc=2：本 job 已经写了
// `defaults.run.working-directory: implementations/rust`，步骤里再带一次这个前缀，
// 在 CI 里等于找 `implementations/rust/implementations/rust/Cargo.lock`；`set -euo pipefail`
// 让一次赋值的退出码来自命令替换 ⇒ 下载都还没开始就红，后面四步全被 skip。
// 同一条错还有两处（两枚 witness 各带一枚 `cd implementations/rust`）排在它后面没来得及红。
//
// ★这条盲区里真正漏掉的不是那枚二进制，是路径★。二进制在 aarch64 上验不了是事实，但
// "这一步在它当前该在的目录里能不能读到它点名的文件"★完全可以在本地算★——【P338】没人算。
// 下面两枚证人就是把"算一遍"变成常驻账：读★仓库里真实的 workflow 文本★，按缩进层次还原
// 每一枚步骤的★有效工作目录★（步骤级 `working-directory` 覆盖 job 级
// `defaults.run.working-directory`，再按顺序跟随 `cd`），要求每枚步骤点名的相对路径
// ★在它真正运行的那个目录里存在★（或哪儿都不存在，见口径）。
//
// ★口径照登★：这是★行读者★，不是 YAML 解析器（与 [`p337_manifest`] 同族）——只认本仓库
// 这两本 workflow 用到的那几种形状，认不出来时★报错而不是当成通过★（[`p339_audit`] 的
// `Err` 支，证人⑦(c) 钉住）。它也★看不见打错的路径★：哪儿都不存在的路径（`Cargo.lck`）
// 在这里两问皆否 ⇒ 不报——那是编译器与 `cargo test` 的活。这枚仪器钉的是★"路径存在、
// 但相对的不是本步的工作目录"★这一族，【P338】三次踩的全是它。
// 绝对路径（`/tmp/…`）与带 `$`／引号／glob 的记号一律跳过：那要等★运行时★才知道答案。

/// 每次 push 都会跑的两本 workflow。★两本一起审★：写错的相对路径跟哪本在跑没关系。
const P339_WORKFLOWS: [&str; 2] = [".github/workflows/rust.yml", ".github/workflows/pages.yml"];

/// 两本 workflow 必须解析成的形状：（步骤枚数, 带 `run` 的步骤枚数）。
/// ★冻住★就是这枚仪器自己的牙：一个悄悄看不懂格式的读者会读出"零枚步骤⇒零条发现"，
/// 于是把★自己的失效★报成绿灯（【P337a】`p337_reachable` 的 SELF-CHECK 是同一条理由）。
const P339_STEP_COUNTS: [(&str, usize, usize); 2] = [
    (".github/workflows/rust.yml", 15, 13),
    (".github/workflows/pages.yml", 9, 3),
];

/// 同一个事实的两种写法都得见到：`rust.yml` 把它写在★job 级★ `defaults.run` 上，
/// `pages.yml` 把它写在★单枚步骤★上。两半各冻一处，读者才不会只认一种形状就以为都认得。
const P339_RUST_JOB_DEFAULT_CWD: &str = "implementations/rust";
const P339_PAGES_STEP_OVERRIDES: [(&str, &str); 1] =
    [("Build Rust/WASM demo", "implementations/rust")];

/// 一枚步骤：属于哪个 job、叫什么、自己有没有覆盖工作目录、`run` 的正文行。
#[derive(Debug, Clone)]
struct P339Step {
    job: String,
    name: String,
    cwd: Option<String>,
    run: Vec<String>,
}

/// 一条"这一步读的路径不在它的工作目录里"的发现。
#[derive(Debug)]
struct P339Finding {
    file: &'static str,
    job: String,
    kind: &'static str,
    step: String,
    token: String,
    cwd: String,
}

impl P339Finding {
    fn describe(&self) -> String {
        format!(
            "{}: job `{}` step `{}` — {} `{}` (that step runs in `{}`)",
            self.file, self.job, self.step, self.kind, self.token, self.cwd
        )
    }
}

/// 仓库根：本 crate 住在 `implementations/rust/crates/games/sabotage-semantic`。
fn p339_repo_root() -> PathBuf {
    p336_crates_root()
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("crates/ lives three levels below the repository root")
        .to_path_buf()
}

/// 在 `eff` 里 `cd arg` 之后的目录，规整掉空段与 `.`。
fn p339_cd(eff: &str, arg: &str) -> String {
    let parts: Vec<&str> = eff
        .split('/')
        .chain(arg.split('/'))
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    // `..` 只在本仓库的 workflow 里出现过一次（`../_site`，正是 Pages 那次把产物落到
    // 仓库外的事故）。这里保守地停在它前面，让★路径两问★去说话，而不是造一个仓库外的假路径。
    let mut clean: Vec<&str> = Vec::new();
    for part in parts {
        if part == ".." {
            break;
        }
        clean.push(part);
    }
    clean.join("/")
}

/// 一行 shell 里"看起来是仓库相对路径"的记号。跳过：注释行、绝对路径、`-` 开头的选项、
/// URL，以及任何带 `$ * ? " ' { } | = \` ! ; ,` 的记号（那些要等运行时才知道是什么）。
fn p339_path_tokens(line: &str) -> Vec<String> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') {
        return Vec::new();
    }
    trimmed
        .split(|c: char| c.is_whitespace() || ";|&()<>".contains(c))
        .map(|token| token.trim_matches(','))
        .filter(|token| {
            !token.is_empty()
                && token.contains('/')
                && !token.starts_with('-')
                && !token.starts_with('/')
                && !token.contains("://")
                && !token.ends_with(':')
                && !token.chars().any(|c| "$*?\"'{}|=\\`!;,".contains(c))
        })
        .map(str::to_string)
        .collect()
}

/// 行读者：`(job 级默认工作目录, 步骤名册)`。只认本仓库用到的形状，认不全的部分留给
/// [`p339_audit`] 的数量账与证人⑥的冻数抓，而不是在这里静悄悄少读。
fn p339_parse_workflow(text: &str) -> (BTreeMap<String, String>, Vec<P339Step>) {
    let mut job_defaults: BTreeMap<String, String> = BTreeMap::new();
    let mut steps: Vec<P339Step> = Vec::new();
    let mut in_jobs = false;
    let mut in_defaults = false;
    let mut in_steps = false;
    let mut job = String::new();
    let mut current: Option<P339Step> = None;
    let mut run_indent: Option<usize> = None;

    for raw in text.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        let line = raw.trim();

        if indent == 0 {
            if let Some(step) = current.take() {
                steps.push(step);
            }
            in_jobs = line == "jobs:";
            in_defaults = false;
            in_steps = false;
            run_indent = None;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if indent == 2 && line.ends_with(':') && !line.contains(' ') {
            if let Some(step) = current.take() {
                steps.push(step);
            }
            job = line[..line.len() - 1].to_string();
            in_defaults = false;
            in_steps = false;
            run_indent = None;
            continue;
        }
        if indent == 4 {
            if let Some(step) = current.take() {
                steps.push(step);
            }
            run_indent = None;
            in_defaults = line == "defaults:";
            in_steps = line == "steps:";
            continue;
        }
        if in_defaults && line.starts_with("working-directory:") {
            if let Some((_, value)) = line.split_once(':') {
                job_defaults.insert(job.clone(), value.trim().to_string());
            }
            continue;
        }
        if !in_steps {
            continue;
        }
        if indent < 6 {
            if let Some(step) = current.take() {
                steps.push(step);
            }
            in_steps = false;
            continue;
        }
        if let Some(head) = line.strip_prefix("- ") {
            if let Some(step) = current.take() {
                steps.push(step);
            }
            run_indent = None;
            let head = head.trim();
            let mut step = P339Step {
                job: job.clone(),
                name: String::new(),
                cwd: None,
                run: Vec::new(),
            };
            if let Some(rest) = head.strip_prefix("name:") {
                step.name = rest.trim().to_string();
            } else if let Some(rest) = head.strip_prefix("uses:") {
                step.name = format!("uses {}", rest.trim());
            }
            current = Some(step);
            continue;
        }
        let Some(step) = current.as_mut() else {
            continue;
        };
        if let Some(rest) = line.strip_prefix("name:") {
            run_indent = None;
            step.name = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("working-directory:") {
            step.cwd = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("uses:") {
            run_indent = None;
            if step.name.is_empty() {
                step.name = format!("uses {}", rest.trim());
            }
        } else if let Some(rest) = line.strip_prefix("run:") {
            let value = rest.trim();
            if value.starts_with('|') || value.starts_with('>') {
                run_indent = Some(indent);
            } else {
                run_indent = None;
                if !value.is_empty() {
                    step.run.push(value.to_string());
                }
            }
        } else if let Some(block_indent) = run_indent {
            if indent > block_indent {
                step.run.push(line.to_string());
            } else {
                run_indent = None;
            }
        }
    }
    if let Some(step) = current {
        steps.push(step);
    }
    (job_defaults, steps)
}

/// ★规则本体★：给定已解析的 job 级默认目录与步骤名册，逐枚步骤跟随工作目录并找账。
/// 单独成枚是为了让证人⑦的对照能★复用同一条规则★，而不是抄一份规则去测抄的那一份。
fn p339_audit_steps(
    file: &'static str,
    defaults: &BTreeMap<String, String>,
    steps: &[P339Step],
) -> Vec<P339Finding> {
    let root = p339_repo_root();
    let mut findings = Vec::new();
    for step in steps.iter().filter(|step| !step.run.is_empty()) {
        let base = step
            .cwd
            .clone()
            .or_else(|| defaults.get(&step.job).cloned())
            .unwrap_or_default();
        if !base.is_empty() && !root.join(&base).is_dir() {
            findings.push(P339Finding {
                file,
                job: step.job.clone(),
                kind: "working-directory-does-not-exist",
                step: step.name.clone(),
                token: base.clone(),
                cwd: base.clone(),
            });
        }
        let mut eff = base.clone();
        for raw_line in &step.run {
            let line = raw_line.trim_start();
            if let Some(arg) = line.strip_prefix("cd ") {
                let arg = arg.trim();
                if arg.is_empty()
                    || arg.contains('$')
                    || arg.contains('"')
                    || arg.contains('\'')
                    || arg.starts_with('~')
                {
                    findings.push(P339Finding {
                        file,
                        job: step.job.clone(),
                        kind: "cd-the-reader-cannot-follow",
                        step: step.name.clone(),
                        token: arg.to_string(),
                        cwd: eff.clone(),
                    });
                    continue;
                }
                if !root.join(&eff).join(arg).is_dir() {
                    findings.push(P339Finding {
                        file,
                        job: step.job.clone(),
                        kind: "cd-target-missing",
                        step: step.name.clone(),
                        token: arg.to_string(),
                        cwd: eff.clone(),
                    });
                    continue;
                }
                eff = p339_cd(&eff, arg);
                continue;
            }
            for token in p339_path_tokens(line) {
                let under = root.join(&eff).join(&token).exists();
                let at_root = root.join(&token).exists();
                if at_root && !under {
                    findings.push(P339Finding {
                        file,
                        job: step.job.clone(),
                        kind: "path-not-under-step-cwd",
                        step: step.name.clone(),
                        token,
                        cwd: eff.clone(),
                    });
                }
            }
        }
    }
    findings
}

/// 审一本 workflow 的文本：解析 → ★读不懂就 `Err`★ → 交给 [`p339_audit_steps`]。
fn p339_audit(file: &'static str, text: &str) -> Result<Vec<P339Finding>, String> {
    let (defaults, steps) = p339_parse_workflow(text);
    if steps.is_empty() {
        return Err(format!(
            "{file}: parsed zero steps — the reader stopped understanding the format"
        ));
    }
    if steps.iter().all(|step| step.run.is_empty()) {
        return Err(format!(
            "{file}: parsed {} steps but not one `run` block",
            steps.len()
        ));
    }
    Ok(p339_audit_steps(file, &defaults, &steps))
}

/// 读一本 workflow，返回（步骤枚数, 带 `run` 的步骤枚数, 发现明细）。
fn p339_audit_file(file: &'static str) -> (usize, usize, Vec<P339Finding>) {
    let path = p339_repo_root().join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the workflow the repository runs on: {}: {error}",
            path.display()
        )
    });
    let (defaults, steps) = p339_parse_workflow(&text);
    let run_steps = steps.iter().filter(|step| !step.run.is_empty()).count();
    (
        steps.len(),
        run_steps,
        p339_audit_steps(file, &defaults, &steps),
    )
}

/// 【P339·证人⑥】**每一枚 CI 步骤都从它★真正运行的那个目录★里读它点名的路径**。
///
/// 三件事一起钉，缺一不可：①★形状★——两本 workflow 分别解析成 15/9 枚步骤、13/3 枚带
/// `run`，且★job 级★默认目录（`rust.yml`）与★步骤级★覆盖（`pages.yml`）各见到一次；
/// 读不到这些就说明读者自己瞎了，后面的"零条发现"不能算数。②★账★——发现清单必须为空。
/// ③★时机★：本步跑在 CI 的 `Test` 那一步里，排在【P338a】那三步★之前★，所以
/// `bf935085` 那种红下一批会在 `cargo test` 就响，不必等到下载 wasm-bindgen 才发现。
///
/// ★它测不到的★：打错的路径（哪儿都不存在）／`$VAR` 拼出来的路径／运行时才生成的产物
/// （`target/wasm32-…/sabotage_wasm.wasm` 在 `cargo test` 那一步还不存在 ⇒ 两问皆否 ⇒ 不报）。
#[test]
fn every_ci_step_reads_its_paths_from_the_directory_it_runs_in() {
    let mut audited = 0;
    for (file, steps_expected, run_steps_expected) in P339_STEP_COUNTS {
        let (steps, run_steps, findings) = p339_audit_file(file);
        assert_eq!(
            steps, steps_expected,
            "{file}: the step count moved (or the reader lost the shape)"
        );
        assert_eq!(
            run_steps, run_steps_expected,
            "{file}: the number of `run` steps moved"
        );
        assert!(
            findings.is_empty(),
            "{file}: CI steps reading paths outside their working directory:\n{}",
            findings
                .iter()
                .map(P339Finding::describe)
                .collect::<Vec<_>>()
                .join("\n")
        );
        audited += 1;
    }
    assert_eq!(
        audited,
        P339_WORKFLOWS.len(),
        "both workflows must be audited"
    );

    // 同一个事实的两种写法：★job 级★与★步骤级★。只认一种形状的读者会把另一本读成
    // "所有步骤都在仓库根跑"，于是【P338】那一族错有一半听得见、一半听不见。
    let rust_path = p339_repo_root().join(P339_WORKFLOWS[0]);
    let rust_text = std::fs::read_to_string(&rust_path)
        .expect("rust.yml is the workflow this crate's own CI runs in");
    let (rust_defaults, rust_steps) = p339_parse_workflow(&rust_text);
    assert_eq!(
        rust_defaults.get("test").map(String::as_str),
        Some(P339_RUST_JOB_DEFAULT_CWD),
        "rust.yml's job-level default working directory moved; every relative path the witnesses \
         above read is measured against it"
    );
    let rust_overrides: Vec<(&str, String)> = rust_steps
        .iter()
        .filter(|step| step.cwd.is_some())
        .map(|step| (step.name.as_str(), step.cwd.clone().unwrap_or_default()))
        .collect();
    assert!(
        rust_overrides.is_empty(),
        "rust.yml grew a step-level working-directory; check the audit still follows it: {rust_overrides:?}"
    );

    let pages_path = p339_repo_root().join(P339_WORKFLOWS[1]);
    let pages_text = std::fs::read_to_string(&pages_path).expect("pages.yml ships the hosted page");
    let (pages_defaults, pages_steps) = p339_parse_workflow(&pages_text);
    assert!(
        pages_defaults.is_empty(),
        "pages.yml gained a job-level default working-directory; 【P339】 froze it as step-level only: {pages_defaults:?}"
    );
    let seen: Vec<(&str, &str)> = pages_steps
        .iter()
        .filter(|step| step.cwd.is_some())
        .map(|step| (step.name.as_str(), step.cwd.as_deref().unwrap_or_default()))
        .collect();
    assert_eq!(
        seen,
        P339_PAGES_STEP_OVERRIDES.to_vec(),
        "pages.yml's step-level working-directory moved"
    );
}

/// 【P339·证人⑦】**这枚审计自己听得见【P338】那一族错**——对照的那一半。
///
/// 只有证人⑥不够：一条★永远返回空清单★的审计在它面前和好审计一模一样。所以把【P338】
/// 真踩过的两处错按回去，各要求★恰好一条★对应类型的发现：(a) 重复前缀按回★真实文本★
/// （走完整条链：行读者→工作目录→路径两问）；(b) 多余的 `cd` 按回★解析后的步骤★
/// （走 [`p339_audit_steps`]，与真跑同一条规则）；每一次拼接都要求★真的改动过★，
/// 否则对照自己失效也算绿。(c) 管住"读不懂当成通过"：解析不出步骤的文本必须 `Err`。
#[test]
fn the_ci_step_auditor_itself_hears_the_p338_shape() {
    let file = P339_WORKFLOWS[0];
    let path = p339_repo_root().join(file);
    let real = std::fs::read_to_string(&path).expect("rust.yml is readable");

    // (a) 把【P338】那一枚重复前缀按回★真实★文本：同一枚步骤、同一个 job 级工作目录。
    let anchor = "          V=$(grep -A1 '^name = \"wasm-bindgen\"$' Cargo.lock \\\n";
    assert!(
        real.contains(anchor),
        "the 【P338】 anchor line moved inside `Install pinned wasm-bindgen CLI`; the control \
         below would splice nothing and pass for free"
    );
    let broken = anchor.replace(" Cargo.lock ", " implementations/rust/Cargo.lock ");
    assert_ne!(broken, anchor, "the mutation itself became a no-op");
    let spliced = real.replacen(anchor, &broken, 1);
    assert_ne!(spliced, real, "the control mutated nothing");
    let findings = p339_audit(file, &spliced).expect("the spliced text still parses");
    let kinds: Vec<&str> = findings.iter().map(|finding| finding.kind).collect();
    assert_eq!(
        kinds,
        vec!["path-not-under-step-cwd"],
        "a duplicated `implementations/rust/` prefix in a step that already runs there must be \
         heard, once and only once: {findings:?}"
    );
    assert!(
        findings[0].token.ends_with("Cargo.lock"),
        "the finding must name the path the step cannot read: {:?}",
        findings[0]
    );
    assert_eq!(
        findings[0].cwd, P339_RUST_JOB_DEFAULT_CWD,
        "the finding must say which directory the step really runs in"
    );

    // (b) 把两枚 witness 里那枚多余的 `cd` 按回★解析后的步骤★：复用同一条规则。
    let (defaults, mut steps) = p339_parse_workflow(&real);
    let witness = steps
        .iter_mut()
        .find(|step| step.name == "Web host witness (default graph, node)")
        .expect("the default-graph witness step is in rust.yml");
    witness.run.insert(0, "cd implementations/rust".to_string());
    let heard: Vec<&str> = p339_audit_steps(file, &defaults, &steps)
        .iter()
        .map(|finding| finding.kind)
        .collect();
    assert_eq!(
        heard,
        vec!["cd-target-missing"],
        "the bogus `cd implementations/rust` must be heard exactly once — 【P338】's other two \
         sites were this same mistake hidden behind the first one: {heard:?}"
    );

    // (c) 读不懂★必须★是 `Err`：空名册不得读成"没有发现"。
    let blind = p339_audit(file, "name: nothing\njobs:\n  test:\n    steps: []\n");
    assert!(
        blind.is_err(),
        "a workflow that parses to zero steps must never read as clean: {blind:?}"
    );
}
