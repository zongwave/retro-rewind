//! Rule **R-FACE-1** — the attribute-vector handlers' **write face** onto the
//! motion layer.
//!
//! What one handler execution contributes to the *domain* is exactly two fields:
//! the routing byte `$0043+s` and the polar angle `$030F+s` (`s` = slot, and in
//! this model `s < 7`). Which member ran, on which frame, and who selected it
//! stay entirely with the caller: the model only answers *"what does this
//! execution contribute to those two fields"*.
//!
//! Scope of this rule, and only this (specs/gamediff P5c33 ②③④):
//! * `k12`/`k13` write the angle at `$030F + $11` (`$40`/`$C0` by the sign of
//!   `$0F`; `k13` is the mirror), `k16` adds `$80` to the angle at `$030F + $12`,
//!   `k14` writes the same 16-bit no-borrow flag value to `$2B` **and** to
//!   `$030F + $11`;
//! * `k5`/`k6` write the routing byte at `$0043 + $11` (a stream byte), `k15`
//!   read-modify-writes `$0043 + $12` but only when that byte is already negative;
//! * `k0` (the `$AE9D rts` terminator) writes nothing at all;
//! * the target slot comes from the member's **own** index cell — the `$11` side
//!   or the `$12` side, never one unified index;
//! * a write that is not one of these two fields is still **accounted** (the
//!   `$2B` scratch, the zero-page bytes a `$43,x` wrap lands on, the distance
//!   parameter `$0316..$031C` that an out-of-domain index can reach, an angle
//!   index past all of it, anything else). Nothing is dropped silently and
//!   nothing is folded into a slot.
//!
//! What this rule is **not** (all of it is registered as a gap, not a property):
//! * it is not a dispatcher. The table index `Y`, the scan ring and `jmp ($29)`
//!   are not modelled — see the eleventh channel's own disclaimer in `lib.rs`;
//! * the routing byte is an animation-handler routing index (P5b66), **not** a
//!   motion flag, and this crate does not interpret what it selects;
//! * the angle's game meaning (`$40`/`$C0`, `+$80` as a direction) is unevidenced;
//! * **the model is not the only writer of either field.** L3 in
//!   `tests/model_vs_trace.rs` measures the gap (649 matches / 358 mismatches /
//!   17 without a prior) instead of explaining it, so `route`/`angle` hold
//!   "what the modelled handlers contributed", not "what the machine holds";
//! * the angle is deliberately **not** wired into [`crate::Game::request_move`]:
//!   handing it to R-MOVE-1 would mean the model deciding when something moves,
//!   which is R-MOVE-2's empty seat.
//!
//! Evidence: `dd2-rowhandler-live/v1` (1,024 judged handler entries over the
//! three battle tapes `tape_advL4`/`tape_play_l12`/`tape_2p`) for the live leg and
//! `dd2-rowhandler-grid/v1` (14,380 planted contexts, 13,704 reference-machine
//! stores) for the two members the live channel does not exercise (`k14`, `k16`)
//! plus both domain-boundary legs. Every comparison reads the golden's **machine**
//! word (`mcode`), never the producer's model word.
//!
//! Why [`write_face`] restates the store law instead of calling
//! [`crate::rowhandler::store_law`], which already exists one layer down: the
//! eleven members' law reaches its stream bytes through the *record-stream
//! pointer* `$29:$2A`, which on a real tape sits inside the cartridge window — so
//! `store_law` cannot serve a live execution at all without also taking a ROM
//! viewport, i.e. without dragging the tenth channel's machine state into a domain
//! field. This module therefore takes the three stream bytes the execution read as
//! part of the event ("the handler read stream byte 1") and states the write face
//! over them. The arithmetic legs are not re-transcribed: [`sign_value`],
//! [`eor_sign_leg`] and [`no_borrow16`] are the eleventh channel's own public
//! helpers. The two statements are kept from drifting by comparing them point by
//! point wherever the pointer-based one is defined (see L4 in
//! `tests/model_vs_trace.rs`), and both are pinned against the machine, not
//! against each other.
//!
//! Division of labour, so the three layers cannot impersonate each other: the
//! eleventh channel proves the machine semantics of one execution (values, step
//! counts, node paths); **this module** proves the *domain projection* — which
//! store is one of the two fields, on which slot, and what is merely accounted;
//! and `tests/rowhandler_grid.rs` is not re-run here to claim that again.

