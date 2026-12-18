//! 【P195a】the frame's **random draws**, placed one by one instead of netted at the
//! boundary.
//!
//! `DomainSnapshot::rng_state` is one of the fields every ride diffs, so the frame's
//! `$42E4:$42E5` pair has always been *net*-correct on both sides. That equality is
//! weak in exactly the way 【P193a】's page net was weak: it reports the last
//! addition and says nothing about the draws before it. A quiet life's body frames
//! each move that word **fourteen** times (one step per shrapnel slot), so a frame
//! whose model stepped the word once and faked the other thirteen passed every field
//! check ever written for it.
//!
//! # The board answer exists — at the bus, not at a breakpoint
//!
//! The fused routine layer owns `$52EE` as one step, so a program-counter census on a
//! riding machine reads nothing inside it; [`SemanticMachine::defuse_routines`] is
//! what 【P78b】 established as the window (same instructions, same page, and every
//! address inside the routine visitable). A **store** census is stricter and simpler
//! than a pc census: every 6502 store goes through [`Bus::write`], fused or not, so
//! [`CensusBus`] records each store into the RNG pair with the pc that made it, the
//! byte stored, and how many HIRES stores the frame had already taken. Reading the
//! pair back gives the word after **each individual draw** — the machine's own
//! per-draw trajectory, which is what this module feeds the domain's
//! [`sabotage_domain::Screen::rng_arrivals`] window against.
//!
//! # What the census says about a quiet life (pinned below)
//!
//! **Eight** sites write the pair. `$5324`/`$532C` - the `$531F`-`$532C` step inside the
//! fourteen-slot shrapnel frame - carry **20,160** of the ride's **20,385** stores, in
//! **exactly fourteen pairs per body frame**, always low byte then high byte, and with no
//! dependence on whether any fragment is alive to be moved. A quiet life ridden to its own
//! death takes 720 frames; the 719 that stop inside `MAIN` are the ones compared here, since
//! the 720th leaves `MAIN` in the middle of its own tail. The other **225 stores in 72
//! frames** belong to four sites: the drop selection's rotate `$44D8` and gate `$4552`, the
//! flier-creation step `$61A9`/`$61AE`, and the burst's `+$7B` step `$5169`/`$5171`.
//!
//! # Two currencies, separated by 【P197a】
//!
//! The census above counts **bus stores**; the window places **draws**, and the two differ at
//! exactly one of the eight sites. `$61AE` is `INC $42E5`, and the machine models the NMOS
//! read-modify-write faithfully - it writes the old byte back before the incremented one - so
//! the census sees two stores where the routine drew once. Every other site is an `STA`. The
//! 225 are therefore **215 draws plus 10 write-backs**, and in draw currency the four sites
//! are 96 rotates, 23 gates, 50 create-low, 10 create-high and 36 burst draws.
//! [`CensusBus::logical_draws`] performs that fold, and the placement witnesses below speak
//! only that currency; the census test keeps the raw one, because that is what a bus census
//! is. 【P197a】's first run confused the two and read three stores in a frame whose routine
//! drew twice.
//!
//! Four of the eight sites had to be counted rather than placed in 【P195a】, because the page
//! is not in the caller's hands. 【P197a】 moved three of them onto the axis inside the domain -
//! the rotate as [`sabotage_domain::RngWriter::FlierDropRotate`], the gate as
//! [`sabotage_domain::RngWriter::ParaDropGate`], the creation step as
//! [`sabotage_domain::RngWriter::FlierCreateStep`] - each logged by the routine that makes the
//! store and dated by the caller that holds the page; [`crate::domain_rng_arrival_tests`]
//! matches them store for store, in order, including how they interleave with the shrapnel
//! steps. 【P198a】placed the burst's `$5169`/`$5171` pair the same way: `add_shrapnel` is a
//! pure function, so it hands its whole per-store chain back through
//! [`sabotage_domain::ShrapnelSpawnResult::steps`] and the caller that holds the page - the
//! gun-explode call inside [`sabotage_domain::gun_timer_step`] - dates all 36 of the life's
//! last-frame draws at the machine's own point in the frame. The remaining five
//! `add_shrapnel` calls hold no page and this life never runs them; their draws stay named
//! gaps in [`sabotage_domain::updates`], not guessed positions.
//!
//! # The currency: gross stores, not changed bytes
//!
//! Both position counters had to be chosen rather than assumed.
//! [`sabotage_domain::Screen::page_changes`] records a byte only when its **net** value moves,
//! and 【P194a】 measured that a session's write stream is largely reprint: 336,143 of 533,727
//! marked writes on one cross-life ride put back the byte that was already there. Counting
//! draws in that currency pins every step of a reprint-heavy draw leg to one number - this
//! witness's first run reported `0, 0, ..., 0` and still looked strictly increasing - so
//! [`sabotage_domain::RngArrival::stores_before`] counts every store the frame's merge
//! primitives made, changed byte or not, which is the same thing [`CensusBus`] counts for the
//! machine. The two frame totals are asserted equal every frame and pinned as a ride sum
//! below. [`sabotage_domain::RngArrival::position`] keeps the changed-byte currency and is
//! only checked never to outrun the gross count it sits inside.
//!
//! What this does **not** prove: the **in-frame** position of the burst pair, whose value is
//! still closed only at the frame boundary and for which the window deliberately carries no
//! record. Nor does anything here order the domain's stores against the machine's cycle by
//! cycle: the currency is per-frame counts and per-draw order, not cycles.
use crate::domain_export;
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::ram_map::{RNG_WORD_HI, RNG_WORD_LO};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use apple2_machine::bus::{Apple2Bus, Bus};
use apple2_machine::cpu::Cpu;
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{Game, RngWriter, Screen, HIRES_PAGE_SIZE};
use std::collections::BTreeMap;

/// `$2000`: the HIRES page's first byte — the store stream the two position counters
/// both walk (in different currencies; see the module doc).
const PAGE_LO: usize = 0x2000;
/// One past the page.
const PAGE_HI: usize = PAGE_LO + HIRES_PAGE_SIZE;

/// `$5324`/`$532C`: the two `sta`s of the `$531F`-`$532C` per-slot RNG step inside
/// the fourteen-slot shrapnel frame. The domain's twin is
/// [`sabotage_domain::RngWriter::ShrapnelSlot`].
const SHRAPNEL_RNG_LO_SITE: u16 = 0x5324;
/// `$532C`: the high byte of the same step.
const SHRAPNEL_RNG_HI_SITE: u16 = 0x532C;

/// `$61AE`: `INC $42E5` - the one RNG site of the eight that is a read-modify-write
/// rather than an `STA`. The machine models the NMOS bus faithfully: an `INC absolute`
/// reads, **writes the old byte back**, then writes the incremented one, so a raw bus
/// census sees *two* stores per execution (【P197a】's first run counted three stores at
/// the placed sites in a frame whose routine drew twice). A domain arrival is one per
/// **draw**, so [`CensusBus::logical_draws`] keeps the write that lands the new value.
const INC_RNG_HI_SITE: u16 = 0x61AE;

/// `$5C12`: `do_draw_score`, the scoreboard's digit pass. `IncreaseScore` runs it twice
/// per call — erase at `$5BC4`, redraw at `$5BDC` — which is what lets
/// [`CensusBus::note_pc`] date a payment between the two.
pub(crate) const DRAW_SCORE_ROUTINE: u16 = 0x5C12;

/// How many digit passes one `IncreaseScore` call makes. Pinned by
/// [`CensusBus::note_pc`]'s pairing: the payment lands after the [`SCORE_DIGIT_PASSES`]th.
pub(crate) const SCORE_DIGIT_PASSES: u8 = 2;

/// `$C030`: the speaker soft switch. Every read of it toggles one output bit, so the
/// bus's [`Apple2Bus::spkr`] counter is the machine's own tally of the frame's sound
/// work — and the address is where a **cross-kind** bus census has to look to see the
/// speaker half of the frame at all (【P207】).
pub(crate) const SPKR_SOFT_SWITCH: u16 = 0xC030;

