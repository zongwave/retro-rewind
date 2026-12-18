//! The HIRES page the machine's probes read: geometry, the XOR merge, and the
//! contact test that produces `$81`.
//!
//! P72a lands the **surface**, not the wiring. Nothing in [`crate::clock`] uses
//! this yet — the tick still runs motion-only shells and hands
//! [`crate::updates::bomb_detonation_step`] `[false; BOMB_SLOTS]` — so a probe
//! is still a caller-resolved closure ([`crate::updates::update_shells_with_collisions`]
//! and friends). What changes is that the thing a caller has to resolve now has
//! a domain-side shape: one page of bytes, an address law, an XOR merge, and two
//! different contact tests. That is the "self-sufficient domain" end state the
//! evaluation doc kept as a back-up option, taken one step at a time.
//!
//! # The machine's own probe (`$5F5D-$5F72`)
//!
//! ```text
//! $5F5D tax                 ; X = the record's integer y
//! $5F5E lda $4D5E,X / $5F61 sta $77    ; line address hi
//! $5F63 lda $4E1E,X / $5F66 sta $76    ; line address lo
//! $5F68 ldx $7D                        ; X = the record's integer x
//! $5F6A ldy $4EDE,X                    ; Y = the byte's column offset
//! $5F6D lda $4FF6,X                    ; A = the pixel's bit within that byte
//! $5F70 and ($76),Y                    ; the probe: page[line + column] & mask
//! $5F72 beq $5F97                      ; dark -> the step continues
//! ```
//!
//! [`Screen::probe_pixel`] is that `and ($76),Y`. The two x tables the machine
//! indexes are already modelled as the formulas the domain uses elsewhere
//! ([`crate::rules::x_pixel_to_column`] / [`crate::rules::x_pixel_mask`], pinned
//! against RAM in `sabotage-semantic`'s `domain_rules_tests`); what was missing
//! is the **row** table, which is not a formula the game can be trusted to mean:
//! [`HIRES_ROW_HI`]/[`HIRES_ROW_LO`] are the 192-byte pair at `$4D5E`/`$4E1E`,
//! pinned byte for byte against machine RAM in `domain_screen_pin_tests`.
//!
//! # The merge is an XOR, so the page is a parity surface
//!
//! Every drawer EORs its sprite into the page — the bomb draw `$6A87-$6AC8` is
//! `eor ($7D),Y` / `sta ($7D),Y` per byte — so a byte is the parity of the draw
//! history that touched it, not the image of the entity that is standing there.
//! [`Screen::xor_draw`] is that merge, and drawing the same sprite twice returns
//! the page to what it was.
//!
//! # Two contact tests, deliberately not one
//!
//! - **the draw-time test that sets `$81`** (`$6AA7-$6AAC`, `$6AC9`/`$6ACF` →
//!   `$6AD2-$6ADA`): right after the store the drawer compares the **stored byte**
//!   against the **sprite byte** (`cmp $6BCE,X` / `beq`), and an unequal pair
//!   means the page was lit *under* the sprite before the draw. The comparison is
//!   on the full byte — **no `$7F` mask**, so bit 7 (the colour bit the sprites
//!   carry) counts as lit. `$6AD4-$6ADA` then raises `$81` only while the latch
//!   `$7F` is armed: the erase pass draws with it clear and therefore never
//!   raises the flag. [`Screen::xor_draw`] answers exactly this question and
//!   leaves the `$7F` decision to the caller, because the latch belongs to the
//!   routine being modelled, not to the page.
//! - **the gate test** (`$5460`, and the shrapnel-para/flier legs behind it):
//!   `any(bitmap[k] & $7F & page[k])`, i.e. bit 7 **is** masked away.
//!   [`Screen::strip_hits`] takes the mask as a parameter so the caller states
//!   which machine test it is reproducing instead of getting a third, blended one.
//!
//! # The table is 192 rows, and P72a's "160" was wrong
//!
//! P72a sized the row tables at 160 because 160 rows are what a 40-byte column
//! window needs to cover a hi-res page, and recorded that "the table is a table,
//! not a formula". P73 read the bytes further along and both halves of that were
//! wrong in useful ways: `$4D5E` runs to `$4E1D` — 192 entries, ending exactly
//! where `$4E1E` starts — and `$4E1E` runs to `$4EDD`, ending exactly where the
//! `$4EDE` column table starts. Two adjacent structures, both 192 deep, with no
//! sentinel to argue about. And the 192 entries *are* a closed form, just not the
//! one the Apple // manuals print:
//!
//! ```text
//! line(row) = $2000 + (row & 7) * $400 + ((row >> 3) & 7) * $80 + (row >> 6) * $28
//! ```
//!
//! which is the textbook generator with the weights of the two upper fields
//! **swapped** (`$28` and `$80`; the textbook also puts `$1000` on `row >> 6`,
//! which a 192-row table never needs). The textbook law agrees with the machine
//! on 8 of 192 rows — rows 0..7 — and disagrees everywhere else, so the table
//! stays a copy of RAM rather than a derivation. What changed is *why*: not
//! "no formula exists", but "the formula that exists is not the famous one".
//!
//! The last two entries matter for a contract, not for history: the routine
//! retires a shell at `y_hi >= $BE` (190) **before** probing, so rows 190 and 191
//! exist in the table and are never probed. Every row the routine can reach is a
//! table row, which is what lets [`crate::updates::update_shells_with_screen`] be
//! total over its in-contract input instead of guessing past the end.
//!
//! Out of the domain: which bytes the drawers actually wrote (that is what the
//! erase/draw legs do, and they are still out) and whether `$7F` was armed.

use crate::rules::{x_pixel_mask, x_pixel_to_column, FLIER_SUB_IMAGE};
use crate::score::Bcd16;

/// `$2000` — the page's first byte. The machine reads it through the zero-page
/// pointer pair `($76),Y` / `($7D),Y`, never through an absolute address.
pub const HIRES_PAGE_BASE: u16 = 0x2000;
/// The page is the 8 KiB window `$2000..=$3FFF`.
pub const HIRES_PAGE_SIZE: usize = 0x2000;
/// The row tables' length: **192**, pinned structurally rather than inferred —
/// `$4D5E + 192 == $4E1E` (the low table begins there) and
/// `$4E1E + 192 == $4EDE` (the `$4EDE` column table begins there).
///
/// The machine indexes with a record's integer y and guards only at
/// `y_hi >= $BE` (190, [`crate::updates`]' shell retirement), so the reachable
/// rows are `0..190` and the last two entries are dead weight. A row at or past
/// 192 would index into the column table, which no in-contract record does — the
/// domain asserts instead of reproducing that.
pub const HIRES_ROWS: usize = 192;

/// The page's right edge in the machine's x unit (`$4EDE`/`$4FF6` are 280
/// entries, and `x_pixel_to_column(279) == 40` is the last column).
pub const SCREEN_X_PIXELS: u16 = 280;

/// `$4D5E`: the high bytes of the 192 line addresses. The pattern has period 64
/// (`$20,$24,..,$3c` twice, then `$21,..` twice, ...) because the field the high byte
/// carries is `((row >> 3) & 7) * $80 + (row >> 6) * $28`, whose high byte repeats
/// every 64 rows.
#[rustfmt::skip]
pub static HIRES_ROW_HI: [u8; HIRES_ROWS] = [
    // +0
    0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c,
    // +16
    0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d, 0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d,
    // +32
    0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e, 0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e,
    // +48
    0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f, 0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f,
    // +64
    0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c,
    // +80
    0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d, 0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d,
    // +96
    0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e, 0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e,
    // +112
    0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f, 0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f,
    // +128
    0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c,
    // +144
    0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d, 0x21, 0x25, 0x29, 0x2d, 0x31, 0x35, 0x39, 0x3d,
    // +160
    0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e, 0x22, 0x26, 0x2a, 0x2e, 0x32, 0x36, 0x3a, 0x3e,
    // +176
    0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f, 0x23, 0x27, 0x2b, 0x2f, 0x33, 0x37, 0x3b, 0x3f,
];

/// `$4E1E`: the low bytes of the same 192 line addresses.
///
/// Six values, sixteen rows each: `$00`/`$80`, then `$28`/`$a8`, then `$50`/`$d0`.
/// That ordering is where the permuted weights show — row 64 continues the first
/// bank at `$2028` (`hires_line(64)`), where the textbook generator would have
/// started a new bank at `$3000`. The tables stay copied rather than derived, and
/// `domain_screen_pin_tests` diffs all 384 bytes against machine RAM.
#[rustfmt::skip]
pub static HIRES_ROW_LO: [u8; HIRES_ROWS] = [
    // +0
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    // +16
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    // +32
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    // +48
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    // +64
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    // +80
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    // +96
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    // +112
    0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8, 0xa8,
    // +128
    0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0,
    // +144
    0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0,
    // +160
    0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0,
    // +176
    0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0, 0xd0,
];

/// `$5F5E`+`$5F63`: the line address for a record's integer y — what the machine
/// loads into `$77:$76`.
///
/// P72b's sweep saw 15,294 of 662,891 natural probe calls at rows 160-163 and
/// called them an overrun of a 160-entry table; they were never an overrun, they
/// are rows 160-163 of a 192-entry table (bases `$2250`, `$2650`, `$2A50`,
/// `$2E50` — real page lines, and 43 of those probes open the gate). Every row
/// the routine can reach is a table row now.
///
/// # Panics
///
/// Panics when `row >= HIRES_ROWS` (192), because every caller of this form is a
/// routine that retires the record first — `update_shells` stops at
/// `y_hi >= $BE` (190) before its pixel pass. A row past the table is **not** a
/// bus error and not a garbage pointer: the two tables butt together
/// (`$4D5E + 192 == $4E1E == $4EDE - 192`), so the machine keeps reading real
/// bytes and merges into a real address that is simply off the page. That read is
/// [`line_address_raw`], which [`Screen::shrapnel_pass`] uses because the shrapnel
/// frame is five rows tall and the `$53E0` retirement lets it reach the table's
/// last rows with a row or two already past it.
/// The machine's row-address law, **unclamped** — `$5439 LDA $4D5E,X` /
/// `$543E LDA $4E1E,X`, which index the two line tables with a record's row byte
/// and never range-check it.
///
/// A row at or past [`HIRES_ROWS`] is therefore not an overrun the 6502 notices:
/// the high byte keeps walking into the **low** table (because `$4D5E + 192 ==
/// $4E1E`) and the low byte into the `$4EDE` pixel-to-column table (because
/// `$4E1E + 192 == $4EDE`). The pair still names a real address, and the merge
/// still writes there — it is simply no longer a line of the HIRES page. Whether
/// the address is on the page is a question the caller has to ask, which is what
/// [`is_hires_address`] is for; [`Screen::shrapnel_pass`] and
/// [`Screen::shrapnel_gate`] ask it per row, because a fragment retiring at the
/// bottom edge (`$53E0` retires at `y >= $BE` = 190 while the frame is five rows
/// tall) reaches the last four rows of the table with the fifth already past it.
///
/// This is the read a shell never performs — `update_shells` retires at
/// `y_hi >= $BE` before its own pixel pass — and one the shrapnel frame does
/// perform in natural play, which is why it lives beside [`hires_line`] instead
/// of replacing it.
pub fn line_address_raw(row: u8) -> u16 {
    let index = usize::from(row);
    let (hi, lo) = if index < HIRES_ROWS {
        (HIRES_ROW_HI[index], HIRES_ROW_LO[index])
    } else {
        let over = index - HIRES_ROWS;
        (
            HIRES_ROW_LO[over],
            crate::rules::x_pixel_to_column(
                u16::try_from(over).expect("a row byte overshoots the table by at most 63"),
            ),
        )
    };
    u16::from(hi) << 8 | u16::from(lo)
}

/// Whether an address the machine computed lands on this page (`$2000..=$3FFF`).
///
/// Off-page is not "nowhere": the 6502 still reads and writes that RAM. It is
/// only off-page for [`Screen`], which carries the page and nothing else.
#[must_use]
pub const fn is_hires_address(addr: u16) -> bool {
    addr >= HIRES_PAGE_BASE && addr < HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16
}

pub fn hires_line(row: u8) -> u16 {
    assert!(
        (row as usize) < HIRES_ROWS,
        "row {row} outside the 0..{HIRES_ROWS} line table"
    );
    u16::from(HIRES_ROW_HI[row as usize]) << 8 | u16::from(HIRES_ROW_LO[row as usize])
}

/// `$2000..=$3FFF` as domain state: one page, the machine's address law, the
/// XOR merge, and the two contact tests the machine distinguishes.
#[derive(Clone, Debug)]
pub struct Screen {
    page: [u8; HIRES_PAGE_SIZE],
    /// Observability, not page state: the merge passes this frame asked for.
    /// Inert until [`Screen::arm_bomb_draw_log`]; excluded from equality below,
    /// because two pages with the same bytes are the same page whoever drew them.
    draw_log: BombDrawLog,
    /// Observability again: the `$5460` gate stream. Inert until
    /// [`Screen::arm_gate_probe`], and likewise excluded from page equality.
    gate_probe: GateProbe,
    /// Observability again: the `$4C8E` para gate stream. Inert until
    /// [`Screen::arm_para_gate_probe`], and likewise excluded from page equality.
    para_gate_probe: ParaGateProbe,
    /// Observability again: the shell probe's `$5F70` stream. Inert until
    /// [`Screen::arm_shell_probe`], and likewise excluded from page equality.
    shell_probe: ShellProbe,
    /// 【P170a】Where in the frame each of those readings fell. Same opt-in, same
    /// exclusion, and cleared by [`Screen::begin_frame`] along with the page window.
    shell_reads: ShellReadPositions,
    /// 【P171a】Where in the frame each `$5460` gate call was answered. Its own window,
    /// so a witness can never read the shell's positions as the gate's; same opt-in
    /// ([`Screen::arm_gate_probe`]), same exclusion, cleared by [`Screen::begin_frame`].
    gate_reads: GateReadPositions,
    /// 【P172a】Where in the frame each `$4C8E` para reading was taken — four per record
    /// whose draw leg reached the page, since the readings interleave with that pass's
    /// own stores. Third window of the same kind, same opt-in
    /// ([`Screen::arm_para_gate_probe`]), same exclusion, same per-frame clear.
    para_reads: ParaReadPositions,
    /// 【P173a】Where in the frame each bomb merge pass **arrived** — the fourth window of
    /// the same kind, written by the same recorder as [`Screen::bomb_draw_log`] and under
    /// the same [`Screen::arm_bomb_draw_log`] switch.
    ///
    /// It is a window of its own rather than another field of [`BombDrawArrival`] because
    /// it is **complete** where that log is capped: the log holds
    /// [`BOMB_DRAW_LOG_CAPACITY`] arrivals and drops the rest, while every arrival pushes
    /// a position here, so a frame whose arrivals exceed the cap still says where all of
    /// them landed.
    bomb_arrivals: BombArrivalPositions,
    /// 【P174a】This frame's speaker bursts, placed on the same in-frame axis as the four
    /// read-side streams. Fifth window of the family, inert until
    /// [`Screen::arm_sound_arrivals`], same exclusion from page equality, same per-frame
    /// clear by [`Screen::begin_frame`].
    sound_arrivals: SoundArrivals,
    /// Whether [`Screen::note_sound_arrival`] records — its own switch, because the sound
    /// call sites run on every frame and an ordinary tick should not pay for a window a
    /// front end never reads.
    sound_arrivals_armed: bool,
    /// 【P192a】This frame's `$5BB8` score stores, placed on the same in-frame axis
    /// as the read-side windows and [`Screen::sound_arrivals`] — the second side-effect
    /// window and the step the `SoundArrivals` doc names ("score and RNG tomorrow").
    /// Sixth window of the family, inert until [`Screen::arm_page_change_log`], same
    /// exclusion from page equality, same per-frame clear by [`Screen::begin_frame`].
    score_arrivals: ScoreArrivals,
    /// 【P195a】This frame's random-number steps, placed on the same in-frame axis
    /// as the read-side windows and the two side-effect windows before it — the
    /// seventh window of the family, inert until [`Screen::arm_page_change_log`],
    /// same exclusion from page equality, same per-frame clear by
    /// [`Screen::begin_frame`].
    rng_arrivals: RngArrivals,
    /// 【P207】This frame's side effects in **one** order — the three windows above
    /// merged ([`Screen::side_effects`]). Eighth window of the 【P170a】 family; inert
    /// until the window it merges is armed, cleared every frame by
    /// [`Screen::begin_frame`], excluded from page equality like every observer here.
    side_effects: SideEffectStream,
    /// 【P195a】HIRES stores inside the open net window; reset by [`Screen::anchor_net`]
    /// with the rest of that window, read through [`Screen::frame_store_count`].
    frame_stores: u64,
    /// 【P196a】**This frame's page store stream**: the page offset of every store the
    /// two store primitives made, in the order they made them. Inert until
    /// [`Screen::arm_page_change_log`] (same switch, same reason as
    /// [`Screen::page_changes`]), reset by [`Screen::anchor_net`] with the rest of the
    /// net window, and excluded from page equality like every other observer here.
    ///
    /// Why a second stream beside [`Screen::page_changes`]: that one is a **net**
    /// record — `record_page_change` drops a merge that lands on the value already
    /// there — and 【P194a】 measured 336,143 of 533,727 marks in that class on one
    /// ride, so it cannot be lined up against a 6502 store at all (an `STA` lands
    /// whether or not the cell changes). This stream is the gross currency, which is
    /// the currency the board's bus counts in; [`Screen::frame_store_count`] is its
    /// length, kept as a `u64` because a restart frame's clear-and-repaint outruns a
    /// `u32` count of stores nowhere near as fast as it outruns this vector's index.
    frame_store_stream: Vec<u16>,
    /// 【P196a】Gross stores per [`PageWriter`] inside the open net window, indexed by
    /// [`PageWriter::slot`]. Same gate and same reset as
    /// [`Screen::frame_store_stream`]. This is what lets a witness ask "how many
    /// stores did the *bomb's erase pass* make this frame" in the same currency the
    /// machine's store-at-pc census uses, instead of only asking which bytes netted.
    frame_stores_by_writer: [u32; PageWriter::ALL.len()],
    /// 【P193a】Whether a frame window is open for [`Screen::net_page_changed`] —
    /// set by [`Screen::begin_frame`] (the frame body's own opening in
    /// [`crate::clock::frame_body`]), because only a snapshot taken *there* is the
    /// frame-start value a byte can be netted against. A page that never ticked a
    /// frame says so rather than netting bytes against whatever it held at adoption.
    frame_started: bool,
    /// 【P193a】One bit per page byte: stored at least once **inside the open frame
    /// window**. Only these bytes can have netted, which is what makes
    /// [`Screen::net_page_changed`] the byte counterpart of the page-change stream
    /// without paying a full page snapshot per store.
    frame_marks: [u64; HIRES_PAGE_SIZE / 64],
    /// 【P193a】The page as it stood when the frame window opened; the minuend of
    /// [`Screen::net_page_changed`].
    frame_snapshot: [u8; HIRES_PAGE_SIZE],
    /// 【P116a】Observability again: **who last wrote each page byte**, stamped by
    /// the two primitives that can change a byte ([`Screen::xor_draw`] for every
    /// `eor`/`sta` sprite leg, [`Screen::store_byte`] for the init passes' plain
    /// `sta`). Excluded from page equality like the other observers, because two
    /// pages with the same bytes are the same page whoever drew them.
    last_writer: [PageWriter; HIRES_PAGE_SIZE],
    /// The drawer currently allowed to paint. Deliberately *not* sticky across a
    /// frame: [`Screen::begin_frame`] clears it back to [`PageWriter::Untagged`], so
    /// a drawer that forgets to declare itself is counted as unattributed instead of
    /// inheriting the previous drawer's name.
    /// The drawer currently allowed to paint. Deliberately *not* sticky across a
    /// frame: [`Screen::begin_frame`] clears it back to [`PageWriter::Untagged`], so
    /// a drawer that forgets to declare itself is counted as unattributed instead of
    /// inheriting the previous drawer's name.
    painter: PageWriter,
    /// 【P167a】Observability again: **this frame's page bytes that actually changed,
    /// in the order the drawers asked for them**. Inert until
    /// [`Screen::arm_page_change_log`], cleared by [`Screen::begin_frame`], and
    /// excluded from page equality like every other observer here.
    page_changes: Vec<PageChange>,
    /// Whether 【P167a】's recorder is on. Off means the two store primitives do one
    /// extra branch and allocate nothing.
    page_changes_armed: bool,
}

/// 【P167a】One page byte really changing, in the order the drawers asked for it.
///
/// Why a **stream** and not another snapshot: at a frame boundary the domain's page and the
/// machine's page are already byte-identical — that has been the standing assert since
/// 【P147a】's rides — so a boundary snapshot cannot say whether the two arrived in the same
/// order. "Does the bomb's erase pass run before its draw pass, and both before the shell's?" is
/// a question about the sequence, and a sequence is only observable if the drawers say what they
/// changed. `before`/`after` are both kept (not just `after`) so a drawer that paints a value and
/// later paints it back can be told apart from one that never touched the byte — which is exactly
/// where the machine's erase-then-draw pairs differ from a model that coalesces them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageChange {
    /// The absolute address (`$2000`-`$3FFF`), so a caller can line a change up against the
    /// machine's own `STA` without re-deriving line addresses.
    pub addr: u16,
    /// The byte before this write.
    pub before: u8,
    /// The byte after it.
    pub after: u8,
    /// Who declared themselves painting, from the same [`PageWriter`] the per-byte
    /// [`Screen::last_writer_at`] carries.
    pub writer: PageWriter,
}

/// 【P116a】Who last wrote a page byte, as the domain's own drawers declare it.
///
/// The page cannot say who lit a byte: once `$6AA7`'s compare has run, the page
/// holds one byte and "this record's own sprite" looks exactly like "somebody
/// else's pixel plus my sprite". So the two primitives that can change a byte stamp
/// it with whoever said they were painting, and a byte nobody claimed stays
/// [`PageWriter::Untagged`] where [`Screen::untagged_lit`] can count it. That turns
/// "every lit byte has a named painter" into a measured claim rather than an
/// inventory — the page-side twin of what
/// `sabotage-semantic`'s `domain_page_writer_census_tests` does with the ROM's own
/// store sites.
///
/// Attribution, not machine state: the 6502 carries no such tag, it is not in
/// [`crate::DomainSnapshot`], and it is excluded from [`Screen`]'s equality.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageWriter {
    /// No drawer claimed the write. A drawer that forgets to declare itself lands
    /// here rather than on a neighbour's name, because [`Screen::begin_frame`]
    /// clears the label at the frame's start.
    #[default]
    Untagged,
    /// `$69E3`/`$69F4` into `$6A87`: the bomb drawer's **erase** pass, the one that
    /// runs with `$7F` clear.
    BombErase,
    /// `$69FF`/`$6A0F` into `$6A87`: the bomb drawer's **draw** pass — the pass whose
    /// contacts can raise `$81` and run the kill scan.
    BombDraw,
    /// `$5420-$545F`: a shrapnel fragment leg. Both of `UpdateShrapnel`'s passes run
    /// this body, so the ledger names the leg, not which of its two passes.
    Shrapnel,
    /// `$4BEE`/`$4C43`: the para's chute and body sprite legs.
    Para,
    /// `$5C12` `do_draw_score`: the scoreboard's seven-byte glyphs.
    Score,
    /// `$4665`/`$4673`/`$4681`/`$468F`: `redraw_gun`'s swing legs.
    GunSwing,
    /// The gun pedestal's base block.
    GunBase,
    /// `$6368-$6417`: the flier's two sprite legs.
    Flier,
    /// The walking trooper's body leg.
    WalkingPara,
    /// `$5DDB`'s muzzle pixel: one byte that, because the machine only XORs it,
    /// survives until the same gun angle fires again.
    MuzzleFlash,
    /// `$5EAC`'s entry-erase / exit-draw pixel of one shell step.
    ShellPixel,
    /// `init_game`'s ground band, through the plain-`sta` primitive.
    GroundInit,
    /// `init_game`'s box, through the plain-`sta` primitive.
    BoxInit,
}

impl PageWriter {
    /// Every drawer label, in the order [`PageWriter::slot`] indexes the per-frame
    /// store census. A new variant has to be added here too, which is the point:
    /// `sabotage-domain`'s own witness asserts the two lists have the same length and
    /// the census cannot quietly forget a drawer it has never seen.
    pub const ALL: [PageWriter; 14] = [
        PageWriter::Untagged,
        PageWriter::BombErase,
        PageWriter::BombDraw,
        PageWriter::Shrapnel,
        PageWriter::Para,
        PageWriter::Score,
        PageWriter::GunSwing,
        PageWriter::GunBase,
        PageWriter::Flier,
        PageWriter::WalkingPara,
        PageWriter::MuzzleFlash,
        PageWriter::ShellPixel,
        PageWriter::GroundInit,
        PageWriter::BoxInit,
    ];

    /// The census slot for this drawer. Spelled as a match rather than `self as usize`
    /// so reordering the enum cannot silently reorder the census.
    #[must_use]
    pub const fn slot(self) -> usize {
        match self {
            PageWriter::Untagged => 0,
            PageWriter::BombErase => 1,
            PageWriter::BombDraw => 2,
            PageWriter::Shrapnel => 3,
            PageWriter::Para => 4,
            PageWriter::Score => 5,
            PageWriter::GunSwing => 6,
            PageWriter::GunBase => 7,
            PageWriter::Flier => 8,
            PageWriter::WalkingPara => 9,
            PageWriter::MuzzleFlash => 10,
            PageWriter::ShellPixel => 11,
            PageWriter::GroundInit => 12,
            PageWriter::BoxInit => 13,
        }
    }

    /// The name a witness prints, as a `&'static str` so a pin can hold it without
    /// formatting.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Untagged => "untagged",
            Self::BombErase => "bomb-erase",
            Self::BombDraw => "bomb-draw",
            Self::Shrapnel => "shrapnel",
            Self::Para => "para",
            Self::Score => "score",
            Self::GunSwing => "gun-swing",
            Self::GunBase => "gun-base",
            Self::Flier => "flier",
            Self::WalkingPara => "walking-para",
            Self::MuzzleFlash => "muzzle-flash",
            Self::ShellPixel => "shell-pixel",
            Self::GroundInit => "ground-init",
            Self::BoxInit => "box-init",
        }
    }
}

/// A cheap, stable digest of a page: 32-bit FNV-1a over the bytes.
///
/// This exists for one question — **what page did a leg see at the moment it
/// ran?** — and answers it in fixed space, so the recorder can carry a whole
/// page's identity per arrival without holding a copy of it. It is not a
/// checksum for transport: two different pages colliding on 32 bits is unlikely
/// and harmless here, because the digest only ever *points at* a page someone
/// can still go and read byte by byte. A witness that finds two digests
/// disagreeing is supposed to fail and then diff the pages, not shrug.
///
/// [`Screen::page_digest`] is this over the screen's own page, so the domain's
/// reading and a test's reading of the machine's RAM are the same function.
/// FNV-1a's two 32-bit parameters: the offset basis and the prime. They are not
/// addresses and not machine bytes — they belong to the digest algorithm the page
/// witnesses fold with — and the no-bare-hex gate (`hex_budget_tests`) deliberately
/// makes no exception for that, because the question it asks of any wide literal is
/// "where does this number come from", and that question has a good answer here.
const FNV_OFFSET_BASIS: u32 = 0x811c_9dc5;
/// The FNV-1a prime, [`FNV_OFFSET_BASIS`]'s partner; see that constant for why a
/// non-address literal is named too.
const FNV_PRIME: u32 = 0x0100_0193;

