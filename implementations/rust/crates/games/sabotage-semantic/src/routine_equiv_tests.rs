//! Routine-level differential: `semantic_routines` vs the generated
//! instruction stream, from identical machine state.
//!
//! The generated stream is the instruction-level translation of the original
//! program and is itself frame-level golden-verified against the JS reference.
//! This test closes the gap between "the whole frame matches" and "this
//! routine's branches match": it runs one routine from a controlled entry
//! state on both implementations and compares the exact bus access sequence,
//! cycle count, CPU state, RAM and soft-switch state.
//!
//! No ROM, Node or golden JSON is needed, so CI exercises real routine
//! branches on every run.

use crate::{generated, semantic_routines, SemanticMachine};
use apple2_machine::bus::{Apple2Bus, Bus};
use apple2_machine::cpu::Cpu;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Access {
    Read(u16),
    ReadConst(u16, u8),
    Write(u16, u8),
}

struct LoggingBus {
    inner: Apple2Bus,
    log: Vec<Access>,
}

impl LoggingBus {
    fn new(inner: Apple2Bus) -> Self {
        Self {
            inner,
            log: Vec::new(),
        }
    }
}

impl Bus for LoggingBus {
    fn read(&mut self, addr: u16) -> u8 {
        let v = self.inner.read(addr);
        self.log.push(Access::Read(addr));
        v
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.inner.write(addr, val);
        self.log.push(Access::Write(addr, val));
    }

    fn read_const(&mut self, addr: u16, val: u8) -> u8 {
        let v = self.inner.read_const(addr, val);
        self.log.push(Access::ReadConst(addr, v));
        v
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

fn clone_bus(src: &Apple2Bus) -> Apple2Bus {
    let mut dst = Apple2Bus::new();
    dst.ram.copy_from_slice(&src.ram[..]);
    dst.key = src.key;
    dst.key_latched = src.key_latched;
    dst.trigger = src.trigger;
    dst.spkr = src.spkr;
    dst.spkr_toggles = src.spkr_toggles.clone();
    dst.capture_spkr = src.capture_spkr;
    dst.paddle = src.paddle;
    dst.button = src.button;
    dst.video = src.video;
    dst.accesses = src.accesses;
    dst
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 32) as u32
    }

    fn byte(&mut self) -> u8 {
        self.u32() as u8
    }

    fn chance(&mut self, percent: u32) -> bool {
        self.u32() % 100 < percent
    }

    fn range(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.u32() % (hi - lo + 1)
    }
}

#[derive(Clone)]
struct Case {
    name: String,
    a: Option<u8>,
    x: Option<u8>,
    y: Option<u8>,
    sp: Option<u8>,
    flags: Option<[bool; 6]>,
    patches: Vec<(u16, u8)>,
    paddles: [Option<f64>; 4],
    buttons: [Option<bool>; 3],
    key: Option<u8>,
    key_latched: Option<bool>,
    random: bool,
}

impl Case {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            a: None,
            x: None,
            y: None,
            sp: None,
            flags: None,
            patches: Vec::new(),
            paddles: [None; 4],
            buttons: [None; 3],
            key: None,
            key_latched: None,
            random: false,
        }
    }

    fn random(name: impl Into<String>) -> Self {
        let mut c = Self::new(name);
        c.random = true;
        c
    }

    fn with_a(mut self, v: u8) -> Self {
        self.a = Some(v);
        self
    }

    fn with_x(mut self, v: u8) -> Self {
        self.x = Some(v);
        self
    }

    fn with_y(mut self, v: u8) -> Self {
        self.y = Some(v);
        self
    }

    fn with_sp(mut self, v: u8) -> Self {
        self.sp = Some(v);
        self
    }

    fn patch(mut self, addr: u16, val: u8) -> Self {
        self.patches.push((addr, val));
        self
    }

    fn paddle(mut self, i: usize, v: f64) -> Self {
        self.paddles[i] = Some(v);
        self
    }

    fn button(mut self, i: usize, v: bool) -> Self {
        self.buttons[i] = Some(v);
        self
    }

    fn key(mut self, v: u8) -> Self {
        self.key = Some(v);
        self
    }

    fn key_latched(mut self, v: bool) -> Self {
        self.key_latched = Some(v);
        self
    }
}

struct Routine {
    name: &'static str,
    entry: u16,
    cases: Vec<Case>,
}

fn prepare(cpu: &mut Cpu, bus: &mut Apple2Bus, case: &Case, entry: u16, seed: u64) {
    let mut rng = Rng::new(seed);
    if case.random {
        cpu.a = rng.byte();
        cpu.x = rng.byte();
        cpu.y = rng.byte();
        cpu.sp = rng.range(0x80, 0xFD) as u8;
        cpu.c = rng.chance(50);
        cpu.z = rng.chance(50);
        cpu.i = rng.chance(50);
        cpu.d = rng.chance(50);
        cpu.v = rng.chance(50);
        cpu.n = rng.chance(50);
        cpu.b = rng.chance(50);
        for a in 0x00..=0xFFusize {
            if rng.chance(50) {
                bus.ram[a] = rng.byte();
            }
        }
        for a in 0x0100..=0x01FFusize {
            if rng.chance(25) {
                bus.ram[a] = rng.byte();
            }
        }
        for a in 0x0300..=0x03FFusize {
            if rng.chance(10) {
                bus.ram[a] = rng.byte();
            }
        }
        for a in 0x0400..=0x07FFusize {
            if rng.chance(5) {
                bus.ram[a] = rng.byte();
            }
        }
        for a in 0x2000..=0x3FFFusize {
            if rng.chance(2) {
                bus.ram[a] = rng.byte();
            }
        }
        for a in 0x42D0..=0x42FFusize {
            if rng.chance(50) {
                bus.ram[a] = rng.byte();
            }
        }
        for a in 0x5BE0..=0x5BE5usize {
            if rng.chance(50) {
                bus.ram[a] = rng.byte();
            }
        }
        bus.key = rng.byte();
        bus.key_latched = rng.chance(50);
        for p in &mut bus.paddle {
            *p = f64::from(rng.u32() % 1_200) / 1_000.0;
        }
        for b in &mut bus.button {
            *b = rng.chance(50);
        }
        bus.trigger = u64::from(rng.u32() % 1_000);
        bus.video.text = rng.chance(50);
        bus.video.mixed = rng.chance(50);
        bus.video.hires = rng.chance(50);
        bus.video.page = if rng.chance(50) { 1 } else { 2 };
    } else {
        cpu.a = 0;
        cpu.x = 0;
        cpu.y = 0;
        cpu.sp = 0xFD;
        cpu.c = false;
        cpu.z = false;
        cpu.i = false;
        cpu.d = false;
        cpu.v = false;
        cpu.n = false;
        cpu.b = false;
    }

    if let Some(v) = case.a {
        cpu.a = v;
    }
    if let Some(v) = case.x {
        cpu.x = v;
    }
    if let Some(v) = case.y {
        cpu.y = v;
    }
    if let Some(v) = case.sp {
        cpu.sp = v;
    }
    if let Some([c, z, i, d, v, n]) = case.flags {
        cpu.c = c;
        cpu.z = z;
        cpu.i = i;
        cpu.d = d;
        cpu.v = v;
        cpu.n = n;
    }
    for &(addr, val) in &case.patches {
        bus.ram[addr as usize] = val;
    }
    for i in 0..4 {
        if let Some(v) = case.paddles[i] {
            bus.paddle[i] = v;
        }
    }
    for i in 0..3 {
        if let Some(v) = case.buttons[i] {
            bus.button[i] = v;
        }
    }
    if let Some(k) = case.key {
        bus.key = k;
    }
    if let Some(l) = case.key_latched {
        bus.key_latched = l;
    }

    // RTS pulls lo, hi and then adds one. Seed the stack so every routine
    // returns to the same sentinel; pushes go below SP and cannot clobber it.
    let ret = 0x02FFu16;
    let sp = cpu.sp;
    bus.ram[(0x100 | u16::from(sp.wrapping_add(1))) as usize] = (ret & 0xff) as u8;
    bus.ram[(0x100 | u16::from(sp.wrapping_add(2))) as usize] = (ret >> 8) as u8;

    cpu.pc = entry;
    cpu.crashed = false;
    cpu.reset_pending = false;
    cpu.pending_nmi = false;
    cpu.pending_irq = false;
    cpu.post_interrupt = false;

    bus.accesses = 0;
    bus.spkr = 0;
    bus.spkr_toggles.clear();
    bus.capture_spkr = true;
}

fn assert_cpu_eq(label: &str, sem: &Cpu, reference: &Cpu) {
    assert_eq!(sem.a, reference.a, "{label}: A");
    assert_eq!(sem.x, reference.x, "{label}: X");
    assert_eq!(sem.y, reference.y, "{label}: Y");
    assert_eq!(sem.sp, reference.sp, "{label}: SP");
    assert_eq!(sem.pc, reference.pc, "{label}: PC");
    assert_eq!(
        sem.status() & !0x10,
        reference.status() & !0x10,
        "{label}: status flags"
    );
    assert_eq!(sem.crashed, reference.crashed, "{label}: crashed");
}

fn assert_log_eq(label: &str, sem: &[Access], reference: &[Access]) {
    let n = sem.len().min(reference.len());
    for i in 0..n {
        if sem[i] != reference[i] {
            let lo = i.saturating_sub(8);
            let hi = (i + 8).min(n);
            panic!(
                "{label}: first bus divergence at #{i}: sem={:?} ref={:?}\n\
                 sem[{lo}..{hi}]={:?}\nref[{lo}..{hi}]={:?}",
                sem[i],
                reference[i],
                &sem[lo..hi],
                &reference[lo..hi]
            );
        }
    }
    assert_eq!(
        sem.len(),
        reference.len(),
        "{label}: bus access count (first {n} entries match)"
    );
}

