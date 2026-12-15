//! Rule **R-MOVE-1** against `dd2-kernel-grid/v1`: the *whole* input domain,
//! executed by the plain 6502 interpreter and re-diffed here.
//!
//! Why this file exists next to `model_vs_trace.rs`: the tape test compares the
//! model against 1,822 write-backs that a played tape happened to produce.
//! That is a sample. Here every one of the 65,536 input pairs is machine
//! executed from an injected state, so the numeric law is total, and the arms,
//! the `$1A`/`$1B` fold and the 24-bit write-back arithmetic get pinned by the
//! machine rather than by a reading of the disassembly. The tape channel stays
//! authoritative for *when* the kernel runs and for the pairing of write-backs
//! to calls (neither is claimed here).
//!
//! Producer and contract: `workshop/tools/kernel_grid.js`,
//! `specs/gamediff/README.md` (dd2-kernel-grid/v1).

use double_dragon_ii::kernel_grid::{default_kernel_grid_path, read_kernel_grid, Arm, KernelGrid};
use double_dragon_ii::motion::{displacement, QUADRANT_X_SIGN, QUADRANT_Y_SIGN};
use double_dragon_ii::trace::{default_trace_v3_path, read_motion_trace, MotionEvent};
use double_dragon_ii::EntityTable;

/// Golden-shape guard: the file must carry the domain the contract declares,
/// otherwise every test below quietly compares less than it claims to.
#[test]
fn grid_declares_the_domain_it_claims() {
    let grid = read_kernel_grid(default_kernel_grid_path());
    assert_eq!(grid.rows.len(), 256, "one row per θ");
    assert_eq!(grid.head.contract, "dd2-kernel-grid/v1");
    assert_eq!(grid.head.routine, "$9e38", "the motion kernel");
    assert_eq!(grid.head.slot, 0, "swept on slot 0");
    assert_eq!(grid.head.starts.len(), 16, "16 rotating start coordinates");
    assert_eq!(
        grid.head.rom_md5.len(),
        32,
        "the golden names the ROM image it was executed from"
    );
    // Every arm and the early return must be witnessed, and the witness counts
    // are pinned: four quadrants × 64 angles × 255 distances, one early column.
    let mut counts = [0usize; 5];
    for row in &grid.rows {
        for a in row.arms {
            counts[match a {
                Arm::Early => 0,
                Arm::AddAdd => 1,
                Arm::AddSub => 2,
                Arm::SubSub => 3,
                Arm::SubAdd => 4,
            }] += 1;
        }
    }
    assert_eq!(
        counts,
        [256, 16_320, 16_320, 16_320, 16_320],
        "exit-site witnesses moved (early column or quadrant balance)"
    );
}

/// The headline claim: for all 65,536 input pairs the model's displacement
/// equals the machine's write-back delta.
#[test]
fn r_move1_matches_the_machine_over_every_input_pair() {
    let grid = read_kernel_grid(default_kernel_grid_path());
    let bad = grid.model_divergences();
    let points: usize = grid.rows.iter().map(|_| 256).sum();
    assert_eq!(points, KernelGrid::POINTS);
    assert!(
        bad.is_empty(),
        "R-MOVE-1 diverged from the machine in {} of {} input pairs; first: {}",
        bad.len(),
        points,
        bad.first().map(String::as_str).unwrap_or("")
    );
}