#[must_use]
pub fn page_digest_of(bytes: &[u8]) -> u32 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// One `$5460` gate answer folded into a running value, so a whole ride's gate
/// stream fits in one `u32`.
///
/// Both halves of the differential fold their own stream with this same
/// function — the domain inside [`Screen::shrapnel_gate`], the machine harness at
/// its `jsr $534D` boundary — so two equal folds mean the two sides asked the
/// **same questions of the same page in the same order**, which is the freshness
/// claim; equal frame-boundary pages alone cannot say it. Chained on
/// [`page_digest_of`]'s FNV-1a, so a caller can seed it with any running value.
///
/// Like the page digest this is a pointer, not a checksum: a 32-bit collision
/// loosens the witness, it cannot make a wrong stream look right.
#[must_use]
pub fn gate_probe_fold(prev: u32, row: u8, col: u8, opened: bool, page_digest: u32) -> u32 {
    let fields = [
        row,
        col,
        u8::from(opened),
        (page_digest >> 24) as u8,
        (page_digest >> 16) as u8,
        (page_digest >> 8) as u8,
        page_digest as u8,
    ];
    let mut hash = prev;
    let mut index = 0;
    while index < fields.len() {
        hash ^= u32::from(fields[index]);
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

/// One `$5460` gate call's **place in the frame** folded into a running value.
///
/// [`gate_probe_fold`] says the two sides asked the same questions of the same page in
/// the same order; it cannot say **when in the frame** each question was asked, because
/// every store here is an `eor` and `eor` commutes — a side that repainted the frame in
/// a different order ends on the identical page (the lesson 【P167a】/【P168a】 learned
/// for writes and 【P170a】 for the shell's readings, now on this gate). This fold mixes
/// in how many page-byte changes this side had already taken when the gate answered, so
/// equal position folds mean **each gate answered between the same two writes**.
///
/// `writes_before_read` is [`Screen::page_changes`]`().len()` for a [`Screen`], and the
/// running count of the board's own in-frame page diff for the machine.
///
/// The tag byte is `'A'` — the next one after [`shell_probe_position_fold`]'s `'@'` — so
/// a gate position stream can never look equal to the shell position stream, nor to the
/// [`gate_probe_fold`] reading stream it pairs with. Like those, a pointer, not a
/// checksum.
#[must_use]
pub fn gate_probe_position_fold(prev: u32, row: u8, col: u8, writes_before_read: u32) -> u32 {
    let fields = [
        b'A',
        row,
        col,
        (writes_before_read >> 24) as u8,
        (writes_before_read >> 16) as u8,
        (writes_before_read >> 8) as u8,
        writes_before_read as u8,
    ];
    let mut hash = prev;
    let mut index = 0;
    while index < fields.len() {
        hash ^= u32::from(fields[index]);
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

/// One `$4C8E` para gate reading folded into a running value.
///
/// The para drawer's four tail stores each ask their question of **one byte at a
/// known page address** (`LDA ($76),Y` before `EOR`/`STA`), so this stream keys on
/// that address rather than on the `(row, column)` pair [`gate_probe_fold`] keys
/// the `$5460` stream on: the address is what both sides hold independently — the
/// machine has `$76:$77` plus `Y`, a [`Screen`] recomputes it through
/// [`line_address_raw`] — and it also pins the row-table resolution, which a
/// `(row, column)` pair would not.
///
/// The fold starts with a `'P'` tag byte so a para stream can never look equal to
/// an shrapnel stream by accident. Like the other folds this is a pointer, not a
/// checksum: a collision loosens the witness, it cannot make a wrong stream right.
#[must_use]
pub fn para_gate_fold(prev: u32, addr: u16, opened: bool, page_digest: u32) -> u32 {
    let fields = [
        b'P',
        (addr >> 8) as u8,
        addr as u8,
        u8::from(opened),
        (page_digest >> 24) as u8,
        (page_digest >> 16) as u8,
        (page_digest >> 8) as u8,
        page_digest as u8,
    ];
    let mut hash = prev;
    let mut index = 0;
    while index < fields.len() {
        hash ^= u32::from(fields[index]);
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

/// One `$4C8E` para reading's **place in its frame's write stream**, folded in (【P172a】).
///
/// The companion to [`para_gate_fold`], and needed for the same reason the shell's
/// [`shell_probe_position_fold`] and the gate's [`gate_probe_position_fold`] are: a
/// para pass is pure `eor`, `eor` commutes, and each of the four tail readings is
/// taken *between* two of the pass's own stores — so a side that painted the frame in
/// another order can end on the identical page while its readings sit between entirely
/// different writes. Equal position folds therefore mean each reading was taken
/// **between the same two page changes of the frame**.
///
/// `writes_before_read` is [`Screen::page_changes`]`().len()` at the instant of the
/// reading, which for this stream is taken *before* the store that reading gates — so
/// the head rows of the same pass are already counted and the pass's own earlier tail
/// stores are too. That interleaving is the whole content of the stream: a para's
/// readings are not one moment in the frame but four.
///
/// The tag byte is `'B'`, which no other fold in this file uses, so a para position
/// stream can never look equal to the para reading stream (`'P'`) it pairs with, nor to
/// a shell position stream (`'@'`). Like the others this is a pointer, not a checksum.
#[must_use]
pub fn para_probe_position_fold(prev: u32, addr: u16, writes_before_read: u32) -> u32 {
    let fields = [
        b'B',
        (addr >> 8) as u8,
        addr as u8,
        (writes_before_read >> 24) as u8,
        (writes_before_read >> 16) as u8,
        (writes_before_read >> 8) as u8,
        writes_before_read as u8,
    ];
    let mut hash = prev;
    let mut index = 0;
    while index < fields.len() {
        hash ^= u32::from(fields[index]);
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

/// One `$5F70` shell-probe reading folded into a running value.
///
/// The shell frame reads the page at **every step of every live record**, so this
/// stream is the widest of the three folded readers and the one P71 measured going
/// stale from outside the routine: `$5F58` steps the record and only *then* probes,
/// and the routine paints the page itself (`$5ECA` erases the record's entry pixel
/// before its step loop, `$5F9B` draws a survivor's exit pixel after it). Keyed on
/// the page address like [`para_gate_fold`] — the machine has `$76:$77` plus `Y`, a
/// [`Screen`] recomputes the same address through [`hires_line`] and the x tables —
/// so equal folds say the two sides read **the same bytes of the same page in the
/// same order**, which is exactly the freshness claim equal frame-boundary pages
/// cannot make.
///
/// The tag byte is `'A'` (the probe is literally `and ($76),Y`), so a shell stream
/// can never look equal to a para (`'P'`) or shrapnel stream by accident. Like the
/// other folds this is a pointer, not a checksum.
#[must_use]
pub fn shell_probe_fold(prev: u32, addr: u16, opened: bool, page_digest: u32) -> u32 {
    let fields = [
        b'A',
        (addr >> 8) as u8,
        addr as u8,
        u8::from(opened),
        (page_digest >> 24) as u8,
        (page_digest >> 16) as u8,
        (page_digest >> 8) as u8,
        page_digest as u8,
    ];
    let mut hash = prev;
    let mut index = 0;
    while index < fields.len() {
        hash ^= u32::from(fields[index]);
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

/// One `$5F70` reading's **place in its frame's write stream**, folded in.
///
/// [`shell_probe_fold`] says a reading was taken of a page whose digest matched; a
/// digest cannot say *where in the frame* it was taken, because XOR draws commute —
/// two sides can paint the same frame in different orders and land on the same page,
/// and a reading from either page can carry the same digest. 【P167a】 caught that for
/// writes (the flier's alternating erase/draw) and 【P168a】 again for the gun base;
/// this fold is the same law applied to **reads**.
///
/// `writes_before_read` is how many page-byte changes this side had already taken in
/// the current frame when the reading was taken — for a [`Screen`] that is
/// [`Screen::page_changes`]`().len()` at the moment of the probe, and for the board it
/// is the running count of its in-frame page diff. Equal position folds therefore mean
/// the two sides took **each reading between the same two writes**, which is the
/// in-frame read-moment claim; equal boundary pages, or even equal reading streams,
/// cannot make it.
///
/// The tag byte is `'@'` so a position stream can never look equal to the reading
/// stream it pairs with. Like the others this is a pointer, not a checksum.
#[must_use]
pub fn shell_probe_position_fold(prev: u32, addr: u16, writes_before_read: u32) -> u32 {
    let fields = [
        b'@',
        (addr >> 8) as u8,
        addr as u8,
        (writes_before_read >> 24) as u8,
        (writes_before_read >> 16) as u8,
        (writes_before_read >> 8) as u8,
        writes_before_read as u8,
    ];
    let mut hash = prev;
    let mut index = 0;
    while index < fields.len() {
        hash ^= u32::from(fields[index]);
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

/// Two pages are equal when their bytes are. The draw log is deliberately left
/// out of that question — see [`Screen::draw_log`].
impl PartialEq for Screen {
    fn eq(&self, other: &Self) -> bool {
        self.page == other.page
    }
}

impl Eq for Screen {}

/// One arrival at the bomb drawer's merge body `$6A87`, as this frame issued it.
///
/// `$69D6` wraps every live record with two `jsr $6A87` calls — `$69E3`/`$69F4`
/// erases where the record was drawn last frame with `$7F` clear, `$69FF`/`$6A0F`
/// draws where it stands with `$7F` set — and both calls run the **same** body, so
/// the page alone cannot tell the pair apart: an erase that re-lights the same
/// bytes the draw would leave looks identical in the bytes, and a pass that never
/// ran shows up only one frame late. This record is what makes the two passes and
/// their order observable while the frame runs;
/// `sabotage-semantic`'s `domain_leg_arrival_tests` compares it against the
/// machine's own arrivals at `$6A87`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BombDrawArrival {
    /// `false` = the erase pass (`$7F` clear at `$69DB`), `true` = the armed draw
    /// pass (`$6A01 inc $7F`).
    pub arm: bool,
    /// `$77` at entry: the sprite's top row.
    pub row: u8,
    /// `Y` at entry: the sprite's left column, a page byte offset.
    pub col: u8,
    /// The eight bytes the pass merges, by value: [`crate::updates`] picks them
    /// with the record's frame index, the machine picks them with `X` out of the
    /// `$6BC7` table, so comparing bytes is the comparison that means something.
    pub sprite: [u8; 8],
    /// **The freshness fact**: [`page_digest_of`] over the whole page as it stood
    /// the moment before this pass merged — not at the frame boundary, and not
    /// after this pass.
    ///
    /// `$69D6` runs both of a record's passes inside one frame, and slot 0's
    /// passes rewrite the page before slot 1's run, so "which page did this pass
    /// read" is a separate fact from "what did the frame leave". A caller fed the
    /// frame-boundary page instead merges the same bytes to the same addresses
    /// and can still answer its collision question on a page the machine never
    /// showed it — [`crate::updates::bomb_sprite_passes`] takes the page by
    /// `&mut` and reads it, so the only way to tell the two feeds apart is to
    /// write down what was there. `sabotage-semantic`'s
    /// `domain_bomb_freshness_tests` compares this against a digest of the
    /// machine's RAM at `jsr $6A87`. Recorded only while armed.
    pub page_digest: u32,
    /// The page bytes sitting at this pass's **eight merge addresses** the moment
    /// before it merged, in merge order (row-major, left byte then right byte).
    ///
    /// 【P115a】`page_digest` says *which page* this pass read; these eight bytes
    /// say what that page held exactly where the pass was about to write, which is
    /// the byte-cause half of the same instant. `lit != 0` is the contact condition
    /// (`$6AA7 cmp $6BCE,X`), and `lit == sprite` says the byte was lit with this
    /// record's own sprite and nothing else. `sabotage-semantic`'s
    /// `domain_leg_arrival_tests` fills the same eight bytes from the machine's RAM
    /// at `jsr $6A87`, so the existing arrival equality pins them too.
    ///
    /// An address that leaves the page keeps `0`: [`Screen::xor_draw`] panics on
    /// the same address a frame later, and no record the game can reach gets there.
    pub page_before: [u8; BOMB_SPRITE_BYTES],
}

impl BombDrawArrival {
    const EMPTY: Self = Self {
        arm: false,
        row: 0,
        col: 0,
        sprite: [0; 8],
        page_digest: 0,
        page_before: [0; BOMB_SPRITE_BYTES],
    };
}

/// Two passes for each of the game's two bomb records: the most one frame can
/// issue, so this window holds a whole frame without an allocator and
/// [`BombDrawLog::overflow`] is an invariant rather than a growth path.
pub const BOMB_DRAW_LOG_CAPACITY: usize = 2 * crate::BOMB_SLOTS;

/// A fixed window over one frame's [`BombDrawArrival`]s, in issue order.
#[derive(Clone, Copy, Debug)]
pub struct BombDrawLog {
    entries: [BombDrawArrival; BOMB_DRAW_LOG_CAPACITY],
    len: usize,
    armed: bool,
    overflow: usize,
    contacts_erase: u32,
    contacts_draw: u32,
    contacts_erase_own: u32,
    contacts_erase_mixed: u32,
    contacts_draw_own: u32,
    contacts_draw_mixed: u32,
    /// 【P116a】The first **mixed** erase-pass contact of this window, if any: the one
    /// byte the frame's erase cancelled that its own record did not light.
    mixed_erase: Option<MixedContact>,
}

impl BombDrawLog {
    const EMPTY: Self = Self {
        entries: [BombDrawArrival::EMPTY; BOMB_DRAW_LOG_CAPACITY],
        len: 0,
        armed: false,
        overflow: 0,
        contacts_erase: 0,
        contacts_draw: 0,
        contacts_erase_own: 0,
        contacts_erase_mixed: 0,
        contacts_draw_own: 0,
        contacts_draw_mixed: 0,
        mixed_erase: None,
    };

    /// The frame's passes in the order they were issued.
    #[must_use]
    pub fn arrivals(&self) -> &[BombDrawArrival] {
        &self.entries[..self.len]
    }

    /// Whether anything was recorded this window: a disarmed log always reads
    /// empty, so a witness that forgot to arm itself sees silence, not noise.
    #[must_use]
    pub fn is_armed(&self) -> bool {
        self.armed
    }

    /// Arrivals beyond [`BOMB_DRAW_LOG_CAPACITY`] — a frame that drew more times
    /// than `$69D6` has records to draw. Zero is the only sane reading.
    #[must_use]
    pub fn overflow(&self) -> usize {
        self.overflow
    }

    /// Merged bytes whose stored value came out non-zero on an **erase** pass, which
    /// is exactly what makes the machine enter the collision helper `$6AC9`: the
    /// erase pass runs with `$7F` clear, so every one of these arrivals leaves at
    /// `$6AD6 BEQ $6B1C` and never reaches the `$6AE2` scan.
    ///
    /// Counted per pass rather than per arrival, and unlike
    /// [`BombDrawLog::arrivals`] these two counters are not capped by
    /// [`BOMB_DRAW_LOG_CAPACITY`] — a witness that only needs the totals cannot be
    /// blinded by a window that filled up. Recorded only while armed.
    #[must_use]
    pub fn contacts_erase(&self) -> u32 {
        self.contacts_erase
    }

    /// The same count for the armed **draw** pass (`$6A01 inc $7F`), whose arrivals
    /// are the only ones that can reach the kill scan.
    #[must_use]
    pub fn contacts_draw(&self) -> u32 {
        self.contacts_draw
    }

    /// 【P115a】How many of [`BombDrawLog::contacts_erase`] were **self-caused** -
    /// the page byte before the merge equalled this pass's own sprite byte, so the
    /// byte held nothing but this record's last-frame draw. By construction
    /// `own + mixed == contacts_erase`, and [`SpriteContacts::own_sprite`] is the
    /// per-pass source of the number.
    #[must_use]
    pub fn contacts_erase_own(&self) -> u32 {
        self.contacts_erase_own
    }

    /// 【P115a】The erase-pass contacts whose byte was lit with something else in it
    /// too - the residue that "the erase pass just sees its own sprite" would not
    /// explain.
    #[must_use]
    pub fn contacts_erase_mixed(&self) -> u32 {
        self.contacts_erase_mixed
    }

    /// 【P115a】[`BombDrawLog::contacts_draw`] split the same way: how many of the
    /// armed pass's contacts were self-caused.
    #[must_use]
    pub fn contacts_draw_own(&self) -> u32 {
        self.contacts_draw_own
    }

    /// The first mixed erase-pass contact this window recorded, if any. 【P116a】
    /// This is the one byte the frame's erase cancelled that the erasing record
    /// did not light itself, and [`MixedContact::owner`] names who did.
    #[must_use]
    pub fn mixed_erase(&self) -> Option<MixedContact> {
        self.mixed_erase
    }

    /// 【P115a】The armed pass's contacts that shared their byte with another
    /// drawer's pixels. These are the contacts the `$6AE2` scan actually tests
    /// against a shell record, so this is the number that says what the kill scan
    /// is really being asked about.
    #[must_use]
    pub fn contacts_draw_mixed(&self) -> u32 {
        self.contacts_draw_mixed
    }
}

/// What one [`Screen`] was asked at its `$5460` gates, and what it answered.
///
/// [`Screen::shrapnel_gate`] is the only place a fragment's collision leg can see
/// the page, and its answer is a function of the page **at that instant**: slot
/// *i*'s gate sees slot *i-1*'s draw, and the frame-start erase pass has already
/// taken the frame's own fragments down. This accumulator is how a witness tells
/// a live-page feed from a once-per-frame feed without keeping every page: each
/// call folds `(row, column, answer, page digest)` through
/// [`gate_probe_fold`]. Opt-in like [`Screen::bomb_draw_log`] — unarmed it
/// writes nothing, so ordinary callers pay no digest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GateProbe {
    /// Whether calls are being folded. Reading a disarmed probe is silence, not
    /// evidence, which is why [`GateProbe::armed`] is visible.
    pub armed: bool,
    /// Gate calls answered.
    pub calls: u32,
    /// Of those, how many opened (`any(bitmap[k] & $7F & page[k])` non-zero).
    pub opened: u32,
    /// The order-sensitive fold over every call, per [`gate_probe_fold`].
    pub fold: u32,
    /// 【P171a】The order-sensitive fold over every call's **position in this frame's
    /// write stream**, per [`gate_probe_position_fold`].
    ///
    /// The count it folds is the frame's own page-change count, so this says nothing
    /// unless the page-change log is armed too ([`Screen::arm_page_change_log`]) —
    /// unarmed that count stays zero and this fold is a constant. It is folded from
    /// inside [`Screen::shrapnel_gate`], which is the only place the gate's answer and
    /// the page's state between writes are both in hand.
    pub position_fold: u32,
}

impl GateProbe {
    /// A fresh, disarmed probe. A `const` of its own so [`Screen::new`] can stay
    /// a `const fn` on the project's MSRV, where `Default::default` is not.
    pub const EMPTY: Self = Self {
        armed: false,
        calls: 0,
        opened: 0,
        fold: 0,
        position_fold: 0,
    };
}

/// What one [`Screen`] was asked at its `$4C8E` para gates, and what it answered.
///
/// [`Screen::para_sprite_pass_probed`] is the only place a falling paratrooper's
/// draw leg can ask `check_fall_hit`'s question, and each of its four readings is
/// taken **before that store writes**, so gate *k* sees the drawer's own earlier
/// stores, its own erase leg, and every record whose legs ran earlier in the same
/// segment. Each reading folds `(page address, answered-open, page digest)` through
/// [`para_gate_fold`], so a witness can tell a live-page feed from a
/// once-per-frame feed without holding every page. Opt-in like [`GateProbe`]:
/// unarmed it writes nothing.
///
/// The erase leg is deliberately **not** in this stream — `$4C4A` runs the same
/// four stores with no compare on any path — which is why
/// [`Screen::para_sprite_pass`] (the entry a frame uses for `$4B7A`) never folds,
/// and [`Screen::para_sprite_pass_probed`] (the entry it uses for `$4B97`) does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParaGateProbe {
    /// Whether readings are being folded. Reading a disarmed probe is silence, not
    /// evidence.
    pub armed: bool,
    /// Gated stores whose byte this page answered — four per draw pass whose leg
    /// reached the page, fewer when a row's address left it.
    pub calls: u32,
    /// Of those, how many read a **non-zero** byte, i.e. how many times the machine
    /// would have run `jsr $4CE6`.
    pub opened: u32,
    /// Gated stores whose address this page does not carry. The domain cannot
    /// answer those, and folds them as closed: a non-zero count says the stream is
    /// only conditionally equal, so a witness reads this before it trusts `fold`.
    pub off_page: u32,
    /// The order-sensitive fold over every reading, per [`para_gate_fold`].
    pub fold: u32,
    /// 【P172a】The order-sensitive fold over every reading's **position in this frame's
    /// write stream**, per [`para_probe_position_fold`].
    ///
    /// The count it folds is the frame's own page-change count, so this says nothing
    /// unless the page-change log is armed too ([`Screen::arm_page_change_log`]) —
    /// unarmed that count stays zero and this fold is a constant. Unlike
    /// [`GateProbe::position_fold`], which describes one read-only call per slot, this
    /// one is taken before each reading's own store, so a single para pass contributes
    /// four *different* positions to the stream.
    pub position_fold: u32,
}

impl ParaGateProbe {
    /// A fresh, disarmed probe; see [`GateProbe::EMPTY`] for why this is a `const`.
    pub const EMPTY: Self = Self {
        armed: false,
        calls: 0,
        opened: 0,
        off_page: 0,
        fold: 0,
        position_fold: 0,
    };
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

/// `$5C9D`: the scoreboard's digit bitmaps, **stride 8, seven bytes used**.
///
/// `do_draw_score` computes `X = digit * 8` (`$5C43-$5C46` three `ASL A` after the
/// nibble is shifted out) and then reads `$5C9D,X .. $5CA3,X` — seven bytes per
/// digit — so the eighth byte of each entry is never read. It is `$7F` for digits
/// 0-8, and for digit 9 it is `$5CEC`, `init_game`'s first opcode (`A2`, `LDX
/// #$48`): a stride the drawer rounds up, not ten eight-byte records. This table is
/// therefore 79 bytes (`$5C9D..$5CEB`) and indexed `digit * 8 + row`, which is the
/// machine's own arithmetic rather than a tidier `digit * 7` one.
///
/// `sabotage-semantic`'s `domain_screen_pin_tests` pins every byte against the
/// machine's RAM at `$5C9D`.
/// `$5C9D`: the address the machine's own digit-glyph table sits at, and the base
/// `do_draw_score` indexes as `$5C9D + digit * 8`. The domain holds the table's
/// *bytes* in [`SCORE_GLYPHS`]; this names where in ROM those bytes live, so a
/// diagnostic can say which address the machine would read without spelling the
/// number out at the call site. Pinned byte-for-byte against machine RAM at
/// `$5C9D` by `sabotage-semantic`'s `domain_screen_pin_tests`.
pub const SCORE_GLYPH_ROM_BASE: u16 = 0x5c9d;

#[rustfmt::skip]
pub static SCORE_GLYPHS: [u8; 79] = [
    // 0            1            2            3
    0x1c, 0x22, 0x22, 0x22, 0x22, 0x22, 0x1c, 0x7f,
    0x08, 0x0c, 0x08, 0x08, 0x08, 0x08, 0x1c, 0x7f,
    0x1c, 0x22, 0x20, 0x10, 0x08, 0x04, 0x3e, 0x7f,
    0x1c, 0x22, 0x20, 0x1c, 0x20, 0x22, 0x1c, 0x7f,
    // 4            5            6            7
    0x10, 0x18, 0x14, 0x12, 0x3e, 0x10, 0x10, 0x7f,
    0x3e, 0x02, 0x02, 0x1e, 0x20, 0x20, 0x1e, 0x7f,
    0x1c, 0x22, 0x02, 0x1e, 0x22, 0x22, 0x1c, 0x7f,
    0x3e, 0x20, 0x10, 0x08, 0x04, 0x04, 0x04, 0x7f,
    // 8            9 (no eighth byte: $5CEC is code)
    0x1c, 0x22, 0x22, 0x1c, 0x22, 0x22, 0x1c, 0x7f,
    0x1c, 0x22, 0x22, 0x3c, 0x20, 0x22, 0x1c,
];

/// The digits a scoreboard pass draws: four, taken **high nibble first** out of the
/// `$5BE1:$5BE0` pair, which is why the most significant digit is the leftmost
/// column. `do_draw_score` loops `Y = $11..=$14` (`$5C97 CPY #$15 / BCC`).
pub const SCORE_DIGITS: usize = 4;

/// The page column of the leftmost score digit: the loop's `Y` starts at `#$11`
/// (`$5C1E`) and each digit takes one byte per row.
pub const SCORE_FIRST_COLUMN: u8 = 0x11;

/// The first of the seven rows the score occupies, and their count. The routine
/// hard-codes the seven absolute bases `$3350`, `$3750`, `$3B50`, `$3F50`, `$23D0`,
/// `$27D0`, `$2BD0`, and those are **exactly** [`hires_line`] of rows
/// 180-186 — verified, not assumed, in `screen::tests` against this crate's own
/// pinned row tables and in `domain_screen_pin_tests` against machine RAM. The
/// scoreboard is the bottom of the page and it straddles an eight-row bank boundary
/// (which is why the bases jump from `$3F50` back down to `$23D0`), so this is a
/// row range rather than an arithmetic run of addresses.
pub const SCORE_FIRST_ROW: u8 = 180;
/// Seven glyph rows per digit (`$5C57..$5C93` is seven `lda`/`eor`/`sta` triples).
pub const SCORE_GLYPH_ROWS: usize = 7;

/// The seven bases `do_draw_score` writes, as the machine spells them. Kept as a
/// constant so the row-range reading above has something to be checked against;
/// [`Screen::score_pass`] itself goes through [`hires_line`].
pub const SCORE_ROW_BASES: [u16; SCORE_GLYPH_ROWS] =
    [0x3350, 0x3750, 0x3b50, 0x3f50, 0x23d0, 0x27d0, 0x2bd0];

/// The bomb sprite's byte count: `$6A89 sta $79` with `#$04` rows of two bytes.
/// The cap on a pass's contact log, and the width of [`crate::rules::BOMB_IMAGES`]
/// entries.
pub const BOMB_SPRITE_BYTES: usize = 8;

/// The number of turret angles `redraw_gun`'s row-offset table covers: `$469D` runs
/// to `$46D4` — 56 entries, one per angle, pinned byte for byte against the
/// machine's RAM in `sabotage-semantic`'s `domain_screen_pin_tests`.
pub const GUN_ANGLES: usize = 56;

/// `$469D-$46D4`: angle → **byte** offset into the address table at `$46D5`
/// (`$462C ldy gun_row_off,x`). Every value is even and runs `0`..=`$26`, so the
/// 56 angles share 20 sprite windows in runs of three — and angle 0 is its own
/// entry (`$26`, the last one), which is `gun_erase`: the vertical pose has no
/// picture of its own, so arriving at angle 0 erases the old barrel and draws
/// nothing. Angles 1 and 2 read `$00` (offset `0`), not a hole in the table.
#[rustfmt::skip]
pub static GUN_ROW_OFF: [u8; GUN_ANGLES] = [
    0x26, 0x00, 0x00, 0x02, 0x02, 0x02, 0x04, 0x04, 0x04, 0x06, 0x06, 0x06, 0x08, 0x08,
    0x08, 0x0A, 0x0A, 0x0A, 0x0C, 0x0C, 0x0C, 0x0E, 0x0E, 0x0E, 0x10, 0x10, 0x10, 0x12,
    0x12, 0x12, 0x14, 0x14, 0x14, 0x16, 0x16, 0x16, 0x18, 0x18, 0x18, 0x1A, 0x1A, 0x1A,
    0x1C, 0x1C, 0x1C, 0x1E, 0x1E, 0x1E, 0x20, 0x20, 0x20, 0x22, 0x22, 0x22, 0x24, 0x24,
];

/// The address table's entry count: the `$46D5`/`$46D6` pairs up to `$46FC`.
pub const GUN_SPRITE_COUNT: usize = 20;

/// One gun sprite: `12` screen rows of four bytes, read straight through by the
/// redraw loop (`$4659-$468F`, `$7C` walking `0..48`).
pub const GUN_SPRITE_BYTES: usize = 48;

/// The first sprite window's address and the stride between windows: `gun_addrs`
/// is `GUN_IMAGE_BASE + GUN_SPRITE_STRIDE * i` for `i < 19`, and the last entry
/// is [`GUN_ERASE_IMAGE`] instead. Both facts are asserted against the machine's
/// bytes in `domain_screen_pin_tests`, so these constants describe the table
/// rather than restate it.
pub const GUN_IMAGE_BASE: u16 = 0x472d;
pub const GUN_SPRITE_STRIDE: u16 = 0x30;
/// `gun_erase` (`$46FD`): forty-eight `$00`. XORed against a real sprite it is that
/// sprite's eraser, which is why it is the entry angle 0 selects.
pub const GUN_ERASE_IMAGE: u16 = 0x46fd;

/// The 20 sprite windows, in `GUN_ROW_OFF` order (index `= offset / 2`). Entry
/// [`GUN_SPRITE_COUNT`]`- 1` is [`GUN_ERASE_IMAGE`]`'s forty-eight `$00`, kept as data
/// because the routine reads it through the same pointer path as the pictures.
#[rustfmt::skip]
pub static GUN_SPRITES: [[u8; GUN_SPRITE_BYTES]; GUN_SPRITE_COUNT] = [
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
     0x80, 0x80, 0x80, 0x80, 0x80, 0xA0, 0x85, 0x80, 0x80, 0xA8, 0xF5, 0xBF, 0x80, 0xA8, 0xD5, 0xFF, 0x80, 0xAA, 0xD5, 0xFF, 0x80, 0xAA, 0xD5, 0xBF],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
     0x80, 0x80, 0x80, 0xBE, 0x80, 0xA0, 0xF5, 0xFF, 0x80, 0xA8, 0xF5, 0xFF, 0x80, 0xA8, 0xD5, 0xBF, 0x80, 0xAA, 0xD5, 0x83, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xA0, 0x80, 0x80, 0x80, 0xFC,
     0x80, 0x80, 0xC0, 0xFF, 0x80, 0xA0, 0xF5, 0xFF, 0x80, 0xA8, 0xF5, 0x9F, 0x80, 0xA8, 0xD5, 0x83, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x98, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80, 0xC0, 0xBF,
     0x80, 0x80, 0xF0, 0x9F, 0x80, 0xA0, 0xF5, 0x87, 0x80, 0xA8, 0xF5, 0x81, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x8C, 0x80, 0x80, 0x80, 0x9E, 0x80, 0x80, 0x80, 0x9F, 0x80, 0x80, 0xE0, 0x9F, 0x80, 0x80, 0xF0, 0x8F,
     0x80, 0x80, 0xF8, 0x83, 0x80, 0xA0, 0xF5, 0x81, 0x80, 0xA8, 0xB5, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x87, 0x80, 0x80, 0xC0, 0x8F, 0x80, 0x80, 0xE0, 0x87, 0x80, 0x80, 0xF0, 0x83, 0x80, 0x80, 0xF8, 0x83,
     0x80, 0x80, 0xFC, 0x81, 0x80, 0xA0, 0xF5, 0x80, 0x80, 0xA8, 0xB5, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xF0, 0x81, 0x80, 0x80, 0xF0, 0x83, 0x80, 0x80, 0xF8, 0x81, 0x80, 0x80, 0xF8, 0x81, 0x80, 0x80, 0xFC, 0x80,
     0x80, 0x80, 0xFE, 0x80, 0x80, 0xA0, 0xB5, 0x80, 0x80, 0xA8, 0xB5, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0xB8, 0x80, 0x80, 0x80, 0xFC, 0x80, 0x80, 0x80, 0xFC, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80, 0x80, 0xBE, 0x80,
     0x80, 0x80, 0x9F, 0x80, 0x80, 0xA0, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x8E, 0x80, 0x80, 0x80, 0x9F, 0x80, 0x80, 0x80, 0x9F, 0x80, 0x80, 0x80, 0x9F, 0x80, 0x80, 0xC0, 0x8F, 0x80, 0x80, 0xC0, 0x8F, 0x80,
     0x80, 0xC0, 0x8F, 0x80, 0x80, 0xA0, 0x85, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0xC0, 0x83, 0x80, 0x80, 0xE0, 0x87, 0x80, 0x80, 0xE0, 0x87, 0x80, 0x80, 0xE0, 0x87, 0x80, 0x80, 0xE0, 0x87, 0x80, 0x80, 0xE0, 0x87, 0x80,
     0x80, 0xE0, 0x87, 0x80, 0x80, 0xA0, 0x85, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0xF0, 0x80, 0x80, 0x80, 0xF8, 0x81, 0x80, 0x80, 0xF8, 0x81, 0x80, 0x80, 0xF8, 0x81, 0x80, 0x80, 0xF0, 0x83, 0x80, 0x80, 0xF0, 0x83, 0x80,
     0x80, 0xF0, 0x83, 0x80, 0x80, 0xA0, 0x85, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x9C, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80, 0x80, 0xFC, 0x80, 0x80, 0x80, 0xFC, 0x80, 0x80, 0x80, 0xFC, 0x80, 0x80,
     0x80, 0xF8, 0x81, 0x80, 0x80, 0xA8, 0x85, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x8F, 0x80, 0x80, 0xC0, 0x8F, 0x80, 0x80, 0x80, 0x9F, 0x80, 0x80, 0x80, 0x9F, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80,
     0x80, 0xFE, 0x80, 0x80, 0x80, 0xAC, 0x85, 0x80, 0x80, 0xAC, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xE0, 0x81, 0x80, 0x80, 0xF0, 0x83, 0x80, 0x80, 0xE0, 0x87, 0x80, 0x80, 0xC0, 0x8F, 0x80, 0x80, 0xC0, 0x9F, 0x80, 0x80,
     0x80, 0xBF, 0x80, 0x80, 0x80, 0xAE, 0x85, 0x80, 0x80, 0xAC, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0xB0, 0x80, 0x80, 0x80, 0xF8, 0x80, 0x80, 0x80, 0xF8, 0x81, 0x80, 0x80, 0xF8, 0x87, 0x80, 0x80, 0xF0, 0x8F, 0x80, 0x80,
     0xC0, 0x9F, 0x80, 0x80, 0x80, 0xAF, 0x85, 0x80, 0x80, 0xAC, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x98, 0x80, 0x80, 0x80, 0xFC, 0x80, 0x80, 0x80, 0xFC, 0x83, 0x80, 0x80,
     0xF8, 0x8F, 0x80, 0x80, 0xE0, 0xAF, 0x85, 0x80, 0x80, 0xAF, 0x95, 0x80, 0x80, 0xA8, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x84, 0x80, 0x80, 0x80, 0xBE, 0x80, 0x80, 0x80,
     0xFE, 0x83, 0x80, 0x80, 0xFE, 0xAF, 0x85, 0x80, 0xF8, 0xAF, 0x95, 0x80, 0xC0, 0xAB, 0x95, 0x80, 0x80, 0xAA, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
     0xFC, 0x80, 0x80, 0x80, 0xFE, 0xAF, 0x85, 0x80, 0xFE, 0xAF, 0x95, 0x80, 0xFC, 0xAB, 0x95, 0x80, 0xC0, 0xAB, 0xD5, 0x80, 0x80, 0xAA, 0xD5, 0x80],
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
     0x80, 0x80, 0x80, 0x80, 0x80, 0xA0, 0x85, 0x80, 0xFC, 0xAF, 0x95, 0x80, 0xFE, 0xAB, 0x95, 0x80, 0xFE, 0xAB, 0xD5, 0x80, 0xFC, 0xAB, 0xD5, 0x80],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
     0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], // gun_erase
];

/// The redraw's screen window: rows `$9D..$A8` (`$464D ldx #$9D` up to the
/// `cpx #$A9` at `$4692`), byte columns `$11..$14` (the four hardcoded `ldy #$11`
/// … `#$14` per row). The columns are [`SCORE_FIRST_COLUMN`]`..` its third
/// neighbour: the gun sits under the scoreboard's four columns, which is why a
/// score redraw and a gun swing can touch the same byte.
pub const GUN_FIRST_ROW: u8 = 0x9d;
pub const GUN_ROWS: usize = 12;
pub const GUN_FIRST_COLUMN: u8 = 0x11;

/// `draw_gun_base` (`$6C31-$6C5A`): the pedestal under the barrel. Unlike the
/// barrel it has **no sprite table** — the routine XORs three immediates.
///
/// It walks `LDX #$AE` (`$6C33`) down while `cpx #$A9`/`bcs $6C35` (`$6C56/$6C58`)
/// holds, and uses X **directly as the row index** into the very same
/// [`line_address_raw`] table pair the rest of the game reads (`$4D5E` lo /
/// `$4E1E` hi). So the loop bounds `$A9`/`$AE` *are* hires rows 169 and 174:
/// the pedestal occupies the six rows directly under [`GUN_FIRST_ROW`]'s
/// twelve-row window, which is why barrel and pedestal tile instead of
/// overlapping.
pub const GUN_BASE_FIRST_ROW: u8 = 0xa9;
/// `$6C33 ldx #$AE` — the row `draw_gun_base` **starts** its walk at, walking `DEX` down
/// to [`GUN_BASE_FIRST_ROW`] (`$6C56 cpx #$A9` / `$6C58 bcs`). The pedestal's six rows are
/// therefore stored **top-of-address-last**: the routine's very first store is at the
/// `GUN_BASE_WALK_START_ROW` line and its last at the [`GUN_BASE_FIRST_ROW`] line.
///
/// This is a separate constant from [`GUN_BASE_FIRST_ROW`] on purpose. The six rows and 18
/// stores are the same set either way, and because the merge is XOR the **final page is
/// identical** if you walk the other direction — so nothing a boundary reading can see
/// (whole-page equality, store counts) distinguishes the two orders. 【P167a】's in-frame
/// page-change stream is what caught it: at f5,054 the pedestal accounted for all 18 writes
/// of the frame's only ordering residual, the machine starting at `$3AE2` (row $AE) and the
/// domain at `$26E2` (row $A9).
pub const GUN_BASE_WALK_START_ROW: u8 = 0xae;
pub const GUN_BASE_ROWS: usize = 6;
/// `$6C33 ldy #$12` — and the routine walks Y up to `$14` only through
/// `iny`/`iny`/`dey`/`dey`, so its three columns are `$12..=$14`.
pub const GUN_BASE_FIRST_COLUMN: u8 = 0x12;
/// The three XOR constants in column order: `$6C3F lda #$AA`,
/// `$6C46 lda #$D5`, `$6C4D lda #$80`. They are **immediates in the code**, not
/// RAM bytes, so unlike [`SCORE_GLYPHS`] they cannot drift at runtime.
pub const GUN_BASE_MASKS: [u8; 3] = [0xaa, 0xd5, 0x80];
/// `init_game`'s fresh-page ground strip (`$5D95-$5DB4`): the two bottom rows
/// only, and only columns 1..=[`INIT_GROUND_LAST_COLUMN`].
///
/// The loop runs X=`$BF` down to `$BE` (`$5DB1 DEX` / `$5DB2 CPX #$BE` / `$5DB4
/// BEQ`), X again the **direct** row index into the [`line_address_raw`] pair —
/// the third routine in a row that treats a loop bound as a row number (the
/// shrapnel drawer, `draw_gun_base`, and this). So a fresh game's ground is two
/// rows thick, and **column 0 stays dark**: the inner walk is `LDY #$24` down
/// through a `DEY`/`BNE` that tests zero *after* the second store, so it stops
/// at Y=1 and never writes column 0.
pub const INIT_GROUND_ROWS: [u8; 2] = [0xbf, 0xbe];
pub const INIT_GROUND_LAST_COLUMN: u8 = 0x24;
/// `$5DA3 LDA $5649` / `$5DA9 LDA $564A` — the even-column and odd-column colour
/// bytes. These two are **not** immediates and not really variables either: they
/// sit in the code as the bytes `$2A`/`$55` and nothing in the program ever
/// writes them, so they are constants that happen to be read through an address.
pub const INIT_GROUND_COLOR_EVEN: u8 = 0x2a;
pub const INIT_GROUND_COLOR_ODD: u8 = 0x55;

/// `init_game`'s turret block (`$5DB6-$5DD9`): the fifteen rows above
/// [`GUN_BASE_FIRST_ROW`]'s pedestal, six plain stores each.
///
/// X walks `$BD` down while `CPX #$AF`/`BCS` holds, so the rows are
/// [`INIT_BOX_LAST_ROW`]`= $BD` down to [`INIT_BOX_FIRST_ROW`]`= $AF`, X once
/// more the row index itself. The stores are plain `sta`, not XOR: this paints
/// over whatever the clear left rather than merging with it, which is why the
/// pass is **not** its own inverse (unlike [`Screen::gun_base_pass`]).
pub const INIT_BOX_FIRST_ROW: u8 = 0xaf;
pub const INIT_BOX_LAST_ROW: u8 = 0xbd;
/// The six bytes in store order at columns `$10`..`$15`: `$7E` at column 16,
/// four `$7F` across 17..=20, `$3F` at 21 (`$5DC4`/`$5DC9`/`$5DD2`).
///
/// Columns 17..=20 are exactly the scoreboard's four columns
/// ([`SCORE_FIRST_COLUMN`] and its three neighbours) and rows 180..=186 are its
/// glyph rows, so **init's score digit XORs against `$7F`, not against dark**.
/// A `score_pass` rehearsed on an empty page predicts different bytes.
pub const INIT_BOX_BYTES: [u8; 6] = [0x7e, 0x7f, 0x7f, 0x7f, 0x7f, 0x3f];

/// `$4BE0` (a chute para) paints **ten literal bytes in one page column**: six
/// from its own body (`$4BEA` `$1C`, `$4BFD` `$3E`, `$4C0E` `$7F`, `$4C1F` `$41`,
/// `$4C30` `$2A`, `$4C41` `$3E`) plus the four that both legs share at the tail,
/// `$4C8E`'s `$5D`/`$1C`/`$14`/`$22`.
///
/// Both legs end in the same tail, which is why one table describes the sprite:
/// `$4BE0` falls through into the shared stores, `$4BCB` jumps straight to the
/// first shared store at `$4C32`. The row index is X, and every store is
/// preceded by `INX` — the sprite is ten **consecutive rows** of one column, not
/// ten columns of one row, which is what makes an un-modelled paratrooper show up
/// in a whole-page diff as a six- or ten-byte vertical band.
pub const PARA_CHUTE_MASKS: [u8; 10] = [0x1c, 0x3e, 0x7f, 0x41, 0x2a, 0x3e, 0x5d, 0x1c, 0x14, 0x22];

/// `$4BCB` (a free-falling para): the same tail, and nothing above it. The leg
/// opens with four `INX`, so its first byte — the `$4BDB` `$08` head — lands on
/// [`PARA_BODY_ROW_OFFSET`]'s row below the record's, and the four canopy rows
/// stay untouched.
pub const PARA_BODY_MASKS: [u8; 6] = [0x08, 0x3e, 0x5d, 0x1c, 0x14, 0x22];

/// How far below the record's row the no-chute leg's first store lands: the four
/// opening `INX` of `$4BCB`.
pub const PARA_BODY_ROW_OFFSET: u8 = 4;

/// How many stores of the para drawer carry a collision question: the four
/// shared tail bytes (`$5D`/`$1C`/`$14`/`$22`) of either leg.
///
/// `$4C46 LDA $7E` / `$4C48 BEQ $4C8E` splits the drawer **after** its head
/// stores (`$4BE0`'s six canopy rows through `$4C41`, or `$4BCB`'s `$08`/`$3E`
/// pair): the head merges unconditionally, while the tail runs the `$4C8E`
/// block, where each of the four stores is preceded by `LDA ($76),Y` / `BEQ` /
/// `JSR $4CE6` — one `check_fall_hit` per **lit** target byte. `$4C4A`, the
/// `$7E != 0` (erase) twin of the block, runs the same four stores with no
/// compare on any path.
pub const PARA_PROBE_STORES: usize = 4;

/// What one [`Screen::para_sprite_pass_probed`] call leaves behind: whether the
/// leg reached this page at all, and what the four `$4C8E` `BEQ` gates saw.
///
/// The four gates are **not** a single yes/no for the sprite: each is taken at
/// its own moment, so a store's gate sees the drawer's own earlier stores in
/// this same pass and the erase leg that ran before it. It happens not to
/// matter for the state side — see [`ParaDrawProbe::any_gate_open`] — but it is
/// why the reading is a page question rather than a window question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParaDrawProbe {
    /// Whether any store of the leg merged into this page — the answer
    /// [`Screen::para_sprite_pass`] returns.
    pub reached_page: bool,
    /// The `$4C9A`/`$4CB0`/`$4CC6`/`$4CDA` answers in mask order: `true` = the
    /// page byte at that store's address was **non-zero before the store**, so
    /// the machine called `check_fall_hit` at that moment.
    pub gates: [bool; PARA_PROBE_STORES],
    /// Whether one of the four gated rows had an address this page does not
    /// carry (a para at the bottom edge walks its tail off the line table).
    /// The machine reads `($76),Y` there whatever it points at; this [`Screen`]
    /// cannot answer, so the gate stays closed and the gap is recorded here.
    /// [`crate::updates::update_paras_with_page`]'s callers cannot reach it in
    /// natural play, because the stop-row latch caps the drawer at row 180 and
    /// the tail ends at row 189.
    pub gate_off_page: bool,
}

impl ParaDrawProbe {
    /// Whether the machine would have run `check_fall_hit` at least once during
    /// the pass — and the only answer the state side needs.
    ///
    /// Running the scan once instead of up to four times is not an
    /// approximation: the scan marks every window candidate in slot order
    /// without stopping, and a record it marked holds `$FF`, which `$4D16
    /// CMP #$FF`/`$4D1B BEQ` skips. So a second, third or fourth call inside
    /// the same pass marks nobody and spawns no burst — it only burns cycles.
    pub fn any_gate_open(&self) -> bool {
        self.gates.iter().any(|&lit| lit)
    }
}

/// `$5B4A..$5B57`: the walking trooper's animation pointer table — seven words
/// read as `$5B4A + 2 * $5B2A` (`$5A6B LDA $5B2A` / `$5A6E ASL A` / `$5A6F TAX`).
pub const WALK_ART_POINTER_TABLE: u16 = 0x5b4a;

/// How many animation frames the walking trooper has. The table holds seven and
/// `check_sabotage` keeps the index inside them with its own wrap law — walking
/// right `$5A34 INC $5B2A` / `$5A3A CMP #$07` / `$5A3E INC $5B29` / `$5A43 STA #$00`,
/// walking left `$5A49 DEC $5B2A` / `$5A4C BPL` / `$5A4E DEC $5B29` / `$5A51 LDA #$06`
/// — so **one page column of travel costs a full cycle of the seven frames**.
pub const WALK_ART_FRAMES: usize = 7;

/// The twelve art bytes of one frame: [`WALK_ART_ROWS`] rows of **two** page
/// columns, stored interleaved (left, right). `$5A7A LDY #$0B` copies them
/// verbatim into `$5B58..$5B63`, and row `r` then merges `$5B58+2r` at the
/// block's own column and `$5B58+2r+1` one column to its right.
pub const WALK_ART_BYTES: usize = 12;

/// Six rows tall — the routine is unrolled six times over `$4D5E..$4D63` and
/// `$4E1E..$4E23` indexed by `X = $5B2B` (`$5A84 LDX $5B2B`).
pub const WALK_ART_ROWS: usize = 6;

/// `$5B64..$5BBB`: the walking trooper's art, seven frames of twelve bytes — the
/// domain's own copy of the ROM table, so the model can draw a walker with no
/// emulator under it.
///
/// Two readings worth having before using this: frame 0's **left** column is
/// `08 3e 5d 1c 14 22`, byte-identical to [`PARA_BODY_MASKS`], so that
/// six-byte fingerprint alone does not tell the para drawer and the walking
/// trooper apart (its right column is all zeros, and that half does); and the
/// art is a **left-to-right march** — each successive frame shifts the lit
/// pixels one column right within these two columns, which is why the machine
/// needs no pixel-shifting instruction to animate a walk.
///
/// `sabotage-semantic`'s `domain_walk_draw_tests` re-reads all 84 bytes through
/// the machine's own `$5B4A` pointer table, so this copy is pinned to the ROM
/// rather than trusted.
pub const WALK_ART: [[u8; WALK_ART_BYTES]; WALK_ART_FRAMES] = [
    [
        0x08, 0x00, 0x3e, 0x00, 0x5d, 0x00, 0x1c, 0x00, 0x14, 0x00, 0x22, 0x00,
    ],
    [
        0x10, 0x00, 0x7c, 0x00, 0x3a, 0x01, 0x38, 0x00, 0x28, 0x00, 0x48, 0x00,
    ],
    [
        0x20, 0x00, 0x78, 0x01, 0x74, 0x02, 0x70, 0x00, 0x50, 0x00, 0x48, 0x00,
    ],
    [
        0x40, 0x00, 0x70, 0x03, 0x68, 0x05, 0x60, 0x01, 0x20, 0x01, 0x20, 0x02,
    ],
    [
        0x00, 0x01, 0x60, 0x07, 0x50, 0x0b, 0x40, 0x03, 0x40, 0x02, 0x20, 0x02,
    ],
    [
        0x00, 0x02, 0x40, 0x0f, 0x20, 0x17, 0x00, 0x07, 0x00, 0x05, 0x00, 0x09,
    ],
    [
        0x00, 0x04, 0x00, 0x1f, 0x40, 0x2e, 0x00, 0x0e, 0x00, 0x0a, 0x00, 0x11,
    ],
];

/// The art for one animation index, `None` past the seventh frame.
///
/// The machine has no such `None`: `$5B4A + 2 * index` past index 6 lands on
/// `$5B58`, the routine's own scratch copy, and merges **the frame it drew last
/// time**. Reaching that state would take breaking the `INC`/`DEC` wrap law
/// above, so callers treat `None` as out of contract rather than as a frame.
#[must_use]
pub const fn walk_art(frame: u8) -> Option<&'static [u8; WALK_ART_BYTES]> {
    if (frame as usize) < WALK_ART_FRAMES {
        Some(&WALK_ART[frame as usize])
    } else {
        None
    }
}

/// `$6368`'s flier sprite is **10 rows of 4 page columns** = 40 bytes, which is
/// [`FLIER_SUB_IMAGE`] read row-major. The row count is not a constant the
/// routine stores anywhere: `$636A`/`$6373`/`$637C`/`$6385` read the four art
/// bytes of a row through `($76),Y` with Y stepping 0..3, `sty $84` saves that
/// stride, and the loop-exit test at `$6410` is `cpy #$26` on **the art offset**,
/// so the walk stops at the first multiple of four reaching 38 — after row 9.
pub const FLIER_ART_ROWS: usize = 10;

/// `$63B2`/`$63BD`/`$63C8`/`$63D3` on the erase leg and
/// `$63E3`/`$63EE`/`$63F9`/`$6404` on the draw leg: **every single byte store**
/// in the flier drawer is preceded by `cpy #$26` / `bcs`, so a flier can never
/// write page column 38 or 39.
///
/// This bound is the drawer's own and belongs to no other family. The shell and
/// the shrapnel routines protect columns for their own reasons and at their own
/// edges; merging them into one "protected column" rule would let a flier be
/// drawn at a column the machine never draws it at (and the reverse), and the
/// page would only show that where a sprite actually reaches the right edge.
pub const FLIER_PAGE_COLUMN_LIMIT: u8 = 0x26;

/// One flier leg's pose at the moment `$6368` merges it: where its 10x4 block
/// lands, and which 40 art bytes to merge.
///
/// `art` is a resolved `$641F`/`$6418` window — the caller reads it out of RAM,
/// because the pointer is `flier_addrs[status] + flier_bmp_off[x_pixel]` and
/// neither table is domain state. The two legs use **different** poses and
/// different art pointers, so a caller that hands one pose to both would draw a
/// flier that never erases its own old pixels.
#[derive(Clone, Copy, Debug)]
pub struct FlierPose<'a> {
    /// `$7E` (erase) / `$7F` (draw) at entry: the block's top row. The leg walks
    /// down with `inc $7E` / `inc $7F`, one row per pass.
    pub row: u8,
    /// `$80` (erase) / `$81` (draw): the block's left page column.
    pub column: u8,
    /// The 40 art bytes, row-major, four per row.
    pub art: &'a [u8; FLIER_SUB_IMAGE],
}

/// The two table addresses the pin test re-reads from the machine.
pub const GUN_ROW_OFF_TABLE: u16 = 0x469d;
pub const GUN_ADDRS_TABLE: u16 = 0x46d5;

/// One sprite byte the bomb leg merged onto an already-lit page byte: the
/// `$6AA7`/`$6AB3` `cmp` that did **not** set Z.
///
/// Field for field, these are the three values the leg hands its scan: `$7C`
/// (`sprite_byte`), `$7B` (`column`) and `$77` (`row_after`). A kill needs all
/// three plus a matching record, so this is the page side of the argument and
/// [`crate::updates::BombScanWindow`] is the record side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteContact {
    /// `$77` at the moment of contact — **the row below the one just merged**,
    /// because `$6A9C inc $77` steps the row before the store and `$6AEA
    /// cpy $77` compares the stepped value.
    pub row_after: u8,
    /// `Y` at the moment of contact: the page byte offset the store landed on,
    /// `col` for the left byte and `col + 1` for the right one. `$6AEE
    /// lda $4EDE,Y`/`$6AF3 cmp $7B` match a record's column against it.
    pub column: u8,
    /// The **sprite** byte, not the merged page byte: `$6AC9`/`$6ACF` load it
    /// into `$7C` and `$6AFB and $7C` tests a record's pixel mask against it.
    /// A colour-only byte (`$80`) is a contact but can never pass that test,
    /// which is why the right column can raise `$81` without killing anything.
    pub sprite_byte: u8,
    /// The page byte at this merge address **before** this pass merged it, whole
    /// and unmasked. 【P115a】this is the byte-cause question the merge can answer
    /// on the spot: `$6AA7`'s equality (`merged != sprite`) is exactly
    /// `lit_before != 0`, so a contact *means* "this byte was lit", and
    /// `lit_before == sprite_byte` says the whole lit value was this pass's own
    /// sprite - every other writer's parity on that byte is dark. Anything else is
    /// [`SpriteContacts::mixed`]: somebody else's pixels are in the byte too.
    pub lit_before: u8,
    /// 【P116a】Who the page's own ledger says held this byte **before** this merge —
    /// read at the same moment as [`SpriteContact::lit_before`], so before this pass
    /// stamped its own name on it. This is the contact's other half: `lit_before`
    /// says what was in the byte, this says whose pixels put it there. On a self-erase
    /// it reads [`PageWriter::BombDraw`] (last frame's own draw), and on a [`Self::mixed`]
    /// contact it names the leg whose residue this pass is cancelling.
    pub owner_before: PageWriter,
}

/// 【P116a】One **mixed** erase-pass contact, kept whole so the page can answer for it:
/// the pose the leg merged at, what the byte held, what the leg's own sprite byte
/// was, and who held the byte before.
///
/// This is the shape the self-erase story cannot explain — an erase pass that cancels
/// more than its own record laid down. The frame keeps the first such contact because
/// the question is "does this happen, and to whom", and a ride where it happens twice
/// would report the second one the moment the first stopped being pinned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedContact {
    /// The contact's own pose, same meaning as [`SpriteContact::row_after`]/`column`.
    pub row_after: u8,
    /// The column the merged byte landed in.
    pub column: u8,
    /// What the byte held before this merge.
    pub lit_before: u8,
    /// The sprite byte this pass merged.
    pub sprite_byte: u8,
    /// The ledger's name for whoever lit it.
    pub owner: PageWriter,
}

/// The contacts of one [`Screen::bomb_pass_contacts`] call, in machine order.
///
/// A sprite is eight bytes, so the whole log fits without an allocator and
/// stays `Copy`, like the rest of the domain's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteContacts {
    items: [SpriteContact; BOMB_SPRITE_BYTES],
    len: usize,
}

