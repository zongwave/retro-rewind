//! P110a: **which page did the shell probe `$5F70` read?** — the per-reading
//! freshness census on the last named page reader whose read moment had only ever
//! been measured from outside the routine.
//!
//! P68a proved the probe is a live path in natural play (662,891 calls) and P72b
//! pinned its **address** law call by call. P71 ran the staleness question from the
//! *caller's* side: it captured the byte at the gate and compared it with the page as
//! the call began, and found the probe does read a byte its entry snapshot no longer
//! agrees with. That is the right shape but the wrong vantage — P71 could say *that*
//! the entry page was stale, not what the domain's own frame does about it, because
//! its domain side was fed the answer rather than computing it
//! ([`FrameFeed::Resolver`] in the domain's words).
//!
//! Since P77 the frame owns the page, so the same question can be asked the way P80a
//! asked it for the shrapnel gate and P91a for the para gates: **fold the reading
//! stream on both sides and require the folds equal**. The machine side stands at
//! `$5F70` after `and ($76),Y` has run and before the `BEQ` answers, which yields the
//! address, the answer and a digest of the 8 KiB page at the instant of the read
//! ([`page_digest_of`]). The domain side folds inside its own routine, at the only
//! place the reading and the page it was answered from are both in hand
//! ([`sabotage_domain::Screen::shell_probe_pixel`] →
//! [`sabotage_domain::ShellProbe`]). Equal folds mean the two sides asked **the same
//! readings of the same page in the same order** — the freshness claim, which equal
//! frame-boundary pages cannot make.
//!
//! # Why the ordering inside this routine is decidable
//!
//! The probe sits between the routine's own two paint strokes: `$5ECA` erases the
//! record's entry pixel before its step loop, `$5F9B` draws a survivor's exit pixel
//! after it, slot by slot in `$42F5` order. Nothing else writes the page while
//! `$5EAC` runs — the other drawers are earlier in the frame body. So the movers are
//! enumerable and the hooks **record** them rather than inferring them: every erase
//! and every draw logs `(slot, address, mask)`, and a reading whose byte disagrees
//! with a held page must be explained by the XOR of the recorded paints at that
//! address between the two moments. An unexplained row is a bug in this file or in
//! the frame model, not a tolerance.
//!
//! # What a stale feed would have cost
//!
//! The frame-boundary page is held and asked the same question, the way P80a and
//! P91a hold theirs: where it disagrees is the staleness bill for a once-per-frame
//! feed, in both directions (a shot the gate would have missed, a hit it would have
//! invented), and the counterfactual fold over it must separate from the live fold or
//! the witness is measuring nothing. A second held page — the `$5EAC` **entry** page —
//! splits the bill into "moved before the shell segment" (some other drawer's work in
//! the same frame) and "moved inside it" (a shell paint), which is the part P71 could
//! not separate.
//!
//! # What this does not prove
//!
//! * **Not the open branch's contents.** What the machine does once a gate opens is
//!   `domain_shell_chain_tests`' and `domain_shell_chain_feed_tests'`; here the
//!   openings are only counted and cross-checked against the machine's own
//!   `JSR $5F7D` executions, which must be exactly as numerous.
//! * **Nothing past the first death**, and no restart: each ride stops when `pc`
//!   leaves [`MAIN`].
//! * **Not that the fold is a checksum.** A 32-bit collision loosens the witness; it
//!   cannot make a wrong stream look right, and a disagreement is meant to fail and be
//!   diffed byte by byte.
//! * **Only the shell's own reader.** The shrapnel gate (P80a), the para gates (P91a)
//!   and the bomb's `$81` (P78b) are separate streams with separate tags and separate
//!   timings.

use crate::domain_ground_band_tests::page_of;
use crate::domain_survival_bot_tests::{decide, start_a_bot_ride, BotView};
use crate::domain_tick_frame_tests::diff_fields;
use crate::domain_tick_frame_tests::tick_on_record;
use crate::{KEYLOOP, MAIN};
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use sabotage_domain::{is_hires_address, page_digest_of, shell_probe_fold, Screen};
use std::cell::{Cell, RefCell};

