//! Machine-level law of the two stations downstream of the enable gate —
//! `slot_presence_mask_apply` (`$AD9B..$ADC5`) and `dual_slot_emit_stage`
//! (`$ADC6..$AE20`) — against the `dd2-postgate-grid/v1` golden, plus the
//! `dd2-postgate-live/v1` replay of the three real call tapes.
//!
//! **No `R-*` name appears in this file, and none should be added.** What the
//! three masked bits of `$04` are for, which slot each emitted row describes and
//! what the record-row interpreter at `$AE21` does with it are unevidenced
//! (P5b34 §6.3, P5b33 §8.8), so nothing pinned here may be quoted as a game
//! rule and nothing here reaches [`double_dragon_ii::Game::tick`].
//!
//! What *is* claimed, and only this:
//! * over 134,652 stratified points — both slot numbers over all 256, both
//!   `$03CC,x` sentinel cells over all 256, `$04` over all 256 in four leg
//!   configurations, the read-point localisation family, the arm selector over
//!   all 256 `$05`, the two head/emit maps over all 2^16 slot pairs, the
//!   write-after-read alias band, and a status x junk-seed irrelevance grid —
//!   the model in [`double_dragon_ii::postgate`] reproduces the exit value, the
//!   instruction count, the eleven destination cells **and the node path**, so
//!   what is certified is the control-flow graph and not merely its outputs;
//! * the golden's node tables are cross-checked against its own copy of the
//!   code bytes (branch opcode and displacement), and the fill stream that
//!   creates a point's memory is pinned to the producer's byte sequence;
//! * over the distinct entry contexts of the three real tapes, replaying the
//!   recorded entry state reproduces the *tape's* observed exit, leg execution
//!   and destination cells — not the producer's counters.
//!
//! Not claimed anywhere here: the `$03CC,x` alias band beyond slot 1 (the side
//! gate never lets those legs execute, so this channel has no observer there and
//! only the address law is pinned, never a meaning); the callee `$AE21` and the
//! record-row interpreter behind it; whether arm 1 would still run arm 2 after
//! the `jsr` returns (the exit criterion is the *first* exit from the span);
//! reachability at all, which belongs to the P5b33/P5b34 evidence bands; and the
//! annihilation law's reachability, since the `advL4` band never executes both
//! legs (the grid is its only witness).
//!
//! Producer and contract: `workshop/tools/postgate_grid.js`,
//! `specs/gamediff/README.md` (dd2-postgate-grid/v1).

use double_dragon_ii::postgate::{
    self, Ctx, StageExit, CELLS, MASK1, MASK2, PRESENCE_NODES, PRESENCE_SPAN_HI, PRESENCE_SPAN_LO,
    SENTINEL, STAGE_NODES, STAGE_SPAN_HI, STAGE_SPAN_LO, STAGE_WRITE_FACE,
};
use double_dragon_ii::postgate_grid::{
    default_postgate_grid_path, default_postgate_live_path, exit_of_code, read_postgate_grid,
    read_postgate_live, replay, Grid, Layer, Live,
};

fn grid() -> Grid {
    read_postgate_grid(default_postgate_grid_path())
}

fn live() -> Live {
    read_postgate_live(default_postgate_live_path())
}

fn layer<'a>(g: &'a Grid, id: &str) -> &'a Layer {
    g.layers
        .iter()
        .find(|l| l.id == id)
        .unwrap_or_else(|| panic!("layer {id} is missing from the golden"))
}

