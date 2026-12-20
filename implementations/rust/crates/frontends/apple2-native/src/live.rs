//! ★【P287a】The live speaker pipeline: cycle-stamped `$C030` toggles in, PCM
//! chunks out, on a clock both sides of the window agree on.
//!
//! [`apple2_machine::audio::synthesize`] already turns a sorted toggle stream
//! into square-wave samples — but it wants the whole window at once, and a
//! windowed game produces its toggles a frame at a time while the audio
//! callback consumes a buffer at a time. This module is the seam between the
//! two: [`LiveSound`] walks the engine's toggle stream with a cursor, cuts
//! each pump's window at the last sample centre the window can apply, and
//! pushes the samples into a [`SoundRing`] the callback drains.
//!
//! The cut is the load-bearing part. A pump covering `[start, end)` renders
//! `n` samples whose centres are `start + ((i + 0.5) / n) * span`; the highest
//! centre is `end - 0.5 * span / n`. A toggle at or below that centre is
//! applied by this window — and only by this window; a toggle above it stays
//! in the stream for the next one. So every toggle is applied **exactly
//! once**, never lost and never double-flipped, no matter how the pump
//! windows fall. The golden test below pins the whole pipeline against a
//! single whole-window `synthesize` call.
//!
//! The ring is lock-based on purpose: the audio callback holds it for a
//! copy and nothing else. When the producer outruns the consumer the ring
//! drops **oldest** samples — bounded latency, and the sound stays locked to
//! the machine clock instead of trailing it.

use apple2_machine::audio;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The ring half of the pipeline, shared between the frame loop (producer)
/// and the audio callback (consumer).
pub type SharedRing = Arc<Mutex<SoundRing>>;

/// A fixed-capacity PCM ring: fixed because a sound pipeline that grows
/// without bound is a latency leak, and the drop policy is the producer's
/// problem to see (see [`SoundRing::push`]).
#[derive(Debug)]
pub struct SoundRing {
    samples: VecDeque<f32>,
    capacity: usize,
    drops: u64,
}

impl SoundRing {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: VecDeque::with_capacity(capacity.max(1)),
            capacity: capacity.max(1),
            drops: 0,
        }
    }

    /// Append `chunk`; when the ring is full the **oldest** samples make room
    /// (bounded latency, sound stays with the machine clock). A chunk longer
    /// than the whole ring keeps only its tail. Returns how many samples the
    /// drop cost — the honest stutter count.
    pub fn push(&mut self, chunk: &[f32]) -> usize {
        let mut dropped = 0usize;
        let mut keep = chunk;
        if chunk.len() > self.capacity {
            dropped += chunk.len() - self.capacity;
            keep = &chunk[chunk.len() - self.capacity..];
        }
        while self.samples.len() + keep.len() > self.capacity {
            self.samples.pop_front();
            dropped += 1;
        }
        for sample in keep {
            self.samples.push_back(*sample);
        }
        self.drops += dropped as u64;
        dropped
    }

    /// Copy up to `out.len()` samples out, zero-filling an underrun — a
    /// stutter, not a stall: the callback always gets a full buffer.
    pub fn pull(&mut self, out: &mut [f32]) {
        for slot in out.iter_mut() {
            *slot = self.samples.pop_front().unwrap_or(0.0);
        }
    }

    /// Like [`SoundRing::pull`], but `out` holds interleaved frames of
    /// `channels` samples each: one ring sample per frame, replicated across
    /// the frame's channels (the ring is mono; the device may not be).
    pub fn pull_frames(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let sample = self.samples.pop_front().unwrap_or(0.0);
            for slot in frame {
                *slot = sample;
            }
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Samples dropped oldest-first so far — the pipeline's honest stutter
    /// count, for a report or a test.
    #[must_use]
    pub fn drops(&self) -> u64 {
        self.drops
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }
}

/// One second of sound at 48 kHz — the default ring for [`shared_ring`].
pub const DEFAULT_RING_SAMPLES: usize = 48_000;

/// A fresh shared ring with [`DEFAULT_RING_SAMPLES`] capacity.
pub fn shared_ring(capacity: usize) -> SharedRing {
    Arc::new(Mutex::new(SoundRing::new(capacity)))
}

