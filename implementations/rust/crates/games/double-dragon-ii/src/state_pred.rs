//! Machine-level state predicate: the six-field gate at `$B394` (JS idiom name
//! `object_state_predicate`), one of the eleven gates the object-pair sweep of
//! P5b37 walks through — and, per that batch's funnel reading, the one that
//! rejects more candidate pairs than the distance gate does.
//!
//! **This module deliberately carries no `R-*` name.** Nothing about the six
//! bytes is domain-evidenced: which writer owns `$003c`/`$03f5`/`$0043`/`$004a`
//! /`$00c7`/`$00bf`, or what any of them *means* to the game, is exactly the
//! entity-identity question P5b38 left open. What is proven (and all this
//! states) is the boolean function the machine computes over those six bytes —
//! see [`crate::state_pred_grid`] for the channel that proves it. Landing it
//! here buys a total, machine-diffed account of one filter; it licenses no
//! statement about which pairs *should* be compared, and it never reaches
//! `Game::tick()`.
//!
//! The routine, read byte by byte from the program image
//! (`workshop/tools/disph.js 0b394 0b3d8`):
//!
//! ```text
//! $B394 LDY $1B                       ; index = $1B, a slot number (P5b37)
//! $B396 A = $003C,Y ; $B399 BPL $B3D6 ; station $B399: bit 7 must be set
//! $B39B A = $03F5,Y ; $B39E BMI $B3D6 ; station $B39E: bit 7 must be clear
//! $B3A0 A = $0043,Y ; $B3A3 BPL $B3D6 ; station $B3A3: bit 7 must be set
//! $B3A5 A = A AND #$7F
//! $B3A7/$B3A9 CMP #$27 / BEQ          ; station $B3A9
//! $B3AB/$B3AD CMP #$28 / BEQ          ; station $B3AD
//! $B3AF/$B3B1 CMP #$2A / BEQ          ; station $B3B1
//! $B3B3/$B3B5 CMP #$6A / BCC $B3BB    ; below $6A → continue at field 3
//! $B3B7/$B3B9 CMP #$6D / BCC $B3D6    ; station $B3B9, i.e. [$6A,$6C]
//! $B3BB A = $004A,Y ; AND #$C0 ; $B3C2 BEQ   ; station $B3C2: A&$C0 == $C0
//! $B3C4 A = $00C7,Y ; AND #$7F ; $B3CB BEQ   ; station $B3CB: A&$7F == $7F
//! $B3CD A = $00BF,Y ; CMP #$1E ; $B3D2 BEQ   ; station $B3D2: A == $1E
//! $B3D4 CLC / $B3D5 RTS               ; every station passed → carry CLEAR
//! $B3D6 SEC / $B3D7 RTS               ; any station rejected → carry SET
//! ```
//!
//! Two口径 traps worth naming, because both are recorded in the golden's header:
//!
//! * **Polarity.** The machine returns `C = 0` for *pass* and `C = 1` for
//!   *reject*. The JS idiom header says the opposite ("任一异常→C=0；全通过→C=1");
//!   the pair-loop tally sheet agrees with the machine. Here [`SlotFields::rejected`]
//!   is `true` for `C = 1`, i.e. the machine's own sense, and the test suite
//!   pins that against the golden rather than against either comment.
//! * **Station `$B3D2` is shared.** A rejected `$00BF` and an accepted slot both
//!   end their in-span life at that `BEQ`; they differ only in the carry and in
//!   which `RTS` follows. So the deciding station alone does not decide the
//!   answer — which is also why step counts alone cannot either (`SEC` and `CLC`
//!   are one instruction each).
use Decider::*;

