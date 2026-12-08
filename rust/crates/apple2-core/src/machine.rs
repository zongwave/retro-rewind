//! Apple II machine composed of a 6502 core and the Apple II bus.
//!
//! The machine is deliberately game-agnostic. A game crate supplies its own
//! ROM layout (segments + entry point) and any game-specific state (score
//! addresses, entry-point constants, demo tapes).

use crate::bus::{Apple2Bus, VideoState};
use crate::cpu::Cpu;
use crate::video;

/// A frame-boundary snapshot matching the JavaScript differential harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    /// Status with the non-semantic B shadow bit masked off.
    pub s: u8,
    pub cycles: u64,
    pub hires: u32,
    pub text: u32,
    pub ram: u32,
    pub spkr: u64,
    pub video: VideoState,
}

/// FNV-1a, identical to the reference harness.
pub fn fnv1a(bytes: &[u8], seed: u32) -> u32 {
    let mut h = seed;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

pub const FNV_SEED: u32 = 0x811c_9dc5;

pub struct Apple2 {
    pub cpu: Cpu,
    pub bus: Apple2Bus,
    pub fb: Vec<u8>,
}

impl Default for Apple2 {
    fn default() -> Self {
        Self::new()
    }
}

impl Apple2 {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Apple2Bus::new(),
            fb: vec![0u8; video::W * video::H * 4],
        }
    }

    /// Load a set of `(address, bytes)` segments and reset the CPU.
    ///
    /// This is the generic entry point used by game crates; it does not know
    /// anything about a particular ROM's file layout.
    pub fn load_segments(&mut self, segments: &[(u16, &[u8])], entry: u16, sp: u8) {
        self.bus.reset();
        for (addr, bytes) in segments {
            let start = *addr as usize;
            let end = start + bytes.len();
            assert!(
                end <= 0xc000,
                "segment ${:04X}..${:04X} exceeds RAM",
                start,
                end
            );
            self.bus.ram[start..end].copy_from_slice(bytes);
        }
        self.cpu = Cpu::new();
        self.cpu.pc = entry;
        self.cpu.sp = sp;
        self.cpu.a = 0;
        self.cpu.x = 0;
        self.cpu.y = 0;
        self.cpu.c = false;
        self.cpu.z = true;
        self.cpu.i = true;
        self.cpu.d = false;
        self.cpu.v = false;
        self.cpu.n = false;
        self.cpu.b = true;
        self.cpu.crashed = false;
    }

    /// Load a sparse post-boot image: `(address, value)` pairs plus CPU state.
    /// Used by tests and by ROM-free demos.
    pub fn load_sparse(
        &mut self,
        pairs: &[(u16, u8)],
        entry: u16,
        sp: u8,
        a: u8,
        x: u8,
        y: u8,
        status: u8,
        cycles: u64,
    ) {
        self.bus.reset();
        for &(addr, val) in pairs {
            if addr < 0xc000 {
                self.bus.ram[addr as usize] = val;
            }
        }
        self.cpu = Cpu::new();
        self.cpu.pc = entry;
        self.cpu.sp = sp;
        self.cpu.a = a;
        self.cpu.x = x;
        self.cpu.y = y;
        self.cpu.set_status(status);
        self.bus.accesses = cycles;
        self.cpu.crashed = false;
    }

    #[inline]
    pub fn step(&mut self) {
        self.cpu.step(&mut self.bus);
    }

    /// Step until `pc == target`; returns the number of instructions run.
    pub fn run_to(&mut self, target: u16, max_steps: u64) -> Result<u64, u64> {
        let mut n = 0u64;
        while n < max_steps {
            if self.cpu.pc == target {
                return Ok(n);
            }
            self.step();
            n += 1;
        }
        Err(n)
    }

    /// Step until `pred(pc)` is true; returns the number of instructions run.
    pub fn run_until<F: Fn(u16) -> bool>(&mut self, pred: F, max_steps: u64) -> Result<u64, u64> {
        let mut n = 0u64;
        while n < max_steps {
            if pred(self.cpu.pc) {
                return Ok(n);
            }
            self.step();
            n += 1;
        }
        Err(n)
    }

    pub fn hash(&self, lo: usize, hi: usize) -> u32 {
        fnv1a(&self.bus.ram[lo..hi], FNV_SEED)
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            pc: self.cpu.pc,
            a: self.cpu.a,
            x: self.cpu.x,
            y: self.cpu.y,
            sp: self.cpu.sp,
            s: self.cpu.status() & !0x10,
            cycles: self.bus.accesses,
            hires: self.hash(0x2000, 0x4000),
            text: self.hash(0x0400, 0x0800),
            ram: self.hash(0x0000, 0xc000),
            spkr: self.bus.spkr,
            video: self.bus.video,
        }
    }

    /// Render the current video state into `self.fb` and return it.
    pub fn render(&mut self) -> &[u8] {
        video::render(&self.bus.ram[..], self.bus.video, &mut self.fb);
        &self.fb
    }

    pub fn framebuffer(&self) -> &[u8] {
        &self.fb
    }

    pub fn ram(&self) -> &[u8] {
        &self.bus.ram[..]
    }

    pub fn ram_mut(&mut self) -> &mut [u8] {
        &mut self.bus.ram[..]
    }

    pub fn peek(&self, addr: u16) -> u8 {
        self.bus.peek(addr)
    }

    pub fn poke(&mut self, addr: u16, val: u8) {
        self.bus.poke(addr, val);
    }
}