use crate::domain::EntityTable;
use crate::rowhandler::{eor_sign_leg, no_borrow16, sign_value, Mem, Member};

/// `$0043,x` — the routing byte, one cell per slot.
pub const ROUTE_BASE: u16 = 0x0043;
/// `$030F,x` — the polar angle, one cell per slot (R-MOVE-1 reads this as theta).
pub const ANGLE_BASE: u16 = 0x030f;
/// `$2B` — the re-dispatch scratch `k14` writes alongside the angle.
pub const SCRATCH_2B: u16 = 0x002b;
/// `$0316,x` — the **distance** parameter, seven cells of its own. It is a third
/// field, not an angle index gone wide: it is R-MOVE-1's `d` and its lifetime is
/// the open R-MOVE-2 gap, so this rule names the range and stores nothing there.
pub const DISTANCE_BASE: u16 = 0x0316;
/// The angle array's own band as the handlers can address it: `$030F + index`
/// with an 8-bit index, so the band ends at `$040E`.
pub const ANGLE_BAND_TOP: u16 = ANGLE_BASE + 0x00ff;
/// Zero-page control bytes the planted window keeps, which a `$43,x` wrap can
/// write. `$2B` is excluded because it has its own category (it is `k14`'s job,
/// not an accident of the index), matching `rowhandler::ALIAS_CELLS`, which
/// excludes `$2B`/`$2C` for the same reason.
pub const SCALAR_NEIGHBOURS: [u16; 7] = [0x000f, 0x0010, 0x0011, 0x0012, 0x0029, 0x002a, 0x002c];
/// How many slots the two fields have: the seven-slot entity table, no more.
pub const SLOT_COUNT: usize = EntityTable::COUNT;

/// One of the two motion-layer fields a handler execution can contribute to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Field {
    /// `$0043+s` — routing byte.
    Route,
    /// `$030F+s` — polar angle.
    Angle,
}

impl Field {
    /// The array base this field indexes into.
    pub const fn base(self) -> u16 {
        match self {
            Field::Route => ROUTE_BASE,
            Field::Angle => ANGLE_BASE,
        }
    }

    /// The field's own address for a slot.
    pub const fn address(self, slot: usize) -> u16 {
        self.base() + slot as u16
    }
}

/// A contribution to one of the two fields.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FieldWrite {
    /// Which field.
    pub field: Field,
    /// Slot index, always `< SLOT_COUNT`.
    pub slot: usize,
    /// The byte the handler wrote.
    pub value: u8,
}

/// A store the handler performed that is **not** one of the two fields. Every
/// variant keeps both address and value, so a projection can never lose a write
/// and a differential can still rebuild the `(address, value)` pair it answers for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OffField {
    /// `$2B`: `k14`'s re-dispatch scratch. The same execution also writes the
    /// angle with the same value — one execution, two stores.
    Scratch2B(u8),
    /// The `$43,x` zero-page wrap wrote a planted control byte (`$0F/$10/$11/$12/
    /// $29/$2A/$2C`). Real machine behaviour, and not a motion-layer slot.
    ScalarNeighbour {
        /// The control byte written.
        address: u16,
        /// The byte written.
        value: u8,
    },
    /// `$0316..$031C`: the execution's angle index pointed into the **distance**
    /// parameter instead. That is another field's seven cells (R-MOVE-1's `d`,
    /// R-MOVE-2's open lifetime), so it is named rather than called "an angle past
    /// slot 6" — and it stays out of this rule's two fields. On the seven legal
    /// slots no member ever writes here; only an out-of-domain index sweep does.
    DistanceParameter {
        /// `$030F + index`, which lands inside `$0316..$031C`.
        address: u16,
        /// The byte written.
        value: u8,
    },
    /// An angle index past slot 6 that lands past the distance array too. The
    /// kernel really does get indexed this far (P5b72/P5b73 saw slots 7/12/56 on
    /// the read side), so the address is real — it is just not one of this model's
    /// seven slots, and it stays out.
    IndexPastDomain {
        /// `$030F + index`, uncapped.
        address: u16,
        /// The byte written.
        value: u8,
    },
    /// Anything else the execution wrote. Accounted, never folded into a slot.
    Outside {
        /// The address written.
        address: u16,
        /// The byte written.
        value: u8,
    },
}

