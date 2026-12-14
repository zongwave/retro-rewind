//! P80a: **which page did the `$5460` shrapnel gate read?** — the freshness
//! census on the gate that reads other people's pixels.
//!
//! P79a pinned this for the bomb drawer, whose merge writes the byte it merged and
//! so can be asked about at its return. The shrapnel gate is the opposite case and
//! the more interesting one: `TestShrapnelColl` (`$5460`) **only reads**, and what
//! it reads is a page that earlier work in the same frame has already repainted —
//! the frame-start erase pass `$52F2` has taken every fragment's old position
//! down, an earlier slot's draw leg `$5362` has merged a new body in, and
//! `do_updates` has been over the same bytes with shells, paras, fliers and the
//! gun's own redraw. P77g demonstrated the consequence on a **built** frame
//! ([`crate::domain_shrapnel_page_frame_tests::an_earlier_erase_closes_a_gate_the_frame_start_snapshot_would_open`]);
//! this module measures it on natural play driven by [`sabotage_domain::Game`].
//!
//! # How the moments are pinned
//!
//! The gate is a **routine boundary** in the semantic path (the `jsr $534D` inside
//! `update_shrapnel`), so unlike P79a's drawer this needs no defusion: the hooks
//! either side of that call see the machine's RAM before it reads, and its carry
//! after it answered.
//!
//! * **The page the gate read** — the machine's 8 KiB at `jsr $534D`, digested with
//!   [`sabotage_domain::page_digest_of`]. The domain digests its own page at the
//!   same point of its own work ([`sabotage_domain::GateProbe`], folded inside
//!   [`Screen::shrapnel_gate`]), so two equal folds mean equal pages under equal
//!   questions in equal order.
//! * **The answer it gave** — `!C` at the return: the machine's own verdict.
//! * **The counterfactual feeds** — the same [`Screen::shrapnel_gate`] formula
//!   asked of three pages from the same frame: the **frame boundary**, the **`$52EE`
//!   entry**, and the page at **this frame's first gate call** (after the
//!   frame-start erase pass, before any later slot has drawn). The gap between
//!   those answers is the bill, and **which** of them already disagrees says who
//!   moved the page.
//!
//! The harness checks itself before it convicts anyone: the formula asked of the
//! machine's **live** page must equal the machine's carry on every call, so the
//! counterfactuals are built on a formula that is answering the question the
//! hardware answered.
//!
//! What this does **not** prove yet is listed on the tests below.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::MAIN;
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use sabotage_domain::{gate_probe_fold, page_digest_of, Game, Screen};
use std::cell::{Cell, RefCell};

/// HIRES page: the only thing this census digests or asks.
const PAGE_BASE: u16 = 0x2000;
const PAGE_SIZE: usize = 0x2000;
/// `$85`: the fragment index the routine is holding.
const SLOT_ZP: u16 = 0x0085;
/// `$76..=$7F`: the ten-byte fragment window the gate ANDs against the page.
const WINDOW_ZP: u16 = 0x0076;
const WINDOW_BYTES: usize = 10;
/// `$5896`: the fourteen fragment status bytes.
const SHR_STATUS: u16 = 0x5896;
/// `$58C0`/`$58CE`: the `old_*` mirror's column and row — where the `$52F2`
/// erase pass just took this fragment down.
const SHR_OLD_XCOL: u16 = 0x58c0;
const SHR_OLD_Y: u16 = 0x58ce;
/// A fragment sprite is five rows tall and two page bytes wide, so two positions
/// share page bytes only when their rows differ by less than five and their
/// columns by at most one.
const SPRITE_ROWS: i16 = 5;
/// `$52EE` scans fourteen fragment slots; the frame-start erase pass erases all
/// of them before any gate runs.
const SHRAPNEL_SLOTS: u16 = 14;