/// HIRES page: what every feed here digests or asks.
const PAGE_BASE: u16 = 0x2000;
const PAGE_SIZE: usize = 0x2000;
/// `$76:$77`: the probe's page pointer, plus `Y` = the `$4EDE,x` column byte.
const ADDR_LO_ZP: u16 = 0x0076;
const ADDR_HI_ZP: u16 = 0x0077;
/// `$78`: the shell record the slot loop is holding.
const SLOT_ZP: u16 = 0x0078;
/// `$7D`/`$7F`: the step's integer x and y (the probe's own arguments).
const X_HI_ZP: u16 = 0x007D;
const Y_HI_ZP: u16 = 0x007F;
/// `$4FF6,x`: the nose mask, indexed by the same x the column table was.
const NOSE_MASK_TABLE: u16 = 0x4FF6;
/// How long a ride may run before the harness calls it a hang. The rides stop at
/// their first death well inside this.
const FRAME_CAP: u32 = 400;
/// Ride seeds: four policies over four opening seeds, the way the survival family
/// seeds its rides.
const RIDE_SEEDS: [u16; 4] = [0x11_22, 0x33_44, 0x55_66, 0x77_88];

/// One of the routine's two one-pixel XOR strokes, as the machine ran it.
#[derive(Clone, Copy, Debug)]
pub struct ShellPaint {
    /// `$78`: whose pixel this was.
    pub slot: u8,
    /// The page byte the stroke toggled.
    pub addr: u16,
    /// `$4FF6,x`: the bit it toggled inside that byte.
    pub mask: u8,
    /// `true` for the entry erase `$5ECA`, `false` for the survivor's draw `$5F9B`.
    pub erase: bool,
}

/// One `$5F70` reading as the machine took it, plus the same question asked of the
/// frame-boundary page.
#[derive(Clone, Copy, Debug)]
pub struct ProbeReading {
    /// Frame index, stamped by the ride when it drains the hook.
    pub frame: u64,
    /// `$78` at the reading.
    pub slot: u8,
    /// `$76:$77 + Y`: the byte the probe read.
    pub addr: u16,
    /// `Y` at the reading: the `$4EDE,x` column byte.
    pub column: u8,
    /// `$4FF6,x`: the nose mask the `AND` used.
    pub mask: u8,
    /// `$7D`/`$7F`: the step's integer position, for the readable failure line.
    pub x_hi: u8,
    pub y_hi: u8,
    /// Whether the address is one the domain page carries.
    pub on_page: bool,
    /// The byte the `AND` consumed. `None` off-page.
    pub byte: Option<u8>,
    /// The same byte on this frame's boundary page.
    pub boundary_byte: Option<u8>,
    /// The same byte on the `$5EAC` entry page. `None` off-page or when the routine
    /// was never entered that frame.
    pub entry_byte: Option<u8>,
    /// Digest of the machine's page **at** the reading.
    pub digest: u32,
    /// Digest of this frame's boundary page.
    pub boundary_digest: u32,
    /// The machine's answer: the `AND` left a non-zero accumulator.
    pub opened: bool,
    /// Same question, frame-boundary page.
    pub open_at_boundary: bool,
    /// Same question, `$5EAC` entry page. `None` when the routine was never entered
    /// that frame, which would make the class meaningless.
    pub open_at_entry: Option<bool>,
}

impl ProbeReading {
    /// A frame-boundary feed gets this reading **wrong**.
    #[must_use]
    pub fn stale_flip(&self) -> bool {
        self.open_at_boundary != self.opened
    }
}

/// Who moved the byte a boundary feed got wrong. Ordered: a feed closer to the read
/// that already agrees bounds how far back the mover was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeFlipCause {
    /// Work before the `$5EAC` entry (the para/bomb/flier/gun drawers earlier in the
    /// frame body) moved it: the entry feed already agrees with the machine.
    BeforeSegment,
    /// This record's own `$5ECA` entry erase moved it, and the XOR law says so.
    OwnErasePass,
    /// Inside the segment, and some **other** slot's erase or draw moved it: this is
    /// the inter-slot ordering P71 could only count, not name.
    EarlierSlotPaint,
    /// Inside the segment, but the recorded paints do not add up to the difference.
    Unexplained,
}

/// One hook event, in program order: a paint stroke or a reading. Order is what makes
/// the attribution a check instead of a guess, so the two kinds share a log.
#[derive(Clone, Copy, Debug)]
enum Event {
    /// `jsr $5EAC`: everything before this belongs to other drawers, and the XOR law
    /// below starts here — it compares against the **entry** page, never the frame
    /// boundary, because the boundary page can already differ by a dozen bytes nobody
    /// here wrote.
    SegmentEntry,
    Paint(ShellPaint),
    Read(ProbeReading),
}