/// Golden-shape guard: if the file stops carrying the domain the contract
/// declares, every test below would quietly compare less than it claims to.
#[test]
fn grid_declares_the_domain_it_claims() {
    let g = grid();
    assert_eq!(g.contract, "dd2-postgate-grid/v1");
    assert_eq!(g.batch, "P5c10");
    assert_eq!(g.gates.1, 0, "producer gates failed");
    assert_eq!(g.gate_names.len(), g.gates.0 + g.gates.1);
    assert!(g.gate_names.len() >= 18, "the grid ships 18+ gates");
    // The routines this crate models and the routines the golden ran.
    assert_eq!(
        (
            g.presence.entry,
            g.presence.span,
            g.stage.entry,
            g.stage.span
        ),
        (
            PRESENCE_NODES[0],
            (PRESENCE_SPAN_LO, PRESENCE_SPAN_HI),
            STAGE_NODES[0],
            (STAGE_SPAN_LO, STAGE_SPAN_HI)
        )
    );
    assert_eq!(g.presence.cells, vec![0x04]);
    assert_eq!(g.stage.cells, CELLS.to_vec());
    assert_eq!(
        g.layers.iter().map(|l| l.n).sum::<usize>(),
        g.counts.0,
        "head.counts.points vs the layer rows"
    );
    assert_eq!(g.layers.len(), 15);
    // The machine executed every instruction of both spans (G1a), so no layer
    // replay can be resting on a path the machine never walked.
    assert_eq!(
        g.counts.1, 21,
        "presence instructions executed by the machine"
    );
    assert_eq!(g.counts.2, 43, "stage instructions executed by the machine");
}

/// The whole grid, point by point: model code string and model node path
/// against the golden, plus the golden's own path/steps consistency.
#[test]
fn replay_matches_the_golden_point_by_point() {
    let g = grid();
    let r = replay(&g);
    assert_eq!(r.points, g.counts.0, "replay skipped points");
    assert_eq!(r.mismatch, 0, "first mismatch: {:?}", r.first);
    assert_eq!(
        r.path_checked,
        134_652 - 256,
        "only the two status layers skip paths"
    );
    assert_eq!(
        r.path_mismatch, 0,
        "the model's control flow left the machine's"
    );
    assert_eq!(
        r.path_steps_bad, 0,
        "a path disagrees with its own step count"
    );
    assert_eq!(
        r.face_bad, 0,
        "a stage point wrote outside $0E..$12 and $23..$28"
    );
}

/// The presence write face is `$04` alone, everywhere in the grid.
#[test]
fn presence_writes_only_04() {
    let g = grid();
    let mut seen = 0usize;
    for l in g.layers.iter().filter(|l| l.ru == "presence") {
        for i in 0..l.n {
            let p = postgate::presence(&postgate::plant(&g.ctx(l, i)));
            assert!(
                postgate::face_allowed(&p.face, &postgate::PRESENCE_WRITE_FACE),
                "{}#{i} wrote {:?}",
                l.id,
                p.face
            );
            if !p.face.is_empty() {
                seen += 1;
            }
        }
    }
    assert!(seen > 1_000, "the grid never masked anything");
}

