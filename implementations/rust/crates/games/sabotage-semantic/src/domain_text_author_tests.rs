//! P83a: **who writes the text page?** — a store census on `$0400-$07FF`.
//!
//! [`crate::domain_title_screen_tests`] proved the attract screen is *unchanged*
//! across a whole life: 446 frame boundaries on which `hash(0x400,0x800)` never
//! moved. That is a statement about **net change**, and it has a hole the module
//! itself named: a writer that stored back the byte already there would not show,
//! and neither would a writer that painted a glyph and another writer that painted
//! it back inside one frame. P82a closed the HIRES page's equivalent question the
//! same way it closed the others — by counting stores instead of diffs — and left
//! this one open. This module closes it.
//!
//! # The instrument
//!
//! A [`Bus`] wrapper around the machine's own `Apple2Bus` that sees **every** store
//! the CPU performs — the bus is the only path a 6502 store takes — and keeps the
//! ones whose address lands in `$0400-$07FF`, each attributed to the address of the
//! instruction that performed it. Attribution needs no address table: the census
//! driver sets the wrapper's `pc` to `cpu.pc` immediately before each step, and a
//! step is exactly one instruction with the fused layer off.
//!
//! Two modes, because they answer different questions:
//!
//! * **fused** (the layer on) is cheap and wide: it rides a whole game on eight
//!   seeds, and every store is attributed to the arm that performed it.
//! * **defused** (layer off, `defuse_routines(true)`) is expensive and exact: the
//!   PC visits every address the fused arm swallows, so each store is attributed to
//!   the *instruction* — which is how the writer set is named down to opcodes.
//!
//! Both modes are checked for **innocence**: the same ride run with the wrapper and
//! without it must land on the same frame-boundary PC with the same RAM and the same
//! cycle count. A census that perturbs the game would prove nothing.
//!
//! And both carry a **liveness** control: the wrapper counts stores into the HIRES
//! page in the same run. A zero in the text window means something only because the
//! same counter is loudly non-zero one page over.
//!
//! # What the census found (measured, this module is the witness)
//!
//! * **Boot.** Two instructions own the page, defused and opcode-exact:
//!   `$6D9C`, the blank-fill pass of the title script at `$6D8C`, and `$719E`,
//!   `output_char` — 1650 stores, 1508 of them moving a byte, every address a
//!   visible cell of the 24x40 grid.
//! * **Play.** Zero. Ten live rides and not one store lands in the window
//!   while a game is playing.
//! * **Death.** The hidden writer the hash witnesses could not see: on the
//!   game-over frame the machine warm-reboots through `$400E` (WARM_INIT) and
//!   the two boot printers run again — same sites, same 960+690 stores, 1096
//!   bytes moving mid-frame — and, in these rides (all of which died on a
//!   score of `0`), reproduce the page byte for byte. 【P84a】the identity is
//!   the *score*, not a reset: warm init clears nothing — it compares the
//!   score into the high score and prints the **live** score, so a death at
//!   `0500` reprints a page the boot never showed
//!   (`domain_game_over_tests`). Every frame-boundary hash witness stayed
//!   silent through it; only a store census sees this frame at all.
//! * **Restart.** `Y` at the key loop starts life two without printing: the
//!   counter stands still from the reboot onward.
//!
//! What this module does **not** prove is listed on the tests below.

use crate::domain_tick_frame_tests::{boot_quiet_game, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN, WARM_INIT};
use apple2_machine::bus::{Apple2Bus, Bus};
use apple2_machine::cpu::Cpu;
use std::collections::BTreeMap;

/// The text page, exactly as `Snapshot::text` hashes it.
const TEXT_LO: usize = 0x0400;
const TEXT_HI: usize = 0x0800;
/// The HIRES page: the liveness control's window.
const PAGE_LO: usize = 0x2000;
const PAGE_HI: usize = 0x4000;

/// One store into the text page: which instruction, which byte, what value, and
/// whether the byte moved (`false` = the store rewrote what was already there, the
/// case a page-diff witness is blind to).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Store {
    pc: u16,
    addr: u16,
    val: u8,
    moved: bool,
}

/// Everything the wrapper learned about one storing instruction.
#[derive(Clone, Debug, Default)]
struct Site {
    stores: u64,
    moved: u64,
    addrs: Vec<u16>,
    values: Vec<u8>,
}