thread_local! {
    /// Off by default: the reading hook digests 8 KiB, which no byte-exact witness
    /// may pay. Only this module's tests turn it on, per test thread.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static BOUNDARY: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static ENTRY: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static LOG: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
    /// Entries into `$5EAC`, drained with the log.
    static SEGMENT_ENTRIES: Cell<u32> = const { Cell::new(0) };
    /// Executions of the `JSR $5F7D` the open gate reaches: an independent count of
    /// the openings, from the other side of the branch.
    static PARA_LEGS: Cell<u32> = const { Cell::new(0) };
}

fn page_bytes<B: Bus>(bus: &mut B) -> Vec<u8> {
    (0..PAGE_SIZE)
        .map(|offset| bus.read(PAGE_BASE + offset as u16))
        .collect()
}

fn enable() {
    ENABLED.with(|e| e.set(true));
    LOG.with(|l| l.borrow_mut().clear());
    BOUNDARY.with(|b| *b.borrow_mut() = None);
    ENTRY.with(|s| *s.borrow_mut() = None);
    SEGMENT_ENTRIES.with(|n| n.set(0));
    PARA_LEGS.with(|n| n.set(0));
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
    ENTRY.with(|s| *s.borrow_mut() = None);
    digest
}

/// `jsr $5EAC` — the shell segment's entry page.
pub(crate) fn note_segment_entry<B: Bus>(bus: &mut B) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let page = page_bytes(bus);
    ENTRY.with(|s| *s.borrow_mut() = Screen::from_page(&page));
    SEGMENT_ENTRIES.with(|n| n.set(n.get() + 1));
    LOG.with(|l| l.borrow_mut().push(Event::SegmentEntry));
}

/// The `$5F7D` the open gate jumps to — counted so the census cannot be standing
/// somewhere the machine does not branch.
pub(crate) fn note_para_test() {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    PARA_LEGS.with(|n| n.set(n.get() + 1));
}

/// The pointer pair plus `Y`, resolved the way `and ($76),Y` resolves it.
fn probe_address<B: Bus>(c: &Cpu, bus: &mut B) -> u16 {
    let ptr = (u16::from(bus.read(ADDR_HI_ZP)) << 8) | u16::from(bus.read(ADDR_LO_ZP));
    ptr.wrapping_add(u16::from(c.y))
}

fn held_byte(held: &RefCell<Option<Screen>>, addr: u16) -> Option<u8> {
    held.borrow()
        .as_ref()
        .and_then(|screen| is_hires_address(addr).then(|| screen.byte_at(addr)))
}

/// Ask a held page the probe's own question — **with the nose mask**, because
/// `and ($76),Y` answers `byte & mask`, not `byte`. (The para census could ask
/// `byte != 0`: its gate reads the whole byte.)
fn held_open(held: &RefCell<Option<Screen>>, addr: u16, mask: u8) -> Option<bool> {
    held_byte(held, addr).map(|byte| byte & mask != 0)
}

/// `$5ECA`: the record's entry pixel is about to be XORed.
pub(crate) fn note_erase<B: Bus>(c: &Cpu, bus: &mut B) {
    note_paint(c, bus, true);
}

/// `$5F9B`: a survivor's exit pixel is about to be XORed.
pub(crate) fn note_draw<B: Bus>(c: &Cpu, bus: &mut B) {
    note_paint(c, bus, false);
}

fn note_paint<B: Bus>(c: &Cpu, bus: &mut B, erase: bool) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let addr = probe_address(c, bus);
    let slot = bus.read(SLOT_ZP);
    LOG.with(|l| {
        l.borrow_mut().push(Event::Paint(ShellPaint {
            slot,
            addr,
            mask: c.a,
            erase,
        }))
    });
}

/// One `$5F70` reading, taken where its `BEQ` answers. `opened` is `!Z` of the
/// `AND` that has just run.
pub(crate) fn note_probe<B: Bus>(c: &Cpu, bus: &mut B, opened: bool) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let addr = probe_address(c, bus);
    let on_page = is_hires_address(addr);
    let byte = on_page.then(|| bus.read(addr));
    let mask = bus.read(NOSE_MASK_TABLE.wrapping_add(u16::from(c.x)));
    if let Some(value) = byte {
        assert_eq!(
            opened,
            value & mask != 0,
            "the flags at ${addr:04X} disagreed with the byte and mask there: the census \
             reads the page at a different moment than the machine's `and ($76),Y` does"
        );
    }
    let reading = ProbeReading {
        frame: 0,
        slot: bus.read(SLOT_ZP),
        addr,
        column: c.y,
        mask,
        x_hi: bus.read(X_HI_ZP),
        y_hi: bus.read(Y_HI_ZP),
        on_page,
        byte,
        boundary_byte: BOUNDARY.with(|held| held_byte(held, addr)),
        entry_byte: ENTRY.with(|held| held_byte(held, addr)),
        digest: page_digest_of(&page_bytes(bus)),
        boundary_digest: 0,
        opened,
        open_at_boundary: BOUNDARY
            .with(|held| held_open(held, addr, mask))
            .unwrap_or(false),
        open_at_entry: ENTRY.with(|held| held_open(held, addr, mask)),
    };
    LOG.with(|l| l.borrow_mut().push(Event::Read(reading)));
}

