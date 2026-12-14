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
| D4 | Fixed-step tick (entity updates and collisions) | in progress: flier slice (`$628A`), bomb motion slice (`$69D6`), para motion slice (`$4ABE`), shrapnel spawn slice (`$510E`), para landing slice (`$4B0D` + landing branch), shell motion slice (`$5EAC`), saboteur walk slice (`$58F8`), shrapnel motion slice (`$52EE`), para-drop gate slice (`$441C` + `$454D`), bomb-drop gate slice (`$6928`), flier-create gate slice (`$619A`), bomb-detonation tail (`$6A61`), fire tail (`$5DEA`), gun-timer tail (`$41E8`), frame head (`$40B4`), turret/paddle/button input (`$416C`, `$4212`, `$423F`), shrapnel and shell hit tails (`$52EE`/`$5491`/`$5552`, `$5EAC` tails), restart and late entry (`$4044`/`$40DD`), sound pair and player (`$6CD5`/`$6CD6`, `$6C5C`) |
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
the shrapnel tail are pending their own slice), and the para slice
(`$4ABE`: unconditional old-field mirroring, chute +1 row vs free-fall /
countdown +3 rows, the u8 `$80`→`$7F` countdown flip that reads as an open
chute; the landing branch arbitrates `stop_row[ground]` strictly below the
post-motion `y`, clears `status`/`old_status` without clamping `y` (the stop
row only reaches the `$7D` draw latch), raises the ground on a SafeLanding
and runs the collateral branch — which falls through into NoCollateral, so a
damaged column spawns two bursts and scores 4 while an undamaged or
protected column (16/21) spawns one and scores 2 — through the
`explode_para` tail and `increase_score`, whose delta-lo XOR into the RNG
low byte orders the two chains observably). `spawn.rs` adds the shrapnel
spawn allocator (`$510E`: the RNG LCG with its live carry chain, the
14-slot scan with wrap and probe budget, the `$520D` CPY carry that makes
the type-4 y-velocity negate by +2 instead of +1, and the untouched `old_*`
mirrors); the para landing slice calls it and the bomb-detonation slice
will. The landing branch consumes shared state through `ParaWorld` (ground
table, shrapnel pool, BCD score, RNG, `$52E5` scan cursor); the snapshot
carries the cursor as `shrapnel_cursor`. The shell slice (`$5EAC`) latches
the velocity once per shell — the stored `dx`/`dy` vector, or the `$60B8`
gun-angle table (`SHELL_DELTA_TABLE`, 53 interleaved 8.8 entries) when
`is_steerable` (`$60AD`, exported in the snapshot) is set — then runs the
12/8-step budget, integrates `x += dx` / `y -= dy` with 16-bit wrapping,
retires at `x_hi == 0` / `y_hi >= $BE` keeping the pre-motion record
position, and writes the record back only on survival; the per-step screen
probe that retires shells on para/bomb/flier hits reads HIRES and stays out
of the domain model (the hit windows live in `rules.rs`). The saboteur slice
(`$58F8`) is the walk state machine: detection (single-column checks plus the
two 15-byte sums that skip their boundary column), the para/flier busy-scan
deferral, the arming frame that runs a full column cycle, the explode-at-
boundary branch (`$42E8 <- $FF`), the column setup (neighbour raise, column
dig, the four y-move modes — the DEC-flag BEQ makes mode 1 reachable when the
dug column would vanish) and the walk step (y-move tables indexed by the
countdown's old value minus one, the side-1 carry at `x_lo == 7`, the side-2
borrow at `x_lo == 0`, and the two-rows-per-frame MoveDown phase). The scan's
out-of-table wrap stays out: the domain panics on it as an out-of-contract
canary. `helicopter_count` (`$6429`) joined the snapshot with this slice —
the busy scan reads it — and the tick runs `check_sabotage` first, mirroring
the machine's main-loop order, so the walk sees the previous frame's ground,
para records and counters. The shrapnel motion slice (`$52EE`) advances
the fourteen fragments: every slot steps the RNG LCG first — the live carry
chain gives slot 0 an extra carry entering the loop (`SHRAPNEL_RNG_STEP`
= `$39CB`, plus one for slot 0; the other thirteen step by the bare
constant), and the step runs regardless of status because the fizzle test
consumes the updated low byte — then the old-field mirrors sync
unconditionally, `status == 0` skips the motion, and live fragments
integrate x with the `$38` sub-column wrap (a bit-7 sum wraps by adding
`$38` and decrementing the column, an in-range sum at or past the
threshold wraps by subtracting and incrementing; a sum of exactly zero
does not borrow), retire at `x_column == 0` or at/past `$26` before any
gravity, fizzle out on `(rng_lo & $1F) == 0` after the column retirement
but still before the y motion, then fall under gravity (`y_velocity += 2`,
`y += y_velocity >> 3` with the sign bit replicated — floor division, so
`$FE` steps to `$FF`, i.e. −1) and retire at `y >= $BE` unconditionally or,
while the gun timer (`$42E8`) is clear, at `status >= 3 && y >= $96`. A
retired fragment only loses its status — position, velocities, color and
mirrors keep their values. The per-step screen probe and the para/flier hit
tests read HIRES and sprite masks and never write the fragment record, so
they stay out of the domain (the hit rules land in `rules.rs`, as with the
shells). The tick runs the slice last in the frame, mirroring `do_updates`:
fragments `update_paras` spawned this frame get their first motion here on
the RNG the spawn left behind, and the gun timer ExplodeGun wrote earlier in
the frame gates the ground line. An all-dead frame is not a no-op — it
still steps the RNG fourteen times (`0x0000` → `0x291B`). The para-drop gate
slice (`$441C` + `$454D`) decides each gate frame whether a paratrooper drops
and where: the guard (`$5B28` sabotage side, `$42D9` delay counter, `$42DA`
bomber mode) stops the routine before the lane census; the census marks every
live para's ground column; each live flier projects a drop plan — the
direction bit (old_status bit 1), the span clamped at zero and capped at
`$27` around its column, the row index from `FLIER_ROWS[wave_counter] −
old_y` walked down in `$0E` steps (the 14-pixel grid keeps the difference
even — an odd gap would spin the machine forever, so the domain panics as an
out-of-contract canary), and the drop column (old column +1 rightward, +2
leftward). The selection loop visits the four slots from `rng_lo & $1F` mod 4,
rotating the RNG high byte once per slot — the machine's `$44D1` pair
`LDA/PHA/ROL/PLA/ROL/STA` restores the original high byte through the stack,
so the rotate pair degenerates to a single rotate whose carry-in is the high
byte's own bit 7, and the selection carry never enters it. A slot passes when
its row is under 8, its column sits inside the row's `$4614`/`$461C` window,
and no other flier's span — shifted by twice the row gap, rightward spans add,
leftward spans subtract — covers it; a passing slot runs the allocation tail:
`rng_lo += $57` plus the live scan carry, the XOR against the `$42ED`
threshold, the free-slot scan, the ground + census cap of 4, and the new para
hangs ten pixels under its flier. The `$42EF` field renames to `wave_counter`
(an early-slice naming fix). The bomb-drop gate slice (`$6928`) joins the
same gate frame behind the paratrooper half — the machine's `$414B`/`$414E`
JSR pair: the guard needs bomber mode (`$42DA`) live, the delay counter
(`$42D9`) cleared and the main loop's bomb-drop counter (`$42DB`, reloaded
with `(difficulty + 1) * 4`) nonzero; the slot scan probes the bomb records
slot 1 first; each live flier projects a drop point — a leftward flier in
columns `$1C..=$1F` drops at column − 1, a rightward flier in `4..=7` at
column + 3 — and the point is written into the bomb's `x_hi` before the lane
check runs, so a rejected candidate leaves the stale byte behind. The lane
check fires only for a top-row flier (`old_y = FLIER_ROWS[0]`): other fliers
on that row are skipped and their `old_status` is never consulted, so a
retired flier's stale mirror still blocks a lane whose window
`[point − 5, point + 8)` covers its old column. The first flier that passes
commits the bomb — status ← x_velocity, x_lo ← old_x_pixel, y ← old_y +
`$0B`, velocity_index ← 0 — decrements `$42DB` and returns, so one gate
frame drops at most one bomb. The flier-create gate slice (`$619A`) joins
the same gate frame behind the bomb half — the machine's `$415F` DEC gate,
outside the `$4263` group so it runs every frame: the guard stops the
routine before the RNG steps when the sabotage side (`$5B28`) or the delay
counter (`$42D9`) is nonzero; the low byte steps by this gate's own `$43`
LCG constant with the carry riding into the high byte, and a fresh low byte
at or above the create threshold (`$42EE`) backs the gate off — after the
RNG step already happened; the free-slot scan takes the first record in
slot order (unlike the bomb gate's slot-1-first probe); the lane hash runs
eight rounds of rotating `wave_counter + 1` against zero with
`SEC`/`SBC` greedy subtraction — entering with carry clear (the
`CMP $42EE` fall-through) so the lane lands in `0..=wave_counter`; the
direction bit is the fresh low byte's bit 0 (clear flies right, status base
2; set flies left, status base 4) and the wave counter also loads the retry
budget once; the lane scan checks live records on the spawn row — the u8
row difference lands in `[0, $0B)` or `[$F5, $100)` — and a matching type
never blocks, an opposite type moves the spawn to the next lane (wrapping
above the wave counter) and spends one retry until the budget hits zero and
the gate gives up (a zero wave counter wraps the budget to 255 retries); the
surviving record spawns with `y ← flier_rows[lane]`, the direction's column
and velocity, the status plus four in bomber mode, and zeroed velocities
and pixel — the `old_*` mirror keeps its stale bytes. The tick refactors to
the machine's order —
`check_sabotage`, `update_paras`, `update_shells`, `update_bombs`, the drop
gate (`$42D6` DEC, reload `$15` at zero, `update_para_drop` then
`update_bomb_drop`), `update_fliers`, `update_shrapnel`, the flier-create gate (`$42D7` DEC, reload `$0A` at zero, `update_flier_create`) —
so the gate sees this frame's released landing slots and the flier positions
the `do_updates` block has not moved yet. Rendering side
effects stay out of the domain contract, and
`sabotage-semantic` diffs each slice against the routine frame by frame:
per-routine fixtures (`domain_flier_tests`, `domain_bomb_tests`,
`domain_para_tests`, `domain_shell_tests`, `domain_shrapnel_tests`,
`domain_shrapnel_update_tests`, `domain_saboteur_tests`,
`domain_para_landing_tests`, `domain_para_drop_tests`, `domain_bomb_drop_tests`,
`domain_flier_create_tests`, `domain_fire_tests`, `domain_gun_timer_tests`,
`domain_frame_head_tests`, `domain_button_tests`, `domain_turret_input_tests`,
`domain_restart_tests`), the frame-level hit-chain and tail fixtures
(`domain_shrapnel_chain_tests`, `domain_shell_chain_tests`,
`domain_shell_tails_tests`), the sound fixtures (`domain_sound_tests` plus the
`sound` unit tests), the screen-gate forensic families
(`domain_gate_forensics_tests`, `domain_screenfeed_tests`,
`domain_shell_screenfeed_tests`) and the whole-frame diff
(`domain_tick_frame_tests`). Remaining subsystems land as further diffed
slices; see `docs/sabotage-domain-evaluation.md`.

