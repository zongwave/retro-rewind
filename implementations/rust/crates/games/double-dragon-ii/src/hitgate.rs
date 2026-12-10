//! Machine-level law of the enable gate `$B14B..$B20F` (`hit_target_gate_b14b`),
//! as re-implemented in plain Rust and diffed against [`crate::hitgate_grid`].
//!
//! **No `R-*` name belongs to anything in this file.** The gate decides, for one
//! `(attacker $19, target $1A)` pair, whether the hit-record machinery at the
//! call site may write, and it sets up to three record bits while doing so. What
//! those three bits *mean* downstream (which record column consumes bit 0, 1 or
//! 2, and which of the two slots is "the player") is not evidenced: P5b35 traced
//! the four write stations and the arrival conditions, and P5c9 re-executed the
//! decision tree over its whole input domain, but neither names the bits. So
//! this is filter-shaped machine semantics and it never reaches
//! [`crate::Game::tick`].
//!
//! The tree, one statement per control-flow decision (bytes as disassembled in
//! P5b35 §1 and now machine-certified instruction by instruction by P5c9):
//!
//! ```text
//! q     = $04 & 0xf8                       // low three bits cleared, bits 3..7 pass
//! alias = (0x43 + $1A) & 0xff == 0x04      // zero page,X wraps onto $04 itself
//! h43   = if alias { q } else { $43[$1A] } // read AFTER the store above
//! $1A < 4  =>  player side, else enemy side               // cpx #$04, no bit 7
//!
//! enemy  h43 & 0x7f == 0x6f | 0x66   =>  common tail           (bypass)
//!        p44a & 0x7f == $19           =>  SEC stub             (self target)
//!        cat[p44a & 0x7f] == cat[$19] and that == 2 => SEC stub
//!        (only the p44a leg is masked: `$19` indexes the table raw)
//!        $0034 bit 7 clear            =>  common tail
//!        $0034 bit 6 set              =>  common tail
//!        $19 >= 2                     =>  skip the P/P lock
//!        $19 < 2 and p44a & 0x7f < 2  =>  SEC stub
//!        $03E0[$19] != $1A            =>  common tail
//!        $03EE[$19] == $03C1[$1A]     =>  SEC exit
//! tail   (q & 0xa0) == 0xa0 => q |= 1 ; (q & 0x60) == 0x60 => q |= 2
//!        q & 7 == 0 => SEC else CLC
//!
//! player (q & 0x90) == 0x90 and forward map inconsistent => q |= 4
//!        (q & 0x60) == 0x60 and reverse map inconsistent  => q |= 2
//!        q & 7 == 0 => SEC else CLC
//! ```
//!
//! "map inconsistent" is a *pair* of tests read in order, and the order is part
//! of the law: `$03E0[owner] != other` short-circuits to "inconsistent" without
//! ever consulting the epoch, while an equal target still has to survive
//! `$03EE[owner] == $03C1[other]` — i.e. the recorded target is unchanged *and*
//! the target slot was not recycled. Forward direction is `$1A -> $19` on the
//! player side, reverse is `$19 -> $1A`; the enemy side's gate 5 reads the same
//! triple the other way round ([`Gate::fwd_leg`] and [`Gate::rev_leg`], each of
//! which hands back `(target_ok, epoch_ok)` separately for exactly this reason).
//!
//! Two shapes here are easy to model wrong and both are machine-checked by
//! [`crate::hitgate_grid`] rather than inferred:
//! * the three exits differ in *where* they sit, so `carry` is not an
//!   independent output — the SEC stub returns before any bit station, hence
//!   [`invariant`]: carry set if and only if the exit `$04 & 7 == 0`;
//! * `lda $43,X` is zero-page indexed, so for `$1A = $C1` the animation byte and
//!   `$04` are the *same cell*, and the routine already rewrote it two
//!   instructions earlier. Reading the planted byte instead of the stored one
//!   inverts that point (P5c9 §4);
//! * the two category-table reads are **not** symmetric: the partner leg masks
//!   (`AND #$7f` before `TAY`) while `ldx $19` / `cmp $AD93,X` indexes raw, so
//!   `$19 = $80` reads `$AE13`. Masking both legs agrees with the machine on every
//!   point with `$19 < $80` and disagrees on 1,998 of the C layer's points — the
//!   kind of bug a sampled band cannot see (P5c9).