impl SpriteContacts {
    /// The contacts, in the order the leg raises them.
    pub fn iter(&self) -> std::slice::Iter<'_, SpriteContact> {
        self.items[..self.len].iter()
    }

    /// Whether the pass merged onto dark page only — the answer
    /// [`Screen::bomb_pass`] returns as `false`.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// How many of the sprite's eight bytes contacted.
    pub fn len(&self) -> usize {
        self.len
    }

    /// How many of those contacts were **self-caused**: the page byte before the
    /// merge equalled the sprite byte this pass merged, so that byte's entire lit
    /// value was this record's own last-frame draw and no other writer's parity is
    /// visible in it. On an erase pass this is the expected shape - the erase
    /// cancels what the previous draw laid down - which is precisely why
    /// [`crate::updates`]' erase-pass contacts must not read as hits. 【P115a】
    #[must_use]
    pub fn own_sprite(&self) -> usize {
        self.iter()
            .filter(|c| c.lit_before == c.sprite_byte)
            .count()
    }

    /// The contacts that were **not** self-caused: the byte was lit with something
    /// besides this pass's sprite byte in it, so another drawer's pixels share the
    /// byte (or the sprite byte changed between this record's two passes). How many
    /// is [`Self::len`] minus [`Self::own_sprite`]; that a residue exists is the
    /// fact, **which** other drawer left it is a separate witness. 【P115a】
    #[must_use]
    pub fn mixed(&self) -> usize {
        self.len() - self.own_sprite()
    }

    /// 【P199e】A pass log holding exactly one contact, for the interleaved driver in
    /// [`crate::updates::bomb_frame_with_screen_and_scan`], which hands each byte to
    /// [`Screen::record_bomb_contacts`] as the merge reaches it instead of collecting
    /// the sprite first.
    pub(crate) fn one(contact: SpriteContact) -> Self {
        let mut out = Self::default();
        out.push(contact);
        out
    }

    fn push(&mut self, contact: SpriteContact) {
        self.items[self.len] = contact;
        self.len += 1;
    }
}

/// How many readings one frame's [`ReadPositions`] window holds — the same window type
/// carries the shell's `$5F70` stream, the `$5460` gate's stream, the `$4C8E` para
/// stream, and the bomb drawer's arrivals. The shell segment asks once per step of every
/// live record, which the rides measured at well under a hundred readings; the gate is
/// asked at most once per slot scan, so its headroom is much larger; a para pass
/// contributes four readings per record whose draw leg reached the page; a bomb frame
/// contributes at most two arrivals per live record ([`BOMB_DRAW_LOG_CAPACITY`]'s own
/// bound). Either way anything past the capacity counts into
/// [`ReadPositions::overflow`] instead of being dropped silently.
pub const READ_LOG_CAPACITY: usize = 192;

/// Where in one frame's write stream each `$5F70` reading fell — the reading-level
/// companion to [`Screen::page_changes`], and the reason a fold is not enough.
///
/// [`shell_probe_position_fold`] says the two sides' position streams agree; when they
/// do not, a fold cannot say **which reading** parted, and the fix is a guess. This
/// window keeps the position of each reading of the frame being ticked, so a witness
/// can name the first one whose place in the frame differs.
///
/// Cleared by [`Screen::begin_frame`] like the page-change window, and written only
/// while the matching probe is armed ([`Screen::arm_shell_probe`] for the shell's
/// [`Screen::shell_read_positions`], [`Screen::arm_gate_probe`] for the gate's
/// [`Screen::gate_read_positions`]), so an ordinary frame pays nothing for it.
///
/// 【P171a】the gate reuses this window rather than getting a twin: both streams are
/// "how many page changes had this side taken when the reading was taken", and a second
/// near-identical type would only double the chance of reading one and resetting the
/// other. 【P172a】the para stream joins for the same reason. The three streams are kept
/// in three separate windows, so they never mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadPositions {
    positions: [u32; READ_LOG_CAPACITY],
    len: usize,
    overflow: u32,
}

impl ReadPositions {
    /// An empty window; a `const` so [`Screen::new`] can stay a `const fn`.
    pub const EMPTY: Self = Self {
        positions: [0; READ_LOG_CAPACITY],
        len: 0,
        overflow: 0,
    };

    /// This frame's readings, oldest first, as the number of page changes that had
    /// already been recorded when each was taken.
    #[must_use]
    pub fn positions(&self) -> &[u32] {
        &self.positions[..self.len]
    }

    /// Readings past [`READ_LOG_CAPACITY`] this frame: the window stopped
    /// recording, the stream did not stop.
    #[must_use]
    pub fn overflow(&self) -> u32 {
        self.overflow
    }

    fn push(&mut self, position: u32) {
        if self.len < READ_LOG_CAPACITY {
            self.positions[self.len] = position;
            self.len += 1;
        } else {
            self.overflow += 1;
        }
    }
}

/// Where in the frame each `$5F70` shell reading fell — [`ReadPositions`] under the
/// name this stream has had since 【P170a】.
pub type ShellReadPositions = ReadPositions;
/// Where in the frame each `$5460` gate call fell (【P171a】).
pub type GateReadPositions = ReadPositions;
/// Where in the frame each `$4C8E` para reading fell (【P172a】).
pub type ParaReadPositions = ReadPositions;
/// Where in the frame each bomb merge pass arrived (【P173a】).
pub type BombArrivalPositions = ReadPositions;

/// Which of the frame's speaker bursts a [`SoundArrival`] stands for.
///
/// Two routines in the whole game touch `$C030`: `make_sounds` (`$6C5C`), which the frame
/// body enters **twice** — call A at `$4138`, ahead of the shell and bomb segments, and
/// call B at `$4280`, inside `do_updates` — and the rotor busy-wait at the tail of the
/// `$628A` flier pass (`$6360 BIT $C030`). 【P122a】's `domain_spkr_leg_tests` read that
/// three-fold split and that order off the board's cycle stamps alone; this enum is the
/// same fact written down once, so a per-frame window can say *which* burst it placed
/// rather than leaving the reader to infer it from the position.
///
/// The two `make_sounds` entries are separate variants, not one variant counted twice,
/// because they are not the same call: call A runs on the **previous** frame's
/// `$6CD7`/`$42D5` gates and call B on this frame's (see `crate::clock`'s two gate
/// comments), which is precisely the distinction a frame-total speaker count cannot see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundSite {
    /// `$4138 JSR $6C5C` — before this frame's shell segment, on last frame's gates.
    CallA,
    /// `$6360` inside `update_fliers` — one burst per frame, whose length is the rotor
    /// delay byte ([`crate::sound::rotor_strobes`]).
    Rotor,
    /// `$4280 JSR $6C5C` — inside `do_updates`, after the flier pass, on this frame's gates.
    CallB,
}

/// One speaker burst of one frame: who spent it, how many `$C030` reads it spent, and
/// **how many page changes the frame had already taken when it arrived**.
///
/// The third field is the whole point of 【P174a】. The sound is a *pure observer* of the
/// page — neither `make_sounds` nor the rotor loop stores a byte of it — so a burst's
/// position is a statement about where the frame's real work had got to, and it is the
/// first observer on this axis whose own byte count is not the thing being counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundArrival {
    /// Which of the frame's three bursts this is ([`SoundSite`]).
    pub site: SoundSite,
    /// [`Screen::page_changes`]`().len()` at the instant of the burst — the same place in
    /// the frame the four read-side streams count, so the three bursts and the four
    /// streams sit on **one** axis.
    pub position: u32,
    /// How many `$C030` reads the burst spent: `0` or
    /// [`crate::sound::SoundTick::spkr_reads`] (nine) for a player call, and
    /// [`crate::sound::rotor_strobes`] for the rotor.
    pub strobes: u8,
    /// 【P207】[`Screen::frame_store_count`] at the instant of the burst — the gross
    /// store currency the board's own bus counts in, the field [`RngArrival::stores_before`]
    /// already carries. [`SoundArrival::position`] is the **net** half, which a bus census
    /// cannot answer for itself; this is the half it measures, which is what lets one
    /// stream place all three kinds on the axis the machine reads
    /// ([`Screen::side_effects`]).
    pub stores_before: u64,
}

impl SoundArrival {
    /// Filler for the unused slots of a [`SoundArrivals`] window; only the first
    /// [`SoundArrivals::arrivals`] entries are ever read.
    const EMPTY: Self = Self {
        site: SoundSite::CallA,
        position: 0,
        strobes: 0,
        stores_before: 0,
    };
}

/// Three bursts per frame body is what the machine issues, and the key loop's own
/// `make_sounds` at `$4280`-adjacent sites adds at most one more before a restart frame
/// runs: eight is room with no real growth path behind it, so
/// [`SoundArrivals::overflow`] is an invariant rather than a capacity to tune.
pub const SOUND_ARRIVAL_CAPACITY: usize = 8;

/// A fixed window over one frame's [`SoundArrival`]s, in the order the bursts ran.
///
/// The fifth window of the 【P170a】 family and the first whose subject **writes no page
/// byte at all**: the four read-side streams place a page *reading*, this one places a
/// side effect. That is the point — the frame's non-graphical consequences (sound today,
/// score and RNG tomorrow) are the next thing that has to sit on the same axis, or the
/// axis is only a picture of the drawing half of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundArrivals {
    items: [SoundArrival; SOUND_ARRIVAL_CAPACITY],
    len: usize,
    overflow: u32,
}

impl SoundArrivals {
    /// An empty window; `const` so [`Screen::new`] can stay a `const fn`.
    pub const EMPTY: Self = Self {
        items: [SoundArrival::EMPTY; SOUND_ARRIVAL_CAPACITY],
        len: 0,
        overflow: 0,
    };

    /// This frame's bursts, oldest first.
    #[must_use]
    pub fn arrivals(&self) -> &[SoundArrival] {
        &self.items[..self.len]
    }

    /// Bursts past [`SOUND_ARRIVAL_CAPACITY`]: the frame kept sounding after the window
    /// filled, so the stream below is truncated. Zero is the only reading a witness
    /// should accept, exactly as in [`ReadPositions::overflow`].
    #[must_use]
    pub fn overflow(&self) -> u32 {
        self.overflow
    }

    fn push(&mut self, arrival: SoundArrival) {
        if self.len < SOUND_ARRIVAL_CAPACITY {
            self.items[self.len] = arrival;
            self.len += 1;
        } else {
            self.overflow += 1;
        }
    }
}

/// 【P192a】One visit to `$5BB8` `IncreaseScore` inside one frame: how much it paid,
/// the value the scoreboard holds after the decimal add, and **how many page changes
/// the frame had already taken when it arrived**.
///
/// The sixth window of the 【P170a】 family and the second whose subject is a *side
/// effect*: [`SoundArrival`] places the frame's speaker bursts, this places its score
/// payments — the pair is the non-drawing half of the frame on one shared in-frame
/// axis. Until now the frame's scoring consequence existed only as a boundary field
/// equality ([`crate::state::DomainSnapshot::score`], closed by `diff_fields`); the
/// machine's `$5BB8` has **three** call shapes with three deltas (`$6B25`'s `+$19`
/// bomb kill, the para legs' `+$02`, the shell tail's delta), and a field equality at
/// the boundary cannot say who paid when, only that the sum landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreArrival {
    /// The shared store address `$5BB8` all three call shapes JSR into; kept in the
    /// record so a reader lines this window up against the machine's own `JSR`
    /// stream the same way [`PageChange::addr`] lines page writes up.
    pub addr: u16,
    /// The delta paid in (the kill tail's `$19`, the para legs' `2`, …).
    pub delta: u8,
    /// The packed-BCD score **after** the decimal add — the value the second
    /// `$5C12` pass just drew.
    pub score: crate::score::Bcd16,
    /// How many [`PageChange`]s preceded this store in the same frame. Counts against
    /// [`Screen::page_changes`], so — exactly as [`SoundArrival::position`] warns — a
    /// witness that wants meaningful positions arms the page-change recorder too
    /// ([`Screen::arm_page_change_log`], which is also the switch for this window).
    pub position: u32,
    /// 【P207】[`Screen::frame_store_count`] at the instant of the store — the gross
    /// currency, as in [`SoundArrival::stores_before`] and [`RngArrival::stores_before`].
    pub stores_before: u64,
}

/// `$5BB8`: the single store `IncreaseScore` writes through. The machine's three
/// scoring call shapes (`$6B25`'s bomb-kill `+$19`, the para legs' `+$02`, the shell
/// tail's per-kind delta) all JSR into this one address, which is why a score arrival
/// carries a constant address and a varying [`ScoreArrival::delta`] rather than an
/// `enum` of sites.
pub const INCREASE_SCORE_ADDR: u16 = 0x5BB8;

/// A bomb frame pays at most once per merged sprite (see
/// [`crate::updates::BOMB_KILLS_PER_FRAME`'s` `]two slots); four is the same
/// headroom-without-a-growth-path choice as [`SOUND_ARRIVAL_CAPACITY`], and
/// [`ScoreArrivals::overflow`] is an invariant, not a capacity to tune.
pub const SCORE_ARRIVAL_CAPACITY: usize = 4;

/// A fixed window over one frame's [`ScoreArrival`]s, in the order the stores ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreArrivals {
    items: [ScoreArrival; SCORE_ARRIVAL_CAPACITY],
    len: usize,
    overflow: u32,
}

impl ScoreArrivals {
    /// An empty window; `const` so [`Screen::new`] can stay a `const fn`.
    pub const EMPTY: Self = Self {
        items: [ScoreArrival {
            addr: INCREASE_SCORE_ADDR,
            delta: 0,
            score: crate::score::Bcd16::ZERO,
            position: 0,
            stores_before: 0,
        }; SCORE_ARRIVAL_CAPACITY],
        len: 0,
        overflow: 0,
    };

    /// This frame's score stores, oldest first.
    #[must_use]
    pub fn arrivals(&self) -> &[ScoreArrival] {
        &self.items[..self.len]
    }

    /// Stores past [`SCORE_ARRIVAL_CAPACITY`]: zero is the only reading a witness
    /// should accept, exactly as in [`SoundArrivals::overflow`].
    #[must_use]
    pub fn overflow(&self) -> u32 {
        self.overflow
    }

    fn push(&mut self, arrival: ScoreArrival) {
        if self.len < SCORE_ARRIVAL_CAPACITY {
            self.items[self.len] = arrival;
            self.len += 1;
        } else {
            self.overflow += 1;
        }
    }
}

/// 【P195a】Which domain law stepped the `$42E4:$42E5` random-number word.
///
/// A defused store census of a quiet life (`sabotage-semantic`'s
/// `domain_rng_arrival_tests`) counts **eight** ROM sites that write that pair in
/// 20,385 stores: `$5324`/`$532C` (the `$52EE` shrapnel frame - one step per slot,
/// fourteen on every frame whose body runs, 20,160 of those stores), `$5169`/`$5171`
/// and `$61A9`/`$61AE` (the `+$7B` / `+$43` steps the burst and creation paths take),
/// `$44D8`/`$4552` (the `+$57`-shaped steps of the `$44xx`/`$45xx` group) and the
/// XOR at `$5BC1` inside `IncreaseScore`.
///
/// 【P195a】placed the two whose moment the domain could date because the page was in
/// the caller's hands where they ran. 【P197a】added the `$44xx`/`$45xx` pair and the
/// `$61A9`/`$61AE` pair: a routine that draws no page still runs **at a place in the
/// frame**, so the frame model - which holds the page - dates its stores at the
/// routine's return with [`Screen::note_rng_steps`]. 【P198a】added the `+$7B` pair at
/// `$5169`/`$5171`: [`crate::spawn::add_shrapnel`] is a pure function, so it hands the
/// whole store chain of one call back through
/// [`crate::spawn::ShrapnelSpawnResult::steps`] and the **caller** - which is the one
/// that either holds the page or honestly does not - dates it. At the calls whose
/// caller holds no page the pair stays boundary-only, and those calls are named in
/// [`crate::updates`]; a quiet life buys only the gun-explode call, which has a page.
/// 【P199b】added the muzzle triple `$5E3B`/`$5E4D`/`$5E58`: the fire leg holds its own
/// page (`FireWorld::screen`), so [`crate::updates::fire_shell_step`] stamps each mix's
/// own word at the instant its `STA` lands, ahead of the flash store.
/// Everywhere the **value** is closed by [`crate::state::DomainSnapshot::rng_state`],
/// which every ride diffs at the frame boundary, and the ride witness counts the
/// stores at all eight sites so they cannot vanish silently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RngWriter {
    /// `$531F`-`$532C`: one slot's step inside the fourteen-slot shrapnel frame.
    /// [`RngArrival::detail`] is the slot index, so the record names which of the
    /// fourteen stores the machine made this is.
    ShrapnelSlot,
    /// `$5BBE`: the score delta XOR-ed into the RNG low byte, which `IncreaseScore`
    /// runs **ahead** of the scoreboard's two digit passes.
    /// [`RngArrival::detail`] is the delta.
    IncreaseScoreXor,
    /// 【P197a】`$44D8`: one round of `TryDropPara`'s selection loop, which rotates the
    /// RNG **high** byte once per candidate slot before the gate that may reach
    /// [`RngWriter::ParaDropGate`]. [`RngArrival::detail`] is the loop's pass (0..4), so
    /// the record names which of the four stores the machine made this is.
    FlierDropRotate,
    /// 【P197a】`$4552`: `drop_para`'s `ADC #$57`, which carries the **live scan carry**
    /// out of the selection loop and XORs the result against the high byte to compare it
    /// with the drop threshold. [`RngArrival::detail`] is the flier slot whose plan was
    /// accepted, so a witness can see that this gate sits after that slot's rotate.
    ParaDropGate,
    /// 【P197a】`$61A9`/`$61AE`: `try_create_flier`'s `+$43` step. The low byte stores on
    /// every call that clears the guard; the high byte stores **only** when that addition
    /// carried (`BCC`/`INC $42E5`) - which is why the census counts fifty low stores
    /// against twenty high ones, and not fifty against fifty. [`RngArrival::detail`] is
    /// `0` for the low store and `1` for the carried high store.
    FlierCreateStep,
    /// 【P198a】`$5169`/`$5171`: one `+$7B` fragment step of a burst inside
    /// [`crate::spawn::add_shrapnel`]. A burst draws between one and eighteen
    /// fragments and each step stores both bytes, so [`RngArrival::detail`] is not a
    /// loop round but the **store ordinal within the call** (0..35): even ordinals are
    /// the `$5169` low stores, whose word still carries the *previous* iteration's
    /// high byte, odd ordinals the `$5171` high stores. The same 0/1 family as
    /// [`RngWriter::FlierCreateStep`], just longer.
    ShrapnelBurst,
    /// 【P199b】`$5E38`/`$5E4A`/`$5E55` (stores `$5E3B`/`$5E4D`/`$5E58`): one of the
    /// three muzzle mixes `fire_shell` runs while resolving the muzzle line's screen
    /// pointer - low `^=` muzzle x-hi, high `^=` screen hi, low `^=` screen lo. The
    /// three run as one batch per launched shot and every store of the batch lands
    /// **ahead of** the flash byte's write, so [`RngArrival::detail`] is the mix
    /// ordinal (0..2) and a page-carrying launch stamps exactly three consecutive
    /// arrivals - the 0/1/2 sibling of [`RngWriter::FlierCreateStep`]'s pair.
    MuzzleMix,
}

/// 【P195a】One RNG step inside one frame: who took it, what the word became, and
/// how many page changes the frame had already taken when it happened.
///
/// The seventh window of the 【P170a】 family and the third whose subject is a side
/// effect. Until now the frame's random draws existed only as a boundary field
/// equality ([`crate::state::DomainSnapshot::rng_state`]): that says the last
/// addition landed, and says nothing about the thirteen draws before it. The board
/// answer is stronger than that — the census above reads out the word **after each
/// individual store**, so this window is checkable per draw rather than per frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RngArrival {
    /// Which law stepped the word.
    pub writer: RngWriter,
    /// Slot index for [`RngWriter::ShrapnelSlot`], the score delta for
    /// [`RngWriter::IncreaseScoreXor`], the selection pass for
    /// [`RngWriter::FlierDropRotate`], the flier slot whose plan was accepted for
    /// [`RngWriter::ParaDropGate`], which store of one `+$43` step this is
    /// (0 low / 1 high) for [`RngWriter::FlierCreateStep`], and the store ordinal
    /// within one burst call (0..35, even low / odd high) for
    /// [`RngWriter::ShrapnelBurst`].
    pub detail: u8,
    /// The 16-bit word **after** this step: what the machine stored at `$42E4`
    /// (low) and `$42E5` (high) in that order.
    pub rng_after: u16,
    /// [`Screen::page_changes`]`().len()` at the instant of the step. Shares
    /// [`Screen::arm_page_change_log`] with [`ScoreArrival::position`] for the same
    /// reason: an unarmed write stream would pin every draw to position zero.
    pub position: u32,
    /// 【P195a】[`Screen::frame_store_count`] at the instant of the step: how many HIRES
    /// **stores** the frame had already taken, changed byte or not. This is the half a
    /// board census can answer for itself, so it is the half the arrival is checked on.
    pub stores_before: u64,
}

impl RngArrival {
    /// Filler for the unused slots of an [`RngArrivals`] window.
    const EMPTY: Self = Self {
        writer: RngWriter::ShrapnelSlot,
        detail: 0,
        rng_after: 0,
        position: 0,
        stores_before: 0,
    };
}

/// 【P195a】sized it for fourteen slot steps plus the score XORS; 【P197a】added the
/// drop selection's four rotations plus the four gates they can each reach, plus the
/// two stores of one flier-creation step - a measured ceiling of 24 on a frame whose
/// bodies all run, with the score XORS on top. Forty-eight is headroom without a
/// growth path, so [`RngArrivals::overflow`] is an invariant, not a capacity to tune
/// - a frame that outgrows it has a write axis the ledger has not read.
///
/// The measurement, from a quiet life ridden to its own death: its busiest frame
/// carried **21** arrivals - fourteen shrapnel steps, four drop rotations, one gate
/// they reached, and the two stores of one `+$43` creation step - which is the ceiling
/// above with a single gate, and less than half of the window.
///
/// 【P198a】raised it to sixty-four for the burst: a death frame can carry the
/// fourteen slot steps **plus** the thirty-six stores of one eighteen-fragment burst
/// in the same window: the ridden life measures its busiest frame at **50** arrivals
/// (the death frame's fourteen slot steps and the full burst), which is the ceiling
/// above minus the drop rotation the same frame can also carry. Sixty-four leaves
/// that worst case named here rather than one store away from an overflow the
/// unconditional assert in [`Screen::note_rng_steps`] would then catch.
///
/// 【P199c】raised it to a hundred twenty-eight once the five remaining
/// `add_shrapnel` calls started dating their own chains: a shell's kill tail bursts
/// in the same frame that carries its own slot steps, and a frame that shoots a bomb
/// down bursts twice over (the tail's `+$19` burst and the detonation's). The firing
/// ride - `sabotage-semantic`'s `a_firing_life_censuses_the_kill_side_sites`, 5,128
/// frames under the volley law - measures its busiest frame at **78** arrivals and
/// pins that number, so a frame reaching 128 has grown a write axis this ledger has
/// not read, which is what the overflow assert is for.
pub const RNG_ARRIVAL_CAPACITY: usize = 128;

/// A fixed window over one frame's [`RngArrival`]s, in the order the steps ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RngArrivals {
    items: [RngArrival; RNG_ARRIVAL_CAPACITY],
    len: usize,
    overflow: u32,
}

impl RngArrivals {
    /// An empty window; `const` so [`Screen::new`] can stay a `const fn`.
    pub const EMPTY: Self = Self {
        items: [RngArrival::EMPTY; RNG_ARRIVAL_CAPACITY],
        len: 0,
        overflow: 0,
    };

    /// This frame's RNG steps, oldest first.
    #[must_use]
    pub fn arrivals(&self) -> &[RngArrival] {
        &self.items[..self.len]
    }

    /// Steps past [`RNG_ARRIVAL_CAPACITY`]: zero is the only reading a witness
    /// should accept, exactly as in [`ScoreArrivals::overflow`].
    #[must_use]
    pub fn overflow(&self) -> u32 {
        self.overflow
    }

    fn push(&mut self, arrival: RngArrival) {
        if self.len < RNG_ARRIVAL_CAPACITY {
            self.items[self.len] = arrival;
            self.len += 1;
        } else {
            self.overflow += 1;
        }
    }
}

/// 【P207】Which of the frame's side-effect axes a [`SideEffect`] was taken from.
///
/// The three kinds are the frame model's three non-drawing consequences, each of which
/// already has a window of its own ([`Screen::sound_arrivals`],
/// [`Screen::score_arrivals`], [`Screen::rng_arrivals`]). This enum is what lets a
/// **single** stream carry all three, which is the thing no window can say: each window
/// is ordered only against itself, so on 【P207】's evidence a reader still cannot tell
/// whether the rotor burst ran before or after the kill's score store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    /// A `make_sounds`/rotor burst that spent at least one `$C030` read.
    Speaker,
    /// A `$5BB8` `IncreaseScore` store.
    Score,
    /// One store of the `$42E4:$42E5` random-number word.
    Rng,
}