The tail slices put the machine's **order** inside the frame model, not just
its end state: the shrapnel tails (`$5491`/`$5552`) write status and score
**before** the fragment burst, while the shell tails (`$5EAC`) write sound and
burst **before** status — and because `increase_score` (`$5BB8`) XORs the
delta's low byte into `rng_lo`, the two orders are visible in the next burst's
geometry, so the two families cannot share one helper (`ShellTails` has a
`sound` field, `ShrapnelTails` deliberately has none: the shrapnel hit legs
never write the pair).

`sound.rs` models the sound pair `$6CD5` (effect) / `$6CD6` (step) that
`make_sounds` (`$6C5C`) advances once per call: `SOUND_STEP_TABLE` (the ten
16-byte voice rows at `$6CD8`, pinned byte-for-byte against the ROM, with the
`$6D78` pointer table pinned as the same window), `SoundGate` (`$6CD7` mutes
everything but effect 6; `$42D5` re-arms an idle pair with effect 9), and
`advance_sound`, whose three exits (`Frozen` / `Stepped` / `Rearmed`) reproduce
two load-bearing orders — `inc $6CD6` runs **before** the wrap test against the
captured entry nibble, and `lda $6CD5` re-reads the effect **after** the re-arm
store. `$C030` reads are `9 * (voice != 0)` (`$6CB8 ldx #$09` + `$6CCB dex` +
`$6CCC bne`, body-before-test), which is what pins a branch a snapshot cannot
see. The P69b wiring slice put the pair's three writers at their machine
moments: the para safety leg stores `0/0` before `inc $43E5,X`, the free-fall
leg stores `7/0` between its two bursts (`$4B50`/`$4B57`), and the fire tail
re-arms to `1/0` only when the pair is idle or already sounding effect 1
(`$5E69-$5E78`) — one byte separates the two para legs, which the ground delta
alone could not.

The pair is domain state since P70b: `DomainSnapshot::sound_pair` carries
`$6CD5:$6CD6`, the export reads both bytes, and `clock::tick` runs
`advance_sound` at the machine's **two** per-frame calls — `$4138` in the
`$4263` group, then `$4280` inside `do_updates` (a PC probe of the semantic
machine counts one entry per frame because the second call runs inside a single
outer step, so the twice-per-frame cadence cannot be recovered from a probe and
has to be modeled). The two calls read **different** gates: `$69D6` and `$628A`
republish `$6CD7`/`$42D5` between them, so call A sees the previous frame's
census and call B this frame's (the two readings differ on 66 of 2002
bomber-phase frames). The tick also hands its own pair to the fire tail, so the
`$5E69-$5E72` decline branch is reachable from a tick-internal shot — the gap
that used to be documented here (the tick lending a local `[0xff, 0x00]`, which
made every tick-internal fire arm the pair) is closed.

The gap that stays open, documented at the classifier: the pair's remaining
writers are the `$5EAC` shell-hit tails (effects `3`/`4`/`6`/`8`), which sit
behind the `$81` screen gate that has no domain contract yet. The frame harness
registers `sound_pair` as a divergence family whose same-frame witness is the
retirement those tails sound, so the machine may arm a voice the domain leaves
idle only on those frames — a quiet frame still has to match byte for byte.

## Naming

Five words in this crate's comments are controlled vocabulary. The one rule for
admitting a term is that a machine must be able to decide it true or false at a
named address.

| Term | Means | Decided by | Explicitly not |
|---|---|---|---|
| leg | one side of a **named conditional branch** | the branch address plus the byte/flag it tests | a loose synonym for "a stretch of code" |
| segment | one entity's update+draw substep inside the frame body (shell / para / flier / shrapnel / turret) | the JSR site in the frame body | one side of a branch |
| pass | one full sweep over the slot pool (erase pass `$4B7A`, draw pass `$4B97`) | entry to return | a single stroke inside one slot |
| stroke | one byte-level read-modify-write on the page (`LDA (ptr),Y` → EOR/OR → `STA`) | the `STA` back into the page | a pass, or a sprite |
| trace | the **time series** of a reading (residue-cell trace `1C→0E→07→03→01→00`) | per-frame sampling | code structure |

`leg` is borrowed from control flow: one branch (e.g. `$4C48 BEQ $4C8E`) splits
the para drawer into the side that runs `check_fall_hit` and the side that does
not, so "which leg did this frame take" is a fact the machine answers. Hence the
house rule: *a leg is only named together with its branch address*. Frame-body
entities are **segments**, not legs. A trace is what a run produces; a leg is
what the ROM contains — that distinction is load-bearing, because the recurring
residue class here is "the motion trace matched and the draw leg never ran".
Identifiers keep their existing `*_leg` spellings (renaming 598 comment/site
tokens adds no machine fact); the table above is the normative reading.

## The hi-res page (P72a: the surface, not the wiring)

`screen.rs` puts the machine's HIRES page inside the domain: a `[u8; 0x2000]`
page at `$2000`, the row table the machine indexes, the XOR merge, and the two
contact tests the machine distinguishes. P72a closed that paragraph with
"**Nothing in `clock::tick` uses it yet**", which was true of that commit and
stopped being true at P74c/P77b: `clock::tick_with_screen` now hands the page to
every routine the machine draws with inside a frame, and `clock::tick` is the
page-less entry a caller picks on purpose (its docs say what it gives up). What
P72a contributed is the thing that made the wiring possible — the page acquired
a domain-side shape, the "pixel model inside the domain" option of the
evaluation doc, taken one step at a time.