/// Routine entry — the single real call site is `jsr $B14B`.
pub const ENTRY: u16 = 0xb14b;
/// Span, the SEC stub below it, and the two in-span exits.
pub const SPAN_LO: u16 = 0xb14b;
pub const SPAN_HI: u16 = 0xb210;
pub const STUB: u16 = 0xb149;
pub const EXIT_CLC: u16 = 0xb20c;
pub const EXIT_SEC: u16 = 0xb20e;
/// ROM category table. Only indices 0..=7 are table; above that the reads land
/// on code bytes and carry no meaning (the golden registers them as pinned
/// addresses only).
pub const CAT_TABLE: u16 = 0xad93;
/// The two animation bytes that bypass the whole enemy gate.
pub const BYPASS: [u8; 2] = [0x6f, 0x66];
/// Category value that turns "same kind" into a refusal.
pub const SAME_KIND_REFUSES: u8 = 2;
/// Zero page, and the slot pair the routine reads them from.
pub const ZP_STATE: u8 = 0x04;
pub const ZP_SLOT_A: u8 = 0x19;
pub const ZP_SLOT_B: u8 = 0x1a;
pub const ZP_ANIM: u8 = 0x43;
pub const AB_PARTNER: u16 = 0x044a;
pub const ZP_MODE: u8 = 0x0034;
pub const AB_MAP: u16 = 0x03e0;
pub const AB_EPOCH_SEEN: u16 = 0x03ee;
pub const AB_EPOCH_SLOT: u16 = 0x03c1;
/// Number of player slots; `$1A >= 4` is "enemy", nothing else about the byte
/// participates (P5c9 G3 over all 256 values).
pub const PLAYER_SLOTS: u8 = 4;
/// Bit stations. The names say which mask qualifies the write, not what the bit
/// means downstream.
pub mod bits {
    /// Enemy common tail, qualified by `(q & 0xa0) == 0xa0`.
    pub const TAIL_A: u8 = 1;
    /// Enemy common tail *and* player reverse leg, qualified by `(q & 0x60) == 0x60`.
    pub const TAIL_B: u8 = 2;
    /// Player forward leg, qualified by `(q & 0x90) == 0x90`.
    pub const SELF_HIT: u8 = 4;
    /// Bits the routine clears on entry and never touches again.
    pub const CLEARED: u8 = 0x07;
    pub const PASSTHROUGH: u8 = 0xf8;
}

/// Which of the three `RTS` points the routine left through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// `$B149` — the SEC stub that belongs to the *previous* routine, below the
    /// span. Reached by the three refusal gates.
    Stub,
    /// `$B20C` — clear carry.
    Clc,
    /// `$B20E` — set carry.
    Sec,
}

impl Exit {
    /// As the golden encodes it (`head.codeRule`).
    pub fn code(self) -> u8 {
        match self {
            Exit::Stub => 0,
            Exit::Clc => 1,
            Exit::Sec => 2,
        }
    }
    pub fn from_code(v: u8) -> Option<Exit> {
        match v {
            0 => Some(Exit::Stub),
            1 => Some(Exit::Clc),
            2 => Some(Exit::Sec),
            _ => None,
        }
    }
    pub fn carry(self) -> bool {
        !matches!(self, Exit::Clc)
    }
    /// Address of the `RTS` itself, i.e. what the machine had in `PC` last.
    pub fn rts(self) -> u16 {
        match self {
            Exit::Stub => STUB + 1,
            Exit::Clc => EXIT_CLC + 1,
            Exit::Sec => EXIT_SEC + 1,
        }
    }
}