/// One store as the model classifies it: a contribution to one of the two
/// fields, or an accounted write outside them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// A contribution to `route`/`angle`.
    Field(FieldWrite),
    /// A write the model accounts without storing.
    Off(OffField),
}

impl Effect {
    /// Classify one store of a handler execution.
    ///
    /// The two fields own disjoint address ranges, so the test is a range check
    /// per field and nothing else: a store either lands inside the seven cells of
    /// a field or it is accounted off-field, and no store can be both.
    pub(crate) fn classify(address: u16, value: u8) -> Effect {
        if address >= ROUTE_BASE && address < ROUTE_BASE + SLOT_COUNT as u16 {
            return Effect::Field(FieldWrite {
                field: Field::Route,
                slot: usize::from(address - ROUTE_BASE),
                value,
            });
        }
        if address >= ANGLE_BASE && address < ANGLE_BASE + SLOT_COUNT as u16 {
            return Effect::Field(FieldWrite {
                field: Field::Angle,
                slot: usize::from(address - ANGLE_BASE),
                value,
            });
        }
        Effect::Off(if address == SCRATCH_2B {
            OffField::Scratch2B(value)
        } else if SCALAR_NEIGHBOURS.contains(&address) {
            OffField::ScalarNeighbour { address, value }
        } else if address >= DISTANCE_BASE && address < DISTANCE_BASE + SLOT_COUNT as u16 {
            OffField::DistanceParameter { address, value }
        } else if address > ANGLE_BASE + SLOT_COUNT as u16 && address <= ANGLE_BAND_TOP {
            OffField::IndexPastDomain { address, value }
        } else {
            OffField::Outside { address, value }
        })
    }

    /// The address the handler wrote. Reconstructing it is what lets a
    /// differential compare the model's contributions against the reference
    /// machine's store word without re-deriving any classification here.
    pub const fn address(&self) -> u16 {
        match self {
            Effect::Field(f) => f.field.address(f.slot),
            Effect::Off(o) => o.address(),
        }
    }

    /// The byte written.
    pub const fn value(&self) -> u8 {
        match self {
            Effect::Field(f) => f.value,
            Effect::Off(o) => o.value(),
        }
    }
}

impl OffField {
    /// The address this off-field write went to.
    pub const fn address(&self) -> u16 {
        match self {
            OffField::Scratch2B(_) => SCRATCH_2B,
            OffField::ScalarNeighbour { address, .. }
            | OffField::DistanceParameter { address, .. }
            | OffField::IndexPastDomain { address, .. }
            | OffField::Outside { address, .. } => *address,
        }
    }

    /// The byte written.
    pub const fn value(&self) -> u8 {
        match self {
            OffField::Scratch2B(v)
            | OffField::ScalarNeighbour { value: v, .. }
            | OffField::DistanceParameter { value: v, .. }
            | OffField::IndexPastDomain { value: v, .. }
            | OffField::Outside { value: v, .. } => *v,
        }
    }
}

