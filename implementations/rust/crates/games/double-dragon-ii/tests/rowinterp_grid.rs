//! Machine-level law of the record-row interpreter — the dispatch head
//! `$AE21..$AE37`, the attribute-vector tail `$AE66..$AE76` and the patch tail
//! `$AE38..$AE65` — against the `dd2-rowinterp-grid/v1` golden, plus the
//! `dd2-rowinterp-live/v1` replay of the three real call tapes.
//!
//! **No `R-*` name appears in this file, and none should be added.** The channel
//! is machine-level: what the 18 attribute targets *mean*, which entity a row
//! describes and who may enter `$AE38` (no literal `jsr`/`jmp` reaches it in the
//! whole PRG) are unevidenced, so nothing pinned here may be quoted as a game
//! rule and nothing here reaches [`double_dragon_ii::Game::tick`].
//!
//! What *is* claimed, and only this:
//! * over all 2,898 stratified points the model in [`double_dragon_ii::rowinterp`]
//!   reproduces the exit class, the instruction count, the dispatch target and
//!   every destination cell, and over the 2,640 points whose layer recorded a
//!   path it reproduces the *node path* too — so the certified object is the
//!   control-flow graph, not only its outputs;
//! * every point's write face stays inside its station's declared set
//!   (`$29:$2A:$2B:$2C` for the heads, the four indexed cells for the patch
//!   tail), where the patch tail's set follows the **effective entry `$11`**;
//! * the write-after-read aliases are the machine's, not a modelling trick:
//!   `$03C8,x`/`$03E7,x` landing on `$03C1[$12]`, and `$4A,x` landing on `$11`;
//! * over the 2,651 distinct contexts of the three real tapes, replaying the
//!   recorded entry state reproduces the *tape's* observed dispatch target,
//!   destination cells and `rts` target — never the producer's counters.
//!
//! Producer and contract: `workshop/tools/rowinterp_grid.js`,
//! `specs/gamediff/README.md` (dd2-rowinterp-grid/v1).

use double_dragon_ii::postgate::mulberry32_next;
use double_dragon_ii::rowinterp::{
    self, attr_pat, cell_count, planted_x11, row_pat, row_ptr, Ru, ATTRJMPI_ENTRY, ATTRJMPI_NODES,
    ATTRJMPI_NODE_STEPS, DISP_PC, JUNK_SEED, OVERLAY_N, POSTDISPATCH_ENTRY, POSTDISPATCH_NODES,
    POSTDISPATCH_NODE_STEPS, PTAB, RET, ROWINTERP_ENTRY, ROWINTERP_NODES, ROWINTERP_NODE_STEPS,
    TBL,
};
use double_dragon_ii::rowinterp_grid::{
    default_rowinterp_grid_path, default_rowinterp_live_path, read_rowinterp_grid,
    read_rowinterp_live, replay, CONTRACT, LIVE_CONTRACT,
};
use std::rc::Rc;

fn steps(code: &str) -> u8 {
    u8::from_str_radix(&code[1..3], 16).expect("steps")
}
fn disp(code: &str) -> u16 {
    u16::from_str_radix(&code[3..7], 16).expect("disp")
}
fn cells(ru: Ru, code: &str) -> Vec<u8> {
    (0..cell_count(ru))
        .map(|k| u8::from_str_radix(&code[7 + 2 * k..9 + 2 * k], 16).expect("cell"))
        .collect()
}