/// 【P207】One side effect inside one frame, placed on the frame's write stream.
///
/// The record is deliberately thin — a kind, an ordinal, a payload byte and the two
/// in-frame positions — because everything a reader wants beyond that lives in the
/// window this entry points back into: [`SideEffect::index`] is this entry's ordinal
/// **in its own kind's window**, so effect `e` of kind `Score` is
/// [`Screen::score_arrivals`]`().arrivals()[e.index as usize]` and the two halves
/// cannot disagree about position or store count. Nothing here is a second copy of a
/// fact, which is 【P162b】's rule against two projections that age apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideEffect {
    /// Which axis this effect came from.
    pub kind: EffectKind,
    /// This entry's ordinal in its own kind's window, counted from zero. A silent
    /// [`SoundSite`] burst ([`SoundArrival::strobes`]` == 0`) has a window entry but no
    /// effect here — it spent no `$C030` read, so the board's bus holds no trace of it
    /// — and on such a frame the speaker ordinals in this stream carry a hole rather
    /// than lying about being adjacent.
    pub index: u8,
    /// Kind-specific payload, so a reader need not open the window to check the kind's
    /// own gate: [`EffectKind::Speaker`] → [`SoundArrival::strobes`] (always `> 0`),
    /// [`EffectKind::Score`] → [`ScoreArrival::delta`], [`EffectKind::Rng`] →
    /// [`RngArrival::detail`].
    pub detail: u8,
    /// [`Screen::page_changes`]`().len()` at the instant of the effect (the net half).
    pub position: u32,
    /// [`Screen::frame_store_count`]`()` at the instant of the effect (the gross half) —
    /// the currency the board's bus counts in, and therefore the half a bus census
    /// compares this stream against.
    pub stores_before: u64,
}

impl SideEffect {
    /// Filler for the unused slots of a [`SideEffectStream`] window.
    const EMPTY: Self = Self {
        kind: EffectKind::Speaker,
        index: 0,
        detail: 0,
        position: 0,
        stores_before: 0,
    };
}

/// The three windows' capacities summed is `8 + 4 + 128 = 140`, so a frame cannot fill
/// this stream without filling one of them first: the ceiling is arithmetic, not a knob.
///
/// 【P207】 measured what a frame actually spends. The same ride that
/// [`RNG_ARRIVAL_CAPACITY`] cites — `sabotage-semantic`'s
/// `a_firing_life_places_the_side_effects_in_bus_order`, 5,128 frames of one firing life
/// under the volley law — measures its busiest frame at **80** effects across all three
/// kinds and pins that number, so a frame reaching 144 has grown a side-effect axis this
/// ledger has not read, which is what [`SideEffectStream::overflow`] is for.
pub const SIDE_EFFECT_STREAM_CAPACITY: usize = 144;

/// 【P207】One frame's side effects in **one** order: the three
/// [`EffectKind`] windows merged into the sequence the frame model ran them in.
///
/// This is the eighth window of the 【P170a】 family and the first that is not a subject
/// of its own — it is the interleaving of three subjects that already had windows. Until
/// now the frame's non-drawing consequences were three parallel claims ("these bursts ran
/// in this order, these payments in that order, these draws in a third"), and a reader
/// that wanted to know whether the rotor burst landed before the kill that paid for it
/// had no fact to read. The machine answers that question with its own bus, which is
/// ordered by cycle and does not keep three ledgers.
///
/// Like the windows it merges it has no switch of its own: an entry appears exactly when
/// its own window records it (`arm_page_change_log` for score and RNG,
/// [`Screen::arm_sound_arrivals`] for the speaker), so a projection of this stream onto
/// one kind cannot disagree with that kind's window about what happened, only about what
/// else happened between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideEffectStream {
    items: [SideEffect; SIDE_EFFECT_STREAM_CAPACITY],
    len: usize,
    overflow: u32,
}

impl SideEffectStream {
    /// An empty window; `const` so [`Screen::new`] can stay a `const fn`.
    pub const EMPTY: Self = Self {
        items: [SideEffect::EMPTY; SIDE_EFFECT_STREAM_CAPACITY],
        len: 0,
        overflow: 0,
    };

    /// This frame's effects, oldest first, across all three kinds.
    #[must_use]
    pub fn effects(&self) -> &[SideEffect] {
        &self.items[..self.len]
    }

    /// Effects past [`SIDE_EFFECT_STREAM_CAPACITY`]: zero is the only reading a witness
    /// should accept, exactly as in [`RngArrivals::overflow`].
    #[must_use]
    pub fn overflow(&self) -> u32 {
        self.overflow
    }

    fn push(&mut self, effect: SideEffect) {
        if self.len < SIDE_EFFECT_STREAM_CAPACITY {
            self.items[self.len] = effect;
            self.len += 1;
        } else {
            self.overflow += 1;
        }
    }
}

/// 【P197a】One RNG store a routine made **inside itself**, with the word as that store
/// left it: an [`RngArrival`] minus the frame's position, which the routine has no way to
/// know and no business guessing.
///
/// This is the shape a pageless routine hands back.
/// [`crate::updates::update_para_drop`] and [`crate::updates::update_flier_create`] draw
/// nothing, yet the machine stores the word from inside them - so those stores have a
/// place in the frame's write stream, and only the frame model, which holds the page, can
/// supply it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RngStep {
    /// Which law stepped the word.
    pub writer: RngWriter,
    /// Per-writer detail, with the same meaning as [`RngArrival::detail`].
    pub detail: u8,
    /// The 16-bit word **after** this store - what `$42E4` and `$42E5` hold once the
    /// machine's `sta`/`inc` has run, whether this store moved the low byte, the high
    /// byte, or (for a step a routine folds) both.
    pub rng_after: u16,
}

impl RngStep {
    /// Filler for the unused slots of an [`RngSteps`] log.
    const EMPTY: Self = Self {
        writer: RngWriter::ShrapnelSlot,
        detail: 0,
        rng_after: 0,
    };
}

/// Two per-routine ceilings live here. The widest non-burst caller is four selection
/// rotations plus the four gates they can each reach, and a creation step is two at
/// most - eight covers that family. 【P198a】added the burst:
/// [`crate::spawn::add_shrapnel`] steps at most eighteen fragments
/// (`(rng_lo & 3) + count_tab[kind] + (rng_hi & 1)` over the pinned `$52D0` table),
/// and each step stores low then high, so one call is thirty-six stores at most.
/// Forty is headroom over the larger ceiling without a growth path, so
/// [`RngSteps::overflow`] is an invariant like [`RngArrivals::overflow`] rather than a
/// capacity to tune - and [`Screen::note_rng_steps`] checks it unconditionally.
pub const RNG_STEPS_CAPACITY: usize = 40;

/// The [`RngStep`]s one routine took, in the order it took them, for its caller to place
/// on the frame's axis with [`Screen::note_rng_steps`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RngSteps {
    items: [RngStep; RNG_STEPS_CAPACITY],
    len: usize,
    overflow: u32,
}

impl Default for RngSteps {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl RngSteps {
    /// An empty log; `const` so a routine can open one without touching memory.
    pub const EMPTY: Self = Self {
        items: [RngStep::EMPTY; RNG_STEPS_CAPACITY],
        len: 0,
        overflow: 0,
    };

    /// This routine's steps, oldest first.
    #[must_use]
    pub fn steps(&self) -> &[RngStep] {
        &self.items[..self.len]
    }

    /// Steps past [`RNG_STEPS_CAPACITY`]: zero is the only reading a witness should
    /// accept.
    #[must_use]
    pub fn overflow(&self) -> u32 {
        self.overflow
    }

    /// Record one store. `pub(crate)` on purpose: a routine outside this crate claiming a
    /// step would put an RNG draw on the frame that no machine code makes.
    pub(crate) fn push(&mut self, step: RngStep) {
        if self.len < RNG_STEPS_CAPACITY {
            self.items[self.len] = step;
            self.len += 1;
        } else {
            self.overflow += 1;
        }
    }
}

/// What one [`Screen`] was asked at the shell probe's `$5F70` gates, and what it
/// answered.
///
/// `crate::updates::shell_frame` reads the page once per step of every live shell
/// through [`FrameFeed::lit`], and that answer is a function of the page **at that
/// instant**: step *k* of slot *i* sees slot *i*'s own `$5ECA` entry erase and every
/// earlier slot's `$5F9B` exit draw, none of the later ones. Each reading folds
/// `(page address, answered-open, page digest)` through [`shell_probe_fold`], so a
/// witness can tell a live-page feed from a once-per-frame feed without holding every
/// page — the claim P71 could only measure from *outside* the routine.
///
/// Opt-in like [`GateProbe`]: unarmed it writes nothing, so the ordinary frame path
/// pays no digest. Read a disarmed probe and you get silence, not evidence, which is
/// why [`ShellProbe::armed`] is visible.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShellProbe {
    /// Whether readings are being folded.
    pub armed: bool,
    /// Probe readings this page answered — one per step that got past both boundary
    /// checks, for every live record.
    pub calls: u32,
    /// Of those, how many read a lit bit, i.e. how many ran the para/bomb/flier
    /// test chain at `$5F7A`.
    pub opened: u32,
    /// Readings whose address this page does not carry. The domain cannot answer
    /// those and folds them as closed, so a non-zero count says the stream is only
    /// conditionally equal.
    pub off_page: u32,
    /// The order-sensitive fold over every reading, per [`shell_probe_fold`].
    pub fold: u32,
    /// The fold over every reading's **position in this frame's write stream**, per
    /// [`shell_probe_position_fold`].
    ///
    /// The count it folds is only the frame's own while the page-change log is armed
    /// ([`Screen::arm_page_change_log`]); unarmed it stays zero and this fold says
    /// nothing, so it costs nothing on the ordinary path either.
    pub position_fold: u32,
}

impl ShellProbe {
    /// A fresh, disarmed probe; see [`GateProbe::EMPTY`] for why this is a `const`.
    pub const EMPTY: Self = Self {
        armed: false,
        calls: 0,
        opened: 0,
        off_page: 0,
        fold: 0,
        position_fold: 0,
    };
}

impl Screen {
    /// An all-dark page, which is what the game's own init leaves (`data.rs`
    /// omits the hi-res page precisely because init clears it).
    pub const fn new() -> Self {
        Screen {
            page: [0; HIRES_PAGE_SIZE],
            draw_log: BombDrawLog::EMPTY,
            gate_probe: GateProbe::EMPTY,
            para_gate_probe: ParaGateProbe::EMPTY,
            shell_probe: ShellProbe::EMPTY,
            shell_reads: ShellReadPositions::EMPTY,
            gate_reads: GateReadPositions::EMPTY,
            para_reads: ParaReadPositions::EMPTY,
            bomb_arrivals: BombArrivalPositions::EMPTY,
            sound_arrivals: SoundArrivals::EMPTY,
            sound_arrivals_armed: false,
            score_arrivals: ScoreArrivals::EMPTY,
            rng_arrivals: RngArrivals::EMPTY,
            side_effects: SideEffectStream::EMPTY,
            frame_stores: 0,
            frame_store_stream: Vec::new(),
            frame_stores_by_writer: [0; PageWriter::ALL.len()],
            frame_started: false,
            frame_marks: [0; HIRES_PAGE_SIZE / 64],
            frame_snapshot: [0; HIRES_PAGE_SIZE],
            last_writer: [PageWriter::Untagged; HIRES_PAGE_SIZE],
            painter: PageWriter::Untagged,
            page_changes: Vec::new(),
            page_changes_armed: false,
        }
    }

    /// Adopt a page the caller already owns — a front end's frame buffer, or the
    /// machine's RAM in a test. `None` when the slice is not a page.
    pub fn from_page(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != HIRES_PAGE_SIZE {
            return None;
        }
        let mut page = [0u8; HIRES_PAGE_SIZE];
        page.copy_from_slice(bytes);
        Some(Screen {
            page,
            draw_log: BombDrawLog::EMPTY,
            gate_probe: GateProbe::EMPTY,
            para_gate_probe: ParaGateProbe::EMPTY,
            shell_probe: ShellProbe::EMPTY,
            shell_reads: ShellReadPositions::EMPTY,
            gate_reads: GateReadPositions::EMPTY,
            para_reads: ParaReadPositions::EMPTY,
            bomb_arrivals: BombArrivalPositions::EMPTY,
            sound_arrivals: SoundArrivals::EMPTY,
            sound_arrivals_armed: false,
            score_arrivals: ScoreArrivals::EMPTY,
            rng_arrivals: RngArrivals::EMPTY,
            side_effects: SideEffectStream::EMPTY,
            frame_stores: 0,
            frame_store_stream: Vec::new(),
            frame_stores_by_writer: [0; PageWriter::ALL.len()],
            frame_started: false,
            frame_marks: [0; HIRES_PAGE_SIZE / 64],
            frame_snapshot: [0; HIRES_PAGE_SIZE],
            // An adopted page arrives with no history: the Screen did not paint
            // these bytes, so it must not claim it knows who did.
            last_writer: [PageWriter::Untagged; HIRES_PAGE_SIZE],
            painter: PageWriter::Untagged,
            page_changes: Vec::new(),
            page_changes_armed: false,
        })
    }

    /// 【P116a】Declare who is painting from here until the next declaration or the
    /// next [`Screen::begin_frame`], whichever comes first. Only the two store
    /// primitives read it; see [`PageWriter`].
    pub fn set_writer(&mut self, writer: PageWriter) {
        self.painter = writer;
    }

    /// 【P193a】The frame-net recorder's one mark, from the same two primitives that
    /// share [`Screen::record_page_change`]. Not gated by `page_changes_armed`:
    /// a store is a store even in a run that never reads the stream, and the mark is
    /// one OR of a word the cache line already holds.
    /// 【P193a】Anchor the **net** window only: idempotent inside an open frame,
    /// and deliberately leaving the other per-frame windows (painter label, the
    /// streams, the arrival windows) alone.
    ///
    /// It exists for the **restart frame**, whose page work begins before the frame
    /// body: the opening picture is painted by
    /// [`crate::machine_shape::restart_step_with_page`] — which never calls
    /// [`Screen::begin_frame`] — while [`crate::clock::frame_body`] will open its
    /// window again later in the same frame. Anchoring at the top of
    /// [`crate::machine_shape::MachineShape::restart_frame`] makes the window cover *paint plus body*,
    /// which is the unit the board's two page images measure across that frame.
    ///
    /// [`Screen::begin_frame`] deliberately does **not** call this: the frame body
    /// re-opens the per-frame windows every frame, and an unconditional re-anchor
    /// there would drop the opening picture from the restart frame's window. The
    /// anchors are [`crate::game::Game::tick_on`]'s and the two restart doors' —
    /// one per frame, laid down before the body runs.
    pub fn anchor_net(&mut self) {
        if self.frame_started {
            return;
        }
        self.frame_started = true;
        self.frame_marks = [0; HIRES_PAGE_SIZE / 64];
        self.frame_stores = 0;
        self.frame_store_stream.clear();
        self.frame_stores_by_writer = [0; PageWriter::ALL.len()];
        self.frame_snapshot = self.page;
    }

    /// 【P193a】Close the net window so the next [`Screen::anchor_net`] lays a fresh
    /// anchor. Every frame door — [`crate::game::Game::tick_on`] and the two restart
    /// doors — runs **close-then-anchor** at the top of the frame, which gives one
    /// window per frame without asking the reader to close anything: the window
    /// stays open after the frame ends (that is when the rides read it), and the
    /// next door resets it. A parked session runs no door, so its last frame's
    /// window stands — harmless, because the restart door that follows closes and
    /// re-anchors on the parked page the parked passes are asserted to leave standing.
    pub fn close_net_window(&mut self) {
        self.frame_started = false;
    }

    /// 【P193a】The frame-net recorder's one mark, from the same two primitives that
    /// share [`Screen::record_page_change`]. Not gated by `page_changes_armed`:
    /// a store is a store even in a run that never reads the stream, and the mark is
    /// one OR of a word the cache line already holds.
    fn note_byte_stored(&mut self, offset: usize) {
        if !self.frame_started {
            return;
        }
        self.frame_stores += 1;
        self.frame_marks[offset / 64] |= 1u64 << (offset % 64);
        if self.page_changes_armed {
            self.frame_store_stream
                .push(u16::try_from(offset).expect("a page offset fits in a u16"));
            self.frame_stores_by_writer[self.painter.slot()] += 1;
        }
    }

    /// 【P195a】How many HIRES **stores** the open frame window has taken — every
    /// [`Screen::record_page_change`]-adjacent store primitive, whether or not the byte
    /// moved. This is the currency the board's own store census counts in (a 6502
    /// `STA` lands whether or not the cell changes), which is why [`RngArrival`] carries
    /// it beside its [`RngArrival::position`]: the two sides can only be lined up in a
    /// currency both count in, and [`Screen::page_changes`] is not it (it skips bytes
    /// that net to nothing — 【P194a】 measured **336,143 of 533,727** marks in that
    /// class on one ride).
    #[must_use]
    pub fn frame_store_count(&self) -> u64 {
        self.frame_stores
    }

    /// 【P196a】This frame's **gross page store stream**: the page offset of every
    /// store made inside the open net window, oldest first. Empty unless
    /// [`Screen::arm_page_change_log`] was called; its length is always
    /// [`Screen::frame_store_count`].
    ///
    /// This is the domain's half of the store-by-store comparison in
    /// `sabotage-semantic`'s `domain_store_stream_tests`, where the machine's bus hands
    /// over the same sequence read straight off `Bus::write`. Together they answer the
    /// question 【P194a】 had to leave open — not "which bytes differ" (byte-level since
    /// 【P194a】) and not "how many stores did the frame take" (per-frame totals since
    /// 【P195a】) but "**in what order, at which bytes**".
    #[must_use]
    pub fn frame_store_stream(&self) -> &[u16] {
        &self.frame_store_stream
    }

    /// 【P196a】How many **gross** stores the open frame window credits to `writer`.
    /// The sum over [`PageWriter::ALL`] is [`Screen::frame_store_count`] — pinned as a
    /// domain witness, because a drawer that stores without declaring itself lands on
    /// [`PageWriter::Untagged`] and the sum would still close, so the sum alone cannot
    /// be the only check.
    #[must_use]
    pub fn frame_stores_by_writer(&self, writer: PageWriter) -> u64 {
        u64::from(self.frame_stores_by_writer[writer.slot()])
    }

    /// 【P193a】How many page bytes **net changed** inside the open frame window: a
    /// byte counted iff it was stored at least once this frame and its current value
    /// differs from the value [`Screen::anchor_net`] captured when the window opened.
    /// A frame containing [`Screen::clear`] marks the whole page, because the wipe
    /// itself is a store pass — see there.
    ///
    /// This is the quantity the *board* can answer on its own — the machine leaves no
    /// write stream, only the two page images on either side of the frame — so it is
    /// the half of [`crate::game::SideEffectStream`] a ride can close against the board
    /// every frame (【P193a】, `sabotage-semantic`'s `domain_survival_bot_tests`).
    /// The write **count** stays domain-only; the set of net-changed bytes being a
    /// superset of the board's byte-by-byte difference set is the observable that
    /// catches a missed recording, and the two counts being equal at the byte-identical
    /// boundary is the cheap per-frame statement.
    ///
    /// # Panics
    ///
    /// When no frame window is open — the honest reading there is "this page never
    /// ticked a frame", not "zero bytes changed".
    #[must_use]
    pub fn net_page_changed(&self) -> usize {
        assert!(
            self.frame_started,
            "net-change accounting needs a frame window: Screen::anchor_net opens it"
        );
        self.frame_marks
            .iter()
            .enumerate()
            .map(|(word_index, &marked_word)| {
                // One `trailing_zeros` per **marked** byte and nothing at all for a word
                // the frame never stored into: a ride frame marks a few hundred bytes out
                // of 128 words, and this runs once per boundary of rides that have tens of
                // thousands of boundaries — the same arithmetic as counting every byte, at
                // the price of the bytes that were actually written.
                let mut remaining = marked_word;
                let mut changed = 0;
                while remaining != 0 {
                    let bit = remaining.trailing_zeros() as usize; // 0..64, and usize fits it on any target
                    let offset = word_index * 64 + bit;
                    if self.page[offset] != self.frame_snapshot[offset] {
                        changed += 1;
                    }
                    remaining &= remaining - 1;
                }
                changed
            })
            .sum()
    }

    /// 【P194a】Was this page byte **stored** at least once inside the open frame window,
    /// whatever its value ended as? The marked set is the session's own answer to "the
    /// drawers wrote here this frame"; [`Screen::net_page_changed`] is that set filtered
    /// by "and the value ended different from the anchor".
    ///
    /// The two are not interchangeable and the gap between them is legal and routinely
    /// large: an erase pass followed by a redraw of the same pixels, or a merge landing
    /// on the value already there, marks bytes the board's two page images cannot see.
    /// The **other** direction is not legal: a byte the board's two images show differing
    /// that the session never marked is a store primitive that failed to record itself.
    /// 【P194a】states that implication byte by byte, so a missed recording names its own
    /// address instead of only moving an aggregate count — the rides assert it in
    /// `sabotage-semantic`'s `domain_survival_bot_tests` and `domain_standalone_replay_tests`.
    ///
    /// # Panics
    ///
    /// When no frame window is open — same reason as [`Screen::net_page_changed`].
    #[must_use]
    pub fn net_marked_at(&self, offset: usize) -> bool {
        assert!(
            self.frame_started,
            "net-change accounting needs a frame window: Screen::anchor_net opens it"
        );
        self.frame_marks[offset / 64] & (1u64 << (offset % 64)) != 0
    }

    /// 【P194a】How many page bytes the open window stored into — the census counterpart
    /// of [`Screen::net_marked_at`]. A frame containing [`Screen::clear`] marks the whole
    /// page (【P193a】: the wipe is one store pass over 8 KiB), so [`HIRES_PAGE_SIZE`] is
    /// its value there; a frame that painted nothing marks 0, and
    /// `net_marked_bytes() - net_page_changed()` is exactly the written-but-landed-back
    /// where-it-started set — what an erase/redraw pair costs the board's view.
    ///
    /// # Panics
    ///
    /// When no frame window is open — same reason as [`Screen::net_page_changed`].
    #[must_use]
    pub fn net_marked_bytes(&self) -> usize {
        assert!(
            self.frame_started,
            "net-change accounting needs a frame window: Screen::anchor_net opens it"
        );
        self.frame_marks
            .iter()
            .map(|word| {
                usize::try_from(word.count_ones()).expect("a 64-bit word holds at most 64 marks")
            })
            .sum()
    }

    /// Start a frame: the painter label returns to [`PageWriter::Untagged`] so a
    /// drawer that forgets to declare itself shows up as unattributed rather than as
    /// the previous drawer. Changes no page byte and no state.
    pub fn begin_frame(&mut self) {
        self.painter = PageWriter::Untagged;
        self.page_changes.clear();
        self.shell_reads = ShellReadPositions::EMPTY;
        self.gate_reads = GateReadPositions::EMPTY;
        self.para_reads = ParaReadPositions::EMPTY;
        self.bomb_arrivals = BombArrivalPositions::EMPTY;
        self.sound_arrivals = SoundArrivals::EMPTY;
        self.score_arrivals = ScoreArrivals::EMPTY;
        self.rng_arrivals = RngArrivals::EMPTY;
        self.side_effects = SideEffectStream::EMPTY;
    }

    /// 【P167a】Start recording **this frame's** page changes
    /// ([`Screen::page_changes`]). Like every observer here it writes no byte and folds no
    /// state, so the same rides stay byte-identical with and without it. It is opt-in because
    /// an ordinary frame changes hundreds of page bytes and a front end that never compares
    /// front end that never compares timelines should not pay for a vector.
    ///
    /// ★【P192a】this switch is **shared** with the score-arrival window
    /// ([`Screen::score_arrivals`]) and, since 【P195a】, with the RNG-step window
    /// ([`Screen::rng_arrivals`]): a score store or a random draw records only while
    /// the page-change recorder is armed. The reason is the trap [`Screen::arm_sound_arrivals`] spells
    /// out — an unarmed write stream leaves every [`ScoreArrival::position`] at zero,
    /// and a timeline of score events all pinned to frame position zero is the one
    /// reading that would lie about the frame's order.
    pub fn arm_page_change_log(&mut self) {
        self.page_changes_armed = true;
    }

    /// This frame's recorded changes, oldest first. Empty unless
    /// [`Screen::arm_page_change_log`] was called, and cleared by [`Screen::begin_frame`] —
    /// so one arm plus one tick is a statement about one frame.
    #[must_use]
    pub fn page_changes(&self) -> &[PageChange] {
        &self.page_changes
    }

    /// Take this frame's changes, leaving the recorder armed and the window empty.
    pub fn take_page_changes(&mut self) -> Vec<PageChange> {
        std::mem::take(&mut self.page_changes)
    }

    /// The recorder's one write path, shared by both store primitives so the `eor`/`sta`
    /// sprites and the plain `sta` passes cannot drift apart.
    fn record_page_change(&mut self, addr: u16, before: u8, after: u8) {
        if !self.page_changes_armed || before == after {
            return;
        }
        self.page_changes.push(PageChange {
            addr,
            before,
            after,
            writer: self.painter,
        });
    }

    /// Who last wrote the byte at `addr`, according to the stamps the drawers left.
    /// A byte the domain never painted — an adopted page, or one `clear`ed under
    /// someone else's hands — reads as the label that was current when the domain
    /// last touched it, which is why [`Screen::from_page`] and [`Screen::clear`]
    /// both wipe the ledger rather than keep a story they did not witness.
    ///
    /// # Panics
    ///
    /// On an address outside the page, like every other page accessor here.
    #[must_use]
    pub fn last_writer_at(&self, addr: u16) -> PageWriter {
        assert!(
            is_hires_address(addr),
            "last-writer lookup at ${addr:04X} is outside the HIRES page"
        );
        self.last_writer[usize::from(addr - HIRES_PAGE_BASE)]
    }

    /// How many **lit** bytes no drawer claimed. Zero over a ride is the statement
    /// "every lit byte on this page has a named painter"; a non-zero count names a
    /// writer the ledger does not know about, which is a registered gap rather than a
    /// rounding error.
    #[must_use]
    pub fn untagged_lit(&self) -> usize {
        self.page
            .iter()
            .zip(self.last_writer.iter())
            .filter(|(&byte, &writer)| byte != 0 && writer == PageWriter::Untagged)
            .count()
    }

    /// Start recording the bomb drawer's merge passes. The recorder changes no
    /// byte and no state — it only copies what [`Screen::bomb_pass`] was asked —
    /// but it is opt-in so that ordinary callers pay nothing for it.
    pub fn arm_bomb_draw_log(&mut self) {
        self.draw_log.armed = true;
    }

    /// Stop recording. The window keeps whatever it holds until
    /// [`Screen::clear_bomb_draw_log`], and the frame's arrival positions keep their own
    /// per-frame life through [`Screen::begin_frame`].
    ///
    /// 【P173a】added for the rides that trace a handful of frames of a life: an arrival
    /// costs the recorder a whole-page digest, so a witness that reads one traced frame
    /// switches the recorder off before the cheap frames resume — 【P170a】's cost law,
    /// learned once on the shell probe.
    pub fn disarm_bomb_draw_log(&mut self) {
        self.draw_log.armed = false;
    }

    /// Drop this window's arrivals (the recorder stays armed). Call it once per
    /// frame to make [`Screen::bomb_draw_log`] a per-frame statement.
    pub fn clear_bomb_draw_log(&mut self) {
        self.draw_log.len = 0;
        self.draw_log.overflow = 0;
        self.draw_log.contacts_erase = 0;
        self.draw_log.contacts_draw = 0;
        self.draw_log.contacts_erase_own = 0;
        self.draw_log.contacts_erase_mixed = 0;
        self.draw_log.contacts_draw_own = 0;
        self.draw_log.contacts_draw_mixed = 0;
        self.draw_log.mixed_erase = None;
    }

    /// What the current window recorded. See [`BombDrawLog`].
    #[must_use]
    pub fn bomb_draw_log(&self) -> BombDrawLog {
        self.draw_log
    }

    /// Where in **this frame** each bomb merge pass arrived ([`ReadPositions`]) — empty
    /// until [`Screen::arm_bomb_draw_log`], cleared every frame by
    /// [`Screen::begin_frame`], and complete even when [`Screen::bomb_draw_log`] has run
    /// out of room. 【P173a】
    #[must_use]
    pub fn bomb_arrival_positions(&self) -> BombArrivalPositions {
        self.bomb_arrivals
    }

    /// 【P174a】Start recording **this frame's** speaker bursts
    /// ([`Screen::sound_arrivals`]).
    ///
    /// ★This window counts against [`Screen::page_changes`], so a witness that wants
    /// meaningful positions has to arm **both**: unarmed page changes leave every position
    /// at zero, which is the one reading that would make the three bursts look like they
    /// all arrive at the top of the frame. `sabotage-semantic`'s rides arm both together.
    pub fn arm_sound_arrivals(&mut self) {
        self.sound_arrivals_armed = true;
    }

    /// Stop recording, keeping what this window already holds — the counterpart the other
    /// observers have, so a ride can go back to the cheap path after a sampled frame.
    pub fn disarm_sound_arrivals(&mut self) {
        self.sound_arrivals_armed = false;
    }

    /// This frame's speaker bursts ([`SoundArrivals`]) — empty until
    /// [`Screen::arm_sound_arrivals`], cleared every frame by [`Screen::begin_frame`].
    #[must_use]
    pub fn sound_arrivals(&self) -> SoundArrivals {
        self.sound_arrivals
    }

    /// The recorder's one write, from the frame's own sound call sites in
    /// [`crate::clock`] — the only place that knows which of the three bursts is running
    /// and how many reads it spent. Not `pub`: a caller outside the frame model would be
    /// placing a burst it has no business dating.
    pub(crate) fn note_sound_arrival(&mut self, site: SoundSite, strobes: u8) {
        if !self.sound_arrivals_armed {
            return;
        }
        let index = self.sound_arrivals.arrivals().len();
        self.sound_arrivals.push(SoundArrival {
            site,
            position: self.page_changes.len() as u32,
            strobes,
            stores_before: self.frame_stores,
        });
        // 【P207】A burst that spent no `$C030` read left no trace on the board's bus,
        // so it gets no entry in the cross-kind stream: the stream is the interleaving
        // of what the frame **did**, and a muted call did nothing the machine could
        // count. The window keeps the entry — it is the frame's claim about all three of
        // its call sites, audible or not.
        if strobes > 0 {
            self.push_effect(EffectKind::Speaker, index, strobes);
        }
    }

    /// 【P192a】This frame's `$5BB8` score stores ([`ScoreArrivals`]) — empty until
    /// [`Screen::arm_page_change_log`] (the shared switch; see its ★ note), cleared
    /// every frame by [`Screen::begin_frame`].
    #[must_use]
    pub fn score_arrivals(&self) -> ScoreArrivals {
        self.score_arrivals
    }

    /// 【P195a】This frame's random-number steps ([`RngArrivals`]) — empty until
    /// [`Screen::arm_page_change_log`] (the shared switch), cleared every frame by
    /// [`Screen::begin_frame`].
    #[must_use]
    pub fn rng_arrivals(&self) -> RngArrivals {
        self.rng_arrivals
    }

    /// The recorder's one score write, from the frame's own `$5BB8` path in
    /// [`crate::updates::increase_score_with_screen`] — the only place that holds the
    /// delta, the post-add score and the page in the same breath. Shares the
    /// page-change switch on purpose: a score arrival with nothing to count against
    /// would place every payment at position zero. Not `pub`: a caller outside the
    /// frame model would be dating a store it has no business placing.
    pub(crate) fn note_score_arrival(&mut self, delta: u8, score: crate::score::Bcd16) {
        if !self.page_changes_armed {
            return;
        }
        let index = self.score_arrivals.arrivals().len();
        self.score_arrivals.push(ScoreArrival {
            addr: INCREASE_SCORE_ADDR,
            delta,
            score,
            position: self.page_changes.len() as u32,
            stores_before: self.frame_stores,
        });
        // 【P207】Every score store the window records is a store the bus saw, so unlike
        // a silent burst this one always enters the cross-kind stream.
        self.push_effect(EffectKind::Score, index, delta);
    }

    /// 【P195a】Place one RNG step on the frame's side-effect axis, from the law
    /// that takes it. Like [`Screen::note_score_arrival`] this writes no page byte
    /// and folds no state: it says *when in the frame's write stream* the word moved.
    pub(crate) fn note_rng_draw(&mut self, writer: RngWriter, detail: u8, rng_after: u16) {
        if !self.page_changes_armed {
            return;
        }
        let index = self.rng_arrivals.arrivals().len();
        self.rng_arrivals.push(RngArrival {
            writer,
            detail,
            rng_after,
            position: self.page_changes.len() as u32,
            stores_before: self.frame_stores,
        });
        // 【P207】and on the cross-kind stream, in the same breath and with the same
        // ordinal: an [`RngArrival`] and its [`SideEffect`] are one fact recorded twice
        // only in the sense that a row and its index are one fact.
        self.push_effect(EffectKind::Rng, index, detail);
    }

    /// 【P197a】Place the RNG stores a routine made inside itself on the frame's axis,
    /// in the order it made them. The caller is the frame model ([`crate::clock`])
    /// standing at that routine's return: the routine draws no page, so no HIRES store
    /// can sit between its own steps and the return, and dating them all at the frame's
    /// current store count is the machine's own fact rather than a rounding. Same
    /// currency as [`Screen::note_rng_draw`], which is what a step taken with the page
    /// in hand uses.
    pub(crate) fn note_rng_steps(&mut self, steps: RngSteps) {
        // 【P197a】A dropped step would put an RNG draw on the frame that the machine
        // makes and the frame axis does not carry, so the ceiling is checked whether or
        // not the window is armed: it is a claim about the routine, not about the log.
        assert_eq!(
            steps.overflow(),
            0,
            "one routine drew {} times, past the {} stores its body can make",
            steps.steps().len() + usize::try_from(steps.overflow()).unwrap_or(usize::MAX),
            RNG_STEPS_CAPACITY
        );
        for step in steps.steps() {
            self.note_rng_draw(step.writer, step.detail, step.rng_after);
        }
    }

    /// 【P207】This frame's side effects in the order the frame ran them, across all
    /// three kinds ([`SideEffectStream`]) — empty until the kind's own window is armed
    /// ([`Screen::arm_page_change_log`] for [`EffectKind::Score`] and
    /// [`EffectKind::Rng`], [`Screen::arm_sound_arrivals`] for [`EffectKind::Speaker`]),
    /// cleared every frame by [`Screen::begin_frame`].
    ///
    /// This is the frame model's answer to the question each window cannot answer alone:
    /// not "in what order did the bursts run" but "in what order did anything that is not
    /// a page write happen". The board's bus is the only other thing that ever held that
    /// answer, which is why [`SideEffect::stores_before`] is in the currency the bus
    /// counts in.
    #[must_use]
    pub fn side_effects(&self) -> &[SideEffect] {
        &self.side_effects.items[..self.side_effects.len]
    }

    /// 【P207】Effects past [`SIDE_EFFECT_STREAM_CAPACITY`] this frame. Zero is the only
    /// reading a witness should accept; a frame that overflows has outgrown the
    /// arithmetic ceiling spelled out on [`SIDE_EFFECT_STREAM_CAPACITY`].
    #[must_use]
    pub fn side_effects_overflow(&self) -> u32 {
        self.side_effects.overflow
    }

    /// The stream's one write path. Called from each kind's own `note_*` method, which
    /// is why it takes the ordinal rather than counting one: the ordinal has to be the
    /// one the kind's window gave this entry, or an effect could point back into the
    /// window at the wrong row.
    fn push_effect(&mut self, kind: EffectKind, index: usize, detail: u8) {
        self.side_effects.push(SideEffect {
            kind,
            index: u8::try_from(index).expect("an effect ordinal fits a byte"),
            detail,
            position: self.page_changes.len() as u32,
            stores_before: self.frame_stores,
        });
    }

    /// The recorder's one write, from the caller that knows which pass this is.
    /// [`crate::updates::bomb_sprite_passes`] is that caller: it owns the
    /// `old_status`/`status` gates that decide whether `$69F4`/`$6A0F` runs at
    /// all, and it holds the sprite bytes, so nothing outside it can answer the
    /// question without re-deriving the gates somewhere else.
    pub(crate) fn record_bomb_draw(&mut self, arm: bool, row: u8, col: u8, sprite: &[u8; 8]) {
        if !self.draw_log.armed {
            return;
        }
        // 【P173a】Where this pass landed in the frame's write stream, pushed **before**
        // the capacity check below: the arrival log is a capped window, this stream is
        // the frame. The count is taken now — before the merge — because the pass's own
        // stores are exactly what must not count as having happened first.
        self.bomb_arrivals.push(self.page_changes.len() as u32);
        if self.draw_log.len == BOMB_DRAW_LOG_CAPACITY {
            self.draw_log.overflow += 1;
            return;
        }
        // The eight bytes this pass is about to merge into, read before the merge.
        // Same address law as [`Screen::bomb_pass_contacts`]: four consecutive
        // lines from `row`, two byte-adjacent columns from `col`, `Y` a byte
        // register, and the non-asserting [`line_address_raw`] so that a deep row is
        // recorded as it is rather than panicking the recorder before the merge can.
        let mut page_before = [0u8; BOMB_SPRITE_BYTES];
        for (offset, byte) in page_before.iter_mut().enumerate() {
            let rows = u8::try_from(offset / 2).expect("four rows per sprite");
            let side = u8::try_from(offset % 2).expect("two bytes per row");
            let addr = line_address_raw(row.wrapping_add(rows))
                .wrapping_add(u16::from(col.wrapping_add(side)));
            if is_hires_address(addr) {
                *byte = self.page[usize::from(addr - HIRES_PAGE_BASE)];
            }
        }
        self.draw_log.entries[self.draw_log.len] = BombDrawArrival {
            arm,
            row,
            col,
            sprite: *sprite,
            page_digest: self.page_digest(),
            page_before,
        };
        self.draw_log.len += 1;
    }