- **geometry is a table that happens to have a closed form** (**P73a corrects
  P72a's "160"**): `$4D5E`/`$4E1E` give **192** line addresses — pinned
  structurally, since `$4D5E + 192 == $4E1E` and `$4E1E + 192 == $4EDE`, where
  the column table starts. The table is
  `$2000 + (row & 7) * $400 + ((row >> 3) & 7) * $80 + (row >> 6) * $28`: the
  famous Apple // generator with its two upper field weights **permuted**
  (`$80`/`$28` where the manuals print `$28`/`$1000`), so it agrees with the
  textbook law on exactly rows 0..7 and with the unweighted generator on rows
  0..63 only; from row 64 every line lands in that layout's padding gap
  (`hires_line(64) == $2028` = row 0's 40-byte gap). The pair stays copied from
  RAM, and 192 rows x 40 bytes pack the 8 KiB window without touching, leaving
  512 bytes no row can reach.
  The x law *is* a formula (`x_pixel_to_column`/`x_pixel_mask`, 7 pixels to the
  byte, bit 7 never a pixel) and is reused rather than duplicated.
  `Screen::pixel_addr`/`probe_pixel` are `$5F5D-$5F72`'s address arithmetic and
  its `and ($76),Y`.
- **the page is a parity surface**: every drawer EORs into it, so a byte is the
  parity of its draw history, not the image of what stands there
  (`Screen::xor_draw`, its own inverse).
- **two contact tests, deliberately not one**: the draw-time test that raises
  `$81` (`$6AA7 cmp $6BCE,X`) compares the **stored** byte with the sprite byte
  on the **full byte**, so bit 7 counts as lit, and the `$7F` latch decides
  whether it raises the flag (the erase pass never does — the latch belongs to
  the routine, so `xor_draw` leaves it to the caller); the `$5460` gate is
  `any(bitmap[k] & $7F & page[k])`, which masks bit 7 away. `strip_hits` takes
  the mask as a parameter so a caller states which test it reproduces.

`sabotage-semantic/src/domain_screen_pin_tests.rs` pins all of it against the
machine: 320 table bytes plus both x tables across the full 280-entry range,
five rewrite witnesses (the probe follows `$4D5E,X`, `$4E1E,X`, `$4EDE,X`,
`$4FF6,X` and `$7D`, and nothing else), the probe run instruction by
instruction against a page lit through the domain's own merge, one byte of the
drawer's merge over every colour-bit combination, and both naive formulas
asserted wrong. What is still out: which bytes the drawers actually write, and
whether `$7F` was armed.

### P72b: the page as an input, and where the row table stops

`Screen::as_probe` hands the page to the shell routine in the order the routine
uses it — `probe(x_hi, y_hi)`, **x first**, because `$5F68 ldx $7D` resolves the
column and the nose bit from x — and `updates::update_shells_with_screen` is the
entry point that takes the page instead of a resolved answer. The two argument
orders exist in one place on purpose (`Screen::probe_pixel` is row-first because
the *address* is built from the row), and a domain test pins a single lit pixel to
proving the pair is not symmetric.

The wiring is proved under the machine, not beside it:
`sabotage-semantic`'s `domain_shell_chain_tests::diff_chain` now runs every chain
case through both entries and requires the same records out of both, so each case
in that file pins `update_shells_with_screen` against the real `$5EAC` run.

How far the address law reaches is measured rather than assumed. Across the
sixteen 2000-frame natural-play runs of `domain_shell_screenfeed_tests`,
**647,597 of 662,891 `$5F70` probes** satisfy both

- `hires_line($7F) + x_pixel_to_column(x) == ($77:$76) + Y`, and
- `page[that byte] & x_pixel_mask(x) == A`.

The other **15,294** are worth more than the check. P72b read them as an
overrun of a 160-entry table: rows **160-163**, "reading the bytes that *follow*
`$4D5E`/`$4E1E` in RAM and reinterpreting them as a line address" — `$2250`,
`$2650`, `$2A50`, `$2E50`, one fixed base per row, all four inside the page, with
**43** of those probes opening the gate. **P73a refutes the reading and keeps the
numbers**: see the next section. What survives is the gameplay half — natural
shells are retired by a page line 160+ rows down, so a feed that only covers the
visible field is not sufficient.

### P73a: the row table has 192 entries, and there was never an overrun

P72a took the row pair for 160 entries and P72b built a finding on top of it.
Both were wrong, and the tables themselves say so:

- `$4D5E..$4E1D` is **exactly** followed by `$4E1E..$4EDD`, which is **exactly**
  followed by the `$4EDE` column table. Neither row table can be 160 long without
  leaving a 32-byte hole and cutting the low table short.
- Recomputing every entry closes the loop: `line(row) = $2000 + (row & 7) * $400
  + ((row >> 3) & 7) * $80 + (row >> 6) * $28` reproduces **192/192** entries.
  That is the textbook generator with the `$28` and `$1000` weights swapped, so
  the famous formula gets 8 of 192 rows right and the unweighted one gets 64.
- Therefore the 15,294 calls P72b tallied away are ordinary table rows, and their
  four bases are literally `hires_line(160..164)` — now asserted, not just
  observed. Every row the routine can reach is in the table, because `$5FBB`
  retires the shell at `y_hi >= $BE` (190), two rows inside it.

Consequences for the domain, in order of value:

- the address-law check is **total**: 662,891 of 662,891 natural probe calls
  satisfy both laws, and the past-the-table tally pins at zero, so
  `update_shells_with_screen` answers every in-contract probe. Carrying the tick
  through the page entry no longer waits on an attribution task; what it still
  waits on is page freshness inside a frame (the draw/erase legs) and the `$7F`
  arm question.
- the deep rows 160..191 stay a separate reading (`DeepRows` in
  `domain_shell_screenfeed_tests`): 15,294 calls, 986 over a bright byte, 43 gate
  openings, one stable base per row. Same numbers, different meaning — traffic on
  real lines, not stray RAM.
- rows 190/191 are dead weight the machine can reach only as bytes, never as a
  probe: the guard fires first. The domain keeps them because RAM has them.

Still out, unchanged: page freshness within a frame and the `$81` screen gate.
**P74a answers the first two questions on its own list** — which bytes the
bomb's drawer writes, and what arms the flag — below.

### P74a: who writes the page — the bomb's merge leg, `$6A87-$6B1C`

P72a/P72b put the page in the domain and proved the **read** side; P73a made the
other half unavoidable by showing the deep rows are real lines somebody must be
allowed to write. `domain_screen_drawleg_tests` (19 cases) walks the bomb's
two-pass drawer instruction by instruction and pins what it does to a `Screen`.

- **shape**: `$6A89 sta $79` with `#$04` and `$6A9C inc $77` make one call a
  **2 columns x 4 rows** sprite on 4 *consecutive* rows, addressed through the
  same `$4D5E/$4E1E` pair the probe reads — so the drawer reaches every row the
  probe does, and none of the guard does: `$6A90` indexes the table straight from
  `$77`, with no `y_hi >= $BE` equivalent. Rows 160/163/187 are asserted writable
  (`hires_line(160) == $2250`, P73a's first deep base).
- **the merge is the domain's `xor_draw`, byte for byte**: over the whole 8 KiB
  page the machine and `Screen::xor_draw` agree after one call, and on a dark
  page neither reports contact.
- **contact = the stored byte differing from the sprite byte, unmasked**:
  `page[addr] != 0`, colour bit included. `$80` alone contacts while a `$7F`-gate
  (`strip_hits`) calls the same byte dark — the two tests stay separate.
- **`$7C` is the contacting *sprite* byte** (`$6AC9` loads `$6BCF`'s neighbour,
  `$6ACF` the other, sharing `$6AD2`), which is what the third kill gate consumes.
- **`$7F` is a pass flag, not a row**: the caller zeroes it for the erase pass
  (`$69DB`) and `inc`s it before the draw pass (`$6A01`), so `$81` is raised by
  the draw pass only. The same zero page the shell routine at `$5F2B` uses as a
  row — pinned by running both passes.
- **the kill scan has three gates, not two**: over a **5-byte stride, 8-slot**
  window at `$42F5`, a record dies only if `$42F8 == $77` — **and `$77` was
  already incremented, so the row compared is the row after the one merged**
  (read off the machine at `cpy $77`, and behaviourally: of six candidate rows
  exactly one kills) — and `$4EDE[$42F6] == $7B` — and **`$4FF6[$42F6] & $7C !=
  0`** (`$6AF8/$6AFB`), a gate P74a found here: the sprite byte must carry one of
  the column's seven pixel bits. Since the right-hand sprite byte is `$80` and
  `$4FF6` never sets bit 7, a right-column contact raises `$81` but can never
  kill anything — asserted across all seven pixel positions.
- **the kill runs the bomb's own tail from inside the leg**: `$431D,X` and
  `$6B51,$76` go to zero and `$6B1D` writes the `6/0` sound pair and pays `+$19`,
  so that pair has a caller outside `$5EAC`; then `$6B18/$6B1C` return **into the
  loop**, and the sprite finishes drawing.
- **how it is run** (and the trap): the semantic backend owns `$6A87` as the
  fused routine `semantic_routines::draw_bomb`, so one `step()` is the whole leg
  and its `rts` pops the caller's frame — watching for `$6AC8`/`$6B1C` from
  `$6A87` sees neither. Whole-call cases push a return stub where
  `mos6502-core::Cpu::pull` (increment-before-read) will find it (`$01FE`/`$01FF`
  with `sp = $FD`); instruction-level cases enter at the loop head `$6A90`.

Still out: who owns the `$42F5` window's 5-byte stride (the shell records are 9
bytes wide), the shrapnel body the tail pushes (P70b's), page freshness within a
frame, and the `$81` screen gate as a domain contract.

### P74b: where `$81` comes from — the per-slot ritual, `$69E3-$6A11`

P74a pinned what one drawer call does; `bomb_detonation_step` had been taking
`video_contact: [bool; BOMB_SLOTS]` since P70b with a doc note that nothing in
the domain can compute it. `domain_bomb_screen_tests` (11 cases) runs the caller
— the per-slot pass ritual inside `$69D6` — and lands the missing computation as
`Screen::bomb_pass` plus `bomb_sprite_passes`, so the divergence
moves from "no domain contract exists for this input" to "the tick carries no
page".

- **the flag is per slot**: `$69DF lda #$00` / `$69E1 sta $81` sits inside the
  `$6A7E`/`$6A83` slot loop, and the machine is read at `$6A12` — the first
  instruction after the draw, before `$6A15 dec $7F` and long before
  `$6A65 ldy $81`, which the routine only reaches once `y` passes `$9B`. Two
  slots share one page and do not share one flag.
- **the erase pass cannot raise it**: a record with `old_status != 0` merges its
  **`old_*` triple** with the `$7F` latch clear (`$69DB`), so that pass reports
  contact and `$81` still stays down — the same leg, the same eight bytes, a
  different answer to the same question.
- **the armed pass draws the pre-motion triple**: `$6A03`/`$6A08`/`$6A0B` read
  `bomb_y`/`bomb_x_hi`/`bomb_x_lo` before `$6A17-$6A5E` integrates them, so the
  contact that can detonate a bomb is always the contact one frame behind the
  record. A byte on the sprite's top row (exclusive to the pre-motion draw) and a
  byte four rows lower (exclusive to where motion will draw) separate the two
  readings on the machine: only the first raises the flag and detonates.
- **slots are coupled through the page**: `$6A7E`/`$6A83` run slot 0 first, so a
  slot raises the flag on pixels its neighbour merged moments earlier — with a
  dark page and both slots pending at one triple the machine reads
  `[false, true]`, and `[false, false]` once the neighbour is idle.
- **a pass leaves no ghost**: erasing the frame's old sprite and drawing the new
  one leaves the old rows dark again, over the whole 8 KiB page against the
  domain.
- **the frame recipe is the machine's order**, and the doc says so: passes (read
  pre-motion) → `update_bombs` → `bomb_detonation_step` (reads post-motion `y`).
  Calling the passes after the motion would draw and test the wrong row.
- **contract**: `bomb_pass` panics when the sprite's last row leaves the
  192-entry line table and, through `xor_draw`, when a byte leaves the page; the
  frame index panics past 6 because `$6BC7` ends exactly where `$6BCE` begins — a
  frame of 7 would read sprite bytes as a cursor. The machine guards neither;
  `$6A90` indexes the row table straight from `$77`, which is how P74a's deep-row
  draws were possible.
- **fixture trap (paid in a debugging pass)**: the nine bomb fields at
  `$6B49` are two bytes wide, so zeroing them with a per-field stride-4 loop
  writes `$6B5B`/`$6B5C` and silently blanks the first two `bomb_dx` entries —
  the bomb then falls straight down and the domain disagrees about its frame
  index. The block is `$6B49..=$6B5A`, and `boot()` says so.

Still out: page freshness within a frame (what P71's frame-level feed is for),
the leg's `$42F5` kill scan (P74a's, and every case here runs with that window
asserted empty), the shrapnel a detonation spawns (P70b's), and the tick owning a
page — `clock::tick` still supplies `[false; BOMB_SLOTS]`.

### P74c: the page joins the frame — `$69D6-$6A86` as one call

The recipe P74b wrote in a doc comment is now a function, and the frame carries a
page to run it on: `bomb_frame_with_screen` (passes → motion → detonation, over a
`Screen` the caller owns) and the `clock` entries `tick_with_screen` /
`update_game_with_screen`. `domain_bomb_frame_tests` (5 cases) runs the machine's
whole routine — one `step` at `$69D6`, whose arm issues its own `jsr $6A87` calls,
so both sprite passes are inside it — and compares every byte the frame can leave
behind: the full 8 KiB page, the nine fields of both records, `$6CD7`, `$42E8`, the
shrapnel block, the RNG and the scan cursor.

- **the three-phase split is the machine's frame**: the machine interleaves the
  phases per slot (`$69DD`…`$6A83` runs slot 0's erase, draw, motion and
  detonation before slot 1's erase), the domain runs each phase over both slots.
  Page-bytes agree across six frame shapes, including two live neighbours whose
  sprites share columns and a retiring record whose owed erase lands on bytes the
  other slot drew moments earlier. The soundness argument is in the function doc:
  motion is slot-local, the page is only ever touched by the passes (which still
  run in slot order), and the shared burst state stays slot-major.
- **`$81` at frame end is the last slot's flag** — the loop's per-slot clear means
  the surviving byte is exactly `video_contact[BOMB_SLOTS - 1]`. In the case where
  slot 0 contacts and slot 1 is idle, the machine reads 0 at frame end while the
  detonation still fires: the flag the tail consumed came from the array, not from
  the byte, which is the domain's per-slot reading seen from the other side.
- **four frames in a row keep both pages identical** while the bomb falls, which is
  what a single-frame test cannot show: the erase pass must see what the previous
  frame's draw pass left.
- **the page is state, not an argument**: run the same frame on a fresh page and
  the erase pass *writes* last frame's sprite onto dark pixels, and the draw pass
  then reports a contact on the overlap that the machine never saw. That is why the
  entries take `&mut Screen` the caller keeps.
- **the computed flag is consumed inside the same frame**: in the `$9B`-`$AB`
  contact band a lit pixel under the sprite retires the bomb, and the frame's own
  gun-timer tail reads the `$FF` edge it armed — angle to zero, burst, `$64`
  reload, DEC — so the tick ends with `$63`. The page-less `tick`, on the identical
  snapshot, does none of that: it falls past the band with a dark timer. That pair
  is the divergence, now living on the page-less entry only.

Still out: every other screen writer (gun redraw, shells, shrapnel, paras, fliers,
score digits), so a page the domain advances is a page on which only the bombs
move; the `$42F5` kill scan inside the leg (window asserted empty in every case);
and page freshness between the two passes within one frame, which stays P71's
measurement.

### P74d: the kill scan joins the frame — `$6AC9-$6B1C` inside `$69D6`

P74a pinned the leg's scan as a machine fact; P74d makes it a domain entry.
`bomb_frame_with_screen_and_scan(page, bombs, window, world)` runs the routine the
way the machine interleaves it — a slot's passes, motion and detonation before the
next slot's — and for every byte the armed pass merges, it walks the eight-slot,
five-byte window at `$42F5` (`ScanRecord`/`BombScanWindow`) and pays the bomb's own
`$6B1D` tail when a record matches: type-3 burst, `6/0`, `+$19`. `Screen` grew the
per-byte half of its own answer: `bomb_pass_contacts` returns a `SpriteContact` per
contacting byte (`$7C`, `$7B`, and `$77` **after** `$6A9C`'s `inc`), and
`bomb_pass` is the fold over it.

Four things a mid-draw kill does to the rest of the frame, none of which a per-pass
module could see:

- the bomb is **still counted** in `$6CD7` — `inc $6CD7` at `$6A12` follows the
  `jsr` and the gate at `$69FF` passed before the kill;
- `old_status` keeps the **pre-kill** status (`$69FF` copies it before the draw), so
  the next frame's erase pass still owes the retired bomb a sprite;
- the motion still runs, and takes its direction from the **re-read** status at
  `$6A20`, which the kill has just zeroed: a left-falling bomb killed mid-draw
  spends its last frame moving **right** (`integrate_bomb`'s `gate` parameter is
  what lets the domain say this without disturbing every other caller);
- the detonation check runs on the killed record too, and a kill always raises
  `$81` — so a bomb killed at or below `$9B` detonates again in the same frame: a
  second type-3 burst (the detonation tail pays no score and writes no sound) and
  `$42E8 <- $FF`.

The window's **owner stays unattributed**, and `ScanRecord`'s doc says why: the leg
walks `$42F5` at stride five while the shell records at the same base are nine bytes
wide, so from slot 1 on the two tables cannot both describe `$42F6`/`$42F8`. The type
is the leg's argument, not a second copy of the shell records.

`bomb_frame_with_screen` takes no window and can therefore never retire a bomb;
`bomb_scan_frame_tests` pins that with an empty window the two entries agree on the
page, both records, the burst state and the count, so wiring the scan in is an
addition and not a re-reading of P74c.

### P74e: the scoreboard is a domain drawer — `do_draw_score`, `$5C12-$5C9B`

P74d-2 measured that a kill leaves thirteen page bytes the domain did not write, and
named the wrong drawer (the shrapnel pass). P74e measured again — the fused arm calls
`add_shrapnel` once and never enters `$52EE`/`$5420` at all — and the writer is
`do_draw_score`: `increase_score` (`$5BB8`) calls it at `$5BC4` to take the old digits
off the page and again at `$5BDC` to put the new ones on, so **every score change is a
page change**, whether it comes from the bomb tail, a para landing, `reduce_score`
(`$5BE6`) or `init_game` (`$5CEC`).

`Screen::score_pass(score)` is that routine. Four BCD digits taken **high nibble
first** out of the `$5BE1:$5BE0` pair, one column each at `Y = $11..=$14`; seven glyph
rows; a leading zero skipped unless nothing has been drawn yet, and the units column
drawn whatever it holds, so a score of zero still shows a `0`. The merge is the same
XOR as everything else on the page, so an "erase" is not a second operation — it is the
same pass run on the old value, and on a page that does not currently hold the digits it
*lights* them.

The geometry came out of the row table instead of a second copy of it. The routine
hard-codes seven absolute bases — `$3350`, `$3750`, `$3B50`, `$3F50`, `$23D0`, `$27D0`,
`$2BD0` — and those are exactly `hires_line` of rows **180-186**, each hit unique in the
192-entry table, so the scoreboard is a row range inside the geometry the probes and the
bomb passes already use (`SCORE_FIRST_ROW`/`SCORE_ROW_BASES`, pinned both ways in
`sabotage-semantic`'s `domain_screen_pin_tests`). The glyph table keeps the machine's
stride rather than a packed one: `X = digit * 8` with seven bytes read, so `SCORE_GLYPHS`
is **79** bytes, `$5C9D..$5CEB`, and the eighth byte after digit 9 is `LDX #$48`, the
first opcode of `init_game`. A non-decimal nibble panics instead of reproducing the
machine's read past that end.

The wiring is in one place: `bomb_shot_tail` takes the page and pays its `+$19` through
`increase_score_with_screen` — RNG XOR, draw the old, decimal add, draw the new, in that
order. The page-less `increase_score` is untouched, so the para and flier tails keep
their existing behaviour until their frames carry a page.

P75a added the other caller the machine reaches on every shot. `reduce_score_with_screen`
is `reduce_score` (`$5BE6-$5C11`): `$5BEC` draws the old digits, `SED` and two `SBC`
subtract, `$5C04 BCS` either keeps the result or — on a borrow — `$5C06-$5C0D` stores
`$00/$00`, and `$5C0E` draws **whatever the pair holds now**. The clamp is therefore a page
event: a score below the subtrahend draws a zero scoreboard, not the negative intermediate.
`FireWorld::screen` carries it — `fire_shell_step`'s `$5E7B` pays through that entry when
the caller owns a page, and with `screen: None` (the `clock::tick` fire leg, which owns
none) does the same state work with no page work. `domain_score_reduce_tests` (6 cases)
calls the routine as the game does, subtrahend in A/X and a return stub on the stack, and
compares the whole 8 KiB over two hundred score/subtrahend pairs — from a dark page and
from a live one seeded by the machine's own `$5C12`, so the erase is doing real work.

What it bought is visible in the harness: `domain_bomb_scan_tests` no longer excuses
**any** page byte — every kill case compares the whole 8 KiB — and the thirteen bytes
are *predicted*, from the glyph table and the suppression rule alone, before the machine
is asked: the tens column `4`->`6` differs in all seven rows and the units column
`2`->`1` differs in six (byte 4 is `$08` in both glyphs), so 13 is arithmetic rather than
a constant somebody copied.

P75b brings in the last writer that frame owns. `muzzle_flash_pass` is `$5E5B-$5E67`:
`$5E45`/`$5E50` have already resolved the screen pointer from the muzzle's y-hi through
`$4D5E`/`$4E1E` — the same pair `hires_line` is built from — and `$5E5B LDA $42F6,X` /
`$5E5F LDY $4EDE,X` / `$5E62 LDA $4FF6,X` / `$5E65 EOR ($76),Y` / `$5E67 STA ($76),Y`
XOR **one pixel**. The entry is `page.xor_draw(Screen::pixel_addr(y, x),
&[x_pixel_mask(x)])`: the row table, the column law and the mask law are the ones the
bomb and scoreboard passes already use, so there is no second copy of the geometry to
drift. `fire_shell_step` calls it after the three RNG mixes and before the sound tail,
when the caller owns a page.

What that buys is the first whole-frame, whole-page witness for a frame that fires:
`domain_fire_tests` runs the machine from `MAIN` over a dark page and compares all
8 KiB with a domain page that ran the same frame with `screen` attached — **no exempt
addresses** — and then sweeps that judgement over all 49 contract gun angles, each of
which is a different line, column, bit and RNG trail. The same sweep reads the parity
scoreboard: the pair goes `$3412` -> `$3312`, so `$5BEC` erases the digits the frame
drew moments earlier, the three unchanged columns cancel, and exactly
`SCORE_GLYPH_ROWS + 1` page bytes stay lit — the changed column's glyph rows plus the
muzzle pixel. Domain-side, `a_page_changes_no_fire_state_at_all` pins that attaching a
page changes nothing but the page: records, RNG word, score pair and sound pair are
byte-identical to the pageless run at five angles, and the footprint is that one pixel.

P76a runs that comparison across frames. `sabotage-semantic`'s `run_fire_frames` seeds
the machine once and then runs twelve frames with nothing reset in between — the shell
board, the RNG word, the score pair, the `$42D8` debounce counter and the page are all
carried by the frames themselves — and re-runs the whole-page zero-exemption diff after
every one of them. Two facts a single frame cannot show fall out, and both are now
pinned:

- **an idle frame writes nothing.** On a frame whose debounce swallows the shot, the
  changed-address set is empty. Nothing on the page "ages" and no pass repaints it.
- **the muzzle flash has no eraser.** The pixel the first shot lights stays lit through
  the five frames that follow it — no routine anywhere takes it back off — until the
  next shot from the same angle XORs that same byte and cancels it. A page held across
  frames therefore has to carry its flashes: there is no "clear the effects" step, and a
  drawing model that rebuilt the page each frame would lose them.

The per-frame footprints are predicted rather than remembered: a firing frame changes
exactly the glyph rows on which the units digit's two glyphs differ (counted out of
`SCORE_GLYPHS` — `4`->`3` differs in all seven rows, `3`->`2` in four) plus the muzzle
pixel, and `$42D8` read back after each frame matches the counter the domain carried
(`0B 09 07 05 03 01 0C …`), so *which* frame fires is arithmetic, not observation.

P76b pushed the same run to **ninety** frames to find where the claim stops, and what
stops is the drawing, not the agreement: the page stays accounted for, byte for byte, on
every one of the ninety. The eight shell records never free themselves (this seed keeps
`update_shells` out of the frame), so from the frame the eighth record is taken every
later request exits at "no free record" — ahead of the muzzle draw and ahead of
`JSR $5BE6` — and forty-four frames change **no byte at all**. The flash byte ends dark
because eight XORs at one angle cancel, not because anything wiped it, and the scoreboard
the eighth shot drew is still on the page. A second, blunter invariant covers the whole
run: every byte any frame touched is inside the fire leg's own reach — one of the
scoreboard's four columns, or the muzzle pixel — which is the kind of check that survives
a glyph-table change without going falsely green.

P77a takes in the two passes the shell leg itself runs on **every frame a shell is in
flight**. `shell_pixel_pass` is `$5ECA-$5ED0` (`@EraseShell`) and `$5F9B-$5FA0` at the same
time: `LDY $4EDE,X` / `LDA $4FF6,X` / `EOR ($76),Y` / `STA ($76),Y` — one byte, one bit,
the same address law as `pixel_addr` and the same merge as `xor_draw` with a one-byte
sprite. The two legs differ only in where the index comes from: the erase reads the
record (`$5EB6 LDX $42F6,Y`), the draw reads `$7D` and the latch, which is why it lands on
the *final* pixel. `update_shells_with_page` runs the frame with the page inside the
routine — erase before the step loop, probe gate through `probe_pixel`, draw when the
budget runs out without retiring — and the frame takes a two-variant `FrameFeed`:
`Resolver` states answers from outside and paints nothing (the posture every earlier
entry keeps), `Page` carries the page. That is the point of the batch: P71 had to measure
how stale an entry-time page snapshot goes *inside* the routine, and on the `Page` feed
there is no second copy left to go stale, because the byte step *k* consumes already
carries this slot's entry erase and the earlier slots' exit draws.

Two consequences of the merge being an XOR, both measured rather than assumed:

- **an "erase" on a dark page lights a pixel**, and retirement never takes it back —
  `$5FBB` writes only the record, and the draw sits after the `break`. A shell that
  leaves through the top ends the frame with a lit pixel where it used to be, and the
  test suite calls that out as the expected page, not an exception.
- **a shell that moves less than a pixel draws back over its own erase.** When the per-step
  delta's integer bytes are zero on both axes, the last probe, the erase and the draw are
  the same cell: the frame is *silent* on the page without the routine having left the page
  alone. The dark-page and lit-page fixtures are both required to tell those apart.

The costliest finding was about the harness, not the rule. Seeding that zeroes
`$5000-$6000` as the shrapnel pool also zeroes `$4FF6`, the x-to-pixel-mask table: the
machine then carries mask `$00`, neither pass draws, and **both directions of the
comparison go green** while the records keep moving (`col[16]=03`, `mask[16]=00`, an empty
page-diff set). The clear now starts at the pool's real head (`$5850`, 14 records x 12
bytes) and the seed asserts `xc_to_pixel[16] != 0` before a case is allowed to run.

`domain_shell_page_tests` (5 cases) checks the whole 8 KiB with **no exempt addresses**
against the machine at `$5EAC`, from a dark page and a lit one, including the retired-at-
the-top case and a steered run whose empty slots must not move a byte; `domain_shell_tests`
gains 4 unit cases, one of which is the freshness witness — because the erase cell *is* the
probe cell, on a dark page it is the shell's own erase that opens the gate, so the same
record fed to `update_shells_with_page` strips a para's chute and retires the shell while
the same record fed to `update_shells_with_screen` with an entry-time snapshot does nothing
at all.

P77b puts that leg **inside the frame**. `$4263` — the gate every earlier frame harness
poked to zero to keep `update_shells` out — is one, and a page-carrying tick now runs the
shell slice as `update_shells_with_page_and_tails`, which is `$5EAC` whole: motion, both
boundary retirements, the per-step `$5F70` probe, the ordered parity tests, the tails'
out-of-record writes, and the two one-pixel passes, in one call on the page the frame
owns. `shell_frame` always took the tails and the feed as independent parameters; the two
earlier entries each left one half out only because their callers had nothing to hand over.

The frame takes a `PageFrame`, not a bare `&mut Screen`, because one of its inputs is not
in the page: the shell's flier parity test (`$68C2-$68D8`) reads each flier slot's **sprite
bytes**, addressed by `flier_addrs` (`$641F`) plus `flier_bmp_off` (`$6418`) indexed by that
slot's `old_x_pixel` — RAM the domain neither models nor can rebuild from the records. There
is deliberately no zero-filled default. A dark window answers "no hit" for a flier the
machine shoots down, and the miss is invisible in the page; P77a measured what a silently
zeroed input does to a differential, so a caller whose sky is provably empty states that
with `PageFrame::no_fliers`, which carries the precondition in its name.

Pairing the tails with the page is about the state, not the picture, and two facts came out
of running them together:

- **the parity leg writes the target record's `status` itself, tails or not.** `ShellTails`
  owns only what lives outside the records — burst, sound pair, score, RNG, the shrapnel
  cursor. So a frame that carries the page but not the tails *kills* the para and leaves the
  kill unscored, silent and unburst: a state no machine frame reaches, now pinned on both
  sides in the domain's own unit tests.
- **`IncreaseScore` is not pure arithmetic once the frame owns the page.** `$5BC4` draws the
  **old** digits before the `ADC`s and `$5BDC` the new one after them, so a scoring tail
  repaints the scoreboard at its own moment in the frame. The same fixture through a
  `Resolver` feed reproduces the state byte for byte — records, pool, RNG, score, sound,
  cursor — and leaves the page carrying no digits at all.

What the pairing buys is measured on real `$412F`-group frames at three gun angles (`$20`,
`$0C`, `$34`) over 40 frames each: 39 of 40 frames hold a shell in flight, **40 of 40 change
the page**, five or six records retire on the way out of the field, and the domain's page
matches the machine's across all 8 KiB with no exempt address — with the whole
`DomainSnapshot` diffed field by field at every frame boundary. The dual run states the
pre-P77b gap as a number instead of a caveat: the page-less `tick` on the same seed leaves
its page exactly where frame 0 left it for 24 frames while the machine repaints on **24 of
24** of them, 16 bytes moved.

Still out: `init_game` (`$5CEC`, the opening digits) and the para/flier/shrapnel tails
still have no page in their frames, so a page the domain advances carries score digits only
where a bomb kill or a shot moved them; and the shrapnel, para and flier drawers remain
outside the domain (the shell drawer joined the frame in P77b and the gun drawer in P77c). The muzzle flash is no longer on that list — but
the zero-exemption frame above is one seeded frame in which the fire leg is the page's only
writer, not a statement about every frame. P77a put the shell leg's own two passes in
the routine and P77b put that routine in the tick, so a page the domain advances from
frame to frame is now one the fire leg *and* the shell leg painted together; the writers
still missing are the ones named above, and the frame-level agreement P77b measures
belongs to three seeded gun angles rather than to natural play.

### P77c: the turret is data, and one store is both the erase and the draw

`redraw_gun` (`$4624-$469C`) is now `Screen::gun_swing_pass(old_angle, new_angle)`, and it is
the drawer that made a natural-play page impossible to model: the moment `$41A1` believes the
paddle moved, `$41CA` turns the turret and the next `$4157` draws it.

What the machine says, pinned against the machine:

- **one store per byte does both halves.** `lda (old),y / eor (new),y / eor (page),y /
  sta (page),y` — the page only ever holds the *difference* between two poses, so there is no
  "gun erased" state for anything in the frame to observe. Be precise about what is refuted: a
  fused arm and an erase-then-draw pair are **indistinguishable in the page's final state**
  (XOR is commutative, and that equivalence is asserted too). What is refuted, byte for byte on
  a pre-lit page, is modeling the erase as *clearing the window*.
- **angle 0 has no picture.** `gun_addrs`' twentieth entry is `gun_erase` (`$46FD`,
  forty-eight `$00`), so swinging *into* 0 is a pure erase and swinging *out* of 0 a pure draw;
  the vertical pose belongs to `draw_gun_base` (`$6C31`), still outside.
- **`old == new` skips the latch too.** The routine's `beq` returns before the `STA $42E9`, a
  fact the page cannot witness at all — only the latch byte shows it.
- **the table is data, not a law.** `GUN_ROW_OFF[51..=55] = $22,$22,$22,$24,$24`: the last
  stretch changes window after two angles, so `(angle / 3) * 2` breaks from 54 on and says
  nothing about angle 0. Consecutive angles usually share a window, and such a swing writes
  forty-eight bytes of nothing.

The tables (`$469D` angle → byte offset, `$46D5` offset → window address, the twenty 48-byte
windows at `$472D + $30 * i`) were read back out of the machine rather than transcribed. The
window is rows `$9D..$A8` × columns `$11..$14` — the same columns the score digits start at, so
the scoreboard and the turret move the same bytes.

Two frame sites call it: `$4157` inside its own gate (`$42E8 == 0`) before the latch write, and
`gun_timer_step`'s explode edge (`$6C0B`), which is a pure erase because the angle has just been
zeroed. Through the rest of the `$64`-frame timer the machine's `BNE` skips the routine entirely
— no XOR *and* no latch — which is what keeps a destroyed turret off the page.

Wiring it in immediately cost an existing test its unstated premise: a page test claiming
"nothing but the bomb is lit" was 48 bytes over from frame 2, because a `DomainSnapshot::default()`
paddle makes `$41A1` read the *first* reading (`$34` at `paddle_count == 0`) as a real move, and
the turret turns and paints itself. The seed is now explicit, and the rule it taught is in the
tests: since P77c, a claim of the form "only X is lit on the page" has to state its paddle
precondition.

Not covered: `draw_gun_base`, so nobody redraws the base a pure erase uncovers; no natural-play
cross-frame reading yet (the eight `domain_tick_frame_tests` seeds still run the page-less
`tick`); the evidence here is 56 angles × both directions plus a pre-lit page and one explode
frame, not a frame sequence.

### P77e: the page joined the frame, and the bomb family closed

The eight-seed bomb-wave sweep that used to diverge once per seed — frame 38, where the
machine's `$81` contact flag detonates the bomb early and a page-less tick cannot see it —
now runs through `tick_with_screen` with the page seeded once from `$2000-$3FFF` and then
evolved by the domain alone for 120 frames. **No field of the snapshot diverges on any
seed.** The page is no longer only a probe target; the detonation, the latch, the shrapnel
and the RNG cascade all agree because the frame can now *see* the lit ground.

Page drift on those runs is attributed by construction, not by hand-drawn exemptions: each
byte the domain's own passes ever wrote is modelling debt, everything else belongs to a
drawer the domain does not model. The assertions pin where each class may land — the debt
stays off the three bands owned by unmodelled drawers (rotor rows 5-12, flier sprite rows
49-56, turret base rows 169-174, the last one named: `draw_gun_base`, `$6C31`).

The one red flag turned green under an instruction-level probe. A re-seeded-page oracle left
2-5 bytes per run where the domain cleared the gun window and the machine did not, all on
the explode frame. `explode_gun` (`$6C06`) dispatches as a single machine step, so the probe
parks on its entry and samples the window before and after: explosion shrapnel had been
drawn over those bytes earlier in the same frame (`$52EE`, a drawer the domain does not
have), and the erase landed on top. The machine's stored bytes equal `mid ^ old_sprite ^
erase` on all 48 window bytes for all eight seeds — `gun_swing_pass` is exact at `$6C0B`
even on a dirty page, and the residual is the missing shrapnel drawer, not the turret.

Not covered: the shrapnel, flier, rotor and ground drawers (the foreign mass, roughly 7k-10k
byte-frames over 120 frames); the debt bands say *who* owns a byte, not that the domain's
value there is right — that comparison opens when the shrapnel drawer is modelled;
`draw_gun_base` is named, not built.

### P77h: the pedestal, and the flag that hides in a gap between two instructions

`draw_gun_base` (`$6C31-$6C5A`) is now `Screen::gun_base_pass()`, and with it the debt ledger
that P77g could only describe as a *shape* — six cells, rows 169-174, column 18 — goes empty.
On the eight page-carrying seeds over 120 frames there is now **no byte the domain wrote that
the machine does not also have**; the foreign residual fell from 44,070 to 41,445 byte-reads,
which is exactly that six-row band, and the sweep asserts the per-seed residual exactly rather
than bounding it.

What the machine says, pinned against the machine:

- **no sprite table at all, and X is the row number.** `LDX #$AE` / `LDY #$12`, then the loop
  indexes `$4D5E`/`$4E1E` with X directly and exits below `$A9` — the loop bounds *are* rows
  169-174; `INY`/`INY`/`DEY`/`DEY` walks columns `$12-$14`; the three `LDA #imm` operands are
  the masks in store order (`$AA`, `$D5`, `$80`). Eighteen bytes, one pass, **self-inverse**.
  The window abuts the turret: `GUN_FIRST_ROW + GUN_ROWS == GUN_BASE_FIRST_ROW`.
- **the gate is in the caller, not the routine.** `$6C0E lda $6C5B` / `bne $6C1B` is the whole
  policy; inside, the 6x3 XOR runs unconditionally, which is why the pass returns a constant
  18. The flag is a RAM byte, so even a caller with no page owes it — a page-less `tick` still
  flips it.
- **the flag lives in a code gap.** `$6C5B` sits between `$6C5A rts` and `$6C5C php`, so a
  disassembler reads it as filler; it works as a flag only because the game runs in RAM. Three
  references exist: `$6C0E`/`$6C18` on the explode edge and `$5D5A` on the init/restart path
  (the same `LDA #$00` that clears `$42E8`).
- **and that is where the quirk is.** The restart pass clears the flag at `$5D5A` yet paints the
  pedestal **ungated** further down the same straight line at `$5DDB`. A fresh game therefore
  shows a lit pedestal with the flag still zero, so the *first* gun explosion draws it a second
  time — and being a pure XOR, that second draw erases it. A domain that models "draw the base"
  instead of "toggle the base" is wrong from the first explosion of every game onward.

Two existing tests lost an unstated premise and were rewritten honestly rather than loosened.
"Dark page once the bomb family is gone" cannot hold when the domain legitimately paints a
pedestal nobody erases: the residue is now asserted to be *exactly* those eighteen bytes, masks
in store order, and nothing elsewhere. And "after a restart the next explosion re-draws the
pedestal" cannot be shown by diffing one frame against the last, because the burst thrown on
that same frame lands in the same rows — so the case runs the frame twice from one state, armed
and spent, and asserts that the two pages differ on exactly the eighteen pedestal offsets.

Not covered: `$5DDB`'s own paint is still outside the domain (`restart_step` owns records and
zero page, not a screen), so the pedestal a fresh game shows has no author inside the model —
only its flag-clearing does; the eight `domain_tick_frame_tests` seeds still run page-less; and
of the remaining residual 69.5% was the flier sprite (rows 49-56, exactly 3,601 bytes on every
seed) and 30.5% the band labelled rotor — P77i moved both inside; see the P77i section.


### P77i: the flier drawer, and the day the residual reached zero

`$6368-$6417` is now `Screen::flier_swing_pass(erase, draw)`, hung inside the frame between the
prologue's mirrors and the motion. On the eight page-carrying seeds over 120 frames the sweep now
reports **no debt and no foreign bytes at all**: every page byte of every frame equals the
machine's, which is the first time this repository can say that about a whole page evolved by the
domain alone. The foreign ledger reads **44,070 (P77g) -> 41,445 (P77h) -> 0 (P77i)**.

What the machine says, pinned against the machine (eight cases, whole 8 KiB page each, on a
*patterned* page rather than a dark one):

- **one drawer, two legs, two independent gates.** `$63AC lda $79 / beq` closes only the erase leg
  and `$63DD lda $7A / beq` only the draw leg, so a retiring record (`status == 0`,
  `old_status != 0`) erases without drawing and a freshly created one draws without erasing. Both
  legs are bare `eor`/`sta`: no colour mask, no `$7f` clearing, self-inverse.
- **the sprite is 10 rows x 4 page columns, and the row count is nowhere stored.** The loop reads
  `($76),Y`/`($7B),Y` at offsets 0..3, saves the stride in `$84`, and exits on `$6410 cpy #$26` —
  a test on the **art offset**, not on a row counter, so the walk stops at the first multiple of
  four reaching 38: ten rows, 40 bytes, exactly `FLIER_SUB_IMAGE`.
- **page columns 38 and 39 are immune, byte by byte.** Every one of the eight stores is preceded
  by `cpy #$26`/`bcs`, so a leg started at 36 keeps columns 36-37 and a leg started at 38 or 39
  stores nothing. This is the drawer's own bound and belongs to no other family's protected
  columns.
- **the guard sees only wrapped columns.** `iny` steps a byte register, so a leg started at column
  254 drops 254 and 255, rolls to 0, and writes columns 0 and 1 of the same line. Clamping is the
  tempting wrong reading; the machine is pinned on the wrap.
- **rows walk off the line table exactly as the shrapnel rows do.** `$6390`/`$6397` index
  `$4D5E`/`$4E1E` with the `$7E` byte and never check it, so a block started near the bottom keeps
  merging into addresses that are real but off the page (see `line_address_raw`).
- **the frame order is load-bearing and is now pinned end to end.** The latches (`$6294`, `$62C5`,
  `$62E7`, `$62F4`) are read *before* the mirrors (`$62A4`, `$62D8`, `$62EC`, `$62F9`) overwrite
  them, the drawer is `jsr`'d at `$6301`, and the velocity integration at `$6304+` runs only after
  its `rts` — so the erase pose is the `old_*` mirror, the draw pose is the pre-motion record, and
  the mirror is the drawer's own work. The domain paints before `update_fliers` for that reason.

**A label corrected.** Rows 5-12 were carried in these files as "rotor". They are not: wave row 0
of `FLIER_ROWS` is `$04`, and this sprite is ten rows tall, so a flier at the topmost wave covers
rows 4-13. One drawer owned both bands, and the "rotor" entry in the ledger was the same flier
drawn high. What the domain still does not model (text page, saboteur, a real rotor) therefore has
**no bytes in these frames**, which means its absence is no longer measurable here rather than
being measured as zero — it stays an open item.

`PageFrame` gained `flier_legs` (`FlierLegArt { erase, draw }`, one pair of resolved art windows
per slot) rather than reusing `flier_bitmaps`: the parity tables are one window per slot gated on
"would a parity test probe this slot", the drawer needs two windows gated per leg, and those two
questions disagree exactly on a retiring record — where a combined gate would paint nothing over
pixels the machine is clearing, and the ghost would then poison every later probe.

## The fresh game's page has an author (P77j)

`init_game` does not only clear records: `$5D8B-$5DE6` writes the whole playfield, and until now
the domain could describe that page but not produce it — P77h had to report "a fresh game shows the
pedestal while `$6C5B` is still zero" as a reading of `$5DDB`. `restart_step_with_page` runs the
same transition and, at the point where the machine's DrawScore tail reads the score, calls
`Screen::init_page_pass(score)`: clear `$2000-$3FFF` (`$5D8B`), the two ground rows (`$5D95`), the
fifteen turret rows (`$5DB6`), the **ungated** `gun_base_pass` (`$5DDB`), then the score glyphs
(`$5DE6`). The quirk is now something the domain emits.

Pinned against the machine on the whole 8 KiB, with the page seeded with garbage first:

- **the whole fresh page matches byte for byte** after one restart (`$CE` at the key loop, run to
  `$40DD`), and the lit census agrees from both sides: **180** bytes = 72 ground + 90 turret + 18
  pedestal. A domain that only painted the lit bands fails on the other 8,012 dark bytes; a machine
  that drew anything the listing does not account for fails on the lit ones.
- **two ground rows, not a ground.** `$5DB1-$5DB4` runs X=`$BF` then `$BE` and falls out: rows
  190-191 only, columns 1..=36, `$2A` on even columns and `$55` on odd. Those two colours are read
  as `lda $5649`/`lda $564A` but are `.byte` data inside the code with no writer anywhere in ROM,
  so they cannot drift the way a RAM palette would. The inner walk tests zero *after* its second
  `dey`, so **column 0 stays dark** — the same off-by-one shape as the `$43E5` ground array's
  surviving pre-byte.
- **fifteen turret rows, six plain stores each** (`$7E`, four `$7F`, `$3F`, at columns 16..=21).
  Plain `sta`, not XOR: unlike every sprite pass in this file, this one is **not** its own inverse,
  which is why `Screen` keeps a separate store primitive from `xor_draw`.
- **the score digit is XORed over the turret, not over dark.** The turret covers rows 175-189 and
  columns 16-21; the scoreboard covers rows 180-186 and columns 17-20; init draws the score *last*,
  so a fresh page's lone `0` reads `glyph ^ $7F`. The two readings are pinned as a difference — a
  `score_pass` rehearsed on an empty page, which is what every other score test here does, predicts
  different bytes.
- **the reload tail writes no page byte** (`$405F-$40B1` is soft switches, counters and paddle
  calibration), which is what lets the entire tail live inside one domain function: the machine's
  page captured at `$40DD` still equals the page `restart_step_with_page` built from a different
  garbage seed.

Not shown by this: the first frame after a restart is still the pageless one in the `tick` family,
and fresh-page equality is one transition on one key rather than a long run. `print_title`, which
warm_init calls before the key loop, stays out of the domain — it writes `$400-$7FF` and never the
HIRES page, which is why the whole-page diff is unaffected by ignoring it.

### P77l: the paratrooper paints itself — two legs per record, and a latch a landing overwrites

`update_paras` was the last routine in the frame loop that advanced records while leaving the page
alone. `update_paras_with_page` runs the same state walk and paints the sprite at the machine's two
moments — the erase at `$4B7A` (reading `old_status`/`old_ypos`, the *previous* frame's record) and
the draw at `$4B97` (reading the `$79`/`$7D` latches) — both ahead of the `$4C9C` scan. The drawer
itself is `Screen::para_sprite_pass`: **one page column**, ten rows from the record's row through
`PARA_CHUTE_MASKS` when bit 7 of the status is clear, or six rows from
`row + PARA_BODY_ROW_OFFSET` through `PARA_BODY_MASKS` when it is set — the four
opening `INX` of `$4BCB` are the whole difference between the two legs.

The part a leg-by-leg reading misses is that **the landing branch overwrites the draw latch**.
`$79` does not hold the status the record entered the loop with once the record lands: a record
landing under an open chute gets `$FF` (`$4B78`) and therefore paints the **body** at the stop row,
not the ten-row chute it fell with, and a free-falling record gets `$00` (`$4B66`) so the draw leg
takes its `$4BB1` delay branch — painting nothing and running no `check_fall_hit` scan, because the
scan lives inside the drawer's stores. Since the chute's tail five bytes are the body's tail five
bytes, misreading the latch only shows on the five head rows plus the head byte, which is exactly
the shape the residual had before this was modelled.

What the machine evidence now says (`domain_restart_tests`, `domain_page_long_sweep_tests`): with
these legs in the frame the post-restart whole-page sweep drifts on **zero** of its 240 frames
(it broke on frame 51 before), the quiet eight-seed sweep drifts on **no frame at all**, and a
restarted game holds its page for its whole 500-frame span. `ParaWorld`'s collateral branch also
paints one body sprite of its own (`$4B2F-$4B3D`, with `$7E = 1` so it runs no check) at
`$4D4A,Y` with a **byte** index — which wraps into the `$4D5E` row table for a column at height 1,
wrap and all. That spray is coded from the listing and **has no witness**: deleting it changes
nothing in any seed currently pinned here.

### P77m: the para collision scan is gated on the page — four `BEQ`s in the drawer's tail

`check_fall_hit` (`$4CE6`) marks a same-column, in-window paratrooper `$FF` and explodes it, and
since P57 the domain ran that scan whenever its **window** was satisfied. The machine asks a second
question first, per **store**: `$4C46 LDA $7E` / `$4C48 BEQ $4C8E` splits the drawer in half, so the
head stores (the chute leg's six canopy rows through `$4C41`, the no-chute leg's `$08`/`$3E` pair)
merge unconditionally, while the four shared tail stores — `$5D`/`$1C`/`$14`/`$22` — each run
`LDA ($76),Y` / `BEQ` / `JSR $4CE6`. The scan therefore runs only for a tail store whose target byte
was **already lit**, at most four times per record per frame, and never in the erase leg: the
`$7E != 0` twin block at `$4C4A` performs the same four stores with no compare on any path.

`Screen::para_sprite_pass_probed` performs the merge and reports those four answers
([`ParaDrawProbe`]: `reached_page`, `gates[PARA_PROBE_STORES]`, and `gate_off_page` for a tail whose
address left the line table — the machine still reads `($76),Y` there, this page cannot).
`para_sprite_pass` is now a thin wrapper over it, which is what the erase leg and the landing's
collateral spray call. `update_paras_with_page` runs the scan only when a gate was open; the
pageless `update_paras` keeps the window-only reading because it has nothing to ask, and the module
note now says plainly that this **over-marks** — and a fixture proves the difference: same records,
dark page, the machine marks nobody while the pageless entry writes `$FF`.

Two consequences worth having in writing, both witnessed by `sabotage-semantic`'s
`domain_para_gate_tests` against the instruction stream (records, ground, score, RNG, cursor, sound
pair, the whole shrapnel pool, and the whole 8 KiB page):

- **one call instead of up to four is exact, not an approximation.** A pass marks every window
  candidate in slot order, and a marked record holds `$FF`, which `$4D16`/`$4D1B` skip — so lighting
  all four tail bytes spawns exactly what lighting one spawns: same fragments, same cursor walk,
  same RNG chain.
- **the gate reads the page before its own store.** The drawer's head rows are at other addresses
  and never open its gates; a tail byte that the store is about to *clear* (page byte equal to the
  mask) opens its gate anyway.

Rows past the 192-row line table cannot be answered from this page, so an off-page tail is reported
rather than guessed. Natural play should not reach it — the `$7D` stop-row latch caps the drawer at
row 180 and its tail ends at 189 — but that argument is table arithmetic, not a witness.

### P77n: the walking saboteur paints itself — a seven-frame table read through the machine's own pointers

`$5A6B-$5B25 draw_walking_para` is the last drawer the deep-phase residual was
waiting on. `domain_walk_draw_tests` reads its art the way the routine does,
then `Screen::walking_para_pass` reproduces the store, and `check_sabotage` calls
it — the headline is not "wired" but **the two deep-phase lives went from
35/36 residual bytes to zero, every frame byte-identical over the whole 8 KiB**.

- **the animation index is the page column's phase, in the same byte.** `$5B2A`
  feeds both: `$5A6B lda $5B2A / asl a / tax` indexes the pointer pair at
  `$5B4A,x`/`$5B4B,x`, and `ldy #$0b` copies **twelve bytes** into the routine's
  scratch page at `$5B58-$5B63`. The step law at `$59FC` is what keeps it legal:
  side 1 `inc`s it and rolls `INC $5B29` (the page column) at 7; the other side
  `dec`s it and rolls `DEC $5B29` to 6 under `BPL`. So the index is 0..=6 by
  construction, and `walker_draw_pass` **panics** outside that range: the
  machine's answer there is "draw last frame's scratch copy", which the domain
  refuses to reproduce silently.
- **the art is read back, not pasted.** `WALK_ART` (84 bytes = 7 frames x 12) is
  pinned against the machine's own `$5B4A` pointer table (each pointer equals
  `$5B64 + 12 * i`), frame 0's left column equals `PARA_BODY_MASKS` and its right
  column is empty, and the seven frames are one window sliding across the table
  (left column `08 10 20 40 00 00 00`). That slide is exactly what P77l watched a
  residual byte do — `1C 0E 07 03 01 00` — which is why that byte belonged to the
  domain all along and was never a foreign writer.
- **six rows, two adjacent page columns, raw XOR.** Row *r* comes from
  `$4D5E+r`/`$4E1E+r` (a 16-bit address add, not a byte wrap), the two bytes of a
  row are `$5B58+2r` then `$5B58+2r+1` across an `INY`. No mask table, no bit-7
  rule, **no `cpy #$26` right-edge guard** (column 39 writes the 40th byte), and
  **no comparison anywhere** — this drawer cannot raise a contact flag, so unlike
  the para body it has no probe.
- **the erase pass runs after the reseat, and the explode branch draws nothing.**
  The frame order is detect (`$58FE`) → mid-walk test
  (`extra_drop | horizontal_mvmt != 0`) → otherwise reseat (`$59B4 PrepAnim`,
  `$59C1 DEC ground[X]`, `$59D2 extra_drop = (h-3)*5`, `$59EC SimpleMove`
  `walk_y = PARA_STOP_ROW[dug] + 4`) → **erase at `$59F9`** → animation step →
  **draw at `$5A67`**. `$5993 ExplodeGun` reaches `RTS` before both `JSR`s, so
  `sabo_cycle_reseat` returns `false` there and the domain must not touch the
  page at all — drawing on that branch was a reachable bug, not a style point.
- **not proved here**: the opening picture is painted once by
  `restart_step_with_page`, not by the frame; collateral spray still has no
  witness; the eight-seed `domain_tick_frame_tests` family still runs the
  page-less `tick`; `$6C06`/`$427A` and the `dug` side of `walk_y` are untouched.

## Snapshot shape

- scores: raw BCD pairs plus decoded decimal values;
- mode: difficulty, bomber/heli counters, RNG, thresholds;
- gun: desired/current/old angle and explosion counter;
- ground: 40 column heights;
- entities: 8 shells, 4 fliers, 8 paratroopers, 2 bombs, 14 shrapnel slots;
- saboteur: the `$5B26-$5B2D` walk block (minus `$5B28`, kept as
  `sabotage_side`) plus the `$6429` helicopter count the busy scan reads;
- spawn state: the `$52E5` shrapnel slot-scan cursor carried across spawns;
- mute gate: the `$6CD7` active-bomb census `$69D6` republishes every frame and
  the sound player `$6C5C` mutes on (`active_bomb_count`; distinct from
  `active_bomber_count`, the `$42D5` count of `status >= 6` fliers);
- sound: `$6CD5` effect (`$80..=$FF` all mean idle, because the `$6C7E BPL`
  test treats the whole negative class that way) and `$6CD6` step inside the
  sixteen-byte voice row (`sound_pair`, advanced twice a frame by `$6C5C` at
  `$4138` and `$4280`).

Raw bytes are preserved so snapshots compare exactly and remain useful for
diagnostics. The domain model does not store CPU registers, bus cycles, soft
switches, or HIRES memory. No snapshot field carries a `Screen` — the page is
caller-owned — but since P74c it is no longer merely an input: `tick_with_screen`
and `update_game_with_screen` advance the page the caller hands them, so a page
that persists across frames is state the frame evolves, while the page-less `tick`
remains the entry that sees no screen at all.
