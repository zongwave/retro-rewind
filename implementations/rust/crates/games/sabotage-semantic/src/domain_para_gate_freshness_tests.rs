//! P91a: **which page did the `$4C8E` para gate read?** — the freshness census on
//! the collision question that lives inside a drawer's own stores.
//!
//! P77m settled *what* the four `$4C8E` gates ask: `LDA ($76),Y` / `BEQ` ahead of
//! each of the drawer's four tail stores, so `check_fall_hit` runs only for a store
//! whose target byte is already lit, and only in the draw leg. It settled that with
//! poked pages. P80a settled the freshness question for the shrapnel gate, which is
//! a routine boundary. The para gate is neither: it sits **inside** the drawer's
//! per-store sequence, so the page it reads is the page as the drawer itself left it
//! a moment earlier — after this record's erase leg, after its own head rows, and
//! after every earlier record's legs in the same `$4ABE` segment.
//!
//! # How the moments are pinned
//!
//! The gate is not a routine boundary, so there is no `jsr` to stand either side of.
//! The hooks sit at `$4C9C`-equivalent: after `LDA ($76),Y` has run and before the
//! `EOR`/`STA` that follows, where `$76:$77` plus `Y` still hold the byte's address
//! and the zero flag is the machine's own answer. That single point yields all three
//! things the census needs — the address, the answer, and a digest of the 8 KiB page
//! at the instant of the read ([`page_digest_of`]). The domain folds the same fields
//! from inside its own merge ([`sabotage_domain::Screen::para_sprite_pass_probed`] →
//! [`sabotage_domain::ParaGateProbe`]), so two equal folds mean the two sides asked
//! the **same readings of the same page in the same order**, which is the freshness
//! claim; equal frame-boundary pages alone cannot say it.
//!
//! The fold is cross-checked against the machine from the other side as well:
//! `JSR $4CE6` exists at exactly four addresses (`$4C9C`/`$4CB2`/`$4CC8`/`$4CDE`), so
//! the number of scan entries counted at `$4CE6` must equal the number of gates that
//! opened. If the census were standing somewhere other than where the machine jumps,
//! that count disagrees first.
//!
//! # What a stale feed would have cost
//!
//! Two older pages from the same frame are held and asked the same question, the way
//! P80a asks three: the **frame boundary** page (what a once-per-frame feed would
//! use) and the page at this frame's **`$4ABE` entry** (what a per-segment feed would
//! use). Where either disagrees with the machine is the staleness bill, and which of
//! them already agrees says how far back the mover was. For the last step — did
//! **this record's own legs** move it? — the census does not need a third held page:
//! a para pass is pure XOR, so the byte before a write is the byte after that write
//! XOR the mask the write used ([`ParaGateCall::own_erase_mask],
//! [`ParaGateCall::own_head_mask`]). That turns "the drawer erased its own tail out
//! from under its own gate", which P77m documented as a mechanism, into a count.
//!
//! # What this does not prove
//!
//! * **Not the open branch, on natural play.** Of 26,016 readings the byte was lit
//!   twice, so the fold's `opened` bit is exercised twice by these rides: the witness
//!   is overwhelmingly a witness about *shut* readings agreeing. What the machine does
//!   when a gate opens — the scan itself, one pass marking every window candidate in
//!   slot order — is [`crate::domain_para_gate_tests`]'s, established on poked pages.
//! * **Not that a stale feed is harmless, nor that it is fatal.** `lost_opens` is `0`:
//!   on these rides a frame-boundary feed never missed an opening, only invented
//!   18,828 of them. That is a property of eight quiet rides, not a law about stale
//!   feeds.
//! * **The attribution is a byte-exact identity, not a story.** [`ParaGateCall`] claims
//!   the drawer's own erase leg wrote the byte it then read dark, and the evidence is
//!   that the boundary byte equals the live byte XOR the mask that write used. Had the
//!   mechanism been something else, that identity would have held for roughly 1 byte
//!   value in 256 by luck, not for 18,828 of 18,828 — but it still does not say *why*
//!   the byte was lit at the boundary, which is the record's own pixels from the
//!   previous frame and belongs to the erase/draw pairing, not to this census.
//! * **Two of the four cause classes are empty on these rides** (`OwnHeadRows`,
//!   `EarlierRecord`) and so is `BeforeSegment`: the arms exist and are pinned by
//!   [`the_para_flip_classes_are_decided_by_the_two_feeds_and_the_xor_law`], not by
//!   traffic.
//! * **Only the para drawer's own gates.** The shrapnel-para probe (`$5491`), its flier
//!   sibling (`$5552`), and the shell's `$5F58` probe are other readers with their own
//!   timings; the last of those is the one P71 measured stale, and it is untouched here.
//! * **Eight of the sixteen rides never drew a paratrooper.** The seeded bomber wave
//!   ends the game at 138-214 frames, before the drop cadence produces one: they
//!   contribute segment entries and no readings, and the per-ride lines show it.
//! * **Nothing past the first death**, so no bomber-phase coverage, and nothing about
//!   restarts: every ride stops when `pc` leaves `MAIN`, at 389-900 frames.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::MAIN;
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use sabotage_domain::{
    is_hires_address, line_address_raw, page_digest_of, para_gate_fold, Game, Screen,
    PARA_BODY_MASKS, PARA_BODY_ROW_OFFSET, PARA_CHUTE_MASKS, PARA_PROBE_STORES,
};
use std::cell::{Cell, RefCell};