/// Whether a gate window at `(row, col)` shares page bytes with a sprite window
/// at `(other_row, other_col)`.
#[must_use]
fn window_overlaps(row: u8, col: u8, other_row: u8, other_col: u8) -> bool {
    i16::from(row).wrapping_sub(i16::from(other_row)).abs() < SPRITE_ROWS
        && i16::from(col).wrapping_sub(i16::from(other_col)).abs() <= 1
}
/// `$5354`: `CMP #$03` — below this the collision rules are skipped, so the
/// gate's answer is read by nobody. The domain mirrors that short-circuit
/// ([`sabotage_domain::updates`] asks its gate behind the same compare), which is
/// why the fold compares the two sides on **live** calls only.
const LIVE_STATUS: u8 = 3;
/// The P77t ride bound, kept so a census that stops riding cannot hide.
const FRAME_CAP: u32 = 900;

/// Who moved the page under a frame-boundary feed. Asked only of flips, which is
/// why it reads as a bill rather than a taxonomy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipCause {
    /// Work in an earlier segment of the same frame (shells, paras, fliers, the
    /// gun's redraw) painted or erased what the gate reads.
    BeforeSegment,
    /// The shrapnel frame's own opening: the `$52F2` erase pass, which takes every
    /// fragment's previous position down before any gate runs.
    OwnErasePass,
    /// An earlier slot's pass in the same frame — its `$5362` draw, or a burst its
    /// tail placed.
    EarlierSlot,
}

/// One `$5460` call as the machine ran it, plus the same question asked of three
/// older pages from the same frame.
#[derive(Clone, Copy, Debug)]
pub struct GateCall {
    /// Frame index, counted the way the ride counts them.
    pub frame: u64,
    /// `$85` at the call.
    pub slot: u8,
    /// `X` at the call: the gate's top row.
    pub row: u8,
    /// `Y` at the call: the gate's left column.
    pub col: u8,
    /// `$5896,X` at the call: the fragment's status, which decides whether
    /// `$5354` lets the answer through to the parity rules.
    pub status: u8,
    /// `$58CE,X`: the `old_*` mirror's row — where `$52F2` just erased this
    /// fragment. Read, never inferred.
    pub old_row: u8,
    /// `$58C0,X`: the mirror's column.
    pub old_col: u8,
    /// Whether **any** of the fourteen slots' `old_*` sprite windows overlaps this
    /// gate's window, i.e. whether the frame-start erase pass cleared pixels
    /// underneath it at all.
    pub erase_overlap_any: bool,
    /// Digest of the machine's page **at** the call.
    pub digest: u32,
    /// Digest of this frame's **boundary** page.
    pub boundary_digest: u32,
    /// `!C` at the return: the machine's own answer.
    pub opened: bool,
    /// Same question, frame-boundary page.
    pub open_at_boundary: bool,
    /// Same question, page at this frame's `$52EE` entry. `None` when the routine
    /// was never entered that frame, which would make the class meaningless.
    pub open_at_segment: Option<bool>,
    /// Same question, page at this frame's **first** gate call.
    pub open_at_first: bool,
    /// Whether this call **was** that first call.
    pub is_first: bool,
}

impl GateCall {
    /// Whether this gate's window overlaps the window **its own** slot was erased
    /// from — the geometry the phantom opens are expected to show. A fragment falls
    /// a few rows per frame, so its new five-row block overlaps the block it was
    /// just taken down from.
    #[must_use]
    pub fn own_erase_window_overlaps(&self) -> bool {
        window_overlaps(self.row, self.col, self.old_row, self.old_col)
    }

    /// Whether `$5354` lets this call's answer reach the para/flier rules — the
    /// only calls whose answer the machine can act on, and the only ones the
    /// domain asks.
    #[must_use]
    pub fn is_live(&self) -> bool {
        self.status >= LIVE_STATUS
    }

    /// A frame-boundary feed gets this call **wrong**.
    #[must_use]
    pub fn stale_flip(&self) -> bool {
        self.open_at_boundary != self.opened
    }

    /// Who moved the page, per [`FlipCause`]. Only meaningful on a flip.
    #[must_use]
    pub fn flipped_by(&self) -> Option<FlipCause> {
        if !self.stale_flip() {
            return None;
        }
        if self.open_at_segment == Some(self.opened) {
            Some(FlipCause::BeforeSegment)
        } else if self.open_at_first == self.opened {
            Some(FlipCause::OwnErasePass)
        } else {
            Some(FlipCause::EarlierSlot)
        }
    }
}