/// Drain this frame's events (the ride calls this once per frame).
fn drain() -> Vec<Event> {
    LOG.with(|l| l.take())
}

fn take_segment_entries() -> u32 {
    SEGMENT_ENTRIES.with(|n| n.replace(0))
}

fn take_para_tests() -> u32 {
    PARA_LEGS.with(|n| n.replace(0))
}

/// Where this frame's last `$5EAC` entry sits before `index`; the attribution window
/// starts there.
fn segment_start(events: &[Event], index: usize) -> usize {
    events[..index]
        .iter()
        .rposition(|event| matches!(event, Event::SegmentEntry))
        .map_or(0, |found| found + 1)
}

/// The XOR of every recorded shell paint at `addr` between this frame's `$5EAC` entry
/// and the reading at `index`. `None` when nothing was painted there, which is **not**
/// the same answer as a mask of zero: it says there is no mover to ask.
fn paint_xor(events: &[Event], index: usize, addr: u16) -> Option<u8> {
    let mut xor: Option<u8> = None;
    for event in events[segment_start(events, index)..index].iter() {
        if let Event::Paint(paint) = event {
            if paint.addr == addr {
                xor = Some(xor.unwrap_or(0) ^ paint.mask);
            }
        }
    }
    xor
}

/// The slots whose paints sit in that same window at this address.
fn movers(events: &[Event], index: usize, addr: u16) -> Vec<(u8, bool)> {
    let mut out = Vec::new();
    for event in events[segment_start(events, index)..index].iter() {
        if let Event::Paint(paint) = event {
            if paint.addr == addr {
                out.push((paint.slot, paint.erase));
            }
        }
    }
    out
}

/// Who moved the byte, per [`ProbeFlipCause`]. Only meaningful on a flip.
fn flipped_by(events: &[Event], index: usize, reading: &ProbeReading) -> ProbeFlipCause {
    if reading.open_at_entry == Some(reading.opened) {
        return ProbeFlipCause::BeforeSegment;
    }
    let (live, entry) = match (reading.byte, reading.entry_byte) {
        (Some(live), Some(entry)) => (live, entry),
        _ => return ProbeFlipCause::Unexplained,
    };
    let Some(xor) = paint_xor(events, index, reading.addr) else {
        // The entry feed disagreed, yet no shell paint touched this address inside
        // the segment: nobody here moved it, which cannot happen while both feeds are
        // this frame's. Say so rather than hide it.
        return ProbeFlipCause::Unexplained;
    };
    if entry != live ^ xor {
        return ProbeFlipCause::Unexplained;
    }
    let movers = movers(events, index, reading.addr);
    if movers.iter().any(|(slot, _)| *slot != reading.slot) {
        ProbeFlipCause::EarlierSlotPaint
    } else {
        ProbeFlipCause::OwnErasePass
    }
}

