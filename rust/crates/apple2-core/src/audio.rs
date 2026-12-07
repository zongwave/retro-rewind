//! 1-bit Apple II speaker to PCM synthesis.
//!
//! `$C030` toggles a latch; the reference front end records the CPU cycle of
//! every toggle and turns the cycle-stamped stream into square-wave samples.
//! This module is front-end agnostic: native and WASM both call
//! `synthesize` with the same `(start_cycle, end_cycle)` window.

/// Speaker amplitude used by the JavaScript front end.
pub const AMPLITUDE: f32 = 0.18;

/// Fill `out` with square-wave samples for the cycle window
/// `[start_cycle, end_cycle)`. `toggles` must be sorted ascending and only
/// contain toggles inside the window. `state` carries the latch across calls.
pub fn synthesize(
    toggles: &[u64],
    start_cycle: u64,
    end_cycle: u64,
    state: &mut bool,
    out: &mut [f32],
) {
    let n = out.len();
    if n == 0 {
        return;
    }
    let span = end_cycle.saturating_sub(start_cycle) as f64;
    let mut ti = 0usize;
    for (i, sample) in out.iter_mut().enumerate() {
        let cyc = start_cycle as f64 + ((i as f64 + 0.5) / n as f64) * span;
        while ti < toggles.len() && (toggles[ti] as f64) <= cyc {
            *state = !*state;
            ti += 1;
        }
        *sample = if *state { AMPLITUDE } else { -AMPLITUDE };
    }
}

/// Number of samples for a cycle window at `sample_rate`.
pub fn sample_count(start_cycle: u64, end_cycle: u64, cpu_hz: f64, sample_rate: u32) -> usize {
    let dur = end_cycle.saturating_sub(start_cycle) as f64 / cpu_hz;
    ((dur * sample_rate as f64).round() as usize).max(1)
}
