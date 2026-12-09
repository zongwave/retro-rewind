//! Apple II bus: 48K RAM plus the soft switches Sabotage touches.
//!
//! The model mirrors `sabotage_js/workshop/boards/sabotage/machine.js` and
//! apple2js: KBD $C000, KBDSTRB $C010, SPKR $C030, the video switches
//! $C050-$C057, buttons $C061-$C063, paddles $C064-$C067 and PTRIG $C070.
//!
//! Every CPU access goes through `read`/`write`/`read_const`, which is where
//! the cycle counter lives. The counter is therefore identical to the
//! reference core's `cpu.accesses` and drives the paddle timers.

/// One bus access per 6502 cycle.
pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, val: u8);

    /// A fetch whose value comes from the build-time image instead of RAM.
    /// Only used by generated/compiled code; the interpreter never calls it.
    fn read_const(&mut self, _addr: u16, val: u8) -> u8 {
        val
    }

    /// Called at every instruction boundary. Returns `(nmi, irq)` requests.
    fn instruction_end(&mut self) -> (bool, bool) {
        (false, false)
    }

    /// Called when a branch is taken (for the "branch swallows a fresh IRQ"
    /// quirk on machines that model it).
    fn taken_branch(&mut self) {}

    /// NMI hijack / IRQ release hook for the interrupt sequence.
    fn interrupt_vector_override(&mut self, _is_brk: bool) -> Option<u16> {
        None
    }
}

/// apple2js paddle timing: bit 7 stays set while `delta < paddle * 2756`.
pub const PADDLE_SCALE: f64 = 2756.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoState {
    pub text: bool,
    pub mixed: bool,
    pub hires: bool,
    pub page: u8,
}

impl Default for VideoState {
    fn default() -> Self {
        Self {
            text: true,
            mixed: false,
            hires: false,
            page: 1,
        }
    }
}

/// Apple II+ bus with 48K RAM and the soft switches used by Sabotage.
pub struct Apple2Bus {
    pub ram: Box<[u8; 0xc000]>,
    pub key: u8,
    pub key_latched: bool,
    pub trigger: u64,
    pub spkr: u64,
    /// Cycle-stamped speaker toggles, populated only when `capture_spkr` is on.
    pub spkr_toggles: Vec<u64>,
    pub capture_spkr: bool,
    pub paddle: [f64; 4],
    pub button: [bool; 3],
    pub video: VideoState,
    pub accesses: u64,
}

impl Default for Apple2Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl Apple2Bus {
    pub fn new() -> Self {
        Self {
            ram: Box::new([0u8; 0xc000]),
            key: 0,
            key_latched: false,
            trigger: 0,
            spkr: 0,
            spkr_toggles: Vec::new(),
            capture_spkr: false,
            paddle: [0.0; 4],
            button: [false, false, true],
            video: VideoState::default(),
            accesses: 0,
        }
    }

    /// Reset all machine state (not just the CPU registers).
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.key = 0;
        self.key_latched = false;
        self.trigger = 0;
        self.spkr = 0;
        self.spkr_toggles.clear();
        self.paddle = [0.0; 4];
        self.button = [false, false, true];
        self.video = VideoState::default();
        self.accesses = 0;
    }

    #[inline]
    pub fn click_spkr(&mut self) {
        self.spkr += 1;
        if self.capture_spkr {
            self.spkr_toggles.push(self.accesses);
        }
    }

    pub fn key_down(&mut self, ascii: u8) {
        self.key = (ascii | 0x80) & 0xff;
        self.key_latched = true;
    }

    pub fn key_up(&mut self) {
        self.key_latched = false;
    }

    pub fn set_paddle(&mut self, i: usize, v: f64) {
        if i < 4 {
            self.paddle[i] = v;
        }
    }

    pub fn button_down(&mut self, i: usize, state: bool) {
        if i < 3 {
            self.button[i] = state;
        }
    }

    /// Read a byte without counting a CPU cycle (machine-side inspection).
    #[inline]
    pub fn peek(&self, addr: u16) -> u8 {
        if addr < 0xc000 {
            self.ram[addr as usize]
        } else {
            0
        }
    }

    /// Write a byte without counting a CPU cycle (loader / high-score restore).
    #[inline]
    pub fn poke(&mut self, addr: u16, val: u8) {
        if addr < 0xc000 {
            self.ram[addr as usize] = val;
        }
    }

    #[inline]
    fn soft_read(&mut self, off: u8) -> u8 {
        match off {
            0x00 => self.key,
            0x10 => {
                self.key &= 0x7f;
                let mut r = self.key & 0x7f;
                if self.key_latched {
                    r |= 0x80;
                }
                r
            }
            0x30 => {
                self.click_spkr();
                0
            }
            0x50 => {
                self.video.text = false;
                0
            }
            0x51 => {
                self.video.text = true;
                0
            }
            0x52 => {
                self.video.mixed = false;
                0
            }
            0x53 => {
                self.video.mixed = true;
                0
            }
            0x54 => {
                self.video.page = 1;
                0
            }
            0x55 => {
                self.video.page = 2;
                0
            }
            0x56 => {
                self.video.hires = false;
                0
            }
            0x57 => {
                self.video.hires = true;
                0
            }
            0x61 => {
                if self.button[0] {
                    0x80
                } else {
                    0
                }
            }
            0x62 => {
                if self.button[1] {
                    0x80
                } else {
                    0
                }
            }
            0x63 => {
                if self.button[2] {
                    0x80
                } else {
                    0
                }
            }
            0x64 | 0x65 | 0x66 | 0x67 => {
                let d = self.accesses.wrapping_sub(self.trigger);
                let idx = (off - 0x64) as usize;
                if (d as f64) < self.paddle[idx] * PADDLE_SCALE {
                    0x80
                } else {
                    0
                }
            }
            0x70 => {
                self.trigger = self.accesses;
                0
            }
            _ => 0,
        }
    }

    #[inline]
    fn soft_write(&mut self, off: u8) {
        match off {
            0x10 => self.key &= 0x7f,
            0x30 => self.click_spkr(),
            0x50 => self.video.text = false,
            0x51 => self.video.text = true,
            0x52 => self.video.mixed = false,
            0x53 => self.video.mixed = true,
            0x54 => self.video.page = 1,
            0x55 => self.video.page = 2,
            0x56 => self.video.hires = false,
            0x57 => self.video.hires = true,
            0x70 => self.trigger = self.accesses,
            _ => {}
        }
    }
}

impl Bus for Apple2Bus {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        self.accesses += 1;
        if addr < 0xc000 {
            return self.ram[addr as usize];
        }
        if addr >= 0xc100 {
            return 0;
        }
        let off = (addr & 0xff) as u8;
        if off >= 0x80 {
            return 0; // slot ROM: unused
        }
        self.soft_read(off)
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        self.accesses += 1;
        if addr < 0xc000 {
            self.ram[addr as usize] = val;
            return;
        }
        if addr >= 0xc100 {
            return;
        }
        let off = (addr & 0xff) as u8;
        if off >= 0x80 {
            return;
        }
        self.soft_write(off);
    }

    #[inline]
    fn read_const(&mut self, _addr: u16, val: u8) -> u8 {
        self.accesses += 1;
        val
    }
}