/// The census. Every count is a reading, not a tolerance: the witness asserts the two
/// sides agree reading for reading, and these say what was agreed about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProbeCensus {
    /// Frames ridden.
    pub frames: u32,
    /// Entries into `$5EAC`.
    pub segment_entries: u32,
    /// Every `$5F70` reading the machine took.
    pub calls: u32,
    /// ... of which the `AND` came back non-zero.
    pub opened: u32,
    /// Readings whose address this page does not carry.
    pub off_page: u32,
    /// `JSR $5F7D` executions: must equal [`ProbeCensus::opened`].
    pub para_tests: u32,
    /// The routine's own paint strokes, by kind.
    pub erases: u32,
    pub draws: u32,
    /// Readings taken on a page already moved since the frame boundary.
    pub on_a_moved_page: u32,
    /// Readings a frame-boundary feed gets wrong.
    pub stale_flips: u32,
    /// ... the machine opened and the boundary feed would have missed.
    pub lost_opens: u32,
    /// ... the machine left shut and the boundary feed would have opened.
    pub phantom_opens: u32,
    /// Bill rows the `$5EAC` entry page already agrees with.
    pub flipped_before_segment: u32,
    /// Bill rows this record's own entry erase accounts for.
    pub flipped_by_own_erase: u32,
    /// Bill rows another slot's erase or draw accounts for.
    pub flipped_by_other_slot: u32,
    /// Bill rows the recorded paints do not add up to. Must stay zero.
    pub flipped_unexplained: u32,
    /// Readings the domain folded (cumulative, from its own probe).
    pub domain_calls: u32,
    pub domain_opened: u32,
    pub domain_off_page: u32,
    /// The machine-side fold over every reading, as the domain folded it.
    pub fold: u32,
    /// The same stream folded from the frame-boundary page — what a once-per-frame
    /// feed would have handed over. It must separate from [`ProbeCensus::fold`] as
    /// often as the bill says, or the witness would be measuring nothing.
    pub stale_fold: u32,
}

impl ProbeCensus {
    fn absorb(&mut self, other: &Self) {
        self.frames += other.frames;
        self.segment_entries += other.segment_entries;
        self.calls += other.calls;
        self.opened += other.opened;
        self.off_page += other.off_page;
        self.para_tests += other.para_tests;
        self.erases += other.erases;
        self.draws += other.draws;
        self.on_a_moved_page += other.on_a_moved_page;
        self.stale_flips += other.stale_flips;
        self.lost_opens += other.lost_opens;
        self.phantom_opens += other.phantom_opens;
        self.flipped_before_segment += other.flipped_before_segment;
        self.flipped_by_own_erase += other.flipped_by_own_erase;
        self.flipped_by_other_slot += other.flipped_by_other_slot;
        self.flipped_unexplained += other.flipped_unexplained;
        self.domain_calls += other.domain_calls;
        self.domain_opened += other.domain_opened;
        self.domain_off_page += other.domain_off_page;
        // Folds do not add; a sum of rides keeps the last ride's, which is enough for
        // the "a stale feed folds apart" claim because the witness checks it per ride.
        self.fold = other.fold;
        self.stale_fold = other.stale_fold;
    }
}

