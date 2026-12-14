//! Rule **R-DIST-1** — the motion distance parameter is a cell the domain owns.
//!
//! The claim is about the **carrier** of the parameter and nothing else: the
//! model holds one 8-bit byte per slot (`s < 7`), the only thing that changes it
//! is a write event the caller hands over (last write wins, no arithmetic of any
//! kind), and a kernel call *reads* the byte without consuming it. Who writes,
//! when, and with what value stays entirely with the caller — that is the
//! parameter's *timing*, which this crate still does not model and which
//! [`crate::golden_audit::PARAM_LIFECYCLE_ROWS`] /
//! [`crate::golden_audit::DIST_READ_ROWS`] keep open row by row.
//!
//! Evidence (specs/gamediff P5c34 ②③④, band 0 = `tape_play1`, recomputed in
//! `tests/model_vs_trace.rs` from `tapes/trace_play1_v6.jsonl`):
//!
//! * 1623 kernel calls, every one of them answered by the byte the cell held at
//!   that instant, and a read changes nothing: 808 of the 1620 repeat calls had
//!   **no write at all** for their slot in between, and 1458 read the same byte
//!   their slot's previous call read (the difference is writes that rewrote the
//!   value it already held). A model that spent, cleared or decayed the byte on
//!   read would contradict every one of the 1623 calls, not one (P5b71 §2,
//!   P5b72 §1 state the same identity over all kernel entries with zero
//!   exceptions, at the wider range of slots the kernel index reaches);
//! * 879 writes arrive over the same tape, 175 of them changing the byte and 704
//!   rewriting it with the value it already held — an equal rewrite is still an
//!   event and is counted, never treated as nothing having happened;
//! * 640 of those writes land inside a routing-index residency that had already
//!   been written once, and all 640 apply: `R-PARAM-1`'s "load at most once per
//!   residency" is about a load *block* being admitted, not about who is allowed
//!   to write the byte;
//! * the halving station wrote 724 times with only 60 value changes (664 of them
//!   `0 -> 0`), so the byte is not being halved once a frame by anybody either.
//!
//! What this rule is **not**:
//! * it is not a clock. No frame, no beat, no phase-internal decay — a `tick()`
//!   with no events changes nothing at all, which is a leg in its own right;
//! * it is not the motion kernel's input path. [`crate::Game::request_move`]
//!   still takes `d` as an event payload and [`crate::motion`] still treats it as
//!   an input value; nothing here feeds it (P5c34 ④-2: feeding only `d` while the
//!   angle has no write channel on disk would make `(theta, d)` *look* paired,
//!   which is exactly what P5b73 §1 refuted);
//! * it is not the machine's byte for slots it has not been told about: writes and
//!   reads for `slot >= 7` are booked, never folded into `slot % 7`, and no eighth
//!   cell is created;
//! * it does not name a station. A domain event carries `slot` and `value` only —
//!   "who wrote it" is the forensic roster's business and stays in the audit layer
//!   (`crate::golden_audit::kernel_distance_reads`).

use crate::domain::EntityTable;

/// One event on the distance parameter, as its caller hands it over. The caller
/// owns the *whether* and the *when*; this type is the whole interface between
/// that decision and the model.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DistEvent {
    /// The slot's parameter byte became `value`. No station rides along: the rule
    /// is station-agnostic, and a field carrying one would invite the reading
    /// "the model knows who loads the parameter", which it does not.
    Write {
        /// Which slot's byte (the domain is `slot < EntityTable::COUNT`).
        slot: usize,
        /// The byte after the write — what the cell holds from here on.
        value: u8,
    },
    /// The motion kernel read the slot's parameter byte. The model answers with
    /// what the cell held at that instant and consumes nothing.
    KernelRead {
        /// Which slot was read.
        slot: usize,
    },
}

/// What one consumed read answered, in delivery order. The differential reads
/// these; the model never does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Read {
    /// The slot that was read.
    pub slot: usize,
    /// The byte the cell held, or `None` when no write had reached that slot yet.
    pub value: Option<u8>,
}

