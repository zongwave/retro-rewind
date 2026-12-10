//! Reader for the `dd2-state-predicate-grid/v1` golden and its live sibling
//! `dd2-state-predicate-live/v1`.
//!
//! Same instrument as [`crate::predicate_grid`], different routine and a
//! different *shape* of proof. `$B35A`'s answer depends on one 16-bit value, so
//! its grid enumerates all 65,536 of them. `$B394` reads six independent bytes
//! — a 2^48 domain nobody can enumerate — so the producer proves three separate
//! machine-level propositions instead (see `workshop/tools/state_predicate_grid.js`):
//!
//! 1. **separability** (G1): each field swept across all 256 of its values gives
//!    the same carry curve *and the same deciding station* in eight contexts
//!    whose other five fields hold machine-certified passing values;
//! 2. **conjunction** (G5): OR-ing those six machine tables predicts the carry
//!    of 65,536 *random* 48-bit points, and the first rejecting field equals the
//!    field of the station the machine actually answered at — a sampled proof,
//!    and the golden says so;
//! 3. **short-circuit order** (G3/G3b): the station the machine answered at is
//!    the comparison station belonging to that field, per field exactly the set
//!    the disassembly lists, and the stations are strictly ordered in memory.
//!
//! So the claim is "per-field total × conjunction sampled", never "2^48
//! enumerated". This reader keeps the two channels the producer recorded —
//! carry and deciding station — plus a third, the instruction count, and
//! re-checks that the third agrees with the header's static depth model, which
//! catches a corrupted golden rather than re-proving the routine.
//!
//! What this channel cannot prove: when the routine runs, who writes any of the
//! six bytes, or what any of them means. The polarity the golden carries is the
//! machine's (`C = 0` accepted, `C = 1` rejected) and contradicts the JS idiom
//! header comment; the discrepancy is registered in
//! `workshop/evidence/p5c3_state_predicate_grid.md`, not resolved by editing a
//! generated bundle.
use crate::state_pred::{Decider, SlotFields, FIELD_ADDRS};
use std::path::Path;

/// Header: how the points were produced, and the static model the producer
/// published alongside them.
#[derive(Clone, Debug)]
pub struct Head {
    pub contract: String,
    pub routine: String,
    pub routine_name: String,
    pub rom_md5: String,
    /// Field addresses in machine read order.
    pub field_addrs: Vec<String>,
    /// The accepting context every factor sweep was pinned to.
    pub pass_ctx: SlotFields,
    /// Contexts used by the separability gate, and random points by the
    /// conjunction gate — the golden declares its own sampling size.
    pub contexts: usize,
    pub rands: usize,
    pub per_line: usize,
    /// Station offset (`addr − $B394`, two hex digits) → owning field.
    pub decider_field: Vec<(u8, usize)>,
    /// Station an accepted point ends at (`$B3D2`, shared with field 5).
    pub pass_decider: u8,
    /// Static instruction-count model: station offset → steps, short route.
    pub depth_short: Vec<(u8, u8)>,
    pub pass_depth_short: u8,
    /// Field 2's `CMP #$6A`/`BCC` fall-through costs this many extra steps for
    /// stations at or after `$B3BB`.
    pub route_long_from: u8,
    pub route_long_add: u8,
    /// Polarity as the golden states it, kept so a test can quote it.
    pub polarity: String,
}

impl Head {
    /// Which field the recorded station belongs to; unknown station is a
    /// contract change, so callers get `None` and the test fails loudly.
    pub fn field_of(&self, off: u8) -> Option<usize> {
        self.decider_field
            .iter()
            .find(|(o, _)| *o == off)
            .map(|(_, f)| *f)
    }

    fn depth(&self, off: u8) -> Option<u8> {
        self.depth_short
            .iter()
            .find(|(o, _)| *o == off)
            .map(|(_, d)| *d)
    }
}

/// One factor table: what the machine did while a single field ran through all
/// 256 of its values, the other five pinned at the accepting context.
#[derive(Clone, Debug)]
pub struct Factor {
    pub order: usize,
    pub addr: String,
    /// `true` where the machine answered `C = 1` (rejected).
    pub reject: [bool; 256],
    /// Station offset per value.
    pub decider: [u8; 256],
    /// Instruction count per value.
    pub steps: [u8; 256],
}

