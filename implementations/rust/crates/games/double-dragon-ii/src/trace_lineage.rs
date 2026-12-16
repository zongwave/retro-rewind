//! Band-0 trace **lineage**: are the six `tapes/trace_play1*.jsonl` goldens one
//! recorded run observed at increasing field depth, or six runs that happen to
//! look similar?
//!
//! Why the crate cares. Its differentials already join fields across tiers:
//! `tests/param_identity.rs` pairs a `v6` kernel event's `@n` position with the
//! **`v3`** per-frame snapshot, and `tests/index_channel_audit.rs` measures
//! `v6`'s own routing keys against frame-end bytes that `v2`/`v3` publish. Any
//! such join is sound only if the tiers describe the *same* execution. Until
//! P5c60 that premise was prose in the manifest header and nothing else, and two
//! of the six files were not even opened here (`registered-unconsumed`).
//!
//! What this module measures, with no reference to any producer's numbers:
//!
//! * every tier carries 6000 rows and the same `f` column (`f0..f5999`);
//! * within a tier every row carries the identical key set;
//! * the key sets are strictly nested `v1 < v2 < v3 < v4 < v5 = v6`, each step
//!   only **adding** keys;
//! * comparing two tiers cell by cell over the field tree they share gives zero
//!   differences for every pair except those involving `v6`;
//! * `v6` differs from `v5` in 2940 of 162,000 cells, all inside the four event
//!   keys, and after removing a trailing `@<digits>` from each event token the
//!   two files are cell-identical on all 27 keys.
//!
//! What it does **not** buy. Reading a byte is not interpreting it: opening `v4`
//! and `v5` does not sample the routing-index residency key, so
//! [`crate::golden_audit::PARAM_REQUIREMENTS`] rows A-5/A-6 stay `None` and
//! [`crate::golden_audit::AXIS_REQUIREMENTS`] stays all-`None` — a row is retired
//! by reading the payload the row asks for, not by comparing a file against its
//! own superset. Two tiers agreeing is also not a claim about the machine: it is
//! an identity statement about recordings, and a real change in the JS runtime
//! between recordings would show up here as a mismatch, not as a refutation of
//! the model.
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// One golden row kept untyped: every JSON key with its raw value, so the diff
/// cannot be steered by which fields this crate knows how to parse.
pub type RawRow = BTreeMap<String, Value>;

/// The keys whose `;`-separated event tokens carry a `v6` `@n` ordinal.
pub const ORDINAL_KEYS: [&str; 4] = ["mev", "rd", "we", "rw"];

/// Read a trace golden without interpreting any field. A malformed line is an
/// error, never a skipped row: dropping a row silently would shrink the row count
/// that the lineage claim is stated over.
pub fn read_raw_rows<P: AsRef<Path>>(path: P) -> Result<Vec<RawRow>, String> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path:?}: {e}"))?;
    let mut rows = Vec::new();
    for (index, line) in text.lines().filter(|l| !l.is_empty()).enumerate() {
        let value: Value =
            serde_json::from_str(line).map_err(|e| format!("{path:?} line {}: {e}", index + 1))?;
        let object = value
            .as_object()
            .ok_or_else(|| format!("{path:?} line {}: not a JSON object", index + 1))?;
        rows.push(
            object
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        );
    }
    Ok(rows)
}

/// The key set every row of one tier carries. Reported as an error when rows
/// disagree, because "tier X adds three fields" is only a statement about a
/// tier with one field tree.
pub fn field_tree(rows: &[RawRow]) -> Result<Vec<String>, String> {
    let first = rows
        .first()
        .ok_or_else(|| "a tier with no rows has no field tree".to_string())?
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    for (index, row) in rows.iter().enumerate() {
        let keys = row.keys().cloned().collect::<Vec<_>>();
        if keys != first {
            return Err(format!(
                "row {} carries {} field(s), row 0 carries {}: the tier has more than one field tree",
                index + 1,
                keys.len(),
                first.len()
            ));
        }
    }
    Ok(first)
}

/// Drop a trailing `@<digits>` from every token of every [`ORDINAL_KEYS`] field.
/// Returns how many tokens were stripped, which is the anti-vacuity half of the
/// claim: stripping `v6` must remove something and stripping `v5` must remove
/// nothing, or "the only difference is the ordinal" is an artifact of a rewrite
/// that deletes whatever it touches.
pub fn strip_ordinals(rows: &mut [RawRow]) -> usize {
    let mut stripped = 0usize;
    for row in rows {
        for key in ORDINAL_KEYS {
            let Some(Value::String(text)) = row.get_mut(key) else {
                continue;
            };
            if text.is_empty() {
                continue;
            }
            let mut tokens = Vec::new();
            for token in text.split(';') {
                match split_ordinal(token) {
                    Some(payload) => {
                        stripped += 1;
                        tokens.push(payload.to_string());
                    }
                    None => tokens.push(token.to_string()),
                }
            }
            *text = tokens.join(";");
        }
    }
    stripped
}

/// `payload@digits` -> `payload`, and `None` for anything else. Written against
/// the token shape rather than a character class sweep: `@` inside a payload
/// would be kept, so a payload that ever grows an `@` cannot lose bytes here.
fn split_ordinal(token: &str) -> Option<&str> {
    let at = token.rfind('@')?;
    let (payload, ordinal) = (&token[..at], &token[at + 1..]);
    if payload.is_empty() || ordinal.is_empty() || !ordinal.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(payload)
}

/// A cell-by-cell comparison of two tiers over the field tree they share.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TierDiff {
    /// Fields present in both tiers.
    pub shared: usize,
    /// Cells compared: rows x shared fields.
    pub cells: usize,
    /// Cells whose values differ.
    pub mismatch: usize,
    /// Per-field mismatch counts, ascending by field name.
    pub by_key: Vec<(String, usize)>,
    /// First difference found, as `(row, field, lower tier value, higher tier value)`.
    pub first: Option<(usize, String, String, String)>,
}

/// Compare two tiers row by row on the shared field tree. Rows are aligned by
/// position, which is sound only because the caller has already pinned that both
/// tiers carry 6000 rows with an identical `f` column.
#[must_use]
pub fn diff_tiers(lower: &[RawRow], higher: &[RawRow]) -> TierDiff {
    let rows = lower.len().min(higher.len());
    let shared = lower
        .first()
        .map(|row| {
            higher
                .first()
                .map(|other| {
                    row.keys()
                        .filter(|key| other.contains_key(*key))
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let mut out = TierDiff {
        shared: shared.len(),
        cells: rows * shared.len(),
        ..TierDiff::default()
    };
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for index in 0..rows {
        let (a, b) = (&lower[index], &higher[index]);
        for key in &shared {
            let (va, vb) = (&a[key], &b[key]);
            if va != vb {
                out.mismatch += 1;
                *counts.entry(key.clone()).or_default() += 1;
                if out.first.is_none() {
                    out.first = Some((index, key.clone(), va.to_string(), vb.to_string()));
                }
            }
        }
    }
    out.by_key = counts.into_iter().collect();
    out
}
