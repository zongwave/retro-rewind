//! P77m: the four `BEQ`s that stand in front of `check_fall_hit` — the para
//! collision scan is **gated on the page**, not on the record window alone.
//!
//! `$4C8E` is the para drawer's tail: four stores (`$5D`/`$1C`/`$14`/`$22`),
//! and each one is preceded by `LDA ($76),Y` / `BEQ` / `JSR $4CE6`. So
//! `check_fall_hit` — the scan that marks a same-column, in-window para `$FF`
//! and explodes it — runs **only for a store whose target byte is already
//! lit**, and only in the draw leg: the `$4C4A` twin block that the erase leg
//! (`$7E != 0`) takes runs the same four stores with no compare on any path,
//! and the leg's head stores (`$4BE0`'s six canopy rows, `$4BCB`'s `$08`/`$3E`
//! pair) merge unconditionally too.
//!
//! Before P77m the domain asked the window and nothing else, which the module
//! note in [`sabotage_domain::update_paras`] recorded as an open residual:
//! **over-marking** wherever the window was satisfied on a dark screen. Natural
//! play never pressed it — the P58 long-band sweep froze the closest same-column
//! para gap at 21 rows, above the window — so only a poked page can settle it,
//! which is what this module does: it owns the page byte by byte and reads the
//! machine's verdict on records, shared world and the whole 8 KiB page.
//!
//! Two facts the cases pin that the window rule alone cannot express:
//!
//! - running the scan once instead of up to four times is exact, not an
//!   approximation: one pass marks every window candidate in slot order, and a
//!   marked record holds `$FF`, which `$4D16`/`$4D1B` skip — so lighting all
//!   four tail bytes spawns exactly what lighting one spawns
//!   ([`four_lit_tail_rows_spawn_exactly_one_burst`]);
//! - the gate reads the page **before its own store**, so the drawer's head
//!   rows never open its gates ([`the_six_head_rows_never_gate`]) and the erase
//!   leg's lit bytes never open them either
//!   ([`the_erase_leg_reads_lit_bytes_without_asking`]).
//!
//! Both machine paths are covered: every case runs the **instruction stream**
//! with the fused `semantic_routines` arm bypassed (the same choice
//! `domain_flier_draw_tests` documents), and
//! [`the_fused_arm_shuts_the_gate_too`] re-runs the decisive fixture through
//! [`SemanticMachine::step`], the path every long sweep takes.