impl Factor {
    /// Values the machine rejected, ascending.
    pub fn reject_vals(&self) -> Vec<u8> {
        (0..=255u8).filter(|&v| self.reject[v as usize]).collect()
    }

    /// The station set actually observed for this field, in memory order.
    pub fn stations(&self) -> Vec<u16> {
        let mut v: Vec<u16> = self
            .reject
            .iter()
            .enumerate()
            .filter(|(_, r)| **r)
            .map(|(val, _)| {
                Decider::from_offset(self.decider[val])
                    .expect("known station")
                    .addr()
            })
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Station an accepted value of this field ends at.
    pub fn accept_station(&self) -> u8 {
        let v = (0..256)
            .find(|&i| !self.reject[i])
            .expect("field has passing values");
        self.decider[v]
    }
}

/// One random 48-bit point from the conjunction gate.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub v: [u8; 6],
    pub rejected: bool,
    pub decider: u8,
    pub steps: u8,
}

/// The grid: header, six factor tables, sampled points.
#[derive(Clone, Debug)]
pub struct StatePredGrid {
    pub head: Head,
    pub factors: Vec<Factor>,
    pub points: Vec<Point>,
}

impl StatePredGrid {
    pub const FIELDS: usize = 6;

    /// The machine's answer for a factor sweep point, as the model sees it.
    fn sweep_fields(order: usize, val: u8) -> SlotFields {
        SlotFields::sweep(order, val)
    }