/// Which kind of side effect a [`BusEffect`] caught. The machine's mirror of
/// [`sabotage_domain::EffectKind`], kept separate on purpose: this one is a bus
/// observation with a pc and a cycle attached, that one is the session's claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BusEffectKind {
    /// One read of `$C030`.
    Speaker,
    /// One store of `$5BB8`.
    Score,
    /// One store of the RNG pair.
    Rng,
}

/// 【P207】One side-effecting bus access, in the order the bus made it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BusEffect {
    pub(crate) kind: BusEffectKind,
    /// The instruction that made the access.
    pub(crate) pc: u16,
    /// The bus's access counter when it happened — the machine's own clock, which is
    /// what separates two speaker bursts that no other kind of event falls between.
    pub(crate) cycle: u64,
    /// The byte a store put on the bus (zero for a `$C030` read, which has none).
    pub(crate) val: u8,
    /// HIRES stores this frame had already taken.
    pub(crate) page_before: u64,
}

/// 【P207】One folded frame event: what [`CensusBus::grouped_effects`] turns a run of
/// raw accesses into. `strobes` is the `$C030` read count for a speaker burst and zero
/// for the two store kinds, whose payload a reader takes from the session's own window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MachineEffect {
    pub(crate) kind: BusEffectKind,
    pub(crate) page_before: u64,
    pub(crate) strobes: u8,
}

/// The largest gap between two `$C030` reads that still counts as **one** burst.
///
/// Measured, not guessed. On `a_firing_life_places_the_side_effects_in_bus_order`'s ride
/// the gap population between consecutive strobes breaks cleanly in two: inside a burst
/// the widest measured gap is [`STROBE_GAP_WITHIN_RUN_MAX`] (the rotor's busy-wait; a
/// `make_sounds` call's own loop is far tighter), and the narrowest gap separating two
/// bursts is [`STROBE_GAP_BETWEEN_RUNS_MIN`] - a frame's worth of work. The threshold sits
/// between the two with a margin on both sides, and both extremes are pinned by the
/// witness, so a burst the session failed to place cannot hide here.
pub(crate) const STROBE_RUN_MAX_CYCLES: u64 = 4_096;

/// One store into the RNG pair.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Draw {
    /// The instruction that stored.
    pub(crate) pc: u16,
    /// `$42E4` or `$42E5`.
    pub(crate) addr: u16,
    /// The byte stored.
    pub(crate) val: u8,
    /// How many HIRES stores the frame had already taken when this one landed.
    pub(crate) page_before: u64,
}

/// The machine's bus behind an RNG store recorder. Nothing else is added: reads,
/// cycles and every other store pass straight through.
///
/// 【P196a】the same recorder answers the **store-stream** question in
/// [`crate::domain_store_stream_tests`], so it also keeps the frame's page offsets in
/// store order ([`CensusBus::page_stream`]) and a per-pc count of them
/// ([`CensusBus::page_sites`]). Sharing one recorder rather than writing a second is
/// deliberate: 【P162b】's lesson was that two copies of the same projection age apart.
pub(crate) struct CensusBus {
    pub(crate) inner: Apple2Bus,
    pc: u16,
    draws: Vec<Draw>,
    page_stores: u64,
    /// 【P196a】Every page store this frame made, as a page offset, in store order —
    /// the machine's half of [`sabotage_domain::Screen::frame_store_stream`].
    page_stream: Vec<u16>,
    /// 【P196a】The frame's page stores grouped by the pc that made them.
    page_sites: BTreeMap<u16, u64>,
    /// 【P207】Whether the CPU is inside one `IncreaseScore` call right now, and how many
    /// `$5C12` digit passes that call has entered. See [`CensusBus::note_pc`].
    score_open: bool,
    score_digit_passes: u8,
    /// 【P207】Every side-effecting access this frame made — `$C030` reads, `$5BB8`
    /// stores, RNG-pair stores — in bus order. The machine's half of
    /// [`sabotage_domain::Screen::side_effects`].
    effects: Vec<BusEffect>,
}

impl CensusBus {
    fn new(inner: Apple2Bus) -> Self {
        Self {
            inner,
            pc: 0,
            draws: Vec::new(),
            page_stores: 0,
            page_stream: Vec::new(),
            page_sites: BTreeMap::new(),
            effects: Vec::new(),
            score_open: false,
            score_digit_passes: 0,
        }
    }

    /// Open a frame window: forget this frame's stores and rewind its counter.
    pub(crate) fn begin_frame(&mut self) {
        self.draws.clear();
        self.page_stores = 0;
        self.page_stream.clear();
        self.page_sites.clear();
        self.effects.clear();
        assert!(
            !self.score_open,
            "a frame ended inside `IncreaseScore` with {} digit pass(es)",
            self.score_digit_passes
        );
        self.score_open = false;
        self.score_digit_passes = 0;
    }

    /// 【P196a】This frame's page stores in the order the bus saw them, as page
    /// offsets — compared byte for byte against
    /// [`sabotage_domain::Screen::frame_store_stream`].
    pub(crate) fn page_stream(&self) -> &[u16] {
        &self.page_stream
    }

    /// 【P207】This frame's raw side-effecting accesses in bus order, before any fold —
    /// the population the strobe-gap threshold is measured on.
    pub(crate) fn effects(&self) -> &[BusEffect] {
        &self.effects
    }

    /// 【P207】Note the instruction the CPU is about to run, and date a score **payment**
    /// where the money actually lands.
    ///
    /// ★Neither end of `IncreaseScore` answers this on its own, and the ride proved it:
    /// a store census of `$42EB:$42EC` finds *other* writers (an attract-frame path runs
    /// `$5BF7`/`$5C00` and then `$5C08`/`$5C0B` on every other frame, writing `$9999`
    /// and then `$0000`), and the routine's own **entry** at `$5BB8` sits *before* the
    /// `+$19` XOR into the RNG low byte that the routine itself performs — stamping there
    /// would put the payment ahead of a draw the machine has not taken yet. So the
    /// payment is dated at the second `$5C12` entry inside one call: `IncreaseScore` is
    /// erase-pass (`$5BC4`), decimal add, redraw-pass (`$5BDC`), and between the add and
    /// that JSR no page byte is written — which is precisely where
    /// [`crate::updates::increase_score_with_screen`] puts its
    /// [`sabotage_domain::ScoreArrival`]. The pairing is asserted, not assumed: a call
    /// that opens without closing, or a third digit pass, stops the ride.
    pub(crate) fn note_pc(&mut self, pc: u16) {
        if pc == sabotage_domain::INCREASE_SCORE_ADDR {
            assert!(
                !self.score_open,
                "entered `$5BB8` while still inside the previous `IncreaseScore`"
            );
            self.score_open = true;
            self.score_digit_passes = 0;
            return;
        }
        if pc == DRAW_SCORE_ROUTINE && self.score_open {
            self.score_digit_passes += 1;
            if self.score_digit_passes == SCORE_DIGIT_PASSES {
                self.effects.push(BusEffect {
                    kind: BusEffectKind::Score,
                    pc,
                    cycle: self.inner.accesses,
                    val: 0,
                    page_before: self.page_stores,
                });
                self.score_open = false;
            }
        }
    }

    /// 【P207】How many HIRES stores this frame had taken by now — the gross currency
    /// [`sabotage_domain::Screen::frame_store_count`] is compared against.
    pub(crate) fn page_stores(&self) -> u64 {
        self.page_stores
    }

    /// 【P196a】This frame's page stores grouped by the pc that made them.
    pub(crate) fn page_sites(&self) -> &BTreeMap<u16, u64> {
        &self.page_sites
    }

    /// 【P197a】This frame's RNG stores folded to **one entry per draw**: at
    /// [`INC_RNG_HI_SITE`] the machine's read-modify-write writes the old byte back
    /// before the incremented one, which the raw census counts as two stores while
    /// the routine drew once. The entry kept is the write that lands the new value;
    /// every other site is an `STA` and passes through untouched.
    pub(crate) fn logical_draws(&self) -> Vec<Draw> {
        let mut out: Vec<Draw> = Vec::with_capacity(self.draws.len());
        for draw in self.draws.iter().copied() {
            if draw.pc == INC_RNG_HI_SITE {
                if let Some(last) = out.last() {
                    if last.pc == draw.pc
                        && last.addr == draw.addr
                        && last.val.wrapping_add(1) == draw.val
                    {
                        out.pop();
                    }
                }
            }
            out.push(draw);
        }
        out
    }

