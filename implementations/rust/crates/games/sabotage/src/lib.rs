//! Sabotage (Apple II, 1981) game adapter.
//!
//! Everything Sabotage-specific lives here: the 14,080-byte merged ROM
//! layout, entry points, frame boundary, BCD score addresses and the input
//! mapping. The emulator itself is `apple2-machine` and knows none of this.

use apple2_machine::machine::Apple2;

/// The user-supplied merged image is 14,080 bytes ($3700).
pub const ROM_LEN: usize = 0x3700;

/// file[0x000..0x300] -> $1D00 (boot stub), file[0x300..] -> $2000 (program).
pub const ROM_LAYOUT: [(usize, u16, usize); 2] = [(0x000, 0x1d00, 0x300), (0x300, 0x2000, 0x3400)];

pub const ENTRY: u16 = 0x1d00;
pub const ENTRY_SP: u8 = 0xfd;

/// Main-loop boundary used by the differential harness.
pub const MAIN: u16 = 0x40b4;
/// Game-over / "press any key" loop.
pub const KEYLOOP: u16 = 0x4044;
/// Warm start: prints the title and compares/updates the high score.
pub const WARM_INIT: u16 = 0x400e;

/// 4-digit BCD high score (lo, hi).
pub const HIGH_LO: u16 = 0x42e6;
pub const HIGH_HI: u16 = 0x42e7;
/// Current score (lo, hi), also BCD.
pub const CUR_LO: u16 = 0x42eb;
pub const CUR_HI: u16 = 0x42ec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomError {
    WrongLength(usize),
}

impl std::fmt::Display for RomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RomError::WrongLength(n) => {
                write!(f, "expected a {}-byte Sabotage image, got {}", ROM_LEN, n)
            }
        }
    }
}

impl std::error::Error for RomError {}

/// A running Sabotage machine.
pub struct Sabotage {
    pub machine: Apple2,
}

impl Sabotage {
    /// Load the user's 14,080-byte merged ROM image.
    pub fn from_rom(rom: &[u8]) -> Result<Self, RomError> {
        if rom.len() != ROM_LEN {
            return Err(RomError::WrongLength(rom.len()));
        }
        let mut machine = Apple2::new();
        let segs = apple2_machine::rom::segments(rom, &ROM_LAYOUT);
        let refs: Vec<(u16, &[u8])> = segs.iter().map(|(a, b)| (*a, *b)).collect();
        machine.load_segments(&refs, ENTRY, ENTRY_SP);
        Ok(Self { machine })
    }

    /// Load a sparse post-boot image (tests / ROM-free demos).
    pub fn from_sparse(
        pairs: &[(u16, u8)],
        entry: u16,
        sp: u8,
        a: u8,
        x: u8,
        y: u8,
        status: u8,
        cycles: u64,
    ) -> Self {
        let mut machine = Apple2::new();
        machine.load_sparse(pairs, entry, sp, a, x, y, status, cycles);
        Self { machine }
    }

    #[inline]
    pub fn step(&mut self) {
        self.machine.step();
    }

    /// Run one game-loop iteration, stopping on `MAIN` or `KEYLOOP`.
    ///
    /// At least one instruction is executed, matching the JS reference
    /// `runFrame()`: the boundary PC is where the loop starts, so returning
    /// immediately when called on a boundary would never consume a pending
    /// key at `KEYLOOP`.
    pub fn run_frame(&mut self, max_steps: u64) -> u16 {
        let mut n = 0u64;
        loop {
            if n >= max_steps {
                return self.machine.cpu.pc;
            }
            self.machine.step();
            n += 1;
            let pc = self.machine.cpu.pc;
            if pc == MAIN || pc == KEYLOOP {
                return pc;
            }
        }
    }

    /// Run the original boot/cold-init path to the first frame boundary.
    /// If `restore_high_score` is set, seed it just before `WARM_INIT`.
    pub fn boot_to_title(&mut self, restore_high_score: Option<u32>) -> u16 {
        let _ = self
            .machine
            .run_until(|pc| pc == WARM_INIT || pc == MAIN || pc == KEYLOOP, 400_000);
        if self.machine.cpu.pc == WARM_INIT {
            if let Some(v) = restore_high_score {
                self.set_high_score(v);
            }
        }
        self.run_frame(400_000)
    }

    pub fn high_score(&self) -> u32 {
        read_bcd(self.machine.peek(HIGH_HI)) * 100 + read_bcd(self.machine.peek(HIGH_LO))
    }

    pub fn set_high_score(&mut self, value: u32) {
        let (lo, hi) = write_bcd(value);
        self.machine.poke(HIGH_LO, lo);
        self.machine.poke(HIGH_HI, hi);
    }

    pub fn current_score(&self) -> u32 {
        read_bcd(self.machine.peek(CUR_HI)) * 100 + read_bcd(self.machine.peek(CUR_LO))
    }

    /// Keyboard/paddle input helpers.
    pub fn key_down(&mut self, ascii: u8) {
        self.machine.bus.key_down(ascii);
    }

    pub fn key_up(&mut self) {
        self.machine.bus.key_up();
    }

    pub fn set_paddle(&mut self, i: usize, v: f64) {
        self.machine.bus.set_paddle(i, v);
    }

    pub fn set_fire(&mut self, pressed: bool) {
        self.machine.bus.button_down(0, pressed);
    }

    pub fn render(&mut self) -> &[u8] {
        self.machine.render()
    }
}

/// Decode one BCD byte (0x42 -> 42).
#[inline]
pub fn read_bcd(byte: u8) -> u32 {
    ((byte >> 4) & 0x0f) as u32 * 10 + (byte & 0x0f) as u32
}

/// Encode a 0..=9999 value as a 4-digit BCD pair `(lo, hi)`.
pub fn write_bcd(value: u32) -> (u8, u8) {
    let n = value.min(9999);
    let lo = (((n / 10) % 10) << 4) as u8 | (n % 10) as u8;
    let hi = (((n / 1000) % 10) << 4) as u8 | ((n / 100) % 10) as u8;
    (lo, hi)
}