/// Golden-shape guard: if the file stops carrying the domain the contract
/// declares, every test below would quietly compare less than it claims to.
#[test]
fn golden_describes_itself() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    assert_eq!(g.contract, CONTRACT);
    assert_eq!(g.contract, "dd2-rowinterp-grid/v1");
    assert_eq!(g.batch, "P5c11");
    assert_eq!(g.ret, RET);
    assert_eq!(g.junk_seed, JUNK_SEED);
    assert_eq!(g.rom.len(), 32, "the rom field is an md5");
    // The producer's own bookkeeping, quoted rather than trusted.
    assert_eq!(g.gates.1, 0, "a grid gate failed: {:?}", g.gate_names);
    assert_eq!(g.gates.0, g.gate_names.len());
    assert_eq!(g.counts.layers, g.layers.len());
    assert_eq!(g.counts.points, 2_898);
    assert_eq!(g.not_judged.len(), 5, "the golden's own blind spots");
    // Every instruction of every station is executed somewhere in the grid.
    for ru in [Ru::Rowinterp, Ru::Attrjmpi, Ru::Postdispatch] {
        let want: usize = ru.node_steps().iter().map(|n| usize::from(*n)).sum();
        let got = g
            .counts
            .machine
            .iter()
            .find(|(k, _)| k == ru.as_str())
            .map(|(_, n)| *n)
            .expect("machine count");
        assert_eq!(got, want, "{ru:?}: not every instruction was executed");
        assert_eq!(
            got,
            g.counts
                .instrs
                .iter()
                .find(|(k, _)| k == ru.as_str())
                .expect("instrs")
                .1
        );
    }
    // Station shapes and node tables must be the crate's, not a copy that drifted.
    assert_eq!(g.routine(Ru::Rowinterp).entry, ROWINTERP_ENTRY);
    assert_eq!(g.routine(Ru::Attrjmpi).entry, ATTRJMPI_ENTRY);
    assert_eq!(g.routine(Ru::Postdispatch).entry, POSTDISPATCH_ENTRY);
    assert_eq!(g.routine(Ru::Rowinterp).code_width, 21);
    assert_eq!(g.routine(Ru::Attrjmpi).code_width, 15);
    assert_eq!(g.routine(Ru::Postdispatch).code_width, 15);
    for (ru, addrs, steps) in [
        (
            Ru::Rowinterp,
            ROWINTERP_NODES.as_slice(),
            ROWINTERP_NODE_STEPS.as_slice(),
        ),
        (
            Ru::Attrjmpi,
            ATTRJMPI_NODES.as_slice(),
            ATTRJMPI_NODE_STEPS.as_slice(),
        ),
        (
            Ru::Postdispatch,
            POSTDISPATCH_NODES.as_slice(),
            POSTDISPATCH_NODE_STEPS.as_slice(),
        ),
    ] {
        let t = g.node_table(ru);
        assert_eq!(
            t.iter().map(|n| n.a).collect::<Vec<_>>(),
            addrs.to_vec(),
            "{ru:?}: node table"
        );
        assert_eq!(
            t.iter().map(|n| n.n).collect::<Vec<_>>(),
            steps.to_vec(),
            "{ru:?}: node steps"
        );
        // The dispatch node is the channel boundary for both head stations.
        if ru != Ru::Postdispatch {
            assert_eq!(t.last().expect("last node").a, DISP_PC);
        }
    }
    // The two ROM regions the producer restores per point.
    assert_eq!(
        g.rom_patch,
        vec![(PTAB, OVERLAY_N), (TBL, OVERLAY_N)],
        "the planted tables"
    );
}

/// Every point, both head stations and the patch tail: class, steps, dispatch
/// target and all destination cells.
#[test]
fn every_grid_point_replays() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let r = replay(&g);
    assert_eq!(r.points, g.counts.points);
    assert_eq!(r.points, 2_898);
    assert_eq!(r.mismatch, 0, "first mismatch: {:?}", r.first);
    assert!(r.first.is_none());
}

/// The same runs against the machine's node paths, one character per executed
/// instruction — this is what pins the control flow rather than its outputs.
#[test]
fn machine_node_paths_replay() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let r = replay(&g);
    let with_paths: usize = g.layers.iter().filter(|l| l.path).map(|l| l.n).sum();
    assert_eq!(r.path_checked, with_paths);
    assert_eq!(r.path_checked, 2_640, "path coverage drifted");
    // Nineteen of the 22 layers record a node path. The three that do not are
    // the stack witness (A-STACK, 2 points) and the two irrelevance layers
    // (128 points each), where only the output code is compared. Naming them
    // means a golden that silently drops a path column is caught here rather
    // than quietly reducing what the path test checks.
    let without: Vec<(String, usize)> = g
        .layers
        .iter()
        .filter(|l| !l.path)
        .map(|l| (l.id.clone(), l.n))
        .collect();
    assert_eq!(
        without,
        vec![
            ("A-STACK".to_string(), 2),
            ("I-A".to_string(), 128),
            ("I-B".to_string(), 128)
        ],
        "a layer started or stopped recording machine paths"
    );
    assert_eq!(r.path_mismatch, 0);
    assert_eq!(r.path_steps_bad, 0, "a path does not sum to its own steps");
    // The path encoder is part of the contract: a path's length is the step count.
    for layer in &g.layers {
        for i in 0..layer.n {
            let Some(p) = layer.path(i) else { continue };
            assert_eq!(
                p.chars().count(),
                usize::from(steps(layer.code(i))),
                "{}#{}: path length vs steps",
                layer.id,
                i
            );
        }
    }
}