/// Tally of what the phase has done, so a differential can pin the *shape* of a
/// run and not only its bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DistCounts {
    /// Events consumed, off-domain ones included.
    pub events: u32,
    /// Write events on a modelled slot.
    pub writes: u32,
    /// Writes whose value differed from what the cell held.
    pub writes_value_changing: u32,
    /// Writes that rewrote the byte with the value it already held (P5c34 ②-2).
    pub writes_equal: u32,
    /// Writes for a slot outside the seven, booked rather than folded.
    pub writes_off_domain: u32,
    /// Kernel reads on a modelled slot.
    pub reads: u32,
    /// Reads that found no byte for their slot.
    pub reads_without_cell: u32,
    /// Reads for a slot outside the seven, booked rather than folded.
    pub reads_off_domain: u32,
}

/// The distance phase's state: one byte per slot, the events queued for the next
/// phase, and the tally.
///
/// Ownership rule that makes this a rule rather than a variable: **a write event
/// the caller handed over is the only thing that ever changes a byte.** An idle
/// phase changes nothing, a read changes nothing, an off-domain slot is counted
/// rather than folded in, and a slot nobody has written reads as `None` — never
/// as zero, which is the standing rule that an unmodelled gap may not be
/// implemented by a default (`tests/param_gap.rs` holds the sibling witness).
#[derive(Clone, Debug, Default)]
pub struct DistanceCells {
    distance: [Option<u8>; EntityTable::COUNT],
    pending: Vec<DistEvent>,
    counts: DistCounts,
    last: Vec<Read>,
}

impl DistanceCells {
    /// The byte for a slot as the model holds it, `None` until a write event
    /// reaches that slot. Out-of-domain slots read `None` by the same rule that
    /// keeps them out of the table.
    #[must_use]
    pub fn value(&self, slot: usize) -> Option<u8> {
        self.distance.get(slot).copied().flatten()
    }

    /// Tally so far.
    #[must_use]
    pub fn counts(&self) -> DistCounts {
        self.counts
    }

    /// The answers the last distance phase produced, in event order.
    #[must_use]
    pub fn last_reads(&self) -> &[Read] {
        &self.last
    }

    /// Hand an event to the next distance phase. Order is preserved, and so is
    /// the interleaving of writes and reads inside one phase: a read queued after
    /// a write sees it, which is the whole reason the differential delivers events
    /// along the golden's `@n` line instead of per frame.
    pub fn queue(&mut self, event: DistEvent) {
        self.pending.push(event);
    }

    /// The distance phase: apply every queued write in order and answer every
    /// queued read with the byte the cell holds at that instant.
    pub fn run_pending(&mut self) -> Vec<Read> {
        let mut reads: Vec<Read> = Vec::new();
        for event in std::mem::take(&mut self.pending) {
            self.counts.events += 1;
            match event {
                DistEvent::Write { slot, value } => {
                    let Some(cell) = self.distance.get_mut(slot) else {
                        self.counts.writes_off_domain += 1;
                        continue;
                    };
                    self.counts.writes += 1;
                    if *cell == Some(value) {
                        self.counts.writes_equal += 1;
                    } else {
                        self.counts.writes_value_changing += 1;
                    }
                    *cell = Some(value);
                }
                DistEvent::KernelRead { slot } => {
                    // Two silences, counted apart: a slot the model has no cell
                    // for at all, and a cell nobody has written yet. Folding them
                    // would hide an off-domain call inside a boot-frame read.
                    let Some(held) = self.distance.get(slot) else {
                        self.counts.reads_off_domain += 1;
                        continue;
                    };
                    self.counts.reads += 1;
                    if held.is_none() {
                        self.counts.reads_without_cell += 1;
                    }
                    reads.push(Read { slot, value: *held });
                }
            }
        }
        self.last = reads.clone();
        reads
    }
}