    /// Count the contacts one pass merged, from the caller that knows which pass it
    /// is. A merge onto dark page counts nothing, and an unarmed recorder keeps its
    /// zeros, so a witness that forgot to arm itself still reads silence.
    ///
    /// It takes the pass's whole [`SpriteContacts`] rather than a count because
    /// 【P115a】the same contacts carry their byte cause: the totals split into
    /// self-caused ([`SpriteContacts::own_sprite`]) and [`SpriteContacts::mixed`],
    /// and that split is what says whether "the erase pass just sees its own sprite"
    /// is the whole story.
    pub(crate) fn record_bomb_contacts(&mut self, arm: bool, contacts: &SpriteContacts) {
        if !self.draw_log.armed || contacts.is_empty() {
            return;
        }
        let total = u32::try_from(contacts.len()).expect("a frame cannot exceed a u32 of contacts");
        let own = u32::try_from(contacts.own_sprite()).expect("own <= total");
        let mixed = total - own;
        if !arm && self.draw_log.mixed_erase.is_none() {
            // 【P116a】Keep the residue with its author while the page still knows
            // both: the ledger stamp is about to be overwritten by this very merge.
            self.draw_log.mixed_erase = contacts.iter().find_map(|contact| {
                (contact.lit_before != contact.sprite_byte).then_some(MixedContact {
                    row_after: contact.row_after,
                    column: contact.column,
                    lit_before: contact.lit_before,
                    sprite_byte: contact.sprite_byte,
                    owner: contact.owner_before,
                })
            });
        }
        if arm {
            self.draw_log.contacts_draw += total;
            self.draw_log.contacts_draw_own += own;
            self.draw_log.contacts_draw_mixed += mixed;
        } else {
            self.draw_log.contacts_erase += total;
            self.draw_log.contacts_erase_own += own;
            self.draw_log.contacts_erase_mixed += mixed;
        }
    }

    /// Start folding this page's `$5460` gate stream. Changes no byte and no
    /// game state; see [`GateProbe`].
    pub fn arm_gate_probe(&mut self) {
        self.gate_probe.armed = true;
    }

    /// Stop folding the gate stream. 【P170a】's cost lesson, applied here: a probe that
    /// stays armed folds a page digest into **every** later frame, so a witness that
    /// only needs one frame disarms it again when that frame has been ticked.
    pub fn disarm_gate_probe(&mut self) {
        self.gate_probe.armed = false;
    }

    /// Zero the counters and both folds, staying armed — the per-ride reset, so a
    /// witness can compare a ride's fold against a machine-side fold accumulated
    /// over the same span.
    ///
    /// ★Every field of [`GateProbe`] is zeroed here on purpose: 【P170a】 added
    /// [`ShellProbe::position_fold`] and missed it in this same kind of reset, which
    /// manufactured twenty frames of divergence that looked like a finding.
    pub fn reset_gate_probe(&mut self) {
        self.gate_probe.calls = 0;
        self.gate_probe.opened = 0;
        self.gate_probe.fold = 0;
        self.gate_probe.position_fold = 0;
    }

    /// What has been folded so far. See [`GateProbe`].
    #[must_use]
    pub fn gate_probe(&self) -> GateProbe {
        self.gate_probe
    }

    /// This frame's `$5460` gate positions ([`ReadPositions`]) — empty until
    /// [`Screen::arm_gate_probe`], and cleared every frame by [`Screen::begin_frame`].
    #[must_use]
    pub fn gate_read_positions(&self) -> GateReadPositions {
        self.gate_reads
    }

    /// The recorder's one write, from inside [`Screen::shrapnel_gate`] — the
    /// only place the gate's own answer and the page it was answered from are
    /// both in hand.
    fn record_gate_probe(&mut self, row: u8, col: u8, opened: bool) {
        if !self.gate_probe.armed {
            return;
        }
        self.gate_probe.calls += 1;
        self.gate_probe.opened += u32::from(opened);
        self.gate_probe.fold =
            gate_probe_fold(self.gate_probe.fold, row, col, opened, self.page_digest());
        // The gate is read-only, so the page it is answering from is the page it will
        // answer from: this frame's change count is already final for this call, and
        // the number below is the call's place in the frame's write stream.
        let changes_taken = self.page_changes.len() as u32;
        self.gate_probe.position_fold =
            gate_probe_position_fold(self.gate_probe.position_fold, row, col, changes_taken);
        self.gate_reads.push(changes_taken);
    }

    /// Start folding this page's `$4C8E` para-gate stream. Changes no byte and no
    /// game state; see [`ParaGateProbe`].
    pub fn arm_para_gate_probe(&mut self) {
        self.para_gate_probe.armed = true;
    }

    /// Stop folding para readings; see [`Screen::disarm_shell_probe`] for why this
    /// exists — each folded reading costs a page digest, so a sweep that samples one
    /// frame in several disarms between the frames it compares. 【P172a】
    pub fn disarm_para_gate_probe(&mut self) {
        self.para_gate_probe.armed = false;
    }

    /// Zero the counters and both folds, staying armed — the per-ride reset.
    ///
    /// ★Every field of [`ParaGateProbe`] is zeroed here on purpose; see
    /// [`Screen::reset_gate_probe`] for the twenty fake divergences a missed field
    /// manufactured once already.
    pub fn reset_para_gate_probe(&mut self) {
        self.para_gate_probe.calls = 0;
        self.para_gate_probe.opened = 0;
        self.para_gate_probe.off_page = 0;
        self.para_gate_probe.fold = 0;
        self.para_gate_probe.position_fold = 0;
    }

    /// What has been folded so far. See [`ParaGateProbe`].
    #[must_use]
    pub fn para_gate_probe(&self) -> ParaGateProbe {
        self.para_gate_probe
    }

    /// This frame's `$4C8E` para positions ([`ReadPositions`]) — empty until
    /// [`Screen::arm_para_gate_probe`], and cleared every frame by
    /// [`Screen::begin_frame`]. 【P172a】
    #[must_use]
    pub fn para_read_positions(&self) -> ParaReadPositions {
        self.para_reads
    }

    /// The recorder's one write, from inside the para merge — the only place the
    /// gate's own reading and the page it was read from are both in hand. Off-page
    /// readings are folded as closed, and counted, because the machine still reads
    /// `($76),Y` wherever it points and this page cannot say what it found there.
    fn record_para_gate_probe(&mut self, addr: u16, opened: bool, on_page: bool) {
        if !self.para_gate_probe.armed {
            return;
        }
        self.para_gate_probe.calls += 1;
        self.para_gate_probe.opened += u32::from(opened);
        if !on_page {
            self.para_gate_probe.off_page += 1;
        }
        self.para_gate_probe.fold =
            para_gate_fold(self.para_gate_probe.fold, addr, opened, self.page_digest());
        // 【P172a】Taken before the caller's store: this reading's place in the frame is
        // the number of page changes this frame had already taken, its own pass's head
        // rows and earlier tail stores included.
        let changes_taken = self.page_changes.len() as u32;
        self.para_gate_probe.position_fold =
            para_probe_position_fold(self.para_gate_probe.position_fold, addr, changes_taken);
        self.para_reads.push(changes_taken);
    }

    /// Start folding this page's `$5F70` shell-probe stream. Changes no byte and no
    /// game state; see [`ShellProbe`].
    pub fn arm_shell_probe(&mut self) {
        self.shell_probe.armed = true;
    }

    /// Stop folding readings. The fold costs a page digest per reading, so a sweep that
    /// samples one frame in several disarms between the ones it compares rather than
    /// paying for every frame in between; the stream it already recorded stays put
    /// until [`Screen::reset_shell_probe`] or the next frame clears it.
    pub fn disarm_shell_probe(&mut self) {
        self.shell_probe.armed = false;
    }

    /// Zero the counters and the fold, staying armed — the per-ride reset.
    pub fn reset_shell_probe(&mut self) {
        self.shell_probe.calls = 0;
        self.shell_probe.opened = 0;
        self.shell_probe.off_page = 0;
        self.shell_probe.fold = 0;
        self.shell_probe.position_fold = 0;
    }

    /// What has been folded so far. See [`ShellProbe`].
    #[must_use]
    pub fn shell_probe(&self) -> ShellProbe {
        self.shell_probe
    }

    /// This frame's reading positions ([`ShellReadPositions`]) — empty until
    /// [`Screen::arm_shell_probe`], and cleared every frame by [`Screen::begin_frame`].
    #[must_use]
    pub fn shell_read_positions(&self) -> ShellReadPositions {
        self.shell_reads
    }

    /// `$5F70 and ($76),Y`, answered **and recorded**: the same question
    /// [`Screen::probe_pixel`] asks, plus one fold of the page it was answered from.
    /// This is the entry `crate::updates::shell_frame` uses when the page is domain
    /// state, so the readings a witness compares are the routine's own, not a
    /// caller's summary of them. Unarmed it is `probe_pixel` with no bookkeeping.
    pub fn shell_probe_pixel(&mut self, row: u8, x_pixel: u16) -> bool {
        let opened = self.probe_pixel(row, x_pixel);
        if self.shell_probe.armed {
            let addr = Self::pixel_addr(row, x_pixel);
            let on_page = is_hires_address(addr);
            self.shell_probe.calls += 1;
            self.shell_probe.opened += u32::from(opened);
            if !on_page {
                self.shell_probe.off_page += 1;
            }
            self.shell_probe.fold =
                shell_probe_fold(self.shell_probe.fold, addr, opened, self.page_digest());
            self.shell_probe.position_fold = shell_probe_position_fold(
                self.shell_probe.position_fold,
                addr,
                self.page_changes.len() as u32,
            );
            self.shell_reads.push(self.page_changes.len() as u32);
        }
        opened
    }

    /// The page as bytes, for a renderer or a diff.
    pub fn page(&self) -> &[u8; HIRES_PAGE_SIZE] {
        &self.page
    }

    /// This page's [`page_digest_of`], right now.
    pub fn page_digest(&self) -> u32 {
        page_digest_of(&self.page)
    }

    /// `($76),Y` / `($7D),Y`: one page byte.
    ///
    /// # Panics
    ///
    /// Panics below `$2000` or at/above `$4000`.
    pub fn byte_at(&self, addr: u16) -> u8 {
        let offset = addr.wrapping_sub(HIRES_PAGE_BASE) as usize;
        assert!(
            offset < HIRES_PAGE_SIZE,
            "${addr:04X} is outside the hi-res page"
        );
        self.page[offset]
    }

    /// The address `$5F70` probes for `(row, x_pixel)`: `line + column`, with the
    /// column and mask taken from the machine's x tables.
    pub fn pixel_addr(row: u8, x_pixel: u16) -> u16 {
        let column = u16::from(x_pixel_to_column(x_pixel));
        hires_line(row) + column
    }

    /// `$5F70 and ($76),Y`: does the pixel at `(row, x_pixel)` sit on a lit bit?
    ///
    /// This is the shell probe's gate and the shape every `$5EAC` step asks; it
    /// takes **bit 7 seriously** because `and ($76),Y` does.
    pub fn probe_pixel(&self, row: u8, x_pixel: u16) -> bool {
        debug_assert!(
            x_pixel < SCREEN_X_PIXELS,
            "x_pixel {x_pixel} past the 280-entry x tables"
        );
        self.byte_at(Self::pixel_addr(row, x_pixel)) & x_pixel_mask(x_pixel) != 0
    }