    /// 【P207】This frame's side effects folded into the **one ordered sequence the
    /// session claims** — the machine's half of
    /// [`sabotage_domain::Screen::side_effects`]. Two folds turn raw bus accesses into
    /// the frame's events:
    ///
    /// * **RNG**: two bus stores are not two draws. The `$531F-$532C` slot step stores
    ///   the low byte and then the high byte of **one** step, and the arrival carries the
    ///   pair's first store position (the fold [`CensusBus::shrapnel_words`] already does);
    ///   at `INC $42E5` the read-modify-write writes the old byte back before the
    ///   incremented one, which is the duplicate [`CensusBus::logical_draws`] folds. Every
    ///   other site is one store per draw - the burst's thirty-six stores are thirty-six
    ///   arrivals, not eighteen.
    /// * **Speaker**: nine consecutive `$C030` reads are one `make_sounds` call, not nine
    ///   events, so a run collapses to its first access and carries its length as the
    ///   burst's strobe count. ★The run is cut by two facts about the bus, neither of
    ///   which the domain is asked about: a new burst begins when the **reading
    ///   instruction changes** (`$6CBE` is `make_sounds`' loop, `$6360` the rotor's
    ///   busy-wait, and the machine steps from one to the other with only a hundred-odd
    ///   accesses between them, so a clock alone cannot separate them), or when the gap
    ///   since the previous strobe passes [`STROBE_RUN_MAX_CYCLES`] (the two `make_sounds`
    ///   calls share one instruction, and only the frame's work between them tells them
    ///   apart). Both populations are measured and pinned by
    ///   `a_firing_life_places_the_side_effects_in_bus_order`, so the threshold is a
    ///   measured gap rather than an assumption.
    pub(crate) fn grouped_effects(&self) -> Vec<MachineEffect> {
        let mut out: Vec<MachineEffect> = Vec::with_capacity(self.effects.len());
        let mut prev: Option<BusEffect> = None;
        for effect in self.effects.iter().copied() {
            match effect.kind {
                BusEffectKind::Speaker => {
                    let same_run = prev.is_some_and(|p| {
                        p.kind == BusEffectKind::Speaker
                            && p.pc == effect.pc
                            && effect.cycle.wrapping_sub(p.cycle) <= STROBE_RUN_MAX_CYCLES
                    });
                    if same_run {
                        if let Some(last) = out.last_mut() {
                            last.strobes = last.strobes.saturating_add(1);
                        }
                    } else {
                        out.push(MachineEffect {
                            kind: BusEffectKind::Speaker,
                            page_before: effect.page_before,
                            strobes: 1,
                        });
                    }
                }
                // [`CensusBus::note_pc`] already emits one entry per payment.
                BusEffectKind::Score => out.push(MachineEffect {
                    kind: BusEffectKind::Score,
                    page_before: effect.page_before,
                    strobes: 0,
                }),
                BusEffectKind::Rng => {
                    // The `$531F-$532C` slot step is the one site whose **two** stores
                    // (low byte, then high) are a single draw, and whose arrival carries
                    // the pair's *first* store position — the same fold
                    // [`CensusBus::shrapnel_words`] does for the per-slot witness.
                    let pair_second = prev.is_some_and(|p| {
                        p.pc == SHRAPNEL_RNG_LO_SITE && effect.pc == SHRAPNEL_RNG_HI_SITE
                    });
                    if pair_second {
                        // Keep the row opened by the pair's low store; push nothing.
                    } else {
                        let write_back = prev.is_some_and(|p| {
                            p.kind == BusEffectKind::Rng
                                && p.pc == INC_RNG_HI_SITE
                                && p.val.wrapping_add(1) == effect.val
                        });
                        if write_back {
                            out.pop();
                        }
                        out.push(MachineEffect {
                            kind: BusEffectKind::Rng,
                            page_before: effect.page_before,
                            strobes: 0,
                        });
                    }
                }
            }
            prev = Some(effect);
        }
        out
    }

    /// The frame's stores at the shrapnel step, folded into the words the machine
    /// wrote: each slot stores `$42E4` then `$42E5`, so one pair is one draw.
    fn shrapnel_words(&self) -> Vec<u16> {
        let mut words = Vec::new();
        let mut pending: Option<u8> = None;
        for draw in self.shrapnel_stores() {
            if draw.pc == SHRAPNEL_RNG_LO_SITE {
                assert_eq!(
                    draw.addr, RNG_WORD_LO,
                    "the step's first store went to ${:#06X}, not the RNG low byte",
                    draw.addr
                );
                pending = Some(draw.val);
            } else if let Some(lo) = pending.take() {
                assert_eq!(
                    draw.addr, RNG_WORD_HI,
                    "the step's second store went to ${:#06X}, not the RNG high byte",
                    draw.addr
                );
                words.push(u16::from(lo) | (u16::from(draw.val) << 8));
            }
        }
        assert!(
            pending.is_none(),
            "a shrapnel pair stored its low byte only"
        );
        words
    }

    /// Every store this frame made at either half of the shrapnel step.
    fn shrapnel_stores(&self) -> impl Iterator<Item = &Draw> {
        self.draws
            .iter()
            .filter(|d| d.pc == SHRAPNEL_RNG_LO_SITE || d.pc == SHRAPNEL_RNG_HI_SITE)
    }

    /// The frame's shrapnel-step positions, in frame order: how many HIRES stores
    /// preceded each pair's first store.
    fn shrapnel_positions(&self) -> Vec<u64> {
        self.draws
            .iter()
            .filter(|d| d.pc == SHRAPNEL_RNG_LO_SITE)
            .map(|d| d.page_before)
            .collect()
    }
}

impl Bus for CensusBus {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        if addr == SPKR_SOFT_SWITCH {
            // The count is taken before the read so it lands in the same currency as
            // the writes below: a burst's stores_before is what preceded it, not what
            // includes it.
            self.effects.push(BusEffect {
                kind: BusEffectKind::Speaker,
                pc: self.pc,
                cycle: self.inner.accesses,
                val: 0,
                page_before: self.page_stores,
            });
        }
        self.inner.read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        if (PAGE_LO as u16..PAGE_HI as u16).contains(&addr) {
            self.page_stores += 1;
            self.page_stream.push(addr - PAGE_LO as u16);
            *self.page_sites.entry(self.pc).or_default() += 1;
        }
        if addr == RNG_WORD_LO || addr == RNG_WORD_HI {
            self.draws.push(Draw {
                pc: self.pc,
                addr,
                val,
                page_before: self.page_stores,
            });
            self.effects.push(BusEffect {
                kind: BusEffectKind::Rng,
                pc: self.pc,
                cycle: self.inner.accesses,
                val,
                page_before: self.page_stores,
            });
        }
        self.inner.write(addr, val);
    }

    #[inline]
    fn read_const(&mut self, addr: u16, val: u8) -> u8 {
        self.inner.read_const(addr, val)
    }

    fn instruction_end(&mut self) -> (bool, bool) {
        self.inner.instruction_end()
    }

    fn taken_branch(&mut self) {
        self.inner.taken_branch();
    }

    fn interrupt_vector_override(&mut self, is_brk: bool) -> Option<u16> {
        self.inner.interrupt_vector_override(is_brk)
    }
}

/// A riding machine whose bus records the RNG stores. Same dispatch as
/// [`SemanticMachine::step`] with the fused layer dropped, so the pc handed to the
/// recorder is a ROM address inside the routine rather than its caller's `jsr`.
pub(crate) struct Ridden {
    cpu: Cpu,
    bus: CensusBus,
}

impl Ridden {
    /// 【P207】The recorder behind this machine, for a witness living in another file that
    /// wants the frame's folded cross-kind sequence.
    pub(crate) fn census(&self) -> &CensusBus {
        &self.bus
    }