thread_local! {
    /// Off by default: the hooks read 8 KiB per gate call, which no byte-exact
    /// witness may pay. Only this module's tests turn them on, per test thread.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static BOUNDARY: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static SEGMENT: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static FIRST: RefCell<Option<Screen>> = const { RefCell::new(None) };
    static LOG: RefCell<Vec<GateCall>> = const { RefCell::new(Vec::new()) };
    /// How many times the ride entered `$52EE`. The machine asks its gate on all
    /// fourteen slots per entry, so this is what makes the call count readable.
    static SEGMENT_ENTRIES: Cell<u32> = const { Cell::new(0) };
}

/// What the pre-gate hook read, handed to the post hook.
pub struct GatePre {
    digest: u32,
    row: u8,
    col: u8,
    slot: u8,
    status: u8,
    old_row: u8,
    old_col: u8,
    erase_overlap_any: bool,
    open_at_boundary: bool,
    open_at_segment: Option<bool>,
    open_at_first: bool,
    is_first: bool,
    /// The formula asked of the machine's live page — a self-check on the harness,
    /// never the answer the census uses.
    open_at_live: bool,
}

fn page_bytes<B: Bus>(bus: &mut B) -> Vec<u8> {
    (0..PAGE_SIZE)
        .map(|offset| bus.read(PAGE_BASE + offset as u16))
        .collect()
}

/// Ask a held page the gate question. `None` when that feed does not exist yet.
fn ask(
    held: &RefCell<Option<Screen>>,
    row: u8,
    col: u8,
    bits: &[u8; WINDOW_BYTES],
) -> Option<bool> {
    held.borrow_mut()
        .as_mut()
        .map(|screen| screen.shrapnel_gate(row, col, bits))
}

fn enable() {
    ENABLED.with(|e| e.set(true));
    LOG.with(|l| l.borrow_mut().clear());
    BOUNDARY.with(|b| *b.borrow_mut() = None);
    SEGMENT.with(|s| *s.borrow_mut() = None);
    FIRST.with(|f| *f.borrow_mut() = None);
    SEGMENT_ENTRIES.with(|n| n.set(0));
}

fn disable() {
    ENABLED.with(|e| e.set(false));
}

/// Take this frame's calls out of the hook (the ride drains once per frame).
fn drain() -> Vec<GateCall> {
    LOG.with(|l| l.take())
}

/// Start a frame: its boundary page becomes the first counterfactual feed.
fn begin_frame(page: &[u8]) -> u32 {
    let digest = page_digest_of(page);
    if !ENABLED.with(|e| e.get()) {
        return digest;
    }
    BOUNDARY.with(|b| *b.borrow_mut() = Screen::from_page(page));
    SEGMENT.with(|s| *s.borrow_mut() = None);
    FIRST.with(|f| *f.borrow_mut() = None);
    digest
}

/// `jsr $52EE` — the shrapnel segment's own entry page.
pub(crate) fn segment_entry<B: Bus>(bus: &mut B) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let page = page_bytes(bus);
    SEGMENT.with(|s| *s.borrow_mut() = Screen::from_page(&page));
    SEGMENT_ENTRIES.with(|n| n.set(n.get() + 1));
}

/// How many `$52EE` entries have been seen since the last drain.
fn take_segment_entries() -> u32 {
    SEGMENT_ENTRIES.with(|n| n.replace(0))
}