/// HIRES page: what every feed here digests or asks.
const PAGE_BASE: u16 = 0x2000;
const PAGE_SIZE: usize = 0x2000;
/// `$76:$77`: the drawer's page pointer, before the store that advances nothing.
const ADDR_LO_ZP: u16 = 0x0076;
const ADDR_HI_ZP: u16 = 0x0077;
/// `$78`: the record index the segment loop is holding.
const SLOT_ZP: u16 = 0x0078;
/// `$79`/`$7A`: the draw latch and the `old_status` mirror byte it erases with.
const DRAW_STATUS_ZP: u16 = 0x0079;
const OLD_STATUS_ZP: u16 = 0x007A;
/// `$7B`: the column every one of the drawer's stores uses (`Y` at the gate).
const COLUMN_ZP: u16 = 0x007B;
/// `$7C`/`$7D`: the erase row (the mirror's) and the draw row (`$7D`, the latch the
/// landing branch clamps to the stop row).
const OLD_ROW_ZP: u16 = 0x007C;
const DRAW_ROW_ZP: u16 = 0x007D;
/// `$7E`: the leg latch. Zero means the draw leg, which is the only leg with gates.
const LEG_LATCH_ZP: u16 = 0x007E;
/// The P77t ride bound, kept so a census that stops riding cannot hide.
const FRAME_CAP: u32 = 900;

/// The masks and row offset the machine uses for a status byte: bit 7 clear is the
/// ten-row chute leg, set is the six-row body leg starting
/// [`PARA_BODY_ROW_OFFSET`] rows lower. Same law
/// [`sabotage_domain::Screen::para_sprite_pass`] merges by.
fn leg_art(status: u8) -> (&'static [u8], u8) {
    if status & 0x80 != 0 {
        (PARA_BODY_MASKS.as_slice(), PARA_BODY_ROW_OFFSET)
    } else {
        (PARA_CHUTE_MASKS.as_slice(), 0)
    }
}

/// The mask the pass with these masks wrote at `addr`, or `None` when that pass
/// wrote nothing there. Addresses are compared through [`line_address_raw`] rather
/// than by row arithmetic so a row that walked off the line table cannot match.
fn mask_written_at(masks: &[u8], base_row: u8, column: u8, addr: u16) -> Option<u8> {
    masks.iter().enumerate().find_map(|(index, &mask)| {
        let row = base_row.wrapping_add(index as u8);
        let written = line_address_raw(row).wrapping_add(u16::from(column));
        (written == addr && is_hires_address(addr)).then_some(mask)
    })
}

/// Who moved the byte a stale feed got wrong. A feed closer to the read that already
/// agrees with the machine bounds how far back the mover was, so the classes are
/// ordered, not parallel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParaFlipCause {
    /// Work before the `$4ABE` segment (shells, bombs, shrapnel, fliers, the gun's
    /// redraw) moved it: the segment-entry feed already agrees with the machine.
    BeforeSegment,
    /// This record's own erase leg (`$4B7A`) moved it, and the XOR law says so.
    OwnEraseLeg,
    /// This drawer's own head rows (`$4BE0`/`$4BCB`) moved it, and the XOR law says so.
    OwnHeadRows,
    /// Still inside the segment, but neither of this record's own writes accounts for
    /// it: an earlier record's legs did, or something the XOR law cannot see.
    EarlierRecord,
}