    /// 【P207】The recorder, mutably — for the frame window a witness opens itself.
    pub(crate) fn census_mut(&mut self) -> &mut CensusBus {
        &mut self.bus
    }

    /// 【P207】The device half of the bus — keys and buttons stay the machine's own.
    pub(crate) fn machine(&mut self) -> &mut Apple2Bus {
        &mut self.bus.inner
    }

    pub(crate) fn attach(mut m: SemanticMachine) -> Self {
        m.defuse_routines(true);
        let SemanticMachine {
            cpu,
            bus,
            fb: _,
            code_mask: _,
            defused: _,
        } = m;
        Self {
            cpu,
            bus: CensusBus::new(bus),
        }
    }

    pub(crate) fn step(&mut self) {
        self.bus.pc = self.cpu.pc;
        self.bus.note_pc(self.cpu.pc);
        if !crate::generated::dispatch(&mut self.cpu, &mut self.bus) {
            self.cpu.step(&mut self.bus);
        }
    }

    pub(crate) fn run_frame(&mut self, max_steps: u64) -> u16 {
        let mut n = 0u64;
        loop {
            if n >= max_steps {
                return self.cpu.pc;
            }
            self.step();
            n += 1;
            let pc = self.cpu.pc;
            if pc == MAIN || pc == KEYLOOP {
                return pc;
            }
        }
    }

    /// 【P199e】Run **one routine** under the census instead of a frame of the main
    /// loop: the same prologue the routine-level harness uses
    /// ([`crate::domain_bomb_frame_tests::machine_frame`]), then step until the pulled
    /// return address is back on the PC. [`Ridden::attach`] already dropped the fused
    /// layer, so every pc the recorder sees is an instruction inside the ROM routine -
    /// which is what makes this the machine's half of a **placement** witness: a
    /// routine-level fixture that used to compare only end states can now say where in
    /// the frame's own store stream each RNG draw landed. Returns the steps taken; the
    /// pc it landed on is asserted here, so a case cannot silently run past its return.
    pub(crate) fn census_routine(
        &mut self,
        entry: u16,
        return_stub: u16,
        pulled_return: u16,
        max_steps: u64,
    ) -> u64 {
        self.cpu.pc = entry;
        self.cpu.sp = 0xfd;
        self.bus.inner.poke(0x01fe, pulled_return as u8);
        self.bus.inner.poke(0x01ff, (pulled_return >> 8) as u8);
        self.cpu.crashed = false;
        self.cpu.reset_pending = false;
        self.cpu.pending_nmi = false;
        self.cpu.pending_irq = false;
        self.bus.begin_frame();
        let mut steps = 0u64;
        while self.cpu.pc != return_stub {
            assert!(
                steps < max_steps,
                "the routine at {entry:#06X} never returned to {return_stub:#04X} within {max_steps} steps"
            );
            self.step();
            steps += 1;
        }
        assert!(!self.cpu.crashed, "the routine crashed");
        assert!(!self.cpu.reset_pending, "the routine asked for a reset");
        steps
    }

    /// 【P199e】This window's RNG draws, one entry per draw (the
    /// [`CensusBus::logical_draws`] currency the placement witnesses speak).
    pub(crate) fn logical_draws(&self) -> Vec<Draw> {
        self.bus.logical_draws()
    }

    /// 【P199e】How many HIRES stores this window has taken so far.
    pub(crate) fn page_stores(&self) -> u64 {
        self.bus.page_stores
    }

    /// 【P196a】Open the bus's next frame window (the recorder half of a frame; the
    /// session's own door runs [`sabotage_domain::Screen::anchor_net`] for its side).
    pub(crate) fn begin_frame(&mut self) {
        self.bus.begin_frame();
    }

    /// 【P196a】This frame's page store stream, page offsets in store order.
    pub(crate) fn page_stream(&self) -> &[u16] {
        self.bus.page_stream()
    }

    /// 【P196a】This frame's page stores grouped by pc.
    pub(crate) fn page_sites(&self) -> &BTreeMap<u16, u64> {
        self.bus.page_sites()
    }

    /// 【P196a】The board's two button lines, read the way a session reads them.
    pub(crate) fn buttons(&self) -> [bool; 2] {
        [self.bus.inner.button[0], self.bus.inner.button[1]]
    }

    /// 【P196a】The board's own field snapshot, for a session adopting this life.
    pub(crate) fn snapshot(&self) -> sabotage_domain::DomainSnapshot {
        domain_export::snapshot(&self.bus.inner)
    }

    /// The page as the board's RAM holds it, for handing a mid-life session over.
    pub(crate) fn page(&self) -> Vec<u8> {
        self.bus.inner.ram[PAGE_LO..PAGE_HI].to_vec()
    }

    /// 【P200a】Read one byte of the board under the census. `Ridden` borrows the
    /// machine out of `SemanticMachine`, so the harness readers (`read_paras`,
    /// `peek`) cannot reach a census machine; end-state claims about *this* run —
    /// the byte `$550C` stored, the score pair the strip left alone — read through
    /// here instead of through a second untaped run.
    pub(crate) fn peek_ram(&self, addr: u16) -> u8 {
        self.bus.inner.ram[usize::from(addr)]
    }

    /// The RNG word straight out of `$42E5:$42E4`.
    pub(crate) fn rng_word(&self) -> u16 {
        let lo = u16::from(self.bus.inner.ram[RNG_WORD_LO as usize]);
        let hi = u16::from(self.bus.inner.ram[RNG_WORD_HI as usize]);
        lo | (hi << 8)
    }
}

/// Store census of a quiet life: every frame from the opening until the machine
/// leaves `MAIN` on its own. Returns one row per ridden frame — the pc it stopped on
/// and the frame's per-site store counts.
fn census_a_quiet_life(seed: u32) -> Vec<(u16, BTreeMap<u16, u64>)> {
    let mut r = Ridden::attach(boot_quiet_game(seed));
    let mut ride: Vec<(u16, BTreeMap<u16, u64>)> = Vec::new();
    loop {
        r.bus.begin_frame();
        let pc = r.run_frame(400_000);
        let mut sites: BTreeMap<u16, u64> = BTreeMap::new();
        for draw in &r.bus.draws {
            *sites.entry(draw.pc).or_default() += 1;
        }
        ride.push((pc, sites));
        assert!(ride.len() < 4_000, "the quiet player never died");
        if pc != MAIN {
            assert_eq!(
                pc,
                KEYLOOP,
                "frame {}: left MAIN to {pc:#06X}",
                ride.len() - 1
            );
            return ride;
        }
    }
}

/// The census itself, pinned: which sites write the RNG word in a life nobody
/// steers, and how the shrapnel step's fourteen pairs per frame sit inside them.
#[test]
fn a_quiet_life_stores_the_rng_word_at_six_sites_only() {
    let ride = census_a_quiet_life(0x8ACE);
    let mut sites: BTreeMap<u16, u64> = BTreeMap::new();
    for (_, frame_sites) in &ride {
        for (pc, count) in frame_sites {
            *sites.entry(*pc).or_default() += count;
        }
    }
    let total: u64 = sites.values().sum();
    println!(
        "quiet life: {} frames ridden, {total} stores at {} sites",
        ride.len(),
        sites.len()
    );
    for (pc, count) in &sites {
        println!("  ${pc:#06X}: {count}");
    }
    // Eight store sites, and no others: the fourteen-slot step's pair, the two
    // `+$7B` / `+$43` steps, the two `+$57`-shaped sites, and the `$61A9`/`$61AE`
    // pair. A new writer in the model or a new reader of the census trips this.
    assert_eq!(
        sites.keys().copied().collect::<Vec<_>>(),
        vec![
            0x44D8,
            0x4552,
            0x5169,
            0x5171,
            SHRAPNEL_RNG_LO_SITE,
            SHRAPNEL_RNG_HI_SITE,
            0x61A9,
            0x61AE
        ],
        "the RNG pair has a store site this census did not predict"
    );
    // Every ridden frame — including the last one, which leaves MAIN in the middle of
    // its own tail — carries exactly two stores per shrapnel slot. Nothing about the
    // step is conditional on a fragment being alive.
    for (index, (pc, frame_sites)) in ride.iter().enumerate() {
        let step: u64 = frame_sites
            .get(&SHRAPNEL_RNG_LO_SITE)
            .copied()
            .unwrap_or_default()
            + frame_sites
                .get(&SHRAPNEL_RNG_HI_SITE)
                .copied()
                .unwrap_or_default();
        assert_eq!(
            step, 28,
            "frame {index} (which stopped on {pc:#06X}) carried {step} stores at the \
             fourteen-slot step, not 28"
        );
    }
    // The shrapnel law is the writer: 10,080 of the ride's 20,385 stores.
    assert_eq!(sites[&SHRAPNEL_RNG_LO_SITE], 10_080);
    assert_eq!(sites[&SHRAPNEL_RNG_HI_SITE], 10_080);
    assert_eq!(total, 20_385);
}

