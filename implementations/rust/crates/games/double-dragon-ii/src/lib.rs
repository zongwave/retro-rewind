//! Double Dragon II — domain model (ADR-005 P5).
//!
//! This crate is *not* a translator. The verified JS semantic layer answers
//! "what does the original program do"; this crate answers "what are the
//! game's scenes, entities, rules and flow", expressed as readable Rust:
//!
//! ```text
//! Game::tick()
//!     ├── input      (pad bits, tape-compatible; R-PAD-1 landed)
//!     ├── motion     (24-bit positions; R-MOVE-1 landed as a stateful step
//!     │               driven by caller-supplied moves — dispatch not modelled)
//!     ├── attribute  (write face onto $0043 routing / $030F angle; R-FACE-1
//!     │               landed as a stateful field pair driven by caller-supplied
//!     │               handler executions — which handler, and when, not modelled)
//!     ├── player     (slot 0: world position, state class)
//!     ├── entities   (slots 1..6: occupancy, positions, state classes)
//!     ├── scripts    (stage spawn/prop tables — TBD per evidence)
//!     ├── collision  (hit/throw rules — TBD)
//!     ├── camera     (world<->viewport scroll — TBD)
//!     └── render state (consumed by machine crates, not here)
//! ```
//!
//! Verification contract: every rule landed here must reproduce the
//! `dd2-trace` goldens (v1/v2/v3, see `specs/gamediff/README.md`) produced by
//! the zero-ROM JS runtime. No golden, no rule. No ROM at runtime, ever.
//!
//! A second, narrower channel backs the motion law: `dd2-kernel-grid/v1`
//! ([`kernel_grid`]) executes the original routine on the plain 6502 interpreter
//! over the *entire* input domain and this crate re-diffs against it, so the
//! numeric law is total rather than sampled. The two channels are separate
//! evidence and are cited separately in `specs/gamediff/README.md`.
//!
//! A third channel covers a *predicate* routine and stays machine-level on
//! purpose: `dd2-predicate-grid/v1` ([`predicate_grid`]) executes `$B35A` over
//! all 65,536 ring differences and [`ring16`] re-diffs it — but the 4 in that
//! threshold is machine-level filter semantics, so the law gets no `R-*` name
//! and never reaches `Game::tick()` (see the P5b37 ruling quoted in [`ring16`]).
//!
//! A fifth channel covers the *distance gate* and stays machine-level as well:
//! `dd2-gate-grid/v1` ([`gate_grid`]) executes `$B210` — the gate whose three
//! signed comparisons P5b34 read statically — over its collapsible input domain
//! and [`gate`] re-diffs it. Its verdict is filter semantics again, so it gets
//! no `R-*` name and no path into `Game::tick()` either.
//!
//! A fourth channel covers a *state* predicate and stays machine-level too:
//! `dd2-state-predicate-grid/v1` ([`state_pred_grid`]) executes `$B394` — the
//! six-field gate that, per P5b37's funnel reading, rejects far more candidate
//! object pairs than the distance gate does — and [`state_pred`] re-diffs it.
//! Its domain is 2^48, so the channel proves per-field totality times a sampled
//! conjunction rather than an enumeration, and none of the six bytes has any
//! evidenced meaning yet, so this law gets no `R-*` name either.
//!
//! A sixth channel covers the record domain's *loader* and stays machine-level
//! as well: `dd2-record-grid/v1` ([`record_grid`]) executes `$B3D8..$B4D1` — the
//! two-level indirection that picks a record row and copies its eight bytes into
//! twelve zero-page cells, which P5c6/P5c7 read statically — point by point over
//! stratified domains, and [`record`] re-diffs it. The loader has no evidenced
//! game meaning yet (who calls it, what the eight columns mean and which entity a
//! group number is all stay open), so it gets no `R-*` name and no path into
//! `Game::tick()` either.
//!
//! Landed rules: **R-PAD-1** (input edge latch, [`PadLatch`]), **R-MOVE-1**
//! (motion kernel displacement, [`motion`]; its constants — table, coefficients,
//! quadrant arms and the 24-bit write-back arithmetic — are machine-checked over
//! all 65,536 input pairs by [`kernel_grid`]), and **R-FACE-1** (what one
//! attribute-vector handler execution contributes to the motion layer's routing
//! byte and polar angle, [`mlayer`]).
//! The distance parameter now has its own rule too — **R-DIST-1**, the carrier of
//! the byte, not its schedule: one cell per slot that only a handed-over write
//! event changes and that a kernel call reads without consuming ([`distcell`]).
//!
//! R-MOVE-1 reaches [`Game::tick`] as the **motion phase** ([`motion::MotionTable`]):
//! the model owns each slot's 24-bit position accumulator and hands over one
//! axis-write-back at a time, so "the thing moved" is model state rather than a
//! caller's arithmetic. It still owns *no* dispatch decision — moves arrive as
//! [`motion::Move`] events through [`Game::request_move`], because when a slot is
//! dispatched and who loads its distance is R-MOVE-2 and has no golden (see the
//! v3 contract's limitation 5 and [`Game::tick`]'s TODO list). Wiring the rule
//! without that boundary would have meant inventing a scheduler.
//!
//! R-DIST-1 reaches [`Game::tick`] as the **distance phase** ([`distcell::DistanceCells`]):
//! the model owns the parameter byte, so "the parameter is still 4 and the kernel has
//! now read it sixteen times" is model state rather than a caller's note. The
//! parameter's *timing* stays the caller's — which frame, which station, which value —
//! so writes arrive as [`distcell::DistEvent`] events and kernel reads as
//! [`distcell::DistEvent::KernelRead`]. The phase deliberately does not feed
//! [`Game::request_move`]: with no on-disk write channel for the angle, feeding only
//! `d` would make `(theta, d)` look paired, which P5b73 §1 measured and refuted.
//!
//! A seventh channel covers the *enable gate* and stays machine-level like the
//! three, fourth, fifth and sixth ones: `dd2-hitgate-grid/v1`
//! ([`hitgate_grid`]) executes `$B14B..$B20F` — the gate that decides, for one
//! `(slot $19, slot $1A)` pair, whether the hit record may be written and which
//! of three bits of `$04` it sets on the way out — over stratified domains
//! totalling 134,672 points, and [`hitgate`] re-diffs it point by point, paths
//! included; `dd2-hitgate-live/v1` carries the 2,242 distinct entry contexts
//! behind the 8,887 calls of the three real tapes, and the test crate replays
//! those contexts through [`hitgate`] against the *tape's* observed exit rather
//! than against the producer's counters. Which record column consumes bit 0, 1 or 2 and
//! which slot "the player" is for the enemy-side arms stay unevidenced (P5b35
//! §6), so this law gets no `R-*` name and no path into [`Game::tick`] either.
//!
//! An eighth channel covers the two stations *downstream* of that enable gate
//! and stays machine-level like the others: `dd2-postgate-grid/v1`
//! ([`postgate_grid`]) executes `slot_presence_mask_apply` (`$AD9B..$ADC5`) and
//! `dual_slot_emit_stage` (`$ADC6..$AE20`) over stratified domains totalling
//! 134,652 points, and [`postgate`] re-diffs both point by point, node paths
//! included; `dd2-postgate-live/v1` carries the 227 distinct entry contexts
//! behind the 1,896 calls the three real tapes make, and the test crate replays
//! them through [`postgate`] against the *tape's* observed exits. Two readings
//! the machine settled here: the side gate masks only slot numbers `<= 1`
//! (opposite to the idiom header, which is left untouched), and because
//! `$94 & $62 == 0` a point where both legs run annihilates `$04` to zero.
//! Neither routine has an evidenced game meaning yet — who sets `$04`/`$05`,
//! what the three bits are for and what the emitted record row feeds are all
//! open — so neither gets an `R-*` name and neither reaches [`Game::tick`].
//!
//! A ninth channel covers the *record-row interpreter* — the head that turns a
//! row pointer into an attribute-vector address — and stays machine-level like
//! the third through eighth: `dd2-rowinterp-grid/v1` ([`rowinterp_grid`])
//! executes `$AE21..$AE37` plus `$AE66..$AE76` (both heads, ending at the first
//! `jmpi ($002B)`) and `$AE38..$AE65` (the patch tail) over stratified domains
//! totalling 2,898 points, and [`rowinterp`] re-diffs each point's exit class,
//! step count, dispatch target, destination cells *and node path*;
//! `dd2-rowinterp-live/v1` carries the 2,651 distinct entry contexts the three
//! real tapes judge (310 dispatch-head, 2,030 attribute-vector and 311 patch-tail
//! calls, out of 2,036 hits on the attribute vector's four external sites), each
//! replayed against the *tape's* observed dispatch target, cells and `rts`
//! target. Two structural facts belong to this channel: `$AE38` has no literal
//! `jsr`/`jmp` target anywhere in the PRG — the
//! patch tail is reached only by returning from `$AE35`'s `jsr`, and what the
//! tail returns *through* is the loader arm's own return address, so a
//! `rts`-target check is also a check on the caller; and the four arithmetic
//! columns of the tail are indexed by an X register that `LDX $11` latches, so
//! at `x = $C7` the tail rewrites `$11` itself through `$4A,x` and still patches
//! the cells of `$C7`. What the 18 attribute targets do, which entity a row
//! describes and who may enter the patch tail all stay unevidenced, so this
//! channel gets no `R-*` name and no path into [`Game::tick`] either. The JS
//! layer owns call attribution and event pairing; this crate owns only the
//! machine-level semantics it can replay, and neither backs the other.
//!
//! The tenth machine-level channel ([`advtail`], [`advtail_grid`]) is the record
//! stream's *advance tail* `$B139` together with the re-dispatch head `$AE66` it
//! jumps into, plus the two flag stubs `$B147`/`$B149` that sit in the same
//! proven span. The golden replays 1510 planted contexts on a plain 6502
//! interpreter and 1695 real hops plus 552 stub entries off three call tapes; the
//! rule it pins is `post = pre + adv` with the high byte taking only the low
//! byte's carry, then an index of `(head << 1) & $FF` into the 18-entry
//! little-endian table at `$AE79`. Two facts from this batch belong to the record:
//! the stream pointer never leaves the cartridge window on a real tape, so the
//! row-head byte has to be read through the tape's own MMC3 mapping (the identity
//! mapping is what the committed viewport can replay, and anything else is
//! refused, not guessed); and the stubs, which have **no** literal `jsr`/`jmp`
//! target in the whole PRG, are entered 552 times through three relative branches
//! inside the proven enable gate — "no literal target" is a statement about the
//! disassembly, never about reachability. What a record row means, who picks the
//! advance value and when the tail runs at all stay unevidenced: the dispatch
//! timing is still a candidate model and R-MOVE-2 remains unnamed, so this channel
//! gets no `R-*` name and no path into [`Game::tick`]. A clean replay here is
//! **not** evidence that this crate can reproduce walking or sliding.
//!
//! The eleventh machine-level channel ([`rowhandler`], [`rowhandler_grid`]) is what
//! the re-dispatch head's `jmpi` actually lands *in*: the eight members of the
//! 18-entry attribute-vector table `$AE79` that make up the motion layer's write
//! side (`k = 0, 5, 6, 12, 13, 14, 15, 16` — selected by a predicate re-derived
//! from ROM, not by a hand-picked list). `dd2-rowhandler-grid/v1` runs 14,380
//! planted contexts through a plain 6502 interpreter over 75 layers and
//! [`rowhandler`] re-diffs each one; `dd2-rowhandler-live/v1` replays the 1,024
//! handler entries the three real tapes judge, including the row-head byte the
//! model has to *produce* out of the cartridge viewport because `($29)` never sat
//! in RAM on any tape. Two structural facts: only `k0`'s single `rts` ends the
//! stream — every other member jumps back into the tenth channel's `$B139`, so the
//! record stream is driven by the handlers themselves and not by a scheduler — and
//! the written value of four of the eight members is decidable from the planted
//! memory alone (`$40`/`$C0` by a sign bit, a 16-bit no-borrow flag, an XOR's sign
//! leg). Membership also stops the batch at a clean seam: `k1..k4` do arithmetic on
//! other entity arrays and the ten `jsr` members leave their own bodies, so all
//! fourteen stay outside this channel. Who routes a slot onto a member and what the
//! written byte means as a game object remain unevidenced, so this channel gets no
//! `R-*` name and no path into [`Game::tick`], and a clean replay here is again
//! **not** evidence that this crate can reproduce walking or sliding.
//!
//! The **twelfth** step is the first one taken *out* of that machine-level list:
//! [`mlayer`] lands **R-FACE-1**, which says what one execution of those eleven
//! channel's members contributes to the two motion-layer fields — `$0043+s` and
//! `$030F+s` — and what it merely writes elsewhere (`$2B`, the zero-page bytes a
//! `$43,x` wrap lands on, an angle index past slot 6). It is the same evidence,
//! re-read for a different question: the eleventh channel proves the machine
//! semantics of one execution, this module proves the **domain projection** of it
//! (which store is a field, on which slot, what is only accounted), and the
//! differential in `tests/model_vs_trace.rs` compares against the golden's
//! *machine* store word on the 1,024 handler entries of the three battle tapes.
//! The boundary is the same one R-MOVE-1 sits behind: which member runs, for
//! which slot, on which frame stays with the caller
//! ([`Game::request_attr_run`]), the angle is **not** wired into
//! [`Game::request_move`], and the phase invents no schedule. What is *not*
//! thereby claimed: that the model owns those two bytes (one leg measures the
//! writes it does not see), and anything about walking or sliding.
//!
//! The **thirteenth** channel is an *external account* rather than another machine
//! grid: [`dispatch_channel`] reads the forensic line's decision channel
//! (`dd2-dispatch-decision/v1`, their P5b96) on `tape_play1` — one row per scan-gate
//! read, carrying the gate byte, the routing index, the handler it landed on and the
//! kernel entry that came out, with **five** frame numbers per decision. Because that
//! band is also this crate's band 0, [`golden_audit::kernel_channel_join`] can line
//! the two collectors up: 1,623 kernel entries on both sides, and slot / entry frame /
//! angle / distance agree on every one. Treat that as an identity check on *both*
//! pipelines, never as a second observation of the machine — both channels record the
//! same runtime. Two calibres are pinned so they cannot be conflated: the frame field
//! another channel may compare kernel events by is `kf` (their §1), and this crate's
//! own straddle counts the pair the `rd` hook sits on, so its counterpart is `jf`
//! (22), not the gate-read frame (35). No field of this channel is a rule input: a
//! handler name stays a label, `meta.mSet` is pinned as a *band* reading (their three
//! bands give three sets, intersection `{0, 1, 2, 27}`), and no `R-*` name or phase in
//! [`Game::tick`] comes out of it.
//!
//! The **fourteenth** channel is the forensic line's distance channel with the
//! calling station attached (`dd2-dist7-channel/v2`, their P5b98), read on three
//! bands by [`kernel_callers`]. Its only new field is the one register row `D-9`
//! asked for: every kernel row now names its level-zero caller, so the census that
//! until now could only be *cited* — 1,623 kernel entries on band 0 behind six
//! calling stations, `721/612/113/90/64/20` inside the published window, and 132 of
//! the 1,623 called from outside the handler body the scan landed on — is a
//! recomputation from a pinned file. Two readings ship with their rival definition
//! counted next to them, because the definition is what was disputed: writes that
//! never reach any kernel entry (`64/60/46` over the three bands), and reuse peaks
//! counted per *write* rather than per consecutive run. `tape_advL4` and
//! `tape_fuzz_long` carry no golden here, so they witness the caller set and those
//! two write readings and nothing else. No field of this channel reaches
//! [`Game::tick`]: no `R-*` name comes out of it, and a routine label stays a label.
//!
//! Verification plumbing, **not** a rule channel: [`golden_audit`] pins the
//! *identity* of every golden this crate reads — the path helpers in the
//! modules above are the inventory, `golden-manifest.sha256.txt` records
//! sha256 + byte count + one sentence on what each file is being used to prove,
//! and `tests/golden_audit.rs` re-computes it. Files that sit next to the
//! golden but that no reader here opens are registered as `unconsumed` (seen,
//! not pinned), so they cannot join a differential unnoticed. This adds no
//! `R-*` name, no phase in [`Game::tick`] and no new sampling: a pin says the
//! bytes diffed today are the bytes somebody reviewed, and says nothing about
//! whether the recording is faithful — that claim stays with the JS producer's
//! evidence documents.
//!
//! The inventory itself used to be a handwritten list, which P5c16 registered as
//! its own open gap: a 25th path helper aimed outside the audited directory
//! would have joined no list and tripped no test. [`golden_audit::census`]
//! removes that seam — the test crate embeds every module `lib.rs` declares with
//! `include_str!`, so the set of zero-argument `pub fn …() -> PathBuf` helpers is
//! read out of the sources at compile time and must equal [`CHANNELS`](golden_audit::CHANNELS),
//! and the snapshot must in turn equal `lib.rs`'s own module list (a module is
//! compiled only if `lib.rs` names it, so that side cannot drift silently). A new
//! reader is now *found* rather than remembered, in either direction: an
//! unregistered helper and a channel whose helper has vanished are both findings.
//! Same boundary as the pins — plumbing, no `R-*` name, no phase, no sampling.
//!
//! The distance parameter's life is wider than the one rule this crate models, and
//! P5c24 wrote that down instead of letting it stay implicit:
//! [`golden_audit::PARAM_LIFECYCLE_ROWS`](golden_audit::PARAM_LIFECYCLE_ROWS)
//! registers every in-band behaviour the forensic line pinned for that parameter —
//! the table-driven load, the re-load inside one residency, the clears, the two
//! halving machines — each with the tape and frame window it was read on, and each
//! marked modelled or open. [`golden_audit::param_api_findings`] and
//! [`golden_audit::decay_vocabulary_findings`] keep the sources from closing a row
//! behind the table's back. Still plumbing: no `R-*` name, no phase, no sampling.
//!
//! Uncertainty policy: addresses/semantics are only asserted where the JS
//! idiom layer or the battle-tested bot reader provides evidence; anything
//! else stays `TODO(evidence)` — never guessed into existence.