/// `jsr $534D` — before the gate reads anything.
pub(crate) fn gate_pre<B: Bus>(c: &Cpu, bus: &mut B) -> GatePre {
    if !ENABLED.with(|e| e.get()) {
        return GatePre {
            digest: 0,
            row: 0,
            col: 0,
            slot: 0,
            status: 0,
            old_row: 0,
            old_col: 0,
            erase_overlap_any: false,
            open_at_boundary: false,
            open_at_segment: None,
            open_at_first: false,
            is_first: false,
            open_at_live: false,
        };
    }
    let page = page_bytes(bus);
    let digest = page_digest_of(&page);
    let row = c.x;
    let col = c.y;
    let slot = bus.read(SLOT_ZP);
    let status = bus.read(SHR_STATUS + u16::from(slot));
    let old_row = bus.read(SHR_OLD_Y + u16::from(slot));
    let old_col = bus.read(SHR_OLD_XCOL + u16::from(slot));
    // Which slot's erased sprite, if any, sits under this gate's window. The
    // `$52F2` pass erases all fourteen, so a phantom open can belong to a
    // neighbour whose pixels happened to overlap.
    let erase_overlap_any = (0..SHRAPNEL_SLOTS).any(|other| {
        window_overlaps(
            row,
            col,
            bus.read(SHR_OLD_Y + other),
            bus.read(SHR_OLD_XCOL + other),
        )
    });
    let bits: [u8; WINDOW_BYTES] = std::array::from_fn(|index| bus.read(WINDOW_ZP + index as u16));
    // The gate only reads, so asking it of a copy is asking it of the page.
    let open_at_boundary = BOUNDARY
        .with(|held| ask(held, row, col, &bits))
        .unwrap_or(false);
    let open_at_segment = SEGMENT.with(|held| ask(held, row, col, &bits));
    let is_first = FIRST.with(|f| f.borrow().is_none());
    let mut live = Screen::from_page(&page).expect("the machine's page is a page");
    let open_at_live = live.shrapnel_gate(row, col, &bits);
    if is_first {
        // This call's page is the post-erase feed for every later call in the frame.
        FIRST.with(|f| *f.borrow_mut() = Screen::from_page(&page));
    }
    let open_at_first = FIRST
        .with(|held| ask(held, row, col, &bits))
        .unwrap_or(false);
    GatePre {
        digest,
        row,
        col,
        slot,
        status,
        old_row,
        old_col,
        erase_overlap_any,
        open_at_boundary,
        open_at_segment,
        open_at_first,
        is_first,
        open_at_live,
    }
}

/// The same `jsr $534D`, answered: `!C` is the machine's verdict.
pub(crate) fn gate_post(c: &Cpu, pre: GatePre) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let opened = !c.c;
    assert_eq!(
        opened, pre.open_at_live,
        "the gate formula disagreed with the machine's carry at row {} col {} slot {}: \
         this census builds its counterfactuals on that formula, so the harness moved, \
         not the game",
        pre.row, pre.col, pre.slot
    );
    LOG.with(|l| {
        l.borrow_mut().push(GateCall {
            frame: 0,
            slot: pre.slot,
            row: pre.row,
            col: pre.col,
            status: pre.status,
            old_row: pre.old_row,
            old_col: pre.old_col,
            erase_overlap_any: pre.erase_overlap_any,
            digest: pre.digest,
            boundary_digest: 0,
            opened,
            open_at_boundary: pre.open_at_boundary,
            open_at_segment: pre.open_at_segment,
            open_at_first: pre.open_at_first,
            is_first: pre.is_first,
        })
    });
}