/// The machine's bus behind a store recorder. Nothing else is added: reads,
/// `read_const` and every hook go straight through, so the cycle count and the
/// soft-switch behaviour are the machine's own.
struct CensusBus {
    inner: Apple2Bus,
    /// The address of the instruction being executed, written by [`Census::step`].
    pc: u16,
    window: Vec<Store>,
    sites: BTreeMap<u16, Site>,
    text_stores: u64,
    page_stores: u64,
    all_stores: u64,
}

impl CensusBus {
    fn new(inner: Apple2Bus) -> Self {
        Self {
            inner,
            pc: 0,
            window: Vec::new(),
            sites: BTreeMap::new(),
            text_stores: 0,
            page_stores: 0,
            all_stores: 0,
        }
    }
}

impl Bus for CensusBus {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.inner.read(addr)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.all_stores += 1;
        let addr16 = addr;
        if (TEXT_LO as u16..TEXT_HI as u16).contains(&addr16) {
            // `peek` is a direct RAM read: recording must not add a bus cycle.
            let before = self.inner.peek(addr16);
            self.text_stores += 1;
            let moved = before != val;
            self.window.push(Store {
                pc: self.pc,
                addr: addr16,
                val,
                moved,
            });
            let site = self.sites.entry(self.pc).or_default();
            site.stores += 1;
            site.moved += u64::from(moved);
            if !site.addrs.contains(&addr16) {
                site.addrs.push(addr16);
            }
            if !site.values.contains(&val) {
                site.values.push(val);
            }
        }
        if (PAGE_LO as u16..PAGE_HI as u16).contains(&addr16) {
            self.page_stores += 1;
        }
        self.inner.write(addr16, val);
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

/// A machine whose bus records stores. Built from a [`SemanticMachine`] in any
/// state, so a census can start at boot or in mid-life.
struct Census {
    cpu: Cpu,
    bus: CensusBus,
    code_mask: Box<[u8; 0xc000]>,
    defused: bool,
}

impl Census {
    fn attach(m: SemanticMachine, defused: bool) -> Self {
        let SemanticMachine {
            cpu,
            bus,
            fb: _,
            code_mask,
            defused: was_defused,
        } = m;
        Self {
            cpu,
            bus: CensusBus::new(bus),
            code_mask,
            defused: defused || was_defused,
        }
    }

    /// One instruction, dispatched exactly the way [`SemanticMachine::step`]
    /// dispatches it, with the instruction's address handed to the recorder first.
    fn step(&mut self) {
        self.bus.pc = self.cpu.pc;
        if !self.defused && crate::semantic_routines::dispatch(&mut self.cpu, &mut self.bus) {
            return;
        }
        if !crate::generated::dispatch(&mut self.cpu, &mut self.bus) {
            self.cpu.step(&mut self.bus);
        }
    }