/// One `$4C8E` reading as the machine took it, plus the same question asked of the
/// two older pages of the same frame.
#[derive(Clone, Copy, Debug)]
pub struct ParaGateCall {
    /// Frame index, counted the way the ride counts them.
    pub frame: u64,
    /// `$78` at the reading: the record whose drawer is running.
    pub slot: u8,
    /// `$76:$77 + Y`: the byte the gate read.
    pub addr: u16,
    /// `Y` at the reading, which must equal `$7B`.
    pub column: u8,
    /// `$79`: the draw latch, non-zero whenever a drawer is running.
    pub draw_status: u8,
    /// `$7A`: the `old_status` mirror, whose leg the erase used.
    pub old_status: u8,
    /// `$7D`: the row the draw leg started from.
    pub draw_row: u8,
    /// `$7C`: the row the erase leg started from.
    pub old_row: u8,
    /// Whether the address is one the domain page carries.
    pub on_page: bool,
    /// The byte, read back where it is on the page. `None` off-page, where reading
    /// could reach soft switches and the domain has no answer either.
    pub byte: Option<u8>,
    /// The same byte on this frame's **boundary** page. `None` where either page does
    /// not carry the address. Held as a byte, not reconstructed, so
    /// [`ParaGateCall::law_explains_boundary`] asks a read of a read.
    pub boundary_byte: Option<u8>,
    /// Digest of the machine's page **at** the reading.
    pub digest: u32,
    /// Digest of this frame's boundary page.
    pub boundary_digest: u32,
    /// The machine's answer: `LDA ($76),Y` set Z clear.
    pub opened: bool,
    /// Same question, frame-boundary page.
    pub open_at_boundary: bool,
    /// Same question, page at this frame's `$4ABE` entry. `None` when the segment was
    /// never entered that frame, which would make the class meaningless.
    pub open_at_segment: Option<bool>,
    /// The mask this record's own erase leg wrote at this byte, if it wrote there.
    pub own_erase_mask: Option<u8>,
    /// The mask this drawer's own head rows wrote at this byte, if they did.
    pub own_head_mask: Option<u8>,
}

impl ParaGateCall {
    /// A frame-boundary feed gets this reading **wrong**.
    #[must_use]
    pub fn stale_flip(&self) -> bool {
        self.open_at_boundary != self.opened
    }

    /// Whether the XOR law explains a boundary byte given a mask written here: the
    /// byte before that write is the byte after it XOR the same mask, because every
    /// para store is `LDA`/`EOR #imm`/`STA` and nothing else writes this byte between
    /// the two moments.
    #[must_use]
    pub fn law_explains_boundary(&self, mask: u8) -> bool {
        match (self.byte, self.boundary_byte) {
            (Some(now), Some(then)) => then == now ^ mask,
            _ => false,
        }
    }

    /// Which feed already agreed, then the XOR law, per [`ParaFlipCause`]. Only
    /// meaningful on a flip.
    #[must_use]
    pub fn flipped_by(&self) -> ParaFlipCause {
        if self.open_at_segment == Some(self.opened) {
            return ParaFlipCause::BeforeSegment;
        }
        if self
            .own_erase_mask
            .is_some_and(|mask| self.law_explains_boundary(mask))
        {
            return ParaFlipCause::OwnEraseLeg;
        }
        if self
            .own_head_mask
            .is_some_and(|mask| self.law_explains_boundary(mask))
        {
            return ParaFlipCause::OwnHeadRows;
        }
        ParaFlipCause::EarlierRecord
    }
}

thread_local! {
    /// Off by default: the hook digests 8 KiB per gated store, which no byte-exact
    /// witness may pay. Only this module's tests turn it on, per test thread.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static BOUNDARY: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static SEGMENT: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static LOG: RefCell<Vec<ParaGateCall>> = const { RefCell::new(Vec::new()) };
    /// Entries into `$4ABE`, drained with the log so the call count is readable.
    static SEGMENT_ENTRIES: Cell<u32> = const { Cell::new(0) };
    /// Entries into `$4CE6` — the machine's own count of gates that opened.
    static SCAN_ENTRIES: Cell<u32> = const { Cell::new(0) };
}

fn page_bytes<B: Bus>(bus: &mut B) -> Vec<u8> {
    (0..PAGE_SIZE)
        .map(|offset| bus.read(PAGE_BASE + offset as u16))
        .collect()
}

/// Ask a held page whether the byte at `addr` was lit. `None` when that feed does not
/// exist yet; an address off the page is answered as dark, which is what the domain
/// folds too.
fn ask(held: &RefCell<Option<Screen>>, addr: u16) -> Option<bool> {
    held.borrow()
        .as_ref()
        .map(|screen| is_hires_address(addr) && screen.byte_at(addr) != 0)
}

/// The boundary page's byte at `addr`: `None` when there is no boundary feed yet or
/// the address is off the page.
fn boundary_byte_at(addr: u16) -> Option<u8> {
    BOUNDARY.with(|held| {
        held.borrow()
            .as_ref()
            .and_then(|screen| is_hires_address(addr).then(|| screen.byte_at(addr)))
    })
}

fn enable() {
    ENABLED.with(|e| e.set(true));
    LOG.with(|l| l.borrow_mut().clear());
    BOUNDARY.with(|b| *b.borrow_mut() = None);
    SEGMENT.with(|s| *s.borrow_mut() = None);
    SEGMENT_ENTRIES.with(|n| n.set(0));
    SCAN_ENTRIES.with(|n| n.set(0));
}

fn disable() {
    ENABLED.with(|e| e.set(false));
}

