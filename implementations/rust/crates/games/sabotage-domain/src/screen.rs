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

use crate::rules::{x_pixel_mask, x_pixel_to_column};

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
/// Panics when `row >= HIRES_ROWS` (192). Such a row would use the low table's own
/// entries as a high byte and read a line nothing intends; the routine cannot
/// produce one, because it retires the shell at `y_hi >= $BE` (190) first.
pub fn hires_line(row: u8) -> u16 {
    assert!(
        (row as usize) < HIRES_ROWS,
        "row {row} outside the 0..{HIRES_ROWS} line table"
    );
    u16::from(HIRES_ROW_HI[row as usize]) << 8 | u16::from(HIRES_ROW_LO[row as usize])
}

/// `$2000..=$3FFF` as domain state: one page, the machine's address law, the
/// XOR merge, and the two contact tests the machine distinguishes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    page: [u8; HIRES_PAGE_SIZE],
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

/// The bomb sprite's byte count: `$6A89 sta $79` with `#$04` rows of two bytes.
/// The cap on a pass's contact log, and the width of [`crate::rules::BOMB_IMAGES`]
/// entries.
pub const BOMB_SPRITE_BYTES: usize = 8;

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

    fn push(&mut self, contact: SpriteContact) {
        self.items[self.len] = contact;
        self.len += 1;
    }
}

impl Screen {
    /// An all-dark page, which is what the game's own init leaves (`data.rs`
    /// omits the hi-res page precisely because init clears it).
    pub const fn new() -> Self {
        Screen {
            page: [0; HIRES_PAGE_SIZE],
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
        Some(Screen { page })
    }

    /// The page as bytes, for a renderer or a diff.
    pub fn page(&self) -> &[u8; HIRES_PAGE_SIZE] {
        &self.page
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
            self.page[offset] = merged;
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
    /// bytes of each row land at `line + Y` and `line + Y + 1`
    /// (`$6AA3`/`$6AA5`, then `$6AAF iny` and `$6AB3`/`$6AB5`).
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
        // The frame is four rows of two bytes, in row-major order: `$6ABF dey`
        // / `$6AC0 inx` / `$6AC1 inx` step the sprite two bytes per row.
        for (row_off, pair) in sprite.as_chunks::<2>().0.iter().enumerate() {
            let offset = u8::try_from(row_off).expect("four rows per frame");
            let line = hires_line(row + offset);
            // $6A9C inc $77 runs before the merge, so the leg's own row reading
            // is one past the row being written, and $6AEA cpy $77 confirms it.
            let row_after = row.wrapping_add(offset).wrapping_add(1);
            for (side, &byte) in pair.iter().enumerate() {
                let side = u8::try_from(side).expect("two bytes per row");
                if self.xor_draw(line + u16::from(col) + u16::from(side), &[byte]) {
                    log.push(SpriteContact {
                        row_after,
                        column: col.wrapping_add(side),
                        sprite_byte: byte,
                    });
                }
            }
        }
        log
    }

    /// Wipe the page (the game's own init, and the fixture reset).
    pub fn clear(&mut self) {
        self.page = [0; HIRES_PAGE_SIZE];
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
}