/// The node tables are cross-checked against the golden's own copy of the code:
/// every declared branch must carry that opcode two bytes before the node it
/// falls through to, and its displacement must land on the declared target.
#[test]
fn node_tables_are_witnessed_by_the_recorded_bytes() {
    let g = grid();
    let (lo, hi, raw) = &g.raw;
    assert_eq!((*lo, *hi), (0x0ad70, 0x0ae21));
    assert_eq!(raw.len(), usize::from(hi - lo));
    let at = |a: u16| -> u8 {
        assert!(
            *lo <= a && a < *hi,
            "${a:04x} is outside the recorded segment"
        );
        raw[usize::from(a - lo)]
    };
    // The producer's own two mapping self-checks, re-done from the bytes.
    let off = |a: u16| usize::from(a - *lo);
    assert_eq!(
        &raw[off(0x0ad9b)..off(0x0ad9b) + 4],
        &[0xa9, 0x01, 0xc5, 0x19]
    );
    assert_eq!(
        &raw[off(0x0adc6)..off(0x0adc6) + 4],
        &[0xa6, 0x19, 0xb5, 0x43]
    );
    // Both rts exits really are rts.
    assert_eq!(at(0xadc5), 0x60, "presence exit");
    assert_eq!(at(0xae20), 0x60, "stage rts exit");
    // The two jsr exits leave through `jsr $AE21`.
    for exit in [0xae00u16, 0xae1d] {
        assert_eq!(
            [at(exit), at(exit + 1), at(exit + 2)],
            [0x20, 0x21, 0xae],
            "${exit:04x} is not jsr $AE21"
        );
    }
    for nodes in [&g.presence.nodes, &g.stage.nodes] {
        for (i, n) in nodes.iter().enumerate() {
            if n.kind != "br" {
                continue;
            }
            let fall = nodes[i + 1].a;
            let br = fall - 2;
            let mn = match at(br) {
                0x90 => "bcc",
                0xf0 => "beq",
                other => panic!("${br:04x}: expected bcc/beq, got {other:02x}"),
            };
            let disp = at(br + 1) as i8;
            assert_eq!(
                (br as i32 + 2 + i32::from(disp)) as u16,
                n.taken.expect("branch node without a taken edge"),
                "${br:04x} {mn} displacement does not reach the declared target"
            );
            assert_eq!(
                n.next,
                Some(fall),
                "${br:04x} fall-through is not the next node"
            );
        }
    }
}

/// The junk stream is the point's memory: if this crate's `mulberry32` drifts
/// from the producer's, every planted byte — and so every verdict — changes.
#[test]
fn fill_stream_and_planting_order_match_the_producer() {
    // Cross-language constant: the first twelve bytes the producer's
    // `mulberry32(6221067)` draws, taken from the JS generator itself.
    let mut st = 0x5eed0bu32;
    let got: String = (0..12)
        .map(|_| (postgate::mulberry32_next(&mut st) >> 24) as u8)
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(got, "3ee5cfe44e6448530f03f1bc");

    // Write order: the `extra` witness loses to the two `$03CC,x` read cells,
    // which in turn lose to the four scalar cells.
    let ctx = Ctx {
        v04: 0x11,
        v05: 0x22,
        s19: 0x01,
        s1a: 0x02,
        cell19: Some(0x33),
        cell1a: None,
        zp_pat: false,
        w3_pat: false,
        fill: Some(0x77),
        junk: None,
        // $03cd is `$03CC + $19`, the cell the sentinel plant writes; $0350 is an
        // ordinary witness; $19 is one of the four scalar cells written last.
        extra: vec![(0x0350, 0x55), (0x0019, 0x66), (0x03cd, 0x77)],
        status: None,
        lo: None,
        hi: None,
    };
    let m = postgate::plant(&ctx);
    assert_eq!(m.rd(0x0350), 0x55, "an ordinary witness survives");
    assert_eq!(
        m.rd(0x03cd),
        0x33,
        "the sentinel cell overwrites a witness planted at the same address"
    );
    assert_eq!(
        m.rd(0x0019),
        0x01,
        "the slot number overwrites a witness at $19"
    );
    assert_eq!(
        m.rd(0x0004),
        0x11,
        "$04 is the context's byte, not the fill"
    );
    assert_eq!(m.rd(0x0123), 0x77, "the single-byte fill");
}

/// Side gate: the machine decided this against the idiom header note — a leg
/// masks `$04` only for slot numbers `<= 1`, never for slot numbers above it.
#[test]
fn side_gate_masks_only_slots_at_or_below_one() {
    let g = grid();
    for (id, field) in [("P-V19", "s19"), ("P-V1A", "s1a")] {
        let l = layer(&g, id);
        let mask = if field == "s19" { MASK1 } else { MASK2 };
        let mut masked = 0usize;
        for i in 0..l.n {
            let ctx = g.ctx(l, i);
            let slot = if field == "s19" { ctx.s19 } else { ctx.s1a };
            let p = postgate::presence(&postgate::plant(&ctx));
            let expected = if postgate::side_gate_allows(slot) {
                mask
            } else {
                0xff
            };
            assert_eq!(
                p.out, expected,
                "{id}: slot {slot:02x} masked to {:02x}",
                p.out
            );
            assert_eq!(
                p.out,
                u8::from_str_radix(&l.code(i)[3..5], 16).unwrap(),
                "{id}: the model's exit disagrees with the golden's"
            );
            if p.out != 0xff {
                masked += 1;
            }
        }
        assert_eq!(masked, 2, "{id}: only slots 0 and 1 mask, ever");
    }
    assert!(!postgate::side_gate_allows(2));
    assert!(postgate::side_gate_allows(1));
}