/// Start a frame: its page becomes the boundary feed.
fn begin_frame(page: &[u8]) -> u32 {
    let digest = page_digest_of(page);
    if !ENABLED.with(|e| e.get()) {
        return digest;
    }
    BOUNDARY.with(|b| *b.borrow_mut() = Screen::from_page(page));
    SEGMENT.with(|s| *s.borrow_mut() = None);
    digest
}

/// `jsr $4ABE` — the para segment's entry page.
pub(crate) fn segment_entry<B: Bus>(bus: &mut B) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let page = page_bytes(bus);
    SEGMENT.with(|s| *s.borrow_mut() = Screen::from_page(&page));
    SEGMENT_ENTRIES.with(|n| n.set(n.get() + 1));
}

/// `jsr $4CE6` — the machine's own count of gates that opened.
pub(crate) fn note_scan() {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    SCAN_ENTRIES.with(|n| n.set(n.get() + 1));
}

/// Take this frame's readings out of the hook (the ride drains once per frame).
fn drain() -> Vec<ParaGateCall> {
    LOG.with(|l| l.take())
}

fn take_segment_entries() -> u32 {
    SEGMENT_ENTRIES.with(|n| n.replace(0))
}

fn take_scan_entries() -> u32 {
    SCAN_ENTRIES.with(|n| n.replace(0))
}

/// One `$4C8E` gate, at the moment its `BEQ` answered. `opened` is `!Z` from the
/// `LDA ($76),Y` that has just run.
pub(crate) fn note_gate<B: Bus>(c: &Cpu, bus: &mut B, opened: bool) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    assert_eq!(
        bus.read(LEG_LATCH_ZP),
        0x00,
        "a `$4C8E` gate ran with $7E set: the census hook is standing in the erase leg, \
         which has no compare on any path"
    );
    let column = c.y;
    assert_eq!(
        column,
        bus.read(COLUMN_ZP),
        "Y at the gate is not $7B, so the drawer's column latch moved from under the census"
    );
    let ptr = (u16::from(bus.read(ADDR_HI_ZP)) << 8) | u16::from(bus.read(ADDR_LO_ZP));
    let addr = ptr.wrapping_add(u16::from(column));
    let on_page = is_hires_address(addr);
    // Read back the byte only where the page carries it: off-page the address can
    // land on a soft switch, and the domain has no answer there either.
    let byte = on_page.then(|| bus.read(addr));
    if let Some(value) = byte {
        assert_eq!(
            opened,
            value != 0,
            "the zero flag at ${addr:04X} disagreed with the byte there: the census reads \
             the page at a different moment than the machine's `LDA ($76),Y` does"
        );
    }
    let page = page_bytes(bus);
    let digest = page_digest_of(&page);
    let draw_status = bus.read(DRAW_STATUS_ZP);
    let old_status = bus.read(OLD_STATUS_ZP);
    let draw_row = bus.read(DRAW_ROW_ZP);
    let old_row = bus.read(OLD_ROW_ZP);
    // The writes this record's own legs made at this byte, if any. The erase leg
    // writes its whole band; the drawer's head rows are the band minus the four
    // gated tail stores.
    let (erase_masks, erase_offset) = leg_art(old_status);
    let (draw_masks, draw_offset) = leg_art(draw_status);
    let own_erase_mask = if old_status == 0 {
        None
    } else {
        mask_written_at(
            erase_masks,
            old_row.wrapping_add(erase_offset),
            column,
            addr,
        )
    };
    let head_rows = draw_masks.len() - PARA_PROBE_STORES;
    let own_head_mask = mask_written_at(
        &draw_masks[..head_rows],
        draw_row.wrapping_add(draw_offset),
        column,
        addr,
    );
    let boundary_byte = boundary_byte_at(addr);
    let open_at_boundary = boundary_byte.is_some_and(|value| value != 0);
    let call = ParaGateCall {
        frame: 0,
        slot: bus.read(SLOT_ZP),
        addr,
        column,
        draw_status,
        old_status,
        draw_row,
        old_row,
        on_page,
        byte,
        boundary_byte,
        digest,
        boundary_digest: 0,
        opened,
        open_at_boundary,
        open_at_segment: SEGMENT.with(|held| ask(held, addr)),
        own_erase_mask,
        own_head_mask,
    };
    LOG.with(|l| l.borrow_mut().push(call));
}