/// The claim: on a ridden life, the domain's RNG window carries **one record per shrapnel
/// slot step, in slot order, with the word the machine stored after that step, at the place in
/// the frame's store stream where the machine stored it** - not merely the word it stored last.
#[test]
fn every_shrapnel_step_lands_on_the_domains_write_axis() {
    let mut r = Ridden::attach(boot_quiet_game(0x8ACE));
    let snapshot = domain_export::snapshot(&r.bus.inner);
    let page = Screen::from_page(&r.page()).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    game.arm_page_change_log();

    let mut unplaced_frames = 0u32;
    let mut unplaced_stores = 0u64;
    let mut store_total = 0u64;
    let mut frames = 0u32;
    loop {
        let buttons = [r.bus.inner.button[0], r.bus.inner.button[1]];
        // No key is ever pressed on either side, so the latch axis (【P178a】/【P182a】)
        // is not what this ride is for - and it could not be: the board's `$C000` still
        // holds the steer byte that opened the life, whose strobe the frame body has
        // long since cleared, while a session adopted mid-life has no key of its own.
        let _ = game.tick(0, buttons);
        r.bus.begin_frame();
        let pc = r.run_frame(400_000);
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frames}: left MAIN to {pc:#06X}");
            break;
        }
        let board = r.bus.shrapnel_words();
        let board_positions = r.bus.shrapnel_positions();
        let arrivals = game.rng_arrivals();
        assert_eq!(
            arrivals.overflow(),
            0,
            "frame {frames}: the frame outgrew the RNG window \
             ({} placed, {} overflowed)",
            arrivals.arrivals().len(),
            arrivals.overflow()
        );
        let domain: Vec<_> = arrivals
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::ShrapnelSlot)
            .collect();
        assert_eq!(
            domain.len(),
            board.len(),
            "frame {frames}: the machine stored the shrapnel step {} times while the \
             session placed {} arrivals",
            board.len(),
            domain.len()
        );
        assert_eq!(
            board_positions.len(),
            board.len(),
            "frame {frames}: the census saw {} shrapnel pairs but only {} low-byte stores",
            board.len(),
            board_positions.len()
        );
        for (slot, (arrival, word)) in domain.iter().zip(board.iter()).enumerate() {
            assert_eq!(
                usize::from(arrival.detail),
                slot,
                "frame {frames}: arrival {slot} names slot {}",
                arrival.detail
            );
            assert_eq!(
                arrival.rng_after, *word,
                "frame {frames} slot {slot}: the session drew {:04X} where the machine \
                 stored {word:04X}",
                arrival.rng_after
            );
            // 【P195a】the placement, in the shared currency: how many HIRES stores each
            // side had already taken when this draw landed.
            assert_eq!(
                arrival.stores_before, board_positions[slot],
                "frame {frames} slot {slot}: the machine had taken {} HIRES stores before \
                 this step while the session had taken {}",
                board_positions[slot], arrival.stores_before
            );
            // The two currencies stay in their lanes: a changed-byte count can lag a gross
            // one but never lead it, since every changed byte is also a store.
            assert!(
                u64::from(arrival.position) <= arrival.stores_before,
                "frame {frames} slot {slot}: the changed-byte position {} outran the gross \
                 store count {} - one of the two counters is not a frame count",
                arrival.position,
                arrival.stores_before
            );
        }
        // The frame totals, asserted not measured: if these two disagree, the per-slot
        // placements above cannot mean the same thing on both sides.
        assert_eq!(
            r.bus.page_stores,
            game.page().frame_store_count(),
            "frame {frames}: the machine stored {} HIRES bytes this frame while the session \
             counted {}",
            r.bus.page_stores,
            game.page().frame_store_count()
        );
        store_total += r.bus.page_stores;

        // The boundary half, re-checked here so a reader knows the per-draw stream sits
        // on top of a net equality rather than replacing it.
        assert_eq!(
            game.snapshot().rng_state,
            r.rng_word(),
            "frame {frames}: the RNG word drifted"
        );
        // 【P197a】the four sites this ride used to count instead of placing;
        // 【P198a】added the burst's pair, so every site except the shrapnel step is
        // placed and `other` is a zero the ride must keep proving.
        let placed_here = r
            .bus
            .logical_draws()
            .iter()
            .filter(|d| PLACED_SITES.contains(&d.pc))
            .count();
        let other = r
            .bus
            .logical_draws()
            .iter()
            .filter(|d| {
                d.pc != SHRAPNEL_RNG_LO_SITE
                    && d.pc != SHRAPNEL_RNG_HI_SITE
                    && !PLACED_SITES.contains(&d.pc)
            })
            .count();
        if other > 0 {
            unplaced_frames += 1;
            unplaced_stores += other as u64;
        }
        assert_eq!(
            arrivals.arrivals().len(),
            domain.len() + placed_here,
            "frame {frames}: the window carried {} arrivals beyond the {} shrapnel steps \
             and {} drop/create stores it accounts for",
            arrivals.arrivals().len(),
            domain.len(),
            placed_here
        );
        frames += 1;
        assert!(frames < 4_000, "the quiet player never died");
    }
    // The ride's own shape, pinned: this life, this many frames, this many page stores on
    // each side, and this much of the RNG stream the window deliberately does not place.
    assert_eq!(frames, 719, "the ridden life changed length");
    assert_eq!(
        store_total, 274_810,
        "the ride's HIRES store stream changed size"
    );
    assert_eq!(
        (unplaced_frames, unplaced_stores),
        (0, 0),
        "the unplaced RNG sites moved: {} frames carrying {} draws; 【P197a】 pinned 1/36 \
         and 【P198a】 closed the burst to 0/0 on this ride - a new unplaced store is a \
         new site, not this life",
        unplaced_frames,
        unplaced_stores
    );
    println!(
        "ridden {frames} frames / {store_total} HIRES stores on both sides; {} frames carry \
         {} RNG stores the window does not place",
        unplaced_frames, unplaced_stores
    );
}

/// `$44D8`: the drop selection's rotation of the RNG **high** byte, logged by the domain
/// as [`RngWriter::FlierDropRotate`] (【P197a】).
const PARA_ROTATE_SITE: u16 = 0x44D8;
/// `$4552`: the drop gate's `+$57`, logged as [`RngWriter::ParaDropGate`].
const PARA_GATE_SITE: u16 = 0x4552;
/// `$61A9`: the flier-creation step's low store.
const CREATE_LO_SITE: u16 = 0x61A9;
/// `$61AE`: the same step's high store, which the machine makes only on a carry.
const CREATE_HI_SITE: u16 = 0x61AE;
/// `$5169`/`$5171`: the burst's `+$7B` step, placed by 【P198a】 at the gun-explode call
/// (`add_shrapnel` hands its chain back through `ShrapnelSpawnResult::steps`).
pub(crate) const BURST_RNG_LO_SITE: u16 = 0x5169;
/// `$5171`: that step's high byte.
pub(crate) const BURST_RNG_HI_SITE: u16 = 0x5171;
/// 【P199b】`$5BC1`: the score delta XOR-ed into the RNG low byte inside
/// `IncreaseScore`. The domain's twin is [`RngWriter::IncreaseScoreXor`].
pub(crate) const SCORE_XOR_SITE: u16 = 0x5BC1;
/// 【P199b】`$5E3B`/`$5E4D`/`$5E58`: the three muzzle-mix stores of `fire_shell`
/// (low, high, low). The domain's twin is [`RngWriter::MuzzleMix`].
const MUZZLE_MIX_SITES: [u16; 3] = [0x5E3B, 0x5E4D, 0x5E58];