fn run_case(routine: &Routine, case: &Case, seed: u64) {
    let label = format!("{}/{}", routine.name, case.name);
    let base = SemanticMachine::new();

    let mut sem_cpu = base.cpu.clone();
    let mut sem_bus = clone_bus(&base.bus);
    prepare(&mut sem_cpu, &mut sem_bus, case, routine.entry, seed);
    let mut sem_bus = LoggingBus::new(sem_bus);
    assert!(
        semantic_routines::dispatch(&mut sem_cpu, &mut sem_bus),
        "{label}: semantic dispatch missed ${:04X}",
        routine.entry
    );
    let final_pc = sem_cpu.pc;

    let mut ref_cpu = base.cpu.clone();
    let mut ref_bus = clone_bus(&base.bus);
    prepare(&mut ref_cpu, &mut ref_bus, case, routine.entry, seed);
    let mut ref_bus = LoggingBus::new(ref_bus);
    let mut steps = 0u64;
    while ref_cpu.pc != final_pc {
        assert!(
            steps < 2_000_000,
            "{label}: generated stream did not reach ${final_pc:04X} (stuck at ${:04X})",
            ref_cpu.pc
        );
        if !generated::dispatch(&mut ref_cpu, &mut ref_bus) {
            ref_cpu.step(&mut ref_bus);
        }
        steps += 1;
    }

    assert_log_eq(&label, &sem_bus.log, &ref_bus.log);
    assert_cpu_eq(&label, &sem_cpu, &ref_cpu);
    assert_eq!(
        sem_bus.inner.accesses, ref_bus.inner.accesses,
        "{label}: cycle count"
    );
    assert_eq!(sem_bus.inner.ram[..], ref_bus.inner.ram[..], "{label}: RAM");
    assert_eq!(sem_bus.inner.key, ref_bus.inner.key, "{label}: key");
    assert_eq!(
        sem_bus.inner.key_latched, ref_bus.inner.key_latched,
        "{label}: key_latched"
    );
    assert_eq!(
        sem_bus.inner.trigger, ref_bus.inner.trigger,
        "{label}: paddle trigger"
    );
    assert_eq!(sem_bus.inner.spkr, ref_bus.inner.spkr, "{label}: speaker");
    assert_eq!(
        sem_bus.inner.spkr_toggles, ref_bus.inner.spkr_toggles,
        "{label}: speaker toggle timestamps"
    );
    assert_eq!(
        sem_bus.inner.paddle, ref_bus.inner.paddle,
        "{label}: paddles"
    );
    assert_eq!(
        sem_bus.inner.button, ref_bus.inner.button,
        "{label}: buttons"
    );
    assert_eq!(sem_bus.inner.video, ref_bus.inner.video, "{label}: video");
}

fn hole_check_case() -> Case {
    let mut case = Case::new("hole-check").patch(0x42BB, 0xFF);
    let mut a = 0x34u8;
    for row in 0..8u16 {
        let page = 0x04 + row / 2;
        let base = if row % 2 == 0 { 0x78 } else { 0xF8 };
        for y in (0..8u16).rev() {
            a ^= 0x65;
            a = a.wrapping_add(0x92);
            case = case.patch((page << 8) | (base + y), a);
        }
    }
    case
}

fn drop_para_busy_case() -> Case {
    let mut case = Case::new("no-free-slot")
        .patch(0x42E4, 0x00)
        .patch(0x42E5, 0x00)
        .patch(0x42ED, 0xFF);
    for i in 0..40u16 {
        case = case.patch(0x436D + i, 0x01);
    }
    case
}

/// Read a byte from the committed post-boot data image (0 if absent).
fn data_byte(addr: u16) -> u8 {
    for t in crate::data::DATA.as_chunks::<3>().0 {
        let a = (t[0] as u16) | ((t[1] as u16) << 8);
        if a == addr {
            return t[2];
        }
    }
    0
}

fn shrap_slot0(case: Case, status: u8, xlo: u8, xhi: u8, y: u8, xvel: u8, yvel: u8) -> Case {
    case.patch(0x5850, xlo)
        .patch(0x585E, xhi)
        .patch(0x587A, y)
        .patch(0x5888, yvel)
        .patch(0x5896, status)
        .patch(0x586C, xvel)
        .patch(0x58A4, 0x07)
        .patch(0x58B2, xlo)
        .patch(0x58C0, xhi)
        .patch(0x58CE, y)
        .patch(0x58DC, status)
        .patch(0x58EA, 0x07)
        .patch(0x42E4, 0x00)
        .patch(0x42E5, 0x00)
        .patch(0x42E8, 0x00)
}

fn shrap_frag(case: Case, screen_row: u8, y: u8, color_set: u8) -> Case {
    let mut case = case.with_x(screen_row).with_y(y).patch(0x8F, color_set);
    for i in 0..10u16 {
        case = case.patch(0x76 + i, 0xA5u8.wrapping_add((i as u8).wrapping_mul(0x11)));
    }
    case
}

fn walking_para(case: Case, xlo: u8, xhi: u8, row: u8, ptr: u16) -> Case {
    let idx = u16::from(xlo) * 2;
    let mut case = case
        .with_x(xlo)
        .patch(0x5B2A, xlo)
        .patch(0x5B29, xhi)
        .patch(0x5B2B, row)
        .patch(0x5B4A + idx, (ptr & 0xff) as u8)
        .patch(0x5B4B + idx, (ptr >> 8) as u8);
    for i in 0..12u16 {
        case = case.patch(ptr + i, 0x80u8.wrapping_add((i as u8).wrapping_mul(3)));
    }
    for i in 0..6u16 {
        case = case.patch(0x4D5E + i, 0x20u8.wrapping_add(i as u8));
        case = case.patch(0x4E1E + i, i as u8);
    }
    case
}

fn shrp_hit_para(
    case: Case,
    shrp_y: u8,
    shrp_xhi: u8,
    para_status: u8,
    para_old_status: u8,
    para_xpos: u8,
    para_old_ypos: u8,
) -> Case {
    case.patch(0x85, 0x00)
        .patch(0x587A, shrp_y)
        .patch(0x585E, shrp_xhi)
        .patch(0x5850, 0x10)
        .patch(0x5896, 0x03)
        .patch(0x436D, para_status)
        .patch(0x436E, para_old_status)
        .patch(0x436F, para_xpos)
        .patch(0x4371, para_old_ypos)
        .patch(0x76, 0xFF)
        .patch(0x60AE, 0xFF)
        .patch(0x42E4, 0x00)
        .patch(0x42E5, 0x00)
}

#[allow(clippy::too_many_arguments)]
fn shrp_hit_flier(
    case: Case,
    shrp_y: u8,
    shrp_xhi: u8,
    flier_type: u8,
    flier_status: u8,
    old_x_hi: u8,
    old_x_lo: u8,
    old_y: u8,
    x_vel: u8,
) -> Case {
    case.patch(0x85, 0x00)
        .patch(0x587A, shrp_y)
        .patch(0x585E, shrp_xhi)
        .patch(0x5850, 0x10)
        .patch(0x5896, 0x03)
        .patch(0x4345, flier_type)
        .patch(0x4346, old_y)
        .patch(0x4347, old_x_hi)
        .patch(0x4348, old_x_lo)
        .patch(0x4349, flier_status)
        .patch(0x434D, x_vel)
        .patch(0x76, 0xFF)
        .patch(0x7E, 0xFF)
        .patch(0x642A, 0xFF)
        .patch(0x42E4, 0x00)
        .patch(0x42E5, 0x00)
}