/// The producer half: walks an engine's toggle stream and pushes PCM into a
/// [`SharedRing`], one pump per window the caller names.
pub struct LiveSound {
    ring: SharedRing,
    /// Index of the next toggle that may be applied this or a later window.
    cursor: usize,
    /// The pipeline's anchor: the cycle it was constructed or last reset at.
    /// Toggles stamped **before** it predate the stream (capture armed
    /// mid-stream) and are walked past; toggles at or after it are always
    /// candidates — a toggle deferred by one window's cut is still ≥ the
    /// anchor, so the anchor, not the moving window start, is the stale line.
    anchor: u64,
    /// The window start: the previous pump's `now_cycle` (or a reset).
    last_cycle: u64,
    /// The speaker latch, carried across windows — the same `bool`
    /// `synthesize` carries across calls.
    latch: bool,
    cpu_hz: f64,
    sample_rate: u32,
    scratch: Vec<f32>,
}

impl LiveSound {
    #[must_use]
    pub fn new(ring: SharedRing, cpu_hz: f64, sample_rate: u32) -> Self {
        Self {
            ring,
            cursor: 0,
            anchor: 0,
            last_cycle: 0,
            latch: false,
            cpu_hz,
            sample_rate,
            scratch: Vec::new(),
        }
    }

    /// Re-anchor the pipeline at `now_cycle` (a new life, a new game): the
    /// cursor, latch and ring all start clean, and toggles stamped before
    /// `now_cycle` become stale — skipped by [`LiveSound::pump`], never
    /// replayed.
    pub fn reset(&mut self, now_cycle: u64) {
        self.cursor = 0;
        self.anchor = now_cycle;
        self.last_cycle = now_cycle;
        self.latch = false;
        if let Ok(mut ring) = self.ring.lock() {
            ring.clear();
        }
    }

    /// Render `[last_cycle, now_cycle)` and push the samples. Returns the
    /// number of samples produced; a non-advancing window produces none.
    ///
    /// `toggles` must be the engine's cycle-stamped stream in ascending
    /// order — the bus contract. The sample count is [`audio::sample_count`]'s
    /// — the same ruler `--wav` and the web front end cut by, floor included
    /// (a window shorter than one sample period still yields that one
    /// sample). A toggle at or below the window's highest sample centre is
    /// applied exactly once, here or in a later window.
    pub fn pump(&mut self, toggles: &[u64], now_cycle: u64) -> usize {
        if now_cycle <= self.last_cycle {
            return 0;
        }
        let count = audio::sample_count(self.last_cycle, now_cycle, self.cpu_hz, self.sample_rate);
        let span = (now_cycle - self.last_cycle) as f64;
        // The window's highest sample centre, in cycles — the same expression
        // `synthesize` evaluates at its last sample, so the cut below and the
        // apply inside agree to the bit.
        let max_center = self.last_cycle as f64 + ((count as f64 - 0.5) / count as f64) * span;
        // Stale toggles (stamped before the pipeline's anchor — capture armed
        // mid-stream) are walked past, never replayed: the slice below starts
        // after them. The anchor, not the moving window start, is the stale
        // line: a toggle the previous window's cut deferred lives in
        // (max_center, last_cycle] and must stay a candidate.
        let mut cursor = self.cursor;
        while cursor < toggles.len() && (toggles[cursor] as f64) < self.anchor as f64 {
            cursor += 1;
        }
        let base = cursor;
        while cursor < toggles.len() && (toggles[cursor] as f64) <= max_center {
            cursor += 1;
        }
        self.scratch.resize(count, 0.0);
        let window = &mut self.scratch[..count];
        audio::synthesize(
            &toggles[base..cursor],
            self.last_cycle,
            now_cycle,
            &mut self.latch,
            window,
        );
        let produced = count;
        if let Ok(mut ring) = self.ring.lock() {
            ring.push(window);
        }
        self.cursor = cursor;
        self.last_cycle = now_cycle;
        produced
    }

    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    #[must_use]
    pub fn last_cycle(&self) -> u64 {
        self.last_cycle
    }