    /// The machine's own frame boundary: at least one instruction, stop on
    /// `MAIN`/`KEYLOOP`.
    fn run_frame(&mut self, max_steps: u64) -> u16 {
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

    fn run_until(&mut self, target: u16, max_steps: u64) -> u16 {
        let mut n = 0u64;
        while self.cpu.pc != target && n < max_steps {
            self.step();
            n += 1;
        }
        self.cpu.pc
    }

    fn key_down(&mut self, ascii: u8) {
        self.bus.inner.key_down(ascii);
    }
    fn key_up(&mut self) {
        self.bus.inner.key_up();
    }
    fn set_paddle(&mut self, i: usize, v: f64) {
        self.bus.inner.set_paddle(i, v);
    }
    fn button_down(&mut self, i: usize, state: bool) {
        self.bus.inner.button_down(i, state);
    }
    /// FNV over the text window: the page as `Snapshot::text` sees it.
    fn text_hash(&self) -> u32 {
        let mut h: u32 = 0x811c_9dc5;
        for a in TEXT_LO..TEXT_HI {
            h ^= self.bus.inner.ram[a] as u32;
            h = h.wrapping_mul(0x0100_0193);
        }
        h
    }
    /// The machine's own RAM hash, code ranges skipped the way
    /// [`SemanticMachine::hash`] skips them, so the two sides hash the same window.
    fn ram_hash(&self) -> u32 {
        let mut h: u32 = 0x811c_9dc5;
        for a in 0..0xc000 {
            if self.code_mask[a] == 0 {
                h ^= self.bus.inner.ram[a] as u32;
                h = h.wrapping_mul(0x0100_0193);
            }
        }
        h
    }
    fn snapshot_eq(&self, plain: &SemanticMachine) -> Vec<String> {
        let mut diffs = Vec::new();
        if self.cpu.pc != plain.cpu.pc {
            diffs.push(format!("pc {:04x} vs {:04x}", self.cpu.pc, plain.cpu.pc));
        }
        if self.cpu.sp != plain.cpu.sp {
            diffs.push(format!("sp {:02x} vs {:02x}", self.cpu.sp, plain.cpu.sp));
        }
        if self.bus.inner.accesses != plain.bus.accesses {
            diffs.push(format!(
                "cycles {} vs {}",
                self.bus.inner.accesses, plain.bus.accesses
            ));
        }
        if self.ram_hash() != plain.hash(0x0000, 0xc000) {
            diffs.push("ram".to_string());
        }
        diffs
    }
}

/// Cold boot under the census, parked in the key loop. `high_score` is seeded where
/// `boot_to_title` seeds it, at `WARM_INIT`.
fn censored_boot(high_score: u32, defused: bool) -> Census {
    let mut c = Census::attach(SemanticMachine::new(), defused);
    assert_eq!(
        c.run_until(WARM_INIT, 2_000_000),
        WARM_INIT,
        "the census machine should reach warm init"
    );
    // Write the BCD pair the way `SemanticMachine::set_high_score` does.
    let two = |v: u8| ((v / 10) << 4) | (v % 10);
    let score = (high_score % 10000) as u16;
    c.bus.inner.poke(0x42E7, two(((score / 100) % 100) as u8));
    c.bus.inner.poke(0x42E6, two((score % 100) as u8));
    assert_eq!(
        c.run_frame(2_000_000),
        KEYLOOP,
        "the census machine should park in the key loop"
    );
    c.set_paddle(0, 0.0);
    c.set_paddle(1, 0.0);
    c.button_down(0, false);
    c.button_down(1, false);
    c
}

/// The census's own non-interference witness: wrapper vs no wrapper, same ride.
#[test]
fn the_census_watch_does_not_change_the_game() {
    for defused in [false, true] {
        // Plain side: the ordinary machine, same script.
        let mut plain = SemanticMachine::new();
        plain.defuse_routines(defused);
        assert_eq!(plain.boot_to_title(Some(1234)), KEYLOOP);
        plain.set_paddle(0, 0.0);
        plain.set_paddle(1, 0.0);
        plain.button_down(0, false);
        plain.button_down(1, false);

        // Census side: cold boot under the wrapper.
        let mut c = censored_boot(1234, defused);
        let mut frames = 0u32;
        while frames < 12 {
            let mine = c.run_frame(2_000_000);
            let theirs = plain.run_frame(400_000);
            assert_eq!(
                mine, theirs,
                "defused={defused} frame {frames}: boundary pc"
            );
            let diffs = c.snapshot_eq(&plain);
            assert!(
                diffs.is_empty(),
                "defused={defused} frame {frames}: the watch moved the machine: {diffs:?}"
            );
            frames += 1;
        }
        // Liveness: the wrapper must sit on the real store path. Measured on
        // this exact ride: a few thousand stores per mode; the assert keeps a
        // wide margin because its point is routing, not the count.
        assert!(
            c.bus.all_stores > 2_000,
            "the wrapper should have watched thousands of stores, saw {}",
            c.bus.all_stores
        );
    }
}

/// Boot: every store into the text page, attributed to the instruction that made
/// it. Defused, so the answer is opcode-exact.
#[test]
fn the_title_screen_is_written_by_the_print_routines_and_nobody_else() {
    let c = censored_boot(1234, true);
    let sites: BTreeMap<u16, Site> = c.bus.sites.clone();
    let total = c.bus.text_stores;
    let moved: u64 = c.bus.window.iter().filter(|s| s.moved).count() as u64;
    let off_screen: Vec<Store> = c
        .bus
        .window
        .iter()
        .copied()
        .filter(|s| (s.addr as usize - TEXT_LO) % 0x80 >= 0x78)
        .collect();
    let mut table: Vec<(u16, u64, u64, usize, usize)> = sites
        .iter()
        .map(|(pc, s)| (*pc, s.stores, s.moved, s.addrs.len(), s.values.len()))
        .collect();
    table.sort_by_key(|row| std::cmp::Reverse(row.1));
    println!("boot census: {total} stores into $0400-$07FF, {moved} of them moved a byte");
    for (pc, stores, moved, addrs, values) in &table {
        println!(
            "  ${pc:04X}: {stores:5} stores, {moved:5} moved, {addrs:4} distinct addrs, {values:2} distinct values"
        );
    }
    println!("  off-screen stores: {}", off_screen.len());

    // The witness set is exactly the print family: `print_title`'s blank-fill
    // pass (`STA ($76),Y` at `$6D9C`, inside the script routine at `$6D8C`) and
    // `output_char`'s `STA ($76),Y` at `$719E`. No other instruction stores
    // into the window during boot, defused, opcode-exact.
    let authors: Vec<u16> = sites.keys().copied().collect();
    assert_eq!(
        authors,
        vec![0x6D9C, 0x719E],
        "boot text stores should come from the print family only"
    );
    assert_eq!(total, 1650, "stores into the text window during boot");
    assert_eq!(moved, 1508, "of which moved a byte");

    // The fill pass paints every visible cell exactly once, with spaces.
    let fill = &sites[&0x6D9C];
    assert_eq!(fill.stores, 960, "fill-pass stores");
    assert_eq!(fill.addrs.len(), 24 * 40, "24 rows x 40 visible columns");
    assert_eq!(fill.moved, fill.stores, "every blank fill moved its cell");
    assert_eq!(fill.values, vec![0xA0], "the fill paints spaces");

    // The printer writes each glyph once; 690 stores over 690 cells, and the
    // 142 stores that did not move a byte are cells already showing the glyph
    // the fill just blanked to — exactly the class a page-diff witness is
    // blind to and a store census is not.
    let printer = &sites[&0x719E];
    assert_eq!(printer.stores, 690, "output_char stores");
    assert_eq!(
        printer.moved, 548,
        "re-printing a cell that already shows the glyph"
    );
    assert_eq!(printer.addrs.len(), 690, "one store per printed cell");
    assert_eq!(printer.values.len(), 41, "distinct glyphs printed at boot");

    // Nothing lands in the eight invisible bytes per 128-byte band.
    assert_eq!(
        off_screen.len(),
        0,
        "off-screen columns were stored to: {off_screen:?}"
    );
}

/// Pin 3: the play period — and the one hidden writer a page diff cannot see.
///
/// While a game is playing, **no store lands in `$0400-$07FF` at all**: four
/// seeds x {quiet, bomber wave} fused rides twin-compared against the plain
/// machine at every boundary, a defused leg, and a death/restart leg. The only
/// text traffic in a whole life cycle is the game-over frame itself, where the
/// machine warm-reboots through [`WARM_INIT`](crate::WARM_INIT) and the boot
/// printers run again — reproducing the page byte for byte, which is why every
/// hash witness (P82a, `domain_title_screen_tests`) stayed silent through it.
///
/// What this does **not** prove: that a reboot always lands on an identical
/// page — 【P84a】settled: it does not. These rides die at score `0` and warm
/// init prints the live score, so a scored death reprints a different page;
/// the author set is the invariant (re-measured by `domain_game_over_tests`
/// at `0500` and `9999`).
/// Fused legs attribute stores to the fused arm entry (`$400E`), not
/// opcode-exactly — the defused leg carries the exact attribution. And no
/// future code path is excluded, only everything these rides reach.
#[test]
fn play_writes_nothing_and_only_the_death_reboot_prints() {
    // Leg A — wide, fused: the page stays untouched while a game plays, and a
    // life that ends touches it only via the WARM_INIT arm, net-zero.
    for seed in [1_234u32, 99_991, 7, 42] {
        for bomber in [false, true] {
            let mut plain = boot_quiet_game(seed);
            if bomber {
                seed_bomber_wave(&mut plain);
            }
            let mut m = boot_quiet_game(seed);
            if bomber {
                seed_bomber_wave(&mut m);
            }
            let mut c = Census::attach(m, false);
            let page = c.text_hash();
            for frame in 0..150u32 {
                let mine = c.run_frame(2_000_000);
                let theirs = plain.run_frame(400_000);
                assert_eq!(
                    mine, theirs,
                    "seed {seed} bomber {bomber} frame {frame}: boundary pc"
                );
                let diffs = c.snapshot_eq(&plain);
                assert!(
                    diffs.is_empty(),
                    "seed {seed} bomber {bomber} frame {frame}: the watch moved the game: {diffs:?}",
                );
                if mine == KEYLOOP {
                    let authors: Vec<u16> = c.bus.sites.keys().copied().collect();
                    assert_eq!(
                        authors,
                        vec![0x400E],
                        "seed {seed} bomber {bomber}: the death frame's only writer should be the WARM_INIT arm"
                    );
                    assert_eq!(
                        c.text_hash(),
                        page,
                        "seed {seed} bomber {bomber}: the reboot should reproduce the page byte for byte"
                    );
                    break;
                }
                assert_eq!(mine, MAIN, "seed {seed} bomber {bomber} frame {frame}");
                assert_eq!(
                    c.bus.text_stores, 0,
                    "seed {seed} bomber {bomber} frame {frame}: {} stores into the text page",
                    c.bus.text_stores
                );
            }
            assert!(
                c.bus.page_stores > 0,
                "liveness: seed {seed} bomber {bomber} wrote no HIRES page either — the ride is dead",
            );
        }
    }

    // Leg B — narrow, defused: the same ride with the fused layer off, so the
    // reboot's authors are pinned to their opcodes, and the mid-frame churn
    // (1096 bytes moving, net zero at the boundary) is on the record.
    let mut m = boot_quiet_game(1_234);
    seed_bomber_wave(&mut m);
    let mut c = Census::attach(m, true);
    let page = c.text_hash();
    let mut died = false;
    for frame in 0..250u32 {
        let pc = c.run_frame(2_000_000);
        if pc == KEYLOOP {
            died = true;
            break;
        }
        assert_eq!(pc, MAIN, "defused frame {frame}");
        assert_eq!(
            c.bus.text_stores, 0,
            "defused frame {frame}: {} stores before the death",
            c.bus.text_stores
        );
    }
    assert!(
        died,
        "the bomber wave should end the life within 250 defused frames"
    );
    let authors: Vec<u16> = c.bus.sites.keys().copied().collect();
    assert_eq!(
        authors,
        vec![0x6D9C, 0x719E],
        "the reboot printers should be the boot printers, opcode-exact"
    );
    let fill = &c.bus.sites[&0x6D9C];
    let printer = &c.bus.sites[&0x719E];
    assert_eq!(
        (fill.stores, fill.addrs.len(), fill.values.len()),
        (960, 960, 1),
        "blank fill: every visible cell, spaces only"
    );
    assert_eq!(
        (printer.stores, printer.addrs.len(), printer.values.len()),
        (690, 690, 41),
        "output_char: one store per printed cell"
    );
    assert_eq!(
        c.bus.text_stores, 1650,
        "the reboot prints exactly the boot count"
    );
    assert_eq!(
        c.bus.window.iter().filter(|s| s.moved).count(),
        1096,
        "bytes the reprint moved mid-frame — none of it visible at the boundary"
    );
    assert!(
        c.bus
            .window
            .iter()
            .all(|s| (s.addr as usize - TEXT_LO) % 0x80 < 0x78),
        "no store lands in the eight invisible bytes per band"
    );
    assert_eq!(
        c.text_hash(),
        page,
        "the reprint reproduces the page: net zero at the boundary"
    );

    // Leg C — the restart never prints: from the reboot's own count onward the
    // counter stands still through the key loop, the `Y` restart and life two.
    // This is the store-level form of what P82a could only state as a hash
    // that never moved.
    let mut m = boot_quiet_game(1_234);
    seed_bomber_wave(&mut m);
    let mut c = Census::attach(m, false);
    let mut died = false;
    for _ in 0..600u32 {
        if c.run_frame(2_000_000) == KEYLOOP {
            died = true;
            break;
        }
    }
    assert!(
        died,
        "the bomber wave should end the life within 600 frames"
    );
    let printed = c.bus.text_stores;
    assert_eq!(printed, 1650, "the death frame is the whole tally");
    for park in 1..=8u32 {
        assert_eq!(c.run_frame(2_000_000), KEYLOOP, "park {park}");
    }
    c.key_down(b'Y');
    let pc = c.run_frame(2_000_000);
    c.key_up();
    assert_eq!(pc, MAIN, "the key should have entered the restart path");
    for frame in 0..300u32 {
        c.run_frame(2_000_000);
        assert_eq!(
            c.bus.text_stores, printed,
            "life two frame {frame}: the text page was written again",
        );
    }
    assert!(
        c.bus.page_stores > 0,
        "liveness: life two drew on the HIRES page",
    );
}