/// The write face of one execution: the `(address, value)` pairs it stores, in
/// execution order.
///
/// This is the rule itself, stated once, in domain terms: which of the member's
/// stores happen at all, and where. `stream` is `($29),0..2` — the three bytes the
/// execution read out of the record stream, which the caller supplies because the
/// stream pointer is the tenth channel's state, not domain state (see the module
/// header). Every read except the stream bytes comes out of `window`.
///
/// A differential must not call this to build its expectation: the legs compare
/// its output against the golden's machine word.
pub fn write_face(entry: Member, window: &Mem, stream: &[u8; 3]) -> Vec<(u16, u8)> {
    let rd = |a: u16| window.rd(a);
    let x11 = rd(0x11);
    let x12 = rd(0x12);
    match entry {
        // `$AE9D rts`: the stream's only terminator stores nothing.
        Member::K0 => Vec::new(),
        // `$AF97`: `$0063,$11 ^ $0063,$12 ^ ($29),0` picks the stream leg, and the
        // byte off that leg goes to `$43,$11`.
        Member::K5 => {
            let xored = stream[0] ^ rd(0x0063 + u16::from(x11)) ^ rd(0x0063 + u16::from(x12));
            vec![(zp_route(x11), stream[usize::from(eor_sign_leg(xored))])]
        }
        // `$AFB5`: stream byte 1 straight into `$43,$11`.
        Member::K6 => vec![(zp_route(x11), stream[1])],
        // `$B0AB` / `$B0BE`: the sign of `$0F`, mirrored.
        Member::K12 => vec![(ANGLE_BASE + u16::from(x11), sign_value(rd(0x0f), false))],
        Member::K13 => vec![(ANGLE_BASE + u16::from(x11), sign_value(rd(0x0f), true))],
        // `$B0C9`: one 16-bit no-borrow flag, written twice — the re-dispatch
        // scratch `$2B` and the angle. One execution, two stores.
        Member::K14 => {
            let v = if no_borrow16(window) { 0xc0 } else { 0x40 };
            vec![(SCRATCH_2B, v), (ANGLE_BASE + u16::from(x11), v)]
        }
        // `$B0EE`: read-modify-write of `$43,$12`, and only when that byte already
        // reads as negative — otherwise the member stores nothing at all.
        Member::K15 => {
            let ea = zp_route(x12);
            if rd(ea) & 0x80 == 0 {
                Vec::new()
            } else {
                vec![(ea, stream[1])]
            }
        }
        // `$B0FF`: `$030F,$12 += $80`, 8-bit wrap, no carry anywhere.
        Member::K16 => {
            let ea = ANGLE_BASE + u16::from(x12);
            vec![(ea, rd(ea).wrapping_add(0x80))]
        }
    }
}

/// `$43,x` as the members form it: inside page 0, so a large index wraps onto
/// another zero-page byte instead of leaving the page.
fn zp_route(index: u8) -> u16 {
    u16::from((ROUTE_BASE as u8).wrapping_add(index))
}

/// One handler execution as its caller hands it over. The caller owns the
/// *whether* and the *when*; this type is the whole interface between that
/// decision and the model.
#[derive(Clone, Debug)]
pub enum AttrEvent {
    /// A modelled member ran on this memory window.
    Run {
        /// Which table member ran.
        entry: Member,
        /// The three bytes the execution read at `($29),0..2`, in that order.
        /// Part of the event because a real tape's stream pointer sat in the
        /// cartridge window on every judged row, so these bytes are not reachable
        /// from the RAM window; the caller reads them off its own recording.
        stream: [u8; 3],
        /// The window it ran on, planted by the caller. Which planting rule
        /// applies — the live channel's wrapped `$43,x` cell rule
        /// (`rowhandler::plant_eff`) or the grid's 16-bit one (`plant`) — is a
        /// property of the recording, so it stays with the caller. The two rules
        /// differ exactly at a wrapping index, which is the mistake
        /// `plant_eff`'s own documentation exists to keep visible; the model has
        /// no licence to pick one.
        window: Mem,
    },
    /// A table entry with no witness in this batch: `k1..k4` (arithmetic on
    /// *other* entity arrays) or either `jsr` family. The model refuses it —
    /// contributing nothing and counting one refusal — rather than folding it
    /// onto `k0`, which is the discipline `Member::from_k` enforces one layer
    /// down. No golden covers this leg; it is this crate's own folding rule.
    Unmodeled {
        /// The table index that was named.
        k: u8,
    },
}

/// What one consumed event left behind, in execution order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Applied {
    /// The member that ran.
    pub entry: Member,
    /// Its stores, classified. Empty for `k0`, whose store law is empty.
    pub effects: Vec<Effect>,
}

/// Tally of what the attribute phase has done, so a differential can pin the
/// *shape* of a run and not only its bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FaceCounts {
    /// Events consumed, refused ones included.
    pub events: u32,
    /// Events consumed for a member the batch has no witness for.
    pub refused_entry: u32,
    /// Terminator (`k0`) events consumed: they contribute nothing (L2).
    pub events_k0: u32,
    /// Stores the law produced, in both fields and off them.
    pub stores: u32,
    /// Stores that landed in one of the two fields.
    pub applied: u32,
    /// Field stores that went to `$0043+s`.
    pub applied_route: u32,
    /// Field stores that went to `$030F+s`.
    pub applied_angle: u32,
    /// Off-field stores to `$2B`.
    pub off_scratch2b: u32,
    /// Off-field stores onto a planted control byte through the `$43,x` wrap.
    pub off_scalar_neighbour: u32,
    /// Off-field stores into the distance parameter (`$0316..$031C`), which this
    /// rule names but does not model.
    pub off_distance_parameter: u32,
    /// Off-field angle stores past slot 6, which the model refuses to widen into.
    pub off_index_past_domain: u32,
    /// Off-field stores to any other address.
    pub off_outside: u32,
}