/// The ride's numbers. Every count is a census, not a tolerance: the witness
/// asserts the two sides agree call for call, and these say what was agreed about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Census {
    /// Frames ridden.
    pub frames: u32,
    /// Entries into `$52EE` (the machine asks its gate on all fourteen slots per
    /// entry, so `calls` should read as `segment_entries × 14`).
    pub segment_entries: u32,
    /// All `$5460` calls the machine made.
    pub calls: u32,
    /// ... whose status reached `$5354`'s `CMP #$03`: the answer can reach the
    /// para/flier rules, and these are the calls the domain asks too.
    pub live_calls: u32,
    /// Live calls the machine opened.
    pub opened: u32,
    /// Live calls whose page differed from this frame's boundary page.
    pub on_a_moved_page: u32,
    /// Live calls whose **boundary** feed answers differently: the staleness bill.
    pub stale_flips: u32,
    /// Of the bill: the machine opened, a boundary feed would have stayed shut.
    pub lost_opens: u32,
    /// Of the bill: the machine stayed shut, a boundary feed would have opened.
    pub phantom_opens: u32,
    /// Bill rows caused [`BeforeSegment`][FlipCause::BeforeSegment].
    pub flipped_before_segment: u32,
    /// Bill rows caused by the [`OwnErasePass`][FlipCause::OwnErasePass].
    pub flipped_by_own_erase_pass: u32,
    /// Bill rows caused by an [`EarlierSlot`][FlipCause::EarlierSlot].
    pub flipped_by_an_earlier_slot: u32,
    /// Live calls with no `$52EE` entry page to classify against.
    pub without_segment_page: u32,
    /// Of the phantom opens, how many tested a window that overlaps **this**
    /// fragment's own `$52F2` erase window — the geometry the cause class claims.
    pub phantom_overlapping_own_erase: u32,
    /// ... and how many overlap **some** slot's erase window, this one's included.
    /// Equal to [`Census::phantom_opens`] would close the mechanism completely.
    pub phantom_overlapping_any_erase: u32,
    /// The same flip count over **every** call, live or not — context for the
    /// live bill, since a dead slot's gate answer goes nowhere.
    pub stale_flips_any_status: u32,
    /// Gate calls the domain folded. The witness: this equals [`Census::live_calls`].
    pub domain_calls: u32,
}

impl Census {
    fn absorb(&mut self, other: &Self) {
        let Self {
            frames,
            segment_entries,
            calls,
            live_calls,
            opened,
            on_a_moved_page,
            stale_flips,
            lost_opens,
            phantom_opens,
            flipped_before_segment,
            flipped_by_own_erase_pass,
            flipped_by_an_earlier_slot,
            without_segment_page,
            phantom_overlapping_own_erase,
            phantom_overlapping_any_erase,
            stale_flips_any_status,
            domain_calls,
        } = *other;
        self.frames += frames;
        self.segment_entries += segment_entries;
        self.calls += calls;
        self.live_calls += live_calls;
        self.opened += opened;
        self.on_a_moved_page += on_a_moved_page;
        self.stale_flips += stale_flips;
        self.lost_opens += lost_opens;
        self.phantom_opens += phantom_opens;
        self.flipped_before_segment += flipped_before_segment;
        self.flipped_by_own_erase_pass += flipped_by_own_erase_pass;
        self.flipped_by_an_earlier_slot += flipped_by_an_earlier_slot;
        self.without_segment_page += without_segment_page;
        self.phantom_overlapping_own_erase += phantom_overlapping_own_erase;
        self.phantom_overlapping_any_erase += phantom_overlapping_any_erase;
        self.stale_flips_any_status += stale_flips_any_status;
        self.domain_calls += domain_calls;
    }
}

/// Fold a machine-side call the way [`Screen::shrapnel_gate`] folds its own.
fn machine_fold(prev: u32, call: &GateCall) -> u32 {
    gate_probe_fold(prev, call.row, call.col, call.opened, call.digest)
}