/// Sentinel gate: of the 256 values the occupancy cell can hold, exactly `$FF`
/// skips the leg.
#[test]
fn sentinel_gate_skips_only_on_ff() {
    let g = grid();
    for (id, leg1) in [("P-S19", true), ("P-S1A", false)] {
        let l = layer(&g, id);
        let mask = if leg1 { MASK1 } else { MASK2 };
        for i in 0..l.n {
            let ctx = g.ctx(l, i);
            let cell = if leg1 { ctx.cell19 } else { ctx.cell1a }.expect("sentinel is swept");
            let p = postgate::presence(&postgate::plant(&ctx));
            assert_eq!(
                p.out,
                if cell == SENTINEL { 0xff } else { mask },
                "{id}: cell {cell:02x} should have been {} the leg",
                if cell == SENTINEL {
                    "skipped"
                } else {
                    "executed"
                }
            );
            assert_eq!(
                postgate::sentinel_allows(cell),
                cell != SENTINEL,
                "{id}: the gate predicate itself"
            );
        }
    }
}

/// Read-point localisation: with a single byte planted and the rest of memory
/// flat, only the address `$03CC + slot` flips that leg. The two rival
/// hypotheses (zero-page mirror `$00CC+slot`, high-byte shift `$04CC+slot`) and
/// the offsets `-3..=3` must all leave the verdict alone.
#[test]
fn only_the_address_03cc_plus_slot_moves_the_verdict() {
    let g = grid();
    let l = layer(&g, "P-A");
    assert_eq!(l.n, 72);
    let mut flips = 0usize;
    for i in 0..l.n {
        let ctx = g.ctx(l, i);
        let tag = l.tag(i).expect("P-A is tagged");
        let leg1 = tag.starts_with("l1");
        let slot = if leg1 { ctx.s19 } else { ctx.s1a };
        let planted = ctx.extra.first().expect("P-A plants one byte").1;
        let base = 0x03cc + u16::from(slot);
        let on_read_point = ctx.extra.first().map(|(a, _)| *a == base).unwrap_or(false);
        // Polarity a plants $FF on a $00 field, polarity b plants $00 on a $FF
        // field; the leg executes in the opposite case in both.
        let executes = if planted == 0xff {
            !on_read_point
        } else {
            on_read_point
        };
        let p = postgate::presence(&postgate::plant(&ctx));
        let observed_masked = p.out != 0xff;
        assert_eq!(
            observed_masked,
            executes,
            "{tag}: planting {planted:02x} at {:04x} must {} the leg",
            ctx.extra[0].0,
            if executes { "not skip" } else { "skip" }
        );
        if on_read_point {
            flips += 1;
        }
    }
    assert_eq!(flips, 8, "four leg x slot combinations, two polarities");
    assert_eq!(
        l.n - flips,
        64,
        "the other 64 plantings must not move anything"
    );
}