/// The attribute phase's state: the two motion-layer fields, the events queued
/// for the next phase, and the tally.
///
/// Ownership rule that makes this more than a function call: **the only thing
/// that ever writes either field is a store the model derived from a handler
/// execution it was explicitly told about.** An idle phase writes nothing, a
/// refused entry writes nothing, `k0` writes nothing, and a store outside the
/// seven cells is counted instead of widening the table.
#[derive(Clone, Debug, Default)]
pub struct MotionLayer {
    route: [Option<u8>; SLOT_COUNT],
    angle: [Option<u8>; SLOT_COUNT],
    pending: Vec<AttrEvent>,
    counts: FaceCounts,
    last: Vec<Applied>,
}

impl MotionLayer {
    /// The routing byte for a slot as the model holds it, `None` if no modelled
    /// handler has written it yet.
    pub fn route(&self, slot: usize) -> Option<u8> {
        self.route.get(slot).copied().flatten()
    }

    /// The polar angle for a slot as the model holds it. Not the machine's byte:
    /// see the module header on the model not being the only writer.
    pub fn angle(&self, slot: usize) -> Option<u8> {
        self.angle.get(slot).copied().flatten()
    }

    /// Tally so far.
    pub fn counts(&self) -> FaceCounts {
        self.counts
    }

    /// The contributions the last attribute phase produced, in event order.
    /// The differential reads this; the model never does.
    pub fn last_effects(&self) -> &[Applied] {
        &self.last
    }

    /// Hand an execution to the next attribute phase. Order is preserved.
    pub fn queue(&mut self, event: AttrEvent) {
        self.pending.push(event);
    }

    /// The attribute phase: consume every queued execution, classify each store,
    /// and update only the seven cells a store landed inside.
    pub fn run_pending(&mut self) -> Vec<Applied> {
        let mut applied: Vec<Applied> = Vec::new();
        for event in std::mem::take(&mut self.pending) {
            self.counts.events += 1;
            let AttrEvent::Run {
                entry,
                window,
                stream,
            } = event
            else {
                self.counts.refused_entry += 1;
                continue;
            };
            if entry == Member::K0 {
                self.counts.events_k0 += 1;
            }
            let effects: Vec<Effect> = write_face(entry, &window, &stream)
                .into_iter()
                .map(|(address, value)| Effect::classify(address, value))
                .collect();
            for effect in &effects {
                self.counts.stores += 1;
                match *effect {
                    Effect::Field(write) => {
                        self.counts.applied += 1;
                        // `classify` range-checked the address against the field's
                        // own seven cells, so the index is in range by construction.
                        // Indexing rather than `get` is deliberate: if a future edit
                        // ever folds an out-of-range slot into a field, this panics
                        // instead of quietly widening the entity table.
                        match write.field {
                            Field::Route => {
                                self.route[write.slot] = Some(write.value);
                                self.counts.applied_route += 1;
                            }
                            Field::Angle => {
                                self.angle[write.slot] = Some(write.value);
                                self.counts.applied_angle += 1;
                            }
                        }
                    }
                    Effect::Off(off) => match off {
                        OffField::Scratch2B(_) => self.counts.off_scratch2b += 1,
                        OffField::ScalarNeighbour { .. } => self.counts.off_scalar_neighbour += 1,
                        OffField::DistanceParameter { .. } => {
                            self.counts.off_distance_parameter += 1
                        }
                        OffField::IndexPastDomain { .. } => self.counts.off_index_past_domain += 1,
                        OffField::Outside { .. } => self.counts.off_outside += 1,
                    },
                }
            }
            applied.push(Applied { entry, effects });
        }
        self.last = applied.clone();
        applied
    }
}