/// Everything the routine can read, already reduced to the values *in memory
/// after the whole context was planted* — the same convention the producer uses
/// ([`crate::hitgate_grid`]), which is what makes address aliases part of the
/// input instead of part of the disagreement.
#[derive(Clone, Copy, Debug)]
pub struct Gate<'a> {
    /// `$04` on entry.
    pub s04: u8,
    /// `$19`: the "self"/owner slot of the pair.
    pub s19: u8,
    /// `$1A`: the other slot; `< 4` selects the player side.
    pub s1a: u8,
    /// `$43[$1A]`: animation byte of the other slot, wrapped zero page.
    pub h43: u8,
    /// `$044A[$1A]`: partner record byte, raw (bit 7 is masked at use, not here).
    pub p44a: u8,
    /// `$0034`: mode byte; only bits 7 and 6 are read (`BIT` sets `Z` too, but no
    /// branch consumes it — P5c9 G6).
    pub m34: u8,
    /// `$03E0[$19]`, `$03EE[$19]`, `$03C1[$19]`.
    pub e19: u8,
    pub ee19: u8,
    pub c119: u8,
    /// `$03E0[$1A]`, `$03EE[$1A]`, `$03C1[$1A]`.
    pub e1a: u8,
    pub ee1a: u8,
    pub c11a: u8,
    /// The category table window, indexable over all 256 raw indices.
    pub cat: &'a [u8],
}

impl<'a> Gate<'a> {
    /// Partner leg: `$044A,X` is read with `AND #$7f` and *then* `TAY`, so the
    /// table index is already masked — `cat[v & 0x7f]`.
    pub fn cat_of_partner(&self, v: u8) -> u8 {
        self.cat_at(u16::from(v & 0x7f))
    }
    /// Slot leg: `ldx $19` / `cmp $AD93,X` is absolute indexed with **no mask**
    /// anywhere near it, so `$19 = $80` really does read `$AE13`, not `$AD93`.
    ///
    /// This is the one asymmetry in the two table reads, and the C layer (which
    /// sweeps `$19` over all 256 against a partner sweep) is its witness: a model
    /// that masks both legs disagrees with the machine on 1,998 of those points.
    pub fn cat_of_slot(&self, v: u8) -> u8 {
        self.cat_at(u16::from(v))
    }
    /// Byte at `$AD93 + index`. The golden commits `$A000..$C000`, so all 256
    /// indices of either leg are inside the same committed window.
    fn cat_at(&self, index: u16) -> u8 {
        let i = usize::from(index);
        if i < self.cat.len() {
            self.cat[i]
        } else {
            0
        }
    }
    /// Forward map leg `$03E0[$1A] -> $19`, as the machine tests it: target slot
    /// number **first**, epoch only afterwards.
    ///
    /// The pair `(target_ok, epoch_ok)` is deliberately not collapsed into one
    /// "consistent" boolean. `AND`-ing them loses the second test's node: with a
    /// matching target and a stale epoch the machine still executes `$B1D5`, and a
    /// model that reports "inconsistent" from the target alone never visits it —
    /// four instructions of path that the Tp layer counts (P5c9).
    pub fn fwd_leg(&self) -> (bool, bool) {
        (self.e1a == self.s19, self.ee1a == self.c119)
    }
    /// Reverse map leg `$03E0[$19] -> $1A`, staged the same way (the player side's
    /// W4 leg and the enemy side's gate 5 both read this direction).
    pub fn rev_leg(&self) -> (bool, bool) {
        (self.e19 == self.s1a, self.ee19 == self.c11a)
    }
}

/// What one execution leaves behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// Which `RTS` was taken.
    pub exit: Exit,
    /// `$04` on exit.
    pub s04: u8,
    /// Return carry — a function of `exit`, see [`invariant`].
    pub carry: bool,
    /// Instructions executed, including the `RTS`.
    pub steps: u8,
    /// Node addresses visited, in order (the producer folds the machine's raw PC
    /// stream to the same sequence, so paths are comparable point by point).
    pub visits: Vec<u16>,
}

/// The claim that holds over every point of the golden: carry is set exactly
/// when the exit byte has no low bits left, because the only carry-setting exit
/// that can leave bits set is a tail exit, and every tail exit tests `q & 7`.
pub fn invariant(v: &Verdict) -> bool {
    v.carry == ((v.s04 & bits::CLEARED) == 0)
}