/// Mask law and annihilation: both legs running leaves `0` because
/// `$94 & $62 == 0`; one leg gives its own conjunction; neither passes the byte
/// through.
#[test]
fn mask_law_and_annihilation() {
    assert!(postgate::annihilated(), "$94 & $62 must be zero");
    let g = grid();
    let l = layer(&g, "P-M");
    let mut groups = std::collections::BTreeMap::new();
    for i in 0..l.n {
        let ctx = g.ctx(l, i);
        let tag = l.tag(i).expect("P-M is tagged");
        let p = postgate::presence(&postgate::plant(&ctx));
        let expected = match tag {
            "A" => 0,
            "B" => ctx.v04 & MASK1,
            "C" => ctx.v04 & MASK2,
            "D" => ctx.v04,
            other => panic!("unexpected P-M group {other}"),
        };
        assert_eq!(p.out, expected, "{tag}: $04={:02x}", ctx.v04);
        *groups.entry(tag.to_string()).or_insert(0usize) += 1;
    }
    assert_eq!(
        groups.get("A").copied(),
        Some(256),
        "the annihilation group"
    );
    assert_eq!(groups.len(), 4);
    // Same-slot degeneration: `$19 == $1A <= 1` runs both legs, so it annihilates.
    let q = layer(&g, "P-Q");
    for i in 0..q.n {
        let ctx = g.ctx(q, i);
        let p = postgate::presence(&postgate::plant(&ctx));
        assert_eq!(
            p.out,
            if ctx.s19 <= 1 { 0 } else { 0xff },
            "P-Q slot {}",
            ctx.s19
        );
    }
}

/// Arm selection: the exit class is `bit1 ? arm1 : bit2 ? arm2 : rts`, and the
/// other six bits of `$05` are irrelevant.
#[test]
fn arm_selection_reads_only_bits_one_and_two() {
    let g = grid();
    let l = layer(&g, "S-E");
    for i in 0..l.n {
        let ctx = g.ctx(l, i);
        let want = match (ctx.v05 & 0x02 != 0, ctx.v05 & 0x04 != 0) {
            (true, _) => StageExit::Arm1,
            (false, true) => StageExit::Arm2,
            _ => StageExit::Rts,
        };
        assert_eq!(postgate::arm_of(ctx.v05), want, "$05={:02x}", ctx.v05);
        assert_eq!(
            exit_of_code(l.code(i)),
            want,
            "golden exit for $05={:02x}",
            ctx.v05
        );
    }
    // 128 rts, 64 arm1, 64 arm2 across the sweep.
    let mut counts = [0usize; 3];
    for i in 0..l.n {
        counts[usize::from(exit_of_code(l.code(i)).code())] += 1;
    }
    assert_eq!(
        counts,
        [128, 64, 64],
        "bit1 wins, so arm 1 covers half the sweep"
    );
}

/// The two arms load *opposite* slots, and each stores the two slot numbers the
/// other way round.
#[test]
fn each_arm_loads_the_other_slots_triple() {
    let g = grid();
    for (id, arm1) in [("S-D", true), ("S-R", false)] {
        let l = layer(&g, id);
        assert_eq!(l.n, 65_536, "{id} must sweep all slot pairs");
        for i in 0..l.n {
            let ctx = g.ctx(l, i);
            let s = postgate::stage(&postgate::plant(&ctx));
            assert_eq!(s.exit.code() == 0, arm1, "{id}: wrong arm");
            // The two slot-number cells never alias: the heads only ever store
            // into $23..$28, so $11/$12 always see the entry slot numbers.
            let (want11, want12) = if arm1 {
                (ctx.s19, ctx.s1a)
            } else {
                (ctx.s1a, ctx.s19)
            };
            assert_eq!(s.cells[3], want11, "{id}: $11");
            assert_eq!(s.cells[4], want12, "{id}: $12");
        }
    }
}

