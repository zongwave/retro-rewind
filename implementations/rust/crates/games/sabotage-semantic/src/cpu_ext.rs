//! Bus helpers for the generated instruction stream.
//!
//! These mirror the JavaScript compiled CPU's methods one-for-one. The cycle
//! counter lives in the bus (`Bus::read` / `Bus::read_const` / `Bus::write`),
//! so every helper here performs the same number of bus accesses as the JS
//! reference.

use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;

/// Fetch a build-time literal operand: one bus cycle, PC advances.
#[inline]
pub fn fetch_const<B: Bus>(c: &mut Cpu, bus: &mut B, v: u8) -> u8 {
    let _ = bus.read_const(c.pc, v);
    c.pc = c.pc.wrapping_add(1);
    v
}

/// A dummy fetch whose value comes from the build-time image.
#[inline]
pub fn read_const<B: Bus>(bus: &mut B, addr: u16, v: u8) -> u8 {
    bus.read_const(addr, v)
}

#[inline]
pub fn nz(c: &mut Cpu, v: u8) {
    c.nz(v);
}

/// Instruction boundary. The Sabotage machine has no NMI/IRQ sources, so the
/// JS `cpu.onEnd` hook is always null; this is intentionally a no-op.
#[inline]
pub fn edge(_c: &mut Cpu) {}