/// Write faces. The patch tail's allowed set is derived from the `$11` that
/// planting leaves behind, which is not always the context field.
#[test]
fn write_faces_close() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let r = replay(&g);
    assert_eq!(r.face_bad, 0, "a point wrote outside its station's set");
    // C-X11 sweeps `$11`, so point `$CE` is the point whose planted `$43,x`
    // cell *is* `$11`: the machine latches the rewritten X, and a reader that
    // derived the allowed set from the context field would report a
    // counterexample that the machine never produced.
    let layer = g.layer("C-X11").expect("C-X11");
    assert_eq!(layer.ru, Ru::Postdispatch);
    let ctx = g.ctx(layer, 0xce);
    assert_eq!(ctx.x11, 0xce);
    let mut mem = rowinterp::plant(&ctx, Rc::clone(&g.viewport()));
    assert_eq!(planted_x11(&mem), 0x15, "the planted cell landed on `$11`");
    let out = rowinterp::run(&mut mem, layer.ru, ctx.sp);
    assert!(
        rowinterp::face_allowed(
            &out.face,
            &rowinterp::write_face(layer.ru, planted_x11(&mem))
        ),
        "face {:?}",
        out.face
    );
    assert!(
        !rowinterp::face_allowed(&out.face, &rowinterp::write_face(layer.ru, ctx.x11)),
        "the field-derived set would invent a counterexample"
    );
}

/// The X register is latched by `LDX $11`; the patch tail's own write to `$11`
/// through `$4A,x` must not move it. `x = $C7` is the only point in the grid
/// where the two disagree.
#[test]
fn x_register_latches_the_entry_11() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let layer = g.layer("C-X11").expect("C-X11");
    let ctx = g.ctx(layer, 0xc7);
    assert_eq!(ctx.x11, 0xc7);
    let mut mem = rowinterp::plant(&ctx, Rc::clone(&g.viewport()));
    let out = rowinterp::run(&mut mem, layer.ru, ctx.sp);
    // The patch wrote the scalar through the alias ...
    assert!(
        out.face.contains(&0x11),
        "the `$4A,x` alias did not reach `$11`"
    );
    // ... and still patched the cells of `x = $C7`, never those of `$C6`.
    assert!(out.face.contains(&0x0a), "INC missed `$43,x` at x=$C7");
    assert!(
        !out.face.contains(&0x09),
        "the run followed the rewritten X"
    );
    assert!(out.face.contains(&0x048f) && out.face.contains(&0x04ae));
    // Contrast: the same patch with no alias does increment, and touches `$11`
    // only through the cells it was planted with.
    let inc = g.layer("C-INC").expect("C-INC");
    let i = (0..inc.n)
        .find(|&i| {
            let c = g.ctx(inc, i);
            c.c43 == Some(0x15) && c.cc1 == Some(0x02)
        })
        .expect("a $15 / bit1 point");
    let ctx = g.ctx(inc, i);
    assert_eq!(ctx.x11, 0, "C-INC plants at the identity window");
    let mut mem = rowinterp::plant(&ctx, Rc::clone(&g.viewport()));
    let out = rowinterp::run(&mut mem, inc.ru, ctx.sp);
    assert!(out.face.contains(&0x43), "no INC without the alias either");
    assert!(!out.face.contains(&0x11));
}

/// The 18 real attribute targets: the table the head reads is the ROM's own, so
/// the dispatch target is recomputable from the golden's bytes without the
/// model, and the table's width is the golden's self-check.
#[test]
fn real_attribute_table_is_the_rom_bytes() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let t = &g.real_table;
    assert_eq!(t.addr, TBL);
    assert_eq!(t.entries, 18);
    assert_eq!(t.bytes, 2 * t.entries, "table width self-check");
    for (i, want) in t.values.iter().enumerate() {
        let lo = u16::from(g.rom_byte(TBL + 2 * i as u16));
        let hi = u16::from(g.rom_byte(TBL + 2 * i as u16 + 1));
        assert_eq!(*want, hi << 8 | lo, "entry {i} vs the raw bytes");
    }
    // Entry 0 is the $60 the golden's width self-check turned up.
    assert_eq!(t.values[0], 0xae9d);
    assert_eq!(g.rom_byte(0xae9d), 0x60, "entry 0 begins with RTS");
    // And the 18 A-REAL points dispatch exactly there, index from the row byte.
    let layer = g.layer("A-REAL").expect("A-REAL");
    assert_eq!(layer.n, 18);
    for i in 0..layer.n {
        let ctx = g.ctx(layer, i);
        let idx = ctx.crow0.expect("row byte") & 0x7f;
        let lo = u16::from(g.rom_byte(TBL + 2 * u16::from(idx)));
        let hi = u16::from(g.rom_byte(TBL + 2 * u16::from(idx) + 1));
        assert_eq!(
            disp(layer.code(i)),
            hi << 8 | lo,
            "A-REAL#{i}: dispatch vs the table"
        );
    }
}