/// Node sizes, as disassembled (instruction count per decision block).
pub const N_CLEAR: u16 = 0xb14b;
pub const N_SIDE: u16 = 0xb151;
pub const N_E_BYPASS_A: u16 = 0xb157;
pub const N_E_BYPASS_B: u16 = 0xb161;
pub const N_E_SELF: u16 = 0xb165;
pub const N_E_KIND_A: u16 = 0xb16e;
pub const N_E_KIND_B: u16 = 0xb179;
pub const N_E_MODE_N: u16 = 0xb17d;
pub const N_E_MODE_V: u16 = 0xb182;
pub const N_E_LOCK_A: u16 = 0xb184;
pub const N_E_LOCK_B: u16 = 0xb188;
pub const N_E_MAP_A: u16 = 0xb18c;
pub const N_E_MAP_B: u16 = 0xb195;
pub const N_TAIL_A: u16 = 0xb19f;
pub const N_WB0: u16 = 0xb1a7;
pub const N_TAIL_B: u16 = 0xb1ad;
pub const N_WB1: u16 = 0xb1b5;
pub const N_TAIL_END: u16 = 0xb1bb;
pub const N_JUMP: u16 = 0xb1c1;
pub const N_P_FWD_A: u16 = 0xb1c4;
pub const N_P_FWD_B: u16 = 0xb1cc;
pub const N_P_FWD_C: u16 = 0xb1d5;
pub const N_WB2: u16 = 0xb1df;
pub const N_P_REV_A: u16 = 0xb1e5;
pub const N_P_REV_B: u16 = 0xb1ed;
pub const N_P_REV_C: u16 = 0xb1f6;
pub const N_WB3: u16 = 0xb200;
pub const N_P_END: u16 = 0xb206;
pub const N_CLC: u16 = 0xb20c;
pub const N_SEC: u16 = 0xb20e;

fn node_steps(a: u16) -> u8 {
    match a {
        N_CLEAR | N_SIDE => 3,
        N_E_BYPASS_A => 5,
        N_E_BYPASS_B => 2,
        N_E_SELF => 4,
        N_E_KIND_A => 5,
        N_E_KIND_B => 2,
        N_E_MODE_N => 2,
        N_E_MODE_V => 1,
        N_E_LOCK_A => 2,
        N_E_LOCK_B => 2,
        N_E_MAP_A => 4,
        N_E_MAP_B => 4,
        N_TAIL_A => 4,
        N_WB0 => 3,
        N_TAIL_B => 4,
        N_WB1 => 3,
        N_TAIL_END => 3,
        N_JUMP => 1,
        N_P_FWD_A | N_P_FWD_B | N_P_FWD_C => 4,
        N_WB2 => 3,
        N_P_REV_A | N_P_REV_B | N_P_REV_C => 4,
        N_WB3 => 3,
        N_P_END => 3,
        _ => 2, // the three RTS exits, and the stub
    }
}