/// Every site the domain now places an arrival for besides the shrapnel step: four from
/// 【P197a】 and the burst's pair from 【P198a】. The order also indexes `placed` below.
const PLACED_SITES: [u16; 6] = [
    PARA_ROTATE_SITE,
    PARA_GATE_SITE,
    CREATE_LO_SITE,
    CREATE_HI_SITE,
    BURST_RNG_LO_SITE,
    BURST_RNG_HI_SITE,
];

/// 【P197a】the four sites 【P195a】 counted instead of placing are placed, and 【P198a】
/// added the burst's pair: on a ridden life, every store at
/// `$44D8`/`$4552`/`$61A9`/`$61AE`/`$5169`/`$5171` has a domain arrival of the right
/// writer, carrying the byte the machine stored, at the frame position the machine had
/// reached - **and the six interleave in the same order on both sides**, which no
/// per-site count could show.
#[test]
fn the_drop_and_create_sites_land_on_the_axis() {
    let mut r = Ridden::attach(boot_quiet_game(0x8ACE));
    let snapshot = domain_export::snapshot(&r.bus.inner);
    let page = Screen::from_page(&r.page()).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    game.arm_page_change_log();

    let mut placed = [0u64; 6];
    let mut busiest_frame = 0usize;
    let mut unplaced_frames = 0u32;
    let mut unplaced_stores = 0u64;
    let mut frames = 0u32;
    loop {
        let buttons = [r.bus.inner.button[0], r.bus.inner.button[1]];
        let _ = game.tick(0, buttons);
        r.bus.begin_frame();
        let pc = r.run_frame(400_000);
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frames}: left MAIN to {pc:#06X}");
            break;
        }
        let arrivals = game.rng_arrivals();
        assert_eq!(
            arrivals.overflow(),
            0,
            "frame {frames}: the frame outgrew the RNG window \
             ({} placed, {} overflowed)",
            arrivals.arrivals().len(),
            arrivals.overflow()
        );
        busiest_frame = busiest_frame.max(arrivals.arrivals().len());
        let draws = r.bus.logical_draws();
        let board: Vec<_> = draws
            .iter()
            .filter(|draw| PLACED_SITES.contains(&draw.pc))
            .collect();
        let domain: Vec<_> = arrivals
            .arrivals()
            .iter()
            .filter(|arrival| {
                matches!(
                    arrival.writer,
                    RngWriter::FlierDropRotate
                        | RngWriter::ParaDropGate
                        | RngWriter::FlierCreateStep
                        | RngWriter::ShrapnelBurst
                )
            })
            .collect();
        assert_eq!(
            domain.len(),
            board.len(),
            "frame {frames}: the machine stored at the placed sites {} times while the \
             session logged {} arrivals",
            board.len(),
            domain.len()
        );
        // The burst's `detail` is the store ordinal within the call; on this ride every
        // burst call sits inside one frame, so the frame's counter follows it.
        let mut burst_seen = 0u8;
        for (index, (arrival, draw)) in domain.iter().zip(board.iter()).enumerate() {
            let (writer, addr, low_byte) = match draw.pc {
                PARA_ROTATE_SITE => (RngWriter::FlierDropRotate, RNG_WORD_HI, false),
                PARA_GATE_SITE => (RngWriter::ParaDropGate, RNG_WORD_LO, true),
                CREATE_LO_SITE => (RngWriter::FlierCreateStep, RNG_WORD_LO, true),
                CREATE_HI_SITE => (RngWriter::FlierCreateStep, RNG_WORD_HI, false),
                BURST_RNG_LO_SITE => (RngWriter::ShrapnelBurst, RNG_WORD_LO, true),
                BURST_RNG_HI_SITE => (RngWriter::ShrapnelBurst, RNG_WORD_HI, false),
                other => unreachable!("{other:#06X} is not a placed site"),
            };
            assert_eq!(
                arrival.writer, writer,
                "frame {frames} store {index}: the machine wrote ${:#06X} while the \
                 session logged {:?}",
                draw.pc, arrival.writer
            );
            assert_eq!(
                draw.addr, addr,
                "frame {frames} store {index}: ${:#06X} wrote to ${:#06X}, not ${addr:#06X}",
                draw.pc, draw.addr
            );
            let stored = if low_byte {
                arrival.rng_after as u8
            } else {
                (arrival.rng_after >> 8) as u8
            };
            assert_eq!(
                draw.val, stored,
                "frame {frames} store {index}: the machine stored {:#04X} where the \
                 session's word {:04X} says {stored:#04X}",
                draw.val, arrival.rng_after
            );
            assert_eq!(
                arrival.stores_before, draw.page_before,
                "frame {frames} store {index} (${:#06X}): the machine had taken {} HIRES \
                 stores before this draw while the session had taken {}",
                draw.pc, draw.page_before, arrival.stores_before
            );
            if draw.pc == CREATE_LO_SITE {
                assert_eq!(arrival.detail, 0, "frame {frames} store {index}");
            } else if draw.pc == CREATE_HI_SITE {
                assert_eq!(
                    arrival.detail, 1,
                    "frame {frames} store {index}: a high store logged as detail {}",
                    arrival.detail
                );
            } else if draw.pc == BURST_RNG_LO_SITE || draw.pc == BURST_RNG_HI_SITE {
                assert_eq!(
                    arrival.detail, burst_seen,
                    "frame {frames} store {index}: the burst's store {} logged as \
                     detail {}",
                    burst_seen, arrival.detail
                );
                burst_seen += 1;
            }
            let which = PLACED_SITES
                .iter()
                .position(|site| *site == draw.pc)
                .expect("a placed site");
            placed[which] += 1;
        }
        // 【P198a】nothing is deliberately unplaced on this ride: the burst is placed, so
        // every store of the eight sites is either the shrapnel step or a placed writer.
        // The counter stays exactly so that a ninth site, or a burst call whose chain was
        // dropped by a pageless caller inside a *ridden* frame, cannot slip through.
        let other = draws
            .iter()
            .filter(|draw| {
                !PLACED_SITES.contains(&draw.pc)
                    && draw.pc != SHRAPNEL_RNG_LO_SITE
                    && draw.pc != SHRAPNEL_RNG_HI_SITE
            })
            .count();
        assert_eq!(
            other, 0,
            "frame {frames}: {other} RNG stores at sites no arrival and no gap covers"
        );
        unplaced_stores += other as u64;
        if other > 0 {
            unplaced_frames += 1;
        }
        frames += 1;
        assert!(frames < 4_000, "the quiet player never died");
    }
    // The ride's own shape, pinned: who wrote, how often, and what is still a gap.
    assert_eq!(frames, 719, "the ridden life changed length");
    assert_eq!(
        placed,
        [
            PARA_PLACED_STORES,
            GATE_PLACED_STORES,
            CREATE_LO_STORES,
            CREATE_HI_STORES,
            BURST_LO_STORES,
            BURST_HI_STORES
        ],
        "the placed sites moved: rotate {} / gate {} / create-low {} / create-high {} / \
         burst-low {} / burst-high {}",
        placed[0],
        placed[1],
        placed[2],
        placed[3],
        placed[4],
        placed[5]
    );
    // 【P198a】the gap 【P197a】 pinned at 1 frame / 36 stores is closed **on this ride**:
    // the gun-explode call holds the page and the window places every one of the burst's
    // 36 stores (they are counted in `placed` just above). Zero here is this ride's
    // reading, nothing more - the other five `add_shrapnel` calls hold no page, and a
    // quiet life never runs them, so their draws stay named gaps in the domain rather
    // than anything this witness has now "proven away".
    assert_eq!(
        (unplaced_frames, unplaced_stores),
        (BURST_GAP_FRAMES, BURST_GAP_STORES),
        "the placed axis grew a hole: {} frames carrying {} unplaced stores, pinned \
         {BURST_GAP_FRAMES}/{BURST_GAP_STORES} by 【P198a】 after the burst was placed",
        unplaced_frames,
        unplaced_stores
    );
    println!(
        "placed sites over {frames} frames: rotate {} / gate {} / create-low {} / \
         create-high {} / burst-low {} / burst-high {}; busiest frame carried {} arrivals; \
         unplaced stores {unplaced_frames} frames / {unplaced_stores} stores",
        placed[0], placed[1], placed[2], placed[3], placed[4], placed[5], busiest_frame
    );
}