use crate::domain_shrapnel_draw_tests::{dark_page, page_bytes};
use crate::{generated, SemanticMachine};
use sabotage_domain::{
    hires_line, update_paras, update_paras_with_page, Bcd16, Para, ParaWorld, Screen, Shrapnel,
    GROUND_COLUMNS, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, PARA_SLOTS, SHRAPNEL_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
/// `$4ABE`: `UpdateParas`, the eight-record loop.
const PARAS: u16 = 0x4abe;
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
const GROUND_BASE: u16 = 0x43e5;
const CUR_SCORE_LO: u16 = 0x42eb;
const CUR_SCORE_HI: u16 = 0x42ec;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const SHRP_CURSOR: u16 = 0x52e5;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
/// A sound pair no writer in the game produces: a scan-driven frame leaves it
/// alone, so agreement means "nobody stored", not "both stored the same".
const SOUND_SEED: [u8; 2] = [0x5a, 0x5a];

/// The shrapnel pool: twelve arrays of [`SHRAPNEL_SLOTS`] bytes, live fields
/// first and the `old_*` mirrors after them.
const SHR_BASES: [u16; 12] = [
    0x5850, 0x585e, 0x586c, 0x587a, 0x5888, 0x5896, 0x58a4, 0x58b2, 0x58c0, 0x58ce, 0x58dc, 0x58ea,
];

/// The drawer and its candidate share this column; the drawer draws from this
/// row, so its four gated tail stores land on rows 106-109.
const COLUMN: u8 = 10;
const DRAW_ROW: u8 = 100;
/// The candidate sits four rows below the drawer's draw row: inside the
/// `$4D02`/`$4D0C` window (`100 + 9 >= 104` and `104 + 4 >= 100`).
const CAND_Y: u8 = 104;
/// The gated rows of the drawer's draw leg (`$4C98`/`$4CAE`/`$4CC4`/`$4CDA`).
const TAIL_ROWS: [u8; 4] = [106, 107, 108, 109];
/// The ungated head rows of the same leg (`$4BEA`/`$4BFD`/`$4C0E`/`$4C1F`/
/// `$4C30`/`$4C41`).
const HEAD_ROWS: [u8; 6] = [100, 101, 102, 103, 104, 105];
/// The erase leg's tail rows in the erase fixture (`old_y = 90`).
const ERASE_TAIL_ROWS: [u8; 4] = [96, 97, 98, 99];

/// One instruction, generated stream first — the path [`SemanticMachine::step`]
/// would take if no fused arm matched `pc`. Fused arms are bypassed because
/// this module's claim is about what the **instructions** do;
/// `routine_equiv_tests` pins fused against generated separately.
fn step_instruction(m: &mut SemanticMachine) {
    if !generated::dispatch(&mut m.cpu, &mut m.bus) {
        m.cpu.step(&mut m.bus);
    }
}

/// Run `$4ABE` to its `rts`, through the instruction stream (`stream = true`)
/// or through the fused arm the whole-game runner uses.
fn run_paras(m: &mut SemanticMachine, stream: bool) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = PARAS;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        if stream {
            step_instruction(m);
        } else {
            m.step();
        }
        steps += 1;
        assert!(steps < 4_000_000, "$4ABE stuck at ${:04X}", m.cpu.pc);
    }
}

fn para(status: u8, old_status: u8, column: u8, y: u8, old_y: u8) -> Para {
    Para {
        status,
        old_status,
        x: column,
        y,
        old_y,
    }
}

/// A chute holder far above the stop row: its draw leg always runs, and the
/// landing branch stays inert. With `old_status == 0` the erase leg is the
/// `delay_168` branch, so the page carries only what the draw leg writes.
fn chute(column: u8, y: u8) -> Para {
    para(0x7f, 0, column, y, 0xa5)
}

/// The drawer in slot 0, the candidate in slot 1, everything else quiet.
fn pair_fixture(drawer: Para) -> [Para; PARA_SLOTS] {
    let mut slots = [Para::default(); PARA_SLOTS];
    slots[0] = drawer;
    slots[1] = chute(COLUMN, CAND_Y);
    slots
}

