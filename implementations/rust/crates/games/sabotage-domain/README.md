# sabotage-domain

Machine-independent Sabotage (Apple II, 1981) domain model.

This crate has **no dependency** on `apple2-machine`, `mos6502-core`, or any
ROM image. It is the destination for game state and rules that should survive
without an Apple II emulator.

## Status

| Stage | Scope | State |
|---|---|---|
| D1 | Snapshot protocol (`DomainSnapshot`, entity records, BCD scores, 8.8 fixed point) | done |
| D2 | Read-only mirror (`GameState::from_snapshot`, queries, ground/landing helpers) | done |
| D3 | Pure rules (`rules.rs`: score arithmetic, drop gates, turret, hit windows) | done |
| D4 | Fixed-step tick (entity updates and collisions) | in progress: flier slice (`$628A`), bomb motion slice (`$69D6`), para motion slice (`$4ABE`), shrapnel spawn slice (`$510E`) |
| D5 | Front-end ports (native/WASM rendering) | planned |

`sabotage-semantic` remains the behavioural oracle. `SemanticMachine::domain_snapshot()`
projects its RAM into `DomainSnapshot` without stepping the CPU or changing bus
state. The address map is documented in
`implementations/js/games/sabotage_js/docs/LAYOUT.md`.

`rules.rs` is pure: it takes values/records, never `apple2-machine`. Every
function cites the compatibility routine it mirrors, and
`sabotage-semantic/src/domain_rules_tests.rs` runs that routine from a
controlled entry state and compares the observable result with the pure
function (BCD score add/subtract, para/bomb/flier gates, turret turn and
keyboard adjust, para-pair and shell hit windows).

D4 adds `updates.rs` (per-frame entity state transitions) and `clock.rs`
(the fixed-step `tick`). The migrated subsystems are the flier update
(`$628A`: 7-pixel tile wrap, retirement window, bomber/helicopter recount)
and the bomb motion slice (`$69D6`: single-tile 7-pixel wrap, velocity-index
step with the pre-increment `bomb_dy` latch, `$6CD7` recount; detonation and
the shrapnel tail are pending their own slice), and the para motion slice
(`$4ABE`: unconditional old-field mirroring, chute +1 row vs free-fall /
countdown +3 rows, the u8 `$80`→`$7F` countdown flip that reads as an open
chute; landing resolution against `stop_row[ground]` and the `add_shrapnel`
tail are pending the shrapnel-spawn slice). `spawn.rs` adds the shrapnel
spawn allocator (`$510E`: the RNG LCG with its live carry chain, the
14-slot scan with wrap and probe budget, the `$520D` CPY carry that makes
the type-4 y-velocity negate by +2 instead of +1, and the untouched `old_*`
mirrors); the para landing and bomb-detonation slices call it. Rendering
side effects stay out of the domain contract, and
`sabotage-semantic/src/domain_flier_tests.rs` / `domain_bomb_tests.rs` /
`domain_para_tests.rs` / `domain_shrapnel_tests.rs` diff the entity state and
the counters against the routines frame by frame. Remaining subsystems land
as further diffed slices; see `docs/sabotage-domain-evaluation.md`.

## Snapshot shape

- scores: raw BCD pairs plus decoded decimal values;
- mode: difficulty, bomber/heli counters, RNG, thresholds;
- gun: desired/current/old angle and explosion counter;
- ground: 40 column heights;
- entities: 8 shells, 4 fliers, 8 paratroopers, 2 bombs, 14 shrapnel slots.

Raw bytes are preserved so snapshots compare exactly and remain useful for
diagnostics. The domain model does not store CPU registers, bus cycles, soft
switches, or HIRES memory.