    #[must_use]
    pub fn latch(&self) -> bool {
        self.latch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apple2_machine::audio::AMPLITUDE;

    const CPU_HZ: f64 = 1_023_000.0;
    const SAMPLE_RATE: u32 = 48_000;

    fn ring_of(live: &LiveSound) -> std::sync::MutexGuard<'_, SoundRing> {
        live.ring
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn ring_push_pull_is_fifo() {
        let mut ring = SoundRing::new(4);
        assert_eq!(ring.push(&[1.0, 2.0, 3.0]), 0);
        let mut out = [0.0f32; 3];
        ring.pull(&mut out);
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert!(ring.is_empty());
        ring.pull(&mut out);
        assert_eq!(out, [0.0; 3], "an underrun zero-fills, it does not stall");
    }

    #[test]
    fn ring_drops_oldest_when_full() {
        let mut ring = SoundRing::new(4);
        assert_eq!(ring.push(&[1.0, 2.0, 3.0, 4.0]), 0);
        assert_eq!(
            ring.push(&[5.0]),
            1,
            "the incoming sample costs the oldest one"
        );
        let mut out = [0.0f32; 4];
        ring.pull(&mut out);
        assert_eq!(out, [2.0, 3.0, 4.0, 5.0]);
        assert_eq!(ring.drops(), 1);
    }

    #[test]
    fn ring_pull_frames_replicates_mono_across_channels() {
        let mut ring = SoundRing::new(4);
        assert_eq!(ring.push(&[0.25, -0.25]), 0);
        let mut out = [0.0f32; 4];
        ring.pull_frames(&mut out, 2);
        assert_eq!(out, [0.25, 0.25, -0.25, -0.25]);
        ring.pull_frames(&mut out, 2);
        assert_eq!(out, [0.0, 0.0, 0.0, 0.0], "underrun zero-fills frames too");
    }

    #[test]
    fn ring_keeps_order_under_a_real_producer_thread() {
        let ring = shared_ring(8_192);
        let producer = {
            let ring = Arc::clone(&ring);
            std::thread::spawn(move || {
                for chunk in 0..20u32 {
                    let samples: Vec<f32> = (0..256).map(|i| (chunk * 256 + i) as f32).collect();
                    ring.lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .push(&samples);
                }
            })
        };
        let mut got: Vec<f32> = Vec::with_capacity(5_120);
        let mut buf = [0.0f32; 128];
        while (got.len() as u32) < 5_120 {
            let n = {
                let mut ring = ring.lock().unwrap_or_else(|p| p.into_inner());
                let take = buf.len().min(ring.len());
                ring.pull(&mut buf[..take]);
                take
            };
            got.extend_from_slice(&buf[..n]);
        }
        producer.join().expect("producer thread");
        assert_eq!(got.len(), 5_120);
        for (i, sample) in got.iter().enumerate() {
            assert_eq!(*sample, i as f32, "FIFO order survives the thread seam");
        }
    }

    #[test]
    fn pump_uses_the_same_ruler_as_the_wav_path() {
        let ring = shared_ring(1_024);
        let mut live = LiveSound::new(ring, CPU_HZ, SAMPLE_RATE);
        live.reset(1_000);
        for (last, now) in [(1_000, 48_700u64), (48_700, 97_400), (97_400, 97_421)] {
            let produced = live.pump(&[], now);
            assert_eq!(
                produced,
                audio::sample_count(last, now, CPU_HZ, SAMPLE_RATE),
                "the live path and --wav must cut samples by one ruler"
            );
        }
    }

    #[test]
    fn subsample_window_gets_the_ruler_floor_sample() {
        let ring = shared_ring(1_024);
        let mut live = LiveSound::new(ring, CPU_HZ, SAMPLE_RATE);
        live.reset(0);
        assert_eq!(
            live.pump(&[], 5),
            1,
            "five cycles is a fifth of a sample, but the ruler floors at one"
        );
        assert_eq!(
            live.last_cycle(),
            5,
            "the window still closes on its named end"
        );
        assert_eq!(
            live.pump(&[], 30),
            1,
            "thirty cycles is one and a bit samples"
        );
        assert_eq!(live.last_cycle(), 30);
    }

    #[test]
    fn toggle_exactly_on_window_end_applies_once_in_a_later_window() {
        let ring = shared_ring(1_024);
        let mut live = LiveSound::new(ring, CPU_HZ, SAMPLE_RATE);
        live.reset(0);
        let toggles = [100u64];
        live.pump(&toggles, 100);
        assert_eq!(live.cursor(), 0, "the window ends before its last centre");
        assert!(!live.latch(), "a toggle at the boundary is not applied yet");
        live.pump(&toggles, 200);
        assert_eq!(live.cursor(), 1);
        assert!(live.latch(), "the next window applies it — exactly once");
        live.pump(&toggles, 300);
        assert!(
            live.latch(),
            "and the window after that does not flip it again"
        );
        assert_eq!(live.cursor(), 1);
    }

    #[test]
    fn stale_toggles_before_the_anchor_are_skipped_not_replayed() {
        let ring = shared_ring(1_024);
        let mut live = LiveSound::new(ring, CPU_HZ, SAMPLE_RATE);
        live.reset(100);
        // Three stale toggles plus one candidate. If the stale ones leaked
        // into the slice the fold would be four flips — even, latch low; the
        // correct slice holds the candidate alone — odd, latch high. Parity
        // is the observable.
        let toggles = [10u64, 20, 30, 150];
        live.pump(&toggles, 200);
        assert_eq!(
            live.cursor(),
            4,
            "stale toggles are walked past, candidate applied"
        );
        assert!(live.latch(), "only the candidate flipped the latch");
        // A deferred toggle is not stale: it sits above the anchor even
        // though the previous window's cut left it behind.
        let mut second = LiveSound::new(shared_ring(1_024), CPU_HZ, SAMPLE_RATE);
        second.reset(0);
        second.pump(&[100], 100);
        assert!(!second.latch(), "the first window's cut deferred it");
        second.pump(&[100], 200);
        assert!(
            second.latch(),
            "the next window applied it — the anchor let it through"
        );
    }

    #[test]
    fn reset_clears_the_ring_and_the_latch() {
        let ring = shared_ring(1_024);
        let mut live = LiveSound::new(Arc::clone(&ring), CPU_HZ, SAMPLE_RATE);
        live.reset(0);
        live.pump(&[10], 100_000);
        assert!(!ring_of(&live).is_empty(), "the first life pushed sound");
        live.reset(100_000);
        assert!(
            ring_of(&live).is_empty(),
            "a new life starts with a clean ring"
        );
        assert!(!live.latch());
        assert_eq!(live.cursor(), 0);
    }

    /// The golden: chunked pumps must reproduce a single whole-window
    /// `synthesize` **bit for bit**.
    ///
    /// The grids tile exactly when every window is a whole number of sample
    /// periods. `cpu_hz / sample_rate = 341/16` cycles per sample, so a window
    /// of `341 * 140 = 47_740` cycles is exactly `16 * 140 = 2_240` samples —
    /// no rounding drift between windows and no rounding drift against the
    /// single-shot call. Toggles sit two cycles past sample centres (both
    /// grids agree on centres to the ulp at this magnitude, and two cycles is
    /// an ocean against that), so no centre ever lands on a toggle and the
    /// state folds are identical sample by sample.
    #[test]
    fn chunked_pumps_reproduce_the_single_shot_waveform_bit_for_bit() {
        let window = 47_740u64;
        let samples_per_window = 2_240usize;
        let periods = 341.0f64 / 16.0;
        assert_eq!(
            audio::sample_count(0, window, CPU_HZ, SAMPLE_RATE),
            samples_per_window,
            "the window must be a whole number of sample periods"
        );
        let total = window * 6;
        let single_len = audio::sample_count(0, total, CPU_HZ, SAMPLE_RATE);
        assert_eq!(single_len, samples_per_window * 6);

        // Toggle cycles: two past the centre of chosen samples, far from any
        // window boundary's cut.
        let toggle_samples = [37usize, 2_239, 2_241, 4_478, 6_719, 11_200, 13_439];
        let toggles: Vec<u64> = toggle_samples
            .iter()
            .map(|&i| ((i as f64 + 0.5) * periods) as u64 + 2)
            .collect();

        let single = {
            let mut buf = vec![0.0f32; single_len];
            let mut latch = false;
            audio::synthesize(&toggles, 0, total, &mut latch, &mut buf);
            (buf, latch)
        };

        let ring = shared_ring(single_len + 16);
        let mut live = LiveSound::new(Arc::clone(&ring), CPU_HZ, SAMPLE_RATE);
        live.reset(0);
        let mut chunked: Vec<f32> = Vec::with_capacity(single_len);
        for w in 0..6u64 {
            let now = window * (w + 1);
            let produced = live.pump(&toggles, now);
            assert_eq!(produced, samples_per_window);
            let mut drain = vec![0.0f32; produced];
            ring_of(&live).pull(&mut drain);
            chunked.extend_from_slice(&drain);
        }
        assert_eq!(chunked.len(), single.0.len());
        for (i, (a, b)) in chunked.iter().zip(single.0.iter()).enumerate() {
            assert_eq!(a, b, "sample {i} diverges — the cut or the ruler moved");
        }
        assert_eq!(
            live.latch(),
            single.1,
            "the latch is the fold of the same toggles"
        );
        // The toggle two past the very last centre belongs to a window the
        // stream never reached — the single-shot call leaves it unapplied
        // too, and both folds agree on that.
        assert_eq!(
            live.cursor(),
            toggles.len() - 1,
            "every reachable toggle applied exactly once"
        );
        assert_eq!(ring_of(&live).drops(), 0);
    }

    #[test]
    fn an_empty_stream_holds_the_latch_low() {
        let ring = shared_ring(4_096);
        let mut live = LiveSound::new(ring, CPU_HZ, SAMPLE_RATE);
        live.reset(0);
        live.pump(&[], 47_740);
        assert!(!live.latch());
        let mut drain = vec![0.0f32; 2_240];
        ring_of(&live).pull(&mut drain);
        assert!(
            drain.iter().all(|s| *s == -AMPLITUDE),
            "no toggles means the latch never left its resting side"
        );
    }
}