/// The heads read `$43,x` **after** the previous head wrote, and the wrap can
/// land on the four scalar cells. Under the identity fill everything reads back
/// as its own address, so the four scalar collisions are exactly the points
/// where `$23` is *not* the read address — the witnesses the first version of
/// this layer's predictor missed.
#[test]
fn head_reads_fold_onto_the_scalar_cells() {
    let g = grid();
    let l = layer(&g, "S-H19");
    let mut witnesses = Vec::new();
    for i in 0..l.n {
        let ctx = g.ctx(l, i);
        let addr = (0x43u16 + u16::from(ctx.s19)) & 0xff;
        let scalar = match addr {
            0x0004 => Some(ctx.v04),
            0x0005 => Some(ctx.v05),
            0x0019 => Some(ctx.s19),
            0x001a => Some(ctx.s1a),
            _ => None,
        };
        let want = scalar.unwrap_or(addr as u8);
        let s = postgate::stage(&postgate::plant(&ctx));
        assert_eq!(s.cells[5], want, "$43+{:02x} = ${addr:04x}", ctx.s19);
        assert_eq!(want, s.cells[5]);
        if scalar.is_some() {
            witnesses.push((ctx.s19, addr, want));
        }
    }
    let addrs: Vec<u16> = witnesses.iter().map(|(_, a, _)| *a).collect();
    assert_eq!(addrs, vec![0x0004, 0x0005, 0x0019, 0x001a]);
    // All four read back something other than the address, so a model that
    // treats `$43,x` as "just the address" is wrong on every one of them.
    let differing = witnesses.iter().filter(|(_, a, w)| *a as u8 != *w).count();
    assert_eq!(differing, 4);
}

/// The alias count the producer reported for arm 1's layer is exactly the set of
/// points whose `$43,$1A` lands inside `$23..$28` — i.e. where the second head
/// reads what the first head just wrote.
#[test]
fn alias_point_count_matches_the_producer() {
    let g = grid();
    let head_alias = {
        let raw = std::fs::read_to_string(default_postgate_grid_path()).expect("golden");
        let head: serde_json::Value =
            serde_json::from_str(raw.lines().next().expect("head")).expect("json");
        head["layers"]
            .as_array()
            .expect("head.layers")
            .iter()
            .find(|l| l["id"] == "S-D")
            .expect("S-D in head.layers")["alias"]
            .as_u64()
            .expect("alias") as usize
    };
    let l = layer(&g, "S-D");
    let wraps = |x: u8| (0x23..=0x28).contains(&(((0x43u16 + u16::from(x)) & 0xff) as u8));
    let mut emitting_head = 0usize;
    let mut either_head = 0usize;
    for i in 0..l.n {
        let ctx = g.ctx(l, i);
        // Arm 1 emits the triple head B read with `$1A`, so that is the read
        // whose wrap can be observed at the emitter.
        if wraps(ctx.s1a) {
            emitting_head += 1;
        }
        if wraps(ctx.s1a) || wraps(ctx.s19) {
            either_head += 1;
        }
    }
    assert_eq!(
        emitting_head, head_alias,
        "the write-after-read band is not what the golden's own bookkeeping says"
    );
    assert_eq!(
        emitting_head,
        6 * 256,
        "six `$1A` values wrap `$43,x` into $23..$28"
    );
    // Counting either head's read, the same band is 1536 + 1536 minus the 36
    // points where both wrap — the 3,036 the producer quotes for this pair.
    assert_eq!(either_head, 3_036);
    // The dedicated alias layer covers the same band at the arm-2 gate too.
    let w = layer(&g, "S-W");
    assert_eq!(w.n, 180);
}

