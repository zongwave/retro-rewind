//! Strict check of every `evidence/<file> sha256 <hex>` citation in this crate.
//!
//! ```text
//! cargo run --offline -p double-dragon-ii --example check_cited_evidence
//! ```
//!
//! Unlike the `tick_axis_audit` leg, this program has **no** exemption list: a cited file
//! that is not on disk is a failure here. That is the form a complete checkout is expected
//! to pass, and the reason it exists as a binary is that a working tree can be older than
//! the evidence it cites — the leg then has to name its exemptions, while this program
//! simply refuses.
//!
//! Exit codes: `0` every citation resolves and hashes equal; `1` at least one finding;
//! `2` usage error.

use double_dragon_ii::golden_audit::{
    cited_evidence_findings, cited_evidence_source_roots, evidence_dir, scan_cited_evidence,
    TickUpstreamArm, TickUpstreamFinding,
};

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    if let Some(arg) = argv.get(1) {
        eprintln!("usage: {} (no options)", argv[0]);
        eprintln!("note: unrecognized argument {arg}");
        std::process::exit(2);
    }
    let roots = cited_evidence_source_roots();
    let scan = scan_cited_evidence(&roots);
    println!(
        "scanned {} source files under {} roots; {} citations, {} evidence files",
        roots
            .iter()
            .map(|root| std::fs::read_dir(root).map_or(0, |d| d.count()))
            .sum::<usize>(),
        roots.len(),
        scan.pins.len(),
        scan.pins
            .iter()
            .map(|pin| pin.file.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
    );
    let findings = cited_evidence_findings(&scan, &[]);
    let mut by_file: std::collections::BTreeMap<&str, &str> = std::collections::BTreeMap::new();
    for pin in &scan.pins {
        by_file.entry(&pin.file).or_insert(&pin.sha256);
    }
    for (file, sha) in by_file {
        println!("  pin {file} sha256 {sha}");
    }
    if findings.is_empty() {
        println!(
            "OK: every citation resolves to the bytes it names under {}",
            evidence_dir().display()
        );
        return;
    }
    let transcription: Vec<&TickUpstreamFinding> = findings
        .iter()
        .filter(|finding| finding.arm() == TickUpstreamArm::Transcription)
        .collect();
    for finding in &transcription {
        match finding {
            TickUpstreamFinding::CitedEvidenceMoved {
                file,
                cited,
                actual,
            } => eprintln!("MOVED      {file}: cited {cited}, disk {actual}"),
            TickUpstreamFinding::CitedEvidenceUnresolvable { file } => {
                eprintln!("UNRESOLVED {file}: not readable from this checkout");
            }
            TickUpstreamFinding::CitedEvidenceDoublePinned { file, shas } => {
                eprintln!("DOUBLE     {file}: cited under {}", shas.join(" / "));
            }
            TickUpstreamFinding::CitedEvidenceCitationTruncated {
                file,
                found_in,
                token,
            } => eprintln!("TRUNCATED  {file}: {found_in} says `{token}` instead of a full sha"),
            other => eprintln!("FINDING    {other:?}"),
        }
    }
    eprintln!(
        "FAIL: {} citation finding(s); re-pin deliberately or correct the sentence that \
         quoted the moved file",
        transcription.len()
    );
    std::process::exit(1);
}