fn seed_paras(m: &mut SemanticMachine, slots: &[Para; PARA_SLOTS]) {
    for (slot, p) in slots.iter().enumerate() {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        let bytes = [p.status, p.old_status, p.x, p.y, p.old_y];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
}

fn read_paras(m: &SemanticMachine) -> [Para; PARA_SLOTS] {
    std::array::from_fn(|slot| {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        Para {
            status: m.peek(base),
            old_status: m.peek(base + 1),
            x: m.peek(base + 2),
            y: m.peek(base + 3),
            old_y: m.peek(base + 4),
        }
    })
}

/// A free shrapnel slot patterned in every field but `status`, so a burst
/// shows up and the untouched mirrors stay provably untouched.
fn patterned_free() -> Shrapnel {
    Shrapnel {
        x_pixel_x8: 0xa5,
        x_column: 0x5a,
        x_velocity: 0xa5,
        y: 0x5a,
        y_velocity: 0xa5,
        status: 0,
        color: 0x5a,
        old_x_pixel_x8: 0xa5,
        old_x_column: 0x5a,
        old_y: 0xa5,
        old_status: 0x5a,
        old_color: 0xa5,
    }
}

/// What a frame left behind on the machine side, so a case can state its own
/// conclusion and not only the agreement.
struct Outcome {
    paras: [Para; PARA_SLOTS],
    /// Shrapnel slots a burst filled (`status` left the free-slot `0`).
    spawned: usize,
    rng: u16,
    cursor: u8,
}

/// One fixture: para records, the shared world, and the page bytes the case
/// lights up before the frame runs.
struct Rig {
    slots: [Para; PARA_SLOTS],
    ground: [u8; GROUND_COLUMNS],
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    score: Bcd16,
    rng: u16,
    cursor: u8,
    sound: [u8; 2],
    /// `(row, column, byte)` pokes applied over a dark page.
    lit: Vec<(u8, u8, u8)>,
}

impl Rig {
    /// The pair fixture with the given records, on a dark page.
    fn new(slots: [Para; PARA_SLOTS]) -> Self {
        Self {
            slots,
            ground: [0; GROUND_COLUMNS],
            shrapnel: std::array::from_fn(|_| patterned_free()),
            score: Bcd16::new(0x34, 0x12),
            rng: 0x1234,
            cursor: 0,
            sound: SOUND_SEED,
            lit: Vec::new(),
        }
    }

    /// Light `rows` in the shared column with `byte`.
    fn light(mut self, rows: &[u8], byte: u8) -> Self {
        self.lit.extend(rows.iter().map(|&row| (row, COLUMN, byte)));
        self
    }

    fn world(&mut self) -> ParaWorld<'_> {
        ParaWorld {
            ground: &mut self.ground,
            shrapnel: &mut self.shrapnel,
            score: &mut self.score,
            rng: &mut self.rng,
            shrapnel_cursor: &mut self.cursor,
            sound: &mut self.sound,
        }
    }

    /// The page as the case wants it: dark except for the lit rows.
    fn page_bytes(&self) -> Vec<u8> {
        let mut page = vec![0u8; HIRES_PAGE_SIZE];
        for &(row, column, byte) in &self.lit {
            let addr = hires_line(row) + u16::from(column);
            page[usize::from(addr - HIRES_PAGE_BASE)] = byte;
        }
        page
    }

    fn seed_machine(&mut self, m: &mut SemanticMachine) {
        let slots = self.slots;
        seed_paras(m, &slots);
        m.poke(SOUND_NUM, self.sound[0]);
        m.poke(SOUND_CTR, self.sound[1]);
        for (column, &height) in self.ground.iter().enumerate() {
            m.poke(GROUND_BASE + column as u16, height);
        }
        m.poke(CUR_SCORE_LO, self.score.lo);
        m.poke(CUR_SCORE_HI, self.score.hi);
        m.poke(RNG_LO, self.rng as u8);
        m.poke(RNG_HI, (self.rng >> 8) as u8);
        m.poke(SHRP_CURSOR, self.cursor);
        for (slot, s) in self.shrapnel.iter().enumerate() {
            let i = slot as u16;
            let fields = [
                s.x_pixel_x8,
                s.x_column,
                s.x_velocity,
                s.y,
                s.y_velocity,
                s.status,
                s.color,
                s.old_x_pixel_x8,
                s.old_x_column,
                s.old_y,
                s.old_status,
                s.old_color,
            ];
            for (&base, value) in SHR_BASES.iter().zip(fields) {
                m.poke(base + i, value);
            }
        }
        dark_page(m);
        for &(row, column, byte) in &self.lit {
            m.poke(hires_line(row) + u16::from(column), byte);
        }
    }

    /// Run the fixture on both sides and compare everything the frame can
    /// touch — records, ground, score, RNG, cursor, sound pair, the whole
    /// shrapnel pool and the whole 8 KiB page.
    fn diff(mut self, name: &str, stream: bool) -> Outcome {
        let before = self.page_bytes();
        let mut expected = self.slots;

        let mut m = SemanticMachine::new();
        self.seed_machine(&mut m);
        run_paras(&mut m, stream);

        let rng = u16::from(m.peek(RNG_LO)) | (u16::from(m.peek(RNG_HI)) << 8);
        let cursor = m.peek(SHRP_CURSOR);
        let shrapnel: [Shrapnel; SHRAPNEL_SLOTS] = std::array::from_fn(|slot| {
            let i = slot as u16;
            let at = |index: usize| m.peek(SHR_BASES[index] + i);
            Shrapnel {
                x_pixel_x8: at(0),
                x_column: at(1),
                x_velocity: at(2),
                y: at(3),
                y_velocity: at(4),
                status: at(5),
                color: at(6),
                old_x_pixel_x8: at(7),
                old_x_column: at(8),
                old_y: at(9),
                old_status: at(10),
                old_color: at(11),
            }
        });

        let mut screen = Screen::from_page(&before).expect("an 8 KiB page");
        update_paras_with_page(&mut expected, &mut self.world(), &mut screen);
        let page_after = screen.page().to_vec();
        let expected_shrapnel = self.shrapnel;
        let expected_ground = self.ground;

        assert_eq!(
            read_paras(&m),
            expected,
            "{name}: para records (stream = {stream})"
        );
        assert_eq!(
            std::array::from_fn(|column| m.peek(GROUND_BASE + column as u16)),
            expected_ground,
            "{name}: ground table"
        );
        assert_eq!(
            (m.peek(CUR_SCORE_LO), m.peek(CUR_SCORE_HI)),
            (self.score.lo, self.score.hi),
            "{name}: score"
        );
        assert_eq!(rng, self.rng, "{name}: rng");
        assert_eq!(cursor, self.cursor, "{name}: shrapnel cursor");
        assert_eq!(
            [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
            self.sound,
            "{name}: sound pair"
        );
        assert_eq!(shrapnel, expected_shrapnel, "{name}: shrapnel pool");
        assert_eq!(page_bytes(&m), page_after, "{name}: whole 8 KiB page");

        Outcome {
            paras: read_paras(&m),
            spawned: shrapnel.iter().filter(|s| s.status != 0).count(),
            rng,
            cursor,
        }
    }
}

/// The fixture the residual was about: the window is satisfied, the screen is
/// blank. The machine marks nobody; the pageless window-only reading does.
#[test]
fn a_dark_page_shuts_the_gate_and_the_machine_marks_nobody() {
    let slots = pair_fixture(chute(COLUMN, DRAW_ROW));
    let outcome = Rig::new(slots).diff("dark page", true);
    // Candidate still a live chute, not the `$FF` a mark would leave behind —
    // and no burst, no cursor step, no RNG burn.
    // Still `$7F` — the `$4AF9` countdown has its floor there — and not the
    // `$FF` the window rule alone would have written.
    assert_eq!(outcome.paras[1].status, 0x7f, "candidate unmarked");
    assert_eq!(outcome.spawned, 0, "no explode_para");
    assert_eq!(outcome.rng, 0x1234, "rng untouched");
    assert_eq!(outcome.cursor, 0, "cursor untouched");

    // The other half of the evidence: the same records through the pageless
    // entry, which cannot ask the screen, DO over-mark. This is exactly the
    // divergence the page gate removes.
    let mut pageless = slots;
    let mut ground = [0u8; GROUND_COLUMNS];
    let mut shrapnel = std::array::from_fn(|_| Shrapnel::default());
    let mut score = Bcd16::new(0, 0);
    let mut rng = 0x1234u16;
    let mut cursor = 0u8;
    let mut sound = [0u8; 2];
    update_paras(
        &mut pageless,
        &mut ParaWorld {
            ground: &mut ground,
            shrapnel: &mut shrapnel,
            score: &mut score,
            rng: &mut rng,
            shrapnel_cursor: &mut cursor,
            sound: &mut sound,
        },
    );
    assert_eq!(
        pageless[1].status, 0xff,
        "the window-only fallback still marks; that is what the page gate is for"
    );
}

/// One lit tail byte is enough: the store that lands on it calls the scan.
#[test]
fn one_lit_tail_byte_opens_the_gate() {
    let outcome = Rig::new(pair_fixture(chute(COLUMN, DRAW_ROW)))
        .light(&TAIL_ROWS[1..2], 0x7f)
        .diff("one lit tail row", true);
    assert_eq!(outcome.paras[1].status, 0xff, "candidate marked");
    assert!(outcome.spawned > 0, "explode_para spawned fragments");
    assert_ne!(outcome.rng, 0x1234, "the burst burned the rng");
    assert_ne!(outcome.cursor, 0, "the burst moved the spawn cursor");
}

/// `$4BEA`-`$4C41`: the six canopy stores carry no compare. Lighting all six
/// head rows — and only those — leaves the scan asleep.
#[test]
fn the_six_head_rows_never_gate() {
    let outcome = Rig::new(pair_fixture(chute(COLUMN, DRAW_ROW)))
        .light(&HEAD_ROWS, 0x7f)
        .diff("head rows only", true);
    assert_ne!(outcome.paras[1].status, 0xff, "no scan from a head store");
    assert_eq!(outcome.spawned, 0, "no burst");
    assert_eq!(outcome.rng, 0x1234, "rng untouched");
}

/// The erase leg (`$7E != 0`, the `$4C4A` twin block) reads the same four
/// bytes and asks nothing. Erase band lit, draw band dark: no scan.
#[test]
fn the_erase_leg_reads_lit_bytes_without_asking() {
    // old_status 0x7f → the erase leg draws the chute leg at old_y = 90, whose
    // own tail is rows 96-99; the draw leg at row 100 stays on dark bytes.
    let drawer = para(0x7f, 0x7f, COLUMN, DRAW_ROW, 90);
    let outcome = Rig::new(pair_fixture(drawer))
        .light(&ERASE_TAIL_ROWS, 0x7f)
        .diff("erase band only", true);
    assert_ne!(outcome.paras[1].status, 0xff, "the erase leg never calls");
    assert_eq!(outcome.spawned, 0, "no burst");
    assert_eq!(outcome.rng, 0x1234, "rng untouched");
}

/// Four open gates call the scan four times, and three of those calls find
/// every candidate already `$FF` (`$4D16`/`$4D1B`). The domain runs it once,
/// so this agreement is the proof that the single call is exact: same
/// fragments, same cursor, same rng.
#[test]
fn four_lit_tail_rows_spawn_exactly_one_burst() {
    let single = Rig::new(pair_fixture(chute(COLUMN, DRAW_ROW)))
        .light(&TAIL_ROWS[1..2], 0x7f)
        .diff("one lit tail row", true);
    let all = Rig::new(pair_fixture(chute(COLUMN, DRAW_ROW)))
        .light(&TAIL_ROWS, 0x7f)
        .diff("four lit tail rows", true);
    assert_eq!(all.paras, single.paras, "same marks");
    assert_eq!(all.spawned, single.spawned, "one burst, not four");
    assert_eq!(all.rng, single.rng, "one rng chain, not four");
    assert_eq!(all.cursor, single.cursor, "one cursor walk, not four");
    assert!(all.spawned > 0, "the fixture really spawned");
}

/// Every long sweep drives the machine through [`SemanticMachine::step`], which
/// takes the fused `semantic_routines` arm. The gate lives there too: same
/// fixture, same verdict, same page.
#[test]
fn the_fused_arm_shuts_the_gate_too() {
    let slots = pair_fixture(chute(COLUMN, DRAW_ROW));
    let closed = Rig::new(slots).diff("fused dark page", false);
    assert_ne!(closed.paras[1].status, 0xff, "fused arm marks nobody");
    assert_eq!(closed.spawned, 0, "fused arm spawned nothing");
    let open = Rig::new(slots)
        .light(&TAIL_ROWS, 0x7f)
        .diff("fused lit tail", false);
    assert_eq!(open.paras[1].status, 0xff, "fused arm marks the window");
    assert!(open.spawned > 0, "fused arm exploded it");
}