/// One **bot-driven** natural ride with the census on: the P77t policy (raise/lower
/// the gun on a sweep, fire on its own cadence) steers both sides through one latch,
/// and the ride keeps the two byte-exact the way every other bot ride does.
///
/// The bot rather than a fixed pattern because this census needs *traffic*: shells
/// that cross the sprites other drawers are painting, several shells in the air at
/// once, and a frame body that runs the other drawers too. A fixed key does that only
/// if the gun is aimed, and the gun is aimed by keys (the paddle axis stays parked so
/// the two sides need no paddle timing model).
fn ride(seed: u16) -> (ProbeCensus, Vec<ProbeReading>) {
    enable();
    let (mut m, mut game, mut latch, mut history, _state) = start_a_bot_ride(seed);
    game.arm_shell_probe();
    let mut census = ProbeCensus::default();
    let mut readings = Vec::new();
    let mut fold = 0u32;
    let mut stale_fold = 0u32;

    for frame in 0..FRAME_CAP {
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "seed {seed:#06x} frame {frame}: the two readers disagree about what the policy \
             is allowed to see"
        );
        if let Some(key) = decide(&domain_view, &mut history, latch.frame) {
            m.key_down(key);
            latch.issue(key);
        }
        assert_eq!(
            m.device_readings(),
            latch.input(),
            "seed {seed:#06x} frame {frame}: the device ports did not hand over the byte the \
             latch predicts"
        );
        let input = latch.input();
        let boundary_digest = begin_frame(&page_of(&m));
        tick_on_record(&mut game, input);
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        census.frames = frame + 1;
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {seed:#06x} frame {frame}: the Game-driven page left the machine's"
        );
        census.segment_entries += take_segment_entries();
        census.para_tests += take_para_tests();
        let events = drain();
        for (index, event) in events.iter().enumerate() {
            match event {
                Event::SegmentEntry => {}
                Event::Paint(paint) => {
                    if paint.erase {
                        census.erases += 1;
                    } else {
                        census.draws += 1;
                    }
                }
                Event::Read(reading) => {
                    let mut reading = *reading;
                    reading.frame = u64::from(frame);
                    // The hook is only worth folding if the answer it carries is
                    // the answer the `AND` produced: the `$4FF6,x` mask is one bit,
                    // and that bit against the byte the probe consumed reproduces
                    // the recorded answer. Otherwise the fold could match the
                    // domain's while the hook stood on a different bit.
                    assert_eq!(
                        reading.mask.count_ones(),
                        1,
                        "seed {seed:#06x} frame {frame} slot {}: `$4FF6,{:02X}` handed out \
                         a mask with {} bits set, so this is not the nose mask",
                        reading.slot,
                        reading.x_hi,
                        reading.mask.count_ones(),
                    );
                    if let Some(byte) = reading.byte {
                        assert_eq!(
                            byte & reading.mask != 0,
                            reading.opened,
                            "seed {seed:#06x} frame {frame} slot {} at ($7D:$7F)=({:#04X},\
                             {:#04X}) read ${:04X} (row base + column {:#04X}) as {:#04X} \
                             with mask {:#04X}: that is not answer {}",
                            reading.slot,
                            reading.x_hi,
                            reading.y_hi,
                            reading.addr,
                            reading.column,
                            byte,
                            reading.mask,
                            reading.opened,
                        );
                    }
                    reading.boundary_digest = boundary_digest;
                    census.calls += 1;
                    census.opened += u32::from(reading.opened);
                    census.off_page += u32::from(!reading.on_page);
                    census.on_a_moved_page += u32::from(reading.digest != boundary_digest);
                    fold = shell_probe_fold(fold, reading.addr, reading.opened, reading.digest);
                    stale_fold = shell_probe_fold(
                        stale_fold,
                        reading.addr,
                        reading.open_at_boundary,
                        boundary_digest,
                    );
                    if reading.stale_flip() {
                        census.stale_flips += 1;
                        if reading.opened {
                            census.lost_opens += 1;
                        } else {
                            census.phantom_opens += 1;
                        }
                        match flipped_by(&events, index, &reading) {
                            ProbeFlipCause::BeforeSegment => {
                                census.flipped_before_segment += 1;
                            }
                            ProbeFlipCause::OwnErasePass => census.flipped_by_own_erase += 1,
                            ProbeFlipCause::EarlierSlotPaint => {
                                census.flipped_by_other_slot += 1;
                            }
                            ProbeFlipCause::Unexplained => {
                                panic!(
                                    "seed {seed:#06x} frame {frame} slot {}: no recorded shell \
                                     paint adds up to the ${:04X} byte the probe read ({:#04X}) \
                                     against the boundary page ({:#04X}) and the entry page \
                                     ({:#04X}); the mover list or the frame model is wrong",
                                    reading.slot,
                                    reading.addr,
                                    reading.byte.unwrap_or(0),
                                    reading.boundary_byte.unwrap_or(0),
                                    reading.entry_byte.unwrap_or(0),
                                );
                            }
                        }
                    }
                    readings.push(reading);
                }
            }
        }
        let probe = game.page().shell_probe();
        assert!(
            probe.armed,
            "the ride forgot to arm its shell probe, so it measured nothing"
        );
        assert_eq!(
            (probe.calls, probe.opened, probe.off_page, probe.fold),
            (census.calls, census.opened, census.off_page, fold),
            "seed {seed:#06x} frame {frame}: the domain's shell-probe stream left the \
             machine's — a different reading count, answer, off-page count, or page under some \
             reading"
        );
        assert_eq!(
            census.para_tests, census.opened,
            "seed {seed:#06x} frame {frame}: the machine ran `JSR $5F7D` a different number of \
             times than the gates that opened, so the census is not standing where the branch is"
        );
        census.domain_calls = probe.calls;
        census.domain_opened = probe.opened;
        census.domain_off_page = probe.off_page;
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "seed {seed:#06x} frame {frame}: left MAIN to {pc:#06X}, not the key loop"
            );
            break;
        }
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty()
                || diffs == vec!["restart_pending: domain=true machine=false".to_string()],
            "seed {seed:#06x} frame {frame}: the state family opened: {diffs:?}"
        );
    }
    census.stale_fold = stale_fold;
    census.fold = fold;
    disable();
    (census, readings)
}

/// The rides a witness rides: two seeds, the two with the most gate openings of the
/// four the census prints. Kept to two because the reading hook digests 8 KiB per
/// reading on both sides, and this suite runs debug.
const WITNESS_SEEDS: [u16; 2] = [0x33_44, 0x55_66];