/// Walk the tree.
pub fn judge(g: &Gate) -> Verdict {
    let mut visits: Vec<u16> = Vec::with_capacity(16);
    let mut steps: u8 = 0;
    macro_rules! node {
        ($a:expr) => {{
            visits.push($a);
            steps += node_steps($a);
        }};
    }

    node!(N_CLEAR);
    let mut q = g.s04 & bits::PASSTHROUGH;
    // Zero-page,X wrap can land $43+X on $04 itself; then the byte read below is
    // the one just stored, not the one that was planted there.
    let alias43 = ZP_ANIM.wrapping_add(g.s1a) == ZP_STATE;
    let h43 = if alias43 { q } else { g.h43 };

    node!(N_SIDE);
    if g.s1a >= PLAYER_SLOTS {
        // ── enemy side ────────────────────────────────────────────────────────
        node!(N_E_BYPASS_A);
        if (h43 & 0x7f) == BYPASS[0] {
            return tail(&mut visits, steps, q);
        }
        node!(N_E_BYPASS_B);
        if (h43 & 0x7f) == BYPASS[1] {
            return tail(&mut visits, steps, q);
        }
        let partner = g.p44a & 0x7f;
        node!(N_E_SELF);
        if partner == g.s19 {
            node!(STUB);
            return done(Exit::Stub, q, steps, &visits);
        }
        node!(N_E_KIND_A);
        if g.cat_of_partner(partner) == g.cat_of_slot(g.s19) {
            node!(N_E_KIND_B);
            if g.cat_of_partner(partner) == SAME_KIND_REFUSES {
                node!(STUB);
                return done(Exit::Stub, q, steps, &visits);
            }
        }
        node!(N_E_MODE_N);
        if g.m34 & 0x80 == 0 {
            return tail(&mut visits, steps, q);
        }
        node!(N_E_MODE_V);
        if g.m34 & 0x40 != 0 {
            return tail(&mut visits, steps, q);
        }
        node!(N_E_LOCK_A);
        if g.s19 < 2 {
            node!(N_E_LOCK_B);
            if partner < 2 {
                node!(STUB);
                return done(Exit::Stub, q, steps, &visits);
            }
        }
        node!(N_E_MAP_A);
        if g.e19 == g.s1a {
            node!(N_E_MAP_B);
            if g.ee19 == g.c11a {
                node!(N_SEC);
                return done(Exit::Sec, q, steps, &visits);
            }
        }
        tail(&mut visits, steps, q)
    } else {
        // ── player side ───────────────────────────────────────────────────────
        let (fwd_target, fwd_epoch) = g.fwd_leg();
        let (rev_target, rev_epoch) = g.rev_leg();
        node!(N_P_FWD_A);
        if q & 0x90 == 0x90 {
            node!(N_P_FWD_B);
            let mut inconsistent = !fwd_target;
            if !inconsistent {
                node!(N_P_FWD_C);
                inconsistent = !fwd_epoch;
            }
            if inconsistent {
                node!(N_WB2);
                q |= bits::SELF_HIT;
            }
        }
        node!(N_P_REV_A);
        if q & 0x60 == 0x60 {
            node!(N_P_REV_B);
            let mut inconsistent = !rev_target;
            if !inconsistent {
                node!(N_P_REV_C);
                inconsistent = !rev_epoch;
            }
            if inconsistent {
                node!(N_WB3);
                q |= bits::TAIL_B;
            }
        }
        node!(N_P_END);
        if q & bits::CLEARED == 0 {
            node!(N_SEC);
            done(Exit::Sec, q, steps, &visits)
        } else {
            node!(N_CLC);
            done(Exit::Clc, q, steps, &visits)
        }
    }
}

/// The enemy side's shared tail: two qualified bit stations, then the same
/// low-three-bits verdict the player side uses.
fn tail(visits: &mut Vec<u16>, mut steps: u8, mut q: u8) -> Verdict {
    visits.push(N_TAIL_A);
    steps += node_steps(N_TAIL_A);
    if q & 0xa0 == 0xa0 {
        visits.push(N_WB0);
        steps += node_steps(N_WB0);
        q |= bits::TAIL_A;
    }
    visits.push(N_TAIL_B);
    steps += node_steps(N_TAIL_B);
    if q & 0x60 == 0x60 {
        visits.push(N_WB1);
        steps += node_steps(N_WB1);
        q |= bits::TAIL_B;
    }
    visits.push(N_TAIL_END);
    steps += node_steps(N_TAIL_END);
    if q & bits::CLEARED == 0 {
        visits.push(N_SEC);
        steps += node_steps(N_SEC);
        done(Exit::Sec, q, steps, visits.as_slice())
    } else {
        // `jmp $B20C`: the jump is an instruction of its own, and the golden
        // counts it — a model that "knows" where the jump goes still owes the
        // machine its cycle.
        visits.push(N_JUMP);
        steps += node_steps(N_JUMP);
        visits.push(N_CLC);
        steps += node_steps(N_CLC);
        done(Exit::Clc, q, steps, visits.as_slice())
    }
}

fn done(exit: Exit, s04: u8, steps: u8, visits: &[u16]) -> Verdict {
    Verdict {
        exit,
        s04,
        carry: exit.carry(),
        steps,
        visits: visits.to_vec(),
    }
}