/// The six bytes one call reads, in the order the machine reads them. Field 1
/// lives on page 3 (`$03F5`), the others on page 0, so the slot index `Y` is
/// added to six different bases — the pair is *not* a contiguous record.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SlotFields {
    /// `$003C,Y` — bit 7 must be set.
    pub f003c: u8,
    /// `$03F5,Y` — bit 7 must be clear.
    pub f03f5: u8,
    /// `$0043,Y` — bit 7 must be set, and `A & $7F` avoids a small reject set.
    pub f0043: u8,
    /// `$004A,Y` — `A & $C0` must not be `$C0`.
    pub f004a: u8,
    /// `$00C7,Y` — `A & $7F` must not be `$7F`.
    pub f00c7: u8,
    /// `$00BF,Y` — must not be `$1E`.
    pub f00bf: u8,
}

/// Field addresses, in machine read order. The golden names the same list.
pub const FIELD_ADDRS: [&str; 6] = ["$003c", "$03f5", "$0043", "$004a", "$00c7", "$00bf"];

/// The comparison station that hands the answer to the shared `SEC`/`CLC` tail.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decider {
    /// `$B399` — `BPL` after reading `$003C,Y`.
    B399,
    /// `$B39E` — `BMI` after reading `$03F5,Y`.
    B39E,
    /// `$B3A3` — `BPL` after reading `$0043,Y`.
    B3A3,
    /// `$B3A9` — `BEQ` against `$27`.
    B3A9,
    /// `$B3AD` — `BEQ` against `$28`.
    B3AD,
    /// `$B3B1` — `BEQ` against `$2A`.
    B3B1,
    /// `$B3B9` — `BCC` after `CMP #$6D`, i.e. the value sits in `[$6A,$6C]`.
    B3B9,
    /// `$B3C2` — `BEQ` after `AND #$C0`.
    B3C2,
    /// `$B3CB` — `BEQ` after `AND #$7F`.
    B3CB,
    /// `$B3D2` — `BEQ` against `$1E`; also where an accepted slot ends.
    B3D2,
}

impl Decider {
    /// Program address of the station.
    pub const fn addr(self) -> u16 {
        match self {
            B399 => 0xb399,
            B39E => 0xb39e,
            B3A3 => 0xb3a3,
            B3A9 => 0xb3a9,
            B3AD => 0xb3ad,
            B3B1 => 0xb3b1,
            B3B9 => 0xb3b9,
            B3C2 => 0xb3c2,
            B3CB => 0xb3cb,
            B3D2 => 0xb3d2,
        }
    }

    /// Which of the six fields this station belongs to (station `$B3A3` and the
    /// value chain all belong to field 2, `$0043`).
    pub const fn field(self) -> usize {
        match self {
            B399 => 0,
            B39E => 1,
            B3A3 | B3A9 | B3AD | B3B1 | B3B9 => 2,
            B3C2 => 3,
            B3CB => 4,
            B3D2 => 5,
        }
    }

    /// Decode the golden's encoding: two hex digits holding `addr − $B394`.
    pub const fn from_offset(off: u8) -> Option<Decider> {
        let addr = 0xb394u16 + off as u16;
        match addr {
            0xb399 => Some(B399),
            0xb39e => Some(B39E),
            0xb3a3 => Some(B3A3),
            0xb3a9 => Some(B3A9),
            0xb3ad => Some(B3AD),
            0xb3b1 => Some(B3B1),
            0xb3b9 => Some(B3B9),
            0xb3c2 => Some(B3C2),
            0xb3cb => Some(B3CB),
            0xb3d2 => Some(B3D2),
            _ => None,
        }
    }
}

/// What one call decides: which station answered, and therefore the carry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    /// Every station let the slot through → `CLC`/`RTS` at `$B3D5`, `C = 0`.
    Accepted,
    /// This station sent control to `SEC`/`RTS` at `$B3D7`, `C = 1`.
    Rejected(Decider),
}

impl Decision {
    /// Whether the machine returns with the carry set (the reject exit).
    pub const fn rejected(self) -> bool {
        match self {
            Decision::Accepted => false,
            Decision::Rejected(_) => true,
        }
    }
}

