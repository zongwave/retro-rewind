//! R-PARAM-1 — the motion-distance parameter is loaded once per routing-index
//! residency, not per frame.
//!
//! Evidence (contract `dd2-trace/v3` plus the two forensic batches cited below;
//! see `specs/gamediff/README.md`):
//!
//! * P5b51 §9 — the distance parameter is not recomputed every frame. Each of five
//!   handler initialisation blocks loads it **once**, with its own constant:
//!   `pose7scale_a` 2, `pose7scale_b` 3 (the slide), `knockback` 3,
//!   `slot_init_tail_b` 4, `state72_table` 1.
//! * P5b51 §0.3 / P5b52 §0.3 — a block is admitted exactly when the guard reads
//!   the slot's routing index with bit 7 clear, and the block then sets bit 7.
//! * P5b52 §0.2 — **bit 7 is not an independent flag**, it is the eighth bit of the
//!   routing index byte. Inside the observed bands the bit has no clearing writer at
//!   all (pure clears: bands 0/1/3 = 0, band 2 = one data coincidence with no bit
//!   operator): every observed clear is the side effect of writing a *new* index
//!   byte that happens not to carry bit 7.
//!
//! Those three readings together are why this module has the shape it has:
//!
//! * the residency key is **the routing index, low seven bits** — a slot stays in
//!   one residency while that index is unchanged, and a new index byte means a new
//!   residency;
//! * there is **no clear event and no clear method** here. Re-arming is not a
//!   separate happening: it is what "the handler changed" means. A `clear()` on
//!   this type would model a writer P5b52 looked for and did not find;
//! * the rule is stated on transitions, so the module holds **no clock** — no
//!   frame, no beat, no tick. Nothing in here is wired to [`crate::Game::tick`]:
//!   who dispatches a handler, and when, is R-MOVE-2 and stays unnamed.
//!
//! What this module **does not** cover, so that the shape above is not read as the
//! parameter's whole life: the load is one of at least ten mechanisms the forensic
//! line has pinned for this parameter. A table-driven main load site (value from a
//! ROM table, not a constant), a timer preset that re-loads *inside* one residency
//! (the value the five blocks never load), 27 writes that clear it, and two separate
//! halving machines are all readings on the observed bands with no rule here — they
//! are registered, row by row with tape and criterion, as the open rows of
//! [`crate::golden_audit::PARAM_LIFECYCLE_ROWS`].
//!
//! The absence is therefore a **declared gap, not a default**. Two things make that
//! executable rather than a promise: the module's method surface is pinned
//! ([`crate::golden_audit::PARAM_API`], witnessed in `tests/param_gap.rs`), so
//! adding a clear/decay step here is an edit to a pin and not a silent one; and
//! `tests/param_gap.rs` re-measures the unmodelled events in the very window the
//! golden is read from (54 frame-end changes to zero, 60 value-changing halvings),
//! so nobody can claim the open rows describe an empty set.
//!
//! What this module is *not*: it is not a reimplementation of the guard. The
//! machine checks `$43,x` bit 7 and reaches the block through a dispatch table;
//! modelling the scanner or the jump table would be simulating the 6502, which the
//! crate's standing ruling forbids. The numeric routing index of each block is
//! unsampled today (requirement A-5 of P5c19).
//!
//! What [`HandlerBlock`] therefore stands in for is a **load block** — one handler
//! entry's own load site, named as far as the evidence lets us name it — and *not*
//! a byte value. Two readings of the routing byte make a byte-valued stand-in
//! unsafe, both of them later than this module was first written: the same low
//! seven bits reach different entries on the two scan chains (P5b74 §3, and its
//! `(chain, low-seven-bits)` key is what a future A-5 must be keyed on), and on the
//! page-12 chain routing additionally requires bit 7 to be set — a claim P5b75
//! measured over every observed event and P5b76 then flipped by intervention,
//! though only within a reach of four pinned points on one band and one slot, and
//! only for scan routing rather than for entering the motion kernel. So the grid
//! tests quantify over blocks, never over byte values, and no number in this
//! module may be read as a routing index.

use crate::domain::EntityTable;

/// One evidenced handler initialisation block (P5b51 §9).
///
/// The variants are the five blocks whose load was read inside the observed bands.
/// They are **not** the whole set of handlers, and the numeric routing index of
/// each one is unsampled (A-5). A variant is not a byte value either, so a mapping
/// from a low seven bits to a variant would be unsupported in both directions: see
/// the module docs, P5b74 §3 and P5b75 §1.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum HandlerBlock {
    /// Loads `d = 2` (P5b51 §9).
    Pose7ScaleA,
    /// Loads `d = 3`; this is the slide (P5b51 §9).
    Pose7ScaleB,
    /// Loads `d = 3` (P5b51 §9).
    Knockback,
    /// Loads `d = 4` (P5b51 §9).
    SlotInitTailB,
    /// Loads `d = 1` (P5b51 §9).
    State72Table,
}

