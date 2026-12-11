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
| D4 | Fixed-step tick (entity updates and collisions) | in progress: flier slice (`$628A`) |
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
(the fixed-step `tick`). The first migrated subsystem is the flier update
(`$628A`: 7-pixel tile wrap, retirement window, bomber/helicopter recount);
rendering side effects stay out of the domain contract, and
`sabotage-semantic/src/domain_flier_tests.rs` diffs the entity state and the
two counters against the routine frame by frame. Remaining subsystems land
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