    /// Field-by-field divergences: the model's per-field predicate, deciding
    /// station and reject list against the machine's own table.
    pub fn factor_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for f in &self.factors {
            for val in 0..=255u8 {
                let fields = Self::sweep_fields(f.order, val);
                let model = fields.decision();
                let machine_reject = f.reject[val as usize];
                if model.rejected() != machine_reject {
                    bad.push(format!(
                        "field{} {}={val:02x} model rejected={} machine rejected={}",
                        f.order,
                        f.addr,
                        model.rejected(),
                        machine_reject
                    ));
                }
                let want = match model {
                    crate::state_pred::Decision::Accepted => self.head.pass_decider,
                    crate::state_pred::Decision::Rejected(d) => (d.addr() - 0xb394) as u8,
                };
                if want != f.decider[val as usize] {
                    bad.push(format!(
                        "field{} {}={val:02x} model station {want:02x} machine station {:02x}",
                        f.order, f.addr, f.decider[val as usize]
                    ));
                }
                if let Some(off) = Decider::from_offset(f.decider[val as usize]) {
                    if machine_reject && off.field() != f.order {
                        bad.push(format!(
                            "field{} {}={val:02x} answered at station $ {:04x}, which belongs to field {}",
                            f.order,
                            f.addr,
                            off.addr(),
                            off.field()
                        ));
                    }
                }
            }
            if f.stations().len() > 5 {
                bad.push(format!("field{} has an implausible station set", f.order));
            }
        }
        bad
    }

    /// Per-point divergences over the sampled domain: the conjunctive law
    /// (`any field rejects → C = 1`), the short-circuit order (first rejecting
    /// field = field of the answering station) and the polarity.
    pub fn point_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (i, p) in self.points.iter().enumerate() {
            let fields = SlotFields::from_bytes(p.v);
            let model_reject = fields.rejected();
            if model_reject != p.rejected {
                bad.push(format!(
                    "point {i} v={} model rejected={} machine rejected={}",
                    hex6(&p.v),
                    model_reject,
                    p.rejected
                ));
            }
            let first = fields.first_reject();
            let station = Decider::from_offset(p.decider);
            match station {
                None => bad.push(format!(
                    "point {i} carries unknown station {:02x}",
                    p.decider
                )),
                Some(d) => {
                    let machine_first = if p.rejected { Some(d.field()) } else { None };
                    if first != machine_first {
                        bad.push(format!(
                            "point {i} v={} model first-reject {:?} machine station $ {:04x} → field {:?}",
                            hex6(&p.v),
                            first,
                            d.addr(),
                            machine_first
                        ));
                    }
                }
            }
            if let Some(field) = self.head.field_of(p.decider) {
                if p.rejected && first != Some(field) {
                    bad.push(format!("point {i} header map disagrees for station",));
                }
            } else if !(p.decider == self.head.pass_decider && !p.rejected) {
                bad.push(format!(
                    "point {i} station {:02x} not in the header map but rejected={}",
                    p.decider, p.rejected
                ));
            }
        }
        bad
    }

    /// Observed station sets per field, in machine read order.
    pub fn stations_by_field(&self) -> Vec<Vec<u16>> {
        self.factors.iter().map(|f| f.stations()).collect()
    }

    /// Short-circuit layering read out of the golden alone: every station of
    /// field `k` sits below every station of field `k+1`, accepted points end at
    /// the shared station, and only the last field may share it.
    pub fn layering_violations(&self) -> usize {
        let mut bad = 0;
        let stations = self.stations_by_field();
        for w in stations.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            if a.is_empty() || b.is_empty() || a.last() >= b.first() {
                bad += 1;
            }
        }
        for (k, f) in self.factors.iter().enumerate() {
            let shared = f.accept_station() == self.head.pass_decider;
            if !shared {
                bad += 1;
            }
            let ties = f
                .reject
                .iter()
                .enumerate()
                .any(|(v, r)| *r && f.steps[v] == self.head.pass_depth_short);
            if ties && k != Self::FIELDS - 1 {
                bad += 1;
            }
        }
        bad
    }

    /// The producer recorded two clocks (station and instruction count). This
    /// checks the second against the static model published in the header —
    /// golden self-consistency, not a domain claim.
    pub fn depth_channel_mismatches(&self) -> usize {
        let mut bad = 0;
        for f in &self.factors {
            for val in 0..=255u8 {
                let fields = Self::sweep_fields(f.order, val);
                bad += self.depth_check(&fields, f.decider[val as usize], f.steps[val as usize]);
            }
        }
        for p in &self.points {
            bad += self.depth_check(&SlotFields::from_bytes(p.v), p.decider, p.steps);
        }
        bad
    }

    fn depth_check(&self, fields: &SlotFields, off: u8, steps: u8) -> usize {
        let base = match self.head.depth(off) {
            Some(d) => d,
            // A station the header's model does not list is counted by the
            // other gates; nothing to compare an instruction count against.
            None => return 0,
        };
        let long = (fields.f0043 & 0x7f) >= 0x6d && off >= self.head.route_long_from;
        let want = base + if long { self.head.route_long_add } else { 0 };
        usize::from(want != steps)
    }

    /// How many sampled points were decided at a station the long route makes
    /// two steps longer — the witnesses behind `+2` in the header model.
    pub fn route_long_witnesses(&self) -> usize {
        self.points
            .iter()
            .filter(|p| (p.v[2] & 0x7f) >= 0x6d && p.decider >= self.head.route_long_from)
            .count()
    }

    /// Points per field that were rejected *by that field first* — coverage of
    /// each short-circuit stage inside the sampled domain.
    pub fn first_reject_census(&self) -> [usize; Self::FIELDS] {
        let mut c = [0usize; Self::FIELDS];
        for p in &self.points {
            let fields = SlotFields::from_bytes(p.v);
            if let Some(k) = fields.first_reject() {
                c[k] += 1;
            }
        }
        c
    }
}

/// One distinct six-byte vector seen in real play, with how often it appeared.
#[derive(Clone, Copy, Debug)]
pub struct UniqueRecord {
    pub v: [u8; 6],
    pub rejected: bool,
    pub calls: usize,
}

/// Per-tape counts the producer wrote next to the records.
#[derive(Clone, Debug)]
pub struct TapeCount {
    pub name: String,
    pub records: usize,
    pub rejected: usize,
    pub distinct_so_far: usize,
    pub mismatch: usize,
}

/// The live golden: real calls of the routine, recorded on the authentic layer.
#[derive(Clone, Debug)]
pub struct StatePredLive {
    pub contract: String,
    pub rom_md5: String,
    pub grid: String,
    pub records: Vec<UniqueRecord>,
    pub tapes: Vec<TapeCount>,
}