/// The ride's numbers. Every count is a census, not a tolerance: the witness asserts
/// the two sides agree reading for reading, and these say what was agreed about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Census {
    /// Frames ridden.
    pub frames: u32,
    /// Entries into `$4ABE`. A record that draws asks four readings per entry, so
    /// this is what makes `calls` readable.
    pub segment_entries: u32,
    /// Every `$4C8E` reading the machine took.
    pub calls: u32,
    /// ... of which the byte was lit, i.e. how many ran `jsr $4CE6`.
    pub opened: u32,
    /// Readings whose address this page does not carry.
    pub off_page: u32,
    /// Entries into `$4CE6` counted at the routine itself: must equal `opened`.
    pub scans: u32,
    /// Readings on a page already moved since the frame boundary.
    pub on_a_moved_page: u32,
    /// Readings a **frame-boundary** feed gets wrong.
    pub stale_flips: u32,
    /// ... the machine opened and the boundary feed would have missed.
    pub lost_opens: u32,
    /// ... the machine left shut and the boundary feed would have opened.
    pub phantom_opens: u32,
    /// Bill rows the `$4ABE` entry page already agrees with: moved before the segment.
    pub flipped_before_segment: u32,
    /// Bill rows this record's own erase leg accounts for by the XOR law.
    pub flipped_by_own_erase_leg: u32,
    /// Bill rows this drawer's own head rows account for by the XOR law.
    pub flipped_by_own_head_rows: u32,
    /// Bill rows neither feed nor own write accounts for.
    pub flipped_earlier_record: u32,
    /// Bill rows where the drawer erased and redrew on the **same** row, so the erase
    /// leg covered the byte without the record having moved. The falling case is the
    /// one P77m described; this says how much of the bill is the still case instead.
    pub flips_same_row: u32,
    /// Readings the domain folded (cumulative, from its own probe).
    pub domain_calls: u32,
    /// ... of which the domain read a lit byte.
    pub domain_opened: u32,
    /// ... whose address the domain's page did not carry.
    pub domain_off_page: u32,
    /// The machine-side fold over every reading, as the domain folded it. Equal to
    /// the domain's `fold` per frame, which is the witness.
    pub fold: u32,
    /// The same stream folded from the **frame-boundary** page — what a once-per-frame
    /// feed would have handed over. It must differ from [`Census::fold`] as often as
    /// the bill says, or the witness would be measuring nothing.
    pub stale_fold: u32,
}

impl Census {
    fn absorb(&mut self, other: &Self) {
        self.frames += other.frames;
        self.segment_entries += other.segment_entries;
        self.calls += other.calls;
        self.opened += other.opened;
        self.off_page += other.off_page;
        self.scans += other.scans;
        self.on_a_moved_page += other.on_a_moved_page;
        self.stale_flips += other.stale_flips;
        self.lost_opens += other.lost_opens;
        self.phantom_opens += other.phantom_opens;
        self.flipped_before_segment += other.flipped_before_segment;
        self.flipped_by_own_erase_leg += other.flipped_by_own_erase_leg;
        self.flipped_by_own_head_rows += other.flipped_by_own_head_rows;
        self.flipped_earlier_record += other.flipped_earlier_record;
        self.flips_same_row += other.flips_same_row;
        self.domain_calls += other.domain_calls;
        self.domain_opened += other.domain_opened;
        self.domain_off_page += other.domain_off_page;
        // Folds do not add; a sum of rides keeps the last ride's, which is enough for
        // the "a stale feed folds apart" claim because the witness checks it per ride.
        self.fold = other.fold;
        self.stale_fold = other.stale_fold;
    }
}

/// Fold a machine-side reading the way [`Screen::para_sprite_pass_probed`] folds its
/// own.
fn machine_fold(prev: u32, call: &ParaGateCall) -> u32 {
    para_gate_fold(prev, call.addr, call.opened, call.digest)
}