impl SlotFields {
    /// The six bytes in machine read order.
    pub const fn bytes(self) -> [u8; 6] {
        [
            self.f003c, self.f03f5, self.f0043, self.f004a, self.f00c7, self.f00bf,
        ]
    }

    /// Build from machine read order.
    pub const fn from_bytes(b: [u8; 6]) -> SlotFields {
        SlotFields {
            f003c: b[0],
            f03f5: b[1],
            f0043: b[2],
            f004a: b[3],
            f00c7: b[4],
            f00bf: b[5],
        }
    }

    /// Field `k`'s own contribution, independent of the other five. The
    /// producer proves this independence on the machine (G1: the per-field
    /// curve is identical across eight contexts whose other fields carry
    /// machine-certified passing values), so the conjunction below is not an
    /// assumption smuggled into the model.
    pub const fn field_rejects(k: usize, v: u8) -> bool {
        match k {
            0 => v & 0x80 == 0,
            1 => v & 0x80 != 0,
            2 => {
                let m = v & 0x7f;
                v & 0x80 == 0 || m == 0x27 || m == 0x28 || m == 0x2a || (m >= 0x6a && m <= 0x6c)
            }
            3 => v & 0xc0 == 0xc0,
            4 => v & 0x7f == 0x7f,
            5 => v == 0x1e,
            _ => panic!("the routine reads six fields"),
        }
    }

    /// The first field (in machine read order) that rejects, if any.
    pub fn first_reject(self) -> Option<usize> {
        (0..FIELD_ADDRS.len()).find(|&k| Self::field_rejects(k, self.bytes()[k]))
    }

    /// The routine's full observable decision: the answering station, hence the
    /// carry. Walking the stations is the short-circuit order itself, so this is
    /// the model the golden's decider channel is diffed against.
    pub const fn decision(self) -> Decision {
        if self.f003c & 0x80 == 0 {
            return Decision::Rejected(B399);
        }
        if self.f03f5 & 0x80 != 0 {
            return Decision::Rejected(B39E);
        }
        if self.f0043 & 0x80 == 0 {
            return Decision::Rejected(B3A3);
        }
        let m = self.f0043 & 0x7f;
        if m == 0x27 {
            return Decision::Rejected(B3A9);
        }
        if m == 0x28 {
            return Decision::Rejected(B3AD);
        }
        if m == 0x2a {
            return Decision::Rejected(B3B1);
        }
        if m >= 0x6a && m < 0x6d {
            return Decision::Rejected(B3B9);
        }
        if self.f004a & 0xc0 == 0xc0 {
            return Decision::Rejected(B3C2);
        }
        if self.f00c7 & 0x7f == 0x7f {
            return Decision::Rejected(B3CB);
        }
        if self.f00bf == 0x1e {
            return Decision::Rejected(B3D2);
        }
        Decision::Accepted
    }

    /// Convenience: `true` means the machine returned with `C = 1` (rejected).
    pub const fn rejected(self) -> bool {
        self.decision().rejected()
    }

    /// The one field vector the golden uses as its accepting context.
    pub const fn accepting_context() -> SlotFields {
        SlotFields {
            f003c: 0x80,
            f03f5: 0x00,
            f0043: 0x80,
            f004a: 0x00,
            f00c7: 0x00,
            f00bf: 0x00,
        }
    }

    /// Field `k` set to `v`, everything else at the accepting context. This is
    /// the sweep shape the golden's factor tables were produced with.
    pub const fn sweep(k: usize, v: u8) -> SlotFields {
        let mut b = SlotFields::accepting_context().bytes();
        match k {
            0 => b[0] = v,
            1 => b[1] = v,
            2 => b[2] = v,
            3 => b[3] = v,
            4 => b[4] = v,
            _ => b[5] = v,
        }
        SlotFields::from_bytes(b)
    }
}