impl HandlerBlock {
    /// All five evidenced blocks, in the order P5b51 §9 lists them.
    pub const ALL: [HandlerBlock; 5] = [
        HandlerBlock::Pose7ScaleA,
        HandlerBlock::Pose7ScaleB,
        HandlerBlock::Knockback,
        HandlerBlock::SlotInitTailB,
        HandlerBlock::State72Table,
    ];

    /// The constant this block loads, as read in-band (P5b51 §9).
    ///
    /// **This is a reading of five writers, not a closed set and not a constraint
    /// on any sampled value.** The v3 band's frame-end values of the same
    /// parameter also include `0` (the parameter being cleared/consumed) and `5`,
    /// and no evidenced block loads `5` (open item A-7). The two facts are kept
    /// apart on purpose: [`Self::LOAD_VALUES`] describes *writers*, the sampled
    /// value range describes *what the parameter is seen holding*, and
    /// `specs/gamediff` refuses to let one be read as a bound on the other.
    pub const fn load_d(self) -> u8 {
        match self {
            HandlerBlock::Pose7ScaleA => 2,
            HandlerBlock::Pose7ScaleB => 3,
            HandlerBlock::Knockback => 3,
            HandlerBlock::SlotInitTailB => 4,
            HandlerBlock::State72Table => 1,
        }
    }

    /// The distinct load constants of [`Self::ALL`], ascending: `{1, 2, 3, 4}`.
    /// `3` is loaded by two blocks, so five writers give four values.
    pub const LOAD_VALUES: [u8; 4] = [1, 2, 3, 4];
}

/// The load R-PARAM-1 grants to one slot: which block asked, and the value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ParamLoad {
    /// Slot the residency belongs to.
    pub slot: usize,
    /// Block that was entered.
    pub block: HandlerBlock,
    /// The value the block loads.
    pub d: u8,
}

/// One slot's arm state: the block whose residency the slot is in, if any.
///
/// The option *is* the initialised bit. Consuming it is what "the load already
/// happened in this residency" means, so "at most one load per residency" is a
/// property of the type rather than a rule a caller has to remember.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SlotArm(Option<HandlerBlock>);

impl SlotArm {
    /// Nothing loaded yet: the next entry into any block is a load.
    pub const fn empty() -> Self {
        SlotArm(None)
    }

    /// The block currently armed, if any.
    pub const fn armed(&self) -> Option<HandlerBlock> {
        self.0
    }

    /// Residency test, stated where the rule can be executed rather than only
    /// asserted: two entries share one residency exactly when they name the same
    /// routing index (low seven bits), i.e. the same block. P5b52 §0.2 says the
    /// initialised bit cannot be keyed on bit 7, because no writer was ever seen
    /// clearing it while keeping the index.
    pub fn same_residency(before: Option<HandlerBlock>, after: HandlerBlock) -> bool {
        before == Some(after)
    }

    /// Enter `block`. Returns its load value when the residency changes — first
    /// entry, or entry into a block other than the armed one — and `None` when the
    /// slot is already in that block's residency.
    ///
    /// There is no other way to get a value out of this type, and no way to reset
    /// the arm without naming a different block: see the module docs for why a
    /// clear would be an invented writer.
    pub fn enter(&mut self, block: HandlerBlock) -> Option<u8> {
        if Self::same_residency(self.0, block) {
            return None;
        }
        self.0 = Some(block);
        Some(block.load_d())
    }
}

/// The seven slots' arm states, one per traced slot.
///
/// Slots never share an arm: the routing index is per slot, and the golden reader
/// in `tests/param_lifecycle.rs` sees changes on three slots while four stay
/// untouched the whole band.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ParamArm {
    slots: [SlotArm; EntityTable::COUNT],
}

impl ParamArm {
    /// Every slot unarmed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enter `block` on `slot`, returning the granted [`ParamLoad`] exactly when
    /// the slot's residency changes.
    ///
    /// # Panics
    /// If `slot` is not a traced slot.
    pub fn enter(&mut self, slot: usize, block: HandlerBlock) -> Option<ParamLoad> {
        self.slots[slot]
            .enter(block)
            .map(|d| ParamLoad { slot, block, d })
    }

    /// The block armed on `slot`, if any.
    ///
    /// # Panics
    /// If `slot` is not a traced slot.
    pub fn armed(&self, slot: usize) -> Option<HandlerBlock> {
        self.slots[slot].armed()
    }
}