/// The four placed sites' store counts on this ride, measured on 【P197a】's run. The
/// low/high split at the creation site is the machine's carry, not a sampling choice:
/// fifty create attempts store their low byte, ten of them carry into the high.
const PARA_PLACED_STORES: u64 = 96;
/// `$4552` on the same ride.
const GATE_PLACED_STORES: u64 = 23;
/// `$61A9`: every create attempt stores its low byte.
const CREATE_LO_STORES: u64 = 50;
/// `$61AE`: only the carried ones store the high byte - ten of the fifty, in the
/// machine's own ratio rather than a sampling choice.
const CREATE_HI_STORES: u64 = 10;
/// `$5169` on the same ride, after 【P198a】 placed it: the one burst call this life makes
/// (its death frame) stores its low byte eighteen times - one per fragment of the
/// eighteen-fragment gun burst, the named ceiling of the `$52D0` count table.
const BURST_LO_STORES: u64 = 18;
/// `$5171`: every one of those steps carried into the high byte's `+$CF`, so the burst
/// places its full two stores per fragment: eighteen of thirty-six.
const BURST_HI_STORES: u64 = 18;
/// What the placed axis still does not cover on this ride: nothing, since 【P198a】
/// placed the burst. This is the ride's reading, not a proof about the five pageless
/// `add_shrapnel` calls this life never reaches.
const BURST_GAP_FRAMES: u32 = 0;
/// Stores in those frames.
const BURST_GAP_STORES: u64 = 0;

