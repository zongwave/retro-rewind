//! Regenerate or compare `golden-manifest.sha256.txt`.
//!
//! ```text
//! cargo run --offline -p double-dragon-ii --example regen_golden_manifest -- --write
//! cargo run --offline -p double-dragon-ii --example regen_golden_manifest -- --check
//! ```
//!
//! The generator computes hashes and paths; it never invents a claim. A claim
//! is a sentence about what a file is being used to prove, so it is carried
//! over from the previous manifest verbatim, and a path that has never been in
//! the manifest comes out as `TODO-CLAIM` — which the audit refuses to accept.
//! That is deliberate: re-recording a golden has to be a decision somebody
//! types, names in a commit message, and re-sentsences, never a side effect of
//! running the tests.

use double_dragon_ii::golden_audit::{
    consumed_relative_paths, default_manifest_path, probe_world, Entry, Kind, Manifest, HEADER,
};

const UNAUDITED_NOTE_PLACEHOLDER: &str = "TODO-NOTE";
const CLAIM_PLACEHOLDER: &str = "TODO-CLAIM";

fn main() {
    let mode = std::env::args().nth(1);
    let mode = match mode.as_deref() {
        Some("--write") => Mode::Write,
        Some("--check") => Mode::Check,
        Some(other) => {
            eprintln!("usage: regen_golden_manifest --write | --check (got {other})");
            std::process::exit(2);
        }
        None => {
            eprintln!("usage: regen_golden_manifest --write | --check");
            std::process::exit(2);
        }
    };
    match run(mode) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

enum Mode {
    Write,
    Check,
}

fn run(mode: Mode) -> Result<(), String> {
    let path = default_manifest_path();
    let previous = if path.is_file() {
        Manifest::load(&path)?
    } else {
        println!(
            "note: no manifest at {} yet — every claim will need writing",
            path.display()
        );
        Manifest::default()
    };
    let world = probe_world(&previous)?;

    let consumed = consumed_relative_paths();
    let mut pinned: Vec<Entry> = Vec::new();
    for rel in &consumed {
        let facts = world.files.get(rel).ok_or_else(|| {
            format!("{rel} is read by a channel in this crate but is not on disk — nothing to pin")
        })?;
        let note = previous
            .entry(rel)
            .map(|e| e.note.clone())
            .unwrap_or_else(|| CLAIM_PLACEHOLDER.to_string());
        pinned.push(Entry {
            kind: Kind::Pinned,
            path: rel.clone(),
            sha256: facts.sha256.clone(),
            bytes: Some(facts.bytes),
            note,
        });
    }

    let mut unconsumed: Vec<Entry> = Vec::new();
    for rel in world.files.keys() {
        if consumed.iter().any(|c| c == rel) {
            continue;
        }
        let note = previous
            .entry(rel)
            .filter(|e| e.kind == Kind::Unconsumed)
            .map(|e| e.note.clone())
            .unwrap_or_else(|| UNAUDITED_NOTE_PLACEHOLDER.to_string());
        unconsumed.push(Entry {
            kind: Kind::Unconsumed,
            path: rel.clone(),
            sha256: String::new(),
            bytes: None,
            note,
        });
    }

    // Registered but neither read nor present: a deleted golden. Loud, because
    // dropping it is only right once somebody decided to delete the data.
    let mut dropped = 0;
    for entry in previous.entries() {
        let gone = !world.files.contains_key(&entry.path);
        if gone {
            println!("dropped registration (not on disk): {}", entry.path);
            dropped += 1;
        }
    }

    let fresh = Manifest { pinned, unconsumed };
    let rendered = fresh.render();
    // Count in the body only: the header *documents* the placeholder marker.
    let body = rendered.strip_prefix(HEADER).unwrap_or(&rendered);
    let placeholders =
        body.matches(CLAIM_PLACEHOLDER).count() + body.matches(UNAUDITED_NOTE_PLACEHOLDER).count();

    match mode {
        Mode::Write => {
            std::fs::write(&path, &rendered)
                .map_err(|e| format!("writing {}: {e}", path.display()))?;
            println!(
                "wrote {}: {} pinned, {} registered-unconsumed, {} dropped",
                path.display(),
                fresh.pinned.len(),
                fresh.unconsumed.len(),
                dropped
            );
        }
        Mode::Check => {
            let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
            if on_disk == rendered {
                println!(
                    "manifest up to date: {} pinned, {} registered-unconsumed",
                    fresh.pinned.len(),
                    fresh.unconsumed.len()
                );
            } else {
                println!("manifest is NOT what this data hashes to; run with --write");
                report_drift(&on_disk, &rendered);
                return Err("manifest drift".to_string());
            }
        }
    }
    if placeholders > 0 {
        return Err(format!(
            "{placeholders} placeholder claim(s): write the sentence saying what each file proves, by hand"
        ));
    }
    Ok(())
}

/// Which paths differ, without assuming the two files share a line layout.
fn report_drift(before: &str, after: &str) {
    let keys = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .map(|l| l.to_string())
            .collect()
    };
    let a = keys(before);
    let b = keys(after);
    for line in a.iter().filter(|l| !b.contains(l)) {
        println!("  - {line}");
    }
    for line in b.iter().filter(|l| !a.contains(l)) {
        println!("  + {line}");
    }
}