/// Style layers: the dispatch target is the address law itself, recomputed here
/// from the three pattern laws without running the model.
#[test]
fn dispatch_law_recomputes_from_the_patterns() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let layer = g.layer("A-ROWIDX").expect("A-ROWIDX");
    assert_eq!(layer.n, 256);
    for i in 0..layer.n {
        let v0e = g.ctx(layer, i).v0e;
        let ptr = row_ptr(v0e & 0x7f);
        let row_byte = row_pat(usize::from(ptr - rowinterp::ROW_LO));
        assert_eq!(
            disp(layer.code(i)),
            attr_pat(row_byte & 0x7f),
            "A-ROWIDX#{i}: dispatch vs the pattern laws"
        );
    }
}

/// `head.patterns.rowPat` keeps bit 7 out of the attribute index: the same row
/// byte with and without bit 7 is the same behaviour, 128 pairs of codes.
#[test]
fn row_byte_bit7_is_inert() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let lo = g.layer("A-ROWLO").expect("A-ROWLO");
    let hi = g.layer("A-ROWHI").expect("A-ROWHI");
    assert_eq!((lo.n, hi.n), (128, 128));
    for v in 0..128 {
        assert_eq!(
            lo.code(v),
            hi.code(v),
            "v=${v:02x}: bit 7 changed the outcome"
        );
    }
}

/// Write-after-read aliases: the patch tail reads back what it has just
/// written — and the grid also witnesses the boundary of that aliasing, which
/// is where an entry-value reading of the same bit would be right instead.
#[test]
fn write_after_read_aliases() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    // `$03C8,x` is `$03C1[$12]` when `$12 = x + 7`: the bit the gate tests is
    // then a bit of the `#$60` written two instructions earlier, so the point
    // cannot increment whatever its entry `$03C1` said.
    let l1 = g.layer("C-RAW1").expect("C-RAW1");
    assert_eq!(l1.n, 36);
    let mut aliased_with_bit1 = 0;
    let mut off_alias = 0;
    for i in 0..l1.n {
        let ctx = g.ctx(l1, i);
        assert_eq!(
            ctx.y12,
            ctx.x11.wrapping_add(7),
            "C-RAW1#{i}: planted alias"
        );
        let c43 = ctx.c43.expect("swept");
        let cc1 = ctx.cc1.expect("swept");
        // `$03C8,x` is absolute-indexed into 16 bits, `$12` is an 8-bit index:
        // once `x + 7` carries out of the page the two spellings part company.
        let aliased = 0x03c8u16 + u16::from(ctx.x11) == 0x03c1u16 + u16::from(ctx.y12);
        let got = cells(Ru::Postdispatch, l1.code(i))[0];
        if aliased {
            assert_eq!(
                got, c43,
                "C-RAW1#{i}: read the entry `$03C1` where the alias still holds"
            );
            if cc1 & 0x02 != 0 {
                aliased_with_bit1 += 1;
            }
        } else {
            off_alias += 1;
            let want = if cc1 & 0x02 != 0 { c43 + 1 } else { c43 };
            assert_eq!(
                got, want,
                "C-RAW1#{i}: outside the alias the entry value decides"
            );
        }
    }
    assert!(
        aliased_with_bit1 > 0,
        "an undiscriminating witness is not a witness"
    );
    assert_eq!(
        off_alias, 6,
        "the wrapped half of the layer must stay in the golden"
    );
    // `$03E7,x` is `$03C1[$12]` when `$12 = x + $26`: the bit tested is the bit
    // of the *incremented* cell, so the entry value's bit 1 can invert.
    let l2 = g.layer("C-RAW2").expect("C-RAW2");
    assert_eq!(l2.n, 21);
    let mut inverted = 0;
    for i in 0..l2.n {
        let ctx = g.ctx(l2, i);
        assert_eq!(
            ctx.y12,
            ctx.x11.wrapping_add(0x26),
            "C-RAW2#{i}: planted alias"
        );
        assert_eq!(
            0x03e7u16 + u16::from(ctx.x11),
            0x03c1u16 + u16::from(ctx.y12),
            "C-RAW2#{i}: this layer sweeps inside the alias only"
        );
        let c43 = ctx.c43.expect("fixed by the layer");
        let e7 = ctx.ce7.expect("swept");
        let want = if e7.wrapping_add(1) & 0x02 != 0 {
            c43 + 1
        } else {
            c43
        };
        assert_eq!(
            cells(Ru::Postdispatch, l2.code(i))[0],
            want,
            "C-RAW2#{i}: bit 1 read from the entry (${e7:02x}) instead of after INC"
        );
        if e7 & 0x02 == 0 && e7.wrapping_add(1) & 0x02 != 0 {
            inverted += 1;
        }
    }
    assert!(
        inverted > 0,
        "no positive case where the entry value says the opposite"
    );
}