/// 【P199a】the firing ride, first pass: the same adopted session and the same bus
/// census as the two quiet-life witnesses, but here the session shoots the shipped
/// volley law, so the kill side of the frame actually runs - the score delta XOR
/// (`$5BBE`, writer [`RngWriter::IncreaseScoreXor`]) and the burst calls behind a
/// shell's tails, which the quiet life never reached. This first run measures: the
/// site census may grow past the quiet life's eight, and every store the placed axis
/// does not yet date is counted, per frame, as a named gap rather than folded into
/// the placed total.
#[test]
fn a_firing_life_censuses_the_kill_side_sites() {
    use crate::domain_survival_bot_tests::{decide, BotHistory, BotView, Latch};
    let mut r = Ridden::attach(boot_quiet_game(0x8ACE));
    let snapshot = domain_export::snapshot(&r.bus.inner);
    let page = Screen::from_page(&r.page()).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    game.arm_page_change_log();

    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut sites: BTreeMap<u16, u64> = BTreeMap::new();
    let mut frames = 0u32;
    let mut shots = 0u32;
    let mut max_arrivals = 0usize;
    // 【P199c】Stores at `$5169`/`$5171` the machine made that no ShrapnelBurst
    // arrival dates. 【P199a】measured this at 106 frames carrying 2,184 draws - the
    // five burst calls the domain ran without a page; the five are now wired, so the
    // pair is a zero that the per-frame count assert below has to keep earning.
    let mut burst_gap_frames = 0u32;
    let mut burst_gap_stores = 0u64;
    // Draws at sites the quiet-life census never listed (the score XOR and anything
    // else firing turns on), and the arrivals the domain put there.
    let mut new_site_frames = 0u32;
    let mut new_site_draws = 0u64;
    let mut score_arrivals = 0u64;
    let mut burst_matched = 0u64;
    let mut muzzle_matched = 0u64;
    let mut score_matched = 0u64;
    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            let snap = game.snapshot();
            let live_shells = snap.shells.iter().filter(|s| s.is_active()).count();
            if key == 0x20 && snap.exploding_gun_counter == 0 && live_shells < 8 {
                shots += 1;
            }
            r.bus.inner.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [r.bus.inner.button[0], r.bus.inner.button[1]];
        let _ = game.tick(0, buttons);
        latch.advance();
        r.bus.begin_frame();
        let pc = r.run_frame(400_000);
        r.bus.inner.key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frames}: left MAIN to {pc:#06X}");
            break;
        }

        // The two sides must still agree about the word and the page at every
        // boundary: if firing moved the world differently on each side, everything
        // placed below stops meaning the same thing.
        assert_eq!(
            game.snapshot().rng_state,
            r.rng_word(),
            "frame {frames}: the RNG word drifted"
        );
        assert_eq!(
            r.bus.page_stores,
            game.page().frame_store_count(),
            "frame {frames}: the machine stored {} HIRES bytes this frame while the \
             session counted {}",
            r.bus.page_stores,
            game.page().frame_store_count()
        );

        // The per-slot axis survives a life under fire unchanged.
        let board = r.bus.shrapnel_words();
        let board_positions = r.bus.shrapnel_positions();
        let arrivals = game.rng_arrivals();
        assert_eq!(
            arrivals.overflow(),
            0,
            "frame {frames}: the frame outgrew the RNG window \
             ({} placed, {} overflowed)",
            arrivals.arrivals().len(),
            arrivals.overflow()
        );
        max_arrivals = max_arrivals.max(arrivals.arrivals().len());
        let domain: Vec<_> = arrivals
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::ShrapnelSlot)
            .collect();
        assert_eq!(
            domain.len(),
            board.len(),
            "frame {frames}: the machine stored the shrapnel step {} times while the \
             session placed {} arrivals",
            board.len(),
            domain.len()
        );
        for (slot, (arrival, word)) in domain.iter().zip(board.iter()).enumerate() {
            assert_eq!(
                arrival.rng_after, *word,
                "frame {frames} slot {slot}: the session drew {:04X} where the machine \
                 stored {word:04X}",
                arrival.rng_after
            );
            assert_eq!(
                arrival.stores_before, board_positions[slot],
                "frame {frames} slot {slot}: the machine had taken {} HIRES stores before \
                 this step while the session had taken {}",
                board_positions[slot], arrival.stores_before
            );
        }

        let draws = r.bus.logical_draws();
        for draw in &draws {
            *sites.entry(draw.pc).or_default() += 1;
        }

        // 【P199b】the muzzle triple, placed: every store at `$5E3B`/`$5E4D`/`$5E58`
        // has a MuzzleMix arrival of the right detail, carrying the byte the machine
        // stored (low, high, low) at the frame position the machine had reached.
        let muzzle_draws: Vec<_> = draws
            .iter()
            .filter(|d| MUZZLE_MIX_SITES.contains(&d.pc))
            .collect();
        let muzzle_stamps: Vec<_> = arrivals
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::MuzzleMix)
            .collect();
        assert_eq!(
            muzzle_stamps.len(),
            muzzle_draws.len(),
            "frame {frames}: the machine stored the muzzle mixes {} times while the \
             session stamped {}",
            muzzle_draws.len(),
            muzzle_stamps.len()
        );
        for (arrival, draw) in muzzle_stamps.iter().zip(muzzle_draws.iter()) {
            assert_eq!(
                arrival.stores_before, draw.page_before,
                "frame {frames}: a muzzle mix sits at {} page stores on the session's \
                 side and {} on the machine's",
                arrival.stores_before, draw.page_before
            );
            let stored = if arrival.detail == 1 {
                (arrival.rng_after >> 8) as u8
            } else {
                arrival.rng_after as u8
            };
            assert_eq!(
                stored, draw.val,
                "frame {frames}: the session's mix {} left {stored:#04X} where the \
                 machine stored {:#04X}",
                arrival.detail, draw.val
            );
        }
        muzzle_matched += muzzle_stamps.len() as u64;

        // 【P199b】the score delta's XOR, placed byte for byte at `$5BC1`.
        let score_draws: Vec<_> = draws.iter().filter(|d| d.pc == SCORE_XOR_SITE).collect();
        let score_stamps: Vec<_> = arrivals
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::IncreaseScoreXor)
            .collect();
        assert_eq!(
            score_stamps.len(),
            score_draws.len(),
            "frame {frames}: the machine stored {} score XORs while the session \
             stamped {}",
            score_draws.len(),
            score_stamps.len()
        );
        for (arrival, draw) in score_stamps.iter().zip(score_draws.iter()) {
            assert_eq!(
                arrival.stores_before, draw.page_before,
                "frame {frames}: the score XOR sits at {} page stores on the session's \
                 side and {} on the machine's",
                arrival.stores_before, draw.page_before
            );
            assert_eq!(
                arrival.rng_after as u8, draw.val,
                "frame {frames}: the session's score XOR left {:#04X} where the machine \
                 stored {:#04X}",
                arrival.rng_after as u8, draw.val
            );
        }
        score_matched += score_stamps.len() as u64;
        // 【P199c】the burst chains, placed store for store. The machine's `$5169`
        // (low byte) and `$5171` (high byte) stores in bus order pair one-for-one
        // with the session's ShrapnelBurst arrivals, whichever of the six `add_shrapnel`
        // calls made them - so the check covers the gun-explode chain 【P198a】 dated
        // *and* the five calls it left unplaced: a shell's para/bomb/flier tails, a
        // shrapnel tail's own burst, a para landing or pair-mark, and a bomb's own
        // death tail. Undated draws, if any remained, count as a named gap.
        let burst_draws: Vec<_> = draws
            .iter()
            .filter(|d| d.pc == BURST_RNG_LO_SITE || d.pc == BURST_RNG_HI_SITE)
            .collect();
        let burst_stamps: Vec<_> = arrivals
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::ShrapnelBurst)
            .collect();
        if burst_draws.len() > burst_stamps.len() {
            burst_gap_frames += 1;
            burst_gap_stores += (burst_draws.len() - burst_stamps.len()) as u64;
        }
        assert_eq!(
            burst_stamps.len(),
            burst_draws.len(),
            "frame {frames}: the machine stored the burst's RNG word {} times while the \
             session stamped {}",
            burst_draws.len(),
            burst_stamps.len()
        );
        for (arrival, draw) in burst_stamps.iter().zip(burst_draws.iter()) {
            let low = draw.pc == BURST_RNG_LO_SITE;
            assert_eq!(
                draw.addr,
                if low { RNG_WORD_LO } else { RNG_WORD_HI },
                "frame {frames}: a burst store at ${:#06X} wrote ${:#06X}",
                draw.pc,
                draw.addr
            );
            assert_eq!(
                arrival.stores_before, draw.page_before,
                "frame {frames}: a burst store sits at {} page stores on the session's \
                 side and {} on the machine's",
                arrival.stores_before, draw.page_before
            );
            let stored = if low {
                arrival.rng_after as u8
            } else {
                (arrival.rng_after >> 8) as u8
            };
            assert_eq!(
                stored, draw.val,
                "frame {frames}: the session's burst left {stored:#04X} where the machine \
                 stored {:#04X}",
                draw.val
            );
        }
        burst_matched += burst_stamps.len() as u64;
        let quiet_sites = [
            PARA_ROTATE_SITE,
            PARA_GATE_SITE,
            CREATE_LO_SITE,
            CREATE_HI_SITE,
            BURST_RNG_LO_SITE,
            BURST_RNG_HI_SITE,
            SHRAPNEL_RNG_LO_SITE,
            SHRAPNEL_RNG_HI_SITE,
        ];
        let fresh = draws
            .iter()
            .filter(|d| !quiet_sites.contains(&d.pc))
            .count();
        if fresh > 0 {
            new_site_frames += 1;
            new_site_draws += fresh as u64;
        }
        score_arrivals += arrivals
            .arrivals()
            .iter()
            .filter(|a| a.writer == RngWriter::IncreaseScoreXor)
            .count() as u64;

        frames += 1;
        assert!(frames < 12_000, "the firing player never died");
    }
    let score_end = game.snapshot().score.value();
    println!(
        "firing ride: {frames} frames / {shots} shots / score {score_end} (BCD) / {} sites; \
         burst gaps {burst_gap_frames} frames carrying {burst_gap_stores} undated draws; \
         fresh sites {new_site_frames} frames carrying {new_site_draws} draws; \
         IncreaseScoreXor arrivals {score_arrivals}; busiest frame {max_arrivals} arrivals",
        sites.len()
    );
    for (pc, count) in &sites {
        println!("  ${pc:#06X}: {count}");
    }
    // The ride's shape, measured then pinned: this is the same 5,128-frame board-ride
    // length the 【P114a】 family pins, reached here by the volley law from an adopted
    // mid-life start - a coincidence worth a pin precisely because it is checkable.
    assert_eq!(frames, 5_128, "the firing ride changed length");
    assert_eq!(
        shots, 975,
        "the volley law fired a different number of times"
    );
    assert_eq!(score_end, 14, "the ride's final score moved");
    // Twelve sites, four more than the quiet life's eight: the score delta's XOR
    // store and three sites in the kill-tail territory, all named by pc here and by
    // routine not yet.
    assert_eq!(
        sites.keys().copied().collect::<Vec<_>>(),
        vec![
            PARA_ROTATE_SITE,
            PARA_GATE_SITE,
            BURST_RNG_LO_SITE,
            BURST_RNG_HI_SITE,
            SHRAPNEL_RNG_LO_SITE,
            SHRAPNEL_RNG_HI_SITE,
            0x5BC1,
            0x5E3B,
            0x5E4D,
            0x5E58,
            CREATE_LO_SITE,
            CREATE_HI_SITE
        ],
        "the firing ride grew a store site beyond the twelve pinned here"
    );
    // The score XOR fires once per scoring event and the domain stamped once per
    // scoring event - counts agree before any placement is claimed.
    assert_eq!(sites[&0x5BC1], 95, "the score-XOR site's store count moved");
    assert_eq!(
        score_arrivals, 95,
        "IncreaseScoreXor arrivals no longer match the $5BC1 stores 1:1"
    );
    // 【P199b】both kill-side writers are now placed store for store, not merely
    // counted: every one of the 95 score XORs and 3,585 muzzle-mix stores matched
    // byte AND frame position against the bus census.
    assert_eq!(
        score_matched, 95,
        "not every score XOR was placed-and-matched"
    );
    assert_eq!(
        muzzle_matched, 3_585,
        "not every muzzle mix was placed-and-matched"
    );
    assert_eq!(new_site_frames, 1_246, "the fresh-site frames moved");
    assert_eq!(new_site_draws, 3_680, "the fresh-site draws moved");
    // 【P199c】Every burst store the ride's machine made is now dated and matched:
    // 1,107 low and 1,107 high, which is the census above's own count for those two
    // sites, so the placed chain and the bus agree without a remainder.
    assert_eq!(
        burst_matched, 2_214,
        "not every burst store was placed-and-matched"
    );
    // The kill tails' three sibling sites store in equal measure - one draw each per
    // tail event - which is what makes them a triple worth naming together.
    assert_eq!(sites[&0x5E3B], 1_195, "the $5E3B site's count moved");
    assert_eq!(sites[&0x5E4D], 1_195, "the $5E4D site's count moved");
    assert_eq!(sites[&0x5E58], 1_195, "the $5E58 site's count moved");
    // The gap 【P199a】 named is closed: no frame carries a burst store the session
    // failed to date. A ride that reaches a burst call the domain still cannot date
    // would move this pair off zero, which is why the pair stays pinned rather than
    // being deleted along with the counting code.
    assert_eq!(
        (burst_gap_frames, burst_gap_stores),
        (BURST_GAP_FRAMES, BURST_GAP_STORES),
        "an unplaced burst call came back on the firing ride"
    );
    // 【P199c】the frame that carries a bomb's or a tail's burst next to its own slot
    // steps loads the window harder than the quiet life's death frame did: 78, which
    // is why `RNG_ARRIVAL_CAPACITY` grew from 64 to 128.
    assert_eq!(max_arrivals, 78, "the busiest frame's window load moved");
}