impl StatePredLive {
    /// Total calls implied by the per-tape lines.
    pub fn count_by_tape(&self) -> usize {
        self.tapes.iter().map(|t| t.records).sum()
    }

    /// Rejected calls implied by the per-tape lines.
    pub fn rejected_by_tape(&self) -> usize {
        self.tapes.iter().map(|t| t.rejected).sum()
    }

    /// Divergences against the grid's tables *and* the model, plus the census:
    /// the deduplicated live set must add up to the raw call counts.
    pub fn divergences(&self, grid: &StatePredGrid) -> Vec<String> {
        let mut bad = Vec::new();
        let mut calls = 0usize;
        let mut rejected = 0usize;
        for r in &self.records {
            calls += r.calls;
            if r.rejected {
                rejected += r.calls;
            }
            let fields = SlotFields::from_bytes(r.v);
            if fields.rejected() != r.rejected {
                bad.push(format!(
                    "live {} model rejected={} machine rejected={}",
                    hex6(&r.v),
                    fields.rejected(),
                    r.rejected
                ));
            }
            for (k, f) in grid.factors.iter().enumerate() {
                if f.reject[r.v[k] as usize] != SlotFields::field_rejects(k, r.v[k]) {
                    bad.push(format!(
                        "live {} field{} table/model disagree at {}",
                        hex6(&r.v),
                        k,
                        r.v[k]
                    ));
                }
            }
        }
        if calls != self.count_by_tape() {
            bad.push(format!(
                "deduplicated census {calls} != per-tape total {}",
                self.count_by_tape()
            ));
        }
        if rejected != self.rejected_by_tape() {
            bad.push(format!(
                "deduplicated rejected census {rejected} != per-tape total {}",
                self.rejected_by_tape()
            ));
        }
        if self.tapes.iter().any(|t| t.mismatch != 0) {
            bad.push("a tape recorded malformed B6 records".to_owned());
        }
        bad
    }
}