/// One `Game`-driven natural ride with the census on, byte-exact at every frame
/// boundary the way P77t's rides are.
///
/// The returned [`Census::stale_fold`] is the fold the **same readings** would have
/// produced on a frame-boundary feed — the counterfactual witness, not a tolerance.
fn ride(seed: u32, wave: bool) -> (Census, Vec<ParaGateCall>) {
    enable();
    let mut m = boot_quiet_game(seed);
    m.poke(0x42e4, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(0x42e5, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
    if wave {
        seed_bomber_wave(&mut m);
    }
    let mut screen = Screen::from_page(&page_of(&m)).expect("a page-sized buffer");
    screen.arm_para_gate_probe();
    let mut game = Game::new(m.domain_snapshot(), screen);
    let mut census = Census::default();
    let mut calls = Vec::new();
    let mut fold = 0u32;
    let mut stale_fold = 0u32;

    for frame in 0..FRAME_CAP {
        let boundary_digest = begin_frame(&page_of(&m));
        game.tick(quiet_input());
        let pc = m.run_frame(400_000);
        census.frames = frame + 1;
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {seed} wave={wave} frame {frame}: the Game-driven page left the machine's"
        );
        census.segment_entries += take_segment_entries();
        census.scans += take_scan_entries();
        for mut call in drain() {
            call.frame = u64::from(frame);
            call.boundary_digest = boundary_digest;
            census.calls += 1;
            census.opened += u32::from(call.opened);
            census.off_page += u32::from(!call.on_page);
            census.on_a_moved_page += u32::from(call.digest != boundary_digest);
            fold = machine_fold(fold, &call);
            stale_fold = para_gate_fold(
                stale_fold,
                call.addr,
                call.open_at_boundary,
                boundary_digest,
            );
            assert_ne!(
                call.draw_status, 0,
                "seed {seed} wave={wave} frame {frame}: a `$4C8E` gate ran with $79 clear, so \
                 the drawer ran where the machine runs `delay_168` instead"
            );
            if call.own_erase_mask.is_some() {
                assert_ne!(
                    call.old_status, 0,
                    "seed {seed} wave={wave} frame {frame}: an erase-leg mask was claimed at \
                     ${:04X} while $7A was clear, so no erase leg could have run",
                    call.addr
                );
            }
            if call.stale_flip() {
                census.stale_flips += 1;
                census.flips_same_row += u32::from(call.draw_row == call.old_row);
                if call.opened {
                    census.lost_opens += 1;
                } else {
                    census.phantom_opens += 1;
                }
                match call.flipped_by() {
                    ParaFlipCause::BeforeSegment => census.flipped_before_segment += 1,
                    ParaFlipCause::OwnEraseLeg => census.flipped_by_own_erase_leg += 1,
                    ParaFlipCause::OwnHeadRows => census.flipped_by_own_head_rows += 1,
                    ParaFlipCause::EarlierRecord => census.flipped_earlier_record += 1,
                }
            }
            calls.push(call);
        }
        let probe = game.page().para_gate_probe();
        assert!(
            probe.armed,
            "the ride forgot to arm its para gate probe, so it measured nothing"
        );
        assert_eq!(
            (probe.calls, probe.opened, probe.off_page, probe.fold),
            (census.calls, census.opened, census.off_page, fold),
            "seed {seed} wave={wave} frame {frame}: the domain's para-gate stream left the \
             machine's — a different reading count, answer, off-page count, or page under \
             some reading"
        );
        assert_eq!(
            census.scans, census.opened,
            "seed {seed} wave={wave} frame {frame}: the machine entered `$4CE6` a different \
             number of times than the gates that opened, so the census is not standing where \
             the `JSR $4CE6` is"
        );
        census.domain_calls = probe.calls;
        census.domain_opened = probe.opened;
        census.domain_off_page = probe.off_page;
        if pc != MAIN {
            break;
        }
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty()
                || diffs == vec!["restart_pending: domain=true machine=false".to_string()],
            "seed {seed} wave={wave} frame {frame}: the state family opened: {diffs:?}"
        );
    }
    census.stale_fold = stale_fold;
    census.fold = fold;
    disable();
    (census, calls)
}

/// The sixteen rides' counts, measured. Each is a reading of a deterministic ride, so
/// the witness asserts them exactly: a change means the machine, the domain's order,
/// or the harness moved.
const PIN_FRAMES: u32 = 7_482;
/// `$4ABE` entries: one per ridden frame, plus the boot frame's, sixteen rides' worth.
const PIN_SEGMENT_ENTRIES: u32 = 7_498;
/// Gated readings — four per draw pass that reached the page.
const PIN_CALLS: u32 = 26_016;
/// ... of which the byte was lit, so the machine ran `jsr $4CE6` this many times in
/// 7,482 frames. Natural play presses this gate almost never; the number is the
/// finding, not a shortfall of the harness (the scan-entry count agrees).
const PIN_OPENED: u32 = 2;
/// Readings whose address left the page. Zero: the stop-row latch caps the drawer
/// below the row where the tail table runs out, exactly as P77m's note claimed.
const PIN_OFF_PAGE: u32 = 0;
/// Entries into `$4CE6` counted at the routine: must equal [`PIN_OPENED`].
const PIN_SCANS: u32 = 2;
/// Readings on a page already moved since the frame boundary — **all** of them.
/// Inside a frame the page is never settled.
const PIN_ON_A_MOVED_PAGE: u32 = 26_016;
/// Answers a frame-boundary feed gets wrong, out of 26,016.
const PIN_STALE_FLIPS: u32 = 18_828;
/// **Zero**: a stale feed never *missed* an opening on these rides.
const PIN_LOST_OPENS: u32 = 0;
/// All of the bill: the boundary page held a lit byte where the machine read dark.
const PIN_PHANTOM_OPENS: u32 = 18_828;
/// Bill rows the `$4ABE` entry page already agreed about. Zero: within the segment,
/// not before it, is where the page moves under a para gate.
const PIN_FLIPPED_BEFORE_SEGMENT: u32 = 0;
/// **Every** bill row. The drawer's own `$4B7A` erase leg cleared the byte its own
/// `$4C8E` gate then read, and the XOR law accounts for the byte exactly.
const PIN_FLIPPED_BY_OWN_ERASE_LEG: u32 = 18_828;
/// Bill rows the drawer's own head rows account for. Zero on these rides.
const PIN_FLIPPED_BY_OWN_HEAD_ROWS: u32 = 0;
/// Bill rows neither feed nor either own write accounts for. Zero.
const PIN_FLIPPED_EARLIER_RECORD: u32 = 0;
/// Bill rows where the erase leg and the draw leg started on the same row.
const PIN_FLIPS_SAME_ROW: u32 = 0;