/// The junk fill *is* a point's memory, so a transcription error in the PRNG is
/// a numerical bug, not a cosmetic one. Pinned across languages: the producer
/// and this crate must agree on the first bytes of the stream for the seed the
/// grid uses, and planting must consume the stream in window order, restarted
/// for every point.
#[test]
fn junk_stream_is_pinned_across_languages() {
    const SEED: u32 = 6_221_067; // == JUNK_SEED == $05EED0B
    assert_eq!(SEED, JUNK_SEED);
    let mut st = SEED;
    let draws = (0..rowinterp::LO_N + rowinterp::HI_N + rowinterp::ROW_N)
        .map(|_| (mulberry32_next(&mut st) >> 24) as u8)
        .collect::<Vec<u8>>();
    let head: String = draws[..12].iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(head, "3ee5cfe44e6448530f03f1bc", "mulberry32 drift");
    // A point with no record, no style, no fill: three windows of junk.
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let ctx = double_dragon_ii::rowinterp::Ctx {
        ru: Ru::Rowinterp,
        junk: Some(SEED),
        ..Default::default()
    };
    assert_eq!(ctx.junk, Some(JUNK_SEED));
    let m = rowinterp::plant(&ctx, g.viewport());
    let scalar_cells = [0x04u16, 0x05, 0x0e, 0x0f, 0x10, 0x11, 0x12];
    let mut at = 0usize;
    for (base, n) in [
        (rowinterp::LO_LO, rowinterp::LO_N),
        (rowinterp::HI_LO, rowinterp::HI_N),
        (rowinterp::ROW_LO, rowinterp::ROW_N),
    ] {
        for i in 0..n {
            let a = base + i as u16;
            // Every byte of every window is drawn; only some are planted over
            // afterwards, which is why the stream index runs unconditionally.
            let want = draws[at];
            at += 1;
            let planted = scalar_cells.contains(&a)
                || (rowinterp::STACK_LO..rowinterp::STACK_HI).contains(&a);
            if planted {
                continue;
            }
            assert_eq!(
                m.rd(a),
                want,
                "${a:04x}: the junk stream is not consumed in window order"
            );
        }
    }
    assert_eq!(
        at,
        draws.len(),
        "the three windows consume the whole stream"
    );
}

/// The live band: replay the recorded entry state, compare against the *tape's*
/// observations, never against the producer's model.
#[test]
fn live_band_replays_against_observations() {
    let g = read_rowinterp_grid(default_rowinterp_grid_path());
    let live = read_rowinterp_live(default_rowinterp_live_path());
    assert_eq!(live.contract, LIVE_CONTRACT);
    assert_eq!(live.contract, "dd2-rowinterp-live/v1");
    assert_eq!(live.rom, g.rom, "the two goldens are not the same ROM");
    let r = double_dragon_ii::rowinterp_grid::live_replay(&live, &g.viewport());
    assert_eq!(r.points, live.rows.len());
    assert_eq!(r.points, 2_651, "distinct contexts across the three tapes");
    assert_eq!(live.calls, (310, 2_030, 311, 2_036), "judged calls");
    assert_eq!(r.dispatch_mismatch, 0, "first: {:?}", r.first);
    assert_eq!(r.cells_mismatch, 0);
    assert_eq!(r.post_pc_mismatch, 0);
    assert_eq!(r.face_bad, 0);
    // The producer's step counts are a cross-language model check only; keeping
    // the number visible means a future disagreement cannot be read as a pass.
    assert_eq!(r.steps_mismatch, 0);
    for t in &live.tapes {
        assert_eq!(t.bad_total, 0, "tape {}", t.name);
    }
    // `steps` on the rows is the producer's model; the judgement is the tape.
    let judged: usize = live
        .tapes
        .iter()
        .map(|t| t.judged.iter().sum::<usize>())
        .sum();
    assert!(
        judged >= r.points,
        "distinct contexts cannot exceed judged calls"
    );
}