    /// The page in the shape the shell entries ask for: a closure taking
    /// `(x_hi, y_hi)` — **x first**, because that is the order
    /// `crate::updates::shell_frame` (private) feeds it (`$5F68 ldx $7D` loads the
    /// probe x, and `$4EDE,x`/`$4FF6,x` resolve the column and mask from it),
    /// whereas [`Screen::probe_pixel`] is `(row, x)` because the machine builds
    /// the *address* from the row first. The adapter is the only place the two
    /// orders meet, which is the point: a caller that hands over a page cannot
    /// get the arguments backwards.
    ///
    /// `x_hi` is a byte register on the machine, so this path only ever sees
    /// 0..=255; the x tables run to 280 pixels, and 256..279 are reachable
    /// through [`Screen::probe_pixel`] alone.
    pub fn as_probe(&self) -> impl Fn(u8, u8) -> bool + '_ {
        move |x_hi, y_hi| self.probe_pixel(y_hi, u16::from(x_hi))
    }

    /// The `$5460`-style gate over a sprite strip: `any(bits[k] & and_mask &
    /// page[addr + k])`. `and_mask` is a parameter on purpose — the gate legs the
    /// machine runs pass `$7F`, and any other constant is a different test.
    pub fn strip_hits(&self, addr: u16, bits: &[u8], and_mask: u8) -> bool {
        bits.iter()
            .enumerate()
            .any(|(k, &bit)| self.byte_at(addr + k as u16) & and_mask & bit != 0)
    }

    /// The drawer's merge and its contact question, per the bomb draw's own
    /// order (`$6AA3 eor ($7D),Y` / `$6AA5 sta ($7D),Y` / `$6AA7 cmp $6BCE,X`):
    /// XOR every sprite byte into the page, then report whether any **stored**
    /// byte differs from its sprite byte — which is exactly "the page was lit
    /// under this sprite before the draw", the condition that reaches
    /// `$6AD8 lda #$01 / $6ADA sta $81` once the routine's `$7F` latch is armed.
    ///
    /// The comparison is on the whole byte: `bits = [0x80]` over a page holding
    /// `0x80` reports contact, because the store leaves `$00` and `$00 != $80`.
    /// A routine that compares masked bytes instead is a different test: pass it
    /// masked sprites, and do not blend the two comparisons here.
    pub fn xor_draw(&mut self, addr: u16, bits: &[u8]) -> bool {
        let mut contact = false;
        for (k, &bit) in bits.iter().enumerate() {
            let at = addr + k as u16;
            let offset = at.wrapping_sub(HIRES_PAGE_BASE) as usize;
            assert!(
                offset < HIRES_PAGE_SIZE,
                "${at:04X} is outside the hi-res page"
            );
            let merged = self.page[offset] ^ bit;
            // $6AA7 cmp <sprite> / $6AAA beq: equal means the page was dark.
            contact |= merged != bit;
            self.note_byte_stored(offset);
            self.record_page_change(at, self.page[offset], merged);
            self.page[offset] = merged;
            self.last_writer[offset] = self.painter;
        }
        contact
    }

    /// `$6A87-$6AC7`: one bomb sprite pass — the drawer the bomb routine calls
    /// twice per slot, to erase (`$69F4`) and to draw (`$6A0F`).
    ///
    /// The leg merges a **2 columns x 4 rows** sprite: `$6A89 sta $79` with
    /// `#$04` rows, the line address re-read from the same `$4D5E`/`$4E1E` pair
    /// the probe uses (`$6A92`/`$6A97`) and `$77` stepped once per row
    /// (`$6A9C inc $77`), so the four rows are **consecutive**; the two sprite
    /// bytes of each row land at `line + Y` and `line + (Y + 1)`
    /// (`$6AA3`/`$6AA5`, then `$6AAF iny` and `$6AB3`/`$6AB5`) — and `Y` is a
    /// **byte register**, so the second address is the wrapped byte, not a
    /// 16-bit sum: a left column of 255 merges its right byte at column 0 of
    /// the same line, the same law the flier family and the shrapnel merge
    /// follow (`a_column_at_255_wraps_into_its_own_line` runs the leg at both
    /// edge columns and compares the whole page). It matters in play because a
    /// bomber retires at column 255 and drops its bomb there.
    ///
    /// The return value is the leg's contact question — `$6AA7 cmp $6BCE,X` on
    /// the **stored** byte, whole and unmasked — folded over all eight bytes.
    /// Whether that becomes `$81` is the caller's decision, because the leg gates
    /// it on the `$7F` latch (`$6AD4 lda $7F / beq $6B1C`) and the erase pass runs
    /// with the latch clear: [`crate::updates::bomb_sprite_passes`] is the caller
    /// that knows which of the two passes counts, so this function deliberately
    /// takes no `arm` parameter rather than guessing one.
    ///
    /// Contact does **not** end the pass. `$6AC9`/`$6ACF` are entered by `jsr`,
    /// and their shared tail ends in `rts` at `$6B1C`, which pops the `jsr`'s own
    /// frame — so the leg resumes at `$6AAF`/`$6ABF` and merges the rest of the
    /// sprite (and the shell-kill path reaches the same `rts` through `$6B0C jmp
    /// $6B18`). That is why this is [`Screen::xor_draw`] per row rather than an
    /// early exit on the first unequal byte.
    ///
    /// # Panics
    ///
    /// Panics when the sprite's last row leaves the line table
    /// (`row + 3 >= HIRES_ROWS`), and — through [`Screen::xor_draw`] — when a
    /// merged byte falls outside the page. The machine guards neither: `$6A90`
    /// indexes the row tables with `$77` as a byte register, which is exactly how
    /// P74a's row-160/163/187 draws were able to write real page bytes; the
    /// domain stops at the table instead of reading past it. A left column of 40
    /// is **not** a panic: the right byte then lands at `line + 41`, inside the
    /// page but past the 40 visible columns, so it merges like any other byte.
    pub fn bomb_pass(&mut self, row: u8, col: u8, sprite: &[u8; 8]) -> bool {
        !self.bomb_pass_contacts(row, col, sprite).is_empty()
    }

    /// The same pass, but keeping **which** byte contacted instead of only
    /// whether one did.
    ///
    /// That distinction is what the kill scan needs: `$6AC9`/`$6ACF` hand the
    /// contacted sprite byte to `$6AD2 sta $7C`, `sty $7B` keeps the page byte
    /// offset, and `$6AD4` only then looks at the `$7F` latch — so the leg's
    /// scan argument is per byte, while `$81` is a fold over the whole pass.
    /// [`Screen::bomb_pass`] is that fold; this is the source it folds.
    ///
    /// The log is in machine order (row 0 left, row 0 right, row 1 left, …) and
    /// carries the values the scan compares against: `$77` **after** `$6A9C`'s
    /// `inc` and `Y` after `$6AAF`'s `iny`, i.e. the row below the one just
    /// merged and the column the byte actually landed in.
    ///
    /// # Panics
    ///
    /// Exactly as [`Screen::bomb_pass`], which is a wrapper over this function.
    pub fn bomb_pass_contacts(&mut self, row: u8, col: u8, sprite: &[u8; 8]) -> SpriteContacts {
        assert!(
            usize::from(row) + 3 < HIRES_ROWS,
            "a sprite whose top row is {row} runs off the {HIRES_ROWS}-row line table"
        );
        let mut log = SpriteContacts::default();
        for (row_off, pair) in sprite.as_chunks::<2>().0.iter().enumerate() {
            let offset = u8::try_from(row_off).expect("four rows per frame");
            for (side, &byte) in pair.iter().enumerate() {
                let side = u8::try_from(side).expect("two bytes per row");
                if let Some(contact) = self.bomb_pass_byte(row, col, offset, side, byte) {
                    log.push(contact);
                }
            }
        }
        log
    }

    /// 【P199e】**One byte** of the pass: merge `(row + row_off, col + side)` and answer
    /// for that byte alone, leaving the rest of the sprite untouched.
    ///
    /// This is the granularity `$6A90` actually runs at. `$6AA5 sta ($7D),Y` lands a
    /// byte and `$6AA7 cmp` / `$6AAA beq` / `$6AAC jsr $6AC9` answer for **that same
    /// byte** inside the same iteration, so a contact does not wait for the sprite:
    /// the scan, the kill, `jsr $6B1D` and the score's 42 digit stores all land before
    /// `$6AAF iny` moves to the next byte. 【P74d-2】pinned the pass's eight bytes and
    /// 【P199c】pinned the burst's RNG placement; this is where the two meet, and the
    /// frame's gross store stream is the axis that shows it — 【P199e】's
    /// `a_killed_bombs_burst_is_dated_before_the_score_it_precedes` found the
    /// whole-sprite form placing the kill after all eight stores where the board had
    /// taken one.
    ///
    /// The values carried out are the ones the scan compares against — `$77` **after**
    /// `$6A9C`'s `inc` and `Y` after `$6AAF`'s `iny` — and `lit_before` / `owner_before`
    /// are read **before** this merge, so a page the kill has already repainted changes
    /// what a later byte of the same sprite reports. That is the point of the per-byte
    /// form: [`Screen::record_bomb_contacts`]' ledger and the scan's argument see the
    /// page as the merge loop sees it.
    ///
    /// # Panics
    ///
    /// As [`Screen::bomb_pass_contacts`], which is now a wrapper over this: a byte
    /// register walking off the line table, or a merged byte outside the page.
    pub fn bomb_pass_byte(
        &mut self,
        row: u8,
        col: u8,
        row_off: u8,
        side: u8,
        byte: u8,
    ) -> Option<SpriteContact> {
        assert!(
            row_off < 4 && side < 2,
            "a bomb sprite is four rows of two bytes, not row_off {row_off} side {side}"
        );
        assert!(
            usize::from(row) + 3 < HIRES_ROWS,
            "a sprite whose top row is {row} runs off the {HIRES_ROWS}-row line table"
        );
        let line = hires_line(row + row_off);
        // $6A9C inc $77 runs before the merge, so the leg's own row reading
        // is one past the row being written, and $6AEA cpy $77 confirms it.
        let row_after = row.wrapping_add(row_off).wrapping_add(1);
        // `Y` is a byte register and `$6AAF iny` steps it, so the right
        // byte of a column-255 sprite lands at column 0 of the same
        // line. P94a pinned this against the leg itself.
        let addr = line.wrapping_add(u16::from(col.wrapping_add(side)));
        // Read before the merge: [`Screen::byte_at`] checks the same range
        // [`Screen::xor_draw`] does, so this moves no panic - only its line.
        let lit_before = self.byte_at(addr);
        let owner_before = self.last_writer[usize::from(addr - HIRES_PAGE_BASE)];
        self.xor_draw(addr, &[byte]).then(|| SpriteContact {
            row_after,
            column: col.wrapping_add(side),
            sprite_byte: byte,
            lit_before,
            owner_before,
        })
    }

    /// `$5420-$545F`: one shrapnel fragment leg — the drawer's merge, used by
    /// both of `UpdateShrapnel`'s passes (`$5310` erases through the `old_*`
    /// mirrors, `$5370` draws the live record) with **no difference in kind**:
    /// an erase is the same XOR of the same masked bitmap, which is exactly as
    /// parity-bound as [`Self::score_pass`].
    ///
    /// The frame is five rows of two bytes, row-major like [`Self::bomb_pass`]
    /// but with the masks in front of the merge: `$5426 adc $8f` folds the
    /// left column's parity into the color-set index, the left byte merges
    /// `bits[row * 2] & SHRAPNEL_COLOR_MASKS[(column & 1) + set]` and the
    /// right byte `bits[row * 2 + 1] & ...[+1]` — the `$5646/$5647` pair.
    /// Unmasked bitmap bytes never reach the page, and unlike the bomb leg the
    /// merge stores with **no contact question at all** (`$544d eor` /
    /// `$544f sta`, no compare on any path).
    ///
    /// The return value is attribution, not a machine flag: whether the leg
    /// changed any page byte, which for an XOR merge is exactly "some masked
    /// byte was non-zero". P77e's mid-frame probe needs that per-slot answer;
    /// a leg over set 0 (all zeros) or a fully masked-away image returns
    /// `false` and leaves the page alone.
    ///
    /// # Panics
    ///
    /// Panics only when `color_set` puts the mask index past
    /// [`crate::rules::SHRAPNEL_COLOR_MASKS`] — the spawner's `COLOR_SETS` keep
    /// real records inside it. Rows are **not** a panic: `$5439`/`$543E` index
    /// the row tables with the `$84` byte register and never check it, so a frame
    /// at the bottom edge walks off the table through [`line_address_raw`] and the
    /// rows whose address leaves the page merge nowhere this page can see. That
    /// is the natural-play case the `$53E0` bottom retirement (`y >= $BE` with a
    /// five-row frame) actually produces; P77g found it by hanging the legs in a
    /// frame and letting eight natural seeds run. A left column of 39 is
    /// **not** a panic either: the right byte lands at `line + 40`, inside the
    /// page like any other byte (same law as [`Self::bomb_pass`]). Neither is a
    /// left column of 255, which a burst spawned at a retiring flier's own
    /// column really produces: the column byte steps 255→0, so the right byte
    /// lands at **column 0 of the same line** and the whole leg stays on-page
    /// (P93b, `a_leg_at_column_255_wraps_into_its_own_line`).
    pub fn shrapnel_pass(&mut self, row: u8, col: u8, bits: &[u8; 10], color_set: u8) -> bool {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::Shrapnel;
        let base = usize::from(col & 1) + usize::from(color_set);
        assert!(
            base + 1 < crate::rules::SHRAPNEL_COLOR_MASKS.len(),
            "color set {color_set} on column {col} indexes past the $5646 mask table"
        );
        let masks = [
            crate::rules::SHRAPNEL_COLOR_MASKS[base],
            crate::rules::SHRAPNEL_COLOR_MASKS[base + 1],
        ];
        let mut touched = false;
        for (row_off, pair) in bits.as_chunks::<2>().0.iter().enumerate() {
            let offset = u8::try_from(row_off).expect("five rows per frame");
            // `$5443 INC $84` bumps a byte, so the fifth row of a frame at the
            // very bottom wraps exactly the way the machine's does.
            let line = line_address_raw(row.wrapping_add(offset));
            for (side, &byte) in pair.iter().enumerate() {
                let side = u8::try_from(side).expect("two bytes per row");
                let masked = byte & masks[usize::from(side)];
                // The column is a byte register that `iny`/`inc` steps, so the
                // right byte of a leg started at 255 lands at **column 0 of the
                // same line** — the address is recomputed from the wrapped byte,
                // not stepped 16-bit. Pinned by the routine-level witness
                // `a_leg_at_column_255_wraps_into_its_own_line` (P93b), the same
                // law the flier family's [`Self::flier_swing_pass`] proved at
                // P77. Only a leg whose **row** leaves the table merges nowhere
                // this page can see; a leg whose column wrapped always lands
                // inside its own line.
                let addr = line.wrapping_add(u16::from(col.wrapping_add(side)));
                if !is_hires_address(addr) {
                    // Past the table the merge still happens — into RAM that is
                    // not this page. `Screen` carries the page, so the page's
                    // bytes and the attribution both stop here; see the module
                    // note on `line_address_raw`.
                    continue;
                }
                touched |= masked != 0;
                self.xor_draw(addr, &[masked]);
            }
        }
        touched
    }

    /// `$5460-$548x`: the shrapnel fragment\'s collision gate — the same
    /// 5 rows x 2 columns frame as [`Screen::shrapnel_pass`], asked as a
    /// question instead of a merge:
    /// `any(bits[k] & $7F & page[row + k / 2][col + k % 2])`.
    ///
    /// Two differences from the merge matter, and both are the machine\'s:
    ///
    /// - the mask is **`$7F`**, not the `$5646` colour masks and not "no mask".
    ///   The gate leg drops the colour bit before the AND, so a fragment whose
    ///   merge would be masked away entirely can still open the gate, and a
    ///   page byte lit only in bit 7 does not open it. That is the same split
    ///   the module doc records for the bomb family\'s two contact tests;
    ///   [`Screen::strip_hits`] is the linear-strip form of this question, and
    ///   this is the form whose addresses step a **row** every two bytes.
    /// - `bits` is the **unmasked** `$76` window — what `$5402` copied — because
    ///   the colour masks are applied inside `$5420`, after the gate has already
    ///   answered.
    ///
    /// The gate is read-only: it answers and changes nothing, which is why the
    /// frame can ask it while holding the page mutably for the legs.
    ///
    /// # Panics
    ///
    /// Rows are not a panic, exactly as in [`Screen::shrapnel_pass`]: a row past
    /// the line table reads a [`line_address_raw`] address, and the ones that
    /// leave the page answer "dark" because `Screen` carries no other RAM (an
    /// open item, pinned by behaviour in the eight-seed page sweep). Column 39 is
    /// not a panic — the right byte reads `line + 40`, inside the page.
    pub fn shrapnel_gate(&mut self, row: u8, col: u8, bits: &[u8; 10]) -> bool {
        let opened = self.peek_shrapnel_gate(row, col, bits);
        self.record_gate_probe(row, col, opened);
        opened
    }

    /// The test itself, with no recorder in the way.
    #[must_use]
    fn peek_shrapnel_gate(&self, row: u8, col: u8, bits: &[u8; 10]) -> bool {
        for (row_off, pair) in bits.as_chunks::<2>().0.iter().enumerate() {
            let offset = u8::try_from(row_off).expect("five rows per frame");
            let line = line_address_raw(row.wrapping_add(offset));
            for (side, &byte) in pair.iter().enumerate() {
                let side = u8::try_from(side).expect("two bytes per row");
                // Same byte-wrapped column as the merge it mirrors: the gate
                // asks the question about the **bytes the merge would touch**,
                // including a wrapped leg whose right byte sits at column 0.
                // The merge side of this law is machine-proven (P93b); a probe
                // that opens the gate **through a wrapped byte specifically**
                // was not reachable in that batch (see HANDOFF open item).
                let addr = line.wrapping_add(u16::from(col.wrapping_add(side)));
                if !is_hires_address(addr) {
                    // The gate reads RAM off the page for those rows, and
                    // `Screen` does not carry it. Answering "dark" is the
                    // modelling choice, and it is pinned by behaviour rather than
                    // assumed: `page_carrying_frame_closes_the_bomb_contact_family`
                    // walks eight natural seeds where this happens and no gate
                    // answer diverges. Recorded as an open item in the HANDOFF.
                    continue;
                }
                if self.byte_at(addr) & 0x7f & byte != 0 {
                    return true;
                }
            }
        }
        false
    }

    /// `$4BCB`/`$4BE0`: paint one falling paratrooper, choosing the leg from the
    /// status byte's **bit 7** exactly as `$4B86` (erase) and `$4BA3` (draw) do.
    ///
    /// A zero status renders nothing: both call sites branch around the sprite JSR
    /// and buy the 168-cycle `delay_168` busy-wait instead (`$4B84`/`$4B94`,
    /// `$4B9F`/`$4BB1`). That asymmetry is the whole erase story — a record that
    /// died last frame still erases, because the erase leg reads `old_status`,
    /// while its draw is skipped.
    ///
    /// Both legs are pure XOR of the literal bytes, so **the pass is its own
    /// inverse** and erase and draw are the same call; the pair only cancels when
    /// the record changed neither leg, nor column, nor row band in between. A para
    /// whose countdown (`$4AF9 DEC $436D,X`) walks `$82` down through `$80` to
    /// `$7F` crosses bit 7 back to the chute leg, so that frame erases six body
    /// rows and draws ten: two canopy rows light without any canopy-only store
    /// ever running, and a whole-page diff shows the band growing from six bytes
    /// to ten on exactly that frame.
    ///
    /// What the two legs do **not** share is a side effect: the draw leg runs
    /// `$4C8E`, which asks `jsr $4CE6` (`check_fall_hit`) before a store whose
    /// target byte is lit, and the erase leg (`$4C4A`) never asks. The question
    /// is answered here, by the page: [`Screen::para_sprite_pass_probed`]
    /// performs the same merge and reports the four tail gates, and
    /// [`crate::updates::update_paras_with_page`] runs its state scan only when
    /// one of them was open.
    ///
    /// The return value is attribution, not a machine flag: whether the merge
    /// reached this page at all. A sprite parked entirely below the page answers
    /// `false` and leaves the bytes alone.
    ///
    /// # Panics
    ///
    /// Rows are not a panic: `$4BCF`/`$4BD4` index the line tables with the X byte
    /// and never range-check it, so a para near the bottom walks off the table
    /// through [`line_address_raw`] and the rows whose address leaves the page
    /// merge into RAM this [`Screen`] does not carry — the same law
    /// [`Screen::shrapnel_pass`] documents. A column past 39 is not a panic
    /// either: `($76),Y` with Y the record's column byte simply lands in the next
    /// line's bytes, as in [`Screen::bomb_pass`].
    pub fn para_sprite_pass(&mut self, status: u8, row: u8, column: u8) -> bool {
        self.para_merge(status, row, column, false).reached_page
    }

    /// The same merge as [`Screen::para_sprite_pass`], reporting the four
    /// `$4C8E` gate readings a **draw** pass would take.
    ///
    /// The merge itself is identical for both legs — `$7E` only decides whether
    /// the block asks its collision question, and `LDA ($76),Y` runs either way
    /// — so this is a faithful reading for an erase pass too; what an erase pass
    /// would not do is act on it. Callers that want the pixel answer only use
    /// [`Screen::para_sprite_pass`].
    ///
    /// Each gate reads the page **before its own store**, which is what makes
    /// the reading useful: a para whose erase leg overlapped its own draw band
    /// (a one-row descent erases nine of the ten rows it is about to redraw)
    /// sees the bytes its own erase just cleared, and the gate closes on them.
    ///
    /// # Panics
    ///
    /// As [`Screen::para_sprite_pass`] — rows and columns are machine law, not
    /// panics.
    ///
    /// Arming [`Screen::arm_para_gate_probe`] turns this entry into the recorder of
    /// the machine's `$4C8E` stream: the four readings below are folded into
    /// [`Screen::para_gate_probe`] as they are taken. That is the right entry for
    /// the **draw** leg only — the machine reads `($76),Y` in both legs but only
    /// the `$4C8E` block branches on it, so [`Screen::para_sprite_pass`] (the entry
    /// a frame uses for the `$4B7A` erase) folds nothing.
    pub fn para_sprite_pass_probed(&mut self, status: u8, row: u8, column: u8) -> ParaDrawProbe {
        self.para_merge(status, row, column, true)
    }

    /// The merge both entries share. `asks` says whether the four tail readings go
    /// into [`Screen::para_gate_probe`]; it changes no byte.
    fn para_merge(&mut self, status: u8, row: u8, column: u8, asks: bool) -> ParaDrawProbe {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::Para;
        let mut probe = ParaDrawProbe::default();
        if status == 0 {
            return probe;
        }
        let (masks, row_offset) = if status & 0x80 != 0 {
            (PARA_BODY_MASKS.as_slice(), PARA_BODY_ROW_OFFSET)
        } else {
            (PARA_CHUTE_MASKS.as_slice(), 0)
        };
        let tail = masks.len() - PARA_PROBE_STORES;
        for (index, &mask) in masks.iter().enumerate() {
            let gated = index >= tail;
            let row_index = u8::try_from(index).expect("a para sprite is at most ten rows");
            // `$4BCB`'s four INX then one INX per store: X is a byte register, so
            // the walk past row 255 wraps exactly like the machine's.
            let addr = line_address_raw(row.wrapping_add(row_offset).wrapping_add(row_index))
                .wrapping_add(u16::from(column));
            if !is_hires_address(addr) {
                if gated {
                    probe.gate_off_page = true;
                    if asks {
                        self.record_para_gate_probe(addr, false, false);
                    }
                }
                continue;
            }
            probe.reached_page = true;
            let lit = self.byte_at(addr) != 0;
            if gated {
                probe.gates[index - tail] = lit;
                if asks {
                    // Folded before the store below: this is the byte the machine's
                    // `BEQ` saw, on the page as it stands at this instant.
                    self.record_para_gate_probe(addr, lit, true);
                }
            }
            self.xor_draw(addr, &[mask]);
        }
        probe
    }

    /// `$5C12-$5C9B`: one scoreboard pass — four BCD digits XORed into rows
    /// 180-186, high nibble first, leading zeros suppressed.
    ///
    /// `increase_score` (`$5BB8`) and `reduce_score` (`$5BE6`) each call this
    /// **twice per change** — once on the old value to take it off the page, once
    /// on the new one to put it up — and it keeps no state between calls (`$5BE2`
    /// is zeroed at entry), so an "erase" is nothing but a second XOR of the same
    /// digits. That makes the pass exactly as parity-bound as [`Screen::xor_draw`]:
    /// run it on a page that does not currently hold the digits and it **lights**
    /// them, which is what the machine does too when the scoreboard has not been
    /// drawn yet — see `screen::tests::score_pass_erases_only_what_is_there` and the
    /// same trap recorded for the bomb passes in `domain_bomb_frame_tests`.
    ///
    /// # Panics
    ///
    /// Panics on a non-decimal nibble. `Bcd16` keeps invalid bytes on purpose (a
    /// corrupt snapshot stays observable), but here the machine would compute
    /// `X = nibble * 8` past the 79-byte [`SCORE_GLYPHS`] and XOR `init_game`'s
    /// opcodes into the scoreboard; the domain refuses rather than reproduces that.
    pub fn score_pass(&mut self, score: Bcd16) {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::Score;
        // The machine shifts the `$5BE1:$5BE0` pair left through the carry, so the
        // first nibble out is `$42EC`'s high one: most significant digit, leftmost
        // column (`$5C27-$5C42`, then `$5C43-$5C45` for the ×8).
        let digits = [
            score.hi >> 4,
            score.hi & 0x0f,
            score.lo >> 4,
            score.lo & 0x0f,
        ];
        let mut significant = false; // $5BE2
        for (index, &digit) in digits.iter().enumerate() {
            let is_units = index + 1 == SCORE_DIGITS;
            // $5C47 BNE / $5C49 CPY #$14 / $5C4D LDA $5BE2: a leading zero is
            // skipped, but the units column is drawn whatever it holds, so a score
            // of all zeros still shows one digit.
            if digit == 0 && !significant && !is_units {
                continue;
            }
            // $5C52 lda #$01 / sta $5BE2 — reached on a non-zero digit (and
            // re-reached, harmlessly, once it is already set).
            significant |= digit != 0;
            assert!(
                digit <= 9,
                "score nibble {digit:02X} is not decimal: the machine would read \
                 ${:04X}, past the {}-byte glyph table at $5C9D",
                SCORE_GLYPH_ROM_BASE + u16::from(digit) * 8,
                SCORE_GLYPHS.len(),
            );
            let column = u16::from(SCORE_FIRST_COLUMN + index as u8);
            for row in 0..SCORE_GLYPH_ROWS {
                // The seven bases are rows 180..186 of the same pinned line table
                // the probes and the bomb passes use — see SCORE_ROW_BASES.
                let line = hires_line(SCORE_FIRST_ROW + row as u8);
                debug_assert_eq!(line, SCORE_ROW_BASES[row]);
                let glyph = SCORE_GLYPHS[usize::from(digit) * 8 + row];
                // The drawer's store is a plain eor/sta pair with no `cmp` after it:
                // the scoreboard raises no `$81`, so this call's answer is dropped
                // on purpose rather than folded into a contact the machine never
                // makes.
                let _ = self.xor_draw(line + column, &[glyph]);
            }
        }
    }

    /// The sprite window `redraw_gun` reads for `angle`: `GUN_ROW_OFF[angle] / 2`.
    ///
    /// # Panics
    ///
    /// On an angle at or past [`GUN_ANGLES`]. The turret step keeps the angle inside
    /// the table by construction; an angle from a corrupt snapshot is refused rather
    /// than reproducing the machine's read past `$46D4`.
    pub fn gun_sprite_index(angle: u8) -> usize {
        assert!(
            usize::from(angle) < GUN_ANGLES,
            "gun angle {angle} is past the {}-entry row-offset table at $469D",
            GUN_ANGLES,
        );
        usize::from(GUN_ROW_OFF[usize::from(angle)] / 2)
    }

    /// `$4624-$469C` with the page in the caller's hands: **one** store per byte
    /// that erases the old angle's barrel and draws the new one at the same time.
    ///
    /// The loop is `lda (old),y / eor (new),y / eor (page),y / sta (page),y` — one
    /// store per byte, so the page never holds an intermediate "gun already gone"
    /// state that anything could probe.
    ///
    /// Worth stating plainly because it bounds what that buys: the merge is an XOR,
    /// so erasing the old sprite and drawing the new one as two passes would land on
    /// **the same final bytes** — `page ^ old ^ new` either way. What the machine's
    /// single store pins down is the part a two-pass model usually gets wrong: the
    /// erase is an XOR of the old sprite, not a clearing of the window, so a page lit
    /// under the gun keeps those bits (the counter-model in
    /// `domain_gun_swing_tests` makes the zeroing model disprove itself), and a byte
    /// the two sprites agree on is still stored, leaving it exactly as it was. The
    /// domain keeps the machine's shape rather than the arithmetic shortcut.
    ///
    /// Two consequences worth stating because they read like bugs otherwise:
    ///
    /// - **angle 0 draws nothing.** Its table entry is [`GUN_ERASE_IMAGE`], so a
    ///   swing *into* angle 0 is a pure erase and a swing *out of* angle 0 is a pure
    ///   draw; the vertical pose's picture is whatever the base and the other drawers
    ///   leave there.
    /// - **the routine raises no `$81`.** Nothing compares the stored byte (unlike
    ///   the bomb drawer's `cmp $6BCE,X`), so the merge answers this call drops are
    ///   not contacts; the return value only says whether the machine stored at all.
    ///
    /// `old == new` is the routine's own `beq` at `$462A`: no read, no store, no
    /// latch write, and the answer is `false`.
    ///
    /// # Panics
    ///
    /// Through [`Screen::gun_sprite_index`] on an angle past [`GUN_ANGLES`].
    pub fn gun_swing_pass(&mut self, old_angle: u8, new_angle: u8) -> bool {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::GunSwing;
        if old_angle == new_angle {
            return false;
        }
        let old = &GUN_SPRITES[Self::gun_sprite_index(old_angle)];
        let new = &GUN_SPRITES[Self::gun_sprite_index(new_angle)];
        for row in 0..GUN_ROWS {
            let mut band = [0u8; 4];
            for (column, slot) in band.iter_mut().enumerate() {
                let index = row * 4 + column;
                *slot = old[index] ^ new[index];
            }
            // The machine stores all four bytes of a row through the same
            // `$76:$77` pair, so the row's four bytes are one contiguous run at
            // columns $11..$14 — and the pair raises no contact flag.
            let _ = self.xor_draw(
                hires_line(GUN_FIRST_ROW + row as u8) + u16::from(GUN_FIRST_COLUMN),
                &band,
            );
        }
        true
    }

    /// `draw_gun_base` (`$6C31-$6C5A`): XOR the six-row, three-column pedestal
    /// window with [`GUN_BASE_MASKS`].
    ///
    /// Returns how many bytes the machine stored. That is always
    /// [`GUN_BASE_ROWS`] × 3 = 18: the routine is unconditional **inside
    /// itself**, and the gate lives in its caller — see
    /// [`crate::gun_timer_step`], which runs it on the explode edge only while
    /// the `$6C5B` once flag is still zero.
    ///
    /// The pass is **its own inverse**, and the machine relies on that in a way
    /// that is easy to miss: the init/restart path draws the pedestal
    /// **ungated** at `$5DDB` while it clears the once flag at `$5D5A`. So a
    /// fresh game shows the pedestal with the flag still zero, and the first
    /// gun explosion draws it a *second* time — which, being XOR, erases it.
    /// A domain that models only "draw the pedestal" rather than "toggle it"
    /// gets the second half of every game wrong.
    pub fn gun_base_pass(&mut self) -> usize {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::GunBase;
        let mut written = 0;
        // 【P168a】`$6C33 ldx #$AE` … `$6C54 dex` / `$6C56 cpx #$A9` / `$6C58 bcs`: the
        // routine walks the six rows **downward**, so its first store is the row
        // `$AE` line and its last is the row `$A9` line. Walking upward instead
        // paints the identical page — the merge is XOR over 18 distinct addresses
        // — which is exactly why no boundary reading ever noticed; the in-frame
        // page-change stream (【P167a】) is the instrument that can see it.
        for row in (GUN_BASE_FIRST_ROW..=GUN_BASE_WALK_START_ROW).rev() {
            for (column, &mask) in GUN_BASE_MASKS.iter().enumerate() {
                // One byte per store: the routine reloads `lda #imm` between
                // the three stores, so there is no contiguous run to merge
                // (unlike a barrel row). `iny`/`iny` between the three stores
                // and `dey`/`dey` at the tail put all three columns on one line.
                let addr = hires_line(row) + u16::from(GUN_BASE_FIRST_COLUMN + column as u8);
                let _ = self.xor_draw(addr, &[mask]);
                written += 1;
            }
        }
        written
    }

    /// `init_game`'s ground strip (`$5D95-$5DB4`): plain stores over rows
    /// [`INIT_GROUND_ROWS`], columns `1..=`[`INIT_GROUND_LAST_COLUMN`], colour
    /// alternating on column parity (the inner loop's first store is the one at
    /// the **higher** column, so an even column gets [`INIT_GROUND_COLOR_EVEN`]).
    ///
    /// Returns the store count, which the machine always spends in full:
    /// 2 rows x 36 columns = 72.
    pub fn init_ground_pass(&mut self) -> usize {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::GroundInit;
        let mut written = 0;
        for &row in &INIT_GROUND_ROWS {
            let line = hires_line(row);
            for column in 1..=INIT_GROUND_LAST_COLUMN {
                let byte = if column % 2 == 0 {
                    INIT_GROUND_COLOR_EVEN
                } else {
                    INIT_GROUND_COLOR_ODD
                };
                self.store_byte(line + u16::from(column), byte);
                written += 1;
            }
        }
        written
    }

    /// `init_game`'s turret block (`$5DB6-$5DD9`): the fifteen rows between the
    /// pedestal and the ground strip, [`INIT_BOX_BYTES`] stored plain at columns
    /// `$10..$15`.
    ///
    /// Returns the store count, always 15 rows x 6 bytes = 90.
    pub fn init_box_pass(&mut self) -> usize {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::BoxInit;
        let mut written = 0;
        for row in INIT_BOX_FIRST_ROW..=INIT_BOX_LAST_ROW {
            let line = hires_line(row);
            for (offset, &byte) in INIT_BOX_BYTES.iter().enumerate() {
                self.store_byte(line + 0x10 + offset as u16, byte);
                written += 1;
            }
        }
        written
    }

    /// The whole `init_game` page tail (`$5D8B-$5DE6`) in the machine's order:
    /// clear 8 KiB, the two ground rows, the fifteen turret rows, the **ungated**
    /// [`Screen::gun_base_pass`], then the DrawScore tail.
    ///
    /// With this the domain owns the entire fresh-game page: nothing lights a
    /// byte on a new game that this pass does not account for, and P77h's
    /// "the pedestal is lit but the flag is zero" quirk stops being a reading of
    /// the listing and becomes something the domain produced. The order is the
    /// rule, not a detail: the clear comes first (so the two store passes below
    /// it are the only thing that survives), and the score comes last, which is
    /// what puts the digit's XOR on top of [`INIT_BOX_BYTES`]'s `$7F` instead of
    /// on top of a dark page.
    pub fn init_page_pass(&mut self, score: Bcd16) -> usize {
        self.clear();
        let mut written = HIRES_PAGE_SIZE;
        written += self.init_ground_pass();
        written += self.init_box_pass();
        written += self.gun_base_pass();
        self.score_pass(score);
        written
    }

    /// One plain `sta` into the page. The init passes use this because the
    /// machine's stores there are `sta`, not the `eor`/`sta` pair
    /// [`Screen::xor_draw`] models; keeping the two primitives apart is what
    /// stops a "repaint" pass from being mistaken for a self-inverse sprite.
    ///
    /// # Panics
    ///
    /// On an address outside the page, like every other writer here.
    pub(crate) fn store_byte(&mut self, addr: u16, byte: u8) {
        assert!(
            is_hires_address(addr),
            "plain store at ${addr:04X} is outside the HIRES page"
        );
        let offset = usize::from(addr - HIRES_PAGE_BASE);
        self.note_byte_stored(offset);
        self.record_page_change(addr, self.page[offset], byte);
        self.page[offset] = byte;
        self.last_writer[offset] = self.painter;
    }

    /// `$6368-$6417`: the flier's two sprite legs, in the machine's order —
    /// erase the old pose, then draw the new one — both over the same
    /// [`FLIER_ART_ROWS`] x 4 block.
    ///
    /// Both legs are plain `eor`/`sta` with **no colour mask and no `$7f`
    /// clearing** (`$63B8`/`$63BA` and `$63E9`/`$63EB`), so unlike
    /// [`Screen::shrapnel_pass`] the art reaches the page exactly as stored and
    /// the merge is its own inverse. The legs are unrolled four columns deep and
    /// each of the eight stores carries its own `cpy #$26` guard, which is what
    /// [`FLIER_PAGE_COLUMN_LIMIT`] is for.
    ///
    /// ★The two legs are **interleaved per row**, not run as two whole passes: the routine is
    /// unrolled once per row and each block holds that row's erase stores followed by that row's
    /// draw stores ([`Self::flier_swing_pass`]'s body says how that was measured). Anything that
    /// reads the page *between* rows — nothing in this routine does, but a front end painting the
    /// frame does — sees a different picture from two whole passes.
    ///
    /// `Option` is the machine's two gates, and they are **independent**: `$63AC
    /// lda $79 / beq $63DD` closes only the erase leg and `$63DD lda $7A / beq
    /// $640E` closes only the draw leg. So a retiring record (`status == 0`,
    /// `old_status != 0`) erases without drawing, and a record the spawner just
    /// filled draws without erasing — the two cases the shell and the shrapnel
    /// parity tests do *not* distinguish, which is why this takes two poses
    /// rather than one resolved sprite.
    ///
    /// Rows past [`HIRES_ROWS`] are not a panic, exactly as in
    /// [`Screen::shrapnel_pass`]: `$6390`/`$6397` index the row tables with the
    /// `$7E` byte and never range-check, so the leg walks off the table through
    /// [`line_address_raw`]; a row whose address leaves the page merges into RAM
    /// this page does not carry, and is skipped. Column arithmetic also wraps as
    /// a byte register does — a leg starting at column 254 lands its last two
    /// bytes at columns 0 and 1 of the same line, because `iny` rolls 255 to 0
    /// and only *then* meets the `cpy #$26` guard.
    ///
    /// The return value is attribution, not a machine flag: how many page bytes
    /// the two legs **stored to** — every store that passed the column guard and
    /// landed on the page, including one whose art byte is zero, because the
    /// 6502 runs `eor`/`sta` on those too. A leg fully guarded away, and a closed
    /// gate, answer 0. It is deliberately *not* "how many bytes changed": the two
    /// legs overlap whenever a flier moves less than four columns, and on a parity
    /// surface an overlap cancels, so a leg can store 80 bytes and leave the page
    /// exactly as it was. [`Screen::flier_swing_pass`]'s caller needs the store
    /// count to know the drawer ran; whether the page moved is readable from the
    /// page itself.
    pub fn flier_swing_pass(
        &mut self,
        erase: Option<FlierPose<'_>>,
        draw: Option<FlierPose<'_>>,
    ) -> usize {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::Flier;
        let mut stores = 0usize;
        // 【P167a】The unrolling is per **row**, and each unrolled block carries *both passes*'
        // stores for that row. The board's own in-frame page stream says so: a real frame runs
        // `$63BA`/`$63C5`/`$63D0`/`$63DB` (that row's four erase stores) and then, before the next
        // block starts at `$63BA` again, `$63EB`/`$63F6`/`$6401`/`$640C` (that row's four draw
        // stores) — see `sabotage-semantic`'s
        // `domain_paddle_band_tests::p167_probe_compare_the_two_inframe_page_streams`, which is
        // what caught the shape this function used to have (erase every row, then draw every row).
        // That shape left the page and the store count unchanged — XOR merges commute — which is
        // exactly why no boundary witness ever saw it.
        let erase_rows = erase.as_ref().map(|pose| pose.art.as_chunks::<4>().0);
        let draw_rows = draw.as_ref().map(|pose| pose.art.as_chunks::<4>().0);
        let rows = erase_rows
            .map_or(0, |rows| rows.len())
            .max(draw_rows.map_or(0, |rows| rows.len()));
        for row_off in 0..rows {
            for (pose, rows) in erase
                .iter()
                .zip(erase_rows)
                .chain(draw.iter().zip(draw_rows))
            {
                let Some(group) = rows.get(row_off) else {
                    continue;
                };
                let offset = u8::try_from(row_off).expect("ten rows per flier sprite");
                // `$639C inc $7E` / `$63AA inc $7F` step a byte register, so a
                // block started near the bottom wraps exactly like the machine's.
                let line = line_address_raw(pose.row.wrapping_add(offset));
                for (k, &byte) in group.iter().enumerate() {
                    let column = pose
                        .column
                        .wrapping_add(u8::try_from(k).expect("four page columns per row"));
                    if column >= FLIER_PAGE_COLUMN_LIMIT {
                        continue;
                    }
                    let addr = line.wrapping_add(u16::from(column));
                    if !is_hires_address(addr) {
                        // Past the line table the store still happens, into RAM
                        // that is not this page; see `line_address_raw`.
                        continue;
                    }
                    self.xor_draw(addr, &[byte]);
                    stores += 1;
                }
            }
        }
        stores
    }

    /// `$5A6B..$5B25`: one walking-trooper pass — six rows by two **adjacent**
    /// page columns of raw XOR, which `check_sabotage` calls twice per frame:
    /// `$59F9` at the coordinates the walker already holds (the erase pass) and
    /// `$5A67` at the ones it just computed (the draw pass).
    ///
    /// The geometry is the walker's own zero page and nothing else: `$5A84 LDX
    /// $5B2B` gives the top row, `$5A87 LDY $5B29` the left page column, and the
    /// six unrolled blocks read their line address from `$4D5E+r`/`$4E1E+r` at
    /// that same index, so the six rows are **consecutive**. Each block merges
    /// `($76),Y ^ $5B58+2r` then `($76),Y+1 ^ $5B58+2r+1` — see
    /// [`WALK_ART`] for where the twelve bytes come from.
    ///
    /// Three things this pass deliberately does **not** do, because the routine
    /// does not do them:
    ///
    /// - no mask and no colour bit: a bare `eor`/`sta` pair per byte, so bit 7
    ///   flips like any other bit, and a pass over a byte whose art byte is zero
    ///   is a read-modify-write that changes nothing (still counted);
    /// - no column guard: unlike the flier drawer's `cpy #$26`, nothing protects
    ///   the right edge, so a block started at column 39 stores into byte 40 of
    ///   the line, exactly as [`Screen::bomb_pass`] lets a column of 40 through;
    /// - no contact question: no path in `$5A6B..$5B25` compares a stored byte,
    ///   so there is nothing like the bomb leg's `$6AA7 cmp` to report — the
    ///   trooper's collision rules live in `check_sabotage`, not here.
    ///
    /// The return value is attribution, not a machine flag: how many of the
    /// twelve stores landed on this page (12 whenever the band is on it).
    ///
    /// # Panics
    ///
    /// Panics only if the row index passes what the two line tables can be
    /// indexed with at all (`$5B2B + 5 > 255`). Rows **on** the table's last
    /// entries and rows past it are not panics: the six unrolled blocks add
    /// `r` to the *address* `$4D5E`/`$4E1E`, so an index past 191 keeps reading
    /// the tables that physically follow them ([`line_address_raw`]) and merges
    /// into a real address that is simply off this page, and such a row is
    /// skipped — the same law [`Screen::shrapnel_pass`] documents.
    pub fn walking_para_pass(&mut self, row: u8, column: u8, art: &[u8; WALK_ART_BYTES]) -> usize {
        // 【P116a】This leg owns every byte it merges until the next declaration.
        self.painter = PageWriter::WalkingPara;
        let mut stores = 0usize;
        for (row_off, pair) in art.as_chunks::<2>().0.iter().enumerate() {
            let offset = u8::try_from(row_off).expect("a walking trooper is six rows tall");
            // `$4D5E,X` .. `$4D63,X`: a 16-bit address add, not a byte register
            // that wraps at 255.
            let index = u16::from(row) + u16::from(offset);
            let line = line_address_raw(
                u8::try_from(index).expect("$5B2B + 5 walked past what the row tables can index"),
            );
            for (k, &byte) in pair.iter().enumerate() {
                // `LDY $5B29` then `INY`/`DEY`: a byte register, unguarded.
                let col = column.wrapping_add(u8::try_from(k).expect("two page columns per row"));
                let addr = line.wrapping_add(u16::from(col));
                if !is_hires_address(addr) {
                    continue;
                }
                self.xor_draw(addr, &[byte]);
                stores += 1;
            }
        }
        stores
    }

    /// Wipe the page (the game's own `init_game` tail, and the fixture reset).
    ///
    /// 【P193a】The wipe is a **store pass**, not a state reset: `$5D8B` writes `$00`
    /// through all 8 KiB, so when a net window is open this marks every byte it
    /// zeroes — [`Screen::net_page_changed`] keeps its frame-start snapshot and the
    /// marks decide what the frame touched. Without the mark a restart frame's
    /// erase-to-black is invisible to the net count, and the session would report
    /// "bytes the opening picture lit" where the board's two images measure "bytes
    /// that differ" — the 23 bytes the death printout left behind and nothing
    /// repainted would vanish from the account.
    pub fn clear(&mut self) {
        self.page = [0; HIRES_PAGE_SIZE];
        self.last_writer = [PageWriter::Untagged; HIRES_PAGE_SIZE];
        if self.frame_started {
            self.frame_marks.fill(u64::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table's shape, read off itself rather than asserted from a formula:
    /// 192 distinct in-page lines, 40-byte windows that never overlap, and a
    /// countable hole — 512 page bytes no row can ever address.
    #[test]
    fn the_line_table_covers_the_page_without_repeating_a_line() {
        assert_eq!(hires_line(0), HIRES_PAGE_BASE);
        let mut seen: Vec<u16> = (0..HIRES_ROWS as u16)
            .map(|r| hires_line(r as u8))
            .collect();
        assert_eq!(seen.len(), HIRES_ROWS);
        for &line in &seen {
            assert!(
                (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16).contains(&line),
                "line ${line:04X} off the page"
            );
        }
        seen.sort_unstable();
        let distinct = seen.windows(2).filter(|w| w[0] == w[1]).count();
        assert_eq!(distinct, 0, "two rows share a line address");
        // The eight-line bank stride the table opens with: rows 0..8 step $400.
        for row in 1..8u16 {
            assert_eq!(hires_line(row as u8) - hires_line((row - 1) as u8), 0x400);
        }
        // ... and the ninth row does *not*, which is why this is a table at all:
        // $2080 is inside the first bank, not a new one.
        assert_eq!(hires_line(8), 0x2080);

        // Rows 160..191 are ordinary rows, not an overrun: distinct in-page lines
        // with no partner among rows 0..159. P72b's sweep reads 2.3% of natural
        // probe traffic off these rows.
        for row in 160..192u16 {
            let line = hires_line(row as u8);
            assert!(
                (HIRES_PAGE_BASE..0x4000).contains(&line),
                "row {row} off the page"
            );
            assert!(
                !(0..160u16).any(|r| hires_line(r as u8) == line),
                "row {row} aliases an earlier line"
            );
        }

        // What the rows actually cover: the 40 bytes the machine's `$4EDE` column
        // table hands them, which are `line+1..=line+40` — the column table starts
        // at 1, so a row never touches its own base byte.
        let mut addressed = vec![false; HIRES_PAGE_SIZE];
        for row in 0..HIRES_ROWS as u16 {
            let line = hires_line(row as u8);
            for k in 1..=40u16 {
                let at = (line + k - HIRES_PAGE_BASE) as usize;
                assert!(!addressed[at], "row {row} byte {k} addressed twice");
                addressed[at] = true;
            }
        }
        assert_eq!(
            addressed.iter().filter(|&&a| a).count(),
            HIRES_ROWS * 40,
            "192 rows x 40 columns, disjoint"
        );
        assert_eq!(
            HIRES_PAGE_SIZE - HIRES_ROWS * 40,
            512,
            "page bytes no row can address"
        );
    }

    /// The 192 entries are a closed form — just not the one the manuals print. The
    /// textbook generator puts `$28` on `(row >> 3) & 7` and `$1000` on `row >> 6`;
    /// the machine puts `$80` on the first and `$28` on the second. The two laws
    /// agree on exactly rows 0..7, where both upper fields are zero, so the
    /// negative half of this test is the reason the tables stay a copy of RAM:
    /// "simplify" back to the famous formula and 184 rows move.
    #[test]
    fn the_table_is_the_textbook_law_with_two_field_weights_permuted() {
        let game = |row: u16| -> u16 {
            0x2000 + (row & 7) * 0x400 + ((row >> 3) & 7) * 0x80 + (row >> 6) * 0x28
        };
        let textbook = |row: u16| -> u16 {
            0x2000 + (row & 7) * 0x400 + ((row >> 3) & 7) * 0x28 + (row >> 6) * 0x1000
        };
        for row in 0..HIRES_ROWS as u16 {
            assert_eq!(
                hires_line(row as u8),
                game(row),
                "row {row} vs the permuted law"
            );
        }
        let agree: Vec<u16> = (0..HIRES_ROWS as u16)
            .filter(|&r| textbook(r) == hires_line(r as u8))
            .collect();
        assert_eq!(
            agree,
            (0..8u16).collect::<Vec<u16>>(),
            "rows the textbook law gets right"
        );
    }

    #[test]
    #[should_panic(expected = "outside the 0..192 line table")]
    fn a_row_past_the_table_is_a_contract_violation_not_a_line() {
        let _ = hires_line(HIRES_ROWS as u8);
    }

    #[test]
    fn seven_pixels_share_a_byte_and_the_tables_agree_about_which() {
        // The machine's x tables are formulas elsewhere in the domain; the page
        // geometry has to agree with them pixel for pixel at the edges.
        assert_eq!(x_pixel_to_column(0), 1);
        assert_eq!(x_pixel_to_column(6), 1);
        assert_eq!(x_pixel_to_column(7), 2);
        assert_eq!(x_pixel_to_column(279), 40);
        assert_eq!(x_pixel_mask(0), 0x01);
        assert_eq!(x_pixel_mask(6), 0x40);
        assert_eq!(x_pixel_mask(7), 0x01);
        // The last column still lands inside the page.
        let last = Screen::pixel_addr(191, 279);
        assert!(last > hires_line(191));
        assert!(last - hires_line(191) <= 40);
    }

    #[test]
    fn a_probe_reads_the_byte_the_machine_would_read() {
        let mut screen = Screen::new();
        let (row, x) = (9u8, 100u16);
        let addr = Screen::pixel_addr(row, x);
        // Light exactly that pixel through the drawer, not by writing the page.
        assert!(
            !screen.xor_draw(addr, &[x_pixel_mask(x)]),
            "a dark page is no contact"
        );
        assert!(
            screen.probe_pixel(row, x),
            "the draw must be visible to the probe"
        );
        // Its neighbours in the same byte stay dark, and the next byte is dark.
        assert!(!screen.probe_pixel(row, x + 1));
        assert!(!screen.probe_pixel(row, x - 1));
        assert!(!screen.probe_pixel(row, x + 7));
        assert!(!screen.probe_pixel(row + 1, x));
        // And the probe is really reading that address.
        assert_eq!(screen.byte_at(addr), x_pixel_mask(x));
    }

    #[test]
    fn the_xor_merge_is_its_own_inverse() {
        let sprite = [0x3c_u8, 0x42, 0x42, 0x3c];
        let mut screen = Screen::new();
        let addr = Screen::pixel_addr(40, 33);
        assert!(
            !screen.xor_draw(addr, &sprite),
            "drawing onto a dark page touches nothing"
        );
        assert!(
            screen.xor_draw(addr, &sprite),
            "erasing a lit page *is* a contact"
        );
        assert_eq!(
            screen.page(),
            &[0u8; HIRES_PAGE_SIZE],
            "two draws restore the page"
        );
    }

    /// `$6AA7 cmp $6BCE,X` compares the **stored** byte with the sprite byte on
    /// the full byte, while the `$5460` gate masks bit 7 away. One case splits
    /// them: a sprite of `$80` over a page holding `$80` — `cmp` sees `$00 != $80`
    /// (contact), while a `$7F` gate sees nothing lit (no hit).
    #[test]
    fn the_draw_contact_test_counts_bit_seven_and_the_gate_test_does_not() {
        let mut screen = Screen::new();
        let addr = Screen::pixel_addr(60, 70);
        screen.xor_draw(addr, &[0x80]);
        assert!(
            screen.strip_hits(addr, &[0x80], 0xff),
            "an unmasked gate sees bit 7"
        );
        assert!(
            !screen.strip_hits(addr, &[0x80], 0x7f),
            "the $5460 gate masks it away"
        );
        assert!(
            screen.xor_draw(addr, &[0x80]),
            "the drawer's cmp does not mask it"
        );
    }

    #[test]
    fn the_page_adopts_only_a_page() {
        assert!(Screen::from_page(&[0u8; HIRES_PAGE_SIZE]).is_some());
        assert!(Screen::from_page(&[0u8; HIRES_PAGE_SIZE - 1]).is_none());
        let mut screen = Screen::new();
        let addr = Screen::pixel_addr(0, 0);
        screen.xor_draw(addr, &[0x01]);
        let adopted = Screen::from_page(screen.page()).expect("a page adopts itself");
        assert_eq!(adopted, screen);
        assert!(adopted.probe_pixel(0, 0));
    }

    /// [`Screen::as_probe`] is the one place the two argument orders meet:
    /// [`Screen::probe_pixel`] is `(row, x)` because the address is built from
    /// the row, while the shell entries hand their closure `(x_hi, y_hi)` because
    /// `$5F68 ldx $7D` resolves the column and mask from x. A single lit pixel
    /// pins the adapter to one order — and proves the pair is not symmetric, so
    /// a flipped call could not pass by accident.
    #[test]
    fn the_probe_adapter_takes_x_first_like_the_routine_does() {
        let mut screen = Screen::new();
        let (row, x) = (0x2cu8, 16u8);
        screen.xor_draw(
            Screen::pixel_addr(row, u16::from(x)),
            &[x_pixel_mask(u16::from(x))],
        );
        let probe = screen.as_probe();
        assert!(
            probe(x, row),
            "the routine's (x, row) order finds the pixel"
        );
        assert!(
            !probe(row, x),
            "the flipped order must not find it — x {} and row {} are different pixels",
            row,
            x
        );
        assert!(!probe(0, 0), "and a dark pixel stays dark either way");
    }

    /// The scoreboard's seven glyph rows are **rows 180-186 of the same pinned line
    /// table** everything else on the page uses. The routine hard-codes seven
    /// absolute addresses; this checks the reading that lets the domain reuse
    /// [`hires_line`] instead of carrying a second geometry.
    #[test]
    fn the_scoreboard_rows_are_row_table_rows_180_to_186() {
        for (offset, &base) in SCORE_ROW_BASES.iter().enumerate() {
            let row = SCORE_FIRST_ROW + offset as u8;
            assert_eq!(
                hires_line(row),
                base,
                "score row {offset} is not line row {row}"
            );
        }
        // They straddle an eight-row bank boundary, which is the only reason the
        // addresses are not an arithmetic run: row 183 is `$3F50`, row 184 is
        // `$23D0`.
        assert!(SCORE_ROW_BASES[3] > SCORE_ROW_BASES[2]);
        assert!(SCORE_ROW_BASES[4] < SCORE_ROW_BASES[3]);
        // And the table is the machine's stride, not a packed one.
        assert_eq!(SCORE_GLYPHS.len(), 9 * 8 + SCORE_GLYPH_ROWS);
        assert!(hires_line(SCORE_FIRST_ROW + 6) > HIRES_PAGE_BASE);
    }

    /// Leading-zero suppression, and the one digit that is never suppressed.
    #[test]
    fn score_pass_draws_the_units_column_even_when_the_score_is_zero() {
        let mut screen = Screen::new();
        screen.score_pass(Bcd16::ZERO);
        let lit: Vec<u16> = (0x2000..0x4000u16)
            .filter(|a| screen.byte_at(*a) != 0)
            .collect();
        // One digit, seven bytes, in the units column (`$11 + 3`).
        assert_eq!(lit.len(), SCORE_GLYPH_ROWS, "zero shows one digit");
        let units = u16::from(SCORE_FIRST_COLUMN) + 3;
        for (offset, &base) in SCORE_ROW_BASES.iter().enumerate() {
            let addr = base + units;
            assert!(lit.contains(&addr), "units row {offset} missing");
            assert_eq!(
                screen.byte_at(addr),
                SCORE_GLYPHS[offset],
                "units row {offset} should hold digit 0"
            );
        }
        assert!(
            !lit.contains(&(SCORE_ROW_BASES[0] + u16::from(SCORE_FIRST_COLUMN))),
            "the thousands column should have stayed dark"
        );
    }

    /// A leading zero in the middle of a score is a digit like any other: the
    /// suppression stops at the first non-zero, not at every zero.
    #[test]
    fn score_pass_suppresses_only_the_leading_zeroes() {
        let mut screen = Screen::new();
        // 0900: thousands suppressed, the two zeros after the 9 drawn.
        screen.score_pass(Bcd16::new(0x00, 0x09));
        for column in 0..4u16 {
            let drawn = (0..SCORE_GLYPH_ROWS).any(|row| {
                screen.byte_at(SCORE_ROW_BASES[row] + u16::from(SCORE_FIRST_COLUMN) + column) != 0
            });
            assert_eq!(
                drawn,
                column > 0,
                "column {column} disagrees about suppression"
            );
        }
    }

    /// The pass is its own erase: run it twice on the same value and the page is
    /// what it was. This is why `$5BC4`'s "draw the old value" and `$5BDC`'s "draw
    /// the new one" are the same instruction sequence.
    #[test]
    fn score_pass_is_its_own_inverse() {
        let mut screen = Screen::new();
        let before = *screen.page();
        let score = Bcd16::new(0x42, 0x09);
        screen.score_pass(score);
        assert_ne!(screen.page(), &before[..], "the first pass drew nothing");
        screen.score_pass(score);
        assert_eq!(
            screen.page(),
            &before[..],
            "the second pass left pixels behind"
        );
    }

    /// ★What one score change does to a dark page, predicted from the glyph table
    /// alone: `$42 09` → `$61 09` (a kill's `+$19`) moves two digit columns, and the
    /// bytes it leaves are exactly the rows where the two digits' glyphs differ.
    ///
    /// This is the arithmetic behind the 13 page bytes `sabotage-semantic`'s
    /// `domain_bomb_scan_tests` measures on the machine: 7 rows in the tens column
    /// (`4` vs `6` differ everywhere) plus 6 in the units column (`2` and `1` share
    /// byte 4, `$08`) = **13**, not a number the domain was told.
    #[test]
    fn a_score_change_leaves_the_rows_where_the_two_digits_differ() {
        let old = Bcd16::new(0x42, 0x09);
        let new = Bcd16::new(0x61, 0x09);
        let mut screen = Screen::new();
        screen.score_pass(old);
        screen.score_pass(new);
        let changed: Vec<u16> = (0x2000..0x4000u16)
            .filter(|a| screen.byte_at(*a) != 0)
            .collect();

        let digits = |value: Bcd16| [value.hi >> 4, value.hi & 0xf, value.lo >> 4, value.lo & 0xf];
        let (old_digits, new_digits) = (digits(old), digits(new));
        let mut predicted: Vec<u16> = Vec::new();
        for index in 0..SCORE_DIGITS {
            if old_digits[index] == new_digits[index] {
                continue;
            }
            let column = u16::from(SCORE_FIRST_COLUMN) + index as u16;
            for row in 0..SCORE_GLYPH_ROWS {
                let before = SCORE_GLYPHS[usize::from(old_digits[index]) * 8 + row];
                let after = SCORE_GLYPHS[usize::from(new_digits[index]) * 8 + row];
                if before != after {
                    predicted.push(SCORE_ROW_BASES[row] + column);
                }
            }
        }
        // In page order, because that is how the page was scanned above; the
        // prediction is built column by column.
        predicted.sort_unstable();
        assert_eq!(
            changed, predicted,
            "the page bytes a score change leaves are not the rows where the glyphs differ"
        );
        assert_eq!(
            changed.len(),
            13,
            "and the count the machine measures is 13"
        );
        // Both changed columns are represented, and nothing else is lit.
        let columns: Vec<usize> = (0..SCORE_DIGITS)
            .filter(|&index| {
                (0..SCORE_GLYPH_ROWS).any(|row| {
                    screen.byte_at(
                        SCORE_ROW_BASES[row] + u16::from(SCORE_FIRST_COLUMN) + index as u16,
                    ) != 0
                })
            })
            .collect();
        assert_eq!(columns, vec![2, 3], "tens and units only");
    }

    /// The refusal, pinned as a behaviour: an invalid nibble would send the
    /// machine's `X = digit * 8` past the glyph table into `init_game`'s opcodes.
    #[test]
    #[should_panic(expected = "not decimal")]
    fn score_pass_refuses_a_non_decimal_nibble() {
        let mut screen = Screen::new();
        screen.score_pass(Bcd16::new(0x0a, 0x00));
    }

    /// `draw_gun_base $6C31` in full: the footprint, the exact bytes, and the
    /// self-inverse property the machine leans on.
    ///
    /// The window is transcription from the listing, so read the asserts as pins
    /// rather than derivations. `LDX #$AE` / `CPX #$A9` / `BCS` walks X straight
    /// into the `$4D5E`/`$4E1E` line-address tables, so **X is the row number**
    /// and the loop bounds are the rows: `$A9..=$AE`. `LDY #$12` with the routine's
    /// `INY`/`INY`/`DEY`/`DEY` walk gives columns `$12,$13,$14`, and the three
    /// `LDA #imm` operands are the masks in store order.
    /// 【P168a】★The pedestal walk goes **downward**, from the row `draw_gun_base` loads into X.
    ///
    /// Six rows and 18 stores are the same set either way, and the merge is a XOR over 18
    /// distinct addresses, so the **finished page is identical** walking upward — every boundary
    /// reading (whole-page equality, store counts) is blind to the direction. What gives the
    /// direction away is the in-frame page-change stream (【P167a】), where it was the whole of
    /// f5,054's ordering residual: the board's first pedestal store is `$3AE2` (row `$AE`), the
    /// domain's used to be `$26E2` (row `$A9`).
    #[test]
    fn the_gun_base_pass_walks_the_pedestal_downward_from_the_row_it_starts_on() {
        let mut screen = Screen::new();
        screen.arm_page_change_log();
        assert_eq!(screen.gun_base_pass(), GUN_BASE_ROWS * GUN_BASE_MASKS.len());
        let changes = screen.page_changes();
        assert_eq!(changes.len(), GUN_BASE_ROWS * GUN_BASE_MASKS.len());
        for (index, change) in changes.iter().enumerate() {
            let row = GUN_BASE_WALK_START_ROW - (index / GUN_BASE_MASKS.len()) as u8;
            let column = index % GUN_BASE_MASKS.len();
            assert_eq!(
                change.addr,
                hires_line(row) + u16::from(GUN_BASE_FIRST_COLUMN + column as u8),
                "store {index} should sit on row {row:02X} (walking down from \
                 GUN_BASE_WALK_START_ROW) at column {:02X}",
                GUN_BASE_FIRST_COLUMN + column as u8
            );
            assert_eq!(
                change.after, GUN_BASE_MASKS[column],
                "store {index} reloads the accumulator with the column's own immediate"
            );
        }
    }

    #[test]
    fn gun_base_pass_paints_the_pedestal_and_is_its_own_inverse() {
        // A structural cross-check between two independently read constants: the
        // pedestal starts exactly where the barrel's twelve rows end, i.e. it is
        // the six rows directly beneath the turret.
        assert_eq!(
            usize::from(GUN_FIRST_ROW) + GUN_ROWS,
            usize::from(GUN_BASE_FIRST_ROW)
        );
        let mut screen = Screen::new();
        assert_eq!(
            screen.gun_base_pass(),
            GUN_BASE_ROWS * GUN_BASE_MASKS.len(),
            "the routine stores one byte per column, unconditionally"
        );
        let mut window: Vec<u16> = Vec::new();
        for row in 0..GUN_BASE_ROWS {
            for (column, &mask) in GUN_BASE_MASKS.iter().enumerate() {
                let addr = hires_line(GUN_BASE_FIRST_ROW + row as u8)
                    + u16::from(GUN_BASE_FIRST_COLUMN + column as u8);
                assert_eq!(
                    screen.byte_at(addr),
                    mask,
                    "row {row}, column {}: the mask order is $AA,$D5,$80",
                    GUN_BASE_FIRST_COLUMN + column as u8
                );
                window.push(addr);
            }
        }
        assert_eq!(window.len(), 18);
        let lit: Vec<u16> = (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16)
            .filter(|&addr| screen.byte_at(addr) != 0)
            .collect();
        assert_eq!(lit, window, "the pass spilled outside the pedestal");

        screen.gun_base_pass();
        assert!(
            screen.page().iter().all(|&byte| byte == 0),
            "the second pass left pixels: the pedestal XOR is not self-inverse"
        );
    }

    /// The quirk in one page: a fresh game shows the pedestal with the once flag
    /// still zero (the init/restart pass draws ungated at `$5DDB` while `$5D5A`
    /// clears the flag), so the first explosion draws it **again** and erases it.
    /// Modelling the routine as "draw the base" instead of "toggle the base" gets
    /// every game after the first explosion wrong.
    #[test]
    fn drawing_the_pedestal_twice_over_an_init_draw_erases_it() {
        let mut screen = Screen::new();
        screen.gun_base_pass(); // what $5DDB paints for a fresh game
        let painted = screen.page().to_vec();
        assert!(painted.iter().any(|&byte| byte != 0));
        screen.gun_base_pass(); // the first explode edge, flag still zero
        assert!(
            screen.page().iter().all(|&byte| byte == 0),
            "the pedestal survived its second draw"
        );
    }

    /// A fixture pose: ten rows of four non-zero bytes, so every store the legs
    /// are allowed to make is a visible one.
    fn flier_art() -> [u8; FLIER_SUB_IMAGE] {
        std::array::from_fn(|k| 0x80 + k as u8)
    }

    /// 【P167a】★The two passes interleave **per row**. This is the law the in-frame page-stream
    /// comparison caught: with the two passes run as two whole passes the finished page, the store
    /// count, and every boundary witness stay identical — only the order of the writes differs —
    /// so the order needs its own assertion. It is checked without a board by giving the two passes
    /// different bits and asking, of every recorded change, whether the erase bit was already down
    /// (so this is an erase) or up (so this is a draw).
    #[test]
    fn the_flier_passes_interleave_per_row_rather_than_as_two_whole_passes() {
        let erase_art = [0x10u8; FLIER_SUB_IMAGE];
        let draw_art = [0x01u8; FLIER_SUB_IMAGE];
        let mut screen = Screen::new();
        screen.arm_page_change_log();
        let erase = FlierPose {
            row: 40,
            column: 5,
            art: &erase_art,
        };
        let draw = FlierPose {
            row: 40,
            column: 5,
            art: &draw_art,
        };
        assert_eq!(
            screen.flier_swing_pass(Some(erase), Some(draw)),
            2 * FLIER_SUB_IMAGE
        );
        let changes = screen.page_changes();
        assert_eq!(
            changes.len(),
            2 * FLIER_SUB_IMAGE,
            "every row of both passes changes, so the stream should hold both passes in full"
        );
        for (index, change) in changes.iter().enumerate() {
            let is_draw = change.before & 0x10 != 0;
            assert_eq!(
                is_draw,
                index % 8 >= 4,
                "stream entry {index}: expected {}, the board's unrolled block puts one row's four \
                 erase stores before that row's four draw stores",
                if index % 8 >= 4 { "a draw" } else { "an erase" }
            );
        }
        for row in 0..FLIER_ART_ROWS {
            let first = row * 8;
            let base = changes[first].addr;
            for col in 0..4 {
                assert_eq!(
                    changes[first + col].addr,
                    base + col as u16,
                    "row {row}'s erase stores walk four **consecutive** page columns of one line"
                );
            }
            for col in 0..4 {
                assert_eq!(
                    changes[first + 4 + col].addr,
                    base + col as u16,
                    "row {row}'s draw store for column {col} lands on the **same** address as that \
                     row's erase store; a whole-pass ordering would park the draw pass at the end of \
                     the stream instead"
                );
            }
            if row + 1 < FLIER_ART_ROWS {
                assert_ne!(
                    changes[first + 8].addr,
                    base + 4,
                    "row {} starts a new line, so the stream must not simply walk four bytes past \
                     row {row}'s last column",
                    row + 1
                );
            }
        }
    }

    /// The block is 10 rows x 4 page columns starting at the pose's own row and
    /// column, the merge is a pure XOR, and re-merging the same pose is exactly
    /// an erase: this is what lets the drawer clear a sprite without owning a
    /// background.
    #[test]
    fn a_flier_pose_paints_ten_rows_and_cancels_itself() {
        let art = flier_art();
        let mut screen = Screen::new();
        let pose = FlierPose {
            row: 40,
            column: 5,
            art: &art,
        };
        assert_eq!(
            screen.flier_swing_pass(None, Some(pose)),
            FLIER_SUB_IMAGE,
            "one open leg performs 10 x 4 stores"
        );
        let painted = screen.page().to_vec();
        assert_eq!(
            painted.iter().filter(|&&byte| byte != 0).count(),
            FLIER_SUB_IMAGE,
            "every art byte is non-zero, so every store must show"
        );
        for row in 0..FLIER_ART_ROWS {
            let line = hires_line((40 + row) as u8);
            for column in 0..4u16 {
                let offset = usize::from(line - HIRES_PAGE_BASE) + usize::from(5 + column);
                assert_eq!(
                    painted[offset],
                    art[row * 4 + usize::from(column)],
                    "row {row} column {column} of the block"
                );
            }
        }
        // Erase leg at the same pose: back to a dark page, and still 40 stores.
        let mut screen = Screen::from_page(&painted).expect("the painted page");
        assert_eq!(screen.flier_swing_pass(Some(pose), None), FLIER_SUB_IMAGE);
        assert!(
            screen.page().iter().all(|&byte| byte == 0),
            "re-merging the same pose must clear it byte for byte"
        );
    }

    /// Each of the eight stores carries its own `cpy #$26`/`bcs`, so a block
    /// reaching the right edge loses columns one byte at a time and a block
    /// started at 38 or 39 never writes at all.
    #[test]
    fn fliers_leave_page_columns_38_and_39_alone() {
        let art = flier_art();
        let mut screen = Screen::new();
        let pose = FlierPose {
            row: 50,
            column: 36,
            art: &art,
        };
        assert_eq!(
            screen.flier_swing_pass(Some(pose), None),
            FLIER_ART_ROWS * 2,
            "from column 36 only 36 and 37 pass the guard"
        );
        let line = usize::from(hires_line(50) - HIRES_PAGE_BASE);
        for column in [36u16, 37] {
            assert_ne!(screen.page()[line + usize::from(column)], 0);
        }
        for column in [38u16, 39] {
            assert_eq!(
                screen.page()[line + usize::from(column)],
                0,
                "column {column} is immune"
            );
        }
        let mut screen = Screen::new();
        let pose = FlierPose {
            row: 50,
            column: 38,
            art: &art,
        };
        assert_eq!(
            screen.flier_swing_pass(Some(pose), None),
            0,
            "a leg fully inside the immune pair stores nothing"
        );
        assert!(screen.page().iter().all(|&byte| byte == 0));
    }

    /// `iny` steps a byte register and the guard only ever sees the wrapped
    /// value, so a leg started at column 254 rolls over and writes columns 0 and
    /// 1 of the same line. Pinned because the alternative reading — clamp at the
    /// table's edge — is what a careful reimplementation would write.
    #[test]
    fn a_flier_column_wraps_rather_than_clamping() {
        let art = flier_art();
        let mut screen = Screen::new();
        let pose = FlierPose {
            row: 60,
            column: 254,
            art: &art,
        };
        assert_eq!(
            screen.flier_swing_pass(Some(pose), None),
            FLIER_ART_ROWS * 2,
            "254/255 are guarded away, then the roll to 0 and 1 passes"
        );
        let line = usize::from(hires_line(60) - HIRES_PAGE_BASE);
        assert_eq!(screen.page()[line], art[2]);
        assert_eq!(screen.page()[line + 1], art[3]);
    }

    /// Rows past the line table are not a panic and not a clamp: the walk keeps
    /// indexing through [`line_address_raw`], and the rows whose address leaves
    /// the page store into RAM this page does not carry.
    #[test]
    fn rows_past_the_line_table_store_off_this_page() {
        let art = flier_art();
        let mut screen = Screen::new();
        let pose = FlierPose {
            row: 188,
            column: 4,
            art: &art,
        };
        assert_eq!(
            screen.flier_swing_pass(Some(pose), None),
            4 * 4,
            "rows 188-191 are the only page rows of a block started at 188; 192 and              past are off the page"
        );
        assert!(is_hires_address(line_address_raw(191)));
        assert!(!is_hires_address(line_address_raw(192)));
    }

    /// A closed gate is not a dark sprite: it is no leg at all, and the frame
    /// passes `None` for it. Two `None`s must leave the page untouched and report
    /// zero stores, so a retiring record's erase leg cannot be silently replaced
    /// by a draw leg that never ran.
    #[test]
    fn a_closed_gate_runs_no_leg_at_all() {
        let mut screen = Screen::from_page(&[0xa5; HIRES_PAGE_SIZE]).expect("a full page");
        assert_eq!(screen.flier_swing_pass(None, None), 0);
        assert!(screen.page().iter().all(|&byte| byte == 0xa5));
    }
    /// The fresh-game page, end to end: `init_page_pass` alone accounts for
    /// **every lit byte** a new game shows, and the store total is the machine's
    /// own (`8192` clear + `72` ground + `90` turret + `18` pedestal).
    #[test]
    fn init_page_pass_authors_every_lit_byte_of_a_fresh_game() {
        let mut screen = Screen::from_page(&[0xa5; HIRES_PAGE_SIZE]).expect("a full page");
        assert_eq!(screen.init_page_pass(Bcd16::ZERO), 8192 + 72 + 90 + 18);

        // A garbage page comes out the other side with exactly the fresh game's
        // 180 lit bytes and nothing else: 72 ground + 90 turret + 18 pedestal.
        // The seven score glyph bytes land inside the turret block, so they add
        // no cells (and none of them XOR to zero, so none leave it).
        let lit: Vec<(u16, u8)> = screen
            .page()
            .iter()
            .enumerate()
            .filter_map(|(offset, &byte)| {
                (byte != 0).then_some((offset as u16 + HIRES_PAGE_BASE, byte))
            })
            .collect();
        assert_eq!(
            lit.len(),
            180,
            "a fresh page lights 180 bytes, not {0}",
            lit.len()
        );

        // The ground strip: two rows, columns 1..=36, colour by column parity,
        // and column 0 left dark by the loop's own off-by-one.
        for &row in &INIT_GROUND_ROWS {
            assert_eq!(screen.byte_at(hires_line(row)), 0, "row {row} column 0");
            assert_eq!(
                screen.byte_at(hires_line(row) + u16::from(INIT_GROUND_LAST_COLUMN)),
                INIT_GROUND_COLOR_EVEN
            );
            assert_eq!(
                screen.byte_at(hires_line(row) + u16::from(INIT_GROUND_LAST_COLUMN - 1)),
                INIT_GROUND_COLOR_ODD
            );
            for column in 37..40u16 {
                assert_eq!(
                    screen.byte_at(hires_line(row) + column),
                    0,
                    "row {row} column {column}"
                );
            }
        }

        // The turret block's six-byte row, on a row the scoreboard never reaches.
        for &row in &[INIT_BOX_FIRST_ROW, INIT_BOX_LAST_ROW] {
            for (offset, &byte) in INIT_BOX_BYTES.iter().enumerate() {
                assert_eq!(
                    screen.byte_at(hires_line(row) + 0x10 + offset as u16),
                    byte,
                    "turret row {row} column {}",
                    0x10 + offset
                );
            }
        }

        // The pedestal, XORed over dark, so the bytes are the masks themselves.
        for row in 0..GUN_BASE_ROWS {
            for (column, &mask) in GUN_BASE_MASKS.iter().enumerate() {
                assert_eq!(
                    screen.byte_at(
                        hires_line(GUN_BASE_FIRST_ROW + row as u8)
                            + u16::from(GUN_BASE_FIRST_COLUMN + column as u8)
                    ),
                    mask
                );
            }
        }
    }

    /// The overlap this whole ordering exists to get right: `init_game` clears
    /// the page, paints the turret block, and only *then* draws the score, so
    /// the lone `0` of a fresh scoreboard XORs against the turret's `$7F`, not
    /// against dark. Rehearsing `score_pass` on an empty page — which is what
    /// every other score test in this file does — predicts different bytes.
    #[test]
    fn the_fresh_score_digit_is_xored_over_the_turret_not_over_dark() {
        let digit = SCORE_FIRST_COLUMN + (SCORE_DIGITS - 1) as u8;
        let fresh = {
            let mut screen = Screen::from_page(&[0; HIRES_PAGE_SIZE]).expect("a dark page");
            screen.init_page_pass(Bcd16::ZERO);
            screen
        };
        let alone = {
            let mut screen = Screen::from_page(&[0; HIRES_PAGE_SIZE]).expect("a dark page");
            screen.score_pass(Bcd16::ZERO);
            screen
        };
        for (row, &glyph) in SCORE_GLYPHS[..SCORE_GLYPH_ROWS].iter().enumerate() {
            assert_eq!(
                fresh.byte_at(hires_line(SCORE_FIRST_ROW + row as u8) + u16::from(digit)),
                glyph ^ 0x7f,
                "score row {} on a fresh page",
                SCORE_FIRST_ROW + row as u8
            );
            assert_eq!(
                alone.byte_at(hires_line(SCORE_FIRST_ROW + row as u8) + u16::from(digit)),
                glyph,
                "the same glyph on a dark page"
            );
        }
        assert_ne!(fresh.page(), alone.page(), "the two orderings must differ");
    }

    /// `$4C46`/`$4C48`: the drawer's collision question sits only on the four
    /// shared tail stores, so only those four get a reading — and the reading
    /// is positional, not "the sprite touched light page somewhere".
    #[test]
    fn the_para_probe_reads_gates_only_on_the_four_tail_stores() {
        let mut screen = Screen::new();
        for row in 100..106 {
            screen.xor_draw(hires_line(row) + 10, &[0x7f]);
        }
        let probe = screen.para_sprite_pass_probed(0x7f, 100, 10);
        assert!(probe.reached_page, "the chute leg reached the page");
        assert_eq!(
            probe.gates, [false; PARA_PROBE_STORES],
            "six lit head rows open no gate — the compare lives past `$4C45`"
        );

        let mut screen = Screen::new();
        screen.xor_draw(hires_line(107) + 10, &[0x7f]);
        let probe = screen.para_sprite_pass_probed(0x7f, 100, 10);
        assert_eq!(
            probe.gates,
            [false, true, false, false],
            "gate index 1 is the `$1C` store at `$4CAE`, three rows into the tail"
        );
        assert!(probe.any_gate_open(), "one lit tail byte is enough");
    }

    /// The no-chute leg opens with four `INX`, so its four gated stores sit at
    /// [`PARA_BODY_ROW_OFFSET`] + 2..: rows 106-109 for a record at row 100,
    /// the same page rows the chute leg gates on. And each gate reads the byte
    /// **before** its own store — a byte the store is about to erase still
    /// opens it.
    #[test]
    fn the_para_probe_gates_the_body_leg_at_its_own_rows_and_before_its_store() {
        let mut screen = Screen::new();
        for row in 100..106 {
            screen.xor_draw(hires_line(row) + 10, &[0x7f]);
        }
        let probe = screen.para_sprite_pass_probed(0xff, 100, 10);
        assert_eq!(
            probe.gates, [false; PARA_PROBE_STORES],
            "the body leg's head is rows 104-105 and its tail is 106-109"
        );

        // A byte that equals the mask would be erased by the store it gates on,
        // and the machine still calls `check_fall_hit` for it: the `LDA
        // ($76),Y`/`BEQ` pair runs ahead of the `EOR`/`STA`.
        let mut screen = Screen::new();
        screen.xor_draw(hires_line(106) + 10, &[PARA_CHUTE_MASKS[6]]);
        let probe = screen.para_sprite_pass_probed(0x7f, 100, 10);
        assert!(
            probe.gates[0],
            "a store that clears the byte opened its gate"
        );
        assert_eq!(
            screen.byte_at(hires_line(106) + 10),
            0,
            "and the store did clear it — the gate is not the store's answer"
        );
    }

    /// A para at the bottom edge walks the tail off the 192-row line table.
    /// The head stores still land on this page; the four gates read RAM this
    /// [`Screen`] does not carry, so they stay closed and the gap is flagged
    /// rather than guessed at.
    #[test]
    fn an_off_page_tail_flags_the_gate_it_cannot_answer() {
        let mut screen = Screen::new();
        let probe = screen.para_sprite_pass_probed(0x7f, 186, 10);
        assert!(probe.reached_page, "rows 186-191 are on the page");
        assert!(probe.gate_off_page, "rows 192-195 are not");
        assert!(!probe.any_gate_open(), "an unanswered gate never opens");
    }

    /// The shell probe's recorder, pinned without a machine: **each reading is folded
    /// with the page as it stands at that reading**, so a paint between two readings of
    /// the same cell separates their folds. An implementation that digested the page
    /// once per routine, or read the byte but folded the answer against the entry page,
    /// reddens this — and that is exactly the difference the shell frame is meant to
    /// make, since `$5ECA` erases and `$5F9B` draws on the bytes the probe then reads.
    #[test]
    fn the_shell_probe_folds_the_page_as_it_stands_at_each_reading() {
        let mut watched = Screen::new();
        let (row, x) = (12u8, 77u16);
        let addr = Screen::pixel_addr(row, x);
        let mask = x_pixel_mask(x);
        assert!(
            !watched.shell_probe_pixel(row, x),
            "a fresh page answers dark, as `and ($76),Y` does on an erased screen"
        );
        assert_eq!(
            watched.shell_probe(),
            ShellProbe::EMPTY,
            "unarmed, the entry is a read and nothing else"
        );
        watched.arm_shell_probe();
        assert!(!watched.shell_probe_pixel(row, x));
        let dark = watched.shell_probe();
        assert_eq!((dark.calls, dark.opened, dark.off_page), (1, 0, 0));
        let expected = shell_probe_fold(0, addr, false, watched.page_digest());
        assert_eq!(dark.fold, expected, "the first reading folds the dark page");
        // Light the very cell the way the routine's draw leg does, and ask again.
        watched.xor_draw(addr, &[mask]);
        assert!(
            watched.shell_probe_pixel(row, x),
            "the probe takes bit 7 seriously, and this cell is lit"
        );
        let lit = watched.shell_probe();
        assert_eq!((lit.calls, lit.opened, lit.off_page), (2, 1, 0));
        assert_eq!(
            lit.fold,
            shell_probe_fold(expected, addr, true, watched.page_digest()),
            "the second reading must fold the page **after** the paint, not the page the \
             routine started with"
        );
        assert_ne!(
            lit.fold, expected,
            "two readings of two pages cannot fold alike"
        );
        watched.reset_shell_probe();
        let reset = watched.shell_probe();
        assert!(
            reset.armed && reset.calls == 0 && reset.opened == 0 && reset.fold == 0,
            "the per-ride reset zeroes the stream and stays armed"
        );
    }

    /// 【P170a】The probe's **position** recorder, pinned without a machine: a reading
    /// carries how many page changes this frame had already taken, so two readings of
    /// the same byte on the same page are still separated by a paint between them.
    ///
    /// The reading fold alone cannot make that claim: XOR draws commute, so a page can
    /// be repainted in another order and land byte-identical, and a digest taken on
    /// either copy agrees. Position is what a once-per-frame feed loses.
    #[test]
    fn the_shell_probe_records_how_many_page_changes_preceded_each_reading() {
        let mut watched = Screen::new();
        let (row, x) = (12u8, 77u16);
        let addr = Screen::pixel_addr(row, x);
        let mask = x_pixel_mask(x);
        watched.arm_shell_probe();
        watched.arm_page_change_log();
        // Nothing has been painted yet: the first reading sits at position zero.
        assert!(!watched.shell_probe_pixel(row, x));
        let first = watched.shell_probe();
        assert_eq!(
            first.position_fold,
            shell_probe_position_fold(0, addr, 0),
            "a reading before any page change counts none"
        );
        watched.xor_draw(addr, &[mask]);
        assert_eq!(
            watched.page_changes().len(),
            1,
            "the paint is one page change"
        );
        assert!(watched.shell_probe_pixel(row, x));
        let second = watched.shell_probe();
        assert_eq!(
            second.position_fold,
            shell_probe_position_fold(first.position_fold, addr, 1),
            "the second reading must count the paint that came between them"
        );
        assert_ne!(
            second.position_fold, first.position_fold,
            "a paint between two readings cannot leave the position stream where it was"
        );
        // A frame boundary restarts the count: the position is **in the frame**, not a
        // running total over a ride.
        watched.begin_frame();
        assert!(watched.page_changes().is_empty(), "the window opened fresh");
        assert!(watched.shell_probe_pixel(row, x));
        let after_boundary = watched.shell_probe();
        assert_eq!(
            after_boundary.position_fold,
            shell_probe_position_fold(second.position_fold, addr, 0),
            "the next frame's first reading counts from zero again"
        );
        // The same positions, read back as a window rather than as a fold.
        let mut windowed = Screen::new();
        windowed.arm_shell_probe();
        windowed.arm_page_change_log();
        assert!(!windowed.shell_probe_pixel(row, x));
        windowed.xor_draw(addr, &[mask]);
        assert!(windowed.shell_probe_pixel(row, x));
        let first_frame = windowed.shell_read_positions();
        assert_eq!(
            first_frame.positions(),
            &[0, 1],
            "the window holds this frame's readings in order, each counted against the              frame's own writes"
        );
        assert_eq!(first_frame.overflow(), 0);
        windowed.begin_frame();
        assert!(windowed.shell_probe_pixel(row, x));
        assert_eq!(
            windowed.shell_read_positions().positions(),
            &[0],
            "the boundary restarts the window: a position is a place **in the frame**"
        );
        // And unarmed it stays silent, like every other recorder here.
        let mut plain = Screen::new();
        assert!(!plain.shell_probe_pixel(row, x));
        assert_eq!(plain.shell_probe(), ShellProbe::EMPTY);
    }

    /// The recorder's claim, pinned without a machine: **each reading is folded
    /// with the page as it stands at that reading**, four times per pass — not once
    /// per pass, and not with the byte the store is about to write. The replay
    /// below folds the caller's own chain through [`para_gate_fold`] over a page it
    /// walks store by store, so an implementation that digested the page once at
    /// the pass entry, or after each store, reddens it.
    #[test]
    fn the_para_gate_probe_folds_each_reading_before_its_own_store() {
        let mut watched = Screen::new();
        // The chute leg's tail is rows 112-115 of a record at row 106: light the
        // first tail byte only, so the stream carries both answers.
        watched.xor_draw(hires_line(112) + 10, &[0x7f]);
        let start = watched.page().as_slice().to_vec();

        watched.arm_para_gate_probe();
        let probe_read = watched.para_sprite_pass_probed(0x7f, 106, 10);
        let probe = watched.para_gate_probe();

        let mut replay = Screen::from_page(&start).expect("a page-sized buffer");
        let mut expected_fold = 0u32;
        for (index, &mask) in PARA_CHUTE_MASKS.iter().enumerate() {
            let addr = hires_line(106 + index as u8) + 10;
            if index + PARA_PROBE_STORES >= PARA_CHUTE_MASKS.len() {
                expected_fold = para_gate_fold(
                    expected_fold,
                    addr,
                    replay.byte_at(addr) != 0,
                    replay.page_digest(),
                );
            }
            replay.xor_draw(addr, &[mask]);
        }

        assert_eq!(
            (probe.armed, probe.calls, probe.opened, probe.off_page),
            (true, 4, 1, 0),
            "four gated stores, one of them on a lit byte"
        );
        assert_eq!(
            probe.fold, expected_fold,
            "the fold is not the caller's own chain over the same readings"
        );

        // The tooth: a once-per-frame feed — this page's digest taken at the pass
        // entry, folded under the same four answers — is a different number, which
        // is exactly the difference the census is built to see.
        let entry_digest = page_digest_of(&start);
        let mut stale_fold = 0u32;
        for index in PARA_CHUTE_MASKS.len() - PARA_PROBE_STORES..PARA_CHUTE_MASKS.len() {
            let addr = hires_line(106 + index as u8) + 10;
            stale_fold = para_gate_fold(
                stale_fold,
                addr,
                probe_read.gates[index - (PARA_CHUTE_MASKS.len() - PARA_PROBE_STORES)],
                entry_digest,
            );
        }
        assert_ne!(
            probe.fold, stale_fold,
            "the fold would not notice a page fed once per frame, so it could not witness freshness"
        );
    }

    /// The erase entry is `$4C4A`'s twin and must stay out of the stream: the
    /// machine reads `($76),Y` there too, but no `BEQ` acts on it, so a frame that
    /// folded those readings would count four gate calls the machine never asked.
    #[test]
    fn the_erase_entry_folds_no_para_gate_readings() {
        let mut watched = Screen::new();
        for row in 106..110 {
            watched.xor_draw(hires_line(row) + 10, &[0x7f]);
        }
        watched.arm_para_gate_probe();
        let probe_before = watched.para_gate_probe();
        assert!(watched.para_sprite_pass(0x7f, 106, 10), "the merge ran");
        assert_eq!(
            watched.para_gate_probe(),
            probe_before,
            "the `$4B7A` entry folded readings `$4C4A` never asks"
        );
        let _ = watched.para_sprite_pass_probed(0x7f, 120, 12);
        assert_eq!(
            watched.para_gate_probe().calls,
            4,
            "the stream is the draw entry's, and only the draw entry's"
        );
    }

    /// The fold keys on the **page**, not on the four bytes it read: two pages
    /// identical everywhere the para band touches still fold apart, because each
    /// reading carries the whole page's digest. Without this the witness would only
    /// ever prove the four bytes, and the freshness claim is about the page.
    #[test]
    fn a_para_fold_carries_the_whole_page_not_only_the_bytes_it_read() {
        let mut far = Screen::new();
        let mut clean = Screen::new();
        far.xor_draw(hires_line(40) + 3, &[0x7f]);
        let mut folded_far = 0u32;
        let mut folded_clean = 0u32;
        for _ in 0..1 {
            far.arm_para_gate_probe();
            clean.arm_para_gate_probe();
            let _ = far.para_sprite_pass_probed(0x7f, 106, 10);
            let _ = clean.para_sprite_pass_probed(0x7f, 106, 10);
            folded_far = far.para_gate_probe().fold;
            folded_clean = clean.para_gate_probe().fold;
        }
        assert_eq!(
            far.para_gate_probe().calls,
            clean.para_gate_probe().calls,
            "same pass, same answers"
        );
        assert_eq!(
            far.para_gate_probe().opened,
            clean.para_gate_probe().opened,
            "same pass, same answers"
        );
        assert_ne!(
            folded_far, folded_clean,
            "a reading folded with the page it read must change when an unrelated byte moves"
        );
    }

    /// `$5A6B`'s band, read off the routine's own addressing: six consecutive
    /// rows from `$5B2B`, and **two** page columns from `$5B29`, with the art
    /// interleaved left/right. Nothing else on the page moves.
    #[test]
    fn a_walking_trooper_pass_merges_six_rows_of_two_columns() {
        let mut screen = Screen::new();
        let art = WALK_ART[3];
        assert_eq!(
            screen.walking_para_pass(100, 10, &art),
            12,
            "every store of a mid-page band lands on the page"
        );
        for row in 0..WALK_ART_ROWS {
            let line = hires_line(100 + row as u8);
            assert_eq!(
                screen.byte_at(line + 10),
                art[row * 2],
                "row {row} left column"
            );
            assert_eq!(
                screen.byte_at(line + 11),
                art[row * 2 + 1],
                "row {row} right column"
            );
        }
        // One row above/below the band and one column outside it stay dark.
        assert_eq!(screen.byte_at(hires_line(99) + 10), 0);
        assert_eq!(screen.byte_at(hires_line(106) + 10), 0);
        assert_eq!(screen.byte_at(hires_line(100) + 9), 0);
        assert_eq!(screen.byte_at(hires_line(100) + 12), 0);
    }

    /// Bare `eor`/`sta` with no latch and no mask: the pass is its own inverse,
    /// which is the whole reason `check_sabotage` can erase a walker by drawing
    /// it again at its old coordinates.
    #[test]
    fn the_walking_trooper_pass_is_its_own_inverse() {
        let mut screen = Screen::new();
        // A lit page underneath, so this is not just "XOR twice on zeros".
        for row in 100..110 {
            for column in 8..14 {
                let _ = screen.xor_draw(hires_line(row) + column, &[0x2a]);
            }
        }
        let before = screen.page().to_vec();
        screen.walking_para_pass(100, 10, &WALK_ART[5]);
        assert_ne!(screen.page(), before.as_slice(), "the band moved");
        screen.walking_para_pass(100, 10, &WALK_ART[5]);
        assert_eq!(screen.page(), before.as_slice(), "and came back");
    }

    /// Frame 0's left column **is** [`PARA_BODY_MASKS`], and its right column is
    /// empty: the fingerprint that cannot tell the two drawers apart, and the
    /// half that can. Pinned so a future "deduplicate the tables" edit cannot
    /// merge them and lose the difference.
    #[test]
    fn walk_frame_zero_shares_the_para_body_mask_in_one_column_only() {
        assert_eq!(
            [
                WALK_ART[0][0],
                WALK_ART[0][2],
                WALK_ART[0][4],
                WALK_ART[0][6],
                WALK_ART[0][8],
                WALK_ART[0][10]
            ],
            PARA_BODY_MASKS,
            "the left column of walk frame 0 is the para body mask byte for byte"
        );
        assert_eq!(
            [
                WALK_ART[0][1],
                WALK_ART[0][3],
                WALK_ART[0][5],
                WALK_ART[0][7],
                WALK_ART[0][9],
                WALK_ART[0][11]
            ],
            [0; 6],
            "and the right column of that frame is dark, which the para mask has no equivalent of"
        );
    }

    /// The art is a march, not a shift: consecutive frames move the lit pixels
    /// rightwards through the two columns, so the machine needs no pixel shift
    /// to animate a step (and the drawer's only `ASL` scales a pointer).
    #[test]
    fn the_walk_frames_march_left_to_right_across_the_two_columns() {
        let lit_in_column = |frame: usize, side: usize| -> u32 {
            (0..WALK_ART_ROWS)
                .map(|row| u32::from(WALK_ART[frame][row * 2 + side] != 0))
                .sum()
        };
        // Left column empties out as the right column fills up: frames 0 -> 6.
        assert_eq!((lit_in_column(0, 0), lit_in_column(0, 1)), (6, 0));
        assert_eq!((lit_in_column(3, 0), lit_in_column(3, 1)), (6, 5));
        assert_eq!((lit_in_column(6, 0), lit_in_column(6, 1)), (1, 6));
        // and the march is monotone in the byte values it pushes leftwards.
        assert_eq!(
            [
                WALK_ART[0][0],
                WALK_ART[1][0],
                WALK_ART[2][0],
                WALK_ART[3][0],
                WALK_ART[4][0],
                WALK_ART[5][0],
                WALK_ART[6][0]
            ],
            [0x08, 0x10, 0x20, 0x40, 0x00, 0x00, 0x00],
            "row 0 of the left column doubles each frame until it leaves the byte"
        );
    }

    /// No `cpy #$26` in this routine: a block started at the last visible column
    /// stores into byte 40 of the line — inside the page, outside the 40 visible
    /// columns — exactly as the bomb leg lets a column of 40 through.
    #[test]
    fn a_walk_band_at_the_right_edge_runs_past_column_39() {
        let mut screen = Screen::new();
        assert_eq!(screen.walking_para_pass(100, 39, &WALK_ART[1]), 12);
        for row in 0..WALK_ART_ROWS {
            let line = hires_line(100 + row as u8);
            assert_eq!(screen.byte_at(line + 39), WALK_ART[1][row * 2]);
            assert_eq!(
                screen.byte_at(line + 40),
                WALK_ART[1][row * 2 + 1],
                "the right byte of row {row} crossed the visible edge"
            );
        }
    }

    /// A walker at the bottom edge runs the unrolled blocks off the 192-row
    /// table; the rows whose address leaves the page are skipped rather than
    /// invented, and the store count says so.
    #[test]
    fn a_walk_band_near_the_bottom_drops_the_rows_that_leave_the_page() {
        let mut screen = Screen::new();
        let art = WALK_ART[2];
        assert_eq!(
            screen.walking_para_pass(190, 10, &art),
            4,
            "rows 190-191 are lines, rows 192-195 are not"
        );
        assert_eq!(screen.byte_at(hires_line(190) + 10), art[0]);
        assert_eq!(screen.byte_at(hires_line(191) + 11), art[3]);
        assert!(screen.page().iter().enumerate().all(|(offset, &byte)| {
            let addr = HIRES_PAGE_BASE + offset as u16;
            byte == 0
                || addr == hires_line(190) + 10
                || addr == hires_line(190) + 11
                || addr == hires_line(191) + 10
                || addr == hires_line(191) + 11
        }));
    }

    /// The index law lives in `check_sabotage`, not in the table: past the
    /// seventh frame the machine would read its own scratch copy, so the domain
    /// hands back `None` and lets the caller treat that as out of contract.
    #[test]
    fn the_walk_art_table_ends_after_seven_frames() {
        assert!(walk_art(6).is_some());
        assert_eq!(walk_art(0), Some(&WALK_ART[0]));
        assert!(walk_art(7).is_none());
        assert!(walk_art(u8::MAX).is_none());
    }

    /// The gate probe records the answer **and the page it was answered from**
    /// (P80a), and watching changes nothing: the same calls on an unwatched page
    /// return the same answers and leave the same bytes.
    #[test]
    fn the_gate_probe_folds_the_answer_and_the_page_it_came_from() {
        // `bits[2]` is the block byte at (row + 1, column): the byte this test
        // lights, so the gate question and the paint agree by construction.
        let mut bits = [0u8; 10];
        bits[2] = 0x0f;
        let mut watched = Screen::new();
        watched.arm_gate_probe();
        let mut plain = Screen::new();

        assert_eq!(
            watched.shrapnel_gate(40, 9, &bits),
            plain.shrapnel_gate(40, 9, &bits),
            "a dark page answers the same whether or not anyone is folding it"
        );
        let probe = watched.gate_probe();
        assert_eq!((probe.calls, probe.opened), (1, 0));
        let dark_digest = watched.page_digest();
        let dark_fold = gate_probe_fold(0, 40, 9, false, dark_digest);
        assert_eq!(
            probe.fold, dark_fold,
            "the fold is the caller's own gate_probe_fold over the same fields"
        );

        watched.xor_draw(hires_line(41) + 9, &[0x0f]);
        plain.xor_draw(hires_line(41) + 9, &[0x0f]);
        assert!(watched.shrapnel_gate(40, 9, &bits));
        assert!(plain.shrapnel_gate(40, 9, &bits));
        let probe = watched.gate_probe();
        assert_eq!((probe.calls, probe.opened), (2, 1));
        assert_eq!(
            probe.fold,
            gate_probe_fold(dark_fold, 40, 9, true, watched.page_digest()),
            "the chain continues: the second call folds onto the first call's value"
        );
        assert_eq!(
            probe.fold,
            gate_probe_fold(
                gate_probe_fold(0, 40, 9, false, dark_digest),
                40,
                9,
                true,
                watched.page_digest()
            ),
            "and a caller holding the two digests can rebuild it without the recorder"
        );
        assert_eq!(watched, plain, "the recorder wrote no byte");
        let quiet = plain.gate_probe();
        assert!(!quiet.armed);
        assert_eq!((quiet.calls, quiet.opened, quiet.fold), (0, 0, 0));
    }

    /// The fold is about the page under each call, not the answers alone: the
    /// same question on two pages folds differently, and asking it twice moves
    /// the fold again even when nothing between the calls is visible to it.
    #[test]
    fn the_gate_probe_fold_pins_the_page_under_each_call() {
        let mut bits = [0u8; 10];
        bits[0] = 0x0f;
        let mut dark = Screen::new();
        dark.arm_gate_probe();
        let mut lit = Screen::new();
        lit.arm_gate_probe();
        lit.xor_draw(hires_line(30) + 3, &[0x0f]);
        assert!(!dark.shrapnel_gate(30, 3, &bits));
        assert!(lit.shrapnel_gate(30, 3, &bits));
        assert_ne!(
            dark.gate_probe().fold,
            lit.gate_probe().fold,
            "one open, one shut, on pages that differ by one byte"
        );

        let mut again = lit;
        again.reset_gate_probe();
        assert_eq!(
            again.gate_probe(),
            GateProbe {
                armed: true,
                ..GateProbe::EMPTY
            }
        );
        again.shrapnel_gate(30, 3, &bits);
        let once = again.gate_probe().fold;
        again.shrapnel_gate(30, 3, &bits);
        assert_ne!(
            again.gate_probe().fold,
            once,
            "the same call twice must move the fold, or a ride could lose calls unseen"
        );
    }

    /// 【P171a】The gate's **position** recorder, pinned without a machine: each call
    /// carries how many page changes this frame had already taken.
    ///
    /// [`gate_probe_fold`] cannot make that claim. Every shrapnel store is an `eor`, XOR
    /// commutes, and the gate reads up to ten bytes at once — so a side that repainted
    /// the frame in another order ends on the identical page and every call folds the
    /// same digest. Position is what a once-per-frame feed loses, and it is what the
    /// `$5460` gate's own 【P80a】 witness could not see.
    #[test]
    fn the_gate_probe_records_how_many_page_changes_preceded_each_call() {
        let mut bits = [0u8; 10];
        bits[0] = 0x0f;
        let (row, col) = (30u8, 3u8);
        let addr = hires_line(row) + u16::from(col);

        // Unarmed, a gate call is a read and nothing else — silence, not evidence.
        let mut quiet = Screen::new();
        assert!(!quiet.shrapnel_gate(row, col, &bits));
        assert_eq!(quiet.gate_probe(), GateProbe::EMPTY);
        assert!(quiet.gate_read_positions().positions().is_empty());

        let mut watched = Screen::new();
        watched.arm_gate_probe();
        watched.arm_page_change_log();
        // Nothing painted yet: the first call sits at position zero, and answers shut.
        assert!(!watched.shrapnel_gate(row, col, &bits));
        let first = watched.gate_probe();
        assert_eq!(
            first.position_fold,
            gate_probe_position_fold(0, row, col, 0),
            "a call before any page change counts none"
        );

        // Light a byte inside the gate's own window: the answer flips **and** the
        // position moves, because the paint is a page change this frame already took.
        watched.xor_draw(addr, &[0x0f]);
        assert_eq!(
            watched.page_changes().len(),
            1,
            "the paint is one page change"
        );
        assert!(watched.shrapnel_gate(row, col, &bits));
        let second = watched.gate_probe();
        assert_eq!(
            second.position_fold,
            gate_probe_position_fold(first.position_fold, row, col, 1),
            "the second call must count the paint that came between them"
        );
        assert_ne!(
            second.position_fold, first.position_fold,
            "a paint between two calls cannot leave the position stream where it was"
        );

        // A paint the gate cannot even see still moves its position: the position is a
        // place in the frame's write stream, not a property of this window.
        watched.xor_draw(hires_line(60) + 20, &[0x0f]);
        assert!(watched.shrapnel_gate(row, col, &bits), "still open");
        let third = watched.gate_probe();
        assert_eq!(
            third.position_fold,
            gate_probe_position_fold(second.position_fold, row, col, 2),
            "a byte elsewhere in the frame still happened before this call"
        );
        // A frame boundary restarts the count — and the window with it.
        watched.begin_frame();
        assert!(
            watched.page_changes().is_empty(),
            "the page window opened fresh"
        );
        assert!(
            watched.gate_read_positions().positions().is_empty(),
            "and the position window with it"
        );
        assert!(watched.shrapnel_gate(row, col, &bits));
        let next_frame = watched.gate_probe();
        assert_eq!(
            next_frame.position_fold,
            gate_probe_position_fold(third.position_fold, row, col, 0),
            "the next frame's first call counts from zero again, while the fold keeps              running: the fold is per ride, the position is per frame"
        );

        // The same positions read back as a window, in call order.
        let mut windowed = Screen::new();
        windowed.arm_gate_probe();
        windowed.arm_page_change_log();
        assert!(!windowed.shrapnel_gate(row, col, &bits));
        windowed.xor_draw(addr, &[0x0f]);
        assert!(windowed.shrapnel_gate(row, col, &bits));
        windowed.xor_draw(hires_line(60) + 20, &[0x0f]);
        assert!(windowed.shrapnel_gate(row, col, &bits));
        let first_frame = windowed.gate_read_positions();
        assert_eq!(
            first_frame.positions(),
            &[0, 1, 2],
            "the window holds this frame's calls in order, each counted against the              frame's own writes"
        );
        assert_eq!(first_frame.overflow(), 0);
        windowed.begin_frame();
        assert!(windowed.shrapnel_gate(row, col, &bits));
        assert_eq!(
            windowed.gate_read_positions().positions(),
            &[0],
            "the boundary restarts the window: a position is a place **in the frame**"
        );

        // The two position streams never mix: arming the shell probe as well leaves the
        // gate's window alone, which is why they are two windows of one type.
        let pixel_row = 12u8;
        let pixel_addr = Screen::pixel_addr(pixel_row, 77);
        windowed.arm_shell_probe();
        windowed.shell_probe_pixel(pixel_row, 77);
        windowed.xor_draw(pixel_addr, &[x_pixel_mask(77)]);
        windowed.shell_probe_pixel(pixel_row, 77);
        assert_eq!(
            windowed.gate_read_positions().positions(),
            &[0],
            "the shell's readings may not enter the gate's window"
        );
        assert_eq!(
            windowed.shell_read_positions().positions(),
            &[0, 1],
            "the shell counts the same frame's writes into its own window: the gate call it              shares the frame with sits in a different window, counted from the same writes"
        );

        // Disarming stops the stream, which is what makes a per-frame witness cheap.
        let mut armed_then_stopped = windowed;
        armed_then_stopped.arm_gate_probe();
        armed_then_stopped.begin_frame();
        armed_then_stopped.disarm_gate_probe();
        assert!(armed_then_stopped.shrapnel_gate(row, col, &bits));
        assert!(
            !armed_then_stopped.gate_probe().armed,
            "disarming says so out loud"
        );
        assert_eq!(
            armed_then_stopped.gate_read_positions().positions(),
            &[] as &[u32],
            "a disarmed gate folds nothing and records nothing"
        );
    }

    /// 【P171a】The coupling the position fold depends on, pinned so it cannot rot
    /// silently: with the gate probe armed but the **page-change log** unarmed, every
    /// call reports position zero. The fold is then a constant, and the doc on
    /// [`GateProbe::position_fold`] says exactly that — this test is the difference
    /// between a documented limit and a silent lie.
    #[test]
    fn a_gate_position_fold_without_the_page_change_log_says_nothing() {
        let mut bits = [0u8; 10];
        bits[0] = 0x0f;
        let (row, col) = (30u8, 3u8);
        let mut watched = Screen::new();
        watched.arm_gate_probe();
        assert!(!watched.shrapnel_gate(row, col, &bits));
        watched.xor_draw(hires_line(row) + u16::from(col), &[0x0f]);
        assert!(watched.shrapnel_gate(row, col, &bits));
        let probe = watched.gate_probe();
        assert_eq!(probe.calls, 2, "the gate was still called twice");
        assert!(watched.page_changes().is_empty(), "and still unlogged");
        assert_eq!(
            probe.position_fold,
            gate_probe_position_fold(gate_probe_position_fold(0, row, col, 0), row, col, 0),
            "every position read zero, which is why a witness arms both or reads nothing"
        );
        assert_eq!(
            watched.gate_read_positions().positions(),
            &[0, 0],
            "the window fills with zeroes for the same reason"
        );
    }

    /// 【P172a】The para gate's **position** recorder, pinned without a machine — and the
    /// reason this stream is the interesting one of the three.
    ///
    /// The `$5460` gate is read-only, so one call is one moment. A para pass is not:
    /// `para_merge` takes each of its four tail readings **immediately before the store
    /// that reading gates**, so one pass over a dark page is `head rows` stores and then
    /// (read, store) × 4 — four different moments inside one merge, each with the pass's
    /// own earlier stores behind it. A recorder that only counted passes would report one
    /// position per record and still match a boundary feed; this pins the interleaving.
    #[test]
    fn the_para_gate_probe_records_how_many_page_changes_preceded_each_reading() {
        // The rows a chute pass paints before its first gated store begins.
        let head_rows = PARA_CHUTE_MASKS.len() - PARA_PROBE_STORES;
        let (row, column) = (100u8, 10u8);
        let row_addr =
            |index: usize| line_address_raw(row + u8::try_from(index).unwrap()) + u16::from(column);
        let expected_fold = |prev: u32, positions: &[u32]| -> u32 {
            let mut fold = prev;
            for (index, &position) in positions.iter().enumerate() {
                fold = para_probe_position_fold(
                    fold,
                    row_addr(PARA_CHUTE_MASKS.len() - PARA_PROBE_STORES + index),
                    position,
                );
            }
            fold
        };

        // Unarmed, a probed pass is the ordinary pass: silence, not evidence.
        let mut quiet = Screen::new();
        assert!(
            quiet
                .para_sprite_pass_probed(0x7f, row, column)
                .reached_page
        );
        assert_eq!(quiet.para_gate_probe(), ParaGateProbe::EMPTY);
        assert!(quiet.para_read_positions().positions().is_empty());

        let mut watched = Screen::new();
        watched.arm_para_gate_probe();
        watched.arm_page_change_log();
        let pass = watched.para_sprite_pass_probed(0x7f, row, column);
        let first_frame = watched.para_read_positions();
        assert_eq!(
            pass.gates, [false; PARA_PROBE_STORES],
            "a dark page opens nothing"
        );
        assert_eq!(
            first_frame.positions(),
            (head_rows..head_rows + PARA_PROBE_STORES)
                .map(u32::try_from)
                .collect::<Result<Vec<u32>, _>>()
                .unwrap(),
            "each reading counts the head rows above it plus this pass's own earlier tail stores"
        );
        assert_eq!(first_frame.overflow(), 0);
        assert_eq!(
            watched.para_gate_probe().position_fold,
            expected_fold(0, first_frame.positions()),
            "the fold must be the window's own positions, in order, or the two records disagree"
        );

        // The page now holds the sprite, so the same pass running again in a **new**
        // frame answers four lit bytes at the very same positions: a position is a place
        // in the frame, not a property of what is painted there.
        watched.begin_frame();
        assert!(
            watched.para_read_positions().positions().is_empty(),
            "the boundary clears the window like the other two"
        );
        let again = watched.para_sprite_pass_probed(0x7f, row, column);
        assert_eq!(
            again.gates, [true; PARA_PROBE_STORES],
            "the page is lit now"
        );
        assert_eq!(
            watched.para_read_positions().positions(),
            first_frame.positions(),
            "the second frame places its readings in the same spots"
        );

        // Reset zeroes both folds but keeps the probe armed, so a per-frame witness can
        // read one frame at a time — the field 【P170a】's lesson says must be here.
        let running = watched.para_gate_probe().position_fold;
        watched.reset_para_gate_probe();
        let cleared = watched.para_gate_probe();
        assert!(cleared.armed, "reset does not disarm");
        assert_eq!(cleared.calls, 0);
        assert_eq!(cleared.fold, 0);
        assert_eq!(
            cleared.position_fold, 0,
            "the position fold is part of the stream a reset must erase"
        );
        watched.begin_frame();
        watched.para_sprite_pass_probed(0x7f, row, column);
        assert_eq!(
            watched.para_gate_probe().position_fold,
            expected_fold(0, watched.para_read_positions().positions()),
            "and after a reset the ride's fold starts from zero again: {running:#x} was the old one"
        );

        // Three windows, three streams: the para window may not be joined by the other
        // two readers that share its frame.
        let mut windowed = Screen::new();
        windowed.arm_para_gate_probe();
        windowed.arm_gate_probe();
        windowed.arm_shell_probe();
        windowed.arm_page_change_log();
        windowed.para_sprite_pass_probed(0x7f, row, column);
        let bits = [0u8; 10];
        windowed.shrapnel_gate(30, 3, &bits);
        windowed.shell_probe_pixel(12, 77);
        assert_eq!(
            windowed.para_read_positions().positions().len(),
            PARA_PROBE_STORES,
            "the para window holds the para pass and nothing else"
        );
        let painted = u32::try_from(windowed.page_changes().len()).unwrap();
        assert_eq!(
            windowed.gate_read_positions().positions(),
            &[painted],
            "the gate counts the same frame's writes into its own window"
        );
        assert_eq!(
            windowed.shell_read_positions().positions(),
            &[painted],
            "and so does the shell: three windows, one write stream behind them"
        );

        // Disarming stops the stream, which is what makes a per-frame witness cheap.
        windowed.begin_frame();
        windowed.disarm_para_gate_probe();
        windowed.para_sprite_pass_probed(0x7f, row, column);
        assert!(
            !windowed.para_gate_probe().armed,
            "disarming says so out loud"
        );
        assert_eq!(
            windowed.para_read_positions().positions(),
            &[] as &[u32],
            "a disarmed para gate folds nothing and records nothing"
        );
    }

    /// 【P172a】The same coupling as [`a_gate_position_fold_without_the_page_change_log_says_nothing`],
    /// for the para stream: probe armed, page-change log unarmed ⇒ every reading reports
    /// position zero. Documented in [`ParaGateProbe::position_fold`]; this is what keeps
    /// that limitation from rotting into a silent lie.
    #[test]
    fn a_para_position_fold_without_the_page_change_log_says_nothing() {
        let (row, column) = (100u8, 10u8);
        let mut watched = Screen::new();
        watched.arm_para_gate_probe();
        watched.para_sprite_pass_probed(0x7f, row, column);
        let probe = watched.para_gate_probe();
        assert_eq!(
            probe.calls,
            u32::try_from(PARA_PROBE_STORES).unwrap(),
            "the readings themselves were still folded"
        );
        assert!(watched.page_changes().is_empty(), "and still unlogged");
        assert_eq!(
            probe.position_fold,
            (0..PARA_PROBE_STORES).fold(0, |fold, index| para_probe_position_fold(
                fold,
                line_address_raw(
                    row + u8::try_from(PARA_CHUTE_MASKS.len() - PARA_PROBE_STORES + index).unwrap()
                ) + u16::from(column),
                0,
            )),
            "every position read zero, which is why a witness arms both or reads nothing"
        );
        assert_eq!(
            watched.para_read_positions().positions(),
            &[0; PARA_PROBE_STORES],
            "the window fills with zeroes for the same reason"
        );
    }

    /// 【P173a】The bomb drawer's **arrival** positions, pinned without a machine.
    ///
    /// A bomb merge pass reads the very bytes it is about to XOR, so where an arrival
    /// sits in the frame's write stream is what fixes what it read — 【P170a】/【P171a】/
    /// 【P172a】's law applied to a whole pass instead of one byte. Two facts are worth
    /// pinning with no ride behind them: the position is taken **before** the pass's own
    /// stores (a recorder that counted its own merge first would push every pass one
    /// step late and still match a boundary feed), and this window is **complete** where
    /// [`BombDrawLog`] is capped — the log keeps [`BOMB_DRAW_LOG_CAPACITY`] arrivals and
    /// counts the rest as overflow, while every arrival still lands here.
    #[test]
    fn the_bomb_draw_log_records_where_in_the_frame_each_pass_arrived() {
        let sprite = [0x3cu8; BOMB_SPRITE_BYTES];
        let (row, col) = (60u8, 4u8);

        // Unarmed, an arrival is silence, not evidence.
        let mut quiet = Screen::new();
        quiet.record_bomb_draw(false, row, col, &sprite);
        assert!(quiet.bomb_arrival_positions().positions().is_empty());
        assert!(quiet.bomb_draw_log().arrivals().is_empty());

        let mut watched = Screen::new();
        watched.arm_bomb_draw_log();
        watched.arm_page_change_log();
        watched.record_bomb_draw(false, row, col, &sprite);
        assert_eq!(
            watched.bomb_arrival_positions().positions(),
            &[0],
            "a pass that arrives before any paint of the frame counts none"
        );
        // The merge itself: eight page changes. A later arrival counts them — so the
        // zero above was taken before this pass's own stores, not after them.
        // `bomb_pass` answers "did any byte contact ink", which a dark page answers
        // false; what this test needs is that the merge **happened**, and the page-change
        // log says that directly.
        assert!(
            !watched.bomb_pass(row, col, &sprite),
            "a dark page contacts nothing"
        );
        assert_eq!(
            u32::try_from(watched.page_changes().len()).unwrap(),
            u32::try_from(BOMB_SPRITE_BYTES).unwrap(),
            "one pass paints one byte per sprite slot on a dark page"
        );
        watched.record_bomb_draw(true, row, col, &sprite);
        assert_eq!(
            watched.bomb_arrival_positions().positions(),
            &[0, u32::try_from(BOMB_SPRITE_BYTES).unwrap()],
            "the second pass arrives after the first one's stores"
        );

        // A frame boundary restarts the count, window included.
        watched.begin_frame();
        watched.record_bomb_draw(false, row, col, &sprite);
        assert_eq!(
            watched.bomb_arrival_positions().positions(),
            &[0],
            "a position is a place **in the frame**"
        );

        // Past the log's cap the window keeps going: the log drops and counts, the
        // frame's timeline does not. ★Note the two windows become per-frame differently
        // — [`Screen::begin_frame`] clears the position window by itself, the arrival log
        // needs an explicit [`Screen::clear_bomb_draw_log`]. Both are restarted here so
        // the numbers below say exactly what this loop pushed, nothing more.
        watched.begin_frame();
        watched.clear_bomb_draw_log();
        let extra = BOMB_DRAW_LOG_CAPACITY + 2;
        for _ in 0..extra {
            watched.record_bomb_draw(false, row, col, &sprite);
        }
        let window = watched.bomb_arrival_positions();
        let log = watched.bomb_draw_log();
        assert_eq!(
            window.positions().len(),
            extra,
            "every arrival pushed a place, capped log or not"
        );
        assert_eq!(log.arrivals().len(), BOMB_DRAW_LOG_CAPACITY);
        assert_eq!(
            log.overflow(),
            2,
            "and the log says out loud that it dropped two"
        );

        // The coupling every position stream shares: probe armed, page-change log
        // unarmed ⇒ the frame reports no writes at all.
        let mut blind = Screen::new();
        blind.arm_bomb_draw_log();
        blind.record_bomb_draw(false, row, col, &sprite);
        blind.bomb_pass(row, col, &sprite);
        blind.record_bomb_draw(true, row, col, &sprite);
        assert!(blind.page_changes().is_empty(), "and still unlogged");
        assert_eq!(
            blind.bomb_arrival_positions().positions(),
            &[0, 0],
            "the window fills with zeroes for the same reason"
        );

        // And the recorder can be switched off, which is what lets a ride that traces
        // one frame in 250 keep its cheap frames cheap: a disarmed recorder neither
        // folds a digest nor pushes a place.
        blind.disarm_bomb_draw_log();
        blind.bomb_pass(row, col, &sprite);
        blind.record_bomb_draw(false, row, col, &sprite);
        assert_eq!(
            blind.bomb_arrival_positions().positions().len(),
            2,
            "disarmed means no further arrival reaches the window"
        );
    }

    /// 【P174a】The frame's three speaker bursts, placed on the page-write axis without a
    /// machine riding behind them.
    ///
    /// Sound is the first observer on this axis that **writes no page byte**, so two things
    /// are worth pinning here rather than only on the board: the position is taken at the
    /// instant of the burst (a recorder that stamped at the *end* of the frame could not
    /// separate call A from call B at all — the three bursts would carry one number), and
    /// ★the window counts against [`Screen::page_changes`], so arming it alone leaves every
    /// burst at position zero. That coupling is documented on
    /// [`Screen::arm_sound_arrivals`]; this is what keeps it from rotting into a silent lie.
    #[test]
    fn the_sound_arrivals_place_each_burst_on_the_frames_write_axis() {
        // Unarmed, a burst is silence, not evidence.
        let mut quiet = Screen::new();
        quiet.note_sound_arrival(SoundSite::CallA, 9);
        assert!(quiet.sound_arrivals().arrivals().is_empty());
        assert_eq!(quiet.sound_arrivals().overflow(), 0);

        let mut watched = Screen::new();
        watched.arm_sound_arrivals();
        watched.arm_page_change_log();
        // call A lands ahead of any paint of this frame.
        watched.note_sound_arrival(SoundSite::CallA, 9);
        // The flier pass paints two bytes, and the rotor burst arrives behind them: this is
        // the machine's order — `$6360` sits at the tail of the `$628A` loop.
        let line = line_address_raw(60);
        assert!(
            !watched.xor_draw(line + 4, &[0x3c, 0x3c]),
            "a dark page contacts nothing under the mask — and still takes the paint, which is \\
             the only fact this axis counts"
        );
        assert_eq!(watched.page_changes().len(), 2, "two bytes, two changes");
        watched.note_sound_arrival(SoundSite::Rotor, 0x1f);
        // call B follows with its gates closed: zero reads, and still a stamped burst.
        watched.note_sound_arrival(SoundSite::CallB, 0);
        assert_eq!(
            watched.sound_arrivals().arrivals(),
            &[
                SoundArrival {
                    site: SoundSite::CallA,
                    position: 0,
                    strobes: 9,
                    stores_before: 0,
                },
                SoundArrival {
                    site: SoundSite::Rotor,
                    position: 2,
                    strobes: 0x1f,
                    stores_before: 0,
                },
                SoundArrival {
                    site: SoundSite::CallB,
                    position: 2,
                    strobes: 0,
                    stores_before: 0,
                },
            ],
            "three bursts, three owners, each at its own place in the frame's paint"
        );

        // A frame boundary restarts the axis, window included.
        watched.begin_frame();
        watched.note_sound_arrival(SoundSite::CallA, 0);
        assert_eq!(
            watched.sound_arrivals().arrivals(),
            &[SoundArrival {
                site: SoundSite::CallA,
                position: 0,
                strobes: 0,
                stores_before: 0,
            }],
            "a position is a place **in the frame**"
        );

        // ★The coupling: window armed without the page-change log ⇒ every burst reads zero.
        let mut blind = Screen::new();
        blind.arm_sound_arrivals();
        blind.note_sound_arrival(SoundSite::CallA, 9);
        blind.xor_draw(line + 8, &[0x3c, 0x3c]);
        blind.note_sound_arrival(SoundSite::Rotor, 0x1f);
        assert!(blind.page_changes().is_empty(), "and still unlogged");
        assert_eq!(
            blind.sound_arrivals().arrivals(),
            &[
                SoundArrival {
                    site: SoundSite::CallA,
                    position: 0,
                    strobes: 9,
                    stores_before: 0,
                },
                SoundArrival {
                    site: SoundSite::Rotor,
                    position: 0,
                    strobes: 0x1f,
                    stores_before: 0,
                },
            ],
            "which is why a witness arms both or reads nothing"
        );

        // Past the capacity the window counts rather than drops silently.
        blind.begin_frame();
        let extra = SOUND_ARRIVAL_CAPACITY + 2;
        for _ in 0..extra {
            blind.note_sound_arrival(SoundSite::CallB, 9);
        }
        let window = blind.sound_arrivals();
        assert_eq!(window.arrivals().len(), SOUND_ARRIVAL_CAPACITY);
        assert_eq!(
            window.overflow(),
            2,
            "the frame kept sounding past the window"
        );

        // Disarmed, no further burst reaches the window — the lever that keeps the one
        // frame in 250 that a ride traces from costing the ride that does not trace it.
        blind.disarm_sound_arrivals();
        blind.note_sound_arrival(SoundSite::CallA, 9);
        assert_eq!(
            blind.sound_arrivals().arrivals().len(),
            SOUND_ARRIVAL_CAPACITY
        );

        // And an observer that paints nothing is no part of page equality: two pages with
        // the same bytes are the same page however they sounded.
        let mut plain = Screen::new();
        plain.note_sound_arrival(SoundSite::Rotor, 0x1f);
        assert_eq!(plain, Screen::new(), "bursts are not page state");
    }

    /// 【P207】One frame's three side-effect windows come out as **one** ordered stream.
    ///
    /// ★What the three windows cannot say between them is the whole subject of this
    /// witness. Each of [`Screen::sound_arrivals`], [`Screen::score_arrivals`] and
    /// [`Screen::rng_arrivals`] is ordered only against itself, so a reader holding all
    /// three still cannot answer "did the rotor burst land before or after the store that
    /// paid for the kill" — and the machine's bus, which is the only thing that ever
    /// ordered them, is not present at runtime. This test pins the merged order the
    /// domain claims, on the domain's own side of the ledger; the semantic witness
    /// (`a_firing_life_places_the_side_effects_in_bus_order`) pays for it against the bus.
    ///
    /// Two details are the point rather than the decoration:
    /// * ★a burst that spent no `$C030` read is **in the window and not in the stream**,
    ///   and the speaker ordinal carries the hole: a muted call is a claim about the call
    ///   site, not an event the bus could have counted;
    /// * [`SideEffect::index`] is the row this effect occupies **in its own window**, so a
    ///   projection can be checked row-for-row and cannot quietly become a second copy of
    ///   the fact (【P162b】).
    #[test]
    fn the_side_effect_stream_merges_the_three_windows_into_one_order() {
        let mut watched = Screen::new();
        watched.arm_sound_arrivals();
        watched.arm_page_change_log();
        watched.begin_frame();
        watched.anchor_net();
        let line = line_address_raw(60);

        // `$4138`: call A's burst, ahead of any paint of this frame.
        watched.note_sound_arrival(SoundSite::CallA, 9);
        watched.xor_draw(line, &[0x3c, 0x3c]);
        // The kill tail pays its `$6B25` delta, then the detonation's burst steps the
        // random word low and high.
        watched.note_score_arrival(0x19, crate::score::Bcd16::from_value(25));
        watched.note_rng_draw(RngWriter::ShrapnelSlot, 0, 0x1234);
        watched.note_rng_draw(RngWriter::ShrapnelSlot, 0, 0x1235);
        // `$4280`: call B with its gates shut — a window row, no bus trace.
        watched.note_sound_arrival(SoundSite::CallB, 0);
        watched.xor_draw(line + 8, &[0x3c, 0x3c]);
        // `$6360`: the rotor's busy-wait, behind all of it.
        watched.note_sound_arrival(SoundSite::Rotor, 0x1f);

        let stream = watched.side_effects();
        let kinds: Vec<EffectKind> = stream.iter().map(|e| e.kind).collect();
        assert_eq!(
            kinds,
            vec![
                EffectKind::Speaker,
                EffectKind::Score,
                EffectKind::Rng,
                EffectKind::Rng,
                EffectKind::Speaker,
            ],
            "one stream, in the order the frame ran them: call A, the paint, the pay, two \
             draws, the rotor"
        );
        assert_eq!(
            stream
                .iter()
                .map(|e| (e.kind, e.index, e.detail))
                .collect::<Vec<_>>(),
            vec![
                (EffectKind::Speaker, 0, 9),
                (EffectKind::Score, 0, 0x19),
                (EffectKind::Rng, 0, 0),
                (EffectKind::Rng, 1, 0),
                // ★Ordinal 2, not 1: the silent call B holds row 1 of the sound window
                // and appears nowhere here.
                (EffectKind::Speaker, 2, 0x1f),
            ],
            "each effect names its own window row and carries that row's payload"
        );
        let positions: Vec<(u32, u64)> = stream
            .iter()
            .map(|e| (e.position, e.stores_before))
            .collect();
        assert_eq!(
            positions,
            vec![(0, 0), (2, 2), (2, 2), (2, 2), (4, 4),],
            "the net and gross in-frame counters are read at the instant of each effect, \
             so five effects land on three distinct places"
        );
        assert_eq!(watched.side_effects_overflow(), 0);

        // A frame boundary closes the stream with the windows it merges.
        watched.begin_frame();
        assert!(
            watched.side_effects().is_empty(),
            "the stream is a place **in the frame**"
        );

        // Unarmed, an effect is silence, not evidence — the same gate its own window uses,
        // which is what makes the projection below unbreakable.
        let mut quiet = Screen::new();
        quiet.begin_frame();
        quiet.note_sound_arrival(SoundSite::CallA, 9);
        quiet.note_score_arrival(2, crate::score::Bcd16::from_value(2));
        quiet.note_rng_draw(RngWriter::ShrapnelSlot, 0, 7);
        assert!(quiet.side_effects().is_empty());
        assert_eq!(quiet.side_effects_overflow(), 0);
    }

    /// 【P207】Each kind's slice of the stream **is** that kind's window: same rows, same
    /// order, same positions, and the row an effect names holds exactly the effect's own
    /// payload. This is the assert that keeps the stream from being a fourth ledger that
    /// ages apart from the three it merges.
    #[test]
    fn each_projection_of_the_stream_equals_the_window_it_points_into() {
        let mut watched = Screen::new();
        watched.arm_sound_arrivals();
        watched.arm_page_change_log();
        watched.begin_frame();
        watched.anchor_net();
        let line = line_address_raw(60);
        // An interleaving with more than one entry per kind, so "the order within a kind"
        // is a real claim rather than an accident of a one-entry frame.
        watched.note_rng_draw(RngWriter::ShrapnelSlot, 0, 0x0101);
        watched.note_sound_arrival(SoundSite::CallA, 9);
        watched.xor_draw(line, &[0x3c, 0x3c]);
        watched.note_score_arrival(0x19, crate::score::Bcd16::from_value(25));
        watched.note_rng_draw(RngWriter::IncreaseScoreXor, 0x19, 0x0202);
        watched.note_score_arrival(2, crate::score::Bcd16::from_value(27));
        watched.note_rng_draw(RngWriter::ShrapnelSlot, 0, 0x0303);

        for effect in watched.side_effects() {
            match effect.kind {
                EffectKind::Speaker => {
                    let row = watched.sound_arrivals().arrivals()[usize::from(effect.index)];
                    assert_eq!(row.strobes, effect.detail);
                    assert_eq!(row.position, effect.position);
                    assert_eq!(row.stores_before, effect.stores_before);
                }
                EffectKind::Score => {
                    let row = watched.score_arrivals().arrivals()[usize::from(effect.index)];
                    assert_eq!(row.delta, effect.detail);
                    assert_eq!(row.position, effect.position);
                    assert_eq!(row.stores_before, effect.stores_before);
                }
                EffectKind::Rng => {
                    let row = watched.rng_arrivals().arrivals()[usize::from(effect.index)];
                    assert_eq!(row.detail, effect.detail);
                    assert_eq!(row.position, effect.position);
                    assert_eq!(row.stores_before, effect.stores_before);
                }
            }
        }

        // The ordinals within each kind run in stream order, and the per-kind counts match
        // the windows exactly except where a silent burst sits (none here, so none skipped).
        let mut seen = [0usize; 3];
        for effect in watched.side_effects() {
            let slot = match effect.kind {
                EffectKind::Speaker => 0,
                EffectKind::Score => 1,
                EffectKind::Rng => 2,
            };
            assert_eq!(
                usize::from(effect.index),
                seen[slot],
                "kind {:?} skipped a window row that no silent burst explains",
                effect.kind
            );
            seen[slot] += 1;
        }
        assert_eq!(
            seen,
            [
                watched.sound_arrivals().arrivals().len(),
                watched.score_arrivals().arrivals().len(),
                watched.rng_arrivals().arrivals().len(),
            ],
            "every window row is placed on the stream"
        );
    }

    /// 【P207】Past the capacity the stream counts instead of dropping, and the ceiling it
    /// counts against is the arithmetic one: three windows full is the most a frame can
    /// put here, so an overflow means a frame that grew a side effect no window models.
    #[test]
    fn the_side_effect_stream_counts_past_its_capacity() {
        let mut watched = Screen::new();
        watched.arm_page_change_log();
        watched.begin_frame();
        let extra = SIDE_EFFECT_STREAM_CAPACITY + 3;
        for i in 0..extra {
            watched.note_rng_draw(RngWriter::ShrapnelSlot, 0, u16::try_from(i).unwrap());
        }
        assert_eq!(
            watched.side_effects().len(),
            SIDE_EFFECT_STREAM_CAPACITY,
            "the window keeps the frame's first effects in order"
        );
        assert_eq!(
            watched.side_effects_overflow(),
            3,
            "and counts the ones it had no room for rather than dropping them silently"
        );
        assert_eq!(
            watched.rng_arrivals().overflow(),
            u32::try_from(extra - RNG_ARRIVAL_CAPACITY).unwrap(),
            "the kind's own window overflowed first, which is what makes the ceiling here \
             arithmetic rather than a second knob"
        );
    }
}