/// One `Game`-driven natural ride with the census on, byte-exact at every frame
/// boundary the way P77t's rides are.
fn ride(seed: u32, wave: bool) -> (Census, Vec<GateCall>) {
    enable();
    let mut m = boot_quiet_game(seed);
    m.poke(0x42e4, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(0x42e5, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
    if wave {
        seed_bomber_wave(&mut m);
    }
    let mut screen = Screen::from_page(&page_of(&m)).expect("a page-sized buffer");
    screen.arm_gate_probe();
    let mut game = Game::new(m.domain_snapshot(), screen);
    let mut census = Census::default();
    let mut calls = Vec::new();
    let mut fold = 0u32;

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
        let frame_calls = drain();
        // The `is_first` mark says the first-page feed is bookkept per frame: at
        // most one call per frame may claim it. Frame 0 gets one extra, because the
        // boot ride ran a `$52EE` entry before this loop's first `begin_frame` and
        // its calls are drained here — the same residue that makes
        // `segment_entries` read sixteen more than `frames`.
        assert!(
            frame_calls.iter().filter(|c| c.is_first).count()
                <= usize::from(!frame_calls.is_empty()) + usize::from(frame == 0),
            "seed {seed} wave={wave} frame {frame}: more calls than frames claimed to be the frame's first, so the first-page feed is not bookkept per frame"
        );
        for mut call in frame_calls {
            assert!(
                u16::from(call.slot) < SHRAPNEL_SLOTS,
                "seed {seed} wave={wave} frame {frame}: $85 read {}, outside the                  fourteen-slot shrapnel table the gate indexes with it",
                call.slot
            );
            call.frame = u64::from(frame);
            call.boundary_digest = boundary_digest;
            census.calls += 1;
            census.stale_flips_any_status += u32::from(call.stale_flip());
            if call.is_live() {
                census.live_calls += 1;
                census.opened += u32::from(call.opened);
                census.on_a_moved_page += u32::from(call.digest != boundary_digest);
                fold = machine_fold(fold, &call);
                if call.open_at_segment.is_none() {
                    census.without_segment_page += 1;
                }
                if call.stale_flip() {
                    census.stale_flips += 1;
                    if call.opened {
                        census.lost_opens += 1;
                    } else {
                        census.phantom_opens += 1;
                        census.phantom_overlapping_own_erase +=
                            u32::from(call.own_erase_window_overlaps());
                        census.phantom_overlapping_any_erase += u32::from(call.erase_overlap_any);
                    }
                    match call.flipped_by() {
                        Some(FlipCause::BeforeSegment) => census.flipped_before_segment += 1,
                        Some(FlipCause::OwnErasePass) => census.flipped_by_own_erase_pass += 1,
                        Some(FlipCause::EarlierSlot) => census.flipped_by_an_earlier_slot += 1,
                        None => unreachable!("a flip was asked for its cause"),
                    }
                }
            }
            calls.push(call);
        }
        let probe = game.page().gate_probe();
        assert!(
            probe.armed,
            "the ride forgot to arm its gate probe, so it measured nothing"
        );
        assert_eq!(
            (probe.calls, probe.fold),
            (census.live_calls, fold),
            "seed {seed} wave={wave} frame {frame}: the domain's gate stream left the \
             machine's — a different call count, answer, or page under some call"
        );
        census.domain_calls = probe.calls;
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
    disable();
    (census, calls)
}

/// The sixteen rides, measured (not estimated, not tolerated): the census above
/// asserts exactly these numbers, because each one is a reading of a deterministic
/// ride and a silent move would mean the page order, the gate geometry or the
/// harness changed.
const PIN_FRAMES: u32 = 7_482;
/// `$52EE` entries: one per ridden frame, plus the boot frame's.
const PIN_SEGMENT_ENTRIES: u32 = 7_498;
/// The machine asks `$5460` on all fourteen slots per entry: 7,498 × 14.
const PIN_CALLS: u32 = 104_972;
/// ... of which `$5354` lets only this many answers through to the rules, and
/// these are the calls the domain asks (3.8%).
const PIN_LIVE_CALLS: u32 = 3_992;
const PIN_OPENED: u32 = 696;
/// Live gates that read a page already moved since the frame boundary: all but
/// six. Inside a frame the page is never settled.
const PIN_ON_A_MOVED_PAGE: u32 = 3_986;
/// Answers a **frame-boundary** feed gets wrong, out of 3,992.
const PIN_STALE_FLIPS: u32 = 2_260;
/// ... the machine opened and the boundary feed would have missed.
const PIN_LOST_OPENS: u32 = 304;
/// ... the machine left shut and the boundary feed would have opened: the caller
/// sees the fragment's own erased sprite and calls it a video contact.
const PIN_PHANTOM_OPENS: u32 = 1_956;
/// **Zero.** No live answer was moved by an earlier segment of the frame on these
/// rides — the bill is entirely internal to `$52EE`.
const PIN_FLIPPED_BEFORE_SEGMENT: u32 = 0;
/// All 1,956 phantom opens: the frame-start erase pass.
const PIN_FLIPPED_BY_OWN_ERASE_PASS: u32 = 1_956;
/// All 304 lost opens: an earlier slot's draw or burst tail.
const PIN_FLIPPED_BY_AN_EARLIER_SLOT: u32 = 304;
/// The same flip count with the status compare ignored — the live bill is most of
/// the total bill, and the rest goes nowhere in the machine anyway.
const PIN_STALE_FLIPS_ANY_STATUS: u32 = 2_382;
/// Geometry behind the phantom opens: 1,880 of 1,956 tested a window overlapping
/// **their own** erased 5×2 block.
const PIN_PHANTOM_OVERLAPPING_OWN_ERASE: u32 = 1_880;
/// ... and 1,955 overlap **some** slot's erased block. The one that does not is
/// the proximity rule's own limit (5 rows × 2 bytes, not the status bitmap's real
/// shape), recorded as an open item rather than smoothed away.
const PIN_PHANTOM_OVERLAPPING_ANY_ERASE: u32 = 1_955;

/// The freshness witness, on sixteen natural rides: **on every gate call the
/// domain folded the same page the machine read.**
///
/// The comparison is on **live** calls (status `>= 3`): the machine asks `$5460`
/// on all fourteen slots per `$52EE` entry and only then runs `$5354`, so a
/// fragment below that status asks a question whose answer goes nowhere, and the
/// domain does not ask it. That asymmetry is reported, not hidden — see the
/// `calls=` versus `live=` columns.
#[test]
fn the_gate_reads_the_page_the_domain_handed_it_on_every_natural_ride() {
    let mut total = Census::default();
    for seed in 0..8u32 {
        for wave in [false, true] {
            let (census, _) = ride(seed, wave);
            println!(
                "seed {seed} wave={wave}: frames={} entries={} calls={} live={} opened={} \
                 moved={} flips={}/{} lost={} phantom={} before={} own={} earlier={} \
                 noseg={} own/any={}/{} domain={}",
                census.frames,
                census.segment_entries,
                census.calls,
                census.live_calls,
                census.opened,
                census.on_a_moved_page,
                census.stale_flips,
                census.stale_flips_any_status,
                census.lost_opens,
                census.phantom_opens,
                census.flipped_before_segment,
                census.flipped_by_own_erase_pass,
                census.flipped_by_an_earlier_slot,
                census.without_segment_page,
                census.phantom_overlapping_own_erase,
                census.phantom_overlapping_any_erase,
                census.domain_calls,
            );
            assert_eq!(
                census.domain_calls, census.live_calls,
                "seed {seed} wave={wave}: the domain asked a different number of gates"
            );
            // The mechanism identity, per ride rather than only in the total: a
            // phantom open is the frame's own erase pass, a lost open is an earlier
            // slot's paint, and nothing comes from further back in the frame.
            assert_eq!(
                census.flipped_by_own_erase_pass, census.phantom_opens,
                "seed {seed} wave={wave}: a phantom open came from somewhere other \
                 than the $52F2 erase pass"
            );
            assert_eq!(
                census.flipped_by_an_earlier_slot, census.lost_opens,
                "seed {seed} wave={wave}: a lost open came from somewhere other than \
                 an earlier slot's pass"
            );
            assert_eq!(
                census.flipped_before_segment, 0,
                "seed {seed} wave={wave}: an earlier segment of the frame moved a live \
                 gate answer — this ride would widen the claim"
            );
            total.absorb(&census);
        }
    }
    println!("TOTAL {total:?}");
    assert_eq!(
        total,
        Census {
            frames: PIN_FRAMES,
            segment_entries: PIN_SEGMENT_ENTRIES,
            calls: PIN_CALLS,
            live_calls: PIN_LIVE_CALLS,
            opened: PIN_OPENED,
            on_a_moved_page: PIN_ON_A_MOVED_PAGE,
            stale_flips: PIN_STALE_FLIPS,
            lost_opens: PIN_LOST_OPENS,
            phantom_opens: PIN_PHANTOM_OPENS,
            flipped_before_segment: PIN_FLIPPED_BEFORE_SEGMENT,
            flipped_by_own_erase_pass: PIN_FLIPPED_BY_OWN_ERASE_PASS,
            flipped_by_an_earlier_slot: PIN_FLIPPED_BY_AN_EARLIER_SLOT,
            without_segment_page: 0,
            phantom_overlapping_own_erase: PIN_PHANTOM_OVERLAPPING_OWN_ERASE,
            phantom_overlapping_any_erase: PIN_PHANTOM_OVERLAPPING_ANY_ERASE,
            stale_flips_any_status: PIN_STALE_FLIPS_ANY_STATUS,
            domain_calls: PIN_LIVE_CALLS,
        },
        "the $5460 freshness census moved — every one of these numbers is a measured \
         reading of the sixteen rides, so a change means the machine, the domain's \
         order, or the harness moved"
    );
    assert!(
        total.live_calls > 0,
        "no gate was ever asked about a live fragment: {total:?}"
    );
    assert!(
        total.opened > 0,
        "no live gate ever opened, so the census measured a still life: {total:?}"
    );
    assert_eq!(
        total.flipped_before_segment
            + total.flipped_by_own_erase_pass
            + total.flipped_by_an_earlier_slot,
        total.stale_flips,
        "a live flip went unclassified: {total:?}"
    );
    assert_eq!(
        total.lost_opens + total.phantom_opens,
        total.stale_flips,
        "a live flip went undirected: {total:?}"
    );
    assert_eq!(
        total.segment_entries * 14,
        total.calls,
        "the gate is not asked once per slot per $52EE entry: {total:?}"
    );
}

/// The classification rule itself, pinned apart from any ride: which of the three
/// held pages already agrees with the machine decides **who moved the page**, and
/// the overlap rule is the five-row/two-byte geometry a fragment sprite has.
#[test]
fn the_flip_classes_are_decided_by_the_three_held_pages_and_the_overlap_rule() {
    let call = GateCall {
        frame: 0,
        slot: 3,
        row: 60,
        col: 20,
        status: LIVE_STATUS,
        old_row: 57,
        old_col: 20,
        erase_overlap_any: true,
        digest: 1,
        boundary_digest: 2,
        opened: true,
        open_at_boundary: false,
        open_at_segment: Some(false),
        open_at_first: true,
        is_first: false,
    };
    assert!(call.is_live());
    assert!(
        !GateCall {
            status: LIVE_STATUS - 1,
            ..call
        }
        .is_live(),
        "$5354 compares with #$03, so status 2 is below the line"
    );
    assert!(call.stale_flip());
    assert_eq!(
        call.flipped_by(),
        Some(FlipCause::OwnErasePass),
        "the entry page still answered like the boundary, the post-erase page answers \
         like the machine — the $52F2 pass moved it"
    );
    assert_eq!(
        GateCall {
            open_at_segment: Some(true),
            ..call
        }
        .flipped_by(),
        Some(FlipCause::BeforeSegment),
        "the entry page already answered like the machine — it moved before $52EE"
    );
    assert_eq!(
        GateCall {
            open_at_first: false,
            ..call
        }
        .flipped_by(),
        Some(FlipCause::EarlierSlot),
        "neither held page answers like the machine — it moved between gates"
    );
    assert_eq!(
        GateCall {
            opened: false,
            open_at_boundary: false,
            ..call
        }
        .flipped_by(),
        None,
        "an answer a boundary feed also gets right is not a bill item"
    );
    assert!(call.own_erase_window_overlaps());
    assert!(!GateCall {
        old_row: call.row - u8::try_from(SPRITE_ROWS).expect("five rows"),
        ..call
    }
    .own_erase_window_overlaps());
    assert!(
        window_overlaps(60, 20, 56, 21),
        "row delta 4 and column delta 1 still share page bytes"
    );
    assert!(
        !window_overlaps(60, 20, 55, 20),
        "five rows down is the next sprite, not an overlap"
    );
    assert!(
        !window_overlaps(60, 20, 60, 22),
        "two columns away is a different block"
    );
}