/// Run the rides, print what they were about, and hand back the total.
fn sweep(rides: &[u16]) -> ProbeCensus {
    let mut total = ProbeCensus::default();
    for &seed in rides {
        let (census, readings) = ride(seed);
        eprintln!(
            "seed {seed:#06x}: {} frames, {} `$5EAC` entries, {} readings, {} open, \
             {} erases, {} draws, moved-page {}, stale flips {} (lost {} / phantom {}), \
             causes before-segment {} own-erase {} other-slot {} unexplained {}, off-page {}, \
             samples {}",
            census.frames,
            census.segment_entries,
            census.calls,
            census.opened,
            census.erases,
            census.draws,
            census.on_a_moved_page,
            census.stale_flips,
            census.lost_opens,
            census.phantom_opens,
            census.flipped_before_segment,
            census.flipped_by_own_erase,
            census.flipped_by_other_slot,
            census.flipped_unexplained,
            census.off_page,
            readings.len(),
        );
        total.absorb(&census);
    }
    total
}

/// The whole witness, pinned end to end: every count below is a reading of these two
/// deterministic rides, so a change means the machine, the domain's order inside
/// `$5EAC`, or this harness moved. Fill it from a run, never by arithmetic.
const PIN_CENSUS: ProbeCensus = ProbeCensus {
    frames: 800,
    segment_entries: 802,
    calls: 47_557,
    opened: 15,
    off_page: 0,
    para_tests: 15,
    erases: 6_056,
    draws: 5_860,
    on_a_moved_page: 47_557,
    stale_flips: 163,
    lost_opens: 8,
    phantom_opens: 155,
    flipped_before_segment: 15,
    flipped_by_own_erase: 148,
    flipped_by_other_slot: 0,
    flipped_unexplained: 0,
    domain_calls: 47_557,
    domain_opened: 15,
    domain_off_page: 0,
    fold: 2_005_419_266,
    stale_fold: 3_363_509_675,
};

/// **The claim**: the domain's shell frame reads the same bytes, in the same order,
/// with the same answers as the machine's `$5F70`, reading for reading — not "the
/// pages agree at the frame boundary", which every byte-exact ride already said and
/// which says nothing about the moment inside the frame a collision answer was taken.
///
/// Each frame of [`ride`] asserts the domain's own
/// ([`sabotage_domain::ShellProbe`]) call/answer/off-page counts and its fold equal to
/// the fold of the machine's captured readings, so a mismatch names the frame. The
/// machine's count of `JSR $5F7D` runs is the independent check that the census stands
/// where the open branch actually is.
#[test]
fn the_domain_shell_frame_reads_the_same_page_the_machine_reads_reading_for_reading() {
    let total = sweep(&WITNESS_SEEDS);
    assert_eq!(
        total, PIN_CENSUS,
        "the shell-probe census moved (frames/readings/openings/folds all pinned)"
    );
    assert!(
        total.calls > 20_000 && total.frames > 500,
        "the census must be about a large reading stream, not a token one: {total:?}"
    );
    assert_eq!(
        total.para_tests, total.opened,
        "the machine's own open-branch count must equal the readings the census called open"
    );
    assert_eq!(
        (
            total.domain_calls,
            total.domain_opened,
            total.domain_off_page
        ),
        (total.calls, total.opened, total.off_page),
        "the domain folded a different stream than the machine read"
    );
    assert_eq!(
        total.off_page, 0,
        "a reading off the page would make the fold conditional, which P73a ruled out"
    );
    assert_eq!(
        total.flipped_unexplained, 0,
        "every moved byte must have a named painter: the shell routine has two paint strokes and \
         nothing else writes the page while it runs"
    );
}

/// **The bill**: on these rides *every* reading is taken on a page the frame has
/// already moved, and a once-per-frame feed gets the answer wrong on some of them —
/// inventing openings the machine never had and missing real ones. The counterfactual
/// fold over the boundary page must separate from the live fold by exactly that much,
/// or the witness above would be measuring nothing.
///
/// What the bill is made of is named, not counted blind: the `$5EAC` entry page splits
/// "moved before the shell segment" from "moved inside it", and inside the segment the
/// recorded paints have to add up byte for byte (`entry ^ xor == live`), which is the
/// routine's own XOR law rather than an inference.
#[test]
fn a_frame_boundary_feed_invents_openings_and_misses_real_ones() {
    let total = sweep(&WITNESS_SEEDS);
    assert_eq!(
        total.on_a_moved_page, total.calls,
        "the headline: no reading on these rides sees the page the frame started with"
    );
    assert!(
        total.stale_flips > 100 && total.lost_opens > 5 && total.phantom_opens > 100,
        "a stale feed must cost real openings and invent real ones: {total:?}"
    );
    assert_eq!(
        total.stale_flips,
        total.lost_opens + total.phantom_opens,
        "every flip is one or the other"
    );
    assert_eq!(
        total.stale_flips,
        total.flipped_before_segment
            + total.flipped_by_own_erase
            + total.flipped_by_other_slot
            + total.flipped_unexplained,
        "the causes must cover the bill"
    );
    assert!(
        total.fold != total.stale_fold,
        "live fold {:#010X} must separate from the boundary-feed fold {:#010X}",
        total.fold,
        total.stale_fold
    );
}

