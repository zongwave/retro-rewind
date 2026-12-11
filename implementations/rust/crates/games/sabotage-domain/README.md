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
| D3 | Pure rules (score arithmetic, drop gates, hit windows) | next |
| D4 | Fixed-step tick (entity updates and collisions) | planned |
| D5 | Front-end ports (native/WASM rendering) | planned |

`sabotage-semantic` remains the behavioural oracle. `SemanticMachine::domain_snapshot()`
projects its RAM into `DomainSnapshot` without stepping the CPU or changing bus
state. The address map is documented in
`implementations/js/games/sabotage_js/docs/LAYOUT.md`.

## Snapshot shape

- scores: raw BCD pairs plus decoded decimal values;
- mode: difficulty, bomber/heli counters, RNG, thresholds;
- gun: desired/current/old angle and explosion counter;
- ground: 40 column heights;
- entities: 8 shells, 4 fliers, 8 paratroopers, 2 bombs, 14 shrapnel slots.

Raw bytes are preserved so snapshots compare exactly and remain useful for
diagnostics. The domain model does not store CPU registers, bus cycles, soft
switches, or HIRES memory.