/// Round trip: re-encoding a decoded context must reproduce the golden's `inp`
/// byte for byte, which is what lets a reader replay the file without the
/// generator script.
#[test]
fn layer_rows_round_trip_through_the_rust_decoder() {
    let g = grid();
    for l in &g.layers {
        let per = l.inp_width();
        for i in 0..l.n {
            let ctx = g.ctx(l, i);
            let mut token = String::new();
            for (name, w) in &l.fields {
                let piece = match name.as_str() {
                    "v04" => format!("{:02x}", ctx.v04),
                    "v05" => format!("{:02x}", ctx.v05),
                    "s19" => format!("{:02x}", ctx.s19),
                    "s1a" => format!("{:02x}", ctx.s1a),
                    "cell19" => opt_hex(ctx.cell19, *w),
                    "cell1a" => opt_hex(ctx.cell1a, *w),
                    "fill" => opt_hex(ctx.fill, *w),
                    "status" => opt_hex(ctx.status, *w),
                    "zpPat" => (if ctx.zp_pat { "1" } else { "0" }).to_string(),
                    "w3Pat" => (if ctx.w3_pat { "1" } else { "0" }).to_string(),
                    "junk" => match ctx.junk {
                        Some(j) => format!("{j:08x}"),
                        None => "-".repeat(8),
                    },
                    "extra" => match ctx.extra.first() {
                        Some((a, v)) => format!("{a:04x}{v:02x}"),
                        None => "-".repeat(6),
                    },
                    other => panic!("no encoder for {other}"),
                };
                assert_eq!(piece.len(), *w, "field {name} width");
                token.push_str(&piece);
            }
            assert_eq!(token.len(), per);
            assert_eq!(
                token,
                l.inp[i * per..(i + 1) * per].to_string(),
                "{}#{i} does not re-encode to the golden's inp",
                l.id
            );
        }
    }
}

/// Live band, presence: replaying the recorded entry state reproduces what the
/// tape observed (exit byte and the two legs' execution), not the producer's
/// arithmetic about it.
#[test]
fn live_band_presence_matches_the_tape() {
    let lv = live();
    let mut calls = 0usize;
    for row in lv.presence_rows() {
        let p = postgate::presence(&postgate::plant(&lv.ctx(row)));
        assert_eq!(
            Some(p.out),
            row.obs_out,
            "{}: $04={} ${:02x} vs observed",
            row.tape,
            row.v04,
            p.out
        );
        assert_eq!(
            Some(p.legs()),
            row.obs_legs,
            "{}: legs {:08b} vs observed {:?}",
            row.tape,
            p.steps,
            row.obs_legs
        );
        calls += row.n;
    }
    assert_eq!(
        calls, lv.calls.0,
        "the presence rows must account for every judged call"
    );
    assert!(calls > 1_000);
}

/// Live band, stage: the recorded windows plus the four scalars must reproduce
/// the tape's first exit from the span and all eleven destination cells.
#[test]
fn live_band_stage_matches_the_tape() {
    let lv = live();
    let mut calls = 0usize;
    let mut arms = [0usize; 3];
    for row in lv.stage_rows() {
        let s = postgate::stage(&postgate::plant(&lv.ctx(row)));
        assert_eq!(
            Some(s.exit.name().to_string()),
            row.obs_cls,
            "{}: exit {} vs observed {:?}",
            row.tape,
            s.exit.name(),
            row.obs_cls
        );
        let obs = row.obs_cells.expect("stage rows carry the observed cells");
        assert_eq!(
            s.cells, obs,
            "{}: cells {:02x?} vs observed {obs:02x?}",
            row.tape, s.cells
        );
        assert!(postgate::face_allowed(&s.face, &STAGE_WRITE_FACE));
        arms[usize::from(s.exit.code())] += 1;
        calls += row.n;
    }
    assert_eq!(
        calls, lv.calls.1,
        "the stage rows must account for every judged call"
    );
    assert!(
        arms[0] > 0 && arms[1] > 0,
        "both arms must appear in the band"
    );
    assert!(arms[2] > 0, "the rts exit must appear in the band");
    // Each tape reports its own distinct-site counts; the rows must agree.
    let mut uniq = 0usize;
    for t in &lv.tapes {
        uniq += t.p_uniq + t.s_uniq;
    }
    assert_eq!(uniq, lv.rows.len());
}

fn opt_hex(v: Option<u8>, w: usize) -> String {
    match v {
        Some(b) => format!("{:01$x}", b, w),
        None => "-".repeat(w),
    }
}