fn hex6(v: &[u8; 6]) -> String {
    v.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_byte(s: &str, what: &str) -> u8 {
    assert_eq!(
        s.len(),
        2,
        "{what} must be two hex digits in this golden, got {s:?}"
    );
    u8::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: {e}"))
}

fn hex_run(s: &str, per: usize, what: &str) -> Vec<u8> {
    assert_eq!(
        s.len() % (2 * per),
        0,
        "{} run length {} is not a whole number of {per} two-digit records",
        what,
        s.len()
    );
    let n = s.len() / 2;
    let mut out = Vec::with_capacity(n);
    let b = s.as_bytes();
    for i in 0..n {
        let t = std::str::from_utf8(&b[i * 2..i * 2 + 2]).expect("ascii hex run");
        out.push(hex_byte(t, what));
    }
    assert_eq!(out.len(), per * (s.len() / (2 * per)));
    out
}

fn carr_run(s: &str, per: usize, what: &str) -> Vec<bool> {
    assert_eq!(
        s.len(),
        per,
        "{what} run must hold one digit per point, got {} for {per}",
        s.len()
    );
    s.bytes()
        .map(|c| match c {
            b'0' => false,
            b'1' => true,
            _ => panic!("{what} carries a non-binary digit"),
        })
        .collect()
}

fn arr6(v: &serde_json::Value, what: &str) -> [u8; 6] {
    let a = v
        .as_array()
        .unwrap_or_else(|| panic!("{what} must be an array"));
    assert_eq!(a.len(), 6, "{what} must hold six fields");
    let mut out = [0u8; 6];
    for (i, x) in a.iter().enumerate() {
        out[i] = x
            .as_u64()
            .unwrap_or_else(|| panic!("{what}[{i}] is not an integer")) as u8;
    }
    out
}

/// Read the grid golden. Anything malformed is a corrupt golden: panic.
pub fn read_state_pred_grid<P: AsRef<Path>>(path: P) -> StatePredGrid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!(
            "state predicate grid golden {} missing: {e}",
            path.display()
        )
    });
    let mut head: Option<Head> = None;
    let mut factors: Vec<Factor> = Vec::new();
    let mut points: Vec<Point> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                let field_addrs: Vec<String> = v["fields"]
                    .as_array()
                    .expect("head.fields")
                    .iter()
                    .map(|f| f["addr"].as_str().expect("field addr").to_owned())
                    .collect();
                let decider_field: Vec<(u8, usize)> = v["deciderField"]
                    .as_array()
                    .expect("head.deciderField")
                    .iter()
                    .map(|p| {
                        let a = p.as_array().expect("decider pair");
                        (
                            hex_byte(
                                a[0].as_str().expect("station offset"),
                                "head.deciderField[]",
                            ),
                            a[1].as_u64().expect("field index") as usize,
                        )
                    })
                    .collect();
                let dm = &v["depthModel"];
                let depth_short: Vec<(u8, u8)> = dm["short"]
                    .as_object()
                    .expect("depthModel.short")
                    .iter()
                    .map(|(k, d)| {
                        (
                            hex_byte(k, "depthModel.short key"),
                            d.as_u64().expect("steps") as u8,
                        )
                    })
                    .collect();
                head = Some(Head {
                    contract: v["contract"].as_str().expect("head.contract").to_owned(),
                    routine: v["routine"].as_str().expect("head.routine").to_owned(),
                    routine_name: v["routineName"]
                        .as_str()
                        .expect("head.routineName")
                        .to_owned(),
                    rom_md5: v["romMd5"].as_str().expect("head.romMd5").to_owned(),
                    field_addrs,
                    pass_ctx: SlotFields::from_bytes(arr6(&v["passCtx"], "head.passCtx")),
                    contexts: v["contexts"].as_u64().expect("head.contexts") as usize,
                    rands: v["rands"].as_u64().expect("head.rands") as usize,
                    per_line: v["perLine"].as_u64().expect("head.perLine") as usize,
                    decider_field,
                    pass_decider: hex_byte(
                        v["passDecider"].as_str().expect("head.passDecider"),
                        "head.passDecider",
                    ),
                    depth_short,
                    pass_depth_short: dm["passShort"].as_u64().expect("depthModel.passShort") as u8,
                    route_long_from: hex_byte(
                        dm["routeLongFrom"]
                            .as_str()
                            .expect("depthModel.routeLongFrom"),
                        "depthModel.routeLongFrom",
                    ),
                    route_long_add: dm["routeLongAdd"]
                        .as_u64()
                        .expect("depthModel.routeLongAdd")
                        as u8,
                    polarity: v["polarity"].as_str().expect("head.polarity").to_owned(),
                });
            }
            "factor" => {
                let head = head.as_ref().expect("head line must come first");
                let order = v["order"].as_u64().expect("factor.order") as usize;
                assert_eq!(order, factors.len(), "factor tables must arrive in order");
                let bits = carr_run(v["bits"].as_str().expect("factor.bits"), 256, "factor.bits");
                let decider = hex_run(
                    v["decPassCtx"].as_str().expect("factor.decPassCtx"),
                    256,
                    "factor.decPassCtx",
                );
                let steps = hex_run(
                    v["stepsPassCtx"].as_str().expect("factor.stepsPassCtx"),
                    256,
                    "factor.stepsPassCtx",
                );
                let reject_vals: Vec<u8> = v["rejectVals"]
                    .as_array()
                    .expect("factor.rejectVals")
                    .iter()
                    .map(|x| x.as_u64().expect("reject value") as u8)
                    .collect();
                let observed: Vec<u8> = (0..=255u8).filter(|&x| bits[x as usize]).collect();
                assert_eq!(
                    observed, reject_vals,
                    "factor.rejectVals must be exactly the set bits marks"
                );
                for d in &decider {
                    assert!(
                        head.field_of(*d).is_some() || *d == head.pass_decider,
                        "factor carries a station the header does not describe: {d:02x}"
                    );
                }
                factors.push(Factor {
                    order,
                    addr: v["addr"].as_str().expect("factor.addr").to_owned(),
                    reject: bits.try_into().expect("256 carry digits"),
                    decider: decider.try_into().expect("256 stations"),
                    steps: steps.try_into().expect("256 step counts"),
                });
            }
            "s" => {
                let head = head.as_ref().expect("head line must come first");
                let per = head.per_line;
                let vruns = hex_run(v["v"].as_str().expect("s.v"), per * 6, "s.v");
                let cs = carr_run(v["c"].as_str().expect("s.c"), per, "s.c");
                let ds = hex_run(v["d"].as_str().expect("s.d"), per, "s.d");
                let ss = hex_run(v["st"].as_str().expect("s.st"), per, "s.st");
                for i in 0..per {
                    let mut buf = [0u8; 6];
                    buf.copy_from_slice(&vruns[i * 6..i * 6 + 6]);
                    points.push(Point {
                        v: buf,
                        rejected: cs[i],
                        decider: ds[i],
                        steps: ss[i],
                    });
                }
            }
            other => panic!("unknown golden record {other:?}"),
        }
    }
    let head = head.expect("golden carries a head line");
    assert_eq!(
        head.contract, "dd2-state-predicate-grid/v1",
        "unexpected contract"
    );
    assert_eq!(
        head.field_addrs.len(),
        StatePredGrid::FIELDS,
        "the routine reads six fields"
    );
    assert_eq!(
        head.field_addrs,
        FIELD_ADDRS
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        "field addresses must match the machine read order this crate models"
    );
    assert_eq!(factors.len(), StatePredGrid::FIELDS, "six factor tables");
    assert_eq!(
        points.len(),
        head.rands,
        "the golden must carry the number of sampled points it declares"
    );
    StatePredGrid {
        head,
        factors,
        points,
    }
}