/// The `EarlierSlotPaint` class is **empty** on these rides (no two shells shared a
/// probed byte inside one segment), so the discriminator that would name it is pinned
/// by construction here rather than by traffic — the same honesty rule P91a used for
/// its own empty classes.
#[test]
fn the_flip_classes_are_decided_by_the_recorded_paints_and_the_xor_law() {
    let addr: u16 = 0x2A_10;
    let mask: u8 = 0x08;
    let reading = ProbeReading {
        frame: 0,
        slot: 2,
        addr,
        column: 3,
        mask,
        x_hi: 40,
        y_hi: 90,
        on_page: true,
        byte: Some(0x00),
        boundary_byte: Some(0x08),
        entry_byte: Some(0x08),
        digest: 1,
        boundary_digest: 2,
        opened: false,
        open_at_boundary: true,
        open_at_entry: Some(true),
    };
    let paint = |slot: u8, mask: u8| {
        Event::Paint(ShellPaint {
            slot,
            addr,
            mask,
            erase: slot == 2,
        })
    };
    let classify = |paints: &[Event], read: &ProbeReading| {
        let mut events = vec![Event::SegmentEntry];
        events.extend_from_slice(paints);
        events.push(Event::Read(*read));
        let index = events.len() - 1;
        flipped_by(&events, index, read)
    };
    assert_eq!(
        classify(&[paint(2, 0x08)], &reading),
        ProbeFlipCause::OwnErasePass,
        "this record's own `$5ECA` at the byte it then probes, with the XOR law closing \
         (entry 0x08 = live 0x00 ^ mask 0x08): the still-step case a boundary feed cannot see"
    );
    assert_eq!(
        classify(&[], &reading),
        ProbeFlipCause::Unexplained,
        "a byte that moved inside the segment with no paint recorded at it is a bug in this \
         census or in the frame model, and must read as one"
    );
    assert_eq!(
        classify(&[paint(2, 0x30)], &reading),
        ProbeFlipCause::Unexplained,
        "a paint whose mask does not add up to the difference (entry 0x08 vs live 0x00 ^ mask \
         0x30) is not an explanation, even when the slot and the address match"
    );
    assert_eq!(
        classify(&[paint(1, 0x08)], &ProbeReading { slot: 1, ..reading }),
        ProbeFlipCause::OwnErasePass,
        "the class names the owner of the pixel, not its position in the log: slot 1 reading \
         its own erase is the same case"
    );
    assert_eq!(
        classify(&[paint(1, 0x08)], &reading),
        ProbeFlipCause::EarlierSlotPaint,
        "the same pixel belongs to slot 1 while the reading is slot 2's: inter-slot ordering"
    );
    assert_eq!(
        classify(
            &[paint(2, 0x08), paint(1, 0x10)],
            &ProbeReading {
                byte: Some(0x10),
                ..reading
            }
        ),
        ProbeFlipCause::EarlierSlotPaint,
        "two slots' pixels at one byte: the law adds both masks (0x08 ^ 0x10 = 0x18, and entry \
         0x08 = live 0x10 ^ 0x18), and the class is named by the slot that is not the reader's"
    );
    assert_eq!(
        classify(
            &[],
            &ProbeReading {
                open_at_entry: Some(false),
                entry_byte: Some(0x00),
                ..reading
            }
        ),
        ProbeFlipCause::BeforeSegment,
        "if the entry page already answers like the machine, some other drawer moved it and no \
         paint here may claim it"
    );
}

/// The four-ride census with the per-seed lines, for review: it prints what the
/// pinned witness is about without being the thing CI rides.
#[test]
#[ignore = "P110a census print: run with --nocapture to read the per-seed lines"]
fn p110a_census_report() {
    let total = sweep(&RIDE_SEEDS);
    eprintln!("TOTAL: {total:?}");
}