/// The freshness witness, on sixteen natural rides: **on every `$4C8E` reading the
/// domain folded the same page the machine read.**
///
/// The comparison is on every reading, opened or not — unlike P80a's shrapnel census
/// there is no status compare here that lets one side ask a question the other skips.
/// Eight of the sixteen rides (the seeded bomber wave) end before any paratrooper is
/// drawn and contribute readings only through their segment entries; the eight quiet
/// rides carry the fold, and the per-ride lines say which is which.
#[test]
fn the_para_gate_reads_the_page_the_domain_handed_it_on_every_natural_ride() {
    let mut total = Census::default();
    for seed in 0..8u32 {
        for wave in [false, true] {
            let (census, calls) = ride(seed, wave);
            println!(
                "seed {seed} wave={wave}: frames={} entries={} calls={} opened={} off={} \
                 scans={} moved={} flips={} lost={} phantom={} before={} ownErase={} \
                 ownHead={} earlier={} sameRow={} domain={}/{}/{}",
                census.frames,
                census.segment_entries,
                census.calls,
                census.opened,
                census.off_page,
                census.scans,
                census.on_a_moved_page,
                census.stale_flips,
                census.lost_opens,
                census.phantom_opens,
                census.flipped_before_segment,
                census.flipped_by_own_erase_leg,
                census.flipped_by_own_head_rows,
                census.flipped_earlier_record,
                census.flips_same_row,
                census.domain_calls,
                census.domain_opened,
                census.domain_off_page,
            );
            let rows: Vec<u8> = calls.iter().map(|call| call.draw_row).collect();
            let opened: Vec<String> = calls
                .iter()
                .filter(|call| call.opened)
                .map(|call| {
                    format!(
                        "f{} slot {} ${:04X} row {} col {}",
                        call.frame, call.slot, call.addr, call.draw_row, call.column
                    )
                })
                .collect();
            println!(
                "    drawn rows {}..={} ; gates that opened: {opened:?}",
                rows.iter().min().copied().unwrap_or(0),
                rows.iter().max().copied().unwrap_or(0),
            );
            if census.calls > 0 {
                assert_ne!(
                    census.fold, census.stale_fold,
                    "seed {seed} wave={wave}: the frame-boundary feed folded a stream identical \
                     to the live page's, so this witness could not tell the two feeds apart"
                );
            }
            total.absorb(&census);
        }
    }
    let measured = Census {
        fold: 0,
        stale_fold: 0,
        ..total
    };
    assert_eq!(
        measured,
        Census {
            frames: PIN_FRAMES,
            segment_entries: PIN_SEGMENT_ENTRIES,
            calls: PIN_CALLS,
            opened: PIN_OPENED,
            off_page: PIN_OFF_PAGE,
            scans: PIN_SCANS,
            on_a_moved_page: PIN_ON_A_MOVED_PAGE,
            stale_flips: PIN_STALE_FLIPS,
            lost_opens: PIN_LOST_OPENS,
            phantom_opens: PIN_PHANTOM_OPENS,
            flipped_before_segment: PIN_FLIPPED_BEFORE_SEGMENT,
            flipped_by_own_erase_leg: PIN_FLIPPED_BY_OWN_ERASE_LEG,
            flipped_by_own_head_rows: PIN_FLIPPED_BY_OWN_HEAD_ROWS,
            flipped_earlier_record: PIN_FLIPPED_EARLIER_RECORD,
            flips_same_row: PIN_FLIPS_SAME_ROW,
            domain_calls: PIN_CALLS,
            domain_opened: PIN_OPENED,
            domain_off_page: PIN_OFF_PAGE,
            ..Census::default()
        },
        "the `$4C8E` freshness census moved — every one of these numbers is a measured reading \
         of the sixteen rides, so a change means the machine, the domain's order, or the \
         harness moved"
    );
    assert!(
        total.calls > 0 && total.stale_flips > 0,
        "the census measured a still life, so it would not notice a once-per-frame page: \
         {total:?}"
    );
    assert_eq!(
        total.scans, total.opened,
        "the gates that opened are not the machine's `JSR $4CE6` count: {total:?}"
    );
    assert_eq!(
        total.flipped_by_own_erase_leg, total.stale_flips,
        "the drawer's own erase leg no longer explains the whole bill, so the classes in \
         [`ParaFlipCause`] need a new member rather than a new number: {total:?}"
    );
    assert_eq!(
        total.lost_opens + total.phantom_opens,
        total.stale_flips,
        "a flip went undirected: {total:?}"
    );
    assert_eq!(
        total.off_page, total.domain_off_page,
        "the two sides disagreed about how many readings fell off the page: {total:?}"
    );
}