pub mod advtail;
pub mod advtail_grid;
pub mod angletable;
pub mod bandprovenance;
pub mod bf_branch;
pub mod dispatch_channel;
pub mod distcell;
pub mod domain;
pub mod e0_channel;
pub mod game;
pub mod gate;
pub mod gate_grid;
pub mod golden_audit;
pub mod hitgate;
pub mod hitgate_grid;
pub mod hookzero;
pub mod idiomshell;
pub mod kernel_callers;
pub mod kernel_grid;
pub mod mlayer;
pub mod motion;
pub mod nest;
pub mod nest_grid;
pub mod param;
pub mod postgate;
pub mod postgate_grid;
pub mod predicate_grid;
pub mod prgimage;
pub mod record;
pub mod record_grid;
pub mod ring16;
pub mod rowhandler;
pub mod rowhandler_grid;
pub mod rowinterp;
pub mod rowinterp_grid;
pub mod state_pred;
pub mod state_pred_grid;
pub mod trace;
pub mod trace_lineage;

pub use domain::{EntityTable, Pad, PadLatch, SceneMode, Slot, SlotState, WorldPos};
pub use game::Game;
pub use gate::{
    evaluate, leg_delta, leg_threshold, leg_verdict, leg_verdicts, magnitude, verdict, Code, Gate,
    Leg, Stations, INPUT_BYTES, LEGS, SEG_BITS,
};
pub use gate_grid::{GateGrid, GateLive};
pub use golden_audit::{
    active_overrides, audit as audit_golden, audit_live as audit_golden_live, audited_dirs,
    census as census_golden_readers, consumed_relative_paths, declared_modules,
    default_manifest_path, hash_file, helper_for, path_helpers, probe_world, repo_relative,
    resolve as resolve_golden_helper, sha256_hex, strip_comments_and_literals, tapes_dir,
    CensusFinding, Channel, Entry, Finding as GoldenFinding, Kind as GoldenKind,
    Manifest as GoldenManifest, SourceFile, World as GoldenWorld, AUDITED_EXTENSIONS,
    AUDITOR_MODULE, AUDITOR_PATH_HELPERS, CHANNELS as GOLDEN_CHANNELS,
    HEADER as GOLDEN_MANIFEST_HEADER, OVERRIDE_ENV_VARS as GOLDEN_OVERRIDE_ENV_VARS,
};
// `gate` already owns the short names `Gate` and `Exit` at crate root, so the
// seventh channel's types travel under prefixed aliases rather than shadowing
// the distance gate's.
pub use hitgate::{
    judge as judge_hitgate, Exit as HitgateExit, Gate as HitgateGate, Verdict as HitgateVerdict,
    SAME_KIND_REFUSES,
};
pub use hitgate_grid::{
    default_hitgate_grid_path, default_hitgate_live_path, read_hitgate_grid, read_hitgate_live,
    Layer as HitgateLayer, Live as HitgateLive, Replay as HitgateReplay,
};
pub use kernel_grid::{Arm, GridRow, Head, KernelGrid};
pub use mlayer::{
    Applied, AttrEvent, Effect, FaceCounts, Field as MotionField, FieldWrite as MotionFieldWrite,
    MotionLayer, OffField, ANGLE_BAND_TOP as MLAYER_ANGLE_BAND_TOP,
    ANGLE_BASE as MLAYER_ANGLE_BASE, DISTANCE_BASE as MLAYER_DISTANCE_BASE,
    ROUTE_BASE as MLAYER_ROUTE_BASE, SCALAR_NEIGHBOURS as MLAYER_SCALAR_NEIGHBOURS,
    SCRATCH_2B as MLAYER_SCRATCH_2B, SLOT_COUNT as MLAYER_SLOT_COUNT,
};
pub use motion::{
    arm_sign, displacement, Axis, Coord24, MotionCounts, MotionDelta, MotionTable, Move,
    Position24, Step, WriteBack, SINE_TABLE,
};
pub use param::{HandlerBlock, ParamArm, ParamLoad};
pub use postgate::{
    annihilated, arm_of, face_allowed, plant as plant_postgate, presence as presence_law,
    presence_code, side_gate_allows, stage as stage_law, stage_code, Ctx as PostgateCtx,
    Mem as PostgateMem, Presence as PostgatePresence, Stage as PostgateStage, StageExit,
};
pub use postgate_grid::{
    default_postgate_grid_path, default_postgate_live_path, read_postgate_grid, read_postgate_live,
    replay as replay_postgate, Grid as PostgateGrid, Layer as PostgateLayer, Live as PostgateLive,
    LiveRow as PostgateLiveRow, Replay as PostgateReplay,
};
pub use record::{
    alias_cell, index_of, load, resolve, sext_add, Addr, Load, Outcome, Raw, CELLS, ENTRY_FULL,
    ENTRY_LOADER, EXIT_EMPTY, EXIT_LOADED, SENTINEL, SPAN_HI, SPAN_LO, TAB,
};
pub use record_grid::{
    default_record_domain_path, default_record_grid_path, read_record_grid, Class,
    Head as RecordGridHead, RecordGrid, Spec as RecordSpec,
};
// The ninth channel's short names would collide with the distance gate's
// (`Exit`, `Head`, `Outcome`) and with the seventh's `face_allowed`, so they
// travel under prefixed aliases.
pub use advtail::{
    advance as advtail_advance, code as advtail_code, code_width as advtail_code_width,
    hop as advtail_hop, plant as advtail_plant, run as run_advtail, stub as advtail_stub,
    Ctx as AdvtailCtx, Mem as AdvtailMem, Out as AdvtailOut, Rom as AdvtailRom,
    Unit as AdvtailUnit, DISP as ADVTAIL_DISP, JMPI as ADVTAIL_JMPI, ST1 as ADVTAIL_ST1,
    ST2 as ADVTAIL_ST2, TAIL as ADVTAIL_TAIL, TBL as ADVTAIL_TBL, TBL_N as ADVTAIL_TBL_N,
};
pub use advtail_grid::{
    default_advtail_grid_path, default_advtail_live_path, live_replay as replay_advtail_live,
    read_advtail_grid, read_advtail_live, replay as replay_advtail, Band as AdvtailBand,
    Consts as AdvtailConsts, Grid as AdvtailGrid, Law as AdvtailLaw, Layer as AdvtailLayer,
    Live as AdvtailLive, LiveReplay as AdvtailLiveReplay, LiveRow as AdvtailLiveRow,
    LiveStub as AdvtailLiveStub, Replay as AdvtailReplay, FLAG_BITS as ADVTAIL_FLAG_BITS,
    HOP_FIELDS as ADVTAIL_HOP_FIELDS, INP_FIELDS as ADVTAIL_INP_FIELDS,
    PG_IDENTITY as ADVTAIL_PG_IDENTITY, STUB_FIELDS as ADVTAIL_STUB_FIELDS,
};
pub use ring16::{
    abs_ring_delta16, beyond_threshold, ring_delta16, u16_from_le, RingPredicate, THRESHOLD,
};
// The eleventh channel's short names (`Ctx`, `Mem`, `Out`, `Rom`, `Grid`, `Live`,
// `Layer`, `Replay`, `TBL`) are already taken by the ninth and tenth channels at
// crate root, so everything here travels under a `Rowhandler*` alias.
pub use rowhandler::{
    code as rowhandler_code, plant as plant_rowhandler, plant_eff as plant_rowhandler_eff,
    run as run_rowhandler, stack_slot as rowhandler_stack_slot, store_law as rowhandler_store_law,
    win_pat as rowhandler_win_pat, zp_alias as rowhandler_zp_alias, Ctx as RowhandlerCtx,
    Mem as RowhandlerMem, Member as RowhandlerMember, Out as RowhandlerOut, Rom as RowhandlerRom,
    Store as RowhandlerStore, ADVANCE as ROWHANDLER_ADVANCE, ALIAS_CELLS as ROWHANDLER_ALIAS_CELLS,
    CODE_W as ROWHANDLER_CODE_W, CV_SLOTS as ROWHANDLER_CV_SLOTS, FAM_LO as ROWHANDLER_FAM_LO,
    MOTION_ABS as ROWHANDLER_MOTION_ABS, PATCH_TAIL as ROWHANDLER_PATCH_TAIL,
    PG_IDENTITY as ROWHANDLER_PG_IDENTITY, PUBLIC_TAIL as ROWHANDLER_PUBLIC_TAIL,
    TBL as ROWHANDLER_TBL, TBL_N as ROWHANDLER_TBL_N, WIN_N as ROWHANDLER_WIN_N,
};
pub use rowhandler_grid::{
    decode_inp as decode_rowhandler_inp, default_grid_path as default_rowhandler_grid_path,
    default_live_path as default_rowhandler_live_path, live_replay as replay_rowhandler_live,
    read_grid as read_rowhandler_grid, read_live as read_rowhandler_live,
    replay as replay_rowhandler, Band as RowhandlerBand, Consts as RowhandlerConsts,
    Grid as RowhandlerGrid, Layer as RowhandlerLayer, LayerHead as RowhandlerLayerHead,
    Live as RowhandlerLive, LiveReplay as RowhandlerLiveReplay, LiveRow as RowhandlerLiveRow,
    LiveUnit as RowhandlerLiveUnit, Obs as RowhandlerObs, Replay as RowhandlerReplay,
    Sum as RowhandlerSum, Unit as RowhandlerUnit,
};
pub use rowinterp::{
    cells as rowinterp_cells, face_allowed as rowinterp_face_allowed, plant as plant_rowinterp,
    planted_x11, postdispatch as postdispatch_law, rowinterp as rowinterp_head_law,
    run as run_rowinterp, write_face as rowinterp_write_face, Ctx as RowinterpCtx,
    Exit as RowinterpExit, Head as RowinterpHead, Mem as RowinterpMem, Outcome as RowinterpOutcome,
    Ru as RowinterpStation, ATTRJMPI_ENTRY, ATTRJMPI_NODES, ATTRJMPI_NODE_STEPS, DISP_PC,
    JUNK_SEED, POSTDISPATCH_ENTRY, POSTDISPATCH_NODES, POSTDISPATCH_NODE_STEPS, PTAB, RET,
    ROWINTERP_ENTRY, ROWINTERP_NODES, ROWINTERP_NODE_STEPS, ROW_PTR_MAX, TBL,
};
pub use rowinterp_grid::{
    default_rowinterp_grid_path, default_rowinterp_live_path, live_replay as replay_rowinterp_live,
    read_rowinterp_grid, read_rowinterp_live, replay as replay_rowinterp, Grid as RowinterpGrid,
    Layer as RowinterpLayer, Live as RowinterpLive, LiveReplay as RowinterpLiveReplay,
    LiveRow as RowinterpLiveRow, Replay as RowinterpReplay,
};
pub use state_pred::{Decider, Decision, SlotFields, FIELD_ADDRS};