/// `d == 0` is the *only* input that produces no movement, and it is the only
/// input that takes the early return.
#[test]
fn distance_zero_is_the_only_no_op() {
    let grid = read_kernel_grid(default_kernel_grid_path());
    let mut wrong = Vec::new();
    for row in &grid.rows {
        for d in 0..=255u8 {
            let early = row.arms[d as usize] == Arm::Early;
            let still = grid.machine_delta(row.theta, d) == Default::default();
            if early != (d == 0) || (early && !still) || (!early && d == 0) {
                wrong.push(format!(
                    "θ={:02x} d={} early={early} still={still}",
                    row.theta, d
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} points break the d==0 rule",
        wrong.len()
    );
}

/// The four arms *are* the quadrant dispatch, and the model's two sign tables
/// are the arms' signs. Both halves are machine-witnessed here.
#[test]
fn arms_are_the_quadrant_dispatch_and_the_sign_tables_agree_with_them() {
    for q in 0..4 {
        assert_eq!(
            Arm::SIGNS[q],
            (QUADRANT_X_SIGN[q], QUADRANT_Y_SIGN[q]),
            "sign tables and Arm::SIGNS disagree at quadrant {q}"
        );
    }
    let grid = read_kernel_grid(default_kernel_grid_path());
    let mut wrong = Vec::new();
    for row in &grid.rows {
        for d in 1..=255u8 {
            let got = grid.arm(row.theta, d);
            let want = Arm::of_quadrant((row.theta >> 6) as usize);
            if got != want {
                wrong.push(format!(
                    "θ={:02x} d={} machine={:?} model={:?}",
                    row.theta, d, got, want
                ));
            }
            // …and the sign the arm carries is the sign of the written delta.
            let delta = grid.machine_delta(row.theta, d);
            let (sx, sy) = Arm::SIGNS[got.quadrant().unwrap()];
            let zero_free = |v: i32, s: i8| v == 0 || v.signum() == s as i32;
            if !zero_free(delta.x, sx) || !zero_free(delta.y, sy) {
                wrong.push(format!(
                    "θ={:02x} d={} arm {:?} signs vs {:?}",
                    row.theta, d, got, delta
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} points break the arm dispatch",
        wrong.len()
    );
}

/// The coefficient fold (`$1A`/`$1B`) is the model's table lookup with the
/// bit-6 rule — witnessed where the machine can still be asked.
///
/// The routine uses `$1A`/`$1B` themselves as the operands of its 8-round shift
/// multiply, so by the time it returns both are zero: sampling them at the exit
/// is not a witness of anything (the first version of this channel did exactly
/// that, and every one of the 256 angles "diverged"). The producer therefore
/// samples them at `$9E67`, the one point after the fold/swap block and before
/// the multiply, which every `d > 0` execution passes through exactly once and
/// the `d == 0` early return never reaches; the producer asserts that sampling
/// discipline, and the reader rejects a golden claiming another witness point.
#[test]
fn coefficients_are_the_fold_the_machine_computes() {
    let grid = read_kernel_grid(default_kernel_grid_path());
    let bad = grid.coefficient_divergences();
    assert!(
        bad.is_empty(),
        "$1A/$1B fold diverged in {} of 256 angles; first: {}",
        bad.len(),
        bad.first().map(String::as_str).unwrap_or("")
    );
}

/// The 24-bit carry-chain arithmetic is machine-checked too, including the
/// points that wrap: each point is executed from a start coordinate drawn from
/// a rotating table, so `start + displacement` must reproduce the raw value the
/// machine wrote — mod 2^24, no wider.
#[test]
fn write_backs_are_24bit_accumulation_including_the_wrap_cases() {
    let grid = read_kernel_grid(default_kernel_grid_path());
    let mut bad = Vec::new();
    let (mut wrap_low, mut wrap_high) = (0usize, 0usize);
    for row in &grid.rows {
        for d in 0..=255u8 {
            for (axis, start, got, post) in [
                (
                    'X',
                    grid.head.xstart(d as usize),
                    displacement(row.theta, d).x,
                    row.x[d as usize],
                ),
                (
                    'Y',
                    grid.head.ystart(row.theta as usize),
                    displacement(row.theta, d).y,
                    row.y[d as usize],
                ),
            ] {
                if start.plus(got) != post {
                    bad.push(format!(
                        "θ={:02x} d={} {axis}: model={:?} machine={:?}",
                        row.theta,
                        d,
                        start.plus(got),
                        post
                    ));
                }
                let sum = start.0 as i64 + got as i64;
                if sum < 0 {
                    wrap_low += 1;
                } else if sum > 0x00ff_ffff {
                    wrap_high += 1;
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "24-bit accumulation diverged in {} of {} write-backs; first: {}",
        bad.len(),
        KernelGrid::POINTS * 2,
        bad.first().map(String::as_str).unwrap_or("")
    );
    assert!(
        wrap_low > 0 && wrap_high > 0,
        "the golden must contain both wrap directions or this claim is untested (low={wrap_low} high={wrap_high})"
    );
}

/// Two independent channels must agree without the model in the middle: the
/// machine grid and the write-backs observed in the played tape. If a future
/// golden or harness drifts, this fails even though the model-vs-tape and
/// model-vs-grid tests could still pass against a shared bad assumption.
#[test]
fn machine_grid_agrees_with_the_played_tape() {
    let grid = read_kernel_grid(default_kernel_grid_path());
    let trace = read_motion_trace(default_trace_v3_path());
    let mut checked = 0usize;
    let mut bad = Vec::new();
    for (frame, events) in trace.events.iter().enumerate() {
        for event in events {
            if let MotionEvent::Transform {
                slot,
                axis,
                theta,
                dist,
                delta,
                ..
            } = *event
            {
                let machine = grid.machine_delta(theta, dist);
                let got = match axis {
                    double_dragon_ii::trace::Axis::X => machine.x,
                    double_dragon_ii::trace::Axis::Y => machine.y,
                };
                checked += 1;
                if got != delta {
                    bad.push(format!(
                        "f{frame} slot{slot} θ={theta:02x} d={dist} grid={got} tape={delta}"
                    ));
                }
            }
        }
    }
    assert!(
        checked > 1800,
        "expected the tape's ~1822 write-backs, got {checked}"
    );
    assert!(
        bad.is_empty(),
        "machine grid and tape disagree in {} of {} write-backs; first: {}",
        bad.len(),
        checked,
        bad[0]
    );
}

/// The two axes carry their third traced byte at *opposite* ends of the
/// accumulator, and the golden's integer projections only come out under that
/// order:
///
/// * X = `$80:$77:$A4` — `xfrac`(`$A4`) is the **sub-pixel LSB**, below the
///   traced `x16 = $80:$77` (chain `$9F30`: `$A4 += $2F`, `$77 += $30`, `$80 += carry`).
/// * Y = `$9B:$92:$89` — `y3`(`$9B`) is the **carry extension**, above the traced
///   `y16 = $92:$89` (chain `$9F4A`: `$89 += $2B`, `$92 += $2C`, `$9B += carry`).
///
/// Half one therefore compares X against `to_x16` and Y against `to_low16`; get
/// either byte order wrong and one of the two identities breaks. Half two is the
/// witness count for what the asymmetry buys: frames where X's integer held
/// while its sub-pixel byte moved (the `0xf000` cut-off keeps pre-boot `$FF`
/// filler out — those rows are uninitialised RAM, filtered by `occ` elsewhere).
///
/// Recorded limit: in this tape `$9B` reads 0 in every initialised sample, so
/// Y's extension byte has no *dynamic* witness here. Its placement rests on the
/// two write-back chains and on the machine grid, whose injected start
/// coordinates do exercise carries into it
/// (`write_backs_are_24bit_accumulation_including_the_wrap_cases`).
#[test]
fn third_coordinate_byte_sits_below_x_and_above_y() {
    let trace = read_motion_trace(default_trace_v3_path());
    let mut checked = 0usize;
    let mut sub_pixel = 0usize;
    for i in 0..trace.rows.len() {
        for s in 0..EntityTable::COUNT {
            let pos = trace.rows[i].entities.slots[s].pos;
            assert_eq!(
                trace.coord_x(i, s).to_x16(),
                pos.x,
                "f{i} slot{s} x: `$A4` is not below the traced x16 (`$80:$77`)"
            );
            assert_eq!(
                trace.coord_y(i, s).to_low16(),
                pos.y,
                "f{i} slot{s} y: `$9B` is not above the traced y16 (`$92:$89`)"
            );
            checked += 2;
        }
        if i > 0 {
            for s in 0..EntityTable::COUNT {
                let now = trace.coord_x(i, s);
                let prev = trace.coord_x(i - 1, s);
                if now.to_x16() == prev.to_x16()
                    && now.to_x16() < 0xf000
                    && trace.motion[i].xfrac[s] != trace.motion[i - 1].xfrac[s]
                {
                    sub_pixel += 1;
                }
            }
        }
    }
    assert!(checked > 80_000, "expected >80k projections, got {checked}");
    assert!(
        sub_pixel > 0,
        "no frame shows the integer holding while the fractional byte moved — \
         the sub-pixel accumulator would be an unchecked claim"
    );
    println!("sub-pixel witnesses (integer held, fraction moved): {sub_pixel}");
}

/// Anchor of the ladder test: the **same** frame the free-running motion diff
/// anchors at (`model_vs_trace.rs`'s `ANCHOR`), so the censuses below are the
/// sample the model is judged on, not a friendlier one.
const LADDER_ANCHOR: usize = 3226;

/// Y hand-overs from the anchor onward, per occupied slot: 212 + 342 + 357 = 911,
/// the number of steps the same tape shows closed. X has the same per-slot count
/// (checked below), so the one-write-back-per-axis pairing is witnessed here
/// rather than inherited from the model's bookkeeping.
const Y_EVENTS_PER_SLOT: [(usize, usize); 3] = [(0, 212), (2, 342), (3, 357)];

/// Frame-end Y samples that sit **off** the write-back ladder, per slot. Zero:
/// every level the Y coordinate holds is a running sum of Y write-backs, and (by
/// the set-equality below) every running sum is attained at some frame end.
const Y_OFF_LADDER_FRAMES: usize = 0;

/// The same census on X, which is deliberately *not* clean: `$A4,x` doubles as
/// the walk animation's accumulator tail (v3 limitation 2), so X sits off the
/// write-back ladder on these many frame-end samples, holding these many levels
/// the stream never produced. Pinned so the test cannot be read as "the
/// write-back stream explains the coordinates" — it explains Y, and the pinned X
/// numbers are the witness that it would notice if it stopped doing that.
const X_OFF_LADDER_FRAMES: [(usize, usize); 3] = [(0, 2674), (2, 2548), (3, 2723)];
const X_OFF_LADDER_LEVELS: [(usize, usize); 3] = [(0, 142), (2, 267), (3, 259)];

/// Size of the ladder sample itself: 3 slots x 2,774 occupied frames x 2 axes,
/// from the anchor row to the end of the tape. Slots 0/2/3 turn out to be
/// occupied in *every* frame of that window, which is why blinding the occupancy
/// filter below changes nothing here — the pin is what notices a reshaped golden.
const LADDER_SAMPLES: usize = 16_644;

/// The tape's own two channels, with no model in the middle: the write-back
/// stream (sampled inside a coordinate transform, entry → RTS, v3's `mev`) and
/// the frame-end coordinate sample. For **Y** they close onto each other —
/// `{frame-end Y − Y(anchor)}` equals `{running sums of Y deltas}` as sets, per
/// slot. That is the per-axis-exclusivity claim ("the write-back moved one axis;
/// the other moved by zero") stated where a per-event bracket cannot reach: if
/// anything outside the four write-back bodies ever wrote Y, a frame-end sample
/// would sit off the ladder. The forensic line's P5b93 reports the same identity
/// per event on two tapes they own (`tape_fuzz_long` 972/972, `tape_advL4`
/// 2620/2620); this band is not in that set, so the two readings are independent.
///
/// What it does not claim: a frame attribution for any single write-back (a rung
/// may be reached at the event's frame or later — v3 limitation 6 says the stream
/// is ordered, the frame buckets are not), when the kernel ran, or anything about
/// X beyond the pinned contamination. In this golden `$9B` (Y's carry-extension
/// byte) reads 0 in every initialised sample, so every rung here lives in the low
/// two bytes: the third byte's placement rests on the write-back chains and the
/// machine grid, not on this test (see `third_coordinate_byte_sits_below_x_and_above_y`).
#[test]
fn write_back_ladder_explains_every_y_level_and_no_x_level() {
    use double_dragon_ii::trace::Axis;
    use std::collections::BTreeSet;

    let trace = read_motion_trace(default_trace_v3_path());
    let anchor = &trace.rows[LADDER_ANCHOR];
    let occupied: Vec<usize> = (0..EntityTable::COUNT)
        .filter(|s| anchor.entities.slots[*s].occupied)
        .collect();
    assert_eq!(
        occupied,
        vec![0, 2, 3],
        "the ladder sample is defined on the slots occupied at the anchor"
    );

    let mut y_off = 0usize;
    let mut y_rungs = 0usize;
    let mut x_off_frames: Vec<(usize, usize)> = Vec::new();
    let mut x_off_levels: Vec<(usize, usize)> = Vec::new();
    let mut samples = 0usize;

    for &slot in &occupied {
        // Channel one: the write-back stream, in stream order, per axis.
        let mut ladders = [BTreeSet::new(), BTreeSet::new()];
        let mut sums = [0i32; 2];
        let mut events = [0usize; 2];
        for ladder in &mut ladders {
            ladder.insert(0);
        }
        for frame in &trace.events[LADDER_ANCHOR + 1..] {
            for event in frame {
                let MotionEvent::Transform {
                    slot: ev_slot,
                    axis,
                    delta,
                    ..
                } = *event
                else {
                    continue;
                };
                if ev_slot as usize != slot {
                    continue;
                }
                let i = usize::from(axis == Axis::Y);
                events[i] += 1;
                sums[i] += delta;
                ladders[i].insert(sums[i]);
            }
        }
        let expected_y = Y_EVENTS_PER_SLOT
            .iter()
            .find(|(s, _)| *s == slot)
            .map(|(_, n)| *n)
            .unwrap_or(0);
        assert_eq!(
            events[1], expected_y,
            "slot {slot}: the Y hand-overs moved from {expected_y}"
        );
        assert_eq!(
            events[0], events[1],
            "slot {slot}: a closed step owes one write-back per axis"
        );

        // Channel two: the frame-end coordinate sample of the same slot. The
        // anchor row is sampled too — the ladder's zero rung (no write-back yet)
        // is only attained there.
        let mut seen = [BTreeSet::new(), BTreeSet::new()];
        let mut frames_off_x = 0usize;
        for i in LADDER_ANCHOR..trace.rows.len() {
            if !trace.rows[i].entities.slots[slot].occupied {
                continue;
            }
            samples += 2;
            let dx = trace
                .coord_x(i, slot)
                .delta_from(trace.coord_x(LADDER_ANCHOR, slot));
            let dy = trace
                .coord_y(i, slot)
                .delta_from(trace.coord_y(LADDER_ANCHOR, slot));
            seen[0].insert(dx);
            seen[1].insert(dy);
            if !ladders[0].contains(&dx) {
                frames_off_x += 1;
            }
        }

        // Y: the two channels close onto each other.
        let off_y: Vec<i32> = seen[1]
            .iter()
            .copied()
            .filter(|v| !ladders[1].contains(v))
            .collect();
        y_off += off_y.len();
        assert_eq!(
            seen[1].len(),
            ladders[1].len(),
            "slot {slot}: frame-end Y levels and running sums of Y write-backs are \
             different sets ({} seen vs {} rungs), off-ladder {off_y:?}",
            seen[1].len(),
            ladders[1].len()
        );
        y_rungs += ladders[1].len();

        // X: the same census must stay contaminated, or this test has gone vacuous.
        let off_x: Vec<i32> = seen[0]
            .iter()
            .copied()
            .filter(|v| !ladders[0].contains(v))
            .collect();
        assert!(
            !off_x.is_empty(),
            "slot {slot}: X stopped leaving the write-back ladder — either the walk \
             animation no longer shares `$A4,x` with the kernel, or this test stopped \
             sampling it"
        );
        x_off_frames.push((slot, frames_off_x));
        x_off_levels.push((slot, off_x.len()));
    }

    assert_eq!(
        y_off, Y_OFF_LADDER_FRAMES,
        "frame-end Y samples off the write-back ladder"
    );
    assert_eq!(
        x_off_frames,
        X_OFF_LADDER_FRAMES.to_vec(),
        "frame-end X samples off the write-back ladder moved: the sample this test \
         compares Y against changed"
    );
    assert_eq!(
        x_off_levels,
        X_OFF_LADDER_LEVELS.to_vec(),
        "X levels the write-back stream never produced"
    );
    assert_eq!(
        samples, LADDER_SAMPLES,
        "the ladder sample is no longer 3 slots x 2,774 occupied frames x 2 axes"
    );
    println!(
        "y rungs {y_rungs} with {y_off} off-ladder samples; x off-ladder {x_off_frames:?} \
         frames / {x_off_levels:?} levels; {samples} slot-frame samples"
    );
}
