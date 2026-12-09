//! `mos6502-core` — the NMOS 6502 CPU, cut free from any particular machine.
//!
//! The 6502 belongs to no game and no platform: it is a CPU *component* that
//! machine crates (Apple II, NES) compose with their own buses. This crate is
//! the single Rust home of that component.
//!
//! The bus choreography is a direct port of the JavaScript reference core in
//! `implementations/js/machines/shared/core/cpu/mos6502.js` (itself validated
//! against jsnes and the Klaus Dormann 6502 test suite), so the JS and Rust
//! competitors keep instruction-level parity by construction.

pub mod cpu;
pub mod opcodes;

pub use cpu::{Cpu, Mne, Mode};

/// The minimal memory + timing surface the CPU needs from a machine.
/// Deliberately part of this crate so the CPU never depends back on a machine.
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