/// Read the live golden. Same policy: malformed input panics.
pub fn read_state_pred_live<P: AsRef<Path>>(path: P) -> StatePredLive {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!(
            "state predicate live golden {} missing: {e}",
            path.display()
        )
    });
    let mut contract = String::new();
    let mut rom_md5 = String::new();
    let mut grid = String::new();
    let mut records: Vec<UniqueRecord> = Vec::new();
    let mut tapes: Vec<TapeCount> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                contract = v["contract"].as_str().expect("head.contract").to_owned();
                rom_md5 = v["romMd5"].as_str().expect("head.romMd5").to_owned();
                grid = v["grid"].as_str().expect("head.grid").to_owned();
            }
            "u" => {
                let vs = v["v"].as_str().expect("u.v");
                assert_eq!(vs.len(), 12, "u.v is six two-digit bytes");
                let bytes = hex_run(vs, 6, "u.v");
                let mut buf = [0u8; 6];
                buf.copy_from_slice(&bytes);
                records.push(UniqueRecord {
                    v: buf,
                    rejected: match v["c"].as_u64().expect("u.c must be 0 or 1") {
                        0 => false,
                        1 => true,
                        other => panic!("u.c holds {other}, not a carry bit"),
                    },
                    calls: v["n"].as_u64().expect("u.n") as usize,
                });
            }
            "tape" => tapes.push(TapeCount {
                name: v["name"].as_str().expect("tape.name").to_owned(),
                records: v["records"].as_u64().expect("tape.records") as usize,
                rejected: v["rejected"].as_u64().expect("tape.rejected") as usize,
                distinct_so_far: v["distinctSoFar"].as_u64().expect("tape.distinctSoFar") as usize,
                mismatch: v["mismatch"].as_u64().expect("tape.mismatch") as usize,
            }),
            other => panic!("unknown live record {other:?}"),
        }
    }
    assert_eq!(
        contract, "dd2-state-predicate-live/v1",
        "unexpected live contract"
    );
    let mut seen: Vec<String> = records.iter().map(|r| hex6(&r.v)).collect();
    let sorted = {
        seen.sort();
        seen.len()
    };
    seen.dedup();
    assert_eq!(seen.len(), sorted, "live records must be deduplicated");
    StatePredLive {
        contract,
        rom_md5,
        grid,
        records,
        tapes,
    }
}

/// Locate the grid golden (env override `DD2_STATE_PRED_GRID`, else repo-relative).
pub fn default_state_pred_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_STATE_PRED_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../../../js/games/doubledragon_js/workshop/tapes/dd2_state_predicate_grid_v1.jsonl",
    )
}

/// Locate the live golden (env override `DD2_STATE_PRED_LIVE`, else repo-relative).
pub fn default_state_pred_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_STATE_PRED_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../../../js/games/doubledragon_js/workshop/tapes/dd2_state_predicate_live_v1.jsonl",
    )
}