/// The classification rule itself, pinned apart from any ride: which feed already
/// agrees bounds how far back the mover was, and the XOR law reads a write back out
/// of the byte it left.
#[test]
fn the_para_flip_classes_are_decided_by_the_two_feeds_and_the_xor_law() {
    let addr = line_address_raw(104).wrapping_add(10);
    let call = ParaGateCall {
        frame: 0,
        slot: 2,
        addr,
        column: 10,
        draw_status: 0x7f,
        old_status: 0x7f,
        draw_row: 102,
        old_row: 100,
        on_page: true,
        byte: Some(0x00),
        boundary_byte: Some(0x1c),
        digest: 1,
        boundary_digest: 2,
        opened: false,
        open_at_boundary: true,
        open_at_segment: Some(false),
        own_erase_mask: Some(PARA_CHUTE_MASKS[0]),
        own_head_mask: Some(PARA_CHUTE_MASKS[7]),
    };
    assert!(call.stale_flip());
    assert_eq!(
        call.flipped_by(),
        ParaFlipCause::BeforeSegment,
        "a segment-entry feed that already agrees bounds the mover before `$4ABE`"
    );

    let mut no_segment = ParaGateCall {
        open_at_segment: None,
        ..call
    };
    assert_eq!(
        no_segment.flipped_by(),
        ParaFlipCause::OwnEraseLeg,
        "the boundary byte 0x1c XOR the erase leg's 0x1c is the 0x00 the machine read"
    );
    no_segment.own_erase_mask = None;
    assert_eq!(
        no_segment.flipped_by(),
        ParaFlipCause::OwnHeadRows,
        "the head rows wrote 0x1c here, which turns the same byte into 0x00"
    );
    no_segment.own_head_mask = Some(0x01);
    assert_eq!(
        no_segment.flipped_by(),
        ParaFlipCause::EarlierRecord,
        "a mask that does not explain the byte is not allowed to claim it"
    );
    no_segment.own_head_mask = None;
    no_segment.boundary_byte = None;
    assert_eq!(
        no_segment.flipped_by(),
        ParaFlipCause::EarlierRecord,
        "without a boundary byte the law cannot be asked at all"
    );
}

/// The XOR law's other half: which byte belongs to which of this record's writes.
/// The four gated stores are excluded from the head band by construction, the two
/// legs start on different rows, and an address off the page matches nothing.
#[test]
fn this_records_own_writes_are_read_back_from_the_band_they_covered() {
    let column = 10u8;
    let at = |row: u8| line_address_raw(row).wrapping_add(u16::from(column));
    let chute_head = &PARA_CHUTE_MASKS[..PARA_CHUTE_MASKS.len() - PARA_PROBE_STORES];
    // Chute leg at row 100: head rows 100-105, gated tail 106-109.
    assert_eq!(
        mask_written_at(chute_head, 100, column, at(104)),
        Some(PARA_CHUTE_MASKS[4]),
        "the head band covers row 104 with its fifth mask"
    );
    assert_eq!(
        mask_written_at(chute_head, 100, column, at(106)),
        None,
        "a gated store's byte is not a head row's byte"
    );
    assert_eq!(
        mask_written_at(&PARA_CHUTE_MASKS, 100, column, at(109)),
        Some(PARA_CHUTE_MASKS[9]),
        "the erase leg's band runs the whole ten rows"
    );
    // Body leg at the same record: PARA_BODY_ROW_OFFSET rows lower, six rows deep.
    let body_head = &PARA_BODY_MASKS[..PARA_BODY_MASKS.len() - PARA_PROBE_STORES];
    assert_eq!(
        mask_written_at(body_head, 104, column, at(104)),
        Some(PARA_BODY_MASKS[0]),
        "the body leg's head is its own first two rows"
    );
    assert_eq!(
        mask_written_at(body_head, 104, column, at(106)),
        None,
        "and its tail starts two rows lower"
    );
    assert_eq!(
        mask_written_at(&PARA_BODY_MASKS, 104, column, at(103)),
        None,
        "the body leg never touches the row above its own"
    );
    // Aliasing guards: another column, and an address off the page.
    assert_eq!(
        mask_written_at(&PARA_CHUTE_MASKS, 100, column, at(100) + 1),
        None,
        "the band is one column wide"
    );
    assert_eq!(
        mask_written_at(&PARA_CHUTE_MASKS, 0, 0, 0x1fff),
        None,
        "an address off the page belongs to no write this census can claim"
    );
}