fn routines() -> Vec<Routine> {
    vec![
        Routine {
            name: "delay_41k",
            entry: 0x4207,
            cases: vec![Case::new("basic"), Case::random("random0")],
        },
        Routine {
            name: "read_paddle",
            entry: 0x4212,
            cases: vec![
                Case::new("index0-zero").patch(0x42DE, 0).paddle(0, 0.0),
                Case::new("index0-half").patch(0x42DE, 0).paddle(0, 0.5),
                Case::new("index0-full").patch(0x42DE, 0).paddle(0, 1.0),
                Case::new("index3-full").patch(0x42DE, 3).paddle(3, 0.9),
                Case::new("index0-overflow").patch(0x42DE, 0).paddle(0, 1.5),
                Case::random("random0"),
                Case::random("random1"),
                Case::random("random2"),
            ],
        },
        Routine {
            name: "check_button",
            entry: 0x423F,
            cases: vec![
                Case::new("early-rts").patch(0x42DF, 0),
                Case::new("debounce-decrement")
                    .patch(0x42DF, 1)
                    .patch(0x42D8, 2),
                Case::new("button-up")
                    .patch(0x42DF, 1)
                    .patch(0x42D8, 0)
                    .patch(0x42DE, 0)
                    .button(0, false),
                Case::new("button-down")
                    .patch(0x42DF, 1)
                    .patch(0x42D8, 0)
                    .patch(0x42DE, 0)
                    .button(0, true),
                Case::new("button2-down")
                    .patch(0x42DF, 1)
                    .patch(0x42D8, 0)
                    .patch(0x42DE, 2)
                    .button(2, true),
                Case::random("random0"),
                Case::random("random1"),
                Case::random("random2"),
            ],
        },
        Routine {
            name: "redraw_gun",
            entry: 0x4624,
            cases: vec![
                Case::new("same-angle").patch(0x42E9, 0).patch(0x42EA, 0),
                Case::new("next-angle").patch(0x42E9, 0).patch(0x42EA, 1),
                Case::new("wrap-angle")
                    .patch(0x42E9, 0x1F)
                    .patch(0x42EA, 0x20),
                Case::random("random0"),
                Case::random("random1"),
                Case::random("random2"),
            ],
        },
        Routine {
            name: "do_draw_score",
            entry: 0x5C12,
            cases: vec![
                Case::new("zero").patch(0x42EB, 0x00).patch(0x42EC, 0x00),
                Case::new("one").patch(0x42EB, 0x01).patch(0x42EC, 0x00),
                Case::new("ninety-nine")
                    .patch(0x42EB, 0x99)
                    .patch(0x42EC, 0x00),
                Case::new("max-bcd").patch(0x42EB, 0x99).patch(0x42EC, 0x99),
                Case::new("all-ones")
                    .patch(0x42EB, 0xFF)
                    .patch(0x42EC, 0xFF),
                Case::random("random0"),
                Case::random("random1"),
                Case::random("random2"),
            ],
        },
        Routine {
            name: "increase_score",
            entry: 0x5BB8,
            cases: vec![
                Case::new("zero-plus-zero")
                    .with_a(0x00)
                    .with_x(0x00)
                    .patch(0x42EB, 0x00)
                    .patch(0x42EC, 0x00),
                Case::new("carry")
                    .with_a(0x01)
                    .with_x(0x00)
                    .patch(0x42EB, 0x99)
                    .patch(0x42EC, 0x00),
                Case::new("overflow")
                    .with_a(0x99)
                    .with_x(0x99)
                    .patch(0x42EB, 0x99)
                    .patch(0x42EC, 0x99),
                Case::new("mid")
                    .with_a(0x50)
                    .with_x(0x50)
                    .patch(0x42EB, 0x50)
                    .patch(0x42EC, 0x50),
                Case::random("random0"),
                Case::random("random1"),
                Case::random("random2"),
            ],
        },
        Routine {
            name: "reduce_score",
            entry: 0x5BE6,
            cases: vec![
                Case::new("borrow-clamp")
                    .with_a(0x01)
                    .with_x(0x00)
                    .patch(0x42EB, 0x00)
                    .patch(0x42EC, 0x00),
                Case::new("zero-minus-zero")
                    .with_a(0x00)
                    .with_x(0x00)
                    .patch(0x42EB, 0x00)
                    .patch(0x42EC, 0x00),
                Case::new("borrow")
                    .with_a(0x01)
                    .with_x(0x00)
                    .patch(0x42EB, 0x00)
                    .patch(0x42EC, 0x01),
                Case::new("max-minus-max")
                    .with_a(0x99)
                    .with_x(0x99)
                    .patch(0x42EB, 0x99)
                    .patch(0x42EC, 0x99),
                Case::random("random0"),
                Case::random("random1"),
                Case::random("random2"),
            ],
        },
        Routine {
            name: "set_text_ptr",
            entry: 0x718A,
            cases: vec![
                Case::new("row0").with_x(0).with_y(0),
                Case::new("row1").with_x(5).with_y(1),
                Case::new("row23").with_x(39).with_y(23),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "output_char",
            entry: 0x719A,
            cases: vec![
                Case::new("char-a")
                    .with_a(0x41)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
                Case::new("char-col5")
                    .with_a(0x42)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x05),
                Case::new("char-high")
                    .with_a(0xFF)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x27),
                Case::random("random0")
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
            ],
        },
        Routine {
            name: "print_dec16",
            entry: 0x7131,
            cases: vec![
                Case::new("zero")
                    .patch(0x7C, 0x00)
                    .patch(0x7D, 0x00)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
                Case::new("one")
                    .patch(0x7C, 0x01)
                    .patch(0x7D, 0x00)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
                Case::new("ninety-nine")
                    .patch(0x7C, 0x99)
                    .patch(0x7D, 0x00)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
                Case::new("max-bcd")
                    .patch(0x7C, 0x99)
                    .patch(0x7D, 0x99)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
                Case::random("random0")
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x04)
                    .patch(0x78, 0x00),
            ],
        },
        Routine {
            name: "do_updates",
            entry: 0x427A,
            cases: vec![
                Case::new("no-hole-check").patch(0x42BB, 0x00),
                hole_check_case(),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "try_drop_para",
            entry: 0x441C,
            cases: vec![
                Case::new("early-out").patch(0x5B28, 0x01),
                Case::new("no-fliers")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DA, 0x00)
                    .patch(0x4345, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00),
                Case::new("one-flier")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DA, 0x00)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x10)
                    .patch(0x4347, 0x20)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x42E4, 0x15)
                    .patch(0x42E5, 0x00)
                    .patch(0x42EF, 0x00),
                Case::new("one-flier-rng")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DA, 0x00)
                    .patch(0x4345, 0x02)
                    .patch(0x4346, 0x30)
                    .patch(0x4347, 0x40)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x42E4, 0x3C)
                    .patch(0x42E5, 0x01)
                    .patch(0x42EF, 0x01),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "try_drop_bomb",
            entry: 0x6928,
            cases: vec![
                Case::new("bomb-ctr-zero").patch(0x42DA, 0x00),
                Case::new("mode-ctr-nonzero")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x01),
                Case::new("drop-ctr-zero")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x00),
                Case::new("no-free-slot")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x6B49, 0x01)
                    .patch(0x6B51, 0x01)
                    .patch(0x6B4A, 0x01)
                    .patch(0x6B52, 0x01)
                    .patch(0x6B4B, 0x01)
                    .patch(0x6B53, 0x01),
                Case::new("no-fliers")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x4345, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00),
                Case::new("drop-bomb")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x6277, 0x10)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x20)
                    .patch(0x4347, 0x05)
                    .patch(0x4348, 0x07)
                    .patch(0x434D, 0x00),
                Case::new("drop-left")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x6277, 0x10)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x20)
                    .patch(0x4347, 0x1D)
                    .patch(0x4348, 0x07)
                    .patch(0x434D, 0x80),
                Case::new("lane-check")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x6277, 0x10)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x10)
                    .patch(0x4347, 0x05)
                    .patch(0x4348, 0x07)
                    .patch(0x434D, 0x00),
                Case::new("lane-collision")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x6277, 0x10)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x10)
                    .patch(0x4347, 0x05)
                    .patch(0x4348, 0x07)
                    .patch(0x434D, 0x00)
                    .patch(0x434F, 0x01)
                    .patch(0x4350, 0x20)
                    .patch(0x4351, 0x06)
                    .patch(0x4357, 0x00),
                Case::new("lane-wrap")
                    .patch(0x42DA, 0x01)
                    .patch(0x42D9, 0x00)
                    .patch(0x42DB, 0x01)
                    .patch(0x6277, 0x10)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x10)
                    .patch(0x4347, 0x04)
                    .patch(0x4348, 0x07)
                    .patch(0x434D, 0x00),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "try_create_flier",
            entry: 0x619A,
            cases: vec![
                // $5B28 | $42D9 != 0 -> immediate rts.
                Case::new("early-out").patch(0x5B28, 0x01),
                // rng step crosses the spawn threshold -> rts.
                Case::new("rng-above-threshold")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x00)
                    .patch(0x42EE, 0x10),
                // All four flier records occupied -> no free slot.
                Case::new("no-free-slot")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x00)
                    .patch(0x42EE, 0xFF)
                    .patch(0x4345, 0x01)
                    .patch(0x434F, 0x01)
                    .patch(0x4359, 0x01)
                    .patch(0x4363, 0x01),
                // rng low byte carry increments the high byte, then spawns.
                Case::new("rng-carry")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0xF0)
                    .patch(0x42E5, 0x10)
                    .patch(0x42EE, 0xFF)
                    .patch(0x42EF, 0x00)
                    .patch(0x42DA, 0x00)
                    .patch(0x6277, 0x10),
                // Lane 0 clear, direction bit 0 -> bomber flying left.
                Case::new("spawn-bomber")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x10)
                    .patch(0x42EE, 0xFF)
                    .patch(0x42EF, 0x00)
                    .patch(0x42DA, 0x00)
                    .patch(0x6277, 0x10),
                // Lane 0 clear, direction bit 1 -> helicopter flying right.
                Case::new("spawn-heli")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x01)
                    .patch(0x42E5, 0x10)
                    .patch(0x42EE, 0xFF)
                    .patch(0x42EF, 0x00)
                    .patch(0x42DA, 0x00)
                    .patch(0x6277, 0x10),
                // Comm flag adds 4 to the spawned status.
                Case::new("spawn-comm")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x01)
                    .patch(0x42E5, 0x10)
                    .patch(0x42EE, 0xFF)
                    .patch(0x42EF, 0x00)
                    .patch(0x42DA, 0x05)
                    .patch(0x6277, 0x10),
                // Same-row neighbour of the opposite type forces next lane,
                // and the retry counter is exhausted -> give up.
                Case::new("lane-collision-giveup")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x10)
                    .patch(0x42EE, 0xFF)
                    .patch(0x42EF, 0x01)
                    .patch(0x42DA, 0x00)
                    .patch(0x6277, 0x10)
                    .patch(0x6281, 0x00)
                    .patch(0x6282, 0x01)
                    .patch(0x4345, 0x01)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x10),
                // Collision on lane 1, retry moves to lane 2 and spawns.
                Case::new("lane-retry-spawn")
                    .patch(0x5B28, 0x00)
                    .patch(0x42D9, 0x00)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x10)
                    .patch(0x42EE, 0xFF)
                    .patch(0x42EF, 0x02)
                    .patch(0x42DA, 0x00)
                    .patch(0x6278, 0x20)
                    .patch(0x6279, 0x30)
                    .patch(0x6281, 0x00)
                    .patch(0x6282, 0x01)
                    .patch(0x4345, 0x01)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x20),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "update_paras",
            entry: 0x4ABE,
            cases: vec![
                // All eight records inactive: both delay_168 calls run and
                // the cursor walks from $00 to $28.
                Case::new("all-empty"),
                // Slot 0 chute falls one row, then erase-old and draw-new
                // both take the chute branch.
                Case::new("normal-descent")
                    .patch(0x436D, 0x01)
                    .patch(0x4370, 0x10)
                    .patch(0x4371, 0x10),
                // Slot 0 bomber free-falls three rows and decays $81 to $80.
                Case::new("freefall")
                    .patch(0x436D, 0x81)
                    .patch(0x436E, 0x81)
                    .patch(0x4370, 0x10)
                    .patch(0x4371, 0x10),
                // $FF is the countdown floor and must not decay.
                Case::new("freefall-max")
                    .patch(0x436D, 0xFF)
                    .patch(0x436E, 0xFF)
                    .patch(0x4370, 0x10)
                    .patch(0x4371, 0x10),
                // A chute crosses the stop row: clean landing raises ground.
                Case::new("landing-chute")
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x01)
                    .patch(0x4370, 0xB4)
                    .patch(0x4371, 0xB4),
                // A bomber lands on a normal column and takes the ground
                // height down one before exploding.
                Case::new("landing-bomber-collateral")
                    .patch(0x436D, 0x81)
                    .patch(0x436E, 0x81)
                    .patch(0x436F, 0x02)
                    .patch(0x4370, 0xA4)
                    .patch(0x4371, 0xA4)
                    .patch(0x43E5, 0x03),
                // Column $10 is exempt from the collateral ground damage.
                Case::new("landing-bomber-nocollateral")
                    .patch(0x436D, 0x81)
                    .patch(0x436E, 0x81)
                    .patch(0x436F, 0x10)
                    .patch(0x4370, 0xAF)
                    .patch(0x4371, 0xAF)
                    .patch(0x43F5, 0x01),
                // A zero ground height also skips the collateral branch.
                Case::new("landing-bomber-zero-ground")
                    .patch(0x436D, 0x81)
                    .patch(0x436E, 0x81)
                    .patch(0x436F, 0x05)
                    .patch(0x4370, 0xB4)
                    .patch(0x4371, 0xB4),
                // Inactive record with a chute in old_status: erase only.
                Case::new("erase-chute")
                    .patch(0x436E, 0x01)
                    .patch(0x4371, 0x10),
                // Inactive record with a bomber in old_status: erase only.
                Case::new("erase-nochute")
                    .patch(0x436E, 0x81)
                    .patch(0x4371, 0x10),
                // The last record ($78 = $23) still runs and then returns.
                Case::new("last-slot")
                    .patch(0x4390, 0x01)
                    .patch(0x4391, 0x01)
                    .patch(0x4393, 0x10)
                    .patch(0x4394, 0x10),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "delay_168",
            entry: 0x4BC3,
            cases: vec![Case::new("basic"), Case::random("random0")],
        },
        Routine {
            name: "update_bombs",
            entry: 0x69D6,
            cases: vec![
                // Both slots inactive: no erase, no draw, straight to return.
                Case::new("all-inactive"),
                // An old sprite is erased before the slot is retired.
                Case::new("erase-only")
                    .patch(0x6B49, 0x01)
                    .patch(0x6B4B, 0x03)
                    .patch(0x6B4D, 0x20)
                    .patch(0x6B4F, 0x50),
                // Rightward bomb moves 3 pixels inside the tile.
                Case::new("draw-right")
                    .patch(0x6B51, 0x01)
                    .patch(0x6B53, 0x03)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0x50),
                // Leftward bomb moves 3 pixels inside the tile.
                Case::new("draw-left")
                    .patch(0x6B51, 0x81)
                    .patch(0x6B53, 0x03)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0x50),
                // Rightward step crosses 7 and carries into x_hi.
                Case::new("right-wrap")
                    .patch(0x6B51, 0x01)
                    .patch(0x6B53, 0x05)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0x50),
                // Leftward step borrows and wraps back to 6.
                Case::new("left-wrap")
                    .patch(0x6B51, 0x81)
                    .patch(0x6B53, 0x02)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0x50),
                // Still above the floor: no gun test.
                Case::new("below-floor")
                    .patch(0x6B51, 0x01)
                    .patch(0x6B53, 0x03)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0x50),
                // Reaching exactly $9B enters the gun test and misses.
                Case::new("at-floor")
                    .patch(0x6B51, 0x01)
                    .patch(0x6B53, 0x03)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0x9A),
                // Past $AC: the bomb hits the gun and arms the timer.
                Case::new("hit-gun")
                    .patch(0x6B51, 0x01)
                    .patch(0x6B53, 0x03)
                    .patch(0x6B55, 0x20)
                    .patch(0x6B57, 0xB0),
                // Second slot active: exercises the loop tail and stride.
                Case::new("slot1-active")
                    .patch(0x6B52, 0x01)
                    .patch(0x6B54, 0x03)
                    .patch(0x6B56, 0x20)
                    .patch(0x6B58, 0x50),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "update_fliers",
            entry: 0x628A,
            cases: vec![
                // All four records inactive: only the erase/draw helper runs.
                Case::new("all-inactive")
                    .patch(0x4345, 0x00)
                    .patch(0x4349, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // One helicopter: status 1, rightward velocity, rotor tone.
                Case::new("heli-right")
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x50)
                    .patch(0x4347, 0x20)
                    .patch(0x4348, 0x03)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x50)
                    .patch(0x434B, 0x20)
                    .patch(0x434C, 0x03)
                    .patch(0x434D, 0x01)
                    .patch(0x434E, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // One bomber: status 6, leftward velocity, no rotor tone.
                Case::new("bomber-left")
                    .patch(0x4345, 0x06)
                    .patch(0x4346, 0x50)
                    .patch(0x4347, 0x20)
                    .patch(0x4348, 0x03)
                    .patch(0x4349, 0x06)
                    .patch(0x434A, 0x50)
                    .patch(0x434B, 0x20)
                    .patch(0x434C, 0x03)
                    .patch(0x434D, 0xFD)
                    .patch(0x434E, 0x01)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // Rightward step reaches 7 and carries into x_hi.
                Case::new("right-wrap")
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x50)
                    .patch(0x4347, 0x20)
                    .patch(0x4348, 0x06)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x50)
                    .patch(0x434B, 0x20)
                    .patch(0x434C, 0x06)
                    .patch(0x434D, 0x01)
                    .patch(0x434E, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // Leftward step borrows and wraps back to 6.
                Case::new("left-wrap")
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x50)
                    .patch(0x4347, 0x20)
                    .patch(0x4348, 0x02)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x50)
                    .patch(0x434B, 0x20)
                    .patch(0x434C, 0x02)
                    .patch(0x434D, 0xFD)
                    .patch(0x434E, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // x_hi $2B is inside the off-screen kill window.
                Case::new("offscreen-kill")
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x50)
                    .patch(0x4347, 0x2B)
                    .patch(0x4348, 0x03)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x50)
                    .patch(0x434B, 0x2B)
                    .patch(0x434C, 0x03)
                    .patch(0x434D, 0x00)
                    .patch(0x434E, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // x_hi $FD is past the left edge but is not retired.
                Case::new("past-left-edge")
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x50)
                    .patch(0x4347, 0xFD)
                    .patch(0x4348, 0x03)
                    .patch(0x4349, 0x01)
                    .patch(0x434A, 0x50)
                    .patch(0x434B, 0xFD)
                    .patch(0x434C, 0x03)
                    .patch(0x434D, 0x00)
                    .patch(0x434E, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x4367, 0x00),
                // Only the last record is active: loop tail reaches the tone.
                Case::new("last-slot")
                    .patch(0x4345, 0x00)
                    .patch(0x4349, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4353, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x435D, 0x00)
                    .patch(0x4363, 0x01)
                    .patch(0x4364, 0x50)
                    .patch(0x4365, 0x20)
                    .patch(0x4366, 0x03)
                    .patch(0x4367, 0x01)
                    .patch(0x4368, 0x50)
                    .patch(0x4369, 0x20)
                    .patch(0x436A, 0x03)
                    .patch(0x436B, 0x01)
                    .patch(0x436C, 0x00),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "check_sabotage",
            entry: 0x58F8,
            cases: vec![
                // Gun explosion timer is live: immediate return.
                Case::new("early-return").patch(0x42E8, 0x01),
                // No ground column is breached: the two 16-byte sums stay low.
                Case::new("no-breach")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F4, 0x00)
                    .patch(0x43F5, 0x00)
                    .patch(0x43FA, 0x00)
                    .patch(0x43FB, 0x00)
                    .patch(0x43E5, 0x00)
                    .patch(0x43E6, 0x00)
                    .patch(0x43E7, 0x00)
                    .patch(0x43E8, 0x00)
                    .patch(0x43E9, 0x00)
                    .patch(0x43EA, 0x00)
                    .patch(0x43EB, 0x00)
                    .patch(0x43EC, 0x00)
                    .patch(0x43ED, 0x00)
                    .patch(0x43EE, 0x00)
                    .patch(0x43EF, 0x00)
                    .patch(0x43F0, 0x00)
                    .patch(0x43F1, 0x00)
                    .patch(0x43F2, 0x00)
                    .patch(0x43F3, 0x00)
                    .patch(0x43FC, 0x00)
                    .patch(0x43FD, 0x00)
                    .patch(0x43FE, 0x00)
                    .patch(0x43FF, 0x00)
                    .patch(0x4400, 0x00)
                    .patch(0x4401, 0x00)
                    .patch(0x4402, 0x00)
                    .patch(0x4403, 0x00)
                    .patch(0x4404, 0x00)
                    .patch(0x4405, 0x00)
                    .patch(0x4406, 0x00)
                    .patch(0x4407, 0x00)
                    .patch(0x4408, 0x00)
                    .patch(0x4409, 0x00),
                // A live paratrooper aborts the walk before it starts.
                Case::new("para-busy")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F5, 0x04)
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x00),
                // A live flier also aborts the walk.
                Case::new("flier-busy")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F5, 0x04)
                    .patch(0x436D, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x01),
                // $43F5 >= 4 picks the left side; the X=$10 probe explodes the gun.
                Case::new("explode-left")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F5, 0x04)
                    .patch(0x43F6, 0x00)
                    .patch(0x436D, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4377, 0x00)
                    .patch(0x437C, 0x00)
                    .patch(0x4381, 0x00)
                    .patch(0x4386, 0x00)
                    .patch(0x438B, 0x00)
                    .patch(0x4390, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4391, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x00),
                // $43FA >= 4 picks the right side; the X=$15 probe explodes the gun.
                Case::new("explode-right")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F5, 0x00)
                    .patch(0x43FA, 0x04)
                    .patch(0x43F9, 0x00)
                    .patch(0x436D, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4377, 0x00)
                    .patch(0x437C, 0x00)
                    .patch(0x4381, 0x00)
                    .patch(0x4386, 0x00)
                    .patch(0x438B, 0x00)
                    .patch(0x4390, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4391, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x00),
                // Left-side breach at column 0; the walker steps and draws twice.
                Case::new("need-move-left")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43E5, 0x04)
                    .patch(0x43E6, 0x00)
                    .patch(0x43E7, 0x00)
                    .patch(0x43E8, 0x00)
                    .patch(0x43E9, 0x00)
                    .patch(0x43EA, 0x00)
                    .patch(0x43EB, 0x00)
                    .patch(0x43EC, 0x00)
                    .patch(0x43ED, 0x00)
                    .patch(0x43EE, 0x00)
                    .patch(0x43EF, 0x00)
                    .patch(0x43F0, 0x00)
                    .patch(0x43F1, 0x00)
                    .patch(0x43F2, 0x00)
                    .patch(0x43F3, 0x00)
                    .patch(0x43F4, 0x00)
                    .patch(0x43F5, 0x00)
                    .patch(0x43FA, 0x00)
                    .patch(0x43FB, 0x00)
                    .patch(0x436D, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4377, 0x00)
                    .patch(0x437C, 0x00)
                    .patch(0x4381, 0x00)
                    .patch(0x4386, 0x00)
                    .patch(0x438B, 0x00)
                    .patch(0x4390, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4391, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x00),
                // Right-side breach at $43FB; the walker steps and wraps x_lo.
                Case::new("need-move-right")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F5, 0x00)
                    .patch(0x43FA, 0x00)
                    .patch(0x43FB, 0x03)
                    .patch(0x43F9, 0x00)
                    .patch(0x436D, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4377, 0x00)
                    .patch(0x437C, 0x00)
                    .patch(0x4381, 0x00)
                    .patch(0x4386, 0x00)
                    .patch(0x438B, 0x00)
                    .patch(0x4390, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4391, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x00),
                // The second 16-byte sum reaches 4 and picks the right side.
                Case::new("right-sum")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x00)
                    .patch(0x43F4, 0x00)
                    .patch(0x43F5, 0x00)
                    .patch(0x43FA, 0x00)
                    .patch(0x43FB, 0x00)
                    .patch(0x4409, 0x04)
                    .patch(0x4408, 0x00)
                    .patch(0x436D, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4377, 0x00)
                    .patch(0x437C, 0x00)
                    .patch(0x4381, 0x00)
                    .patch(0x4386, 0x00)
                    .patch(0x438B, 0x00)
                    .patch(0x4390, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4391, 0x00)
                    .patch(0x42D5, 0x00)
                    .patch(0x6429, 0x00),
                // Walking already armed: one down step and a single draw.
                Case::new("move-down")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x01)
                    .patch(0x5B28, 0x01)
                    .patch(0x5B26, 0x00)
                    .patch(0x5B2D, 0x01)
                    .patch(0x5B2A, 0x00)
                    .patch(0x5B29, 0x00)
                    .patch(0x5B2B, 0x20),
                // Two down steps before the counter reaches zero.
                Case::new("move-down-two")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x01)
                    .patch(0x5B28, 0x01)
                    .patch(0x5B26, 0x00)
                    .patch(0x5B2D, 0x02)
                    .patch(0x5B2A, 0x00)
                    .patch(0x5B29, 0x00)
                    .patch(0x5B2B, 0x20),
                // Height code 0 selects the $5B2D row table.
                Case::new("set0-path")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x01)
                    .patch(0x5B28, 0x01)
                    .patch(0x5B26, 0x01)
                    .patch(0x5B2D, 0x01)
                    .patch(0x5B2C, 0x00)
                    .patch(0x5B2A, 0x00)
                    .patch(0x5B29, 0x00)
                    .patch(0x5B2B, 0x20),
                // Height code 3 selects the $5B3B row table.
                Case::new("set3-path")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x01)
                    .patch(0x5B28, 0x01)
                    .patch(0x5B26, 0x01)
                    .patch(0x5B2D, 0x01)
                    .patch(0x5B2C, 0x03)
                    .patch(0x5B2A, 0x00)
                    .patch(0x5B29, 0x00)
                    .patch(0x5B2B, 0x20),
                Case::random("random0"),
                Case::random("random1")
                    .patch(0x42E8, 0x00)
                    .patch(0x5B27, 0x01)
                    .patch(0x5B28, 0x01)
                    .patch(0x5B26, 0x00)
                    .patch(0x5B2D, 0x01),
            ],
        },
        Routine {
            name: "drop_para",
            entry: 0x454D,
            cases: vec![
                // Threshold 0 always bails after the RNG update.
                Case::new("bail")
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x42ED, 0x00),
                // First slot is free: leave pc at $4571 for the tail.
                Case::new("free-slot-first")
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x42ED, 0xFF)
                    .patch(0x436D, 0x00)
                    .patch(0x436E, 0x00),
                // First slot busy, second free: exercises the loop tail.
                Case::new("free-slot-later")
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x42ED, 0xFF)
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4373, 0x00),
                // All eight records busy: scan ends at $4570 and returns.
                drop_para_busy_case(),
                Case::random("random0"),
                Case::random("random1")
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x42ED, 0xFF)
                    .patch(0x436D, 0x00)
                    .patch(0x436E, 0x00),
            ],
        },
        Routine {
            name: "check_fall_hit",
            entry: 0x4CE6,
            cases: vec![
                // All eight records empty: full scan, restore, rts.
                Case::new("all-empty")
                    .patch(0x436D, 0x00)
                    .patch(0x436E, 0x00)
                    .patch(0x4372, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4377, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437C, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4381, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4386, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438B, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4390, 0x00)
                    .patch(0x4391, 0x00),
                // Active record but a different column.
                Case::new("no-column-match")
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x436F, 0x11)
                    .patch(0x4370, 0x20)
                    .patch(0x7B, 0x10)
                    .patch(0x78, 0x05)
                    .patch(0x7D, 0x20),
                // Column matches but the record index equals $78.
                Case::new("row-skip")
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x436F, 0x10)
                    .patch(0x4370, 0x20)
                    .patch(0x7B, 0x10)
                    .patch(0x78, 0x00)
                    .patch(0x7D, 0x20),
                // Gun row window misses below the para.
                Case::new("window-miss-low")
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x436F, 0x10)
                    .patch(0x4370, 0x40)
                    .patch(0x7B, 0x10)
                    .patch(0x78, 0x05)
                    .patch(0x7D, 0x20),
                // Gun row window misses above the para.
                Case::new("window-miss-high")
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x436F, 0x10)
                    .patch(0x4370, 0x10)
                    .patch(0x7B, 0x10)
                    .patch(0x78, 0x05)
                    .patch(0x7D, 0x20),
                // Full window hit: record marked $FF and explode_para called.
                Case::new("hit")
                    .patch(0x436D, 0x01)
                    .patch(0x436E, 0x00)
                    .patch(0x436F, 0x10)
                    .patch(0x4370, 0x20)
                    .patch(0x7B, 0x10)
                    .patch(0x78, 0x05)
                    .patch(0x7D, 0x20),
                // Already $FF: the hit is skipped.
                Case::new("already-ff")
                    .patch(0x436D, 0xFF)
                    .patch(0x436E, 0x00)
                    .patch(0x436F, 0x10)
                    .patch(0x4370, 0x20)
                    .patch(0x7B, 0x10)
                    .patch(0x78, 0x05)
                    .patch(0x7D, 0x20),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "draw_para_body",
            entry: 0x4C32,
            cases: vec![
                // $7E nonzero: four plain XOR rows and the $4C8D rts.
                Case::new("plain-rows")
                    .with_x(9)
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x80)
                    .patch(0x7E, 0x01),
                // $7E zero and all four pixels zero: branch skips every jsr.
                Case::new("check-all-zero")
                    .with_x(9)
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x80)
                    .patch(0x7E, 0x00)
                    .patch(0x8028, 0x00)
                    .patch(0x802C, 0x00)
                    .patch(0x8030, 0x00)
                    .patch(0x8034, 0x00),
                // A nonzero first pixel takes the check_fall_hit jsr.
                Case::new("check-hit-first")
                    .with_x(9)
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x80)
                    .patch(0x7E, 0x00)
                    .patch(0x8028, 0x01)
                    .patch(0x802C, 0x00)
                    .patch(0x8030, 0x00)
                    .patch(0x8034, 0x00),
                // Nonzero pixels in every row take all four jsrs.
                Case::new("check-hit-all")
                    .with_x(9)
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x80)
                    .patch(0x7E, 0x00)
                    .patch(0x8028, 0x02)
                    .patch(0x802C, 0x04)
                    .patch(0x8030, 0x08)
                    .patch(0x8034, 0x10),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "draw_para_no_chute",
            entry: 0x4BCB,
            cases: vec![
                Case::new("slot0-row0").with_x(0).with_y(0),
                Case::new("slot0-row7").with_x(0).with_y(7),
                Case::new("slot5-row3").with_x(5).with_y(3),
                Case::new("last-slot-row7").with_x(35).with_y(7),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "explode_para",
            entry: 0x4D36,
            cases: vec![
                Case::new("slot0")
                    .with_x(0)
                    .patch(0x436F, 0x20)
                    .patch(0x4370, 0x30),
                Case::new("slot5")
                    .with_x(5)
                    .patch(0x4374, 0x7F)
                    .patch(0x4375, 0xB4),
                Case::new("last-slot")
                    .with_x(35)
                    .patch(0x4392, 0x01)
                    .patch(0x4393, 0xFE),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "erase_draw_flier",
            entry: 0x6368,
            cases: vec![
                // Both statuses live: erase and draw rows until Y reaches $26.
                Case::new("both-active")
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x81)
                    .patch(0x7B, 0x00)
                    .patch(0x7C, 0x82)
                    .patch(0x79, 0x01)
                    .patch(0x7A, 0x01)
                    .patch(0x7E, 0x08)
                    .patch(0x7F, 0x08)
                    .patch(0x80, 0x20)
                    .patch(0x81, 0x20),
                // Old status only: erase path, draw branch skipped.
                Case::new("erase-only")
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x81)
                    .patch(0x7B, 0x00)
                    .patch(0x7C, 0x82)
                    .patch(0x79, 0x01)
                    .patch(0x7A, 0x00)
                    .patch(0x7E, 0x08)
                    .patch(0x7F, 0x08)
                    .patch(0x80, 0x20)
                    .patch(0x81, 0x20),
                // New status only: draw path, erase branch skipped.
                Case::new("draw-only")
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x81)
                    .patch(0x7B, 0x00)
                    .patch(0x7C, 0x82)
                    .patch(0x79, 0x00)
                    .patch(0x7A, 0x01)
                    .patch(0x7E, 0x08)
                    .patch(0x7F, 0x08)
                    .patch(0x80, 0x20)
                    .patch(0x81, 0x20),
                // Column at $26 takes the bcs skip on every byte.
                Case::new("skip-column")
                    .with_y(0)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x81)
                    .patch(0x7B, 0x00)
                    .patch(0x7C, 0x82)
                    .patch(0x79, 0x01)
                    .patch(0x7A, 0x01)
                    .patch(0x7E, 0x08)
                    .patch(0x7F, 0x08)
                    .patch(0x80, 0x26)
                    .patch(0x81, 0x26),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "draw_bomb",
            entry: 0x6A87,
            cases: vec![
                // Screen bytes zero: XOR result equals the bitmap, no scan.
                Case::new("no-collision")
                    .with_x(0)
                    .with_y(1)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x08)
                    .patch(0x7F, 0x00)
                    .patch(0x8021, 0x00)
                    .patch(0x8025, 0x00)
                    .patch(0x8029, 0x00)
                    .patch(0x802D, 0x00),
                // A mismatch enters the scan, but $7F zero returns at once.
                Case::new("collision-noscan")
                    .with_x(0)
                    .with_y(1)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x08)
                    .patch(0x7F, 0x00)
                    .patch(0x8021, 0x01)
                    .patch(0x8025, 0x01)
                    .patch(0x8029, 0x01)
                    .patch(0x802D, 0x01),
                // Scan runs over eight empty shell records and returns.
                Case::new("collision-scan-empty")
                    .with_x(0)
                    .with_y(1)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x08)
                    .patch(0x7F, 0x01)
                    .patch(0x8021, 0x01)
                    .patch(0x8025, 0x01)
                    .patch(0x8029, 0x01)
                    .patch(0x802D, 0x01)
                    .patch(0x42F5, 0x00)
                    .patch(0x42FA, 0x00)
                    .patch(0x42FF, 0x00)
                    .patch(0x4304, 0x00)
                    .patch(0x4309, 0x00)
                    .patch(0x430E, 0x00)
                    .patch(0x4313, 0x00)
                    .patch(0x4318, 0x00),
                // Shell 0 matches column/row/mask: bomb cleared and shot fx run.
                Case::new("collision-hit")
                    .with_x(0)
                    .with_y(1)
                    .patch(0x76, 0x00)
                    .patch(0x77, 0x08)
                    .patch(0x7F, 0x01)
                    .patch(0x8021, 0x01)
                    .patch(0x8025, 0x01)
                    .patch(0x8029, 0x01)
                    .patch(0x802D, 0x01)
                    .patch(0x42F5, 0x01)
                    .patch(0x42F8, 0x09)
                    .patch(0x42F6, 0x00)
                    .patch(0x6B51, 0xFF),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "add_shrapnel",
            entry: 0x510E,
            cases: vec![
                // Free slot scan: type 1, three fragments, no sign flips.
                Case::new("free-slot")
                    .patch(0x100, 0x00)
                    .patch(0x101, 0x00)
                    .patch(0x102, 0x10)
                    .patch(0x103, 0x20)
                    .patch(0x104, 0x00)
                    .patch(0x105, 0x01)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x52E5, 0x00),
                // All fourteen slots busy: budget expires and type < 3 gives up.
                Case::new("all-busy-give-up")
                    .patch(0x100, 0x00)
                    .patch(0x101, 0x00)
                    .patch(0x102, 0x10)
                    .patch(0x103, 0x20)
                    .patch(0x104, 0x00)
                    .patch(0x105, 0x01)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x52E5, 0x00)
                    .patch(0x5896, 0x03)
                    .patch(0x5897, 0x03)
                    .patch(0x5898, 0x03)
                    .patch(0x5899, 0x03)
                    .patch(0x589A, 0x03)
                    .patch(0x589B, 0x03)
                    .patch(0x589C, 0x03)
                    .patch(0x589D, 0x03)
                    .patch(0x589E, 0x03)
                    .patch(0x589F, 0x03)
                    .patch(0x58A0, 0x03)
                    .patch(0x58A1, 0x03)
                    .patch(0x58A2, 0x03)
                    .patch(0x58A3, 0x03),
                // Type >= 3 keeps an occupied slot after the budget expires.
                Case::new("type3-force-slot")
                    .patch(0x100, 0x00)
                    .patch(0x101, 0x00)
                    .patch(0x102, 0x10)
                    .patch(0x103, 0x20)
                    .patch(0x104, 0x00)
                    .patch(0x105, 0x03)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x52E5, 0x00)
                    .patch(0x5896, 0x03)
                    .patch(0x5897, 0x03)
                    .patch(0x5898, 0x03)
                    .patch(0x5899, 0x03)
                    .patch(0x589A, 0x03)
                    .patch(0x589B, 0x03)
                    .patch(0x589C, 0x03)
                    .patch(0x589D, 0x03)
                    .patch(0x589E, 0x03)
                    .patch(0x589F, 0x03)
                    .patch(0x58A0, 0x03)
                    .patch(0x58A1, 0x03)
                    .patch(0x58A2, 0x03)
                    .patch(0x58A3, 0x03),
                // RNG half-byte below the type-1 threshold flips x velocity.
                Case::new("neg-x")
                    .patch(0x100, 0x00)
                    .patch(0x101, 0x00)
                    .patch(0x102, 0x10)
                    .patch(0x103, 0x20)
                    .patch(0x104, 0x00)
                    .patch(0x105, 0x01)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x01)
                    .patch(0x52E5, 0x00),
                // Type 4 takes the unconditional NegY branch.
                Case::new("neg-y")
                    .patch(0x100, 0x00)
                    .patch(0x101, 0x00)
                    .patch(0x102, 0x10)
                    .patch(0x103, 0x20)
                    .patch(0x104, 0x00)
                    .patch(0x105, 0x04)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x52E5, 0x00),
                // $52E0 starts at 1, so the second fragment reuses the colour.
                Case::new("reuse-color")
                    .patch(0x100, 0x00)
                    .patch(0x101, 0x00)
                    .patch(0x102, 0x10)
                    .patch(0x103, 0x20)
                    .patch(0x104, 0x00)
                    .patch(0x105, 0x01)
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x02)
                    .patch(0x52E5, 0x00),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "update_shrapnel",
            entry: 0x52EE,
            cases: vec![
                // All fragments dead: pass 1 erases old frames, pass 2 only
                // advances the RNG and skips the movement block.
                Case::new("all-dead")
                    .patch(0x42E4, 0x00)
                    .patch(0x42E5, 0x00)
                    .patch(0x42E8, 0x00),
                // Slot 0 live: draw old/new frames, collide probe, mirror copy,
                // x/y integration.
                shrap_slot0(Case::new("one-active"), 0x03, 0x10, 0x01, 0x40, 0x02, 0x08),
                // x + negative velocity wraps below zero and borrows xhi.
                shrap_slot0(Case::new("x-wrap-low"), 0x03, 0x00, 0x02, 0x40, 0xFE, 0x08),
                // x + positive velocity crosses $38 and carries into xhi.
                shrap_slot0(Case::new("x-wrap-high"), 0x03, 0x30, 0x01, 0x40, 0x10, 0x08),
                // xhi becomes zero: disable after x integration.
                shrap_slot0(Case::new("disable-xhi"), 0x03, 0x10, 0x00, 0x40, 0x00, 0x08),
                // Gun timer non-zero takes the bne Next path.
                shrap_slot0(Case::new("gun-timer"), 0x03, 0x10, 0x01, 0x40, 0x00, 0x08)
                    .patch(0x42E8, 0x01),
                // Status below 3 takes the bcc Next path.
                shrap_slot0(Case::new("status-low"), 0x02, 0x10, 0x01, 0x40, 0x00, 0x08),
                // y at/above the ground line takes the bcc Next path.
                shrap_slot0(Case::new("y-above"), 0x03, 0x10, 0x01, 0x96, 0x00, 0x08),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "test_shrp_hit_flier",
            entry: 0x5552,
            cases: vec![
                // No active flier records: scan all four and return.
                Case::new("no-live"),
                // Type 1, active, dx=0, dy=0: fragment window clashes.
                shrp_hit_flier(
                    Case::new("clash"),
                    0x40,
                    0x10,
                    0x01,
                    0x01,
                    0x10,
                    0x00,
                    0x40,
                    0x00,
                ),
                // Horizontal gap >= 4 (and not $FF) skips the record.
                shrp_hit_flier(
                    Case::new("x-miss"),
                    0x40,
                    0x10,
                    0x01,
                    0x01,
                    0x20,
                    0x00,
                    0x40,
                    0x00,
                ),
                // Vertical gap in [$0A,$FB] skips the record.
                shrp_hit_flier(
                    Case::new("y-far"),
                    0x40,
                    0x10,
                    0x01,
                    0x01,
                    0x10,
                    0x00,
                    0x20,
                    0x00,
                ),
                // dy = $FC is negative: the FlierBelow path negates it.
                shrp_hit_flier(
                    Case::new("flier-below"),
                    0x40,
                    0x10,
                    0x01,
                    0x01,
                    0x10,
                    0x00,
                    0x44,
                    0x00,
                ),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "test_shrp_hit_para",
            entry: 0x5491,
            cases: vec![
                // No live para slots: scan all eight records and return.
                Case::new("no-live"),
                // Chute still attached (old_status < $80): below row 4 pops it.
                shrp_hit_para(Case::new("chute-pop"), 0x40, 0x10, 0x01, 0x01, 0x10, 0x40),
                // Body shot: old_status >= 4 clears the slot and scores +2.
                shrp_hit_para(Case::new("body-shot"), 0x40, 0x10, 0x05, 0x05, 0x10, 0x40),
                // Old status has bit7 set: negative dy takes the ParaBelow path.
                shrp_hit_para(Case::new("para-below"), 0x40, 0x10, 0x01, 0xFF, 0x10, 0x40),
                // Horizontal gap >= 2 skips the slot.
                shrp_hit_para(Case::new("x-miss"), 0x40, 0x10, 0x01, 0x01, 0x20, 0x40),
                // Vertical gap >= $0A skips the slot.
                shrp_hit_para(Case::new("y-far"), 0x40, 0x10, 0x01, 0x01, 0x10, 0x20),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "draw_shrap_frag",
            entry: 0x5420,
            cases: vec![
                // Even fragment offset selects the first color mask.
                shrap_frag(Case::new("even-row"), 0x00, 0x00, 0x00),
                // Odd fragment offset selects the second color mask.
                shrap_frag(Case::new("odd-row"), 0x00, 0x01, 0x00),
                // Non-zero color set shifts the mask index.
                shrap_frag(Case::new("color-set"), 0x05, 0x02, 0x04),
                // A high screen row walks further into the address tables.
                shrap_frag(Case::new("row-high"), 0x3F, 0x03, 0x02),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "draw_walking_para",
            entry: 0x5A6B,
            cases: vec![
                // Frame 0, first HIRES row.
                walking_para(Case::new("frame0"), 0x00, 0x00, 0x00, 0x6000),
                // Even frame index selects the second table entry.
                walking_para(Case::new("frame2"), 0x02, 0x00, 0x40, 0x6000),
                // xlo $60 -> X $C0 crosses the $5B4A page; row $A5 also
                // crosses the $4D5E/$4E1E row tables.
                walking_para(Case::new("page-cross"), 0x60, 0x00, 0xA5, 0x6100),
                // Last HIRES row with a non-zero column offset.
                walking_para(Case::new("high-row"), 0x00, 0x28, 0xBF, 0x6000),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "bomb_shot_fx",
            entry: 0x6B1D,
            cases: vec![
                Case::new("basic"),
                Case::new("stack-low").with_sp(0x80),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "add_bomb_shrapnel",
            entry: 0x6B2F,
            cases: vec![
                // Slot 0: plain table reads.
                Case::new("slot0").with_x(0x00),
                // Slot 7: last in-range bomb record.
                Case::new("slot7").with_x(0x07),
                // X $AB crosses the $6B55/$6B53/$6B57 table pages.
                Case::new("page-cross").with_x(0xAB),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "cold_init",
            entry: 0x4000,
            cases: vec![Case::new("basic"), Case::random("random0")],
        },
        Routine {
            name: "warm_init",
            entry: 0x400E,
            cases: vec![
                // Current high byte below the record: no promotion.
                Case::new("hi-lower")
                    .patch(0x42EC, 0x00)
                    .patch(0x42E7, 0x01),
                // Current high byte above the record: promote.
                Case::new("hi-higher")
                    .patch(0x42EC, 0x02)
                    .patch(0x42E7, 0x01),
                // Equal high bytes, low byte below: no promotion.
                Case::new("lo-lower")
                    .patch(0x42EC, 0x01)
                    .patch(0x42E7, 0x01)
                    .patch(0x42EB, 0x00)
                    .patch(0x42E6, 0x01),
                // Equal high bytes, low byte above: promote.
                Case::new("lo-higher")
                    .patch(0x42EC, 0x01)
                    .patch(0x42E7, 0x01)
                    .patch(0x42EB, 0x02)
                    .patch(0x42E6, 0x01),
                // Equal scores: the tie is promoted.
                Case::new("tie")
                    .patch(0x42EC, 0x01)
                    .patch(0x42E7, 0x01)
                    .patch(0x42EB, 0x01)
                    .patch(0x42E6, 0x01),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "erase_and_start",
            entry: 0x42BC,
            cases: vec![
                Case::new("basic"),
                Case::random("random0"),
                Case::random("random1"),
            ],
        },
        Routine {
            name: "explode_gun",
            entry: 0x6C06,
            cases: vec![
                Case::new("first-time").patch(0x6C5B, 0x00),
                Case::new("repeat").patch(0x6C5B, 0x01),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "make_sounds",
            entry: 0x6C5C,
            cases: vec![
                Case::new("no-force-advance")
                    .patch(0x6CD7, 0x00)
                    .patch(0x6CD5, 0x00),
                Case::new("no-force-play")
                    .patch(0x6CD7, 0x00)
                    .patch(0x6CD5, 0x80)
                    .patch(0x42D5, 0x00),
                Case::new("no-force-set9")
                    .patch(0x6CD7, 0x00)
                    .patch(0x6CD5, 0x80)
                    .patch(0x42D5, 0x01),
                Case::new("force-play")
                    .patch(0x6CD7, 0x01)
                    .patch(0x6CD5, 0x00),
                Case::new("force-advance6")
                    .patch(0x6CD7, 0x01)
                    .patch(0x6CD5, 0x06),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "draw_gun_base",
            entry: 0x6C31,
            cases: vec![Case::new("basic"), Case::random("random0")],
        },
        Routine {
            name: "init_game",
            entry: 0x5CEC,
            cases: vec![Case::new("basic"), Case::random("random0")],
        },
        Routine {
            name: "print_title",
            entry: 0x6D8C,
            cases: vec![
                Case::new("zero-score")
                    .patch(0x42EB, 0x00)
                    .patch(0x42EC, 0x00)
                    .patch(0x42E6, 0x00)
                    .patch(0x42E7, 0x00),
                Case::new("bcd-score")
                    .patch(0x42EB, 0x42)
                    .patch(0x42EC, 0x13)
                    .patch(0x42E6, 0x99)
                    .patch(0x42E7, 0x99),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "fire_shell",
            entry: 0x5DEA,
            cases: vec![
                Case::new("timer-active").patch(0x42E8, 1),
                Case::new("no-free-slot")
                    .patch(0x42E8, 0)
                    .patch(0x42F5, 1)
                    .patch(0x42FE, 1)
                    .patch(0x4307, 1)
                    .patch(0x4310, 1)
                    .patch(0x4319, 1)
                    .patch(0x4322, 1)
                    .patch(0x432B, 1)
                    .patch(0x4334, 1),
                Case::new("slot0-angle0")
                    .patch(0x42E8, 0)
                    .patch(0x42F5, 0)
                    .patch(0x42EA, 0)
                    .patch(0x42E4, 0)
                    .patch(0x42E5, 0)
                    .patch(0x6CD5, 0),
                Case::new("slot0-angle10")
                    .patch(0x42E8, 0)
                    .patch(0x42F5, 0)
                    .patch(0x42EA, 0x10)
                    .patch(0x42E4, 0x5A)
                    .patch(0x42E5, 0xA5)
                    .patch(0x6CD5, 0),
                Case::new("slot0-angle31-neg")
                    .patch(0x42E8, 0)
                    .patch(0x42F5, 0)
                    .patch(0x42EA, 0x1F)
                    .patch(0x42E4, 0xFF)
                    .patch(0x42E5, 0x00)
                    .patch(0x6CD5, 0x80),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "update_shells",
            entry: 0x5EAC,
            cases: {
                // Hires address/pixel the shell probes at (y_hi, x_hi).
                let x_hi = 0x08u8;
                let y_hi = 0x20u8;
                let hit_addr = (u16::from(data_byte(0x4D5E + u16::from(y_hi))) << 8)
                    | u16::from(data_byte(0x4E1E + u16::from(y_hi)));
                let hit_addr =
                    hit_addr.wrapping_add(u16::from(data_byte(0x4EDE + u16::from(x_hi))));
                let pixel = data_byte(0x4FF6 + u16::from(x_hi));
                vec![
                    // Every slot inactive: burn the original per-slot delay loops.
                    Case::new("all-inactive"),
                    // Slot 0 active, steerable: gun-angle table drives dx/dy.
                    Case::new("slot0-steerable")
                        .patch(0x42F5, 0x01)
                        .patch(0x42F6, 0x10)
                        .patch(0x42F7, 0x00)
                        .patch(0x42F8, 0x20)
                        .patch(0x42F9, 0x00)
                        .patch(0x42EA, 0x00)
                        .patch(0x60AD, 0x01)
                        .patch(0x60B8, 0x01)
                        .patch(0x60B9, 0x00)
                        .patch(0x60BA, 0x01)
                        .patch(0x60BB, 0x00),
                    // Slot 0 active, not steerable: stored 16-bit vector.
                    Case::new("slot0-vector")
                        .patch(0x42F5, 0x01)
                        .patch(0x42F6, 0x10)
                        .patch(0x42F7, 0x00)
                        .patch(0x42F8, 0x30)
                        .patch(0x42F9, 0x00)
                        .patch(0x42FA, 0x00)
                        .patch(0x42FB, 0x02)
                        .patch(0x42FC, 0x00)
                        .patch(0x42FD, 0x01)
                        .patch(0x60AD, 0x00),
                    // x high byte wraps to zero -> DisableShell.
                    Case::new("slot0-x-offscreen")
                        .patch(0x42F5, 0x01)
                        .patch(0x42F6, 0x00)
                        .patch(0x42F7, 0x00)
                        .patch(0x42F8, 0x20)
                        .patch(0x42F9, 0x00)
                        .patch(0x42FA, 0x00)
                        .patch(0x42FB, 0x00)
                        .patch(0x42FC, 0x00)
                        .patch(0x42FD, 0x00)
                        .patch(0x60AD, 0x00),
                    // y high byte at/over $BE -> DisableShell.
                    Case::new("slot0-y-offscreen")
                        .patch(0x42F5, 0x01)
                        .patch(0x42F6, 0x10)
                        .patch(0x42F7, 0x00)
                        .patch(0x42F8, 0xBE)
                        .patch(0x42F9, 0x00)
                        .patch(0x42FA, 0x00)
                        .patch(0x42FB, 0x00)
                        .patch(0x42FC, 0x00)
                        .patch(0x42FD, 0x00)
                        .patch(0x60AD, 0x00),
                    // Hires pixel already set at the shell position -> collision
                    // tests (para/bomb/flier) run, all miss, shell disabled.
                    Case::new("slot0-collision")
                        .patch(0x42F5, 0x01)
                        .patch(0x42F6, x_hi)
                        .patch(0x42F7, 0x00)
                        .patch(0x42F8, y_hi)
                        .patch(0x42F9, 0x00)
                        .patch(0x42FA, 0x00)
                        .patch(0x42FB, 0x00)
                        .patch(0x42FC, 0x00)
                        .patch(0x42FD, 0x00)
                        .patch(0x60AD, 0x00)
                        .patch(hit_addr, pixel),
                    Case::random("random0"),
                ]
            },
        },
        Routine {
            name: "test_bomb_shot",
            entry: 0x5FCF,
            cases: vec![
                // Both bomb records inactive: scan twice and return.
                Case::new("no-bombs")
                    .patch(0x6B49, 0x00)
                    .patch(0x6B51, 0x00)
                    .patch(0x6B4A, 0x00)
                    .patch(0x6B52, 0x00),
                // Active bomb but the shell row is too far away.
                Case::new("bomb0-far-y")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x6B49, 0x01)
                    .patch(0x6B51, 0x00)
                    .patch(0x6B4F, 0x00)
                    .patch(0x6B4D, 0x01)
                    .patch(0x6B4B, 0x00),
                // Row matches but the column is too far away.
                Case::new("bomb0-far-x")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x6B49, 0x01)
                    .patch(0x6B51, 0x00)
                    .patch(0x6B4F, 0x20)
                    .patch(0x6B4D, 0x10)
                    .patch(0x6B4B, 0x00),
                // Pixel overlap: clear the bomb and tail-call bomb_shot_fx.
                Case::new("bomb0-hit")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x6B49, 0x01)
                    .patch(0x6B51, 0x00)
                    .patch(0x6B4F, 0x20)
                    .patch(0x6B4D, 0x01)
                    .patch(0x6B4B, 0x00),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "test_para_shot",
            entry: 0x6018,
            cases: vec![
                // All eight para records inactive.
                Case::new("no-paras")
                    .patch(0x436E, 0x00)
                    .patch(0x4373, 0x00)
                    .patch(0x4378, 0x00)
                    .patch(0x437D, 0x00)
                    .patch(0x4382, 0x00)
                    .patch(0x4387, 0x00)
                    .patch(0x438C, 0x00)
                    .patch(0x4391, 0x00),
                // Column mismatch.
                Case::new("column-miss")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x436E, 0x01)
                    .patch(0x436F, 0x10)
                    .patch(0x4371, 0x20),
                // Row distance out of the 0..9 window.
                Case::new("row-miss")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x436E, 0x01)
                    .patch(0x436F, 0x01)
                    .patch(0x4371, 0x00),
                // In window but the body mask does not overlap the shell pixel.
                Case::new("no-clash")
                    .patch(0x7D, 0x00)
                    .patch(0x7F, 0x20)
                    .patch(0x436E, 0x01)
                    .patch(0x436F, 0x01)
                    .patch(0x4371, 0x20),
                // Body pixel overlap: shrapnel + $436D,X = $FF tail.
                Case::new("para0-hit")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x436E, 0x01)
                    .patch(0x436F, 0x01)
                    .patch(0x4371, 0x20),
                // Chute variant (bit7 set) with row distance 4.
                Case::new("para0-chute-hit")
                    .patch(0x7D, 0x03)
                    .patch(0x7F, 0x20)
                    .patch(0x436E, 0x81)
                    .patch(0x436F, 0x01)
                    .patch(0x4371, 0x1C),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "test_flier_shot",
            entry: 0x688A,
            cases: vec![
                // All four flier records inactive.
                Case::new("no-fliers")
                    .patch(0x4345, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00),
                // Type present but status clear -> skip the record.
                Case::new("status-clear")
                    .with_a(0xFF)
                    .with_x(0x20)
                    .with_y(0x20)
                    .patch(0x4345, 0x01)
                    .patch(0x4349, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00),
                // Column difference at/over 4 -> skip.
                Case::new("x-window-miss")
                    .with_a(0xFF)
                    .with_x(0x20)
                    .with_y(0x20)
                    .patch(0x4345, 0x01)
                    .patch(0x4347, 0x10)
                    .patch(0x4349, 0x01)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00),
                // Row difference at/over 10 -> skip.
                Case::new("y-window-miss")
                    .with_a(0xFF)
                    .with_x(0x20)
                    .with_y(0x20)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x00)
                    .patch(0x4347, 0x1F)
                    .patch(0x4349, 0x01)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00),
                // In window but the bitmap byte does not overlap the pixel.
                Case::new("mask-miss")
                    .with_a(0xFF)
                    .with_x(0x20)
                    .with_y(0x20)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x1F)
                    .patch(0x4347, 0x1F)
                    .patch(0x4348, 0x00)
                    .patch(0x4349, 0x01)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x6418, 0x00)
                    .patch(0x6420, 0x00)
                    .patch(0x6421, 0x20),
                // Bitmap pointer add carries out of the low byte -> inc $75.
                Case::new("carry-inc-highbyte")
                    .with_a(0xFF)
                    .with_x(0x20)
                    .with_y(0x20)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x1F)
                    .patch(0x4347, 0x1F)
                    .patch(0x4348, 0x00)
                    .patch(0x4349, 0x01)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x6418, 0x80)
                    .patch(0x6420, 0x80)
                    .patch(0x6421, 0x20),
                // Pixel overlap: clear status, spawn shrapnel, add score.
                Case::new("flier0-hit")
                    .with_a(0xFF)
                    .with_x(0x20)
                    .with_y(0x20)
                    .patch(0x4345, 0x01)
                    .patch(0x4346, 0x1F)
                    .patch(0x4347, 0x1F)
                    .patch(0x4348, 0x00)
                    .patch(0x4349, 0x01)
                    .patch(0x434D, 0x00)
                    .patch(0x434E, 0x00)
                    .patch(0x434F, 0x00)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x6418, 0x00)
                    .patch(0x6420, 0x00)
                    .patch(0x6421, 0x20)
                    .patch(0x2005, 0xFF),
                // Hit on the second record via the 10-byte stride ($434F).
                Case::new("flier1-hit")
                    .with_a(0x0F)
                    .with_x(0x30)
                    .with_y(0x30)
                    .patch(0x4345, 0x00)
                    .patch(0x434F, 0x02)
                    .patch(0x4350, 0x2F)
                    .patch(0x4351, 0x2F)
                    .patch(0x4352, 0x00)
                    .patch(0x4353, 0x01)
                    .patch(0x4359, 0x00)
                    .patch(0x4363, 0x00)
                    .patch(0x6418, 0x00)
                    .patch(0x6420, 0x00)
                    .patch(0x6422, 0x20)
                    .patch(0x2005, 0x0F),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "main_loop",
            entry: 0x40B4,
            cases: vec![
                Case::new("delay-active").patch(0x42D9, 5),
                Case::new("mode-ctr-zero").patch(0x42D9, 0).patch(0x42DA, 0),
                Case::new("bomb-ctr-active")
                    .patch(0x42D9, 0)
                    .patch(0x42DA, 1)
                    .patch(0x42DB, 2),
                Case::new("arm-difficulty-5")
                    .patch(0x42D9, 0)
                    .patch(0x42DA, 1)
                    .patch(0x42DB, 0)
                    .patch(0x42E0, 5),
                Case::new("arm-difficulty-3")
                    .patch(0x42D9, 0)
                    .patch(0x42DA, 1)
                    .patch(0x42DB, 0)
                    .patch(0x42E0, 3),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "late_entry",
            entry: 0x40DD,
            cases: vec![
                Case::new("idle")
                    .patch(0x4263, 0)
                    .patch(0x42E2, 0)
                    .patch(0x42E8, 0)
                    .patch(0x42D7, 1)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x10)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .paddle(0, 0.5),
                Case::new("fanout-drop")
                    .patch(0x4263, 1)
                    .patch(0x42E2, 0)
                    .patch(0x42D6, 1)
                    .patch(0x42E8, 0)
                    .patch(0x42D7, 5)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x10)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .paddle(0, 0.5),
                Case::new("key-left")
                    .patch(0x4263, 0)
                    .patch(0x42E2, 0)
                    .patch(0x42E8, 0)
                    .patch(0x42D7, 5)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x10)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .key(0xC4)
                    .key_latched(true)
                    .paddle(0, 0.5),
                Case::new("key-right")
                    .patch(0x4263, 0)
                    .patch(0x42E2, 0)
                    .patch(0x42E8, 0)
                    .patch(0x42D7, 5)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x10)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .key(0xC6)
                    .key_latched(true)
                    .paddle(0, 0.5),
                Case::new("paddle-large-move")
                    .patch(0x4263, 0)
                    .patch(0x42E2, 0)
                    .patch(0x42E8, 0)
                    .patch(0x42D7, 5)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x00)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .paddle(0, 1.0),
                Case::new("gun-explode")
                    .patch(0x4263, 0)
                    .patch(0x42E2, 0)
                    .patch(0x42E8, 0xFF)
                    .patch(0x42D7, 5)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x10)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .paddle(0, 0.5),
                Case::new("gun-timer-expire")
                    .patch(0x4263, 0)
                    .patch(0x42E2, 0)
                    .patch(0x42E8, 1)
                    .patch(0x42D7, 5)
                    .patch(0x42E1, 0x10)
                    .patch(0x42EA, 0x10)
                    .patch(0x42DC, 0x10)
                    .patch(0x42DF, 0)
                    .patch(0x42DE, 0)
                    .paddle(0, 0.5),
                Case::random("random0"),
            ],
        },
        Routine {
            name: "print_string",
            entry: 0x7166,
            cases: vec![
                Case::new("empty").with_x(0).with_y(0).patch(0x0300, 0x00),
                Case::new("one-char")
                    .with_x(0)
                    .with_y(0)
                    .patch(0x0300, 0xC1)
                    .patch(0x0301, 0x00),
                Case::new("two-chars")
                    .with_x(0)
                    .with_y(0)
                    .patch(0x0300, 0xC1)
                    .patch(0x0301, 0xC2)
                    .patch(0x0302, 0x00),
                Case::new("col-offset")
                    .with_x(5)
                    .with_y(3)
                    .patch(0x0300, 0xC8)
                    .patch(0x0301, 0x00),
                Case::random("random0")
                    .with_x(0)
                    .with_y(0)
                    .patch(0x0300, 0xC1)
                    .patch(0x0301, 0x00),
            ],
        },
    ]
}

#[test]
fn semantic_routines_match_generated_stream() {
    let mut total = 0usize;
    for routine in routines() {
        for (i, case) in routine.cases.iter().enumerate() {
            let seed =
                0x5AB0_0000 ^ u64::from(routine.entry) ^ (i as u64).wrapping_mul(0x9E37_79B9);
            run_case(&routine, case, seed);
            total += 1;
        }
    }
    println!("routine differential: {total} cases passed");
}
